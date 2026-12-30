// Banc privé, un poste par session. Le canal initial lie les clés des deux postes.
import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { DatabaseSync } from 'node:sqlite'
import { pathToFileURL } from 'node:url'
import { identity, authentic, hash, parse, pack, validTime } from './registre150.mjs'

export const sujets = {J:'jasmin', K:'kiwi', L:'lilas', M:'menthe'}
export const noms = Object.keys(sujets)
export const mandat = [1,1,1,1] // politique, capacité, mandat, droit effectif
export const contexte = (session,mac,distant)=>['CAP151',session,mac,distant,'supervision','destination',hash(sujets)]
export function ouvrirDB(file,init) {
  assert.equal(existsSync(file),!init,'état manquant ou déjà initialisé')
  const db=new DatabaseSync(file)
  db.exec('PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL; PRAGMA busy_timeout=3000; BEGIN IMMEDIATE')
  return db
}
export function verifier(q,scope) {
  const [s,op,g,owner,d,t,id,grant]=q
  assert.deepEqual(q,[scope,op,g,owner,d,t,id,mandat])
  assert(Number.isSafeInteger(g) && g>0)
  for(const z of [owner,d]) assert(typeof z==='string' && /^[a-zA-Z0-9_-]{32}$/.test(z))
  assert(op==='depot' ? noms.includes(id) : ['releve','lire','fin'].includes(op) && id===null)
  validTime(t)
}
function distant(cmd,arg) {
  const init=cmd==='ouvrir'
  const db=ouvrirDB('destination.db',init)
  const cle=identity(init)
  const run=(s,...a)=>db.prepare(s).run(...a)
  const one=(s,...a)=>db.prepare(s).get(...a)
  const liste=(s)=>db.prepare(s).all().map(Object.values)
  const vue=()=>liste('SELECT id,ordre,resultat,g FROM effets ORDER BY id')
  const autorite=()=>one('SELECT * FROM autorite')
  try {
    if(init) {
      const [session,mac]=parse(arg)
      assert.match(session,/^[A-Za-z0-9_-]{32}$/)
      assert.notEqual(mac,cle.pub)
      const scope=contexte(session,mac,cle.pub)
      db.exec(`CREATE TABLE autorite(scope TEXT,g INTEGER,titulaire TEXT,droits TEXT,fermee INTEGER);
        CREATE TABLE appels(defi TEXT PRIMARY KEY, op TEXT, g INTEGER,id TEXT,ordre TEXT UNIQUE);
        CREATE TABLE depots(id TEXT PRIMARY KEY,ordre TEXT UNIQUE,g INTEGER,paquet TEXT,etat TEXT);
        CREATE TABLE effets(id TEXT PRIMARY KEY,ordre TEXT UNIQUE,resultat TEXT,g INTEGER)`)
      run('INSERT INTO autorite VALUES(?,0,NULL,?,0)',pack(scope),pack(mandat))
      db.exec('COMMIT')
      return cle.seal([scope,'pret',mandat])
    }
    const a=autorite(), scope=parse(a.scope)
    assert.equal(scope[3],cle.pub)
    const courant=(q)=>!a.fermee && a.droits===pack(mandat) && q[2]===a.g && q[3]===a.titulaire
    // Contrôle au moment de l'effet, sous le même verrou que le changement de génération.
    function livrer(row) {
      const q=authentic(row.paquet,scope[2])
      assert.equal(hash(q),row.ordre)
      assert.deepEqual([q[0],q[1],q[6],q[7]],[scope,'depot',row.id,mandat])
      assert.equal(row.etat,'attente')
      let etat='obsolete'
      if(courant(q)) {
        validTime(q[5])
        run('INSERT INTO effets VALUES(?,?,?,?)',row.id,row.ordre,sujets[row.id].toUpperCase(),a.g)
        etat='applique'
      }
      run('UPDATE depots SET etat=? WHERE id=?',etat,row.id)
      return etat
    }
    // Commandes du laboratoire, inaccessibles via les ordres signés.
    if(cmd==='retard') {
      const etat=livrer(one("SELECT * FROM depots WHERE id='M'"))
      db.exec('COMMIT')
      return etat
    }
    if(cmd==='constat') {
      assert.equal(one('PRAGMA integrity_check').integrity_check,'ok')
      return pack([a.g,a.fermee,parse(a.droits),vue(),
        liste('SELECT id,ordre,g,etat FROM depots ORDER BY id'),
        liste('SELECT op,g,id,ordre FROM appels ORDER BY rowid')])
    }
    assert.equal(cmd,'servir')
    const q=authentic(arg,scope[2])
    verifier(q,scope)
    const [,op,g,owner,d,t,id]=q
    const order=hash(q)
    assert(!a.fermee && a.droits===pack(mandat),'fermé')
    if(op==='releve') {
      assert(g>a.g,'génération dépassée')
      run('UPDATE autorite SET g=?, titulaire=?',g,owner)
    } else assert(courant(q),'ancien titulaire')
    run('INSERT INTO appels VALUES(?,?,?,?,?)',d,op,g,id,order)
    let etat=op
    if(op==='depot') {
      run("INSERT INTO depots VALUES(?,?,?,?,'attente')",id,order,g,arg)
      // M reste en transit dans la file du transport. Aucun renvoi lors de sa libération.
      etat=id==='M'?'attente':livrer(one('SELECT * FROM depots WHERE id=?',id))
    }
    if(op==='fin') {
      assert(!one("SELECT 1 FROM depots WHERE etat='attente'"))
      run('UPDATE autorite SET fermee=1,droits=?',pack([2,0,0,0]))
    }
    const preuve=cle.seal([scope,order,g,d,etat,op==='lire'?vue():null])
    validTime(t)
    db.exec('COMMIT')
    return preuve
  } finally {db.close()}
}
if(process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href)
  console.log('CAP151 '+distant(...process.argv.slice(2)))
