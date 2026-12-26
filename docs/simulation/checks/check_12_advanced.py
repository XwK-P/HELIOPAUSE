"""Evidence for docs/simulation/12-advanced-propulsion-and-deep-space.md.

This is design evidence, not game code, and nothing in the game may import it.
It implements the equations of document 12 (identifiers ADV-M1 to ADV-M16),
reproduces every worked number in the document and runs every validation case
marked "checked" (ADV-V..). Python standard library, numpy and scipy only.
"""
import math, time
import numpy as np
from scipy.optimize import fsolve

T0 = time.time()
RES, FITS = [], []
def case(cid, what, got, pub, tol, unit="", relative=True, note="", fit=False):
    err = (got - pub) / pub if relative else got - pub
    ok = abs(err) <= tol
    if fit: note += " FIT, not counted"; FITS.append((cid, ok))
    else: RES.append((cid, ok))
    e = f"{100*err:+.2f}%" if relative else f"{err:+.3g}"
    t = f"{100*tol:g}%" if relative else f"{tol:g}"
    print(f"{cid:8s} {what:62s} computed {got:11.5g} published {pub:10.5g} {unit:9s} error {e:>9s} tol {t:>7s} {'PASS' if ok else 'MISS'} {note}")
def info(s): print("         " + s)
def head(s): print("\n== " + s)

C = 299792458.0; QE = 1.602176634e-19; SB = 5.670374419e-8; G0 = 9.80665; KB = 1.380649e-23
AU = 149597870700.0; YR = 31557600.0; DAY = 86400.0; MU = 1.32712440041279e20; RSUN = 6.957e8
S0 = 1361.0; P0 = S0 / C
MU0 = 1.25663706e-6; MP = 1.67262192e-27; ME = 9.1093837e-31; AMU = 1.66053907e-27; RGAS = 8.314462618; SIGT = 6.6524587e-29
MEV = 1e6 * QE; KEV = 1e3 * QE; AUYR = AU / YR

def golden(f, a, b, n=80):
    g = (math.sqrt(5) - 1) / 2
    c, d = b - g*(b-a), a + g*(b-a); fc, fd = f(c), f(d)
    for _ in range(n):
        if fc < fd: b, d, fd = d, c, fc; c = b - g*(b-a); fc = f(c)
        else: a, c, fc = c, d, fd; d = a + g*(b-a); fd = f(d)
    return 0.5*(a+b)

# =============================================================== ADV-M1
head("ADV-M1 power-limited flight")
def payload(dv, w, vc, kt=0.0):
    "payload fraction of a rocket with constant exhaust speed w; vc = sqrt(2 alpha tau)"
    R = math.exp(-dv / w)
    return R - (1 - R) * (kt + (w / vc)**2)
def wopt(dv, vc, kt=0.0): return golden(lambda w: -payload(dv, w, vc, kt), 0.05*vc, 3*vc)
vcN = math.sqrt(2*1777*2*YR); info(f"worked example, 1,777 W/kg for 2 years: vc {vcN/1e3:.0f} km/s, delta-v {0.4*vcN/1e3:.0f}, best exhaust {wopt(0.4*vcN, vcN)/1e3:.0f} km/s = {wopt(0.4*vcN, vcN)/G0:.0f} s")
# largest dv/vc at which any payload is left, and the exhaust speed there
lo, hi = 0.1, 1.5
for _ in range(60):
    m = 0.5*(lo+hi)
    if payload(m, wopt(m, 1.0), 1.0) > 0: lo = m
    else: hi = m
case("ADV-V1a", "largest delta-v over characteristic speed, zero payload", lo, 0.805, 0.001, "", True, "Stuhlinger limit")
case("ADV-V1b", "exhaust speed over characteristic speed at that limit", wopt(lo, 1.0), 0.505, 0.002, "")
info("best exhaust speed over vc and payload, for delta-v over vc = 0.1 to 0.8: " + "; ".join(f"{x/10:.1f}: {wopt(x/10,1.0):.3f}, {payload(x/10,wopt(x/10,1.0),1.0):.3f}" for x in range(1, 9)))
for a in (50, 300, 3000):
    for tau in (0.5, 2, 5):
        vc = math.sqrt(2*a*tau*YR)
        r = []
        for x in (0.2, 0.4, 0.6):
            w = wopt(x*vc, vc); r.append(f"dv {x*vc/1e3:5.0f}: w {w/1e3:5.0f}, payload {payload(x*vc, w, vc):.2f}")
        info(f"alpha {a:5d} W/kg, burn {tau} y: vc {vc/1e3:5.0f} km/s; " + "; ".join(r))
def T_var(D, alpha, lam, k): return (k * D*D / (2*alpha*(1 - math.sqrt(lam))**2))**(1/3)   # k=3 flyby, 12 stop
def T_const(D, alpha, lam, kt=0.0, n=160, wl=0.0):
    "shortest flyby time with one exhaust speed, best burn and coast split; wl = speed that carries the ionization loss (ADV-M5); returns T, w, R, burn, vf"
    best = None
    for R in np.linspace(1.05, 1/(lam+0.02), n):
        mp = 1 - 1/R; mps = 1 - lam - mp*(1+kt)
        if mps <= 0: continue
        g = 1 - math.log(R)/(R-1)
        def T(lw):
            w = math.exp(lw); tb = mp*(w*w + wl*wl)/(2*alpha*mps); Db = w*tb*g
            if Db > D: return 1e30
            return tb + (D - Db)/(w*math.log(R))
        wmax = (D*2*alpha*mps/(mp*g))**(1/3)
        if wl:      # root of w (w^2 + wl^2) = wmax^3
            a_, b_ = 0.0, wmax
            for _ in range(60):
                m_ = 0.5*(a_+b_)
                if m_*(m_*m_ + wl*wl) < wmax**3: a_ = m_
                else: b_ = m_
            wmax = a_
        lw = golden(T, math.log(wmax*0.05), math.log(wmax*(1-1e-9)), 60)
        t = T(lw)
        if best is None or t < best[0]:
            w = math.exp(lw); best = (t, w, R, mp*(w*w + wl*wl)/(2*alpha*mps), w*math.log(R))
    return best
# numerical proof of the closed form: variable exhaust speed, a(t) = a0 (1 - t/T)
D, al, lam = 120*AU, 300.0, 0.25
T = T_var(D, al, lam, 3); a0 = 3*D/T**2; n = 20000; dt = T/n
mps = math.sqrt(lam) - lam   # best power-plant fraction
x = v = 0.0; im = 1.0
for i in range(n):
    t = (i+0.5)*dt; a = a0*(1 - t/T); x += v*dt + 0.5*a*dt*dt; v += a*dt; im += a*a*dt/(2*al*mps)
case("ADV-V2a", "distance flown with the optimal thrust law (au)", x/AU, 120, 1e-6)
case("ADV-V2b", "mass left, payload plus power plant", 1/im, lam + mps, 1e-6)
tc = T_const(D, al, lam)
info(f"120 au, 300 W/kg, payload 0.25: variable exhaust {T/YR:.2f} y; constant exhaust {tc[0]/YR:.2f} y at {tc[1]/1e3:.0f} km/s, mass ratio {tc[2]:.2f}, burn {tc[3]/YR:.2f} y, final {tc[4]/1e3:.0f} km/s")

# =============================================================== radiators
head("Radiators decide the size")
def q2(T, eps=0.85, fin=0.9): return 2*fin*eps*SB*T**4      # both faces, W per m2 of panel, document 06
RAD = {"1,000 K composite, 5 kg/m2": (1000, 5), "1,300 K refractory, 12 kg/m2": (1300, 12), "1,800 K, 6 kg/m2 (speculative)": (1800, 6), "500 K titanium-water, 7 kg/m2": (500, 7), "800 K composite, 5 kg/m2": (800, 5)}
for k, (T, s) in RAD.items():
    info(f"{k:34s} {q2(T)/1e3:7.1f} kW/m2, {q2(T)/s/1e3:6.1f} kW/kg; 1 GW needs {1e9/q2(T):8.0f} m2, {1e9/q2(T)*s/1e3:6.0f} t")

info(f"40 TW of jet power with 1% of it as waste heat: {4e11/q2(1000)/1e6:.1f} km2 of panels at 1,000 K, {4e11/q2(1800)/1e6:.2f} km2 at 1,800 K")
def sublime(T):
    """carbon lost by a hot surface, kg per m2 of one face per second: single atoms and C3. Equilibrium pressures fitted to the
    JANAF tables at 2,000 and 3,000 K, evaporation coefficients measured near 2,500 K; that of C3 rises from 2,700 K (Tuned)"""
    a3 = min(1.0, 0.04 + 0.96*max(0.0, T - 2700)/1300)
    p1, p3 = math.exp(18.76 - 85940/T), math.exp(22.98 - 93780/T)          # bar
    return 1e5*(0.2*p1*math.sqrt(0.012011) + a3*p3*math.sqrt(0.036033))/math.sqrt(2*math.pi*RGAS*T)
def plith(T): "vapor pressure of lithium, bar, from its boiling point and heat of vaporization"; return math.exp(147000/8.314462618*(1/1615 - 1/T))
for T in (1500, 1600, 1800, 2000, 2100, 2200, 2400):
    info(f"{T} K panel: {q2(T)/1e3:5.0f} kW/m2 from both faces, carbon loss in 5 years {sublime(T)*5*YR:9.2g} kg/m2 per face, lithium at {plith(T):.1f} bar; a surface that sees 1% of the view gets {0.01*q2(T)/2/1e3:.1f} kW/m2")
lo, hi = 1500., 2600.
for _ in range(50):
    m = 0.5*(lo+hi)
    if sublime(m)*5*YR < 0.1: lo = m
    else: hi = m
info(f"hottest carbon panel that loses 0.1 kg/m2 per face in 5 years: {lo:.0f} K")
for T, l1, l3 in ((1500, -16.765, -17.322), (2000, -10.517, -10.384), (2500, -6.780, -6.285), (3000, -4.296, -3.596), (3500, -2.528, -1.708)):
    info(f"carbon vapor at {T} K, fit over JANAF: single atoms {math.exp(18.76 - 85940/T)/10**l1:.2f}, C3 {math.exp(22.98 - 93780/T)/10**l3:.2f}")
case("ADV-V4h", "Discovery II radiator, 1,119 MW at 1,325 K (m2 of panel)", 1119e6/q2(1325), 4070, 0.05, "m2")

# =============================================================== ADV-M2
head("ADV-M2 fusion reactions")
U = 931.49410242
M = dict(n=1.00866491595, H=1.00782503223, D=2.01410177812, T=3.01604927790, He3=3.01602932008, He4=4.00260325413, B11=11.009305167)
def Q(a, b): return (sum(M[x] for x in a) - sum(M[x] for x in b)) * U
for cid, nm, a, b, pub in (("ADV-V3a", "D + T", ("D","T"), ("He4","n"), 17.6), ("ADV-V3b", "D + D to T + p", ("D","D"), ("T","H"), 4.03),
                           ("ADV-V3c", "D + D to He3 + n", ("D","D"), ("He3","n"), 3.27), ("ADV-V3d", "D + He3", ("D","He3"), ("He4","H"), 18.3),
                           ("ADV-V3e", "p + B11 to 3 He4", ("H","B11"), ("He4","He4","He4"), 8.7)):
    q = Q(a, b); case(cid, "energy of " + nm, q, pub, 0.005, "MeV"); info(f"    {q*MEV/(sum(M[x] for x in a)*AMU):.3e} J per kg of fuel burned")
BH = {'DT': (34.3827,1124656,1.17302e-9,1.51361e-2,7.51886e-2,4.60643e-3,1.35000e-2,-1.06750e-4,1.36600e-5),
      'DHe3': (68.7508,1124572,5.51036e-10,6.41918e-3,-2.02896e-3,-1.91080e-5,1.35776e-4,0,0),
      'DDp': (31.3970,937814,5.65718e-12,3.41267e-3,1.99167e-3,0,1.05060e-5,0,0),
      'DDn': (31.3970,937814,5.43360e-12,5.85778e-3,7.68222e-3,0,-2.96400e-6,0,0),
      'pB': (math.sqrt(22589.0),859526,4.4467e-8,-5.9357e-2,2.0165e-1,1.0404e-3,2.7621e-3,-9.1653e-6,9.8305e-7)}
def sv(f, T):
    "reactivity in m3/s, T in keV"
    BG, mc, C1, C2, C3, C4, C5, C6, C7 = BH[f]
    th = T/(1 - T*(C2 + T*(C4 + T*C6))/(1 + T*(C3 + T*(C5 + T*C7))))
    xi = (BG*BG/(4*th))**(1/3)
    s = C1*th*math.sqrt(xi/(mc*T**3))*math.exp(-3*xi)
    if f == 'pB': s += 5.41e-15*T**-1.5*math.exp(-148/T)
    return s*1e-6
print("         T keV " + "".join(f"{k:>11s}" for k in BH) + "   (cm3/s)")
for T in (10, 20, 30, 50, 70, 100, 200, 300, 500): print(f"         {T:5d} " + "".join(f"{sv(k,T)*1e6:11.3e}" for k in BH))
BHT = {10: (1.14e-16, 2.12e-19, 1.18e-18), 20: (4.33e-16, 3.48e-18, 5.00e-18), 50: (8.65e-16, 5.55e-17, 2.12e-17), 100: (8.45e-16, 1.72e-16, 4.93e-17)}
wr = max(((abs(g/p - 1), g, p) for T, row in BHT.items() for g, p in zip((sv('DT', T)*1e6, sv('DHe3', T)*1e6, (sv('DDp', T) + sv('DDn', T))*1e6), row)))
case("ADV-V3i", "reactivity, worst of 12 against Bosch and Hale's table (cm3/s)", wr[1], wr[2], 0.005, "cm3/s")
def brem(ne, T, Z):
    "W/m3; Z = sum(n Z^2)/ne; T electron temperature, keV"
    x = T/511.0
    return 5.34e-37*ne*ne*math.sqrt(T)*(Z*(1 + 0.7936*x + 1.874*x*x) + 3/math.sqrt(2)*x)
def plasma(f, T, r=1.0, bT=0.5, Te=None):
    """Per unit ion density squared. r = second fuel ion per first (He3 per D, B per p). bT = fraction of bred tritium
    (and in D-D of bred He3) that burns. Returns charged and neutron power (J m3/s), ne/ni, sum nZ2/ne, mass burned, mean neutron energy"""
    n1, n2 = 1/(1+r), r/(1+r); Nn = 0.0
    if f == 'DT':
        R = 0.25*sv('DT', T); ch, nu, ne, Z, m, Nn = 3.54*R, 14.05*R, 1.0, 1.0, 5.03015*R, R
    elif f == 'DD':
        a, b = 0.5*sv('DDp', T), 0.5*sv('DDn', T); ne = Z = 1.0; m = 4.0282*(a+b)
        ch = 4.033*a + 0.82*b + bT*(3.54*a + 18.353*b); nu = 2.45*b + bT*14.05*a; Nn = b + bT*a
    elif f == 'DHe3':
        R = n1*n2*sv('DHe3', T); a, b = 0.5*n1*n1*sv('DDp', T), 0.5*n1*n1*sv('DDn', T)
        ch = 18.353*R + 4.033*a + 0.82*b + bT*3.54*a; nu = 2.45*b + bT*14.05*a; Nn = b + bT*a
        ne = n1 + 2*n2; Z = (n1 + 4*n2)/ne; m = 5.03013*R + 4.0282*(a+b)
    else:
        R = n1*n2*sv('pB', T); ch, nu, m = 8.682*R, 0.0, 12.0171*R; ne = n1 + 5*n2; Z = (n1 + 25*n2)/ne
    return ch*MEV, nu*MEV, ne, Z, m*AMU, (nu/Nn if Nn else 0.0)
def ignition(f, r=1.0, bT=0.0):
    "lowest n_e tau T with no outside heating, bremsstrahlung only, Ti = Te"
    best = None; rat = None
    for T in np.arange(4, 500, 0.5):
        ch, nu, ne, Z, m, _ = plasma(f, T, r, bT); br = brem(ne, T, Z)
        if rat is None or br/(ch+nu) < rat[0]: rat = (br/(ch+nu), T, br/ch)
        if ch > br:
            x = 1.5*(1+ne)*T*KEV/(ch-br)*ne*T
            if best is None or x < best[0]: best = (x, T)
    return best, rat
IGN = {}
for f, r in (('DT', 1), ('DHe3', 1), ('DHe3', 0.5), ('DD', 0), ('pB', 0.15), ('pB', 0.1)):
    b, rt = ignition(f, r); IGN[f, r] = b
    info(f"{f:5s} mix {r}: ignition " + (f"{b[0]:.2e} keV s/m3 at {b[1]:.0f} keV" if b else "impossible at equal temperatures") + f"; least X-ray loss {rt[0]:.3f} of fusion power at {rt[1]:.0f} keV")
b, _ = ignition('DD', 0, 1.0); info(f"DD with all daughters burned: ignition {b[0]:.2e} at {b[1]:.0f} keV")
print("         neutron and X-ray share of fusion power, bT = 0.5")
for f, r, T in (('DT',1,20),('DD',0,50),('DD',0,70),('DHe3',1,50),('DHe3',1,70),('DHe3',1,100),('DHe3',0.5,70),('DHe3',2,70),('pB',0.15,300)):
    ch, nu, ne, Z, m, En = plasma(f, T, r); br = brem(ne, T, Z); t = ch+nu
    info(f"{f:5s} {r:4} {T:4d} keV: neutrons {nu/t:.3f} (mean {En:.1f} MeV), X-rays {br/t:.3f}, charged left {1-nu/t-br/t:.3f}, {t/m:.2e} J/kg burned")

# =============================================================== ADV-M3
head("ADV-M3 steady (magnetic) fusion drive")
PRE = {   # Conservative, Nominal, Optimistic
 'C': dict(Q=20., bmax=0.3, Bmax=8.,  qw=1e6,  eta_d=0.4, Thot=1150., Tl=500.,  sl=7., fC=0.55, Th=1000., sh=5.,  kc=8e-3,  kd=2e-3,  eB=12e3,  kap=0.05, eta_dc=0.5, eta_n=0.7, kstr=0.20, fb=0.05, ksyn=0.01, peak=1.0, qn=2.5e6, dpa=20.),
 'N': dict(Q=40., bmax=0.5, Bmax=12., qw=5e6,  eta_d=0.5, Thot=1500., Tl=800.,  sl=5., fC=0.55, Th=1300., sh=12., kc=2e-3,  kd=5e-4,  eB=50e3,  kap=0.03, eta_dc=0.7, eta_n=0.8, kstr=0.15, fb=0.10, ksyn=0.01, peak=1.5, qn=5e6, dpa=50.),
 'O': dict(Q=75., bmax=0.8, Bmax=15., qw=5e6,  eta_d=0.6, Thot=2000., Tl=1000., sl=5., fC=0.60, Th=1800., sh=6.,  kc=1e-3,  kd=2.5e-4, eB=100e3, kap=0.02, eta_dc=0.8, eta_n=0.8, kstr=0.15, fb=0.20, ksyn=0.01, peak=3.2, qn=10e6, dpa=100.)}
LAM, KF, FLUMAX, LIFE = 16.0, 1.3, 3e22, 5*YR
ESTART = 20e3      # J per kg of the store that starts the drive, Tuned
SDPA = 7e-25   # displacements per atom for one neutron per m2, steel, Tuned (about 10 per MW year/m2 at 14 MeV)
def steady(f, Pf, p, T, r=1.0, bT=0.5, show=False, **over):
    p = dict(p); p.update(over); PEAK = p['peak']
    ch, nu, ne, Z, mb, En = plasma(f, T, r, bT); tot = ch + nu; fn = nu/tot
    fbr = brem(ne, T, Z)/tot/PEAK
    B = p['Bmax']; a = 0.1
    # size: smallest radius that keeps the wall below its heat and neutron limits and beta below its limit (12 fixed passes)
    for _ in range(12):
        pd = Pf/(math.pi*a*a*LAM*a); ni = math.sqrt(pd/(PEAK*tot)); press = ni*(1+ne)*T*KEV
        fsy = 4*SIGT*C*(p['Bmax']**2/(2*MU0))*(T/511)*(1+T/204)*ne*ni*p['ksyn']*(B/p['Bmax'])**2/pd
        fx = fbr + fsy; Pd = Pf/p['Q']; Ppl = Pf*(1-fn-fx) + Pd
        aw = math.sqrt((fx*Pf + p['kap']*Ppl)/(p['qw']*2*math.pi*LAM))
        ab = a*(2*MU0*press/(p['bmax']*p['Bmax']**2))**(2/3)
        an = math.sqrt(fn*Pf/(p['qn']*2*math.pi*LAM))
        a = max(aw, ab, an)
        pd = Pf/(math.pi*a**3*LAM); press = math.sqrt(pd/(PEAK*tot))*(1+ne)*T*KEV
        B = min(p['Bmax'], math.sqrt(2*MU0*press/p['bmax']))
    L = LAM*a; V = math.pi*a*a*L; A = 2*math.pi*a*L
    Pn, Px = fn*Pf, fx*Pf
    cop = (p['Tl']/20 - 1)/0.10
    if Pn > 0:
        flu = Pn/A/(En*MEV)*LIFE
        dec = max(0.0, math.log10(flu/FLUMAX), math.log10(Pn*cop/(0.005*Pf)))
        X = 100 + 50*(max(En, 2.45) - 2.45)/11.6
    else: dec, X = 0.0, 100.0
    g = dec*X/1500 + 0.15; msh = dec*X*2*math.pi*(a + g/2)*L*1.2
    Pcry = (Pn*10**-dec + 1.0*2*math.pi*(a+g)*L)*cop
    Pe = 1.05*Pd/p['eta_d'] + Pcry
    eth = p['fC']*(1 - p['Tl']/p['Thot'])
    Hh = 1.1*Pn + Px + p['kap']*Ppl
    Qc = min(Hh, Pe/eth); Pdc = Pe - eth*Qc; Pg = Pdc/p['eta_dc']
    Hhot = Hh - Qc; Hcold = Qc*(1-eth) + (Pe - Pd) + (Pg - Pdc)
    Pj = p['eta_n']*(Ppl*(1-p['kap']) - Pg)
    EB = KF*B*B/(2*MU0)*math.pi*(a+g)**2*L
    m = dict(magnet=EB/p['eB'], shield=msh, hotrad=Hhot/q2(p['Th'])*p['sh'], coldrad=Hcold/q2(p['Tl'])*p['sl'], convert=Pe*p['kc'], driver=Pe*p['kd'])
    W = 1.5*press*V; m['store'] = 0.6*W/ESTART
    mt = sum(m.values())*(1+p['kstr'])
    loss = Pf*(1-fn-fx) + Pd; tau = W/loss
    ni = math.sqrt(pd/(PEAK*tot)); trip = ne*ni*T*tau
    mf = Pf/(tot/mb*p['fb']); wmax = math.sqrt(2*Pj/mf)
    o = dict(Pj=Pj, m=mt, alpha=Pj/mt, a=a, B=B, L=L, fn=fn, fx=fx, Pe=Pe, heat=Hhot+Hcold, tau=tau, trip=trip, bohm=tau/(16*B*a*a/(T*1e3)), wmax=wmax, W=W, EB=EB, mf=mf, parts=m, dec=dec, Pn=Pn, En=En, area=Hhot/q2(p['Th'])+Hcold/q2(p['Tl']), Pg=Pg, by='heat' if a == aw else 'pressure' if a == ab else 'neutrons', qw=(fx*Pf+p['kap']*Ppl)/A, qn=Pn/A, dpay=Pn/A/(En*MEV)*YR*SDPA if Pn > 0 else 0.0)
    o['wall'] = p['dpa']/o['dpay'] if o['dpay'] else 1e9; o['Hhot'], o['Hcold'], o['Ppl'], o['eth'], o['Qc'], o['Pcry'] = Hhot, Hcold, Ppl, eth, Qc, Pcry
    if show:
        info(f"{f:5s} {T:3.0f} keV, fusion {Pf/1e6:6.0f} MW: jet {Pj/1e6:6.0f} MW, a {a:.2f} m, L {L:.0f} m, B {B:.1f} T, neutrons {fn:.3f}, X-rays {fx:.3f}, electric {Pe/1e6:.0f} MW, waste heat {(Hhot+Hcold)/1e6:.0f} MW, panels {o['area']:.0f} m2")
        info(f"      tonnes: " + ", ".join(f"{k} {v/1e3:.1f}" for k, v in m.items()) + f"; total {mt/1e3:.0f}; alpha {Pj/mt:.0f} W/kg; top exhaust speed {wmax/1e3:.0f} km/s; tau {tau:.2f} s = {o['bohm']:.0f} Bohm times; n tau T {trip:.1e}; coil energy {EB/1e9:.2f} GJ; plasma {W/1e6:.0f} MJ; shield {dec:.1f} decades; size set by {o['by']}; wall load {o['qw']/1e6:.1f} MW/m2 of heat and {o['qn']/1e6:.2f} of neutrons, {o['dpay']:.1f} displacements a year, wall lasts {o['wall']:.1f} full-power years")
    return o
for k in 'CNO':
    print("       preset", k)
    for f, T in (('DHe3', 70), ('DT', 20), ('DD', 50)):
        for Pf in ((3e8, 2.5e9, 8e9) if f == 'DHe3' else (2.5e9,)): steady(f, Pf, PRE[k], T, show=True)
for Th, sh in ((1300., 12.), (1500., 6.), (1800., 6.), (2000., 6.)):
    o = steady('DHe3', 2.5e9, PRE['N'], 70, Th=Th, sh=sh); info(f"nominal drive with its hot radiator at {Th:.0f} K and {sh:.0f} kg/m2: hot panels {o['parts']['hotrad']/1e3:.1f} t, {o['alpha']:.0f} W/kg")
o = steady('DHe3', 2.5e9, PRE['N'], 70, Tl=1000., sl=5.); info(f"nominal drive with its cold loop at 1,000 K instead of 800: cold panels {o['parts']['coldrad']/1e3:.1f} t, {o['alpha']:.0f} W/kg")
o = steady('DHe3', 2.5e9, PRE['N'], 70, kc=1e-3, kd=2.5e-4); info(f"nominal drive with electrical equipment at half the mass: {o['alpha']:.0f} W/kg")
for q in (10., 20., 40., 80., 160.):
    o = steady('DHe3', 2.5e9, PRE['N'], 70, Q=q); info(f"nominal drive with a plasma gain of {q:.0f}: jet {o['Pj']/1e6:.0f} MW, {o['m']/1e3:.0f} t, {o['alpha']:.0f} W/kg, n tau T {o['trip']:.1e}")
o = steady('DHe3', 2.5e9, PRE['N'], 70); info(f"nominal power flow, MW: plasma {o['Ppl']/1e6:.0f}, X-rays and radio {o['fx']*2500:.0f}, neutrons {o['Pn']/1e6:.0f}, electric {o['Pe']/1e6:.0f} of which cooling {o['Pcry']/1e6:.1f}, heat into turbines {o['Qc']/1e6:.0f} at efficiency {o['eth']:.3f}, plasma power into direct conversion {o['Pg']/1e6:.0f}, hot heat {o['Hhot']/1e6:.0f}, cold heat {o['Hcold']/1e6:.0f}")
def throttled(o, p, Pf, x):
    "steady drive at a fraction x of its fusion power with driver, coolers and converters unchanged"
    Ppl = x*(o['Ppl'] - Pf/p['Q']) + Pf/p['Q']; Hh = 1.1*x*o['Pn'] + x*o['fx']*Pf + p['kap']*Ppl
    Qc = min(Hh, o['Pe']/o['eth']); Pg = (o['Pe'] - o['eth']*Qc)/p['eta_dc']
    return p['eta_n']*(Ppl*(1 - p['kap']) - Pg), Hh, Qc
for x in (1.0, 0.8, 0.6, 0.5, 0.4):
    a = throttled(o, PRE['N'], 2.5e9, x); info(f"nominal drive throttled to {x:.1f}: jet {a[0]/1e6:.0f} MW, wall and blanket heat {a[1]/1e6:.0f} MW, into turbines {a[2]/1e6:.0f} MW")
info(f"first wall 5 mm of steel without coolant under 5 MW/m2 warms {5e6/(7800*600*0.005):.0f} K a second")
# energy closure and the published plasma of Discovery II
for k in 'CNO':
    o = steady('DHe3', 2.5e9, PRE[k], 70); pin = 2.5e9 + 0.1*o['Pn']; pout = o['heat'] + o['Pj']/PRE[k]['eta_n']
    case(f"ADV-V10{k}", f"energy closure of the drive, preset {k} (GW out against in)", pout/1e9, pin/1e9, 1e-9, "GW")
V2 = 2*math.pi**2*2.48*1.24**2*3.0; nD = 2.5e20
_, _, ne2, Z2, _, _ = plasma('DHe3', 50); ch2, nu2 = plasma('DHe3', 50)[:2]
case("ADV-V3g", "Discovery II X-ray power from its density and size (MW)", brem(7.5e20, 50, Z2)*V2/1e6, 1016, 0.05, "MW")
case("ADV-V3h", "Discovery II neutron share of fusion power", nu2/(ch2+nu2), 307/7895, 0.10, "")
info("Discovery II neutron share for a burned share of bred tritium of 0, 0.25, 0.5, 1: " + ", ".join(f"{plasma('DHe3', 50, 1.0, b)[1]/sum(plasma('DHe3', 50, 1.0, b)[:2]):.4f}" for b in (0, .25, .5, 1)))
info(f"Discovery II fusion power over that of a uniform thermal plasma of the same density: {7895e6/((ch2+nu2)*(5e20)**2*V2):.2f} (peaked profiles and polarized fuel; used as the optimistic peak factor)")
info(f"      its n tau T: {7.5e20*0.552*50:.2e} keV s/m3")
for nm, tau, B, a, T in (("JT-60U record shot", 1.1, 4.4, 0.9, 20.), ("ITER design", 3.4, 5.3, 2.0, 9.), ("Wendelstein 7-X", 0.2, 2.5, 0.5, 4.)):
    info(f"{nm} (memory values): {tau/(16*B*a*a/(T*1e3)):.0f} Bohm times")
NB = {'C': 400., 'N': 400., 'O': 1000.}
for k in 'CNO':
    lo, hi = 1e6, 1e12
    for _ in range(60):
        g = math.sqrt(lo*hi)
        if steady('DHe3', g, PRE[k], 70)['bohm'] > NB[k]: lo = g
        else: hi = g
    o = steady('DHe3', hi, PRE[k], 70); info(f"{k}: smallest D-He3 drive within {NB[k]:.0f} Bohm times: fusion {hi/1e9:.2f} GW, jet {o['Pj']/1e9:.2f} GW, {o['m']/1e3:.0f} t, {o['alpha']:.0f} W/kg")

head("ADV-M4 pulsed (inertial and magneto-inertial) fusion drive")
PUL = {'C': dict(G=50., om=0.15, ecap=1e3, fxp=0.20, ret=0.10, eta_n=0.32), 'N': dict(G=100., om=0.05, ecap=5e3, fxp=0.15, ret=0.20, eta_n=0.42), 'O': dict(G=200., om=0.02, ecap=30e3, fxp=0.10, ret=0.30, eta_n=0.65)}   # 0.32 is VISTA's own figure and 0.42 Hyde's [published]; 0.65 is assumed
GF = {'DT': 1.0, 'DD': 0.25, 'DHe3': 0.25, 'pB': 0.0}    # gain of other fuels at the same driver energy, Tuned
def pulsed(f, Ed, rate, p, u, r=1.0, T=70, show=False, tag="", **over):
    p = dict(p); p.update(u); p.update(over)
    ch, nu, ne, Z, mb, En = plasma(f, T, r, 1.0); tot = ch + nu; fn = nu/tot*(1 - p['ret'])
    Pf = p['G']*GF[f]*Ed*rate; Pd = Ed*rate; fx = p['fxp']
    Ppl = Pf*(1-fn-fx) + Pd; Epl = Ppl/rate; Pn = fn*Pf; Px = fx*Pf
    Hh = p['om']*(Pn + Px) + p['kap']*Ppl
    Pe = 1.05*Pd/p['eta_d']; eth = p['fC']*(1 - p['Tl']/p['Thot'])
    Qc = min(Hh, Pe/eth); Pdc = Pe - eth*Qc; Pg = Pdc/p['eta_dc']
    Hhot = Hh - Qc; Hcold = Qc*(1-eth) + (Pe - Pd) + (Pg - Pdc)
    Pj = p['eta_n']*(Ppl*(1-p['kap']) - Pg)
    if Pj <= 0:
        if show: info(f"{tag}{f} gain {p['G']*GF[f]:.0f}: does not close, the driver needs more electricity than the plasma can supply")
        return None
    EB = 5*Epl; Rc = (EB/(4/3*math.pi*p['Bmax']**2/(2*MU0)))**(1/3)
    As = p['om']*4*math.pi*Rc*Rc
    flu = Pn/(4*math.pi*Rc*Rc)/(max(En, 1)*MEV)*LIFE; dec = max(0.0, math.log10(flu/FLUMAX)) if Pn > 0 else 0.0
    X = 100 + 50*(max(En, 2.45) - 2.45)/11.6
    m = dict(coil=EB/p['eB'], shield=dec*X*As, hotrad=Hhot/q2(p['Th'])*p['sh'], coldrad=Hcold/q2(p['Tl'])*p['sl'], convert=Pe*p['kc'], driver=Pe*p['kd'], store=Ed/p['eta_d']/p['ecap'])
    mt = sum(m.values())*(1+p['kstr']); mf = Pf/(tot/mb*p['fb'])
    o = dict(Pj=Pj, m=mt, alpha=Pj/mt, wmax=math.sqrt(2*Pj/mf), Pf=Pf, heat=Hhot+Hcold, parts=m, Pe=Pe, Pn=Pn, En=En)
    if show:
        info(f"{tag}{f} driver {Ed/1e6:.0f} MJ, gain {p['G']*GF[f]:.0f}, {rate:g} Hz: fusion {Pf/1e6:.0f} MW, jet {Pj/1e6:.0f} MW, neutrons {fn:.3f}, electric {Pe/1e6:.0f} MW, waste heat {(Hhot+Hcold)/1e6:.0f} MW, coil at {Rc:.1f} m")
        info("      tonnes: " + ", ".join(f"{k} {v/1e3:.1f}" for k, v in m.items()) + f"; total {mt/1e3:.0f}; alpha {Pj/mt:.0f} W/kg; top exhaust speed {o['wmax']/1e3:.0f} km/s")
    return o
for k in 'CNO':
    for f, T in (('DT', 20), ('DHe3', 70)):
        G = PUL[k]['G']*GF[f]; pulsed(f, 10e6, 2.5e9/(G*10e6), PRE[k], PUL[k], T=T, show=True, tag=k+" ")
        lo, hi = 1.0, 2000.0
        for _ in range(50):
            g = math.sqrt(lo*hi)
            if pulsed(f, 10e6, 1.0, PRE[k], PUL[k], T=T, G=g): hi = g
            else: lo = g
        info(f"      smallest gain that leaves any jet power: {hi*GF[f]:.1f}")

head("ADV-M5 thrust against exhaust speed")
def wi(eps_eV, A=1.00794): return math.sqrt(2*eps_eV*QE/(A*AMU))
def jet(Pav, w, wl): "useful jet power after ionization loss"; return Pav*w*w/(w*w + wl*wl)
WL = wi(30.0)
info(f"hydrogen loses 30 eV per atom: loss speed {WL/1e3:.1f} km/s; thrust peaks there")
for w in (30e3, 50e3, WL, 100e3, 200e3, 350e3, 1000e3, 3000e3):
    P = jet(1e9, w, WL); info(f"1 GW available, w {w/1e3:6.0f} km/s (Isp {w/G0:8.0f} s): jet {P/1e9:.3f} GW, thrust {2*P/w/1e3:7.1f} kN, flow {2*P/w/w:.4f} kg/s")

head("ADV-M6 start, neutrons, activation, exhaust")
o = steady('DHe3', 2.5e9, PRE['N'], 70)
info(f"nominal 2.5 GW D-He3 drive: coils hold {o['EB']/1e9:.2f} GJ, plasma {o['W']/1e9:.2f} GJ; start store {0.6*o['W']/1e9:.2f} GJ, {0.6*o['W']/ESTART/1e3:.0f} t")
info(f"      a 1 MW auxiliary reactor recharges the store in {0.6*o['W']/1e6/60:.0f} min and charges the coils in {o['EB']/1e6/3600:.1f} h")
info(f"      plasma heat on the wall if the field fails: {o['W']/(2*math.pi*o['a']*o['L'])/1e6:.0f} MJ/m2, warms 5 mm of steel by {o['W']/(2*math.pi*o['a']*o['L'])/(7800*600*0.005):.0f} K")
def light(P, fT, x, o=o, dt=0.005, tend=60.0):
    """Can a heating power P (W, absorbed) light the drive? Fuel ions at x of the rated density, tritium in place of a share fT of all
    ions, energy confinement time as in the design. Returns the time and heat absorbed on reaching 60 keV, or the temperature where it sticks"""
    ch, nu = plasma('DHe3', 70)[:2]; V = math.pi*o['a']**2*o['L']; n = x*math.sqrt(2.5e9/V/(1.5*(ch+nu))); T, t = 0.6, 0.0
    nD, nT, nH = 0.5*n, fT*n, (0.5-fT)*n; ne = nD+nT+2*nH; Z = (nD+nT+4*nH)/ne; K = 1.5*(n+ne)*KEV*V
    while t < tend:
        fus = 1.5*(nD*nH*sv('DHe3', T)*18.35 + nD*nT*sv('DT', T)*3.54 + 0.25*nD*nD*(sv('DDp', T)*4.03 + sv('DDn', T)*0.82))*MEV*V
        T = max(0.6, T + (P + fus - brem(ne, T, Z)*V - K*T/o['tau'])*dt/K); t += dt
        if T >= 60: return t, P*t, T, nT*V*3.016*AMU
    return None, None, T, nT*V*3.016*AMU
for mult, fT, x in ((1, 0.5, 0.3), (1, 0, 0.1), (2, 0, 0.1), (3, 0, 0.1), (4, 0, 0.1), (4, 0, 0.3)):
    t, E, T, mT = light(mult*2.5e9/40, fT, x); info(f"start with {mult} times the rated heating power, {'half the ions tritium' if fT else 'no tritium'}, {x:.1f} of the rated density: " + (f"lights in {t:.1f} s with {E/1e9:.2f} GJ absorbed, tritium in the plasma {1e6*mT:.0f} mg" if t else f"sticks at {T:.0f} keV"))
for f, T in (('DHe3', 70), ('DT', 20)):
    ch, nu, ne, Z, mb, En = plasma(f, T); Pn = 1e9*nu/(ch+nu); S = Pn/(En*MEV); fl = S/(4*math.pi*100**2); D = fl*4.5e-14
    info(f"{f}, 1 GW fusion: {Pn/1e6:.0f} MW in neutrons of {En:.1f} MeV, {S:.2e} per second; unshielded at 100 m {D:.3g} Sv/s; decades of shielding to 1 mSv a day {math.log10(D*86400/1e-3):.1f}")
ACT = (("Mn-56", 2.579*3600, 0.03, 1.7), ("Mn-54, Co-58", 100*DAY, 0.05, 0.9), ("Co-60", 5.27*YR, 0.002, 2.5))
def activation(S, tr, tw):
    "gamma power (W) of a steel structure hit by S neutrons per second for tr, tw after shutdown"
    return sum(S*y*(1-math.exp(-math.log(2)*tr/h))*math.exp(-math.log(2)*tw/h)*g*MEV for _, h, y, g in ACT)
for f, T in (('DHe3', 70), ('DT', 20)):
    ch, nu, ne, Z, mb, En = plasma(f, T); S = 1e9*nu/(ch+nu)/(En*MEV)
    for tw, nm in ((60, "1 min"), (3600, "1 h"), (DAY, "1 day"), (30*DAY, "30 days"), (YR, "1 year"), (10*YR, "10 years")):
        P = activation(S, YR, tw); d = 0.0031*0.25*P/(4*math.pi*100**2)*3600
        info(f"{f}, 1 GW for a year, steel, {nm:9s} after: {P:.2e} W of gammas, {d:.2g} Gy/h at 100 m with no shield")
for P in (1e6, 1e9, 5e9):
    r = math.sqrt(P/(math.pi*S0))/math.tan(math.radians(20)); info(f"exhaust of {P/1e6:.0f} MW in a 20 degree half-angle falls to 1 solar constant at {r/1e3:.2f} km")

head("ADV-M7 advanced fission")
def seq(w, R): return w*math.log(R)
for nm, w, R in (("pulsed Orion, 2,500 s, mass ratio 4", 2500*G0, 4), ("closed gas core, 1,870 s, ratio 4", 1870*G0, 4), ("open gas core, 4,400 s, ratio 4", 4400*G0, 4)):
    info(f"{nm}: delta-v {seq(w,R)/1e3:.0f} km/s")
info(f"fission fragments, 43 N at 527,000 s: jet power {0.5*43*527000*G0/1e6:.0f} MW")

Fo, Io, tp, mpl = 3.5e6, 2500*G0, 0.9, 91e3
info(f"pulsed Orion, 3.5 MN mean, one pulse each {tp} s: {Fo*tp/1e6:.2f} MN s per pulse, {Fo*tp/Io:.0f} kg per pulse unit; a 500 t ship feels {Fo/500e3/G0:.2f} g mean, {math.pi/2*Fo/500e3/G0:.2f} g peak; pusher moves {Fo*tp/mpl:.0f} m/s if the plate section takes the whole pulse")

head("ADV-M8 sails")
def sail(A, d, inc=0.0, rs=0.827, rd=0.053, Bf=0.79, Bb=0.55, ef=0.05, eb=0.55):
    "normal and in-plane force (N) of a flat sail; d in au, inc in rad"
    P = P0/d**2; c, s = math.cos(inc), math.sin(inc); ab = 1 - rs - rd
    return P*A*c*((1+rs)*c + Bf*rd + ab*(ef*Bf - eb*Bb)/(ef+eb)), P*A*c*(1-rs)*s
def sail_T(d, ab=0.12, ef=0.05, eb=0.55): return (ab*S0/d**2/((ef+eb)*SB))**0.25
f0 = sail(1.0, 1.0)[0]; info(f"face-on aluminized sail at 1 au: {f0*1e6:.3f} uN/m2, {f0/(2*P0):.3f} of a perfect mirror")
ACS = MU/AU**2
info(f"solar gravity at 1 au {ACS*1e3:.3f} mm/s2; areal mass at which light balances gravity {f0/ACS*1e3:.2f} g/m2")
def sundiver(rp, load):
    "final speed (m/s) from a parabolic fall to rp (au), sail opened at perihelion face-on; load kg/m2"
    beta = f0/load/ACS; return math.sqrt(2*MU*beta/(rp*AU)), beta, f0/load/rp**2
for load in (10e-3, 5e-3, 3e-3, 1.5e-3):
    r = []
    for rp in (0.25, 0.1, 0.05): v, b, a = sundiver(rp, load); r.append(f"{rp} au: {v/AUYR:5.1f} au/y, {a:.2f} m/s2, {sail_T(rp):.0f} K")
    info(f"{load*1e3:4.1f} g/m2 (lightness {sundiver(0.1,load)[1]:.2f}): " + "; ".join(r))
# numerical check of the closed form
rp, load = 0.1, 3e-3; vinf, beta, _ = sundiver(rp, load)
r, v, t, h = rp*AU, None, 0.0, 0.0
L = math.sqrt(2*MU*rp*AU); y = np.array([rp*AU, 0.0, 0.0, L/(rp*AU)])
def acc(y): R = math.hypot(y[0], y[1]); k = -MU*(1-beta)/R**3; return np.array([y[2], y[3], k*y[0], k*y[1]])
def rk4(f, y, h): k1 = f(y); k2 = f(y+h/2*k1); k3 = f(y+h/2*k2); k4 = f(y+h*k3); return y + h/6*(k1+2*k2+2*k3+k4)
while math.hypot(y[0], y[1]) < 200*AU:
    h = 0.01*math.hypot(y[0], y[1])/math.hypot(y[2], y[3]); y = rk4(acc, y, h)
v = math.hypot(y[2], y[3]); case("ADV-V7", "sun-diver speed at 200 au, integrated against closed form (au/y)", v/AUYR, math.sqrt(vinf**2 + 2*MU*(1-beta)/math.hypot(y[0], y[1]))/AUYR, 1e-6)
info(f"laser push: {C/2/1e6:.0f} MW per newton on a perfect mirror; {C/1.8/1e6:.0f} MW with 10% loss")
def lasersail(P, m, Dt, Ds, lam=1.06e-6, eta=0.9):
    "speed at the range where the beam outgrows the sail, and that range (non-relativistic)"
    R0 = Dt*Ds/(2.44*lam); F = 2*eta*P/C; return math.sqrt(2*F*R0/m), R0
for P, m, Dt, Ds in ((1e9, 10., 100., 100.), (10e9, 100., 1000., 300.), (100e9, 1000., 1000., 1000.)):
    v, R0 = lasersail(P, m, Dt, Ds); info(f"{P/1e9:.0f} GW, {m:.0f} kg, {Dt:.0f} m transmitter, {Ds:.0f} m sail: {v/1e3:.0f} km/s ({v/AUYR:.0f} au/y) by {R0/AU:.3f} au; light on the sail {P/(math.pi*Ds**2/4)/S0:.1f} Suns")

def magsail(I, R, v, rho=1.4*0.2e6*MP):
    "drag (N) of a current loop in ionized gas, Gros's fit"
    x = I/(v/C*1.55e6); A = 0.081*math.pi*R*R*math.log(x)**3 if x > 1 else 0.0; return 2*A*rho*v*v, A
for m, v in ((1e4, 0.003*C), (1e6, 0.003*C), (1e6, 0.05*C)):
    F, A = magsail(1e5, 5e4, v); info(f"magnetic sail, 50 km loop radius, 100 kA, ship {m/1e3:.0f} t at {v/C} c: {F:.1f} N, slows by a factor e in {m*v*v/F/AU:.3g} au")

head("ADV-M9 burns close to the Sun")
def oberth(rp, dv): ve = math.sqrt(2*MU/rp); return math.sqrt((ve+dv)**2 - ve**2), ve
for rs in (3, 5, 10, 20):
    info(f"perihelion {rs} solar radii (escape {oberth(rs*RSUN,0)[1]/1e3:.0f} km/s, {math.sqrt(1)*S0*(AU/(rs*RSUN))**2/1e6:.2f} MW/m2): " + "; ".join(f"{d/1e3:.0f} km/s burn gives {oberth(rs*RSUN,d)[0]/AUYR:.1f} au/y" for d in (1e3, 3e3, 5e3, 10e3)))
for rs in (3, 4, 5, 7, 10):
    qs = S0*(AU/(rs*RSUN))**2; Ts = (qs/SB)**0.25; th = 2*math.sqrt(2*(rs*RSUN)**3/MU)*(4/3)
    info(f"black carbon shield facing the Sun at {rs} solar radii, radiating from its face only: {Ts:.0f} K, loses {sublime(Ts)*3600:.2g} kg/m2 an hour; a parabolic pass is within twice that distance for {th/3600:.1f} h")
lo, hi = 3.0, 10.0
for _ in range(50):
    rs = 0.5*(lo+hi); Ts = (S0*(AU/(rs*RSUN))**2/SB)**0.25
    if sublime(Ts)*2*math.sqrt(2*(rs*RSUN)**3/MU)*(4/3) > 5: lo = rs
    else: hi = rs
info(f"closest pass that costs a black carbon shield under 5 kg/m2: {hi:.1f} solar radii")
info(f"for 3 km/s at 5 solar radii: {oberth(5*RSUN,3e3)[0]/1e3:.1f} km/s")
def visviva(r, a): return math.sqrt(MU*(2/r - 1/a))
aP = AU*(88.0*DAY/ (2*math.pi*math.sqrt(AU**3/MU)))**(2/3)
vP = visviva(9.86*RSUN, aP); PARKER = vP*3.6/1e3
info(f"Parker: semi-major axis {aP/AU:.4f} au from an 88-day period; speed {vP/1e3:.1f} km/s = {PARKER:.0f} thousand km/h")

head("ADV-M10 trip times")
def fly(D, al, k=3, lam=0.25): return T_var(D, al, lam, k)/YR
AL = {}
AL['NEP'] = 76*0.65*0.8        # document 06 plant (76 W/kg), thruster efficiency 0.65, a fifth of the mass for thrusters and their power supplies
for k in 'CNO': AL[k] = steady('DHe3', 2.5e9, PRE[k], 70)['alpha']
info(f"jet specific power used, W/kg: " + ", ".join(f"{k} {v:.0f}" for k, v in AL.items()))
for nm, v in (("Voyager 1, 3.57 au/y", 3.57), ("chemical, Jupiter flyby, 7", 7.0), ("solar Oberth, 5 radii, 3 km/s", oberth(5*RSUN,3e3)[0]/AUYR), ("sail 3 g/m2, 0.1 au", sundiver(0.1, 3e-3)[0]/AUYR), ("sail 1.5 g/m2, 0.05 au", sundiver(0.05, 1.5e-3)[0]/AUYR)):
    info(f"{nm:32s} {v:5.1f} au/y: 120 au {120/v:6.1f} y, 550 au {550/v:6.1f} y, 1,000 au {1000/v:6.1f} y")
for k, a in AL.items():
    r = []
    for D in (120, 550, 1000):
        tc = T_const(D*AU, a, 0.25, wl=0.0 if k == 'NEP' else WL); r.append(f"{D} au: {fly(D*AU,a):.1f} y best, {tc[0]/YR:.1f} y constant (w {tc[1]/1e3:.0f}, burn {tc[3]/YR:.1f} y, final {tc[4]/AUYR:.0f} au/y = {tc[4]/C:.4f} c), stop {fly(D*AU,a,12):.1f} y")
    info(f"{k:4s} {a:6.0f} W/kg | " + " | ".join(r))
for k, a in AL.items():
    for D in (120, 550):
        wl = 0.0 if k == 'NEP' else WL; t, w, R, tb, vf = T_const(D*AU, a, 0.25, wl=wl); mp = 1-1/R; mps = 1-0.25-mp; acc0 = 2*a*mps*w/(w*w + wl*wl)
        info(f"{k:4s} {D} au: propellant {mp:.2f}, power plant {mps:.2f} of the start mass; acceleration {acc0:.4f} to {acc0*R:.4f} m/s2; propellant speed lost to coast {tb/t:.2f} of the trip under power")
def capped(D, al, lam, cap):
    "fastest rendezvous with acceleration never above cap: a falls linearly through zero at mid-course, clipped at +-cap"
    J = 2*al*(1 - math.sqrt(lam))**2; T0_ = T_var(D, al, lam, 12)
    if 6*D/T0_**2 <= cap: return T0_
    lo, hi = 2*math.sqrt(D/cap)*(1+1e-12), 100*T0_
    for _ in range(200):
        T = 0.5*(lo+hi); xs = math.sqrt(max(0.0, 3 - 12*D/(cap*T*T)))
        if xs >= 1: hi = T; continue
        if T*cap*cap*(1 - 2*xs/3) <= J: hi = T
        else: lo = T
    return hi
for nm, D in (("Jupiter", 4.8), ("Saturn", 9.4), ("Uranus", 19.0), ("Neptune", 30.0)):
    r = []
    for k in ('C', 'N', 'O'):
        T = T_var(D*AU, AL[k], 0.25, 12); Tc = capped(D*AU, AL[k], 0.25, 0.01); r.append(f"{k} {T/DAY:.0f} d, starts at {6*D*AU/T**2:.4f} m/s2, held to 0.01: {Tc/DAY:.0f} d")
    info(f"stop at {nm} ({D} au, empty space): " + "; ".join(r))
info("ten times the specific power shortens a trip by %.2f" % 10**(1/3))
# effect of the Sun: constant exhaust, thrust along velocity, from a circular orbit at 1 au
def withsun(al, D, lam=0.25, wl=0.0):
    t, w, R, tb, vf = T_const(D, al, lam, wl=wl); mp = 1 - 1/R; mdot = mp/tb
    y = np.array([AU, 0., 0., math.sqrt(MU/AU)]); tm = 0.0
    while math.hypot(y[0], y[1]) < D:
        r = math.hypot(y[0], y[1]); sp = math.hypot(y[2], y[3]); h = 0.01*min(math.sqrt(r**3/MU), r/sp)
        if tm < tb: h = min(h, tb - tm + 1e-3)
        def f(z, tt=tm):
            rr = math.hypot(z[0], z[1]); vv = math.hypot(z[2], z[3]); m = 1 - mdot*min(tt + h/2, tb); a = w*mdot/m if tt < tb else 0.0
            return np.array([z[2], z[3], -MU*z[0]/rr**3 + a*z[2]/vv, -MU*z[1]/rr**3 + a*z[3]/vv])
        y0 = y; y = rk4(f, y, h); tm += h
    return tm/YR, t/YR
AL['FFRE'] = 980.
for D in (120, 550):
    tc = T_const(D*AU, 980., 0.25, wl=WL); info(f"fission fragments, 980 W/kg, {D} au: {tc[0]/YR:.1f} y in empty space, exhaust {tc[1]/1e3:.0f} km/s, burn {tc[3]/YR:.1f} y, final {tc[4]/AUYR:.0f} au/y")
for k in ('NEP', 'C', 'FFRE', 'N', 'O'):
    for D in (120, 550):
        a, b = withsun(AL[k], D*AU, wl=0.0 if k == 'NEP' else WL); info(f"{k}: with the Sun and the start from Earth's orbit, {D} au in {a:.2f} y against {b:.2f} y in empty space ({100*(a/b-1):+.0f}%)")
def spiral(F_m0, w, T, h):
    "thrust along velocity from 1 au; F_m0 starting acceleration; RK4 with step h; plain floats"
    x, y, vx, vy, t = AU, 0.0, 0.0, math.sqrt(MU/AU), 0.0
    def f(x, y, vx, vy, t):
        r3 = (x*x+y*y)**1.5; v = math.sqrt(vx*vx+vy*vy); a = F_m0/(1 - F_m0*t/w)/v
        return vx, vy, -MU*x/r3 + a*vx, -MU*y/r3 + a*vy
    n = round(T/h)
    for _ in range(n):
        a = f(x, y, vx, vy, t); b = f(x+h/2*a[0], y+h/2*a[1], vx+h/2*a[2], vy+h/2*a[3], t+h/2)
        c = f(x+h/2*b[0], y+h/2*b[1], vx+h/2*b[2], vy+h/2*b[3], t+h/2); d = f(x+h*c[0], y+h*c[1], vx+h*c[2], vy+h*c[3], t+h)
        x += h/6*(a[0]+2*b[0]+2*c[0]+d[0]); y += h/6*(a[1]+2*b[1]+2*c[1]+d[1]); vx += h/6*(a[2]+2*b[2]+2*c[2]+d[2]); vy += h/6*(a[3]+2*b[3]+2*c[3]+d[3]); t += h
    return x, y
ref = spiral(0.0164, 347e3, 118*DAY, 600.)
for h in (3600., 14400., 86400.):
    z = spiral(0.0164, 347e3, 118*DAY, h); info(f"steady burn at 0.016 to 0.032 m/s2 for 118 days, fourth-order steps of {h/3600:.0f} h: position off by {math.hypot(z[0]-ref[0], z[1]-ref[1]):.3g} m")
info(f"focus of the Sun's gravity at its edge: {RSUN**2*C*C/(4*MU)/AU:.0f} au")
case("ADV-V8", "start of the gravitational focus (au)", RSUN**2*C*C/(4*MU)/AU, 548, 0.005, "au")

head("ADV-M11 gas and dust at speed")
RHOG = 1.4*0.2e6*MP          # neutral plus ionized gas, 0.2 hydrogen nuclei per cm3, with helium
RHOD = 2.1e-24               # interstellar dust, kg/m3
EV = 1e10                    # J per m3 removed by grains far too small to pierce, Tuned
def crater(m_kg, v, rhop=2.5, rhot=2.8, BH_=120, Cs=5.1):
    "crater depth in m: document 10's aluminum equation up to 20 km/s, then depth grows as v^0.55"
    d = (6*m_kg*1e3/(math.pi*rhop))**(1/3); vk = v/1e3
    return 1e-2*5.24*d**(19/18)*BH_**-0.25*math.sqrt(rhop/rhot)*(min(vk, 20)/Cs)**(2/3)*max(vk/20, 1)**0.55
for bt in (0.0003, 0.001, 0.003, 0.01, 0.03, 0.1):
    v = bt*C; g = 1/math.sqrt(1-bt*bt); KEp = (g-1)*C*C
    info(f"{bt:6.4f} c ({v/AUYR:6.0f} au/y): gas heating {RHOG*v*KEp:.2g} W/m2, drag {2*RHOG*v*v:.1g} N/m2, hydrogen {KEp*MP/QE/1e3:.3g} keV; 1 ug grain {KEp*1e-9:.3g} J, crater {1e3*crater(1e-9, v):.1f} mm; 1 mg {KEp*1e-6:.3g} J, crater {1e2*crater(1e-6, v):.1f} cm; dust energy over 1,000 au {RHOD*KEp*1000*AU:.2g} J/m2, wears {1e6*RHOD*KEp*1000*AU/EV:.2g} um")
def grun(m): return (2.2e3*m**0.306+15)**-4.38 + 1.3e-9*(m+1e11*m**2+1e27*m**4)**-0.36 + 1.3e-16*(m+1e6*m**2)**-0.85
def nzod(m_g, R): "zodiacal grains above m grams per m3 at R au, density falling as R^-1.3, flat beyond 3.5 au as in document 10"; return 4*grun(m_g)/17e3*min(R, 3.5)**-1.3
def column(m_g, R1, R2, n=2000):
    r = np.linspace(R1, R2, n); return float(np.trapezoid([nzod(m_g, x) for x in r], r))*AU
def nism(m_kg): "interstellar grains above m per m3: mass density RHOD, equal mass per decade from 1e-18 to 1e-12 kg"; k = RHOD/math.log(1e-12/1e-18); return (k*(1/m_kg - 1/1e-12) if m_kg < 1e-12 else 0.0) + 0.1*k/1e-12*(max(m_kg, 1e-12)/1e-12)**-1.1
info(f"zodiacal grains on a path at 35 degrees ecliptic latitude, over those in the ecliptic: {math.exp(-2.1*math.sin(math.radians(35))):.2f}")
for m in (1e-9, 1e-6, 1e-3):
    info(f"grains above {m:g} g met per m2: 1 to 50 au {column(m,1,50):.2g}; 50 to 1,000 au of interstellar dust {nism(m*1e-3)*950*AU:.2g}")
def bigm(A, R1=1., R2=50.):
    "grain mass (g) met once on average by frontal area A"
    lo, hi = 1e-12, 1e3
    for _ in range(80):
        m = math.sqrt(lo*hi)
        if column(m, R1, R2, 200)*A > 1: lo = m
        else: hi = m
    return lo
for A in (10, 100, 1000):
    m = bigm(A); mm = bigm(A*100)
    info(f"front {A} m2, 1 to 50 au: largest grain met on average {m:.2g} g; one ship in a hundred meets {mm:.2g} g. Wall needed (1.8 craters) at 0.0003, 0.001, 0.003, 0.01 c: " + ", ".join(f"{180*crater(mm*1e-3, b*C):.1f}" for b in (0.0003,0.001,0.003,0.01)) + " cm of aluminum")

def whipple(tw, S, v, rhop=2.5, rhob=2.8, sig=57.):
    "largest grain (g) stopped by a thin sheet S cm ahead of a wall tw cm, document 10's equation carried above its tested speeds"
    d = 3.918*tw**(2/3)*S**(1/3)*(sig/70)**(1/3)/(rhop**(1/3)*rhob**(1/9)*(v/1e3)**(2/3)); return rhop*math.pi/6*d**3, d
for A in (10, 100, 1000):
    mm = bigm(A*100); d = (6*mm/(math.pi*2.5))**(1/3)
    r = []
    for b in (0.0003, 0.001, 0.003, 0.01):
        v = b*C; tw = 0.0
        lo, hi = 1e-3, 1e3
        for _ in range(60):
            t = math.sqrt(lo*hi)
            if whipple(t, 1000., v)[0] < mm: lo = t
            else: hi = t
        tb = 0.25*d; solid = 1.8*100*crater(mm*1e-3, v); r.append(f"{b} c: sheet {10*tb:.2f} mm and wall {10*hi:.1f} mm ({28*(tb+hi):.1f} kg/m2) against solid {10*solid:.0f} mm ({28*solid:.0f} kg/m2)")
    info(f"front {A} m2, sheet 10 m ahead, one-in-a-hundred grain {mm*1e3:.1f} mg, {10*d:.1f} mm wide: " + "; ".join(r))

head("ADV-M12 relativity")
def athrust(v, u, ap):
    "coordinate acceleration for proper acceleration ap along unit vector u, ship moving at v (m/s, arrays)"
    v2 = float(v@v)
    if v2 == 0: return ap*u
    ig = math.sqrt(1 - v2/C**2); vh = v/math.sqrt(v2)
    return (1 - v2/C**2)*ap*(u - (1 - ig)*float(u@vh)*vh)
def dtau(v2, U=0.0): return math.sqrt(1 - (v2 + 2*U)/C**2)
# rocket to 0.1 c with an exhaust speed of 0.035 c
w = 0.035*C; m0 = 1.0; mr = math.exp(math.atanh(0.1)*C/w); fl = 1e-9
u = np.array([1.0, 0, 0])
def frhs(y):
    v = y[0:3]; k = dtau(float(v@v)); m = y[3]; ap = w*fl/m; a = athrust(v, u, ap)
    return np.array([a[0], a[1], a[2], -fl*k, k])
y = np.array([0, 0, 0, 1.0, 0.0]); n = 4000; tend = None; t = 0.0
tau_end = (1 - 1/mr)/fl
while tau_end - y[4] > 1e-3:
    h = min(tau_end/n, (tau_end - y[4])/dtau(float(y[:3]@y[:3]))); y = rk4(frhs, y, h); t += h
case("ADV-V9a", "speed after a burn to mass ratio %.2f, over c" % mr, y[0]/C, math.tanh(w/C*math.log(mr)), 1e-6)
info(f"Newton would say {w/C*math.log(mr):.5f} c, {100*(w/C*math.log(mr)/0.1-1):.2f}% high; ship clock behind by {(t-y[4])/t*100:.3f}% over the burn")
# constant proper acceleration
g1 = 0.05; tau = 10*YR; y = np.zeros(8); 
def fr2(y):
    v = y[3:6]; a = athrust(v, u, g1); return np.concatenate([v, a, [dtau(float(v@v)), 0]])
n = 4000; X = math.sinh(g1*0.0); T_ = 5e8
for i in range(n): y = rk4(fr2, y, T_/n)
case("ADV-V9b", "distance in 5e8 s at 0.05 m/s2 (au)", y[0]/AU, C*C/g1*(math.sqrt(1+(g1*T_/C)**2)-1)/AU, 1e-9)
case("ADV-V9c", "ship time over the same (years)", y[6]/YR, C/g1*math.asinh(g1*T_/C)/YR, 1e-9)
v = np.array([0.1*C, 0, 0]); u2 = np.array([0, 1.0, 0]); case("ADV-V9d", "sideways push at 0.1 c, coordinate over proper acceleration", athrust(v, u2, 1.0)[1], 1-0.01, 1e-12)
for bt in (0.001, 0.003, 0.01, 0.1):
    g = 1/math.sqrt(1-bt*bt); ab = math.degrees(math.acos((math.cos(math.pi/2)+bt)/(1+bt*math.cos(math.pi/2))) - math.pi/2)
    x = bt
    info(f"{bt:5.3f} c: momentum {100*(g-1):.2g}% above Newton; ship clock slow by {(g-1)*YR:.3g} s a year; stars abeam shift {abs(ab):.3f} deg; signal from home at {math.sqrt((1-bt)/(1+bt)):.5f} of its frequency; delta-v already missed if switched on here {C*(math.atanh(x)-x):.2g} m/s")
info(f"clock at rest at 1 au runs slow by {MU/AU/C**2*YR:.2f} s a year from the Sun's gravity")

head("ADV-M13 decades alone")
def link(P, Dt, f, r, Gr, Tsys, eta=0.6, req=0.0, Lmisc=0.3, Lsys=2.0, M=2.0, Latm=0.05):
    "document 05, GNC-M16: 2 dB held back, nothing at 40 bit/s or less"
    lam = C/f; Gt = 10*math.log10(eta*(math.pi*Dt/lam)**2)
    Pr = 10*math.log10(P*1e3) + Gt + Gr - 20*math.log10(4*math.pi*r/lam) - Latm - Lmisc
    R0 = 10**((Pr - (10*math.log10(KB*Tsys)+30) - Lsys - req)/10); return R0/10**(M/10) if R0/10**(M/10) > 40 else min(R0, 40)
for d in (120, 550, 1000):
    info(f"{d} au, one way {d*AU/C/3600:.1f} h: 23 W and 3.7 m at 8.4 GHz {link(23,3.7,8.42e9,d*AU,74.2,20):.0f} bit/s; 1 kW and 10 m at 8.4 GHz {link(1e3,10,8.42e9,d*AU,74.2,20)/1e3:.0f} kbit/s; 100 kW and 20 m {link(1e5,20,8.42e9,d*AU,74.2,20)/1e6:.1f} Mbit/s, all into one 70 m antenna")
def spares(mu, conf):
    p = math.exp(-mu); s = p; n = 0
    while s < conf: n += 1; p *= mu/n; s += p
    return n
for yrs in (10, 30, 50):
    n, mtbf = 2000, 60.0; mu = n*yrs/mtbf
    r = [spares(k*yrs/mtbf, 0.9995) for k in (1, 10, 100)]
    info(f"{yrs} years, 2,000 replaceable units with 60-year mean life: {mu:.0f} failures, one every {yrs*365.25/mu:.0f} days; to hold each of 20 critical types at 99% together, spares per type for 1, 10, 100 installed: {r[0]}, {r[1]}, {r[2]} (expected {yrs/mtbf:.1f}, {10*yrs/mtbf:.1f}, {100*yrs/mtbf:.1f})")
info(f"tritium left after 10 and 30 years: {0.5**(10/12.32):.2f}, {0.5**(30/12.32):.2f}")

head("ADV-M14 magnetic radiation shield")
def mshield(R, a, L, B, eB, kbl=1.0):
    "rigidity R in GV, clear radius a, length L, field B: thickness, stored energy, mass"
    t = kbl*R*1e9/C/B; V = math.pi*((a+t)**2 - a*a)*L; E = B*B/(2*MU0)*V; return t, E, E/eB
for R in (1.0, 4.0):
    for nm, eB in (("12 kJ/kg", 12e3), ("50 kJ/kg", 50e3)):
        t, E, m = mshield(R, 3, 10, 4.0, eB); info(f"{R:.0f} GV, 3 m radius, 10 m long, 4 T, {nm}: {t:.1f} m thick, {E/1e9:.2f} GJ, {m/1e3:.0f} t; cooling {(2*math.pi*(3+t)*10+2*math.pi*3*10)*1.0*(300/20-1)/0.1/1e3:.0f} kW")

head("ADV-M15 skimming a giant planet for fuel")
GP = dict(Jupiter=(126686531.9e9, 71492e3, 0.41354, 1/34e3), Saturn=(37931206.23e9, 60268e3, 0.44401, 1/127e3), Uranus=(5793951.3e9, 25559e3, 0.71833, 1/30e3), Neptune=(6835099.97e9, 24764e3, 0.67125, 1/30e3))   # gas per kg of helium-3 from document 11
def skim(vr, x3, f=0.5, cd=0.3, etaj=1.0):
    "per kg of gas caught at relative speed vr: f = share of gas thrown back as propellant, cd = other drag over momentum drag. Returns exhaust speed, jet energy, heat"
    w = vr*(1+cd)/f; return w, 0.5*f*w*w, 0.5*vr*vr
for nm, (gm, R, rot, x3) in GP.items():
    r = R + 400e3; vc = math.sqrt(gm/r); vs = 2*math.pi*R/(rot*DAY); vr = vc - vs; w, e, q = skim(vr, x3)
    info(f"{nm}: circular speed {vc/1e3:.1f} km/s, spin {vs/1e3:.1f}, relative {vr/1e3:.1f}; exhaust {w/1e3:.0f} km/s ({w/G0:.0f} s); per kg of helium-3: gas {1/x3/1e3:.0f} t, jet energy {e/x3/1e12:.1f} TJ = 1/{5.87e14/(e/x3):.0f} of its fusion energy, heat to reject {q/x3/1e12:.1f} TJ")
    fi = 1.3*vr/WL; ei = 1.3*vr*WL; dV = 1.1*vr
    info(f"      with a fusion drive's ionization loss: throw back {min(fi,1):.2f} of the gas at {max(1.3*vr, WL)/1e3:.0f} km/s, plasma energy {ei/x3/1e12:.0f} TJ per kg of helium-3; climb from a cruise in the air with 10% losses, mass ratio " + ", ".join(f"{math.exp(dV/(I*G0)):.1f} at {I:.0f} s" for I in (900., 1870., 2500.)))
gm, R, rot, x3 = GP['Uranus']; vr = math.sqrt(gm/(R+400e3)) - 2*math.pi*R/(rot*DAY); w, e, q = skim(vr, x3)
for ton in (1.0,):
    md = ton*1e3/x3/YR; info(f"{ton:.0f} t of helium-3 a year at Uranus: {md:.2f} kg/s of gas, jet power {md*e/1e6:.0f} MW, heat {md*q/1e6:.0f} MW = {md*q/q2(800):.0f} m2 of 800 K panel, helium separation {1.8e12*ton*1e3/YR/1e6:.0f} MW")
    for As in (100., 1000., 10000.):
        rho = md/(0.6*vr*As); info(f"      scoop {As:.0f} m2 catching 60%: density {rho:.2g} kg/m3, pressure of the stream {0.5*rho*vr**2:.3g} Pa, heating {0.5*rho*vr**3/1e3:.3g} kW/m2, scoop face at {(0.5*rho*vr**3/(2*0.85*SB))**0.25:.0f} K")
o = steady('DHe3', 2.5e9, PRE['N'], 70); ga = o['Pj']/(1.3*vr*WL); g3 = ga*x3*YR/1e3; fed = o['mf']*0.6*YR/1e3
info(f"nominal fusion drive as a skimmer at Uranus: {ga:.2f} kg/s of gas, {g3:.2f} t of helium-3 a year; it is fed {fed:.2f} t and burns {fed*0.1:.2f} t of helium-3 a year")
for mt_, V_, LD in ((1000., 150., 12.), (5000., 150., 12.)): info(f"flying plant of {mt_:.0f} t at {V_:.0f} m/s and lift over drag {LD:.0f}: {mt_*1e3*8.87*V_/LD/1e6:.0f} MW of thrust power")
case("ADV-V11", "Uranus, speed to orbit after spin, against document 11 (km/s)", (math.sqrt(gm/R) - 2*math.pi*R/(rot*DAY))/1e3, 12.5, 0.02, "km/s")
xn = 1.52e-5*3.016/(0.152*4.0026 + (1-0.152)*2.01588); info(f"helium-3 by mass from the NASA mining papers' numbers for Uranus: {xn*1e6:.0f} ppm, {1/xn/1e3:.0f} t of gas per kg")

head("Published designs against the drive model")
def heliotrip(m0, F, w, rp, T0, n=120):
    """Shortest constant-thrust transfer from Earth's circular orbit to a circular orbit of radius rp with matching
    velocity. Thrust direction follows A + B t (exact in empty space, nearly so with the Sun)."""
    md = F/w; vc = math.sqrt(MU/rp)
    def flyit(p):
        a0, b1, b2, T = p; h = T/n; A = (math.cos(a0), math.sin(a0))
        def f(t, y):
            s = t/T; ux = A[0]+b1*s; uy = A[1]+b2*s; un = math.hypot(ux, uy); a = F/(m0-md*t)/un; r3 = (y[0]**2+y[1]**2)**1.5
            return np.array([y[2], y[3], -MU*y[0]/r3+a*ux, -MU*y[1]/r3+a*uy])
        y = np.array([AU, 0., 0., math.sqrt(MU/AU)]); t = 0.0
        for _ in range(n):
            k1 = f(t, y); k2 = f(t+h/2, y+h/2*k1); k3 = f(t+h/2, y+h/2*k2); k4 = f(t+h, y+h*k3); y = y+h/6*(k1+2*k2+2*k3+k4); t += h
        return y, m0-md*T
    def res(a0, q):
        y, m = flyit((a0, q[0], q[1], q[2]*T0)); r = math.hypot(y[0], y[1])
        return np.array([r/rp-1, (y[0]*y[2]+y[1]*y[3])/r/3e4, ((y[0]*y[3]-y[1]*y[2])/r-vc)/3e4])
    best = None
    for deg in range(40, 95, 5):
        a0 = math.radians(deg)
        for sg, tf in ((-2.03, 1.0), (-1.83, 0.9)):
            q, inf, ok, _ = fsolve(lambda z: res(a0, z), (sg*math.cos(a0), sg*math.sin(a0), tf), full_output=True)
            if max(abs(inf['fvec'])) < 1e-8 and 0 < q[2]*T0 < 0.95*m0/md and (best is None or q[2]*T0 < best[0]):
                y, m = flyit((a0, q[0], q[1], q[2]*T0)); best = (q[2]*T0, m, math.hypot(y[0]-AU, y[1])/AU)
    return best
D2 = dict(m0=1690e3, Pj=4830e6, isp=35435., F=27.8e3, Pf=7895e6, Q=73., alpha=8620.)
case("ADV-V4a", "Discovery II thrust from jet power and Isp (kN)", 2*D2['Pj']/(D2['isp']*G0)/1e3, D2['F']/1e3, 0.02, "kN")
for k in 'NO':
    o = steady('DHe3', D2['Pf'], PRE[k], 50, show=True, Q=D2['Q'])
    if k == 'O': case("ADV-V4b", "Discovery II jet power from its fusion power, optimistic (GW)", o['Pj']/1e9, D2['Pj']/1e9, 0.15, "GW", fit=True); case("ADV-V4c", "Discovery II jet specific power, optimistic (kW/kg)", o['alpha']/1e3, D2['alpha']/1e3, 0.30, "kW/kg", fit=True)
    else: info(f"nominal: jet {o['Pj']/1e9:.2f} GW, {o['alpha']/1e3:.2f} kW/kg")
b = heliotrip(D2['m0'], D2['F'], D2['isp']*G0, 5.203*AU, 118*DAY)
case("ADV-V4d", "Discovery II, Earth orbit to Jupiter (days)", b[0]/DAY, 118, 0.02, "d"); info(f"      final mass {b[1]/1e3:.0f} t, {b[2]:.2f} au from the starting point")
b = heliotrip(1699e3, 4690*4.4482216, 47205*G0, 9.55*AU, 212*DAY)
case("ADV-V4i", "Discovery II, Earth orbit to Saturn (days)", b[0]/DAY, 212, 0.02, "d"); info(f"      final mass {b[1]/1e3:.0f} t, {b[2]:.2f} au from the starting point")
for k in 'CNO':
    o = pulsed('DT', 5e6, 30.0, PRE[k], PUL[k], T=20, G=1500., eta_d=0.06, show=True, tag=k+" VISTA inputs, ")
    case(f"ADV-V4e{k}", f"VISTA jet power at 30 Hz, 9% of fusion, preset {k} (GW)", o['Pj']/1e9, 0.09*225, 0.15, "GW", fit=(k != 'O'))
    case(f"ADV-V4f{k}", f"VISTA power over mass at 30 Hz, preset {k} (kW/kg)", o['alpha']/1e3, 20., 0.30, "kW/kg")
for k in 'NO':
    o = steady('DHe3', 1e6, PRE[k], 70, r=2.5); wD = 1e4*G0; FD = 2*o['Pj']*wD/(wD**2 + WL**2)
    info(f"Direct Fusion Drive, 1 MW of fusion diluted to 10,000 s, preset {k}: jet {o['Pj']/1e6:.2f} MW before dilution, {FD:.1f} N")
case("ADV-V4g", "Direct Fusion Drive, N per MW of fusion at 10,000 s, optimistic", FD, 3.75, 1/3, "N", True, "published range 2.5 to 5 N")
o = steady('DHe3', 1e6, PRE['O'], 70, r=2.5, show=True)
a_, L_, B_ = 0.24, 1.5, 5.5; V_ = math.pi*a_*a_*L_; ch, nu, ne, Z, mb, En = plasma('DHe3', 70, 2.5); ni = math.sqrt(1e6/V_/(ch+nu)); W_ = 1.5*ni*(1+ne)*70*KEV*V_; loss_ = 1e6*(ch/(ch+nu)) + 1e5 - brem(ne, 70, Z)*ni*ni*V_
info(f"Direct Fusion Drive with its own plasma, 0.24 m radius (1.5 m length assumed), 5.5 T: must hold heat {W_/loss_:.1f} s = {W_/loss_/(16*B_*a_*a_/70e3):.0f} Bohm times")
info(f"Direct Fusion Drive size, optimistic: {o['alpha']:.0f} W/kg against about 1,000 hoped for; its plasma would have to hold heat {o['bohm']:.0f} Bohm times")
FF = 0.5*43*527000*G0; info(f"fission-fragment engine: {FF/1e6:.0f} MW of jet from 1,000 MW, {FF/113.4e3:.0f} W/kg at 113.4 t")
def tworel(w, r): return C*math.tanh(w/C*math.log(r))
v1 = tworel(1.06e7, 52670/6670); v2 = tworel(9.21e6, 4980/980); vf = (v1+v2)/(1+v1*v2/C**2)
case("ADV-V5a", "Daedalus final speed from masses and exhaust speeds (c)", vf/C, 0.122, 0.02, "c")
case("ADV-V5b", "Daedalus first-stage thrust, 250 pellets of 2.84 g a second (MN)", 250*2.84e-3*1.06e7/1e6, 7.54, 0.01, "MN")
Pj1 = 0.5*7.54e6*1.06e7; info(f"Daedalus first stage: jet power {Pj1/1e12:.1f} TW, {Pj1/1690e3/1e6:.0f} MW/kg of dry stage")
o = pulsed('DHe3', 2.7e9, 250, PRE['O'], PUL['O'], G=66.4/GF['DHe3'], show=True, fb=0.175)
info(f"      exhaust speed at 17.5% burn: {o['wmax']/1e3:.0f} km/s against 10,600; the optimistic model needs {o['m']/1690e3:.0f} times Daedalus's dry first stage")

head("Flight and laboratory checks")
o = steady('DT', 2.5e9, PRE['N'], 20); info(f"nominal 2.5 GW D-T drive must be fed {o['mf']*YR*3.016/5.030/1e3:.2f} t of tritium a year")
info(f"NIF record: 8.6 MJ burns {8.6e6/3.374e14*1e9:.0f} ug of D-T; JET 69.26 MJ burns {69.26e6/3.374e14*1e6:.3f} mg")
case("ADV-V3f", "D-T burned for JET's 69.26 MJ (mg)", 69.26e6/3.374e14*1e6, 0.20, 0.05, "mg")
lat, dl = math.radians(35), math.radians(55.0 - 256.0)      # Voyager 1 ecliptic latitude; Earth minus Voyager longitude, 18 Nov 2026
rl = C*DAY/AU; r = rl
for _ in range(20): r = math.sqrt(rl**2 - 1 + (math.cos(lat)*math.cos(dl))**2) + math.cos(lat)*math.cos(dl)
yrs = (2026 + 321/365.25) - (2012 + 237/365.25)
case("ADV-V6a", "Voyager 1 speed from two published events (au/y)", (r - 121.6)/yrs, 61155e3/3600/AUYR, 0.01, "au/y"); info(f"      one light-day is {rl:.1f} au; from the Sun {r:.1f} au on 18 November 2026; {(r-121.6)/yrs*AUYR/1e3:.2f} km/s")
info(f"      at 121.6 au after {2012.65-1977.68:.1f} years: {121.6/(2012.65-1977.68):.2f} au/y on average since launch")
case("ADV-V6b", "Parker Solar Probe at 9.86 solar radii (thousand km/h)", PARKER, 692, 0.01, "")
for d, inc in ((1.0, 0), (1.07, 0), (1.07, 20)):
    Fn, Ft = sail(196, d, math.radians(inc)); info(f"IKAROS model, 196 m2 of plain aluminized film, {d} au, {inc} deg: {Fn*1e3:.2f} mN")
case("ADV-V6c", "IKAROS thrust, 196 m2 of plain film at 1.07 au (mN)", sail(196, 1.07)[0]*1e3, 1.12, 0.10, "mN")
Fn, _ = sail(32, 1.0); info(f"LightSail 2 model, 32 m2 and 4.93 kg: {Fn*1e3:.3f} mN, {Fn/4.93*1e3:.4f} mm/s2; perfect mirror {2*P0*32/4.93*1e3:.4f} mm/s2")

head("Fuel, supply and drive life")
o = steady('DHe3', 2.5e9, PRE['N'], 70)
info(f"nominal 2.5 GW drive burns {2.5e9/3.34e14*YR:.0f} kg a year and must be fed {o['mf']*YR/1e3:.2f} t, of which {o['mf']*YR/1e3*0.6:.2f} t is He3 if nothing is recovered")
t, w, R, tb, vf = T_const(120*AU, o['alpha'], 0.25, wl=WL); mp = 1-1/R; mps = 0.75-mp; M0 = o['m']/mps
info(f"worked ship: one nominal 2.5 GW drive of {o['m']/1e3:.0f} t sent past 120 au: start mass {M0/1e3:.0f} t, propellant {mp*M0/1e3:.0f} t, payload with tanks and structure {0.25*M0/1e3:.0f} t; exhaust {w/1e3:.0f} km/s, flow {2*o['Pj']/(w*w+WL*WL):.4f} kg/s, thrust {2*o['Pj']*w/(w*w+WL*WL):.0f} N; burn {tb/YR:.2f} y, trip {t/YR:.2f} y; helium-3 fed {o['mf']*0.6*tb/1e3:.2f} t; wall life {o['wall']:.1f} y")
for e, nm in ((12e3, "C"), (50e3, "N"), (100e3, "O")): info(f"quench, all energy into the coil at 300 J/(kg K) mean: {nm} warms by {e/300:.0f} K")

print(f"\n{sum(k for _, k in RES)} of {len(RES)} checks passed, misses: {[c for c, k in RES if not k]}; fits, not counted: {[c for c, _ in FITS]}; {time.time()-T0:.1f} s")
