// Le pilote travaille dans un répertoire privé hors de la copie de données restaurable.
import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { DatabaseSync } from 'node:sqlite'
import { identity,nonce,head,hash,parse,pack,authentic,initial,validTime,words } from './registre150.mjs'

const [op,arg]=process.argv.slice(2)
const init=op==='ouvrir'
assert.equal(existsSync('pilote.db'),!init)
const agent=identity(init)
const db=new DatabaseSync('pilote.db')
const one=(sql,...args)=>db.prepare(sql).get(...args)
const run=(sql,...args)=>db.prepare(sql).run(...args)
const list=()=>db.prepare('SELECT id,etat FROM file ORDER BY rang').all().map(Object.values)
function driver() {
  db.exec('PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL; BEGIN IMMEDIATE')
  if(init) {
    const session=nonce()
    db.exec(`CREATE TABLE ancre(session TEXT,scope TEXT,vue TEXT,actif INTEGER);
      CREATE TABLE file(rang INTEGER PRIMARY KEY,id TEXT UNIQUE,etat TEXT,ordre TEXT UNIQUE);
      CREATE TABLE historique(rang INTEGER PRIMARY KEY,defi TEXT UNIQUE,requete TEXT UNIQUE,reponse TEXT,etat TEXT);`)
    run('INSERT INTO ancre VALUES(?,NULL,?,1)',session,pack([]))
    return pack([session,agent.pub])
  }
  const state=one('SELECT * FROM ancre')
  if(op==='lier') {
    assert.equal(state.scope,null)
    const [[scope]]=parse(arg)
    assert.deepEqual(scope,['CAP150',state.session,agent.pub,scope[3],'mac','cloud'])
    assert.notEqual(agent.pub,scope[3])
    assert.deepEqual(authentic(arg,scope[3]),[scope,'pret',initial,head([])])
    run('UPDATE ancre SET scope=?',pack(scope))
    return pack(['lie'])
  }
  const scope=parse(state.scope), rows=parse(state.vue)
  assert.equal(agent.pub,scope[2])
  if(op==='etat') return pack(list())
  assert.equal(state.actif,1)
  if(op==='preparer') {
    assert(!one('SELECT 1 FROM file'))
    for(const id of ['F','H','G','I']) run("INSERT INTO file(id,etat) VALUES(?,'pret')",id)
    db.exec('COMMIT')
    process.exit(74) // après préparation, avant toute tentative
  }
  if(op==='suite' || op==='lire') {
    // Une reprise invalide même un défi en vol. Toute incertitude impose une lecture.
    run("UPDATE historique SET etat='abandon' WHERE etat='attente'")
    const item=op==='lire' ? one('SELECT * FROM file WHERE id=?',arg)
      : one("SELECT * FROM file WHERE etat IN ('incertain','pret') ORDER BY etat,rang LIMIT 1")
    if(!item) { assert.equal(op,'suite'); return pack(['fin']) }
    const mode=op==='suite' && item.etat==='pret' ? 'agir':'lire'
    const challenge=nonce()
    const q=[scope,mode,item.id,challenge,Date.now(),initial,head(rows)]
    const signed=agent.seal(q)
    run("INSERT INTO historique(defi,requete,etat) VALUES(?,?,'attente')",challenge,signed)
    if(mode==='agir') {
      assert.equal(run("UPDATE file SET etat='incertain',ordre=? WHERE id=? AND etat='pret'",hash(q),item.id).changes,1)
      if(item.id==='I') {
        db.exec('COMMIT')
        process.exit(75) // réservé localement, arrêt avant le dépôt
      }
    }
    return pack([mode,item.id,signed])
  }
  assert(['retour','chute'].includes(op))
  const h=one("SELECT * FROM historique WHERE etat='attente'")
  assert(h)
  const q=authentic(h.requete,agent.pub)
  const [,mode,id,d,start,grant,known]=q
  validTime(start)
  assert.deepEqual([q[0],d,grant,known],[scope,h.defi,initial,head(rows)])
  const x=authentic(arg,scope[3])
  const [,,,,rights,status,view,snapshot]=x
  assert.deepEqual(x,[scope,'retour',hash(q),d,rights,status,view,snapshot])
  if(['recul','refus','conflit','epuise'].includes(status)) {
    assert.equal(view,null)
    assert.equal(snapshot,null)
    run('UPDATE historique SET reponse=?,etat=? WHERE defi=?',arg,status,d)
    if(status==='refus') run('UPDATE ancre SET actif=0')
    return pack([status,id])
  }
  assert.deepEqual(rights,grant)
  assert.equal(status,mode==='agir'?'valide':'lu')
  assert.deepEqual(snapshot,head(view))
  for(const old of rows) assert.deepEqual(view.find(r=>r[0]===old[0]),old)
  const seen=new Set()
  for (const [label,order,effect,chain] of view) {
    assert(!seen.has(label) && Object.hasOwn(words,label))
    seen.add(label)
    const item=one('SELECT * FROM file WHERE id=?',label)
    assert(item && item.ordre && item.ordre===order)
    assert.equal(effect,words[label].toUpperCase())
    const [receipt,result,ack]=parse(chain)
    assert.equal(chain,pack([receipt,result,ack]))
    assert.deepEqual(authentic(receipt,scope[3]),['recu',order])
    assert.deepEqual(authentic(result,scope[3]),['traite',hash(receipt),effect])
    assert.deepEqual(authentic(ack,scope[3]),['clos',hash(result)])
  }
  const active=one('SELECT * FROM file WHERE id=?',id)
  const present=seen.has(id)
  if(mode==='agir') assert(present && active.ordre===hash(q))
  if(active.etat==='incertain') run('UPDATE file SET etat=? WHERE id=?',present?'clos':'bloque',id)
  run('UPDATE ancre SET vue=?',pack(view))
  run("UPDATE historique SET reponse=?,etat='valide' WHERE defi=?",arg,d)
  validTime(start)
  if(op==='chute') {
    assert.deepEqual([mode,id],['agir','G'])
    process.exit(76) // réception vérifiée, transaction locale encore ouverte
  }
  return pack([status,id,present])
}
const packet=driver()
db.exec('COMMIT')
db.close()
console.log('CAP150 '+packet)
