"""Evidence script for docs/simulation/15-prediction-and-explanation.md.

Reproduces the worked numbers and the validation cases marked "checked" (PRE-V..).
This is evidence for the design, not game code. Nothing in the game may import it.
Standard library, numpy and scipy only. Run time is under a minute.

A case whose tolerance was chosen after its reference was known is a "fit" and never counts as a pass.
Every other case has a class. "analytic" compares with a closed form, a converged run or brute force.
"calibration" counts how often a band or a list of faults holds a hidden truth. "bookkeeping" checks a rule against
examples whose right answer is known by construction, so a pass shows only that the rule was coded as written.

The test vehicle and every prior width in it are chosen by us. They are not data from a
real rocket. Published values, where a case has one, carry the source number used in the
document. Cases compared with a closed form or a converged run say so.
"""
import itertools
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


def case(ident, what, got, pub, tol, unit="", kind="rel", cls="analytic"):
    """kind 'rel': tol is a fraction. 'abs': tol in the unit. 'range': pub is (lo, hi)."""
    if kind == "range":
        ok, e, p = pub[0] <= got <= pub[1], "", f"{pub[0]:g}..{pub[1]:g}"
        t = "inside"
    else:
        err = (got - pub) / pub if kind == "rel" else got - pub
        ok, p = abs(err) <= tol, f"{pub:.6g}"
        e = f"{100 * err:+.2g}%" if kind == "rel" else f"{err:+.2g}"
        t = f"{100 * tol:g}%" if kind == "rel" else f"{tol:g}"
    print(f"{ident:8s} {what:84s} computed {got:<11.6g} reference {p:<12s}{unit:5s} error {e:8s} tol {t:7s} {'MISS' if not ok else 'FIT' if cls == 'fit' else 'PASS'}  {cls}")
    results.append((ident, what, got, p, ok, cls))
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
kw = (tau**2 + sig**2) / (tau**2 + sig**2 + (beta**2 + r**2) / 4)      # gain of an agency that ignores the shared bias
show("four repeats on one stand, wrongly treated as independent: claimed, real error", (1 / (tau**2 + sig**2) + 4 / (beta**2 + r**2)) ** -0.5,
     math.sqrt((1 - kw) ** 2 * (tau**2 + sig**2) + kw**2 * (beta**2 + r**2 / 4)))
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
acc = np.zeros(len(D)); fourth = 0.0; draws = []
NG = 20000
for _ in range(NG):
    W, ph = make_features(rng, 64, ell)
    f = offset(np.array([[d, 0.0] for d in D]), W, ph, 1.0)
    acc += f[0] * f; fourth += f[0] ** 4; draws.append(f)
acc /= NG
for d, a in zip(D, acc):
    case("PRE-V2", f"correlation of offsets at distance {d:g} correlation lengths, 64 waves", a, math.exp(-0.5 * d * d), 0.03, "", "abs")
case("PRE-V2", "kurtosis of one offset, normal is 3", fourth / NG, 3.0, 0.15, "", "abs")
draws = np.array(draws)                      # one block tested with a 0.35 reading error, then a new block at a distance
V1 = 1 / (1 + 1 / 0.35**2); m1 = V1 / 0.35**2 * (draws[:, 0] + 0.35 * rng.standard_normal(NG))
for j, d in ((1, 0.5), (2, 1.0)):
    rho = math.exp(-0.5 * d * d); s_new = math.sqrt(rho**2 * V1 + 1 - rho**2)
    case("PRE-V2", f"coverage of a new block's starting range, {d:g} lengths from its relative", (np.abs(draws[:, j] - rho * m1) <= Z90 * s_new).mean(), 0.90, 0.01, "", "abs", "calibration")
    show("   its starting spread, in units of the type spread", s_new)
def chain(place, err, bias, keep="all"):
    """Blocks one after the other: each starts from all before it by the rule of PRE-M1 and is then tested once on the same stand, with the noise err and the stand's bias. keep: with what the new block keeps its
    covariance, all of the belief, its relatives only, or nothing. Returns mean and variance of the last at its start."""
    kern = lambda a, b: np.exp(-0.5 * ((a[:, None] - b[None]) ** 2).sum(-1)); m = np.zeros(1); P = np.array([[bias**2]])        # the stand's bias comes first
    for i in range(len(place)):
        k = kern(place[:i], place[i:i + 1])[:, 0]; c_ = np.append(0.0, np.linalg.solve(kern(place[:i], place[:i]), k)); start = float(c_ @ m), float(c_ @ P @ c_ + 1 - k @ c_[1:])
        C = P @ c_ * {"all": np.ones(i + 1), "relatives": np.append(0.0, np.ones(i)), "nothing": np.zeros(i + 1)}[keep]
        m = np.append(m, start[0]); P = np.block([[P, C[:, None]], [C[None], np.array([[start[1]]])]]); h = np.zeros(i + 2); h[0] = h[-1] = 1.0
        Ph = P @ h; g = Ph / (h @ Ph + err**2); m = m + g * (readings[i] - h @ m); P = P - np.outer(g, Ph)
    return start


place = np.array([[0.0, 0.0], [0.19, 0.0], [0.38, 0.1], [0.5, 0.45], [0.8, 0.3], [1.1, 0.3], [0.9, 0.7]]); readings = np.random.default_rng(3).standard_normal(7); kern = lambda a, b: np.exp(-0.5 * ((a[:, None] - b[None]) ** 2).sum(-1))
g_ = np.linalg.solve(kern(place[:6], place[:6]) + 0.2**2 * np.eye(6) + 0.3**2, kern(place[:6], place[6:7])[:, 0]); m_, v_ = chain(place, 0.2, 0.3)
case("PRE-V2", "seventh block of a tested chain against one solution with all six tests, worse of mean and spread", max(abs(m_ - g_ @ readings[:6]), abs(math.sqrt(v_) - math.sqrt(1 - g_ @ kern(place[:6], place[6:7])[:, 0]))), 0, 1e-9, "", "abs")
line = np.array([[0.19 * i, 0.0] for i in range(7)]); show("spread of blocks 2 to 6 at their start, 0.19 lengths apart, each tested, no bias", *[math.sqrt(chain(line[:n], 0.35, 0.0)[1]) for n in range(2, 7)]); show("   the same if the covariance with the relatives is forgotten", *[math.sqrt(chain(line[:n], 0.35, 0.0, "nothing")[1]) for n in range(2, 7)])
show("variance of blocks 2 to 6 at their start, one stand with a bias as large as the type spread", *[chain(line[:n], 0.2, 1.0)[1] for n in range(2, 7)]); show("   the same if the covariance with the bias is forgotten", *[chain(line[:n], 0.2, 1.0, "relatives")[1] for n in range(2, 7)])
W, ph = make_features(np.random.default_rng(7), 64, ell)
a, b, c = offset(np.array([[0.2, 0.1], [0.2, 0.1], [0.25, 0.1]]), W, ph, 1.0)
show("same design asked twice, then a design 0.05 lengths away", a, b, c)
show("correlation kept after 10% and after 65% more chamber pressure, correlation length 0.5 in its logarithm",
     *(math.exp(-0.5 * (math.log(f_) / 0.5) ** 2) for f_ in (1.10, 1.65)))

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


def on_sum(m, P, h, mean, var):
    """Give the sum h.x the mean and variance stated, and let every other unknown follow through the covariance."""
    Ph = P @ h; v = h @ Ph
    return m + Ph / v * (mean - h @ m), P - np.outer(Ph, Ph) / v * (1 - var / v)


# strength over design load as type plus unit offset, split 2.0 to 2.9 as in document 03
st, su = s0 * 2.0 / math.hypot(2.0, 2.9), s0 * 2.9 / math.hypot(2.0, 2.9)
mm, PP = on_sum(np.array([m0, 0.0]), np.diag([st**2, su**2]), np.ones(2), mp, sp**2)
gt, gu = np.meshgrid(np.linspace(-8, 8, 1601) * st, np.linspace(-8, 8, 1601) * su, indexing="ij")
wg = np.exp(-0.5 * ((gt / st) ** 2 + (gu / su) ** 2)) * (m0 + gt + gu > L0); wg /= wg.sum()
tm = (wg * gt).sum(); tv = math.sqrt((wg * (gt - tm) ** 2).sum())
case("PRE-V3", "type mean after one unit survives, against two-dimensional integration", mm[0], m0 + tm, 1e-3)
case("PRE-V3", "type spread after one unit survives, against two-dimensional integration", math.sqrt(PP[0, 0]), tv, 2e-3)
show("another unit of the type: mean and spread before, after", m0, s0, mm[0], math.sqrt(PP[0, 0] + su**2))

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


ATM = _atm(); DATM = np.diff(ATM, axis=1)
SM = np.linspace(0, math.log1p(12), 400)
CDT = np.interp(np.expm1(SM), MK, CK)
WK = np.array([np.interp(SM, KNOT, np.eye(5)[j]) for j in range(5)])   # hat functions of the drag knots


WLO = [int(np.flatnonzero(w_)[0]) for w_ in WK]; WHI = [int(np.flatnonzero(w_)[-1]) for w_ in WK]


def forces(p, F, veh, drag=True, fault=None):
    """Acceleration and dynamic pressure as a function of altitude, speed and mass, for offsets p (NPAR first)."""
    def acc(h_, v_, m_, on, frac):
        x_ = np.clip(h_, 0, 399000) / 200.0
        i = x_.astype(np.int64); f = x_ - i
        lr = ATM[0][i] + DATM[0][i] * f; pa = ATM[1][i] + DATM[1][i] * f; a_ = ATM[2][i] + DATM[2][i] * f
        wl = np.clip((20000 - h_) / 10000, 0, 1)
        rho = np.exp(lr) * (1 + p[11] * wl + p[12] * (1 - wl))
        j = np.minimum(np.log1p(np.abs(v_) / a_) / SM[1], 398).astype(np.int64)
        lo_, hi_, w_ = j.min(), j.max(), 1.0
        for k in range(5):
            if WLO[k] <= hi_ and WHI[k] >= lo_:
                w_ = w_ + WK[k][j] * p[4 + k]
        qd = 0.5 * rho * v_ * v_
        th = 0.0
        if on:
            th = F * (1 + p[2] * (1 - pa / 101325.0)) - pa * veh["Ae"]
            if fault is not None:
                th = th * (fault[1] if frac >= fault[0] else 1.0)
        return th / m_ - (np.sign(v_) * qd * CDT[j] * w_ * veh["A"] / m_ if drag else 0.0) - GM_E / (R_E + h_) ** 2, qd
    return acc


def coast(acc, h, v, m, nc, dt=1.5):
    """Unpowered climb: nc steps with drag, then the closed form for the apogee."""
    for n in range(nc):
        a1, _ = acc(h, v, m, False, 1)
        a2, _ = acc(h + dt / 2 * v, v + dt / 2 * a1, m, False, 1)
        a3, _ = acc(h + dt / 2 * (v + dt / 2 * a1), v + dt / 2 * a2, m, False, 1)
        a4, _ = acc(h + dt * (v + dt / 2 * a2), v + dt * a3, m, False, 1)
        h = h + dt * v + dt * dt / 6 * (a1 + a2 + a3); v = v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4)
    rr = R_E + h
    return rr / np.maximum(1 - v * v * rr / (2 * GM_E), 1e-3) - R_E


def fly(par, chunk=8192, **kw):
    """par (..., NPAR) of small offsets. Large batches are flown in pieces, which only saves time."""
    par = np.asarray(par, float); flat = par.reshape(-1, NPAR)
    if len(flat) <= chunk:
        return _fly(par, **kw)
    parts = [_fly(flat[i:i + chunk], **kw) for i in range(0, len(flat), chunk)]
    return {k: np.concatenate([q_[k] for q_ in parts]).reshape(par.shape[:-1] + parts[0][k].shape[1:]) for k in parts[0]}


def _fly(par, veh=VEH, ns=NS, nc=NC, drag=True, fault=None):
    """Fixed-step fourth-order Runge-Kutta, burn split into ns equal steps per run so that burnout is hit
    exactly. Returns burn time, traces against burn fraction, apogee, max q, masses at both ends."""
    p = np.moveaxis(par, -1, 0)
    F = veh["F"] * (1 + p[0]); I = veh["I"] * (1 + p[1])
    md = F / (G0 * I)
    load = veh["prop"] * (1 + p[9]); burn = load * (1 - 0.004 - p[10])
    m = veh["dry"] * (1 + p[3]) + load
    tb = burn / md
    h = np.zeros_like(tb); v = np.zeros_like(tb)
    acc = forces(p, F, veh, drag, fault)
    out = dict(tb=tb, m0=m, h=[h], v=[v], a=[], q=[])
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
    out["a"].append(a1); out["q"].append(q1); out["mb"] = m
    for k in "hvaq":
        out[k] = np.stack(out[k], -1)
    if nc is not None:
        out["apo"] = coast(acc, h, v, m, nc)
    # peak dynamic pressure by a parabola through the three highest samples
    k = np.clip(np.argmax(out["q"], -1), 1, ns - 1)[..., None]
    y0, y1, y2 = (np.take_along_axis(out["q"], k + j, -1)[..., 0] for j in (-1, 0, 1))
    out["maxq"] = y1 + (y0 - y2) ** 2 / np.maximum(8 * (2 * y1 - y0 - y2), 1e-9)
    return out


def hermite(o, i, f):
    """Speed and altitude a share f into burn step i, by cubics through the stored values and their rates."""
    dt = o["tb"] / (o["v"].shape[-1] - 1)
    g_ = lambda k, j: np.take_along_axis(o[k], (i + j)[..., None], -1)[..., 0]
    b0, b1, b2, b3 = (1 + 2 * f) * (1 - f) ** 2, f * (1 - f) ** 2, f * f * (3 - 2 * f), f * f * (f - 1)
    return (b0 * g_("v", 0) + b1 * dt * g_("a", 0) + b2 * g_("v", 1) + b3 * dt * g_("a", 1),
            b0 * g_("h", 0) + b1 * dt * g_("v", 0) + b2 * g_("h", 1) + b3 * dt * g_("v", 1))


def at_time(o, t):
    """Speed, altitude and acceleration at time t after ignition. After burnout the run coasts, drag left out."""
    ns = o["v"].shape[-1] - 1
    x_ = np.clip(t / o["tb"], 0, 1) * ns; i = np.minimum(x_.astype(np.int64), ns - 1); f = x_ - i
    v, h = hermite(o, i, f)
    a_ = np.take_along_axis(o["a"], i[..., None], -1)[..., 0] * (1 - f) + np.take_along_axis(o["a"], (i + 1)[..., None], -1)[..., 0] * f
    e_ = np.maximum(t - o["tb"], 0); gr = GM_E / (R_E + o["h"][..., -1]) ** 2
    return v - gr * e_, h + v * e_ - gr * e_ * e_ / 2, np.where(e_ > 0, -gr, a_)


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
print("          method and runs: rms error of band half width, of band center (in half widths), over 4 channels and 32 repeats")
half = (q95 - q05) / 2; cen = (q95 + q05) / 2
TAB = {}
for kind, n in (("random", 32), ("random", 64), ("random", 128), ("random", 256), ("sobol", 32), ("sobol", 64), ("sobol", 128),
                ("sobol", 256), ("cubature", 26)):
    ew, ec, eq = [], [], []
    for s in range(1 if kind == "cubature" else 32):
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
    show(f"edit: propellant +{100*s:g}%, dry mass +{50*s:g}%: apogee exact, linear km; error in band half widths",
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
trueB = fast(XB); truthB = channels(trueB)


def static_fire(m, P, unit, n, assume_independent=False, stands=1):
    """n repeats shared out over some stands. Each repeat has its own noise and each stand one bias on thrust and one on flow.
    Biases of extra stands enter as noise, which is exact because each of those stands is used once."""
    u = 9 if unit == "A" else 12
    f, i = TS[:, 0] + TS[:, u], TS[:, 1] + TS[:, u + 1]
    noise = rng.standard_normal((SEEDS, 2)) * REP / math.sqrt(n)
    b = TS[:, 15:17] if stands == 1 else np.random.default_rng(77).standard_normal((SEEDS, 2)) * BETA / math.sqrt(stands)
    y = np.stack([f + b[:, 0], (1 + f) / (1 + i) - 1 + b[:, 1]], -1) + noise
    H = np.zeros((2, 17)); H[0, [0, u]] = 1; H[1, [0, u]] = 1; H[1, [1, u + 1]] = -1
    if assume_independent or stands > 1:
        return update(m, P, H, y, np.eye(2) * (BETA**2 + REP**2) / n)
    H[0, 15] = H[1, 16] = 1
    return update(m, P, H, y, np.eye(2) * REP**2 / n)


def weigh(m, P, unit):
    u = 11 if unit == "A" else 14
    H = np.zeros((1, 17)); H[0, [3, u]] = 1
    return update(m, P, H, (TS[:, 3] + TS[:, u] + SCALE * rng.standard_normal(SEEDS))[:, None], np.array([[SCALE**2]]))


def with_day(m, P):
    """Campaign state plus the per-flight draws, as mean and covariance of the 13 flight offsets of unit B."""
    Pe = np.zeros((SEEDS, 21, 21)); Pe[:, :17, :17] = P; Pe[:, 17:, 17:] = np.diag(SIGN**2)
    return np.concatenate([m, np.zeros((SEEDS, 4))], 1), Pe


def flight_A(m, P, passes=3):
    """Iterated linear update from one complete flight: 26 runs per pass for sensitivities, plus one."""
    me, Pe = with_day(m, P)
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
    """Band for the flight of unit B: 26 chosen runs per hidden truth."""
    me, Pe = with_day(m, P)
    o_ = fast(points(MB @ Pe @ MB.T, me @ MB.T, "cubature"))
    Y = channels(o_); c_ = Y.mean(1)
    return c_, (Y - c_[:, None]) / math.sqrt(Y.shape[1]), o_


def all_samples(o):
    """131 values: all 32 samples after ignition of v, h, acceleration and q, then apogee, max q and burn time."""
    return np.concatenate([o[k_][..., 1:] for k_ in "vhaq"] + [o[k_][..., None] for k_ in ("apo", "maxq", "tb")], -1)


def joint_draws(dY, sign=None):
    """20,000 joint draws of all channels in units of sigma, from the runs of one vehicle. Largest deviation of each draw,
    either way, or only in the bad direction where sign is given."""
    A = dY[0] / np.sqrt((dY[0] ** 2).sum(0))
    g = np.random.default_rng(3).standard_normal((20000, A.shape[0])) @ A
    return np.abs(g).max(1) if sign is None else (g * sign)[:, sign != 0].max(1)


m0_, P0_ = np.zeros((SEEDS, 17)), np.broadcast_to(P0, (SEEDS, 17, 17)).copy()
TEN = "same 10 fires, B weighed, repeats taken as independent"
SIS = "A fired, weighed, flown; B fired, weighed"
prog = {}
prog["no test"] = (m0_, P0_)
prog["1 static fire of B"] = static_fire(m0_, P0_, "B", 1)
prog["10 static fires of B, same stand"] = static_fire(m0_, P0_, "B", 10)
prog["1 static fire, B weighed"] = weigh(*prog["1 static fire of B"], "B")
prog["10 static fires, B weighed"] = weigh(*prog["10 static fires of B, same stand"], "B")
fa = flight_A(*weigh(*static_fire(m0_, P0_, "A", 1), "A"))
prog[SIS] = weigh(*static_fire(*fa, "B", 1), "B")
prog[TEN] = weigh(*static_fire(m0_, P0_, "B", 10, True), "B")
prog["10 fires on ten stands, B weighed"] = weigh(*static_fire(m0_, P0_, "B", 10, stands=10), "B")
IAP, IMQ, ITB = 32, 33, 34
print("          program                                                   90% band half width: apogee km, max q kPa, burnout m/s | coverage: apogee, max q, all 35 values")
keep = {}
for name, (m, P) in prog.items():
    c_, dY, o_ = predict(m, P)
    s_ = np.sqrt((dY**2).sum(1)); z = (truthB - c_) / s_
    cov = (np.abs(z) <= Z90).mean(0); w = Z90 * s_.mean(0)
    keep[name] = dict(dY=dY, z=z, w=w, cov=cov)
    if name in ("1 static fire, B weighed", SIS):
        Yf = all_samples(o_); cf = Yf.mean(1); Df = (Yf - cf[:, None]) / math.sqrt(Yf.shape[1])
        keep[name].update(dF=Df[:1], zF=(all_samples(trueB) - cf) / np.sqrt((Df**2).sum(1)))
        RUNS = o_ if name != SIS else RUNS
    print(f"          {name:56s} {w[IAP]/1e3:6.2f} {w[IMQ]/1e3:6.2f} {w[7]:6.1f} | {100*cov[IAP]:5.1f}% {100*cov[IMQ]:5.1f}% {100*cov.mean():5.1f}%")
show("sampling error of a coverage figure, 1 sigma, in points", 100 * math.sqrt(0.09 / SEEDS))
for name in prog:
    if name != TEN:
        case("PRE-V8", f"apogee coverage, {name}", keep[name]["cov"][IAP], 0.90, 0.02, "", "abs", "calibration")
        case("PRE-V8", f"mean coverage of 35 values, {name}", keep[name]["cov"].mean(), 0.90, 0.02, "", "abs", "calibration")
case("PRE-V8", "CONTROL burnout-speed coverage, repeats taken as independent, must be below 0.87", keep[TEN]["cov"][7], (0, 0.87), 0, "", "range", "calibration")
show("   coverage in that row: lowest value, burn time, acceleration at burnout, speed at burnout",
     *(f"{100*c:.1f}%" for c in (keep[TEN]["cov"].min(), keep[TEN]["cov"][ITB], keep[TEN]["cov"][23], keep[TEN]["cov"][7])))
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
case("PRE-V8", "CONTROL coverage of its 90% range, against the closed form", gotc, exp_, 0.03, "", "abs", "calibration")
ch = stats.chisquare(np.histogram(norm.cdf(keep[SIS]["z"][:, IAP]), 10, (0, 1))[0])
case("PRE-V8", "apogee rank histogram, 10 bins, chi-square p-value above 0.01, best-tested row", float(ch.pvalue), (0.01, 1), 0, "", "range", "calibration")
# mass growth cut off at zero, as document 03 draws it: center 60% and spread 40% of the allowance, so the cut lies 1.5 spreads down
TC = TS.copy(); TC[:, 3] = np.maximum(TC[:, 3], -1.5 * SIGT["m"]); k0 = keep["no test"]; s0 = k0["w"] / Z90
covc = (np.abs(channels(fast(np.concatenate([TC, NBf], 1) @ MB.T)) - (truthB - k0["z"] * s0)) <= Z90 * s0).mean(0)
show("mass growth cut at zero: share of designs at the cut, mean coverage of 35 values", f"{100*(TC[:, 3] > TS[:, 3]).mean():.1f}%", f"{100*covc.mean():.1f}%")
case("PRE-V8", "apogee coverage before any test, mass growth cut at zero in the truth only", covc[IAP], 0.90, 0.02, "", "abs", "calibration")
a1 = keep["1 static fire, B weighed"]["w"][IAP]
show("apogee band narrows by: nine more fires on one stand; ten on ten stands; sister unit fired, weighed and flown",
     *(f"{100*(1-keep[n_]['w'][IAP]/a1):.1f}%" for n_ in ("10 static fires, B weighed", "10 fires on ten stands, B weighed", SIS)))

head("PRE-V8  A flight with a branch: cutoff on navigated speed, or the tanks run dry first")
VC, NAV = 1680.0, 0.001                                # cutoff speed m/s and scale error of navigated speed, chosen


def guided(par, e):
    """Engine stops when speed times (1 + e) reaches VC, unless the propellant ends first. Returns apogee and branch."""
    pf = par.reshape(-1, NPAR); ef = np.broadcast_to(e, par.shape[:-1]).reshape(-1); ap, dry_ = [], []
    for i0 in range(0, len(pf), 8192):
        p_, e_ = pf[i0:i0 + 8192], ef[i0:i0 + 8192]
        o_ = _fly(p_, ns=NB, nc=None); tgt = VC / (1 + e_); dry = o_["v"][:, -1] < tgt
        i = np.clip((o_["v"] < tgt[:, None]).sum(1) - 1, 0, NB - 1); lo, hi = np.zeros(len(p_)), np.ones(len(p_))
        for _ in range(30):
            mid = 0.5 * (lo + hi); up = hermite(o_, i, mid)[0] < tgt
            lo, hi = np.where(up, mid, lo), np.where(up, hi, mid)
        f = np.where(dry, 1.0, lo); i = np.where(dry, NB - 1, i)
        v, h = hermite(o_, i, f); m = o_["m0"] + (o_["mb"] - o_["m0"]) * (i + f) / NB
        pp = p_.T
        ap.append(coast(forces(pp, VEH["F"] * (1 + pp[0]), VEH), h, v, m, NCO)); dry_.append(dry)
    return np.concatenate(ap).reshape(par.shape[:-1]), np.concatenate(dry_).reshape(par.shape[:-1])


rg = np.random.default_rng(68)
apT, dryT = guided(XB, NAV * rg.standard_normal(SEEDS))
me, Pe = with_day(*prog["1 static fire, B weighed"])
U14 = norm.ppf(np.clip(qmc.Sobol(NPAR + 1, scramble=True, seed=5).random(128), 1e-9, 1 - 1e-9))
Lf = np.linalg.cholesky(MB @ Pe[0] @ MB.T + 1e-14 * np.eye(NPAR))        # the covariance is the same in every campaign
apR, dryR = guided((me @ MB.T)[:, None, :] + U14[:, :NPAR] @ Lf.T, NAV * U14[:, NPAR])
show("share of true flights that run dry first; mean number of the 128 runs that do", f"{100*dryT.mean():.1f}%", float(dryR.sum(1).mean()))
F99 = float(np.quantile(joint_draws(keep["1 static fire, B weighed"]["dF"]), 0.99))      # the drawn band, see PRE-V9
inside = np.zeros(SEEDS, bool); seen = np.zeros(SEEDS, bool); wid = np.zeros(SEEDS); drawn = np.zeros(SEEDS, bool)
for s_ in range(SEEDS):
    grp = apR[s_, dryR[s_] == dryT[s_]]; seen[s_] = len(grp) > 0
    if len(grp) >= 20:
        q_ = np.quantile(grp, [0.05, 0.95], method="weibull"); inside[s_] = q_[0] <= apT[s_] <= q_[1]; wid[s_] = (q_[1] - q_[0]) / 2
        drawn[s_] = abs(apT[s_] - q_.mean()) <= F99 / Z90 * wid[s_]
main = ~dryT & (wid > 0); dry2 = dryT & (wid > 0)
show("true flights whose branch no run showed", f"{100*(~seen).mean():.2f}%")
show("mean half width, km, of the cutoff branch and of the run-dry branch", wid[main].mean() / 1e3, wid[dry2].mean() / 1e3)
show("apogee inside the same band with its edges f99/1.645 times as far out: cutoff branch, run-dry branch", f"{100*drawn[main].mean():.1f}%", f"{100*drawn[dry2].mean():.1f}%")
case("PRE-V8", "apogee coverage on the cutoff branch, 128 runs grouped by sequence", inside[main].mean(), 0.90, 0.02, "", "abs", "calibration")
case("PRE-V8", f"the same on the run-dry branch, {dry2.sum()} flights with 20 or more such runs", inside[dry2].mean(), 0.90, 0.02 if dry2.sum() > 1500 else 3 * math.sqrt(0.09 / dry2.sum()), "", "abs", "calibration")

head("PRE-V9  The drawn band: one edge that holds the whole trace, every quantity and both sides, on 99% of healthy flights")
BAD = np.concatenate([np.zeros(64), np.ones(64), [-1, 1, 0]])   # limits: acceleration and q too high, apogee too low
for name in ("1 static fire, B weighed", SIS):
    k = keep[name]; big = np.abs(k["zF"]).max(1); jd = joint_draws(k["dF"]); f99 = float(np.quantile(jd, 0.99))
    show(f"{name}: flights wholly inside the 1.645-sigma band, 131 values", f"{100*(big <= Z90).mean():.1f}%")
    case("PRE-V9", f"flights wholly inside the drawn band ({f99:.2f} sigma)", (big <= f99).mean(), 0.99, 0.01, "", "abs", "calibration")
    fs = float(np.quantile(joint_draws(k["dY"]), 0.99)); f90 = float(np.quantile(jd, 0.90)); f1 = float(np.quantile(joint_draws(k["dF"], BAD), 0.99))
    show("   factor with 8 samples of each trace instead of 32; for 90% of flights; for 99% on the bad side of 67 values with a limit", fs, f90, f1)
    show("   the drawn edge over the moment band and over the last two", f99 / Z90, f99 / f90, f99 / f1)

head("PRE-V10  Narrowing the band in flight, with no new runs")
TBC = RUNS["tb"].mean(1); GV = GM_E / (R_E + 5e4) ** 2


def left(x, t):
    """Propellant left over nominal load at time t after ignition, for flight offsets x."""
    md = VEH["F"] * (1 + x[..., 0]) / (G0 * VEH["I"] * (1 + x[..., 1])); ld = VEH["prop"] * (1 + x[..., 9])
    return (ld - md * np.minimum(t, ld * (1 - 0.004 - x[..., 10]) / md)) / VEH["prop"]


XR = points(MB @ Pe @ MB.T, me @ MB.T, "cubature")


def reading_columns(upto, level, naive, g_):
    """Readings at clock times k/8 of the center run's burn. Every stored run is evaluated at the same clock time.
    naive=True compares them with the stored sample at burn fraction k/8 instead, which is wrong."""
    cols = []; bias = 0.003 * g_.standard_normal(SEEDS)
    for k_ in range(1, upto + 1):
        t = k_ / 8 * TBC
        vT, hT, _ = at_time(trueB, t); vR, hR, _ = at_time(RUNS, t[:, None] + 0 * RUNS["tb"])
        if naive:
            vR, hR = RUNS["v"][..., 4 * k_], RUNS["h"][..., 4 * k_]
        cols += [(vR, vT + SV * g_.standard_normal(SEEDS), SV, 0.0), (hR, hT + SH * g_.standard_normal(SEEDS), SH, 0.0)]
        if level:                                      # gauge with one bias of 0.3% of the load and 0.05% noise
            cols.append((left(XR, t[:, None]), left(XB, t) + bias + 5e-4 * g_.standard_normal(SEEDS), 5e-4, 0.003))
    return cols


def narrow(cols, target):
    """All readings at once. The shared bias of the gauge is one more row of the run matrix."""
    c_ = target.mean(1); D_ = np.concatenate([(target - c_[:, None]) / math.sqrt(2 * NPAR), np.zeros((SEEDS, 1))], 1)
    A_, Y_ = [], []
    for run, y, sg, b in cols:
        cm = run.mean(1)
        A_.append(np.concatenate([(run - cm[:, None]) / math.sqrt(2 * NPAR), np.full((SEEDS, 1), b)], 1) / sg); Y_.append((y - cm) / sg)
    A_, Y_ = np.stack(A_, -1), np.stack(Y_, -1)
    S_ = np.swapaxes(A_, 1, 2) @ A_ + np.eye(A_.shape[-1]); C_ = (A_ * D_[..., None]).sum(1)
    K_ = np.linalg.solve(S_, C_[..., None])[..., 0]
    return c_ + (K_ * Y_).sum(1), np.sqrt((D_**2).sum(1) - (K_ * C_).sum(1))


show("before launch: apogee half width km", a1 / 1e3)
g10 = np.random.default_rng(10)
for upto, lab in ((2, "1/4"), (4, "1/2"), (6, "3/4")):
    for lev, txt in ((False, "speed and altitude"), (True, "tank level too")):
        cc, ss = narrow(reading_columns(upto, lev, False, g10), RUNS["apo"])
        show(f"at {lab} burn, {txt}: apogee half width km", Z90 * ss.mean() / 1e3)
        case("PRE-V10", f"apogee coverage at {lab} burn, {txt}", (np.abs(trueB["apo"] - cc) <= Z90 * ss).mean(), 0.90, 0.02, "", "abs", "calibration")
cc, ss = narrow(reading_columns(4, False, True, g10), RUNS["apo"])
case("PRE-V10", "CONTROL clock readings against burn fractions, 1/2 burn, must be below 0.87", (np.abs(trueB["apo"] - cc) <= Z90 * ss).mean(), (0, 0.87), 0, "", "range", "calibration")
# after burnout: new quick runs from the estimated state, five inputs: speed, altitude and the two density offsets, drag above Mach 4
vE = trueB["v"][:, -1] + SV * g10.standard_normal(SEEDS); hE = trueB["h"][:, -1] + SH * g10.standard_normal(SEEDS)
sd5 = np.array([SV, SH, *SIGN[2:], TAU_D]); U5 = math.sqrt(5) * np.concatenate([np.eye(5), -np.eye(5)]) * sd5
q5 = np.zeros((NPAR, SEEDS, 10)); q5[11], q5[12], q5[8] = U5[:, 2], U5[:, 3], U5[:, 4]
ap5 = coast(forces(q5, VEH["F"], VEH), hE[:, None] + U5[:, 1], vE[:, None] + U5[:, 0], np.broadcast_to(RUNS["mb"].mean(1)[:, None], (SEEDS, 10)), NCO)
cc, ss = ap5.mean(1), ap5.std(1)
show("after burnout, 10 new quick runs from the estimated state: apogee half width km", Z90 * ss.mean() / 1e3)
case("PRE-V10", "apogee coverage after burnout, new runs from the estimated state", (np.abs(trueB["apo"] - cc) <= Z90 * ss).mean(), 0.90, 0.02, "", "abs", "calibration")


def one_at_a_time(cols, target):
    """The same update for campaign 0, one reading at a time, in the form the document gives: vector w and square matrix T."""
    n_ = 2 * NPAR + 1; w_, T_ = np.zeros(n_), np.eye(n_)
    dev = lambda r_, b: np.append((r_ - r_.mean()) / math.sqrt(2 * NPAR), b)
    for run, y, sg, b in cols:
        d0 = dev(run[0], b); a_ = T_ @ d0 / sg; q_ = 1 + a_ @ a_
        yhat = run[0].mean() + d0 @ w_
        w_ = w_ + T_.T @ a_ * (y[0] - yhat) / (sg * q_)
        T_ = T_ - (1 - 1 / math.sqrt(q_)) / (a_ @ a_) * np.outer(a_, a_ @ T_)
    d0 = dev(target[0], 0.0)
    return target[0].mean() + d0 @ w_, math.sqrt(((T_ @ d0) ** 2).sum())


cols = reading_columns(4, True, False, np.random.default_rng(4))
cc, ss = narrow(cols, RUNS["apo"]); c1, s1 = one_at_a_time(cols, RUNS["apo"])
case("PRE-V10", "one reading at a time against all at once, apogee center", c1, cc[0], 1e-9, "m")
case("PRE-V10", "one reading at a time against all at once, apogee sigma", s1, ss[0], 1e-6, "m")

head("PRE-V11  How soon does a hidden thrust loss show, with the band narrowed in flight?")
Pf = MB @ Pe[0] @ MB.T
o = fly(points(Pf, np.zeros(NPAR), "cubature"), ns=240)
tn = float(fly(np.zeros(NPAR), ns=240)["tb"]); tt = np.arange(0, tn - 1.0, 0.1); on = tn / 2
Yv, Yh, Ya = at_time({"tb": o["tb"][:, None].repeat(len(tt), 1), **{k_: o[k_][:, None, :].repeat(len(tt), 1) for k_ in "hva"}}, np.broadcast_to(tt, (26, len(tt))))
dv = lambda X_: (X_ - X_.mean(0)) / math.sqrt(26)
KR = np.arange(50, len(tt), 50)                         # one reading of speed and altitude every 5 s
F90 = float(np.quantile(joint_draws(keep["1 static fire, B weighed"]["dF"]), 0.90))      # for comparison: an edge that 90% of flights keep to
for loss, edge_ in ((0.20, F99), (0.10, F99), (0.05, F99), (0.03, F99), (0.02, F99), (0.02, F90)):
    g = fly(np.zeros(NPAR), ns=240, fault=(0.5, 1 - loss)); fr = np.linspace(0, tn, 241); out_ = []
    gv, gh, ga = (np.interp(tt, fr, g[k_]) for k_ in "vha")
    for lag in (None, 0.0, 10.0):                       # band fixed at launch, narrowed by every reading, by readings 10 s old
        bad = np.zeros(len(tt), bool)
        for j in np.flatnonzero(tt > on):
            c_, d_ = Ya[:, j].mean(), dv(Ya[:, j]); s2 = d_ @ d_
            if lag is not None:
                kk = KR[tt[KR] <= tt[j] - lag]
                A_ = np.concatenate([dv(Yv[:, kk]) / SV, dv(Yh[:, kk]) / SH], 1)
                y_ = np.concatenate([(gv[kk] - Yv[:, kk].mean(0)) / SV, (gh[kk] - Yh[:, kk].mean(0)) / SH])
                Cx = A_.T @ d_; K_ = np.linalg.solve(A_.T @ A_ + np.eye(A_.shape[1]), Cx); c_ += K_ @ y_; s2 -= K_ @ Cx
            bad[j] = abs(ga[j] - c_) > edge_ * math.sqrt(s2 + 0.02**2)
        run5 = np.convolve(bad, np.ones(6), "valid") >= 6           # outside for 0.5 s without a break
        out_.append(f"{tt[np.argmax(run5)] - on + 0.5:.1f} s" if run5.any() else "never")
    show(f"thrust -{100*loss:.0f}% at half burn, edge {edge_:.2f} sigma, gap event after: fixed band; every reading used; readings 10 s old", *out_)
# the same test on 2,048 healthy flights: every second, six looks 0.1 s apart at speed, altitude and acceleration
eta, Tm = np.zeros((SEEDS, 26)), np.tile(np.eye(26), (SEEDS, 1, 1)); g_ = np.random.default_rng(11)
gap, once = np.zeros(SEEDS, bool), np.zeros(SEEDS, bool); wide = []
for t in range(1, 81):
    vals = list(zip(at_time(trueB, np.full(SEEDS, float(t))), at_time(RUNS, np.full((SEEDS, 26), float(t))), (SV, SH, 0.02)))
    for yT, Rr, sg in vals:
        c_ = Rr.mean(1); d_ = (Rr - c_[:, None]) / math.sqrt(26); a_ = np.einsum("nij,nj->ni", Tm, d_)
        look = (yT - c_ - (d_ * eta).sum(1))[:, None] + sg * g_.standard_normal((SEEDS, 6)); lim = F99 * np.sqrt((a_**2).sum(1) + sg**2)
        gap |= (look > lim[:, None]).all(1) | (look < -lim[:, None]).all(1); once |= np.abs(look[:, 0]) > lim
    if t % 5 == 0:
        for yT, Rr, sg in vals[:2]:
            c_ = Rr.mean(1); d_ = (Rr - c_[:, None]) / math.sqrt(26); a_ = np.einsum("nij,nj->ni", Tm, d_) / sg
            q_ = 1 + (a_**2).sum(1); Ta = np.einsum("nij,ni->nj", Tm, a_)
            eta += Ta * ((yT + sg * g_.standard_normal(SEEDS) - c_ - (d_ * eta).sum(1)) / (sg * q_))[:, None]
            Tm -= ((1 - 1 / np.sqrt(q_)) / (q_ - 1))[:, None, None] * a_[..., None] * Ta[:, None]
show("healthy flights outside the narrowing band at one look or more of 80 per trace", f"{100*once.mean():.1f}%")
case("PRE-V11", "healthy flights that raise no gap event against the narrowing band", 1 - gap.mean(), 0.99, 0.01, "", "abs", "calibration")

# ==================================================================== PRE-M9 demonstrated range
head("PRE-V12  Range of demonstrated conditions, and what a flight teaches about other conditions")
LAM = 0.05
kern = lambda a, b: np.exp(-0.5 * ((np.atleast_2d(a)[:, None] - np.atleast_2d(b)[None]) ** 2).sum(-1))


def novelty(z, Z):
    """Share of the condition-dependent uncertainty that the demonstrated flights Z leave at z."""
    Kz = kern(np.asarray(z, float), np.asarray(Z, float))
    return np.clip(1 - np.einsum("ij,ji->i", Kz, np.linalg.solve(kern(Z, Z) + LAM * np.eye(len(Z)), Kz.T)), 0, 1)


def edge(Z, U=0.25):
    Z = np.reshape(Z, (-1, 1)); g = np.linspace(Z.max(), Z.max() + 4, 40001)[:, None]
    return float(g[np.argmax(novelty(g, Z) > U), 0] - Z.max())


show("edge beyond the last flight for limit 0.25, in lengths: 1 flight; 10 the same; 2 flights 1 apart; 3 flights 1 apart",
     edge([0.0]), edge([0.0] * 10), edge([0.0, 1.0]), edge([0.0, 1.0, 2.0]))
case("PRE-V12", "edge after one flight, closed form sqrt(-ln(0.75*1.05))", edge([0.0]), math.sqrt(-math.log(0.75 * 1.05)), 1e-3)
gg = np.linspace(1, 3, 2001); nn = np.array([novelty([[g_ / 2]], [[0.0], [g_]])[0] for g_ in gg])
show("two flights join into one range up to a spacing of, lengths", float(gg[np.argmax(nn > 0.25)]))
show("one flight, five axes each 0.25 lengths off", float(novelty([[.25] * 5], [[0.0] * 5])[0]))
# truth: one parameter = part common to all conditions + wave function of 13 conditions; type spread 1, half of it as spread in the second part
NF, TZ, SU, RN = 20000, 0.5, 0.35, 0.10               # functions, condition spread, unit spread, reading noise
rg = np.random.default_rng(12); far = np.array([0.0, 0.5, 1.0, 2.0, 3.0]); AX = np.zeros(13); AX[0] = 1.0
for lab, zs in (("one flight", [0.0]), ("three flights 0.5 apart", [0.0, -0.5, -1.0])):
    zs = np.array(zs); pts_ = np.concatenate([zs, far])[:, None] * AX
    A0 = math.sqrt(1 - TZ**2) * rg.standard_normal(NF); B0 = np.empty((NF, len(pts_)))
    for i in range(0, NF, 2000):
        om = rg.standard_normal((2000, 64, 13)); ph = rg.uniform(0, 2 * math.pi, (2000, 64))
        B0[i:i + 2000] = TZ * math.sqrt(2 / 64) * np.cos(om @ pts_.T + ph[..., None]).sum(1)
    X_ = A0[:, None] + B0; n_ = len(zs)
    y = X_[:, :n_] + SU * rg.standard_normal((NF, n_)) + RN * rg.standard_normal((NF, n_))
    # belief: common part and the value of the second part at each flown condition, then carried to a new condition
    Pp = np.zeros((n_ + 1, n_ + 1)); Pp[0, 0] = 1 - TZ**2; Kz = kern(pts_[:n_], pts_[:n_]); Pp[1:, 1:] = TZ**2 * Kz
    H = np.concatenate([np.ones((n_, 1)), np.eye(n_)], 1)
    mp_, Pp = update(np.zeros((NF, n_ + 1)), Pp, H, y, np.eye(n_) * (SU**2 + RN**2))
    line, flat = [], []
    for j, d in enumerate(far):
        kz = kern(pts_[n_ + j], pts_[:n_])[0]; w_ = np.linalg.solve(Kz, kz); row = np.append(1.0, w_)
        var = row @ Pp @ row + TZ**2 * (1 - kz @ w_) + SU**2
        tru_ = X_[:, n_ + j] + SU * rg.standard_normal(NF)
        cov_ = (np.abs(tru_ - mp_ @ row) <= Z90 * math.sqrt(var)).mean()
        case("PRE-V12", f"coverage {d:g} lengths beyond the last flight, {lab}", cov_, 0.90, 0.01, "", "abs", "calibration")
        line.append(math.sqrt(var))
        v0 = 1 / (1 + n_ / (SU**2 + RN**2)); m0f = v0 * y.sum(1) / (SU**2 + RN**2)
        flat.append(f"{100*(np.abs(tru_ - m0f) <= Z90 * math.sqrt(v0 + SU**2)).mean():.1f}%")
    show(f"{lab}: spread for the next unit at 0, 0.5, 1, 2, 3 lengths, in type spreads", *line)
    show("   coverage if the agency ignores that offsets change with conditions", *flat)
case("PRE-V12", "a flight milder than a demonstrated one on a harsher-is-higher condition counts as inside", float(novelty([np.maximum([-3.0, 0.2], [0.0, 0.2])], [[0.0, 0.0]])[0]), (0, 0.25), 0, "", "range", "bookkeeping")

# ==================================================================== PRE-M10 event log
head("PRE-V13  Event record and storage")
REC, LNK = "<qIIIHHddfIBBBB4x", "<IIBBh"
case("PRE-V13", "event record size, 4 of them padding", struct.calcsize(REC), 56, 0, "B", "abs", "bookkeeping")
case("PRE-V13", "link size, with a signed share", struct.calcsize(LNK), 12, 0, "B", "abs", "bookkeeping")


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
show("samples kept of 889 for 0.1% of full scale: altitude, speed, acceleration, dynamic pressure",
     *(thin(t, g[key], 1e-3 * np.abs(g[key]).max()) for key in "hvaq"))
for lab, dur, nch, nev in (("suborbital, 15 min, 150 channels", 900, 150, 600), ("ascent to orbit, 10 min, 400 channels", 600, 400, 2000),
                           ("lunar mission, 8 days, 600 channels", 8 * 86400, 600, 20000)):
    show(f"{lab}: raw 10 Hz MB, events plus 1.5 links each MB", dur * 10 * nch * 4 / 1e6, nev * (struct.calcsize(REC) + 1.5 * struct.calcsize(LNK)) / 1e6)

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


def cause_test(fail, causes):
    """fail(set of causes present) -> bool. Fly every combination. Returns causes without which it would not have happened,
    causes that were enough alone, and the smallest sets that had to be removed together."""
    allc = frozenset(causes); runs = 0
    out_ = {}
    for r_ in range(len(causes) + 1):
        for sub in itertools.combinations(causes, r_):
            out_[frozenset(sub)] = fail(frozenset(sub)); runs += 1
    need = {c for c in causes if not out_[allc - {c}]}; alone = {c for c in causes if out_[frozenset({c})]}
    cuts = []
    for r_ in range(2, len(causes) + 1):
        for sub in map(frozenset, itertools.combinations(causes, r_)):
            if not out_[allc - sub] and not any(c_ <= sub for c_ in cuts) and not sub & need:
                cuts.append(sub)
    return need, alone, set(cuts), runs - 1                # the case with every cause present is the flight itself


for lab, terms, want in (
        ("A and B", ["AB"], ("AB", "", [])), ("A or B", ["A", "B"], ("", "AB", ["AB"])),
        ("(A and B) or C", ["AB", "C"], ("", "C", ["AC", "BC"])), ("A and (B or C)", ["AB", "AC"], ("A", "", ["BC"])),
        ("A or B or C", ["A", "B", "C"], ("", "ABC", ["ABC"]))):
    cs = sorted(set("".join(terms)))
    got_ = cause_test(lambda s_: any(set(t_) <= s_ for t_ in terms), cs)
    ok = got_[0] == set(want[0]) and got_[1] == set(want[1]) and got_[2] == {frozenset(c_) for c_ in want[2]}
    case("PRE-V14", f"cause test on '{lab}': needed {sorted(got_[0])}, enough alone {sorted(got_[1])}, one of {sorted(map(sorted, got_[2]))}", int(ok), 1, 0, "", "abs", "bookkeeping")
bad = 0; rg = np.random.default_rng(141)
for _ in range(1000):                                    # random failure rules, answer worked out from the rule itself
    cs = list("ABCDE"[:rg.integers(2, 6)]); terms = {frozenset(rg.choice(cs, rg.integers(1, len(cs) + 1), replace=False)) for _ in range(rg.integers(1, 5))}
    terms = {t_ for t_ in terms if not any(o_ < t_ for o_ in terms)}
    hit = [frozenset(p_) for p_ in set(map(frozenset, itertools.product(*terms)))]     # one cause from every sufficient set
    hit = {h_ for h_ in hit if not any(o_ < h_ for o_ in hit)}
    got_ = cause_test(lambda s_: any(t_ <= s_ for t_ in terms), cs)
    bad += got_[0] != {next(iter(h_)) for h_ in hit if len(h_) == 1} or got_[1] != {next(iter(t_)) for t_ in terms if len(t_) == 1} or got_[2] != {h_ for h_ in hit if len(h_) > 1}
case("PRE-V14", "random failure rules with 2 to 5 causes where the statements are wrong, of 1,000", bad, 0, 0, "", "abs")
show("runs for five causes", cause_test(lambda s_: True, list("ABCDE"))[3])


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
use = lambda t_, p_, dT: t_ / 2000 * p_ ** 8 * math.exp(dT / 25)
lnM = lambda q_: math.log(use(*q_[:3]) / q_[3])
sh = shapley(lnM, [1500, 1.00, 0.0, 1.0], [1500, 1.03, 15.0, 0.80])
show("one long burn, damage over limit: planned, actual", math.exp(lnM([1500, 1.0, 0.0, 1.0])), math.exp(lnM([1500, 1.03, 15.0, 0.80])))
show("shares: burn time, pressure, turbine temperature, weaker unit", *(f"{100*x_/sum(sh):.0f}%" for x_ in sh))
sg_ = shapley(lnM, [1500, 1.00, 0.0, 1.0], [1500, 1.03, 15.0, 1.25])
show("the same with a unit 25% stronger than believed, which worked against the failure", *(f"{100*x_/sum(sg_):.0f}%" for x_ in sg_))
# wear summed over four flights of 300 s each, the second one hot; the unit's limit is 25% low
plan, real_ = [use(300, 1, 0)] * 4, [use(300, 1, 0), use(300, 1.03, 15), use(300, 1, 0), use(300, 1, 0)]
sh = shapley(lambda q_: math.log(sum(q_[:4]) / q_[4]), plan + [1.0], real_ + [0.75])
show("wear over four flights: planned total, actual total, limit", sum(plan), sum(real_), 0.75)
show("   shares: flights 1 to 4, weaker unit", *(f"{100*x_/sum(sh):.0f}%" for x_ in sh))

# -------------------------------------------------------------------- fixtures from public reports
# time, text, [(parent, kind, share)], evidence that would show it. Sources are in the document.
head("PRE-V15  Three accidents as fixtures")
A13 = {
    "spec":   (-9.0, "heater supply 65 V on the ground, switches rated for 28 V", [], {"paper"}),
    "drop":   (-8.0, "tank shelf dropped about 5 cm at the factory", [], {"paper"}),
    "fill":   (-7.0, "fill tube loose, tank will not empty normally", [("drop", "enabled", .5)], {"replica"}),
    "boil":   (-6.0, "heaters run for about 8 h to boil the oxygen off", [("fill", "caused", 1.)], {"paper"}),
    "weld":   (-5.0, "thermostat switches weld shut at 65 V", [("spec", "enabled", .5), ("boil", "caused", .5)], {"replica"}),
    "hot":    (-4.0, "heater tube reaches about 1,000 F", [("weld", "enabled", .5), ("boil", "caused", .5)], {"replica", "wide-range temperature"}),
    "insul":  (-3.0, "fan wire insulation damaged", [("hot", "caused", 1.)], {"replica"}),
    "fans":   (0.0, "fans switched on", [], {"voice", "current"}),
    "short":  (2.7, "short circuit in the fan wiring", [("insul", "enabled", .5), ("fans", "caused", .5)], {"current"}),
    "fire":   (16.0, "insulation burns in oxygen, pressure rises", [("short", "caused", 1.)], {"tank pressure"}),
    "end":    (93.6, "oxygen tank 2 fails", [("fire", "caused", 1.)], {"detected"}),
}
CRS7 = {
    "choice": (-3.0, "industrial-grade rod end used without screening or the margin its maker advised", [], {"paper"}),
    "defect": (-2.0, "this rod end or strut weaker than its rating, for one of five possible reasons", [], {"recovered part"}),
    "accel":  (139.0, "ascent acceleration loads the strut", [], {"accelerometer"}),
    "strut":  (139.1, "strut breaks far below its rating", [("choice", "enabled", .4), ("defect", "enabled", .4), ("accel", "caused", .2)], {"acoustic", "replica"}),
    "bottle": (139.2, "helium bottle breaks free, helium line ruptures", [("strut", "caused", 1.)], {"helium pressure"}),
    "press":  (139.6, "bottle strikes the tank dome while pressure rises", [("bottle", "caused", 1.)], {"tank pressure"}),
    "end":    (139.9, "second-stage oxygen tank ruptures", [("press", "caused", 1.)], {"detected"}),
}
A501 = {
    "reuse":  (-9.0, "alignment software kept from Ariane 4 with no need for it after liftoff", [], {"paper"}),
    "unprot": (-8.0, "conversion of horizontal bias left unprotected", [], {"paper"}),
    "notest": (-7.0, "no test with the Ariane 5 trajectory", [], {"paper"}),
    "traj":   (30.0, "horizontal speed higher than on Ariane 4", [], {"guidance data"}),
    "sri1":   (36.65, "backup inertial unit stops on the overflow", [("reuse", "enabled", .25), ("unprot", "enabled", .25), ("traj", "caused", .25), ("notest", "enabled", .25)], {"guidance data"}),
    "sri2":   (36.70, "active inertial unit stops on the same overflow", [("reuse", "enabled", .25), ("unprot", "enabled", .25), ("traj", "caused", .25), ("notest", "enabled", .25)], {"guidance data"}),
    "diag":   (36.8, "computer reads a diagnostic pattern as flight data", [("sri2", "caused", .5), ("sri1", "enabled", .5)], {"guidance data"}),
    "nozzle": (37.0, "nozzles swing to full deflection", [("diag", "caused", 1.)], {"actuator position"}),
    "aoa":    (38.5, "angle of attack passes 20 degrees", [("nozzle", "caused", 1.)], {"guidance data", "attitude"}),
    "end":    (39.0, "boosters separate and the vehicle destroys itself", [("aoa", "caused", 1.)], {"detected"}),
}
FLT = {"detected", "tank pressure", "current", "voice"}; HEL = {"detected", "tank pressure", "helium pressure", "accelerometer", "acoustic"}
GUI = {"detected", "attitude", "actuator position", "guidance data"}
SETS = [("Apollo 13", A13, [({"detected"}, "no telemetry, no records"), (FLT, "flight data only"), (FLT | {"paper"}, "plus ground records"),
                            (FLT | {"paper", "replica"}, "plus replica tests")]),
        ("CRS-7", CRS7, [({"detected", "tank pressure"}, "tank pressure only"), (HEL, "as flown"), (HEL | {"paper", "batch test"}, "plus records and batch tests")]),
        ("Ariane 501", A501, [({"detected", "attitude"}, "attitude only"), ({"detected", "attitude", "actuator position"}, "plus nozzle position"),
                              (GUI, "plus inertial unit data"), (GUI | {"paper"}, "plus software records")])]
FIX = {}


def report(log, carried):
    """Events shown. The walk starts only when the failure itself has been detected and the report has arrived."""
    return len(walk(log, "end", carried)[0]) if log["end"][3] & carried else 0


for nm_, lg, sets in SETS:
    for car, lab in sets:
        o_, l_, g_, r_, _ = walk(lg, "end", car)
        FIX[nm_, lab] = (len(o_), sum(x_ for _, x_ in g_), r_)
        show(f"{nm_}, {lab}: events shown of {len(lg)}, hidden parents, origins reached", len(o_), sum(x_ for _, x_ in g_), ", ".join(r_))
for nm_, lab, want in (("Apollo 13", "plus replica tests", "spec drop fans"), ("CRS-7", "plus records and batch tests", "choice accel"),
                       ("Ariane 501", "plus software records", "reuse unprot notest traj")):
    case("PRE-V15", f"{nm_} with every source: origins found ({want.replace(' ', ', ')})", int(set(FIX[nm_, lab][2]) == set(want.split())), 1, 0, "", "abs", "bookkeeping")
case("PRE-V15", "events shown when the crew reports the failure and nothing else is known", FIX["Apollo 13", "no telemetry, no records"][0], 1, 0, "", "abs", "bookkeeping")
case("PRE-V15", "events shown while no instrument or person has detected the failure", report(A13, FLT - {"detected"}), 0, 0, "", "abs", "bookkeeping")

# ==================================================================== PRE-M12 last good moment
head("PRE-V16  The last good moment, searched with copies of the test flight")
QESC, REACT, STOP, HCH = 30e3, 1.0, 0.3, 3000.0         # highest q for the escape system, its lead time, engine stop time, lowest apogee for the parachute: chosen
ZERO = np.zeros((NPAR, 1)); MD = VEH["F"] / (G0 * VEH["I"])


def step(h, v, m, dt):
    """One Runge-Kutta step under power at full thrust. dt may differ between copies."""
    ac = forces(ZERO, VEH["F"], VEH); dm = MD * dt
    a1, q1 = ac(h, v, m, True, 0); a2, _ = ac(h + dt / 2 * v, v + dt / 2 * a1, m - dm / 2, True, 0)
    a3, _ = ac(h + dt / 2 * (v + dt / 2 * a1), v + dt / 2 * a2, m - dm / 2, True, 0); a4, _ = ac(h + dt * (v + dt / 2 * a2), v + dt * a3, m - dm, True, 0)
    return h + dt * v + dt * dt / 6 * (a1 + a2 + a3), v + dt / 6 * (a1 + 2 * a2 + 2 * a3 + a4), m - dm, q1


SNAP, QREC = [(np.zeros(1), np.zeros(1), np.full(1, VEH["dry"] + VEH["prop"]))], []
for n in range(int(88 / 0.1)):                          # the true flight, recorded every 0.1 s, snapshot every 10 s
    h, v, m = SNAP[-1] if n % 100 == 0 else (h, v, m)
    h, v, m, q_ = step(h, v, m, np.full(1, 0.1)); QREC.append(float(q_[0]))
    if (n + 1) % 100 == 0:
        SNAP.append((h, v, m))
SNAP = np.array(SNAP)[..., 0]; QREC = np.array(QREC)


def saved(ts, act, t_lim):
    """Fly copies from the last snapshot before ts, act at ts, and see whether the loss is avoided. The engine reaches its
    hidden limit at t_lim. A shutdown saves the vehicle if it still coasts high enough for its parachute."""
    ts = np.atleast_1d(np.asarray(ts, float)); i = np.minimum((ts // 10).astype(int), len(SNAP) - 1)
    h, v, m = SNAP[i, 0], SNAP[i, 1], SNAP[i, 2]; t_ = i * 10.0
    while (t_ < ts).any():
        dt = np.minimum(0.5, ts - t_); h, v, m, _ = step(h, v, m, dt); t_ = t_ + dt
    if act == "escape":
        return (step(h, v, m, np.zeros_like(h))[3] < QESC) & (ts < t_lim - REACT)
    return (coast(forces(ZERO, VEH["F"], VEH), h, v, m, NCO) >= HCH) & (ts < t_lim - STOP)


def last_good(t_fail, marks, acts, eps=0.05):
    """Scan the marks from late to early, then bisect inside the first interval that still holds a saving action.
    If none does, the answer is the Commit that started the flight, at time 0."""
    runs = 0

    def s_(t_):
        nonlocal runs
        for a_ in acts:
            runs += 1
            if saved(t_, a_, t_fail)[0]:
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
                    a_, b_ = (mid, b_) if s_(mid) else (a_, mid)
                return a_, runs
    return 0.0, runs


zone = np.flatnonzero(QREC > QESC) * 0.1
show("escape system blocked by dynamic pressure from, to, s", zone[0], zone[-1] + 0.1)
marks = (10.0, float(zone[0]), float(zone[-1] + 0.1), 60.0, 80.0); worst = 0
for t_lim, acts in ((70.0, ["shutdown"]), (70.0, ["escape"]), (45.0, ["escape"]), (45.0, ["shutdown", "escape"]), (15.0, ["shutdown"])):
    grid = np.arange(0, t_lim, 0.01); good = np.any([saved(grid, a_, t_lim) for a_ in acts], 0)
    ts, nr = last_good(t_lim, marks, acts); worst = max(worst, nr)
    case("PRE-V16", f"engine fails at {t_lim:g} s, {' or '.join(acts)}, {nr} runs, against every 0.01 s", ts, float(grid[good].max(initial=0.0)), 0.1, "s", "abs")
a_, b_ = 0.0, 70.0
while b_ - a_ > 0.05:
    mid = 0.5 * (a_ + b_)
    a_, b_ = (mid, b_) if saved(mid, "escape", 70.0)[0] else (a_, mid)
show("plain bisection for the failure at 70 s with escape only gives, s", a_)
show("most runs in any case", worst)

head("PRE-V17  Cost")
OPS = 10e6                                    # operations per simulated second of powered flight, budget
for lab, sec in (("suborbital flight, 15 min", 900), ("ascent to orbit, 9 min", 540), ("lunar powered descent, 12 min", 720)):
    one = sec * OPS / 1e9
    show(f"{lab}: core-seconds per run at 1e9 op/s; 48 runs; 128 runs; 31 runs", one, 48 * one, 128 * one, 31 * one)
show("sensitivities, 200 channels x 200 samples x 36 inputs: MB as 32-bit, million operations per redraw", 200 * 200 * 36 * 4 / 1e6, 200 * 200 * (2 * 24 + 24) / 1e6)
show("stored runs, 48 rows: MB as 32-bit; operations per in-flight reading; per channel sample redrawn", 48 * 200 * 200 * 4 / 1e6, 6 * 49**2 + 48 * 20, 2 * 49**2 + 4 * 49)
show("factor of the drawn band, 20,000 draws x 48 rows x 200 channels x 200 samples, billion operations", 2 * 20000 * 48 * 200 * 200 / 1e9)
NR, NM = 30, 60                               # readings and fault modes of FLR-M13
show("one round of fault scores, 60 faults x 30 readings, million operations: joint spread, its factor, solves, products, five sizes",
     (48 * NR * (NR + 1) + NR**3 / 3 + (NM + 1) * NR**2 + NM * 4 * NR + NM * 5 * 4) / 1e6)
show("lunar transfer, 26 chosen runs of ORB-M12's 4 million operations, million", 26 * 4)
show("belief: 96 values and covariance in double precision, kB; operations per reading", (96 * 96 + 96) * 8 / 1e3, 3 * 96 * 96)

# ==================================================================== PRE-V18 widths against flight
head("PRE-V18  Are the starting widths right? Saturn V first stage, eight flights")
# The widths were fixed before these numbers were read, the counting rule after, so a case that meets it is a fit, not a pass.
SIC = np.array([[+0.24, -0.22, +0.45], [-0.20, -0.10, -0.07], [-0.73, -0.11, -0.67], [-1.21, -0.174, -1.04],
                [-0.20, -0.03, -0.158], [-0.027, -0.015, -0.025], [+0.33, +0.05, +0.29], [+0.05, -0.01, +0.05]])
# state in %: type thrust, type Isp, altitude part, mean of five units thrust and Isp, stand bias thrust and flow
Ps = np.diag(np.array([2, 1, 0.6, 0.7 / 5**.5, 0.5 / 5**.5, 0.25, 0.25]) ** 2)
Hs = np.array([[1, 0, 0, 1, 0, 1, 0], [1, -1, 0, 1, -1, 0, 1.0]])
_, Ps = update(np.zeros(7), Ps, Hs, np.zeros(2), np.eye(2) * 0.15**2 / 5)
pa_ = np.interp(nom["h"], np.arange(0, 400001, 200.0), ATM[1]); alt = float(np.mean(1 - pa_ / 101325))
show("mean share of the altitude part over the burn, from the test flight", alt)
for lab, row, dev in (("thrust", [1, 0, alt, 1, 0, 0, 0], SIC[:, 0]), ("specific impulse", [0, 1, alt, 0, 1, 0, 0], SIC[:, 1]), ("propellant flow", [1, -1, 0, 1, -1, 0, 0], SIC[:, 2])):
    row = np.array(row, float); sp_ = math.sqrt(row @ Ps @ row)
    show(f"{lab}: predicted 1-sigma after one stage firing, rms of the eight deviations, %", sp_, float(np.sqrt((dev**2).mean())))
    n_in = int((np.abs(dev) <= Z90 * sp_).sum())
    case("PRE-V18", f"{lab}: flights of 8 inside the 90% band, fewer than 6 has a chance below 5%", n_in, (6, 8), 0, "", "range", "fit")

# ==================================================================== PRE-M13 diagnosis
head("PRE-V21  Naming the fault from the residuals")
th = 0.55 * TBC[0]; vR, hR, aR = at_time({k_: v_[:1] for k_, v_ in RUNS.items()}, np.full((1, 26), th))
xr = XR[0]; md_ = (1 + xr[:, 0]) / (1 + xr[:, 1])
R6 = np.stack([aR[0], vR[0], hR[0], 1 + xr[:, 0], md_, left(xr, th)], 1); D6 = (R6 - R6.mean(0)) / math.sqrt(26)
SEN = np.array([0.05, SV, SH, 0.005, 0.005, 0.003])    # acceleration, speed, altitude, chamber pressure, flow, tank level
S6 = D6.T @ D6 + np.diag(SEN**2)
mass = VEH["dry"] + VEH["prop"] * R6[:, 5].mean(); at_ = VEH["F"] * 1.1 / mass; T5 = 5.0          # five seconds after onset
pull = lambda a_: np.array([a_, a_ * T5, a_ * T5**2 / 2, 0, 0, 0])
flowf = MD * T5 / VEH["prop"]
G6 = np.stack([pull(-0.10 * at_), pull(-0.10 * at_) + np.array([0, 0, 0, -0.10, -0.10, 0.10 * flowf]),
               np.array([0, 0, 0, 0, 0, -0.30 * flowf]), pull(-1.5), np.array([-0.10 * at_, 0, 0, 0, 0, 0]), np.array([0, 0, 0, -0.10, 0, 0])])
rg = np.random.default_rng(21); L6 = np.linalg.cholesky(S6); NT = 4000


def score_faults(r, Sinv):
    """Best size among five for every fault, half a unit off for the free size. Entry 0 is 'nothing wrong'."""
    qf = lambda e_: -0.5 * np.einsum("...i,ij,...j->...", e_, Sinv, e_)
    return np.stack([qf(r)] + [np.max([qf(r - v_ * g_) for v_ in (0.25, 0.5, 1, 1.5, 2)], 0) - 0.5 for g_ in G6], -1)


FULL, DIAG = np.linalg.inv(S6), np.diag(1 / np.diag(S6)); hit = {}
for size in (1.0, 0.5, 0.25):
    who = rg.integers(0, len(G6), NT); r_ = size * G6[who] + rg.standard_normal((NT, 6)) @ L6.T
    for lab, Si in (("joint spread", FULL), ("each sensor on its own", DIAG)):
        sc = score_faults(r_, Si); lst = sc >= sc.max(1)[:, None] - 2          # listed: within 2 of the best
        hit[size, lab] = (float(lst[np.arange(NT), who + 1].mean()), float(lst.sum(1).mean()))
        if size == 1 and lab == "joint spread":
            first = sc[:, 1:].argmax(1) == who; twin = np.isin(who, (0, 3))
            show("right fault ranked first: thrust loss or extra drag, which pull alike; the other four", f"{100*first[twin].mean():.1f}%", f"{100*first[~twin].mean():.1f}%")
            case("PRE-V21", "right fault ranked first, six readings, full-size faults", first.mean(), 1, 0.05, "", "abs", "calibration")
    show(f"six faults at size {size:g}: right one listed as consistent, faults listed, joint spread; the same, each sensor on its own",
         *(x_ for l_ in ("joint spread", "each sensor on its own") for x_ in (f"{100*hit[size, l_][0]:.1f}%", hit[size, l_][1])))
sc = score_faults(rg.standard_normal((NT, 6)) @ L6.T, FULL)
show("healthy flights where a fault scores more than 2 above 'nothing wrong'", f"{100*(sc[:, 1:].max(1) > sc[:, 0] + 2).mean():.1f}%")

# ==================================================================== PRE-M14 coasting bands
head("PRE-V22  When does a stock run out?")
NS_ = 20000; rg = np.random.default_rng(22)
S0_, sS, r0, sR = 100.0, 1.0, 2.0, 0.2                 # stock and its spread, use per day and its spread, chosen
tS, tR = S0_ + sS * rg.standard_normal(NS_), r0 + sR * rg.standard_normal(NS_)
m2, P2_ = np.tile([S0_, r0], (NS_, 1)), np.diag([sS**2, sR**2])
F2 = math.sqrt(stats.chi2.ppf(0.99, 2))                # two unknowns: the whole line stays inside on 99% of cases or more
for day in (0, 10):
    if day:
        Fm = np.array([[1, -day], [0, 1.0]]); m2, P2_ = m2 @ Fm.T, Fm @ P2_ @ Fm.T; tS = tS - tR * day
        m2, P2_ = update(m2, P2_, np.array([[1.0, 0.0]]), (tS + rg.standard_normal(NS_))[:, None], np.array([[1.0]]))
    var_ = lambda t_: P2_[0, 0] - 2 * t_ * P2_[0, 1] + t_ * t_ * P2_[1, 1]
    lims = []
    for fac in (Z90, F2):
        for sgn in (-1, 1):                            # the band's edge reaches zero: bisect for the time
            lo, hi = np.zeros(NS_), np.full(NS_, 400.0)
            for _ in range(50):
                mid = 0.5 * (lo + hi); up = m2[:, 0] - m2[:, 1] * mid + sgn * fac * np.sqrt(var_(mid)) > 0
                lo, hi = np.where(up, mid, lo), np.where(up, hi, mid)
            lims.append(lo)
    tE = tS / tR
    show(f"the same with the drawn band ({F2:.2f} sigma), from day {day}; share that runs out inside", float(lims[2].mean()), float(lims[3].mean()),
         f"{100*((tE >= lims[2]) & (tE <= lims[3])).mean():.1f}%")
    show(f"window for running out, days from day {day}, mean of early and late end", float(lims[0].mean()), float(lims[1].mean()))
    case("PRE-V22", f"stock runs out inside its window, seen from day {day}", ((tE >= lims[0]) & (tE <= lims[1])).mean(), 0.90, 0.01, "", "abs", "calibration")

# ==================================================================== PRE-M6 lucky escapes
head("PRE-V23  How much to widen after a flight that was worse than the bad edge and survived")
# one quantity in %: type spread 2 in the table, unit spread 0.7, reading error 0.3; the true type spread is a multiple of the table's
rg = np.random.default_rng(23); NL = 4_000_000; tt, su, er = 2.0, 0.7, 0.3; Vl = su**2 + er**2
for mult in (1, 1.5, 2, 3):
    g_ = mult * tt * rg.standard_normal(NL); y_ = g_ + su * rg.standard_normal(NL) + er * rg.standard_normal(NL)
    z_ = y_ / math.sqrt(tt**2 + Vl); esc = z_ > 3.42; g_, y_, z_ = g_[esc], y_[esc], z_[esc]
    nxt_ = g_ + su * rg.standard_normal(g_.size); cv = {}
    for lab, k_ in (("not widened", 1.0), ("(z/f)^2 up to 4", np.clip((z_ / 3.42) ** 2, 1, 4)), ("4", 4.0)):
        Pk = k_ * tt**2; Kk = Pk / (Pk + Vl)
        cv[lab] = float((np.abs(nxt_ - Kk * y_) <= Z90 * np.sqrt(Pk * (1 - Kk) + su**2)).mean())
    show(f"true spread {mult:g} times the table's: escapes {100*esc.mean():.2f}%; next unit inside its 90% band", *(f"{l_}: {100*c_:.1f}%" for l_, c_ in cv.items()))
    if mult == 2:
        case("PRE-V23", "next unit after a lucky escape, covariance times 4, true spread twice the table's", cv["4"], 0.90, 0.02, "", "abs", "fit")

# ==================================================================== PRE-M3 what the crew finds after a firing
head("PRE-V24  What an inspection teaches about wear")
# natural logarithms: type spread 0.30, half of it with the conditions; unit 0.20; hidden part of a look in place 0.20, bias of a teardown 0.02; each look 0.05
tw, uw, hw, cw, lw = 0.30, 0.20, 0.20, 0.02, 0.05
qw, z9 = tw**2 + uw**2, norm.ppf(0.995)
show("nothing found: used, second firing, first of another engine, 99%", *(f"{v_:.3f}+-{z9 * math.sqrt(qw) * v_:.3f}" for v_ in (0.215, 0.43, 0.215)))
for lab, b_ in (("in place", hw), ("taken apart", cw)):
    Sw = qw + b_**2 + lw**2; d_ = math.log(0.50 / 0.215); f_, s_ = math.exp(qw / Sw * d_), math.sqrt(qw - qw**2 / Sw)
    g_, sg = math.exp(tw**2 / Sw * d_), math.sqrt(tw**2 - tw**4 / Sw + uw**2)
    show(f"0.50 read for 0.215 {lab}: the same three", *(f"{v_:.3f}+-{z9 * q_ * v_:.3f}" for v_, q_ in ((0.215 * f_, s_), (0.43 * f_, s_), (0.215 * g_, sg))))
    show("   end of the 90% range in which that reading was expected", 0.215 * math.exp(Z90 * math.sqrt(Sw)))
# state: type part common to all conditions, type part at conditions A and at B one length away, unit 1, unit 2, hidden part of unit 1 or bias of the Site
rg = np.random.default_rng(24); NW = 400_000; cAB = math.exp(-0.5)
hA, hB, hN, hH = (np.array(v_, float) for v_ in ([1, 1, 0, 1, 0, 0], [1, 0, 1, 1, 0, 0], [1, 1, 0, 0, 1, 0], [0, 0, 0, 0, 0, 1]))


def used(x, fir):
    """Logarithm of the wear after the firings [(count, row)], and its row: the mean of the rows by share."""
    parts = np.stack([n_ * np.exp(x @ h_) for n_, h_ in fir], -1); tot = parts.sum(-1)
    return np.log(tot), (parts / tot[..., None]) @ np.stack([h_ for _, h_ in fir])


def wear_cov(m, P, x, fir):
    c_, r_ = used(m, fir); s_ = np.sqrt(np.einsum("ni,nij,nj->n", r_, P, r_))
    return float((np.abs(used(x, fir)[0] - c_) <= Z90 * s_).mean())


def campaign(looks, b_, always):
    """Truth, belief after the looks, one after each firing at A and B in turn, and which engines had a finding at each look."""
    P0 = np.diag([0.75 * tw**2, 0.25 * tw**2, 0.25 * tw**2, uw**2, uw**2, b_**2]); P0[1, 2] = P0[2, 1] = 0.25 * tw**2 * cAB
    x = rg.standard_normal((NW, 6)) @ np.linalg.cholesky(P0).T
    m, P, fir, hits = np.zeros((NW, 6)), np.broadcast_to(P0, (NW, 6, 6)).copy(), [], []
    for k_ in range(looks):
        fir = fir + [(0.70, hB) if k_ % 2 else (0.215, hA)]
        lnD, r_ = used(m, fir); h_ = r_ + hH; d_ = used(x, fir)[0] + x @ hH + lw * rg.standard_normal(NW) - lnD - m @ hH
        hit = d_ > Z90 * np.sqrt(np.einsum("ni,nij,nj->n", h_, P, h_) + lw**2); on = hit | always; hits.append(hit)
        m[on], P[on] = update(m[on], P[on], h_[on][:, None, :], (d_ + np.einsum("ni,ni->n", h_, m))[on][:, None], np.array([[lw**2]]))
    return x, m, P, fir, np.array(hits)


for looks in (1, 5):
    xw, mw, Pw, fw, hits = campaign(looks, hw, False); ever = hits.any(0); nxt = fw + [(0.215, hA)]
    show(f"{looks} firings, each inspected in place: engines with a finding; new at each look", float(ever.mean()), *(f"{100 * h_.mean():.1f}%" for h_ in hits))
    if looks == 1:
        case("PRE-V24", "sound engines on which the first look finds more wear than expected", float(ever.mean()), 0.05, 0.005, "", "abs", "calibration")
    show("   all engines: wear after one more firing inside its 90% range; another engine's first", wear_cov(mw, Pw, xw, nxt), wear_cov(mw, Pw, xw, [(0.215, hN)]))
    case("PRE-V24", f"wear after one more firing, engines with a finding in {looks} looks, coverage", wear_cov(mw[ever], Pw[ever], xw[ever], nxt), 0.90, 0.01, "", "abs", "calibration")
    if looks == 5:
        case("PRE-V24", "wear after one more firing, all engines after 5 looks, coverage", wear_cov(mw, Pw, xw, nxt), (0.90, 1), 0, "", "range", "calibration")
xw, mw, Pw, fw, hits = campaign(1, cw, True)
case("PRE-V24", "first firing of another engine after one was taken apart, coverage", wear_cov(mw, Pw, xw, [(0.215, hN)]), 0.90, 0.01, "", "abs", "calibration")

head("PRE-V25  A firing on the stand: how many rehearsal runs, and the drawn band")
# The engine of the first static firing on its stand for 30 s, by the equations of PRP-M7. The rated values are those of docs/simulation/missions/
# first-static-firing.md and of the Bench's figures. Uncertain, in this order: thrust, specific impulse and heat into the wall (type that has flown,
# and unit), injector drop, pump efficiency, mixture trim, spool time, shutdown time, oxygen and alcohol temperature in K, the two tank pressures and the two loads.
SF = np.array([math.hypot(.02, .007), math.hypot(.01, .005), math.hypot(.05, .03), .05, .01, .015, .05, .05, .7, 5., .02, .02, .003, .003]); NF = len(SF)
TCUT, TEND = 30.0, 34.5                                 # cutoff command, and the end of the calculation, s


def burn(x):
    """Many firings at once. x (runs, 14). Traces over time: chamber pressure over rated, thrust, both flows, both inlets, what is left in both tanks, shaft speed."""
    f, i, heat, drop, eff, trim, spool, shut, dTo, dTa, po, pa, lo, la = np.asarray(x, float).T
    ro, ra = 1 - .0042 * dTo, 1 - .0010 * dTa; rho = .5 * (ro + ra)               # density of oxygen and alcohol over rated
    K, tau, w, flow, mr = .63 + .25 * drop, .35 * (1 + spool), 1 + shut, (1 + f) / (1 + i), 1.30 * (1 + trim) * np.sqrt(ro / ra)
    wo, wa = 44.96 * flow * mr / (1 + mr), 44.96 * flow / (1 + mr); T = np.r_[np.arange(0, 300) * .01, 3 + np.arange(0, 270) * .1, TCUT + np.arange(0, 451) * .01]

    def rate(t, E, uo, ua):
        a = t - .3; o = al = min(1., max(0., a / .4)); u = min(1., max(0., (a - .3) / .5))
        if t > TCUT:                                    # the shutdown of the first engine; its spread stretches the valves' times
            b = (t - TCUT) / w; o, al, u = np.clip(1 - (b - .2) / 2.9, 0, 1), np.clip(1 - (b - .3) / 2.9, 0, 1), np.clip(1 - b / 1.2, 0, 1)
        um = np.minimum(o, al) if t <= TCUT else .5 * (o + al)
        pio, pia = 2.4e5 * (1 + po) + .28e5 * ro - .16e5 * uo / 1510, 2.2e5 * (1 + pa) + .21e5 * ra - .13e5 * ua / 1162        # the level falls as propellant is used
        pin = .03 + .5 * (pio + pia - 2 * 2.57e5) / 16e5; A = K / np.maximum(um, 1e-3)**2 + .4 / rho         # head goes with speed squared and volume flow squared
        m = np.where(um < 1e-3, 0., (-1 + np.sqrt(1 + 4 * A * np.maximum(2 * rho * E + pin, 0))) / (2 * A)); z = m / rho / np.sqrt(np.maximum(E, 1e-6))
        load = m * (1.25 * E - .25 * (m / rho)**2) / (np.clip(2 * z - z * z, .3, 1) * (1 + eff))
        return 2 / tau * (1.02 * u * m * (m >= .05) + (.25 if .3 <= t < 1.3 else 0.) - load - .02 * E), m, pio, pia

    E, uo, ua, out = np.zeros(len(f)), 0., 0., []
    for n, t in enumerate(T):
        k, m, pio, pia = rate(t, E, uo, ua)
        out.append((m, np.maximum(0, (1 + f) * 112.1 * m - 18.3 * np.minimum(1, 3 * m)), wo * m, wa * m, pio, pia, 1560 * (1 + lo) - uo, 1200 * (1 + la) - ua, np.sqrt(E)))
        if n + 1 < len(T):
            dt = T[n + 1] - t; k2, m2, *_ = rate(t + dt / 2, np.maximum(0, E + dt / 2 * k), uo, ua)
            E = np.maximum(0, E + dt * k2); uo, ua = uo + dt * wo * m2, ua + dt * wa * m2
    y = np.array([np.broadcast_to(v, f.shape) for r_ in out for v in r_]).reshape(len(T), 9, -1)

    def cross(j, lev):                                  # time at which the pressure passes lev between samples j-1 and j
        a_, b_ = np.take_along_axis(y[:, 0], j[None] - 1, 0)[0], np.take_along_axis(y[:, 0], j[None], 0)[0]; return T[j - 1] + (lev - a_) / (b_ - a_) * (T[j] - T[j - 1])
    cut = int(np.searchsorted(T, TCUT)); t90 = cross((y[:cut, 0] >= .9).argmax(0), .9); t10 = cross(cut + (y[cut:, 0] < .1).argmax(0), .1)
    return dict(T=T, y=y, t90=t90, t10=t10, cut=cut, heat=heat, dTo=dTo)


def facts(o):
    """Thrust, chamber pressure and both flows at half time; throat wall and oxygen suction margin at cutoff; what is left; time to 90%; shutdown impulse."""
    y, c = o["y"], o["cut"]; h_, end = y[np.searchsorted(o["T"], 15.)], y[c]; m = end[0]
    B = .19 * (1 + o["heat"]) * m**.8; wall = (474 + 2750 * B) / (1 + B)                          # boiling holds the cold side at 474 K; 1% more heat is 3 K
    vapor = 1.013e5 * np.exp(820 * (1 / 90.2 - 1 / (90.2 + o["dTo"]))); need = .43e5 * (end[8]**2 * end[2] / 25.41)**(2 / 3); t_ = o["T"][c:]     # suction, PRP-M8
    return np.stack([h_[1], h_[0], h_[2], h_[3], wall, (end[4] - vapor) / need, y[-1, 6], y[-1, 7], o["t90"], np.trapezoid(y[c:, 0], t_, axis=0)], -1)


def traces(o, ns=32):
    """Everything at 32 points of each phase, lined up by event: first flow to 90%, on to the cutoff command, on to 10%. Then the two event times."""
    T, y = o["T"], o["y"]; fr = (np.arange(ns) + 1)[:, None] / ns; I = np.arange(y.shape[2]); cols = []
    for t1, t2 in ((.3, o["t90"]), (o["t90"], TCUT), (TCUT, o["t10"])):
        ts = t1 + (t2 - t1) * fr; j = np.clip(np.searchsorted(T, ts.ravel(), "right").reshape(ts.shape) - 1, 0, len(T) - 2); g = (ts - T[j]) / (T[j + 1] - T[j])
        cols += [((1 - g) * y[j, q, I] + g * y[j + 1, q, I]).T for q in range(9)]
    return np.concatenate(cols + [o["t90"][:, None], o["t10"][:, None]], 1)


CF, ZF = np.diag(SF**2), np.zeros(NF)
nom_ = facts(burn(ZF[None]))[0]
show("the firing at its mean: thrust kN, throat wall K, time to 90% s, shutdown impulse s", nom_[0], nom_[4], nom_[8], nom_[9])
ref_ = facts(burn(points(CF, ZF, "sobol", 16384))); qr = np.quantile(ref_, [.05, .95], axis=0); half_, cen_ = (qr[1] - qr[0]) / 2, (qr[1] + qr[0]) / 2
WE = {}
for kind, n, reps in (("random", 256, 16), ("sobol", 128, 16), ("sobol", 4096, 6), ("cubature", 2 * NF, 1)):
    ys_ = [facts(burn(points(CF, ZF, kind, n, 200 + s))) for s in range(reps)]
    we = np.array([Z90 * y_.std(0, ddof=0 if kind == "cubature" else 1) / half_ - 1 for y_ in ys_]); ce = np.array([(y_.mean(0) - cen_) / half_ for y_ in ys_])
    WE[kind, n] = float(np.sqrt((we**2).mean())); show(f"{kind} {n}: rms error over ten values, of width and of center in half widths", f"{100*WE[kind, n]:.1f}%", f"{100*np.sqrt((ce**2).mean()):.1f}%")
    if n == 4096:
        pe = np.array([np.subtract(*np.quantile(y_, [.95, .05], axis=0)) / 2 / half_ - 1 for y_ in ys_]); show("   the same width from their 5th to their 95th percentile, over all sets, and in the worst set", f"{100*np.sqrt((pe**2).mean()):.1f}%", f"{100*np.sqrt((pe**2).mean(1)).max():.1f}%")
case("PRE-V25", f"a firing: width error of {2*NF} cubature runs against 16,384, limit 3%", WE["cubature", 2 * NF], (0, 0.03), 0, "", "range")
case("PRE-V25", "a firing: width error of 128 Sobol runs against 16,384, limit 5%", WE["sobol", 128], (0, 0.05), 0, "", "range")
Yf = traces(burn(points(CF, ZF, "cubature"))); cf = Yf.mean(0); Df = (Yf - cf) / math.sqrt(2 * NF); sf = np.sqrt((Df**2).sum(0)); on = sf > 1e-7 * np.maximum(1, np.abs(cf))
f99 = float(np.quantile(joint_draws(Df[None][:, :, on]), .99)); zf = np.abs(traces(burn(np.random.default_rng(5).standard_normal((4096, NF)) * SF)) - cf)[:, on] / sf[on]
show(f"healthy firings of 4,096 wholly inside the drawn band, {on.sum()} values; its factor; mean coverage of the moment band", f"{100*(zf.max(1) <= f99).mean():.1f}%", f99, f"{100*(zf <= Z90).mean():.1f}%")

head("Summary")
bad = [r_ for r_ in results if not r_[4]]
fits = sum(r_[5] == "fit" and r_[4] for r_ in results)
print(f"{len(results)} comparisons, {len(results) - len(bad) - fits} pass, {len(bad)} miss, {fits} fit")
for c_ in ("analytic", "calibration", "bookkeeping"):
    print(f"   {c_}: {sum(r_[5] == c_ for r_ in results)}, pass {sum(r_[5] == c_ and r_[4] for r_ in results)}")
for r_ in bad:
    print("   MISS", r_[0], r_[1], r_[2], r_[3])
print(f"run time {time.time() - T0:.0f} s")
