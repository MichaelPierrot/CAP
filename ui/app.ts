type Piece = {ref:string, titre:string, url:string, lu:string, periode:string, version:string, repere:string, texte:string, sha256:string}
type Dossier = {mission:string,titre:string, objet:string, auteur:string, version:string, decision:string, synthese:string, acquis:string, ancien:string, suite:string, profil:{m:number,p:number}[]}
type Bilan = {operation:string,tentative:string,revision:number|null,effet:'rattache'|'intention_seule'|'incertain'|'reexamen',
    autorite:'concordante'|'retablie'|'reservation'|'sans_confirmation'|'discordante'|'arret'|'restauration',restauration:boolean,arret:boolean,relance:false}
type Registre = {observations:number,lignes:{id:{mission:string,generation:number,destination:string,operation:string,tentative:string},etat:string}[]}
type Etat = {protocole:number,capture?:number,archiveVide?:boolean,operations?:Registre,sessionLocale?:string,bilan?:Bilan,continuite:boolean,vueIndisponible?:boolean,interdictionVerifiee?:boolean,
    effetAcquis?:{action:string,revision:number,supplante:boolean,confirmationManquante?:boolean},
    arret?:{transmis:boolean,interdit:boolean,controle:boolean,isolementRefuse?:boolean},constat?:{instant:number,pid:number,historique:boolean,generation:number},
     finSuivi:string, suivi:string, etat:string, revision:number, generation:number, contact:string|null, dossier:Dossier, sources:Piece[], rapport:string,
    recu:{operation:string, tentative:string, executant:string, sha256:string, inventaire:string, effet:string, attendue:number, observee:number, obtenue:number},
    journal:{action:string, canal:string, effet:string, emission:string|null, reception:string, commande:string}[]}
const hote=window.capHote
// La cible reste celle de la fenêtre ouverte, y compris pendant une confirmation.
const cible=Object.freeze({...hote?.cible})
async function envoyer(message:MessageCap){
    if(hote?.protocole!==1||!cible.mission||!Number.isSafeInteger(cible.generation)||cible.generation<1)throw Error('Hôte incompatible')
    return hote.envoyer(message)
}
const el=(id:string)=>document.getElementById(id)!
const bouton=(id:string)=>el(id) as HTMLButtonElement
const txt=(id:string,v:string)=>{el(id).textContent=v}
const ajout=(parent:HTMLElement,tag:string,v='')=>{
    const a=document.createElement(tag);a.textContent=v;parent.append(a);return a
}
// Un seul bouton, y compris à l’ouverture. Aucun lien avec les préférences système.
const apparence=bouton('apparence')
let sombre=hote.sombre===true
function peindre(){
    if(sombre)document.documentElement.setAttribute('data-sombre','')
    else if(document.documentElement.hasAttribute?.('data-sombre'))document.documentElement.removeAttribute('data-sombre')
    apparence.setAttribute('aria-pressed',String(sombre))
}
peindre()
let choixTheme=0
apparence.onclick=()=>{
    sombre=!sombre;peindre()
    txt('alerteTheme','')
    const rang=++choixTheme
    void hote.apparence?.(sombre).catch(()=>{
        if(rang===choixTheme)txt('alerteTheme','Apparence conservée dans cette fenêtre uniquement.')
    })
}
function cibleTheme(e:Event){return e.target instanceof Node&&(apparence.contains(e.target)||e.target===el('langue'))}
const heure=(s:string|null)=>s?new Date(s).toLocaleString('fr-FR',{timeZone:'Europe/Paris',dateStyle:'short',timeStyle:'medium'})+' · Paris':'inconnue'
const niveau=(n:number)=>n.toLocaleString('fr-FR',{maximumFractionDigits:1})
const saisie=(id:string)=>el(id) as HTMLInputElement
const normaliser=(s:string)=>s.normalize('NFD').replace(/\p{M}/gu,'').replace(/['’\-]/g,' ').toLowerCase().trim()
const dateCourte=new Intl.DateTimeFormat('fr-FR',{day:'numeric',month:'short',timeZone:'Europe/Paris'})
const dateLongue=new Intl.DateTimeFormat('fr-FR',{dateStyle:'long',timeZone:'Europe/Paris'})
const jour=(s:string|undefined,format: Intl.DateTimeFormat)=>s&&Number.isFinite(Date.parse(s))?format.format(new Date(s)):''
let vue:Etat|undefined
type Projet={titre:string,objet:string}&Partial<Champs>
type Notice={id:string,titre:string,revision:number}
type ReponseLocale={absente?:boolean,generation:number,resultat:Notice&{texte:string,fiches:Notice[],tronque:boolean}}
type Entree={locale?:Notice,cle:string,titre:string,dossier:boolean,lignes:Registre['lignes'],projet?:Projet,recu?:RecuSuivi}
const cleDossier=cible.mission+':'+cible.generation
let dernier=hote?.dernier??''
let page='accueil',disposition=3,detail=false,marge=false
let indexMissions=new Map<string,Entree>()
const projets=new Map<string,Entree>()
const volet=el('dropdown')
const sections=['options','dossiers','bibliotheque','conservation','arbitrages','aPropos','brouillon','etat','confirmer','assistant']
let menu='',ancre:HTMLElement|undefined,travail=false
const saisies=new Map<string,Projet>()
let edition=''
function valeurs():Champs{
    const v={} as Champs
    for(const k of champsSuivi)v[k]=champSuivi(k).value??''
    return v
}
function fermer(retour=true){
    if(!menu||travail)return
    if(menu==='brouillon')saisies.set(edition,valeurs())
    if(menu==='confirmer')el('oui').onclick=null
    urgence.open=false
    if(menu==='assistant'){controle='';fichierChoisi=false;boutonsSecours()}
    volet.hidden=true
    el(menu).hidden=true
    ancre?.setAttribute('aria-expanded','false')
    ancre?.removeAttribute('aria-controls')
    if(retour)ancre?.focus({preventScroll:true})
    if(volet.classList.contains('inline'))document.body.append(volet)
    ancre=undefined
    menu=''
}
function placer(){
    if(!ancre||volet.classList.contains('inline'))return
    const r=ancre.getBoundingClientRect()
    const y=r.bottom+4
    volet.style.left=Math.max(12,Math.min(r.left-16,document.documentElement.clientWidth-volet.offsetWidth-12))+'px'
    volet.style.top=y+'px'
    volet.style.maxHeight=Math.max(90,window.innerHeight-y-14)+'px'
}
function derouler(id:string,origine:string,titre:string,premier:string,retour=false){
    if(travail)return
    const meme=menu===id&&ancre===el(origine)
    fermer(meme)
    if(meme)return
    ancre=el(origine)
    menu=id
    const panneau=id!=='options'&&id!=='dossiers'
    const dansPage=['aideBas','recuperer','modifier'].includes(origine)
    ancre.setAttribute('aria-expanded','true')
    ancre.setAttribute('aria-controls','dropdown')
    volet.className=(panneau?'panel '+(id==='aPropos'?'help':id==='brouillon'?'draft':id):id==='options'?'options':'missionList')+(dansPage?' inline':'')
    volet.setAttribute('aria-label',titre)
    volet.style.maxHeight=''
    volet.hidden=false
    el('bandeau').hidden=el('panneau').hidden=!panneau
    el('parent').hidden=!retour
    bouton('parent').disabled=false
    txt('intitule',titre)
    for(const nom of sections)el(nom).hidden=nom!==id
    for(const d of volet.querySelectorAll<HTMLDetailsElement>('details[open]'))d.open=false
    if(id==='assistant'||id==='options')el(id).prepend(urgence)
    accesArret()
    el('panneau').scrollTop=volet.scrollTop=0
    if(dansPage)ancre.after(volet)
    placer()
    const priorite=id==='options'&&!urgence.hidden
    el(priorite?'voirArret':premier).focus({preventScroll:true})
    if(dansPage)volet.scrollIntoView({block:'nearest'})
}
function options(){derouler('options','menu','Menu du sommaire',hote.archive?'details':'ajouter')}
function aide(origine:string,retour=false){derouler('aPropos',origine,'À propos de Cap','fermer',retour)}
function etat(){derouler('etat','commandes','État et commandes','fermer')}
function listeDossiers(recherche=false){
    saisie('recherche').value=''
    chercherLocal('recherche')
    chercherDossier()
    derouler('dossiers','missions','Missions','recherche')
    if(!recherche&&menu==='dossiers')el('autres').querySelector('button')?.focus()
}
el('menu').onclick=options
el('fermer').onclick=()=>fermer()
el('parent').onclick=()=>{
    if(ancre===el('missions'))listeDossiers()
    else if(ancre===el('commandes'))etat()
    else options()
}
el('aide').onclick=()=>aide('menu',true)
el('infoLocale').onclick=()=>derouler('bibliotheque','menu','Bibliothèque','fermer',true)
el('aideBas').onclick=()=>aide('aideBas')
el('commandes').onclick=etat
el('missions').onclick=()=>listeDossiers()
window.addEventListener('resize',()=>{
    if(marge&&window.innerWidth<=800){marge=false;presentation()}
    ajusterPied()
    placer()
})
el('screen').addEventListener('scroll',placer)
// Une seule mesure après mise en page, indépendamment de la hauteur du pied.
let mesurePied=false
function ajusterPied(){
    if(mesurePied||el('espace').hidden||page!=='accueil')return
    mesurePied=true
    queueMicrotask(()=>{
        mesurePied=false
        if(el('espace').hidden||page!=='accueil')return
        const pied=el('pied'),ecran=el('screen')
        pied.hidden=disposition===3&&ecran.scrollHeight-pied.offsetHeight<=ecran.clientHeight
    })
}
document.fonts?.addEventListener('loadingdone',ajusterPied)
function presentation(){
    el('accueil').className='presentation v'+disposition+(disposition===2&&!marge?' folded':'')
    el('entete').className='top'+(disposition===2&&!marge?' compact':'')
    el('marge').setAttribute('aria-expanded',String(marge))
    el('marge').setAttribute('aria-label',marge?'Replier la marge':'Déployer la marge')
    for(let i=1;i<=3;i++)el('dispo'+i).setAttribute('aria-pressed',String(i===disposition))
}
function dispositionVue(i:number){
    fermer()
    disposition=i;marge=false
    presentation();rechercher()
    el('screen').scrollTop=0
}
for(let i=1;i<=3;i++)el('dispo'+i).onclick=()=>dispositionVue(i)
el('marge').onclick=()=>{marge=!marge;presentation()}
el('details').onclick=()=>{
    fermer()
    detail=!detail
    el('details').setAttribute('aria-pressed',String(detail))
    txt('details',detail?'Masquer les détails':'Afficher les détails')
    rechercher()
}
function afficherAccueil(ouvrir:boolean){
    if(travail)return
    fermer(false)
    const logo=(id:string)=>el(id).querySelector<HTMLElement>('.brand')!
    const avant=logo(ouvrir?'entrer':'couverture').getBoundingClientRect()
    el('ouverture').hidden=ouvrir
    el('espace').hidden=el('messages').hidden=!ouvrir
    marge=false;presentation()
    el('screen').scrollTop=0
    if(!ouvrir){
        el('recherches').hidden=true
        saisie('filtre').value=saisie('typeEtat').value=''
        rechercher()
    }
    el(ouvrir?'sommaire':'entrer').focus({preventScroll:true})
    if(ouvrir)ajusterPied()
    const marque=logo(ouvrir?'couverture':'entrer')
    if(hote.echanges||!avant.width||!marque.offsetWidth||!marque.animate||window.matchMedia('(prefers-reduced-motion: reduce)').matches)return
    const apres=marque.getBoundingClientRect()
    const x=avant.left+avant.width/2-apres.left-apres.width/2,y=avant.top+avant.height/2-apres.top-apres.height/2
    marque.animate([{transform:'translate('+x+'px,'+y+'px) scale('+avant.width/apres.width+')'},{transform:'none'}],
        {duration:395,easing:'cubic-bezier(.22,.72,.24,1)'})
}
el('entrer').onclick=()=>afficherAccueil(true)
el('couverture').onclick=()=>afficherAccueil(false)
// Une seule lecture du catalogue à la fois. Les réponses périmées ne repeuplent jamais la vue.
const bibliotheque=!!hote.bibliotheque&&(!hote.archive||!!hote.seule)
el('infoLocale').hidden=!bibliotheque
const libelles=new Map((hote.seule&&hote.libelles||[]).map(([id,original,nom])=>[id,{original,nom}]))
const locales=new Map<string,Entree>()
let generationLocale=-1,cycle=0,lecture=0
let fileLocale=Promise.resolve()
type ChampLocal='filtre'|'recherche'
const rechercheVide=()=>({termes:'',trouves:new Map<string,Entree>(),numero:0})
let resultatsLocaux={filtre:rechercheVide(),recherche:rechercheVide()}
let bilanLocal=''
function signalLocal(s:string){
    txt('controleLocal',s)
    for(const id of ['couvertureLocale','porteeLocale']){
        txt(id,bilanLocal);el(id).hidden=!bilanLocal
    }
}
function rafraichir(){
    if(page==='accueil')rechercher()
    if(menu==='dossiers')chercherDossier()
}
function entreePour(cle:string){return indexMissions.get(cle)??locales.get(cle)??resultatsLocaux.filtre.trouves.get(cle)??resultatsLocaux.recherche.trouves.get(cle)}
function traduire(lignes:Notice[]){
    const m=new Map<string,Entree>()
    for(const f of lignes){
        const cle='fiche/'+f.id
        const libelle=libelles.get(f.id)
        const titre=libelle?.original===f.titre?libelle.nom.trim()||f.titre:f.titre
        m.set(cle,{cle,titre,locale:f,dossier:false,lignes:[]})
    }
    return m
}
function effacerTexte(){
    ++lecture
    for(const id of ['titreExtrait','objetExtrait','detailExtrait'])txt(id,'')
    el('lignesExtrait').replaceChildren()
}
function invalider(message:string){
    ++cycle
    locales.clear();resultatsLocaux={filtre:rechercheVide(),recherche:rechercheVide()}
    generationLocale=-1
    bilanLocal=message;signalLocal(message)
    if(page.startsWith('fiche/')){
        effacerTexte()
        changer('accueil')
    }
    rafraichir()
}
function soumettre(args:MessageCap,valide:()=>boolean,afficher:(reponse:ReponseLocale)=>void){
    const c=cycle
    fileLocale=fileLocale.then(async()=>{
        if(c!==cycle||!valide())return
        const brut=await envoyer(args)
        if(c!==cycle||!valide())return
        if(!brut)throw Error()
        const r:ReponseLocale=JSON.parse(brut)
        if(r.absente&&args[1]==='liste'){invalider('Aucune bibliothèque locale à cet emplacement.');return}
        if(!Number.isSafeInteger(r.generation)||r.generation<0||!r.resultat)throw Error()
        if(args[1]!=='liste'&&r.generation!==generationLocale){
            invalider('Bibliothèque modifiée. Nouvelle vérification…')
            verifierBibliotheque()
            return
        }
        afficher(r)
    }).catch(()=>{
        if(c===cycle&&valide())invalider('Bibliothèque indisponible. Actualiser après vérification des restrictions.')
    })
}
function verifierBibliotheque(){
    if(!bibliotheque)return
    ++cycle
    if(page.startsWith('fiche/'))effacerTexte()
    soumettre(['bibliotheque','liste'],()=>true,r=>{
        const courante=locales.get(page)
        const memeEtat=r.generation===generationLocale
        generationLocale=r.generation
        locales.clear();resultatsLocaux={filtre:rechercheVide(),recherche:rechercheVide()}
        for(const [k,e] of traduire(r.resultat.fiches))locales.set(k,e)
        const controle='Contrôle local le '+new Date().toLocaleString('fr-FR')+' · Couverture non vérifiée.'
        const limite=r.resultat.tronque?' Les 1 000 dernières fiches sont affichées. Recherche sur toute la bibliothèque.':''
        bilanLocal=(hote.seule?'Cette liste peut être incomplète.':controle)+limite
        signalLocal(controle+limite)
        if(courante){
            if(memeEtat&&!locales.has(page)&&r.resultat.tronque)locales.set(page,courante)
            if(locales.has(page))changer(page)
            else {effacerTexte();changer('accueil')}
        }
        rafraichir()
        chercherLocal('filtre')
        if(menu==='dossiers')chercherLocal('recherche')
    })
}
function chercherLocal(champ:ChampLocal){
    if(generationLocale<0)return
    const cache=resultatsLocaux[champ],q=saisie(champ).value.trim(),n=++cache.numero
    const statut=(s:string)=>txt(champ==='filtre'?'couvertureLocale':'porteeLocale',s)
    cache.termes='';cache.trouves.clear()
    statut(bilanLocal)
    if(!q)return
    if(new TextEncoder().encode(q).length>96||/[\p{Cc}]/u.test(q)){
        statut('Recherche dans le texte indisponible. Raccourcir la saisie ou retirer les caractères de contrôle.')
        return
    }
    soumettre(['bibliotheque','chercher',q],()=>n===cache.numero&&saisie(champ).value.trim()===q,r=>{
        cache.termes=q
        cache.trouves=traduire(r.resultat.fiches)
        statut(bilanLocal+(r.resultat.tronque?' Les 20 premiers résultats du texte intégral sont inclus.':''))
        rafraichir()
    })
}
function consulterLocale(e:Entree,f:Notice){
    const n=++lecture
    el('objetExtrait').setAttribute('data-libelle','')
    txt('titreExtrait','');txt('objetExtrait','Vérification de la fiche…')
    soumettre(['bibliotheque','fiche',f.id],()=>lecture===n&&page===e.cle,r=>{
        const fiche=r.resultat
        if(fiche.id!==f.id||fiche.revision!==f.revision||fiche.titre!==f.titre||typeof fiche.texte!=='string')throw Error()
        txt('titreExtrait',e.titre)
        el('objetExtrait').removeAttribute('data-libelle')
        txt('objetExtrait',resume(e))
        ajout(el('lignesExtrait'),'p',fiche.texte)
    })
}
function changer(pageCible:string){
    const accueil=pageCible==='accueil'
    const entree=entreePour(pageCible)
    if(!accueil&&!entree){retourAccueil();return}
    const transition=page!==pageCible
    if(page.startsWith('fiche/'))effacerTexte()
    page=pageCible
    el('accueil').hidden=!accueil
    el('lecteur').hidden=accueil
    el('fiche').hidden=page!==cleDossier
    el('extrait').hidden=accueil||page===cleDossier
    el('commandes').hidden=page!==cleDossier
    if(transition){
        el('lecture').scrollTop=0
        for(const d of el('lecteur').querySelectorAll<HTMLDetailsElement>('details[open]'))d.open=false
        rubrique('synthese')
        graphique(false)
    }
    if(entree&&!entree.dossier){
        el('extrait').classList.toggle('locale',!!entree.locale)
        txt('titreExtrait',entree.titre)
        txt('detailExtrait',etatEntree(entree))
        if(entree.projet)el('objetExtrait').removeAttribute('data-libelle')
        else el('objetExtrait').setAttribute('data-libelle','')
        txt('objetExtrait',entree.projet?.objet??'Registre des opérations')
        el('modifier').hidden=!entree.projet
        const lignes=el('lignesExtrait');lignes.replaceChildren()
        lignes.classList.toggle('suivi',!!entree.recu)
        if(entree.recu){afficherSuivi(lignes,entree.recu);return}
        if(entree.locale){consulterLocale(entree,entree.locale);return}
        for(const ligne of entree.lignes){
            const d=ajout(lignes,'details')
            ajout(d,'summary',ligne.id.operation+' · '+ligne.id.destination)
            ajout(d,'p',ligne.id.tentative+' · '+etatObservation(ligne.etat))
        }
        ajout(lignes,'p',entree.projet?'Ce brouillon disparaîtra à la fermeture de la fenêtre. Aucune opération lancée.':
            'Ces observations ne donnent aucun droit de commande. Aucune opération ne sera relancée.')
    }
}
const etatObservation=(etat:string)=>({rattache:'Reçu déclaré',incertain:'Effet incertain',intention_seule:'Intention seule',reexamen:'Réexamen humain'}[etat]??'À vérifier')
function etatEntree(e:Entree){
    if(e.locale)return 'Fiche · Lecture seule'
    if(e.recu)return 'Suivi local'
    if(e.projet)return 'Brouillon'
    if(e.dossier){
        if(interdit)return 'Départs interdits'
        if(doute||!vue||vue.bilan&&vue.bilan.effet!=='rattache')return 'À vérifier'
        if(!vue.continuite)return 'Consultation · Lecture seule'
        return vue.etat==='pause'?'En pause':'Consultation'
    }
    return e.lignes.some(l=>l.etat!=='rattache')?'Résultat à vérifier · Lecture seule':'Reçus déclarés · Lecture seule'
}
function sujet(x:Etat){
    return x.rapport.split('\n',1)[0]?.replace(/^# /,'').replace(x.dossier.titre+' · ','')||x.dossier.objet
}
function resume(e:Entree){
    if(e.locale)return (e.locale.titre===e.titre?'Bibliothèque':e.locale.titre)+' · Révision '+e.locale.revision
    if(e.projet)return e.projet.objet
    if(e.dossier&&vue)return sujet(vue)
    return e.lignes.length+' opération'+(e.lignes.length>1?'s':'')
}
function ouvrir(cle:string){
    const e=entreePour(cle)
    if(!e||travail)return
    if(e.locale)locales.set(cle,e)
    fermer(false)
    dernier=cle
    if((!e.projet||e.recu)&&!hote.archive)void hote.retenir?.(cle).catch(()=>txt('portee','Ordre de consultation conservé pour cette fenêtre seulement.'))
    marge=false;presentation()
    changer(cle)
    el('contenu').focus({preventScroll:true})
}
function selection(q:string,filtre='',champ:ChampLocal='filtre'){
    const {termes,trouves}=resultatsLocaux[champ]
    const terme=normaliser(q)
    const complet=!!terme&&q.trim()===termes
    const choix=[...indexMissions.values(),...locales.values()]
    if(complet)for(const e of trouves.values())if(!locales.has(e.cle))choix.push(e)
    return choix.filter(e=>{
        const etat=etatEntree(e)
        if(filtre&&!normaliser(etat).includes(normaliser(filtre)))return false
        return !terme||complet&&trouves.has(e.cle)||normaliser([e.titre,e.cle,resume(e),etat,...(e.recu?champsSuivi.map(k=>e.recu!.fiche[k]):[]),...e.lignes.map(l=>l.id.operation)].join(' ')).includes(terme)
    }).sort((a,b)=>Number(b.cle===dernier)-Number(a.cle===dernier)||Number(b.dossier)-Number(a.dossier)||a.titre.localeCompare(b.titre,'fr'))
}
function chercherDossier(){
    const liste=el('autres');liste.replaceChildren()
    const choix=selection(saisie('recherche').value,'','recherche')
    txt('total',String(choix.length))
    for(const e of choix){
        const b=ajout(liste,'button');b.className='item'
        ajout(b,'span',e.titre)
        if(e.cle===page)b.setAttribute('aria-current','page')
        if(etatEntree(e).includes('vérifier'))ajout(b,'small','À vérifier')
        b.onclick=()=>ouvrir(e.cle)
    }
    if(!choix.length)ajout(liste,'p','Aucun résultat.').className='muted'
    liste.scrollTop=0
}
function rechercher(){
    if(hote.echanges)return
    const liste=el('catalogue');liste.replaceChildren()
    const q=saisie('filtre').value.trim(),filtre=saisie('typeEtat').value
    const elements=selection(q,filtre)
    const sommaire=disposition===3
    const n=elements.length
    liste.style.setProperty('--lignes',String(Math.max(1,Math.ceil(n/2))))
    txt('nombre',String(n)+(sommaire?(n>1?' dossiers':' dossier'):''))
    txt('rubrique',q||filtre?'Résultats':sommaire?'Sommaire':'Missions')
    el('filtreEtat').hidden=!!hote.seule&&!filtre
    txt('choixEtat',filtre||'Tous les états')
    for(const e of elements){
        const premier=e.cle===dernier||(!entreePour(dernier)&&e.dossier)
        const etat=etatEntree(e),attention=etat.includes('vérifier')||etat==='Brouillon'||etat==='Départs interdits'
        const b=ajout(liste,'button')
        b.className='row'+(premier?' recent':'')+(attention?' attention':'')+(detail?' detailed':'')
        if(e.locale&&e.locale.titre!==e.titre)b.title=e.locale.titre
        const corps=ajout(b,'span');corps.className='rowmain'
        const titre=ajout(corps,'span',e.titre);titre.className='mtitle'
        if(detail||premier&&!sommaire)ajout(corps,'span',resume(e)).className='msub'
        const info=ajout(b,'span');info.className='info'
        ajout(info,'span',etat).className='state'+(attention?' doute':'')
        if(e.dossier)ajout(info,'span',jour(vue?.recu.effet,dateCourte)).className='when'
        if(e.cle===dernier)ajout(b,'span','Dernière ouverture').className='sr'
        b.onclick=()=>ouvrir(e.cle)
    }
    el('aucune').hidden=elements.length!==0
    el('effacer').hidden=!q&&!filtre
    txt('absence',q||filtre?'Aucune mission ne correspond à cette recherche.':hote.archive&&!hote.seule?'Ouvrir une copie depuis le menu.':'Aucune mission disponible.')
    ajusterPied()
}
function cataloguer(x:Etat){
    const catalogue=new Map<string,Entree>(projets)
    catalogue.set(cleDossier,{cle:cleDossier,titre:x.dossier.titre,dossier:true,lignes:[]})
    for(const l of x.operations?.lignes??[]){
        const {mission,generation}=l.id
        if(!mission||!Number.isSafeInteger(generation)||generation<1)continue
        const cle=mission+':'+generation
        const e:Entree=catalogue.get(cle)??{cle,titre:mission+' · génération '+generation,dossier:false,lignes:[]}
        e.lignes.push(l);catalogue.set(cle,e)
    }
    indexMissions=catalogue
    txt('portee',!x.operations?'Registre complémentaire indisponible. Liste partielle.':
        hote.archive?'Instantané en lecture seule. Aucune commande disponible.':'')
    changer(page)
    if(page==='accueil')rechercher()
    if(menu==='dossiers')chercherDossier()
}
function retourAccueil(){
    if(travail)return
    fermer(false)
    marge=false;presentation()
    changer('accueil')
    rechercher();el('screen').scrollTop=0
    el('sommaire').focus({preventScroll:true})
}
el('retour').onclick=retourAccueil
el('haut').onclick=()=>{el('screen').scrollTop=0;el('menu').focus()}
el('filtre').oninput=()=>{chercherLocal('filtre');rechercher()}
el('recherche').oninput=()=>{chercherLocal('recherche');chercherDossier()}
saisie('typeEtat').onchange=rechercher
function recherche(){
    if(page!=='accueil')return listeDossiers(true)
    if(!el('ouverture').hidden)afficherAccueil(true)
    el('recherches').hidden=false
    el('screen').scrollTop=0
    saisie('filtre').focus()
}
function finRecherche(){
    saisie('filtre').value=''
    chercherLocal('filtre')
    el('recherches').hidden=true;rechercher();el('chercher').focus()
}
el('chercher').onclick=recherche
el('finRecherche').onclick=finRecherche
el('effacer').onclick=()=>{saisie('typeEtat').value='';finRecherche()}

// Fiches de suivi sans pilote. Le reçu désigne exactement la version saisie.
type Champs=Record<typeof champsSuivi[number],string>
const reponses={accepter:'Accepté',refuser:'Refusé',corriger:'Correction demandée',reporter:'Reporté'}
type ChoixSuivi=keyof typeof reponses
type Arbitrage={choix:ChoixSuivi,auteur:string,destination:string,cible:string}
type FicheSuivi=Champs&{id:string,revision:number,parent:string,arbitrage?:Arbitrage}
type RecuSuivi={fiche:FicheSuivi,date:string,sceau:string}
const suivi=!!hote.suivi&&!hote.archive&&!hote.seule&&!hote.echanges
const champsSuivi=['titre','objet','responsable','resultat','changement','preuve','passage','decision','suite'] as const
const champSuivi=(k:keyof Champs)=>saisie((k==='titre'?'nom':k)+'Projet')
const bases=new Map<string,Pick<FicheSuivi,'id'|'revision'|'parent'>>()
let enregistrement=false,chargement=false
const incertains=new Map<string,FicheSuivi>()
const incertain='Enregistrement non confirmé. Refermer la saisie et actualiser le Sommaire pour vérifier.'
function concorde(a:FicheSuivi,b:FicheSuivi){
    return a.id===b.id&&a.revision===b.revision&&a.parent===b.parent&&champsSuivi.every(k=>a[k]===b[k])
        &&a.arbitrage?.cible===b.arbitrage?.cible&&a.arbitrage?.destination===b.arbitrage?.destination
        &&a.arbitrage?.choix===b.arbitrage?.choix&&a.arbitrage?.auteur===b.arbitrage?.auteur
}
const conflit='Une autre version existe ou la limite est atteinte. Conserver la saisie à part, annuler puis actualiser.'
function identite(){
    const b=crypto.getRandomValues(new Uint8Array(16))
    b[6]=(b[6]!&15)|64;b[8]=(b[8]!&63)|128
    return Array.from(b,(n,i)=>([4,6,8,10].includes(i)?'-':'')+n.toString(16).padStart(2,'0')).join('')
}
function libelleValide(s:string,max:number){
    return typeof s==='string'&&!!s.trim()&&s.length<=max&&!/[\x00-\x1f\x7f-\x9f]/.test(s)
}
function entreeSuivi(r:RecuSuivi):Entree{
    const f=r.fiche
    if(!/^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/.test(f.id)
        ||!Number.isSafeInteger(f.revision)||f.revision<1||!Number.isFinite(Date.parse(r.date))
        ||!/^[a-f0-9]{64}$/.test(r.sceau)||champsSuivi.some(k=>typeof f[k]!=='string'))throw Error()
    const a=f.arbitrage
    if(a!==undefined&&(!a||typeof a.choix!=='string'||!Object.hasOwn(reponses,a.choix)
        ||!libelleValide(a.destination,120)||!libelleValide(a.auteur,95)
        ||!f.decision.trim()||f.revision<2||typeof f.parent!=='string'||!/^[a-f0-9]{64}$/.test(f.parent)||a.cible!==f.parent))throw Error()
    return {cle:'suivi/'+f.id,titre:f.titre,projet:f,recu:r,dossier:false,lignes:[]}
}
function enAttente(f:FicheSuivi){
    return !!f.decision.trim()&&(!f.arbitrage||f.arbitrage.choix==='reporter')
}
function compterDecisions(){
    const liste=[...projets.values()].filter(e=>e.recu&&enAttente(e.recu.fiche))
    el('aDecider').hidden=!suivi||!liste.length
    txt('aDecider','À décider · '+liste.length)
    if(menu==='arbitrages'){
        const panneau=el('arbitrages')
        panneau.replaceChildren()
        if(!liste.length)ajout(panneau,'p','Aucune décision en attente.')
        for(const e of liste.sort((a,b)=>b.recu!.date.localeCompare(a.recu!.date))){
            const f=e.recu!.fiche,b=ajout(panneau,'button')
            ajout(b,'strong',e.titre)
            ajout(b,'span',(f.arbitrage?'Reporté · ':'')+f.decision)
            b.onclick=()=>ouvrir(e.cle)
        }
    }
}
el('aDecider').onclick=()=>{
    if(!suivi)return
    derouler('arbitrages','menu','À décider','fermer',true)
    compterDecisions()
    placer()
}
async function repondre(r:RecuSuivi,choix:ChoixSuivi,destination:string,auteur:string){
    const cle='suivi/'+r.fiche.id
    if(!suivi||enregistrement||page!==cle||!enAttente(r.fiche)
        ||projets.get(cle)?.recu?.sceau!==r.sceau)return
    if(chargement||copieEnCours){txt('alerteSuivi','Contrôle en cours. Réessayer ensuite.');return}
    if(incertains.has(cle)){txt('alerteSuivi',incertain);return}
    if(saisies.has(cle)||menu==='brouillon'){
        txt('alerteSuivi','Terminer ou annuler la modification avant de décider.');return
    }
    const f={...r.fiche,revision:r.fiche.revision+1,parent:r.sceau,arbitrage:{choix,destination,auteur,cible:r.sceau}}
    enregistrement=true
    txt('alerteSuivi','Enregistrement de la réponse…')
    try{
        const brut=await envoyer(['suivi','enregistrer',JSON.stringify(f)])
        if(!brut)throw Error()
        const retour=JSON.parse(brut)
        if(retour.conflit){txt('alerteSuivi','Version dépassée. Actualiser le Sommaire avant de décider.');return}
        const e=entreeSuivi(retour)
        if(!concorde(retour.fiche,f)||retour.sceau===r.sceau)throw Error()
        projets.set(cle,e);indexMissions.set(cle,e)
        txt('alerteSuivi',incertains.size?incertain:'')
        if(page===cle)changer(cle)
        compterDecisions();rafraichir()
    }catch{
        incertains.set(cle,f)
        txt('alerteSuivi',incertain)
    }finally{enregistrement=false}
}
function choixDecision(lignes:HTMLElement,r:RecuSuivi){
    const f=r.fiche,a=f.arbitrage
    if(a){
        ajout(lignes,'h2',reponses[a.choix])
        ajout(lignes,'p',a.auteur+' · '+a.destination+' · Révision '+(f.revision-1)+' uniquement · '+heure(r.date))
        ajout(lignes,'p','Version examinée · SHA-256 · '+a.cible).className='muted'
    }
    if(f.decision.trim())ajout(lignes,'p','La réponse concerne cette fiche. La source extérieure et l’identité déclarée ne sont pas vérifiées.').className='muted'
    if(!enAttente(f))return
    const cadre=ajout(lignes,'div');cadre.className='choixDecision'
    ajout(cadre,'p',(f.revision>1&&!a?'À réexaminer. ':'')+'Réponse valable uniquement pour la révision '+f.revision+' de cette fiche.')
    const label=ajout(cadre,'label','Destination de la décision')
    const champ=ajout(label,'input') as HTMLInputElement
    champ.maxLength=120;champ.autocomplete='off';champ.value=a?.destination??'Suivi local'
    const auteur=ajout(ajout(cadre,'label','Auteur déclaré'),'input') as HTMLInputElement
    auteur.maxLength=95;auteur.autocomplete='off';auteur.value='Utilisateur local'
    const barre=ajout(cadre,'div')
    for(const [choix,nom] of [['accepter','Accepter'],['refuser','Refuser'],['corriger','Demander une correction'],['reporter','Plus tard']] as const){
        const b=ajout(barre,'button',nom)
        b.className='under'
        b.onclick=()=>{
            const destination=champ.value.trim()
            if(!libelleValide(destination,120)){
                txt('alerteSuivi','Renseigner une destination valide.');champ.focus();return
            }
            if(!libelleValide(auteur.value,95)){
                txt('alerteSuivi','Renseigner un auteur.');auteur.focus();return
            }
            return repondre(r,choix,destination,auteur.value.trim())
        }
    }
}
function afficherSuivi(lignes:HTMLElement,r:RecuSuivi){
    const f=r.fiche
    txt('detailExtrait','Dernier état connu · '+heure(r.date)+' · Révision '+f.revision)
    txt('modifier','Mettre à jour')
    for(const [titre,texte] of [
        ['Responsable',f.responsable],['Résultat',f.resultat],['Changement',f.changement],
        [enAttente(f)?'Décision attendue':'Question examinée',f.decision],['Prochaine action',f.suite]
    ] as const){
        if(!texte)continue
        ajout(lignes,'h2',titre);ajout(lignes,'p',texte)
    }
    const source=ajout(lignes,'details')
    ajout(source,'summary','Source et passage')
    ajout(source,'p',f.preuve||'Source non renseignée.')
    if(f.passage)ajout(source,'p',f.passage)
    ajout(source,'p','Référence locale · '+f.id+' · SHA-256 · '+r.sceau).className='muted'
    choixDecision(lignes,r)
    ajout(lignes,'p','Suivi manuel sur cet appareil. Aucune vérification distante ni exécution.').className='muted'
}
async function verifierSuivi(){
    if(!suivi||copieEnCours||chargement||enregistrement||menu==='brouillon')return
    chargement=true
    try{
        const brut=await envoyer(['suivi','liste'])
        if(!brut)throw Error()
        const courantes=new Map<string,Entree>()
        for(const ligne of JSON.parse(brut)){
            const e=entreeSuivi(ligne)
            if(courantes.has(e.cle))throw Error()
            courantes.set(e.cle,e)
        }
        for(const [k,e] of projets){
            const apres=courantes.get(k)?.recu
            if(!apres||!e.recu||apres.fiche.revision<e.recu.fiche.revision||
               (apres.fiche.revision===e.recu.fiche.revision&&apres.sceau!==e.recu.sceau))throw Error()
        }
        for(const [k,f] of incertains){
            const r=courantes.get('suivi/'+f.id)?.recu
            if(r&&concorde(r.fiche,f)){
                const copie=saisies.get(k)
                if(copie&&champsSuivi.every(champ=>copie[champ]===f[champ]))abandonner(k)
            }
            incertains.delete(k)
        }
        txt('alerteSuivi','')
        const ancien=projets.get(page)?.recu
        for(const [k,e] of courantes){projets.set(k,e);indexMissions.set(k,e)}
        compterDecisions()
        if(ancien&&ancien.sceau!==projets.get(page)?.recu?.sceau&&menu!=='brouillon')changer(page)
        rafraichir()
    }catch{
        txt('alerteSuivi','Suivi local non vérifié. Les dernières fiches affichées peuvent être anciennes.')
    }finally{chargement=false}
}
function abandonner(k:string){
    saisies.delete(k);bases.delete(k)
}
async function enregistrerSuivi(){
    if(enregistrement)return
    if(chargement||copieEnCours){txt('erreurSuivi','Lecture en cours. Attendre la fin du contrôle.');return}
    const k=edition,base=bases.get(k)
    if(incertains.has(k)){txt('erreurSuivi',incertain);return}
    if(!base)return
    const f={...base,...valeurs()}
    enregistrement=true
    bouton('validerProjet').disabled=bouton('annulerProjet').disabled=true
    for(const champ of champsSuivi)champSuivi(champ).readOnly=true
    txt('erreurSuivi','Enregistrement…')
    try{
        const brut=await envoyer(['suivi','enregistrer',JSON.stringify(f)])
        if(!brut)throw Error()
        const r=JSON.parse(brut)
        if(r.conflit){txt('erreurSuivi',conflit);txt('alerteSuivi',conflit);return}
        const e=entreeSuivi(r)
        if(!concorde(r.fiche,f))throw Error()
        projets.set(e.cle,e);indexMissions.set(e.cle,e)
        compterDecisions()
        const visible=menu==='brouillon'&&edition===k
        if(visible)fermer(false)
        abandonner(k)
        txt('alerteSuivi',incertains.size?incertain:'')
        if(visible){
            saisie('filtre').value=saisie('typeEtat').value=''
            ouvrir(e.cle)
        }else if(page===e.cle)changer(page)
        rafraichir()
    }catch{
        incertains.set(k,f)
        txt('erreurSuivi',incertain);txt('alerteSuivi',incertain)
    }finally{
        enregistrement=false
        bouton('validerProjet').disabled=bouton('annulerProjet').disabled=false
        for(const champ of champsSuivi)champSuivi(champ).readOnly=false
    }
}
if(suivi){
    el('copiesSuivi').hidden=false
    txt('filtreProjet','Suivi local');saisie('filtreProjet').value='Suivi local'
    txt('aideN','Créer une mission de suivi')
    txt('aideLocale','Les missions de suivi sont enregistrées sur cet appareil. Aucun travail ne démarre à la création.')
    txt('infoProjet','Suivi privé sur cet appareil. Aucune opération lancée.')
    el('pointSuivi').hidden=false
}

let copieEnCours=false
el('copiesSuivi').onclick=()=>{
    if(suivi)derouler('conservation','menu','Sauvegardes du suivi','sauverSuivi',true)
}
const cleCopie=saisie('cleCopie')
const etatsCopie=new Map([
    ['identique','Même historique que le suivi local lors du contrôle.'],
    ['anterieure','Copie antérieure au suivi local.'],
    ['divergente','Les historiques diffèrent. Comparaison nécessaire.'],
    ['indeterminee','État du suivi local non vérifié. Fraîcheur inconnue.']
])
async function conserver(restauration:boolean){
    if(!suivi||menu!=='conservation'||copieEnCours)return
    if(chargement||enregistrement||incertains.size){txt('etatCopie','Vérifier le suivi local avant de poursuivre.');return}
    const ref=cleCopie.value.trim()
    if(restauration&&!/^[a-f0-9]{64}$/.test(ref)){
        txt('etatCopie','Saisir les 64 caractères de la référence conservée.');return
    }
    copieEnCours=true
    bouton('sauverSuivi').disabled=bouton('restaurerSuivi').disabled=cleCopie.readOnly=true
    txt('etatCopie','Contrôle en cours…')
    if(!restauration)cleCopie.value=''
    try{
        const brut=await envoyer(restauration?['suivi','restaurer',ref]:['suivi','sauvegarder'])
        if(!brut)throw Error()
        const r=JSON.parse(brut)
        if(!/^[a-f0-9]{64}$/.test(r.reference)||!Number.isFinite(Date.parse(r.capture))||
            !Number.isSafeInteger(r.fiches)||r.fiches<1||!Number.isSafeInteger(r.revisions)||r.revisions<r.fiches||
            (restauration?r.reference!==ref||!etatsCopie.has(r.etat):r.etat!=='capture'))throw Error()
        cleCopie.value=r.reference
        const nature=restauration?'Restauration isolée, sans remplacement. '+etatsCopie.get(r.etat):'Sauvegarde locale.'
        const preuve=r.durable===true?' Copie vérifiée.':' Durabilité incertaine. Contrôler le dossier avant tout nouvel essai.'
        txt('etatCopie',nature+' '+heure(r.capture)+' · Fiches '+r.fiches+' · Révisions '+r.revisions+'.'+preuve)
    }catch{
        txt('etatCopie',restauration?'Restauration non confirmée. Vérifier la référence, la copie et le dossier de destination.':'Sauvegarde non confirmée. Vérifier les fiches et les copies disponibles avant de recommencer.')
    }finally{
        copieEnCours=false
        bouton('sauverSuivi').disabled=bouton('restaurerSuivi').disabled=cleCopie.readOnly=false
    }
}
el('sauverSuivi').onclick=()=>conserver(false)
el('restaurerSuivi').onclick=()=>conserver(true)
cleCopie.oninput=()=>txt('etatCopie','')

function projet(origine:string,modifier=false,retour=false){
    if(hote.archive||travail||enregistrement)return
    if(!el('ouverture').hidden)afficherAccueil(true)
    if(menu==='brouillon'){fermer();return}
    edition=modifier?page:''
    if(incertains.has(edition)&&!saisies.has(edition)){txt('alerteSuivi',incertain);return}
    const p=saisies.get(edition)??projets.get(edition)?.projet
    for(const k of champsSuivi)champSuivi(k).value=p?.[k]??''
    txt('erreurSuivi',incertains.has(edition)?incertain:'')
    if(suivi&&!bases.has(edition)){
        const r=projets.get(edition)?.recu
        if(edition&&!r)return
        bases.set(edition,{id:r?.fiche.id??identite(),revision:(r?.fiche.revision??0)+1,parent:r?.sceau??''})
    }
    for(const id of ['nomProjet','objetProjet'])saisie(id).setCustomValidity('')
    txt('validerProjet',modifier||suivi?'Enregistrer':'Créer le brouillon')
    derouler('brouillon',origine,modifier?(suivi?'Mettre à jour':'Modifier le brouillon'):'Nouvelle mission','nomProjet',retour)
}
el('nouvelle').onclick=()=>projet('nouvelle')
el('ajouter').onclick=()=>projet('menu',false,true)
el('creer').onclick=()=>projet('missions',false,true)
el('modifier').onclick=()=>projet('modifier',true)
el('annulerProjet').onclick=()=>{fermer();abandonner(edition)}
for(const id of ['nomProjet','objetProjet']){
    const champ=saisie(id)
    champ.oninvalid=()=>champ.setCustomValidity('Ce champ est obligatoire.')
    champ.oninput=()=>champ.setCustomValidity('')
}
el('brouillon').onsubmit=e=>{
    e.preventDefault()
    if(hote.archive||menu!=='brouillon')return
    const titre=saisie('nomProjet').value.trim(),objet=saisie('objetProjet').value.trim()
    if(!titre||!objet){
        const vide=saisie(!titre?'nomProjet':'objetProjet')
        vide.setCustomValidity('Ce champ est obligatoire.');vide.reportValidity();return
    }
    if(suivi)return enregistrerSuivi()
    // Une identité de brouillon ne comporte jamais le séparateur mission:génération.
    const cle=edition||'brouillon-'+projets.size
    const entree={cle,titre,projet:{titre,objet},dossier:false,lignes:[]}
    projets.set(cle,entree);indexMissions.set(cle,entree)
    fermer(false);saisies.delete(edition)
    saisie('filtre').value=saisie('typeEtat').value=''
    el('recherches').hidden=true
    ouvrir(cle)
}
const vues={synthese:'Synthèse',sources:'Sources',rapport:'Rapport',preuves:'Preuves',journal:'Journal',continuite:'Continuité'}
function rubrique(nom:string){
    for(const [id,titre] of Object.entries(vues)){
        el(id).hidden=id!==nom
        if(id===nom)txt('choixVue',titre)
    }
    if(nom!=='synthese')graphique(false)
    saisie('vue').value=nom
    afficherRegistre()
}
saisie('vue').onchange=()=>rubrique(saisie('vue').value)
el('versSources').onclick=()=>{
    rubrique('sources');el('vue').focus();el('vue').scrollIntoView({block:'start'})
}
el('zoom').onclick=()=>{
    const large=el('contenu').classList.toggle('large')
    el('zoom').setAttribute('aria-pressed',String(large))
}
function graphique(grand:boolean){
    el('graphique').classList.toggle('expanded',grand)
    el('agrandir').setAttribute('aria-expanded',String(grand))
    el('agrandir').setAttribute('aria-label',grand?'Réduire le graphique':'Agrandir le graphique')
}
el('agrandir').onclick=()=>{
    graphique(!el('graphique').classList.contains('expanded'))
    el('graphique').scrollIntoView({block:'nearest'})
}
function profil(d:Dossier){
    const barres=el('barres');barres.replaceChildren()
    // La même échelle couvre les deux signes, y compris au-delà du profil historique.
    let facteur=1
    for(const {p} of d.profil)facteur=Math.max(facteur,Math.ceil(p/24),Math.ceil(-p/6))
    txt('graduation','+'+niveau(facteur*10));txt('maximum','+'+niveau(facteur*20)+' %')
    for(const {m,p} of d.profil){
        const row=ajout(barres,'tr');row.className=p<0?'fall':'rise'
        ajout(row,'th',niveau(m)+' m').setAttribute('scope','row')
        const rail=ajout(ajout(row,'td'),'div');rail.className='plot';rail.setAttribute('aria-hidden','true')
        const b=ajout(rail,'i'),w=p/facteur*100/30
        b.style.left=(20+Math.min(0,w))+'%';b.style.width=Math.abs(w)+'%'
        ajout(row,'td',(p>0?'+':p<0?'−':'')+niveau(Math.abs(p))+' %')
    }
    el('graphique').hidden=!d.profil.length
}
function rapport(texte:string){
    const sortie=el('texte');sortie.replaceChildren()
    let table:HTMLElement|undefined
    for(const l of texte.split('\n')){
        if(l.startsWith('|')){
            if(l.startsWith('| ---'))continue
            const tag=table?'td':'th'
            table??=ajout(sortie,'table')
            const ligne=ajout(table,'tr')
            for(const valeur of l.split('|').slice(1,-1))ajout(ligne,tag,valeur.trim())
            continue
        }
        table=undefined
        if(l)ajout(sortie,l.startsWith('#')?'h2':'p',l.replace(/^#+ /,'').replaceAll('**','').replace(/\[([^\]]+)\]\((https:[^)]+)\)/g,'$1 · $2'))
    }
}


function afficherBilan(b:Bilan|undefined,incident:boolean) {
    const resultat={
        rattache:'Le reçu et les six pièces concordent. Le document est enregistré.',
        intention_seule:'Intention enregistrée sans reçu. Un effet reste possible. Conserver les preuves et vérifier les livraisons en attente.',
        incertain:'Les preuves disponibles ne permettent pas de conclure.',
        reexamen:'Réexamen humain uniquement. Aucune nouvelle tentative autorisée.'
    }
    const droits={
        retablie:'Pause et reprise locales rétablies par décision séparée. Aucun autre droit.',
        concordante:'Le registre local concorde avec la révision affichée.',
        reservation:'Révision suivante réservée. Son effet reste à vérifier. Commandes suspendues.',
        sans_confirmation:'Révision enregistrée sans confirmation du registre. Ne pas répéter la commande.',
        discordante:'Registre absent ou discordant. Vérifier les preuves avant toute décision.',
        arret:'Départs interdits pour cette génération.',
        restauration:'Copie restaurée en consultation seule. Les droits de commande n’ont pas été transférés.'
    }
    const operation=b?b.operation+' · '+b.tentative:'Opération non vérifiée'
    const bilan=(b?resultat[b.effet]??resultat.incertain:resultat.incertain)+' Ne pas relancer l’opération.'
    const autorite=b?droits[b.autorite]??droits.discordante:droits.discordante
    txt('operation',operation);txt('bilan',bilan);txt('autorite',autorite)
    el('incident').hidden=!incident
    if(incident)txt('incident',operation+' — '+bilan+' '+autorite)
}
// Le résumé et les freins sont immédiats. Seuls les détails du registre
// attendent l’ouverture du panneau, au plus une fois par lecture réussie.
let aAfficher:Registre|undefined
function afficherRegistre(){
    if(page!==cleDossier||el('continuite').hidden||!aAfficher)return
    const operations=aAfficher
    const listeOps=el('observations')
    for(const {id,etat} of operations.lignes){
        const details=ajout(listeOps,'details')
        ajout(details,'summary',id.mission+' · '+id.destination+' · '+id.operation)
        ajout(details,'p',id.tentative+' · génération '+id.generation+' · '+etatObservation(etat))
    }
    aAfficher=undefined
}
function actualiserRegistre(operations:Registre|undefined){
    el('observations').replaceChildren()
    aAfficher=operations
    txt('resumeRegistre',!operations?'Registre complémentaire indisponible.':operations.lignes.length===0?'Aucune autre tentative enregistrée.':operations.observations+' observations · Aucune relance automatique.')
    afficherRegistre()
}
function afficher(x:Etat) {
    if(!Number.isSafeInteger(x.revision)||x.revision<1||!['pause','consultation','arrêt'].includes(x.etat))throw Error('État inconnu')
    afficherBilan(x.bilan,false)
    const retablie=x.bilan?.restauration && x.bilan.autorite==='retablie' && /^[a-f0-9]{24}$/.test(x.sessionLocale??'')
    if(x.bilan && (x.bilan.arret || (!retablie&&(x.bilan.restauration||x.bilan.autorite!=='concordante'))||x.bilan.effet!=='rattache'||x.bilan.revision!==x.revision))x.continuite=false
    actualiserRegistre(x.operations)
    const d=x.dossier,r=x.recu
    const statut=x.etat==='pause'?'En pause':x.etat==='arrêt'?'Départs interdits':'Consultation'
    txt('titre',d.titre);txt('statut',(hote.archive?'Copie historique · ':'')+statut)
    txt('sujet',sujet(x));txt('date',jour(r.effet,dateLongue))
    txt('contact',x.contact?heure(x.contact):'Inconnu')
    txt('version','Mission · révision '+x.revision+'  /  Document · version '+r.obtenue+' · '+d.version)
    txt('decision',d.decision);txt('conclusion',d.synthese);txt('acquis',d.acquis);txt('ancien',d.ancien);txt('suite',d.suite)
    txt('objet',d.objet+' Responsable : '+d.auteur+'.')
    txt('limite',x.etat==='arrêt'?'Départs interdits. Vérifier la cessation de chaque travail hors fenêtre.':
        x.etat==='pause'?'Aucun nouveau départ. Reprendre revient à la consultation.':'Lecture locale. Fermer cette fenêtre ne suspend aucun travail.')
    profil(d)
    const liste=el('liste');liste.replaceChildren()
    for(const s of x.sources) {
        const a=ajout(liste,'details');a.className='source';ajout(a,'summary',s.ref+' · '+s.titre);ajout(a,'p',s.texte)
        for(const ligne of [s.version,s.periode,s.repere,'Lecture '+heure(s.lu),s.url,'SHA-256 · '+s.sha256])ajout(a,'p',ligne).className='small'
    }
    txt('edition','Version '+r.obtenue+' · '+heure(r.effet))
    rapport(x.rapport)
    const id=el('identite');id.replaceChildren()
    for(const [lib,val] of [['Opération',r.operation+' · '+r.tentative],['Exécutant',r.executant+' · génération '+x.generation],
        ['Destination','Base privée locale · dossier '+d.mission],['Révisions', 'Attendue '+r.attendue+' · observée '+r.observee+' · obtenue '+r.obtenue],
        ['Effet observé',heure(r.effet)],['Rapport · SHA-256',r.sha256],['Inventaire · SHA-256',r.inventaire]]) {
        ajout(id,'dt',lib);ajout(id,'dd',val)
    }
    const c=x.constat
    const fin=c&&x.suivi==='enregistré'&&c.generation===x.generation&&c.pid>1&&c.instant>0?
        heure(new Date(c.instant*1000).toISOString()):null
    txt('suivi',fin?(c?.historique?'Constat historique du suivi · ':'Fin du suivi vérifiée · ')+fin+
        '. La version 1 est conservée.':'Suivi du rapport · '+x.suivi+'. Fin non vérifiable.')
    txt('trace',x.finSuivi)
    const log=el('log');log.replaceChildren()
    for(const e of x.journal){
        const a=ajout(log,'details');ajout(a,'summary',e.action+' · '+heure(e.effet));ajout(a,'p',e.commande+' · '+e.canal)
        ajout(a,'p','Émission déclarée : '+heure(e.emission)+' · Réception : '+heure(e.reception)+' · Application : '+heure(e.effet))
    }
    if((!x.continuite||hote.archive)&&x.etat!=='arrêt')txt('statut',hote.archive?'Copie historique · Lecture seule':statut+' · Lecture seule')
    if(hote.archive){
        x.continuite=false
        txt('libContact','Date de la copie')
        txt('contact',x.capture?heure(new Date(x.capture*1000).toISOString()):'Inconnue')
        txt('limite','Copie historique. Aucun ordre possible sur cet appareil.')
    }
    vue=x;doute=false;cataloguer(x)
}
let sequence=0
let enCours=''
let doute=false
let arretEnAttente=false
let interdit=false
const urgence=el('urgence') as HTMLDetailsElement
// Hors dossier, aucun droit tiré du catalogue. Seule la cible figée de l'hôte
// peut faire l'objet d'un arrêt indépendant, y compris si la lecture échoue.
function arretDisponible(){
    return !hote.archive&&!interdit&&enCours!=='arreter'&&
        ((menu==='options'&&!vue&&page==='accueil')||
         (menu==='assistant'&&(page===cleDossier||page==='accueil')))
}
function accesArret(){
    urgence.hidden=!arretDisponible()
    if(urgence.hidden)urgence.open=false
}
txt('cibleArret','Cible locale · '+cible.mission+' · génération '+cible.generation+'. Aucune action sur la copie sélectionnée.')
el('sansArret').onclick=()=>{urgence.open=false}
el('arreterCible').onclick=()=>{
    if(!urgence.open||!arretDisponible())return
    urgence.open=false
    controle=''
    const ordre=demander('arreter',true)
    if(menu==='options')fermer()
    else boutonsSecours()
    return ordre
}
function commandes(){
    accesArret()
    el('accesUrgence').hidden=!!hote.archive||!!vue||!doute||interdit||enCours==='arreter'
    const repos=!hote.archive&&!enCours&&!travail && !doute && !interdit && !arretEnAttente && vue?.continuite===true
    bouton('pause').disabled=!repos
    bouton('reprendre').disabled=!repos||vue?.etat!=='pause'
    bouton('stop').disabled=!!hote.archive||enCours==='arreter'||interdit
    bouton('secours').disabled=bouton('recuperer').disabled=bouton('relire').disabled=!!enCours||travail
    bouton('actualiser').disabled=!!enCours||travail
    txt('pause',vue?.etat==='pause'?'Maintenir la pause':'Pause')
}
function alerte(message:string){
    txt('alerte',message)
    doute=true
    if(page==='accueil')rechercher()
    commandes()
}
async function demander(action:OrdreCap='lire',independant=false){
    if(hote.seule)return
    const stop=action==='arreter'
    if(independant){
        if(!stop||!arretDisponible())return
    }else if(action!=='lire'&&(hote.archive||page!==cleDossier||travail))return
    if(stop && (interdit||enCours==='arreter'))return
    if(!stop && enCours){
        if(action!=='lire')alerte('Commande non transmise. Attendre la fin de la lecture et confirmer à nouveau.')
        return
    }
    if(!stop && action!=='lire' && (doute||interdit||arretEnAttente||!vue?.continuite)){
        alerte('Commande refusée. Vérifier le dernier état et le repère de continuité.')
        return
    }
    const rang=++sequence
    enCours=action
    if(stop)arretEnAttente=true
    commandes()
    txt('alerte',stop?'Arrêt demandé. Vérification en cours…':action==='lire'?'Lecture locale…':'Ordre transmis, vérification en cours…')
    try{
        const {mission,generation}=cible
        let args:MessageCap
        if(action==='lire')args=['v1','lire']
        else if(action==='arreter')args=['v1','arreter',mission,String(generation)]
        else{
            args=['v1',action,mission,String(generation),String(vue!.revision),String(Math.floor(Date.now()/1000))]
            if(vue?.bilan?.restauration&&vue.sessionLocale)args.push(vue.sessionLocale)
        }
        const reponse=await envoyer(args)
        if(typeof reponse!=='string')throw Error()
        const x:Etat=JSON.parse(reponse)
        if(rang!==sequence)return
        if(x.protocole!==1)throw Error()
        // Ne pas mémoriser le frein d’une réponse destinée à un autre dossier.
        if((!x.vueIndisponible||x.dossier!==undefined)&&x.dossier.mission!==mission)throw Error()
        if((!x.vueIndisponible||x.generation!==undefined)&&x.generation!==generation)throw Error()
        if(x.bilan?.arret||x.arret?.interdit||x.etat==='arrêt'||x.effetAcquis?.supplante)interdit=true
        if(stop&&x.arret?.isolementRefuse){
            alerte('Arrêt non transmis. Confinement indisponible. '+(interdit?'Interdiction antérieure détectée. ':'Aucune nouvelle interdiction confirmée. ')+'Vérifier hors fenêtre.')
            return
        }
        if(x.archiveVide&&hote.archive){
            rechercher()
            txt('alerte','');txt('portee','Ouvrir une copie au format .cap avec son empreinte de vérification.')
            return
        }
        if(x.vueIndisponible){
            actualiserRegistre(undefined)
            if(vue)cataloguer({...vue,operations:undefined})
            afficherBilan(x.bilan,true)
            if(interdit)txt('statut','Départs bloqués')
            const acquis=x.effetAcquis
            alerte((interdit?(x.arret?.interdit?'Interdiction enregistrée. Cessation non vérifiable. ':'Départs bloqués. Vérifier le frein hors fenêtre. '):
                acquis?'Ordre enregistré à la révision '+acquis.revision+'. Ne pas le répéter. ':
                'Résultat non confirmé. ')+'Vue indisponible. Actualiser les preuves.')
            return
        }
        if((vue && x.revision<vue.revision)||(interdit && x.etat!=='arrêt')){
            alerte('Vue incohérente ou plus ancienne. Commandes suspendues. Vérifier les preuves hors fenêtre.')
            return
        }
        afficher(x)
        if(hote.archive){
            txt('alerte',x.bilan?.autorite==='reservation'||x.bilan?.autorite==='sans_confirmation'?el('autorite').textContent??'':'')
        }else if(interdit){
            arretEnAttente=false
            const fin=x.constat&&!x.constat.historique?'Fin du suivi vérifiée.':
                x.constat?.historique?'Fin du suivi documentée antérieurement.':'Cessation du suivi non vérifiable.'
            txt('alerte',(x.arret?.transmis?'Ordre transmis. ':'')+
                (x.arret?.interdit||x.interdictionVerifiee?'Interdiction enregistrée. ':'Départs bloqués. Interdiction à vérifier. ')+fin+
                (x.arret?.controle===false?' Contrôle incomplet.':''))
        }else if(arretEnAttente){
            alerte('Arrêt non confirmé. Reprise interdite. Vérifier hors fenêtre ou confirmer de nouveau l’arrêt.')
        }else if(x.effetAcquis?.confirmationManquante){
            alerte('Écriture enregistrée sans confirmation de continuité. Ne pas répéter. Consultation seule.')
        }else if(x.bilan?.autorite==='reservation'||x.bilan?.autorite==='sans_confirmation'){
            alerte(el('autorite').textContent??'Commandes suspendues.')
        }else if(x.bilan?.restauration&&!x.continuite){
            alerte('Copie restaurée en consultation seule. Les constats sont historiques. Aucune relance.')
        }else if(!x.continuite){
            alerte('Repère absent ou discordant. Consultation seule. Vérifier l’historique avant toute nouvelle commande.')
        }else{
            txt('alerte',x.effetAcquis?'Ordre enregistré à la révision '+x.effetAcquis.revision+'.':'')
        }
    }catch{
        if(rang===sequence)alerte(arretEnAttente?'Arrêt non confirmé. Vérifier hors fenêtre avant toute reprise.':
            'État non vérifiable. Actualiser avant toute reprise. Arrêt de secours disponible hors fenêtre.')
    }finally{
        if(rang===sequence){
            enCours=''
            if(menu==='assistant')boutonsSecours()
            else commandes()
        }
    }
}
function decision(action:'reprendre'|'arreter',label:string,consequence:string){
    if(!vue||menu==='confirmer'||hote.archive||page!==cleDossier||travail)return
    const {revision,generation,dossier:{mission}}=vue
    txt('effet',vue.dossier.titre+' · Cet appareil · génération '+generation+' · état '+revision+'. '+consequence)
    txt('oui',label)
    derouler('confirmer','commandes',label,'non',true)
    el('oui').onclick=()=>{
        if(menu!=='confirmer')return
        fermer()
        if(!vue||generation!==vue.generation||mission!==vue.dossier.mission||
            (action!=='arreter'&&revision!==vue.revision)){
            alerte('État modifié. Ordre non transmis. Relire le dossier avant de confirmer.')
            return
        }
        void demander(action)
    }
}
el('non').onclick=()=>fermer()
el('pause').onclick=()=>{fermer();return demander('pause')}
el('reprendre').onclick=()=>decision('reprendre','Reprendre','Revenir à la consultation sans relancer l’écriture ni un calcul.')
el('stop').onclick=()=>decision('arreter','Arrêter','Interdire définitivement les nouveaux départs de cette génération et interrompre son suivi local. Les documents restent accessibles. Une nouvelle génération exige une décision distincte.')
el('actualiser').onclick=el('relire').onclick=()=>{
    if(travail)return
    if(menu!=='confirmer')fermer()
    verifierBibliotheque()
    void verifierSuivi()
    return demander()
}
window.addEventListener('focus',()=>{
    void verifierSuivi()
    verifierBibliotheque()
    if(!hote.archive&&vue&&!enCours&&!travail&&!menu&&el('ouverture').hidden)void demander()
})
if(hote.archive){
    txt('mode',hote.seule?'Bibliothèque en lecture seule':'Lecture seule · Copie historique')
    txt('secours','Ouvrir une copie')
    txt('recuperer','Ouvrir une copie')
    txt('essayer','Vérifier et ouvrir')
    txt('aideContinuite','Consulter les preuves de la copie. Aucune restauration sur disque.')
    txt('aideReprise','Les décisions et les reçus de cette copie sont historiques.')
    txt('aideLocale','Les copies sont vérifiées en mémoire. Aucun ordre possible et aucune mission mémorisée.')
    if(hote.seule){
        for(const id of ['recuperer','secours'])el(id).hidden=true
        txt('aideContinuite','La bibliothèque sélectionnée reste en lecture seule.')
        txt('aideReprise','Aucune action de mission dans cette fenêtre.')
        txt('aideLocale','Seules les fiches du dossier sélectionné sont accessibles. Recherche par mots dans les titres et les textes. Aucun ordre de mission ni enregistrement des consultations.')
    }
    for(const id of ['installer','pause','reprendre','stop','creer','ajouter','nouvelle','toucheN','aideN'])el(id).hidden=true
}


const reference=el('reference') as HTMLInputElement
let fichierChoisi=false
let controle=''
function empreinteSaisie(){return reference.value.trim().toLowerCase()}
function boutonsSecours(){
    const h=empreinteSaisie()
    const occupe=travail||enCours==='arreter'
    bouton('kit').disabled=occupe
    bouton('selection').disabled=occupe
    bouton('essayer').disabled=occupe||!fichierChoisi||!/^[a-f0-9]{64}$/.test(h)
    bouton('installer').disabled=occupe||!controle||controle!==h
    bouton('fermer').disabled=bouton('parent').disabled=travail
    commandes()
    reference.disabled=travail
}
function diagnostic(message:string,erreur=false){
    txt('diagnostic',message);el('diagnostic').setAttribute('data-erreur',String(erreur))
}
async function secours(action:'kit'|'choisir'|'tester'|'restaurer'){
    if(hote.archive&&action==='restaurer')return
    const choix=action==='kit'||action==='choisir'
    const h=empreinteSaisie()
    if(menu!=='assistant'||travail|| (action==='restaurer'&&(!controle||controle!==h)) ||
        (!choix&&(!fichierChoisi||!/^[a-f0-9]{64}$/.test(h))))return
    const rang=sequence
    travail=true;controle=''
    if(choix){fichierChoisi=false;el('fichier').setAttribute('data-libelle','');txt('fichier','Aucun fichier');reference.value=''}
    boutonsSecours()
    if(action==='tester')el('panneau').scrollTop=0
    diagnostic(choix?'Sélection du dossier…':action==='tester'?(hote.archive?'Lecture en mémoire…':'Vérification et restauration temporaire…'):'Confirmation sur cet appareil…')
    try{
        const reponse=await envoyer(choix?['secours',action]:['secours',action,h])
        if(choix){
            if(reponse===null){diagnostic('Sélection annulée. Aucun fichier retenu.');return}
            if(typeof reponse!=='string'||!reponse.toLowerCase().endsWith('.cap')||/[\\/:\x00-\x1f]/.test(reponse))throw Error()
            el('fichier').removeAttribute('data-libelle')
            txt('fichier',reponse);fichierChoisi=true;diagnostic('Coller la référence du journal puis lancer le test.');return
        }
        if(typeof reponse!=='string')throw Error()
        const x=JSON.parse(reponse)
        if(hote.archive){
            if(x.archiveOuverte!==true)throw Error()
            travail=false;fermer(false)
            vue=undefined;interdit=false;doute=true;dernier=''
            indexMissions.clear();el('recherches').hidden=true;saisie('typeEtat').value=''
            el('catalogue').replaceChildren();el('incident').hidden=true
            ;(el('filtre') as HTMLInputElement).value=''
            retourAccueil()
            await demander()
            return
        }
        if(x.annule){diagnostic('Restauration annulée. Relancer le test si nécessaire.');return}
        if(x.publie){diagnostic('Copie créée, conservation à vérifier. Ne pas répéter la commande.',true);return}
        if(action==='tester'&&rang!==sequence){
            diagnostic('État modifié pendant le test. Aucune installation autorisée. Nouveau test nécessaire.',true)
            return
        }
        const b:Bilan=action==='tester'?x.bilan:x
        if(!b.restauration||b.relance!==false)throw Error()
        if(action==='tester'){
            if(x.sha256!==h)throw Error()
            if(!hote.compatible(x.architecture)){diagnostic('Configuration requise pour ce paquet · '+hote.exigence+'. Installation indisponible.',true);return}
            if(b.effet!=='rattache'){diagnostic('Intention seule, aucun reçu concordant. Préserver les preuves pour examen.',true);return}
            const suite=x.destinationLibre===true
            const avertissement=b.autorite==='reservation'||b.autorite==='sans_confirmation'?'Commande incertaine. Ne pas la répéter. ':''
            if(suite)controle=h
            diagnostic('Test réussi · '+hote.exigence+' · état '+b.revision+' · reçu et six pièces vérifiés. '+
                avertissement+(b.arret?'Interdiction maintenue. ':'')+(suite?'Installation possible en consultation seule.':'Un dossier Cap existe déjà ou le chemin est indisponible. Aucun remplacement.'))
        }else{
            diagnostic('Dossier restauré en consultation seule. Les commandes antérieures restent inactives.')
            await demander()
        }
    }catch{
        diagnostic(action==='kit'?'Ouvrir Cap depuis le kit extrait, à côté de Dossier.cap, ou choisir un fichier.':choix?'Sélection impossible. Choisir un fichier .cap du kit extrait, sans lien ni alias.':action==='tester'?
            'Contrôle impossible. Vérifier le fichier, le SHA-256 du dossier et la compatibilité de cet appareil.':
            'Résultat non confirmé. Vérifier la destination et le bilan avant toute nouvelle action.',true)
    }finally{
        travail=false;boutonsSecours()
        if(choix)(fichierChoisi?reference:el(action==='kit'?'kit':'selection')).focus()
    }
}
function ouvrirSecours(origine:string){
    if(enCours||travail)return
    controle='';fichierChoisi=false;reference.value='';el('fichier').setAttribute('data-libelle','');txt('fichier','Aucun fichier')
    diagnostic(hote.archive?'La vérification s’effectue en mémoire. Aucun fichier ne sera restauré.':'Le test utilise une copie temporaire. Les données restent en place.')
    boutonsSecours()
    derouler('assistant',origine,hote.archive?'Consulter une copie':'Récupérer un dossier','fermer',origine==='menu')
}
el('secours').onclick=()=>ouvrirSecours('menu')
el('recuperer').onclick=()=>ouvrirSecours('recuperer')
reference.oninput=()=>{controle='';diagnostic(hote.archive?'Vérifier cette référence pour lire la copie.':'Tester cette référence avant toute restauration.');boutonsSecours()}
el('kit').onclick=()=>secours('kit')
el('selection').onclick=()=>secours('choisir')
el('essayer').onclick=()=>secours('tester')
el('installer').onclick=()=>secours('restaurer')

// Pendant le choix ou le contrôle, conserver l'accès au diagnostic en cours.
document.addEventListener('click',e=>{
    if(!cibleTheme(e)&&travail&&e.target instanceof Node&&!volet.contains(e.target)){
        e.preventDefault();e.stopPropagation()
    }
},true)
function exterieur(e:Event){
    if(!cibleTheme(e)&&menu&&e.target instanceof Node&&!volet.contains(e.target)&&!ancre?.contains(e.target))fermer(false)
}
document.addEventListener('pointerdown',e=>{document.documentElement.removeAttribute('data-tab');exterieur(e)})
document.addEventListener('focusin',exterieur)
document.addEventListener('keydown',e=>{
    if(e.defaultPrevented||e.metaKey||e.altKey||e.ctrlKey||e.isComposing||e.repeat)return
    if((e.target===apparence||e.target===el('langue'))&&['Enter',' '].includes(e.key))return
    if(e.key==='Escape'&&urgence.open){e.preventDefault();urgence.open=false;return}
    if(travail)return
    if(e.key==='Tab'||e.key.startsWith('Arrow'))document.documentElement.setAttribute('data-tab','')
    const touche=e.key.toLowerCase(),champ=e.target instanceof Element&&e.target.matches('input,textarea,select')
    if(menu){
        if(touche==='escape'||(!champ&&touche==='m')){e.preventDefault();fermer();return}
        if(menu==='dossiers'&&touche==='/'&&!champ){e.preventDefault();el('recherche').focus();return}
        if(menu!=='options'&&menu!=='dossiers')return
        if(touche==='arrowdown'||touche==='arrowup'){
            const choix=Array.from(el(menu).querySelectorAll<HTMLButtonElement>('button:not(:disabled)')).filter(b=>b.offsetWidth)
            const i=choix.findIndex(b=>b===e.target)
            e.preventDefault()
            choix[touche==='arrowdown'?(i+1)%choix.length:i<=0?choix.length-1:i-1]?.focus()
            return
        }
        if(!champ&&['n','?','/'].includes(touche))fermer()
    }
    if(hote.echanges&&!menu&&clavierEchanges(e,touche,champ))return
    if(touche==='escape'&&!(e.target instanceof HTMLSelectElement)){
        e.preventDefault()
        if(page===cleDossier&&!el('synthese').hidden&&el('graphique').classList.contains('expanded'))graphique(false)
        else if(page!=='accueil')retourAccueil()
        else if(!el('recherches').hidden)finRecherche()
        else if(el('ouverture').hidden)afficherAccueil(false)
        return
    }
    if(champ)return
    const couverture=!el('ouverture').hidden
    if(couverture&&['enter',' '].includes(touche)){e.preventDefault();afficherAccueil(true);return}
    if(!couverture&&page==='accueil'&&/^[123]$/.test(touche)){dispositionVue(+touche);return}
    if(!['m','/','n','?'].includes(touche)||touche==='n'&&hote.archive)return
    e.preventDefault()
    if(touche==='m')return page==='accueil'?afficherAccueil(couverture):listeDossiers()
    if(touche==='/')return recherche()
    if(couverture)afficherAccueil(true)
    const origine=page==='accueil'?'menu':'missions'
    if(touche==='n')projet(origine)
    else aide(origine)
})
changer('accueil')
rechercher()
commandes()
void demander()
verifierBibliotheque()
void verifierSuivi()
