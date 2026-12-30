"""Checks for document 05: attitude, guidance, navigation and communication.

This is evidence for the design, not game code. Nothing in the game should import it.
It reproduces every worked number in the document and runs every validation case
marked "checked" or "fit". Needs numpy and scipy. Runs in about a minute.

Inputs taken from published sources, and the few that are unconfirmed, are at the end of
the file (SIVB, LMA, LMD, IMU). Design inputs chosen by us are commented "chosen".
"""
import math
import time
import numpy as np
import scipy.sparse as sp
from scipy.linalg import expm
from scipy.stats import gamma as gamma_dist
from scipy.optimize import linprog
from scipy.special import ellipj, ellipk

START = time.time()
FT, LB, LBF, NM = 0.3048, 0.45359237, 4.4482216152605, 1852.0
G0, C, KB, AU, SIGMA_S0 = 9.80665, 299792458.0, 1.380649e-23, 149597870700.0, 1361.0
DEG = math.pi / 180.0
MU_E, RE, J2_E, OM_E = 398600.435507e9, 6378136.6, 1.08263e-3, 2 * math.pi / (0.99726968 * 86400)
MU_M, RM, OM_M = 4902.800118e9, 1737.4e3, 2 * math.pi / (27.3217 * 86400)
RESULTS = []                                            # "PASS", "MISS" or "FIT". A fit used the answer to choose an input or a limit.


def outcome(ok, fit):
    RESULTS.append("FIT" if fit else "PASS" if ok else "MISS")
    return RESULTS[-1]


def report(cid, what, computed, published, tol, relative=True, unit="", note="", fit=False):
    err = abs(computed - published) / abs(published) if relative else abs(computed - published)
    ok = outcome(err <= tol, fit)
    e = f"{100 * err:.3g}%" if relative else f"{err:.3g}{unit}"
    t = f"{100 * tol:.3g}%" if relative else f"{tol:.3g}{unit}"
    print(f"{cid:9s} {ok:4s}  {what}: computed {computed:.7g}{unit}, reference {published:.7g}{unit}, "
          f"error {e} (tolerance {t}) {note}")


def bound(cid, what, computed, limit, unit="", note="", fit=False, least=False):
    ok = outcome(computed >= limit if least else computed <= limit, fit)
    print(f"{cid:9s} {ok:4s}  {what}: computed {computed:.4g}{unit}, must be at {'least' if least else 'most'} {limit:.4g}{unit} {note}")


def info(text):
    print("          " + text)


def unit(a):
    return a / math.sqrt(a @ a)


# ---------------------------------------------------------------- GNC-M1 rigid-body rotation
def qmul(a, b):
    return np.array([a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3], a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
                     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1], a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]])


def rot(q):
    w, x, y, z = q
    return np.array([[1-2*(y*y+z*z), 2*(x*y-w*z), 2*(x*z+w*y)], [2*(x*y+w*z), 1-2*(x*x+z*z), 2*(y*z-w*x)],
                     [2*(x*z-w*y), 2*(y*z+w*x), 1-2*(x*x+y*y)]])


def att_step(q, H, h, t, Iinv, torque=None, gamma=0.0):
    """One Runge-Kutta 4 step of (quaternion, inertial angular momentum). Iinv is a function of time.
    gamma is the energy-dissipation coefficient of GNC-M2."""
    def f(q, H, t):
        R = rot(q)
        Hb = R.T @ H
        w = Iinv(t) @ Hb
        wk = w + gamma*np.cross(Hb, w) if gamma else w
        return 0.5 * qmul(q, np.array([0, *wk])), (np.zeros(3) if torque is None else torque(t, R, w))
    a1, b1 = f(q, H, t)
    a2, b2 = f(q + .5*h*a1, H + .5*h*b1, t + .5*h)
    a3, b3 = f(q + .5*h*a2, H + .5*h*b2, t + .5*h)
    a4, b4 = f(q + h*a3, H + h*b3, t + h)
    q = q + h/6*(a1 + 2*a2 + 2*a3 + a4)
    return q / math.sqrt(q @ q), H + h/6*(b1 + 2*b2 + 2*b3 + b4)


def check_rotation():
    print("\nRotation")
    inertia = np.array([1.2e4, 2.5e4, 3.1e4])          # chosen, kg m2
    Iinv = np.diag(1 / inertia)
    w0 = np.array([0.02, 0.30, 0.0])                    # spin close to the intermediate axis, rad/s
    H = inertia * w0
    T2, H2 = (inertia * w0 * w0).sum(), (H * H).sum()
    I1, I2, I3 = inertia
    # H2 < T2*I2: rotation of the momentum vector about axis 1 (Landau and Lifshitz, section 37)
    a1 = math.sqrt((T2*I3 - H2) / (I1*(I3 - I1)))
    a2 = math.sqrt((H2 - T2*I1) / (I2*(I2 - I1)))
    a3 = math.sqrt((H2 - T2*I1) / (I3*(I3 - I1)))
    n = math.sqrt((I2 - I1)*(T2*I3 - H2) / (I1*I2*I3))
    m = (I3 - I2)*(H2 - T2*I1) / ((I2 - I1)*(T2*I3 - H2))
    K = float(ellipk(m))
    s0 = w0[1] / a2                                     # start at the peak of the sn term: phase K
    assert abs(s0 - 1) < 1e-9 and H2 < T2 * I2
    q, t, h, worst = np.array([1., 0, 0, 0]), 0.0, 0.01, 0.0
    # Live step, 10 ms, ten minutes
    for k in range(60000):
        q, H = att_step(q, H, h, t, lambda _: Iinv)
        t += h
        if k % 50 == 49:
            w = Iinv @ (rot(q).T @ H)
            sn, cn, dn, _ = ellipj(n*t + K, m)
            worst = max(worst, np.abs(w - np.array([a1*dn, a2*sn, a3*cn])).max() / 0.3)
    bound("GNC-V1", "tumbling body against elliptic functions, worst rate error / rate, 600 s at 10 ms", worst, 1e-6)
    info(f"near-intermediate spin flips every {2*K/n:.1f} s")
    w = Iinv @ (rot(q).T @ H)
    bound("GNC-V1", "kinetic energy drift over the same run", abs((inertia*w*w).sum()/T2 - 1), 1e-9)

    # Coast tumble: step 0.1 rad / rate, one day at 1 deg/s, against a step four times smaller
    def day(frac):
        ww = np.array([0.3, 1.0, 0.2]) * DEG
        HH, qq, tt = inertia*ww, np.array([1., 0, 0, 0]), 0.0
        hh = frac / math.sqrt(ww @ ww)
        cnt = int(math.ceil(21600 / hh))
        hh = 21600 / cnt
        for _ in range(cnt):
            qq, HH = att_step(qq, HH, hh, tt, lambda _: Iinv)
        return qq, cnt
    qa, na = day(0.1)
    qb, _ = day(0.025)
    ang = 2 * math.degrees(math.acos(min(1, abs(qa @ qb))))
    info(f"Coast tumble at about 1 deg/s, step 0.1 rad: attitude error {4*ang:.3f} deg per day, {4*na} steps per day")

    # jet damping: axisymmetric rocket, linear inertia loss. Closed form w = w0 (I/I0)^((mdot l^2 - c)/c)
    I0, c, mdot, le = 5.0e6, 9000.0, 250.0, 9.0         # chosen: kg m2, kg m2/s, kg/s, m
    def Iv(t):
        return np.diag([1/2.0e5, 1/(I0 - c*t), 1/(I0 - c*t)])
    def jd(t, R, w):
        r = np.array([-le, 0, 0])
        return R @ (-mdot * np.cross(r, np.cross(w, r)))
    q, H, t = np.array([1., 0, 0, 0]), np.array([0, I0*0.05, 0]), 0.0
    for _ in range(10000):
        q, H = att_step(q, H, 0.01, t, Iv, jd)
        t += 0.01
    w = Iv(t) @ (rot(q).T @ H)
    report("GNC-V2", "pitch rate after 100 s of burn with jet damping, start 0.05", w[1], 0.05*((I0-c*t)/I0)**((mdot*le**2-c)/c), 1e-6, unit=" rad/s")


# ---------------------------------------------------------------- GNC-M2 energy dissipation
def check_flat_spin():
    print("\nEnergy dissipation (Likins 1966: Explorer I spun at 11 rev/s, inertia ratio 75, 60 deg cone within one 90 min orbit;"
          "\n          Explorer III: under 10 deg, doubled in about a day, about a week to 60 deg)")
    ratio, spin = 75.0, 11.0
    wp = 2*math.pi*spin/ratio
    info(f"Explorer I precession rate {wp:.3f} rad/s, terminal end-over-end period {2*math.pi/wp:.2f} s")
    info(f"share of the spin energy left in flat spin {100/ratio:.2f}%")
    g = lambda a, b: math.log(math.tan(b*DEG)/math.tan(a*DEG))
    for a in (0.1, 1.0, 5.0):
        info(f"Explorer I quality factor if the first cone was {a} deg: Q = {wp*5400/(2*g(a, 60)):.0f}")
    # the model inside the integrator: does it conserve momentum, lose energy and follow the closed form?
    Ia, It, Q = 1.0, 6.0, 30.0
    Iinv = np.diag([1/Ia, 1/It, 1/It])
    th, H0 = 5*DEG, 3.0
    gamma = 1/(2*Q*H0*It*(1/Ia - 1/It))
    q, H, t = np.array([math.cos(th/2), 0, 0, math.sin(th/2)]), np.array([H0, 0, 0.]), 0.0
    while t < 300:
        q, H = att_step(q, H, 0.03, t, lambda _: Iinv, gamma=gamma)
        t += 0.03
    cone = math.acos((rot(q).T @ H)[0]/H0)
    report("GNC-V3a", "cone angle after 300 s with dissipation in the integrator", cone/DEG, math.atan(math.tan(th)*math.exp(H0/It*t/(2*Q)))/DEG, 1e-4, unit=" deg")
    info(f"Explorer III quality factor from a doubling in one day, with Explorer I's spin and inertia ratio: {wp*86400/(2*g(10, 20)):.0f}")
    info(f"time to 60 deg if its first cone was 5 deg instead of 10: {g(5, 60)/g(5, 10):.1f} d")
    days = g(10, 60)/g(10, 20)
    report("GNC-V3b", "Explorer III days from 10 to 60 deg, dissipation fitted to the first doubling only", days, 7.0, 0.5, unit=" d")


# ---------------------------------------------------------------- GNC-M4 disturbances
def check_gravity_gradient():
    print("\nGravity gradient")
    # local frame: x forward, y = -orbit normal, z down. stable pitch if Ix > Iz, so point the long axis down
    inertia = np.diag([1.0e5, 9.0e4, 2.0e4])            # chosen, kg m2
    Iinv = np.linalg.inv(inertia)
    a = 6778e3
    n = math.sqrt(MU_E/a**3)
    th0 = 1.0*DEG
    # orbit in the x-z inertial plane; body pitch angle about y
    def torque(t, R, w):
        rhat = np.array([math.sin(n*t), 0, -math.cos(n*t)])
        rb = R.T @ rhat
        return R @ (3*n*n*np.cross(rb, inertia @ rb))
    q, H = np.array([math.cos(th0/2), 0, math.sin(th0/2), 0]), None
    w = np.array([0, -n, 0.])
    H = rot(q) @ (inertia @ w)
    h, t, cross = 5.0, 0.0, []
    prev = th0
    while len(cross) < 5:
        q, H = att_step(q, H, h, t, lambda _: Iinv, torque)
        t += h
        R = rot(q)
        down = np.array([-math.sin(n*t), 0, math.cos(n*t)])
        zb = R[:, 2]
        fwd = np.array([math.cos(n*t), 0, math.sin(n*t)])
        ang = math.atan2(zb @ fwd, zb @ down)
        if prev*ang < 0:
            cross.append(t - h*ang/(ang - prev))
        prev = ang
    per = (cross[4] - cross[0])/2
    report("GNC-V4", "gravity-gradient pitch libration period", per, 2*math.pi/(n*math.sqrt(3*(1.0e5-2.0e4)/9.0e4)), 1e-3, unit=" s")


# ---------------------------------------------------------------- GNC-M5 on-off jet law and its limit cycle
def pulse_isp(isp, ton):
    return isp*(1 - 0.4*math.exp(-ton/0.05))            # PRP-M16


def pulse_map(I, F, L, ton, db, isp, tau, x, T, lag=0.0):
    """Deadband limit cycle followed pulse by pulse, as Coast does. The pulse acts `lag` after the edge is crossed.
    Returns propellant rate in kg/s."""
    acc, a, th = F*L/I, tau/I, -db
    w, t, log = acc*ton*x, 0.0, []
    while t < T:
        best, out = None, 1 if th > 0 else -1
        if abs(th) > db and out*a > 0:
            u = max(0.0, -w/a)                          # pushed out again before it is back inside the band
            if out*(th + w*u + .5*a*u*u) > db:
                best = (u, th + w*u + .5*a*u*u, out)
        for edge, s in ((db, 1), (-db, -1)) if best is None else ():
            A, B, Cc = .5*a, w, th - edge
            if abs(A) < 1e-30:
                roots = [-Cc/B]
            else:
                D = B*B - 4*A*Cc
                roots = [(-B+math.sqrt(D))/(2*A), (-B-math.sqrt(D))/(2*A)] if D >= 0 else []
            for r in roots:
                if r > 1e-9 and s*(w+a*r) > 0 and (best is None or r < best[0]):
                    best = (r, edge, s)
        if best is None:
            break                                       # at rest with no disturbance: nothing more happens
        r, th, s = best
        t += r + lag
        w += a*r
        th += w*lag + .5*a*lag*lag
        w += a*lag
        on = max(ton, s*w/acc)
        w -= s*on*acc
        log.append((t, on))
    return jet_rate(log, F, isp, ton)


def jet_rate(log, F, isp, ton):
    """Mean propellant rate between the first and the last pulse of a list of (time, on-time)."""
    return sum(on for _, on in log[1:])*F/(pulse_isp(isp, ton)*G0)/(log[-1][0] - log[0][0])


def live_law(I, F, L, ton, db, tau, th, w, T, wn=2.0, z=.7, wdb=0.3*DEG, wmax=20*DEG, h=0.01, delay=2):
    """The on-off law of GNC-M5 on one axis, run at 100 Hz with two ticks of delay. A pulse acts as an impulse at its center.
    Ticks at which the law can't act (inside the band, nothing pending) are crossed in one exact jump.
    Returns (time, on-time) of every pulse, and the last angle and rate."""
    acc, a = F*L/I, tau/I
    wdb = max(wdb, 2*acc*ton)
    due, pend, log, free, k, end = [], 0.0, [], 0.0, 0, int(round(T/h))
    while k < end:
        if not due and abs(th) < db and abs(w) < wdb:
            wait = (wdb - abs(w))/max(abs(a), 1e-30)
            for edge in (db, -db):
                A, B, Cc = .5*a, w, th - edge
                D = B*B - 4*A*Cc
                roots = [-Cc/B] if A == 0 and B else [(-B+q*math.sqrt(D))/(2*A) for q in (1, -1)] if A and D >= 0 else []
                wait = min([wait] + [r for r in roots if r > 0])
            n = min(int(wait/h) - 1, end - k)
            if n > 1:
                th, w, k = th + w*n*h + .5*a*(n*h)**2, w + a*n*h, k + n
                continue
        t = k*h
        wk, s = w + pend, 1.0 if th > 0 else -1.0       # rate including pulses already commanded
        e = abs(th) - db
        far = e - .1*db                                 # within a tenth of the band past the edge, stopping is enough
        vt = min(wn/(2*z)*far, math.sqrt(acc*far), wmax) if far > 0 else 0.0
        need = 0.0
        if e > 0 and s*wk > -.5*vt:
            need = -s*(s*wk + vt)                       # drive back toward the band
        elif abs(wk) > max(wdb, vt):
            need = -math.copysign(abs(wk) - max(wdb, vt), wk)
        if need:
            on = max(ton, abs(need)/acc)
            d = math.copysign(on*acc, need)
            start = max(t + delay*h, free)
            free = start + on
            due.append((start + .5*on, d))
            pend += d
            log.append((t, on))
        t1, t0 = t + h, t
        while due and due[0][0] < t1:
            c, d = due.pop(0)
            u = c - t0
            th, w, t0 = th + w*u + .5*a*u*u, w + a*u + d, c
            pend -= d
        u = t1 - t0
        th, w, k = th + w*u + .5*a*u*u, w + a*u, k + 1
    return log, th, w


def check_limit_cycle():
    print("\nThruster attitude hold")
    p = dict(I=4.0e4, F=2*445.0, L=1.7, ton=0.014, db=0.5*DEG)              # chosen, lunar-module class jets
    isp, dw = 280.0, p['F']*p['L']*p['ton']/p['I']
    ip, J = pulse_isp(isp, p['ton']), p['F']*p['ton']
    info(f"rate change per pulse {dw/DEG:.4f} deg/s, one-sided above {p['I']*dw*dw/(4*p['db']):.2f} N m, specific impulse of a 14 ms pulse {ip:.1f} s")
    lag = 0.005 + 0.02 + p['ton']/2                     # half a tick to notice, two ticks of delay, half a pulse
    report("GNC-V5a", "hold with no disturbance, arrival at half a pulse", 86400*pulse_map(**p, isp=isp, tau=0.0, x=.5, T=2e5), 86400*J*dw*.25/(p['db']*ip*G0), 5e-3, unit=" kg/day")
    report("GNC-V5b", "hold against 0.5 N m", 86400*pulse_map(**p, isp=isp, tau=0.5, x=.5, T=2e5, lag=lag), 86400*0.5/(p['L']*ip*G0), 5e-3, unit=" kg/day")
    for cid, tau, x in (("GNC-V5c", 0.0, .5), ("GNC-V5d", 0.5, .5)):
        log, _, _ = live_law(**p, tau=tau, th=-p['db'], w=dw*x, T=864000)
        report(cid, f"propellant rate over 10 days, 100 Hz law against the Coast pulse map, {tau} N m", 86400*jet_rate(log, p['F'], isp, p['ton']),
               86400*pulse_map(**p, isp=isp, tau=tau, x=x, T=864000, lag=lag), 1e-3, unit=" kg/day")
    worst, line = 0.0, []
    for tau in (.02, .1, .2, .3, .32, .35, 1., 3.):
        log, _, _ = live_law(**p, tau=tau, th=-p['db'], w=dw*.5, T=864000)
        a, b = jet_rate(log, p['F'], isp, p['ton']), pulse_map(**p, isp=isp, tau=tau, x=.5, T=864000, lag=lag)
        worst = max(worst, abs(a/b - 1))
        line.append(f"{tau} N m {86400*b:.1f} ({100*(a/b - 1):+.3f}%)")
    info("kg/day in Coast, and Live's difference: " + ", ".join(line))
    bound("GNC-V5e", "worst difference over eight disturbances, 10 days each", 100*worst, 0.1, "%")
    for th0, w0 in ((5, 0), (5, 3), (20, -1)):
        log, th, w = live_law(**p, tau=.02, th=th0*DEG, w=w0*DEG, T=90000)
        late = [q for q in log if q[0] > 3600]
        info(f"from {th0} deg off at {w0} deg/s: {sum(on for t, on in log if t <= 3600):.1f} s of jet time in the first hour, then {86400*jet_rate(late, p['F'], isp, p['ton']):.1f} kg/day against 0.02 N m")


# ---------------------------------------------------------------- GNC-M6 stability margins
VEH = dict(M=4.0e5, I=4.6e7, T=6.6e6, lg=17., Tax=7.0e6, Mal=1.6e7, ms=1.5e4, ls=6., ws=2*math.pi*.55, zs=.015,
           wb=2*math.pi*2.6, zb=.004, Mb=1.6e5, slope=.045, wa=2*math.pi*4., za=.7, wf=2*math.pi*1.5, zf=.7, Kp=1.1, Kd=.9)  # chosen


def plant(v):
    A, B = np.zeros((8, 8)), np.zeros(8)
    k, c, ga = v['ms']*v['ws']**2, 2*v['zs']*v['ws']*v['ms'], v['Tax']/(v['M']+v['ms'])
    thdd, ay = np.zeros(8), np.zeros(8)
    thdd[0], thdd[4], thdd[5], thdd[6] = v['Mal']/v['I'], (v['ls']*k+v['ms']*ga)/v['I'], v['ls']*c/v['I'], v['T']*v['lg']/v['I']
    ay[4], ay[5], ay[6] = k/v['M'], c/v['M'], -v['T']/v['M']
    A[0, 1] = A[2, 3] = A[4, 5] = A[6, 7] = 1
    A[1] = thdd
    A[3, 2], A[3, 3], A[3, 6] = -v['wb']**2, -2*v['zb']*v['wb'], -v['T']/v['Mb']
    A[5] = -(ay + v['ls']*thdd)
    A[5, 4] -= v['ws']**2
    A[5, 5] -= 2*v['zs']*v['ws']
    A[7, 6], A[7, 7], B[7] = -v['wa']**2, -2*v['za']*v['wa'], v['wa']**2
    Ct, Cr = np.zeros(8), np.zeros(8)
    Ct[0], Ct[2], Cr[1], Cr[3] = 1, v['slope'], 1, v['slope']
    return A, B, v['Kp']*Ct + v['Kd']*Cr


def loop(v, w, delay):
    A, B, Y = plant(v)
    s = 1j*w
    f = v['wf']**2/(s*s + 2*v['zf']*v['wf']*s + v['wf']**2)
    return (Y @ np.linalg.solve(s*np.eye(8) - A, B)) * f * np.exp(-s*delay)


def bisect(fun, a, b, n=40):
    fa = fun(a)
    for _ in range(n):
        m = .5*(a+b)
        fm = fun(m)
        if (fm > 0) == (fa > 0):
            a, fa = m, fm
        else:
            b = m
    return .5*(a+b)


def spectral_radius(v, k, h=0.01, nd=2):
    """Largest eigenvalue of the sampled closed loop: 100 Hz controller, filter, two samples of delay."""
    A, B, Y = plant(v)
    E = expm(np.block([[A, B[:, None]], [np.zeros((1, 9))]])*h)
    Af = np.array([[0, 1], [-v['wf']**2, -2*v['zf']*v['wf']]])
    Ef = expm(np.block([[Af, np.array([[0], [v['wf']**2]])], [np.zeros((1, 3))]])*h)
    n = 10 + nd
    M = np.zeros((n, n))
    M[:8, :8], M[:8, n-1] = E[:8, :8], E[:8, 8]
    M[8:10, 8:10], M[8:10, :8] = Ef[:2, :2], np.outer(Ef[:2, 2], -k*Y)
    M[10, 8] = 1
    for i in range(1, nd):
        M[10+i, 9+i] = 1
    return max(abs(np.linalg.eigvals(M)))


def panel(v, delay=0.03, near=True):
    """Every margin of the loop: gain rise, gain cut, phase at each gain crossing, and the Nyquist verdict."""
    f = np.geomspace(.02, 12, 400)
    if near:                                            # nine points across each lightly damped mode
        f = np.unique(np.concatenate([f] + [w/(2*math.pi)*(1 + z*np.arange(-4, 5)) for w, z in ((v['ws'], v['zs']), (v['wb'], v['zb']))]))
    at = lambda q: loop(v, 2*math.pi*q, delay)
    l0, l = at(0.0), np.array([at(x) for x in f])
    up, down, pm = [], [], []
    if l0.real < -1:
        down.append((20*math.log10(-l0.real), 0.0))     # static: an aerodynamically unstable rocket needs at least this gain
    for i in range(len(f)-1):
        if l[i].imag*l[i+1].imag < 0 and l[i].real + l[i+1].real < 0:
            x = bisect(lambda q: at(q).imag, f[i], f[i+1])
            g = 20*math.log10(abs(at(x)))
            (down if g > 0 else up).append((abs(g), x))
        if (abs(l[i])-1)*(abs(l[i+1])-1) < 0:
            x = bisect(lambda q: abs(at(q))-1, f[i], f[i+1])
            pm.append((180-abs(math.degrees(np.angle(at(x)))), x))
    turn = np.unwrap(np.angle(1 + np.concatenate([[l0], l])))
    unstable = int((np.linalg.eigvals(plant(v)[0]).real > 1e-9).sum())
    stable = round((turn[-1]-turn[0])/math.pi) == unstable
    i = np.argmax(np.where(f > 1.8, abs(l), 0))
    return dict(up=min(up), down=min(down), pm=sorted(pm), stable=stable, unstable=unstable, peak=(20*math.log10(abs(l[i])), f[i]), n=len(f))


def check_margins():
    print("\nStability margins (invented medium launcher near maximum dynamic pressure)")
    s = VEH['I']/(VEH['T']*VEH['lg'])                   # delta_c = -s (wn^2 phi + 2 zeta wn w)
    wn = math.sqrt(VEH['Kp']/s)
    info(f"gains correspond to a bandwidth of {wn:.2f} rad/s and damping {VEH['Kd']/(2*s*wn):.2f}")
    p, coarse = panel(VEH), panel(VEH, near=False)
    q = np.linspace(2.4, 2.8, 20001)
    true = max(20*math.log10(abs(loop(VEH, 2*math.pi*x, .03))) for x in q[::10])
    info(f"{p['unstable']} unstable open-loop pole, Nyquist verdict stable: {p['stable']}, {p['n']} frequencies")
    info(f"gain may rise {p['up'][0]:.2f} dB (at {p['up'][1]:.2f} Hz) and fall {p['down'][0]:.2f} dB (at {p['down'][1]:.2f} Hz)")
    info("phase margins " + ", ".join(f"{a:.1f} deg at {b:.2f} Hz" for a, b in p['pm']))
    info(f"bending peak {p['peak'][0]:.1f} dB at {p['peak'][1]:.2f} Hz, true {true:.1f} dB; without the points near the modes it reads {coarse['peak'][0]:.1f} dB")
    hi = 20*math.log10(bisect(lambda k: spectral_radius(VEH, k)-1, 1.0, 6.0))
    lo = -20*math.log10(bisect(lambda k: spectral_radius(VEH, k)-1, .02, 1.0))
    report("GNC-V6a", "gain rise at which the sampled loop goes unstable", hi, p['up'][0], 0.3, relative=False, unit=" dB")
    report("GNC-V6b", "gain cut at which the sampled loop goes unstable", lo, p['down'][0], 0.3, relative=False, unit=" dB")
    gains = np.geomspace(.05, 6, 40)
    wrong = 0
    for k in gains:
        v = dict(VEH, Kp=VEH['Kp']*k, Kd=VEH['Kd']*k)
        f = np.concatenate([[0.0], np.geomspace(.02, 12, 400)])
        turn = np.unwrap(np.angle(1 + np.array([loop(v, 2*math.pi*x, .03) for x in f])))
        wrong += (round((turn[-1]-turn[0])/math.pi) == 1) != (spectral_radius(VEH, k) < 1)
    bound("GNC-V6c", "gains out of 40 where the Nyquist verdict disagrees with the sampled loop", wrong, 0)


# ---------------------------------------------------------------- GNC-M3 wheels and gyros
def check_momentum_devices():
    print("\nMomentum storage and torque-equilibrium attitude (Space Station Phase 1 design, Wie and others 1988)")
    n, I1, I3, w2 = 0.0011, 50.28e6, 58.57e6, 4.0         # rad/s, slug ft2, mean aerodynamic pitch torque in ft lb
    tea = .5*math.asin(2*w2/(3*n*n*(I3 - I1)))/DEG
    report("GNC-V18", "pitch attitude where gravity gradient cancels mean drag torque", tea, 7.5, 0.05, unit=" deg")
    x = np.linspace(0, 2*math.pi, 2001)
    h = -(2*np.cos(x) + .25*np.cos(2*x))/n*1.3558179     # integral of 2 sin(nt) + 0.5 sin(2nt)
    info(f"held there, the orbital torque still swings {h.max()-h.min():.0f} N m s through the gyros each orbit; "
         f"held at zero pitch, drag adds {w2*1.3558179*2*math.pi/n:.0f} N m s per orbit")
    info(f"Station: four gyros of 4760 N m s store up to {4*4760} N m s")
    b = math.atan(math.sqrt(2))
    info(f"pyramid of four single-gimbal gyros at {b/DEG:.2f} deg: envelope {2+2*math.cos(b):.3f} h along x, {4*math.sin(b):.3f} h along z")


# ---------------------------------------------------------------- GNC-M9 powered explicit guidance
def grav(r, mu, j2=0.0, re=1.0):
    r2 = r @ r
    k = -mu/(r2*math.sqrt(r2))
    if j2 == 0.0:
        return k*r
    z2, f = r[2]*r[2]/r2, 1.5*j2*re*re/r2
    return k*np.array([r[0]*(1+f*(1-5*z2)), r[1]*(1+f*(1-5*z2)), r[2]*(1+f*(3-5*z2))])


def rk4(r, v, h, acc):
    k1 = acc(r, 0.0)
    k2 = acc(r + .5*h*v, .5*h)
    k3 = acc(r + .5*h*v + .25*h*h*k1, .5*h)
    k4 = acc(r + h*v + .5*h*h*k2, h)
    return r + h*v + h*h/6*(k1+k2+k3), v + h/6*(k1+2*k2+2*k3+k4)


def coast(r, v, t, body, n=8):
    for _ in range(n):
        r, v = rk4(r, v, t/n, lambda x, s: grav(x, *body))
    return r, v


class Peg:
    """Powered explicit guidance, one constant-thrust stage. Symbols as in the document."""
    def __init__(self, tgt, body, r, v):
        self.t, self.body, self.iy = tgt, body, tgt['iy']
        ih, ru = -self.iy, unit(r - (r @ self.iy)*self.iy)
        a = tgt['lead']
        self.rd = tgt['r']*(math.cos(a)*ru + math.sin(a)*np.cross(ih, ru))
        self.vgo = tgt['v']*unit(np.cross(ih, self.rd)) - v
        self.rbias, self.rgrav, self.tgo = np.zeros(3), None, None

    def step(self, r, v, m, F, ve, iters):
        for _ in range(iters):
            tau = ve*m/F
            L = math.sqrt(self.vgo @ self.vgo)
            tb = tau*(1 - math.exp(-L/ve))
            J = tau*L - ve*tb
            S = tb*L - J
            Q = S*tau - .5*ve*tb*tb
            P = Q*tau - ve*tb**3/6
            H = J*tb - Q
            lam = self.vgo/L
            if self.rgrav is None:
                self.rgrav = .5*tb*tb*grav(r, self.body[0])
            else:
                self.rgrav = self.rgrav*(tb/self.tgo)**2
            self.tgo = tb
            rgo = self.rd - (r + v*tb + self.rgrav) + self.rbias
            iz = unit(np.cross(self.rd, self.iy))
            rxy = rgo - (iz @ rgo)*iz
            rgo = rxy + (S - lam @ rxy)/(lam @ iz)*iz
            ld = (rgo - S*lam)/(Q - S*J/L)
            mag, lim = math.sqrt(ld @ ld), L/J          # turn limit: 45 deg about the mean direction
            clipped = mag > lim
            if clipped:
                ld, mag = ld*(lim/mag), lim
            iF = unit(lam - ld*J/L)
            phi = math.acos(max(-1.0, min(1.0, iF @ lam)))
            pd = -phi*L/J
            u = ld/mag if mag > 1e-12 else np.zeros(3)
            vth = (L - .5*L*phi*phi - J*phi*pd - .5*H*pd*pd)*lam - (L*phi + J*pd)*u
            rth = (S - .5*S*phi*phi - Q*phi*pd - .5*P*pd*pd)*lam - (S*phi + Q*pd)*u
            vbias = self.vgo - vth
            self.rbias = np.zeros(3) if clipped else rgo - rth
            rc, vc = r - .1*rth - vth*tb/30, v + 1.2*rth/tb - .1*vth
            r2, v2 = coast(rc, vc, tb, self.body)
            self.rgrav = r2 - rc - vc*tb
            rp = r + v*tb + self.rgrav + rth
            rp = rp - (rp @ self.iy)*self.iy
            self.rd = self.t['r']*unit(rp)
            ix = unit(self.rd)
            iz = np.cross(ix, self.iy)
            vd = self.t['v']*(ix*math.sin(self.t['fpa']) + iz*math.cos(self.t['fpa']))
            self.vgo = vd - v - (v2 - vc) + vbias
        self.lam, self.ld, self.K = lam, ld, J/L

    def direction(self, t):
        return unit(self.lam + self.ld*(t - self.K))


def thrust_integrals(phases):
    """L, J, S, Q, P, H over several burn phases. A phase is ('F', exhaust speed, tau, time) or ('a', acceleration, None, time)."""
    L = J = S = Q = P = H = T = 0.0
    for kind, ve, tau, tb in phases:
        if kind == 'F':
            l = -ve*math.log(1 - tb/tau)
            j = tau*l - ve*tb
            s = tb*l - j
            q = tau*s - .5*ve*tb*tb
            p = tau*q - ve*tb**3/6
        else:
            l, j = ve*tb, .5*ve*tb*tb
            s, q, p = j, ve*tb**3/6, ve*tb**4/12
        h = tb*j - q
        P += H*tb + p + 2*T*q + T*T*s                   # uses the totals before this phase
        Q += J*tb + q + T*s
        S += L*tb + s
        H += h + 2*T*j + T*T*l
        J += j + T*l
        L += l
        T += tb
    return L, J, S, Q, P, H


def check_integrals():
    print("\nThrust integrals over three phases against quadrature")
    ph = [('F', 3000., 250., 60.), ('F', 4200., 500., 200.), ('a', 25., None, 40.)]     # chosen
    n = 60000
    t = (np.arange(n) + .5)*300/n
    dt = 300/n
    a = np.where(t < 60, 3000/(250-t), np.where(t < 260, 4200/(500-(t-60)), 25.))
    L, J, H = np.cumsum(a)*dt, np.cumsum(a*t)*dt, np.cumsum(a*t*t)*dt
    half = lambda x, y: (x - .5*y*dt).sum()*dt
    ref = (L[-1], J[-1], half(L, a), half(J, a*t), half(H, a*t*t), H[-1])
    err = max(abs(x/y - 1) for x, y in zip(thrust_integrals(ph), ref))
    bound("GNC-V7a", "worst relative error of L, J, S, Q, P, H", err, 1e-6)


def fly_peg(r, v, m, F, isp, tgt, body, Fact=None, cycle=2.0, h=0.1, hold=10.0, u=None, rate=None, iters=12):
    """Closed loop. The guidance believes thrust F; the engine delivers Fact, and guidance corrects from sensed acceleration."""
    Fa, ve = Fact or F, isp*G0
    g = Peg(tgt, body, r, v)
    g.step(r, v, m, F, ve, iters)
    t, tg, k, n, dv, total = 0.0, 0.0, 0, int(round(cycle/h)), np.zeros(3), 0.0
    if u is None:
        u = g.direction(0)
    while t < 1000:
        if k % n == 0 and k > 0:
            F = math.sqrt(dv @ dv)/cycle*m if Fact else F      # thrust estimate from sensed velocity change
            g.vgo = g.vgo - dv
            dv = np.zeros(3)
            if g.tgo - (t - tg) > hold:
                g.step(r, v, m, F, ve, 1)
                tg = t
        c = g.direction(t - tg)
        if rate:
            co = max(-1.0, min(1.0, u @ c))
            if math.acos(co) > rate*h:
                u = math.cos(rate*h)*u + math.sin(rate*h)*unit(c - co*u)
            else:
                u = c
        else:
            u = c
        rem, a = (g.vgo - dv) @ u, Fa/m
        last = rem <= a*h
        hh = max(rem/a, 0.0) if last else h
        md = Fa/ve
        r, v = rk4(r, v, hh, lambda x, s: Fa/(m - md*s)*u + grav(x, *body))
        d = ve*math.log(m/(m - md*hh))
        dv, total, m, t, k = dv + d*u, total + d, m - md*hh, t + hh, k + 1
        if last:
            break
    return t, r, v, m, total


def local(lat, lon, head):
    up = np.array([math.cos(lat)*math.cos(lon), math.cos(lat)*math.sin(lon), math.sin(lat)])
    e = np.array([-math.sin(lon), math.cos(lon), 0.0])
    return up, math.cos(head)*np.cross(up, e) + math.sin(head)*e


def check_peg():
    print("\nPowered explicit guidance: Apollo 11 S-IVB first burn (states from SP-4029)")
    body = (MU_E, J2_E, RE)
    b = RE*(1 - 1/298.257)
    ell = lambda la: RE*b/math.sqrt((b*math.cos(la))**2 + (RE*math.sin(la))**2)
    la, V, g = 31.7152*DEG, 22699.6*FT, 0.611*DEG
    up, d = local(la, 0.0, 82.426*DEG)
    r, v = (ell(la) + 101.175*NM)*up, V*(math.sin(g)*up + math.cos(g)*d)
    r, v = coast(r, v, 552.20 - 549.00, body)           # ignition = cut-off time minus burn duration
    la2 = 32.4865*DEG
    up2, d2 = local(la2, (64.1467 - 53.4588)*DEG + OM_E*(699.33 - 549.0), 88.414*DEG)
    tgt = dict(r=ell(la2) + 103.202*NM, v=25561.6*FT, fpa=0.011*DEG, iy=-np.cross(up2, d2), lead=0.18)
    s = SIVB
    t, rf, vf, m, dv = fly_peg(r, v, s['m0'], s['F'], s['isp'], tgt, body)
    report("GNC-V7b", "S-IVB burn time to the flown orbit", t, 147.13, 0.02, unit=" s")
    bound("GNC-V7c", "radius miss at cut-off", abs(math.sqrt(rf @ rf) - tgt['r']), 10.0, " m")
    bound("GNC-V7c", "speed miss at cut-off", abs(math.sqrt(vf @ vf) - tgt['v']), 0.1, " m/s")
    info(f"velocity change spent {dv:.1f} m/s, mass at cut-off {m/LB:.0f} lb, plane miss {rf @ tgt['iy']:.1f} m")
    t3, r3, v3, m3, dv3 = fly_peg(r, v, s['m0'], s['F'], s['isp'], tgt, body, Fact=.95*s['F'])
    info(f"same burn with the engine 5% weak: {t3:.1f} s, radius miss {math.sqrt(r3@r3)-tgt['r']:.1f} m, speed miss {math.sqrt(v3@v3)-tgt['v']:.2f} m/s")


def check_lm_ascent():
    print("\nPowered explicit guidance: Apollo 11 lunar module ascent")
    s = LMA
    body = (MU_M, 0.0, 1.0)
    up, d = np.array([1.0, 0, 0]), np.array([0, 1.0, 0])
    r, v = RM*up, -OM_M*RM*d                            # the flight goes west, against the Moon's rotation
    m, t, md = s['m0'], 0.0, s['F']/(s['isp']*G0)
    while t < 10.0 - 1e-9:                              # vertical rise
        r, v = rk4(r, v, 0.1, lambda x, q: s['F']/(m - md*q)*up + grav(x, MU_M))
        m, t = m - md*.1, t + .1
    vert = m
    vh, vr = s['vh'], s['vr']
    tgt = dict(r=RM + s['h'], v=math.hypot(vh, vr), fpa=math.atan2(vr, vh), iy=np.array([0, 0, -1.0]), lead=0.18)
    t2, rf, vf, mf, dv = fly_peg(r, v, m, s['F'], s['isp'], tgt, body, u=up, rate=5*DEG, iters=20)
    dv += s['isp']*G0*math.log(s['m0']/vert)
    report("GNC-V8a", "burn time from lift-off to insertion", t + t2, s['tb'], 0.02, unit=" s")
    report("GNC-V8b", "velocity change", dv, s['dv'], 0.01, unit=" m/s")
    report("GNC-V8c", "mass at insertion", mf, s['mf'], 0.02, unit=" kg")
    info(f"insertion misses: radius {math.sqrt(rf@rf)-tgt['r']:.2f} m, speed {math.sqrt(vf@vf)-tgt['v']:.3f} m/s")


# ---------------------------------------------------------------- GNC-M10 Apollo descent guidance
def tgo_cubic(dr, v, vT, aT, jT, T):
    for _ in range(8):
        f = ((jT*T + 6*aT)*T + 18*vT + 6*v)*T + 24*dr
        T -= f/((3*jT*T + 12*aT)*T + 18*vT + 6*v)
    return T


def quartic(r, v, g, T, lead):
    p = (T + lead)/T
    return ((3*p*p - 2*p)*12/T/T*(g['r'] - r) + (4*p*p - 3*p)*6/T*g['v'] + (2*p*p - p)*6/T*v + (6*p*p - 6*p + 1)*g['a'])


def descent(range0, m0, Fmax, isp, brk, app, h0, v0, hd0, tail=60.0, rated=46706.0, idle_time=26.0):
    """Planar powered descent flown closed loop, 0.1 s dynamics, 2 s guidance (1 s in the final phase)."""
    ve, h, lead = isp*G0, 0.1, 2.2
    ang = -range0/RM
    r = (RM + h0)*np.array([math.cos(ang), math.sin(ang)])
    up = unit(r)
    v = v0*np.array([-up[1], up[0]]) + hd0*up
    m, t, dv, phase, T, k = m0, 0.0, 0.0, 63, -580.0, 0
    F = Fcmd = 0.1*rated
    u = ucmd = -unit(v)
    rec, ev, tab = None, {}, []
    while t < 1200:
        th = -OM_M*t
        cu = np.array([math.cos(th), math.sin(th)])
        cd = np.array([-cu[1], cu[0]])
        rel, vr = r - RM*cu, v + OM_M*np.array([-r[1], r[0]])
        rg, vg = np.array([rel @ cu, rel @ cd]), np.array([vr @ cu, vr @ cd])
        rm = math.sqrt(r @ r)
        alt, hdot, vi = rm - RM, vr @ r/rm, math.sqrt(v @ v)
        gl = -MU_M*r/rm**3
        gg = np.array([gl @ cu, gl @ cd])
        row = (t, alt, hdot, vi, dv, m)
        if k % 10 == 0:
            tab.append(row)
        if phase in (63, 64) and k % 20 == 0:
            g = brk if phase == 63 else app
            T = tgo_cubic(g['r'][1] - rg[1], vg[1], g['v'][1], g['a'][1], g['jz'], T)
            if phase == 63 and T >= -tail:
                phase, ev['high'], g = 64, row, app
                T = tgo_cubic(g['r'][1] - rg[1], vg[1], g['v'][1], g['a'][1], g['jz'], -150.0)
            if phase == 64 and (alt <= 150*FT or T > -6):
                phase, ev['vertical'] = 66, row
            else:
                a = quartic(rg, vg, g, T, lead) - gg
                am = math.sqrt(a @ a)
                ucmd, want = (a[0]*cu + a[1]*cd)/am, m*am
                if t < idle_time:
                    Fcmd = 0.1*rated
                elif phase == 63 and rec is None:
                    if want < .57*rated and t > 60:
                        rec, ev['recovery'], Fcmd = t, row, want
                    else:
                        Fcmd = Fmax
                elif phase == 63:
                    Fcmd = want if want < .65*rated else Fmax
                else:
                    Fcmd = max(.11*rated, min(.65*rated, want))
        if phase == 66 and k % 10 == 0:
            az = (-3*FT - hdot)/1.5 + MU_M/RM**2
            ax = max(-.364*az, min(.364*az, -vg[1]/5.0))
            am = math.hypot(az, ax)
            ucmd, Fcmd = (az*cu + ax*cd)/am, max(.11*rated, min(.65*rated, m*am))
        if alt <= 512*FT and 'low' not in ev:
            ev['low'] = row
        if alt <= 12*FT:
            ev['touch'] = row
            break
        c = max(-1.0, min(1.0, u @ ucmd))
        lim = 10*DEG*h
        u = math.cos(lim)*u + math.sin(lim)*unit(ucmd - c*u) if math.acos(c) > lim else ucmd
        F += max(-4e4*h, min(4e4*h, Fcmd - F))
        md = F/ve
        r, v = rk4(r, v, h, lambda x, s: F/(m - md*s)*u + grav(x, MU_M))
        dv, m, t, k = dv + ve*math.log(m/(m - md*h)), m - md*h, t + h, k + 1
    return ev, tab


def synth(r1, v1, a1, jz, tail):
    """Braking target placed `tail` seconds beyond the wanted hand-over state."""
    j = np.array([0.0, jz])
    return dict(r=r1 + v1*tail + a1*tail**2/2 + j*tail**3/6, v=v1 + a1*tail + j*tail**2/2, a=a1 + j*tail, jz=jz)


def check_descent():
    print("\nApollo 11 powered descent, flown closed loop with P63, P64 and P66 laws")
    s = LMD
    a1 = .57*46706/s['m_high']                          # Klumpp: 57% thrust, 60 deg from vertical at the hand-over
    acc = np.array([a1*math.cos(60*DEG) - MU_M/RM**2, -a1*math.sin(60*DEG)])
    app = dict(r=np.array([30., -11.]), v=np.array([-1., 0.]), a=np.array([-.02, -.25]), jz=0.0)   # last two fitted to the plan's approach

    def fly(jz, F=s['F'], isp=s['isp']):
        brk = synth(np.array([2200., -7500.]), np.array([-44., 129.]), acc, jz, 60.0)
        go = lambda R: descent(R, s['m0'], F, isp, brk, app, 48814*FT, 5560*FT, -4*FT)
        lead = lambda R: (lambda e: e['high'][0] - e['recovery'][0] if 'recovery' in e else 0.0)(go(R)[0]) - s['lead']
        R0 = bisect(lead, 478e3, 500e3, 9)              # ignition point: throttle recovery a set time before high gate
        return (R0, brk) + go(R0)
    at = lambda tab, T: min(tab, key=lambda q: abs(q[0]-T))
    for jz in (0.0, -.01):
        _, _, ev, tab = fly(jz)
        info(f"with a braking jerk of {jz}: altitude at 4:18 {at(tab, 258)[1]/FT:.0f} ft, speed {at(tab, 258)[3]/FT:.0f} ft/s, recovery {ev['recovery'][0]:.0f} s, "
             f"high gate {ev['high'][0]:.0f} s, low gate {ev['low'][0]:.0f} s, touchdown {ev['touch'][0]:.0f} s")
    _, _, ev, tab = fly(s['jz'], 9841*LBF, 304.0)
    info(f"with Apollo 10's measured descent engine, 9841 lbf ({9841/105:.1f}% of rated) and 304.0 s: speed at 4:18 {at(tab, 258)[3]/FT:.0f} ft/s, altitude {at(tab, 258)[1]/FT:.0f} ft, "
         f"recovery {ev['recovery'][0]:.0f} s at {ev['recovery'][3]/FT:.0f} ft/s, high gate {ev['high'][0]:.0f} s")
    R0, brk, ev, tab = fly(s['jz'])
    info(f"ignition {R0/1e3:.0f} km up-range; braking target r {brk['r'].round(0)}, v {brk['v'].round(1)}, a {brk['a'].round(3)}")
    for k, (t, a, hd, vi, dv, m) in ev.items():
        info(f"{k:9s} t {t:6.1f} s, altitude {a/FT:7.0f} ft, rate {hd/FT:6.1f} ft/s, inertial speed {vi/FT:6.0f} ft/s, delta-v {dv/FT:6.0f} ft/s, mass {m/LB:7.0f} lb")
    low = ev['low']
    ground = lambda q: math.sqrt(max(0.0, q[3]**2 - q[2]**2))/FT - OM_M*RM/FT
    info(f"high gate to 512 ft {low[0]-ev['high'][0]:.1f} s (plan 100), there {ground(low):.0f} ft/s forward (plan 55) and {-low[2]/FT:.1f} ft/s down (plan 16), "
         f"{sum(ground(q) for q in tab if q[0] >= low[0]):.0f} ft short of the site (plan about 2,000), then {ev['touch'][0]-low[0]:.1f} s to touchdown (plan 108)")
    worst = 0.0
    for T, alt, vi, dvp in s['profile']:
        q = at(tab, T)
        worst = max(worst, abs(q[1]/FT/alt - 1))
        info(f"at {T:3.0f} s: altitude {q[1]/FT:.0f} ft (plan {alt}, {100*(q[1]/FT/alt-1):+.1f}%), speed {q[3]/FT:.0f} ft/s (plan {vi}, {100*(q[3]/FT/vi-1):+.1f}%)"
             + (f", delta-v {q[4]/FT:.0f} ft/s (plan {dvp}, {100*(q[4]/FT/dvp-1):+.1f}%)" if dvp else ""))
    report("GNC-V9a", "time of throttle recovery", ev['recovery'][0], 384.0, 0.02, unit=" s")
    report("GNC-V9b", "speed at throttle recovery", ev['recovery'][3], 1456*FT, 0.01, unit=" m/s")
    report("GNC-V9c", "speed at 4:18", at(tab, 258)[3], 3065*FT, 0.01, unit=" m/s")
    report("GNC-V9d", "time of high gate", ev['high'][0], 506.0, 0.02, unit=" s")
    # the braking jerk is Tuned and the approach targets are fitted to the plan, and these cases depend on them
    report("GNC-V9e", "time of low gate, 512 ft", ev['low'][0], 606.0, 0.02, unit=" s", fit=True)
    report("GNC-V9f", "worst altitude over the five plan marks, ratio to plan", 1 + worst, 1.0, 0.05, fit=True)
    report("GNC-V9g", "time of touchdown", ev['touch'][0], 714.0, 0.02, unit=" s", fit=True)
    report("GNC-V9h", "velocity change to touchdown", ev['touch'][4], 6827*FT, 0.01, unit=" m/s", fit=True)
    used = ((s['m0'] - ev['touch'][5])/LB + 268)/18184    # 268 lb went on the orbit-lowering burn
    info(f"propellant used {100*used:.1f}% of the 18 184 lb loaded, against {100*(33401.6-16153.2+268)/18184:.1f}% flown with a longer hover")
    return ev


# ---------------------------------------------------------------- GNC-M11 fuel-optimal powered descent
def directions(dim, k):
    """Unit vectors whose tangent planes stand in for the cone |u| <= sigma: k around a circle, or k spread over a sphere."""
    i = np.arange(k) + .5
    if dim == 2:
        return np.stack([np.cos(2*math.pi*i/k), np.sin(2*math.pi*i/k)], 1)
    p, t = np.arccos(1 - 2*i/k), math.pi*(1 + math.sqrt(5))*i
    return np.stack([np.cos(p), np.sin(p)*np.cos(t), np.sin(p)*np.sin(t)], 1)


def fuel_optimal(tf, N, r0, v0, mw, al, rho1, rho2, g=3.7114, slope=None, facets=48, rf=None, vf=None, aero=None):
    """Minimum-fuel landing in the lossless convex form of GNC-M11, first axis up. Cones are replaced by facets so that
    a linear program solves it. rf and vf are the end state (zero by default), aero the drag per mass at the nodes, held fixed.
    Returns fuel used and the node values (u, sigma, z)."""
    d = len(r0)
    rf, vf = np.zeros(d) if rf is None else rf, np.zeros(d) if vf is None else vf
    aero = np.zeros((N+1, d)) if aero is None else aero
    nd, dt, n = d + 2, tf/N, N + 1
    nv, t, S, Z = nd*n, np.arange(n)*dt, d, d + 1
    Cv, Cr = np.zeros((n, n)), np.zeros((n, n))          # velocity and position from piecewise-linear u
    for k in range(N):
        Cv[k+1] = Cv[k]
        Cv[k+1, k] += dt/2
        Cv[k+1, k+1] += dt/2
        Cr[k+1] = Cr[k] + dt*Cv[k]
        Cr[k+1, k] += dt*dt/3
        Cr[k+1, k+1] += dt*dt/6
    Ae, be, rows, cols, vals, b = [], [], [], [], [], []

    def add(c, v, rhs):
        rows.extend([len(b)]*len(c))
        cols.extend(c)
        vals.extend(v)
        b.append(rhs)
    for ax in range(d):
        gg = -g if ax == 0 else 0.0
        for M, rhs in ((Cv, vf[ax] - v0[ax] - gg*tf - Cv[N] @ aero[:, ax]), (Cr, rf[ax] - r0[ax] - v0[ax]*tf - gg*tf*tf/2 - Cr[N] @ aero[:, ax])):
            a = np.zeros(nv)
            a[ax::nd] = M[N]
            Ae.append(a)
            be.append(rhs)
    for k in range(N):
        a = np.zeros(nv)
        a[nd*(k+1)+Z], a[nd*k+Z], a[nd*k+S], a[nd*(k+1)+S] = 1, -1, al*dt/2, al*dt/2
        Ae.append(a)
        be.append(0.0)
    a = np.zeros(nv)
    a[Z] = 1
    Ae.append(a)
    be.append(math.log(mw))
    z0, z1 = np.log(mw - al*rho2*t), np.log(mw - al*rho1*t)
    dirs, bounds = directions(d, facets), []
    sides = [(1.0,), (-1.0,)] if d == 2 else [(math.cos(x), math.sin(x)) for x in np.arange(16)*math.pi/8]
    for k in range(n):
        o = nd*k
        for u in dirs:
            add([o+j for j in range(d)] + [o+S], [*u, -1.0], 0.0)
        m1, m2 = rho1*math.exp(-z0[k]), rho2*math.exp(-z0[k])
        add([o+S, o+Z], [1, m2], m2*(1 + z0[k]))
        for e in np.linspace(0, max(z1[k]-z0[k], 1e-9), 4):    # tangents of the curved lower bound
            f, s = m1*(1 - e + e*e/2), m1*(e - 1)
            add([o+S, o+Z], [-1, s], -f + s*(e + z0[k]))
        if slope is not None and 0 < k < N:
            for h in sides:
                c, v, rhs = [], [], r0[0] + v0[0]*t[k] - g*t[k]**2/2 + Cr[k] @ aero[:, 0]
                for i in range(k+1):
                    c.append(nd*i)
                    v.append(-Cr[k, i])
                    for j, q in enumerate(h):
                        c.append(nd*i+1+j)
                        v.append(math.tan(slope)*q*Cr[k, i])
                for j, q in enumerate(h):
                    rhs -= math.tan(slope)*q*(r0[1+j] + v0[1+j]*t[k] + Cr[k] @ aero[:, 1+j])
                add(c, v, rhs)
        bounds += [(None, None)]*d + [(0, None), (z0[k], z1[k])]
    c = np.zeros(nv)
    c[nd*N+Z] = -1
    R = linprog(c, A_ub=sp.csr_matrix((vals, (rows, cols)), shape=(len(b), nv)), b_ub=b, A_eq=sp.csr_matrix(np.array(Ae)),
                b_eq=be, bounds=bounds, method='highs')
    return (mw - math.exp(R.x[nd*N+Z]), R.x.reshape(n, nd)) if R.status == 0 else None


def check_convex():
    print("\nFuel-optimal powered descent on Mars")
    # Case 1 of the published example, inputs as listed in the University of Waterloo replication
    f = lambda tf: (fuel_optimal(tf, 30, (1500., 500., 2000.), (-75., 0., 100.), 1905., 4.53e-4, 4972., 13260., slope=4*DEG, facets=250) or (1e9,))[0]
    lo, hi, gr = 68.0, 92.0, (math.sqrt(5)-1)/2
    for _ in range(12):                                 # golden section on flight time, 12 solves as in the document
        a, b = hi - gr*(hi-lo), lo + gr*(hi-lo)
        if f(a) < f(b):
            hi = b
        else:
            lo = a
    best = .5*(lo + hi)
    info(f"least fuel {f(best):.1f} kg")
    report("GNC-V10a", "fuel-optimal flight time", best, 78.4, 0.05, unit=" s")
    info(f"the optimum is flat: {f(74.0):.1f} kg at 74 s, {f(78.4):.1f} kg at 78.4 s, {f(82.0):.1f} kg at 82 s")
    # planar example with canted engines
    phi = 27*DEG
    al = 1/(225*9.807*math.cos(phi))
    p = dict(mw=1905., al=al, rho1=6*.3*3100*math.cos(phi), rho2=6*.8*3100*math.cos(phi))
    r0, v0 = (1500., 2000.), (-75., 100.)
    free = fuel_optimal(72, 50, r0, v0, **p)[0]
    plan = fuel_optimal(81, 50, r0, v0, slope=4*DEG, **p)[0]
    info(f"planar case with canted engines: {free:.1f} kg in 72 s with no slope limit, {plan:.1f} kg in 81 s above a 4 deg slope "
         "(387.9 and 399.5 kg from memory of the 2007 paper, unconfirmed)")
    # closed loop as specified: a new plan every second at t_f and t_f + 2 s, drag held along the last plan, engines at 97% of
    # command with the ratio measured after the first second, a gate 50 m up, then the final phase. The 50-tick delay is left out.
    cda, gm = 10.0, 3.7114                              # drag area chosen, m2
    rho = lambda z: .016*math.exp(-z/11e3)
    drag = lambda x, vx, m: -.5*rho(x[0])*math.sqrt(vx @ vx)*vx*cda/m
    mland = 1905. - plan
    af = max(1.0, 1.3*(p['rho1']/mland - gm))
    vgate, vt = math.sqrt(1 + 2*50*af), 1.0
    x, vx, m, tleft, ratio, solves, sol, tau = np.array(r0), np.array(v0), 1905., 81.0, 1.0, 0, None, 0.0
    N, aero, taus = 30, np.zeros((31, 2)), np.linspace(0, 81., 31)
    end = dict(rf=np.array([50., 0.]), vf=np.array([-vgate, 0.]))

    def replay(X, tf, x, vx):                           # drag at the nodes of a plan
        dt, a, y, w = tf/N, X[:, :2] + aero + np.array([-gm, 0]), x.copy(), vx.copy()
        out = [drag(y, w, math.exp(X[0, 3]))]
        for k in range(N):
            y = y + w*dt + dt*dt*(a[k]/3 + a[k+1]/6)
            w = w + dt*(a[k] + a[k+1])/2
            out.append(drag(y, w, math.exp(X[k+1, 3])))
        return np.array(out)
    while tleft > 0:
        if tleft > 3 or sol is None:
            q = dict(p, mw=m, rho2=p['rho2']*ratio, rho1=p['rho1']*ratio, slope=4*DEG if tleft > 20 else None, **end)
            best = None
            for _ in range(2 if sol is None else 1):    # the first plan is solved twice so that it knows its own drag
                for tf in (tleft, tleft + 2.0):
                    ae = np.stack([np.interp(np.linspace(0, tf, N+1) + tau, taus, aero[:, j]) for j in (0, 1)], 1)
                    got = fuel_optimal(tf, N, x, vx, aero=ae, **q)
                    solves += 1
                    if got and (best is None or got[0] < best[0]):
                        best = (got[0], got[1], tf, ae)
                if best:
                    aero = best[3]
                    aero = replay(best[1], best[2], x, vx)
                    taus, tau = np.linspace(0, best[2], N+1), 0.0
            if best:
                sol, tleft = best[1], best[2]
                tplan = tleft
        span = min(1.0, tleft)
        n = int(math.ceil(span/.05))
        h = span/n
        for i in range(n):
            w = (tau + (i + .5)*h)/(tplan/N)
            j = min(N-1, int(w))
            u = ((1-w+j)*sol[j, :2] + (w-j)*sol[j+1, :2])*.97/ratio
            a = u + np.array([-gm, 0]) + drag(x, vx, m)
            x, vx = x + vx*h + .5*a*h*h, vx + a*h
            m -= m*al*math.sqrt(u @ u)*h
        ratio, tleft, tau = .97, tleft - span, tau + span
    info(f"closed loop with engines 3% weak and {cda:.0f} m2 of drag area: gate missed by {math.sqrt((x-end['rf']) @ (x-end['rf'])):.2f} m and "
         f"{math.sqrt((vx-end['vf']) @ (vx-end['vf'])):.2f} m/s after {solves} solutions")
    while x[0] > 0 and vx[0] < 0:                       # final phase, thrust against the velocity
        sp = math.sqrt(vx @ vx)
        T = m*(gm + max(0.0, sp*sp - vt*vt)/(2*max(x[0], .3)))
        T = max(p['rho1'], min(p['rho2'], T))
        a = -vx/sp*T*.97/ratio/m + np.array([-gm, 0]) + drag(x, vx, m)
        x, vx = x + vx*.01 + .5*a*1e-4, vx + a*.01
        m -= al*T*.01
    info(f"gate speed {vgate:.1f} m/s, fuel {1905-m:.1f} kg against {plan:.1f} kg for the ideal landing without a gate, drag or weak engines")
    bound("GNC-V10b", "closed-loop position miss at touchdown", abs(x[1]), 1.0, " m")
    bound("GNC-V10b", "closed-loop touchdown speed", math.sqrt(vx @ vx), 1.5, " m/s")


# ---------------------------------------------------------------- GNC-M11 backup law and final phase
GATE = 60.0         # default gate height, m, fitted to the last seconds of three webcast landings
def backup_burn(m, h, v, Tmax, Tmin, isp, cda, mland, weak=1.0, thin=1.0, late=0.0, drag_test=True, hf=GATE, vt=1.0, dt=0.01):
    """Vertical descent of a booster on the backup law, with the true engine `weak` and air `thin`. The onboard model has neither."""
    rho = lambda z: 1.225*math.exp(-z/8500)
    vf = math.sqrt(vt*vt + 2*hf*max(1.0, 1.3*(Tmin/mland - G0)))

    def gate_height(h, v, m, w, drag=True):             # height at which a burn at throttle w slows to vf, 0.25 s midpoint steps
        k = .5*cda if drag else 0.0
        for _ in range(120):
            a = w*Tmax/m + k*rho(h)*v*v/m - G0
            u, z = v - a*.125, h - v*.125
            a = w*Tmax/m + k*rho(z)*u*u/m - G0
            if v - a*.25 <= vf:
                s = (v - vf)/a
                return h - v*s + .5*a*s*s
            h, v, m = h - u*.25, v - a*.25, m - w*Tmax/isp/G0*.25
        return h
    t, k, w, lit, hl, tl, t50, last, due, top = 0.0, 0, .85, False, 0.0, 0.0, None, None, 1e9, 0.0
    while h > 0 and v > 0:
        if not lit and k % 100 == 0:                    # once a second: spare height, and when it will reach zero
            s = gate_height(h, v, m, .85, drag_test) - hf
            due = t + s/(last - s) if last is not None and last > s and s < last - s else 1e9
            last = s
        if not lit and t >= due + late:
            lit, tl, hl, k = True, t, h, 0
        if lit:
            if h > hf and v > vf:
                if k % 50 == 0:                         # twice a second: two secant steps on the throttle
                    for _ in range(2):
                        g0, g1 = gate_height(h, v, m, w) - hf, gate_height(h, v, m, w + .02) - hf
                        w = min(1.0, max(Tmin/Tmax, w - .02*g0/(g1 - g0))) if g1 != g0 else w
            else:
                w = min(1.0, max(Tmin/Tmax, m*(G0 + max(0.0, v*v - vt*vt)/(2*max(h, .3)))/Tmax))
            top = max(top, w)
            if t50 is None and v < 50:
                t50 = t
        T = w*Tmax*weak if lit else 0.0
        a = (T + .5*rho(h)*thin*v*v*cda)/m - G0
        h, v, m, t, k = h - v*dt + .5*a*dt*dt, v - a*dt, m - (w*Tmax/isp/G0*dt if lit else 0.0), t + dt, k + 1
    return hl, v, h, t - tl, t - (t50 or t), m, top


def check_backup():
    print("\nBackup landing law (invented booster: 28 t, 850 kN down to 340 kN, 14 m2 of drag area, 650 m/s at 15 km)")
    b = dict(m=28e3, h=15e3, v=650.0, Tmax=850e3, Tmin=340e3, isp=285.0, cda=14.0, mland=25e3)
    worst = 0.0
    for name, q in (("nominal", {}), ("engine 3% weak", dict(weak=.97)), ("air 10% thin", dict(thin=.9)), ("lit 0.5 s late", dict(late=.5)), ("lit 1 s late", dict(late=1.)),
                    ("ignition test without drag", dict(drag_test=False))):
        hl, v, h, tb, t50, m, top = backup_burn(**b, **q)
        info(f"{name:27s} lights at {hl/1e3:5.2f} km, burns {tb:.1f} s, {t50:.1f} s of it below 50 m/s, highest throttle {100*top:.0f}%, "
             f"reaches {v:.2f} m/s at {max(h, 0):.2f} m, uses {28e3-m:.0f} kg")
        if 'drag_test' not in q:
            worst = max(worst, math.sqrt(v*v + 2*G0*max(h, 0)))
    bound("GNC-V19a", "worst touchdown speed of the backup law, five cases", worst, 2.0, " m/s")
    base = backup_burn(**b)
    for hf in (50.0, 75.0, 100.0):
        q = backup_burn(**b, hf=hf)
        info(f"gate at {hf:.0f} m: {q[4]:.1f} s below 50 m/s against {base[4]:.1f} s, touchdown {q[1]:.2f} m/s, {base[5]-q[5]:+.0f} kg of propellant, lit 1 s late {backup_burn(**b, hf=hf, late=1.)[1]:.2f} m/s")
    print("\nThree real boosters on the backup law: mass and thrust from missions/booster-recovery.md, seconds from 50 m/s to touchdown read from webcasts")
    fly = [(name, seen, dict(m=(land + 7.3)*1e3, h=8e3, v=340.0, Tmax=845e3*k, Tmin=.57*845e3*k, isp=287.5, cda=11.6, mland=land*1e3))
           for name, k, land, seen in (("SAOCOM 1A", .985, 34.6, 6.6), ("CRS-11", .934, 33.6, 7.3), ("CRS-12", .940, 34.0, 7.4))]
    errs = {}
    for hf in (50.0, 55.0, GATE, 65.0, 70.0, 80.0, 100.0):
        t50 = [backup_burn(**q, hf=hf)[4] for _, _, q in fly]
        errs[hf] = [t/seen - 1 for t, (_, seen, _) in zip(t50, fly)]
        info(f"gate at {hf:.0f} m: " + ", ".join(f"{name} {t:.2f} s ({100*x:+.0f}%)" for (name, _, _), t, x in zip(fly, t50, errs[hf])) + f", rms {100*math.sqrt(sum(x*x for x in errs[hf])/3):.1f}%")
    for hf in (50.0, GATE, 100.0):                           # GNC-M11's convex plan ends at full thrust: speed 50 m/s to the gate at full thrust, then the final phase
        out = []
        for name, seen, q in fly:
            vf = math.sqrt(1 + 2*hf*max(1.0, 1.3*(q['Tmin']/q['mland'] - G0)))
            t = (50 - vf)/(q['Tmax']/(q['mland'] + 1e3) - G0) + 2*hf/(vf + 1)
            out.append(f"{name} {t:.2f} s ({100*(t/seen - 1):+.0f}%)")
        info(f"full thrust down to a gate at {hf:.0f} m: " + ", ".join(out))
    bound("GNC-V19b", f"worst error of the time from 50 m/s to touchdown on three flights, {GATE:.0f} m gate", 100*max(map(abs, errs[GATE])), 10.0, "%", fit=True)


# ---------------------------------------------------------------- GNC-M12 entry guidance
def entry(profile, target=None, rho_f=1.0, dg=0.0, lod_f=1.0, guided=True):
    """Mars Science Laboratory class capsule in an exponential atmosphere, bank-to-steer predictor-corrector.
    With target None returns the predicted range angle for a constant starting bank `profile`."""
    mu, R, rho0, Hs, V0, h0 = 42828.37362e9, 3389.5e3, .016, 11e3, 5800., 125e3
    beta, lod, Vf, dt, sf, rate = 3150/(1.45*15.9), .24, 420., .5, 45*DEG, 20*DEG   # chosen, near published values
    E = lambda V, r: V*V/2 - mu/r

    def deriv(s, cs, ss, k, kl):
        r, V, g, th, ph, ps = s
        D = k*rho0*math.exp(-(r-R)/Hs)*V*V/(2*beta)
        sg, cg, G = math.sin(g), math.cos(g), mu/r/r
        return (V*sg, -D-G*sg, D*kl*cs/V-(G/V-V/r)*cg, V*cg*math.cos(ps)/(r*math.cos(ph)), V*cg*math.sin(ps)/r,
                D*kl*ss/(V*cg)-V/r*cg*math.cos(ps)*math.tan(ph))

    def step(s, cs, ss, k, kl, h):
        a = deriv(s, cs, ss, k, kl)
        b = deriv([x+.5*h*y for x, y in zip(s, a)], cs, ss, k, kl)
        c = deriv([x+.5*h*y for x, y in zip(s, b)], cs, ss, k, kl)
        d = deriv([x+h*y for x, y in zip(s, c)], cs, ss, k, kl)
        return [x+h/6*(p+2*q+2*u+w) for x, p, q, u, w in zip(s, a, b, c, d)]
    ef = E(Vf, R + 9e3)

    def bank(s0, e, eb):
        return s0 + (sf-s0)*min(1.0, max(0.0, (e-eb)/(ef-eb)))

    def predict(s, s0, k, kl):
        q, eb = [s[0], s[1], s[2], 0.0, 0.0, 0.0], E(s[1], s[0])
        for _ in range(80):
            nq = step(q, math.cos(bank(s0, E(q[1], q[0]), eb)), 0.0, k, kl, 5.0)
            if nq[1] <= Vf:
                return q[3] + (q[1]-Vf)/(q[1]-nq[1])*(nq[3]-q[3])
            q = nq
        return q[3]
    s = [R+h0, V0, (-15.5+dg)*DEG, 0., 0., 0.]
    if target is None:
        return predict(s, profile, 1.0, lod)
    sig, sign, act, kh, t, n, eb, rev = profile, 1.0, profile, 1.0, 0.0, 0, E(V0, R+h0), 0
    while s[1] > Vf and t < 600:
        r, V, _, th, ph, ps = s
        D = rho_f*rho0*math.exp(-(r-R)/Hs)*V*V/(2*beta)
        if guided and n % 2 == 0 and D > .5:
            kh += .1*(rho_f - kh)                       # measured over modelled drag, 10 s filter
            togo = target - th
            if V > 900:
                for _ in range(2):
                    f, f2 = predict(s, sig, kh, lod*lod_f)-togo, predict(s, sig+.02, kh, lod*lod_f)-togo
                    d = (f2-f)/.02
                    if abs(d) > 1e-6:
                        sig = min(95*DEG, max(5*DEG, sig - max(-.3, min(.3, f/d))))
                eb = E(V, r)
            if sign*(ph + math.sin(ps)*max(togo, 0.0)) > 1e3/R + 4e-3*(V/V0)**2:
                sign, rev = -sign, rev+1
        cmd = sign*bank(sig, E(V, r), eb)
        act += max(-rate*dt, min(rate*dt, cmd-act))
        s = step(s, math.cos(act), math.sin(act), rho_f, lod*lod_f, dt)
        t, n = t+dt, n+1
    return (s[3]-target)*R/1e3, s[4]*R/1e3, rev


def check_entry():
    print("\nEntry guidance by bank modulation (perfect navigation, no wind)")
    p = 60*DEG
    tg = entry(p)
    info(f"nominal range from 125 km altitude {tg*3389.5:.0f} km")
    worst = 0.0
    for name, kw in (("nominal", {}), ("density +20%", dict(rho_f=1.2)), ("density -20%", dict(rho_f=.8)), ("angle +0.2 deg", dict(dg=.2)),
                     ("angle -0.2 deg", dict(dg=-.2)), ("lift/drag -10%", dict(lod_f=.9)), ("all three low", dict(rho_f=.8, dg=-.2, lod_f=.9))):
        a, b, rev = entry(p, tg, **kw)
        o = entry(p, tg, guided=False, **kw)
        worst = max(worst, math.hypot(a, b))
        info(f"{name:15s} guided miss {a:6.2f} km along, {b:5.2f} km across, {rev} reversals; unguided {o[0]:6.1f} km along")
    bound("GNC-V11", "worst guided miss at parachute speed", worst, 2.0, " km")


# ---------------------------------------------------------------- GNC-M13 relative motion
def cw(n, t, s):
    """Clohessy-Wiltshire, x radial out, y along track, z cross track."""
    c, q = math.cos(n*t), math.sin(n*t)
    x, y, z, u, v, w = s
    return np.array([(4-3*c)*x + q/n*u + 2/n*(1-c)*v, 6*(q-n*t)*x + y - 2/n*(1-c)*u + (4*q-3*n*t)/n*v, c*z + q/n*w,
                     3*n*q*x + c*u + 2*q*v, -6*n*(1-c)*x - 2*q*u + (4*c-3)*v, -n*q*z + c*w])


def check_relative():
    print("\nRelative motion")
    a = 6778e3
    n = math.sqrt(MU_E/a**3)
    T = 2*math.pi/n
    for off in (100., 1e3, 1e4, 5e4):
        r0, v0 = np.array([a, 0, 0]), np.array([0, n*a, 0])
        s = np.array([off, 0, 0, 0, -1.5*n*off, 0])     # co-elliptic drift from below or above
        rc = r0 + np.array([off, 0, 0])
        vc = v0 + np.array([0, -1.5*n*off + n*off, 0])
        t = T/4
        r1, v1 = coast(r0, v0, t, (MU_E,), 400)
        r2, v2 = coast(rc, vc, t, (MU_E,), 400)
        ur, ut = unit(r1), unit(np.cross(np.array([0, 0, 1.]), r1))
        rel = r2 - r1
        e = cw(n, t, s)
        err = math.hypot(rel @ ur - e[0], rel @ ut - e[1])
        info(f"offset {off/1e3:5.1f} km: linear prediction off by {err:.3g} m after a quarter orbit")
        if off == 1e3:
            keep = err
    bound("GNC-V12", "linear prediction error, 1 km offset, quarter orbit", keep, 1.0, " m")
    d, sp = 200.0, 0.1
    info(f"straight-line approach over {d:.0f} m: {2*n*d:.2f} m/s along the velocity vector; along the radius at {sp} m/s {3*n*n*d*d/2/sp:.2f} m/s radial "
         f"plus {2*n*d:.2f} m/s along track, {3*n*n*d*d/2/sp + 2*n*d:.2f} m/s in all")
    v = (MU_E*OM_E)**(1/3)
    info(f"geostationary north-south station-keeping: {v*.765*DEG:.0f} to {v*.952*DEG:.0f} m/s a year for 0.765 to 0.952 deg of drift (document 01)")


# ---------------------------------------------------------------- GNC-M14 navigation errors
def check_navigation():
    print("\nNavigation error model")
    rng = np.random.Generator(np.random.PCG64(2026))
    N, dt, O, E = 3000, 1.0, np.zeros((3, 3)), np.eye(3)
    f = np.array([5., 0, 1.6])                          # chosen thrust acceleration, m/s2
    X = np.array([[0, -f[2], f[1]], [f[2], 0, -f[0]], [-f[1], f[0], 0]])
    A = np.block([[O, O, O, -E, O], [-X, O, O, O, E], [O, E, O, O, O], [O]*5, [O]*5])
    Phi = np.eye(15) + A*dt + A@A*dt**2/2 + A@A@A*dt**3/6
    Pm = np.eye(15) + A*dt/2 + A@A*dt**2/8 + A@A@A*dt**3/48
    i = IMU
    W = np.zeros((15, 15))
    W[0:3, 0:3], W[3:6, 3:6] = E*i['arw']**2, E*i['vrw']**2
    Q = dt/6*(W + 4*Pm@W@Pm.T + Phi@W@Phi.T) + 1e-18*np.eye(15)
    s0 = np.concatenate([[1e-4]*3, [1.]*3, [1e3]*3, [i['gb']]*3, [i['ab']]*3])
    P, e, LQ = np.diag(s0**2), rng.standard_normal((N, 15))*s0, np.linalg.cholesky(Q)
    H, R = np.zeros((6, 15)), [1.5]*3 + [.05]*3
    H[0:3, 6:9], H[3:6, 3:6] = E, E
    for k in range(300):
        P = Phi@P@Phi.T + Q
        e = e@Phi.T + rng.standard_normal((N, 15))@LQ.T
        if k < 240:                                     # satellite fixes for 4 min, then an outage of 1 min
            for j in range(6):
                Ph = P@H[j]
                K = Ph/(H[j]@Ph + R[j]**2)
                P = P - np.outer(K, Ph)
                e = e - np.outer(e@H[j] + rng.standard_normal(N)*R[j], K)
            P = .5*(P + P.T)
        if k in (239, 299):
            info(f"after {k+1} s: position {math.sqrt(P[6,6]):.2f} m, velocity {math.sqrt(P[3,3]):.4f} m/s, attitude {math.degrees(math.sqrt(P[0,0])):.4f} deg (1 sigma per axis)")
    d = 1/np.sqrt(np.diag(P))
    z = e*d
    stat = ((z@np.linalg.inv(P*np.outer(d, d)))*z).sum(1).mean()
    report("GNC-V13", "mean normalised squared error of 15 states, 3000 runs", stat, 15.0, 0.02)
    for name, T in (("60 s", 60.), ("600 s", 600.), ("1 h", 3600.)):
        for label, q in (("free-gyro", IMU_FREE), ("1950s platform", IMU_50), ("tactical", IMU), ("navigation", IMU_NAV)):
            x = math.sqrt((q['ab']*T*T/2)**2 + (5*q['gb']*T**3/6)**2 + (q['vrw']**2*T**3/3) + (5*q['arw'])**2*T**5/20)
            info(f"{label} unit, no fixes for {name} at 5 m/s2: position error {x:.3g} m, attitude {math.degrees(math.hypot(q['gb']*T, q['arw']*math.sqrt(T))):.4f} deg")
    tb = np.linspace(0, 65, 651)                          # a V-2 like burn: 12.8 t losing 125 kg/s at 2,050 m/s of exhaust speed for 65 s, then 250 s of fall
    fs = 2050*125/(12800 - 125*tb)
    for label, q, a0 in (("free-gyro", IMU_FREE, .5), ("1950s platform", IMU_50, .03)):
        side = 250*math.sqrt((np.trapezoid(fs, tb)*a0*DEG)**2 + (np.trapezoid(fs*tb, tb)*q['gb'])**2)
        far = 2*1500/G0*q['ab']*65
        info(f"{label} unit on a V-2 shot to 200 km: {side/1e3:.2f} km sideways and {far/1e3:.2f} km in range (1 sigma), half the shots within {.589*(side + far)/1e3:.1f} km; 5 km was reported, all causes together")

    print("\nPulsar navigation against the NICER/SEXTANT flight experiment")
    n = 2*math.pi/5560.
    A = np.zeros((6, 6))
    A[0:3, 3:6], A[3, 0], A[3, 4], A[4, 3], A[5, 2] = E, 3*n*n, 2*n, -2*n, -n*n
    dt = 500.0
    Phi, q = expm(A*dt), 1e-10                          # process noise chosen, m2/s3
    Q = np.block([[E*q*dt**3/3, E*q*dt**2/2], [E*q*dt**2/2, E*q*dt]])
    psr = [(69.3, -47.25), (276.1, -24.87), (294.9, 21.58), (7.6, 4.86), (34.5, 42.54)]
    P, inc, t = np.diag([250.**2]*3 + [.25**2]*3), 51.6*DEG, 0.0
    day1 = day2 = None
    for k in range(1, 346):
        P = Phi@P@Phi.T + Q
        t += dt
        a, dd = [x*DEG for x in psr[(k//10) % 5]]
        u, th = np.array([math.cos(dd)*math.cos(a), math.cos(dd)*math.sin(a), math.sin(dd)]), n*t
        ir = np.array([math.cos(th), math.sin(th)*math.cos(inc), math.sin(th)*math.sin(inc)])
        it = np.array([-math.sin(th), math.cos(th)*math.cos(inc), math.cos(th)*math.sin(inc)])
        h = np.array([u@ir, u@it, u@np.cross(ir, it), 0, 0, 0])
        Ph = P@h
        P = P - np.outer(Ph, Ph)/(h@Ph + 1e8*5000/dt)   # 10 km (33 microseconds) per 5000 s of observation
        P = .5*(P + P.T)
        s = math.sqrt(np.trace(P[:3, :3]))
        if t == 86500:
            day1 = s
        day2 = s
    info(f"position error, root sum square: {day1/1e3:.1f} km after one day, {day2/1e3:.1f} km after two")
    bound("GNC-V14", "three-sigma position error after one day", 3*day1/1e3, 30.0, " km", fit=True)

    print("\nDeep Space Network measurements")
    info(f"0.048 ns of random delay error on 8000 km is {0.048e-9*C/8000e3*1e9:.2f} nrad; the handbook gives 1.9")
    info(f"1.9 nrad is {1.9e-9*AU:.0f} m at 1 au and {1.9e-9*120*AU/1e3:.0f} km at 120 au; it equals 10 km at {1e4/1.9e-9/AU:.0f} au")
    info(f"satellite navigation of 1.5 m at 3000 km altitude, growing with distance squared: {1.5*(384400/9378)**2/1e3:.1f} km at the Moon")
    rs, d = 5.2e6, 20*DEG
    amp = OM_E*rs*math.cos(d)
    m = 8*60
    al = 1e-4/amp*math.sqrt(2/m)
    info(f"one 8 h Doppler pass at 0.1 mm/s per minute: angle {al*1e9:.0f} nrad before systematic errors")


# ---------------------------------------------------------------- GNC-M16 link
db = lambda x: 10*math.log10(x)


def space_loss(d, f):
    return 20*math.log10(4*math.pi*d*f/C)


L_SYS, L_POL, L_POINT = 2.0, 0.3, 0.1                   # receiver and carrier share; polarization and ground pointing; spacecraft pointing, dB


def margin(eirp, f, dist, gain, temp, rate, ebn0, atm=0.05):
    """GNC-M16: margin in dB above the coding threshold. eirp in dBm, dist in m."""
    pr = eirp - space_loss(dist, f) + gain - L_POINT - atm - L_POL
    return pr - (db(KB*temp) + 30) - db(rate) - L_SYS - ebn0


SHARE, LOCK = 0.1, 10.0                                 # share of the radiated power left in the carrier; loop SNR needed for lock, dB


def total_over_noise(eirp, f, dist, gain, temp, atm=0.05):
    return eirp - space_loss(dist, f) + gain - L_POINT - atm - L_POL - (db(KB*temp) + 30)


def floor_total(loop, share=SHARE):
    """GNC-M16: received power over noise density (dB-Hz) below which the carrier is lost."""
    return LOCK + db(loop) - db(share)


def sun_index(f, q, S=90.0):
    """SWX-M4's scintillation index."""
    return 1.0 if q < 2 else min(1.0, (f/8.4e9)**-1.4*(q/3.7)**-1.55*(.6 + .4*S/90))


sun_loss = lambda m: 7.1*m + 5.8*m*m


def check_link():
    print("\nGround stations of the 1950s, and coding thresholds")
    for name, sr, sa in (("SCR-584", 22.9, 3*math.pi/3200), ("AN/FPS-16", 4.6, .1*math.pi/3200), ("Minitrack", None, 1e-4)):
        info(f"{name}: " + (f"{sr:.1f} m in range and " if sr else "") + f"{sa*1e3:.2f} mrad, or {sa*1e6:.0f} m across at 1,000 km")
    lam = C/108e6
    info(f"Minitrack: one electrical degree on 500 ft at 108 MHz is {lam/152.4/360*1e3:.3f} mrad; 10 mW from 1,500 miles into a gain of 40 gives {.01*40*(lam/4/math.pi/2.414e6)**2:.1e} W (the report says about 1e-15)")
    x = bisect(lambda q: .5*math.erfc(math.sqrt(10**(q/10))) - 1e-5, 5., 12.)
    info(f"uncoded phase-shift keying at one wrong bit in 100,000 needs {x:.2f} dB; sequential decoding at rate 1/2 at least {10*math.log10(2*math.log(2)) + 1.25:.2f} dB")
    info(f"11.3 m station: noise {10**((45.1 - 22.1)/10):.0f} K at S band and {10**((57.5 - 36.8)/10):.0f} K at X band from its gain and G/T")

    print("\nCommunications: the lines of the Voyager 2 table for 1 January 1996, 160 bit/s to the 70 m antenna in Canberra")
    f, d = 8415.0e6, 7.273e12
    Ls = space_loss(d, f)
    Pr = 40.90 + 48.20 - Ls + 74.01 - 0.10 - 0.04 - 0.08 - 0.20   # published power, gains and four small losses
    N0 = db(KB*21.12) + 30
    info(f"free-space loss {Ls:.2f} dB (308.19), received {Pr:.1f} dBm (-145.5), noise density {N0:.2f} dBm/Hz (-185.35)")
    report("GNC-V16a", "margin at 160 bit/s, every input a line of the same table", Pr - 1.25 - N0 - db(160) - 0.72 - 2.34, 13.3, 0.5, relative=False, unit=" dB", fit=True)
    print("\nLinks the model was not built from. The measured margin is only known to have been zero or more.")
    m = margin(70.0, 2.292e9, 80.2*AU, 63.3, 20.0, 16, 3.0)
    bound("GNC-V16b", "Pioneer 10 last telemetry, 27 April 2002: 16 bit/s from 80.2 au to a 70 m antenna", m, 0.0, " dB", least=True)
    info(f"zero margin at {80.2*10**(m/20):.0f} au; with a 2 dB reserve the last rate step is lost at {80.2*10**((m-2)/20):.0f} au")
    m = margin(db(18e3) + 48.2, f, 5.2*AU, 72.1, 22.0, 115200, 2.34)
    bound("GNC-V16c", "Voyager at Jupiter: 115.2 kbit/s from 5.2 au to a 64 m antenna", m, 0.0, " dB", least=True)
    nh = lambda au: 10**(margin(db(12e3) + 42.0, 8.438e9, au*AU, 74.2, 20.0, 1, 0.0)/10 - .2)
    bound("GNC-V16d", "New Horizons rate at 50 au with the 2 dB reserve, 12 W transmitter unconfirmed", nh(50), 700.0, " bit/s", least=True)
    info(f"and {nh(33):.0f} bit/s at Pluto's 33 au, where the published figure is above 1,000")
    for name, G, T in (("70 m", 74.2, 20.0), ("34 m", 68.3, 20.0)):
        m = margin(40.9 + 48.2, f, 121.6*AU, G, T, 160, 2.34)
        info(f"Voyager 2's radio at 121.6 au into a {name} antenna: margin at 160 bit/s {m:.1f} dB")
    c = total_over_noise(70.0, 2.292e9, 80.2*AU, 63.3, 20.0)
    info(f"Pioneer 10 at 80.2 au: received {c + db(KB*20) + 30:.1f} dBm in all, {c + db(KB*20) + 30 + db(SHARE):.1f} dBm in the carrier (published: about -178 dBm)")
    bound("GNC-V16e", "Pioneer 10's carrier above the lock floor of a 0.2 Hz loop, April 2002", c - floor_total(.2), 0.0, " dB", least=True, fit=True)
    reach = lambda G, T, loop, share=SHARE: 80.2*10**((total_over_noise(70.0, 2.292e9, 80.2*AU, G, T) - floor_total(loop, share))/20)
    for name, G, T in (("70 m", 63.3, 20.0), ("64 m", 61.4, 20.0), ("26 m", 53.7, 16.0)):
        info(f"a Pioneer-class carrier is lost beyond {reach(G, T, .2):.0f} au into {name} with a 0.2 Hz loop, {reach(G, T, .5):.0f} au with 0.5 Hz, {reach(G, T, .8):.0f} au with the 0.8 Hz of its own oscillator, {reach(G, T, 1.5):.0f} au with 1.5 Hz, {reach(G, T, 6):.0f} au with 6 Hz")
    # Pioneer 10 into the 64 m antenna on days 119, 128, 140 and 141 of 1987: the 15 readings of table 1 of the report, dB-Hz.
    # Distance from the Sun: 5,985,144,906 km on 1 January 1987 and 12.8 km/s outward; from Earth by the angle to the Sun.
    got = (11.6, 12.0, 10.6, 9.8, 13.2, 13.5, 12.2, 12.6, 11.8, 12.6, 12.3, 11.9, 12.6, 12.9, 12.7)
    day, sep = [119]*4 + [140]*3 + [128]*3 + [141]*4 + [140], [32.4]*4 + [11.8]*3 + [23.7]*3 + [11.8]*5
    r87 = lambda d: (5.985144906e12 + 12.8e3*86400*(d - 1))/AU
    away = lambda d, s: math.cos(s*DEG) + math.sqrt(r87(d)**2 - math.sin(s*DEG)**2)
    calc = [total_over_noise(70.0, 2.292e9, away(d, s)*AU, 61.4, 20.0) + db(SHARE) for d, s in zip(day, sep)]
    a, b = sum(calc)/15, sum(got)/15
    report("GNC-V16f", f"Pioneer 10's carrier over the noise density in April and May 1987, {away(119, 32.4):.1f} to {away(141, 11.8):.1f} au from Earth", a, b, 2.0, relative=False, unit=" dB-Hz", note="limit set after the first run", fit=True)
    quiet = db(20.0/14.5)
    info(f"the measured mean asks for a carrier share of {SHARE*10**((b - a)/10):.2f}; at the 14.5 K of a station that only listens the model gives {a + quiet:.1f} dB-Hz and the share is {SHARE*10**((b - a - quiet)/10):.3f}")
    info(f"the least loop for a carrier of the vehicle's own crystal, 0.8 Hz at 2.292 GHz, grows with the 2/3 power of the frequency: {.8*(8.4/2.292)**(2/3):.1f} Hz at 8.4 GHz")
    up = lambda au, P=20e3, G=61.4: db(P) + 30 + G + 32.7 + 2*db((2.11/2.292)**2) - space_loss(au*AU, 2.11e9) - L_POINT - .05 - L_POL
    hold = 82.0*10**((up(82.0) + 149)/20)
    info(f"uplink from a 64 m antenna with 20 kW: {up(82.0):.1f} dBm at Pioneer 10 from 82 au, and the -149 dBm that its receiver needs at {hold:.0f} au with all the power in the carrier, {hold*math.sqrt(.5):.0f} with half and {hold*math.sqrt(.1):.0f} with a tenth; from a 26 m antenna with 10 kW, all in the carrier, at {82.0*10**((up(82.0, 10e3, 53.7) + 149)/20):.0f} au; -149 dBm in a 10 Hz loop at 10 dB is a noise of {10**((-149 - 30 - 20)/10)/KB:.0f} K")
    info(f"the floor is {floor_total(.2):.1f} dB-Hz; with a 3 dB code it rules below {10**((floor_total(.2) - L_SYS - 3)/10):.1f} bit/s at 0.2 Hz, {10**((floor_total(.5) - L_SYS - 3)/10):.0f} at 0.5 Hz, {10**((floor_total(.8) - L_SYS - 3)/10):.0f} at 0.8 Hz and {10**((floor_total(6) - L_SYS - 3)/10):.0f} at 6 Hz")
    need = lambda k, R: max(floor_total(.2, k), db(R) + 3 + 1.54 - db(1 - k))
    k = min(np.arange(.05, .9, .01), key=lambda k: need(k, 2))
    info(f"for 2 bit/s the best carrier share is {k:.2f} and needs {need(k, 2):.1f} dB-Hz in all, against {need(.1, 2):.1f} at a share of 0.1; receiver loss plus carrier share at 0.1: {1.54 - db(.9):.2f} dB")
    info("level that gamma-distributed power falls below 5% of the time, dB under the mean, against 7.1 m + 5.8 m^2: " + ", ".join(f"m {m} {-db(gamma_dist.ppf(.05, 1/m/m, scale=m*m)):.1f}/{sun_loss(m):.1f}" for m in (.1, .3, .5, .7, 1.0)))
    for name, fr in (("S", 2.3e9), ("X", 8.4e9), ("Ka", 32e9)):
        info(f"{name} band near the Sun: " + ", ".join(f"{a} deg m {m:.2f}, {sun_loss(m):.1f} dB, rate x{10**(-sun_loss(m)/10):.2f}" for a in (1, 2, 3) for m in [sun_index(fr, math.sin(a*DEG)*AU/6.957e8)]))
    shannon = db(math.log(2))
    info(f"lowest possible bit energy over noise density {shannon:.2f} dB")
    print("\nLight time, one way")
    for name, x in (("Moon, 384 400 km", 3.844e8), ("Mars closest, 0.37 au", .37*AU), ("Mars farthest, 2.67 au", 2.67*AU), ("Jupiter nearest, 4.2 au", 4.2*AU), ("Jupiter farthest, 6.2 au", 6.2*AU), ("Neptune 30 au", 30*AU)):
        info(f"{name}: {x/C:.2f} s = {x/C/60:.2f} min")
    info(f"round trip at 120 au: {2*120*AU/C/3600:.1f} h")
    info(f"heliopause crossing at 121.6 au: {121.6*AU/C/3600:.2f} h; 150 au: {150*AU/C/3600:.2f} h; 17 h is {17*3600*C/AU:.1f} au")
    print("\nLaser link scaling, fixed to the 8.3 Mbit/s peak downlink at 390 million km (Psyche, 24 June 2024)")
    report("GNC-V17", "peak rate at 226 million km from the inverse square law", 8.3*(390/226)**2, 25.0, 0.05, unit=" Mbit/s")
    info(f"at 53 million km the law gives {8.3*(390/53)**2:.0f} Mbit/s, above the 267 Mbit/s hardware limit that was reached there")


# ---------------------------------------------------------------- GNC-M17 geometry
def heliocentric(el, T):
    """Position in the ecliptic, au, from JPL's approximate elements (a, e, I, L, perihelion, node and rates per century, deg)."""
    a, e, inc, L, wp, om = [x + r*T for x, r in zip(el[:6], el[6:])]
    M = math.radians((L - wp + 180) % 360 - 180)
    E = M
    for _ in range(8):
        E -= (E - e*math.sin(E) - M)/(1 - e*math.cos(E))
    x, y, w, o, i = a*(math.cos(E) - e), a*math.sqrt(1 - e*e)*math.sin(E), math.radians(wp - om), math.radians(om), math.radians(inc)
    cw, sw, co, so, ci = math.cos(w), math.sin(w), math.cos(o), math.sin(o), math.cos(i)
    return np.array([(cw*co - sw*so*ci)*x - (sw*co + cw*so*ci)*y, (cw*so + sw*co*ci)*x - (sw*so - cw*co*ci)*y, math.sin(i)*(sw*x + cw*y)])


# element values from memory of JPL's 1800 to 2050 table
EARTH = (1.00000261, .01671123, -.00001531, 100.46457166, 102.93768193, 0.0, .00000562, -.00004392, -.01294668, 35999.37244981, .32327364, 0.0)
MARS = (1.52371034, .09339410, 1.84969142, -4.55343205, -23.94362959, 49.55953891, .00001847, .00007882, -.00813131, 19140.30268499, .44441088, -.29257343)


def sun_mars_angle(T):
    e = heliocentric(EARTH, T)
    m = heliocentric(MARS, T) - e
    return math.degrees(math.acos(max(-1.0, min(1.0, -(e @ m)/math.sqrt((e @ e)*(m @ m))))))


def check_geometry():
    print("\nVisibility")
    for h, name in ((400e3, "400 km orbit"), (550e3, "550 km orbit")):
        e = 10*DEG
        lam = math.acos(RE*math.cos(e)/(RE+h)) - e
        n = math.sqrt(MU_E/(RE+h)**3)
        info(f"{name}: longest pass above 10 deg elevation {2*lam/n/60:.1f} min")
    occ = 2*math.asin(RM/(RM+100e3))/math.sqrt(MU_M/(RM+100e3)**3)/60
    info(f"100 km lunar orbit: out of Earth's sight up to {occ:.0f} min of each {2*math.pi/math.sqrt(MU_M/(RM+100e3)**3)/60:.0f} min orbit")
    print("\nMars conjunctions: days with Mars within 2 deg of the Sun, against the dates on which JPL stopped commanding")
    T0 = 2451545.0
    for cid, name, jd0, days in (("GNC-V15a", "2017, 22 July to 1 August", 2457961.5, 10.0), ("GNC-V15b", "2019, 28 August to 7 September", 2458728.5, 10.0),
                                 ("GNC-V15c", "2013, 9 to 26 April", 2456400.5, 17.0)):
        t = jd0 + np.arange(-30, 30, .02)
        ang = np.array([sun_mars_angle((x - T0)/36525) for x in t])
        inside = t[ang < 2.0]
        info(f"{name}: least angle {ang.min():.2f} deg, inside 2 deg from {inside[0]-jd0:+.1f} to {inside[-1]-jd0:+.1f} days after the reference date")
        report(cid, f"days within 2 deg, {name}", inside[-1] - inside[0], days, 2.0, relative=False, unit=" d")
    P = SIGMA_S0/C
    info(f"solar pressure at 1 au {P*1e6:.3f} microPa; 100 m2 with a 1 m arm and coefficient 1.3 gives {P*130*1e6:.0f} microN m, {P*130*86400:.1f} N m s per day")
    n = math.sqrt(MU_E/6778e3**3)
    info(f"gravity-gradient torque, 1e4 kg m2 difference at 45 deg in a 400 km orbit: {1.5*n*n*1e4*1e3:.1f} mN m")
    info(f"dipole of 1 A m2 in 3e-5 T: {3e-5*1e3:.2f} mN m")


# ---------------------------------------------------------------- published inputs and design inputs
# S-IVB first burn, Apollo 11. Thrust, flow, propellant and spacecraft weight are published (SP-4029).
# 24 852 lb for the empty stage and 4 275 lb for the instrument unit are the published weights used in missions/apollo-11.md.
SIVB = dict(F=202603*LBF, isp=202603/470.5, m0=(236105 + 100756.4 + 24852 + 4275)*LB)
# Lunar module ascent. Mass from SP-4029, thrust, targets, burn time and delta-v from TM X-58040.
# Specific impulse: Apollo 9's ascent engine averaged 309.7 s in flight.
LMA = dict(F=3500*LBF, isp=310.0, m0=10776.6*LB, h=60000*FT, vh=5535.6*FT, vr=32*FT, tb=435.0, dv=6056*FT, mf=5928.6*LB)
# Lunar module descent. Mass after the orbit-lowering burn from SP-4029, thrust from Klumpp, plan from TN D-6846.
# Specific impulse: flights measured 304.0 s (Apollo 10), 301.1 s (Apollo 14) and 306.9 s (Apollo 16). m_high is a first guess of the mass at the hand-over, used only to size a target.
LMD = dict(m0=33401.6*LB, F=.927*46706, isp=303.0, m_high=8700.0, jz=-0.005, lead=120.0,
           profile=((26, 48725, 5529, None), (176, 44934, 4000, 1572), (258, 39201, 3065, 2536), (384, 24639, 1456, None), (506, 7515, 506, None)))
# Two units of the 1950s (Tuned; the 10 deg/h is Mueller's figure for early aircraft gyros), an LN-200 class unit and an HG9900 class unit
IMU_FREE = dict(gb=10.*DEG/3600, arw=0.5*DEG/60, ab=5000e-6*G0, vrw=500e-6*G0)
IMU_50 = dict(gb=1.*DEG/3600, arw=0.1*DEG/60, ab=500e-6*G0, vrw=50e-6*G0)
IMU = dict(gb=1.0*DEG/3600, arw=0.07*DEG/60, ab=300e-6*G0, vrw=35e-6*G0)
IMU_NAV = dict(gb=0.003*DEG/3600, arw=0.002*DEG/60, ab=25e-6*G0, vrw=8e-6*G0)

if __name__ == '__main__':
    for f in (check_rotation, check_flat_spin, check_gravity_gradient, check_limit_cycle, check_margins, check_momentum_devices,
              check_integrals, check_peg, check_lm_ascent, check_descent, check_convex, check_backup, check_entry, check_relative, check_navigation, check_link, check_geometry):
        t = time.time()
        f()
        print(f"          [{time.time()-t:.1f} s]")
    n = RESULTS.count
    print(f"\n{len(RESULTS)} comparisons: {n('PASS')} pass, {n('MISS')} miss, {n('FIT')} fits. Run time {time.time()-START:.0f} s")
