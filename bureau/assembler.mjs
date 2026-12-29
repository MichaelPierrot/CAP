// Lecteur autonome · à construire sur le système de destination.
import {spawnSync} from 'node:child_process'
import {mkdirSync,copyFileSync,mkdtempSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
const racine=fileURLToPath(new URL('../',import.meta.url))
const cible=resolve(process.argv[2]??'dist/lecteur')
process.chdir(racine)
function lancer(exe,...args){
    const r=spawnSync(exe,args,{stdio:'inherit'})
    if(r.error)throw r.error
    if(r.status!==0)throw Error('Échec de construction')
}
const sortie=resolve('target','lecteur')
mkdirSync(sortie,{recursive:true})
const etape=mkdtempSync(join(sortie,'ui-'))
lancer(process.execPath,'node_modules/typescript/bin/tsc','--project','tsconfig.json','--outDir',etape)
lancer('cargo','build','--release','--offline','--locked','-p','cap-bureau','--target-dir',sortie)
lancer(process.execPath,'ui/assembler.mjs',join(etape,'index.html'),etape,join(etape,'bureau/hote.js'),'0.3.4')
const exe=process.platform==='win32'?'cap-bureau.exe':'cap-bureau'
mkdirSync(resolve(cible,'..'),{recursive:true})
mkdirSync(cible)
copyFileSync(join(etape,'index.html'),join(cible,'index.html'))
copyFileSync(join(sortie,'release',exe),join(cible,exe))
