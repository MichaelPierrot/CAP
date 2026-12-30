// Affichage seul. Les deux valeurs sont fournies par le moteur, jamais déduites l'une de l'autre.
const constat = new Map([
  ['confirmé',['Confirmé','Confirmed']], ['incertain',['Incertain','Uncertain']],
  ['contradictoire',['Contradictoire','Contradictory']]
])
const action = new Map([
  ['consulter',['Consulter','View']], ['vérifier',['Vérifier','Verify']], ['bloquer',['Bloquer','Block']]
])
export function suivi({constat:c,action:a,source},lang) {
  if(typeof source!=='string') throw TypeError('source')
  if(!['fr','en'].includes(lang)) throw RangeError('lang')
  const en=lang==='en'
  function nom(d,v) {
    if(d.has(v)) return d.get(v)[+en]
    return (en?'Unknown':'Inconnu')+(typeof v==='string' && v?' ('+v+')':'')
  }
  return {constat:(en?'Finding: ':'Constat : ')+nom(constat,c),
    action:(en?'Action: ':'Action : ')+nom(action,a),source}
}
export function afficher(champs,etat,lang) {
  for(const [k,v] of Object.entries(suivi(etat,lang))) champs[k].textContent=v
}
