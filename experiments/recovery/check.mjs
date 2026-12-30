// Offline, disposable test data. All agents run as child processes of this test.
import {strict as assert} from 'node:assert'
import {execFileSync} from 'node:child_process'
import {mkdtempSync,readFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

process.umask(0o077)
const root=mkdtempSync(join(resolve(tmpdir()),'cap-recovery-'))
console.log('Dossier privé / Private test directory',root)
const run=(name,dir)=>execFileSync(process.execPath,[
    '--no-warnings',fileURLToPath(new URL('./temoins/'+name+'150.mjs',import.meta.url)),join(root,dir)
],{timeout:120_000,encoding:'utf8'}).trim()
const safety=run('preuves','checks')
assert.match(safety,/TOTAL FRAICHEUR 32$/)
run('rejeu','trial')
const replay=run('constats','trial')
assert.match(replay,/TOTAL REPRISE PILOTE 29$/)
const history=JSON.parse(readFileSync(join(root,'trial','mac','parcours.json'),'utf8'))
assert.deepEqual(history.filter(([type])=>type==='appel').map(([,op,id])=>op+' '+id),
    ['agir F','agir H','lire H','agir G','lire G','lire I'])
console.log('32 + 29 contrôles réussis / checks passed')
console.log('F, G · confirmées / confirmed')
console.log('H, I · bloquées sans renvoi / blocked without resending')
