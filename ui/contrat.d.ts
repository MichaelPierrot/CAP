// Le relais conserve le dernier mot sur l’admission de chaque ordre.
// Aucun chemin, accès fichier ou lancement arbitraire depuis le document.
type OrdreCap='pause'|'reprendre'|'arreter'|'lire'
type MessageCap=
    | ['suivi','liste'|'sauvegarder']
    | ['suivi','restaurer',string]
    | ['suivi','enregistrer',string]
    | ['echanges','domaines'|'bilan']
    | ['echanges','ouvrir',string,string,string,string]
    | ['echanges','liste'|'lire',string,string,string]
    | ['bibliotheque','liste']
    | ['bibliotheque','chercher'|'fiche',string]
    | ['v1','lire']
    | ['v1','arreter',string,string]
    | ['v1','pause'|'reprendre',string,string,string,string,string?]
    | ['secours','kit'|'choisir']
    | ['secours','tester'|'restaurer',string]

interface HoteCap {
    readonly protocole: 1
    readonly cible: Readonly<{mission:string,generation:number}>
    readonly archive?:boolean
    readonly bibliotheque?:boolean
    readonly seule?:boolean
    readonly echanges?:boolean
    readonly libelles?:readonly [id:string,original:string,affichage:string][]|null
    readonly memoriserApparence?:boolean
    readonly sombre?:boolean
    readonly suivi?:boolean
    apparence?(sombre:boolean):Promise<void>
    readonly dernier?:string|null
    retenir?(cle:string):Promise<void>
    envoyer(message:MessageCap):Promise<string|null>
    // L’hôte contrôle les contraintes natives, y compris à la restauration.
    compatible(architecture:unknown):boolean
    readonly exigence:string
}
interface Window {readonly capHote:HoteCap}
