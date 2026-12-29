from pathlib import Path
import base64, json, html, hashlib
import sys

# Entrée réservée à la sortie de l’exemple Rust fictif fourni avec les sources.
d=Path(__file__).resolve().parent
ui=d.parent/'ui'
destination=Path(sys.argv[1])
donnees=(d/'fiche.json').read_bytes()
f=json.loads(donnees)
r=json.load(sys.stdin)
assert hashlib.sha256(donnees).hexdigest()==r['empreinte_source']
# L’identifiant aléatoire du reçu n’est pas utile pour la comparaison.
p=r['paquet'].copy()
del p['envoi']
x=p['extraits'][0]
b=r['bilan_simule']
assert all(type(b[k]) is int for k in ('manques_attendus','manques_signales'))
assert all(type(x[k]) is int for k in ('references_citees','elements_absents'))
assert b['ecart'] and r['doublon_ignore'] and r['restauration_identique'] and r['rejeu_refuse']
fonts=''
for fichier,nom in [('LibreBaskerville-normal','Libre'),('SourceSans3-normal','Source')]:
    fonts+="@font-face{font-family:"+nom+";src:url(data:font/woff2;base64,"+base64.b64encode((ui/'polices'/(fichier+'.woff2')).read_bytes()).decode()+") format('woff2')}\n"
licences='\n'.join((ui/'polices'/(n+'-OFL.txt')).read_text() for n in ('librebaskerville','sourcesans3')).replace('--','—')
logo=(ui/'signes/CAP-Palier.svg').read_text().replace('#000000','currentColor')
ech=html.escape
manques=''.join('<li>'+ech(i)+'</li>' for i in f['pieces_absentes'])
options=[('entree','1. Import'),('passage','2. Passation'),('retour','3. Reçu')]
onglets=''.join(f'<label><input id="{k}" type="radio" name="vue" {"checked" if k=="entree" else ""}><span>{n}</span></label>' for k,n in options)
css=''.join('body:has(#'+k+':checked) #v-'+k+'{display:block}' for k,n in options)
page="""<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="referrer" content="no-referrer"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; font-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><title>CAP · Poursuivre avec…</title><style>"""+fonts+css+"""
*{box-sizing:border-box}body{--paper:#fff;--ink:#000;--soft:#565656;--line:#ccc;--panel:#f6f6f3;--ok:#006254;--att:#9b400e;font:18px/1.48 Source,sans-serif;background:var(--paper);color:var(--ink);margin:auto;width:min(94%,880px);padding:0 12px 40px;overflow-wrap:anywhere}
body:has(#nuit:checked){--paper:#000;--ink:#fff;--line:#444;--soft:#bbb;--panel:#151515;--ok:#8debd6;--att:#ffb985}
header,footer,.tab,.ligne{display:flex;align-items:center}header{position:sticky;top:0;background:var(--paper);padding:14px 0;gap:17px;border-bottom:1px solid;z-index:1}svg{width:82px;height:auto}header span,small,footer,.info,.note{color:var(--soft)}header span,footer,.note{font-size:16px}label{cursor:pointer;position:relative}input{opacity:0;position:absolute;inset:0;width:100%;height:100%;cursor:pointer;margin:0}label:focus-within{outline:2px solid;outline-offset:3px}.mode{display:grid;place-items:center;margin-left:auto;width:44px;height:44px}.mode i{width:23px;height:23px;border:1.75px solid;border-radius:50%;background:linear-gradient(to right,var(--ink) 50%,var(--paper) 50%)}
h1,h2,.num{font-family:Libre,Georgia,serif;font-weight:400;line-height:1.3}h1{font-size:clamp(28px,5vw,43px);margin:7px 0 24px}h2{font-size:clamp(21px,3vw,27px);margin:28px 0 14px}.info{margin:32px 0 0;font-size:13px;font-weight:650;letter-spacing:1.6px;text-transform:uppercase}.tab{border-bottom:1px solid var(--line);gap:clamp(10px,4vw,36px)}.tab span{display:block;padding:10px 0;border-bottom:3px solid transparent;color:var(--soft)}.tab input:checked+span{font-weight:650;border-color:currentColor;color:var(--ink)}section{display:none}article{padding:18px 22px;background:var(--panel)}article p:first-child{margin-top:0}article p:last-child{margin-bottom:0}p{margin:10px 0 18px}.ligne{gap:20px;align-items:stretch;margin-bottom:24px}.stat{flex:1;padding:12px 0;border-bottom:1px solid var(--line)}.num{font-size:38px;display:block;margin-bottom:6px}.ok{color:var(--ok)}.att{color:var(--att)}summary{cursor:pointer;font-weight:600;padding:14px 0}details{margin-top:18px;border-top:1px solid var(--line)}pre{font:13px/1.6 monospace;white-space:pre-wrap;overflow-wrap:anywhere}footer{margin-top:32px;padding-top:16px;border-top:1px solid;justify-content:space-between;gap:10px}li{margin:4px 0}ul{padding-left:22px}
@media(max-width:550px){body{font-size:16px;padding:0 6px 26px}.info{margin-top:24px;font-size:11px}svg{width:64px}header{padding:6px 0;gap:12px}header span,footer,.note{font-size:14px}.tab{justify-content:space-between;gap:4px}.tab span{font-size:14px;padding:13px 0}.num{font-size:30px}.stat{font-size:14px}.ligne{gap:10px}article{padding:12px 14px}h2{margin-top:22px}}
a{color:inherit;text-underline-offset:.2em}.logo{display:flex}footer{flex-wrap:wrap}footer a{padding:.75rem 0}main{overflow-wrap:anywhere}pre{white-space:pre-wrap;overflow-wrap:anywhere}.tab{flex-wrap:wrap}</style></head>"""+f"""<body><header><a class="logo" href="index.html" aria-label="CAP · Accueil">{logo}</a><span>Poursuivre avec…</span><label class="mode"><input type="checkbox" id="nuit" aria-label="Mode sombre"><i></i></label></header>
<main><p class="info">Mission fictive · Relecture documentaire</p><h1>Atlas des littoraux</h1>
<div role="group" aria-label="Étapes de la passation" class="tab">{onglets}</div>
<section id="v-entree"><h2>Fiche attribuée à {ech(f['auteur_declare']['nom'])}</h2><p>{ech(f['resultat'])}</p>
<article><b>Éléments absents</b><ul>{manques}</ul><p class="note">La notice est citée. Son contenu n’accompagne pas la réponse.</p></article>
<details><summary>Vérifier la provenance</summary>Nom déclaré · {ech(f['auteur_declare']['nom'])}<br>Application déclarée · Grok Bot · Modèle inconnu<br>Origine de réception · Collage manuel<br>Deux imports identiques · Une seule contribution</details></section>
<section id="v-passage"><h2>Poursuivre avec Claude</h2><p>Une seule contribution a été sélectionnée. L’extrait contient le résultat et la suite proposée.</p>
<article><p>{ech(x['resultat'])}</p><p><b>Prochaine action</b><br>{ech(x['suite_proposee'])}</p></article>
<p class="note">{x['references_citees']} référence citée · {x['elements_absents']} éléments absents · Aucun document joint</p>
<details><summary>Voir le paquet fictif sans son identifiant</summary><pre>{ech(json.dumps(p,indent=2,ensure_ascii=False))}</pre></details></section>
<section id="v-retour"><h2>Un manque reste à clarifier</h2>
<div class="ligne"><div class="stat"><span class="num">{b['manques_attendus']}</span>Manques au départ</div><div class="stat"><span class="num">{b['manques_signales']}</span>Manques signalés</div><div class="stat att"><span class="num">{b['manques_attendus']-b['manques_signales']}</span>Écart à vérifier</div></div>
<article><b>Avant de poursuivre</b><p>Le reçu simulé ne précise pas quel élément a été omis. Vérifier avec Claude la liste des trois éléments absents avant de conclure sur le nom du cap.</p></article>
<details><summary>Contrôles du reçu et de la restauration</summary><p class="ok">Copie restaurée à l’identique. Deuxième utilisation du reçu refusée.</p><p>La réception ne prouve pas la lecture. Aucun document n’a été envoyé. Le destinataire et son retour sont fictifs.</p></details>
</section></main><footer><span>Aucun envoi</span><a href="mobile.html">Essai mobile →</a></footer><!--{licences}--></body></html>"""
with destination.open('x',encoding='utf-8') as h:h.write(page)
