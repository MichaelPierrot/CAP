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
const heure=(s:string|null)=>s?new Date(s).toLocaleString('fr-FR',{timeZone:'Europe/Paris',dateStyle:'short',timeStyle:'medium'})+' · Paris':'inconnue'
const niveau=(n:number)=>n.toLocaleString('fr-FR',{maximumFractionDigits:1})
const saisie=(id:string)=>el(id) as HTMLInputElement
const normaliser=(s:string)=>s.normalize('NFD').replace(/\p{M}/gu,'').replace(/['’\-]/g,' ').toLowerCase().trim()
const dateCourte=new Intl.DateTimeFormat('fr-FR',{day:'numeric',month:'short',timeZone:'Europe/Paris'})
const dateLongue=new Intl.DateTimeFormat('fr-FR',{dateStyle:'long',timeZone:'Europe/Paris'})
const jour=(s:string|undefined,format: Intl.DateTimeFormat)=>s&&Number.isFinite(Date.parse(s))?format.format(new Date(s)):''
let vue:Etat|undefined
type Projet={titre:string,objet:string}
type Notice={id:string,titre:string,revision:number}
type ReponseLocale={absente?:boolean,generation:number,resultat:Notice&{texte:string,fiches:Notice[],tronque:boolean}}
type Entree={locale?:Notice,cle:string,titre:string,dossier:boolean,lignes:Registre['lignes'],projet?:Projet}
const cleDossier=cible.mission+':'+cible.generation
let dernier=hote?.dernier??''
let page='accueil',disposition=3,detail=false,marge=false
let indexMissions=new Map<string,Entree>()
const projets=new Map<string,Entree>()
const volet=el('dropdown')
const sections=['options','dossiers','bibliotheque','aPropos','brouillon','etat','confirmer','assistant']
let menu='',ancre:HTMLElement|undefined,travail=false
const saisies=new Map<string,Projet>()
let edition=''
function valeurs():Projet{return {titre:saisie('nomProjet').value,objet:saisie('objetProjet').value}}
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
        const controle='Contrôle local à '+new Date().toLocaleTimeString('fr-FR')+' · Couverture non vérifiée.'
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
    txt('titreExtrait','');txt('objetExtrait','Vérification de la fiche…')
    soumettre(['bibliotheque','fiche',f.id],()=>lecture===n&&page===e.cle,r=>{
        const fiche=r.resultat
        if(fiche.id!==f.id||fiche.revision!==f.revision||fiche.titre!==f.titre||typeof fiche.texte!=='string')throw Error()
        txt('titreExtrait',e.titre)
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
        txt('objetExtrait',entree.projet?.objet??'Registre des opérations')
        el('modifier').hidden=!entree.projet
        const lignes=el('lignesExtrait');lignes.replaceChildren()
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
    if(!e.projet&&!hote.archive)void hote.retenir?.(cle).catch(()=>txt('portee','Ordre de consultation conservé pour cette fenêtre seulement.'))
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
        return !terme||complet&&trouves.has(e.cle)||normaliser([e.titre,e.cle,resume(e),etat,...e.lignes.map(l=>l.id.operation)].join(' ')).includes(terme)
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

function projet(origine:string,modifier=false,retour=false){
    if(hote.archive||travail)return
    if(!el('ouverture').hidden)afficherAccueil(true)
    if(menu==='brouillon'){fermer();return}
    edition=modifier?page:''
    const p=saisies.get(edition)??projets.get(edition)?.projet
    saisie('nomProjet').value=p?.titre??''
    saisie('objetProjet').value=p?.objet??''
    for(const id of ['nomProjet','objetProjet'])saisie(id).setCustomValidity('')
    txt('validerProjet',modifier?'Enregistrer':'Créer le brouillon')
    derouler('brouillon',origine,modifier?'Modifier le brouillon':'Nouvelle mission','nomProjet',retour)
}
el('nouvelle').onclick=()=>projet('nouvelle')
el('ajouter').onclick=()=>projet('menu',false,true)
el('creer').onclick=()=>projet('missions',false,true)
el('modifier').onclick=()=>projet('modifier',true)
el('annulerProjet').onclick=()=>{fermer();saisies.delete(edition)}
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
    return demander()
}
window.addEventListener('focus',()=>{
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
    if(choix){fichierChoisi=false;txt('fichier','Aucun fichier');reference.value=''}
    boutonsSecours()
    if(action==='tester')el('panneau').scrollTop=0
    diagnostic(choix?'Sélection du dossier…':action==='tester'?(hote.archive?'Lecture en mémoire…':'Vérification et restauration temporaire…'):'Confirmation sur cet appareil…')
    try{
        const reponse=await envoyer(choix?['secours',action]:['secours',action,h])
        if(choix){
            if(reponse===null){diagnostic('Sélection annulée. Aucun fichier retenu.');return}
            if(typeof reponse!=='string'||!reponse.toLowerCase().endsWith('.cap')||/[\\/:\x00-\x1f]/.test(reponse))throw Error()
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
    controle='';fichierChoisi=false;reference.value='';txt('fichier','Aucun fichier')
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
    if(travail&&e.target instanceof Node&&!volet.contains(e.target)){
        e.preventDefault();e.stopPropagation()
    }
},true)
function exterieur(e:Event){
    if(menu&&e.target instanceof Node&&!volet.contains(e.target)&&!ancre?.contains(e.target))fermer(false)
}
document.addEventListener('pointerdown',e=>{document.documentElement.removeAttribute('data-tab');exterieur(e)})
document.addEventListener('focusin',exterieur)
document.addEventListener('keydown',e=>{
    if(e.defaultPrevented||e.metaKey||e.altKey||e.ctrlKey||e.isComposing||e.repeat)return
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
