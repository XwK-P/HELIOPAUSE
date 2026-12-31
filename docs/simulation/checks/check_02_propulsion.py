"""Check calculations for docs/simulation/02-propulsion.md (prefix PRP).

This is evidence for the design, not game code. It reproduces the worked numbers in the document and runs
the validation cases marked "checked" or "fit". It uses only the standard library, numpy and scipy.

Contents: a chemical-equilibrium solver (Gordon and McBride's method, gas phase, H-O-C-N) with NASA species
fits, the combustion tables and their interpolation, nozzle and loss models, separation, turbopump power
balance, heat flux, engine transients, solid grain ballistics, small thrusters, tanks and gas bottles,
nuclear thermal and electric thrusters, and the exhaust jet: its structure (with an axisymmetric flow solver),
mixing and afterburning, light, deflector water and sound.

Run: python check_02_propulsion.py          prints every result
     python check_02_propulsion.py --csv    adds one line per case: id,quantity,expected,tolerance,unit,source,venue,status
"""
import os
import sys
import time
import numpy as np
from scipy.integrate import solve_ivp
from scipy.special import j1, jn_zeros, ndtr
from scipy.optimize import brentq

R = 8.314462618; g0 = 9.80665

# ---------------------------------------------------------------- PRP-M1: chemical equilibrium
# Species: (H, O, C, N atoms), NASA 7-coefficient fits above and below 1000 K, valid 200 to 6000 K.
# From NASA TM-4513 (McBride, Gordon, Reno 1993), read from the nasa_gas data file distributed with Cantera 3.2.0.
AW={'H':1.00794e-3,'O':15.9994e-3,'C':12.0107e-3,'N':14.0067e-3}
EL=['H','O','C','N']
SP={
'H':((1,0,0,0),[2.50000286,-5.65334214e-09,3.63251723e-12,-9.1994972e-16,7.95260746e-20,25473.6589,-0.446698494],[2.5,0,0,0,0,25473.6599,-0.446682853]),
'H2':((2,0,0,0),[2.93286579,0.000826607967,-1.46402335e-07,1.54100359e-11,-6.88804432e-16,-813.065597,-1.02432887],[2.34433112,0.00798052075,-1.9478151e-05,2.01572094e-08,-7.37611761e-12,-917.935173,0.683010238]),
'O':((0,1,0,0),[2.54363697,-2.73162486e-05,-4.1902952e-09,4.95481845e-12,-4.79553694e-16,29226.012,4.92229457],[3.1682671,-0.00327931884,6.64306396e-06,-6.12806624e-09,2.11265971e-12,29122.2592,2.05193346]),
'O2':((0,2,0,0),[3.66096083,0.000656365523,-1.41149485e-07,2.05797658e-11,-1.29913248e-15,-1215.97725,3.41536184],[3.78245636,-0.00299673415,9.847302e-06,-9.68129508e-09,3.24372836e-12,-1063.94356,3.65767573]),
'OH':((1,1,0,0),[2.83864607,0.00110725586,-2.93914978e-07,4.20524247e-11,-2.42169092e-15,3943.95852,5.84452662],[3.99201543,-0.00240131752,4.61793841e-06,-3.88113333e-09,1.3641147e-12,3615.08056,-0.103925458]),
'H2O':((2,1,0,0),[2.67703787,0.00297318329,-7.7376969e-07,9.44336689e-11,-4.26900959e-15,-29885.8938,6.88255571],[4.19864056,-0.0020364341,6.52040211e-06,-5.48797062e-09,1.77197817e-12,-30293.7267,-0.849032208]),
'HO2':((1,2,0,0),[4.17228728,0.00188117647,-3.46277408e-07,1.94657853e-11,1.76254294e-16,61.8102964,2.95767746],[4.30179801,-0.00474912051,2.11582891e-05,-2.42763894e-08,9.29225124e-12,294.80804,3.71666245]),
'H2O2':((2,2,0,0),[4.57333537,0.0040498407,-1.29479479e-06,1.9728171e-10,-1.13402846e-14,-18054.8121,0.704278488],[4.27611269,-0.000542822417,1.67335701e-05,-2.15770813e-08,8.62454363e-12,-17754.2989,3.43505074]),
'CO':((0,1,1,0),[3.04848583,0.00135172818,-4.85794075e-07,7.88536486e-11,-4.69807489e-15,-14266.1171,6.0170979],[3.57953347,-0.00061035368,1.01681433e-06,9.07005884e-10,-9.04424499e-13,-14344.086,3.50840928]),
'CO2':((0,2,1,0),[4.63659493,0.00274131991,-9.95828531e-07,1.60373011e-10,-9.16103468e-15,-49024.9341,-1.93534855],[2.35677352,0.00898459677,-7.12356269e-06,2.45919022e-09,-1.43699548e-13,-48371.9697,9.90105222]),
'N':((0,0,0,1),[2.41594293,0.0001748906,-1.19023667e-07,3.02262387e-11,-2.0360979e-15,56133.7748,4.64960986],[2.5,0,0,0,0,56104.6378,4.19390932]),
'N2':((0,0,0,2),[2.95257626,0.00139690057,-4.92631691e-07,7.86010367e-11,-4.60755321e-15,-923.948645,5.87189252],[3.53100528,-0.000123660987,-5.02999437e-07,2.43530612e-09,-1.40881235e-12,-1046.97628,2.96747468]),
'NO':((0,1,0,1),[3.26071234,0.00119101135,-4.29122646e-07,6.94481463e-11,-4.03295681e-15,9921.43132,6.36900518],[4.21859896,-0.00463988124,1.10443049e-05,-9.34055507e-09,2.80554874e-12,9845.09964,2.28061001]),
'NH3':((3,0,0,1),[2.71709692,0.00556856338,-1.76886396e-06,2.6741726e-10,-1.52731419e-14,-6584.51989,6.09289837],[4.30177808,-0.0047712733,2.19341619e-05,-2.29856489e-08,8.28992268e-12,-6748.06394,-0.690644393]),
'CH4':((4,0,1,0),[1.63552643,0.0100842795,-3.36916254e-06,5.34958667e-10,-3.15518833e-14,-10005.6455,9.99313326],[5.14987613,-0.0136709788,4.91800599e-05,-4.84743026e-08,1.66693956e-11,-10246.6476,-4.64130376]),
}
# Reactants: atoms per formula, enthalpy J/kg. From NASA CEA 3.3.4: LH2 at 20.27 K, LOX 90.17 K, LCH4 111.64 K, others 298.15 K
REAC={'LH2':((2,0,0,0),-4470504.2),'LOX':((0,2,0,0),-405608.96),'LCH4':((4,0,1,0),-5562301.5),
'RP1':((1.95,0,1,0),-1768558.7),'UDMH':((8,0,2,2),813666.67),'MMH':((6,0,1,2),1176426.2),'N2H4':((4,0,0,2),1572156.3),
'NTO':((0,4,0,2),-190727.2),
# liquids at 298.15 K from standard enthalpies of formation, -277.0, -285.83 and -187.78 kJ/mol (unconfirmed)
'C2H5OH':((6,1,2,0),-277.0e3/.0460684),'H2O':((2,1,0,0),-285.83e3/.0180153),'H2O2':((2,2,0,0),-187.78e3/.0340147)}


def mm(at):
    return sum(a*AW[e] for a,e in zip(at,EL))


class Gas:

    def __init__(s,els):
        idx=[EL.index(e) for e in els]; oth=[i for i in range(4) if i not in idx]
        s.names=[n for n,(a,_,_) in SP.items() if all(a[i]==0 for i in oth)]
        s.idx=idx
        s.A=np.array([[SP[n][0][i] for i in idx] for n in s.names],float)
        s.hi=np.array([SP[n][1] for n in s.names]); s.lo=np.array([SP[n][2] for n in s.names])
        s.W=np.array([mm(SP[n][0]) for n in s.names])

    def th(s,T):
        T=np.asarray(T,float)[:,None]; c=np.where((T>=1000.)[:,:,None],s.hi[None],s.lo[None])
        a=[c[:,:,k] for k in range(7)]
        cp=a[0]+T*(a[1]+T*(a[2]+T*(a[3]+T*a[4])))
        h=a[0]+T*(a[1]/2+T*(a[2]/3+T*(a[3]/4+T*a[4]/5)))+a[5]/T
        S=a[0]*np.log(T)+T*(a[1]+T*(a[2]/2+T*(a[3]/3+T*a[4]/4)))+a[6]
        return cp,h,S

    def eq(s,mode,b,P,X,T0=3500.,n0=None,it=60):
        """mode 'T','H','S'; b (B,ne) mol element/kg; P bar (B,), X target: T, h J/kg or s J/kg/K"""
        A=s.A;B=len(P);ne=A.shape[1];ns=len(s.W)
        lnT=np.log(np.broadcast_to(np.asarray(T0,float),(B,)).copy())
        if mode=='T': lnT=np.log(np.asarray(X,float).copy())
        if n0 is None: nj=np.full((B,ns),0.1/ns); 
        else: nj=n0.copy()
        nj=np.maximum(nj,1e-25)
        lnj=np.log(nj); lnn=np.log(nj.sum(1)); lnP=np.log(P)
        for k in range(it):
            T=np.exp(lnT); nj=np.exp(lnj); n=np.exp(lnn); cp,h,S0=s.th(T)
            mu=h-S0+lnj-lnn[:,None]+lnP[:,None]
            m=ne+1+(mode!='T')
            M=np.zeros((B,m,m)); r=np.zeros((B,m))
            nA=nj[:,:,None]*A[None]
            M[:,:ne,:ne]=np.einsum('bji,jk->bik',nA,A)
            v=nA.sum(1); M[:,:ne,ne]=v; M[:,ne,:ne]=v; M[:,ne,ne]=nj.sum(1)-n
            r[:,:ne]=b-v+np.einsum('bji,bj->bi',nA,mu)
            r[:,ne]=n-nj.sum(1)+(nj*mu).sum(1)
            if mode!='T':
                M[:,:ne,ne+1]=np.einsum('bji,bj->bi',nA,h); M[:,ne,ne+1]=(nj*h).sum(1)
                if mode=='H':
                    q=h; rhs=X/(R*T)-(nj*h).sum(1)
                else:
                    q=S0-lnj+lnn[:,None]-lnP[:,None]; rhs=X/R-(nj*q).sum(1)+n-nj.sum(1)
                M[:,ne+1,:ne]=np.einsum('bji,bj->bi',nA,q); M[:,ne+1,ne]=(nj*q).sum(1)
                M[:,ne+1,ne+1]=(nj*cp).sum(1)+(nj*h*q).sum(1)
                r[:,ne+1]=rhs+(nj*q*mu).sum(1)
            x=np.linalg.solve(M,r[:,:,None])[:,:,0]
            dT=x[:,ne+1] if mode!='T' else np.zeros(B)
            dn=x[:,ne]
            dl=dn[:,None]+x[:,:ne]@A.T+h*dT[:,None]-mu
            big=np.where(lnj-lnn[:,None]>-18.42,np.abs(dl),0.).max(1)
            l1=2./np.maximum(np.maximum(5*np.abs(dT),5*np.abs(dn)),np.maximum(big,1e-30))
            z=lnj-lnn[:,None]; tr=(z<=-18.42)&(dl>0)
            l2=np.where(tr,np.abs((-z-9.2103404)/np.where(tr,dl-dn[:,None],1.)),1e30).min(1)
            lam=np.minimum(1.,np.minimum(l1,l2))
            lnT=lnT+lam*dT; lnn=lnn+lam*dn; lnj=np.maximum(lnj+lam[:,None]*dl,-120.)
        T=np.exp(lnT); nj=np.exp(lnj); n=nj.sum(1); cp,h,S0=s.th(T)
        S=S0-lnj+np.log(n)[:,None]-lnP[:,None]
        o=dict(T=T,P=np.asarray(P,float),n=nj,nt=n,M=1/n,h=R*T*(nj*h).sum(1),s=R*(nj*S).sum(1),cpf=R*(nj*cp).sum(1),err=np.abs(x).max(1))
        o['rho']=P*1e5/(n*R*T)
        # derivatives
        M=np.zeros((B,ne+1,ne+1)); nA=nj[:,:,None]*A[None]; v=nA.sum(1)
        M[:,:ne,:ne]=np.einsum('bji,jk->bik',nA,A); M[:,:ne,ne]=v; M[:,ne,:ne]=v
        nh=np.einsum('bji,bj->bi',nA,h)
        rT=np.concatenate([-nh,-(nj*h).sum(1)[:,None]],1); rP=np.concatenate([v,n[:,None]],1)
        dTt=np.linalg.solve(M,rT[:,:,None])[:,:,0]; dPp=np.linalg.solve(M,rP[:,:,None])[:,:,0]
        cpe=(nh*dTt[:,:ne]).sum(1)+(nj*h).sum(1)*dTt[:,ne]+(nj*cp).sum(1)+(nj*h*h).sum(1)
        vT=1+dTt[:,ne]; vP=-1+dPp[:,ne]
        cve=cpe+n*vT**2/vP
        o['cp']=R*cpe; o['gs']=-(cpe/cve)/vP; o['a']=np.sqrt(o['gs']*n*R*T)
        return o

def mix(fuel, ox, mr):
    """fuel: {name: mass fraction}. Returns mol of each element per kg (B,4) and enthalpy J/kg."""
    mr = np.atleast_1d(np.asarray(mr, float))
    b = np.zeros((len(mr), 4)); h = np.zeros(len(mr))
    for f, w in fuel.items():
        at, hf = REAC[f]; b += np.outer(w/(1+mr), np.array(at)/mm(at)); h += w/(1+mr)*hf
    if ox:
        at, hf = REAC[ox]; b += np.outer(mr/(1+mr), np.array(at)/mm(at)); h += mr/(1+mr)*hf
    if 'H2O2' in fuel: h -= MIXED(fuel['H2O2'])               # given off when the peroxide was diluted
    return b, h


def expand(g, b, h0, pc, eps, frozen=False, rep=1):
    """Infinite-area combustor, isentropic expansion. Shifting equilibrium, optionally also frozen from the chamber.
    rep: number of area ratios in eps for each chamber condition."""
    c = g.eq('H', b, pc, h0)
    pr = ((c['gs']+1)/2)**(c['gs']/(c['gs']-1)); t = None
    for k in range(6):
        t = g.eq('S', b, pc/pr, c['s'], T0=c['T']*.95 if t is None else t['T'],
                 n0=c['n'] if t is None else t['n'], it=25 if t is None else 12)
        pr = pc/(t['P']*(1+t['gs']*2*(h0-t['h'])/t['a']**2)/(1+t['gs']))
    u = np.sqrt(2*(h0-t['h'])); G = t['rho']*u; cs = pc*1e5/G
    if rep > 1:
        c, t = [{k: np.repeat(v, rep, axis=0) for k, v in d.items()} for d in (c, t)]; b, h0, pc, u, G, cs, pr = [np.repeat(v, rep, axis=0) for v in (b, h0, pc, u, G, cs, pr)]
    le = np.log(eps)
    lp = np.where(eps < 2, np.log(pr)+np.sqrt(np.maximum(3.294*le**2+1.535*le, 0)), t['gs']+1.4*le); e = None
    for k in range(9):
        e = g.eq('S', b, pc/np.exp(lp), c['s'], T0=t['T']*.5 if e is None else e['T'],
                 n0=t['n'] if e is None else e['n'], it=40 if e is None else 14)
        u2 = 2*(h0-e['h']); ae = G/(e['rho']*np.sqrt(u2))
        lp = lp+np.clip(e['gs']*u2/(u2-e['a']**2)*(le-np.log(ae)), -1.5, 1.5)
    ue = np.sqrt(u2)
    out = dict(c=c, t=t, e=e, cstar=cs, cfv=(ue*G+e['P']*1e5*eps)/(pc*1e5), pepc=e['P']/pc, Me=ue/e['a'])
    out['ivac'] = cs*out['cfv']/g0
    if frozen:
        out.update(frozen_nozzle(g, c['n'], h0, c['s'], c['T'], pc, eps))
    return out


def frozen_nozzle(g, nj, h0, s0, Tc, pc, eps):
    nt = nj.sum(1); lx = np.log(np.maximum(nj, 1e-300)/nt[:, None])

    def isen(P, T):
        for j in range(8):
            cp, h, S0 = g.th(T)
            ss = R*(nj*(S0-lx)).sum(1)-nt*R*np.log(P)
            T = T*np.exp(np.clip((s0-ss)/(R*(nj*cp).sum(1)), -.5, .5))
        cp, h, S0 = g.th(T); hh = R*T*(nj*h).sum(1); c_ = R*(nj*cp).sum(1); gm = c_/(c_-nt*R)
        return T, gm, gm*nt*R*T, np.maximum(2*(h0-hh), 1.), P*1e5/(nt*R*T)
    T = Tc*.9; lt = np.full(len(pc), .57)
    for k in range(12):
        T, gm, a2, u2, rho = isen(pc*np.exp(-lt), T)
        lt = lt-np.log((1+gm*u2/a2)/(1+gm))
    G = rho*np.sqrt(u2); cs = pc*1e5/G; lp = gm+1.4*np.log(eps); T = Tc*.4
    for k in range(40):
        T, gm, a2, u2, rho = isen(pc*np.exp(-lp), T)
        lp = lp+np.clip(gm*u2/(u2-a2)*np.log(eps*rho*np.sqrt(u2)/G), -1, 1)
    pe = pc*np.exp(-lp)
    return dict(cstar_fr=cs, ivac_fr=cs*(np.sqrt(u2)*G+pe*1e5*eps)/(pc*1e5)/g0, T_fr=T)


def rocket(fuel, ox, mr, pc, eps, frozen=False, rep=1):
    if rep == 1: mr, pc, eps = [np.asarray(x, float).ravel() for x in np.broadcast_arrays(mr, pc, eps)]
    els = [e for i, e in enumerate(EL) if any(REAC[f][0][i] for f in list(fuel)+([ox] if ox else []))]
    g = Gas(els); b, h0 = mix(fuel, ox, mr)
    return expand(g, b[:, g.idx], h0, pc, eps, frozen, rep)


class Table:
    """The combustion table of PRP-M1: 37 mixture ratios, 9 pressures (1 to 400 bar) and 16 area ratios (1.5 to 400),
    read with the four-point cubic through the nearest nodes, one-sided in the first and last cells."""
    PAIRS = {'LOX/LH2': ({'LH2': 1}, 'LOX', 2., 8.), 'LOX/RP-1': ({'RP1': 1}, 'LOX', 1.15, 3.8), 'LOX/CH4': ({'LCH4': 1}, 'LOX', 1.4, 4.8),
             'NTO/UDMH': ({'UDMH': 1}, 'NTO', .8, 3.6), 'NTO/A-50': ({'UDMH': .5, 'N2H4': .5}, 'NTO', .8, 3.6),
             'LOX/ethanol 75%': ({'C2H5OH': .75, 'H2O': .25}, 'LOX', .7, 2.)}
    N = (37, 9, 16)

    def __init__(s, pair):
        s.f, s.o, lo, hi = Table.PAIRS[pair]; s.name = pair
        s.lo = np.array([lo, np.log(1.), np.log(1.5)]); s.hi = np.array([hi, np.log(400.), np.log(400.)])
        ax = [np.linspace(a, b, n) for a, b, n in zip(s.lo, s.hi, s.N)]
        g = np.meshgrid(*ax[:2], indexing='ij'); r = rocket(s.f, s.o, g[0].ravel(), np.exp(g[1]).ravel(), np.tile(np.exp(ax[2]), g[0].size), True, s.N[2])
        s.v = np.stack([r['cstar'], r['cfv'], r['ivac_fr']/r['ivac'], np.log(r['pepc']), r['Me'], r['e']['T']/r['c']['T']]).reshape(6, *s.N)

    def __call__(s, mr, pc, eps):
        mr, pc, eps = [np.asarray(x, float).ravel() for x in np.broadcast_arrays(mr, pc, eps)]
        x = np.stack([mr, np.log(pc), np.log(eps)]); W, I = [], []
        for k, n in enumerate(s.N):
            u = (np.clip(x[k], s.lo[k], s.hi[k])-s.lo[k])/(s.hi[k]-s.lo[k])*(n-1); i = np.clip(np.floor(u), 1, n-3).astype(int); t = u-i
            W.append(np.stack([-t*(t-1)*(t-2)/6, (t+1)*(t-1)*(t-2)/2, -(t+1)*t*(t-2)/2, (t+1)*t*(t-1)/6])); I.append(i[None]+np.arange(-1, 3)[:, None])
        v = s.v[:, I[0][:, None, None], I[1][None, :, None], I[2][None, None, :]]
        c, cf, fr, lp, Me, Te = np.einsum('vijkb,ib,jb,kb->vb', v, *W)
        iv = c*cf/g0; return dict(cstar=c, cfv=cf, ivac=iv, ivac_fr=iv*fr, pepc=np.exp(lp), Me=Me, TeTc=Te)

    def inside(s, mr):
        return bool(np.all((np.asarray(mr) >= s.lo[0]) & (np.asarray(mr) <= s.hi[0])))


ORACLES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'oracles')


def orbit_rows(name):
    """Rows of a comparison table in oracles/orbit, numbers as numbers."""
    with open(os.path.join(ORACLES, 'orbit', name), encoding='utf-8') as f: rows = [l.strip().split(',') for l in f if l[0] != '#']
    def value(x):
        try: return float(x)
        except ValueError: return x
    return [{k: value(x) for k, x in zip(rows[0], w)} for w in rows[1:]]


class File:
    """A table the game reads, in oracles/: evenly spaced axes, blocks of columns, last axis fastest. Read with the same cubic."""
    LOG = ('vapor_pressure_Pa', 'viscosity_Pa_s')             # read through their logarithms

    def __init__(s, name, folder='stand'):
        s.ax, s.col, s.v = [], {}, {}; k = None
        root = os.path.join(ORACLES, folder)
        for l in open(os.path.join(root, name), encoding='utf-8'):
            w = l.strip().split(',')
            if l[0] == '#': continue
            if w[0] == 'axis': s.ax.append((int(w[2]), w[3] == 'log', float(w[4]), float(w[5])))
            elif l[0] == '[': k = l.strip()[1:-1]
            elif k not in s.col: s.col[k] = w; s.v[k] = []
            else: s.v[k].append([float(x) for x in w])
        if not all(np.isfinite(r).all() for r in s.v.values()): raise ValueError(f'{name}: a value is missing')      # Python's max(), which file_checks uses, would pass over it
        for k, r in s.v.items():
            a = np.array(r); n = [q[0] for q in s.ax]; d = 1
            while np.prod(n[:d]) < len(a): d += 1
            s.v[k] = np.where([c in File.LOG for c in s.col[k]], np.log(np.maximum(a, 1e-300)), a).reshape(*n[:d], -1)

    def __call__(s, k, *x):
        v = s.v[k]; x = [np.atleast_1d(np.asarray(q, float)) for q in x]; x = np.broadcast_arrays(*x); v = np.broadcast_to(v[None], (len(x[0]), *v.shape)); b = np.arange(len(x[0]))[:, None]
        for (n, lg, lo, hi), q in zip(s.ax, x):               # one axis at a time, always the second one of v
            f = np.log if lg else (lambda z: z); u = (np.clip(f(q), f(lo), f(hi))-f(lo))/(f(hi)-f(lo))*(n-1); i = np.clip(np.floor(u), 1, n-3).astype(int); t = u-i
            W = np.stack([-t*(t-1)*(t-2)/6, (t+1)*(t-1)*(t-2)/2, -(t+1)*t*(t-2)/2, (t+1)*t*(t-1)/6], 1)
            v = np.einsum('bi,bi...->b...', W, v[b, i[:, None]+np.arange(-1, 3)])
        return {c: np.exp(v[:, j]) if c in File.LOG else v[:, j] for j, c in enumerate(s.col[k])}


# ---------------------------------------------------------------- reporting
ROWS = []


def check(cid, what, val, ref, tol, src, unit='', fit=False, absolute=False):
    """src: C = published value read in a source, U = published value from memory (unconfirmed), A = analytic. fit: an input was chosen with this
    result in view, so the row is never counted. absolute: compare the difference in the row's own unit."""
    err = val-ref if absolute or not ref else val/ref-1
    ok = abs(err) <= tol
    ROWS.append((cid, ok, src, fit, what.strip(), ref, tol, unit, absolute or not ref))
    e = f"{err:+9.2e}" if absolute or not ref else f"{100*err:+8.3f}%"; t = f"{tol:g} {unit}" if absolute or not ref else f"{100*tol:g}%"
    print(f"{cid:8s} {what:50s} {val:12.5g} {ref:12.5g} {unit:7s} {e} tol {t} [{src}] {'FIT' if fit else 'PASS' if ok else 'MISS'}")


def head(t):
    print('\n== '+t)

# Saturated para-hydrogen, from CoolProp 8.1.0: T K, p Pa, liquid and vapor density kg/m3, liquid and vapor internal
# energy J/kg (zero: liquid at the first row), heat of vaporization J/kg
PH2 = np.array([(20.27, 101287, 70.830, 1.3382, 0.0, 371809.9, 446071.7), (21.0, 124958, 69.977, 1.6188, 7125.8, 374087.3, 442368.2),
                (22.0, 163496, 68.743, 2.0708, 17382.2, 376687.7, 435881.7), (23.0, 209832, 67.425, 2.6114, 28255.0, 378620.6, 427606.3),
                (24.0, 264781, 66.010, 3.2546, 39802.6, 379800.7, 417343.5), (25.0, 329170, 64.485, 4.0178, 52099.2, 380123.6, 404848.2),
                (26.0, 403838, 62.827, 4.9236, 65244.5, 379453.9, 389802.4)])


def tank_uniform(V, fill, p0, p1, Q):
    """One-temperature closed tank: time for heat Q (W) to raise the pressure from p0 to p1."""
    def st(p):
        c = [np.interp(p, PH2[:, 1], PH2[:, k]) for k in range(7)]; return c
    a = st(p0); m = V*(fill*a[2]+(1-fill)*a[3]); U0 = V*(fill*a[2]*a[4]+(1-fill)*a[3]*a[5])
    b = st(p1); f1 = (m/V-b[3])/(b[2]-b[3]); return (V*(f1*b[2]*b[4]+(1-f1)*b[3]*b[5])-U0)/Q, m, f1


def print_tank():
    for V, fill in ((100., .9), (100., .5), (100., .25)):
        t, m, f1 = tank_uniform(V, fill, 1.05e5, 1.72e5, 200.)
        print(f"  LH2 tank {V:.0f} m3, fill {fill:.2f}, 200 W: uniform model 1.05->1.72 bar in {t/86400:.1f} days, {m:.0f} kg, vented boil-off {200/PH2[0,6]*86400:.1f} kg/day = {100*200/PH2[0,6]*86400/m:.2f}%/day")
    dhAl = 170e3; AF = {'LH2': 1.0, 'LOX': .92, 'LCH4': .86}     # J/kg, aluminum 293 K to 20 K; share left at the propellant's boiling point
    for n, lat, sens in (('LH2', 429.4e3, 3850e3), ('LOX', 205.7e3, 178.8e3), ('LCH4', 493.3e3, 365.9e3)):
        print(f"  chilldown per 1000 kg aluminum from 293 K: {n} {1000*dhAl*AF[n]/(lat+.7*sens):.0f} kg using 70% of the vapor's warming, {1000*dhAl*AF[n]/lat:.0f} kg latent heat only")
    for mw in (40., 72.):                                   # oxygen pump and line of the first engine
        T, t = 285., 0.
        while T > 90.2 + 30:
            T += .01*(6.*(285. - T) - .15*min((T - 90.2)/5, 1)*(213050. + .7*920.*(T - 90.2)))/(mw*420.); t += .01
        print(f"  chilldown of {mw:.0f} kg of pump and line from 285 K to 30 K above the boiling point of oxygen: {t:.0f} s, {.15*t:.1f} kg")
    for a_, h_ in ((1e-3, 10.), (1e-4*g0, 10.), (1e-2, 10.)):
        print(f"  settling over {h_:.0f} m at {a_:.1e} m/s2: free fall {np.sqrt(2*h_/a_):.0f} s, wait of 5x {5*np.sqrt(2*h_/a_):.0f} s, velocity change {5*np.sqrt(2*h_/a_)*a_:.2f} m/s")

# ---------------------------------------------------------------- PRP-M2: delivered performance
KIN = {'H2': (.366, .963, .534, -.180), 'HC': (.330, .862, .508, -.265), 'ST': (.390, .646, .443, -.120)}
PA = 101325.


def loss_bl(pc, Dt, eps):
    """SP-8120 boundary-layer loss, RocketIsp curve fit restated in SI. pc bar, Dt m."""
    x = 571.01*pc*Dt                       # psia*inch
    return .01*(.08873*eps/x+(-1.5291+1.8872*np.log(1.2281+1.1165*eps))/(.13956+.48400*np.log(x)))


def eta_div(eps, bell=.8):
    f = [.60, .70, .80, .90, 1.0]
    a = [.97954, .98808, .99420, .99713, .99895]; b = [.0981, .0903, .0640, .0382, .0273]
    k = .02104/np.sqrt(eps)*min(1., max(0., (.7-bell)/.1))     # belongs to the 60% column
    return np.interp(bell, f, a)-np.interp(bell, f, b)/eps-k


CD = .975     # throat discharge coefficient


def chamber(fuel, ox, mr, pc, eps, Fv, kin, ecs, film=0., ent=3., tab=None):
    """Main chamber alone. Two stream tubes when film > 0. Fv: vacuum thrust, N. tab: read the Table instead of solving."""
    if film > 0:
        mf = film/(1+mr); xb = mf*(1+ent); mrc = mr/(1-film)
        mrb = ent*mf*mrc/(1+mrc)/(mf+ent*mf/(1+mrc)); mrs = np.array([mrc, mrb]); w = np.array([1-xb, xb])
    else:
        mrs = np.array([mr]); w = np.array([1.])
    r = tab(mrs, pc, eps) if tab else rocket(fuel, ox, mrs, pc, eps, True)
    I = (w*r['ivac']).sum(); Ifr = (w*r['ivac_fr']).sum(); cs = (w*r['cstar']).sum()*ecs; Dt = .1
    A, a, b, c = KIN[kin]
    for k in range(8):
        phi = 1/(1+A*pc**a*(Dt/.2)**b*(eps/40)**c)
        e = dict(kin=1-phi*(1-Ifr/I), bl=1-loss_bl(pc, Dt, eps), div=eta_div(eps))
        Iv = I*ecs*e['kin']*e['bl']*e['div']; Dt = np.sqrt(4*Fv*cs/(CD*np.pi*pc*1e5*Iv*g0))
    return dict(mrs=mrs, Ae=np.pi/4*Dt*Dt*eps, I0=I, Iv=Iv, Dt=Dt, cs=cs, eps=eps, pc=pc, mdot=Fv/(Iv*g0), pe=(w*r['pepc']).sum()*pc,
                Me=(w*r['Me']).sum(), r=r, **e)


# ---------------------------------------------------------------- PRP-M5: turbine-gas properties and power balance
def tw(eta, cp, T, gam, pi):
    return eta*cp*T*(1-pi**(-(gam-1)/gam))


def gg_fraction(pc, mr, rho_o, rho_f, gas, kpo=1.45, kpf=1.65, eo=.75, ef=.73, et=.60, pi=18., pin=3e5):
    """Gas-generator flow as a fraction of engine flow, and vacuum Isp of the turbine exhaust."""
    cp, T, gam = gas
    wp = (mr*(kpo*pc*1e5-pin)/(rho_o*eo)+(kpf*pc*1e5-pin)/(rho_f*ef))/(1+mr)
    w = tw(et, cp, T, gam, pi); To = T-w/cp; Rg = cp*(gam-1)/gam
    Me = 2.0; tr = 1+(gam-1)/2*Me*Me                     # exhaust duct nozzle, exit Mach 2
    Iex = np.sqrt(gam*Rg*To/tr)*(Me+1/(gam*Me))/g0
    return wp/w, Iex


def staged_pcmax(cyc, mr, mdot=1.):
    """Highest chamber pressure (bar) at which turbine power can equal pump power. cyc: list of shafts."""
    best = 1e9
    for sh in cyc:
        nu = (sh['g']-1)/sh['g']; E = sh['x']*sh['et']*sh['cp']*sh['T']
        pis = np.linspace(1.01, 6, 500)
        Pt = E*(1-pis**-nu); k = sum(v[0]*(v[1]*pis+v[2]) for v in sh['pumps'])   # W per (Pa of pc) per kg/s
        best = min(best, (Pt/k).max()/1e5)
    return best


# ---------------------------------------------------------------- PRP-M6: heat flux
def contour(Dt, eps, CR, Lstar, bell=.8, n=60):
    Rt = Dt/2; Rc = Rt*np.sqrt(CR); Re = Rt*np.sqrt(eps); Lc = (Rc-Rt)/np.tan(np.radians(30))
    Vc = np.pi*Lc/3*(Rc**2+Rc*Rt+Rt**2); Lcyl = max((Lstar*np.pi*Rt**2-Vc)/(np.pi*Rc**2), 0.)
    e_ = np.log([4, 10, 20, 40, 80, 200])
    tn = np.radians(np.interp(np.log(eps), e_, [25, 29, 31, 33, 34, 35])); te = np.radians(np.interp(np.log(eps), e_, [14, 11, 9, 8, 7, 6]))
    L = bell*(Re-Rt)/np.tan(np.radians(15)); xN = .382*Rt*np.sin(tn); rN = Rt+.382*Rt*(1-np.cos(tn))
    c1 = rN-np.tan(tn)*xN; c2 = Re-np.tan(te)*L; xQ = (c2-c1)/(np.tan(tn)-np.tan(te)); rQ = np.tan(tn)*xQ+c1
    if not xN < xQ < L: xQ, rQ = (xN+L)/2, (rN+Re)/2     # tangents that don't cross between the ends: a straight line
    t = np.linspace(0, 1, n)
    x = np.concatenate([[-Lc-Lcyl], np.linspace(-Lc, 0, 12), (1-t)**2*xN+2*t*(1-t)*xQ+t*t*L])
    r = np.concatenate([[Rc], np.linspace(Rc, Rt, 12), (1-t)**2*rN+2*t*(1-t)*rQ+t*t*Re])
    return x, r


def mach(A, g, sup):
    M = np.where(sup, 1.5+np.log(A), .5/A)
    for k in range(40):
        a = (2/(g+1)*(1+(g-1)/2*M*M))**((g+1)/(2*(g-1)))/M; d = a*(M*(g+1)/2/(1+(g-1)/2*M*M)-1/M)
        M = np.where(sup, np.maximum(M-(a-A)/d, 1.0000001), np.clip(M-(a-A)/d, 1e-3, .9999999))
    return M


def heat(ch, CR, Lstar, Tw, eps_reg, kq=1.0):
    """Throat heat flux (W/m2) and heat into the cooled wall up to eps_reg (W), Bartz with frozen cp."""
    c = ch['r']['c']; W = 1000*c['M'][0]; Rg = R/c['M'][0]; cp = c['cpf'][0]; gf = cp/(cp-Rg); T0 = c['T'][0]
    x, r = contour(ch['Dt'], ch['eps'], CR, Lstar); A = np.maximum((2*r/ch['Dt'])**2, 1.); sup = x > 0
    M = mach(A, ch['r']['t']['gs'][0], sup); Pr = 4*gf/(9*gf-5); f = 1+(gf-1)/2*M*M
    mu = 1.184e-7*np.sqrt(W)*T0**.6
    h = .026/ch['Dt']**.2*mu**.2*cp/Pr**.6*(ch['pc']*1e5/ch['cs'])**.8*(1/.95)**.1*A**-.9/((.5*Tw/T0*f+.5)**.68*f**.12)
    q = kq*h*(T0*(1+Pr**(1/3)*(gf-1)/2*M*M)/f-Tw)
    ds = np.hypot(np.diff(x), np.diff(r)); m = (.5*(A[1:]+A[:-1]) < eps_reg) | (x[1:] <= 0)
    return q.max(), (.5*(q[1:]+q[:-1])*np.pi*(r[1:]+r[:-1])*ds*m).sum()


# ---------------------------------------------------------------- PRP-M3: separation
def sep_ratio(M):
    return (1.88*M-1)**-.64


def flow_state(rt, pc, pa, kw=1.8):
    """rt: expand() result on a grid of eps up to the exit. Returns exit margin and eps at separation."""
    pw = rt['pepc']*pc*1e5*(1+(kw-1)*rt['epsg']/rt['epsg'][-1]); lim = sep_ratio(rt['Me'])*pa
    bad = pw < lim
    return pw[-1]/lim[-1], (rt['epsg'][np.argmax(bad)] if bad.any() else rt['epsg'][-1])


def chug_need(z):
    """Smallest stable dP/pc for z = chamber filling time / combustion delay, and frequency*delay."""
    lo, hi = 1e-6, np.pi
    for k in range(60):
        md = .5*(lo+hi); lo, hi = (md, hi) if md+np.arctan(md*z) < np.pi else (lo, md)
    return 1/(2*np.sqrt(1+(lo*z)**2)), lo/2/np.pi


# ---------------------------------------------------------------- PRP-M7: engine transient
def engine_run(sched, t_end, dt, tau, dpr=1.6, a=1.25, pin=.03, start=(0., 0.), y0=0., pin_now=None, mmin=0.):
    """Normalized one-shaft engine. sched(t) -> (main valve, turbine valve). Pressures in units of rated pc.
    State y = s^2 (shaft speed squared). Below the flow mmin a burner goes out and the turbine gets no gas. Returns t, m = flow = pc ratio."""
    n = int(round(t_end/dt)); y = y0; out = np.zeros(n+1); Kr = dpr+pin-1.; pin_now = pin if pin_now is None else pin_now

    def flow(y, um):
        if um <= 1e-3: return 0.
        A = Kr/um**2+(a-1)*dpr; C = a*dpr*y+pin_now
        return (-1+np.sqrt(1+4*A*C))/(2*A)

    def rate(t, y):
        um, ut = sched(t); m = flow(y, um); s = np.sqrt(max(y, 1e-6)); x = m/s
        e = min(max(2*x-x*x, .30), 1.); Pp = m*(a*y-(a-1)*m*m)/e+.02*y
        Pt = (1.02*ut*m if m >= mmin else 0.)+(start[0] if t < start[1] else 0.)
        return 2*(Pt-Pp)/tau
    for i in range(n+1):
        t = i*dt; out[i] = flow(y, sched(t)[0])
        k = rate(t, y); y = max(y+dt*rate(t+.5*dt, max(y+.5*dt*k, 0.)), 0.)
    return np.arange(n+1)*dt, out


def throttle_step(tau, a, b, dt=.01):
    """Closed-loop throttle step from a to b: settling time to 5% of the step, and overshoot as a share of the step."""
    K = .63; E, ut, I = 1., 1., 1.; out = []

    def rate(E, ut):
        A = K+.4; m = (-1+np.sqrt(1+4*A*(2.*E+.03)))/(2*A); z = m/np.sqrt(max(E, 1e-6)); e = min(1., max(.3, 2*z-z*z))
        return 2/tau*(1.02*ut*m-m*(1.25*E-.25*m*m)/e-.02*E), m
    for i in range(1200):
        k1, m = rate(E, ut); err = (a if i < 400 else b)-m; want = err+I; new = min(1.1, max(.05, want))
        if new == want or (want-new)*err < 0: I += 2*err*dt
        ut += min(dt, max(-dt, new-ut)); k2 = rate(max(0., E+.5*dt*k1), ut)[0]; E = max(0., E+dt*k2); out.append(m)
    d = (np.array(out[400:])-b)/(a-b); return np.where(abs(d) > .05)[0].max()*dt, max(0., -d.min())


# ---------------------------------------------------------------- PRP-M14: solid grain, cylindrical port segments (BATES)
def bates(Do, Di, L, N, At, rho, a, n, cs, dt=.05, steps=6000):
    """Quasi-steady ballistics, both ends of each segment burning. a: r = a*p^n, p in Pa, r in m/s."""
    w = 0.; t = 0.; T, P = [], []; mass = 0.
    for i in range(steps):
        d = Di+2*w; l = L-2*w
        if d >= Do or l <= 0: break
        Ab = N*(np.pi*d*l+2*np.pi/4*(Do**2-d**2)); p = (rho*a*Ab*cs/At)**(1/(1-n)); r = a*p**n
        T.append(t); P.append(p); mass += p*At/cs*dt; w += r*dt; t += dt
    return np.array(T), np.array(P), mass, N*np.pi/4*(Do**2-Di**2)*L*rho


SEQ = {  # cycle: main valve open time, turbine valve start, turbine ramp, starter power, starter duration, spool time (s, fractions)
    'gas generator': (.4, .3, .5, .25, 1.0, .35), 'expander': (.5, 1.4, .2, .02, 3.0, .25), 'oxidizer-rich staged': (.5, .5, 1.5, .25, 1.0, .90),
    'fuel-rich staged': (.7, .7, 3.0, .20, 1.5, .90), 'full flow': (.5, .5, 1.5, .25, 1.0, .60)}
STOP = {'expander': (.05, .11)}                               # main valve starts to close, and is shut; .3 and .7 s for the others. The turbine valve takes .25 s


def stopping(cycle):
    a, b = STOP.get(cycle, (.3, .7))
    return lambda t: (max(0., 1-max(0., t-a)/(b-a)) if t < b else 0., max(0., 1-t/.25))


# ---------------------------------------------------------------- PRP-M19: nuclear engine start and decay heat
DMU = np.array([.13, .0146, .00176, 3.17e-4, 5.35e-5, 1.05e-5, 1.14e-6, 1.99e-7, 4.82e-8, 2.62e-9])       # document 06, THP-M16: 1/s
DGA = .01*np.array([1.96, 1.54, .945, .850, .461, .247, .171, .116, .0649, .0429])                       # share of power


def decay(tb):
    """Group contents (full-power seconds) at the end of a burn of tb seconds at full power."""
    return DGA/DMU*(1-np.exp(-DMU*tb))


def ntr_start(dt, TT, HH, Tr=2700., ramp=80., t_end=60., Mc=3.6e-3, dTf=200.):
    """One delayed-neutron group, prompt jump, ten decay-heat groups, fuel and gas temperature. Power in rated units, Mc in J/K per W rated.
    Returns rows of t, power, chamber temperature, fuel temperature, thrust fraction."""
    be, la = .007, .08; T0 = Tr+dTf; dhr = np.interp(Tr, TT, HH); C = P = 1e-3; Tf = 300.; out = []; D = np.zeros(10); ex = np.exp(-DMU*dt)
    fb = lambda Tf, fl: -1e-5*(Tf-T0)+.01*(fl-1)
    dr = -fb(Tf, .1)
    for i in range(int(round(t_end/dt))):
        Tc = min(Tr, 300+ramp*i*dt); fl = .1+.9*(Tc-300)/(Tr-300); Q = (DMU*D).sum()
        Pd = fl*np.interp(Tc, TT, HH)/dhr+Mc*(ramp if Tc < Tr else 0.)+Mc*(Tc+dTf*min(1., P+Q)-Tf)/1.-Q
        Pd = min(1.1, max(1e-4, Pd)); want = min(.8*be, max(-5*be, be*(1-C/Pd)))-fb(Tf, fl)
        dr += min(.02*dt, max(-.02*dt, min(.05, max(-.05, want))-dr)); rho = min(.9*be, dr+fb(Tf, fl))
        P = be*C/(be-rho); C *= np.exp(la*dt*rho/(be-rho)); D = D*ex+DGA/DMU*(1-ex)*P
        Tg = max(20., Tf-dTf*min(1.1, P+Q)); Tf += dt*(P+Q-fl*np.interp(Tg, TT, HH)/dhr)/Mc
        out.append((i*dt, P+Q, Tg, Tf, fl*np.sqrt(Tg/Tr)))
    return np.array(out)


# ---------------------------------------------------------------- PRP-M17: tank with ullage gas, surface layer and bulk liquid
RHE, CPHE, BHE = 2077.1, 5193., 2.95e-3     # helium: gas constant, heat capacity, co-volume m3/kg (CoolProp gives 0.00284 to 0.00300 from 100 to 350 K, up to 400 bar)
O2 = dict(rho=1141., cl=1699., cpv=920., Rv=259.8, Z=.968, hfg=213.05e3, T0=90.19, Tsat=lambda p: 1/(1/90.19-259.8/213053.8*np.log(p/101325)), psat=lambda T: psat_o2(T))
H2 = dict(rho=70.8, cl=9700., cpv=12000., Rv=4124.2, Z=.905, hfg=446.1e3, T0=20.27, Tsat=lambda p: float(np.interp(np.log(p), np.log(PH2[:, 1]), PH2[:, 0])), psat=lambda T: float(np.exp(np.interp(T, PH2[:, 0], np.log(PH2[:, 1])))))
FREE, REST, THRUST = (5., 20., 2., .2), (30., 100., 2., .3), (30., 100., 10., .5)      # surface coefficients h_i, h_s, h_b in W/m2/K and wall-heat share f_s


class Tank:
    """State: pressurant and vapor mass, gas energy, layer temperature, bulk mass, bulk temperature. Gas energy is c_v T."""

    def __init__(s, V, A, liq, ml, Tl, pset, Tu=None):
        s.V, s.A, s.q = V, A, liq; s.ms = liq['rho']*A*.05; Tu = Tl if Tu is None else Tu; Vu = V-ml/liq['rho']
        pv = min(liq['psat'](Tl), pset); mv = pv*Vu/(liq['Z']*liq['Rv']*Tu); mg = (pset-pv)*Vu/(RHE*Tu)
        s.cvv = liq['cpv']-liq['Z']*liq['Rv']; s.y = np.array([mg, mv, (mg*(CPHE-RHE)+mv*s.cvv)*Tu, Tl, ml-s.ms, Tl])
        s.K = liq['hfg']+liq['cl']*liq['T0']+101325/liq['rho']-liq['cpv']*liq['T0']

    def look(s, y):
        q = s.q; mg, mv, E, Ts, ml, Tl = y; Tu = E/(mg*(CPHE-RHE)+mv*s.cvv); Vu = s.V-(ml+s.ms)/q['rho']
        return Tu, Vu, (mg*RHE+q['Z']*mv*q['Rv'])*Tu/Vu, q['Z']*mv*q['Rv']*Tu/Vu

    def rate(s, y, c, mout=0., mdg=0., Tg=300., Qu=0., Ql=0.):
        q = s.q; Tu, Vu, p, pv = s.look(y); mg, mv, E, Ts, ml, Tl = y; Ti = q['Tsat'](pv); A = s.A; rho, cl = q['rho'], q['cl']
        # a bulk warmer than its surface turns over and mixes
        qu, qs, qb = c[0]*A*(Tu-Ti), c[1]*A*(Ti-Ts), (c[2] if Ts >= Tl else max(500., c[2]))*A*(Ts-Tl); Tx = Ti if qu >= qs else Tu
        ev = (qu-qs)/(q['hfg']+q['cpv']*(Tx-q['T0'])-cl*(Ts-q['T0'])-(p-101325)/rho)
        dE = mdg*CPHE*Tg+Qu-qu+ev*q['cpv']*Tx-p*(mout+ev)/rho
        return np.array([mdg, ev, dE, (c[3]*Ql+qs-qb-ev*cl*(Ts-Tl))/(s.ms*cl), -mout-ev, ((1-c[3])*Ql+qb)/(ml*cl)])

    def energy(s, y):
        return y[2]+s.K*y[1]+s.q['cl']*(s.ms*y[3]+y[4]*y[5])

    def live(s, t_end, dt, c, pset=None, mout=0., Tg=300., Qu=0., Ql=0.):
        """Explicit steps. Returns helium used and the energy-balance error as a share of the heat that crossed the surface."""
        y = s.y.copy(); used = 0.; ein = 0.; U0 = s.energy(y); X = 0.
        for i in range(int(round(t_end/dt))):
            Tu, Vu, p, pv = s.look(y); m = min(max((pset-p)*Vu/(RHE*Tg*.1), 0.), 60.) if pset else 0.
            d = s.rate(y, c, mout, m, Tg, Qu, Ql); ein += dt*(m*CPHE*Tg+Qu+Ql-mout*(s.q['cl']*y[5]+p/s.q['rho'])); X += dt*abs(c[0]*s.A*(Tu-s.q['Tsat'](pv)))
            # the layer and bulk are carried as energies, so that nothing is lost when mass moves
            El = y[4]*y[5]+dt*(d[4]*y[5]+y[4]*d[5]); y = y+dt*d; y[5] = El/y[4]; used += m*dt
        s.y = y; return used, (s.energy(y)-U0-ein)/max(X, 1.)

    def coast(s, t_end, c, Qu=0., Ql=0., pvent=1e9, pstop=1e9):
        """Coast: explicit midpoint, step at most 60 s and a quarter of the fastest time constant. Vents to pvent after each step."""
        y = s.y.copy(); t = 0.; vent = 0.; n = 0; q = s.q
        while t < t_end-1e-6:
            Tu, Vu, p, pv = s.look(y); Ti = q['Tsat'](pv)
            tau = min(y[2]/Tu/(c[0]*s.A), s.ms*q['cl']/((c[1]+(c[2] if y[3] >= y[5] else max(500., c[2])))*s.A), y[1]*q['hfg']**2/((c[0]+c[1])*s.A*Ti*Ti*q['Rv']))
            dt = min(60., .25*tau, t_end-t); k = s.rate(y+.5*dt*s.rate(y, c, Qu=Qu, Ql=Ql), c, Qu=Qu, Ql=Ql); y = y+dt*k; t += dt; n += 1
            Tu, Vu, p, pv = s.look(y)
            if p >= pstop: break
            if p > pvent:
                M = y[0]+y[1]; cp = (y[0]*CPHE+y[1]*q['cpv'])/M; Rm = (y[0]*RHE+y[1]*q['Z']*q['Rv'])/M; dm = (p-pvent)*Vu/(cp/(cp-Rm)*Rm*Tu)
                y[2] -= cp*Tu*dm; y[0] *= 1-dm/M; y[1] *= 1-dm/M; vent += dm
        s.y = y; return t, vent, n


def bottle(V, p0, T0, p1, mw=0., cw=900., hA=0., mdot=.4, dt=.02, T_wall=None):
    """Helium bottle emptied at mdot from p0 to p1 with a wall of heat capacity mw*cw. Returns gas used, gas left, temperature."""
    m = p0*V/(RHE*T0+p0*BHE); m0 = m; T = T0; Tw = T0; cv = CPHE-RHE
    while m*RHE*T/(V-m*BHE) > p1:
        p = m*RHE*T/(V-m*BHE); Q = hA*(Tw-T); E = m*cv*T+dt*(Q-mdot*(cv*T+p*V/m)); m -= mdot*dt; T = E/(m*cv); Tw -= dt*Q/(mw*cw) if mw else 0.
    return m0-m, m, T


def pull_through(mdot, rho, a):
    """Liquid depth over a plain outlet at which gas is drawn in."""
    return .69*((mdot/rho)**2/a)**.2


def psat_o2(T):
    return 101325*np.exp(213053.8/259.8*(1/90.19-1/T))


# ---------------------------------------------------------------- PRP-M21: structure of the exhaust jet
YO2 = .2320; SIG = 5.670374e-8; KB = 1.380649e-23; HP_, CL = 6.62607015e-34, 2.99792458e8


def full_expansion(Me, q, g):
    """Mach number and diameter (in exit diameters) of the jet once its pressure equals the pressure outside. q = pe/pa."""
    Mj = np.sqrt(2/(g-1)*((1+(g-1)/2*Me*Me)*q**((g-1)/g)-1))
    return Mj, np.sqrt(Me/Mj*((1+(g-1)/2*Mj*Mj)/(1+(g-1)/2*Me*Me))**((g+1)/(2*(g-1))))


def cell(Me, q, g):
    Mj, Dj = full_expansion(Me, q, g); return np.pi/2.40483*np.sqrt(Mj*Mj-1)*Dj


def prandtl_meyer(M, g):
    k = np.sqrt((g+1)/(g-1)); s = np.sqrt(np.maximum(M*M-1, 0.)); return np.degrees(k*np.arctan(s/k)-np.arctan(s))


def core_len(Me):
    return 3.45*(1+.38*Me)**2                    # exit diameters, SP-8072 figure 11


def euler_jet(Me, ppa, rho_ratio, g, n=20, Lx=7., Lr=1.5, tconv=10., tav=.35):
    """Axisymmetric inviscid jet into still gas: second order in space (minmod) and time (Heun), HLLC flux. Lengths in exit
    diameters, ambient pressure and density 1. It runs for tconv passages through the length Lx, and below about 8 the start of the jet is still
    in the picture. Returns x, r and the mean of density, velocities and pressure over the last part tav of the time."""
    nx, nr = int(Lx*n), int(Lr*n); dx = 1./n; r = (np.arange(nr)+.5)*dx; rf = np.arange(nr+1)*dx; G1 = g-1
    ue = Me*np.sqrt(g*ppa/rho_ratio); W = np.zeros((4, nx+4, nr+4)); W[0] = 1.; W[3] = 1.
    inn = np.zeros(nr+4, bool); inn[:2+n//2] = True

    def bc(W):
        W[:, :, 1] = W[:, :, 2]; W[:, :, 0] = W[:, :, 3]; W[2, :, :2] *= -1
        W[:, :, -2:] = W[:, :, -3:-2]; W[3, :, -2:] = 1.
        W[:, -2:] = W[:, -3:-2]; W[0, :2] = 1.; W[1:3, :2] = 0.; W[3, :2] = 1.
        W[0][:2, inn] = rho_ratio; W[1][:2, inn] = ue; W[3][:2, inn] = ppa
        return W

    def flux(L, Rr, d):                          # d: index of the normal velocity
        t = 3-d; rl, ul, vl, pl = L[0], L[d], L[t], L[3]; rr, ur, vr, pr = Rr[0], Rr[d], Rr[t], Rr[3]
        al = np.sqrt(g*pl/rl); ar = np.sqrt(g*pr/rr); sl = np.minimum(ul-al, ur-ar); sr = np.maximum(ul+al, ur+ar)
        el = pl/G1+.5*rl*(ul*ul+vl*vl); er = pr/G1+.5*rr*(ur*ur+vr*vr); ql = rl*(sl-ul); qr = rr*(sr-ur)
        sm = (pr-pl+ql*ul-qr*ur)/(ql-qr); k = sm >= 0
        rk = np.where(k, rl, rr); uk = np.where(k, ul, ur); vk = np.where(k, vl, vr); pk = np.where(k, pl, pr); ek = np.where(k, el, er); sk = np.where(k, sl, sr); qk = np.where(k, ql, qr)
        star = np.where(k, sl < 0, sr > 0); rs = qk/(sk-sm); ps = pk+qk*(sm-uk); es = ((sk-uk)*ek-pk*uk+ps*sm)/(sk-sm)
        U = np.where(star, sm, uk); P_ = np.where(star, ps, pk); E = np.where(star, es, ek)
        F = np.empty_like(L); m = np.where(star, rs, rk)*U; F[0] = m; F[d] = m*U+P_; F[t] = m*vk; F[3] = U*(E+P_); return F

    def lim(a, b): return np.where(a*b > 0, np.where(np.abs(a) < np.abs(b), a, b), 0.)

    def rhs(W):
        d = np.diff(W, axis=1); s = lim(d[:, :-1], d[:, 1:]); c = W[:, 1:-1]; Fx = flux((c+.5*s)[:, :-1, 2:-2], (c-.5*s)[:, 1:, 2:-2], 1)
        d = np.diff(W, axis=2); s = lim(d[:, :, :-1], d[:, :, 1:]); c = W[:, :, 1:-1]; Fr = flux((c+.5*s)[:, 2:-2, :-1], (c-.5*s)[:, 2:-2, 1:], 2)
        o = -(Fx[:, 1:]-Fx[:, :-1])/dx-(Fr[:, :, 1:]*rf[1:]-Fr[:, :, :-1]*rf[:-1])/(r*dx); o[2] += W[3, 2:-2, 2:-2]/r; return o

    def prim(U):
        U[0] = np.maximum(U[0], 1e-3); u = U[1]/U[0]; v = U[2]/U[0]; return np.stack([U[0], u, v, np.maximum(G1*(U[3]-.5*U[0]*(u*u+v*v)), 1e-3)])
    W = bc(W); c = (slice(None), slice(2, -2), slice(2, -2)); t = 0.; tend = tconv*Lx/ue; A = 0.; nt = 0
    while t < tend:
        dt = .75*dx/(np.abs(W[1])+np.abs(W[2])+1.4*np.sqrt(g*W[3]/W[0])).max(); V = W[c]
        U = np.stack([V[0], V[0]*V[1], V[0]*V[2], V[3]/G1+.5*V[0]*(V[1]**2+V[2]**2)]); k1 = rhs(W)
        W1 = W.copy(); W1[c] = prim(U+dt*k1); W1 = bc(W1); W[c] = prim(U+.5*dt*(k1+rhs(W1))); W = bc(W); t += dt
        if t > (1-tav)*tend: A = A+W[c]; nt += 1
    return (np.arange(nx)+.5)*dx, r, A/nt


def steady_jet(Me, q, g, X=5., n=200, wall=0.):
    """The same jet without eddies: the steady equations marched downstream from the nozzle, which a flow faster than sound allows. The jet's
    edge is a free surface at the outside pressure, so no air mixes in. Flow slower than sound can't be marched, so a flat shock can't form: above
    q = 2, where real jets have one, the shocks cross too far downstream. For q below 0.8 the small slow core behind the first shock on the axis is held at the speed of sound, which moves the
    means by 1 to 2% and makes the steps very short below 0.6. Second order across (minmod) and along (Heun), HLL flux between n rings of
    equal width that follow the edge. The gas leaves parallel to the axis, or with wall fans out evenly up to that many degrees at the wall, a rough
    start. Exit diameters, pressure over the outside's, density over the exit's.
    Returns x, the edge's radius, and density, velocities and pressure by station and ring."""
    k = (g-1)/g; W = np.array([np.ones(n), np.full(n, Me*np.sqrt(g*q)), np.zeros(n), np.full(n, float(q))]); R_, x = .5, 0.; et = np.arange(n+1)/n; a = np.radians(wall)*(et[:-1]+.5/n); W[1:3] = W[1]*np.cos(a), W[1]*np.sin(a)

    def heat(W): return g/(g-1)*W[3]/W[0]+.5*(W[1]**2+W[2]**2)

    def along(W): return np.stack([W[0]*W[1], W[0]*W[1]**2+W[3], W[0]*W[1]*W[2], W[0]*W[1]*heat(W)])

    def across(W): return np.stack([W[0]*W[2], W[0]*W[1]*W[2], W[0]*W[2]**2+W[3], W[0]*W[2]*heat(W)])

    def slopes(W):                               # of the two Mach lines
        a2 = g*W[3]/W[0]; u, v = W[1], W[2]; d = np.maximum(u*u-a2, 1e-3*a2); s = np.sqrt(a2*np.maximum(u*u+v*v-a2, 0.)); return (u*v-s)/d, (u*v+s)/d

    def prim(F):
        v = F[2]/F[0]; A = 1-k/2; u = (F[1]+np.sqrt(np.maximum(F[1]**2-4*F[0]**2*A*k*(F[3]/F[0]-v*v/2), 0.)))/(2*F[0]*A); return np.stack([F[0]/u, u, v, np.maximum(F[1]-F[0]*u, 1e-3)])

    def rate(W, R_):
        r, u, v, p = W[:, -1]; m2 = (u*u+v*v)*r/(g*p); s = np.tan(np.arctan2(v, u)+np.sqrt(max(m2-1, .01))/(g*p*m2)*(p-1.))      # the edge turns until its pressure is the outside's
        d = np.diff(np.concatenate([W[:, :1]*np.array([[1.], [1.], [-1.], [1.]]), W, W[:, -1:]], 1), axis=1); a, b = d[:, :-1], d[:, 1:]; l = np.where(a*b > 0, np.where(np.abs(a) < np.abs(b), a, b), 0.)
        L, Q = (W+.5*l)[:, :-1], (W-.5*l)[:, 1:]; sf = s*et[1:-1]; l1, l2 = slopes(L); q1, q2 = slopes(Q); lo = np.minimum(np.minimum(l1, q1)-sf, 0.); hi = np.maximum(np.maximum(l2, q2)-sf, 0.); FL, FR = along(L), along(Q)
        f = np.zeros((4, n+1)); f[:, 1:-1] = (hi*(across(L)-sf*FL)-lo*(across(Q)-sf*FR)+lo*hi*(FR-FL))/(hi-lo); f[:, -1] = (0., -s, 1., 0.); o = -np.diff(f*et*R_, axis=1); o[2] += W[3]*R_/n; return o, s

    ring = .5*np.diff(et*et); out = [(x, R_, W)]
    while x < X:
        lo, hi = slopes(W); dx = .4*R_/n/max(np.abs(lo).max(), np.abs(hi).max(), .05); U = along(W)*ring*R_**2; k1, s1 = rate(W, R_); R1 = R_+dx*s1; k2, s2 = rate(prim((U+dx*k1)/(ring*R1**2)), R1)
        R_ += .5*dx*(s1+s2); W = prim((U+.5*dx*(k1+k2))/(ring*R_**2)); x += dx; out.append((x, R_, W))
    return tuple(np.array(v) for v in zip(*out))


def near_axis(R_, v, rad=.125):
    """Mean over the circle of radius rad around the axis. On the axis itself every shock meets in a point, and its peak grows with the number of rings."""
    e = np.minimum(np.arange(v.shape[1]+1)/v.shape[1]*R_[:, None], rad); w = np.diff(e*e, axis=1); return (v*w).sum(1)/w.sum(1)


def turns(x, v, s=1, m=.33):
    """Where v is highest (s = 1) or lowest (s = -1) within m on both sides."""
    return [i for i in range(1, len(x)-1) if s*v[i] >= (s*v[np.abs(x-x[i]) <= m]).max() and .3 < x[i] < x[-1]-m]


class Exhaust:
    """One propellant mixture mixed with air at constant pressure. Y: share of the mass that came from the nozzle."""
    G4 = None

    def __init__(s, fuel, ox, mr, pc, eps, p=1.01325, Ta=288.15, Tch=None):
        if Exhaust.G4 is None: Exhaust.G4 = Gas(EL)
        s.g = Exhaust.G4; s.b, h0 = mix(fuel, ox, mr); one = np.ones(1)
        if Tch: h0 = s.g.eq('T', s.b+1e-12, one*pc, one*Tch)['h']                     # heated, not burned
        s.r = rocket(fuel, ox, mr, pc, eps) if not Tch else expand(Gas(['H']), s.b[:, :1], h0, one*pc, one*eps)
        e = s.r['e']; s.b = s.b[0]; s.h0 = float(h0[0]); s.p = p; s.Ta = Ta
        s.Te = float(e['T'][0]); s.Me = float(s.r['Me'][0]); s.gam = float(e['gs'][0]); s.pe = float(s.r['pepc'][0]*pc); s.ue = s.Me*float(e['a'][0]); s.M = float(e['M'][0]); s.Tc = float(s.r['c']['T'][0])
        sub = Gas([k for i, k in enumerate(EL) if s.b[i] > 0]); s.x = dict(zip(sub.names, e['n'][0]/e['nt'][0])); s.cp = float(e['cpf'][0])
        q = s.pe/p; s.Mj, s.Dj = full_expansion(s.Me, q, s.gam); s.Tj = s.Te*q**(-(s.gam-1)/s.gam); s.rj = p*1e5*s.M/(R*s.Tj); s.uj = s.Mj*np.sqrt(s.gam*R/s.M*s.Tj)
        s.ba = np.array([0., 2*YO2/(2*AW['O']), 0., 2*(1-YO2)/(2*AW['N'])]); s.i = {n: k for k, n in enumerate(s.g.names)}
        s.ha = float(s.hs(np.array([Ta]), 'O2')[0]*YO2/(2*AW['O'])+s.hs(np.array([Ta]), 'N2')[0]*(1-YO2)/(2*AW['N']))
        H, O, C, N = s.b; s.sO2 = max(1e-6, (2*C+H/2-O)*AW['O']); s.Yst = 1/(1+s.sO2/YO2)      # kg of oxygen each kg of exhaust still needs
        s.ne = np.zeros(len(s.g.names))
        for n, v in s.x.items(): s.ne[s.i[n]] = v/s.M
        s.na = np.zeros(len(s.g.names)); s.na[s.i['O2']] = YO2/(2*AW['O']); s.na[s.i['N2']] = (1-YO2)/(2*AW['N'])

    def hs(s, T, n):
        return R*T*s.g.th(T)[1][:, s.i[n]]

    def complete(s, Y):
        """Moles per kg after complete combustion; surplus fuel stays as CO and H2 in the exit's proportion."""
        n = s.ne*Y+s.na*(1-Y); i = s.i; f = n[i['CO']]+n[i['H2']]; ox = n[i['O2']]+.5*(n[i['O']]+n[i['OH']]*.5); b = min(f, 2*ox); sh = n[i['CO']]/f if f else 0.
        n = n.copy(); n[i['CO']] -= b*sh; n[i['CO2']] += b*sh; n[i['H2']] -= b*(1-sh); n[i['H2O']] += b*(1-sh); n[i['O2']] -= .5*b; return np.maximum(n, 0.)

    def T_of(s, n, h):
        """Temperature at which moles n (rows) hold the enthalpies h, J/kg."""
        lo, hi = np.full(len(h), 200.), np.full(len(h), 4500.)
        for k in range(34):
            md = .5*(lo+hi); up = R*md*(n*s.g.th(md)[1]).sum(1) < h; lo, hi = np.where(up, md, lo), np.where(up, hi, md)
        return lo

    def state(s, Y, burn=True, u=None, lost=0.):
        """Temperature, density and composition (mole fractions) after mixing; equilibrium when burn, otherwise the exit's composition. lost: heat not yet released, J per kg of mixture."""
        Y = np.atleast_1d(np.asarray(Y, float)); u = Y*s.uj if u is None else u; h = Y*s.h0+(1-Y)*s.ha-.5*u*u-lost; T = np.zeros(len(Y)); X = np.zeros((len(Y), len(s.ne)))
        for k, y in enumerate(Y):
            X[k] = s.complete(y) if burn else s.ne*y+s.na*(1-y)
        T = s.T_of(X, h)
        hot = burn & (T > 1500)
        if np.any(hot):
            b = Y[hot, None]*s.b+(1-Y[hot, None])*s.ba; o = s.g.eq('H', b, np.full(hot.sum(), s.p), h[hot], T0=np.minimum(T[hot], 2800.)); T[hot] = o['T']; X[hot] = o['n']
        nt = X.sum(1); return T, s.p*1e5/(nt*R*T), X/nt[:, None]

    def heat(s):
        """Heat released per kg of exhaust when its CO and H2 burn completely, at 298 K."""
        T0 = np.array([298.15]); dh = {n: s.hs(T0, n)[0] for n in ('CO', 'CO2', 'H2', 'H2O')}; x = s.x.get
        return (x('CO', 0)*(dh['CO']-dh['CO2'])+(x('H2', 0)+.5*x('OH', 0)+.5*x('H', 0))*(dh['H2']-dh['H2O']))/s.M


EGGERS = ((24.93, .9577), (30.92, .8800), (43.93, .6640), (65.7, .4165), (90.86, .2712))      # NASA TN D-3601, appendix B: distance in exit radii, axis speed over exit speed
SGY = .40                                          # rms of the exhaust share over sqrt(Y(1-Y)), at most half the share, Tuned


def unburned(y, Yst):
    """Exhaust whose fuel has not burned yet, kg per kg of mixture: mean of max(0, (Y-Yst)/(1-Yst)) over a normal distribution about y."""
    y = np.asarray(y, float); s_ = np.maximum(np.minimum(SGY*np.sqrt(np.maximum(y*(1-y), 0.)), .5*y), 1e-9); z = (y-Yst)/s_
    return np.minimum(y, s_/(1-Yst)*(z*ndtr(z)+np.exp(-.5*z*z)/np.sqrt(2*np.pi)))


def jet_field(ex, De, xs, nr=120, burn=True):
    """Mean mixing field of one free jet. Returns per station: axis share and speed, half widths, heat released so far, radial arrays."""
    D = ex.Dj*De; mj = np.pi/4*D*D*ex.rj*ex.uj; xc = core_len(ex.Me)*De; yt = np.linspace(0, 1, 101)**(1 if ex.Yst > .1 else 2)
    fuel = lambda y: np.maximum(0., (y-ex.Yst)/(1-ex.Yst)); left = lambda y: unburned(y, ex.Yst)
    Tt, rt, Xt = ex.state(yt, burn, None, (left(yt)-fuel(yt))*ex.heat() if burn else 0.); Tt[0] = ex.Ta       # heat is held back where fuel and air are only mixed on average
    rs = 1.2 if not burn else float(np.interp(ex.Yst, yt, rt)); ds = D*np.sqrt(ex.rj/rs); da = D*np.sqrt(ex.rj/1.2); xf = xc+5*ds*(1/ex.Yst-1); out = []
    for x in xs:
        if x <= xc: rc, uc, yc = D/2*(1-x/xc), 1., 1.
        else:
            d = lambda k: x-xc if x <= xf else (xf-xc)+(x-xf)
            rc = 0.; z = min(x, xf)-xc; w = max(x-xf, 0.); uc = 1/(1+z/(6.2*ds)+w/(6.2*da)); yc = 1/(1+z/(5*ds)+w/(5*da))
        def prof(b, k):
            h = 4.5*b*max(1, k)/nr; r = rc+(np.arange(nr)+.5)*h; e = (r-rc)/b; u = uc*np.exp(-np.log(2)*e*e); y = yc*np.exp(-np.log(2)*(e/k)**2)
            ro = np.interp(y, yt, rt); dA = 2*np.pi*r*h; return r, u, y, ro, dA
        b, k = .1*D+.05*x, 1.15
        for it in range(30):
            r, u, y, ro, dA = prof(b, k); c = np.pi*rc*rc*ex.rj; J = (c+(ro*u*u*dA).sum())*ex.uj**2; F = (c+(ro*u*y*dA).sum())*ex.uj
            b *= np.clip(mj*ex.uj/J, .5, 2.)**(.5 if x > xc else .7); k *= np.clip(mj/F, .7, 1.4)**.8; k = np.clip(k, .5, 1.9)
        r, u, y, ro, dA = prof(b, k); lf = left(y); c = np.pi*rc*rc*ex.rj
        out.append(dict(x=x, uc=uc, yc=yc, b=b, k=k, J=J/(mj*ex.uj), F=F/mj, ent=(c+(ro*u*dA).sum())*ex.uj/mj, left=(c+(ro*u*lf*dA).sum())*ex.uj/mj, r=r, y=y, u=u*ex.uj, T=np.interp(y, yt, Tt), rho=ro))
    for o in out: o['burned'] = float(np.clip(1-o['left']/o['F'], 0, 1))
    return dict(D=D, mj=mj, xc=xc, xf=xf, st=out, yt=yt, Tt=Tt, rt=rt, Xt=Xt)


# ---------------------------------------------------------------- PRP-M22: light from the exhaust
LAM = np.arange(390., 731., 10.)                   # nm


def cmf(l):
    """CIE 1931 color matching functions, sums of split Gaussians (Wyman, Sloan and Shirley 2013, coefficients from memory, unconfirmed)."""
    g = lambda m, a, b: np.exp(-.5*((l-m)/np.where(l < m, a, b))**2)
    return np.array([1.056*g(599.8, 37.9, 31.0)+.362*g(442., 16., 26.7)-.065*g(501.1, 20.4, 26.2), .821*g(568.8, 46.9, 40.5)+.286*g(530.9, 16.3, 31.1), 1.217*g(437., 11.8, 36.)+.681*g(459., 26., 13.8)])


CM = cmf(LAM); C2 = HP_*CL/KB


def planck(l, T):
    """Radiance of a black body, W/(m2 sr nm). l in nm."""
    w = l*1e-9; return 2*HP_*CL**2/w**5/(np.exp(np.minimum(C2/(w*T), 700.))-1)*1e-9


def xyz(rad):
    """Luminance-weighted X, Y, Z (cd/m2) of a spectrum given on LAM, last axis."""
    return 683*(rad[..., None, :]*CM).sum(-1)*10.


def bbY(T): return xyz(planck(LAM, T))


SOOT = 6*np.pi*.26/1900.                           # absorption per unit soot mass times wavelength, m3/kg: 6 pi E / density
soot_k = lambda l, load: SOOT/(l*1e-9)*load        # 1/m; load = kg of soot per m3 of gas
# CO + O: photons per m3, s and nm for unit concentrations (1/m3), 1e-27 units, and activation temperature K (Raposo et al. 2021, table S.1)
COO = np.array([(386.1, 3.203, 1510), (404.3, 2.64, 1345), (422.4, 2.176, 1226), (440.4, 1.844, 1156), (458.2, 1.569, 1102), (484.8, 1.287, 1088), (502.4, 1.107, 1071), (519.9, 0.964, 1081), (537.2, 0.85, 1099), (554.5, 0.725, 1085), (580.1, 0.599, 1113), (605.5, 0.491, 1119), (622.2, 0.439, 1141), (638.9, 0.39, 1156), (655.4, 0.35, 1170), (671.8, 0.317, 1198), (696.1, 0.279, 1272)])


def coo_photons(l, T):
    return 1e-27*np.interp(l, COO[:, 0], COO[:, 1])*np.exp(-np.interp(l, COO[:, 0], COO[:, 2])/T)


NAF = (.641, .320); NAL = (588.995, 589.592); NAG = 4e9     # oscillator strengths, wavelengths nm, Lorentz half width at half maximum at 1 atm, Hz


def na_width(NL, p=1.):
    """Equivalent width, nm, of the two sodium D lines for a column of NL atoms per m2 at p atm; linear when thin, square root when thick."""
    w = 0.
    for f, l in zip(NAF, NAL):
        S_ = 2.654e-6*f*NL; u = S_/(2*np.pi*NAG*p); w = w+S_/np.sqrt(1+np.pi*u/2)*(l*1e-9)**2/CL*1e9
    return w


class Emit:
    """Emission of mixed gas. soot: kg of soot per kg of exhaust; na: free sodium atoms per exhaust molecule; tox: soot burn-out time, s."""

    def __init__(s, ex, soot, na, fld=None, dTs=0.):
        s.ex, s.soot, s.na, s.dTs = ex, soot, na, dTs; s.yt = np.linspace(0, 1, 101) if fld is None else fld['yt']; s.T, s.rho, s.X = ex.state(s.yt) if fld is None else (fld['Tt'], fld['rt'], fld['Xt']); s.T = s.T.copy(); s.T[0] = ex.Ta
        n = ex.p*1e5/(KB*s.T); i = ex.i; s.nCO, s.nO = n*s.X[:, i['CO']], n*s.X[:, i['O']]
        s.nNa = na*s.yt*s.rho/ex.M*6.02214e23           # atoms per m3, conserved with the exhaust
        s.load = soot*s.yt*s.rho
        s.jco = np.array([HP_*CL/(LAM*1e-9)*coo_photons(LAM, t)*a*b/(4*np.pi) if t > 1000 else 0*LAM for t, a, b in zip(s.T, s.nCO, s.nO)])     # W/(m3 sr nm)

    def at(s, Y):
        f = lambda a: float(np.interp(Y, s.yt, a)); T = f(s.T); k = soot_k(LAM, f(s.load)); js = k*planck(LAM, max(T-s.dTs, 300.)); jc = np.array([np.interp(Y, s.yt, s.jco[:, m]) for m in range(len(LAM))]); return T, k, js, jc, f(s.nNa)

    def chord(s, Yp, ds, burn=None):
        """Radiance along paths. Yp (paths, steps), ds (paths, steps) in m. Returns XYZ from soot, CO + O and sodium, and the soot optical depth at 550 nm."""
        T = np.interp(Yp, s.yt, s.T); ld = np.interp(Yp, s.yt, s.load)*(1. if burn is None else burn); k = soot_k(LAM, ld[..., None]); tau = np.cumsum(k*ds[..., None], 1); tr = np.exp(-(tau-.5*k*ds[..., None])); e = 1-np.exp(-k*ds[..., None])
        Ls = (planck(LAM, np.maximum(T-s.dTs, 300.)[..., None])*np.exp(-(tau-k*ds[..., None]))*e).sum(1); jc = np.stack([np.interp(Yp, s.yt, s.jco[:, m]) for m in range(len(LAM))], -1); Lc = (jc*tr*ds[..., None]).sum(1)
        N = np.interp(Yp, s.yt, s.nNa); col = (N*ds).sum(1); W = na_width(np.maximum(col, 1.), s.ex.p/1.01325); B = (planck(589.3, T)*N*ds*np.exp(-soot_k(589.3, ld*ds).cumsum(1))).sum(1)/np.maximum(col, 1.)
        return xyz(Ls), xyz(Lc), (683*cmf(np.array([589.3]))[:, 0][None]*(B*W)[:, None]), tau[:, -1, int(np.argmin(abs(LAM-550)))]


def jet_light(em, fld, xmax, tox=8e-3, ny=24, ns=60):
    """Side-on light of the jet: luminous intensity per meter of length (cd/m) by source, axis luminance and optical depth at each station."""
    out = []; t = 0.; xl = 0.
    for o in fld['st']:
        if o['x'] > xmax: break
        if o['x'] > fld['xc']: t += (o['x']-max(xl, fld['xc']))/max(o['uc']*em.ex.uj, 50.)
        xl = o['x']; rm = o['r'][np.argmax(o['y'] < .03)] if (o['y'] < .03).any() else o['r'][-1]; y = (np.arange(ny)+.5)*rm/ny; h = np.sqrt(np.maximum(rm*rm-y*y, 0)); z = (np.arange(ns)+.5)/ns*2-1
        rr = np.hypot(y[:, None], h[:, None]*z[None]); Yp = np.interp(rr, o['r'], o['y'], right=0.); ds = np.repeat(2*h[:, None]/ns, ns, 1)
        sh = np.clip((Yp-.5*em.ex.Yst)/(.5*em.ex.Yst), .05, 1.); a, c, n, tau = em.chord(Yp, ds, sh*np.exp(-t/tox)); I = lambda q: 2*q.sum(0)*rm/ny
        out.append(dict(x=o['x'], soot=I(a), co=I(c), na=I(n), L0=(a+c+n)[0], tau=tau[0], w=2*rm))
    return out


def total(ls, k=None):
    """Luminous intensity, cd, of a list of stations: trapezoid over length. Lambert's law is ignored, so this is the side view."""
    x = np.array([o['x'] for o in ls]); f = lambda n: np.array([o[n] for o in ls]); q = f('soot')+f('co')+f('na') if k is None else f(k); return ((q[1:]+q[:-1])/2*np.diff(x)[:, None]).sum(0)


# ---------------------------------------------------------------- PRP-M23: sound at a listener
TO = 10.**(np.arange(0, 41)/10)                    # one-third-octave band centers, 1 Hz to 10 kHz
SPEC = np.array([(.002, -.5), (.005, 6.2), (.01, 9.8), (.02, 10.9), (.05, 8.9), (.1, 5.4), (.2, .5), (.5, -7.2), (1., -13.3), (2., -19.3), (5., -26.9)])      # NASA SP-8072 figure 5, read from the scan at 400 points per inch: 10 log of W(f)U/(W d) against f d/U
DIRT = {.015: [(0, -6), (22, -3), (30, 0), (45, 4), (57, 6.5), (65, 5), (75, 1.5), (85, -2.5), (90, -4.5), (100, -6), (120, -9), (150, -12.5), (180, -13)],
        .15: [(0, -12), (22, -8), (40, -3), (50, 1), (60, 4), (70, 4.5), (80, 3.5), (90, .5), (110, -1.5), (120, -3), (135, -6), (150, -9.5), (180, -11)],
        1.5: [(0, -12), (22, -8), (40, -3), (55, 2.5), (65, 4), (80, 1), (90, .3), (110, -1), (130, -2.5), (145, -4.5), (180, -6)]}         # Hart, Gee and Cook 2023, figure 8


def directivity(St, th):
    """dB relative to a source that radiates evenly, th in degrees from the exhaust's direction. Each curve is shifted so that its power average is 0 dB."""
    k = sorted(DIRT); v = []; a = np.arange(0, 181.)
    for s_ in k:
        c = np.array(DIRT[s_], float); w = np.interp(a, c[:, 0], c[:, 1]); m = 10*np.log10((10**(w/10)*np.sin(np.radians(a))).sum()/np.sin(np.radians(a)).sum()); v.append(np.interp(th, c[:, 0], c[:, 1])-m)
    return np.interp(np.log(St), np.log(k), v)


def absorb(f, T=288.15, rh=.6, p=101325.):
    """Absorption of sound in still air, dB/m, ISO 9613-1. rh: relative humidity as a share."""
    ps = 10**(-6.8346*(273.16/T)**1.261+4.6151); h = 100*rh*ps*101325/p; pr = p/101325; t = T/293.15
    fo = pr*(24+4.04e4*h*(.02+h)/(.391+h)); fn = pr*t**-.5*(9+280*h*np.exp(-4.170*(t**(-1/3)-1)))
    return 8.686*f*f*(1.84e-11/pr*np.sqrt(t)+t**-2.5*(.01275*np.exp(-2239.1/T)/(fo+f*f/fo)+.1068*np.exp(-3352./T)/(fn+f*f/fn)))


def bands(F, ue, De, n=1, eta=.005, f=TO):
    """Sound power in each one-third-octave band, dB re 1 pW. n nozzles count as one of equal area."""
    W = .5*eta*F*ue; d = De*np.sqrt(n); g = lambda s_: 10**(np.interp(np.log(s_), np.log(SPEC[:, 0]), SPEC[:, 1], left=-99, right=-99)/10)
    s_ = np.logspace(np.log10(.0005), np.log10(50), 4000); ext = lambda q: np.where(q < .002, 10**0*(q/.002)**2, np.where(q > 5, 10**-2.7*(q/5)**-2, g(np.clip(q, .002, 5)))); nrm = np.trapezoid(ext(s_), s_)
    St = f*d/ue; return 10*np.log10(np.maximum(W/1e-12*ext(St)/nrm*St*(10**.05-10**-.05), 1e-9)), St, 10*np.log10(W/1e-12)


def listener(F, ue, De, r, th, n=1, eta=.005, refl=3., cut=0., T=288.15, rh=.6, f=TO, nl=True):
    """Level in each one-third-octave band and overall, dB re 20 uPa. cut: loss to the deflector or water, dB. nl: steepened waves refill the bands above the peak, 10 dB per decade in the spectrum density."""
    Lw, St, _ = bands(F, ue, De, n, eta, f); L0 = Lw+directivity(np.clip(St, .015, 1.5), th)-10*np.log10(4*np.pi*r*r)+refl-cut; L = L0-absorb(f, T, rh)*r
    if nl:
        k = int(np.argmax(L)); fl = L[k]-10*np.log10(f/f[k])-NLD; L = np.where(np.arange(len(f)) > k, np.maximum(L, np.minimum(L0, fl)), L)
    return L, 10*np.log10((10**(L/10)).sum())


NLD = 6.


def pad(F, ue, De, n, r, th, cut=0.):
    """Overall level at a listener r from the nozzle and th degrees from the way the exhaust leaves. Within 100 exit diameters every band
    comes from its own place along the exhaust: 7 De for the highest, 50 De for the lowest."""
    St = TO*De*np.sqrt(n)/ue; x = De*np.interp(np.log(St), np.log([.002, 5]), [50, 7])*(r < 100*De*np.sqrt(n)); a, b = r*np.cos(np.radians(th))-x, r*np.sin(np.radians(th))
    return 10*np.log10(sum(10**(listener(F, ue, De, np.hypot(a_, b), np.degrees(np.arctan2(b, a_)), n, cut=cut)[0][i]/10) for i, a_ in enumerate(a)))


# ---------------------------------------------------------------- deflector water, steam and the cloud
def psat_w(T):
    return 101325*10**(-6.8346*(273.16/T)**1.261+4.6151)


def wet_mix(ex, a, w, u=0., rh=.5, Tw=288.15, out=(0., 288.)):
    """1 kg of exhaust, a kg of air and w kg of water at 1 atm. out: kg of water that has rained out, and its temperature. Returns temperature, steam (kg), fog (kg) and specific volume (m3/kg)."""
    Y = 1/(1+a); n = ex.complete(Y)*(1+a); i = ex.i['H2O']; xv = rh*psat_w(ex.Ta)/101325; vap = xv/(1-xv)*a/.02896; hv = lambda T: ex.hs(np.array([T]), 'H2O')[0]
    hl = lambda T: hv(298.15)-44.0e3+75.4*(T-298.15); MW = 18.015e-3; nw = n[i]+vap+(w-out[0])/MW; dry = n.copy(); dry[i] = 0.; nd = dry.sum()
    H = ex.h0+a*ex.ha+vap*hv(ex.Ta)+w/MW*hl(Tw)-out[0]/MW*hl(out[1])-.5*(1+a+w)*u*u; lo, hi = 250., 4000.

    def split(T):
        ps = psat_w(T) if T < 373.15 else 2e5; return nw if ps >= .999*101325 else min(nw, nd*ps/(101325-ps))
    for k in range(50):
        T = .5*(lo+hi); v = split(T); h = R*T*(dry*ex.g.th(np.array([T]))[1][0]).sum()+v*hv(T)+(nw-v)*hl(T); lo, hi = (T, hi) if h < H else (lo, T)
    v = split(lo); m = 1+a+w; return lo, v*MW, (nw-v)*MW, (nd+v)*R*lo/101325/m


def fog_end(ex, w, rh=.5, out=(0., 288.)):
    """Air per kg of exhaust at which the last fog evaporates; 0 if none forms."""
    for a in np.logspace(3.2, .5, 28):
        if wet_mix(ex, a, w, rh=rh, out=out)[2] > 1e-3: return a
    return 0.


def rayleigh(M, g):
    """Pressure at the stagnation point of a plate behind a normal shock, over the pressure of the stream."""
    return ((g+1)/2*M*M)**(g/(g-1))/((2*g*M*M-(g-1))/(g+1))**(1/(g-1))


def strike(ex, soot, na, dT, Dj, th, pa=1., Y=1., uh=1., delta=45.):
    """Hot layer where the jet meets a face at delta degrees. Dj and thickness th in m, pa in atm; Y and uh: exhaust share and speed ratio on the axis there.
    The gas comes to rest behind a normal shock, then expands along the face to its mean pressure. Returns pressure at rest and mean (atm), both temperatures, luminance (X, Y, Z in cd/m2) and area (m2)."""
    ps = pa*(rayleigh(ex.Mj, ex.gam) if ex.Mj > 1 else (1+(ex.gam-1)/2*ex.Mj**2)**(ex.gam/(ex.gam-1))); ps = pa+(ps-pa)*uh*uh; Y = np.array([max(Y, .05)]); b = Y[:, None]*ex.b+(1-Y[:, None])*ex.ba+1e-12
    s0 = ex.g.eq('H', b, np.array([ps*1.01325]), Y*ex.h0+(1-Y)*ex.ha, T0=np.array([2600.])); pm = pa+(max(pa, .73*ps)-pa)*np.sin(np.radians(delta))**2; T0 = float(s0['T'][0]); T = float(ex.g.eq('S', b, np.array([pm*1.01325]), s0['s'], T0=s0['T'])['T'][0])
    P_ = pm*PA; nl = na*Y[0]*P_/(KB*T)*th; ld = soot*Y[0]*P_*ex.M/(R*T); L = xyz(planck(LAM, max(T-dT, 300.))*(1-np.exp(-soot_k(LAM, ld)*th)))+683*cmf(np.array([589.3]))[:, 0]*planck(589.3, T)*float(na_width(np.array(nl), pm))
    return ps, pm, T0, T, L, np.pi/4*(1.2*Dj)**2/np.sin(np.radians(delta))


def blast(mf, r, share=.2, q=6e6):
    """Peak overpressure (Pa) at r from mf kg of unburned propellant that explodes; Sadovsky's formula, TNT 4.6 MJ/kg."""
    z = r/max(share*mf*q/4.6e6, 1e-9)**(1/3); return 84e3/z+270e3/z**2+700e3/z**3


def v2_climb(v_want):
    """Height and outside pressure ratio at which a V-2 reaches a given speed: 25 t thrust, 125 kg/s, 12.9 t, tilting to 47 degrees between 4 and 54 s."""
    t = v = h = 0.
    while v < v_want:
        m = 12900-125*t; ph = np.radians(90-43*np.clip((t-4)/50, 0, 1)); p = np.exp(-h/7900); v += .01*((245e3+45e3*(1-p))/m-g0*np.sin(ph)-.5*1.225*p*v*v*2.14*.2/m); h += .01*v*np.sin(ph); t += .01
    return t, h, np.exp(-h/7900)


def plume_checks(A7, tab):
    """PRP-M21 to PRP-M23: jet structure, light, water and sound. A7: sea-level I of the Redstone engine. tab: alcohol table."""
    AL = Table.PAIRS['LOX/ethanol 75%'][:2]; RP = Table.PAIRS['LOX/RP-1'][:2]; lb = 4.4482216; ft = .3048

    head('PRP-V23 exit pressure of the Viking engine from its published thrust')
    for Fv in (110.3e3, 110.5e3): Ae = (Fv-92.5e3)/PA; print(f"  thrust 92.5 kN at sea level and {Fv/1e3:.1f} kN in vacuum: exit area {Ae:.4f} m2, diameter {np.sqrt(4*Ae/np.pi):.3f} m")
    Ae = 17.9e3/PA
    for mr in (1.1, 1.3):
        o = []
        for pc in (12., 14., 16., 18., 20., 22.):
            e_ = np.linspace(2., 7., 26); r = tab(mr, pc, e_); F = (r['cfv']*.985*pc*1e5-PA*e_)*Ae/e_; k = np.interp(92.5e3, F[::-1], e_[::-1]); o.append(f"{pc:.0f} bar: ratio {k:.2f}, exit {np.interp(k, e_, r['pepc'])*pc/1.01325:.2f} atm")
        print(f"  MR {mr}: "+'; '.join(o))

    head('PRP-V24 shock cells: flow solutions against the formulas')
    x, R_, W = steady_jet(2.45, 1.01, 1.18, 4.6); be = np.sqrt(2.45**2-1); s_ = jn_zeros(0, 400); X = np.arange(0., 4.51, .05); J1_ = lambda z: np.where(z > 1e-9, 2*j1(z)/np.maximum(z, 1e-9), 1.)
    li = np.array([(2/(s_*j1(s_))*np.cos(2*s_*a/be)*J1_(.25*s_)*np.exp(-(s_/300)**2)).sum() for a in X]); mi = (np.interp(X, x, near_axis(R_, W[:, 3]))-1)/.01; print(f"  almost matched jet, pe/pa 1.01, against the theory of weak waves: mean difference {np.abs(mi-li).mean():.2f} of a swing from {li.min():.2f} to {li.max():.2f}")
    Me, g = 2.45, 1.18
    for q, X_ in ((.6, 6.5), (.74, 6.5), (1.25, 7.5), (2.5, 6.5)):
        x, R_, W = steady_jet(Me, q, g, X_); p, T = near_axis(R_, W[:, 3]), near_axis(R_, W[:, 3]/W[:, 0])/q; Mj, Dj = full_expansion(Me, q, g); L_ = cell(Me, q, g); s_ = 1 if q > 1 else -1; e = turns(x, R_, s_, .6); o_ = turns(x, R_, -s_, .6); I = [i for i in turns(x, p) if p[i] > 1.03]; at = lambda I: ', '.join(f"{x[i]:.2f} De ({p[i]:.2f} atm, T/Te {T[i]:.2f})" for i in I)
        print(f"  Me {Me}, pe/pa {q}: Mj {Mj:.3f}, Dj {Dj:.3f} De, formula cell {L_:.2f} De; bright spots at {at(I)}; dark at {at(turns(x, p, -1))}; {'bellies' if q > 1 else 'necks'} at "+', '.join(f"{x[i]:.2f} ({R_[i]:.3f})" for i in e))
        if q in (.74, 1.25):
            for n_, i_, j_ in sorted((('necks', *(o_ if q > 1 else e)[:2]), ('bellies', *(e if q > 1 else o_)[:2])), reverse=True)+[('bright spots', *I[:2])]: check('PRP-V24', f"cell length, pe/pa {q}, between the first two {n_}", x[j_]-x[i_], L_, .10, 'A', 'De')
        check('PRP-V24', f"{'belly' if q > 1 else 'neck'} radius from the outline formula, pe/pa {q}", .5+(Dj-1)*(1. if q > 1 else .8), R_[e[0]], .10, 'A', 'De', True)
    # with eddies at the edge, which grow as the cells get smaller, so only the first spot of a jet below q 1 keeps its place on finer grids
    for q, nn, Lx in ((.74, 20, 7.5), (1.25, 20, 8.), (2.5, 20, 7.)):
        x, r, W = euler_jet(Me, q, 1.5, g, nn, Lx); a_ = r < .125; mean = lambda v: (v[:, a_]*r[a_]).sum(1)/r[a_].sum(); p, T = mean(W[3]), mean(W[3]/W[0])*1.5/q; I = [i for i in turns(x, p) if p[i] > 1.03]
        print(f"  the same with eddies, {nn} cells across the exit, pe/pa {q}: bright spots at "+', '.join(f"{x[i]:.2f} De ({p[i]:.2f} atm, T/Te {T[i]:.2f})" for i in I)+'; dark at '+', '.join(f"{x[i]:.2f} ({p[i]:.2f}, {T[i]:.2f})" for i in turns(x, p, -1))+f"; formula cell {cell(Me, q, g):.2f}")
    x, r, W = euler_jet(2., 4., 1., 1.4, 24, 6., 2.); p = W[3][:, 0]; k = (x > .5) & (x < 5.); i = int(np.argmax(np.where(k, np.gradient(p, x), -9.)))
    check('PRP-V24', 'Mach disk, Me 2, pe/pa 4, Euler solution', 2*x[i], 6.9, .10, 'C', 'Re')
    LG = ((1.5, 3.2, 4.4), (1.5, 4, 5.0), (1.5, 5.1, 5.5), (1.5, 6, 5.9), (2, 3.1, 6.1), (2, 4, 6.9), (2, 7.4, 9.0), (2, 9.7, 10.), (2.5, 4.1, 8.8), (2.5, 6.5, 10.7), (3, 5.4, 11.9))
    d = [2*.69*m*np.sqrt(1.4*q)/v for m, q, v in LG]; print('  Mach disk formula over measurement: '+', '.join(f"{k:.2f}" for k in d)); check('PRP-V24', 'Mach disk formula, worst of 11 points, ratio', max(d, key=lambda k: abs(k-1)), 1., .10, 'C')
    # Love, Grigsby, Lee and Woodling, NASA TR R-6: photographs of air jets at Mach 2.5. Figure 8d: exit to where the shocks cross on the axis, or to the flat shock; figure 7d:
    # exit to the end of the first cell, where the shock reaches the edge again and the edge bends outward most sharply. The symbols of an enlarged copy were read to about 0.05
    # diameters: the circles, for a wall parallel to the axis, and near pe/pa 0.8 the ones for walls that open by 10 and 15 degrees. The jet at 15 degrees
    # has a small flat shock and is compared with its place. The two circles below 0.6, flat shocks too, are only printed, because the solution crawls there and takes few rings
    for q, l, wall in ((.753, .93, 0.), (.953, 1.25, 0.), (1.05, 1.45, 0.), (1.273, 1.77, 0.), (1.433, 2.19, 0.), (1.787, 2.75, 0.), (.78, 1.17, 10.), (.80, 1.38, 15.)):
        x, R_, W = steady_jet(2.5, q, 1.4, 3.6, wall=wall); d = np.gradient(np.log(W[:, 3, 0]), x); check('PRP-V24', f'first shocks cross on the axis, Mach 2.5 air jet, wall {wall:.0f} deg, pe/pa {q:.2f}', x[np.argmax(np.where(x > (.5 if q < 1 else 1.25), d, -9.))], l, .10, 'C', 'De')
    for q, l, n in ((.547, .62, 60), (.421, .40, 40)): x, R_, W = steady_jet(2.5, q, 1.4, 1.2, n); a_ = x[np.argmax(np.where(x > .3, np.gradient(np.log(W[:, 3, 0]), x), -9.))]; print(f"  the same at pe/pa {q}, a flat shock at {l:.2f} De, on {n} rings: {a_:.2f} De, {100*(a_/l-1):+.0f}%")
    x, R_, W = steady_jet(2.5, 4.13, 1.4, 6.5); a_ = x[np.argmax(np.where(x > 2., np.gradient(np.log(W[:, 3, 0]), x), -9.))]
    print(f"  the same at pe/pa 4.13, where the real jet has a flat shock at 4.28 De: {a_:.2f} De, {100*(a_/4.28-1):+.0f}%. Mach disk formula over figure 8d: "+', '.join(f"{.69*2.5*np.sqrt(1.4*q)/l:.2f} at {q}" for q, l in ((1.27, 1.77), (1.43, 2.19), (1.79, 2.75), (4.13, 4.28), (6.42, 5.25), (15.3, 7.3))))
    def bend(x, R_): X = np.arange(0, x[-1], .02); d = np.convolve(np.gradient(np.interp(X, x, np.gradient(R_, x)), X), np.ones(5)/5, 'same'); return X[np.argmax(np.where((X > 1.25) & (X < x[-1]-.2), d, -9.))]
    for q, w_ in ((.78, 1.68), (.93, 2.04), (1.08, 2.74), (1.24, 3.14), (1.44, 3.52), (1.80, 4.17), (4.13, 5.93), (6.42, 7.0), (15.3, 10.)):
        if q < 2: x, R_, W = steady_jet(2.5, q, 1.4, 5.5 if q > 1 else 3.2); check('PRP-V24', f'end of the first cell, Mach 2.5 air jet, pe/pa {q:.2f}, steady solution', bend(x, R_), w_, .10, 'C', 'De')
        check('PRP-V24', f'end of the first cell, Mach 2.5 air jet, pe/pa {q:.2f}, formula', cell(2.5, q, 1.4), w_, .10, 'C', 'De')

    head('PRP-V25 length of the undisturbed core and fading along the axis')
    d = 2*np.sqrt(1+.2*2.22**2); xc_ = 2*core_len(2.22); print(f"  Mach 2.22 air jet with the outside air's total temperature: core {xc_:.1f} exit radii, density over the outside air's {1+.2*2.22**2:.2f}")
    for x, u in EGGERS: check('PRP-V25', f'axis speed over exit speed, Mach 2.22 cold jet, {x:g} radii', 1/(1+max(0., x-xc_)/(6.2*d)), u, .20, 'C')
    k1 = Exhaust(*RP, 2.3, 38.5, 8.); k2 = Exhaust(*RP, 2.3, 38.5, 25.)
    check('PRP-V25', f'core, 150,000 lbf engine, Me {k1.Me:.2f}', core_len(k1.Me), 14.2, .20, 'C', 'De'); check('PRP-V25', f'core, 80,000 lbf engine, Me {k2.Me:.2f}', core_len(k2.Me), 12.5, .20, 'C', 'De')
    De1 = 43.14*.0254; f = jet_field(k1, De1, np.array([95., 137., 180.])*ft)
    for o, Tr in zip(f['st'], (1366., 1089., 811.)): check('PRP-V25', f"axis temperature at {o['x']/ft:.0f} ft", o['T'][0], Tr, .20, 'C', 'K')

    print('  the same axis without afterburning: '+', '.join(f"{o['T'][0]:.0f} K" for o in jet_field(k1, De1, np.array([95., 137., 180.])*ft, burn=False)['st'])+f"; model exit {k1.Te:.0f} K, {k1.pe*14.504:.1f} psia")

    head('PRP-V26 worked engine: 93 kN at sea level, LOX with 75% ethanol, 16 bar, area ratio 4, MR 1.3')
    ch = chamber(*AL, 1.3, 16., 4., 111e3, 'HC', .975, film=.10); ch = chamber(*AL, 1.3, 16., 4., 111e3*93e3/(111e3-PA*ch['Ae']), 'HC', .975, film=.10); De = np.sqrt(4*ch['Ae']/np.pi); ex = Exhaust(*AL, 1.3, 16., 4.); Mj, Dj = ex.Mj, ex.Dj
    md = ch['mdot']; w_w = .1/2.3*4; print(f"  flow {md:.1f} kg/s, exit diameter {De:.3f} m, vacuum I {ch['Iv']:.1f} s; exit: Mach {ex.Me:.2f}, {ex.Te:.0f} K, {ex.pe/1.01325:.2f} atm, {ex.ue:.0f} m/s, gamma {ex.gam:.3f}, M {1e3*ex.M:.1f} g/mol; fully expanded Mach {Mj:.2f}, {Dj:.3f} De, {ex.Tj:.0f} K, {ex.rj:.3f} kg/m3, {ex.uj:.0f} m/s")
    cl = cell(ex.Me, ex.pe/1.01325, ex.gam); xc = core_len(ex.Me); g = ex.gam; print(f"  cell {cl:.2f} De, lip angle {prandtl_meyer(Mj, g)-prandtl_meyer(ex.Me, g):+.1f} deg, core {xc:.1f} De; bright spots every {cl:.2f} De from {.39*cl:.2f}: in a 9 De gap {int(1+(9-.39*cl)//cl)}; wall layer {100*w_w:.0f}% of flow, gone after {xc*w_w/2:.1f} De")
    print('  mixture with air: Y, T burned, T unburned, density, mole % CO, CO2, H2, H2O, O2, O (ppm), OH')
    Y = np.array([1, .9, .8, .7, .6, .5, .4, .3, .2, .1, .05]); T, rho, X = ex.state(Y); Tu = ex.state(Y, False)[0]; ix = ex.i
    for k in range(len(Y)): print(f"    {Y[k]:.2f} {T[k]:6.0f} {Tu[k]:6.0f} {rho[k]:.3f}  "+' '.join(f"{100*X[k][ix[n]]:.2f}" for n in ('CO', 'CO2', 'H2', 'H2O', 'O2'))+f" {1e6*X[k][ix['O']]:.0f} {100*X[k][ix['OH']]:.2f}")
    xs = np.array([1, 2, 3, 5, 7, 9, 11, 13, 14, 15, 16, 17, 18, 20, 25, 30, 40, 60.])*De; f = jet_field(ex, De, xs); print(f"  stoichiometric share {ex.Yst:.3f}, oxygen needed {ex.sO2:.3f} kg/kg, heat {ex.heat()/1e6:.2f} MJ/kg = {ex.heat()*md/1e6:.0f} MW, flame tip {f['xf']/De:.1f} De; x/De, speed, share, axis T, peak T, half width/De, flow/exit flow, heat released")
    for o in f['st']: print(f"    {o['x']/De:4.0f} {o['uc']*ex.uj:6.0f} {o['yc']:.3f} {o['T'][0]:6.0f} {o['T'].max():6.0f} {(max(0., Dj/2*(1-o['x']/f['xc']))*De+o['b'])/De:.2f} {o['ent']:6.2f} {100*o['burned']:4.0f}%")
    check('PRP-V26', 'momentum kept along the jet, worst station', max((o['J'] for o in f['st']), key=lambda v: abs(v-1)), 1., .02, 'A'); check('PRP-V26', 'exhaust kept along the jet, worst station', max((o['F'] for o in f['st']), key=lambda v: abs(v-1)), 1., .02, 'A')
    print('  afterburning against height: outside pressure (atm), height (km), largest ratio of mixing time to chemical time, share burned')
    for nm, ex_a, D_ in (('worked engine', AL+(1.3, 16., 4.), .475), ('kerosene, F-1 class', RP+(2.27, 67.7, 16.), 3.66), ('hydrogen, RS-68 class', Table.PAIRS['LOX/LH2'][:2]+(6., 100., 21.5), 2.44)):
        o = []
        for pa in (1., .3, .1, .03, .01, .003, .001):
            Ta = 288-6.5*min(11., -7.3*np.log(pa)); e_ = Exhaust(*ex_a, p=pa*1.01325, Ta=max(Ta, 216.)); yy = np.linspace(.1, .98, 23); Tm, rm, Xm = e_.state(yy, False); c_ = pa*PA/(R*Tm)*1e-6*Xm[:, e_.i['O2']]; k = 3.52e16*Tm**-.7*np.exp(-8590/Tm); da = (2*k*c_*e_.Dj*D_/e_.uj).max(); o.append(f"{pa:g} ({abs(7.3*np.log(pa)):.0f} km): {da:.2g}, {100*da/(da+10):.0f}%")
        print(f"    {nm}: "+'; '.join(o))

    head('PRP-V27 V-2 flame: temperature, nodes')
    v2 = Exhaust(*AL, 1.13, 15.9, 2.83); fv = jet_field(v2, .74, np.array([3.])*.74); T = fv['Tt'].max(); print(f"  exit Mach {v2.Me:.2f}, {v2.pe/1.01325:.2f} atm, {v2.Te:.0f} K"); check('PRP-V27', 'hottest burning gas', T, 2350, 150, 'C', 'K', absolute=True)
    vf = 200.; t, h, p = v2_climb(vf); q = v2.pe/1.01325/p; u = full_expansion(v2.Me, q, v2.gam)[0]*np.sqrt(v2.gam*R/v2.M*v2.Te*q**(-(v2.gam-1)/v2.gam)); L = cell(v2.Me, q, v2.gam)*(1+.42*vf/u)*.74
    o_ = [w for w in jet_field(v2, .74, np.arange(8, 40, .5)*.74)['st'] if w['uc']*v2.uj > np.sqrt(1.22*R/.0245*w['T'][0])]
    print(f"  {vf:.0f} m/s after {t:.0f} s at {h/1e3:.1f} km, pe/pa {q:.2f}: cells of {L:.2f} m; axis stays supersonic to {o_[-1]['x']/.74:.1f} De = {o_[-1]['x']/L:.1f} nodes"); check('PRP-V27', 'nodes along the core at 200 m/s', core_len(v2.Me)*.74/L, 8.5, .20, 'C')

    head('PRP-V28 light')
    xs = np.concatenate([np.arange(.25, 13.1, 1.), np.arange(13.5, 36, .75), np.arange(40, 201, 10.)]); cxy = lambda v: f"({v[0]/v.sum():.3f}, {v[1]/v.sum():.3f})"
    print('  black body luminance: '+', '.join(f"{T} K {bbY(np.array(float(T)))[1]:.3g} cd/m2 {cxy(bbY(np.array(float(T))))}" for T in (800, 1000, 1200, 1400, 1640, 2000, 2400, 3000)))
    D1 = .475; res = {}
    CLS = (('LOX/alcohol', AL, 1.3, 16., 4., 2e-6, 1e-7, 0., None), ('LOX/kerosene', RP, 2.27, 40., 8., 4e-3, 5e-7, 300., None), ('LOX/hydrogen', Table.PAIRS['LOX/LH2'][:2], 6., 100., 21.5, 0., 3e-8, 0., None), ('LOX/methane', Table.PAIRS['LOX/CH4'][:2], 3.6, 300., 34.3, 3e-6, 1e-7, 0., None),
           ('N2O4/hydrazines', Table.PAIRS['NTO/A-50'][:2], 1.93, 54., 8., 0., 1e-7, 0., None), ('hydrogen peroxide 90%', ({'H2O2': .9, 'H2O': .1}, None), 0., 30., 5., 0., 0., 0., None), ('heated hydrogen', ({'LH2': 1.}, None), 0., 40., 5., 0., 1e-9, 0., 2500.))
    for nm, pr, mr, pc, eps, so, na, dT, Tch in CLS:
        e_ = Exhaust(*pr, mr, pc, eps, Tch=Tch); burn = e_.sO2 > 1e-3; f_ = jet_field(e_, D1, xs*D1, burn=burn); o = f"  {nm}: MR {mr:g}, {pc:g} bar, ratio {eps:g}; Me {e_.Me:.2f}, pe {e_.pe/1.01325:.2f} atm, Te {e_.Te:.0f} K, gamma {e_.gam:.3f}, M {1e3*e_.M:.1f}; Mj {e_.Mj:.2f}, Dj {e_.Dj:.2f}, Tj {e_.Tj:.0f} K, uj {e_.uj:.0f} m/s, cell {cell(e_.Me, e_.pe/1.01325, e_.gam):.2f} De, core {f_['xc']/D1:.1f} De"
        if burn: o += f"; needs {e_.sO2:.2f} kg O2/kg, Yst {e_.Yst:.3f}, heat {e_.heat()/1e6:.2f} MJ/kg, hottest {f_['Tt'].max():.0f} K, tip {f_['xf']/D1:.1f} De"+f", half and 90% of the heat by {np.interp(.5, [q['burned'] for q in f_['st']], xs):.1f} and {np.interp(.9, [q['burned'] for q in f_['st']], xs):.1f} De"
        print(o); em = Emit(e_, so, na, f_, dT); ls = jet_light(em, f_, 201*D1); v = total(ls); res[nm] = (e_, f_, em, ls); L0 = max(q['L0'][1] for q in ls)
        if v[1] > 0: Lm = [q for q in ls if q['x'] < f_['xf']]; print(f"      light of a 0.475 m jet: {v[1]:.3g} cd, soot {100*total(ls, 'soot')[1]/v[1]:.0f}%, sodium {100*total(ls, 'na')[1]/v[1]:.0f}%, CO+O {100*total(ls, 'co')[1]/v[1]:.1f}%, color {cxy(v)}; axis luminance at 1, 5, 9 De and highest {np.interp(1, xs[:len(ls)], [q['L0'][1] for q in ls]):.3g}, {np.interp(5, xs[:len(ls)], [q['L0'][1] for q in ls]):.3g}, {np.interp(9, xs[:len(ls)], [q['L0'][1] for q in ls]):.3g}, {L0:.3g} cd/m2; lux at 60, 150, 1000 m {v[1]/3600:.3g}, {v[1]/22500:.3g}, {v[1]/1e6:.3g}")
    g_ = 1.14; Ms = brentq(lambda M: 1/M*(2/(g_+1)*(1+(g_-1)/2*M*M))**((g_+1)/(2*(g_-1)))-7.72, 1.5, 5.); ps_ = 45*(1+(g_-1)/2*Ms*Ms)**(-g_/(g_-1))/1.01325; Mj_, Dj_ = full_expansion(Ms, ps_, g_); Ts_ = 3400/(1+(g_-1)/2*Ms*Ms); so2 = .24*16/28.01+.021*16/2.016
    print(f"  solid with aluminum, 45 bar, ratio 7.72, gamma 1.14 with particles: Me {Ms:.2f}, pe {ps_:.2f} atm, Te {Ts_:.0f} K, ue {Ms*np.sqrt(g_*.405*1541**2/3400*Ts_):.0f} m/s; Mj {Mj_:.2f}, Dj {Dj_:.2f}, cell {cell(Ms, ps_, g_):.2f} De, core {core_len(Ms):.1f} De; needs {so2:.2f} kg O2/kg, Yst {1/(1+so2/YO2):.3f}, heat {.24*10.10+.021*119.96:.1f} MJ/kg")
    for nm in ('LOX/alcohol', 'LOX/kerosene'):
        em = res[nm][2]; print(f"  {nm}, local state at 1 atm: Y, T, soot kg/m3, soot absorption 1/m at 610, 550, 465 nm, black-body radiance there W/(m2 sr nm), soot emission cd/m2 per m, CO+O emission cd/m2 per m, free sodium 1/m3, sodium luminance of 0.1 m and 0.5 m of gas")
        for y in (1., .9, .8, .7, .6, .5, .4, .3, .2):
            T, k, js, jc, nn = em.at(y); ls_ = nn; ld = float(np.interp(y, em.yt, em.load)); Te_ = max(T-em.dTs, 300.); NA = lambda d_: 683*cmf(np.array([589.3]))[1, 0]*planck(589.3, T)*float(na_width(np.array(nn*d_))); print(f"    {y:.1f} {T:5.0f} {ld:.3g} "+' '.join(f"{soot_k(l, ld):.3g}" for l in (610., 550., 465.))+' '+' '.join(f"{planck(l, Te_):.3g}" for l in (610., 550., 465.))+f" {xyz(js)[1]:.3g} {xyz(jc)[1]:.3g} {nn:.3g} {NA(.1):.3g} {NA(.5):.3g}")
    e_, f_, em, ls = res['LOX/kerosene']; Lk = np.interp(5, xs[:len(ls)], [q['L0'][1] for q in ls]); Tb = float(np.interp(Lk, [bbY(np.array(t))[1] for t in np.arange(1400., 2800., 20)], np.arange(1400., 2800., 20))); check('PRP-V28', 'kerosene jet, brightness temperature at 5 De', Tb, 2000., 100, 'C', 'K', True, True)
    e_, f_, em, ls = res['LOX/alcohol']; La = np.interp(5, xs[:len(ls)], [q['L0'][1] for q in ls]); check('PRP-V28', 'alcohol jet over a 5,000 cd/m2 sky, below', La/5000, .8, .7, 'C', '', True, True)
    v9 = total([q for q in ls if q['x'] <= 9.3*D1])[1]; va = total(ls)[1]; st_ = strike(e_, 2e-6, 1e-7, 0., Dj*De, .06); Tst = st_[2]; Lsp = st_[4][1]
    print(f"  worked engine: whole jet {va:.3g} cd, first 9 De {v9:.3g} cd, {v9*(De/D1)**2.5:.3g} cd at the engine's own {De:.3f} m; where the jet strikes a 45 degree face: {Tst:.0f} K at rest, {st_[3]:.0f} K at the mean {st_[1]:.2f} atm, {Lsp:.3g} cd/m2 through 0.06 m, times {st_[5]:.3f} m2 = {Lsp*st_[5]:.3g} cd")
    A_ = np.pi*Dj*De*f['xf']; Tg = 2300.; qg = .22*SIG*Tg**4*A_; T3 = np.array([298.15]); cold = .3*ex.h0+.7*ex.ha; n3 = ex.complete(.3); hcold = R*298.15*(n3*ex.g.th(T3)[1][0]).sum(); Q = (cold-hcold)/.3
    print(f"  chemical power {md*Q/1e6:.0f} MW ({Q/1e6:.2f} MJ/kg, water as steam); infrared from hot steam and CO2, emissivity 0.22 at 2,300 K over {A_:.1f} m2: {qg/1e6:.1f} MW = {100*qg/(md*Q):.1f}%; light {va*4*np.pi/250/1e3:.1f} kW")
    check('PRP-V28', 'solid motor emittance, 0.21 at 2,450 K, mean of five firings', .21*SIG*2450**4/1e4, np.mean((40, 45, 37, 42, 52)), .13, 'C', 'W/cm2', True); Ls = .21*bbY(np.array(2450.))[1]; print(f"  solid motor luminance {Ls:.3g} cd/m2")
    for nm, so, na in (('mainstage', 2e-6, 1e-7), ('soot 1e-5', 1e-5, 1e-7), ('soot 1e-4', 1e-4, 1e-7), ('sodium 1e-8', 2e-6, 1e-8), ('sodium 1e-6', 2e-6, 1e-6)): l_ = jet_light(Emit(e_, so, na, f_), f_, 40*D1); v = total(l_); print(f"  alcohol jet with {nm}: {v[1]:.3g} cd, color {cxy(v)}, axis luminance at 5 De {np.interp(5, xs[:len(l_)], [q['L0'][1] for q in l_]):.3g} cd/m2")
    q = ex.pe/ex.p; x, R_, W = steady_jet(ex.Me, q, ex.gam, 4.5); p, T = near_axis(R_, W[:, 3]), near_axis(R_, W[:, 3]/W[:, 0])/q
    for pk_, tk_ in [(p[i], T[i]) for i in turns(x, p) if p[i] > 1.03]: t1, t0_ = ex.Te*tk_, ex.Tj; print(f"  in a bright spot at {pk_:.2f} atm and {t1:.0f} K against {t0_:.0f} K: soot emission x{pk_*t0_/t1*planck(570., t1)/planck(570., t0_):.1f}, sodium x{np.sqrt(pk_*t0_/t1)*np.sqrt(pk_)*planck(589.3, t1)/planck(589.3, t0_):.1f}")
    for nm, pr, mr, pc, eps in (('alcohol', AL, 1.3, 16., 4.), ('kerosene', RP, 2.27, 40., 8.)): o_ = mr/.9/(1+mr/.9); mw = 3*o_/(1+3*(1-o_)); e2 = Exhaust(*pr, mw, pc, eps); print(f"  wall layer, {nm}: MR {mw:.2f}, exit {e2.Te:.0f} K, black body {bbY(np.array(e2.Tj))[1]:.3g} cd/m2")
    ne = 2*15.3/.6; r_ = .08*10.6; fz = .2*1500/(.8*De); print(f"  flicker of the worked jet: 8% temperature swings give {100*r_:.0f}% locally, {100*r_/np.sqrt(ne):.0f}% over {ne:.0f} eddies, main rate {fz:.0f} Hz, below 25 Hz {100*r_/np.sqrt(ne)*np.sqrt(25/(2.5*fz)):.1f}% in the core and {100*r_/np.sqrt(ne)*np.sqrt(25/(2.5*300)):.1f}% at the flame tip")
    for pc_ in (14.4, 17.6): e2 = Exhaust(*AL, 1.3, pc_, 4.); f2 = jet_field(e2, D1, xs*D1); l2 = jet_light(Emit(e2, 2e-6, 1e-7, f2), f2, 201*D1); print(f"  steady chamber pressure of {pc_} bar: light of the jet {total(l2)[1]:.4g} cd against {va:.4g}, axis luminance at 5 De {np.interp(5, xs[:len(l2)], [q['L0'][1] for q in l2]):.3g} cd/m2, cell {cell(e2.Me, e2.pe/1.01325, e2.gam):.2f} De")
    Xn = cmf(np.array([589.3]))[:, 0]; Xn = Xn/Xn[1]; print('  sodium light of 1 cd/m2 in linear Rec. 709 red, green, blue: '+', '.join(f"{v:.2f}" for v in np.array([[3.2406, -1.5372, -.4986], [-.9689, 1.8758, .0415], [.0557, -.2040, 1.0570]])@Xn))
    print('  flicker: '+', '.join(f"{l} nm at {T} K, light changes {14.388e6/(l*T):.1f}% per 1% of temperature" for l, T in ((589, 2300), (550, 2000))))

    head('PRP-V29 deflector, water, steam')
    ps = rayleigh(Mj, ex.gam); print(f"  stagnation pressure on the plate {ps:.2f} atm, temperature {Tst:.0f} K; momentum {md*ex.uj/1e3:.0f} kN; heat to cool 1 kg of exhaust with all its fuel burned to steam at 373 K: see table")
    a9 = float(np.interp(9, [o['x']/De for o in f['st']], [o['ent'] for o in f['st']]))-1; print(f"  air drawn in by 9 De: {a9:.2f} kg per kg of exhaust")
    for w in (0., 1., 2., 3., 4., 6., 10.):
        a = a9; u = .8*ex.uj/(1+a+w); T, st, fg, vv = wet_mix(ex, a, w, u); s0 = wet_mix(ex, a, 0.)[1]; rain = (fg, T); wv = w-fg; af = fog_end(ex, w, out=rain); T2, st2, f2, v2_ = wet_mix(ex, max(af, 1.), w, out=rain); print(f"    water {w:.0f} kg/kg ({w*md:.0f} kg/s): leaves at {T:.0f} K and {u:.0f} m/s, {(st-s0)*md:.0f} kg/s of the water turned to steam, {fg*md:.0f} kg/s still liquid, {vv*(1+a+w)*md:.0f} m3/s; white until {af:.0f} kg of air per kg ({T2:.0f} K), cloud grows by {v2_*(1+af+wv)*md:.0f} m3/s when fully mixed")
    cold_ = Exhaust(*AL, 1.3, 16., 4., Ta=273.15); print('  at 0 C and 80% humidity: '+', '.join(f"{w:g} kg of water per kg, white until {fog_end(cold_, w, rh=.8):.0f} kg of air per kg" for w in (0., 1., 2., 2.9)))
    Qe = md*Q; Fb = g0*Qe/(np.pi*1.225*1005*288.15)
    print(f"  buoyancy flux {Fb:.0f} m4/s3; rise in a 3 m/s wind 50, 100, 300 m downwind: "+', '.join(f"{1.6*Fb**(1/3)*x_**(2/3)/3:.0f} m" for x_ in (50, 100, 300))); B = g0*Qe*3/(1.225*1005*288.15); print(f"  last 3 s of firing as one puff: "+', '.join(f"{(3*B*t_*t_/(2*np.pi*.64**3))**.25:.0f} m after {t_} s" for t_ in (5, 10, 30, 60))+f"; stops at {(6*B/(np.pi*.64**3*1.2e-4))**.25:.0f} m in an evening inversion of 3.5 K per km")

    head('PRP-V30 sound'); sq = np.logspace(np.log10(.0005), np.log10(50), 4000); NRM = np.trapezoid(np.where(sq < .002, (sq/.002)**2, np.where(sq > 5, 10**-2.7*(sq/5)**-2., 10**(np.interp(np.log(sq), np.log(SPEC[:, 0]), SPEC[:, 1])/10))), sq)
    check('PRP-V30', 'absorption, 1 kHz, 10 C, 70% humidity', float(absorb(1000., 283.15, .7))*1e3, 3.66, .05, 'C', 'dB/km')
    E = {'worked': (93e3, ex.uj, De, 1), 'A-7': (78e3*lb, 2150., .757, 1), 'Atlas': (360e3*lb, 2650., 1.15, 3), 'Falcon 9': (7.6e6, 2800., .92, 9), 'Saturn V': (34.8e6, 2600., 3.76, 5), 'SLS': (39.1e6, 2550., 3.8, 3)}
    check('PRP-V30', 'sound power, SLS', bands(*E['SLS'])[2], 202.4, 3, 'C', 'dB', absolute=True); check('PRP-V30', 'sound power, first stage of the Saturn V on its stand', bands(*E['Saturn V'])[2], 202.7, 3, 'C', 'dB', absolute=True)
    for n, r, ref in (('SLS', 1480, 136.1), ('SLS', 12100, 116.6), ('SLS', 30400, 100.4), ('SLS', 49500, 80.5), ('Falcon 9', 8450, 114.9), ('Saturn V', 81.5, 163.5), ('Saturn V', 183, 155.3), ('Saturn V', 366, 152.), ('Atlas', 157., 137.), ('Atlas', 1067., 116.)): check('PRP-V30', f'highest level, {n} at {r/1e3:g} km', listener(*E[n][:3], r, 62., E[n][3])[1], ref, 5, 'C', 'dB', absolute=True)
    for r, th, ref in ((32., 180., 132.), (157., 180., 114.), (1067., 45., 100.)): check('PRP-V30', f'Atlas on its pad, {r:g} m at {th:g} deg', pad(*E['Atlas'], r, th, cut=1.7), ref, 5, 'C', 'dB', absolute=True)
    for n, ref in (('SLS', 15.), ('Falcon 9', 20.), ('Saturn V', 16.)): b = bands(*E[n])[0]; print(f"  {n}: power of the source in the octaves of "+', '.join(f"{TO[j]:.3g} Hz {10*np.log10((10**(b[j-1:j+2]/10)).sum()):.1f}" for j in range(9, 22, 3))+f" dB; most power measured near {ref:.0f} Hz")
    print('  highest level (62 deg) and at 90 deg, dB, no deflector or water: '+'; '.join(f"{n} {L_}: "+', '.join(f"{listener(*E[n][:3], r, 62., E[n][3])[1]:.0f}/{listener(*E[n][:3], r, 90., E[n][3])[1]:.0f} at {r} m" for r in (100, 1000, 10000)) for n, L_ in ((n, f"({bands(*E[n])[2]:.1f} dB)") for n in E)))
    OC = [TO[i] for i in range(12, 40, 3)]; print('  worked engine, octave bands '+', '.join(f"{o:.0f}" for o in OC)+' Hz, direction 60 deg, deflector 3.4 dB'); out = {}
    for r in (60., 150., 1000.):
        for th in (30., 60., 75., 90., 120.):
            L, tot = listener(*E['worked'][:3], r, th, cut=3.4); o = [10*np.log10((10**(L[i-1:i+2]/10)).sum()) for i in range(12, 40, 3)]; out[r, th] = L
            print(f"    {r:.0f} m, {th:.0f} deg: overall {tot:.0f} dB; "+' '.join(f"{v:.0f}" for v in o)+(f"; third octaves from 16 Hz: "+' '.join(f"{v:.0f}" for v in L[12:]) if th == 60. or (r, th) in ((150., 120.), (1000., 75.)) else ''))
    print('  bunker at 150 m, 120 deg: outside, through 0.46 m of concrete, through two open slits (0.124 m2, 10 m2 of absorption), slits with 25 mm glass'); o = np.array(out[150., 120.]); f_o = TO; wall = o-np.maximum(20*np.log10(1050*f_o)-47, 0)+3; sl = o+10*np.log10(.124/10); gl = sl-np.maximum(20*np.log10(62*f_o)-47, 0); tot = lambda v: 10*np.log10((10**(v/10)).sum())
    for n, v in (('outside', o), ('wall', wall), ('open slits', sl), ('glass', gl), ('wall and glass', 10*np.log10(10**(wall/10)+10**(gl/10)))): print(f"    {n}: "+' '.join(f"{tot(v[i-1:i+2]):.0f}" for i in range(12, 40, 3))+f"; overall {tot(v):.0f} dB")
    Vd = md*wet_mix(ex, 1/ex.Yst-1, 0.)[3]/ex.Yst; c0 = 340.3
    for r in (60., 150., 1000.): p1 = 2*1.225*Vd/.4/(4*np.pi*r); p2 = 93e3/.4*.5/(4*np.pi*r*c0)*2; print(f"  start in 0.4 s at {r:.0f} m: gas push {p1:.2f} Pa, thrust {p2:.2f} Pa, together {20*np.log10((p1+p2)/2e-5):.0f} dB; sound arrives {r/c0:.2f} s after the light; 1 kg of unburned propellant {blast(1., r):.0f} Pa ({20*np.log10(blast(1., r)/2e-5):.0f} dB peak), 5 kg {blast(5., r):.0f} Pa")
    th_ = 1.0*ch['cs']/(R/.0232*3063*.95); z = th_/(.6e-3/np.sqrt(16/70)); need, fr = chug_need(z); print(f"  chug of the worked engine: filling time {1e3*th_:.2f} ms, needed drop {need:.3f}, {fr/(.6e-3/np.sqrt(16/70)):.0f} Hz")
    fc = fr/(.6e-3/np.sqrt(16/70)); pt = 2*1.225*.1*md/ex.rj*2*np.pi*fc/(4*np.pi*60)/np.sqrt(2); print(f"  chugging by 10% adds a tone of {20*np.log10(pt/2e-5):.0f} dB at 60 m")
    sg = SPEC[:, 0]; print('  share of power per unit Strouhal number: '+', '.join(f"{a:g}: {10**(.1*b)/NRM:.3g}" for a, b in SPEC))
    for s_ in (.015, .15, 1.5): print(f"  direction, Strouhal {s_}: "+', '.join(f"{a} deg {float(directivity(s_, a)):+.1f}" for a in (0, 30, 45, 60, 75, 90, 120, 150, 180)))

    head('PRP-V31 Redstone A-7 against its flights, and its shutdown')
    check('PRP-V31', 'A-7 sea-level I, mean of four flights', A7, 216.4, .025, 'C', 's')
    for nm, off in (('valve 0.3 to 0.7 s', lambda t: (max(0., 1-max(0., t-.3)/.4), max(0., 1-t/.25))), ('valve 0.3 to 3.2 s', lambda t: (max(0., 1-max(0., t-.3)/2.9), max(0., 1-t/1.2)))):
        t, m = engine_run(off, 6., .01, .35, y0=1., mmin=.05); print(f"  main {nm}: {m.sum()*.01:.2f} s of full thrust, half thrust at {t[np.argmax(m < .5)]:.2f} s, 10% at {t[np.argmax(m < .1)]:.2f} s, 1% at {t[np.argmax(m < .01)]:.2f} s")
        if '0.7 s' in nm: check('PRP-V31', 'A-7 cut off on the pad (MR-1), pressure gone, short schedule', t[np.argmax(m < .01)], .733, .10, 'C', 's')
    check('PRP-V31', 'A-7 cut off on the pad (MR-1), pressure gone, slow schedule', t[np.argmax(m < .01)], .733, .10, 'C', 's')
    check('PRP-V31', 'A-7 shutdown impulse, seconds of thrust', m.sum()*.01, 1.00, .10, 'C', 's', True)

    head('PRP-M22 small things: oxygen vent, turbine exhaust, shimmer')
    print('  oxygen boiled off by the heat of THP-M7, g/s per m2 of bare tank: '+'; '.join(f"{n} {q1/213:.1f} at first, {q2/213:.1f} after two hours" for n, q1, q2 in (('still air', 2200., 1800.), ('5 m/s wind', 4100., 2400.))))
    a = np.linspace(.5, 60, 600); T = (a*1005*288.15+918*92)/(a*1005+918); xv = .5*psat_w(288.15)/101325*a/.02896/(a/.02896+1/.032); fog = xv*101325 > psat_w(np.maximum(T, 200.)); print(f"  vented oxygen gas stays white until mixed with {a[fog][-1]:.0f} kg of air per kg, {T[fog][-1]-273.15:.0f} C; cloud {(1+a[fog][-1])/1.28:.0f} m3 per kg")
    P = md*((1.303*16e5-2.7e5)*1.3/2.3/1141/.72+(1.626*16e5-2.4e5)/2.3/856/.70); w_ = tw(.37, 1690, 666, 1.300, 18.); print(f"  peroxide turbine of the worked engine: {P/1e3:.0f} kW, {P/w_:.2f} kg/s, exhaust {666-w_/1690:.0f} K, {100*(.24+.76*18.015/34.015):.0f}% steam and {100*.76*16/34.015:.0f}% oxygen by mass")
    print(f"  shimmer: air at 15 C has n-1 = 2.8e-4; next to gas at 2,000 K the difference is {2.8e-4*(1-288/2000):.1e}, at 600 K {2.8e-4*(1-288/600):.1e}")

    for nm, T_, M_, g_ in (('hydrogen', 25., 2.016e-3, 1.67), ('oxygen', 95., 31.998e-3, 1.40)): us = np.sqrt(2*g_*R/M_*T_/(g_+1)); print(f"  vented {nm} at {T_:.0f} K through a plain hole: {us*(1+1/g_):.0f} m/s = {us*(1+1/g_)/g0:.0f} s")
    so, sf = 4.72/1141, .75/810; print(f"  propellant temperature, LOX/RP-1 at MR 2.27: 1 K warmer oxygen changes its flow by {-100*2/3*so:.2f}%, 5 K warmer fuel its flow by {-100*2/3*5*sf:.2f}%; thrust {-100*2/3*so*2.27/3.27:.2f}% and {-100*2/3*5*sf/3.27:.2f}%")


FILES = {'LOX/LH2': 'lox-lh2', 'LOX/RP-1': 'lox-rp1', 'LOX/CH4': 'lox-lch4', 'NTO/UDMH': 'nto-udmh', 'NTO/A-50': 'nto-a50', 'LOX/ethanol 75%': 'lox-ethanol75', 'NTO/MMH': 'nto-mmh'}
WORD = {'T': 'chamber temperature', 'M': 'chamber molar mass', 'gs': 'chamber gamma_s', 'a': 'chamber sound speed', 'cpf': 'frozen heat capacity', 'cp': 'equilibrium heat capacity', 'cs': 'c*', 'I': 'vacuum I', 'mu': 'viscosity, simple theory', 'fr': 'frozen over shifting I',
        'pe': 'exit pressure', 'Te': 'exit temperature', 'Me': 'exit Mach number', 'ge': 'exit gamma_s', 'Mx': 'exit molar mass'}


def price_checks():
    """What design choices cost: the rules of PRP-M4 to M8. The first engine is the one of the first static firing."""
    al = Table.PAIRS['LOX/ethanol 75%'][:2]; Fv = 111e3
    for k in range(4): ch = chamber(*al, 1.3, 16., 4., Fv, 'HC', .975, film=.10); Fv *= 93e3/(Fv-PA*ch['Ae'])
    head('PRP-V35 prices of design choices')
    # gas heated while it moves: injector end over nozzle stagnation pressure, constant-area heating from rest to the Mach number that the contraction ratio sets
    worst = 0.
    for g in (1.10, 1.15, 1.20, 1.25):
        for c in np.linspace(1.5, 5., 15):
            lo_, hi_ = 1e-3, 1.
            for k in range(60): M = .5*(lo_+hi_); lo_, hi_ = (lo_, M) if (2/(g+1)*(1+(g-1)/2*M*M))**((g+1)/2/(g-1))/M < c else (M, hi_)
            worst = max(worst, (1+g*M*M)/(1+(g-1)/2*M*M)**(g/(g-1))-1-.21/c**2, key=abs)
    check('PRP-V35', 'gas loss 0.21/c^2 against heated flow, worst of 60', worst, 0, .01, 'A', '', True)

    def jacket(Dt, eps, c, Ls, mf, v, tw_=2.5e-3, rho=856., mu=9e-4, ks=5e-6):
        """Friction in one gap all along the wall, bar: summed with Swamee and Jain's formula, and by the rule of PRP-M6. Then the whole drop, gap and effective length."""
        x, r = contour(Dt, eps, c, Ls); s = np.concatenate([[0.], np.cumsum(np.hypot(np.diff(x), np.diff(r)))]); ss = np.linspace(0, s[-1], 400); r = np.interp(ss, s, r)
        h = mf/(rho*np.pi*(Dt+2*tw_)*v); u = mf/(rho*np.pi*(2*r+2*tw_)*h); f = .25/np.log10(ks/3.7/(2*h)+5.74/(rho*u*2*h/mu)**.9)**2; q = .5*rho*v*v; Le = np.trapezoid((Dt/2/r)**2, ss); b = .11*(100*mu/(rho*v*2*h)+ks/(2*h))**.25*Le/(2*h)
        return np.trapezoid(f/(2*h)*.5*rho*u*u, ss)/1e5, b*q/1e5, (3+b)*q/1e5, h, Le
    Dt, md = ch['Dt'], ch['mdot']; mf = md/2.3; mo = md-mf
    print('  first engine, coolant speed: gap mm, drop over pc: '+'; '.join(f"{v:.0f} m/s {1e3*j[3]:.2f}, {j[2]/16:.3f}" for v in (8., 10., 12., 15., 18., 20.) for j in [jacket(Dt, 4., 3., 1., mf, v)])+f"; effective length {jacket(Dt, 4., 3., 1., mf, 15.)[4]:.2f} m")
    wj = []
    for nm, vs, rho, mu, share in (('alcohol, RP-1 and storables', (8., 14., 20.), (856., 810., 900.), (9e-4, 1.6e-3, 8e-4), 1.), ('methane', (15., 30., 60.), (400.,), (1e-4,), .47), ('hydrogen', (50., 150., 300.), (70.,), (1.3e-5,), .24)):
        w = [jacket(d_, e_, c_, l_, m_*share, v, rho=ro_, mu=mu_)[:2] for ro_, mu_ in zip(rho, mu) for d_, e_, c_, l_, m_ in ((.12, 4., 4., 1., 5.), (Dt, 4., 3., 1., mf), (.30, 8., 2., 1.2, 60.), (.45, 10., 1.6, 1., 200.)) for v in vs]
        print(f'  {nm}, rule over summed friction, four sizes at three speeds: '+', '.join(f'{q/p:.2f}' for p, q in w)); wj += [q/p-1 for p, q in w]
    check('PRP-V35', f'jacket friction, five liquids, four sizes, three speeds, worst of {len(wj)}', max(wj, key=abs), 0, .20, 'A', '', True)

    # NASA SP-8107, tables I and II: weight in lb, power in hp and speed in rpm of each pump. Where the table gives only the sum, it is split by flow times head
    TP = {'A-7': (332, (320, 4718), (418, 4718)), 'MB-3': (562, (1830, 6303), (1210, 6303)), 'LR87-AJ-3': (720, (1991, 7949), (1688, 8780)), 'LR91-AJ-3': (204, (825, 8945), (654, 25207)), 'H-1': (520, (2340, 6680), (1670, 6680)),
          'MA-5 sustainer': (229, (1018, 10160), (620, 10160)), 'F-1': (3150, (30200, 5488), (22100, 5488)), 'Agena': (60.5, (219, 25389), (133, 14410)), 'LR87-AJ-7': (484, (2560, 8382), (2480, 9209)), 'LR91-AJ-7': (256, (960, 8405), (1090, 23685)),
          'RL10A-3-3': (76.1, (94, 12100), (592, 30250)), 'J-2 oxygen': (305, (2358, 8753)), 'J-2 hydrogen': (369, (7977, 27130)), 'SSME oxygen': (555, (27400, 31000)), 'SSME hydrogen': (701, (76400, 37400))}
    tq = {n: sum(p*745.7/(s_*np.pi/30) for p, s_ in v[1:]) for n, v in TP.items()}; kg = {n: v[0]*.45359237 for n, v in TP.items()}; old = [n for n in TP if n[:4] != 'SSME']
    p = np.polyfit(np.log([tq[n] for n in old]), np.log([kg[n] for n in old]), 1); k_ = np.exp(np.mean([np.log(kg[n]/tq[n]**.6) for n in old])); mtp = lambda t: 1.7*t**.6
    print(f"  turbopump mass against torque, free fit to {len(old)}: {np.exp(p[1]):.2f} x torque^{p[0]:.2f}; with exponent 0.6: {k_:.2f}. Rule over real: "+', '.join(f"{n} {mtp(tq[n])/kg[n]:.2f}" for n in TP))
    check('PRP-V35', f'turbopump mass from torque, rms of {len(old)}', np.sqrt(np.mean([np.log(mtp(tq[n])/kg[n])**2 for n in old])), 0, .25, 'C', '', True)
    print(f"  left out, Atlas MA-5 booster: rule {mtp((1800+1151)*745.7/(6314*np.pi/30)):.0f} kg; the table gives {875*.45359237:.0f} kg without saying whether for one pump or for both engines")
    KG = {'F-1': 8444, 'H-1': 990, 'J-2': 1788, 'RL10A-3-3': 141, 'SSME': 3177, 'A-7': 1479*.45359237}     # engines, from the regression in main()
    sh = {n: sum(v for k_, v in kg.items() if k_ == n or k_[:len(n)+1] == n+' ')/m_ for n, m_ in KG.items()}; print('  share of the turbopumps in the mass of the engine: '+', '.join(f'{n} {v:.2f}' for n, v in sh.items())+f"; mean {np.mean(list(sh.values())):.2f}")
    check('PRP-V35', f'share of the turbopumps in {len(sh)} engines, worst difference', max((v-.20 for v in sh.values()), key=abs), 0, .06, 'C', '', True)
    # specific speed omega sqrt(Q)/(dp/rho)^0.75 of the pumps in the same tables, with 70% efficiency: flow kg/s and density
    FL = {'F-1': ((1789, 1141), (788, 810)), 'H-1': ((246, 1141), (110, 810)), 'LR87-AJ-7': ((265, 1450), (137, 900)), 'A-7': ((94, 1141), (69, 856)), 'J-2 oxygen': ((209, 1141),), 'J-2 hydrogen': ((38, 71),), 'RL10A-3-3': ((14, 1141), (2.8, 71)), 'SSME oxygen': ((486, 1141),), 'SSME hydrogen': ((67, 75),)}
    ns = {(n, ro): s_*np.pi/30*np.sqrt(q/ro)/(p_*745.7*.7/q)**.75 for n, f_ in FL.items() for (p_, s_), (q, ro) in zip(TP[n][1:], f_)}; print('  specific speed: '+', '.join(f'{n} {ro:.0f} kg/m3 {v:.2f}' for (n, ro), v in ns.items()))
    speed = lambda q, ro, pv, S_, pd, pin, top, bo=1.: min((max(0., pin-pv)*1e5/1.3/ro)**.75*S_*bo/2733, top*((pd-pin-1)*1e5/ro)**.75, 1e5*np.pi/30*np.sqrt(q/ro))/np.sqrt(q/ro)     # rad/s, pressures in bar; none above 100,000 rpm
    # an engine with its real pumps against the pump that PRP-M4 refers to: flow kg/s, density, vapor pressure bar, suction speed, default discharge over pc, efficiency, highest specific speed for each side; one shaft or two; lowest inlet
    for n, p_, sides, geared, pin in (('F-1', 70., ((1789, 1141, 1.01, 35e3, 1.40+.21/1.69, .75, 1.), (788, 810, .01, 25e3, 1.60+.21/1.69, .73, 1.)), True, 3.), ('H-1', 48., ((246, 1141, 1.01, 35e3, 1.45, .75, 1.), (110, 810, .01, 25e3, 1.65, .73, 1.)), True, 3.),
                                      ('J-2', 54., ((209, 1141, 1.01, 35e3, 1.45, .75, 1.), (38, 71, 1.01, 98e3, 1.65, .73, .35)), False, 3.), ('LR87-AJ-7', 54., ((265, 1450, .96, 35e3, 1.45, .75, 1.), (137, 900, .15, 25e3, 1.65, .73, 1.)), False, 3.),
                                      ('A-7', 22., ((94, 1141, 1.01, 28e3, 1.12, .72, 1.), (69, 856, .06, 11e3, 1.46, .70, 1.)), True, 2.)):
        om = [speed(q, ro, pv, S_, k*p_, pin, top) for q, ro, pv, S_, k, e, top in sides]; om = [min(om)]*2 if geared else om
        t0 = sum(q/ro*(k*p_-pin-1)*1e5/e/o for (q, ro, pv, S_, k, e, top), o in zip(sides, om)); real = sum(tq[m_] for m_ in ((n,) if n != 'J-2' else ('J-2 oxygen', 'J-2 hydrogen')))
        print(f"  {n}: reference pump at {'/'.join(f'{o*30/np.pi:.0f}' for o in om)} rpm, real torque over its torque {real/t0:.2f}; the engine's fitted mass moves by {100*.20*((real/t0)**.6-1):+.0f}%")
    for n in ('SSME oxygen', 'SSME hydrogen'): check('PRP-V35', f'turbopump mass, {n}', mtp(tq[n]), kg[n], .30, 'C', 'kg')

    ut = 1.1; t, m = engine_run(lambda t: (1., ut), 12., .01, .35, y0=1.); K_ = .63; lo_, hi_ = .5, 3.
    def bal(E): A = K_+.4; m_ = (-1+np.sqrt(1+4*A*(2*E+.03)))/2/A; z = m_/np.sqrt(E); return 1.02*ut*m_-m_*(1.25*E-.25*m_*m_)/min(1., 2*z-z*z)-.02*E, m_
    for k in range(60): E = .5*(lo_+hi_); lo_, hi_ = (E, hi_) if bal(E)[0] > 0 else (lo_, E)
    check('PRP-V35', 'pressure with the turbine valve at 1.1, run against root', m[-1], bal(E)[1], .001, 'A'); print(f"  that is {m[-1]:.3f} of rated pressure, where wear runs {m[-1]**8:.2f} times as fast")

    y = lambda n, Q, S_: (n*np.pi/30*np.sqrt(Q)/(S_/2733))**(4/3); vo, vf = mo/1141, mf/856; W = tw(.37, 1690, 666, 1.300, 18.)
    j = jacket(Dt, 4., 3., 1., mf, 15.)[2]/16; do, df = 1+.25+.03+.21/9, 1+.25+.03+.21/9+j
    for pi_ in ((2.57e5, 2.57e5), (2.7e5, 2.4e5)):
        P = (vo*(do*16e5-pi_[0])/.72+vf*(df*16e5-pi_[1])/.70); print(f"  first engine: discharge {do:.3f} and {df:.3f} of pc, {16*do:.1f} and {16*df:.1f} bar; inlets {pi_[0]/1e5:.1f} and {pi_[1]/1e5:.1f} bar: {P/1e3:.0f} kW, {P/W:.3f} kg/s of peroxide, torque at 10,000 rpm {P/1047.2:.0f} N m, turbopump {mtp(P/1047.2):.0f} kg")
    side = ((mo, 1141, 1.01, 28e3, do*16, .72), (mf, 856, .056, 11e3, df*16, .70)); shaft = lambda pin, bo=1., sd=side: min(speed(q, ro, pv, S_, pd, pin, 1., bo) for q, ro, pv, S_, pd, e in sd)
    print(f"  10,000 rpm with 1.3 times the margin needs {(1.3*1141*y(1e4, vo, 28000)+101e3)/1e5:.2f} bar of oxygen and {(1.3*856*y(1e4, vf, 11000)+5.6e3)/1e5:.2f} of alcohol; speed allowed at 1.5, 2, 2.5 and 3 bar: "+', '.join(f"{shaft(q)*30/np.pi:.0f}" for q in (1.5, 2., 2.5, 3.))+f" rpm; the second limit alone allows {speed(mo, 1141, 1.01, 1e9, do*16, 2., 1.)*30/np.pi:.0f} for the oxygen at 2 bar")
    ref = (side[0][:4]+(1.12*16, .72), side[1][:4]+(1.46*16, .70)); t0 = sum(q/ro*(pd-3)*1e5/e for q, ro, _, _, pd, e in ref)/shaft(2., 1., ref); print(f"  reference pump of the first engine: {mtp(t0):.1f} kg by the rule, at {shaft(2., 1., ref)*30/np.pi:.0f} rpm")
    alone = lambda pin, bo=1.: (sum(q/ro*(pd-pin-1)*1e5/e for q, ro, _, _, pd, e in side)/shaft(pin, bo)/t0)**.6
    print('  its pumps at a lowest inlet of so many bar over the reference, without and with a boost pump, and kg saved by it on an engine of 207 kg: '+'; '.join(f"{q:g}: {alone(q):.2f}, {alone(q, 2.83)+.45:.2f}, {.2*207*(alone(q)-alone(q, 2.83)-.45):+.1f}" for q in (1.3, 1.5, 2., 2.5, 3., 4.)))
    fit = lambda F, eps, pc, kt=1.: 1168*(F/1e6)**.998*(max(eps, 3.6 if kt > 1 else 8.)/30)**.311*(min(pc, 120.)/100)**-.337*kt     # open cycles
    m0 = fit(Fv, 4., 16., 1.6)/1.6; print(f"  mass by the fit of PRP-M4: {fit(Fv, 4., 16.):.0f} kg conventional, {1.6*m0:.0f} sturdy, {fit(Fv, 4., 16., .53):.0f} light; at 1 MN, 100 bar and area ratio 16 {fit(1e6, 16., 100.):.0f} and light {fit(1e6, 16., 100., .53):.0f}")
    # wall between coolant and gas at the throat: yield in MPa at temperatures in K, conductivity, limit of the hot side
    TY = [300, 500, 600, 700, 800, 900, 1000, 1200, 1300, 1400]; WALL = {'nickel': ([148, 148, 131, 112, 92, 62, 40, 40/3, 0, 0], 60., 1100), 'steel': ([205, 162, 148, 138, 129, 116, 103, 62, 31, 0], 25., 1100), 'copper alloy': ([250, 200, 170, 130, 80, 40, 0, 0, 0, 0], 330., 800)}
    c = ch['r']['c']; g = c['cpf'][0]/(c['cpf'][0]-R/c['M'][0]); Ta = c['T'][0]*(1+(4*g/(9*g-5))**(1/3)*(g-1)/2)/(1+(g-1)/2)
    TG = np.linspace(400., 1600., 25); HG = [heat(ch, 3., 1., T_, 4.)[0]/(Ta-T_) for T_ in TG]
    boil = lambda p: np.interp(np.log(p), np.log([10., 16., 20., 26., 30., 40.]), [426.3, 446.2, 456.4, 469.2, 476.5, 491.9])+5
    def throat(n, p, t_, v=15., big=1.):
        """Chamber pressure p bar, wall t_ m, coolant speed v m/s, throat big times as wide: hot side K, least thickness m, heat flux W/m2, discharge over chamber pressure. More pressure means more alcohol, so the gap grows."""
        y_, k, _ = WALL[n]; pd = p*(1+.25+.03+.21/9)+jacket(Dt*big, 4., 3., 1., mf*p/16*big**2, v, t_)[2]; Tb = boil(pd); Th = 800.
        for i in range(60): h_ = np.interp(Th, TG, HG)*(p/16)**.8*big**-.2; Th = .5*Th+.5*(h_*.93*Ta+k/t_*Tb)/(h_+k/t_)
        return Th, max(1e-3, 1.4*(pd-.57*p)*1e5*Dt*big/2/(max(1., np.interp((Th+Tb)/2, TY, y_))*1e6)), h_*(.93*Ta-Th), pd/p
    def sound(n, p, v=15., big=1.):
        t_ = 1e-3
        for i in range(60): t_ = min(.4*t_+.6*throat(n, p, t_, v, big)[1], .06)
        return t_, *throat(n, p, t_, v, big)
    def largest(n, p, v=15.):
        """Vacuum thrust in N of the largest and of the smallest engine with two plain walls that stay sound: hot side below the metal's limit, no burnout. 0 if none, inf above 20 MN."""
        ok = lambda b: (lambda s: s[1] <= WALL[n][2] and s[3]/1e6 <= 15*np.sqrt(v/20))(sound(n, p, v, b)); F_ = lambda b: Fv*p/16*b*b; g_ = np.geomspace(np.sqrt(2e7/F_(1.)), .2, 24); k_ = [ok(b) for b in g_]
        if not any(k_): return 0., 0.
        def edge(good, bad):
            for i in range(12): b_ = np.sqrt(good*bad); good, bad = (b_, bad) if ok(b_) else (good, b_)
            return F_(good)
        a_, z_ = k_.index(True), len(k_)-1-k_[::-1].index(True); return np.inf if a_ == 0 else edge(g_[a_], g_[a_-1]), 0. if z_ == len(k_)-1 else edge(g_[z_], g_[z_+1])
    print('  nickel throat wall, mm: hot side K, least mm: '+'; '.join(f"{1e3*t_:.1f}: {a:.0f}, {1e3*b:.2f}" for t_ in (1.5e-3, 2.35e-3, 2.5e-3, 3.5e-3, 5e-3) for a, b, _, _ in [throat('nickel', 16., t_)]))
    print('  the same 2.5 mm at another coolant speed, then the thinnest sound wall: '+'; '.join(f"{v:.0f} m/s {throat('nickel', 16., 2.5e-3, v)[0]:.0f} K, {1e3*w_[0]:.2f} mm {w_[1]:.0f} K" for v in (10., 15., 20.) for w_ in [sound('nickel', 16., v)]))
    for n, v in (('nickel', 15.), ('steel', 15.), ('copper alloy', 15.), ('nickel', 20.), ('copper alloy', 20.)):
        o = []; end = 15*np.sqrt(v/20)
        for p in (14., 16., 18., 20., 21., 22., 23., 24., 26., 27., 28.):
            t_, Th, _, q_, k_d = sound(n, p, v); o.append(f"{p:.0f} bar {1e3*t_:.2f} mm, {Th:.0f} K, {q_/1e6:.1f} MW/m2, {k_d:.2f}"+(' too hot' if Th > WALL[n][2] else '')+(' burnout' if q_/1e6 > end else ''))
            if Th > WALL[n][2] or q_/1e6 > end: break
        print(f"  {n}, thinnest sound wall, same throat, coolant at {v:.0f} m/s with burnout at {end:.1f} MW/m2: "+'; '.join(o))
    for n, v in (('nickel', 15.), ('nickel', 20.), ('copper alloy', 15.), ('copper alloy', 20.)):     # tubes or milled channels: 1 mm whatever the pressure
        o = [(p, *throat(n, p, 1e-3, v)) for p in range(14, 60)]; end = 15*np.sqrt(v/20); p, Th, _, q_, _ = next(x for x in o if x[1] > WALL[n][2] or x[3]/1e6 > end); print(f"  {n}, 1 mm in tubes, coolant at {v:.0f} m/s: {'burnout' if q_/1e6 > end else 'too hot'} at {p} bar, {Th:.0f} K")
    for n in WALL: print(f"  largest and smallest sound engine with two plain walls of {n}, coolant at 15 m/s, kN: "+', '.join(f"{p:.0f} bar {a_/1e3:.0f} {b_/1e3:.0f}" for p in (10., 14., 18., 22., 26.) for a_, b_ in [largest(n, p)]))
    # walls and mass of a drawn engine: PRP-M4
    def walls(Dt, eps, cr, Ls, b, ti, ri, pd):
        """Both walls along the contour, kg. Outer wall of 304L against pd bar up to an area ratio of 4 behind the throat, 1 mm beyond."""
        x, q = contour(Dt, eps, cr, max(Ls, .577*Dt/2*(cr**1.5-1)), b); L_ = np.concatenate([[0.], np.cumsum(np.hypot(np.diff(x), np.diff(q)))]); ss = np.linspace(0, L_[-1], 3000); x, q = np.interp(ss, L_, x), np.interp(ss, L_, q)
        to = np.where((x > 0) & (q > Dt), 1e-3, np.maximum(1e-3, 1.4*pd*1e5*q/515e6)); return np.trapezoid(2*np.pi*q*(ti*ri+to*7900), ss)
    cr0 = lambda F: float(np.interp(np.log(F), np.log([5e4, 1e5, 5e6, 7e6]), [4., 2., 2., 1.3]))
    tdef = 1e-3
    for i in range(60): Th, tn, _, _ = throat('nickel', 16., tdef); tdef = .4*tdef+.6*max(1e-3, 1.4*(1.46-.57)*16e5*Dt/2/(np.interp((min(Th, 1100.)+boil(1.46*16))/2, TY, WALL['nickel'][0])*1e6))
    w_, w0 = walls(Dt, 4., 3., 1., .8, 2.5e-3, 8900., 16*df), walls(Dt, 4., cr0(Fv), 1., .8, tdef, 8900., 1.46*16); rp = mtp((vo*(do*16e5-2.57e5)/.72+vf*(df*16e5-2.57e5)/.70)/1047.2)/mtp(t0)
    print(f"  first engine: walls {w_:.1f} kg against {w0:.1f} by default (inner wall {1e3*tdef:.2f} mm), pumps {rp:.3f} of the reference; fit {1.6*m0:.1f} kg, engine {1.6*m0*(1+.35*(w_/w0-1)+.20*(rp-1)):.1f} kg")

    def drawn(liq, F, pc, eps, isp, mr, stu=False, cr=None, b=.8, xl=1., drop=.2, jk=.2, pin=None, plain=0., boost=False, one=False):
        """Mass of a drawn open-cycle engine over the fit, fuel pump in rpm, weight of the default walls in kg. liq: density, vapor pressure, suction speeds without and with an inducer and highest specific speed of the
        fuel, default L*. The hot wall is 1 mm in tubes, or two plain walls so many times as thick as they must be; a sturdy engine has these by default. The metal yields at 80 MPa."""
        ro, pv, S0, S1, top, Ls = liq; md_ = F/isp/g0; q = (md_*mr/(1+mr)/1141, md_/(1+mr)/ro); c0 = cr0(F); cr = cr or c0; h0 = .21/c0**2; kl = .03 if stu else .20; Dt_ = np.sqrt(4*F/(np.pi*1.75*pc*1e5)); pr = 2. if stu else 3.; pin = pin or pr
        def torque(po, pf, pin, bo=1.):
            w = [speed(q_*r_, r_, v_, s_, p_, pin, t_, bo) for q_, r_, v_, s_, p_, t_ in zip(q, (1141, ro), (1.013, pv), ((28e3, S0) if stu else (35e3, S1)), (po, pf), (1., top))]
            if one: w = [min(w)]*2
            return sum(q_*(p_-pin-1)*1e5/.73/w_ for q_, p_, w_ in zip(q, (po, pf), w)), w
        po = pc*(1+drop+kl+.21/cr**2); d0 = (1.12, 1.46) if stu else (1.40+h0, 1.60+h0); t_, w = torque(po, po+jk*pc, pin, 2.83 if boost else 1.); tr, _ = torque(d0[0]*pc, d0[1]*pc, pr); least = lambda pd: max(1e-3, 1.4*(pd-.57*pc)*1e5*Dt_/2/80e6)
        W1, W0 = walls(Dt_, eps, cr, Ls*xl, b, max(1., plain)*least(po+jk*pc) if stu or plain else 1e-3, 8900., po+jk*pc), walls(Dt_, eps, c0, Ls, .8, least(d0[1]*pc) if stu else 1e-3, 8900., d0[1]*pc)
        return 1+.35*(W1/W0-1)+.20*((t_/tr)**.6+.45*boost-1), w[1]*30/np.pi, W0
    LQ = {'RP-1': (810, .01, 11e3, 25e3, 1., 1.15), 'methane': (422, 1.013, 11e3, 35e3, 1., 1.), 'hydrogen': (71, 1.013, 40e3, 98e3, .35, .65)}; rng = np.random.default_rng(1); ends = dict(b=(.6, 1.), cr=(1.3, 4.), xl=(.5, 1.5), drop=(.1, .35), jk=(.05, .5), pin=(1.3, 10.), boost=(True,), plain=(1., 1.5))
    for nm, o in (('RP-1, 1 MN, 50 bar, area ratio 10, sturdy', dict(liq=LQ['RP-1'], F=1e6, pc=50., eps=10., isp=299., mr=2.4, stu=True)), ('RP-1, 1 MN, 100 bar, 40', dict(liq=LQ['RP-1'], F=1e6, pc=100., eps=40., isp=324., mr=2.4)), ('RP-1, 7.8 MN, 70 bar, 16', dict(liq=LQ['RP-1'], F=7.77e6, pc=70., eps=16., isp=310., mr=2.4)),
                  ('methane, 20 kN, 100 bar, 40', dict(liq=LQ['methane'], F=2e4, pc=100., eps=40., isp=333., mr=3.3)), ('methane, 2 MN, 100 bar, 40', dict(liq=LQ['methane'], F=2e6, pc=100., eps=40., isp=336., mr=3.3)), ('hydrogen, 1 MN, 54 bar, 27.5', dict(liq=LQ['hydrogen'], F=1.02e6, pc=54., eps=27.5, isp=419., mr=5.5))):
        z, n_, w0 = drawn(**o); mf_ = fit(o['F'], o['eps'], o['pc'], 1.6 if o.get('stu') else 1.); print(f"  {nm}: default {z:.3f} of the fit, fuel pump at {n_:.0f} rpm, walls {100*w0/mf_:.0f}% of the fit"+('' if o.get('stu') else f", {100*w0/mf_/.53:.0f}% if light")+"; change in %: "+'; '.join(f"{k} "+', '.join(f"{v:g} {100*(drawn(**o, **{k: v})[0]-z):+.0f}" for v in vs) for k, vs in ends.items()))
    o = dict(liq=LQ['RP-1'], F=1e6, pc=100., eps=40., isp=324., mr=2.4); print('  what a boost pump takes off a 1 MN engine at 100 bar, share of its mass at a lowest inlet of so many bar: '+', '.join(f"{q:g} {100*(drawn(**o, pin=q)[0]-drawn(**o, pin=q, boost=True)[0]):+.0f}%" for q in (1.3, 1.5, 2., 2.5, 3., 4.)))
    low, high, off, wrong = 9., [0., 0.], 0., 0.
    for i in range(600):
        k = ('RP-1', 'methane', 'hydrogen')[i % 3]; F = 10**rng.uniform(3.7, 6.9); pc = rng.uniform(10., 300.); o = dict(liq=LQ[k], F=F, pc=pc, eps=rng.uniform(3., 80.), isp=320., mr=2.4 if k == 'RP-1' else 3.3 if k == 'methane' else 5.5, stu=i % 2 == 0, one=i % 4 < 2)
        if i % 2: off = max(off, abs(drawn(**o)[0]-1))
        d = dict(b=rng.uniform(.6, 1.), cr=rng.uniform(1.3, 6.), xl=rng.uniform(.5, 1.5), drop=rng.uniform(.1, .4), jk=rng.uniform(.03, .6), pin=min(.5*pc, rng.uniform(1.3, 20.)), plain=rng.uniform(1., 1.5), boost=rng.random() < .3)
        if i % 2 and (i % 4 == 1 or 1.4*(.63+d['drop']+d['jk'])*pc*1e5*np.sqrt(F/(np.pi*1.75*pc*1e5))/80e6 > 5e-3): d['plain'] = 0.     # tubes in half of the conventional engines, and wherever a plain wall would have to be thicker than 5 mm
        v = drawn(**o, **d)[0]; low = min(low, v); k_ = int(i % 2 == 1 and d['plain'] > 0); high[k_] = max(high[k_], v)
        wrong = max([wrong]+[1-drawn(**o, **{**d, k_: d[k_]*f_})[0]/v for k_, f_ in (('b', 1.05), ('xl', 1.05), ('drop', 1.05), ('jk', 1.05), ('plain', 1.05), ('pin', .95))])
    for t_, v, lim in (('lightest', low, .55), ('heaviest sturdy one or one with tubes', high[0], .80), ('heaviest conventional one with two plain walls', high[1], 2.)): check('PRP-V35', f'{t_} of 600 engines drawn at random, 5 kN to 8 MN, over the fit', v, 1, lim, 'A')
    check('PRP-V35', 'default engine against the fit, worst of 300', off, 0, 1e-9, 'A'); check('PRP-V35', 'most mass that one of 3,600 steps toward a price takes off an engine', wrong, 0, 1e-3, 'A')
    v = drawn(LQ['methane'], 2e4, 100., 40., 333., 3.3, plain=1.); print(f"  methane, 20 kN, 100 bar, 40, with the least two plain walls: {v[0]:.2f} of the fit")
    W_ = [(drawn(LQ['RP-1'], F, pc, 20., 320., 2.4)[2]/fit(F, 20., pc), F, pc) for F in (1e5, 3e5, 1e6, 3e6) for pc in (50., 100.)]; print('  default walls over the fit of a conventional engine with RP-1 and area ratio 20: '+', '.join(f"{F/1e3:.0f} kN {pc:.0f} bar {100*w:.0f}%" for w, F, pc in W_))
    # shaft after flame-out: PRP-M7 with m = 0
    def race(perox, E=1., dt=1e-3, tau=.35, top=0.):
        for i in range(3000):
            f_ = lambda E: 2/tau*((1.02*np.sqrt(E) if perox else 0.)-.02*E); E = max(0., E+dt*f_(E+.5*dt*f_(E))); top = max(top, E)
            if E >= 1.44: return (i+1)*dt, np.sqrt(top)
        return np.inf, np.sqrt(top)
    check('PRP-V35', 'peroxide turbine after flame-out, time to 1.2 times rated speed, against the closed form', race(True)[0], .35/.02*np.log(1./(1.02-.024)), .02, 'A', 's'); print(f"  any other turbine: highest speed {race(False)[1]:.2f} of rated in 3 s")
    # flame-out: PRP-M7. The pump that still has liquid goes on loading the shaft with its share of the power
    share = vo*(do*16e5-2.57e5)/.72; share = share/(share+vf*(df*16e5-2.57e5)/.70)
    def shaft_out(load, close=None, late=0., tau=.35, dt=1e-3):
        """Peroxide turbine after a flame-out. load: share of the rated pump power taken by the pump that still has liquid. The turbine valve starts to close late seconds after it and takes close seconds, the main
        valve follows as in PRP-M7. Returns the time to 1.2 times rated speed and the highest speed over rated."""
        def f_(t, E):
            b = t-late; s = np.sqrt(max(E, 1e-9)); ut, um = 1., 1.
            if close and b > 0: ut = max(0., 1-b/close); um = min(1., max(0., 1-(b-.3)/(.4 if close < 1 else 2.9)))
            q = um*min(s, 1.); z = q/s; return 2/tau*(1.02*ut*s-load*q*(1.25*E-.25*q*q)/min(1., max(.3, 2*z-z*z))-.02*E)
        E = top = 1.; past = np.inf
        for i in range(5000): k = f_(i*dt, E); E = max(0., E+dt*f_((i+.5)*dt, max(0., E+.5*dt*k))); top = max(top, E); past = min(past, (i+1)*dt) if E >= 1.44 else past
        return past, np.sqrt(top)
    print(f"  first engine after a flame-out: the oxygen pump takes {share:.2f} of the pump power, the alcohol pump {1-share:.2f}")
    for nm, a_ in (('oxygen gone', 1-share), ('alcohol gone', share), ('both gone', 0.)): print(f"  {nm}: 1.2 times rated speed after {shaft_out(a_)[0]:.2f} s; highest speed if the turbine valve closes from the flame-out in 0.25 s {shaft_out(a_, .25)[1]:.2f}, 0.1 s later {shaft_out(a_, .25, .1)[1]:.2f}; in 1.2 s {shaft_out(a_, 1.2)[1]:.2f}, 0.1 s later {shaft_out(a_, 1.2, .1)[1]:.2f}")
    print('  combustion efficiency against drawn over default characteristic length: '+', '.join(f"{x:g}: {.01*(1-np.exp(3*(1-x))):+.4f}" for x in (.5, .65, .8, 1.25, 1.5, 2.)))
    c1 = rocket(*al, 1.3, 16., 4.)['c']; RT = R/c1['M'][0]*.95*c1['T'][0]; V = np.pi/4*Dt**2; gather = .05*md*.12
    print(f"  hard start: unlit propellant gathers to at most {gather:.2f} kg at 5% flow; passes 1.35, 1.5 and 1.8 times rated pressure after "+', '.join(f"{-.12*np.log(1-f*16e5*V/RT/gather):.3f}" for f in (1.35, 1.5, 1.8))+' s')


def viscosity(names, x, T):
    """Viscosity of a hot gas in uPa s from simple kinetic theory: force constants of [67], Neufeld's collision integral, Wilke's mixing rule. x: (B, species)."""
    M = 1e3*np.array([mm(SP[n][0]) for n in names]); s, e = np.array([FORCE[n] for n in names]).T; t = T[:, None]/e
    mu = 2.6693*np.sqrt(M*T[:, None])/s**2/(1.16145*t**-.14874+.52487*np.exp(-.77320*t)+2.16178*np.exp(-2.43787*t))
    ph = (1+np.sqrt(mu[:, :, None]/mu[:, None, :])*(M[None, None, :]/M[None, :, None])**.25)**2/np.sqrt(8*(1+M[None, :, None]/M[None, None, :]))
    return (x*mu/np.einsum('bij,bj->bi', ph, x)).sum(1)


# force constants of table I of [67]: diameter in angstrom, depth of the well in K. HO2, which the table lacks, takes the values of O2
FORCE = {'H': (2.708, 37.), 'H2': (2.827, 59.7), 'O': (3.050, 106.7), 'O2': (3.467, 106.7), 'OH': (3.147, 79.8), 'H2O': (2.641, 809.1), 'HO2': (3.467, 106.7), 'H2O2': (4.196, 289.3), 'CO': (3.690, 91.7),
         'CO2': (3.941, 195.2), 'N': (3.298, 71.4), 'N2': (3.798, 71.4), 'NO': (3.492, 116.7), 'NH3': (2.900, 558.3), 'CH4': (3.758, 148.6)}
# saturated liquids of NASA's and NBS's surveys: K, kg/m3, Pa, latent heat J/kg, J/kg/K, W/m/K, Pa s. Oxygen [68], parahydrogen [69], methane [70], [73], nitrogen [71], [72]
OX, CH = 31.9988, 16.043; BTU = 2326.; PSI = 6894.757
SURVEY = {'oxygen': [(70, 38.649*OX, .061*PA, 7376.6e3/OX, 53.34e3/OX, .17671, 363.68e-6), (90, 35.686*OX, .981*PA, 6818.0e3/OX, 54.26e3/OX, .151715, 196.83e-6), (110, 32.358*OX, 5.363*PA, 6057.4e3/OX, 57.47e3/OX, .124402, 119.02e-6)],
          'hydrogen': [(16, 75.1030, 21.6e3, 453.0e3, 7360, .08886, 19.415e-6), (20.268, 70.7864, 101.3e3, 445.5e3, 9660, .09892, 13.198e-6), (26, 62.8337, 403.5e3, 389.0e3, 14800, .09843, 8.803e-6)],
          'methane': [(100, 27.364*CH, 34.5e3, 8511.7e3/CH, 54.05e3/CH, .206, 156.3e-6), (120, 25.567*CH, 191.9e3, 7942.7e3/CH, 57.28e3/CH, .173, 98.4e-6), (150, 22.324*CH, 1041.4e3, 6610.8e3/CH, 65.80e3/CH, .129, 55.8e-6)],
          'nitrogen': [(80, 16.01846/.02012, 19.87*PSI, 83.92*BTU, .495*4186.8, .1299, 137.7e-6), (100, 16.01846/.02326, 113.0*PSI, 69.07*BTU, .552*4186.8, .0981, 72.6e-6)]}
COL = ('density_kg_m3', 'vapor_pressure_Pa', 'latent_heat_J_kg', 'heat_capacity_J_kgK', 'conductivity_W_mK', 'viscosity_Pa_s')


def file_checks(gp):
    """The tables in oracles/stand against numbers they were not made from. gp: gas of H and O."""
    head('PRP-V32 combustion files of the game, made with NASA CEA, against the check solver')
    rng = np.random.default_rng(32); rn2 = np.random.default_rng(33)
    for nm, fn in FILES.items():
        fu, ox, lo, hi = {**Table.PAIRS, 'NTO/MMH': ({'MMH': 1}, 'NTO', .8, 3.6)}[nm]; T_ = File(f'combustion/{fn}.csv'); names = Gas([el for i, el in enumerate(EL) if any(REAC[f][0][i] for f in [*fu, ox])]).names

        def compare(mr, pc, ep):
            """Every column of the file at these points, as (file, check solver), and the worst mole fraction at the exit."""
            a, b, x = T_('chamber', mr, pc), T_('nozzle', mr, pc, ep), T_('exhaust', mr, pc, ep); r = rocket(fu, ox, mr, pc, ep, True); c, e = r['c'], r['e']; X = c['n']/c['nt'][:, None]
            q = {'T': (a['T_K'], c['T']), 'M': (a['molar_mass_g_mol'], 1e3*c['M']), 'gs': (a['gamma_s'], c['gs']), 'a': (a['sound_speed_m_s'], c['a']), 'cpf': (a['cp_frozen_J_kgK'], c['cpf']), 'cp': (a['cp_equilibrium_J_kgK'], c['cp']),
                 'cs': (a['cstar_m_s'], r['cstar']), 'I': (a['cstar_m_s']*b['cf_vacuum']/g0, r['ivac']), 'mu': (a['viscosity_uPa_s'], viscosity(names, X, c['T'])), 'fr': (b['frozen_over_shifting_I'], r['ivac_fr']/r['ivac']), 'pe': (np.exp(b['ln_pe_over_pc']), r['pepc']),
                 'Te': (b['T_exit_over_T_chamber'], e['T']/c['T']), 'Me': (b['mach_exit'], r['Me']), 'ge': (x['gamma_s_exit'], e['gs']), 'Mx': (x['molar_mass_exit_g_mol'], 1e3*e['M'])}
            seen = {k[2:]: np.maximum(v, 0) for k, v in x.items() if k[:2] == 'x_'}; s = {k: seen.get(k, 0)-e['n'][:, j]/e['nt'] for j, k in enumerate(names)}
            return {k: float(np.abs(u/v-1).max()) for k, (u, v) in q.items()}, max(float(np.abs(v).max()) for v in s.values())
        u = rng.random((60, 3)); w, xm = compare(lo+(hi-lo)*u[:, 0], 400**u[:, 1], 1.5*(400/1.5)**u[:, 2])
        check('PRP-V32', f'{nm} file, 60 points, worst c*', w['cs'], 0, .002, 'C'); check('PRP-V32', f'{nm} file, 60 points, worst vacuum I', w['I'], 0, .002, 'C'); check('PRP-V32', f'{nm} file, 60 points, worst mole fraction at the exit', xm, 0, .01, 'C', absolute=True)
        # 300 more: anywhere, in the first two steps of mixture ratio, and within a step of exactly enough oxygen, where the gas changes fastest
        bf, bo = mix(fu, None, 0.)[0][0], mix({'H2O': 1}, ox, 1e9)[0][0]; st = (bf[0]/2+2*bf[2]-bf[1])/bo[1]; d = (hi-lo)/36; u = rn2.random((300, 3)); mr = np.concatenate([lo+(hi-lo)*u[:100, 0], lo+2*d*u[100:200, 0], np.clip(st+d*(2*u[200:, 0]-1), lo, hi)])
        w, xm = compare(mr, 400**u[:, 1], 1.5*(400/1.5)**u[:, 2])
        for ks, lim in ((('T', 'M', 'gs', 'a', 'cpf'), .005), (('cp',), .05), (('cs', 'I', 'fr', 'Mx'), .003), (('pe', 'Te', 'Me', 'ge'), .03), (('mu',), .25)):
            for k in ks: check('PRP-V32', f'{nm} file, 300 points, worst {WORD[k]}', w[k], 0, lim, 'C')
        check('PRP-V32', f'{nm} file, 300 points, worst mole fraction at the exit', xm, 0, .01, 'C', absolute=True); print(f"  {nm}: exactly enough oxygen at {st:.3f}")

    head('PRP-V33 liquid files of the game against measurements and other models they were not made from')
    L = {k: File(f'liquids/{k}.csv') for k in ('rp1', 'peroxide98', 'peroxide90', 'peroxide76', 'ethanol75', 'oxygen', 'hydrogen', 'methane', 'nitrogen')}
    q = lambda k, c, t: L[k]('liquid', t)[c][0]
    check('PRP-V33', 'RP-1 density at 296.5 K, another sample', q('rp1', 'density_kg_m3', 296.47), 799.04, .01, 'C', 'kg/m3')
    for n, v in (('the same sample as the density', 1.475), ('a second sample', 1.5768), ('ultra-low sulfur', 1.5968), ('TS-5', 1.6021)): check('PRP-V33', f'RP-1 kinematic viscosity at 313 K, {n}', q('rp1', 'viscosity_Pa_s', 313.15)/q('rp1', 'density_kg_m3', 313.15)*1e6, v, .05, 'C', 'mm2/s')
    print('  RP-1 viscosity of the first sample at other temperatures, file against measurement: '+', '.join(f"{t:.0f} K {1e8*q('rp1', 'viscosity_Pa_s', t)/q('rp1', 'density_kg_m3', t)/v-100:+.1f}%" for t, v in ((243.29, 7.667), (253.15, 5.369), (273.15, 3.093), (298.15, 1.872), (323.15, 1.282), (333.15, 1.126))))
    T_, p_ = 575., 40e6; B_ = 1e6*(24.3523-.2509*(T_-470)+.000635*(T_-470)**2); print(f"  RP-1 at {T_:.0f} K and 400 bar by the formula in its file: {q('rp1', 'density_kg_m3', T_)/(1-.07963578*np.log((p_+B_)/(max(101325., q('rp1', 'vapor_pressure_Pa', T_))+B_))):.0f} kg/m3")
    check('PRP-V33', 'RP-1 conductivity at 288.7 K, reference model', q('rp1', 'conductivity_W_mK', 288.7), .11276, .05, 'C', 'W/m/K')
    check('PRP-V33', 'RP-1 heat capacity at 293 K, reference model', q('rp1', 'heat_capacity_J_kgK', 293.15), 1941, .05, 'C', 'J/kg/K')
    check('PRP-V33', '90% peroxide, vapor pressure at 448 K, table of the handbook', q('peroxide90', 'vapor_pressure_Pa', 448.15)/1e3, 37.4*6.894757, .10, 'C', 'kPa')
    hv = {k: R*298.15*gp.th(np.array([298.15]))[1][0][gp.names.index(k)]/mm(SP[k][0])-REAC[k][1] for k in ('H2O', 'H2O2')}; hv['C2H5OH'] = 42.3e3/.0460684          # alcohol: [76]
    for c_ in (.98, .90, .76):                                # the maker's table gives 70% and 100%; volume and heat capacity between them go by mass
        k = f'peroxide{100*c_:.0f}'; w = (c_-.7)/.3; at = lambda a, b: a+(b-a)*w
        check('PRP-V33', f'{100*c_:.0f}% peroxide, density at 293 K, a maker\'s table', q(k, 'density_kg_m3', 293.15), 1/at(1/1289, 1/1450), .005, 'C', 'kg/m3'); check('PRP-V33', f'{100*c_:.0f}% peroxide, viscosity at 293 K, a maker\'s table', 1e3*q(k, 'viscosity_Pa_s', 293.15), at(1.23, 1.25), .02, 'C', 'mPa s')
        check('PRP-V33', f'{100*c_:.0f}% peroxide, heat capacity at 298 K, a maker\'s table', q(k, 'heat_capacity_J_kgK', 298.15), at(3100, 2600), .02, 'C', 'J/kg/K')
        check('PRP-V33', f'{100*c_:.0f}% peroxide, latent heat at 298 K, heats of formation', q(k, 'latent_heat_J_kg', 298.15), c_*hv['H2O2']+(1-c_)*hv['H2O']+MIXED(c_), .02, 'A', 'J/kg')
    check('PRP-V33', '75% alcohol, latent heat at 298 K, the pure liquids', q('ethanol75', 'latent_heat_J_kg', 298.15), .75*hv['C2H5OH']+.25*hv['H2O'], .02, 'A', 'J/kg')
    for t, d in ((283.15, .86408), (293.15, .85564), (303.15, .84698), (313.15, .83809)): check('PRP-V33', f'75% alcohol, density at {t:.0f} K', q('ethanol75', 'density_kg_m3', t), 1e3*d, .005, 'C', 'kg/m3')
    for t, k7, k8 in ((299.4, .241, .212), (338.4, .240, .207)): check('PRP-V33', f'75% alcohol, conductivity at {t:.0f} K', q('ethanol75', 'conductivity_W_mK', t), k7+(k8-k7)*(.75-.7016)/(.7996-.7016), .05, 'C', 'W/m/K')
    check('PRP-V33', '75% alcohol, viscosity at 343 K', q('ethanol75', 'viscosity_Pa_s', 343.15)*1e3, .6725, .05, 'C', 'mPa s')     # between .695 for 70% and .650 for 80% [47]
    for t, p in ((316.2, 19.71), (381.4, 283.), (423.7, 941.)): check('PRP-V33', f'75% alcohol, vapor pressure at {t:.0f} K', q('ethanol75', 'vapor_pressure_Pa', t)/1e3, p, .05, 'C', 'kPa', fit=True)
    for n, rows in SURVEY.items():
        for t, *v in rows:
            for c, x, lim in zip(COL, v, (.005, .02, .005, .05, .09, .07)): check('PRP-V33', f"{n} at {t:g} K, {c.split('_')[0]} {c.split('_')[1] if c[0] in 'vlh' and c[:3] != 'vis' else ''}".strip()+', survey', q(n, c, t), x, lim, 'C')
    F5 = (('oxygen', 90.188, (9.445, -.637, .226), 154.60, 213.1, .316), ('hydrogen', 20.271, (6.006, 1.054, .929), 32.938, 446.1, .230), ('methane', 111.667, (9.178, -.502, 1.036), 190.564, 510.8, .332), ('nitrogen', 77.355, (9.1, -.681, 1.206), 126.192, 199.2, .354))
    for n, t1, c, tc, h1, m in F5:
        ax = L[n].ax[0]; t = np.linspace(ax[2], ax[3], 4*ax[0]); v = L[n]('liquid', t); p = 101325*np.exp(np.dot(c, [(1-t1/t)**k for k in (1, 2, 3)]))
        print(f"  {n}, formulas of PRP-M17 against the file: vapor pressure within {np.abs(p/v['vapor_pressure_Pa']-1).max():.1%}, latent heat within {np.abs(1e3*h1*((tc-t)/(tc-t1))**m/v['latent_heat_J_kg']-1).max():.1%}")

    head('PRP-V36 files of the storable liquids of spacecraft')
    st = {k: File(f'liquids/{k}.csv', 'orbit') for k in ('tetroxide', 'hydrazine', 'mmh', 'udmh', 'aerozine50')}
    for (n, t), v in STORABLE.items():
        f_ = st[n]('liquid', t)
        for c, x, lim in zip(COL, v, (.005, .10, .05, .05, .02, .07)):
            if x: check('PRP-V36', f"{n} at {t:g} K, {c.split('_')[0]} {c.split('_')[1] if c[0] in 'vlh' and c[:3] != 'vis' else ''}".strip()+', RocketProps', f_[c][0], x, lim, 'C', fit=True)
    # latent heat of nitrogen tetroxide from heats of formation, kJ/mol: N2O4 gas, NO2, N2O4 liquid; and the equilibrium constant, bar (JANAF tables)
    for t, g1, g2, l1, kp in ((300., 9.060, 33.083, -19.463, 10**(2*8.944*-1+17.122)), (350., 8.673, 32.768, (-19.463-13.139)/2, 10**(2*8.125*-1+16.902))):
        f_ = st['tetroxide']('liquid', t); a_ = np.sqrt(kp/(kp+4*f_['vapor_pressure_Pa'][0]/1e5)); check('PRP-V36', f'tetroxide at {t:g} K, latent heat from heats of formation, {100*a_:.0f}% split', f_['latent_heat_J_kg'][0]/1e3, ((1-a_)*g1+2*a_*g2-l1)/.092011, .05, 'C', 'kJ/kg', fit=True)

    head('PRP-V34 gas from decomposed peroxide')
    P = File('combustion/peroxide.csv'); check('PRP-V34', 'turbine inlet of the Redstone A-7, 76% peroxide', P('gas', 76.)['T_K'][0], 666.5, .02, 'C', 'K')
    for c_ in (.76, .90, .98):
        h0 = c_*REAC['H2O2'][1]+(1-c_)*REAC['H2O'][1]-MIXED(c_); n_, Tc, cpm, gm = decomposed(gp, c_, h0)
        check('PRP-V34', f'{100*c_:.0f}% file against the check solver, gas temperature', P('gas', 100*c_)['T_K'][0], Tc, .005, 'C', 'K')
    v = P('gas', np.linspace(70, 100, 13)); g_ = v['gamma_s']; c_ = np.sqrt(1e3*R*v['T_K']/v['molar_mass_g_mol']/g_)*((g_+1)/2)**((g_+1)/2/(g_-1))
    w = {k: 0. for k in ('molar_mass_g_mol', 'gamma_s', 'cp_J_kgK', 'sound_speed_m_s', 'steam_mass_share', 'viscosity_uPa_s')}
    for y in np.linspace(.70, 1., 13):
        n_, Tc, cpm, gm = decomposed(gp, y, y*REAC['H2O2'][1]+(1-y)*REAC['H2O'][1]-MIXED(y)); nt = n_.sum(); f_ = P('gas', 100*y)
        for k, v_ in zip(w, (1e3/nt, gm, cpm, np.sqrt(gm*nt*R*Tc), n_[0, gp.names.index('H2O')]*mm(SP['H2O'][0]), viscosity(gp.names, n_/nt, np.array([Tc]))[0])): w[k] = max(w[k], abs(float(f_[k][0])/v_-1))
    for k, n_ in zip(w, ('molar mass', 'gamma', 'heat capacity', 'sound speed', 'share of steam', 'viscosity')): check('PRP-V34', f'file, worst {n_} of 13 strengths', w[k], 0, .25 if k[0] == 'v' else .005, 'C')
    check('PRP-V34', 'file, worst c* of 13 strengths against a gas that keeps its composition', np.abs(v['cstar_m_s']/c_-1).max(), 0, .005, 'A')


STORABLE = {  # RocketProps 0.1.10 [64]: density, vapor pressure, latent heat, heat capacity, conductivity, viscosity. None: README.md of the tables says why the two differ
    ('tetroxide', 280.): (1471.8, 49341, None, 1529.2, .13832, 4.9583e-4), ('tetroxide', 340.): (1326.3, 7.0321e5, None, 1786.4, .10111, 2.3450e-4),
    ('hydrazine', 280.): (1021.4, 585.5, 1.3749e6, 3058.0, None, 1.2811e-3), ('hydrazine', 340.): (968.23, 16203, 1.2854e6, 3209.5, None, 5.1397e-4),
    ('mmh', 280.): (892.08, 2247.2, 8.9184e5, 2911.9, .2513, 1.1151e-3), ('mmh', 340.): (834.31, 47087, 8.2007e5, 2996.3, .23669, 4.0966e-4),
    ('udmh', 280.): (803.3, 9009.2, 5.9551e5, 2736.0, .16461, 6.9795e-4), ('udmh', 340.): (741.56, 1.1838e5, 5.3344e5, 2959.2, .13833, 3.0503e-4),
    ('aerozine50', 280.): (915.28, 9090.9, None, 3008.8, .28884, 1.1401e-3), ('aerozine50', 340.): (860.11, 91684, None, 3189.1, .2743, 4.6894e-4)}
MIXED = lambda c: 4184*np.interp(100*c, (70, 75, 90, 95, 98, 100), (9., 8.15, 4.3, 2.4, 1., 0))


def decomposed(gp, c, h0):
    """Peroxide of mass share c turned into steam and oxygen at enthalpy h0: mol per kg, temperature, heat capacity, gamma."""
    n = np.array([[{'H2O': c/.0340147+(1-c)/.0180153, 'O2': .5*c/.0340147}.get(k, 1e-30) for k in gp.names]]); T = 900.
    for k in range(40):
        cp, h, S0 = gp.th(np.array([T])); T = T-(R*T*(n*h).sum()-h0)/(R*(n*cp).sum())
    cp = gp.th(np.array([T]))[0]; cpm = R*(n*cp).sum(); return n, T, cpm, cpm/(cpm-n.sum()*R)


def main():
    t00 = time.time()
    print("PRP checks. src: C = published value read in a source, U = published value from memory (unconfirmed), A = analytic. FIT = an input was chosen with the result in view")
    LOXRP, LOXH, CH4 = {'RP1': 1}, {'LH2': 1}, {'LCH4': 1}; A50 = {'UDMH': .5, 'N2H4': .5}

    head('PRP-V1 equilibrium solver against NASA CEA 3.3.4 (shifting, infinite-area)')
    # name, fuel, ox, mr, pc bar, eps, CEA ivac s, CEA c* m/s
    CEA = [('LOX/RP-1', LOXRP, 'LOX', 2.27, 67.7, 16, 334.38, 1807.0), ('LOX/LH2', LOXH, 'LOX', 5.5, 52.6, 27.5, 445.78, 2335.7),
           ('LOX/LH2', LOXH, 'LOX', 6.03, 206.4, 69, 462.76, 2320.8), ('LOX/LH2', LOXH, 'LOX', 5.88, 43.6, 280, 481.21, 2304.6),
           ('LOX/CH4', CH4, 'LOX', 3.6, 300, 34.34, 367.98, 1851.0), ('LOX/RP-1', LOXRP, 'LOX', 2.72, 257, 36.4, 358.42, 1810.0),
           ('NTO/UDMH', {'UDMH': 1}, 'NTO', 2.67, 147, 26.2, 332.85, 1732.8), ('NTO/A-50', A50, 'NTO', 1.6, 7.1, 47.5, 335.89, 1741.9),
           # wall streams and alcohol, CEA run with condensed carbon, C(gr), left out
           ('F-1 wall stream', LOXRP, 'LOX', 1.160, 67.7, 16, 264.01, 1434.1), ('RD-180 wall stream', LOXRP, 'LOX', 1.291, 267, 36.87, 290.74, 1522.2),
           ('Raptor 2 wall stream', CH4, 'LOX', 1.5, 300, 34.34, 301.14, 1560.3), ('LM descent wall stream', A50, 'NTO', .96, 7.6, 47.5, 309.88, 1666.8),
           ('LOX/ethanol 75%', *Table.PAIRS['LOX/ethanol 75%'][:2], 1.324, 21.93, 3.61, 270.83, 1653.0), ('ethanol wall stream', *Table.PAIRS['LOX/ethanol 75%'][:2], .807, 21.93, 3.61, 237.73, 1474.3)]
    for i, (n, f, o, mr, pc, ep, I, C) in enumerate(CEA):
        r = rocket(f, o, mr, pc, ep)
        check('PRP-V1', f'{n} eps {ep} Isp vac', r['ivac'][0], I, .002, 'C', 's')
        check('PRP-V1', f'{n} eps {ep} c*', r['cstar'][0], C, .002, 'C', 'm/s')

    head('PRP-V2 combustion tables: interpolation against direct solutions at 60 points per pair, edge cells included')
    TAB = {}; rng = np.random.default_rng(2)
    for nm in Table.PAIRS:
        T_ = TAB[nm] = Table(nm); u = rng.random((60, 3))
        for k, n in enumerate(Table.N):                       # the first 24 points sit in a first or last cell of at least one axis
            u[8*k:8*k+4, k] /= n-1; u[8*k+4:8*k+8, k] = 1-u[8*k+4:8*k+8, k]/(n-1)
        x = T_.lo+(T_.hi-T_.lo)*u; ex = rocket(T_.f, T_.o, x[:, 0], np.exp(x[:, 1]), np.exp(x[:, 2]), True); t = T_(x[:, 0], np.exp(x[:, 1]), np.exp(x[:, 2]))
        check('PRP-V2', f'{nm} worst c* error', np.abs(t['cstar']/ex['cstar']-1).max(), 0, .001, 'A'); e_ = np.abs(t['ivac']/ex['ivac']-1); check('PRP-V2', f'{nm} worst Isp error', e_.max(), 0, .001, 'A')
        print(f"  {nm}: median Isp error {np.median(e_):.1e}, worst frozen-to-shifting error {np.abs(t['ivac_fr']/t['ivac']*ex['ivac']/ex['ivac_fr']-1).max():.1e}, worst exit pressure error {np.abs(t['pepc']/ex['pepc']-1).max():.1e}; worst point MR {x[e_.argmax(), 0]:.2f}, {np.exp(x[e_.argmax(), 1]):.0f} bar, eps {np.exp(x[e_.argmax(), 2]):.0f}")

    for nm, mr, pc, ep in (('LOX/RP-1', 1.174, 8.9, 332.), ('NTO/A-50', 2.249, 400., 400.)):     # the worst places that a dense scan found: next to soot, and exactly enough oxygen
        t = TAB[nm](mr, pc, ep); ex = rocket(*Table.PAIRS[nm][:2], mr, pc, ep); check('PRP-V2', f'{nm} at MR {mr:g}, {pc:g} bar, eps {ep:g}, worse of c* and Isp', max(abs(t['cstar'][0]/ex['cstar'][0]-1), abs(t['ivac'][0]/ex['ivac'][0]-1)), 0, .0025, 'A')

    head('PRP-V3 / V4 delivered specific impulse, class efficiencies only')
    RG = (2734., 1060., 1.124); HG = (8000., 920., 1.363)     # turbine gas: cp, T, gamma
    dO, dR, dH = 1141., 810., 71.
    # name, pair, MR, pc bar, eps, Fvac N, kinetics class, eta c*, film, Isp vac, Isp sl, gas generator, src vac, src sl, fit?
    ENG = [('H-1', 'LOX/RP-1', 2.23, 48.6, 8, 1.02e6, 'HC', .975, .1, 289, 263, 'RP', 'U', 'U', 1),
           ('NK-33', 'LOX/RP-1', 2.60, 145.7, 27.7, 1.687e6, 'HC', .99, .1, 331, 297, '', 'U', 'U', 1),
           ('F-1', 'LOX/RP-1', 2.27, 67.7, 16, 7.77e6, 'HC', .975, .1, 304.1, 265, 'RP', 'U', 'C', 1),
           ('Merlin 1D', 'LOX/RP-1', 2.34, 97.0, 16, .981e6, 'HC', .975, .1, 311, 282, 'RP', 'C', 'C', 1),
           ('RD-180', 'LOX/RP-1', 2.72, 267, 36.87, 2.075e6, 'HC', .99, .1, 338, 311, '', 'C', 'C', 1),
           ('Raptor 2', 'LOX/CH4', 3.6, 300, 34.34, 2.53e6, 'HC', .99, .1, 347, 327, '', 'C', 'C', 1),
           ('RD-253', 'NTO/UDMH', 2.67, 147, 26.2, 1.63e6, 'ST', .99, .1, 316, 285, '', 'C', 'C', 1),
           ('LM descent', 'NTO/A-50', 1.6, 7.6, 47.5, 45.0e3, 'ST', .98, .15, 311, 0, '', 'C', '', 1),
           ('AJ10-137', 'NTO/A-50', 1.6, 6.7, 62.5, 91.2e3, 'ST', .98, .15, 314.5, 0, '', 'U', '', 1),
           ('RS-25', 'LOX/LH2', 6.03, 206.4, 69, 2.279e6, 'H2', .99, 0, 452.3, 366, '', 'C', 'C', 1),
           ('RL10A-3-3', 'LOX/LH2', 5.0, 26.56, 57.1, 66.72e3, 'H2', .986, 0, 444, 0, '', 'C', '', 1),
           ('RL10A-3-3A', 'LOX/LH2', 5.0, 32.785, 61, 73.00e3, 'H2', .986, 0, 445.6, 0, '', 'C', '', 0),
           ('RL10B-2', 'LOX/LH2', 5.88, 43.6, 280, 110.1e3, 'H2', .986, 0, 465.5, 0, '', 'C', '', 0),
           ('Vinci', 'LOX/LH2', 6.1, 60.0, 240, 180e3, 'H2', .986, 0, 457.2, 0, '', 'C', '', 0),
           ('J-2', 'LOX/LH2', 5.5, 52.6, 27.5, 1.033e6, 'H2', .986, 0, 421, 0, 'H', 'C', '', 0),
           ('HM7B', 'LOX/LH2', 5.0, 37.0, 83.1, 62.2e3, 'H2', .986, 0, 444.6, 0, 'H', 'C', '', 0),
           ('Vulcain 1', 'LOX/LH2', 5.3, 100., 45.1, 1.14e6, 'H2', .986, 0, 431, 0, 'H', 'C', '', 0),
           ('Vulcain 2', 'LOX/LH2', 6.1, 117.3, 58.2, 1.359e6, 'H2', .986, 0, 429, 0, 'H', 'C', '', 0),
           ('RD-0120', 'LOX/LH2', 6.0, 219., 85.7, 1.9613e6, 'H2', .99, 0, 455, 354, '', 'C', 'C', 0),
           ('LE-7', 'LOX/LH2', 5.9, 127., 52., 1.078e6, 'H2', .99, 0, 446, 349, '', 'C', 'C', 0),
           ('LE-7A', 'LOX/LH2', 5.9, 120., 51.9, 1.098e6, 'H2', .99, 0, 440, 338, '', 'C', 'C', 0),
           ('Redstone A-7', 'LOX/ethanol 75%', 1.324, 21.93, 3.61, 416.2e3, 'HC', .975, .1, 265, 235, '', 'C', 'C', 0)]
    res = {}; ev = {0: [], 1: []}; esl = {0: [], 1: []}; tp = []
    for n, pair, mr, pc, ep, Fv, k, ec, fl, Ipv, Ips, gg, sv, ss, ft in ENG:
        f, o = Table.PAIRS[pair][:2]; ch = chamber(f, o, mr, pc, ep, Fv, k, ec, fl); ct = chamber(f, o, mr, pc, ep, Fv, k, ec, fl, tab=TAB[pair]); tp.append(abs(ct['Iv']/ch['Iv']-1))
        Iv = ch['Iv']; x = 0.; Iex = 0.; assert TAB[pair].inside(ch['mrs'][:1])
        if gg:
            x, Iex = gg_fraction(pc, mr, dO, dR if gg == 'RP' else dH, RG if gg == 'RP' else HG)
        Ie = (1-x)*Iv+x*Iex; Is = Ie-(1-x)*PA*ch['Ae']*Iv/Fv
        ch.update(x=x, Iex=Iex, Ie=Ie, Is=Is); res[n] = ch
        print(f"{n:11s} ideal {ch['I0']:6.1f} kin {ch['kin']:.4f} bl {ch['bl']:.4f} div {ch['div']:.4f} c* {ch['cs']:6.0f} Dt {ch['Dt']:.4f} pe {ch['pe']:.4f} bar Me {ch['Me']:.2f} gg {100*x:.2f}% Iex {Iex:.0f} stream MR {'/'.join(f'{m:.3f}' for m in ch['mrs'])}{'' if TAB[pair].inside(ch['mrs']) else ' (wall stream clamped to the table edge)'}")
        check('PRP-V3', f'{n} Isp vac', Ie, Ipv, .025, sv, 's', ft); ev[ft].append(Ie/Ipv-1)
        if fl:
            c0 = chamber(f, o, mr, pc, ep, Fv, k, ec, 0.); print(f"{'':9s}without film cooling this row would read {100*(((1-x)*c0['Iv']+x*Iex)/Ipv-1):+.1f}%")
        if Ips:
            check('PRP-V4', f'{n} Isp sea level', Is, Ips, .025, ss, 's', ft); esl[ft].append(Is/Ips-1)
    At_ = (93565-82977)*4.4482216/PA/3.61; print(f"  Redstone A-7: published thrusts, area ratio, chamber pressure and flow imply c* {21.925e5*At_/(355*.45359237):.0f} m/s; ideal value {rocket(*Table.PAIRS['LOX/ethanol 75%'][:2], 1.324, 21.93, 3.61)['cstar'][0]:.0f} m/s")
    hy = np.array([res[n]['Ie']/I_-1 for n, I_ in (('RL10A-3-3A', 445.6), ('RL10B-2', 465.5), ('Vinci', 457.2), ('J-2', 421), ('HM7B', 444.6), ('Vulcain 1', 431), ('Vulcain 2', 429), ('RD-0120', 455), ('LE-7', 446), ('LE-7A', 440))])
    print(f"ten checked hydrogen engines, vacuum: mean {100*hy.mean():+.2f}% rms {100*np.sqrt((hy**2).mean()):.2f}% worst {100*max(hy, key=abs):+.2f}%")
    for ft, nm in ((0, 'checked'), (1, 'fit')):
        a_, b_ = np.array(ev[ft]), np.array(esl[ft]); print(f"{nm}: vacuum n={len(a_)} mean {100*a_.mean():+.2f}% rms {100*np.sqrt((a_**2).mean()):.2f}% worst {100*max(a_, key=abs):+.2f}% | sea level n={len(b_)} mean {100*b_.mean():+.2f}% rms {100*np.sqrt((b_**2).mean()):.2f}% worst {100*max(b_, key=abs):+.2f}%")
    check('PRP-V2', 'engine Isp through the table, worst of 22 engines', max(tp), 0, .001, 'A')

    check('PRP-V3', 'RL10A-3-3A throat diameter', res['RL10A-3-3A']['Dt'], 2*2.4724*.0254, .03, 'C', 'm')
    check('PRP-V3', 'RL10A-3-3 throat diameter', res['RL10A-3-3']['Dt'], 2*np.sqrt(20.75/np.pi)*.0254, .03, 'C', 'm')
    print('Best ideal vacuum Isp at pc 100 bar, eps 40, and bulk density')
    for nm, ro, rf in (('LOX/LH2', 1141, 70.8), ('LOX/CH4', 1141, 422), ('LOX/RP-1', 1141, 810), ('LOX/ethanol 75%', 1141, 856), ('NTO/MMH', 1433, 875), ('NTO/UDMH', 1433, 786), ('NTO/A-50', 1433, 899)):
        T_ = File(f'combustion/{FILES[nm]}.csv'); mg = np.arange(T_.ax[0][2], T_.ax[0][3], .01); a = T_('chamber', mg, 100.); I_ = a['cstar_m_s']*T_('nozzle', mg, 100., 40.)['cf_vacuum']/g0; i = I_.argmax()
        print(f"  {nm}: MR {mg[i]:.2f}, ideal {I_[i]:.1f} s, c* {a['cstar_m_s'][i]:.0f} m/s, Tc {a['T_K'][i]:.0f} K, bulk density {(1+mg[i])/(mg[i]/ro+1/rf):.0f} kg/m3, {sum(v.size for v in T_.v.values())} values")

    head('Worked example: LOX/CH4 gas-generator engine, 1 MN vacuum, pc 100 bar, MR 3.3, eps 20')
    ch = chamber(CH4, 'LOX', 3.3, 100, 20, 1e6, 'HC', .975, .1); x, Iex = gg_fraction(100, 3.3, dO, 422, (3450., 900., 1.16), ef=.72)
    Ie = (1-x)*ch['Iv']+x*Iex; md = 1e6/(Ie*g0); k = (1-x)*ch['Iv']/Ie; At = np.pi/4*ch['Dt']**2*k; Dt = np.sqrt(4*At/np.pi); q, Q = heat(ch, 2., 1.0, 850, 20, 1.0)   # k: share of thrust from the main chamber
    print(f"  ideal {ch['I0']:.1f} s; kinetics {ch['kin']:.4f}, boundary layer {ch['bl']:.4f}, divergence {ch['div']:.4f}, c* {ch['cs']:.0f} m/s; chamber {ch['Iv']:.1f} s; GG {100*x:.2f}% at {Iex:.0f} s; engine {Ie:.1f} s vacuum, {Ie-PA*20*At/(md*g0):.1f} s sea level")
    print(f"  throat {Dt:.4f} m, exit {Dt*np.sqrt(20):.3f} m, flow {md:.1f} kg/s, sea-level thrust {1e3-PA*20*At/1e3:.0f} kN, throat heat flux {q/1e6:.0f} MW/m2, wall heat {Q/1e6:.0f} MW, stream MR {ch['mrs'].round(3)}")
    c1 = rocket(CH4, 'LOX', 3.3, 100, 20)['c']; a_ = c1['a'][0]; Dc = Dt*np.sqrt(2.); V = .8*np.sqrt(2*20e5/422); f1 = .5861*a_/Dc
    print(f"  chamber {Dc:.3f} m, sound speed {a_:.0f} m/s, 1T {f1:.0f} Hz, fuel jet {V:.0f} m/s; index with like-on-like elements: 3 mm {.1*V/.003/f1:.2f} plain, {.1*V/.003/f1/3:.2f} with baffles and cavities; 5 mm {.1*V/.005/f1:.2f} plain, {.1*V/.005/f1/3:.2f} with both")
    th_ = 1.0*ch['cs']/(R/c1['M'][0]*.95*c1['T'][0]); lo_, hi_ = .1, 1.
    for k in range(40):
        md = .5*(lo_+hi_); tb_ = .6e-3*(100*md/70)**-.5; lo_, hi_ = (lo_, md) if .20*md >= chug_need(th_/tb_)[0] else (md, hi_)
    print(f"  chamber filling time, L* 1.0 m: {1e3*th_:.2f} ms; delay at full thrust {.6*(100/70)**-.5:.2f} ms, needed dP/pc {chug_need(th_/(.6e-3*(100/70)**-.5))[0]:.3f}; lowest throttle with fixed orifices and a rated drop of 0.20: {hi_:.2f}")
    print(f"  table size per propellant pair: {37*9*16*5+37*9*8} values, {8*(37*9*16*5+37*9*8)/1024:.0f} KiB")
    s0, s1_ = 1.0, .25; print(f"  one hot-fire test: Isp spread {s0}% before, {1/np.sqrt(1/s0**2+1/s1_**2):.2f}% after one test, {1/np.sqrt(1/s0**2+4/s1_**2):.2f}% after four")
    for nm, a_h, n_h in (('HTPB/O2', .146, .681), ('paraffin/O2', .488, .62)):
        print(f"  hybrid {nm}: regression at 300 and 100 kg/m2/s: {a_h*30**n_h:.2f} and {a_h*10**n_h:.2f} mm/s")

    head('PRP-V5 separation state at sea level (Schmucker, wall factor 1.8 at the lip)')
    PR = {'RS-25': (LOXH, 'LOX', 6.03, 69), 'J-2': (LOXH, 'LOX', 5.5, 27.5), 'F-1': (LOXRP, 'LOX', 2.27, 16), 'RL10B-2': (LOXH, 'LOX', 5.88, 280),
          'RD-180': (LOXRP, 'LOX', 2.72, 36.87), 'Merlin 1D': (LOXRP, 'LOX', 2.34, 16), 'Merlin Vac': (LOXRP, 'LOX', 2.34, 165)}
    good = 0; cases = [('RS-25', 189.4, True), ('RS-25', 126.9, False), ('J-2', 52.6, True), ('J-2', 39*1.01325, False), ('F-1', 67.7, True), ('RL10B-2', 43.6, False), ('RD-180', 267*.47, True), ('Merlin 1D', 97.*.57, True), ('Merlin Vac', 97., False)]
    for i, (n, pc, full) in enumerate(cases):
        f, o, mr, ep = PR[n]; eg = np.exp(np.linspace(np.log(1.5), np.log(ep), 40)); rt = rocket(f, o, mr, pc, eg); rt['epsg'] = eg
        mgn, es_ = flow_state(rt, pc, PA); ok = (mgn >= 1) == full; good += ok*(i > 0)
        su = rt['pepc'][-1]*pc*1e5/(.4*PA)
        print(f"  {n:10s} pc {pc:6.1f} bar  1-D pe/pa {rt['pepc'][-1]*pc*1e5/PA:.3f}  Schmucker margin {mgn:.2f}  Summerfield margin {su:.2f}  eps at separation {es_:.1f}  observed {'full' if full else 'separated'} {'ok' if ok else 'WRONG'}{'' if i else '  (sets the wall factor)'}")
    f, o, mr, ep = PR['RS-25']; eg = np.exp(np.linspace(np.log(1.5), np.log(ep), 40)); lo_, hi_ = 60., 200.
    for kw in (1.61, 1.8, 2.0):
        lo_, hi_ = 60., 200.
        for k in range(12):
            md = .5*(lo_+hi_); rt = rocket(f, o, mr, md, eg); rt['epsg'] = eg; lo_, hi_ = (lo_, md) if flow_state(rt, md, PA, kw)[0] >= 1 else (md, hi_)
        print(f"  RS-25 separates at sea level below {hi_:.0f} bar ({100*hi_/189.4:.0f}% power) with lip factor {kw}")
    check('PRP-V5', 'nozzle states classified correctly', good, len(cases)-1, 0, 'U')

    head('PRP-V6 pump power and gas-generator flow')
    hp, psi, lb, gpm = 745.7, 6894.757, .45359237, 6.30902e-5
    P1 = 25200*gpm*(1600-65)*psi/.746; P2 = 15250*gpm*(1856-45)*psi/.726        # NASA SP-8107, tables II and III
    check('PRP-V6', 'F-1 turbopump power', (P1+P2)/1e6, 52900*hp/1e6, .10, 'C', 'MW')
    check('PRP-V6', 'F-1 gas-generator flow', (P1+P2)/tw(.605, 2734, 1061, 1.124, 16.4), 171.8*lb, .15, 'C', 'kg/s')
    P1 = 8530*gpm*(1238-30)*psi/.73; P2 = 2920*gpm*(1114-39)*psi/.80
    check('PRP-V6', 'J-2 fuel pump power', P1/1e6, 7977*hp/1e6, .10, 'C', 'MW'); check('PRP-V6', 'J-2 oxidizer pump power', P2/1e6, 2358*hp/1e6, .10, 'C', 'MW')
    P1 = 1290*gpm*(356-49.8)*psi/.72+1190*gpm*(464-42.5)*psi/.70; check('PRP-V6', 'Redstone A-7 turbopump power', P1/1e3, 758*hp/1e3, .10, 'C', 'kW')
    check('PRP-V6', 'Redstone A-7 peroxide flow, turbine efficiency 0.372', 758*hp/tw(.372, 1700, 666.5, 1.297, 21.2), 6.68*lb, .15, 'C', 'kg/s')
    print(f"  A-7 pump flows of 205 and 150 lb/s and 6.68 lb/s of peroxide at 78,000 lbf: sea-level I {78000/361.68:.1f} s")
    P1 = 914*60.2e6/(1141*.67)+336*50.6e6/(810*.74); Pt = 930*tw(.79, 1100, 772, 1.313, 1.94)
    check('PRP-V6', 'RD-180 turbine power / pump power', Pt/P1, 1, .10, 'U')
    print('Decomposed hydrogen peroxide: turbine gas, turbine flow of the Redstone A-7 at its published 758 hp (efficiency 0.37, pressure ratio 18), and monopropellant thruster')
    gp = Gas(['H', 'O'])
    for c_ in (.76, .90, .98):                            # with the heat of mixing peroxide and water, cal/g of solution [52]
        h0 = c_*REAC['H2O2'][1]+(1-c_)*REAC['H2O'][1]-MIXED(c_); n_, Tc, cpm, gm = decomposed(gp, c_, h0)
        nt = n_.sum(); s0 = R*(n_*(gp.th(np.array([Tc]))[2]-np.log(n_/nt))).sum(1)-nt*R*np.log(10.)
        i_ = frozen_nozzle(gp, n_, np.array([h0]), s0, np.array([Tc]), np.array([10.]), np.array([50.]))['ivac_fr'][0]; w = tw(.37, cpm, Tc, gm, 18.)
        print(f"  {100*c_:.0f}%: {Tc:.0f} K, cp {cpm:.0f} J/kg/K, gamma {gm:.3f}, turbine work {w/1e3:.0f} kJ/kg, A-7 turbine flow {758*hp/w:.2f} kg/s = {100*758*hp/w/(355*lb):.1f}% of engine flow; thruster at eps 50: ideal {i_:.1f} s, x0.93 {.93*i_:.1f} s")
    file_checks(gp)
    a7 = res['Redstone A-7']; pe = a7['pe']*1e5; q_ = .5*1.2*pe*a7['Me']**2; b_ = np.sqrt(a7['Me']**2-1)
    print(f"  A-7 jet at the exit: {pe/1e5:.2f} bar, Mach {a7['Me']:.2f}, dynamic pressure {q_/1e3:.0f} kPa; four 0.03 m2 vanes: side force of a pair at 10 deg {2*.03*q_*4/b_*np.radians(10)/1e3:.1f} kN ({100*2*.03*q_*4/b_*np.radians(10)/369e3:.1f}% of thrust), drag at zero angle {100*4*.03*q_*.05/369e3:.1f}%, pair at 10 deg adds {100*2*.03*q_*4/b_*np.radians(10)**2/369e3:.1f}%")
    print('Turbine gas from the check solver, frozen heat capacity')
    for n, f, o, mr, P in (('LOX/LH2', LOXH, 'LOX', .94, 100.), ('LOX/RP-1 oxygen-rich', LOXRP, 'LOX', 55., 300.), ('NTO/UDMH oxidizer-rich', {'UDMH': 1}, 'NTO', 32., 250.), ('NTO/MMH fuel-rich', {'MMH': 1}, 'NTO', .1, 100.)):
        b, h = mix(f, o, mr); g = Gas(['H', 'O'] if f is LOXH else ['H', 'O', 'C'] if o == 'LOX' else ['H', 'O', 'C', 'N']); q = g.eq('H', b[:, g.idx], np.array([P]), h, T0=1200.)
        print(f"  {n}, MR {mr}: T {q['T'][0]:.0f} K, cp {q['cpf'][0]:.0f} J/kg/K, gamma {q['cpf'][0]/(q['cpf'][0]-R/q['M'][0]):.3f}")
    bT = lambda f, mr: (lambda b, h, g: g.eq('H', b[:, g.idx], np.array([300.]), h, T0=1000.)['T'][0])(*mix(f, 'LOX', mr), Gas(['H', 'O'] if f is LOXH else ['H', 'O', 'C']))
    MRB = {'RP': {700: 53., 800: 47., 900: 42.}, 'H2': {800: .81, 900: .92, 1000: 1.03}, 'CO': {700: 60., 750: 56., 800: 53.}, 'CF': {700: .165, 850: .245, 950: .30}}
    for k_, f in (('RP', LOXRP), ('H2', LOXH), ('CO', CH4), ('CF', CH4)):
        print(f"  burner mixture ratio and equilibrium temperature at 300 bar, {k_}: "+', '.join(f"{m_:g} gives {bT(f, m_):.0f} K" for m_ in MRB[k_].values()))
    print('Power-balance ceiling on chamber pressure, bar')
    v = lambda x, rho, e, k1, k0: (x/(rho*e), k1, k0)     # specific pump work per Pa: p_discharge = pc*(k1*pi + k0)
    for T in (700, 800, 900):
        mr = 2.72; xo, xf = mr/(1+mr), 1/(1+mr); mp = MRB['RP'][T]
        c = [dict(x=xo*(1+1/mp), et=.79, cp=1100, T=T, g=1.31, pumps=[v(xo, 1141, .72, 1.25, 0), v(xf-xo/mp, 810, .74, 0, 1.55), v(xo/mp, 810, .7, 1.35, 0)])]
        print(f"  oxidizer-rich staged LOX/RP-1, T {T} K: {staged_pcmax(c, mr):.0f}")
    for T in (800, 900, 1000):
        mr = 6.; xo, xf = mr/(1+mr), 1/(1+mr); mp = MRB['H2'][T]
        c = [dict(x=xf*(1+mp), et=.79, cp=8000, T=T, g=1.363, pumps=[v(xf, 75, .76, 1.45, 0), v(xo, 1141, .72, 0, 1.45), v(xf*mp, 1141, .75, 1.45, 0)])]
        print(f"  fuel-rich staged LOX/LH2, T {T} K: {staged_pcmax(c, mr):.0f}")
    for To, Tf in ((700, 700), (750, 850), (800, 950)):
        mr = 3.6; xo, xf = mr/(1+mr), 1/(1+mr); mo, m_f = MRB['CO'][To], MRB['CF'][Tf]
        ff = (xf-xo/mo)/(1-m_f/mo); fo = xf-ff       # fuel to the fuel-rich / oxidizer-rich burner
        of = ff*m_f; oo = xo-of
        c = [dict(x=oo+fo, et=.78, cp=1100, T=To, g=1.31, pumps=[v(oo, 1141, .74, 1.25, 0), v(of, 1141, .74, 1.3, 0)]),
             dict(x=ff+of, et=.76, cp=3450, T=Tf, g=1.16, pumps=[v(ff, 430, .72, 1.45, 0), v(fo, 430, .72, 1.45, 0)])]
        print(f"  full flow LOX/CH4, T {To}/{Tf} K: {staged_pcmax(c, mr):.0f}")
    print('Gas-generator engine Isp against chamber pressure (LOX/RP-1, eps set for pe = 0.6 bar), and electric pump mass')
    for pc in (50, 75, 100, 125, 150, 200):
        ep = 16.
        for k in range(6):
            r = rocket(LOXRP, 'LOX', 2.35, pc, ep); ep = ep*(r['pepc'][0]*pc/.6)**.85
        ch = chamber(LOXRP, 'LOX', 2.35, pc, ep, 1e6, 'HC', .975, .1, tab=TAB['LOX/RP-1']); x, Iex = gg_fraction(pc, 2.35, dO, dR, RG)
        wp = (2.35*(1.35*pc*1e5-3e5)/(dO*.70)+(1.5*pc*1e5-3e5)/(dR*.65))/3.35; tb = 180.
        mb = wp/.90*tb/(200*3600*.8)     # kg battery per kg/s of flow
        print(f"  pc {pc:3d} bar eps {ep:5.1f} GG {100*x:.2f}% Isp engine {(1-x)*ch['Iv']+x*Iex:.1f} s sea level {(1-x)*ch['Iv']+x*Iex-(1-x)*PA*ch['Ae']*ch['Iv']/1e6:.1f} s | electric: {wp/1e3:.1f} kJ/kg pumped, battery {100*mb/tb:.2f}% of propellant mass burned in 180 s")

    head('PRP-V7 heat flux')
    ra = chamber(LOXH, 'LOX', 5.0, 32.75, 61, 73.4e3, 'H2', .986); q, Q = heat(ra, 4., 1.0, 650, 61); mf = ra['mdot']/6; dh_ = 2.997e6
    KQ = 1.30; print(f"  RL10A-3-3A, plain Bartz: throat {q/1e6:.1f} MW/m2, wall heat {Q/1e6:.2f} MW, fuel {mf:.2f} kg/s, enthalpy rise {Q/mf/1e6:.2f} MJ/kg; heating 30 K, 75 bar to 215 K, 55 bar takes {dh_/1e6:.2f}; ratio {dh_*mf/Q:.2f}")
    check('PRP-V7', 'RL10A-3-3A jacket heating, factor 1.30', KQ*Q/mf/1e6, dh_/1e6, .10, 'C', 'MJ/kg', True)
    q, Q = heat(res['RS-25'], 2.96, .9, 850, 69); print(f"  RS-25 plain Bartz throat {q/1e6:.0f} MW/m2; with factor {KQ*q/1e6:.0f}; wall heat {KQ*Q/1e6:.0f} MW")
    check('PRP-V7', 'RS-25 throat heat flux, factor 1.30', KQ*q/1e6, 163, .20, 'U', 'MW/m2')
    q, Q = heat(res['F-1'], 1.28, 1.2, 900, 10); print(f"  F-1 plain Bartz throat {q/1e6:.0f} MW/m2, with soot factor 0.6 {.6*q/1e6:.0f}")
    for F in (50e3, 100e3, 200e3, 400e3, 800e3):
        c_ = chamber(LOXH, 'LOX', 5.8, 60, 100, F, 'H2', .986); q, Q = heat(c_, 3.5, 1.0, 700, 30, KQ); mf = c_['mdot']/6.8; dT = Q/mf/14500
        w = tw(.75, 14500, 30+dT, 1.4, 1.6); wp = (5.8*(1.35*6e6)/(1141*.7)+(1.5+1.2*.6)*6e6/(71*.68))
        print(f"  expander scaling: F {F/1e3:.0f} kN, wall heat {Q/mf/1e6:.2f} MJ/kg fuel, turbine inlet about {30+dT:.0f} K, turbine {w/1e3:.0f} kJ/kg against pumps {wp/1e3:.0f} kJ/kg fuel at 60 bar, ratio {w/wp:.2f}")

    head('Engine mass regression (fit) and leave-one-out error')
    # name, vacuum thrust N, eps, pc bar, staged combustion, light-design flag, mass kg
    MS = [('F-1', 7.77e6, 16, 67.7, 0, 0, 8444), ('H-1', 1.02e6, 8, 48.6, 0, 0, 990), ('Merlin 1D', .981e6, 16, 97, 0, 1, 470), ('RD-180', 4.15e6, 36.87, 267, 1, 0, 5480),
          ('NK-33', 1.687e6, 27.7, 145.7, 1, 1, 1240), ('RD-253', 1.63e6, 26.2, 147, 1, 1, 1080), ('Raptor 2', 2.53e6, 34.34, 300, 1, 1, 1630), ('J-2', 1.033e6, 27.5, 52.6, 0, 0, 1788),
          ('RS-25', 2.279e6, 69, 206.4, 1, 0, 3177), ('RL10A-3-3A', 73.4e3, 61, 32.8, 0, 0, 141), ('RL10B-2', 110.1e3, 280, 43.6, 0, 0, 301), ('Vinci', 180e3, 240, 60, 0, 0, 550), ('HM7B', 62.2e3, 83.1, 37, 0, 0, 165),
          ('Vulcain 1', 1.14e6, 45.1, 100, 0, 0, 1300), ('Vulcain 2', 1.359e6, 58.2, 117.3, 0, 0, 1800), ('RD-0120', 1.9613e6, 85.7, 219, 1, 0, 3450), ('LE-7', 1.078e6, 52, 127, 1, 0, 1714), ('LE-7A', 1.098e6, 51.9, 120, 1, 0, 1800)]
    Y = np.log([m[6] for m in MS])
    for nm, X in (('thrust, area ratio, light', [[1, np.log(m[1]/1e6), np.log(m[2]/30), m[5]] for m in MS]), ('the same with chamber pressure and staged combustion', [[1, np.log(m[1]/1e6), np.log(m[2]/30), m[5], np.log(m[3]/100), m[4]] for m in MS])):
        X = np.array(X); co = np.linalg.lstsq(X, Y, rcond=None)[0]; loo = []
        for i in range(len(MS)):
            k = np.arange(len(MS)) != i; c_ = np.linalg.lstsq(X[k], Y[k], rcond=None)[0]; loo.append(np.exp(X[i]@c_-Y[i])-1)
        print(f"  {nm}: m = {np.exp(co[0]):.0f} kg * (F/1 MN)^{co[1]:.3f} * (eps/30)^{co[2]:.3f} * {np.exp(co[3]):.3f}^light"+(f" * (pc/100 bar)^{co[4]:.3f} * {np.exp(co[5]):.3f}^staged" if len(co) > 4 else '')+f"; leave-one-out rms {100*np.sqrt(np.mean(np.square(loo))):.0f}%, worst {100*max(loo, key=abs):+.0f}%")
        print('    '+', '.join(f"{m[0]} {100*l:+.0f}%" for m, l in zip(MS, loo)))
    print(f"  Redstone A-7 (1479 lb) against the formula: factor {1479*lb/np.exp(co@[1, np.log(.4162), np.log(3.61/30), 0, np.log(.2193), 0]):.2f}; lunar descent engine (394 lb) {394*lb/np.exp(co@[1, np.log(.045), np.log(47.5/30), 0, np.log(.076), 0]):.2f}")

    head('PRP-V8 engine transient: start sequences and step-size convergence')
    for nm, (tm, t0, tr, ps_, td, tau) in SEQ.items():
        sch = lambda t: (min(1., max(0., t/tm)), min(1., max(0., (t-t0)/tr))); o_ = {}
        for dt in (.01, .001):
            t, m = engine_run(sch, 12., dt, tau, start=(ps_, td), mmin=.05); o_[dt] = (t[np.argmax(m > .9)], m[-1], m.sum()*dt)
        t, m = engine_run(stopping(nm), 4., .001, tau, y0=1.); stop = m.sum()*.001
        dry = engine_run(sch, 12., .01, tau, mmin=.05)[1][-1]; tall = engine_run(sch, 12., .01, tau, mmin=.05, pin_now=.06)[1][-1]; print(f"  {nm}: thrust after 12 s without the starter {dry:.2f}, and with 6% of rated pc at the inlet {tall:.2f}")
        print(f"  {nm}: time to 90% {o_[.01][0]:.2f} s, steady {o_[.01][1]:.4f}, shutdown impulse {stop:.3f} s")
        check('PRP-V8', f'12 s impulse, 10 ms vs 1 ms, {nm}'[:46], o_[.01][2], o_[.001][2], .005, 'A')
    for ut in (.7, .5, .3):
        t, m = engine_run(lambda t: (1., 1. if t < 2 else ut), 12., .01, .35, y0=1.); print(f"  turbine valve 100->{100*ut:.0f}%: steady flow {m[-1]:.3f}, 63% of the change in {t[np.argmax(m < 1-.63*(1-m[-1]))]-2:.2f} s")
    for tau in (.35, .4, .6, .9):
        r_ = []
        for a_, b_ in ((1., .6), (.6, 1.), (1., .4)):
            st, over = throttle_step(tau, a_, b_); r_.append(f"{100*a_:.0f}->{100*b_:.0f}% settles to 5% of the step in {st:.1f} s, overshoot {100*over:.0f}%")
        print(f"  throttle controller, spool time {tau} s: "+'; '.join(r_))
    t, m = engine_run(lambda t: (1., 1.), 12., .01, .35, y0=1., pin_now=.08); print(f"  inlet pressure up by 5% of rated pc: flow {m[-1]:.4f}")

    head('PRP-V16 RL10A-3-3A: start and shutdown')
    tm, t0, tr, ps_, td, tau = SEQ['expander']; T_ = np.arange(0, 4.0005, .01); runs = {}
    t, m = engine_run(lambda t: (min(1., t/tm), min(1., max(0., (t-t0)/tr))), 4., .001, tau, start=(ps_, td), mmin=.05); m = np.interp(T_-.3, t, m, left=0.)      # first thrust .3 s after the command
    for w in orbit_rows('rl10_transients.csv'): runs.setdefault(w['run'], []).append((w['time_s'], w['chamber_pressure_kPa']))
    for nm, pts in runs.items():
        q, p = np.array(pts).T; p = p/p[-1] if nm[:5] == 'start' else p/p[0]
        if nm[:5] == 'start':
            seen = np.interp(T_, q, p); t90 = [T_[np.argmax(v > .9)] for v in (m, seen)]; end = q[-1]; imp = [np.trapezoid(v[T_ <= end+1e-9], T_[T_ <= end+1e-9]) for v in (m, seen)]; fit = nm != 'start / in space / again'      # all six curves were in view when the times were chosen
            print(f"  {nm}: 42% of the pressure after {T_[np.argmax(m > .42)]:.2f} s, measured {T_[np.argmax(seen > .42)]:.2f}; impulse to {end:.0f} s {imp[0]:.2f}, measured {imp[1]:.2f} s of full thrust")
            check('PRP-V16', f'{nm}, time to 90%', *t90, .10, 'C', 's', fit=fit); check('PRP-V16', f'{nm}, impulse', *imp, .10, 'C', 's', fit=fit)
        else:
            t, g_ = engine_run(stopping('expander'), 2., .001, tau, y0=1.); check('PRP-V16', f'{nm}, impulse after cutoff', g_.sum()*.001, np.trapezoid(p, q), .10, 'C', 's', fit=True)
            print(f"  {nm}: half the pressure after {t[np.argmax(g_ < .5)]:.3f} s, measured {np.interp(-.5, -p, q):.3f}; 10% after {t[np.argmax(g_ < .1)]:.3f} s, measured {np.interp(-.1, -p, q):.3f}")

    nine = orbit_rows('rl10_start_times.csv'); t42 = T_[np.argmax(m > .42)]; seen = np.array([w['measured_s'] for w in nine])
    check('PRP-V16', 'nine starts, mean time to 42%', t42, seen.mean(), .10, 'C', 's', fit=True)
    print('  each of them: '+', '.join(f"{w['start']} {100*(t42/w['measured_s']-1):+.0f}%" for w in nine))

    head('PRP-V15 chug limit against the RocketIsp curve fit; acoustics; pump suction')
    for z in (.5, 1., 2., 4.):
        need, fr = chug_need(z); y_ = 1/z; ref_ = 1/(1/(.4961+.4031/y_)+1/(.25+.009649*y_)/y_)
        check('PRP-V15', f'chug limit dP/pc at theta/tau {z}', need, ref_, .15, 'C'); print(f"  frequency*tau {fr:.3f}")
    haz = lambda S: .05/(1+np.exp(np.clip((S-.6)/.04, -50, 50))**-1)
    f1 = .5861*1150./1.0; print(f"  F-1 injectors [Oefelein and Yang], first tangential mode {f1:.0f} Hz by the formula")
    for nm, d_, V_, kd, seen in (('early, no baffles', 3.66, 46.2, 1, 'spontaneous instability; 20 of 44 early tests unstable'), ('early, baffles', 4.04, 46.2, 2, 'same'),
                                 ('preliminary flight rating, baffles', 5.79, 23.2, 2, 'none in 11,040 s'), ('flight, baffles', 7.14, 17.1, 2, 'none; damps a bomb')):
        S = .1*V_/(d_*1e-3)/f1/kd; print(f"    {nm}: fuel orifice {d_} mm at {V_} m/s, index {S:.2f}, hazard {haz(S):.1e} per s, expected in 11,040 s {11040*haz(S):.2g}, chance in 12 s {100*(1-np.exp(-12*haz(S))):.1f}%, in 150 s {100*(1-np.exp(-150*haz(S))):.3f}%; seen: {seen}")
    for S in (.3, .4, .5, .6, .8): print(f"  index {S:.2f}: hazard {haz(S):.1e} per s, chance in 150 s {100*(1-np.exp(-150*haz(S))):.2f}%, after two test series {100*(1-np.exp(-1.5*haz(S))):.3f}%")
    print('  suction specific speed (rpm, gpm, ft) from NASA SP-8107 table II, at the inlet head the engine accepts / at 2% head loss')
    for n, N, Q, h1, h2 in (('A-7 oxygen', 4718, 1290, 18, 11), ('A-7 alcohol', 4718, 1190, 40, 35), ('MB-3 oxygen', 6303, 2870, 55, 0), ('MA-5 booster oxygen', 6314, 2862, 40, 0), ('H-1 oxygen', 6680, 3410, 35, 25), ('H-1 RP-1', 6680, 2130, 35, 28),
                            ('F-1 oxygen', 5488, 25200, 65, 60), ('F-1 RP-1', 5488, 15250, 70, 55), ('LR87 N2O4', 8382, 2700, 44, 0), ('LR87 Aerozine-50', 9209, 2180, 43, 0), ('J-2 oxygen', 8753, 2920, 25, 18), ('J-2 hydrogen', 27130, 8530, 130, 75)):
        print(f"    {n}: {N*np.sqrt(Q)/h1**.75:.0f}"+(f" / {N*np.sqrt(Q)/h2**.75:.0f}, head ratio {h1/h2:.2f}" if h2 else ''))
    for n, N, Q, S, rho, pv in (('F-1 oxygen', 5490, 1800/1141., 40000, 1141, 103), ('F-1 oxygen', 5490, 1800/1141., 25000, 1141, 103), ('worked engine, oxygen at 10,000 rpm', 10000, 44.9*1.3/2.3/1141, 28000, 1141, 101), ('worked engine, alcohol at 10,000 rpm', 10000, 44.9/2.3/856, 11000, 856, 5.4)):
        H = (N*2*np.pi/60*np.sqrt(Q)/(S/2733))**(4/3); print(f"  {n}, S {S}: {H:.0f} J/kg = {H*rho/1e3:.0f} kPa above vapor pressure, {H*rho/1e3+pv:.0f} kPa at the inlet")
    print('  vapor pressure curves of PRP-M17 against CoolProp 8.1.0, 1 atm at Tb: '+', '.join(f"{n} {t:g} K {101325*np.exp(np.dot(c, [(1-tb/t)**k for k in (1, 2, 3)]))/p_-1:+.1%}" for n, tb, c, pts in (('oxygen', 90.188, (9.445, -.637, .226), ((66, 2881.9), (80, 30123), (100, 2.54e5), (120, 1.0223e6))),) for t, p_ in pts))

    head('PRP-V9 solid motor')
    rho_, n_ = 1757., .35; r625 = .368*.0254; a_ = r625/(625*psi)**n_; cs = 1541.
    Dth = 53.86*.0254; web = 40.7*.0254; mp = 501700.; er = .2e-3; Ab = mp/rho_/web; tw_ = 111.3
    for k in range(20):
        At = np.pi/4*(Dth+2*er*tw_/2)**2; p_ = (rho_*a_*Ab*cs/At)**(1/(1-n_)); tw_ = web/(a_*p_**n_)
    print(f"  mean burning area {Ab:.0f} m2 from the grain volume and web, mean throat {np.sqrt(4*At/np.pi):.3f} m with 0.2 mm/s erosion")
    check('PRP-V9', 'Shuttle motor mean chamber pressure', p_/psi, 660.8, .10, 'C', 'psia'); check('PRP-V9', 'Shuttle motor web time', tw_, 111.3, .05, 'C', 's')
    gm = 1.14; M = float(mach(np.array([7.72]), gm, np.array([True]))[0]); pr = (1+(gm-1)/2*M*M)**(-gm/(gm-1))
    cf = np.sqrt(2*gm*gm/(gm-1)*(2/(gm+1))**((gm+1)/(gm-1))*(1-pr**((gm-1)/gm)))+pr*7.72; print(f"  vacuum thrust coefficient, gamma 1.14, eps 7.72: {cf:.4f}")
    check('PRP-V9', 'Shuttle motor vacuum Isp, c* x C_F x 0.96', cs*cf*.96/g0, 267.1, .025, 'C', 's')
    print(f"  thrust difference between paired motors for a 0.5% burn-rate spread per motor: {100*np.sqrt(2)*.005/(1-n_):.2f}% (one standard deviation); RSRM-9 pair 30.6 of about 2,900 klbf = {100*30.6/2900:.2f}%")
    T, P, m1, m0 = bates(1.0, .4, 1.6, 4, .075, rho_, a_, n_, cs, .02); check('PRP-V10', 'BATES mass balance, 20 ms step', m1, m0, .005, 'A', 'kg')
    print(f"  BATES example: burn {T[-1]:.1f} s, start {P[0]/1e6:.2f} MPa, peak {P.max()/1e6:.2f} MPa, end {P[-1]/1e6:.2f} MPa")
    piK = .0020; print(f"  temperature sensitivity 0.20%/K: +20 K gives pressure x{np.exp(piK*20):.3f}, burn time x{1/np.exp(piK*20*(1)):.3f}")

    head('PRP-V11 small thrusters')
    for n, W, gm in (('N2', 28.013e-3, 1.4), ('He', 4.0026e-3, 1.667), ('Xe', 131.29e-3, 1.667), ('CO2', 44.01e-3, 1.29), ('isobutane', 58.12e-3, 1.10)):
        G = np.sqrt(gm)*(2/(gm+1))**((gm+1)/(2*(gm-1))); cs_ = np.sqrt(R/W*293.15)/G; M = float(mach(np.array([50.]), gm, np.array([True]))[0])
        pr = (1+(gm-1)/2*M*M)**(-gm/(gm-1)); cf = np.sqrt(2*gm*gm/(gm-1)*(2/(gm+1))**((gm+1)/(gm-1))*(1-pr**((gm-1)/gm)))+pr*50
        print(f"  {n}: c* {cs_:.0f} m/s, ideal vacuum Isp {cs_*cf/g0:.1f} s, delivered at 0.92: {.92*cs_*cf/g0:.1f} s")
        if n == 'N2': check('PRP-V11', 'nitrogen cold gas Isp', .92*cs_*cf/g0, 73, .05, 'U', 's')
    gh = Gas(['H', 'N'])
    for X in (.3, .4, .5, .6):
        nm = {'NH3': 4/3*(1-X), 'N2': 1/3+2/3*X, 'H2': 2*X}; W = mm((4, 0, 0, 2)); nj = np.array([[nm.get(k, 1e-30)/W for k in gh.names]])
        h0 = np.array([REAC['N2H4'][1]]); Tc = 1000.
        for k in range(30):
            cp, h, S0 = gh.th(np.array([Tc])); Tc = Tc-(R*Tc*(nj*h).sum()-h0[0])/(R*(nj*cp).sum())
        cp, h, S0 = gh.th(np.array([Tc])); nt = nj.sum(); s0 = R*(nj*(S0-np.log(nj/nt))).sum(1)-nt*R*np.log(10.)
        o_ = frozen_nozzle(gh, nj, h0, s0, np.array([Tc]), np.array([10.]), np.array([50.])); print(f"  hydrazine, ammonia dissociation {X}: T {Tc:.0f} K, ideal vacuum Isp {o_['ivac_fr'][0]:.1f} s, x0.93 {.93*o_['ivac_fr'][0]:.1f} s")
        if X == .5: check('PRP-V11', 'hydrazine monopropellant Isp', .93*o_['ivac_fr'][0], 229, .05, 'U', 's')

    head('PRP-V12 tanks')
    t_ = Tank(100., 10., O2, .97*100*1141., 66., 3e5); u_, e_ = t_.live(150., .02, (0., 0., 0., 0.), 3e5, 700., 300.)
    check('PRP-V12', 'adiabatic helium expulsion against pV/RT', u_, 3e5*700.*150/1141/(RHE*300.), .003, 'A', 'kg')
    ideal_ = lambda Tg: 3e5*700.*150/1141/(RHE*Tg)
    for Tg in (300., 500.):
        o_ = {}
        for dt in (.02, .002):
            t_ = Tank(100., 10., O2, .97*100*1141., 90.19, 3e5); u_, e_ = t_.live(150., dt, THRUST, 3e5, 700., Tg); o_[dt] = (t_, u_, e_)
        t_, u_, e_ = o_[.02]; Tu, Vu, p, pv = t_.look(t_.y)
        print(f"  LOX tank 100 m3, 700 kg/s for 150 s, helium at {Tg:.0f} K: helium {u_:.1f} kg = {u_/ideal_(Tg):.2f} x ideal, gas {Tu:.0f} K, {p/1e5:.3f} bar, vapor {t_.y[1]:.0f} kg, layer {t_.y[3]-t_.y[5]:.2f} K above the bulk")
        check('PRP-V12', f'three-zone expulsion, helium, 20 ms vs 2 ms, {Tg:.0f} K', u_, o_[.002][1], .005, 'A', 'kg')
        check('PRP-V12', f'  energy balance, share of surface heat, {Tg:.0f} K', e_, 0, 1e-6, 'A'); check('PRP-V12', f'  mass balance of liquid and vapor, {Tg:.0f} K', t_.y[1]+t_.y[4]+t_.ms, (m0_ := .97*100*1141.+O2['psat'](90.19)*3./(O2['Z']*O2['Rv']*90.19))-105000., 1e-6, 'A', 'kg')
        if Tg == 300.: end = t_
    # the same tank left to coast, from hot gas to near equilibrium
    import copy
    for nm, Qu, Ql in (('no heat', 0., 0.), ('1.3 kW', 300., 1000.)):
        a_ = copy.deepcopy(end); b_ = copy.deepcopy(end); a_.live(3600., .02, FREE, Qu=Qu, Ql=Ql); _, _, n1 = b_.coast(3600., FREE, Qu, Ql); pa_, pb_ = a_.look(a_.y), b_.look(b_.y)
        check('PRP-V21', f'pressure after 1 h, Coast vs Live, {nm}'[:50], pb_[2]/1e5, pa_[2]/1e5, .001, 'A', 'bar'); check('PRP-V21', '  gas temperature', pb_[0], pa_[0], 5., 'A', 'K', absolute=True); check('PRP-V21', '  vapor mass', b_.y[1], a_.y[1], .001, 'A', 'kg')
        c_ = copy.deepcopy(end); d_ = copy.deepcopy(end); _, _, n2 = c_.coast(86400., FREE, Qu, Ql); r_ = solve_ivp(lambda t, y: d_.rate(y, FREE, Qu=Qu, Ql=Ql), (0, 86400.), d_.y, method='LSODA', rtol=1e-9, atol=1e-9); pc_, pd_ = c_.look(c_.y), d_.look(r_.y[:, -1])
        check('PRP-V21', '  pressure after 24 h, Coast vs converged'[:50], pc_[2]/1e5, pd_[2]/1e5, .001, 'A', 'bar')
        print(f"    start {end.look(end.y)[2]/1e5:.2f} bar, gas {end.look(end.y)[0]:.0f} K; 1 h {pb_[2]/1e5:.2f} bar, {pb_[0]:.0f} K; 24 h {pc_[2]/1e5:.2f} bar, {pc_[0]:.0f} K; Coast steps {n1} and {n2}")
    r_ = {}
    for pv in (3.2e5,):
        c_ = copy.deepcopy(end); _, v1, n1 = c_.coast(5*86400., FREE, 300., 1000., pvent=pv); d_ = copy.deepcopy(end); d_.y = d_.y.copy(); sv = 0.
        y0 = np.append(d_.y, 0.)
        def fv(t, y):
            Tu, Vu, p, pp = d_.look(y[:6]); k = d_.rate(y[:6], FREE, Qu=300., Ql=1000.); M = y[0]+y[1]; cp = (y[0]*CPHE+y[1]*O2['cpv'])/M; Rm = (y[0]*RHE+y[1]*O2['Z']*O2['Rv'])/M
            mv_ = max(0., p-pv)*Vu/(Rm*Tu*100.); k[0] -= mv_*y[0]/M; k[1] -= mv_*y[1]/M; k[2] -= mv_*cp*Tu; return np.append(k, mv_)
        r_ = solve_ivp(fv, (0, 5*86400.), y0, method='LSODA', rtol=1e-8, atol=1e-8)
        check('PRP-V21', 'gas vented in 5 days at 3.2 bar, Coast vs converged', v1, r_.y[6, -1], .001, 'A', 'kg')
    # stratified and well mixed hydrogen
    for fill, c_, nm in ((.9, FREE, 'free fall'), (.9, (30., 500., 500., 0.), 'mixer on'), (.25, FREE, 'free fall')):
        t_ = Tank(100., 10., H2, fill*100*70.8, 20.36, 1.0e5); p0_ = t_.look(t_.y)[2]; a_ = t_.coast(60*86400., c_, 20., 180., pstop=1.72e5); print(f"  LH2 tank 100 m3, fill {fill}, 200 W, {nm}: {p0_/1e5:.2f} to 1.72 bar in {a_[0]/86400:.2f} days, layer {t_.y[3]-t_.y[5]:.2f} K above the bulk, {a_[2]} steps")
    head('PRP-V18 closed hydrogen tank at rest, NASA 1991 and 1992')
    def oblate(a, b, f):
        """Ellipsoid with two half axes a and an upright one b, share f of it liquid: free surface, and the share of the wall that is wet."""
        s = [x.real for x in np.roots((-2, 3, 0, -f)) if abs(x.imag) < 1e-9 and -1e-9 <= x.real <= 1+1e-9][0]; z = np.linspace(-1, 1, 20001); w = np.sqrt((1-z*z)*b*b+a*a*z*z)
        return np.pi*a*a*(1-(2*s-1)**2), np.trapezoid(np.where(z <= 2*s-1, w, 0), z)/np.trapezoid(w, z)

    def closed(q, fill, p0):
        A, wet = oblate(1.1, 1.1/1.2, fill/100); return Tank(4.89, A, H2, fill/100*4.89*70.6, H2['Tsat'](p0), p0), dict(Qu=(1-wet)*q*14., Ql=wet*q*14.)
    for w in orbit_rows('hydrogen_tank_rates.csv'):
        q, fill, a_, b_ = (w[k] for k in ('heat_W_m2', 'liquid_percent', 'from_kPa', 'to_kPa')); r_ = []
        for c_ in (REST, THRUST):
            t_, Q_ = closed(q, fill, 103.4e3); t_.coast(1e7, c_, pstop=1e3*a_, **Q_); r_.append((b_-a_)/(t_.coast(1e7, c_, pstop=1e3*b_, **Q_)[0]/3600))
        check('PRP-V18', f'{fill:.0f}% full, {q} W/m2, steady rise', r_[0], w['measured_kPa_h'], .20, 'C', 'kPa/h', fit=True); print(f"    with the coefficients under thrust {r_[1]:.3f} kPa/h, {100*(r_[1]/w['measured_kPa_h']-1):+.0f}%; one temperature for all {100*(w['uniform_kPa_h']/w['measured_kPa_h']-1):+.0f}%")
    seen = {}
    for w in orbit_rows('hydrogen_tank.csv'): seen.setdefault((w['heat_W_m2'], w['liquid_percent']), []).append((w['time_h'], w['pressure_kPa']))
    for (q, fill), pts in seen.items():
        t_, Q_ = closed(q, fill, 1e3*pts[0][1]); t_.coast(3600*pts[-1][0], REST, **Q_); p = t_.look(t_.y)[2]/1e3; print(f"  {fill:.0f}% full, {q} W/m2: after {pts[-1][0]:g} h {p:.1f} kPa, measured {pts[-1][1]:.1f}; the rise is {100*((p-pts[0][1])/(pts[-1][1]-pts[0][1])-1):+.0f}%")
    head('PRP-V22 helium bottle and blowdown')
    for hA, mw, nm in ((0., 0., 'no heat from the wall'), (200., 150., 'wall 150 kg, 200 W/K')):
        u_, m_, T_ = bottle(1.2, 300e5, 293., 20e5, mw, hA=hA); print(f"  bottle 1.2 m3, 300 to 20 bar at 0.4 kg/s, {nm}: {u_:.1f} of {u_+m_:.1f} kg usable ({100*u_/(u_+m_):.0f}%), gas ends at {T_:.0f} K")
        if not hA:
            b_ = BHE; v0 = 1.2/(u_+m_); T1 = 293.*((v0-b_)/(1.2/m_-b_))**(RHE/(CPHE-RHE)); check('PRP-V22', 'adiabatic bottle, final temperature', T_, T1, .001, 'A', 'K')
    m300 = 300e5/(RHE*293.+300e5*BHE); print(f"  helium at 300 bar, 293 K: {m300:.1f} kg/m3, compressibility {300e5/(m300*RHE*293.):.3f}")
    for r_t in (1.4, 1.6):
        g_ = lambda pt: (-1+np.sqrt(1+4*(r_t-1)*pt))/(2*(r_t-1)); print(f"  blowdown, tank at {r_t} x rated chamber pressure at the start: thrust "+', '.join(f"{100*g_(r_t/k):.0f}% at {k}:1" for k in (1, 2, 3, 4)))
    for nm, md, rho_l, ac in (('F-1 oxygen inlet at 3.5 g', 1790., 1141., 34.), ('100 m3 oxygen tank, 700 kg/s at 1 g', 700., 1141., 9.81), ('RL10 hydrogen, 2.8 kg/s at 0.2 g', 2.8, 70.8, 2.)):
        h_ = pull_through(md, rho_l, ac); print(f"  gas pull-through depth, {nm}: {h_:.2f} m")
    # homogeneous self-pressurization of LH2: saturated para-hydrogen, CoolProp 8.1.0 values
    print_tank()

    head('PRP-V13 nuclear thermal')
    gH = Gas(['H']); b1 = np.array([[2/mm((2, 0, 0, 0))]])
    def ntr(T, pc, eps, eff):
        s_ = gH.eq('T', b1, np.array([float(pc)]), np.array([float(T)])); r_ = expand(gH, b1, s_['h'], np.array([float(pc)]), np.array([float(eps)]))
        return r_['ivac'][0]*eff, s_['h'][0]-REAC['LH2'][1], r_
    for n, T, pc, eps, pub, src in (('NRX-A6 equivalent', 2406, 41.5, 100, 869, 'C'), ('NERVA flight design', 2361, 31.0, 100, 825, 'U'), ('Pewee equivalent', 2550, 42.8, 100, 845, 'U')):
        I, dh, r_ = ntr(T, pc, eps, .96); print(f"  {n}: ideal {I/.96:.1f} s, enthalpy added {dh/1e6:.1f} MJ/kg"); check('PRP-V13', f'{n} Isp', I, pub, .05, src, 's')
    I, dh, r_ = ntr(2406, 41.5, 100, .96); check('PRP-V13', 'NRX-A6 power, 32.7 kg/s heated to 2,406 K', 32.7*dh/1e6, 1199, .05, 'C', 'MW')
    I, dh, r_ = ntr(2267, 38.1, 10, .96); check('PRP-V13', 'XE-prime power, 32.8 kg/s heated to 2,267 K', 32.8*dh/1e6, 1137, .05, 'C', 'MW', True); print(f"  XE-prime with the other published flow, 35.8 kg/s: {35.8*dh/1e6:.0f} MW, {100*(35.8*dh/1e6/1137-1):+.1f}%")
    for T in (2200, 2500, 2700, 2900):
        I, dh, r_ = ntr(T, 60, 200, .96); print(f"  design curve: T {T} K, pc 60 bar, eps 200: Isp {I:.0f} s, {dh/1e6:.1f} MJ/kg, thrust per GW {I*g0/dh*1e9/1e3:.0f} kN")
    I, dh, r_ = ntr(1500, 5, 200, .96); dhc = dh; print(f"  cooldown gas at 1500 K: Isp {I:.0f} s, {dh/1e6:.1f} MJ/kg")
    TT = np.array([300., 600., 1000., 1500., 2000., 2350., 2700., 2900.]); HH = np.array([ntr(T, 60, 200, 1.)[1] for T in TT])
    TT = np.append(20., TT); HH = np.append(0., HH); a_, b_ = ntr_start(.01, TT, HH), ntr_start(.001, TT, HH)
    print(f"  start from 0.1% power at 80 K/s: 90% thrust at {a_[np.argmax(a_[:, 4] > .9), 0]:.1f} s, peak power {a_[:, 1].max():.2f}, peak fuel temperature {a_[:, 3].max():.0f} K, state at 60 s: power {a_[-1, 1]:.4f}, gas {a_[-1, 2]:.0f} K")
    check('PRP-V13', 'nuclear start impulse, 10 ms vs 1 ms', a_[:, 4].sum()*.01, b_[:, 4].sum()*.001, .005, 'A')
    dh27 = ntr(2700, 60, 200, .96)[1]; kap = 3.6e-3
    for tr in (600., 1800., 3600.):
        D = decay(tr); pw = lambda t: (DMU*D*np.exp(-DMU*t)).sum(); En = lambda t: (D*(1-np.exp(-DMU*t))).sum(); lo_, hi_ = 1., 1e7
        for k in range(60):
            md = np.sqrt(lo_*hi_); lo_, hi_ = (md, hi_) if pw(md) > 1e-3 else (lo_, md)
        st = kap*(2900-1700); full = kap*(2900-300)
        print(f"  decay heat after {tr:.0f} s at power (document 06 groups): 1 s {100*pw(1.):.2f}%, 10 s {100*pw(10.):.2f}%, 1 h {100*pw(3600.):.3f}%, 1 day {100*pw(86400.):.4f}%; falls to 0.1% after {lo_/60:.0f} min; full-power seconds: {En(lo_):.1f} by then, {En(86400.):.1f} in a day, {En(1e9):.1f} in all; stored in the core {st:.1f} down to 1,700 K, {full:.1f} down to 300 K")
        print(f"    cooldown hydrogen, share of the burn's: {100*(En(lo_)+st)/tr*dh27/dhc:.1f}% if radiators take over at 0.1% of power, {100*(En(86400.)+full)/tr*dh27/dhc:.1f}% if hydrogen carries a full day's heat and the core ends at 300 K")
    wwy = lambda t, tr: .0622*((t+.74)**-.2-(t+tr+.74)**-.2); print(f"  group sum against 0.0622[(t+0.74)^-0.2-(t+tb+0.74)^-0.2] for a 1,800 s burn: "+', '.join(f"{100*((DMU*decay(1800.)*np.exp(-DMU*t)).sum()/wwy(t, 1800.)-1):+.1f}% at {t:g} s" for t in (1., 10., 100., 3600., 86400.)))

    head('PRP-V14 electric thrusters')
    MQ = 131.293*1.66053907e-27/1.602176634e-19; UT = .83
    for n, Ib, Vb, P, Tp, Isp_, mt, ft in (('NEXT', 3.52, 1800, 6900, 236, 4190, 5.76, True), ('NSTAR', 1.76, 1100, 2310, 92, 3280, 2.90, False)):
        T_ = .955*Ib*np.sqrt(2*MQ*Vb); md = Ib*MQ/UT
        check('PRP-V14', f'{n} thrust, full power', T_*1e3, Tp, .03, 'C', 'mN'); check('PRP-V14', f'{n} xenon flow, utilization 0.83', md*1e6, mt, .03, 'C', 'mg/s', ft); check('PRP-V14', f'{n} Isp, model thrust and flow', T_/(md*g0), Isp_, .03, 'C', 's', ft); print(f"    efficiency {T_**2/(2*md*P):.3f}, losses {(P-Ib*Vb)/Ib:.0f} W per A of beam")
    for n, Id, Vd, Tp, Isp_, ft in (('SPT-100B', 4.5, 300., 83, 1600, True), ('SPT-100D', 4.17, 600., 112, 2200, False)):
        T_ = .95*.70*Id*np.sqrt(2*MQ*.90*Vd); md = .70*Id*MQ/.81
        check('PRP-V14', f'{n} thrust', T_*1e3, Tp, .05, 'C', 'mN', ft); check('PRP-V14', f'{n} Isp, model thrust and flow', T_/(md*g0), Isp_, .05, 'C', 's', ft); print(f"    xenon {md*1e6:.2f} mg/s, efficiency {T_**2/(2*md*Id*Vd):.3f}")

    plume_checks(res['Redstone A-7']['Is'], TAB['LOX/ethanol 75%'])
    price_checks()

    ok = [r for r in ROWS if not r[3]]; an = [r for r in ok if r[2] == 'A']; print(f"\n{len(ROWS)} rows: {sum(r[1] for r in ok)} checked pass, {sum(not r[1] for r in ok)} checked miss, {len(ROWS)-len(ok)} fit. Of the checked rows {len(an)} are analytic and {len(ok)-len(an)} compare with published values. {time.time()-t00:.1f} s")
    if '--csv' in sys.argv:
        print('id,quantity,expected,tolerance,unit,source,venue,status')
        for c, k, src, ft, w, ref, tol, u, ab in ROWS:
            print(f'{c},"{w}",{ref:.6g},{tol:g}{"" if ab else " relative"},{u},{dict(C="read", U="memory", A="analytic")[src]},design script,{"fit" if ft else "checked pass" if k else "checked miss"}')


main()
