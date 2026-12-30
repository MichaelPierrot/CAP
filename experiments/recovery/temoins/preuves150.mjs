// Essais indépendants. Les changements de politique touchent seulement les postes de test.
import { mkdirSync,readFileSync,renameSync } from 'node:fs'
import { join } from 'node:path'
import { createPrivateKey, sign } from 'node:crypto'
import assert from 'node:assert/strict'
import { site } from './postes150.mjs'
import { parse,pack,hash,head,initial,nonce,validTime,authentic } from '../src/registre150.mjs'
const root=process.argv[2]
mkdirSync(root,{mode:0o700})
const eq=assert.deepEqual
let count=0
function ok(label,run) {run();count++;console.log('OK preuve',label)}
function fresh(id) {
  const x=site(join(root,id))
  x.mac('preparer','',74)
  return x
}
const req=(x,mode='lire')=>parse(x.mac(mode,'F'))[2]
const effects=x=>x.inspect('registre',db=>db.prepare('SELECT id FROM effets ORDER BY id').all().map(row=>row.id))
const setRights=(x,value)=>x.inspect('ancre',db=>db.prepare('UPDATE autorite SET droits=?').run(pack(value)),true)
function signed(x,side,data) {
  const k=createPrivateKey({key:readFileSync(join(x.root,side,'agent.der')),format:'der',type:'pkcs8'})
  return pack([data,sign(null,Buffer.from(pack(data)),k).toString('base64url')])
}
// Étape 2. Deux défis concurrents pour un même état vide.
const s=fresh('lecture')
const q1=req(s),r1=s.cloud('servir',q1),q2=req(s),r2=s.cloud('servir',q2)
ok('défis distincts',()=>assert.notEqual(parse(q1)[0][3],parse(q2)[0][3]))
ok('ancienne réponse signée écartée',()=>s.mac('retour',r1,1))
ok('même défi rejeté à destination',()=>s.cloud('servir',q1,1))
ok('mauvaise portée signée',()=>{
  const [v]=parse(r2)
  v[0][1]='autre'
  s.mac('retour',signed(s,'cloud',v),1)
})
ok('réponse valide après refus',()=>eq(parse(s.mac('retour',r2)),['lu','F',false]))
ok('réponse consommée une fois',()=>s.mac('retour',r2,1))
ok('expiration et horloge future',()=>{
  validTime(10000,189999)
  assert.throws(()=>validTime(10000,190000),/délai/)
  assert.throws(()=>validTime(10000,4999),/délai/)
  const [q]=parse(q1)
  q[4]-=200000
  s.cloud('servir',signed(s,'mac',q),1)
})
ok('aucune mission traitée',()=>eq(effects(s),[]))
// Étape 3. La source autorisée change après émission et avant le contrôle transactionnel.
for(const [i,label] of ['capacité','mandat','droit effectif'].entries()) {
  const x=fresh('retrait'+i)
  const consultation=req(x),acte=req(x,'suite')
  const withdrawn=initial.slice()
  withdrawn[2+i]=0
  setRights(x,withdrawn)
  for(const [name,q] of [['lecture',consultation],['action',acte]]) {
    ok('retrait '+label+', '+name,()=>{
      const answer=x.cloud('servir',q)
      const [data]=parse(q)
      const snapshot=authentic(answer,data[0][3])
      eq(snapshot,[data[0],'retour',hash(data),data[3],withdrawn,'refus',null,null])
      if(name==='action') {
        eq(parse(x.mac('retour',answer)),['refus','F'])
        x.mac('suite','',1)
      }
    })
  }
  ok(label+' sans effet',()=>eq(effects(x),[]))
}
for(const [i,label] of ['politique','génération'].entries()) {
  const x=fresh('version'+i)
  const old=req(x,'suite')
  const now=initial.slice()
  now[i]++
  setRights(x,now)
  ok(label+' remplacée, ancien octroi refusé',()=>{
    eq(parse(x.mac('retour',x.cloud('servir',old))),['refus','F'])
    eq(effects(x),[])
  })
}
const capacity=fresh('ressources')
capacity.inspect('ancre',db=>db.exec('UPDATE autorite SET places=0'),true)
ok('aucune place, refus exécution',()=>eq(parse(capacity.mac('retour',capacity.cloud('servir',req(capacity,'suite')))),['epuise','F']))
ok('contrôle toujours disponible',()=>eq(parse(capacity.mac('retour',capacity.cloud('servir',req(capacity)))),['lu','F',false]))
// Étape 4. F a été écrite depuis la sauvegarde. La copie antérieure est restaurée à part.
const x=fresh('ancienne')
const first=req(x,'suite')
const confirmed=x.cloud('servir',first)
ok('nouvel état conservé',()=>eq(parse(x.mac('retour',confirmed)),['valide','F',true]))
x.copy()
ok('copie restaurée à l’identique',()=>{
  eq(readFileSync(join(x.root,'cloud/ancienne.db')),readFileSync(join(x.root,'cloud/copie.db')))
  eq(x.inspect('copie',db=>db.prepare('SELECT count(*) n FROM effets').get().n),0)
})
ok('ancienne base écartée par le repère externe',()=>{
  const q=req(x)
  eq(parse(x.mac('retour',x.cloud('restauree',q))),['recul','F'])
})
const current=req(x)
ok('défi neuf signé sur état ancien refusé',()=>{
  const [q]=parse(current)
  const older=signed(x,'cloud',[q[0],'retour',hash(q),q[3],initial,'lu',[],head([])])
  authentic(older,q[0][3])
  x.mac('retour',older,1)
})
ok('nouvelle lecture valable, un seul effet',()=>{
  eq(parse(x.mac('retour',x.cloud('servir',current))),['lu','F',true])
  eq(effects(x),['F'])
})
ok('repère discordant, arrêt ciblé',()=>{
  x.inspect('ancre',db=>db.prepare('UPDATE autorite SET repere=?').run(pack(head([]))),true)
  eq(parse(x.mac('retour',x.cloud('servir',req(x)))),['recul','F'])
  eq(effects(x),['F'])
})
const y=fresh('absente')
const request=req(y,'suite')
const primary=join(y.root,'cloud/ancre.db')
ok('absence de repère',()=>{
  renameSync(primary,primary+'.isole')
  try { y.cloud('servir',request,1) } finally { renameSync(primary+'.isole',primary) }
  eq(effects(y),[])
})
const z=fresh('repetition')
const f=req(z,'suite')
const accepted=z.cloud('servir',f)
ok('refus de la même remise consommée dans le banc isolé',()=>{
  z.cloud('servir',f,1)
  eq(effects(z),['F'])
  eq(parse(z.mac('retour',accepted)),['valide','F',true])
})
const h=req(z,'suite')
z.cloud('servir',h,73)
ok('trace survivant à une interruption avant validation',()=>{
  eq(z.inspect('ancre',db=>db.prepare('SELECT id FROM tentatives ORDER BY id').all().map(row=>row.id)),['F','H'])
  eq(effects(z),['F'])
})
ok('rejeu de test écarté après interruption',()=>{
  z.cloud('servir',h,1)
  eq(effects(z),['F'])
})
ok('autre défi sans nouvelle remise pour la même mission',()=>{
  const [query]=parse(h)
  query[3]=nonce()
  const altered=signed(z,'mac',query)
  const reply=authentic(z.cloud('servir',altered),query[0][3])
  eq(reply,[query[0],'retour',hash(query),query[3],initial,'conflit',null,null])
  eq(effects(z),['F'])
})
eq(count,32)
console.log('TOTAL FRAICHEUR',count)
