"""Evidence for docs/simulation/missions/apollo-11.md. This is not game code.

Reconstructs Apollo 11 phase by phase and compares the result with published flight values. Each phase starts
from the published state at its beginning, so an error stays in the phase that made it. The launch runs from
release to orbit without a reset. Every case prints: identifier, computed value, published value, error,
tolerance, PASS, MISS or FIT. TARGET lines are published values that steering aims at, and CHECK lines compare
published figures with each other. Neither is counted.
FIT marks a case whose inputs were completed or tuned after a run had shown its result.

Sources, with the short names used below:
  AN   NASA SP-4029, Apollo by the Numbers
  MR   NASA, Apollo 11 Mission Report, November 1969
  FER  NASA, Saturn V Launch Vehicle Flight Evaluation Report, AS-506, September 1969
  LSJ  NASA, Apollo 11 Lunar Surface Journal
"unconfirmed" marks a value that was not found in a source that was opened.

Standard library, numpy and scipy only. Runs in under a minute.
"""
import math
import time

import numpy as np
from scipy.integrate import solve_ivp
from scipy.interpolate import make_interp_spline
from scipy.optimize import brentq, fsolve

START = time.time()
FT, NM, LB, LBF, G0, DEG = 0.3048, 1852.0, 0.45359237, 4.4482216152605, 9.80665, math.pi / 180
AS = DEG / 3600
GME, GMM, GMS = 398600.435507e9, 4902.800118e9, 132712440041.279e9      # reference/constants.md
RE, FE, J2, WE = 6378136.6, 1 / 298.257, 1.08263e-3, 2 * math.pi / (0.99726968 * 86400)
RM, WM = 1737.4e3, 2 * math.pi / (27.3217 * 86400)
RLS = 937.14 * NM                                                       # radius of the landing site, best estimate, MR table 5-IV
R = []


def head(s):
    print(f"\n=== {s}  [{time.time() - START:.1f} s]")


def case(cid, what, got, ref, tol, unit="", rel=True, fit=False):
    err = (got - ref) / abs(ref) if rel else got - ref
    res = "FIT" if fit else "PASS" if abs(err) <= tol else "MISS"
    R.append((cid, res))
    e, t = (f"{100 * err:+.2f}%", f"{100 * tol:g}%") if rel else (f"{err:+.4g} {unit}", f"{tol:g} {unit}")
    print(f"{cid:8s}{res:4s}  {what}: computed {got:.6g} {unit}, published {ref:.6g} {unit}, error {e}, tolerance {t}")


def info(s):
    print("        " + s)


def G(h, m, s):
    return h * 3600 + m * 60 + s


def hms(t):
    return f"{int(t // 3600)}:{int(t % 3600 // 60):02d}:{t % 60:04.1f}"


nrm = lambda a: math.sqrt(float(a @ a))
unit = lambda a: a / nrm(a)

# ---------------------------------------------------------------- published data (US units as published)
MASS = {  # AN, ground ignition weights, lb: dry, oxidizer, fuel, other; then the published total
    "S-IC": ((287531, 3305786, 1424889, 5442), 5023648),
    "S-II": ((79714, 819050, 158116, 1260), 1058140),
    "S-IVB": ((24852, 192497, 43608, 1656), 262613)}
INTER1, INTER2, IU, SPACECRAFT, TOTAL = 11477, 8076, 4275, 109646, 6477875
T_OECO1, T_IGN2, T_OECO2, T_IGN3, T_CO3 = 161.63, 164.0, 548.22, 552.20, 699.33                         # AN
TLI = G(2, 50, 13.03)
TLI_STATE = (180.581 * NM, 9.983, -164.8373, 35545.6 * FT, 7.367, 60.073)  # AN: altitude, geodetic latitude, longitude, speed, path angle, heading
MCC = G(26, 45, 1.77)
MCC_STATE = (109477.2 * NM, 6.00, -11.17, 5010.0 * FT, 76.88, 120.87)      # MR table 7-II, cutoff of the correction
PRE_STATE = (109475.3 * NM, 5.99, -11.16, 5025.0 * FT, 77.05, 120.88)      # MR table 7-II, its ignition at 26:44:58.64

# ---------------------------------------------------------------- Moon and Sun from Earth, km, ICRF axes, JPL Horizons (DE441), as in ORB-M1
# Moon every 6 h from 1969-07-16 06:00 TDB
MOON = np.array("""
-270613.54 265604.03 140798.52  -285593.82 252653.62 133591.09  -299762.21 238994.50 126007.32  -313074.86 224663.07 118067.55
-325489.77 209697.68 109793.16  -336966.92 194138.64 101206.55  -347468.35 178028.09 92331.11  -356958.27 161409.99 83191.21
-365403.22 144330.07 73812.15  -372772.06 126835.72 64220.11  -379036.22 108975.97 54442.13  -384169.67 90801.40 44506.08
-388149.14 72364.07 34440.61  -390954.16 53717.45 24275.07  -392567.21 34916.32 14039.53  -392973.81 16016.71 3764.70
-392162.65 -2924.22 -6518.14  -390125.73 -21848.25 -16777.18  -386858.43 -40696.23 -26980.13  -382359.66 -59408.20 -37094.29
-376632.02 -77923.50 -47086.64  -369681.86 -96180.90 -56923.90  -361519.44 -114118.79 -66572.61  -352159.06 -131675.30 -75999.24
-341619.15 -148788.52 -85170.26  -329922.41 -165396.66 -94052.29  -317095.91 -181438.29 -102612.18  -303171.21 -196852.54 -110817.14
-288184.38 -211579.42 -118634.93  -272176.14 -225559.99 -126033.94  -255191.88 -238736.74 -132983.38  -237281.68 -251053.86 -139453.47
-218500.31 -262457.57 -145415.58  -198907.21 -272896.48 -150842.43  -178566.40 -282321.91 -155708.32  -157546.35 -290688.34 -159989.27
-135919.86 -297953.69 -163663.28  -113763.83 -304079.77 -166710.50  -91158.99 -309032.64 -169113.45  -68189.58 -312782.96 -170857.19""".split(), float).reshape(-1, 3) * 1e3
# Sun every day from 1969-07-15 00:00 TDB
SUN = np.array("""
-58833551 128646647 55785522  -61157355 127723176 55384997  -63463785 126763562 54968785  -65752155 125768095 54537014  -68021786 124737084 54089823
-70272015 123670850 53627354  -72502191 122569729 53149760  -74711677 121434070 52657197  -76899856 120264233 52149825  -79066127 119060587 51627809
-81209911 117823505 51091317  -83330645 116553364 50540514  -85427789 115250536 49975564""".split(), float).reshape(-1, 3) * 1e3


def R1(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[1, 0, 0], [0, c, s], [0, -s, c]])


def R3(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]])


def obl(T):
    return (84381.448 - 46.8150 * T) * AS


def prec(T):
    """J2000 axes to the mean equator and equinox of date"""
    a, z = (2306.2181 * T + .30188 * T * T) * AS, (2306.2181 * T + 1.09468 * T * T) * AS
    th = (2004.3109 * T - .42665 * T * T) * AS
    c, s = math.cos(th), math.sin(th)
    return R3(-z) @ np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]]) @ R3(-a)


def sph(lon, lat, d):
    return d * np.array([math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat)])


JD0 = 2440418.5 + (13 + 32 / 60) / 24      # range zero, 16 July 1969 13:32:00 UT
DTT = 39.7                                 # dynamical time minus universal time in July 1969, s
Tc = lambda get: (JD0 + (get + DTT) / 86400 - 2451545) / 36525


def e2i(get):
    """Earth-fixed to inertial axes, with the main nutation terms"""
    T, d = Tc(get), JD0 + get / 86400 - 2451545
    Om, Ls, Lm = (125.04452 - 1934.136261 * T) * DEG, (280.4665 + 36000.7698 * T) * DEG, (218.3165 + 481267.8813 * T) * DEG
    dp = (-17.20 * math.sin(Om) - 1.32 * math.sin(2 * Ls) - .23 * math.sin(2 * Lm)) * AS
    de = (9.20 * math.cos(Om) + .57 * math.cos(2 * Ls)) * AS
    st = (280.46061837 + 360.98564736629 * d + .000387933 * T * T) * DEG + dp * math.cos(obl(T))
    N = R1(-(obl(T) + de)) @ R3(-dp) @ R1(obl(T))
    return prec(T).T @ N.T @ R3(-st)


def moonrot(get):
    """inertial to Moon-fixed axes, main terms of the IAU model"""
    T = Tc(get)
    d, s, c = T * 36525, math.sin, math.cos
    E = [0] + [(a + b * d) * DEG for a, b in ((125.045, -.0529921), (250.089, -.1059842), (260.008, 13.0120009), (176.625, 13.3407154), (357.529, .9856003),
                                                (311.589, 26.4057084), (134.963, 13.0649930), (276.617, .3287146), (34.226, 1.7484877), (15.134, -.1589763),
                                                (119.743, .0036096), (239.961, .1643573), (25.053, 12.9590088))]
    al = (269.9949 + .0031 * T - 3.8787 * s(E[1]) - .1204 * s(E[2]) + .07 * s(E[3]) - .0172 * s(E[4]) + .0072 * s(E[6]) - .0052 * s(E[10]) + .0043 * s(E[13])) * DEG
    dl = (66.5392 + .0130 * T + 1.5419 * c(E[1]) + .0239 * c(E[2]) - .0278 * c(E[3]) + .0068 * c(E[4]) - .0029 * c(E[6])
          + .0009 * c(E[7]) + .0008 * c(E[10]) - .0009 * c(E[13])) * DEG
    W = (38.3213 + 13.17635815 * d + 3.5610 * s(E[1]) + .1208 * s(E[2]) - .0642 * s(E[3]) + .0158 * s(E[4]) + .0252 * s(E[5])
         - .0066 * s(E[6]) - .0047 * s(E[7]) - .0046 * s(E[8]) + .0028 * s(E[9]) + .0052 * s(E[10]) + .0040 * s(E[11]) + .0019 * s(E[12]) - .0044 * s(E[13])) * DEG
    return R3(W) @ R1(math.pi / 2 - dl) @ R3(al + math.pi / 2)


TDB = lambda jd: (jd - JD0) * 86400 - DTT         # Julian date in dynamical time to elapsed time
MP = make_interp_spline(TDB(2440418.75) + 21600 * np.arange(len(MOON)), MOON, k=7)
MV = MP.derivative()
SP = make_interp_spline(TDB(2440417.5) + 86400 * np.arange(len(SUN)), SUN, k=7)
POLE = prec(Tc(0)).T @ np.array([0, 0, 1.])


def third(r, s, mu):
    q = s - r
    return mu * (q / nrm(q) ** 3 - s / nrm(s) ** 3)


def j2acc(r, P=POLE):
    d, z = nrm(r), P @ r
    return -1.5 * J2 * GME * RE ** 2 / d ** 5 * ((1 - 5 * z * z / d ** 2) * r + 2 * z * P)


def fnb(t, y, bodies="MSJ"):
    """Earth plus any of: M the Moon, S the Sun, J Earth's oblateness"""
    r = y[:3]
    a = -GME * r / nrm(r) ** 3
    if "M" in bodies:
        a = a + third(r, MP(t), GMM)
    if "S" in bodies:
        a = a + third(r, SP(t), GMS)
    if "J" in bodies:
        a = a + j2acc(r)
    return np.concatenate([y[3:], a])


def prop(y, t0, t1, ev=None, bodies="MSJ"):
    """DOP853 as in ORB-M4"""
    return solve_ivp(fnb, (t0, t1), y, method="DOP853", rtol=1e-11, atol=[1e-3] * 3 + [1e-6] * 3, events=ev, dense_output=True, args=(bodies,))


def event(f, d):
    g = lambda t, y, *a: f(t, y)
    g.terminal, g.direction = True, d
    return g


def pericynthion(y, t0, bodies="MSJ"):
    s = prop(y, t0, t0 + 110 * 3600, event(lambda t, y: (y[:3] - MP(t)) @ (y[3:] - MV(t)), 1), bodies)
    t, q = s.t[-1], s.y[:, -1]
    return (nrm(q[:3] - MP(t)) - RM) / NM, t, s


def place(r, V, fpa, az, P):
    """velocity from flight-path angle and heading, both in degrees from the body-centered horizontal; heading from axis P"""
    up = unit(r)
    e = unit(np.cross(P, up))
    n = np.cross(up, e)
    return V * (math.sin(fpa * DEG) * up + math.cos(fpa * DEG) * (math.cos(az * DEG) * n + math.sin(az * DEG) * e))


def geodetic(alt, lat, lon):
    e2, la = FE * (2 - FE), lat * DEG
    N = RE / math.sqrt(1 - e2 * math.sin(la) ** 2)
    return np.array([(N + alt) * math.cos(la) * math.cos(lon * DEG), (N + alt) * math.cos(la) * math.sin(lon * DEG), (N * (1 - e2) + alt) * math.sin(la)])


def earth_state(get, alt, lat, lon, V, fpa, az):
    r = geodetic(alt, lat, lon)
    M = e2i(get)
    return np.concatenate([M @ r, M @ place(r, V, fpa, az, np.array([0, 0, 1.]))])


def lunar_state(get, alt, lat, lon, V, fpa, az, axis="Earth"):
    """selenographic position; the published heading is measured from Earth's north axis (tested in section 7)"""
    r = moonrot(get).T @ sph(lon * DEG, lat * DEG, RM + alt)
    north = (prec(Tc(get)) if axis == "Earth" else moonrot(get)).T @ np.array([0, 0, 1.])
    return np.concatenate([r + MP(get), place(r, V, fpa, az, north) + MV(get)])


def lunar_read(get, y):
    r, v = y[:3] - MP(get), y[3:] - MV(get)
    b = moonrot(get) @ r
    P = prec(Tc(get)).T @ np.array([0, 0, 1.])
    e = unit(np.cross(P, r))
    return dict(alt=(nrm(r) - RM) / NM, V=nrm(v) / FT, fpa=math.asin(unit(r) @ unit(v)) / DEG, lat=math.asin(b[2] / nrm(b)) / DEG,
                lon=math.atan2(b[1], b[0]) / DEG, az=math.degrees(math.atan2(v @ e, v @ np.cross(unit(r), e))))


# ---------------------------------------------------------------- atmosphere (AER-M1)
HB = [0, 11e3, 20e3, 32e3, 47e3, 51e3, 71e3, 84852.]
LBK = [-6.5e-3, 0., 1e-3, 2.8e-3, 0., -2.8e-3, -2e-3]
TB, PB = [288.15], [101325.]
for i in range(7):
    TB.append(TB[i] + LBK[i] * (HB[i + 1] - HB[i]))
    PB.append(PB[i] * (math.exp(-.0341632 * (HB[i + 1] - HB[i]) / TB[i]) if LBK[i] == 0 else (TB[i] / TB[i + 1]) ** (.0341632 / LBK[i])))
ZH = [86e3, 90e3, 95e3, 100e3, 105e3, 110e3, 115e3, 120e3, 150e3, 200e3]
LR = [math.log(x) for x in (6.958e-6, 3.416e-6, 1.393e-6, 5.604e-7, 2.325e-7, 9.708e-8, 4.289e-8, 2.222e-8, 2.076e-9, 2.541e-10)]


DT0 = 0.          # warm-day rule of AER-M1: excess ground temperature, fading to zero at 11 km, with pressure held


def air(z):
    """pressure, density, sound speed"""
    if z >= 86e3:
        i = min(sum(z >= q for q in ZH) - 1, 8)
        return 0., math.exp(LR[i] + (LR[i + 1] - LR[i]) * (z - ZH[i]) / (ZH[i + 1] - ZH[i])), 274.1
    h = 6356766. * max(z, 0.) / (6356766. + max(z, 0.))
    i = min(sum(h >= q for q in HB) - 1, 6)
    T = TB[i] + LBK[i] * (h - HB[i])
    p = PB[i] * (math.exp(-.0341632 * (h - HB[i]) / TB[i]) if LBK[i] == 0 else (TB[i] / T) ** (.0341632 / LBK[i]))
    T += DT0 * max(0., 1 - h / 11e3)
    return p, p / 287.053 / T, math.sqrt(1.4 * 287.053 * T)


Z3 = np.array([0, 0, 1.])


def alt_e(r):
    d = nrm(r)
    return d - RE * (1 - FE * (r[2] / d) ** 2)


def fpa(r, v):
    return math.asin(unit(r) @ unit(v)) / DEG


gM = lambda r: -GMM * r / nrm(r) ** 3
gEz = lambda r: -GME * r / nrm(r) ** 3 + j2acc(r, Z3)      # Earth with oblateness about the z axis (sections 1 and 8)
gE = lambda r: -GME * r / nrm(r) ** 3 + j2acc(r)           # the same about the pole of 1969 in J2000 axes (section 2)


def step(r, v, m, u, F, md, h, g):
    """one fourth-order Runge-Kutta step at constant thrust direction, thrust and flow"""
    a = lambda s, x: F * u / (m - md * s) + g(x)
    k1 = a(0, r)
    k2 = a(h / 2, r + h / 2 * v)
    k3 = a(h / 2, r + h / 2 * v + h * h / 4 * k1)
    k4 = a(h, r + h * v + h * h / 2 * k2)
    return r + h * v + h * h / 6 * (k1 + k2 + k3), v + h / 6 * (k1 + 2 * k2 + 2 * k3 + k4), m - md * h


# ---------------------------------------------------------------- powered explicit guidance over several burn phases (GNC-M9)
class Peg:
    """tgt: radius r, speed v, path angle fpa (rad), iy opposite to the orbit normal"""
    def __init__(s, tgt, g, r, v):
        s.t, s.g, s.iy = tgt, g, tgt["iy"]
        ih, ru = -s.iy, unit(r - (r @ s.iy) * s.iy)
        s.rd = tgt["r"] * (math.cos(.18) * ru + math.sin(.18) * np.cross(ih, ru))
        s.vgo = tgt["v"] * unit(np.cross(ih, s.rd)) - v
        s.rbias, s.rgrav, s.tgo = np.zeros(3), None, None

    def run(s, r, v, phases, iters):
        """phases: (exhaust speed, mass over flow, time) for each phase left. The last one's time is solved for."""
        for _ in range(iters):
            Lt = nrm(s.vgo)
            L = J = S = Q = P = H = T = 0.
            for k, (ve, tau, tb) in enumerate(phases):
                if k == len(phases) - 1:
                    tb = tau * (1 - math.exp(-(Lt - L) / ve))
                l = -ve * math.log(1 - tb / tau) if ve else 0.
                j = tau * l - ve * tb if ve else 0.
                S0 = tb * l - j
                q = tau * S0 - .5 * ve * tb * tb if ve else 0.
                p = tau * q - ve * tb ** 3 / 6 if ve else 0.
                h = tb * j - q
                P += H * tb + p + 2 * T * q + T * T * S0
                Q += J * tb + q + T * S0
                S += L * tb + S0
                H += h + 2 * T * j + T * T * l
                J += j + T * l
                L += l
                T += tb
            lam = s.vgo / L
            s.rgrav = .5 * T * T * s.g(r) if s.rgrav is None else s.rgrav * (T / s.tgo) ** 2
            s.tgo = T
            rgo = s.rd - (r + v * T + s.rgrav) + s.rbias
            iz = unit(np.cross(s.rd, s.iy))
            rxy = rgo - (iz @ rgo) * iz
            rgo = rxy + (S - lam @ rxy) / (lam @ iz) * iz
            ld = (rgo - S * lam) / (Q - S * J / L)
            clipped = nrm(ld) > L / J
            if clipped:
                ld = ld * (L / J / nrm(ld))
            n = ld / max(nrm(ld), 1e-15)
            ph = math.acos(max(-1., min(1., unit(lam - ld * J / L) @ lam)))
            pd = -ph * L / J
            vth = (L - .5 * L * ph * ph - J * ph * pd - .5 * H * pd * pd) * lam - (L * ph + J * pd) * n
            rth = (S - .5 * S * ph * ph - Q * ph * pd - .5 * P * pd * pd) * lam - (S * ph + Q * pd) * n
            vb, s.rbias = s.vgo - vth, np.zeros(3) if clipped else rgo - rth
            rc, vc = r - .1 * rth - vth * T / 30, v + 1.2 * rth / T - .1 * vth
            r2, v2 = rc, vc
            for _k in range(8):
                r2, v2, _m = step(r2, v2, 1., rc, 0., 0., T / 8, s.g)
            s.rgrav = r2 - rc - vc * T
            rp = r + v * T + s.rgrav + rth
            rp = rp - (rp @ s.iy) * s.iy
            s.rd = s.t["r"] * unit(rp)
            ix = unit(s.rd)
            vd = s.t["v"] * (ix * math.sin(s.t["fpa"]) + np.cross(ix, s.iy) * math.cos(s.t["fpa"]))
            s.vgo = vd - v - (v2 - vc) + vb
        s.lam, s.ld, s.K = lam, ld, J / L


def guided(segs, t, r, v, tgt, g, u=None, rate=None, H=1., log=None, iters=20):
    """Closed-loop burn. Each segment is a dict: thrust F, flow md, end time te or end mass me, mass at its start m0 or drop at its end."""
    def left(i, t, m):
        out = []
        for k in range(i, len(segs)):
            s = segs[k]
            m = s["m0"] if k > i and "m0" in s else m
            tb = s["te"] - t if "te" in s else (m - s["me"]) / s["md"] if "me" in s else None
            out.append((s["F"] / s["md"] if s["F"] else 0., m / s["md"] if s["F"] else 1., tb))
            if tb is not None:
                t, m = t + tb, m - s["md"] * tb - s.get("drop", 0.)
        return out
    m, tg, dv, ends = segs[0]["m0"], t, np.zeros(3), []
    peg = Peg(tgt, g, r, v)
    peg.run(r, v, left(0, t, m), iters)
    for i, s in enumerate(segs):
        m = s.get("m0", m)
        while True:
            if t - tg >= 2 - 1e-9 and peg.tgo - (t - tg) > 10:
                peg.vgo = peg.vgo - dv
                peg.run(r, v, left(i, t, m), 1)
                tg, dv = t, np.zeros(3)
            c = unit(peg.lam + peg.ld * (t - tg - peg.K))
            h, F, md = min(.5 * H, tg + 2 - t if tg + 2 - t > 1e-9 else 9.), s["F"], s["md"]
            if rate and u is not None and math.acos(max(-1., min(1., u @ c))) > rate * h:
                c = math.cos(rate * h) * u + math.sin(rate * h) * unit(c - (c @ u) * u)
            u, stop = c, False
            if "te" in s and t + h >= s["te"] - 1e-9:
                h, stop = s["te"] - t, True
            if "me" in s and m - md * h <= s["me"]:
                h, stop = (m - s["me"]) / md, True
            if i == len(segs) - 1:
                rem = (peg.vgo - dv) @ u
                if rem <= F / m * h:
                    x = F / md / G0
                    h, stop = m / md * (1 - math.exp(-rem / x / G0)), True
            if log is not None:
                log.append((t, F / m / G0))
            r, v, m2 = step(r, v, m, u, F, md, h, g)
            if F:
                dv = dv + F / md * math.log(m / m2) * u
                if log is not None:
                    log.append((t + h, F / m2 / G0))
            t, m = t + h, m2
            if stop:
                break
        ends.append((t, r, v, m))
        m -= s.get("drop", 0.)
    return ends


# ================================================================ 0 consistency of the published data
head("0  Do the published numbers agree with each other?")
for k, (parts, tot) in MASS.items():
    info(f"CHECK {k}: parts add to {sum(parts)} lb, published total {tot} lb")
tot = sum(v[1] for v in MASS.values()) + INTER1 + INTER2 + IU + SPACECRAFT
info(f"CHECK whole vehicle: parts add to {tot} lb, published total {TOTAL} lb")
y = earth_state(TLI, *TLI_STATE)
c3 = (y[3:] @ y[3:] - 2 * GME / nrm(y[:3])) / FT ** 2
h = np.cross(y[:3], y[3:])
info(f"CHECK injection energy C3 from the published state {c3:.0f} ft2/s2, published separately -14979133, ratio {c3 / -14979133:.6f}")
info(f"CHECK with altitude measured from a 6371 km sphere instead: {(y[3:] @ y[3:] - 2 * GME / (6371e3 + TLI_STATE[0])) / FT ** 2:.0f} ft2/s2")
ve = lambda dv, a, b: dv * FT / G0 / math.log(a / b)
info(f"CHECK specific impulse needed by the published velocity changes and masses: insertion {ve(2917.5, 96061.6, 72037.6):.1f} s, return burn {ve(3279.0, 36965.7, 26792.7):.1f} s, "
     f"lunar ascent {ve(6070.1, 10776.6, 5928.6):.1f} s")
info(f"CHECK flow from published masses and burn times: insertion {(96061.6 - 72037.6) / 357.53:.3f} lb/s, return burn {(36965.7 - 26792.7) / 151.41:.3f} lb/s")

# ================================================================ 1 ascent
head("1  Saturn V ascent (PRP-M8, AER-M1, GNC-M9)")
CDM = ([0, .6, .8, .95, 1.05, 1.2, 1.5, 2, 3, 4, 6, 10], [.30, .28, .30, .38, .47, .52, .50, .41, .30, .24, .20, .20])   # unconfirmed
CDA = ([.3, .6, .8, .9, 1, 1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 6, 8], [.30, .32, .39, .63, .79, .81, .75, .65, .47, .375, .325, .28, .25, .235, .22])     # Atlas-Centaur from flight, document 04, AER-M8
WIND = 9.6, 297., 11400.                                        # strongest wind near maximum dynamic pressure, m/s, direction it came from, altitude, FER (document 04, AER-M5)
S_REF = 79.5                                                    # 33 ft diameter, AN
F1_SL, F1_MD = 34.35e6, 13220.                                  # five engines at release, FER figure 5-3
F1_VAC = F1_MD * 2982.                                          # the same figure, above the air
F1_AE = (F1_VAC - F1_SL) / 101325.
TAIL1, TAIL2 = 597903 * LBF, 2385694 * LBF                      # thrust-decay impulse, center and outboard engines, N s, FER 5.4
M_REL, M_OECO1, LOX_REL = (6391218 - 1457) * LB, 1823866 * LB, 3237697 * LB     # FER 20-9 (1,457 lb of frost and purge gas fall off), table 5-2
WARM = 302.6 - 288.15                                           # ground temperature at launch, FER table A-1
LAT0, LON0, AZ0 = 28.608, -80.6041, 72.058                      # pad 39A; flight azimuth, AN
TILT = (13.2, 160.0)                                            # start of the roll and pitch program, and tilt arrest, FER
LB_ISP = lambda f, i: f * LBF / i / G0
S2 = [dict(F=1295 * LB * 423.2 * G0 / 2.2, md=1295 * LB / 2.2, te=166.2),                  # build-up: 1,295 lb, FER 20-9
      dict(F=5 * 197400 * LBF, md=LB_ISP(5 * 197400, 425.), te=168.5, m0=1449440 * LB),    # FER 6.2
      dict(F=1155859 * LBF, md=2721.4 * LB, te=192.3, drop=8779 * LB),                       # FER 6.3; engine flow, table 6-1; interstage ring
      dict(F=1155859 * LBF, md=2721.4 * LB, te=197.9, drop=8910 * LB)]                       # launch escape system
S2G = [dict(F=1155859 * LBF, md=2721.4 * LB, te=460.62),
       dict(F=920167 * LBF, md=2175 * LB, te=498.0),                                       # four engines, FER 6.3; flow, figure 6-3 less pressurizing gas
       dict(F=690400 * LBF, md=690400 * LB / 427.5, me=471542 * LB),                        # low mixture ratio, FER 6.3 and figure 6-3; mass 20-9
       dict(F=130820 * LBF / 3.98, md=LB_ISP(130820 / 3.98, 425.), te=0.),                 # 3.98 s between the stages, with the decay impulse, FER 6.4
       dict(F=360 * LB * 425 * G0 / 2.5, md=360 * LB / 2.5, m0=367227 * LB, me=(367227 - 360) * LB),
       dict(F=202603 * LBF, md=LB_ISP(202603, 428.7), m0=366841 * LB)]                     # S-IVB, FER table 7-1


def earth_axes(get, alt, lat, lon, V, g, az):
    """published state in the axes of this section: Earth-fixed axes frozen at release"""
    a = lon + WE * get / DEG
    r = geodetic(alt, lat, a)
    return np.concatenate([r, place(r, V, g, az, Z3)])


gdlat = lambda gc: math.degrees(math.atan(math.tan(gc * DEG) / (1 - FE) ** 2))


def target(y):
    r, v = y[:3], y[3:]
    return dict(r=nrm(r), v=nrm(v), fpa=fpa(r, v) * DEG, iy=-unit(np.cross(r, v)))


ORB = earth_axes(T_CO3, 103.202 * NM, gdlat(32.4865), -53.4588, 25561.6 * FT, .011, 88.414)      # AN, first cutoff of the S-IVB


INLET = True


def first_stage(kick, H=1.):
    """vertical rise, 10 s tilt, then thrust along the air-relative velocity in the launch plane until tilt arrest"""
    r = geodetic(20., LAT0, LON0)
    up0 = unit(geodetic(1., LAT0, LON0) - geodetic(0., LAT0, LON0))
    e = unit(np.cross(Z3, up0))
    dr = math.cos(AZ0 * DEG) * np.cross(up0, e) + math.sin(AZ0 * DEG) * e
    west = WIND[0] * (-math.sin(WIND[1] * DEG) * e - math.cos(WIND[1] * DEG) * np.cross(up0, e))
    wind = lambda z: west * math.exp(-((z - WIND[2]) / 5e3) ** 2)          # the height profile of AER-M5's jet stream, moved to the measured peak
    side, v, m, t, g, u, rec = np.cross(up0, dr), WE * np.cross(Z3, r), M_REL, .3, 1.2, up0, []

    def acc(r, v, m, F):
        p, rho, a = air(alt_e(r))
        w = v - WE * np.cross(Z3, r) - wind(alt_e(r))
        V = nrm(w)
        ax = ((F - n / 5 * p * F1_AE) * u - .5 * rho * V * S_REF * np.interp(V / a, *CDM) * w) / m
        return ax + gEz(r), nrm(ax) / G0, V / a, .5 * rho * V * V
    n = 5
    while True:
        if n == 5 and t > 135.20 - 1e-9:
            n, v, m = 4, v + TAIL1 / m * u, m - 2421 * LB                # center engine off, decay impulse, FER 20-9
        end = 135.20 if n == 5 else 999.
        h, k = min(.25 * H, end - t), 1.
        if INLET:       # PRP-M8: 5% of chamber pressure more at the inlet raises flow by 2.2%. Oxygen column from the stack of document 03
            col = max(0., 1 - (M_REL - m) * .7 / LOX_REL)
            k = 1 + .44 * 1141 * G0 * (g * (21.6 + 14.4 * col) - 1.2 * 36.) / 67.7e5
        w = v - WE * np.cross(Z3, r) - wind(alt_e(r))
        if t < TILT[0]:
            u = up0
        elif t < TILT[0] + 10:
            u = math.cos(kick * (t - TILT[0]) / 10) * up0 + math.sin(kick * (t - TILT[0]) / 10) * dr
        elif t < TILT[1]:
            u = unit(w - (w @ side) * side)
        F, md = n / 5 * F1_VAC * k, n / 5 * F1_MD * k
        last = m - md * h <= M_OECO1
        h = (m - M_OECO1) / md if last else h
        a1, g, M, q = acc(r, v, m, F)
        rec.append((t, alt_e(r), M, q, g, md))
        a2 = acc(r + h / 2 * v, v + h / 2 * a1, m - md * h / 2, F)[0]
        a3 = acc(r + h / 2 * v + h * h / 4 * a1, v + h / 2 * a2, m - md * h / 2, F)[0]
        a4, g4, *_ = acc(r + h * v + h * h / 2 * a2, v + h * a3, m - md * h, F)
        r, v, m, t = r + h * v + h * h / 6 * (a1 + a2 + a3), v + h / 6 * (a1 + 2 * a2 + 2 * a3 + a4), m - md * h, t + h
        if last:
            rec.append((t, alt_e(r), 9., 0., g4, 0.))
            return t, r, v, u, rec


def solve_kick(**k):
    return brentq(lambda a: alt_e(first_stage(a, **k)[1]) - 35.701 * NM, 1 * DEG, 12 * DEG, xtol=1e-5)


def upper(t, r, v, u, H=1., log=None):
    """drift to S-II ignition, held attitude until the escape system goes, then GNC-M9 to orbit. Times keep the flown intervals after S-IC cutoff."""
    shift = t - T_OECO1
    r, v, _ = step(r, v, M_OECO1, u, TAIL2 / .67, 8011 * LB / .67, .67, gEz)       # decay impulse up to separation
    r, v, _ = step(r, v, 1., u, 0., 0., T_IGN2 - T_OECO1 - .67, gEz)
    t, m = T_IGN2 + shift, 0.
    ig2 = t
    for s in S2:
        m = s.get("m0", m or 1451441 * LB)
        while t < s["te"] + shift - 1e-9:
            h = min(.5 * H, s["te"] + shift - t)
            r, v, m = step(r, v, m, u, s["F"], s["md"], h, gEz)
            t += h
        m -= s.get("drop", 0.)
    segs = [dict(s) for s in S2G]
    segs[0]["m0"] = m
    segs[0]["te"] += shift
    segs[1]["te"] += shift
    t2 = segs[1]["te"] + ((m - (segs[0]["te"] - t) * segs[0]["md"] - (498.0 - 460.62) * segs[1]["md"]) - segs[2]["me"]) / segs[2]["md"]
    segs[3]["te"] = t2 + T_IGN3 - T_OECO2
    return ig2, guided(segs, t, r, v, ORBT, gEz, u=u, rate=1 * DEG, H=H, log=log)


ORBT = target(ORB)
DT0 = WARM
kick = solve_kick()
t, r, v, u, rec = first_stage(kick)
info(f"TARGET: a kick angle of {kick / DEG:.3f} deg gives the published S-IC cutoff altitude, 35.701 n mi")
case("APO-V1a", "S-IC outboard engine cutoff", t, T_OECO1, .02, "s")
case("APO-V1b", "inertial speed there", nrm(v) / FT, 9068.6, .01, "ft/s", fit=True)
info(f"flight-path angle there {fpa(r, v):.2f} deg, published 19.114")
x = next(x for x in rec if x[2] >= 1)
case("APO-V1c", "time of Mach 1", x[0], 66.3, .02, "s")
q = max(rec, key=lambda x: x[3])
case("APO-V1d", "time of maximum dynamic pressure", q[0], 83.0, .02, "s")
case("APO-V1e", "maximum dynamic pressure", q[3] / 47.880259, 735.17, .10, "lb/ft2")
info(f"altitude at Mach 1 {x[1] / NM:.2f} n mi, published 4.236; at maximum dynamic pressure {q[1] / NM:.2f} n mi, published 7.326")
case("APO-V1f", "peak S-IC acceleration", max(x[4] for x in rec), 3.94, .10, "g")
case("APO-V1n", "propellant flow before center engine cutoff (PRP-M8)", max(x[5] for x in rec), 13430., .05, "kg/s")
info(f"PRP-M8 raises the flow by {100 * (max(x[5] for x in rec) / F1_MD - 1):.1f}% between release and then; the flight showed {100 * (13430 / F1_MD - 1):.1f}%")
S1 = (t, r, v, u)
log = []
ig2, E = upper(*S1, log=log)
t2, r2, v2, m2 = E[2]
case("APO-V1g", "S-II burn, ignition to outboard cutoff", t2 - ig2, T_OECO2 - T_IGN2, .02, "s")
case("APO-V1h", "peak S-II acceleration", max(a for x, a in log if x <= t2 + 1e-6), 1.82, .10, "g")
case("APO-V1i", "S-II cutoff speed, inertial", nrm(v2) / FT, 22690.8, .01, "ft/s", fit=True)
case("APO-V1j", "S-II cutoff altitude", alt_e(r2) / NM, 101.142, .05, "n mi")
info(f"S-II center engine cutoff: altitude {alt_e(E[0][1]) / NM:.2f} n mi, published 97.280; speed {nrm(E[0][2]) / FT:.0f} ft/s, published 18725.5")
t3, r3, v3, m3 = E[-1]
case("APO-V1k", "S-IVB first burn", t3 - E[3][0], T_CO3 - T_IGN3, .02, "s", fit=True)
case("APO-V1l", "orbital cutoff, whole run from release without a reset", t3, T_CO3, .02, "s", fit=True)
LOAD3 = 192497 + 43608
case("APO-V1m", "mass at orbital cutoff, tolerance 2% of the S-IVB propellant load", m3 / LB, 298026, .02 * LOAD3, "lb", rel=False, fit=True)
h3 = np.cross(r3, v3)
info(f"at cutoff: altitude {alt_e(r3) / NM:.3f} n mi, path angle {fpa(r3, v3):.3f} deg, inclination {math.acos(h3[2] / nrm(h3)) / DEG:.3f} deg (published 103.202, 0.011, 32.521)")
for lab, y in (("S-IC cutoff", earth_axes(T_OECO1, 35.701 * NM, gdlat(28.7007), -79.6908, 9068.6 * FT, 19.114, 75.439)),):
    ig, e = upper(T_OECO1, y[:3], y[3:], u)
    info(f"upper stages alone, from the published state at {lab}: S-II cutoff {e[2][0]:.1f} s at {nrm(e[2][2]) / FT:.0f} ft/s, S-IVB burn {e[-1][0] - e[3][0]:.1f} s, orbital cutoff {e[-1][0]:.1f} s, mass {e[-1][3] / LB:.0f} lb")


def variant(lab, **k):
    """the launch again with some inputs changed"""
    G_ = globals()
    old = {n: G_[n] for n in k}
    G_.update(k)
    a = first_stage(solve_kick())
    e = upper(*a[:4])[1]
    G_.update(old)
    q = max(a[4], key=lambda x: x[3])
    info(f"{lab}: S-IC cutoff {a[0]:.1f} s at {nrm(a[2]) / FT:.0f} ft/s; Mach 1 {next(x for x in a[4] if x[2] >= 1)[0]:.1f} s; maximum dynamic pressure {q[3] / 47.880259:.0f} lb/ft2 at {q[0]:.1f} s; "
         f"S-II cutoff {nrm(e[2][2]) / FT:.0f} ft/s; S-IVB burn {e[-1][0] - e[3][0]:.1f} s; orbit {e[-1][0]:.1f} s, {e[-1][3] / LB:.0f} lb")


md0 = 28545 * LB                                                 # flow at standard inlet pressure, FER table 5-1
STD = dict(F1_SL=7552000 * LBF, F1_MD=md0, F1_VAC=md0 * 2982., F1_AE=(md0 * 2982. - 7552000 * LBF) / 101325.)
gas = lambda seg: [dict(x, md=x["md"] * 2731 / 2721.4) if x["F"] > 2e6 else x for x in seg]
GAS = dict(S2=gas(S2), S2G=gas(S2G))
NOTAIL = dict(TAIL1=0., TAIL2=0., S2G=S2G[:3] + [dict(F=0., md=0., te=0.)] + S2G[4:])
variant("as reported")
variant("first-stage engines at standard inlet pressure", **STD)
variant("no thrust-decay impulses", **NOTAIL)
variant("pressurizing gas counted as lost", **GAS)
variant("all three", **{**STD, **GAS, **NOTAIL, "S2G": gas(S2G)[:3] + NOTAIL["S2G"][3:]})
variant("no inlet gain", INLET=False)
variant("drag times 0.8", CDM=(CDM[0], [.8 * c for c in CDM[1]]))
variant("drag times 1.2", CDM=(CDM[0], [1.2 * c for c in CDM[1]]))
variant("standard air", DT0=0.)
variant("no wind", WIND=(0., 297., 11400.))
variant("wind three times as strong", WIND=(28.8, 297., 11400.))
variant("drag of the Atlas-Centaur", CDM=CDA)
ms = np.array(CDA[0])
info("Atlas-Centaur axial coefficient over the Saturn V drag coefficient used here: " + ", ".join(f"Mach {a:g} {b / np.interp(a, *CDM):.2f}" for a, b in zip(ms, CDA[1])))
HALF = []
kh = solve_kick(H=.5)
a = first_stage(kh, H=.5)
b = upper(*a[:4], H=.5)[1]
HALF += [("S-IC cutoff", a[0] / t - 1), ("S-IC cutoff speed", nrm(a[2]) / nrm(v) - 1), ("orbital cutoff", b[-1][0] / t3 - 1), ("mass in orbit", b[-1][3] / m3 - 1)]
DT0 = 0.

# ================================================================ 2 translunar injection
head("2  Parking orbit and translunar injection burn (ORB-M4, ORB-M10, GNC-M9)")
y0 = earth_state(709.33, 103.176 * NM, gdlat(32.5027), -52.6491, 25567.9 * FT, .012, 88.848)       # AN, insertion
tb = G(2, 44, 16.20)
VENT = 94.5 / (296700 * LB)                                   # mean thrust of the hydrogen vent from 758.5 to 9,320.4 s, N, read from FER figure 7-3, over mass


def parking(vent):
    f = lambda t, y: fnb(t, y) + np.concatenate([np.zeros(3), (vent if 758.5 < t < 9320.4 else 0.) * unit(y[3:])])
    y = y0
    for a, b in ((709.33, 758.5), (758.5, 9320.4), (9320.4, tb)):
        y = solve_ivp(f, (a, b), y, method="DOP853", rtol=1e-11, atol=[1e-3] * 3 + [1e-6] * 3).y[:, -1]
    return y


ypo = parking(0.)
info(f"without the hydrogen vent: altitude {alt_e(e2i(tb).T @ ypo[:3]) / NM:.1f} n mi and speed {nrm(ypo[3:]) / FT:.0f} ft/s at second ignition")
ypo = parking(VENT)
e_alt = lambda r, get: alt_e(e2i(get).T @ r)
info(f"state at second ignition: altitude {e_alt(ypo[:3], tb) / NM:.1f} n mi, published 105.8; speed {nrm(ypo[3:]) / FT:.0f} ft/s, published 25560 (AN) or 25562 (MR)")
CUT2 = earth_state(G(2, 50, 3.03), 173.3 * NM, 9.52, -165.61, 35568.3 * FT, 6.913, 59.934)            # MR table 7-II, AN, FER table 4-2
M0, MB = 295521 * LB, 295161 * LB                                                                     # FER 20-9
LOW = dict(F=793e3, md=187.5, te=tb + 118.2)                                                          # FER figure 7-7; valve time from 7.9
RAMP = dict(F=356 * LB * 425 * G0 / 2.5, md=356 * LB / 2.5, te=tb + 2.5, m0=M0)
MAIN = dict(F=201061 * LBF, md=LB_ISP(201061, 428.7))                                                 # FER table 7-2


def tli(low=True, H=1.):
    seg = [RAMP, dict(LOW, m0=MB), MAIN] if low else [RAMP, dict(MAIN, m0=MB)]
    return guided(seg, tb, ypo[:3], ypo[3:], target(CUT2), gE, H=H)[-1]


t, r, v, m = tli()
case("APO-V2a", "S-IVB second burn", t - tb, 346.83, .02, "s", fit=True)
case("APO-V2b", "mass at second cutoff, tolerance 2% of the S-IVB propellant load", m / LB, 139308, .02 * LOAD3, "lb", rel=False)
b = e2i(t).T @ r
c = e2i(G(2, 50, 3.03)).T @ CUT2[:3]
case("APO-V2c", "distance between computed and published cutoff points, 2.6 h after insertion", math.degrees(math.acos(unit(b) @ unit(c))), 0., 1., "deg", rel=False, fit=True)
a = tli(False)
info(f"without the low mixture ratio at the start: burn {a[0] - tb:.1f} s ({100 * ((a[0] - tb) / 346.83 - 1):+.1f}%), mass {a[3] / LB:.0f} lb")
HALF += [("second burn", (tli(H=.5)[0] - tb) / (t - tb) - 1)]

# ================================================================ 3 translunar coast
head("3  Translunar coast: N-body against patched conics (ORB-M1, ORB-M4, ORB-M6)")
SOI = 384400e3 * (GMM / GME) ** .4


def patched(y, t0):
    """Earth-only ellipse to the Moon's sphere of influence, then a Moon-only hyperbola"""
    s = prop(y, t0, t0 + 110 * 3600, event(lambda t, y: nrm(y[:3] - MP(t)) - SOI, -1), bodies="")
    t, q = s.t[-1], s.y[:, -1]
    if t - t0 > 109.9 * 3600:
        return None
    r, v = q[:3] - MP(t), q[3:] - MV(t)
    e = np.cross(v, np.cross(r, v)) / GMM - unit(r)
    ec = nrm(e)
    h = np.cross(r, v)
    rp = h @ h / GMM / (1 + ec)
    a = rp / (ec - 1)
    H = math.acosh((nrm(r) / a + 1) / ec)
    return (rp - RM) / NM, t + (ec * math.sinh(H) - H) * math.sqrt(a ** 3 / GMM), t


def correction(y, t0, tc, alt, tp):
    """smallest velocity change at tc that brings altitude and time of closest approach to the published values"""
    z = y if tc == t0 else prop(y, t0, tc).y[:, -1]
    dv = np.zeros(3)

    def f(d):
        a, t, _ = pericynthion(np.concatenate([z[:3], z[3:] + d]), tc)
        return np.array([(a - alt) * NM / 1e3, (t - tp) / 60])
    for _ in range(8):
        f0 = f(dv)
        A = np.array([(f(dv + .02 * e) - f0) / .02 for e in np.eye(3)]).T
        s = -np.linalg.pinv(A) @ f0
        dv = dv + s * min(1., 2. / nrm(s))
        if abs(f0[0]) < .5 and abs(f0[1]) < .02:
            break
    return nrm(dv)


ARC = [("injection", TLI, TLI_STATE, 896.3, G(75, 5, 21)), ("ignition of the correction", G(26, 44, 58.64), PRE_STATE, 180.0, G(75, 39, 30)),
       ("cutoff of the correction", MCC, MCC_STATE, 61.5, G(75, 53, 35))]
res = {}
for (name, t0, st, alt, tp), cid in zip(ARC, ("a", "b", "c")):
    y = earth_state(t0, *st)
    n = pericynthion(y, t0)
    res[name] = (n, y, t0)
    info(f"from the state at {name}: closest approach {n[0] * 1.852:.0f} km at {hms(n[1])}, published {alt * 1.852:.0f} km at {hms(tp)}; error {(n[0] - alt) * 1.852:+.0f} km, {n[1] - tp:+.0f} s")
    if cid == "a":
        info(f"   correction made at once: {correction(y, t0, t0, alt, tp):.2f} m/s")
    case("APO-V3" + cid, f"correction that would remove the miss, state at {name}", correction(y, t0, max(t0, G(26, 44, 58.64)), alt, tp), 0., 5., "m/s", rel=False)
for name in ("injection", "cutoff of the correction"):
    n, y, t0 = res[name]
    two = pericynthion(y, t0, "M")
    p = patched(y, t0)
    info(f"{name}, against N-body with Earth, Moon, Sun and oblateness ({n[0] * 1.852:.0f} km):")
    for lab, o in (("no Sun", pericynthion(y, t0, "MJ")), ("no oblateness", pericynthion(y, t0, "MS")), ("Earth and Moon only", two)):
        info(f"   {lab}: {(o[0] - n[0]) * 1.852:+.0f} km, {(o[1] - n[1]) / 60:+.1f} min")
    info(f"   patched conic against N-body with the same two bodies: {(p[0] - two[0]) * 1.852:+.0f} km, {(p[1] - two[1]) / 60:+.1f} min; against the full model {(p[0] - n[0]) * 1.852:+.0f} km, {(p[1] - n[1]) / 60:+.1f} min")
n, ys, _ = res["injection"]
g = lambda d: pericynthion(np.concatenate([ys[:3], ys[3:] * (1 + d * FT / nrm(ys[3:]))]), TLI)
case("APO-V3e", "altitude change for 1.6 ft/s more at injection", g(1.6)[0] - n[0], 896.3 - 718.9, .05, "n mi")
o = g(d := brentq(lambda d: g(d)[0] - 896.3, 0., 6., xtol=1e-3))
info(f"adding {d:.2f} ft/s along the velocity at injection gives the published altitude; closest approach is then at {hms(o[1])}, published 75:05:21")
q = n[2].sol(G(26, 44, 58.64))
info(f"after 23.9 h: altitude {e_alt(q[:3], G(26, 44, 58.64)) / NM:.0f} n mi, published 109475; speed {nrm(q[3:]) / FT:.0f} ft/s, published 5025")
n = res["cutoff of the correction"][0]
rs = []
for i, dx in enumerate((.05 * NM, .005, .005, .05 * FT, .005, .005)):
    st = list(MCC_STATE)
    st[i] += dx
    rs.append((pericynthion(earth_state(MCC, *st), MCC)[0] - n[0]) * 1.852)
info(f"half a unit in the last published digit of every number in that state is worth {math.sqrt(sum(x * x for x in rs)):.0f} km at the Moon")
tl = G(75, 49, 50.37)
L = lunar_read(tl, n[2].sol(tl))
PL = dict(alt=86.7, V=8250.0, fpa=-9.99, az=-62.80, lat=-1.57, lon=-169.58)
info("state at lunar orbit insertion ignition, computed / published: " + ", ".join(f"{k} {L[k]:.2f} / {PL[k]:.2f}" for k in PL))
case("APO-V3d", "speed at lunar orbit insertion ignition", L["V"], 8250.0, .01, "ft/s")

# ================================================================ 4 lunar orbit insertion
head("4  Lunar orbit insertion (ORB-M10)")
yl = lunar_state(tl, 86.7 * NM, -1.57, -169.58, 8250.0 * FT, -9.99, -62.80)                           # MR table 7-II
bk = prop(yl, tl, MCC).y[:, -1]
info(f"CHECK that state run backward 49 h gives altitude {e_alt(bk[:3], MCC) / NM:.0f} n mi and speed {nrm(bk[3:]) / FT:.1f} ft/s at the correction; published 109477 and 5010.0")
RM = RLS
bk = prop(lunar_state(tl, 86.7 * NM, -1.57, -169.58, 8250.0 * FT, -9.99, -62.80), tl, MCC).y[:, -1]
RM = 1737.4e3
info(f"CHECK the same with altitude measured from the landing-site radius: {e_alt(bk[:3], MCC) / NM:.0f} n mi and {nrm(bk[3:]) / FT:.1f} ft/s")
rel_ = lambda get, y: np.concatenate([y[:3] - MP(get), y[3:] - MV(get)])
z = rel_(tl, yl)
SPS_F, SPS_I = 20500 * LBF, 314.5                           # rated service engine; unconfirmed, as in document 02
MI, MF, TBL = 96061.6 * LB, 72037.6 * LB, 357.53            # AN
F_CAL = (MI - MF) / TBL * SPS_I * G0
SITE = moonrot(G(102, 45, 40)).T @ sph(23.473 * DEG, .674 * DEG, 1.)      # landing site direction at the landing time, AN


def burn(y0, m0, F, isp, u, stop, h=1.):
    """burn at a fixed inertial attitude; stop(r, v) crosses zero from below at cutoff"""
    r, v, m, t, md = y0[:3], y0[3:], m0, 0., F / isp / G0
    while t < 900:
        r1, v1, m1 = step(r, v, m, u, F, md, h, gM)
        s0, s1 = stop(r, v), stop(r1, v1)
        if s0 < 0 <= s1:
            x = brentq(lambda x: stop(*step(r, v, m, u, F, md, x, gM)[:2]), 0, h, xtol=1e-9)
            return (t + x, *step(r, v, m, u, F, md, x, gM))
        r, v, m, t = r1, v1, m1, t + h


def attitude(y0, pitch, yaw):
    """inertial attitude at an angle above the starting horizontal, turned out of the starting orbit plane by yaw"""
    up, nn = unit(y0[:3]), unit(np.cross(y0[:3], y0[3:]))
    return math.cos(yaw) * (math.cos(pitch) * np.cross(nn, up) + math.sin(pitch) * up) + math.sin(yaw) * nn


def orbit(r, v, ref):
    e, h = v @ v / 2 - GMM / nrm(r), np.cross(r, v)
    ec, p = math.sqrt(1 + 2 * e * (h @ h) / GMM ** 2), h @ h / GMM
    return (p / (1 - ec) - ref) / NM, (p / (1 + ec) - ref) / NM


def loi(F, x, h=1.):
    return burn(z, MI, F, SPS_I, attitude(z, *x), lambda r, v: 5479.0 * FT - nrm(v), h)


def loi_miss(x, F):
    t, r, v, m = loi(F, x)
    return fpa(r, v) + .20, unit(np.cross(r, v)) @ SITE * 10


a0 = brentq(lambda a: fpa(*loi(SPS_F, (a, 0.))[1:3]) + .20, math.pi - .45, math.pi - .1, xtol=1e-6)
flat = loi(SPS_F, (a0, 0.))
for lab, F in (("rated thrust 20,500 lbf", SPS_F), ("thrust from the published masses and burn time", F_CAL)):
    x = fsolve(loi_miss, (math.pi - .3, .1), args=(F,), xtol=1e-7)
    t, r, v, m = loi(F, x)
    ap, pe = orbit(r, v, RM)
    info(f"{lab}, {F / LBF:.0f} lbf: burn {t:.1f} s, cutoff altitude {(nrm(r) - RM) / NM:.1f} n mi (published 60.1), orbit {ap:.1f} by {pe:.1f} n mi")
    if F == SPS_F:
        turn = math.degrees(math.acos(unit(np.cross(r, v)) @ unit(np.cross(z[:3], z[3:]))))
        dv, dv0 = (SPS_I * G0 * math.log(MI / q) / FT for q in (m, flat[3]))
        case("APO-V4a", "insertion burn, engine at its rated thrust", t, TBL, .02, "s")
        case("APO-V4b", "propellant used, tolerance 2% of the amount used", (MI - m) / LB, (MI - MF) / LB, .02, "lb")
        case("APO-V4c", "velocity change", dv, 2917.5, .01, "ft/s")
        case("APO-V4d", "orbit high point", ap, 169.7, .05, "n mi")
        case("APO-V4e", "orbit low point", pe, 60.0, .05, "n mi")
        info(f"the plane that holds the landing site needs a {turn:.1f} deg turn; without it the velocity change is {dv0:.0f} ft/s, {100 * (dv0 / 2917.5 - 1):+.1f}%")
        HALF += [("insertion burn", loi(F, x, .5)[0] / t - 1)]

# ================================================================ 5 powered descent
head("5  Powered descent (GNC-M10)")
RATED = 46706.
DPS_F, DPS_I = .927 * RATED, 303.                           # as in document 05, GNC-M10; three flights gave 301.1 to 306.9 s
M_PDI, M_TD = 33401.6 * LB, 16153.2 * LB                    # AN
A1 = .57 * RATED / 8700.
A1V = np.array([A1 * math.cos(60 * DEG) - GMM / RM ** 2, -A1 * math.sin(60 * DEG)])
JZ, TAIL = -.005, 60.
j_ = np.array([0., JZ])
R1T, V1T = np.array([2200., -7500.]), np.array([-44., 129.])
BRK = dict(r=R1T + V1T * TAIL + A1V * TAIL ** 2 / 2 + j_ * TAIL ** 3 / 6, v=V1T + A1V * TAIL + j_ * TAIL ** 2 / 2, a=A1V + j_ * TAIL, jz=JZ)
APP = dict(r=np.array([30., -11.]), v=np.array([-1., 0.]), a=np.array([-.02, -.25]), jz=0.)          # approach acceleration and jerk fitted to the flight plan in document 05
# crew's final phase from the altitude and speed calls, LSJ: seconds after the 400 ft call at 102:43:26, altitude ft, forward speed ft/s
CREW = np.array([[0, 400, 58], [7, 350, 55], [9, 330, 53], [20, 300, 47], [26, 270, 38], [41, 250, 19], [50, 220, 13], [58, 200, 11], [65, 160, 10], [74, 120, 9],
                 [79, 100, 9], [88, 75, 6], [102, 60, 2], [111, 40, 3], [115, 30, 4], [119, 20, 2], [133.9, 5, 0]], float)


def descend(R0, crew, h=.1):
    """altitudes are above the landing-site radius"""
    ve, RM, K = DPS_I * G0, RLS, round(.1 / h)
    a = -R0 / RM
    r = (RM + 49376 * FT) * np.array([math.cos(a), math.sin(a)])
    up = unit(r)
    v = 5564.9 * FT * (math.cos(.03 * DEG) * np.array([-up[1], up[0]]) + math.sin(.03 * DEG) * up)
    m, t, ph, T, F, k, E = M_PDI, 0., 63, -580., .1 * RATED, 0, {}
    Fc, u = F, -unit(v)
    uc = u
    while t < 1000:
        th = -WM * t
        cu = np.array([math.cos(th), math.sin(th)])
        cd = np.array([-cu[1], cu[0]])
        w = v + WM * np.array([-r[1], r[0]])
        p = r - RM * cu
        x, vx = np.array([p @ cu, p @ cd]), np.array([w @ cu, w @ cd])
        rm = nrm(r)
        alt, hd = rm - RM, w @ r / rm
        g = GMM / rm ** 2
        if ph != 66 and k % (20 * K) == 0:
            tg_ = BRK if ph == 63 else APP

            def root(T, q):
                for _ in range(8):
                    f_ = ((q["jz"] * T + 6 * q["a"][1]) * T + 18 * q["v"][1] + 6 * vx[1]) * T + 24 * (q["r"][1] - x[1])
                    T -= f_ / ((3 * q["jz"] * T + 12 * q["a"][1]) * T + 18 * q["v"][1] + 6 * vx[1])
                return T
            T = root(T, tg_)
            if ph == 63 and T >= -TAIL:
                ph, E["high"], tg_ = 64, (t, alt, m), APP
                T = root(-150., APP)
            q = (T + 2.2) / T
            c = ((3 * q * q - 2 * q) * 12 / T / T * (tg_["r"] - x) + (4 * q * q - 3 * q) * 6 / T * tg_["v"] + (2 * q * q - q) * 6 / T * vx
                 + (6 * q * q - 6 * q + 1) * tg_["a"]) + np.array([g, 0.])
            uc, want = (c[0] * cu + c[1] * cd) / nrm(c), m * nrm(c)
            if t < 26:
                Fc = .1 * RATED
            elif ph == 63 and "throttle" not in E:
                Fc = DPS_F
                if t > 60 and want < .57 * RATED:
                    E["throttle"], Fc = (t, alt, m), want
            else:
                Fc = min(want, .65 * RATED) if want > .11 * RATED else .11 * RATED
            if alt <= 512 * FT and "low" not in E:
                E["low"] = (t, alt, m)
            if ph == 64 and alt <= (400 if crew else 150) * FT:
                ph, E["manual"] = 66, (t, alt, m)
        if ph == 66 and k % (5 * K) == 0:
            if crew:
                s = t - E["manual"][0]
                hr, hr1 = np.interp([s, s + 2], CREW[:, 0], CREW[:, 1]) * FT
                az = ((hr1 - hr) / 2 + (hr - alt) / 5 - hd) / 1.5 + g
                ax = (np.interp(s, CREW[:, 0], CREW[:, 2]) * FT - vx[1]) / 5
            else:
                az, ax = (-3 * FT - hd) / 1.5 + g, -vx[1] / 5
            ax = max(-.364 * az, min(.364 * az, ax))
            uc, Fc = (az * cu + ax * cd) / math.hypot(az, ax), max(.11 * RATED, min(.65 * RATED, m * math.hypot(az, ax)))
        if alt <= 5.3 * FT:
            E["touch"] = (t, x[1], m, hd)
            return E
        c, lim = max(-1., min(1., u @ uc)), 10 * DEG * h
        u = math.cos(lim) * u + math.sin(lim) * unit(uc - c * u) if math.acos(c) > lim else uc
        F += max(-4e4 * h, min(4e4 * h, Fc - F))
        md = F / ve
        a1 = F / m * u - GMM * r / rm ** 3
        r2 = r + h / 2 * v
        a2 = F / (m - md * h / 2) * u - GMM * r2 / nrm(r2) ** 3
        r, v, m, t, k = r + h * v + h * h / 2 * a2, v + h * a2, m - md * h, t + h, k + 1
    return E


R0 = brentq(lambda x: (lambda e: e["high"][0] - e["throttle"][0])(descend(x, False)) - 121., 478e3, 500e3, xtol=300.)
info(f"TARGET: ignition {R0 / 1e3:.0f} km short of the site puts throttle-down 121 s before the approach phase, as flown")
LOAD, DOI_USE = 18184., 268.0                               # MR 9.13.1; burned at descent orbit insertion, AN
auto, E = descend(R0, False), descend(R0, True)
left = lambda e: LOAD - DOI_USE - (M_PDI - e["touch"][2]) / LB
info(f"automatic landing: approach phase at {auto['high'][0]:.0f} s, 512 ft at {auto['low'][0]:.0f} s against 606 s in the flight plan, touchdown at {auto['touch'][0]:.1f} s, propellant left {left(auto):.0f} lb")
case("APO-V5a", "start of the approach phase", auto["high"][0], 507.0, .02, "s")
case("APO-V5b", "automatic touchdown against the flight plan; approach targets tuned in document 05", auto["touch"][0], 714.0, .02, "s", fit=True)
case("APO-V5c", "time at the 400 ft call; approach targets fitted in document 05", E["manual"][0], 621.0, .02, "s", fit=True)
case("APO-V5d", "descent propellant left, tolerance 2% of the load", left(E), 770., .02 * LOAD, "lb", rel=False)
use = E["touch"][2] * GMM / RLS ** 2 / DPS_I / G0 / LB
info(f"touchdown {E['touch'][0]:.1f} s, published 754.9; {E['touch'][3] / FT:.1f} ft/s; mass {E['touch'][2] / LB:.0f} lb, published {M_TD / LB:.0f}; hover uses {use:.1f} lb/s")
info(f"velocity change {DPS_I * G0 * math.log(M_PDI / E['touch'][2]) / FT:.0f} ft/s, published about 6775 or 6930 (MR)")
e = descend(R0, True, .05)
info(f"half the step size: approach phase {e['high'][0] - E['high'][0]:+.1f} s, 400 ft {e['manual'][0] - E['manual'][0]:+.1f} s, propellant left {left(e) - left(E):+.0f} lb")

# ================================================================ 6 lunar module ascent
head("6  Ascent from the Moon (GNC-M9)")
APS_F, APS_I, MLO = 3451.5 * LBF, 309.1, 10776.6 * LB       # mean of the two times in MR table 9.9-I; liftoff mass, AN
r, v, m, md = np.array([RLS, 0, 0]), np.array([0, -WM * RLS, 0]), MLO, APS_F / APS_I / G0
for _ in range(20):                                         # 10 s straight up
    r, v, m = step(r, v, m, np.array([1., 0, 0]), APS_F, md, .5, gM)
VH, VR = 5537.0 * FT, 32 * FT                               # best estimate, MR table 5-V
t, r, v, m = guided([dict(F=APS_F, md=md, m0=m)], 10., r, v, dict(r=RLS + 60300 * FT, v=math.hypot(VH, VR), fpa=math.atan2(VR, VH), iy=np.array([0, 0, -1.])),
                    gM, u=np.array([1., 0, 0]), rate=5 * DEG)[-1]
case("APO-V6a", "ascent burn", t, 434.88, .02, "s")
case("APO-V6b", "propellant used, tolerance 2% of the load", (MLO - m) / LB, 4767., .02 * 5238, "lb", rel=False)
case("APO-V6c", "velocity change", APS_I * G0 * math.log(MLO / m) / FT, 6070.1, .01, "ft/s")
ap, pe = orbit(r, v, RLS)
info(f"mass at insertion {m / LB:.0f} lb, published 5928.6; orbit {ap:.1f} by {pe:.1f} n mi above the landing-site radius, published 48.0 by 9.4")

# ================================================================ 7 transearth injection and coast
head("7  Transearth injection and coast (ORB-M10, ORB-M4)")
tt, te, MT = G(135, 23, 42.28), G(135, 26, 13.69), 36965.7 * LB
yt = rel_(tt, lunar_state(tt, 52.4 * NM, -.16, 164.02, 5376.0 * FT, -.03, -62.77))                    # MR table 7-II
ye = lunar_state(te, 58.1 * NM, .50, 154.02, 8589.0 * FT, 5.13, -62.60)
ze = rel_(te, ye)
NE = unit(np.cross(ze[:3], ze[3:]))


def tei(F, x):
    return burn(yt, MT, F, SPS_I, attitude(yt, *x), lambda r, v: nrm(v) - 8589.0 * FT)


def tei_miss(x, F):
    t, r, v, m = tei(F, x)
    return fpa(r, v) - 5.13, unit(v) @ NE * 10


for lab, F in (("rated thrust", SPS_F), ("thrust taken from the insertion burn", F_CAL)):
    t, r, v, m = tei(F, fsolve(tei_miss, (.1, 0.), args=(F,), xtol=1e-7))
    info(f"{lab}: burn {t:.1f} s, cutoff altitude {(nrm(r) - RM) / NM:.1f} n mi (published 58.1), mass {m / LB:.0f} lb (published 26792.7)")
case("APO-V7a", "return burn, thrust taken from the insertion burn", t, 151.41, .02, "s")
case("APO-V7b", "velocity change", SPS_I * G0 * math.log(MT / m) / FT, 3279.0, .01, "ft/s")
RI = lambda y: nrm(y[:3]) - RE * (1 - FE * (POLE @ y[:3] / nrm(y[:3])) ** 2) - 121920.
EIE = event(lambda t, y: RI(y), -1)
per = lambda y: prop(y, te, te + 80 * 3600, event(lambda t, y: y[:3] @ y[3:], 1))
s = per(ye)
info(f"no correction: closest approach to Earth {(RI(s.y[:, -1]) + 121920) / 1e3:.0f} km at {hms(s.t[-1])}")
s = prop(ye, te, te + 80 * 3600, EIE)
if s.t[-1] < te + 79 * 3600:
    q = s.y[:, -1]
    info(f"   it meets 400,000 ft at {hms(s.t[-1])} at {fpa(q[:3], q[3:]):.2f} deg; Mission Report 195:05:57 at -0.70 deg")
s = per(lunar_state(te, 58.1 * NM, .50, 154.02, 8589.0 * FT, 5.13, -62.60, "Moon"))
info(f"CHECK the same with the heading read from the Moon's axis: {(RI(s.y[:, -1]) + 121920) / 1e3:.0f} km")
tm = G(150, 29, 57.4)
ym = prop(ye, te, tm).y[:, -1]
perp = unit(np.cross(unit(ym[:3]), np.cross(ym[3:], ym[:3])))


def corr(d):
    s = prop(np.concatenate([ym[:3], ym[3:] + d * perp]), tm, tm + 60 * 3600, EIE)
    return s.t[-1], s.y[:, -1]


d = brentq(lambda d: fpa(corr(d)[1][:3], corr(d)[1][3:]) + 6.48, -12., 12., xtol=1e-4)
t, y = corr(d)
b = e2i(t).T
rb, vb = b @ y[:3], b @ y[3:]
case("APO-V7c", "correction at 150:29:57 that gives the flown entry angle of -6.48 deg", abs(d), 0., 5., "m/s", rel=False)
info(f"that is {abs(d) / FT:.1f} ft/s; the crew's correction was 4.8 ft/s")
lon = math.degrees(math.atan2(rb[1], rb[0]))
e = np.array([-math.sin(lon * DEG), math.cos(lon * DEG), 0])
info(f"entry interface at {hms(t)}, latitude {math.asin(rb[2] / nrm(rb)) / DEG:.2f}, longitude {lon:.2f}, heading "
     f"{math.degrees(math.atan2(vb @ e, vb @ np.cross(unit(rb), e))):.2f}, speed {nrm(vb) / FT:.1f} ft/s; published 195:03:05.7, -3.19, 171.96, 50.18, 36194.4")

# ================================================================ 8 entry
head("8  Entry (AER-M1, AER-M13)")
M_CM, S_CM, CD_CM, LD_CM = 12095.5 * LB, math.pi * 1.956 ** 2, 1.414, .30          # mass and lift-to-drag, AN; drag from the panel method of document 04


def entry(phi, r, v, dt=.2, cd=CD_CM, ld=LD_CM, rho=1.):
    """full lift up until deceleration has passed its first peak and descent is slower than 213 m/s, then bank phi with a reversal every 60 s"""
    sw, t, gm, r0, st = None, 0., 0., r.copy(), {}

    def acc(r, v, b):
        w = v - WE * np.cross(Z3, r)
        V = nrm(w)
        D = .5 * rho * air(alt_e(r))[1] * V * V * S_CM * cd / M_CM
        uw = w / V
        n = unit(r - (r @ uw) * uw)
        return D * ld * (math.cos(b) * n + math.sin(b) * np.cross(uw, n)) - D * uw + gEz(r), D * math.hypot(1, ld) / G0, w @ unit(r), V
    b = 0.
    while t < 1500:
        a1, g, hd, V = acc(r, v, b)
        if g > gm:
            gm = g
            if sw is None:
                st["peak"] = (t, alt_e(r), V)
        if sw is None and gm > 1 and g < gm - .01 and hd > -213.4:
            sw = t
        b = 0. if sw is None else phi * (1 if int((t - sw) / 60) % 2 == 0 else -1)
        if alt_e(r) < 7315:
            break
        a2 = acc(r + dt / 2 * v, v + dt / 2 * a1, b)[0]
        a3 = acc(r + dt / 2 * v + dt * dt / 4 * a1, v + dt / 2 * a2, b)[0]
        a4 = acc(r + dt * v + dt * dt / 2 * a2, v + dt * a3, b)[0]
        r, v, t = r + dt * v + dt * dt / 6 * (a1 + a2 + a3), v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4), t + dt
    c, s_ = math.cos(-WE * t), math.sin(-WE * t)
    q = np.array([c * r[0] - s_ * r[1], s_ * r[0] + c * r[1], r[2]])
    st["bank"] = sw
    return RE * math.acos(max(-1, min(1, unit(q) @ unit(r0)))), gm, t, st


r = geodetic(121920., -3.19, 171.96)                                    # AN
v = place(r, 36194.4 * FT, -6.48, 50.18, Z3)
phi = brentq(lambda p: entry(p, r, v, .25)[0] - 1497 * NM, 30 * DEG, 88 * DEG, xtol=2e-3)
rg, gm, t, st = entry(phi, r, v, .25)
info(f"TARGET: a bank angle of {phi / DEG:.1f} deg from {st['bank']:.0f} s, after the first peak at {st['peak'][0]:.0f} s, gives the flown range of 1,497 n mi ({rg / NM:.0f} n mi at drogue altitude)")
case("APO-V8a", "peak deceleration", gm, 6.56, .10, "g")
info(f"peak at {st['peak'][0]:.0f} s, {st['peak'][1] / 1e3:.1f} km, {st['peak'][2]:.0f} m/s")
case("APO-V8b", "entry interface to drogue altitude", t, 541.2, .02, "s")
v_ = place(r, 36194.4 * FT, -6.58, 50.18, Z3)
for lab, a in (("entry angle 0.1 deg steeper", dict(v=v_)), ("drag coefficient 10% lower", dict(cd=.9 * CD_CM)), ("lift-to-drag 0.27", dict(ld=.27)), ("lift-to-drag 0.33", dict(ld=.33)), ("air 10% denser", dict(rho=1.1))):
    info(f"{lab}: first peak {entry(phi, r, a.pop('v', v), .25, **a)[1]:.2f} g")
info(f"entry from this script's own return trajectory instead: peak {entry(phi, rb, vb, .25)[1]:.2f} g")
HALF += [("entry peak", entry(phi, r, v, .125)[1] / gm - 1), ("time to drogue altitude", entry(phi, r, v, .125)[2] / t - 1)]

head("Summary")
info("change on halving the step size: " + ", ".join(f"{k} {100 * x:+.3f}%" for k, x in HALF))
n = {k: [c for c, x in R if x == k] for k in ("PASS", "MISS", "FIT")}
print(f"{len(R)} cases: {len(n['PASS'])} pass, {len(n['MISS'])} miss ({', '.join(n['MISS'])}), {len(n['FIT'])} fit ({', '.join(n['FIT'])})")
