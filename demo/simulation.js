// Adaptateur autonome de démonstration. Les données restent en mémoire le temps de l’essai.
;(()=>{
    'use strict'
    const cas=[
        ['Mer','Un phare dans la brume','À quelle heure dessiner le phare ?','À huit heures, la brume laisse deviner la lanterne et la jetée. Un crayon tendre suffit pour les reflets.','Et pour la couleur ?','Garder le phare blanc et réserver le bleu aux ombres.','Depuis la dune, le phare se détache sur le ciel. Essayer une silhouette à l’encre.'],
        ['Sciences','Une nuit sous les étoiles','Comment préparer la soirée de la classe ?','Observer la Lune depuis la cour. Prévoir une carte du ciel et une lampe rouge.','Quel repère choisir au retour ?','La lumière du phare est le repère du groupe près de la jetée.'],
        ['Architecture','Dessiner la passerelle','Comment faire passer les vélos et les promeneurs ?','Une passerelle en bois reliera les deux berges. Le croquis distingue la piste et le chemin.'],
        ['Jardin','Le calendrier des semis','Quel est le premier geste du printemps ?','Noter les dates de semis et les premières feuilles dans le carnet du jardin.'],
        ['Voyage','Le sentier des douaniers','Où faire une pause pendant la marche ?','Après la deuxième crique, un vieux phare donne sur une plage abritée du vent.'],
        ['Métiers','Un atelier de reliure','Comment préparer la couverture du carnet ?','Choisir une toile de lin, puis mesurer le dos du carnet avant la découpe.'],
        ['Énergie','La toiture de la médiathèque','Comment raconter la production d’énergie aux lecteurs ?','Comparer une journée de pluie et une journée de soleil sur le même graphique.'],
        ['Musique','Rencontre avec une luthière','Quelle question ouvrirait le reportage ?','Demander quel son produit le bois brut avant de devenir un instrument.'],
        ['Photographie','Reflets de pluie','Comment rendre une rue après la pluie ?','Cadrer les reflets au ras du sol et garder un bord de trottoir comme ligne de fuite.'],
        ['Mer','Les carnets de la jetée','Que faut-il emporter pour cette sortie ?','Un carnet, des jumelles et une gourde. Attendre le départ des bateaux pour dessiner.',
            'Traduis en français.\n\nLa marea sube al amanecer.','La marée monte à l’aube.',
            'Traduis en français.\n\nThe boats return at dusk.','Les bateaux rentrent au crépuscule.'],
        ['Sciences','Le ciel de décembre','Quelles observations mettre sur la carte ?','Tracer la position des étoiles observées à la même heure trois soirs de suite.'],
        ['Jardin','Un coin pour les pollinisateurs','Où placer les fleurs ?','Près du muret, dans le coin du jardin où le soleil arrive dès le matin.']
    ]
    const fils=cas.map(([domaine,titre,...textes],i)=>{
        const id='exemple-'+i, date=Date.UTC(2026,5,21-i,12)/1000
        const noeuds=textes.map((texte,j)=>{
            const variante=i===0&&j===4
            const n={uid:'m'+j,source:'m'+j,parent:j?'m'+(variante?0:j-1):null,
                actif:!variante,parties:[texte],pieces:[],date:date+j*60,role:variante||j%2?'assistant':'user'}
            if(i===0&&j===0){n.pieces=['Carnet.txt'];n.acces=[{position:0,genre:'texte',pages:0}]}
            return n
        })
        return {id,domaine,titre,date,partiel:false,source:id,origine:'Exemple fictif',noeuds,
            courant:noeuds.filter(n=>n.actif).at(-1).uid}
    })
    const normaliser=s=>s.toLowerCase().normalize('NFD').replace(/\p{M}/gu,'').replaceAll('œ','oe')
    const mots=s=>Array.from(s.matchAll(/[\p{L}\p{N}]+/gu),m=>({mot:normaliser(m[0]),position:m.index,longueur:m[0].length}))
    const termes=s=>mots(s).map(m=>m.mot)
    function reponse([canal,op,a,b,c]){
        if(canal!=='echanges')throw Error()
        if(op==='bilan')return {date:Date.now(),total:fils.length,partiels:fils.filter(f=>f.partiel).length,retraits:0}
        if(op==='domaines')return [...new Set(fils.map(f=>f.domaine))].map(d=>[d,fils.filter(f=>f.domaine===d).length])
        if(op==='liste'){
            const q=termes(b),liste=[]
            for(const f of fils){
                if(a&&f.domaine!==a)continue
                const textes=f.noeuds.map(n=>n.parties[0])
                const toutes=termes([f.titre,...textes].join(' '))
                if(!q.every(t=>toutes.includes(t)))continue
                const occurrences=f.noeuds.filter(n=>termes(n.parties[0]).some(t=>q.includes(t)))
                const exactes=occurrences.filter(n=>q.every(t=>termes(n.parties[0]).includes(t)))
                const cibles=exactes.length?exactes:occurrences
                liste.push({...f,cibles:cibles.map(n=>n.uid),extrait:cibles[0]?.parties[0]??textes[0],
                    repartis:!!q.length&&!exactes.length&&!q.every(t=>termes(f.titre).includes(t))})
            }
            return {total:liste.length,fils:liste.slice(Number(c)*10,Number(c)*10+10)}
        }
        const f=fils.find(x=>x.id===a)
        if(op==='lire'&&f){
            const q=termes(c)
            return {...f,noeuds:f.noeuds.map(n=>{
                const m=mots(n.parties[0]).find(x=>q.includes(x.mot))
                return m&&n.uid===b?{...n,position:m.position,longueur:m.longueur}:n
            })}
        }
        if(op==='ouvrir'&&f===fils[0]&&b==='m0'&&c==='0')return {texte:'Carnet de terrain · Exemple fictif\n\n8 h — Étude au crayon.\n9 h — Reflets sur la jetée.\n10 h — Retour par la dune.'}
        throw Error()
    }
    window.capConfiguration={archive:true,seule:true,echanges:true}
    window.ipc={postMessage:s=>{
        const {id,args}=JSON.parse(s)
        try{window.capRetour(id,true,JSON.stringify(reponse(args)))}catch{window.capRetour(id,false,null)}
    }}
})()
