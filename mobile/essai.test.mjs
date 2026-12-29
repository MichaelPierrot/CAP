import test from 'node:test'
import assert from 'node:assert/strict'
import {request} from 'node:http'
import {association,ouvrir,codeQR} from './banc.mjs'
import {page} from './page.mjs'

const action={id:0,revision:1,choix:'Accepter'}
function attendre(s){
    const {numero,cle}=s.appel('/demande',{invitation:s.invitation})
    return {numero,cle}
}
test('aucune mission dans la page servie, aperçu autonome sans connexion',()=>{
    assert.doesNotMatch(page(),/Atlas des littoraux|Herbier des dunes|serviceWorker|rel="manifest"/)
    assert.match(page(true),/connect-src 'none'/)
    assert.match(page(true),/Atlas des littoraux/)
})
test('un seul écran, aucun droit avant accord et aucun accès après révocation',()=>{
    const s=association()
    assert.equal(s.appel('/demande',{invitation:'autre'}),null)
    const {numero,cle}=attendre(s)
    assert.equal(s.appel('/demande',{invitation:s.invitation}),null)
    assert.equal(s.appel('/agir',{cle,...action}),null)
    assert.equal(s.confirmer(''),false)
    assert.equal(s.confirmer('000000'),false)
    assert.deepEqual(s.appel('/etat',{cle}),{etat:'attente'})
    assert.equal(s.confirmer(numero),true)
    assert.equal(s.confirmer(numero),false)
    assert.equal(s.appel('/etat',{cle:'autre'}),null)
    assert.equal(s.appel('/fermer',{cle:'autre'}),null)
    assert.equal(s.appel('/etat',{cle}).liste.length,4)
    s.cloturer()
    assert.equal(s.appel('/etat',{cle}),null)
    assert.equal(s.appel('/agir',{cle,...action}),null)
})
test('échéances strictes, veille et recul de l’horloge',()=>{
    let t=0,m=0
    const nouvelle=()=>association(()=>t,()=>m)
    let s=nouvelle()
    t+=120000
    assert.equal(s.appel('/demande',{invitation:s.invitation}),null)
    s=nouvelle()
    const {numero}=attendre(s)
    m+=120000
    assert.equal(s.confirmer(numero),false)
    s=nouvelle()
    t--
    assert.equal(s.verifier(),'ferme')
    s=nouvelle()
    const a=attendre(s)
    assert.ok(s.confirmer(a.numero))
    t+=600000
    assert.equal(s.appel('/agir',{cle:a.cle,...action}),null)
})
test('relecture après perte du reçu, deux avis sur la même version, arrêt incertain',()=>{
    const s=association()
    const {numero,cle}=attendre(s)
    assert.ok(s.confirmer(numero))
    const agir=a=>s.appel('/agir',{cle,...a})
    agir(action)
    const fiche=s.appel('/etat',{cle}).liste[0]
    assert.equal(fiche.avis,'Accepter')
    assert.equal(fiche.revision,2)
    assert.equal(agir(action).accepte,false)
    assert.equal(agir({...action,choix:'Refuser'}).accepte,false)
    assert.equal(agir({...action,id:1}).accepte,false)
    assert.equal(agir({...action,id:'1'}).accepte,false)
    const pause=agir({id:1,revision:1,choix:'Mettre en pause'})
    assert.equal(pause.liste[1].etat,'Pause à vérifier')
    const arret=agir({id:1,revision:2,choix:'Demander l’arrêt'})
    assert.equal(arret.liste[1].etat,'Arrêt à vérifier')
    assert.equal(agir({id:1,revision:3,choix:'Mettre en pause'}).accepte,false)
    assert.deepEqual(s.appel('/fermer',{cle}),{etat:'ferme'})
    assert.equal(s.appel('/etat',{cle}),null)
})
test('boucle locale, contenu du QR décodé, origine, double présentation et fermeture',async()=>{
    let numero
    const b=await ouvrir(n=>{numero=n})
    const u=new URL(b.lien)
    const poster=(route,objet,origine=u.origin)=>fetch(u.origin+route,{method:'POST',
        headers:{'Origin':origine,'Content-Type':'application/json'},body:JSON.stringify(objet)})
    try{
        const qr=codeQR(b.lien)
        const lien=new URL(qr.adresse)
        assert.equal(lien.hostname,'127.0.0.1')
        assert.equal(lien.search,'')
        const accueil=await fetch(lien)
        assert.equal(accueil.status,200)
        assert.equal(accueil.headers.get('cache-control'),'no-store')
        assert.ok(!(await accueil.text()).includes(lien.hash.slice(1)))
        const d={invitation:lien.hash.slice(1)}
        assert.equal((await poster('/demande',d,'null')).status,403)
        assert.equal((await poster('/demande',d,u.origin+'x')).status,403)
        assert.equal((await poster('/demande',{invitation:'a'.repeat(1025)})).status,403)
        assert.equal((await fetch(u.origin+'/etat')).status,403)
        const statut=await new Promise((ok,non)=>{
            const r=request(u,{headers:{Host:'example.org'}},rep=>{rep.resume();ok(rep.statusCode)})
            r.on('error',non)
            r.end()
        })
        assert.equal(statut,403)
        const reponses=await Promise.all([poster('/demande',d),poster('/demande',d)])
        assert.deepEqual(reponses.map(r=>r.status).sort(),[200,403])
        const admis=await reponses.find(r=>r.ok).json()
        assert.ok(numero===admis.numero && b.confirmer(numero))
        const avis={cle:admis.cle,...action}
        const etats=await Promise.all([poster('/agir',avis),poster('/agir',avis)])
        const corps=await Promise.all(etats.map(r=>r.json()))
        assert.deepEqual(corps.map(r=>r.accepte).sort(),[false,true])
        assert.ok(corps.every(r=>r.liste[0].revision===2))
        assert.equal((await poster('/fermer',{cle:admis.cle})).status,200)
        assert.equal((await poster('/etat',{cle:admis.cle})).status,403)
        assert.equal((await poster('/agir',{...avis,id:1,choix:'Mettre en pause'})).status,403)
        assert.equal((await poster('/demande',d)).status,403)
    }finally{await b.fermer()}
    await assert.rejects(fetch(u.origin))
})
test('trois comparaisons incorrectes clôturent cette invitation et elle seule',()=>{
    const s=association()
    const {numero,cle}=attendre(s)
    const suivant=association()
    const autre=attendre(suivant)
    for(let i=0;i<3;i++)assert.equal(s.confirmer('000000'),false)
    assert.equal(s.verifier(),'ferme')
    assert.equal(s.confirmer(numero),false)
    assert.equal(s.appel('/etat',{cle}),null)
    assert.equal(suivant.appel('/etat',{cle}),null)
    assert.ok(suivant.confirmer(autre.numero))
    assert.equal(suivant.appel('/agir',{cle,...action}),null)
})
