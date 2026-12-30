// The records describe the fictional exercise. Nothing here issues an order.
import { readFileSync, writeFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
import { suivi } from '../experiments/recovery/src/affichage151.mjs'

const records = [
  ['J', 'jasmin', 'Jasmine', 'confirmé', 'consulter',
    'Résultat reçu', 'Result received',
    'Une réponse identifie le bon ordre et son résultat. La personne qui reprend peut consulter la preuve. Aucune autre action n’est demandée.',
    'The reply identifies the right order and result. The next participant may inspect the evidence. No further action is requested.'],
  ['K', 'kiwi', 'Kiwi', 'incertain', 'bloquer',
    'Départ incertain', 'Delivery uncertain',
    'Le journal mentionne une réservation. L’arrêt a précédé la remise, mais seul le scénario de test le sait. Le nouveau responsable ne peut pas conclure que la voie est libre.',
    'The log shows a reservation. Only the test knows the process stopped before delivery. The next supervisor cannot assume that sending is safe.'],
  ['L', 'lilas', 'Lilac', 'confirmé', 'consulter',
    'Preuve retrouvée', 'Evidence recovered',
    'La destination avait enregistré le résultat avant la coupure. La consultation suivante retrouve la preuve. Renvoyer l’ordre risquerait de répéter le travail.',
    'The destination recorded the result before the interruption. The next query recovers the evidence. Resending could duplicate the work.'],
  ['M', 'menthe', 'Mint', 'confirmé', 'bloquer',
    'Ordre devenu obsolète', 'Order became obsolete',
    'La destination avait reconnu le nouveau responsable avant de traiter l’ancien ordre. Elle l’a écarté. C’est ce refus qui est confirmé. La mission reste bloquée.',
    'The destination recognised the new supervisor before handling the old order. It rejected it. The rejection is confirmed. The task remains blocked.']
]
function page(lang) {
  const en = lang === 'en'
  const t = (fr, eng) => en ? eng : fr
  const rel = t('', '../')
  const other = t('en/', '../') + 'reprise.html'
  const suffix = t('.md', '.en.md')
  const repo = 'https://github.com/MichaelPierrot/CAP/blob/main/'
  const title = t('Après la coupure', 'After the interruption')
  const esc = x => x.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
  const cards = records.map(([id,source,name,constat,action,fr,eng,why,reason]) => {
    const view = suivi({constat,action,source},lang)
    return `<details id="case-${id}"${id==='L'?' open':''}>
<summary><span class="code">${id}</span><span>${t(source[0].toUpperCase()+source.slice(1),name)}</span><span class="finding">${t(fr,eng)}</span></summary>
<div class="evidence"><p>${t(why,reason)}</p>
<ul><li>${esc(view.constat)}</li><li>${esc(view.action)}</li><li>Original · <code lang="fr">${esc(view.source)}</code></li></ul></div>
</details>`
  }).join('\n')
  return `<!doctype html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'none'; base-uri 'none'; form-action 'none'">
<title>${title} · CAP</title>
<link rel="alternate" hreflang="${t('en','fr')}" href="${other}">
<link rel="icon" href="${rel}CAP-Seuil.svg">
<link rel="stylesheet" href="${rel}cap.css?v=2">
<link rel="stylesheet" href="${rel}reprise.css">
</head>
<body>
<header class="top">
<a href="index.html#recovery">${t('Accueil','Home')}</a>
<a class="lockup" aria-label="CAP" href="index.html"><img class="emblem" src="${rel}CAP-Seuil.svg" alt="" width="1000" height="1000"><img class="brand" src="${rel}CAP-Palier.svg" alt="CAP" width="2188" height="1000"></a>
<a href="${other}" lang="${t('en','fr')}">${t('English','Français')}</a>
</header>
<main>
<section class="lead">
<p class="label">CAP-151　/　${t('Expérience sur données fictives','Fictional data experiment')}</p>
<h1>${title}</h1>
<p>${t('Le programme qui suit quatre missions s’arrête trois fois. À chaque reprise, deux candidats se présentent. Un seul prend la suite. Comment savoir ce qui a déjà été fait ?', 'The program tracking four tasks stops three times. Two candidates step forward each time. One takes over. How can we tell what has already happened?')}</p>
</section>
<section class="records" aria-label="${t('Fiches de mission','Task records')}">
<p class="label">${t('Deux résultats confirmés · Deux demandes bloquées','Two confirmed results · Two blocked requests')}</p>
${cards}
<p class="notice">${t('Ouvrez les fiches pour comparer la preuve et l’action permise. Les mots d’origine restent en français. Ces fiches illustrent le résultat du banc. Aucun ordre n’est envoyé.', 'Open the records to compare evidence with the permitted action. Original words stay in French. These records illustrate the experiment. No orders are sent.')}</p>
</section>
<section class="limit">
<h2>${t('Pourquoi Menthe reste un cas ouvert','Why Mint remains an open question')}</h2>
<p>${t('Dans un essai distinct, une autorisation a été retirée puis rétablie à l’identique, sans changer de responsable. L’ancien ordre a alors produit un effet. Compter les résultats ne suffit pas. Il faut aussi savoir quelle décision les a autorisés.', 'In a separate trial, a permission was withdrawn and then granted again without changing supervisors. The old order took effect. Counting results alone cannot tell us which decision authorised them.')}</p>
<p>${t('CAP-152 s’est interrompu le 30 décembre 2026. Aucune correction validée. Le lecteur de démonstration reste en version 0.3.4.', 'CAP-152 was interrupted on 30 December 2026. No fix has been validated. The demo reader remains at version 0.3.4.')}</p>
</section>
</main>
<footer><a href="https://github.com/MichaelPierrot/CAP/tree/cap-151-local">CAP-151</a><a href="${repo}CHANGELOG${suffix}">${t('Journal','Change log')}</a><a href="${repo}MISSION${suffix}">${t('Lire le bilan','Read the report')}</a><a href="${repo}experiments/recovery/README${suffix}#cap-151">${t('Sources et contrôles','Source and checks')}</a><a href="retour.html">${t('Donner un retour','Give feedback')}</a><a href="${repo}LICENSE${suffix}">Licence CAP 1.0</a></footer>
</body>
</html>
`
}

for (const lang of ['fr','en']) {
  const target = new URL('../docs/' + (lang === 'en' ? 'en/' : '') + 'reprise.html',import.meta.url)
  const rendered = page(lang)
  if (process.argv[2] === '--check') assert.equal(readFileSync(target,'utf8'),rendered)
  else writeFileSync(target,rendered)
}
