"""Evidence script for docs/simulation/03-structures-and-mass.md.

Reproduces the worked numbers and the validation cases marked "checked" or "fit".
A fit is a comparison whose inputs or coefficients were chosen with the answer in view.
This is evidence for the design, not game code. Nothing in the game may import it.
Standard library, numpy and scipy only. Run time is a few seconds.
"""
import csv
import math
import os
import numpy as np

G0 = 9.80665
KPA, MPA, GPA = 1e3, 1e6, 1e9
LB, LBF, INCH, FT, PSI = 0.45359237, 4.4482216152605, 0.0254, 0.3048, 6894.757
results = []


def head(title):
    print("\n== " + title)


def case(ident, what, got, pub, tol, unit="", kind="rel", fit=False):
    """tol is a fraction for kind 'rel', an absolute number for kind 'abs', a factor for kind 'factor'.
    A fit is reported but never counted as a pass."""
    err = (got - pub) / pub if kind == "rel" else got - pub
    ok = abs(math.log(got / pub)) <= math.log(tol) if kind == "factor" else abs(err) <= tol
    if kind == "factor":
        err = got / pub - 1
    e = f"{100*err:+.1f}%" if kind != "abs" and abs(err) > 1e-4 else f"{err:+.2e}"
    t = f"{100*tol:g}%" if kind == "rel" and tol > 1e-4 else f"{tol:g}"
    print(f"{ident:9s} {what:58s} {got:12.5g} {pub:12.5g} {unit:7s} {e:>10s}  tol {t:6s} {'FIT' if fit else 'PASS' if ok else 'MISS'}")
    results.append((ident, what, got, pub, err, ok, fit))
    return ok


# ---------------------------------------------------------------- STR-M1
# density kg/m3, modulus Pa, ultimate Pa, yield Pa at room temperature
MAT = {
    "2219": (2840, 72.4e9, 434e6, 352e6),
    "2195": (2700, 78.0e9, 558e6, 517e6),
    "2014": (2800, 72.4e9, 462e6, 407e6),
    "301":  (7900, 185e9, 1380e6, 1100e6),
}
# Room-temperature axial fatigue tests at stress ratio -1 on polished bar and sheet, NASA contract
# NAS8-11300 (Martin CR-65-70, NTRS 19660001322): peak stress in ksi, cycles to failure.
KSI = 6.894757e6
TESTS = {
    "2219-T87": [(50, 900), (46, 3e3), (46, 3e3), (40, 4e3), (40, 9.9e3), (40, 1.49e4), (40, 2.27e4), (35, 2.43e4),
                 (35, 2.82e4), (35, 3.19e4), (30, 4.86e4), (30, 1.4e5), (30, 1.66e5), (25, 1.8e5), (25, 3.08e5),
                 (25, 6.76e5)],
    "2014-T6": [(50, 3e3), (50, 4e3), (50, 5e3), (40, 2e4), (40, 2.5e4), (40, 3.3e4), (30, 1.3e5), (30, 1.57e5),
                (30, 3.95e5), (25, 1.26e5), (25, 1.76e5), (25, 5.63e5)],
    "7075-T6": [(63, 1.5e3), (63, 1.8e3), (63, 2e3), (40, 1.4e4), (40, 1.8e4), (40, 1.9e4), (30, 2.8e4), (30, 3.2e4),
                (30, 4.1e4)],
    "321 annealed": [(60, 500), (50, 1e3), (45, 1e3), (45, 2e3), (42, 5e3), (40, 6e3), (40, 8e3), (40, 1.2e4),
                     (35, 7.2e4), (33, 9.8e4), (33, 2.98e5), (32, 1.09e5), (32, 4.74e5)],
}
WELD_2219 = {30: (1e3, 6e3, 9e3), 20: (2.4e4, 3.3e4, 5.3e4), 15: (7.9e4, 1.94e5, 2.09e5), 10: (2.04e6, 1.22e6)}
KF = 2.0                # detail factor of a machined skin with welds


def basquin(points):
    """Least-squares line through log(reversals) against log(stress). Returns sigma_f', b, scatter factor."""
    x = np.log([p[0] * KSI for p in points])
    y = np.log([2 * p[1] for p in points])
    m, c = np.polyfit(x, y, 1)
    r = y - (m * x + c)
    return math.exp(-c / m), 1 / m, math.exp(r.std(ddof=2))


def fatigue_life(smax, sa, sf, b, Fty, Kf=KF):
    """Cycles to failure. The peak at the detail is capped at yield, STR-M13."""
    return 0.5 * (math.sqrt(min(Kf * smax, Fty) * Kf * sa) / sf) ** (1 / b)


FS_ULT = 1.4            # NASA-STD-5001B, metallic structures
NOF = 1.80              # non-optimum factor, "average" value from the NASA sizing course


# ---------------------------------------------------------------- STR-M2
def gamma_axial(r_over_t):
    """SP-8007 lower bound knockdown factor, axial compression. Held beyond R/t = 1500."""
    phi = math.sqrt(min(r_over_t, 1500.0)) / 16.0
    return 1.0 - 0.901 * (1.0 - math.exp(-phi))


def t_monocoque(N, R, E, Fcy):
    """Skin gauge that carries ultimate line load N; 12 fixed iterations."""
    if N <= 0:
        return 0.0
    t = math.sqrt(N * R / (0.605 * 0.5 * E))
    for _ in range(12):
        t = math.sqrt(N * R / (0.605 * gamma_axial(R / t) * E))
    return max(t, N / Fcy)


def t_stiffened(N, R, E, Fcy):
    """Smeared thickness of a stiffened shell, taken as a monocoque with knockdown 1."""
    if N <= 0:
        return 0.0
    return max(math.sqrt(N * R / (0.605 * E)), N / Fcy)


def t_hoop(p, R, Ftu, Fty):
    """Wall for pressure: 1.4 on ultimate, proof test at 1.05 without yielding."""
    return p * R * max(FS_ULT / Ftu, 1.05 / Fty)


def yield_check(Nh, Nx, t, tbar, Fty, plain):
    """Skin and smeared wall that keep the von Mises stress at limit load below F_ty / 1.05.
    Nh: hoop line load p R, Nx: axial compression, both at limit load."""
    Y = Fty / 1.05
    together = math.sqrt(Nh**2 + Nh * Nx + Nx**2) / Y       # skin and smeared wall the same
    if plain:
        t = max(t, tbar, together)
        return t, t
    sx = Nx / tbar
    if sx < Y:
        t = max(t, Nh / ((math.sqrt(4 * Y * Y - 3 * sx * sx) - sx) / 2))
    if sx >= Y or t > tbar:
        t = tbar = max(tbar, together)
    return t, tbar


K_DOME = math.sqrt(0.5)     # dome height over radius


def dome(R, k=K_DOME):
    e = math.sqrt(1 - k * k)
    return 2 / 3 * math.pi * R**3 * k, math.pi * R * R * (1 + k * k / e * math.atanh(e))


def tank_geometry(m, rho, R, ndomes=2, ullage=0.03):
    """ndomes is the net number of dome volumes added to the barrel: 2 for a
    separate tank, 0 for the upper tank above a common bulkhead (one dome gained
    at the top, one lost to the bulkhead that bulges up into it)."""
    V = m / rho / (1 - ullage)
    Vd, Ad = dome(R)
    n = ndomes
    L = (V - n * Vd) / (math.pi * R * R)
    if L < 0:                       # too small for a barrel: closed ellipsoid
        R = (V / (4 / 3 * math.pi * K_DOME)) ** (1 / 3)
        L, Ad = 0.0, dome(R)[1]
    return V, L, R, Ad


def bulkhead_areal(dp, R, rho, E, gamma=0.25):
    """Sandwich common bulkhead, sized for reverse pressure dp. h = 0.02 R."""
    h, Rc = 0.02 * R, R / K_DOME
    tf = max(FS_ULT * dp * Rc**2 * math.sqrt(1 - 0.09) / (4 * gamma * E * h), 0.5e-3)
    return 2 * tf * rho + 80.0 * h + 2.0


QALPHA_D = 2000.0           # design dynamic pressure times angle of attack, Pa rad
P_AMB_MAXQ = 25 * KPA       # outside pressure at maximum dynamic pressure


def design_moment(sn, S, L, cna=2.0):
    """Bending moment at distance sn from the nose of a free-free uniform beam
    pushed sideways at the nose. Peaks at 4/27 N L one third of the way down."""
    xi = min(max(sn / L, 0.0), 1.0)
    return cna * QALPHA_D * S * L * xi * (1 - xi) ** 2


def stage_mass(s, show=False):
    """Dry mass from propellant load, diameter, pressures, material and loads."""
    R = s["D"] / 2
    rho, E, Ftu, Fcy = MAT[s["mat"]]
    nfull, nq, nburn, above = s["nfull"], s["nq"], s["nburn"], s["above"]
    tmin = s.get("tmin", 1.6e-3)
    geo = [tank_geometry(m, r, R, 0 if s["cb"] and i == 0 else 2)
           for i, (_, m, r, _, _) in enumerate(s["tanks"])]
    wall = t_monocoque if s["build"] == "monocoque" else t_stiffened
    bare, gauge = {}, {}
    sn = s["top"]                       # distance of the current cut from the nose

    def line(mprop, sn, relief=0.0):
        M = design_moment(sn, s["S"], s["L"])
        cases = ((nfull * (above + mprop), 0.0),    # largest acceleration while full
                 (nq * (above + mprop), M),         # maximum dynamic pressure
                 (nburn * above, 0.0))              # own burnout
        worst = max(w * G0 / (2 * math.pi * R) + mm / (math.pi * R * R) for w, mm in cases)
        return max(FS_ULT * worst - relief * R / 2, 0.0), max(worst - relief * R / 2, 0.0)

    def dry_shell(name, mprop, length):
        nonlocal sn
        sn += length
        t = max(t_stiffened(line(mprop, sn)[0], R, E, Fcy), tmin)
        gauge[name] = t
        bare[name] = 2 * math.pi * R * length * t * rho

    passed = 0.0
    if s.get("skirts", True):
        dry_shell("forward skirt", 0, K_DOME * R + 0.3)
    for i, ((name, m, r, pmax, pmin), (V, L, Rt, Ad)) in enumerate(zip(s["tanks"], geo)):
        gauges, skins = [], []
        for j in range(4):
            z = (j + 0.5) / 4 * L
            p = pmax + r * G0 * nfull * (z + K_DOME * Rt)
            Nult, Nlim = line(passed, sn + z, pmin - P_AMB_MAXQ)
            skin = max(t_hoop(p, Rt, Ftu, Fcy), tmin)
            skin, smeared = yield_check(p * Rt, Nlim, skin, max(skin, wall(Nult, Rt, E, Fcy)), Fcy,
                                        s["build"] == "monocoque")
            gauges.append(smeared)
            skins.append(skin)
        sn += L
        gauge[name + " barrel"] = sum(gauges) / 4
        gauge[name + " skin"] = sum(skins) / 4
        bare[name + " barrel"] = 2 * math.pi * Rt * L * rho * sum(gauges) / 4
        pbot = pmax + r * G0 * nfull * (L + 2 * K_DOME * Rt)
        t_up = max(t_hoop(pmax, Rt, Ftu, Fcy) * K_DOME, tmin)
        t_dn = max(t_hoop(pbot, Rt, Ftu, Fcy) * K_DOME, tmin)
        if s["cb"]:
            bare[name + " dome"] = Ad * rho * (t_up if i == 0 else t_dn)
        else:
            bare[name + " domes"] = Ad * rho * (t_up + t_dn)
        passed += m * s.get("carry", 1.0)
        if i == 0 and not s["cb"]:
            dry_shell("intertank", passed, 2 * K_DOME * R + 0.5)
    if s.get("skirts", True):
        dry_shell("aft skirt", passed, K_DOME * R + 0.5)
    shell = NOF * sum(bare.values())
    if s["cb"]:
        shell += geo[0][3] * bulkhead_areal(100 * KPA, R, rho, E)
    area = [2 * math.pi * g[2] * g[1] + 2 * g[3] for g in geo]
    ins = sum(a * (2.88 if t[2] < 100 else 1.123 if s.get("coldfoam") else 0.0)
              for a, t in zip(area, s["tanks"]))
    length = sum(g[1] for g in geo) + 4 * K_DOME * R
    parts = {"shell": shell, "insulation": ins, "engines": s["engines"]}
    if s.get("T", 0):
        parts["thrust structure"] = 2.55e-4 * s["T"]
        parts["gimbals"] = s["neng"] * 237.8 * (s["T"] / s["neng"] / s["pc"]) ** 0.9375
        parts["wiring"] = 1.058 * math.sqrt(s["m0"]) * length**0.25
        parts["avionics"] = 10 * s["m0"] ** 0.361
    total = sum(parts.values())
    if show:
        print(f"  {s['name']:14s} " + ", ".join(f"{k} {v:.0f}" for k, v in parts.items()))
    return total, parts, bare, gauge


# ---------------------------------------------------------------- STR-M4
def assemble(items):
    """items: (mass, r[3], I_own[3x3]). Returns mass, center, inertia about the center."""
    m = sum(i[0] for i in items)
    c = sum(i[0] * i[1] for i in items) / m
    J = np.zeros((3, 3))
    for mi, ri, Ii in items:
        d = ri - c
        J += Ii + mi * (np.dot(d, d) * np.eye(3) - np.outer(d, d))
    return m, c, J


def cyl_inertia(m, R, L, solid=True):
    """Cylinder about its own center, x is the axis. Shell if solid is False."""
    ax = m * R * R * (0.5 if solid else 1.0)
    tr = m * (R * R / 4 + L * L / 12) if solid else m * (R * R / 2 + L * L / 12)
    return np.diag([ax, tr, tr])


# ---------------------------------------------------------------- STR-M5
def section_loads(x, m, xF, Fx, Fz):
    """Axial force, shear and bending moment at the lump boundaries by inertia relief.

    x: lump centers from the tail, m: lump masses. xF, Fx, Fz: each external force acts at its own
    station. Returned values act on the part forward of the cut. Axial positive in compression.
    """
    mt = m.sum()
    xc = (m * x).sum() / mt
    I = (m * (x - xc) ** 2).sum()
    ax, az = Fx.sum() / mt, Fz.sum() / mt
    al = (Fz * (xF - xc)).sum() / I         # d2w/dx dt2
    fz = az + al * (x - xc)                 # specific force along the body
    cut = 0.5 * (x[:-1] + x[1:])
    N, V, M = np.zeros(len(cut)), np.zeros(len(cut)), np.zeros(len(cut))
    for k, xk in enumerate(cut):
        u, f = x > xk, xF > xk
        N[k] = (m[u] * ax).sum() - Fx[f].sum()
        V[k] = (m[u] * fz[u]).sum() - Fz[f].sum()
        M[k] = (m[u] * fz[u] * (x[u] - xk)).sum() - (Fz[f] * (xF[f] - xk)).sum()
    return cut, N, V, M


# ---------------------------------------------------------------- STR-M8
def beam_modes(nodes, EI, GA, mu, nm=3):
    """Free-free Timoshenko beam, two degrees of freedom per node.

    nodes: N+1 positions, EI, GA, mu (mass per length) per element.
    Returns elastic frequencies in Hz and mass-normalized shapes.
    """
    N = len(nodes)
    K, Mm = np.zeros((2 * N, 2 * N)), np.zeros((2 * N, 2 * N))
    for e in range(N - 1):
        L = nodes[e + 1] - nodes[e]
        ph = 12 * EI[e] / (GA[e] * L * L)
        k = EI[e] / (L**3 * (1 + ph)) * np.array(
            [[12, 6 * L, -12, 6 * L],
             [6 * L, (4 + ph) * L * L, -6 * L, (2 - ph) * L * L],
             [-12, -6 * L, 12, -6 * L],
             [6 * L, (2 - ph) * L * L, -6 * L, (4 + ph) * L * L]])
        q = mu[e] * L / 420 * np.array(
            [[156, 22 * L, 54, -13 * L],
             [22 * L, 4 * L * L, 13 * L, -3 * L * L],
             [54, 13 * L, 156, -22 * L],
             [-13 * L, -3 * L * L, -22 * L, 4 * L * L]])
        i = slice(2 * e, 2 * e + 4)
        K[i, i] += k
        Mm[i, i] += q
    C = np.linalg.cholesky(Mm)
    Ci = np.linalg.inv(C)
    w, y = np.linalg.eigh(Ci @ K @ Ci.T)
    sh = Ci.T @ y
    return np.sqrt(np.abs(w[2:2 + nm])) / (2 * math.pi), sh[:, 2:2 + nm]


def modal_step(q, v, f, w, z, h):
    """Exact update of q'' + 2 z w q' + w^2 q = f for constant f over h."""
    wd = w * math.sqrt(1 - z * z)
    e = math.exp(-z * w * h)
    c, s = math.cos(wd * h), math.sin(wd * h)
    qs = f / (w * w)
    a, b = q - qs, (v + z * w * (q - qs)) / wd
    qn = qs + e * (a * c + b * s)
    vn = e * (-z * w * (a * c + b * s) + wd * (-a * s + b * c))
    return qn, vn


# ---------------------------------------------------------------- STR-M9
XI = 1.8411837813           # first root of J1'(x)


def slosh(mliq, R, h, a):
    """Lateral first mode in an upright cylinder. Returns w, m1, m0, pendulum length."""
    t = math.tanh(XI * h / R)
    w = math.sqrt(XI * a / R * t)
    m1 = mliq * 2 * t / (XI * (XI**2 - 1)) * R / h
    return w, m1, mliq - m1, R / (XI * t)


def slosh_step(y, v, V, m1, s_, w, z, M0, I0, F, T, ax, h):
    """One coupled step of the rigid part (lateral and pitch, state V = [velocity, rate]) and all slosh
    masses (y, v relative to their tanks), STR-M9. M0 and I0 leave the slosh masses out, s_ is the rest
    station of each mass ahead of the rigid part's center, F and T the external force and torque."""
    d = 1 + z * w * h + (w * h / 2) ** 2            # midpoint rule
    v0 = ((2 - d) * v - w * w * h * y) / d          # with no tank acceleration
    y0 = y + h * (v + v0) / 2
    k = h / d                                       # change of v per unit of tank acceleration, minus sign
    g = h * k / 2
    e = m1 * (1 - k / h)                            # effective mass that follows the tank
    A = np.array([[M0 + e.sum(), (e * s_).sum()],
                  [(e * s_).sum() + (m1 * ax * g / 2).sum(), I0 + (e * s_ * s_).sum() + (m1 * ax * g * s_ / 2).sum()]])
    f = -m1 * (v0 - v) / h
    b = np.array([F + f.sum(), T + (f * s_).sum() + (m1 * ax * (y + y0) / 2).sum()])
    acc = np.linalg.solve(A, b)
    a = acc[0] + acc[1] * s_
    return y0 - g * a, v0 - k * a, V + acc * h


def slosh_energy(y, v, V, m1, s_, w, M0, I0):
    u = V[0] + V[1] * s_ + v
    return 0.5 * (M0 * V[0] ** 2 + I0 * V[1] ** 2 + (m1 * u * u).sum() + (m1 * w * w * y * y).sum())


def slosh_height(R, h):
    """Rest height of the slosh mass above a flat tank bottom."""
    return h - 2 * R / XI * math.tanh(XI * h / (2 * R))


def slosh_height_potential(R, h, n=4000):
    """Same height from the pressure field of the first wave, integrated numerically
    over wall and bottom, less the moment of the shifted weight."""
    k = XI / R
    z = (np.arange(n) + 0.5) * h / n
    c = np.cosh(k * z)
    J1 = lambda x: sum((-1) ** i / (math.factorial(i) * math.factorial(i + 1)) * (x / 2) ** (2 * i + 1) for i in range(20))
    wall = J1(XI) * math.pi * R
    force = wall * c.sum() * h / n
    m_wall = wall * (c * z).sum() * h / n
    r = (np.arange(n) + 0.5) * R / n
    m_bot = math.pi * (J1(k * r) * r * r).sum() * R / n
    lp = R / (XI * math.tanh(XI * h / R))
    return (m_wall + m_bot) / force - lp


def slosh_damping(R, h, a, nu, baffle_w=0.0, baffle_d=0.0, eta=0.0):
    x = XI * h / R
    z = 0.79 * math.sqrt(nu / math.sqrt(a * R**3)) * (
        1 + 0.318 / math.sinh(x) * (1 + (1 - h / R) / math.cosh(x)))
    if baffle_w > 0:
        A = baffle_w / R * (2 - baffle_w / R)
        z += 2.83 * math.exp(-4.60 * baffle_d / R) * A**1.5 * math.sqrt(eta / R)
    return z


# ---------------------------------------------------------------- STR-M10
def pogo_gcrit(ws, zs, wh, zh):
    """Largest stable loop gain of the coupled structure and feed line (Routh)."""
    a, b = 2 * zs * ws, 2 * zh * wh
    c3, c1, c0 = a + b, a * wh**2 + b * ws**2, (ws * wh) ** 2
    return (ws**2 + wh**2 + a * b - c1 / c3 - c3 * c0 / c1) / wh**2


def pogo_roots(ws, zs, wh, zh, g):
    a, b = 2 * zs * ws, 2 * zh * wh
    return np.roots([1, a + b, ws**2 + wh**2 + a * b - g * wh**2,
                     a * wh**2 + b * ws**2, (ws * wh) ** 2])


# ---------------------------------------------------------------- STR-M13
def narrowband_damage_rate(f0, srms, A, b):
    """Miner damage per second for a Rayleigh stress process, N = A S^-b."""
    return f0 / A * (math.sqrt(2) * srms) ** b * math.gamma(1 + b / 2)


# ---------------------------------------------------------------- STR-M7, M11, M12, M14, M15
def split(pieces, v, w, c):
    """Rigid partition of a body: every piece keeps the local velocity and the spin."""
    return [(m, r, v + np.cross(w, r - c), J) for m, r, J in pieces]


def acoustic_power_level(F, ue, eta=0.005):
    return 10 * math.log10(0.5 * eta * F * ue / 1e-12)


# Spectrum, direction and source position of PRP-M23, read from the tables in document 02
ST_ = np.array([0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5])
SHARE = np.array([0.95, 3.8, 9.5, 13.4, 7.5, 3.0, 0.85, 0.11, 0.034, 0.0095, 0.0019])
ANG = [0, 30, 45, 60, 75, 90, 120, 150, 180]
DIRECTION = {0.015: [-6, 0, 4, 6, 1, -5, -9, -13, -13], 0.15: [-12, -6, -1, 4, 4, 0, -3, -10, -11],
             1.5: [-12, -6, -1, 4, 2, 1, -2, -5, -6]}


def pad_zone(F, ue, De, n, height):
    """Level at a vehicle zone at a height above a deflector that turns the exhaust level with the ground,
    without deflector loss or water. Returns the level, the level if the power spread evenly from
    10 De down the exhaust, and the loudest third-octave band."""
    f = 10.0 ** (np.arange(41) / 10)
    St = f * De * math.sqrt(n) / ue
    share = np.exp(np.interp(np.log(St), np.log(ST_), np.log(SHARE)))
    share = np.where(St < 0.002, 0.95 * (St / 0.002) ** 2, np.where(St > 5, 0.0019 * (St / 5) ** -2, share))
    LW = acoustic_power_level(F, ue)
    Lb = LW + 10 * np.log10(0.231 * St * share)
    x = De * np.interp(np.log(St), np.log([0.002, 5]), [50, 7])
    dist, th = np.hypot(x, height), 90 + np.degrees(np.arctan2(x, height))
    keys = sorted(DIRECTION)
    G = [np.interp(math.log(a), np.log(keys), [np.interp(b, ANG, DIRECTION[k]) for k in keys]) for a, b in zip(St, th)]
    L = Lb + G - 10 * np.log10(4 * math.pi * dist**2) + 3
    even = LW - 10 * math.log10(4 * math.pi * ((10 * De) ** 2 + height**2)) + 3
    return 10 * math.log10((10 ** (L / 10)).sum()), even, f[int(np.argmax(Lb))]


def wall_loss(f, m, D, cL=5100.0):
    """Level outside minus level inside a cabin, dB: STR-M11. m is the wall's mass per area, D the cabin's diameter."""
    fr = cL / (math.pi * D)
    return 20 * math.log10(m * fr) - 53 + 15 * math.log10(max(1.0, f / fr))


SKIN_MACH = (0.8, 1.0, 1.25, 1.65, 2.0, 3.2, 6.0, 10.0)
SKIN_NOISE = {"no tower": (0.80, 0.92, 0.95, 0.71, 0.63, 0.40, 0.26, 0.18), "tower": (0.80, 0.88, 1.27, 1.56, 1.40, 0.75, 0.95, 0.95),
              "tower and ring": (2.2, 2.5, 3.1, 4.5, 4.4, 4.4, 4.4, 4.4)}


def skin_noise(q, M, nose="tower"):
    """Root-mean-square pressure inside the Mercury capsule from the air over its skin, Pa: STR-M11."""
    return 1e-3 * q * float(np.interp(M, SKIN_MACH, SKIN_NOISE[nose]))


def room_level(W, area):
    """Level in a cabin of an inside surface area from a sound power W, dB."""
    return 10 * math.log10(W / 1e-12) + 6 - 10 * math.log10(0.3 * area)


def crush_loads(R, t, tbar, E, Fty, dc=0.01, stiffened=False):
    """STR-M6 hull points: load across the wall without pressure, its rise per pascal of pressure
    difference, and the load along the wall at a rim."""
    gam = 1.0 if stiffened else gamma_axial(R / t)
    N = min(0.605 * gam * E * tbar**2 / R, Fty * tbar)
    return math.pi * Fty * t * t, 2 * math.pi * R * dc, 2 * math.sqrt(2 * R * dc) * N


def torus(R, r, p, w_load, sigma, rho, g, allowance=1.3):
    """Rotating torus shell, STR-M15. w_load is supported mass per meter of rim.
    Returns the skin area for tube pressure, the area for ring tension, and the shell mass."""
    a_tube = 2 * math.pi * r * r * p / sigma
    a_hoop = (w_load * g * R + p * math.pi * r * r) / (sigma - rho * g * R)
    return a_tube, a_hoop, allowance * 2 * math.pi * R * rho * max(a_tube, a_hoop)


# ---------------------------------------------------------------- real stages for STR-V9 and STR-V15
def T_(name, m, rho, pmax, pmin):
    return (name, m, rho, pmax * KPA, pmin * KPA)


SV = dict(S=79.5, L=110.6)      # Saturn V body cross-section m2 and length m
# nfull: axial load factor while full. nq: at maximum dynamic pressure. nburn: at own burnout.
# top: distance of the stage top from the vehicle nose. above: mass carried on top.
FLEET = [
    dict(name="S-IC", actual=130422, D=10.06, mat="2219", cb=False, build="stiffened",
         nfull=1.25, nq=1.25, nburn=3.94, above=658304, top=68.5, **SV, m0=2938315, T=33.85e6,
         neng=5, pc=6.77e6, engines=5 * 8391,
         tanks=[T_("LOX", 1499479, 1141, 159, 130), T_("RP-1", 646319, 807, 200, 165)]),
    dict(name="S-II", actual=36158, D=10.06, mat="2014", cb=True, build="stiffened",
         nfull=3.94, nq=1.8, nburn=1.82, above=173705, top=43.7, **SV, m0=653e3, T=5.14e6,
         neng=5, pc=5.26e6, engines=5 * 1578,
         tanks=[T_("LH2", 71720, 70.8, 230, 200), T_("LOX", 371515, 1141, 290, 240)]),
    dict(name="S-IVB", actual=11273, D=6.6, mat="2014", cb=True, build="stiffened",
         nfull=3.94, nq=1.8, nburn=1.45, above=51674, top=25.8, **SV, m0=170e3, T=1.02e6,
         neng=1, pc=5.26e6, engines=1578,
         tanks=[T_("LH2", 19780, 70.8, 230, 200), T_("LOX", 87315, 1141, 290, 240)]),
    # External Tank: the boosters carry most of the oxygen weight through the intertank beam,
    # so half of it is counted on the hydrogen tank ("carry").
    dict(name="ET lightweight", actual=29937, D=8.4, mat="2219", cb=False, build="stiffened",
         nfull=1.5, nq=1.5, nburn=3.0, above=0, top=0, S=0, L=47, carry=0.5, engines=0, coldfoam=True,
         tanks=[T_("LOX", 629340, 1141, 253, 239), T_("LH2", 106261, 70.8, 234, 220)]),
    dict(name="ET super light", actual=26535, D=8.4, mat="2195", cb=False, build="stiffened",
         nfull=1.5, nq=1.5, nburn=3.0, above=0, top=0, S=0, L=47, carry=0.5, engines=0, coldfoam=True,
         tanks=[T_("LOX", 629340, 1141, 253, 239), T_("LH2", 106261, 70.8, 234, 220)]),
    dict(name="SLS core", actual=85275, D=8.4, mat="2219", cb=False, build="stiffened",
         nfull=1.5, nq=1.5, nburn=3.5, above=120e3, top=33, S=55.4, L=98, m0=2.6e6, T=9.1e6,
         neng=4, pc=20.6e6, engines=4 * 3527, coldfoam=True,
         tanks=[T_("LOX", 843700, 1141, 253, 239), T_("LH2", 143800, 70.8, 234, 220)]),
    dict(name="Atlas V CCB", actual=20743, D=3.81, mat="2219", cb=False, build="stiffened",
         nfull=1.25, nq=1.25, nburn=5.0, above=40e3, top=25.8, S=22.9, L=58.3, m0=334e3, T=4.15e6,
         neng=1, pc=25.7e6, engines=5480,
         tanks=[T_("LOX", 207e3, 1141, 250, 200), T_("RP-1", 77e3, 807, 250, 200)]),
    dict(name="Delta IV CBC", actual=26760, D=5.1, mat="2219", cb=False, build="stiffened",
         nfull=1.25, nq=1.25, nburn=4.0, above=52e3, top=30, S=20.4, L=70, m0=244e3, T=3.3e6,
         neng=1, pc=10.2e6, engines=6747, coldfoam=True,
         tanks=[T_("LOX", 171e3, 1141, 250, 200), T_("LH2", 28.5e3, 70.8, 230, 200)]),
    dict(name="Centaur III", actual=1914, D=3.05, mat="301", cb=True, build="monocoque", tmin=0.36e-3,
         nfull=5.0, nq=1.8, nburn=5.0, above=8e3, top=14, S=13.9, L=58.3, m0=31e3, T=99e3,
         neng=1, pc=4.2e6, engines=168,
         tanks=[T_("LH2", 3150, 70.8, 190, 160), T_("LOX", 17680, 1141, 250, 200)]),
    dict(name="Delta IV 5 m upper", actual=3490, D=5.0, mat="2219", cb=False, build="stiffened",
         nfull=4.0, nq=1.8, nburn=4.0, above=20e3, top=17, S=20.4, L=70, m0=50e3, T=110e3,
         neng=1, pc=4.4e6, engines=301,
         tanks=[T_("LH2", 3900, 70.8, 170, 140), T_("LOX", 23300, 1141, 250, 200)]),
]


# Used for no choice of coefficient. The rules of STR-M2 were fixed on the ten stages above.
BLIND = [
    dict(name="Ariane 5 EPC", actual=14700, D=5.4, mat="2219", cb=True, build="stiffened",
         nfull=1.6, nq=1.6, nburn=3.6, above=33e3, top=21, S=22.9, L=53, m0=225e3, T=1.39e6,
         neng=1, pc=11.7e6, engines=2100,
         tanks=[T_("LOX", 150e3, 1141, 350, 300), T_("LH2", 25e3, 70.8, 250, 215)]),
    dict(name="Ariane 5 ESC-A", actual=4540, D=5.4, mat="2219", cb=False, build="stiffened",
         nfull=3.6, nq=1.8, nburn=3.0, above=13e3, top=17, S=22.9, L=53, m0=30e3, T=65e3,
         neng=1, pc=3.7e6, engines=165,
         tanks=[T_("LH2", 2500, 70.8, 250, 215), T_("LOX", 12400, 1141, 250, 200)]),
    dict(name="H-IIA first", actual=13600, D=4.0, mat="2219", cb=False, build="stiffened",
         nfull=1.5, nq=1.5, nburn=4.0, above=30e3, top=17, S=13.0, L=53, m0=144e3, T=1.098e6,
         neng=1, pc=12.0e6, engines=1800, coldfoam=True,
         tanks=[T_("LOX", 85.5e3, 1141, 250, 200), T_("LH2", 14.5e3, 70.8, 250, 215)]),
    dict(name="H-IIA second", actual=3000, D=4.0, mat="2219", cb=False, build="stiffened",
         nfull=4.0, nq=1.8, nburn=4.0, above=8e3, top=11, S=13.0, L=53, m0=28e3, T=137e3,
         neng=1, pc=3.58e6, engines=269,
         tanks=[T_("LH2", 2770, 70.8, 250, 215), T_("LOX", 13830, 1141, 250, 200)]),
]


# Mercury-Redstone booster. Liftoff, empty and spacecraft masses, thrust and chamber pressure are those of
# missions/suborbital-mercury-redstone-3.md. Tank pressures, 350 kg of peroxide and gas, the engine's 658 kg and the
# default alloy (the real tanks were of another one) are assumed. Propellant is split at the published ratio of 1.324.
_prop = 29982 - 3717 - 1833 - 350
REDSTONE = dict(name="Redstone", actual=3717, D=1.78, mat="2219", cb=False, build="stiffened",
                nfull=1.25, nq=1.5, nburn=6.3, above=1833, top=7.9, S=2.49, L=25.4, m0=29982, T=397.9e3,
                neng=1, pc=2.19e6, engines=658,
                tanks=[T_("alcohol", _prop / 2.324, 860, 250, 200), T_("LOX", _prop * 1.324 / 2.324, 1141, 250, 200)])


def saturn_sections(fill):
    """Saturn V stack: x0, x1, dry mass, liquid mass, radius, smeared wall thickness.
    Walls come from the mass model above, not from Saturn drawings."""
    g = {s["name"]: stage_mass(s)[3] for s in FLEET[:3]}
    a, b, c = g["S-IC"], g["S-II"], g["S-IVB"]
    return [
        (0.0, 9.5, 75e3, 0, 5.03, a["aft skirt"]),
        (9.5, 19.6, 12e3, 646319 * fill, 5.03, a["RP-1 barrel"]),
        (19.6, 24.6, 10e3, 0, 5.03, a["intertank"]),
        (24.6, 39.0, 20e3, 1499479 * fill, 5.03, a["LOX barrel"]),
        (39.0, 47.6, 18.6e3, 0, 5.03, a["forward skirt"]),
        (47.6, 53.0, 22e3, 371515, 5.03, b["aft skirt"]),
        (53.0, 64.0, 10e3, 71720, 5.03, b["LH2 barrel"]),
        (64.0, 72.5, 7.8e3, 0, 4.2, b["forward skirt"]),
        (72.5, 76.0, 6.3e3, 87315, 3.3, c["aft skirt"]),
        (76.0, 82.5, 3.0e3, 19780, 3.3, c["LH2 barrel"]),
        (82.5, 85.7, 3.94e3, 0, 3.3, c["forward skirt"]),
        (85.7, 94.2, 17e3, 0, 2.6, c["forward skirt"]),
        (94.2, 102.0, 28.8e3, 0, 1.95, 3e-3),
        (102.0, 110.6, 4.0e3, 0, 0.6, 3e-3)]


def stack_modes(sections, h=1.0, E=72.4e9):
    nodes, EI, GA, mu = [0.0], [], [], []
    for x0, x1, md, ml, R, t in sections:
        n = max(2, int(round((x1 - x0) / h)))
        for k in range(n):
            nodes.append(x0 + (x1 - x0) * (k + 1) / n)
            EI.append(E * math.pi * R**3 * t)
            GA.append(E / 2.6 * math.pi * R * t)
            mu.append((md + ml) / (x1 - x0))
    return beam_modes(np.array(nodes), EI, GA, mu)


def rainflow_damage(s, A, b):
    """Four-point rainflow count of a stress record, Miner sum with N = A S_a^-b."""
    st, D = [], 0.0
    d = np.diff(s)
    tp = s[1:-1][d[:-1] * d[1:] < 0]
    for x in tp:
        st.append(x)
        while len(st) >= 4:
            r1, r2, r3 = abs(st[-3] - st[-4]), abs(st[-2] - st[-3]), abs(st[-1] - st[-2])
            if r2 <= r1 and r2 <= r3:
                D += (r2 / 2) ** b / A
                del st[-3:-1]
            else:
                break
    return D


def main():
    head("Analytic cases")
    n = 40
    L, EI, mu = 10.0, 1e6, 100.0
    f, _ = beam_modes(np.linspace(0, L, n + 1), [EI] * n, [1e15] * n, [mu] * n)
    for i, bl in enumerate((4.730040745, 7.853204624, 10.995607838)):
        case("STR-V1", f"uniform free-free beam, mode {i+1}", f[i],
             (bl / L) ** 2 * math.sqrt(EI / mu) / (2 * math.pi), 1e-4, "Hz")

    # exact modal update against the closed form, 10 Hz mode, 1000 steps of 10 ms
    w, z, h, fc = 2 * math.pi * 10, 0.01, 0.01, 3.0
    q = v = 0.0
    for _ in range(1000):
        q, v = modal_step(q, v, fc, w, z, h)
    wd, t = w * math.sqrt(1 - z * z), 10.0
    exact = fc / w**2 * (1 - math.exp(-z * w * t) * (math.cos(wd * t) + z * w / wd * math.sin(wd * t)))
    case("STR-V2", "modal update, 10 Hz, 1000 steps of 10 ms", q, exact, 1e-9, "m")

    # inertia relief: uniform beam pushed at the nose peaks at 4/27 N L
    n = 24
    x = (np.arange(n) + 0.5) * L / n
    m = np.full(n, mu * L / n)
    cut, N_, V_, M_ = section_loads(x, m, np.array([L]), np.zeros(1), np.array([1000.0]))
    j = int(np.argmax(np.abs(M_)))
    case("STR-V3", "peak moment of a beam pushed at the nose, 24 stations", abs(M_[j]), 4 / 27 * 1000 * L, 0.01, "N m")
    case("STR-V3", "its place, distance from the nose over length", 1 - cut[j] / L, 1 / 3, 0.02, "")

    # mass properties: slices reassemble to the whole
    m0, R, Lc = 5e4, 2.0, 20.0
    k = 10
    items = [(m0 / k, np.array([(i + 0.5) * Lc / k, 0, 0]), cyl_inertia(m0 / k, R, Lc / k)) for i in range(k)]
    mt, c, J = assemble(items)
    case("STR-V4", "ten slices of a cylinder, transverse inertia", J[1, 1], cyl_inertia(m0, R, Lc)[1, 1], 1e-12, "kg m2")
    # breakup into the ten slices keeps momentum and angular momentum
    vb, wb = np.array([800.0, 30.0, -12.0]), np.array([0.05, 0.4, -0.2])
    parts = split(items, vb, wb, c)
    P = sum(mi * vi for mi, _, vi, _ in parts)
    H = sum(np.cross(ri - c, mi * (vi - vb)) + Ji @ wb for mi, ri, vi, Ji in parts)
    case("STR-V4", "breakup, linear momentum", np.linalg.norm(P), m0 * np.linalg.norm(vb), 1e-12, "kg m/s")
    case("STR-V4", "breakup, angular momentum", np.linalg.norm(H), np.linalg.norm(J @ wb), 1e-12, "N m s")

    # slosh: the rest height formula against the pressure field; slosh masses of all modes
    case("STR-V12", "slosh mass height, h/R = 1.5", slosh_height(2.0, 3.0), slosh_height_potential(2.0, 3.0), 1e-4, "m")
    from scipy.special import jnp_zeros
    xi = jnp_zeros(1, 20000)
    case("STR-V12", "slosh masses of all modes, shallow tank, over liquid mass", float((2 / (xi**2 - 1)).sum()), 1.0, 1e-4, "")

    # slosh coupled to a free body: S-IC with 197 t sloshing on 700 t, then two tanks with pitch
    w1 = np.array([2 * math.pi * 0.573])
    for h in (0.02, 0.01):
        y, v, V = np.array([0.1]), np.zeros(1), np.zeros(2)
        m1, s1, zz = np.array([197e3]), np.zeros(1), np.zeros(1)
        e0, up, t, ylast = slosh_energy(y, v, V, m1, s1, w1, 700e3, 1.0), [], 0.0, 0.1
        for i in range(int(1000 / h)):
            y, v, V = slosh_step(y, v, V, m1, s1, w1, zz, 700e3, 1.0, 0.0, 0.0, 0.0, h)
            if ylast < 0 <= y[0]:
                up.append((i + 1) * h - h * y[0] / (y[0] - ylast))
            ylast = y[0]
        case("STR-V12", f"coupled slosh frequency, {h*1e3:.0f} ms steps", (len(up) - 1) / (up[-1] - up[0]),
             0.573 * math.sqrt(1 + 197 / 700), 1e-3, "Hz")
        case("STR-V12", f"energy kept after 1,000 s, {h*1e3:.0f} ms steps",
             slosh_energy(y, v, V, m1, s1, w1, 700e3, 1.0) / e0, 1.0, 1e-6)
    m1, s1 = np.array([197e3, 60e3]), np.array([-4.0, 22.0])
    w2, zz = 2 * math.pi * np.array([0.573, 0.7]), np.zeros(2)
    y, v, V = np.array([0.1, -0.2]), np.zeros(2), np.zeros(2)
    e0 = slosh_energy(y, v, V, m1, s1, w2, 700e3, 3e8)
    for i in range(100000):
        y, v, V = slosh_step(y, v, V, m1, s1, w2, zz, 700e3, 3e8, 0.0, 0.0, 0.0, 0.01)
    case("STR-V12", "energy, two tanks with pitch, 1,000 s", slosh_energy(y, v, V, m1, s1, w2, 700e3, 3e8) / e0, 1.0, 1e-6)
    pl = 700e3 * V[0] + (m1 * (V[0] + V[1] * s1 + v)).sum()
    print(f"          linear momentum left, over the largest carried by the slosh: {abs(pl)/(197e3*0.1*w2[0]):.1e}")

    # pogo: at the critical gain the least stable root sits on the imaginary axis
    ws, zs, zh = 2 * math.pi * 5.25, 0.01, 0.05
    for ratio in (1.0, 0.4):
        g = pogo_gcrit(ws, zs, ratio * ws, zh)
        r = pogo_roots(ws, zs, ratio * ws, zh, g)
        case("STR-V5", f"pogo, largest real part at critical gain, ratio {ratio}", r.real.max() / ws, 0.0, 1e-9, "", "abs")
        print(f"          critical gain {g:.5f}; 4*zs*zh = {4*zs*zh:.5f}")

    # narrow-band damage against a rainflow count of a synthetic record
    rng = np.random.default_rng(3)
    f0, fs, T = 2.0, 64.0, 40000.0
    nn = int(T * fs)
    F = np.fft.rfft(rng.standard_normal(nn))
    fr = np.fft.rfftfreq(nn, 1 / fs)
    F *= (np.abs(fr - f0) < 0.1)
    s = np.fft.irfft(F, nn)
    s *= 1.0 / s.std()
    for b in (4.0, 8.0):
        case("STR-V6", f"fatigue rate, narrow band against rainflow, b = {b:.0f}",
             narrowband_damage_rate(f0, 1.0, 1.0, b) * T, rainflow_damage(s, 1.0, b), 0.10, "")

    head("Shell and tank sizing")
    print("  knockdown factor: " + ", ".join(f"R/t {k}: {gamma_axial(k):.3f}" for k in (100, 250, 500, 1000, 1500)))
    Nx = 5892e3 / (math.pi * 396) * 1.4
    print(f"  S-IC intertank smeared wall with the course's own inputs: "
          f"{math.sqrt(Nx * 198 / (0.6 * 10.1e6)):.3f} inch (course: 0.465)")

    # S-IC wall gauges. Design rule: absolute ullage pressure plus head at 1.25 g, factor 1.4
    for tank, rho, pull, depth, lo, up in (("LOX", 1141, 159e3, 12.4, 0.254, 0.190),
                                           ("RP-1", 807, 200e3, 5.9, 0.193, 0.170)):
        R = 5.03
        for where, z, pub in (("bottom", depth + K_DOME * R, lo), ("top", K_DOME * R, up)):
            t = 1.4 * (pull + rho * G0 * 1.25 * z) * R / MAT["2219"][2] * 1e3
            case("STR-V8", f"S-IC {tank} tank skin, {where} of barrel", t, pub * INCH * 1e3, 0.10, "mm")

    head("Saturn V modes from the mass model's own wall thickness")
    f100 = stack_modes(saturn_sections(1.0))[0]
    f85, f50, f0 = (stack_modes(saturn_sections(x))[0] for x in (0.85, 0.5, 0.0))
    print("  bending, Hz, full: " + ", ".join(f"{v:.3f}" for v in f100) + "; empty first stage: "
          + ", ".join(f"{v:.3f}" for v in f0))
    fa, fb = stack_modes(saturn_sections(1.0))[0], stack_modes(saturn_sections(1.0), 0.5)[0]
    case("STR-V10", "bending mode 3, 1 m against 0.5 m elements", fa[2], fb[2], 0.01, "Hz")
    case("STR-V10", "bending f(empty)/f(85% full), 1/40 model test", f0[0] / f85[0], 43.8 / 39.4, 0.10, "")
    case("STR-V10", "bending f(50%)/f(85% full), 1/40 model test", f50[0] / f85[0], 40.6 / 39.4, 0.10, "")
    case("STR-V10", "bending f2/f1 at 85% full, 1/40 model test", f85[1] / f85[0], 71.7 / 39.4, 0.10, "")
    fx = axial_modes(1.0)
    print("  first axial mode by fill: " + ", ".join(f"{x:.2f}: {axial_modes(x)[0]:.2f} Hz" for x in (1.0, 0.7, 0.5, 0.324, 0.1)))
    case("STR-V11", "first axial mode, full-scale test", fx[0], 3.75, 0.10, "Hz")
    case("STR-V11", "second axial mode, full-scale test", fx[1], 4.46, 0.10, "Hz")
    case("STR-V11", "first axial mode in flight at 107 s", axial_modes(0.324)[0], 4.8, 0.10, "Hz")

    head("Stage dry mass from published relationships and one fitted allowance")
    err = []
    for s in FLEET:
        t = stage_mass(s, True)[0]
        err.append(t / s["actual"] - 1)
        case("STR-V9", f"{s['name']} dry mass", t, s["actual"], 0.30, "kg", fit=True)
    e = np.array(err)
    print(f"  mean {100*e.mean():+.1f}%, rms {100*math.sqrt((e**2).mean()):.1f}%, "
          f"standard deviation {100*e.std(ddof=1):.1f}% over {len(e)} stages")
    case("STR-V9", "fleet mean ratio, model over actual", 1 + e.mean(), 1.0, 0.10, "", fit=True)
    global NOF, QALPHA_D
    NOF = 1.54
    alt = np.array([stage_mass(s)[0] / s["actual"] - 1 for s in FLEET])
    NOF = 1.80
    print(f"  with the other published allowance, 1.54: mean {100*alt.mean():+.1f}%, rms {100*math.sqrt((alt**2).mean()):.1f}%")
    sk = {s["name"]: stage_mass(s)[3] for s in FLEET}["S-IC"]
    print(f"  S-IC oxygen barrel: skin {sk['LOX skin']*1e3:.1f} mm, smeared {sk['LOX barrel']*1e3:.1f} mm")
    print("  allowance that would match each stage: " + ", ".join(
        f"{s['name']} {1.80 + (s['actual'] - stage_mass(s)[0]) / sum(stage_mass(s)[2].values()):.2f}" for s in FLEET))
    eb = []
    for s in BLIND:
        t = stage_mass(s, True)[0]
        eb.append(t / s["actual"] - 1)
        case("STR-V15", f"blind: {s['name']} dry mass", t, s["actual"], 0.30, "kg")
    eb = np.array(eb)
    ea = np.concatenate([e, eb])
    print(f"  blind mean {100*eb.mean():+.1f}%; all {len(ea)} stages: mean {100*ea.mean():+.1f}%, "
          f"rms {100*math.sqrt((ea**2).mean()):.1f}%")
    case("STR-V15", "blind mean ratio, model over actual", 1 + eb.mean(), 1.0, 0.10, "")
    tot, parts, _, gauge = stage_mass(REDSTONE)
    case("STR-V29", "Mercury-Redstone booster dry mass", tot, REDSTONE["actual"], 0.30, "kg")
    fab = (REDSTONE["actual"] - 658) / (tot - 658)
    print("  Redstone parts: " + ", ".join(f"{k} {v:.0f}" for k, v in parts.items()) + f"; as-built factor {fab:.2f}")
    g = []
    for s in FLEET + BLIND:
        t = stage_mass(s)[0]
        g.append((t + 0.15 * (t - s["engines"])) / s["actual"] - 1)
    g = np.array(g)
    print(f"  with 15% growth allowance on everything but engines: mean {100*g.mean():+.1f}%, rms {100*math.sqrt((g**2).mean()):.1f}%")
    for qa in (855.0, 4000.0, QALPHA_D):
        keep, QALPHA_D = QALPHA_D, qa
        x = np.array([stage_mass(s)[0] / s["actual"] - 1 for s in FLEET + BLIND])
        QALPHA_D = keep
        print(f"  design q-alpha {qa:.0f} Pa rad: mean {100*x.mean():+.1f}%, rms {100*math.sqrt((x**2).mean()):.1f}%, "
              f"Centaur {100*x[8]:+.0f}%")
    x = np.array([stage_mass({**s, "skirts": False})[0] / s["actual"] - 1 for s in FLEET + BLIND])
    print(f"  without skirts: mean {100*x.mean():+.1f}%")
    for c in (0.0, 0.5, 1.0):
        print(f"  ET lightweight with {c:.1f} of the oxygen weight on the hydrogen tank: "
              f"{100*(stage_mass({**FLEET[3], 'carry': c})[0]/29937-1):+.0f}%")
    M_sv = design_moment(110.6 / 3, 79.5, 110.6)
    print(f"  Saturn V design moment at {QALPHA_D:.0f} Pa rad: {M_sv/1e6:.2f} MN m at a third of the length")
    d = {s["name"]: stage_mass(s)[0] for s in FLEET}
    case("STR-V13", "External Tank, mass saved by the 2195 redesign",
         d["ET lightweight"] - d["ET super light"], 7500 * LB, 0.30, "kg")

    head("Apollo 11 axial load at 161.6 s, 3.94 g")
    # upper masses from the flight evaluation report's table 20-9; loads read from its figure 9-2
    a = 3.94 * G0
    upper = 119119 + 1939 + 49735 + 3663.0
    x, m = np.array([10.0, 48.0, 75.0]), np.array([164381.0, 479964 + 5206, upper])
    N = section_loads(x, m, np.array([0.0]), np.array([m.sum() * a]), np.zeros(1))[1]
    case("STR-V20", "axial load between S-IC and S-II", N[0] / 1e6, 25.0, 0.10, "MN")
    case("STR-V20", "axial load between S-II and S-IVB", N[1] / 1e6, 7.16, 0.10, "MN")

    head("Fatigue tests, NASA contract NAS8-11300")
    fits = {k: basquin(p) for k, p in TESTS.items()}
    for k, (sf, b, sc) in fits.items():
        print(f"  {k}: sigma_f' {sf/1e6:.0f} MPa, b {b:.3f}, scatter a factor of {sc:.1f}")
    sf, b, _ = fits["2219-T87"]
    for sa, n in WELD_2219.items():
        case("STR-V16", f"life of welded 2219 at +-{sa} ksi, detail factor 2", fatigue_life(sa * KSI, sa * KSI, sf, b, 352e6),
             math.exp(np.mean(np.log(n))), 3.0, "cycles", "factor")
    j = 0.95 * 48.9 * KSI
    print(f"  welded 2219 from zero to 95% of joint strength: {fatigue_life(j, j/2, sf, b, 352e6):.0f} cycles")

    head("Skin of the 1975 torus study")
    w_, p_ = 530e6 / (2 * math.pi * 830.0), 50e3
    at, ah, ms = torus(830.0, 65.0, p_, w_, 200e6, 2700, G0, 1.0)
    case("STR-V17", "torus skin thickness", ah / (2 * math.pi * 65) * 100, 2.1, 0.10, "cm")
    case("STR-V17", "torus shell mass with allowance 1.3", 1.3 * ms / 1e6, 156.0, 0.10, "kt", fit=True)
    print(f"  area for tube pressure {at:.2f} m2, for ring tension {ah:.2f} m2, bare shell {ms/1e6:.0f} kt")

    head("Rupture thrust")
    A, dp = math.pi * (27.6 * FT / 2) ** 2, 33 * PSI - 14.1 * KPA
    case("STR-V14", "ET hydrogen tank losing its aft dome", A * dp / 1e6, 2.8 * LBF, 0.10, "MN")
    print("  at 32 and 34 psi, million lbf: " + ", ".join(f"{A*(q*PSI-14.1e3)/LBF/1e6:.2f}" for q in (32, 34)))

    worked()


def axial_modes(fill, E=72.4e9):
    """Axial rod with every liquid column hung on its tank bottom by the springiness
    of the tank wall. Pressure wave speed in a thin tank: sqrt(E t / (2 rho R))."""
    sec = saturn_sections(fill)
    g = {s["name"]: stage_mass(s)[3] for s in FLEET[:3]}
    walls = {1: (807, 5.03, g["S-IC"]["RP-1 skin"]), 3: (1141, 5.03, g["S-IC"]["LOX skin"]),
             5: (1141, 5.03, g["S-II"]["LOX skin"]), 6: (70.8, 5.03, g["S-II"]["LH2 skin"]),
             8: (1141, 3.3, g["S-IVB"]["LOX skin"]), 9: (70.8, 3.3, g["S-IVB"]["LH2 skin"])}
    n = len(sec) + 1
    nd = n + len(walls)
    K, M = np.zeros((nd, nd)), np.zeros(nd)
    for i, (a, b, md, ml, R, t) in enumerate(sec):
        k = E * 2 * math.pi * R * t / (b - a)
        K[np.ix_([i, i + 1], [i, i + 1])] += k * np.array([[1, -1], [-1, 1]])
        M[i] += md / 2
        M[i + 1] += md / 2
    j = n
    for i, (rho, R, tw) in walls.items():
        ml = max(sec[i][3], 1e3)
        h = ml / rho / (math.pi * R * R)
        w = math.pi / (2 * h) * math.sqrt(E * tw / (2 * rho * R))
        m1 = ml * 8 / math.pi**2
        M[i] += ml - m1
        M[j] += m1
        K[np.ix_([i, j], [i, j])] += m1 * w * w * np.array([[1, -1], [-1, 1]])
        j += 1
    d = 1 / np.sqrt(M)
    w2 = np.linalg.eigvalsh(K * d[:, None] * d[None, :])
    return np.sqrt(np.abs(w2[1:4])) / (2 * math.pi)


def worked():
    head("Worked numbers")
    # feed lines, STR-M3: wall by pressure or 1.6 mm, 1.8 for flanges and bellows, 1.3 for valves and gas plumbing
    d, l = 17 * 0.0254, 13.0
    one = math.pi * d * l * 1.6e-3 * 2840 * 1.8 * 1.3
    print(f"  S-IC oxygen feed lines, five of 17 in and 13 m: {5*one:.0f} kg, {100*5*one/130422:.1f}% of the dry mass")
    # outside pressure, STR-M6: a short tank by the 5/2 rule and the floor for long ones
    for nm, R, L, t in (("100 m3 tank", 1.85, 6.7, 1.79e-3), ("Redstone-size tank, 1.6 mm", 0.89, 5.0, 1.6e-3)):
        a, b = 0.69 * 72.4e9 * (t / R) ** 2.5 * R / L, 0.247 * 72.4e9 * (t / R) ** 3
        print(f"  crushing pressure of the {nm}: {max(a, b)/1e3:.2f} kPa (long-tube floor {b/1e3:.2f})")
    # frost, THP-M7: 2.5 mm at 150 kg/m3 after two hours in still air
    print(f"  frost on 30 m2 of bare oxygen tank after two hours: {30*2.5e-3*150:.0f} kg")
    print("  Saturn V slosh, pogo, separation and similar examples used in the document")
    w, m1, mr, lp = slosh(1499479, 5.03, 1499479 / 1141 / (math.pi * 5.03**2), 1.2 * G0)
    print(f"  S-IC LOX at liftoff, 1.2 g: f {w/2/math.pi:.3f} Hz, slosh mass {m1/1e3:.0f} t, pendulum {lp:.2f} m")
    h = 5.0
    ml = 1141 * math.pi * 5.03**2 * h
    w, m1, mr, lp = slosh(ml, 5.03, h, 3.8 * G0)
    print(f"  S-IC LOX with 5 m left, 3.8 g: f {w/2/math.pi:.3f} Hz, slosh mass {m1/1e3:.0f} t")
    nu = 1.9e-4 / 1141
    print(f"  damping, smooth wall {100*slosh_damping(5.03, 10, 1.2*G0, nu):.3f}%, "
          f"with ring baffle w/R 0.1 at depth 0.1 R and wave 0.1 R "
          f"{100*slosh_damping(5.03, 10, 1.2*G0, nu, 0.503, 0.503, 0.503):.2f}%")

    print("  Tank trade: 100 m3 cylinder with sqrt(2) domes, R = 1.85 m, 300 kPa, no axial load")
    for name, (rho, E, Fu, Fy) in MAT.items():
        R, p = 1.85, 300e3
        V, L, _, Ad = tank_geometry(97.0, 1.0, R)
        t = max(t_hoop(p, R, Fu, Fy), 0.36e-3)
        td = max(t * K_DOME, 0.36e-3)
        bare = rho * (2 * math.pi * R * L * t + 2 * Ad * td)
        N = 2 * math.pi * R * 0.605 * (gamma_axial(R / t) * E * t * t / R)
        print(f"    {name}: wall {t*1e3:.2f} mm, R/t {R/t:.0f}, bare {bare:.0f} kg, with 1.80 {1.8*bare:.0f} kg, "
              f"unpressurized axial load {N/1e3:.0f} kN, pressure adds {p*math.pi*R*R/1e3:.0f} kN")


    print(f"  wave height at the wall over slosh mass displacement, deep tank: {2*XI/(XI**2-1):.3f}")
    sec = saturn_sections(1.0)
    mt = sum(c[2] + c[3] for c in sec)
    xc = sum((c[2] + c[3]) * (c[0] + c[1]) / 2 for c in sec) / mt
    own = sum(c[3] * (c[4] ** 2 / 4 + (c[1] - c[0]) ** 2 / 12) for c in sec)
    tot = own + sum(c[2] * (c[4] ** 2 / 2 + (c[1] - c[0]) ** 2 / 12) for c in sec) + sum(
        (c[2] + c[3]) * ((c[0] + c[1]) / 2 - xc) ** 2 for c in sec)
    print(f"  Saturn V: mass {mt/1e3:.0f} t, center {xc:.1f} m from the tail, pitch inertia {tot:.3g} kg m2, "
          f"of which liquids about their own centers {100*own/tot:.1f}%")
    w = slosh(1499479, 5.03, 16.5, 1.2 * G0)[0]
    print(f"  smooth-wall slosh decay time, S-IC LOX at 1.2 g: {1/(w*slosh_damping(5.03, 16.5, 1.2*G0, nu))/3600:.1f} h")

    # acoustics, STR-M11
    lw = acoustic_power_level(33.85e6, 33.85e6 / 13.2e3)
    print(f"  Saturn V sound power level at 0.5%: {lw:.1f} dB, {10**(lw/10-12)/1e6:.0f} MW")
    for nm, a in (("Saturn V", (33.85e6, 33.85e6 / 13.2e3, 3.66, 5)), ("Falcon 9 first stage", (7.6e6, 2800.0, 0.92, 9))):
        for hz in (20, 50, 100):
            z, ev, fp = pad_zone(*a, hz)
            print(f"    {nm}, zone {hz} m above the deflector: {z:.1f} dB, spread evenly {ev:.1f} dB, loudest third-octave band {fp:.0f} Hz")
    for qd in (10e3, 35e3):
        print(f"    boundary-layer level at q = {qd/1e3:.0f} kPa: attached {20*math.log10(0.005*qd/2e-5):.1f} dB, "
              f"separated {20*math.log10(0.03*qd/2e-5):.1f} dB")

    # sound in a cabin, STR-M11: the wall of the Mercury capsule, 9.4 kg/m2 and 1.9 m across
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../oracles/seat/cabin_noise.csv"), encoding="utf-8") as f:
        band = [r for r in csv.DictReader(x for x in f if x[0] != "#") if r["inside_dB"]]
    off, inside = [], [0.0, 0.0]
    for r in band:
        mid, out, got = math.sqrt(float(r["low_Hz"]) * float(r["high_Hz"])), float(r["outside_dB"]), float(r["inside_dB"])
        off.append(out - got - wall_loss(mid, 9.4, 1.9))
        inside[0] += 10 ** ((out - wall_loss(mid, 9.4, 1.9)) / 10)
        inside[1] += 10 ** (got / 10)
    print(f"  Mercury wall, ring frequency {5100/math.pi/1.9:.0f} Hz: loss {wall_loss(100, 9.4, 1.9):.1f} dB below it, {wall_loss(3394, 9.4, 1.9):.1f} dB at 3.4 kHz; "
          "measured minus computed " + ", ".join(f"{x:+.1f}" for x in off))
    case("STR-V30", "Mercury cabin with an Atlas firing on the ground, whole level, dB", 10 * math.log10(inside[0]), 10 * math.log10(inside[1]), 3, "dB", "abs", fit=True)
    for nm, nose, at in (("Big Joe", "no tower", ((1.5, 0.86), (2.5, 0.52), (8.0, 0.21))), ("Little Joe 2", "tower", ((1.5, 1.54), (2.5, 1.02), (4.5, 0.84))),
                         ("Little Joe 1B", "tower and ring", ((1.4, 3.66), (1.8, 4.69)))):
        for M, pq in at:                                    # read from figure 8 of the report between the table's Mach numbers
            case("STR-V31", f"{nm}, 1000 times pressure inside over q at Mach {M:g}", 1e3 * skin_noise(1.0, M, nose), pq, 0.15, "", fit=True)
    area, jet = 8.0, 0.5 * 347e3 * 2500
    print(f"  capsule on a 347 kN engine: at ignition {pad_zone(347e3, 2350, 0.75, 1, 20)[0] - wall_loss(100, 9.4, 1.9):.0f} dB inside, "
          f"q 36.2 kPa at Mach 1.3 {20 * math.log10(skin_noise(36.2e3, 1.3) / 2e-5):.0f} dB, engine through the structure {room_level(1e-11 * jet, area):.0f} dB, "
          f"100 W fan {room_level(1e-7 * 100, area):.0f} dB; cabin of oxygen at 34 kPa and 295 K {20 * math.log10(34e3 / (259.8 * 295) * math.sqrt(1.4 * 259.8 * 295) / 410):+.1f} dB")

    # separation, STR-M12
    F, tb, m1, m2 = 8 * 88600 * LBF, 0.667, 164381.0, 659e3
    print(f"  S-IC retro rockets: {F/1e6:.2f} MN, {F*tb/m1:.1f} m/s on a 164.4 t stage in {tb} s")
    E, mr = 6000.0, 4000.0 * 120000.0 / 124000.0
    print(f"  6 kJ of springs between 4 t and 120 t: {math.sqrt(2*E/mr):.2f} m/s")

    # largest safe q-alpha, STR-M5. A stiffened station sized exactly for its design loads must
    # give back the design value when it is flown at any smaller one.
    R, P, dp, qa, Mpq = 5.03, 9.0e6, 105e3, 700.0, 9.0e3
    NP, Np = P / (2 * math.pi * R), dp * R / 2
    Mb = Mpq * QALPHA_D / (math.pi * R * R)
    tbar = t_stiffened(1.4 * (NP + Mb) - Np, R, 72.4e9, 352e6)
    t, tbar = yield_check(2 * Np, max(NP + Mb - Np, 0), 2 * Np * 1.4 / 434e6, tbar, 352e6, False)
    Y, sth = 352e6 / 1.05, 2 * Np / t
    room = min((0.605 * 72.4e9 * tbar**2 / R + Np) / 1.4 - NP, 434e6 * t / 1.4 - Np + NP,
               tbar * (math.sqrt(4 * Y * Y - 3 * sth**2) - sth) / 2 + Np - NP)
    print(f"  largest safe q-alpha of a station sized for {QALPHA_D} Pa rad: {QALPHA_D * room / Mb:.1f} Pa rad "
          f"(flown at {qa:.0f}: {qa * room / (Mpq * qa / (math.pi * R * R)):.1f})")

    # pogo on the S-IC oxygen side, illustrative, STR-M10
    pc, Te = 6.77e6, 6.77e6
    KT = 5 * 0.44 * Te / pc
    g = KT * 1141 * (4.0 * 0.9 + 13.0) / 4.0e5
    for rat in (1.0, 0.4):
        gc = pogo_gcrit(1.0, 0.01, rat, 0.05)
        gw = min(pogo_gcrit(1.0, 0.01, rat / q, 0.05) for q in np.linspace(0.7, 1.3, 61))
        print(f"  pogo example: loop gain {g:.3f}, line/structure frequency {rat}: critical {gc:.4f}, margin "
              f"{20*math.log10(gc/g):+.0f} dB; worst within 30% of the structure frequency {gw:.4f}, {20*math.log10(gw/g):+.0f} dB")

    print(f"  inlet gain twice too strong for the F-1 (3.3% against 1.6%): {20*math.log10(3.3/1.6):.1f} dB on the margin")
    D, pb = 17 * 0.0254, 400e3
    Vb, Af = 0.1 * D**3, math.pi * D * D / 4
    print(f"  17 inch line, 13 m, suction margin just met, inlet at {pb/1e3:.0f} kPa: gas {Vb*1e3:.1f} l, "
          f"line frequency {math.sqrt(Af / (13.0 * 1141 * Vb / pb)) / 2 / math.pi:.2f} Hz")

    # crush loads of hull points, STR-M6, and a docked joint, STR-M16
    t = t_hoop(300e3, 1.85, 434e6, 352e6)
    a, b, c = crush_loads(1.85, t, t, 72.4e9, 352e6)
    print(f"  hull point on the 100 m3 tank in 2219: {a/1e3:.1f} kN unpressurized, {b:.3f} N more per Pa, "
          f"{(a + b*(300e3 - 101325))/1e3:.1f} kN at 300 kPa on the ground; rim of the same wall {c/1e3:.1f} kN")
    print(f"  nozzle rim, radius 0.46 m, 1 mm of Inconel 718: {crush_loads(0.46, 1e-3, 1e-3, 200e9, 1034e6)[2]/1e3:.1f} kN")
    I = 15e3 * (2.0**2 / 4 + 8.0**2 / 12 + 4.0**2)
    print(f"  docked 15 t ship, 8 m long, 1e7 N m/rad and 1e8 N/m: bending {math.sqrt(1e7/I)/2/math.pi:.2f} Hz, "
          f"axial {math.sqrt(1e8/(15e3*350/365))/2/math.pi:.1f} Hz, turn at 68.7 kN m {math.degrees(68.7e3/1e7):.2f} deg")
    print("  stress error that changes D by 5%: " + ", ".join(f"{100*(1.05**k - 1):.2f}% at b = -{k}" for k in (0.06, 0.125, 0.247)))

    # fatigue, STR-M13: cycles from zero to the limit stress F_tu/1.4 or F_ty/1.05, and to 70% and 50% of it
    f19, f14, f75, f32 = (basquin(TESTS[k])[:2] for k in ("2219-T87", "2014-T6", "7075-T6", "321 annealed"))
    for name, Fu, Fy, (sf, bf) in (("2219-T87", 434, 352, f19), ("2195-T8", 558, 517, f19), ("2014-T6", 462, 407, f14),
                                   ("7075-T6", 530, 460, f75), ("301 full hard", 1380, 1100, (2000e6, -0.09)),
                                   ("304L", 515, 205, f32), ("Ti-6Al-4V", 896, 827, (2030e6, -0.10)),
                                   ("Inconel 718", 1241, 1034, (1640e6, -0.06)), ("Maraging 250", 1724, 1655, (2100e6, -0.07))):
        lim = min(Fu / 1.4, Fy / 1.05) * MPA
        n = [fatigue_life(u * lim, u * lim / 2, sf, bf, Fy * MPA) for u in (1.0, 0.7, 0.5)]
        print(f"  {name}: limit stress {lim/1e6:.0f} MPa, cycles at 100, 70 and 50% of it: "
              + ", ".join(f"{v:.3g}" for v in n))
    s70 = 101325 * 2.2 / 3.2e-3
    print(f"  cabin hoop stress at 3.2 mm: {s70/1e6:.0f} MPa, critical hole {2/math.pi*(28e6/s70)**2:.2f} m")

    # rupture thrust, STR-M7
    A = math.pi * 4.2**2
    print(f"  ET hydrogen tank dome area {A:.1f} m2")

    # truth multipliers, STR-M6
    print(f"  mean over A-basis with cv 3.5%: {1/(1-2.326*0.035):.3f}; mean over buckling bound with cv 15%: {1/(1-2.326*0.15):.2f}, with cv 8% {1/(1-2.326*0.08):.2f}")

    # cabins and rotating structures, STR-M14, M15
    print(f"  cabin R 2.2 m, 101.3 kPa, 2219: gauge for ultimate {2.0*101325*2.2/434e6*1e3:.2f} mm, "
          f"for yield {1.65*101325*2.2/352e6*1e3:.2f} mm")
    for name, sig, rho in (("aluminum 200 MPa", 200e6, 2700), ("steel 500 MPa", 500e6, 7850), ("carbon composite 800 MPa", 800e6, 1600)):
        print(f"  free ring at 1 g, {name}: largest radius {sig/rho/G0/1e3:.1f} km")
    Lb, bay, tube, rho, Ey = 100.0, 5.0, 1.0e-3, 1600, 100e9
    I = 4 * tube * (bay / 2) ** 2
    mpl = 4 * tube * rho * 1.6 + 200
    print(f"  100 m truss, 5 m bays, four 1000 mm2 longerons, 200 kg/m load: EI {Ey*I:.2e} N m2, "
          f"f1 {22.373/(2*math.pi*Lb**2)*math.sqrt(Ey*I/mpl):.2f} Hz")


if __name__ == "__main__":
    main()
    miss = [r for r in results if not r[5] and not r[6]]
    fit = [r for r in results if r[6]]
    print(f"\n{len(results)} comparisons: {len(results)-len(miss)-len(fit)} PASS, {len(miss)} MISS, "
          f"{len(fit)} FIT ({sum(not r[5] for r in fit)} of them outside the tolerance)")
    for r in miss:
        print(f"  MISS {r[0]} {r[1]}: {r[2]:.4g} against {r[3]:.4g}")
