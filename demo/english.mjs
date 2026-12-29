import {readFileSync as read, writeFileSync as write, mkdirSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
const text=p=>read(p,'utf8')
const files=['essai','autonome','mobile','intervenants','poursuivre']
const original=n=>text(n==='autonome'?'demo/Essayer-CAP.html':'docs/'+n+'.html')
// Static public fixtures only. Do not feed user documents or live data into this build step.
// Translate exact labels and string literals. Leave identifiers, JSON receipts and original notices intact.
const labels=JSON.parse(text('demo/en.json'))
const used=new Set()
function tr(s){
 const key=s.trim()
 if(!Object.hasOwn(labels,key))return s
 const result=labels[key]
 if(!result || /[<>&"'\r\n]/.test(result))throw Error('Unsafe translation for '+key)
 used.add(key)
 return s.replace(key,()=>result)
}
// Static examples keep their data language for the whole session, including after a UI switch.
function convert(s,name){
 if(name==='intervenants'||name==='poursuivre'){
    return s.split(/(<!--[\s\S]*?-->|<style>[\s\S]*?<\/style>|<pre>[\s\S]*?<\/pre>|<[^>]*>)/).map((part,i)=>{
        if(i%2===0)return tr(part)
        return part.replace(/aria-label="([^"]*)"/g,(m,v)=>'aria-label="'+tr(v)+'"')
    }).join('')
 }
 if(name==='mobile'){
    // Restrict the fixture conversion to authored copy. Do not touch states or action tokens.
    const a=s.indexOf('function missions()'),b=s.indexOf('].map((m,id)',a)
    if(a<0||b<=a)throw Error('Missing mobile examples')
    const data=s.slice(a,b).replace(/\b(titre|sujet|suite|question):"([^"\\]*)"/g,
        (_,key,v)=>key+':"'+tr(v)+'"')
    return s.slice(0,a)+data+s.slice(b)
 }
 const start='const cas=['
 const end='window.capConfiguration='
 const a=s.indexOf(start),b=s.indexOf(end,a)
 if(a<0||b<=a)throw Error('Missing fixture boundaries')
 const data=s.slice(a,b).replace(/'(?:\\.|[^'\\\n])*'|"(?:\\.|[^"\\\n])*"/g,q=>q[0]+tr(q.slice(1,-1))+q[0])
 return s.slice(0,a).replace('12 échanges fictifs · Essayer « soleil »','12 échanges fictifs · Essayer « sunshine »')+data+s.slice(b)
}
const out=process.argv[2]
if(!out)throw Error('Pass a new output directory')
mkdirSync(out)
const digest=js=>createHash('sha256').update(js.replace(/\r\n?/g,'\n')).digest('base64')
const script=s=>s.match(/<script[^>]*>([\s\S]*?)<\/script>/)?.[1]
for(const name of files){
 const input=original(name)
 let html=convert(input,name).replace('<html lang="fr"','<html lang="en"')
    .replace('template=retour.yml','template=feedback.yml')
    .replace('/blob/main/LICENSE.md','/blob/main/LICENSE.en.md')
 const old=script(input)
 if(old){
    const from="script-src 'sha256-"+digest(old)+"'"
    if(!html.includes(from))throw Error(name+' · Unexpected source hash')
    html=html.replace(from,"script-src 'sha256-"+digest(script(html))+"'")
 }
 if(name==='essai'||name==='autonome'){
    const notes=['LICENSE.en.md','CHANGELOG.en.md'].map(text).join('\n\n').replaceAll('&','&amp;').replaceAll('<','&lt;')
    html=html.replace('<pre lang="en">',()=>'<pre lang="en">'+notes+'</pre><pre lang="fr">')
 }
 if(!html.includes('<html lang="en"'))throw Error(name)
 write(join(out,name==='autonome'?'Try-CAP.html':name+'.html'),html,{flag:'wx'})
}
for(const key of Object.keys(labels))if(!used.has(key))throw Error('Unused translation: '+key)
