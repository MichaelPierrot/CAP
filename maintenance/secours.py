"""Kit privé de Cap. Aucun accès réseau, compte, mot de passe ou suppression d'archive."""
import argparse
from contextlib import contextmanager
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile
import zipfile

VERSION = "0.3.4"
CONSTRUCTION = "24"
RACINE = "Cap-Secours-" + VERSION
PREFIXE = "Cap-" + VERSION + "-Secours-"
REPO = Path(__file__).resolve().parents[1]
SUITE = ("Cap.app", "Cap.bundle", "Dossier.cap", "Sources.zip", "SECOURS.md", "AUTRE-MAC.md")
LIMITE = 128 * 1024 * 1024


def exiger(ok, message):
    if not ok:
        raise ValueError(message)


def commande(*args, environnement=None):
    return subprocess.run(args, env=environnement, check=True, capture_output=True, timeout=100).stdout


def sha(data):
    return hashlib.sha256(data).hexdigest()


def lire(path):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as f:
        m = os.fstat(f.fileno())
        exiger(stat.S_ISREG(m.st_mode) and m.st_size <= LIMITE, "Fichier non admissible")
        data = f.read(LIMITE + 1)
        exiger(len(data) == m.st_size, "Fichier instable")
        return data


def empreinte(path):
    return sha(lire(path))


def manifeste(fichier):
    data = lire(fichier)
    n = 16 + int.from_bytes(data[8:16], "little")
    exiger(data[:8] == b"CAP013\r\n" and 16 < n < len(data), "Format de dossier inconnu")
    m = json.loads(data[16:n])
    exiger(m["sha256_sqlite"] == sha(data[n:]), "Base discordante")
    return m


def identite(m):
    # La date de copie est le seul champ non significatif pour le renouvellement.
    valeur = {k: v for k, v in m.items() if k != "capture"}
    return sha(json.dumps(valeur, sort_keys=True, separators=(",", ":")).encode())


def extraire(zip_source, reference, travail):
    data = lire(zip_source)
    exiger(sha(data) == reference, "Empreinte extérieure non concordante")
    # Extraire exactement les octets qui viennent d’être contrôlés.
    local = travail / "controle.zip"
    local.write_bytes(data)
    with zipfile.ZipFile(local) as z:
        noms = z.namelist()
        exiger(len(noms) == len(set(noms)) and sum(f.file_size for f in z.infolist()) <= LIMITE,
               "Taille ou chemins ambigus")
        for f in z.infolist():
            parts = Path(f.filename).parts
            exiger(parts and parts[0] == RACINE and ".." not in parts
                   and not stat.S_ISLNK(f.external_attr >> 16), "Entrée non admissible")
    commande("ditto", "-x", "-k", local, travail)
    kit = travail / RACINE
    exiger(sorted(p.name for p in kit.iterdir()) == sorted(SUITE)
           and not any(p.is_symlink() for p in kit.rglob("*")), "Structure de kit incorrecte")
    return kit


def valider_app(app):
    commande("codesign", "--verify", "--deep", "--strict", app)
    version = commande("plutil", "-extract", "CFBundleShortVersionString", "raw",
                       app / "Contents/Info.plist").decode().strip()
    build = commande("plutil", "-extract", "CFBundleVersion", "raw",
                     app / "Contents/Info.plist").decode().strip()
    exiger(version == VERSION and build == CONSTRUCTION, "Autre version de Cap")
    exe = app / "Contents/MacOS"
    exiger({f.name for f in exe.iterdir()} ==
           {"Cap", "cap-pilote", "cap-arret", "cap-relais", "cap-secours"}, "Paquet inattendu")
    return exe / "cap-secours"


def rapport(kit, archive, commit):
    m = manifeste(kit / "Dossier.cap")
    return dict(nom=archive.name, taille=archive.stat().st_size, sha256=empreinte(archive),
                capture=datetime.datetime.fromtimestamp(m["capture"], datetime.timezone.utc).isoformat(),
                dossier=empreinte(kit / "Dossier.cap"), etat=identite(m), repere=m["repere"],
                revision=m["bilan"]["revision"], observations=len(m["observations"]), commit=commit,
                bundle=empreinte(kit / "Cap.bundle"), sources=empreinte(kit / "Sources.zip"))


def comparer_sources(z, git, depot, env):
    # Identifiants issus du seul arbre vérifié. Chaque contenu est comparé octet par octet.
    fichiers = []
    for ligne in git("ls-tree", "-rz", "HEAD").split(b"\0")[:-1]:
        meta, nom = ligne.split(b"\t", 1)
        _, nature, oid = meta.split()
        exiger(nature == b"blob", "Type de source inattendu")
        fichiers.append(("Cap/" + nom.decode(), oid))
    exiger(sorted(nom for nom, _ in fichiers) == sorted(p for p in z.namelist() if not p.endswith("/")),
           "Inventaire des sources non conforme")
    # Une seule invocation de Git. Le flux temporaire borne la mémoire à un fichier.
    with tempfile.TemporaryFile() as flux:
        subprocess.run(["git", "-C", depot, "cat-file", "--batch"], env=env, check=True,
                       input=b"".join(oid + b"\n" for _, oid in fichiers),
                       stdout=flux, stderr=subprocess.PIPE, timeout=100)
        flux.seek(0)
        for nom, oid in fichiers:
            taille = z.getinfo(nom).file_size
            attendu = oid + b" blob " + str(taille).encode() + b"\n"
            exiger(flux.readline(128) == attendu and taille <= LIMITE
                   and flux.read(taille) == z.read(nom) and flux.read(1) == b"\n",
                   "Source non conforme")
        exiger(not flux.read(1), "Contenu supplémentaire")
    return len(fichiers)


def verifier(archive, reference, dossier, commit):
    with kit_verifie(archive, reference, dossier, commit) as (_, resultat):
        return resultat


@contextmanager
def kit_verifie(archive, reference, dossier, commit):
    with tempfile.TemporaryDirectory() as t:
        temp = Path(t).resolve()
        kit = extraire(archive, reference, temp)
        exiger(empreinte(kit / "Dossier.cap") == dossier, "Dossier non concordant")
        binaire = valider_app(kit / "Cap.app")
        env = dict(HOME=str(temp), PATH="/usr/bin:/bin:/usr/sbin:/sbin", TMPDIR=str(temp),
                   GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null")
        parent = temp / "Library/Application Support"
        parent.mkdir(parents=True)
        def run(*a):
            return json.loads(commande(binaire, "v1", *a, environnement=env))
        exiger(run("bilan")["effet"] == "incertain", "Répertoire non isolé")
        essai = run("tester", kit / "Dossier.cap", dossier)
        exiger(essai["destinationLibre"] and not (parent / "Cap").exists(), "Test non isolé")
        b = run("restaurer", kit / "Dossier.cap", dossier)
        m = manifeste(kit / "Dossier.cap")
        origine = m["bilan"]["autorite"]
        attendu = "arret" if m["bilan"]["arret"] else (
            origine if origine in ("reservation", "sans_confirmation") else "restauration")
        exiger(b == run("bilan") == essai["bilan"] and b["restauration"] and not b["relance"]
               and b["autorite"] == attendu and b["arret"] == m["bilan"]["arret"]
               and b["revision"] == m["bilan"]["revision"], "Récupération non concordante")
        exiger(empreinte(parent / "Cap/Recuperation.cap") == dossier and
               run("registre")["observations"] == len(m["observations"]), "Preuves incomplètes")
        depot = temp / "controle.git"
        commande("git", "clone", "--bare", kit / "Cap.bundle", depot, environnement=env)
        def git(*args):
            return commande("git", "-C", depot, *args, environnement=env)
        git("fsck", "--full")
        exiger(git("rev-parse", "HEAD").decode().strip() == commit, "Révision différente")
        with zipfile.ZipFile(kit / "Sources.zip") as z:
            nombre = comparer_sources(z, git, depot, env)
            for p in ("SECOURS.md", "AUTRE-MAC.md"):
                exiger(z.read("Cap/" + p) == lire(kit / p), "Notice discordante")
        r = rapport(kit, archive, commit)
        exiger(r["sha256"] == reference, "Archive modifiée pendant le contrôle")
        yield kit, dict(r, statut="verifie", fichiers=nombre, commits=int(git("rev-list", "--count", "HEAD")),
                        restauration=b, architecture=essai["architecture"])


def publier(kit, sortie, commit, *, suite=False):
    m = manifeste(kit / "Dossier.cap")
    instant = datetime.datetime.fromtimestamp(m["capture"]).astimezone()
    jour = instant.strftime("%Y-%m-%d")
    # Plusieurs générations possibles, même pour deux effets dans la même seconde.
    if suite:
        jour += instant.strftime("-%H%M%S-") + identite(m)[:16]
    nom = PREFIXE + jour + "-b" + CONSTRUCTION + ".zip"
    cible = sortie / nom
    with tempfile.TemporaryDirectory(dir=sortie) as t:
        archive = Path(t) / nom
        commande("ditto", "-c", "-k", "--norsrc", "--keepParent", kit, archive)
        reference = empreinte(archive)
        resultat = verifier(archive, reference, empreinte(kit / "Dossier.cap"), commit)
        with archive.open("rb") as f:
            os.fsync(f.fileno())
        # Le premier écrivain garde le nom. Une réponse perdue impose une relecture.
        os.link(archive, cible)
        fd = os.open(sortie, os.O_RDONLY)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
        exiger(empreinte(cible) == reference, "Vérifier la publication avant de poursuivre")
        return dict(resultat, statut="pret")


def exporter(kit, binaire):
    f = kit / "Dossier.cap"
    x = json.loads(commande(binaire, "v1", "exporter", f))
    exiger(x["sha256"] == empreinte(f) and x["version"] == VERSION, "Capture non confirmée")
    return manifeste(f)


def initialiser(app, sortie, commit):
    def git(*args):
        return commande("git", "-C", REPO, *args)
    exiger(git("rev-parse", "HEAD").decode().strip() == commit and not git("status", "--porcelain")
           and git("branch", "--show-current").strip() == b"main", "Dépôt à vérifier")
    with tempfile.TemporaryDirectory() as t:
        kit = Path(t).resolve() / RACINE
        kit.mkdir()
        valider_app(app)
        commande("ditto", "--norsrc", app, kit / "Cap.app")
        git("bundle", "create", kit / "Cap.bundle", "main", "HEAD")
        git("archive", "--format=zip", "--prefix=Cap/", "-o", kit / "Sources.zip", commit)
        for f in ("SECOURS.md", "AUTRE-MAC.md"):
            shutil.copyfile(REPO / f, kit / f)
        exporter(kit, valider_app(kit / "Cap.app"))
        return publier(kit, sortie, commit)


def renouveler(archive, reference, dossier, commit, sortie):
    with kit_verifie(archive, reference, dossier, commit) as (kit, bilan):
        travail = kit.parent
        app = Path.home() / "Library/Application Support/Cap-Demo/Builds" / (VERSION + "-b" + CONSTRUCTION) / "Cap.app"
        binaire = valider_app(app)
        commande("diff", "-qr", kit / "Cap.app", app)
        (kit / "Dossier.cap").rename(travail / "precedent.cap")
        m = exporter(kit, binaire)
        if identite(m) == bilan["etat"]:
            return dict(bilan, statut="inchange")
        ancien = manifeste(travail / "precedent.cap")
        exiger(m["generation"] == ancien["generation"] and m["mission"] == ancien["mission"]
               and (m["bilan"]["revision"] or 0) >= (ancien["bilan"]["revision"] or 0)
               and (not ancien["bilan"]["arret"] or m["bilan"]["arret"])
               and m["observations"][:len(ancien["observations"])] == ancien["observations"],
               "Historique en retrait. Conserver les deux états pour examen")
        for groupe in ("traces", "registre"):
            exiger(all(m[groupe].get(k) == v for k, v in ancien[groupe].items()),
                   "Perte de preuves. Conserver le kit précédent")
        return publier(kit, sortie, commit, suite=True)


def main():
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["initialiser", "renouveler", "verifier"])
    parser.add_argument("source", type=Path)
    parser.add_argument("commit")
    parser.add_argument("--zip", dest="reference")
    parser.add_argument("--dossier")
    parser.add_argument("--sortie", type=Path)
    a = parser.parse_args()
    exiger(re.fullmatch("[0-9a-f]{40}", a.commit), "Commit complet requis")
    if a.action != "verifier":
        exiger(a.sortie and a.sortie.is_dir() and not a.sortie.is_symlink(), "Sortie privée requise")
    if a.action == "initialiser":
        r = initialiser(a.source, a.sortie, a.commit)
    else:
        exiger(all(re.fullmatch("[0-9a-f]{64}", s or "") for s in (a.reference, a.dossier)),
               "Deux empreintes extérieures requises")
        args = (a.source, a.reference, a.dossier, a.commit)
        r = verifier(*args) if a.action == "verifier" else renouveler(*args, a.sortie)
    print(json.dumps(r, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError, zipfile.BadZipFile) as erreur:
        raise SystemExit("Contrôle interrompu (" + type(erreur).__name__ +
                         "). Conserver les archives et vérifier toute destination avant nouvel essai.") from None
