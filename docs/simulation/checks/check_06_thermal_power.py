"""Design evidence for docs/simulation/06-thermal-and-power.md. Not game code.

Reproduces the worked numbers in the document and runs every validation case
marked "checked". Standard library, numpy and scipy only.
Run: python check_06_thermal_power.py
"""
from math import (acos, asin, atan, cos, degrees, exp, log, log10, pi, radians, sin,
                  sqrt, tan)
import csv
import os
import time

import numpy as np
from scipy.integrate import quad
from scipy.optimize import brentq, curve_fit, minimize_scalar

SIG = 5.670374419e-8   # W/(m2 K4), reference/constants.md
S0 = 1361.0            # W/m2 at 1 au
AU = 149597870700.0    # m
RSUN = 695700e3        # m, nominal solar radius
F = 96485.33212        # C/mol
T_SPACE = 2.725        # K
YEAR = 365.25 * 86400.0
T0_CLOCK = time.time()
RESULTS = []


def head(t):
    print("\n== " + t)


def case(cid, name, got, pub, tol, unit="", absolute=False, fit=False):
    """tol is relative unless absolute=True. fit=True marks a case with an input
    chosen after seeing the answer; it is reported but never counted as a pass.

    Tolerances are the defaults of 00-foundations.md: 1e-6 for analytic cases,
    5% for performance, 10% for temperature differences, 10 K for absolute
    temperatures, 5 K and 2 points of charge for time warp. Exceptions are V1
    (first-order time step, 0.1 K) and V4 (5 K, tighter than the default).
    """
    err = got - pub if absolute else (got - pub) / pub
    ok = abs(err) <= tol
    word = "FIT" if fit else "PASS" if ok else "MISS"
    e = f"{err:+.3g} {unit}" if absolute else f"{100*err:+.1f}%"
    t = f"{tol:g} {unit}" if absolute else f"{100*tol:g}%"
    RESULTS.append((cid, word))
    print(f"{cid:9s} {name:58s} computed {got:11.5g} published {pub:11.5g} "
          f"{unit:6s} error {e:>12s} tol {t:>8s} {word}")


def val(name, x, unit=""):
    print(f"    {name:70s} {x:12.5g} {unit}")


# ------------------------------------------------------------------ geometry
def f_plate_sphere(lam, H):
    """View factor, small plate to sphere. lam: angle normal-to-nadir, H = r/R."""
    lh = acos(1 / H)
    if lam <= lh:
        return cos(lam) / H**2
    if lam >= pi - lh:
        return 0.0
    s = sqrt(H * H - 1)
    ct = cos(lam) / sin(lam)
    return max(0.0, 0.5 - asin(min(1.0, s / (H * sin(lam)))) / pi
               + (cos(lam) * acos(max(-1.0, min(1.0, -s * ct)))
                  - s * sqrt(max(0.0, 1 - (H * cos(lam))**2))) / (pi * H * H))


def f_quad(lam, H, xi=None, n=400, m=400):
    """Numerical reference for the view factor, and for the sunlit-weighted one."""
    mu = 1 - (1 - 1 / H) * (np.arange(n) + .5) / n
    ph = (np.arange(m) + .5) / m * 2 * pi
    MU, PH = np.meshgrid(mu, ph, indexing="ij")
    S = np.sqrt(1 - MU**2)
    x, y, z = S * np.cos(PH), S * np.sin(PH), MU
    dz = z - H
    d2 = x * x + y * y + dz * dz
    d = np.sqrt(d2)
    c1 = np.clip((sin(lam) * x - cos(lam) * dz) / d, 0, None)
    c2 = np.clip(-(x * x + y * y + z * dz) / d, 0, None)
    w = c1 * c2 / (pi * d2) * (1 - 1 / H) / n * 2 * pi / m
    if xi is not None:
        w = w * np.clip(x * sin(xi) + z * cos(xi), 0, None)
    return float(w.sum())


def f_exact(lam, H):
    """View factor by integrating over the cone of directions that meets the sphere."""
    A, B = cos(lam), sin(lam)

    def ring(t):
        a, b = A * cos(t), B * sin(t)
        if a >= b:
            return sin(t) * 2 * pi * a
        if a <= -b:
            return 0.0
        p = acos(-a / b)
        return sin(t) * 2 * (a * p + b * sin(p))
    tm = asin(1 / H)
    brk = sorted({min(tm, abs(pi / 2 - lam)), 0.0, tm})
    return sum(quad(ring, u, v, epsabs=1e-13, epsrel=1e-13)[0]
               for u, v in zip(brk, brk[1:])) / pi


# ------------------------------------------------------------------ THP-M1
ITER = []


def net_step(T, C, G, R, Rs, Q, dt, Ts=T_SPACE, tol=0.01, cap=12, pin=None):
    """Backward Euler, Newton to 0.01 K, dense solve (THP-M1).

    G: conductance W/K, R: radiative area m2 (both symmetric), Rs: to space.
    pin: {node: melting temperature} for nodes that are partly melted.
    Returns new temperatures and the heat sent to space, booked from the last
    linearization so that the energy ledger closes to round-off. With pin, also
    the net heat into each pinned node.
    """
    a, bb = C / dt + G.sum(1), SIG * (R.sum(1) + Rs)
    c = C / dt * T + Q + G @ T + SIG * (R @ T**4) + SIG * Rs * Ts**4
    with np.errstate(divide="ignore"):
        Tk = np.minimum(np.where(a > 0, c / np.where(a > 0, a, 1), np.inf),
                        np.where(bb > 0, np.abs(c / np.where(bb > 0, bb, 1))**.25, np.inf))
    Tk = np.maximum(Tk, T_SPACE)
    for _ in range(3):
        Tk = (c + 3 * bb * Tk**4) / (a + 4 * bb * Tk**3)
    Tk = np.maximum(Tk, T_SPACE)
    for i, Tm in (pin or {}).items():
        Tk[i] = Tm
    for it in range(cap):
        T3, T4 = Tk**3, Tk**4
        A = np.diag(a + 4 * T3 * bb) - G - 4 * SIG * R * T3[None, :]
        b = (C / dt * T + Q + 3 * T4 * bb - 3 * SIG * (R @ T4) + SIG * Rs * Ts**4)
        A0, b0 = A, b
        if pin:
            A, b = A.copy(), b.copy()
            for i, Tm in pin.items():
                A[i, :] = 0
                A[i, i], b[i] = 1.0, Tm
        prev = Tk
        new = np.linalg.solve(A, b)
        Tk = np.minimum(new, 1.5 * prev)
        if np.abs(new - prev).max() < tol:
            break
    ITER.append(it + 1)
    qsp = float((SIG * Rs * (4 * prev**3 * Tk - 3 * prev**4 - Ts**4)).sum())
    if pin is None:
        return Tk, qsp
    return Tk, qsp, {i: float(b0[i] - A0[i] @ Tk) for i in pin}


def melt_step(T, x, node, Tm, E, C, G, R, Rs, Q, dt, **kw):
    """One step with a node that can freeze or melt (THP-M1). x: melted fraction,
    E: latent heat of the node, J."""
    part = 0 < x < 1
    T, qsp, w = net_step(T, C, G, R, Rs, Q, dt, pin={node: Tm} if part else {}, **kw)
    if part:
        y = x + w[node] * dt / E
        x = min(1.0, max(0.0, y))
        T[node] = Tm + (y - x) * E / C[node]
    elif (x == 1 and T[node] < Tm) or (x == 0 and T[node] > Tm):
        y = x + C[node] * (T[node] - Tm) / E
        x = min(1.0, max(0.0, y))
        T[node] = Tm + (y - x) * E / C[node]
    return T, x, qsp


def analytic_cases():
    head("Analytic cases")
    # V1 radiating plate, closed form 1/T^3 = 1/T0^3 + 3 e s t/(C/A)
    C, eps, T0, t = 10000.0, 0.85, 350.0, 3600.0
    exact = (T0**-3 + 3 * eps * SIG * t / C) ** (-1 / 3)
    T = np.array([T0])
    z = np.zeros((1, 1))
    for _ in range(int(t)):
        T, _q = net_step(T, np.array([C]), z, z, np.array([eps]),
                         np.zeros(1), 1.0, Ts=0.0)
    case("THP-V1", "radiating plate, 1 h at 1 s steps", T[0], exact, 0.1, "K", True)

    # V2 energy ledger over one day of a random 24-node network
    rng = np.random.default_rng(6)
    n = 24
    G = rng.uniform(0, 2, (n, n)) * (rng.uniform(size=(n, n)) < .2)
    G = np.triu(G, 1)
    G = G + G.T
    R = rng.uniform(0, .1, (n, n)) * (rng.uniform(size=(n, n)) < .2)
    R = np.triu(R, 1)
    R = R + R.T
    C = rng.uniform(2e3, 2e5, n)
    Rs = rng.uniform(0, 1, n)
    T = rng.uniform(150, 400, n)
    Q = rng.uniform(0, 300, n)
    e0, ein, eout = (C * T).sum(), 0.0, 0.0
    for _ in range(3600):
        T, q = net_step(T, C, G, R, Rs, Q, 1.0)
        ein += Q.sum()
        eout += q
    resid = abs((C * T).sum() - e0 - ein + eout) / ein
    case("THP-V2", "energy ledger residual / heat input", resid, 0.0, 1e-9, "", True)

    # V25 stored heat through a change of network: 40 nodes to 12 and back
    C = rng.uniform(2e3, 2e5, 40)
    T = rng.uniform(150, 400, 40)
    g = np.sort(np.concatenate([np.arange(12), rng.integers(0, 12, 28)]))
    summed = lambda v: np.bincount(g, v, 12)
    Tc = summed(C * T) / summed(C)
    off = T - Tc[g]
    r1 = abs((summed(C) * Tc).sum() / (C * T).sum() - 1)
    z = np.zeros((12, 12))
    for _ in range(600):
        Tc, q = net_step(Tc, summed(C), z, z, np.full(12, .5), np.zeros(12), 10.0)
    C2 = C * rng.uniform(.8, 1.0, 40)          # capacities have changed meanwhile
    T2 = Tc[g] + off - (summed(C2 * off) / summed(C2))[g]
    r2 = abs((C2 * T2).sum() / (summed(C2) * Tc).sum() - 1)
    case("THP-V25", "stored heat, 40 nodes to 12 and back", max(r1, r2), 0.0, 1e-9, "", True)

    # V3 view factor closed form against quadrature
    worst = max(abs(f_plate_sphere(radians(l), H) - f_exact(radians(l), H))
                for H in (1.0627, 1.5, 6.6) for l in (0, 45, 80, 90, 100, 120))
    case("THP-V3", "plate-to-sphere view factor, worst of 18", worst, 0.0, 1e-6, "", True)

    # V4 loop radiator as built in THP-M5: per segment one fluid outlet node and
    # one wall node. Reference: the continuous equations, 4,000 steps along the flow.
    mcp, Ae, Tin = 1000.0, 85.0, 400.0
    for ntu in (12., 4.):
        wall = lambda T, u, e: brentq(lambda w: u * (T - w) - SIG * e * w**4, 1, T)
        dT = lambda T: -ntu * (T - wall(T, ntu * mcp, Ae))
        T, n = Tin, 4000
        for _ in range(n):
            T += dT(T + .5 / n * dT(T)) / n
        x = Tin
        for _ in range(4):
            u = mcp * (1 - exp(-ntu / 4))
            x -= u / mcp * (x - wall(x, u, Ae / 4))
        case(f"THP-V4{'a' if ntu == 12 else 'b'}",
             f"radiator outlet, 4 segments, {ntu:.0f} transfer units", x, T, 5, "K", True)

    # V5 best cold temperature for least radiator area at fixed electric power
    best = lambda f: minimize_scalar(lambda x: (1 / (f * (1 - x)) - 1) / x**4,
                                     bounds=(.4, .97), method="bounded",
                                     options=dict(xatol=1e-10)).x
    case("THP-V5", "Tcold/Thot for least radiator area, ideal cycle", best(1.0), .75, 1e-6)
    val("same, at 55% of ideal", best(.55))

    # V17 sudden heating of light nodes, THP-M1 iteration rule
    z = np.zeros((1, 1))
    T = np.array([122.])
    T, _q = net_step(T, np.zeros(1), z, z, np.array([.8]), np.array([1100.]), 1.0)
    case("THP-V17a", "node without heat capacity, 10 W to 1,100 W, one step", T[0],
         (1100 / (.8 * SIG) + T_SPACE**4)**.25, 1e-6, "K")
    val("   iterations used", ITER[-1])
    # A 10 m2 wing leaves shadow in Coast. After an event the step goes back to 5 s. It
    # doubles, up to 1 h, whenever no node changed by more than 5 K in the last step.
    Cw, Aw, Qw = np.array([40e3]), np.array([17.]), np.array([8710.])
    ref, x = [110.], np.array([110.])
    for _ in range(8 * 3600):
        x, _q = net_step(x, Cw, z, z, Aw, Qw, 1.)
        ref.append(x[0])
    y, _q = net_step(np.array([110.]), Cw, z, z, Aw, Qw, 3600.)
    val("10 m2 wing leaving shadow, a single 1 h step: error", y[0] - ref[3600], "K")
    y, t, dt, w, k = np.array([110.]), 0, 5, 0.0, 0
    while t + dt <= 8 * 3600:
        old = y
        y, _q = net_step(y, Cw, z, z, Aw, Qw, float(dt))
        t, k = t + dt, k + 1
        w = max(w, abs(y[0] - ref[t]))
        dt = min(3600, 2 * dt) if abs(y[0] - old[0]) < 5 else dt
    case("THP-V17b", "the same with the THP-M1 step rule, worst at any time", w, 0, 5, "K", True)
    val("   steps taken in 8 h", k)
    # five separate sheets without heat capacity, sunrise
    e = .03 / (2 - .03)
    R5 = np.zeros((5, 5))
    for i in range(4):
        R5[i, i + 1] = R5[i + 1, i] = e
    y, _q = net_step(np.full(5, 40.), np.zeros(5), np.zeros((5, 5)), R5,
                     np.array([.6, 0, 0, 0, .03]), np.array([700., 0, 0, 0, 0]), 1.0)
    val("   five sheets lit from 40 K: iterations", ITER[-1])
    val("      first and last sheet", y[0], "K")
    val("", y[4], "K")

    # V18 freezing: constant loss from a node of glycol and water
    m, cp, Lh, Tm = 2.0, 3500., 200e3, 240.
    T, x, t = np.array([290.]), 1.0, 0.0
    tf = (m * cp * (290 - Tm) + m * Lh + m * cp * 10) / 100.
    n = 1000
    for _ in range(n):
        T, x, _q = melt_step(T, x, 0, Tm, m * Lh, np.array([m * cp]), z, z, np.zeros(1),
                             np.array([-100.]), tf / n)
    case("THP-V18a", "freezing through the melting point, end temperature", T[0], Tm - 10, 1e-6, "K")
    # A stopped loop segment: tube wall and fluid joined by G0 = 5.8 pi k L
    G0 = 5.8 * pi * .37 * 10.
    val("static conductance, 10 m of tube with glycol and water", G0, "W/K")
    Gm = np.array([[0, G0], [G0, 0]])
    Cm, Rm = np.array([3e3, 5 * cp]), np.zeros((2, 2))
    for dt in (1., 120.):
        T, x, t = np.array([280., 280.]), 1.0, 0.0
        e0, ein, eout = (Cm * T).sum() + x * 5 * Lh, 0.0, 0.0
        while x > 0:
            T, x, q = melt_step(T, x, 1, Tm, 5 * Lh, Cm, Gm, Rm, np.array([.5, 0]),
                                np.zeros(2), dt)
            eout += q * dt
            t += dt
        frz = t
        while x < 1:
            T, x, q = melt_step(T, x, 1, Tm, 5 * Lh, Cm, Gm, Rm, np.array([.5, 0]),
                                np.array([300., 0]), dt)
            ein += 300 * dt
            eout += q * dt
            t += dt
        val(f"stopped loop, 5 kg, 0.5 m2 to space, {dt:.0f} s steps: frozen after", frz / 3600, "h")
        val("      thawed by a 300 W heater after another", (t - frz) / 3600, "h")
        r = abs((Cm * T).sum() + x * 5 * Lh - e0 - ein + eout) / eout
        if dt == 1:
            case("THP-V18b", "energy ledger over that freeze and thaw", r, 0, 1e-6, "", True)


# ------------------------------------------------------------------ THP-M2
def heating_tables():
    head("Albedo factor g(H, zenith angle), nadir plate (table in THP-M2)")
    xis = (0, 30, 60, 75, 90, 105, 120, 150)
    print("      H   " + "".join(f"{x:>8d}" for x in xis))
    for H in (1.02, 1.06, 1.2, 1.5, 2, 3, 6.6, 60):
        F0 = f_quad(0, H)
        print(f"   {H:6.2f} " + "".join(f"{f_quad(0, H, radians(x))/F0:8.3f}" for x in xis))
    w = 0.0
    for H in (1.06, 1.2, 1.5, 2.0):
        for l in (30, 60, 90):
            for x in (0, 30, 60, 80):
                Fl = f_quad(radians(l), H)
                fr = f_quad(radians(l), H, radians(x))
                g = f_quad(0, H, radians(x)) / f_quad(0, H)
                w = max(w, abs(fr - g * Fl))
    val("tilted plate error, worst, Earth: incident reflected light", w * .3 * S0, "W/m2")


# ------------------------------------------------------------------ THP-M8
def regolith(P=2.55024e6, S=S0, A0=.12, a=.06, b=.25, eps=.95, ks=7.4e-4,
             kd=3.4e-3, rs=1100., rd=1800., H=.06, Q=.018, nz=10, dt=21600.,
             ncyc=12, z1=.004, gr=1.45):
    dz = z1 * gr ** np.arange(nz)
    ze = np.concatenate([[0], np.cumsum(dz)])
    z = .5 * (ze[1:] + ze[:-1])
    rho = rd - (rd - rs) * np.exp(-z / H)
    kc = kd - (kd - ks) * (rd - rho) / (rd - rs)
    c = (-3.6125, 2.7431, 2.3616e-3, -1.2340e-5, 8.9093e-9)
    T, Ts = np.full(nz, 240.), 250.
    n = int(round(P / dt))
    dt = P / n
    for _ in range(ncyc):
        out = []
        for i in range(n):
            ci = max(0., cos(2 * pi * (i + 1) / n))
            th = acos(min(1., ci))
            q = (1 - min(1, A0 + a * (th / (pi / 4))**3 + b * (th / (pi / 2))**8)) * S * ci
            cp = np.maximum(c[0] + T * (c[1] + T * (c[2] + T * (c[3] + T * c[4]))), 20.)
            k = kc * (1 + 2.7 * (T / 350)**3)
            G = np.zeros(nz + 1)
            G[1:nz] = 2 / (dz[:-1] / k[:-1] + dz[1:] / k[1:])
            Gs = 2 * kc[0] * (1 + 2.7 * (Ts / 350)**3) / dz[0]
            C = rho * cp * dz / dt
            for _it in range(3):
                den = 4 * eps * SIG * Ts**3 + Gs
                r0, g0 = (q + 3 * eps * SIG * Ts**4) / den, Gs / den
                di = C + G[:-1] + G[1:]
                rh = C * T
                di[0] += Gs * (1 - g0)
                rh[0] += Gs * r0
                rh[-1] += Q
                cc, dd = np.zeros(nz), np.zeros(nz)
                cc[0], dd[0] = -G[1] / di[0], rh[0] / di[0]
                for j in range(1, nz):
                    m = di[j] + G[j] * cc[j - 1]
                    cc[j], dd[j] = -G[j + 1] / m, (rh[j] + G[j] * dd[j - 1]) / m
                Tn = np.zeros(nz)
                Tn[-1] = dd[-1]
                for j in range(nz - 2, -1, -1):
                    Tn[j] = dd[j] - cc[j] * Tn[j + 1]
                Ts = r0 + g0 * Tn[0]
            T = Tn
            out.append(Ts)
    return np.array(out)


def moon():
    head("Lunar surface (THP-M8)")
    fine = regolith(nz=40, gr=1.1, z1=.001, dt=1800., ncyc=8)
    o = regolith()
    n = len(o)
    val("10-layer grid, 6 h step: worst difference from 40-layer, 0.5 h grid",
        max(abs(o.max() - fine.max()), abs(o.min() - fine.min()),
            abs(o[n // 2] - fine[len(fine) // 2])), "K")
    case("THP-V6a", "Moon equator, noon", o.max(), 385, 10, "K", True)
    case("THP-V6b", "Moon equator, midnight", o[n // 2], 101, 10, "K", True)
    case("THP-V6c", "Moon equator, before sunrise", o.min(), 95, 10, "K", True)
    val("same run, mean surface temperature", o.mean(), "K")
    val("floor of a crater heated only by 0.018 W/m2 from below",
        (0.018 / (.95 * SIG))**.25, "K")


# Earth: air climate where a site file gives none, and the ground under it (Tuned)
CLIMATE = {  # class: yearly half-range per degree of latitude, coldest day, daily half-range
    "sea": (None, 50, 1.), "coast": (.21, 25, 4.), "land": (.35, 20, 6.),
    "desert": (.35, 20, 9.), "ice": (.18, 20, 4.)}
GROUND = {   # albedo, emissivity, conductivity, density x specific heat, wetness
    "concrete": (.30, .92, 1.4, 2.1e6, 0.), "desert": (.35, .92, .30, 1.3e6, 0.),
    "coast": (.25, .95, 1.0, 2.0e6, .7), "land": (.20, .96, 1.0, 2.2e6, .7),
    "ice": (.75, .97, .30, 7e5, 1.)}
HUMID = {"sea": .75, "coast": .75, "desert": .30, "land": .65, "ice": .65}  # document 04


def sea_T(lat, day):
    """Sea surface temperature, K. The constants were set before the comparison below."""
    la = abs(radians(lat))
    d0 = 50 if lat >= 0 else 50 + 182.6
    return max(271.35, 301 - 33 * sin(la)**2.5
               - (.5 * min(1, abs(lat) / 5) + 4.5 * sin(2 * la)**2) * cos(2 * pi * (day - d0) / 365.25))


def air_T(lat, day, hour, cls, z=0., c=0.):
    if cls == "sea":
        return sea_T(lat, day) + cos(2 * pi * (hour - 15) / 24)
    a, d0, sw = CLIMATE[cls]
    d0 += 0 if lat >= 0 else 182.6
    mean = (300 - 45 * abs(sin(radians(lat)))**3 - .0065 * z
            - a * abs(lat) * cos(2 * pi * (day - d0) / 365.25))
    return mean + sw * (1 - .6 * c) * cos(2 * pi * (hour - 15) / 24)


def rho_sat(T):
    t = T - 273.15
    return 611.2 * exp(17.62 * t / (243.12 + t)) / (461.5 * T)


def sun_ground(mu, c=0.):
    """Sunlight on level ground, W/m2: direct and scattered together."""
    return 0. if mu <= 0 else .807 * S0 * mu * exp(-.057 / mu) * (1 - .75 * c**3.4)


def earth_ground(lat, day, surf, cls, z=0., c=0., V=3., dt=900., days=10, nz=10, z1=.004, gr=1.45, air=None, rv=None):
    """Ten-day run of the column; returns ground and air temperature over the last day.
    air, rv: the air temperature by hour of the day and the density of vapor, where they were measured."""
    air_at = (lambda dd, hr: air(hr)) if air else (lambda dd, hr: air_T(lat, dd, hr, cls, z, c))
    al, ep, k, C, wet = GROUND[surf]
    dz = z1 * gr ** np.arange(nz)
    G = np.zeros(nz + 1)
    G[1:nz] = 2 * k / (dz[:-1] + dz[1:])
    Gs = 2 * k / dz[0]
    mean = air_at(day, 9)                     # the daily term is zero at 9 h
    rv = min(HUMID[cls], 1.) * rho_sat(mean) if rv is None else rv
    p = 101325 * exp(-z / 8400)
    T, Ts, out = np.full(nz, mean), mean, []
    n = int(86400 / dt)
    M = np.diag(C * dz / dt + G[:-1] + G[1:]) - np.diag(G[1:nz], 1) - np.diag(G[1:nz], -1)
    M[0, 0] += Gs
    for i in range(days * n):
        dd = day - days + 1 + (i + 1) * dt / 86400
        hr = (i + 1) * dt / 3600 % 24
        dec = -radians(23.44) * cos(2 * pi * (dd + 10) / 365.25)
        mu = sin(radians(lat)) * sin(dec) + cos(radians(lat)) * cos(dec) * cos(radians(15 * (hr - 12)))
        Ta = air_at(dd, hr)
        sky = (.74 + .23 * c) * p / 101325 * SIG * Ta**4
        h = h_conv("N2", (Ta + Ts) / 2, p, V, 9.81, max(abs(Ts - Ta), .1), 1.)
        rc = p * .028964 / (8.314462618 * Ta) * 1005
        # column answers linearly to the surface temperature: T = A + B Ts
        A = np.linalg.solve(M, C * dz / dt * T)
        e1 = np.zeros(nz)
        e1[0] = Gs
        B = np.linalg.solve(M, e1)
        def bal(x):
            w = wet if rho_sat(x) > rv else 1.
            return ((1 - al) * sun_ground(mu, c) + ep * sky + h * (Ta - x) + w * 2.5e6 * h / rc * (rv - rho_sat(x))
                    + Gs * (A[0] + B[0] * x - x) - ep * SIG * x**4)
        Ts = brentq(bal, 150, 400)
        if surf == "ice":
            Ts = min(Ts, 273.15)
        T = A + B * Ts
        if i >= (days - 1) * n:
            out.append((hr, Ts, Ta))
    return np.array(out)


def earth():
    head("Earth's ground and sea (THP-M8)")
    val("clear sunlight on level ground, Sun overhead and at 60 deg", sun_ground(1.), "W/m2")
    val("", sun_ground(.5), "W/m2")
    for nm, la, surf, cls, z in (("coastal pad, 28.5 N, concrete", 28.5, "concrete", "coast", 0.),
                                 ("the scrub around it", 28.5, "coast", "coast", 0.),
                                 ("steppe pad, 46 N, concrete", 46., "concrete", "land", 0.),
                                 ("desert, 33 N at 1,200 m", 33., "desert", "desert", 1200.)):
        for dn, d in (("mid January", 15), ("mid July", 196)):
            for c in (0., 1.):
                o = earth_ground(la, d, surf, cls, z, c)
                i, j = o[:, 1].argmin(), o[:, 1].argmax()
                print(f"    {nm}, {dn}, cloud {c:.0f}: ground {o[i,1]:.1f} K at {o[i,0]:.1f} h, "
                      f"{o[j,1]:.1f} K at {o[j,0]:.1f} h; air {o[:,2].min():.1f} to {o[:,2].max():.1f} K")
    o, f = earth_ground(28.5, 196, "concrete", "coast"), earth_ground(28.5, 196, "concrete", "coast", dt=180., nz=30, z1=.001, gr=1.16)
    val("coarse column against 30 layers and 3 min steps, highest", o[:, 1].max() - f[:, 1].max(), "K")
    val("   lowest", o[:, 1].min() - f[:, 1].min(), "K")
    # NOAA coastal water temperature guide: mean of the coldest and warmest month, deg F
    st = (("Boston buoy", 42.3, 39.2, 66.7), ("Canaveral buoy", 28.5, 71.8, 84.0),
          ("Key West", 24.6, 72.5, 88.7), ("Galveston jetty", 29.3, 55.8, 86.8),
          ("San Diego", 32.7, 59.2, 72.1), ("San Francisco buoy", 37.8, 52.4, 58.3),
          ("357 nmi west of San Francisco", 38.0, 55.3, 67.3), ("Neah Bay", 48.4, 46.4, 52.9),
          ("Juneau", 58.3, 38.1, 49.5), ("Honolulu", 21.3, 76.7, 81.7))
    lo, hi = [], []
    for nm, la, a, b in st:
        yr = [sea_T(la, d) for d in range(0, 366, 5)]
        lo.append(min(yr) - ((a - 32) / 1.8 + 273.15))
        hi.append(max(yr) - ((b - 32) / 1.8 + 273.15))
        print(f"    {nm}: computed {min(yr):.1f} to {max(yr):.1f} K, error {lo[-1]:+.1f}, {hi[-1]:+.1f} K")
    val("mean absolute error, coldest and warmest month", np.mean(np.abs(lo + hi)), "K")
    case("THP-V27a", "Sea, coldest month, worst of ten US stations", max(lo, key=abs), 0, 10, "K", True)
    case("THP-V27b", "Sea, warmest month, worst of ten US stations", max(hi, key=abs), 0, 10, "K", True)
    val("floating hull at 330 K in 295 K water, 500 W/(m2 K)", 500 * 35 / 1e3, "kW/m2")
    # Clear days at twelve US climate stations, driven by the air measured there
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../oracles/seat/clear_days.csv"), encoding="utf-8") as f:
        rows = list(csv.DictReader(line for line in f if line[0] != "#"))
    err = {}
    for q in rows:
        la, lo, mo = float(q["latitude"]), float(q["longitude"]), int(q["month"])
        T, off = [float(q[f"air_{i:02d}"]) for i in range(24)], lo / 15 - round(lo / 15)      # hour means, standard time
        air = lambda hr: float(np.interp((hr - off + .5) % 24, np.arange(25), T + T[:1]))
        dry = "Cruces" in q["station"]
        rv = float(q["humidity"]) / 1e3 if q["humidity"] else .7 * rho_sat(np.mean(T))
        o = earth_ground(la, 15 if mo == 1 else 196, "desert" if dry else "land", "land", 1300. if dry else 100., air=air, rv=rv)
        e = o[:, 1].min() - float(q["ground_low"]), o[:, 1].max() - float(q["ground_high"])
        print(f"    {q['station']}, month {mo}: lowest {o[:, 1].min():.1f} K, error {e[0]:+.1f}, highest {o[:, 1].max():.1f} K, error {e[1]:+.1f}")
        err.setdefault(("desert" if dry else "dry soil" if "Palestine" in q["station"] and mo == 7 else "green", mo), []).append(e)
    for cid, key, nm in (("THP-V28a", ("green", 1), "January, 11 green stations"), ("THP-V28b", ("green", 7), "July, 9 green stations"),
                         ("THP-V28c", ("dry soil", 7), "July, Palestine in Texas"), ("THP-V28d", ("desert", 1), "January, desert"), ("THP-V28e", ("desert", 7), "July, desert")):
        for k, end in ((0, "lowest"), (1, "highest")):
            e = [q[k] for q in err[key]]
            case(cid, f"Clear day, {nm}, {end}, worst", max(e, key=abs), 0, 10, "K", True, fit=key[0] == "green")
            val("   mean", np.mean(e), "K")


# ------------------------------------------------------------ THP-M4, M10
def shields():
    head("Sunshield and heat shield (THP-M4, THP-M10)")
    # Five thin parallel sheets, equal small emissivity, radiating only from the last
    # e = eps/(2-eps) between sheets; last sheet loses eps*sigma*T5^4 to cold space.
    T1 = 383.0
    for eps in (.03, .05):
        e = eps / (2 - eps) / 4
        T5 = T1 * (e / (e + eps))**.25
        val(f"five-layer stack, sheet emissivity {eps}: layer 5", T5, "K")
    case("THP-V7", "Webb sunshield layer 5 where it sees no open edge", T5, 221, 10, "K", True, fit=True)
    # Parker Solar Probe
    r = 9.86 * RSUN
    q = S0 * (AU / r)**2
    val("solar flux at 9.86 solar radii", q / 1e3, "kW/m2")
    val("   in units of the flux at 1 au", q / S0)
    for ae in (1.0, .8, .7, .6):
        val(f"   plate insulated behind, absorptivity/emissivity {ae}", (ae * q / SIG)**.25, "K")
    val("   absorptivity/emissivity that gives 1673 K", SIG * 1673**4 / q)
    val("   half-angle of the Sun's disk there", degrees(asin(1 / 9.86)), "deg")
    val("   full-shadow length behind a 2.3 m disk", 1.15 / tan(asin(1 / 9.86)), "m")


# ------------------------------------------------------------ THP-M5
def iss_radiators():
    head("ISS radiators (THP-M2, THP-M5)")
    H = 1 + 410 / 6371.
    F90 = f_plate_sphere(radians(90), H)
    F0, F180 = f_plate_sphere(0, H), f_plate_sphere(pi, H)
    ir, alb = 237.0, 0.30
    # Radiators turn edge-on to the Sun. Orbit mean of the panel-to-Earth view
    # factor is taken between the edge-on and face-on limits.
    eps, al = .90, .25
    th = (np.arange(3600) + .5) / 3600 * 2 * pi
    Fm = np.mean([.5 * (f_plate_sphere(t, H) + f_plate_sphere(pi - t, H)) for t in th[::10]])
    val("orbit-mean view factor to Earth, one face", Fm)
    refl = np.mean(np.clip(np.cos(th), 0, None)) * alb * S0 * Fm
    qabs = eps * ir * Fm + al * refl
    Ts = (qabs / (eps * SIG))**.25
    val("absorbed Earth heat, one face, aged white paint", qabs, "W/m2")
    val("equivalent sink temperature", Ts, "K")
    # EATCS: one loop, 3 radiators, 2 faces, ammonia 8200 lb/h, mixed supply 2.8 C
    A = 3 * 23.3 * 3.4 * 2
    md, cp = 8200 * .45359237 / 3600, 4600.
    val("EATCS radiating area per loop (both faces)", A, "m2")
    dT = 35e3 / (md * cp)
    val("ammonia temperature rise at 35 kW", dT, "K")
    Tret, Tout = 275.95 + dT, 233.15   # radiator outlet floor -40 F
    x = np.linspace(Tret, Tout, 400)
    # flow through the radiator so that outlet is at the floor: Q = int dA q
    inv = np.trapezoid(1 / (eps * SIG * (x**4 - Ts**4)), -x)
    Q = A * (Tret - Tout) / inv
    val("largest rejection, outlet at the -40 F floor, ideal panel", Q / 1e3, "kW")
    return Q, A, Ts


# ------------------------------------------------------------ radiator law
def t4_table():
    head("Radiator law (THP-M6)")
    for T, Ts in ((280, 220), (300, 0), (400, 0), (550, 0), (800, 0), (1000, 0), (1300, 0)):
        val(f"T {T} K, sink {Ts} K, two faces, emissivity 0.85, fin 0.9",
            2 * .85 * .9 * SIG * (T**4 - Ts**4) / 1e3, "kW/m2")
    print("   Power plant rejecting heat, 1 MW electric:")
    for Th, Tc, fr in ((1150, 500, .55), (1500, 800, .55), (1500, 1100, .55)):
        eta = fr * (1 - Tc / Th)
        q = 2 * .85 * .9 * SIG * Tc**4
        val(f"   Thot {Th} Tcold {Tc}: efficiency", eta)
        val("      heat to reject", (1 / eta - 1), "MW")
        val("      panel area (one side)", (1 / eta - 1) * 1e6 / q, "m2")


# ------------------------------------------------------------ THP-M12 solar
def cell_T(G, alpha=.92, eta=.28, ef=.85, eb=.85, extra=0.0):
    return ((G * (alpha - eta) + extra) / ((ef + eb) * SIG))**.25


def f_cell(G, T, beta, m, Voc, dVoc, kL):
    """Efficiency relative to 1 sun, 298 K."""
    Tc = max(T, 120.0)
    fT = 1 + beta * (Tc - 298.15)
    fI = 1 + m * 8.617333e-5 * Tc / (Voc + dVoc * (Tc - 298.15)) * log(max(G, .01) / S0)
    fL = 1 - kL * max(0.0, log(.25 * S0 / max(G, .01)))
    return fT * fI * fL


TJ = dict(beta=-.0022, m=3.0, Voc=2.70, dVoc=-.0062)
SI = dict(beta=-.0045, m=1.0, Voc=.61, dVoc=-.0021)


def solar():
    head("Solar arrays (THP-M12)")
    # ISS wing: 32,800 silicon cells of 8 x 8 cm
    A = 32800 * .08 * .08
    val("ISS wing cell area", A, "m2")
    for T in (328.,):
        P = A * S0 * .142 * f_cell(S0, T, kL=0, **SI)
        val(f"ISS wing at {T:.0f} K before wiring losses", P / 1e3, "kW")
        case("THP-V8", "ISS wing, new, with 0.92 for wiring and mismatch", P * .92 / 1e3, 31, .05, "kW", fit=True)
    # Juno: ratio method. 14 kW near Earth, 500 W at arrival, 4 July 2016
    def scale(P1, r, kL, T1=None):
        G = S0 / r**2
        a, b = cell_T(S0) if T1 is None else T1, cell_T(G)
        return P1 / r**2 * f_cell(G, b, kL=kL, **TJ) / f_cell(S0, a, kL=0, **TJ), b
    # Jupiter's distance from the JPL approximate elements for 1800 to 2050
    cy = (2457573.5 - 2451545.0) / 36525
    a, ec = 5.20288700 - .00011607 * cy, .04838624 - .00013253 * cy
    M = radians((34.39644051 + 3034.74612775 * cy - 14.72847983 - .21252668 * cy) % 360)
    rJ = a * (1 - ec * cos(brentq(lambda E: E - ec * sin(E) - M, 0, 2 * pi)))
    val("Jupiter's distance from the Sun on 4 July 2016", rJ, "au")
    p, t = scale(14000, rJ, 0)
    val("Juno at arrival, no low-light loss: power", p, "W")
    val("   panel temperature", t, "K")
    kL = brentq(lambda k: scale(14000, rJ, k)[0] - 500, 0, .4)
    val("low-light loss coefficient fitted to Juno", kL)
    val("   the same, if arrival power was 486 W", brentq(lambda k: scale(14000, rJ, k)[0] - 486, 0, .4))
    val("   temperature factor alone at that panel temperature", 1 + TJ["beta"] * (t - 298.15))
    p, t = scale(18000, 5.7, .11)
    case("THP-V9", "Lucy at 5.7 au, 18 kW near Earth, coefficient 0.11", p, 504, .05, "W")
    # JPL inverted-metamorphic design: 138.1 kW at 1 au, 6.706 kW at 5 au
    p, t = scale(138100, 5.0, 0)
    val("JPL LILT array study at 5 au, coefficient 0", p, "W")
    k2 = brentq(lambda k: scale(138100, 5.0, k)[0] - 6706, 0, .4)
    val("   coefficient for a cell designed for low light", k2)
    return kL


# ------------------------------------------------------------ Mars dust
def mars_T(tau, mu0, w=.97, g=.65, As=.2):
    """Delta-Eddington transmission to a horizontal surface, direct + diffuse."""
    f = g * g
    t = (1 - w * f) * tau
    w1 = (1 - f) * w / (1 - w * f)
    g1 = g / (1 + g)
    k = sqrt(3 * (1 - w1) * (1 - w1 * g1))
    p = sqrt(3 * (1 - w1) / (1 - w1 * g1))
    d = 1 - (k * mu0)**2
    al = .75 * w1 * mu0**2 * (1 + g1 * (1 - w1)) / d
    be = .75 * w1 * mu0 * (1 + 3 * g1 * (1 - w1) * mu0**2) / d
    e, em, ep = exp(-t / mu0), exp(-k * t), exp(k * t)
    a11, a12, b1 = 1 + 2 * p / 3, 1 - 2 * p / 3, al + 2 * be / 3
    a21 = (1 - As - 2 / 3 * (1 + As) * p) * em
    a22 = (1 - As + 2 / 3 * (1 + As) * p) * ep
    b2 = ((1 - As) * al - 2 / 3 * (1 + As) * be + As * mu0) * e
    D = a11 * a22 - a12 * a21
    c1, c2 = (b1 * a22 - a12 * b2) / D, (a11 * b2 - a21 * b1) / D
    return (c1 * em * (1 + 2 * p / 3) + c2 * ep * (1 - 2 * p / 3)
            - (al + 2 * be / 3) * e) / mu0 + e


def daily(tau, lat, dec, n=200, **kw):
    s = 0
    for i in range(n):
        h = -pi + 2 * pi * (i + .5) / n
        mu = sin(lat) * sin(dec) + cos(lat) * cos(dec) * cos(h)
        if mu > .02:
            s += mu * mars_T(tau, mu, **kw)
    return s / n


# ------------------------------------------------------------ THP-M14 fuel cell
def fuel_cell():
    head("Fuel cells (THP-M14)")
    E = 435e3 * 3600.
    Vc = 29.0 / 31
    n = E / Vc / (2 * F)          # mol of water
    lb = .45359237
    case("THP-V11a", "Apollo 14 fuel-cell water", n * .0180153 / lb, 342.3, .05, "lb")
    case("THP-V11b", "Apollo 14 hydrogen drawn from the tanks", n * .00201588 / lb, 38.26, .05, "lb")
    val("oxygen for the fuel cells", n / 2 * .0319988 / lb, "lb")
    val("water per kilowatt-hour at 29 V, 31 cells", n * .0180153 / 435, "kg/kWh")
    val("cell efficiency on lower heating value (1.253 V)", Vc / 1.253)
    val("heat rejected per joule of electricity, water leaving as vapor", 1.253 / Vc - 1)


# ------------------------------------------------------------ THP-M15 RTG
def rtg():
    head("Radioisotope generators (THP-M15)")
    lam = log(2) / 87.7
    t1 = (19577 - 1500) * 3600 / YEAR
    P0, P1, P2, t2 = 470., 439.87, 267.9, 34.09
    a1 = -log(P1 / P0) - lam * t1
    a2 = -log(P2 / P0) - lam * t2
    n = log(a2 / a1) / log(t2 / t1)
    b = a1 / t1**n
    val("Voyager 1: years after launch of the 1979 point", t1)
    val("fuel decay alone after 34.09 years", P0 * exp(-lam * t2), "W")
    val("fitted couple-aging coefficient b (years^-n)", b)
    val("fitted exponent n", n)
    P = lambda t: P0 * exp(-lam * t - b * t**n)
    case("THP-V12a", "Voyager 2 power on 7 October 2011", P(34.13), 269.2, .05, "W", fit=True)
    for t in (10, 20, 45, 47.1, 48):
        val(f"   Voyager 1 predicted after {t} years", P(t), "W")
    val("   predicted loss rate in year 45", P(45) - P(46), "W/year")
    aged = lambda P0, t, b, n, tau=lam: P0 * exp(-tau * t - b * t**n)
    case("THP-V12d", "NASA's next silicon-germanium generator after 17 years, from its 245 W", aged(245., 17., .0317, .63), 177., .05, "W")
    val("   Curiosity type with better couples after 17 years", aged(135., 17., .0174, 1), "W")
    val("   the same over a year, all losses", 100 * (1 - aged(1., 1., .0174, 1)), "%")
    val("   Stirling converter after 14 years (specified: at least 85%)", 100 * aged(1., 14., 0., 1), "%")
    val("   americium generator after 10 years (at least 90% expected)", 100 * aged(1., 10., .009, 1, 1 / 625), "%")
    # SNAP-19: four units on Pioneer 10, launched 3 March 1972. Fitted to 94 W on
    # 1 January 1987 (read from the plotted telemetry) and 65 W after 29 years.
    t1, p1, t2, p2 = 14.83, 94., 29., 65.
    a1, a2 = (-log(p / 160.) - lam * t for t, p in ((t1, p1), (t2, p2)))
    n = log(a2 / a1) / log(t2 / t1)
    b = a1 / t1**n
    val("SNAP-19: fitted b (years^-n)", b)
    val("SNAP-19: fitted n", n)
    b, n = .0597, .719
    P = lambda t: 160 * exp(-lam * t - b * t**n)
    worst = max(((P(t), w) for t, w in ((12.3, 105.), (20.4, 82.), (24.3, 73.))),
                key=lambda v: abs(v[0] / v[1] - 1))
    case("THP-V12c", "Pioneer 10 in 1984, 1992, 1996, worst of three", *worst, .05, "W", fit=True)
    val("   loss rate in 1987 (published 2.6)", P(14.5) - P(15.5), "W/year")
    val("   at the last telemetry, 30.15 years", P(30.15), "W")
    val("   at the last signal, 30.9 years (published: under 60)", P(30.9), "W")
    # telemetry plot, read every few years
    tel = ((1973, 147.9), (1974, 138.6), (1976, 128.8), (1978, 121.2), (1980, 114.3), (1982, 106.3),
           (1984.45, 99.8), (1987, 93.9), (1990, 86.9), (1992.6, 80.9), (1996.5, 71.2), (1998.5, 67.9), (2000, 64.8))
    d = [(P(y - 1972.17) - w, y) for y, w in tel]
    val("   largest excess over the plotted telemetry", max(d)[0], "W")
    val("      in", max(d)[1])
    val("   largest excess after 1984", max(v for v in d if v[1] > 1984)[0], "W")
    # Curiosity: 114 W at landing (6 Aug 2012), 4.8% a year; 1 W per 80 sols in May 2018
    t = 5.77
    rate = 114 * (exp(-.048 * t) - exp(-.048 * (t + 80 * 88775.244 / YEAR)))
    case("THP-V12b", "Curiosity loss over 80 sols, May 2018", rate, 1.0, .05, "W")
    val("Curiosity after 14 years on Mars", 114 * exp(-.048 * 14), "W")


# ------------------------------------------------------------ THP-M16 reactor
KL = np.array([.0127, .0317, .115, .311, 1.40, 3.87])
KA = np.array([.038, .213, .188, .407, .128, .026])


def kinetics(P0, Tf0, load, Cf, C2, UA, al, dt, tend, rho=lambda t: 0.0):
    """THP-M16: six delayed groups in prompt-jump form, fuel node, heat-pipe node.
    Reactivity in dollars. Three passes per step, always."""
    c = KA * P0 / KL
    Tf, Tr, T2 = Tf0, Tf0, Tf0 - (P0 / UA if UA > 0 else 0)
    dg = 1 / (1 + KL * dt)
    K1 = float((KL * KA * dt * dg).sum())
    t, out = 0.0, []
    while t < tend - 1e-9:
        S = float((KL * c * dg).sum())
        L = load(t + dt)
        r = rho(t + dt) - al * (Tf - Tr)
        for _ in range(3):
            Pn = S / (1 - r - K1)
            a11, a22 = Cf / dt + UA, C2 / dt + UA
            b1, b2 = Cf / dt * Tf + Pn, C2 / dt * T2 - L
            D = a11 * a22 - UA * UA
            Tn, T2n = (b1 * a22 + UA * b2) / D, (a11 * b2 + UA * b1) / D
            r = rho(t + dt) - al * (Tn - Tr)
        c = (c + dt * KA * Pn) * dg
        Tf, T2, t = Tn, T2n, t + dt
        out.append((t, Pn, Tf, T2))
    return np.array(out)


# U-235 fission-product groups of ANSI/ANS-5.1-1979: alpha in MeV/s per fission,
# decay constant in 1/s. The standard was not opened (unconfirmed); the curve is
# compared below with NRC's table of the 1994 edition and with measurements.
A23 = np.array([6.5057e-1, 5.1264e-1, 2.4384e-1, 1.3850e-1, 5.5440e-2, 2.2225e-2, 3.3088e-3,
                9.3015e-4, 8.0943e-4, 1.9567e-4, 3.2535e-5, 7.5595e-6, 2.5232e-6, 4.9948e-7,
                1.8531e-7, 2.6608e-8, 2.2398e-9, 8.1641e-12, 8.7797e-11, 2.5131e-14,
                3.2176e-16, 4.5038e-17, 7.4791e-17])
L23 = np.array([2.2138e1, 5.1587e-1, 1.9594e-1, 1.0314e-1, 3.3656e-2, 1.1681e-2, 3.5870e-3,
                1.3930e-3, 6.2630e-4, 1.8906e-4, 5.4988e-5, 2.0958e-5, 1.0010e-5, 2.5438e-6,
                6.6361e-7, 1.2290e-7, 2.7213e-8, 4.3714e-9, 7.5780e-10, 2.4786e-10,
                2.2384e-13, 2.4600e-14, 1.5699e-14])
# Ten groups used by the game, fitted to the curve above (THP-M16)
MU = np.array([.13, .0146, .00176, 3.17e-4, 5.35e-5, 1.05e-5, 1.14e-6, 1.99e-7, 4.82e-8, 2.62e-9])
GA = np.array([.0196, .0154, .00945, .0085, .00461, .00247, .00171, .00116, 6.49e-4, 4.29e-4])
# Friesenhahn et al. 1976, U-235 irradiated 24 h: cooling time s, MeV per fission
FR76 = ((1, 10.9971), (2, 10.3734), (3.6, 9.6949), (5, 9.2479), (7, 8.7726), (9.65, 8.3101),
        (13.1, 7.8674), (20.65, 7.1882), (32.5, 6.5620), (43.75, 6.1491), (60.85, 5.6910),
        (93.7, 5.1371), (144.7, 4.5997), (223.9, 4.1218), (300.25, 3.8218), (403.15, 3.5420),
        (621.5, 3.1279), (936.75, 2.7413), (1253.75, 2.4611), (1845.95, 2.0819),
        (2721.3, 1.7378), (4033.65, 1.4696), (6057.25, 1.1778), (8054.2, .9706),
        (10414.4, .8672))


def dh10(tw, tr):
    """Decay heat tw seconds after a run of tr seconds, fraction of fission power."""
    return float((GA * np.exp(-MU * tw) * (1 - np.exp(-MU * tr))).sum())


def dh23(tw, tr):
    return float((A23 / L23 * np.exp(-L23 * tw) * (1 - np.exp(-L23 * tr))).sum()) / 200


def decay_heat():
    head("Decay heat (THP-M16)")
    w = max((abs(dh10(t, T) / dh23(t, T) - 1), t, T) for T in (60., 1800., 2e4, 1e5, 3.15e7, 1e9)
            for t in np.logspace(-1, 8, 37) if dh23(t, T) > 2e-6)
    val("ten groups against 23, runs 1 min to 30 years: worst", 100 * w[0], "%")
    e10 = [dh10(t, 86400) * 200 / m - 1 for t, m in FR76]
    e23 = [dh23(t, 86400) * 200 / m - 1 for t, m in FR76]
    val("23 groups against measurement, 1 to 10,414 s: worst", 100 * max(e23, key=abs), "%")
    case("THP-V16a", "decay heat after 24 h, 25 times to 10,414 s: worst ratio",
         1 + max(e10, key=abs), 1.0, .05)
    case("THP-V16b", "decay heat 89,320 s after a 24 h run", dh10(89320, 86400) * 200, .1459, .05, "MeV")
    # ANSI/ANS-5.1-1994 with heavy elements, tabulated by the NRC, less U-239 and Np-239
    lu, ln = log(2) / (23.45 * 60), log(2) / (2.3565 * 86400)
    act = lambda t: .7 * (.474 * exp(-lu * t) + .419 * (lu * exp(-ln * t) - ln * exp(-lu * t))
                          / (lu - ln)) / 200
    nrc = {1: .0667, 4: .05845, 10: .05141, 40: .04089, 100: .0344, 400: .02638, 1000: .02162,
           4000: .01449, 10000: .01115}
    val("23 groups against the 1994 standard, 1 to 10,000 s: worst",
        100 * max((dh23(t, 1e13) / (f - act(t)) - 1 for t, f in nrc.items()), key=abs), "%")
    ww = lambda t: .0622 * t**-.2
    for t in (10., 100., 1000.):
        val(f"0.0622 t^-0.2 against 23 groups at {t:.0f} s, endless run", 100 * (ww(t) / dh23(t, 1e13) - 1), "%")
    for T, n in ((60, "1 min"), (1800, "30 min"), (86400, "24 h")):
        val(f"decay heat after running {n} (KRUSTY paper: 3, 5, 6%)", 100 * dh10(0, T), "%")
    k = lambda t: dh10(t, 28 * 3600) * 2700 - dh10(t, 3600) * 1350
    case("THP-V14", "KRUSTY decay heat at scram", k(0), 80, .05, "W")
    val("   3 h later (paper: about 10 W)", k(3 * 3600), "W")
    val("   24 h later (paper: about 2 W)", k(86400), "W")
    for tc, n in ((1, "1 s"), (10, "10 s"), (100, "100 s"), (1000, "1,000 s"), (3600, "1 h"),
                  (86400, "1 day"), (30 * 86400, "30 days")):
        val(f"decay heat {n} after a one-year run", 100 * dh10(tc, YEAR), "% of fission power")
    for tc, n in ((10, "10 s"), (3600, "1 h"), (86400, "1 day")):
        val(f"decay heat {n} after a 30 min run", 100 * dh10(tc, 1800), "% of fission power")


def reactor():
    head("Fission reactor (THP-M16)")
    per = brentq(lambda T: (KA / (1 + KL * T)).sum() - .15, 1, 1e4)
    case("THP-V13a", "KRUSTY period for 15 cents", per, 50, .05, "s")
    al = 1.42 / 780
    val("mean temperature feedback, $1.42 over 20 to 800 C", al * 100, "cents/K")
    # The heat pipes had not started at the first peak, so the core is alone.
    o = kinetics(30e-6, 20., lambda t: 0., 6000., 9000., 0., al, 1., 3000., lambda t: .15)
    i = int(o[:, 1].argmax())
    case("THP-V13b", "KRUSTY first power peak, heat pipes not started", o[i, 1] / 1e3, 3.7, .05, "kW")
    # Loss of cooling at T = 27 h: 2.75 kW, lowest 1.2 kW, settling at 1.35 kW.
    # The one fitted number is U, set so that the lowest power is 1.2 kW.
    low = lambda u: kinetics(2750., 800., lambda t: 1350., 6000., 9000., u,
                             .002, 2., 3000.)[:, 1].min() - 1200
    UA = brentq(low, 20, 60, xtol=.02)
    val("fuel to heat-pipe conductance fitted to the 1.2 kW minimum", UA, "W/K")
    o = kinetics(2750., 800., lambda t: 1350., 6000., 9000., 32., .002, 1., 4 * 3600.)
    case("THP-V13c", "KRUSTY fuel overshoot after loss of cooling at 27 h", (o[:, 2] - 800).max(), 16, .10, "K")
    val("settled power", o[-1, 1], "W")
    # Loss of cooling at T = 20 h, not used in the fit: 2.6 kW to 1.5 kW
    o = kinetics(2600., 800., lambda t: 1500., 6000., 9000., 32., .002, 1., 4 * 3600.)
    d = o[:, 2] - 800
    zc = [k for k in range(1, len(d)) if d[k - 1] * d[k] < 0]
    case("THP-V13d", "KRUSTY lowest power after loss of cooling at 20 h", o[:, 1].min() / 1e3, 1.25, .05, "kW")
    case("THP-V13e", "KRUSTY oscillation period after it", 2 * (zc[2] - zc[1]) / 60, 21, .05, "min")
    case("THP-V13f", "KRUSTY fuel overshoot after it", d.max(), 15, .10, "K")


def warp():
    head("Network in orbit: long steps against 5 s steps (section 4)")
    ITER.clear()
    n = 10
    A = 4.0
    C = np.array([15e3] * 6 + [60e3, 120e3, 40e3, 20e3])
    G, R = np.zeros((n, n)), np.zeros((n, n))

    def g(i, j, v):
        G[i, j] = G[j, i] = v
    for i in range(4):
        g(i, (i + 1) % 4, 3.)
        g(i, 4, 3.)
        g(i, 5, 3.)
    for i in range(6):
        R[i, 6] = R[6, i] = .02 * A
    g(6, 7, 20.)
    g(7, 9, 40.)
    Rs = np.array([.02 * A] * 6 + [0, 0, 17., 2.7])
    nn = ((1, 0, 0), (0, 1, 0), (-1, 0, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
    Re, h = 6371e3, 400e3
    H = 1 + h / Re
    Per = 2 * pi * sqrt((Re + h)**3 / 398600.435507e9)
    Fv = [f_plate_sphere(acos(-v[0]), H) for v in nn]
    F90 = f_plate_sphere(pi / 2, H)

    def Qe(t, beta):
        th = 2 * pi * t / Per
        s = (cos(beta) * cos(th), sin(beta), cos(beta) * sin(th))
        lit = 0. if s[0] < 0 and sqrt(1 - s[0]**2) * H < 1 else 1.
        ref = .3 * S0 * max(0., s[0])
        Q = np.zeros(n)
        for i, v in enumerate(nn):
            c = max(0., sum(p * q for p, q in zip(v, s))) * lit
            Q[i] = .05 * A * (.25 * S0 * c + (.25 * ref + .8 * 237) * Fv[i])
        Q[6], Q[7] = 100., 600.
        Q[8] = 10 * (.92 - .28) * S0 * lit + 20 * (.85 * 237 + .7 * ref) * F90
        Q[9] = 3 * (.9 * 237 + .12 * ref) * F90
        return Q

    def orbit(dt, beta, norb=30, sub=1):
        m = int(round(Per / dt))
        d = Per / m
        q = [np.mean([Qe((i + (k + .5) / sub) * d, beta) for k in range(sub)], axis=0)
             for i in range(m)]
        T = np.full(n, 285.)
        for _ in range(norb):
            hist = []
            for i in range(m):
                T, _q = net_step(T, C, G, R, Rs, q[i], d)
                hist.append(T)
        return np.array(hist)
    for b in (0., 60.):
        a = orbit(5, radians(b))
        for dt in (60, 120, 300):
            c = orbit(dt, radians(b), sub=int(dt / 5))
            if dt == 120:
                case(f"THP-V15{'a' if b == 0 else 'b'}", f"Coast steps of 120 s, beta {b:.0f}: worst extreme",
                     max(np.abs(a.max(0) - c.max(0)).max(), np.abs(a.min(0) - c.min(0)).max()),
                     0, 5, "K", True)
            val(f"beta {b:.0f} deg, {dt} s steps: worst hot or cold extreme",
                max(np.abs(a.max(0) - c.max(0)).max(), np.abs(a.min(0) - c.min(0)).max()), "K")
            val("      worst orbit mean", np.abs(a.mean(0) - c.mean(0)).max(), "K")
        val("      array temperature swing", a[:, 8].max() - a[:, 8].min(), "K")
    val("mean and largest number of iterations", np.mean(ITER))
    val("", max(ITER))
    # Battery over 15 orbits, array output following the wing temperature found above
    Voc, Rb, Qc = 100., .15, 100. * 3600     # 10 kWh pack: V, ohm, A s
    qs = (0, .1, .25, .5, .75, .9, 1)
    vs = (3., 3.45, 3.58, 3.72, 3.92, 4.06, 4.18)

    def charge(dt):
        hist, m = orbit(dt, 0., sub=int(dt / 5)), int(round(Per / dt))
        sun = [np.mean([Qe((i + (k + .5) / int(dt / 5)) * Per / m, 0.)[8] > 5000
                        for k in range(int(dt / 5))]) for i in range(m)]
        q, ends, low = .8, [], 1.0
        for _ in range(15):
            for i in range(m):
                P = 1500. - 2750. * sun[i] * (1 - .0022 * (hist[i, 8] - 298.15))

                def rate(q):
                    V = Voc * np.interp(q, qs, vs) / 3.72
                    return -(V - sqrt(V * V - 4 * Rb * P)) / (2 * Rb) / Qc * (1 if P > 0 else .99)
                q = min(1.0, q + Per / m * rate(q + .5 * Per / m * rate(q)))
                low = min(low, q)
            ends.append(q)
        return np.array(ends + [low])
    a, b = charge(5), charge(120)
    case("THP-V19", "state of charge over 15 orbits, 120 s steps against 5 s",
         100 * np.abs(a - b).max(), 0, 2, "points", True)
    val("   charge at the end of the first and last orbit", 100 * a[0], "%")
    val("", 100 * a[14], "%")
    val("   lowest charge", 100 * a[15], "%")


def energy_orbit():
    head("ISS energy balance over an orbit (THP-M11, THP-M13)")
    Per, ecl = 92.9, 35.0
    sun = Per - ecl
    for deg, tag in ((1.0, "new"), (.80, "20% worn")):
        P = 248 * deg
        eta = .95 * .95 * .90       # discharge path, charge path, cell energy efficiency
        L = P * sun / (sun + ecl / eta)
        val(f"steady load the wings can carry, {tag}, perfect tracking", L, "kW")
    E = 24 * 14.87
    val("battery energy, 24 units of 30 cells, 134 Ah, 3.7 V", 24 * 30 * 134 * 3.7 / 1e3, "kWh")
    for L in (84, 120):
        val(f"depth of discharge at {L} kW", 100 * L * ecl / 60 / .95 / (24 * 30 * 134 * 3.7 / 1e3), "%")


GAS = {  # mu300, n, k300, m, cp, M
    "CO2": (1.50e-5, .87, .0166, 1.35, 850., .04401),
    "N2": (1.79e-5, .75, .0260, .85, 1040., .02801)}


def h_conv(gas, T, p, V, g, dT, L):
    """Mixed forced and free convection on a plate of length L."""
    m0, n, k0, m, cp, M = GAS[gas]
    mu, k = m0 * (T / 300)**n, k0 * (T / 300)**m
    rho = p * M / (8.314462618 * T)
    Pr = cp * mu / k
    Re = rho * V * L / mu
    Nf = (.664 * sqrt(Re) if Re < 5e5 else .037 * Re**.8 - 871) * Pr**(1 / 3)
    Ra = g / T * dT * L**3 * (rho / mu)**2 * Pr
    Nn = (.825 + .387 * Ra**(1 / 6) / (1 + (.492 / Pr)**(9 / 16))**(8 / 27))**2
    return (Nf**3 + Nn**3)**(1 / 3) * k / L


def convection():
    head("Convection in atmospheres (THP-M9), 1 m plate")
    for nm, gas, T, p, V, g, dT in (
            ("Mars, 10 m/s wind", "CO2", 210., 636., 10., 3.71, 60.),
            ("Mars, still", "CO2", 210., 636., 0., 3.71, 60.),
            ("Venus surface, 0.5 m/s", "CO2", 737., 9.2e6, .5, 8.87, 20.),
            ("Earth, 5 m/s", "N2", 288., 101325., 5., 9.81, 20.),
            ("Titan surface, 0.5 m/s", "N2", 94., 1.467e5, .5, 1.35, 50.)):
        val(nm, h_conv(gas, T, p, V, g, dT, 1.0), "W/(m2 K)")
    val("radiation from a 270 K surface to a 210 K surround, emissivity 0.9, as h",
        .9 * SIG * (270**4 - 210**4) / 60, "W/(m2 K)")


def frost():
    """Frost on a bare tank at 90 K, air at 15 C and 50% humidity (THP-M7)."""
    head("Frost on a bare oxygen tank (THP-M7)")
    rf, Ta, Tw = 150., 288.15, 90.
    kf = .024248 + .731e-3 * rf + .1183e-5 * rf**2
    val("frost conductivity at 150 kg/m3", kf, "W/(m K)")
    rv = .5 * 611.2 * exp(17.62 * 15 / (243.12 + 15)) / (461.5 * Ta)
    ice = lambda T: 611.2 * exp(22.46 * (T - 273.15) / (T - .53)) / (461.5 * T)
    for nm, V in (("still air", 0.), ("5 m/s wind", 5.)):
        d = 1e-6
        for i in range(721):
            def flows(Ts):
                h = h_conv("N2", (Ta + Ts) / 2, 101325., V, 9.81, max(Ta - Ts, .1), 3.)
                m = h / 1230. * (rv - ice(Ts))
                return h * (Ta - Ts) + 2.83e6 * m, m
            Ts = brentq(lambda T: flows(T)[0] - kf * (T - Tw) / d, Tw, 273.15)
            q, m = flows(Ts)
            if i in (0, 720):
                val(f"{nm}, after {i * 10 / 3600:.0f} h: thickness", d * 1e3, "mm")
                val("   growth", m / rf * 3.6e6, "mm/h")
                val("   heat into the tank, without radiation", q / 1e3, "kW/m2")
                val("   temperature of the frost's face", Ts, "K")
            d += m / rf * 10.


def mli(Th, Tc, N, Nb, ef=.030):
    # Lockheed flat-plate equation for double-aluminized film with silk net
    Cs, Cr = 8.95e-8, 5.39e-10
    return (Cs * Nb**2.56 * .5 * (Th + Tc) / (N + 1) * (Th - Tc)
            + Cr * ef / N * (Th**4.67 - Tc**4.67))


def insulation():
    head("Insulation and cryogenic heat (THP-M4, THP-M7)")
    for Tc in (20.3, 90.2):
        for N in (10, 30, 60):
            q = mli(290., Tc, N, 15.)
            val(f"{N} layers, 290 K to {Tc} K: calorimeter heat flux", q, "W/m2")
            val("      effective emittance", q / SIG / (290.**4 - Tc**4))


def cooler():
    head("Cryocoolers (THP-M7)")
    for Q, Tc, Th, fr in ((20, 20, 300, .10), (150, 90, 300, .15), (1.0, 20, 300, .10)):
        val(f"{Q} W at {Tc} K, reject {Th} K, {100*fr:.0f}% of Carnot: input",
            Q * (Th / Tc - 1) / fr, "W")


def examples():
    head("Worked examples")
    q = mli(290., 20.3, 60, 15.)
    A = pi * 5.**2
    Qh = 2 * q * A
    val("5 m hydrogen sphere, 60 layers, doubled for seams: heat in", Qh, "W")
    val("   boil-off at 446 kJ/kg", Qh * 86400 / 446e3, "kg/day")
    val("   20 K cooler input at 10% of Carnot", Qh * (300 / 20.3 - 1) / .10 / 1e3, "kW")
    for V in (120., 270., 1000.):
        m = 8960 * 1.72e-8 * (2 * 100.)**2 * (1e6 / V)**2 / 2e4
        val(f"copper to carry 1 MW over 100 m at 2% loss, {V:.0f} V", m, "kg")
    val("water evaporated to remove 1 kW", 1000 / 2.45e6 * 3600, "kg/h")


def beaming():
    head("Beamed power (THP-M17)")
    for lam, R, Dt, Dr in ((1.064e-6, 1e6, 1., 5.), (5.17e-2, 35786e3, 1000., 3000.),
                           (1.064e-6, 384400e3, 4., 60.)):
        tau2 = (pi * Dt * Dr / (4 * lam * R))**2
        val(f"wavelength {lam:g} m, range {R/1e3:g} km, {Dt:g} m to {Dr:g} m: collected",
            1 - exp(-tau2))

def lu_step_check():
    head("Hot, thin radiator: does the 1 s step hold? (THP-M1)")
    z = np.zeros((1, 1))
    for T0, C in ((1300., 5000.), (1000., 5000.), (800., 5000.)):
        ex = lambda t: (T0**-3 + 3 * 1.7 * SIG * t / C) ** (-1 / 3)
        for sub in (1, 4):
            T, w = np.array([T0]), 0.0
            for s in range(30):
                for _ in range(sub):
                    T, _q = net_step(T, np.array([C]), z, z, np.array([1.7]),
                                     np.zeros(1), 1.0 / sub, Ts=0.)
                w = max(w, abs(T[0] - ex(s + 1)))
            val(f"{T0:.0f} K panel, 5 kJ/(m2 K), {sub} substeps: worst error in 30 s", w, "K")
    for n in (12, 40, 96, 192):
        val(f"flops per 1 s step, {n} nodes", 2 * (2 * n**3 / 3 + 6 * n * n + 60 * n))


def fluxes():
    head("Sunlight by distance (THP-M2)")
    for n, a in (("Mercury perihelion", .30750), ("Mercury mean", .387098),
                 ("Mercury aphelion", .46670), ("Venus", .723332), ("Mars", 1.523679),
                 ("Jupiter", 5.2044), ("Saturn", 9.5826), ("Uranus", 19.19126),
                 ("Neptune", 30.07), ("Pluto", 39.48), ("150 au", 150.)):
        val(f"{n} at {a} au", S0 / a**2, "W/m2")


def fin():
    head("Radiating fin (THP-M6)")
    def exact(m2, n=2000):
        # y'' = m2*y^4 on 0..1, y(0)=1, y'(1)=0; eta = -y'(0)/m2
        def shoot(ye):
            y, v, h = ye, 0.0, 1.0 / n
            for _ in range(n):
                k1, l1 = v, m2 * y**4
                k2, l2 = v + h / 2 * l1, m2 * (y + h / 2 * k1)**4
                k3, l3 = v + h / 2 * l2, m2 * (y + h / 2 * k2)**4
                k4, l4 = v + h * l3, m2 * (y + h * k3)**4
                y += h / 6 * (k1 + 2 * k2 + 2 * k3 + k4)
                v += h / 6 * (l1 + 2 * l2 + 2 * l3 + l4)
                if y > 5:
                    return 5.0, v
            return y, v
        ye = brentq(lambda s: shoot(s)[0] - 1, .05, 1)
        return shoot(ye)[1] / m2
    for m2 in (.1, .3, 1., 2., 4.):
        e = exact(m2)
        x = m2
        a = (1 + 2.6 * x)**-.49
        print(f"    fin number {x:4.1f}: exact {e:.4f}, fit (1 + 2.6 N)^-0.49 {a:.4f}, error {100*(a/e-1):+.1f}%")


def life():
    head("Battery life and radiation wear (THP-M12, THP-M13)")
    N100 = 1000.
    k = log(60000 / N100) / log(1 / .2)
    val("cycle-life exponent through 1,000 at 100% and 60,000 at 20%", k)
    for d in (.1, .2, .4, .8):
        val(f"   cycles at {100*d:.0f}% depth", N100 * d**-k)
    val("nickel-hydrogen cycles at full depth from 38,000 at 35%", 38000 * .35**2.54)
    val("LEO orbits in ten years at 92.9 min", 10 * YEAR / 92.9 / 60)
    # NASA TN D-2098, table B8: peak power left, tungsten light; group A and mean of B, C, D
    fl = np.array([1e13, 1e14, 1e15, 1e16])
    for nm, left in (("p-on-n", 1 - np.array([29.7, 52.3, 72.4, 85.6]) / 100),
                     ("n-on-p", 1 - np.array([3.2, 13.5, 34.43, 59.2]) / 100)):
        kr, l0 = curve_fit(lambda x, a, b: 1 - a * np.log10(1 + x / 10**b), fl, left, p0=(.2, 13.5))[0]
        val(f"silicon {nm}: fitted slope and fluence", kr)
        val("", 10**l0, "e/cm2")
        k2, f2 = (.188, 2.0e11) if nm == "p-on-n" else (.245, 3.9e13)
        print("       left, measured", left.round(3), "with the document's pair", (1 - k2 * np.log10(1 + fl / f2)).round(3))
    val("1 m2 of 1958 cells facing the Sun at 1 au, 310 K, wiring 0.92",
        .10 * S0 * f_cell(S0, 310., kL=0, **SI) * .92, "W")
    for f, p in ((1.3e15, .84), (3.6e15, .76), (9e15, .67)):
        val(f"triple-junction power left at {f:.1e} e/cm2 (paper {p})",
            1 - .205 * log10(1 + f / 2.6e14))


def batteries():
    head("Battery voltage (THP-M13): one-hour discharge, and the 28 V bus")
    q = np.array([0, .1, .25, .5, .75, .9, 1.])
    for nm, v, x, n in (("lithium-ion", (3.00, 3.45, 3.58, 3.72, 3.92, 4.06, 4.18), .04, 8),
                        ("silver-zinc", (1.50, 1.60, 1.60, 1.60, 1.60, 1.86, 1.86), .06, 20),
                        ("nickel-cadmium", (1.15, 1.25, 1.27, 1.277, 1.284, 1.287, 1.290), .06, 20),
                        ("nickel-hydrogen", (1.15, 1.25, 1.28, 1.30, 1.33, 1.37, 1.42), .04, 22)):
        v = np.array(v)
        m = np.trapezoid(v, q) if hasattr(np, "trapezoid") else np.trapz(v, q)
        d = x * m
        print(f"    {nm}: mean open {m:.3f} V, mean at one-hour rate {m - d:.3f} V a cell; {n} cells: "
              f"{n * v[-1]:.1f} V full and unloaded, {n * (np.interp(.5, q, v) - d):.1f} V at half charge, "
              f"{n * (v[1] - d):.1f} V at 10%, {n * (v[0] - d):.1f} V empty")


def mars():
    head("Mars dust (THP-M12)")
    la, de = radians(-2.3), radians(5)
    for w, g in ((.97, .65), (.94, .70), (.90, .70)):
        r = daily(10.8, la, de, w=w, g=g) / daily(.6, la, de, w=w, g=g)
        val(f"scattering albedo {w}, asymmetry {g}: 645 Wh at tau 0.6 falls at tau 10.8 to", 645 * r, "Wh")
    r = daily(10.8, la, de, w=.92, g=.70) / daily(.6, la, de, w=.92, g=.70)
    case("THP-V10", "Opportunity, array energy at tau 10.8", 645 * r, 22, .05, "Wh")
    for t in (.3, .5, 1, 2, 4, 6, 10.8):
        val(f"daily transmission at equator, tau {t}", daily(t, 0, 0) / daily(1e-6, 0, 0))


def dust_table():
    head("Mars transmission table (THP-M12), dust albedo 0.92, asymmetry 0.70, ground 0.2")
    mus = (.1, .2, .4, .6, .8, 1.0)
    print("     tau " + "".join(f"{m:8.1f}" for m in mus))
    for t in (.1, .3, .5, 1, 2, 3, 5, 8, 12):
        print(f"   {t:5.1f} " + "".join(f"{mars_T(t, m, w=.92, g=.70):8.3f}" for m in mus))


def shield(rc, x0=.8, th=.6, Rp=8., Lp=60.):
    """Cone from the core edge to the payload edge: slope and volume of the shield."""
    k = (Rp - rc) / Lp
    r1, r2 = rc + x0 * k, rc + (x0 + th) * k
    return k, pi * th / 3 * (r1**2 + r1 * r2 + r2**2)


def plant():
    head("Mass of a 1 MW electric plant from the part rules (THP-M16)")
    eta = .55 * (1 - 500 / 1150)
    for Pe in (1000., 1020., 28.):
        Pt = Pe / eta
        rc = .35 * max(1, Pt / 1000)**(1 / 3)
        parts = dict(core=300 + .25 * Pt, shield=shield(rc)[1] * 1500, conversion=5 * Pe,
                     electronics=3 * Pe, radiator=408.8 * 7 * Pe / 1000)
        if Pe == 1000:
            val("core radius with reflector", rc, "m")
            for k, v in parts.items():
                val(k, v, "kg")
        m = sum(parts.values())
        val(f"{Pe:.0f} kW electric: total", m, "kg")
        val("      specific power", Pe * 1000 / m, "W/kg")
        val("      conversion and electronics, share", 100 * 8 * Pe / m, "%")


def shadow():
    head("Shadow shield geometry (THP-M16)")
    # core radius .35 m, shield .6 m thick starting .8 m out, payload radius 8 m at 60 m
    k, V = shield(.35)
    val("half-angle", degrees(atan(k)), "deg")
    val("shield volume", V, "m3")
    k2, V2 = shield(.35, Rp=.35 + 60 * tan(2 * atan(k)))
    val("shield volume at twice the half-angle", V2, "m3")
    val("full-power fissions per second per watt", 1 / (200e6 * 1.602176634e-19))


def sky():
    head("Sky heat (THP-M2)")
    for nm, T, e in (("Earth, clear, 288 K", 288., .74), ("Earth, overcast, 288 K", 288., .97),
                     ("Mars, tau 0.5, 210 K", 210., .26), ("Venus, 737 K", 737., 1.)):
        val(nm, e * SIG * T**4, "W/m2")
    val("net loss of a 300 K plate, emissivity 0.9, clear Earth sky at 288 K",
        .9 * SIG * (300**4 - .74 * 288**4), "W/m2")
    val("   the same to space", .9 * SIG * 300**4, "W/m2")


if __name__ == "__main__":
    analytic_cases()
    lu_step_check()
    heating_tables()
    fluxes()
    moon()
    earth()
    shields()
    insulation()
    cooler()
    iss_radiators()
    t4_table()
    fin()
    convection()
    frost()
    solar()
    mars()
    dust_table()
    life()
    batteries()
    sky()
    energy_orbit()
    fuel_cell()
    rtg()
    reactor()
    decay_heat()
    shadow()
    plant()
    beaming()
    examples()
    warp()
    head("Summary")
    n = lambda w: [c for c, r in RESULTS if r == w]
    print(f"    {len(n('PASS'))} pass, {len(n('MISS'))} miss, {len(n('FIT'))} fit")
    print(f"    MISS: {', '.join(n('MISS')) or 'none'}")
    print(f"    FIT: {', '.join(n('FIT')) or 'none'}")
    print(f"    run time {time.time() - T0_CLOCK:.1f} s")
