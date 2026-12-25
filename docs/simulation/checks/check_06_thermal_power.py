"""Design evidence for docs/simulation/06-thermal-and-power.md. Not game code.

Reproduces the worked numbers in the document and runs every validation case
marked "checked". Standard library, numpy and scipy only.
Run: python check_06_thermal_power.py
"""
from math import (acos, asin, atan, cos, degrees, exp, log, log10, pi, radians, sin,
                  sqrt, tan)
import time

import numpy as np
from scipy.optimize import brentq, nnls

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


def case(cid, name, got, pub, tol, unit="", absolute=False, note=""):
    """tol is relative unless absolute=True.

    Tolerances are the defaults of 00-foundations.md: 5% for performance, 10% for
    temperatures (entered as 10 K or less), 5 K for time-warp and segment error.
    """
    err = got - pub if absolute else (got - pub) / pub
    ok = abs(err) <= tol
    e = f"{err:+.3g} {unit}" if absolute else f"{100*err:+.1f}%"
    t = f"{tol:g} {unit}" if absolute else f"{100*tol:g}%"
    RESULTS.append((cid, ok))
    print(f"{cid:9s} {name:58s} computed {got:11.5g} published {pub:11.5g} "
          f"{unit:6s} error {e:>12s} tol {t:>8s} {'PASS' if ok else 'MISS'} {note}")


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


# ------------------------------------------------------------------ THP-M1
def net_step(T, C, G, R, Rs, Q, dt, Ts=T_SPACE, nit=2):
    """Backward Euler, fixed number of Newton steps, dense solve.

    G: conductance W/K, R: radiative area m2 (both symmetric), Rs: to space.
    Returns new temperatures and the heat sent to space, booked from the last
    linearization so that the energy ledger closes to round-off.
    """
    Told = T.copy()
    Tk = T.copy()
    for _ in range(nit):
        T3, T4 = Tk**3, Tk**4
        A = (np.diag(C / dt + G.sum(1) + 4 * SIG * T3 * (R.sum(1) + Rs))
             - G - 4 * SIG * R * T3[None, :])
        b = (C / dt * Told + Q + 3 * SIG * T4 * (R.sum(1) + Rs)
             - 3 * SIG * (R @ T4) + SIG * Rs * Ts**4)
        prev = Tk
        Tk = np.linalg.solve(A, b)
    qsp = SIG * Rs * (4 * prev**3 * Tk - 3 * prev**4 - Ts**4)
    return Tk, float(qsp.sum())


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

    # V3 view factor closed form against quadrature
    worst = max(abs(f_plate_sphere(radians(l), H) - f_quad(radians(l), H))
                for H in (1.0627, 1.5, 6.6) for l in (0, 45, 80, 90, 100, 120))
    case("THP-V3", "plate-to-sphere view factor, worst of 18", worst, 0.0, 1e-3, "", True)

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
    f = lambda x: 1 / ((1 / (.5 * (1 - x)) - 1) * 1 / x**4) if x < 1 else 0
    g = lambda x: (1 - .3 * (1 - x)) / (.3 * (1 - x)) / x**4
    xs = np.linspace(.4, .97, 5701)
    best = xs[int(np.argmin([g(x) for x in xs]))]
    # Carnot itself gives exactly 3/4
    gc = lambda x: x / (1 - x) / x**4
    bc = xs[int(np.argmin([gc(x) for x in xs]))]
    case("THP-V5", "Tcold/Thot for least radiator area, ideal cycle", bc, .75, 1e-3, "", True)
    val("same, at 30% of Carnot", best)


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
    case("THP-V7", "Webb sunshield layer 5 where it sees no open edge", T5, 221, 10, "K", True)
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
        case("THP-V8", "ISS wing, new, with 0.92 for wiring and mismatch", P * .92 / 1e3, 31, .05, "kW")
    # Juno: ratio method. 14 kW near Earth, 500 W at 5.56 au
    def scale(P1, r, kL, T1=None):
        G = S0 / r**2
        a, b = cell_T(S0) if T1 is None else T1, cell_T(G)
        return P1 / r**2 * f_cell(G, b, kL=kL, **TJ) / f_cell(S0, a, kL=0, **TJ), b
    p, t = scale(14000, 5.56, 0)
    val("Juno at 5.56 au, no low-light loss: power", p, "W")
    val("   panel temperature", t, "K")
    kL = brentq(lambda k: scale(14000, 5.56, k)[0] - 500, 0, .4)
    val("low-light loss coefficient fitted to Juno", kL)
    p, t = scale(18000, 5.7, kL)
    val("Lucy estimate, 18 kW at 1 au (unconfirmed), 5.7 au: published 504 W", p, "W")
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
    case("THP-V12a", "Voyager 2 power on 7 October 2011", P(34.13), 269.2, .05, "W")
    for t in (10, 20, 45, 48):
        val(f"   Voyager 1 predicted after {t} years", P(t), "W")
    val("   predicted loss rate in year 45", P(45) - P(46), "W/year")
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


def decay_groups():
    """Fit of ten exponentials to the Way-Wigner form, for use as state."""
    lam = 10.0 ** -np.arange(0, 10)
    t = np.logspace(-1, 8.5, 400)
    R = .0622 * (t + .74)**-.2
    A = np.exp(-np.outer(t, lam))
    x, _ = nnls(A / R[:, None], np.ones(len(t)))
    return lam, x, float(np.abs(A @ x / R - 1).max())


def reactor():
    head("Fission reactor (THP-M16)")
    per = brentq(lambda T: (KA / (1 + KL * T)).sum() - .15, 1, 1e4)
    case("THP-V13a", "KRUSTY period for 15 cents", per, 50, .05, "s")
    al = 1.42 / 780
    val("mean temperature feedback, $1.42 over 20 to 800 C", al * 100, "cents/K")
    o = kinetics(30e-6, 20., lambda t: 0., 6000., 9000., 0., al, 1., 3000., lambda t: .15)
    i = int(o[:, 1].argmax())
    case("THP-V13b", "KRUSTY first power peak, free run", o[i, 1] / 1e3, 3.7, .05, "kW")
    # Loss of active cooling at T = 27 h: load 2.65 kW to 1.35 kW.
    # The one fitted number is UA, set so that the lowest power is 1.2 kW.
    low = lambda u: kinetics(2650., 800., lambda t: 1350., 6000., 9000., u,
                             .002, 2., 3000.)[:, 1].min() - 1200
    UA = brentq(low, 20, 60, xtol=.05)
    val("fuel to heat-pipe conductance fitted to the 1.2 kW minimum", UA, "W/K")
    o = kinetics(2650., 800., lambda t: 1350., 6000., 9000., UA, .002, 1., 4 * 3600.)
    d = o[:, 2] - 800
    case("THP-V13c", "KRUSTY fuel overshoot after loss of cooling", d.max(), 16, .10, "K")
    case("THP-V13d", "KRUSTY settled power equals the load", o[-1, 1], 1350, .05, "W")
    zc = [k for k in range(1, len(d)) if d[k - 1] * d[k] < 0]
    case("THP-V13e", "KRUSTY oscillation period", 2 * (zc[2] - zc[1]) / 60, 21, .05, "min")
    lam, x, e = decay_groups()
    print("    decay-heat groups: lambda (1/s), fraction of fission power")
    print("      " + " ".join(f"{l:.0e}:{v:.5f}" for l, v in zip(lam, x)))
    val("largest error of the ten-group fit, 0.1 s to 10 years", e)
    b = lambda T0: float((x * (1 - np.exp(-lam * T0))).sum())
    for T0, n in ((60, "1 min"), (1800, "30 min"), (86400, "24 h")):
        val(f"decay heat after running {n} (paper: 3, 5, 6%)", 100 * b(T0), "%")
    dh = b(28 * 3600) * 2700 - b(3600) * 1350
    case("THP-V14", "KRUSTY decay heat at scram", dh, 80, .05, "W")
    for tc, n in ((10, "10 s"), (3600, "1 h"), (86400, "1 day"), (30 * 86400, "30 days")):
        f = float((x * np.exp(-lam * tc) * (1 - np.exp(-lam * YEAR))).sum())
        val(f"decay heat {n} after a one-year run", 100 * f, "% of full power")


def warp():
    head("Network in orbit: 60 s steps against 5 s steps (section 4)")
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


def mli(Th, Tc, N, Nb, ef=.031):
    # modified Lockheed equation for perforated double-aluminized film, silk net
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
    for f, p in ((1.3e15, .84), (3.6e15, .76), (9e15, .67)):
        val(f"triple-junction power left at {f:.1e} e/cm2 (paper {p})",
            1 - .205 * log10(1 + f / 2.6e14))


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


def plant():
    head("Mass of a 1 MW electric plant from the part rules (THP-M16)")
    eta = .55 * (1 - 500 / 1150)
    Pt = 1000 / eta
    parts = dict(core=300 + .25 * Pt, shield=.478 * 1500, conversion=5000., electronics=3000.,
                 radiator=408.8 * 7)
    for k, v in parts.items():
        val(k, v, "kg")
    val("total", sum(parts.values()), "kg")
    val("specific power", 1e6 / sum(parts.values()), "W/kg")


def shadow():
    head("Shadow shield geometry (THP-M16)")
    # core radius .25, shield .8 m thick at .4 m from core centre, payload radius 8 m at 60 m
    rc, x0, th, Rp, Lp = .35, .8, .6, 8., 60.
    t = atan((Rp + rc) / Lp)
    r1, r2 = rc + x0 * tan(t), rc + (x0 + th) * tan(t)
    V = pi * th / 3 * (r1**2 + r1 * r2 + r2**2)
    val("half-angle", degrees(t), "deg")
    val("shield volume", V, "m3")
    val("area grows with half-angle: volume at twice the angle",
        pi * th / 3 * ((rc + x0 * tan(2 * t))**2 + (rc + x0 * tan(2 * t)) * (rc + (x0 + th) * tan(2 * t))
                       + (rc + (x0 + th) * tan(2 * t))**2), "m3")
    val("full-power fissions per second per watt", 1 / (200e6 * 1.602176634e-19))


if __name__ == "__main__":
    analytic_cases()
    lu_step_check()
    heating_tables()
    fluxes()
    moon()
    shields()
    insulation()
    cooler()
    iss_radiators()
    t4_table()
    fin()
    convection()
    solar()
    mars()
    dust_table()
    life()
    energy_orbit()
    fuel_cell()
    rtg()
    reactor()
    shadow()
    plant()
    beaming()
    examples()
    warp()
    head("Summary")
    print(f"    {sum(ok for _, ok in RESULTS)} of {len(RESULTS)} cases pass; "
          f"MISS: {', '.join(c for c, ok in RESULTS if not ok) or 'none'}")
    print(f"    run time {time.time() - T0_CLOCK:.1f} s")
