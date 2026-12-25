"""Check calculations for docs/simulation/02-propulsion.md (prefix PRP).

This is evidence for the design, not game code. It reproduces the worked numbers in the document and runs
the validation cases marked "checked" or "fit". It uses only the standard library, numpy and scipy.

Contents: a chemical-equilibrium solver (Gordon and McBride's method, gas phase, H-O-C-N) with NASA species
fits, the combustion tables and their interpolation, nozzle and loss models, separation, turbopump power
balance, heat flux, engine transients, solid grain ballistics, small thrusters, tanks and gas bottles,
nuclear thermal and electric thrusters.

Run: python check_02_propulsion.py          prints every result
     python check_02_propulsion.py --csv    adds one line per case: id,quantity,expected,tolerance,unit,source,venue,status
"""
import sys
import time
import numpy as np
from scipy.integrate import solve_ivp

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
    k = .02104/np.sqrt(eps) if bell < .6001 else 0.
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
    'gas generator': (.4, .3, .5, .25, 1.0, .35), 'expander': (.5, .2, 2.0, .06, 3.0, .40), 'oxidizer-rich staged': (.5, .5, 1.5, .25, 1.0, .90),
    'fuel-rich staged': (.7, .7, 3.0, .20, 1.5, .90), 'full flow': (.5, .5, 1.5, .25, 1.0, .60)}


# ---------------------------------------------------------------- PRP-M19: nuclear engine start and decay heat
DMU = 10.**-np.arange(10); DGA = .01*np.array([1.39, 1.87, 1.22, .79, .49, .32, .19, .14, .05, .16])     # document 06, THP-M16: 1/s and share of power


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
RHE, CPHE, BHE = 2077.1, 5193., 2.95e-3     # helium: gas constant, heat capacity, co-volume m3/kg (unconfirmed)
O2 = dict(rho=1141., cl=1699., cpv=920., Rv=259.8, Z=.968, hfg=213.05e3, T0=90.19, Tsat=lambda p: 1/(1/90.19-259.8/213053.8*np.log(p/101325)), psat=lambda T: psat_o2(T))
H2 = dict(rho=70.8, cl=9700., cpv=12000., Rv=4124.2, Z=.905, hfg=446.1e3, T0=20.27, Tsat=lambda p: float(np.interp(np.log(p), np.log(PH2[:, 1]), PH2[:, 0])), psat=lambda T: float(np.exp(np.interp(T, PH2[:, 0], np.log(PH2[:, 1])))))
FREE, THRUST = (5., 20., 2., .2), (30., 100., 10., .5)      # surface coefficients h_i, h_s, h_b in W/m2/K and wall-heat share f_s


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
    for nm, f, o, lo, hi, ro, rf in (('LOX/LH2', LOXH, 'LOX', 3., 8., 1141, 70.8), ('LOX/LCH4', CH4, 'LOX', 2., 4.6, 1141, 422), ('LOX/RP-1', LOXRP, 'LOX', 1.8, 3.6, 1141, 810), ('NTO/MMH', {'MMH': 1}, 'NTO', 1.4, 3., 1440, 875), ('NTO/UDMH', {'UDMH': 1}, 'NTO', 1.6, 3.6, 1440, 786), ('NTO/A-50', A50, 'NTO', 1.2, 2.8, 1440, 900), ('LOX/ethanol 75%', *Table.PAIRS['LOX/ethanol 75%'][:2], .8, 2., 1141, 856)):
        mg = np.linspace(lo, hi, 27); r = rocket(f, o, mg, 100., 40.); i = r['ivac'].argmax(); print(f"  {nm}: MR {mg[i]:.1f}, ideal {r['ivac'][i]:.1f} s, c* {r['cstar'][i]:.0f} m/s, Tc {r['c']['T'][i]:.0f} K, bulk density {(1+mg[i])/(mg[i]/ro+1/rf):.0f} kg/m3")

    head('Worked example: LOX/CH4 gas-generator engine, 1 MN vacuum, pc 100 bar, MR 3.3, eps 20')
    ch = chamber(CH4, 'LOX', 3.3, 100, 20, 1e6, 'HC', .975, .1); x, Iex = gg_fraction(100, 3.3, dO, 422, (3450., 900., 1.16), ef=.72)
    Ie = (1-x)*ch['Iv']+x*Iex; md = 1e6/(Ie*g0); k = (1-x)*ch['Iv']/Ie; At = np.pi/4*ch['Dt']**2*k; Dt = np.sqrt(4*At/np.pi); q, Q = heat(ch, 2., 1.0, 850, 20, 1.0)   # k: share of thrust from the main chamber
    print(f"  ideal {ch['I0']:.1f} s; kinetics {ch['kin']:.4f}, boundary layer {ch['bl']:.4f}, divergence {ch['div']:.4f}, c* {ch['cs']:.0f} m/s; chamber {ch['Iv']:.1f} s; GG {100*x:.2f}% at {Iex:.0f} s; engine {Ie:.1f} s vacuum, {Ie-PA*20*At/(md*g0):.1f} s sea level")
    print(f"  throat {Dt:.4f} m, exit {Dt*np.sqrt(20):.3f} m, flow {md:.1f} kg/s, sea-level thrust {1e3-PA*20*At/1e3:.0f} kN, throat heat flux {q/1e6:.0f} MW/m2, wall heat {Q/1e6:.0f} MW, stream MR {ch['mrs'].round(3)}")
    a_ = ch['r']['c']['a'][0]; Dc = Dt*np.sqrt(2.); V = np.sqrt(2*20e5/422); f1 = .5861*a_/Dc
    print(f"  chamber {Dc:.3f} m, sound speed {a_:.0f} m/s, 1T {f1:.0f} Hz, fuel jet {V:.0f} m/s; index with like-on-like elements: 3 mm {.1*V/.003/f1:.2f} plain, {.1*V/.003/f1/3:.2f} with baffles and cavities; 5 mm {.1*V/.005/f1:.2f} plain, {.1*V/.005/f1/3:.2f} with both")
    th_ = 1.0*ch['cs']/(R/ch['r']['c']['M'][0]*ch['r']['c']['T'][0]); lo_, hi_ = .1, 1.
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
    P1 = 24811*gpm*(1600-65)*psi/.746; P2 = 15471*gpm*(1870-45)*psi/.726
    check('PRP-V6', 'F-1 turbopump power', (P1+P2)/1e6, 55000*hp/1e6, .10, 'U', 'MW')
    check('PRP-V6', 'F-1 gas-generator flow', (P1+P2)/tw(.605, 2734, 1063, 1.124, 16.4), 167*lb, .15, 'U', 'kg/s')
    P1 = 8365*gpm*(1225-30)*psi/.73; P2 = 2933*gpm*(1080-39)*psi/.80
    check('PRP-V6', 'J-2 fuel pump power', P1/1e6, 7800*hp/1e6, .10, 'C', 'MW'); check('PRP-V6', 'J-2 oxidizer pump power', P2/1e6, 2200*hp/1e6, .10, 'C', 'MW')
    P1 = 914*60.2e6/(1141*.67)+336*50.6e6/(810*.74); Pt = 930*tw(.79, 1100, 772, 1.313, 1.94)
    check('PRP-V6', 'RD-180 turbine power / pump power', Pt/P1, 1, .10, 'U')
    print('Decomposed hydrogen peroxide: turbine gas, turbine flow of the Redstone A-7 at its published 758 hp (efficiency 0.45, pressure ratio 18), and monopropellant thruster')
    gp = Gas(['H', 'O'])
    for c_ in (.76, .90, .98):
        n_ = np.array([[{'H2O': c_/.0340147+(1-c_)/.0180153, 'O2': .5*c_/.0340147}.get(k, 1e-30) for k in gp.names]]); h0 = c_*REAC['H2O2'][1]+(1-c_)*REAC['H2O'][1]; Tc = 900.
        for k in range(40):
            cp, h, S0 = gp.th(np.array([Tc])); Tc = Tc-(R*Tc*(n_*h).sum()-h0)/(R*(n_*cp).sum())
        cp, h, S0 = gp.th(np.array([Tc])); nt = n_.sum(); cpm = R*(n_*cp).sum(); gm = cpm/(cpm-nt*R); s0 = R*(n_*(S0-np.log(n_/nt))).sum(1)-nt*R*np.log(10.)
        i_ = frozen_nozzle(gp, n_, np.array([h0]), s0, np.array([Tc]), np.array([10.]), np.array([50.]))['ivac_fr'][0]; w = tw(.45, cpm, Tc, gm, 18.)
        print(f"  {100*c_:.0f}%: {Tc:.0f} K, cp {cpm:.0f} J/kg/K, gamma {gm:.3f}, turbine work {w/1e3:.0f} kJ/kg, A-7 turbine flow {758*hp/w:.2f} kg/s = {100*758*hp/w/(355*lb):.1f}% of engine flow; thruster at eps 50: ideal {i_:.1f} s, x0.93 {.93*i_:.1f} s")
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
        off = lambda t: (max(0., 1-max(0., t-.3)/.4) if t < .7 else 0., max(0., 1-t/.25)); t, m = engine_run(off, 4., .01, tau, y0=1.)
        dry = engine_run(sch, 12., .01, tau, mmin=.05)[1][-1]; tall = engine_run(sch, 12., .01, tau, mmin=.05, pin_now=.06)[1][-1]; print(f"  {nm}: thrust after 12 s without the starter {dry:.2f}, and with 6% of rated pc at the inlet {tall:.2f}")
        print(f"  {nm}: time to 90% {o_[.01][0]:.2f} s, steady {o_[.01][1]:.4f}, shutdown impulse {m.sum()*.01:.2f} s of full thrust")
        check('PRP-V8', f'12 s impulse, 10 ms vs 1 ms, {nm}'[:46], o_[.01][2], o_[.001][2], .005, 'A')
    for ut in (.7, .5, .3):
        t, m = engine_run(lambda t: (1., 1. if t < 2 else ut), 12., .01, .35, y0=1.); print(f"  turbine valve 100->{100*ut:.0f}%: steady flow {m[-1]:.3f}, 63% of the change in {t[np.argmax(m < 1-.63*(1-m[-1]))]-2:.2f} s")
    for tau in (.35, .4, .6, .9):
        r_ = []
        for a_, b_ in ((1., .6), (.6, 1.), (1., .4)):
            st, over = throttle_step(tau, a_, b_); r_.append(f"{100*a_:.0f}->{100*b_:.0f}% settles to 5% of the step in {st:.1f} s, overshoot {100*over:.0f}%")
        print(f"  throttle controller, spool time {tau} s: "+'; '.join(r_))
    t, m = engine_run(lambda t: (1., 1.), 12., .01, .35, y0=1., pin_now=.08); print(f"  inlet pressure up by 5% of rated pc: flow {m[-1]:.4f}")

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
    for n, N, Q, S, rho in (('J-2 LOX', 8600, 2933, 25000, 1141), ('J-2 LH2', 27000, 8365, 45000, 71)):
        w_ = N*2*np.pi/60; q_ = Q*gpm; H = (w_*np.sqrt(q_)/(S/2733))**(4/3); print(f"  {n}: suction specific energy needed {H:.0f} J/kg = {H/g0:.1f} m = {H*rho/1e5:.2f} bar above vapor pressure")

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

    ok = [r for r in ROWS if not r[3]]; an = [r for r in ok if r[2] == 'A']; print(f"\n{len(ROWS)} rows: {sum(r[1] for r in ok)} checked pass, {sum(not r[1] for r in ok)} checked miss, {len(ROWS)-len(ok)} fit. Of the checked rows {len(an)} are analytic and {len(ok)-len(an)} compare with published values. {time.time()-t00:.1f} s")
    if '--csv' in sys.argv:
        print('id,quantity,expected,tolerance,unit,source,venue,status')
        for c, k, src, ft, w, ref, tol, u, ab in ROWS:
            print(f'{c},"{w}",{ref:.6g},{tol:g}{"" if ab else " relative"},{u},{dict(C="read", U="memory", A="analytic")[src]},design script,{"fit" if ft else "checked pass" if k else "checked miss"}')


main()
