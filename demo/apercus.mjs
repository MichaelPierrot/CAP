// Les deux exemples Rust travaillent sur des données fictives, hors ligne.
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {execFileSync} from 'node:child_process'
import {page} from '../mobile/page.mjs'

const dossier=process.argv[2]
if(!dossier)throw Error('Indiquer un dossier de sortie existant sans les trois aperçus.')
const exemple=(paquet,nom,input)=>execFileSync('cargo',[
    'run','--quiet','--offline','--locked','-p',paquet,
    '--no-default-features','--features','sqlite-integree','--example',nom
],{input})
function illustrer(nom,input){
    execFileSync('python3',['-I','-B','demo/'+nom+'.py',join(dossier,nom+'.html')],{input})
}
illustrer('intervenants',exemple('cap-coeur','contributions'))
illustrer('poursuivre',exemple('cap-bibliotheque','poursuivre',readFileSync('demo/fiche.json')))
const mobile=page(true).replace('<footer>', '<footer><a style="color:inherit" href="index.html">Accueil de CAP</a>')
writeFileSync(join(dossier,'mobile.html'),mobile,{flag:'wx'})
