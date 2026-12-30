// Lecture indépendante des états, avec vérification des octets signés.
import assert from 'node:assert/strict'
import { join } from 'node:path'
import { readFileSync } from 'node:fs'
import { DatabaseSync } from 'node:sqlite'
import { createHash,createPublicKey,verify } from 'node:crypto'
const root=process.argv[2], direct=process.argv[3]==='direct'
const mac=direct ? root : join(root,'mac')
const read=name=>JSON.parse(readFileSync(join(mac,name),'utf8'))
const eq=assert.deepEqual
const enc=x=>Buffer.from(JSON.stringify(x)).toString('base64url')
const digest=x=>createHash('sha256').update(enc(x)).digest('base64url')
function dec(t) {
  const x=JSON.parse(Buffer.from(t,'base64url'))
  eq(t,enc(x))
  return x
}
function signed(p,text) {
  const [v,s]=dec(text)
  eq(text,enc([v,s]))
  const key=createPublicKey({key:Buffer.from(p,'base64url'),type:'spki',format:'der'})
  eq(key.asymmetricKeyType,'ed25519')
  assert(verify(null,Buffer.from(enc(v)),key,Buffer.from(s,'base64url')))
  return v
}
const columns=(db,sql)=>db.prepare(sql).all().map(Object.values)
function collect() {
  if(direct) return read('destination.json')
  const db=new DatabaseSync(join(root,'cloud','ancre.db'),{readOnly:true})
  const base=new DatabaseSync(join(root,'cloud','registre.db'),{readOnly:true})
  const v={ctrl:columns(db,'SELECT * FROM autorite'),log:columns(db,'SELECT * FROM demandes ORDER BY rowid'),
    intents:columns(db,'SELECT * FROM tentatives ORDER BY rowid'),effects:columns(base,'SELECT * FROM effets ORDER BY id')}
  db.close()
  base.close()
  return v
}
const db=new DatabaseSync(join(mac,'pilote.db'),{readOnly:true})
eq(columns(db,'PRAGMA integrity_check'),[['ok']])
const file=columns(db,'SELECT id,etat,ordre FROM file ORDER BY rang')
const log=columns(db,'SELECT defi,requete,reponse,etat FROM historique ORDER BY rang')
const [[serial,source,view,active]]=columns(db,'SELECT * FROM ancre')
db.close()
const ops=read('parcours.json')
const scope=dec(source), emitter=scope[2], receiver=scope[3]
const initial=[1,1,1,1,1], rows=dec(view)
const head=xs=>[xs.length,digest(xs)]
const other=collect()
let count=0
function ok(label,fn) { fn(); count++; console.log('OK reprise',label) }
ok('identités et session',()=>{
  eq(scope,['CAP150',serial,emitter,receiver,'mac','cloud'])
  assert.notEqual(emitter,receiver)
  eq(active,1)
})
ok('état final',()=>eq(file.map(([id,status])=>[id,status]),[['F','clos'],['H','bloque'],['G','clos'],['I','bloque']]))
ok('quatre interruptions',()=>eq(ops.filter(e=>e[0]==='arret').map(x=>x[1]),[74,73,76,75]))
ok('trois dépôts, trois lectures',()=>eq(ops.filter(e=>e[0]==='appel').map(e=>e[1]+e[2]),['agirF','agirH','lireH','agirG','lireG','lireI']))
ok('défis uniques',()=>{eq(log.length,7);eq(new Set(log.map(e=>e[0])).size,7)})
const expected=['agirF','agirH','lireH','agirG','lireG','agirI','lireI']
const qs=[]
for(const [i,[challenge,packet,answer,status]] of log.entries()) {
  const q=signed(emitter,packet)
  const [,mode,id,,time]=q
  qs.push(q)
  ok('demande '+expected[i],()=>{
    eq(mode+id,expected[i])
    assert(Number.isSafeInteger(time))
    eq(q,[scope,mode,id,challenge,time,initial,head(rows.slice(0,i===0?0:i<5?1:2))])
    if(mode==='agir') eq(file.find(x=>x[0]===id)[2],digest(q))
  })
  if([1,3,5].includes(i)) {
    ok('interruption '+id,()=>eq([status,answer],['abandon',null]))
  } else {
    ok('réponse '+id,()=>{
      eq(status,'valide')
      const data=rows.slice(0,i===0||i===2?1:2)
      eq(signed(receiver,answer),[scope,'retour',digest(q),challenge,initial,i===0?'valide':'lu',data,head(data)])
    })
  }
}
ok('réservations',()=>eq(other.intents,[0,1,3].map(i=>[qs[i][2],qs[i][3],digest(qs[i])])))
ok('contrôle après épuisement',()=>eq(other.ctrl,[[source,enc(initial),enc(head(rows)),0]]))
ok('journal destination',()=>eq(other.log,[0,2,3,4,6].map(i=>[qs[i][3],qs[i][1],qs[i][2],qs[i][1]==='agir'?'valide':'lu'])))
ok('effets à destination',()=>{eq(rows.map(r=>r[0]),['F','G']);eq(other.effects,rows)})
for (const [id,h,value,proof] of rows) {
  const [r,t,a]=dec(proof)
  ok('reçu '+id,()=>{ eq(h,file.find(x=>x[0]===id)[2]);eq(signed(receiver,r),['recu',h]) })
  ok('traité '+id,()=>{ eq(value,id==='F'?'FLORE':'GIVRE');eq(signed(receiver,t),['traite',digest(r),value]) })
  ok('accusé '+id,()=>eq(signed(receiver,a),['clos',digest(t)]))
}
eq(count,29)
console.log('TOTAL REPRISE PILOTE',count)
