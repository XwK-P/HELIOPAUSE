"""Every number that documents 07 to 10 of docs/design/articles call their own: the mass, power, figures and hours of each
kind of part that the stand doesn't need, and three whole vehicles built from them.

This is evidence for the design, not game code. Physics comes from the scripts in docs/simulation/checks, read from those
files. Mass and power of real hardware come from the sources listed in document 06, section 6.6.
Marks: [S] a rule of the simulation documents, [R] a rule through published hardware, [F] a first figure of ours.

Run: python check_families.py          about a minute, numpy and scipy
"""
import math
import os
import sys
import types
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SIM = os.path.join(HERE, '..', '..', '..', 'simulation', 'checks')
g0, PA, pi, C = 9.80665, 101325., math.pi, 299792458.
db = lambda x: 10*math.log10(x)


def load(path, cut=None):
    """A script of the simulation team, or our own of the stand, as a module without its main part."""
    m = types.ModuleType(os.path.basename(path)[:-3]); m.__file__ = path; src = open(path, encoding='utf-8').read()
    exec(compile(src.split(cut)[0] if cut else src, path, 'exec'), m.__dict__); return m


ENG = load(os.path.join(HERE, 'check_engine_and_tank.py'))                          # engine(), tank()
STR = load(os.path.join(SIM, 'check_03_structures.py'), '\ndef assemble(')           # shells: STR-M2
SUB = load(os.path.join(SIM, 'check_mission_suborbital.py'))                         # air, drag, a suborbital flight
AER = load(os.path.join(SIM, 'check_04_aero.py'))                                    # entry and heat shield
PRP = ENG.P                                                                         # solid grains: PRP-M14
NS = types.SimpleNamespace

up = lambda x, step: math.ceil(round(x/step, 6))*step                                # a sized number goes up to its step
SENSOR = .2                                                                          # kg for each sensor, 1.8
FITTED = dict(engine=ENG.N_SENSORS, tank=4, water=1, guidance=3, recovery=3, joint=1, jets=2, solid=1, power=3, radio=1, bus=3, capsule=2, cabin=9, instrument=1)   # how many each kind has by default, from its table of channels


# ---------------------------------------------------------------- 8.1 hull section
# density, modulus, ultimate and yield strength, thinnest sheet, work on it: STR-M1, STR-M2. The gauge of titanium and its work are [F]
METAL = {'al-2219': (2840., 72.4e9, 434e6, 352e6, 1.6e-3, 1.0), 'steel-304l': (7900., 193e9, 515e6, 205e6, .4e-3, .8),
         'ti-6al-4v': (4430., 110e9, 896e6, 827e6, .5e-3, 2.5)}
NOF = 1.80                                                                           # as-built over ideal wall, STR-M2
HULL = dict(material='al-2219', construction='plain', fins='none', lower_diameter=1.10, upper_diameter=1.10, length=.85, skin=None,
            engine_mounts=0, frame_thrust=0., fin_span=0., fin_root=0., fin_tip=0., rudders='none', water_ballast=0.)
N_FIN = {'none': 0, 'three': 3, 'four': 4}


def cone_area(d1, d2, L): return pi*(d1+d2)/2*math.hypot(L, (d1-d2)/2)


def holds(d, t, material, construction):
    """Ultimate line load N/m that a wall of t carries in compression: STR-M2, plain skin with the knock-down of a cylinder, stiffened without."""
    rho, E, Fu, Fy = METAL[material][:4]; R = max(d/2, .05)
    k = STR.gamma_axial(R/t) if construction == 'plain' else 1.
    return min(.605*k*E*t*t/R, Fy*t)


def hull(load=0., **kw):
    """load: line load N/m at limit, worst over the flight, at the lower end."""
    d = {**HULL, **kw}; o = NS(d=d, why=[]); rho, E, Fu, Fy, gauge, kw_ = METAL[d['material']]; D1, D2, L = d['lower_diameter'], d['upper_diameter'], d['length']
    R = max(D1, D2)/2; o.area = cone_area(D1, D2, L); wall = STR.t_monocoque if d['construction'] == 'plain' else STR.t_stiffened
    need = wall(STR.FS_ULT*load, R, E, Fy); o.need = need; o.skin = d['skin'] or max(up(need, 1e-4), gauge)
    if o.skin > 20e-3: o.why.append('no-skin-holds')
    o.governs = 'the player' if d['skin'] else 'load' if need > gauge else 'thinnest sheet'; o.holds = holds(2*R, o.skin, d['material'], d['construction'])/STR.FS_ULT
    o.shell = NOF*rho*o.area*o.skin; T = d['frame_thrust'] if d['engine_mounts'] else 0.; o.frame = 2.55e-4*T                                   # [S] STR-M3
    o.fin_area = (d['fin_root']+d['fin_tip'])/2*d['fin_span']; n = N_FIN[d['fins']]; o.fins = 9.2*n*o.fin_area; rud = n if d['rudders'] == 'fitted' else 0     # [R] one light fin of the 1950s
    o.rudder = 2*.15*o.fin_area*3.0*(rud > 0); o.fins += 3.*rud                                                                                # [F] two rudders of 15% of a fin: side force for each Pa and radian; 3 kg each
    W = d['water_ballast']; o.bag = 3+.03*W if W else 0.                             # [F] a bag, its two outlets and a bottle of gas
    o.mass = o.shell+o.frame+o.fins+o.bag; o.volume = pi*L/12*(D1*D1+D1*D2+D2*D2)
    if W/1000. > .85*o.volume: o.why.append('water-does-not-fit')
    rib = 1. if d['construction'] == 'plain' else 2.2                                                                                          # [F]
    o.work = dict(shell=(60+45*o.area*rib)*kw_, frame=(100+6*math.sqrt(T/1e3)*d['engine_mounts']**.5*2 if T else 0.), fins=n*(20+40*o.fin_area)+20*rud, ballast=40.+.1*W if W else 0., assembly=40.)
    return o


# ---------------------------------------------------------------- 8.2 guidance unit
UNIT = {'none': (0., 0., 0.), 'free-gyros': (14., 250., 300.), 'platform': (50., 240., 1500.)}      # kg, W [R], hours [F]
PROGRAM = {'none': (0., 0., 0.), 'clock': (1.1, 2., 40.), 'speed-cutoff': (5.7, 20., 200.), 'computer': (27., 90., 1200.)}
GUIDE = dict(inertial_unit='free-gyros', program='speed-cutoff', steering='jet-vanes', steering_angle=10., vane_area=.040, battery_energy=400.,
             radio_power=2., copies=1)
BITS = 40e3                                                                          # telemetry of a rocket: 40 channels at 100 readings of 10 bits a second [F]


def reach(P, gain=12., T=1500., f=230e6, rate=BITS, ebn0=9.6, hold=2.):
    """Slant range m at which the range station still reads the telemetry, GNC-M16: a whip of 0 dBi, a helix of 12 dBi on the ground [F]."""
    if P <= 0: return 0.
    room = db(P*1e3)+gain-.3-.05-(db(1.380649e-23*T)+30)-db(rate)-2.-ebn0-hold; return 10**(room/20)*C/(4*pi*f)


def guidance(thrust=93.8e3, pc=16e5, engines=1, Rt=.12, **kw):
    d = {**GUIDE, **kw}; o = NS(d=d, why=[]); n = d['copies']; u, p = UNIT[d['inertial_unit']], PROGRAM[d['program']]; st = d['steering']
    pilot = (7.7, 143., 200.) if st != 'none' else (0., 0., 0.)                                                                               # [R] control electronics of Gemini, amplifiers of Vanguard
    P = d['radio_power']; radio = (.3+.35*P+5.3, 9+4*P+5.7, 80.) if P else (0., 0., 0.)                                                         # [R] transmitter, command receiver and decoder
    boxes = n*(u[0]+p[0]+pilot[0]+radio[0]); o.battery = d['battery_energy']/130.                                                              # [S] THP-M13
    if st == 'jet-vanes': o.steer = 4*engines*(4.+.1*d['steering_angle']+36*d['vane_area']); o.psteer = (40.+2*d['steering_angle'])*engines    # [F] four carbon vanes 2 cm thick, each with a motor that turns it that far
    elif st == 'gimbal': o.steer = engines*237.8*(thrust/engines/pc)**.9375; o.psteer = engines*(50+1.5*.01*thrust/engines*Rt*math.radians(d['steering_angle']))    # [S] STR-M3, PRP-M12
    else: o.steer = o.psteer = 0.
    o.mass = 1.2*boxes+o.battery+o.steer                                                                                                      # [F] a fifth for trays and wires
    o.power = n*(u[1]+p[1]+pilot[1]+radio[1])+o.psteer; o.time = .9*d['battery_energy']*3600/o.power if o.power else 0.                               # [F] a tenth stays in the battery
    o.reach = reach(P); o.force = None
    o.work = dict(sensing=n*u[2], program=n*p[2], steering=pilot[2]*n+(30*4*engines if st == 'jet-vanes' else 150.*engines if st == 'gimbal' else 0.),
                  supply=20+.02*d['battery_energy'], radio=n*radio[2], assembly=60.)
    if not o.mass: o.why.append('nothing-in-it')
    return o


# ---------------------------------------------------------------- 8.3 parachute pack
CHUTE = dict(mains=1, main_diameter=17., reefing='reefed', reefed_share=.15, reefed_time=8., reefed_rating=1500., main_rating=650., drogue='ribbon', drogue_diameter=4.0, drogue_rating=1000., float_volume=.75, beacon_hours=24.)
RIBBON, WHOLE, HELD, FREED = (10., 1., 1.05), (8., 1., 1.10), (30., .75, 1.00), (2.8, 1., 1.32)      # [S] AER-M12: filling, exponent, load factor; a drogue, a ringsail at once, while reefed, from there to whole


def cd_main(D): return float(np.interp(D, [20., 26., 39.], [.73, .80, .88]))         # [S] AER-M12


def most(D): return float(np.interp(D, [9., 26., 56.], [12e3, 5.8e3, 3.8e3])), float(np.interp(D, [20., 39.], [1e3, .5e3]))      # [S] AER-M12: highest rated pressure, reefed and whole


def fill(q, z, m, own, CdS, D, stages, dt=.005):
    """AER-M12, straight down from line stretch at the pressure q and the height z. stages: (share from, share to, numbers, seconds or None). Returns the greatest pull N in each stage, the pressure at which the last one begins, and the height used until it is open."""
    v = math.sqrt(2*q/SUB.atm(z)[0]); z0 = z; peaks = []; x = stages[0][0]
    for a, b, (K, n, cx), held in stages:
        a = x if peaks else a; t = top = 0.; full = K*D/v; begins = .5*SUB.atm(z)[0]*v*v
        while t < (held if held is not None else full+.6):
            q = .5*SUB.atm(z)[0]*v*v; g = (t/full)**n*cx if t < full else cx-(cx-1)*min(max((t-full-.1)/.5, 0.), 1.); x = a+(b-a)*g; F = q*CdS*x; top = max(top, F); v += (g0-(F+q*own)/m)*dt; z -= v*dt; t += dt
        peaks.append(top)
    return peaks, begins, z0-z


H_MAIN, H_DROGUE = 3e3, 6e3                                                         # m at which the rated loads count the parachutes as opened [F]


def loads(d, m, own=1., z=H_MAIN, zd=H_DROGUE):
    """What each parachute is made for and what it meets, AER-M12. The rated load of a stage is its pull when it begins at the rated pressure. The craft comes to the mains at the steady speed under its drogue."""
    n, D, share = d['mains'], d['main_diameter'], d['reefed_share']; k = 1.2 if n > 1 else 1.; CdS = pi*D*D/4*cd_main(D)*(.9 if n > 1 else 1.); m1, own1 = m/n, own/n; o = NS(); reefed = d['reefing'] == 'reefed'
    Sd = .55*pi/4*d['drogue_diameter']**2 if d['drogue'] != 'none' else 0.; o.q = m*g0/(own+Sd)
    o.drogue = fill(d['drogue_rating'], zd, m, own, Sd, d['drogue_diameter'], [(0., 1., RIBBON, None)])[0][0] if Sd else 0.
    if reefed:
        o.held = k*fill(d['reefed_rating'], z, m1, own1, CdS, D, [(0., share, HELD, d['reefed_time'])])[0][0]; o.whole = k*fill(d['main_rating'], z, m1, own1, CdS, D, [(share, 1., FREED, None)])[0][0]
        (a, b), o.q2, o.height = fill(o.q, z, m1, own1, CdS, D, [(0., share, HELD, d['reefed_time']), (share, 1., FREED, None)]); o.pulls = [k*a, k*b]; o.use = max(k*a/o.held, k*b/o.whole)
    else:
        o.held = 0.; o.whole = k*fill(d['main_rating'], z, m1, own1, CdS, D, [(0., 1., WHOLE, None)])[0][0]; (a,), o.q2, o.height = fill(o.q, z, m1, own1, CdS, D, [(0., 1., WHOLE, None)]); o.pulls = [k*a]; o.use = k*a/o.whole
    o.F = max(o.pulls); return o


def recovery(landing=700., tight=0., own=1., **kw):
    """landing: kg that hang on it at the end. tight: m3 of closed rooms that float with it, which only a capsule has."""
    d = {**CHUTE, **kw}; landing = math.ceil(landing-1e-9)                            # whole kilograms, so that the passes of a vehicle end
    if d['reefing'] == 'at-once': d.update(reefed_share=0., reefed_time=0., reefed_rating=0.)
    if d['drogue'] == 'none': d.update(drogue_diameter=0., drogue_rating=0.)
    o = NS(d=d, why=[]); n, D = d['mains'], d['main_diameter']; o.opens = loads(d, landing, own); top = most(D)
    if d['reefed_rating'] > top[0]+.1 or d['main_rating'] > top[1]+.1: o.why.append('rated-too-high')
    one = .65*6.8e-4*D**.84*(o.opens.whole**.80+(o.opens.held or o.opens.whole)**.80)/2; o.main = n*one                                    # [R] a fit through ribbon parachutes, times 0.65 for ringsails. [F] half of it, the crown, for the load while held, the other half, skirt and lines, for that after the cut
    o.drogue = 6.8e-4*o.opens.drogue**.80*d['drogue_diameter']**.84 if d['drogue'] != 'none' else 0.
    o.reef = n*(d['reefing'] == 'reefed')*1.                                                                                                       # [F]
    o.float = 1+15*d['float_volume'] if d['float_volume'] else 0.; o.beacon = 1.8+4.5+10*d['beacon_hours']/130 if d['beacon_hours'] else 0.       # [R] beacon and light of Gemini
    o.mass = 1.18*(o.main+o.drogue+o.reef)+2.3+o.float+o.beacon
    o.drag = n*pi*D*D/4*cd_main(D)*(.9 if n > 1 else 1.); o.speed = math.sqrt(2*landing*g0/(1.225*o.drag)); o.floats = 1025*(d['float_volume']+tight)
    o.work = dict(canopies=60+2.5*(o.main+o.drogue)+20*n+10*o.reef, floats=20.*(d['float_volume'] > 0)+15*(d['beacon_hours'] > 0), assembly=40.)
    return o


# ---------------------------------------------------------------- 8.4 joint, 8.5 fairing
JOINT = dict(diameter=1.10, release='bolts', push='springs', push_energy=300., push_impulse=0., spin_impulse=0.)
RELEASE = {'bolts': (500e3, 6.0), 'clamp-band': (80e3, 2.5)}                          # line load N/m it holds, kg per meter of ring [F]


def joint(above=400., below=900., **kw):
    d = {**JOINT, **kw}; o = NS(d=d, why=[]); N, m = RELEASE[d['release']]; mu = above*below/(above+below)
    motor = lambda I: 2.5*I/(230*g0)                                                                                                        # [S] specific impulse, [R] 1.5 kg of motor for each kg of powder at 1 s
    E, J = (d['push_energy'] if d['push'] == 'springs' else 0.), (d['push_impulse'] if d['push'] == 'small-motors' else 0.)
    o.mass = .4+m*pi*d['diameter']+E/60.+motor(J)+motor(d['spin_impulse'])                                                                    # [F] springs of 60 J for each kg with their cups
    o.speed = math.sqrt(2*E/mu)+J/mu; o.holds = N
    o.work = dict(ring=40+30*d['diameter'], push={'none': 0., 'springs': 20., 'small-motors': 60.}[d['push']]+(40. if d['spin_impulse'] else 0.), assembly=20.); return o


FAIR = dict(diameter=1.10, base_diameter=1.10, barrel_length=1.0, nose_length=1.8)


def fairing(**kw):
    d = {**FAIR, **kw}; o = NS(d=d, why=[]); D, B = d['diameter'], d['base_diameter']
    o.area = cone_area(D, 0., d['nose_length'])+pi*D*d['barrel_length']+cone_area(D, B, abs(D-B)/2/math.tan(math.radians(15)))
    o.mass = 4.95*o.area**1.15; o.volume = pi*D*D/4*(d['barrel_length']+d['nose_length']/3)                                                     # [S] STR-M3
    o.work = dict(shell=60+30*o.area, assembly=40.); return o


# ---------------------------------------------------------------- 8.6 jets
GAS = {'cold-nitrogen': (76.*.92, 0., 1.), 'hydrogen-peroxide': (171*.93, 1392., 1.3), 'hydrazine': (240*.93, 1006., 1.6), 'nto-mmh': (342*.87, 1200., 2.2)}   # s [S] PRP-M16, kg/m3, work [F]
LAYOUT = {'spinner': 4, 'six': 6, 'twelve': 12, 'sixteen': 16}
JETS = dict(propellant='cold-nitrogen', layout='six', thrust=10., propellant_mass=5., strings=1)


def jets(inertia=600., arm=.55, **kw):
    d = {**JETS, **kw}; o = NS(d=d, why=[]); I, rho, k = GAS[d['propellant']]; n = LAYOUT[d['layout']]*d['strings']; F, m = d['thrust'], d['propellant_mass']; o.count = n
    cold = d['propellant'] == 'cold-nitrogen'; o.jets = n*((.10+.003*F) if cold else (.30+.0085*F)+(.3 if d['propellant'] == 'nto-mmh' else 0.))   # [R]
    o.tank = 299.8*m/250.+2 if cold else (2 if d['propellant'] == 'nto-mmh' else 1)*3+71.2*m/rho/.75                                            # [R] gas at 240 bar; bladder tanks a quarter full of gas
    o.feed = 1.0*d['strings']+.09*n+(.3 if not cold else 0.); o.dry = o.jets+o.tank+o.feed; o.mass = o.dry; o.isp = I
    o.impulse = .97*m*I*g0; o.turn = math.degrees(2*F*arm/inertia); o.valve = 5. if cold else 9.5+.006*F                                        # [R] W while a valve is open
    o.work = dict(jets=12*n*k, tank=(60+10*math.sqrt(m))*k, assembly=40.); return o


# ---------------------------------------------------------------- 8.7 solid motor
GRAIN = {'pban': (1757., 9.35e-3, .35, 1541.), 'htpb': (1800., 9.0e-3, .32, 1560.)}   # [S] PRP-M14
MIX = {'pban': 1.0, 'htpb': 1.2}                                                       # work on the grain [F]
SOLID = dict(propellant='pban', diameter=.80, segments=1, segment_length=1.60, bore=.26, throat_diameter=.140, area_ratio=20., rated_pressure=None)


def solid(**kw):
    d = {**SOLID, **kw}; o = NS(d=d, why=[]); rho, r, n, cs = GRAIN[d['propellant']]; Do, L, N = d['diameter']-.02, d['segment_length'], d['segments']; At = pi/4*d['throat_diameter']**2
    if d['bore'] >= Do: o.why.append('no-propellant'); return o
    t, p, _, o.propellant_mass = PRP.bates(Do, d['bore'], L, N, At, rho, r/4.31e6**n, n, cs, .02)
    o.peak, o.mean, o.time = p.max(), p.mean(), t[-1]; e = d['area_ratio']; g = 1.14; M = 3.
    for _ in range(60): M -= (((2/(g+1)*(1+(g-1)/2*M*M))**((g+1)/2/(g-1))/M)-e)/(((2/(g+1)*(1+(g-1)/2*M*M))**((g+1)/2/(g-1))/M)*((M*M-1)/(M*(1+(g-1)/2*M*M))))
    pr = (1+(g-1)/2*M*M)**(-g/(g-1)); G = math.sqrt(g*(2/(g+1))**((g+1)/(g-1))); cf = math.sqrt(2*g*g/(g-1)*(2/(g+1))**((g+1)/(g-1))*(1-pr**((g-1)/g)))+pr*e
    o.isp = .96*cf*cs/g0; o.thrust = .96*cf*o.mean*At; o.top = .96*cf*o.peak*At; o.rated = d['rated_pressure'] or up(1.15*o.peak, 1e5)                 # a tenth and a half over the highest pressure [F]
    o.mass = .135*o.propellant_mass*(.4+.6*o.rated/60e5); o.length = N*L+.1*(N-1)+d['diameter']*.4+(math.sqrt(e)-1)*d['throat_diameter']*1.6          # [R] 0.135 at 60 bar; [F] how it goes with pressure
    o.speed = lambda payload: o.isp*g0*math.log((payload+o.mass+o.propellant_mass)/(payload+o.mass))
    o.work = dict(case=150+.35*o.mass, grain=(200+.12*o.propellant_mass)*MIX[d['propellant']], nozzle=100+600*math.sqrt(At*e), assembly=60.); return o


# ---------------------------------------------------------------- 9.1 power unit
SUN = 1361.*.10*.95*.92                                                              # W from a square meter of 1958's cells facing the Sun, new, THP-M12 with its wing at 310 K
RTG = {'none': (0., 0., 0., 1., 1.), 'lead-telluride': (40., 650., 13.6, .0597, .719), 'silicon-germanium': (157., 2400., 37.7, .0317, .63)}   # [S] THP-M15
CELL = {'none': 0., 'nickel-cadmium': 25., 'silver-zinc': 130.}                       # Wh for each kg [S] THP-M13
POWER = dict(cells='silicon-1958', mounting='body', cell_area=1.5, cover_glass=100., battery='nickel-cadmium', battery_energy=100., generator='none', generators=0, rated_power=60., spares=1)


def array_share(mounting, pointing): return {'body': 1/pi if pointing == 'spin' else .25, 'paddles': .25 if pointing == 'spin' else 1.}[mounting]


def generator(name, n, t):
    P0, Q, m, b, k = RTG[name]; return n*P0*math.exp(-t/126.5-b*t**k)


def power(pointing='spin', **kw):
    d = {**POWER, **kw}; o = NS(d=d, why=[]); A = d['cell_area'] if d['cells'] != 'none' else 0.; body = d['mounting'] == 'body'
    o.array = A*((3.0 if body else 5.5)+(.9 if d['cover_glass'] > 100 else 0.))                                                               # [R] Pioneer 6 and Mariner 4; glass by its density
    o.battery = d['battery_energy']/CELL[d['battery']] if d['battery'] != 'none' else 0.; P0, Q0, m, b, k = RTG[d['generator']]; n = d['generators'] if d['generator'] != 'none' else 0
    o.gen = n*m+(1.9*2.5*max(1, n/2) if n else 0.)                                                                                           # [S] unit, [R] a truss of 2.5 m for each pair
    o.box = .18*d['rated_power']**.83*(1+d['spares']); o.mass = o.array+o.battery+o.gen+o.box; o.heat = n*Q0                                    # [R]
    o.sun = SUN*A; o.sunlit = o.sun*array_share(d['mounting'], pointing); o.new = n*P0; o.at = lambda t: generator(d['generator'], n, t)
    o.work = dict(array=80*A*(1.5 if not body else 1.) if A else 0., battery=10+.1*d['battery_energy'] if o.battery else 0., generators=250.*n, control=(120+1.5*d['rated_power'])*(1+d['spares']), assembly=40.)
    return o


# ---------------------------------------------------------------- 9.2 radio
BAND = {'108-mhz': 108e6, '960-mhz': 960e6, '2300-mhz': 2.295e9}
RADIO = dict(band='108-mhz', transmit_power=.1, dish_diameter=0., carrier_share=.10, slowest_rate=16., coding='none', transponder='none', spares=0)
EBN0 = {'none': 9.6, 'convolutional': 3.0}; AU = 1.495978707e11


def dish_gain(D, f): return db(.6*(pi*D*f/C)**2) if D > 0 else 0.


def far(P, D, f, gain, T, rate, ebn0, share, loop, hold=0.):
    """Meters at which this link ends: data at `rate` or lock of the carrier, whichever goes first, GNC-M16. 3.2 dB between sender and dish [R]: what Pioneer 10 radiated."""
    top = db(P*1e3)-3.2+dish_gain(D, f)+gain-.3-.05-(db(1.380649e-23*T)+30); data = db(rate)+1.54-db(1-share)+ebn0+hold; lock = 10+db(loop)-db(share)
    return 10**((top-max(data, lock))/20)*C/(4*pi*f)


def radio(**kw):
    d = {**RADIO, **kw}; o = NS(d=d, why=[]); f, P, D = BAND[d['band']], d['transmit_power'], d['dish_diameter']; k = 1+d['spares']
    low = d['band'] == '108-mhz'; o.sender = .02+1.9*P if low else .5+.10*P**1.35                                                             # [R] Vanguard 1 and Explorer; Pioneer and Voyager tubes
    o.antenna = 2.4*pi*D*D/4+.8 if D > 0 else .3; track = 2.0 if d['transponder'] == 'fitted' else 0.                                         # [R]
    o.mass = k*(o.sender+1.4+track+.2*(d['coding'] != 'none'))+4.7+3.5+o.antenna                                                               # receiver, decoder and encoder [R]
    o.pin = (4*P)+3.5+2.2+3.0+(2. if track else 0.); o.gain = dish_gain(D, f); o.beam = 70*C/(f*D) if D > 0 else 360.
    o.rates = [d['slowest_rate']*2**i for i in range(8)]; o.far = lambda gain, T, loop, rate=None, hold=0.: far(P, D, f, gain, T, rate or d['slowest_rate'], EBN0[d['coding']], d['carrier_share'], loop, hold)
    o.work = dict(sender=k*(120+20*math.sqrt(P)), receiver=k*(100+(150 if track else 0)), coding=60 if d['coding'] != 'none' else 0., antenna=30+90*D*D, assembly=40.); return o


# ---------------------------------------------------------------- 9.3 bus
HARD = {'ordinary': (10., 1.), 'tolerant': (50., 2.), 'hardened': (300., 4.)}         # krad, work [F]
FINISH = {'black-paint': (.92, .87, 0.), 'white-paint': (.25, .91, 0.), 'polished-aluminum': (.20, .05, 0.), 'blankets': (.55, .63, .03), 'blankets-shutters': (.55, .63, .03)}   # [S] aged absorptance and emittance, THP-M4; effective emittance of a blanket, THP-M5
SHUTTER = .08, .74, .10                                                               # share of the surface behind shutters, emittance open and shut [F]
BUS = dict(pointing='spin', spin_rate=20., diameter=.90, height=.60, rated_mass=None, box_volume=.030, box_wall=1.0, electronics='ordinary', finish='black-paint', heaters=0., data_store=0., spares=0)


def warmth(finish, area, heat, sun, shut=False):
    """K inside a vehicle in balance, with its own heat W and sunlight W/m2 on a quarter of its surface."""
    a, e, blanket = FINISH[finish]; sb = 5.670374e-8; outside = a*sun/4/(e*sb)
    if not blanket: return (outside+heat/(area*e*sb))**.25
    f, wide, tight = SHUTTER if finish == 'blankets-shutters' else (0., 0., 0.); w = f*(tight if shut else wide); return ((blanket*outside+heat/(area*sb))/(blanket+w))**.25


def bus(carried=60., heat=30., boxed=10., **kw):
    if not {**BUS, **kw}['rated_mass']:                                                # `auto`: the first step of 5 kg that holds what the bus carries and the bus itself
        M = up(carried, 5.)
        while bus(carried, heat, boxed, **{**kw, 'rated_mass': M}).mass+carried > M: M += 5.
        return bus(carried, heat, boxed, **{**kw, 'rated_mass': M})
    d = {**BUS, **kw}; o = NS(d=d, why=[]); M = d['rated_mass']; o.rated = M; k = 1+d['spares']
    o.frame, o.wires, o.thermal = .16*M, .07*M, .035*M                                                                                       # [R] shares of the whole through Pioneer 6 and 11, Mariner 4, Voyager
    side = d['box_volume']**(1/3); o.box = 6*side*side*max(d['box_wall']-1., 0.)*1e-3*2700.                                                    # what the wall adds over the 1 mm that any box has
    o.sensors = 1.0 if d['pointing'] == 'spin' else 7.0; o.store = 7+4.2e-4*math.sqrt(d['data_store']) if d['data_store'] else 0.             # [R] tape recorder; Sun sensor, or Sun and star sensors with gyros
    shutter = d['finish'] == 'blankets-shutters'; o.area = pi*d['diameter']*d['height']; o.surface = o.area+pi*d['diameter']**2/2; o.thermal += 5*SHUTTER[0]*o.surface if shutter else 0.   # [F] shutters of 5 kg for a square meter
    o.logic = 5.2*k*{'spin': .6, 'three-axis': 1.}[d['pointing']]; o.mass = o.frame+o.wires+o.thermal+o.box+o.sensors+o.store+o.logic
    o.pin = (4 if d['pointing'] == 'spin' else 25)+d['heaters']+(4. if d['data_store'] else 0.); o.dose = HARD[d['electronics']][0]
    o.room = o.area*d['diameter']/4-d['box_volume']; o.boxes = (boxed+o.logic+o.store)/1200.                                                      # m3 left for everything else, and m3 that the shielded boxes need: 1,200 kg/m3 [F]
    kh = HARD[d['electronics']][1]; o.work = dict(frame=100+2.0*o.frame, logic=k*300*kh*(2. if d['pointing'] != 'spin' else 1.), boxes=60+4*o.box, thermal=40+3*o.thermal+(80 if shutter else 0), store=150. if d['data_store'] else 0., assembly=80.)
    W = heat+o.pin; o.warm, o.dark = (warmth(d['finish'], o.surface, W, x, y) for x, y in ((1361., False), (0., True))); return o


# ---------------------------------------------------------------- 9.4 capsule
SHIELD = {'beryllium': (1850., 1.3), 'ablator': (513., 1.0)}                          # density [S] AER-M17, work [F]
CAPS = dict(base_diameter=1.90, cap_radius=2.03, top_diameter=.80, side_angle=20., shield='beryllium', shield_thickness=26e-3, balance_offset=0., retro_motors=3, retro_impulse=133e3, landing_bag='fitted',
            cabin='none', crew=0, cabin_pressure=0., gas='oxygen', stores=0., absorber=0., escape_thrust=0., couch_stroke=0.)


def capsule(**kw):
    d = {**CAPS, **kw}; o = NS(d=d, why=[]); D, T, R = d['base_diameter'], d['top_diameter'], d['cap_radius']; Rb = D/2
    if R < Rb: o.why.append('cap-too-round'); return o
    sag = R-math.sqrt(R*R-Rb*Rb); o.face = 2*pi*R*sag; H = (D-T)/2/math.tan(math.radians(d['side_angle'])); o.length = H+sag+.6; o.side = cone_area(D, T, H)+pi*T*.6     # a neck of 0.6 m for the parachutes [F]
    o.volume = pi*H/12*(D*D+D*T+T*T)+pi*sag/6*(3*Rb*Rb+sag*sag)+pi*T*T/4*.6; A = o.face+o.side+pi*T*T/4; o.area = A
    o.frame = 169*(A/12.91)**1.73                                                                                                            # [R] through Mercury, Gemini and Apollo
    rho, k = SHIELD[d['shield']]; o.shield = 1.1*rho*o.face*d['shield_thickness']; o.back = 8.1*o.side+30*pi*T*T/4                             # [R] what Mercury's shingles and blankets come to; [F] the lid over the parachutes
    Mp = d['retro_impulse']/(230*g0) if d['retro_motors'] else 0.; o.retro_powder = Mp; o.retro = Mp+(10+1.0*Mp if Mp else 0.)                    # [S] powder, [R] cases and pack of Mercury
    n = d['crew']; days = d['stores']; crewed = d['cabin'] != 'none'; o.cabin_volume = .46*o.volume if crewed else 0.
    o.oxygen = (1.0*n+.35)*days*1.3 if crewed else 0.; o.lioh = d['absorber']; o.water = (12.2+2.75)*n*days if crewed else 0.                    # [R] a third over for the return; 12.2 kg evaporated a day in Mercury
    o.life = (1.47*o.oxygen+5.9*math.sqrt(4.4*o.oxygen)+.96*o.cabin_volume+4*o.cabin_volume**(2/3)+2.2*n+1.2*o.lioh+1.25*o.water+o.oxygen+.9*n*days) if crewed else 0.   # [R]
    if crewed: o.life += 12*d['cabin_pressure']*o.cabin_volume+(8.+.3*o.cabin_volume if d['gas'] != 'oxygen' else 0.)                          # [F] a wall of 12 kg for each bar and cubic meter; bottle and regulator for nitrogen
    o.people = n*(75.+9.1+43.+25.) if crewed else 0.; o.couch = n*100*d['couch_stroke']                                                       # [R] a person, suit, seat, panels; [F] 10 kg for each 0.1 m of stroke
    o.volume_each = o.cabin_volume/n if n else 0.; o.systems = 55.+50.                                                                                                                      # wiring, switching and instruments [R], ours without the radio, power and jets, which are parts of their own
    burn = .78; o.tower_powder = d['escape_thrust']*burn/(230*g0); o.tower = 3.7*o.tower_powder                                                 # [R] Mercury's tower with its ballast
    o.empty = o.frame+o.shield+o.back+(o.life+o.people+o.couch if crewed else 0.)+o.systems
    o.trim = o.empty*d['balance_offset']/(.35*D); o.empty += o.trim                                                                             # [F] ballast at the rim that moves the center of mass
    o.bag = .06*(o.empty+230) if d['landing_bag'] == 'fitted' else 0.; o.empty += o.bag; o.mass = o.empty+o.retro; o.launch = o.mass+o.tower
    o.breathe = 200./(d['cabin_pressure']*1e3-63.) if crewed and d['gas'] != 'oxygen' else 1.                                                      # [F] with nitrogen the regulator holds 200 hPa of oxygen in what is breathed in
    if crewed and n:                                                                                                                         # days until each stock is gone
        o.clock = dict(oxygen=o.oxygen/(.895*n+.35), dioxide=o.lioh/(1.57*n), water=o.water/((12.2+2.75)*n), food=days+0.); o.fire = (min(o.breathe, 1.)/.21)**2*(d['cabin_pressure']/1.013)**(2/3)   # [S] CRW-M1, M7, M9
    o.power = 40.+(20+63.*n+30 if crewed else 0.)                                                                                            # [R] fans of 46 and 17 W
    o.work = dict(frame=300+90*A*(2. if crewed else 1.), shield=(100+80*o.face)*k+15*o.side, retro=40.*d['retro_motors'], life=(400+250*n) if crewed else 0., escape=300. if d['escape_thrust'] else 0., couch=80.*n, landing=60. if o.bag else 0., assembly=200.)
    return o


# ---------------------------------------------------------------- 9.5 instruments
INST = {  # kg, W, bits a second, hours [R] mass and power, [F] the rest
    'pressure-gauge': (1.5, 3., 200., 60), 'ultraviolet-spectrograph': (9.0, 6., 400., 300), 'grenades': (27.2, 1., 50., 150), 'particle-counter': (1.6, .7, 20., 80),
    'camera': (None, None, None, 350), 'horizon-scanner': (2.7, 6., 20., 120), 'sun-sensor': (.5, .5, 10., 30), 'temperature-panel': (1.0, .5, 10., 30), 'dust-panel': (1.7, .7, 5., 80),
    'plasma-probe': (3.0, 3.0, 8., 250), 'magnetometer': (2.85, 2.1, 6., 200), 'low-energy-ions': (3.3, 2.2, 4., 250), 'cosmic-ray-telescope': (3.2, 2.2, 4., 250),
    'plasma-wave-receiver': (1.4, 1.6, 4., 150), 'ultraviolet-photometer': (.7, .7, 1., 80), 'entry-package': (4.0, 5., 200., 100)}


def field_error(boom): return 10.*max(boom, .5)**-3+.03                              # nT that the vehicle's own field adds [F], and the best that WLD-M6 gives


def instrument(type, copies=1, boom=0., aperture=.03):
    m, w, b, h = INST[type]; o = NS(why=[])
    if type == 'camera': m = 4+880*aperture**2; w = 8.5+.45*m; b = 8300.; o.pixel = 1.22*550e-9/aperture; h = 250+3000*aperture                     # [R] vidicon cameras of 1959 to 1977
    o.d = {}; o.arm = boom; o.boom = .34*boom+1.0 if boom else 0.; o.sensors = copies*(type not in ('camera', 'entry-package', 'grenades')); o.mass = copies*m+o.boom; o.power = copies*w; o.bits = copies*b; o.work = dict(instrument=copies*h, assembly=30.+20*(boom > 0)); return o


# ================================================================ whole vehicles
def tank(base='lox', bottle=None, load=0., **kw):
    """A tank of document 04 that flies: with a gas bottle of its own, and a stack above it whose line load N/m its barrel carries."""
    if load:                                                                          # the thinnest skin that also carries the load, one step after the other
        for i in range(250):
            o = tank(base, bottle, **{**kw, **({'barrel_skin': o.tb+1e-4} if i else {})})
            if o.holds >= load: return o
    o = ENG.tank(ENG.OXTANK if base == 'lox' else ENG.ALTANK, **kw); p = o.d['relief_pressure']-.5e5; o.gas = o.bottle = 0.
    if bottle: R = {'helium': 2077.1, 'nitrogen': 296.8}[bottle]; o.gas = 1.16*p*o.V/(R*293)/.78; o.bottle = o.gas*{'helium': 12.5, 'nitrogen': 1.67}[bottle]    # [S] PRP-M17, [R] bottles
    o.dry = o.mass+o.bottle+.2*4; o.wall = NS(d=o.d); m = {'2219': 'al-2219', '304L': 'steel-304l'}[o.d['material']]
    o.holds = (holds(o.d['diameter'], o.tb, m, 'plain')+(p-25e3)*o.d['diameter']/4)/STR.FS_ULT; return o                                       # [S] STR-M2: the gas helps against the 25 kPa outside at the greatest air pressure


def stack(parts, thrust, vacuum, flow, burn, wind=3000., S=None):
    """Bottom to top: (name, mass dry, propellant, length, diameter). Line load at the foot of each part, the three cases of STR-M2: liftoff, greatest side wind, burnout."""
    M0 = sum(p[1]+p[2] for p in parts); used = min(flow*burn, sum(p[2] for p in parts)); L = sum(p[3] for p in parts); S = S or max(p[4] for p in parts)**2*pi/4
    n0, nb = thrust/(M0*g0), vacuum/((M0-used)*g0); x = L; out = []; carried = 0.; light = 0.; rest = 1-used/max(sum(p[2] for p in parts), 1e-9)
    for name, dry, prop, l, D in reversed(parts):                                     # each part carries what stands on it and half of its own dry mass
        x -= l; xi = 1-x/L; Mo = 2*wind*S*L*xi*(1-xi)**2; R = max(D, .05)/2; heavy = carried+dry/2
        N = max(n0*heavy*g0/(2*pi*R), max(1.25, n0)*heavy*g0/(2*pi*R)+Mo/(pi*R*R), nb*(light+dry/2)*g0/(2*pi*R))
        out.append(NS(name=name, N=N, moment=Mo, x=x, carried=carried)); carried += dry+prop; light += dry+prop*rest
    return NS(M0=M0, end=M0-used, L=L, n0=n0, nb=nb, cuts=out[::-1])


def settle(build, walls, passes=20):
    """The rule of BEN 7.4: every `auto` wall starts at its thinnest, each pass takes the masses that the last one left, and a wall only grows."""
    load = (0.,)*len(walls); last = None
    for k in range(passes):
        made = build(load); skins = tuple(made.skins)
        if skins == last: made.passes = k; return made
        last = skins; load = tuple(max(a, made.st.cuts[i].N) for a, i in zip(load, walls))
    raise ValueError('the walls of this vehicle never settle')


def skin_flux(rho, v, angle, Tw, x=1.):
    """W/m2 into a cone at `angle` radians, turbulent flow, below 3,960 m/s: AER-M15."""
    s, c = math.sin(angle), math.cos(angle); hw, hr = 1005.*Tw, 1005.*230.+.45*v*v
    return max(3.72e-4*(rho*s*s*c**2.22)**.8*v**3.37*x**-.2*(Tw/555.)**-.25*(.9-hw/hr), 0.)


def climb(m0, mdry, F, Fv, flow, D, shape, burn, cut=None, dt=.05, wall=None):
    """Straight up through the air of AER-M1 with the drag of AER-M8, on a round Earth. Returns the peaks. wall: kg/m2, J/kg/K and angle of the nose."""
    z = v = t = 0.; m = m0; o = NS(q=0., tq=0., Mq=0., path=[], apex=0., ab=0., vb=0., zb=0., skin=0., tb=0.); Ae = (Fv-F)/PA; S = pi*D*D/4; on = True; hot = 288.
    while True:
        rho, p, a = SUB.atm(z); M = abs(v)/a; q = .5*rho*v*v; on = on and t < burn and m > mdry and (cut is None or v < cut)
        T = (F+(PA-p)*Ae) if on else 0.; Dr = q*S*SUB.buildup(shape, M, q, abs(v), rho, p, a, on, S)*(1 if v > 0 else -1); g = g0*(6371e3/(6371e3+z))**2
        acc = (T-Dr)/m-g
        o.path.append((t, M, q)) if v > 0 and int(t/dt) % 10 == 0 else None
        if on and q > o.q: o.q, o.tq, o.Mq = q, t, M
        if on: o.ab = max(o.ab, (T-Dr)/m/g0); o.vb, o.zb, o.tb = v, z, t
        if v > 300 and wall:                                                          # the cone, a meter behind its tip: turbulent, AER-M15
            hot += skin_flux(rho, v, wall[2], hot)*dt/(wall[0]*wall[1])
        v += acc*dt; z += v*dt; m -= flow*dt if on else 0.; t += dt
        o.apex = max(o.apex, z); o.skin = max(o.skin, hot)
        if v < 0 and t > 5: o.ta = t; o.m = m; return o


def fall(z, m, CdA, chute=None):
    """Down from rest at z: the greatest load in g and the dynamic pressure and speed at 5 km."""
    v = t = 0.; gmax = qmax = 0.; dt = .05
    while z > 5e3:
        rho = SUB.atm(z)[0]; q = .5*rho*v*v; a = q*CdA/m; gmax, qmax = max(gmax, a/g0), max(qmax, q); v += (g0*(6371e3/(6371e3+z))**2-a)*dt; z -= v*dt; t += dt
    return NS(t=t, g=gmax, q=qmax, v=v, q5=.5*SUB.atm(5e3)[0]*v*v)


def stability(D, Lnose, L, fins, xcg, M=0., body=None):
    """Center of pressure from the nose and margin in diameters, AER-M8: fins at the tail, small angles, without the flow across the body. A pointed nose, or body: segments (front, back, length) from the tip down."""
    n, s, cr, ct = fins; cn = 2.; x = 2/3*Lnose
    if body:
        cn = mom = at = 0.
        for a, b, l in body:
            A1, A2, V = pi*a*a/4, pi*b*b/4, pi*l/12*(a*a+a*b+b*b); cn += 2*(A2-A1)/(pi*D*D/4); mom += 2*(at*(A2-A1)+l*A2-V)/(pi*D*D/4); at += l
        x = mom/cn
    K = 1+D/2/(s+D/2); S = pi*D*D/4; A = (cr+ct)/2*s; B = math.sqrt(abs(1-M*M))
    slow = lambda B: K*4*n*(s/D)**2/(1+math.sqrt(1+(2*B*s/(cr+ct))**2)); fast = lambda B: K*4/B*n*A/2/S
    w = min(max((M-.8)/.6, 0.), 1.); k = 0. if not n else slow(B) if M < .8 else fast(B) if M > 1.4 else (1-w)*slow(.6)+w*fast(math.sqrt(.96))
    xf = L-(cr+ct)/2*(1-(.25+.25*w)); xcp = (cn*x+k*xf)/(cn+k); return NS(cn=cn+k, xcp=xcp, margin=(xcp-xcg)/D)


def steered(o, path, center, held, wind=3000.):
    """The two lines of 7.6 while the engine burns and the air presses with over 10 kPa. path: (time, Mach, pressure). held(q): side force it can give, as a share of thrust. Sets the greatest share used, with its moment, and the least stability."""
    use = (0., 0., 0., 0., 0.); least = (9., 0., 0.)
    for t, M, q in path:
        if q > 1e4:
            xg = center(t); a = o.air(xg, M); need = wind*pi*o.D**2/4*a.cn*abs(a.xcp-xg)/(o.st.L-xg)/o.e.F; use = max(use, (need/held(q) if held(q) else 9., need, held(q), t, M)); least = min(least, (a.margin, t, M))
    o.use, o.need_side, o.gives, o.use_t, o.use_M = use; o.least, o.least_t, o.least_M = least; o.turn = next(((t, M) for t, M, q in path if q > 1e4 and M > 1 and o.air(center(t), M).margin < 0), (0., 0.)); return o


def solve(f, lo, hi, want, n=40):
    up_ = f(hi) > f(lo)
    for _ in range(n): m = .5*(lo+hi); lo, hi = (m, hi) if (f(m) < want) == up_ else (lo, m)
    return .5*(lo+hi)


# ---------------------------------------------------------------- the sounding rocket: the supplied engine, two tanks of the stand's shape
ROCKET = dict(D=1.10, nose=2.40, ring=.95, fins=(.60, 1.00, .60), ox=1.12, al=1.17, cone='steel-304l', cone_skin=.8e-3, water=650., wind=3000.)
T_WATER = 20.                                                                        # s in which the water leaves [F]


def flat(D, Lnose, L, fins, xcg, m, z):
    """The empty rocket falling: does it lie flat? Center of its outline from the tip, and its fall: load and pressure at 5 km."""
    n, s, cr, ct = fins; F_ = 2*(cr+ct)/2*s*2/1.2; B = D*(L-Lnose); K = D*Lnose/2; x = (B*(L+Lnose)/2+K*Lnose*2/3+F_*(L-.45*cr))/(B+K+F_)
    CdA = 1.2*(B+K+F_); return NS(x=x, flat=x < xcg, CdA=CdA, fall=fall(z, m, CdA))                                                              # [S] a cylinder across the flow at 1.2, flat plates at 2


def sounding(payload=None, cut=None, rocket=None, ox=None, al=None, guide=None, chute=None, engine=None):
    """The whole rocket, sized for its own loads, and its flight straight up. payload: an instrument of table INST, or kg."""
    r = {**ROCKET, **(rocket or {})}; D, Ln, W = r['D'], r['nose'], r['water']; e = ENG.engine(**(engine or {})); dome = .7071*D/2; payload = instrument('pressure-gauge').mass+SENSOR if payload is None else payload
    ta = tank('lox', 'helium', **{'diameter': D, 'barrel_length': r['ox'], 'line_length': .5, **(ox or {})})
    L_tail = up(dome+.15+e.length, .05); L_mid = up(2*dome+.05, .05)
    tb = tank('ethanol75', 'helium', **{'diameter': D, 'barrel_length': r['al'], 'line_length': up(r['ox']+L_mid+.3, .1), **(al or {})})
    gu = guidance(e.F, 16e5, **{'steering_angle': 15., **(guide or {})}); own = .3*pi*D*D/4; rec = recovery(700., own=own, **(chute or {})); n, s, cr, ct = (4,)+tuple(r['fins'])

    def build(N):
        tail = hull(N[0], lower_diameter=D, upper_diameter=D, length=L_tail, engine_mounts=1, frame_thrust=1.2e5, fins='four', fin_span=s, fin_root=cr, fin_tip=ct)
        mid = hull(N[1], lower_diameter=D, upper_diameter=D, length=L_mid); ring = hull(N[2], lower_diameter=D, upper_diameter=D, length=r['ring'], water_ballast=W)
        nose = hull(N[2]*.5, lower_diameter=D, upper_diameter=0., length=Ln, material=r['cone'], skin=r['cone_skin'])
        parts = [('tail', tail.mass+e.mass+.2*ENG.N_SENSORS+gu.steer, e.peroxide, L_tail, D), ('oxygen', ta.dry+ta.gas, ta.capacity, ta.d['barrel_length'], D), ('middle', mid.mass, 0., L_mid, D),
                 ('alcohol', tb.dry+tb.gas, tb.capacity, tb.d['barrel_length'], D), ('ring', ring.mass+(SENSOR if W else 0.)+W, 0., r['ring'], D), ('nose', nose.mass+gu.mass-gu.steer+rec.mass+SENSOR*6+payload, 0., Ln, D)]
        burn = min(ta.capacity/e.ox, tb.capacity/e.fu, e.peroxide/e.turbine)
        return NS(tail=tail, mid=mid, ring=ring, nose=nose, parts=parts, burn=burn, st=stack(parts, e.F, e.Fv, e.m, burn, wind=r['wind']), skins=(tail.skin, mid.skin, ring.skin))
    for _ in range(9):                                                                # the pack is made for what lands, and what lands holds the pack
        v_ = settle(build, (0, 2, 4)); empty = v_.st.M0-sum(p[2] for p in v_.parts)-W; had = rec.mass; rec = recovery(empty, own=own, **(chute or {}))
        if rec.mass == had: break
    tail, mid, ring, nose, parts, burn, st = v_.tail, v_.mid, v_.ring, v_.nose, v_.parts, v_.burn, v_.st
    L = st.L; cone = math.atan(D/2/Ln)
    shape = dict(L=L, d=D, Swet=pi*D*(L-Ln)+cone_area(D, 0, Ln)+8*tail.fin_area, cone=math.degrees(cone), Afront=pi*D*D/4, Atail=0., tail=0., Ab=pi*D*D/4, Ae=e.At*4, pe=9e4)

    use = dict(tail=e.turbine, oxygen=e.ox, alcohol=e.fu); lost = vane_drag(gu, e)

    def center(t, water=W):                                                           # meters from the tip, after t seconds of burning, each tank drained by what the engine takes from it
        x, mom, tot = L, 0., 0.
        for (name, dry, prop, l, _) in parts:
            c = x-l/2 if name != 'nose' else Ln*.70; x -= l; m = dry+max(prop-use.get(name, 0.)*t, 0.)-(W-water if name == 'ring' else 0.); mom += m*c; tot += m
        return mom/tot
    f = climb(st.M0, st.M0-e.m*burn, e.F-lost, e.Fv-lost, e.m, D, shape, burn, cut, wall=(METAL[r['cone']][0]*nose.skin, 880. if r['cone'] == 'al-2219' else 500., cone))
    worst = min((stability(D, Ln, L, (n, s, cr, ct), center(min(t, burn)), M).margin, t, M) for t, M, q in f.path if q > 2e3)
    xg = center(f.tq); sq = stability(D, Ln, L, (n, s, cr, ct), xg, f.Mq)
    qe, Me = PRP_exit(e); lift = 2*.6*qe*gu.d['vane_area']*4*math.radians(gu.d['steering_angle'])/math.sqrt(Me*Me-1)/e.F                       # one pair, PRP-M12
    down = flat(D, Ln, L, (n, s, cr, ct), center(1e9, 0.), empty, f.apex); dart = center(1e9)
    qb = .5*SUB.atm(f.zb)[0]*f.vb**2
    o = NS(e=e, ta=ta, tb=tb, gu=gu, rec=rec, tail=tail, mid=mid, ring=ring, nose=nose, st=st, f=f, burn=burn, worst=worst, at_q=sq, vane=lift, empty=empty, parts=parts, D=D, payload=payload,
              down=down, xg0=center(1e9, 0.), dart=dart, qb=qb, lost=lost, push=(e.F-lost)/st.M0/g0)
    o.up = NS(m=st.M0, F=e.F-lost, flow=e.m, Ae=(e.Fv-e.F)/PA, D=D, body=shape, burn=burn, pitch=None); o.air = lambda xg, M: stability(D, Ln, L, (n, s, cr, ct), xg, M); return steered(o, [x for x in f.path if x[0] <= f.tb], center, lambda q: lift, r['wind'])


def PRP_exit(e):
    """p_e M_e^2 Pa and Mach number at the exit of the engine, from its table."""
    s = ENG.TAB(1.3, e.d['chamber_pressure'], e.d['area_ratio']); return float(s['pepc'][0]*e.d['chamber_pressure']*1e5*s['Me'][0]**2), float(s['Me'][0])


# ---------------------------------------------------------------- base.first-hop: a booster of 350 kN with a crewed capsule
def hop_engine(): return ENG.engine(chamber_pressure=22., throat_diameter=.383, area_ratio=4.8, peroxide_time=140., wall_thickness=2.0e-3, orifice_diameter=5e-3, coolant_speed=20., film_cooling=.12, pump_inlet_pressure=1.9e5)


CAPSULE_1 = dict(retro_motors=0, retro_impulse=0., cabin='crew-cabin', crew=1, cabin_pressure=.35, stores=1., absorber=2., escape_thrust=231e3, couch_stroke=.15)


HOP_CHUTE = dict(main_diameter=19.2, reefed_time=4., reefed_rating=4000., main_rating=1000., drogue_rating=8000., float_volume=0.)


def hop(burn=138., wind=3000., fly=False):
    """burn: what its barrels were made long enough for, with 2% more. Its walls count on the first tank, or the peroxide, running empty, like those of every vehicle."""
    e = hop_engine(); D = 1.78; r = D/2; dome = .7071*r; need = 1.02*burn; v = lambda m, rho: m/rho/.97-4/3*pi*r*r*dome
    ox0, al0 = tank('lox', 'helium', diameter=D, barrel_length=4., line_length=.5, outlet_diameter=.17, relief_pressure=3.0e5), tank('ethanol75', 'helium', diameter=D, barrel_length=4., line_length=5.5, outlet_diameter=.16, relief_pressure=2.8e5)
    fit = lambda t, m: up(4.+(m-t.capacity)/(t.capacity/t.V)/(pi*r*r), .01); lo, la = fit(ox0, e.ox*need), fit(al0, e.fu*need)
    ta = tank('lox', 'helium', diameter=D, barrel_length=lo, line_length=.5, outlet_diameter=.17, relief_pressure=3.0e5); Lt, Lm = up(dome+.15+e.length, .05), up(2*dome+.05, .05)
    tb = tank('ethanol75', 'helium', diameter=D, barrel_length=la, line_length=up(lo+Lm+.3, .1), outlet_diameter=.16, relief_pressure=2.8e5)
    gb = guidance(e.F, 22e5, 1, .19, inertial_unit='platform', vane_area=.06, battery_energy=600.)
    cap = capsule(**CAPSULE_1); gc = guidance(inertial_unit='free-gyros', program='clock', steering='none', battery_energy=3000., radio_power=2.)
    jt = jets(propellant='hydrogen-peroxide', layout='twelve', thrust=25., propellant_mass=15.)
    ins = [instrument('horizon-scanner', 2), instrument('pressure-gauge'), instrument('temperature-panel')]
    rest = cap.mass+gc.mass+jt.mass+sum(i.mass for i in ins)+SENSOR*(FITTED['cabin']+3+3+2+sum(i.sensors for i in ins)); rec = recovery(700., cap.volume, 1.05*pi/4*1.9**2, **HOP_CHUTE)
    for _ in range(9): rec = recovery(rest+rec.mass-cap.retro, cap.volume, 1.05*pi/4*1.9**2, **HOP_CHUTE)      # made for what lands, itself included
    craft = rest+rec.mass+jt.d['propellant_mass']

    def build(N):
        ta, tb = [tank(b, 'helium', load=l, diameter=D, barrel_length=x, line_length=y, outlet_diameter=z, relief_pressure=p) for b, l, x, y, z, p in (('lox', N[3], lo, .5, .17, 3.0e5), ('ethanol75', N[4], la, up(lo+Lm+.3, .1), .16, 2.8e5))]
        tail = hull(N[0], lower_diameter=D, upper_diameter=D, length=Lt, engine_mounts=1, frame_thrust=4.2e5, fins='four', fin_span=.75, fin_root=1.4, fin_tip=.7, rudders='fitted'); mid = hull(N[1], lower_diameter=D, upper_diameter=D, length=Lm)
        neck = hull(N[2], lower_diameter=D, upper_diameter=1.90, length=2.0); low = tail.mass+e.mass+e.peroxide*.1+ta.dry+ta.gas+mid.mass+tb.dry+tb.gas+neck.mass+gb.mass
        jn = joint(craft, low, diameter=1.90, release='clamp-band', push='small-motors', push_impulse=4500.)
        parts = [('tail', tail.mass+e.mass+gb.steer+.2*ENG.N_SENSORS, e.peroxide, Lt, D), ('oxygen', ta.dry+ta.gas, ta.capacity, lo, D), ('middle', mid.mass, 0., Lm, D), ('alcohol', tb.dry+tb.gas, tb.capacity, la, D),
                 ('neck', neck.mass+gb.mass-gb.steer+jn.mass+SENSOR*4, 0., 2.0, D), ('capsule', craft+cap.tower, 0., cap.length, 1.90)]
        dry = min(ta.capacity/e.ox, tb.capacity/e.fu, e.peroxide/e.turbine); return NS(ta=ta, tb=tb, tail=tail, mid=mid, neck=neck, jn=jn, parts=parts, burn=dry, st=stack(parts, e.F, e.Fv, e.m, dry, wind=wind), skins=(tail.skin, mid.skin, neck.skin, ta.tb, tb.tb))
    v_ = settle(build, (0, 2, 4, 1, 3)); ta, tb, tail, mid, neck, jn, parts, st = v_.ta, v_.tb, v_.tail, v_.mid, v_.neck, v_.jn, v_.parts, v_.st
    o = NS(e=e, ta=ta, tb=tb, gb=gb, cap=cap, gc=gc, rec=rec, jt=jt, ins=ins, tail=tail, mid=mid, neck=neck, jn=jn, st=st, parts=parts, craft=craft, passes=v_.passes, burn=v_.burn, lost=vane_drag(gb, e), push=(e.F-vane_drag(gb, e))/st.M0/g0)
    o.lands = craft-cap.retro-jt.d['propellant_mass']
    o.booster = st.M0-craft-cap.tower-sum(p[2] for p in parts); o.wet = sum(p[2] for p in parts); o.f = None
    if fly:
        m = {**SUB.MR3, 'm0': st.M0, 'mdry': o.booster+craft+cap.tower, 'D': D, 'F0': e.F-o.lost, 'I0': (e.F-o.lost)/(e.m*g0), 'Ae': (e.Fv-e.F)/PA, 'body': dict(SUB.RED, L=st.L), 'mcap': craft, 'mentry': craft, 'mmain': craft-10, 'retro_t': None,
             'main_CDS': o.rec.drag, 'reef': o.rec.d['reefed_share'], 't_reef': o.rec.d['reefed_time'], 'drogue_CDS': .55*pi/4*4.0**2, 'Dc': 1.90}
        v = SUB.Veh(m); a, b = 1., 14.                                                  # the two settings of the simulation team's fit, from a wider start: this rocket climbs faster
        for _ in range(8):
            k = .5*(a+b); a, b = (k, b) if SUB.fly(v, kick=k, vcut=3050., dt=.1, stop='cut').get('cut', {'gam': -90.})['gam'] > 47. else (a, k)
        miss = lambda q: (lambda r: np.array([r['apo'][1]-187.5e3, r['land']['rng']-487.3e3]))(SUB.fly(v, kick=q[0], vcut=q[1], dt=.1))
        v = SUB.Veh({**v, **SUB.solve2(miss, (k, 3050.), (.02, 10.), np.array([50., 50.]))}); o.f = SUB.fly(v, rec=.5); o.fit = v; o.up = NS(m=v['m0'], F=v['F0'], flow=e.m, Ae=v['Ae'], D=D, body=v['body'], burn=o.f['cut']['t'], pitch=PITCH); t, q, _, M = o.f['maxq']; o.D = D
        c = cap.d; H = (c['base_diameter']-c['top_diameter'])/2/math.tan(math.radians(c['side_angle'])); body = [(0., c['top_diameter'], 0.), (c['top_diameter'],)*2+(.6,), (c['top_diameter'], c['base_diameter'], H), (c['base_diameter'],)*2+(cap.length-.6-H,), (c['base_diameter'], D, 2.0)]
        o.air = lambda xg, M: stability(D, 0., st.L, (4, .75, 1.4, .7), xg, M, body); o.vane = vane_share(gb, e); o.rudder = lambda q: q*tail.rudder*math.radians(10)/e.F

        def center(t):                                                                # each part at the middle of its length
            x = st.L; mom = tot = 0.; use = dict(tail=e.turbine, oxygen=e.ox, alcohol=e.fu)
            for name, dry, prop, l, _ in parts: w = dry+max(prop-use.get(name, 0.)*t, 0.); mom += w*(x-l/2); tot += w; x -= l
            return mom/tot
        o.at_q = o.air(center(t), M); steered(o, [(x[0], x[6], x[5]) for x in o.f['rec'] if x[0] <= o.f['cut']['t']], center, lambda q: o.vane+o.rudder(q), wind)
    return o


PITCH = [50., 200., 300., 460., 780., 1290., 1700.], [90., 80., 74.5, 66.5, 58.5, 52.5, 50.5]                                                     # Procedures 8.4: m/s over the ground, degrees over the horizon
GUST = [4e3, 6e3, 8e3, 10e3, 12e3, 14e3, 16e3], [8.1, 9.2, 9.8, 9.3, 8.0, 5.7, 3.7]                                                       # AER-M5: height m, peak m/s, 300 m thick
WINDS = os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..']*4, 'oracles', 'seat', 'winds', 'canaveral.csv')


def windy(o, days=300, az=102., dt=.1, lift=1., drift=True):
    """The climb on many days of every month: a point mass whose axis is where the plan wants it, so the rocket drifts with the wind, the more the harder the air pushes from the side (AER-M8). Mean and spread of the wind by the table of AER-M5, heights tied together as by its field, one gust a day.
    Returns the greatest dynamic pressure times angle, Pa rad: in still air, in each month's mean wind, and on each day (month, day)."""
    v = o.up; S = pi*v.D**2/4; T = np.array([[float(x) for x in l.split(',')[:6]] for l in open(WINDS) if l[0].isdigit()]); hs = np.unique(T[:, 1])*1e3; T = T[:, 2:].reshape(12, len(hs), 4)
    z = np.linspace(0, 8e4, 801); rho, pr, snd = np.array([SUB.atm(h) for h in z]).T; Ms = np.linspace(0, 7, 141); area = np.array([S*SUB.buildup(v.body, x, 3e4, 300*x+1, .4, 3e4, 300., True, S) for x in Ms]); side = np.array([lift*S*o.air(o.st.L/2, x).cn for x in Ms])
    C = np.linalg.cholesky(np.exp(-1.55*((hs[:, None]-hs)/1e4)**2)+1e-6*np.eye(len(hs))); rng = np.random.default_rng(1); a = math.radians(az); N = 13+12*days; row = np.arange(N)
    east, north = [np.vstack([0*T[:1, :, k], T[:, :, k]]+[m[:, k]+m[:, k+2]*(rng.standard_normal((days, len(hs)))@C.T) for m in T]) for k in (0, 1)]; along, across = east*math.sin(a)+north*math.cos(a), east*math.cos(a)-north*math.sin(a)
    at, way = rng.uniform(4e3, 16e3, N), rng.uniform(0, 2*pi, N); peak = np.interp(at, *GUST)*(row > 12); gust = np.stack([peak*np.cos(way), peak*np.sin(way), 0*peak], 1); x, u, top, t = np.zeros((N, 3)), np.zeros((N, 3)), np.zeros(N), 0.
    while t < v.burn:
        h = x[:, 2]; i = np.clip(np.searchsorted(hs, h)-1, 0, len(hs)-2); f = np.clip((h-hs[i])/(hs[i+1]-hs[i]), 0, 1); w = u-np.stack([W[row, i]*(1-f)+W[row, i+1]*f for W in (along, across)]+[0*h], 1)
        tilt = np.radians(90-np.interp(np.sqrt((u*u).sum(1)), *v.pitch)) if v.pitch else 0*h; axis = np.stack([np.sin(tilt), 0*h, np.cos(tilt)], 1); r = np.interp(h, z, rho)

        def met(w): V = np.sqrt((w*w).sum(1))+1e-9; c = (w*axis).sum(1)/V; return V, c, .5*r*V*V*np.arccos(np.clip(c, -1, 1))
        V, c, load = met(w); inside = np.abs(h-at) < .5*np.maximum(u[:, 2], 1)*dt+1; top = np.maximum(top, np.where(inside, met(w-gust)[2], load)); q = .5*r*V*V
        if not drift: w = u; V, c, _ = met(w); q = .5*r*V*V
        M = V/np.interp(h, z, snd); F = (v.F+(PA-np.interp(h, z, pr))*v.Ae)[:, None]*axis-(q*np.interp(M, Ms, area)/V)[:, None]*w+(q*np.interp(M, Ms, side))[:, None]*(axis-(c/V)[:, None]*w); u = u+(F/(v.m-v.flow*t)-[0, 0, g0]*(6371e3/(6371e3+h[:, None]))**2)*dt; x = x+u*dt; t += dt
    return top[0], top[1:13], top[13:].reshape(12, days)


def supplied(burn, heavier=1., D=1.10):
    """The engine of the stand under the crewed capsule, straight up. heavier: what its walls and fittings weigh, over what our formulas give. The Redstone's are 1.93 times what STR-M2 computes."""
    e = ENG.engine(peroxide_time=burn+8.); r = D/2; dome = .7071*r; need = 1.02*burn; flat_ = lambda b, l: tank(b, 'helium', diameter=D, barrel_length=4., line_length=l); fit = lambda t, m: up(4.+(m-t.capacity)/(t.capacity/t.V)/(pi*r*r), .01)
    lo, la = fit(flat_('lox', .5), e.ox*need), fit(flat_('ethanol75', 5.5), e.fu*need); Lt, Lm, Ln = up(dome+.15+e.length, .05), up(2*dome+.05, .05), (1.9-D)/2/math.tan(math.radians(20))+.2
    o = hop(); cap = o.cap; g = guidance(e.F, 16e5, 1, .12, vane_area=.03, battery_energy=1500.)

    def build(N):
        ta, tb = [tank(b, 'helium', load=l, diameter=D, barrel_length=x, line_length=y) for b, l, x, y in (('lox', N[3], lo, .5), ('ethanol75', N[4], la, up(lo+Lm+.3, .1)))]
        tail = hull(N[0], length=Lt, engine_mounts=1, frame_thrust=1.2e5, fins='four', fin_span=.6, fin_root=1., fin_tip=.6); mid = hull(N[1], length=Lm); neck = hull(N[2], upper_diameter=1.9, length=Ln); jn = joint(diameter=1.9, release='clamp-band', push='small-motors', push_impulse=2000.)
        k = heavier; parts = [('tail', k*tail.mass+e.mass+g.steer+SENSOR*ENG.N_SENSORS, e.peroxide, Lt, D), ('oxygen', k*ta.dry+ta.gas, ta.capacity, lo, D), ('middle', k*mid.mass, 0., Lm, D), ('alcohol', k*tb.dry+tb.gas, tb.capacity, la, D),
                              ('neck', k*neck.mass+jn.mass, 0., Ln, D), ('capsule', o.craft+cap.tower+g.mass-g.steer, 0., cap.length, 1.9)]
        return NS(parts=parts, st=stack(parts, e.F, e.Fv, e.m, burn), skins=(tail.skin, mid.skin, neck.skin, ta.tb, tb.tb))
    v = settle(build, (0, 2, 4, 1, 3)); S = pi*1.9**2/4; shape = dict(L=v.st.L, d=1.9, Swet=pi*D*v.st.L+20, cone=22., Afront=S, Atail=0., tail=0., Ab=S, Ae=e.At*4, pe=9e4)
    lost = vane_drag(g, e); return NS(M0=v.st.M0, push=(e.F-lost)/v.st.M0/g0, f=climb(v.st.M0, v.st.M0-e.m*burn, e.F-lost, e.Fv-lost, e.m, 1.9, shape, burn))


# ---------------------------------------------------------------- base.longshot: the reference probe of CAM 2.9
STATION = {'26 m, 1964': (53.7, 55., 6.), '64 m, 1975': (61.4, 25., .5), '70 m, 1995': (63.3, 20., .2)}   # [S] GNC-M16: gain dBi, noise K, carrier loop Hz. The last two loops need a station that also sends


def probe(generators=1, dish=2.74, wall=11., share=.25):
    ins = [instrument(i) for i in ('plasma-probe', 'low-energy-ions', 'cosmic-ray-telescope', 'plasma-wave-receiver', 'ultraviolet-photometer')]+[instrument('magnetometer', boom=5.2)]
    ra = radio(band='2300-mhz', transmit_power=8., dish_diameter=dish, carrier_share=share, slowest_rate=2., coding='convolutional', transponder='fitted', spares=1)
    po = power(cells='none', battery='none', generator='silicon-germanium', generators=generators, rated_power=160.*generators, spares=1); jt = jets(propellant='hydrazine', layout='spinner', thrust=5., propellant_mass=25., strings=2)
    carried = sum(i.mass for i in ins)+ra.mass+po.mass+jt.mass+jt.d['propellant_mass']
    carried += SENSOR*(FITTED['radio']+FITTED['power']+FITTED['jets']+len(ins)+FITTED['bus']); boxed = ra.mass-ra.antenna+po.box
    b = bus(carried, 54.5, boxed, pointing='spin', spin_rate=5., diameter=1.4, height=.35, box_volume=.045 if generators == 1 else .060, box_wall=wall, electronics='tolerant', finish='blankets-shutters', spares=1); M = carried+b.mass
    o = NS(ins=ins, ra=ra, po=po, jt=jt, bus=b, mass=M); o.load = dict(bus=b.pin, radio=ra.pin, instruments=sum(i.power for i in ins)); o.need = sum(o.load.values())/.9                     # nine tenths reach the users [F]
    o.at = {t: po.at(t) for t in (0, 20, 42, 83)}; o.bits = sum(i.bits for i in ins); return o


def reach_au(ra, name, rate): G, T, loop = STATION[name]; return ra.far(G, T, loop, rate, 2. if rate > 40 else 0.)/AU


# ---------------------------------------------------------------- stage sheets of the two launchers, by the rocket equation
def stages(rows, payload):
    """rows from the top down: (name, empty mass, propellant, specific impulse in flight s, propellant it can't burn). Returns name, mass at ignition, speed gained."""
    m = payload; out = []
    for name, dry, prop, I, *left in rows: out.append((name, m+dry+prop, I*g0*math.log((m+dry+prop)/(m+dry+sum(left))))); m += dry+prop
    return out


# ---------------------------------------------------------------- 10: wear and life support
def wear_spread(opened, own=False):
    """One standard deviation in percent of the wear of the next unit of a block, or of a unit that was itself opened, after so many teardowns at one Site. PRE-M2, PRE-M3."""
    t, u, b, r = 30., 20., 2., 5.
    if own: return math.hypot(b, r)
    return math.sqrt((1/(1/t**2+1/(b*b+(u*u+r*r)/opened)) if opened else t*t)+u*u)


def firings(s, one=.215, limit=.8): return int(limit/(one*math.exp(2.576*s/100))+1e-9)   # as long as the worse edge of the 99% band clears the limit


# ================================================================ 1.2, rule 2: every price is real
def prices():
    """BEN-35 and the checks that copy it. For each kind a design with nothing switched off, and what counts as worse: figures that are better when small, then those that are better when large.
    Every number is moved by a tenth or by one step, up and down, every choice to each other name. Returns the number of moves and those that make nothing worse by 0.1%."""
    far0 = lambda o, step: o.far(STATION['26 m, 1964'][0]-20*math.log10(2.295e9/BAND[o.d['band']]), *STATION['26 m, 1964'][1:], step*o.d['slowest_rate'])/AU      # the station's dish loses with the band too
    lead = lambda d: {'free-gyros': 1, 'platform': 2, 'none': 0}[d['inertial_unit']]; rank = ['none', 'clock', 'speed-cutoff', 'computer']
    heat = {'al-2219': 420., 'steel-304l': 1150., 'ti-6al-4v': 670.}; ways = {'spinner': 1, 'six': 2, 'twelve': 3, 'sixteen': 4}
    lift = lambda d: math.radians(d['steering_angle'])*(d['vane_area']*20 if d['steering'] == 'jet-vanes' else 1.) if d['steering'] != 'none' else 0.
    def flight(o):                                                                    # what a reader of the sheet sees move when the capsule's outline or shield changes: heat into the shield for each kg of it, load on landing, days
        d = o.d; c = getattr(o, 'clock', {}); S = pi*d['base_diameter']**2/4
        return [o.mass/S, 1/math.sqrt(d['cap_radius']), o.fire if c else 0., 0. if o.bag else 1.], [o.volume, o.shield/o.face, d['shield_thickness'], d['balance_offset'], d['retro_impulse'], d['retro_motors'], d['crew'], d['escape_thrust'], d['couch_stroke'], d['cabin_pressure'], o.volume_each]+list(c.values())
    K = [('hull', lambda **k: hull(20e3, **k), dict(lower_diameter=(.01, .2, 10), upper_diameter=(.01, 0, 10), length=(.01, .1, 30), skin=(1e-4, 1.6e-3, .02), frame_thrust=(1e3, 1e4, 2e7), fin_span=(.01, .1, 5), fin_root=(.01, .1, 5), fin_tip=(.01, 0, 5), water_ballast=(10, 10, 2e4)),
          dict(material=list(METAL), construction=['plain', 'stiffened'], fins=['none', 'three', 'four'], rudders=['none', 'fitted'], engine_mounts=[0, 1, 2, 3, 4, 5, 7, 9]), dict(engine_mounts=1, frame_thrust=1.2e5, fins='four', fin_span=.6, fin_root=1., fin_tip=.6, rudders='fitted', water_ballast=500., skin=2.0e-3),
          lambda o: ([], [o.holds*pi*o.d['lower_diameter'], o.volume, o.d['frame_thrust'], N_FIN[o.d['fins']]*o.fin_area, o.rudder, o.d['water_ballast'], heat[o.d['material']], o.d['engine_mounts']])),
         ('guidance', guidance, dict(steering_angle=(.5, 1, 15), vane_area=(.001, .002, .2), battery_energy=(10, 0, 5e4), radio_power=(.1, 0, 50), copies=(1, 1, 3)), dict(inertial_unit=list(UNIT), program=rank, steering=['none', 'jet-vanes', 'gimbal']), {},
          lambda o: ([o.power], [o.time, o.reach, lift(o.d), rank.index(o.d['program']), lead(o.d), o.d['copies']])),
         ('recovery', lambda **k: recovery(700., **k), dict(mains=(1, 1, 3), main_diameter=(.1, 3, 45), reefed_share=(.01, .05, .80), reefed_time=(.5, 2, 30), reefed_rating=(50., 100., 12e3), main_rating=(10., 100., 1e3), drogue_diameter=(.1, .5, 10), drogue_rating=(50., 100., 15e3), float_volume=(.05, 0, 10), beacon_hours=(1, 0, 240)), dict(reefing=['at-once', 'reefed'], drogue=['none', 'ribbon']), {},
          lambda o: ([o.speed, o.opens.pulls[0], o.opens.pulls[-1], o.opens.q, o.opens.height], [o.d['reefed_rating'], o.d['main_rating'], o.d['drogue_rating'], o.floats, o.d['beacon_hours']])),
         ('separation', joint, dict(diameter=(.01, .2, 10), push_energy=(10, 10, 2e4), spin_impulse=(10, 0, 2e4)), dict(release=list(RELEASE), push=['none', 'springs', 'small-motors']), dict(spin_impulse=1000.), lambda o: ([], [o.holds*pi*o.d['diameter'], o.speed, o.d['spin_impulse']])),
         ('motors of a joint', joint, dict(push_impulse=(100, 100, 2e5)), {}, dict(push='small-motors', push_impulse=1000.), lambda o: ([], [o.speed])),
         ('fairing', fairing, dict(diameter=(.01, .3, 12), base_diameter=(.01, .3, 12), barrel_length=(.01, 0, 25), nose_length=(.01, .3, 20)), {}, {}, lambda o: ([o.d['diameter']/o.d['nose_length']], [o.volume])),
         ('jets', jets, dict(thrust=(.05, .05, 50), propellant_mass=(.1, .1, 5e3), strings=(1, 1, 2)), dict(propellant=list(GAS), layout=list(LAYOUT)), {}, lambda o: ([o.valve], [o.impulse, o.turn, ways[o.d['layout']], o.d['strings']])),
         ('solid', solid, dict(diameter=(.01, .1, 5), segments=(1, 1, 6), segment_length=(.01, .2, 10), bore=(.01, .05, 4), throat_diameter=(1e-3, .01, 1.5), area_ratio=(.1, 2, 100), rated_pressure=(1e5, 1e6, 2e7)), dict(propellant=list(GRAIN)), dict(rated_pressure=55e5), lambda o: ([o.peak/o.rated], [o.propellant_mass*o.isp, o.isp, o.time, o.thrust])),
         ('power', power, dict(cell_area=(.05, .05, 50), battery_energy=(10, 10, 2e4), rated_power=(10, 10, 2e3)), dict(cells=['none', 'silicon-1958'], mounting=['body', 'paddles'], cover_glass=[100., 500.], battery=list(CELL), spares=[0, 1]), {},
          lambda o: ([], [o.sunlit, o.d['cover_glass'], o.battery and o.d['battery_energy'], {'none': 0, 'silver-zinc': 1, 'nickel-cadmium': 9}[o.d['battery']], o.d['rated_power'], o.d['spares']])),
         ('generators', power, dict(generators=(1, 1, 12)), dict(generator=['none', 'lead-telluride', 'silicon-germanium']), dict(cells='none', battery='none', generator='silicon-germanium', generators=2, rated_power=320.), lambda o: ([o.heat], [o.new, o.at(42)])),
         ('radio', radio, dict(transmit_power=(.1, .1, 100), dish_diameter=(.01, 0, 5), carrier_share=(.01, .05, .9), slowest_rate=(1, 1, 1000)), dict(band=list(BAND), coding=list(EBN0), transponder=['none', 'fitted'], spares=[0, 1]), dict(band='2300-mhz', transmit_power=8., dish_diameter=2.74, carrier_share=.25, slowest_rate=2., coding='convolutional', transponder='fitted', spares=1),
          lambda o: ([o.pin], [o.beam, far0(o, 1), far0(o, 128), o.d['slowest_rate'], o.d['transponder'] == 'fitted', o.d['spares']])),
         ('bus', bus, dict(spin_rate=(.5, 1, 100), diameter=(.01, .3, 5), height=(.01, .1, 5), rated_mass=(5, 20, 5e3), box_volume=(.005, .005, 1.), box_wall=(.5, 1, 30), heaters=(1, 0, 500), data_store=(1e6, 0, 1e9)), dict(pointing=['spin', 'three-axis'], electronics=list(HARD), finish=list(FINISH), spares=[0, 1]), dict(rated_mass=90., heaters=10., data_store=4e6, box_wall=3.),
          lambda o: ([o.pin, o.boxes/o.d['box_volume'], abs(o.warm-288.), max(253.-o.dark, 0), o.d['spin_rate']], [o.room, o.area, o.rated, o.dose, o.d['box_wall'], o.dark, -o.warm+1e3, o.d['spin_rate'], o.d['pointing'] != 'spin', o.d['data_store'], o.d['spares']])),
         ('capsule', capsule, dict(base_diameter=(.01, .5, 6), cap_radius=(.01, .3, 10), top_diameter=(.01, .2, 4), side_angle=(.5, 5, 45), shield_thickness=(1e-3, .005, .1), balance_offset=(.01, 0, .3), retro_motors=(1, 1, 6), retro_impulse=(1e3, 1e4, 2e6), crew=(1, 1, 3), cabin_pressure=(.01, .3, 1.01), stores=(.5, .5, 30), absorber=(.1, .5, 200), escape_thrust=(1e3, 0, 2e6), couch_stroke=(.01, 0, .5)),
          dict(shield=list(SHIELD), landing_bag=['none', 'fitted'], cabin=['none', 'crew-cabin'], retro_pack=['none', 'fitted'], gas=['oxygen', 'oxygen-nitrogen']), {**CAPSULE_1, 'retro_pack': 'fitted', 'retro_motors': 3, 'retro_impulse': 133e3, 'balance_offset': .05}, flight),
         ('instrument', lambda **k: instrument('magnetometer', **k), dict(copies=(1, 1, 4), boom=(.1, 0, 15)), {}, dict(boom=5.2), lambda o: ([o.power, field_error(o.arm)], [o.bits])),
         ('camera', lambda **k: instrument('camera', **k), dict(aperture=(1e-3, .01, .5)), {}, {}, lambda o: ([o.pixel, o.power], []))]
    base = dict(hull=HULL, guidance=GUIDE, recovery=CHUTE, separation=JOINT, fairing=FAIR, jets=JETS, solid=SOLID, power=POWER, generators=POWER, radio=RADIO, bus=BUS, capsule=CAPS); base['motors of a joint'] = JOINT
    moves = 0; free = []
    for kind, make, numbers, choices, start, judge in K:
        def sheet(d):
            o = make(**d); small, large = judge(o); mass = getattr(o, 'launch', getattr(o, 'mass', 0.)) or 0.; return [mass+(o.d.get('propellant_mass', 0.) if kind == 'jets' else 0.), hours(o)]+list(small), list(large)
        d0 = {**start}; now = {**base.get(kind, dict(copies=1, aperture=.03, boom=5.2)), **start}; was = sheet(d0)
        todo = [(k, x) for k, (st, lo, hi) in numbers.items() for x in {min(now[k]+max(round(.1*now[k]/st)*st, st), hi), max(now[k]-max(round(.1*now[k]/st)*st, st), lo)} if abs(x-now[k]) > 1e-9]+[(k, x) for k, names in choices.items() for x in names if x != now[k]]
        for k, x in todo:
            extra = dict(steering_angle=(5., 10.)[x == 'jet-vanes'] if x != 'none' else 0., vane_area=.04 if x == 'jet-vanes' else 0.) if k == 'steering' else dict(push_energy=300. if x == 'springs' else 0., push_impulse=1000. if x == 'small-motors' else 0.) if k == 'push' else dict(spin_rate=0.) if x == 'three-axis' else dict(drogue_diameter=0., drogue_rating=0.) if (k, x) == ('drogue', 'none') else dict(shield_thickness=.04) if x == 'ablator' else dict(cabin_pressure=.35) if k == 'gas' else dict(rudders='none', fin_span=0., fin_root=0., fin_tip=0.) if (k, x) == ('fins', 'none') else dict(frame_thrust=0.) if (k, x) == ('engine_mounts', 0) else dict(retro_motors=0, retro_impulse=0.) if (k, x) == ('retro_pack', 'none') else dict(crew=0, stores=0., absorber=0., escape_thrust=0., couch_stroke=0., cabin_pressure=0.) if (k, x) == ('cabin', 'none') else dict(generators=0) if (k, x) == ('generator', 'none') else {}
            a = sheet({**d0, k: x, **extra}); moves += 1; tiny = 1e-9
            if not (a[0][0] > was[0][0]+.0999 or any(n_ > o_*1.001+tiny for n_, o_ in zip(a[0], was[0])) or any(n_ < o_*.999-tiny if o_ > 0 else n_ < o_-tiny for n_, o_ in zip(a[1], was[1]))): free.append((kind, k, x))
    return moves, free


# ================================================================ the tables of documents 07 to 10
n = lambda x, d=0: f'{x:,.{d}f}' if abs(x) >= 1000 or d else f'{x:.0f}'
hours = lambda o: sum(o.work.values())
TABLES = {}; FACTS = {}


def table(name, head, rows): TABLES[name] = '| '+' | '.join(head)+' |\n'+'|---'*len(head)+'|\n'+'\n'.join('| '+' | '.join(r)+' |' for r in rows)


def changes(name, make, head, cells, rows):
    """One value changed at a time. rows: (words, dict of values)."""
    table(name, ['Change']+head+['Work, h'], [[w]+cells(o)+[n(hours(o))] for w, o in ((w, make(**kw)) for w, kw in rows)])


def tables():
    mm = lambda t: n(t*1e3, 1)
    tail = dict(engine_mounts=1, frame_thrust=1.2e5, fins='four', fin_span=.6, fin_root=1., fin_tip=.6, length=1.30)
    changes('hull', lambda **k: hull(20e3, **k), ['Skin, mm', 'Set by', 'Holds, kN/m', 'Room, m³', 'Dry mass, kg'], lambda o: [mm(o.skin), o.governs, n(o.holds/1e3), n(o.volume, 2), n(o.mass, 1)],
            [('**Default**: a plain ring', {}), ('Twice as long', dict(length=1.70)), ('`steel-304l`', dict(material='steel-304l')), ('`ti-6al-4v`', dict(material='ti-6al-4v')), ('`stiffened`', dict(construction='stiffened')), ('Skin 3.0 mm', dict(skin=3e-3)),
             ('1.80 m wide at both ends', dict(lower_diameter=1.8, upper_diameter=1.8)), ('Water ballast, 500 kg', dict(water_ballast=500.)), ('The tail of the sounding rocket: 1.30 m, frame for 120 kN, four fins', tail), ('The same with rudders', {**tail, 'rudders': 'fitted'})])
    changes('guidance', guidance, ['Power, W', 'Battery lasts, min', 'Radio reaches, km', 'Side force of a pair of vanes, share of thrust', 'Four vanes take from the thrust', 'Dry mass, kg'],
            lambda o: [n(o.power), n(o.time/60) if o.time else '0', n(o.reach/1e3), n(vane_share(o), 3) if o.d['steering'] == 'jet-vanes' else 'none', n(100*vane_drag(o, ENG.engine())/ENG.engine().F, 1)+'%' if o.d['steering'] == 'jet-vanes' else 'none', n(o.mass, 1)],
            [('**Default**', {}), ('`platform`', dict(inertial_unit='platform')), ('`none` for the inertial unit', dict(inertial_unit='none')), ('`clock`', dict(program='clock')), ('`computer`', dict(program='computer')), ('`gimbal`, 5°', dict(steering='gimbal', steering_angle=5., vane_area=0.)),
             ('Steering `none`', dict(steering='none', steering_angle=0., vane_area=0.)), ('Vanes of 0.020 m²', dict(vane_area=.020)), ('Vanes turn 15°: the sounding rocket', dict(steering_angle=15.)), ('Battery 3,000 Wh', dict(battery_energy=3000.)), ('Radio 10 W', dict(radio_power=10.)), ('Two copies', dict(copies=2))])
    changes('recovery', recovery, ['Lands 700 kg at, m/s', 'Main opens at, Pa', 'Pull while held, kN', 'Pull after the cut, kN', 'Of its rated loads', 'Height used, m', 'Mains, kg', 'Drogue, kg', 'Whole pack, kg'],
            lambda o: [n(o.speed, 1), n(o.opens.q), n(o.opens.pulls[0]/1e3, 1) if len(o.opens.pulls) > 1 else 'none', n(o.opens.pulls[-1]/1e3, 1), n(100*o.opens.use)+'%', n(o.opens.height), n(o.main, 1), n(o.drogue, 1), n(o.mass, 1)],
            [('**Default**', {}), ('Main 24 m', dict(main_diameter=24.)), ('Three mains of 10 m', dict(mains=3, main_diameter=10.)), ('Held at 30%', dict(reefed_share=.30)), ('Held for 4 s', dict(reefed_time=4.)), ('Held, sewn for 3 kPa', dict(reefed_rating=3e3)), ('Whole, sewn for 1 kPa', dict(main_rating=1e3)),
             ('Opens `at-once`, sewn for 1 kPa', dict(reefing='at-once', main_rating=1e3)), ('Drogue 1.8 m', dict(drogue_diameter=1.8)), ('No drogue', dict(drogue='none')), ('Float of 1.00 m³', dict(float_volume=1.)), ('No beacon', dict(beacon_hours=0.))])
    changes('separation', joint, ['Holds, kN/m', 'Parts 400 kg from 900 kg at, m/s', 'Dry mass, kg'], lambda o: [n(o.holds/1e3), n(o.speed, 2), n(o.mass, 1)],
            [('**Default**', {}), ('`clamp-band`', dict(release='clamp-band')), ('Push `none`', dict(push='none', push_energy=0.)), ('Springs of 1,200 J', dict(push_energy=1200.)), ('`small-motors`, 2,000 N s', dict(push='small-motors', push_energy=0., push_impulse=2000.)), ('Spin motors, 1,000 N s', dict(spin_impulse=1000.)), ('Diameter 1.90 m', dict(diameter=1.9))])
    changes('fairing', fairing, ['Room, m³', 'Mass, kg'], lambda o: [n(o.volume, 2), n(o.mass, 1)], [('**Default**', {}), ('Nose 3.00 m long', dict(nose_length=3.)), ('Barrel 2.50 m', dict(barrel_length=2.5)), ('Diameter 1.60 m on a base of 1.10 m', dict(diameter=1.6)), ('Diameter and base 3.00 m, barrel 4 m, nose 5 m', dict(diameter=3., base_diameter=3., barrel_length=4., nose_length=5.))])
    changes('jets', jets, ['Specific impulse, s', 'Impulse aboard, N s', 'A valve takes, W', 'Dry mass, kg', 'With propellant, kg'], lambda o: [n(o.isp), n(o.impulse), n(o.valve, 1), n(o.dry, 1), n(o.dry+o.d['propellant_mass'], 1)],
            [('**Default**: nitrogen', {}), ('`hydrogen-peroxide`', dict(propellant='hydrogen-peroxide')), ('`hydrazine`', dict(propellant='hydrazine')), ('`nto-mmh`', dict(propellant='nto-mmh')), ('Thrust 50 N each', dict(thrust=50.)), ('`twelve`', dict(layout='twelve')), ('Two strings', dict(strings=2)), ('Propellant 20 kg', dict(propellant_mass=20.))])
    changes('solid', solid, ['Propellant, kg', 'Burns, s', 'Mean thrust in vacuum, kN', 'Highest pressure, bar', 'Specific impulse in vacuum, s', 'Case and nozzle, kg', 'Gives 100 kg, m/s'], lambda o: [n(o.propellant_mass), n(o.time, 1), n(o.thrust/1e3, 1), n(o.peak/1e5, 1), n(o.isp, 1), n(o.mass, 1), n(o.speed(100.))],
            [('**Default**', {}), ('`htpb`', dict(propellant='htpb')), ('Bore 0.36 m', dict(bore=.36)), ('Two segments of 0.80 m', dict(segments=2, segment_length=.8)), ('Three segments of 1.60 m, throat 260 mm', dict(segments=3, throat_diameter=.26)), ('Throat 115 mm', dict(throat_diameter=.115)), ('Throat 180 mm', dict(throat_diameter=.18)), ('Area ratio 50', dict(area_ratio=50.))])
    changes('power', power, ['New in sunlight, W', 'New from generators, W', 'After 42 years, W', 'Battery, kg', 'Mass, kg'], lambda o: [n(o.sunlit), n(o.new), n(o.at(42)) if o.new else 'none', n(o.battery, 1), n(o.mass, 1)],
            [('**Default**: an early satellite that spins', {}), ('Cells on `paddles`, vehicle on three axes', dict(mounting='paddles', pointing='three-axis')), ('`thick` cover glass', dict(cover_glass=500.)), ('3.0 m² of cells', dict(cell_area=3.)), ('Battery 300 Wh', dict(battery_energy=300.)), ('`silver-zinc`, 300 Wh', dict(battery='silver-zinc', battery_energy=300.)), ('No spare control box', dict(spares=0)),
             ('Four `lead-telluride`, no cells, no battery, 160 W', dict(cells='none', battery='none', generator='lead-telluride', generators=4, rated_power=160.)), ('One `silicon-germanium`, no cells, no battery, 160 W', dict(cells='none', battery='none', generator='silicon-germanium', generators=1, rated_power=160.)),
             ('Two `silicon-germanium`, 320 W', dict(cells='none', battery='none', generator='silicon-germanium', generators=2, rated_power=320.))])
    far_ = lambda o: [n(o.far(*STATION['26 m, 1964'][:2], 6., None, 0.)/AU, 2) if o.d['band'] == '2300-mhz' else 'none', n(o.far(*STATION['70 m, 1995'], None, 0.)/AU, 1) if o.d['band'] == '2300-mhz' else 'none']
    P = dict(band='2300-mhz', transmit_power=8., dish_diameter=2.74, carrier_share=.25, slowest_rate=2., coding='convolutional', transponder='fitted', spares=1)
    changes('radio', radio, ['Gain, dBi', 'Beam, °', 'Reaches into 26 m of 1964, au', 'Into 70 m of 1995, au', 'Power, W', 'Mass, kg'], lambda o: [n(o.gain, 1), n(o.beam, 1)]+far_(o)+[n(o.pin, 1), n(o.mass, 1)],
            [('**Default**: a beacon of 1957', {}), ('Radio of the reference probe', P), ('Its carrier share 0.10', {**P, 'carrier_share': .1}), ('Its slowest step 16 bit/s', {**P, 'slowest_rate': 16.}), ('Its dish 1.20 m', {**P, 'dish_diameter': 1.2}), ('Its sender 20 W', {**P, 'transmit_power': 20.}), ('Without coding', {**P, 'coding': 'none'}), ('Without a spare', {**P, 'spares': 0})])
    changes('bus', bus, ['Frame, kg', 'Box walls, kg', 'Parts stand, krad', 'Inside, in sunlight and in long darkness, K', 'Power, W', 'Mass, kg'], lambda o: [n(o.frame, 1), n(o.box, 1), n(o.dose), n(o.warm)+' and '+n(o.dark), n(o.pin), n(o.mass, 1)],
            [('**Default**: a small satellite that spins', {}), ('`three-axis`', dict(pointing='three-axis')), ('Built for 250 kg', dict(rated_mass=250.)), ('`white-paint`', dict(finish='white-paint')), ('`polished-aluminum`', dict(finish='polished-aluminum')), ('`blankets`', dict(finish='blankets')), ('`blankets-shutters`', dict(finish='blankets-shutters')), ('Heaters 40 W', dict(heaters=40.)), ('Box walls 5 mm', dict(box_wall=5.)), ('Box walls 11 mm', dict(box_wall=11.)), ('`tolerant` parts', dict(electronics='tolerant')), ('`hardened` parts', dict(electronics='hardened')), ('Recorder for 4 Mbit', dict(data_store=4e6)), ('A cold spare of the logic', dict(spares=1))])
    changes('capsule', capsule, ['Frame, kg', 'Shield, kg', 'Retro motors, kg', 'Cabin, crew and life support, kg', 'Capsule, kg', 'With escape tower, kg'], lambda o: [n(o.frame), n(o.shield), n(o.retro), n(o.life+o.people+o.couch), n(o.mass), n(o.launch)],
            [('**Default**, without a crew', {}), ('Base 2.40 m, cap radius 2.56 m, top 1.00 m', dict(base_diameter=2.4, cap_radius=2.56, top_diameter=1.)), ('`ablator`, 40 mm', dict(shield='ablator', shield_thickness=40e-3)), ('No landing bag', dict(landing_bag='none')), ('Retro impulse 200 kN s', dict(retro_impulse=200e3)), ('Balance off center by 60 mm', dict(balance_offset=.06)),
             ('`crew-cabin` for one, of `base.first-hop`', CAPSULE_1), ('The same for 3 days, `absorber` 6 kg', {**CAPSULE_1, 'stores': 3., 'absorber': 6.}), ('The same with `oxygen-nitrogen` at 1.01 bar', {**CAPSULE_1, 'gas': 'oxygen-nitrogen', 'cabin_pressure': 1.01}), ('The same with 2 people, base 2.30 m, `cap_radius` 2.46 m, `absorber` 4 kg', {**CAPSULE_1, 'crew': 2, 'base_diameter': 2.3, 'cap_radius': 2.46, 'absorber': 4.})])
    table('instruments', ['Name', 'What it reads', 'Its channel, and the end of its scale', 'Mass, kg', 'Power, W', 'Bits a second', 'Work, h'], [[f'`{k}`', READS[k], SCALE.get(k, 'none')]+([n(instrument(k).mass, 1), n(instrument(k).power, 1), n(instrument(k).bits)]+[n(hours(instrument(k)))]) for k in INST])
    table('teardown', ['Units of the block taken apart', 'Wear of the next unit is known to, one standard deviation', 'Firings of 30 s that its band clears'], [[str(k), n(wear_spread(k), 1)+'%', str(firings(wear_spread(k)))] for k in (0, 1, 2, 4, 10)]+[['This very unit, once', n(wear_spread(1, True), 1)+'%', str(firings(wear_spread(1, True)))]])
    h = lambda x: n(24*x); GC = guidance(inertial_unit='free-gyros', program='clock', steering='none', battery_energy=3000.).power+15.5   # its guidance unit and small instruments
    table('clocks', ['Cabin', 'Oxygen, h', 'Carbon dioxide, h', 'Water, h', 'Electricity from 3,000 Wh, h', 'A fire grows, times that in air'], [[w, h(c.clock['oxygen']), h(c.clock['dioxide']), h(c.clock['water']), n(.9*3000/(c.power+GC), 1), n(c.fire, 1)] for w, c in
          ((w, capsule(**{**CAPSULE_1, **k})) for w, k in (('Of `base.first-hop`', {}), ('`stores` 3 days', dict(stores=3.)), ('`stores` 3 days, `absorber` 6 kg', dict(stores=3., absorber=6.)), ('`oxygen-nitrogen` at 1.01 bar', dict(gas='oxygen-nitrogen', cabin_pressure=1.01)), ('Two people, base 2.30 m, `cap_radius` 2.46 m', dict(crew=2, base_diameter=2.3, cap_radius=2.46)), ('The same, `absorber` 4 kg', dict(crew=2, base_diameter=2.3, cap_radius=2.46, absorber=4.))))])
    table('booms', ['Boom, m', 'What the field is off by, nT', 'Mass with the boom, kg'], [[n(b, 1), n(field_error(b), 2), n(instrument('magnetometer', boom=b).mass, 1)] for b in (0., 1., 2., 5.2, 10.)])
    s = sounding(); o = hop(fly=True); p = probe(); p2 = probe(2); vehicles(s, o, p, p2); facts(s, o, p, p2)


def share(g, seconds, engine=False):
    """Percent of a battery used from two minutes before liftoff, with the sensors of an engine and two tanks on it."""
    return n(100*(g.power+(5.*(ENG.N_SENSORS+8) if engine else 0.))*(seconds+120)/3600/(.9*g.d['battery_energy']))+'%'


READS = {'pressure-gauge': 'Pressure of the upper air', 'ultraviolet-spectrograph': 'The Sun in ultraviolet, and ozone', 'grenades': 'Wind and temperature up to 90 km, from sound', 'particle-counter': 'Dose rate, region by region', 'camera': 'Pictures', 'horizon-scanner': 'Where the edge of the Earth is',
         'sun-sensor': 'Where the Sun is', 'temperature-panel': 'Temperature at one place of the hull', 'dust-panel': 'Hits by meteoroids', 'plasma-probe': 'Speed and density of the solar wind', 'magnetometer': 'Magnetic field', 'low-energy-ions': 'Slow ions, which tell the inside of the bubble from the outside',
         'cosmic-ray-telescope': 'Fast particles from outside', 'plasma-wave-receiver': 'Radio noise of the plasma, and so its density', 'ultraviolet-photometer': 'Glow of hydrogen, and so where the nose of the bubble is', 'entry-package': 'Heat, pressure and load on a payload that comes back'}


SCALE = {'pressure-gauge': '`pressure`, 0.010 bar', 'ultraviolet-spectrograph': '`count_rate`, 100,000 a second', 'particle-counter': '`dose_rate`, 1,000 mGy/h', 'horizon-scanner': '`angle`, 90°', 'sun-sensor': '`angle`, 180°', 'temperature-panel': '`temperature`, 1,200 K', 'dust-panel': '`count_rate`, 10 a second',
         'plasma-probe': '`speed`, 1,000 km/s', 'magnetometer': '`field`, 60,000 nT', 'low-energy-ions': '`count_rate`, 10,000 a second', 'cosmic-ray-telescope': '`count_rate`, 100 a second', 'plasma-wave-receiver': '`count_rate`, 100,000 a second: the tone of the plasma', 'ultraviolet-photometer': '`count_rate`, 10,000 a second'}


def vane_drag(g, e):
    """N that four vanes take from the thrust while they stand straight, PRP-M12."""
    return 4*.6*PRP_exit(e)[0]*g.d['vane_area']*.05 if g.d['steering'] == 'jet-vanes' else 0.


def vane_share(g, e=None):
    e = e or ENG.engine(); q, M = PRP_exit(e); return 2*.6*q*g.d['vane_area']*4*math.radians(g.d['steering_angle'])/math.sqrt(M*M-1)/e.F


def away(o): return .7*o.f['maxq'][1]*pi*o.cap.d['base_diameter']**2/4+5*(o.craft+o.cap.tower)*g0      # [F] to get clear of a rocket that still pushes: the air on the capsule with its tower, and five times their weight


def low(o, held):                                                                       # height an abort from the pad needs: the main thrown out as it stops climbing, its lines taut at 5 m/s [F]
    D = o.rec.d['main_diameter']; share = o.rec.d['reefed_share']; return fill(.5*1.2*25, 100., o.lands, 1.05*pi/4*1.9**2, o.rec.drag, D, [(0., share, HELD, held), (share, 1., FREED, None)])[2]


def gate(o):                                                                            # share of its rated loads that the main meets when it opens at the 4 kPa that the texts of the Procedures allow
    d = o.rec.d; D = d['main_diameter']; a, b = fill(4e3, H_MAIN, o.lands, 1.05*pi/4*1.9**2, o.rec.drag, D, [(0., d['reefed_share'], HELD, d['reefed_time']), (d['reefed_share'], 1., FREED, None)])[0]; return max(a/o.rec.opens.held, b/o.rec.opens.whole)


def flight_isp(o): e = o.e; return e.Isl+(e.Iv-e.Isl)/3-o.lost/e.m/g0
def unburned(o): return sum(p[2] for p in o.parts)-(o.st.M0-o.st.end)     # its peroxide is gone first


def gained(o):
    return n(flight_isp(o)*g0*math.log(o.st.M0/o.st.end))      # [F] a first stage flies most of its burn in thin air: a third of the way from sea level to vacuum


def vehicles(s, o, p, p2):
    kg = lambda x: n(x, 1)
    line = lambda c, h, t: [f'`{c.name}`', n(c.carried), n(c.N/1e3, 1), n(h/1e3), n(t*1e3, 1)]
    lone = lambda: sounding(cut=1300.)
    row = lambda w, o: [w, n(o.st.M0), n(o.f.apex/1e3), n(o.at_q.margin, 2), n(100*o.use)+'%', n(o.qb/1e3, 1)]
    table('sounding-changes', ['Change', 'Liftoff, kg', 'Peak, km', 'Stability at the greatest air pressure, diameters', 'Steering used, at its worst', 'Air pressure when the engine stops, kPa'],
          [row(w, o) for w, o in (('**Reference**', s), ('Water 400 kg', sounding(rocket=dict(water=400.))), ('No water', sounding(rocket=dict(water=0.))), ('Both barrels half a meter longer', sounding(rocket=dict(ox=1.62, al=1.67))),
                                  ('The same, with peroxide for 105 s', sounding(rocket=dict(ox=1.62, al=1.67), engine=dict(peroxide_time=105.))), ('Larger fins, 0.80 by 1.30 by 0.80 m', sounding(rocket=dict(fins=(.8, 1.3, .8)))), ('Engine cut at 1,300 m/s', lone()))])
    table('supplied', ['Peroxide for', 'Liftoff, thrust over weight', 'Peak with walls as our formulas give them, km', 'Peak with walls 1.93 times as heavy, km'], [[f'{b+8} s', ' and '.join(n(supplied(b, k).push, 2) for k in (1., 1.93))]+[n(supplied(b, k).f.apex/1e3) for k in (1., 1.93)] for b in (110, 125, 135)])
    rest = lambda tank_, use, sec: f'{n(tank_.capacity-use*sec)} kg'
    table('vehicle-sheets', ['Line', 'Limit', '`base.sounding-rocket`', '`base.first-hop`'],
          [['`liftoff-mass`', '35,000 kg', n(s.st.M0)+' kg', n(o.st.M0)+' kg'], ['`liftoff-push`', 'at least 1.15', n(s.push, 2), n(o.push, 2)], ['`speed-gained`, first stage', 'none', gained(s)+' m/s', gained(o)+' m/s'], ['`left`, oxygen', 'at least 0', rest(s.ta, s.e.ox, s.burn), rest(o.ta, o.e.ox, o.f['cut']['t'])], ['`left`, alcohol', 'at least 0', rest(s.tb, s.e.fu, s.burn), rest(o.tb, o.e.fu, o.f['cut']['t'])],
           ['`battery`, first stage', '100%', share(s.gu, s.f.ta+s.down.fall.t, True), share(o.gb, o.f['cut']['t'], True)], ['`battery`, capsule', '100%', '', share(NS(d=o.gc.d, power=o.gc.power+o.cap.power+sum(i.power for i in o.ins)), o.f['land']['t'])],
           ['`air-pressure`', 'none', n(s.f.q/1e3, 1)+' kPa', n(o.f['maxq'][1]/1e3, 1)+' kPa'], ['`steering`', '100%', n(100*s.use)+'%', n(100*o.use)+'%'], ['`stability`', 'none, it steers', n(s.least, 2), n(o.least, 2)],
           ['`tail.frame-load`', 'the frame', f'{n(s.e.Fv/1e3, 1)} of 120 kN', f'{n(o.e.Fv/1e3, 1)} of 420 kN'], ['`chutes.main-pressure`', '`reefed_rating`', f'{n(s.rec.opens.q)} of {n(s.rec.d["reefed_rating"])} Pa', f'{n(o.rec.opens.q)} of {n(o.rec.d["reefed_rating"])} Pa'], ['`chutes.main-pull`', '100%', n(100*s.rec.opens.use)+'%', n(100*o.rec.opens.use)+'%'],
           ['`chutes.afloat`', 'at least what lands', f'{n(s.rec.floats)} for {math.ceil(s.empty-1e-9)} kg', f'{n(o.rec.floats)} for {math.ceil(o.lands-1e-9)} kg'],
           ['`capsule.escape`', '`escape_thrust`', '', f'{n(away(o)/1e3)} of 231 kN']])
    table('sounding-loads', ['Foot of', 'Carries, kg', 'Line load, kN/m', 'Holds, kN/m', 'Skin, mm'], [line(c, h, t) for c, h, t in zip(s.st.cuts, (s.tail.holds, s.ta.holds, s.mid.holds, s.tb.holds, s.ring.holds, s.nose.holds), (s.tail.skin, s.ta.tb, s.mid.skin, s.tb.tb, s.ring.skin, s.nose.skin))])
    table('hop-loads', ['Foot of', 'Carries, kg', 'Line load, kN/m', 'Holds, kN/m', 'Skin, mm'], [line(c, h, t) for c, h, t in zip(o.st.cuts, (o.tail.holds, o.ta.holds, o.mid.holds, o.tb.holds, o.neck.holds), (o.tail.skin, o.ta.tb, o.mid.skin, o.tb.tb, o.neck.skin))])
    hw, sw = windy(o), windy(s); open_ = lambda w, m, L: n(100*(w[2][m] <= L).mean())+'%'
    table('wind-days', ['Month', 'Hop: the mean wind asks, Pa rad', 'Days under 2,000', 'Days under 3,000', 'Sounding rocket: the mean wind asks, Pa rad', 'Days under 2,000', 'Days under 3,000'], [[a, n(round(hw[1][m], -1)), open_(hw, m, 2000), open_(hw, m, 3000), n(round(sw[1][m], -1)), open_(sw, m, 2000), open_(sw, m, 3000)] for a, m in (('January', 0), ('April', 3), ('July', 6), ('October', 9))])
    P = s; G = SENSOR; rows = [('engine', s.e.mass+G*ENG.N_SENSORS, s.e.peroxide), ('tail', s.tail.mass, 0), ('oxygen', s.ta.dry+s.ta.gas, s.ta.capacity), ('middle', s.mid.mass, 0), ('alcohol', s.tb.dry+s.tb.gas, s.tb.capacity), ('ring', s.ring.mass+G, 650.), ('nose', s.nose.mass, 0), ('guidance', s.gu.mass+3*G, 0), ('chutes', s.rec.mass+3*G, 0), ('instrument', s.payload, 0)]
    table('sounding-parts', ['Part', 'Dry, kg', 'What it holds, kg'], [[f'`{a}`', kg(b), n(c) if c else ''] for a, b, c in rows])
    rows = [('engine', o.e.mass+G*ENG.N_SENSORS, o.e.peroxide), ('tail', o.tail.mass, 0), ('oxygen', o.ta.dry+o.ta.gas, o.ta.capacity), ('middle', o.mid.mass, 0), ('alcohol', o.tb.dry+o.tb.gas, o.tb.capacity), ('neck', o.neck.mass, 0), ('booster_guidance', o.gb.mass+3*G, 0), ('joint', o.jn.mass+G, 0), ('capsule', o.cap.mass+9*G, 0), ('escape tower, part of `capsule`', o.cap.tower, 0),
            ('jets', o.jt.dry+2*G, o.jt.d['propellant_mass']), ('guidance', o.gc.mass+3*G, 0), ('chutes', o.rec.mass+3*G, 0)]+[(k, i.mass+G*i.sensors, 0) for k, i in zip(('horizon', 'pressure', 'skin'), o.ins)]
    table('hop-parts', ['Part', 'Dry, kg', 'What it holds, kg'], [[f'`{a}`' if '`' not in a else a, kg(b), n(c) if c else ''] for a, b, c in rows])
    rows = [('bus', p.bus.mass+3*G, 0), ('power', p.po.mass+3*G, 0), ('radio', p.ra.mass+G, 0), ('jets', p.jt.dry+2*G, 25)]+[(k, i.mass+G, 0) for k, i in zip(('plasma', 'ions', 'cosmic_rays', 'waves', 'glow', 'field'), p.ins)]
    table('probe-parts', ['Part', 'Dry, kg', 'What it holds, kg'], [[f'`{a}`', kg(b), n(c) if c else ''] for a, b, c in rows])
    table('probe-power', ['Years after launch', 'One generator, W', 'Two generators, W'], [[str(t), n(p.at[t]), n(p2.at[t])] for t in (0, 20, 42, 83)])
    f = o.f; c = f['cut']; land = f['land']
    table('hop-flight', ['', 'Ours', 'Mercury-Redstone 3'], [['Liftoff, thrust over weight', n(o.push, 2), '1.19'], ['Greatest air pressure', f"{n(f['maxq'][1]/1e3, 1)} kPa at {n(f['maxq'][0])} s", '28.1 kPa at 84 s'],
          ['Engine stops', f"{n(c['t'])} s, {n(c['h']/1e3, 1)} km up, {n(c['Vi'])} m/s", '142 s, 2,252 m/s'], ['Greatest load going up', f"{n(f['gup'][1], 1)} g", '6.2 g'], ['Peak', f"{n(f['apo'][1]/1e3, 1)} km, set", '187.5 km'],
          ['Distance', f"{n(land['rng']/1e3)} km, set", '487 km'], ['Greatest load coming down', f"{n(f['gent'][1], 1)} g", '11.0 g'], ['Splashdown', f"{n(land['t'])} s, at {n(o.rec.speed, 1)} m/s", '922 s, about 9.1 m/s']])
    worst = lambda w, L: n(100*(w[2] <= L).mean(1).min())+'%'; FACTS.update({'o.jan': n(round(hw[1][0], -1)), 'o.stiff': n(round(windy(o, 1, drift=False)[1][0], -1)), 'o.worst': worst(hw, 3000), 's.worst': worst(sw, 3000), 'o.worst2': worst(hw, 2000), 's.worst2': worst(sw, 2000)})
    for key, rows, load in (('small-launcher', [('third', 75, 420, 278), ('second', 430, 3700, 278), ('first', round(o.booster, -1)+75, round(o.wet, -1), flight_isp(o), unburned(o))], 90.), ('capsule-launcher', [('second', 3200, 38000, 320), ('first', 14000, 205000, 285)], 5500.)):
        st = stages(rows, load); TABLES[key] = '\n'.join(f'| {a.capitalize()} | {n(b)} | {n(p_)} | {n(I)} | {n(v)} |' for (a, b, p_, I, *_), (_, _, v) in reversed(list(zip(rows, st))))+f"\n| **Together, {n(st[-1][1])} kg at liftoff** | | | | **{n(sum(x[2] for x in st))}** |"
    table('probe-link', ['Step, bit/s', 'Into 64 m of 1975, au', 'Into 70 m of 1995, au'], [[n(r), n(reach_au(p.ra, '64 m, 1975', r)), n(reach_au(p.ra, '70 m, 1995', r))] for r in p.ra.rates[:6]])


def facts(s, o, p, p2):
    """Single numbers that the text of documents 07 to 10 quotes."""
    c = o.f['cut']; dry = sounding(rocket=dict(water=0.)); dart = fall(s.f.apex, s.empty+650., .95*.3); sup = [supplied(b, k) for k in (1., 1.93) for b in (110, 125, 135)]; one = p.ra; dish_au = lambda share: n(reach_au(radio(**{**one.d, 'carrier_share': share}), '70 m, 1995', 2.))
    kW = o.gc.power+o.cap.power+sum(i.power for i in o.ins); two = capsule(**{**CAPSULE_1, 'crew': 2, 'base_diameter': 2.3, 'cap_radius': 2.46})
    FACTS.update({'s.m': n(s.st.M0), 's.l': n(s.st.L, 2), 's.n0': n(s.push, 2), 's.q': n(s.f.q/1e3), 's.tq': n(s.f.tq), 's.Mq': n(s.f.Mq, 1), 's.tb': n(s.f.tb, 1), 's.zb': n(s.f.zb/1e3, 1), 's.vb': n(s.f.vb), 's.gb': n(s.f.ab, 1), 's.apex': n(s.f.apex/1e3), 's.skin': n(s.f.skin),
        's.need': n(s.need_side, 3), 's.useM': n(s.use_M, 1), 's.uset': n(s.use_t), 's.use': n(100*s.use), 's.leM': n(s.least_M, 1), 's.lost': n(100*s.lost/s.e.F, 1), 'o.lost': n(100*o.lost/o.e.F, 1), 'o.low4': n(low(o, 4.)), 'o.low8': n(low(o, 8.)), 'o.mF': n(o.rec.opens.F/1e3), 'o.gate': n(100*gate(o)), 'o.dq': n(o.f['drogue'][3]/1e3, 1), 'o.stays': n(round(unburned(o), -1)), 's.fallq': n(s.down.fall.q/1e3), 's.turnt': n(s.turn[0]), 's.turnM': n(s.turn[1], 1), 'dry.turnt': n(dry.turn[0]), 'dry.turnM': n(dry.turn[1], 1), 'dry.least': n(dry.least, 1), 's.least': n(s.least, 1), 's.atq': n(s.at_q.margin, 2), 's.vane': n(s.vane, 3), 's.gd': n(s.down.fall.g), 's.v5': n(s.down.fall.v), 's.q5': n(s.down.fall.q5), 's.land': n(s.empty), 's.vl': n(s.rec.speed, 1), 's.dry': n(dry.f.apex/1e3), 's.worth': n(s.at_q.margin-dry.at_q.margin, 1), 's.dart': n(dart.v), 's.over': n(sum(p[2] for p in sounding(rocket=dict(ox=1.62, al=1.67)).parts)-49.-sounding(rocket=dict(ox=1.62, al=1.67)).burn*(s.e.ox+s.e.fu)),
        's.mq': n(s.rec.opens.q), 's.mF': n(s.rec.opens.F/1e3), 'o.m': n(o.st.M0), 'o.l': n(o.st.L, 2), 'o.b': n(o.booster), 'o.craft': n(o.craft), 'o.tower': n(o.cap.tower), 'o.F': n(o.e.F/1e3), 'o.Fv': n(o.e.Fv/1e3), 'o.need': n(o.need_side, 3), 'o.vane': n(o.vane, 3), 'o.rud': n(o.gives-o.vane, 3), 'o.useM': n(o.use_M, 1), 'o.uset': n(o.use_t), 'o.use': n(100*o.use), 'o.leM': n(o.least_M, 1), 'o.atq': n(o.at_q.margin, 2), 'o.left': n(o.burn-c['t']),
        'o.lefts': n((o.ta.capacity+o.tb.capacity-(o.e.ox+o.e.fu)*c['t'])/1e3, 1), 'o.mq': n(o.rec.opens.q/1e3, 2), 'o.hours': n(.9*3000/kW, 1), 'o.W': n(kW), 'o.lands': n(o.lands), 'o.esc': n(231e3/((o.craft+o.cap.tower)*g0)), 'two.hours': n(.9*3000/(two.power+kW-o.cap.power), 1),
        'sup.light': f'{n(sup[0].f.apex/1e3)} to {n(sup[2].f.apex/1e3)}', 'sup.heavy': f'{n(sup[3].f.apex/1e3)} to {n(sup[5].f.apex/1e3)}', 'sup.top': n(max(x.f.apex for x in sup if x.push < 1.10)/1e3, 1), 'sup.t': f'{n(sup[0].M0/1e3, 1)} to {n(sup[5].M0/1e3, 1)}',
        'p.m': n(p.mass), 'p.W': n(sum(p.load.values()), 1), 'p.need': n(p.need), 'p.two': n(p2.mass-p.mass), 'p.bits': n(p.bits), 'p.warm': n(p.bus.warm), 'p.dark': n(p.bus.dark), 'p.rated': n(p.bus.rated), 'p.boxes': n(p.bus.boxes*1e3), 'p.room': n(p.bus.room, 2), 'p.au10': dish_au(.10), 'p.au25': dish_au(.25), 'p.sender': n(4*8.)})
    return FACTS


def show(s):
    print('M0 %.0f empty %.0f burn %.1f L %.2f n0 %.2f nb %.1f | q %.0f kPa at %.1f s Mach %.1f | apex %.0f km burnout %.0f m/s at %.1f km skin %.0f K | margin worst %.2f at %.0f s Mach %.1f, at q %.2f, side %.3f of %.3f | chute %.1f m/s' % (
        s.st.M0, s.empty, s.burn, s.st.L, s.st.n0, s.st.nb, s.f.q/1e3, s.f.tq, s.f.Mq, s.f.apex/1e3, s.f.vb, s.f.zb/1e3, s.f.skin, s.worst[0], s.worst[1], s.worst[2], s.at_q.margin, s.need_side, s.vane, s.rec.speed))
    d = s.down; print('    at burnout q %.1f kPa | center empty %.2f, with water %.2f, outline %.2f: %s, falls at %.1f g, %.0f Pa at 5 km' % (s.qb/1e3, s.xg0, s.dart, d.x, 'flat' if d.flat else 'NOSE FIRST', d.fall.g, d.fall.q5))
    print('   ', [(c.name, round(c.N/1e3), round(h/1e3)) for c, h in zip(s.st.cuts, (s.tail.holds, s.ta.holds, s.mid.holds, s.tb.holds, s.ring.holds, s.nose.holds))], {k: round(getattr(s, k).mass, 1) for k in ('tail', 'mid', 'ring', 'nose', 'gu', 'rec')}, 'tanks %.0f %.0f' % (s.ta.dry, s.tb.dry), 'fuel', round(s.ta.capacity), round(s.tb.capacity), 'battery %.0f s, reach %.0f km' % (s.gu.time, s.gu.reach/1e3))


if __name__ == '__main__':
    np.seterr(all='ignore'); show(sounding()); tables(); moves, free = prices()
    for k, v in TABLES.items(): print(f'\n{k}\n{v}')
    print('\nfacts\n'+'\n'.join(f'{k} = {v}' for k, v in FACTS.items()))
    print(f'\nprices\n{moves} moves of one value, {len(free)} that make nothing worse', *free)
