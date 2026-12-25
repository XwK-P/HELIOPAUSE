"""Evidence script for docs/simulation/15-prediction-and-explanation.md.

Reproduces the worked numbers and the validation cases marked "checked" (PRE-V..).
This is evidence for the design, not game code. Nothing in the game may import it.
Standard library, numpy and scipy only. Run time is about a minute.

The test vehicle and every prior width in it are chosen by us. They are not data from a
real rocket. Published values, where a case has one, carry the source number used in the
document. Cases compared with a closed form or a converged run say so.
"""
import math
import struct
import time

import numpy as np
from scipy import stats
from scipy.stats import norm, qmc

T0 = time.time()
G0, GM_E, R_E = 9.80665, 398600.435507e9, 6378136.6
Z90 = norm.ppf(0.95)
SEEDS = 2048
results = []


def head(title):
    print(f"\n== {title}  [{time.time() - T0:.1f} s]")


def show(what, *vals):
    print(f"          {what:70s} " + "  ".join(f"{v:.5g}" if isinstance(v, (float, np.floating)) else str(v) for v in vals))


def case(ident, what, got, pub, tol, unit="", kind="rel"):
    """kind 'rel': tol is a fraction. 'abs': tol in the unit. 'range': pub is (lo, hi)."""
    if kind == "range":
        ok, e, p = pub[0] <= got <= pub[1], "", f"{pub[0]:g}..{pub[1]:g}"
        t = "inside"
    else:
        err = (got - pub) / pub if kind == "rel" else got - pub
        ok, p = abs(err) <= tol, f"{pub:.6g}"
        e = f"{100 * err:+.2g}%" if kind == "rel" else f"{err:+.2g}"
        t = f"{100 * tol:g}%" if kind == "rel" else f"{tol:g}"
    print(f"{ident:8s} {what:72s} computed {got:<11.6g} reference {p:<12s}{unit:5s} error {e:8s} tol {t:7s} {'PASS' if ok else 'MISS'}")
    results.append((ident, what, got, p, ok))
    return ok


# ==================================================================== PRE-M1
def update(m, P, H, y, R):
    """One linear normal update. m (..., n), P (..., n, n), H (..., k, n), y (..., k), R (k, k)."""
    HP = H @ P
    S = HP @ np.swapaxes(H, -1, -2) + R
    K = np.swapaxes(np.linalg.solve(S, HP), -1, -2)
    m2 = m + (K @ (y - (H @ m[..., None])[..., 0])[..., None])[..., 0]
    P2 = P - K @ HP
    return m2, 0.5 * (P2 + np.swapaxes(P2, -1, -2))


head("PRE-V1  Type, unit and stand: the update against its closed form")
# state: type offset, unit offset, stand bias (all in %), vacuum specific impulse of PRP-M18
tau, sig, beta, r = 1.0, 0.5, 0.25 * math.sqrt(2), 0.15 * math.sqrt(2)
show("widths in %, type, unit, stand bias, repeat noise", tau, sig, beta, r)


def one_unit(n):
    P = np.diag([tau**2, sig**2, beta**2]); m = np.zeros(3)
    H = np.array([[1.0, 1.0, 1.0]])
    for _ in range(n):
        m, P = update(m, P, H, np.zeros(1), np.array([[r * r]]))
    a = np.array([1.0, 1.0, 0.0])
    return math.sqrt(a @ P @ a), math.sqrt(P[0, 0] + sig**2)


for n in (1, 2, 4, 10, 100):
    closed = (1 / (tau**2 + sig**2) + 1 / (beta**2 + r**2 / n)) ** -0.5
    got, nxt = one_unit(n)
    case("PRE-V1", f"this unit's 1-sigma after {n} repeats, one stand", got, closed, 1e-6, "%")
    show("   and for the next unit of the type", nxt)
floor = (1 / (tau**2 + sig**2) + 1 / beta**2) ** -0.5
show("floor after unlimited repeats on one stand", floor)
show("four tests, four independent stands", (1 / (tau**2 + sig**2) + 4 / (beta**2 + r**2)) ** -0.5)
show("four tests wrongly treated as independent", (1 / (tau**2 + sig**2) + 4 / (beta**2 + r**2)) ** -0.5,
     "claimed, true error about", floor)
for N in (1, 4, 10, 30):
    v = beta**2 + (sig**2 + r**2) / N
    show(f"next unit after {N} different units, one test each, one stand", math.sqrt(1 / (1 / tau**2 + 1 / v) + sig**2))

head("PRE-V2  Hidden design offset as a fixed function of the design and the conditions")


def make_features(rng, nfeat, ell):
    return rng.standard_normal((nfeat, len(ell))) / np.array(ell), rng.uniform(0, 2 * math.pi, nfeat)


def offset(z, W, ph, tau_):
    return tau_ * math.sqrt(2.0 / len(ph)) * np.cos(np.atleast_2d(z) @ W.T + ph).sum(-1)


rng = np.random.default_rng(15)
ell = [1.0, 1.0]
D = [0.0, 0.5, 1.0, 2.0]
acc = np.zeros(len(D)); fourth = 0.0
NG = 20000
for _ in range(NG):
    W, ph = make_features(rng, 64, ell)
    f = offset(np.array([[d, 0.0] for d in D]), W, ph, 1.0)
    acc += f[0] * f; fourth += f[0] ** 4
acc /= NG
for d, a in zip(D, acc):
    case("PRE-V2", f"correlation of offsets at distance {d:g} correlation lengths, 64 waves", a, math.exp(-0.5 * d * d), 0.03, "", "abs")
case("PRE-V2", "kurtosis of one offset, normal is 3", fourth / NG, 3.0, 0.15, "", "abs")
W, ph = make_features(np.random.default_rng(7), 64, ell)
a, b, c = offset(np.array([[0.2, 0.1], [0.2, 0.1], [0.25, 0.1]]), W, ph, 1.0)
show("same design asked twice, then a design 0.05 lengths away", a, b, c)

head("PRE-V3  A proof test gives a one-sided fact")


def proof(m, s, L):
    a = (L - m) / s
    lam = norm.pdf(a) / norm.sf(a)
    return m + s * lam, s * math.sqrt(1 - lam * (lam - a)), a


m0, s0, L0 = 1.50, 0.10, 1.40     # limit over design load, chosen
mp, sp, a = proof(m0, s0, L0)
x = np.linspace(L0, m0 + 9 * s0, 200001); w = norm.pdf(x, m0, s0); w /= w.sum()
mn = (w * x).sum(); sn = math.sqrt((w * (x - mn) ** 2).sum())
case("PRE-V3", "mean strength after surviving 1.40, against numerical integration", mp, mn, 1e-4)
case("PRE-V3", "spread after surviving 1.40, against numerical integration", sp, sn, 1e-4)
q = m0 + s0 * norm.ppf(norm.cdf(a) + np.array([0.05, 0.95]) * norm.sf(a))
show("90% range before", m0 - Z90 * s0, m0 + Z90 * s0)
show("90% range after one proof test, and after ten identical ones", q[0], q[1], "same")

# ==================================================================== the test flight
# Vertical flight of a one-person suborbital rocket. All numbers chosen by us.
VEH = dict(F=330e3, I=250.0, Ae=0.45, dry=5200.0, prop=12000.0, A=math.pi / 4 * 1.8**2)
MK = np.array([0.0, 0.5, 0.8, 0.95, 1.1, 1.3, 2.0, 3.0, 4.0, 6.0, 12.0])
CK = np.array([0.30, 0.30, 0.33, 0.45, 0.58, 0.60, 0.48, 0.38, 0.32, 0.27, 0.25])
KNOT = np.log1p(np.array([0.4, 0.9, 1.2, 2.0, 4.0]))   # drag offset knots in ln(1+Mach)
ELL_D, TAU_D = 0.35, 0.12
NS = 60          # burn steps
NC = 30          # coast steps before the closed form
NPAR = 13
PNAME = ["thrust", "Isp", "Isp altitude part", "dry mass", "drag .4", "drag .9", "drag 1.2", "drag 2", "drag 4",
         "load", "residual", "density low", "density high"]


def _atm():
    """US Standard Atmosphere 1976 to 86 km, isothermal above. Tables every 200 m."""
    hb = [0, 11000, 20000, 32000, 47000, 51000, 71000, 84852]
    lb = [-0.0065, 0, 0.001, 0.0028, 0, -0.0028, -0.002, 0]
    T, p = [288.15], [101325.0]
    RA = 287.05287
    for i in range(7):
        dh = hb[i + 1] - hb[i]
        T.append(T[i] + lb[i] * dh)
        p.append(p[i] * (math.exp(-G0 * dh / (RA * T[i])) if lb[i] == 0 else (T[i + 1] / T[i]) ** (-G0 / (RA * lb[i]))))
    z = np.arange(0, 400001, 200.0); H = 6356766 * z / (6356766 + z)
    out = np.zeros((3, len(z)))
    for k, h in enumerate(H):
        i = max(j for j in range(8) if hb[j] <= h)
        Tk = T[i] + lb[i] * (h - hb[i])
        pk = p[i] * (math.exp(-G0 * (h - hb[i]) / (RA * T[i])) if lb[i] == 0 else (Tk / T[i]) ** (-G0 / (RA * lb[i])))
        out[:, k] = math.log(pk / (RA * Tk)), pk, math.sqrt(1.4 * RA * Tk)
    return out


ATM = _atm()
SM = np.linspace(0, math.log1p(12), 400)
CDT = np.interp(np.expm1(SM), MK, CK)
WK = np.array([np.interp(SM, KNOT, np.eye(5)[j]) for j in range(5)])   # hat functions of the drag knots


def fly(par, veh=VEH, ns=NS, nc=NC, trace=True, drag=True, fault=None):
    """par (..., NPAR) of small offsets. Fixed-step fourth-order Runge-Kutta, burn split into ns equal steps
    per run so that burnout is hit exactly. Returns burn time, traces against burn fraction, apogee, max q."""
    p = np.moveaxis(np.asarray(par, float), -1, 0)
    F = veh["F"] * (1 + p[0]); I = veh["I"] * (1 + p[1])
    md = F / (G0 * I)
    load = veh["prop"] * (1 + p[9]); burn = load * (1 - 0.004 - p[10])
    m = veh["dry"] * (1 + p[3]) + load
    m = m + 0.0 * p[2]
    tb = burn / md
    h = np.zeros_like(tb); v = np.zeros_like(tb)

    def acc(h_, v_, m_, on, frac):
        x_ = np.clip(h_, 0, 399000) / 200.0
        i = x_.astype(np.int64); f = x_ - i
        lr = ATM[0][i] * (1 - f) + ATM[0][i + 1] * f
        pa = ATM[1][i] * (1 - f) + ATM[1][i + 1] * f
        a_ = ATM[2][i] * (1 - f) + ATM[2][i + 1] * f
        wl = np.clip((20000 - h_) / 10000, 0, 1)
        rho = np.exp(lr) * (1 + p[11] * wl + p[12] * (1 - wl))
        s = np.log1p(np.abs(v_) / a_) / SM[1]
        j = np.minimum(s, 398).astype(np.int64)
        cd = CDT[j]
        for k in range(5):
            cd = cd + CDT[j] * WK[k][j] * p[4 + k]
        qd = 0.5 * rho * v_ * v_
        th = 0.0
        if on:
            th = F * (1 + p[2] * (1 - pa / 101325.0)) - pa * veh["Ae"]
            if fault is not None:
                th = th * (fault[1] if frac >= fault[0] else 1.0)
        return th / m_ - (np.sign(v_) * qd * cd * veh["A"] / m_ if drag else 0.0) - GM_E / (R_E + h_) ** 2, qd

    out = dict(tb=tb, h=[h], v=[v], a=[], q=[])
    dt = tb / ns; dm = md * dt
    for n in range(ns):
        a1, q1 = acc(h, v, m, True, n / ns)
        a2, _ = acc(h + dt / 2 * v, v + dt / 2 * a1, m - dm / 2, True, (n + .5) / ns)
        a3, _ = acc(h + dt / 2 * (v + dt / 2 * a1), v + dt / 2 * a2, m - dm / 2, True, (n + .5) / ns)
        a4, _ = acc(h + dt * (v + dt / 2 * a2), v + dt * a3, m - dm, True, (n + 1 - 1e-9) / ns)
        out["a"].append(a1); out["q"].append(q1)
        h = h + dt * v + dt * dt / 6 * (a1 + a2 + a3); v = v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4); m = m - dm
        out["h"].append(h); out["v"].append(v)
    a1, q1 = acc(h, v, m, True, 1.0)
    out["a"].append(a1); out["q"].append(q1)
    for k in "hvaq":
        out[k] = np.stack(out[k], -1)
    dt = 1.5
    for n in range(nc):
        a1, _ = acc(h, v, m, False, 1)
        a2, _ = acc(h + dt / 2 * v, v + dt / 2 * a1, m, False, 1)
        a3, _ = acc(h + dt / 2 * (v + dt / 2 * a1), v + dt / 2 * a2, m, False, 1)
        a4, _ = acc(h + dt * (v + dt / 2 * a2), v + dt * a3, m, False, 1)
        h = h + dt * v + dt * dt / 6 * (a1 + a2 + a3); v = v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4)
    rr = R_E + h
    out["apo"] = rr / np.maximum(1 - v * v * rr / (2 * GM_E), 1e-3) - R_E
    # peak dynamic pressure by a parabola through the three highest samples
    k = np.clip(np.argmax(out["q"], -1), 1, ns - 1)[..., None]
    y0, y1, y2 = (np.take_along_axis(out["q"], k + j, -1)[..., 0] for j in (-1, 0, 1))
    out["maxq"] = y1 + (y0 - y2) ** 2 / np.maximum(8 * (2 * y1 - y0 - y2), 1e-9)
    return out


head("PRE-V4  The test flight itself")
nom = fly(np.zeros(NPAR))
fine = fly(np.zeros(NPAR), ns=1200, nc=30)
show("burn time s, burnout speed m/s, burnout altitude km", float(nom["tb"]), float(nom["v"][-1]), float(nom["h"][-1]) / 1e3)
show("apogee km, max q kPa, acceleration before burnout m/s2, at liftoff", float(nom["apo"]) / 1e3, float(nom["maxq"]) / 1e3,
     float(nom["a"][-1]), float(nom["a"][0]))
case("PRE-V4", "apogee, 60 burn steps against 1,200", float(nom["apo"]), float(fine["apo"]), 1e-3, "m")
case("PRE-V4", "max q, 60 burn steps against 1,200", float(nom["maxq"]), float(fine["maxq"]), 5e-3, "Pa")
ve = VEH["I"] * G0
nv = fly(np.zeros(NPAR), veh=dict(VEH, Ae=0.0), drag=False)
mr = (VEH["dry"] + VEH["prop"]) / (VEH["dry"] + 0.004 * VEH["prop"])
gl = float(np.trapezoid(GM_E / (R_E + nv["h"]) ** 2, dx=float(nv["tb"]) / NS))
case("PRE-V4", "burnout speed without drag or outside pressure, rocket equation less gravity", float(nv["v"][-1]), ve * math.log(mr) - gl, 1e-4, "m/s")

# ---------------------------------------------------------------- beliefs about the test vehicle
# campaign state (17): type offsets thrust, Isp, altitude part, dry mass, drag x5 (0-8);
# unit A thrust, Isp, dry mass (9-11); unit B the same (12-14); stand bias thrust, flow (15-16)
SIGT = dict(F=0.02, I=0.01, alt=0.006, m=0.03)
SIGU = dict(F=0.007, I=0.005, m=0.005)
BETA, REP, SCALE = 0.0025, 0.0015, 0.001
SIGN = np.array([0.003, 0.0015, 0.015, 0.04])          # per flight: load, residual, density low, density high
P0 = np.zeros((17, 17))
np.fill_diagonal(P0, [SIGT["F"]**2, SIGT["I"]**2, SIGT["alt"]**2, SIGT["m"]**2] + [0] * 5 +
                 [SIGU["F"]**2, SIGU["I"]**2, SIGU["m"]**2] * 2 + [BETA**2] * 2)
P0[4:9, 4:9] = TAU_D**2 * np.exp(-0.5 * ((KNOT[:, None] - KNOT[None, :]) / ELL_D) ** 2) + 1e-8 * np.eye(5)
EXT = np.zeros((21, 21)); EXT[:17, :17] = P0; EXT[17:, 17:] = np.diag(SIGN**2)


def to_flight(unit):
    """Matrix from the campaign state plus per-flight draws (21) to the 13 flight offsets."""
    M = np.zeros((NPAR, 21)); u = 9 if unit == "A" else 12
    M[0, 0] = M[0, u] = M[1, 1] = M[1, u + 1] = M[2, 2] = M[3, 3] = M[3, u + 2] = 1
    M[4:9, 4:9] = np.eye(5); M[9:13, 17:21] = np.eye(4)
    return M


MA, MB = to_flight("A"), to_flight("B")
PF = MB @ EXT @ MB.T                                    # covariance of flight offsets before any test

head("PRE-V5  How many rehearsal runs, and how to choose them")


def points(P, m, kind, n=64, seed=0):
    L = np.linalg.cholesky(P + 1e-14 * np.eye(P.shape[-1]))
    d = P.shape[-1]
    if kind == "cubature":
        U = math.sqrt(d) * np.concatenate([np.eye(d), -np.eye(d)])
    elif kind == "sobol":
        U = norm.ppf(np.clip(qmc.Sobol(d, scramble=True, seed=seed).random(n), 1e-9, 1 - 1e-9))
    else:
        U = np.random.default_rng(seed).standard_normal((n, d))
    return m[..., None, :] + np.einsum("...ij,kj->...ki", L, U)


CH = ("apo", "maxq", "vb", "hb")


def feats(o):
    return np.stack([o["apo"], o["maxq"], o["v"][..., -1], o["h"][..., -1]], -1)


ref = feats(fly(points(PF, np.zeros(NPAR), "sobol", 65536)))
rm, rs = ref.mean(0), ref.std(0)
q05, q95 = np.quantile(ref, [0.05, 0.95], axis=0)
show("reference (65,536 runs): apogee mean km, sigma km, 5% and 95% km", rm[0] / 1e3, rs[0] / 1e3, q05[0] / 1e3, q95[0] / 1e3)
show("   half width of normal band over quantile band, 4 channels", *(Z90 * 2 * rs / (q95 - q05)))
print("          method and runs: rms error of band half width, of band center (in half widths), over 4 channels and 40 repeats")
half = (q95 - q05) / 2; cen = (q95 + q05) / 2
TAB = {}
for kind, n in (("random", 32), ("random", 64), ("random", 128), ("random", 256), ("sobol", 32), ("sobol", 64), ("sobol", 128),
                ("sobol", 256), ("cubature", 26)):
    ew, ec, eq = [], [], []
    for s in range(1 if kind == "cubature" else 40):
        fx = feats(fly(points(PF, np.zeros(NPAR), kind, n, 100 + s)))
        w_ = Z90 * fx.std(0, ddof=0 if kind == "cubature" else 1)
        ew.append((w_ / half - 1)); ec.append((fx.mean(0) - cen) / half)
        if kind != "cubature":
            qq = np.quantile(fx, [0.05, 0.95], axis=0); eq.append((qq[1] - qq[0]) / 2 / half - 1)
    rms = lambda e: float(np.sqrt(np.mean(np.square(e))))
    TAB[kind, n] = rms(ew)
    show(f"{kind} {n}", f"width {100*rms(ew):.1f}%", f"center {100*rms(ec):.1f}%", f"width from quantiles {100*rms(eq):.1f}%" if eq else "")
case("PRE-V5", "width error of 64 plain random runs, theory 1/sqrt(2N)", TAB["random", 64], 1 / math.sqrt(128), 0.15)
case("PRE-V5", "width error of 26 cubature runs, limit 3%", TAB["cubature", 26], (0, 0.03), 0, "", "range")
case("PRE-V5", "width error of 128 Sobol runs, limit 5%", TAB["sobol", 128], (0, 0.05), 0, "", "range")


def jac(m, sd, outf):
    """Central differences, one standard deviation each way: 2n runs."""
    n = m.shape[-1]
    X = m[..., None, :] + np.concatenate([np.diag(sd), -np.diag(sd)])
    y = outf(fly(X))
    return np.swapaxes((y[..., :n, :] - y[..., n:, :]) / (2 * sd[:, None]), -1, -2)


head("PRE-V6  Lining up by event instead of by the clock")
X = points(PF, np.zeros(NPAR), "sobol", 512)
o = fly(X)
tb = o["tb"]; frac = np.linspace(0, 1, NS + 1)
aligned = o["a"]
wa = np.quantile(aligned, .95, 0) - np.quantile(aligned, .05, 0)
tg = np.linspace(0, tb.max() + 3, 400)
clock = np.stack([np.where(tg <= t, np.interp(tg, frac * t, a_), -GM_E / (R_E + h_) ** 2) for t, a_, h_ in zip(tb, o["a"], o["h"][:, -1])])
wc = np.quantile(clock, .95, 0) - np.quantile(clock, .05, 0)
show("burnout time, 5% and 95%, s", *np.quantile(tb, [.05, .95]))
show("widest 90% band on acceleration, by the clock, m/s2", float(wc.max()))
show("widest 90% band on acceleration, by event, m/s2", float(wa.max()))
show("width at half burn, clock and event", float(np.interp(tb.mean() / 2, tg, wc)), float(wa[NS // 2]))

head("PRE-V7  Instant feedback from sensitivities")
sdF = np.sqrt(np.diag(PF))
J = jac(np.zeros(NPAR), sdF, feats)
lin = Z90 * np.sqrt(np.einsum("ij,jk,ik->i", J, PF, J))
show("linear band half width over reference, apogee, max q, speed, altitude", *(lin / half))
sv = {}
sv["thrust"] = J[0, 0]**2 * PF[0, 0]; sv["Isp"] = J[0, 1]**2 * PF[1, 1]; sv["Isp altitude part"] = J[0, 2]**2 * PF[2, 2]
sv["dry mass"] = J[0, 3]**2 * PF[3, 3]; sv["drag"] = J[0, 4:9] @ PF[4:9, 4:9] @ J[0, 4:9]
sv["load and residual"] = J[0, 9]**2 * PF[9, 9] + J[0, 10]**2 * PF[10, 10]; sv["density"] = J[0, 11]**2 * PF[11, 11] + J[0, 12]**2 * PF[12, 12]
tot = sum(sv.values())
show("share of apogee variance: " + ", ".join(f"{k} {100*v/tot:.0f}%" for k, v in sv.items()))
show("change in apogee, km, per +1%: thrust, Isp, dry mass, all drag, load", *(J[0, [0, 1, 3]] / 1e5), float(J[0, 4:9].sum() / 1e5), float(J[0, 9] / 1e5))
base = feats(fly(np.zeros(NPAR)))


def edit(dp, dd):
    ve2 = dict(VEH, prop=VEH["prop"] * (1 + dp), dry=VEH["dry"] * (1 + dd))
    return feats(fly(np.zeros(NPAR), veh=ve2))


e = 0.02
Jp = (edit(e, 0) - edit(-e, 0)) / (2 * e); Jd = (edit(0, e) - edit(0, -e)) / (2 * e)
for s in (0.02, 0.05, 0.10, 0.20):
    ex = edit(s, s / 2); li = base + Jp * s + Jd * s / 2
    show(f"edit: propellant +{100*s:.0f}%, dry mass +{50*s:.0f}%: apogee exact, linear km; error in band half widths",
         float(ex[0] / 1e3), float(li[0] / 1e3), float(abs(li[0] - ex[0]) / half[0]))
ex, li = edit(0.05, 0.025), base + Jp * 0.05 + Jd * 0.025
case("PRE-V7", "linear center after a 5% edit, error in half widths, limit 0.2", float(abs(li[0] - ex[0]) / half[0]), (0, 0.2), 0, "", "range")
case("PRE-V7", "linear apogee band half width against 65,536 runs", float(lin[0]), float(half[0]), 0.03, "m")

# ==================================================================== calibration
head(f"PRE-V8  Does the 90% band hold the truth 90% of the time? {SEEDS} hidden truths per row")
NB, NCO = 32, 10                                       # same steps for truth and prediction
KP = np.arange(4, NB + 1, 4)                           # burn fractions 1/8 to 1
SV, SH, STB, SAP = 0.5, 20.0, 0.05, 100.0              # tracking errors: m/s, m, s, m (chosen)


def fast(x):
    return fly(x, ns=NB, nc=NCO)


def observe(o):
    """What radar and telemetry give after a flight, each divided by its error."""
    return np.concatenate([o["v"][..., KP] / SV, o["h"][..., KP] / SH, o["tb"][..., None] / STB, o["apo"][..., None] / SAP], -1)


def channels(o):
    """Everything predicted: v, h, acceleration, q at 8 burn fractions, then apogee, max q, burn time."""
    return np.concatenate([o["v"][..., KP], o["h"][..., KP], o["a"][..., KP], o["q"][..., KP],
                           o["apo"][..., None], o["maxq"][..., None], o["tb"][..., None]], -1)


rng = np.random.default_rng(1951)
TS = rng.standard_normal((SEEDS, 17)) @ np.linalg.cholesky(P0).T            # hidden truths, one campaign per row
NA = rng.standard_normal((SEEDS, 4)) * SIGN; NBf = rng.standard_normal((SEEDS, 4)) * SIGN
XA = np.concatenate([TS, NA], 1) @ MA.T; XB = np.concatenate([TS, NBf], 1) @ MB.T
YA = observe(fast(XA)); YA = YA + rng.standard_normal(YA.shape)
truthB = channels(fast(XB))


def static_fire(m, P, unit, n, assume_independent=False):
    """n repeats on one stand, thrust and flow, each repeat with its own noise and all with one bias."""
    u = 9 if unit == "A" else 12
    f, i = TS[:, 0] + TS[:, u], TS[:, 1] + TS[:, u + 1]
    noise = rng.standard_normal((SEEDS, 2)) * REP / math.sqrt(n)
    y = np.stack([f + TS[:, 15], (1 + f) / (1 + i) - 1 + TS[:, 16]], -1) + noise
    H = np.zeros((2, 17)); H[0, [0, u]] = 1; H[1, [0, u]] = 1; H[1, [1, u + 1]] = -1
    if assume_independent:
        return update(m, P, H, y, np.eye(2) * (BETA**2 + REP**2) / n)
    H[0, 15] = H[1, 16] = 1
    return update(m, P, H, y, np.eye(2) * REP**2 / n)


def weigh(m, P, unit):
    u = 11 if unit == "A" else 14
    H = np.zeros((1, 17)); H[0, [3, u]] = 1
    return update(m, P, H, (TS[:, 3] + TS[:, u] + SCALE * rng.standard_normal(SEEDS))[:, None], np.array([[SCALE**2]]))


def flight_A(m, P, passes=3):
    """Iterated linear update from one complete flight: 26 runs per pass for sensitivities, plus one."""
    me = np.concatenate([m, np.zeros((SEEDS, 4))], 1)
    Pe = np.zeros((SEEDS, 21, 21)); Pe[:, :17, :17] = P; Pe[:, 17:, 17:] = np.diag(SIGN**2)
    x_ = me.copy(); sd = np.sqrt(np.diag(PF)) * 0.5
    X0 = np.concatenate([np.diag(sd), -np.diag(sd)])
    for _ in range(passes):
        f = x_ @ MA.T
        y = observe(fast(f[:, None, :] + X0)); h0 = observe(fast(f))
        Jf = np.swapaxes((y[:, :NPAR] - y[:, NPAR:]) / (2 * sd[:, None]), 1, 2)
        H = Jf @ MA
        HP = H @ Pe; S = HP @ np.swapaxes(H, 1, 2) + np.eye(H.shape[1])
        K = np.swapaxes(np.linalg.solve(S, HP), 1, 2)
        x_ = me + (K @ (YA - h0 - (H @ (me - x_)[..., None])[..., 0])[..., None])[..., 0]
    P2 = Pe - K @ HP
    return x_[:, :17], 0.5 * (P2 + np.swapaxes(P2, 1, 2))[:, :17, :17]


def predict(m, P):
    """Band for the flight of unit B: 26 cubature runs per hidden truth."""
    me = np.concatenate([m, np.zeros((SEEDS, 4))], 1) @ MB.T
    Pe = np.zeros((SEEDS, 21, 21)); Pe[:, :17, :17] = P; Pe[:, 17:, 17:] = np.diag(SIGN**2)
    Y = channels(fast(points(MB @ Pe @ MB.T, me, "cubature")))
    c_ = Y.mean(1); dY = (Y - c_[:, None]) / math.sqrt(Y.shape[1])
    return c_, dY


def score(c_, dY, truth=None):
    truth = truthB if truth is None else truth
    s_ = np.sqrt((dY**2).sum(1)); z = (truth - c_) / s_
    return s_, z


def joint_factor(dY):
    """Multiple of sigma that holds the whole set of channels 90% of the time, from the runs' own covariance."""
    A = dY[0] / np.sqrt((dY[0] ** 2).sum(0))
    g = np.random.default_rng(3).standard_normal((20000, A.shape[0])) @ A
    return float(np.quantile(np.abs(g).max(1), 0.90)), g


m0_, P0_ = np.zeros((SEEDS, 17)), np.broadcast_to(P0, (SEEDS, 17, 17)).copy()
prog = {}
prog["no test"] = (m0_, P0_)
prog["1 static fire of B"] = static_fire(m0_, P0_, "B", 1)
prog["10 static fires of B, same stand"] = static_fire(m0_, P0_, "B", 10)
prog["1 static fire, B weighed"] = weigh(*prog["1 static fire of B"], "B")
prog["10 static fires, B weighed"] = weigh(*prog["10 static fires of B, same stand"], "B")
fa = flight_A(*weigh(*static_fire(m0_, P0_, "A", 1), "A"))
prog["A fired, weighed, flown; B fired, weighed"] = weigh(*static_fire(*fa, "B", 1), "B")
prog["same 10 fires, B weighed, repeats taken as independent"] = weigh(*static_fire(m0_, P0_, "B", 10, True), "B")
IAP, IMQ, ITB = 32, 33, 34
print("          programme                                                 90% band half width: apogee km, max q kPa, burnout m/s | coverage: apogee, max q, all 35 channels | whole-trace")
W0 = None; keep = {}
for name, (m, P) in prog.items():
    c_, dY = predict(m, P)
    s_, z = score(c_, dY)
    cov = (np.abs(z) <= Z90).mean(0); w = Z90 * s_.mean(0)
    jf, _ = joint_factor(dY)
    whole90 = (np.abs(z).max(1) <= Z90).mean(); wholec = (np.abs(z).max(1) <= jf).mean()
    keep[name] = dict(c=c_, dY=dY, z=z, w=w, cov=cov, jf=jf, wp=whole90, wj=wholec)
    print(f"          {name:56s} {w[IAP]/1e3:6.2f} {w[IMQ]/1e3:6.2f} {w[7]:6.1f} | {100*cov[IAP]:5.1f}% {100*cov[IMQ]:5.1f}% {100*cov.mean():5.1f}% | {100*wholec:5.1f}% at {jf:.2f} sigma")
se = math.sqrt(0.09 / SEEDS)
show("sampling error of a coverage figure, 1 sigma, in points", 100 * se)
for name in list(prog)[:6]:
    case("PRE-V8", f"apogee coverage, {name}", keep[name]["cov"][IAP], 0.90, 0.02, "", "abs")
    case("PRE-V8", f"mean coverage of 35 channels, {name}", keep[name]["cov"].mean(), 0.90, 0.02, "", "abs")
nm = "same 10 fires, B weighed, repeats taken as independent"
case("PRE-V8", "NEGATIVE CONTROL burnout-speed coverage, repeats taken as independent, must be below 0.87", keep[nm]["cov"][7], (0, 0.87), 0, "", "range")
show("   coverage in that row: lowest channel, burn time, acceleration at burnout, speed at burnout",
     *(f"{100*c:.1f}%" for c in (keep[nm]["cov"].min(), keep[nm]["cov"][ITB], keep[nm]["cov"][23], keep[nm]["cov"][7])))
Pq = np.zeros((21, 21)); Pq[:17, :17] = prog["10 static fires, B weighed"][1][0]; Pq[17:, 17:] = np.diag(SIGN**2)
Cq = MB @ Pq @ MB.T; jv = jac(np.zeros(NPAR), np.sqrt(np.diag(PF)), feats)[2]
show("   burnout speed variance from drag and the altitude part, which a static fire can't see", f"{100*(jv[4:9]@Cq[4:9,4:9]@jv[4:9] + jv[2]**2*Cq[2,2])/(jv@Cq@jv):.0f}%")
mt, Pt = static_fire(m0_, P0_, "B", 10, True)
claim = math.sqrt(Pt[0, 1, 1] + Pt[0, 13, 13] + 2 * Pt[0, 1, 13])
H2 = np.zeros((2, 17)); H2[0, [0, 12]] = 1; H2[1, [0, 12]] = 1; H2[1, [1, 13]] = -1
Kt = Pt[0] @ H2.T / ((BETA**2 + REP**2) / 10)
ai = np.zeros(17); ai[[1, 13]] = 1
real = math.sqrt(ai @ (np.eye(17) - Kt @ H2) @ P0 @ (np.eye(17) - Kt @ H2).T @ ai + ai @ Kt @ Kt.T @ ai * (BETA**2 + REP**2 / 10))
exp_ = 2 * norm.cdf(Z90 * claim / real) - 1
gotc = (np.abs(mt[:, 1] + mt[:, 13] - TS[:, 1] - TS[:, 13]) <= Z90 * claim).mean()
show("   engine B specific impulse, repeats taken as independent: claimed and real 1-sigma, %", 100 * claim, 100 * real)
case("PRE-V8", "   coverage of its 90% range, against the closed form", gotc, exp_, 0.03, "", "abs")
u = norm.cdf(keep["A fired, weighed, flown; B fired, weighed"]["z"][:, IAP])
ch = stats.chisquare(np.histogram(u, 10, (0, 1))[0])
case("PRE-V8", "apogee rank histogram, 10 bins, chi-square p-value above 0.01, best-tested row", float(ch.pvalue), (0.01, 1), 0, "", "range")
a1, a10 = keep["1 static fire, B weighed"]["w"][IAP], keep["10 static fires, B weighed"]["w"][IAP]
af = keep["A fired, weighed, flown; B fired, weighed"]["w"][IAP]
show("apogee band: nine more identical fires remove", f"{100*(1-a10/a1):.1f}%", "one flight of a sister unit removes", f"{100*(1-af/a1):.1f}%")

head("PRE-V9  Staying inside a moment-by-moment band is not the same as staying inside all of it")
for name in ("1 static fire, B weighed", "A fired, weighed, flown; B fired, weighed"):
    k = keep[name]
    show(f"{name}: flights wholly inside the 1.645-sigma band", f"{100*k['wp']:.1f}%")
    case("PRE-V9", f"flights wholly inside the widened band ({k['jf']:.2f} sigma)", k["wj"], 0.90, 0.02, "", "abs")
    j99 = float(np.quantile(np.abs(joint_factor(k["dY"])[1]).max(1), 0.99))
    case("PRE-V9", f"flights wholly inside the 99% version ({j99:.2f} sigma)", (np.abs(k["z"]).max(1) <= j99).mean(), 0.99, 0.01, "", "abs")

head("PRE-V10  Narrowing the band in flight, with no new runs")


def condition(k, upto):
    """Condition the remaining channels on speed and altitude at the burn fractions already passed."""
    idx = np.concatenate([np.arange(upto), 8 + np.arange(upto)])
    sc = np.concatenate([np.full(upto, SV), np.full(upto, SH)])
    A = k["dY"][:, :, idx] / sc; B = k["dY"]
    S = np.swapaxes(A, 1, 2) @ A + np.eye(len(idx))
    C = np.swapaxes(A, 1, 2) @ B
    K = np.swapaxes(np.linalg.solve(S, C), 1, 2)
    y = truthB[:, idx] / sc + np.random.default_rng(upto).standard_normal((SEEDS, len(idx)))
    c2 = k["c"] + (K @ (y - k["c"][:, idx] / sc)[..., None])[..., 0]
    v2 = (B**2).sum(1) - np.einsum("sij,sji->si", K, C)
    return c2, np.sqrt(np.maximum(v2, 0))


k = keep["1 static fire, B weighed"]
show("before launch: apogee half width km", k["w"][IAP] / 1e3)
for upto, lab in ((2, "1/4 burn"), (4, "1/2 burn"), (6, "3/4 burn"), (8, "burnout")):
    c2, s2 = condition(k, upto)
    cv = (np.abs(truthB[:, IAP] - c2[:, IAP]) <= Z90 * s2[:, IAP]).mean()
    show(f"at {lab}: apogee half width km, coverage", Z90 * s2[:, IAP].mean() / 1e3, f"{100*cv:.1f}%")
    if upto in (4, 8):
        case("PRE-V10", f"apogee coverage after updating at {lab}", cv, 0.90, 0.025, "", "abs")
    if upto >= 6:
        show("   with the spread widened by 5%", f"{100*(np.abs(truthB[:, IAP] - c2[:, IAP]) <= 1.05 * Z90 * s2[:, IAP]).mean():.1f}%")

def one_at_a_time(c, D, y, idx, sc):
    """The same update taken one measurement at a time on the stored runs D (runs x channels)."""
    c, D = c.copy(), D.copy()
    for yy, i, sg in zip(y, idx, sc):
        a_ = D[:, i] / sg; q_ = 1 + a_ @ a_
        g_ = a_ @ D
        c += g_ * (yy - c[i]) / sg / q_
        D -= np.outer(a_, g_) * (1 - 1 / math.sqrt(q_)) / (a_ @ a_)
    return c, D


idx = np.concatenate([np.arange(4), 8 + np.arange(4)]); sc = np.concatenate([np.full(4, SV), np.full(4, SH)])
yy = truthB[0, idx] + np.random.default_rng(4).standard_normal((SEEDS, 8))[0] * sc
c1, D1 = one_at_a_time(k["c"][0], k["dY"][0], yy, idx, sc)
c2, s2 = condition(k, 4)
case("PRE-V10", "one measurement at a time against all at once, apogee center", c1[IAP], c2[0, IAP], 1e-9, "m")
case("PRE-V10", "one measurement at a time against all at once, apogee sigma", math.sqrt((D1[:, IAP] ** 2).sum()), s2[0, IAP], 1e-6, "m")

head("PRE-V11  How soon does the trace leave the band after a hidden thrust loss?")
Pb = weigh(*static_fire(m0_, P0_, "B", 1), "B")[1][0]
Pe = np.zeros((21, 21)); Pe[:17, :17] = Pb; Pe[17:, 17:] = np.diag(SIGN**2)
Pf = MB @ Pe @ MB.T
fr = np.linspace(0, 1, 481)
o = fly(points(Pf, np.zeros(NPAR), "cubature"), ns=480)
tn = float(fly(np.zeros(NPAR), ns=480)["tb"])
for loss in (0.20, 0.10, 0.05, 0.02):
    g = fly(np.zeros(NPAR), ns=480, fault=(0.5, 1 - loss))
    out_ = []
    for key in ("a", "v"):
        Y = o[key]; c_ = Y.mean(0); s_ = Y.std(0)
        bad = np.where((np.abs(g[key] - c_) > 3.0 * s_ + (0.02 if key == "a" else 0.5)) & (fr > 0.5))[0]
        out_.append(f"{(fr[bad[0]] - 0.5) * tn:.1f} s" if len(bad) else "never")
    show(f"thrust -{100*loss:.0f}% at half burn: acceleration leaves after, speed leaves after", *out_)

# ==================================================================== PRE-M9 demonstrated range
head("PRE-V12  Range of demonstrated conditions")
LAM = 0.05


def novelty(z, Z):
    """Share of the condition-dependent uncertainty that the demonstrated flights Z leave at z."""
    Z = np.atleast_2d(Z).astype(float); z = np.atleast_2d(z).astype(float)
    k_ = lambda a, b: np.exp(-0.5 * ((a[:, None] - b[None]) ** 2).sum(-1))
    Kz = k_(z, Z)
    return np.clip(1 - np.einsum("ij,ji->i", Kz, np.linalg.solve(k_(Z, Z) + LAM * np.eye(len(Z)), Kz.T)), 0, 1)


def edge(Z, U=0.25):
    g = np.linspace(max(np.atleast_1d(Z)), max(np.atleast_1d(Z)) + 4, 40001)[:, None]
    return float(g[np.argmax(novelty(g, np.reshape(Z, (-1, 1))) > U), 0])


show("edge of the range for limit 0.25: 1 flight at 0, 10 flights at 0, in correlation lengths", edge([0.0]), edge([0.0] * 10))
case("PRE-V12", "edge after one flight, closed form sqrt(-ln(0.75*1.05))", edge([0.0]), math.sqrt(-math.log(0.75 * 1.05)), 1e-3)
show("flights at 0 and 1: edge", edge([0.0, 1.0]))
show("flights at 0, 1 and 2: edge", edge([0.0, 1.0, 2.0]))
for gap in (1.0, 1.5, 2.0, 2.25, 2.5):
    show(f"two flights {gap} apart: novelty halfway", float(novelty([[gap / 2]], [[0.0], [gap]])[0]))
gg = np.linspace(1, 3, 2001); nn = np.array([novelty([[g_ / 2]], [[0.0], [g_]])[0] for g_ in gg])
show("two flights join into one range up to a spacing of, lengths", float(gg[np.argmax(nn > 0.25)]))
show("novelty at 0.5, 1, 2, 3 lengths beyond one flight", *novelty([[.5], [1.], [2.], [3.]], [[0.0]]))
show("one flight, five axes each 0.25 lengths off", float(novelty([[.25] * 5], [[0.0] * 5])[0]))

# ==================================================================== PRE-M10 event log
head("PRE-V13  Event record and storage")
REC, LNK = "<qIIIHHddfIBBBBqI", "<IIBBH"
show("event record bytes, link bytes", struct.calcsize(REC), struct.calcsize(LNK))
case("PRE-V13", "event record size", struct.calcsize(REC), 64, 0, "B", "abs")


def thin(t, y, tol):
    """Keep the fewest samples (greedy) so that straight lines stay within tol of every sample."""
    n, i, kept = len(y), 0, 1
    while i < n - 1:
        lo, hi, j, last = -np.inf, np.inf, i + 1, i + 1
        while j < n:
            dt = t[j] - t[i]; sl = (y[j] - y[i]) / dt
            if lo <= sl <= hi:
                last = j
            lo, hi = max(lo, (y[j] - tol - y[i]) / dt), min(hi, (y[j] + tol - y[i]) / dt)
            if lo > hi:
                break
            j += 1
        i = last; kept += 1
    return kept


g = fly(np.zeros(NPAR), ns=888); t = np.linspace(0, float(g["tb"]), 889)
for key in ("h", "v", "a", "q"):
    show(f"trace '{key}' at 10 Hz: samples, samples kept for 0.1% of full scale", 889, thin(t, g[key], 1e-3 * np.abs(g[key]).max()))
for lab, dur, nch, nev in (("suborbital, 15 min, 150 channels", 900, 150, 600), ("ascent to orbit, 10 min, 400 channels", 600, 400, 2000),
                           ("lunar mission, 8 days, 600 channels", 8 * 86400, 600, 20000)):
    raw = dur * 10 * nch * 4
    show(f"{lab}: raw 10 Hz MB, events plus 1.5 links each MB", raw / 1e6, nev * (64 + 1.5 * 12) / 1e6)

# ==================================================================== PRE-M11 cause walk
head("PRE-V14  Walking back from a failure")


def walk(log, end, carried, smin=0.10):
    """log: id -> (time, text, [(parent, kind, share)], evidence set). Returns revealed ids in order found,
    links, gaps (child of a hidden parent) and origins. Work is one visit per event and link."""
    seen, order, links, gaps, origins, work = {end}, [], [], [], [], 0
    todo = [end]
    while todo:
        todo.sort(key=lambda e: (log[e][0], e)); e = todo.pop()
        order.append(e); hidden = 0; live = 0
        for par, kind, share in log[e][2]:
            work += 1
            if share < smin:
                continue
            live += 1
            if log[par][3] & carried:
                links.append((e, par, kind, share))
                if par not in seen:
                    seen.add(par); todo.append(par)
            else:
                hidden += 1
        if hidden:
            gaps.append((e, hidden))
        if not live:
            origins.append(e)
    return order, links, gaps, origins, work


def necessity(fail, causes):
    """fail(set of causes present) -> bool. Returns singles that prevent it alone and pairs needed otherwise."""
    allc = frozenset(causes)
    single = [c for c in causes if not fail(allc - {c})]
    rest = [c for c in causes if c not in single]
    pairs = [(a_, b_) for i, a_ in enumerate(rest) for b_ in rest[i + 1:] if not fail(allc - {a_, b_})]
    return single, pairs


# random logs against brute force
rng = np.random.default_rng(14); bad = 0; most = 0
for trial in range(2000):
    n = 60
    log = {}
    for e in range(n):
        ps = [] if e < 5 else [(int(q_), "caused", float(rng.uniform(0, 1))) for q_ in rng.choice(e, size=min(e, int(rng.integers(0, 4))), replace=False)]
        log[e] = (float(e), "", ps, {"s"} if rng.uniform() < 0.7 else {"x"})
    order, links, gaps, orig, work = walk(log, n - 1, {"s"})
    A = np.zeros((n, n), bool)
    for e in range(n):
        for q_, _, sh in log[e][2]:
            if sh >= 0.10 and "s" in log[q_][3]:
                A[e, q_] = True
    reach = np.zeros(n, bool); reach[n - 1] = True
    for _ in range(n):
        reach = reach | (reach @ A)
    hid = sum(1 for e in np.where(reach)[0] for q_, _, sh in log[e][2] if sh >= 0.10 and "s" not in log[q_][3])
    bad += set(np.where(reach)[0]) != set(order) or hid != sum(g_ for _, g_ in gaps)
    most = max(most, work - sum(len(v_[2]) for v_ in log.values()))
case("PRE-V14", "random logs of 60 events where the walk differs from brute force, of 2,000", bad, 0, 0, "", "abs")
case("PRE-V14", "visits beyond one per link, worst log", max(most, 0), 0, 0, "", "abs")
for lab, f_, cs, want in (
        ("A and B", lambda s_: {"A", "B"} <= s_, "AB", (["A", "B"], [])),
        ("A or B", lambda s_: bool({"A", "B"} & s_), "AB", ([], [("A", "B")])),
        ("(A and B) or C", lambda s_: {"A", "B"} <= s_ or "C" in s_, "ABC", ([], [("A", "C"), ("B", "C")])),
        ("A and (B or C)", lambda s_: "A" in s_ and bool({"B", "C"} & s_), "ABC", (["A"], [("B", "C")]))):
    r_ = necessity(f_, list(cs))
    case("PRE-V14", f"necessity test on '{lab}': found {r_}", int(r_ == want), 1, 0, "", "abs")


def shapley(fun, ref_, act):
    """Split fun(act) - fun(ref) over the inputs, average over all orders. 2^n evaluations."""
    n = len(ref_); val = {}
    for mask in range(1 << n):
        val[mask] = fun([act[i] if mask >> i & 1 else ref_[i] for i in range(n)])
    out_ = []
    for i in range(n):
        t_ = 0.0
        for mask in range(1 << n):
            if not mask >> i & 1:
                k_ = bin(mask).count("1")
                t_ += math.factorial(k_) * math.factorial(n - k_ - 1) / math.factorial(n) * (val[mask | 1 << i] - val[mask])
        out_.append(t_)
    return out_


# engine damage, PRP-M11: time, pressure ratio, turbine temperature excess, hidden limit
lnM = lambda q_: math.log(q_[0] / 2000 * q_[1] ** 8 * math.exp(q_[2] / 25) / q_[3])
sh = shapley(lnM, [1500, 1.00, 0.0, 1.0], [1500, 1.03, 15.0, 0.80])
show("damage over limit: planned, actual", math.exp(lnM([1500, 1.0, 0.0, 1.0])), math.exp(lnM([1500, 1.03, 15.0, 0.80])))
show("shares: burn time, pressure, turbine temperature, weaker unit", *(f"{100*x_/sum(sh):.0f}%" for x_ in sh))
case("PRE-V14", "shares add up to the whole change", sum(sh), lnM([1500, 1.03, 15.0, 0.80]) - lnM([1500, 1.0, 0.0, 1.0]), 1e-9, "", "abs")

# -------------------------------------------------------------------- fixtures from public reports
# time, text, [(parent, kind, share)], evidence that would show it. Sources are in the document.
head("PRE-V15  Three accidents as fixtures")
A13 = {
    "spec":   (-9.0, "switch voltage requirement raised from 28 to 65 V, switches not changed", [], {"paper"}),
    "drop":   (-8.0, "tank shelf dropped about 5 cm at the factory", [], {"paper"}),
    "fill":   (-7.0, "fill tube parts loose, tank will not empty normally", [("drop", "enabled", .5)], {"replica"}),
    "boil":   (-6.0, "heaters run for about 8 h to boil the oxygen off", [("fill", "caused", 1.)], {"paper"}),
    "weld":   (-5.0, "thermostat switches weld shut at 65 V", [("spec", "enabled", .5), ("boil", "caused", .5)], {"replica"}),
    "hot":    (-4.0, "heater tube reaches about 1,000 F", [("weld", "enabled", .5), ("boil", "caused", .5)], {"replica", "wide-range temperature"}),
    "insul":  (-3.0, "fan wire insulation damaged", [("hot", "caused", 1.)], {"replica"}),
    "fans":   (0.0, "fans switched on", [], {"voice", "current"}),
    "short":  (3.0, "short circuit in the fan wiring", [("insul", "enabled", .5), ("fans", "caused", .5)], {"current"}),
    "fire":   (16.0, "insulation burns in oxygen, pressure rises", [("short", "caused", 1.)], {"tank pressure"}),
    "end":    (93.0, "oxygen tank 2 fails", [("fire", "caused", 1.)], {"tank pressure", "always"}),
}
CRS7 = {
    "choice": (-3.0, "industrial-grade rod end used without the margin its maker advised", [], {"paper"}),
    "defect": (-2.0, "this rod end weaker than its rating", [], {"batch test"}),
    "accel":  (139.0, "acceleration of about 3.2 g loads the strut", [], {"accelerometer"}),
    "strut":  (139.1, "strut breaks below its rating", [("choice", "enabled", .4), ("defect", "enabled", .4), ("accel", "caused", .2)], {"acoustic", "replica"}),
    "bottle": (139.2, "helium bottle breaks free and releases gas", [("strut", "caused", 1.)], {"helium pressure"}),
    "press":  (139.6, "second-stage oxygen tank overpressure", [("bottle", "caused", 1.)], {"tank pressure"}),
    "end":    (140.0, "second-stage oxygen tank bursts", [("press", "caused", 1.)], {"always"}),
}
A501 = {
    "reuse":  (-9.0, "alignment software kept from Ariane 4 with no need for it after liftoff", [], {"paper"}),
    "unprot": (-8.0, "conversion of horizontal bias left unprotected", [], {"paper"}),
    "notest": (-7.0, "no test with the Ariane 5 trajectory", [], {"paper"}),
    "traj":   (30.0, "horizontal speed higher than on Ariane 4", [], {"guidance data"}),
    "sri1":   (36.63, "backup inertial unit stops on the overflow", [("reuse", "enabled", .25), ("unprot", "enabled", .25), ("traj", "caused", .25), ("notest", "enabled", .25)], {"guidance data"}),
    "sri2":   (36.70, "active inertial unit stops on the same overflow", [("reuse", "enabled", .25), ("unprot", "enabled", .25), ("traj", "caused", .25), ("notest", "enabled", .25)], {"guidance data"}),
    "diag":   (36.8, "computer reads a diagnostic pattern as flight data", [("sri2", "caused", .5), ("sri1", "enabled", .5)], {"guidance data"}),
    "nozzle": (37.0, "nozzles swing to full deflection", [("diag", "caused", 1.)], {"actuator position"}),
    "aoa":    (38.5, "angle of attack passes 20 degrees", [("nozzle", "caused", 1.)], {"guidance data", "attitude"}),
    "end":    (39.0, "boosters separate and the vehicle destroys itself", [("aoa", "caused", 1.)], {"always"}),
}
SETS = [
    ("Apollo 13", A13, [({"always"}, "no telemetry, no records"), ({"always", "tank pressure", "current", "voice"}, "flight data only"),
                        ({"always", "tank pressure", "current", "voice", "paper"}, "plus ground records"),
                        ({"always", "tank pressure", "current", "voice", "paper", "replica"}, "plus replica tests")]),
    ("CRS-7", CRS7, [({"always", "tank pressure"}, "tank pressure only"),
                     ({"always", "tank pressure", "helium pressure", "accelerometer", "acoustic"}, "as flown"),
                     ({"always", "tank pressure", "helium pressure", "accelerometer", "acoustic", "paper", "batch test"}, "plus records and batch tests")]),
    ("Ariane 501", A501, [({"always", "attitude"}, "attitude only"), ({"always", "attitude", "actuator position"}, "plus nozzle position"),
                          ({"always", "attitude", "actuator position", "guidance data"}, "plus inertial unit data"),
                          ({"always", "attitude", "actuator position", "guidance data", "paper"}, "plus software records")]),
]
FIX = {}
for nm_, lg, sets in SETS:
    for car, lab in sets:
        o_, l_, g_, r_, _ = walk(lg, "end", car)
        FIX[nm_, lab] = (len(o_), sum(x_ for _, x_ in g_), r_)
        show(f"{nm_}, {lab}: events shown of {len(lg)}, hidden parents, origins reached", len(o_), sum(x_ for _, x_ in g_), ", ".join(r_))
case("PRE-V15", "Apollo 13 with every source: origins found (spec, drop, fans)", int(set(FIX["Apollo 13", "plus replica tests"][2]) == {"spec", "drop", "fans"}), 1, 0, "", "abs")
case("PRE-V15", "CRS-7 with every source: origins found (choice, defect, acceleration)", int(set(FIX["CRS-7", "plus records and batch tests"][2]) == {"choice", "defect", "accel"}), 1, 0, "", "abs")
case("PRE-V15", "Ariane 501 with every source: origins found (reuse, conversion, no test, trajectory)", int(set(FIX["Ariane 501", "plus software records"][2]) == {"reuse", "unprot", "notest", "traj"}), 1, 0, "", "abs")
case("PRE-V15", "component and time known with no instruments at all", FIX["Apollo 13", "no telemetry, no records"][0], 1, 0, "", "abs")

# ==================================================================== PRE-M12 last good moment
head("PRE-V16  The last good moment")
TBN, KTH = float(nom["tb"]), 0.7 ** 8


def saved(t_, act, t_lim, black=(38.0, 52.0), react=1.0):
    """Engine damage of PRP-M11 at rated power reaches this unit's hidden limit at t_lim.
    Throttle to 70% at t_: damage grows 0.0576 times as fast over a longer burn. Escape: works outside the black zone
    and needs 1 s before the burn-through. Black zone and reaction time are chosen."""
    if t_ >= t_lim:
        return False
    if act == "throttle":
        return t_ + KTH * (TBN - t_) / 0.7 < t_lim
    return not (black[0] <= t_ < black[1]) and t_ < t_lim - react


def last_good(t_fail, marks, acts, eps=0.05, **kw):
    """Scan the marks from late to early, then bisect inside the first interval that still holds a saving action."""
    runs = 0

    def s_(t_):
        nonlocal runs
        for a_ in acts:
            runs += 1
            if saved(t_, a_, t_fail, **kw):
                return True
        return False
    pts = sorted({0.0, *[m_ for m_ in marks if 0 < m_ < t_fail]}) + [t_fail]
    for lo, hi in zip(pts[-2::-1], pts[:0:-1]):
        for start in (hi - eps, 0.5 * (lo + hi), lo):
            if s_(start):
                if start == hi - eps:
                    return start, runs
                a_, b_ = start, hi if start != lo else 0.5 * (lo + hi)
                while b_ - a_ > eps:
                    mid = 0.5 * (a_ + b_)
                    if s_(mid):
                        a_ = mid
                    else:
                        b_ = mid
                return a_, runs
    return None, runs


marks = (10.0, 38.0, 52.0, 60.0, 80.0)
ts, nr = last_good(70.0, marks, ["throttle"])
closed = (70.0 - KTH * TBN / 0.7) / (1 - KTH / 0.7)
case("PRE-V16", f"burn-through at 70 s, throttling allowed, {nr} runs, against closed form", ts, closed, 0.05, "s", "abs")
ts, nr = last_good(60.0, marks, ["escape"])
case("PRE-V16", f"burn-through at 60 s, escape only, black zone 38 to 52 s, {nr} runs", ts, 59.0, 0.1, "s", "abs")
a_, b_ = 0.0, 60.0
while b_ - a_ > 0.05:
    mid = 0.5 * (a_ + b_)
    a_, b_ = (mid, b_) if saved(mid, "escape", 60.0) else (a_, mid)
show("plain bisection on the same flight gives the wrong answer, s", a_)
ts, nr = last_good(45.0, marks, ["escape"])
case("PRE-V16", f"burn-through at 45 s, inside the black zone, escape only, {nr} runs", ts, 38.0, 0.1, "s", "abs")
ts, nr = last_good(45.0, marks, ["throttle", "escape"])
case("PRE-V16", f"the same with throttling allowed as well, {nr} runs", ts, (45.0 - KTH * TBN / 0.7) / (1 - KTH / 0.7), 0.1, "s", "abs")
ts, nr = last_good(5.0, marks, ["throttle"])
show("burn-through at 5 s, throttling only: no moment in flight, runs", ts, nr)

head("PRE-V17  Cost")
OPS = 10e6                                    # operations per simulated second of powered flight, budget
for lab, sec in (("suborbital flight, 15 min", 900), ("ascent to orbit, 9 min", 540), ("lunar powered descent, 12 min", 720)):
    one = sec * OPS / 1e9
    show(f"{lab}: 10 ms steps, core-seconds per run at 1e9 op/s; 2n runs for n=24; 128 runs", sec * 100, one, 48 * one, 128 * one)
nch, nsamp, npar = 200, 200, 24
show("sensitivity store for 200 channels x 200 samples x (24 offsets + 12 design values), MB as 32-bit", nch * nsamp * 36 * 4 / 1e6)
show("operations to redraw every band after an edit, millions", nch * nsamp * (2 * npar + 24) * 1.0 / 1e6)

head("Summary")
bad = [r_ for r_ in results if not r_[4]]
print(f"{len(results)} comparisons, {len(results) - len(bad)} pass, {len(bad)} miss")
for r_ in bad:
    print("   MISS", r_[0], r_[1], r_[2], r_[3])
print(f"run time {time.time() - T0:.0f} s")
