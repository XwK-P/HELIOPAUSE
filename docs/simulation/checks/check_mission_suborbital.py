"""Mercury-Redstone 3 and V-2 reconstructions for missions/suborbital-mercury-redstone-3.md.

This is evidence for the design, not game code, and nothing in the game should import it. It predicts
the static-fire numbers of the A-7 and V-2 engines, flies Mercury-Redstone 3 (5 May 1961) from liftoff
to splashdown, flies Mercury-Redstone 4 and 2 and a V-2 with the same code, and measures what moves the
splashdown point.

Tags: S1 to S8 = source number in the document, U = not confirmed or our estimate, A = analytic. S3 gives only
a second value of the flight duration, 15 min 28 s.
Cases tagged FIT use an input that was chosen to match them, so they prove nothing.
Rows marked "not scored" have no tolerance that was set before the result was seen.

Run: python check_mission_suborbital.py   (standard library and numpy)
"""
import csv
import math
import os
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


def note(what, comp, pub, unit, tag):
    print("  not scored: %-46s %10.5g  pub %10.5g %-6s err %+7.2f%%  [%s]" % (what, comp, pub, unit, 100 * (comp / pub - 1), tag))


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


NOSE_RISE = ((0.7, 0.8, 0.9, 0.95, 1.0, 1.05, 1.1, 1.2, 1.4, 1.5), (0.0, 0.18, 0.35, 0.66, 0.97, 1.41, 1.37, 1.22, 1.06, 1.0))   # AER-M8


def buildup(b, M, q, V, rho, p, a, on, S):
    """Axial coefficient of a slender finned rocket on area S: AER-M8 friction, forebody, boat-tail and base, AER-M11 base when firing."""
    if q < 1e-6:
        return 0.0
    T = a * a / (1.4 * U_RS / U_M0)
    Re = max(rho * V * b["L"] / (1.458e-6 * T ** 1.5 / (T + 110.4)), 1e3)
    Cf = 0.455 / (math.log10(Re) ** 2.58 * (1 + 0.144 * M * M) ** 0.65) if Re > 5e5 else 1.328 / math.sqrt(Re)
    f = b["L"] / b["d"]
    C = Cf * b["Swet"] / S * (1 + 60 / f ** 3 + 0.0025 * f if M < 1 else 1.0)
    k = (b["cone"] / 10) ** 1.69 * b["Afront"] / S
    top = (0.083 + 0.096 / 2.25) * k
    if M >= 1.5:
        C += (0.083 + 0.096 / (M * M)) * k
    elif b.get("measured"):
        C += top * tab(*NOSE_RISE, M) if M > 0.7 else 0.0
    elif M >= 1.1:
        C += top * (1.1 - 0.1 * (M - 1.1) / 0.4)
    elif M > 0.8:
        x = (M - 0.8) / 0.3
        C += 1.1 * top * (3 * x * x - 2 * x ** 3)
    cb = min(0.12 + 0.13 * M * M if M < 1 else 0.25 / M, 2 / (1.4 * M * M) if M > 0 else 1e9)
    C += b["Atail"] / S * min(b["tail"] / 15, 1) * cb
    if on:
        pb = max(p - cb * q, 0.01 * b["pe"])
        C += (p - pb) * max(b["Ab"] - b["Ae"], 0) / (q * S)
    else:
        C += b["Ab"] / S * cb
    return C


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
    v = Veh({"stop": None, **v, **kw})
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
    st = dict(ph="burn", tc=None, cap=False, fired=False, td=None, tm=None, guide="open", held=0.0, n=0)
    ev, out, rec, prog, trace = {}, {}, [], [], []

    def tilt(t, w):
        """Angle of the thrust axis from the launch vertical (rad), GNC-M9 open loop, or a stored program for dispersions."""
        if st["ph"] != "burn":
            return st["held"]
        if v.prog:
            return tab(v.prog[0], v.prog[1], t) * v.kP
        if st["guide"] == "open":                    # kick, then along the velocity through the air, inside the launch plane
            k = RAD(min(v.kick, max(0.0, t - v.t1) * v.rate))
            return max(k, math.atan2(dot(w, dn), dot(w, upg))) if t >= v.t1 + v.kick / v.rate else k
        return st["held"]

    def axis(a):
        return [math.cos(a) * upg[i] + math.sin(a) * dn[i] for i in range(3)]

    def cda(t, M, q, V, rho, p, a_):
        if not st["cap"]:
            return S * buildup(v.body, M, q, V, rho, p, a_, st["ph"] == "burn", S)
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
        c, k, s = -MU / (r2 * r), 1.5 * J2 * v.kJ * MU * RE * RE / (r2 * r2 * r), 5 * X[2] * X[2] / r2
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
        if h > v.ztop:
            rho = 0.0
        q, M = 0.5 * rho * v.kA * V * V, V / a
        f, md, ax = [0.0] * 3, 0.0, None
        if st["ph"] in ("burn", "tail"):
            z = tab(*v.ramp, t) if st["ph"] == "burn" else math.exp(-(t - st["tc"]) / v.tau)
            ang = tilt(t, w)
            ax = axis(ang)
            out["tilt"] = ang
            T = (F0 + (101325.0 - p) * v.Ae) * z * v.kV
            md = -mdot * z
            f = [T * b for b in ax]
        elif st["ph"] == "retro":
            T = v.retro_F * st["n"]
            if T:
                ur = [b / r for b in X]
                hv = [w[i] - dot(w, ur) * ur[i] for i in range(3)]
                hn, th = norm(hv), RAD(v.retro_pitch)
                # blunt end forward and raised by th, so the thrust on the capsule points aft and down
                f = [T * (-math.cos(th) * hv[i] / hn - math.sin(th) * ur[i]) for i in range(3)]
                md = -T / (v.retro_I * G0)
        if V > 1e-3:
            D = q * cda(t, M, q, V, rho, p, a) * (v.kDc if st["cap"] else v.kD)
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
        if st["ph"] == "retro":                        # burning retrorockets, fixed over each step
            st["n"] = sum(1 for tr in v.retro_t if tr - 1e-6 <= t < tr + v.retro_tb - 1e-6)
        k1 = rhs(t, y)
        o = dict(out)
        ph = st["ph"]
        if ph == "burn":
            if not v.prog:
                if st["guide"] != "hold" and t >= v.tarr - 1e-9:
                    st.update(guide="hold", held=o["tilt"])
                prog.append((t, o["tilt"]))
            if "sonic" not in ev and o["M"] >= 1:
                ev["sonic"] = t
            peak("maxq", o["q"], o["h"], o["M"])
            peak("gup", o["g"])
        elif ph != "tail" and st["td"] is None and o["h"] < 100e3:
            peak("gent", o["g"], o["h"])
        if st["td"] is None:
            trace.append((t, o["g"] * G0))
        if ph == "coast" and st["cap"]:
            fx = 1.7415e-4 * math.sqrt(2 * o["q"] / max(o["V"], 1.0) ** 2 / v.Rn) * o["V"] ** 3   # AER-M14
            peak("heat", fx)
            ev["load"] = ev.get("load", 0.0) + fx * h_
            if o["q"] < 0.01:
                ev.setdefault("quiet", [t, t])[1] = t
        peak("apo", o["h"])
        peak("vrel", o["V"])
        peak("vin", norm(o["U"]))
        if v.stop == "sep" and st["cap"]:
            return ev
        falling = dot(o["X"], o["U"]) < 0
        if ph == "coast" and falling and "g05" not in ev and o["g"] >= 0.05 and o["h"] < 150e3:
            ev["g05"] = (t, o["h"])
        if v.rec and (not rec or t - rec[-1][0] >= v.rec - 1e-9):
            rec.append((t, o["h"], o["V"], norm(o["U"]), o["g"], o["q"], o["M"], place(o["X"], t)[0], y[6]))
        h_ = dt if ph != "coast" or o["h"] < 120e3 else 10 * dt
        if st["tm"] is not None and t > st["tm"] + 10:
            h_ = 5 * dt                                # steady descent under the open main parachute
        stops = []
        if ph == "burn":
            stops += [v.t1, v.t1 + v.kick / v.rate, v.tarr]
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
                                 rng=place(o["X"], t)[0], m=y[6], g=o["g"], sensed=y[7], M=o["M"], tilt=DEG(o["tilt"]))
                prog.append((t, o["tilt"]))
                st.update(ph="tail", tc=t, held=o["tilt"])
                if v.stop == "cut":
                    return ev
        elif ph == "tail" and t - st["tc"] > 8 * v.tau:
            st["ph"] = "coast"
        elif ph == "retro" and t >= v.t_jett - 1e-9:
            st["ph"] = "coast"
            y[6] = v.mentry
        if v.cap and st["tc"] is not None and not st["cap"] and t >= st["tc"] + v.tsep - 1e-9:
            ax = axis(st["held"])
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
    vz = -dot(o["w"], o["X"]) / o["r"]
    back = min(0.0, o["h"] / vz) if vz > 0 else 0.0       # back to the instant of zero height
    t += back
    rng, l, lo = place([a + b * back for a, b in zip(y[0:3], y[3:6])], t)
    ev["land"] = dict(t=t, rng=rng, lat=DEG(l), lon=v.lon + DEG(lo), V=o["V"])
    ev["rec"], ev["trace"] = rec, trace
    ev["prog"] = ([a for a, _ in prog], [b for _, b in prog])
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


CD = 0.975                                                        # PRP-M2 throat discharge coefficient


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
        At = F / (CD * pc * 1e5 * Iv * G0 / cs - 101325 * eps)
        Dt = math.sqrt(4 * At / math.pi)
    md = CD * pc * 1e5 * At / cs
    return dict(Iv=Iv, Isl=F / (md * G0), mdot=md, Dt=Dt, De=Dt * math.sqrt(eps), Ae=At * eps, Iid=Iid, cs=cs, cid=rocket(mr, pc, eps)[0], Tc=a[3], pe=a[2])


# ------------------------------------------------------------------ vehicles
# Shapes for the AER-M8 build-up, m and m2, from the published length and diameter. Nose angle, fin area and tail are estimates (U).
# MR-3: the capsule's 20 degree cone, capsule and booster to 21.5 m, four small fins. The lattice escape tower is left out.
# V-2: 14 m, a 5 m nose replaced by its cone, the tail narrowing to 1.0 m over 4 m, four large fins.
A_ = lambda d: math.pi * d * d / 4
RED = dict(L=21.5, d=1.892, Swet=122.0 + 10.0, cone=20.0, Afront=A_(1.892), Atail=0.0, tail=0.0, Ab=A_(1.778), Ae=0.483, pe=9e4)
A4 = dict(L=14.0, d=1.651, Swet=57.0 + 16.0, cone=9.4, Afront=A_(1.651), Atail=A_(1.651) - A_(1.0), tail=4.7, Ab=A_(1.0), Ae=0.387, pe=9e4)
COMMON = dict(kF=1., kI=1., kV=1., kA=1., kD=1., kDc=1., kP=1., kJ=1., ztop=1e9, CNa=3.0, prog=None, rate=0.67, tarr=1e9,
              ramp=([0, .01], [1, 1]), tau=0.38, wind=None, dt=0.05, rec=0, retro_t=None, cap=False)
THR, ISP, M0 = 78860 * LBF, 214.8, 66098 * LB                     # measured on MR-3: thrust and specific impulse at sea level, liftoff, S2
AE_A7 = (93565 - 82977) * LBF / 101325                            # A-7 exit area from its vacuum and sea-level thrust, S4
MR3 = dict(COMMON, lat=28.27, lon=-80.5733, az=102.0,             # geocentric latitude of 28.439 N (U); azimuth S2, section 8
           m0=M0, D=1.778, F0=THR, I0=ISP, Ae=AE_A7, mdry=(8195 + 4040) * LB,        # S2, S4, S1
           ramp=([0, 0.5], [0.85, 1.0]),                          # liftoff at 85% of rated thrust S2, rise time U
           body=RED, t1=15.0, kick=0.55, tarr=131.7,              # S2: tilt starts and stops, 0.67 deg/s
           cut="speed", vcut=3270.0, tcut=141.3,
           cap=True, tsep=9.5, dvsep=15 * FT, mcap=2855 * LB, mentry=2422 * LB, mmain=2316 * LB,    # S2; U; masses U, landing mass S8
           Dc=1.8928, Rn=0.9464 / (0.30 + 0.577 * 0.9464 / 2.03),          # effective nose radius by AER-M14 for a 2.03 m cap (U)
           CDc=([0, .9, 1.3, 30], [1.05, 1.05, 1.55, 1.55]),   # 1.55 on 30.27 sq ft S6; 1.05 below Mach 0.9 AER-M8
           retro_t=[314.0, 319.0, 324.0], retro_tb=10.0, retro_F=1000 * LBF, retro_I=230.0, retro_pitch=34.0, t_jett=374.0,  # S1; thrust U
           drogue_CDS=0.55 * A_(6 * FT), main_CDS=0.80 * A_(63 * FT),      # AER-M12 coefficients on S1 sizes
           reef=0.1, t_reef=3.0, h_drogue=21000 * FT, h_main=10000 * FT)   # S1; reefing time and reefed share U
MR4 = dict(MR3, az=100.0, m0=65976 * LB, F0=79220 * LBF, I0=217.4)         # S2
# MR-2 has no published liftoff mass, so it uses MR-3's. Its escape rocket, which gave the last of its speed, is replaced by a longer burn.
MR2 = dict(MR3, F0=82680 * LBF, I0=217.2, retro_t=None, mentry=2855 * LB, mdry=1500.0, tarr=1e9)
V2 = dict(COMMON, lat=54.0, lon=13.8, az=80.0, m0=12700.0, mdry=3893.0, D=1.651, F0=25000 * G0, I0=203.0,
          Ae=4000 * G0 / 101325, body=A4, t1=4.0, kick=5.0, rate=0.5, cut="timer", tcut=65.0)    # S7, S4; exit area and site U


def solve2(f, p, steps, tol):
    """Two-variable Newton: finite differences, Broyden updates, and a shorter step whenever the error grows."""
    p, r = np.array(p, float), f(p)
    for _ in range(6):
        J = np.column_stack([(f(p + np.eye(2)[k] * h) - r) / h for k, h in enumerate(steps)])
        for _ in range(8):
            if (abs(r) < tol).all():
                return dict(kick=float(p[0]), vcut=float(p[1]))
            d = -np.linalg.solve(J, r)
            d *= min(1.0, 0.08 / max(abs(d[0]), 1e-12), 100.0 / max(abs(d[1]), 1e-12))
            q = f(p + d)
            while np.linalg.norm(q / tol) > np.linalg.norm(r / tol) and abs(d[0]) > 1e-5:
                d = d / 3
                q = f(p + d)
            J += np.outer(q - r - J @ d, d) / (d @ d)
            p, r = p + d, q
    print("  WARNING: not converged, residual", r)
    return dict(kick=float(p[0]), vcut=float(p[1]))


def fit(v, apo, rng):
    """The two guidance settings, kick angle and cutoff speed, from apogee and range. A bisection on the path
    angle at cutoff finds the start, because a small change of kick moves the end of a gravity turn a long way."""
    lo, hi = 0.2, 1.6
    for _ in range(7):
        k = (lo + hi) / 2
        if fly(v, kick=k, dt=.1, stop="cut").get("cut", {"gam": -90.0})["gam"] > 48.0:      # no cutoff means it fell back
            lo = k
        else:
            hi = k

    def f(p):
        e = fly(v, kick=p[0], vcut=p[1], dt=.1)
        return np.array([e["apo"][1] - apo, e["land"]["rng"] - rng])
    return dict(v, **solve2(f, (k, v["vcut"]), (.02, 10.), np.array([20., 20.])))


def inject(v, ang, vin, top=False):
    """The same two settings from the published path angle from the vertical (deg) at cutoff and the inertial
    speed at cutoff, or the largest inertial speed of the ascent if top is set (m/s)."""
    def f(p):
        e = fly(v, kick=p[0], vcut=p[1], dt=.1, stop="sep" if top else "cut")
        return np.array([90 - e["cut"]["gam"] - ang, (e["vin"][1] if top else e["cut"]["Vi"]) - vin])
    return dict(v, **solve2(f, (v["kick"], v["vcut"]), (.02, 10.), np.array([.005, .05])))


# CRW-M12: NASA-STD-3001 limit for a seated, restrained, non-deconditioned person, chest to back: duration s, m/s2
AX = [(0.5, 186.0), (5.0, 157.0), (300.0, 73.5)]


def crew_ratio(trace):
    """Largest ratio of a load to the limit for the total time spent at or above it."""
    def lim(t):
        if t <= AX[0][0]:
            return AX[0][1]
        for (t0, a0), (t1, a1) in zip(AX, AX[1:]):
            if t <= t1:
                return a0 * (a1 / a0) ** (math.log(t / t0) / math.log(t1 / t0))
        return AX[-1][1]
    top, best = max(a for _, a in trace), (0.0, 0.0, 0.0)
    for i in range(1, 100):
        a = top * i / 100
        d = sum(q[0] - p[0] for p, q in zip(trace, trace[1:]) if p[1] >= a and q[1] >= a)
        if d > 0:
            best = max(best, (a / lim(d), a / G0, d))
    return best


def line(name, e):
    c, l = e["cut"], e["land"]
    print("  %-26s cutoff %6.1f s %5.1f km %5.0f m/s (inertial %5.0f) %4.1f deg %5.0f kg | max q %4.1f kPa at %4.1f s | up %4.2f g | apogee %5.1f km at %5.1f s | range %5.1f km, %5.1f s"
          % (name, c["t"], c["h"] / 1e3, c["V"], c["Vi"], c["gam"], c["m"], e["maxq"][1] / 1e3, e["maxq"][0], e["gup"][1], e["apo"][1] / 1e3, e["apo"][0], l["rng"] / 1e3, l["t"]))


def table(rec):
    print("  %6s %8s %8s %9s %6s %8s %6s %8s %8s" % ("t, s", "alt km", "air m/s", "inert m/s", "g", "q kPa", "Mach", "range km", "mass kg"))
    for r in rec:
        print("  %6.0f %8.2f %8.1f %9.1f %6.2f %8.2f %6.2f %8.1f %8.0f" % (r[0], r[1] / 1e3, r[2], r[3], r[4], r[5] / 1e3, r[6], r[7] / 1e3, r[8]))


def main():
    print(__doc__.split("\n")[0])
    head("SUB-V1 static fire, predicted by PRP-M2 from propellant, mixture, chamber pressure and nozzle")
    a7 = engine(1.324, 318 * 6894.757e-5, 3.61, 82977 * LBF)
    v2 = engine(1.13, 15.0, 2.83, 55000 * LBF)
    for n, e in (("A-7", a7), ("V-2", v2)):
        print("  %s: ideal vacuum %.1f s, delivered %.1f s vacuum and %.1f s sea level, flow %.1f kg/s, throat %.3f m, exit %.3f m, chamber %.0f K, exit pressure %.2f bar"
              % (n, e["Iid"], e["Iv"], e["Isl"], e["mdot"], e["Dt"], e["De"], e["Tc"], e["pe"]))
    case("SUB-V1", "A-7 sea-level specific impulse", a7["Isl"], 235.0, 0.05, "s", "S4")
    case("SUB-V1", "A-7 vacuum specific impulse", a7["Iv"], 265.0, 0.05, "s", "S4")
    case("SUB-V1", "A-7 propellant flow", a7["mdot"], 355 * LB, 0.05, "kg/s", "S4")
    fl_isp = (217.2 + 216.3 + 214.8 + 217.4) / 4
    case("SUB-V1", "A-7 sea level, against four flights", a7["Isl"], fl_isp, 0.05, "s", "S2")
    case("SUB-V1", "V-2 sea-level specific impulse", v2["Isl"], 203.0, 0.05, "s", "S4")
    case("SUB-V1", "V-2 vacuum specific impulse", v2["Iv"], 239.0, 0.05, "s", "S4")
    case("SUB-V1", "V-2 propellant flow", v2["mdot"], 286 * LB, 0.05, "kg/s", "S4")
    print("  c* implied by the published A-7 thrusts, area ratio, chamber pressure and flow %.0f m/s; ideal %.0f m/s"
          % (318 * 6894.757 * AE_A7 / 3.61 / (355 * LB), a7["cid"]))
    flow = MR3["F0"] / 214.8 / G0
    m142 = M0 - 142.0 * flow
    print("  MR-3 as measured: flow %.1f kg/s, vacuum specific impulse %.1f s; after 142 s %.0f kg left, %.0f kg above the empty mass, load %.2f g without drag"
          % (flow, 214.8 + 101325 * AE_A7 / flow / G0, m142, m142 - MR3["mdry"], (THR + 101325 * AE_A7) / m142 / G0))

    head("SUB-V2 Mercury-Redstone 3, prediction from the measured engine and the state at cutoff: 7,388 ft/s inertial, 41 deg from the vertical")
    p = inject(MR3, 41.0, 7388 * FT)
    pe = fly(p)
    print("  solved: kick %.4f deg, sensed cutoff speed %.1f m/s" % (p["kick"], p["vcut"]))
    line("prediction", pe)
    case("SUB-V2", "apogee", pe["apo"][1] / 1e3, 187.5, 0.05, "km", "S5")
    case("SUB-V2", "range", pe["land"]["rng"] / 1e3, 487.3, 0.05, "km", "S5")
    case("SUB-V2", "splashdown time", pe["land"]["t"], 922.0, 0.02, "s", "S1")
    for nm, ang, vi in (("planned angle, 41.8 deg", 41.8, 7388 * FT), ("speed 1% higher", 41.0, 7388 * FT * 1.01)):
        line(nm, fly(inject(p, ang, vi), dt=.1))
    tail = MR3["tau"] + (7530 * FT - pe["vin"][1]) / ((pe["gup"][1] - math.cos(RAD(41.0))) * G0)
    f = fly(p, tau=tail, dt=.1)
    print("  speed gained after cutoff: computed %.1f m/s, published %.1f m/s. An equivalent shutdown of %.2f s instead of %.2f s closes the gap:"
          % (pe["vin"][1] - pe["cut"]["Vi"], (7530 - 7388) * FT, tail, MR3["tau"]))
    line("longer shutdown", f)

    head("SUB-V3 Mercury-Redstone 3, kick and cutoff speed fitted to apogee and range")
    mr3 = fit(p, 187.5e3, 487.3e3)
    e = fly(mr3, rec=20.0)
    print("  fitted: kick %.4f deg, sensed cutoff speed %.1f m/s, final tilt %.1f deg from the launch vertical" % (mr3["kick"], mr3["vcut"], e["cut"]["tilt"]))
    line("fitted", e)
    l, c = e["land"], e["cut"]
    latg = geodetic(l["lat"])
    TGT = (27 + 13.7 / 60, 75 + 53 / 60)                          # splashdown point, S1
    miss = math.hypot(RAD(latg - TGT[0]) * RM, RAD(l["lon"] + TGT[1]) * RM * math.cos(RAD(27.23))) / 1e3
    burn = MR3["retro_t"][-1] + MR3["retro_tb"] - MR3["retro_t"][0]
    print("  cutoff Mach %.2f, path %.1f deg from the vertical, %.0f kg left, of which %.0f kg propellant; Mach 1 at %.1f s"
          % (c["M"], 90 - c["gam"], c["m"], c["m"] - mr3["mdry"], e["sonic"]))
    print("  separation %.1f s; retrofire at %.1f km; 0.05 g at %.1f s, %.1f km; entry peak at %.1f s, %.1f km; drogue %.1f s at %.0f m/s; main %.1f s at %.0f m/s, %.2f kPa; landing %.2f N %.2f W, %.1f m/s"
          % (e["sep"][0], e["retro"][1] / 1e3, e["g05"][0], e["g05"][1] / 1e3, e["gent"][0], e["gent"][2] / 1e3, e["drogue"][0], e["drogue"][2], e["main"][0], e["main"][2], e["main"][3] / 1e3, latg, -l["lon"], l["V"]))
    case("SUB-V3", "apogee", e["apo"][1] / 1e3, 187.5, 0.01, "km", "S5", fit=True)
    case("SUB-V3", "range", l["rng"] / 1e3, 487.3, 0.01, "km", "S5", fit=True)
    case("SUB-V3", "speed at cutoff, inertial, 7,388 ft/s", c["Vi"], 7388 * FT, 0.01, "m/s", "S1")
    case("SUB-V3", "maximum speed, inertial, 7,530 ft/s", e["vin"][1], 7530 * FT, 0.01, "m/s", "S5")
    case("SUB-V3", "maximum speed over the ground, 6,550 ft/s", e["vrel"][1], 6550 * FT, 0.01, "m/s", "S5")
    case("SUB-V3", "engine cutoff time", c["t"], 142.0, 0.02, "s", "S1")
    case("SUB-V3", "peak load going up", e["gup"][1], 6.2, 0.10, "g", "S1")
    case("SUB-V3", "maximum dynamic pressure", e["maxq"][1] / 1e3, 586 * PSF / 1e3, 0.10, "kPa", "S2")
    case("SUB-V3", "time of maximum dynamic pressure", e["maxq"][0], 84.0, 0.02, "s", "S1")
    case("SUB-V3", "time of apogee", e["apo"][0], 311.0, 0.02, "s", "S1")
    case("SUB-V3", "time of 0.05 g", e["g05"][0], 468.0, 0.02, "s", "S1")
    case("SUB-V3", "weightless time, cutoff to 0.05 g less retrofire", e["g05"][0] - c["t"] - burn, 304.0, 0.05, "s", "S2")
    case("SUB-V3", "peak entry load", e["gent"][1], 11.0, 0.10, "g", "S1")
    case("SUB-V3", "time of peak entry load", e["gent"][0], 500.0, 0.02, "s", "S1")
    case("SUB-V3", "drogue opening", e["drogue"][0], 578.0, 0.02, "s", "S1")
    case("SUB-V3", "main parachute opening", e["main"][0], 615.0, 0.02, "s", "S1")
    case("SUB-V3", "splashdown time", l["t"], 922.0, 0.02, "s", "S1")
    case("SUB-V3", "splashdown point, distance from 27.23 N 75.88 W", miss, 0.0, 10.0, "km", "S1", absolute=True)
    note("path at cutoff, degrees from the vertical", 90 - c["gam"], 41.0, "deg", "S2")
    note("speed at cutoff over the ground, 6,414 ft/s", c["V"], 6414 * FT, "m/s", "S2")
    note("height at cutoff, planned", c["h"] / 1e3, 60.96, "km", "S2")
    note("height of peak entry load", e["gent"][2] / 1e3, 83000 * FT / 1e3, "km", "S1")
    note("splashdown speed", l["V"], 30 * FT, "m/s", "S1")
    glat = lambda lat, lon: dict(land=dict(t=0, lat=DEG(math.atan(math.tan(RAD(lat)) * (1 - FL) ** 2)), lon=-lon))
    pub = glat(*TGT)
    a_, x_ = shift(pub, e, mr3)
    print("  the computed splashdown is %.1f km long and %.1f km to the %s of the published point" % (a_, abs(x_), "right" if x_ > 0 else "left"))
    c0 = math.radians(28.27)
    q_ = pub["land"]
    c1, dl = RAD(q_["lat"]), RAD(q_["lon"] + 80.5733)
    print("  the published point is %.1f km from the pad on a sphere, against the published range of 487.3 km"
          % (RM / 1e3 * math.acos(math.sin(c0) * math.sin(c1) + math.cos(c0) * math.cos(c1) * math.cos(dl))))
    a_, x_ = shift(pub, fly(mr3, az=105.0, dt=.1), mr3)
    print("  with a launch azimuth of 105 deg: %.1f km long and %.1f km to the %s" % (a_, abs(x_), "right" if x_ > 0 else "left"))
    vm = e["main"][1] / (l["t"] - e["main"][0])
    print("  mean speed under the main parachute: computed %.2f m/s, flight 3,048 m in 307 s = %.2f m/s, so the flight drag area was %.0f m2, coefficient %.2f on 63 ft"
          % (vm, 3048 / 307., MR3["main_CDS"] * (vm * 307 / 3048.) ** 2, 0.8 * (vm * 307 / 3048.) ** 2))
    ent = [z for z in e["trace"] if z[0] > e["apo"][0] + 60]
    print("  CRW-M12, seated chest-to-back limit, largest ratio of load to limit: entry %.2f (%.1f g for %.1f s), whole flight %.2f (%.1f g for %.1f s)" % (crew_ratio(ent) + crew_ratio(e["trace"])))
    print("  stagnation heating (AER-M14) peak %.1f W/cm2 at %.0f s, total %.0f J/cm2; dynamic pressure below 0.01 Pa from %.0f to %.0f s"
          % (e["heat"][1] / 1e4, e["heat"][0], e["load"] / 1e4, e["quiet"][0], e["quiet"][1]))
    table(e["rec"])

    head("SUB-V4 what the arc fixes whatever the booster was like: apogee and range fitted again with other boosters")
    spread = [(e["vin"][1], e["gent"][1], l["t"], c["t"], e["maxq"][1] / 1e3, e["gup"][1], e["maxq"][0])]
    for n, kw in (("published A-7, 235 s", dict(I0=235.0)), ("engine from PRP-M2", dict(I0=a7["Isl"], Ae=a7["Ae"] * 78860 / 82977)), ("thrust 97%", dict(kF=.97)),
                  ("liftoff mass 102%", dict(m0=mr3["m0"] * 1.02)), ("ascent drag x1.5", dict(kD=1.5)), ("5% of thrust lost, same flow", dict(kV=.95))):
        f = fly(fit(dict(mr3, **kw), 187.5e3, 487.3e3), dt=.1)
        spread.append((f["vin"][1], f["gent"][1], f["land"]["t"], f["cut"]["t"], f["maxq"][1] / 1e3, f["gup"][1], f["maxq"][0]))
        line(n, f)
    s = np.array(spread)
    for i, n in enumerate(("maximum speed m/s", "entry peak g", "flight time s", "cutoff time s", "max q kPa", "load going up g", "time of max q s")):
        print("  range over these variants, %-18s %.4g to %.4g" % (n, s[:, i].min(), s[:, i].max()))

    head("SUB-V5 Mercury-Redstone 4 and 2, predicted from each flight's own engine, speed and path angle")
    f = fly(inject(dict(MR4, kick=p["kick"], vcut=p["vcut"]), 41.0, 7580 * FT))
    line("MR-4", f)
    case("SUB-V5", "MR-4 apogee", f["apo"][1] / 1e3, 102.76 * 1.852, 0.05, "km", "S2")
    case("SUB-V5", "MR-4 range", f["land"]["rng"] / 1e3, 262.5 * 1.852, 0.05, "km", "S2")
    case("SUB-V5", "MR-4 maximum dynamic pressure", f["maxq"][1] / 1e3, 605.5 * PSF / 1e3, 0.10, "kPa", "S2")
    case("SUB-V5", "MR-4 peak load going up", f["gup"][1], 6.3, 0.10, "g", "S2")
    case("SUB-V5", "MR-4 peak entry load", f["gent"][1], 11.1, 0.10, "g", "S2")
    case("SUB-V5", "MR-4 weightless time", f["g05"][0] - f["cut"]["t"] - burn, 300.0, 0.05, "s", "S2")
    case("SUB-V5", "MR-4 flight time", f["land"]["t"], 937.0, 0.02, "s", "S5")
    a_, x_ = shift(glat(27 + 32.15 / 60, 75 + 45.95 / 60), f, MR4)
    print("  MR-4 splashdown %.1f km long and %.1f km to the %s of 27.536 N 75.766 W (S8)" % (a_, abs(x_), "right" if x_ > 0 else "left"))
    # MR-2's 8,590 ft/s is its largest speed, after the escape rocket had fired, so it is matched to the largest speed here
    g = fly(inject(dict(MR2, kick=p["kick"], vcut=p["vcut"] + 300), 40.4, 8590 * FT, top=True))
    line("MR-2", g)
    case("SUB-V5", "MR-2 apogee", g["apo"][1] / 1e3, 136.43 * 1.852, 0.05, "km", "S5")
    case("SUB-V5", "MR-2 range", g["land"]["rng"] / 1e3, 363.0 * 1.852, 0.05, "km", "S5")
    case("SUB-V5", "MR-2 peak entry load", g["gent"][1], 14.7, 0.10, "g", "S2")
    case("SUB-V5", "MR-2 flight time", g["land"]["t"], 999.0, 0.02, "s", "S5")

    head("SUB-V6 V-2, same code, no fitting, tilted for the longest range")
    ks = [5, 10, 15, 20, 25, 30, 35, 40, 45, 50]
    r = [fly(V2, kick=k, rate=k / 10., dt=.1)["land"]["rng"] for k in ks]
    i = int(np.argmax(r))
    lo, hi = ks[max(i - 1, 0)], ks[min(i + 1, len(ks) - 1)]
    for _ in range(14):
        a, b = lo + (hi - lo) / 3, hi - (hi - lo) / 3
        if fly(V2, kick=a, rate=a / 10., dt=.1)["land"]["rng"] < fly(V2, kick=b, rate=b / 10., dt=.1)["land"]["rng"]:
            lo = a
        else:
            hi = b
    k = (lo + hi) / 2
    v2v = dict(V2, kick=k, rate=k / 10.)
    f = fly(v2v)
    print("  kick for longest range %.1f deg over 10 s, final tilt %.1f deg" % (k, f["cut"]["tilt"]))
    line("V-2, 65 s burn", f)
    for tb in (67., 68., 70.):
        line("V-2, cutoff at %g s" % tb, fly(v2v, tcut=tb))
    line("V-2, flow 286 lb/s", fly(v2v, I0=V2["F0"] / G0 / (286 * LB)))
    line("V-2, all drag halved", fly(v2v, kD=0.5))
    case("SUB-V6", "V-2 maximum speed, 65 s burn", f["vrel"][1], 1600.0, 0.05, "m/s", "S7")
    case("SUB-V6", "V-2 range, 65 s burn", f["land"]["rng"] / 1e3, 320.0, 0.10, "km", "S7")
    case("SUB-V6", "V-2 peak altitude, 65 s burn", f["apo"][1] / 1e3, 88.0, 0.10, "km", "S8")
    note("V-2 speed of sound reached", f["sonic"], 25.0, "s", "S7")
    note("V-2 maximum speed, against the 5,400 km/h also given", f["vrel"][1], 1500.0, "m/s", "S7")
    note("V-2 height at cutoff", f["cut"]["h"] / 1e3, 35.0, "km", "S7")
    note("V-2 mass at cutoff", f["cut"]["m"], 4040.0, "kg", "S7")

    head("SUB-V7 numerical checks")
    a, b = fly(mr3, dt=.05), fly(mr3, dt=.025)
    print("  Live steps of 10 ms from liftoff to splashdown: %.0f; at 1.4 and 10 million operations a second %.1f and %.1f billion" % (e["land"]["t"] / .01, 1.4e-3 * e["land"]["t"], .01 * e["land"]["t"]))
    case("SUB-V7", "range, 50 ms against 25 ms steps", a["land"]["rng"], b["land"]["rng"], 1e-4, "m", "A")
    case("SUB-V7", "entry peak, 50 ms against 25 ms steps", a["gent"][1], b["gent"][1], 1e-3, "g", "A")

    head("SUB-S sensitivity of the splashdown point, km along track / km to the right, and apogee km")
    # the nominal tilt is stored against time and flown open loop, as the Redstone's program was
    mr3 = dict(mr3, prog=fly(mr3, dt=.1)["prog"])
    base = fly(mr3, dt=.1)
    print("  stored program against live guidance: range %+.2f km" % ((base["land"]["rng"] - e["land"]["rng"]) / 1e3))
    modes = (("cutoff on speed", {}), ("cutoff on timer", dict(cut="timer", tcut=base["cut"]["t"])),
             ("burn to depletion", dict(cut="depletion", mdry=base["cut"]["m"])))
    W = lambda d, x, top=1e9: (lambda h: (d, x) if h < top else (0.0, 0.0))

    def seat_wind(name):                            # tables of oracles/seat/winds, see AER-M5
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../oracles/seat/winds", name), encoding="utf-8") as f:
            return list(csv.DictReader(x for x in f if x[0] != "#"))
    S5, C5 = math.sin(RAD(102)), math.cos(RAD(102))  # heading 102 deg
    may = [[float(r[k]) for k in ("height_km", "east", "north", "east_spread", "north_spread")] for r in seat_wind("canaveral.csv") if r["month"] == "5"]
    day = [(float(r["height_m"]), float(r["speed_mps"]), RAD(float(r["from_deg"]))) for r in seat_wind("1961-05-05.csv")]
    kms, zs = [1e3 * r[0] for r in may], [r[0] for r in day]

    def along(X, east, north):                      # wind along the track and to its right, from columns of east and north
        return lambda h: (tab(X, [e * S5 + n * C5 for e, n in zip(east, north)], h), tab(X, [e * C5 - n * S5 for e, n in zip(east, north)], h))
    mean_wind = along(kms, [r[1] for r in may], [r[2] for r in may])                            # mean of all May days at Cape Canaveral
    day_wind = along(zs, [-V * math.sin(d) for _, V, d in day], [-V * math.cos(d) for _, V, d in day])   # balloon of the launch morning
    def random_wind(h):                             # one standard deviation along the track
        return tab(kms, [math.hypot(r[3] * S5, r[4] * C5) for r in may], h), 0.0
    items = (("thrust +1%", dict(kF=1.01)), ("specific impulse +1%", dict(kI=1.01)), ("liftoff mass +1%", dict(m0=mr3["m0"] * 1.01)),
             ("ascent drag +10%", dict(kD=1.1)), ("capsule drag +10%", dict(kDc=1.1)), ("air density +10% everywhere", dict(kA=1.1)),
             ("tilt program +1%", dict(kP=1.01)), ("cutoff speed +0.1%", dict(vcut=mr3["vcut"] * 1.001)), ("cutoff 0.1 s late", dict(late=.1)),
             ("launch heading +1 deg", dict(az=103.0)), ("tailwind 10 m/s, all heights", dict(wind=W(10, 0))),
             ("crosswind 10 m/s, all heights", dict(wind=W(0, 10))), ("tailwind 10 m/s, below 3 km", dict(wind=W(10, 0, 3048.))),
             ("crosswind 10 m/s, below 3 km", dict(wind=W(0, 10, 3048.))), ("mean wind of AER-M5", dict(wind=mean_wind)),
             ("wind of the launch morning", dict(wind=day_wind)),
             ("random wind of AER-M5, 1 sigma", dict(wind=random_wind)), ("shutdown 0.1 s longer", dict(tau=0.48)),
             ("retrofire pitch +5 deg", dict(retro_pitch=39.0)), ("retrofire pitch reversed", dict(retro_pitch=-34.0)), ("no retrofire", dict(retro_t=None)))
    tabl = {}
    print("  %-32s" % "" + "".join("%28s" % m[0] for m in modes))
    for n, kw in items:
        row = "  %-32s" % n
        for mname, mk in modes:
            v = dict(mr3, **mk)
            r = dict(kw)
            if r.pop("late", None):
                r = dict(cut="timer", tcut=base["cut"]["t"] + 0.1)
            f = fly(v, dt=.1, **r)
            d = shift(base, f, mr3)
            tabl[n, mname] = d
            row += "%10.2f /%6.2f, %+6.2f  " % (d[0], d[1], (f["apo"][1] - base["apo"][1]) / 1e3)
        print(row)
    # one standard deviation: PRE-M2 unit spreads for thrust, specific impulse and drag; the rest are our estimates (see the document)
    sig = (("thrust +1%", 0.7), ("specific impulse +1%", 0.5), ("liftoff mass +1%", 0.3), ("ascent drag +10%", 0.05),
           ("capsule drag +10%", 0.3), ("tilt program +1%", 0.5), ("random wind of AER-M5, 1 sigma", 1.0), ("air density +10% everywhere", 0.3))
    for mname, _ in modes:
        t = [(k * tabl[n, mname][0], n) for n, k in sig] + ([(3 * tabl["cutoff speed +0.1%", mname][0], "accelerometer 0.3%")] if mname == "cutoff on speed" else [])
        print("  one-sigma along-track error, %-18s %.1f km, largest part %.1f km from %s"
              % ((mname, math.sqrt(sum(x * x for x, _ in t))) + (lambda z: (abs(z[0]), z[1]))(max(t, key=lambda z: abs(z[0])))))

    f = fly(mr3, dt=.1, body=dict(RED, measured=True))
    d = shift(base, f, mr3)
    print("  nose drag near the speed of sound by the measured table of AER-M8: %+.1f km, apogee %+.2f km, max q %.2f against %.2f kPa, cutoff %+.2f s, up %+.3f g"
          % (d[0], (f["apo"][1] - base["apo"][1]) / 1e3, f["maxq"][1] / 1e3, base["maxq"][1] / 1e3, f["cut"]["t"] - base["cut"]["t"], f["gup"][1] - base["gup"][1]))

    head("SUB-A what leaving a model out costs: along track km / right km, apogee km, splashdown s, with the stored program and cutoff on speed")
    for n, kw in (("no oblateness (J2)", dict(kJ=0.0)), ("no air above 86 km", dict(ztop=86e3)), ("no shutdown tail", dict(tau=0.005)),
                  ("no thrust gain with height", dict(Ae=0.0)), ("no drag going up", dict(kD=0.0)), ("no separation impulse", dict(dvsep=0.0)),
                  ("half the retro impulse", dict(retro_F=500 * LBF)), ("instant full parachutes", dict(reef=1.0))):
        f = fly(mr3, dt=.1, **kw)
        d = shift(base, f, mr3)
        print("  %-30s %8.2f /%6.2f  %+7.2f  %+7.1f   max q %.1f kPa, cutoff %.1f s, up %.2f g, entry %.2f g"
              % (n, d[0], d[1], (f["apo"][1] - base["apo"][1]) / 1e3, f["land"]["t"] - base["land"]["t"], f["maxq"][1] / 1e3, f["cut"]["t"], f["gup"][1], f["gent"][1]))

    bad = [r for r in ROWS if not r[2] and not r[3]]
    n = [r for r in ROWS if not r[3]]
    print("\n%d of %d cases inside tolerance, not counting %d fitted. Misses: %s" % (len(n) - len(bad), len(n), len(ROWS) - len(n), "; ".join(r[0] + " " + r[1] for r in bad) or "none"))
    print("run time %.1f s" % (time.time() - T_START))


if __name__ == "__main__":
    main()
