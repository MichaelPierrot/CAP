// Lecture seule. Aucun texte importé n'est du HTML ni une commande.
type ResumeFil={id:string,titre:string,domaine:string,date:number,partiel:boolean,extrait:string,cibles:string[],repartis:boolean}
type MessageFil={source:string,uid:string,parent:string|null,role:string,date:number|null,actif:boolean,
    parties:string[],pieces:string[],position?:number,longueur?:number,
    acces?:{position:number,genre:string,pages:number}[]}
type LectureFil={source:string,titre:string,courant:string,origine:string,noeuds:MessageFil[]}
let clavierEchanges:(e:KeyboardEvent,touche:string,champ:boolean)=>boolean=()=>false
if(hote.echanges)installerEchanges()

function installerEchanges(){
    const liste=el('catalogue'),champ=saisie('filtre'),ecran=el('screen')
    const navigation=document.createElement('nav')
    navigation.className='chemin';navigation.setAttribute('aria-label','Parcours')
    liste.before(navigation)
    el('sommaire').classList.add('echanges')
    el('filtreEtat').hidden=el('aucune').hidden=true
    el('dispo3').parentElement!.hidden=true
    txt('mode','Échanges en lecture seule')
    el('aPropos').querySelector('dl')!.replaceChildren()
    txt('aideLocale','Recherche dans tous les domaines, par mots entiers, y compris dans les variantes. Les pièces disponibles sont vérifiées avant affichage. Les lectures automatiques restent à vérifier. Les consultations restent en mémoire jusqu’à la fermeture.')
    const raccourcis=el('aPropos').querySelector('dl')!
    for(const [touche,fonction] of [['M','Sommaire'],['/','Rechercher'],['?','Aide'],['Échap','Retour']]){
        ajout(raccourcis,'dt',touche);ajout(raccourcis,'dd',fonction)
    }
    txt('details','Sommaire');txt('actualiser','Échanges')
    el('infoLocale').hidden=false;txt('infoLocale','Archives')
    el('bibliotheque').replaceChildren()
    ajout(el('bibliotheque'),'p','Les exercices, diagnostics et validations sont conservés à part. Leur contenu est exclu de la recherche.')
    ajout(el('bibliotheque'),'p','Les anciens projets, leurs consignes et leurs pièces restent à leur emplacement. Seul l’inventaire privé les référence.')
    const bilan=ajout(el('bibliotheque'),'p','')
    bilan.setAttribute('role','status')
    let controle=0
    async function verifier(){
        const demande=++controle
        bilan.textContent='Vérification locale…'
        try{
            const r=JSON.parse(await envoyer(['echanges','bilan'])||'null')
            if(demande!==controle)return
            const date=new Date(r.date)
            if(!Number.isFinite(date.getTime())||![r.total,r.partiels,r.retraits].every(n=>Number.isSafeInteger(n)&&n>=0)||r.partiels>r.total)throw Error()
            bilan.textContent='Dernier comptage local le '+date.toLocaleString('fr-FR')+' · Échanges '+r.total+' · Partiels '+r.partiels+' · Retraits '+r.retraits+'. Couverture distante non vérifiée.'
        }catch{
            if(demande===controle)bilan.textContent='Copie indisponible. Couverture non vérifiée.'
        }
    }
    action(el('bibliotheque'),'Actualiser le bilan',verifier)
    el('infoLocale').onclick=()=>{
        derouler('bibliotheque','menu','Archives','fermer',true)
        if(menu==='bibliotheque')void verifier()
    }
    champ.placeholder='Rechercher dans tous les échanges'
    champ.setAttribute('aria-label',champ.placeholder);el('chercher').setAttribute('aria-label',champ.placeholder)
    el('entrer').setAttribute('aria-label','CAP · Ouvrir le sommaire')
    txt('finRecherche','Fermer')
    let domaines:[string,number][]=[]
    let domaine='',dernierDomaine='',dernierFil='',requete='',numero=0,tour=0
    let enFile=Promise.resolve(),niveauVue='sommaire',limite=''
    const date=(n:number)=>new Date(n*1000).toLocaleDateString('fr-FR',{day:'numeric',month:'long',year:'numeric'})
    function action(p:HTMLElement,nom:string,fn:()=>void,style='under'){
        const b=ajout(p,'button',nom);b.className=style;b.onclick=fn;return b
    }
    let fermerPiece:(()=>void)|undefined
    function piece(a:HTMLElement,fil:string,m:MessageFil,nom:string,position:number){
        const ref=m.acces?.find(x=>x.position===position)
        if(!ref){
            ajout(a,'div','Pièce référencée · '+nom).className='datation'
            return
        }
        const bouton=action(a,'Ouvrir · '+nom,ouvrir,'under piece')
        bouton.setAttribute('aria-expanded','false')
        const panneau=ajout(a,'div')
        panneau.className='apercu'
        panneau.hidden=true
        let url='',generation=0
        function libérer(){
            const son=panneau.querySelector('audio')
            if(son){
                son.pause()
                son.removeAttribute('src')
                son.load()
            }
            if(url)URL.revokeObjectURL(url)
            url=''
            panneau.replaceChildren()
        }
        function fermerVue(){
            generation++
            libérer()
            panneau.hidden=true
            bouton.textContent='Ouvrir · '+nom
            bouton.setAttribute('aria-expanded','false')
            fermerPiece=undefined
        }
        function ouvrir(){
            if(!panneau.hidden){fermerVue();return}
            fermerPiece?.()
            fermerPiece=fermerVue
            bouton.textContent='Fermer · '+nom
            bouton.setAttribute('aria-expanded','true')
            panneau.hidden=false
            afficherPage(0)
        }
        function afficherPage(page:number){
            if(!ref)return
            const rang=++generation,jeton=tour
            const valide=()=>rang===generation&&jeton===tour&&panneau.isConnected&&!panneau.hidden
            libérer()
            const outils=ajout(panneau,'nav')
            outils.className='chemin'
            if(ref.pages>1){
                if(page>0)action(outils,'Précédente',()=>afficherPage(page-1))
                const choix=ajout(outils,'select') as HTMLSelectElement
                choix.setAttribute('aria-label','Page du document')
                for(let n=0;n<ref.pages;n++)ajout(choix,'option','Page '+(n+1)+' sur '+ref.pages)
                choix.selectedIndex=page
                choix.onchange=()=>afficherPage(choix.selectedIndex)
                if(page+1<ref.pages)action(outils,'Suivante',()=>afficherPage(page+1))
                if(rang>1)choix.focus({preventScroll:true})
            }
            const statut=ajout(panneau,'div','Vérification de la copie…')
            statut.className='datation';statut.setAttribute('role','status')
            const erreur=()=>{
                if(valide())statut.textContent='Affichage indisponible. Vérifier la copie locale et son intégrité.'
            }
            enFile=enFile.then(async()=>{
                if(!valide())return
                try{
                    const r=await envoyer(['echanges','ouvrir',fil,m.uid,String(position),String(page)])
                    if(!valide())return
                    if(!r)throw Error()
                    const v=JSON.parse(r) as {texte?:string,mime?:string,contenu?:string}
                    if(ref.genre==='texte'&&typeof v.texte==='string'){
                        ajout(panneau,'pre',v.texte)
                        statut.textContent='Fichier texte · copie vérifiée'
                        return
                    }
                    const audio=ref.genre==='audio'
                    if(!v.mime||!v.contenu||(audio?v.mime!=='audio/wav':!['image/png','image/jpeg','image/webp'].includes(v.mime)))throw Error()
                    const b=atob(v.contenu),octets=new Uint8Array(b.length)
                    for(let i=0;i<b.length;i++)octets[i]=b.charCodeAt(i)
                    url=URL.createObjectURL(new Blob([octets],{type:v.mime}))
                    if(audio){
                        const son=ajout(panneau,'audio') as HTMLAudioElement
                        son.controls=true
                        son.preload='metadata'
                        son.setAttribute('aria-label','Enregistrement du message')
                        son.onloadedmetadata=()=>{
                            if(valide())statut.textContent='Audio · copie vérifiée · transcription du même message, à vérifier à l’écoute'
                        }
                        son.onerror=erreur
                        son.src=url
                        return
                    }
                    const zone=ajout(panneau,'div')
                    zone.className='planche'
                    const img=ajout(zone,'img') as HTMLImageElement
                    img.alt=nom+(ref.pages?' · page '+(page+1):'')
                    img.draggable=false
                    img.onload=()=>{
                        if(!valide())return
                        statut.textContent=ref.pages?'Rendu de la page · PDF et image vérifiés':'Image · copie vérifiée'
                        const zoom=action(outils,'Agrandir',()=>{
                            const grand=zone.classList.toggle('tailleReelle')
                            zoom.textContent=grand?'Ajuster':'Agrandir'
                        })
                    }
                    img.onerror=erreur
                    img.src=url
                }catch{erreur()}
            })
        }
    }
    function ligne(nom:string,fn:()=>void,recent=false){
        const b=action(liste,'',fn,'row'+(recent?' recent':''))
        ajout(b,'span',nom).className='mtitle'
        return b
    }
    function vue(niveau:string,titre:string,info:string,n=1){
        fermerPiece?.()
        niveauVue=niveau
        liste.replaceChildren();navigation.replaceChildren()
        liste.className=['domaines','sommaire'].includes(niveau)?'list':'fils'
        liste.style.setProperty('--lignes',String(Math.ceil(n/2)))
        el('rubrique').setAttribute('translate',niveau==='fil'||niveau==='liste'&&!requete?'no':'yes')
        txt('rubrique',titre);txt('nombre',info);txt('portee','')
        ecran.scrollTop=0;ajusterPied()
        if(document.activeElement!==champ&&!el('espace').hidden)el('sommaire').focus({preventScroll:true})
    }
    // Une lecture à la fois sur le canal natif. Invalidation immédiate
    // de toute réponse en vol à la fermeture ou au changement de recherche.
    function charger<T>(args:MessageCap,afficher:(v:T)=>void){
        fermerPiece?.()
        const jeton=++tour
        enFile=enFile.then(async()=>{
            if(jeton!==tour)return
            try{
                const r=await envoyer(args)
                if(!r)throw Error()
                if(jeton===tour)afficher(JSON.parse(r) as T)
            }catch{
                if(jeton!==tour)return
                vue('erreur','Lecture indisponible','')
                action(navigation,'Sommaire',sommaire)
                txt('portee','Vérifier la saisie ou la copie locale. Aucun changement enregistré.')
            }
        })
    }
    function nettoyer(){
        fermer(false);tour++;champ.value=requete=limite='';el('recherches').hidden=true;numero=0
    }
    function sommaire(){
        nettoyer();domaine=''
        vue('sommaire','Sommaire','Lecture seule')
        ligne('Échanges',themes,!!dernierDomaine).querySelector('span')?.setAttribute('data-libelle','')
    }
    function themes(){
        nettoyer();domaine=''
        vue('domaines','Échanges','')
        charger<[string,number][]>(['echanges','domaines'],v=>{
            domaines=v.sort(([a],[b])=>Number(b===dernierDomaine)-Number(a===dernierDomaine)||a.localeCompare(b,'fr'))
            vue('domaines','Échanges',v.length+' domaines',v.length)
            action(navigation,'Sommaire',sommaire)
            for(const [nom] of domaines)ligne(nom,()=>ouvrirDomaine(nom),nom===dernierDomaine)
            txt('portee',v.reduce((s,[,n])=>s+n,0)+' conversations dans cette copie. Couverture générale non vérifiée.')
        })
    }
    function ouvrirDomaine(nom:string){
        nettoyer();dernierDomaine=domaine=nom;resultats()
    }
    function retour(){
        if(domaine)ouvrirDomaine(domaine)
        else themes()
    }
    function pagination(p:HTMLElement,debut:number,total:number,taille:number,selection:(n:number)=>void){
        if(total<=taille)return
        const barre=ajout(p,'nav');barre.className='chemin'
        if(debut>0)action(barre,'Précédents',()=>selection(Math.max(0,debut-taille)))
        ajout(barre,'span',(debut+1)+'–'+Math.min(debut+taille,total)+' sur '+total)
        if(debut+taille<total)action(barre,'Suivants',()=>selection(debut+taille))
    }
    function resultats(){
        if(requete&&!domaines.length){
            charger<[string,number][]>(['echanges','domaines'],v=>{
                domaines=v.sort(([a],[b])=>a.localeCompare(b,'fr'));resultats()
            })
            return
        }
        const titre=requete?'Résultats':domaine
        vue('liste',titre,'')
        if(new TextEncoder().encode(requete).length>256||requete&&!/[\p{L}\p{N}]/u.test(requete)){
            tour++;txt('portee','Saisir des mots, dans la limite de 256 octets.');return
        }
        charger<{total:number,fils:ResumeFil[]}>(['echanges','liste',requete?limite:domaine,requete,String(numero)],v=>{
            vue('liste',titre,v.total+' conversation'+(v.total===1?'':'s'))
            action(navigation,'Échanges',themes)
            if(requete){
                const filtre=ajout(navigation,'select') as HTMLSelectElement
                filtre.setAttribute('aria-label','Filtrer les résultats par domaine')
                ajout(filtre,'option','Tous les domaines').setAttribute('value','')
                for(const [nom] of domaines)ajout(filtre,'option',nom).setAttribute('translate','no')
                filtre.value=limite
                filtre.onchange=()=>{limite=filtre.value;numero=0;resultats()}
            }
            if(!v.total)txt('portee','Aucune conversation dans cette copie pour ces mots.')
            for(const f of v.fils){
                const b=ligne(f.titre,()=>lecture(f,0),dernierFil===f.id)
                ajout(b,'span',date(f.date)+(requete?' · '+f.domaine:'')+(f.partiel?' · Partiel':' · Indexé')).className='datation'
                if(f.repartis)ajout(b,'span','Mots répartis dans le fil ou ses variantes').className='datation'
                if(f.extrait)ajout(b,'span',f.extrait).className='msub'
            }
            pagination(liste,numero*10,v.total,10,n=>{numero=n/10;resultats()})
        })
    }
    function lecture(f:ResumeFil,i:number){
        const cible=f.cibles[i]??''
        charger<LectureFil>(['echanges','lire',f.id,cible,requete],v=>{
            dernierFil=f.id;dernierDomaine=f.domaine
            el('recherches').hidden=true
            const index=new Map(v.noeuds.map(m=>[m.source,m]))
            const parents=new Set(v.noeuds.map(m=>m.parent))
            // Le pointeur de la source est conservé même s'il a des descendants.
            // Chaque feuille qui en diverge reste consultable comme variante.
            const feuilles=[v.courant,...v.noeuds.filter(m=>!m.actif&&!parents.has(m.source)).map(m=>m.source)]
            // Construire à la demande les chemins affichés pour ne pas
            // dupliquer les longs préfixes communs aux réponses alternatives.
            function cheminDe(fin:string){
                const chemin:MessageFil[]=[]
                let m=index.get(fin)
                while(m){
                    if(m.parties.length||m.pieces.length)chemin.push(m)
                    m=m.parent?index.get(m.parent):undefined
                }
                return chemin.reverse()
            }
            const branche=cible?feuilles.findIndex(fin=>cheminDe(fin).some(m=>m.uid===cible)):0
            function afficher(j:number,debut:number,repere=false){
                const ms=cheminDe(feuilles[j]!)
                vue('fil',f.titre,date(f.date))
                action(navigation,requete?'Résultats':f.domaine,()=>{
                    el('recherches').hidden=!requete;resultats()
                }).setAttribute('translate',requete?'yes':'no')
                const details=ajout(liste,'details')
                ajout(details,'summary',f.domaine+' · '+(f.partiel?'Partiel':'Indexé')+' · Source')
                ajout(details,'p','ChatGPT · '+v.origine+' · Texte indexé. Intégrité de la copie vérifiée à l’ouverture. Pièces disponibles en consultation locale. Les autres restent référencées. Accès distant non vérifié.')
                const lien=ajout(details,'input') as HTMLInputElement
                lien.readOnly=true;lien.value='https://chatgpt.com/c/'+v.source
                lien.setAttribute('aria-label','Lien d’origine à copier');lien.onclick=()=>lien.select()
                const barre=ajout(liste,'nav');barre.className='chemin'
                if(parents.has(v.courant))ajout(liste,'p','La branche courante s’arrête au repère de la source. Les suites sont visibles dans les variantes.').className='datation'
                if(feuilles.length>1){
                    const choix=ajout(barre,'select') as HTMLSelectElement
                    choix.setAttribute('aria-label','Branche de la conversation')
                    feuilles.forEach((_,k)=>ajout(choix,'option',k?'Variante '+k:'Branche courante'))
                    choix.selectedIndex=j
                    choix.onchange=()=>afficher(choix.selectedIndex,0)
                }
                if(f.cibles.length){
                    if(i)action(barre,'Passage précédent',()=>lecture(f,i-1))
                    action(barre,'Passage '+(i+1)+' sur '+f.cibles.length,()=>lecture(f,i))
                    if(i+1<f.cibles.length)action(barre,'Passage suivant',()=>lecture(f,i+1))
                }
                let ancre:HTMLElement|undefined
                const pas=8
                const aller=(n:number)=>afficher(j,n)
                pagination(liste,debut,ms.length,pas,aller)
                for(const m of ms.slice(debut,debut+pas)){
                    const a=ajout(liste,'section');a.className='messageFil'
                    ajout(a,'h2',(m.role==='user'?'Question':'Réponse')+(m.date?' · '+date(m.date):'')+(!m.actif?' · Variante':''))
                    const corps=ajout(a,'p'),s=m.parties.join('\n')
                    corps.setAttribute('translate','no')
                    if(m.uid===cible&&m.position!==undefined){
                        corps.textContent=s.slice(0,m.position)
                        ancre=ajout(corps,'mark',s.slice(m.position,m.position+(m.longueur??1)))
                        corps.append(s.slice(m.position+(m.longueur??1)))
                    }else corps.textContent=s
                    m.pieces.forEach((nom,k)=>piece(a,f.id,m,nom,k))
                }
                pagination(liste,debut,ms.length,pas,aller)
                if(repere&&ancre)ancre.scrollIntoView({block:'center'})
                ajusterPied()
            }
            const n=cheminDe(feuilles[branche]!).findIndex(m=>m.uid===cible)
            afficher(branche,n<0?0:8*Math.floor(n/8),true)
        })
    }
    function chercher(){
        fermerPiece?.();fermer(false);tour++
        if(!el('ouverture').hidden)afficherAccueil(true)
        el('recherches').hidden=false;ecran.scrollTop=0;champ.focus()
    }
    el('chercher').onclick=chercher
    el('finRecherche').onclick=retour
    champ.oninput=()=>{
        requete=champ.value.trim();numero=0
        if(requete)resultats()
        else{tour++;vue('saisie','Recherche','Tous les domaines');txt('portee','Recherche dans les titres et les messages.')}
    }
    el('couverture').onclick=()=>{sommaire();afficherAccueil(false)}
    el('details').onclick=sommaire;el('actualiser').onclick=themes
    clavierEchanges=(e,t,champActif)=>{
        if(t==='escape'&&!(e.target instanceof HTMLSelectElement)){
            e.preventDefault()
            if(fermerPiece){fermerPiece();return true}
            if(!el('recherches').hidden)retour()
            else if(niveauVue==='fil'){el('recherches').hidden=!requete;resultats()}
            else if(niveauVue==='liste')themes()
            else if(niveauVue!=='sommaire')sommaire()
            else afficherAccueil(false)
            return true
        }
        if(!champActif&&t==='/'){e.preventDefault();chercher();return true}
        if(!champActif&&t==='m'&&el('ouverture').hidden){e.preventDefault();sommaire();return true}
        return /^[123]$/.test(t)
    }
    sommaire()
}
