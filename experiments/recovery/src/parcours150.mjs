export async function parcours(io) {
  // Le scénario contrôle chaque réponse. Seule la base du pilote décide de la prochaine opération.
  function decode(s) {
    if(typeof s!=='string' || !/^[a-zA-Z0-9_-]{1,12000}$/.test(s)) throw Error('forme')
    const alphabet='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_'
    let bits=0,n=0,raw=''
    for(const c of s) {
      n=(n<<6)|alphabet.indexOf(c)
      bits+=6
      if(bits>=8) {bits-=8;raw+=String.fromCharCode((n>>bits)&255)}
    }
    if(bits===6 || (n&((1<<bits)-1))) throw Error('codage')
    const x=JSON.parse(raw)
    if(!Array.isArray(x) || JSON.stringify(x)!==raw) throw Error('forme')
    return x
  }
  const eq=(x,y)=>{if(JSON.stringify(x)!==JSON.stringify(y)) throw Error('écart de scénario '+JSON.stringify(y))}
  const history=[]
  const record=(...x)=>{history.push(x);io.note(x)}
  const local=async (...args)=>decode(await io.mac(...args))
  await io.mac('preparer','',74)
  record('arret',74)
  const state=[['F','pret'],['H','pret'],['G','pret'],['I','pret']]
  eq(await local('etat'),state)
  async function step(index,id,mode,interrupt=0) {
    const [kind,key,packet]=await local('suite')
    eq([kind,key],[mode,id])
    if(kind==='agir') state[index][1]='incertain'
    eq(await local('etat'),state)
    record('appel',kind,id)
    const result=await io.cloud(kind,id,packet)
    if(interrupt===73) eq(result,'ARRET73')
    else if(interrupt===76) await io.mac('chute',result,76)
    else {
      const present=id==='F'||id==='G'
      const expected=mode==='agir'?'valide':'lu'
      eq(await local('retour',result),[expected,id,present])
      state[index][1]=present?'clos':'bloque'
    }
    if(interrupt) record('arret',interrupt)
    eq(await local('etat'),state)
    record('etat',id,state[index][1])
  }
  await step(0,'F','agir')
  await step(1,'H','agir',73)
  await step(1,'H','lire')
  await step(2,'G','agir',76)
  await step(2,'G','lire')
  await io.mac('suite','',75)
  record('arret',75)
  state[3][1]='incertain'
  eq(await local('etat'),state)
  await step(3,'I','lire')
  eq(await local('suite'),['fin'])
  eq(await local('etat'),[['F','clos'],['H','bloque'],['G','clos'],['I','bloque']])
  return history
}
