"""Every number that docs/design/articles calls its own: the supplied engine and its two tanks, what each parameter
costs, the designs that don't close, what a test teaches, and the hours of work.

This is evidence for the design, not game code. Combustion, contour, heat flux, chug and separation are the functions
of docs/simulation/checks/check_02_propulsion.py, read from that file, so the two can't disagree. The prices marked
[S] were agreed with the simulation team on 26 December 2026 and belong to simulation documents 02, 03 and 15.

Run: python check_engine_and_tank.py     needs numpy and scipy. About 20 seconds.
"""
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
FUEL, OXID = P.Table.PAIRS[TAB.name][:2]
OX = dict(rho=1141., pv=101.3e3, S=(28000., 35000.), eta=.72)
AL = dict(rho=856., pv=5.6e3, S=(11000., 25000.), eta=.70, cp=3200., mu=9e-4, k=.25)
BOIL = np.log([1.013, 10., 16., 20., 26., 30.]), [352.9, 426.3, 446.2, 456.4, 469.2, 476.5]     # bar, K (PRP-M17)
# conductivity W/mK, density kg/m3, limit K (PRP-M6), yield MPa against K [S; the last point, where nothing is left, is ours]
WALL = {'nickel': (60., 8900., 1100., [300, 600, 700, 800, 900, 1000, 1300], [148, 131, 112, 92, 62, 40, 0]),
        'copper-chromium': (330., 8900., 800., [300, 500, 600, 700, 800, 1000], [250, 200, 170, 130, 80, 0]),
        'steel-304l': (25., 7900., 1100., [300, 500, 600, 700, 800, 900, 1000, 1200, 1400], [205, 162, 148, 138, 129, 116, 103, 62, 0])}
BUILD = {'sturdy': (1.6, 1.8, 1.20, .8), 'conventional': (1.0, 1.5, 1.15, 1.0), 'light': (.53, 1.35, 1.10, 1.4)}  # [S]
DAMP = {'none': (1., 0., 0., 0.), 'baffles': (2., -.005, .03, 0.), 'cavities': (1.5, 0., .01, .02), 'baffles-and-cavities': (3., -.005, .04, .02)}  # [S]

FIRST = dict(wall_material='nickel', damping='none', inducers=False, build='sturdy', chamber_pressure=16., throat_diameter=.240,
             area_ratio=4., mixture_ratio=1.30, contraction_ratio=3.0, characteristic_length=1.0, bell_length=.80, film_cooling=.10,
             wall_thickness=2.5e-3, coolant_speed=15., orifice_diameter=5e-3, injector_drop=.25, pump_inlet_pressure=1.57e5,
             peroxide_time=75.)
N_SENSORS = 21


def shell(Dt, eps, CR, Ls, bell):
    x, r = P.contour(Dt, eps, CR, Ls, bell); ds = np.hypot(np.diff(x), np.diff(r)); rm = .5*(r[1:]+r[:-1])
    return x, ds, rm


def engine(solve=True, **kw):
    d = {**FIRST, **kw}; o = types.SimpleNamespace(d=d, why=[])
    pc, eps, mr, Dt, phi, CR, Ls = (d[k] for k in ('chamber_pressure', 'area_ratio', 'mixture_ratio', 'throat_diameter', 'injector_drop', 'contraction_ratio', 'characteristic_length'))
    kd, dcs, dm, dfilm = DAMP[d['damping']]; film = d['film_cooling']+dfilm; ktech, burst, over, kwork = BUILD[d['build']]
    o.eta = .975+np.clip(.01*np.log2(5e-3/d['orifice_diameter']), -.01, .01)+.01*(1-np.exp(3*(1-Ls/1.0)))+dcs     # PRP-M10, [S]
    Fv = 1e5
    for _ in range(40):                                         # the solver takes thrust, the player sets the throat
        ch = P.chamber(FUEL, OXID, mr, pc, eps, Fv, 'HC', o.eta, film=film, tab=TAB); Fv *= (Dt/ch['Dt'])**2
    Fv *= P.eta_div(eps, d['bell_length'])/P.eta_div(eps)
    o.At, o.De, o.mc = pi/4*Dt*Dt, Dt*np.sqrt(eps), ch['mdot']; o.fu = o.mc/(1+mr); o.ox = o.mc-o.fu
    ch['r'] = P.rocket(FUEL, OXID, np.array([ch['mrs'][0]]), pc, eps, True); gas = ch['r']['c']
    Tc, M, cpf = gas['T'][0], gas['M'][0]*1000, gas['cpf'][0]; gf = cpf/(cpf-RU/M); Rg = RU/M; o.RT = .95*Rg*Tc; ac = np.sqrt(gas['gs'][0]*Rg*Tc)
    # chamber and contour
    o.Dc = Dt*np.sqrt(CR); x, ds, rm = shell(Dt, eps, CR, Ls, d['bell_length']); o.length = x[-1]-x[0]; o.lch = -x[0]; o.lnoz = x[-1]
    Rt, Rc = Dt/2, o.Dc/2; Lc = -x[1]; cone = pi*Lc/3*(Rc*Rc+Rc*Rt+Rt*Rt); o.Vc = Ls*o.At; o.Lmin = cone/o.At
    if o.Lmin > Ls: o.why.append('chamber-too-short')
    o.arc = ds.sum(); area = 2*pi*rm*ds; xm = .5*(x[1:]+x[:-1]); o.Ach, o.Anoz = area[xm < 0].sum(), area[xm > 0].sum()
    # coolant passage at the throat [S]
    kw_, rw, o.Tlim, TY, FY = WALL[d['wall_material']]; tw, v = d['wall_thickness'], d['coolant_speed']
    h = o.fu/(AL['rho']*v*pi*(Dt+2*tw)); o.gap = h; Re = 2*AL['rho']*v*h/AL['mu']; o.leff = ((Dt/(2*rm))**2*ds).sum(); o.pj = .5*AL['rho']*v*v*(3+.23*Re**-.2*o.leff/(2*h))
    if h < .5e-3: o.why.append('passage-too-narrow')
    # pumps, turbine: PRP-M5, PRP-M8, [S]
    o.pd = pc*1e5*(1+phi+.03+.21/CR**2), pc*1e5*(1+phi+.03+.21/CR**2)+o.pj; pin = d['pump_inlet_pressure']
    def power(pd, p_in): return sum(m*(p-p_in)/(q['rho']*q['eta']) for m, p, q in ((o.ox, pd[0], OX), (o.fu, pd[1], AL)))
    s = 1 if d['inducers'] else 0
    def speed(p, s=s): return min((max(p-q['pv'], 0)/q['rho']/1.3)**.75*q['S'][s]/2733/np.sqrt(m/q['rho']) for q, m in ((OX, o.ox), (AL, o.fu)))
    o.power = power(o.pd, pin+1e5); o.omega = speed(pin); o.rpm = o.omega*30/pi
    o.need = [q['pv']+q['rho']*(o.omega*np.sqrt(m/q['rho'])/(q['S'][s]/2733))**(4/3) for q, m in ((OX, o.ox), (AL, o.fu))]
    w = P.tw(.37, 1690., 666., 1.30, 18.); o.turbine = o.power/w; To = 666.-w/1690.; Rt_ = 1690*.3/1.3
    o.peroxide = o.turbine*d['peroxide_time']
    It = np.sqrt(1.3*Rt_*To/(1+2*.3))*(2+1/2.6)/g0
    o.Fmain = Fv-PA*o.At*eps; o.F = o.Fmain+o.turbine*It*g0; o.Fv = Fv+o.turbine*It*g0; o.m = o.mc+o.turbine
    o.Isl, o.Iv, o.Imain = o.F/g0/o.m, o.Fv/g0/o.m, o.Fmain/g0/o.mc
    # wall at the throat, PRP-M6
    q850, Q = P.heat(ch, CR, Ls, 850., eps); psi = 1+(gf-1)/2; Taw0 = Tc*(1+(4*gf/(9*gf-5))**(1/3)*(gf-1)/2)/psi
    hg = q850/(Taw0-850.); Taw = Taw0*(1-.7*film); Dh = 2*h; Re = AL['rho']*v*Dh/AL['mu']; hc = .023*AL['k']/Dh*Re**.8*(AL['mu']*AL['cp']/AL['k'])**.4
    o.Tout = 293+Q*(1-1.1*film)/(o.fu*AL['cp']); Tco = .5*(293+o.Tout); U = 1/(tw/kw_+1/hc); T = (hg*Taw+U*Tco)/(hg+U); q = hg*(Taw-T)
    Tb = np.interp(np.log(o.pd[1]/1e5), *BOIL); o.Tboil = Tb
    if Tco+q/hc > Tb+5: T = (hg*Taw+kw_/tw*(Tb+5))/(hg+kw_/tw); q = hg*(Taw-T); o.boils = True
    else: o.boils = False
    if o.Tout > Tb: o.why.append('coolant-boils-away')
    o.T, o.q, o.burnout = T, q, 15e6*np.sqrt(v/20); Tm = T-.5*q*tw/kw_; Fy = max(np.interp(Tm, TY, FY), 1e-9)*1e6; o.Tmean = Tm
    o.tmin = max(1e-3, 1.4*(o.pd[1]-.57*pc*1e5)*Dt/2/Fy)
    # chug, PRP-M9; tone, PRP-M10
    th = Ls*ch['cs']/(Rg*Tc*.95); lag = lambda m: .6e-3*(pc*m/70)**-.5; lo, hi = .02, 2.
    for _ in range(40): md = .5*(lo+hi); lo, hi = (lo, md) if phi*md > P.chug_need(th/lag(md))[0] else (md, hi)
    o.chug = hi; o.fchug = P.chug_need(th/lag(hi))[1]/lag(hi)
    o.f1 = .586*ac/o.Dc; o.S = .1*.8*np.sqrt(2*phi*pc*1e5/AL['rho'])/d['orifice_diameter']/o.f1/kd
    a = pi/4*d['orifice_diameter']**2; o.holes = sum(m/(.8*np.sqrt(2*r_*phi*pc*1e5))/a for m, r_ in ((o.ox, OX['rho']), (o.fu, AL['rho'])))
    if o.holes < 12: o.why.append('too-few-holes')
    # separation at sea level, PRP-M3
    st = TAB(mr, pc, eps); o.sep = st['pepc'][0]*pc*1e5*1.8/PA/P.sep_ratio(st['Me'][0])
    # mass: PRP-M4 with the turbopump and the drawn walls in place of the usual ones [S]
    fit = 1168*(o.Fv/1e6)**.998*(eps/30)**.311*(pc/100)**-.337*ktech
    mtp = lambda P_, om: 1.7*(P_/om)**.6
    p0 = pc*1e5*1.303, pc*1e5*1.626
    def walls(CR_, Ls_, bell_, tw_, pj):
        _, ds_, rm_ = shell(Dt, eps, CR_, Ls_, bell_); outer = np.maximum(1.4*pj*rm_/515e6, 1e-3)
        return (2*pi*rm_*ds_*(tw_*rw+outer*7900.)).sum()
    o.mtp = ktech*mtp(o.power, o.omega) if o.omega > 0 else np.inf
    o.mass = fit*(1+dm)+o.mtp-ktech*mtp(power(p0, 3e5), speed(2e5, 0))+walls(CR, Ls, d['bell_length'], tw, o.pd[1])-walls(3.0, 1.0, .80, 2.5e-3, p0[1])+27.34*(o.peroxide-FIRST['peroxide_time']*o.turbine)/1318.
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
    o.mass = o.shell+foam+o.line; dp = p-PA; o.rupture = Ftu*o.tb/(dp*R)-1; o.burst = PA+Ftu*o.tb/R; o.crush = .69*E*(o.tb/R)**2.5*R/L if L > 0 else np.inf
    sm = 2*dp*R/o.tb; sar = np.sqrt(min(sm, Fty)*sm/2); o.cycles = .25*.5*(sar/sf)**(1/bf)
    o.boil = (10e-3 if d['insulation'] == 'none' else .8e-3)*o.A if d['contents'] == 'lox' else 0.
    o.work = dict(shell=(200+60*o.A)*kw_, gas=120., insulation=15*o.A if foam else 0., outlet=80+40*Dl/.1, assembly=60+8*4.)
    return o


def stand(e, ta, tb, reg=(2.4e5, 2.2e5), load=(1560., 1200.)):
    """The three Articles together on the stand at rated flow: inlet pressures, leftovers, time to the first dry tank."""
    out = []
    for t, q, md, p, ml in ((ta, OX, e.ox, reg[0], load[0]), (tb, AL, e.fu, reg[1], load[1])):
        Al = pi/4*t.d['outlet_diameter']**2; R = t.d['diameter']/2; b = K*R; Q = md/q['rho']; h = .69*(Q*Q/g0)**.2
        left = q['rho']*(pi*R*R*h*h*(3*b-h)/(3*b*b)+Al*t.d['line_length'])
        level = lambda m_: np.interp(m_/q['rho'], [(pi*R*R*y*y*(3*b-y)/(3*b*b)) for y in np.linspace(0, b, 40)]+[t.V-2/3*pi*R*R*b], list(np.linspace(0, b, 40))+[b+t.d['barrel_length']])
        inlet = lambda m_: p+q['rho']*g0*(level(m_)+t.d['line_length'])-5*md*md/(2*q['rho']*Al*Al)
        i = 0 if q is OX else 1; Y = lambda pin: (pin-q['pv'])/(e.need[i]-q['pv'])
        out.append(dict(left=left, inlet=(inlet(ml), inlet(left)), margin=(Y(inlet(ml)), Y(inlet(left))), dry=(ml-left)/md, full=(t.capacity-left)/md,
                        reg_least=e.need[i]-inlet(left)+p))
    return out


# ---------------------------------------------------------------- the Margin Sheet of a firing, documents 02, 03 and 05
PLAN = dict(duration=30., reg=(2.4e5, 2.2e5), load=(1560., 1200.), igniter_delay=-.20, damage=0.)
STAND = dict(thrust=250e3, power=5000., nitrogen=300.)


def spike(e, late):
    """Pressure over rated when propellant at 5% flow meets a flame that comes `late` seconds after it (PRP-M7). Unlit propellant leaves in 0.12 s."""
    return .05*e.mc*.12*(1-np.exp(-max(late, 0.)/.12))*e.RT/e.Vc/(e.d['chamber_pressure']*1e5)


def sheet(e, ta, tb, **kw):
    """Lines as (id, value, limit, unit, share of the limit used). Rated thrust only: off-design running belongs to the simulation."""
    pl = {**PLAN, **kw}; t = pl['duration']; sa, sb = stand(e, ta, tb, pl['reg'], pl['load']); burst, over = BUILD[e.d['build']][1:3]; ns = N_SENSORS+8
    gas = sum(1.1*p*(T.V-(m-f*t)/r)/(296.8*290.) for p, T, m, f, r in zip(pl['reg'], (ta, tb), pl['load'], (e.ox, e.fu), (1141., 856.)))
    inl = [x['inlet'][0]+(x['inlet'][1]-x['inlet'][0])*min(t/x['dry'], 1.) for x in (sa, sb)]
    Y = [(p-q['pv'])/(n-q['pv']) for p, q, n in zip(inl, (OX, AL), e.need)]; pmax = max(1.09, spike(e, pl['igniter_delay'])); mp = e.peroxide; D = pl['damage']+.2+t/2000
    up = lambda n, v, l, u: (n, v, l, u, v/l); lo = lambda n, v, l, u: (n, v, l, u, l/v)
    L = [('dry-mass', e.mass, None, 'kg', None), ('tank-mass', ta.mass+tb.mass, None, 'kg', None), ('instruments', .2*ns, None, 'kg', None)]
    for n, x, m, f in (('oxygen-left', sa, pl['load'][0], e.ox), ('alcohol-left', sb, pl['load'][1], e.fu)): L.append((n, m-x['left']-f*t, 0., 'kg', f*t/(m-x['left'])))
    L += [('pump-power', e.power/1e3, None, 'kW', None), up('electric-power', (150+200+5*ns)/1e3, STAND['power']/1e3, 'kW'),
          ('throat-wall', e.T, e.Tlim, 'K', (e.T-293)/(e.Tlim-293)), up('burnout', e.q/1e6, .85*e.burnout/1e6, 'MW/m2'), ('coolant-outlet', e.Tout, e.Tboil, 'K', (e.Tout-293)/(e.Tboil-293)),
          up('nitrogen', gas, STAND['nitrogen'], 'kg'), up('turbine-gas', e.turbine*t, mp, 'kg'), ('boil-off', 60*ta.boil, None, 'kg/min', None),
          up('chamber-pressure', pmax*e.d['chamber_pressure'], 1.2*e.d['chamber_pressure'], 'bar'), up('pump-speed', e.rpm, over*e.rpm, 'rpm'),
          lo('oxygen-suction', Y[0], 1., ''), lo('alcohol-suction', Y[1], 1., ''), up('chug', e.chug, 1., ''), up('tone', e.S, .40, ''), lo('separation', e.sep, 1., ''),
          up('wall-strength', 1e3*e.tmin, 1e3*e.d['wall_thickness'], 'mm'), up('wear', D, .8, '')]
    for n, T, p in (('oxygen', ta, pl['reg'][0]), ('alcohol', tb, pl['reg'][1])):
        L += [up(n+'-tank-relief', p/1e5, T.d['relief_pressure']/1e5, 'bar'), up(n+'-tank-skin', 1e3*T.need[0], 1e3*T.tb, 'mm'), up(n+'-tank-cycles', 1., T.cycles, '')]
    return L+[up('thrust-on-stand', e.F/1e3, STAND['thrust']/1e3, 'kN')]


def print_sheet(L):
    for n, v, l, u, sh in L: print(f"  {n:22s} {v:10.3f} {'' if l is None else format(l, '10.3f'):>10s} {u:7s} {'' if sh is None else format(100*sh, '4.0f')+'%'}")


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
    P0 = np.diag(TYPE); J0 = np.diag(np.concatenate([TYPE, BIAS])); J, _ = fire(J0, 6)
    pr = lambda n, a: print(f"  {n}: thrust {a[0]:.2f}%, specific impulse {a[1]:.2f}%")
    print('  one standard deviation'); pr('a block with nothing like it before', nxt(J0)); pr('next unit after six units fired once each', nxt(J))
    J7, m = fire(J, 1); pr('that unit after its first firing', own(m)); pr('the unit after it', nxt(J7))
    for n in range(2, 5):
        for H in ROWS: m = kalman(m, H, REP)
        pr(f'the same unit after {n} firings', own(m))
    e0 = engine()
    for nm, kw in (('chamber pressure 17 bar', dict(chamber_pressure=17.)), ('chamber pressure 20 bar', dict(chamber_pressure=20.)), ('chamber pressure 25 bar', dict(chamber_pressure=25.)), ('throat 0.30 m', dict(throat_diameter=.30)),
                   ('mixture 1.40', dict(mixture_ratio=1.40)), ('area ratio 6', dict(area_ratio=6.))):
        e = engine(**kw); dl = np.array([np.log(e.d['chamber_pressure']/16.)/.5, np.log(e.Fv/e0.Fv) if nm != 'area ratio 6' else 0., (e.d['mixture_ratio']-1.30)/1.52/.15]); r = np.exp(-dl@dl/2)
        N = J.copy(); N[:2, :2] = r*r*J[:2, :2]+(1-r*r)*P0; N[:2, 2:] *= r; N[2:, :2] *= r; _, m = fire(N, 1)
        a, b = nxt(N), own(m); print(f"  {nm}: likeness {r:.2f}; first unit {a[0]:.2f}%, {a[1]:.2f}%; after one firing {b[0]:.2f}%, {b[1]:.2f}%")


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
          ('F', 'steel-304l', dict(wall_material='steel-304l', wall_thickness=None)), ('G', 'fine holes, baffles', dict(orifice_diameter=2.5e-3, damping='baffles')),
          ('H', 'light, with inducers', dict(build='light', inducers=True)), ('I', 'short chamber, fuel-rich', dict(build='conventional', mixture_ratio=1.10, contraction_ratio=2., characteristic_length=.8)),
          ('J', 'long bell, no film', dict(bell_length=1., film_cooling=0., injector_drop=.35, damping='cavities')))


def drafts():
    out = []
    for i, n, kw in DRAFTS:
        kw = dict(kw)
        if 'wall_thickness' in kw: kw['wall_thickness'] = auto_wall(**{k: v for k, v in kw.items() if k != 'wall_thickness'})
        out.append((i, n, kw, engine(**kw)))
    return out


NAMES = dict(chamber_pressure=('Chamber pressure', 'bar', 1), throat_diameter=('Throat', 'm', 1), area_ratio=('Area ratio', '', 1), mixture_ratio=('Mixture ratio', '', 1), contraction_ratio=('Contraction ratio', '', 1),
             characteristic_length=('Characteristic length', 'm', 1), bell_length=('Bell length', '', 1), film_cooling=('Film cooling', '', 1), wall_thickness=('Wall', 'mm', 1e3), coolant_speed=('Coolant speed', 'm/s', 1),
             orifice_diameter=('Holes', 'mm', 1e3), injector_drop=('Injector drop', '', 1), pump_inlet_pressure=('Lowest inlet', 'bar', 1e-5), peroxide_time=('Peroxide', 's', 1), wall_material=('Wall metal', '', 0), damping=('Damping', '', 0),
             inducers=('Inducers', '', 0), build=('Build', '', 0))


def print_edits():
    print('| Change | Thrust, kN | Specific impulse, sea and vacuum, s | Dry mass, kg | Peroxide, kg/s | Throat wall, K | Wall needed, mm | Flux over burnout | Chugs below | Tone index | Pump speed, rpm | Work, h |'); print('|'+'---|'*12)
    def row(n, e): print(f"| {n} | {e.F/1e3:.1f} | {e.Isl:.1f}, {e.Iv:.1f} | {e.mass:.0f} | {e.turbine:.2f} | {e.T:.0f} | {e.tmin:.2f} | {e.q/e.burnout:.2f} | {e.chug:.2f} | {e.S:.2f} | {e.rpm:,.0f} | {sum(e.work.values()):,.0f} |".replace(f"{e.tmin:.2f} |", f"{1e3*e.tmin:.2f} |", 1))
    row('**Supplied**', engine())
    for k, vals in EDITS:
        n, u, f = NAMES[k]
        for v in vals: row(f"{n} "+('fitted' if v is True else v if isinstance(v, str) else f"{v*f:g} {u}".strip()), engine(**{k: v}))


def print_drafts():
    D = drafts(); row = lambda n, f: print(f"| {n} | "+' | '.join(f(e) for *_, e in D)+' |')
    for i, n, kw, _ in D: print(' ', i, n, kw)
    print('| Figure | '+' | '.join(i for i, *_ in D)+' |'); print('|---|'+'---|'*len(D))
    row('Thrust at sea level, kN', lambda e: f"{e.F/1e3:.1f}"); row('Thrust in vacuum, kN', lambda e: f"{e.Fv/1e3:.1f}"); row('Specific impulse at sea level, s', lambda e: f"{e.Isl:.1f}")
    row('Specific impulse in vacuum, s', lambda e: f"{e.Iv:.1f}"); row('Oxygen, kg/s', lambda e: f"{e.ox:.2f}"); row('Alcohol, kg/s', lambda e: f"{e.fu:.2f}"); row('Peroxide, kg/s', lambda e: f"{e.turbine:.3f}")
    row('Dry mass, kg', lambda e: f"{e.mass:.1f}"); row('Length, m', lambda e: f"{e.length:.3f}"); row('Exit diameter, m', lambda e: f"{e.De:.3f}"); row('Chamber diameter, m', lambda e: f"{e.Dc:.3f}")
    row('Coolant passage, mm', lambda e: f"{1e3*e.gap:.2f}"); row('Wall, mm', lambda e: f"{1e3*e.d['wall_thickness']:.1f}"); row('Wall needed, mm', lambda e: f"{1e3*e.tmin:.2f}"); row('Throat wall, K', lambda e: f"{e.T:.0f}")
    row('Heat flux, MW/m²', lambda e: f"{e.q/1e6:.2f}"); row('Flux over burnout', lambda e: f"{e.q/e.burnout:.2f}"); row('Coolant out, K', lambda e: f"{e.Tout:.0f}")
    row('Oxygen pump outlet, bar', lambda e: f"{e.pd[0]/1e5:.1f}"); row('Alcohol pump outlet, bar', lambda e: f"{e.pd[1]/1e5:.1f}"); row('Pump power, kW', lambda e: f"{e.power/1e3:.0f}"); row('Pump speed, rpm', lambda e: f"{e.rpm:.0f}")
    row('Oxygen inlet needs, bar', lambda e: f"{e.need[0]/1e5:.2f}"); row('Alcohol inlet needs, bar', lambda e: f"{e.need[1]/1e5:.2f}"); row('Chugs below, share of thrust', lambda e: f"{e.chug:.2f}")
    row('First tone, Hz', lambda e: f"{e.f1:.0f}"); row('Tone index', lambda e: f"{e.S:.2f}"); row('Separation margin', lambda e: f"{e.sep:.2f}"); row('Injector holes', lambda e: f"{e.holes:.0f}"); row('Work to build, h', lambda e: f"{sum(e.work.values()):.0f}")


def main():
    e = engine(); show('supplied engine', e)
    print('  '+', '.join(f"{k} {v:.4g}" for k, v in vars(e).items() if isinstance(v, (float, np.floating)))); print('  pump outlets, bar', [round(p/1e5, 2) for p in e.pd], 'work', {k: round(v) for k, v in e.work.items()})
    print('one change at a time'); print_edits()
    print('drafts to reproduce'); print_drafts()
    print('designs that do not close')
    for kw in (dict(throat_diameter=.05), dict(throat_diameter=.03), dict(coolant_speed=60.), dict(throat_diameter=.6, contraction_ratio=5., characteristic_length=.6), dict(throat_diameter=.08, orifice_diameter=8e-3), dict(mixture_ratio=2., area_ratio=40., chamber_pressure=60.)): show(str(kw), engine(**kw))
    print('the thinnest wall that holds, by chamber pressure')
    for w in WALL:
        for pc in (16., 18., 20., 21., 22., 25., 30., 40.):
            t = auto_wall(chamber_pressure=pc, wall_material=w); e_ = engine(chamber_pressure=pc, wall_material=w, wall_thickness=t) if t else None
            print(f"  {w} {pc:.0f} bar: "+(f"{1e3*t:.1f} mm, {e_.T:.0f} K of {e_.Tlim:.0f}, flux {e_.q/e_.burnout:.2f} of burnout" if t else 'no thickness holds'))
    print('walls at 20 bar by coolant speed')
    for v in (10., 12., 15., 18., 20.):
        t = auto_wall(chamber_pressure=20., coolant_speed=v); e_ = engine(chamber_pressure=20., coolant_speed=v, wall_thickness=t) if t else None
        print(f"  {v:.0f} m/s: "+(f"{1e3*t:.1f} mm, {e_.T:.0f} K, flux {e_.q/e_.burnout:.2f} of burnout, peroxide {e_.turbine:.2f} kg/s" if t else 'no thickness holds'))
    print('tanks')
    a, b = tank(OXTANK), tank(ALTANK)
    def st(n, o): print(f"  {n:26s} V {o.V:5.3f} m3, holds {o.capacity:5.0f} kg, {o.A:5.2f} m2, barrel {1e3*o.tb:.1f} dome {1e3*o.td:.1f} mm by {o.governs} (needs {1e3*o.need[0]:.2f}), shell {o.shell:4.0f}, line {o.line:4.1f}, all {o.mass:4.0f} kg, rupture margin {o.rupture:.2f}, bursts at {o.burst/1e5:.1f} bar, crushed at {o.crush/1e3:.1f} kPa below outside, {o.cycles:.3g} rated cycles, boils {1e3*o.boil:.0f} g/s, work {sum(o.work.values()):.0f} h")
    st('oxygen', a); st('alcohol', b)
    for n, kw in (('longer, 1.62 m', dict(barrel_length=1.62)), ('relief 5 bar', dict(relief_pressure=5e5)), ('relief 12 bar', dict(relief_pressure=12e5)), ('wide, 1.5 m', dict(diameter=1.5, barrel_length=.182)), ('304L', dict(material='304L')), ('foam', dict(insulation='foam')), ('barrel 3.0 mm', dict(barrel_skin=3e-3)), ('outlet 0.07 m', dict(outlet_diameter=.07)), ('outlet 0.15 m', dict(outlet_diameter=.15))): st(n, tank(OXTANK, **kw))
    print('on the stand, oxygen then alcohol')
    for n, x in zip(('oxygen', 'alcohol'), stand(e, a, b)): print(f"  {n}: left over {x['left']:.0f} kg, inlet {x['inlet'][0]/1e5:.2f} to {x['inlet'][1]/1e5:.2f} bar, suction margin {x['margin'][0]:.2f} to {x['margin'][1]:.2f}, dry after {x['dry']:.1f} s, {x['full']:.1f} s if full, least tank pressure setting {x['reg_least']/1e5:.2f} bar")
    for n, x in zip(('oxygen', 'alcohol'), stand(e, tank(OXTANK, outlet_diameter=.07), tank(ALTANK, outlet_diameter=.07))): print(f"  outlet 0.07 m, {n}: inlet {x['inlet'][0]/1e5:.2f} to {x['inlet'][1]/1e5:.2f} bar, margin {x['margin'][1]:.2f}")
    print('the supplied engine, first firing: value, limit, share used'); print_sheet(sheet(e, a, b))
    n = engine(chamber_pressure=20., wall_thickness=auto_wall(chamber_pressure=20.)); show('chamber pressure 20 bar, auto', n); print_sheet(sheet(n, a, b)); x = stand(n, a, b); print(f"  dry after {x[0]['dry']:.1f} s")
    print('igniter behind the propellant, spike over rated: '+', '.join(f"{t:.2f} s {spike(e, t):.2f}" for t in (.02, .04, .05, .06, .07, .08, .10, .30)))
    print('trim, seconds to a dry oxygen and alcohol tank: '+', '.join(f"{tr:+.1f} {(1560-50)/(e.mc*r/(1+r)):.1f}/{(1200-38)/(e.mc/(1+r)):.1f}" for tr in (-.1, 0., .1) for r in (1.3*(1+tr),)))
    print('belief'); belief()
    print('one firing, 30 s, full tanks')
    ns = N_SENSORS+8
    for ch, nm in ((False, 'same engine again'), (True, 'after a change of engine')):
        j = firing(e, (a, b), (1560., 1200.), ns, ch); print(f"  {nm}: "+', '.join(f"{n} {h:.0f} h {d:.2f} d" for n, h, d in j)+f"; {sum(h for _, h, _ in j):.0f} h, {sum(d for *_, d in j):.1f} days; before the fire {sum(d for n, _, d in j[:3+ch]):.1f}")
    w = sum(e.work.values()); print(f"  building the supplied engine again: {w:.0f} h, {w/DAY_SHOP:.0f} days; the oxygen tank {sum(a.work.values()):.0f} h, the alcohol tank {sum(b.work.values()):.0f} h")
    TOUCH = {'orifices only': ('chamber',), 'wall only': ('cooling',), 'chamber pressure': ('chamber', 'nozzle', 'cooling', 'pumps', 'valves')}
    for n, subs in TOUCH.items(): tool = .8*sum(e.work[s_] for s_ in subs); print(f"  first unit of a new block, {n}: tooling {tool:.0f} h, all {w+tool:.0f} h, {(w+tool)/DAY_SHOP:.0f} days")


if __name__ == '__main__':
    sys.exit(main())
