"""Ouvrir une archive locale de CAP en consultation isolée sur Mac."""
from pathlib import Path
import hashlib
import os
import subprocess
import sys
import tempfile


def ouvrir(archive, reference, dossier, libelles=None):
    os.umask(0o077)
    echanges = bool(libelles and libelles.startswith("echanges="))
    if not dossier.is_absolute() or dossier.is_symlink() or not (dossier.is_file() if echanges else dossier.is_dir()):
        raise ValueError("Bibliothèque privée attendue")
    environnement = os.environ.copy()
    environnement.pop("CAP_LIBELLES_ESSAI", None)
    arguments = ["--bibliotheque", dossier]
    if echanges:
        arguments = ["--echanges", dossier, libelles.split("=", 1)[1]]
    elif libelles:
        chemin = dossier.parent / "libelles.json"
        if chemin.is_symlink() or not chemin.is_file() or chemin.stat().st_size > 16384:
            raise ValueError("Fichier de libellés non conforme")
        donnees = chemin.read_bytes()
        if hashlib.sha256(donnees).hexdigest() != libelles:
            raise ValueError("Libellés différents de la sélection vérifiée")
        environnement["CAP_LIBELLES_ESSAI"] = donnees.decode("utf-8")
    with tempfile.TemporaryDirectory(prefix="cap-essai-") as temp:
        racine = Path(temp).resolve()
        copie = racine / "paquet.zip"
        contenu = archive.read_bytes()
        if hashlib.sha256(contenu).hexdigest() != reference:
            raise ValueError("Archive différente de la construction vérifiée")
        copie.write_bytes(contenu)
        app = racine / "Cap.app"
        subprocess.run(["/usr/bin/ditto", "-x", "-k", copie, racine], check=True)
        subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)
        subprocess.run([app / "Contents/MacOS/Cap", *arguments],
                       env=environnement, check=True)


if __name__ == "__main__":
    paquet, empreinte, fiches, *options = sys.argv[1:]
    ouvrir(Path(paquet), empreinte, Path(fiches), *options)
