import {readFileSync,writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {pathToFileURL} from 'node:url'

const bytes=f=>readFileSync(new URL(f,import.meta.url))
const source=f=>bytes(f).toString('utf8')
export function page(apercu=false){
    const familles=[['LibreBaskerville-normal','Libre Baskerville'],['SourceSans3-normal','Source Sans 3']]
    const polices=familles.map(([nom,famille])=>
        "@font-face{font-family:'"+famille+"';font-display:swap;src:url(data:font/woff2;base64,"+
        bytes('../ui/polices/'+nom+'.woff2').toString('base64')+") format('woff2')}").join('\n')
    const licences=['librebaskerville','sourcesans3'].map(n=>source('../ui/polices/'+n+'-OFL.txt'))
        .join('\n').replaceAll('--','—')
    const logo=source('../ui/signes/CAP-Palier.svg').replaceAll('#000000','currentColor')
    const local=apercu?source('missions.mjs').replace('export function missions','function missions')+'\nconst demo=missions()':'const demo=null'
    const langue=source('../ui/langue.js')+'\ninstallerLangue('+JSON.stringify(JSON.parse(source('../ui/en.json')))+',true);\n'
    const script=(langue+local+'\n'+source('interface.js')).replace(/\r\n?/g,'\n')
    if(/<\/script/i.test(script))throw Error('Script non intégrable')
    const hash=createHash('sha256').update(script).digest('base64')
    return source('interface.html').replace('{{LOGO}}',()=>logo).replace('/*POLICES*/',()=>polices)
        .replace('{{CONNEXION}}',apercu?"'none'":"'self'").replace('{{HASH}}',()=>hash)
        .replace('/*SCRIPT*/',()=>script).replace('{{LICENCES}}',()=>licences)
}
if(process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url){
    writeFileSync(process.argv[2],page(true),{flag:'wx',mode:0o600})
}
