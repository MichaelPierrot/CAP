// Hors application. Aucun routage vers le pilote ou les dossiers de CAP.
import {createServer} from 'node:http'
import {randomBytes,randomInt} from 'node:crypto'
import {createInterface} from 'node:readline'
import {spawnSync} from 'node:child_process'
import {pathToFileURL,fileURLToPath} from 'node:url'
import {missions} from './missions.mjs'
import {page} from './page.mjs'

const hote='127.0.0.1'
const alea=()=>randomBytes(24).toString('base64url')
export function association(heure=Date.now,chrono=()=>performance.now()){
    let etape='invitation',invitation=alea(),cle='',numero=''
    let debut=heure(),depart=chrono(),duree=120000,erreurs=0
    const suivi=missions()
    function cloturer(){
        etape='ferme'
        invitation=cle=numero=''
    }
    function verifier(){
        const age=heure()-debut,ecoule=chrono()-depart
        if(age<0 || ecoule<0 || Math.max(age,ecoule)>=duree)cloturer()
        return etape
    }
    function demande(id){
        if(verifier()!=='invitation' || id!==invitation)return null
        invitation=''
        etape='attente'
        cle=alea()
        numero=String(randomInt(100000,1000000))
        return {cle,numero}
    }
    function confirmer(n){
        // Une seule demande peut exister dans ce banc, aucun accord par HTTP.
        if(verifier()!=='attente' || !numero)return false
        if(n!==numero){
            if(++erreurs>=3)cloturer()
            return false
        }
        etape='ouvert'
        numero=''
        debut=heure()
        depart=chrono()
        duree=600000
        return true
    }
    function appel(route,corps){
        if(!corps || typeof corps!=='object' || Array.isArray(corps))return null
        if(route==='/demande')return demande(corps.invitation)
        const etat=verifier()
        if(!cle || corps.cle!==cle)return null
        if(route==='/fermer'){
            cloturer()
            return {etat:'ferme'}
        }
        if(route==='/etat')return etat==='ouvert'?{etat,liste:suivi.lire()}:{etat}
        if(route!=='/agir' || etat!=='ouvert')return null
        const accepte=suivi.agir(corps)
        return {etat,accepte,liste:suivi.lire()}
    }
    return {invitation,verifier,confirmer,cloturer,appel}
}
export async function ouvrir(informer,session=association()){
    const html=page()
    let adresse
    const serveur=createServer({requestTimeout:5000,headersTimeout:4000,keepAliveTimeout:2000},async(req,res)=>{
        const repondre=(statut,objet)=>{
            res.setHeader('Cache-Control','no-store')
            res.setHeader('X-Content-Type-Options','nosniff')
            res.setHeader('X-Frame-Options','DENY')
            res.setHeader('Referrer-Policy','no-referrer')
            res.setHeader('Cross-Origin-Resource-Policy','same-origin')
            res.setHeader('Content-Security-Policy',"frame-ancestors 'none'")
            res.setHeader('Content-Type',typeof objet==='string'?'text/html; charset=utf-8':'application/json')
            res.writeHead(statut)
            res.end(typeof objet==='string'?objet:JSON.stringify(objet))
        }
        const refus=()=>repondre(403,{etat:'ferme'})
        if(req.socket.remoteAddress!==hote || req.headers.host!==adresse?.host)return refus()
        if(req.method==='GET' && req.url==='/')return repondre(200,html)
        if(req.method!=='POST' || req.headers.origin!==adresse.origin ||
           req.headers['content-type']!=='application/json' ||
           !['/demande','/etat','/agir','/fermer'].includes(req.url))return refus()
        const taille=Number(req.headers['content-length'])
        if(!Number.isSafeInteger(taille) || taille<2 || taille>1024)return refus()
        let corps
        try{
            let brut=''
            req.setEncoding('utf8')
            for await(const morceau of req)brut+=morceau
            corps=JSON.parse(brut)
        }catch{return refus()}
        const resultat=session.appel(req.url,corps)
        if(!resultat)return refus()
        if(resultat.numero)informer(resultat.numero)
        repondre(200,resultat)
    })
    serveur.setTimeout(8000)
    await new Promise((ok,non)=>{
        serveur.once('error',non)
        serveur.listen(0,hote,ok)
    })
    adresse=new URL('http:'+'//'+hote+':'+serveur.address().port+'/')
    function fermer(){
        session.cloturer()
        return new Promise(fin=>{
            serveur.close(fin)
            serveur.closeAllConnections()
        })
    }
    return {lien:adresse.href+'#'+session.invitation,confirmer:session.confirmer,verifier:session.verifier,fermer}
}

export function codeQR(lien){
    const r=spawnSync('swift',[fileURLToPath(new URL('./qr.swift',import.meta.url))],
        {input:lien+'\n',encoding:'utf8',timeout:45000,maxBuffer:65536})
    if(r.status!==0)throw Error('QR non vérifié. Contrôler Swift et Core Image.')
    const {adresse,lignes}=JSON.parse(r.stdout)
    if(adresse!==lien || !Array.isArray(lignes) || lignes.length<29 ||
       !lignes.every(l=>l.length===lignes.length && /^[01]+$/.test(l)))throw Error('QR illisible')
    return {adresse,lignes}
}

async function lancer(){
    if(!process.stdin.isTTY || !process.stdout.isTTY)throw Error('Terminal interactif requis')
    const banc=await ouvrir(n=>console.log('Comparer les deux écrans. Si les numéros concordent, saisir « oui '+n+' ». Sinon saisir « non ».'))
    const entree=createInterface({input:process.stdin,output:process.stdout})
    const delai=setInterval(()=>{if(banc.verifier()==='ferme')entree.close()},500)
    try{
        const {adresse,lignes}=codeQR(banc.lien)
        console.log('CAP · Mac seul · Données fictives · Ne pas scanner avec un téléphone.')
        if(process.stdout.columns>=lignes.length){
            // Deux rangées par caractère. Noir sur blanc, quelle que soit la palette.
            for(let y=0;y<lignes.length;y+=2){
                const ligne=[...lignes[y]].map((v,x)=>' ▄▀█'[2*Number(v)+Number(lignes[y+1]?.[x]||0)])
                console.log('\x1b[30;47m'+ligne.join('')+'\x1b[0m')
            }
        }else console.log('Terminal trop étroit pour le QR. Utiliser le lien local.')
        console.log('Ouvrir cette adresse dans Safari sur ce Mac sous deux minutes.\n'+adresse)
        console.log('Saisir « fin » pour fermer à tout moment.')
        for await(const texte of entree){
            if(['fin','non'].includes(texte))break
            const choix=/^oui (\d{6})$/.exec(texte)
            console.log(choix && banc.confirmer(choix[1])?'Session de dix minutes. Saisir « fin » pour révoquer.':'Aucune validation.')
        }
    }finally{
        clearInterval(delai)
        entree.close()
        await banc.fermer()
        console.log('Essai terminé.')
    }
}
if(process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url)await lancer()
