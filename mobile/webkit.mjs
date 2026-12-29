// Ce test ne donne l’accord que sur son propre banc, avec un numéro lu par WebKit.
import {spawn} from 'node:child_process'
import {createInterface} from 'node:readline'
import {fileURLToPath} from 'node:url'
import {once} from 'node:events'
import {ouvrir,codeQR} from './banc.mjs'
let attendu,accord=false,termine=false
const banc=await ouvrir(n=>{attendu=n})
try{
    const qr=codeQR(banc.lien)
    const programme=fileURLToPath(new URL('./webkit.swift',import.meta.url))
    const enfant=spawn('swift',[programme,...process.argv.slice(2)],{stdio:['pipe','pipe','inherit'],timeout:60000})
    const fin=once(enfant,'close')
    enfant.stdin.on('error',()=>{})
    enfant.stdin.end(qr.adresse+'\n')
    const lignes=createInterface({input:enfant.stdout})
    lignes.on('line',s=>{
        if(attendu && s===attendu)accord=banc.confirmer(s)
        if(s==='Parcours terminé')termine=true
        if(s.startsWith('Échec étape'))console.error(s)
    })
    const [statut]=await fin
    if(statut!==0 || !accord || !termine || banc.verifier()!=='ferme')throw Error('Échec WebKit')
    console.log('WebKit · Association, recherche, modes, choix, retour, pause, arrêt et fermeture vérifiés.')
}finally{await banc.fermer()}
