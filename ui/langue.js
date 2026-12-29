// Interface only. The model, user text, control values and host messages stay in their original language.
function installerLangue(libelles,mobile){
    const racine=document.documentElement
    const bouton=document.getElementById('langue')
    if(!bouton || typeof MutationObserver==='undefined')return
    const texte=new WeakMap(), attributs=new WeakMap()
    const label=s=>Object.hasOwn(libelles,s)?libelles[s]:s
    // Dynamic text is accepted only from UI fields. Never scan a message, title, source or input value.
    const fixes=mobile?
        '#rubrique,#etat,#legende,#statut,#accroche,#explication,#suite,#portee,#choix button,#liste small,#question[data-libelle]':
        '#pause,#oui,#essayer,#secours,#cibleArret,#suivi,#contact,#date,#version,#effet,#detailExtrait,#lignesExtrait.suivi .muted,#catalogue>details>summary,#catalogue>details>p,.row .when,#alerteTheme,#alerte,#alerteSuivi,#incident,#intitule,#details,#actualiser,#mode,#aideLocale,#infoLocale,#infoProjet,#aideN,#filtreProjet,#filtreEtat option,#choixEtat,#choixVue,#statut,#erreurSuivi,#etatCopie,#controleLocal,#couvertureLocale,#porteeLocale,#absence,#portee,#nombre,#rubrique:not([translate=no]),#finRecherche,#bibliotheque p,#bibliotheque button,#aPropos dd,#aPropos dt,#aDecider,#arbitrages>p,#conservation button,#validerProjet,#annulerProjet,#modifier,#diagnostic,#recuperer,#aideReprise,#aideContinuite,#libContact,#operation,#bilan,#autorite,#limite,#resumeRegistre,#identite dt,#options button,#lignesExtrait.suivi h2,#lignesExtrait.suivi details summary,#lignesExtrait.suivi button,.choixDecision label,.choixDecision p,.row .state,.row .sr,#autres small,#autres>p,.chemin button:not([translate=no]),.chemin>span,.chemin option:not([translate=no]),.messageFil h2,.messageFil .piece,.apercu button,.apercu .datation,#catalogue .datation:not([translate=no]),[data-libelle]'
    const mois=['janvier','février','mars','avril','mai','juin','juillet','août','septembre','octobre','novembre','décembre']
    const date=s=>s.replace(/^(\d{1,2}) ([a-zéû]+)(\.?)(?= |$)/, (m,j,nom,point)=>{
        const i=mois.findIndex(x=>point?x.startsWith(nom):x===nom)
        if(i<0)return m
        return j+' '+new Date(2024,i,1).toLocaleDateString('en-GB',{month:point?'short':'long'})
    })
    // Only sentence groups built entirely from fixed status messages may use this helper.
    const phrases=s=>s.split(/(?<=\.) (?=[A-ZÉÀ])/).map(label).join(' ')
    function composer(s,e){
        if(Object.hasOwn(libelles,s))return label(s)
        if(e.id==='effet')return s.replace(/ · Cet appareil · génération (\d+) · état (\d+)\. (.+)$/,(_,g,r,c)=>' · This device · generation '+g+' · status '+r+'. '+label(c))
        if(e.id==='cibleArret')return s.replace(/^Cible locale · (.*) · génération (\d+)\. Aucune action sur la copie sélectionnée\.$/s,'Local target · $1 · generation $2. No action on the selected copy.')
        if(e.id==='diagnostic'){
            // The adapter provides the platform name. Only translate the surrounding instruction.
            return s.replace(/^Configuration requise pour ce paquet · (.+)\. Installation indisponible\.$/,'Required configuration for this package · $1. Installation unavailable.')
                .replace(/^Test réussi · (.+) · état (\d+) · reçu et six pièces vérifiés\. (.+)$/,(_,host,rev,tail)=>
                    'Test passed · '+host+' · status '+rev+' · receipt and six items verified. '+
                    tail.replace('Commande incertaine. Ne pas la répéter.',label).replace('Interdiction maintenue.',label)
                        .replace('Installation possible en consultation seule.',label)
                        .replace('Un dossier Cap existe déjà ou le chemin est indisponible. Aucun remplacement.',label))
        }
        if(e.id==='version')return s.replace(/^Mission · révision /,'Mission · revision ')
        if(e.id==='resumeRegistre')return s.replace(/observations · Aucune relance automatique\.$/,label)
        if(e.id==='statut')return s.split(' · ').map(label).join(' · ')
        if(e.id==='bilan')return s.replace(/^(.+) Ne pas relancer l’opération\.$/,(_,b)=>label(b)+' Do not restart the operation.')
        if(e.id==='incident')return s.replace(/^(.+) — (.+) Ne pas relancer l’opération\. (.+)$/,(_,op,b,a)=>op+' — '+label(b)+' Do not restart the operation. '+label(a))
        if(e.id==='alerte')return phrases(s).replace(/^Ordre enregistré à la révision /,'Command recorded at revision ')
        if(e.id==='etatCopie')return phrases(s).replace(' · Fiches ',' · Records ').replace(' · Révisions ',' · Revisions ')
        if(e.id==='suivi')return s.replace(/^(Constat historique du suivi|Fin du suivi vérifiée|Suivi du rapport) ·/,label).replace(/\. (La version 1 est conservée|Fin non vérifiable)\.$/,label)
        if(e.id==='detailExtrait')return s.replace(/^Dernier état connu · /,'Last known status · ').replace(' · Révision ',' · Revision ')
        if(e.id==='date'||e.id==='nombre'||e.matches('.row .when'))s=date(s)
        if(e.matches('#catalogue>details>summary'))return s.replace(/ · (Partiel|Indexé) · Source$/,(_,etat)=>' · '+label(etat)+' · Source')
        if(e.matches('#catalogue>details>p'))return s.replace(/ · Texte indexé\. Intégrité de la copie vérifiée à l’ouverture\. Pièces disponibles en consultation locale\. Les autres restent référencées\. Accès distant non vérifié\.$/,' · Indexed text. Copy integrity verified on opening. Available attachments can be viewed locally. Other items remain listed. Remote access unverified.')
        if(e.matches('#catalogue .datation')&&/^\d{1,2} /.test(s))return date(s).replace(/· (Partiel|Indexé)$/,label)
        if(e.matches('#lignesExtrait.suivi .muted'))return s.replace(/^(Référence locale ·|Version examinée · SHA-256 ·)/,label)
        if(/^\d+ opérations?$/.test(s))return s.replace('opération','operation')
        if(/^\d+ (domaines|dossiers?)$/.test(s))return s.replace(/[^ ]+$/,label)
        if(/^\d+ conversations (dans cette copie|fictives dans cette)/.test(s))return s.replace(/conversations .+$/,label)
        if(/^(?:Passage |Page )?\d+(?:–\d+)? sur \d+$/.test(s))return s.replace(' sur ',' of ')
        if(/^Variante \d+$/.test(s))return s.replace('Variante','Alternative')
        if(/^(Question|Réponse)( · |$)/.test(s))return s.replace(/^(Question|Réponse) · (.*)$/,(_,role,d)=>label(role)+' · '+date(d)).replace(/· Variante$/,'· Alternative')
        if(/^Dernier comptage local le /.test(s))return s.replace('Dernier comptage local le','Last local count on').replace('· Échanges','· Conversations').replace('· Partiels','· Partial').replace('· Retraits','· Removed').replace('. Couverture distante non vérifiée.','. Remote coverage unverified.')
        if(/^(Ouvrir|Fermer|Pièce référencée|À décider) · /.test(s))return s.replace(/^.*? ·/,label)
        if(/^Contrôle local le /.test(s))return s.replace('Contrôle local le','Local check on').replace('Couverture non vérifiée.','Coverage unverified.')
        if(/^(À réexaminer\. )?Réponse valable uniquement pour la révision \d+ de cette fiche\.$/.test(s))return s.replace('À réexaminer. ','Review again. ').replace('Réponse valable uniquement pour la révision','Response valid only for revision').replace('de cette fiche.','of this record.')
        if(/^Ton choix · /.test(s))return 'Your choice · '+label(s.slice('Ton choix · '.length))
        if(mobile&&s.includes(' · ')){
            const at=s.indexOf(' · ')
            return label(s.slice(0,at))+s.slice(at)
        }
        return s
    }
    const attrs=['aria-label','placeholder']
    function traduire(e,initial=false){
        if(!e || e===bouton || e.matches('script,style,pre,code,svg') || e.closest('pre,script,style,svg,[translate=no]'))return
        const en=racine.lang==='en'
        for(const a of attrs){
            const v=e.getAttribute(a)
            if(v===null)continue
            if(!attributs.has(e))attributs.set(e,{})
            const liste=attributs.get(e),avant=liste[a]
            const src=avant?.vu===v?avant.src:v
            const vu=en?label(src):src
            liste[a]={src,vu}
            if(vu!==v)e.setAttribute(a,vu)
        }
        if(e.matches('textarea'))return
        const champ=initial||e.matches(fixes)
        for(const n of e.childNodes){
            if(n.nodeType!==3||!n.data.trim())continue
            const avant=texte.get(n)
            if(!champ&&!avant)continue
            const src=avant?.vu===n.data?avant.src:n.data
            const original=src.trim()
            const vu=en?src.replace(original,()=>composer(original,e)):src
            texte.set(n,{src,vu})
            if(vu!==n.data)n.data=vu
        }
    }
    function parcourir(parent,initial=false){
        traduire(parent,initial)
        for(const e of parent.querySelectorAll('*'))traduire(e,initial)
    }
    function afficher(initial){
        const en=racine.lang==='en'
        bouton.textContent=en?'FR':'EN'
        bouton.lang=en?'fr':'en'
        bouton.title=en?'Passer au français':'Switch to English'
        bouton.setAttribute('aria-label',bouton.title)
        parcourir(document.body,initial)
        traduire(document.querySelector('title'),true)
    }
    for(const o of document.querySelectorAll('#typeEtat option:not([value])'))o.value=o.textContent
    afficher(true)
    const observer=new MutationObserver(changements=>{
        for(const c of changements){
            if(!c.target.isConnected||c.target===bouton)continue
            traduire(c.target)
            for(const e of c.addedNodes)if(e.nodeType===1&&e.isConnected)parcourir(e)
        }
    })
    observer.observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:attrs})
    bouton.onclick=()=>{
        const focus=document.querySelector('mark')||document.getElementById('rubrique')
        const zone=document.getElementById('screen')
        const y=focus?.getBoundingClientRect().top
        racine.lang=racine.lang==='en'?'fr':'en'
        afficher(false)
        if(zone&&focus&&y!==undefined&&y>=0&&y<innerHeight)zone.scrollTop+=focus.getBoundingClientRect().top-y
    }
    document.addEventListener('keydown',e=>{
        if(e.key.toLowerCase()!=='l'||e.isComposing||e.repeat||e.defaultPrevented||e.metaKey||e.altKey||e.ctrlKey||e.shiftKey)return
        if(e.target instanceof Element && (e.target.closest('input,textarea,select,[contenteditable]')||e.target.isContentEditable))return
        e.preventDefault()
        bouton.click()
    })
}
