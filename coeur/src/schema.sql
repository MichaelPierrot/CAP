PRAGMA user_version=1
CREATE TABLE mission(id TEXT PRIMARY KEY CHECK(id='demo'), generation INTEGER NOT NULL CHECK(generation=1), etat TEXT NOT NULL CHECK(etat IN ('consultation','pause')), revision INTEGER NOT NULL CHECK(revision>0), version INTEGER NOT NULL CHECK(version IN (0,1)))
CREATE TABLE intention(operation TEXT PRIMARY KEY, essai TEXT UNIQUE NOT NULL, mandat TEXT NOT NULL, inventaire TEXT NOT NULL, generation INTEGER NOT NULL, base INTEGER NOT NULL, fin INTEGER NOT NULL, executant TEXT NOT NULL, enregistrement TEXT NOT NULL)
CREATE TABLE pieces(nom TEXT PRIMARY KEY, contenu TEXT NOT NULL, empreinte TEXT NOT NULL)
CREATE TABLE recu(operation TEXT PRIMARY KEY, essai TEXT UNIQUE NOT NULL, empreinte TEXT NOT NULL, attendue INTEGER NOT NULL, observee INTEGER NOT NULL, obtenue INTEGER UNIQUE NOT NULL, effet TEXT NOT NULL)
CREATE TABLE journal(seq INTEGER PRIMARY KEY, commande TEXT UNIQUE NOT NULL, action TEXT NOT NULL, canal TEXT NOT NULL, emission TEXT, reception TEXT NOT NULL, effet TEXT NOT NULL)
CREATE TRIGGER figer_journal BEFORE UPDATE ON journal BEGIN SELECT RAISE(ABORT,'journal immuable'); END
CREATE TRIGGER garder_journal BEFORE DELETE ON journal BEGIN SELECT RAISE(ABORT,'journal immuable'); END
