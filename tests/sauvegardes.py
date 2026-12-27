"""Contrôles du cycle de génération. Aucune connexion et aucune donnée réelle."""
import plistlib
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "maintenance"))
import secours as s


class Generations(unittest.TestCase):
    def test_construction_du_paquet(self):
        script = (s.REPO / "mac/build.sh").read_text(encoding="utf-8")
        plist = script.split("<<PLIST\n", 1)[1].split("\nPLIST", 1)[0]
        self.assertEqual(plistlib.loads(plist.encode())["CFBundleVersion"], s.CONSTRUCTION)

    def test_derivation(self):
        m = dict(capture=200, registre={"etat-3": "a"}, observations=[], bilan=dict(arret=False))
        self.assertEqual(s.identite(m), s.identite(dict(m, capture=302)))
        for champ in (dict(registre={}), dict(observations=["L"]), dict(bilan=dict(arret=True))):
            self.assertNotEqual(s.identite(m), s.identite(dict(m, **champ)))

    def test_empreinte_exterieure_avant_extraction(self):
        with tempfile.TemporaryDirectory() as t:
            p = Path(t) / "kit.zip"
            p.write_bytes(b"faux")
            with patch.object(s, "commande") as cmd:
                with self.assertRaises(ValueError):
                    s.extraire(p, "0" * 64, Path(t))
                cmd.assert_not_called()

    def test_zip_non_admissible(self):
        for nom in ("../test", "autre/fichier", s.RACINE + "/../test"):
            with tempfile.TemporaryDirectory() as t:
                p = Path(t) / "kit.zip"
                with s.zipfile.ZipFile(p, "w") as z:
                    z.writestr(nom, "test")
                with self.assertRaises(ValueError):
                    s.extraire(p, s.empreinte(p), Path(t))

    def test_ancienne_generation_intacte(self):
        with tempfile.TemporaryDirectory() as t:
            base = Path(t)
            kit = base / s.RACINE
            kit.mkdir()
            (kit / "Dossier.cap").write_bytes(b"temoin")
            with patch.object(s, "manifeste", side_effect=lambda f: {"capture": 1798249925, "repere": s.empreinte(f)}), \
                 patch.object(s, "verifier", return_value={}):
                self.assertEqual(s.publier(kit, base, "test")["statut"], "pret")
                p = next(base.glob("*.zip"))
                digest = s.empreinte(p)
                (kit / "Dossier.cap").write_bytes(b"autre")
                self.assertEqual(s.publier(kit, base, "test", suite=True)["statut"], "pret")
                self.assertEqual(len(list(base.glob("*.zip"))), 2)
                (kit / "Dossier.cap").write_bytes(b"trois")
                self.assertEqual(s.publier(kit, base, "test", suite=True)["statut"], "pret")
                self.assertEqual(len(list(base.glob("*.zip"))), 3)
                with self.assertRaises(FileExistsError):
                    s.publier(kit, base, "test", suite=True)
                self.assertEqual(s.empreinte(p), digest)

    def test_sources_groupees(self):
        oid = b"a" * 40
        arbre = b"100644 blob " + oid + b"\ttexte avec espace\0"
        entete = oid + b" blob 3\n"
        conforme = entete + b"a\nb\n"
        with tempfile.TemporaryFile() as f, s.zipfile.ZipFile(f, "w") as z:
            z.writestr("Cap/texte avec espace", b"a\nb")

            def comparer(flux):
                def repondre(*args, **kwargs):
                    self.assertEqual(kwargs["input"], oid + b"\n")
                    kwargs["stdout"].write(flux)

                with patch.object(s.subprocess, "run", side_effect=repondre):
                    return s.comparer_sources(z, lambda *args: arbre, Path("."), {})

            self.assertEqual(comparer(conforme), 1)
            for flux in (entete + b"a\nc\n", conforme[:-1], conforme + b"x", b""):
                with self.subTest(flux=flux), self.assertRaises(ValueError):
                    comparer(flux)

    def test_refus_lien(self):
        with tempfile.TemporaryDirectory() as t:
            p = Path(t) / "lien"
            p.symlink_to(Path(__file__).resolve())
            with self.assertRaises(OSError):
                s.lire(p)


if __name__ == "__main__":
    unittest.main()
