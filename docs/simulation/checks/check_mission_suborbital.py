"""Mercury-Redstone 3 and V-2 reconstructions for missions/suborbital-mercury-redstone-3.md.

This is evidence for the design, not game code, and nothing in the game should import it. It flies
Mercury-Redstone 3 (5 May 1961) from liftoff to splashdown, predicts the static-fire numbers of its
A-7 engine, flies a V-2 with the same code, and measures what moves the splashdown point.

Each published value has a tag: S = read in a source for this work, U = remembered, not confirmed.
Cases tagged FIT use an input that was chosen to match them, so they prove nothing.

Run: python check_mission_suborbital.py   (standard library and numpy)
"""
import math
import time
from bisect import bisect_right

import numpy as np

T_START = time.time()
ROWS = []
G0, RU = 9.80665, 8.314462618
MU, J2, RE, FL, WE = 3.98600435507e14, 1.08263e-3, 6378136.6, 1 / 298.257, 7.292115e-5
RM = 6371008.4
RAD, DEG = math.radians, math.degrees
FT, LB, LBF, PSF, SMI = 0.3048, 0.45359237, 4.4482216152605, 47.880259, 1609.344


def case(cid, what, comp, pub, tol, unit="", tag="U", fit=False, absolute=False):
    err = comp - pub if absolute else comp / pub - 1.0
    ok = abs(err) <= tol
    ROWS.append((cid, what, ok, fit, tag))
    es = ("%+8.3g %s" % (err, unit)) if absolute else "%+7.2f%%" % (100 * err)
    ts = ("%g %s" % (tol, unit)) if absolute else "%g%%" % (100 * tol)
    print("%-8s %-50s %10.5g  pub %10.5g %-6s err %s  tol %s  [%s] %s"
          % (cid, what, comp, pub, unit, es, ts, tag, ("PASS" if ok else "MISS") + (" (FIT)" if fit else "")))


def head(t):
    print("\n== %s  [%.1f s]" % (t, time.time() - T_START))


# ------------------------------------------------------------------ AER-M1, AER-M2: US Standard Atmosphere 1976
U_R0, U_RS, U_M0 = 6356766.0, 8314.32, 28.9644
U_HB = [0, 11e3, 20e3, 32e3, 47e3, 51e3, 71e3, 84852.0]
U_LB = [-6.5e-3, 0.0, 1e-3, 2.8e-3, 0.0, -2.8e-3, -2e-3]
U_TB, U_PB = [288.15], [101325.0]


def _p(i, h):
    T = U_TB[i] + U_LB[i] * (h - U_HB[i])
    if U_LB[i] == 0:
        return T, U_PB[i] * math.exp(-G0 * U_M0 * (h - U_HB[i]) / U_RS / U_TB[i])
    return T, U_PB[i] * (U_TB[i] / T) ** (G0 * U_M0 / U_RS / U_LB[i])


for _i in range(7):
    _T, _q = _p(_i, U_HB[_i + 1])
    U_TB.append(_T)
    U_PB.append(_q)
# 86 to 300 km from the same standard, log-linear
U_Z = [86e3, 90e3, 95e3, 100e3, 105e3, 110e3, 115e3, 120e3, 150e3, 200e3, 300e3]
U_RHO = [6.958e-6, 3.416e-6, 1.393e-6, 5.604e-7, 2.325e-7, 9.708e-8, 4.289e-8, 2.222e-8, 2.076e-9, 2.541e-10, 1.916e-11]
U_T = [186.87, 186.87, 188.42, 195.08, 208.84, 240.0, 300.0, 360.0, 634.4, 854.6, 976.0]


def atm(z):
    """density, pressure, sound speed"""
    z = max(z, 0.0)
    if z < 86e3:
        h = U_R0 * z / (U_R0 + z)
        T, p = _p(min(bisect_right(U_HB, h) - 1, 6), h)
        return p * U_M0 / U_RS / T, p, math.sqrt(1.4 * U_RS / U_M0 * T)
    i = min(bisect_right(U_Z, z) - 1, 9)
    w = (z - U_Z[i]) / (U_Z[i + 1] - U_Z[i])
    return U_RHO[i] * (U_RHO[i + 1] / U_RHO[i]) ** w, 0.0, math.sqrt(1.4 * U_RS / U_M0 * (U_T[i] + w * (U_T[i + 1] - U_T[i])))


def tab(X, Y, x):
    if x <= X[0]:
        return Y[0]
    if x >= X[-1]:
        return Y[-1]
    i = bisect_right(X, x) - 1
    return Y[i] + (Y[i + 1] - Y[i]) * (x - X[i]) / (X[i + 1] - X[i])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def norm(a):
    return math.sqrt(dot(a, a))


# ------------------------------------------------------------------ the flight
class Veh(dict):
    __getattr__ = dict.__getitem__


def fly(v, **kw):
    """Liftoff to impact as a point mass with a prescribed thrust axis (three degrees of freedom).

    Inertial axes, J2 gravity, rotating atmosphere, RK4. The thrust axis follows a pitch program against
    gyros that keep the launch-pad vertical fixed in inertial space. Phases: burn, tail, coast, retro, chutes."""
    v = Veh({**v, **kw})
    la, az = RAD(v.lat), RAD(v.az)
    r0 = RE * (1 - FL * math.sin(la) ** 2)
    up = [math.cos(la), 0.0, math.sin(la)]
    lg = math.atan(math.tan(la) / (1 - FL) ** 2)
    upg, nog = [math.cos(lg), 0.0, math.sin(lg)], [-math.sin(lg), 0.0, math.cos(lg)]
    dn = [math.cos(az) * nog[0], math.sin(az), math.cos(az) * nog[2]]
    x = [r0 * u for u in up]
    y = x + [-WE * x[1], WE * x[0], 0.0] + [v.m0, 0.0]   # position, velocity, mass, sensed velocity along the axis
    S, Sc = math.pi * v.D ** 2 / 4, math.pi * v.get("Dc", 0.0) ** 2 / 4
    F0, I0 = v.F0 * v.kF, v.I0 * v.kI
    mdot = F0 / (I0 * G0)
    st = dict(ph="burn", tc=None, cap=False, fired=False, td=None, tm=None)
    ev, out, rec = {}, {}, []

    def axis(t):
        a = RAD(tab(v.pitch[0], v.pitch[1], t) * v.kP)
        return [math.cos(a) * upg[i] + math.sin(a) * dn[i] for i in range(3)]

    def cda(t, M):
        if not st["cap"]:
            return S * tab(*(v.CDon if st["ph"] == "burn" else v.CDoff), M)
        a = Sc * tab(*v.CDc, M)
        if st["tm"] is not None:
            u = t - st["tm"]
            a += v.main_CDS * (v.reef if u < v.t_reef else min(1.0, v.reef + (1 - v.reef) * (u - v.t_reef) / 2))
        elif st["td"] is not None:
            a += v.drogue_CDS * min(1.0, (t - st["td"]) / 0.5)
        return a

    def rhs(t, y):
        X, U, m = y[0:3], y[3:6], y[6]
        r2 = dot(X, X)
        r = math.sqrt(r2)
        c, k, s = -MU / (r2 * r), 1.5 * J2 * MU * RE * RE / (r2 * r2 * r), 5 * X[2] * X[2] / r2
        g = [c * X[0] - k * X[0] * (1 - s), c * X[1] - k * X[1] * (1 - s), c * X[2] - k * X[2] * (3 - s)]
        h = r - RE * (1 - FL * X[2] * X[2] / r2)
        w = [U[0] + WE * X[1], U[1] - WE * X[0], U[2]]
        if v.wind:                                   # downrange and to the right of the launch heading, m/s
            wd, wx = v.wind(h)
            rh = math.hypot(X[0], X[1])
            e, n = [-X[1] / rh, X[0] / rh, 0.0], [-X[2] * X[0] / (r * rh), -X[2] * X[1] / (r * rh), rh / r]
            sa, ca = math.sin(az), math.cos(az)
            for i in range(3):
                w[i] -= wd * (sa * e[i] + ca * n[i]) + wx * (ca * e[i] - sa * n[i])
        V = norm(w)
        rho, p, a = atm(h)
        q, M = 0.5 * rho * v.kA * V * V, V / a
        f, md, ax = [0.0] * 3, 0.0, None
        if st["ph"] in ("burn", "tail"):
            z = tab(*v.ramp, t) if st["ph"] == "burn" else math.exp(-(t - st["tc"]) / v.tau)
            ax = axis(t if st["ph"] == "burn" else st["tc"])
            T = (F0 + (101325.0 - p) * v.Ae) * z
            md = -mdot * z
            f = [T * b for b in ax]
        elif st["ph"] == "retro":
            T = v.retro_F * sum(1 for tr in v.retro_t if tr <= t < tr + v.retro_tb)
            if T:
                ur = [b / r for b in X]
                hv = [w[i] - dot(w, ur) * ur[i] for i in range(3)]
                hn, th = norm(hv), RAD(v.retro_pitch)
                f = [T * (-math.cos(th) * hv[i] / hn + math.sin(th) * ur[i]) for i in range(3)]
                md = -T / (v.retro_I * G0)
        if V > 1e-3:
            D = q * cda(t, M) * (v.kDc if st["cap"] else v.kD)
            f = [f[i] - D * w[i] / V for i in range(3)]
            if st["ph"] == "burn" and V > 5:
                b = dot(ax, w) / V
                N = q * S * v.CNa
                f = [f[i] + N * (ax[i] - b * w[i] / V) for i in range(3)]
        acc = [b / m for b in f]
        out.update(h=h, V=V, M=M, q=q, g=norm(acc) / G0, r=r, X=X, U=U, w=w, ax=ax)
        return U + [acc[i] + g[i] for i in range(3)] + [md, dot(acc, ax) if ax else 0.0]

    def place(X, t):
        l, lo = math.asin(X[2] / norm(X)), math.atan2(X[1], X[0]) - WE * t
        c = math.sin(la) * math.sin(l) + math.cos(la) * math.cos(l) * math.cos(lo)
        return RM * math.acos(max(-1.0, min(1.0, c))), l, lo

    def peak(key, val, *more):
        if val > ev.get(key, (0, 0))[1]:
            ev[key] = (t, val) + more

    t, h_ = 0.0, 0.0
    dt = v.dt
    while t < 2000.0:
        k1 = rhs(t, y)
        o = dict(out)
        ph = st["ph"]
        if ph == "burn":
            peak("maxq", o["q"], o["h"], o["M"])
            peak("gup", o["g"])
        elif ph != "tail" and st["td"] is None and o["h"] < 100e3:
            peak("gent", o["g"], o["h"])
        peak("apo", o["h"])
        peak("vrel", o["V"])
        peak("vin", norm(o["U"]))
        falling = dot(o["X"], o["U"]) < 0
        if ph == "coast" and falling and "g05" not in ev and o["g"] >= 0.05 and o["h"] < 150e3:
            ev["g05"] = (t, o["h"])
        if v.rec and (not rec or t - rec[-1][0] >= v.rec - 1e-9):
            rec.append((t, o["h"], o["V"], norm(o["U"]), o["g"], o["q"], o["M"], place(o["X"], t)[0], y[6]))
        h_ = dt if ph != "coast" or o["h"] < 120e3 else 10 * dt
        stops = []
        if ph == "burn":
            if v.cut == "timer":
                stops.append(v.tcut)
            elif v.cut == "speed" and y[7] + 1.2 * k1[7] * h_ >= v.vcut:
                h_ = min(h_, max(1e-4, (v.vcut - y[7]) / k1[7]))
            if y[6] - mdot * h_ < v.mdry:
                h_ = min(h_, max(1e-4, (y[6] - v.mdry) / mdot))
        if v.cap and st["tc"] is not None and not st["cap"]:
            stops.append(st["tc"] + v.tsep)
        if st["cap"] and not st["fired"] and v.retro_t:
            stops.append(v.retro_t[0])
        if ph == "retro":
            stops += [a for tr in v.retro_t for a in (tr, tr + v.retro_tb)] + [v.t_jett]
        for z in stops:
            if t + 1e-9 < z < t + h_:
                h_ = z - t
        k2 = rhs(t + h_ / 2, [a + h_ / 2 * b for a, b in zip(y, k1)])
        k3 = rhs(t + h_ / 2, [a + h_ / 2 * b for a, b in zip(y, k2)])
        k4 = rhs(t + h_, [a + h_ * b for a, b in zip(y, k3)])
        y = [a + h_ / 6 * (p + 2 * q + 2 * u + w) for a, p, q, u, w in zip(y, k1, k2, k3, k4)]
        t += h_
        rhs(t, y)
        o = out
        if ph == "burn":
            why = None
            if v.cut == "timer" and t >= v.tcut - 1e-9:
                why = "timer"
            if v.cut == "speed" and y[7] >= v.vcut - 0.02:
                why = "speed"
            if y[6] <= v.mdry + 0.5:
                why = "depletion"
            if why:
                ur = [a / o["r"] for a in o["X"]]
                ev["cut"] = dict(t=t, why=why, h=o["h"], V=o["V"], Vi=norm(o["U"]), gam=DEG(math.asin(dot(o["w"], ur) / o["V"])),
                                 rng=place(o["X"], t)[0], m=y[6], g=o["g"], sensed=y[7])
                st.update(ph="tail", tc=t)
        elif ph == "tail" and t - st["tc"] > 8 * v.tau:
            st["ph"] = "coast"
        elif ph == "retro" and t >= v.t_jett - 1e-9:
            st["ph"] = "coast"
            y[6] = v.mentry
        if v.cap and st["tc"] is not None and not st["cap"] and t >= st["tc"] + v.tsep - 1e-9:
            ax = axis(st["tc"])
            y[6], st["cap"], st["ph"] = v.mcap, True, "coast"
            for i in range(3):
                y[3 + i] += v.dvsep * ax[i]
            ev["sep"] = (t, o["h"])
        if st["cap"] and not st["fired"] and v.retro_t and t >= v.retro_t[0] - 1e-9:
            st.update(ph="retro", fired=True)
            ev["retro"] = (t, o["h"])
        if st["cap"] and dot(o["X"], o["U"]) < 0:
            if st["td"] is None and o["h"] < v.h_drogue:
                st["td"] = t
                ev["drogue"] = (t, o["h"], o["V"], o["q"], o["M"])
            if st["tm"] is None and o["h"] < v.h_main:
                st["tm"] = t
                y[6] = v.mmain
                ev["main"] = (t, o["h"], o["V"], o["q"])
        if o["h"] <= 0 and t > 5:
            break
    rng, l, lo = place(y[0:3], t)
    ev["land"] = dict(t=t, rng=rng, lat=DEG(l), lon=v.lon + DEG(lo), V=o["V"])
    ev["rec"] = rec
    return ev


def geodetic(latc):
    return DEG(math.atan(math.tan(RAD(latc)) / (1 - FL) ** 2))


def shift(a, b, v):
    """Landing b relative to landing a, km: along the ground track (positive long) and to its right."""
    la0, lo0 = RAD(v["lat"]), RAD(v["lon"])
    p, q = a["land"], b["land"]
    l1, o1 = RAD(p["lat"]), RAD(p["lon"])
    brg = math.atan2(math.sin(lo0 - o1) * math.cos(la0), math.cos(l1) * math.sin(la0) - math.sin(l1) * math.cos(la0) * math.cos(lo0 - o1)) + math.pi
    n, e = RAD(q["lat"] - p["lat"]) * RM / 1e3, RAD(q["lon"] - p["lon"]) * RM * math.cos(l1) / 1e3
    return n * math.cos(brg) + e * math.sin(brg), e * math.cos(brg) - n * math.sin(brg)


# ------------------------------------------------------------------ PRP-M1 and PRP-M2 for liquid oxygen with alcohol
# Species: (H, O, C), NASA 7-coefficient fits above and below 1000 K, the same data as check_02_propulsion.py.
SP = {
    'H': ((1, 0, 0),
        [2.50000286, -5.65334214e-09, 3.63251723e-12, -9.1994972e-16, 7.95260746e-20, 25473.6589, -0.446698494],
        [2.5, 0, 0, 0, 0, 25473.6599, -0.446682853]),
    'H2': ((2, 0, 0),
        [2.93286579, 0.000826607967, -1.46402335e-07, 1.54100359e-11, -6.88804432e-16, -813.065597, -1.02432887],
        [2.34433112, 0.00798052075, -1.9478151e-05, 2.01572094e-08, -7.37611761e-12, -917.935173, 0.683010238]),
    'O': ((0, 1, 0),
        [2.54363697, -2.73162486e-05, -4.1902952e-09, 4.95481845e-12, -4.79553694e-16, 29226.012, 4.92229457],
        [3.1682671, -0.00327931884, 6.64306396e-06, -6.12806624e-09, 2.11265971e-12, 29122.2592, 2.05193346]),
    'O2': ((0, 2, 0),
        [3.66096083, 0.000656365523, -1.41149485e-07, 2.05797658e-11, -1.29913248e-15, -1215.97725, 3.41536184],
        [3.78245636, -0.00299673415, 9.847302e-06, -9.68129508e-09, 3.24372836e-12, -1063.94356, 3.65767573]),
    'OH': ((1, 1, 0),
        [2.83864607, 0.00110725586, -2.93914978e-07, 4.20524247e-11, -2.42169092e-15, 3943.95852, 5.84452662],
        [3.99201543, -0.00240131752, 4.61793841e-06, -3.88113333e-09, 1.3641147e-12, 3615.08056, -0.103925458]),
    'H2O': ((2, 1, 0),
        [2.67703787, 0.00297318329, -7.7376969e-07, 9.44336689e-11, -4.26900959e-15, -29885.8938, 6.88255571],
        [4.19864056, -0.0020364341, 6.52040211e-06, -5.48797062e-09, 1.77197817e-12, -30293.7267, -0.849032208]),
    'HO2': ((1, 2, 0),
        [4.17228728, 0.00188117647, -3.46277408e-07, 1.94657853e-11, 1.76254294e-16, 61.8102964, 2.95767746],
        [4.30179801, -0.00474912051, 2.11582891e-05, -2.42763894e-08, 9.29225124e-12, 294.80804, 3.71666245]),
    'CO': ((0, 1, 1),
        [3.04848583, 0.00135172818, -4.85794075e-07, 7.88536486e-11, -4.69807489e-15, -14266.1171, 6.0170979],
        [3.57953347, -0.00061035368, 1.01681433e-06, 9.07005884e-10, -9.04424499e-13, -14344.086, 3.50840928]),
    'CO2': ((0, 2, 1),
        [4.63659493, 0.00274131991, -9.95828531e-07, 1.60373011e-10, -9.16103468e-15, -49024.9341, -1.93534855],
        [2.35677352, 0.00898459677, -7.12356269e-06, 2.45919022e-09, -1.43699548e-13, -48371.9697, 9.90105222]),
}
# fuel: 75% ethanol and 25% water by mass. Liquid enthalpies of formation, J/mol, at 298 K; oxygen at 90.17 K, J/kg.
ETOH, H2OL, HLOX = (-277.0e3, 46.0684e-3), (-285.83e3, 18.0153e-3), -405608.96
AW = np.array([1.00794e-3, 15.9994e-3, 12.0107e-3])
NAMES = list(SP)
AT = np.array([SP[n][0] for n in NAMES], float)
HI, LO = np.array([SP[n][1] for n in NAMES]), np.array([SP[n][2] for n in NAMES])


def thermo(T):
    a = HI if T >= 1000 else LO
    cp = a[:, 0] + T * (a[:, 1] + T * (a[:, 2] + T * (a[:, 3] + T * a[:, 4])))
    h = a[:, 0] + T * (a[:, 1] / 2 + T * (a[:, 2] / 3 + T * (a[:, 3] / 4 + T * a[:, 4] / 5))) + a[:, 5] / T
    s = a[:, 0] * math.log(T) + T * (a[:, 1] + T * (a[:, 2] / 2 + T * (a[:, 3] / 3 + T * a[:, 4] / 4))) + a[:, 6]
    return cp, h, s


def equil(T, p, b, lam):
    """Gas composition at T (K), p (bar) for element amounts b (mol/kg), by Newton steps on the element potentials."""
    _, h, s = thermo(T)
    g = h - s + math.log(p)
    z = np.append(lam, 0.0) if len(lam) == 3 else lam.copy()     # element potentials and ln(total moles)
    for _ in range(200):
        x = np.exp(np.clip(AT @ z[:3] - g, -300, 50))            # mole fractions
        n = math.exp(z[3])
        F = np.append(n * (AT.T @ x) - b, x.sum() - 1.0)
        J = np.zeros((4, 4))
        J[:3, :3] = n * (AT.T * x) @ AT
        J[:3, 3] = n * (AT.T @ x)
        J[3, :3] = AT.T @ x
        d = np.linalg.solve(J, -F)
        d *= min(1.0, 2.0 / max(abs(d).max(), 1e-12))
        z += d
        if abs(d).max() < 1e-10:
            break
    x = np.exp(AT @ z[:3] - g)
    n = math.exp(z[3])
    H = RU * T * n * (x @ h)
    S = RU * n * (x @ (s - np.log(np.maximum(x, 1e-300)) - math.log(p)))
    return dict(T=T, p=p, n=n, h=H, s=S, rho=p * 1e5 / (n * RU * T), z=z)


def solve_T(key, val, p, b, lam, lo, hi):
    for _ in range(50):
        T = 0.5 * (lo + hi)
        q = equil(T, p, b, lam)
        lam = q["z"]
        if q[key] > val:
            hi = T
        else:
            lo = T
        if hi - lo < 1e-4:
            break
    return q


def rocket(mr, pc, eps):
    """Ideal shifting-equilibrium nozzle: c* (m/s), vacuum specific impulse (s), exit pressure (bar), chamber T (K)."""
    w = 1 / (1 + mr)
    e, a = 0.75 * w / ETOH[1], 0.25 * w / H2OL[1]
    b = np.array([6 * e + 2 * a, e + a + mr * w / AW[1], 2 * e])
    h0 = e * ETOH[0] + a * H2OL[0] + mr * w * HLOX
    c = solve_T("h", h0, pc, b, np.array([-12.0, -18.0, -20.0, math.log(0.045)]), 1200, 4000)

    def at(p):
        q = solve_T("s", c["s"], p, b, c["z"], 500, c["T"])
        u = math.sqrt(max(2 * (h0 - q["h"]), 1e-9))
        return q, u, q["rho"] * u
    lo, hi = 0.45 * pc, 0.70 * pc                                 # throat: largest mass flux
    for _ in range(40):
        m1, m2 = lo + (hi - lo) / 3, hi - (hi - lo) / 3
        if at(m1)[2] < at(m2)[2]:
            lo = m1
        else:
            hi = m2
    G = at(0.5 * (lo + hi))[2]
    lo, hi = math.log(pc / 2000), math.log(0.4 * pc)
    for _ in range(40):
        m = 0.5 * (lo + hi)
        if G / at(math.exp(m))[2] > eps:
            lo = m
        else:
            hi = m
    q, u, g = at(math.exp(0.5 * (lo + hi)))
    return pc * 1e5 / G, (u + q["p"] * 1e5 / g) / G0, q["p"], c["T"]


def engine(mr, pc, eps, F, film=0.10, eta_c=0.975, half_angle=None):
    """PRP-M2, class 'two liquids injected': two streams, combustion, kinetic, boundary-layer and divergence losses.
    F is sea-level thrust of the main chamber. The kinetic loss is taken as 0.3% (check_02 gives 0.997 for this case)."""
    core, e = mr / (1 - film), 3.0
    o = core / (1 + core)
    ww = film / (1 + mr) * (1 + e)
    a, w = rocket(core, pc, eps), rocket(e * o / (1 + e * (1 - o)), pc, eps)
    cs = eta_c * ((1 - ww) * a[0] + ww * w[0])
    Iid = (1 - ww) * a[1] + ww * w[1]
    div = (1 + math.cos(RAD(half_angle))) / 2 if half_angle else 0.9942 - 0.0640 / eps
    Dt = 0.4
    for _ in range(20):
        X = 571 * pc * Dt
        bl = 1 - 0.01 * (0.0887 * eps / X + (-1.529 + 1.887 * math.log(1.228 + 1.1165 * eps)) / (0.1396 + 0.4840 * math.log(X)))
        Iv = eta_c * 0.997 * bl * div * Iid
        At = F / (pc * 1e5 * Iv * G0 / cs - 101325 * eps)
        Dt = math.sqrt(4 * At / math.pi)
    md = pc * 1e5 * At / cs
    return dict(Iv=Iv, Isl=F / (md * G0), mdot=md, Dt=Dt, De=Dt * math.sqrt(eps), Ae=At * eps, Iid=Iid, cs=cs, Tc=a[3], pe=a[2])


# ------------------------------------------------------------------ vehicles
# One drag table for both rockets: a slender finned body, engine running and engine off, on the body cross-section.
# Remembered shape of the V-2 wind-tunnel curve (U). The escape tower and capsule of Mercury-Redstone are not separate.
MACH = [0, .6, .8, .95, 1.05, 1.2, 1.5, 2, 3, 4, 6]
CD_ON, CD_OFF = [.16, .16, .18, .28, .40, .41, .34, .25, .19, .16, .14], [.22, .22, .24, .36, .50, .52, .44, .34, .25, .21, .18]
COMMON = dict(kF=1., kI=1., kA=1., kD=1., kDc=1., kP=1., CNa=3.0, CDon=(MACH, CD_ON), CDoff=(MACH, CD_OFF),
              ramp=([0, .01], [1, 1]), tau=0.3, wind=None, dt=0.05, rec=0, retro_t=None, cap=False)
M_LAND, V_LAND = 2316 * LB, 30 * FT                              # U: recovered weight, design touchdown speed
MR3 = dict(COMMON, lat=28.27, lon=-80.5733, az=105.0,             # geocentric latitude of 28.439 N; azimuth U
           m0=66000 * LB, D=1.778, F0=78000 * LBF, I0=215.0, Ae=None, mdry=5000.0,        # U
           pitch=([0, 16, 24, 40, 60, 80, 100, 120, 142], [0, 0, 2, 9, 19, 28, 36, 41, 41]),  # shape is ours, scaled by FIT
           cut="speed", vcut=3180.0, tcut=141.8,
           cap=True, tsep=10.0, dvsep=5.0, mcap=2855 * LB, mentry=2422 * LB, mmain=M_LAND,    # U
           Dc=1.8923, CDc=([0, .5, .8, 1, 1.2, 2, 3, 5, 8], [.95, 1.0, 1.1, 1.3, 1.45, 1.55, 1.55, 1.53, 1.5]),  # U
           retro_t=[314.0, 319.0, 324.0], retro_tb=10.0, retro_F=1000 * LBF, retro_I=220.0, retro_pitch=34.0, t_jett=374.0,  # U
           drogue_CDS=0.5 * math.pi * (6 * FT) ** 2 / 4, main_CDS=2 * M_LAND * G0 / (1.225 * V_LAND ** 2),
           reef=0.1, t_reef=4.0, h_drogue=21000 * FT, h_main=10000 * FT)                     # U
V2 = dict(COMMON, lat=54.0, lon=13.8, az=80.0, m0=12805.0, mdry=4008.0, D=1.651, F0=25000 * G0, I0=203.0, Ae=None,
          pitch=([0, 4, 54, 80], [0, 0, 49, 49]), cut="timer", tcut=65.0)                    # U


def fit(v, apo, rng):
    """Two unknown guidance settings, the pitch scale and the cutoff speed, from apogee and range."""
    p = np.array([0.92, v["vcut"]])

    def f(p):
        e = fly(v, kP=p[0], vcut=p[1], dt=.1)
        return np.array([e["apo"][1] - apo, e["land"]["rng"] - rng])
    for _ in range(8):
        r = f(p)
        if abs(r).max() < 20:
            break
        J = np.column_stack([(f(p + d) - r) / s for d, s in ((np.array([.01, 0]), .01), (np.array([0, 10.]), 10.))])
        p = p - np.linalg.solve(J, r)
    return dict(v, kP=float(p[0]), vcut=float(p[1]))


def line(name, e):
    c, l = e["cut"], e["land"]
    print("  %-26s cutoff %6.1f s %5.1f km %5.0f m/s (inertial %5.0f) %4.1f deg %5.0f kg | max q %4.1f kPa at %4.1f s | up %4.2f g | apogee %5.1f km at %5.1f s | range %5.1f km, %5.1f s"
          % (name, c["t"], c["h"] / 1e3, c["V"], c["Vi"], c["gam"], c["m"], e["maxq"][1] / 1e3, e["maxq"][0], e["gup"][1], e["apo"][1] / 1e3, e["apo"][0], l["rng"] / 1e3, l["t"]))


def main():
    print(__doc__.split("\n")[0])
    head("SUB-V1 static fire, predicted by PRP-M2 from propellant, mixture, chamber pressure and nozzle")
    a7 = engine(1.354, 318 * 6894.757e-5, 4.9, MR3["F0"])
    v2 = engine(1.24, 15.0, 3.4, V2["F0"])
    for n, e in (("A-7", a7), ("V-2", v2)):
        print("  %s: ideal vacuum %.1f s, delivered %.1f s vacuum and %.1f s sea level, flow %.1f kg/s, throat %.3f m, exit %.3f m, chamber %.0f K, exit pressure %.2f bar"
              % (n, e["Iid"], e["Iv"], e["Isl"], e["mdot"], e["Dt"], e["De"], e["Tc"], e["pe"]))
    case("SUB-V1", "A-7 sea-level specific impulse", a7["Isl"], 215.0, 0.05, "s")
    case("SUB-V1", "A-7 propellant flow", a7["mdot"], MR3["F0"] / 215.0 / G0, 0.05, "kg/s")
    case("SUB-V1", "V-2 engine sea-level specific impulse", v2["Isl"], 203.0, 0.05, "s")
    case("SUB-V1", "V-2 engine throat diameter", v2["Dt"], 0.400, 0.03, "m")
    case("SUB-V1", "V-2 engine exit diameter", v2["De"], 0.740, 0.03, "m")
    mr3, v2v = dict(MR3, Ae=a7["Ae"]), dict(V2, Ae=v2["Ae"])
    flow = MR3["F0"] / 215.0 / G0
    print("  A-7 at 215 s: flow %.1f kg/s, vacuum thrust %.1f kN, vacuum specific impulse %.1f s, propellant for 141.8 s %.0f kg"
          % (flow, (MR3["F0"] + 101325 * a7["Ae"]) / 1e3, (MR3["F0"] + 101325 * a7["Ae"]) / flow / G0, flow * 141.8))

    head("SUB-V2 Mercury-Redstone 3")
    mr3 = fit(mr3, 116.5 * SMI, 302.8 * SMI)
    e = fly(mr3)
    print("  fitted: pitch program x %.4f (final tilt %.1f deg from the launch vertical), sensed cutoff speed %.0f m/s" % (mr3["kP"], 41 * mr3["kP"], mr3["vcut"]))
    line("nominal", e)
    l, c = e["land"], e["cut"]
    latg = geodetic(l["lat"])
    miss = math.hypot(RAD(latg - 27.2283) * RM, RAD(l["lon"] + 75.8833) * RM * math.cos(RAD(27.23))) / 1e3
    burn = MR3["retro_t"][-1] + MR3["retro_tb"] - MR3["retro_t"][0]
    print("  separation %.1f s; retrofire at %.1f km; 0.05 g at %.1f s, %.1f km; entry peak at %.1f s, %.1f km; drogue %.1f s at %.0f m/s; main %.1f s; landing %.2f N %.2f W, %.1f m/s"
          % (e["sep"][0], e["retro"][1] / 1e3, e["g05"][0], e["g05"][1] / 1e3, e["gent"][0], e["gent"][2] / 1e3, e["drogue"][0], e["drogue"][2], e["main"][0], latg, -l["lon"], l["V"]))
    case("SUB-V2", "apogee", e["apo"][1] / 1e3, 187.5, 0.01, "km", fit=True)
    case("SUB-V2", "range", l["rng"] / 1e3, 487.3, 0.01, "km", fit=True)
    case("SUB-V2", "maximum speed, inertial, against 5,134 mph", e["vin"][1], 5134 * 0.44704, 0.01, "m/s")
    case("SUB-V2", "maximum speed, inertial, against 7,388 ft/s", e["vin"][1], 7388 * FT, 0.01, "m/s")
    case("SUB-V2", "engine cutoff time", c["t"], 141.8, 0.02, "s")
    case("SUB-V2", "peak load going up", e["gup"][1], 6.3, 0.10, "g")
    case("SUB-V2", "maximum dynamic pressure", e["maxq"][1] / 1e3, 586 * PSF / 1e3, 0.10, "kPa")
    case("SUB-V2", "time of 0.05 g", e["g05"][0], 468.0, 0.02, "s")
    case("SUB-V2", "weightless time, cutoff to 0.05 g less retrofire", e["g05"][0] - c["t"] - burn, 304.0, 0.05, "s")
    case("SUB-V2", "peak entry load", e["gent"][1], 11.0, 0.10, "g")
    case("SUB-V2", "drogue opening", e["drogue"][0], 578.0, 0.02, "s")
    case("SUB-V2", "main parachute opening", e["main"][0], 615.0, 0.02, "s")
    case("SUB-V2", "splashdown time", l["t"], 922.0, 0.02, "s")
    case("SUB-V2", "splashdown point, distance from 27.23 N 75.88 W", miss, 0.0, 10.0, "km", absolute=True)

    head("SUB-V3 what the arc alone fixes: the same fit with other engines, masses and pitch shapes")
    spread = []
    for n, kw in (("thrust 97%", dict(kF=.97)), ("specific impulse 97%", dict(kI=.97)), ("liftoff mass 102%", dict(m0=mr3["m0"] * 1.02)),
                  ("no thrust gain with height", dict(Ae=0.0)), ("ascent drag x1.5", dict(kD=1.5)),
                  ("early pitch-over", dict(pitch=([0, 10, 24, 40, 60, 80, 100, 142], [0, 0, 6, 16, 28, 36, 41, 41])))):
        f = fly(fit(dict(mr3, **kw), 187.5e3, 487.3e3), dt=.1)
        spread.append((f["vin"][1], f["gent"][1], f["land"]["t"], f["cut"]["t"], f["maxq"][1]))
        line(n, f)
    s = np.array(spread)
    for i, n in enumerate(("maximum speed m/s", "entry peak g", "flight time s", "cutoff time s", "max q Pa")):
        print("  range over these variants, %-18s %.4g to %.4g" % (n, s[:, i].min(), s[:, i].max()))
    lo, hi = mr3["vcut"], mr3["vcut"] + 100
    for _ in range(12):
        m = (lo + hi) / 2
        lo, hi = (m, hi) if fly(mr3, vcut=m, dt=.1)["vin"][1] < 5134 * 0.44704 else (lo, m)
    line("if 5,134 mph were right", fly(mr3, vcut=m, dt=.1))

    head("SUB-V4 Mercury-Redstone 2: same settings, faster by the published difference, no retrofire")
    lo, hi = mr3["vcut"], mr3["vcut"] + 800
    for _ in range(14):
        m = (lo + hi) / 2
        lo, hi = (m, hi) if fly(mr3, vcut=m, dt=.1, mdry=3000.)["vin"][1] - e["vin"][1] < (5857 - 5134) * 0.44704 else (lo, m)
    f = fly(mr3, vcut=m, mdry=3000., retro_t=None, mentry=mr3["mcap"])
    line("MR-2", f)
    case("SUB-V4", "MR-2 apogee", f["apo"][1] / 1e3, 157 * SMI / 1e3, 0.05, "km")
    case("SUB-V4", "MR-2 range", f["land"]["rng"] / 1e3, 422 * SMI / 1e3, 0.05, "km")
    case("SUB-V4", "MR-2 peak entry load", f["gent"][1], 14.7, 0.10, "g")
    case("SUB-V4", "MR-2 flight time", f["land"]["t"], 999.0, 0.02, "s")

    head("SUB-V5 V-2, same code, same drag table, no fitting")
    f = fly(v2v)
    line("V-2, 65 s burn", f)
    g = fly(v2v, tcut=999.)
    line("V-2, burned to depletion", g)
    case("SUB-V5", "V-2 maximum speed over the ground, 65 s burn", f["vrel"][1], 1600.0, 0.05, "m/s")
    case("SUB-V5", "V-2 range, 65 s burn", f["land"]["rng"] / 1e3, 320.0, 0.10, "km")
    case("SUB-V5", "V-2 peak altitude, 65 s burn", f["apo"][1] / 1e3, 90.0, 0.10, "km")

    head("SUB-V6 numerical checks")
    a, b = fly(mr3, dt=.05), fly(mr3, dt=.025)
    case("SUB-V6", "range, 50 ms against 25 ms steps", a["land"]["rng"], b["land"]["rng"], 1e-4, "m", "A")
    case("SUB-V6", "entry peak, 50 ms against 25 ms steps", a["gent"][1], b["gent"][1], 1e-3, "g", "A")

    head("SUB-S sensitivity of the splashdown point, km along track / km to the right, and apogee km")
    base = fly(mr3, dt=.1)
    modes = (("cutoff on speed", {}), ("cutoff on timer", dict(cut="timer", tcut=base["cut"]["t"])),
             ("burn to depletion", dict(cut="depletion", mdry=base["cut"]["m"])))
    W = lambda d, x, top=1e9: (lambda h: (d, x) if h < top else (0.0, 0.0))
    items = (("thrust +1%", dict(kF=1.01)), ("specific impulse +1%", dict(kI=1.01)), ("liftoff mass +1%", dict(m0=mr3["m0"] * 1.01)),
             ("ascent drag +10%", dict(kD=1.1)), ("capsule drag +10%", dict(kDc=1.1)), ("air density +10% everywhere", dict(kA=1.1)),
             ("pitch program +1%", dict(kP=mr3["kP"] * 1.01)), ("cutoff speed +0.1%", dict(vcut=mr3["vcut"] * 1.001)),
             ("launch heading +1 deg", dict(az=106.0)), ("tailwind 10 m/s, all heights", dict(wind=W(10, 0))),
             ("crosswind 10 m/s, all heights", dict(wind=W(0, 10))), ("tailwind 10 m/s, below 3 km", dict(wind=W(10, 0, 3048.))),
             ("crosswind 10 m/s, below 3 km", dict(wind=W(0, 10, 3048.))), ("retrofire pitch +5 deg", dict(retro_pitch=39.0)),
             ("no retrofire", dict(retro_t=None)))
    tabl = {}
    print("  %-32s" % "" + "".join("%28s" % m[0] for m in modes))
    for n, kw in items:
        row = "  %-32s" % n
        for mname, mk in modes:
            v = dict(mr3, **mk)
            r = dict(kw)
            if "az" in r:
                r["az"] = v["az"] + 1
            f = fly(v, dt=.1, **r)
            d = shift(base, f, mr3)
            tabl[n, mname] = d
            row += "%10.2f /%6.2f, %+6.2f  " % (d[0], d[1], (f["apo"][1] - base["apo"][1]) / 1e3)
        print(row)
    # one standard deviation per unit built and per day, PRE-M2 unit spread where it exists
    sig = (("thrust +1%", 0.7), ("specific impulse +1%", 0.5), ("liftoff mass +1%", 0.3), ("ascent drag +10%", 0.5),
           ("capsule drag +10%", 0.3), ("pitch program +1%", 0.5), ("tailwind 10 m/s, all heights", 0.7), ("air density +10% everywhere", 0.3))
    for mname, _ in modes:
        t = [k * tabl[n, mname][0] for n, k in sig] + ([3 * tabl["cutoff speed +0.1%", mname][0]] if mname == "cutoff on speed" else [])
        print("  one-sigma along-track error, %-18s %.1f km" % (mname, math.sqrt(sum(x * x for x in t))))

    bad = [r for r in ROWS if not r[2] and not r[3]]
    n = [r for r in ROWS if not r[3]]
    print("\n%d of %d cases inside tolerance, not counting %d fitted. Misses: %s" % (len(n) - len(bad), len(n), len(ROWS) - len(n), "; ".join(r[1] for r in bad) or "none"))
    print("run time %.1f s" % (time.time() - T_START))


if __name__ == "__main__":
    main()
