// Assemblage hors ligne. L’adaptateur de la fenêtre est fourni par l’hôte.
import fs from 'node:fs'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
const [destination,compilation,adaptateur,version]=process.argv.slice(2)
const source=f=>fs.readFileSync(new URL(f,import.meta.url),'utf8')
const contenu=f=>fs.readFileSync(new URL('polices/'+f,import.meta.url),'base64')
const polices=[
    ['LibreBaskerville','Libre Baskerville','normal'],
    ['LibreBaskerville','Libre Baskerville','italic'],
    ['SourceSans3','Source Sans 3','normal']
].map(([nom,famille,style])=>
    "@font-face{font-family:'"+famille+"';font-weight:400;font-style:"+style+
    ";font-display:swap;src:url(data:font/woff2;base64,"+contenu(nom+'-'+style+'.woff2')+") format('woff2')}"
).join('\n')
const licences=['../LICENSE.md','../CHANGELOG.md','signes/LICENCE.txt','polices/librebaskerville-OFL.txt','polices/sourcesans3-OFL.txt']
    .map(source).join('\n\n').replaceAll('&','&amp;').replaceAll('<','&lt;')
function signe(_,nom){
    const svg=source('signes/'+nom+'.svg').trim()
    if(!svg.startsWith('<svg')||!svg.endsWith('</svg>')||/<(?!\/?(?:svg|title|rect|path|circle|polyline|line|polygon|g|ellipse)\b)|\bon\w+=|href|style=/i.test(svg))throw Error(nom)
    if(nom.startsWith('CAP-'))return svg
    return '<span class="ico" aria-hidden="true">'+svg.replace('stroke-width="2"','stroke-width="1.65"')+'</span>'
}
const traduction=source('langue.js')+'\nfunction langueCap(){installerLangue('+JSON.stringify(JSON.parse(source('en.json')))+',false)}'
const js='langueCap();\n'+[adaptateur,join(compilation,'ui/app.js'),join(compilation,'ui/echanges.js')].map(f=>fs.readFileSync(f,'utf8')).join('\n;/*interface-commune*/\n')+'\n;'+traduction
if(/<\/script/i.test(js))throw Error('Script non intégrable')
const hash=createHash('sha256').update(js.replace(/\r\n?/g,'\n')).digest('base64')
const html=source('index.html').replace('{{VERSION}}',()=>version).replace('{{HASH}}',()=>hash)
    .replace(/\{\{([a-zA-Z-]+)\}\}/g,(m,n)=>n==='LICENCES'?licences:signe(m,n))
    .replace('/*STYLE*/',()=>polices+'\n'+source('style.css')).replace('/*SCRIPT*/',()=>js)
fs.writeFileSync(destination,html,{flag:'wx'})
