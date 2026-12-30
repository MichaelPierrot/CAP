"""Cas indépendant du message en transit. La variante fautive ne sort jamais du banc local."""
from parcours151 import appel, etape, etat, controle, decode, exe, SRC, Path, sqlite3, sys, subprocess
from shutil import copyfile
import json
root=Path(sys.argv[1])
assert __debug__ and root.is_absolute()
root.mkdir()
def essayer(defaut):
    r=root/('temoin' if defaut else 'normal')
    r.mkdir()
    p=r/'mac'
    c=r/'cloud'
    c.mkdir()
    if defaut:
        copyfile(SRC/'registre150.mjs',r/'registre150.mjs')
        src=(SRC/'destination151.mjs').read_text()
        assert src.count('if(courant(q))')==1
        (r/'destination151.mjs').write_text(src.replace('if(courant(q))','if(!a.fermee && a.droits===pack(mandat))'))
    def action(*args,code=0):
        if not defaut:return appel(c,'destination',*args,code=code)
        argv=exe('destination',*args)
        argv[2]=str(r/'destination151.mjs')
        result=subprocess.run(argv,cwd=c,capture_output=True,timeout=10,text=True)
        assert result.returncode==code
        if not code:
            assert result.stdout.startswith('CAP151 ')
            return result.stdout.strip().split()[1]
        assert not result.stdout and 'AssertionError' in result.stderr
    def droit(ouvrir):
        with sqlite3.connect(c/'destination.db') as d:
            from parcours151 import texte
            d.execute('update autorite set droits=?',(texte([1,1,1,int(ouvrir)]),))
        d.close()
    rep=action('ouvrir',etape(p,'init'))
    for phase in ['inscrit','releve1','lecture1','releve2','lecture2','J']:
        q=etape(p,phase,rep)
        rep=action('servir',q)
    assert decode(q)[0][6]=='M'
    assert decode(rep)[0][4]=='attente'
    ancien,log=controle(p)
    # Trois générations en tout, M a été accepté pour transport sous la deuxième.
    droit(False)
    nouveau=appel(p,'superviseur','prise','2')
    demande=decode(appel(p,'superviseur','suite',nouveau))[2]
    action('servir',demande,code=1)
    assert decode(action('constat'))[0]==2
    droit(True)
    # Le premier essai de relève a été explicitement refusé. Nouveau défi, jamais de nouveau dépôt.
    nouveau=appel(p,'superviseur','prise','3')
    demande=decode(appel(p,'superviseur','suite',nouveau))[2]
    ok=action('servir',demande)
    appel(p,'superviseur','retour',nouveau,ok)
    action('servir',q,code=1)
    appel(p,'superviseur','retour',ancien,rep,code=1)
    appel(p,'superviseur','suite',ancien,code=1)
    attendu='applique' if defaut else 'obsolete'
    assert action('retard')==attendu
    g,_,_,effets,depots,_=decode(action('constat'))
    assert g==4 and len(depots)==2 and depots[1][2:]==[2,attendu]
    assert [ligne[0] for ligne in effets]==(['J','M'] if defaut else ['J'])
    lecture=decode(appel(p,'superviseur','suite',nouveau))
    assert lecture[:2]==['lire',None]
    retour=action('servir',lecture[2])
    if defaut:
        appel(p,'superviseur','retour',nouveau,retour,code=1)
        assert etat(p)[2][3][1]=='incertain'
    else:
        appel(p,'superviseur','retour',nouveau,retour)
        assert etat(p)[2][3][1]=='bloque'
    droit(False)
    assert decode(action('constat'))[2][-1]==0
    return sum(i[0]=='M' for i in effets)
assert essayer(False)==0
print('OK ordre ancien neutralisé après retrait et réattribution')
assert essayer(True)==1
print('OK effet indu détecté dans le témoin volontairement fautif')
print('TOTAL CONTRE-ÉPREUVE 2')
