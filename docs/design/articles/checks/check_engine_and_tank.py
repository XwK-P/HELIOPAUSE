"""Every number that docs/design/articles calls its own: the supplied engine and its two tanks, what each parameter
costs, the designs that don't close, what a test teaches, and the hours of work.

This is evidence for the design, not game code. Combustion, contour, heat flux, chug and separation are the functions
of docs/simulation/checks/check_02_propulsion.py, read from that file, so the two can't disagree. The prices marked
[S] are those of simulation document 02, PRP-M2 to PRP-M11.

Run: python check_engine_and_tank.py     needs numpy and scipy. About 40 seconds.
"""
import math
import os
import sys
import types
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SIM = os.path.join(HERE, '..', '..', '..', 'simulation', 'checks', 'check_02_propulsion.py')
P = types.ModuleType('prp02')
P.__file__ = SIM
exec(compile(open(SIM, encoding='utf-8').read().split('\ndef main():')[0], SIM, 'exec'), P.__dict__)
g0, PA, pi, RU = P.g0, P.PA, np.pi, 8314.46

TAB = P.Table('LOX/ethanol 75%')
FUEL, OXID = P.Table.PAIRS[TAB.name][:2]; BEST = 1.52               # its best mixture ratio, from the table of PRP-M1
OX = dict(rho=1141., pv=101.3e3, S=(28000., 35000.))
AL = dict(rho=856., pv=5.6e3, S=(11000., 25000.), cp=3200., mu=9e-4, k=.25)
BOIL = np.log([float(r.split(',')[1]) for r in open(os.path.join(HERE, '..', '..', '..', '..', 'oracles', 'stand', 'liquids', 'ethanol75.csv')).read().split('viscosity_Pa_s\n')[1].split('\n\n')[0].split()]), 1/np.linspace(260, 480, 23)


def boiling(p):
    """Boiling point of the alcohol at p Pa: ln p against 1/T between the points of the game's file, and straight on past its end at 32 bar."""
    x, y = BOIL; u = np.log(p)
    return 1/(np.interp(u, x, y) if u < x[-1] else y[-1]+(u-x[-1])*(y[-1]-y[-2])/(x[-1]-x[-2]))


# conductivity W/mK, density kg/m3, limit K (PRP-M6), yield MPa against K [S; the last point, where nothing is left, is ours]
WALL = {'nickel': (60., 8900., 1100., [300, 500, 600, 700, 800, 900, 1000, 1300], [148, 148, 131, 112, 92, 62, 40, 0]),
        'copper-chromium': (330., 8900., 800., [300, 500, 600, 700, 800, 1000], [250, 200, 170, 130, 80, 0]),
        'steel-304l': (25., 7900., 1100., [300, 500, 600, 700, 800, 900, 1000, 1200, 1400], [205, 162, 148, 138, 129, 116, 103, 62, 0])}
BUILD = {'sturdy': (1.6, 1.8, 1.20, .8), 'conventional': (1.0, 1.5, 1.15, 1.0), 'light': (.53, 1.35, 1.10, 1.4)}  # [S]: k_tech, bursts at, shaft bursts at; ours: work
LATER = dict(kl=.20, eta=(.75, .73), least=8., inlet=3e5, s=1)      # PRP-M4 on conventional and light engines: lines and valve, pump efficiencies, lowest area ratio in the fit, inlet and inducers of the reference pump
EARLY = dict(kl=.03, eta=(.72, .70), least=3.6, inlet=2e5, s=0)     # the same on a sturdy one
DAMP = {'none': (1., 0., 0., 0.), 'baffles': (2., -.005, .03, 0.), 'cavities': (1.5, 0., .01, .02), 'baffles-and-cavities': (3., -.005, .04, .02)}  # [S]

FIRST = dict(wall_material='nickel', damping='none', inducers=False, build='sturdy', chamber_pressure=16., throat_diameter=.240,
             area_ratio=4., mixture_ratio=1.30, contraction_ratio=3.0, characteristic_length=1.0, bell_length=.80, film_cooling=.10,
             wall_thickness=2.5e-3, coolant_speed=15., orifice_diameter=5e-3, injector_drop=.25, pump_inlet_pressure=1.57e5,
             peroxide_time=75.)
N_SENSORS = 21


def shell(Dt, eps, CR, Ls, bell):
    x, r = P.contour(Dt, eps, CR, Ls, bell); ds = np.hypot(np.diff(x), np.diff(r)); rm = .5*(r[1:]+r[:-1])
    return x, ds, rm


def heat_in(bell, *a):
    """P.heat along the bell that is drawn. P.heat itself takes the usual bell of 0.80."""
    usual = P.contour.__defaults__; P.contour.__defaults__ = (bell,)+usual[1:]
    try: return P.heat(*a)
    finally: P.contour.__defaults__ = usual


def engine(heat=1., **kw):
    """One design. `heat` multiplies the gas side's heat transfer, for the bands of the first day."""
    d = {**FIRST, **kw}; o = types.SimpleNamespace(d=d, why=[])
    pc, eps, mr, Dt, phi, CR, Ls = (d[k] for k in ('chamber_pressure', 'area_ratio', 'mixture_ratio', 'throat_diameter', 'injector_drop', 'contraction_ratio', 'characteristic_length'))
    kd, dcs, dm, dfilm = DAMP[d['damping']]; film = d['film_cooling']+dfilm; ktech, burst, over, kwork = BUILD[d['build']]; b = EARLY if d['build'] == 'sturdy' else LATER
    o.eta = min(.975+np.clip(.01*np.log2(5e-3/d['orifice_diameter']), -.01, .01)+.01*(1-np.exp(3*(1-Ls/1.0)))+dcs, .995)     # PRP-M10, PRP-M2
    Fv = 1e5
    for _ in range(40):                                         # the solver takes thrust, the player sets the throat
        ch = P.chamber(FUEL, OXID, mr, pc, eps, Fv, 'HC', o.eta, film=film, tab=TAB); Fv *= (Dt/ch['Dt'])**2
    Fv *= P.eta_div(eps, d['bell_length'])/P.eta_div(eps)
    o.At, o.De, o.mc = pi/4*Dt*Dt, Dt*np.sqrt(eps), ch['mdot']; o.fu = o.mc/(1+mr); o.ox = o.mc-o.fu
    ch['r'] = P.rocket(FUEL, OXID, np.array([ch['mrs'][0]]), pc, eps, True); gas = ch['r']['c']
    Tc, M, cpf = gas['T'][0], gas['M'][0]*1000, gas['cpf'][0]; gf = cpf/(cpf-RU/M); one = P.rocket(FUEL, OXID, np.array([mr]), pc, eps, True)['c']; RT = RU/(one['M'][0]*1000)*one['T'][0]; o.RT = .95*RT; ac = np.sqrt(one['gs'][0]*RT)     # the wall takes the core stream, all later models one stream (PRP-M2)
    # chamber and contour
    o.Dc = Dt*np.sqrt(CR); x, ds, rm = shell(Dt, eps, CR, Ls, d['bell_length']); o.length = x[-1]-x[0]; o.lch = -x[0]; o.lnoz = x[-1]
    Rt, Rc = Dt/2, o.Dc/2; Lc = -x[1]; cone = pi*Lc/3*(Rc*Rc+Rc*Rt+Rt*Rt); o.Vc = Ls*o.At; o.Lmin = cone/o.At
    if o.Lmin > Ls: o.why.append('chamber-too-short')
    o.arc = ds.sum(); area = 2*pi*rm*ds; xm = .5*(x[1:]+x[:-1]); o.Ach, o.Anoz = area[xm < 0].sum(), area[xm > 0].sum()
    # coolant passage at the throat [S]
    kw_, rw, o.Tlim, TY, FY = WALL[d['wall_material']]; tw, v = d['wall_thickness'], d['coolant_speed']
    h = o.fu/(AL['rho']*v*pi*(Dt+2*tw)); o.gap = h; Re = 2*AL['rho']*v*h/AL['mu']; o.leff = ((Dt/(2*rm))**2*ds).sum(); fr = .11*(100/Re+5e-6/(2*h))**.25; o.pj = .5*AL['rho']*v*v*(3+fr*o.leff/(2*h))
    if h < .5e-3: o.why.append('passage-too-narrow')
    # pumps, turbine: PRP-M5, PRP-M8, [S]
    p1 = pc*1e5*(1+phi+b['kl']+.21/CR**2); o.pd = p1, p1+o.pj; pin = d['pump_inlet_pressure']
    if pin > .5*pc*1e5: o.why.append('inlet-too-high')
    def power(pd, p_in): return sum(m*(p-p_in)/(q['rho']*eta) for m, p, q, eta in zip((o.ox, o.fu), pd, (OX, AL), b['eta']))
    s = 1 if d['inducers'] else 0
    def limits(pd, p, s):
        """The speeds in rad/s that suction, the shape of the wheel and the fastest pump known allow, oxygen then alcohol (PRP-M8)."""
        return [((max(p-q['pv'], 0)/q['rho']/1.3)**.75*q['S'][s]/2733/np.sqrt(m/q['rho']), (max(p_-p-1e5, 0)/q['rho'])**.75/np.sqrt(m/q['rho']), 1e5*pi/30) for q, m, p_ in ((OX, o.ox, pd[0]), (AL, o.fu, pd[1]))]
    speed = lambda *a: min(min(x) for x in limits(*a))
    o.power = power(o.pd, pin+1e5); o.omega = speed(o.pd, pin, s); o.rpm = o.omega*30/pi; lim = limits(o.pd, pin, s); o.wheel = min(x[1] for x in lim) < min(x[0] for x in lim)
    o.need = [q['pv']+q['rho']*(o.omega*np.sqrt(m/q['rho'])/(q['S'][s]/2733))**(4/3) for q, m in ((OX, o.ox), (AL, o.fu))]
    w = P.tw(.37, 1690., 666., 1.30, 18.); o.turbine = o.power/w; To = 666.-w/1690.; Rt_ = 1690*.3/1.3
    o.peroxide = o.turbine*d['peroxide_time']
    It = np.sqrt(1.3*Rt_*To/(1+2*.3))*(2+1/2.6)/g0
    o.Fmain = Fv-PA*o.At*eps; o.F = o.Fmain+o.turbine*It*g0; o.Fv = Fv+o.turbine*It*g0; o.m = o.mc+o.turbine
    o.Isl, o.Iv, o.Imain = o.F/g0/o.m, o.Fv/g0/o.m, o.Fmain/g0/o.mc
    # wall at the throat, PRP-M6: the gas side depends on the wall's temperature, so the two are solved together
    psi = 1+(gf-1)/2; Taw0 = Tc*(1+(4*gf/(9*gf-5))**(1/3)*(gf-1)/2)/psi; Taw = Taw0*(1-.7*film); Tb = o.Tboil = boiling(o.pd[1])
    h850 = heat*P.heat(ch, CR, Ls, 850., eps)[0]/(Taw0-850.); hot = lambda T_: h850*((T_/Tc*psi+1)/(850./Tc*psi+1))**-.68
    Dh = 2*h; Re = AL['rho']*v*Dh/AL['mu']; hc = .023*AL['k']/Dh*Re**.8*(AL['mu']*AL['cp']/AL['k'])**.4

    def throat(t, Tb=Tb):
        """Hot side K, flux W/m2, cold side K and whether the alcohol boils there, for a wall of t."""
        T_ = 850.
        for _ in range(12):
            hg = hot(T_); U = 1/(t/kw_+1/hc); T_ = (hg*Taw+U*Tco)/(hg+U); b_ = Tco+hg*(Taw-T_)/hc > Tb+5
            if b_: T_ = (hg*Taw+kw_/t*(Tb+5))/(hg+kw_/t)
        q_ = hot(T_)*(Taw-T_); return T_, q_, T_-q_*t/kw_, b_
    o.T = 850.
    for _ in range(4):                                          # the heat into the alcohol, with this temperature all along the wall
        o.Tout = 293+heat*heat_in(d['bell_length'], ch, CR, Ls, o.T, eps)[1]*(1-1.1*film)/(o.fu*AL['cp']); Tco = .5*(293+o.Tout); o.T, o.q, cold, o.boils = throat(tw)
    if o.Tout > Tb: o.why.append('coolant-boils-away')
    o.burnout = 15e6*np.sqrt(v/20); yields = lambda T_: max(np.interp(T_, TY, FY), 1e-9)*1e6; o.Tmean = .5*(o.T+cold)
    o.load = o.pd[1]-.57*pc*1e5; o.tmin = max(1e-3, 1.4*o.load*Dt/2/yields(o.Tmean)); o.holds = 2*tw*yields(o.Tmean)/Dt     # the coolant's pressure on the throat, and what this wall holds
    CR0 = float(np.interp(np.log(o.Fv), np.log([5e4, 1e5, 5e6, 7e6]), [4., 2., 2., 1.3])); h0 = .21/CR0**2     # the default engine of PRP-M4: its contraction ratio, discharge pressures and wall
    p0 = (pc*1e5*1.12, pc*1e5*1.46) if b is EARLY else (pc*1e5*(1.40+h0), pc*1e5*(1.60+h0)); o.tdef = 1e-3
    for _ in range(40 if b is EARLY else 0): x_ = throat(o.tdef, boiling(p0[1])); o.tdef = .4*o.tdef+.6*max(1e-3, 1.4*(p0[1]-.57*pc*1e5)*Dt/2/yields(.5*(min(x_[0], o.Tlim)+min(x_[2], o.Tlim))))
    # chug, PRP-M9; tone, PRP-M10
    th = Ls*ch['cs']/o.RT; lag = lambda m: .6e-3*(pc*m/70)**-.5; lo, hi = .02, 2.
    for _ in range(40): md = .5*(lo+hi); lo, hi = (lo, md) if phi*md > P.chug_need(th/lag(md))[0] else (md, hi)
    o.chug = hi; o.fchug = P.chug_need(th/lag(hi))[1]/lag(hi)
    o.f1 = .586*ac/o.Dc; o.S = .1*.8*np.sqrt(2*phi*pc*1e5/AL['rho'])/d['orifice_diameter']/o.f1/kd
    a = pi/4*d['orifice_diameter']**2; o.holes = sum(m/(.8*np.sqrt(2*r_*phi*pc*1e5))/a for m, r_ in ((o.ox, OX['rho']), (o.fu, AL['rho'])))
    if o.holes < 12: o.why.append('too-few-holes')
    # separation at sea level, PRP-M3
    st = TAB(mr, pc, eps); o.sep = st['pepc'][0]*pc*1e5*1.8/PA/P.sep_ratio(st['Me'][0])
    # mass: PRP-M4, the fit times what the drawing changes
    o.fit = 1168*(o.Fv/1e6)**.998*(max(eps, b['least'])/30)**.311*(min(pc, 120.)/100)**-.337*ktech
    def walls(CR_, Ls_, bell_, tw_, pj):
        x_, ds_, rm_ = shell(Dt, eps, CR_, Ls_, bell_); outer = np.maximum(1.4*pj*rm_/515e6, 1e-3); outer[(.5*(x_[1:]+x_[:-1]) > 0) & (rm_ > Dt)] = 1e-3     # thin behind an area ratio of 4
        return (2*pi*rm_*ds_*(tw_*rw+outer*7900.)).sum()
    o.W, o.W0 = walls(CR, Ls, d['bell_length'], tw, o.pd[1]), walls(CR0, 1.0, .80, o.tdef, p0[1]); o.outer = max(1e-3, 1.4*o.pd[1]*Dt/2/515e6)
    pr = min(b['inlet'], .5*pc*1e5); o.pumps = (o.power/o.omega/(power(p0, pr+1e5)/speed(p0, pr, b['s'])))**.6 if o.omega > 0 else np.inf
    o.mass = o.fit*max(1+.35*(o.W/o.W0-1)+.20*(o.pumps-1), .45)*(1+dm)+27.34*(o.peroxide-FIRST['peroxide_time']*o.turbine)/1318.
    # work, hours
    kwall = {'nickel': 1.0, 'copper-chromium': 1.4, 'steel-304l': .7}[d['wall_material']]; kdamp = {'none': 1., 'baffles': 1.25, 'cavities': 1.1, 'baffles-and-cavities': 1.35}[d['damping']]
    o.work = dict(chamber=(400+1000*o.Ach+2*o.holes)*kdamp*kwork, nozzle=(150+800*o.Anoz)*kwork, cooling=(250+900*(o.Ach+o.Anoz))*kwall*kwork,
                  pumps=(600+400*np.sqrt(o.power/1e4)+(200 if d['inducers'] else 0))*kwork, valves=(400+40*np.sqrt(o.m))*kwork, assembly=400+8*N_SENSORS)
    return o


def auto_wall(**kw):
    """The thinnest wall on the 0.1 mm grid that holds the coolant's pressure, or None up to 10 mm. A thicker wall runs hotter and
    needs more, so raising the wall to what it needs, again and again, ends at the thinnest one."""
    t = 1e-3
    while t <= 10e-3+1e-9:
        n = np.ceil(round(engine(wall_thickness=t, **kw).tmin*1e4, 6))/1e4
        if n <= t+1e-9: return float(t)
        t = float(n)


def show(n, o):
    print(f"{n:30s} {o.F/1e3:6.1f} kN {o.Isl:6.1f} s {o.Iv:6.1f} {o.m:5.1f} kg/s, turbine {o.turbine:5.2f}, {o.mass:4.0f} kg, L {o.length:4.2f} De {o.De:5.3f}, wall {o.T:4.0f} K of {o.Tlim:.0f} t>={1e3*o.tmin:4.2f}, burnout x{o.burnout/o.q:4.2f}, out {o.Tout:3.0f} K, chug {o.chug:4.2f}, S {o.S:4.2f}, {o.rpm:5.0f} rpm, need {o.need[0]/1e5:4.2f}/{o.need[1]/1e5:4.2f}, holes {o.holes:4.0f}, sep {o.sep:4.2f}, work {sum(o.work.values()):5.0f} h {' '.join(o.why)}")



# ---------------------------------------------------------------- tanks: STR-M2, STR-M3, STR-M13
METAL = {'2219': (2840., 434e6, 352e6, 72.4e9, 1.6e-3, 942e6, -.125, 1.0), '304L': (7900., 515e6, 205e6, 193e9, .36e-3, 671e6, -.088, .8)}
K = np.sqrt(.5)
OXTANK = dict(contents='lox', material='2219', diameter=1.10, barrel_length=1.12, barrel_skin=None, dome_skin=None, relief_pressure=2.9e5, outlet_diameter=.100,
              line_length=3.0, insulation='none')
ALTANK = {**OXTANK, 'contents': 'ethanol75', 'barrel_length': 1.17, 'relief_pressure': 2.7e5}


def tank(base, **kw):
    d = {**base, **kw}; o = types.SimpleNamespace(d=d); rl = 1141. if d['contents'] == 'lox' else 856.; R, L = d['diameter']/2, d['barrel_length']
    rho, Ftu, Fty, E, gauge, sf, bf, kw_ = METAL[d['material']]; e = np.sqrt(1-K*K)
    o.V = 4/3*pi*R**3*K+pi*R*R*L; o.capacity = .97*o.V*rl; o.Ab = 2*pi*R*L; o.Ad = 2*pi*R*R*(1+K*K/e*np.arctanh(e)); o.A = o.Ab+o.Ad
    o.depth = L+2*K*R; p = d['relief_pressure']+rl*g0*o.depth; need = p*R*max(1.4/Ftu, 1.05/Fty)
    up = lambda t: np.ceil(round(t*1e4, 6))/1e4
    o.tb = d['barrel_skin'] or up(max(need, gauge)); o.td = d['dome_skin'] or up(max(need/np.sqrt(2), gauge)); o.governs = 'pressure' if need > gauge else 'smallest gauge'
    o.need = need, need/np.sqrt(2)
    o.shell = 1.8*rho*(o.Ab*o.tb+o.Ad*o.td); foam = 1.123*o.A if d['insulation'] == 'foam' else 0.
    Dl = d['outlet_diameter']; tl = max(p*Dl/2*max(1.4/Ftu, 1.05/Fty), 1.6e-3); o.line = 1.3*1.8*pi*Dl*d['line_length']*tl*rho
    o.mass = o.shell+foam+o.line; dp = p-PA; o.rupture = Ftu*o.tb/(dp*R)-1; o.top = p; o.burst = PA+Ftu*min(o.tb, np.sqrt(2)*o.td)/R; o.crush = min(.69*E*(o.tb/R)**2.5*R/L, PA) if L > 0 else PA
    sm = 2*dp*R/o.tb; sar = np.sqrt(min(sm, Fty)*sm/2); o.cycles = .25*.5*(sar/sf)**(1/bf)
    o.boil = (10e-3 if d['insulation'] == 'none' else .02*(288-90)/.025/213e3)*o.A if d['contents'] == 'lox' else 0.
    o.work = dict(shell=(200+60*o.A)*kw_, gas=120., insulation=15*o.A if foam else 0., outlet=80+40*Dl/.1, assembly=60+8*4.)
    return o


def stand(e, ta, tb, reg=(2.4e5, 2.2e5), load=(1560., 1200.)):
    """The three Articles together on the stand at rated flow: inlet pressures, leftovers, time to the first dry tank."""
    def one(t, q, md, p, ml, need):
        Al = pi/4*t.d['outlet_diameter']**2; R = t.d['diameter']/2; b = K*R; Q = md/q['rho']; h = .69*(Q*Q/g0)**.2
        left = q['rho']*(pi*R*R*h*h*(3*b-h)/(3*b*b)+Al*t.d['line_length'])
        ys = np.linspace(0, b, 200); cap = pi*R*R*ys*ys*(3*b-ys)/(3*b*b); L = t.d['barrel_length']      # volume under a depth ys in a dome
        level = lambda m_: np.interp(m_/q['rho'], np.concatenate([cap, t.V-cap[::-1]]), np.concatenate([ys, 2*b+L-ys[::-1]]))
        inlet = lambda m_: p+q['rho']*g0*(level(m_)+t.d['line_length'])-5*md*md/(2*q['rho']*Al*Al); Y = lambda pin: (pin-q['pv'])/(need-q['pv'])
        return dict(line=5*md*md/(2*q['rho']*Al*Al)/(need-q['pv']), left=left, inlet=(inlet(ml), inlet(left)), margin=(Y(inlet(ml)), Y(inlet(left))), at=lambda s: Y(inlet(max(ml-md*s, left))), dry=(ml-left)/md, full=(t.capacity-left)/md, reg_least=need-inlet(left)+p)
    return one(ta, OX, e.ox, reg[0], load[0], e.need[0]), one(tb, AL, e.fu, reg[1], load[1], e.need[1])


# ---------------------------------------------------------------- the Margin Sheet of a firing, documents 02, 03 and 05
PLAN = dict(duration=30., throttle=1., trim=0., reg=(2.4e5, 2.2e5), load=(1560., 1200.), igniter_delay=-.20, damage=0., fillings=6, sensors=N_SENSORS+8, site={})
STAND = dict(thrust=250e3, power=5000., nitrogen=300.)


def spike(e, late):
    """Pressure over rated when propellant at 5% flow meets a flame that comes `late` seconds after it (PRP-M7). Unlit propellant leaves in 0.12 s."""
    return .05*e.mc*.12*(1-np.exp(-max(late, 0.)/.12))*e.RT/e.Vc/(e.d['chamber_pressure']*1e5)


def top_speed(e, m=1.09):
    """Shaft speed over rated when a start overshoots to m times rated pressure (PRP-M7, at rated inlets)."""
    return np.sqrt(((.6+.03+.4)*m*m+m-.03)/2.)


def sheet(e, ta, tb, **kw):
    """Lines as (id, value, limit, unit, share of the limit used), once the run has settled. The throttle moves the flows, the thrust, `chug` and `separation` here. What it does to walls and pumps belongs to the simulation."""
    pl = {**PLAN, **kw}; t = pl['duration']; sa, sb = stand(e, ta, tb, pl['reg'], pl['load']); burst, over = BUILD[e.d['build']][1:3]; ns = pl['sensors']; site = {**STAND, **pl['site']}
    u = pl['throttle']; mr = e.d['mixture_ratio']*(1+pl['trim']); ox, fu = u*e.mc*mr/(1+mr), u*e.mc/(1+mr)                   # a trim shifts the same flow from one liquid to the other
    run = min(t, *(max(0., (m-x['left'])/f) for m, x, f in zip(pl['load'], (sa, sb), (ox, fu))))                           # when a tank is dry, every line but `left` has ended
    gas = sum(1.1*p*(T.V-(m-f*run)/r)/(296.8*290.) for p, T, m, f, r in zip(pl['reg'], (ta, tb), pl['load'], (ox, fu), (1141., 856.)))
    Y = [x['at'](run) for x in (sa, sb)]; pmax = max(1.09, spike(e, pl['igniter_delay'])); mp = e.peroxide; D = pl['damage']+.2+run/2000; fills = pl['fillings'] if isinstance(pl['fillings'], tuple) else 2*(pl['fillings'],)
    up = lambda n, v, l, u: (n, v, l, u, v/l); lo = lambda n, v, l, u: (n, v, l, u, l/v if v > 0 else np.inf)
    L = [('engine.dry-mass', e.mass, None, 'kg', None), ('oxygen.dry-mass', ta.mass, None, 'kg', None), ('alcohol.dry-mass', tb.mass, None, 'kg', None), ('instruments', .2*ns, None, 'kg', None)]
    for n, x, m, f in (('oxygen.left', sa, pl['load'][0], ox), ('alcohol.left', sb, pl['load'][1], fu)): L.append((n, m-x['left']-f*t, 0., 'kg', f*t/(m-x['left']) if m > x['left'] else np.inf))
    L += [('pump-power', e.power/1e3, None, 'kW', None), up('electric-power', (150+200+5*ns)/1e3, site['power']/1e3, 'kW'),
          ('throat-wall', e.T, e.Tlim, 'K', (e.T-293)/(e.Tlim-293)), up('burnout', e.q/1e6, .85*e.burnout/1e6, 'MW/m2'), ('coolant-outlet', e.Tout, e.Tboil, 'K', (e.Tout-293)/(e.Tboil-293)),
          up('nitrogen', gas, site['nitrogen'], 'kg'), up('turbine-gas', e.turbine*run, mp, 'kg'), ('oxygen.boil-off', 1e3*ta.boil, None, 'g/s', None), ('alcohol.boil-off', 0., None, 'g/s', None),
          up('chamber-pressure', pmax*e.d['chamber_pressure'], 1.2*e.d['chamber_pressure'], 'bar'), up('pump-speed', top_speed(e)*e.rpm, over*e.rpm, 'rpm'),
          lo('oxygen-suction', Y[0], 1., ''), lo('fuel-suction', Y[1], 1., ''), up('chug', e.chug, u, ''), up('tone', e.S, .40, ''), lo('separation', u*e.sep, 1., ''),
          up('wall-strength', e.load/1e5, e.holds/1e5, 'bar'), up('wear', D, .8, '')]
    for n, T, p, c in (('oxygen', ta, pl['reg'][0], fills[0]), ('alcohol', tb, pl['reg'][1], fills[1])):
        L += [up(n+'.relief', p/1e5, T.d['relief_pressure']/1e5, 'bar'), up(n+'.skin', T.top/1e5, T.burst/1e5, 'bar'), (n+'.outside-pressure', (p-PA)/1e5, -T.crush/1e5, 'bar', 0.), up(n+'.cycles', 1.+c, T.cycles, '')]
    return L+[up('thrust-on-stand', (u*e.Fv-PA*e.At*e.d['area_ratio'])/1e3, site['thrust']/1e3, 'kN')]      # the air pushes on the exit as hard at any throttle


def print_cases():
    """Sheets that differ from the supplied one: the table at the end of BEN 5.5, the designs of the last table of 5.6, and designs A to J with the supplied plan."""
    e, a, b = engine(), tank(OXTANK), tank(ALTANK); S = PLAN['sensors']
    for n, x, ta, tb, kw, show_ in (
            ('throttle 0.70', e, a, b, dict(throttle=.7), ('left', 'chug', 'separation', 'thrust-on-stand')), ('mixture 0.10 for 50 s', e, a, b, dict(trim=.1, duration=50.), ('left',)),
            ('20 s, tanks at 2.7 and 2.6 bar', e, a, b, dict(duration=20., reg=(2.7e5, 2.6e5)), ('left', 'relief', 'outside-pressure', 'nitrogen', 'turbine-gas')),
            ('80 s', e, a, b, dict(duration=80.), ('left', 'turbine-gas', 'wear', 'nitrogen')), ('30 kg of alcohol', e, a, b, dict(load=(1560., 30.)), ('left',)), ('no alcohol, for 600 s', e, a, b, dict(load=(1560., 0.), duration=600.), ('left',)),
            ('oxygen outlet 70 mm and 1.05 bar', e, tank(OXTANK, outlet_diameter=.07), b, dict(reg=(1.05e5, 2.2e5)), ('oxygen-suction',)), ('coolant at 6 m/s', engine(coolant_speed=6.), a, b, {}, ('burnout',)),
            ('an engine with 0.645 of its life used', e, a, b, dict(damage=.645), ('wear',)), ('an alcohol tank filled nine times', e, a, b, dict(fillings=(6, 9)), ('cycles',)), ('new units', e, a, b, dict(fillings=0), ('wear', 'cycles')),
            ('three sensors more', e, a, b, dict(sensors=S+3), ('instruments', 'electric-power')), ('4 kg of nitrogen in store', e, a, b, dict(site=dict(nitrogen=4.)), ('nitrogen',)), ('a stand for 90 kN and 0.4 kW', e, a, b, dict(site=dict(thrust=90e3, power=400.)), ('thrust-on-stand', 'electric-power')),
            *((n_, engine(**k_), a, b, {}, ()) for n_, k_ in (('holes of 2.5 mm', dict(orifice_diameter=2.5e-3)), ('a wall of steel', dict(wall_material='steel-304l')), ('a wall of 1.2 mm', dict(wall_thickness=1.2e-3)), ('area ratio 12', dict(area_ratio=12.)))),
            ('a thin alcohol tank of steel', e, a, tank(ALTANK, material='304L', relief_pressure=8e5, barrel_skin=.4e-3), dict(reg=(2.4e5, 7.5e5)), ()), *((f'design {i}', x_, a, b, {}, ()) for i, _, _, x_ in drafts()[:10])):
        L = sheet(x, ta, tb, **kw); past = [q for q, *_, sh in L if sh is not None and sh > 1]; say = lambda v, l: f"{v:.4g}"+('' if l is None else f" of {l:.4g}")
        print(f"  {n}: "+', '.join(f"{q} {say(v, l)} {u}" for q, v, l, u, _ in L if q in past or any(q.endswith(w) for w in show_))+f". Past: {', '.join(past) or 'none'}")
    for q, x, p in zip(('oxygen', 'alcohol'), stand(e, a, b), pump(e, a, b, 30.)): print(f"  {q}: lowest pressure at the pump during the supplied plan {p/1e5:.2f} bar, and with a tank that is nearly dry {x['inlet'][1]/1e5:.2f} bar")


def pump(e, ta, tb, t):
    """The pressures at both pumps after t seconds of the supplied plan."""
    return [x['at'](t)*(n-q['pv'])+q['pv'] for x, n, q in zip(stand(e, ta, tb), e.need, (OX, AL))]


def print_sheet(L):
    for n, v, l, u, sh in L: print(f"  {n:22s} {v:10.3f} {'' if l is None else format(l, '10.3f'):>10s} {u:7s} {'' if sh is None else format(100*sh, '4.0f')+'%'}")


def short(Y, loss=0., pin=.03, lift=0.):
    """Chamber pressure over rated, once settled, with a suction margin of Y times the need, counted at rated speed and flow (PRP-M7, M8). A slower pump needs less, and less flow loses less
    pressure in the feed line, so the engine sinks gently. `loss` is the line's loss at rated flow over the same need, `pin` the inlet term of PRP-M7 at rated flow, `lift` both lines' mean loss over rated pressure."""
    def flow(E, hd, m): A = .63+.4*hd; return (-1+np.sqrt(1+4*A*max(0., 2*hd*E+pin+lift*(1-m*m))))/(2*A)
    def fits(E):
        lo, hi = 0., flow(E, 1., 0.)
        for _ in range(30): m = .5*(lo+hi); hd = min(1., max(0., 1-1.7*(1-(Y+loss*(1-m*m))/max(1e-9, np.sqrt(E*m)**(4/3))))); lo, hi = (m, hi) if flow(E, hd, m) > m else (lo, m)
        return .5*(lo+hi)
    lo, hi = 0., 1.
    for _ in range(40):
        E = .5*(lo+hi); m = fits(E); z = m/np.sqrt(E); gain = 1.02*m*(m >= .05)-m*(1.25*E-.25*m*m)/min(1., max(.3, 2*z-z*z))-.02*E; lo, hi = (E, hi) if gain > 0 else (lo, E)
    return fits(hi)


def starved(e, t, load=1200., p0=2.2e5, flow=None):
    """The alcohol tank with its gas supply shut: when the pump's margin passes 1 and when the outside air crushes the tank. `flow` in kg/s, or what the engine drinks, less once its pump is short.
    Nitrogen from 290 K, 30 W/(m2 K) from the liquid's surface (PRP-M17). The shell holds 1.54 times its allowable (PRE-M2)."""
    V = t.V-load/856.; T = 290.; n = p0*V/(296.8*T); A = pi/4*t.d['diameter']**2; out = {}; dt = .01; tm = 0.; grid = np.linspace(0, 1, 21); used = 0.; loss = stand(e, tank(OXTANK), t)[1]['line']; sag = [short(y, loss) for y in grid]
    while tm < 60 and 'crushed' not in out:
        p = n*296.8*T/V; Y = 9. if flow else stand(e, tank(OXTANK), t, reg=(2.4e5, p))[1]['at'](used/e.fu); Q = (flow or e.fu*np.interp(Y, grid, sag))/856.; used += Q*856.*dt
        T += (-p*Q+30*A*(290.-T))/(n*742.)*dt; V += Q*dt; tm += dt
        if 'below 1' not in out and Y < 1: out['below 1'] = (tm, p/1e5)
        if p < PA-1.54*t.crush: out['crushed'] = (tm, p/1e5)
    return out


def pressed(e, t, setting, load=1200., T0=290., same=False, flow=.3):
    """The gas space of the alcohol tank in the supplied Procedure: gas on at -3 s, feed valve open at -2 s, engine from 0 to 30 s, gas off at 34 s. Highest pressure, and when it passes the rated, the average and the strongest barrel.
    At most `flow` kg/s of nitrogen, held by the regulator of PRP-M17. It warms as it is pressed together, and 30 W/(m2 K) go into the liquid. `same` keeps it at one temperature. The line is empty until the valve opens."""
    rl = 856.+.8*(290.-T0); V = t.V-load/rl; m = PA*V/(296.8*T0); T = T0; A = pi/4*t.d['diameter']**2; line = pi/4*t.d['outlet_diameter']**2*t.d['line_length']; top = 0.; out = {}; dt = .002
    for tm in np.arange(-3., 34., dt):
        p = m*296.8*T/V; top = max(top, p); g = min(flow, max(0., (setting-p)*V/(296.8*T0*.1))); Q = e.fu/rl*np.interp(tm, (.3, 1.1, 30., 33.), (0., 1., 1., 0.))
        if tm > -2. and line > 0.: q = min(line/dt, pi/4*t.d['outlet_diameter']**2*np.sqrt(2*max(p-PA, 0.)/rl/3)); line -= q*dt; Q += q
        for k in (1., 1.09, 1.2):
            if p > PA+k*(t.burst-PA) and k not in out: out[k] = float(tm)
        E = m*742.*T+dt*(g*1039.*T0-30*A*(T-T0)-p*Q); m += g*dt; V += Q*dt; T = T0 if same else E/(m*742.)
    return top, [PA+k*(t.burst-PA) for k in (1., 1.09, 1.2)], [out.get(k) for k in (1., 1.09, 1.2)]


# ---------------------------------------------------------------- what a test teaches: PRE-M1 to PRE-M3
def kalman(m, H, r2):
    h = np.asarray(H, float); S = h@m@h+r2; k = m@h/S; m = m-np.outer(k, h@m); return .5*(m+m.T)


TYPE, UNIT, BIAS, REP = np.array([2., 1.])**2, np.array([.7, .5])**2, np.array([.25, .25])**2, .15**2      # thrust, specific impulse; flown; percent


ROWS = (1, 0, 1, 0, 1, 0), (1, -1, 1, -1, 0, 1)            # what a thrust and a flow reading feel


def fire(J, units):
    """Fire units of a block once each on one stand. J: joint covariance of type thrust, type specific impulse, thrust bias
    and flow bias. Returns J after it, and the last unit's own covariance: type, unit, biases."""
    t, b = [0, 1], [4, 5]; at = t+b
    for n in range(units):
        m = np.zeros((6, 6)); m[np.ix_(at, at)] = J; m[2, 2], m[3, 3] = UNIT
        for H in ROWS: m = kalman(m, H, REP)
        J = m[np.ix_(at, at)]
    return J, m


def own(m): return np.sqrt([m[0, 0]+m[2, 2]+2*m[0, 2], m[1, 1]+m[3, 3]+2*m[1, 3]])


def nxt(J): return np.sqrt(np.diag(J)[:2]+UNIT)


def belief():
    """Bands to either side of the center that hold 99 of 100 numbers: 2.576 standard deviations."""
    P0 = np.diag(TYPE); J0 = np.diag(np.concatenate([TYPE, BIAS])); J, _ = fire(J0, 6); H9 = 2.5758
    pr = lambda n, a, b=None: print(f"  {n}: thrust {H9*a[0]:.2f}%, specific impulse {H9*a[1]:.2f}%"+('' if b is None else f"; the next unit of the block {H9*b[0]:.2f}%, {H9*b[1]:.2f}%"))
    pr('a block with nothing like it before', nxt(J0)); pr('next unit after six units fired once each', nxt(J))
    J7, m = fire(J, 1); w = own(m); pr('that unit after its first firing', w, nxt(m[np.ix_([0, 1, 4, 5], [0, 1, 4, 5])]))
    for n in range(2, 6):
        for H in ROWS: m = kalman(m, H, REP)
        a = own(m); pr(f'the same unit after {n} firings, narrower by {100*(1-a[0]/w[0]):.1f}% and {100*(1-a[1]/w[1]):.1f}%', a, nxt(m[np.ix_([0, 1, 4, 5], [0, 1, 4, 5])])); w = a
    _, m = fire(J7, 1); pr('a second unit, before its firing', nxt(J7)); pr('a second unit, after its firing', own(m), nxt(m[np.ix_([0, 1, 4, 5], [0, 1, 4, 5])]))
    e0 = engine()
    for nm, kw in (('chamber pressure 17 bar', dict(chamber_pressure=17.)), ('chamber pressure 20 bar', dict(chamber_pressure=20.)), ('chamber pressure 25 bar', dict(chamber_pressure=25.)), ('throat 0.30 m', dict(throat_diameter=.30)),
                   ('mixture 1.40', dict(mixture_ratio=1.40)), ('area ratio 6', dict(area_ratio=6.))):
        e = engine(**kw); dl = np.array([np.log(e.d['chamber_pressure']/16.)/.5, np.log(e.Fv/e0.Fv), (e.d['mixture_ratio']-1.30)/BEST/.15]); r = np.exp(-dl@dl/2)      # PRE-M1: what thrust and specific impulse read
        N = J.copy(); N[:2, :2] = r*r*J[:2, :2]+(1-r*r)*P0; N[:2, 2:] *= r; N[2:, :2] *= r; _, m = fire(N, 1)
        pr(f'{nm}, likeness {r:.2f}, first unit', nxt(N)); pr(f'{nm}, after its first firing', own(m), nxt(m[np.ix_([0, 1, 4, 5], [0, 1, 4, 5])]))


def first_day(e, a, b):
    """Half the width of the 99% band of each line on the first day, from the spreads of PRE-M2 and six earlier units fired once each on this stand."""
    J, _ = fire(np.diag(np.concatenate([TYPE, BIAS])), 6); H9 = 2.5758; sF = nxt(J)[0]; sm = np.sqrt(J[0, 0]+J[1, 1]-2*J[0, 1]+UNIT.sum())
    hi, lo = engine(heat=1.01), engine(heat=.99); per = lambda f: abs(f(hi)-f(lo))/2       # a line's change for 1% more heat
    m = np.diag([5.**2, 0., 1.]); g = np.array([1., 1., .01*e.T/per(lambda x: x.T)])      # type, unit, and the stand's thermometer, 1% off (PRP-M18)
    for _ in range(6): m[1], m[:, 1] = 0, 0; m[1, 1] = 9.; m = kalman(m, g, .1)
    m1 = m.copy(); m1[1], m1[:, 1] = 0, 0; m1[1, 1] = 9.; m1 = kalman(m1, g, .1); own1 = np.sqrt(m1[0, 0]+m1[1, 1]+2*m1[0, 1]); print(f"  heat into the wall after this unit's first firing {own1:.1f}% for this unit, {np.sqrt(m1[0, 0]+9.):.1f}% for the next: throat wall within {H9*own1*per(lambda x: x.T):.0f} K")
    sh = np.sqrt(m[0, 0]+9.); sS = np.sqrt(8.**2+3.**2); mix = 1.5; ox, al = stand(e, a, b); L = {n: (v, l, u, sh_) for n, v, l, u, sh_ in sheet(e, a, b)}
    dY = lambda x, q, i, p, dp: np.hypot(.02*p, dp)/(e.need[i]-q['pv']); c = lambda k: engine(injector_drop=.25*k).chug
    half = {'throat-wall': sh*per(lambda x: x.T), 'burnout': sh*per(lambda x: x.q/1e6), 'coolant-outlet': sh*per(lambda x: x.Tout), 'wall-strength': sh*per(lambda x: x.load/x.holds)*e.holds/1e5,
            'tone': .01*sS*e.S, 'chug': 5*abs(c(1.01)-c(.99))/2, 'chamber-pressure': .01*sF*17.44, 'thrust-on-stand': .01*sF*e.F/1e3, 'separation': .01*sF*e.sep, 'wear': .01*np.hypot(30, 20)*L['wear'][0],
            'oxygen.left': .01*np.hypot(sm, mix/2.3)*30*e.ox, 'alcohol.left': .01*np.hypot(sm, mix*1.3/2.3)*30*e.fu, 'turbine-gas': .01*np.hypot(1.7*sm, 1.)*L['turbine-gas'][0], 'pump-power': .01*np.hypot(1.7*sm, 1.)*e.power/1e3,
            'oxygen-suction': dY(ox, OX, 0, 2.4e5, 9e3*.7), 'fuel-suction': dY(al, AL, 1, 2.2e5, 5*330.), 'oxygen.relief': .02*2.4, 'alcohol.relief': .02*2.2, 'engine.dry-mass': .005*e.mass, 'nitrogen': .02*L['nitrogen'][0], 'pump-speed': sF*(top_speed(e, 1.09*1.01)-top_speed(e, 1.09*.99))/2*e.rpm, 'oxygen.outside-pressure': .02*2.4, 'alcohol.outside-pressure': .02*2.2}
    print(f"  heat into the wall {sh:.1f}% for the next unit, 1% of it moves the throat wall by {per(lambda x: x.T):.1f} K")
    for n, h in half.items():
        v, l, u, sh_ = L[n]; h = H9*h; edge = '' if sh_ is None else f", used {100*sh_:.0f}%, at the bad edge "+f"{100*(l/(v-h) if n in ('separation', 'oxygen-suction', 'fuel-suction') else sh_*(1+h/v) if n not in ('throat-wall', 'coolant-outlet', 'oxygen.left', 'alcohol.left', 'oxygen.outside-pressure', 'alcohol.outside-pressure') else 0 if 'outside' in n else (v+h-293)/(l-293) if 'left' not in n else sh_*(1+h/(30*(e.ox if n[0] == 'o' else e.fu)))):.0f}%"
        print(f"  {n}: {v:.3f} ± {h:.3f} {u}{edge}")


# ---------------------------------------------------------------- work
DAY_STAND, DAY_SHOP = 160., 320.


def firing(e, tanks, load, sensors, changed=False, crew=DAY_STAND):
    A = e.Ach+e.Anoz; ml = sum(load)
    j = [('mount', 120. if changed else 0., 1.), ('check out', 60+4.*sensors, 1.), ('load', 20+.01*ml, .5), ('count and fire', 160., .5), ('make safe', 20+.01*ml, .5),
         ('read the data', 20+2.*sensors, .5), ('inspect', 60+30*A+5*sum(t.A for t in tanks), 1.), ('refit', 60., .5)]
    j = [(n, h, max(d, h/crew)) for n, h, d in j if h]
    return j



EDITS = (('chamber_pressure', (13., 20., 25., 30.)), ('throat_diameter', (.12, .20, .30)), ('area_ratio', (3., 6., 10.)), ('mixture_ratio', (1.1, 1.5)),
         ('contraction_ratio', (2., 4.)), ('characteristic_length', (.8, 1.4)), ('bell_length', (.6, 1.)), ('film_cooling', (0., .18)),
         ('wall_thickness', (1.5e-3, 4e-3)), ('coolant_speed', (8., 20.)), ('orifice_diameter', (2.5e-3, 8e-3)), ('injector_drop', (.18, .35)),
         ('pump_inlet_pressure', (1.3e5, 2.4e5)), ('peroxide_time', (30., 150.)), ('wall_material', ('copper-chromium', 'steel-304l')), ('damping', ('baffles', 'cavities', 'baffles-and-cavities')),
         ('inducers', (True,)), ('build', ('conventional', 'light')))

# Drafts that a second program has to reproduce. A wall of None is the automatic one.
DRAFTS = (('A', 'supplied', {}), ('B', '20 bar', dict(chamber_pressure=20., wall_thickness=None)), ('C', 'smaller', dict(throat_diameter=.12)),
          ('D', 'larger, for height', dict(throat_diameter=.30, area_ratio=6., wall_thickness=None)), ('E', 'copper alloy', dict(chamber_pressure=30., wall_material='copper-chromium', coolant_speed=24., wall_thickness=None)),
          ('F', 'steel-304l', dict(chamber_pressure=18., wall_material='steel-304l', wall_thickness=None)), ('G', 'fine holes, baffles', dict(orifice_diameter=2.5e-3, damping='baffles')),
          ('H', 'light, with inducers', dict(build='light', inducers=True)), ('I', 'short chamber, fuel-rich', dict(build='conventional', mixture_ratio=1.10, contraction_ratio=2., characteristic_length=.8)),
          ('J', 'long bell, no film', dict(bell_length=1., film_cooling=0., injector_drop=.35, damping='cavities')),
          ('K', 'far above', dict(chamber_pressure=60., wall_material='copper-chromium', coolant_speed=30., wall_thickness=6e-3)), ('L', 'far below', dict(chamber_pressure=8., throat_diameter=.5, area_ratio=2.5)))


def drafts():
    out = []
    for i, n, kw in DRAFTS:
        kw = dict(kw)
        if kw.get('wall_thickness', 0) is None: kw['wall_thickness'] = auto_wall(**{k: v for k, v in kw.items() if k != 'wall_thickness'})
        out.append((i, n, kw, engine(**kw)))
    return out


NAMES = dict(chamber_pressure=('Chamber pressure', 'bar', 1), throat_diameter=('Throat', 'm', 1), area_ratio=('Area ratio', '', 1), mixture_ratio=('Mixture ratio', '', 1), contraction_ratio=('Contraction ratio', '', 1),
             characteristic_length=('Characteristic length', 'm', 1), bell_length=('Bell length', '', 1), film_cooling=('Film cooling', '', 1), wall_thickness=('Wall', 'mm', 1e3), coolant_speed=('Coolant speed', 'm/s', 1),
             orifice_diameter=('Holes', 'mm', 1e3), injector_drop=('Injector drop', '', 1), pump_inlet_pressure=('Lowest inlet', 'bar', 1e-5), peroxide_time=('Peroxide', 's', 1), wall_material=('Wall metal', '', 0), damping=('Damping', '', 0),
             inducers=('Inducers', '', 0), build=('Build', '', 0))


def print_edits():
    print('| Change | Thrust, kN | Specific impulse, sea and vacuum, s | Dry mass, kg | Peroxide, kg/s | Throat wall, K | Wall needed, mm | Flux over burnout | Chugs below | Tone index | Pump speed, rpm | Work, h |'); print('|'+'---|'*12)
    def row(n, e): print(f"| {n} | {e.F/1e3:.1f} | {e.Isl:.1f}, {e.Iv:.1f} | {e.mass:.1f} | {e.turbine:.3f} | {e.T:.0f} | {1e3*e.tmin:.2f} | {e.q/e.burnout:.2f} | {e.chug:.2f} | {e.S:.3f} | {e.rpm:,.0f} | {sum(e.work.values()):,.0f} |")
    row('**Supplied**', engine())
    for k, vals in EDITS:
        n, u, f = NAMES[k]
        for v in vals: row(f"{n} "+('fitted' if v is True else v if isinstance(v, str) else f"{v*f:g} {u}".strip()), engine(**{k: v}))


def print_drafts():
    D = drafts(); row = lambda n, f: print(f"| {n} | "+' | '.join(f(e) for *_, e in D)+' |')
    for i, n, kw, _ in D: print(' ', i, n, kw)
    print('| Figure | '+' | '.join(i for i, *_ in D)+' |'); print('|---|'+'---|'*len(D))
    row('Thrust at sea level, kN', lambda e: f"{e.F/1e3:.1f}"); row('Thrust in vacuum, kN', lambda e: f"{e.Fv/1e3:.1f}"); row('Specific impulse at sea level, s', lambda e: f"{e.Isl:.1f}")
    row('Specific impulse in vacuum, s', lambda e: f"{e.Iv:.1f}"); row('Oxygen, kg/s', lambda e: f"{e.ox:.2f}"); row('Alcohol, kg/s', lambda e: f"{e.fu:.2f}"); row('Peroxide, kg/s', lambda e: f"{e.turbine:.3f}"); row('All propellant, kg/s', lambda e: f"{e.m:.2f}"); row('Peroxide aboard, kg', lambda e: f"{e.peroxide:.1f}")
    row('Dry mass, kg', lambda e: f"{e.mass:.1f}"); row('Length, m', lambda e: f"{e.length:.3f}"); row('Chamber length, m', lambda e: f"{e.lch:.3f}"); row('Exit diameter, m', lambda e: f"{e.De:.3f}"); row('Chamber diameter, m', lambda e: f"{e.Dc:.3f}"); row('Hot wall above the throat, m²', lambda e: f"{e.Ach:.3f}"); row('Hot wall below the throat, m²', lambda e: f"{e.Anoz:.3f}")
    row('Coolant passage, mm', lambda e: f"{1e3*e.gap:.2f}"); row('Wall, mm', lambda e: f"{1e3*e.d['wall_thickness']:.1f}"); row('Wall needed, mm', lambda e: f"{1e3*e.tmin:.2f}"); row('Coolant pushes on the wall with, bar', lambda e: f"{e.load/1e5:.1f}"); row('This wall holds, bar', lambda e: f"{e.holds/1e5:.1f}"); row('Outer wall, mm', lambda e: f"{1e3*e.outer:.2f}"); row('Throat wall, K', lambda e: f"{e.T:.0f}")
    row('Heat flux, MW/m²', lambda e: f"{e.q/1e6:.2f}"); row('Flux over burnout', lambda e: f"{e.q/e.burnout:.2f}"); row('Coolant out, K', lambda e: f"{e.Tout:.0f}"); row('Coolant boils at, K', lambda e: f"{e.Tboil:.0f}")
    row('Oxygen pump outlet, bar', lambda e: f"{e.pd[0]/1e5:.1f}"); row('Alcohol pump outlet, bar', lambda e: f"{e.pd[1]/1e5:.1f}"); row('Pump power, kW', lambda e: f"{e.power/1e3:.1f}"); row('Pump speed, rpm', lambda e: f"{e.rpm:.0f}")
    row('Oxygen inlet needs, bar', lambda e: f"{e.need[0]/1e5:.2f}"); row('Alcohol inlet needs, bar', lambda e: f"{e.need[1]/1e5:.2f}"); row('Chugs below, share of rated pressure', lambda e: f"{e.chug:.2f}")
    row('First tone, Hz', lambda e: f"{e.f1:.0f}"); row('Tone index', lambda e: f"{e.S:.3f}"); row('Separation margin', lambda e: f"{e.sep:.2f}"); row('Injector holes', lambda e: f"{e.holes:.0f}"); row('Work to build, h', lambda e: f"{sum(e.work.values()):.0f}")
    own = ('throat-wall', 'burnout', 'coolant-outlet', 'chug', 'tone', 'separation', 'wall-strength')
    for i, n, _, e in D: print(f"  {i}: past its limit on {', '.join(f'{k} {100*sh:.0f}%' for k, _, _, _, sh in sheet(e, tank(OXTANK), tank(ALTANK)) if k in own and sh > 1) or 'no line of its own'}")


# ---------------------------------------------------------------- every price is real (rule 2 of BEN 1.2, check BEN-03)
STEPS = dict(chamber_pressure=.1, throat_diameter=1e-4, area_ratio=.01, mixture_ratio=.01, contraction_ratio=.01, characteristic_length=.01, bell_length=.01, film_cooling=.01, wall_thickness=1e-4,
             coolant_speed=.5, orifice_diameter=1e-4, injector_drop=.01, pump_inlet_pressure=1e3, peroxide_time=1.)
T_STEPS = dict(diameter=.01, barrel_length=.01, relief_pressure=1e4, outlet_diameter=1e-3, line_length=.1)
move = lambda v, step, up: (np.ceil(round(1.1*v/step, 6)) if up else np.floor(round(.9*v/step, 6)))*step        # a tenth, and on to the next whole step


def prices():
    """One move at a time on the supplied article: how many of the figures and lines get worse by 0.1% or more, and which most."""
    e0, a0, b0 = engine(), tank(OXTANK), tank(ALTANK); free = []
    def bad(e, a, b):
        load = min(1560., a.capacity), min(1200., b.capacity); st_ = stand(e, a, b, load=load)
        d = dict(thrust=1/e.F, thrust_vacuum=1/e.Fv, impulse=1/e.Isl, impulse_vacuum=1/e.Iv, mass=e.mass+a.mass+b.mass, peroxide=e.peroxide, oxygen_inlet=e.need[0], fuel_inlet=e.need[1], oxygen_lasts=1/st_[0]['full'], alcohol_lasts=1/st_[1]['full'],
                 hours=sum(sum(x.work.values()) for x in (e, a, b))+sum(h for _, h, _ in firing(e, (a, b), load, N_SENSORS+8)))
        return {**d, **{n: sh for n, _, _, _, sh in sheet(e, a, b, load=load) if sh}}
    B = bad(e0, a0, b0)
    def show_(n, e, a, b):
        w = sorted(((v/B[k]-1, k) for k, v in bad(e, a, b).items() if v > 1.001*B[k]), reverse=True)
        print(f"  {n}: "+(', '.join(f"{k} +{100*x:.1f}%" for x, k in w[:3]) or 'FREE')); free.extend([] if w else [n])
    for k, st_ in STEPS.items():
        for up in (True, False): v = move(FIRST[k], st_, up); show_(f"{k} {v:g}", engine(**{k: v}), a0, b0)
    for k, vals in EDITS[-4:]:
        for v in vals: show_(f"{k} {v}", engine(**{k: v}), a0, b0)
    for nm, base in (('oxygen', OXTANK), ('alcohol', ALTANK)):
        pair = lambda t: (t, b0) if nm == 'oxygen' else (a0, t)
        for k, st_ in T_STEPS.items():
            for up in (True, False): v = move(base[k], st_, up); show_(f"{nm} {k} {v:g}", e0, *pair(tank(base, **{k: v})))
        for k in ('barrel_skin', 'dome_skin'): show_(f"{nm} {k} 1.8e-3", e0, *pair(tank(base, **{k: 1.8e-3})))
        show_(f"{nm} 304L", e0, *pair(tank(base, material='304L')))
    show_('oxygen foam', e0, tank(OXTANK, insulation='foam'), b0); print('  free moves:', free or 'none')


# ---------------------------------------------------------------- results the player types: BEN 3.6, 3.7, 4.6 and 5.2
def solve(thrust=None, exit_diameter=None, chamber_length=None, **kw):
    """Throat, area ratio and characteristic length for held results. The last two follow from the throat by a formula, so they go along while the throat is sought for the thrust. From the defaults,
    each kept inside its range and rounded once at the end. Also returns how many engines it had to work out."""
    d = {**FIRST, **kw}; q = np.sqrt(d['contraction_ratio']); n = 0; ends = dict(throat_diameter=(.005, 1.5), area_ratio=(1.5, 400.), characteristic_length=(.5, 2.))
    put = lambda k, v: d.update({k: float(np.clip(v, *ends[k]))})
    def off(square):
        """How far the thrust is from the one that is held, for a throat of the square root of this, with the other two along. Over the square of the throat it is almost a straight line, whether the area ratio or the exit stays as it
        is: the push of the air on the exit then either grows with the square too, or doesn't change. It can be less than nothing at sea level, as where the default throat meets a wide exit, so there are no logarithms here."""
        put('throat_diameter', np.sqrt(max(square, 0.))); Dt = d['throat_diameter']
        if exit_diameter: put('area_ratio', (exit_diameter/Dt)**2)
        if chamber_length: Lc = np.sqrt(3)*Dt/2*(q-1); put('characteristic_length', (chamber_length-Lc)*q*q+Lc*(q*q+q+1)/3)
        e = engine(**d); return e.F-(thrust or e.F), e.Fv/Dt**2
    a = d['throat_diameter']**2; fa, rise = off(a); b = a-fa/rise
    while thrust and n < 60:
        n += 1; fb, _ = off(b); b = d['throat_diameter']**2
        if abs(b-a) < 1e-10*a or fb == fa: break
        a, fa, b = b, fb, b-fb*(b-a)/(fb-fa)
    out = {k: float(np.round(d[k]/STEPS[k])*STEPS[k]) for k in ends}; return n+1, {k: round(v, 5) for k, v in out.items()}, engine(**{**d, **out})


def in_turns(o, most=60):
    """How many rounds it takes to solve the thrust and the exit of an engine one after the other, or None if that never ends."""
    Dt, eps = FIRST['throat_diameter'], FIRST['area_ratio']
    for n in range(1, most+1):
        was = Dt, eps; Dt = solve_throat(o.F, eps); eps = float(np.clip((o.De/Dt)**2, 1.5, 400.))
        if abs(Dt-was[0]) < 1e-6 and abs(eps-was[1]) < 1e-4: return n


def solve_throat(thrust, eps):
    """The throat that gives this thrust with this area ratio. With the ratio fixed, thrust grows almost with the square of the throat."""
    Dt = FIRST['throat_diameter']
    for _ in range(4): Dt *= np.sqrt(thrust/engine(throat_diameter=Dt, area_ratio=eps).F)
    return Dt


def typed():
    for held in (dict(thrust=120e3), dict(exit_diameter=.6), dict(chamber_length=.5), dict(thrust=120e3, exit_diameter=.6, chamber_length=.5), dict(thrust=230e3, exit_diameter=1.1, chamber_length=.7), dict(thrust=230e3, exit_diameter=1.1, chamber_length=.8)):
        n, v, e = solve(**held); print(f"  {held}: {n} engines worked out, {v}, {e.F/1e3:.1f} kN, exit {e.De:.3f} m, chamber {e.lch:.3f} m {' '.join(e.why)}")
    for Dt, eps in ((.30, 8.), (.30, 12.), (.30, 16.), (.48, 8.)): o = engine(throat_diameter=Dt, area_ratio=eps); n, v, e = solve(thrust=o.F, exit_diameter=o.De); print(f"  thrust {o.F/1e3:.1f} kN and exit {o.De:.3f} m of a throat of {1e3*Dt:.0f} mm with the area ratio {eps:.0f}, typed: {n} engines worked out, {v}; the default throat gives {engine(area_ratio=(o.De/.24)**2).F/1e3:.1f} kN with this exit")
    for eps in (12., 16.): print(f"  one after the other in turns, for a throat of 300 mm with the area ratio {eps:.0f}: rounds", in_turns(engine(throat_diameter=.30, area_ratio=eps)))
    print('  holding 120 kN from 16 to 20 bar, throat in mm: '+', '.join(f"{pc:.0f} bar {1e3*solve(thrust=120e3, chamber_pressure=pc)[1]['throat_diameter']:.1f}" for pc in (16., 18., 20.)))
    good, bad = .24, .08
    while bad-good < -1.5e-4 or good-bad > 1.5e-4: mid = np.round(.5*(good+bad)*1e4)/1e4; good, bad = (mid, bad) if not engine(throat_diameter=mid, orifice_diameter=8e-3).why else (good, mid)
    print(f"  holes of 8 mm: the nearest throat that works is {1e3*good:.1f} mm")
    L = lambda base, f, goal, i: f"{np.round((goal-f(tank(base, barrel_length=1.)))/(f(tank(base, barrel_length=2.))-f(tank(base, barrel_length=1.)))*100+100)/100:.2f} m"
    e = engine(); last = lambda i: (lambda t: stand(e, t if i == 0 else tank(OXTANK), t if i else tank(ALTANK))[i]['full'])
    print('  oxygen tank for 2,000 kg:', L(OXTANK, lambda t: t.capacity, 2000., 0), '; oxygen for 90 s:', L(OXTANK, last(0), 90., 0), '; alcohol for 90 s:', L(ALTANK, last(1), 90., 1))


T_EDITS = (('Barrel 1.62 m', dict(barrel_length=1.62)), ('Diameter 1.50 m, barrel 0.18 m', dict(diameter=1.5, barrel_length=.18)), ('Relief at 5 bar', dict(relief_pressure=5e5)), ('Relief at 12 bar', dict(relief_pressure=12e5)),
           ('Barrel skin 3.0 mm', dict(barrel_skin=3e-3)), ('`steel-304l`', dict(material='304L')), ('`foam`', dict(insulation='foam')), ('Outlet 70 mm', dict(outlet_diameter=.07)), ('Outlet 150 mm', dict(outlet_diameter=.15)),
           ('Line 6.0 m', dict(line_length=6.)), ('No barrel', dict(barrel_length=0.)), ('Diameter 1.50 m, barrel 0.18 m, `foam`', dict(diameter=1.5, barrel_length=.18, insulation='foam')))


def binom(p, k=12, n=20): return sum(math.comb(n, j)*p**j*(1-p)**(n-j) for j in range(k+1))


def print_tanks():
    print('| Change | Holds, kg | Barrel and dome skin, mm | Dry mass, kg | Bursts at, bar | Crushed at, bar below outside | Rated cycles | Boil-off, g/s | Work, h |'); print('|'+'---|'*9)
    three = lambda x: f"{float(f'{x:.3g}'):,.0f}"
    for n, kw in (('**Supplied**', {}),)+T_EDITS:
        t = tank(OXTANK, **kw); print(f"| {n} | {t.capacity:,.0f} | {1e3*t.tb:.1f}, {1e3*t.td:.1f} | {t.mass:.1f} | {t.burst/1e5:.1f} | {t.crush/1e5:.3f} | {three(t.cycles)} | {1e3*t.boil:.1f} | {sum(t.work.values()):,.0f} |")


def fixed_alcohol():
    """What the fixed cp, viscosity and conductivity of the alcohol in the passage change, against those of the game's file at the mean of inlet and outlet temperature."""
    rows = np.array([[float(x) for x in r.split(',')] for r in open(os.path.join(HERE, '..', '..', '..', '..', 'oracles', 'stand', 'liquids', 'ethanol75.csv')).read().split('viscosity_Pa_s\n')[1].split('\n\n')[0].split()])
    kept = dict(AL); at = lambda T: dict(zip(('cp', 'k', 'mu'), (float(np.interp(T, np.linspace(260, 480, 23), rows[:, j])) for j in (3, 4, 5))))
    cu = 'copper-chromium'; runs = [{}]+[{'wall_material': w} for w in (cu, 'steel-304l')]+[{'chamber_pressure': p} for p in (10., 13., 30.)]+[{'coolant_speed': v} for v in (8., 20.)]
    runs += [{'throat_diameter': .12}, {'film_cooling': 0.}, {'film_cooling': .18}, dict(chamber_pressure=30., wall_material=cu, coolant_speed=24.), dict(chamber_pressure=10., coolant_speed=25.), dict(chamber_pressure=10., coolant_speed=25., wall_material=cu)]
    for kw in runs:
        a = engine(**kw); T = a.Tout
        try:
            for _ in range(8): AL.update(at(.5*(293+T))); b = engine(**kw); T = b.Tout
        finally: AL.update(kept)
        print(f"  {str(kw):90s} {'boils' if a.boils else 'does not boil'} at the wall: wall {a.T:.1f} K against {b.T:.1f} with the file, outlet {a.Tout:.1f} against {b.Tout:.1f}, alcohol pump {a.pd[1]/1e5:.2f} against {b.pd[1]/1e5:.2f} bar, mass {a.mass:.1f} against {b.mass:.1f} kg")


def main():
    e = engine(); show('supplied engine', e)
    print('  '+', '.join(f"{k} {v:.4g}" for k, v in vars(e).items() if isinstance(v, (float, np.floating)))); print('  pump outlets, bar', [round(p/1e5, 2) for p in e.pd], 'work', {k: round(v) for k, v in e.work.items()})
    print('the alcohol in the passage: fixed values against those of the file'); fixed_alcohol()
    print('one change at a time'); print_edits(); print('  peroxide aboard and dry mass against the supplied engine: '+', '.join(f"for {t:.0f} s {o.peroxide:.1f} kg, {o.mass-e.mass:+.2f} kg" for t in (30., 150.) for o in (engine(peroxide_time=t),)))
    print('drafts to reproduce'); print_drafts()
    print('designs that do not close')
    for kw in (dict(throat_diameter=.05), dict(throat_diameter=.03), dict(coolant_speed=60.), dict(throat_diameter=.6, contraction_ratio=5., characteristic_length=.6), dict(throat_diameter=.08, orifice_diameter=8e-3), dict(throat_diameter=1.5)): show(str(kw), engine(**kw))
    print('the thinnest wall that holds, by chamber pressure')
    for w in WALL:
        for pc in (16., 18., 20., 21., 22., 25., 30., 40.):
            t = auto_wall(chamber_pressure=pc, wall_material=w); e_ = engine(chamber_pressure=pc, wall_material=w, wall_thickness=t) if t else None
            print(f"  {w} {pc:.0f} bar: "+(f"{1e3*t:.1f} mm, {e_.T:.0f} K of {e_.Tlim:.0f}, flux {e_.q/e_.burnout:.2f} of burnout" if t else 'no thickness holds'))
    print('walls at 20 bar by coolant speed')
    for v in (10., 12., 15., 18., 20.):
        t = auto_wall(chamber_pressure=20., coolant_speed=v); e_ = engine(chamber_pressure=20., coolant_speed=v, wall_thickness=t) if t else None
        print(f"  {v:.0f} m/s: "+(f"{1e3*t:.1f} mm, {e_.T:.0f} K, flux {e_.q/e_.burnout:.2f} of burnout, peroxide {e_.turbine:.2f} kg/s" if t else 'no thickness holds'))
    print('results that the player types'); typed()
    print('tanks'); print_tanks()
    a, b = tank(OXTANK), tank(ALTANK)
    def st(n, o): print(f"  {n:26s} V {o.V:5.3f} m3, holds {o.capacity:5.0f} kg, {o.A:5.2f} m2, barrel {1e3*o.tb:.1f} dome {1e3*o.td:.1f} mm by {o.governs} (needs {1e3*o.need[0]:.2f}), shell {o.shell:4.0f}, line {o.line:4.1f}, all {o.mass:4.0f} kg, rupture margin {o.rupture:.2f}, {o.top/1e5:.2f} bar at its foot when the valve opens, bursts at {o.burst/1e5:.1f} bar, crushed at {o.crush/1e3:.1f} kPa below outside, {o.cycles:.3g} rated cycles, boils {1e3*o.boil:.1f} g/s, work {sum(o.work.values()):.0f} h")
    st('oxygen', a); st('alcohol', b)
    for n, kw in (('longer, 1.62 m', dict(barrel_length=1.62)), ('relief 5 bar', dict(relief_pressure=5e5)), ('relief 12 bar', dict(relief_pressure=12e5)), ('wide, 1.5 m', dict(diameter=1.5, barrel_length=.18)), ('304L', dict(material='304L')), ('foam', dict(insulation='foam')), ('barrel 3.0 mm', dict(barrel_skin=3e-3)), ('outlet 0.07 m', dict(outlet_diameter=.07)), ('outlet 0.15 m', dict(outlet_diameter=.15))): st(n, tank(OXTANK, **kw))
    print('on the stand, oxygen then alcohol')
    for n, x in zip(('oxygen', 'alcohol'), stand(e, a, b)): print(f"  {n}: left over {x['left']:.0f} kg, inlet {x['inlet'][0]/1e5:.2f} to {x['inlet'][1]/1e5:.2f} bar, suction margin {x['margin'][0]:.2f} to {x['margin'][1]:.2f}, dry after {x['dry']:.1f} s, {x['full']:.1f} s if full, least tank pressure setting {x['reg_least']/1e5:.2f} bar")
    for n, x in zip(('oxygen', 'alcohol'), stand(e, tank(OXTANK, outlet_diameter=.07), tank(ALTANK, outlet_diameter=.07))): print(f"  outlet 0.07 m, {n}: inlet {x['inlet'][0]/1e5:.2f} to {x['inlet'][1]/1e5:.2f} bar, margin {x['margin'][1]:.2f}")
    print('the supplied engine, first firing: value, limit, share used'); print_sheet(sheet(e, a, b))
    print('sheets with something else than the supplied article and plan'); print_cases()
    n = engine(chamber_pressure=20., wall_thickness=auto_wall(chamber_pressure=20.)); show('chamber pressure 20 bar, auto', n); print_sheet(sheet(n, a, b)); x = stand(n, a, b); print(f"  dry after {x[0]['dry']:.1f} s")
    print('igniter behind the propellant, spike over rated: '+', '.join(f"{t:.2f} s {spike(e, t):.2f}" for t in (.02, .04, .05, .06, .07, .08, .10, .12, .30)))
    print('the ways to break it that a new design or a plan takes (BEN 5.6)')
    for n_, kw in (('a wall of 1.2 mm', dict(wall_thickness=1.2e-3)), ('holes of 2.5 mm', dict(orifice_diameter=2.5e-3)), ('steel wall', dict(wall_material='steel-304l')), ('area ratio 12', dict(area_ratio=12.))): show(n_, engine(**kw)); x = engine(**kw); print(f"    coolant pushes with {x.load/1e5:.1f} bar on a wall that holds {x.holds/1e5:.1f}; {x.arc:.2f} m of wall")
    thin = tank(ALTANK, material='304L', relief_pressure=8e5, barrel_skin=.4e-3); st('alcohol, 304L 0.4 mm, 8 bar', thin); print('    lines past their limits: '+', '.join(f"{q} {v:.1f} of {l:.1f} {u}" for q, v, l, u, f in sheet(e, a, thin, reg=(2.4e5, 7.5e5)) if f and (f > 1.0001 or f < 0)))
    y = [stand(e, a, b, reg=(1.2e5, 2.2e5))[0]['at'](t) for t in range(0, 31)]; print('  oxygen tank at 1.2 bar: suction margin '+', '.join(f"{t} s {y[t]:.3f}" for t in (0, 10, 14, 15, 16, 20, 30)))
    for reg in (1.05e5, .98*1.05e5, 1.02*1.05e5):          # the level falls with the flow that is left; the regulator's setting is known to 2%
        x, z = stand(e, a, b, reg=(reg, 2.2e5)); pc = e.d['chamber_pressure']*1e5; rated = e.d['pump_inlet_pressure']+1e5; no, na = e.need[0]-OX['pv'], e.need[1]-AL['pv']; sag = []; u_ = 0.
        for _ in range(31): pin = .03+.5*(x['at'](u_)*no+OX['pv']+z['at'](u_)*na+AL['pv']-2*rated)/pc; sag.append(short(x['at'](u_), x['line'], pin, .5*(x['line']*no+z['line']*na)/pc)); u_ += sag[-1]
        print(f"  oxygen tank at {reg/1e5:.2f} bar: suction margin at rated flow "+', '.join(f"{t} s {x['at'](t):.3f}" for t in (0, 10, 20, 30)), '; one standard deviation', round(float(np.hypot(.02*reg, 9e3*.7)/no), 3), f"; the line loses {x['line']:.2f} of the need at rated flow; chamber pressure over rated "+', '.join(f"{t} s {sag[t]:.2f}" for t in (0, 10, 20, 30)))
    print('  chamber pressure over rated by margin over the rated need, without a line: '+', '.join(f"{y_:g} {short(y_):.2f}" for y_ in (.9, .8, .7, .6, .5, .4, .2, .1)))
    lag70 = .6e-3*(16*.70/70)**-.5; nd, fr = P.chug_need(1.0*P.chamber(FUEL, OXID, 1.3, 16., 4., 1.1e5, 'HC', .975, film=.10, tab=TAB)['cs']/e.RT/lag70); print(f"  throttle 0.70: needs a drop of {nd:.3f}, has {.25*.70:.3f}, chugs at {fr/lag70:.0f} Hz")
    print('  gas supply of the alcohol tank shut at ignition:', {k: (round(v[0], 1), round(float(v[1]), 2)) for k, v in starved(e, b).items()})
    print('  draining the alcohol tank with its vent shut and its gas off:', {k: (round(v[0], 1), round(float(v[1]), 2)) for k, v in starved(e, b, p0=PA, flow=10.).items()})
    for n_, t_, p_ in (('steel, 0.4 mm, set to 7.5 bar', thin, 7.5e5), ('aluminum, 1.6 mm, set to 16.5 bar', tank(ALTANK, relief_pressure=17e5, barrel_skin=1.6e-3), 16.5e5)):
        for how, kw in (('290 K', {}), ('275 K', dict(T0=275.)), ('305 K', dict(T0=305.)), ('gas at one temperature', dict(same=True)), ('both, 275 K', dict(T0=275., same=True))):
            top_, hold, when = pressed(e, t_, p_, **kw); print(f"  thin alcohol tank, {n_}, {how}: at most {top_/1e5:.1f} bar. The rated, average and strongest barrel hold "+', '.join(f"{h/1e5:.1f} bar ("+(f"passed at {w:.1f} s)" if w is not None else 'never)') for h, w in zip(hold, when)))
    print('  feed valve shut: the line holds', round(pi/4*.01*3*1141, 1), 'kg of oxygen,', round(pi/4*.01*3*1141/e.ox, 2), 's')
    print('  plans of BEN 5.6, lines past their limits:')
    for n_, kw in (('throttle 0.70', {}), ('70 s', dict(duration=70.)), ('800 kg of alcohol, 45 s', dict(duration=45., load=(1560., 800.))), ('igniter 0.12 s late', dict(igniter_delay=.12)), ('oxygen tank at 1.05 bar', dict(reg=(1.05e5, 2.2e5)))):
        print(f"    {n_}: "+(f"chug {e.chug:.3f} of 0.70" if not kw else ', '.join(f"{q} {v:.4g} of {l:.4g} {u}" for q, v, l, u, f in sheet(e, a, b, **kw) if f and (f > 1.0001 or f < 0))))
    z = np.linspace(-4, 4, 801); wz = np.exp(-z*z/2)/np.exp(-z*z/2).sum(); ring = float((wz*(1-np.exp(-32*.05/(1+np.exp(-(engine(orifice_diameter=2.5e-3).S*(1+.0854*z)-.6)/.04))))).sum()); print(f"  holes of 2.5 mm: {100*ring:.0f}% of the engines ring within a run of 30 s; at least 8 of 20: {1-binom(ring, 7):.3f}")      # the start counts three times; spreads of PRE-M2
    F1 = lambda n: float((wz*(1-np.exp(np.log(.99)*(.215*n*np.exp(np.hypot(.3, .2)*z))**4))).sum())      # the wear rate has the type and unit spread of PRE-M2
    print('  worn bearing, share of units gone by firing: '+', '.join(f"{n} {100*F1(n):.1f}%" for n in (4, 8, 13, 14, 20, 30))+f"; at least 13 of 20 campaigns within 20 firings: {1-binom(F1(20)):.3f}")
    print('  dry with the supplied load after', [round(x['dry'], 1) for x in stand(e, a, b)], 's; with 800 kg of alcohol', round(stand(e, a, b, load=(1560., 800.))[1]['dry'], 1), 's, short by', round(800-stand(e, a, b)[1]['left']-45*e.fu), 'kg at 45 s')
    print('belief'); belief()
    print('the sheet on the first day, with bands'); first_day(e, a, b)
    print('every price is real'); prices()
    print('one firing, 30 s, full tanks')
    ns = N_SENSORS+8
    for ch, nm in ((False, 'same engine again'), (True, 'after a change of engine')):
        j = firing(e, (a, b), (1560., 1200.), ns, ch); print(f"  {nm}: "+', '.join(f"{n} {h:.0f} h {d:.2f} d" for n, h, d in j)+f"; {sum(h for _, h, _ in j):.0f} h, {sum(d for *_, d in j):.1f} days; before the fire {sum(d for n, _, d in j[:3+ch]):.1f}")
    w = sum(e.work.values()); print(f"  building the supplied engine again: {w:.0f} h, {w/DAY_SHOP:.0f} days; the oxygen tank {sum(a.work.values()):.0f} h, the alcohol tank {sum(b.work.values()):.0f} h")
    TOUCH = {'orifices only': ('chamber',), 'wall only': ('cooling',), 'chamber pressure': ('chamber', 'nozzle', 'cooling', 'pumps', 'valves')}
    for n, subs in TOUCH.items(): tool = .8*sum(e.work[s_] for s_ in subs); print(f"  first unit of a new block, {n}: tooling {tool:.0f} h, all {w+tool:.0f} h, {(w+tool)/DAY_SHOP:.0f} days")
    for n_, kw, subs in (('holes 2.5 mm', dict(orifice_diameter=2.5e-3), ('chamber',)), ('20 bar, auto wall', dict(chamber_pressure=20., wall_thickness=auto_wall(chamber_pressure=20.)), TOUCH['chamber pressure'])): x = engine(**kw); w = sum(x.work.values()); tool = .8*sum(x.work[q] for q in subs); print(f"  first unit with {n_}: build {w:.0f} h, drawings and tools {tool:.0f} h, {(w+tool)/DAY_SHOP:.1f} days")


if __name__ == '__main__':
    sys.exit(main())
