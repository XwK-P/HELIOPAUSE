"""Evidence for docs/simulation/missions/escape-probe.md. This is not game code.

Part 1 reconstructs Pioneer 10 and Voyager 1 from launch and encounter data with a Sun-plus-planets
model. Part 2 searches Earth-Jupiter launch windows from 1955 to 1980 for a probe that leaves the
Solar System after one Jupiter flyby, and works out its launcher, radiation, power and radio limits.

Planet positions are the JPL approximate Keplerian elements for 1800 to 2050, heliocentric, ecliptic
and equinox of J2000. Distances are km, speeds km/s, times Julian dates in TDB. Launch and encounter
times published in UTC are used without the 42 to 51 s offset, which moves a planet by under 700 km.
Python standard library, numpy and scipy only.

Published values marked "(read)" in the output were read in the sources listed in the document, and so were the
planet elements and their stated errors. The Centaur and Saturn stage masses and the 65.9 deg inclination at Saturn were entered
from memory and are unconfirmed.
"FIT" marks a comparison in which an input or the tolerance was chosen after seeing the answer; a fit is not a pass.
Tolerances that are foundations defaults: 1% for speed, 2% of flight time for event times, 5% for performance.
"""
import math
import time
import warnings

import numpy as np
from scipy.integrate import solve_ivp
from scipy.interpolate import CubicSpline
from scipy.optimize import brentq

warnings.filterwarnings("ignore", category=RuntimeWarning)
START, RESULTS = time.time(), []
AU, DAY, YEAR, C, KB, G0 = 149597870.7, 86400., 365.25, 299792.458, 1.380649e-23, 9.80665e-3
GMS, GME, RE = 132712440041.279, 398600.435507, 6378.1366
GM = {"EMB": 403503.235625, "Jupiter": 126712764.1, "Saturn": 37940584.8418, "Uranus": 5794556.4, "Neptune": 6836527.10058}
RJ, RS, EPS = 71492., 60268., math.radians(84381.412 / 3600)


def head(s):
    print(f"\n=== {s}  [{time.time() - START:.1f} s]")


def info(s):
    print("    " + s)


def case(ident, what, got, pub, tol, unit="", rel=True, note="(read)", fit=""):
    err = (got - pub) / abs(pub) if rel else got - pub
    ok = abs(err) <= tol
    RESULTS.append((ident, "FIT" if fit and ok else "PASS" if ok else "MISS"))
    e, t = (f"{100 * err:+.2f}%", f"{100 * tol:g}%") if rel else (f"{err:+.4g} {unit}", f"{tol:g} {unit}")
    print(f"{ident:8s} {what}: computed {got:.7g} {unit}, published {pub:.7g} {unit}, error {e}, tolerance {t}: "
          f"{RESULTS[-1][1]} {note}" + (f"; fit because {fit}" if fit and ok else ""))


PLANE, TOL = "the outgoing plane was chosen to match the published orbit", "the tolerance was set after a first run"


# ================================================================ dates, planets, vectors
def jd(y, m, d, h=0, mi=0, s=0):
    a = (14 - m) // 12
    yy, mm = y + 4800 - a, m + 12 * a - 3
    return d + (153 * mm + 2) // 5 + 365 * yy + yy // 4 - yy // 100 + yy // 400 - 32045.5 + (h + mi / 60 + s / 3600) / 24


def cal(j):
    j = int(j + .5)
    f = j + 1401 + (((4 * j + 274277) // 146097) * 3) // 4 - 38
    e = 4 * f + 3
    h = 5 * ((e % 1461) // 4) + 2
    M = (h // 153 + 2) % 12 + 1
    return f"{e // 1461 - 4716 + (14 - M) // 12}-{M:02d}-{(h % 153) // 5 + 1:02d}"


def dec_year(j):
    return 2000 + (j - 2451545) / YEAR


# a (au), e, inclination, mean longitude, longitude of perihelion, node (deg), each with its rate per century
EL = {"EMB": (1.00000261, .00000562, .01671123, -.00004392, -.00001531, -.01294668, 100.46457166, 35999.37244981,
              102.93768193, .32327364, 0., 0.),
      "Jupiter": (5.20288700, -.00011607, .04838624, -.00013253, 1.30439695, -.00183714, 34.39644051, 3034.74612775,
                  14.72847983, .21252668, 100.47390909, .20469106),
      "Saturn": (9.53667594, -.00125060, .05386179, -.00050991, 2.48599187, .00193609, 49.95424423, 1222.49362201,
                 92.59887831, -.41897216, 113.66242448, -.28867794),
      "Uranus": (19.18916464, -.00196176, .04725744, -.00004397, .77263783, -.00242939, 313.23810451, 428.48202785,
                 170.95427630, .40805281, 74.01692503, .04240589),
      "Neptune": (30.06992276, .00026291, .00859048, .00005105, 1.77004347, .00035372, -55.12002969, 218.45945325,
                  44.96476227, -.32241464, 131.78422574, -.00508664)}
SHIFT = {n: [0., 0.] for n in EL}          # test offsets: mean longitude (deg), semi-major axis (km)


def planet(name, j):
    T = (np.asarray(j, float) - 2451545) / 36525
    q = EL[name]
    a, e, I, L, w, O = [q[2 * k] + q[2 * k + 1] * T for k in range(6)]
    a, L = a * AU + SHIFT[name][1], L + SHIFT[name][0]
    M = (np.radians(L - w) + np.pi) % (2 * np.pi) - np.pi
    E = M + e * np.sin(M)
    for _ in range(8):
        E = E - (E - e * np.sin(E) - M) / (1 - e * np.cos(E))
    Ed = math.radians((q[7] - q[9]) / 36525 / DAY) / (1 - e * np.cos(E))
    b, o, O, I = a * np.sqrt(1 - e * e), np.radians(w - O), np.radians(O), np.radians(I)
    co, so, cO, sO, ci, si = np.cos(o), np.sin(o), np.cos(O), np.sin(O), np.cos(I), np.sin(I)
    P = np.array([co * cO - so * sO * ci, co * sO + so * cO * ci, so * si])
    Q = np.array([-so * cO - co * sO * ci, -so * sO + co * cO * ci, co * si])
    return P * a * (np.cos(E) - e) + Q * b * np.sin(E), -P * a * np.sin(E) * Ed + Q * b * np.cos(E) * Ed


def nrm(v):
    return np.sqrt((v * v).sum(0))


def eq2ecl(v):
    c, s = math.cos(EPS), math.sin(EPS)
    return np.array([v[0], c * v[1] + s * v[2], -s * v[1] + c * v[2]])


def ecl2eq(v):
    c, s = math.cos(EPS), math.sin(EPS)
    return np.array([v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]])


def ecl(lat, lon):
    a, b = np.radians(lat), np.radians(lon)
    return np.array([np.cos(a) * np.cos(b), np.cos(a) * np.sin(b), np.sin(a)])


def lonlat(u):
    return np.degrees(np.arctan2(u[1], u[0])) % 360, np.degrees(np.arcsin(u[2] / nrm(u)))


KJ, KS, KE = eq2ecl(ecl(64.495, 268.057)), eq2ecl(ecl(83.537, 40.589)), np.array([0., 0., 1.])      # poles: Jupiter, Saturn, ecliptic


# ================================================================ Lambert, vectorized (ORB-M11)
def lambert(r1, r2, tof, mu=GMS):
    c = r2 - r1
    cn, R1, R2 = nrm(c), nrm(r1), nrm(r2)
    s, i1, i2 = (R1 + R2 + cn) / 2, r1 / R1, r2 / R2
    h = np.cross(i1, i2, axis=0)
    h = h / nrm(h)
    sg = np.where(h[2] < 0, -1., 1.)
    L, h = np.sqrt(1 - cn / s) * sg, h * sg
    L2 = L * L
    L3, L5 = L2 * L, L2 * L2 * L
    T, T00, T1 = np.sqrt(2 * mu / s ** 3) * tof, np.arccos(L) + L * np.sqrt(1 - L2), 2 / 3 * (1 - L3)
    x = np.where(T >= T00, (T00 / T) ** (2 / 3) - 1,
                 np.where(T < T1, 2.5 * T1 * (T1 - T) / (T * (1 - L5)) + 1, (T00 / T) ** np.log2(T1 / T00) - 1))
    for _ in range(8):
        u = 1 - x * x
        u = np.where(np.abs(u) < 1e-7, 1e-7, u)
        y = np.sqrt(1 - L2 * u)
        a = np.where(u > 0, np.arccos(np.clip(x * y + L * u, -1, 1)), np.arccosh(np.maximum(x * y + L * u, 1)))
        t = (a / np.sqrt(np.abs(u)) - x + L * y) / u
        d1 = (3 * t * x - 2 + 2 * L3 * x / y) / u
        d2 = (3 * t + 5 * x * d1 + 2 * (1 - L2) * L3 / y ** 3) / u
        d3 = (7 * x * d2 + 8 * d1 - 6 * (1 - L2) * L5 * x / y ** 5) / u
        f = t - T
        x = x - f * (d1 * d1 - f * d2 / 2) / (d1 * (d1 * d1 - f * d2) + d3 * f * f / 6)
    y = np.sqrt(1 - L2 * (1 - x * x))
    g, ro = np.sqrt(mu * s / 2), (R1 - R2) / cn
    vt = g * np.sqrt(1 - ro * ro) * (y + L * x)
    t1, t2 = np.cross(h, i1, axis=0), np.cross(h, i2, axis=0)
    return (g * ((L * y - x) - ro * (L * y + x)) / R1 * i1 + vt / R1 * t1,
            -g * ((L * y - x) + ro * (L * y + x)) / R2 * i2 + vt / R2 * t2)


def leg(p0, j0, p1, j1):
    "patched-conic leg between two dates: both planets' states, departure and arrival excess velocity"
    (r1, v1), (r2, v2) = planet(p0, j0), planet(p1, j1)
    a, b = lambert(r1[:, None], r2[:, None], np.array([(j1 - j0) * DAY]))
    return r1, v1, r2, v2, a[:, 0] - v1, b[:, 0] - v2


def asym(r, v, mu=GMS):
    "excess speed, unit vector of the outgoing asymptote, semi-major axis, eccentricity"
    en, h = (v * v).sum(0) / 2 - mu / nrm(r), np.cross(r, v, axis=0)
    ev = np.cross(v, h, axis=0) / mu - r / nrm(r)
    e = nrm(ev)
    P = ev / e
    Q = np.cross(h / nrm(h), P, axis=0)
    return np.sqrt(np.maximum(2 * en, 0)), -P / e + Q * np.sqrt(np.maximum(1 - 1 / e ** 2, 0)), -mu / (2 * en), e


def t_out(r, v, R, mu=GMS):
    "seconds from a state on a hyperbola to distance R outbound"
    _, _, a, e = asym(r, v, mu)
    a = np.abs(a)
    F = lambda q: np.arccosh(np.maximum((1 + q / a) / e, 1))
    f0, f1 = np.sign((r * v).sum(0)) * F(nrm(r)), F(R)
    return np.sqrt(a ** 3 / mu) * ((e * np.sinh(f1) - f1) - (e * np.sinh(f0) - f0))


# ================================================================ Sun plus four giant planets
GIANTS = ("Jupiter", "Saturn", "Uranus", "Neptune")
GMV = np.array([GM[n] for n in GIANTS])


def make_ephemeris():
    g = np.arange(jd(1972, 1, 1), jd(2027, 1, 1), 8.)
    return CubicSpline(g, np.stack([planet(n, g)[0].T for n in GIANTS], axis=1))


def prop(y, j0, j1, eph):
    "heliocentric motion; the last term is the Sun's own acceleration toward each planet"
    def rhs(t, y):
        r, p = y[:3], eph(j0 + t / DAY)
        d = p - r
        a = -GMS * r / (r @ r) ** 1.5 + (GMV[:, None] * (d / ((d * d).sum(1) ** 1.5)[:, None] - p / ((p * p).sum(1) ** 1.5)[:, None])).sum(0)
        return np.concatenate([y[3:], a])
    return solve_ivp(rhs, (0, (j1 - j0) * DAY), y, method="DOP853", rtol=1e-10, atol=1e-4).y[:, -1]


def plane_basis(S, k):
    T = np.cross(S, k)
    T /= np.linalg.norm(T)
    return T, np.cross(S, T)


def aim(vin, rp, inc, k, br, mu):
    "B vector (miss vector of the incoming asymptote) for a periapsis distance and an inclination to pole k; two solutions"
    s = np.linalg.norm(vin)
    S = vin / s
    T, R = plane_basis(S, k)
    th = math.asin(max(-1., min(1., math.cos(math.radians(inc)) / (R @ k))))
    th = th if br == 0 else math.pi - th
    return np.cross(S, math.cos(th) * T + math.sin(th) * R) * rp * math.sqrt(1 + 2 * mu / (rp * s * s))


def from_B(vin, B, mu):
    "planet-centered state at periapsis"
    s, b = np.linalg.norm(vin), np.linalg.norm(B)
    S, h = vin / s, np.cross(B, vin / s) / b
    e = math.sqrt(1 + (b * s * s / mu) ** 2)
    rp = mu / s ** 2 * (e - 1)
    P = S / e - math.sqrt(1 - 1 / e ** 2) * np.cross(h, S)
    return P * rp, np.cross(h, P) * math.sqrt(s * s + 2 * mu / rp)


def relative(y, name, j):
    "planet-centered hyperbola of a heliocentric state"
    p, v = planet(name, j)
    r, w, mu = y[:3] - p, y[3:] - v, GM[name]
    en, h = w @ w / 2 - mu / np.linalg.norm(r), np.cross(r, w)
    ev = np.cross(w, h) / mu - r / np.linalg.norm(r)
    e, a, H = np.linalg.norm(ev), -mu / (2 * en), h / np.linalg.norm(h)
    F = math.copysign(math.acosh(max((1 - np.linalg.norm(r) / a) / e, 1)), r @ w)
    S = ev / e / e + math.sqrt(1 - 1 / e ** 2) * np.cross(H, ev / e)
    return dict(q=a * (1 - e), e=e, t=-(e * math.sinh(F) - F) / math.sqrt(mu / abs(a) ** 3), h=H, vin=S * math.sqrt(2 * en),
                B=np.cross(S, H) * abs(a) * math.sqrt(e * e - 1))


def solve(F, x, dx, tol=1e-3, n=10):
    for _ in range(n):
        f = F(x)
        if np.abs(f).max() < tol:
            break
        J = np.array([(F(x + d) - f) / d.sum() for d in np.diag(dx)]).T
        x = x - np.linalg.solve(J, f)
    return x, np.abs(f).max()


def helio(y):
    vi, u, a, e = asym(y[:3, None], y[3:, None])
    h = np.cross(y[:3], y[3:])
    h /= np.linalg.norm(h)
    q = ecl2eq(h)
    return dict(vinf=vi[0], u=u[:, 0], a=a[0], e=e[0], i=math.degrees(math.acos(h[2])), ieq=math.degrees(math.acos(q[2])),
                node=math.degrees(math.atan2(q[0], -q[1])), r=np.linalg.norm(y[:3]) / AU, v=np.linalg.norm(y[3:]))


def inj(c3, h=185.):
    "speed at an injection altitude for a launch energy"
    return math.sqrt(c3 + 2 * GME / (RE + h))


# ---------------------------------------------------------------- Pioneer 10
P10L, P10J = jd(1972, 3, 3, 1, 49), jd(1973, 12, 4, 2, 25)


def pioneer(br, eph, rp=203240., full=True, inc=13.8):
    rE, vE, rJ, vJ, _, vi = leg("EMB", P10L, "Jupiter", P10J)

    def state(v):
        p, w = from_B(v, aim(v, rp, inc, KJ, br, GM["Jupiter"]), GM["Jupiter"])
        return np.concatenate([rJ + p, vJ + w])
    v, _ = solve(lambda v: (prop(state(v), P10J, P10L, eph)[:3] - rE) / 1e5, vi, np.array([1e-3] * 3))
    y = state(v)
    b = prop(y, P10J, P10L, eph)
    y87 = prop(y, P10J, jd(1987, 1, 1), eph)
    return dict(vj=np.linalg.norm(v), c3=((b[3:] - vE) ** 2).sum(), y87=y87, y03=prop(y87, jd(1987, 1, 1), jd(2003, 1, 23), eph) if full else None)


def voyager(eph, br=0, pole=None, rs=184300.):
    tl, tj, ts, mu = jd(1977, 9, 5, 12, 56), jd(1979, 3, 5, 12, 5), jd(1980, 11, 12, 23, 46), GM["Jupiter"]
    rE, vE, rJ, vJ, vd, vi = leg("EMB", tl, "Jupiter", tj)
    vo = leg("Jupiter", tj, "Saturn", ts)[4]
    si, so = np.linalg.norm(vi), np.linalg.norm(vo)
    turn, s, h = math.acos(vi @ vo / si / so), (si + so) / 2, np.cross(vi, vo) / np.linalg.norm(np.cross(vi, vo))
    rp = (1 / math.sin(turn / 2) - 1) * mu / s ** 2
    out = dict(c3p=vd @ vd, si=si, so=so, turn=math.degrees(turn), rp0=rp)
    B, (T, R) = np.cross(vi / si, h) * rp * math.sqrt(1 + 2 * mu / rp / s ** 2), plane_basis(vi / si, KJ)
    x = np.concatenate([vi, [B @ T / 1e5, B @ R / 1e5, 0.]])

    def state(x):
        T, R = plane_basis(x[:3] / np.linalg.norm(x[:3]), KJ)
        p, w = from_B(x[:3], 1e5 * (x[3] * T + x[4] * R), mu)
        t = tj + x[5] / 24
        pj, vj = planet("Jupiter", t)
        return t, np.concatenate([pj + p, vj + w])

    def F(x, lead):
        t, y = state(x)
        q = relative(prop(y, t, ts - lead, eph), "Saturn", ts - lead)
        s = np.linalg.norm(q["vin"])
        T, R = plane_basis(q["vin"] / s, KE)
        m = q["B"] - aim(q["vin"], rs, 65.893904, KE if pole is None else pole, br, GM["Saturn"])
        return np.concatenate([(prop(y, t, tl, eph)[:3] - rE) / 1e5, [m @ T / 1e5, m @ R / 1e5, (q["t"] - lead * DAY) * s / 1e5]])
    dx = np.array([1e-5] * 3 + [1e-4] * 2 + [1e-3])
    x, _ = solve(lambda x: F(x, 20), x, dx, tol=1.)
    x, res = solve(lambda x: F(x, 2), x, dx, tol=2e-2, n=5)
    t, y = state(x)
    q = relative(y, "Jupiter", t)
    out.update(q=q["q"], e=q["e"], incl=math.degrees(math.acos(q["h"][2])), dt=x[5], res=res, c3=((prop(y, t, tl, eph)[3:] - vE) ** 2).sum())
    ys = prop(y, t, ts, eph)
    out["sat"] = relative(ys, "Saturn", ts)
    y = prop(ys, ts, jd(2004, 12, 16), eph)
    out["y04"], out["y12"] = y, prop(y, jd(2004, 12, 16), jd(2012, 8, 25), eph)
    return out


head("ESC-V1  patched legs between published dates")
EPH = make_ephemeris()
for nm, a, b in (("Pioneer 10", P10L, P10J),
                 ("Voyager 1", jd(1977, 9, 5, 12, 56), jd(1979, 3, 5, 12, 5)), ("Voyager 2", jd(1977, 8, 20, 14, 29), jd(1979, 7, 9, 22, 29))):
    q = leg("EMB", a, "Jupiter", b)
    info(f"{nm}: {b - a:.1f} d to Jupiter, C3 {q[4] @ q[4]:.1f} km2/s2 (speed {inj(q[4] @ q[4]):.2f} km/s at 185 km), excess speed at Jupiter {np.linalg.norm(q[5]):.2f} km/s")

head("ESC-V2  Pioneer 10")
for br in (0, 1):
    p = pioneer(br, EPH)
    h, k = helio(p["y87"]), helio(p["y03"])
    lo, la = lonlat(h["u"])
    info(f"{'northbound' if br == 0 else 'southbound'} solution: C3 {p['c3']:.2f}, excess speed at Jupiter {p['vj']:.3f} km/s; 1987: r {h['r']:.3f} au, v {h['v']:.3f} km/s, a {h['a']:.6g} km, e {h['e']:.5f}, "
         f"i(equator) {h['ieq']:.2f}, node(equator) {h['node']:.2f}, i(ecliptic) {h['i']:.2f} deg; leaves toward ecliptic longitude {lo:.1f}, latitude {la:.1f}; 2003-01-23: {k['r']:.2f} au, {k['v']:.3f} km/s")
    if br == 0:
        P10 = dict(p, h=h, k=k)
h, k = P10["h"], P10["k"]
info(f"distance at the last signal, 23 January 2003: {k['r']:.2f} au, published 82.1 au (read); no tolerance was set in advance, so this is not a case")
_h = helio(pioneer(0, EPH, rp=2.84 * 71372., full=False, inc=14.)["y87"])
info(f"with 2.84 radii of 71,372 km and 14 deg, as published: escape speed {1000 * (_h['vinf'] - h['vinf']):+.0f} m/s, 1987 distance {_h['r'] - h['r']:+.3f} au, plane {_h['ieq']:.2f} deg, node {_h['node']:.2f} deg")
case("ESC-V2a", "asymptotic escape speed", h["vinf"], math.sqrt(GMS / 1033394633.), .01, "km/s")
info("the two solutions differ by 2 m/s in escape speed; the northbound one was chosen because its plane matches, so ESC-V2c and V2d are fits")
case("ESC-V2b", "eccentricity of the escape orbit", h["e"], 1.733593601, .01, fit=TOL)
case("ESC-V2c", "inclination to Earth's equator", h["ieq"], 26.2488696, .5, "deg", rel=False, fit=PLANE)
case("ESC-V2d", "node on Earth's equator", h["node"], -3.3757430, .5, "deg", rel=False, fit=PLANE)
case("ESC-V2e", "distance from the Sun, 1 January 1987", h["r"], 5985144906. / AU, .01, "au", fit=TOL)

head("ESC-V3  Voyager 1")
V1 = voyager(EPH)
info(f"dates alone (patched conics): C3 {V1['c3p']:.1f}, excess speed at Jupiter in {V1['si']:.3f}, out {V1['so']:.3f} km/s, turn {V1['turn']:.1f} deg, closest approach {V1['rp0']:.0f} km")
info(f"converged to {V1['res'] * 1e5:.0f} km: C3 {V1['c3']:.1f}, Jupiter eccentricity {V1['e']:.4f}, inclination to the ecliptic {V1['incl']:.2f} deg; Saturn {V1['sat']['q']:.0f} km, e {V1['sat']['e']:.4f}")
h, g = helio(V1["y12"]), helio(V1["y04"])
lo, la = lonlat(h["u"])
info(f"2012: a {h['a']:.5g} km, e {h['e']:.4f}, i {h['i']:.2f} deg, asymptote longitude {lo:.1f} latitude {la:.1f}, position longitude {lonlat(V1['y12'][:3])[0]:.1f} latitude {lonlat(V1['y12'][:3])[1]:.1f}")
info("the source's reference plane for the 65.9 deg Saturn inclination was not known; other readings give, in 2012: " + ", ".join(
    f"{n} {helio(voyager(EPH, b, k)['y12'])['r']:.1f} au" for n, b, k in (("ecliptic, southbound", 1, None), ("Saturn's equator, one side", 0, KS), ("Saturn's equator, other side", 1, KS))))
info("the ecliptic, northbound, was chosen because it reproduces the published escape orbit, so ESC-V3c to V3e are fits; V3a and V3b change by under 0.1% and 1 h")
info(f"Saturn distance read as 3.09 radii of 60,330 km (186,400 km) in place of 184,300 km: 2012 distance {helio(voyager(EPH, rs=186400.)['y12'])['r']:.1f} au")
case("ESC-V3a", "Jupiter closest approach distance (published 4.89 radii of 71,398 km)", V1["q"], 4.89 * 71398., .02, "km", note="(read)", fit=TOL)
case("ESC-V3b", "Jupiter closest approach time", V1["dt"], 0., .02 * 546 * 24, "h", rel=False, note="(2% of the flight time; read)")
case("ESC-V3c", "speed relative to the Sun on 25 August 2012", h["v"], 17.043, .01, "km/s", note="(read; quoted for September 2012)", fit=PLANE)
case("ESC-V3d", "distance on 25 August 2012", h["r"], 121.7, .01, "au", fit=PLANE)
case("ESC-V3e", "distance on 16 December 2004 (termination shock)", g["r"], 94.0, .01, "au", note="(read)", fit=PLANE)

# ================================================================ what the approximate planet positions cost
head("ESC-V4  sensitivity to the stated error of the planet positions")
base, b1 = pioneer(0, EPH, full=False), V1
hb = helio(base["y87"])
for nm, dL, da in (("Jupiter", 400. / 3600, 0.), ("Jupiter", 0., 600e3), ("Saturn", 600. / 3600, 0.), ("Saturn", 0., 1500e3)):
    SHIFT[nm][:] = [dL, da]
    e2 = make_ephemeris()
    t = f"{nm} moved {dL * 3600:.0f} arcsec along its orbit" if dL else f"{nm} moved {da:.0f} km outward"
    p = helio(pioneer(0, e2, full=False)["y87"])
    v = voyager(e2)
    k = helio(v["y12"])
    info(f"{t}: Pioneer 10 escape speed {1000 * (p['vinf'] - hb['vinf']):+.0f} m/s, 1987 distance {p['r'] - hb['r']:+.3f} au; Voyager 1 Jupiter distance {v['q'] - V1['q']:+.0f} km, "
         f"time {v['dt'] - V1['dt']:+.1f} h, 2012 distance {k['r'] - h['r']:+.2f} au")
    SHIFT[nm][:] = [0., 0.]
for nm, t in (("EMB", jd(1972, 3, 3)), ("Jupiter", jd(1973, 12, 4))):
    r, v = planet(nm, t)
    info(f"{nm} on {cal(t)}: {nrm(r) / AU:.4f} au, speed {nrm(v):.3f} km/s")

# ================================================================ a third flight of the same kind: New Horizons
head("ESC-V5  New Horizons, one Jupiter flyby, with the planner used for the window search")


def turn_toward(vin, vJ, rp):
    "excess velocity after a flyby at rp (Jupiter radii) that turns it straight toward Jupiter's own motion, and never past it"
    s = nrm(vin)
    i, j = vin / s, vJ / nrm(vJ)
    c = (i * j).sum(0)
    ang = np.arccos(c)
    d = np.minimum(2 * np.arcsin(1 / (1 + rp * RJ * s * s / GM["Jupiter"])), ang)
    p = j - c * i
    return s * (np.cos(d) * i + np.sin(d) * p / nrm(p)), d, ang


NHJ = jd(2007, 2, 28, 5, 43)
q = leg("EMB", jd(2006, 1, 19, 19, 0), "Jupiter", NHJ)
v = q[3] + turn_toward(q[5][:, None], q[3][:, None], 2304535. / RJ)[0][:, 0]
r_at = lambda j: brentq(lambda R: NHJ + t_out(q[2][:, None], v[:, None], np.array([R * AU]))[0] / DAY - j, 6, 60)
info(f"excess speed at Jupiter {np.linalg.norm(q[5]):.2f} km/s, speed at Jupiter's distance {np.linalg.norm(q[3] + q[5]):.2f} before and {np.linalg.norm(v):.2f} km/s after, escape speed {asym(q[2][:, None], v[:, None])[0][0]:.2f} km/s")
info(f"launch energy {q[4] @ q[4]:.1f} km2/s2, published 157.75 (read)")
case("ESC-V5a", "speed left after escaping Earth", math.sqrt(q[4] @ q[4]), math.sqrt(157.7502), .01, "km/s", note="(read)")
case("ESC-V5b", "distance from the Sun at Pluto, 14 July 2015", r_at(jd(2015, 7, 14, 11, 50)), 32.9, .01, "au", note="(read)", fit=TOL)

# ================================================================ heliosphere (SWX-M14, mean solar wind pressure)
NOSE = ecl(5.1, 255.7)
SHAPE = {"TS": (79.8, .15, .035, .20), "HP": (109.3, .35, .075, .23)}


TAIL = math.exp(2.576 * .4)                             # 99% range of the tail factor: divide and multiply by this


def boundary(k, u, T=1.):
    "au, along unit vector u (ecliptic): R0, sharpness, north-south term, polar term; T is the tail factor of SWX-M14, for the heliopause beyond 120 deg from the nose"
    R, al, a, b = SHAPE[k]
    c = np.tensordot(NOSE, u, 1)
    g = (2 / (1 + np.maximum(c, -.9))) ** al
    if k == "HP":
        g = np.where(c < -.5, 4 ** al + T * (g - 4 ** al), g)
    return R * g * (1 + a * u[2] + b * np.minimum(u[2] ** 2, .45))


def after(d, tof, r2, vJ, va, rp):
    "escape speed, asymptote, boundary distances and years from launch to each"
    vo, turn, ang = turn_toward(va, vJ, rp)
    v = vJ + vo
    vi, u, a, e = asym(r2, v)
    ok = a < 0
    yr = lambda R: np.where(ok, tof + t_out(r2, v, np.where(ok, R, 1.) * AU) / DAY, 1e9) / YEAR
    TS, HP = boundary("TS", u), boundary("HP", u)
    lo, hi = [np.maximum(boundary("HP", u, T), TS) for T in (1 / TAIL, TAIL)]
    return dict(HPlo=lo, HPhi=hi, ylo=yr(lo), yhi=yr(hi), y200=yr(np.full(len(d), 200.)), y2000=yr(np.full(len(d), 2000.)), vesc=vi, u=u, turn=turn, ang=ang, TS=TS, HP=HP, yTS=yr(TS), yHP=yr(HP), y120=yr(np.full(len(d), 120.)), y82=yr(np.full(len(d), 82.)))


def reach(y, j, R):
    "calendar year at which a heliocentric state at date j passes distance R (au)"
    return dec_year(j + t_out(y[:3, None], y[3:, None], np.array([R * AU]))[0] / DAY)


u = P10["h"]["u"]
R1_, R2_ = boundary("TS", u), boundary("HP", u)
info(f"Pioneer 10's own direction is {math.degrees(math.acos(NOSE @ u)):.0f} deg from the nose: model shock {R1_:.0f} au in {reach(P10['y87'], jd(1987, 1, 1), R1_):.0f}, heliopause {R2_:.0f} au in {reach(P10['y87'], jd(1987, 1, 1), R2_):.0f}")

head("Launch windows, 1955 to 1980")
DEP = np.arange(jd(1955, 1, 1), jd(1981, 1, 1), 3.)
D, TOF = [x.ravel() for x in np.meshgrid(DEP, np.arange(360., 1000., 10.), indexing="ij")]
(R1, VE), (R2, VJ) = planet("EMB", D), planet("Jupiter", D + TOF)
_a, _b = lambert(R1, R2, TOF * DAY)
VD, VA = _a - VE, _b - VJ
C3 = (VD ** 2).sum(0)
DLA = np.degrees(np.arcsin((math.sin(EPS) * VD[1] + math.cos(EPS) * VD[2]) / np.sqrt(C3)))
low = np.array([C3[D == x].min() for x in DEP])
WIN = [i for i in range(20, len(DEP) - 20) if low[i] == low[max(0, i - 60):i + 61].min()]
info(f"{len(D)} Lambert solutions, {len(WIN)} windows, mean spacing {np.diff(DEP[WIN]).mean():.0f} d")
BY = {}
for tag, cap, rp in (("A", 93., 2.84), ("B", 105., 4.9), ("C", 150., 4.9)):
    s = after(D, TOF, R2, VJ, VA, rp)
    print(f"  class {tag}: C3 up to {cap:.0f} km2/s2, flyby at {rp} Jupiter radii or farther")
    print("  launch      least   C3   declin.  flight  excess  escape  toward  from   shock      heliopause     cross   dep.   120 au")
    print("              C3             deg      d      km/s    km/s    lon    nose   au  yr      au    yr      year    days   yr")
    for i in WIN:
        m = (np.abs(D - DEP[i]) < 150) & (C3 <= cap)
        k = np.where(m)[0]
        if not len(k):
            print(f"  {cal(DEP[i])}  {low[i]:5.1f}  none")
            continue
        k = k[s["yHP"][k].argmin()]
        lo, la = lonlat(s["u"][:, k])
        off = math.degrees(math.acos(NOSE @ s["u"][:, k]))
        good = m & (s["yHP"] <= s["yHP"][k] + 1.)
        days = 3 * len(np.unique(D[good]))
        BY[tag, i] = dict(k=k, y=s["yHP"][k], off=off, lo=lo, vesc=s["vesc"][k], HP=s["HP"][k], cross=dec_year(D[k]) + s["yHP"][k], yTS=s["yTS"][k], TS=s["TS"][k], y82=s["y82"][k],
                          band=[(s[a][k], s[b][k], dec_year(D[k]) + s[b][k]) for a, b in (("HPlo", "ylo"), ("HP", "yHP"), ("HPhi", "yhi"))], y200=s["y200"][k], y2000=s["y2000"][k])
        print(f"  {cal(D[k])}  {low[i]:5.1f}  {C3[k]:5.1f}  {DLA[k]:+5.0f}   {TOF[k]:4.0f}   {np.linalg.norm(VA[:, k]):6.2f}  {s['vesc'][k]:6.2f}   {lo:4.0f}   {off:4.0f}   {s['TS'][k]:3.0f} {s['yTS'][k]:5.1f}   "
              f"{s['HP'][k]:4.0f}  {s['yHP'][k]:5.1f}   {dec_year(D[k]) + s['yHP'][k]:6.1f}   {days:3d}   {s['y120'][k]:5.1f}")
worst = 0.
for i in WIN:                                          # any flyby plane, distances from the class limit outward
    for tag, cap, rmin in (("A", 93., 2.84), ("B", 105., 4.9), ("C", 150., 4.9)):
        if BY[("B", i)]["y"] > 40:
            continue
        w = np.where((np.abs(D - DEP[i]) < 150) & (C3 <= cap))[0]
        sv = nrm(VA[:, w])
        S, j = VA[:, w] / sv, VJ[:, w] / nrm(VJ[:, w])
        P = j - (S * j).sum(0) * S
        P /= nrm(P)
        Q, best = np.cross(S, P, axis=0), 1e9
        for rp in rmin * np.array([1., 1.3, 1.7, 2.3, 3.2]):
            tn = 2 * np.arcsin(1 / (1 + rp * RJ * sv * sv / GM["Jupiter"]))
            for th in np.radians(np.arange(-180, 180, 10)):
                vv = VJ[:, w] + sv * (np.cos(tn) * S + np.sin(tn) * (math.cos(th) * P + math.sin(th) * Q))
                _, uu, aa, _ = asym(R2[:, w], vv)
                yy = np.where(aa < 0, TOF[w] + t_out(R2[:, w], vv, np.where(aa < 0, boundary("HP", uu), 1.) * AU) / DAY, 1e9) / YEAR
                best = min(best, yy.min())
        worst = max(worst, 1 - best / BY[(tag, i)]["y"])
info(f"largest gain from any other flyby plane or distance, all classes, windows of 40 yr or less: {100 * worst:.1f}% of the trip")
print("  years from launch to the heliopause by window and launch energy limit, flyby at 4.9 radii or farther")
s49 = after(D, TOF, R2, VJ, VA, 4.9)
CAPS = (85, 90, 95, 100, 105, 120, 150)
print("  window   " + "".join(f"{c:7d}" for c in CAPS))
for i in WIN:
    row = []
    for c in CAPS:
        m = (np.abs(D - DEP[i]) < 150) & (C3 <= c)
        row.append(s49["yHP"][m].min() if m.any() else float("nan"))
    print(f"  {cal(DEP[i])[:7]}  " + "".join(f"{x:7.1f}" for x in row))

head("Flyby distance: speed against radiation")
# equatorial dose rate behind 2.74 g/cm2 of aluminum and depth factors, from SWX-M10
JR, JD_ = np.array([1.5, 3, 5.9, 9.4, 15, 26.3, 45]), np.array([920, 1400, 720, 180, 2.7, .0034, 5.6e-6])
JX, JA = np.array([.686, 2.74, 5.14, 8.23, 11., 20.]), np.array([6., 1., .337, .129, .069, .015])


def pass_dose(rp, vinf, tilt=10.):
    "krad(Si) behind 2.74 g/cm2 for one flyby in Jupiter's equator, dipole tilted by 10 deg"
    mu, a = GM["Jupiter"], GM["Jupiter"] / vinf ** 2 / RJ
    e = 1 + rp / a
    F = np.linspace(-1, 1, 20001) * math.acosh((1 + 60 / a) / e)
    r, t = a * (e * np.cosh(F) - 1), (e * np.sinh(F) - F) * math.sqrt((a * RJ) ** 3 / mu) / DAY
    lam = np.radians(tilt) * np.sin(2 * math.pi * t / .41354)
    c = np.cos(lam) ** 2
    f = np.exp(np.interp(np.log(np.clip(r / c, 1.5, 45)), np.log(JR), np.log(JD_))) * (np.sqrt(4 - 3 * c) / c ** 3) ** -.8
    return np.trapezoid(f, t) / 10


k = BY["B", min(BY[k] ["y"] and (BY[k]["y"], k[1]) for k in BY if k[0] == "B")[1]]["k"]
sel = slice(k, k + 1)
vinf = np.linalg.norm(VA[:, k])
info(f"launch {cal(D[k])}, C3 {C3[k]:.1f}, excess speed at Jupiter {vinf:.2f} km/s")
for rp in (1.5, 2., 2.4, 2.7, 2.84, 3.5, 4.9, 6., 8., 10., 15., 20., 30.):
    q = after(D[sel], TOF[sel], R2[:, sel], VJ[:, sel], VA[:, sel], rp)
    x = pass_dose(rp, vinf)
    info(f"{rp:5.2f} radii: turn {math.degrees(q['turn'][0]):5.1f} of {math.degrees(q['ang'][0]):.1f} deg, escape {q['vesc'][0]:6.2f} km/s, heliopause {q['HP'][0]:.0f} au after {q['yHP'][0]:5.1f} yr; "
         f"dose behind 2.74 g/cm2 {x:7.3g} krad, 0.69 g/cm2 {6 * x:7.3g}, 8.2 g/cm2 {.129 * x:7.3g}")
info(f"Pioneer 10 pass, 2.84 radii at 8.5 km/s: {pass_dose(2.84, 8.52):.0f} krad behind 2.74 g/cm2, {6 * pass_dose(2.84, 8.52):.0f} behind 0.69; Voyager 1 pass, 4.88 radii at 10.8 km/s: {pass_dose(4.88, 10.8):.0f} and {6 * pass_dose(4.88, 10.8):.0f}")

# ================================================================ launchers
head("ESC-V6  what period launchers can throw")
KICK = (1039.6, 83.1, 283.6)                                         # TE-M-364-4: propellant, burnout mass (kg), vacuum specific impulse (s)
STAGE = {"Atlas-Centaur": (13490., 1850., 444.), "Titan IIIE-Centaur": (13600., 1950., 444.)}      # Centaur propellant, burnout, specific impulse


def dv(isp, m0, m1):
    return isp * G0 * math.log(m0 / m1)


def end_speed(m, lv, kick, v0):
    "speed at 185 km after Centaur and the optional solid stage; v0 stands for everything the lower stages do, less losses"
    p, d, isp = STAGE[lv]
    top = m + (KICK[0] + KICK[1] if kick else 0)
    return v0 + dv(isp, top + p + d, top + d) + (dv(KICK[2], top, m + KICK[1]) if kick else 0)


V0 = {"Atlas-Centaur": brentq(lambda v: end_speed(258., "Atlas-Centaur", True, v) - inj(P10["c3"]), 0, 9),
      "Titan IIIE-Centaur": brentq(lambda v: end_speed(822., "Titan IIIE-Centaur", True, v) - inj(V1["c3"]), 0, 9)}
info("speed credited to the lower stages, fitted to one flight each: " + ", ".join(f"{k} {v:.2f} km/s" for k, v in V0.items()))
c3of = lambda m, lv, kick: end_speed(m, lv, kick, V0[lv]) ** 2 - inj(0) ** 2
info(f"tests on other flights: Surveyor 1 (995 kg, Atlas-Centaur, no solid stage) C3 {c3of(995., 'Atlas-Centaur', False):.1f} km2/s2; Viking (3527 kg, Titan IIIE-Centaur, no solid stage) C3 {c3of(3527., 'Titan IIIE-Centaur', False):.1f}")


def payload(c3, lv, kick):
    f = lambda m: end_speed(m, lv, kick, V0[lv]) - inj(c3)
    return brentq(f, 1., 30000.) if f(1.) > 0 else 0.


for lv, c in (("Atlas-Centaur", 93.), ("Titan IIIE-Centaur", 105.)):
    m, V0[lv] = payload(c, lv, True), V0[lv] - .1
    info(f"100 m/s less from the {lv} stages at C3 {c:.0f}: payload {100 * (payload(c, lv, True) / m - 1):+.0f}%")
    V0[lv] += .1


def saturn5(c3, centaur):
    "third stage restarted from a 185 km orbit with 73 t of propellant left and 15.5 t burnout with instrument unit, then an optional Centaur"
    def f(m):
        top, v = m + (13600. + 1950. if centaur else 0), math.sqrt(GME / (RE + 185)) + 0.
        return v + dv(421., top + 73000. + 15500., top + 15500.) + (dv(444., top, m + 1950.) if centaur else 0) - inj(c3)
    return brentq(f, 1., 80000.) if f(1.) > 0 else 0.


print("    C3, km2/s2          " + "".join(f"{c:7d}" for c in (0, 75, 85, 93, 105, 120, 150)))
for nm, f in (("Atlas-Centaur-solid", lambda c: payload(c, "Atlas-Centaur", True)), ("Titan IIIE-Centaur", lambda c: payload(c, "Titan IIIE-Centaur", False)),
              ("Titan-Centaur-solid", lambda c: payload(c, "Titan IIIE-Centaur", True)), ("Saturn V", lambda c: saturn5(c, False)), ("Saturn V-Centaur", lambda c: saturn5(c, True))):
    print(f"    {nm:20s}" + "".join(f"{f(c):7.0f}" for c in (0, 75, 85, 93, 105, 120, 150)))
vc = math.sqrt(GME / (RE + 185))
info(f"a 258 kg probe on Titan IIIE-Centaur with the solid stage: C3 {c3of(258., 'Titan IIIE-Centaur', True):.0f} km2/s2")
for c in (85, 93, 105, 150):
    info(f"C3 {c}: {inj(c):.2f} km/s at 185 km, {inj(c) - vc:.2f} km/s above circular orbit")

# ================================================================ power
head("ESC-V7  generator output")
LAM = math.log(2) / 87.7
PV = lambda t: 471. * np.exp(-LAM * t - .0317 * np.asarray(t, float) ** .63)       # three Voyager-type units, THP-M15
PP = lambda t: 160. * np.exp(-LAM * t - .0597 * np.asarray(t, float) ** .719)         # four SNAP-19 units, THP-M15
case("ESC-V7a", "Pioneer 10 loss rate in 1987", (PP(14.5) - PP(15.5)), 2.6, .05, "W/yr", fit="THP-M15's row is fitted to this probe's output at the start of 1987 and after 29 years")
info(f"Pioneer 10 supply at its last telemetry, 30.15 yr after launch: {PP(30.15):.1f} W")
ok = PP(30.9) < 60
RESULTS.append(("ESC-V7b", "PASS" if ok else "MISS"))
print(f"ESC-V7b  Pioneer 10 supply at its last signal, 30.9 yr after launch: computed {PP(30.9):.1f} W, published under 60 W, error {max(0, PP(30.9) - 60):+.1f} W, tolerance 0 W: {RESULTS[-1][1]} (read)")
info(f"Pioneer-type supply falls to 60 W after {brentq(lambda t: PP(t) - 60, 5, 80):.1f} yr; Voyager-type supply falls to 200 W after {brentq(lambda t: PV(t) - 200, 5, 90):.1f} yr")
GOOD = [i for i in WIN if BY[("B", i)]["y"] <= 40]
info("good windows (Voyager class 40 yr or less): " + ", ".join(cal(DEP[i])[:7] for i in GOOD))
for tag, f, nm in (("A", PP, "Pioneer"), ("B", PV, "Voyager"), ("C", PP, "Pioneer"), ("C", PV, "Voyager")):
    y = [BY[(tag, i)]["y"] for i in GOOD]
    r = [BY[(tag, i)]["HP"] for i in GOOD]
    o = [BY[(tag, i)]["y"] for i in WIN if i not in GOOD]
    info(f"class {tag} in good windows: {min(y):.1f} to {max(y):.1f} yr, heliopause at {min(r):.0f} to {max(r):.0f} au; {nm}-type supply then {f(min(y)):.0f} to {f(max(y)):.0f} W. Other windows {min(o):.0f} to {max(o):.0f} yr")
info(f"generators for 100 W after 45 yr: {100 / PP(45) * 4:.0f} Pioneer-type units or {100 / PV(45) * 3:.1f} Voyager-type units")
for t in (0, 10, 20, 25, 30, 35, 40, 45, 50, 60):
    info(f"{t:3d} yr: Pioneer 10 type {PP(t):5.0f} W ({100 * PP(t) / 160:.0f}%), Voyager type {PV(t):5.0f} W ({100 * PV(t) / 471:.0f}%), fuel heat alone {100 * math.exp(-LAM * t):.0f}%")

# ================================================================ radio
head("ESC-V8  radio link (GNC-M16)")
db = lambda x: 10 * math.log10(x)
LSMALL, LREC = .3 + .05 / math.sin(math.radians(30)), 1.54   # polarization and ground pointing, air at 30 deg elevation; receiver
LOOPS = ((.2, "from 1995, two-way"), (.5, "1973 to 1995, two-way"), (.8, "the least at S band for a carrier made by the probe's own crystal"), (1.5, "the narrow setting of 1967"), (6., "from 1964"))      # one-sided carrier loop, Hz
S_BAND = (("26 m", 53.7, 16.), ("64 m", 61.4, 20.), ("70 m", 63.3, 20.))          # gain (dBi) and noise (K), GNC-M16
X_BAND = (("34 m", 68.3, 20.), ("64 m", 72.1, 22.), ("70 m", 74.2, 20.))
P_EIRP, P_F, P_EB = 70., 2.292e9, 3.                                              # Pioneer: 8 W, 2.74 m dish, coded
V_EIRP, V_F, V_EB = db(12.3e3) + 48.2, 8.415e9, 2.34                              # Voyager: 12.3 W, 3.66 m dish


def gain(D, f, eta=.6):
    return db(eta * (math.pi * D * f / (C * 1e3)) ** 2)


def cn0(eirp, f, Gr, T, au):
    "received power (dBm) and its ratio to the noise density (dB-Hz)"
    Pr = eirp + Gr - 20 * math.log10(4 * math.pi * au * AU * 1e3 * f / (C * 1e3)) - LSMALL
    return Pr, Pr - db(KB * T) - 30


def need_data(R, eb, kap=.1):
    "signal over noise density (dB-Hz) for rate R with a share kap of the power in the carrier, nothing held back"
    return db(R) + eb + LREC - db(1 - kap)


def need_lock(kap=.1, loop=.2):
    "the same for holding the carrier in a loop of this width (Hz), 10 dB above its noise"
    return 10 + db(loop) - db(kap)


def ends(eirp, f, Gr, T, need):
    "distance (au) at which the signal over noise density has fallen to this need"
    return 100 * 10 ** ((cn0(eirp, f, Gr, T, 100.)[1] - need) / 20)


def link_end(eirp, f, Gr, T, eb, R, kap=.1, loop=.2):
    return ends(eirp, f, Gr, T, max(need_data(R, eb, kap), need_lock(kap, loop)))


def best_rate(eirp, f, Gr, T, au, eb, loop=.2):
    "highest rate and its carrier share when the split of power is chosen for this distance; 2 dB held back above 40 bit/s"
    c = 10 ** (cn0(eirp, f, Gr, T, au)[1] / 10)
    kap = 10 * loop / c
    if kap >= 1:
        return 0., 1.
    r = c * (1 - kap) / 10 ** ((eb + LREC) / 10)
    return (max(r / 10 ** .2, 40.) if r > 40 else r), kap


def flown_rate(eirp, f, Gr, T, au, eb, kap=.1, loop=.2):
    "the same with a tenth of the power in the carrier"
    x = cn0(eirp, f, Gr, T, au)[1]
    if x < need_lock(kap, loop):
        return 0.
    r = 10 ** ((x - need_data(1., eb, kap)) / 10)
    return max(r / 10 ** .2, 40.) if r > 40 else r


for nm, eirp, f, eb, band, slow in (("Pioneer radio, 70 dBm radiated at 2.292 GHz", P_EIRP, P_F, P_EB, S_BAND, 16), ("Voyager radio, 89.1 dBm radiated at 8.415 GHz", V_EIRP, V_F, V_EB, X_BAND, 160)):
    for au in (110., 120., 137., 166.):
        info(f"{nm}, {au:.0f} au: " + "; ".join(f"{g} {flown_rate(eirp, f, G, T, au, eb):.3g} bit/s, {best_rate(eirp, f, G, T, au, eb)[0]:.3g} with {100 * best_rate(eirp, f, G, T, au, eb)[1]:.0f}% in the carrier" for g, G, T in band))
    info(f"{nm}: its {slow} bit/s rate runs out at " + ", ".join(f"{link_end(eirp, f, G, T, eb, slow):.0f} au into {g}" for g, G, T in band))
for loop, when in LOOPS:
    info(f"carrier with a tenth of the power is lost in a {loop} Hz loop ({when}) beyond " + "; ".join(f"{nm} " + ", ".join(f"{ends(e, f, G, T, need_lock(.1, loop)):.0f} au into {g}" for g, G, T in band)
         for nm, e, f, band in (("Pioneer radio", P_EIRP, P_F, S_BAND), ("Voyager radio", V_EIRP, V_F, X_BAND))[:1 if loop == .8 else 2]))
for kap in (.1, .25, .41):
    info(f"Pioneer radio with {100 * kap:.0f}% of its power in the carrier: " + "; ".join(f"{R} bit/s to " + ", ".join(f"{link_end(P_EIRP, P_F, G, T, P_EB, R, kap):.0f} au into {g}" for g, G, T in S_BAND) for R in (16, 8, 4, 2, 1)))
info("a quarter in the carrier and 2 bit/s, with the 0.5 Hz loop of 1973 to 1995: " + ", ".join(f"{link_end(P_EIRP, P_F, G, T, P_EB, 2, .25, .5):.0f} au into {g}" for g, G, T in S_BAND))
info("the same on the probe's own crystal, which needs a 0.8 Hz loop: " + ", ".join(f"{link_end(P_EIRP, P_F, G, T, P_EB, 2, .25, .8):.0f} au into {g}" for g, G, T in S_BAND)
     + "; with half its power in the carrier " + ", ".join(f"{link_end(P_EIRP, P_F, G, T, P_EB, 2, .5, .8):.0f} au into {g}" for g, G, T in S_BAND))
info("Pioneer's radio into the stations of the 1960s, a tenth in the carrier, with a 6 Hz and a 1.5 Hz loop: "
     + ", ".join(f"{ends(P_EIRP, P_F, G, T, need_lock(.1, 6.)):.1f} and {ends(P_EIRP, P_F, G, T, need_lock(.1, 1.5)):.1f} au into {g}" for g, G, T in (("26 m of 1964 at 55 K", 53.7, 55.), ("26 m of 1972 at 16 K", 53.7, 16.), ("64 m of 1966 at 25 K", 61.4, 25.))))
info("Voyager radio, slower steps of its ladder: " + "; ".join(f"{R} bit/s to " + ", ".join(f"{link_end(V_EIRP, V_F, G, T, V_EB, R):.0f} au into {g}" for g, G, T in X_BAND) for R in (40, 20, 10)))
Pr, x = cn0(P_EIRP, P_F, 63.3, 20., 80.2)
mg = x - need_data(16, P_EB)
info(f"Pioneer 10's last telemetry, 27 April 2002, 80.2 au, 16 bit/s into the 70 m antenna: {Pr:.1f} dBm, {mg:+.2f} dB of margin; with 2 dB held back the link would end at {link_end(P_EIRP, P_F, 63.3, 20., P_EB, 16) / 10 ** .1:.0f} au")
ok = mg >= 0
RESULTS.append(("ESC-V8a", "FIT" if ok else "MISS"))
print(f"ESC-V8a  margin of a link that is known to have worked: computed {mg:.2f} dB, published 0 dB or more, tolerance 0 dB: {RESULTS[-1][1]} (read); "
      "fit because GNC-M16 dropped its reserve for slow telemetry after this case missed by 0.8 dB")
E58 = db(5e3) + gain(2.74, .96e9)
for yr, T in ((1958, 1500.), (1961, 150.), (1962, 60.)):
    Pr, x = cn0(E58, .96e9, 46., T, 120.)
    info(f"a radio of the time, 5 W, 2.74 m dish, 0.96 GHz, uncoded, 26 m antenna of {yr} at {T:,.0f} K, 120 au: {Pr:.1f} dBm, "
         f"{need_lock(.1, 10.) - x:.0f} dB too weak to hold the carrier in a 10 Hz loop; carrier lost beyond {ends(E58, .96e9, 46., T, need_lock(.1, 10.)):.2f} au")
for nm, D_, f in (("Pioneer", 2.74, 2.292e9), ("Voyager", 3.66, 8.415e9)):
    th, off = 70 * C * 1e3 / f / D_, math.degrees(math.asin(1 / 120))
    info(f"{nm} beam {th:.2f} deg; Earth is up to {off:.2f} deg from the Sun seen from 120 au; a dish left pointing at the Sun loses up to {12 * (off / th) ** 2:.1f} dB")

# ================================================================ the designer's table
head("What the probe needs, by launch energy (good windows, flyby at 4.9 radii or farther)")
NEED, VC = 60., math.sqrt(GME / (RE + 185))                  # W that Pioneer 10 last ran on; circular speed at 185 km
units = lambda f, n, t, need=NEED: math.ceil(need / (f(t) / n) - 1e-9)
print("    C3   above   windows  years to     heliopause  SNAP-19 units  Voyager-type  Pioneer radio into 70 m,  into 64 m,")
print("         orbit   open     heliopause   au          for 60 W       units, 60 W   bit/s                     bit/s")
for c in (90, 93, 95, 100, 105, 120, 150):
    y, hp = [], []
    for i in GOOD:
        m = np.where((np.abs(D - DEP[i]) < 150) & (C3 <= c))[0]
        if len(m):
            k = m[s49["yHP"][m].argmin()]
            y.append(s49["yHP"][k]), hp.append(s49["HP"][k])
    r70, r64 = [[best_rate(P_EIRP, P_F, G, 20., a, P_EB)[0] for a in (max(hp), min(hp))] for G in (63.3, 61.4)]
    print(f"    {c:3d}  {inj(c) - VC:5.2f}   {len(y):2d}/{len(GOOD)}    {min(y):4.1f}-{max(y):4.1f}    {min(hp):3.0f}-{max(hp):3.0f}     {units(PP, 4, min(y))}-{units(PP, 4, max(y))}"
          f"            {units(PV, 3, min(y))}-{units(PV, 3, max(y))}           {r70[0]:.1f}-{r70[1]:.1f}                  {r64[0]:.1f}-{r64[1]:.1f}")
ya = [BY[("A", i)]["y"] for i in GOOD]
info(f"class A (C3 93, flyby at 2.84 radii): {units(PP, 4, min(ya))} to {units(PP, 4, max(ya))} SNAP-19 units or {units(PV, 3, min(ya))} to {units(PV, 3, max(ya))} Voyager-type unit for 60 W at the heliopause")
info(f"three Voyager-type units give {PV(49.):.0f} W after 49 yr, where Voyager 2 was still working; {PV(35.):.0f} W after 35 yr")
rng = lambda v, f="{:.0f}": f.format(min(v)) + (" to " + f.format(max(v)) if f.format(max(v)) != f.format(min(v)) else "")
for nm, W in (("good", GOOD), ("side", [i for i in WIN if i not in GOOD and BY[("B", i)]["off"] < 120]), ("tail", [i for i in WIN if BY[("B", i)]["off"] >= 120])):
    A, B, Cc = [[BY[(t, i)] for i in W] for t in "ABC"]
    info(f"{nm} windows ({', '.join(cal(DEP[i])[:4] for i in W)}): {rng([q['off'] for q in B])} deg from the nose")
    info(f"   Voyager class {rng([q['y'] for q in B])} yr, crossing {rng([int(q['cross']) for q in B], '{}')}, heliopause {rng([q['HP'] for q in B])} au, "
         f"{rng([PV(q['y']) for q in B])} W at the crossing, {rng([units(PV, 3, q['y'], 200.) for q in B], '{}')} units for 200 W; fast class {rng([q['y'] for q in Cc])} yr, crossing {rng([int(q['cross']) for q in Cc], '{}')}")
    info(f"   Pioneer class {rng([q['y'] for q in A])} yr, crossing {rng([int(q['cross']) for q in A], '{}')}, heliopause {rng([q['HP'] for q in A])} au, {rng([PP(q['y']) for q in A])} W at the crossing, "
         f"82 au after {rng([q['y82'] for q in A])} yr; for 60 W at the crossing {rng([units(PP, 4, q['y']) for q in A], '{}')} SNAP-19 units or {rng([units(PV, 3, q['y']) for q in A], '{}')} Voyager-type; "
         f"a radio split for that distance then carries {rng([best_rate(P_EIRP, P_F, 63.3, 20., q['HP'], P_EB)[0] for q in A], '{:.1f}')} bit/s into 70 m, {rng([best_rate(P_EIRP, P_F, 61.4, 20., q['HP'], P_EB)[0] for q in A], '{:.1f}')} into 64 m, "
         f"{rng([best_rate(P_EIRP, P_F, 53.7, 16., q['HP'], P_EB)[0] for q in A], '{:.2f}')} into 26 m")
print("  the document's table by window: least C3; Voyager class declination, angle from the nose, heliopause, years, crossing year, watts then; Pioneer class years, crossing year, SNAP-19 units for 60 W, bit/s into 70 m; fast class years")
for i in WIN:
    a, b, c = BY[("A", i)], BY[("B", i)], BY[("C", i)]
    print(f"  | {cal(DEP[i])[:7]} | {low[i]:.0f} | {DLA[b['k']]:+.0f} | {b['off']:.0f} | {b['HP']:.0f} | {b['y']:.0f} | {int(b['cross'])} | {PV(b['y']):.0f} | {a['y']:.0f} | {int(a['cross'])} | {units(PP, 4, a['y'])} | "
          f"{best_rate(P_EIRP, P_F, 63.3, 20., a['HP'], P_EB)[0]:.1f} | {c['y']:.0f} |")
print(f"  the tail windows' crossings for tail factors {1 / TAIL:.2f}, 1 and {TAIL:.2f} (99% of the estimate in document 14), paths fixed: heliopause au, years, calendar year, supply W, units for 200 W (Voyager class) or 60 W (Pioneer class)")
for tag, nm, f, n, need in (("B", "Voyager", PV, 3, 200.), ("A", "Pioneer", PP, 4, 60.), ("C", "fast", PV, 3, 200.)):
    for i in WIN:
        q = BY[(tag, i)]
        if q["off"] > 120:
            print(f"  {nm:8s} {cal(DEP[i])[:7]}  {q['off']:4.0f} deg from the nose  " + "   ".join(f"{h:4.0f} au {y:5.1f} yr {int(c)} {f(y):4.0f} W {units(f, n, y, need):2d} units" for h, y, c in q["band"]))
b200, b2000 = [[BY[("B", i)][k] for i in GOOD] for k in ("y200", "y2000")]
info(f"Voyager class in good windows reaches 200 au after {min(b200):.0f} to {max(b200):.0f} yr and 2,000 au after {min(b2000):.0f} to {max(b2000):.0f} yr")
info(f"35 years at Coast's limit of 100,000 times: {35 * YEAR * DAY / 1e5 / 3600:.1f} h")
y82 = [BY[("A", i)]["y82"] for i in GOOD]
info(f"class A in good windows reaches 82 au, where the flown 16 bit/s link ends, after {min(y82):.1f} to {max(y82):.1f} yr; its supply falls to 60 W after {brentq(lambda t: PP(t) - 60, 5, 80):.1f} yr")

# ================================================================ attitude propellant and clocks
head("Attitude propellant, warp time, light time")
H = 588. * 4.8 * 2 * math.pi / 60
info(f"spinning probe, 588 kg m2 at 4.8 rpm: {1e3 * H * math.radians(1) / 1.37 / (220 * 9.80665):.1f} g of hydrazine per degree of axis turn (thrusters on a 1.37 m arm, 220 s)")
info(f"27 kg of hydrazine in a 258 kg probe: {1e3 * dv(220., 258., 231.):.0f} m/s if all used for course changes")
surv = lambda lam, t, spare: math.exp(-lam * t) * (1 + (1 - math.exp(-.1 * lam * t)) / .1 if spare else 1)
for t in (31, 35, 45, 57):
    one, two = [surv(1 / 150, t, s) ** 4 for s in (False, True)]
    info(f"four electronic functions with FLR-M1's 150-year mean life after {t} yr: {100 * one:.0f}% of a fleet still works without spares, {100 * two:.0f}% with a switched-off spare of each that ages at a tenth of the rate")
info(f"35 years at 10 million times: {35 * YEAR * DAY / 1e7:.0f} s; one-way light time at 110 and 120 au: {110 * AU / C / 3600:.1f} and {120 * AU / C / 3600:.1f} h")
n = [sum(r == k for _, r in RESULTS) for k in ("PASS", "FIT", "MISS")]
print(f"\n{n[0]} PASS, {n[1]} FIT, {n[2]} MISS, {time.time() - START:.1f} s")
