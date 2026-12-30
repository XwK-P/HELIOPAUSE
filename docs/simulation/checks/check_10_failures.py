"""Evidence script for docs/simulation/10-failures-and-reliability.md.

Reproduces the worked numbers and runs every validation case marked "checked".
It is evidence for the design, not game code, and nothing in the game may import it.
Standard library, numpy and scipy only. Runs in well under a minute.

Labels in the printout
  read     published value was read in the cited source
  memory   published value is widely quoted but was not read in a source, so it is unconfirmed
  analytic closed form, or a second and independent way of computing the same thing
  FIT      the published value was used to set a parameter or was seen before the tolerance was set,
           so the row is a fit and is never counted as a pass
"""
import math
import numpy as np
from scipy.stats import binom, kstest, norm, poisson

results = []
YEAR = 365.25 * 86400.0
trap = np.trapezoid


def head(t):
    print("\n== " + t)


def case(cid, what, got, pub, tol, unit="", src="analytic", mode="rel"):
    """mode rel: tol is a fraction. abs: same unit. ratio: got/pub within a factor tol. le, ge: got against tol."""
    if mode == "rel":
        err = (got - pub) / pub
        ok, e, t = abs(err) <= tol, f"{100*err:+.2g}%", f"{100*tol:g}%"
    elif mode == "abs":
        err = got - pub
        ok, e, t = abs(err) <= tol, f"{err:+.2g}", f"{tol:g}"
    elif mode == "ratio":
        err = got / pub
        ok, e, t = 1 / tol <= err <= tol, f"x{err:.2f}", f"factor {tol:g}"
    elif mode == "ge":
        ok, e, t = got >= tol, f"{got:.2g}", f">= {tol:g}"
    else:
        err = got
        ok, e, t = got <= tol, f"{got:.2g}", f"<= {tol:g}"
    flag = "PASS" if ok else "MISS"
    if src == "FIT":
        flag = "fit"
    print(f"{cid:9s} {what:66s} {got:11.5g} {pub:11.5g} {unit:9s} {e:>9s} tol {t:9s} {src:8s} {flag}")
    results.append((cid, what, got, pub, ok, src))
    return ok


def info(s):
    print("          " + s)


# ----------------------------------------------------------------- draws
M64 = np.uint64(0xFFFFFFFFFFFFFFFF)


def mix(x):
    x = np.asarray(x, np.uint64)
    x = (x ^ (x >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
    x = (x ^ (x >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
    return x ^ (x >> np.uint64(31))


def draw(seed, process, ident, index=0):
    """Uniform on (0, 1) that depends only on its key. Stand-in for the architecture's generator."""
    g = np.uint64(0x9E3779B97F4A7C15)
    with np.errstate(over="ignore"):
        h = mix(np.uint64(seed) + g)
        for k in (process, ident, index):
            h = mix(h + g + mix(np.asarray(k, np.uint64) + g))
    return ((h >> np.uint64(11)).astype(float) + 0.5) * 2.0**-53


def life(u, eta, beta):
    """FLR-M2: hidden life in use units."""
    return eta * (-np.log(u)) ** (1 / beta)


# =================================================================
def m2_invariance():
    head("FLR-M2 threshold method: step size and warp cannot change the result")
    # one unit, constant rate, 900 days
    T = 900 * 86400.0
    rate = 1 / (2000 * 86400.0)
    xstar = 0.3117
    exact = xstar / rate
    worst = 0
    for dt in (10.0, 60.0, 3600.0, 86400.0, T):
        n = int(round(T / dt))
        X = np.cumsum(np.full(n, rate * dt))
        i = int(np.searchsorted(X, xstar))
        x0 = X[i - 1] if i else 0.0
        t = i * dt + (xstar - x0) / rate
        worst = max(worst, abs(t / exact - 1))
        info(f"step {dt:>10.0f} s, {n:>8d} steps: fails at {t/86400:.9f} days")
    case("FLR-V1a", "failure time, 10 s steps to one 900-day step, worst error", worst, 0, 1e-9, "", mode="le")

    # smooth driver: engine use rate with throttle, eighth power (02's wear law), trapezoid rule
    def use_rate(t):
        thr = 0.85 + 0.15 * np.cos(2 * np.pi * t / 60.0)
        return thr**8

    fine = np.linspace(0, 160, 1600001)
    c = np.concatenate([[0], np.cumsum(0.5 * (use_rate(fine[1:]) + use_rate(fine[:-1])) * np.diff(fine))])
    target = 0.6 * c[-1]
    tref = np.interp(target, c, fine)
    out = []
    for dt in (0.01, 0.1, 1.0):
        t = np.arange(0, 160 + dt / 2, dt)
        X = np.concatenate([[0], np.cumsum(0.5 * (use_rate(t[1:]) + use_rate(t[:-1])) * dt)])
        i = int(np.searchsorted(X, target))
        out.append(t[i - 1] + dt * (target - X[i - 1]) / (X[i] - X[i - 1]))
    info("smooth driver, failure time: " + ", ".join(f"{x:.5f}" for x in out) + f" s at 0.01, 0.1, 1 s steps; reference {tref:.5f}")
    case("FLR-V1b", "failure time with a changing driver, 1 s against 0.1 ms steps", out[-1], tref, 0.01, "s")

    # Coast must average the rate, not the driver
    ph = np.linspace(0, 2 * np.pi, 3601)[:-1]
    info(f"temperature cycling +-30 K, rate doubling every 10 K: mean rate over rate at mean temperature {np.mean(2**(30*np.sin(ph)/10)):.2f}")

    # fleet of 5,000 units, day and night rates, three mechanisms, four step patterns
    n, days = 5000, 720
    ids = np.arange(n)
    U = np.stack([draw(7, 10 + k, ids) for k in range(3)])
    Xs = np.stack([life(U[0], 900, 0.5), life(U[1], 1500, 1.0), life(U[2], 600, 4.0)])
    day_rate, night_rate = 1.4, 0.6
    fails = []
    for per in (24, 2, 1):   # hourly, half-day, daily pieces: each piece is passed its exact exposure
        r = np.tile(np.r_[np.full(12, day_rate), np.full(12, night_rate)], days) / 24
        ex = r.reshape(-1, 24 // per).sum(1)
        X = np.cumsum(ex)
        idx = np.searchsorted(X, Xs)
        fails.append((idx < X.size, np.floor(idx / per)))
    same = all(np.array_equal(fails[0][0], f[0]) and np.array_equal(fails[0][1][f[0]], f[1][f[0]]) for f in fails)
    case("FLR-V1c", "15,000 mechanisms: units and days that differ between step patterns", 0 if same else 1, 0, 0, "", mode="abs")
    order = [np.argsort(np.where(f[0], f[1], 1e9), axis=1, kind="stable") for f in fails]
    info(f"{int(fails[0][0].sum())} failures in the fleet; order identical: {all(np.array_equal(order[0], o) for o in order)}")

    # what a per-step dice roll would do instead
    for dt in (1 / 86400, 1.0, 5.0, 10.0):
        k = round(10 / dt)
        info(f"dice roll with p = h dt, h = 0.1 per day: survival after 10 days at step {dt:.3g} d = {max(0, 1 - 0.1*dt)**k:.4f} (true 0.3679)")

    # statistics
    for j, (b, e) in enumerate(((0.35, 100.0), (1.0, 1.0), (4.0, 3.158))):
        u = draw(11, 30 + j, np.arange(200000))
        d = kstest(life(u, e, b), lambda x, b=b, e=e: -np.expm1(-(x / e) ** b)).statistic
        case("FLR-V2", f"fleet of 200,000 against Weibull shape {b}, KS distance", d, 0, 1.63 / math.sqrt(2e5), "", mode="le")
    a = draw(11, 3, np.arange(100000))
    b_ = draw(11, 4, np.arange(100000))
    case("FLR-V2", "correlation between two mechanisms of the same units", abs(np.corrcoef(a, b_)[0, 1]), 0, 0.01, "", mode="le")


def cell_hits(seed, ids, lam):
    """FLR-M3: environment arrivals. lam[obj, cell] is the expected count in each fixed cell."""
    n, c = lam.shape
    count = np.zeros_like(lam, int)
    cum = np.zeros_like(lam)
    alive = np.ones_like(lam, bool)
    cells = np.arange(c)[None, :]
    for k in range(6):
        u = draw(seed, 100 + k, ids[:, None], cells)
        cum = cum - np.log(u)
        alive = alive & (cum <= lam)
        count += alive
    return count


def m3_cells():
    head("FLR-M3 environment arrivals keyed by day cells")
    n, c = 4000, 500
    ids = np.arange(n)
    lam = np.full((n, c), 0.004) * (1 + 0.5 * np.sin(np.arange(c) / 7.0))[None, :]
    N = cell_hits(5, ids, lam)
    mu = lam.sum(1).mean()
    tot = N.sum(1)
    case("FLR-V3a", "mean arrivals per object over 500 days", tot.mean(), mu, 0.05, "")
    case("FLR-V3a", "variance over mean (Poisson = 1)", tot.var() / tot.mean(), 1.0, 0.07, "")
    lam2 = lam.copy()
    lam2[:, 100:110] = 0.0     # the vehicle hides for ten days
    N2 = cell_hits(5, ids, lam2)
    keep = np.r_[0:100, 110:c]
    case("FLR-V3b", "arrivals on other days changed by hiding for ten days", np.abs(N[:, keep] - N2[:, keep]).sum(), 0, 0, "", mode="abs")
    # within-cell time by linear exposure is independent of how the cell is subdivided
    info(f"objects {n}, cells {c}, arrivals {tot.sum()}")


def m4_strength():
    head("FLR-M4 load against strength")
    # same form as document 03: normal strength, allowable = 1% lower bound, cut at three standard deviations
    c3 = norm.cdf(-3)

    def mean(cv):
        return 1 / (1 - norm.ppf(0.99) * cv)

    def pf(r, fs, cv):
        z = (r / (fs * mean(cv)) - 1) / cv
        return min(max((norm.cdf(z) - c3) / (1 - 2 * c3), 0), 1)

    info("mean strength over allowable at 3.5%, 8%, 12%, 15% scatter: " + ", ".join(f"{mean(c):.2f}" for c in (.035, .08, .12, .15)))
    print("          load over design limit:                " + " ".join(f"{r:8.2f}" for r in (1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6)) + "   never below")
    for nm, fs, cv in (("metal, factor 1.4, scatter 3.5%", 1.4, .035), ("metal, factor 1.25, scatter 3.5%", 1.25, .035),
                       ("stiffened buckling, 1.4, scatter 8%", 1.4, .08), ("casting, bond or strut, 1.4, 12%", 1.4, .12), ("plain-skin buckling, 1.4, 15%", 1.4, .15)):
        print(f"          {nm:38s}" + " ".join(f"{pf(r, fs, cv):8.1e}" for r in (1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6)) + f"   {fs*mean(cv)*(1-3*cv):.2f}")
    # simulated units against the closed form, with scatter in the load as well
    n = 400000
    zs = norm.ppf(draw(3, 1, np.arange(n)))
    zl = norm.ppf(draw(3, 2, np.arange(n)))
    S, L = 1.6 * (1 + 0.08 * zs), 1.3 * (1 + 0.07 * zl)
    closed = norm.cdf((1.3 - 1.6) / math.hypot(1.6 * 0.08, 1.3 * 0.07))
    case("FLR-V4", "load above strength, 400,000 units against closed form", (L > S).mean(), closed, 0.03, "")
    # fracture: leak or burst
    Kc, Y = 28.0, 0.713                                # toughness of 2219-T87 plate, document 03
    for sig in (150, 200, 310, 400):
        ac = (Kc / (Y * sig)) ** 2 / math.pi * 1e3
        info(f"2219 wall at {sig} MPa: a surface crack {ac:.1f} mm deep is critical, so walls thinner than that leak before they burst")
    for k in (0.2, 0.5, 0.7, 0.9):
        info(f"workmanship multiplier {k}: mean unit fails at {k*1.4*mean(.035):.2f} times limit load")


# ------------------------------------------------------------ FLR-M5
LO, HI, FEF, FRAC = 1e-4, 10.0, 0.8, (0.4, 0.3, 0.3)
CONV_LIFE = 150.0     # mean life of computers and power converters, years (fit FLR-F6)


def growth(N, A, ground, s):
    """Expected number of mission-ending flaws that show on flight 1..N of a design."""
    n = np.arange(1, N + 1)[:, None]
    L = np.exp(np.linspace(math.log(LO), math.log(HI), 1001))[None]
    w = A * s / math.gamma(1 - s) * L ** (-s)
    q = -np.expm1(-L)
    base = q * np.exp(-L * (n - 1)) + (1 - FEF) * (n - 1) * q * q * np.exp(-L * np.maximum(n - 2, 0))
    pre = sum(f * np.exp(-L * x) for f, x in zip(FRAC, (ground[0] + ground[1], ground[1], 0)))
    return trap(w * pre * base, np.log(L), axis=1)


TYPICAL, LIGHT, HEAVY = (10, 2), (3, 1), (50, 5)      # flight-equivalents of component testing and of integrated static fire
S0 = 0.2                                              # growth exponent, chosen inside the flat part of the likelihood


def m5_growth():
    head("FLR-M5 design flaws and reliability growth")
    # analytic: flaw rates drawn from an untruncated power law give a Crow-AMSAA process
    L = np.exp(np.linspace(math.log(1e-12), math.log(1e30), 80001))
    w = S0 / math.gamma(1 - S0) * L ** (-S0)
    cum = [trap(w * -np.expm1(-L * x), np.log(L)) for x in (1, 10, 100)]
    case("FLR-V5a", "expected failures by 100 flights, power-law flaw rates", cum[2], 100**S0, 0.01, "")
    case("FLR-V5a", "growth exponent between 10 and 100 flights", math.log10(cum[2] / cum[1]), S0, 0.01, "")

    # fit: brand-new rockets since 1990, failures and flights by flight number (Seradata, read)
    data = [(11, 22), (6, 20), (2, 15), (2, 13), (1, 12)]
    grid = np.exp(np.linspace(math.log(.3), math.log(60), 400))

    def fit(s):
        M1 = growth(5, 1.0, TYPICAL, s)
        ll = [sum(k * math.log(-math.expm1(-a * m)) - (n - k) * a * m for (k, n), m in zip(data, M1)) for a in grid]
        i = int(np.argmax(ll))
        return ll[i], grid[i]

    info("log-likelihood by exponent s, with best A: " + ", ".join(f"{s}: {fit(s)[0]:.2f} ({fit(s)[1]:.2f})" for s in (.05, .1, .2, .3, .4, .5, .6)))
    A = fit(S0)[1]
    P = lambda N, f, g: -np.expm1(-growth(N, f * A, g, S0))
    for i, (k, n) in enumerate(data):
        case("FLR-F1", f"brand-new rocket fails on flight {i+1}: {k} of {n}", P(5, 1, TYPICAL)[i], k / n, 0.1, "", "FIT", "abs")

    # test with nothing changed: five long records (flight and loss counts from memory)
    recs = (("Falcon 9, first 500 flights", 500, 4), ("Space Shuttle, 135 flights", 135, 2), ("Ariane 5, 117 flights", 117, 5),
            ("Atlas V, first 100 flights", 100, 1), ("Delta II, 155 flights", 155, 2))
    p1 = P(800, 1, TYPICAL)
    tot, seen = sum(p1[:N].sum() for _, N, _ in recs), sum(k for *_, k in recs)
    case("FLR-V6a", "failures in five long records, typical design, nothing refitted", tot, seen, 1.5, "failures", "memory", "ratio")
    fe = min(np.linspace(.2, 1.5, 131), key=lambda f: abs(sum(P(500, f, TYPICAL)[:N].sum() for _, N, _ in recs) - seen))
    new = ((5, 3), (60, 4), (6, 2), (6, 4), (7, 5))     # Falcon 1, Electron, LauncherOne, Alpha, Rocket 3
    fn = min(np.linspace(.5, 6, 551), key=lambda f: abs(sum(P(60, f, LIGHT)[:N].sum() for N, _ in new) - 18))
    info(f"A typical {A:.2f}; team factor that matches the five records {fe:.2f}; factor that matches 18 failures in 84 flights of five new companies {fn:.2f}")
    fe, fn = round(fe, 1), round(fn, 1)
    pe = P(800, fe, TYPICAL)
    for nm, N, k in recs:
        mu = pe[:N].sum()
        pv = min(1, 2 * min(poisson.cdf(k, mu), poisson.sf(k - 1, mu)))
        case("FLR-F2a", f"{nm}: expected {mu:.1f}, happened {k}, p-value", pv, 1, 0.05, "", "FIT", "ge")
    for (N, k), nm in zip(new, ("Falcon 1", "Electron, first 60", "LauncherOne", "Alpha", "Rocket 3")):
        mu = P(60, fn, LIGHT)[:N].sum()
        pv = min(1, 2 * min(poisson.cdf(k, mu), poisson.sf(k - 1, mu)))
        case("FLR-F2b", f"{nm}, {N} flights: expected {mu:.1f}, happened {k}, p-value", pv, 1, 0.05, "", "FIT", "ge")
    mu = pe[:500].sum()
    okk = [k for k in range(40) if 2 * min(poisson.cdf(k, mu), poisson.sf(k - 1, mu)) >= 0.05]
    info(f"power of the test: any count from {okk[0]} to {okk[-1]} in 500 flights would have passed")
    mt = np.cumsum(growth(600, fe * A, TYPICAL, S0))
    info(f"local growth exponent of the truncated model between 10 and 100 flights: {math.log10(mt[99]/mt[9]):.2f}")

    nu = 1 / math.gamma(1 - S0) * (LO**-S0 - HI**-S0)
    info(f"hidden flaws per all-new design: typical {A*nu:.0f}, new team {fn*A*nu:.0f}, experienced {fe*A*nu:.0f}; per unit A {nu:.2f}")
    print("          chance in % that a flaw ends flight          1     2     3     5    10    20    50   100   300   total in 100")
    for nm, f, g in (("new team, light ground tests", fn, LIGHT), ("new team, heavy ground tests", fn, HEAVY), ("typical", 1, TYPICAL), ("experienced", fe, TYPICAL),
                     ("experienced, heavy ground tests", fe, HEAVY), ("experienced, 20% new parts", .2 * fe, TYPICAL)):
        q = P(300, f, g)
        print(f"          {nm:40s} " + " ".join(f"{100*q[i-1]:5.1f}" for i in (1, 2, 3, 5, 10, 20, 50, 100, 300)) + f"   {q[:100].sum():.1f}")
    print("          what a player can do about the first flight of a design (component tests, static fires, in flight-equivalents)   flight 1  2  3  5  10")
    for nm, f, g in (("no ground tests", 1, (0, 0)), ("light tests 3, 1", 1, LIGHT), ("typical tests 10, 2", 1, TYPICAL), ("ten static fires 10, 10", 1, (10, 10)), ("long campaign 50, 20", 1, (50, 20)),
                     ("ground tests without end", 1, (1e9, 1e9)), ("half the parts new", .5, TYPICAL), ("a fifth of the parts new", .2, TYPICAL),
                     ("first-time team, typical", fn, TYPICAL), ("first-time team, half new", .5 * fn, TYPICAL), ("first-time team, a fifth new", .2 * fn, TYPICAL)):
        q = P(10, f, g)
        print(f"          {nm:40s} " + " ".join(f"{100*q[i-1]:5.1f}" for i in (1, 2, 3, 5, 10)))
    m1 = growth(10, 1.0, TYPICAL, S0)
    for want in (.45, .30, .20):
        a = -math.log(1 - want) / m1[0]
        q = -np.expm1(-a * m1)
        info(f"constant in A for {100*want:.0f}% of first flights lost: {a:.1f}; then flights 2, 3 and 10: " + ", ".join(f"{100*q[i-1]:.0f}%" for i in (2, 3, 10)) + f"; flaws per design {a*nu:.0f}")
    mu = pe[:786].sum()
    case("FLR-V7", "Soyuz-U, 786 flights, growth alone", mu, 21, 1.5, "failures", "read", "ratio")
    info(f"build-quality floor needed for Soyuz-U: {100*(21-mu)/786:.1f}% per flight")
    # flaws treated as independent in the formulas: check by simulating whole programs
    rng = np.random.default_rng(4)
    nprog, cnt = 6000, 0
    nf = rng.poisson(fe * A * nu, nprog)
    owner = np.repeat(np.arange(nprog), nf)
    u = rng.random(owner.size)
    lam = (LO**-S0 - u * (LO**-S0 - HI**-S0)) ** (-1 / S0)
    x = np.array([TYPICAL[0] + TYPICAL[1], TYPICAL[1], 0])[rng.choice(3, owner.size, p=FRAC)]
    live = rng.random(owner.size) < np.exp(-lam * x)
    hard = rng.random(owner.size) > FEF
    for f in range(20):
        hit = live & (rng.random(owner.size) < -np.expm1(-lam))
        cnt += np.unique(owner[hit]).size
        live &= ~(hit & ~hard)
        hard &= ~hit
    case("FLR-V5b", "failures in the first 20 flights, 6,000 simulated programs", cnt / nprog, pe[:20].sum(), 0.05, "")

    # which possible flaws a design has: f(w) > 0.84 with f of 64 waves in three variables, against two normal numbers with correlation exp(-d^2/2)
    K, n, z = 64, 60000, .84
    rngf = np.random.default_rng(105)
    has = {d: [] for d in (0., .19, .5, 1., 2.)}
    for _ in range(6):
        om, ph = rngf.standard_normal((n // 6, K, 3)), rngf.uniform(0, 2 * np.pi, (n // 6, K))
        for d in has:
            has[d].append(math.sqrt(2 / K) * np.cos(om @ (np.array([.3, .5, -.2]) + d / math.sqrt(3)) + ph).sum(1) > z)
    has = {d: np.concatenate(v) for d, v in has.items()}
    tail = .5 * math.erfc(z / math.sqrt(2))
    x = np.linspace(z, 9., 4001)
    both = lambda r: trap(np.exp(-x * x / 2) / math.sqrt(2 * math.pi) * np.array([.5 * math.erfc((z - r * v) / math.sqrt(2 * (1 - r * r))) for v in x]), x)
    case("FLR-V5c", "share of the possible flaws that a design has", has[0.].mean(), tail, 0.01, "", mode="abs")
    for d in (.19, .5, 1., 2.):
        got, exp = (has[0.] & has[d]).sum() / has[0.].sum(), both(math.exp(-d * d / 2)) / tail
        if d in (.5, 1.):
            case("FLR-V5c", f"share of its flaws in common with a design {d:g} lengths away", got, exp, 0.01, "", mode="abs")
        else:
            print(f"  share in common at {d:g} lengths: {got:.3f}, expected {exp:.3f}")


def m6_parts():
    head("FLR-M6 component lives, infant mortality, spares")
    b, e = 0.4521, 2607.0
    R = lambda t: math.exp(-(t / e) ** b)
    # satellite = 10 single-point items with early failures + 12 redundant pairs of boxes with constant rate
    be, ne, box, pairs = 0.35, 10, 300.0, 12
    ee = (ne / -math.log(R(1))) ** (1 / be)
    sat = lambda t: math.exp(-ne * (t / ee) ** be) * (1 - (1 - math.exp(-t / box)) ** 2) ** pairs
    info(f"early-failure scale per item {ee:.2g} years with shape {be}; box mean life {box:.0f} years")
    # the item count, pair count, box life and shape were all chosen against this one two-parameter curve,
    # so the points between 1 and 15 years are fits as well
    for t in (1, 5, 10, 15):
        case("FLR-F5", f"satellites still working after {t} years", sat(t), R(t), 0.01, "", "FIT", "abs")
    info(f"commercial-grade item, 3% failed in the first year: scale {(-math.log(.97))**(-1/be):.0f} years")
    f1 = lambda h: 1 - math.exp(-(((h / 8766 + 1) / ee) ** be - (h / 8766 / ee) ** be))
    info("chance that one single-point item fails in its first year after burn-in of 0, 100, 500, 1000 h: " + ", ".join(f"{100*f1(h):.3f}%" for h in (0, 100, 500, 1000)))
    eta1 = 1 / (-math.log(0.99)) ** 0.25
    info(f"wear with shape 4 and 1% failed at design life: scale {eta1:.3f} lives; failed by 1.5, 2, 3 lives: " +
         ", ".join(f"{100*(1-math.exp(-(x/eta1)**4)):.1f}%" for x in (1.5, 2, 3)))
    case("FLR-V8b", "engines that fail by the end of design life", 1 - math.exp(-(1 / eta1) ** 4), 0.01, 1e-6, "")
    # spares for 900 days
    def need(mean, conf):
        k = 0
        while poisson.cdf(k, mean) < conf:
            k += 1
        return k
    for nm, n, mtbf in (("pump or fan", 6, 3.0), ("valve set", 12, 8.0), ("power converter", 10, CONV_LIFE), ("electrolysis stack", 1, 2.5)):
        mu = n * 900 / 365.25 / mtbf
        info(f"900 days, {n} x {nm}, mean life {mtbf} y: expect {mu:.1f} failures, spares for 90% {need(mu,.9)}, 99% {need(mu,.99)}, "
             f"99% if the true rate is twice the estimate {need(2*mu,.99)}")
    # share of unit mass replaced per year if every failure replaced the whole unit
    info("whole units replaced per year: " + ", ".join(f"{nm} {100/m:.0f}%" for nm, m in (("electrolysis unit", 2.5), ("fan", 3.0), ("valve set", 8.0), ("coolant pump", 15.0))))
    info("share of unit mass replaced per year if a repair replaces 0.3 of the unit: " + ", ".join(f"{nm} {30/m:.0f}%" for nm, m in (("electrolysis unit", 2.5), ("fan", 3.0), ("valve set", 8.0), ("coolant pump", 15.0))))
    # with the campaign rule "hardware surprises" off, every hidden limit sits at the median of its distribution
    info("median life over rated life (1% failed at rated life), shape 2, 2.5, 3, 4: " + ", ".join(f"{(math.log(2)/-math.log(.99))**(1/b):.2f}" for b in (2, 2.5, 3, 4))
         + f"; median of a constant-rate mechanism {math.log(2):.3f} of its mean life")
    # long-lived probes: four functions, each one powered unit with a switched-off spare that ages at 0.1
    def probe(T, L):
        return (math.exp(-T / L) * (1 + 10 * (1 - math.exp(-0.1 * T / L)))) ** 4
    TP = (30.2, 49.3, 49.0)       # Pioneer 10 to its last telemetry; Voyager 1 and 2 to late 2026 (read)
    allp = lambda L: math.prod(probe(T, L) for T in TP)
    lo, hi = 10.0, 2000.0
    for _ in range(50):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if allp(mid) < 0.5 else (lo, mid)
    info(f"Pioneer 10, Voyager 1 and 2 all still working: chance {allp(50):.3f} with a 50-year mean life, 0.5 at {hi:.0f} years, {allp(CONV_LIFE):.2f} at {CONV_LIFE:.0f} years")
    case("FLR-F6", f"three long-lived probes all working, mean life {CONV_LIFE:.0f} years", allp(CONV_LIFE), 0.5, 0.5, "", "FIT", "ge")
    info(f"one probe without spares, four units of {CONV_LIFE:.0f} years: working after 35 and 45 years {math.exp(-4*35/CONV_LIFE):.2f}, {math.exp(-4*45/CONV_LIFE):.2f}; with spares {probe(35, CONV_LIFE):.2f}, {probe(45, CONV_LIFE):.2f}")
    # engines: the two start exposures of PRP-M7 at nominal conditions
    ps, pr = 1e-4 + 1e-4, 1e-6
    pe = 1 - math.exp(-(ps + pr * 160))
    info(f"mature pump-fed engine, starts 1e-4 + 1e-4 (PRP-M7) plus 1e-6/s for 160 s: {pe:.2e} per flight; nine engines {9*pe:.2e}; thirty-three {33*pe:.2e}")
    pe520 = 1 - math.exp(-(ps + pr * 520))
    mu = 405 * pe520
    info(f"405 Shuttle engine flights of 520 s: expected {mu:.2f} shutdowns; one happened (memory); chance of one or fewer "
         f"{poisson.cdf(1,mu):.2f}, of one or more {poisson.sf(0,mu):.2f}")


def m7_redundancy():
    head("FLR-M7 redundancy")
    p = 0.01
    lam = 0.001
    single = 1 - (1 - p) * (1 - lam)
    for n in (2, 3):
        ind = p**n
        com = 1 - (1 - lam) * (1 - p**n)
        info(f"{n} strings, 1% random each, 0.1% shared flaw: independent {ind:.1e}, with the flaw {com:.1e}, {com/ind:.0f} times worse")
    info(f"share of string failures that are common: {100*lam/single:.0f}% (generic beta factor is about 10%, memory)")
    n = 2_000_000
    a = draw(21, 1, np.arange(n)) < p
    b = draw(21, 2, np.arange(n)) < p
    c = draw(21, 3, np.arange(n)) < lam
    case("FLR-V9", "two strings with a shared flaw, 2 million missions", ((a | c) & (b | c)).mean(), 1 - (1 - lam) * (1 - p * p), 0.08, "")
    # voting
    q = 0.01
    info(f"three sensors, median vote, 1% bad each: wrong output {3*q*q*(1-q)+q**3:.1e}; two of two must agree to trip: false trip {q*q:.1e}, missed trip {2*q-q*q:.1e}")
    r3 = np.sort(np.random.default_rng(12).normal(size=(400_000, 3)), axis=1)
    info(f"healthy pairs of sensors that differ by more than 5 spreads of one: 1 in {1/math.erfc(5/2):.0f}; spread of the mean of two {1/math.sqrt(2):.2f}, of the middle one of three {r3[:, 1].std():.2f}")


# ------------------------------------------------------------ blast
SW = ((0.2, 2.9, (7.2106, -2.1069, -0.3229, 0.1117, 0.0685)), (2.9, 23.8, (7.59345, -3.05133, 0.40908, 0.02633, -0.01270)),
      (23.8, 198.5, (6.0536, -1.4066)))


def overpressure(Z):
    """Side-on overpressure in kPa at sea level, scaled distance in m/kg^(1/3)."""
    if Z > 198.5:                                                # past the end of the fit: the decay of a weak shock
        return overpressure(198.5) * (Z / 198.5) ** -1.1
    Z = max(Z, 0.2)
    for lo, hi, c in SW:
        if Z <= hi:
            x = math.log(Z)
            return math.exp(sum(k * x**i for i, k in enumerate(c)))


def z_for(p):
    lo, hi = math.log(0.2), math.log(1e5)
    for _ in range(50):
        mid = 0.5 * (lo + hi)
        if overpressure(math.exp(mid)) > p:
            lo = mid
        else:
            hi = mid
    return math.exp(0.5 * (lo + hi))


def warning_time(W, plim, acc=6 * 9.80665, tburn=3.0, d0=40.0):
    """Shortest warning for a capsule that starts d0 above the center and flies straight away."""
    def safe(tw):
        # blast front marched outward in 1 m steps
        r, t = 3.0, 0.0
        x = lambda s: d0 + (0.5 * acc * s * s if s < tburn else 0.5 * acc * tburn**2 + acc * tburn * (s - tburn))
        while r < 5000:
            P = overpressure(r / W ** (1 / 3))
            if r >= x(tw + t):
                return P <= plim
            t += 1.0 / (340.3 * math.sqrt(1 + 6 * P / (7 * 101.325)))
            r += 1.0
        return True
    lo, hi = 0.0, 30.0
    for _ in range(20):
        mid = 0.5 * (lo + hi)
        lo, hi = (lo, mid) if safe(mid) else (mid, hi)
    return hi


def m9_blast():
    head("FLR-M9 explosions")
    psi = 6.894757
    for K, pub in ((9, 12.0), (18, 3.5), (24, 2.3), (30, 1.7), (40, 1.2), (50, 0.9)):
        case("FLR-V10", f"overpressure at K{K} (ft/lb^1/3)", overpressure(K * 0.396684) / psi, pub, 0.10, "psi", "memory")
    print("          scaled distance, m/kg^1/3, for 200, 100, 69, 35, 14, 7, 1 kPa: " + ", ".join(f"{z_for(p):.2f}" for p in (200, 100, 69, 35, 14, 7, 1)))
    W = 1.5e6 / 4.184e6
    info(f"the fit ends at {overpressure(198.5)*1e3:.0f} Pa; a burst of 1.5 MJ, {W:.2f} kg of TNT, reaches that at {198.5*W**(1/3):.0f} m and gives {(p := overpressure(1000/W**(1/3))*1e3):.0f} Pa at 1 km, a peak of {20*math.log10(p/20e-6):.0f} dB")
    for nm, m, Y in (("30 t LOX/RP-1, fallback on pad", 30e3, .10), ("500 t LOX/RP-1, fallback on pad", 500e3, .10), ("500 t LOX/RP-1, siting value", 500e3, (0.2*226.8+0.1*273.2)/500),
                     ("2,700 t mostly LOX/RP-1, fallback", 2.7e6, .10), ("4,900 t LOX/methane, fallback", 4.9e6, .10), ("100 t LOX/hydrogen, siting value", 1e5, .14)):
        W = Y * m
        c = W ** (1 / 3)
        lb = m / 0.45359237
        D, dur = 9.56 * lb**0.325 * 0.3048, 0.196 * lb**0.349      # Gayle and Bransford, equations 6 and 7, read
        print(f"          {nm:36s} TNT {W/1e3:6.0f} t; 69 kPa {z_for(69)*c:5.0f} m; 35 kPa {z_for(35)*c:5.0f} m; 7 kPa {z_for(7)*c:5.0f} m; 1 kPa {z_for(1)*c/1e3:5.1f} km; "
              f"fireball {D:4.0f} m for {dur:4.1f} s; warning for 35 kPa {warning_time(W,35):.1f} s, for 100 kPa {warning_time(W,100):.1f} s")
    # altitude scaling
    W = 5e4
    for h, p0 in ((0, 101325.), (10e3, 26500.), (20e3, 5529.), (30e3, 1197.)):
        f = (101325 / p0) ** (1 / 3)
        R = 100.0
        info(f"50 t TNT at {h/1e3:.0f} km: overpressure 100 m away {overpressure(R/(W**(1/3)*f))*p0/101325:.0f} kPa")
    for d in (50, 200):
        E, m = 0.1 * 1e4 * 4.184e6, 1e4
        info(f"in vacuum, 10 t of propellant at 10% yield: gas push {math.sqrt(2*m*E)/(4*math.pi*d*d):.0f} Pa s at {d} m, "
             f"{math.sqrt(2*m*E)/(4*math.pi*d*d)*20/1e4:.2f} m/s on a 10 t craft of 20 m2")
    # fragments
    print("          steel thickness that a fragment just pierces (ballistic research laboratory formula, 17,400 in foot, pound and inch units):")
    brl = 17400 * 1.355818 / 0.0254**3
    info(f"the same constant in SI units: {brl:.3g}")
    for nm, m, v, d in (("turbine blade", .1, 400, .03), ("third of a turbine disk", 5, 300, .12), ("pump housing piece", 20, 150, .2)):
        E = 0.5 * m * v * v
        info(f"{nm}: {E/1e3:.0f} kJ, {1e3*(E/brl)**(2/3)/d:.1f} mm steel, {1.25e3*(E/brl)**(2/3)/d:.0f} mm to be sure of stopping it")
    for m in (1e3, 1e4, 1e5):
        lb = m / 0.45359237
        info(f"siting yield of {m/1e3:.0f} t of hydrogen and oxygen, larger of 8 W^(2/3) and 14%: {100*max(8*lb**(-1/3), .14):.0f}%")


# ------------------------------------------------------------ MMOD
def grun(m):
    """Meteoroids of at least m grams, per m2 per second, randomly tumbling plate, 1 au, no planet."""
    m = np.asarray(m, float)
    return (2.2e3 * m**0.306 + 15.0) ** -4.38 + 1.3e-9 * (m + 1e11 * m**2 + 1e27 * m**4) ** -0.36 + 1.3e-16 * (m + 1e6 * m**2) ** -0.85


def meteoroid(d_cm, rho=2.5, R_au=1.0, vesc=0.0, half_angle=0.0):
    """Meteoroids at least d wide, per m2 of cross-section per year: four times the one-sided plate flux."""
    m = math.pi / 6 * rho * d_cm**3
    v = 17.0 * R_au**-0.5
    f = max(R_au, 0.3) ** -1.8 if R_au < 3.5 else 3.5**-1.8
    return 4 * grun(m) * YEAR * f * (1 + (vesc / v) ** 2) * (1 + math.cos(half_angle)) / 2


HT = np.array([200, 300, 400, 500, 600, 700, 800, 900, 1000, 1200, 1400, 1600, 2000.])
D10 = np.array([1e-10, 6e-10, 2.0e-9, 6e-9, 1.3e-8, 2.0e-8, 4.2e-8, 3.2e-8, 2.4e-8, 1.0e-8, 1.4e-8, 4e-9, 1e-9])   # debris and dead satellites, per km3, larger than 10 cm
HA = np.array([200, 350, 400, 460, 480, 560, 580, 700, 900, 1150, 1180, 1220, 1250, 2000.])
A10 = np.array([1e-11, 3e-10, 8e-10, 3e-9, 1.55e-7, 1.55e-7, 5e-9, 3e-9, 5e-10, 1e-10, 1.5e-8, 1.5e-8, 1e-10, 1e-11])          # working satellites, per km3


def dens(h):
    return np.exp(np.interp(h, HT, np.log(D10)))


def act(h):
    return np.exp(np.interp(h, HA, np.log(A10)))



def debris(d_cm, h, growth_factor=1.0):
    """Debris at least d wide, per m2 of cross-section per year, reference year 2025."""
    f10 = float(dens(h)) * 10.0 * YEAR / 1e6
    if d_cm >= 10:
        s = (d_cm / 10) ** -2.5
    elif d_cm >= 1:
        s = (d_cm / 10) ** -1.38
    elif d_cm >= 0.1:
        s = 10**1.38 * d_cm**-2.0
    else:
        s = 10**1.38 * 100 * (d_cm / 0.1) ** -2.6
    return f10 * s * growth_factor


def whipple(V, th, tb, S, tw, sig, rhop=2.8, rhob=2.7):
    """Critical diameter in cm. Lengths cm, V km/s, sig ksi, densities g/cm3."""
    c = math.cos(th)
    Vn = V * c
    lo = lambda v: ((tw * math.sqrt(sig / 40) + tb) / (0.6 * c ** (5 / 3) * math.sqrt(rhop) * v ** (2 / 3))) ** (18 / 19)
    hi = lambda v: 3.918 * tw ** (2 / 3) * rhop ** (-1 / 3) * rhob ** (-1 / 9) * v ** (-2 / 3) * S ** (1 / 3) * (sig / 70) ** (1 / 3)
    if Vn <= 3:
        return lo(V)
    if Vn >= 7:
        return hi(Vn)
    return lo(3 / c) * (1.75 - Vn / 4) + hi(7) * (Vn / 4 - 0.75)


def stuffed(V, th, S, tw, sig, rhop=2.8, rhow=2.84, mb=1.33):
    """mb is the areal mass of bumper and stuffing together, g/cm2."""
    c = math.cos(th)
    v1, v2 = 2.6 * c**-0.5, 6.5 * c ** (-1 / 3)
    lo = lambda v: 2.35 * rhop**-0.5 * v ** (-2 / 3) * c ** (-4 / 3) * (tw * math.sqrt(sig / 40) + 0.37 * mb)
    hi = lambda v: 0.6 * (tw * rhow) ** (1 / 3) * rhop ** (-1 / 3) * v ** (-1 / 3) * c**-0.5 * S ** (2 / 3) * (sig / 40) ** (1 / 6)
    if V <= v1:
        return lo(V)
    if V >= v2:
        return hi(V)
    return lo(v1) + (hi(v2) - lo(v1)) * (V - v1) / (v2 - v1)


def single_wall(V, th, t, rhop=2.8, rhot=2.8, BH=120, Cs=5.1, k=1.8):
    """Largest particle, cm, that does not perforate a wall of t cm."""
    return (t / (k * 5.24 * BH**-0.25 * math.sqrt(rhop / rhot) * (V * math.cos(th) / Cs) ** (2 / 3))) ** (18 / 19)


def m10_mmod():
    head("FLR-M10 meteoroids and debris")
    for lm in (-12, -9, -6, -4, -3, 0):
        info(f"Gruen flux on one side of a tumbling plate, mass >= 1e{lm} g: {float(grun(10.0**lm)):.3e} /m2/s, {float(grun(10.0**lm))*YEAR:.3e} /m2/y")
    ang = lambda h: math.asin((6371 + 100) / (6371 + h))
    ve = lambda h: math.sqrt(2 * 398600.4355 / (6371 + h))
    info(f"400 km: focusing {1+(ve(400)/17)**2:.2f}, shielding {(1+math.cos(ang(400)))/2:.2f}")
    print("          per m2 of cross-section per year  >0.1 mm   >1 mm    >3 mm    >1 cm    >10 cm")
    for h in (400, 550, 800, 1000, 1400, 2000):
        print(f"          debris {h:5d} km          " + " ".join(f"{debris(d, h):8.1e}" for d in (.01, .1, .3, 1, 10)))
    print("          meteoroids, 400 km       " + " ".join(f"{meteoroid(d, vesc=ve(400), half_angle=ang(400)):8.1e}" for d in (.01, .1, .3, 1, 10)))
    print("          meteoroids, 1 au         " + " ".join(f"{meteoroid(d):8.1e}" for d in (.01, .1, .3, 1, 10)))
    print("          meteoroids, 2.7 au       " + " ".join(f"{meteoroid(d, R_au=2.7):8.1e}" for d in (.01, .1, .3, 1, 10)))
    # population check: integrate the model over the LEO shell
    h = np.linspace(200, 2000, 1801)
    g = 4 * math.pi * (6371 + h) ** 2
    case("FLR-F3", "debris and dead satellites over 10 cm, 200 to 2,000 km, table total", trap(dens(h) * g, h), 15000, 0.1, "", "FIT")
    case("FLR-F3", "working satellites, 200 to 2,000 km, table total", trap(act(h) * g, h), 10000, 0.1, "", "FIT")
    # shields
    case("FLR-V11a", "Whipple equation continuous at 3 km/s", whipple(3 - 1e-9, 0, .2, 10, .48, 57), whipple(3 + 1e-9, 0, .2, 10, .48, 57), 1e-6, "cm")
    case("FLR-V11a", "Whipple equation continuous at 7 km/s", whipple(7 - 1e-9, 0, .2, 10, .48, 57), whipple(7 + 1e-9, 0, .2, 10, .48, 57), 1e-3, "cm")
    case("FLR-V11b", "station laboratory shield, 7 km/s head-on, aluminum sphere", stuffed(7, 0, 11.4, .48, 52), 1.35, 0.1, "cm", "memory")
    sh = (("3 mm wall alone", lambda v, a, r=2.8: single_wall(v, a, .3, rhop=r)), ("4.8 mm wall alone", lambda v, a, r=2.8: single_wall(v, a, .48, rhop=r)),
          ("1 mm + 5 cm + 3 mm Whipple", lambda v, a, r=2.8: whipple(v, a, .1, 5, .3, 57, rhop=r)),
          ("2 mm + 10 cm + 4.8 mm Whipple", lambda v, a, r=2.8: whipple(v, a, .2, 10, .48, 57, rhop=r)),
          ("stuffed, 11.4 cm + 4.8 mm", lambda v, a, r=2.8: stuffed(v, a, 11.4, .48, 52, rhop=r)))
    VD, WD = (4., 8., 11., 14.), (.15, .25, .35, .25)
    AN, WA = [math.radians(x) for x in (15, 45, 70)], (.25, .5, .25)
    for nm, f in sh:
        rate = sum(wv * wa * (debris(f(v, a), 400)) for v, wv in zip(VD, WD) for a, wa in zip(AN, WA))
        ratem = sum(wa * meteoroid(f(20., a, 2.5), vesc=ve(400), half_angle=ang(400)) for a, wa in zip(AN, WA))
        r8 = sum(wv * wa * (debris(f(v, a), 800)) for v, wv in zip(VD, WD) for a, wa in zip(AN, WA))
        rm1 = sum(wa * meteoroid(f(20., a, 2.5)) for a, wa in zip(AN, WA))
        print(f"          {nm:32s} stops {f(3,0)*10:4.1f} mm at 3, {f(7,0)*10:4.1f} at 7, {f(11,0)*10:4.1f} at 11 km/s; "
              f"100 m2 for 10 y: 400 km {1000*(rate+ratem):.1e} (debris {100*rate/(rate+ratem):.0f}%), 800 km {1000*(r8+ratem):.1e}, cruise at 1 au {1000*rm1:.1e}")
    # conjunctions
    for h in (400, 550, 800):
        n = float(dens(h) + act(h))
        info(f"{h} km: tracked objects passing within 1 km {math.pi*n*10*YEAR:.1f} per year; collisions of a 100 m2 station with them, if nobody maneuvers, {n*10*YEAR*1e-4:.1e} per year")
    for d in (0.9, 1.0, 1.5):
        dc = whipple(10, 0, .2, 10, .48, 57)
        info(f"hole in the pressure wall behind the 2 mm Whipple shield from {10*d:.0f} mm debris at 10 km/s (stops {10*dc:.1f} mm): {30*(d**3-dc**3)**(1/3):.0f} mm")


def m11_breakup():
    head("FLR-M11 breakup and debris growth")
    N = lambda M, L: 0.1 * M**0.75 * L**-1.71
    for cid, nm, M, pub, src in (("FLR-V12a", "Iridium 33 and Cosmos 2251 (560 + 900 kg)", 1460, 2375, "read"), ("FLR-V12c", "Fengyun-1C (880 kg)", 880, 3549, "read"),
                                 ("FLR-V12b", "Cosmos 1408 (2,000 kg)", 2000, 1562, "read")):
        case(cid, nm + ", pieces over 10 cm", N(M, 0.1), pub, 2.0, "", src, "ratio")
    info(f"Whole catastrophic collision of 1,460 kg: {N(1460,.01):.0f} pieces over 1 cm, {N(1460,.001):.2g} over 1 mm")
    info(f"explosion of a spent stage: {6*.1**-1.6:.0f} pieces over 10 cm, {6*.01**-1.6:.0f} over 1 cm")
    info(f"catastrophic if energy exceeds 40 J/g: at 10 km/s, projectile over {40e3/(0.5*1e8)*1000:.2f} kg per tonne of target")

    # shell model, 200 km shells from 200 to 2,000 km
    edges = np.arange(200, 2001, 200.)
    mid = 0.5 * (edges[1:] + edges[:-1])
    V = 4 / 3 * math.pi * ((6371 + edges[1:]) ** 3 - (6371 + edges[:-1]) ** 3)
    tau = np.array([0.4, 9, 110, 900, 4000, 1e4, 2e4, 4e4, 8e4])       # years for A/m = 0.01 m2/kg to fall one shell

    def run(I0, F0, years, launch=0.0, pmd=0.9, launch_shell=1, dt=0.1, area=10.0):
        I, F, coll, hist = I0.astype(float).copy(), F0.astype(float).copy(), 0.0, []
        spread = np.array([0.15, 0.7, 0.15])
        for k in range(int(round(years / dt))):
            sII, sIF = 4 * area * 1e-6, area * 1e-6 * 1.05
            cII = 0.5 * I * I * sII * 10 * YEAR / V
            cIF = I * F * sIF * 10 * YEAR / V * 0.3        # share of fragments heavy enough to destroy a 900 kg target
            new = cII * N(1800, .1) + cIF * N(900, .1)
            src = np.convolve(new, spread, "same")
            dI, dF = I / tau, F / (tau / 6)
            I += dt * (-dI + np.r_[dI[1:], 0] - 2 * cII - cIF)
            F += dt * (-dF + np.r_[dF[1:], 0] + src)
            if launch:
                I[launch_shell] += dt * launch * (1 - pmd)
            coll += dt * (cII + cIF).sum()
            hist.append(((I + F).sum(), coll))
        return I, F, np.array(hist)

    I0 = np.array([30, 250, 850, 1000, 300, 150, 420, 60, 20])          # intact objects, about 2005 (Tuned to totals)
    F0 = np.array([40, 350, 1500, 1900, 800, 350, 650, 120, 50])
    info(f"starting population about 2005: {I0.sum()} intact, {F0.sum()} fragments")
    H10 = run(I0, F0, 200)[2]
    case("FLR-V13b", "collisions in 200 years, no launches, 10 m2 per object, untuned", H10[-1, 1], 10.8, 2.0, "", "read", "ratio")
    a, b = 1.0, 10.0
    for _ in range(12):
        ar = 0.5 * (a + b)
        a, b = (ar, b) if run(I0, F0, 200, area=ar)[2][-1, 1] < 10.8 else (a, ar)
    run0 = run
    run = lambda *x, **k: run0(*x, area=ar, **k)
    I, F, H = run(I0, F0, 200)
    H2 = run(I0, F0, 200, dt=0.05)[2]
    info(f"mean collision area that gives 10.8: {ar:.1f} m2")
    case("FLR-F4", "collisions in 200 years with that area", H[-1, 1], 10.8, 0.01, "", "FIT")
    mu = H[199, 1]
    pv = min(1, 2 * min(poisson.cdf(1, mu), poisson.sf(0, mu)))
    info(f"expected catastrophic collisions 2005 to 2025: {mu:.2f}; one happened, Iridium 33 and Cosmos 2251 in 2009")
    case("FLR-V13c", "collisions 2005 to 2025 against the one observed, p-value", pv, 1, 0.05, "", "read", "ge")
    info(f"no launches after 2005: total after 0, 50, 100, 200 y: {I0.sum()+F0.sum()}, {H[499,0]:.0f}, {H[999,0]:.0f}, {H[-1,0]:.0f}; collisions {H[-1,1]:.1f}")
    case("FLR-V13a", "population after 200 years, 0.1 y against 0.05 y steps", H[-1, 0], H2[-1, 0], 0.01, "")
    info(f"population after 50 years over start x{H[499,0]/(I0.sum()+F0.sum()):.2f}, after 200 years x{H[-1,0]/(I0.sum()+F0.sum()):.2f}")
    info("population after 200 years over start, by shell: " + ", ".join(f"{m:.0f} km x{(a+b)/(c+d):.2f}" for m, a, b, c, d in zip(mid, I, F, I0, F0)))
    I25 = np.array([50, 400, 1000, 1100, 420, 170, 450, 70, 20.])       # dead satellites and stages, 2025
    F25 = np.array([100, 700, 2900, 4300, 1500, 500, 900, 200, 80.])
    info(f"2025 start: {I25.sum():.0f} dead intact, {F25.sum():.0f} fragments; working satellites avoid collisions and are left out")
    for shell, nm in ((1, "400 to 600"), (2, "600 to 800"), (3, "800 to 1,000")):
        for pmd in (0.5, 0.9, 0.99):
            Hx = run(I25, F25, 100, launch=2000, pmd=pmd, launch_shell=shell)[2]
            info(f"2,000 satellites a year at {nm} km, {100*pmd:.0f}% removed at end of life: fragments there after 25, 50, 100 y "
                 + ", ".join(f"x{run(I25, F25, y, launch=2000, pmd=pmd, launch_shell=shell)[1][shell]/F25[shell]:.1f}" for y in (25, 50, 100)) + f"; collisions in 100 y {Hx[-1,1]:.0f}")


def fixtures():
    head("Traceable-cause fixtures")
    T = np.array([66, 70, 69, 68, 67, 72, 73, 70, 57, 63, 70, 78, 67, 53, 67, 75, 70, 81, 76, 79, 75, 76, 58.])
    y = np.array([0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 2, 0, 1.])
    X, b = np.c_[np.ones(23), T - 70], np.zeros(2)
    for _ in range(30):
        p = 1 / (1 + np.exp(-X @ b))
        b = b + np.linalg.solve(X.T @ (X * (6 * p * (1 - p))[:, None]), X.T @ (y - 6 * p))
    a, c = b[0] - 70 * b[1], b[1]
    case("FLR-V14", "Shuttle O-ring distress fit, intercept", a, 5.085, 0.01, "", "memory")
    case("FLR-V14", "Shuttle O-ring distress fit, slope per deg F", c, -0.1156, 0.01, "", "memory")
    for t in (31, 53, 75):
        info(f"at {t} F: chance of distress per O-ring {1/(1+math.exp(-a-c*t)):.3f}, expected of 6: {6/(1+math.exp(-a-c*t)):.2f}")
    case("FLR-V14b", "damaged flights at 63 F or colder in the flight table", float(((T <= 63) & (y > 0)).sum()), 4, 0, "", "read", "abs")
    case("FLR-V14b", "damaged flights at 66 F or warmer in the flight table", float(((T >= 66) & (y > 0)).sum()), 3, 0, "", "read", "abs")
    med, scl = -a / c, -1 / c
    info(f"hidden limit temperature per seal: median {med:.1f} F = {(med-32)/1.8+273.15:.1f} K, logistic scale {scl/1.8:.1f} K")
    # a joint leaks when it is more than 15 K below its seal's own limit (Tuned)
    leak = lambda t: 1 / (1 + math.exp((t + 27 - med) / scl))
    exp23 = sum(1 - (1 - leak(t)) ** 6 for t in T)
    info(f"leak rule, 15 K below the limit: chance per flight with six joints at 31 F {1-(1-leak(31))**6:.2f}, at 53 F {1-(1-leak(53))**6:.3f}, at 75 F {1-(1-leak(75))**6:.3f}; "
         f"expected in the 23 earlier flights {exp23:.2f}, none happened")
    E = 0.5 * 1.67 * 0.45359237 * (775 * .3048) ** 2
    info(f"Columbia foam, 1.67 lb at 775 ft/s: {E/1e3:.1f} kJ")
    info("strut that breaks at 0.20 of its rated load: a sound one with 12% scatter never breaks below "
         f"{(1-.36)/(1-norm.ppf(.99)*.12):.2f} of it, so only a flawed part explains the break")
    info(f"Mars Climate Orbiter: 1 lbf s = {4.4482216:.4f} N s")
    v = 32767
    def int16(x):
        if not -32768 <= x <= 32767:
            raise OverflowError
        return int(x)
    hits = 0
    for scale in (1.0, 5.0):
        try:
            int16(8000 * scale)
        except OverflowError:
            hits += 1
    info(f"16-bit channel: 8,000 fits and 40,000 does not ({hits} overflow in two tries); an illustration of F36, not a validation")


def m8_propagation():
    head("FLR-M8 propagation")
    need = 0.35
    for nm, tg in (("turbine blade loss", .02), ("pump overspeed", .1), ("instability burn-through", .5), ("nozzle side load", .5),
                   ("bearing or seal distress", 5), ("wall burn-through", 10), ("hot-gas leak", 30)):
        info(f"{nm}: median growth {tg} s, contained by a redline and shutdown taking {need} s in {100*norm.cdf(math.log(tg/need)/0.5):.1f}% of units")
    # instruments: constant rate per second of firing, and build defects at ten times the chance of an average component
    for t in (30, 160):
        info(f"ten engine sensors with a mean life of 3e5 s: one fails in {100*-math.expm1(-10*t/3e5):.2f}% of {t} s firings")
    info("chance that a sensor is built wrong, levels A to D, %: " + ", ".join(f"{100*10*d/200:.3f}" for d in (.001, .005, .021, .05)))
    # engine bay leak against purge, by volume
    for nm, M, lfl in (("hydrogen", 2.016, .04), ("methane", 16.04, .05), ("alcohol vapor", 46.07, .033)):
        purge = 1.0 / 28.01
        q = lfl * purge / (1 - lfl)
        info(f"{nm} leak that reaches its lower flammability limit against 1 kg/s of nitrogen: {1e3*q*M:.0f} g/s")
    # people
    def perr(PF, P0=0.001):                 # CRW-M19 of document 07
        f = min(100.0, math.exp(6.44 * (1 - PF)))
        return P0 * f / (P0 * (f - 1) + 1)
    for PF in (1.0, 0.75, 0.61):
        info(f"performance factor {PF}: " + ", ".join(f"{nm} {1000*perr(PF)*k:.2f}" for nm, k in (("from memory", 1.0), ("checklist", .3), ("checklist and second person", .06)))
             + " errors per 1,000 critical actions")
    from datetime import date
    for nm, a, b in (("Challenger", date(1986, 1, 28), date(1988, 9, 29)), ("Columbia", date(2003, 2, 1), date(2005, 7, 26)), ("Ariane 501", date(1996, 6, 4), date(1997, 10, 30)),
                     ("Falcon 9 CRS-7", date(2015, 6, 28), date(2015, 12, 22)), ("Falcon 9 AMOS-6", date(2016, 9, 1), date(2017, 1, 14))):
        info(f"{nm}: {(b-a).days} days to the next flight")


def main():
    np.seterr(all="ignore")
    m2_invariance()
    m3_cells()
    m4_strength()
    m5_growth()
    m6_parts()
    m7_redundancy()
    m8_propagation()
    m9_blast()
    m10_mmod()
    m11_breakup()
    fixtures()
    real = [r for r in results if r[5] != "FIT"]
    miss = [r for r in real if not r[4]]
    print(f"\n{len(real)} comparisons, {len(real)-len(miss)} PASS, {len(miss)} MISS; {len(results)-len(real)} fits not counted")
    for r in miss:
        print(f"  MISS {r[0]} {r[1]}: {r[2]:.4g} against {r[3]:.4g}")


if __name__ == "__main__":
    main()
