"""Banc local sur copies en lecture seule. Mac arm64, compte de confiance."""
import argparse
import ctypes
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import shutil
import sqlite3
import stat
import statistics
import struct
import subprocess as sp
import tempfile
import time

MIO = 1024**2
ICI = Path(__file__).resolve().parent
SIGNAL = """
if (!window.sonde && x.bilan?.restauration && !x.continuite &&
    x.revision===3 && x.recu && x.dossier?.mission==='demo') {
    window.sonde=true;
    const top=()=>window.capHote ? window.capHote.envoyer(['v1','lire']) :
        window.webkit.messageHandlers.cap.postMessage(['v1','lire']);
    void document.body.offsetHeight;
    queueMicrotask(async()=>{
        await document.fonts.ready;
        void document.body.offsetHeight;
        // Les marqueurs reçoivent une réponse privée, non rendue par afficher.
        const etat=()=>[document.body.innerText, document.getElementById('alerte')?.textContent].join('|');
        const avant=etat();
        await top();
        setTimeout(()=>{
            if (avant===etat() && !avant.includes('État non vérifiable')) top();
        },1500);
    });
}
"""


def exiger(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(p):
    with os.fdopen(os.open(p,os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK),'rb') as f:
        exiger(stat.S_ISREG(os.fstat(f.fileno()).st_mode), 'Fichier ordinaire requis')
        h=hashlib.sha256()
        for bloc in iter(lambda:f.read(MIO),b''):
            h.update(bloc)
        return h.hexdigest()


def signer(app):
    sp.run(['codesign', '--verify', '--deep', '--strict', app], check=True)


def instrumenter(app, dest, sonde):
    copie = dest/'Cap.app'
    shutil.copytree(app, copie, copy_function=shutil.copyfile)
    for f in (copie/'Contents/MacOS').iterdir():
        f.chmod(0o700)
    doc = copie/'Contents/Resources/index.html'
    html = doc.read_text()
    ancre = 'afficher(x);'
    exiger(html.count(ancre) == 1, 'Point de mesure absent ou ambigu')
    doc.write_text(html.replace(ancre, ancre + SIGNAL))
    relais = copie/'Contents/MacOS/cap-relais'
    original = relais.with_name('relais-temoin')
    relais.rename(original)
    shutil.copyfile(sonde, relais)
    relais.chmod(0o700)
    sp.run(['codesign','--force','--sign','-',copie], check=True, stderr=sp.PIPE)
    signer(copie)
    return relais.with_name('Cap'), original


def fenetre(programme, env, trace, mesurer):
    binaire, relais = programme
    horloge = (ctypes.c_uint64 * 5)()
    exiger(mesurer(os.getpid(), horloge) == 0, 'Horloge indisponible')
    e = dict(env, CAP_SONDE_TRACE=str(trace), CAP_SONDE_RELAIS=str(relais))
    with sp.Popen([binaire], env=e, stdout=sp.DEVNULL, stderr=sp.DEVNULL) as p:
        try:
            fin = time.monotonic()+9
            def attendre(taille):
                while not trace.exists() or trace.stat().st_size < taille:
                    if p.poll() is not None or time.monotonic() > fin:
                        raise RuntimeError(f'{trace.name} · marqueurs incomplets {trace.stat().st_size if trace.exists() else 0}, code {p.poll()}')
                    time.sleep(.025)
            attendre(80)
            # Mesure externe entre marqueurs, après stabilisation du premier.
            repos=[]
            for duree in (.25,1.0):
                time.sleep(duree)
                point=(ctypes.c_uint64*5)()
                exiger(mesurer(p.pid,point)==0,'Processus indisponible')
                repos.append(point)
            debut,fin_repos=repos
            attendre(120)
            a,b,c = struct.iter_unpack('=5Q',trace.read_bytes())
            exiger(horloge[0]<a[0]<b[0]<debut[0]<fin_repos[0]<c[0] and c[0]-b[0]>=1_450_000_000,
                   'Chronologie ou lecture inattendue')
            return dict(premier_appel_ms=(a[0]-horloge[0])/1e6,
                        pret_ms=(b[0]-horloge[0])/1e6,
                        cpu_hote_ms=b[1]/1e6, cpu_enfants_ms=b[4]/1e6,
                        rss_mio=b[2]/MIO, empreinte_mio=b[3]/MIO,
                        cpu_repos_pct=100*(fin_repos[1]-debut[1])/(fin_repos[0]-debut[0]),
                        repos_ms=(fin_repos[0]-debut[0])/1e6)
        finally:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(timeout=3)
                except sp.TimeoutExpired:
                    p.kill()
                    p.wait()


def appel(exe, args, env):
    with tempfile.TemporaryFile() as f:
        debut = time.monotonic_ns()
        with sp.Popen([exe,'v1',*args], env=env, stdout=f, stderr=sp.DEVNULL) as p:
            _,code,stat = os.wait4(p.pid,0)
            p.returncode = os.waitstatus_to_exitcode(code)
        ms = (time.monotonic_ns()-debut)/1e6
        exiger(p.returncode == 0, 'Échec de ' + exe.name)
        f.seek(0)
        data = json.load(f)
    return data,dict(temps_ms=ms,cpu_ms=1000*(stat.ru_utime+stat.ru_stime),
                     pic_mio=stat.ru_maxrss/MIO,entrees=stat.ru_inblock,sorties=stat.ru_oublock)


def permutations(n):
    # Ordres alternés et équilibrés pour deux ou trois programmes.
    return list(itertools.permutations(range(n)))


def synthese(liste):
    resultat = {}
    for ligne in liste:
        if ligne['tour'] < 0:
            continue
        colonnes = resultat.setdefault(ligne['cas'],{}).setdefault(ligne['version'],{})
        for k,v in ligne['valeurs'].items():
            colonnes.setdefault(k,[]).append(v)
    for versions in resultat.values():
        for mesures in versions.values():
            for k,valeurs in mesures.items():
                valeurs.sort()
                n = len(valeurs)
                mesures[k] = dict(n=n,mediane=statistics.median(valeurs),
                                  p95=valeurs[(95*n+99)//100-1] if n>=20 else None,min=valeurs[0],max=valeurs[-1])
    return resultat


def preparer(t, apps, copie, reference, graphique):
    exiger(sha(copie)==reference, 'Copie non conforme')
    maison=t/'compte'
    parent=maison/'Library/Application Support'
    parent.mkdir(parents=True)
    env=dict(PATH='/usr/bin:/bin:/usr/sbin:/sbin',HOME=str(maison),CFFIXED_USER_HOME=str(maison),
             TMPDIR=str(t),LANG='fr_FR.UTF-8')
    binaires=[p/'Contents/MacOS' for p in apps]
    for app in apps:
        signer(app)
    exe=binaires[-1]/'cap-secours'
    exiger(appel(exe,['bilan'],env)[0]['effet']=='incertain','Dossier non isolé')
    v,_=appel(exe,['restaurer',copie,reference],env)
    exiger(v['restauration'] and not v['relance'] and v['revision']==3,'Copie non restreinte')
    exiger((parent/'Cap/demo/lecture-seule').read_text()==reference,'Répertoire de test inattendu')
    instruments=[]
    mesurer=None
    if graphique:
        source=ICI/'sonde.c'
        for dest,options in [('sonde',[]),('usage.dylib',['-DBIBLIOTHEQUE','-dynamiclib'])]:
            sp.run(['clang','-O2','-Wall','-Werror',*options,source,'-o',t/dest],check=True)
        mesurer=ctypes.CDLL(str(t/'usage.dylib')).mesurer
        mesurer.argtypes=[ctypes.c_int,ctypes.POINTER(ctypes.c_uint64)]
        # Étalonner les unités sur ce processeur avant de comparer les hôtes.
        a,b=(ctypes.c_uint64*5)(),(ctypes.c_uint64*5)()
        exiger(mesurer(os.getpid(),a)==0, 'Étalonnage impossible')
        t0=time.process_time_ns()
        while time.process_time_ns()-t0<60_000_000:
            sum(range(1000))
        exiger(mesurer(os.getpid(),b)==0, 'Étalonnage impossible')
        ratio=(b[1]-a[1])/(time.process_time_ns()-t0)
        exiger(.97<ratio<1.03, 'Unité de temps processeur invalide')
        for i,app in enumerate(apps):
            instruments.append(instrumenter(app,t/str(i),t/'sonde'))
    racines,comptes=[],[]
    for i in range(len(apps)):
        lieu=t/f'compte-{i}'
        shutil.copytree(maison,lieu)
        racines.append(lieu/'Library/Application Support/Cap')
        comptes.append(dict(env,HOME=str(lieu),CFFIXED_USER_HOME=str(lieu)))
    return racines,comptes,binaires,instruments,mesurer


def serie(t, apps, noms, args):
    racines,comptes,binaires,instruments,mesurer=preparer(t,apps,args.copie,args.sha,args.fenetres)
    lignes=[]
    ordres=permutations(len(noms))
    def cas(nom, nombre, fonction):
        if not nombre:
            return
        for tour in range(-1,nombre):
            ordre=ordres[(tour+args.decalage)%len(ordres)]
            for position,i in enumerate(ordre):
                valeurs=fonction(i,tour)
                lignes.append(dict(cas=nom,tour=tour,position=position,version=noms[i],valeurs=valeurs))
    def fen(i,tour):
        return fenetre(instruments[i],comptes[i],t/f'trace-{i}-{tour}',mesurer)
    bases=[root/'demo/missions.sqlite' for root in racines]
    origine=sha(bases[0])
    exiger(all(sha(x)==origine for x in bases),'Bases initiales différentes')
    cas('fenetre',args.fenetres,fen)
    temoin={}
    def lire(i,tour):
        v,x=appel(binaires[i]/'cap-relais',['lire'],comptes[i])
        v.pop('contact',None)
        exiger(v['revision']==3 and not v['continuite'] and v['bilan']['restauration']
               and not v['bilan']['relance'] and v['operations']['observations']==n, 'Réponse de lecture incorrecte')
        exiger(v==temoin.setdefault(n,v),'Écart fonctionnel entre applications')
        return x
    def verrou(i,tour):
        v,x=appel(binaires[i]/'cap-relais',['lire'],comptes[i])
        exiger(v['vueIndisponible'] and v['bilan']['effet']=='incertain' and not v['bilan']['relance'],
               'Réponse inattendue sous verrou')
        return x
    def essai(i,tour):
        v,x=appel(binaires[i]/'cap-secours',['tester',args.copie,args.sha],comptes[i])
        exiger(v['sha256']==args.sha and v['bilan']['restauration'] and not v['destinationLibre'],
               'Test de secours non concordant')
        return x
    if args.lectures:
        cas('secours',max(1,args.lectures//4),essai)
        connexions=[]
        try:
            for db in bases:
                c=sqlite3.connect(db)
                connexions.append(c)
                c.execute('BEGIN EXCLUSIVE')
            cas('verrou',args.verrous,verrou)
        finally:
            for c in connexions:
                c.close()
        for n in (0,128,2048):
            for root in racines:
                if not n:
                    break
                registre=root/'Operations'
                registre.mkdir(mode=0o700,exist_ok=True)
                for k in range(1 if n==128 else 129,n+1):
                    donnee=dict(id=dict(mission='essai',generation=1,operation=str(k),
                                         tentative='1',destination='locale'),
                                inventaire='a'*64,precedent=None,observation=dict(type='intention'))
                    with (registre/f'{k:06}.json').open('x') as f:
                        json.dump(donnee,f,separators=(',',':'))
            cas('lecture_'+str(n),args.lectures,lire)
    exiger(all(sha(db)==origine for db in bases) and sha(args.copie)==args.sha,'Copie modifiée')
    return lignes


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app',nargs=2,action='append',required=True,metavar=('NOM','CHEMIN'))
    parser.add_argument('--copie',type=Path,required=True)
    parser.add_argument('--sha',required=True)
    parser.add_argument('--fenetres',type=int,default=0)
    parser.add_argument('--lectures',type=int,default=24)
    parser.add_argument('--verrous',type=int,default=2)
    parser.add_argument('--decalage',type=int,default=0)
    args=parser.parse_args()
    os.umask(0o077)
    noms=[n for n,_ in args.app]
    apps=[Path(p).resolve() for _,p in args.app]
    exiger(platform.system()=='Darwin' and platform.machine()=='arm64','Mac arm64 requis')
    exiger(len(set(noms))==len(noms) and 1<=len(noms)<=3,'Une à trois variantes identifiées')
    exiger(all(0<=n<=120 for n in (args.fenetres,args.lectures,args.verrous)),'Nombre de tours hors limites')
    args.copie=args.copie.absolute()
    with tempfile.TemporaryDirectory() as d:
        lignes=serie(Path(d).resolve(),apps,noms,args)
    print(json.dumps(dict(systeme=platform.mac_ver()[0],coeurs=os.cpu_count(),copie=args.sha,
        programmes={n:{f.name:sha(f) for f in (p/'Contents/MacOS').iterdir()} for n,p in zip(noms,apps)},
        resultats=synthese(lignes),brut=lignes),ensure_ascii=False))


if __name__=='__main__':
    main()
