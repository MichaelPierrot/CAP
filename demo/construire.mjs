// Depuis la racine après npm test. Les fichiers intermédiaires restent sous target.
import {readFileSync as lire,writeFileSync as ecrire,mkdtempSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
const texte=p=>lire(p,'utf8')
const dossier=mkdtempSync('target/essai-'), fichier=join(dossier,'page.html')
const adaptateur=join(dossier,'simulation.js')
ecrire(adaptateur,texte('demo/simulation.js')+'\n;\n'+texte('target/ui/bureau/hote.js'))
execFileSync(process.execPath,['ui/assembler.mjs',fichier,'target/ui',adaptateur,'0.3.4'])
const projet='https://github.com/MichaelPierrot/CAP'
const lien=(url,libelle)=>'<a target="_blank" rel="noopener noreferrer" href="'+projet+url+'">'+libelle+'</a>'
const bandeau='<aside class="essai" aria-label="Démonstration"><span>12 échanges fictifs · Essayer « soleil »</span>'+lien('/issues/new?template=retour.yml','Retour requis après l’essai')+lien('/blob/main/LICENSE.md','Licence CAP 1.0')+lien('/tree/main','Sources')+'</aside>'
const css='.essai{display:flex;flex-wrap:wrap;justify-content:center;align-items:center;gap:.32rem 1.3rem;font:400 .94rem/1.35 var(--ui);padding:.75rem 3.5rem .75rem 1rem;min-height:3.4rem;flex:none;border-bottom:1px solid var(--line);text-align:center}.essai a{color:inherit;text-underline-offset:.2em}.essai span{font-weight:600}@media(max-width:570px){.essai{font-size:.83rem;gap:.28rem .7rem}.essai span{width:100%}}'
let html=texte(fichier)
const original=html.match(/<script type="module">([\s\S]*?)<\/script>/)[1]
const code=original.replace(/ajout\(details, 'p', 'ChatGPT[\s\S]*?(?=const barre = ajout\(liste, 'nav'\))/, "ajout(details, 'p', 'Conversation entièrement fictive. Aucune adresse d’origine ni information personnelle.');\n                    ")
    .replace('Les exercices, diagnostics et validations sont conservés à part. Leur contenu est exclu de la recherche.','Ce bilan recompte les échanges fictifs dans cette page.')
    .replace('Les anciens projets, leurs consignes et leurs pièces restent à leur emplacement. Seul l’inventaire privé les référence.','Aucun compte ni dossier personnel n’est consulté.')
    .replace('Fichier texte · copie vérifiée','Fichier texte · exemple fictif')
    .replace('conversations dans cette copie. Couverture générale non vérifiée.','conversations fictives dans cette démonstration.')
    .replace('Échanges en lecture seule','Démonstration · Échanges fictifs')
    .replace('Les pièces disponibles sont vérifiées avant affichage. Les lectures automatiques restent à vérifier.','La recherche est simulée dans le navigateur. Les pièces sont fictives.')
if(code.includes('https://chatgpt.com/c/')||!code.includes('Conversation entièrement fictive.'))throw Error('Adaptation de la provenance à contrôler')
const empreinte=createHash('sha256').update(code.replace(/\r\n?/g,'\n')).digest('base64')
html=html.replace(original,()=>code).replace(/script-src 'sha256-[^']+'/,()=> "script-src 'sha256-"+empreinte+"'")
    .replace('<title>Cap</title>','<title>CAP · Démonstration sur données fictives</title>')
    .replace('</style>',css+'</style>').replace('<body>','<body>'+bandeau)
ecrire(process.argv[2]??'demo/Essayer-CAP.html',html,{flag:'wx'})
