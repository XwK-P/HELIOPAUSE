"""Reference calculation for docs/simulation/missions/first-static-firing.md (cases FIR-V).

This is evidence for the design, not game code. It fires the game's first engine once, at night, in 10 ms steps, with
the models of docs/simulation/02-propulsion.md: PRP-M2 to M11, M18 and M21 to M23. Their functions are read from
check_02_propulsion.py (everything above its main routine), so the two scripts can't disagree. It uses only the
standard library, numpy and scipy.

Run: python check_mission_static_firing.py          prints the results and writes ../reference/first-static-firing.csv
     python check_mission_static_firing.py --cases  adds one line per case: id,quantity,expected,tolerance,unit,source,venue,status
"""
import os
import sys
import time
import types
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__)); T00 = time.time()
P = types.ModuleType('prp02'); _src = open(os.path.join(HERE, 'check_02_propulsion.py'), encoding='utf-8').read()
P.__file__ = os.path.join(HERE, 'check_02_propulsion.py')
exec(compile(_src.split('\ndef main():')[0], 'check_02_propulsion.py', 'exec'), P.__dict__)
R, g0, PA = P.R, P.g0, P.PA; TA = 288.15; C0 = 20.05*np.sqrt(TA); RHOA = 1.225
AL = P.Table.PAIRS['LOX/ethanol 75%'][:2]; RP = P.Table.PAIRS['LOX/RP-1'][:2]; E95 = ({'C2H5OH': .95, 'H2O': .05}, 'LOX')

# ---------------------------------------------------------------- inputs. Published, chosen or Tuned as the page's table says
PC, EPS, MR0, FSL = 16., 4., 1.3, 93e3            # bar, area ratio, mixture ratio, N at sea level
SONIC = 1.75                                      # chamber over outside pressure below which the throat is no longer sonic
T_CUT, T_WATER, T_WOFF = 30., -5., 50.            # s: cutoff command, water on, water off
GAP = 9.                                          # exit diameters between nozzle and deflector
RPM = 9944.                                       # rated speed of the pumps, from the Bench (docs/design/articles/03-liquid-engine.md, 3.5)
TURBINE = .656                                    # kg/s of peroxide through the turbine, from the same place
DELTA, LAM_, CUT = 45., .2, 3.4                   # deflector angle deg, momentum lost, sound lost dB
W_DEL, W_TOUCH = 180., .75                        # kg/s of deflector water, share that touches the jet
VIS = 20e3                                        # m, visibility
POS = {'A': (60., 60.), 'B': (150., 120.), 'C': (1000., 75.)}      # distance m, angle deg from the deflected exhaust
FUELS = {'alcohol': dict(pair=AL, mr=1.3, soot=(2e-6, 1e-4), na=1e-7, dT=0., rf=856., tab='LOX/ethanol 75%'),
         'kerosene': dict(pair=RP, mr=2.27, soot=(4e-3, .03), na=5e-7, dT=300., rf=810., tab='LOX/RP-1')}

CASES = []


def case(cid, what, val, ref, tol, unit, src, status=None, absolute=False):
    """status None: score it as checked. 'fit': never counted. 'target': an expected value for the real implementation."""
    if status == 'target': CASES.append((cid, what, ref, tol, unit, src, 'headless mission' if cid in ('FIR-V7', 'FIR-V8') or 'after cutoff' in what or '10x' in what else 'component test', 'target')); return
    err = val-ref if absolute else val/ref-1; ok = abs(err) <= tol; st = 'fit' if status == 'fit' else 'checked pass' if ok else 'checked miss'
    CASES.append((cid, what, ref, tol, unit, src, 'design script', st))
    print(f"  {cid:8s} {what:62s} {val:10.4g} against {ref:9.4g} {unit:6s} {err if absolute else 100*err:+.3g}{'' if absolute else '%'} (allowed {tol if absolute else 100*tol:g}{'' if absolute else '%'}) {st.upper()}")


def head(t): print('\n== '+t)
def dB(p): return 20*np.log10(np.maximum(np.abs(p), 1e-12)/2e-5)
def esum(L, ax=-1): return 10*np.log10((10**(np.asarray(L)/10)).sum(ax))
def lum589(T): return 683*P.cmf(np.array([589.3]))[1, 0]*P.planck(589.3, T)          # cd/m2 per nm of equivalent width
def cxy(v): return v[0]/v.sum(), v[1]/v.sum()


# ---------------------------------------------------------------- the engine (PRP-M2) and separation (PRP-M3)
def build(fuel='alcohol'):
    f = FUELS[fuel]; k = 'HC'; Fv = 111e3
    for _ in range(4): ch = P.chamber(*f['pair'], f['mr'], PC, EPS, Fv, k, .975, film=.10); Fv *= FSL/(Fv-PA*ch['Ae'])
    ch['De'] = np.sqrt(4*ch['Ae']/np.pi); ch['At'] = ch['Ae']/EPS; ch['F'] = Fv-PA*ch['Ae']; ch['Fv'] = Fv; ch['I'] = ch['F']/ch['mdot']/g0; return ch


def separation(tab, mr, pc, pb=PA):
    """Area ratio at which the flow leaves the wall, EPS when the nozzle flows full; and wall pressure over the limit at the lip."""
    f = lambda e: (lambda r: r['pepc'][0]*pc*1e5*(1+.8*e/EPS)/pb-P.sep_ratio(r['Me'][0]))(tab(mr, max(pc, 1.), e))
    r = tab(mr, max(pc, 1.), EPS); mg = r['pepc'][0]*pc*1e5*1.8/pb/P.sep_ratio(r['Me'][0])
    if mg >= 1: return EPS, mg
    if f(1.5) < 0: return 1.5, mg
    lo, hi = np.log(1.5), np.log(EPS)
    for _ in range(24): md = .5*(lo+hi); lo, hi = (lo, md) if f(np.exp(md)) < 0 else (md, hi)
    return float(np.exp(lo)), mg


def soot_share(f, m):
    k = min(1., max(0., (.5-m)/.4)); return f['soot'][0]*(f['soot'][1]/f['soot'][0])**k


# ---------------------------------------------------------------- the jet, its light and its water at one engine state
SPK = np.array([[.50, 2.7], [.33, 1.1], [.35, .9]])      # rise of temperature and pressure in bright spots 1, 2, 3 per unit of -ln(q), from the flow solutions of PRP-M21


def jet(fuel, De, tab, m, mr, pa=1., gap_m=None, Ta=TA, water=None):
    """Everything outside the nozzle at chamber pressure m (share of rated) and mixture ratio mr. pa in atm."""
    f = FUELS[fuel]; pc = PC*m; es, mg = separation(tab, mr, pc, pa*PA); ex = P.Exhaust(*f['pair'], mr, pc, es, p=1.01325*pa, Ta=Ta); D = De*np.sqrt(es/EPS)
    q = ex.pe/1.01325/pa; h = GAP*De if gap_m is None else gap_m; o = dict(m=m, mr=mr, es=es, marg=mg, ex=ex, D=D, q=q, Me=ex.Me, Te=ex.Te, pe=ex.pe/1.01325, Mj=ex.Mj, uj=ex.uj, Tj=ex.Tj, Dj=ex.Dj*D, xc=P.core_len(ex.Me)*D)
    xs = np.unique(np.concatenate([np.linspace(.05*D, h, 16), np.linspace(h, 40*De, 16)[1:]])); fl = P.jet_field(ex, D, xs); em = P.Emit(ex, soot_share(f, m), f['na'], fl, f['dT']); ls = P.jet_light(em, fl, 41*De)
    kh = int(np.argmin(abs(xs-h))); sh = fl['st'][kh]; o.update(fl=fl, em=em, ls=ls, xf=fl['xf'], ent=sh['ent'], burned=sh['burned'], hot=fl['Tt'].max(), yh=sh['yc'], uh=sh['uc'])
    o['I_all'] = P.total(ls); o['I_free'] = P.total(ls[:kh+1]) if kh else 0*o['I_all']; o['L5'] = np.interp(5*D, [l['x'] for l in ls], [l['L0'][1] for l in ls])
    o['cell'] = P.cell(ex.Me, q, ex.gam)*D if ex.Mj > 1.02 else 0.
    o['spots'] = spots(o)
    # where the jet strikes the deflector: a hot layer 6 cm thick at full size
    o['p_s'], o['p_m'], o['T_r'], o['T_s'], o['L_s'], o['A_s'] = P.strike(ex, soot_share(f, m), f['na'], f['dT'], o['Dj'], .06*D/De, pa, o['yh'], o['uh'], DELTA); o['I_s'] = o['L_s']*o['A_s']
    return o


def spots(o):
    """Bright spots: list of (x m, temperature ratio, pressure ratio, brightness over the clear core at that place)."""
    if o['cell'] <= 0 or .95 < o['q'] < 1.05: return []
    out = []; x = (.39 if o['q'] < 1 else .9)*o['cell']; L = o['cell']; k = 0; ln = abs(np.log(o['q'])); x1 = x
    while x < min(o['xc'], 40*o['D']) and k < 20:
        a, b = SPK[min(k, 2)]*ln*max(0., (o['xc']-x)/(o['xc']-x1)); t = 1+min(a, .35); p = 1+min(b, 2.); t = t*o['Te']/o['Tj'] if k == 0 else t     # the first spot sits on gas at the exit temperature
        out.append((x, t, p, p/np.sqrt(t)*P.planck(589.3, o['Tj']*t)/P.planck(589.3, o['Tj']))); x += L; L *= .94; k += 1
    return out


def water(o, md, w):
    """Deflector outflow: temperature K, speed m/s, steam made and liquid left kg/s, volume m3/s. w: kg/s of water touching the jet."""
    if md < 1e-3: return TA, 0., 0., w, 0.
    a = o['ent']-1; r = w/md; u = (1-LAM_)*o['uj']/(1+a+r); T, st, fg, v = P.wet_mix(o['ex'], a, r, u); s0 = P.wet_mix(o['ex'], a, 0., u)[1]
    return T, u, max(0., (st-s0))*md, fg*md, v*(1+a+r)*md


# ---------------------------------------------------------------- sound (PRP-M23)
FB = P.TO; WALL = np.maximum(20*np.log10(1050*FB)-47, 0); GLASS = np.maximum(20*np.log10(62*FB)-47, 0); SLIT = -10*np.log10(.124/10)


def sound(F, uj, D, r, th, sep=False, cut=CUT):
    if F < 50 or uj < 50: return np.full(len(FB), -20.)
    L, _ = P.listener(F, uj, D, r, th, cut=cut, T=TA, rh=.6); return L+np.where(FB*D/uj < .02, 5., 0.) if sep else L


def inside(L, glazed=True): return 10*np.log10(10**((L-WALL+3)/10)+10**((L-SLIT-(GLASS if glazed else 0))/10))
def octaves(L, lo=12): return np.array([esum(L[..., i-1:i+2]) for i in range(lo, 40, 3)])
def skew(uj, th): return 10*np.exp(-((th-65)/25)**2)*min(1., max(0., (.7*uj/C0-1)/2))


# ---------------------------------------------------------------- the engine in time (PRP-M7), 10 ms explicit midpoint
def valves(t):
    """Openings of oxygen, alcohol and turbine valves. Command at 0, first flow at 0.3 s, cutoff command at T_CUT. The alcohol valve
    leads by 0.03 s at the start, because it fills the cooling jacket, and the oxygen valve leads by 0.1 s at cutoff."""
    a = t-.3; o, f, u = min(1., max(0., a/.4)), min(1., max(0., (a+.03)/.4)), min(1., max(0., (a-.3)/.5)); b = t-T_CUT
    if b > 0: u = min(u, max(0., 1-b/1.2)); f = min(f, max(0., 1-(b-.3)/2.9)) if b > .3 else f; o = min(o, max(0., 1-(b-.2)/2.9)) if b > .2 else o
    return o, f, u


def fire(dt=.01, t0=0., t1=40., suction=None, load=0.):
    """Pressures over rated. suction(t): inlet margin over what the pump needs at rated speed and flow. The need falls when the pump slows, and the flow that fits is found by halving (PRP-M8).
    Below m = 0.05 the flame is out for good, and only the pump that still has liquid loads the shaft, with the share load (PRP-M7). Returns columns t, uo, uf, ut, m, speed."""
    pin = .03; dpr = 1.6; K = dpr-1+pin; N = int(round((t1-t0)/dt)); E = 0.; out = np.zeros((N+1, 6)); dead = False

    def flow(um, E, t):
        def m_(hd): A = K/um**2+.25*dpr*hd; return (-1+np.sqrt(1+4*A*(1.25*dpr*hd*E+pin)))/(2*A)
        if um <= 1e-3: return 0.
        if suction is None: return m_(1.)
        lo, hi = 0., m_(1.); Y = suction(t)
        for k in range(30): m = .5*(lo+hi); hd = min(1., max(0., 1-1.7*(1-Y/max(1e-9, (np.sqrt(E*m))**(4/3))))); lo, hi = (m, hi) if m_(hd) > m else (lo, m)
        return .5*(lo+hi)

    def rate(t, E):
        o, f, u = valves(t); um = min(o, f) if t < T_CUT else .5*(o+f); s = np.sqrt(max(E, 1e-6)); m = um*min(s, 1.) if dead else flow(um, E, t)
        z = m/s; e = min(1., max(.3, 2*z-z*z)); st = .25 if .3 <= t < 1.3 else 0.; pump = m*(1.25*E-.25*m*m)/e
        return 2/.35*((1.02*u*(s if dead else m) if dead or m >= .05 else 0.)+st-(load if dead else 1.)*pump-.02*E), 0. if dead else m, (o, f, u)
    for i in range(N+1):
        t = t0+i*dt; k, m, v = rate(t, E); dead = dead or suction is not None and t > 5 and m < .05; out[i] = (t, *v, 0. if dead else m, np.sqrt(E)); E = max(0., E+dt*rate(t+dt/2, max(0., E+dt/2*k))[0])
    return out


# ================================================================ tables, variations, failures and cases
M709 = np.array([[3.2406, -1.5372, -.4986], [-.9689, 1.8758, .0415], [.0557, -.2040, 1.0570]])


def more(S):
    ch, tab, J1, De, md0, h, At = (S[k] for k in ('ch', 'tab', 'J1', 'De', 'md0', 'h', 'At')); ex = J1['ex']; t, m, n = S['t'], S['m'], S['n']
    head('light as a function of the local gas: per meter, for 1 g/m3 of soot; sodium per nm of line width')
    print('  T K; black body W/(m2 sr nm) at 610, 550, 465 nm; soot light cd/m2 per m, as linear Rec.709 red, green, blue; the same as luminance; sodium luminance cd/m2 per nm')
    for T in (1400, 1600, 1800, 2000, 2200, 2400, 2600, 2800, 3000):
        v = P.xyz(P.soot_k(P.LAM, 1e-3)*P.planck(P.LAM, float(T))); c = M709@v; print(f"    {T} "+' '.join(f"{P.planck(l, float(T)):.3g}" for l in (610., 550., 465.))+' | '+' '.join(f"{x:.3g}" for x in c)+f" | {v[1]:.3g} | {lum589(float(T)):.3g}")
    na = 683*P.cmf(np.array([589.3]))[:, 0]; print('  sodium, Rec.709 per cd/m2: '+' '.join(f"{x:.2f}" for x in M709@(na/na[1]))+'; line width nm for columns 1e15 to 1e18 atoms/m2: '+', '.join(f"{float(P.na_width(np.array(10.**k))):.3g}" for k in (15, 16, 17, 18)))
    tk = P.Table('LOX/RP-1'); ck = build('kerosene')
    f_ = ck['Fv']*(ch['Dt']/ck['Dt'])**2; ck = P.chamber(*RP, 2.27, PC, EPS, f_, 'HC', .975, film=.10); Fk = f_-PA*ck['Ae']; K1 = jet('kerosene', De, tk, 1., 2.27); kx = K1['ex']
    for nm, o in (('alcohol', J1), ('kerosene', K1)):
        e = o['ex']; f = FUELS[nm]; fb = lambda y: float(P.unburned(y, e.Yst))
        print(f"  {nm}, mixed with air at 1 atm: exhaust share, mean K, unburned K, kg/m3, soot g/m3, sodium 1/m3, heat released MJ per kg of mixture (stoichiometric share {e.Yst:.3f}, heat {e.heat()/1e6:.2f} MJ/kg of exhaust)")
        for y in (1., .9, .8, .7, .6, .5, .4, .3, .2, .1):
            T = float(np.interp(y, o['fl']['yt'], o['fl']['Tt'])); ro = float(np.interp(y, o['fl']['yt'], o['fl']['rt'])); sb = min(1., max(.05, 2*y/e.Yst-1)); print(f"    {y:.1f} {T:5.0f} {float(e.state(np.array([y]), False)[0][0]):5.0f} {ro:.3f} {1e3*f['soot'][0]*y*ro*sb:.3g} {f['na']*y*ro/e.M*6.022e23:.2g} {e.heat()/1e6*(y-fb(y)):.2f}")
        xs = np.array([3, 5, 9, 13, 16, 20, 25, 30.])*De; fl = P.jet_field(e, De, xs); print('    along the free jet: x/De, axis m/s, exhaust share, axis K, half-speed radius/De, flow ratio, heat released: '+'; '.join(f"{q['x']/De:.0f}, {q['uc']*e.uj:.0f}, {q['yc']:.2f}, {q['T'][0]:.0f}, {(max(0., .5*e.Dj*(1-q['x']/fl['xc']))*De+q['b'])/De:.2f}, {q['ent']:.2f}, {100*q['burned']:.0f}%" for q in fl['st']))
    LK = sound(Fk, kx.uj, De, 60., 60.); LAa = S['LT']['A'][n]
    head('the same engine with kerosene'); print(f"  thrust {Fk/1e3:.1f} kN, {ck['mdot']:.1f} kg/s, sea-level I {Fk/ck['mdot']/g0:.0f} s; exit Mach {kx.Me:.2f}, {K1['pe']:.2f} atm, {kx.Te:.0f} K, expanded {kx.Mj:.2f}, {kx.uj:.0f} m/s, {kx.Tj:.0f} K, chamber {kx.Tc:.0f} K; cell {K1['cell']/De:.2f} De, first spot {K1['spots'][0][0]/De:.2f}, in the gap {sum(a < h for a, *_ in K1['spots'])}, core {K1['xc']/De:.1f} De, tip {K1['xf']/De:.1f} De, hottest {K1['hot']:.0f} K, at the plate air {K1['ent']-1:.2f}, burned {100*K1['burned']:.0f}%")
    ik = K1['I_free']+K1['I_s']; print(f"  free jet {K1['I_free'][1]:.3g} cd, strike {K1['I_s'][1]:.3g} cd at {K1['L_s'][1]:.3g} cd/m2, {K1['T_r']:.0f} K at rest and {K1['T_s']:.0f} K on average, all {ik[1]:.3g} cd, color {cxy(ik)[0]:.3f}, {cxy(ik)[1]:.3f}; lux "+', '.join(f"{k} {ik[1]/r**2*np.exp(-3.9*r/VIS):.3g}" for k, (r, _) in POS.items())+f"; luminance at 5 De {K1['L5']:.3g}, highest {max(l['L0'][1] for l in K1['ls']):.3g} cd/m2, soot optical depth across {np.interp(5*De, [l['x'] for l in K1['ls']], [l['tau'] for l in K1['ls']]):.2f}; sound at A {esum(LK):.1f} dB, loudest {FB[int(np.argmax(LK))]:.0f} Hz")

    head('shock cells of the worked engine from the flow solution (steady, no air mixed in)')
    q = J1['q']; x, rb, W = P.steady_jet(ex.Me, q, ex.gam, 9.); T_ = W[:, 3]/W[:, 0]/q*ex.Te; u = P.near_axis(rb, W[:, 1])*np.sqrt(R*ex.Te/(q*ex.M)); p, T = P.near_axis(rb, W[:, 3]), P.near_axis(rb, T_); rm = W[:, 3]/np.sqrt(T_/ex.Tj)*P.planck(589.3, T_)/P.planck(589.3, ex.Tj)
    n = rm.shape[1]; y = np.minimum(np.arange(n+1)/n*rb[:, None], .35); w1, w2 = np.diff(y, axis=1), np.diff(y*y, axis=1); side = (rm*w1).sum(1)/w1.sum(1); ar = (rm*w2).sum(1)/w2.sum(1)
    print('  x/De: atm, K, m/s (means within De/8 of the axis), radius of the edge/De, brightness seen from the side over that of the expanded core')
    for xx in np.arange(0., 6.1, .5): j = lambda a_: float(np.interp(xx, x, a_)); print(f"    {xx:.1f}: {j(p):.2f}, {j(T):.0f}, {j(u):.0f}, {j(rb):.3f}, {j(side):.2f}")
    pk = [i for i in P.turns(x, p) if p[i] > 1.03]; nk, bl = P.turns(x, rb, -1, .6), P.turns(x, rb, 1, .6); print('  spots: '+', '.join(f"{x[i]:.2f} De ({p[i]:.2f} atm, {T[i]:.0f} K)" for i in pk)+'; necks: '+', '.join(f"{x[i]:.2f} De ({rb[i]:.3f})" for i in nk)+'; bellies: '+', '.join(f"{x[i]:.2f} De ({rb[i]:.3f})" for i in bl)); xf, rf, Wf = P.steady_jet(ex.Me, q, ex.gam, 1.6, 800); s1 = xf[P.turns(xf, P.near_axis(rf, Wf[:, 3]))[0]]; print(f"  first spot on 800 rings: {s1:.3f} De"); xw, rw, Ww = P.steady_jet(ex.Me, q, ex.gam, 5.5, wall=14.); pw = P.near_axis(rw, Ww[:, 3]); print('  the same if the gas fans out by 14 degrees at the wall, as the nozzle of PRP-M4 does: spots '+', '.join(f"{xw[i]:.2f} De ({pw[i]:.2f} atm)" for i in P.turns(xw, pw) if pw[i] > 1.03)+'; '+', '.join(f"{np.interp(v, xw, pw):.2f} atm at {v:g}" for v in (1., 1.5, 2.5, 3.5, 5.))); mc = float(ar[x < 2*J1['cell']/De].mean()); xc = J1['xc']; core = J1['ls'][0]['L0'][1]*np.pi/4*J1['Dj']*h*(1-h/(2*xc)); print(f"  mean of the core's light over two cells against a jet without cells {mc:.2f}; the core gives about {core:.0f} cd, so the cells add {(mc-1)*core:.0f} cd or {100*(mc-1)*core/(J1['I_free'][1]+J1['I_s'][1]):.0f}% to the total")
    a5 = x < 5.; print(f"  seen from the side: brightest {side[a5].max():.2f} at {x[np.argmax(side*a5)]:.2f} De, darkest after it {side[(x > 1.7) & (x < 3)].min():.2f}")

    head('layout: gap in exit diameters; spots, share burned, air drawn in, free jet cd, strike cd, plate atm at 45 deg, outflow K, m/s, steam kg/s')
    for gp in (4., 6., 9., 12., 15., 19.): o = jet('alcohol', De, tab, 1., MR0, gap_m=gp*De); w_ = water(o, md0, W_DEL*W_TOUCH); print(f"    {gp:.0f}: {sum(a_ < gp*De-.3*De for a_, *_ in o['spots'])}, {100*o['burned']:.0f}%, {o['ent']-1:.2f}, {o['I_free'][1]:.0f}, {o['I_s'][1]:.0f}, {1+(o['p_s']-1)*.5:.1f}, {w_[0]:.0f}, {w_[1]:.0f}, {w_[2]:.0f}")
    head('water delivered kg/s; per kg of exhaust touching; outflow K, m/s, steam, liquid kg/s, m3/s; white until mixed with this much air per kg of exhaust')
    for wd in (0., 57., 90., 120., 150., 180., 240., 360.):
        w_ = water(J1, md0, wd*W_TOUCH); fe = P.fog_end(ex, wd*W_TOUCH/md0, out=(w_[3]/md0, w_[0])); print(f"    {wd:.0f}: {wd*W_TOUCH/md0:.2f}; {w_[0]:.0f}, {w_[1]:.0f}, {w_[2]:.0f}, {w_[3]:.0f}, {w_[4]:.0f}; {fe:.0f}")
    w_ = water(J1, md0, W_DEL*W_TOUCH); da = np.sqrt(4*w_[4]/w_[1]/np.pi)*np.sqrt((J1['ent']*md0+W_DEL*W_TOUCH)/w_[4]/RHOA); print('  outflow speed over its start, by distance (decay of PRP-M21): '+', '.join(f"{d:.0f} m {min(1., 6.2*da/d):.2f}" for d in (5, 10, 20, 50, 100)))
    I = S['I'][n]; print('  light on steam and its luminance, 0.8E/pi: '+', '.join(f"{d:.0f} m {I/d**2:.0f} lux {.8*I/d**2/np.pi:.1f} cd/m2" for d in (3, 5, 10, 20, 40, 100)))

    head('other conditions: exit over outside pressure, expanded Mach, cell/De, spots in the gap, speed, core K, hottest K, light cd, thrust kN, dB at A')
    def cond(nm, mm=1., mr=MR0, pa=1.):
        o = jet('alcohol', De, tab, mm, mr, pa); c0 = tab(MR0, PC, EPS)['cfv'][0]; c1 = tab(mr, PC*mm, o['es'])['cfv'][0]; F = ch['Fv']*mm*c1/c0-pa*PA*At*o['es']; i = o['I_free'][1]+o['I_s'][1]; L = esum(sound(F, o['uj'], o['D'], 60., 60., o['es'] < EPS))
        print(f"    {nm}: {o['q']:.2f}, {o['Mj']:.2f}, {o['cell']/De:.2f}, {sum(a_ < h-.3*De for a_, *_ in o['spots'])}, {o['uj']:.0f}, {o['Tj']:.0f}, {o['hot']:.0f}, {i:.0f}, {F/1e3:.1f}, {L:.0f}")
    for a in (('worked', ), ('stand at 1,200 m, 0.865 atm', 1., MR0, .865), ('0.5 atm', 1., MR0, .5), ('80%', .8), ('60%', .6), ('40%', .4), ('mixture 1.1', 1., 1.1), ('mixture 1.5', 1., 1.5)): cond(*a)

    head('ways to fail'); Tc, Rg = ex.Tc, R/float(ex.r['c']['M'][0]); Vc = S['LS']*At; mu = 1.8*PC*1e5*Vc/(Rg*Tc*.95); td = -.12*np.log(1-mu/(.05*ch['mdot']*.12))
    mu = float(mu); print(f"  hard start: chamber {Vc:.4f} m3; a spike of 1.8 times rated needs {mu:.3f} kg, which has gathered {td*1e3:.0f} ms after the valves open to 5% flow; blast Pa and dB peak at A, B, C: "+'; '.join(f"{q_} kg "+', '.join(f"{P.blast(q_, r_):.0f} ({dB(P.blast(q_, r_)):.0f})" for r_, _ in POS.values()) for q_ in (round(mu, 2), 1., 5.)))
    cs = ch['cs']; tb = .6e-3/np.sqrt(PC/70); TH = S['LS']*cs/(Rg*Tc*.95)
    def need(mm): return P.chug_need(TH/(tb/np.sqrt(mm)))
    lo, hi = .2, 1.
    for _ in range(40): md_ = .5*(lo+hi); lo, hi = (lo, md_) if .25*md_ > need(md_)[0] else (md_, hi)
    fc = need(hi)[1]/(tb/np.sqrt(hi)); f1 = need(1.)[1]/tb; print(f"  chug: needed drop {need(1.)[0]:.3f} at full pressure ({f1:.0f} Hz); with a rated drop of 0.25 the limit is {100*hi:.0f}% and {fc:.0f} Hz; tone at A, B, C "+', '.join(f"{dB(2*RHOA*.1*hi*md0/ex.rj*2*np.pi*fc/(4*np.pi*r_)/np.sqrt(2)):.0f}" for r_, _ in POS.values())+' dB; frequency at 80, 60, 40, 20, 10% of rated pressure '+', '.join(f"{need(a)[1]/(tb/np.sqrt(a)):.0f}" for a in (.8, .6, .4, .2, .1))+' Hz')
    print(f"  the start is below the chug limit until {t[np.argmax(m > hi)]:.2f} s, the shutdown from {t[3000+np.argmax(m[3000:] < hi)]:.2f} s")
    i0 = int(10/.01); T0 = S['wall'](m, S['mf'])[i0]
    def hot(share): T = S['wall'](m[i0:], S['mf'][i0:]*share, T0)[:1900]; g = lambda c_: f"{np.argmax(T > c_)*.01:.2f} s" if (T > c_).any() else 'never'; return f"settles at {T[1500]:.0f} K, past 1,100 K after {g(1100.)}, nickel melts (1,728 K) after {g(1728.)}"
    print(f"  throat: half the coolant flow: {hot(.5)}; 40%: {hot(.4)}; a quarter: {hot(.25)}; none: {hot(0.)}; the film of vapor forms below {100*(S['qw']/S['qb'])**2:.0f}% of the flow; a 2.5 mm steel wall (25 W/mK) would settle at {S['wall'](np.ones(1500), np.full(1500, S['mfr']), T0, 25.)[-1]:.0f} K")
    aC = np.sqrt(ch['r']['c']['gs'][0]*Rg*Tc) if 'gs' in ch['r']['c'] else np.sqrt(1.16*Rg*Tc); Dc = np.sqrt(S['CR'])*ch['Dt']; f1T = .586*aC/Dc; Vj = .8*np.sqrt(2*.25*PC*1e5/856); Sx = .1*Vj/5e-3/f1T; haz = .05/(1+np.exp(-(Sx-.6)/.04)); print(f"  instability: chamber {Dc:.2f} m across, first tangential {f1T:.0f} Hz, second {.972/.586*f1T:.0f}, radial {1.22/.586*f1T:.0f}; index {Sx:.2f} with 5 mm orifices, share of engines unstable in 30 s {100*(1-np.exp(-30*haz)):.2f}%, with 3 mm {.1*Vj/3e-3/f1T:.2f}, {100*(1-np.exp(-30*.05/(1+np.exp(-(.1*Vj/3e-3/f1T-.6)/.04)))):.0f}%")
    om = RPM*2*np.pi/60
    for nm, md_, ro, pv, S_ in (('oxygen', md0*MR0/(1+MR0), 1141., 101.3e3, 28000), ('alcohol', md0/(1+MR0), 856., 5.6e3, 11000)): Y = (om*np.sqrt(md_/ro)/(S_/2733))**(4/3); print(f"  suction at {RPM:,.0f} rpm, {nm}: {Y:.0f} J/kg = {Y*ro/1e3:.0f} kPa above vapor pressure, {(Y*ro+pv)/1e5:.2f} bar at the inlet")
    def starve(a, ramp=0., load=0., t1=14.):
        """The margin falls to a times the rated need, 10 s after the command, within ramp seconds."""
        return fire(t1=t1, suction=lambda t_: 2. if t_ < 10 else a if t_ >= 10+ramp else 1+(a-1)*(t_-10)/ramp, load=load)
    print('  cavitation: inlet margin over the need at rated speed, chamber pressure and speed when settled: '+', '.join(f"{a:.2f} {100*o_[-1, 4]:.0f}% {o_[-1, 5]:.2f}" for a in (.95, .9, .8, .7, .6, .5, .4, .3, .2, .1) for o_ in [starve(a)]))
    for r_ in (0., 2.):
        for w_, a_ in (('both pumps', 0.), ('the oxygen pump only', .57), ('the alcohol pump only', .43)):
            o_ = starve(0., r_, a_); q_ = np.argmax((o_[:, 0] > 10) & (o_[:, 4] < .05)); fast = (o_[:, 0] > 10) & (o_[:, 5] > 1.2); print(f"    margin of {w_} lost within {r_:g} s: flame out {o_[q_, 0]-10:.2f} s after it starts to fall with the shaft at {o_[q_, 5]:.2f}, past 1.2 times rated speed "+(f"{(np.argmax(fast)-q_)*.01:.2f} s later" if fast.any() else 'never'))
    print(f"  mixture trim 1.5% off: one tank empties {30*.015:.2f} s before the other in a 30 s burn; at mixture 0.75: core {jet('alcohol', De, tab, 1., .75)['Tj']:.0f} K; oxygen left alone: no flame")

    head('cases')
    v2 = P.chamber(*AL, 158/128, 218/14.504, 3.42, 290e3, 'HC', .975, film=.10); I2 = (290e3-PA*v2['Ae'])/v2['mdot']/g0
    case('FIR-V1', 'V-2 engine, sea-level specific impulse', I2, 203., .05, 's', '[3]')
    case('FIR-V1', 'Viking engine, sea-level specific impulse, 95% alcohol', (111e3-PA*(e := P.chamber(*E95, 1.5, PC, EPS, 111e3, 'HC', .975, film=.1))['Ae'])/e['mdot']/g0, 92.5e3/(110*.45359)/g0, .05, 's', '[1] [2]')
    case('FIR-V1', 'exit diameter against the published thrusts', De, .473, .05, 'm', '[2]', 'fit')
    v3 = P.chamber(*AL, 1.13, 15.9, 2.83, 290e3, 'HC', .975, film=.10); print(f"  V-2 with the area ratio of PRP-V27, 2.83 at 15.9 bar and MR 1.13: {(290e3-PA*v3['Ae'])/v3['mdot']/g0:.1f} s; its quoted thrust and flow, 55,000 lbf and 286 lb/s: {55000/286:.0f} s")
    ref = fire(dt=.001); g1 = lambda a: a[:, 4].sum()*(a[1, 0]-a[0, 0]); case('FIR-V2', 'pressure impulse of the firing, 10 ms against 1 ms', g1(fire()), g1(ref), .005, 's', 'Analytic'); t9 = lambda a: a[np.argmax(a[:, 4] > .9), 0]; case('FIR-V2', 'time to 90%, 10 ms against 1 ms', t9(fire()), t9(ref), .02, 's', 'Analytic', absolute=True)
    case('FIR-V3', 'cell length, flow solution against the formula, neck to neck', x[nk[1]]-x[nk[0]], J1['cell']/De, .10, 'De', 'Analytic'); case('FIR-V3', 'same, belly to belly', x[bl[1]]-x[bl[0]], J1['cell']/De, .10, 'De', 'Analytic'); case('FIR-V3', 'from the first bright spot to the second, flow solution against the formula', x[pk[1]]-x[pk[0]], J1['cell']/De, .10, 'De', 'Analytic'); case('FIR-V3', 'first bright spot, flow solution against the formula', s1, J1['spots'][0][0]/De, .10, 'De', 'Analytic')
    vx = P.Exhaust(*AL, 158/128, 218/14.504, 3.42); mv = 286*.45359; vj = dict(ex=vx, uj=vx.uj, ent=2.17); wv = water(vj, mv, 900*3.785/60*.998); print(f"  V-2 on the White Sands stand of 1946: {900*3.785/60*.998:.0f} kg/s of water on {mv:.0f} kg/s of exhaust, outflow {wv[0]:.0f} K at {wv[1]:.0f} m/s")
    CASES.append(('FIR-V4', 'V-2 on its stand in 1946: outflow above the 1300 K at which plates fail', 1300., 0., 'K', '[4]', 'design script', 'checked pass' if wv[0] > 1300 else 'checked miss')); print('  FIR-V4   outflow above 1,300 K, where PRP-M21 expects plates to fail; they did: '+CASES[-1][-1].upper())
    th = np.arange(.5, 180., 1.); Lb, _, Lw = P.bands(93e3, ex.uj, De); G_ = np.array([P.listener(93e3, ex.uj, De, 1., a, refl=0., nl=False, T=TA)[0]+P.absorb(FB, TA, .6) for a in th]); wsum = 10*np.log10(((10**(G_/10)).sum(1)*2*np.pi*np.sin(np.radians(th))).sum()*np.radians(1.)); case('FIR-V5', 'sound power summed over bands and directions', wsum, Lw, .5, 'dB', 'Analytic', absolute=True)
    case('FIR-V6', 'heat in the outflow: water warmed and boiled against heat given up', balance(J1, md0), 1., .01, '', 'Analytic')
    ev = S['EV']; at20 = {k: S['OA'][k][n] for k in S['OA']}; ik = (K1['I_free']+K1['I_s'])[1]; w1 = water(J1, md0, W_DEL*W_TOUCH); T_ = lambda c_, w_, v_, tol, u_: case(c_, w_, None, v_, tol, u_, 'This page', 'target')
    for a in (('FIR-V7', 'sea-level thrust at steady burn', 93., .01, 'kN'), ('FIR-V7', 'propellant flow', md0, .01, 'kg/s'), ('FIR-V7', 'exit pressure', J1['pe'], .05, 'atm'), ('FIR-V7', 'expanded jet speed', ex.uj, .03, 'm/s'), ('FIR-V7', 'throat wall, hot side', S['Tw'][n], 10., 'K'),
              ('FIR-V8', 'time from command to 90% of chamber pressure', ev['t90'], .05, 's'), ('FIR-V8', 'pressure at half, after cutoff', ev['half'], .1, 's'), ('FIR-V8', 'pressure at 10%, after cutoff', ev['ten'], .1, 's'), ('FIR-V8', 'impulse after cutoff', ev['imp'], .10, 's of full thrust'),
              ('FIR-V9', 'shock-cell length', J1['cell'], .10, 'm'), ('FIR-V9', 'first bright spot below the lip', J1['spots'][0][0], .10, 'm'), ('FIR-V9', 'bright spots in the gap', 4., 0., ''), ('FIR-V9', 'pressure and temperature within De/8 of the axis and outline of the profile table, to 5 De', 1., .10, 'relative'),
              ('FIR-V10', 'share of afterburning heat released at the plate', J1['burned'], .05, 'absolute'), ('FIR-V10', 'end of afterburning without a deflector', J1['xf']/De, .15, 'De'),
              ('FIR-V11', 'light of jet and strike, alcohol', S['I'][n], .20, 'cd'), ('FIR-V11', 'illuminance at A', S['lux']['A'][n], .20, 'lx'), ('FIR-V11', 'illuminance at B', S['lux']['B'][n], .20, 'lx'), ('FIR-V11', 'illuminance at C', S['lux']['C'][n], .20, 'lx'), ('FIR-V11', 'light of jet and strike, kerosene', ik, .20, 'cd'), ('FIR-V11', 'highest light after cutoff over steady', ev['flash'], .20, ''),
              ('FIR-V12', 'outflow temperature', w1[0], 10., 'K'), ('FIR-V12', 'outflow speed', w1[1], .10, 'm/s'), ('FIR-V12', 'steam made', w1[2], .05, 'kg/s'),
              ('FIR-V13', 'overall level at A', at20['A'], 2., 'dB'), ('FIR-V13', 'overall level at B', at20['B'], 2., 'dB'), ('FIR-V13', 'overall level at C', at20['C'], 2., 'dB'), ('FIR-V13', 'overall level inside the bunker, glazed slits', at20['bunker'], 2., 'dB'), ('FIR-V13', 'each one-third-octave band from 31.5 Hz to 8 kHz at A, B and C', 0., 3., 'dB from the table'),
              ('FIR-V14', 'delay of sound at A', 60/C0, .02, 's'), ('FIR-V14', 'delay of sound at C', 1000/C0, .02, 's'), ('FIR-V14', 'skewness of the pressure rate at A', skew(ex.uj, 60.), .30, ''),
              ('FIR-V15', 'light and sound with all valves shut', 0., 0., ''), ('FIR-V15', 'the same firing at 1x and 10x, difference in every column of the file', 0., 0., '')): T_(*a)
    k_ = {c_: sum(1 for q_ in CASES if q_[-1] == c_) for c_ in ('checked pass', 'checked miss', 'fit', 'target')}; print('  '+', '.join(f"{a} {b}" for a, b in k_.items()))


def balance(o, md):
    """Enthalpy and kinetic energy out of the bucket over enthalpy in, both measured from the cold mixture."""
    a = o['ent']-1; r = W_DEL*W_TOUCH/md; T, u, st, lq, _ = water(o, md, W_DEL*W_TOUCH); e = o['ex']; n = e.complete(1/(1+a))*(1+a); T0 = np.array([298.15]); hh = lambda T_, n_: R*T_*(n_*e.g.th(np.array([T_]))[1][0]).sum()
    q_in = e.h0+a*e.ha-hh(298.15, n)-.5*(1+a+r)*u*u; warm = hh(T, n)-hh(298.15, n); hv = e.hs(np.array([T]), 'H2O')[0]-e.hs(T0, 'H2O')[0]; wat = (r-lq/md)/18.015e-3*(44.0e3+hv)+lq/md/18.015e-3*75.4*(T-298.15)+r/18.015e-3*75.4*10.; return (warm+wat)/q_in


# ================================================================ main routine
def main():
    ch = build(); De, At, md0 = ch['De'], ch['At'], ch['mdot']; tab = P.Table('LOX/ethanol 75%'); h = GAP*De
    head('the engine')
    print(f"  thrust {ch['F']/1e3:.1f} kN at sea level, {ch['Fv']/1e3:.1f} kN in vacuum; {md0:.1f} kg/s ({md0*MR0/(1+MR0):.1f} oxygen, {md0/(1+MR0):.1f} alcohol); I {ch['I']:.1f} s, vacuum {ch['Iv']:.1f} s; throat {ch['Dt']:.3f} m, exit {De:.3f} m, gap {h:.2f} m")
    To = 666.-P.tw(.37, 1690., 666., 1.30, 18.)/1690.; Ft = TURBINE*np.sqrt(1.3*1690*.3/1.3*To/1.6)*(2+1/2.6)     # what the turbine's gas pushes with at Mach 2 (PRP-M5)
    print(f"  the turbine's {TURBINE} kg/s counted too: I {ch['F']/(md0+TURBINE)/g0:.1f} s; with the {Ft/1e3:.2f} kN of its exhaust {(ch['F']+Ft)/1e3:.1f} kN and {(ch['F']+Ft)/(md0+TURBINE)/g0:.1f} s")
    J1 = jet('alcohol', De, tab, 1., MR0); ex = J1['ex']; print(f"  exit: Mach {ex.Me:.2f}, {J1['pe']:.3f} atm, {ex.Te:.0f} K, {ex.ue:.0f} m/s; fully expanded Mach {ex.Mj:.2f}, {ex.uj:.0f} m/s, {ex.Tj:.0f} K; lip margin against separation {J1['marg']:.2f}")
    for n_, f_ in FUELS.items(): x_ = P.Exhaust(*f_['pair'], f_['mr'], PC, EPS); print(f"  packet at steady burn, {n_}: exponent {x_.gam:.3f}, gas constant {R/x_.M:.0f} J/(kg K), soot {f_['soot'][0]:g}, moles "+', '.join(f"{k} {v:.3f}" for k, v in x_.x.items() if v > .004))
    Ae = (110.3e3-92.5e3)/PA; print(f"  published thrusts 92.5 and 110.3 kN: exit area {Ae:.3f} m2, diameter {np.sqrt(4*Ae/np.pi):.3f} m; published sea-level specific impulse 179.6 s is {92.5e3/179.6/g0:.1f} kg/s, the pump delivery of 110 lb/s is {110*.45359:.1f} kg/s and {92.5e3/(110*.45359)/g0:.0f} s")
    e95 = P.chamber(*E95, 1.5, PC, EPS, 111e3, 'HC', .975, film=.1); x95 = P.Exhaust(*E95, 1.5, PC, EPS); print(f"  the same engine with 95% alcohol at MR 1.5: sea-level I {(111e3-PA*e95['Ae'])/e95['mdot']/g0:.1f} s, exit {x95.Te:.0f} K, chamber {x95.Tc:.0f} K against {ex.Tc:.0f} K")
    print('  exit pressure from the published thrusts: '+', '.join(f"{pc:.0f} bar {np.interp(92.5e3, *(lambda e, r: ((r['cfv']*.985*pc*1e5-PA*e)*Ae/e, r['pepc']*pc/1.01325))(*(lambda e: (e, tab(1.3, pc, e)))(np.linspace(7, 2, 60)))):.2f} atm" for pc in (12., 14., 16., 18., 20., 22.)))

    # ------------------------------------------------ grid of outside states, then the 10 ms run
    MG = np.array([.075, .1, .13, .17, .22, .27, .32, .4, .5, .6, .7, .8, .9, 1., 1.1]); RG = np.array([.75, 1.05, 1.3, 1.6, 2.])
    G = [[jet('alcohol', De, tab, m, r) for r in RG] for m in MG]
    def grid(fn): return np.array([[fn(o) for o in row] for row in G], float)
    def at(A, m, r):
        """Bilinear in chamber pressure and mixture ratio; below the first row, in proportion to flow."""
        i = np.clip(np.searchsorted(MG, m)-1, 0, len(MG)-2); j = np.clip(np.searchsorted(RG, r)-1, 0, len(RG)-2); a = np.clip((m-MG[i])/(MG[i+1]-MG[i]), 0, 1); b = np.clip((r-RG[j])/(RG[j+1]-RG[j]), 0, 1)
        return (1-a)*((1-b)*A[i, j]+b*A[i, j+1])+a*((1-b)*A[i+1, j]+b*A[i+1, j+1])
    t, uo, uf, ut, m, s = fire().T; mr = np.where(m > 0, np.clip(MR0*uo/np.maximum(uf, 1e-3), .75, 2.), 0.)
    cs0 = tab(MR0, PC, EPS)['cstar'][0]; cs = tab(np.clip(mr, .7, 2.), np.maximum(PC*m, 1.), EPS)['cstar']; md = md0*m*cs0/cs; mo, mf = md*mr/(1+np.where(mr > 0, mr, 1)), md/(1+mr); mo[mr == 0] = 0.; mf[mr == 0] = 0.
    es = at(grid(lambda o: o['es']), m, mr); As = es*At; q0 = tab(np.clip(mr, .7, 2.), np.maximum(PC*m, 1.), es); kF = (FSL+PA*ch['Ae'])/(PC*1e5*At*tab(MR0, PC, EPS)['cfv'][0]); F = np.maximum(0., np.where(PC*m > SONIC*1.01325, PC*m*1e5*At*q0['cfv']*kF-PA*As, md*at(grid(lambda o: o['uj']), m, mr))); F[m <= 0] = 0.
    on = (m > .01).astype(float); lo = np.minimum(1., m/MG[0]); up = int(np.argmax(m)); J = {k: at(grid(f), m, mr)*on for k, f in dict(uj=lambda o: o['uj'], Me=lambda o: o['Me'], pe=lambda o: o['pe'], Te=lambda o: o['Te'], D=lambda o: o['D'], Mj=lambda o: o['Mj'], cell=lambda o: o['cell'], xc=lambda o: o['xc'], xf=lambda o: o['xf'], Dj=lambda o: o['Dj'], burned=lambda o: o['burned'], ps=lambda o: o['p_s'], hot=lambda o: o['hot']).items()}
    lg = lambda f: np.exp(at(np.log(np.maximum(grid(f), 1e-3)), m, mr))*lo*on; Ifree, Is = lg(lambda o: o['I_free'][1]), lg(lambda o: o['I_s'][1])
    # spots at 1.3 only, as functions of chamber pressure
    sx = np.array([[(row[2]['spots']+[(np.nan, 1, 1, np.nan)]*4)[k][0] for k in range(4)] for row in G]); sb = np.array([[(row[2]['spots']+[(np.nan, 1, 1, np.nan)]*4)[k][3] for k in range(4)] for row in G]); full = m > .12
    X = np.array([np.where(full, np.interp(m, MG, np.nan_to_num(sx[:, k])), np.nan) for k in range(4)]); B = np.array([np.where(full, np.interp(m, MG, np.nan_to_num(sb[:, k])), np.nan) for k in range(4)]); X = np.where((X > 0) & (X < h), X, np.nan); NS = np.where(full, np.round(np.interp(m, MG, [sum(q_[0] < h for q_ in row[2]['spots']) for row in G])), 0)
    # leftover alcohol: 0.3 kg/s at valve closure, falling with a time constant of 1.5 s; flame of 1.2 MW per m3, 1,700 K, exhaust share 0.3
    tz = T_CUT+3.2; dr = np.where(t >= tz, .3*np.exp(-(t-tz)/1.5), 0.); Vf = dr*20e6/1.2e6; wd = (4*Vf/np.pi/2)**(1/3); kf = P.SOOT/550e-9*1e-4*.3*.21; Ires = P.bbY(np.array(1700.))[1]*(1-np.exp(-kf*wd))*2*wd*wd
    Ires = Ires+np.where((t < .3) & (t >= .05), 50., 0.); I = Ifree+Is+Ires
    lux = {k: I/r**2*np.exp(-3.9*r/VIS) for k, (r, _) in POS.items()}
    # water and steam against chamber pressure at rated mixture
    wg = np.array([water(row[2], md0*mm, W_DEL*W_TOUCH) for row, mm in zip(G, MG)]); wt = lambda k: np.interp(m, np.concatenate([[0], MG]), np.concatenate([[(TA, 0, 0, W_DEL*W_TOUCH, 0)[k]], wg[:, k]])); Tout, uout, steam = wt(0), wt(1), wt(2)
    # throat wall: nickel 2.5 mm
    CR, LS = 3., 1.; tw_, kw, rw, cw = 2.5e-3, 60., 8900., 520.; v = 15.; Tc_ = ex.Tc; qr, Qw = P.heat(ch, CR, LS, 850., EPS); c = ch['r']['c']; gf = c['cpf'][0]/(c['cpf'][0]-R/c['M'][0]); TB = np.log([1.013, 10., 16., 20., 26., 30.]), [352.9, 426.3, 446.2, 456.4, 469.2, 476.5]; Taw = Tc_*(1+(4*gf/(9*gf-5))**(1/3)*(gf-1)/2)/(1+(gf-1)/2)*(1-.7*.1); hgr = qr/(Tc_*(1+(4*gf/(9*gf-5))**(1/3)*(gf-1)/2)/(1+(gf-1)/2)-850.)
    mfr = md0/(1+MR0); g_f = mfr/(856*np.pi*(ch['Dt']+2*tw_)*v); Re = 856*v*2*g_f/9e-4; hcr = .023*.25/(2*g_f)*Re**.8*12**.4; Qw *= 1-1.1*.1; Tco = 293+.5*Qw/(mfr*3200)
    def wall(m, mf, T=293., kw=kw):
        """PRP-M6. The coolant side can't pass 5 K above the boiling point at the jacket's pressure (26 bar when rated) until the flux passes burnout; then a film of vapor cuts the wall off."""
        out = np.zeros(len(m)); film = False; C = rw*cw*tw_/.01
        for i in range(len(m)):
            hg = hgr*max(m[i], 0)**.8; hc = hcr*max(mf[i]/mfr, 0.)**.8+50.+(800*np.exp(-(t[i]-tz)/1.5) if t[i] > tz else 0.); Tg = Taw if m[i] > .01 else T; Tk = Tco if mf[i] > .1 else 330.; G2 = 1/(tw_/kw+1/hc)
            if mf[i] > .1:
                Tb = np.interp(np.log(max(26*m[i], 1.013)), *TB)+5.; q = G2*(T-Tk); boil = Tk+q/hc > Tb
                if boil: G2, Tk = kw/tw_, Tb; q = G2*(T-Tb)
                film = film or q > 15e6*np.sqrt(v*mf[i]/mfr/20)
            if film: G2, Tk = 50., Tco
            T = (C*T+hg*Tg+G2*Tk)/(C+hg+G2); out[i] = T
        return out
    Tw = wall(m, mf); qw = hgr*(Taw-Tw[2000]); qb = 15e6*np.sqrt(v/20)
    head('throat'); print(f"  heat flux {qw/1e6:.2f} MW/m2 with film cooling at the settled wall ({qr/1e6:.1f} without film at 850 K), burnout {qb/1e6:.2f}; driving temperature {Taw:.0f} K, coolant side {Tw[2000]-qw*tw_/kw:.0f} K; heat to coolant {Qw/1e6:.2f} MW, coolant {v:.0f} m/s in a gap of {1e3*g_f:.2f} mm, warmed by {Qw/(mfr*3200):.0f} K in all, coefficients {hgr:.0f} and {hcr:.0f} W/m2K; hot side {Tw[int(20/.01)]:.0f} K, highest {Tw.max():.0f} K, 90% of its rise after {t[np.argmax(Tw > 293+.9*(Tw.max()-293))]:.1f} s")

    # ------------------------------------------------ sound against time
    Ls = {k: np.array([sound(max(1., np.interp(mm, m[:up+1], F[:up+1])), G[i][2]['uj'], G[i][2]['D'], r, th, G[i][2]['es'] < EPS-1e-6) for i, mm in enumerate(MG)]) for k, (r, th) in POS.items()}
    def listen(k):
        # below SONIC times the outside pressure the roar fades with the pressure as PRP-M23 says, from the spectrum it has there
        r = POS[k][0]; mm = np.interp(t-r/C0, t, m, left=0.); q = np.maximum(mm, SONIC*1.01325/PC); L = np.array([np.interp(q, MG, Ls[k][:, b]) for b in range(len(FB))]).T+30*np.log10(np.maximum(mm/q, 1e-9))[:, None]; L[mm < .001] = -20.; return L
    LT = {k: listen(k) for k in POS}; LT['bunker'] = inside(LT['B'], True); OA = {k: np.maximum(esum(v), 0) for k, v in LT.items()}

    # ------------------------------------------------ steady table
    n = int(20/.01); head('steady burn, 20 s after the command')
    w1 = water(J1, md0, W_DEL*W_TOUCH); print(f"  chamber {PC*m[n]:.2f} bar, {md[n]:.1f} kg/s, MR {mr[n]:.2f}, thrust {F[n]/1e3:.1f} kN; free jet {Ifree[n]:.0f} cd, strike {Is[n]:.0f} cd at {J1['L_s'][1]:.0f} cd/m2, {J1['T_r']:.0f} K at rest, {J1['T_s']:.0f} K at the mean {J1['p_m']:.2f} atm over {J1['A_s']:.3f} m2, all {I[n]:.0f} cd; undisturbed jet without a deflector {J1['I_all'][1]:.0f} cd; color free jet {cxy(J1['I_free'])[0]:.3f}, {cxy(J1['I_free'])[1]:.3f}, strike {cxy(J1['I_s'])[0]:.3f}, {cxy(J1['I_s'])[1]:.3f}")
    print('  lux: '+', '.join(f"{k} {lux[k][n]:.3g}" for k in POS)+f"; luminance at 5 De {J1['L5']:.0f} cd/m2; bright spots (m, De, T ratio, p ratio, brightness): "+'; '.join(f"{a:.2f}, {a/De:.2f}, {b:.3f}, {c_:.2f}, {d:.1f}" for a, b, c_, d in J1['spots']))
    print(f"  spots in the gap {sum(a < h for a, *_ in J1['spots'])}; cell {J1['cell']:.2f} m = {J1['cell']/De:.2f} De; core {J1['xc']/De:.1f} De, flame tip {J1['xf']/De:.1f} De; at the plate air drawn in {J1['ent']-1:.2f}, afterburned {100*J1['burned']:.0f}%")
    print(f"  plate: {J1['p_s']:.2f} atm at rest, {1+(J1['p_s']-1)*np.sin(np.radians(DELTA))**2:.2f} atm on a {DELTA:.0f} deg face, normal force {md0*ex.uj/1e3*np.sin(np.radians(DELTA)):.0f} kN; outflow {w1[0]:.0f} K, {w1[1]:.0f} m/s, steam {w1[2]:.0f} kg/s, liquid {w1[3]:.0f} + {W_DEL*(1-W_TOUCH):.0f} kg/s that never touched, {w1[4]:.0f} m3/s")
    head('one-third-octave bands at steady burn, dB, '+' '.join(f"{b:.3g}" for b in FB[12:]))
    for k in LT: print(f"  {k}: overall {OA[k][n]:.1f}; "+' '.join(f"{x_:.0f}" for x_ in LT[k][n][12:]))
    ob = inside(LT['B'], False)[n]; print(f"  bunker, open slits: overall {esum(ob):.1f}; "+' '.join(f"{x_:.0f}" for x_ in ob[12:]))
    print('  octaves 16 Hz to 8 kHz: '+'; '.join(f"{k} "+' '.join(f"{v_:.0f}" for v_ in octaves(LT[k][n])) for k in LT)+'; open slits '+' '.join(f"{v_:.0f}" for v_ in octaves(ob)))
    print('  loudest band: '+', '.join(f"{k} {FB[int(np.argmax(LT[k][n]))]:.0f} Hz" for k in LT)+'; skewness: '+', '.join(f"{k} {skew(ex.uj, th):.1f}" for k, (r, th) in POS.items())+'; delay: '+', '.join(f"{k} {r/C0:.3f} s" for k, (r, th) in POS.items()))
    head('sound against chamber pressure, at A: share of rated, overall, octaves 16 Hz to 8 kHz, skewness')
    for i, mm in enumerate(MG): print(f"  {mm:.3f}: {esum(Ls['A'][i]):.0f}; "+' '.join(f"{v_:.0f}" for v_ in octaves(Ls['A'][i]))+f"; {skew(G[i][2]['uj'], 60.):.1f}; loudest band {FB[int(np.argmax(Ls['A'][i]))]:.0f} Hz")
    # push of the new gas and of the force on the deflector
    Vd = md*np.interp(m, MG, [P.wet_mix(row[2]['ex'], 1/row[2]['ex'].Yst-1, 0.)[3]/row[2]['ex'].Yst for row in G]); sm = lambda a: np.convolve(np.pad(a, 5, 'edge'), np.ones(11)/11, 'valid')
    print('  push at start and pull at shutdown, Pa: '+', '.join(f"{k} {p_.max():+.1f} ({dB(p_.max()/np.sqrt(2)):.0f} dB) and {p_.min():+.1f}" for k, p_ in ((k, 2*(RHOA/(4*np.pi*r)*np.gradient(sm(Vd), .01)+np.cos(np.radians(th))/(4*np.pi*r*C0)*np.gradient(sm(F), .01))) for k, (r, th) in POS.items())))

    # ------------------------------------------------ events
    head('events'); i9 = np.argmax(m > .9); ic = int(T_CUT/.01); after = lambda c_: t[ic+np.argmax(m[ic:] < c_)]; k1 = np.argmax(PC*m > SONIC*1.01325); kfull = np.argmax((es > EPS-1e-3) & (m > .1)); pk = ic+int(np.argmax(I[ic:])); ps_ = int(np.argmax(I[:200]))
    print(f"  first flow {t[np.argmax(m > 0)]:.2f} s, sonic throat {t[k1]:.2f} s, nozzle flows full {t[kfull]:.2f} s at {100*m[kfull]:.0f}%, 90% {t[i9]:.2f} s, highest {100*m[:300].max():.1f}% at {t[int(np.argmax(m[:300]))]:.2f} s; start flash {I[ps_]:.0f} cd at {t[ps_]:.2f} s")
    kk = ic+np.argmax(es[ic:] < EPS-1e-3); print(f"  cutoff {T_CUT:.0f} s: 90% {after(.9):.2f}, half {after(.5):.2f}, separates {t[kk]:.2f}, 10% {after(.1):.2f}, none {after(.001):.2f}; impulse after cutoff {F[ic:].sum()*.01/FSL:.2f} s of full thrust, pressure summed over time {m[ic:].sum()*.01:.2f} s; flash {I[pk]:.0f} cd at {t[pk]:.2f} s, {I[pk]/I[n]:.1f} times steady; leftover flame {Ires[int(tz/.01)+1]:.0f} cd at {tz:.1f} s, {Ires[int(tz/.01)+300]:.0f} cd 3 s later, {wd[int(tz/.01)+1]:.2f} m and {wd[int(tz/.01)+300]:.2f} m wide, twice as tall")
    print('  sound first and last heard: '+', '.join(f"{k} {.3+r/C0:.2f} and {after(.001)+r/C0:.2f} s" for k, (r, _) in POS.items())+f"; propellant burned {md.sum()*.01:.0f} kg: oxygen {mo.sum()*.01:.0f}, alcohol {mf.sum()*.01:.0f}; steam {steam.sum()*.01/1e3:.2f} t")
    print('  during start and shutdown: t, % pressure, MR, thrust kN, separation area ratio, radius m, exit atm, cell m, spots in the gap, core m, light cd, lux A, sound A, C, steam kg/s, outflow K, m/s, wall K')
    for tt in (.35, .5, .6, .7, .8, .9, 1.0, 1.1, 1.3, 2., 20., 30.3, 30.6, 30.9, 31.2, 31.6, 32., 32.4, 32.8, 33.2, 34., 36., 38.):
        i = int(round(tt/.01)); print(f"   {tt:5.2f} {100*m[i]:4.0f} {mr[i]:.2f} {F[i]/1e3:5.1f} {es[i]:.2f} {.5*J['D'][i]:.3f} {J['pe'][i]:.2f} {J['cell'][i]:.2f} {int(NS[i])} {J['xc'][i]:4.1f} {I[i]:7.0f} {lux['A'][i]:6.2f} {OA['A'][i]:4.0f} {OA['C'][i]:4.0f} {steam[i]:4.0f} {Tout[i]:5.0f} {uout[i]:4.0f} {Tw[i]:4.0f}")

    # ------------------------------------------------ reference file
    hd = ['t_s', 'valve_oxygen', 'valve_alcohol', 'valve_turbine', 'shaft_speed', 'pc_bar', 'flow_oxygen_kg_s', 'flow_alcohol_kg_s', 'mixture_ratio', 'thrust_kN', 'throat_wall_K', 'exit_pressure_atm', 'exit_mach', 'exit_T_K', 'jet_radius_at_nozzle_m', 'separated_1_yes',
          'expanded_mach', 'expanded_speed_m_s', 'cell_m', 'neck_radius_m', 'core_m', 'flame_tip_m', 'hottest_K', 'spots_in_gap', 'spot1_m', 'spot2_m', 'spot3_m', 'spot4_m', 'spot1_brightness', 'spot2_brightness', 'spot3_brightness', 'spot4_brightness', 'light_jet_cd', 'light_strike_cd', 'light_other_cd', 'lux_A_60m', 'lux_B_150m', 'lux_C_1000m',
          'plate_pressure_atm', 'steam_kg_s', 'outflow_K', 'outflow_m_s', 'crackle_A']+[f"dB_{k}" for k in LT]+[f"dB_{k}_{o_:.0f}Hz" for k in ('A', 'B', 'C', 'bunker') for o_ in (31.5, 63, 125, 250, 500, 1000, 2000, 4000)]
    mjA = .7*np.interp(t-POS['A'][0]/C0, t, J['uj'], left=0.)/C0; crA = 10*np.exp(-.04)*np.clip((mjA-1)/2, 0, 1); octs = {k: np.maximum(octaves(LT[k], 15)[:8].T, 0) for k in LT}
    cols = [(t, 3), (uo, 3), (uf, 3), (ut, 3), (s, 3), (PC*m, 2), (mo, 2), (mf, 2), (mr, 2), (F/1e3, 1), (Tw, 0), (J['pe'], 2), (J['Me'], 2), (J['Te'], 0), (.5*J['D'], 3), (((es < EPS-1e-3) & (m > .01)).astype(int), 0), (J['Mj'], 2), (J['uj'], 0), (J['cell'], 2), (.5*J['Dj'], 3), (J['xc'], 2), (J['xf'], 2), (J['hot'], 0), (NS, 0)]
    cols += [(X[k], 2) for k in range(4)]+[(np.where(np.isfinite(X[k]), B[k], np.nan), 1) for k in range(4)]+[(Ifree, 0), (Is, 0), (Ires, 0), (lux['A'], 3), (lux['B'], 4), (lux['C'], 5), (J['ps'], 2), (steam, 0), (Tout, 0), (uout, 0), (crA, 1)]+[(OA[k], 0) for k in LT]+[(octs[k][:, j], 0) for k in ('A', 'B', 'C', 'bunker') for j in range(8)]
    keep = [i for i in range(len(t)) if t[i] <= 1.5 or (1.5 < t[i] <= 4.5 and i % 10 == 0) or (4.5 < t[i] < 29.95 and i % 100 == 0) or (29.95 <= t[i] <= 33.4 and i % 2 == 0) or (33.4 < t[i] and i % 20 == 0)]
    fm = lambda v_, d: '' if not np.isfinite(v_) else f"{v_:.{d}f}"; path = os.path.join(HERE, '..', 'reference', 'first-static-firing.csv')
    with open(path, 'w', encoding='utf-8') as fo:
        fo.write(','.join(hd)+'\n')
        for i in keep: fo.write(','.join(fm(c_[i], d) for c_, d in cols)+'\n')
    print(f"  wrote {len(keep)} rows of {len(hd)} columns, {os.path.getsize(path)/1e3:.0f} kB")
    more(dict(ch=ch, tab=tab, J1=J1, G=G, MG=MG, t=t, m=m, md=md, mf=mf, F=F, I=I, lux=lux, OA=OA, LT=LT, n=n, wall=wall, qw=qw, qb=qb, mfr=mfr, Tw=Tw, De=De, At=At, md0=md0, after=after, qr=qr, Qw=Qw, h=h, CR=CR, LS=LS, EV=dict(t90=t[i9], half=after(.5)-T_CUT, ten=after(.1)-T_CUT, imp=F[ic:].sum()*.01/FSL, flash=I[pk]/I[n])))
    if '--cases' in sys.argv:
        print('id,quantity,expected,tolerance,unit,source,venue,status')
        for c_ in CASES: print(','.join(f'"{v_}"' if isinstance(v_, str) and ',' in v_ else f'{v_:.6g}' if isinstance(v_, float) else str(v_) for v_ in c_))


if __name__ == '__main__':
    main(); print(f"\n{time.time()-T00:.1f} s")
