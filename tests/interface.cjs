const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict')
const test=require('node:test')
const html=process.argv[2]?fs.readFileSync(process.argv[2],'utf8'):null
const commun=html?html.match(/\/\*interface-commune\*\/([\s\S]*?)<\/script>/)[1]:fs.readFileSync('target/ui/ui/app.js','utf8')
const source=html?html.match(/<script type="module">([\s\S]*?)<\/script>/)[1]:fs.readFileSync('target/ui/bureau/hote.js','utf8')+'\n'+commun
const base={protocole:1,continuite:true,etat:'consultation',revision:3,generation:1,contact:null,
dossier:{mission:'demo',titre:'Dossier',profil:[{m:10,p:1}]},rapport:'test',sources:[],journal:[],recu:{obtenue:1},finSuivi:'',suivi:'inconnu'}
function env(x=base,autreHote,accueil=false){
  const fields={},messages=[]
  const elem=()=>{
    const classes=new Set()
    return {value:'',focus(){this.focused=true},style:{setProperty(n,v){this[n]=v}},className:'',children:[],append(a){this.children.push(a)},
      prepend(a){this.children.unshift(a)},setAttribute(n,v){this[n]=v},removeAttribute(n){delete this[n]},replaceChildren(){this.children=[]},
      querySelectorAll:()=>[],querySelector(){return this},addEventListener(){},after(){},scrollIntoView(){},
      classList:{contains:s=>classes.has(s),toggle(s,v=!classes.has(s)){if(v)classes.add(s);else classes.delete(s);return v}},
      getBoundingClientRect:()=>({bottom:48,left:16,width:0}),setCustomValidity(v){this.validity=v},reportValidity(){}}
  }
  const field=id=>fields[id]??=elem()
  for(const id of ['assistant','dropdown','espace','incident','recherches'])field(id).hidden=true
  field('installer').disabled=true
  const minuteries=new Map()
  let numero=0
  const contexte={crypto:require('node:crypto').webcrypto,TextEncoder,queueMicrotask,setTimeout(fn,ms){minuteries.set(++numero,{fn,ms});return numero},clearTimeout(n){minuteries.delete(n)},document:{getElementById:field,createElement:elem,documentElement:{...elem(),hasAttribute(n){return n in this},clientWidth:1090},body:elem(),addEventListener(){}},window:{innerHeight:790,addEventListener(){}},
  }
  const reponse=(args,y)=>args[0]==='secours'&&['choisir','kit'].includes(args[1])?y:JSON.stringify(y)
  if(autreHote){
    contexte.window.capHote={...autreHote,envoyer:args=>new Promise((ok,ko)=>messages.push({args,ok:y=>ok(reponse(args,y)),ko}))}
  }else{
    contexte.window.capConfiguration={archive:false,dernier:null}
    contexte.window.ipc={postMessage(texte){
      const {id,args}=JSON.parse(texte)
      const retour=(ok,y)=>contexte.window.capRetour(id,ok,y)
      if(args[0]==='accueil'){retour(true,null);return}
      messages.push({id,args,ok:y=>retour(true,reponse(args,y)),ko:()=>retour(false,null)})
    }}
  }
  vm.runInNewContext(autreHote?commun:source,contexte)
  if(autreHote?.seule)queueMicrotask(()=>messages[0].ok(x))
  else messages[0].ok(x)
  setImmediate(()=>{field('entrer').onclick();if(!accueil)field('catalogue').children[0]?.onclick()})
  const confirmer=()=>field('oui').onclick?.()
  return {field,messages,confirmer,minuteries,w:contexte.window}
}
const attendre=()=>new Promise(r=>setImmediate(r))
const pause={...base,etat:'pause',revision:4}
const arrets=a=>a.messages.filter(x=>x.args[1]==='arreter').length
const stop=a=>{a.field('stop').onclick();a.confirmer()}
for(const avant of [true,false])test('I1 arrêt pendant pause, réponse avant confirmation '+avant,async()=>{
 const a=env();await attendre()
 a.field('pause').onclick();a.field('stop').onclick()
 if(avant){a.messages[1].ok(pause);await attendre()}
 a.confirmer();a.confirmer()
 assert.equal(arrets(a),1)
 a.messages[2].ok({...pause,etat:'arrêt',arret:{transmis:true,interdit:true,controle:false}})
 await attendre()
 if(!avant){a.messages[1].ok(pause);await attendre()}
 assert.equal(a.field('statut').textContent,'Départs interdits')
 assert.match(a.field('alerte').textContent,/Interdiction enregistrée/)
 assert.equal(a.field('reprendre').disabled,true)
})
test('I2 lecture tardive après erreur et lecture sans confirmation',async()=>{
 const a=env(pause);await attendre()
 a.field('actualiser').onclick();stop(a)
 a.messages[2].ko(Error());await attendre()
 const msg=a.field('alerte').textContent
 assert.match(msg,/Arrêt non confirmé/)
 a.messages[1].ok(pause);await attendre()
 assert.equal(a.field('alerte').textContent,msg)
 a.field('actualiser').onclick();a.messages[3].ok(pause);await attendre()
 assert.equal(a.field('reprendre').disabled,true)
 assert.match(a.field('alerte').textContent,/Arrêt non confirmé/)
})
test('I3 fragment sans PID ignoré',async()=>{
 const a=env({...base,finSuivi:'fragment absent à 123 UTC, ordre=100 UTC, observation=ESRCH'})
 await attendre();assert.match(a.field('suivi').textContent,/non vérifiable/)
})
test('I4 refus explicite de reprise en lecture',async()=>{
 const a=env(pause);await attendre()
 a.field('reprendre').onclick();a.field('actualiser').onclick();a.confirmer()
 assert.match(a.field('alerte').textContent,/non transmise/)
 assert.equal(a.messages.length,2)
})
test('I5 lecture ancienne',async()=>{
 const a=env(pause);await attendre()
 a.field('actualiser').onclick();a.messages[1].ok({...base,revision:1});await attendre()
 assert.match(a.field('alerte').textContent,/ancienne/);assert.equal(a.field('reprendre').disabled,true)
})
test('Interdiction conservée malgré une vue indisponible',async()=>{
 const a=env(pause);await attendre();stop(a)
 a.messages[1].ok({protocole:1,vueIndisponible:true,arret:{transmis:true,interdit:true,controle:false}})
 await attendre();assert.match(a.field('alerte').textContent,/Interdiction enregistrée/)
 assert.equal(a.field('reprendre').disabled,true)
})
test('Repère incohérent, seul arrêt disponible',async()=>{
 const a=env({...pause,continuite:false});await attendre()
 assert.equal(a.field('reprendre').disabled,true);assert.equal(a.field('pause').disabled,true)
 assert.equal(a.field('stop').disabled,false)
})
test('Réponse en échec après mutation acquise',async()=>{
 const a=env();await attendre()
 a.field('pause').onclick();a.messages[1].ok({protocole:1,vueIndisponible:true,effetAcquis:{action:'pause',revision:4}})
 await attendre();assert.match(a.field('alerte').textContent,/révision 4/);assert.equal(a.field('reprendre').disabled,true)
})
test('Décision supplantée, reprise inaccessible',async()=>{
 const a=env(pause);await attendre()
 a.field('reprendre').onclick();a.confirmer()
 a.messages[1].ok({...base,revision:5,etat:'arrêt',continuite:false,interdictionVerifiee:true,effetAcquis:{action:'reprendre',revision:5,supplante:true}})
 await attendre()
 assert.equal(a.field('statut').textContent,'Départs interdits')
 assert.equal(a.field('reprendre').disabled,true)
 assert.match(a.field('alerte').textContent,/Interdiction enregistrée/)
})
const bilan={operation:'DEMO-DOC-01',tentative:'DEMO-T01',effet:'rattache',revision:4,autorite:'concordante',arret:false,restauration:false,relance:false}
test('Copie restaurée sans reprise, même après actualisation',async()=>{
 const x={...pause,bilan:{...bilan,restauration:true,autorite:'restauration'}}
 const a=env(x);await attendre()
 assert.match(a.field('autorite').textContent,/consultation seule/)
 assert.equal(a.field('reprendre').disabled,true)
 a.field('actualiser').onclick();a.messages[1].ok(x);await attendre()
 assert.equal(a.field('pause').disabled,true)
 assert.equal(a.messages.every(m=>m.args[1]==='lire'),true)
})
test('Intention seule, aucun renvoi',async()=>{
 const a=env({protocole:1,vueIndisponible:true,bilan:{...bilan,autorite:'discordante',effet:'intention_seule'}})
 await attendre()
 assert.match(a.field('incident').textContent,/sans reçu/)
 assert.equal(a.field('incident').hidden,false)
 assert.equal(a.messages.length,1)
})
test('Réservation et validation manquante sans perte du reçu',async()=>{
 for(const autorite of ['reservation','sans_confirmation']){
   const a=env({...pause,bilan:{...bilan,autorite}});await attendre()
   assert.match(a.field('bilan').textContent,/document est enregistré/)
   assert.equal(a.field('reprendre').disabled,true)
   assert.equal(a.field('stop').disabled,false)
 }
})
test('Frein visible après lecture impossible, même après retour d’une vue plus ancienne',async()=>{
 const a=env(pause);await attendre()
 a.field('actualiser').onclick()
 a.messages[1].ok({protocole:1,vueIndisponible:true,bilan:{...bilan,effet:'incertain',arret:true,autorite:'arret'}})
 await attendre();assert.match(a.field('statut').textContent,/bloqués/)
 a.field('actualiser').onclick();a.messages[2].ok(pause)
 await attendre();assert.equal(a.field('reprendre').disabled,true)
 assert.match(a.field('alerte').textContent,/incohérente/)
})
const dossierCap='a'.repeat(64)
async function essaiSecours(a,libre=true,architecture='aarch64'){
 const f=a.field
 f('secours').onclick()
 assert.equal(f('installer').disabled,true)
 const choix=f('selection').onclick()
 a.messages.at(-1).ok('Dossier.cap');await choix
 f('reference').value='x'.repeat(64);f('reference').oninput();assert.equal(f('essayer').disabled,true)
 f('reference').value=dossierCap;f('reference').oninput()
 const test=f('essayer').onclick()
 assert.equal(f('installer').disabled,true)
 a.messages.at(-1).ok({sha256:dossierCap,architecture,destinationLibre:libre,bilan:{...bilan,restauration:true}})
 await test
}
test('Assistant disponible sans dossier, sélection puis nouvelle vérification obligatoire',async()=>{
 const a=env({protocole:1,vueIndisponible:true});await attendre();await essaiSecours(a)
 assert.equal(a.field('installer').disabled,false)
 a.field('reference').value='b'.repeat(64);a.field('reference').oninput()
 await a.field('installer').onclick()
 assert.equal(a.messages.length,3);assert.equal(a.field('installer').disabled,true)
})
test('Le test sur un Mac déjà équipé ne propose aucun remplacement',async()=>{
 const a=env();await attendre();await essaiSecours(a,false)
 await a.field('installer').onclick()
 assert.equal(a.messages.length,3);assert.match(a.field('diagnostic').textContent,/Aucun remplacement/)
})
for(const x of [{annule:true},{publie:true,durabiliteConfirmee:false}])test('Aucune répétition sur annulation ou panne '+JSON.stringify(x),async()=>{
 const a=env();await attendre();await essaiSecours(a)
 const fin=a.field('installer').onclick()
 await a.field('installer').onclick()
 a.messages.at(-1).ok(x);await fin
 assert.equal(a.field('installer').disabled,true)
 assert.equal(a.messages.filter(m=>m.args[1]==='restaurer').length,1)
})
test('Reprise locale liée à la nouvelle installation uniquement',async()=>{
 for(const id of [undefined,'a'.repeat(24)]){
  const a=env({...pause,sessionLocale:id,bilan:{...bilan,restauration:true,autorite:'retablie'}});await attendre()
  assert.equal(a.field('reprendre').disabled,!id)
  if(id){a.field('reprendre').onclick();a.confirmer();assert.equal(a.messages.at(-1).args[6],id)}
 }
})

test('Un écart après rétablissement reste explicite et interdit les commandes',async()=>{
 for(const autorite of ['reservation','sans_confirmation']){
  const a=env({...pause,bilan:{...bilan,restauration:true,autorite}});await attendre()
  assert.match(a.field('alerte').textContent,autorite==='reservation'?/réservée/:/sans confirmation/)
  assert.equal(a.field('reprendre').disabled,true)
  assert.equal(a.field('pause').disabled,true)
  assert.equal(a.field('stop').disabled,false)
 }
})
test('L’assistant explique la limite de compatibilité et ne propose aucune installation Intel',async()=>{
 const a=env();await attendre();await essaiSecours(a,true,'x86_64')
 assert.match(a.field('diagnostic').textContent,/Apple Silicon/)
 assert.equal(a.field('installer').disabled,true)
})

test('Le kit voisin ne reçoit aucun chemin et exige sa propre preuve',async()=>{
 const a=env();await attendre();await essaiSecours(a)
 const choix=a.field('kit').onclick()
 assert.equal(a.field('installer').disabled,true)
 assert.equal(a.field('reference').value,'')
 assert.equal(JSON.stringify(a.messages.at(-1).args),'["secours","kit"]')
 a.messages.at(-1).ok('Dossier.cap');await choix
 assert.equal(a.field('essayer').disabled,true)
 await a.field('installer').onclick()
 assert.equal(a.messages.at(-1).args[1],'kit')
})
test('Kit absent, la sélection manuelle reste proposée sans autoriser la restauration',async()=>{
 const a=env();await attendre();a.field('secours').onclick()
 const choix=a.field('kit').onclick();a.messages.at(-1).ko(Error());await choix
 assert.match(a.field('diagnostic').textContent,/choisir un fichier/)
 assert.equal(a.field('selection').disabled,false)
 assert.equal(a.field('installer').disabled,true)
})

test('Registre masqué, dernière lecture seule au premier affichage et aucun doublon',async()=>{
 const ligne=operation=>({id:{mission:'m',generation:1,destination:'d',operation,tentative:'t'},etat:'incertain'})
 const a=env({...base,operations:{observations:2048,lignes:Array(2048).fill(ligne('ancien'))}})
 await attendre()
 const liste=a.field('observations')
 assert.equal(liste.children.length,0)
 assert.match(a.field('resumeRegistre').textContent,/2048/)
 a.field('actualiser').onclick()
 a.messages.at(-1).ok({...base,operations:{observations:1,lignes:[ligne('nouveau')]}})
 await attendre()
 a.field('vue').value='continuite';a.field('vue').onchange()
 assert.equal(liste.children.length,1)
 assert.match(liste.children[0].children[0].textContent,/nouveau/)
 a.field('vue').value='synthese';a.field('vue').onchange()
 a.field('vue').value='continuite';a.field('vue').onchange()
 assert.equal(liste.children.length,1)
 a.field('actualiser').onclick()
 a.messages.at(-1).ok({...base,operations:{observations:0,lignes:[]}})
 await attendre()
 assert.equal(liste.children.length,0)
})
test('Vue indisponible, détails en attente annulés et interdiction immédiate',async()=>{
 const a=env({...base,operations:{observations:1,lignes:[{id:{operation:'ancien'}}]}})
 await attendre()
 a.field('actualiser').onclick()
 a.messages.at(-1).ok({protocole:1,vueIndisponible:true,bilan:{arret:true,autorite:'arret',effet:'incertain'}})
 await attendre()
 assert.equal(a.field('pause').disabled,true)
 a.field('vue').value='continuite';a.field('vue').onchange()
 assert.equal(a.field('observations').children.length,0)
 assert.match(a.field('resumeRegistre').textContent,/indisponible/)
})

test('Le choix manuel reste unique et prépare la saisie de la référence',async()=>{
 const a=env();await attendre();const f=a.field
 f('secours').onclick()
 const choix=f('selection').onclick()
 await f('selection').onclick();await f('kit').onclick()
 assert.equal(a.messages.length,2)
 assert.equal(JSON.stringify(a.messages.at(-1).args),'["secours","choisir"]')
 assert.equal(f('fermer').disabled,true)
 a.messages.at(-1).ok('Dossier.CAP');await choix
 assert.equal(f('fichier').textContent,'Dossier.CAP')
 assert.equal(f('reference').focused,true)
 assert.equal(f('essayer').disabled,true)
 assert.equal(f('installer').disabled,true)
})
for(const [cas,retour] of [['annulation',null],['chemin inattendu','/tmp/Dossier.cap'],['chemin Windows','C:\\tmp\\Dossier.cap'],['fichier incompatible','Dossier.zip']])
test('Choix manuel après vérification, preuve invalidée sur '+cas,async()=>{
 const a=env();await attendre();await essaiSecours(a);const f=a.field
 assert.equal(f('installer').disabled,false)
 const choix=f('selection').onclick()
 assert.equal(f('installer').disabled,true)
 a.messages.at(-1).ok(retour);await choix
 assert.equal(f('fichier').textContent,'Aucun fichier')
 assert.equal(f('reference').value,'')
 assert.equal(f('selection').focused,true)
 assert.match(f('diagnostic').textContent,retour===null?/annulée/:/impossible/)
 f('reference').value=dossierCap;f('reference').oninput()
 await f('essayer').onclick();await f('installer').onclick()
 assert.equal(f('essayer').disabled,true)
 assert.equal(f('installer').disabled,true)
 assert.equal(a.messages.length,4)
})

const hoteTest={protocole:1,cible:{mission:'essai',generation:2},compatible:a=>a==='x86_64',exigence:'Hôte de test'}
const autre={...base,generation:2,dossier:{...base.dossier,mission:'essai',titre:'Autre dossier'}}
test('Hôte simulé sans WebKit, cible et révision fournies par le contrat',async()=>{
 const a=env(autre,hoteTest);await attendre()
 assert.equal(a.field('titre').textContent,'Autre dossier')
 assert.equal(a.field('pause').disabled,false)
 const ordre=a.field('pause').onclick()
 assert.deepEqual(Array.from(a.messages.at(-1).args).slice(0,5),['v1','pause','essai','2','3'])
 a.messages.at(-1).ok({...autre,etat:'pause',revision:4});await ordre
 assert.equal(a.field('reprendre').disabled,false)
 await essaiSecours(a,true,'x86_64')
 assert.equal(a.field('installer').disabled,false)
})
for(const x of [{...autre,generation:1},{...autre,dossier:base.dossier},{...autre,revision:0}])
 test('Contrat incohérent, vue refusée '+[x.generation,x.dossier.mission,x.revision].join('/'),async()=>{
  const a=env(x,hoteTest);await attendre()
  assert.match(a.field('alerte').textContent,/non vérifiable/)
  assert.equal(a.field('pause').disabled,true)
  a.field('pause').onclick();stop(a);await attendre()
  assert.equal(a.messages.length,1)
 })
test('Recherche vide de résultats, l’arrêt du dossier ouvert reste accessible',async()=>{
 const a=env();await attendre()
 a.field('missions').onclick();a.field('recherche').value='xyz';a.field('recherche').oninput()
 assert.equal(a.field('autres').children[0].textContent,'Aucun résultat.')
 assert.equal(a.field('espace').hidden,false)
 stop(a);assert.equal(arrets(a),1)
})
test('Interface commune hors ligne, polices locales et choix manuel clair et sombre',()=>{
 const css=html?html.match(/<style>([\s\S]*?)<\/style>/)[1]:fs.readFileSync('ui/style.css','utf8')
 assert.doesNotMatch(commun,/webkit|Apple Silicon|macOS|\.messageHandlers/)
 assert.doesNotMatch(css,/apple-system|BlinkMacSystemFont|url\(https?:/)
 assert.match(css,/--fond:light-dark\(#fff,#000\);--encre:light-dark\(#000,#fff\);color-scheme:light/i)
 assert.match(css,/:root\[data-sombre\]\{color-scheme:dark\}/)
 assert.doesNotMatch(css,/prefers-color-scheme|filter:\s*invert/)
 assert.match(css,/Libre Baskerville/)
 assert.match(css,/Source Sans 3/)
 if(html){
  assert.equal((css.match(/data:font\/woff2;base64,/g)||[]).length,3)
  assert.equal((html.match(/SIL OPEN FONT LICENSE Version 1\.1/g)||[]).length,2)
  assert.doesNotMatch(html,/\{\{VERSION\}\}/)
 }
})
test('L’arrêt d’un autre dossier ne neutralise pas celui du dossier ouvert',async()=>{
 const a=env(autre,hoteTest);await attendre()
 a.field('actualiser').onclick()
 a.messages.at(-1).ok({...base,etat:'arrêt',arret:{interdit:true}});await attendre()
 assert.equal(a.field('pause').disabled,true)
 assert.equal(a.field('stop').disabled,false)
 stop(a)
 assert.deepEqual(Array.from(a.messages.at(-1).args),['v1','arreter','essai','2'])
})
const operationTest=(mission,generation,etat='incertain')=>({id:{mission,generation,destination:'ici',operation:'suivi',tentative:'T1'},etat})
const plusieurs={...base,operations:{observations:4,lignes:[operationTest('atlas',1),operationTest('atlas',2),operationTest('atlas',1,'rattache'),operationTest('demo',1)]}}
test('Accueil réel, regroupement par mission et génération, dernière ouverture persistée',async()=>{
 const memoire=[]
 const a=env(plusieurs,{...hoteTest,cible:{mission:'demo',generation:1},dernier:'atlas:2',retenir:async k=>memoire.push(k)},true)
 await attendre()
 const f=a.field, liste=f('catalogue')
 assert.equal(liste.children.length,3)
 assert.match(liste.children[0].children[0].children[0].textContent,/atlas · génération 2/)
 liste.children[2].onclick()
 assert.equal(f('fiche').hidden,true)
 assert.equal(f('extrait').hidden,false)
 assert.equal(f('lignesExtrait').children.length,3)
 assert.match(f('detailExtrait').textContent,/vérifier/)
 f('pause').onclick();stop(a);assert.equal(a.messages.length,1)
 f('retour').onclick()
 assert.equal(memoire[0],'atlas:1')
 assert.match(liste.children[0].children[0].children[0].textContent,/atlas · génération 1/)
 f('filtre').value='generation 2';f('filtre').oninput();assert.equal(liste.children.length,1)
 f('filtre').value='inconnu';f('filtre').oninput();assert.equal(f('aucune').hidden,false)
 f('filtre').value='Dossier';f('filtre').oninput();liste.children[0].onclick()
 assert.equal(f('fiche').hidden,false)
 assert.equal(memoire[1],'demo:1')
})
test('Le retrait du registre au rafraîchissement ferme la fiche devenue indisponible',async()=>{
 const a=env(plusieurs,undefined,true);await attendre()
 a.field('catalogue').children[1].onclick()
 a.field('actualiser').onclick();a.messages.at(-1).ok(base);await attendre()
 assert.equal(a.field('extrait').hidden,true)
 assert.equal(a.field('catalogue').children.length,1)
})
test('Lecture de copie, aucun ordre même si la vue annonce la continuité',async()=>{
 const a=env({...autre,capture:1000},{...hoteTest,archive:true});await attendre()
 for(const n of ['pause','reprendre','stop','installer'])assert.equal(a.field(n).hidden,true)
 a.field('pause').onclick();stop(a);a.field('installer').onclick()
 assert.equal(a.messages.length,1)
 assert.match(a.field('limite').textContent,/historique/)
})
test('Accueil sans copie puis première vérification en mémoire',async()=>{
 const a=env({protocole:1,vueIndisponible:true,archiveVide:true},{...hoteTest,archive:true},true)
 await attendre();const f=a.field
 assert.match(f('portee').textContent,/empreinte/)
 f('secours').onclick()
 const choisir=f('selection').onclick();a.messages.at(-1).ok('Dossier.cap');await choisir
 f('reference').value=dossierCap;f('reference').oninput()
 const examiner=f('essayer').onclick();a.messages.at(-1).ok({archiveOuverte:true});await attendre()
 assert.equal(a.messages.at(-1).args[1],'lire')
 a.messages.at(-1).ok({...autre,capture:1000});await examiner
 assert.equal(f('catalogue').children.length,1)
 assert.equal(f('assistant').hidden,true)
 assert.equal(f('installer').disabled,true)
})

test('Perte de réponse IPC, arrêt manuel et retour tardif ignoré',async()=>{
 const a=env();await attendre()
 stop(a)
 assert.equal(a.field('stop').disabled,true)
 const minuterie=[...a.minuteries.values()][0]
 assert.equal(minuterie.ms,15000)
 minuterie.fn();await attendre()
 assert.equal(a.field('stop').disabled,false)
 assert.equal(arrets(a),1)
 stop(a)
 assert.equal(arrets(a),2)
 a.messages[1].ok({...base,etat:'arrêt'});await attendre()
 assert.equal(a.field('stop').disabled,true)
 a.messages[2].ko();await attendre()
 assert.equal(a.minuteries.size,0)
})
test('Dialogue natif et lecture ne se masquent pas, aucune échéance humaine',async()=>{
 const a=env();await attendre()
 a.field('actualiser').onclick()
 assert.equal(a.field('secours').disabled,true)
 a.field('secours').onclick()
 assert.equal(a.field('assistant').hidden,true)
 a.messages.at(-1).ok(base);await attendre()
 a.field('secours').onclick();a.field('selection').onclick()
 assert.equal(a.minuteries.size,1)
 a.w.capDialogue(a.messages.at(-1).id,true)
 assert.equal(a.minuteries.size,0)
 a.w.capDialogue(a.messages.at(-1).id,false)
 assert.equal([...a.minuteries.values()][0].ms,65000)
 a.messages.at(-1).ok(null);await attendre()
 assert.equal(a.minuteries.size,0)
})
test('Trame surdimensionnée écartée avant transport',async()=>{
 const a=env();await attendre()
 await assert.rejects(a.w.capHote.envoyer(['secours','tester','é'.repeat(600)]))
 assert.equal(a.messages.length,1)
 assert.equal(a.minuteries.size,0)
})

test('Confinement refusé, aucune fausse confirmation d’arrêt',async()=>{
 const a=env();await attendre();stop(a)
 a.messages.at(-1).ok({protocole:1,vueIndisponible:true,arret:{isolementRefuse:true,transmis:false,interdit:false,controle:false}})
 await attendre()
 assert.match(a.field('alerte').textContent,/Arrêt non transmis/)
 assert.equal(a.field('pause').disabled,true)
 assert.equal(a.field('stop').disabled,false)
})
for(const autorite of ['reservation','sans_confirmation'])test('Copie historique et diagnostic '+autorite,async()=>{
 const a=env({...base,bilan:{...bilan,restauration:true,autorite}}, {...hoteTest,cible:{mission:'demo',generation:1},archive:true})
 await attendre()
 assert.match(a.field('alerte').textContent,/réservée|sans confirmation/)
 assert.equal(a.field('pause').disabled,true)
})

test('Palier, Seuil, épigraphe et menus fermés dans le document livré',()=>{
 const document=html||fs.readFileSync('ui/index.html','utf8')
 assert.doesNotMatch(document,/<dialog\b|showModal\(|::backdrop|localStorage|missions sont fictives|Atlas des jardins de Paris/)
 assert.match(document,/L’avenir a une <em>mémoire\.<\/em>/)
 assert.match(document,/id="dropdown" hidden/)
 assert.match(document,/id="espace" hidden/)
 assert.doesNotMatch(document,/<details[^>]*\bopen\b/)
 const ids=[...document.matchAll(/\sid="([^"]+)"/g)].map(m=>m[1])
 assert.equal(ids.length,new Set(ids).size)
 if(html){
   for(const logo of ['Seuil','Palier'])assert.ok(html.includes(fs.readFileSync('ui/signes/CAP-'+logo+'.svg','utf8').trim()))
   assert.match(html,/ISC License/)
   const hash=require('node:crypto').createHash('sha256').update(source.replace(/\r\n?/g,'\n')).digest('base64')
   assert.ok(html.includes("script-src 'sha256-"+hash+"'"))
 }
})
test('Menu unique, aide, retour et marge repliée après lecture',async()=>{
 const a=env(plusieurs,undefined,true);await attendre();const f=a.field
 assert.ok(f('dropdown').hidden);assert.equal(f('marge')['aria-expanded'],'false')
 f('menu').onclick();f('aide').onclick()
 assert.equal(f('options').hidden,true);assert.equal(f('aPropos').hidden,false)
 f('parent').onclick();assert.equal(f('options').hidden,false)
 f('dispo2').onclick();assert.equal(f('dropdown').hidden,true)
 f('marge').onclick();assert.equal(f('marge')['aria-expanded'],'true')
 f('catalogue').children[0].onclick();f('retour').onclick()
 assert.equal(f('marge')['aria-expanded'],'false')
 assert.equal(f('dropdown').hidden,true)
 assert.equal(a.messages.length,1)
})
test('Fermeture de la confirmation et changement de dossier sans ordre',async()=>{
 const a=env({...plusieurs,etat:'pause'});await attendre();const f=a.field
 for(const fin of ['non','fermer','parent','retour']){
   f('commandes').onclick();f('stop').onclick()
   assert.equal(f('confirmer').hidden,false)
   f(fin).onclick();a.confirmer()
   assert.equal(f('confirmer').hidden,true)
   assert.equal(arrets(a),0)
   if(fin==='parent')f('fermer').onclick()
 }
 f('catalogue').children[1].onclick();f('pause').onclick();stop(a)
 assert.equal(a.messages.length,1)
})
test('Brouillon temporaire sans ordre, préférence ni collision avec le registre',async()=>{
 const memoire=[]
 const a=env(plusieurs,{...hoteTest,cible:{mission:'demo',generation:1},retenir:async k=>memoire.push(k)},true)
 await attendre();const f=a.field, titre='<i>Notes</i>'
 f('menu').onclick();f('ajouter').onclick();f('nomProjet').value=titre
 f('fermer').onclick();f('menu').onclick();f('ajouter').onclick()
 assert.equal(f('nomProjet').value,titre)
 f('objetProjet').value='Essai';f('brouillon').onsubmit({preventDefault(){}})
 assert.equal(f('titreExtrait').textContent,titre);assert.equal(f('fiche').hidden,true)
 f('pause').onclick();stop(a);assert.deepEqual(memoire,[]);assert.equal(a.messages.length,1)
 f('modifier').onclick();f('nomProjet').value='Autre titre'
 f('brouillon').onsubmit({preventDefault(){}});f('retour').onclick()
 assert.equal(f('catalogue').children.length,4)
 assert.equal(f('catalogue').children[0].children[0].children[0].textContent,'Autre titre')
 f('typeEtat').value='Brouillon';f('typeEtat').onchange()
 assert.equal(f('catalogue').children.length,1)
})
test('Signe, échelle proportionnelle et réduction du graphique',async()=>{
 const a=env({...base,dossier:{...base.dossier,profil:[{m:1,p:21.5},{m:30,p:-4.9}]}})
 await attendre();const f=a.field,rows=f('barres').children
 assert.deepEqual(rows.map(r=>r.className),['rise','fall'])
 for(const [i,p] of [21.5,-4.9].entries()){
   const style=rows[i].children[1].children[0].children[0].style
   assert.equal(parseFloat(style.left),20+Math.min(0,p*100/30))
   assert.equal(parseFloat(style.width),Math.abs(p*100/30))
 }
 f('agrandir').onclick();assert.equal(f('agrandir')['aria-expanded'],'true')
 f('retour').onclick();assert.equal(f('agrandir')['aria-expanded'],'false')
})
test('Fermeture de récupération, preuve de restauration invalidée',async()=>{
 const a=env();await attendre();await essaiSecours(a)
 a.field('fermer').onclick();await a.field('installer').onclick()
 assert.equal(a.field('installer').disabled,true)
 assert.equal(a.messages.length,3)
})
test('Première lecture indisponible, arrêt explicite lié à la cible de la fenêtre',async()=>{
 const a=env({protocole:1,vueIndisponible:true},hoteTest,true)
 await attendre();const f=a.field
 f('menu').onclick()
 assert.equal(f('urgence').hidden,false);assert.match(f('cibleArret').textContent,/essai · génération 2/)
 f('arreterCible').onclick();assert.equal(a.messages.length,1)
 f('urgence').open=true;f('sansArret').onclick();f('arreterCible').onclick()
 assert.equal(a.messages.length,1)
 f('urgence').open=true;f('arreterCible').onclick();f('arreterCible').onclick()
 assert.deepEqual(Array.from(a.messages.at(-1).args),['v1','arreter','essai','2'])
 assert.equal(arrets(a),1)
 a.messages.at(-1).ok({protocole:1,vueIndisponible:true,arret:{transmis:true,interdit:true,controle:false}})
 await attendre()
 assert.match(f('alerte').textContent,/Interdiction enregistrée/)
 f('menu').onclick();assert.equal(f('urgence').hidden,true)
})
for(const finAvant of [false,true])test('Arrêt pendant le contrôle de copie, résultat du test en premier '+finAvant,async()=>{
 const a=env();await attendre();const f=a.field
 f('secours').onclick()
 const selection=f('selection').onclick();a.messages.at(-1).ok('Dossier.cap');await selection
 f('reference').value=dossierCap;f('reference').oninput()
 const essai=f('essayer').onclick(),controle=a.messages.at(-1)
 assert.equal(f('urgence').hidden,false)
 f('urgence').open=true;const arret=f('arreterCible').onclick(),ordre=a.messages.at(-1)
 f('arreterCible').onclick()
 assert.equal(arrets(a),1)
 const finEssai=async()=>{controle.ok({sha256:dossierCap,architecture:'aarch64',destinationLibre:true,bilan:{...bilan,restauration:true}});await essai}
 if(finAvant)await finEssai()
 ordre.ok({...base,etat:'arrêt',arret:{transmis:true,interdit:true,controle:false}});await arret
 if(!finAvant)await finEssai()
 assert.match(f('diagnostic').textContent,/État modifié/)
 assert.equal(f('installer').disabled,true)
 await f('installer').onclick();assert.equal(a.messages.length,4)
 assert.equal(f('stop').disabled,true)
})
test('Le lecteur de copies ne dispose jamais de l’arrêt indépendant',async()=>{
 const a=env({protocole:1,vueIndisponible:true,archiveVide:true},{...hoteTest,archive:true},true)
 await attendre();const f=a.field
 for(const entree of ['menu','secours']){
   f(entree).onclick();assert.equal(f('urgence').hidden,true)
   f('urgence').open=true;f('arreterCible').onclick();assert.equal(arrets(a),0)
 }
})

const notice={id:'11111111-2222-4333-8444-555555555555',titre:'Zénith',revision:1}
const locale={...hoteTest,cible:{mission:'demo',generation:1},bibliotheque:true}
const listeLocale=(generation=1,fiches=[notice])=>({generation,resultat:{fiches,tronque:false}})
const ouvrirListe=async(extra={})=>{
 const a=env(base,{...locale,...extra},true)
 await attendre()
 assert.equal(a.messages[1].args.join('/'),'bibliotheque/liste')
 a.messages[1].ok(listeLocale());await attendre()
 assert.match(a.field('couvertureLocale').textContent,/Couverture non vérifiée/)
 return a
}
test('Bibliothèque · dernière consultation, lecture seule et texte inerte',async()=>{
 const a=await ouvrirListe({dernier:'fiche/'+notice.id}),f=a.field
 assert.equal(f('catalogue').children.length,2)
 f('catalogue').children[0].onclick();await attendre()
 assert.equal(a.messages[2].args.join('/'),'bibliotheque/fiche/'+notice.id)
 a.messages[2].ok({generation:1,resultat:{...notice,texte:'<script>test</script>'}});await attendre()
 assert.equal(f('titreExtrait').textContent,notice.titre)
 assert.equal(f('lignesExtrait').children[0].textContent,'<script>test</script>')
 assert.equal(f('commandes').hidden,true)
 f('pause').onclick();stop(a)
 assert.equal(a.messages.length,3)
 f('retour').onclick()
 assert.equal(f('lignesExtrait').children.length,0)
})
test('Bibliothèque · dernière saisie et texte intégral',async()=>{
 const a=await ouvrirListe(),f=a.field
 f('filtre').value='marin';f('filtre').oninput();await attendre()
 f('filtre').value='océan';f('filtre').oninput();await attendre()
 a.messages[2].ok(listeLocale(1,[]));await attendre()
 assert.equal(a.messages[3].args.join('/'),'bibliotheque/chercher/océan')
 a.messages[3].ok(listeLocale());await attendre()
 assert.equal(f('catalogue').children.length,1)
 f('catalogue').children[0].onclick();await attendre()
 assert.equal(a.messages[4].args[2],notice.id)
 f('retour').onclick()
 a.messages[4].ok({generation:1,resultat:{...notice,texte:'Ancien'}});await attendre()
 assert.equal(f('lignesExtrait').children.length,0)
})
test('Bibliothèque · retrait pendant lecture et refus après perte de repère',async()=>{
 const a=await ouvrirListe(),f=a.field
 f('catalogue').children[1].onclick();await attendre()
 a.messages[2].ok({generation:2,resultat:{...notice,texte:'Périmé'}});await attendre()
 assert.equal(f('lignesExtrait').children.length,0)
 assert.equal(a.messages[3].args[1],'liste')
 a.messages[3].ok(listeLocale(2,[]));await attendre()
 assert.equal(f('catalogue').children.length,1)
 assert.equal(f('accueil').hidden,false)
 f('actualiser').onclick();await attendre()
 a.messages[4].ok(base);a.messages[5].ko(Error());await attendre()
 assert.match(f('couvertureLocale').textContent,/indisponible/)
 assert.equal(f('catalogue').children.length,1)
})
test('Bibliothèque · aucune lecture depuis une archive',async()=>{
 const a=env(base,{...locale,archive:true},true);await attendre()
 a.field('filtre').value='marin';a.field('filtre').oninput();await attendre()
 assert.equal(a.messages.length,1)
})
test('Bibliothèque · résultats indépendants du menu et du sommaire',async()=>{
 const a=await ouvrirListe(),f=a.field
 f('filtre').value='marin';f('filtre').oninput();await attendre()
 a.messages[2].ok(listeLocale());await attendre()
 f('catalogue').children[0].onclick();await attendre()
 a.messages[3].ok({generation:1,resultat:{...notice,texte:'marin'}});await attendre()
 f('missions').onclick();f('recherche').value='phare';f('recherche').oninput();await attendre()
 a.messages[4].ok(listeLocale(1,[]));await attendre()
 f('retour').onclick()
 assert.equal(f('filtre').value,'marin')
 assert.equal(f('catalogue').children[0].children[0].children[0].textContent,'Zénith')
 f('typeEtat').value='Fiche';f('typeEtat').onchange()
 assert.equal(f('catalogue').children.length,1)
})
test('Bibliothèque · seul accès au catalogue, sans pilote, et absence explicite',async()=>{
 const a=env(listeLocale(),{...locale,seule:true,archive:true},true)
 await attendre()
 assert.equal(a.messages[0].args[1],'liste')
 assert.equal(a.field('secours').hidden,true)
 for(const id of ['aideContinuite','aideReprise','aideLocale'])assert.doesNotMatch(a.field(id).textContent,/copie|restauration/i)
 a.field('actualiser').onclick();await attendre()
 assert.equal(a.messages.length,2)
 a.messages[1].ok({absente:true});await attendre()
 assert.match(a.field('couvertureLocale').textContent,/Aucune bibliothèque/)
 assert.equal(a.field('catalogue').children.length,0)
})
test('Sommaire · quinze titres, recherche par les deux noms et retour sans doublon',async()=>{
 const fiches=Array.from({length:15},(_,i)=>({...notice,id:String(i),titre:'CODE-'+(100+i)}))
 const libelles=[['14','CODE-114','Aurore'],['13','CODE-113','Brume'],['0','Ancien titre','Ignoré']]
 const a=env(listeLocale(1,fiches),{...locale,seule:true,archive:true,libelles},true)
 await attendre()
 const f=a.field,liste=f('catalogue'),titres=()=>liste.children.map(b=>b.children[0].children[0].textContent)
 assert.equal(f('nombre').textContent,'15 dossiers')
 assert.equal(f('rubrique').textContent,'Sommaire')
 assert.equal(f('filtreEtat').hidden,true)
 assert.equal(liste.style['--lignes'],'8')
 assert.deepEqual(titres().slice(0,3),['Aurore','Brume','CODE-100'])
 assert.equal(liste.children[1].title,'CODE-113')
 assert.match(f('controleLocal').textContent,/Couverture non vérifiée/)
 for(const q of ['brume','CODE-113']){
   f('filtre').value=q;f('filtre').oninput();await attendre()
   assert.deepEqual(titres(),['Brume'])
   a.messages.at(-1).ok(listeLocale(1,[]));await attendre()
   assert.equal(f('nombre').textContent,'1 dossier')
 }
 f('finRecherche').onclick()
 liste.children[1].onclick();await attendre()
 assert.equal(a.messages.at(-1).args[2],'13')
 a.messages.at(-1).ok({generation:1,resultat:{...fiches[13],texte:'Lecture'}});await attendre()
 assert.equal(f('titreExtrait').textContent,'Brume')
 assert.match(f('objetExtrait').textContent,/CODE-113/)
 f('retour').onclick()
 assert.equal(new Set(titres()).size,15)
 assert.equal(liste.children.length,15)
 assert.equal(titres()[0],'Brume')
 assert.equal(liste.children.filter(b=>b.className.includes('recent')).length,1)
 assert.ok(a.messages.every(m=>m.args[0]==='bibliotheque'))
})
test('Sommaire · un libellé ne peut jamais authentifier un autre titre source',async()=>{
 const libelles=[[notice.id,notice.titre,'Alias']]
 const a=env(listeLocale(),{...locale,seule:true,archive:true,libelles},true)
 await attendre()
 a.field('catalogue').children[0].onclick();await attendre()
 a.messages[1].ok({generation:1,resultat:{...notice,titre:'Alias',texte:'Ne pas afficher'}})
 await attendre()
 assert.match(a.field('couvertureLocale').textContent,/indisponible/)
 assert.equal(a.field('lignesExtrait').children.length,0)
})
const durable={...hoteTest,cible:{mission:'demo',generation:1},suivi:true}
async function suiviLocal(liste=[],options={}){
 const a=env(plusieurs,{...durable,...options},true)
 assert.deepEqual([...a.messages[1].args],['suivi','liste'])
 a.messages[1].ok(liste);await attendre()
 return a
}
const soumettre=f=>f('brouillon').onsubmit({preventDefault(){}})
const recuLocal=m=>({fiche:JSON.parse(m.args[2]),date:'2026-01-03T09:30:00Z',sceau:'1'.repeat(64)})
test('Apparence manuelle, sans modification des alertes ni du formulaire',async()=>{
 const choix=[]
 const a=await suiviLocal([],{apparence:async s=>{choix.push(s);if(s)throw Error()}})
 const f=a.field
 f('menu').onclick();f('ajouter').onclick();f('nomProjet').value='Atlas'
 f('alerte').textContent='Arrêt non confirmé'
 f('apparence').onclick();await attendre()
 assert.equal(f('apparence')['aria-pressed'],'true')
 assert.match(f('alerteTheme').textContent,/fenêtre/)
 assert.equal(f('alerte').textContent,'Arrêt non confirmé')
 f('apparence').onclick();await attendre()
 assert.deepEqual(choix,[true,false]);assert.equal(f('alerteTheme').textContent,'')
 assert.equal(f('nomProjet').value,'Atlas');assert.equal(a.messages.length,2)
})
test('Suivi local après réouverture, sans commande, conflit sans perte de saisie',async()=>{
 const a=await suiviLocal(),f=a.field
 f('menu').onclick();f('ajouter').onclick();f('nomProjet').value='Atlas'
 f('objetProjet').value='Comparer';f('passageProjet').value='Ligne 1\nLigne 2'
 const promesse=soumettre(f);soumettre(f)
 assert.equal(a.messages.length,3)
 const m=a.messages[2],r=recuLocal(m)
 assert.deepEqual([...m.args].slice(0,2),['suivi','enregistrer'])
 assert.equal(r.fiche.revision,1);m.ok(r);await promesse
 assert.equal(f('titreExtrait').textContent,'Atlas')
 const b=await suiviLocal([r],{dernier:'suivi/'+r.fiche.id,sombre:true}),g=b.field
 assert.equal(g('apparence')['aria-pressed'],'true')
 g('catalogue').children[0].onclick()
 assert.equal(g('titreExtrait').textContent,'Atlas');assert.equal(g('commandes').hidden,true)
 g('pause').onclick();stop(b);assert.equal(b.messages.length,2)
 g('modifier').onclick();assert.equal(g('passageProjet').value,'Ligne 1\nLigne 2')
 g('resultatProjet').value='Ajout'
 const suite=soumettre(g),v2=recuLocal(b.messages[2]).fiche
 assert.equal(v2.id,r.fiche.id);assert.equal(v2.parent,r.sceau);assert.equal(v2.revision,2)
 b.messages[2].ok({conflit:true});await suite
 assert.match(g('erreurSuivi').textContent,/autre version/)
 assert.equal(g('resultatProjet').value,'Ajout');assert.equal(b.messages.length,3)
})
test('Reçu incohérent ou absent, aucun succès ni renvoi spontané',async()=>{
 for(const erreur of [true,false]){
  const a=await suiviLocal(),f=a.field
  f('menu').onclick();f('ajouter').onclick();f('nomProjet').value='Atlas';f('objetProjet').value='Comparer'
  const p=soumettre(f),m=a.messages[2],r=recuLocal(m)
  r.fiche.objet='Altéré'
  if(erreur)m.ko(Error());else m.ok(r)
  await p;await attendre()
  assert.match(f('erreurSuivi').textContent,/non confirmé/)
  assert.equal(f('objetProjet').value,'Comparer');assert.equal(a.messages.length,3)
 }
})
test('Archive sans commande de suivi même si le drapeau est activé',async()=>{
 const a=env(plusieurs,{...durable,archive:true},true);await attendre()
 a.field('ajouter').onclick();a.field('apparence').onclick()
 assert.equal(a.messages.length,1)
})
test('Accusé perdu puis réconciliation par lecture, sans seconde création',async()=>{
 const a=await suiviLocal(),f=a.field
 f('menu').onclick();f('ajouter').onclick();f('nomProjet').value='Atlas';f('objetProjet').value='Comparer'
 const p=soumettre(f),m=a.messages[2],r=recuLocal(m)
 m.ko(Error());await p;await soumettre(f);assert.equal(a.messages.length,3)
 f('fermer').onclick();f('actualiser').onclick()
 const liste=a.messages.find((x,i)=>i>2&&x.args[0]==='suivi')
 liste.ok([r]);await attendre()
 f('menu').onclick();f('ajouter').onclick();assert.equal(f('nomProjet').value,'')
 assert.equal(a.messages.filter(x=>x.args[1]==='enregistrer').length,1)
})
test('Copies du suivi sans chemin libre, référence exacte et clic unique',async()=>{
 const a=await suiviLocal(),f=a.field
 f('menu').onclick();f('copiesSuivi').onclick()
 const p=f('sauverSuivi').onclick();f('sauverSuivi').onclick()
 assert.equal(a.messages.length,3);assert.deepEqual([...a.messages[2].args],['suivi','sauvegarder'])
 const r={reference:'1'.repeat(64),capture:'2026-01-03T08:30:00Z',fiches:1,revisions:2,etat:'capture',durable:true}
 a.messages[2].ok(r);await p
 assert.equal(f('cleCopie').value,r.reference)
 f('cleCopie').value='../';await f('restaurerSuivi').onclick();assert.equal(a.messages.length,3)
 f('cleCopie').value=r.reference
 const q=f('restaurerSuivi').onclick()
 assert.deepEqual([...a.messages[3].args],['suivi','restaurer',r.reference])
 a.messages[3].ok({...r,etat:'anterieure'});await q
 assert.match(f('etatCopie').textContent,/antérieure/)
 const b=f('restaurerSuivi').onclick();a.messages[4].ok({...r,etat:'identique',reference:'a'.repeat(64)});await b
 assert.match(f('etatCopie').textContent,/non confirmée/)
})
test('Décision sur la version lue, conflits et incertitude sans répétition',async()=>{
 for(const mode of ['conflit','incoherent','succes']){
  const a=await suiviLocal(),f=a.field
  f('menu').onclick();f('ajouter').onclick();f('nomProjet').value='Atlas';f('objetProjet').value='Comparer'
  f('decisionProjet').value='Retenir cette édition ?'
  const p=soumettre(f),m=a.messages[2],r=recuLocal(m)
  m.ok(r);await p
  assert.equal(f('aDecider').hidden,false)
  f('retour').onclick();f('menu').onclick();f('aDecider').onclick()
  assert.equal(f('arbitrages').children.length,1);f('arbitrages').children[0].onclick()
  const cadre=f('lignesExtrait').children.find(e=>e.className==='choixDecision')
  const champ=cadre.children[1].children[0],choix=cadre.children[3].children
  assert.equal(choix.length,4)
  champ.value='   ';choix[2].onclick();assert.equal(a.messages.length,3)
  champ.value='Dossier Atlas'
  const promesse=choix[2].onclick();choix[0].onclick()
  assert.equal(a.messages.length,4)
  const ordre=a.messages[3],retour=recuLocal(ordre)
  assert.deepEqual([...ordre.args].slice(0,2),['suivi','enregistrer'])
  assert.deepEqual(retour.fiche.arbitrage,{choix:'corriger',auteur:'Utilisateur local',cible:r.sceau,destination:champ.value})
  retour.sceau='2'.repeat(64)
  if(mode==='incoherent')retour.fiche.arbitrage.choix='accepter'
  ordre.ok(mode==='conflit'?{conflit:true}:retour)
  await promesse
  assert.equal(f('aDecider').hidden,mode==='succes')
  if(mode==='incoherent'){
    assert.match(f('alerteSuivi').textContent,/non confirmé/)
    choix[2].onclick();assert.equal(a.messages.length,4)
  }else if(mode==='conflit')assert.match(f('alerteSuivi').textContent,/dépassée/)
  else{
    choix[1].onclick();assert.equal(a.messages.length,4)
    assert.equal(f('commandes').hidden,true)
    f('modifier').onclick();f('resultatProjet').value='Nouveau'
    const suite=soumettre(f),rev=recuLocal(a.messages[4])
    assert.equal(rev.fiche.arbitrage,undefined)
    assert.equal(rev.fiche.parent,retour.sceau)
    rev.sceau='3'.repeat(64);a.messages[4].ok(rev);await suite
    assert.equal(f('aDecider').hidden,false)
  }
 }
})
