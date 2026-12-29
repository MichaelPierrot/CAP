// Uniquement des exemples en mémoire. Aucun adaptateur vers le suivi personnel.
export function missions(){
    const liste=[
        {titre:"Atlas des littoraux",etat:"À décider",sujet:"Comparer les contours du rivage sur deux éditions de l’atlas.",suite:"Les deux planches sont réunies. Il reste à choisir celle qui servira de référence.",question:"Retenir la carte de 1929 pour la comparaison ?"},
        {titre:"Inventaire des phares",etat:"En cours",sujet:"Repérer les feux encore en service sur la côte.",suite:"Six notices ont été rapprochées de la carte. Vérifier la dernière notice avant de poursuivre."},
        {titre:"Carnets de terrain",etat:"En pause",sujet:"Classer les observations par lieu et par saison.",suite:"Le carnet du printemps est classé. Reprendre à la page 14 du carnet d’été."},
        {titre:"Herbier des dunes",etat:"En cours",sujet:"Préparer les légendes des planches botaniques.",suite:"Les graminées sont identifiées. Rapprocher les deux photographies de l’oyat."}
    ].map((m,id)=>({...m,id,revision:1}))
    function lire(){return liste.map(m=>({...m}))}
    function agir({id,revision,choix}){
        if(!Number.isSafeInteger(id))return false
        const m=liste[id]
        if(!m || m.revision!==revision)return false
        if(m.etat==='À décider' && ['Accepter','Refuser','Demander une correction'].includes(choix)){
            m.avis=choix
            m.etat='Avis enregistré'
        }else if(m.etat==='En cours' && choix==='Mettre en pause'){
            m.etat='Pause à vérifier'
        }else if(['En cours','En pause','Pause à vérifier'].includes(m.etat) && choix==='Demander l’arrêt'){
            m.etat='Arrêt à vérifier'
        }else return false
        m.revision++
        return true
    }
    return {lire,agir}
}
