// CAP-150. Banc uniquement. Un répertoire privé neuf par destinataire.
import assert from 'node:assert/strict'
import { DatabaseSync } from 'node:sqlite'
import { readFileSync, writeFileSync, existsSync } from 'node:fs'
import { randomBytes, generateKeyPairSync, createPublicKey, createPrivateKey, sign, verify, createHash } from 'node:crypto'
import { pathToFileURL } from 'node:url'

process.umask(0o077)
export const pack=x=>Buffer.from(JSON.stringify(x)).toString('base64url')
export const hash=x=>createHash('sha256').update(pack(x)).digest('base64url')
export const nonce=()=>randomBytes(24).toString('base64url')
export const words={F:'flore',G:'givre',H:'houle',I:'iris'}
export const head=rows=>[rows.length,hash(rows)]
export function parse(s) {
  assert(typeof s==='string' && s.length<=12000)
  const x=JSON.parse(Buffer.from(s,'base64url'))
  assert(Array.isArray(x))
  assert.equal(pack(x),s)
  return x
}
const pub=k=>createPublicKey(k).export({format:'der',type:'spki'}).toString('base64url')
export function identity(fresh) {
  if(fresh) {
    const k=generateKeyPairSync('ed25519').privateKey
    writeFileSync('agent.der',k.export({format:'der',type:'pkcs8'}),{flag:'wx'})
  }
  const k=createPrivateKey({key:readFileSync('agent.der'),format:'der',type:'pkcs8'})
  return {pub:pub(k),seal:x=>pack([x,sign(null,Buffer.from(pack(x)),k).toString('base64url')])}
}
export function authentic(s,p) {
  const [x,t]=parse(s)
  assert.equal(s,pack([x,t]))
  const k=createPublicKey({key:Buffer.from(p,'base64url'),format:'der',type:'spki'})
  const sig=Buffer.from(t,'base64url')
  assert.equal(k.asymmetricKeyType,'ed25519')
  assert.equal(sig.toString('base64url'),t)
  assert(verify(null,Buffer.from(pack(x)),k,sig))
  return x
}
export function validTime(start,now=Date.now()) {
  assert(Number.isSafeInteger(start) && start<=now+5000 && now<start+180000,'délai')
}
export const initial=[1,1,1,1,1] // politique, génération, capacité, mandat, droit effectif
export function remote(action,arg) {
  assert(['ouvrir','servir','restauree'].includes(action))
  const init=action==='ouvrir'
  assert.equal(existsSync('ancre.db'),!init)
  const file=action==='restauree'?'copie.db':'registre.db'
  assert.equal(existsSync(file),!init)
  const agent=identity(init)
  const db=new DatabaseSync('ancre.db')
  try {
    db.exec("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL")
    db.prepare('ATTACH DATABASE ? AS vue').run(file)
    db.exec('PRAGMA vue.synchronous=FULL; BEGIN IMMEDIATE')
    if(init) {
      const [session,emitter]=parse(arg)
      assert.match(session,/^[A-Za-z0-9_-]{32}$/)
      assert.notEqual(agent.pub,emitter)
      const scope=['CAP150',session,emitter,agent.pub,'mac','cloud']
      db.exec(`CREATE TABLE autorite(scope TEXT, droits TEXT, repere TEXT, places INTEGER);
        CREATE TABLE tentatives(id TEXT PRIMARY KEY,defi TEXT UNIQUE,ordre TEXT UNIQUE);
        CREATE TABLE demandes(defi TEXT PRIMARY KEY, nature TEXT, mission TEXT, statut TEXT);
        CREATE TABLE vue.effets(id TEXT PRIMARY KEY,ordre TEXT UNIQUE,effet TEXT, signatures TEXT);`)
      db.prepare('INSERT INTO autorite VALUES(?,?,?,2)').run(pack(scope),pack(initial),pack(head([])))
      db.exec("COMMIT; VACUUM vue INTO 'ancienne.db'")
      return agent.seal([scope,'pret',initial,head([])])
    }
    const a=db.prepare('SELECT * FROM autorite').get()
    const scope=parse(a.scope), rights=parse(a.droits), anchor=parse(a.repere)
    assert.equal(scope[3],agent.pub)
    const q=authentic(arg,scope[2])
    const [context,mode,id,challenge,start,grant,known]=q
    assert.deepEqual(context,scope)
    assert(['lire','agir'].includes(mode) && Object.hasOwn(words,id))
    assert.deepEqual(q,[scope,mode,id,challenge,start,grant,known])
    assert.match(challenge,/^[A-Za-z0-9_-]{32}$/)
    validTime(start)
    const read=()=>db.prepare('SELECT id,ordre,effet,signatures FROM vue.effets ORDER BY id').all().map(Object.values)
    assert(!db.prepare('SELECT 1 FROM demandes WHERE defi=? UNION SELECT 1 FROM tentatives WHERE defi=?').get(challenge,challenge),'défi consommé')
    const respond=(status,rows=null)=>{
      const observed=rows && head(rows)
      db.prepare('INSERT INTO demandes VALUES(?,?,?,?)').run(challenge,mode,id,status)
      const answer=agent.seal([scope,'retour',hash(q),challenge,rights,status,rows,observed])
      validTime(start)
      db.exec('COMMIT')
      return answer
    }
    if(!rights.slice(2).every(v=>v===1) || pack(grant)!==a.droits) return respond('refus')
    let rows=read()
    if(pack(head(rows))!==pack(anchor)) return respond('recul')
    if(mode==='lire') return respond('lu',rows)
    if(action!=='servir' || pack(known)!==a.repere || rows.some(r=>r[0]===id) || db.prepare('SELECT 1 FROM tentatives WHERE id=?').get(id)) return respond('conflit')
    if(a.places<=0) return respond('epuise')
    db.prepare('INSERT INTO tentatives VALUES(?,?,?)').run(id,challenge,hash(q))
    db.exec('COMMIT; BEGIN IMMEDIATE')
    // Tout changement entre réservation et acte prive la tentative de son autorisation.
    assert.deepEqual(db.prepare('SELECT * FROM autorite').get(),a)
    assert.equal(pack(head(read())),a.repere)
    validTime(start)
    const value=words[id].toUpperCase()
    const received=agent.seal(['recu',hash(q)])
    const result=agent.seal(['traite',hash(received),value])
    const ack=agent.seal(['clos',hash(result)])
    db.prepare('INSERT INTO vue.effets VALUES(?,?,?,?)').run(id,hash(q),value,pack([received,result,ack]))
    rows=read()
    db.prepare('UPDATE autorite SET repere=?,places=places-1').run(pack(head(rows)))
    if(id==='H') process.exit(73) // injection avant COMMIT
    return respond('valide',rows)
  } finally { db.close() }
}
if(process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href)
  console.log('CAP150 '+remote(...process.argv.slice(2)))
