"""Exercices fictifs, sans dépendance au compte ni à un export réel."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "maintenance"))
import sonde_claude as s


def paire(v="A"):
    q, r = s.REPERES[v]
    return [
        dict(sender="human", text=q + " réponse demandée " + r, uuid="q" + v,
             attachments=[dict(extracted_content=s.LIGNE + "\n")], created_at="date1"),
        dict(sender="assistant", text=r + "\n" + s.LIGNE, uuid="r" + v,
             parent_message_uuid="q" + v, created_at="date2"),
    ]


def fil(messages):
    return dict(uuid="id-hors-rapport", chat_messages=messages)


class Controle(unittest.TestCase):
    def setUp(self):
        rep = tempfile.TemporaryDirectory()
        self.addCleanup(rep.cleanup)
        self.racine = Path(rep.name)
        self.n = 0

    def archive(self, fils, nom="conversations.json"):
        self.n += 1
        p = self.racine / ("essai-hors-rapport-%d.zip" % self.n)
        with zipfile.ZipFile(p, "x", zipfile.ZIP_DEFLATED) as z:
            z.writestr(nom, fils if isinstance(fils, bytes) else json.dumps(fils))
            z.writestr("users.json", "hors-rapport")
        return str(p)

    def cli(self, *args):
        r = subprocess.run([sys.executable, "-I", "-B", "-S", s.__file__, *args],
                           capture_output=True, timeout=10)
        self.assertEqual(r.stderr, b"")
        self.assertNotIn(b"hors-rapport", r.stdout)
        self.assertNotIn(b"ATLAS-", r.stdout)
        self.assertNotIn(s.LIGNE.encode(), r.stdout)
        return r.returncode, json.loads(r.stdout)

    def test_relecture_et_confidentialite(self):
        p = self.archive([fil([dict(sender="human", text="hors-rapport")])])
        a = self.archive([fil(paire())], "autre/conversations.json")
        b = self.archive([fil(paire() + paire("B"))])
        originaux = {f: f.read_bytes() for f in self.racine.iterdir()}
        code, resultat = self.cli(p, a, "--b", b)
        self.assertEqual(code, 0)
        self.assertEqual(resultat["A"]["listes"], 2)
        self.assertEqual(resultat["valeurs_uuid"], dict(fil="egal", demande="different", reponse="different"))
        self.assertEqual(set(resultat["B"]["reperes"]), {"A", "B"})
        self.assertFalse(resultat["import"])
        for v in ("A", "B"):
            self.assertTrue(resultat["B"]["reperes"][v]["texte_demande_exact"])
        self.assertEqual((code, resultat), self.cli(a, p, "--b", b))
        self.assertEqual(originaux, {f: f.read_bytes() for f in self.racine.iterdir()})

    def test_texte_de_la_piece_dans_la_reponse_seule(self):
        q, r = paire()
        del q["attachments"]
        r.pop("parent_message_uuid")
        r["content"] = [dict(type="text", text=r.pop("text"))]
        t = s.controle([self.archive([fil([q, r])])])["A"]["reperes"]["A"]
        self.assertTrue(t["texte_reponse_exact"])
        self.assertEqual(t["piece"], "aucune_entree_reconnue")
        self.assertEqual(t["parent_declare"], "indetermine")

    def test_texte_coupe_et_nom_seul(self):
        q, r = paire()
        q["attachments"] = [dict(name="exemple.txt")]
        r["text"] = r["text"][:-1]
        r["parent_message_uuid"] = "autre"
        t = s.controle([self.archive([fil([q, r])])])["A"]["reperes"]["A"]
        self.assertFalse(t["texte_reponse_exact"])
        self.assertEqual(t["piece"], "entree_sans_ligne_reconnue")
        self.assertEqual(t["parent_declare"], "different")

    def test_ids_reutilises_apres_edition(self):
        q, r = paire("B")
        q["uuid"] = "qA"
        del r["uuid"]
        b = self.archive([fil([q, r])])
        t = s.controle([self.archive([fil(paire())]), "--b", b])
        self.assertEqual(t["valeurs_uuid"]["demande"], "egal")
        self.assertEqual(t["valeurs_uuid"]["reponse"], "indetermine")
        self.assertNotIn("A", t["B"]["reperes"])

    def test_desaccord_hors_reperes(self):
        autre = dict(sender="human", text="hors-rapport",
                     content=[dict(type="text", text="autre version")])
        a = self.archive([fil([autre]), fil([autre] + paire())])
        code, resultat = self.cli(a)
        self.assertEqual(code, 0)
        self.assertTrue(resultat["A"]["reperes"]["A"]["texte_reponse_exact"])

    def test_desaccord_avec_repere_dans_une_seule_version(self):
        for v in ("A", "B"):
            for m in paire(v):
                for simple, bloc in ((m["text"], "autre"), ("autre", m["text"])):
                    conflit = dict(m, text=simple, content=[dict(type="text", text=bloc)])
                    a = self.archive([fil(paire()), fil([conflit])])
                    self.assertEqual(self.cli(a), (2, {"controle": "indetermine", "import": False}))

    def test_pas_de_reconstruction_entre_blocs(self):
        q, r = paire()
        for coupe in (3, len(s.REPERES["A"][1])):
            blocs = [dict(type="text", text=t) for t in (r["text"][:coupe], r["text"][coupe:])]
            for simple in ("", r["text"]):
                with self.assertRaises(ValueError):
                    s.controle([self.archive([fil([q, dict(r, text=simple, content=blocs)])])])

    def test_separateurs_conserves_sans_normalisation(self):
        q, r = paire()
        for sep in ("\n", "\r", "\r\n", "\u2028", "\u2029"):
            texte = r["text"].replace("\n", sep)
            m = dict(r, text="", content=[dict(type="text", text=texte), dict(type="autre")])
            signal = s.controle([self.archive([fil([q, m])])])["A"]["reperes"]["A"]
            self.assertEqual(signal["texte_reponse_exact"], sep == "\n")
            if sep != "\n":
                with self.assertRaises(ValueError):
                    s.controle([self.archive([fil([q, dict(m, text=r["text"])])])])

    def test_refus_ambigus(self):
        q, r = paire()
        for messages in ([q], [r], [r, q], [q, r, r], [q, dict(r, uuid=q["uuid"])],
                         [q, dict(r, sender="human")], [q, dict(r, content=[dict(type="text", text="x")])],
                         [q, dict(r, text=r["text"] * 2)], [q, r] + paire("B"), paire("B")):
            with self.assertRaises(ValueError):
                s.controle([self.archive([fil(messages)])])

    def test_refus_mauvaise_partie(self):
        a = self.archive([fil(paire())])
        b = self.archive([fil(paire())], "partie/conversations.json")
        for args in ([a, b], [a, a], [a, "--b", a], [a, "--b"], [a, "--b", "--b", b],
                     [self.archive([fil(paire()), fil(paire())])],
                     [self.archive([fil(paire())], "../conversations.json")],
                     [self.archive([fil(paire())], "manifest.json")]):
            with self.assertRaises(ValueError):
                s.controle(args)

    def test_hors_limite_et_lien(self):
        a = self.archive([fil(paire())])
        with patch.object(s, "MAX_JSON", 10), self.assertRaises(ValueError):
            s.controle([a])
        with patch.object(s, "MAX_PARTIE", 10), self.assertRaises(ValueError):
            s.controle([a])
        lien = self.racine / "renvoi"
        lien.symlink_to(a)
        with self.assertRaises(OSError):
            s.controle([lien])

    def test_illisible_sans_fuite(self):
        p = self.racine / "hors-rapport"
        p.write_bytes(b"hors-rapport" * 10)
        for chemin in (p, self.archive(b'[{"hors-rapport":1,"hors-rapport":2}]'),
                       self.archive(b"hors-rapport"), self.archive(b'[NaN]')):
            self.assertEqual(self.cli(chemin), (2, {"controle": "indetermine", "import": False}))


if __name__ == "__main__":
    unittest.main()
