"""Sonde locale de démonstration, sans import. Profil limité aux repères de l’essai."""
import hashlib
import io
import json
import os
from pathlib import PurePosixPath
import stat
import struct
import sys
import zipfile

MIO = 1024 * 1024
MAX_PARTIE = 128 * MIO
MAX_JSON = 16 * MIO
LIGNE = "Trois cartes sont posées sur la table. ATLAS-424"
REPERES = {"A": ("ATLAS-QA-01", "ATLAS-RA-01"), "B": ("ATLAS-QB-02", "ATLAS-RB-02")}
# Reproduit les deux consignes fictives du jeu de tests.
DEMANDES = {
    v: hashlib.sha256((q + " réponse demandée " + r).encode()).hexdigest()
    for v, (q, r) in REPERES.items()
}


def exiger(condition):
    if not condition:
        raise ValueError()


def objet(paires):
    resultat = dict(paires)
    exiger(len(resultat) == len(paires))
    return resultat


def refuser(_):
    raise ValueError()


def partie(chemin):
    # Fichiers explicitement choisis dans un dossier local de confiance.
    with os.fdopen(os.open(chemin, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW), "rb") as f:
        avant = os.fstat(f.fileno())
        exiger(stat.S_ISREG(avant.st_mode) and 22 <= avant.st_size <= MAX_PARTIE)
        brut = f.read(avant.st_size + 1)
        apres = os.fstat(f.fileno())
        exiger(len(brut) == avant.st_size == apres.st_size)
        exiger(avant.st_mtime_ns == apres.st_mtime_ns and avant.st_ctime_ns == apres.st_ctime_ns)
    # ZIP classique sans commentaire ni extension ZIP64. Borner le répertoire
    # avant sa matérialisation par zipfile, indépendamment du nombre annoncé.
    fin = len(brut) - 22
    sig, disque, debut, n, total, taille, pos, note = struct.unpack_from("<4s4H2LH", brut, fin)
    exiger(sig == b"PK\x05\x06" and disque == debut == note == 0)
    exiger(0 < n == total <= 4096 and taille <= MIO and pos + taille == fin)
    exiger(brut[fin-20:fin-16] != b"PK\x06\x07")
    return brut


def listes(brut, reste):
    noms = set()
    with zipfile.ZipFile(io.BytesIO(brut)) as z:
        exiger(len(z.infolist()) == struct.unpack_from("<H", brut, len(brut) - 12)[0])
        for info in z.infolist():
            nom = info.filename
            p = PurePosixPath(nom)
            exiger(nom == info.orig_filename and "\\" not in nom and p.parts)
            exiger(not p.is_absolute() and ".." not in p.parts and p not in noms)
            noms.add(p)
            exiger(not info.flag_bits & 1 and not stat.S_ISLNK(info.external_attr >> 16))
            if p.name != "conversations.json" or info.is_dir():
                continue
            exiger(info.compress_type in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED))
            exiger(0 < info.file_size <= min(MAX_JSON, reste[0]) and info.compress_size <= MAX_JSON + MIO)
            reste[0] -= info.file_size
            with z.open(info) as f:
                donnees = f.read(info.file_size + 1)
            exiger(len(donnees) == info.file_size)
            exiger(sum(donnees.count(c) for c in (b"{", b"[", b",")) <= 400000)
            fils = json.loads(donnees.decode("utf-8-sig"), object_pairs_hook=objet, parse_constant=refuser)
            exiger(isinstance(fils, list))
            yield fils


def texte(message):
    simple = message.get("text", "")
    blocs = message.get("content", [])
    exiger(isinstance(simple, str) and isinstance(blocs, list))
    morceaux = []
    for bloc in blocs:
        exiger(isinstance(bloc, dict))
        if bloc.get("type") == "text":
            exiger(isinstance(bloc.get("text"), str))
            morceaux.append(bloc["text"])
    compose = "".join(morceaux)
    # La concaténation sert uniquement à détecter un repère même fragmenté.
    # Sans repère d'essai dans les deux formes, aucune chaîne n'est retenue.
    if not any(rep in simple or rep in compose for paire in REPERES.values() for rep in paire):
        return ""
    exiger(sum(bool(m) for m in morceaux) <= 1)
    exiger(not simple or not compose or simple == compose)
    return simple or compose


def identifiant(obj, cle="uuid"):
    valeur = obj.get(cle)
    if isinstance(valeur, str) and 0 < len(valeur) <= 256 and valeur.strip():
        return valeur
    return None


def piece(question):
    trace = False
    for cle in ("attachments", "files"):
        elements = question.get(cle, [])
        if elements is None:
            continue
        exiger(isinstance(elements, list))
        for element in elements:
            exiger(isinstance(element, dict) and element)
            trace = True
            if element.get("extracted_content") in (LIGNE, LIGNE + "\n"):
                return "ligne_dans_extrait"
    return "entree_sans_ligne_reconnue" if trace else "aucune_entree_reconnue"


def observer(fil, phase, trouves):
    exiger(isinstance(fil, dict) and isinstance(fil.get("chat_messages"), list))
    candidats = {"A": [[], []], "B": [[], []]}
    for rang, msg in enumerate(fil["chat_messages"]):
        exiger(isinstance(msg, dict))
        corps = texte(msg)
        role = msg.get("sender")
        for version, (q, r) in REPERES.items():
            if role == "human" and q in corps:
                candidats[version][0].append((rang, msg, corps))
            if role == "assistant" and r in corps:
                candidats[version][1].append((rang, msg, corps))
    if not any(d or r for d, r in candidats.values()):
        return
    exiger(not trouves)
    observations = {}
    for version, (demandes, reponses) in candidats.items():
        if not demandes and not reponses:
            continue
        exiger(len(demandes) == len(reponses) == 1)
        i, demande, question = demandes[0]
        j, reponse, corps = reponses[0]
        q, r = REPERES[version]
        exiger(i < j and question.count(q) == 1 and question.count(r) == 1 and corps.count(r) == 1)
        id_q, id_r = identifiant(demande), identifiant(reponse)
        parent = identifiant(reponse, "parent_message_uuid")
        observations[version] = {
            "demande": id_q, "reponse": id_r, "rangs": (i, j),
            "signaux": {
                "texte_demande_exact": hashlib.sha256(question.encode()).hexdigest() == DEMANDES[version],
                "texte_reponse_exact": corps == r + "\n" + LIGNE,
                "piece": piece(demande),
                "parent_declare": comparer(parent, id_q),
                "positions_successives": j == i + 1,
                "dates_renseignees": all(identifiant(m, "created_at") for m in (demande, reponse)),
            },
        }
    exiger(phase in observations and (phase == "B" or "B" not in observations))
    rangs = [i for o in observations.values() for i in o["rangs"]]
    exiger(len(rangs) == len(set(rangs)))
    ids = [identifiant(m) for m in fil["chat_messages"] if identifiant(m)]
    exiger(len(ids) == len(set(ids)))
    trouves.append((identifiant(fil), observations))


def comparer(a, b):
    if not a or not b:
        return "indetermine"
    return "egal" if a == b else "different"


def sonder(chemins, phase):
    exiger(1 <= len(chemins) <= 8)
    trouves, empreintes, reste = [], set(), [32 * MIO]
    nb_listes = 0
    for chemin in chemins:
        brut = partie(chemin)
        empreinte = hashlib.sha256(brut).digest()
        exiger(empreinte not in empreintes)
        empreintes.add(empreinte)
        for fils in listes(brut, reste):
            nb_listes += 1
            for fil in fils:
                observer(fil, phase, trouves)
            del fils
        del brut
    exiger(len(trouves) == 1)
    fil, observations = trouves[0]
    bilan = {"parties": len(chemins), "listes": nb_listes,
             "reperes": {v: obs["signaux"] for v, obs in observations.items()}}
    return bilan, (fil, observations[phase])


def controle(args):
    bilan = {"portee": "reperes_du_profil_experimental_seulement", "import": False}
    exiger(args.count("--b") <= 1)
    limite = args.index("--b") if "--b" in args else len(args)
    bilan["A"], (fil_a, a) = sonder(args[:limite], "A")
    if limite < len(args):
        bilan["B"], (fil_b, b) = sonder(args[limite + 1:], "B")
        bilan["valeurs_uuid"] = {"fil": comparer(fil_a, fil_b),
                                  "demande": comparer(a["demande"], b["demande"]),
                                  "reponse": comparer(a["reponse"], b["reponse"])}
    return bilan


def main(args):
    try:
        resultat = controle(args)
    except Exception:
        # Les exceptions ZIP, JSON et système peuvent contenir des données privées.
        print('{"controle":"indetermine","import":false}')
        return 2
    print(json.dumps(resultat, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
