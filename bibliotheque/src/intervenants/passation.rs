//! « Poursuivre avec… » prépare une sélection à relire localement.
//! Aucun transfert. Le destinataire est choisi par l'hôte après autorisation.
use super::{Decision, Registre, Resultat, connexion, empreinte, exiger, lire, temoin};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub struct Proposition {
    autorite: String,
    cible: Uuid,
    id: Uuid,
    empreinte: String,
    texte: Vec<u8>,
    manques: u32,
}
#[derive(Serialize)]
pub struct Bilan {
    pub lecture_declaree: bool,
    pub manques_attendus: u32,
    pub manques_signales: u32,
    pub ecart: bool,
}
pub struct Recu {
    pub(super) autorite: String,
    pub(super) id: Uuid,
    pub(super) empreinte: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Accuse {
    format: u32,
    envoi: Uuid,
    paquet: String,
    lecture_declaree: bool,
    manques_signales: u32,
}

/// Seules les versions actives sélectionnées sont projetées, jamais les
/// comptes, noms des éléments manquants, droits, liens ou justificatifs.
/// Le texte libre peut contenir des données privées, à relire avant partage.
pub fn poursuivre(
    garde: &Path,
    dir: &Path,
    cible: Uuid,
    selection: &[String],
) -> Resultat<Proposition> {
    exiger(!selection.is_empty() && selection.len() <= 16)?;
    let autorite = temoin::reference(garde)?;
    let (a, copie) = lire(&connexion(dir, false)?, &autorite)?;
    exiger(a.personnes.contains_key(&cible))?;
    let cadre = a.cadre();
    let registre = Registre::restaurer(&cadre, &copie.contenu, &a.donnees)?;
    let actifs = registre.vue(&[])?;
    let mut morceaux = Vec::new();
    let mut manques = 0;
    for (i, s) in selection.iter().enumerate() {
        exiger(!selection[..i].contains(s))?;
        let t = actifs
            .iter()
            .flat_map(|x| &x.traces)
            .find(|t| t.empreinte == s)
            .ok_or("Version indisponible")?;
        let f = t.fiche;
        manques += f.pieces_absentes.len() as u32;
        morceaux.push(
            serde_json::json!({"revision":f.revision,"resultat":f.resultat,
              "references_citees":f.references.len(),"elements_absents":f.pieces_absentes.len(),
              "couverture":f.couverture,"suite_proposee":f.suite}),
        );
    }
    let id = Uuid::new_v4();
    let texte = serde_json::to_vec_pretty(&serde_json::json!({"format":1,"envoi":id,
        "type":"extraits_declaratifs","documents_fournis":0,"extraits":morceaux}))?;
    exiger(temoin::reference(garde)? == autorite)?;
    Ok(Proposition {
        autorite,
        cible,
        id,
        empreinte: empreinte(&texte),
        texte,
        manques,
    })
}

impl Proposition {
    /// L'hôte doit présenter à nouveau le destinataire et la sélection.
    pub fn relire(&self, garde: &Path, dir: &Path, cible: Uuid) -> Resultat<(&[u8], &str)> {
        exiger(self.cible == cible && self.autorite == temoin::reference(garde)?)?;
        lire(&connexion(dir, false)?, &self.autorite)?;
        Ok((&self.texte, &self.empreinte))
    }

    /// Enregistre une déclaration liée à ce paquet exact, jamais une
    /// preuve de lecture, un droit ou une décision de l'utilisateur.
    pub fn accuser(
        &self,
        garde: &Path,
        dir: &Path,
        cible: Uuid,
        reponse: &[u8],
    ) -> Resultat<Bilan> {
        exiger(reponse.len() <= 1024)?;
        let a: Accuse = serde_json::from_slice(reponse)?;
        exiger(
            a.format == 1
                && a.envoi == self.id
                && a.paquet == self.empreinte
                && cible == self.cible,
        )?;
        let bilan = Bilan {
            lecture_declaree: a.lecture_declaree,
            manques_attendus: self.manques,
            manques_signales: a.manques_signales,
            ecart: a.manques_signales != self.manques,
        };
        let recu = Recu {
            autorite: self.autorite.clone(),
            id: self.id,
            empreinte: empreinte(&serde_json::to_vec(&(cible, a))?),
        };
        temoin::modifier(garde, dir, Decision::Reception(&recu))?;
        Ok(bilan)
    }
}
