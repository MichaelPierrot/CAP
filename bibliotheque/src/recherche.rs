//! Index Tantivy dérivé en mémoire. La source conserve les fiches et les
//! décisions d'admission. La recherche ne restitue que des identifiants.
use crate::Fiche;
use std::collections::HashSet;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, Query, TermQuery};
use tantivy::schema::{
    Field, INDEXED, IndexRecordOption, STORED, Schema, TextFieldIndexing, TextOptions, Value,
};
use tantivy::tokenizer::{
    AsciiFoldingFilter, LowerCaser, RemoveLongFilter, SimpleTokenizer, TextAnalyzer,
};
use tantivy::{Index, IndexReader, ReloadPolicy, TantivyDocument, Term, doc};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("Échec du moteur de recherche")]
    Moteur(#[from] tantivy::TantivyError),
    #[error("Identifiant absent ou invalide")]
    Identifiant,
    #[error("Plusieurs fiches pour le même identifiant dans un lot")]
    Conflit,
}

pub struct Recherche {
    index: Index,
    lecteur: IndexReader,
    identifiant: Field,
    mots: Field,
    retires: HashSet<Uuid>,
}

impl Recherche {
    pub fn nouvelle() -> Result<Self, Erreur> {
        let mut schema = Schema::builder();
        let identifiant = schema.add_bytes_field("id", INDEXED | STORED);
        let options = TextFieldIndexing::default()
            .set_tokenizer("cap")
            .set_index_option(IndexRecordOption::WithFreqs);
        let mots =
            schema.add_text_field("mots", TextOptions::default().set_indexing_options(options));
        let index = Index::create_in_ram(schema.build());
        index.tokenizers().register(
            "cap",
            TextAnalyzer::builder(SimpleTokenizer::default())
                .filter(RemoveLongFilter::limit(128))
                .filter(AsciiFoldingFilter)
                .filter(LowerCaser)
                .build(),
        );
        let lecteur = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        Ok(Self {
            index,
            lecteur,
            identifiant,
            mots,
            retires: HashSet::new(),
        })
    }

    /// La source fournit les retraits au démarrage puis à chaque lot.
    /// Ils restent prioritaires pendant toute la durée de cet index.
    /// En cas d'erreur, écarter l'index et le reconstruire depuis la source.
    pub fn appliquer(&mut self, fiches: &[Fiche], retraits: &[Uuid]) -> Result<(), Erreur> {
        if fiches.is_empty() && retraits.is_empty() {
            return Ok(());
        }
        // Masquer avant même la validation du reste du lot. Une erreur de
        // publication ne doit pas rendre visible la copie encore dans l'index.
        self.retires.extend(retraits);
        let mut ids = HashSet::with_capacity(fiches.len());
        let admises = fiches.iter().filter(|f| !self.retires.contains(&f.id));
        for fiche in admises.clone() {
            if fiche.id.is_nil() {
                return Err(Erreur::Identifiant);
            }
            if !ids.insert(fiche.id) {
                return Err(Erreur::Conflit);
            }
        }
        if ids.is_empty() && retraits.is_empty() {
            return Ok(());
        }
        // Un seul travailleur par lot. Le budget de segmentation n'est
        // alloué que pendant l'écriture, jamais pour une simple recherche.
        let mut ecriture = self
            .index
            .writer_with_num_threads::<TantivyDocument>(1, 16_000_000)?;
        for id in ids.iter().chain(retraits) {
            ecriture.delete_term(Term::from_field_bytes(self.identifiant, id.as_bytes()));
        }
        for f in admises {
            ecriture.add_document(doc!(
                self.identifiant => f.id.as_bytes().to_vec(),
                self.mots => f.titre.as_str(),
                self.mots => f.texte.as_str()
            ))?;
        }
        ecriture.commit()?;
        self.lecteur.reload()?;
        Ok(())
    }

    /// Recherche littérale de tous les mots, sans interpréter une syntaxe de requête.
    pub fn chercher(&self, saisie: &str) -> Result<Vec<Uuid>, Erreur> {
        let mut analyseur = self.index.tokenizer_for_field(self.mots)?;
        let mut flux = analyseur.token_stream(saisie);
        let mut termes: Vec<Box<dyn Query>> = Vec::new();
        while let Some(mot) = flux.next() {
            let terme = Term::from_field_text(self.mots, &mot.text);
            termes.push(Box::new(TermQuery::new(
                terme,
                IndexRecordOption::WithFreqs,
            )));
        }
        if termes.is_empty() {
            return Ok(Vec::new());
        }
        let vue = self.lecteur.searcher();
        let requete = BooleanQuery::intersection(termes);
        let resultats = vue.search(&requete, &TopDocs::with_limit(20).order_by_score())?;
        let mut ids = Vec::with_capacity(resultats.len());
        for (_, adresse) in resultats {
            let document: TantivyDocument = vue.doc(adresse)?;
            let id = document
                .get_first(self.identifiant)
                .and_then(|v| v.as_bytes())
                .and_then(|octets| Uuid::from_slice(octets).ok())
                .ok_or(Erreur::Identifiant)?;
            if !self.retires.contains(&id) {
                ids.push(id);
            }
        }
        Ok(ids)
    }
}
