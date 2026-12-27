"""Design evidence for docs/simulation/01-orbital-mechanics.md. This is not game code.

It reproduces the worked numbers in that document and runs every validation case marked
"checked". Each case prints: identifier, computed value, published or reference value, error,
tolerance, and PASS, MISS or FIT. A FIT is a case whose input or tolerance was chosen after its
answer was known; it is reported and never counted as a pass. Only the Python standard library,
numpy and scipy are used.

Flight data embedded below (Artemis I, Moon, Sun) are JPL Horizons vectors, geocentric, ecliptic
of J2000, TDB. Lunar gravity coefficients are GRAIL model GL0660B to degree 26, from the PDS.
"""
import math
import time
from datetime import datetime

import numpy as np
from numpy.polynomial import chebyshev as Ch
from scipy.integrate._ivp import dop853_coefficients as dc
from scipy.optimize import brentq

START = time.time()
RESULTS = []


def head(s):
    print(f"\n=== {s}  [{time.time() - START:.1f} s]")


def verdict(ident, ok, fit):
    v = "MISS" if not ok else ("FIT" if fit else "PASS")
    RESULTS.append((ident, v))
    return v


def case(ident, what, got, ref, tol, unit="", rel=True, src="", fit=False):
    """tol is relative when rel is True, otherwise absolute, in the unit shown"""
    err = (got - ref) / abs(ref) if rel else got - ref
    es = f"{100 * err:+.3g}%" if rel else f"{err:+.4g} {unit}"
    ts = f"{100 * tol:g}%" if rel else f"{tol:g} {unit}"
    print(f"{ident:9s} {what}: computed {got:.7g} {unit}, reference {ref:.7g} {unit} {src}, "
          f"error {es}, tolerance {ts}: {verdict(ident, abs(err) <= tol, fit)}")


def band(ident, what, got, lo, hi, unit="", src="", fit=False):
    print(f"{ident:9s} {what}: computed {got:.6g} {unit}, reference {lo:g} to {hi:g} {unit} {src}: "
          f"{verdict(ident, lo <= got <= hi, fit)}")


# ---------------------------------------------------------------- constants (reference/constants.md)
AU = 149597870700.0
C_L = 299792458.0
S0 = 1361.0
GM_S = 132712440041.279e9
GM_E = 398600.435507e9
GM_M = 4902.800118e9
GM_EM = 403503.235625e9
GM = {"Mercury": 22031.868551e9, "Venus": 324858.592e9, "Earth": GM_E, "Mars": 42828.375816e9,
      "Jupiter": 126712764.1e9, "Saturn": 37940584.8418e9, "Uranus": 5794556.4e9, "Neptune": 6836527.10058e9}
R_E = 6378136.6
R_M = 1737.4e3
EPS = math.radians(84381.412 / 3600)
W_E = 2 * math.pi / (0.99726968 * 86400)
DAY = 86400.0
CY = 36525 * DAY
JZ = (1.0826262e-3, -2.5324e-6, -1.6199e-6)   # Earth J2, J3, J4, converted from the EGM2008 file
CE, SE = math.cos(EPS), math.sin(EPS)
ECL2EQ = np.array([[1, 0, 0], [0, CE, -SE], [0, SE, CE]])


def nrm(a):
    return math.sqrt(float(a @ a))


def jd(*a):
    return (datetime(*a) - datetime(2000, 1, 1, 12)).total_seconds() / DAY + 2451545.0


# ---------------------------------------------------------------- integrators
A_ = [dc.A[s, :s].copy() for s in range(16)]
B_, C_, E3_, E5_, D_ = dc.B, dc.C, dc.E3, dc.E5, dc.D


def dop_step(f, t, y, k1, h):
    """one Dormand-Prince 8(5,3) step; returns new state and the 13 stage derivatives"""
    K = np.empty((13, len(y)))
    K[0] = k1
    for s in range(1, 12):
        K[s] = f(t + C_[s] * h, y + h * (A_[s] @ K[:s]))
    yn = y + h * (B_ @ K[:12])
    K[12] = f(t + h, yn)
    return yn, K


def dop_fixed(f, t0, y0, h, n):
    y = np.array(y0, float)
    k = f(t0, y)
    for i in range(n):
        y, K = dop_step(f, t0 + i * h, y, k, h)
        k = K[12]
    return y


class Stat:
    ev = ns = nr = 0


def coast(f, t0, y0, t1, tol=1e-3, tolv=None, out=None, h0=10.0, hmax=1e30, gfun=None):
    """ORB-M4: adaptive DOP853. Per-step tolerance tol on position (m) and tol*sqrt(g/r) on velocity.
    gfun(t,y) returns that rate; a fixed tolv overrides it."""
    y = np.array(y0, float)
    t, d = t0, (1.0 if t1 > t0 else -1.0)
    k = f(t, y)
    h, st = h0, Stat()
    st.ev, st.ns, st.nr = 1, 0, 0
    end = abs(t1 - t0) * 1e-14 + 1e-12
    while (t1 - t) * d > end:
        hh = min(h, hmax, abs(t1 - t))
        yn, K = dop_step(f, t, y, k, d * hh)
        st.ev += 12
        if gfun is not None:
            tp = max(tol, 1e-14 * nrm(y[:3]))
            tv = tp * gfun(t, y)
        else:
            tp, tv = tol, tolv
        sc = np.array([tp, tp, tp, tv, tv, tv])
        e5, e3 = (E5_ @ K) / sc, (E3_ @ K) / sc
        n5, n3 = float(e5 @ e5), float(e3 @ e3)
        den = n5 + 0.01 * n3
        err = hh * n5 / math.sqrt(6 * den) if den > 0 else 0.0
        x = math.sqrt(math.sqrt(math.sqrt(err)))      # err**(1/8) with three square roots
        fac = 4.0 if x < 0.225 else 0.9 / x
        if err <= 1:
            t, y, k = t + d * hh, yn, K[12]
            st.ns += 1
            if out is not None:
                out.append((t, y, k))
            h = hh * fac if (hh >= min(h, hmax) or fac < 1) else h
        else:
            st.nr += 1
            h = hh * max(0.25, fac)
    return y, st


def dense(f, t, y0, y1, K, h):
    """7th-order interpolant of a DOP853 step (three extra evaluations)"""
    KX = np.empty((16, len(y0)))
    KX[:13] = K
    for s in range(13, 16):
        KX[s] = f(t + C_[s] * h, y0 + h * (A_[s] @ KX[:s]))
    dy = y1 - y0
    F = np.empty((7, len(y0)))
    F[0], F[1], F[2] = dy, h * K[0] - dy, 2 * dy - h * (K[12] + K[0])
    F[3:] = h * (D_ @ KX)

    def at(x):
        y = np.zeros(len(y0))
        for i, c in enumerate(F[::-1]):
            y = (y + c) * (x if i % 2 == 0 else 1 - x)
        return y + y0
    return at


def rk4_run(f, y, h, n):
    t = 0.0
    for _ in range(n):
        a = f(t, y); b = f(t + h / 2, y + h / 2 * a); c = f(t + h / 2, y + h / 2 * b); d = f(t + h, y + h * c)
        y = y + h / 6 * (a + 2 * b + 2 * c + d)
        t += h
    return y


# ---------------------------------------------------------------- two-body helpers
def kepler_f(mu):
    def f(t, y):
        r2 = y[0] * y[0] + y[1] * y[1] + y[2] * y[2]
        g = -mu / (r2 * math.sqrt(r2))
        return np.array([y[3], y[4], y[5], g * y[0], g * y[1], g * y[2]])
    return f


def kepler_exact(y0, dt, mu):
    r0, v0 = y0[:3], y0[3:]
    r = nrm(r0)
    a = 1 / (2 / r - (v0 @ v0) / mu)
    n = math.sqrt(mu / a ** 3)
    s0, c0 = (r0 @ v0) / math.sqrt(mu * a), 1 - r / a
    M = n * dt
    E, lo, hi = M, M - 2.0, M + 2.0            # Newton kept inside a bracket: safe for any eccentricity below 1
    for _ in range(60):
        F = E - c0 * math.sin(E) + s0 * (1 - math.cos(E)) - M
        if F > 0:
            hi = E
        else:
            lo = E
        En = E - F / (1 - c0 * math.cos(E) + s0 * math.sin(E))
        if not lo < En < hi:
            En = (lo + hi) / 2
        if abs(En - E) <= 1e-16 * abs(E):
            break
        E = En
    f, g = 1 - a / r * (1 - math.cos(E)), dt - (E - math.sin(E)) / n
    rr = f * r0 + g * v0
    rm = nrm(rr)
    fd, gd = -math.sqrt(mu * a) / (rm * r) * math.sin(E), 1 - a / rm * (1 - math.cos(E))
    return np.concatenate([rr, fd * r0 + gd * v0])


def state(rp, ra, inc, mu, node=0.0, argp=0.0):
    """periapsis state"""
    e = (ra - rp) / (ra + rp)
    v = math.sqrt(mu * (1 + e) / rp)
    cO, sO, ci, si, cw, sw = math.cos(node), math.sin(node), math.cos(inc), math.sin(inc), math.cos(argp), math.sin(argp)
    P = np.array([cO * cw - sO * sw * ci, sO * cw + cO * sw * ci, sw * si])
    Q = np.array([-cO * sw - sO * cw * ci, -sO * sw + cO * cw * ci, cw * si])
    return np.concatenate([rp * P, v * Q])


def grate(mu):
    return lambda t, y: math.sqrt(mu / nrm(y[:3]) ** 3)


# ---------------------------------------------------------------- low-precision Sun, Moon, planets (test inputs only)
def moon_ecl(T):
    """geocentric Moon, ecliptic J2000, km; truncated series, about 150 km accuracy (checked below)"""
    r = np.pi / 180
    q = r / 3600
    s, c = np.sin, np.cos
    L0 = (218.31617 + 481267.88088 * T - 1.3972 * T) * r
    l, lp = (134.96292 + 477198.86753 * T) * r, (357.52543 + 35999.04944 * T) * r
    F, d = (93.27283 + 483202.01873 * T) * r, (297.85027 + 445267.11135 * T) * r
    dl = (22640 * s(l) + 769 * s(2 * l) - 4586 * s(l - 2 * d) + 2370 * s(2 * d) - 668 * s(lp) - 412 * s(2 * F)
          - 212 * s(2 * l - 2 * d) - 206 * s(l + lp - 2 * d) + 192 * s(l + 2 * d) - 165 * s(lp - 2 * d)
          + 148 * s(l - lp) - 125 * s(d) - 110 * s(l + lp) - 55 * s(2 * F - 2 * d)) * q
    S = F + dl + (412 * s(2 * F) + 541 * s(lp)) * q
    b = (18520 * s(S) - 526 * s(F - 2 * d) + 44 * s(l + F - 2 * d) - 31 * s(-l + F - 2 * d) - 25 * s(-2 * l + F)
         - 23 * s(lp + F - 2 * d) + 21 * s(-l + F) + 11 * s(-lp + F - 2 * d)) * q
    R = (385000 - 20905 * c(l) - 3699 * c(2 * d - l) - 2956 * c(2 * d) - 570 * c(2 * l) + 246 * c(2 * l - 2 * d)
         - 205 * c(lp - 2 * d) - 171 * c(l + 2 * d) - 152 * c(l + lp - 2 * d))
    lam = L0 + dl
    return np.array([R * c(lam) * c(b), R * s(lam) * c(b), R * s(b)])


def sun_ecl(T):
    r = np.pi / 180
    M = (357.5256 + 35999.049 * T) * r
    lam = (282.94 + 0.3225 * T) * r + M + (6892 * np.sin(M) + 72 * np.sin(2 * M)) * r / 3600
    R = (149.619 - 2.499 * np.cos(M) - 0.021 * np.cos(2 * M)) * 1e6
    return np.array([R * np.cos(lam), R * np.sin(lam), 0 * R])


ELEM = {  # JPL approximate elements 1800-2050: a, e, I, L, long. of perihelion, node, each with rate per century
    "EMB": (1.00000261, .00000562, .01671123, -.00004392, -.00001531, -.01294668, 100.46457166, 35999.37244981,
            102.93768193, .32327364, 0., 0.),
    "Mars": (1.52371034, .00001847, .09339410, .00007882, 1.84969142, -.00813131, -4.55343205, 19140.30268499,
             -23.94362959, .44441088, 49.55953891, -.29257343)}


def planet(name, j):
    T = (j - 2451545) / 36525
    q = ELEM[name]
    a, e, I, L, w, O = [q[2 * k] + q[2 * k + 1] * T for k in range(6)]
    a *= AU
    M = math.radians((L - w) % 360)
    E = M + e * math.sin(M)
    for _ in range(8):
        E -= (E - e * math.sin(E) - M) / (1 - e * math.cos(E))
    n, b = math.sqrt(GM_S / a ** 3), a * math.sqrt(1 - e * e)
    Ed = n / (1 - e * math.cos(E))
    o, O, I = math.radians(w - O), math.radians(O), math.radians(I)
    co, so, cO, sO, ci, si = math.cos(o), math.sin(o), math.cos(O), math.sin(O), math.cos(I), math.sin(I)
    R = np.array([[co * cO - so * sO * ci, -so * cO - co * sO * ci], [co * sO + so * cO * ci, -so * sO + co * cO * ci],
                  [so * si, co * si]])
    return (R @ np.array([a * (math.cos(E) - e), b * math.sin(E)]),
            R @ np.array([-a * math.sin(E) * Ed, b * math.cos(E) * Ed]))


# ================================================================ V1: integrators against closed-form two-body
head("ORB-V1, V2  integrators against the closed-form two-body solution")
kE = kepler_f(GM_E)
a0 = R_E + 400e3
leo = state(a0, a0 + 1.0, 0.9, GM_E)
exact = kepler_exact(leo, DAY, GM_E)


def verlet(y0, h, n, mu):
    """ORB-M3: kick-drift-kick, pure Python scalars"""
    x, y, z, vx, vy, vz = map(float, y0)
    s = math.sqrt
    r2 = x * x + y * y + z * z
    g = -mu / (r2 * s(r2))
    hh = h / 2
    for _ in range(n):
        vx += hh * g * x; vy += hh * g * y; vz += hh * g * z
        x += h * vx; y += h * vy; z += h * vz
        r2 = x * x + y * y + z * z
        g = -mu / (r2 * s(r2))
        vx += hh * g * x; vy += hh * g * y; vz += hh * g * z
    return np.array([x, y, z, vx, vy, vz])


print("LEO 400 km, 1 day. Position error in m against step size:")
vv = {}
for h in (20., 10., 5., 2., 1.):
    vv[h] = nrm(verlet(leo, h, int(DAY / h), GM_E)[:3] - exact[:3])
    print(f"  Verlet  h={h:5.1f} s  evals {int(DAY / h):6d}  error {vv[h]:.4g}")
v10ms = vv[1.] * 0.01 ** 2
print(f"  Verlet  h= 0.01 s  extrapolated by h^2 from h=1 s: {v10ms:.4g} m per day (observed order "
      f"{math.log2(vv[20.] / vv[10.]):.3f}, {math.log2(vv[2.] / vv[1.]):.3f})")
P = 2 * math.pi * math.sqrt(a0 ** 3 / GM_E)
n1 = int(round(600 / 0.01))
print(f"  Verlet  h= 0.01 s  measured over 600 s: {nrm(verlet(leo, 0.01, n1, GM_E)[:3] - kepler_exact(leo, 600., GM_E)[:3]):.3g} m")
for h in (60., 30., 10.):
    print(f"  RK4     h={h:5.1f} s  evals {int(4 * DAY / h):6d}  error {nrm(rk4_run(kE, leo, h, int(DAY / h))[:3] - exact[:3]):.4g}")
for h in (480., 300., 180., 120., 60.):
    print(f"  DOP853  h={h:5.1f} s  evals {int(12 * DAY / h):6d}  error {nrm(dop_fixed(kE, 0, leo, h, int(DAY / h))[:3] - exact[:3]):.4g}")
print("Adaptive DOP853, tolerance per step on position; velocity tolerance = position tolerance x sqrt(mu/r^3):")
gto = state(R_E + 250e3, 42164e3, 0.5, GM_E)
adapt = {}
for nm, y0, T in (("LEO", leo, DAY), ("GTO", gto, 3 * DAY)):
    ex = kepler_exact(y0, T, GM_E)
    for tol in (1., 1e-1, 1e-2, 1e-3, 1e-4):
        y, st = coast(kE, 0, y0, T, tol, gfun=grate(GM_E))
        adapt[nm, tol] = nrm(y[:3] - ex[:3])
        print(f"  {nm} {T / DAY:.0f} d  tol {tol:7.0e} m  steps {st.ns:4d} rejected {st.nr:3d} evals {st.ev:5d}  "
              f"mean step {T / st.ns:6.0f} s  error {adapt[nm, tol]:.3g} m")
case("ORB-V1a", "Coast integrator, LEO 1 day", adapt["LEO", 1e-3], 0., 1.0, "m", rel=False, src="closed form")
case("ORB-V1b", "Coast integrator, GTO 3 days", adapt["GTO", 1e-3], 0., 10.0, "m", rel=False, src="closed form")
case("ORB-V1c", "Live integrator, LEO 1 day at 10 ms", v10ms, 0., 1.0, "m", rel=False, src="closed form")


# ---------------------------------------------------------------- perturbed Earth model
def zonal(r, Js=JZ):
    """zonal perturbation only; r has shape (3,) or (3,K)"""
    rm = np.sqrt((r * r).sum(0))
    u = r[2] / rm
    P0, P1, d0, d1, q = 1., u, 0., 1., R_E / rm
    qn, sr, sz = q, 0., 0.
    for n in range(2, len(Js) + 2):
        P2 = ((2 * n - 1) * u * P1 - (n - 1) * P0) / n
        d2 = d0 + (2 * n - 1) * P1
        qn = qn * q
        sr = sr + Js[n - 2] * qn * ((n + 1) * P2 + u * d2)
        sz = sz + Js[n - 2] * qn * d2
        P0, P1, d0, d1 = P1, P2, d1, d2
    k = GM_E / rm ** 2
    g = k * sr * r / rm
    g[2] -= k * sz
    return g


def zonal_pot(r, Js=JZ):
    rm = nrm(r)
    u = r[2] / rm
    P = [1., u]
    for n in range(2, len(Js) + 2):
        P.append(((2 * n - 1) * u * P[-1] - (n - 1) * P[-2]) / n)
    return -GM_E / rm * (1 - sum(J * (R_E / rm) ** (n + 2) * P[n + 2] for n, J in enumerate(Js)))


def fz(t, y, Js=JZ):
    r = y[:3]
    r2 = float(r @ r)
    return np.concatenate([y[3:], -GM_E * r / (r2 * math.sqrt(r2)) + zonal(r, Js)])


y, st = coast(fz, 0, leo, DAY, gfun=grate(GM_E))
E0, E1 = [0.5 * (s[3:] @ s[3:]) + zonal_pot(s[:3]) for s in (leo, y)]
H0, H1 = [s[0] * s[4] - s[1] * s[3] for s in (leo, y)]
case("ORB-V2a", "energy change over 1 day, J2 to J4", (E1 - E0) / abs(E0), 0., 1e-9, "relative", rel=False)
case("ORB-V2b", "polar angular momentum change over 1 day", (H1 - H0) / abs(H0), 0., 1e-9, "relative", rel=False)

# ================================================================ dense output, events
head("ORB-V3  event finding on the dense output")
worst = 0.
tb, yb = 0., gto
kb = kE(0, yb)
o = []
coast(kE, 0, gto, 2.2e5, gfun=grate(GM_E), out=o)
apsides = []
for (t1, y1, k1) in o:
    h = t1 - tb
    yn, K = dop_step(kE, tb, yb, kb, h)
    at = dense(kE, tb, yb, yn, K, h)
    for x in (0.25, 0.5, 0.75):
        worst = max(worst, nrm(at(x)[:3] - kepler_exact(yb, x * h, GM_E)[:3]))
    g0, g1 = yb[:3] @ yb[3:], yn[:3] @ yn[3:]
    if tb > 1000 and g0 * g1 < 0:
        lo, hi = 0., 1.
        for _ in range(44):
            m = (lo + hi) / 2
            q = at(m)
            if (q[:3] @ q[3:]) * g0 > 0:
                lo = m
            else:
                hi = m
        apsides.append(tb + lo * h)
    tb, yb, kb = t1, y1, k1
Pg = 2 * math.pi * math.sqrt(((R_E + 250e3 + 42164e3) / 2) ** 3 / GM_E)
ee = max(abs(t - Pg * (i + 1) / 2) for i, t in enumerate(apsides))
print(f"  worst interpolation error inside a step, GTO: {worst:.3g} m; {len(apsides)} apsides found")
case("ORB-V3", "apsis time error, GTO", ee, 0., 1e-3, "s", rel=False, src="closed form")

# ================================================================ published orbit rates
head("ORB-V4 to V6  Sun-synchronous, Molniya, geostationary")


def brouwer(a, e, i, J2=JZ[0], J4=JZ[2]):
    """secular rates (rad/s) of mean anomaly, argument of perigee, node; Brouwer 1959, first and second order"""
    t = math.sqrt(1 - e * e)
    th = math.cos(i)
    n = math.sqrt(GM_E / a ** 3)
    g2, g4 = 0.5 * J2 * (R_E / a) ** 2 / t ** 4, -3 / 8 * J4 * (R_E / a) ** 4 / t ** 8
    t2, t4 = th ** 2, th ** 4
    l = n * (1 + 1.5 * g2 * t * (3 * t2 - 1) + 3 / 32 * g2 ** 2 * t * (-15 + 16 * t + 25 * t * t
             + (30 - 96 * t - 90 * t * t) * t2 + (105 + 144 * t + 25 * t * t) * t4)
             + 15 / 16 * g4 * t * e * e * (3 - 30 * t2 + 35 * t4))
    w = n * (1.5 * g2 * (5 * t2 - 1) + 3 / 32 * g2 ** 2 * (-35 + 24 * t + 25 * t * t + (90 - 192 * t - 126 * t * t) * t2
             + (385 + 360 * t + 45 * t * t) * t4)
             + 5 / 16 * g4 * (21 - 9 * t * t + (-270 + 126 * t * t) * t2 + (385 - 189 * t * t) * t4))
    O = n * (-3 * g2 * th + 3 / 8 * g2 ** 2 * ((-5 + 12 * t + 9 * t * t) * th + (-35 - 36 * t - 5 * t * t) * th ** 3)
             + 1.25 * g4 * (5 - 3 * t * t) * th * (3 - 7 * t2))
    return l, w, O


def hvec(y):
    return np.cross(y[:3], y[3:])


def he(y, mu):
    h = hvec(y)
    return h, np.cross(y[3:], h) / mu - y[:3] / nrm(y[:3])


def sma(y, mu):
    return 1 / (2 / nrm(y[:3]) - (y[3:] @ y[3:]) / mu)


def mean_of(f, t, y, mu=GM_E, K=64):
    """ORB-M9 entry map: Hann-weighted average of osculating h, e, a over two revolutions centred on t"""
    P = 2 * math.pi * math.sqrt(sma(y, mu) ** 3 / mu)
    dt, acc, W = P / K, np.zeros(7), 0.
    for sg in (1, -1):
        yy = y
        for j in range(K):
            w = 0.5 * (1 + math.cos(math.pi * j / K)) * (0.5 if j == 0 else 1)
            h, e = he(yy, mu)
            acc += w * np.concatenate([h, e, [sma(yy, mu)]])
            W += w
            yy, _ = coast(f, t + sg * j * dt, yy, t + sg * (j + 1) * dt, 1e-2, gfun=grate(mu), h0=dt)
    return acc / W


def node_of(h):
    return math.atan2(h[0], -h[1])


need = 2 * math.pi / (365.2422 * DAY)
i705 = brentq(lambda i: brouwer(R_E + 705e3, 0.0011, i)[2] - need, 1.6, 1.9)
case("ORB-V4", "Sun-synchronous inclination at 705 km", math.degrees(i705), 98.2, 0.1, "deg", rel=False, src="NASA, Landsat 8")
y0 = state(R_E + 705e3, R_E + 705e3 + 10, i705, GM_E)
m0 = mean_of(fz, 0, y0)
y1, st = coast(fz, 0, y0, 10 * DAY, gfun=grate(GM_E))
m1 = mean_of(fz, 10 * DAY, y1)
rate = math.degrees(node_of(m1[:3]) - node_of(m0[:3])) / 10
rb = math.degrees(brouwer(m0[6], 0.001, math.acos(m0[2] / nrm(m0[:3])))[2]) * DAY
print(f"  Brouwer rate against integration, start at 705 km (averaged semi-major axis {(m0[6] - R_E) / 1e3:.1f} km above the equator): "
      f"integrated {rate:.6f} deg/day, Brouwer {rb:.6f}; Sun-synchronous needs {math.degrees(need) * DAY:.6f} at an averaged 705 km")
icrit = brentq(lambda i: brouwer(26560e3, 0.72, i)[1], 1.0, 1.2)
case("ORB-V5", "critical inclination, 12 h Molniya orbit", math.degrees(icrit), 63.4, 0.1, "deg", rel=False, src="arccos(1/sqrt 5) = 63.435")


def third(r, s, mu):
    d = s - r
    return mu * (d / nrm(d) ** 3 - s / nrm(s) ** 3)


def geo_drift(year, h=10800.):
    T0 = (year - 2000) / 100

    def f(t, y):
        T = T0 + t / CY
        r = y[:3]
        g = -GM_E * r / nrm(r) ** 3 + zonal(r) + third(r, ECL2EQ @ moon_ecl(T) * 1e3, GM_M) + third(r, ECL2EQ @ sun_ecl(T) * 1e3, GM_S)
        return np.concatenate([y[3:], g])
    a = 42164.17e3
    y = dop_fixed(f, 0, np.array([a, 0, 0, 0, math.sqrt(GM_E / a), 0]), h, int(365.25 * DAY / h))
    q = hvec(y)
    return math.degrees(math.atan2(math.hypot(q[0], q[1]), q[2]))


lo, hi = geo_drift(1997.0), geo_drift(2006.3)
print(f"  inclination after one year from an equatorial start: 1997 {lo:.3f} deg, 2006 {hi:.3f} deg")
case("ORB-V6a", "GEO inclination drift, lunar node minimum", lo, 0.75, 0.05, "deg/yr", rel=False)
case("ORB-V6b", "GEO inclination drift, lunar node maximum", hi, 0.95, 0.05, "deg/yr", rel=False)
v_geo = math.sqrt(GM_E / 42164.17e3)
print(f"  north-south station keeping: {2 * v_geo * math.sin(math.radians(lo) / 2):.1f} to {2 * v_geo * math.sin(math.radians(hi) / 2):.1f} m/s per year")

# ================================================================ lunar gravity
head("ORB-V7, V8  lunar gravity: GRAIL GL0660B to degree 26")
PACK = """
-908808300 0 1232 10131 346738000 -2489 -31974670 0 263680500 54545200 141715300 48779630 122749500 -17743960
32348050 0 -60134610 16643280 -71161850 -67770370 -13500160 -134450000 -60070200 39265930 -2237867 0 -10116180 -41189160
43995220 10571210 4661734 86988940 27541670 676223 31108370 -27545690 38184260 0 15282700 -25995950 -43973020 -21676940
-33175450 -34274190 3411889 -40580430 14543670 -103418000 -46842640 72299050 55933980 0 74716810 -1197444 -6501389 24111110
5994214 23573260 -8436988 7565123 -2068083 10693060 -10653380 11004670 -18202960 -16000270 23468280 0 41710 10980340
30093210 19305600 -18890510 9544792 34086840 -5282614 -12480470 29185630 -16604650 -21146760 -15096490 32688840
-24856470 21164120 -35309130 0 18669670 810391 19278100 -13875650 -19924140 22017580 -18844430 -14257880 -15625160 -35246770
-21272620 -30026380 -39147880 -1068082 -13119980 -22033870 -9383977 24882010 -10692990 0 8415984 -9540725 3572467 -2651198
4841962 6688233 -35729690 15789330 6996869 -3145803 -1273062 -20953020 -39986490 -9107299 -35594270 28488710
-47531420 -515264 9478912 -17193730 -8852081 0 -194639 6142508 6995149 -19680420 4084183 7362545 -10867700 21908660
503449 25880300 5243052 -13670120 -845234 -28410840 -20952660 -3829099 -23349560 2526624 -46805520 -1735271 -28888470 -17463220
-20122610 0 -7068804 16477850 -1052079 15078310 8556892 -40589550 8130134 -3446225 2084 8936209 10890650 5452447
21399950 -9675606 3985505 -22065580 -13451750 10950060 -30754950 -12739120 -9818291 -3284486 3027759 12469380
2564830 0 13544700 -766668 -34252300 3839730 -4333590 -14563100 7772610 -5819350 -11863400 10213400 -276886 13842300
-1621210 -6726550 -2922780 -12105100 -1699710 5274950 -6742720 4529010 -13057000 4390730 -5743850 -15223300 24993300 -26687700
4922510 0 5654280 -6821060 3644200 3552070 5578940 1680040 -3905320 -25820600 -7823970 -2160140 -6096140 18622800
-5154260 11615200 3061490 4414620 804918 -16380500 -7782040 5930140 -19284900 19372300 -14485500 -5394610 -3214190 -10177900
-6134950 10711000 -2280880 0 -7975300 3536160 -540146 7446580 -13782400 -6307010 -9560620 -13233700 77360 -8933960
-644371 -3306800 11252900 14894100 13151100 18865700 -852233 -10116300 -601303 4227380 -14262800 -15024300 -17672100 -4717700
-4049360 3095260 8234570 5614490 5483300 7778670 5568500 0 1155900 8252530 14552300 76535 -1942710 5233330 6859500 3124430
7634200 -6484860 7298070 -7280760 -2807050 -5804010 237164 3200880 -7806860 -8233690 2272120 335476 -3314630 7721820
-12941700 9158550 -1798940 -1629920 -6798750 1776190 -3647860 -10157900 -9053760 -9187780 -10330300 0 5020170 762605
-2907250 -8725800 -267783 -5022620 12851200 20375400 1906690 -6042790 7212370 -12458600 -12987800 -15562600 -2114630 -4704510
3282120 13716300 4162950 6137190 11439600 -2020130 9594790 1795520 -397203 -2222920 4031190 3045620 -643474 -5045800
-3169690 -2515400 -3807310 15047000 -5203200 0 3604160 268424 -3166200 -7261190 9952270 4326630 -8030570 10913200
-5193030 731889 -17013100 7339110 -2183170 -11337200 4445920 2868010 5507230 -6374060 3581940 -5501080 4212840 -12979900
8308600 2347530 -12158300 -1001700 611045 -11320500 2432040 -10844500 8988100 -2135920 12300100 -4712570 -2096970 -2851260
2156550 0 -5912410 1313170 1730030 -3717830 -6319790 9766100 -9934930 -10539000 -2584450 14832600 1587050 3800680
12234500 4911490 6512050 8666830 -653867 -4222200 -7824270 -2259860 91969 -1752690 -1104470 -2871760 7450090 22318300
-1260520 5399010 838865 825144 -551657 6894580 -10690100 -18686800 11238300 -216886 6020700 3653190 3355620 0
-1970540 -3825710 8127960 34112 6352120 -2654910 4635540 -4888540 2189820 -3031490 -1913150 3299430 -6759460 -7314870
2345670 692761 -3846570 1098740 3259840 488968 2453010 11294300 1311270 -9832390 8304780 6176540 -1462290 828366
-3247090 919943 9283440 -6115930 7932550 -11850500 8449750 -341966 -2172390 3051630 -1352390 -3587680 -560143 0
377499 5530590 -13638400 -3909820 3452710 -9283200 -7638040 7418780 3333200 901517 -622952 -4021930 -3753290 6192320
-8112990 -325327 607459 -5416300 4792900 -573530 -3149710 -1730800 -2937660 4039520 -2713840 -1768840 -1590880 3486750
-3768460 1926550 11352200 -2920040 8691450 14667800 -1115590 -6063960 18721200 1488960 -4321000 25440900 -3341110 3240900
-841395 0 -3028740 2514730 -3629280 -901663 5907260 6582260 3559490 715679 4766980 -7716480 -2359540 1839160
3693210 6640270 1750160 -4071330 7384680 1188490 -3856750 6046480 -3651450 -7102500 -22455 402071 -3394090 2015740
-9273090 11890200 -2127180 -1768840 -6187250 4793670 -7096520 -765780 5180150 -2667070 -4981040 3254220 6666200 -5140610
-1686470 762322 3561600 6564720 -3854370 0 2835840 -8344220 4572710 -872081 -6957920 3190750 4113670 -6001300
-2263580 7308570 4021640 962525 4154980 -7767480 3487640 -3505210 10142600 723556 -6990100 1724910 296288 1583210
3164180 -4733190 -7794680 2260890 7523040 -4321320 2736340 654324 -5725430 2636120 -3306440 -3834460 -336844 3045880
-43408 -609708 -199219 3810300 -5911990 3042040 -9859930 -4888860 -10613600 2494510 39866 0 3390370 -2729050
4213850 3630480 -1046940 -9526690 5201620 1966540 470763 -1013810 -3801500 297336 3511070 1465850 5363250 2126570
-6108160 -701622 -4291190 1348480 2068830 -3809200 12048900 -416442 3326010 -3834700 8169090 -6480230 -1837420 3807260
2619250 -2137900 5849900 2515820 -9956150 -6533570 4641760 -6313520 -3492950 -1687580 2985500 1577290 1207070 7239050
-177032 -3568860 9708530 -9445470 -2157610 0 -485638 5291840 -6613670 539197 6743620 -1457360 -5790540 -709989
2006110 8101680 -2538770 3345090 6908660 9665460 -9987310 9957700 -3555520 983549 -223579 7126200 -259139 -3992650
1279290 44294 3179900 2737790 -6398450 6848460 1474210 370822 2204870 -5942500 311929 -4867900 -845688 1324580
-8187410 -1333870 -456486 -4007670 6825220 -2907780 -3387050 -7880880 9259960 -3588180 9225030 -306832 -1316310 5601560
283868 0 1639370 2222350 6585230 -1962660 1932750 6644710 3465900 2447390 603018 -7765550 -5199130 -1350480 115365 -4393250
-11406 1521520 584530 7009020 -3097490 -109185 1635500 3232910 -4246410 -7900910 1321000 4266540 -1204940 889916
441288 -2542900 -1028880 4005640 -3584970 840356 105161 2997080 -1941220 2114180 -2601090 6826640 -5301630 -5377370
-9320510 8594960 1034680 -627327 -7251330 -116930 744657 -340095 1097400 4780170
"""


def unpack():
    v = np.array(PACK.split(), float) * 1e-13
    C, Sn, k = np.zeros((27, 27)), np.zeros((27, 27)), 0
    for n in range(2, 27):
        for m in range(n + 1):
            C[n, m], Sn[n, m] = v[k], v[k + 1]
            k += 2
    assert k == len(v)
    return C, Sn


class Field:
    """ORB-M2: fully normalized Pines harmonics, no polar singularity; r is (3,K) body-fixed"""

    def __init__(s, mu, R, C, Sn, N):
        s.mu, s.R, s.N, s.C, s.S = mu, R, N, C, Sn
        M = N + 2
        s.a, s.b, s.k = [None] * M, [None] * M, [None] * M
        for n in range(1, M):
            m = np.arange(n)
            s.a[n] = np.sqrt((2 * n + 1) * (2 * n - 1) / ((n - m) * (n + m)))[:, None]
            s.k[n] = np.sqrt((n - m) * (n + m + 1.) * np.where(m == 0, .5, 1.))[:, None]
            if n > 1:
                m = np.arange(n - 1)
                s.b[n] = np.sqrt((2 * n + 1) * (n + m - 1) * (n - m - 1) / ((n - m) * (n + m) * (2 * n - 3)))[:, None]
        s.d = [1., math.sqrt(3.)] + [math.sqrt((2 * k + 1) / (2 * k)) for k in range(2, M)]

    def acc(s, r):
        rm = np.sqrt((r * r).sum(0))
        X, Y, u = r / rm
        P, N = len(rm), s.N
        pw = np.empty((N + 2, P), complex)
        pw[0] = 1
        for m in range(1, N + 2):
            pw[m] = pw[m - 1] * (X + 1j * Y)
        c, q = pw.real, pw.imag
        z = np.zeros((1, P))
        cm, qm = np.vstack([z, c[:-1]]), np.vstack([z, q[:-1]])
        q0 = s.R / rm
        rho, H2, H1 = q0, z, np.ones((1, P))
        a1 = a2 = a3 = a4 = 0.
        for n in range(1, N + 1):
            H = np.empty((n + 1, P))
            H[n] = s.d[n] * H1[n - 1]
            H[:n] = s.a[n] * u * H1
            if n > 1:
                H[:n - 1] -= s.b[n] * H2
                rho = rho * q0
                Cn, Sn, mm = s.C[n, :n + 1, None], s.S[n, :n + 1, None], np.arange(n + 1)[:, None]
                Dn = Cn * c[:n + 1] + Sn * q[:n + 1]
                En, Fn = Cn * cm[:n + 1] + Sn * qm[:n + 1], Sn * cm[:n + 1] - Cn * qm[:n + 1]
                dP = np.zeros((n + 1, P))
                dP[:n] = s.k[n] * H[1:]
                mH = mm * H
                a1, a2, a3 = a1 + rho * (mH * En).sum(0), a2 + rho * (mH * Fn).sum(0), a3 + rho * (dP * Dn).sum(0)
                a4 = a4 - rho * (((n + 1 + mm) * H + u * dP) * Dn).sum(0)
            H2, H1 = H1, H
        k = s.mu / (rm * rm)
        return k * np.array([a1 + X * a4, a2 + Y * a4, a3 + u * a4])


def moon_rot(d):
    """ICRF to lunar mean-Earth body-fixed axes, main terms of the IAU 2009 model, which the 2015 report leaves in place; d in days TDB from J2000"""
    r, T, s, c = math.radians, d / 36525, math.sin, math.cos
    E1, E2, E3 = r(125.045 - 0.0529921 * d), r(250.089 - 0.1059842 * d), r(260.008 + 13.0120009 * d)
    E4, E5 = r(176.625 + 13.3407154 * d), r(357.529 + 0.9856003 * d)
    al = r(269.9949 + 0.0031 * T - 3.8787 * s(E1) - 0.1204 * s(E2) + 0.07 * s(E3) - 0.0172 * s(E4))
    de = r(66.5392 + 0.0130 * T + 1.5419 * c(E1) + 0.0239 * c(E2) - 0.0278 * c(E3) + 0.0068 * c(E4))
    W = r(38.3213 + 13.17635815 * d - 1.4e-12 * d * d + 3.5610 * s(E1) + 0.1208 * s(E2) - 0.0642 * s(E3)
          + 0.0158 * s(E4) + 0.0252 * s(E5))
    Z = np.array([c(de) * c(al), c(de) * s(al), s(de)])
    N = np.array([-s(al), c(al), 0.])
    X = c(W) * N + s(W) * np.cross(Z, N)
    return np.array([X, np.cross(Z, X), Z])


CM, SM = unpack()
RG = 1738e3
sig = [math.sqrt((CM[n] ** 2 + SM[n] ** 2).sum() / (2 * n + 1)) * n * n for n in range(10, 27)]
print(f"  Kaula constant of the real field, degrees 10 to 26: {np.mean(sig):.2e}")
sub = []
for d in range(-10000, -8000, 5):
    b = moon_rot(d) @ (-(ECL2EQ @ moon_ecl(d / 36525)))
    sub.append((math.degrees(math.atan2(b[1], b[0])), math.degrees(math.asin(b[2] / nrm(b)))))
sub = np.array(sub)
print(f"  lunar orientation check: sub-Earth longitude mean {sub[:, 0].mean():.3f}, range +/-{abs(sub[:, 0]).max():.2f} deg; "
      f"latitude range +/-{abs(sub[:, 1]).max():.2f} deg")
LRO = np.array([  # JPL Horizons, Lunar Reconnaissance Orbiter, Moon-centred ICRF, TDB, km and km/s
    [2455936.5, 39.0944, 672.6208, -1635.3969, 1.700929141, -0.017277629, 0.035167655],
    [2455936.583333333, 126.6503, 671.1382, -1631.6436, 1.697105779, -0.048864819, 0.109562948],
    [2455936.75, 300.4384, 663.2442, -1613.0058, 1.677288036, -0.111495882, 0.256860300],
    [2455937.0, 554.6817, 639.5430, -1557.5269, 1.618326353, -0.202665790, 0.471572429],
    [2455937.5, 1022.3794, 552.6163, -1352.0602, 1.404545486, -0.368579307, 0.861636674]])


def f_moon(F, d0):
    def f(t, y):
        d = d0 + t / DAY
        r = y[:3]
        g = -GM_M * r / nrm(r) ** 3
        if F is not None:
            R = moon_rot(d)
            g = g + R.T @ F.acc((R @ r)[:, None])[:, 0]
        me = -(ECL2EQ @ moon_ecl(d / 36525)) * 1e3
        g = g + third(r, me, GM_E) + third(r, me + ECL2EQ @ sun_ecl(d / 36525) * 1e3, GM_S)
        return np.concatenate([y[3:], g])
    return f


print("  LRO at 31 km periapsis altitude, 10 January 2012. Prediction error in km against tracking:")
lro = {}
for N in (0, 2, 8, 14, 26):
    F = Field(GM_M, RG, CM, SM, N) if N else None
    y, t, row, ev = LRO[0, 1:] * 1e3, 0., [], 0
    f = f_moon(F, LRO[0, 0] - 2451545)
    for q in LRO[1:]:
        t1 = (q[0] - LRO[0, 0]) * DAY
        y, st = coast(f, t, y, t1, 1e-1, gfun=grate(GM_M))
        ev += st.ev
        t = t1
        row.append(nrm(y[:3] / 1e3 - q[1:4]))
    lro[N] = row
    print(f"    degree {N:2d}: 2 h {row[0]:7.3f}   6 h {row[1]:7.3f}   12 h {row[2]:7.3f}   24 h {row[3]:7.3f}   ({ev} evals)")
case("ORB-V7", "LRO position after 1 revolution, degree 26", lro[26][0], 0., 0.5, "km", rel=False, src="Horizons", fit=True)


# averaged lunar model (ORB-M9) on a batch of orbits
def cr(a, b):
    return np.array([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]])


def lunar_rates(day, X, F, K=32):
    nu = np.arange(K) * 2 * math.pi / K
    cK, sK = np.cos(nu), np.sin(nu)
    h, e = X[:3], X[3:]
    hm = np.sqrt((h * h).sum(0))
    hh, em, p = h / hm, np.sqrt((e * e).sum(0)) + 1e-12, hm * hm / GM_M
    Pv = e / em
    Pv = Pv - (Pv * hh).sum(0) * hh
    Pv = Pv / np.sqrt((Pv * Pv).sum(0))
    Q = cr(hh, Pv)
    rm = p[:, None] / (1 + em[:, None] * cK)
    r = Pv[:, :, None] * (rm * cK) + Q[:, :, None] * (rm * sK)
    v = (Pv[:, :, None] * (-sK) + Q[:, :, None] * (em[:, None] + cK)) * (GM_M / hm)[:, None]
    R = moon_rot(day)
    g = (R.T @ F.acc(R @ r.reshape(3, -1))).reshape(r.shape)
    me = -(ECL2EQ @ moon_ecl(day / 36525)) * 1e3
    for s, m in ((me, GM_E), (me + ECL2EQ @ sun_ecl(day / 36525) * 1e3, GM_S)):
        d = s[:, None, None] - r
        g = g + m * (d / ((d * d).sum(0)) ** 1.5 - s[:, None, None] / nrm(s) ** 3)
    et2 = 1 - em * em
    wt = (rm * et2[:, None] / p[:, None]) ** 2 / np.sqrt(et2)[:, None] / K
    rg = cr(r, g)
    return np.vstack([(rg * wt).sum(2), ((cr(g, h[:, :, None]) + cr(v, rg)) * wt).sum(2) / GM_M])


def lunar_step(day, X, hd, F):
    h = hd * DAY
    a = lunar_rates(day, X, F)
    b = lunar_rates(day + hd / 2, X + h / 2 * a, F)
    c = lunar_rates(day + hd / 2, X + h / 2 * b, F)
    d = lunar_rates(day + hd, X + h * c, F)
    return X + h / 6 * (a + 2 * b + 2 * c + d)


F26 = Field(GM_M, RG, CM, SM, 26)
day0 = jd(1972, 4, 24, 21, 56) - 2451545
gO, gw = [x.ravel() for x in np.meshgrid(np.arange(0, 360, 60.), np.arange(0, 360, 90.))]
life = {}
for nm, hp, ha, inc, sel in (("PFS-2", 97e3, 120e3, 169., slice(None)), ("PFS-1", 100e3, 139e3, 151.7, slice(0, None, 4))):
    i, O, w = math.radians(inc), np.radians(gO[sel]), np.radians(gw[sel])
    no = len(O)
    rp, ra = R_M + hp, R_M + ha
    a, e = (rp + ra) / 2, (ra - rp) / (ra + rp)
    hb = np.array([math.sin(i) * np.sin(O), -math.sin(i) * np.cos(O), math.cos(i) + 0 * O])
    nn = np.array([np.cos(O), np.sin(O), 0 * O])
    R = moon_rot(day0)
    X = np.vstack([R.T @ (hb * math.sqrt(GM_M * a * (1 - e * e))), R.T @ ((np.cos(w) * nn + np.sin(w) * cr(hb, nn)) * e)])
    L, low = np.full(no, np.nan), np.full(no, 1e9)
    hd = 0.5
    for j in range(int(60 / hd)):
        X = lunar_step(day0 + j * hd, X, hd, F26)
        em = np.sqrt((X[3:] ** 2).sum(0))
        per = (X[:3] ** 2).sum(0) / GM_M / (1 + em) - R_M
        low = np.minimum(low, per)
        L[np.isnan(L) & (per < 0)] = (j + 1) * hd
        X[3:, per < 0] *= 0.97            # already impacted: keep numbers finite
    life[nm] = L
    print(f"  {nm}-like orbit, {no} orientations, 60 days: impacts {np.isfinite(L).sum()}, "
          + (f"lifetime {np.nanmin(L):.0f} to {np.nanmax(L):.0f} days, median {np.nanmedian(L):.0f}" if np.isfinite(L).any()
             else f"none; lowest periapsis {low.min() / 1e3:.0f} to {low.max() / 1e3:.0f} km"))
band("ORB-V8a", "PFS-2 flown lifetime against the computed range", 35., float(np.nanmin(life["PFS-2"])), float(np.nanmax(life["PFS-2"])), "days",
     f"(median {np.nanmedian(life['PFS-2']):.0f}; {np.isfinite(life['PFS-2']).sum()} of {len(life['PFS-2'])} orientations impact)", fit=True)
case("ORB-V8b", "PFS-1 orientations that impact within 60 days", float(np.isfinite(life["PFS-1"]).sum()), 0., 0., "", rel=False, src="(flown: more than a year)")

# averaged against full integration, one orbit, degree 14 for speed
F14 = Field(GM_M, RG, CM, SM, 14)
R = moon_rot(day0)
y0 = state(R_M + 97e3, R_M + 120e3, math.radians(169.), GM_M, 1.0, 2.0)
y0 = np.concatenate([R.T @ y0[:3], R.T @ y0[3:]])
ff = f_moon(F14, day0)
m0 = mean_of(ff, 0, y0, GM_M, K=24)
y1, st = coast(ff, 0, y0, 2 * DAY, 1e-1, gfun=grate(GM_M))
m1 = mean_of(ff, 2 * DAY, y1, GM_M, K=24)
X = m0[:6].copy()[:, None]
X[:3] *= math.sqrt(m0[6] * GM_M * (1 - float((X[3:] ** 2).sum())) / float((X[:3] ** 2).sum()))
for j in range(4):
    X = lunar_step(day0 + j * 0.5, X, 0.5, F14)
pa = lambda h, e: ((h @ h) / GM_M / (1 + nrm(e)) - R_M) / 1e3
p0, p1, p2 = pa(m0[:3], m0[3:6]), pa(m1[:3], m1[3:6]), pa(X[:3, 0], X[3:, 0])
print(f"  one low lunar orbit, 2 days, degree 14: mean periapsis altitude from {p0:.2f} km to {p1:.3f} km in Coast ({st.ev} evals), {p2:.3f} km averaged (16 evals x 32 points)")
case("ORB-V8c", "averaged lunar periapsis change over 2 days", p2 - p0, p1 - p0, 0.02, "km", src="Coast")

# ================================================================ Apollo 11 translunar coast
head("ORB-V9  Apollo 11 translunar coast from the published injection state")
# SP-4029 translunar injection table: altitude 1,097,229 ft, space-fixed velocity, flight-path and heading angles,
# geocentric and geodetic latitude, longitude, C3. Altitude is taken above the reference ellipsoid (Fischer 1960
# assumed: 6,378,166 m, 1/298.3). The coast runs under Earth with J2, the Moon and the Sun.
NM, FT = 1852.0, 0.3048
A_F, F_F = 6378166.0, 1 / 298.3
alt0, v0, fpa0, hdg0 = 1097229 * FT, 35545.6 * FT, math.radians(7.367), math.radians(60.073)
latc, latd, lon0 = math.radians(9.9204), math.radians(9.983), math.radians(-164.8373)
t_tli, t_mcc = 2 * 3600 + 50 * 60 + 13.03, 26 * 3600 + 44 * 60 + 58.64
j_tli = jd(1969, 7, 16, 13, 32, 0) + t_tli / DAY                  # launch 13:32:00 UT
e2 = F_F * (2 - F_F)
Nn = A_F / math.sqrt(1 - e2 * math.sin(latd) ** 2)
r_tli = math.hypot((Nn + alt0) * math.cos(latd), (Nn * (1 - e2) + alt0) * math.sin(latd))
c3_tli = (v0 * v0 - 2 * GM_E / r_tli) / 1e6
print(f"  injection radius {r_tli / 1e3:.3f} km (geocentric latitude from it {math.degrees(math.atan2((Nn * (1 - e2) + alt0) * math.sin(latd), (Nn + alt0) * math.cos(latd))):.4f} deg, published 9.9204); "
      f"C3 {c3_tli:.4f} km2/s2; inclination {math.degrees(math.acos(math.cos(latc) * math.sin(hdg0))):.3f} deg, published 31.383")
for nm_, Rr in (("mean radius", 6371.0084e3), ("equatorial radius", R_E)):
    print(f"  for comparison, altitude read from the {nm_}: C3 {(v0 * v0 - 2 * GM_E / (Rr + alt0)) / 1e6:.4f} km2/s2")
case("ORB-V9a", "injection C3 with altitude over the ellipsoid", c3_tli, -14979133 * FT * FT / 1e6, 0.005, "km2/s2", rel=False, src="SP-4029", fit=True)
gmst = math.radians((280.46061837 + 360.98564736629 * (j_tli - 2451545.0)) % 360)
ra = gmst + lon0
up = np.array([math.cos(latc) * math.cos(ra), math.cos(latc) * math.sin(ra), math.sin(latc)])
east = np.array([-math.sin(ra), math.cos(ra), 0.])
north = np.cross(up, east)
vdir = math.sin(fpa0) * up + math.cos(fpa0) * (math.sin(hdg0) * east + math.cos(hdg0) * north)
prec = math.radians(5028.8 / 3600 * (2451545.0 - j_tli) / 36525)     # equator and equinox of date to ecliptic of J2000
PZ = np.array([[math.cos(prec), -math.sin(prec), 0], [math.sin(prec), math.cos(prec), 0], [0, 0, 1]])
TOECL = PZ @ ECL2EQ.T
pole9 = TOECL @ np.array([0., 0., 1.])
T9 = lambda t: (j_tli + (t + 40.0) / DAY - 2451545.0) / 36525        # TDB is about 40 s ahead of UT in 1969


def f_ap(t, y):
    r = y[:3]
    rm = nrm(r)
    u = (r @ pole9) / rm
    k = 1.5 * JZ[0] * GM_E * R_E ** 2 / rm ** 4
    a = -GM_E * r / rm ** 3 + k * ((5 * u * u - 1) * r / rm - 2 * u * pole9)
    return np.concatenate([y[3:], a + third(r, moon_ecl(T9(t)) * 1e3, GM_M) + third(r, sun_ecl(T9(t)) * 1e3, GM_S)])


def ap_run(dv, f=f_ap):
    y0 = np.concatenate([TOECL @ (r_tli * up), TOECL @ ((v0 + dv) * vdir)])
    y, _ = coast(f, 0., y0, t_mcc - t_tli, 1e-2, gfun=grate(GM_E))
    rm = nrm(y[:3])
    u = (y[:3] @ pole9) / rm
    return (rm - A_F * (1 - F_F * u * u)) / NM, nrm(y[3:]) / FT, math.degrees(math.asin((y[:3] @ y[3:]) / (rm * nrm(y[3:]))))


h9, v9, g9 = ap_run(0.)
h9k = ap_run(0., lambda t, y: kepler_f(GM_E)(t, y))[0]
print(f"  at the midcourse correction, 23.9 h later: altitude {h9:.1f} n mi (published 109,475.3), velocity {v9:.1f} ft/s (5,025.0), "
      f"flight-path angle {g9:.2f} deg (77.05); two-body alone gives {h9k:.1f} n mi")
lo9, hi9 = -30., 30.
for _ in range(30):
    md = 0.5 * (lo9 + hi9)
    if ap_run(md)[0] > 109475.3:
        hi9 = md
    else:
        lo9 = md
dv9 = 0.5 * (lo9 + hi9)
print(f"  altitude error {100 * (h9 / 109475.3 - 1):+.2f}%; speed change at injection that removes it: {dv9:+.2f} m/s. "
      f"Not modeled: separation, docking and the 19.7 ft/s (6.0 m/s) evasive burn at 4 h 40 min")
case("ORB-V9b", "injection speed change that removes the altitude miss 23.9 h later", abs(dv9), 0., 5.0, "m/s", rel=False, src="SP-4029")
case("ORB-V9c", "velocity 23.9 h after injection", v9, 5025.0, 0.01, "ft/s", src="SP-4029")

# ================================================================ Artemis I
head("ORB-V10, V11  Artemis I distant retrograde orbit, and frame independence")
# columns: JD TDB, Moon x y z (km) vx vy vz (km/s), Sun x y z vx vy vz; geocentric ecliptic J2000, JPL Horizons
EPH = np.array([
    [2459905.5, -312187.552, -206936.038, 5732.914, 0.62755688, -0.83940284, -0.09593050,
     -75365335.252, -127119753.949, 7034.020, 26.11533753, -15.08877571, -0.00051844],
    [2459906.5, -249505.409, -272876.572, -2641.088, 0.81753352, -0.67849879, -0.09696868,
     -73097413.544, -128403762.534, 6987.121, 26.38146198, -14.63273665, -0.00055576],
    [2459907.5, -172151.248, -322832.423, -10854.880, 0.96474322, -0.47096731, -0.09217630,
     -70806862.466, -129648137.311, 6940.025, 26.63912048, -14.17136898, -0.00052245],
    [2459908.5, -84415.404, -353262.333, -18400.523, 1.05593246, -0.22896112, -0.08154854,
     -68494424.655, -130852429.880, 6898.884, 26.88806105, -13.70496117, -0.00041846],
    [2459909.5, 8437.453, -361882.506, -24794.395, 1.08217695, 0.03082248, -0.06565918,
     -66160862.337, -132016219.368, 6869.558, 27.12808685, -13.23385884, -0.00025073],
    [2459910.5, 100626.564, -347975.369, -29626.762, 1.04065209, 0.28925848, -0.04562788,
     -63806951.533, -133139116.344, 6857.006, 27.35907774, -12.75843894, -0.00003288],
    [2459911.5, 186411.957, -312481.679, -32602.849, 0.93507461, 0.52754750, -0.02296142,
     -61433475.071, -134220764.097, 6864.795, 27.58099573, -12.27907626, 0.00021681],
    [2459912.5, 260626.890, -257860.525, -33566.653, 0.77474150, 0.72968760, 0.00067404,
     -59041215.882, -135260837.086, 6894.804, 27.79387330, -11.79611337, 0.00047809],
    [2459913.5, 319084.208, -187773.974, -32504.978, 0.57269145, 0.88399215, 0.02367099,
     -56630951.828, -136259037.261, 6947.178, 27.99779114, -11.30984211, 0.00073145],
    [2459914.5, 358812.448, -106688.459, -29535.149, 0.34371556, 0.98352154, 0.04463467,
     -54203452.599, -137215089.363, 7020.478, 28.19285400, -10.82049827, 0.00095994],
    [2459915.5, 378133.548, -19475.930, -24882.775, 0.10273714, 1.02572604, 0.06246057,
     -51759478.526, -138128736.215, 7111.950, 28.37917107, -10.32826593, 0.00115016],
    [2459916.5, 376623.766, 68935.414, -18855.525, -0.13626908, 1.01172127, 0.07635322,
     -49299780.806, -138999734.621, 7217.841, 28.55684285, -9.83328615, 0.00129244],
    [2459917.5, 355002.100, 153843.887, -11816.873, -0.36090016, 0.94551095, 0.08581266,
     -46825102.617, -139827852.054, 7333.724, 28.72595364, -9.33566641, 0.00138071],
    [2459918.5, 314978.554, 230993.282, -4161.643, -0.56065891, 0.83329769, 0.09060841,
     -44336180.706, -140612864.129, 7454.790, 28.88656751, -8.83548890, 0.00141219],])
ARTRND = "1 km and 0.1 m/s"
ART = np.array([
    [2459909.5, 100372.0, -376959.0, -31622.0, 0.9922, -0.0668, -0.0666],
    [2459910.5, 180882.0, -373437.0, -36424.0, 0.8651, 0.1436, -0.0444],
    [2459911.5, 248903.0, -352660.0, -39269.0, 0.7049, 0.3365, -0.0213],
    [2459912.5, 302198.0, -315189.0, -40059.0, 0.5282, 0.532, 0.0031],
    [2459913.5, 340323.0, -260786.0, -38752.0, 0.3552, 0.7249, 0.0269],
    [2459914.5, 363509.0, -190528.0, -35448.0, 0.183, 0.9068, 0.049],
])


def cheb_fit(D, col, deg):
    t0, t1 = D[0, 0], D[-1, 0]
    x, T = 2 * (D[:, 0] - t0) / (t1 - t0) - 1, (t1 - t0) * DAY / 2
    V = Ch.chebvander(x, deg)
    dV = np.array([Ch.chebval(x, Ch.chebder(np.eye(deg + 1)[k])) if k else 0 * x for k in range(deg + 1)]).T / T
    M = np.vstack([V, dV * 1e5])
    c = np.array([np.linalg.lstsq(M, np.concatenate([D[:, col + j], D[:, col + 3 + j] * 1e5]), rcond=None)[0] for j in range(3)]).T
    return c * 1e3, T, np.abs(V @ c - D[:, col:col + 3]).max() * 1e3


cm, TT, r1 = cheb_fit(EPH, 1, 16)
cs, _, r2 = cheb_fit(EPH, 7, 12)
print(f"  Chebyshev fit residual: Moon {r1:.2f} m, Sun {r2:.2f} m (input rounded to 1 m)")
dcm = Ch.chebder(cm) / TT
ddcm = Ch.chebder(dcm) / TT


def bod(t):
    x = t / TT - 1
    return Ch.chebval(x, cm), Ch.chebval(x, cs)


def f_geo(t, y):
    m, s = bod(t)
    r = y[:3]
    return np.concatenate([y[3:], -GM_E * r / nrm(r) ** 3 + third(r, m, GM_M) + third(r, s, GM_S)])


def f_sel(poly):
    """Moon-centred equations; the Moon's own acceleration from the ephemeris polynomial, or from point masses"""
    def f(t, y):
        m, s = bod(t)
        r = y[:3]
        if poly:
            am = Ch.chebval(t / TT - 1, ddcm)
            a = f_geo(t, np.concatenate([r + m, y[3:]]))[3:] - am
        else:
            a = -GM_M * r / nrm(r) ** 3 + third(r, -m, GM_E) + third(r, s - m, GM_S)
        return np.concatenate([y[3:], a])
    return f


gA = lambda t, y: math.sqrt(GM_E / nrm(y[:3]) ** 3 + GM_M / nrm(y[:3] - bod(t)[0]) ** 3)
tt = (ART[:, 0] - EPH[0, 0]) * DAY
y, ev, miss = ART[0, 1:] * 1e3, 0, []
for i in range(1, len(ART)):
    y, st = coast(f_geo, tt[i - 1], y, tt[i], gfun=gA)
    ev += st.ev
    e = y[:3] / 1e3 - ART[i, 1:4]
    dv = (y[3:] / 1e3 - ART[i, 4:7]) * 1e3
    miss.append(nrm(e))
    print(f"  day {ART[i, 0] - ART[0, 0]:.1f}: position error {nrm(e):8.2f} km, velocity error {nrm(dv):7.3f} m/s")
em_ = max(nrm(moon_ecl((q[0] - 2451545) / 36525) - q[1:4]) for q in EPH)
es_ = max(nrm(planet("EMB", q[0])[0] / 1e3 + q[7:10]) for q in EPH)
print(f"  test inputs against Horizons over these 13 days: truncated Moon series within {em_:.0f} km, approximate Earth position within {es_:.0f} km")
k4 = [i for i, a in enumerate(ART[1:]) if abs(a[0] - ART[0, 0] - 4) < 0.01][0]
print(f"  {ev} evaluations. Input state is rounded to {ARTRND}")
case("ORB-V10", "Artemis I position after 4 days in the distant retrograde orbit", miss[k4], 0., 20., "km", rel=False, src="Horizons", fit=True)
if miss[-1] > 5 * miss[k4]:
    e = ART[-1, 1:4] - y[:3] / 1e3
    dv = ART[-1, 4:7] - y[3:] / 1e3
    tb_ = nrm(e) / nrm(dv)
    print(f"  the last day contains a burn: residual {nrm(dv) * 1e3:.1f} m/s, applied about {tb_ / 3600:.1f} h before the last vector")
y0 = ART[0, 1:] * 1e3
ye, _ = coast(f_geo, tt[0], y0, tt[k4 + 1], 1e-5, gfun=gA)
m0 = np.concatenate([Ch.chebval(tt[0] / TT - 1, cm), Ch.chebval(tt[0] / TT - 1, dcm)])
m1 = np.concatenate([Ch.chebval(tt[k4 + 1] / TT - 1, cm), Ch.chebval(tt[k4 + 1] / TT - 1, dcm)])
gM = lambda t, y: math.sqrt(GM_M / nrm(y[:3]) ** 3 + GM_E / nrm(y[:3] + bod(t)[0]) ** 3)
for nm, poly in (("ephemeris second derivative", True), ("point-mass sum", False)):
    ys, _ = coast(f_sel(poly), tt[0], y0 - m0, tt[k4 + 1], 1e-5, gfun=gM)
    d = nrm((ys + m1 - ye)[:3])
    print(f"  Moon-centred against Earth-centred run after 4 days, frame acceleration from {nm}: {d:.4g} m")
    if poly:
        case("ORB-V11", "frame independence over 4 days", d, 0., 0.1, "m", rel=False)
# ORB-M6: the same coast with a change of origin every half day
yc, moon_c, tc = y0.copy(), False, np.linspace(tt[0], tt[k4 + 1], 9)
for ta, tb in zip(tc, tc[1:]):
    st_ = lambda t: np.concatenate([Ch.chebval(t / TT - 1, cm), Ch.chebval(t / TT - 1, dcm)])
    yc, moon_c = (yc + st_(ta), False) if moon_c else (yc - st_(ta), True)
    yc, _ = coast(f_sel(True) if moon_c else f_geo, ta, yc, tb, 1e-5, gfun=gM if moon_c else gA)
yc = yc + m1 if moon_c else yc
case("ORB-V38", "position after 4 days with 8 changes of origin body", nrm((yc - ye)[:3]), 0., 0.1, "m", rel=False, src="one frame throughout")
x = np.linspace(-0.95, 0.95, 101)
da = [nrm(Ch.chebval(a, ddcm) - (-GM_EM * Ch.chebval(a, cm) / nrm(Ch.chebval(a, cm)) ** 3
      + third(Ch.chebval(a, cm), Ch.chebval(a, cs), GM_S))) for a in x]
print(f"  Moon acceleration, ephemeris minus point masses: up to {max(da):.2g} m/s2")

# ================================================================ patched conics against N-body
head("ORB-V12  what patched conics get wrong on a lunar transfer")
SOI = 384400e3 * (GM_M / GM_E) ** 0.4
print(f"  Moon sphere of influence {SOI / 1e3:.0f} km")
T30 = 0.30
mp = lambda t: moon_ecl(T30 + t / CY) * 1e3
sp = lambda t: sun_ecl(T30 + t / CY) * 1e3
mv = lambda t: (mp(t + 60) - mp(t - 60)) / 120


def peri(r, v, mu):
    h = np.cross(r, v)
    return (h @ h) / mu / (1 + nrm(np.cross(v, h) / mu - r / nrm(r)))


rp, tar = R_E + 185e3, 3.1 * DAY
zh = np.cross(mp(tar), mv(tar)); zh /= nrm(zh)
xh = mp(tar) / nrm(mp(tar))
yh = np.cross(zh, xh)


def tli(phi, k):
    a = (rp + nrm(mp(tar)) * k) / 2
    return np.concatenate([rp * (math.cos(phi) * xh + math.sin(phi) * yh),
                           math.sqrt(GM_E * (2 / rp - 1 / a)) * (math.cos(phi) * yh - math.sin(phi) * xh)])


def patched(phi, k):
    y = tli(phi, k)
    g = lambda t: nrm(kepler_exact(y, t, GM_E)[:3] - mp(t)) - SOI
    ts = np.arange(1.0, 4.0, 0.1) * DAY
    p = g(ts[0])
    for a, b in zip(ts, ts[1:]):
        q = g(b)
        if p > 0 >= q:
            t = brentq(g, a, b, xtol=1e-3)
            s = kepler_exact(y, t, GM_E) - np.concatenate([mp(t), mv(t)])
            return peri(s[:3], s[3:], GM_M), t, s
        p = q


def nb_peri(y0, sun):
    def f(t, y):
        r = y[:3]
        g = -GM_E * r / nrm(r) ** 3 + third(r, mp(t), GM_M)
        if sun:
            g = g + third(r, sp(t), GM_S)
        return np.concatenate([y[3:], g])
    o = []
    coast(f, 0, y0, 4 * DAY, 1e-2, gfun=lambda t, y: math.sqrt(GM_E / nrm(y[:3]) ** 3 + GM_M / nrm(y[:3] - mp(t)) ** 3), out=o)
    rv = lambda t, y: (y[:3] - mp(t)) @ (y[3:] - mv(t))
    for (ta, ya, ka), (tb, yb, kb) in zip(o, o[1:]):
        if ta > DAY and rv(ta, ya) < 0 <= rv(tb, yb):
            lo, hi = 0., tb - ta
            for _ in range(36):
                m = (lo + hi) / 2
                if rv(ta + m, dop_step(f, ta, ya, ka, m)[0]) < 0:
                    lo = m
                else:
                    hi = m
            return nrm(dop_step(f, ta, ya, ka, lo)[0][:3] - mp(ta + lo)), ta + lo, len(o)


for k, d0, d1 in ((1.1, 189., 191.5), (1.2, 185.5, 188.), (1.35, 183.2, 185.2)):   # brackets for a far-side, retrograde pass
    phi = brentq(lambda x: patched(x, k)[0] - R_M - 100e3, math.radians(d0), math.radians(d1))
    y0 = tli(phi, k)
    q, ts, s = patched(phi, k)
    e = math.sqrt(1 + (s[3:] @ s[3:] - 2 * GM_M / nrm(s[:3])) * (hvec(s) @ hvec(s)) / GM_M ** 2)
    a = q / (e - 1)
    H = math.acosh((nrm(s[:3]) / a + 1) / e)
    tp = ts + math.sqrt(a ** 3 / GM_M) * (e * math.sinh(H) - H)
    full, em = nb_peri(y0, True), nb_peri(y0, False)
    print(f"  injection dv {nrm(y0[3:]) - math.sqrt(GM_E / rp):.1f} m/s, patched-conic flight time {tp / DAY:.2f} d, periapsis altitude 100 km:")
    print(f"    same state in N-body: periapsis altitude {(full[0] - R_M) / 1e3:.0f} km, {(tp - full[1]) / 60:.0f} min earlier; "
          f"without the Sun {(em[0] - R_M) / 1e3:.0f} km")

# ORB-M11: correct the patched-conic guess in the full model, goal `orbit` (periapsis radius) with its arrival time
phi = brentq(lambda x: patched(x, 1.2)[0] - R_M - 100e3, math.radians(185.5), math.radians(188.))
y0, goal = tli(phi, 1.2), np.array([R_M + 100e3, nb_peri(tli(phi, 1.2), True)[1] + 1800.])
dvc, its = np.zeros(3), 0
miss_ = lambda d: np.array(nb_peri(y0 + np.concatenate([np.zeros(3), d]), True)[:2]) - goal
m_ = miss_(dvc)
while its < 10 and (abs(m_[0]) > 100. or abs(m_[1]) > 1.):
    J_ = np.array([(miss_(dvc + 0.01 * e) - m_) / 0.01 for e in np.eye(3)]).T
    s_ = -np.linalg.pinv(J_ * np.array([[1.], [1e3]])) @ (m_ * np.array([1., 1e3]))
    dvc = dvc + s_ * min(1., 100. / nrm(s_))
    m_, its = miss_(dvc), its + 1
print(f"  differential correction: {its} iterations, {nrm(dvc):.2f} m/s, periapsis miss {m_[0]:.1f} m, time miss {m_[1]:.2f} s")
case("ORB-V42", "lunar transfer corrected to a 100 km periapsis within 10 iterations", abs(m_[0]) if abs(m_[1]) <= 1. else 1e9, 0., 100., "m", rel=False, src="goal tolerance of ORB-M11")

# ================================================================ libration points and orbits
head("ORB-V13 to V15  libration points, near-rectilinear halo orbit, distant retrograde orbit")


def lib(mu):
    f = lambda x: x - (1 - mu) * (x + mu) / abs(x + mu) ** 3 - mu * (x - 1 + mu) / abs(x - 1 + mu) ** 3
    return 1 - mu - brentq(f, 0.2, 1 - mu - 1e-9), brentq(f, 1 - mu + 1e-9, 1.9) - 1 + mu


l1, l2 = lib(GM_EM / (GM_EM + GM_S))
print(f"  Sun-Earth L1 {l1 * AU / 1e9:.4f} million km, L2 {l2 * AU / 1e9:.4f} million km from the Earth-Moon barycentre")
case("ORB-V13a", "Sun-Earth L2 distance", l2 * AU / 1e9, 1.5, 0.01, "million km", src="NASA, Webb orbit page, rounded")
MU3 = GM_M / (GM_E + GM_M)
m1_, m2_ = lib(MU3)
LU, TU = 384400e3, math.sqrt(384400e3 ** 3 / (GM_E + GM_M))
print(f"  Earth-Moon L1 {m1_ * LU / 1e3:.0f} km, L2 {m2_ * LU / 1e3:.0f} km from the Moon at its mean distance")


def cr3(t, s):
    x, y, z, vx, vy, vz = s
    a = (1 - MU3) / math.sqrt((x + MU3) ** 2 + y * y + z * z) ** 3
    b = MU3 / math.sqrt((x - 1 + MU3) ** 2 + y * y + z * z) ** 3
    return np.array([vx, vy, vz, 2 * vy + x - a * (x + MU3) - b * (x - 1 + MU3), -2 * vx + y - (a + b) * y, -(a + b) * z])


TN = 29.530589 * DAY * 2 / 9 / TU
g = np.array([1.022, -0.182, -0.103])
so = lambda g: np.array([g[0], 0, g[1], 0, g[2], 0])
FF = lambda g: coast(cr3, 0, so(g), TN / 2, 1e-12, 1e-12, h0=1e-3)[0][[1, 3, 5]]
for it in range(6):
    J = np.array([(FF(g + 1e-7 * e) - FF(g - 1e-7 * e)) / 2e-7 for e in np.eye(3)]).T
    g = g - np.linalg.solve(J, FF(g))
o = []
coast(cr3, 0, so(g), TN, 1e-10, 1e-10, h0=1e-3, hmax=0.01, out=o)
dm = [nrm(q[1][:3] - np.array([1 - MU3, 0, 0])) * LU / 1e3 for q in o]
_, st = coast(cr3, 0, so(g), TN, 1e-3 / LU, 1e-9 * TU / LU, h0=1e-3)
print(f"  9:2 NRHO: x0 {g[0]:.6f} z0 {g[1]:.6f} vy0 {g[2]:.6f}, period {TN * TU / DAY:.3f} d, apoapsis {max(dm):.0f} km; Coast {st.ev} evals per revolution")
case("ORB-V14a", "9:2 near-rectilinear halo orbit, periapsis radius", min(dm), 3500., 0.05, "km", src="NASA, 'about 3,500 km', flight ephemeris model")
case("ORB-V14b", "9:2 near-rectilinear halo orbit, apoapsis radius", max(dm), 71000., 0.05, "km", src="NASA, 'about 71,000 km'")


def half(x0, vy):
    y, t, h = np.array([x0, 0, 0, 0, vy, 0]), 0., 0.02
    while True:
        k = cr3(t, y)
        yn = dop_step(cr3, t, y, k, h)[0]
        if t > 0.1 and y[1] * yn[1] < 0:
            break
        y, t = yn, t + h
    lo, hi = 0., h
    for _ in range(45):
        m = (lo + hi) / 2
        ym = dop_step(cr3, t, y, k, m)[0]
        if ym[1] * y[1] > 0:
            lo = m
        else:
            hi = m
    return ym, t + lo


x0 = 1 - MU3 - 70000e3 / LU
vy = brentq(lambda v: half(x0, v)[0][3], 0.45, 0.60)
q, t = half(x0, vy)
print(f"  distant retrograde orbit, 70,000 km from the Moon on the Earth side, {(q[0] - 1 + MU3) * LU / 1e3:.0f} km on the far side: period {2 * t * TU / DAY:.2f} d")

# ================================================================ Campaign against Coast
head("ORB-V16  Campaign mean elements against Coast, 30 days")
RHO0, HS = 4e-12, 60e3          # test atmosphere only: 4e-12 kg/m3 at 400 km, 60 km scale height


def drag(r, v, B, dr=0.):
    rm = np.sqrt((r * r).sum(0))
    rho = RHO0 * np.exp(-(rm + dr - R_E * (1 - (r[2] / rm) ** 2 / 298.257) - 400e3) / HS)
    vr = np.array([v[0] + W_E * r[1], v[1] - W_E * r[0], v[2]])
    return -0.5 * rho * B * np.sqrt((vr * vr).sum(0)) * vr


def pert(r, v, t, B, lun, dr=0.):
    g = zonal(r) + drag(r, v, B, dr)
    if lun:
        T = 0.26 + t / CY
        for s, m in ((ECL2EQ @ moon_ecl(T) * 1e3, GM_M), (ECL2EQ @ sun_ecl(T) * 1e3, GM_S)):
            s1 = s.reshape((3,) + (1,) * (r.ndim - 1))
            d = s1 - r
            g = g + m * (d / ((d * d).sum(0)) ** 1.5 - s1 / nrm(s) ** 3)
    return g


def rates(t, X, B, lun, K=48):
    """ORB-M9: averaged rates of angular momentum and eccentricity vectors"""
    nu = np.arange(K) * 2 * math.pi / K
    cK, sK = np.cos(nu), np.sin(nu)
    h, e = X[:3], X[3:6]
    hm = nrm(h)
    hh, em, p = h / hm, nrm(e), hm * hm / GM_E
    Pv = e / em
    Pv = Pv - (Pv @ hh) * hh
    Pv /= nrm(Pv)
    Q = np.cross(hh, Pv)
    w = 1 + em * cK
    rm = p / w
    r = np.outer(Pv, rm * cK) + np.outer(Q, rm * sK)
    v = (np.outer(Pv, -sK) + np.outer(Q, em + cK)) * (GM_E / hm)
    e2 = 1 - em * em
    et, a, th = math.sqrt(e2), p / e2, hh[2]
    n = math.sqrt(GM_E / a ** 3)
    s2 = 1 - th * th
    dr = JZ[0] * R_E ** 2 / (4 * p) * (s2 - 2 * (r[2] / rm) ** 2 - (3 * th * th - 1) * (1 + em * cK / (1 + et) + 2 * et / w))
    gp = pert(r, v, t, B, lun, dr)
    wt = (rm / a) ** 2 / et / K
    rg = cr(r, gp)
    dh = (rg * wt).sum(1)
    de = ((cr(gp, h.reshape(3, 1)) + cr(v, rg)) * wt).sum(1) / GM_E
    l1, w1, o1 = brouwer(a, em, math.acos(th), JZ[0], 0.)
    g2, t2 = 0.5 * JZ[0] * (R_E / a) ** 2 / e2 ** 2, th * th
    dO = o1 + 3 * n * g2 * th                                # second-order parts only
    dw = w1 - 1.5 * n * g2 * (5 * t2 - 1)
    om = np.array([0, 0, dO]) + dw * hh
    return np.concatenate([dh + np.cross(om, h), de + np.cross(om, e)])


def rk4_mean(X, t, h, B, lun):
    a = rates(t, X, B, lun); b = rates(t + h / 2, X + h / 2 * a, B, lun)
    c = rates(t + h / 2, X + h / 2 * b, B, lun); d = rates(t + h, X + h * c, B, lun)
    return X + h / 6 * (a + 2 * b + 2 * c + d)


def aof(X):
    return (X[:3] @ X[:3]) / GM_E / (1 - X[3:6] @ X[3:6])


for tag, nm, y0, B, lun in (("a", "400 x 407 km, 51.6 deg", state(6778e3, 6785e3, math.radians(51.6), GM_E, 0.7), .0063, 0),
                            ("b", "250 x 1600 km, 28.5 deg, with Sun and Moon", state(6628e3, 7978e3, math.radians(28.5), GM_E, 0.7), .0063, 1)):
    f = lambda t, y: np.concatenate([y[3:], -GM_E * y[:3] / nrm(y[:3]) ** 3 + pert(y[:3], y[3:], t, B, lun)])
    m0 = mean_of(f, 0, y0)
    X = m0[:6].copy()
    X[3:6] -= (X[3:6] @ X[:3]) / (X[:3] @ X[:3]) * X[:3]
    X[:3] *= math.sqrt(m0[6] / aof(X))
    t0 = time.time()
    y1, st = coast(f, 0, y0, 30 * DAY, 1e-2, gfun=grate(GM_E))
    t1 = time.time()
    m1 = mean_of(f, 30 * DAY, y1)
    Xs = X.copy()
    for hd in ((0.5, 1.0, 2.0) if tag == "a" else (1.0,)):
        X = Xs.copy()
        t2 = time.time()
        for j in range(int(30 / hd)):
            X = rk4_mean(X, j * hd * DAY, hd * DAY, B, lun)
        t3 = time.time()
        dn = math.degrees(node_of(X[:3]) - node_of(m1[:3]))
        print(f"  {nm}: step {hd} d, decay {(m0[6] - aof(X)) / 1e3:.3f} km against {(m0[6] - m1[6]) / 1e3:.3f} km in Coast, node difference {dn:+.4f} deg "
              f"({st.ev} against {int(30 / hd) * 4} evaluations)")
        if hd == 1.0:
            case("ORB-V16" + tag, "semi-major axis loss in 30 days", (m0[6] - aof(X)) / 1e3, (m0[6] - m1[6]) / 1e3, 0.01, "km", src="Coast")
            case("ORB-V16" + tag + "n", "node after 30 days", dn, 0., 0.1, "deg", rel=False, src="Coast")
# exit map round trip
f = lambda t, y: np.concatenate([y[3:], -GM_E * y[:3] / nrm(y[:3]) ** 3 + zonal(y[:3])])
ys = state(6778e3, 6785e3, math.radians(51.6), GM_E, 0.7)
tgt = mean_of(f, 0, ys)


def from_mean(X, rh):
    h, e = X[:3], X[3:6]
    rh = rh - (rh @ h) / (h @ h) * h
    rh = rh / nrm(rh)
    hm = nrm(h)
    return np.concatenate([hm * hm / GM_E / (1 + e @ rh) * rh, GM_E / hm ** 2 * np.cross(h, e + rh)])


def fix_a(m):
    X = m[:6].copy()
    X[:3] *= math.sqrt(m[6] * GM_E * (1 - X[3:6] @ X[3:6]) / (X[:3] @ X[:3]))
    return X


Xt = fix_a(tgt)
Xk, line = Xt.copy(), []
for it in range(4):
    yk = from_mean(Xk, ys[:3] / nrm(ys[:3]))
    mk = fix_a(mean_of(f, 0, yk))
    line.append(f"{abs(aof(mk) - aof(Xt)):.3g} m, {nrm(yk[:3] - ys[:3]):.3g} m")
    Xk = Xk + (Xt - mk)
print("  exit map, error in mean semi-major axis and in position for iterations 0 to 3: " + "; ".join(line))
case("ORB-V17", "Coast to Campaign to Coast round trip, position after the two specified repeats", float(line[2].split(", ")[1].split()[0]), 0., 10., "m", rel=False)

# ================================================================ other analytic checks
head("ORB-V18 to V22  relativity, eclipse, relative motion, low thrust, Hohmann")
cc = C_L ** 2


def f_pn(t, y):
    r, v = y[:3], y[3:]
    R2 = r @ r
    R = math.sqrt(R2)
    k = GM_S / (R2 * R)
    return np.concatenate([v, -k * r + k / cc * ((4 * GM_S / R - v @ v) * r + 4 * (r @ v) * v)])


a, e = 0.38709927 * AU, 0.20563593
y = np.array([a * (1 - e), 0, 0, 0, math.sqrt(GM_S * (1 + e) / (a * (1 - e))), 0])
P = 2 * math.pi * math.sqrt(a ** 3 / GM_S)
y, _ = coast(f_pn, 0, y, 20 * P, 1e-3, 1e-9)
for _ in range(5):
    y = dop_fixed(f_pn, 0, y, -(y[:3] @ y[3:]) / (y[3:] @ y[3:] - GM_S / nrm(y[:3])), 1)
case("ORB-V18", "Mercury relativistic perihelion advance", math.atan2(y[1], y[0]) / 20 * CY / P * 206264.806,
     6 * math.pi * GM_S / (cc * a * (1 - e * e)) * CY / P * 206264.806, 1e-3, "arcsec/century", src="closed form")
n1 = math.sqrt(GM_S / AU ** 3)
print(f"  leaving the relativistic term out at 1 au: {3 * GM_S / (cc * AU) * n1 * 365.25 * DAY * AU / 1e3:.0f} km along the track after one year")
R_S = 695700e3


def shade(rc, s, Rb):
    """ORB-M7: fraction of the Sun's disk hidden; rc craft from body centre, s Sun from body centre"""
    d = s - rc
    ds, db = nrm(d), nrm(rc)
    A, Bb = math.asin(R_S / ds), math.asin(min(1., Rb / db))
    c = math.acos(max(-1., min(1., -(d @ rc) / (ds * db))))
    if c >= A + Bb:
        return 0.
    if c <= Bb - A:
        return 1.
    if c <= A - Bb:
        return (Bb / A) ** 2
    x = (c * c + A * A - Bb * Bb) / (2 * c)
    return (A * A * math.acos(x / A) + Bb * Bb * math.acos((c - x) / Bb) - c * math.sqrt(A * A - x * x)) / (math.pi * A * A)


for nm, r in (("LEO 400 km", R_E + 400e3), ("GEO", 42164.17e3)):
    n = math.sqrt(GM_E / r ** 3)
    ph = np.linspace(0, math.pi / 2, 60001)
    F = np.array([shade(r * np.array([-math.cos(p), math.sin(p), 0]), np.array([AU, 0, 0]), R_E) for p in ph[::4]])
    d = (ph[4] - ph[0]) / n
    um, tot = 2 * (F >= 1).sum() * d, 2 * (F > 0).sum() * d
    print(f"  {nm}, Sun in the orbit plane: full shadow {um / 60:.2f} min, with penumbra {tot / 60:.2f} min, penumbra crossing {(tot - um) / 2:.0f} s")
    if nm == "GEO":
        case("ORB-V19", "longest geostationary eclipse", tot / 60, 72., 0.05, "min", src="(unconfirmed)")
# ORB-M7: eclipse fraction of one orbit, Simpson's rule on each piece between shadow edges, against fine sampling
rL = R_E + 400e3
f_lit = lambda p: 1 - shade(rL * np.array([-math.cos(p), math.sin(p), 0]), np.array([AU, 0, 0]), R_E)
e_out = brentq(lambda p: f_lit(p) - 1 + 1e-12, 1.0, 1.4, xtol=1e-13)
e_in = brentq(lambda p: f_lit(p) - 1e-12, 1.0, 1.4, xtol=1e-13)
lit = (2 * math.pi - 2 * e_out + 2 * (e_out - e_in) * (f_lit(e_in) + 4 * f_lit((e_in + e_out) / 2) + f_lit(e_out)) / 6) / (2 * math.pi)
fine = np.linspace(0, math.pi, 40001)
case("ORB-V43", "sunlit share of one low orbit from its shadow edges", lit, float(np.mean([f_lit(p) for p in fine])), 1e-3, "", src="40,000 samples")
print("  sunlight switched by the shadow function, LEO 1 day, Coast tolerance 1 mm, against fixed 10 s steps:")
for am_ in (0.02, 1.0):
    def f_srp(t, y):
        s = AU * np.array([math.cos(2e-7 * t), 0.917 * math.sin(2e-7 * t), 0.398 * math.sin(2e-7 * t)])
        r = y[:3]
        d = r - s
        return np.concatenate([y[3:], -GM_E * r / nrm(r) ** 3 + S0 / C_L * 1.3 * am_ * (1 - shade(r, s, R_E)) * d / nrm(d)])
    yr = dop_fixed(f_srp, 0, leo, 10., 8640)
    y, st = coast(f_srp, 0, leo, DAY, gfun=grate(GM_E))
    e1, nr1 = nrm(y[:3] - yr[:3]), st.nr
    # the same with integration breakpoints at the four shadow contacts of each revolution
    def edge(t, y, sg):
        s = AU * np.array([math.cos(2e-7 * t), 0.917 * math.sin(2e-7 * t), 0.398 * math.sin(2e-7 * t)])
        d = s - y[:3]
        c = math.acos(max(-1., min(1., -(d @ y[:3]) / (nrm(d) * nrm(y[:3])))))
        return c - (math.asin(R_E / nrm(y[:3])) + sg * math.asin(R_S / nrm(d)))
    y, t, ev, cuts = leo.copy(), 0., 0, 0
    while t < DAY - 1e-6:
        o = []
        y2, st = coast(f_srp, t, y, min(t + 200., DAY), gfun=grate(GM_E), out=o)
        ev += st.ev
        tb, yb, cut = t, y, None
        for (t1, y1, k1) in o:
            k0 = f_srp(tb, yb)
            for sg in (1., -1.):
                if edge(tb, yb, sg) * edge(t1, y1, sg) < 0 and abs(edge(tb, yb, sg)) > 1e-9:
                    lo, hi = 0., t1 - tb
                    for _ in range(36):
                        m = (lo + hi) / 2
                        if edge(tb + m, dop_step(f_srp, tb, yb, k0, m)[0], sg) * edge(tb, yb, sg) > 0:
                            lo = m
                        else:
                            hi = m
                    cut = min(cut, tb + hi) if cut else tb + hi
            if cut:
                break
            tb, yb = t1, y1
        if cut:
            y, _ = coast(f_srp, t, y, cut, gfun=grate(GM_E))
            t, cuts = cut, cuts + 1
        else:
            t, y = min(t + 200., DAY), y2
    e2 = nrm(y[:3] - yr[:3])
    print(f"    area/mass {am_} m2/kg: acceleration {S0 / C_L * 1.3 * am_:.1e} m/s2, error {e1:.2f} m, rejected steps {nr1}; with {cuts} shadow breakpoints {e2:.3f} m")
    if am_ == 1.0:
        case("ORB-V26", "light craft, 1 m2/kg, 1 day, with shadow breakpoints", e2, 0., 10., "m", rel=False, src="fixed 10 s steps")
n = math.sqrt(GM_E / a0 ** 3)
P = 2 * math.pi / n
for sep in (100., 1000., 10000., 100000.):
    x0, y0_, vx0, vy0 = 0., -sep, 0.02 * sep / 1000, 0.
    rt = np.array([a0, 0, 0, 0, math.sqrt(GM_E / a0), 0])
    rc = rt + np.array([x0, y0_, 0, vx0 - n * y0_, vy0 + n * x0, 0])
    t = P
    s, c = math.sin(n * t), math.cos(n * t)
    xc = (4 - 3 * c) * x0 + s / n * vx0 + 2 / n * (1 - c) * vy0
    yc = 6 * (s - n * t) * x0 + y0_ - 2 / n * (1 - c) * vx0 + (4 * s - 3 * n * t) / n * vy0
    q, qt = kepler_exact(rc, t, GM_E), kepler_exact(rt, t, GM_E)
    d = q[:3] - qt[:3]
    ux, uy = qt[:3] / nrm(qt[:3]), np.cross([0, 0, 1.], qt[:3] / nrm(qt[:3]))
    err = math.hypot(d @ ux - xc, d @ uy - yc)
    print(f"  Clohessy-Wiltshire, {sep / 1e3:g} km separation: error after one revolution {err:.3g} m ({100 * err / sep:.3g}%)")
    if sep == 1000.:
        case("ORB-V20", "Clohessy-Wiltshire error at 1 km after one revolution", err, 0., 10., "m", rel=False)
rs, acc = 7000e3, 1e-3
f = lambda t, y: np.concatenate([y[3:], -GM_E * y[:3] / nrm(y[:3]) ** 3 + acc * y[3:] / nrm(y[3:])])
y, t = np.array([rs, 0, 0, 0, math.sqrt(GM_E / rs), 0]), 0.
o = []
Tq = (math.sqrt(GM_E / rs) - math.sqrt(GM_E / 42164e3)) / acc
yq, st = coast(f, 0, y, Tq, 1e-1, gfun=grate(GM_E))
case("ORB-V21", "low-thrust spiral, 7000 km to GEO radius: final semi-major axis", sma(yq, GM_E) / 1e3, 42164., 0.01, "km", src="Edelbaum")
V0, Vf = math.sqrt(GM_E / 7000e3), math.sqrt(GM_E / 42164e3)
print(f"  Edelbaum with 28.5 deg plane change: {math.sqrt(V0 ** 2 - 2 * V0 * Vf * math.cos(math.pi / 2 * math.radians(28.5)) + Vf ** 2):.0f} m/s; planar {V0 - Vf:.0f} m/s; spiral used {st.ev} evals for {Tq / DAY:.0f} days")

print("  Coplanar Hohmann transfers from Earth, with a 200 km parking orbit:")
rows = {"Mercury": (0.387099, 2440.53e3, 200e3), "Venus": (0.723336, 6051.8e3, 300e3), "Mars": (1.523710, 3396.19e3, 300e3), "Jupiter": (5.202887, 71492e3, 5000e3),
        "Saturn": (9.536676, 60268e3, 5000e3), "Uranus": (19.189165, 25559e3, 5000e3), "Neptune": (30.069923, 24764e3, 5000e3)}
rp = R_E + 200e3
vE = math.sqrt(GM_S / AU)
for nm, (ap_, Rb, alt) in rows.items():
    at, r2 = (1 + ap_) / 2 * AU, ap_ * AU
    vi = abs(math.sqrt(GM_S * (2 / AU - 1 / at)) - vE)
    vo = abs(math.sqrt(GM_S / r2) - math.sqrt(GM_S * (2 / r2 - 1 / at)))
    d1 = math.sqrt(vi ** 2 + 2 * GM_E / rp) - math.sqrt(GM_E / rp)
    rc = Rb + alt
    d2 = math.sqrt(vo ** 2 + 2 * GM[nm] / rc) - math.sqrt(GM[nm] / rc)
    tf = math.pi * math.sqrt(at ** 3 / GM_S) / DAY
    syn = 1 / abs(1 - ap_ ** -1.5) * 365.256
    print(f"    {nm:8s} C3 {vi ** 2 / 1e6:7.2f} km2/s2  departure burn {d1:6.0f} m/s  flight {tf:7.0f} d  arrival v_inf {vo:6.0f} m/s  circular capture {d2:6.0f} m/s  window every {syn:4.0f} d")
    if nm == "Mars":
        case("ORB-V22", "Earth to Mars Hohmann flight time", tf, 259., 0.01, "days", src="(unconfirmed, textbook)")

# ================================================================ Lambert
head("ORB-V23  Lambert solver and launch windows")


def hyp(z):
    S = c = 1.
    for j in range(12):
        c = c * (3 + j) * (1 + j) / (2.5 + j) * z / (j + 1)
        S += c
    return S


def lambert(r1, r2, tof, mu, nit=8):
    """ORB-M11: Izzo 2015, zero revolutions, prograde; fixed iteration count"""
    c = r2 - r1
    cn, R1, R2 = nrm(c), nrm(r1), nrm(r2)
    s = (R1 + R2 + cn) / 2
    i1, i2 = r1 / R1, r2 / R2
    h = np.cross(i1, i2)
    h /= nrm(h)
    L2 = 1 - cn / s
    L = math.sqrt(L2)
    if h[2] < 0:
        L, h = -L, -h
    T, L3, L5 = math.sqrt(2 * mu / s ** 3) * tof, L2 * L, L2 * L2 * L
    T00, T1 = math.acos(L) + L * math.sqrt(1 - L2), 2 / 3 * (1 - L3)
    x = (T00 / T) ** (2 / 3) - 1 if T >= T00 else (2.5 * T1 * (T1 - T) / (T * (1 - L5)) + 1 if T < T1 else (T00 / T) ** math.log2(T1 / T00) - 1)
    for _ in range(nit):
        u = 1 - x * x
        y = math.sqrt(1 - L2 * u)
        if abs(u) < 1e-2:
            et = y - L * x
            t = .5 * (et ** 3 * 4 / 3 * hyp(.5 * (1 - L - x * et)) + 4 * L * et)
        else:
            t = ((math.acos(x * y + L * u) if u > 0 else math.acosh(x * y + L * u)) / math.sqrt(abs(u)) - x + L * y) / u
        d1 = (3 * t * x - 2 + 2 * L3 * x / y) / u
        d2 = (3 * t + 5 * x * d1 + 2 * (1 - L2) * L3 / y ** 3) / u
        d3 = (7 * x * d2 + 8 * d1 - 6 * (1 - L2) * L5 * x / y ** 5) / u
        f = t - T
        x -= f * (d1 * d1 - f * d2 / 2) / (d1 * (d1 * d1 - f * d2) + d3 * f * f / 6)
    y = math.sqrt(1 - L2 * (1 - x * x))
    g, ro = math.sqrt(mu * s / 2), (R1 - R2) / cn
    vt = g * math.sqrt(1 - ro * ro) * (y + L * x)
    t1, t2 = np.cross(h, i1), np.cross(h, i2)
    return (g * ((L * y - x) - ro * (L * y + x)) / R1 * i1 + vt / R1 * t1, -g * ((L * y - x) + ro * (L * y + x)) / R2 * i2 + vt / R2 * t2)


w = 0.
t0, nl = time.time(), 0
for k in range(200):
    a1, a2, tf = 0.1 + k * 0.031, 0.5 + k * 0.047, 60 + 2.3 * k
    r1, r2 = AU * np.array([math.cos(a1), math.sin(a1), 0.01]), 1.5 * AU * np.array([math.cos(a2), math.sin(a2), -0.03])
    v1, v2 = lambert(r1, r2, tf * DAY, GM_S)
    y0 = np.concatenate([r1, v1])
    if 2 / nrm(r1) - (v1 @ v1) / GM_S > 0:
        w = max(w, nrm(kepler_exact(y0, tf * DAY, GM_S)[:3] - r2))
        nl += 1
case("ORB-V23a", f"Lambert arrival error, {nl} transfers", w / AU, 0., 1e-10, "au", rel=False, src="Kepler propagation")
for tag, nm, d0, d1, c3, src in (("b", "Mars 2020", jd(2020, 7, 30, 11, 50), jd(2021, 2, 18, 20, 55), 14.49, "(unconfirmed)"),
                                 ("c", "InSight", jd(2018, 5, 5, 11, 5), jd(2018, 11, 26, 19, 53), 8.19, "(unconfirmed)")):
    (r1, v1), (r2, v2) = planet("EMB", d0), planet("Mars", d1)
    a, b = lambert(r1, r2, (d1 - d0) * DAY, GM_S)
    print(f"  {nm}: arrival v_inf {nrm(b - v2) / 1e3:.2f} km/s, flight {d1 - d0:.1f} d")
    case("ORB-V23" + tag, nm + " launch energy C3 from its real dates", (a - v1) @ (a - v1) / 1e6, c3, 0.02, "km2/s2", src=src)
t0 = time.time()
grid = []
for d0 in np.arange(jd(2020, 6, 20), jd(2020, 9, 10), 4):
    r1, v1 = planet("EMB", d0)
    for d1 in np.arange(jd(2020, 12, 20), jd(2021, 6, 10), 8):
        r2, v2 = planet("Mars", d1)
        a, b = lambert(r1, r2, (d1 - d0) * DAY, GM_S)
        grid.append(((a - v1) @ (a - v1) / 1e6, d0, d1, nrm(b - v2) / 1e3))
b = min(grid)
print(f"  2020 window, coarse grid: least C3 {b[0]:.2f} km2/s2, leaving {b[1] - jd(2020, 7, 30):+.0f} d from the real launch date; {len(grid)} solutions in {time.time() - t0:.2f} s of Python")

# ================================================================ finite burns
head("Finite burns against impulses: parking orbit at 200 km to C3 = -1.8 km2/s2, specific impulse 450 s")
r0, ve = R_E + 200e3, 450 * 9.80665
vc = math.sqrt(GM_E / r0)
dvi = math.sqrt(-1.8e6 + 2 * GM_E / r0) - vc
print(f"  impulsive {dvi:.0f} m/s")
for ai in (20., 10., 7., 5., 3., 2., 1., .5):
    f = lambda t, y: np.concatenate([y[3:], -GM_E * y[:3] / nrm(y[:3]) ** 3 + ai / (1 - ai * t / ve) * y[3:] / nrm(y[3:])])
    en = lambda y: y[3:] @ y[3:] - 2 * GM_E / nrm(y[:3]) + 1.8e6
    y, t, h = np.array([r0, 0, 0, 0, vc, 0]), 0., 10.
    while True:
        k = f(t, y)
        yn = dop_step(f, t, y, k, h)[0]
        if en(yn) > 0:
            break
        y, t = yn, t + h
    lo, hi = 0., h
    for _ in range(30):
        m = (lo + hi) / 2
        if en(dop_step(f, t, y, k, m)[0]) > 0:
            hi = m
        else:
            lo = m
    dv = -ve * math.log(1 - ai * (t + lo) / ve)
    print(f"  initial acceleration {ai:4.1f} m/s2: burn {t + lo:5.0f} s, {dv:5.0f} m/s, loss {dv - dvi:5.0f} m/s ({100 * (dv / dvi - 1):.1f}%)")

# ================================================================ delta-v map
head("Delta-v map: impulsive, coplanar unless stated")
vis = lambda mu, r, a: math.sqrt(mu * (2 / r - 1 / a))
rL, rG, rm_ = R_E + 200e3, 42164.17e3, R_M + 100e3
aG = (rL + rG) / 2
gto1 = vis(GM_E, rL, aG) - math.sqrt(GM_E / rL)
vaG, vG = vis(GM_E, rG, aG), math.sqrt(GM_E / rG)
circ = lambda inc: math.sqrt(vaG ** 2 + vG ** 2 - 2 * vaG * vG * math.cos(math.radians(inc)))
loi = lambda vi: math.sqrt(vi ** 2 + 2 * GM_M / rm_) - math.sqrt(GM_M / rm_)
rl = R_M + 15e3
d1 = math.sqrt(GM_M / rm_) - vis(GM_M, rm_, (rm_ + rl) / 2)
d2 = vis(GM_M, rl, (rm_ + rl) / 2)
esc = (math.sqrt(2) - 1) * math.sqrt(GM_E / rL)
print(f"  200 km orbit to GTO {gto1:.0f}; GTO to GEO from 0 deg {circ(0):.0f}, from 28.5 deg {circ(28.5):.0f} m/s")
print(f"  200 km orbit to the Moon (C3 -1.8 km2/s2) {math.sqrt(-1.8e6 + 2 * GM_E / rL) - math.sqrt(GM_E / rL):.0f}; to escape {esc:.0f} m/s")
print(f"  lunar orbit insertion, 100 km circular, v_inf 0.8 / 0.9 / 1.0 km/s: {loi(800):.0f} / {loi(900):.0f} / {loi(1000):.0f} m/s")
print(f"  100 km lunar orbit to the surface: descent orbit {d1:.0f}, braking from 15 km without gravity loss {d2:.0f} m/s")
for dt in (1, 5):
    off = math.asin(math.sin(math.radians(51.64)) * math.sin(W_E * 60 * dt))
    print(f"  launching {dt} min off the plane of a 51.64 deg orbit: {math.degrees(off):.2f} deg, {2 * math.sqrt(GM_E / (R_E + 400e3)) * math.sin(off / 2):.0f} m/s")

# ================================================================ tables for the document
head("Table: size of each acceleration (m/s2)")
Am, Cr = 0.01, 1.3
print("  case            central    J2        J3,J4     C22       Moon tide Sun tide  sunlight  1PN Earth 1PN Sun")
for nm, r in (("LEO 400 km", R_E + 400e3), ("GPS 20200 km", R_E + 20200e3), ("GEO", 42164e3)):
    q = R_E / r
    g = GM_E / r ** 2
    print(f"  {nm:14s} {g:9.2e} {3 * JZ[0] * q ** 2 * g:9.2e} {5 * 1.62e-6 * q ** 4 * g:9.2e} {9 * 1.815e-6 * q ** 2 * g:9.2e} {2 * GM_M * r / 3.844e8 ** 3:9.2e} "
          f"{2 * GM_S * r / AU ** 3:9.2e} {S0 / C_L * Cr * Am:9.2e} {3 * GM_E / (r * cc) * g:9.2e} {3 * GM_S / (AU * cc) * GM_S / AU ** 2:9.2e}")
r = R_M + 100e3
g = GM_M / r ** 2
print(f"  Moon 100 km    {g:9.2e} {3 * 2.0321e-4 * (RG / r) ** 2 * g:9.2e}  Earth tide {2 * GM_E * r / 3.844e8 ** 3:9.2e}  degree 3 to 26 rms "
      f"{g * math.sqrt(sum((n + 1) ** 2 * (RG / r) ** (2 * n) * (CM[n] ** 2 + SM[n] ** 2).sum() for n in range(3, 27))):9.2e}")
rel = 3 * GM_S / (AU * cc) * GM_S / AU ** 2
head("Table: rms acceleration left out by truncating at degree N, Kaula rule")
print("  body  K        altitude km   N    omitted m/s2   displacement scale a/n^2, m")
for nm, mu, R, K, cases in (("Earth", GM_E, R_E, 1.0e-5, ((200, (4, 8, 20)), (400, (4, 8, 20)), (800, (4, 8, 20)), (20200, (2, 4, 8)))),
                            ("Moon", GM_M, RG, 2.4e-4, ((15, (26, 50, 100, 150)), (50, (26, 50, 100)), (100, (8, 26, 50)), (500, (4, 8, 26)), (3000, (2, 4, 8)))),
                            ("Mars", GM["Mars"], 3396e3, 1.3e-4, ((200, (8, 20, 50)), (400, (8, 20, 50)), (6000, (2, 4, 8))))):
    for alt, Ns in cases:
        r = R + alt * 1e3
        for N in Ns:
            s = mu / r ** 2 * math.sqrt(sum((n + 1) ** 2 * (R / r) ** (2 * n) * (2 * n + 1) * (K / n ** 2) ** 2 for n in range(N + 1, 1500)))
            print(f"  {nm:5s} {K:.1e} {alt:8d} {N:8d}    {s:9.2e}    {s * r ** 3 / mu:9.2e}")
print("  radius (in body radii) beyond which stopping at degree N leaves out less than 1e-9 m/s2 (rms):")
for nm, mu, R, K in (("Earth", GM_E, R_E, 1.0e-5), ("Moon", GM_M, RG, 2.4e-4), ("Mars", GM["Mars"], 3396e3, 1.3e-4)):
    fo = lambda x, N: mu / (R * x) ** 2 * math.sqrt(sum((n + 1) ** 2 * x ** (-2. * n) * (2 * n + 1) * (K / n ** 2) ** 2 for n in range(N + 1, 400)))
    print(f"    {nm:5s} " + ", ".join(f"N={N}: {brentq(lambda x: fo(x, N) - 1e-9, 1.05, 60):.2f}" for N in (2, 4, 8, 20)))
rho_iss = (100. / DAY) / (0.0063 * math.sqrt(GM_E * (R_E + 415e3)))
print(f"  ISS: losing 100 m a day with Cd A/m = 0.0063 m2/kg needs a mean density of {rho_iss:.2e} kg/m3 at 415 km")
print("  distance at which a body's degree-2 acceleration, at most 3 J2 mu R^2/r^4, falls to 1e-11 m/s2:")
far = lambda mu, R, J2: (3 * J2 * mu * R * R / 1e-11) ** 0.25
print("    " + ", ".join(f"{nm} {far(mu, R, J2) / 1e9:.3g} million km" for nm, mu, R, J2 in (
    ("Earth", GM_E, R_E, 1082.63e-6), ("Moon", GM_M, RG, 203.22e-6), ("Mars", GM["Mars"], 3396e3, 1956.6e-6),
    ("Jupiter", 126686531.9e9, 71492e3, 14696.5e-6), ("Saturn", 37931206.23e9, 60330e3, 16290.6e-6),
    ("Uranus", 5793951.3e9, 25559e3, 3509.3e-6), ("Neptune", 6835099.97e9, 25225e3, 3401.7e-6))))
print(f"  J2 of Mars at the distance of Phobos, 9376 km, in the equator plane: {1.5 * 1956.6e-6 * GM['Mars'] * 3396e3 ** 2 / 9376e3 ** 4:.2e} m/s2")
print(f"  degree-50 terms at the lowest lunar ground, 9 km below the mean radius, against the reference sphere: x{(RG / 1728.4e3) ** 52:.2f}")
print(f"  pull of a 1e9 kg station at 100 m: {6.6743e-11 * 1e9 / 1e4:.2e} m/s2, drift in one hour {0.5 * 6.6743e-11 * 1e9 / 1e4 * 3600 ** 2:.0f} m; "
      f"Sun's relativistic term at 1 au over ten days {0.5 * 1.76e-10 * (10 * DAY) ** 2:.0f} m")
a_, e_, th_ = 6781.5e3, 0.0005, math.cos(math.radians(51.6))
n_, g_ = math.sqrt(GM_E / a_ ** 3), 0.5 * JZ[0] * (R_E / a_) ** 2 / (1 - e_ * e_) ** 2
print(f"  second-order J2 node term, 403 km, 51.6 deg: {math.degrees(brouwer(a_, e_, math.radians(51.6), JZ[0], 0.)[2] + 3 * n_ * g_ * th_) * 30 * DAY:+.3f} deg in 30 days")
rs = np.random.default_rng(1).normal(size=(3, 200)); rs /= np.sqrt((rs * rs).sum(0))
F2_ = Field(GM_M, RG, CM, SM, 2)
for alt in (100e3, 30e3):
    G2 = np.array([(F26.acc(rs * (R_M + alt) + d[:, None]) - F2_.acc(rs * (R_M + alt) + d[:, None])
                    - F26.acc(rs * (R_M + alt) - d[:, None]) + F2_.acc(rs * (R_M + alt) - d[:, None])) / 200. for d in np.eye(3) * 100.])
    rl = np.sqrt((G2 ** 2).sum((0, 1))) / (math.sqrt(6) * GM_M / (R_M + alt) ** 3)
    print(f"  gravity gradient from degrees 3 to 26 over the central one, Moon at {alt / 1e3:.0f} km: rms {100 * math.sqrt((rl ** 2).mean()):.2f}%, largest {100 * rl.max():.2f}%")
head("Table: Chebyshev ephemeris, degree 13 (14 coefficients), longest segment, in steps of 1%, that keeps to 0.5 m and to jumps of 1 cm and 1e-5 m/s where two join")
tot = 0.
for nm, a_, P_, e_ in (("Mercury", 57.909e9, 87.969, .2056), ("Venus", 108.21e9, 224.70, .0068), ("Earth", 149.6e9, 365.26, .0167), ("Mars", 227.94e9, 686.98, .0934),
                       ("Jupiter", 778.34e9, 4332.6, .0484), ("Saturn", 1426.7e9, 10759., .0539), ("Moon", 384.4e6, 27.32, .0549), ("Phobos", 9.376e6, .31891, .0151),
                       ("Deimos", 23.46e6, 1.2624, .0003), ("Io", 421.8e6, 1.769138, .0041), ("Europa", 671.1e6, 3.551181, .0094), ("Ganymede", 1070.4e6, 7.1546, .0013),
                       ("Callisto", 1882.7e6, 16.689, .0074), ("Enceladus", 238.0e6, 1.3702, .0047), ("Titan", 1221.9e6, 15.945, .0288), ("Triton", 354.8e6, 5.8769, .0)):
    def pos(M):
        E = M + e_ * np.sin(M)
        for _ in range(8):
            E = E - (E - e_ * np.sin(E) - M) / (1 - e_ * np.cos(E))
        return np.array([a_ * (np.cos(E) - e_), a_ * math.sqrt(1 - e_ * e_) * np.sin(E)])
    xn, xt = np.cos(np.pi * (np.arange(14) + .5) / 14), np.linspace(-1, 1, 101)
    n_ = P_                                                             # days
    while True:
        hw = math.pi * n_ / P_                                          # half a segment, as mean anomaly
        w = step = kick = 0.
        ends = None
        for k in range(300):
            at = hw * (2 * k + 1)
            cf = np.linalg.solve(Ch.chebvander(xn, 13), pos(at + hw * xn).T)
            w = max(w, np.sqrt(((Ch.chebval(xt, cf) - pos(at + hw * xt)) ** 2).sum(0)).max())
            d_ = Ch.chebder(cf) / (n_ * 43200.)
            if ends is not None:
                step, kick = max(step, np.linalg.norm(Ch.chebval(-1., cf) - ends[0])), max(kick, np.linalg.norm(Ch.chebval(-1., d_) - ends[1]))
            ends = Ch.chebval(1., cf), Ch.chebval(1., d_)
            if w > .5 or step > .01 or kick > 1e-5:
                break
        else:
            break
        n_ *= .99
    mb = 36525. / n_ * 3 * 14 * 8 / 1e6
    tot += mb
    print(f"  {nm:9s} {n_:8.3g} d, error {w:.2g} m, joints {step:.2g} m and {kick:.2g} m/s, {mb:8.2f} MB per century")
print(f"  total {tot:.0f} MB per century")
head("ORB-V25  small-body gravity: homogeneous triaxial ellipsoid (Phobos)")


def carlson_rd(x, y, z, nit=7):
    """symmetric elliptic integral R_D by duplication, fixed iteration count; arithmetic and square roots only"""
    s, f = 0., 1.
    for _ in range(nit):
        lam = math.sqrt(x * y) + math.sqrt(y * z) + math.sqrt(z * x)
        s += f / (math.sqrt(z) * (z + lam))
        f /= 4
        x, y, z = (x + lam) / 4, (y + lam) / 4, (z + lam) / 4
    m = (x + y + 3 * z) / 5
    X, Y = (m - x) / m, (m - y) / m
    Z = -(X + Y) / 3
    e2, e3 = X * Y - 6 * Z * Z, (3 * X * Y - 8 * Z * Z) * Z
    e4, e5 = 3 * (X * Y - Z * Z) * Z * Z, X * Y * Z ** 3
    return 3 * s + f / (m * math.sqrt(m)) * (1 - 3 * e2 / 14 + e3 / 6 + 9 * e2 * e2 / 88 - 3 * e4 / 22 - 9 * e2 * e3 / 52 + 3 * e5 / 26)


def g_ell(mu, ax, r):
    A2 = [a * a for a in ax]
    F = lambda L: sum(q * q / (a + L) for q, a in zip(r, A2)) - 1
    if F(0.) <= 0:
        L = 0.
    else:
        lo, hi = 0., float(r @ r)
        L = hi
        for _ in range(60):                       # Newton from below, monotone; bracket as a guard
            L = (lo + hi) / 2
            if F(L) > 0:
                lo = L
            else:
                hi = L
    p, q, s = (a + L for a in A2)
    return -mu * np.array([r[0] * carlson_rd(q, s, p), r[1] * carlson_rd(s, p, q), r[2] * carlson_rd(p, q, s)])


GP, AX = 0.0007087e9, (13030., 11400., 9140.)
g1 = [np.linspace(-a, a, 121)[:-1] + a / 120 for a in AX]
Gx, Gy, Gz = np.meshgrid(*g1, indexing="ij")
ins = (Gx / AX[0]) ** 2 + (Gy / AX[1]) ** 2 + (Gz / AX[2]) ** 2 <= 1
pts = np.array([Gx[ins], Gy[ins], Gz[ins]])
wm = 0.
for r in (np.array([14000., 3000., 2000.]), np.array([1000., 2000., 11000.]), np.array([4000., 12500., 1000.])):
    d = pts - r[:, None]
    gs = GP * (d / ((d * d).sum(0)) ** 1.5).mean(1)
    wm = max(wm, nrm(gs - g_ell(GP, AX, r)) / nrm(gs))
case("ORB-V25", f"ellipsoid gravity against a sum of {pts.shape[1]} mass elements, worst of 3 points", wm, 0., 0.01, "relative", rel=False)
gx, gz = nrm(g_ell(GP, AX, np.array([AX[0], 0, 0]))), nrm(g_ell(GP, AX, np.array([0, 0, AX[2]])))
R0 = 11080.
nP = 2 * math.pi / (0.31891 * DAY)
print(f"  Phobos surface gravity: long axis {gx * 1e3:.2f} mm/s2, pole {gz * 1e3:.2f} mm/s2; J2 = {(AX[0] ** 2 + AX[1] ** 2 - 2 * AX[2] ** 2) / (10 * R0 ** 2):.4f}, "
      f"C22 = {(AX[0] ** 2 - AX[1] ** 2) / (20 * R0 ** 2):.4f} (radius 11.08 km)")
print(f"  net at the point facing Mars, with tide and spin: {(gx - 3 * nP ** 2 * AX[0]) * 1e3:.2f} mm/s2; Hill radius {9376. * (0.0007087 / (3 * 42828.37)) ** (1 / 3):.1f} km")
head("Table: distance at which a planet system must be split into planet and moons (barycentre error below 1e-11 m/s2)")
for nm, mm in (("Earth", ((GM_M, 384.4e6),)), ("Jupiter", ((5959.9e9, 421.8e6), (3202.7e9, 671.1e6), (9887.8e9, 1070.4e6), (7179.3e9, 1882.7e6))),
               ("Saturn", ((8978.1e9, 1221.9e6),)), ("Uranus", ((226.9e9, 436.3e6), (205.3e9, 583.5e6))), ("Neptune", ((1428.5e9, 354.8e6),)), ("Pluto", ((106.1e9, 19.6e6),))):
    q = sum(3 * m * a_ * a_ for m, a_ in mm)
    print(f"  {nm:8s} {(q / 1e-11) ** 0.25 / AU:6.3f} au")
head("Local frame: why barycentric doubles cannot dock at 150 au")
x = 150 * AU
moved = 0.
for _ in range(1000):
    x += 0.01 * 0.01
print(f"  1 cm/s approach for 10 s in barycentric doubles moves {x - 150 * AU:.4g} m instead of 0.1 m; spacing {np.spacing(150 * AU) * 1e3:.2f} mm, at 1000 au {np.spacing(1000 * AU) * 1e3:.1f} mm; "
      f"in a 10 km local frame {np.spacing(1e4):.1g} m")
head("ORB-V27  Live burn on a moving anchor, 200 s at 5 m/s2")
Tb, hL, ve, ai = 200., 0.01, 450 * 9.80665, 5.0
ud = np.array([0.1, 0.9, -0.3]); ud /= nrm(ud)
f_b = lambda t, y: np.concatenate([y[3:], -GM_E * y[:3] / nrm(y[:3]) ** 3 + zonal(y[:3]) + ai / (1 - ai * t / ve) * ud])
ref = dop_fixed(f_b, 0, leo, 2.0, 100)
gr = lambda r: -GM_E * r / nrm(r) ** 3 + zonal(r)


def anchor(y, t):
    K0 = fz(t, y)
    yn, K = dop_step(fz, t, y, K0, 100.)
    at = dense(fz, t, y, yn, K, 100.)
    return lambda tt: at((tt - t) / 100.)


Y, tA = leo.copy(), 0.
at = anchor(Y, 0.)
rho, u, nreb = np.zeros(3), np.zeros(3), 0
R = Y[:3]
aG_ = gr(R + rho) - gr(R)
for i in range(int(Tb / hL)):
    t = i * hL
    dv = ve * math.log((1 - ai * t / ve) / (1 - ai * (t + hL) / ve)) * ud
    u = u + hL / 2 * aG_ + dv / 2
    rho = rho + hL * u
    A_new = at(t + hL)
    aG_ = gr(A_new[:3] + rho) - gr(A_new[:3])
    u = u + hL / 2 * aG_ + dv / 2
    if nrm(rho) > 10e3:
        Y2 = A_new + np.concatenate([rho, u])
        d = (A_new - Y2) + np.concatenate([rho, u])
        rho, u, nreb = d[:3], d[3:], nreb + 1
        at = anchor(Y2, t + hL)
        aG_ = gr(Y2[:3] + rho) - gr(Y2[:3])
        A_new = Y2
fin = A_new + np.concatenate([rho, u])
print(f"  {nreb} anchor moves; velocity gained {-ve * math.log(1 - ai * Tb / ve):.1f} m/s; velocity error {nrm(fin[3:] - ref[3:]):.2g} m/s")
case("ORB-V27", "position after the burn", nrm(fin[:3] - ref[:3]), 0., 0.1, "m", rel=False, src="DOP853, 2 s steps")

head("ORB-V39 to V41  thruster pulses, surface anchor, shared scene")
rng = np.random.default_rng(3)
# 60 thruster pulses in 60 s, each at a random time inside a step: ORB-M3 formula against exact restarts
tq = np.sort(rng.random(60) * 60.)
jq = rng.normal(0, 2e-3, (60, 3))                                   # m/s each
at, rho, u = anchor(leo, 0.), np.zeros(3), np.zeros(3)
Aq, aG_ = leo, np.zeros(3)
for i in range(6000):
    t = i * hL
    u = u + hL / 2 * aG_
    rho = rho + hL * u
    Aq = at(t + hL)
    aG_ = gr(Aq[:3] + rho) - gr(Aq[:3])
    u = u + hL / 2 * aG_
    for k in np.flatnonzero((tq >= t) & (tq < t + hL)):
        u, rho = u + jq[k], rho + jq[k] * (t + hL - tq[k])
yr, tl = leo.copy(), 0.
for k in range(60):
    yr = dop_step(fz, tl, yr, fz(tl, yr), tq[k] - tl)[0]
    yr = yr + np.concatenate([np.zeros(3), jq[k]]); tl = tq[k]
yr = dop_step(fz, tl, yr, fz(tl, yr), 60. - tl)[0]
case("ORB-V39", "position after 60 thruster pulses in 60 s", nrm(Aq[:3] + rho - yr[:3]) * 1e3, 0., 1., "mm", rel=False, src="exact restarts")
# surface anchor: 60 s of thrust fixed to the ground axes, from 900 m, against an inertial high-order run
la = math.radians(28.5)
Rs, om = R_E * np.array([math.cos(la), 0, math.sin(la)]), np.array([0, 0, W_E])
up, thr = Rs / nrm(Rs), 8.0 * Rs / nrm(Rs) + np.array([0, 1.5, 0])
rho, u = 900. * up, np.array([5., 20., -10.])
sf = lambda p, w: gr(Rs + p) - np.cross(om, np.cross(om, Rs + p)) - 2 * np.cross(om, w) + thr
a_ = sf(rho, u)
r0_, v0_ = Rs + rho, u + np.cross(om, Rs + rho)
for i in range(6000):
    uh = u + hL / 2 * a_
    rho = rho + hL * uh
    a_ = sf(rho, uh + hL / 2 * a_)
    u = uh + hL / 2 * a_
def spin(t):
    c, s = math.cos(W_E * t), math.sin(W_E * t)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.]])
yr = dop_fixed(lambda t, y: np.concatenate([y[3:], gr(y[:3]) + spin(t) @ thr]), 0, np.concatenate([r0_, v0_]), 1.0, 60)
case("ORB-V40", "position over the ground after 60 s on a surface anchor", nrm(spin(60.).T @ yr[:3] - Rs - rho) * 1e3, 0., 10., "mm", rel=False, src="DOP853, 1 s steps")
# shared scene: a second craft carried on the anchor of the first, 5 km away, for 600 s
at, rho, u = None, np.array([3000., -4000., 200.]), np.array([0.5, 1.0, -0.3])
y2, Y, Aq = leo + np.concatenate([rho, u]), leo.copy(), leo
aG_ = gr(Aq[:3] + rho) - gr(Aq[:3])
for i in range(60000):
    if i % 10000 == 0:
        Y, tA = Aq, i * hL
        at = anchor(Y, tA)
    u = u + hL / 2 * aG_
    rho = rho + hL * u
    Aq = at((i + 1) * hL)
    aG_ = gr(Aq[:3] + rho) - gr(Aq[:3])
    u = u + hL / 2 * aG_
y1 = dop_fixed(fz, 0, leo, 10., 60)
y2 = dop_fixed(fz, 0, y2, 10., 60)
case("ORB-V41", "distance between two craft in a shared scene after 600 s", nrm(rho - (y2 - y1)[:3]) * 1e3, 0., 1., "mm", rel=False, src="two separate high-order runs")
# sunlight on flat plates: a sphere of many plates against its closed form, C_r = 1 + 4/9 of the diffuse share
g_ = (np.arange(200000) + .5) / 200000
nz, az = 1 - 2 * g_, 2 * math.pi * ((np.arange(200000) * 0.6180339887498949) % 1)
c_ = np.maximum(nz, 0.)
crz = (4 * math.pi / 200000 * c_ * ((1 - 0.2) + 2 * (0.2 * c_ + 0.1 / 3) * nz)).sum() / math.pi
case("ORB-V44", "force on a sphere of flat plates, share of P A", crz, 1 + 4 / 9 * 0.1, 1e-3, "", src="closed form")
J22 = math.hypot(1.5746e-6, 0.9039e-6)
print(f"  geostationary east-west push, largest: {6 * GM_E * R_E ** 2 * J22 / 42164.17e3 ** 4:.3g} m/s2, {6 * GM_E * R_E ** 2 * J22 / 42164.17e3 ** 4 * 365.25 * DAY:.2f} m/s a year; "
      f"stable at {math.degrees(0.5 * math.atan2(-0.9039, 1.5746)) + 90:.1f} and {math.degrees(0.5 * math.atan2(-0.9039, 1.5746)) - 90:.1f} deg; box of 0.1 deg is {42164.17 * math.radians(0.1):.0f} km")

head("ORB-V37  Live step with sloshing propellant: the coupled solution of STR-M9 carried through ORB-M3")


def slosh_solve(ys, vs, m1, si, ws, zs, M0, J0, F, T, ax, h):
    """STR-M9 in one plane: mean sideways and turning acceleration of the rigid part, new slosh states"""
    d = 1 + zs * ws * h + (ws * h / 2) ** 2
    v0 = ((2 - d) * vs - ws ** 2 * h * ys) / d
    y0 = ys + h / 2 * (vs + v0)
    k, e = h / d, m1 * (1 - 1 / d)
    q = e * si + m1 * ax * h * k / 4
    f = -m1 * (v0 - vs) / h
    a, wd = np.linalg.solve([[M0 + e.sum(), (e * si).sum()], [q.sum(), J0 + (q * si).sum()]],
                            [F + f.sum(), T + (f * si + m1 * ax * (ys + y0) / 2).sum()])
    ai_ = a + wd * si
    return a, wd, y0 - h * k / 2 * ai_, v0 - k * ai_


M0s, J0s, axs, LGs = 700e3, 3e8, 20.0, 20.0           # rigid part, pitch inertia, axial acceleration, gimbal arm
m1s, sis = np.array([100e3, 50e3]), np.array([15., -5.])
wss, zss = 2 * math.pi * np.array([0.65, 0.5]), np.array([1e-3, 1e-3])
MTs = M0s + m1s.sum()
side = lambda t: MTs * axs * math.sin(math.radians(1.)) * (1. if t < 2 or 6 <= t < 8 else -1. if t < 6 else 0.)
e1, e2 = leo[3:] / nrm(leo[3:]), -leo[:3] / nrm(leo[:3])   # pitch plane: forward along the velocity, sideways down


def f_sl(t, y):
    r, v, th, om, ys, vs = y[:3], y[3:6], y[6], y[7], y[8:10], y[10:12]
    g = m1s * (2 * zss * wss * vs + wss ** 2 * ys)
    Fs = side(seg)
    a, wd = (Fs + g.sum()) / M0s, (-Fs * LGs + (g * sis + m1s * axs * ys).sum()) / J0s
    ac = -GM_E * r / nrm(r) ** 3 + zonal(r) + axs * (math.cos(th) * e1 + math.sin(th) * e2) + a * (math.cos(th) * e2 - math.sin(th) * e1)
    return np.concatenate([v, ac, [om, wd], vs, -2 * zss * wss * vs - wss ** 2 * ys - a - wd * sis])


yr = np.concatenate([leo, np.zeros(6)])
for seg, tend in ((0., 2.), (2., 6.), (6., 8.), (8., 60.)):
    yr = dop_fixed(f_sl, seg, yr, 0.1, round((tend - seg) * 10))
at, A0 = anchor(leo.copy(), 0.), leo[:3]
rho, u, th, om, ys, vs = np.zeros(3), np.zeros(3), 0., 0., np.zeros(2), np.zeros(2)
gd, ymax = np.zeros(3), 0.
for i in range(6000):
    Fs = side(i * hL + 1e-9)
    a, wd, ys, vs = slosh_solve(ys, vs, m1s, sis, wss, zss, M0s, J0s, Fs, -Fs * LGs, axs, hL)
    bod_a = lambda q: axs * (math.cos(q) * e1 + math.sin(q) * e2) + a * (math.cos(q) * e2 - math.sin(q) * e1)
    u = u + hL / 2 * (gd + bod_a(th))
    rho = rho + hL * u
    th, om = th + hL * om + hL ** 2 / 2 * wd, om + hL * wd
    A0 = at((i + 1) * hL)
    gd = gr(A0[:3] + rho) - gr(A0[:3])
    u = u + hL / 2 * (gd + bod_a(th))
    ymax = max(ymax, abs(ys).max())
print(f"  150 t sloshing on 700 t, 1 deg gimbal doublet, 60 s at 10 ms: largest slosh displacement {ymax:.2f} m, pitch at the end {math.degrees(th):.2f} deg")
case("ORB-V37", "position after 60 s with two sloshing tanks", nrm(A0[:3] + rho - yr[:3]), 0., 0.1, "m", rel=False, src="DOP853, 0.1 s steps")

head("ORB-V28  step limit near a small moon: passing Phobos at 30 km")
GMa, aP = GM["Mars"], 9.376e6
wP = math.sqrt(GMa / aP ** 3)
ph = lambda t: aP * np.array([math.cos(wP * t), math.sin(wP * t), 0.])
vP = aP * wP * np.array([0., 1., 0.])
y0 = np.concatenate([ph(0) + np.array([0., 0., 30e3]), vP + np.array([-3000., 1500., 0.])])
yb, _ = coast(kepler_f(GMa), 0, y0, -0.5 * DAY, 1e-3, gfun=grate(GMa))
f_ph = lambda t, y: np.concatenate([y[3:], -GMa * y[:3] / nrm(y[:3]) ** 3 + third(y[:3], ph(t), 0.0007087e9)])


def run_ph(limit):
    y, t, ev, T1 = yb.copy(), -0.5 * DAY, 0, 0.5 * DAY
    k, h = f_ph(t, y), 100.
    G = grate(GMa)
    while T1 - t > 1e-6:
        hh = min(h, T1 - t)
        if limit:
            d = y[:3] - ph(t)
            vr = y[3:] - aP * wP * np.array([-math.sin(wP * t), math.cos(wP * t), 0.])
            hh = min(hh, limit * nrm(d) / nrm(vr))
        yn, K = dop_step(f_ph, t, y, k, hh)
        ev += 12
        tv = 1e-3 * G(t, y)
        sc = np.array([1e-3] * 3 + [tv] * 3)
        e5, e3 = (E5_ @ K) / sc, (E3_ @ K) / sc
        n5, n3 = float(e5 @ e5), float(e3 @ e3)
        err = hh * n5 / math.sqrt(6 * (n5 + 0.01 * n3)) if n5 > 0 else 0.
        x = math.sqrt(math.sqrt(math.sqrt(err)))
        fac = 4.0 if x < 0.225 else 0.9 / x
        if err <= 1:
            t, y, k = t + hh, yn, K[12]
            h = max(h, hh * fac) if limit and fac > 1 and hh < h else hh * fac
        else:
            h = hh * max(0.25, fac)
    return y, ev


tight = dop_fixed(f_ph, -0.5 * DAY, yb, 5., int(DAY / 5))
y_no = coast(kepler_f(GMa), -0.5 * DAY, yb, 0.5 * DAY, 1e-4, gfun=grate(GMa))[0]
(ya, ea), (yl, el_) = run_ph(0.), run_ph(0.25)
print(f"  Phobos moves the craft {nrm(tight[:3] - y_no[:3]):.0f} m by half a day later. Error without the limit {nrm(ya[:3] - tight[:3]):.2f} m ({ea} evals), with it {nrm(yl[:3] - tight[:3]):.3f} m ({el_} evals)")
case("ORB-V28", "Phobos flyby with the step limit", nrm(yl[:3] - tight[:3]), 0., 1., "m", rel=False, src="fixed 5 s steps")

head("Coast in interplanetary cruise, 1 year, Sun with relativity, Earth and Mars, sunlight pressure")


def f_cr(t, y):
    r, v = y[:3], y[3:]
    R = nrm(r)
    k = GM_S / R ** 3
    a = -k * r * (1 - S0 / C_L * 1.3 * 0.02 * AU ** 2 / GM_S) + k / cc * ((4 * GM_S / R - v @ v) * r + 4 * (r @ v) * v)
    for nm, m in (("EMB", GM_EM), ("Mars", GM["Mars"])):
        a = a + third(r, planet(nm, jd(2020, 8, 10) + t / DAY)[0], m)
    return np.concatenate([v, a])


r1, v1 = planet("EMB", jd(2020, 8, 10))
y0 = np.concatenate([r1 * (1 + 0.02), v1 * 1.09])
yr = dop_fixed(f_cr, 0, y0, 365.25 * DAY / 300, 300)      # reference: fixed 1.2-day steps
yr2 = dop_fixed(f_cr, 0, y0, 365.25 * DAY / 200, 200)
print(f"  reference run converged to {nrm(yr[:3] - yr2[:3]):.2g} m, so errors below that are not resolved")
for tol in (1., 1e-1, 1e-3):
    y, st = coast(f_cr, 0, y0, 365.25 * DAY, tol, gfun=grate(GM_S), h0=1e4)
    print(f"  tolerance {tol:g} m: error {nrm(y[:3] - yr[:3]):.3g} m after 1 year, {st.ns} steps, {st.ev} evaluations, mean step {365.25 / st.ns:.1f} d")
case("ORB-V24", "cruise position error, 1 year, Coast tolerance", nrm(y[:3] - yr[:3]) / 1e3, 0., 1., "km", rel=False, src="tight run")

head("Time per evaluation in this interpreted script (NumPy). Compiled estimates in the document use operation counts.")
r = np.array([1.2e6, -0.9e6, 1.1e6])
F8 = Field(GM_M, RG, CM, SM, 8)
for nm, fn, nn in (("two-body", lambda: kE(0, leo), 20000), ("two-body + J2..J4", lambda: fz(0, leo), 5000), ("harmonics degree 8", lambda: F8.acc(r[:, None]), 1000),
                   ("harmonics degree 26", lambda: F26.acc(r[:, None]), 300), ("harmonics degree 26, 1000 points", lambda: F26.acc(np.outer(r, np.ones(1000))), 10),
                   ("Chebyshev Moon + Sun", lambda: bod(1e5), 2000), ("Lambert", lambda: lambert(r1, 1.5 * r2, 2e7, GM_S), 500)):
    t0 = time.perf_counter()
    for _ in range(nn):
        fn()
    print(f"  {nm:34s} {(time.perf_counter() - t0) / nn * 1e6:8.1f} us")
for N in (4, 8, 20, 30, 50, 100):
    print(f"  harmonics degree {N:3d}: about {28 * (N + 1) * (N + 2) // 2:6d} operations")

head("Summary")
bad = [i for i, v in RESULTS if v == "MISS"]
fits = [i for i, v in RESULTS if v == "FIT"]
print(f"{len(RESULTS)} cases: {len(RESULTS) - len(bad) - len(fits)} PASS, {len(bad)} MISS {bad}, {len(fits)} FIT {fits}")
print(f"run time {time.time() - START:.1f} s")
