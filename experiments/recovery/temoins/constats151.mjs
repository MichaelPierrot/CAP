import { DatabaseSync } from 'node:sqlite'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import assert from 'node:assert/strict'
import { parse, authentic, hash, pack } from '../src/registre150.mjs'
import { suivi, afficher } from '../src/affichage151.mjs'
const p=process.argv[2]
const db=new DatabaseSync(join(p,'suivi.db'),{readOnly:true})
const liste=sql=>db.prepare(sql).all().map(Object.values)
let n=0
function eq(titre,x,y) {
  assert.deepEqual(x,y,titre)
  console.log('OK',titre)
  n++
}
eq('intégrité locale',liste('PRAGMA integrity_check'),[['ok']])
const [[s,gen,phase]]=liste('SELECT scope,g,phase FROM meta')
const scope=parse(s)
eq('clôture locale',[gen,phase],[3,'ferme'])
const prises=liste('SELECT g,titulaire FROM prises ORDER BY g')
eq('trois générations',prises.map(x=>x[0]),[1,2,3])
eq('trois titulaires distincts',new Set(prises.map(x=>x[1])).size,3)
const courses=readFileSync(join(p,'courses.jsonl'),'utf8').trim().split('\n').map(l=>JSON.parse(l))
eq('concurrence observée',courses.map(([g,ps,i])=>[g,new Set(ps).size,[0,1].includes(i)]),[[0,2,true],[1,2,true],[2,2,true]])
const log=liste('SELECT g,op,id,paquet,etat,preuve FROM journal ORDER BY n')
eq('protocole complet',log.map(([g,op,id])=>g+(id||op)),['1releve','1lire','1K','2releve','2lire','2J','2M','2L','3releve','3lire','3fin'])
eq('incertitudes conservées',log.filter(r=>r[4]==='perdu').map(r=>r[2]),['K','L'])
const [fin,clos,droits,effets,depots,appels]=parse(readFileSync(join(p,'constat.txt'),'utf8').trim())
eq('autorité distante close',[fin,clos,droits],[3,1,[2,0,0,0]])
const admissions=[],ordres={},defis=new Set()
for(const [g,op,id,paquet,etat,preuve] of log) {
  const q=authentic(paquet,scope[2])
  const h=hash(q)
  assert.deepEqual(q,[scope,op,g,prises[g-1][1],q[4],q[5],id,[1,1,1,1]])
  defis.add(q[4])
  if(id) ordres[id]=h
  if(id!=='K') admissions.push([op,g,id,h])
  if(etat==='perdu') { assert.equal(preuve,null); continue }
  const status=op==='depot'?(id==='M'?'attente':'applique'):op
  const attendu=op==='lire'?(g===3?effets:[]):null
  eq('preuve '+g+' '+(id||op),authentic(preuve,scope[3]),[scope,h,g,q[4],status,attendu])
}
eq('défis uniques',defis.size,11)
eq('appels vus à destination',appels,admissions)
eq('trois dépôts distincts',depots,[['J',ordres.J,2,'applique'],['L',ordres.L,2,'applique'],['M',ordres.M,2,'obsolete']])
eq('deux effets de la bonne génération',effets,[['J',ordres.J,'JASMIN',2],['L',ordres.L,'LILAS',2]])
eq('réconciliation des quatre missions',liste('SELECT id,etat,ordre,g FROM missions ORDER BY id'),
   [['J','confirme',ordres.J,2],['K','bloque',ordres.K,1],['L','confirme',ordres.L,2],['M','bloque',ordres.M,2]])
db.close()
const source='  ¿Qué tal?\n確認中 <i>résumé</i> e\u0301  '
for(const lang of ['fr','en']) {
  const anglais=lang==='en'
  for(const [c,ce] of [['confirmé','Confirmed'],['incertain','Uncertain'],['contradictoire','Contradictory']])
    for(const [a,ae] of [['consulter','View'],['vérifier','Verify'],['bloquer','Block']]) {
      const o={source:{},action:{},constat:{}}
      afficher(o,Object.freeze({source,action:a,constat:c}),lang)
      eq(lang+' '+c+' '+a,[o.constat.textContent,o.action.textContent,o.source.textContent],[
        anglais?'Finding: '+ce:'Constat : '+c[0].toUpperCase()+c.slice(1),
        anglais?'Action: '+ae:'Action : '+a[0].toUpperCase()+a.slice(1),source])
    }
  eq(lang+' action inconnue',suivi({source:'確認中',constat:'incertain',action:'publier'},lang),
    anglais?{source:'確認中',constat:'Finding: Uncertain',action:'Action: Unknown (publier)'}:
    {source:'確認中',constat:'Constat : Incertain',action:'Action : Inconnu (publier)'})
  eq(lang+' champ absent',suivi({source,action:'bloquer'},lang).constat,anglais?'Finding: Unknown':'Constat : Inconnu')
}
assert.throws(()=>suivi({source},'es'),RangeError)
assert.throws(()=>suivi({source:42},'fr'),TypeError)
console.log('TOTAL SUPERVISION',n)
