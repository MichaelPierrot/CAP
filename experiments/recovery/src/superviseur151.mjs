// Un répertoire privé par banc. Les mandats sont fictifs, le transport appartient à l'hôte.
import { readSync, writeSync } from 'node:fs'
import { DatabaseSync } from 'node:sqlite'
import assert from 'node:assert/strict'
import { identity, authentic, hash, parse, pack, nonce, validTime } from './registre150.mjs'
import { noms, sujets, contexte, mandat, ouvrirDB, verifier } from './destination151.mjs'
const [cmd,token,arg]=process.argv.slice(2)
const init=cmd==='ouvrir'
const cle=identity(init)
// Barrière du banc : les deux processus ont effectivement observé la même génération.
if(cmd==='prise' && arg==='course') {
  const etat=new DatabaseSync('suivi.db',{readOnly:true})
  const vu=etat.prepare('SELECT g FROM meta').get().g
  etat.close()
  assert.equal(String(vu),token)
  writeSync(1,'PRET '+vu+'\n')
  assert.equal(readSync(0,Buffer.alloc(1)),1)
}
const db=ouvrirDB('suivi.db',init)
const one=(s,...a)=>db.prepare(s).get(...a)
const run=(s,...a)=>db.prepare(s).run(...a)
const liste=(s)=>db.prepare(s).all().map(Object.values)
function coupure() { process.kill(process.pid,'SIGKILL') }
function supervise() {
  if(init) {
    const session=nonce()
    db.exec(`CREATE TABLE meta(session TEXT,scope TEXT,g INTEGER,titulaire TEXT,phase TEXT);
      CREATE TABLE missions(id TEXT PRIMARY KEY,etat TEXT,ordre TEXT UNIQUE,g INTEGER);
      CREATE TABLE journal(n INTEGER PRIMARY KEY,g INTEGER,op TEXT,id TEXT,paquet TEXT UNIQUE,etat TEXT,preuve TEXT);
      CREATE UNIQUE INDEX unique_depart ON journal(id) WHERE op='depot';
      CREATE UNIQUE INDEX une_attente ON journal(etat) WHERE etat='envoi';
      CREATE TABLE prises(g INTEGER PRIMARY KEY,titulaire TEXT UNIQUE)`)
    run("INSERT INTO meta VALUES(?,NULL,0,NULL,'initial')",session)
    return [session,cle.pub]
  }
  const m=one('SELECT * FROM meta')
  if(cmd==='lier') {
    assert.equal(m.phase,'initial')
    const [[s]]=parse(token)
    const scope=contexte(m.session,cle.pub,s[3])
    assert.notEqual(cle.pub,s[3])
    assert.deepEqual(authentic(token,s[3]),[scope,'pret',mandat])
    for(const id of ['K','J','M','L']) run("INSERT INTO missions VALUES(?,'pret',NULL,NULL)",id)
    run("UPDATE meta SET scope=?,phase='initialise'",pack(scope))
    db.exec('COMMIT')
    coupure() // avant toute tentative
  }
  if(cmd==='etat') return [m.g,m.phase,liste('SELECT id,etat,ordre,g FROM missions ORDER BY id'),
    liste('SELECT g,op,id,etat FROM journal ORDER BY n')]
  assert(m.scope && m.phase!=='ferme' && (m.phase!=='fermeture' || cmd==='retour'))
  const scope=parse(m.scope)
  assert.deepEqual(scope,contexte(m.session,cle.pub,scope[3]))
  if(cmd==='prise') {
    const g=m.g+1, owner=nonce()
    assert.equal(String(m.g),token,'prise dépassée')
    assert.equal(run("UPDATE meta SET g=?,titulaire=?,phase='releve' WHERE g=?",g,owner,m.g).changes,1)
    run("UPDATE journal SET etat='perdu' WHERE etat='envoi'")
    run('INSERT INTO prises VALUES(?,?)',g,owner)
    return [g,owner]
  }
  assert.deepEqual(parse(token),[m.g,m.titulaire],'titulaire dépassé')
  const attente=one("SELECT * FROM journal WHERE etat='envoi'")
  const phase=x=>run('UPDATE meta SET phase=?',x)
  if(cmd==='suite' || cmd==='reserver') {
    assert(!attente,'appel déjà en cours')
    let op=m.phase, id=null
    if(op==='actif') {
      const j=one("SELECT id FROM missions WHERE etat='pret' ORDER BY rowid LIMIT 1")
      if(!j) return ['termine']
      id=j.id
      op='depot'
    }
    assert(['lire','releve','depot'].includes(op))
    const q=[scope,op,m.g,m.titulaire,nonce(),Date.now(),id,mandat]
    const paquet=cle.seal(q)
    if(id) assert.equal(run("UPDATE missions SET etat='incertain',ordre=?,g=? WHERE id=? AND etat='pret'",hash(q),m.g,id).changes,1)
    run("INSERT INTO journal(g,op,id,paquet,etat) VALUES(?,?,?,?,'envoi')",m.g,op,id,paquet)
    if(cmd==='reserver') {
      assert.equal(id,'K')
      db.exec('COMMIT')
      coupure() // réservation irréversible, zéro octet remis au transport
    }
    return [op,id,paquet]
  }
  if(cmd==='fin') {
    assert(!attente && m.phase==='actif' && !one("SELECT 1 FROM missions WHERE etat IN ('pret','incertain')"))
    const paquet=cle.seal([scope,'fin',m.g,m.titulaire,nonce(),Date.now(),null,mandat])
    run("INSERT INTO journal(g,op,paquet,etat) VALUES(?,'fin',?,'envoi')",m.g,paquet)
    phase('fermeture')
    return ['fin',null,paquet]
  }
  assert(['retour','interrompre'].includes(cmd) && attente && attente.g===m.g)
  const q=authentic(attente.paquet,cle.pub)
  verifier(q,scope)
  const [,op,g,owner,d,t,id]=q
  assert.deepEqual([op,g,owner,id],[attente.op,m.g,m.titulaire,attente.id])
  const preuve=authentic(arg,scope[3])
  const [,,,,statut,vue]=preuve
  assert.deepEqual(preuve,[scope,hash(q),g,d,statut,vue])
  if(op!=='depot') assert.equal(statut,op)
  if(op!=='lire') assert.equal(vue,null)
  if(op==='releve') phase('lire')
  if(op==='depot') {
    assert(['applique','attente'].includes(statut))
    assert.equal(run("UPDATE missions SET etat=? WHERE id=? AND ordre=? AND etat='incertain'",
      statut==='applique'?'confirme':'bloque',id,hash(q)).changes,1)
  }
  if(op==='lire') {
    assert(Array.isArray(vue) && vue.length<=noms.length)
    const presents=new Set()
    for(const ligne of vue) {
      const [i]=ligne
      const x=one('SELECT ordre,g FROM missions WHERE id=?',i)
      assert(noms.includes(i) && !presents.has(i) && x?.ordre)
      assert.deepEqual(ligne,[i,x.ordre,sujets[i].toUpperCase(),x.g])
      presents.add(i)
    }
    for(const [i,etat] of liste('SELECT id,etat FROM missions')) {
      if(etat==='confirme') assert(presents.has(i),'recul')
      if(presents.has(i)) run("UPDATE missions SET etat='confirme' WHERE id=?",i)
      else if(etat==='incertain') run("UPDATE missions SET etat='bloque' WHERE id=?",i)
    }
    phase('actif')
  }
  if(op==='fin') phase('ferme')
  run("UPDATE journal SET etat='valide',preuve=? WHERE n=?",arg,attente.n)
  validTime(t)
  if(cmd==='interrompre') {
    assert.deepEqual([op,id,statut],['depot','L','applique'])
    coupure() // après dépôt, avant COMMIT de la confirmation
  }
  return [statut,id]
}
try {
  const reponse=supervise()
  db.exec('COMMIT')
  console.log('CAP151 '+pack(reponse))
} finally {db.close()}
