"""Check calculations for docs/simulation/02-propulsion.md (prefix PRP).

This is evidence for the design, not game code. It reproduces the worked numbers in the document and runs
the validation cases marked "checked". It uses only the standard library, numpy and scipy.

Contents: a chemical-equilibrium solver (Gordon and McBride's method, gas phase, H-O-C-N) with NASA species
fits, nozzle and loss models, separation, turbopump power balance, heat flux, engine transients, solid grain
ballistics, small thrusters, tanks, nuclear thermal and electric thrusters.

Run: python check_02_propulsion.py
"""
import time
import numpy as np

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
'NTO':((0,4,0,2),-190727.2)}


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


def expand(g, b, h0, pc, eps, frozen=False):
    """Infinite-area combustor, isentropic expansion. Shifting equilibrium, optionally also frozen from the chamber."""
    c = g.eq('H', b, pc, h0)
    pr = ((c['gs']+1)/2)**(c['gs']/(c['gs']-1)); t = None
    for k in range(6):
        t = g.eq('S', b, pc/pr, c['s'], T0=c['T']*.95 if t is None else t['T'],
                 n0=c['n'] if t is None else t['n'], it=25 if t is None else 12)
        pr = pc/(t['P']*(1+t['gs']*2*(h0-t['h'])/t['a']**2)/(1+t['gs']))
    u = np.sqrt(2*(h0-t['h'])); G = t['rho']*u; cs = pc*1e5/G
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


def rocket(fuel, ox, mr, pc, eps, frozen=False):
    mr, pc, eps = [np.asarray(x, float).ravel() for x in np.broadcast_arrays(mr, pc, eps)]
    els = [e for i, e in enumerate(EL) if any(REAC[f][0][i] for f in list(fuel)+([ox] if ox else []))]
    g = Gas(els); b, h0 = mix(fuel, ox, mr)
    return expand(g, b[:, g.idx], h0, pc, eps, frozen)


# ---------------------------------------------------------------- reporting
ROWS = []


def check(cid, what, val, ref, tol, src, unit='', note=''):
    """src: C = published value read in a source this session, U = remembered value not confirmed, A = analytic"""
    err = val/ref-1 if ref else val
    ok = abs(err) <= tol
    ROWS.append((cid, ok, src))
    print(f"{cid:8s} {what:46s} {val:12.5g} {ref:12.5g} {unit:7s} {100*err:+8.3f}% tol {100*tol:g}% [{src}] {'PASS' if ok else 'MISS'} {note}")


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


def chamber(fuel, ox, mr, pc, eps, Fv, kin, ecs, film=0., ent=3.):
    """Main chamber alone. Two stream tubes when film > 0. Fv: vacuum thrust, N."""
    if film > 0:
        mf = film/(1+mr); xb = mf*(1+ent); mrc = mr/(1-film)
        mrb = ent*mf*mrc/(1+mrc)/(mf+ent*mf/(1+mrc))
        r = rocket(fuel, ox, np.array([mrc, mrb]), pc, eps, True); w = np.array([1-xb, xb])
    else:
        r = rocket(fuel, ox, mr, pc, eps, True); w = np.array([1.])
    I = (w*r['ivac']).sum(); Ifr = (w*r['ivac_fr']).sum(); cs = (w*r['cstar']).sum()*ecs; Dt = .1
    A, a, b, c = KIN[kin]
    for k in range(8):
        phi = 1/(1+A*pc**a*(Dt/.2)**b*(eps/40)**c)
        e = dict(kin=1-phi*(1-Ifr/I), bl=1-loss_bl(pc, Dt, eps), div=eta_div(eps))
        Iv = I*ecs*e['kin']*e['bl']*e['div']; Dt = np.sqrt(4*Fv*cs/(np.pi*pc*1e5*Iv*g0))
    return dict(I0=I, Iv=Iv, Dt=Dt, cs=cs, eps=eps, pc=pc, mdot=Fv/(Iv*g0), pe=(w*r['pepc']).sum()*pc,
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
def engine_run(sched, t_end, dt, tau, dpr=1.6, a=1.25, pin=.03, start=(0., 0.), y0=0., pin_now=None):
    """Normalized one-shaft engine. sched(t) -> (main valve, turbine valve). Pressures in units of rated pc.
    State y = s^2 (shaft speed squared). Returns t, m = flow = pc ratio."""
    n = int(round(t_end/dt)); y = y0; out = np.zeros(n+1); Kr = dpr+pin-1.; pin_now = pin if pin_now is None else pin_now

    def flow(y, um):
        if um <= 1e-3: return 0.
        A = Kr/um**2+(a-1)*dpr; C = a*dpr*y+pin_now
        return (-1+np.sqrt(1+4*A*C))/(2*A)

    def rate(t, y):
        um, ut = sched(t); m = flow(y, um); s = np.sqrt(max(y, 1e-6)); x = m/s
        e = min(max(2*x-x*x, .30), 1.); Pp = m*(a*y-(a-1)*m*m)/e+.02*y
        Pt = 1.02*ut*m+(start[0] if t < start[1] else 0.)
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


# ---------------------------------------------------------------- PRP-M19: nuclear engine start
def ntr_start(dt, TT, HH, Tr=2700., ramp=80., t_end=60., Mc=3.6e-3, dTf=200.):
    """One delayed-neutron group, prompt jump, fuel and gas temperature. Power in rated units, Mc in J/K per W rated.
    Returns rows of t, power, chamber temperature, fuel temperature, thrust fraction."""
    be, la = .007, .08; T0 = Tr+dTf; dhr = np.interp(Tr, TT, HH); C = P = 1e-3; Tf = 300.; out = []
    fb = lambda Tf, fl: -1e-5*(Tf-T0)+.01*(fl-1)
    dr = -fb(Tf, .1)
    for i in range(int(round(t_end/dt))):
        Tc = min(Tr, 300+ramp*i*dt); fl = .1+.9*(Tc-300)/(Tr-300)
        Pd = fl*np.interp(Tc, TT, HH)/dhr+Mc*(ramp if Tc < Tr else 0.)+Mc*(Tc+dTf*min(1., P)-Tf)/1.
        Pd = min(1.1, max(1e-4, Pd)); want = min(.8*be, max(-5*be, be*(1-C/Pd)))-fb(Tf, fl)
        dr += min(.02*dt, max(-.02*dt, min(.05, max(-.05, want))-dr)); rho = min(.9*be, dr+fb(Tf, fl))
        P = be*C/(be-rho); C *= np.exp(la*dt*rho/(be-rho))
        Tg = max(20., Tf-dTf*min(1.1, P)); Tf += dt*(P-fl*np.interp(Tg, TT, HH)/dhr)/Mc
        out.append((i*dt, P, Tg, Tf, fl*np.sqrt(Tg/Tr)))
    return np.array(out)


# ---------------------------------------------------------------- PRP-M17: tank with pressurant gas
def tank_run(V, ml, Tl, pset, mdot_out, t_end, dt, prop, Tgas, hi, Ai, hw=0., Aw=0., Tw=0.):
    """Oxygen tank expelled under helium. Returns the final state and helium used."""
    rho, cl, cpv, Rv, hfg = prop; Rh, cph = 2077.1, 5193.; Tu = Tl; Vu = V-ml/rho; ps = psat_o2(Tl)
    mv = ps*Vu/(Rv*Tu); mh = (pset-ps)*Vu/(Rh*Tu); mh0 = mh
    n = int(round(t_end/dt))
    for i in range(n):
        p = (mh*Rh+mv*Rv)*Tu/Vu; mdh = min(max((pset-p)*Vu/(Rh*Tgas*.1), 0.), 60.)       # regulator, 0.1 s response, choked limit
        Ts = Tl; q = hi*Ai*(Tu-Ts); me = q/(hfg+cpv*(Tu-Ts)); qw = hw*Aw*(Tw-Tu)                 # heat to the surface evaporates liquid
        dV = mdot_out/rho+me/rho
        ein = mdh*cph*Tgas+qw-q+me*(cpv-Rv)*Ts+me*Rv*Ts-p*dV
        mcv = mh*(cph-Rh)+mv*(cpv-Rv); mh += mdh*dt; mv += me*dt; ml -= (mdot_out+me)*dt; Vu += dV*dt
        Tu = (mcv*Tu+ein*dt)/(mh*(cph-Rh)+mv*(cpv-Rv))
    return dict(Tu=Tu, p=(mh*Rh+mv*Rv)*Tu/Vu, mh=mh-mh0, mv=mv, ml=ml, Vu=Vu)


def psat_o2(T):
    return 101325*np.exp(213053.8/259.8*(1/90.19-1/T))


def main():
    t00 = time.time()
    print("PRP checks. src: C = published value read in a source, U = published value from memory (unconfirmed), A = analytic, F = used for a fit")
    LOXRP, LOXH, CH4 = {'RP1': 1}, {'LH2': 1}, {'LCH4': 1}; A50 = {'UDMH': .5, 'N2H4': .5}

    head('PRP-V1 equilibrium solver against NASA CEA 3.3.4 (shifting, infinite-area)')
    # name, fuel, ox, mr, pc bar, eps, CEA ivac s, CEA c* m/s
    CEA = [('LOX/RP-1', LOXRP, 'LOX', 2.27, 67.7, 16, 334.38, 1807.0), ('LOX/LH2', LOXH, 'LOX', 5.5, 52.6, 27.5, 445.78, 2335.7),
           ('LOX/LH2', LOXH, 'LOX', 6.03, 206.4, 69, 462.76, 2320.8), ('LOX/LH2', LOXH, 'LOX', 5.88, 43.6, 280, 481.21, 2304.6),
           ('LOX/CH4', CH4, 'LOX', 3.6, 300, 34.34, 367.98, 1851.0), ('LOX/RP-1', LOXRP, 'LOX', 2.72, 257, 36.4, 358.42, 1810.0),
           ('NTO/UDMH', {'UDMH': 1}, 'NTO', 2.67, 147, 26.2, 332.85, 1732.8), ('NTO/A-50', A50, 'NTO', 1.6, 7.1, 47.5, 335.89, 1741.9)]
    for i, (n, f, o, mr, pc, ep, I, C) in enumerate(CEA):
        r = rocket(f, o, mr, pc, ep)
        check('PRP-V1', f'{n} eps {ep} Isp vac', r['ivac'][0], I, .002, 'C', 's')
        check('PRP-V1', f'{n} eps {ep} c*', r['cstar'][0], C, .002, 'C', 'm/s')

    head('PRP-V2 table interpolation error (cubic Hermite, uniform index axes)')
    # pc: 9 points 1..400 bar in ln pc; eps: 16 points 1.5..400 in ln eps; mr: 13 points
    lpg = np.linspace(np.log(1), np.log(400), 9); leg = np.linspace(np.log(1.5), np.log(400), 16)
    for nm, f, o, lo, hi in (('LOX/LH2', LOXH, 'LOX', 2., 8.), ('LOX/RP-1', LOXRP, 'LOX', 1.4, 3.8), ('LOX/CH4', CH4, 'LOX', 1.8, 4.8)):
        mg = np.linspace(lo, hi, 13); q = [(.37, .52, .41), (.62, .81, .77), (.51, .33, .58), (.45, .66, .22), (.71, .9, .5)]
        ec = es = 0.
        for a_, b_, c_ in q:
            fm, fp, fe = a_*12, b_*8, c_*15; im, ip, ie = [int(min(max(np.floor(v), 1), n-3)) for v, n in ((fm, 13), (fp, 9), (fe, 16))]
            I_, J_, K_ = np.meshgrid(range(im-1, im+3), range(ip-1, ip+3), range(ie-1, ie+3), indexing='ij')
            t = rocket(f, o, mg[I_].ravel(), np.exp(lpg[J_]).ravel(), np.exp(leg[K_]).ravel())

            def w(x): return np.array([-.5*x+x*x-.5*x**3, 1-2.5*x*x+1.5*x**3, .5*x+2*x*x-1.5*x**3, -.5*x*x+.5*x**3])
            W = np.einsum('i,j,k->ijk', w(fm-im), w(fp-ip), w(fe-ie))
            ex = rocket(f, o, lo+(hi-lo)*a_, np.exp(lpg[-1]*b_), np.exp(leg[0]+(leg[-1]-leg[0])*c_))
            cs_ = (W*t['cstar'].reshape(4, 4, 4)).sum(); cf_ = (W*t['cfv'].reshape(4, 4, 4)).sum()
            ec = max(ec, abs(cs_/ex['cstar'][0]-1)); es = max(es, abs(cs_*cf_/g0/ex['ivac'][0]-1))
        check('PRP-V2', f'{nm} worst c* error', ec, 0, .001, 'A'); check('PRP-V2', f'{nm} worst Isp error', es, 0, .001, 'A')

    head('PRP-V3 / V4 delivered specific impulse, class efficiencies only')
    RG = (2734., 1060., 1.124); HG = (8000., 920., 1.363)     # turbine gas: cp, T, gamma
    dO, dR, dH = 1141., 810., 71.
    # name, fuel, ox, MR, pc bar, eps, Fvac N, kinetics class, eta c*, film, Isp vac, Isp sl, gas generator?, src vac, src sl
    ENG = [('H-1', LOXRP, 'LOX', 2.23, 48.6, 8, 1.02e6, 'HC', .975, .1, 289, 263, 'RP', 'F', 'F'),
           ('NK-33', LOXRP, 'LOX', 2.60, 145.7, 27.7, 1.687e6, 'HC', .99, .1, 331, 297, '', 'F', 'F'),
           ('F-1', LOXRP, 'LOX', 2.27, 67.7, 16, 7.77e6, 'HC', .975, .1, 304.1, 265, 'RP', 'U', 'C'),
           ('Merlin 1D', LOXRP, 'LOX', 2.34, 97.2, 16, .981e6, 'HC', .975, .1, 311, 282, 'RP', 'U', 'U'),
           ('RD-180', LOXRP, 'LOX', 2.72, 257, 36.4, 2.075e6, 'HC', .99, .1, 337.8, 311.3, '', 'U', 'U'),
           ('Raptor 2', CH4, 'LOX', 3.6, 300, 34.34, 2.4e6, 'HC', .99, .1, 347, 327, '', 'U', 'U'),
           ('RD-253', {'UDMH': 1}, 'NTO', 2.67, 147, 26.2, 1.635e6, 'ST', .99, .1, 316, 285, '', 'U', 'U'),
           ('LM descent', A50, 'NTO', 1.6, 7.1, 47.5, 45.0e3, 'ST', .98, .15, 305, 0, '', 'U', ''),
           ('AJ10-137', A50, 'NTO', 1.6, 6.7, 62.5, 91.2e3, 'ST', .98, .15, 314.5, 0, '', 'U', ''),
           ('J-2', LOXH, 'LOX', 5.5, 52.6, 27.5, 1.033e6, 'H2', .986, 0, 421, 0, 'H', 'U', ''),
           ('RS-25', LOXH, 'LOX', 6.03, 206.4, 69, 2.279e6, 'H2', .99, 0, 452.3, 366, '', 'C', 'C'),
           ('RL10A-3-3', LOXH, 'LOX', 5.0, 26.56, 57.1, 66.72e3, 'H2', .986, 0, 444, 0, '', 'F', ''),
           ('RL10A-3-3A', LOXH, 'LOX', 5.0, 32.785, 61, 73.00e3, 'H2', .986, 0, 445.6, 0, '', 'C', ''),
           ('RL10B-2', LOXH, 'LOX', 5.88, 43.6, 280, 110.1e3, 'H2', .986, 0, 465.5, 0, '', 'U', ''),
           ('Vinci', LOXH, 'LOX', 5.8, 60.8, 240, 180e3, 'H2', .986, 0, 457, 0, '', 'U', '')]
    res = {}; ev = []; esl = []
    for n, f, o, mr, pc, ep, Fv, k, ec, fl, Ipv, Ips, gg, sv, ss in ENG:
        ch = chamber(f, o, mr, pc, ep, Fv, k, ec, fl); Iv = ch['Iv']; x = 0.; Iex = 0.
        if gg:
            x, Iex = gg_fraction(pc, mr, dO, dR if gg == 'RP' else dH, RG if gg == 'RP' else HG)
        Ie = (1-x)*Iv+x*Iex; Is = Ie-(1-x)*PA*ep*ch['cs']/(pc*1e5*g0)
        ch.update(x=x, Iex=Iex, Ie=Ie, Is=Is); res[n] = ch
        print(f"{n:11s} ideal {ch['I0']:6.1f} kin {ch['kin']:.4f} bl {ch['bl']:.4f} div {ch['div']:.4f} c* {ch['cs']:6.0f} Dt {ch['Dt']:.4f} pe {ch['pe']:.4f} bar Me {ch['Me']:.2f} gg {100*x:.2f}% Iex {Iex:.0f}")
        check('PRP-V3', f'{n} Isp vac', Ie, Ipv, .025, sv, 's')
        if sv != 'F': ev.append(Ie/Ipv-1)
        if fl:
            c0 = chamber(f, o, mr, pc, ep, Fv, k, ec, 0.); print(f"{'':9s}without film cooling this row would read {100*(((1-x)*c0['Iv']+x*Iex)/Ipv-1):+.1f}%")
        if Ips:
            check('PRP-V4', f'{n} Isp sea level', Is, Ips, .025, ss, 's')
            if ss != 'F': esl.append(Is/Ips-1)
    ev = np.array(ev); esl = np.array(esl)
    print(f"vac: n={len(ev)} mean {100*ev.mean():+.2f}% rms {100*np.sqrt((ev**2).mean()):.2f}% | sea level: n={len(esl)} mean {100*esl.mean():+.2f}% rms {100*np.sqrt((esl**2).mean()):.2f}%")

    check('PRP-V3', 'RL10A-3-3A throat diameter', res['RL10A-3-3A']['Dt'], 2*2.4724*.0254, .03, 'C', 'm')
    check('PRP-V3', 'RL10A-3-3 throat diameter', res['RL10A-3-3']['Dt'], 2*np.sqrt(20.75/np.pi)*.0254, .03, 'C', 'm')
    print('Best ideal vacuum Isp at pc 100 bar, eps 40, and bulk density')
    for nm, f, o, lo, hi, ro, rf in (('LOX/LH2', LOXH, 'LOX', 3., 8., 1141, 70.8), ('LOX/LCH4', CH4, 'LOX', 2., 4.6, 1141, 422), ('LOX/RP-1', LOXRP, 'LOX', 1.8, 3.6, 1141, 810), ('NTO/MMH', {'MMH': 1}, 'NTO', 1.4, 3., 1440, 875), ('NTO/UDMH', {'UDMH': 1}, 'NTO', 1.6, 3.6, 1440, 786), ('NTO/A-50', A50, 'NTO', 1.2, 2.8, 1440, 900)):
        mg = np.linspace(lo, hi, 27); r = rocket(f, o, mg, 100., 40.); i = r['ivac'].argmax(); print(f"  {nm}: MR {mg[i]:.1f}, ideal {r['ivac'][i]:.1f} s, c* {r['cstar'][i]:.0f} m/s, Tc {r['c']['T'][i]:.0f} K, bulk density {(1+mg[i])/(mg[i]/ro+1/rf):.0f} kg/m3")

    head('Worked example: LOX/CH4 gas-generator engine, 1 MN vacuum, pc 100 bar, MR 3.3, eps 20')
    ch = chamber(CH4, 'LOX', 3.3, 100, 20, 1e6, 'HC', .975, .1); x, Iex = gg_fraction(100, 3.3, dO, 422, (3450., 900., 1.16))
    Ie = (1-x)*ch['Iv']+x*Iex; md = 1e6/(Ie*g0); k = (1-x)*ch['Iv']/Ie; At = np.pi/4*ch['Dt']**2*k; Dt = np.sqrt(4*At/np.pi); q, Q = heat(ch, 2., 1.0, 850, 20, 1.0)   # k: share of thrust from the main chamber
    print(f"  ideal {ch['I0']:.1f} s; kinetics {ch['kin']:.4f}, boundary layer {ch['bl']:.4f}, divergence {ch['div']:.4f}, c* {ch['cs']:.0f} m/s; chamber {ch['Iv']:.1f} s; GG {100*x:.2f}% at {Iex:.0f} s; engine {Ie:.1f} s vacuum, {Ie-PA*20*At/(md*g0):.1f} s sea level")
    print(f"  throat {Dt:.4f} m, exit {Dt*np.sqrt(20):.3f} m, flow {md:.1f} kg/s, sea-level thrust {1e3-PA*20*At/1e3:.0f} kN, throat heat flux {q/1e6:.0f} MW/m2, wall heat {Q/1e6:.0f} MW")
    a_ = ch['r']['c']['a'][0]; Dc = Dt*np.sqrt(2.); V = np.sqrt(2*20e5/422); print(f"  chamber {Dc:.3f} m, sound speed {a_:.0f} m/s, 1T {.5861*a_/Dc:.0f} Hz, fuel jet {V:.0f} m/s, orifice for index 1 (unlike element) {1e3*.2*V/(.5861*a_/Dc):.1f} mm, index with 3 mm {.2*V/.003/(.5861*a_/Dc):.2f}, with baffles and cavities {.2*V/.003/(.5861*a_/Dc)/3:.2f}")
    th_ = 1.0*ch['cs']/(R/ch['r']['c']['M'][0]*ch['r']['c']['T'][0]); lo_, hi_ = .1, 1.
    for k in range(40):
        md = .5*(lo_+hi_); tb_ = .6e-3*(100*md/70)**-.5; lo_, hi_ = (lo_, md) if .20*md >= chug_need(th_/tb_)[0] else (md, hi_)
    print(f"  chamber filling time, L* 1.0 m: {1e3*th_:.2f} ms; delay at full thrust {.6*(100/70)**-.5:.2f} ms, needed dP/pc {chug_need(th_/(.6e-3*(100/70)**-.5))[0]:.3f}; lowest throttle with fixed orifices and a rated drop of 0.20: {hi_:.2f}")
    print(f"  table size per propellant pair: {13*9*16*4+13*9*8} values, {8*(13*9*16*4+13*9*8)/1024:.0f} KiB")
    s0, s1_ = 1.0, .25; print(f"  one hot-fire test: Isp spread {s0}% before, {1/np.sqrt(1/s0**2+1/s1_**2):.2f}% after one test, {1/np.sqrt(1/s0**2+4/s1_**2):.2f}% after four")
    for nm, a_h, n_h in (('HTPB/O2', .146, .681), ('paraffin/O2', .488, .62)):
        print(f"  hybrid {nm}: regression at 300 and 100 kg/m2/s: {a_h*30**n_h:.2f} and {a_h*10**n_h:.2f} mm/s")

    head('PRP-V5 separation state at sea level (Schmucker, wall factor 1.8 at the lip)')
    PR = {'RS-25': (LOXH, 'LOX', 6.03, 69), 'F-1': (LOXRP, 'LOX', 2.27, 16), 'RL10B-2': (LOXH, 'LOX', 5.88, 280),
          'RD-180': (LOXRP, 'LOX', 2.72, 36.4), 'Merlin 1D': (LOXRP, 'LOX', 2.34, 16), 'Merlin Vac': (LOXRP, 'LOX', 2.34, 165)}
    good = 0; cases = [('RS-25', 189.4, True), ('RS-25', 126.9, False), ('F-1', 67.7, True), ('RL10B-2', 43.6, False), ('RD-180', 257*.47, True), ('Merlin 1D', 97.2*.57, True), ('Merlin Vac', 97.2, False)]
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
    P1 = 8365*gpm*(1238-30)*psi/.73; P2 = 2933*gpm*(1114-39)*psi/.80
    check('PRP-V6', 'J-2 fuel pump power', P1/1e6, 7977*hp/1e6, .10, 'U', 'MW'); check('PRP-V6', 'J-2 oxidizer pump power', P2/1e6, 2358*hp/1e6, .10, 'U', 'MW')
    P1 = 914*60.2e6/(1141*.67)+336*50.6e6/(810*.74); Pt = 930*tw(.79, 1100, 772, 1.313, 1.94)
    check('PRP-V6', 'RD-180 turbine power / pump power', Pt/P1, 1, .10, 'U')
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
        ch = chamber(LOXRP, 'LOX', 2.35, pc, ep, 1e6, 'HC', .975, .1); x, Iex = gg_fraction(pc, 2.35, dO, dR, RG)
        wp = (2.35*(1.35*pc*1e5-3e5)/(dO*.70)+(1.5*pc*1e5-3e5)/(dR*.65))/3.35; tb = 180.
        mb = wp/.90*tb/(200*3600*.8)     # kg battery per kg/s of flow
        print(f"  pc {pc:3d} bar eps {ep:5.1f} GG {100*x:.2f}% Isp engine {(1-x)*ch['Iv']+x*Iex:.1f} s sea level {(1-x)*ch['Iv']+x*Iex-(1-x)*PA*ep*ch['cs']/(pc*1e5*g0):.1f} s | electric: {wp/1e3:.1f} kJ/kg pumped, battery {100*mb/tb:.2f}% of propellant mass burned in 180 s")

    head('PRP-V7 heat flux')
    ra = chamber(LOXH, 'LOX', 5.0, 32.75, 61, 73.4e3, 'H2', .986); q, Q = heat(ra, 4., 1.0, 650, 61); mf = ra['mdot']/6; dh_ = 2.997e6
    KQ = 1.30; print(f"  RL10A-3-3A, plain Bartz: throat {q/1e6:.1f} MW/m2, wall heat {Q/1e6:.2f} MW, fuel {mf:.2f} kg/s, enthalpy rise {Q/mf/1e6:.2f} MJ/kg; heating 30 K, 75 bar to 215 K, 55 bar takes {dh_/1e6:.2f}; ratio {dh_*mf/Q:.2f}")
    check('PRP-V7', 'RL10A-3-3A jacket heating, factor 1.30', KQ*Q/mf/1e6, dh_/1e6, .10, 'F', 'MJ/kg')
    q, Q = heat(res['RS-25'], 2.96, .9, 850, 69); print(f"  RS-25 plain Bartz throat {q/1e6:.0f} MW/m2; with factor {KQ*q/1e6:.0f}; wall heat {KQ*Q/1e6:.0f} MW")
    check('PRP-V7', 'RS-25 throat heat flux, factor 1.30', KQ*q/1e6, 163, .20, 'U', 'MW/m2')
    q, Q = heat(res['F-1'], 1.28, 1.2, 900, 10); print(f"  F-1 plain Bartz throat {q/1e6:.0f} MW/m2, with soot factor 0.6 {.6*q/1e6:.0f}")
    for F in (50e3, 100e3, 200e3, 400e3, 800e3):
        c_ = chamber(LOXH, 'LOX', 5.8, 60, 100, F, 'H2', .986); q, Q = heat(c_, 3.5, 1.0, 700, 30, KQ); mf = c_['mdot']/6.8; dT = Q/mf/14500
        w = tw(.75, 14500, 30+dT, 1.4, 1.6); wp = (5.8*(1.35*6e6)/(1141*.7)+(1.5+1.2*.6)*6e6/(71*.68))
        print(f"  expander scaling: F {F/1e3:.0f} kN, wall heat {Q/mf/1e6:.2f} MJ/kg fuel, turbine inlet about {30+dT:.0f} K, turbine {w/1e3:.0f} kJ/kg against pumps {wp/1e3:.0f} kJ/kg fuel at 60 bar, ratio {w/wp:.2f}")

    head('Engine mass regression (fit) and leave-one-out error')
    # name, vacuum thrust N, pc bar, eps, LH2 flag, light-design flag, mass kg
    MS = [('F-1', 7.77e6, 16, 0, 0, 8444), ('H-1', 1.02e6, 8, 0, 0, 990), ('Merlin 1D', .981e6, 16, 0, 1, 470), ('RD-180', 4.15e6, 36.4, 0, 0, 5480),
          ('NK-33', 1.687e6, 27.7, 0, 1, 1240), ('RD-253', 1.635e6, 26.2, 0, 1, 1080), ('Raptor 2', 2.4e6, 34.3, 0, 1, 1630), ('J-2', 1.033e6, 27.5, 1, 0, 1579),
          ('RS-25', 2.279e6, 69, 1, 0, 3527), ('RL10A-3-3A', 73.4e3, 61, 1, 0, 141), ('RL10B-2', 110e3, 280, 1, 0, 277), ('Vinci', 180e3, 240, 1, 0, 550),
          ('Vulcain 2', 1.359e6, 58, 1, 0, 2100), ('HM7B', 64.8e3, 83, 1, 0, 165), ('RD-0120', 1.962e6, 85.7, 1, 0, 3450)]
    X = np.array([[1, np.log(m[1]/1e6), m[3], np.log(m[2]/30), m[4]] for m in MS]); Y = np.log([m[5] for m in MS])
    co = np.linalg.lstsq(X, Y, rcond=None)[0]; loo = []
    for i in range(len(MS)):
        k = np.arange(len(MS)) != i; c_ = np.linalg.lstsq(X[k], Y[k], rcond=None)[0]; loo.append(np.exp(X[i]@c_-Y[i])-1)
    print(f"  m = {np.exp(co[0]):.0f} kg * (F/1 MN)^{co[1]:.3f} * {np.exp(co[2]):.3f}^LH2 * (eps/30)^{co[3]:.3f} * {np.exp(co[4]):.3f}^light; leave-one-out rms {100*np.sqrt(np.mean(np.square(loo))):.0f}%")
    print('  '+', '.join(f"{m[0]} {100*l:+.0f}%" for m, l in zip(MS, loo)))

    head('PRP-V8 engine transient: start sequences and step-size convergence')
    for nm, (tm, t0, tr, ps_, td, tau) in SEQ.items():
        sch = lambda t: (min(1., max(0., t/tm)), min(1., max(0., (t-t0)/tr))); o_ = {}
        for dt in (.01, .001):
            t, m = engine_run(sch, 12., dt, tau, start=(ps_, td)); o_[dt] = (t[np.argmax(m > .9)], m[-1], m.sum()*dt)
        off = lambda t: (max(0., 1-max(0., t-.3)/.4) if t < .7 else 0., max(0., 1-t/.25)); t, m = engine_run(off, 4., .01, tau, y0=1.)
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
        need, fr = chug_need(z); y_ = 1/z; fit = 1/(1/(.4961+.4031/y_)+1/(.25+.009649*y_)/y_)
        check('PRP-V15', f'chug limit dP/pc at theta/tau {z}', need, fit, .15, 'C'); print(f"  frequency*tau {fr:.3f}")
    haz = lambda S: .01/(1+np.exp(-(S-2.5)/.25))
    f1 = .5861*1150./1.0; S = .1*40./7.1e-3/f1; print(f"  F-1 plain injector (sizes from memory): 1T {f1:.0f} Hz, index {S:.2f}, chance of instability in 150 s {100*(1-np.exp(-150*haz(S))):.2f}%")
    for S in (1., 2., 3.3, 3.3/3): print(f"  index {S:.2f}: hazard {haz(S):.1e} per s, chance in 150 s {100*(1-np.exp(-150*haz(S))):.1f}%")
    for n, N, Q, S, rho in (('J-2 LOX', 8753, 2933, 25000, 1141), ('J-2 LH2', 27130, 8365, 45000, 71)):
        w_ = N*2*np.pi/60; q_ = Q*gpm; H = (w_*np.sqrt(q_)/(S/2733))**(4/3); print(f"  {n}: suction specific energy needed {H:.0f} J/kg = {H/g0:.1f} m = {H*rho/1e5:.2f} bar above vapor pressure")

    head('PRP-V9 solid motor')
    rho_, n_ = 1757., .35; r625 = .368*.0254; a_ = r625/(625*psi)**n_; cs = 1541.
    check('PRP-V9', 'RSRM total impulse from mass and Isp', 501700*268.2*g0/1e9, 1.318, .02, 'U', 'GN s')
    rav = a_*(620*psi)**n_; check('PRP-V9', 'RSRM web time, web 40.7 in at 620 psia', 40.7*.0254/rav, 111, .05, 'U', 's')
    Dth = 53.86*.0254; At = np.pi/4*Dth**2; mdp = 501700/123.; print(f"  mean pressure for 123 s burn {mdp*cs/(np.pi/4*(1.02*Dth)**2)/psi:.0f} psia; throat {Dth:.3f} m")
    gm = 1.14; M = float(mach(np.array([7.72]), gm, np.array([True]))[0]); pr = (1+(gm-1)/2*M*M)**(-gm/(gm-1))
    cf = np.sqrt(2*gm*gm/(gm-1)*(2/(gm+1))**((gm+1)/(gm-1))*(1-pr**((gm-1)/gm)))+pr*7.72; print(f"  vacuum thrust coefficient, gamma 1.14, eps 7.72: {cf:.4f}")
    check('PRP-V9', 'RSRM vacuum Isp, c* x C_F x 0.96', cs*cf*.96/g0, 268.2, .025, 'U', 's')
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
    V = 7.0; mhe = 1.69e6*V/(2077.1*294); check('PRP-V12', 'LM descent helium, collapse factor 1.1', 1.1*mhe, 22.0, .10, 'U', 'kg')
    s1 = tank_run(100., .97*100*1141., 66., 3e5, 700., 150., .02, (1141., 1699., 920., 259.8, 213.05e3), 300., 0., 10.); check('PRP-V12', 'adiabatic helium expulsion, collapse factor 1', s1['mh'], 2.998e5*700.*150/1141/(2077.1*300), .003, 'A', 'kg')
    pr_ = (1141., 1699., 920., 259.8, 213.05e3); Vt = 100.; ml0 = .97*Vt*1141.
    for Tg, hi_ in ((300., 0.), (300., 30.), (500., 30.)):
        o_ = {dt: tank_run(Vt, ml0, 90.19, 3.0e5, 700., 150., dt, pr_, Tg, hi_, 10.) for dt in (.02, .002)}; s1 = o_[.02]; dV = 700.*150/1141
        ideal = 3.0e5*dV/(2077.1*Tg)
        print(f"  LOX tank 100 m3, 700 kg/s for 150 s, helium at {Tg:.0f} K, surface coefficient {hi_:.0f}: helium {s1['mh']:.1f} kg, ideal {ideal:.1f}, collapse factor {s1['mh']/ideal:.2f}, final gas {s1['Tu']:.0f} K, pressure {s1['p']/1e5:.3f} bar")
        check('PRP-V12', f'helium used, 20 ms vs 2 ms ({Tg:.0f} K, h {hi_:.0f})', s1['mh'], o_[.002]['mh'], .005, 'A', 'kg')
        check('PRP-V12', '  mass balance of liquid and vapor', s1['ml']+s1['mv'], ml0+psat_o2(90.19)*.03*Vt/(259.8*90.19)-700.*150, 1e-6, 'A', 'kg')
    # homogeneous self-pressurization of LH2: saturated para-hydrogen, CoolProp 8.1.0 values
    print_tank()

    head('PRP-V13 nuclear thermal')
    gH = Gas(['H']); b1 = np.array([[2/mm((2, 0, 0, 0))]])
    def ntr(T, pc, eps, eff):
        s_ = gH.eq('T', b1, np.array([float(pc)]), np.array([float(T)])); r_ = expand(gH, b1, s_['h'], np.array([float(pc)]), np.array([float(eps)]))
        return r_['ivac'][0]*eff, s_['h'][0]-REAC['LH2'][1], r_
    for n, T, pc, eps, pub, src in (('XE-prime', 2272, 38.6, 10, 710, 'U'), ('NERVA flight design', 2361, 31.0, 100, 825, 'U'), ('Pewee equivalent', 2550, 42.8, 100, 845, 'U')):
        I, dh, r_ = ntr(T, pc, eps, .96); print(f"  {n}: ideal {I/.96:.1f} s, enthalpy added {dh/1e6:.1f} MJ/kg"); check('PRP-V13', f'{n} Isp', I, pub, .05, src, 's')
    dT_ = 1140e6/35.9; lo_, hi_ = 1500., 2600.
    for k in range(30):
        md = .5*(lo_+hi_); lo_, hi_ = (md, hi_) if ntr(md, 38.6, 10, 1.)[1] < dT_ else (lo_, md)
    print(f"  XE-prime: 1140 MW into 35.9 kg/s gives a mixed temperature of {lo_:.0f} K and Isp {ntr(lo_, 38.6, 10, .96)[0]:.0f} s")
    I, dh, r_ = ntr(2272, 38.6, 10, .96); check('PRP-V13', 'XE-prime power from flow 35.9 kg/s and heating', 35.9*dh/1e6, 1140, .05, 'U', 'MW')
    for T in (2200, 2500, 2700, 2900):
        I, dh, r_ = ntr(T, 60, 200, .96); print(f"  design curve: T {T} K, pc 60 bar, eps 200: Isp {I:.0f} s, {dh/1e6:.1f} MJ/kg, thrust per GW {I*g0/dh*1e9/1e3:.0f} kN")
    I, dh, r_ = ntr(1500, 5, 200, .96); dhc = dh; print(f"  cooldown gas at 1500 K: Isp {I:.0f} s, {dh/1e6:.1f} MJ/kg")
    TT = np.array([300., 600., 1000., 1500., 2000., 2350., 2700., 2900.]); HH = np.array([ntr(T, 60, 200, 1.)[1] for T in TT])
    TT = np.append(20., TT); HH = np.append(0., HH); a_, b_ = ntr_start(.01, TT, HH), ntr_start(.001, TT, HH)
    print(f"  start from 0.1% power at 80 K/s: 90% thrust at {a_[np.argmax(a_[:, 4] > .9), 0]:.1f} s, peak power {a_[:, 1].max():.2f}, peak fuel temperature {a_[:, 3].max():.0f} K, state at 60 s: power {a_[-1, 1]:.4f}, gas {a_[-1, 2]:.0f} K")
    check('PRP-V13', 'nuclear start impulse, 10 ms vs 1 ms', a_[:, 4].sum()*.01, b_[:, 4].sum()*.001, .005, 'A')
    ww = lambda t, tr: .0622*(t**-.2-(t+tr)**-.2)
    for tr in (600., 1800., 3600.):
        Eint = lambda t: .0622/.8*(t**.8-(t+tr)**.8+tr**.8)
        print(f"  decay heat after {tr:.0f} s at power: at 10 s {100*ww(10, tr):.2f}%, 100 s {100*ww(100, tr):.2f}%, 1 h {100*ww(3600, tr):.3f}%, 1 day {100*ww(86400, tr):.4f}%; energy to 1 day {Eint(86400.)-Eint(1.):.1f} full-power seconds = {100*(Eint(86400.)-Eint(1.))/tr:.1f}% of burn energy; cooldown hydrogen {100*(Eint(86400.)-Eint(1.))/tr*37.3e6/dhc:.1f}% of the burn's")

    head('PRP-V14 electric thrusters')
    ion = lambda Ib, Vb, gam=.955: gam*Ib*np.sqrt(2*131.293*1.66053907e-27*Vb/1.602176634e-19)
    for n, Ib, Vb, mt, P, Tp, Isp_, src in (('NSTAR full power', 1.76, 1100, 3.02, 2325, 92.7, 3127, 'U'), ('NEXT full power', 3.52, 1800, 5.76, 6860, 236, 4190, 'U')):
        T_ = ion(Ib, Vb); check('PRP-V14', f'{n} thrust', T_*1e3, Tp, .03, src, 'mN'); check('PRP-V14', f'{n} Isp', T_/(mt*1e-6*g0), Isp_, .03, src, 's'); print(f"    efficiency {T_**2/(2*mt*1e-6*P):.3f}, utilization {Ib*1.3607e-6/(mt*1e-6):.3f}, losses {(P-Ib*Vb)/Ib:.0f} W per A of beam")
    Id, Vd, mt = 4.5, 300., 5.3; T_ = .70*Id*np.sqrt(2*1.3607e-6*.90*Vd)*.95
    check('PRP-V14', 'SPT-100 thrust', T_*1e3, 83, .05, 'U', 'mN'); check('PRP-V14', 'SPT-100 Isp', T_/(mt*1e-6*g0), 1600, .05, 'U', 's'); print(f"    efficiency {T_**2/(2*mt*1e-6*Id*Vd):.3f}")
    for n, m_, P, h_ in (('NSTAR life test', 235, 0, 30352), ('NEXT life test', 918, 0, 51184)):
        print(f"  {n}: {m_} kg in {h_} h = {m_/h_/3600*1e6:.2f} mg/s mean flow")

    ok = [r for r in ROWS if r[2] != 'F']; print(f"\n{sum(r[1] for r in ok)} of {len(ok)} validation checks PASS, {sum(not r[1] for r in ok)} MISS; {len(ROWS)-len(ok)} further rows are fit cases. {time.time()-t00:.1f} s")


main()
