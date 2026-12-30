"""Orchestration des injections. Chaque processus de supervision redémarre depuis sa base."""
import base64, json, os, re, select, signal, sqlite3, subprocess, sys
from pathlib import Path
os.umask(0o077)
SRC=Path(__file__).resolve().parents[1]/'src'
def decode(v):
    assert re.fullmatch('[a-zA-Z0-9_-]+',v)
    return json.loads(base64.urlsafe_b64decode(v+'==='))
def texte(x):
    return base64.urlsafe_b64encode(json.dumps(x,separators=(',',':'),ensure_ascii=False).encode()).decode().rstrip('=')
def ligne(s):
    return re.fullmatch(r'CAP151 ([a-zA-Z0-9_-]+)\n',s)[1]
def exe(nom,*args):
    return ['node','--no-warnings',str(SRC/(nom+'151.mjs')),*args]
def appel(p,nom,*args,code=0):
    r=subprocess.run(exe(nom,*args),cwd=p,capture_output=True,text=True,timeout=10)
    assert r.returncode==code,(nom,args[0],r.returncode,r.stderr[:120])
    if code:
        assert not r.stdout
        if code==1:assert 'AssertionError' in r.stderr
        return None
    return ligne(r.stdout)
def course(p,g):
    ps=[]
    try:
        for i in range(2):
            ps.append(subprocess.Popen(exe('superviseur','prise',str(g),'course'),cwd=p,
                  stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE))
        for proc in ps:
            assert select.select([proc.stdout],[],[],8)[0] and proc.stdout.readline()==f'PRET {g}\n'.encode()
        assert all(proc.poll() is None for proc in ps)
        for proc in ps:
            proc.stdin.write(b'1')
            proc.stdin.flush()
        sorties=[proc.communicate(timeout=10) for proc in ps]
        assert sorted(proc.returncode for proc in ps)==[0,1]
        ok=next(i for i,s in enumerate(ps) if s.returncode==0)
        assert not sorties[1-ok][0] and 'prise dépassée' in sorties[1-ok][1].decode()
        with (p/'courses.jsonl').open('a') as f:
            print(json.dumps([g,[s.pid for s in ps],ok]),file=f)
        return ligne(sorties[ok][0].decode())
    finally:
        for proc in ps:
            if proc.poll() is None:
                proc.kill()
                proc.wait(timeout=3)
def etat(p):
    return decode(appel(p,'superviseur','etat'))
def controle(p):
    d=sqlite3.connect(p.joinpath('suivi.db').as_uri()+'?mode=ro',uri=True)
    try:
        assert d.execute('pragma integrity_check').fetchall()==[('ok',)]
        g,owner=d.execute('select g,titulaire from meta').fetchone()
        return texte([g,owner]),d.execute('select paquet,preuve from journal order by n').fetchall()
    finally:d.close()
def etape(p,phase,rep=None):
    def local(*args,code=0):
        return appel(p,'superviseur',*args,code=code)
    if phase=='init':
        p.mkdir(mode=0o700)
        return local('ouvrir')
    if phase=='inscrit':
        local('lier',rep,code=-signal.SIGKILL)
        assert etat(p)[:2]==[0,'initialise']
        course(p,0)
    else:
        titulaire,log=controle(p)
        if phase=='L':
            local('interrompre',titulaire,rep,code=-signal.SIGKILL)
            assert etat(p)[2][2][1]=='incertain'
            course(p,2)
            local('retour',titulaire,rep,code=1)
            local('suite',titulaire,code=1)
        else:
            local('retour',titulaire,rep)
            if phase=='lecture1':
                local('reserver',titulaire,code=-signal.SIGKILL)
                assert etat(p)[2][1][1]=='incertain'
                course(p,1)
                local('suite',titulaire,code=1)
            if phase=='lecture2':
                assert etat(p)[2][1][1]=='bloque'
            if phase=='lecture3':
                assert [v[1] for v in etat(p)[2]]==['confirme','bloque','confirme','bloque']
                assert decode(local('suite',titulaire))==['termine']
                return decode(local('fin',titulaire))[2]
            if phase=='fin':
                assert etat(p)[:2]==[3,'ferme']
                local('prise','3',code=1)
                return 'ferme'
    courant,log=controle(p)
    op,i,message=decode(local('suite',courant))
    attendu={'inscrit':'releve','releve1':'lire','lecture1':'releve','releve2':'lire',
             'lecture2':'J','J':'M','M':'L','L':'releve','releve3':'lire'}
    assert (i or op)==attendu[phase]
    local('suite',courant,code=1)
    if phase=='releve3':
        local('retour',courant,log[1][1],code=1)
    return message
def parcours(root):
    root.mkdir()
    p=root/'mac'
    c=root/'cloud'
    c.mkdir()
    distant=lambda *args,**opt:appel(c,'destination',*args,**opt)
    demande=etape(p,'init')
    rep=distant('ouvrir',demande)
    for phase in ['inscrit','releve1','lecture1','releve2','lecture2','J','M','L','releve3','lecture3','fin']:
        q=etape(p,phase,rep)
        if phase=='fin':break
        if phase=='releve3':
            assert distant('retard')=='obsolete'
        rep=distant('servir',q)
    constat=distant('constat')
    with (p/'constat.txt').open('x') as f: f.write(constat)
if __name__=='__main__':
    assert __debug__ and Path(sys.argv[1]).is_absolute()
    if len(sys.argv)==2:parcours(Path(sys.argv[1]))
    else:print(etape(Path(sys.argv[1]),*sys.argv[2:]))
