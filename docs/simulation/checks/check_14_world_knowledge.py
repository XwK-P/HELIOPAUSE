"""Evidence for docs/simulation/14-world-knowledge.md.

This is design evidence, not game code, and nothing in the game may import it.
It implements the estimate forms, the update rule, the instrument models and the
anomaly test of document 14 (identifiers WLD-M1 to WLD-M10), reproduces every
worked number in the document and runs every validation case marked "checked"
(WLD-V..). Python standard library and numpy only, under 90 seconds.
Every random stream has a fixed seed, so the output repeats exactly.

For each case it prints the identifier, computed value, published or exact value,
error, and PASS or MISS against the stated tolerance. FIT marks a case whose input
or tolerance was chosen after the answer was known, or whose inputs helped to set the
rule under test. A FIT is never counted as a pass. A two-sided limit on a share is the
central 95% range of the binomial count.
"""
import math
import time
import numpy as np

T_START = time.time()
RES = []
RU = 8.314462618
GM_MARS, R_MARS = 4.282837362e13, 3389.5e3
GMS = 1.32712440041279e11            # km3/s2
AU = 149597870.7                     # km
DAY = 86400.0
G0 = 9.80665
RAD = math.radians
W_D, K_D, S_INF = 0.70, 7.0, 1.5      # WLD-M2: weight of doubt, widening factor, least ln-spread for an inferred quantity


def case(cid, what, got, pub, tol, unit="", rel=True, note=""):
    err = (got - pub) / abs(pub) if rel else got - pub
    ok = abs(err) <= tol
    RES.append((cid, what, "PASS" if ok else "MISS"))
    e, t = (f"{100*err:+.3g}%", f"{100*tol:g}%") if rel else (f"{err:+.3g}", f"{tol:g}")
    print(f"{cid:8s} {what:62s} computed {got:11.5g} published {pub:11.5g} {unit:7s} error {e:>9s} tol {t:>6s} {'PASS' if ok else 'MISS'} {note}")


def within(cid, what, got, lo, hi, unit="", note="", fit=False):
    ok = lo <= got <= hi
    out = "FIT" if fit else "PASS" if ok else "MISS"
    RES.append((cid, what, out))
    print(f"{cid:8s} {what:62s} computed {got:11.5g} required  {lo:g} to {hi:g} {unit} {out} {note}")


def info(t): print("         " + t)
def head(t): print(f"\n== {t}  [{time.time()-T_START:.1f} s]")
def Phi(x): return 0.5 * math.erfc(-x / math.sqrt(2))


# ------------------------------------------------------------------------------ WLD-M2 scalar estimate
class Est:
    """Mixture of Gaussians over [q, b_1 .. b_K]. q is the quantity (or its natural log), b_k the
    persistent bias of instrument class k. comps: list of (weight, mean, sd). bias: sd of each class."""

    def __init__(s, comps, bias=()):
        n = 1 + len(bias)
        s.w = [c[0] for c in comps]
        s.m = [np.array([c[1]] + [0.0] * (n - 1)) for c in comps]
        s.P = [np.diag([c[2] ** 2] + [b * b for b in bias]).astype(float) for c in comps]

    def update(s, z, sd, k=None, g=1.0):
        """reading z = g*q + b_k + noise(sd)"""
        n = len(s.m[0])
        H = np.zeros(n)
        H[0] = g
        if k is not None:
            H[1 + k] = 1.0
        L = []
        for i in range(len(s.w)):
            nu = z - H @ s.m[i]
            S = H @ s.P[i] @ H + sd * sd
            K = s.P[i] @ H / S
            s.m[i] = s.m[i] + K * nu
            A = np.eye(n) - np.outer(K, H)
            s.P[i] = A @ s.P[i] @ A.T + np.outer(K, K) * sd * sd
            L.append(math.log(max(s.w[i], 1e-300)) - 0.5 * nu * nu / S - 0.5 * math.log(S))
        t = max(L)
        w = [math.exp(x - t) for x in L]
        s.w = [x / sum(w) for x in w]
        return s

    def predict(s, sd, k=None, g=1.0):
        """components of the predicted reading: (weight, mean, sd)"""
        n = len(s.m[0])
        H = np.zeros(n)
        H[0] = g
        if k is not None:
            H[1 + k] = 1.0
        return [(w, H @ m, math.sqrt(H @ P @ H + sd * sd)) for w, m, P in zip(s.w, s.m, s.P)]

    def comps(s): return [(w, m[0], math.sqrt(P[0, 0])) for w, m, P in zip(s.w, s.m, s.P)]
    def q(s, p): return quant(s.comps(), p)
    def cdf(s, x): return cdf(s.comps(), x)

    def mean_sd(s):
        c = s.comps()
        mu = sum(w * m for w, m, _ in c)
        return mu, math.sqrt(sum(w * (sd * sd + (m - mu) ** 2) for w, m, sd in c))


def cdf(c, x): return sum(w * Phi((x - m) / sd) for w, m, sd in c)


def quant(c, p):
    lo, hi = min(m - 12 * s for _, m, s in c), max(m + 12 * s for _, m, s in c)
    for _ in range(80):
        x = 0.5 * (lo + hi)
        lo, hi = (x, hi) if cdf(c, x) < p else (lo, x)
    return 0.5 * (lo + hi)


def pval(c, x):
    F = cdf(c, x)
    return 2 * min(F, sum(w * Phi(-(x - m) / s) for w, m, s in c))


# ------------------------------------------------------------------------------ WLD-V1..V4 the update rule itself
head("WLD-M2 update rule")
rng = np.random.default_rng(14)
# V1: exact Bayes on a grid against the mixture filter, two components, one biased instrument
c0 = [(1 - W_D, math.log(85.0), 0.047), (W_D, math.log(85.0), S_INF)]
e = Est(c0, bias=(0.10,)).update(math.log(5.0), 0.15, 0)
x = np.linspace(-6, 12, 720001)
pr = sum(w * np.exp(-0.5 * ((x - m) / s) ** 2) / s for w, m, s in c0)
po = pr * np.exp(-0.5 * (x - math.log(5.0)) ** 2 / (0.10 ** 2 + 0.15 ** 2))
F = np.cumsum(po)
F /= F[-1]
case("WLD-V1", "5% quantile of ln p after one reading, filter against grid", e.q(.05), float(np.interp(.05, F, x)), 1e-4, rel=False)
case("WLD-V1", "95% quantile", e.q(.95), float(np.interp(.95, F, x)), 1e-4, rel=False)
# V2: repeating the same instrument stops helping at its bias
P0, B, R = S_INF, 0.10, 0.15
e = Est([(1.0, 0.0, P0)], bias=(B,))
zz = rng.normal(0.3, R, 400)
for z in zz:
    e.update(z, R, 0)
case("WLD-V2", "sd after 400 readings by one instrument class", e.comps()[0][2], math.sqrt(1 / (1 / P0**2 + 1 / (B**2 + R**2 / 400))), 1e-9)
info(f"sd after 1, 4, 16, 400 readings: " + ", ".join(f"{math.sqrt(1/(1/P0**2+1/(B**2+R**2/n))):.3f}" for n in (1, 4, 16, 400)) + f"; a second class with the same errors after that: {math.sqrt(1/(1/P0**2+2/(B**2+R**2/400))):.3f}")
# V3: order does not matter
seq = [(math.log(25.), .6, 0), (math.log(5.), .16, 1), (math.log(7.), .20, 1), (math.log(6.2), .05, 2)]
a, b = Est(c0, bias=(.3, .1, .05)), Est(c0, bias=(.3, .1, .05))
for z, s, k in seq: a.update(z, s, k)
for z, s, k in seq[::-1]: b.update(z, s, k)
case("WLD-V3", "median, four readings forward against backward", a.q(.5), b.q(.5), 1e-9, rel=False)
# V4: coverage when truth really is drawn from the prior and the biases
hit = n = 0
for t in range(4000):
    i = rng.random() < 1 - W_D
    q = math.log(85.) + (0.047 if i else S_INF) * rng.standard_normal()
    bb = [.3 * rng.standard_normal(), .1 * rng.standard_normal()]
    e = Est(c0, bias=(.3, .1))
    for k, s in ((0, .5), (1, .15), (1, .15)):
        e.update(q + bb[k] + s * rng.standard_normal(), s, k)
    hit += .05 <= e.cdf(q) <= .95
    n += 1
case("WLD-V4", "share of 4,000 synthetic campaigns with truth inside the 90% band", hit / n, .90, .015, rel=False)

# ------------------------------------------------------------------------------ WLD-M4 profile, WLD-M8 landing prediction
head("WLD-M4 and WLD-M8  a Mars entry planned on four levels of knowledge")
DZ = 5e3
Z = np.arange(-5e3, 130.1e3, DZ)
dzf = 500.0
zf = np.arange(-5e3, 130.1e3, dzf)
KN = np.round((Z - zf[0]) / dzf).astype(int)
I0 = int(round(-zf[0] / dzf))
# truth: temperature nodes and molar mass of AER-M3 in document 04, surface pressure 6.0 mbar at 0 km
MZ = np.array([-8, 0, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 150.]) * 1e3
MT = np.array([234, 214, 210, 205, 188.3, 175, 162.4, 152.2, 144.2, 139.5, 139, 139, 139, 139, 136, 190.])


def hydro(p0, Tz, M):
    """surface pressure (N,), temperature on the fine grid (N, nf), molar mass (N,) -> ln density at the knots"""
    f = GM_MARS / (R_MARS + zf) ** 2 * M[:, None] * 1e-3 / (RU * Tz)
    I = np.concatenate([np.zeros((len(p0), 1)), np.cumsum(.5 * (f[:, 1:] + f[:, :-1]) * dzf, 1)], 1)
    I -= I[:, I0:I0 + 1]
    return (np.log(p0)[:, None] - I + np.log(M[:, None] * 1e-3 / (RU * Tz)))[:, KN]


TRUE = hydro(np.array([600.0]), np.interp(zf, MZ, MT)[None], np.array([43.49]))[0]


def prior_draws(n, doubt):
    N = rng.standard_normal
    if not doubt:   # as published
        p, M = 8500 * np.exp(.047 * N(n)), 28.2 + .3 * N(n)
        T, L, Tm = 230 + 10 * N(n), 3.7e-3 * np.exp(.2 * N(n)), 170 + 15 * N(n)
    else:           # method in doubt
        p, M = 8500 * np.exp(S_INF * N(n)), 28 + 16 * rng.random(n)
        T, L, Tm = 230 + 15 * N(n), 3.7e-3 * np.exp(.35 * N(n)), 160 + 25 * N(n)
    return hydro(p, np.maximum(T[:, None] - L[:, None] * zf, np.maximum(Tm, 100)[:, None]), M)


class Profile:
    """ln density at the knots: mixture of multivariate normals. Correlated errors of an instrument
    enter as a full covariance R, so a scale error common to a whole profile stays common."""

    def __init__(s):
        s.w, s.m, s.P, s.D = [1 - W_D, W_D], [], [], D0.copy()
        for d in (False, True):
            X = prior_draws(20000, d)
            s.m.append(X.mean(0))
            s.P.append(np.cov(X.T) + 1e-6 * np.eye(len(Z)))

    def update(s, z, idx, R):
        L = []
        for i in range(len(s.w)):
            S = s.P[i][np.ix_(idx, idx)] + R
            nu = z - s.m[i][idx]
            Si = np.linalg.inv(S)
            K = s.P[i][:, idx] @ Si
            s.m[i] = s.m[i] + K @ nu
            s.P[i] = s.P[i] - K @ S @ K.T
            s.P[i] = .5 * (s.P[i] + s.P[i].T)
            L.append(math.log(max(s.w[i], 1e-300)) - .5 * nu @ Si @ nu - .5 * np.linalg.slogdet(S)[1])
        t = max(L)
        w = np.exp(np.array(L) - t)
        s.w = list(w / w.sum())

    def draw(s, n):
        """n profiles for one flight: belief plus the natural day-to-day spread the agency allows for"""
        k = rng.random(n) < s.w[0]
        X = np.empty((n, len(Z)))
        for i, sel in enumerate((k, ~k)):
            c = np.linalg.cholesky(s.P[i] + 1e-9 * np.eye(len(Z)))
            X[sel] = s.m[i] + rng.standard_normal((sel.sum(), len(Z))) @ c.T
        return X + rng.standard_normal((n, len(Z))) @ np.linalg.cholesky(s.D).T, k


def gpcov(sd, l, common=0.0, z=Z):
    """covariance of a profile error: sd at each knot, correlation length l, plus a common scale error"""
    sd = np.broadcast_to(sd, z.shape)
    return np.outer(sd, sd) * np.exp(-np.abs(z[:, None] - z[None]) / l) + common ** 2 + 1e-9 * np.eye(len(z))


def entry(lnr, V0, gam, beta, dt=.25, h0=125e3, Mt=2.0, a=215.0):
    """batched planar ballistic entry over a non-rotating sphere, RK4. Stops at Mach Mt, ground or skip-out."""
    N = lnr.shape[0]
    h, V, g = np.full(N, h0), np.full(N, float(V0)), np.broadcast_to(gam, (N,)).astype(float).copy()
    s, gm, st = np.zeros(N), np.zeros(N), np.zeros(N, int)
    act = np.arange(N)
    out = np.zeros((N, 2))

    def f(h, V, g, ln, j):
        x = (h - Z[0]) / DZ
        i = np.clip(x.astype(int), 0, len(Z) - 2)
        w = x - i
        D = .5 * np.exp(ln[j, i] * (1 - w) + ln[j, i + 1] * w) * V * V / beta
        r = R_MARS + h
        gg = GM_MARS / (r * r)
        return V * np.sin(g), -D - gg * np.sin(g), (V / r - gg / V) * np.cos(g), V * np.cos(g) * R_MARS / r, D
    ln = lnr
    for _ in range(int(1500 / dt)):
        j = np.arange(len(act))
        k1 = f(h, V, g, ln, j)
        k2 = f(h + dt/2*k1[0], V + dt/2*k1[1], g + dt/2*k1[2], ln, j)
        k3 = f(h + dt/2*k2[0], V + dt/2*k2[1], g + dt/2*k2[2], ln, j)
        k4 = f(h + dt*k3[0], V + dt*k3[1], g + dt*k3[2], ln, j)
        d = [(k1[q] + 2*k2[q] + 2*k3[q] + k4[q]) / 6 * dt for q in range(4)]
        gm[act] = np.maximum(gm[act], k1[4] / G0)
        V1, h1 = V + d[1], h + d[0]
        done = np.where(V1 < Mt * a, 1, np.where(h1 <= 0, 2, np.where(h1 > h0 + 1e3, 3, 0)))
        fr = np.clip(np.where(done == 1, (V - Mt * a) / np.maximum(V - V1, 1e-9), np.where(done == 2, h / np.maximum(h - h1, 1e-9), 1)), 0, 1)
        fin = done > 0
        if fin.any():
            out[act[fin], 0] = (h + fr * d[0])[fin]
            out[act[fin], 1] = (s + fr * d[3])[fin]
            st[act[fin]] = done[fin]
        k = ~fin
        h, V, g, s, act, ln = h1[k], V1[k], (g + d[2])[k], (s + d[3])[k], act[k], ln[k]
        if not len(act):
            break
    return dict(h=out[:, 0], s=out[:, 1], g=gm, st=st)


V_E, G_E, BETA, H_MIN = 6000.0, 13.0, 80.0, 5e3
CDS_M = None


def edges(X, angs):
    """steep and shallow corridor edge for each density profile, degrees"""
    n, m = len(X), len(angs)
    r = entry(np.repeat(X, m, 0), V_E, -np.radians(np.tile(angs, n)), BETA, dt=.5)
    st, h = r["st"].reshape(n, m), r["h"].reshape(n, m)
    ok_h = (st == 1) & (h >= H_MIN)
    cap = st != 3
    sh = np.array([angs[np.argmax(c)] if c.any() else np.nan for c in cap])
    steep = np.empty(n)
    for i in range(n):
        j = np.nonzero(ok_h[i])[0]
        if not len(j):
            steep[i] = sh[i]
            continue
        j = j[-1]
        if j == m - 1:
            steep[i] = angs[-1]
        else:
            h1 = h[i, j + 1] if st[i, j + 1] == 1 else 0.0
            steep[i] = angs[j] + (angs[j + 1] - angs[j]) * (h[i, j] - H_MIN) / max(h[i, j] - h1, 1.0)
    return sh, steep


ANG = np.concatenate([np.arange(7, 20, .25), np.arange(20, 91, 2.5)])
t_sh, t_st = (v[0] for v in edges(TRUE[None], ANG))
t1 = entry(TRUE[None], V_E, -RAD(G_E), BETA)
rho_true = math.exp(TRUE[1])
rho51 = math.exp(prior_draws(4000, False).mean(0)[1])
v_td = lambda r: 8.0 * np.sqrt(rho51 / r)          # parachute sized for 8 m/s in the 1951 air
info(f"vehicle: ballistic, {BETA:.0f} kg/m2, {V_E:.0f} m/s and {G_E:.0f} deg below horizontal at 125 km; parachute opens at Mach 2, needs {H_MIN/1e3:.0f} km, sized for 8 m/s at {rho51:.4f} kg/m3")
info(f"truth: surface density {rho_true:.4f} kg/m3, Mach 2 at {t1['h'][0]/1e3:.1f} km and {t1['s'][0]/1e3:.0f} km downrange, peak {t1['g'][0]:.1f} g, touchdown {v_td(rho_true):.1f} m/s, corridor {t_sh:.2f} to {t_st:.1f} deg")


D0 = gpcov(np.interp(Z, [0, 30e3, 100e3], [.05, .10, .25]), 15e3, common=.20)      # spread assumed before it is measured (Tuned)
NU_D = 10.0                                                                          # weight of that assumption, in days (Tuned)
REAL_DAY = gpcov(np.interp(Z, [0, 30e3, 100e3], [.02, .05, .20]), 15e3, common=.10)  # what the truth does in this test (Tuned)
C_REAL = np.linalg.cholesky(REAL_DAY)
LOW, UP = np.arange(1, 8), np.arange(1, 22)       # knots 0 to 30 km, 0 to 100 km


def measure(pf, stage, r):
    """one mission's data: truth of that day + persistent bias + noise, then the updates of WLD-M4 and WLD-M5"""
    dy = lambda: TRUE + C_REAL @ r.standard_normal(len(Z))
    if stage == 1:      # radio occultation on a flyby
        z = dy()[LOW] + .10 * r.standard_normal() + .05 * r.standard_normal(len(LOW))
        pf.update(z, LOW, .05**2 * np.eye(len(LOW)) + .10**2 + pf.D[np.ix_(LOW, LOW)])
    if stage == 2:      # entry probe: decelerometer above, pressure and temperature below
        z = dy()[UP] + .03 * r.standard_normal() + .03 * r.standard_normal(len(UP))
        pf.update(z, UP, .03**2 * np.eye(len(UP)) + .03**2 + pf.D[np.ix_(UP, UP)])
    if stage == 3:      # orbital sounding tied to surface pressure, profiles on 200 independent days
        n = 200
        Y = TRUE + r.standard_normal((n, len(Z))) @ C_REAL.T + .02 * r.standard_normal() + .02 * r.standard_normal((n, len(Z)))
        S = (Y - Y.mean(0)).T @ (Y - Y.mean(0))      # includes the instrument noise; left in, since taking it out can make D indefinite
        pf.D = (NU_D * pf.D + S) / (NU_D + n - 1)
        pf.update(Y.mean(0)[UP], UP, (.02**2 * np.eye(len(UP)) + pf.D[np.ix_(UP, UP)]) / n + .02**2)


NAMES = ("1951 belief", "after one flyby occultation", "after one entry probe", "after years in orbit")
pf, r1 = Profile(), np.random.default_rng(1951)
TAB = []
for st in range(4):
    if st:
        measure(pf, st, r1)
    X, k = pf.draw(4000)
    r = entry(X, V_E, -RAD(G_E), BETA)
    hq, sq = np.percentile(r["h"], [5, 50, 95]) / 1e3, np.percentile(r["s"], [5, 50, 95]) / 1e3
    rq = np.exp(np.percentile(X[:, 1], [5, 50, 95]))
    vq = v_td(rq)[::-1]
    sh, sp = edges(X[:160], ANG)
    gn = RAD(G_E) + RAD(.2) * rng.standard_normal(len(X))              # navigation: 0.2 deg in angle, 10 km sideways (Tuned)
    rn = entry(X, V_E, -gn, BETA)
    pts = np.stack([rn["s"] / 1e3, 10 * rng.standard_normal(len(X))], 1)
    for nm, sel in (("as published", k), ("method in doubt", ~k)):
        if sel.mean() < .05:
            continue
        q_ = pts[sel & (rn["st"] < 3)]
        c_ = np.cov(q_.T)
        d_ = q_ - q_.mean(0)
        inn = np.mean(np.einsum("ij,jk,ik->i", d_, np.linalg.inv(c_), d_) < 4.605)
        a_ = np.sqrt(4.605 * np.linalg.eigvalsh(c_))[::-1]
        info(f"{'':28s} 90% landing region, {nm} ({100*sel.mean():.0f}%): center {q_.mean(0)[0]:.0f} km downrange, {2*a_[0]:.0f} by {2*a_[1]:.0f} km, holds {100*inn:.0f}% of the runs")
    TAB.append((st, hq, sq, vq, np.percentile(sh, [5, 95]), np.percentile(sp, [5, 95]), pf.w[0]))
    info(f"{NAMES[st]:28s} density at 0 km {rq[1]:.4f} ({rq[0]:.4f} to {rq[2]:.4f}); Mach 2 at {hq[1]:.1f} km ({hq[0]:.1f} to {hq[2]:.1f}); downrange {sq[1]:.0f} km ({sq[0]:.0f} to {sq[2]:.0f}); touchdown {vq[1]:.1f} m/s ({vq[0]:.1f} to {vq[2]:.1f}); weight as published {pf.w[0]:.2g}")
    info(f"{'':28s} shallow edge {np.percentile(sh,5):.2f} to {np.percentile(sh,95):.2f} deg, steep edge {np.percentile(sp,5):.1f} to {np.percentile(sp,95):.1f} deg")
for st in (1, 2, 3):
    t = TAB[st]
    within("WLD-V5", f"true Mach 2 height inside the 90% band, {NAMES[st]}", t1["h"][0] / 1e3, t[1][0], t[1][2], "km")
t = TAB[0]
info(f"with the 1951 belief the truth is outside the 90% band: height {t1['h'][0]/1e3:.1f} km against {t[1][0]:.1f} to {t[1][2]:.1f} km")

# ------------------------------------------------------------------------------ WLD-V6 coverage over many campaigns
NC = 160
head(f"WLD-V6  the same three missions flown in {NC} campaigns with different seeds")
cnt = np.zeros(4)
hand = 0
D_HAND = gpcov(np.interp(Z, [0, 30e3, 100e3], [.02, .05, .20]), 15e3, common=.04)
wid = np.zeros(4)
BASE = Profile()
for c in range(NC):
    r2 = np.random.default_rng(7000 + c)
    pf = Profile.__new__(Profile)
    pf.w, pf.m, pf.P, pf.D = list(BASE.w), [m.copy() for m in BASE.m], [P.copy() for P in BASE.P], D0.copy()
    for st in (1, 2, 3):
        measure(pf, st, r2)
        X, _ = pf.draw(120)
        flight = TRUE + C_REAL @ r2.standard_normal(len(Z))      # the day the vehicle actually arrives
        r = entry(np.vstack([X, flight]), V_E, -RAD(G_E), BETA, dt=.5)
        lo, hi = np.percentile(r["h"][:-1], [5, 95])
        cnt[st] += lo <= r["h"][-1] <= hi
        wid[st] += (hi - lo) / 1e3 / NC
    learned, pf.D = pf.D, D_HAND
    X, _ = pf.draw(120)
    pf.D = learned
    r = entry(np.vstack([X, flight]), V_E, -RAD(G_E), BETA, dt=.5)
    lo, hi = np.percentile(r["h"][:-1], [5, 95])
    hand += lo <= r["h"][-1] <= hi
def binom_range(n, p=.9, a=.025):
    """central range of a binomial count: smallest k with P(X <= k) >= a, and the same for 1 - a"""
    c = np.cumsum([math.comb(n, i) * p**i * (1 - p)**(n - i) for i in range(n + 1)])
    return int(np.searchsorted(c, a)), int(np.searchsorted(c, 1 - a))


k6 = binom_range(NC)
for st in (1, 2, 3):
    within("WLD-V6", f"flights inside the predicted 90% band, {NAMES[st]}", cnt[st] / NC, k6[0] / NC, k6[1] / NC, "", f"mean band width {wid[st]:.1f} km (limits: central 95% of a 90% binomial, {NC} campaigns)")
info(f"same last stage, but with a day-to-day density spread of 4% at the ground set by hand instead of learned (truth 10%): {hand/NC:.3f} inside")

# ------------------------------------------------------------------------------ WLD-M5 natural variability
head("WLD-M5  learning how much a world varies")


def t95(nu, p=.95):
    """Student-t quantile by bisection on the numerically integrated density"""
    x = np.linspace(-60, 60, 240001)
    f = np.exp(-(nu + 1) / 2 * np.log1p(x * x / nu))
    F = np.cumsum(f)
    return float(np.interp(p, F / F[-1], x))


NU0, S0 = 3.0, .20
for n in (0, 1, 3, 10, 100):
    r3 = np.random.default_rng(5)
    inside = tot = 0
    med = []
    for t in range(3000):
        y = .10 * r3.standard_normal(n + 1) if n else .10 * r3.standard_normal(1)
        mu = 0.0
        ss = NU0 * S0**2 + float(((y[:-1] - y[:-1].mean())**2).sum() if n > 1 else 0.0)
        nu = NU0 + max(n - 1, 0)
        med.append(math.sqrt(ss / nu))
    info(f"visits on separate days {n:3d}: allowed day-to-day sd {np.median(med):.3f} (truth 0.100), 90% half-width {t95(NU0+max(n-1,0))*np.median(med):.3f}")

# ------------------------------------------------------------------------------ WLD-M3 the distance scale
head("WLD-M3  the astronomical unit and where a planet is")
EL = {'venus': ((0.72333566, 0.00677672, 3.39467605, 181.97909950, 131.60246718, 76.67984255), (0.00000390, -0.00004107, -0.00078890, 58517.81538729, 0.00268329, -0.27769418)),
      'earth': ((1.00000261, 0.01671123, -0.00001531, 100.46457166, 102.93768193, 0.0), (0.00000562, -0.00004392, -0.01294668, 35999.37244981, 0.32327364, 0.0)),
      'mars': ((1.52371034, 0.09339410, 1.84969142, -4.55343205, -23.94362959, 49.55953891), (0.00001847, 0.00007882, -0.00813131, 19140.30268499, 0.44441088, -0.29257343))}


def jd(y, m, d):
    a = (14 - m) // 12
    y2, m2 = y + 4800 - a, m + 12 * a - 3
    return d + (153 * m2 + 2) // 5 + 365 * y2 + y2 // 4 - y2 // 100 + y2 // 400 - 32045 - .5


def planet(b, JD):
    T = (JD - 2451545) / 36525
    a, e, I, L, w, O = [x + y * T for x, y in zip(*EL[b])]
    M = RAD((L - w) % 360)
    I, om, O = RAD(I), RAD(w - O), RAD(O)
    E = M
    for _ in range(30):
        E -= (E - e * math.sin(E) - M) / (1 - e * math.cos(E))
    n = math.sqrt(GMS / (a * AU)**3) / (1 - e * math.cos(E))
    b_ = a * math.sqrt(1 - e * e)
    p = np.array([a * (math.cos(E) - e), b_ * math.sin(E)]) * AU
    v = np.array([-a * math.sin(E), b_ * math.cos(E)]) * n * AU
    c, s = math.cos, math.sin
    Q = np.array([[c(om)*c(O)-s(om)*s(O)*c(I), -s(om)*c(O)-c(om)*s(O)*c(I)], [c(om)*s(O)+s(om)*c(O)*c(I), -s(om)*s(O)+c(om)*c(O)*c(I)], [s(om)*s(I), c(om)*s(I)]])
    return Q @ p, Q @ v


def stumpff(z):
    if z > 1e-6:
        s = math.sqrt(z)
        return (1 - math.cos(s)) / z, (s - math.sin(s)) / s**3
    if z < -1e-6:
        s = math.sqrt(-z)
        return (math.cosh(s) - 1) / -z, (math.sinh(s) - s) / s**3
    return .5 - z / 24, 1 / 6 - z / 120


def lambert(r1, r2, dt):
    a, b = np.linalg.norm(r1), np.linalg.norm(r2)
    th = math.acos(r1 @ r2 / a / b)
    if np.cross(r1, r2)[2] < 0:
        th = 2 * math.pi - th
    A = math.sin(th) * math.sqrt(a * b / (1 - math.cos(th)))
    lo, hi = -30., 4 * math.pi**2 - 1e-6
    for _ in range(200):
        z = .5 * (lo + hi)
        C, S = stumpff(z)
        y = a + b + A * (z * S - 1) / math.sqrt(C)
        t = -1 if y < 0 else ((y / C)**1.5 * S + A * math.sqrt(y)) / math.sqrt(GMS)
        lo, hi = (z, hi) if t < dt else (lo, z)
    return (r2 - (1 - y / a) * r1) / (A * math.sqrt(y / GMS))


def kepler(r, v, dt):
    r0 = np.linalg.norm(r)
    k = math.sqrt(GMS)
    vr, al = r @ v / r0, 2 / r0 - v @ v / GMS
    x = k * abs(al) * dt
    for _ in range(60):
        C, S = stumpff(al * x * x)
        F = r0 * vr / k * x * x * C + (1 - al * r0) * x**3 * S + r0 * x - k * dt
        dx = F / (r0 * vr / k * x * (1 - al * x * x * S) + (1 - al * r0) * x * x * C + r0)
        x -= dx
        if abs(dx) < 1e-9:
            break
    C, S = stumpff(al * x * x)
    return (1 - x * x / r0 * C) * r + (dt - x**3 / k * S) * v


RE_OLD = 6378.388
par = lambda p: RE_OLD / math.sin(RAD(p / 3600))
AU_SJ, AU_RABE = par(8.790), par(8.79835)
info(f"solar parallax 8.790 arcsec is {AU_SJ:,.0f} km, 8.79835 is {AU_RABE:,.0f} km (Earth radius {RE_OLD} km); truth {AU:,.0f} km is 8.794148 arcsec")
info(f"errors: Spencer Jones {AU_SJ-AU:+,.0f} km, Rabe {AU_RABE-AU:+,.0f} km")
for tgt, d0, d1, R in (("venus", jd(1962, 8, 27), jd(1962, 12, 14), 6051.8), ("mars", jd(1964, 11, 28), jd(1965, 7, 15), 3389.5)):
    (r1_, v1_), (r2_, _), (re_, _) = planet("earth", d0), planet(tgt, d1), planet("earth", d1)
    T = (d1 - d0) * DAY
    vi = lambert(r1_, r2_, T) - v1_
    D = np.linalg.norm(r2_ - re_)
    for nm, a in (("Spencer Jones", AU_SJ), ("Rabe", AU_RABE), ("radar 1961, 500 km error", AU + 500)):
        f = a / AU - 1
        miss = np.linalg.norm(kepler(r1_, v1_ + vi * (1 + f), T) - r2_)
        info(f"{tgt:5s} {d1-d0:.0f} days, {nm:24s} departure speed wrong by {abs(f)*np.linalg.norm(vi)*1e3:.3f} m/s, miss {miss:9,.0f} km = {miss/R:5.1f} radii; range to the planet on arrival wrong by {abs(f)*D:9,.0f} km")

# ------------------------------------------------------------------------------ WLD-M1 how far off published errors were
head("WLD-M1  published errors against the truth known today")
PE = 1.4826                 # a probable error times this is a standard deviation
S_ = 132712440041.279       # GM of the Sun over GM of the body, constants.md
CLAIM = [  # name, value, published error, is it a probable error, truth
    ("solar parallax, Spencer Jones 1941, arcsec", 8.790, .001, True, 8.794148),
    ("solar parallax, Rabe 1950, arcsec", 8.79835, .00039, True, 8.794148),
    ("Sun/Mercury mass, Rabe 1950", 6120000, 43000, True, S_ / 22031.868551),
    ("Sun/Venus mass, Rabe 1950", 408645, 208, True, S_ / 324858.592),
    ("Sun/(Earth+Moon) mass, Rabe 1950", 328452, 43, True, S_ / 403503.235625),
    ("Sun/Mars mass, Rabe 1950", 3110000, 7700, True, S_ / 42828.375816),
    ("Sun/Saturn mass, Bessel 1833", 3501.6, 1.15, False, S_ / 37940584.8418),
    ("Sun/Saturn mass, Hill 1898", 3502.2, .79, False, S_ / 37940584.8418),
    ("Sun/Uranus mass, Hill 1898", 23239, 132, False, S_ / 5794556.4),
    ("Sun/Uranus mass, Harris 1950", 22934, 9, False, S_ / 5794556.4),
    ("Sun/Neptune mass, Newcomb 1874", 19700, 200, False, S_ / 6836527.10058),
    ("Sun/Neptune mass, Newcomb 1898", 19314, 33, False, S_ / 6836527.10058),
    ("Mars pressure, de Vaucouleurs, mbar", 85, 4, False, 6.36),
    ("Mars pressure, Kaplan and others 1964", 25, 15, False, 6.36),
    ("Mars pressure, Kaplan as revised by Cann 1965", 33, 30, False, 6.36),
    ("Mars pressure, Owen and Kuiper 1964", 17, 3, True, 6.36),
    ("Mars pressure, Hanst and Swan 1965", 56, 31, False, 6.36),
    ("Mars pressure, Evans 1965, pure CO2 case", 6, 3, False, 6.36),
]
zs = []
for nm, v, er, pe, tr in CLAIM:
    zz_ = (v - tr) / (er * (PE if pe else 1))
    zs.append(abs(zz_))
    info(f"{nm:44s} {v:>11,.6g} +/- {er:<8g} truth {tr:>11,.7g}  off by {abs(zz_):5.1f} published standard deviations")
zs = np.array(zs)
info(f"published 90% ranges that held the truth: {int((zs < 1.645).sum())} of {len(zs)}")


def fit_doubt(z):
    """maximum-likelihood weight and widening of the doubt component, on a grid"""
    best = (-1e9, 0, 0)
    for w in np.arange(.05, .96, .05):
        for k in np.exp(np.arange(math.log(2), math.log(60), .05)):
            L = np.log((1 - w) * np.exp(-z * z / 2) + w / k * np.exp(-z * z / 2 / k**2)).sum()
            best = max(best, (L, w, k))
    return best[1], best[2]


w_f, k_f = fit_doubt(zs)
info(f"FIT to all {len(zs)}: doubt weight {w_f:.2f}, widening factor {k_f:.1f}; the document uses {W_D:.2f} and {K_D:.0f}")
b_ = quant([(1 - W_D, 0., 1.), (W_D, 0., K_D)], .95)
info(f"with those two numbers a published 1-sigma error e becomes a 90% range of +/- {b_:.1f} e")
ins = 0
for i in range(len(zs)):
    w, k = fit_doubt(np.delete(zs, i))
    ins += zs[i] <= quant([(1 - w, 0., 1.), (w, 0., k)], .95)
within("WLD-V7a", f"truths inside the widened 90% range, each left out of its own fit, of {len(zs)}", ins, .75 * len(zs), len(zs), fit=True)

# claims published before 1951 that were not used to choose the two constants
OUT = [
    ("Sun/Venus mass, Newcomb 1895", 406650, 1400, False, S_ / 324858.592),
    ("Sun/Venus mass, Cowell 1906", 399000, 3600, False, S_ / 324858.592),
    ("Sun/Venus mass, Jones 1925", 412700, 1200, False, S_ / 324858.592),
    ("Sun/Venus mass, Fotheringham 1935", 408400, 700, False, S_ / 324858.592),
    ("Sun/Venus mass, Clemence 1943", 409300, 470, False, S_ / 324858.592),   # the scan prints 308 here and 470 against Rabe; 308 is Rabe's (208 probable)
    ("Sun/Venus mass, Brouwer 1950", 408000, 44, False, S_ / 324858.592),
    ("Sun/Mars mass, Hall 1878", 3093500, 5000, False, S_ / 42828.375816),
    ("Sun/Mars mass, van den Bosch 1927", 3088000, 7400, False, S_ / 42828.375816),
    ("Sun/Saturn mass, Gaillot 1913", 3499.8, 1.75, False, S_ / 37940584.8418),
    ("Sun/Saturn mass, van den Bosch 1927", 3496, 4.4, False, S_ / 37940584.8418),
    ("Sun/Saturn mass, Woltjer 1928", 3493, 4, False, S_ / 37940584.8418),
    ("Sun/Uranus mass, van den Bosch, Oberon", 22685, 31, False, S_ / 5794556.4),
    ("Sun/Uranus mass, van den Bosch, Titania", 22831, 25, False, S_ / 5794556.4),
    ("Sun/Uranus mass, van den Bosch, Umbriel", 22919, 255, False, S_ / 5794556.4),
    ("Sun/Uranus mass, van den Bosch, Ariel", 23073, 144, False, S_ / 5794556.4),
    ("Sun/Neptune mass, Gaillot 1910", 19094, 37, False, S_ / 6836527.10058),
    ("Sun/Neptune mass, Eichelberger 1926", 19176, 53, False, S_ / 6836527.10058),
    ("Earth/Moon mass, Rabe 1950", 81.375, .026, True, 398600.435507 / 4902.800118),
    ("Sun/Pluto mass, Nicholson and Mayall 1931", 350000, 50000, False, S_ / 975.5),
    ("Sun/Pluto mass, Wylie 1942", 330000, 59000, False, S_ / 975.5),
]
h90 = quant([(1 - W_D, 0., 1.), (W_D, 0., K_D)], .95)
n1 = n2 = 0
for nm, v, er, pe, tr in OUT:
    q_ = abs(v - tr) / (er * (PE if pe else 1))
    n1 += q_ <= 1.645
    n2 += q_ <= h90
    info(f"{nm:44s} {v:>11,.6g} +/- {er:<8g} truth {tr:>11,.7g}  off by {q_:7.1f} published standard deviations{'' if q_ <= h90 else '  OUTSIDE the widened range'}")
nn = len(OUT)
k_lo = next(k for k in range(nn + 1) if sum(math.comb(nn, i) * .9**i * .1**(nn - i) for i in range(k + 1)) >= .05)
info(f"published 90% ranges that held the truth: {n1} of {nn}")
within("WLD-V7b", f"claims not used in the fit, truth inside the widened 90% range, of {nn}", n2, k_lo, nn, note="(lower limit: 5% point of a 90% binomial)")

# the real sequence of published Mars pressures through the update rule (one sequence, also used for WLD-M10)
# classes: 0 telescope spectrum, 1 radio occultation, 2 rocket ultraviolet spectrum, 3 surface station
mars = Est([(1 - W_D, math.log(85.), .047), (W_D, math.log(85.), S_INF)], bias=(.6, .10, .3, .01))
out = lambda e: f"{math.exp(e.q(.05)):.1f} to {math.exp(e.q(.95)):.1f} mbar, median {math.exp(e.q(.5)):.1f}, weight as published {e.w[0]:.2g}"
MARS_LOG = {"1951": out(mars)}
info("Mars pressure, 1951: " + out(mars))
for nm, v, sd, k in (("Kaplan 25 +/- 15 (1964)", 25., .6, 0), ("Owen and Kuiper 17 +/- 3 probable (1964)", 17., .26, 0), ("Hanst and Swan 56 +/- 31 (1965)", 56., .55, 0), ("Evans 6 +/- 3, rocket (1965)", 6., .5, 2)):
    mars.update(math.log(v), sd, k)
    info(f"  then {nm}: " + out(mars))
    if nm.startswith("Owen"):
        MARS_LOG["1 January 1965"] = out(mars)
MARS_LOG["mid 1965, before the flyby"] = out(mars)
within("WLD-V7c", "true 6.36 mbar inside the 90% range before any flyby", mars.cdf(math.log(6.36)), .05, .95, "(as a cumulative probability)", fit=True)
mars.update(math.log(4.9), .16, 1)
info("  then the Mariner 4 occultation, 4.9 +/- 0.8: " + out(mars))
MARS_LOG["1 January 1966, Mariner 4"] = out(mars)
mars.update(math.log(6.0), .03, 3)
MARS_LOG["1977, two landers"] = out(mars)

# soil as two hypotheses
head("WLD-M2  lunar soil stiffness as two rival hypotheses")
soil = Est([(.6, math.log(8e5), .8), (.4, math.log(8e3), 1.2)], bias=(.3,))      # firm; meters of dust. Tuned
so = lambda e: f"{math.exp(e.q(.05)):.2g} to {math.exp(e.q(.95)):.2g} N/m3, weight of deep dust {e.w[1]:.2g}"
info("1951: " + so(soil))
soil.update(math.log(8.2e5) + .2, math.hypot(.405, .3), 0)
info("after one lander, factor 1.5 between spots and 30% instrument error: " + so(soil))

# six patterns for document 15
head("WLD-M4  the density uncertainty as a few patterns")
pf, r1 = Profile(), np.random.default_rng(1951)
for st in (1, 2, 3):
    measure(pf, st, r1)
    X, _ = pf.draw(20000)
    lam = np.linalg.eigvalsh(np.cov(X[:, 1:22].T))[::-1]
    info(f"{NAMES[st]:28s} share of ln-density variance from 0 to 100 km in the first 1, 3, 6 patterns: " + ", ".join(f"{100*lam[:k].sum()/lam.sum():.1f}%" for k in (1, 3, 6)))

# ------------------------------------------------------------------------------ WLD-M7 terrain between the map's points
head("WLD-M7  height error between map points")
for H in (.6, .8, .95):
    n = 65
    x = np.arange(n) / (n - 1)
    C = .5 * (x[:, None]**(2*H) + x[None]**(2*H) - np.abs(x[:, None] - x[None])**(2*H))
    Lc = np.linalg.cholesky(C + 1e-12 * np.eye(n))
    y = np.random.default_rng(3).standard_normal((20000, n)) @ Lc.T
    e_ = y - y[:, -1:] * x
    case("WLD-V10", f"rms height error of a straight map line, Hurst {H}, in units of the step", math.sqrt((e_**2).mean()), math.sqrt(2 / ((2*H+1) * (2*H+2)) - 1/6), .02)

# ------------------------------------------------------------------------------ WLD-M6 what tracking resolves
head("WLD-M6  gravity degree resolved by an orbiter, from altitude, tracking noise and time")
#        GM m3/s2, reference radius m, Kaula constant (Moon, Mars, Earth from document 01; Venus and Mercury from their field files)
GB = dict(Moon=(4902.8e9, 1738e3, 2.4e-4), Mars=(42828.4e9, 3396e3, 1.3e-4), Venus=(324858.6e9, 6051.8e3, 1.2e-5), Earth=(398600.4e9, 6378e3, 1.0e-5), Mercury=(22031.9e9, 2440e3, 4e-5))


def dv_deg(n, b, h):
    """rms line-of-sight speed change caused by the terms of degree n, m/s"""
    mu, R, K = GB[b]
    r = R + h
    return mu / R**2 * (n + 1) * K / n**2 * math.sqrt(2 * n + 1) * (R / r)**(n + 2) / (n * math.sqrt(mu / r**3))


def n_res(b, h, sv, days, dt):
    n = 2
    while n < 3000:
        ns = days * DAY / dt / (n + 1)**2
        if dv_deg(n, b, h) < sv / math.sqrt(max(ns, 1)):
            break
        n += 1
    return n - 1


for m, b, h, sv, days, dt, real in (("Lunar Prospector, 100 km", "Moon", 100e3, .3e-3, 240, 10, 100), ("GRAIL primary mission", "Moon", 55e3, 4e-7, 90, 5, 420),
                                    ("Mars Global Surveyor", "Mars", 400e3, 1e-4, 700, 10, 75), ("Mars Reconnaissance Orbiter", "Mars", 280e3, 1e-4, 2000, 10, 120),
                                    ("Magellan", "Venus", 250e3, 1e-4, 500, 10, 120)):
    case("WLD-V8", f"{m}: highest gravity degree", n_res(b, h, sv, days, dt), real, .10)
for b, h in (("Moon", 100e3), ("Mars", 300e3), ("Mercury", 400e3), ("Venus", 250e3)):
    info(f"one polar orbiter, {b}, {h/1e3:.0f} km, 0.1 mm/s, 10 s samples: degree resolved after 1, 30, 365 days: " + ", ".join(str(n_res(b, h, 1e-4, d, 10)) for d in (1, 30, 365)))

# ------------------------------------------------------------------------------ WLD-M9 readings outside the band
head("WLD-M9  how surprises announce themselves")
# false alarms and detection of the two-stage test
r4 = np.random.default_rng(99)
u = np.abs(r4.standard_normal((4000, 1000)))
Z3 = 3.2905                                        # two-sided 0.001
caut = (u > Z3)
two = caut[:, :-2].astype(int) + caut[:, 1:-1] + caut[:, 2:] >= 2
case("WLD-V9", "chance marks per 1,000 readings", caut.sum(1).mean(), 1.0, .10)
# a warning starts at a reading that is a mark and has a mark among the two before it: p (1 - (1 - p)^2)
P_W = 1e-3 * (1 - (1 - 1e-3)**2)
nw = nr = 0
for c_ in range(10):
    cu = r4.random(20_000_000) < 1e-3
    nw += int((cu[2:] & (cu[1:-1] | cu[:-2])).sum())
    nr += len(cu) - 2
case("WLD-V9", "false warnings (2 of 3) per million readings", 1e6 * nw / nr, 1e6 * P_W, .15, note="(tolerance: three standard deviations of the count)")
# belts: predicted cosmic-ray count against a counter that goes silent when flooded
n0, tau = 30.0, 100e-6
f_ = lambda n: n * math.exp(-n * tau)
info("Geiger counter with 100 us paralyzing dead time, true rate -> reading per s: " + ", ".join(f"{n:.0e} -> {f_(n):.3g}" for n in (30, 1e4, 1e5, 2e5)))
rs = lambda h, lo: math.sqrt(sum(dv_deg(n, "Moon", h)**2 for n in range(lo, 60)))
within("WLD-V11", "Lunar Orbiter speed residuals if only degree 2 is believed", rs(200e3, 3), 1e-4 * 10**2.5, 1e-4 * 10**3.5, "m/s", note="(published: three orders of magnitude above the usual 0.1 mm/s)")
info(f"that is {rs(200e3,3)/1e-4:.0f} times the usual 0.1 mm/s residual; at 100 km {rs(100e3,3):.2f} m/s")
info("counting limits, exp(+-1.645/sqrt(n+0.5)): " + "; ".join(f"{n} holes {math.exp(-1.645/math.sqrt(n+.5)):.2f} to {math.exp(1.645/math.sqrt(n+.5)):.2f}" for n in (5, 30)) + " (published: 0.48 to 1.8 and 0.77 to 1.25)")
info(f"false warnings per channel at one reading per 10 minutes: one per {1/(P_W*144*365.25):.1f} years")
# exposure before harm, from the belt table of document 08 (protons, L = 1.5, field equator, behind 1 g/cm2 of aluminum)
info(f"inner belt behind 1 g/cm2: {12.5/24:.2f} Gy per hour, so 1 Gy takes {1/(12.5/24):.1f} h of continuous stay")

# a held reading: WLD-M9 rule for readings far outside every explanation
r5 = np.random.default_rng(31)
hit = held = rst = 0
NT = 2000
for t in range(NT):
    q = 40.0 + 3 * r5.standard_normal()                      # the truth is 40 published sd away, and nobody knows
    b1, b2, s1, s2 = 1.0, 1.0, 1.0, 1.0
    z1, z2 = q + b1 * r5.standard_normal() + s1 * r5.standard_normal(), q + b2 * r5.standard_normal() + s2 * r5.standard_normal()
    e = Est([(.95, 0., 1.), (.05, 0., 3.)], bias=(b1, b2))
    if pval(e.predict(s1, 0), z1) < 1e-6:
        held += 1
        if pval(e.predict(s2, 1), z2) < 1e-6 and abs(z1 - z2) <= 3 * math.sqrt(b1**2 + s1**2 + b2**2 + s2**2):
            rst += 1
            e = Est([(1., z1, 3 * math.hypot(b1, s1))], bias=(b1, b2)).update(z2, s2, 1)
            hit += .05 <= e.cdf(q) <= .95
info(f"truth 40 published sd away: first reading held in {held} of {NT}, estimate restarted by the second class in {rst}")
# expected share: the restart is centered on the first reading, so the range is a little wide
p0_, r1_2, r2_2 = 9 * 2.0, 2.0, 2.0
kk_ = p0_ / (p0_ + r2_2)
exp12 = 2 * Phi(1.645 * math.sqrt(p0_ * (1 - kk_)) / math.sqrt((1 - kk_)**2 * r1_2 + kk_**2 * r2_2)) - 1
case("WLD-V12", "restarted estimates whose 90% band holds the truth, share", hit / rst, exp12, .015, rel=False)

# ------------------------------------------------------------------------------ WLD-M7 ore grade from drill cores
head("WLD-M7  ore grade of a site from drill cores")
# ln grade on 100 m cells: deposit mean + cell part with exponential correlation 100 m; a core reads its cell with scatter
S_DEP, S_CELL, L_CELL, S_CORE = .52, math.log(3) / math.sqrt(2 * (1 - math.exp(-1))), 100.0, .30
gx, gy = np.meshgrid(np.arange(10) * 100., np.arange(10) * 100.)
XY = np.stack([gx.ravel(), gy.ravel()], 1)
dist = np.linalg.norm(XY[:, None] - XY[None], axis=2)
CG = S_CELL**2 * np.exp(-dist / L_CELL) + S_DEP**2 + 1e-9 * np.eye(100)
LG = np.linalg.cholesky(CG)
MU = math.log(.056) - .5 * S_CELL**2
info(f"cell sd {S_CELL:.3f} in ln grade, deposit sd {S_DEP}, core scatter {S_CORE}; site of 1 km by 1 km, 100 cells")
r6 = np.random.default_rng(77)
order = [55, 11, 88, 18, 81, 14, 85, 41, 48, 33, 66, 36, 63, 3, 96, 30, 69, 8, 91, 59, 21, 28, 71, 78, 5, 94, 50, 45, 25, 75]
for n in (0, 1, 3, 10, 30):
    idx = np.array(order[:n], int)
    A = CG[:, idx]
    K = A @ np.linalg.inv(CG[np.ix_(idx, idx)] + S_CORE**2 * np.eye(n)) if n else np.zeros((100, 0))
    PP = CG - K @ A.T + 1e-9 * np.eye(100)
    LP = np.linalg.cholesky(.5 * (PP + PP.T))
    cov, wid, un = 0, [], []
    for t in range(400):
        g = MU + LG @ r6.standard_normal(100)
        z = g[idx] + S_CORE * r6.standard_normal(n)
        m = MU + K @ (z - MU)
        X = np.exp(m + r6.standard_normal((400, 100)) @ LP.T).mean(1)
        lo, hi = np.percentile(X, [5, 95])
        cov += lo <= np.exp(g).mean() <= hi
        wid.append(hi / lo)
    far = np.setdiff1d(np.arange(100), idx)
    info(f"{n:2d} cores: 90% range of the site's mean grade spans a factor of {np.median(wid):.1f} (truth inside in {100*cov/400:.0f}%); one undrilled cell is known to a factor of {math.exp(1.645*math.sqrt(np.median(np.diag(PP)[far]))):.1f} either way")
    if True:
        case("WLD-V13", f"share of sites whose true mean lies in the 90% range, {n} cores", cov / 400, .90, .04, rel=False)

# the true ore field as 64 waves: wave numbers drawn from the two-dimensional spectrum of exp(-r/L)
r7 = np.random.default_rng(12)
NS, NW = 1500, 64
u_, al, ph = r7.random((NS, NW)), 2 * math.pi * r7.random((NS, NW)), 2 * math.pi * r7.random((NS, NW))
kk = np.sqrt((1 - .999 * u_)**-2 - 1) / L_CELL
g0 = math.sqrt(2 / NW) * np.cos(ph).sum(1)
for d in (100., 200.):
    gd = math.sqrt(2 / NW) * np.cos(kk * np.cos(al) * d + ph).sum(1)
    case("WLD-V15", f"correlation of the generated ore field at {d:.0f} m", float(np.mean(g0 * gd)), math.exp(-d / L_CELL), .05, rel=False)

# height error of a mapped mare plain, slope law of SRF-M1 in document 09
for d in (59., 1000., 10000.):
    sl = math.tan(RAD(4)) * (d / 20)**(.8 - 1)
    info(f"mare, map points {d:,.0f} m apart: rms slope {sl:.4f}, height error between points {.21681 * sl * d:.1f} m")
info(f"Surveyor bearing strength as stiffness: 5.5 N/cm2 at 5 cm is {5.5e4/.05:.3g} N/m3, 1.8 N/cm2 at 2 cm is {1.8e4/.02:.3g} N/m3; document 09 uses 8.2e+05")
info("angle error of a planet as distance along its orbit: " + ", ".join(f"{n} {as_}\" = {a_*AU*as_/206264.8:,.0f} km" for n, a_, as_ in (("Mercury", .387, 1), ("Venus", .723, .5), ("Mars", 1.524, .5), ("Jupiter", 5.203, 1), ("Saturn", 9.54, 1), ("Uranus", 19.19, 1.5), ("Neptune", 30.07, 2), ("Pluto", 39.5, 5))))

# ------------------------------------------------------------------------------ the heliosphere, drag tracking, the test in cruise
head("WLD-M1, WLD-M6  distance to the heliopause toward the nose, from 1955 on")
# mean shape of the heliopause, SWX-M14 in document 08: factor on the nose distance with the angle from the nose
gsh = lambda c: (2 / (1 + np.maximum(c, -.9)))**.35
rh = np.random.default_rng(21)
cu = 2 * rh.random(200000) - 1
lg = np.log(gsh(cu))
info(f"shape factor over all directions: mean of the logarithm {lg.mean():.2f}, spread {lg.std():.2f} (median distance {math.exp(np.median(lg)):.2f} times the nose distance)")
TRUE_HP = 109.3 * (1 + .075 * math.sin(RAD(5.1)) + .23 * math.sin(RAD(5.1))**2)
V1F = (1 + .075 * math.sin(RAD(34.5)) + .23 * math.sin(RAD(34.5))**2) * gsh(math.cos(RAD(30.)))       # toward Voyager 1
V1T = (1 + .035 * math.sin(RAD(34.5)) + .20 * math.sin(RAD(34.5))**2) * (2 / (1 + math.cos(RAD(30.))))**.15
D55, S55 = math.log(math.sqrt(200 * 2000)), math.log(10) / 2 / 1.645
hp = Est([(.30, D55, S55), (.70, D55, 1.5)], bias=(.25, .40, .25, .10, .05))      # classes: pressure balance, cosmic rays, radio noise, shock crossing, heliopause crossing
yrs = lambda R: 25 + (R - 84) / 3.2          # Voyager-class probe of the escape-probe page: 84 au after 25 years, then 3.2 au a year
inside = []
def sh_hp(t):
    a, b = math.exp(hp.q(.05)), math.exp(hp.q(.95))
    inside.append(.05 <= hp.cdf(math.log(TRUE_HP)) <= .95)
    info(f"  {t:52s} {a:5.0f} to {b:6.0f} au, best {math.exp(hp.q(.5)):4.0f}; crossing {yrs(a):4.0f} to {yrs(b):5.0f} years after launch; truth at {100*hp.cdf(math.log(TRUE_HP)):.0f}%")
info(f"true mean distance toward the nose {TRUE_HP:.0f} au; heliopause over shock 1/0.75 to 1/0.66 = {1/.75:.2f} to {1/.66:.2f}, taken as 1.4 with a spread of 0.10")
sh_hp("1955, theory: 200 to 2,000 au")
nd = Est([(w, m + .30, math.hypot(sd, .30)) for w, m, sd in hp.comps()])
info(f"      any other direction, nose not yet located: {math.exp(nd.q(.05)):.0f} to {math.exp(nd.q(.95)):.0f} au")
hp.update(math.log(1.4 * math.sqrt(50 * 100)), .10, 0)
sh_hp("1971, pressure balance: shock at 50 to 100 au")
hp.update(math.log(math.sqrt(42 * 88)), .20, 1)
sh_hp("1986, cosmic rays: 42 to 88 au")
hp.update(math.log(math.sqrt(116 * 177)), .13, 2)
sh_hp("1993, radio noise: 116 to 177 au")
hp.update(math.log(math.sqrt(153 * 158)), .13, 2)
sh_hp("2003, radio noise: 153 to 158 au")
hp.update(math.log(1.4 * 94. / V1T), .04, 3)
sh_hp("2004, Voyager 1 crosses the shock at 94 au")
hp.update(math.log(121.7 / V1F), .04, 4)
sh_hp("2012, Voyager 1 crosses the heliopause at 121.7 au")
within("WLD-V16", "steps of the real sequence whose 90% range holds the true nose distance", sum(inside), 6, 7, "of 7", fit=True)

head("WLD-M1  the crossing year that the planner shows, 99% range")
# Voyager-class probe 60 degrees from the nose: Jupiter at 1.5 years, 84 au at 25 years, then 3.2 au a year.
# The truth is SWX-M14 without its polar terms: mean, an 11-year swing of 9 au from end to end, ripples of 0.8 au.
R60, A_SW, W_SW, RIP, VPR = 109.3 * float(gsh(.5)), 4.5 / 121, 2 * math.pi / 11, .8, 3.2
LNS, SHP = math.log(float(gsh(.5))), .05                       # believed shape factor and its spread
r_of = lambda t: np.where(t < 25, 5.2 + (84 - 5.2) * (t - 1.5) / 23.5, 84 + VPR * (t - 25))
t_of = lambda R: np.where(R < 84, 1.5 + (R - 5.2) * 23.5 / (84 - 5.2), 25 + (R - 84) / VPR)
def cross(R, ph, rip):
    """time at which the probe meets a boundary of mean R that swings with phase ph"""
    lo, hi = t_of(R * (1 - A_SW) + rip), t_of(R * (1 + A_SW) + rip)
    for _ in range(14):
        m = (lo + hi) / 2
        b = r_of(m) < R * (1 + A_SW * np.sin(W_SW * m + ph)) + rip
        lo, hi = np.where(b, m, lo), np.where(b, hi, m)
    return (lo + hi) / 2
rc = np.random.default_rng(24)
NS_ = 3000
STAGE = ("theory of 1955 only", "solar wind pressure near Earth known", "a probe has crossed the shock", "one year before the crossing", "for a later probe, once one has crossed the heliopause")
LIM = t_of(np.array(1000.))
def shown(e, sprd, tnow=None, sw=None):
    """99%, 90% and 68% ranges of the crossing time from an estimate of the nose distance"""
    c = e.comps(); w = np.array([x[0] for x in c])
    k = rc.choice(len(c), NS_, p=w / w.sum())
    l = np.array([x[1] for x in c])[k] + np.array([x[2] for x in c])[k] * rc.normal(size=NS_)
    R = np.exp(l + LNS + sprd * rc.normal(size=NS_))
    rip = RIP * rc.normal(size=NS_)
    if tnow is None:
        T = cross(R, 2 * math.pi * rc.random(NS_), rip)
    else:                                                      # the swing is known a year ahead from the wind near Earth, to 1%
        T = cross(R * (1 + .01 * rc.normal(size=NS_)), sw, rip)
        T = T[T > tnow]                                        # it has not crossed yet
    return np.quantile(T, (.005, .995, .05, .95, .16, .84))
NC_ = 300
rec = [[] for _ in STAGE]; hits = np.zeros(5)
for c_ in range(NC_):
    b = rc.normal(size=5) * np.array([.25, .10, .05, .05, .05])     # class biases: pressure, shock crossing, speed in the sheath, heliopause crossing; shape on this path
    ph = 2 * math.pi * rc.random()
    tx = float(cross(np.array(R60), ph, RIP * rc.normal()))
    qp = math.log(R60) - LNS                                    # nose distance that readings on this probe's own path point to
    q0 = qp - b[4]                                              # and the one that every other reading points to: they differ by the shape error
    e = Est([(.30, D55, S55), (.70, D55, 1.5)], bias=(.25, .10, .05, .05))
    out = [shown(e, SHP)]
    e.update(q0 + b[0] + .10 * rc.normal(), .10, 0); out.append(shown(e, SHP))
    e2 = Est([(.30, D55, S55), (.70, D55, 1.5)], bias=(.25, .10, .05, .05))
    e2.w, e2.m, e2.P = list(e.w), [m.copy() for m in e.m], [P.copy() for P in e.P]
    e.update(math.log(1.4 * 79.8 * (2 / 1.5)**.15 * (1 + .5 * A_SW * rc.normal())) - LNS + b[1], .04, 1); out.append(shown(e, SHP))
    e.update(qp + b[2] + .02 * rc.normal(), .02, 2); out.append(shown(e, 0., tx - 1, ph))
    e2.update(q0 + b[3] + .04 * rc.normal(), .04, 3); out.append(shown(e2, SHP))
    for k_, o_ in enumerate(out):
        rec[k_].append(o_); hits[k_] += o_[0] <= tx <= o_[1]
for k_, nm in enumerate(STAGE):
    m = np.median(np.array(rec[k_]), 0); w_ = np.array(rec[k_])
    f_ = lambda x: f"{x:.1f}" if x < LIM else "beyond 1,000 au"
    info(f"  {nm:54s} 99%: {f_(m[0])} to {f_(m[1])} years after launch, width {np.median(w_[:, 1] - w_[:, 0]):.1f}; 90% width {np.median(w_[:, 3] - w_[:, 2]):.1f}; 68% width {np.median(w_[:, 5] - w_[:, 4]):.1f}")
    if k_:
        within("WLD-V19", f"crossing inside the 99% range, {nm}", 100 * hits[k_] / NC_, 97.3, 100, "%")
Tk = cross(np.full(40000, R60), 2 * math.pi * rc.random(40000), RIP * rc.normal(size=40000))
q_ = np.quantile(Tk, (.005, .995, .05, .95, .16, .84))
info(f"  if the mean boundary were known exactly: 99% width {q_[1]-q_[0]:.1f}, 90% {q_[3]-q_[2]:.1f}, 68% {q_[5]-q_[4]:.1f} years; mean crossing {Tk.mean():.1f} years after launch at {R60:.0f} au")
R3 = R60 * np.exp(.03 * rc.normal(size=40000))
q_ = np.quantile(cross(R3, 2 * math.pi * rc.random(40000), RIP * rc.normal(size=40000)), (.005, .995, .05, .95, .16, .84))
info(f"  if it were known to 3%: 99% width {q_[1]-q_[0]:.1f}, 90% {q_[3]-q_[2]:.1f}, 68% {q_[5]-q_[4]:.1f} years")

for T_ in (.357, 1., 2.80):
    R_ = 109.3 * (4**.35 + T_ * (20**.35 - 4**.35))
    info(f"  straight down the tail, factor T = {T_:.2f}: heliopause at {R_:.0f} au, crossing {float(t_of(np.array(R_))):.0f} years after launch")

head("WLD-M6  air density from drag tracking")
def drag_r(ss, N, D, h, rho, B):
    a = 6378e3 + h
    n = math.sqrt(3.986e14 / a**3)
    da = rho * B * math.sqrt(3.986e14 * a) * D
    return 17.9 * ss * (N - 1)**2 / (math.sqrt(N * (N * N - 1) * (N * N - 4)) * n * D * da), da, n, a
for D_ in (1, 2, 4):
    r_, da, n, a = drag_r(300., 10 * D_, D_ * DAY, 400e3, 3e-12, .005)
    info(f"400 km, 3e-12 kg/m3, 0.005 m2/kg, 300 m along the track, 10 fixes a day for {D_} days: loses {da:.0f} m, density noise {100*r_:.1f}%")
rg = np.random.default_rng(22)
for N in (10, 30):
    r_, da, n, a = drag_r(300., N, DAY, 400e3, 3e-12, .005)
    t_ = np.linspace(0, DAY, N)
    s0 = .75 * n * da / DAY * t_**2                    # along-track gain of a decaying orbit
    X_ = np.stack([np.ones(N), t_ / DAY, (t_ / DAY)**2])
    q_ = np.linalg.lstsq(X_.T, (s0 + rg.normal(0, 300., (4000, N))).T, rcond=None)[0][2] / (.75 * n * da * DAY)
    case("WLD-V17", f"noise of density from one day of tracking, {N} fixes, simulated", float(q_.std()), r_, .10)
r3_ = drag_r(300., 10, DAY, 300e3, 2e-11, .005)[0]
info(f"300 km, 2e-11 kg/m3, same craft, one day: density noise {100*r3_:.1f}%")
Ze = 80. + 20 * np.arange(28)
se = np.interp(Ze, [80, 120, 160, 200], [.1, .5, 1.2, 2.0])
Pe = np.outer(se, se) * np.exp(-np.abs(Ze[:, None] - Ze) / 200)
De = .25**2 * np.exp(-np.abs(Ze[:, None] - Ze) / 60)
hh = np.array([np.interp(300., Ze, np.eye(28)[j]) for j in range(28)])
for nd_ in (1, 30):
    S_ = hh @ (Pe + De / nd_) @ hh + .10**2 + r3_**2 / nd_
    Pn = Pe - np.outer(Pe @ hh, Pe @ hh) / S_
    info(f"Earth's upper air after {nd_} days of tracking one sphere at 300 km: spread in the logarithm " + ", ".join(f"{math.sqrt(Pn[j, j]):.2f} at {z:.0f} km (was {se[j]:.1f})" for z in (200, 300, 400, 600) for j in [int((z - 80) / 20)]))

head("WLD-M9  the test between planets, one daily mean per channel")
# channels: speed, density, field, cosmic rays (logarithms); daily means wander with a memory of one day
SD_ = np.array([.15, .45, .35, .01])
SHOCK, HPAUSE = np.log([149 / 357, 2.4, 2.4, 1.0]), np.array([-3.0, math.log(25.), math.log(.5 / .34), math.log(1.10)])
rg = np.random.default_rng(23)
def daily(nd, nr):
    x = np.zeros((nr, nd, 4)); e = rg.normal(size=(nr, nd, 4)); x[:, 0] = e[:, 0]
    for i in range(1, nd):
        x[:, i] = .5 * x[:, i - 1] + math.sqrt(.75) * e[:, i]
    return x * SD_
S0_ = np.array([.20, .20, .20, .02])
def watch(x, k=7, lim=4.):
    """For each day, the largest ratio over channels of |mean of the last k days - mean of the 27 before| to the scatter of those 27."""
    nr, nd, nc = x.shape
    z = np.zeros((nr, 1, nc))
    c1, c2 = np.concatenate([z, x.cumsum(1)], 1), np.concatenate([z, (x * x).cumsum(1)], 1)
    a = np.arange(27, nd - k + 1)                    # first day of the k-day mean
    m = (c1[:, a] - c1[:, a - 27]) / 27
    s = np.sqrt((3 * S0_**2 + c2[:, a] - c2[:, a - 27] - 27 * m * m) / 29)
    return (np.abs((c1[:, a + k] - c1[:, a]) / k - m) / s).max(2) > lim
for nm, st in (("termination shock", SHOCK), ("heliopause", HPAUSE)):
    x = daily(60, 4000); x[:, 40:] += st             # the first day beyond the boundary is day 40
    w = watch(x)[:, 7:]                              # element 0: the mean ends on day 40
    day = np.where(w.any(1), w.argmax(1) + 1, 99)
    within("WLD-V18a", f"share of probes warned within 7 days of the {nm}, %", 100 * (day <= 7).mean(), 95, 100, "%", fit=(day <= 7).mean() >= .95)
    info(f"  median day {np.median(day):.0f}")
x = daily(27 + 3653, 300)                           # 3,000 years of cruise in all
nw = 0
for r in watch(x):
    i = 0
    while i < len(r):
        nw, i = (nw + 1, i + 34) if r[i] else (nw, i + 1)      # the record starts again after a warning
within("WLD-V18b", "false warnings in 35 years of cruise, four channels", nw / 3000 * 35, 0, 1, "", fit=True)
x = daily(60, 4000); x[:, 40:42] += np.array([.6, 1.6, 1.4, 0.])
info(f"a great storm of two days (speed 1.8 times, density 5 times, field 4 times) raises a warning for {100 * watch(x)[:, 7:].any(1).mean():.0f}% of probes")

# ------------------------------------------------------------------------------ WLD-M10 start dates
head("WLD-M10  the same estimate at later start dates, from dated readings")
K15 = 1.4826
sj, ra = (AU_SJ, .001 / 8.79 * AU_SJ * K15), (AU_RABE, .00039 / 8.79835 * AU_RABE * K15)
cc = []
for wa, ka in ((1 - W_D, 1.), (W_D, K_D)):
    for wb, kb in ((1 - W_D, 1.), (W_D, K_D)):
        va, vb = (sj[1] * ka)**2, (ra[1] * kb)**2
        v = 1 / (1 / va + 1 / vb)
        m = v * (sj[0] / va + ra[0] / vb)
        cc.append((wa * wb * math.exp(-.5 * (sj[0] - ra[0])**2 / (va + vb)) / math.sqrt(va + vb), m, math.sqrt(v)))
t_ = sum(c[0] for c in cc)
cc = [(c[0] / t_, c[1], c[2]) for c in cc]
info("astronomical unit in 1951, both claims under the doubt rule: " + "; ".join(f"weight {w:.4f} mean {m:,.0f} sd {sd:,.0f}" for w, m, sd in cc))
aue = Est([(w, m - AU, sd) for w, m, sd in cc], bias=(200.,))
sh_au = lambda t: info(f"  {t:34s} error of the best value {aue.q(.5):+9,.0f} km, 90% range {aue.q(.05):+,.0f} to {aue.q(.95):+,.0f} km")
sh_au("1951")
within("WLD-V14a", "true astronomical unit inside the 1951 90% range", aue.cdf(0.), .05, .95, "(as a cumulative probability)", fit=True)
for z, sd in ((149598000., 300.), (149598600., 250.)):
    aue.update(z - AU, sd, 0)
sh_au("1961, two radar groups")
vt = Est([(.6, math.log(330.), .15), (.4, math.log(400.), .40)], bias=(.15, .01))
tv = lambda t: info(f"  {t:34s} Venus surface {math.exp(vt.q(.05)):.0f} to {math.exp(vt.q(.95)):.0f} K, median {math.exp(vt.q(.5)):.0f} K, weight of the temperate explanation {vt.w[0]:.2g}")
tv("1951")
within("WLD-V14b", "true 735 K inside the 1951 90% range for Venus", vt.cdf(math.log(735.)), .05, .95, "(as a cumulative probability)", fit=True)
vt.update(math.log(590.), .05, 0)
tv("1956, microwave 560 to 620 K")
vt.update(math.log(747.), .02, 1)
tv("1970, lander 747 +/- 20 K")
for k_, v_ in MARS_LOG.items():
    info(f"  {k_:34s} Mars {v_}")

n_ = {k: sum(r[2] == k for r in RES) for k in ("PASS", "MISS", "FIT")}
print(f"\n{n_['PASS']} passed, {n_['MISS']} missed, {n_['FIT']} fits, {time.time()-T_START:.1f} s")
for c, w, o in RES:
    if o != "PASS":
        print(o, c, w)
print("rows:", "; ".join(f"{c} {sum(r[0]==c and r[2]==o for r in RES)} {o}" for c in dict.fromkeys(r[0] for r in RES) for o in ("PASS", "MISS", "FIT") if any(r[0]==c and r[2]==o for r in RES)))
