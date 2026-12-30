import {readFileSync as lire,existsSync as existe} from 'node:fs'
import {strict as exiger} from 'node:assert'
import {resolve,sep} from 'node:path'
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {mkdtempSync} from 'node:fs'
const texte=p=>lire(p,'utf8')
const dossier=mkdtempSync('target/verification-site-')
execFileSync(process.execPath,['demo/construire.mjs',dossier+'/autonome.html'])
exiger.deepEqual(lire(dossier+'/autonome.html'),lire('demo/Essayer-CAP.html'))
execFileSync(process.execPath,['demo/apercus.mjs',dossier])
const apercus=['intervenants','poursuivre','mobile']
for(const nom of apercus)exiger.deepEqual(lire(dossier+'/'+nom+'.html'),lire('docs/'+nom+'.html'))
execFileSync(process.execPath,['demo/web.mjs',dossier+'/essai.html'])
exiger.deepEqual(lire(dossier+'/essai.html'),lire('docs/essai.html'))
execFileSync(process.execPath,['demo/english.mjs',dossier+'/en'])
exiger.deepEqual(lire(dossier+'/en/Try-CAP.html'),lire('demo/Try-CAP.html'))
for(const f of ['essai',...apercus])exiger.deepEqual(lire(dossier+'/en/'+f+'.html'),lire('docs/en/'+f+'.html'))
for(const langue of ['fr','en'])for(const f of ['index','retour','essai',...apercus]){
    const racine=langue==='fr'?'docs':'docs/en'
    const s=texte(racine+'/'+f+'.html')
    exiger.ok(s.includes('<html lang="'+langue+'"'),racine+'/'+f)
    if(f==='essai'||f==='mobile'){
        exiger.match(s,/id="langue"/)
        const js=s.match(/<script[^>]*>([\s\S]*?)<\/script>/)[1]
        const hash=createHash('sha256').update(js.replace(/\r\n?/g,'\n')).digest('base64')
        exiger.ok(s.includes("script-src 'sha256-"+hash+"'"))
        if(f==='essai'){
            const passages=["La marea sube al amanecer.","La marée monte à l’aube.","The boats return at dusk.","Les bateaux rentrent au crépuscule."]
            let i=-1
            for(const passage of passages){
                const j=js.indexOf(passage,i+1)
                exiger.ok(j>i,'texte original puis réponse, dans les deux éditions')
                i=j
            }
        }
    }
    exiger.match(s,/content="no-referrer"/)
    exiger.match(s,/default-src 'none'/)
    exiger.match(s,/form-action 'none'/)
    const brouillon='<form id="brouillon" hidden autocomplete="off">'
    if(f==='essai')exiger.ok(s.includes(brouillon))
    const corps=f==='essai'?s.replace(brouillon,''):s
    exiger.doesNotMatch(corps,/<form\b|<iframe\b|\/edit\b|responseDestination|sendBeacon|localStorage|indexedDB|XMLHttpRequest/i)
    if(f==='mobile'){
        // Le même script sert au banc local. L’aperçu autonome interdit les connexions.
        exiger.match(s,/connect-src 'none'/)
        exiger.match(s,/const demo=missions\(\)/)
        const statuts=html=>Array.from(html.matchAll(/\betat:"([^"]+)"/g),m=>m[1])
        exiger.deepEqual(statuts(s),['À décider','En cours','En pause','En cours'])
        const fonction=html=>html.slice(html.indexOf('function agir('),html.indexOf('const demo=missions()'))
        exiger.ok(fonction(s).length>300)
        exiger.equal(fonction(s),fonction(texte('docs/mobile.html')))
    }else exiger.doesNotMatch(s,/fetch\(/i)
    if(f!=='essai'&&f!=='mobile')exiger.doesNotMatch(s,/<script\b/i)
    for(const [,attr,chemin] of s.matchAll(/\b(href|src|poster)="([^"]+)"/g)){
        if(chemin.startsWith('https://')){
            exiger.equal(attr,'href')
            exiger.ok(['github.com','docs.github.com','docs.google.com','policies.google.com'].includes(new URL(chemin).hostname))
        }else if(chemin.startsWith('#'))exiger.ok(s.includes('id="'+chemin.slice(1)+'"'))
        else {
            const [local,ancre]=chemin.split('#')
            const fichier=local.replace(/\?v=2$/,'')
            const cible=resolve(racine,fichier)
            exiger.ok(cible.startsWith(resolve('docs')+sep)&&existe(cible),chemin)
            if(ancre)exiger.ok(texte(cible).includes('id="'+ancre+'"'))
        }
    }
}
const essai=texte('docs/essai.html')
exiger.match(essai,/id="apparence"/)
exiger.match(essai,/Ce bilan recompte les échanges fictifs/)
exiger.match(texte('docs/intervenants.html'),/4 contributions · 5 traces/)
exiger.match(texte('docs/poursuivre.html'),/Écart à vérifier/)
for(const nom of apercus)exiger.ok(texte('docs/index.html').includes('href="'+nom+'.html"'))
const code=essai.match(/<script type="module">([\s\S]*?)<\/script>/)[1]
const somme=createHash('sha256').update(code.replace(/\r\n?/g,'\n')).digest('base64')
exiger.ok(essai.includes("script-src 'sha256-"+somme+"'"))
exiger.match(essai,/href="retour.html" target="_blank" rel="noopener noreferrer"/)
exiger.match(texte('docs/index.html'),/preload="none"/)
exiger.match(texte('docs/retour.html'),/https:\/\/docs\.google\.com\/forms\/d\/e\/[\w-]+\/viewform"/)
for(const f of ['LibreBaskerville-normal.woff2','LibreBaskerville-italic.woff2','SourceSans3-normal.woff2','librebaskerville-OFL.txt','sourcesans3-OFL.txt']){
    exiger.deepEqual(lire('docs/polices/'+f),lire('ui/polices/'+f))
}
for(const f of ['CAP-Palier.svg','CAP-Seuil.svg'])exiger.deepEqual(lire('docs/'+f),lire('ui/signes/'+f))
// Le dessin du lettrage et la composition viennent de l’ouverture du lecteur.
const accueil=texte('docs/index.html')
const retour=texte('docs/retour.html')
const css=texte('ui/style.css')
const ouverture=css.slice(css.indexOf('.opening{'),css.indexOf('.skin:has(#espace')).trim()
const palier=texte('ui/signes/CAP-Palier.svg').trim()
const marque=texte('ui/index.html').match(/<span class="brand">[{]{2}CAP-Palier[}]{2}<\/span><span class="statement"[^>]*>.*?<\/span>/)[0]
exiger.ok(ouverture.length>800 && texte('docs/cap.css').includes(ouverture))
exiger.ok(accueil.includes(marque.replace('{{CAP-Palier}}',()=>palier)))
exiger.match(accueil,/<a class="enter" href="essai.html"/)
exiger.match(retour,/class="lockup"[^>]*><img class="emblem" src="CAP-Seuil.svg"[^>]*><img class="brand" src="CAP-Palier.svg"/)
for(const page of [accueil,retour,texte('docs/cap.css')])exiger.doesNotMatch(page,/phare\.svg/i)
const bandeau='demo/Ouverture-CAP.png'
exiger.ok(texte('README.md').includes('src="'+bandeau+'" width="460" alt="CAP · L’avenir a une mémoire."'))
exiger.deepEqual(Array.from(lire(bandeau).subarray(0,8)),[137,80,78,71,13,10,26,10])
for(const f of ['README.md','.github/ISSUE_TEMPLATE/retour.yml'])exiger.doesNotMatch(texte(f),/phare/i)
console.log('OK · assemblage, liens, licence des polices, identité, confidentialité, empreinte du script')

// Keep the two editions and the offline example discoverable together.
for(const suffixe of ['.md','.en.md']){
    const accueil=texte(suffixe==='.md'?'docs/index.html':'docs/en/index.html')
    const guide=texte('README'+suffixe)
    for(const nom of ['ARCHITECTURE','ECOSYSTEM','ROADMAP','experiments/recovery/README']){
        const lien=nom+suffixe
        exiger.ok(guide.includes(']('+lien+')')&&existe(lien),lien)
        if(nom!=='ARCHITECTURE')exiger.ok(accueil.includes('/blob/main/'+lien+'"'),lien)
    }
    for(const outil of ['Claude','Google Antigravity','Gemini','Codex','Grok Build','Zotero']){
        exiger.ok(texte('ECOSYSTEM'+suffixe).includes(outil),outil)
    }
    for(const page of [accueil,guide,texte('ROADMAP'+suffixe)]){
        exiger.ok(page.includes('0.3.4')&&page.includes('61'))
    }
    exiger.ok(texte('experiments/recovery/README'+suffixe).includes('node experiments/recovery/check.mjs'))
}
console.log('OK · FR / EN · 0.3.4 · documents et accès au banc de reprise')

// Both editions are static views of the same four fictional records.
execFileSync(process.execPath,['demo/reprise.mjs','--check'])
for(const en of [false,true]){
    const langue=en?'en':'fr'
    const suffixe=en?'.en.md':'.md'
    const racine=en?'docs/en':'docs'
    const page=texte(racine+'/reprise.html')
    const accueil=texte(racine+'/index.html')
    exiger.match(accueil,/href="reprise\.html"/)
    exiger.ok(page.includes('<html lang="'+langue+'">'))
    exiger.ok(page.includes('href="'+(en?'../':'en/')+'reprise.html"'))
    exiger.ok(page.includes("default-src 'none'")&&page.includes("connect-src 'none'"))
    exiger.ok(page.includes('content="no-referrer"')&&page.includes("form-action 'none'"))
    exiger.doesNotMatch(page,/<(?:script|iframe|form)\b|(?:href|src)="javascript:/i)
    exiger.deepEqual([...page.matchAll(/<details id="case-(.)"/g)].map(m=>m[1]),['J','K','L','M'])
    exiger.deepEqual([...page.matchAll(/<code lang="fr">([^<]+)<\/code>/g)].map(m=>m[1]),
        ['jasmin','kiwi','lilas','menthe'])
    const actions=[...page.matchAll(/<li>Action\s*:\s*([^<]+)<\/li>/g)].map(m=>m[1])
    exiger.deepEqual(actions,en?['View','Block','View','Block']:['Consulter','Bloquer','Consulter','Bloquer'])
    for(const nom of ['README','MISSION','ROADMAP','ARCHITECTURE','ECOSYSTEM','CHANGELOG','SECURITY','experiments/recovery/README']){
        const fichier=nom+suffixe
        exiger.ok(existe(fichier)&&texte(fichier).includes(']('),fichier)
    }
    for(const doc of [accueil,page,texte('MISSION'+suffixe),texte('README'+suffixe),texte('ROADMAP'+suffixe)]){
        for(const ref of ['CAP-151','CAP-152','0.3.4']) exiger.ok(doc.includes(ref),ref)
    }
    for(const [,url] of page.matchAll(/(?:href|src)="([^"]+)"/g)){
        if(url==='https://github.com/MichaelPierrot/CAP/tree/cap-151-local')continue
        if(url.startsWith('https://')){
            const prefixe='https://github.com/MichaelPierrot/CAP/blob/main/'
            exiger.ok(url.startsWith(prefixe)&&existe(url.slice(prefixe.length).split('#')[0]),url)
        }else{
            const [file,id]=url.split('#')
            const cible=resolve(racine,file.split('?')[0])
            exiger.ok(cible.startsWith(resolve('docs')+sep)&&existe(cible),url)
            if(id)exiger.ok(texte(cible).includes('id="'+id+'"'))
        }
    }
}
console.log('OK · CAP-151 · 4 fiches FR / EN · originaux, actions, liens et périmètre')
