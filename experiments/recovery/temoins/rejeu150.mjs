import { parcours } from '../src/parcours150.mjs'
import { site } from './postes150.mjs'
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
const root=process.argv[2]
const s=site(root)
const cloud=(mode,id,packet)=>{
  if(id==='H' && mode==='agir') {
    s.cloud('servir',packet,73)
    return 'ARRET73'
  }
  return s.cloud('servir',packet)
}
const actions=await parcours({cloud,mac:s.mac,note:()=>{}})
writeFileSync(join(root,'mac','parcours.json'),JSON.stringify(actions),{flag:'wx'})
