import { mkdirSync,copyFileSync,constants } from 'node:fs'
import { join,isAbsolute } from 'node:path'
import { fileURLToPath } from 'node:url'
import { spawnSync } from 'node:child_process'
import { DatabaseSync } from 'node:sqlite'
import assert from 'node:assert/strict'
import { parse } from '../src/registre150.mjs'

export function site(root) {
  assert(isAbsolute(root))
  process.umask(0o077)
  mkdirSync(root)
  for(const name of ['mac','cloud']) mkdirSync(join(root,name))
  function call(side,action,s='',code=0) {
    const script=fileURLToPath(new URL('../src/'+(side==='mac'?'pilote':'registre')+'150.mjs',import.meta.url))
    const r=spawnSync(process.execPath,['--no-warnings',script,action,s],{
      cwd:join(root,side),timeout:7000,encoding:'utf8'
    })
    assert.ifError(r.error)
    assert.equal(r.status,code,r.stderr.slice(0,200))
    if(code) {
      assert.equal(r.stdout,'')
      if(code===1) assert.match(r.stderr,/AssertionError/)
      return ''
    }
    return r.stdout.match(/^CAP150 ([a-z0-9_-]+)\n$/i)[1]
  }
  const mac=(...x)=>call('mac',...x)
  const cloud=(...x)=>call('cloud',...x)
  const begin=mac('ouvrir')
  const ready=cloud('ouvrir',begin)
  assert.deepEqual(parse(mac('lier',ready)),['lie'])
  const copy=()=>copyFileSync(join(root,'cloud','ancienne.db'),join(root,'cloud','copie.db'),constants.COPYFILE_EXCL)
  function inspect(name,fn,write=false) {
    const db=new DatabaseSync(join(root,'cloud',name+'.db'),{readOnly:!write})
    try { return fn(db) } finally { db.close() }
  }
  return {root,mac,cloud,copy,inspect}
}
