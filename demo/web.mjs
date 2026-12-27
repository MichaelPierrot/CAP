// Adaptation de la copie autonome, sans changement du cœur ou de l’interface installée.
import {readFileSync,writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
let s=readFileSync('demo/Essayer-CAP.html','utf8')
function changer(a,b){
    if(s.split(a).length!==2)throw Error('Copie de démonstration incompatible')
    s=s.replace(a,()=>b)
}
changer('<head>','<head><meta name="referrer" content="no-referrer">')
const ancien=s.match(/<aside class="essai".*?<\/aside>/)[0]
changer(ancien,'<aside class="essai" aria-label="Démonstration"><a href="index.html">Accueil</a><span>12 échanges fictifs</span><a href="retour.html" target="_blank" rel="noopener noreferrer">Retour requis après l’essai</a><a href="https://github.com/MichaelPierrot/CAP/blob/main/LICENSE.md" target="_blank" rel="noopener noreferrer">Licence CAP 1.0</a><a href="https://github.com/MichaelPierrot/CAP" target="_blank" rel="noopener noreferrer">Sources</a></aside><noscript>La simulation nécessite JavaScript.</noscript>')
const somme=code=>createHash('sha256').update(code.replace(/\r\n?/g,'\n')).digest('base64')
const avant=s.match(/<script type="module">([\s\S]*?)<\/script>/)[1]
const apres=avant+`;\n// Le bouton de la page web joue le rôle de la couverture.\ndocument.querySelector('#entrer').click()\nconst rubriqueWeb=document.querySelector('.row')\nif(rubriqueWeb?.textContent.trim().startsWith('Échanges')) rubriqueWeb.click()\n`
changer(avant,apres)
changer("script-src 'sha256-"+somme(avant)+"'","script-src 'sha256-"+somme(apres)+"'")
writeFileSync(process.argv[2]??'docs/essai.html',s,{flag:'wx'})
