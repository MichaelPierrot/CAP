// Adaptateur IPC commun. Une seule réponse par appel, chemins conservés par Rust.
interface Window {
    readonly ipc:{postMessage(message:string):void}
    readonly capConfiguration:Pick<HoteCap,'archive'|'memoriserApparence'|'sombre'|'suivi'|'dernier'|'bibliotheque'|'seule'|'libelles'|'echanges'>
    capDialogue:(id:number,ouvert:boolean)=>void
    capRetour:(id:number,succes:boolean,texte:string|null)=>void
}
const attentes=new Map<number,{ok:(v:string|null)=>void,ko:()=>void,delai:number,minuteur?:number}>()
let numeroAppel=0
// Une trame perdue ne doit pas figer la vue. La décision humaine reste libre.
window.capDialogue=(id,ouvert)=>{
    const a=attentes.get(id)
    if(!a)return
    clearTimeout(a.minuteur)
    if(!ouvert)a.minuteur=setTimeout(()=>window.capRetour(id,false,null),a.delai)
}
window.capRetour=(id,succes,texte)=>{
    const a=attentes.get(id)
    if(!a)return
    clearTimeout(a.minuteur)
    attentes.delete(id)
    if(succes&&(typeof texte==='string'||texte===null))a.ok(texte)
    else a.ko()
}
function transmettre(args:MessageCap|['accueil','retenir'|'apparence',string]){
    return new Promise<string|null>((ok,ko)=>{
        if(numeroAppel>=0xffffffff)throw Error('Ferme puis rouvre Cap.')
        const id=++numeroAppel
        const texte=JSON.stringify({id,args})
        if(new TextEncoder().encode(texte).length>(args[0]==='suivi'?32768:1024))throw Error('Message trop long')
        const delai=args[0]==='secours'?65000:15000
        attentes.set(id,{ok,ko:()=>ko(Error('Opération non confirmée')),delai})
        window.capDialogue(id,false)
        try{window.ipc.postMessage(texte)}
        catch{window.capRetour(id,false,null)}
    })
}
const configuration=window.capConfiguration
const adaptateur:HoteCap={
    protocole:1,cible:Object.freeze({mission:'demo',generation:1}),
    archive:configuration.archive,dernier:configuration.dernier,bibliotheque:configuration.bibliotheque,seule:configuration.seule,
    libelles:configuration.libelles,echanges:configuration.echanges,
    sombre:configuration.sombre,suivi:configuration.suivi,
    apparence:configuration.memoriserApparence?async sombre=>{await transmettre(['accueil','apparence',sombre?'sombre':'clair'])}:undefined,
    retenir:async cle=>{await transmettre(['accueil','retenir',cle])},
    envoyer:transmettre,
    compatible:a=>!configuration.archive&&a==='aarch64',
    exigence:'Mac Apple Silicon'
}
Object.defineProperty(window,'capHote',{value:Object.freeze(adaptateur)})
