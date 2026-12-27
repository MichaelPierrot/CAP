"""Construction locale et isolée de Cap sur Mac. Ne lance aucune application."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tempfile
import time

REPO = Path(__file__).resolve().parents[1]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=REPO)


def mesurer(code, racine, nom, cache):
    app = racine / nom / "Cap.app"
    env = dict(os.environ, CAP_CACHE_DEV=str(int(cache)), TMPDIR=str(racine))
    env.pop("CAP_ARCHIVE", None)
    with tempfile.TemporaryFile() as log:
        debut = time.monotonic()
        with subprocess.Popen(["sh", "mac/build.sh", app], cwd=code, env=env,
                              stdout=log, stderr=subprocess.STDOUT) as p:
            _, statut, stats = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(statut)
        duree = time.monotonic() - debut
        log.seek(0)
        trace = log.read()
        if p.returncode:
            raise RuntimeError(trace.decode(errors="replace")[-2000:])
    fichiers = {str(f.relative_to(app)): hashlib.sha256(f.read_bytes()).hexdigest()
                for f in app.rglob("*") if f.is_file()}
    return fichiers, dict(duree_s=round(duree, 4), cpu_s=round(stats.ru_utime + stats.ru_stime, 4),
                          rss_max_mio=round(stats.ru_maxrss / 1048576, 2),
                          compilations=trace.count(b"Compiling "))


def serie(racine, repetitions):
    code = racine / "code"
    for chemin in git("ls-files", "-z").decode().split("\0"):
        if chemin:
            dest = code / chemin
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(REPO / chemin, dest)
    (code / "node_modules").symlink_to(REPO / "node_modules")
    froid, premiere = mesurer(code, racine, "froid", False)
    amorce, initiale = mesurer(code, racine, "amorce", True)
    if not froid or amorce != froid:
        raise ValueError("Écart de contenu dès la préparation du cache")
    chaud = []
    for i in range(repetitions):
        contenu, mesure = mesurer(code, racine, "chaud-" + str(i), True)
        if contenu != froid:
            raise ValueError("Paquet différent à chaud")
        chaud.append(mesure)
    edition = {}
    for nom, chemin, ancien, nouveau, produit in (
        ("interface", "ui/app.ts", "Opération non vérifiée", "Opération à vérifier",
         "Contents/Resources/index.html"),
        ("rust", "coeur/src/observations.rs", "Observation trop longue", "Observation au-delà de la limite",
         "Contents/MacOS/cap-pilote"),
    ):
        fichier = code / chemin
        texte = fichier.read_text()
        if ancien not in texte:
            raise ValueError("Mettre à jour le témoin de modification " + nom)
        fichier.write_text(texte.replace(ancien, nouveau))
        attendu, sans = mesurer(code, racine, nom + "-neuf", False)
        obtenu, avec = mesurer(code, racine, nom + "-cache", True)
        if attendu != obtenu or obtenu[produit] == froid[produit]:
            raise ValueError("Changement absent ou paquet différent après modification " + nom)
        edition[nom] = dict(sans_cache=sans, avec_cache=avec)
        froid = attendu
    medianes = {k: statistics.median(v[k] for v in chaud) for k in chaud[0]}
    return dict(sans_cache=premiere, amorcage=initiale, chaud=chaud,
                medianes_chaud=medianes, editions=edition, contenus_identiques=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repetitions", type=int, choices=range(1, 11), default=3)
    args = parser.parse_args()
    os.umask(0o077)
    commit = git("rev-parse", "HEAD").decode().strip()
    if git("status", "--porcelain"):
        parser.error("Référence reproductible réservée à un dépôt propre")
    with tempfile.TemporaryDirectory() as t:
        mesures = serie(Path(t).resolve(), args.repetitions)
    if git("status", "--porcelain") or git("rev-parse", "HEAD").decode().strip() != commit:
        raise RuntimeError("Le dépôt a changé pendant les mesures")
    print(json.dumps(dict(commit=commit, macos=platform.mac_ver()[0], architecture=platform.machine(),
                          coeurs=os.cpu_count(), taches_cargo=os.getenv("CARGO_BUILD_JOBS", "auto"),
                          mesures=mesures), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
