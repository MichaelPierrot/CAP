const par=id=>document.getElementById(id)
const texte=(id,valeur)=>{par(id).textContent=valeur}
const montrer=(id,visible)=>{par(id).hidden=!visible}
let liste=[],courante=null,attentes=false,cle='',invitation='',generation=0,limite=0
let lecture,delai,controle,comparaison=''
function menu(actif){
    montrer('options',actif)
    par('menu').setAttribute('aria-expanded',String(actif))
}
function vue(nom,titre){
    menu(false)
    for(const id of ['liaison','sommaire','fiche'])montrer(id,id===nom)
    montrer('menu',nom!=='liaison')
    texte('statut','')
    window.scrollTo(0,0)
    par(titre).focus({preventScroll:true})
}
function liaison(titre,detail,libelle,action,numero=''){
    texte('accroche',titre)
    texte('explication',detail)
    texte('numero',numero)
    texte('suite',libelle||'')
    par('suite').onclick=action||null
    par('suite').disabled=false
    montrer('suite',!!libelle)
    vue('liaison','accroche')
}
function chercher(){
    const mot=par('filtre').value.toLocaleLowerCase('fr').trim()
    const lignes=[]
    for(const m of liste){
        if(attentes && m.etat!=='À décider' || !m.titre.toLocaleLowerCase('fr').includes(mot))continue
        const bouton=document.createElement('button')
        bouton.className='ligne'+(m.etat==='À décider'?' priorite':'')
        bouton.innerHTML='<span><span class="titre"></span><small><span class="point"></span></small></span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m8 4 8 8-8 8"/></svg>'
        bouton.querySelector('.titre').textContent=m.titre
        bouton.querySelector('small').append(m.etat)
        bouton.onclick=()=>fiche(m.id)
        lignes.push(bouton)
    }
    par('liste').replaceChildren(...lignes)
    montrer('aucun',lignes.length===0)
}
function sommaire(filtre=false,conserver=false){
    courante=null
    attentes=filtre
    if(!conserver){
        par('filtre').value=''
        montrer('filtre',false)
        par('rechercher').setAttribute('aria-expanded','false')
    }
    texte('rubrique',attentes?'À décider':'Sommaire')
    chercher()
    vue('sommaire','rubrique')
}
function bouton(nom,action,principal=false){
    const b=document.createElement('button')
    b.className=principal?'principal':'secondaire'
    b.textContent=nom
    b.onclick=action
    par('choix').append(b)
}
function fiche(id){
    const m=liste.find(m=>m.id===id)
    if(!m)return sommaire()
    courante=id
    texte('titre',m.titre)
    texte('sujet',m.sujet)
    texte('etat',m.etat)
    texte('revision','Version '+m.revision)
    texte('reprise',m.suite)
    texte('legende',m.question?'Décision':'Suivi')
    par('question').toggleAttribute('data-libelle',!!m.avis||!m.question)
    texte('question',m.avis?'Ton choix · '+m.avis:m.question||'Aucune commande réelle ne sera envoyée.')
    par('choix').replaceChildren()
    const proposer=(choix,principal=false)=>bouton(choix,()=>{
        par('choix').replaceChildren()
        texte('legende','Confirmer ce choix ?')
        par('question').setAttribute('data-libelle','')
        texte('question',choix+' · '+m.titre+' · Version '+m.revision)
        bouton('Confirmer',()=>requete('/agir',{id,revision:m.revision,choix}),true)
        bouton('Annuler',()=>fiche(id))
        par('choix').lastElementChild.focus()
    },principal)
    if(m.etat==='À décider'){
        proposer('Accepter',true)
        proposer('Demander une correction')
        proposer('Refuser')
        bouton('Plus tard',()=>sommaire(attentes,true))
    }
    if(m.etat==='En cours')proposer('Mettre en pause',true)
    if(['En pause','En cours','Pause à vérifier'].includes(m.etat))proposer('Demander l’arrêt')
    if(m.etat.endsWith('à vérifier')){
        par('question').setAttribute('data-libelle','')
        texte('question','Demande enregistrée. Son effet reste à vérifier.')
    }
    vue('fiche','titre')
}
function interrompre(){
    generation++
    clearTimeout(lecture)
    clearTimeout(delai)
    controle?.abort()
    liste=[]
    par('liste').replaceChildren()
    par('choix').replaceChildren()
    par('filtre').value=''
    for(const id of ['titre','sujet','etat','revision','reprise','question','numero','statut'])texte(id,'')
}
function terminer(){
    interrompre()
    cle=invitation=comparaison=''
    courante=null
    liaison('Session fermée','Pour recommencer, demande un nouveau code sur le Mac.')
}
function reprendre(){
    interrompre()
    liaison('Vérifier la session','Consulte le dernier état sur le Mac avant de poursuivre.',
        'Vérifier',()=>requete('/etat'))
}
async function requete(route,donnees={}){
    const g=++generation
    clearTimeout(lecture)
    clearTimeout(delai)
    controle?.abort()
    const ctrl=new AbortController()
    controle=ctrl
    const minuterie=setTimeout(()=>ctrl.abort(),5000)
    if(route!=='/etat' || par('liaison').hidden)liaison('Un instant…','Vérification en cours.')
    par('suite').disabled=true
    try{
        let r
        if(demo){
            r={etat:'ouvert',accepte:route!=='/agir'||demo.agir(donnees),liste:demo.lire()}
        }else{
            const reponse=await fetch(route,{method:'POST',credentials:'omit',cache:'no-store',
                headers:{'Content-Type':'application/json'},redirect:'error',signal:ctrl.signal,
                body:JSON.stringify({...donnees,cle})})
            if(g!==generation)return
            if(reponse.status===403 || route==='/fermer')return terminer()
            if(!reponse.ok)throw Error()
            r=await reponse.json()
        }
        if(g!==generation)return
        if(route==='/demande'){
            cle=r.cle
            comparaison=r.numero
            invitation=''
            liaison('Comparer les numéros','Si ce numéro apparaît aussi sur le Mac, confirme sur le Mac.',
                'Annuler',()=>requete('/fermer'),r.numero)
        }
        if(route==='/demande' || r.etat==='attente'){
            if(!par('numero').textContent){
                liaison('Comparer les numéros','Si ce numéro apparaît aussi sur le Mac, confirme sur le Mac.',
                    'Annuler',()=>requete('/fermer'),comparaison)
            }
            lecture=setTimeout(()=>requete('/etat'),1500)
            return
        }
        if(r.etat!=='ouvert' || !Array.isArray(r.liste))return terminer()
        comparaison=''
        texte('numero','')
        liste=r.liste
        if(courante===null)sommaire(attentes)
        else fiche(courante)
        if(route==='/agir')texte('statut',r.accepte?'Choix enregistré dans cet essai.':'Version modifiée. Relis la fiche.')
        if(!demo){
            limite=Date.now()+60000
            delai=setTimeout(reprendre,60000)
        }
    }catch{
        if(g!==generation)return
        if(!cle || route==='/fermer'){
            terminer()
            texte('explication','Retour perdu. Ferme l’essai sur le Mac avant de recommencer.')
        }else{
            reprendre()
            texte('explication','Réponse interrompue. Vérifie le résultat sur le Mac. Aucun renvoi automatique.')
        }
    }finally{
        clearTimeout(minuterie)
        if(!controle || controle===ctrl)par('suite').disabled=false
    }
}
par('theme').onclick=()=>{
    const sombre=document.documentElement.classList.toggle('sombre')
    par('theme').setAttribute('aria-pressed',String(sombre))
}
par('menu').onclick=()=>menu(par('options').hidden)
document.addEventListener('keydown',e=>{if(e.key==='Escape' && !par('options').hidden){menu(false);par('menu').focus()}})
document.addEventListener('click',e=>{if(!e.target.closest('header'))menu(false)})
par('marque').onclick=()=>{if(liste.length && par('liaison').hidden)sommaire()}
par('attentes').onclick=()=>sommaire(true)
par('toutes').onclick=()=>sommaire()
par('relire').onclick=()=>requete('/etat')
par('retour').onclick=()=>sommaire(attentes,true)
par('quitter').onclick=()=>requete('/fermer')
par('rechercher').onclick=()=>{
    const actif=par('filtre').hidden
    montrer('filtre',actif)
    par('rechercher').setAttribute('aria-expanded',String(actif))
    if(actif)par('filtre').focus()
    else{par('filtre').value='';chercher()}
}
par('filtre').oninput=chercher
if(demo){
    texte('portee','Aperçu hors connexion · Missions fictives')
    montrer('quitter',false)
    montrer('revoir',true)
    par('revoir').onclick=()=>location.reload()
    requete('/etat')
}else{
    invitation=location.hash.slice(1)
    history.replaceState(null,'','/')
    if(/^[\w-]{32}$/.test(invitation)){
        liaison('Associer cet écran','Cet essai sur Mac utilise quatre missions fictives.',
            'Demander l’association',()=>requete('/demande',{invitation}))
    }else terminer()
    const masquer=()=>{
        if(cle)reprendre()
        else if(invitation)terminer()
    }
    window.addEventListener('pagehide',masquer)
    window.addEventListener('pageshow',e=>{if(e.persisted)masquer()})
    document.addEventListener('visibilitychange',()=>{if(document.hidden)masquer()})
    document.addEventListener('click',e=>{
        if(cle && liste.length && Date.now()>=limite){
            e.stopImmediatePropagation()
            reprendre()
        }
    },true)
}
