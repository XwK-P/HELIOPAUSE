"""Evidence for docs/simulation/missions/apollo-11.md. This is not game code.

Reconstructs Apollo 11 phase by phase from published vehicle data and compares the result with
published flight values. Each phase starts from the published state at its beginning, so an error
stays in the phase that made it. For every case the script prints: identifier, computed value,
published value, error, tolerance, PASS or MISS. Lines marked FIT are inputs that were adjusted
to a published value. They are never counted as cases.

Where the published values come from: the source pages could not be opened while this was written,
so the numbers in PUB were entered from memory of the tables in NASA SP-4029 and the Apollo 11
Mission Report. The tests in section 0 and the backward propagation in section 4 are there to
catch wrong digits. The document marks every one of these values as unconfirmed.

Standard library, numpy and scipy only. Runs in under half a minute.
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
R = []


def head(s):
    print(f"\n=== {s}  [{time.time() - START:.1f} s]")


def case(cid, what, got, ref, tol, unit="", rel=True):
    err = (got - ref) / abs(ref) if rel else got - ref
    ok = abs(err) <= tol
    R.append((cid, ok))
    e, t = (f"{100 * err:+.2f}%", f"{100 * tol:g}%") if rel else (f"{err:+.4g} {unit}", f"{tol:g} {unit}")
    print(f"{cid:8s}{'PASS' if ok else 'MISS'}  {what}: computed {got:.6g} {unit}, published {ref:.6g} {unit}, error {e}, tolerance {t}")


def info(s):
    print("        " + s)


def G(h, m, s):
    return h * 3600 + m * 60 + s


def hms(t):
    return f"{int(t // 3600)}:{int(t % 3600 // 60):02d}:{t % 60:04.1f}"


nrm = lambda a: math.sqrt(float(a @ a))
unit = lambda a: a / nrm(a)

# ---------------------------------------------------------------- published data (US units as published)
MASS = {  # pounds at first ignition: parts, then the published total
    "S-IC": ((287531, 3305786, 1424889, 5442), 5023648),              # dry, LOX, RP-1, other
    "S-II": ((79714, 819050, 158116, 1260), 1058140),                 # dry, LOX, LH2, other
    "S-IVB": ((24852, 192497, 43608, 1656), 262613)}
INTER1, INTER2, IU, SPACECRAFT, LES, TOTAL = 11477, 8076, 4275, 109646, 8910, 6477875
T_CECO1, T_OECO1, T_IGN2, T_CECO2, T_OECO2, T_IGN3, T_CO3 = 135.20, 161.63, 164.0, 460.62, 548.22, 552.20, 699.33
TLI = G(2, 50, 13.03)
TLI_STATE = (180.581 * NM, 9.9826, -164.8373, 35545.6 * FT, 7.367, 60.073)   # altitude, geodetic lat, lon, speed, FPA, heading
MCC = G(26, 45, 1.77)
MCC_STATE = (109477.2 * NM, 6.00, -11.17, 5010.0 * FT, 76.88, 120.87)
PRE_STATE = (109475.3 * NM, 5.99, -11.16, 5025.0 * FT, 77.05, 120.88)        # at ignition of that correction, 26:44:58.64

# ---------------------------------------------------------------- Sun, Moon and Earth rotation (ORB-M1 in the game)
MLR = np.array([int(x) for x in """
0 0 1 0 6288774 -20905355 2 0 -1 0 1274027 -3699111 2 0 0 0 658314 -2955968 0 0 2 0 213618 -569925 0 1 0 0 -185116 48888
0 0 0 2 -114332 -3149 2 0 -2 0 58793 246158 2 -1 -1 0 57066 -152138 2 0 1 0 53322 -170733 2 -1 0 0 45758 -204586
0 1 -1 0 -40923 -129620 1 0 0 0 -34720 108743 0 1 1 0 -30383 104755 2 0 0 -2 15327 10321 0 0 1 2 -12528 0
0 0 1 -2 10980 79661 4 0 -1 0 10675 -34782 0 0 3 0 10034 -23210 4 0 -2 0 8548 -21636 2 1 -1 0 -7888 24208
2 1 0 0 -6766 30824 1 0 -1 0 -5163 -8379 1 1 0 0 4987 -16675 2 -1 1 0 4036 -12831 2 0 2 0 3994 -10445
4 0 0 0 3861 -11650 2 0 -3 0 3665 14403 0 1 -2 0 -2689 -7003 2 0 -1 2 -2602 0 2 -1 -2 0 2390 10056
1 0 1 0 -2348 6322 2 -2 0 0 2236 -9884 0 1 2 0 -2120 5751 0 2 0 0 -2069 0 2 -2 -1 0 2048 -4950
2 0 1 -2 -1773 4130 2 0 0 2 -1595 0 4 -1 -1 0 1215 -3958 0 0 2 2 -1110 0 3 0 -1 0 -892 3258
2 1 1 0 -810 2616 4 -1 -2 0 759 -1897 0 2 -1 0 -713 -2117 2 2 -1 0 -700 2354 2 1 -2 0 691 0
2 -1 0 -2 596 0 4 0 1 0 549 -1423 0 0 4 0 537 -1117 4 -1 0 0 520 -1571 1 0 -2 0 -487 -1739
2 1 0 -2 -399 0 0 0 2 -2 -381 -4421 1 1 1 0 351 0 3 0 -2 0 -340 0 4 0 -3 0 330 0
2 -1 2 0 327 0 0 2 1 0 -323 1165 1 1 -1 0 299 0 2 0 3 0 294 0 2 0 -1 -2 0 8752""".split()], float).reshape(-1, 6)
MB = np.array([int(x) for x in """
0 0 0 1 5128122 0 0 1 1 280602 0 0 1 -1 277693 2 0 0 -1 173237 2 0 -1 1 55413 2 0 -1 -1 46271 2 0 0 1 32573
0 0 2 1 17198 2 0 1 -1 9266 0 0 2 -1 8822 2 -1 0 -1 8216 2 0 -2 -1 4324 2 0 1 1 4200 2 1 0 -1 -3359
2 -1 -1 1 2463 2 -1 0 1 2211 2 -1 -1 -1 2065 0 1 -1 -1 -1870 4 0 -1 -1 1828 0 1 0 1 -1794 0 0 0 3 -1749
0 1 -1 1 -1565 1 0 0 1 -1491 0 1 1 1 -1475 0 1 1 -1 -1410 0 1 0 -1 -1344 1 0 0 -1 -1335 0 0 3 1 1107
4 0 0 -1 1021 4 0 -1 1 833 0 0 1 -3 777 4 0 -2 1 671 2 0 0 -3 607 2 0 2 -1 596 2 -1 1 -1 491
2 0 -2 1 -451 0 0 3 -1 439 2 0 2 1 422 2 0 -3 -1 421 2 1 -1 1 -366 2 1 0 1 -351 4 0 0 1 331
2 -1 1 1 315 2 -2 0 -1 302 0 0 1 3 -283 2 1 1 -1 -229 1 1 0 -1 223 1 1 0 1 223 0 1 -2 -1 -220
2 1 -1 -1 -220 1 0 1 1 -185 2 -1 -2 -1 181 0 1 2 1 -177 4 0 -2 -1 176 4 -1 -1 -1 166 1 0 1 -1 -164
4 0 1 -1 132 1 0 -1 -1 -119 4 -1 0 -1 115 2 -2 0 1 107""".split()], float).reshape(-1, 5)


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


def moon(T):
    """geocentric Moon, m, J2000 equatorial axes; truncated ELP series in the form given by Meeus, ch. 47"""
    L = 218.3164477 + 481267.88123421 * T - .0015786 * T * T
    X = np.array([297.8501921 + 445267.1114034 * T - .0018819 * T * T, 357.5291092 + 35999.0502909 * T - .0001536 * T * T,
                  134.9633964 + 477198.8675055 * T + .0087414 * T * T, 93.2720950 + 483202.0175233 * T - .0036539 * T * T]) * DEG
    E, s, Lr = 1 - .002516 * T, math.sin, L * DEG
    A1, A2, A3 = (119.75 + 131.849 * T) * DEG, (53.09 + 479264.290 * T) * DEG, (313.45 + 481266.484 * T) * DEG
    a, e = MLR[:, :4] @ X, E ** np.abs(MLR[:, 1])
    lam = L + ((MLR[:, 4] * e) @ np.sin(a) + 3958 * s(A1) + 1962 * s(Lr - X[3]) + 318 * s(A2)) / 1e6
    d = 385000560. + (MLR[:, 5] * e) @ np.cos(a)
    b = MB[:, :4] @ X
    be = ((MB[:, 4] * E ** np.abs(MB[:, 1])) @ np.sin(b) - 2235 * s(Lr) + 382 * s(A3) + 175 * s(A1 - X[3]) + 175 * s(A1 + X[3])
          + 127 * s(Lr - X[2]) - 115 * s(Lr + X[2])) / 1e6
    return prec(T).T @ (R1(-obl(T)) @ sph(lam * DEG, be * DEG, d))


def sph(lon, lat, d):
    return d * np.array([math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat)])


def sun(T):
    M, e = (357.52911 + 35999.05029 * T) * DEG, .016708634 - .000042037 * T
    C = (1.914602 * math.sin(M) + .019993 * math.sin(2 * M) + .000289 * math.sin(3 * M)) * DEG
    d = 149597870700. * (1 - e * e) / (1 + e * math.cos(M + C))
    return prec(T).T @ (R1(-obl(T)) @ sph((280.46646 + 36000.76983 * T) * DEG + C, 0, d))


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


tg = np.arange(-7200., 9 * 86400., 3600.)
MP = make_interp_spline(tg, np.array([moon(Tc(t)) for t in tg]), k=7)
MV = MP.derivative()
SP = make_interp_spline(tg, np.array([sun(Tc(t)) for t in tg]), k=5)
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
    """selenographic position; the published heading is measured from Earth's north axis (tested in sections 4 and 7)"""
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


# ---------------------------------------------------------------- standard atmosphere to 86 km (AER-M1)
HB = [0, 11e3, 20e3, 32e3, 47e3, 51e3, 71e3, 84852.]
LBK = [-6.5e-3, 0., 1e-3, 2.8e-3, 0., -2.8e-3, -2e-3]
TB, PB = [288.15], [101325.]
for i in range(7):
    TB.append(TB[i] + LBK[i] * (HB[i + 1] - HB[i]))
    PB.append(PB[i] * (math.exp(-.0341632 * (HB[i + 1] - HB[i]) / TB[i]) if LBK[i] == 0 else (TB[i] / TB[i + 1]) ** (.0341632 / LBK[i])))
ZH = [86e3, 90e3, 95e3, 100e3, 105e3, 110e3, 115e3, 120e3, 150e3, 200e3]
LR = [math.log(x) for x in (6.958e-6, 3.416e-6, 1.393e-6, 5.604e-7, 2.325e-7, 9.708e-8, 4.289e-8, 2.222e-8, 2.076e-9, 2.541e-10)]


# tropical model atmosphere, 0 to 25 km by 1 km: density kg/m3 and temperature K. From memory, unconfirmed. Diagnostic only.
TROP_D = [1.167, 1.064, .9689, .8756, .7951, .7199, .6501, .5855, .5258, .4708, .4202, .3740, .3316, .2929, .2578, .2260, .1972, .1676, .1382,
          .1145, .09515, .07938, .06645, .05618, .04763, .04045]
TROP_T = [300, 294, 288, 284, 277, 270, 264, 257, 250, 244, 237, 230, 224, 217, 210, 204, 197, 195, 199, 203, 207, 211, 215, 217, 219, 221]
WARM = False


def air(z):
    """pressure, density, sound speed"""
    if WARM and 0 <= z < 25e3:
        i = int(z / 1e3)
        w = z / 1e3 - i
        d, T = TROP_D[i] * (TROP_D[i + 1] / TROP_D[i]) ** w, TROP_T[i] + w * (TROP_T[i + 1] - TROP_T[i])
        return d * 287.053 * T, d, math.sqrt(1.4 * 287.053 * T)
    if z >= 86e3:
        i = min(sum(z >= q for q in ZH) - 1, 8)
        return 0., math.exp(LR[i] + (LR[i + 1] - LR[i]) * (z - ZH[i]) / (ZH[i + 1] - ZH[i])), 274.1
    h = 6356766. * max(z, 0.) / (6356766. + max(z, 0.))
    i = min(sum(h >= q for q in HB) - 1, 6)
    T = TB[i] + LBK[i] * (h - HB[i])
    p = PB[i] * (math.exp(-.0341632 * (h - HB[i]) / TB[i]) if LBK[i] == 0 else (TB[i] / T) ** (.0341632 / LBK[i]))
    return p, p / 287.053 / T, math.sqrt(1.4 * 287.053 * T)


Z3 = np.array([0, 0, 1.])


def alt_e(r):
    d = nrm(r)
    return d - RE * (1 - FE * (r[2] / d) ** 2)


# ================================================================ 0 consistency of the entered data
head("0  Do the entered numbers hang together?")
for k, (parts, tot) in MASS.items():
    info(f"{k}: parts add to {sum(parts)} lb, published total {tot} lb")
tot = sum(v[1] for v in MASS.values()) + INTER1 + INTER2 + IU + SPACECRAFT
info(f"whole vehicle: parts add to {tot} lb, published total {TOTAL} lb")
y = earth_state(TLI, *TLI_STATE)
c3 = (y[3:] @ y[3:] - 2 * GME / nrm(y[:3])) / FT ** 2
info(f"injection energy C3 from the published state {c3:.0f} ft2/s2, published separately -14979133, ratio {c3 / -14979133:.6f}")

# geocentric Moon from JPL Horizons, ecliptic J2000, km, at three TDB dates: the vectors stored in check_01_orbits.py
HZ = ((2459905.5, -312187.552, -206936.038, 5732.914), (2459911.5, 186411.957, -312481.679, -32602.849), (2459918.5, 314978.554, 230993.282, -4161.643))
worst = max(nrm(R1(84381.448 * AS) @ moon((d - 2451545) / 36525) / 1e3 - np.array(q)) for d, *q in HZ)
case("APO-V0a", "Moon position from the series used here, largest error on three dates", worst, 0., 20., "km", rel=False)

# ================================================================ 1 ascent
head("1  Saturn V ascent (PRP-M2, PRP-M8, AER-M1, GNC-M9)")
CDM = ([0, .6, .8, .95, 1.05, 1.2, 1.5, 2, 3, 4, 6, 10], [.30, .28, .30, .38, .47, .52, .50, .41, .30, .24, .20, .20])   # from memory, unconfirmed
S_REF = 79.5
F1_SL, F1_VAC = 7552000 * LBF, 7552000 * LBF * 304.1 / 265.0       # measured liftoff thrust; ratio from document 02's F-1 figures
F1_MD, F1_AE = F1_SL / 265.0 / G0, (F1_VAC - F1_SL) / 101325.
BUILDUP, RES1, RES2 = 85000 * LB, 70000 * LB, 6000 * LB              # burned before release; left in the S-IC and S-II at cutoff
M_LOX1 = 3305786 * LB
J2_HI, J2_LO = (230000 * LBF, 424.0), (180000 * LBF, 427.0)          # one S-II engine before and after the mixture shift
S4_1, S4_2 = (202603 * LBF, 427.0), (201061 * LBF, 427.0)            # S-IVB first and second burn
LAT0, LON0, AZ0 = 28.608, -80.604, 72.058
M_ON2 = (sum(MASS[k][1] for k in ("S-II", "S-IVB")) + INTER2 + IU + SPACECRAFT) * LB


def fly_ascent(kick, th=None, inlet=True, upto=None, rec=None):
    """returns states at events. Thrust stays in the plane of the pad vertical and the launch azimuth."""
    r = geodetic(20., LAT0, LON0)
    up0 = unit(geodetic(1., LAT0, LON0) - geodetic(0., LAT0, LON0))
    e = unit(np.cross(Z3, up0))
    dr = math.cos(AZ0 * DEG) * np.cross(up0, e) + math.sin(AZ0 * DEG) * e
    v = WE * np.cross(Z3, r)
    ev = {}
    lox0, used = M_LOX1 - BUILDUP * .7, 0.

    def acc(r, v, m, F_vac, Ae, u):
        h = alt_e(r)
        p, rho, a = air(h)
        w = v - WE * np.cross(Z3, r)
        V = nrm(w)
        D = .5 * rho * V * V * S_REF * np.interp(V / a, *CDM)
        F = F_vac - p * Ae
        ax = (F * u - D * w / max(V, 1e-9)) / m
        return ax - GME * r / nrm(r) ** 3 + j2acc(r, Z3), h, V, V / a, .5 * rho * V * V, nrm(ax) / G0

    def leg(t, r, v, m, t1, eng, steer, mstop=None, vstop=None, dt=.25, tag=""):
        """engine model eng(t, m, accel) gives vacuum thrust, flow and exit area"""
        g = 1.2
        while t < t1 - 1e-9:
            h = min(dt, t1 - t)
            F, md, Ae = eng(t, m, g)
            if mstop and m - md * h <= mstop:
                h, t1 = (m - mstop) / md, t
            u = steer(t, r, v)
            a1, z, V, M, q, g = acc(r, v, m, F, Ae, u)
            if rec is not None:
                rec.append((t, z, V, M, q, g))
            a2 = acc(r + .5 * h * v, v + .5 * h * a1, m - .5 * md * h, F, Ae, u)[0]
            a3 = acc(r + .5 * h * v + .25 * h * h * a1, v + .5 * h * a2, m - .5 * md * h, F, Ae, u)[0]
            a4 = acc(r + h * v + .5 * h * h * a2, v + h * a3, m - md * h, F, Ae, u)[0]
            rn, vn = r + h * v + h * h / 6 * (a1 + a2 + a3), v + h / 6 * (a1 + 2 * a2 + 2 * a3 + a4)
            if vstop and nrm(vn) >= vstop:
                x = (vstop - nrm(v)) / (nrm(vn) - nrm(v))
                return t + x * h, r + x * (rn - r), v + x * (vn - v), m - md * h * x
            r, v, m, t = rn, vn, m - md * h, t + h
            if mstop and t1 < t:
                break
        return t, r, v, m

    def f1(n):
        def eng(t, m, g):
            k = 1.
            if inlet:   # PRP-M8: inlet pressure up by 5% of chamber pressure raises flow by 2.2%. Oxygen column from document 03's stack
                left = max(0., 1 - (TOTAL * LB - BUILDUP - m) * .7 / lox0)
                dp = 1141 * G0 * (g * (21.6 + 14.4 * left) - 1.2 * 36.)
                k = 1 + .44 * dp / 67.7e5
            return n / 5 * F1_VAC * k, n / 5 * F1_MD * k, n / 5 * F1_AE
        return eng

    def s1(t, r, v):
        w = v - WE * np.cross(Z3, r)
        if t < 13.2:
            return up0
        if t < 23.2:
            a = kick * (t - 13.2) / 10
            return math.cos(a) * up0 + math.sin(a) * dr
        w = w - (w @ np.cross(up0, dr)) * np.cross(up0, dr)
        return unit(w)

    t, m = .3, TOTAL * LB - BUILDUP
    t, r, v, m = leg(t, r, v, m, T_CECO1, f1(5), s1)
    ev["ceco1"] = (t, r, v, m)
    mend = M_ON2 + (INTER1 + 287531 + 5442) * LB + RES1
    t, r, v, m = leg(t, r, v, m, 300., f1(4), s1, mstop=mend)
    ev["oeco1"] = (t, r, v, m)
    if upto == 1:
        return ev
    off = lambda t, m, g: (0., 0., 0.)
    t, r, v, _ = leg(t, r, v, m, t + T_IGN2 - T_OECO1, off, s1)
    ign2 = t
    up1, z1 = unit(r), None
    nrmv = unit(np.cross(r, v))
    hz = np.cross(nrmv, up1)

    def s2(t, r, v):                        # linear tangent law, held in inertial axes
        x = th[0] - th[1] * (t - ign2) / 100
        return unit(hz + x * up1)

    def j2(n, hi):
        F, I = J2_HI if hi else J2_LO
        return lambda t, m, g: (n * F, n * F / I / G0, 0.)
    m = M_ON2 + INTER1 * LB
    t, r, v, m = leg(t, r, v, m, ign2 + 28.3, j2(5, 1), s2, dt=1.)
    t, r, v, m = leg(t, r, v, m - INTER1 * LB, ign2 + 33.9, j2(5, 1), s2, dt=1.)
    t, r, v, m = leg(t, r, v, m - LES * LB, ign2 + T_CECO2 - T_IGN2, j2(5, 1), s2, dt=1.)
    ev["ceco2"] = (t, r, v, m)
    t, r, v, m = leg(t, r, v, m, ign2 + 498. - T_IGN2, j2(4, 1), s2, dt=1.)
    mend = M_ON2 - LES * LB - (819050 + 158116) * LB + RES2
    t, r, v, m = leg(t, r, v, m, t + 200, j2(4, 0), s2, mstop=mend, dt=1.)
    ev["oeco2"] = (t, r, v, m)
    m = (MASS["S-IVB"][1] + IU + SPACECRAFT - LES) * LB
    t, r, v, _ = leg(t, r, v, m, t + T_IGN3 - T_OECO2, off, s2, dt=1.)
    ev["ign3"] = (t, r, v, m)
    t, r, v, m = leg(t, r, v, m, t + 400, lambda t, m, g: (S4_1[0], S4_1[0] / S4_1[1] / G0, 0.), s2, vstop=25561.6 * FT, dt=1.)
    ev["co3"] = (t, r, v, m)
    return ev


def fpa(r, v):
    return math.asin(unit(r) @ unit(v)) / DEG


for inl in (False, True):
    kick = brentq(lambda k: alt_e(fly_ascent(k, inlet=inl, upto=1)["oeco1"][1]) - 35.701 * NM, 1 * DEG, 12 * DEG, xtol=1e-5)
    e1 = fly_ascent(kick, inlet=inl, upto=1)
    if not inl:
        info(f"with constant engine flow the S-IC runs dry at {e1['oeco1'][0]:.1f} s ({100 * (e1['oeco1'][0] / T_OECO1 - 1):+.1f}%)")


def miss(x):
    r, v = fly_ascent(kick, x)["co3"][1:3]
    return (alt_e(r) - 103.202 * NM) / 1e3, fpa(r, v) - .011


th = fsolve(miss, (.55, .13), xtol=1e-7)
rec = []
A = fly_ascent(kick, th, rec=rec)
info(f"FIT: kick {kick / DEG:.2f} deg to the S-IC cutoff altitude; tangent law {th[0]:.4f} - {th[1]:.4f} t/100 s to insertion altitude and flight-path angle")
rel = lambda e: nrm(e[2] - WE * np.cross(Z3, e[1]))
t, r, v, m = A["oeco1"]
case("APO-V1a", "S-IC outboard engine cutoff time", t, T_OECO1, .02, "s")
case("APO-V1b", "S-IC cutoff speed, inertial", nrm(v) / FT, 9068.6, .01, "ft/s")
info(f"flight-path angle there {fpa(r, v):.2f} deg, published 19.114; Earth-fixed speed {rel(A['oeco1']) / FT:.0f} ft/s, published 7851.9")
i = next(k for k, x in enumerate(rec) if x[3] >= 1)
case("APO-V1c", "time of Mach 1", rec[i][0], 66.3, .02, "s")
q = max((x for x in rec if x[0] < 160), key=lambda x: x[4])
case("APO-V1d", "time of maximum dynamic pressure", q[0], 83.0, .02, "s")
case("APO-V1e", "maximum dynamic pressure", q[4] / 47.880259, 735.17, .10, "lb/ft2")
info(f"altitude at that moment {q[1] / NM:.2f} n mi, published 7.326")
WARM = True
kw = brentq(lambda k: alt_e(fly_ascent(k, upto=1)["oeco1"][1]) - 35.701 * NM, 1 * DEG, 12 * DEG, xtol=1e-5)
rw = []
fly_ascent(kw, upto=1, rec=rw)
qw, iw = max(rw, key=lambda x: x[4]), next(x for x in rw if x[3] >= 1)
WARM = False
info(f"same flight through a tropical atmosphere: Mach 1 at {iw[0]:.1f} s, maximum dynamic pressure {qw[4] / 47.880259:.0f} lb/ft2 at {qw[0]:.1f} s and {qw[1] / NM:.2f} n mi")
case("APO-V1f", "peak S-IC acceleration", max(x[5] for x in rec if x[0] < 163), 3.94, .10, "g")
t2, r2, v2, m2 = A["oeco2"]
case("APO-V1g", "S-II burn time, ignition to outboard cutoff", t2 - A["oeco1"][0] - (T_IGN2 - T_OECO1), T_OECO2 - T_IGN2, .02, "s")
case("APO-V1h", "peak S-II acceleration", max(x[5] for x in rec if 170 < x[0] < t2), 1.82, .10, "g")
case("APO-V1i", "S-II cutoff speed, inertial", nrm(v2) / FT, 22690.8, .01, "ft/s")
case("APO-V1j", "S-II cutoff altitude", alt_e(r2) / NM, 101.142, .05, "n mi")
t3, r3, v3, m3 = A["co3"]
case("APO-V1k", "S-IVB first burn time", t3 - A["ign3"][0], T_CO3 - T_IGN3, .02, "s")
case("APO-V1l", "time of orbital cutoff, whole ascent run without a reset", t3, T_CO3, .02, "s")
case("APO-V1m", "mass in orbit", m3 / LB, 297848, .02, "lb")
s4 = (192497 + 43608) * LB
info(f"mass difference is {100 * (m3 - 297848 * LB) / s4:+.1f}% of the S-IVB propellant load")
h3 = np.cross(r3, v3)
case("APO-V1n", "inclination without yaw steering", math.acos(h3[2] / nrm(h3)) / DEG, 32.521, .5, "deg", rel=False)

# ================================================================ 2 translunar injection
head("2  Parking orbit and translunar injection burn (ORB-M4, ORB-M10, PRP-M2)")
VENT = 3000 * LB                             # hydrogen vented and gas used in the parking orbit, unconfirmed
y0 = earth_state(T_CO3, 103.202 * NM, 32.4865, -53.4588, 25567.8 * FT, .012, 88.414)
tb = G(2, 44, 16.20)
ypo = prop(y0, T_CO3, tb).y[:, -1]
m0 = 297848 * LB - VENT


def burn(y0, m0, F, isp, steer, gravity, stop, tmax, dt=1.):
    """RK4 burn; steer(t, r, v) gives the thrust direction; stop(r, v) crosses zero from below at cutoff"""
    r, v, t, md = y0[:3].copy(), y0[3:].copy(), 0., F / isp / G0
    while t < tmax:
        u = lambda s, r, v: steer(t + s, r, v) * F / (m0 - md * (t + s)) + gravity(r)
        a1 = u(0, r, v)
        a2 = u(dt / 2, r + dt / 2 * v, v + dt / 2 * a1)
        a3 = u(dt / 2, r + dt / 2 * v + dt * dt / 4 * a1, v + dt / 2 * a2)
        a4 = u(dt, r + dt * v + dt * dt / 2 * a2, v + dt * a3)
        rn, vn = r + dt * v + dt * dt / 6 * (a1 + a2 + a3), v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4)
        s0, s1 = stop(r, v), stop(rn, vn)
        if s0 < 0 <= s1:
            x = -s0 / (s1 - s0)
            return t + x * dt, r + x * (rn - r), v + x * (vn - v), m0 - md * (t + x * dt)
        r, v, t = rn, vn, t + dt
    return t, r, v, m0 - md * t


def inplane(y0, a0, a1, yaw=0.):
    """thrust at an inertial pitch angle a0 + a1 t from the starting horizontal, turned out of the starting orbit plane by yaw"""
    up, nn = unit(y0[:3]), unit(np.cross(y0[:3], y0[3:]))
    hz = np.cross(nn, up)
    return lambda t, r, v: math.cos(yaw) * (math.cos(a0 + a1 * t) * hz + math.sin(a0 + a1 * t) * up) + math.sin(yaw) * nn


gE = lambda r: -GME * r / nrm(r) ** 3 + j2acc(r)
TV = 35545.6 * FT


def tli(x, m0=m0):
    return burn(ypo, m0, *S4_2, inplane(ypo, x[0], x[1] / 100), gE, lambda r, v: nrm(v) - TV, 500.)


def e_alt(r, get):
    return alt_e(e2i(get).T @ r)


def tli_miss(x):
    t, r, v, _ = tli(x)
    return (e_alt(r, tb + t) - 180.581 * NM) / 1e4, fpa(r, v) - 7.367


x = fsolve(tli_miss, (.05, -.05), xtol=1e-6)
t, r, v, m = tli(x)
info(f"FIT: thrust pitch {x[0] / DEG:.2f} deg {x[1] / DEG:+.2f} deg per 100 s, to injection altitude and flight-path angle at the published speed")
case("APO-V2a", "S-IVB second burn time", t, 346.83, .02, "s")
dv = S4_2[1] * G0 * math.log(m0 / m)
info(f"velocity change {dv / FT:.0f} ft/s (published 10441), mass at cutoff {m / LB:.0f} lb; 1000 lb of extra venting changes the burn by {tli(x, m0 - 1000 * LB)[0] - t:+.2f} s")
b = e2i(tb + t).T @ r
lat_c, lon = math.asin(b[2] / nrm(b)), math.degrees(math.atan2(b[1], b[0]))
lat = math.degrees(math.atan(math.tan(lat_c) / (1 - FE) ** 2))
case("APO-V2b", "longitude at injection, 2.4 h after insertion", lon, -164.8373, 1., "deg", rel=False)
case("APO-V2c", "latitude at injection", lat, 9.9826, 1., "deg", rel=False)

# ================================================================ 3 translunar coast
head("3  Translunar coast: N-body against patched conics (ORB-M4, ORB-M6)")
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


res = {}
for name, t0, st, alt_p, t_p in (("injection", TLI, TLI_STATE, 896.3, G(75, 5, 21)), ("first midcourse correction", MCC, MCC_STATE, 61.5, G(75, 53, 35))):
    y = earth_state(t0, *st)
    n, p = pericynthion(y, t0), patched(y, t0)
    res[name] = (n, p, y)
    info(f"from the state after {name}: N-body {n[0]:.1f} n mi at {hms(n[1])}; patched conic {p[0]:.1f} n mi at {hms(p[1])}; published {alt_p} n mi at {hms(t_p)}")
    info(f"   patched conic minus N-body: {(p[0] - n[0]) * 1.852:+.0f} km in altitude, {(p[1] - n[1]) / 60:+.1f} min")
n = res["injection"][0]
for lab, b in (("the Sun", "MJ"), ("Earth's oblateness", "MS")):
    o = pericynthion(res["injection"][2], TLI, b)
    info(f"leaving out {lab} changes the N-body pericynthion by {(o[0] - n[0]) * 1.852:+.0f} km and {(o[1] - n[1]) / 60:+.1f} min")
q = n[2].sol(G(26, 44, 58.64))
info(f"after 23.9 h: altitude {(nrm(q[:3]) - RE) / NM:.0f} n mi, published 109475; speed {nrm(q[3:]) / FT:.0f} ft/s, published 5025. A 19.7 ft/s burn away from the S-IVB at 4:40 is not in this arc")
case("APO-V3a", "time of closest approach, coasting from injection", n[1] - TLI, G(75, 5, 21) - TLI, .02, "s")
case("APO-V3b", "pericynthion altitude, coasting from injection", n[0] * 1.852, 896.3 * 1.852, 50., "km", rel=False)
ys = res["injection"][2].copy()
f = lambda d: pericynthion(np.concatenate([ys[:3], ys[3:] * (1 + d / nrm(ys[3:]))]), TLI)
d = brentq(lambda d: f(d)[0] - 896.3, 0., 2., xtol=1e-3)
o = f(d)
info(f"adding {d:.2f} m/s ({d / FT:.1f} ft/s) at injection gives the published altitude; closest approach is then at {hms(o[1])}, published 75:05:21")
dv5 = f(.0152)[0] - f(0)[0]
info(f"rounding of the published speed (0.05 ft/s) alone moves the pericynthion by {dv5 * 1.852:.1f} km")
n = res["first midcourse correction"][0]
rs = []
for i, dx in enumerate((.05 * NM, .005, .005, .05 * FT, .005, .005)):
    st = list(MCC_STATE)
    st[i] += dx
    rs.append((pericynthion(earth_state(MCC, *st), MCC)[0] - n[0]) * 1.852)
info("half a unit in the last published digit of altitude, latitude, longitude, speed, flight-path angle, heading moves the pericynthion by "
     + ", ".join(f"{x:+.1f}" for x in rs) + f" km; root sum square {math.sqrt(sum(x * x for x in rs)):.0f} km")
case("APO-V3c", "time of closest approach after the midcourse correction", n[1] - MCC, G(75, 53, 35) - MCC, .002, "s")
case("APO-V3d", "pericynthion altitude after the midcourse correction", n[0] * 1.852, 61.5 * 1.852, 50., "km", rel=False)
o = pericynthion(earth_state(MCC - 3.13, *PRE_STATE), MCC - 3.13)
info(f"from the state before the correction, closest approach at {hms(o[1])}, published 75:39:30")
case("APO-V3f", "pericynthion altitude from the state before the correction", o[0] * 1.852, 180.0 * 1.852, 50., "km", rel=False)
tl = G(75, 49, 50.37)
L = lunar_read(tl, n[2].sol(tl))
PL = dict(alt=86.7, V=8250.0, fpa=-9.99, az=-62.80, lat=-1.57, lon=-169.58)
info("state at lunar orbit insertion ignition, computed / published: " + ", ".join(f"{k} {L[k]:.2f} / {PL[k]:.2f}" for k in PL))
case("APO-V3e", "speed at lunar orbit insertion ignition", L["V"], 8250.0, .01, "ft/s")

# ================================================================ 4 lunar orbit insertion
head("4  Lunar orbit insertion (ORB-M10, PRP-M2)")
yl = lunar_state(tl, 86.7 * NM, -1.57, -169.58, 8250.0 * FT, -9.99, -62.80)
bk = prop(yl, tl, MCC).y[:, -1]
info(f"heading convention test: that state run backward 49 h gives altitude {(nrm(bk[:3]) - RE) / NM:.0f} n mi and speed {nrm(bk[3:]) / FT:.1f} ft/s at the correction; published 109477 and 5010.0")
gM = lambda r: -GMM * r / nrm(r) ** 3
rel_ = lambda get, y: np.concatenate([y[:3] - MP(get), y[3:] - MV(get)])
z = rel_(tl, yl)
SPS_F, SPS_I = 20500 * LBF, 314.5                           # nominal service engine, document 02
MI, MF, TBL = 96061.6 * LB, 72037.6 * LB, 357.53
F_CAL = (MI - MF) / TBL * SPS_I * G0


SITE = moonrot(G(102, 45, 40)).T @ sph(23.473 * DEG, .674 * DEG, 1.)      # landing site direction at the landing time


def loi(F, a0, yaw):
    """retrograde burn at a fixed inertial attitude, cut off at the published speed"""
    return burn(z, MI, F, SPS_I, inplane(z, a0, 0., yaw), gM, lambda r, v: 5479.0 * FT - nrm(v), 500.)


def orbit(r, v):
    e, h = v @ v / 2 - GMM / nrm(r), np.cross(r, v)
    ec = math.sqrt(1 + 2 * e * (h @ h) / GMM ** 2)
    p = h @ h / GMM
    return (p / (1 - ec) - RM) / NM, (p / (1 + ec) - RM) / NM


for lab, F in (("nominal thrust 20,500 lbf", SPS_F), ("thrust from the measured propellant flow", F_CAL)):
    t0_, r, v, m0_ = loi(F, brentq(lambda a: fpa(*loi(F, a, 0.)[1:3]) + .20, math.pi - .45, math.pi - .1, xtol=1e-6), 0.)

    def loi_miss(x):                         # flight-path angle at cutoff, and an orbit plane that contains the landing site
        t, r, v, m = loi(F, *x)
        return fpa(r, v) + .20, unit(np.cross(r, v)) @ SITE * 10
    a0, yaw = fsolve(loi_miss, (math.pi - .3, .1), xtol=1e-7)
    t, r, v, m = loi(F, a0, yaw)
    turn = math.degrees(math.acos(unit(np.cross(r, v)) @ unit(np.cross(z[:3], z[3:]))))
    info(f"burn kept in the arrival plane: {t0_:.1f} s, velocity change {SPS_I * G0 * math.log(MI / m0_) / FT:.0f} ft/s. The landing-site plane needs a {turn:.2f} deg turn")
    ap, pe = orbit(r, v)
    info(f"{lab}: {F / 1e3:.1f} kN, burn {t:.1f} s, cutoff altitude {(nrm(r) - RM) / NM:.1f} n mi (published 60.1), orbit {ap:.1f} by {pe:.1f} n mi (published 169.7 by 60.0)")
    if F == SPS_F:
        case("APO-V4a", "insertion burn time, nominal thrust", t, TBL, .02, "s")
        case("APO-V4b", "propellant used, nominal thrust", (MI - m) / LB, (MI - MF) / LB, .02, "lb")
        case("APO-V4c", "velocity change", SPS_I * G0 * math.log(MI / m) / FT, 2917.5, .01, "ft/s")
        case("APO-V4d", "orbit high point", ap, 169.7, .05, "n mi")
        case("APO-V4e", "orbit low point", pe, 60.0, .05, "n mi")
info(f"FIT: service engine thrust {F_CAL / LBF:.0f} lbf from propellant used over burn time at this burn. It is tested on the return burn in section 7.")

# ================================================================ 5 powered descent
head("5  Powered descent (GNC-M10, PRP-M9)")
RATED = 46706.
DPS_F, DPS_I = .927 * RATED, 303.
M_PDI, M_TD = 33401.6 * LB, 16153.2 * LB
A1 = .57 * RATED / 8700.
A1V = np.array([A1 * math.cos(60 * DEG) - GMM / RM ** 2, -A1 * math.sin(60 * DEG)])
JZ, TAIL = -.005, 60.
j_ = np.array([0., JZ])
R1T, V1T = np.array([2200., -7500.]), np.array([-44., 129.])
BRK = dict(r=R1T + V1T * TAIL + A1V * TAIL ** 2 / 2 + j_ * TAIL ** 3 / 6, v=V1T + A1V * TAIL + j_ * TAIL ** 2 / 2, a=A1V + j_ * TAIL, jz=JZ)
APP = dict(r=np.array([30., -11.]), v=np.array([-1., 0.]), a=np.array([.08, -.156]), jz=.0036)
# crew's final phase from the altitude and speed calls on the voice tape: seconds after 400 ft, altitude ft, forward speed ft/s
CREW = np.array([[0, 400, 58], [17, 350, 55], [37, 300, 47], [69, 200, 30], [76, 160, 24], [90, 100, 9], [102, 75, 6], [113, 60, 4],
                 [122, 40, 3], [128, 30, 2], [144.7, 5, 0]], float)


def descend(R0, crew):
    ve, h = DPS_I * G0, .1
    a = -R0 / RM
    r = (RM + 48814 * FT) * np.array([math.cos(a), math.sin(a)])
    up = unit(r)
    v = 5560 * FT * np.array([-up[1], up[0]]) - 4 * FT * up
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
        if ph != 66 and k % 20 == 0:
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
        if ph == 66 and k % 5 == 0:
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
        c, lim = max(-1., min(1., u @ uc)), 1 * DEG
        u = math.cos(lim) * u + math.sin(lim) * unit(uc - c * u) if math.acos(c) > lim else uc
        F += max(-4e3, min(4e3, Fc - F))
        md = F / ve
        a1 = F / m * u - GMM * r / rm ** 3
        r2 = r + h / 2 * v
        a2 = F / (m - md * h / 2) * u - GMM * r2 / nrm(r2) ** 3
        r, v, m, t, k = r + h * v + h * h / 2 * a2, v + h * a2, m - md * h, t + h, k + 1
    return E


R0 = brentq(lambda x: (lambda e: e["high"][0] - e["throttle"][0])(descend(x, False)) - 121., 478e3, 500e3, xtol=300.)
info(f"FIT: ignition {R0 / 1e3:.0f} km short of the site, so that throttle-down comes 121 s before the approach phase as flown")
LOAD, DOI_USE = 18184., 33683.5 - 33401.6
for crew in (False, True):
    E = descend(R0, crew)
    left = LOAD - DOI_USE - (M_PDI - E["touch"][2]) / LB
    lab = "crew's final phase" if crew else "automatic landing"
    info(f"{lab}: approach phase at {E['high'][0]:.0f} s, manual phase at {E['manual'][0]:.0f} s, touchdown at {E['touch'][0]:.1f} s, "
         f"{E['touch'][1]:+.0f} m downrange, {E['touch'][3] / FT:.1f} ft/s, propellant left {left:.0f} lb")
    if not crew:
        auto = E
        info(f"512 ft reached at {E['low'][0]:.0f} s, flight plan 606 s")
        case("APO-V5a", "start of the approach phase", E["high"][0], 507.0, .02, "s")
        case("APO-V5b", "touchdown time, automatic, against the flight plan", E["touch"][0], 714.0, .02, "s")
        continue
    case("APO-V5c", "time at 400 ft", E["manual"][0], 610.0, .02, "s")
    case("APO-V5d", "touchdown time", E["touch"][0], 754.7, .02, "s")
    case("APO-V5e", "mass at touchdown", E["touch"][2] / LB, M_TD / LB, .02, "lb")
    case("APO-V5f", "descent propellant left, tolerance 2% of the load", left, 770., .02 * LOAD, "lb", rel=False)
    info(f"the crew's extra {E['touch'][0] - auto['touch'][0]:.0f} s cost {(auto['touch'][2] - E['touch'][2]) / LB:.0f} lb; use near touchdown "
         f"{E['touch'][2] * GMM / RM ** 2 / DPS_I / G0 / LB:.1f} lb/s, so {left:.0f} lb is {left / (E['touch'][2] * GMM / RM ** 2 / DPS_I / G0 / LB):.0f} s of hover")

# ================================================================ 6 lunar module ascent
head("6  Ascent from the Moon (GNC-M9, PRP-M2)")
APS_F, APS_I, MLO = 3500 * LBF, 310., 10776.6 * LB
RV = 10.
y0 = np.concatenate([[RM, 0, 0], [0, -WM * RM, 0]])


def lm(x):
    s = lambda t, r, v: np.array([1., 0, 0]) if t < RV else unit(np.array([x[0] - x[1] * (t - RV) / 100, 1., 0]))
    return burn(y0, MLO, APS_F, APS_I, s, gM, lambda r, v: math.sqrt(v @ v) - math.hypot(5535.6, 32) * FT, 600.)


def lm_miss(x):
    t, r, v, m = lm(x)
    return (nrm(r) - RM - 60000 * FT) / 1e3, v @ unit(r) - 32 * FT


x = fsolve(lm_miss, (.6, .2), xtol=1e-6)
t, r, v, m = lm(x)
info(f"FIT: tangent law {x[0]:.3f} - {x[1]:.3f} t/100 s, to insertion altitude and climb rate")
case("APO-V6a", "ascent burn time", t, 434.9, .02, "s")
case("APO-V6b", "mass at insertion", m / LB, 5928.6, .02, "lb")
ap, pe = orbit(r, v)
case("APO-V6c", "orbit high point", ap, 48.0, .05, "n mi")
case("APO-V6d", "orbit low point", pe, 9.4, .05, "n mi")
info(f"propellant used {(MLO - m) / LB:.0f} lb, published mass change {10776.6 - 5928.6:.0f} lb")

# ================================================================ 7 transearth injection and coast
head("7  Transearth injection and coast (ORB-M10, ORB-M4)")
tt = G(135, 23, 42.28)
yt = rel_(tt, lunar_state(tt, 52.4 * NM, .16, 164.02, 5376.0 * FT, -.03, -62.77))
MT = 36965.7 * LB
te = G(135, 26, 13.69)
ye = lunar_state(te, 58.1 * NM, .50, 154.02, 8589.0 * FT, 5.13, -62.60)
ze = rel_(te, ye)
NE = unit(np.cross(ze[:3], ze[3:]))
info(f"angle between the published orbit planes at ignition and cutoff {math.degrees(math.acos(NE @ unit(np.cross(yt[:3], yt[3:])))):.2f} deg")


def tei(F, a, yaw):
    return burn(yt, MT, F, SPS_I, inplane(yt, a, 0., yaw), gM, lambda r, v: nrm(v) - 8589.0 * FT, 300.)


for lab, F in (("nominal thrust", SPS_F), ("thrust fitted at lunar orbit insertion", F_CAL)):
    def tei_miss(x):
        t, r, v, m = tei(F, *x)
        return fpa(r, v) - 5.13, unit(v) @ NE * 10
    a0, yaw = fsolve(tei_miss, (.1, 0.), xtol=1e-7)
    t, r, v, m = tei(F, a0, yaw)
    info(f"{lab}: burn {t:.1f} s, cutoff altitude {(nrm(r) - RM) / NM:.1f} n mi (published 58.1), mass {m / LB:.0f} lb")
case("APO-V7a", "return burn time, thrust fitted at the insertion burn", t, 151.41, .02, "s")
case("APO-V7b", "mass after the return burn", m / LB, 26792.7, .02, "lb")
case("APO-V7c", "velocity change", SPS_I * G0 * math.log(MT / m) / FT, 3279.0, .01, "ft/s")
RI = lambda y: nrm(y[:3]) - RE * (1 - FE * (POLE @ y[:3] / nrm(y[:3])) ** 2) - 121920.
EIE = event(lambda t, y: RI(y), -1)
s = prop(ye, te, te + 80 * 3600, event(lambda t, y: y[:3] @ y[3:], 1))
info(f"coasting from the published cutoff state with no correction: closest approach to Earth {(RI(s.y[:, -1]) + 121920) / 1e3:.0f} km at {hms(s.t[-1])}")
s = prop(lunar_state(te, 58.1 * NM, .50, 154.02, 8589.0 * FT, 5.13, -62.60, "Moon"), te, te + 80 * 3600, event(lambda t, y: y[:3] @ y[3:], 1))
info(f"the same with the heading read from the Moon's axis instead: {(RI(s.y[:, -1]) + 121920) / 1e3:.0f} km")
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
info(f"FIT: a {abs(d) / FT:.1f} ft/s horizontal correction at 150:29:57 gives the flown entry angle of -6.48 deg; the flight's correction was 4.8 ft/s")
TEI_T = G(195, 3, 5.7)
case("APO-V7d", "coast time to entry interface", t - te, TEI_T - te, .02, "s")
case("APO-V7e", "speed at entry interface, inertial", nrm(vb) / FT, 36194.4, .01, "ft/s")
lon = math.degrees(math.atan2(rb[1], rb[0]))
e = np.array([-math.sin(lon * DEG), math.cos(lon * DEG), 0])
info(f"entry interface at {hms(t)}, latitude {math.asin(rb[2] / nrm(rb)) / DEG:.2f}, longitude {lon:.2f}, heading "
     f"{math.degrees(math.atan2(vb @ e, vb @ np.cross(unit(rb), e))):.2f}; published 195:03:05.7, -3.19, 171.96, 50.18")

# ================================================================ 8 entry
head("8  Entry (AER-M1, AER-M11)")
M_CM, S_CM, CD_CM, LD_CM = 12095.5 * LB, math.pi * 1.956 ** 2, 1.25, .30


def entry(phi, r, v, dt=.2, cd=CD_CM, ld=LD_CM):
    """bank 0 until 1 g and descent slower than 213 m/s, then constant bank phi with sign reversals every 60 s"""
    sw, t, rng, gm, Vg, r0, armed = None, 0., 0., 0., 0., r.copy(), False
    st = {}

    def acc(r, v, b):
        w = v - WE * np.cross(Z3, r)
        V = nrm(w)
        z = alt_e(r)
        D = .5 * air(z)[1] * V * V * S_CM * cd / M_CM
        uw = w / V
        n = unit(r - (r @ uw) * uw)
        L = D * ld * (math.cos(b) * n + math.sin(b) * np.cross(uw, n))
        return L - D * uw - GME * r / nrm(r) ** 3 + j2acc(r, Z3), z, V, D * math.hypot(1, ld) / G0, w @ unit(r)
    b = 0.
    while t < 1500:
        a1, z, V, g, hd = acc(r, v, b)
        if g > gm:
            gm, st["peak"] = g, (t, z, V)
        armed = armed or g > 1
        if sw is None and armed and hd > -213.4:
            sw = t
        b = 0. if sw is None else phi * (1 if int((t - sw) / 60) % 2 == 0 else -1)
        if z < 7315:
            break
        a2 = acc(r + dt / 2 * v, v + dt / 2 * a1, b)[0]
        a3 = acc(r + dt / 2 * v + dt * dt / 4 * a1, v + dt / 2 * a2, b)[0]
        a4 = acc(r + dt * v + dt * dt / 2 * a2, v + dt * a3, b)[0]
        r, v, t = r + dt * v + dt * dt / 6 * (a1 + a2 + a3), v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4), t + dt
    c, s_ = math.cos(-WE * t), math.sin(-WE * t)
    q = np.array([c * r[0] - s_ * r[1], s_ * r[0] + c * r[1], r[2]])
    return RE * math.acos(max(-1, min(1, unit(q) @ unit(r0)))), gm, t, st


r = geodetic(121920., -3.19, 171.96)
v = place(r, 36194.4 * FT, -6.48, 50.18, Z3)
phi = brentq(lambda p: entry(p, r, v, .25)[0] - 1497 * NM, 40 * DEG, 85 * DEG, xtol=2e-3)
rg, gm, t, st = entry(phi, r, v, .25)
info(f"FIT: bank angle after the first peak {phi / DEG:.1f} deg, to the flown range of 1,497 n mi ({rg / NM:.0f} n mi at drogue altitude)")
case("APO-V8a", "peak deceleration", gm, 6.56, .10, "g")
info(f"peak at {st['peak'][0]:.0f} s, {st['peak'][1] / 1e3:.1f} km, {st['peak'][2]:.0f} m/s")
case("APO-V8b", "entry interface to drogue altitude", t, 541., .02, "s")
for lab, k in (("drag coefficient 1.15", dict(cd=1.15)), ("drag coefficient 1.35", dict(cd=1.35)), ("lift-to-drag 0.27", dict(ld=.27)), ("lift-to-drag 0.33", dict(ld=.33))):
    info(f"{lab}: peak {entry(phi, r, v, .5, **k)[1]:.2f} g")
y0 = np.concatenate([rb, vb])
info(f"entry from this script's own return trajectory instead: peak {entry(phi, rb, vb, .5)[1]:.2f} g")

head("Summary")
print(f"{sum(ok for _, ok in R)} of {len(R)} cases pass. Misses: {', '.join(c for c, ok in R if not ok) or 'none'}")
