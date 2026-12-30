"""Checks for document 04, aerodynamics, atmospheres and entry.

This script is evidence for the design. It is not game code and nothing in the game should
import it. It reproduces the worked numbers in 04-aerodynamics-atmospheres-entry.md and runs
every validation case that the document marks "checked". For each case it prints the
identifier, computed value, reference value, error, and PASS or MISS against the tolerance.
PASS(prov) is a pass against a reference value that has not been confirmed from an opened source.
FIT marks a case whose input or tolerance was chosen after seeing the answer. It never counts as a pass.
Bank angles for Apollo 11, Artemis I and MSL are solved so that the flown range comes out, so the
range is an input there and not a test.

Run: python check_04_aero.py   (standard library and numpy only, under 90 s)
With the record of solar and magnetic activity since 1932 [63] as an argument it also estimates AER-V32.
"""
import csv
import math
import os
import sys
import time
from bisect import bisect_right
from datetime import date, datetime, timedelta

T_START = time.time()
ROWS = []
EARTH_EQ = 6378137.0
SEAT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "oracles", "seat")   # tables the game reads
SIG = 5.670374419e-8
KB = 1.380649e-23
NA = 6.02214076e23
RU = 8.314462618
GN = 9.80665
RAD = math.radians


def case(cid, what, comp, pub, tol, unit="", note="", kind="sourced"):
    """kind: analytic (exact or converged reference), sourced (opened source), prov (unconfirmed reference), fit"""
    err = comp / pub - 1.0
    ok = abs(err) <= tol
    res = "FIT" if kind == "fit" else "MISS" if not ok else "PASS(prov)" if kind == "prov" else "PASS"
    ROWS.append((cid, res, kind))
    print("%-8s %-58s %12.5g %12.5g %-7s %+8.2f%%  tol %5.3g%%  %s %s"
          % (cid, what, comp, pub, unit, 100 * err, 100 * tol, res, note))


def info(what, *vals):
    print("   info  %-55s %s" % (what, "  ".join(str(v) for v in vals)))


def head(t):
    print("\n== %s  [%.1f s]" % (t, time.time() - T_START))


# ----------------------------------------------------------------------------------------
# AER-M1  Earth, 0 to 86 km: US Standard Atmosphere 1976 (uses that standard's own constants)
# ----------------------------------------------------------------------------------------
U_R0, U_RS, U_M0 = 6356766.0, 8314.32, 28.9644
U_HB = [0, 11e3, 20e3, 32e3, 47e3, 51e3, 71e3, 84852.0]
U_LB = [-6.5e-3, 0.0, 1e-3, 2.8e-3, 0.0, -2.8e-3, -2e-3]
U_TB, U_PB = [288.15], [101325.0]
for _i in range(7):
    _T = U_TB[_i] + U_LB[_i] * (U_HB[_i + 1] - U_HB[_i])
    U_TB.append(_T)
    if U_LB[_i] == 0:
        U_PB.append(U_PB[_i] * math.exp(-GN * U_M0 * (U_HB[_i + 1] - U_HB[_i]) / U_RS / U_TB[_i]))
    else:
        U_PB.append(U_PB[_i] * (U_TB[_i] / _T) ** (GN * U_M0 / U_RS / U_LB[_i]))


def ussa76(z):
    h = U_R0 * z / (U_R0 + z)
    i = 0
    while i < 6 and h >= U_HB[i + 1]:
        i += 1
    T = U_TB[i] + U_LB[i] * (h - U_HB[i])
    if U_LB[i] == 0:
        p = U_PB[i] * math.exp(-GN * U_M0 * (h - U_HB[i]) / U_RS / U_TB[i])
    else:
        p = U_PB[i] * (U_TB[i] / T) ** (GN * U_M0 / U_RS / U_LB[i])
    return T, p, p * U_M0 / U_RS / T


# AER-M2  86 to 120 km: log-linear table from the same standard. Above 120 km: Bates-Walker.
U_Z = [86e3, 90e3, 95e3, 100e3, 105e3, 110e3, 115e3, 120e3]
U_RHO = [6.958e-6, 3.416e-6, 1.393e-6, 5.604e-7, 2.325e-7, 9.708e-8, 4.289e-8, 2.222e-8]
U_T = [186.87, 186.87, 188.42, 195.08, 208.84, 240.0, 300.0, 360.0]
# species: number density at 120 km (1/m3), molar mass, thermal diffusion factor
N120 = (("N2", 3.726e17, 28.0134, 0.0), ("O", 9.275e16, 15.9994, 0.0), ("O2", 4.395e16, 31.9988, 0.0),
        ("Ar", 1.366e15, 39.948, 0.0), ("He", 3.888e13, 4.0026, -0.40))
S_B = 1.875e-5  # 1/m


def bates(z, Tinf, T120=360.0):
    r120 = U_R0 + 120e3
    xi = (z - 120e3) * r120 / (U_R0 + z)
    T = Tinf - (Tinf - T120) * math.exp(-S_B * xi)
    g = GN * (U_R0 / r120) ** 2
    rho = n = 0.0
    for _, n0, M, al in N120:
        gam = M * 1e-3 * g / (S_B * RU * Tinf)
        ni = n0 * (T120 / T) ** (1 + al + gam) * math.exp(-S_B * gam * xi)
        n += ni
        rho += ni * M * 1e-3 / NA
    if z > 300e3:  # hydrogen, Jacchia's 500 km fit, isothermal
        lt = math.log10(Tinf)
        n5 = 1e6 * 10 ** (73.13 - 39.40 * lt + 5.5 * lt * lt)
        gh = lambda x: U_R0 * x / (U_R0 + x)
        nh = n5 * math.exp(-(gh(z) - gh(500e3)) * 1.00797e-3 * GN / (RU * Tinf))
        n += nh
        rho += nh * 1.00797e-3 / NA
    return T, rho, n


def t_exo(F, Fa, Kp, lat, dec, lst):
    """Jacchia exospheric temperature. F, Fa in sfu, angles in rad, lst = hour angle of the Sun."""
    Tc = 379.0 + 3.24 * Fa + 1.3 * (F - Fa)
    eta, th = abs(lat - dec) / 2, abs(lat + dec) / 2
    tau = lst - RAD(37) + RAD(6) * math.sin(lst + RAD(43))
    tau = math.atan2(math.sin(tau), math.cos(tau))
    a, b = math.sin(th) ** 2.2, math.cos(eta) ** 2.2
    Tl = Tc * (1 + 0.3 * (a + (b - a) * abs(math.cos(tau / 2)) ** 3))
    return Tl + 28.0 * Kp + 0.03 * math.exp(Kp)


def earth(z, f=1.0, Tinf=1000.0):
    """density, sound speed, temperature"""
    if z < 86e3:
        T, p, r = ussa76(max(z, 0.0))
    elif z < 120e3:
        i = min(bisect_right(U_Z, z) - 1, 6)
        w = (z - U_Z[i]) / (U_Z[i + 1] - U_Z[i])
        r = U_RHO[i] * (U_RHO[i + 1] / U_RHO[i]) ** w
        T = U_T[i] + w * (U_T[i + 1] - U_T[i])
    else:
        T, r, _ = bates(z, Tinf)
    return r * f, math.sqrt(1.4 * 287.053 * T), T


# ----------------------------------------------------------------------------------------
# AER-M3  Any other body: temperature and molar-mass nodes integrated hydrostatically
# ----------------------------------------------------------------------------------------
def g_eff(mu, r, sl=0.0, J2=0.0, a=1.0, w=0.0):
    """Gravity felt by air that turns with the planet, at radius r and sine of latitude sl (radial part)."""
    return mu / (r * r) * (1 - 1.5 * J2 * (a / r) ** 2 * (3 * sl * sl - 1)) - w * w * r * (1 - sl * sl)


class TableAtm:
    def __init__(self, zkm, T, M, p0, mu, re, g=1.4, dz=250.0, Z0=1.0, Zh=1e9, z0=0.0, sl=0.0, J2=0.0, a=1.0, w=0.0):
        z = [a * 1e3 for a in zkm]
        M = list(M) if isinstance(M, (list, tuple)) else [M] * len(z)
        self.dz, self.zb, self.g = dz, z[0], g
        self.n = int(round((z[-1] - z[0]) / dz)) + 1

        def lin(x, Y):
            i = min(max(bisect_right(z, x) - 1, 0), len(z) - 2)
            return Y[i] + (Y[i + 1] - Y[i]) * (x - z[i]) / (z[i + 1] - z[i])

        zz = [z[0] + i * dz for i in range(self.n)]
        self.T = [lin(x, T) for x in zz]
        self.M = [lin(x, M) * 1e-3 for x in zz]
        Zc = [1 - (1 - Z0) * math.exp(-x / Zh) for x in zz]
        ih = [self.M[i] * g_eff(mu, re + zz[i], sl, J2, a, w) / (RU * self.T[i] * Zc[i]) for i in range(self.n)]
        lp = [0.0]
        for i in range(1, self.n):
            lp.append(lp[-1] - 0.5 * (ih[i] + ih[i - 1]) * dz)
        i0 = int(round((z0 - z[0]) / dz))
        c = math.log(p0) - lp[i0]
        self.lp = [a + c for a in lp]
        self.lr = [self.lp[i] + math.log(self.M[i] / (RU * self.T[i] * Zc[i])) for i in range(self.n)]

    def __call__(self, z, f=1.0):
        x = max((z - self.zb) / self.dz, 0.0)
        i = min(int(x), self.n - 2)
        w = x - i
        wt = min(w, 1.0)
        T = self.T[i] + wt * (self.T[i + 1] - self.T[i])
        return (f * math.exp(self.lr[i] + w * (self.lr[i + 1] - self.lr[i])),
                math.sqrt(self.g * RU * T / self.M[i]), T)

    def p(self, z):
        x = (z - self.zb) / self.dz
        i = min(int(x), self.n - 2)
        return math.exp(self.lp[i] + (x - i) * (self.lp[i + 1] - self.lp[i]))


VENUS = TableAtm([0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 120, 150],
                 [735.3, 658.2, 580.7, 496.9, 417.6, 350.5, 262.8, 229.8, 197.1, 169.4, 175.4, 170, 170],
                 43.45, 92.1e5, 3.24858592e14, 6051.8e3, g=1.2)
TITAN = TableAtm([0, 5, 10, 20, 30, 44, 55, 60, 70, 80, 100, 120, 150, 200, 250, 300, 400, 490, 600, 800, 1300],
                 [93.65, 88.5, 84, 76.5, 72.2, 70.43, 72, 76, 100, 122, 146, 158, 170, 178, 186, 182, 165, 152, 165, 170, 170],
                 [27.25, 27.35, 27.5, 27.75] + [27.84] * 17, 146700.0, 8.97813710e12, 2574.76e3, Z0=0.966, Zh=15e3)
MARS_Z = [-8, 0, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 150]
MARS_T = [234, 214, 210, 205, 188.3, 175, 162.4, 152.2, 144.2, 139.5, 139, 139, 139, 139, 136, 190]
MARS_DUST = [0, 0, 8, 14, 24, 30, 30, 26, 20, 14, 8, 4, 0, 0, 0, 0]  # K added at full global storm (tuned)
MU_MARS, RE_MARS, F_MARS, J2_MARS, W_MARS = 4.282837362e13, 3396190.0, 1 / 169.89, 1.96045e-3, 7.088218e-5


def mars_p0(Ls):
    """Areoid pressure (Pa) from the Viking 1 annual cycle moved from -3.63 km to 0 km."""
    tab = [765, 795, 790, 740, 690, 690, 755, 850, 900, 880, 830, 785, 765]  # Pa at Ls 0, 30, .. 360
    x = (Ls % 360) / 30
    i = int(x)
    return (tab[i] + (x - i) * (tab[i + 1] - tab[i])) * math.exp(-3627.0 / 11050.0)


def mars_atm(Ls, storm=0.0, warm=0.0, lat=0.0):
    sl = math.sin(RAD(lat))
    return TableAtm(MARS_Z, [t + storm * d + warm for t, d in zip(MARS_T, MARS_DUST)], 43.49, mars_p0(Ls),
                    MU_MARS, RE_MARS * (1 - F_MARS * sl * sl), g=1.33, z0=0.0, sl=sl, J2=J2_MARS, a=RE_MARS, w=W_MARS)


class GiantAtm:
    """Hydrogen-helium atmosphere given as temperature against pressure (bar), integrated in ln p from the 1 bar level."""
    def __init__(self, anchors, M, mu, a, b, J2, w, lat=0.0, g=1.4, step=0.05):
        sl = math.sin(RAD(lat))
        self.r1 = a * b / math.sqrt((a * sl) ** 2 + (b * math.cos(RAD(lat))) ** 2)
        self.g, self.Mk = g, M * 1e-3
        X, Y = [math.log(p) for p, _ in anchors], [T for _, T in anchors]  # pressure falling
        T1 = Y[0]

        def temp(x):
            if x >= 0:
                return T1 * math.exp(0.30 * x)
            for i in range(len(X) - 1):
                if x >= X[i + 1]:
                    return Y[i] + (Y[i + 1] - Y[i]) * (x - X[i]) / (X[i + 1] - X[i])
            return Y[-1]
        Z, L, TT = [0.0], [0.0], [T1]
        H = lambda x, z: RU * temp(x) / (self.Mk * g_eff(mu, self.r1 + z, sl, J2, a, w))
        x = z = 0.0
        while x > math.log(1e-10):  # upward, midpoint rule
            z1 = z + 0.5 * step * H(x, z)
            z += step * H(x - 0.5 * step, z1)
            x -= step
            Z.append(z), L.append(x), TT.append(temp(x))
        x = z = 0.0
        while x < math.log(100.0):
            z1 = z - 0.5 * step * H(x, z)
            z -= step * H(x + 0.5 * step, z1)
            x += step
            Z.insert(0, z), L.insert(0, x), TT.insert(0, temp(x))
        self.Z, self.L, self.T = Z, L, TT

    def __call__(self, z, f=1.0):
        i = min(max(bisect_right(self.Z, z) - 1, 0), len(self.Z) - 2)
        u = (z - self.Z[i]) / (self.Z[i + 1] - self.Z[i])
        T = self.T[i] + min(max(u, 0.0), 1.0) * (self.T[i + 1] - self.T[i])
        p = 1e5 * math.exp(self.L[i] + u * (self.L[i + 1] - self.L[i]))
        return f * p * self.Mk / (RU * T), math.sqrt(self.g * RU * T / self.Mk), T


# pressure (bar), temperature (K). Below 10 mbar the Jupiter values are those measured on the Galileo probe's own entry.
JUP_T = [(1, 166), (.14, 110), (7.51e-2, 112.4), (2.57e-2, 136.9), (1.05e-2, 160.1), (3.02e-3, 153.6), (8.9e-4, 168.9),
         (1.23e-4, 160.4), (1.6e-5, 163.2), (2.13e-6, 195.9), (4.35e-7, 210.8), (1.45e-7, 381.9), (7.21e-8, 527.8), (1e-9, 900)]
JUP = dict(M=2.35, mu=1.266865319e17, a=71492e3, b=66854e3, J2=14736e-6, w=2 * math.pi / (0.41354 * 86400))
SAT = dict(mu=3.793120623e16, a=60268e3, b=54364e3, J2=16298e-6, w=2 * math.pi / (0.44401 * 86400))


def gamma_h2he(T, xhe):
    """Ratio of specific heats of normal hydrogen (3 parts ortho to 1 para, fixed) with helium, rotation included."""
    def cv_rot(js, gs):
        th = 85.3
        w = [g * (2 * j + 1) * math.exp(-j * (j + 1) * th / T) for j, g in zip(js, gs)]
        e = [j * (j + 1) * th / T for j in js]
        z = sum(w)
        m = sum(a * b for a, b in zip(w, e)) / z
        return sum(a * b * b for a, b in zip(w, e)) / z - m * m
    rot = 0.75 * cv_rot(range(1, 20, 2), [1] * 10) + 0.25 * cv_rot(range(0, 20, 2), [1] * 10)
    cv = 1.5 + (1 - xhe) * rot
    return (cv + 1) / cv


# ----------------------------------------------------------------------------------------
# AER-M14  Stagnation heating: Sutton-Graves convective, Sutton-Hartung radiative table (Earth)
# ----------------------------------------------------------------------------------------
KSG_EARTH, KSG_MARS = 1.7415e-4, 1.9027e-4
SH_R = (0.23, 0.5, 1.0, 2.3, 5.0)
# density kg/m3 : { velocity km/s : MW/m2 at the five nose radii }, NASA TM 102652
SH = {
    1.8410e-2: {9: (12.83, 23.89, 40.93, 73.86, 118.4), 9.5: (25.78, 45.17, 73.76, 125.9, 191.1), 10: (63.05, 101.1, 150.8, 232.5, 320.1), 11: (246.8, 346.0, 455.0, 596.2, 701.3), 12: (542.1, 717.1, 892.3, 1077, 1215)},
    7.2579e-3: {9: (2.711, 5.032, 8.889, 17.49, 31.51), 9.5: (6.640, 11.15, 18.24, 33.12, 55.72), 10: (19.63, 30.10, 44.92, 72.13, 108.2), 11: (84.80, 118.8, 160.4, 223.2, 288.7), 12: (195.1, 261.1, 336.1, 436.8, 526.4), 14: (524.2, 666.6, 820.9, 1001, 1189)},
    2.9948e-3: {9: (.6467, 1.153, 2.008, 4.008, 7.657), 9.5: (2.002, 3.212, 5.012, 8.851, 15.28), 10: (7.026, 10.18, 14.46, 22.66, 34.71), 11: (31.35, 42.01, 55.57, 78.49, 105.6), 12: (72.86, 94.29, 120.8, 161.8, 204.7), 14: (204.4, 251.8, 309.0, 410.5, 494.5)},
    1.3167e-3: {9: (.1741, .3077, .5193, 1.012, 1.936), 9.5: (.6803, 1.084, 1.644, 2.758, 4.588), 10: (2.674, 3.882, 5.377, 8.017, 11.85), 11: (12.39, 16.50, 21.19, 28.97, 39.05), 12: (29.58, 37.45, 46.39, 60.98, 78.56), 14: (86.03, 102.5, 127.8, 161.7, 199.2), 16: (172.6, 196.0, 240.0, 295.3, 352.2)},
    6.3137e-4: {9: (.05316, .09716, .1632, .3062, .5744), 9.5: (.2582, .4147, .6268, 1.029, 1.651), 10: (1.064, 1.598, 2.239, 3.293, 4.707), 11: (5.090, 7.006, 9.059, 12.15, 15.98), 12: (12.50, 16.35, 20.24, 25.92, 32.70), 14: (38.39, 46.69, 54.47, 69.61, 85.32), 16: (80.04, 92.17, 108.3, 129.1, 154.1), 18: (137.0, 150.9, 164.6, 200.0, 234.4)},
    3.0592e-4: {9: (.01518, .02926, .05156, .09884, .1822), 9.5: (.09802, .1618, .2470, .4021, .6324), 10: (.4020, .6277, .9077, 1.360, 1.940), 11: (1.974, 2.860, 3.822, 5.196, 6.784), 12: (4.996, 6.872, 8.765, 11.30, 14.11), 14: (16.07, 20.65, 24.72, 29.69, 37.20), 16: (34.78, 42.58, 48.54, 55.10, 68.10), 18: (60.87, 72.03, 79.27, 91.70, 100.5)},
    1.4713e-4: {9: (.004083, .008107, .01484, .03010, .05611), 9.5: (.03567, .06070, .09651, .1612, .2503), 10: (.1442, .2347, .3497, .5428, .7805), 11: (.6968, 1.074, 1.511, 2.148, 2.845), 12: (1.800, 2.672, 3.585, 4.810, 6.056), 14: (6.020, 8.454, 10.65, 13.23, 15.60), 16: (13.35, 18.14, 21.81, 25.59, 30.50), 18: (23.43, 31.45, 36.67, 41.25, 47.60)},
    6.6593e-5: {9: (.001004, .002016, .003759, .007889, .01550), 9.5: (.01076, .01891, .03176, .05744, .09484), 10: (.04497, .07685, .1207, .1965, .2939), 11: (.2109, .3463, .5131, .7794, 1.082), 12: (.5414, .8674, 1.252, 1.804, 2.382), 14: (1.847, 2.867, 3.947, 5.270, 6.465), 16: (4.146, 6.342, 8.453, 10.66, 12.39), 18: (7.169, 11.07, 14.59, 17.73, 20.48)},
    2.5239e-5: {9: (1.833e-4, 3.698e-4, 6.922e-4, 1.476e-3, 2.983e-3), 9.5: (2.193e-3, 4.055e-3, 6.975e-3, 1.317e-2, 2.356e-2), 10: (9.373e-3, 1.667e-2, 2.793e-2, 5.058e-2, 8.350e-2), 11: (4.585e-2, 7.863e-2, .1250, .2068, .3096), 12: (.1168, .1951, .3027, .4817, .6938), 14: (.3873, .6393, .9707, 1.478, 2.009), 16: (.8626, 1.419, 2.120, 3.245, 4.141), 18: (1.529, 2.558, 3.773, 5.593, 6.986)},
    9.6940e-6: {9: (3.748e-5, 7.665e-5, 1.455e-4, 3.138e-4, 6.390e-4), 9.5: (4.653e-4, 8.583e-4, 1.497e-3, 2.927e-3, 5.296e-3), 10: (1.929e-3, 3.406e-3, 5.746e-3, 1.090e-2, 1.945e-2), 11: (9.155e-3, 1.611e-2, 2.704e-2, 4.958e-2, 8.296e-2), 12: (2.462e-2, 4.281e-2, 7.001e-2, .1230, .1943), 14: (8.757e-2, .1464, .2310, .3682, .5810), 16: (.2049, .3306, .5035, .8223, 1.214), 18: (.3536, .5850, .8757, 1.434, 2.096)}}
SH_D = sorted(SH)
SH_LD = [math.log(d) for d in SH_D]
SH_LR = [math.log(r) for r in SH_R]


def _lin(x, X, Y):
    i = min(max(bisect_right(X, x) - 1, 0), len(X) - 2)
    return Y[i] + (Y[i + 1] - Y[i]) * (x - X[i]) / (X[i + 1] - X[i])


SH_LOG = {d: (sorted(SH[d]), [[math.log(q) for q in SH[d][v]] for v in sorted(SH[d])]) for d in SH_D}


def q_rad_earth(rho, V, Rn):
    """W/m2. Log-linear in density, velocity and radius. Zero below 7.5 km/s."""
    v = V / 1e3
    if v < 7.5 or rho < 1e-8:
        return 0.0
    lr = math.log(min(max(Rn, 0.05), 10.0))
    ld = math.log(min(rho, SH_D[-1]))
    i = min(max(bisect_right(SH_LD, ld) - 1, 0), len(SH_LD) - 2)
    val = []
    for j in (i, i + 1):
        vs, rows = SH_LOG[SH_D[j]]
        k = min(max(bisect_right(vs, v) - 1, 0), len(vs) - 2)
        a, b = _lin(lr, SH_LR, rows[k]), _lin(lr, SH_LR, rows[k + 1])
        val.append(a + (b - a) * (v - vs[k]) / (vs[k + 1] - vs[k]))
    return 1e6 * math.exp(val[0] + (val[1] - val[0]) * (ld - SH_LD[i]) / (SH_LD[i + 1] - SH_LD[i]))


TS_V = [9000, 9250, 9500, 9750, 10000, 10250, 10500, 10750, 11000, 11500, 12000, 12500, 13000, 13500, 14000, 14500, 15000, 15500, 16000]
TS_F = [1.5, 4.3, 9.7, 19.5, 35, 55, 81, 115, 151, 238, 359, 495, 660, 850, 1065, 1313, 1550, 1780, 2040]


def q_ts_earth(rho, V, R):
    a = 1.072e6 * V ** -1.88 * rho ** -0.325
    a = min(a, 1.0 if R <= 1 else 0.6 if R < 2 else 0.5)
    return 1e4 * 4.736e4 * R ** a * rho ** 1.22 * _lin(V, TS_V, TS_F)


def r_eff(Rn, Rb):
    """Effective nose radius of a shallow spherical cap: straight line between the flat disk
    (gradient 0.30 of a hemisphere of the same base radius) and the sonic-corner cap."""
    k = Rb / Rn
    return Rn if k >= 0.71 else Rb / (0.30 + (0.71 - 0.30) / 0.71 * k)


# ----------------------------------------------------------------------------------------
# AER-M8, M9  Panel aerodynamics: modified Newtonian, free-molecular, bridging
# ----------------------------------------------------------------------------------------
def cp_max(M, g=1.4):
    return 2 / (g * M * M) * (((g + 1) ** 2 * M * M / (4 * g * M * M - 2 * (g - 1))) ** (g / (g - 1))
                              * (1 - g + 2 * g * M * M) / (g + 1) - 1)


def blunt_cd(cd19):
    """Drag against Mach for a blunt body: Newtonian value (computed with Cp,max = 1.90) scaled by the
    stagnation coefficient, plus the base-drag correlation of AER-M8 on the full base."""
    def f(M):
        if M < 1.2:  # constant to Mach 0.9, then linear to the supersonic law at Mach 1.2
            return 1.05 + (f(1.2) - 1.05) * max(M - 0.9, 0.0) / 0.3
        w = min(max((M - 8.0) / 7.0, 0.0), 1.0)
        return cd19 * ((1 - w) * cp_max(M) + w * 1.90) / 1.90 + 0.25 / M
    return f


def newton(cpm):
    return lambda st: (cpm * st * st if st > 0 else 0.0, 0.0)


def free_mol(s, tr=1.0, sn=1.0, sg=1.0):
    rp = math.sqrt(math.pi)

    def f(st):
        x = s * st
        e, u = math.exp(-x * x), 1 + math.erf(x)
        cp = ((2 - sn) / rp * x + sn / 2 * math.sqrt(tr)) * e + ((2 - sn) * (x * x + 0.5) + sn / 2 * math.sqrt(math.pi * tr) * x) * u
        ct = sg * math.sqrt(max(1 - st * st, 0.0)) / (rp * s) * (e + rp * x * u)
        return cp / (s * s), ct
    return f


def body(prof, alpha_deg, cpct, nphi=48):
    """Integrate a body of revolution. prof = (x, r) points, nose first. Returns CA, CN, CD, CL."""
    a = RAD(alpha_deg)
    u = (math.cos(a), 0.0, math.sin(a))
    R = max(p[1] for p in prof)
    F = [0.0, 0.0, 0.0]
    for (x1, r1), (x2, r2) in zip(prof, prof[1:]):
        ds = math.hypot(x2 - x1, r2 - r1)
        if ds == 0:
            continue
        nx, nr, rm = -(r2 - r1) / ds, (x2 - x1) / ds, 0.5 * (r1 + r2)
        dA = ds * rm * 2 * math.pi / nphi
        for j in range(nphi):
            ph = (j + 0.5) * 2 * math.pi / nphi
            n = (nx, nr * math.sin(ph), nr * math.cos(ph))
            st = -(n[0] * u[0] + n[2] * u[2])
            cp, ct = cpct(st)
            t = [u[i] + st * n[i] for i in range(3)]
            tn = math.sqrt(sum(q * q for q in t)) or 1.0
            for i in range(3):
                F[i] += (-cp * n[i] + ct * t[i] / tn) * dA
    S = math.pi * R * R
    CA, CN = F[0] / S, F[2] / S
    return CA, CN, CA * math.cos(a) + CN * math.sin(a), CN * math.cos(a) - CA * math.sin(a)


def sphere_cone(rn, rb, half, n=30):
    d = RAD(half)
    p = [(rn * (1 - math.cos(t)), rn * math.sin(t)) for t in [(math.pi / 2 - d) * i / n for i in range(n + 1)]]
    x0, r0 = p[-1]
    L = (rb - r0) / math.tan(d)
    return p + [(x0 + L * i / n, r0 + (rb - r0) * i / n) for i in range(1, n + 1)]


def capsule_cap(R, rb, rc, n=40):
    tm = math.asin((rb - rc) / (R - rc))
    p = [(R * (1 - math.cos(tm * i / n)), R * math.sin(tm * i / n)) for i in range(n + 1)]
    cx, cr = p[-1][0] + rc * math.cos(tm), p[-1][1] - rc * math.sin(tm)
    q = math.pi / 2 - tm
    return p + [(cx - rc * math.cos(tm + q * i / 12), cr + rc * math.sin(tm + q * i / 12)) for i in range(1, 13)]


def bridge(Kn):
    if Kn <= 1e-3:
        return 0.0
    if Kn >= 10:
        return 1.0
    return math.sin(math.pi * (3 / 8 + math.log10(Kn) / 8)) ** 2


def cone_cp(M1, half, g=1.4, n=200):
    """Exact cone surface pressure: Taylor-Maccoll equations, bisection on the shock angle."""
    tc = RAD(half)

    def solve(b):
        Mn = M1 * math.sin(b)
        d = math.atan(2 / math.tan(b) * (Mn * Mn - 1) / (M1 * M1 * (g + math.cos(2 * b)) + 2))
        M2 = math.sqrt((1 + (g - 1) / 2 * Mn * Mn) / (g * Mn * Mn - (g - 1) / 2)) / math.sin(b - d)
        V = (2 / ((g - 1) * M2 * M2) + 1) ** -0.5
        vr, vt, h, t = V * math.cos(b - d), -V * math.sin(b - d), (tc - b) / n, b

        def F(t, vr, vt):
            A = (g - 1) / 2 * (1 - vr * vr - vt * vt)
            return vt, (vt * vt * vr - A * (2 * vr + vt / math.tan(t))) / (A - vt * vt)
        for _ in range(n):
            a1, b1 = F(t, vr, vt)
            a2, b2 = F(t + h / 2, vr + h / 2 * a1, vt + h / 2 * b1)
            a3, b3 = F(t + h / 2, vr + h / 2 * a2, vt + h / 2 * b2)
            a4, b4 = F(t + h, vr + h * a3, vt + h * b3)
            vr += h / 6 * (a1 + 2 * a2 + 2 * a3 + a4)
            vt += h / 6 * (b1 + 2 * b2 + 2 * b3 + b4)
            t += h
        po = lambda M: (1 + (g - 1) / 2 * M * M) ** (g / (g - 1))
        Mc = math.sqrt(2 / (g - 1) / (1 / (vr * vr) - 1))
        return vt, (1 + 2 * g / (g + 1) * (Mn * Mn - 1)) * po(M2) / po(Mc)
    lo = max(math.asin(1 / M1), tc) + 1e-3
    prev = (lo, solve(lo)[0])
    for i in range(1, 80):
        b = lo + (RAD(75) - lo) * i / 80
        v = solve(b)[0]
        if prev[1] > 0 >= v or prev[1] < 0 <= v:
            a, c = prev[0], b
            for _ in range(40):
                m = 0.5 * (a + c)
                if (solve(m)[0] > 0) == (prev[1] > 0):
                    a = m
                else:
                    c = m
            return (solve(m)[1] - 1) / (0.5 * g * M1 * M1)
        prev = (b, v)
    return None


# ----------------------------------------------------------------------------------------
# AER-M13  Three-degree-of-freedom entry: inertial frame, J2, rotating atmosphere, RK4
# ----------------------------------------------------------------------------------------
class Planet:
    def __init__(s, mu, J2, re, f, w, atm, ksg, qr=None):
        s.mu, s.J2, s.re, s.f, s.w, s.atm, s.ksg, s.qr = mu, J2, re, f, w, atm, ksg, qr


EARTH = Planet(3.98600435507e14, 1.08263e-3, 6378136.6, 1 / 298.257, 7.292115e-5, earth, KSG_EARTH, q_rad_earth)


class Bank:
    """Bank command in phases. law(k, I) gives the angle in phase k. A phase ends at a time or when cross(I) turns
    positive, and an integration step always finishes exactly there."""
    def __init__(s, law, ends, cross=None, reversal=None):
        s.law, s.ends, s.cross, s.rev, s.k = law, list(ends), cross, reversal, 0

    def t_end(s):
        return s.ends[0] if s.ends and not (s.k == 0 and s.cross) else None

    def advance(s, t):
        s.k += 1
        if s.ends and s.ends[0] <= t + 1e-9:
            s.ends.pop(0)
        if s.rev:
            s.ends, s.cross = [t + s.rev], None


def lift_up_then(phi, start, reversal):
    """Full lift up until start (a time, or a function of the state that turns positive), then a constant bank of
    phi degrees whose side changes every `reversal` seconds."""
    law = lambda k, I: 0.0 if k == 0 else RAD(phi) * (1 if k % 2 else -1)
    return Bank(law, [] if callable(start) else [start], start if callable(start) else None, reversal)


def fly(P, lat, lon, V, gam, azi, m, S, CD, LD=0.0, rn=1.0, h0=None, r0=None, relative=False, bank=None,
        f=1.0, dt=0.05, stop=None, tmax=3000.0, rrad=None, dm=None):
    """stop(I) ends the flight where it turns positive. dm(V) multiplies drag over mass, for a shield that burns away."""
    la, lo, g, az = RAD(lat), RAD(lon), RAD(gam), RAD(azi)
    r = r0 if r0 else P.re * (1 - P.f * math.sin(la) ** 2) + h0
    up = (math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la))
    ea = (-math.sin(lo), math.cos(lo), 0.0)
    no = (-math.sin(la) * math.cos(lo), -math.sin(la) * math.sin(lo), math.cos(la))
    v = [V * (math.sin(g) * up[i] + math.cos(g) * (math.sin(az) * ea[i] + math.cos(az) * no[i])) for i in range(3)]
    x = [r * u for u in up]
    if relative:
        v[0] -= P.w * x[1]
        v[1] += P.w * x[0]
    y = x + v + [0.0]  # position, velocity, ground range
    I = {}
    cdf = CD if callable(CD) else (lambda M: CD)
    ldf = LD if callable(LD) else (lambda M: LD)

    def rhs(t, y):
        X, Y, Z, vx, vy, vz, _ = y
        r2 = X * X + Y * Y + Z * Z
        r = math.sqrt(r2)
        c = -P.mu / (r2 * r)
        k = 1.5 * P.J2 * P.mu * P.re ** 2 / (r2 * r2 * r)
        s = 5 * Z * Z / r2
        ax, ay, az = c * X - k * X * (1 - s), c * Y - k * Y * (1 - s), c * Z - k * Z * (3 - s)
        wx, wy, wz = vx + P.w * Y, vy - P.w * X, vz
        V = math.sqrt(wx * wx + wy * wy + wz * wz)
        h = r - P.re * (1 - P.f * Z * Z / r2)
        rho, a, T = P.atm(h, f)
        q = 0.5 * rho * V * V
        M = V / a
        D = q * S * cdf(M) / m * (dm(V) if dm else 1.0)
        ld = ldf(M)
        L = D * ld
        hd = (wx * X + wy * Y + wz * Z) / r
        I.update(t=t, h=h, V=V, rho=rho, q=q, M=M, g=math.hypot(D, L) / GN, hd=hd)
        ax -= D * wx / V
        ay -= D * wy / V
        az -= D * wz / V
        if ld:
            b = bank.law(bank.k, I) if bank else 0.0
            ux, uy, uz, rx, ry, rz = wx / V, wy / V, wz / V, X / r, Y / r, Z / r
            d = ux * rx + uy * ry + uz * rz
            nx, ny, nz = rx - d * ux, ry - d * uy, rz - d * uz
            n = math.sqrt(nx * nx + ny * ny + nz * nz)
            nx, ny, nz = nx / n, ny / n, nz / n
            hx, hy, hz = uy * nz - uz * ny, uz * nx - ux * nz, ux * ny - uy * nx
            cb, sb = math.cos(b), math.sin(b)
            ax += L * (cb * nx + sb * hx)
            ay += L * (cb * ny + sb * hy)
            az += L * (cb * nz + sb * hz)
        return vx, vy, vz, ax, ay, az, math.sqrt(max(V * V - hd * hd, 0.0)) * P.re / r

    def step(t, y, k1, h):
        k2 = rhs(t + h / 2, [a + h / 2 * b for a, b in zip(y, k1)])
        k3 = rhs(t + h / 2, [a + h / 2 * b for a, b in zip(y, k2)])
        k4 = rhs(t + h, [a + h * b for a, b in zip(y, k3)])
        return [a + h / 6 * (p + 2 * q + 2 * u + w) for a, p, q, u, w in zip(y, k1, k2, k3, k4)]

    def locate(fun, t, y, k1, h):
        """Shorten the step until fun(state) has just turned positive."""
        lo, hi = 0.0, h
        for _ in range(30):
            mid = 0.5 * (lo + hi)
            rhs(t + mid, step(t, y, k1, mid))
            lo, hi = (lo, mid) if fun(I) > 0 else (mid, hi)
        return hi

    o = dict(gmax=0.0, qmax=0.0, qc=0.0, qr=0.0, qt=0.0, Qc=0.0, Qr=0.0, rec=[])
    t, n, rr, last = 0.0, 0, rrad or rn, None
    k1 = rhs(t, y)
    while True:
        J = dict(I)
        qc = P.ksg * math.sqrt(J["rho"] / rn) * J["V"] ** 3
        qr = P.qr(J["rho"], J["V"], rr) if P.qr else 0.0
        if J["g"] > o["gmax"]:
            o.update(gmax=J["g"], tg=t, hg=J["h"], Vg=J["V"])
        o["qmax"] = max(o["qmax"], J["q"])
        o["qr"] = max(o["qr"], qr)
        if qc > o["qc"]:
            o.update(qc=qc, tqc=t, hqc=J["h"], Vqc=J["V"], rqc=J["rho"])
        if qc + qr > o["qt"]:
            o.update(qt=qc + qr, qtc=qc, qtr=qr, hqt=J["h"], Vqt=J["V"], tqt=t)
        if last:
            o["Qc"] += 0.5 * (qc + last[1]) * (t - last[0])
            o["Qr"] += 0.5 * (qr + last[2]) * (t - last[0])
        last = (t, qc, qr)
        if n % 20 == 0:
            o["rec"].append((t, J["h"], J["V"], J["g"], J["M"], J["q"], qc, qr, J["rho"]))
        if J["h"] < 0 or t >= tmax or (stop and stop(J) > -1e-9):
            break
        h, hit = dt, False
        if bank and bank.t_end() is not None and t + h >= bank.t_end() - 1e-9:
            h, hit = bank.t_end() - t, True
        yn = step(t, y, k1, h)
        rhs(t + h, yn)
        if bank and bank.k == 0 and bank.cross and bank.cross(I) > 0:
            h, hit = locate(bank.cross, t, y, k1, h), True
            yn = step(t, y, k1, h)
            rhs(t + h, yn)
        if stop and stop(I) > 0:
            h, hit = locate(stop, t, y, k1, h), False
            yn = step(t, y, k1, h)
        y, t, n = yn, t + h, n + 1
        if hit:
            bank.advance(t)
        k1 = rhs(t, y)
    o.update(t=t, h=J["h"], V=J["V"], M=J["M"], q=J["q"], g=J["g"], y=y, range=y[6])
    return o


def area(d):
    return math.pi * d * d / 4


def bisect_fixed(fun, lo, hi, n):
    flo = fun(lo)
    for _ in range(n):
        m = 0.5 * (lo + hi)
        fm = fun(m)
        if (fm > 0) == (flo > 0):
            lo, flo = m, fm
        else:
            hi = m
    return 0.5 * (lo + hi)


# ----------------------------------------------------------------------------------------
# AER-M17  Charring ablator, one dimension in depth, implicit, 24 cells, 4 fixed iterations
# ----------------------------------------------------------------------------------------
TX = [255.6, 298, 444, 556, 644, 833, 1111, 1389, 1667, 1944, 2222, 2778, 3333]
PICA_LIKE = dict(rv=280.0, rc=220.0, T1=500.0, T2=1000.0, ev=0.8, ec=0.9, cpg=2500.0,
                 cpv=[879, 984, 1298, 1465, 1570, 1717, 1863, 1934, 1980, 1989, 2001, 2010, 2010],
                 kv=[.398, .4025, .416, .453, .4698, .486, .5234, .5601, .6978, .8723, 1.109, 1.751, 2.779],
                 cpc=[733, 783, 1093, 1310, 1431, 1674, 1842, 1968, 2052, 2093, 2110, 2152, 2169],
                 kc=[.3975, .4025, .4162, .453, .4698, .486, .5234, .5601, .605, .729, .9221, 1.458, 2.2])


def b_prime(T, p):
    """Carbon in air: oxidation plateau with a kinetic ramp, plus C3 sublimation."""
    ox = 0.175 / (1 + math.exp(-(T - 1200) / 70.0))
    pv = 101325 * math.exp(9.4e4 * (1 / 4130.0 - 1 / T)) if T > 1500 else 0.0
    pv = min(pv, 0.9 * p)
    return ox, 36.03 / 28.96 * pv / (p - pv)


def h_air(T):
    return 1005.0 * T + 0.05 * max(T - 298.0, 0.0) ** 2


def ablate(mat, L, hist, dt=0.05, N=24, T0=290.0, const=False, beta=3.0):
    """hist(t) -> cold-wall convective W/m2, radiative W/m2, recovery enthalpy J/kg, pressure Pa; None ends."""
    eta = [(math.exp(beta * i / N) - 1) / (math.exp(beta) - 1) for i in range(N + 1)]
    T, B, s, sd, mg, t = [T0] * (N + 1), [0.0] * (N + 1), 0.0, 0.0, 0.0, 0.0
    o = dict(Tw=0.0)

    def pr(Ti, b, a, c):
        return (1 - b) * _lin(min(Ti, 3333), TX, mat[a]) + b * _lin(min(Ti, 3333), TX, mat[c])
    while True:
        H = hist(t + dt)
        if H is None:
            break
        qc, qr, hr, p = H
        Lc = L - s
        x = [e * Lc for e in eta]
        if const:
            k, rcp = [const[0]] * (N + 1), [const[1]] * (N + 1)
        else:
            k = [pr(T[i], B[i], "kv", "kc") for i in range(N + 1)]
            rcp = [(mat["rv"] * (1 - B[i]) + mat["rc"] * B[i]) * pr(T[i], B[i], "cpv", "cpc") for i in range(N + 1)]
        Tw = T[0]

        def qs(Tw):
            if const:
                return qc, 0.0
            ch0 = qc / (hr - 3e5) if qc > 0 else 0.0
            ox, sb = b_prime(Tw, p)
            Bt = min(ox + sb + mg / ch0, 20.0) if ch0 > 0 else 0.0
            ch = ch0 * (math.log(1 + Bt) / Bt if Bt > 1e-6 else 1.0)
            e = mat["ev"] * (1 - B[0]) + mat["ec"] * B[0]
            return (ch * (hr - h_air(Tw)) + e * qr - e * SIG * (Tw ** 4 - T0 ** 4)
                    + ch * ox * 9.2e6 - ch * sb * 22.8e6, ch * (ox + sb))
        for _ in range(4):
            q0, mc = qs(Tw)
            dq = min(qs(Tw + 1.0)[0] - q0, 0.0)
            sd = 0.0 if const else mc / mat["rc"]
            a, b, c, d = ([0.0] * (N + 1) for _ in range(4))
            for i in range(N + 1):
                xl = 0.5 * (x[i] + x[i - 1]) if i else 0.0
                xr = 0.5 * (x[i] + x[i + 1]) if i < N else Lc
                C = rcp[i] * (xr - xl) / dt
                b[i], d[i] = C, C * T[i]
                if i < N:
                    g = 0.5 * (k[i] + k[i + 1]) / (x[i + 1] - x[i])
                    adv = rcp[i] * sd * (1 - 0.5 * (eta[i] + eta[i + 1])) + (0.0 if const else mg * mat["cpg"])
                    b[i] += g + adv
                    c[i] = -g - adv
                if i:
                    g = 0.5 * (k[i] + k[i - 1]) / (x[i] - x[i - 1])
                    b[i] += g
                    a[i] = -g
            b[0] -= dq
            d[0] += q0 - dq * Tw
            for i in range(1, N + 1):
                w = a[i] / b[i - 1]
                b[i] -= w * c[i - 1]
                d[i] -= w * d[i - 1]
            Tn = [0.0] * (N + 1)
            Tn[N] = d[N] / b[N]
            for i in range(N - 1, -1, -1):
                Tn[i] = (d[i] - c[i] * Tn[i + 1]) / b[i]
            Tw = max(min(Tn[0], 4500.0), 50.0)
        dm, Bn = 0.0, B[:]
        if not const:
            for i in range(N + 1):
                adv = sd * (1 - eta[i]) * dt / (x[i + 1] - x[i]) * (B[i + 1] - B[i]) if i < N else 0.0
                b0 = B[i] + adv
                b1 = min(max(b0, (Tn[i] - mat["T1"]) / (mat["T2"] - mat["T1"])), 1.0)
                xl = 0.5 * (x[i] + x[i - 1]) if i else 0.0
                xr = 0.5 * (x[i] + x[i + 1]) if i < N else Lc
                dm += (mat["rv"] - mat["rc"]) * max(b1 - b0, 0.0) * (xr - xl)
                Bn[i] = b1
        mg, T, B = dm / dt, Tn, Bn
        s += sd * dt
        t += dt
        o["Tw"] = max(o["Tw"], Tw)
    char = next((x[i] for i in range(N + 1) if B[i] < 0.5), L)
    o.update(s=s, Tend=T[0], Tback=T[-1], char=char, T=T)
    return o


# ----------------------------------------------------------------------------------------
# AER-M18  Equilibrium air behind a normal shock (offline tool that fills the electron table)
# ----------------------------------------------------------------------------------------
# name: molar mass, formation energy at 0 K kJ/mol, (theta_rot, sigma, theta_vib), levels, N, O, charge
SPEC = {
    "N2": (28.0134, 0, (2.88, 2, 3371.0), [(1, 0), (3, 72225), (6, 85779)], 2, 0, 0),
    "O2": (31.9988, 0, (2.07, 2, 2256.0), [(3, 0), (2, 11392), (1, 18985)], 0, 2, 0),
    "NO": (30.0061, 89.77, (2.44, 1, 2719.0), [(2, 0), (2, 174.2)], 1, 1, 0),
    "N": (14.0067, 470.82, None, [(4, 0), (10, 27658), (6, 41495)], 1, 0, 0),
    "O": (15.9994, 246.79, None, [(5, 0), (3, 228), (1, 326), (5, 22830), (1, 48620)], 0, 1, 0),
    "NO+": (30.0056, 983.6, (2.86, 1, 3373.0), [(1, 0)], 1, 1, 1),
    "N+": (14.0062, 1873.1, None, [(1, 0), (3, 70.6), (5, 188.9), (5, 22037), (1, 47032)], 1, 0, 1),
    "O+": (15.9989, 1560.7, None, [(4, 0), (10, 38575), (6, 58226)], 0, 1, 1),
    "e": (5.4858e-4, 0, None, [(2, 0)], 0, 0, -1)}


def equil_air(T, rho):
    import numpy as np
    A = np.array([[s[4], s[5], s[6]] for s in SPEC.values()], float)
    lq, en = [], []
    for m, hf, r, lv, *_ in SPEC.values():
        z = sum(g * math.exp(-th / T) for g, th in lv)
        ee = sum(g * th * math.exp(-th / T) for g, th in lv) / z
        l = 1.5 * math.log(2 * math.pi * m * 1e-3 / NA * KB * T / 6.62607015e-34 ** 2) + math.log(z)
        e = 1.5 * T + ee
        if r:
            l += math.log(T / (r[0] * r[1])) - math.log(1 - math.exp(-r[2] / T))
            e += T + r[2] / (math.exp(r[2] / T) - 1)
        e0 = hf * 1e3 / RU
        lq.append(l - e0 / T)
        en.append((e + e0) * KB)
    lq, en = np.array(lq), np.array(en)
    na = rho / (0.79 * 28.0134e-3 + 0.21 * 31.9988e-3) * NA
    b = np.array([1.58 * na, 0.42 * na, 0.0])
    x = np.array([.5 * (math.log(.79 * na) - lq[0]), .5 * (math.log(.21 * na) - lq[1]), 0.0])
    for _ in range(120):
        n = np.exp(np.clip(lq + A @ x, -600, 200))
        J = (A.T * n) @ A
        dx = np.linalg.solve(J + np.eye(3) * 1e-12 * np.trace(J), b - A.T @ n)
        x = x + min(1.0, 3 / max(np.max(np.abs(dx)), 1e-300)) * dx
        if np.max(np.abs(dx)) < 1e-9:
            break
    n = np.exp(np.clip(lq + A @ x, -600, 200))
    return n, float(n.sum() * KB * T), float(n @ en) / rho


def shock_ne(V, rho1, T1=220.0):
    """Temperature, density ratio and electron density behind a normal shock."""
    p1 = rho1 * 287.05 * T1
    h1 = equil_air(300.0, 1.2)[2] - 717.5 * 300 + 1004.5 * T1
    eps = 0.07
    for _ in range(25):
        h2 = h1 + 0.5 * V * V * (1 - eps * eps)
        lo, hi = 500.0, 30000.0
        for _ in range(26):
            T = 0.5 * (lo + hi)
            n, p, u = equil_air(T, rho1 / eps)
            lo, hi = (lo, T) if u + p * eps / rho1 > h2 else (T, hi)
        new = eps * p / (p1 + rho1 * V * V * (1 - eps))
        if abs(new / eps - 1) < 3e-4:
            break
        eps = 0.5 * (eps + new)
    return T, eps, float(n[8])


# ----------------------------------------------------------------------------------------
# AER-M19  Demise of a tumbling fragment
# ----------------------------------------------------------------------------------------
MATS = {"aluminum": (1000.0, 850.0, 385e3, 0.3), "steel": (600.0, 1700.0, 270e3, 0.6), "titanium": (700.0, 1900.0, 390e3, 0.5)}


def demise(mat, m0, D, h0=78e3, V0=7600.0, gam=-1.5, T0=300.0, dt=0.1):
    """Tumbling sphere, one temperature. Returns (demised, altitude km, mass fraction left, landing speed)."""
    cp, Tm, hf, eps = MATS[mat]
    h, V, g, m, T, rn = h0, V0, RAD(gam), m0, T0, D / 2
    S, A = area(D), math.pi * D * D
    while h > 0 and m > 0.02 * m0:
        rho = earth(h)[0]
        grav = EARTH.mu / (6371e3 + h) ** 2
        qc = KSG_EARTH * math.sqrt(rho / rn) * V ** 3
        q = 0.25 * qc * (1 - (h_air(T) - 3e5) / (0.5 * V * V)) * A - eps * SIG * A * (T ** 4 - 250.0 ** 4)
        if T < Tm or q < 0:
            T += q * dt / (m * cp)
        else:
            m -= q * dt / hf
        a = 0.5 * rho * V * V * 0.92 * S / m
        V += (-a - grav * math.sin(g)) * dt
        g += (V / (6371e3 + h) - grav / V) * math.cos(g) * dt
        h += V * math.sin(g) * dt
    return m <= 0.02 * m0, h / 1e3, m / m0, V


def drag_pass_ratio(h_a, h_p=110e3, H=7000.0):
    """Closed-form aerobraking loss over the integral along the same Kepler orbit at Mars."""
    r_p, r_a = 3389.5e3 + h_p, 3389.5e3 + h_a
    e, a = (r_a - r_p) / (r_a + r_p), 0.5 * (r_a + r_p)
    p, n, I = a * (1 - e * e), 40000, 0.0
    hm = math.sqrt(MU_MARS * p)
    for i in range(n):
        r = p / (1 + e * math.cos(-math.pi + (i + 0.5) * 2 * math.pi / n))
        if r - r_p < 40 * H:
            I += math.exp(-(r - r_p) / H) * MU_MARS * (2 / r - 1 / a) * r * r / hm * 2 * math.pi / n
    return a * e / H, math.sqrt(MU_MARS * (2 / r_p - 1 / a)) * math.sqrt(2 * math.pi * H * r_p * (1 + e) / e) / I


# ----------------------------------------------------------------------------------------
# Seeded fields: noise that is a pure function of place and time (AER-M1, M5, M6)
# ----------------------------------------------------------------------------------------
def mix64(x):
    import numpy as np
    x = (x ^ (x >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
    x = (x ^ (x >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
    return x ^ (x >> np.uint64(31))


def seeded_field(key, coords):
    """Unit normal field. coords: arrays already divided by the lattice spacing, one per dimension."""
    import numpy as np
    from itertools import product
    c = [np.asarray(x, float) for x in coords]
    fl = [np.floor(x) for x in c]
    u = [x - f for x, f in zip(c, fl)]
    w1 = [v * v * (3 - 2 * v) for v in u]
    num, den = 0.0, 0.0
    with np.errstate(over="ignore"):
        for corner in product((0, 1), repeat=len(c)):
            k, w = np.full(c[0].shape, key, np.uint64), 1.0
            for j, b in enumerate(corner):
                k = mix64(k + np.uint64(0x9E3779B97F4A7C15) + (fl[j] + b).astype(np.int64).astype(np.uint64))
                w = w * (w1[j] if b else 1 - w1[j])
            a = (k >> np.uint64(11)).astype(float) * 2.0 ** -53 + 2.0 ** -54
            b2 = (mix64(k + np.uint64(1)) >> np.uint64(11)).astype(float) * 2.0 ** -53
            num = num + w * np.sqrt(-2 * np.log(a)) * np.cos(2 * np.pi * b2)
            den = den + w * w
    return num / np.sqrt(den)


def sky(xyz, t, shares, L_cell=20e3):
    """Weather state at points xyz (m, on the sphere) and time t (s): 0 fair, 1 cumulus, 2 layered cloud, 3 storm."""
    import numpy as np
    pt, pc, pl = shares
    q = lambda key, L, tau: seeded_field(key, [xyz[..., i] / L for i in range(3)] + [t / tau])
    conv = math.sqrt(0.5) * (q(11, 1e6, 172800.0) + q(12, L_cell, 7200.0))
    lay = math.sqrt(0.5) * (q(13, 1e6, 172800.0) + q(14, 200e3, 21600.0))
    Q = lambda p: statistics_ppf(1 - p)
    return np.where(conv > Q(pt), 3, np.where(lay > Q(pl), 2, np.where(conv > Q(pt + pc), 1, 0)))


def statistics_ppf(p):
    from statistics import NormalDist
    return NormalDist().inv_cdf(min(max(p, 1e-12), 1 - 1e-12))


def weather_checks():
    import numpy as np
    head("Seeded weather fields")
    g = np.random.default_rng(1)
    n = 30000
    v = g.normal(size=(n, 3))
    up = v / np.linalg.norm(v, axis=1, keepdims=True)
    t = g.uniform(0, 3e9, n)
    a = seeded_field(11, [6371e3 * up[:, i] / 1e6 for i in range(3)] + [t / 172800.0])
    info("one field over random places and times: mean, spread, share above 1.645", "%.3f %.3f %.3f" % (a.mean(), a.std(), (a > 1.645).mean()))
    P_ = 6371e3 * up
    ex = np.cross(up, [0.0, 0.0, 1.0])
    ex /= np.linalg.norm(ex, axis=1, keepdims=True)
    ey = np.cross(up, ex)
    for nm, sh in (("coast, summer afternoon", (.07, .35, .15)), ("coast, other times", (.01, .20, .15)), ("desert", (.002, .09, .08)), ("middle latitudes", (.01, .20, .45))):
        st = sky(P_, t, sh)
        near = st == 3
        for rad, m in ((6e3, 6), (12e3, 9), (18.5e3, 12)):
            for j in range(m):
                b = 2 * math.pi * j / m
                near |= sky(P_ + rad * (math.cos(b) * ex + math.sin(b) * ey), t, sh) == 3
        fr = [(st == k).mean() for k in range(4)]
        info("%s: fair, cumulus, layered, storm overhead; storm within 18.5 km" % nm, "%.3f %.3f %.3f %.3f; %.3f" % (*fr, near.mean()))
        if nm.startswith("coast, summer"):
            case("AER-V40", "Share of storm overhead from the field against its input", fr[3], 0.07, 0.10, kind="analytic")
    # Mars dust storms: one regional start with probability 0.01 per sol for Ls 180 to 330, about 240 sols
    for pg in (0.1, 0.25):
        yrs, ng, nr, tau, hold = 6000, 0, 0, 0.6, 0
        u1, u2 = g.random((yrs, 240)), g.random((yrs, 240))
        for y in range(yrs):
            d = 0
            while d < 240:
                if u1[y, d] < 0.01:
                    nr += 1
                    if u2[y, d] < pg:
                        ng += 1
                        d += 20 + 10 + 20 + int(40 * math.log((5 - 0.6) / 0.1))
                    else:
                        d += 20 + int(40 * math.log((1.5 - 0.6) / 0.1))
                else:
                    d += 1
        info("Mars: chance %.2f that a regional storm goes global: regional per year, years per global storm" % pg, "%.2f  %.1f" % (nr / yrs, yrs / ng))
    # correlation of a field between heights, lattice spacing 1
    x = np.linspace(0, 6, 601)
    w = np.stack([np.clip(1 - np.abs(x - k), 0, None) for k in range(8)])
    w = w * w * (3 - 2 * w)
    w /= np.sqrt((w ** 2).sum(0))
    c = w.T @ w
    info("field correlation at 0.25, 0.5, 1 and 1.5 spacings, mean over position", *("%.2f" % np.mean([c[i, i + int(100 * d)] for i in range(100, 300)]) for d in (.25, .5, 1, 1.5)))


# ----------------------------------------------------------------------------------------
# AER-M12  Opening of a ringsail that is reefed first, against drop tests
# ----------------------------------------------------------------------------------------
FT, LBF, LB, PSF = 0.3048, 4.4482216, 0.45359237, 47.880259
RING_REEFED = (30.0, 0.75, 1.0)                                # K_inf, n, C_x while reefed
RING_FULL = (2.8, 1.0, 1.32)                                   # the same from the release of the reefing to full
# dynamic pressure at line stretch (lb/ft2), weight (lb), largest load reefed and after the release (lb)
GEMINI = [(105, 4730, 12000, 14200), (121, 4730, 12800, 13200), (120, 4730, 12200, 13300), (119, 4730, 13000, 13700),
          (141, 4780, 14700, 13700), (150.7, 4730, 16300, 13700), (168.2, 4780, 15100, 14000), (176.3, 4770, 14100, 15800),
          (177, 4730, 17700, 14700), (180.5, 4770, 17000, 14700), (112, 4730, 13800, 12300), (123, 4730, 15600, 11700),
          (111, 4730, 11800, 12700), (100, 4730, 11200, 13000), (105, 4730, 13900, 12500), (72, 4730, 14650, 11500),
          (115, 4730, 12700, 11300), (72, 4730, 10600, 11400)]
# the same for the Century canopy, with height (ft) and reefed share; the last drop is the mean of a pair on 17,720 lb
CENTURY = [(101.7, 9786, 25650, 24775, 15640, 0.134), (95.3, 9762, 26800, 24200, 15867, 0.134),
           (76.2, 8860, 20600, 20700, 10246, 0.145)]


def ringsail(q0, m, D0, cds, share, t_reef, h, extra=0.0, reefed=RING_REEFED, full=RING_FULL, dt=0.005):
    """Vertical fall from line stretch at q0 (Pa), SI units. Peak loads (N) reefed and after the cut, and q at the cut.
    With t_reef = 0 only the second stage is run. It begins at q0, from the whole reefed share."""
    v = math.sqrt(2 * q0 / ussa76(h)[2])
    t, peak, x, xs, xe, Vs, stage, q_rel = 0.0, [0.0, 0.0], 0.0 if t_reef else share, 0.0, share, v, 0, None
    K, n, Cx = reefed
    while t < 12.0 + t_reef:                                   # t counts from the start of the stage
        q = 0.5 * ussa76(h)[2] * v * v
        if stage == 0 and t >= t_reef:
            stage, t, xs, xe, Vs, q_rel, (K, n, Cx) = 1, 0.0, x, 1.0, v, q, full
        ti = K * D0 / Vs
        g = (t / ti) ** n * Cx if t < ti else Cx if t < ti + 0.1 else max(1.0, Cx - (Cx - 1) * (t - ti - 0.1) / 0.5)
        x = xs + (xe - xs) * g                                 # share of the full drag area
        load = q * cds * x
        peak[stage] = max(peak[stage], load)
        if stage == 1 and t > ti + 0.6:
            break
        v += (GN - (load + q * extra) / m) * dt
        h -= v * dt
        t += dt
    return peak[0], peak[1], q_rel


# ----------------------------------------------------------------------------------------
# Tables of oracles/seat: winds of AER-M5, noses of AER-M8, constants of AER-M14, sonic boom of AER-M20
# ----------------------------------------------------------------------------------------
def seat_table(name):
    with open(os.path.join(SEAT, name), encoding="utf-8") as f:
        return list(csv.DictReader(line for line in f if line[0] != "#"))


# Light of the gas ahead of the Hayabusa capsule by NASA's simulation [64], figure 9 read by eye: W/(sr nm) at the foot of the bands,
# most lines of single atoms left out. A finer reading of the 58 km curve gives a quarter more light
HAY_NM = [380, 400, 420, 440, 460, 480, 500, 520, 540, 560, 580, 600, 620, 640, 660, 680, 700, 780]
HAY_GAS = {  # height in km: speed in km/s (figure 2), values
    74.0: (11.7, [4.0, 1.4, 1.4, .45, .35, .16, .18, .30, .45, .70, .75, .60, .75, 1.0, .75, .40, .55, .30]),
    58.0: (10.7, [5.0, 2.7, 2.7, 1.2, 1.0, .62, .60, .75, .90, 1.2, 1.35, 1.2, 1.5, 1.7, 1.4, 1.0, 1.1, .90]),
    54.9: (10.2, [4.0, 2.0, 2.0, .80, .70, .42, .40, .60, .75, 1.0, 1.1, 1.0, 1.15, 1.35, 1.1, .70, .85, .50]),
    51.0: (9.3, [2.5, 1.1, 1.2, .45, .40, .20, .19, .27, .37, .50, .55, .50, .60, .75, .65, .35, .42, .25]),
    45.0: (7.2, [.80, .40, .40, .15, .10, .05, .035, .045, .06, .10, .12, .10, .13, .20, .18, .08, .12, .10])}


def planck(T, nm):
    """W/(m2 sr nm)"""
    return 1.191043e-25 / (nm * 1e-9) ** 5 / (math.exp(1.438777e7 / nm / T) - 1)


def seen(spectrum):
    """Luminous value (683 lm/W) and linear red : green : blue of a spectrum per nm, with the eye's curves of 1931 as sums of bells (Wyman, 2013)."""
    b = lambda nm, m, lo, hi: math.exp(-0.5 * ((nm - m) * (lo if nm < m else hi)) ** 2)
    X = Y = Z = 0.0
    for nm in range(380, 781, 5):
        w = 5 * 683 * spectrum(nm)
        X += w * (1.056 * b(nm, 599.8, .0264, .0323) + .362 * b(nm, 442.0, .0624, .0374) - .065 * b(nm, 501.1, .0490, .0382))
        Y += w * (0.821 * b(nm, 568.8, .0213, .0247) + .286 * b(nm, 530.9, .0613, .0322))
        Z += w * (1.217 * b(nm, 437.0, .0845, .0278) + .681 * b(nm, 459.0, .0385, .0725))
    c = (3.2406 * X - 1.5372 * Y - .4986 * Z, -.9689 * X + 1.8758 * Y + .0415 * Z, .0557 * X - .2040 * Y + 1.0570 * Z)
    return Y, " : ".join("%.2f" % max(x / max(c), 0.0) for x in c)


def gas_light(rho, V, Re):
    """AER-M21: mean luminance of the gas ahead, cd/m2"""
    L = 6.0e5 * (rho / 4e-4) ** 0.64 * (min(V, 11700.0) / 10700.0) ** 8.8 * Re / 0.2
    return L * q_rad_earth(rho, V, Re) / q_rad_earth(rho, 11700.0, Re) if V > 11700.0 else L      # beyond the fit it rises as the heating does


def entry_light():
    head("AER-M21 light of the shield and the gas")
    for T in (1500, 1800, 1900, 2000, 2042, 2500, 3000, 3400):      # platinum froze at 2,042 K and 6.0e5 cd/m2 when it defined the candela
        info("black surface at %d K: luminance, color" % T, "%.2g cd/m2  %s" % seen(lambda nm: planck(T, nm)))
    for h, (V, I) in HAY_GAS.items():
        Y, c = seen(lambda nm: _lin(nm, HAY_NM, I))
        L, rho = Y / area(0.4), earth(h * 1e3)[0]
        info("Hayabusa's gas at %.1f km: simulated by NASA, formula; error; color" % h, "%.2g  %.2g cd/m2  %+.0f%%  %s" % (L, gas_light(rho, V * 1e3, 0.2), 100 * (gas_light(rho, V * 1e3, 0.2) / L - 1), c))
    for nm, h, V, Re, T in (("Hayabusa, 58 km", 58e3, 10700.0, 0.2, 3000), ("Apollo, 58 km", 58e3, 10700.0, r_eff(4.69, 1.96), 3000), ("Mercury, 65 km", 65e3, 7300.0, r_eff(2.03, 0.945), 1900)):
        L = gas_light(earth(h)[0], V, Re)
        info("%s: gas, shield of emissivity 0.9 at %d K, ratio" % (nm, T), "%.2g  %.2g cd/m2  %.1f" % (L, 0.9 * seen(lambda w: planck(T, w))[0], 0.9 * seen(lambda w: planck(T, w))[0] / L))
    rho = earth(60e3)[0]
    for V in (9000.0, 10700.0, 12000.0, 14000.0):
        info("nose of 1 m at 60 km and %.1f km/s: gas, over the radiative heating" % (V / 1e3), "%.2g cd/m2  %.1f cd/W" % (gas_light(rho, V, 1.0), gas_light(rho, V, 1.0) / q_rad_earth(rho, V, 1.0)))
    info("Shuttle over Texas in 1984 [65], 240 m2, R_e 1 m, 4.9 km/s at 60 km, seen from 190 km: magnitude", "%.1f" % (-13.98 - 2.5 * math.log10(gas_light(rho, 4900.0, 1.0) * 240 / 190e3 ** 2)))
    cd = body(sphere_cone(0.202, 0.202, 45.0), 0, newton(1.90))[2]
    o = fly(EARTH, -30.0, 131.0, 11700.0, -12.3, 100.0, 16.27, area(0.404), blunt_cd(cd), rn=0.202, h0=200e3, relative=True, stop=lambda I: 2 - I["M"])
    rec = o["rec"]

    def hist(share, end):
        def f(t):
            if t > end:
                return None
            i = min(int(t), len(rec) - 2)
            g = lambda j: rec[i][j] + (rec[i + 1][j] - rec[i][j]) * (t - rec[i][0])
            return share[0] * g(6), share[1] * g(7), 0.5 * g(2) ** 2 + 3e5, g(8) * g(2) ** 2 + 10
        return f
    for h, d, turn, meas in ((58.0, 239.9e3, 28.6, 5.4e-10), (51.0, 199.1e3, 34.7, 1.03e-9)):
        t = min(rec, key=lambda r: abs(r[1] - h * 1e3))[0]
        T = [ablate(PICA_LIKE, 0.03, hist(s, t), dt=0.1)["T"][0] for s in ((1.0, 1.0), (0.65, 0.5))]     # nose and cone, half of the light each
        E = 0.75 * 0.9 * area(0.404) * math.cos(RAD(turn)) * 0.5 * sum(planck(x, 600) for x in T) / d ** 2     # the air between lets 0.75 through at 600 nm (figure 11)
        info("Hayabusa at %.0f km, shield like PICA: nose, cone; at 600 nm at the aircraft; over measured" % h, "%.0f %.0f K  %.2g W/m2/nm  %.1f" % (*T, E, E / meas))


def station_fall():
    """The Space Station while no engine raised it (oracles/orbit), for AER-V32. The mean density behind its fall. With the record of solar
    and magnetic activity as an argument of this script (source 63, not in the repository), also the fall that AER-M2 gives, in steps of 3 h."""
    with open(os.path.join(SEAT, "..", "orbit", "station_height.csv"), encoding="utf-8") as f:
        track = list(csv.DictReader(line for line in f if line[0] != "#"))
    sun, day = {}, timedelta(days=1)
    if len(sys.argv) > 1:
        with open(sys.argv[1], encoding="utf-8") as f:
            for w in (line.split() for line in f if line[0] != "#"):
                sun[date(int(w[0]), int(w[1]), int(w[2]))] = [float(x) for x in w[7:15]], float(w[25])
        flux = lambda d: sun[d][1] if sun[d][1] > 0 else 0.5 * (sun[d - day][1] + sun[d + day][1])      # -1 marks a day without a value
    inc, tilt = RAD(51.64), RAD(23.44)

    def rho(a, F, Fa, Kp, t, node):
        """Mean around the orbit"""
        doy, tot = t.timetuple().tm_yday, 0.0
        L = 2 * math.pi * (doy - 80) / 365.25
        dec, ras = math.asin(math.sin(tilt) * math.sin(L)), math.atan2(math.cos(tilt) * math.sin(L), math.cos(L))
        for j in range(24):
            u = RAD(15 * j)
            la = math.asin(math.sin(inc) * math.sin(u))
            z = a - EARTH_EQ * (1 - math.sin(la) ** 2 / 298.257)
            tot += bates(z, t_exo(F, Fa, Kp, la, dec, math.atan2(math.cos(inc) * math.sin(u), math.cos(u)) + node - ras))[1]
        return tot / 24 * (1 + 0.12 * math.cos(4 * math.pi * (doy - 105) / 365.25) + 0.08 * math.cos(2 * math.pi * (doy - 20) / 365.25))
    for nm in dict.fromkeys(q["span"] for q in track):
        rows = [{k: v if k == "span" else datetime.fromisoformat(v) if k == "time_utc" else float(v) for k, v in q.items()} for q in track if q["span"] == nm]
        t, end, hs = rows[0]["time_utc"], rows[-1]["time_utc"], [q["height_km"] for q in rows]
        cam = [2.2 * q["drag_area_m2"] / q["mass_kg"] for q in rows]
        sink = lambda a, k: cam[k] * math.sqrt(EARTH.mu * a) * (1 - 7.2921e-5 * a ** 1.5 * math.cos(inc) / math.sqrt(EARTH.mu)) ** 2      # m/s over density
        a, a0, k = EARTH_EQ + 1e3 * hs[0], EARTH_EQ + 1e3 * hs[0], 0
        w = [(q["time_utc"] - p["time_utc"]).total_seconds() for p, q in zip(rows, rows[1:])]
        need = 1e3 * (hs[0] - hs[-1]) / sum(x * sink(a, i) for i, x in enumerate(w))
        info("Space Station, %s: days, fall, mean Cd A/m, mean density" % nm, "%.1f  %.0f m  %.4f m2/kg  %.2e kg/m3" % (sum(w) / 86400, 1e3 * (hs[0] - hs[-1]), sum(map(lambda x, c: x * c, w, cam)) / sum(w), need))
        if not sun:
            continue
        r, v = ([rows[0][c] for c in names] for names in (("x_km", "y_km", "z_km"), ("vx_km_s", "vy_km_s", "vz_km_s")))
        node = math.atan2(r[1] * v[2] - r[2] * v[1], r[0] * v[2] - r[2] * v[0])
        while t < end:
            while t >= rows[k + 1]["time_utc"]:
                k += 1
            lag, F81 = t - timedelta(hours=6.7), sum(flux(t.date() + i * day) for i in range(-40, 41)) / 81
            turn = RAD(4.99) * (t - rows[0]["time_utc"]).total_seconds() / 86400
            a -= 10800 * sink(a, k) * rho(a, flux((t - day).date()), F81, sun[lag.date()][0][lag.hour // 3], t, node - turn)
            t += timedelta(hours=3)
        info("  AER-M2 with the record of those days: fall; error", "%.0f m  %+.0f%%" % (a0 - a, 100 * ((a0 - a) / (1e3 * (hs[0] - hs[-1])) - 1)))


NOSE_RISE = ((0.7, 0.0), (0.8, 0.18), (0.9, 0.35), (0.95, 0.66), (1.0, 0.97), (1.05, 1.41), (1.1, 1.37), (1.2, 1.22), (1.4, 1.06), (1.5, 1.0))


def lerp(points, x):
    xs = [q[0] for q in points]
    i = min(max(bisect_right(xs, x) - 1, 0), len(xs) - 2)
    f = min(max((x - xs[i]) / (xs[i + 1] - xs[i]), 0.0), 1.0)
    return points[i][1] + f * (points[i + 1][1] - points[i][1])


def nose_rise(M):
    """AER-M8: pressure drag of a cone below Mach 1.5 over its value at Mach 1.5."""
    return lerp(NOSE_RISE, M)


def fast_share(mu, mv, su, sv, share, n=80):
    """Speed that the given share of days stays below, when both components of the wind are normal and independent."""
    x = [(i + 0.5) / n * 8 - 4 for i in range(n)]
    w = [math.exp(-q * q / 2) for q in x]
    t = sorted((math.hypot(mu + su * a, mv + sv * b), p * q) for a, p in zip(x, w) for b, q in zip(x, w))
    goal, run = share * sum(q for _, q in t), 0.0
    for speed, q in t:
        run += q
        if run >= goal:
            return speed


def boom_ray(hv, Me, n=30):
    """AER-M20: ray from height hv (m) to the sea, Me the Mach number it has along the ground.
    Returns the pressure and duration factors against uniform air at the geometric mean pressure, and the ground distance, or None."""
    Tv, pv, _ = ussa76(hv)
    pg = ussa76(0.0)[1]
    a = lambda T: math.sqrt(1.4 * 287.053 * T)
    cv, pr = a(Tv), math.sqrt(pv * pg)
    sh = 1 / (Me * cv)
    szv = math.sqrt(1 / cv ** 2 - sh ** 2)
    rv, ru = 1.4 * pv / cv ** 2, 1.4 * pr / cv ** 2
    J = Ju = tau = tu = X = 0.0
    for i in range(n):
        u = (i + 0.5) / n
        w = 2 * u * hv / n                      # steps shrink toward the vehicle
        T, p, _ = ussa76(hv * (1 - u * u))
        c = a(T)
        if c * sh >= 1:
            return None                          # the ray turns back up
        sz, r = math.sqrt(1 / c ** 2 - sh ** 2), 1.4 * p / c ** 2
        J0, J0u = J, Ju
        J, Ju, X = J + w / sz, Ju + w / szv, X + w * sh / sz
        mean = lambda b, e: 2 * (math.sqrt(e) - math.sqrt(b)) / (e - b)
        tau += pv * math.sqrt(r * szv / (rv * sz)) * mean(J0, J) / (r * c ** 4 * sz) * w
        tu += pr * mean(J0u, Ju) / (ru * cv ** 4 * szv) * w
    T, p, _ = ussa76(0.0)
    c = a(T)
    if c * sh >= 1:
        return None
    sz, r = math.sqrt(1 / c ** 2 - sh ** 2), 1.4 * p / c ** 2
    P, Pu = pv * math.sqrt(r * szv / (rv * sz)) / math.sqrt(J), pr / math.sqrt(Ju)
    return P / math.sqrt(tau) / (Pu / math.sqrt(tu)), math.sqrt(tau / tu), X


def boom_from(h, M, path, size):
    """Peak rise at the ground (Pa), duration (s) and distance ahead (m) of the boom made at height h (m), Mach M, flight path angle
    path (deg, up positive), under the path. size: shape factor times root area over the fourth root of length."""
    dip, side = math.degrees(math.acos(1 / M)) - path, 1.0          # ray below the horizontal; straight past the vertical it runs back
    if dip > 90:
        dip, side = 180 - dip, -1.0
    ray = boom_ray(h, 1 / math.cos(RAD(min(dip, 89.9)))) if dip > 0 else None
    if ray is None:
        return None
    beta, (T, p, _), X = math.sqrt(M * M - 1), ussa76(h), ray[2]
    he = math.hypot(X, h) * beta / M
    return (2 * ray[0] * math.sqrt(p * ussa76(0.0)[1]) * beta ** 0.25 * he ** -0.75 * size,
            ray[1] * 3.42 / math.sqrt(1.4 * 287.053 * T) * M / beta ** 0.75 * he ** 0.25 * size, side * X)


def boom_heard(h_over, M, path, size):
    """The boom at a listener whom the vehicle passes at height h_over, and the height where it was made."""
    h = h_over
    for _ in range(40):
        h += 0.5 * (h_over - boom_from(h, M, path, size)[2] * math.tan(RAD(path)) - h)
    return boom_from(h, M, path, size) + (h,)


def seat_checks():
    head("Tables for the Seat")
    winds = {site: {(int(r["month"]), float(r["height_km"])): [float(r[k]) for k in ("east", "north", "east_spread", "north_spread", "median", "most_95")]
                    for r in seat_table("winds/%s.csv" % site)} for site in ("canaveral", "kourou", "kodiak")}
    for site, t in winds.items():
        for m in (1, 7):
            w = t[m, 12.0]
            case("AER-V47", "%s, month %d, 12 km: speed that 95%% of days stay below" % (site, m), fast_share(*w[:4], 0.95), w[5], 0.10, "m/s")
    for low, high in ((3, 15), (16, 30)):
        e = sorted((fast_share(*w[:4], 0.95) / w[5], site, m, h) for site, t in winds.items() for (m, h), w in t.items() if low <= h <= high)
        info("the same for %d cells from %d to %d km: mean ratio, lowest, highest" % (len(e), low, high),
             "%.3f, " % math.exp(sum(math.log(q[0]) for q in e) / len(e)) + ", ".join("%.3f (%s, month %d, %g km)" % q for q in (e[0], e[-1])))
    memory = seat_table("winds/memory.csv")
    for site in winds:
        q = lambda hours: [float(r[k]) for r in memory if r["site"] == site and r["hours"] == hours for k in ("east", "north")]
        info(site + ": correlation of winds 12, 24, 48 h apart, 5 to 12 km; 5 km apart in height",
             ", ".join("%.2f" % (sum(q(h)) / len(q(h))) for h in ("12", "24", "48")) + "; %.2f to %.2f" % (min(q("0")), max(q("0"))))
    for nm, m, V, wd in (("Apollo 11, July", 7, 9.6, 297.0), ("Apollo 9, March", 3, 76.2, 264.0)):
        w = [0.5 * (a + b) for a, b in zip(winds["canaveral"][m, 11.0], winds["canaveral"][m, 12.0])]
        info(nm + ": wind of the launch day; share of days with less", "%.1f m/s, %.0f%%" % (V, 100 * next(q / 500 for q in range(1, 500) if fast_share(*w[:4], q / 500) >= V)))
    # Noses three diameters long: the cone of AER-M8 against models in free flight
    th = math.degrees(math.atan(1 / 6))
    nose = {float(r["mach"]): r for r in seat_table("nose_drag.csv")}
    for M in (1.6, 2.0):
        case("AER-V48", "cone nose three diameters long, pressure drag, Mach %g" % M, cone_cp(M, th), float(nose[M]["cone"]), 0.10)
    c15 = cone_cp(1.5, th)
    info("cone at Mach 1.5; measured rise over it", "%.4f; " % c15 + ", ".join("%g: %.2f" % (M, float(r["cone"]) / c15) for M, r in nose.items() if M < 1.5))
    for k in ("parabola", "power_3_4", "power_1_2", "von_karman", "ellipsoid"):
        info("  %s over the cone at the same Mach" % k, ", ".join("%g: %.2f" % (M, float(r[k]) / float(r["cone"])) for M, r in nose.items() if r[k]))
    # Constants of AER-M14: heat-transfer coefficients of NASA TR R-376, table II, kg/(s m^1.5 atm^0.5), mixed by its equation 44
    K = {"N2": 0.1112, "CO2": 0.1210, "H2": 0.0395, "He": 0.0797}
    for body, used, mix in (("Earth", 1.7415e-4, None), ("Mars", 1.9027e-4, {"CO2": 0.97, "N2": 0.03}), ("Venus", 1.896e-4, {"CO2": 0.965, "N2": 0.035}),
                            ("Titan", 1.7415e-4, {"N2": 1.0}), ("Jupiter", 6.56e-5, {"H2": 0.76, "He": 0.24})):
        k = 0.1113 if mix is None else sum(c / K[g] ** 2 for g, c in mix.items()) ** -0.5
        case("AER-V49", "Sutton-Graves constant, %s" % body, used, k / (2 * math.sqrt(101325)), 0.05, "SI")
    # Sonic boom of the Apollo command module, 3.91 m across, cap 0.43 m deep. One number, 0.46, is fitted to the five rises.
    size = 0.46 * math.sqrt(area(3.91)) / 0.43 ** 0.25
    rise, last = [], []
    for r in seat_table("sonic_boom.csv"):
        dp, dt, X, h = boom_heard(float(r["height_m"]), float(r["mach"]), float(r["path_deg"]), size)
        rise.append(math.log(dp / float(r["pressure_Pa"])))
        last.append(math.log(dt / float(r["duration_s"])))
        info("%s, %s: rise Pa, duration s; made at" % (r["flight"], r["ship"]), "%.1f (%s), %.3f (%s); %.1f km up, %.1f km before the ship" % (dp, r["pressure_Pa"], dt, r["duration_s"], h / 1e3, X / 1e3))
    mean = lambda q: math.exp(sum(q) / len(q))
    case("AER-V50", "sonic boom of five Apollo returns, computed over measured rise", mean(rise), 1.0, 0.30, kind="fit")
    case("AER-V51", "the same, duration", mean(last), 1.0, 0.50, kind="fit")
    info("  scatter of one rise, of one duration", "factor %.2f, %.2f" % tuple(math.exp(math.sqrt(sum(x * x for x in q) / len(q))) for q in (rise, last)))
    # Climbing Saturn V: the plume makes the boom. The first point is sample problem 3 of the report [59], 32.9 km from the pad. The others go
    # on from it for 10 and 19 s with 28 m/s2 along the path, which bends down by 0.3 deg/s: our estimate of the climb.
    for nm, h, M, g, x, got in (("Apollo 16, ship at 69 km", 36.1e3, 4.08, 31.6, 32.9, 134), ("Apollo 16, ship at 92 km", 50.0e3, 5.45, 25.9, 58.2, 111),
                                ("Apollo 15, ship at 79 km", 43.1e3, 4.79, 28.6, 44.9, 50)):
        p = ussa76(h)[1]
        A = 2.2 * (38.7e6 - 88 * p) / (0.7 * p * M ** 2)
        dp = boom_from(h, M, g, 0.65 * math.sqrt(A) / (1.3 * math.sqrt(A)) ** 0.25)
        info("climb of " + nm + ": plume area; rise (measured); duration; heard at", "%.0f m2; %.0f Pa (%d); %.1f s; %.0f km" % (A, dp[0], got, dp[1], x + dp[2] / 1e3))
    r, R = 0.946, 2.03
    size = 0.46 * math.sqrt(math.pi) * r / (R - math.sqrt(R * R - r * r)) ** 0.25
    for h, M, g in ((25e3, 4.0, -60.0), (15e3, 1.3, -75.0)):
        dp = boom_from(h, M, g, size)
        info("Mercury-size capsule falling, %g km, Mach %g" % (h / 1e3, M), "no boom reaches the ground" if dp is None else "%.0f Pa, %.2f s" % dp[:2])


def ringsail_checks():
    D, cds = 84.2 * FT, 4080 * FT ** 2                         # Gemini: 84.2 ft; 4,080 and, reefed, 520 ft2 of drag area
    old = dict(reefed=(8.0, 1.0, 1.1), full=(8.0, 1.0, 1.1))
    for label, kw in (("numbers of one opened at once", old), ("own numbers", {})):
        r = [ringsail(q * PSF, w * LB, D, cds, 520 / 4080, 8.0, 10000 * FT, **kw) for q, w, _, _ in GEMINI]
        ge = [[a[i] / (b[2 + i] * LBF) for a, b in zip(r, GEMINI)] for i in (0, 1)]
        c = [ringsail(q * PSF, w * LB, 128.8 * FT, 10540 * FT ** 2, sh, 8.0, h * FT, **kw) for q, w, _, _, h, sh in CENTURY]
        ce = [[a[i] / (b[2 + i] * LBF) for a, b in zip(c, CENTURY)] for i in (0, 1)]
        mean = [sum(k) / len(k) for k in ge + ce]
        info("loads over measured, %s: Gemini, Century" % label, *("%.2f" % k for k in mean))
    info("single drops, smallest and largest: Gemini, Century", *("%.2f to %.2f" % (min(k), max(k)) for k in ge + ce))
    info("q when the line is cut, Gemini from 120 lb/ft2; Century, kPa", "%.2f" % (r[2][2] / 1e3), *("%.2f" % (k[2] / 1e3) for k in c))
    case("AER-V45", "Gemini main, 18 drops: reefed load over measured", mean[0], 1.0, 0.15, kind="fit")
    case("AER-V45", "the same after the line is cut", mean[1], 1.0, 0.15, kind="fit")
    case("AER-V45", "Century main, 3 drops: reefed load over measured", mean[2], 1.0, 0.15, kind="fit")
    case("AER-V45", "the same after the line is cut", mean[3], 1.0, 0.15, kind="fit")
    # Mercury-Redstone 3: 63 ft, 1,051 kg, 2.5 kPa at 10,000 ft; the capsule adds 2.95 m2. Share and time of the cut are ours.
    m3, s63 = 1051.0, 0.73 * area(63 * FT)

    def mercury(q, share=0.15, cut=4.0):
        a = ringsail(q, m3, 63 * FT, s63, share, cut, 10000 * FT, extra=2.95)
        return a[0] / m3 / GN, a[1] / m3 / GN, (a[2] or q) / 1e3

    for cut in (3.0, 4.0, 6.0, 8.0):
        info("MR-3, line cut after %.0f s, share 10, 15, 22%%: loads, g; q, kPa" % cut,
             *("%.1f %.1f %.2f;" % mercury(2500.0, sh, cut) for sh in (0.10, 0.15, 0.22)))
    case("AER-V46", "Mercury-Redstone 3: larger of the two opening loads", max(mercury(2500.0)[:2]), 4.0, 0.10, "g", kind="fit")
    rated = mercury(3750.0)[0], mercury(1000.0, cut=0.0)[1]
    info("MR-3 rated loads, 3.75 kPa reefed and 1 kPa for the second stage, g", *("%.2f" % x for x in rated))
    info("1.5 times these, g", *("%.2f" % (1.5 * x) for x in rated))
    info("the reefed load reaches 1.5 times its rated load at, kPa",
         "%.2f" % next(q / 1e3 for q in range(3750, 12000, 10) if mercury(q)[0] >= 1.5 * rated[0]))
    info("MR-3, line cut after 1 and 2 s: loads, g; q, kPa", *("%.1f %.1f %.2f;" % mercury(2500.0, cut=c) for c in (1.0, 2.0)))
    info("from 3.0 kPa, line cut after 4 and 8 s: loads, g; q, kPa", *("%.1f %.1f %.2f;" % mercury(3000.0, cut=c) for c in (4.0, 8.0)))
    # Settings that the player leaves alone: 15%, cut after 8 s or the filling time, rated for 1.5 times the plan or the limit
    def flat(x, X, Y):
        return _lin(min(max(x, X[0]), X[-1]), X, Y)

    for m, D, ex in ((1000.0, 19.0, 2.95), (5000.0, 26.0, 12.0), (12000.0, 48.0, 25.0), (20000.0, 56.0, 38.0)):
        cds, out = flat(D, (20, 26, 39), (0.73, 0.80, 0.88)) * area(D), []
        for q in (2000.0, 3000.0, 4000.0, 5000.0):
            for least in (0.0, RING_REEFED[0] * D / math.sqrt(2 * q / ussa76(3048.0)[2])):
                a = ringsail(q, m, D, cds, 0.15, max(8.0, least), 3048.0, extra=ex)
                r1 = ringsail(min(1.5 * q, 1e3 * flat(D, (9, 26, 56), (12, 5.8, 3.8))), m, D, cds, 0.15, 8.0, 3048.0, extra=ex)[0]
                r2 = ringsail(min(1.5 * a[2], 1e3 * flat(D, (20, 39), (1.0, 0.5))), m, D, cds, 0.15, 0.0, 3048.0, extra=ex)[1]
                out.append(max(a[0] / r1, a[1] / r2))
        info("%.0f kg on %.0f m from 2, 3, 4, 5 kPa: load over rated, cut after 8 s" % (m, D), *("%.2f" % x for x in out[::2]))
        info("   the same, cut after 8 s or the filling time", *("%.2f" % x for x in out[1::2]))


def main():
    print(__doc__.split("\n")[0])
    # ------------------------------------------------------------------ analytic
    head("Atmospheres")
    # densities as printed beside the altitudes in NASA TM 102652 (its own atmosphere differs above 50 km)
    for z, r in ((30e3, 1.8410e-2), (36e3, 7.2579e-3), (42e3, 2.9948e-3), (48e3, 1.3167e-3)):
        case("AER-V1", "US1976 density at %.0f km" % (z / 1e3), ussa76(z)[2], r, 1e-3, "kg/m3")
    info("US1976 at the 86 km joint: density, temperature", "%.4g kg/m3  %.2f K" % (ussa76(85.999e3)[2], ussa76(85.999e3)[0]))
    for z, r in ((150, 2.076e-9), (200, 2.541e-10), (300, 1.916e-11), (400, 2.803e-12), (500, 5.215e-13),
                 (600, 1.137e-13), (800, 1.136e-14), (1000, 3.561e-15)):
        case("AER-V2", "Closed form against US1976 table at %d km, 1000 K" % z, bates(z * 1e3, 1000.0)[1], r, 0.05, "kg/m3")
    # ECSS-E-ST-10-04C Table G-4 (JB-2006): low F10.7 65 Ap 0, moderate 140 Ap 15, high long-term 250 Ap 45
    for nm, F, Kp, ref in (("low", 65.0, 0.0, {200: 1.47e-10, 400: 4.63e-13, 600: 1.14e-14, 800: 2.53e-15}),
                           ("moderate", 140.0, 3.0, {200: 3.17e-10, 400: 4.22e-12, 600: 2.06e-13, 800: 1.85e-14}),
                           ("high", 250.0, 4.8, {200: 4.10e-10, 400: 1.09e-11, 600: 9.82e-13, 800: 1.32e-13})):
        ts = [(t_exo(F, F, Kp, RAD(la), 0.0, RAD(15 * h)), math.cos(RAD(la))) for h in range(24) for la in range(-85, 90, 10)]
        ws = sum(w for _, w in ts)
        info("%s activity: global mean T_exo" % nm, "%.0f K" % (sum(T * w for T, w in ts) / ws))
        for z, r in ref.items():
            case("AER-V3", "%s activity density at %d km, global mean" % (nm, z), sum(bates(z * 1e3, T)[1] * w for T, w in ts) / ws, r, 0.30, "kg/m3")
    case("AER-V4", "Titan pressure at 44 km", TITAN.p(44e3), 11500.0, 0.05, "Pa", kind="prov")
    case("AER-V4", "Titan pressure at 250 km", TITAN.p(250e3), 30.0, 0.05, "Pa", kind="prov")
    for z, r in ((50, 1.594), (70, 0.0839), (90, 1.151e-3)):
        case("AER-V5", "Venus density at %d km" % z, VENUS(z * 1e3)[0], r, 0.05, "kg/m3", kind="prov")

    head("Integrator and closed-form checks")
    # Allen-Eggers: straight-line ballistic entry, exponential atmosphere, no gravity
    H, rho0, V0, g0, B = 7000.0, 1.4, 7000.0, RAD(30), 200.0
    def ae(dt):
        """Velocity error against V = V0 exp(-(rho - rho_start) H / (2 B sin g)) at 20 km."""
        z, V = 120e3, V0
        f = lambda z, V: (-V * math.sin(g0), -0.5 * rho0 * math.exp(-z / H) * V * V / B)
        while z > 20e3:
            a = f(z, V)
            b = f(z + dt / 2 * a[0], V + dt / 2 * a[1])
            c = f(z + dt / 2 * b[0], V + dt / 2 * b[1])
            d = f(z + dt * c[0], V + dt * c[1])
            z += dt / 6 * (a[0] + 2 * b[0] + 2 * c[0] + d[0])
            V += dt / 6 * (a[1] + 2 * b[1] + 2 * c[1] + d[1])
        return V, V0 * math.exp(-rho0 * (math.exp(-z / H) - math.exp(-120e3 / H)) * H / (2 * B * math.sin(g0)))
    case("AER-V6", "Allen-Eggers speed at 20 km, 10 ms RK4", *ae(0.01), 1e-6, "m/s", kind="analytic")
    case("AER-V6", "Allen-Eggers speed at 20 km, 100 ms RK4", *ae(0.1), 1e-6, "m/s", kind="analytic")
    sph = [(1 - math.cos(math.pi * i / 90), math.sin(math.pi * i / 90)) for i in range(91)]
    s = 8.0
    for tr in (1.0, 0.3):  # wall temperature over gas temperature
        ex = (2 * s * s + 1) / (math.sqrt(math.pi) * s ** 3) * math.exp(-s * s) + (4 * s ** 4 + 4 * s * s - 1) / (2 * s ** 4) * math.erf(s) + 2 * math.sqrt(math.pi * tr) / (3 * s)
        case("AER-V7", "Free-molecular sphere drag, panels vs closed form, Tw/T %.1f" % tr, body(sph, 0, free_mol(s, tr))[2], ex, 1e-3, kind="analytic")
    c0, c1, c4 = (body(sph, 0, free_mol(s, tr))[2] for tr in (0.0, 1.0, 4.0))
    info("sphere at s=8: value at Tw=0, slope with sqrt(Tw/T), linearity error at Tw/T=4", "%.4f %.4f %.1e" % (c0, c1 - c0, c4 - c0 - 2 * (c1 - c0)))
    case("AER-V7", "Newtonian sphere drag, panels vs closed form", body(sph, 0, newton(2.0))[2], 1.0, 1e-3, kind="analytic")
    qf, kf, rcf, tf = 1e5, 0.5, 280 * 1300.0, 60.0
    o = ablate(None, 0.10, lambda t: None if t > tf + 1e-9 else (qf, 0, 1, 1), const=(kf, rcf), N=24)
    case("AER-V8", "Constant-flux slab, surface temperature rise, 24 cells", o["Tend"] - 290.0,
         2 * qf / kf * math.sqrt(kf / rcf * tf / math.pi), 0.02, "K", kind="analytic")

    # ------------------------------------------------------------------ component
    head("Aerodynamics")
    worst3, worst5, worstN = 0, 0, 0
    for M in (1.5, 2, 3, 5, 10):
        for th in (5, 10, 15, 20, 30):
            ex = cone_cp(M, th)
            fit = (0.083 + 0.096 / M ** 2) * (th / 10) ** 1.69
            nw = 2 * math.sin(RAD(th)) ** 2
            if M <= 3:
                worst3 = max(worst3, abs(fit / ex - 1))
            if M == 5:
                worst5 = max(worst5, abs(fit / ex - 1))
            if M >= 5:
                worstN = max(worstN, abs(nw / ex - 1))
                info("panel rule 2 sin^2 over exact cone, Mach %g, %d deg" % (M, th), "%.2f" % (nw / ex))
            if M in (2, 5) and th in (10, 20):
                info("cone %d deg, Mach %g: exact, correlation, 2 sin^2" % (th, M), "%.4f" % ex, "%.4f" % fit, "%.4f" % nw)
    case("AER-V11", "Cone correlation, worst ratio to exact, Mach 1.5 to 3", 1 + worst3, 1.0, 0.10, kind="fit")
    case("AER-V11", "Cone correlation, worst ratio to exact, Mach 5", 1 + worst5, 1.0, 0.10)
    case("AER-V11", "Panel rule on slender cones, 5 to 30 deg, Mach 5 to 10", 1 - worstN, 1.0, 0.10)
    CPM = 1.90
    msl = body(sphere_cone(1.125, 2.25, 70), 16.0, newton(CPM))
    ld_msl = abs(msl[3]) / msl[2]
    case("AER-V12", "MSL trim L/D at 16 deg, against the design value", ld_msl, 0.24, 0.05)
    apo = body(capsule_cap(4.694, 1.956, 0.196), 20.0, newton(CPM))
    case("AER-V12", "Apollo L/D at 20 deg", abs(apo[3]) / apo[2], 0.30, 0.05)
    info("MSL CA, CD at 16 deg", "%.3f %.3f" % (msl[0], msl[2]))
    info("Apollo CA, CD, CL at 20 deg", "%.3f %.3f %.3f" % (apo[0], apo[2], abs(apo[3])))
    cd_mpf = body(sphere_cone(0.6638, 1.325, 70), 0, newton(CPM))[2]
    cd_sd = body(sphere_cone(0.2286, 0.4135, 59.5), 0, newton(CPM))[2]
    cd_huy = body(sphere_cone(1.25, 1.35, 60), 0, newton(CPM))[2]
    info("zero-angle CD: Pathfinder, Stardust, Huygens", "%.3f %.3f %.3f" % (cd_mpf, cd_sd, cd_huy))
    # Mercury capsule, blunt end first. Drawing in NASA TM X-629: 74.50 in across, cap 9.20 in deep.
    rb, hc = 37.25, 9.20
    rc = (rb * rb + hc * hc) / (2 * hc)
    cd_merc = body([(rc * (1 - math.cos(t)), rc * math.sin(t)) for t in [math.asin(rb / rc) * i / 40 for i in range(41)]], 0.0, newton(CPM))[2]
    info("Mercury: cap radius in, zero-angle CD", "%.1f  %.3f" % (rc, cd_merc))
    for M in (2.0, 3.0, 4.5):  # the flight's supersonic points run from Mach 2.4 to 4.7, the average is 1.55
        case("AER-V42", "Mercury capsule drag coefficient, Mach %g" % M, blunt_cd(cd_merc)(M), 1.55, 0.10)
    # Wind-tunnel drag of the reentry configuration at zero angle, faired curve of figure 22 in NASA TM X-491
    TUN = ((0.5, 1.02), (0.7, 1.10), (0.8, 1.15), (0.9, 1.23), (1.0, 1.29), (1.1, 1.33), (1.2, 1.35), (1.4, 1.40), (1.6, 1.44),
           (2.0, 1.50), (3.0, 1.555), (4.0, 1.58), (6.0, 1.58), (10.0, 1.58), (14.0, 1.58))
    for M, cd in TUN:
        if M in (0.5, 0.8, 1.0, 1.2, 2.0, 4.0, 10.0):
            case("AER-V44", "Mercury capsule, law against wind tunnel, Mach %g" % M, blunt_cd(cd_merc)(M), cd, 0.10)
    info("Mercury correction ratio, tunnel over law", ", ".join("%g: %.2f" % (M, cd / blunt_cd(cd_merc)(M)) for M, cd in TUN))
    # Atlas-Centaur drawn as a plain cone and cylinder: 10 ft across, 113 ft long, 16 ft nose cone. Friction, nose and
    # base of AER-M8, the whole base counted. Reference: total and base coefficient read from figures 2-5 and 2-6 of
    # GD/C-BTD65-089, on 78.5 sq ft. The heights only set the Reynolds number and are typical ones for an ascent.
    d, Lb, Ln = 3.048, 34.44, 4.87
    S, th, fin = area(d), math.degrees(math.atan(d / 2 / Ln)), Lb / d
    wet = (math.pi * d * (Lb - Ln) + math.pi * d / 2 * math.hypot(Ln, d / 2)) / S

    def build_up(M, z, half_re=1.0):
        rho, a, T = earth(z)[:3]
        Re = half_re * rho * M * a * Lb * (T + 110.4) / (1.458e-6 * T ** 1.5)
        fr = 0.455 / (math.log10(Re) ** 2.58 * (1 + 0.144 * M * M) ** 0.65) * wet * (1 + 60 / fin ** 3 + 0.0025 * fin if M < 1 else 1)
        nose = cone_cp(1.5, th) * nose_rise(M) if M < 1.5 else cone_cp(M, th)
        return fr, nose, 0.12 + 0.13 * M * M if M < 1 else min(0.25 / M, 2 / (1.4 * M * M))
    for M, z, tot, bas in ((0.6, 4e3, 0.32, 0.095), (1.1, 9e3, 0.81, 0.145), (2.0, 17e3, 0.47, -0.06), (3.0, 25e3, 0.325, -0.08), (5.0, 40e3, 0.25, -0.08)):
        fr, nose, base = build_up(M, z)
        case("AER-V43", "Atlas-Centaur axial coefficient, plain body, Mach %g" % M, fr + nose + base, tot, 0.10)
        info("  friction, nose, base; without base, flight without base; flight base", "%.3f %.3f %.3f; %.3f %.3f; %+.3f; total at half the Reynolds number %.3f"
             % (fr, nose, base, fr + nose, tot - bas, bas, sum(build_up(M, z, 0.5))))
    for kn in (1e-3, 1e-2, 1e-1, 1, 10):
        info("bridging weight at Kn %g" % kn, "%.4f" % bridge(kn))

    head("Heating")
    import statistics
    pick = lambda ok: [math.log(q_ts_earth(d, v * 1e3, R) / (SH[d][v][i] * 1e6)) for d in SH_D
                       for v in SH[d] if 10 <= v <= 16 for i, R in enumerate(SH_R) if ok(d, R)]
    e = pick(lambda d, R: True)
    case("AER-V13", "Tauber-Sutton over the table, 10 to 16 km/s, mean", math.exp(statistics.mean(e)), 1.0, 0.30)
    case("AER-V13", "Tauber-Sutton over the table, 10 to 16 km/s, worst", math.exp(max(max(e), -min(e))), 1.0, 0.30)
    e = pick(lambda d, R: 6e-5 < d < 1e-3 and R <= 2.3)
    info("the same inside the formula's range (6.7e-5 to 6.3e-4 kg/m3, up to 2.3 m): mean, worst", "%.3f %.3f" % (math.exp(statistics.mean(e)), math.exp(max(max(e), -min(e)))))
    # Tauber TP-2914 eqs. 46, 48, 56: continuity of the turbulent fits at 3,960 m/s for a wall at 555 K
    lo_, hi_ = (3.72e-4 * 3960 ** 3.37 * math.cos(ph) ** 1.776, 2.45e-5 * 3960 ** 3.7 * math.cos(ph) ** 2.096) if (ph := RAD(10.0)) else (0, 0)
    info("turbulent plate fits at 3,960 m/s, low-speed over high-speed, 10 deg", "%.3f" % (lo_ / hi_))

    head("Plasma")
    T, eps, ne = shock_ne(7650.0, 7e-5)
    info("RAM-C II, 71 km, 7.65 km/s: T2, eps, ne", "%.0f K" % T, "%.4f" % eps, "%.2e /m3" % ne)

    head("Parachutes")
    S0 = area(21.35)
    asp = [(494.9, 32387, 1.77, 0.51), (746.5, 50491, 1.97, 0.46), (1020.1, 67369, 1.85, 0.41)]  # q Pa, lbf, Mach, s
    ck = [f * 4.4482216 / (q * S0) for q, f, _, _ in asp]
    cbar = sum(ck) / 3
    info("ASPIRE flights: peak load / (q S0), mean", *("%.3f" % c for c in ck + [cbar]))
    case("AER-V15", "MSL peak opening load with the ASPIRE mean", cbar * 493.67 * S0 / 1e3, 34580 * 4.4482216e-3, 0.10, "kN")
    info("ASPIRE inflation distance / D0 at 317 m/s sound speed", *("%.1f" % (M * 317 * ti / 21.35) for _, _, M, ti in asp))

    ringsail_checks()
    seat_checks()

    print("   info  log10 electron density (1/m3) behind a normal shock; columns 4 to 13 km/s")
    for lr in (-6, -5, -4, -3, -2):
        print("         rho 1e%d " % lr, " ".join("%6.2f" % math.log10(shock_ne(v * 1e3, 10.0 ** lr)[2]) for v in range(4, 14)))

    # ------------------------------------------------------------------ missions
    head("Stardust")
    EARTH.atm = earth
    sd = fly(EARTH, 41.0, -125.0, 12900.0, -8.2, 105.0, 46.0, area(0.827), blunt_cd(cd_sd),
             rn=0.2286, r0=6503140.0, stop=lambda I: 1.23 - I["M"])
    case("AER-V20", "Stardust peak deceleration", sd["gmax"], 32.89, 0.10, "g")
    case("AER-V20", "Stardust time to Mach 1.23 (drogue)", sd["t"], 137.9, 0.02, "s")
    case("AER-V20", "Stardust altitude at Mach 1.23", sd["h"] / 1e3, 31.03, 0.05, "km")
    info("Stardust peak conv, rad, total W/cm2", *("%.0f" % (sd[k] / 1e4) for k in ("qc", "qr", "qt")))
    info("Stardust loads conv, rad J/cm2", "%.0f %.0f" % (sd["Qc"] / 1e4, sd["Qr"] / 1e4))
    info("Stardust peak heating at", "%.1f km, %.0f m/s relative" % (sd["hqt"] / 1e3, sd["Vqt"]))
    rec = sd["rec"]

    def hist(t):
        if t > 230:
            return None
        if t >= rec[-1][0]:
            return 0.0, 0.0, 4e5, 1e4
        i = min(int(t), len(rec) - 2)
        w = t - rec[i][0]
        g = lambda j: rec[i][j] * (1 - w) + rec[i + 1][j] * w
        return g(6), g(7), 0.5 * g(2) ** 2 + 3e5, g(8) * g(2) ** 2 + 10
    ab = ablate(PICA_LIKE, 0.0582, hist)
    case("AER-V16", "Stardust stagnation recession", ab["s"] * 1e3, 5.7, 0.20, "mm", kind="fit")
    info("Stardust wall peak, back face, char depth", "%.0f K  %.0f K  %.1f mm" % (ab["Tw"], ab["Tback"], ab["char"] * 1e3))
    ab2 = ablate(PICA_LIKE, 0.0582, hist, dt=0.025, N=48)
    info("same, 48 cells and 25 ms: recession, wall peak", "%.2f mm  %.0f K" % (ab2["s"] * 1e3, ab2["Tw"]))

    head("Apollo 11")
    ra = r_eff(4.694, 1.956)
    info("Apollo effective nose radius", "%.2f m" % ra)
    apo_cd, apo_ld = apo[2], abs(apo[3]) / apo[2]

    def ap(phi, dt, rn=ra):
        b = lift_up_then(phi, lambda I: I["hd"] + 213.4 if I["g"] > 1 else -1.0, 25.0)
        return fly(EARTH, -3.19, 171.96, 11032.05, -6.48, 50.18, 5486.0, area(3.912), blunt_cd(apo_cd), 0.30, rn=rn, h0=121920.0,
                   bank=b, stop=lambda I: 7315 - I["h"], dt=dt, tmax=1500)
    phi = bisect_fixed(lambda p: ap(p, 0.1)["range"] - 2772e3, 50.0, 80.0, 12)
    a11 = ap(phi, 0.1)
    for nm, x in (("effective radius 3.62 m", a11), ("cap radius 4.69 m", ap(phi, 0.1, 4.694))):
        info("Apollo 11 peak total, its conv and rad parts, " + nm, "%.0f  %.0f  %.0f W/cm2 at %.0f m/s, t %.0f s" % (x["qt"] / 1e4, x["qtc"] / 1e4, x["qtr"] / 1e4, x["Vqt"], x["tqt"]))
    info("Apollo 11 constant bank, range km, time s, h km", "%.2f deg" % phi, "%.0f" % (a11["range"] / 1e3), "%.0f" % a11["t"], "%.1f" % (a11["h"] / 1e3))
    case("AER-V21", "Apollo 11 peak deceleration", a11["gmax"], 6.56, 0.10, "g")
    case("AER-V21", "Apollo 11 peak heating", a11["qt"] / 1e4, 286 * 1.13565, 0.20, "W/cm2")
    case("AER-V21", "Apollo 11 heat load", (a11["Qc"] + a11["Qr"]) / 1e4, 26482 * 1.13565, 0.10, "J/cm2")
    # When the bank starts: once the sink rate has eased to 213.4 m/s. Compared with a start just after the peak.
    seen = []

    def ap2(phi, late):
        top = [0.0]

        def past_peak(I):
            top[0] = max(top[0], I["g"])
            return 1.0 if top[0] > 1 and I["g"] < 0.999 * top[0] else -1.0
        b = lift_up_then(phi, past_peak if late else lambda I: I["hd"] + 213.4 if I["g"] > 1 else -1.0, 25.0)
        adv = b.advance
        b.advance = lambda t: (seen.append(t), adv(t))
        return fly(EARTH, -3.19, 171.96, 11032.05, -6.48, 50.18, 5486.0, area(3.912), blunt_cd(apo_cd), 0.30, rn=ra, h0=121920.0,
                   bank=b, stop=lambda I: 7315 - I["h"], dt=0.1, tmax=1500)
    phi2 = bisect_fixed(lambda p: ap2(p, True)["range"] - 2772e3, 50.0, 85.0, 12)
    for nm, ph, late in (("as flown here", phi, False), ("just after the peak", phi2, True)):
        seen.clear()
        x = ap2(ph, late)
        info("Apollo 11 bank started " + nm + ": bank, start, peak at, g, heat load", "%.1f deg  %.1f s  %.1f s  %.2f  %.0f J/cm2"
             % (ph, seen[0], x["tg"], x["gmax"], (x["Qc"] + x["Qr"]) / 1e4))
    info("Apollo 11 conv, rad peak; loads", "%.0f %.0f W/cm2; %.0f %.0f J/cm2" % (a11["qc"] / 1e4, a11["qr"] / 1e4, a11["Qc"] / 1e4, a11["Qr"] / 1e4))

    head("Artemis I")
    ro = r_eff(6.035, 2.515)
    ori = body(capsule_cap(6.035, 2.515, 0.251), 17.0, newton(CPM))
    info("Orion CD, L/D at 17 deg from panels", "%.3f %.3f" % (ori[2], abs(ori[3]) / ori[2]))
    def ar(phi, dt, t0=83.475, rev=60.0, ld=0.25, f=0.90):
        return fly(EARTH, -25.82847, -120.08071, 36062.6568 * 0.3048, -5.66367, 4.65389, 9300.0, area(5.03), blunt_cd(ori[2]), ld,
                   rn=ro, h0=121920.0, bank=lift_up_then(phi, t0, rev), stop=lambda I: max(7315 - I["h"], I["h"] - 200e3), dt=dt, tmax=2500, f=f)

    def solve(dt, n=15, **k):
        def err(p):
            o = ar(p, dt, **k)
            return (o["range"] if o["h"] < 9e3 else 2e7) - 5883e3
        p = bisect_fixed(err, 60.0, 100.0, n)
        return p, ar(p, dt, **k)
    phi, o1 = solve(0.1)
    r1 = o1["rec"]
    im = min(range(len(r1)), key=lambda i: r1[i][1] if r1[i][0] < 200 else 1e9)
    apo_h = max(r[1] for r in r1[im:])
    g1 = max(r[3] for r in r1 if r[0] < 200)
    g2 = max(r[3] for r in r1 if r[0] > 300)
    info("Artemis I bank in skip, range km, time s", "%.3f deg" % phi, "%.0f" % (o1["range"] / 1e3), "%.1f" % o1["t"])
    case("AER-V22", "Artemis I skip apogee (fixed by the range match)", apo_h / 1e3, 287.4 * 0.3048, 0.05, "km", kind="fit")
    case("AER-V22", "Artemis I entry interface to 7.3 km", o1["t"], 950.125, 0.02, "s")
    base = ar(phi, 0.05)["range"]
    for h_ in (1.0, 0.5, 0.1):
        x = ar(phi, h_)
        info("Artemis I, same bank, %.2f s steps: range and time less those at 0.05 s" % h_, "%+.1f km" % ((x["range"] - base) / 1e3), "t %.1f" % x["t"])
    info("Artemis I range change per degree of bank", "%.0f km" % ((ar(phi - 0.1, 0.1)["range"] - ar(phi + 0.1, 0.1)["range"]) / 0.2 / 1e3))
    info("Artemis I range change per second of bank onset", "%.0f km" % ((ar(phi, 0.1, 83.525)["range"] - ar(phi, 0.1, 83.425)["range"]) / 0.1 / 1e3))
    for nm, k in (("reversals every 90 s", dict(rev=90.0)), ("lift-to-drag 0.2375", dict(ld=0.2375)), ("density 15% low", dict(f=0.85))):
        p, x = solve(0.25, 13, **k)
        info("Artemis I with " + nm + ", range matched again: time", "%.1f s" % x["t"])
    info("Artemis I peak g first and second", "%.2f %.2f" % (g1, g2))
    info("Artemis I peak heat, conv/rad load", "%.0f W/cm2 %.0f %.0f J/cm2" % (o1["qt"] / 1e4, o1["Qc"] / 1e4, o1["Qr"] / 1e4))

    head("Mars entries")
    MARS = Planet(MU_MARS, J2_MARS, RE_MARS, F_MARS, W_MARS, mars_atm(142.0, lat=23.0), KSG_MARS)
    mp = fly(MARS, 23.0, 344.0, 7264.2, -14.0614, 253.0, 585.3, area(2.65), blunt_cd(cd_mpf), rn=0.6638, r0=3522.2e3,
             stop=lambda I: I["t"] - 171.4)
    case("AER-V23", "Pathfinder peak deceleration", mp["gmax"], 15.9, 0.10, "g", kind="prov")
    info("Pathfinder at 171.4 s: h, V, M, q", "%.1f km %.0f m/s %.2f %.0f Pa" % (mp["h"] / 1e3, mp["V"], mp["M"], mp["q"]))
    info("Pathfinder peak conv W/cm2", "%.0f" % (mp["qc"] / 1e4))
    # The published speed is relative to the planet. The paper gives no frame for the flight path angle and no datum for
    # the altitude. We take the angle as inertial and the altitude above the reference ellipsoid.
    ge, we = RAD(15.474), 7.088218e-5 * 3522.02e3 * math.cos(RAD(3.9))
    vi = we * math.cos(ge) + math.sqrt((we * math.cos(ge)) ** 2 + 5845.4 ** 2 - we ** 2)

    def ms(phi, dt, warm=0.0, late=None, rel=False):
        """Constant bank phi, or with late set, a bank that moves linearly in speed from phi to late (deg)."""
        size = lambda V: phi if late is None else phi + (late - phi) * min(max((5000 - V) / 4100, 0), 1)
        sgn = (1, 1, -1, 1, -1)
        b = Bank(lambda k, I: sgn[k] * RAD(80.3 if k == 0 else 71.7 if k == 1 else size(I["V"]) if I["V"] > 900 else 0.0),
                 (45.875, 72.875, 93.875, 123.375))
        MARS.atm = mars_atm(150.6, warm=warm, lat=-4.2)
        return fly(MARS, -3.9, 126.7, 5845.4 if rel else vi, -15.474, 93.2, 3152.5, 15.904, blunt_cd(msl[2]), ld_msl, rn=1.125, r0=3522.02e3,
                   relative=rel, bank=b, stop=lambda I: 1.757 - I["M"], dt=dt, tmax=600)
    phi = bisect_fixed(lambda p: ms(p, 0.1)["range"] - 627.0e3, 30.0, 70.0, 12)
    m1 = ms(phi, 0.1)
    info("MSL inertial speed; bank solved for range; range km", "%.1f m/s  %.2f deg  %.1f" % (vi, phi, m1["range"] / 1e3))
    case("AER-V24", "MSL peak deceleration", m1["gmax"], 12.609, 0.10, "g")
    case("AER-V24", "MSL time to Mach 1.757", m1["t"], 259.1, 0.02, "s")
    case("AER-V24", "MSL altitude at Mach 1.757", m1["h"] / 1e3, 7.543, 0.10, "km")
    case("AER-V24", "MSL dynamic pressure at Mach 1.757", m1["q"], 493.67, 0.10, "Pa")
    info("MSL peak conv W/cm2, peak q Pa", "%.0f %.0f" % (m1["qc"] / 1e4, m1["qmax"]))
    phw = bisect_fixed(lambda p: ms(p, 0.2, 15.0)["range"] - 627.0e3, 30.0, 70.0, 10)
    m2 = ms(phw, 0.2, 15.0)
    info("MSL with air 15 K warmer: g, t, h, q", "%.2f  %.0f s  %.2f km  %.0f Pa" % (m2["gmax"], m2["t"], m2["h"] / 1e3, m2["q"]))

    phr = bisect_fixed(lambda p: ms(p, 0.2, rel=True)["range"] - 627.0e3, 30.0, 80.0, 10)
    m4 = ms(phr, 0.2, rel=True)
    info("MSL with the entry angle read as relative: bank, g, t, h, q", "%.1f deg  %.2f  %.0f s  %.2f km  %.0f Pa" % (phr, m4["gmax"], m4["t"], m4["h"] / 1e3, m4["q"]))
    phl = bisect_fixed(lambda p: ms(p, 0.2, late=20.0)["range"] - 627.0e3, 30.0, 85.0, 10)
    m3 = ms(phl, 0.2, late=20.0)
    info("MSL with bank easing to 20 deg: start bank, g, t, h, q", "%.1f deg  %.2f  %.0f s  %.2f km  %.0f Pa" % (phl, m3["gmax"], m3["t"], m3["h"] / 1e3, m3["q"]))

    head("Huygens")
    TI = Planet(8.97813710e12, 0.0, 2574.76e3, 0.0, 4.5607e-6, lambda z, f: TITAN(min(z, 1299e3), f), KSG_EARTH)
    hu = fly(TI, -10.0, 0.0, 6040.0, -65.4, 90.0, 318.0, area(2.7), blunt_cd(cd_huy), rn=1.25, h0=1270e3, stop=lambda I: 1.5 - I["M"])
    info("Huygens peak g, Mach 1.5 at", "%.1f g  %.0f s  %.1f km  %.0f W/cm2 conv" % (hu["gmax"], hu["t"], hu["h"] / 1e3, hu["qc"] / 1e4))
    case("AER-V25", "Huygens entry interface to Mach 1.5", hu["t"], 268.0, 0.02, "s")
    h, V, t = hu["h"], hu["V"], 0.0
    while h > 0:
        dt = 0.02 if t < 60 or 899 < t < 960 else 0.5
        r = TITAN(h)[0]
        cds = (cd_huy * area(2.7) if t < 2.5 else 0) + (0.55 * area(8.30) if 2.5 <= t < 900 else 0) \
            + (0.55 * area(3.03) if t >= 900 else 0) + (0.9 * area(1.30) if t >= 32.5 else 0)
        m = 318.0 if t < 32.5 else 318.0 - 79.0 - 11.4
        V = (V + TI.mu / (TI.re + h) ** 2 * dt) / (1 + 0.5 * r * V * cds / m * dt)
        h -= V * dt
        t += dt
    case("AER-V25", "Huygens descent time under parachutes", t, 8870.0, 0.02, "s")
    case("AER-V25", "Huygens landing speed", V, 5.0, 0.10, "m/s")

    head("Giant planets")
    jup = GiantAtm(JUP_T, lat=6.5, g=1.5, **JUP)
    norot = GiantAtm(JUP_T, lat=6.5, g=1.5, **dict(JUP, w=0.0, J2=0.0))
    for z, r in ((100e3, 1.23e-3), (200e3, 2.16e-5)):
        case("AER-V36", "Jupiter density at %d km above 1 bar" % (z / 1e3), jup(z)[0], r, 0.10, "kg/m3", "without rotation and J2 %.3g" % norot(z)[0])
    info("Jupiter density at 300 and 400 km; flight 3.05e-7, 9.92e-9", "%.3g  %.3g" % (jup(300e3)[0], jup(400e3)[0]))
    for nm, d in (("Jupiter", JUP), ("Saturn", SAT)):
        r1, g0 = d["a"], d["mu"] / d["a"] ** 2
        info("%s equator at 1 bar: GM/r2, felt, ratio" % nm, "%.2f  %.2f  %.3f" % (g0, g_eff(d["mu"], r1, 0.0, d["J2"], r1, d["w"]), g_eff(d["mu"], r1, 0.0, d["J2"], r1, d["w"]) / g0))
    for nm, T1, x in (("Jupiter", 166, .136), ("Saturn", 134, .0325), ("Uranus", 76, .15), ("Neptune", 72, .15)):
        info("gamma of hydrogen-helium at 1 bar and at 160 K, %s" % nm, "%.2f  %.2f" % (gamma_h2he(T1, x), gamma_h2he(160.0, x)))
    JP = Planet(JUP["mu"], JUP["J2"], JUP["a"], 1 - JUP["b"] / JUP["a"], JUP["w"], jup, 6.56e-5)
    cd_gp = body(sphere_cone(0.222, 0.6315, 44.86), 0, newton(CPM))[2]
    sh = lambda V: 1 - min(max((V / 47.4e3) ** 2, 0.0), 1.0)  # share of the kinetic energy spent
    dm = lambda V: (1 - 0.0777 * sh(V)) / (1 - 88.9 / 337.0 * sh(V))  # area 1.263 to 1.213 m across, mass 337 to 248.1 kg
    gp = fly(JP, 6.5, 0.0, 47406.0, -8.4, 90.0, 337.0, area(1.263), blunt_cd(cd_gp), rn=0.222, h0=450e3, relative=True, dt=0.05,
             dm=dm, stop=lambda I: 6352.0 - I["V"])
    g1 = fly(JP, 6.5, 0.0, 47406.0, -8.4, 90.0, 337.0, area(1.263), blunt_cd(cd_gp), rn=0.222, h0=450e3, relative=True, dt=0.05, stop=lambda I: 6352.0 - I["V"])
    def at_h(o, h):
        q = o["rec"]
        i = next(i for i in range(len(q) - 1) if q[i][1] > h >= q[i + 1][1])
        w = (q[i][1] - h) / (q[i][1] - q[i + 1][1])
        return [a + w * (b - a) for a, b in zip(q[i], q[i + 1])]
    A, B = at_h(gp, 110e3), at_h(gp, 100e3)
    info("Galileo CD; peak g; same with constant mass", "%.3f  %.0f  %.0f" % (cd_gp, gp["gmax"], g1["gmax"]))
    case("AER-V36", "Galileo probe mean deceleration, 110 to 100 km", (A[2] - B[2]) / (B[0] - A[0]) / GN, (34296 - 28440) / (58.19 - 55.52) / GN, 0.10, "g")
    case("AER-V36", "Galileo probe time from 450 km to 6.352 km/s", gp["t"], 74.55, 0.02, "s")
    info("Galileo speed at 100 km, flight 28.44 km/s", "%.2f" % (B[2] / 1e3))

    weather_checks()

    head("Orbit decay: averaged against integrated")
    # 420 km, 51.6 deg, CD*A/m = 0.0085 m2/kg, moderate activity, diurnal bulge, three days
    bc, inc, a0 = 0.0085, RAD(51.6), EARTH.re + 420e3
    om = 7.292115e-5

    def rho_at(x, y, z):
        r = math.sqrt(x * x + y * y + z * z)
        h = r - EARTH.re * (1 - EARTH.f * z * z / (r * r))
        T = t_exo(150.0, 150.0, 2.0, math.asin(z / r), 0.0, math.atan2(y, x))
        return bates(h, T)[1]

    def acc(s):
        x, y, z, u, v, w = s
        r2 = x * x + y * y + z * z
        r = math.sqrt(r2)
        c, k, q = -EARTH.mu / (r2 * r), 1.5 * EARTH.J2 * EARTH.mu * EARTH.re ** 2 / (r2 * r2 * r), 5 * z * z / r2
        a, b = u + om * y, v - om * x
        d = 0.5 * rho_at(x, y, z) * bc * math.sqrt(a * a + b * b + w * w)
        return u, v, w, c * x - k * x * (1 - q) - d * a, c * y - k * y * (1 - q) - d * b, c * z - k * z * (3 - q) - d * w

    def energy_a(s):
        """Semi-major axis from energy including the J2 potential."""
        r = math.sqrt(s[0] ** 2 + s[1] ** 2 + s[2] ** 2)
        e = 0.5 * (s[3] ** 2 + s[4] ** 2 + s[5] ** 2) - EARTH.mu / r \
            * (1 - 0.5 * EARTH.J2 * (EARTH.re / r) ** 2 * (3 * (s[2] / r) ** 2 - 1))
        return -EARTH.mu / (2 * e)
    v0 = math.sqrt(EARTH.mu / a0)
    s = [a0, 0.0, 0.0, 0.0, v0 * math.cos(inc), v0 * math.sin(inc)]
    e0, dt, n = energy_a(s), 20.0, int(3 * 86400 / 20)
    # sample one drag-free orbit: position and speed at 48 equal time steps
    s1, per, smp = s[:], 2 * math.pi * math.sqrt(a0 ** 3 / EARTH.mu), []
    bc_keep, h1 = bc, per / 48
    for _ in range(48):
        smp.append(s1)
        bc = 0.0
        k1 = acc(s1)
        k2 = acc([a + h1 / 2 * b for a, b in zip(s1, k1)])
        k3 = acc([a + h1 / 2 * b for a, b in zip(s1, k2)])
        k4 = acc([a + h1 * b for a, b in zip(s1, k3)])
        s1 = [a + h1 / 6 * (p + 2 * q + 2 * u + w) for a, p, q, u, w in zip(s1, k1, k2, k3, k4)]
        bc = bc_keep
    for _ in range(n):
        k1 = acc(s)
        k2 = acc([a + dt / 2 * b for a, b in zip(s, k1)])
        k3 = acc([a + dt / 2 * b for a, b in zip(s, k2)])
        k4 = acc([a + dt * b for a, b in zip(s, k3)])
        s = [a + dt / 6 * (p + 2 * q + 2 * u + w) for a, p, q, u, w in zip(s, k1, k2, k3, k4)]
    da_num = energy_a(s) - e0
    aa, node, tt, step = a0, 0.0, 0.0, 6 * 3600.0
    while tt < 3 * 86400 - 1:
        nn, rate = math.sqrt(EARTH.mu / aa ** 3), 0.0
        nd = -1.5 * nn * EARTH.J2 * (EARTH.re / aa) ** 2 * math.cos(inc)
        cn, sn, k = math.cos(node + nd * step / 2), math.sin(node + nd * step / 2), aa / a0
        for x, y, z, u, v, w in smp:
            vr2 = (u + om * y) ** 2 + (v - om * x) ** 2 + w * w
            rate += rho_at(k * (x * cn - y * sn), k * (x * sn + y * cn), k * z) * vr2 * math.sqrt(u * u + v * v + w * w) / 48
        aa -= rate * bc * aa * aa / EARTH.mu * step
        node += nd * step
        tt += step
    case("AER-V9", "Three-day decay, 6 h averaged step vs integration", aa - a0, da_num, 0.03, "m", kind="analytic")
    info("decay rate", "%.0f m/day" % (da_num / 3))
    cir = 0.0
    for i in range(48):
        u = 2 * math.pi * i / 48
        p = (a0 * math.cos(u), a0 * math.sin(u) * math.cos(inc), a0 * math.sin(u) * math.sin(inc))
        q = (-v0 * math.sin(u), v0 * math.cos(u) * math.cos(inc), v0 * math.cos(u) * math.sin(inc))
        cir -= rho_at(*p) * ((q[0] + om * p[1]) ** 2 + (q[1] - om * p[0]) ** 2 + q[2] ** 2) * v0 / 48 * bc * a0 * a0 / EARTH.mu * 3 * 86400
    info("the same decay sampled on a circle of constant radius", "%.1f m, %.1f%%" % (cir, 100 * (cir / da_num - 1)))

    head("Aerobraking pass, Mars: closed form against integration")
    # periapsis 110 km, apoapsis 28,000 km altitude, CD*A/m = 0.05 m2/kg, isothermal air between 105 and 160 km
    Hs, r_p, rho_p, bcm = 7000.0, 3389.5e3 + 110e3, 4.0e-8, 0.05
    r_a = 3389.5e3 + 28000e3
    ec, am = (r_a - r_p) / (r_a + r_p), 0.5 * (r_a + r_p)
    vp = math.sqrt(MU_MARS * (2 / r_p - 1 / am))
    x, y, dt, dv = [r_p, 0.0, 0.0, vp], 0.0, 0.5, 0.0
    s, nstep = [r_p, 0.0, 0.0, vp], 1200
    def fa(s, sgn):
        r = math.hypot(s[0], s[1])
        V = math.hypot(s[2], s[3])
        D = 0.5 * rho_p * math.exp(-(r - r_p) / Hs) * V * bcm
        return s[2], s[3], -MU_MARS * s[0] / r ** 3 - sgn * D * s[2], -MU_MARS * s[1] / r ** 3 - sgn * D * s[3], D * V
    for _ in range(nstep):  # outbound half; the inbound half is its mirror image to first order in the loss
        k1 = fa(s, 1)
        k2 = fa([a + dt / 2 * b for a, b in zip(s, k1)], 1)
        k3 = fa([a + dt / 2 * b for a, b in zip(s, k2)], 1)
        k4 = fa([a + dt * b for a, b in zip(s, k3)], 1)
        dv += dt / 6 * (k1[4] + 2 * k2[4] + 2 * k3[4] + k4[4])
        s = [a + dt / 6 * (p + 2 * q + 2 * u + w) for a, p, q, u, w in zip(s, k1, k2, k3, k4)]
    case("AER-V10", "Speed lost in one pass, closed form vs integration",
         0.5 * rho_p * vp * bcm * math.sqrt(2 * math.pi * Hs * r_p * (1 + ec) / ec), 2 * dv, 0.03, "m/s", kind="analytic")
    for ra_ in (28000e3, 5000e3, 1000e3, 500e3, 400e3, 200e3, 150e3):
        info("closed form over integral, apoapsis %d km" % (ra_ / 1e3), "a e / H = %.0f: %.3f" % drag_pass_ratio(ra_))

    head("Worked numbers used in the text")
    for z in (80, 100, 120, 140, 180):
        r, a_, T = earth(z * 1e3)
        mu = 1.458e-6 * T ** 1.5 / (T + 110.4)
        lam = mu / r * math.sqrt(math.pi / (2 * 287.05 * T))
        info("mean free path at %d km; Kn for 4 m; bridging weight" % z, "%.3g m  %.3g  %.3f" % (lam, lam / 4, bridge(lam / 4)))
    r = bates(1500e3, 1000.0)[1]
    info("decay at 1,500 km for 0.02 and 10 m2/kg, m/day", *("%.2g" % (r * b * math.sqrt(EARTH.mu * (6371e3 + 1500e3)) * 86400) for b in (0.02, 10)))
    for nm, p0, zz, TT_, MM, mu_, rb in (("Triton", 1.4, [0, 25, 600], [38, 50, 50], 28.0, 1.42849546e12, 1352.6e3),
                                      ("Pluto", 1.1, [0, 25, 1200], [40, 100, 70], 28.0, 8.693e11, 1188.3e3)):
        at, z = TableAtm(zz, TT_, MM, p0, mu_, rb), 5e3
        while 0.5 * at(z)[0] * mu_ / (rb + z) > 0.01:
            z += 1e3
        info("%s: height where a circular orbit has 0.01 Pa" % nm, "%.0f km" % (z / 1e3))
    for m, D in ((30.4, 0.59), (10.0, 0.41)):
        d, h, left, V = demise("titanium", m, D, 78.85e3, 7697.0, -1.5)
        case("AER-V17", "Delta II titanium sphere %.2f m, mass fraction landed" % D, left, 1.0, 0.05, "", "landing speed %.0f m/s" % V)
    for mat, m, D in (("aluminum", 5.0, 0.25), ("aluminum", 50.0, 1.0), ("aluminum", 100.0, 0.5), ("steel", 10.0, 0.4), ("titanium", 10.0, 0.4)):
        info("sphere released at 78 km: %s %.0f kg, %.2f m" % (mat, m, D), *("%s" % (round(x, 2) if not isinstance(x, bool) else x) for x in demise(mat, m, D)))
    lo, hi = 120e3, 400e3
    for _ in range(50):
        mid = 0.5 * (lo + hi)
        v = math.sqrt(EARTH.mu / (6371e3 + mid))
        lo, hi = (mid, hi) if 0.5 * earth(mid)[0] * v * v > 0.01 else (lo, mid)
    info("altitude where a circular orbit has 0.01 Pa, T_exo 1000 K", "%.0f km" % (lo / 1e3))
    for F, K in ((70, 1), (140, 3), (230, 4)):
        ts = [t_exo(F, F, K, RAD(la), 0.0, RAD(15 * h)) for h in range(24) for la in (-40, -20, 0, 20, 40)]
        tm = sum(ts) / len(ts)
        info("F10.7 %d, Kp %d: T_exo min mean max; density at 400 km" % (F, K), "%.0f %.0f %.0f K" % (min(ts), tm, max(ts)), "%.2e" % bates(400e3, tm)[1])
    for name, at in (("Mars Ls 150", mars_atm(150)), ("Mars Ls 260", mars_atm(260)), ("Mars Ls 260 storm", mars_atm(260, 1.0))):
        info("%s: p0; density at 0, 20, 40, 60, 80 km" % name, "%.0f Pa" % at.p(0), *("%.2e" % at(z * 1e3)[0] for z in (0, 20, 40, 60, 80)))

    ts = lambda K: sum(bates(210e3, t_exo(127, 127, K, RAD(la), RAD(-16), RAD(15 * h)))[1] for h in range(24) for la in (-40, -20, 0, 20, 40))
    info("210 km, F10.7 127: density at Kp 5 over Kp 2", "%.2f" % (ts(5.0) / ts(2.0)))
    station_fall()
    entry_light()
    head("Worked numbers, continued")
    # Index forecasts of SWX-M15, three days ahead at F10.7 = 150 and Kp 3
    sF = (150 - 62.5) * math.sqrt(0.26 ** 2 * (1 - math.exp(-2 * 3 / 25)) + 0.13 ** 2 * (1 - math.exp(-2 * 3 / 40)))
    td = lambda F, K: sum(bates(400e3, t_exo(F, 150, K, RAD(la), 0.0, RAD(15 * h)))[1] for h in range(24) for la in (-40, -20, 0, 20, 40))
    dF, dK = td(150 + sF, 3.0) / td(150, 3.0) - 1, td(150, 4.3) / td(150, 3.0) - 1
    info("400 km, three-day index forecast: F10.7 spread; density from F10.7, from Kp 1.3, together", "%.1f  %.1f%%  %.1f%%  %.1f%%"
         % (sF, 100 * dF, 100 * dK, 100 * math.hypot(dF, dK)))
    # Strongest wind near maximum dynamic pressure on two Saturn V launch days (MPR-SAT-FE-69-9, table A-4) against AER-M5
    for nm, U, frm, z, Uj in (("Apollo 11", 9.6, 297, 11.40, 20.0), ("Apollo 9", 76.2, 264, 11.73, 45.0)):
        m = 10 + Uj * math.exp(-((z - 12) / 5) ** 2) * math.exp(-((28.6 - 40) / 15) ** 2)
        sg, e, n = max(5.0, 0.4 * m), -U * math.sin(RAD(frm)), -U * math.cos(RAD(frm))
        info(nm + " launch-day wind: model mean, spread; east, north; in spreads", "%.1f %.1f; %.1f %.1f; %+.2f %+.2f" % (m, sg, e, n, (e - m) / sg, n / sg))
    psi = lambda x: math.sqrt(7.0 * (x ** (2 / 1.4) - x ** (2.4 / 1.4)))
    for L_ in (50.0, 1000.0):  # cavity volume over vent area, m; outside pressure 40 kPa falling at 1.5 kPa/s
        need = L_ * 1500.0 / (0.6 * math.sqrt(287.05 * 290.0))
        dp = bisect_fixed(lambda d: (40e3 + d) * psi(40e3 / (40e3 + d)) - need, 1e-3, 30e3, 60)
        info("cavity with %.0f m of volume per vent area: lag" % L_, "%.0f Pa" % dp)
    info("engine base first, 0.9 Cp,max + 0.25/Ma at Mach 1.2, 2, 3, 4", *("%.2f" % (0.9 * cp_max(M) + 0.25 / M) for M in (1.2, 2, 3, 4)))

    info("n_crit (1/m3) at 2.2, 8.4 and 32 GHz", *("%.2g" % (0.0124 * (g * 1e9) ** 2) for g in (2.2, 8.4, 32)))
    for V in (5000.0, 6000.0, 7400.0, 9000.0):
        T2, eps, _ = shock_ne(V, 6e-5)
        n, p, u = equil_air(T2, 6e-5 / eps)
        info("breach: p/rho behind the shock over V^2/2 at %.0f m/s" % V, "%.3f" % (p * eps / 6e-5 / (0.5 * V * V)))
    rho, V = earth(72e3)[0], 7400.0
    pe, hr = 1.9 * 0.5 * rho * V * V, 0.5 * V * V + 3e5
    md = 0.6 * area(0.25) * pe / math.sqrt(0.12 * hr) * 0.65
    info("breach: 25 cm hole, 72 km, 7.4 km/s: p_e, flow, heat, local flux",
         "%.0f Pa  %.3f kg/s  %.2f MW  %.2f MW/m2" % (pe, md, md * hr / 1e6, 0.7 * md * hr / (20 * area(0.25)) / 1e6))
    lo, hi = 120e3, 400e3
    for _ in range(50):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if 0.5 * earth(mid)[0] * 11000.0 ** 2 > 0.01 else (lo, mid)
    o = fly(EARTH, -3.19, 171.96, 11032.0, -6.48, 50.18, 5486.0, area(3.91), 1.35, 0.0, rn=3.62, h0=lo + 0.0, stop=lambda I: 6000 - I["V"])
    info("capsule at 11 km/s: 0.01 Pa at; time to peak heating (at -6.48 deg there)", "%.0f km  %.0f s" % (lo / 1e3, o["tqc"]))
    info("Mars pressure at +2 km and -4.5 km over areoid", *("%.3f" % (mars_atm(150).p(z) / mars_atm(150).p(0)) for z in (2e3, -4.5e3)))
    info("Mars areoid pressure over the year, Pa", "%.0f to %.0f" % (min(mars_p0(l) for l in range(360)), max(mars_p0(l) for l in range(360))))
    info("pad density change, 10 K hotter", "%.1f%%" % (100 * (288.15 / 298.15 - 1)))
    info("Cp,max at Mach 25, perfect gas", "%.3f" % cp_max(25.0))
    info("effective nose radius, Apollo and Orion", "%.2f  %.2f m" % (r_eff(4.694, 1.956), r_eff(6.035, 2.515)))
    rho, V, ph = earth(72e3)[0], 6900.0, RAD(40.0)
    qp = math.sqrt(rho * math.cos(ph) / 10.0) * V ** 3.2 * math.sin(ph) / 1e4
    wall = 1 - h_air(1300.0) / (3e5 + 0.4 * V * V)
    info("laminar flux 10 m aft at 40 deg, 72 km, 6.9 km/s, cold wall: plate, cone, cone times 0.6", "%.1f  %.1f  %.1f W/cm2" % (2.42e-5 * qp, 4.03e-5 * qp, 0.6 * 4.03e-5 * qp))
    info("wall factor there at 1,300 K", "%.3f" % wall)
    info("tumbling: speed of a 15 J, 1 kg fragment", "%.1f m/s" % math.sqrt(30.0))
    info("grid growth, back cell over surface cell", "%.1f" % math.exp(3 * 23 / 24))
    info("SRP: axial coefficient C_T + k C_A0 for C_A0 = 1.5, central nozzle", *("CT %.2g: %.2f" % (c, c + k * 1.5) for c, k in ((0, 1), (.25, .5), (.5, .3), (1, .15), (1.5, .1), (2, .1), (3, .1))))


if __name__ == "__main__":
    main()
    n = lambda res, k=None: sum(1 for c in ROWS if c[1] == res and (k is None or c[2] == k))
    miss = [c[0] for c in ROWS if c[1] == "MISS"]
    print("\n%d results: %d PASS (%d analytic, %d against opened sources), %d PASS(prov), %d FIT, %d MISS %s   run time %.1f s"
          % (len(ROWS), n("PASS"), n("PASS", "analytic"), n("PASS", "sourced"), n("PASS(prov)"), n("FIT"), len(miss), miss, time.time() - T_START))
