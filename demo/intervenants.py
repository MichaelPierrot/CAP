from pathlib import Path
import base64,json,html
import sys

# Entrée réservée à la sortie de l’exemple Rust fictif fourni avec les sources.
d=Path(__file__).resolve().parent
ui=d.parent/'ui'
destination=Path(sys.argv[1])
cas=json.load(sys.stdin)
def ech(s):return html.escape(s)
fonts=''
for f,n in [('LibreBaskerville-normal','Libre'),('SourceSans3-normal','Source')]:
    fonts+="@font-face{font-family:"+n+";src:url(data:font/woff2;base64,"+base64.b64encode((ui/'polices'/(f+'.woff2')).read_bytes()).decode()+") format('woff2')}\n"
licences='\n'.join((ui/'polices'/(n+'-OFL.txt')).read_text() for n in ('librebaskerville','sourcesans3')).replace('--','—')
logo=(ui/'signes/CAP-Palier.svg').read_text().replace('#000000','currentColor')
labels={'grok-bot':'Grok Bot','slack':'Slack','claude':'Claude','muse':'Muse','codex':'Codex'}
def ligne(item):
    traces=item['traces']
    f=traces[0]['fiche']
    a=f['auteur_declare']
    provenance=' + '.join(labels[t['fiche']['origine']['application']] for t in traces)
    note='Deux traces reliées' if len(traces)>1 else 'Pièce manquante' if f['pieces_absentes'] else 'Relais affiché · Grok Build' if f['relais_affiches'] else 'Auteur déclaré'
    h='<details><summary><span><strong>'+ech(a['nom'])+'</strong><small>'+ech(a['role'])+'</small></span><span class="result">'+ech(f['resultat'])+'</span><span class="source">'+ech(provenance)+'<small>'+note+'</small></span></summary><div class="detail">'
    if item['preuve']:h+='<p><b>Décision locale</b> · '+ech(item['preuve'])+' · '+ech(item['agent'])+'. Les deux traces restent consultables.</p>'
    for t in traces:
        f=t['fiche'];o=f['origine']
        h+='<div class="ref"><b>'+labels[o['application']]+'</b> · '+ech(o['espace'])+' · '+ech(o['objet'])+' · Version '+str(f['revision'])+'<br>Auteur déclaré · '+ech(a['application']+' ('+a['fournisseur']+')')+'<br>'
        if f['relais_affiches']:h+='Compte affiché · '+ech(f['expediteur_affiche'])+'<br>Envoi affiché · Grok Build sur Slack. Le trajet interne reste à vérifier.<br>'
        h+='Référence · '+ech(', '.join(f['references']))+' · Couverture '+ech(f['couverture'])
        if f['pieces_absentes']:h+='<br>Fichier manquant · '+ech(', '.join(f['pieces_absentes']))
        h+='<br><span class="hash">SHA-256 · '+ech(t['empreinte'])+'</span></div>'
    return h+'</div></details>'
stades=[
('traces','1. Import','5 traces à examiner','Deux messages attribués à Grok Bot ont le même texte. Leur provenance diffère. Un réimport identique des cinq fiches n’a ajouté aucune ligne.'),
('rapprochement','2. Rapprochement','4 contributions · 5 traces','Le reçu fictif 42 relie deux versions précises. Ouvrir la ligne Grok Bot pour comparer la source déclarée et le message livré sur Slack.'),
('reprise','3. Restauration','4 traces autorisées','La source Slack a été retirée avant la restauration. Le registre écarte sa copie et refuse le rapprochement antérieur. La source Grok Bot reste visible.')]
corps=''
onglets=''
for k,n,t,exp in stades:
    onglets+='<label><input id="'+k+'" type="radio" name="vue" '+('checked' if k=='traces' else '')+'><span>'+n+'</span></label>'
    lignes=sorted(cas[k],key=lambda it: (it['traces'][0]['fiche']['auteur_declare']['nom']!='Grok Bot',it['traces'][0]['fiche']['auteur_declare']['nom']))
    corps+='<section id="v-'+k+'"><h2>'+t+'</h2><p class="intro">'+exp+'</p><div class="table">'+''.join(ligne(x) for x in lignes)+'</div></section>'
    fonts+='body:has(#'+k+':checked) #v-'+k+'{display:block}\n'
page="""<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="referrer" content="no-referrer"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; font-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><title>CAP · Atlas des littoraux</title><style>"""+fonts+"""
*{box-sizing:border-box}body{--paper:white;--ink:black;--light:#ddd;--soft:#565656;--shade:#f7f7f5;background:var(--paper);color:var(--ink);font:18px/1.45 Source,sans-serif;margin:0 auto;width:min(94%,950px);padding:0 12px 40px;overflow-wrap:anywhere}
body:has(#nuit:checked){--paper:black;--ink:white;--soft:#bbb;--light:#393939;--shade:#141414;color-scheme:dark}
header,footer,.tab{display:flex;align-items:center}header{position:sticky;top:0;background:var(--paper);padding:14px 0;gap:17px;border-bottom:1px solid;z-index:1}svg{width:82px;height:auto}header span,small,footer,.info,.hash{color:var(--soft)}header span{font-size:16px}label{cursor:pointer;position:relative}input{opacity:0;position:absolute;inset:0;width:100%;height:100%;cursor:pointer;margin:0}label:focus-within{outline:2px solid;outline-offset:3px}.mode{display:grid;place-items:center;margin-left:auto;width:44px;height:44px}.mode i{width:23px;height:23px;border:1.75px solid;border-radius:50%;background:linear-gradient(to right,var(--ink) 50%,var(--paper) 50%)}
h1,h2{font-family:Libre,Georgia,serif;font-weight:400}h1{font-size:clamp(29px,4.7vw,46px);letter-spacing:-.04em;margin:4px 0 25px;line-height:1.25}h2{font-size:23px;letter-spacing:-.02em;margin:28px 0 6px}.info{margin:31px 0 4px;letter-spacing:.13em;text-transform:uppercase;font-size:13px;font-weight:600}.tab{gap:26px;border-bottom:1px solid var(--light);font-size:17px}.tab span{display:block;padding:9px 0 10px;color:var(--soft);border-bottom:3px solid transparent}.tab input:checked+span{color:var(--ink);border-color:currentColor;font-weight:600}section{display:none}.intro{max-width:71ch;margin:0 0 22px}.table{border-top:1px solid}summary{display:grid;grid-template-columns:1fr 2.45fr 1.24fr 20px;align-items:center;gap:20px;min-height:86px;padding:14px 0;cursor:pointer;list-style:none}summary::-webkit-details-marker{display:none}summary::after{content:'+';font-size:25px}details[open] summary::after{content:'−'}summary strong{font:18px Libre,serif}summary small{display:block;font-size:15px;line-height:1.4;margin-top:3px}summary:hover,.detail{background:var(--shade)}details{border-bottom:1px solid var(--light)}.detail{padding:10px 20px}.detail p,.ref{margin:10px 0;font-size:16px}.ref+.ref{border-top:1px solid var(--light);padding-top:12px}.hash{font-size:13px;font-variant-numeric:tabular-nums}footer{margin-top:22px;justify-content:space-between;font-size:15px;gap:10px}
@media(max-width:680px){body{font-size:17px}svg{width:68px}header{padding:6px 0}header span{font-size:14px}.tab{font-size:clamp(12px,3.8vw,16px);gap:0;justify-content:space-between}.tab label span{padding:12px 0}summary{grid-template-columns:1fr 1.35fr 16px;gap:9px}summary .result{grid-row:2;grid-column:1/4}.source{font-size:15px}summary small,footer{font-size:13px}h2{font-size:20px}.info{margin-top:22px}h1{margin-bottom:14px}.detail{padding:5px 12px}}
a{color:inherit;text-underline-offset:.2em}.logo{display:flex}footer{flex-wrap:wrap}footer a{padding:.75rem 0}main{overflow-wrap:anywhere}pre{white-space:pre-wrap;overflow-wrap:anywhere}.tab{flex-wrap:wrap}</style></head><body><header><a class="logo" href="index.html" aria-label="CAP · Accueil">"""+logo+"""</a><span>Intervenants</span><label class="mode"><input type="checkbox" id="nuit" aria-label="Mode sombre"><i></i></label></header><main><p class="info">Mission fictive · 4 intervenants</p><h1>Atlas des littoraux</h1><div class="tab" role="group" aria-label="Étapes de l’essai">"""+onglets+'</div>'+corps+"""</main><footer><span>Données fictives</span><a href="poursuivre.html">Poursuivre avec… →</a></footer><!--"""+licences+"--></body></html>"
with destination.open('x',encoding='utf-8') as h:h.write(page)
