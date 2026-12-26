"""Evidence for docs/simulation/08-space-weather-and-radiation.md.

This is design evidence, not game code, and nothing in the game may import it.
It implements the simplified equations of document 08 (identifiers SWX-M1 to
SWX-M15), reproduces every worked number in the document and runs every
validation case marked "checked" (SWX-V..). A case whose input or tolerance was
chosen with the answer in view is printed as FIT and is not counted as a pass.
Python standard library and numpy only.

Embedded data and where they come from:
  ANN   yearly means of sunspot number, adjusted F10.7 and Ap, 1958-2024, from the
        CelesTrak space weather file SW-All.txt (updated 21 July 2025).
  EARLY the same for 1951-1957, from the GFZ file Kp_ap_Ap_SN_F107_since_1932.txt, over the
        days on which F10.7 was measured.
  G70, G25  IGRF-14 coefficients to degree 8 for 1970 and 2025.
  PMAX, PMIN, EMAX, EQ, CELL  dose behind aluminum made offline from NASA AP8/AE8
        fluxes and the NIST SHIELDOSE-2 dose kernels, both as shipped in the IRBEM
        library. The reference values in SWX-V9 come from the same tool.
  SD2_KING  SHIELDOSE-2 output for the August 1972 spectrum, used as a reference.
"""
import math, time
import numpy as np

T_START = time.time()
RESULTS = []
def case(cid, what, got, pub, tol, unit="", relative=True, note=""):
    err = (got - pub) / pub if relative else got - pub
    ok = abs(err) <= tol
    RESULTS.append((cid, ok))
    e = f"{100*err:+.1f}%" if relative else f"{err:+.3g}"
    t = f"{100*tol:g}%" if relative else f"{tol:g}"
    print(f"{cid:9s} {what:58s} computed {got:10.4g} published {pub:9.4g} {unit:10s} error {e:>8s} tol {t:>5s} {'PASS' if ok else 'MISS'} {note}")
def limit(cid, what, got, lo, hi, unit="", note=""):
    ok = lo <= got <= hi
    RESULTS.append((cid, ok))
    print(f"{cid:9s} {what:58s} computed {got:10.4g} published {lo:g} to {hi:g} {unit:8s} {'PASS' if ok else 'MISS'} {note}")
FITS = []
def fit(cid, what, got, ref, unit="", note=""):
    FITS.append(cid)
    print(f"{cid:9s} {what:58s} computed {got:10.4g} reference {ref} {unit:8s} FIT, not counted {note}")
def info(txt): print("          " + txt)
def head(t): print("\n== " + t)
trap = np.trapezoid
AU = 149597870.700      # km
RSUN = 695700.0         # km
MP = 1.67262192e-27; ME = 9.1093837e-31; QE = 1.602176634e-19; EPS0 = 8.8541878e-12
MEV_P = 938.27209; MEV_E = 0.51099895
OMEGA_SUN = 2.86533e-6  # rad/s, sidereal, 25.38 days
DAY = 86400.0

ANN = [(1958,261.7,232.0,19.2),(1959,225.1,210.0,21.3),(1960,159.0,162.1,23.7),(1961,76.7,105.7,14.4),(1962,53.4,90.2,12.3),(1963,39.9,81.2,12.6),(1964,15.0,72.5,10.0),(1965,22.0,76.4,7.7),(1966,66.8,102.2,10.3),(1967,132.9,143.2,12.0),(1968,150.0,149.1,13.5),(1969,149.4,151.1,11.4),(1970,148.0,156.0,12.0),(1971,94.4,118.2,11.3),(1972,97.7,121.1,12.6),(1973,54.1,93.4,17.0),(1974,49.2,86.7,19.6),(1975,22.5,76.1,13.9),(1976,18.4,73.4,12.9),(1977,39.3,86.9,11.9),(1978,131.0,143.5,16.9),(1979,220.1,191.6,14.5),(1980,218.8,198.5,11.1),(1981,199.0,202.6,16.3),(1982,162.4,173.0,22.4),(1983,91.0,119.9,18.5),(1984,60.6,101.0,18.8),(1985,20.6,74.7,13.8),(1986,14.8,74.0,12.5),(1987,33.9,85.4,10.9),(1988,122.7,141.0,12.7),(1989,211.1,213.3,19.4),(1990,191.8,189.5,16.2),(1991,203.3,207.3,23.4),(1992,133.1,150.0,16.5),(1993,76.1,109.6,15.0),(1994,44.9,85.6,18.1),(1995,25.1,77.2,12.6),(1996,11.6,72.1,9.3),(1997,28.9,80.9,8.4),(1998,88.3,118.0,12.0),(1999,136.3,153.3,12.5),(2000,174.0,180.1,15.0),(2001,170.3,181.4,12.9),(2002,163.6,179.5,13.1),(2003,99.3,127.8,21.8),(2004,65.4,106.7,13.4),(2005,45.8,91.7,13.5),(2006,24.7,80.1,8.5),(2007,12.6,73.1,7.5),(2008,4.2,69.0,6.9),(2009,4.8,70.5,4.0),(2010,24.9,80.0,6.0),(2011,80.8,113.2,7.5),(2012,84.5,120.1,9.1),(2013,94.0,122.6,7.6),(2014,113.3,145.4,7.7),(2015,69.8,117.5,12.2),(2016,39.9,88.8,10.5),(2017,21.7,76.9,10.3),(2018,7.0,70.0,6.9),(2019,3.6,69.7,6.1),(2020,8.7,73.7,5.2),(2021,29.6,81.7,7.2),(2022,83.2,124.3,10.1),(2023,125.5,158.7,10.8),(2024,154.7,191.1,11.7)]
ANN = np.array(ANN)
EARLY = np.array([(1951, 98.3, 119.7), (1952, 45.0, 85.7), (1953, 20.1, 73.9), (1954, 6.6, 70.3), (1955, 54.2, 95.6), (1956, 200.7, 184.7), (1957, 269.3, 232.8)])
def R_hist(t):
    "smoothed sunspot number from yearly means, linear between mid-years"
    return np.interp(t, ANN[:, 0] + 0.5, ANN[:, 1])

# ----------------------------------------------------------------------------- M1
head("SWX-M1 solar cycle")
def cycle_params(A):
    "peak sunspot number A -> a (per month^3), b (months); 12 fixed-point passes"
    b = 50.0
    for _ in range(12):
        a = A / (0.5038 * b**3); b = 27.12 + 27.50 / (1e3 * a)**0.25
    return a, b
def ssn(m, A):
    "smoothed sunspot number, m months after cycle start"
    a, b = cycle_params(A); m = np.maximum(m, 0.0)
    return a * m**3 / (np.exp((m / b)**2) - 0.71)
for A in (110.0, 180.0, 230.0):
    a, b = cycle_params(A); m = np.arange(0, 160, 0.25); s = ssn(m, A)
    info(f"A={A:.0f}: a={a*1e3:.3f}e-3 /month^3, b={b:.1f} months, peak {s.max():.1f} at {m[s.argmax()]/12:.2f} yr")
tr = ANN[:, 0] <= 1990; te = ~tr
c = np.polyfit(ANN[tr, 1], ANN[tr, 2], 1)
info(f"F10.7 yearly fit on 1958-1990: {c[1]:.1f} + {c[0]:.3f} S (document uses 62.5 + 0.66 S)")
pred = 62.5 + 0.66 * ANN[te, 1]
rms = float(np.sqrt(np.mean(((pred - ANN[te, 2]) / ANN[te, 2])**2)))
fit("SWX-V1", "F10.7 = 62.5+0.66 S, rms error on 1991-2024 yearly means", 100*rms, "5", "%", "(coefficients were set on the daily record of the whole period)")
pred2 = c[1] + c[0] * ANN[te, 1]
info(f"the 1958-1990 yearly fit alone, applied to 1991-2024: rms error {100*float(np.sqrt(np.mean(((pred2 - ANN[te, 2]) / ANN[te, 2])**2))):.1f}%")

r_ = (62.5 + 0.66 * EARLY[:, 1]) / EARLY[:, 2] - 1
limit("SWX-V1b", "the same on 1951-1957, which no fit used, V1's limit", 100*float(np.sqrt((r_**2).mean())), 0, 5, "%", f"(mean {100*r_.mean():+.1f}%)")
two = np.concatenate([EARLY, ANN[:, :3]]); back = np.maximum((two[:, 2] - 62.5) / 0.66, 0); e_ = back - two[:, 1]
info(f"S from yearly F10.7, (F-62.5)/0.66, 1951-2024: rms error {np.sqrt((e_**2).mean()):.1f}, worst {e_[np.abs(e_).argmax()]:+.1f} in {two[np.abs(e_).argmax(), 0]:.0f}; "
     f"years with S below 20: recorded mean {two[two[:, 1] < 20, 1].mean():.1f}, from F10.7 {back[two[:, 1] < 20].mean():.1f}; years above 150: {two[two[:, 1] > 150, 1].mean():.0f} and {back[two[:, 1] > 150].mean():.0f}")

# ----------------------------------------------------------------------------- M2
head("SWX-M2 flares")
def flares_per_cycle(F): return 2000 * (F / 1e-5)**-1.02 * math.exp(-(F - 1e-5) / 1e-3)
case("SWX-V2a", "M5 or larger flares per cycle", flares_per_cycle(5e-5), 350, 0.2)
fit("SWX-V2b", "X10 or larger flares per cycle", flares_per_cycle(1e-3), "8", "", "(the cutoff flux was chosen against this count)")
limit("SWX-V2c", "X20 or larger flares per cycle", flares_per_cycle(2e-3), 0, 1, "", "(scale says fewer than 1)")
info(f"X1 per cycle {flares_per_cycle(1e-4):.0f} (fitted to 175)")
meanS = float(np.mean(ANN[:, 1])); info(f"mean yearly sunspot number 1958-2024 {meanS:.1f}; M1 rate = 0.0063*S per day -> {0.0063*180:.2f}/day at S=180, {0.0063*82*4018:.0f} per cycle at mean S 82")

# ----------------------------------------------------------------------------- M4
head("SWX-M4 ambient solar wind")
def v_wind(r_rs, vinf): return vinf * np.sqrt(np.maximum(1 - np.exp(-(r_rs - 4.5) / 15.2), 0))
def n_leblanc(r_rs): return 3.3e5 * r_rs**-2.0 + 4.1e6 * r_rs**-4.0 + 8.0e7 * r_rs**-6.0
def spiral(r_au, V, lat=0.0): return math.degrees(math.atan(OMEGA_SUN * (r_au * AU - 10 * RSUN) * math.cos(lat) / V))
case("SWX-V3", "Parker spiral angle at 1 au, 400 km/s", spiral(1.0, 400), 45, 0.05, "deg")
info(f"spiral angle: 0.39 au {spiral(.387,400):.1f}, 1.52 au {spiral(1.524,400):.1f}, 5.2 au {spiral(5.2,400):.1f}, 30 au {spiral(30,400):.2f} deg")
def parker_length(r_au, V):
    "arc length of the spiral from the Sun, au"
    b = V / OMEGA_SUN / AU; x = r_au / b
    return 0.5 * b * (x * math.sqrt(1 + x * x) + math.asinh(x))
info(f"spiral arc length to 1 au at 400 km/s {parker_length(1,400):.3f} au; to 1.52 au {parker_length(1.524,400):.3f}; to 5.2 au {parker_length(5.2,400):.2f}")
info(f"Leblanc density at 1 au {n_leblanc(AU/RSUN):.2f} /cm3; at 35.7 Rs {n_leblanc(35.7):.0f}; at 9.86 Rs {n_leblanc(9.86):.0f}")
info(f"wind speed profile, 400 km/s stream: 10 Rs {v_wind(10,400):.0f}, 20 Rs {v_wind(20,400):.0f}, 35.7 Rs {v_wind(35.7,400):.0f}, 60 Rs {v_wind(60,400):.0f} km/s")
def P_long(t): return 1.3 + 0.009 * R_hist(t - 1.5)      # nPa at 1 au
info("long-term dynamic pressure, nPa: " + ", ".join(f"{y} {P_long(y+.5):.2f}" for y in (1991, 2003, 2009, 2015, 2020)))
def n_from_P(P, V): return P * 1e-9 / (1.16 * MP * (V * 1e3)**2) / 1e6
info(f"density at 1 au for 2.0 nPa and 430 km/s: {n_from_P(2.0,430):.2f} /cm3")
def slow(r): return 1 - 0.16 * np.minimum(r / 80.0, 1.2)
def n_out(r, P=2.0, V=430.0): return n_from_P(P, V) / r**2 / slow(r)
limit("SWX-V4", "proton density just inside the termination shock, 80 au", 1e3*n_out(80.0, 1.5), 0.6, 1.5, "1e-3/cm3", "(range unconfirmed)")

# ----------------------------------------------------------------------------- M3
head("SWX-M3 coronal mass ejections: drag-based travel")
def dbm(v0, w, g, r_au=1.0, r0=20.0):
    "arrival time (h) counted from launch, speed at arrival; 25 Newton passes"
    r = r_au * AU; R0 = r0 * RSUN; s = 1.0 if v0 >= w else -1.0
    t = (r - R0) / max(0.5 * (v0 + w), 100.0)
    for _ in range(25):
        x = 1 + s * g * (v0 - w) * t
        t -= (s / g * math.log(x) + w * t + R0 - r) / ((v0 - w) / x + w)
    x = 1 + s * g * (v0 - w) * t
    return (t + (R0 - RSUN) / v0) / 3600, (v0 - w) / x + w
for v0 in (300, 500, 800, 1200, 1800, 2500, 3300):
    t, v = dbm(v0, 420, 0.2e-7); info(f"v0={v0:5d}: {t:6.1f} h ({t/24:.2f} d), arrives at {v:.0f} km/s; to 1.52 au {dbm(v0,420,.2e-7,1.524)[0]/24:.2f} d, to 5.2 au {dbm(v0,420,.2e-7,5.2)[0]/24:.1f} d")
def v0_for(T, w, g):
    lo, hi = 800.0, 6000.0
    for _ in range(50):
        m = .5 * (lo + hi)
        if dbm(m, w, g)[0] > T: lo = m
        else: hi = m
    return .5 * (lo + hi)
info(f"launch speed the model needs for a 17.6 h Carrington transit: {v0_for(17.6,420,.2e-7):.0f} km/s in quiet wind; {v0_for(17.6,600,.1e-7):.0f} km/s in a path swept by an earlier ejection (w 600, gamma 0.1e-7)")
t, v = dbm(2459, 600, 0.1e-7)
case("SWX-V5", "28 Oct 2003 ejection, 2459 km/s, swept path: travel time", t, 19.0, 0.2, "h", "(input and time unconfirmed)")

def arrival_error(v0, n=4000, seed=3):
    "standard deviation (h) of arrival time when speed, drag and wind are known only roughly"
    r = np.random.default_rng(seed); z = r.standard_normal((n, 3))
    return float(np.std([dbm(v0*math.exp(.15*a), 420*math.exp(.12*c), .2e-7*math.exp(.4*b))[0] for a, b, c in z]))
info("arrival error from 15% in speed, 12% in wind and 0.4 (log) in drag: " + ", ".join(f"{v} km/s {arrival_error(v):.1f} h" for v in (500, 1000, 2000)))

# ----------------------------------------------------------------------------- M5
head("SWX-M5 solar particle events")
def Rig(T): return np.sqrt(T * (T + 2 * MEV_P))           # MV, protons, T in MeV
def dRdT(T): return (T + MEV_P) / Rig(T)
R18, R10, R30 = Rig(18.0), Rig(10.0), Rig(30.0)
info(f"rigidity of 10, 18, 30, 100 MeV protons: {R10:.1f}, {R18:.1f}, {R30:.1f}, {Rig(100.0):.1f} MV; dR/dT at 18 MeV {dRdT(18.0):.3f} MV/MeV")
def pfu10(j18, R0): return j18 * R0 / dRdT(18.0) * np.exp((R18 - R10) / R0)
def connect(v0, dlon): return 0.013 * np.exp(0.0036 * v0 - dlon**2 / (2 * 43.0**2))
info(f"2000 km/s ejection, perfect connection: {connect(2000,0):.1f} protons/(MeV s cm2 sr) near 18 MeV, {pfu10(connect(2000,0),80):.0f} pfu above 10 MeV; at 90 deg {pfu10(connect(2000,90),80):.0f} pfu")
def sep_sim(ncyc=400, seed=11):
    rg = np.random.default_rng(seed); N = 0
    for _ in range(ncyc):
        A = np.clip(rg.normal(179, 57), 80, 300); s = np.maximum(ssn(np.arange(132) + 6.0, A), 3)
        N += rg.poisson(((0.5 + 0.022 * s) * 30.44).sum())
    v = np.minimum(400 * np.exp(0.55 * rg.standard_normal(N)), 3500)
    dl = rg.uniform(-180, 180, N); R0 = np.clip(80 * np.exp(0.35 * rg.standard_normal(N)), 35, 250)
    p = 1 / (1 + np.exp(-(v - 1500) / 150))
    J = connect(v, dl) * 10**rg.standard_normal(N) * (rg.random(N) < p)
    F = 4*np.pi*J * R0/dRdT(18.0) * np.exp((R18 - R30)/R0) * sep_time(dl)[1]*3600      # protons/cm2 above 30 MeV
    sat = 1 / (1 + F / 8e9)                                   # saturation, tuned; scales intensity and fluence alike
    return N / ncyc, v, pfu10(J, R0) * sat, F * sat, R0
def sep_time(dl, r=1.0):
    "hours from onset to peak, and effective duration (fluence / peak rate), for a source dl degrees off the best connection, r au from the Sun"
    tr = 3.0 * r * (1 + (dl/60.0)**2); td = 10.0 * r; t = tr
    for _ in range(12): t = tr * np.sqrt(np.log(1 + 2*t*td/tr**2))
    k = tr / (2*td); er = np.vectorize(math.erfc)(k)
    return t, (td - tr*math.sqrt(math.pi)/2*np.exp(k*k)*er) / ((1 - np.exp(-(t/tr)**2)) * np.exp(-t/td))
nper, vcme, F10, F30, R0s = sep_sim()
info(f"ejections per cycle {nper:.0f}; mean speed {vcme.mean():.0f} km/s; faster than 1000/1500/2000/2500 km/s: " + "/".join(f"{(vcme>x).sum()/400:.0f}" for x in (1000,1500,2000,2500)))
cnt = {x: (F10 >= x).sum() / 400 for x in (10, 100, 1e3, 1e4, 1e5)}
info(f"S1 events per cycle {cnt[10]:.0f} (threshold speed 1500 km/s was tuned to 50)")
case("SWX-V6a", "S2 events (100 pfu) per cycle at Earth", cnt[100], 25, 0.3)
case("SWX-V6b", "S3 events (1000 pfu) per cycle at Earth", cnt[1e3], 10, 0.3)
case("SWX-V6c", "S4 events (10,000 pfu) per cycle at Earth", cnt[1e4], 3, 0.3)
fit("SWX-V6d", "S5 events (100,000 pfu) per cycle at Earth", cnt[1e5], "under 1", "", "(the saturation caps intensity near 47,000 pfu)")
def t_onset(T, r_au=1.0, V=400.0, dlon=0.0):
    "minutes after launch until the first protons of energy T (MeV) arrive"
    g = 1 + T / MEV_P; beta = math.sqrt(1 - 1 / g**2)
    return 15 + 1.2 * parker_length(r_au, V) * AU / (beta * 299792.458) / 60 + 180 * (dlon / 60)**2
info("first arrival at 1 au, minutes after launch: " + ", ".join(f"{T} MeV {t_onset(T):.0f}" for T in (10, 30, 100, 500)) + f"; 100 MeV at 90 deg off {t_onset(100,1,400,90):.0f}")
prof = lambda x, tr, td: (1 - np.exp(-(x / tr)**2)) * np.exp(-x / td)
info("time from onset to peak / effective duration, h: " + ", ".join(f"{d} deg off {sep_time(float(d))[0]:.1f}/{sep_time(float(d))[1]:.1f}" for d in (0, 60, 120)))
x60 = np.arange(0, 200, 1/60) + 1/120; tpk, tef = sep_time(0.0)
case("SWX-V21a", "event fluence, closed form against 60 s steps", tef, prof(x60, 3.0, 10.0).sum()/60/prof(tpk, 3.0, 10.0), 1e-6, "h")
info(f"fluence above 30 MeV: events per cycle over 1e9: {(F30>1e9).sum()/400:.2f}; over 5e9: {(F30>5e9).sum()/400:.2f}; over 7e9: {(F30>7e9).sum()/400:.2f} protons/cm2")
limit("SWX-V6e", "events per cycle with more than 1e9 protons/cm2 over 30 MeV", (F30>1e9).sum()/400, 1.5, 3.0, "", "(range from remembered event lists, unconfirmed)")

# ----------------------------------------------------------------------------- M6
head("SWX-M6 geomagnetic activity from the wind")
APT = np.array([0,2,3,4,5,6,7,9,12,15,18,22,27,32,39,48,56,67,80,94,111,132,154,179,207,236,300,400])
def ou(rg, N, tau):
    a = math.exp(-1 / tau); e = math.sqrt(1 - a * a) * rg.standard_normal(N); y = np.empty(N); s = 0.0
    for i in range(N): s = a * s + e[i]; y[i] = s
    return y
def coupling(V, By, Bz): 
    BT = np.sqrt(By**2 + Bz**2) + 1e-6
    f = V**(4/3) * BT**(2/3) * ((1 - Bz / BT) / 2)**(4/3)
    return f / (1 + f / 8.8e4)
def kp_raw(f, n, V): return 0.05 + 2.244e-4 * f + 2.844e-6 * np.sqrt(n) * V**2
def kp_soft(K): return np.where(K > 5, 5 + 4 * (1 - np.exp(-(K - 5) / 5.4)), K)
def dst_step(x, V, Bz, dt=1.0):
    E = V * max(-Bz, 0) * 1e-3; Q = -4.4 * (E - 0.49) if E > 0.49 else 0.0
    tau = 2.40 * math.exp(9.74 / (4.69 + E)); a = math.exp(-dt / tau)
    return x * a + Q * tau * (1 - a)
def storm_sim(A, seed, yrs=11):
    rg = np.random.default_rng(seed); H = int(yrs * 8766); th = np.arange(H); m = th / 730.5
    S = np.maximum(ssn(m + 6, A), 3.0); vs = 342.0
    V = vs + 15 * np.sin(2 * np.pi * th / 654.6 + 1); C = np.zeros(H); nrot = H // 654 + 1; streams = []
    for j in range(nrot):
        f = j / nrot; pk = math.exp(-((f - 0.68) / 0.17)**2)
        for _ in range(rg.poisson(7.3 * (0.55 + 0.75 * pk) / 4)):
            streams.append((j, j + rg.geometric(0.25), rg.uniform(0, 654.6), 218 * math.exp(-.06 + .35 * rg.standard_normal()) * (.75 + .45 * pk), rg.uniform(48, 120)))
    for j0, j1, ph, amp, wid in streams:
        for j in range(j0, j1):
            c0 = j * 654.6 + ph; i0 = int(max(c0 - 24, 0)); i1 = int(min(c0 + 3.3 * wid, H))
            if i1 <= i0: continue
            q = np.arange(i0, i1) - c0
            V[i0:i1] = np.maximum(V[i0:i1], vs + amp / (1 + np.exp(-q / 5)) * np.exp(-np.maximum(q - .5 * wid, 0) / (.5 * wid)))
            C[i0:i1] += np.exp(-((q + 2) / 9)**2) * amp / 250
    Plt = 1.3 + 0.009 * np.interp(m - 18, m, S)
    n = n_from_P(Plt, V) * (1 + 1.45 * C) * np.exp(.35 * ou(rg, H, 30) - .06)
    B = (3.8 + 0.012 * S) * np.exp(.28 * ou(rg, H, 20)) * (1 + 1.1 * C)
    Bz = B * np.clip(.78 * ou(rg, H, 7), -1, 1)
    N = rg.poisson((0.5 + 0.022 * S) / 24); tl = np.repeat(th, N); k = len(tl)
    v0 = np.minimum(400 * np.exp(.55 * rg.standard_normal(k)), 3500)
    lon = rg.uniform(-np.pi, np.pi, k); lat = np.radians(rg.normal(18, 8, k)) * np.where(rg.random(k) < .5, -1, 1)
    ang = np.degrees(np.arccos(np.cos(lon) * np.cos(lat))); hw = .75 * np.clip(22 + .022 * (v0 - 400), 12, 60) * np.exp(.25 * rg.standard_normal(k))
    hits = 0
    for i in np.where(ang < hw)[0]:
        tt, va = dbm(v0[i], V[tl[i]], 0.2e-7 * math.exp(.4 * rg.standard_normal())); i0 = int(tl[i] + tt)
        if i0 > H - 90: continue
        hits += 1; cen = 1 - (ang[i] / hw[i])**2; dv = max(va - V[i0], 0)
        ls = int(9 + 3 * rg.random()); le = int(np.clip(24 * math.exp(.3 * rg.standard_normal()), 10, 50)); i1 = i0 + ls; i2 = i1 + le
        fs = min(1 + dv / 200, 3.5); V[i0:i1] = np.maximum(V[i0:i1], va); B[i0:i1] *= fs; Bz[i0:i1] *= fs; n[i0:i1] *= min(1 + dv / 120, 4)
        Bej = (6.4 + .011 * max(va - 400, 0)) * math.exp(.3 * rg.standard_normal()) * (.4 + .6 * cen); q = (np.arange(le) + .5) / le
        V[i1:i2] = np.maximum(V[i1:i2], va * (1 - .12 * q)); B[i1:i2] = np.maximum(B[i1:i2], Bej)
        Bz[i1:i2] = Bej * np.sin(np.pi * q + rg.uniform(0, 2 * np.pi)) * math.sin(math.radians(rg.uniform(20, 90)))
    By = np.sqrt(np.maximum(B**2 - Bz**2, 0)) * .8 * np.abs(np.sin(2 * np.pi * th / 654.6 + np.pi / 4))
    K = kp_soft(kp_raw(coupling(V, By, Bz), n, V)[:H // 24 * 24].reshape(-1, 3).mean(1))
    K = np.clip(K + .5 * rg.standard_normal(len(K)), 0, 9)
    ap = APT[np.round(3 * K).astype(int)].reshape(-1, 8)
    return ap, V, n, B, hits
sims = [storm_sim(A, s) for A, s in ((120, 1), (150, 2), (180, 3), (200, 4), (230, 5))]
ap = np.concatenate([q[0] for q in sims]); Ap = ap.mean(1); yrs = 55.0; mx = ap.max(1)
f = lambda L: (Ap >= L).sum() / yrs
info(f"generator, 5 cycles: mean V {np.mean([q[1].mean() for q in sims]):.0f} km/s, n {np.mean([q[2].mean() for q in sims]):.1f} /cm3, B {np.mean([q[3].mean() for q in sims]):.1f} nT; ejections reaching Earth per cycle {np.mean([q[4] for q in sims]):.0f}")
info(f"tuned quantities: mean Ap {Ap.mean():.1f} (12.8), days per year with Ap>=15 {f(15):.0f} (99), Ap>=50 {f(50):.1f} (8.9)")
fit("SWX-V7a", "median daily Ap", float(np.median(Ap)), "8", "", "(drivers tuned on this distribution)")
fit("SWX-V7b", "days per year with Ap at or above 30", f(30), "29.1", "", "(between the tuned 15 and 50)")
case("SWX-V7c", "days per year with Ap at or above 100", f(100), 1.61, 0.3)
fit("SWX-V7d", "days per 11 years reaching Kp 5", (mx >= 47).sum() / 5, "602", "", "(next to the tuned Ap of 50)")
case("SWX-V7e", "days per 11 years reaching Kp 8-", (mx >= 178).sum() / 5, 37, 0.3)
kk = np.concatenate([np.searchsorted(APT, q[0].ravel()) / 3 for q in sims[2:3]])
info("Kp from the generator: spread about the mean %.2f; rms change after 3 h %.2f, 1 day %.2f, 3 days %.2f, 7 days %.2f, 27 days %.2f (persistence error; a forecast is no worse than the smaller of this and the spread)" % ((kk.std(),) + tuple(float(np.sqrt(np.mean((kk[n:] - kk[:-n])**2))) for n in (1, 8, 24, 56, 216))))
for lead in (1, 3, 7, 27, 81): info(f"F10.7 forecast spread at F81 = 150, {lead} days ahead: rotation term {0.26*(150-62.5)*math.sqrt(1-math.exp(-2*lead/25)):.1f}, monthly term {0.13*(150-62.5)*math.sqrt(1-math.exp(-2*lead/40)):.1f} flux units")
xx = 0.0
for h in range(12): xx = dst_step(xx, 700.0, -30.0)
P20 = 1.6726e-6 * 1.16 * 15 * 700**2
info(f"Dst after 12 h of 700 km/s and Bz -30 nT, 15 /cm3: {xx + 7.26*math.sqrt(P20) - 11:.0f} nT")
info(f"warning from a monitor 1.5 million km upstream: 400 km/s {1.5e6/400/60:.0f} min, 800 km/s {1.5e6/800/60:.0f} min, 2000 km/s {1.5e6/2000/60:.1f} min")

# ----------------------------------------------------------------------------- M7
head("SWX-M7 planetary fields and cutoff")
def tab(s, N=8):
    v = [float(x) for x in s.split()]; g = np.zeros((N+1, N+1)); h = np.zeros((N+1, N+1)); i = 0
    for n in range(1, N+1):
        for m in range(n+1):
            g[n, m] = v[i]; i += 1
            if m: h[n, m] = v[i]; i += 1
    return g, h
G70 = tab("-30220 -2068 5737 -1781 3000 -2047 1611 25 1287 -2091 -366 1278 251 838 -196 952 800 167 461 -266 -395 26 234 -279 -216 359 26 262 139 -42 -139 -160 -91 -56 83 43 64 -12 15 100 -212 72 2 -37 3 -6 -112 1 72 -57 -70 1 -27 14 -4 -22 8 -2 23 13 -23 -2 -11 14 6 7 -2 -15 -13 6 -3 -17 5 6 0 21 11 -6 3 -16")
G25 = tab("-29350 -1410.3 4545.5 -2556.2 2950.9 -3133.6 1648.7 -814.2 1360.9 -2404.2 -56.9 1243.8 237.6 453.4 -549.6 894.7 799.6 278.6 55.8 -134 -281.1 212 12 -375.4 -232.9 369 45.3 187.2 220 -138.7 -122.9 -141.9 42.9 20.9 106.2 64.3 63.8 -18.4 76.7 16.8 -115.7 48.9 -40.9 -59.8 14.9 10.9 -60.8 72.8 79.6 -76.9 -48.9 -8.8 -14.4 59.3 -1 15.8 23.5 2.5 -7.4 -11.2 -25.1 14.3 -2.2 23.1 10.9 7.2 -17.5 -12.6 2 11.5 -21.8 -9.7 16.9 12.7 14.9 0.7 -16.8 -5.2 1 3.9")
def field(gh, X, N=8):
    "magnitude (nT) at X (rows, units of 6371.2 km, Earth-fixed)"
    g, h = gh; r = np.linalg.norm(X, axis=1); ct = X[:, 2] / r; st = np.sqrt(np.maximum(1 - ct**2, 1e-18)); ph = np.arctan2(X[:, 1], X[:, 0])
    P = {(0, 0): np.ones_like(ct)}; D = {(0, 0): np.zeros_like(ct)}; Br = 0 * ct; Bt = 0 * ct; Bp = 0 * ct
    for n in range(1, N+1):
        for m in range(n+1):
            if n == m:
                k = math.sqrt(1 - 1/(2*n)) if n > 1 else 1.0
                P[n, m] = k * st * P[n-1, m-1]; D[n, m] = k * (st * D[n-1, m-1] + ct * P[n-1, m-1])
            else:
                a = (2*n-1) / math.sqrt(n*n - m*m); b = math.sqrt(((n-1)**2 - m*m) / (n*n - m*m)); q = (n-2, m) in P
                P[n, m] = a * ct * P[n-1, m] - (b * P[n-2, m] if q else 0); D[n, m] = a * (ct * D[n-1, m] - st * P[n-1, m]) - (b * D[n-2, m] if q else 0)
            c, s = np.cos(m*ph), np.sin(m*ph); f = r**-(n+2.0); u = g[n, m]*c + h[n, m]*s
            Br += (n+1)*f*u*P[n, m]; Bt -= f*u*D[n, m]; Bp += f*m*(g[n, m]*s - h[n, m]*c)*P[n, m]/st
    return np.sqrt(Br**2 + Bt**2 + Bp**2)
def ecc_dipole(gh):
    g, h = gh; B2 = g[1,0]**2 + g[1,1]**2 + h[1,1]**2; s3 = math.sqrt(3)
    L0 = 2*g[1,0]*g[2,0] + s3*(g[1,1]*g[2,1] + h[1,1]*h[2,1])
    L1 = -g[1,1]*g[2,0] + s3*(g[1,0]*g[2,1] + g[1,1]*g[2,2] + h[1,1]*h[2,2])
    L2 = -h[1,1]*g[2,0] + s3*(g[1,0]*h[2,1] - h[1,1]*g[2,2] + g[1,1]*h[2,2])
    E = (L0*g[1,0] + L1*g[1,1] + L2*h[1,1]) / (4*B2)
    return math.sqrt(B2), np.array([L1 - g[1,1]*E, L2 - h[1,1]*E, L0 - g[1,0]*E]) / (3*B2), -np.array([g[1,1], h[1,1], g[1,0]]) / math.sqrt(B2)
def L_of(gh, X):
    _, c, ax = ecc_dipole(gh); Y = X - c; r = np.linalg.norm(Y, axis=1); s = Y @ ax / r
    return r / (1 - s**2)
def geod(lat, lon, alt):
    a, f = 6378.137, 1/298.257; e2 = f*(2-f); lat, lon = np.radians(lat), np.radians(lon); N = a / np.sqrt(1 - e2*np.sin(lat)**2)
    return np.array([(N+alt)*np.cos(lat)*np.cos(lon), (N+alt)*np.cos(lat)*np.sin(lon), (N*(1-e2)+alt)*np.sin(lat)]).T / 6371.2
for nm, gh in (("1970", G70), ("2025", G25)):
    B0, c, ax = ecc_dipole(gh); info(f"{nm}: dipole {B0/1000:.2f} uT, center offset {np.linalg.norm(c)*6371.2:.0f} km toward lat {math.degrees(math.asin(c[2]/np.linalg.norm(c))):.0f}, lon {math.degrees(math.atan2(c[1],c[0])):.0f}; axis at lat {math.degrees(math.asin(ax[2])):.1f}, lon {math.degrees(math.atan2(ax[1],ax[0])):.1f}")
for cid, nm, la, lo, R in (("a", "Tsumeb", -19.2, 17.58, 9.15), ("b", "Rome", 41.86, 12.47, 6.27), ("c", "Climax", 39.37, -106.18, 2.99), ("d", "Kiel", 54.34, 10.12, 2.36), ("e", "Oulu", 65.05, 25.47, 0.81)):
    L = L_of(G70, geod(np.array([la]), np.array([lo]), np.array([20.0])))[0]
    case("SWX-V8" + cid, f"vertical cutoff at {nm} (L {L:.2f})", 14.5 / L**2, R, 0.1, "GV", "(published value unconfirmed)")

# ----------------------------------------------------------------------------- M8
head("SWX-M8 Earth's trapped belts, compact table")
DD = np.array([0.2, 0.5, 1, 2, 5, 10])
PMAX = np.array([(1.15,1.05,0,1.75,.00939,.00807,.00725,.00519,.00286,.00142),(1.2,1.2,3.99,1.6,.468,.397,.334,.269,.204,.151),(1.3,1.58,0,2.19,9.96,4.8,3.23,2.27,1.5,.952),(1.4,2.05,0,2.05,39.2,15.3,8.06,4.97,2.87,1.76),(1.5,2.61,.38,1.65,133,35.1,12.5,5.84,2.76,1.69),(1.7,4.03,.65,1.59,287,40,9.71,3.43,1.21,.574),(2,6.7,.67,1.36,201,20.9,3.86,.952,.196,.0665),(2.25,9.63,1.01,.67,95.8,9.39,1.48,.268,.0348,.00877),(2.5,12.81,0,5.2,36.4,3.11,.431,.0606,.0054,.00105)])
PMIN = np.array([(1.15,1.07,47.18,0,.118,.0737,.0472,.0266,.0113,.00496),(1.2,1.24,0,2.03,.566,.509,.46,.394,.313,.237),(1.3,1.65,0,2.18,10.5,4.98,3.39,2.38,1.58,1.02),(1.4,2.14,0,2.26,40.1,15.4,8.15,5.15,3.01,1.85),(1.5,2.7,0,2.09,133,35,12.5,5.85,2.75,1.7),(1.7,4.16,.59,1.67,287,40,9.71,3.42,1.21,.576),(2,7.27,.81,1.26,201,20.9,3.86,.952,.196,.0665),(2.25,10.16,1.01,.67,95.8,9.39,1.48,.268,.0348,.00877),(2.5,14.29,0,5.31,36.4,3.12,.432,.0606,.00541,.00105)])
EMAX = np.array([(1.3,1.6,1.3,2.92,28.3,2.23,.387,.00762,.00322,.00184),(1.4,2.09,0,2.42,99.6,14.1,2.67,.0238,.00982,.00594),(1.5,2.65,1.56,1.53,157,21.1,4.77,.0372,.0159,.00959),(1.7,4.12,1.61,1.59,216,11,1.65,.0411,.0208,.0118),(2,7.17,1.83,1.29,160,1.61,.125,.0282,.0152,.00824),(2.5,16.29,1.4,3.14,84.3,2.77,.277,.0121,.00638,.00353),(3,42.07,1.06,1.6,95.3,28.5,5.78,.239,.00889,.00615),(3.5,67.13,.62,1.2,192,57.5,14,.601,.0186,.013),(4,100.54,.59,1.13,291,86.9,18.4,.437,.026,.0181),(4.5,143.89,.59,1.11,364,92.7,13.4,.297,.0266,.0182),(5,197.69,.59,1.1,322,65.3,8.09,.15,.0207,.0139),(5.5,264.32,.59,1.09,236,40.4,4.58,.0908,.0142,.00938),(6,343.9,.58,1.1,157,22.5,2.36,.0486,.00911,.00591),(6.6,461.88,.59,1.09,90.7,10.5,.921,.0226,.00501,.00318),(7.5,676.21,.59,1.2,23.5,2.01,.115,.00568,.00148,.000884),(9,900,.75,.62,.403,.0133,.00106,.000239,7.91e-5,3.8e-5)])
EQ = np.array([(1.7,1.62,1.65),(2,.0947,.125),(2.5,.0737,.277),(3,1.42,5.78),(3.5,4.38,14),(4,8.69,18.4),(4.5,11.3,13.4),(5,8.08,8.09)])   # L, quiet and active Sun electron dose behind 1 g/cm2
info("electron dose, quiet over active Sun, 1 g/cm2: " + ", ".join(f"L {l:g} {a/b:.2f}" for l, a, b in EQ))
def lnD(row, d):
    "log of dose at depth d: log-log between columns, the 0.2 value held below, the 5-to-10 slope continued above"
    l = np.log(row)
    return l[-1] + (l[-1] - l[-2]) / math.log(2) * math.log(d / 10) if d > 10 else float(np.interp(math.log(d), np.log(DD), l))
def belt(Tb, L, b, d):
    "tissue dose rate, Gy/day, at the center of an aluminum sphere of d g/cm2"
    L = np.asarray(L, float); ok = (L >= Tb[0, 0]) & (L <= Tb[-1, 0]); l = np.clip(L, Tb[0, 0], Tb[-1, 0])
    bc = np.exp(np.interp(l, Tb[:, 0], np.log(Tb[:, 1]))); m = np.interp(l, Tb[:, 0], Tb[:, 2]); n = np.interp(l, Tb[:, 0], Tb[:, 3])
    D0 = np.exp(np.interp(l, Tb[:, 0], [lnD(r[4:], d) for r in Tb]))
    return np.where(ok & (b < bc), D0 * b**-m * np.clip((bc - b) / (bc - 1), 0, 1)**n, 0.0)
def LB(gh, X):
    L = L_of(gh, X); return L, np.maximum(field(gh, X) * 1e-5 * L**3 / 0.3117, 1.0)
def leo(h, inc, days=3, dt=60.0):
    a = 6378 + h; n = math.sqrt(398600.4 / a**3); t = np.arange(0, days * DAY, dt); i = math.radians(inc)
    u = n * t; Om = (-9.96 * (6378 / a)**3.5 * math.cos(i) * math.pi / 180 / DAY - 7.2921159e-5) * t
    return np.degrees(np.arcsin(np.sin(u) * math.sin(i))), np.degrees(np.arctan2(np.cos(u)*np.sin(Om) + np.sin(u)*math.cos(i)*np.cos(Om), np.cos(u)*np.cos(Om) - np.sin(u)*math.cos(i)*np.sin(Om)))
la, lo = leo(400, 51.6, 30); LL, bb = LB(G70, geod(la, lo, 400.0))
for cid, d, ref in (("a", 1, 0.986), ("b", 2, 0.791), ("c", 5, 0.575), ("d", 10, 0.393)):
    case("SWX-V9" + cid, f"protons, 400 km x 51.6 deg, {d} g/cm2, against full AP8", 1e3*belt(PMAX, LL, bb, d).mean(), ref, 0.5, "mGy/day")
for cid, d, ref in (("e", 1, 2.01), ("f", 2, 1.51), ("g", 5, 1.00), ("h", 10, 0.614)):
    case("SWX-V9" + cid, f"protons, same orbit, quiet Sun, {d} g/cm2, against full AP8", 1e3*belt(PMIN, LL, bb, d).mean(), ref, 0.5, "mGy/day")
case("SWX-V9i", "electrons, same orbit, 1 g/cm2, against full AE8", 1e3*belt(EMAX, LL, bb, 1).mean(), 4.72, 0.5, "mGy/day")
saa = belt(PMAX, LL, bb, 5) > 0.05 * belt(PMAX, LL, bb, 5).max(); info(f"fraction of time in the anomaly {100*saa.mean():.1f}%; peak rate behind 5 g/cm2 {1e3*belt(PMAX,LL,bb,5).max()/24:.2f} mGy/h")
info("station orbit protons, quiet over active Sun: compact table " + ", ".join(f"{d} g/cm2 {belt(PMIN,LL,bb,d).mean()/belt(PMAX,LL,bb,d).mean():.2f}" for d in (2, 5, 10)) + "; full models 1.91, 1.74, 1.56")
def grid_mean(h, inc, N=96, M=72):
    "mean over N points along the orbit and M node longitudes: what Campaign uses"
    u, O = np.meshgrid((np.arange(N) + .5)*2*np.pi/N, (np.arange(M) + .5)*2*np.pi/M); i = math.radians(inc)
    a = np.degrees(np.arcsin(np.sin(u)*math.sin(i))).ravel(); o = np.degrees(np.arctan2(np.cos(u)*np.sin(O) + np.sin(u)*math.cos(i)*np.cos(O), np.cos(u)*np.cos(O) - np.sin(u)*math.cos(i)*np.sin(O))).ravel()
    L, b = LB(G70, geod(a, o, float(h))); return belt(PMAX, L, b, 5).mean()
for cid, h, inc in (("b", 400, 51.6), ("c", 800, 98.6)):
    la2, lo2 = leo(h, inc, 180); L2, b2 = LB(G70, geod(la2, lo2, float(h))); p2 = belt(PMAX, L2, b2, 5); g2 = grid_mean(h, inc)
    case("SWX-V21" + cid, f"belt dose, {h} km x {inc} deg, 180 days, orbit grid / 60 s steps", 1e3*g2, 1e3*p2.mean(), 0.01, "mGy/day")
    info(f"   the same grid against shorter stays: " + ", ".join(f"{d} d {100*(g2/p2[:d*1440].mean()-1):+.1f}%" for d in (1, 3, 10, 30, 60, 90)))
info(f"geostationary, 0.5 g/cm2 (1.85 mm): {belt(EMAX,6.6,1.0,.5)*365.25:.0f} Gy/yr tissue; 1 g/cm2 {belt(EMAX,6.6,1.0,1)*365.25:.0f} Gy/yr")

# ----------------------------------------------------------------------------- M9
head("SWX-M9 galactic cosmic rays")
GROUPS = [(1,1,550),(2,4,34),(4,8.5,.40),(6.95,14,2.20),(9.8,19.7,.30),(11.9,23.9,.22),(13.8,27.7,.19),(15.8,31.8,.03),(17.6,37,.01),(19.8,41,.02),(23.7,50,.05),(26,55.8,.12)]
def bethe(T, Z=1.0, med="water"):
    "electronic mass stopping power, MeV cm2/g; T in MeV per nucleon"
    ZA, I = {"water": (.55508, 75e-6), "al": (.48181, 166e-6), "si": (.49848, 173e-6)}[med]
    g = 1 + T / MEV_P; b2 = 1 - 1 / g**2; b = np.sqrt(b2); W = 2*MEV_E*b2*g*g / (1 + 2*g*MEV_E/MEV_P + (MEV_E/MEV_P)**2)
    z = Z * (1 - np.exp(-125 * b * Z**(-2/3))); x = np.log10(b * g); de = 0.0
    if med == "water": de = np.where(x < .24, 0, 2*math.log(10)*x - 3.5017 + np.where(x < 2.8004, .09116*np.maximum(2.8004 - x, 0)**3.4773, 0))
    return .307075 * ZA * z**2 / b2 * (.5*np.log(2*MEV_E*b2*g*g*W / I**2) - b2 - de/2)
def Q60(L): return np.where(L < 10, 1.0, np.where(L < 100, .32*L - 2.2, 300 / np.sqrt(np.maximum(L, 1e-9))))
def lis(T):
    b2 = 1 - 1 / (1 + T / .93827209)**2; return 2.7e3 * T**1.12 / b2 * ((T + .67) / 1.67)**-3.93
def J(T, phi, AZ=1.0):
    F = phi / 1000 / AZ; m = .93827209; return lis(T + F) * T * (T + 2*m) / ((T + F) * (T + F + 2*m))
TG = np.geomspace(.003, 300, 4000)
def gcr_free(phi, Rc=0.0):
    "unshielded absorbed dose (mGy/day), point dose equivalent (mSv/day) in water, full sky"
    D = H = 0.0; parts = []
    for Z, A, F in GROUPS:
        AZ = 1.0 if Z == 1 else A / Z; fl = J(TG, phi, AZ) * F / 550 * 4*np.pi
        rig = AZ * np.sqrt(TG * (TG + 2*.93827209)); fl = fl * (rig > Rc)
        L = bethe(TG * 1000, Z) * 0.1; k = 1.602e-13 * DAY * 1e3
        d = trap(fl * L, TG) * k; h = trap(fl * L * Q60(L), TG) * k; D += d; H += h; parts.append((Z, d, h))
    return D, H, parts
case("SWX-V10", "proton stopping power in water at 100 MeV", float(bethe(100.0)), 7.289, 0.01, "MeV cm2/g", "(PSTAR, unconfirmed)")
D4, H4, parts = gcr_free(400.0)
case("SWX-V11", "unshielded dose at 400 MV before the 1.55 scale factor", D4*365.25, 162, 0.10, "mGy/yr")
info(f"unshielded dose equivalent at a point, 400 MV: {H4*365.25:.0f} mSv/yr, mean quality factor {H4/D4:.2f}; protons {100*parts[0][1]/D4:.0f}% of dose but {100*parts[0][2]/H4:.0f}% of dose equivalent; iron group {100*parts[-1][1]/D4:.0f}% and {100*parts[-1][2]/H4:.0f}%")
for ph in (250, 400, 550, 650, 800, 1000, 1300):
    a, b, _ = gcr_free(ph); info(f"phi {ph:5d} MV: {a:.3f} mGy/day, {b:.2f} mSv/day, protons {trap(J(TG,ph),TG)*4*np.pi/1e4:.2f} /cm2/s")
def phi1(S): return 390 + 3.0 * S
info(f"modulation from sunspots: S=0 {phi1(0):.0f} MV, 82 {phi1(82):.0f}, 180 {phi1(180):.0f}; Jun 1991 peak month published 1360, May 2009 low 389")
XR = np.array([0,5,10,15,20,30,50,100,200,500,1000.])
RD = {"al": np.array([1,.91,.87,.83,.79,.74,.66,.52,.30,.035,.0012]), "pe": np.array([1,.90,.85,.79,.75,.68,.57,.37,.17,.014,.0005])}
RH = {"al": np.array([1,.81,.70,.62,.55,.54,.54,.49,.29,.030,.0009]), "pe": np.array([1,.75,.61,.51,.45,.44,.42,.32,.14,.010,.0003])}   # flat from 20 to 50 g/cm2, as transport codes find
def rx(tb, mat, x): return np.exp(np.interp(x, XR, np.log(tb[mat])))
KD, KH = 1.55, 1.15
column_gale = 840 / 3.71 / 10       # g/cm2 above the Curiosity site
def gcr_in(phi, x, mat="al", Rc=0.0, sky=1.0, albedo=1.0):
    a, b, _ = gcr_free(phi, Rc); return KD*a*rx(RD, mat, x)*sky*albedo, KH*b*rx(RH, mat, x)*sky*albedo
phr = 650.0; d0, h0, _ = gcr_free(phr); d3, h3, _ = gcr_free(395.0)
kd = [0.458/(d0*rx(RD,"al",16)), 0.319/(d3*.5*1.08)]; kh = [1.84/(h0*rx(RH,"al",16)), 1.369/(h3*.5*1.08)]
info(f"calibration ratios measured/first-principles: cruise D {kd[0]:.2f} H {kh[0]:.2f}; lunar lander D {kd[1]:.2f} H {kh[1]:.2f}; geometric means {math.sqrt(kd[0]*kd[1]):.2f} and {math.sqrt(kh[0]*kh[1]):.2f}")
d, h = gcr_in(650, 16); info(f"cruise to Mars 2011-12 (16 g/cm2, 650 MV) after calibration: {d:.3f} mGy/day, {h:.2f} mSv/day (measured 0.458-0.481, 1.84 +-0.33)")
d, h = gcr_in(395, 0, sky=.5, albedo=1.08); info(f"lunar surface 2019 after calibration: {d:.3f} mGy/day, {h:.2f} mSv/day (measured 0.319, 1.369)")
d, h = gcr_in(640, 1.8 * column_gale, sky=.5, albedo=1.10)
case("SWX-V12a", "Mars surface absorbed dose, 2012-13", d, 0.210, 0.30, "mGy/day")
case("SWX-V12b", "Mars surface dose equivalent, 2012-13", h, 0.64, 0.30, "mSv/day")
p26 = phi1(97.0)
case("SWX-V12c", "Artemis I, late 2022, 25 g/cm2, cosmic rays", gcr_in(p26, 25)[1], 1.24, 0.30, "mSv/day", f"(phi {p26:.0f} MV)")
case("SWX-V12d", "Artemis I, late 2022, 45 g/cm2, cosmic rays", gcr_in(p26, 45)[1], 0.96, 0.30, "mSv/day")
for x in (0, 10, 20, 50): info(f"interplanetary cabin behind {x:2d} g/cm2 of aluminum / polyethylene, 390 MV: {gcr_in(390,x)[1]*365.25:.0f} / {gcr_in(390,x,'pe')[1]*365.25:.0f} mSv/yr at a point; 930 MV: {gcr_in(930,x)[1]*365.25:.0f} / {gcr_in(930,x,'pe')[1]*365.25:.0f}; crew effective (x0.51) at 636 MV: {.51*gcr_in(636,x)[1]*365.25:.0f} / {.51*gcr_in(636,x,'pe')[1]*365.25:.0f}")
def sky_leo(h): s = 6371.0 / (6371.0 + h); return .5 * (1 + math.sqrt(1 - s*s))
Rcs = np.array([0, .25, .5, 1, 2, 3, 4, 6, 8, 11, 15.])
def cut_table(phi):
    a0, b0, _ = gcr_free(phi); q = [gcr_free(phi, r)[:2] for r in Rcs]; return np.array([v[0]/a0 for v in q]), np.array([v[1]/b0 for v in q])
TD, TH = cut_table(500.0)
info("dose left above cutoff, 500 MV: " + ", ".join(f"{r:g} GV {a:.3f}/{b:.3f}" for r, a, b in zip(Rcs, TD, TH)))
Rcv = 14.5 / LL**2; fD, fH = np.interp(Rcv, Rcs, TD).mean(), np.interp(Rcv, Rcs, TH).mean()
info(f"station orbit: mean dose transmission {fD:.3f}, dose equivalent {fH:.3f}, visible sky {sky_leo(400):.3f}")
for nm, S, Tb in (("active Sun", 150, PMAX), ("quiet Sun", 10, PMIN)):
    d, h = gcr_in(phi1(S), 20, sky=sky_leo(400))
    pb = 1e3*belt(Tb, LL, bb, 20 + 7*1.3).mean()           # effective-dose depth: hull plus 7 g/cm2 of tissue counted as 9.1 of aluminum
    he = .51*h*fH + 1.5*pb
    info(f"station crew behind 20 g/cm2, {nm}: cosmic rays {d*fD:.3f} mGy/day, {h*fH:.3f} mSv/day at a point, {.51*h*fH:.3f} effective; belt protons at 29.1 g/cm2 {pb:.3f} mGy/day; effective total {he:.3f} mSv/day (with the point value and 0.6 of the 10 g/cm2 belt dose: {h*fH + 1.5*.6*1e3*belt(Tb, LL, bb, 10).mean():.3f})")
    if S < 50: iss = he
fit("SWX-V13", "station crew effective dose equivalent, quiet Sun", iss, "0.4 to 0.8", "mSv/day", "(dose-point depth and body factor were settled with the answer in view; range unconfirmed)")

# ----------------------------------------------------------------------------- M11
head("SWX-M11 proton dose kernel")
TT = np.geomspace(1.0, 2000, 2500); Sal = bethe(TT, med="al"); Sw = bethe(TT)
Ral = .0035 + np.concatenate([[0], np.cumsum(.5*(1/Sal[1:] + 1/Sal[:-1])*np.diff(TT))])
def depth_dose(x, dfdE, tissue=0.0, qual=False):
    "Gy at the center of an aluminum sphere x g/cm2 (plus tissue), omnidirectional fluence dfdE(E) per cm2 per MeV"
    xe = x + tissue * 1.30                             # tissue counted as aluminum of equal proton range
    Ein = np.interp(xe + Ral, Ral, TT, right=np.nan); ok = ~np.isnan(Ein)
    fl = dfdE(Ein[ok]) * np.interp(Ein[ok], TT, Sal) / Sal[ok] * math.exp(-xe / 106.0)
    w = Q60(Sw[ok]*.1) if qual else 1.0
    return trap(fl * Sw[ok] * w, TT[ok]) * 1.602e-10
king = lambda E: 7.9e9 / 26.5 * np.exp((30 - E) / 26.5)
SD2_KING = {.5: 52.10, 1: 33.28, 2: 17.78, 5: 5.282, 10: 1.325, 20: .1761}
for cid, (x, ref) in zip("abcdef", SD2_KING.items()): case("SWX-V14" + cid, f"Aug 1972 spectrum, tissue dose at center of {x} g/cm2 Al", depth_dose(x, king), ref, 0.10, "Gy")
def sep_spec(F30, R0): return lambda E: F30 / R0 * np.exp((R30 - Rig(E)) / R0) * dRdT(E)
info("dose (Gy) per 1e9 protons/cm2 above 30 MeV, by spectrum hardness R0 and aluminum depth:")
info("   R0 MV   " + " ".join(f"{x:>8g}" for x in (.3, 1, 2, 5, 10, 20, 40)))
for R0 in (50, 80, 120, 200): info(f"   {R0:5d}   " + " ".join(f"{depth_dose(x, sep_spec(1e9, R0)):8.4f}" for x in (.3, 1, 2, 5, 10, 20, 40)))
info("August 1972 event, one side blocked by the body for skin and eye (factor 0.5), Gy:")
for nm, x in (("suit 0.5", .5), ("lunar module 1", 1), ("command module 7.5", 7.5), ("shelter 20", 20), ("shelter 30", 30)):
    info(f"   {nm:20s} skin {.5*depth_dose(x, king, .01):7.3f}  eye {.5*depth_dose(x, king, .3):7.3f}  blood-forming {depth_dose(x, king, 5):7.4f} Gy, {depth_dose(x, king, 5, True):7.4f} Sv")
RR = np.array([35, 50, 65, 80, 100, 120, 150, 200, 250.])
def tabD(x): return np.array([depth_dose(x, sep_spec(1e9, r), 5) for r in RR])
for nm, x in (("suit on the Moon 0.5 g/cm2, half sky", .5), ("cabin 5 g/cm2", 5), ("cabin 10 g/cm2", 10), ("shelter 30 g/cm2", 30)):
    D = np.exp(np.interp(R0s, RR, np.log(tabD(x)))) * F30 / 1e9 * (.5 if "half" in nm else 1); info(f"{nm:38s} events per cycle over 0.05 / 0.167 / 0.25 / 1 Gy to blood-forming organs: {(D>.05).sum()/400:.1f} / {(D>.167).sum()/400:.2f} / {(D>.25).sum()/400:.2f} / {(D>1).sum()/400:.2f}")
xcut = lambda Tc: .0029 * Tc**1.77
info("aluminum depth that stops protons, g/cm2, fit against integration: " + ", ".join(f"{T} MeV {xcut(T):.3g}/{np.interp(T,TT,Ral):.3g}" for T in (10, 30, 100, 300)))
for Rc in (.3, .5, .7):
    Tc = math.sqrt((1000*Rc)**2 + MEV_P**2) - MEV_P; xe = 5 + 6.5; f80 = sep_spec(1e9, 80.); g80 = lambda E: f80(E) * (E > Tc)
    info(f"cutoff {Rc} GV ({Tc:.0f} MeV) treated as depth {xcut(Tc):.1f} g/cm2: blood-forming dose behind 5 g/cm2 {depth_dose(max(xe, xcut(Tc)), f80):.3g} Gy, direct integration {depth_dose(xe, g80):.3g} Gy")
XS80 = np.array([.3, 1, 2, 5, 10, 20, 40.]); D80 = np.array([15.1, 4.71, 2.06, .542, .153, .0317, .0041])
def sep_tab(x):
    "M11 table row for 80 MV, log-log, end slopes continued"
    lx, lX, lD = np.log(x), np.log(XS80), np.log(D80); y = np.interp(lx, lX, lD)
    return np.exp(np.where(lx > lX[-1], lD[-1] + (lD[-1]-lD[-2])/(lX[-1]-lX[-2])*(lx-lX[-1]), y))
hh = prof(np.arange(2880)/60 + 1/120, 3.0, 10.0)
for cid, h_, inc in (("d", 400, 51.6), ("e", 800, 98.6)):
    la3, lo3 = leo(h_, inc, 30); L3 = L_of(G70, geod(la3, lo3, float(h_))); Tc3 = np.sqrt((14.5e3/L3**2)**2 + MEV_P**2) - MEV_P
    rate = sep_tab(np.maximum(5 + 7*1.3, xcut(Tc3))); e10 = []; ec = []
    for o in range(0, 40000, 97):
        seg = rate[o:o+2880]; ex = (seg*hh).sum(); e10.append((seg[::10]*hh[::10]).sum()*10/ex - 1); ec.append(rate.mean()*hh.sum()/ex - 1)
    info(f"solar event, effective dose behind 5 g/cm2, {h_} km x {inc} deg, {len(ec)} start times: 10-minute steps against 60 s {100*min(e10):+.0f}% to {100*max(e10):+.0f}%; orbit-mean rate against 60 s {100*min(ec):+.1f}% to {100*max(ec):+.1f}%, rms {100*float(np.std(ec)):.1f}%; share of the free-space dose that gets in {rate.mean()/sep_tab(np.array([14.1]))[0]:.3f}")
    case("SWX-V21" + cid, f"solar event in {h_} km orbit, orbit-mean rate / 60 s steps, worst start", 1 + max(ec, key=abs), 1.0, 0.01)
pol = lambda x: 1.27 * x
info(f"same proton range: 10 g/cm2 of polyethylene stops what {pol(10):.1f} g/cm2 of aluminum stops")

# ----------------------------------------------------------------------------- Apollo
head("Apollo 11 through the belts")
def kepler_leg(lat, lon, alt, v, fpa, az, sign, hours=4.0, dt=10.0):
    r = geod(np.array([lat]), np.array([lon]), np.array([alt]))[0] * 6371.2
    up = r / np.linalg.norm(r); e = np.array([-math.sin(math.radians(lon)), math.cos(math.radians(lon)), 0]); n = np.cross(up, e)
    fp, z = math.radians(fpa), math.radians(az); u = v * (math.sin(fp)*up + math.cos(fp)*(math.cos(z)*n + math.sin(z)*e)); mu = 398600.4; out = []
    acc = lambda q: -mu * q / np.linalg.norm(q)**3; h = sign * dt
    for k in range(int(hours * 3600 / dt)):
        th = -7.2921159e-5 * h * k; c, s = math.cos(th), math.sin(th); out.append([c*r[0]-s*r[1], s*r[0]+c*r[1], r[2]])
        u = u + .5*h*acc(r); r = r + h*u; u = u + .5*h*acc(r)
    return np.array(out) / 6371.2, dt
tot = {}
for nm, args in (("outbound", (9.98, -164.84, 334.4, 10.834, 7.367, 60.07, 1)), ("return", (-3.19, 171.96, 121.9, 11.032, -6.48, 50.18, -1))):
    X, dt = kepler_leg(*args); L, b = LB(G70, X)
    for d in (2, 5, 7.5):
        p, el = belt(PMAX, L, b, d).sum()*dt/DAY*1e3, belt(EMAX, L, b, d).sum()*dt/DAY*1e3; tot[nm, d] = p + el
        info(f"{nm:9s} behind {d:4g} g/cm2: protons {p:.3f} mGy, electrons {el:.3f} mGy; lowest L crossed at b<2: {L[(b<2)].min() if (b<2).any() else float('nan'):.2f}")
sel = .5 * (tot["outbound", 7.5] + tot["return", 7.5]); g11 = gcr_in(phi1(149), 7.5)[0] * 8.1      # skin sees half the sky for belt particles
case("SWX-V15", "Apollo 11 mission skin dose", sel + g11, 1.8, 0.3, "mGy", f"(belts {sel:.2f}, cosmic rays {g11:.2f}; published 0.18 rad unconfirmed)")
info(f"the same without the 1.55 scale factor: {sel + g11/KD:.2f} mGy")

# ----------------------------------------------------------------------------- M10
head("SWX-M10 Jupiter")
JR = np.array([1.5, 3, 5.9, 9.4, 15, 26.3, 45]); JD = np.array([920, 1400, 720, 180, 2.7, .0034, 5.6e-6])   # Gy(Si)/day behind 2.74 g/cm2, magnetic equator
JX = np.array([.686, 2.74, 5.14, 8.23, 11.0, 20.0]); JA = np.array([6.0, 1.0, .337, .129, .069, .015])            # depth factor, from the Clipper dose-depth points
def jup_eq(R): return np.exp(np.interp(np.log(R), np.log(JR), np.log(JD)))
def jup_depth(d): return float(np.exp(np.interp(d, JX, np.log(JA))))
def jup_lat(lam): c = np.cos(lam)**2; return (np.sqrt(4 - 3*c) / c**3)**-0.8
GMJ = 126686531.9; RJ = 71492.0
def one_pass(rp, period_d, tilt=10.0):
    "Gy(Si) behind 2.74 g/cm2 on one orbit, spacecraft in Jupiter's equator, dipole tilted"
    a = (GMJ * (period_d * DAY / (2*math.pi))**2)**(1/3) / RJ; e = 1 - rp / a; E = np.linspace(-math.pi, math.pi, 40001); r = a * (1 - e*np.cos(E))
    dt = (1 - e*np.cos(E)) * period_d / (2*math.pi); lam = np.radians(tilt) * np.sin(2*math.pi*np.cumsum(dt)*(E[1]-E[0]) / .4135)
    return trap(jup_eq(np.clip(r / np.cos(lam)**2, 1.5, 45)) * jup_lat(lam) * dt, E)
d1 = one_pass(9.3, 21.0); info(f"one Europa-distance pass on a 21 day orbit: {d1:.0f} Gy(Si) behind 2.74 g/cm2; 49 passes {49*d1/10:.0f} krad (tuned to the 505 krad design point)")
GAL = [11.0,10.7,9.2,9.2,9.1,9.1,9.3,10.8,9.2,9.0,8.8,8.9,8.9,8.8,8.9,8.9,9.0,9.1,9.4,7.3,7.3,6.5,5.7,5.7,5.8,5.9,6.7,7.5,7.3,5.9,5.8,5.8]
gd = sum(one_pass(q, 45.0) for q in GAL) * jup_depth(2.2) / 10
case("SWX-V16", "Galileo, 32 orbits, dose behind 2.2 g/cm2", gd, 650, 0.5, "krad", "(orbits and dose unconfirmed)")
info(f"one pass at 5.8 radii behind 2.2 g/cm2: {one_pass(5.8,45.)*jup_depth(2.2)/10:.0f} krad; at 9.0 radii {one_pass(9.0,45.)*jup_depth(2.2)/10:.1f} krad")
info("equatorial dose, Gy(Si)/day behind 0.686 / 2.74 / 11 g/cm2: " + "; ".join(f"{n} {jup_eq(r)*jup_depth(.686):.3g} / {jup_eq(r):.3g} / {jup_eq(r)*jup_depth(11):.3g}" for n, r in (("Io", 5.9), ("Europa", 9.4), ("Ganymede", 15.0), ("Callisto", 26.3))))

# ----------------------------------------------------------------------------- M12
head("SWX-M12 surfaces")
def column(p, g): return p / g / 10.0
for nm, p, g in (("Mars mean", 636, 3.71), ("Gale crater", 840, 3.71), ("Titan", 146700, 1.354), ("Venus surface", 9.2e6, 8.87), ("Venus 0.5 bar", 5e4, 8.7), ("Earth", 101325, 9.80)):
    info(f"column above {nm:14s} {column(p,g):9.4g} g/cm2")
info(f"thick-shield end point: Earth sea level through 1034 g/cm2 of air {.5*KH*gcr_free(636.)[1]*rx(RH,'al',1000)*365.25:.2f} mSv/yr (about 0.3 to 0.4, unconfirmed)")
for x in (0, 50, 100, 200, 300, 500):
    d, h = gcr_in(phi1(82), 30 + x, sky=.5, albedo=1.1); d2, h2 = gcr_in(phi1(82), max(x, 0), sky=.5, albedo=1.08); info(f"under {x:3d} g/cm2 of soil: Mars {h*365.25:6.1f} mSv/yr, Moon {h2*365.25:6.1f} mSv/yr")

# ----------------------------------------------------------------------------- M13
head("SWX-M13 hardware")
def let_flux(phi, Lth):
    "omnidirectional flux above Lth MeV cm2/mg in silicon, per cm2 per day, behind 0.7 g/cm2 Al"
    s = 0.0
    for Z, A, F in GROUPS:
        AZ = 1.0 if Z == 1 else A / Z; T = np.geomspace(1.0, 2e4, 1500); L = bethe(T, Z, "si") / 1000
        k = Z*Z / A; T0 = np.interp(np.interp(T, TT, Ral) + .7 * k, Ral, TT); T0 = np.where(T > 1900, T, T0)   # energy before the shield
        s += trap(J(T0/1000, phi, AZ)/1000*F/550*4*np.pi/1e4*DAY * bethe(T0, Z, "al") / bethe(T, Z, "al") * (L > Lth), T)
    return s
info("cosmic-ray flux above LET, 400 MV, per cm2 per day: " + ", ".join(f"{l:g}: {let_flux(400,l):.3g}" for l in (.1, 1, 5, 10, 20, 26)))
fom = lambda sig, L25, C: C * sig / L25**2
info(f"memory cell, saturation cross-section 1e-8 cm2/bit, L25 = 3: {fom(1e-8,3,500):.2e} upsets/bit-day, {fom(1e-8,3,500)*8*2**30:.0f} per gigabyte per day in deep space at solar minimum")
info(f"scaling with modulation, flux above 1 MeV cm2/mg: 1000 MV / 400 MV = {let_flux(1000,1)/let_flux(400,1):.2f}")
q = 2e10 * 1.602e-10 * 1.9; info(f"dose from 2e10 minimum-ionizing electrons/cm2: {q:.1f} Gy; geostationary mean behind 0.5 g/cm2 delivers {belt(EMAX,6.6,1.0,.5)*10/24:.1f} Gy in 10 h, behind 1 g/cm2 {belt(EMAX,6.6,1.0,1)*10/24:.2f}")
info(f"Io, half sky, under 92 g/cm2 of ice, last slope continued: {.5*720*.015*math.exp(math.log(.015/.069)/9*(92-20))*1e3:.3f} mGy/day")
kp_, ke_ = 1000 / (float(bethe(10.0)) * 1.602e-10), 1 / (1.85 * 1.602e-10)
info(f"equivalent 1 MeV electrons/cm2 per Gy of tissue dose: protons {kp_:.2e}, electrons {ke_:.2e}")
E = np.geomspace(4, 500, 2000); feq = .5 * trap(sep_spec(1e9, 80.)(E) * 10 / E, E); info(f"solar event, R0 80 MV, 1e9 protons/cm2 above 30 MeV: {1000*feq:.1e} equivalent 1 MeV electrons/cm2 through a 100 um cover glass, one side")
# Gy(tissue)/day behind a slab at the magnetic equator, active Sun: protons behind 0.026 g/cm2, electrons behind 0.026 + 0.07 g/cm2
CELL = np.array([(1.2,.261,0),(1.3,5.99,31.8),(1.5,150,144),(1.7,650,235),(2,1310,187),(2.25,1190,104),(2.5,856,72.9),(3,195,49.8),(3.5,15.1,94.2),(4,.269,147),(5,0,170),(6,0,92.1),(6.6,0,53.4),(7.5,0,17.2)])
info("belt fluence on cells behind 100 um of glass, 1e10 equivalent electrons/cm2/day: " + ", ".join(f"L {L:g} {(kp_*p + ke_*e)/1e10:.3g}" for L, p, e in CELL))
info(f"geostationary {CELL[12,2]*ke_*365.25:.1e} per year, {15*CELL[12,2]*ke_*365.25:.1e} in 15 years; power left by document 06's formula {1-.205*math.log10(1+15*CELL[12,2]*ke_*365.25/2.6e14):.2f}")
info("silicon over tissue dose, offline tool: protons 0.73 to 0.80; electrons 0.77 to 0.82 while electrons still get through; X-rays behind 5 and 10 g/cm2 1.4 to 2.6")
haf = lambda F: 10 * math.log10(F) + 65
info(f"highest frequency absorbed on the sunlit side: M1 {haf(1e-5):.0f}, X1 {haf(1e-4):.0f}, X10 {haf(1e-3):.0f} MHz")
info(f"internal charging: 1e5 electrons/cm2/s for 10 h = {1e5*36000:.1e} /cm2; 0.1 pA/cm2 = {1e-13/QE:.2e} /cm2/s, 10 h {1e-13/QE*36000:.1e} /cm2")

# ----------------------------------------------------------------------------- M14
head("SWX-M14 heliosphere")
def ecl(lat, lon): a, b = math.radians(lat), math.radians(lon); return np.array([math.cos(a)*math.cos(b), math.cos(a)*math.sin(b), math.sin(a)])
def hgi(lat, lon):
    v = ecl(lat, lon); i = math.radians(7.25); O = math.radians(75.77); y = v[1]*math.cos(i) - v[2]*math.sin(i); z = v[1]*math.sin(i) + v[2]*math.cos(i)
    return np.array([v[0]*math.cos(O) - y*math.sin(O), v[0]*math.sin(O) + y*math.cos(O), z])
NOSE = ecl(5.1, 255.7); V1T, V2T, V1H, V2H = hgi(34.3, 173.0), hgi(-27.5, 216.4), hgi(34.6, 174.0), hgi(-32.2, 217.5); NHD = ecl(2.0, 290.0)
def lagP(t, delay, tau):
    s = (np.arange(400) + .5) * tau / 40; w = np.exp(-s / tau); return float((w * P_long(t - delay - s)).sum() / w.sum())
SHAPE = {"TS": dict(al=.15, a=.035, b=.20, e=.20, d=1.0, tau=.5), "HP": dict(al=.35, a=.075, b=.23, e=.20, d=1.6, tau=2.0)}
def shp(k, u): q = SHAPE[k]; return (2 / (1 + max(u @ NOSE, -0.9)))**q["al"] * (1 + q["a"]*u[2] + q["b"]*min(u[2]**2, .45))
def breathe(k, t): q = SHAPE[k]; return (lagP(t, q["d"], q["tau"]) / 2.0)**q["e"]
RT0 = 94.01 / shp("TS", V1T) / breathe("TS", 2004.96); RH0 = 121.6 / shp("HP", V1H) / breathe("HP", 2012.65)
for nm, u in (("Voyager 1", V1H), ("Voyager 2", V2H), ("New Horizons", NHD)): info(f"{nm}: ecliptic lat {math.degrees(math.asin(u[2])):.1f}, lon {math.degrees(math.atan2(u[1],u[0]))%360:.1f}, {math.degrees(math.acos(u@NOSE)):.1f} deg from the nose")
info(f"scale radii from the two Voyager 1 crossings: shock {RT0:.1f} au, heliopause {RH0:.1f} au")
info(f"shape ratios, model of 2026 in brackets: shock V1/NH {shp('TS',V1T)/shp('TS',NHD):.3f} (1.084) V2/NH {shp('TS',V2T)/shp('TS',NHD):.3f} (1.053); heliopause {shp('HP',V1H)/shp('HP',NHD):.3f} (1.115), {shp('HP',V2H)/shp('HP',NHD):.3f} (1.086)")
def R_b(k, u, t): return (RT0 if k == "TS" else RH0) * shp(k, u) * breathe(k, t)
case("SWX-V17", "Voyager 2 termination shock, 30 Aug 2007", R_b("TS", V2T, 2007.66), 83.7, 0.05, "au")
case("SWX-V18", "Voyager 2 heliopause, 5 Nov 2018", R_b("HP", V2H, 2018.84), 119.0, 0.05, "au")
RH1 = .5 * (RH0 + 119.0 / shp("HP", V2H) / breathe("HP", 2018.84)); RT1 = .5 * (RT0 + 83.7 / shp("TS", V2T) / breathe("TS", 2007.66))
info(f"shipped scale radii, mean of both spacecraft: shock {RT1:.1f} au, heliopause {RH1:.1f} au; residuals at the four crossings {100*(RT1/RT0-1):+.1f}%, {100*(RT1*shp('TS',V2T)*breathe('TS',2007.66)/83.7-1):+.1f}%, {100*(RH1/RH0-1):+.1f}%, {100*(RH1*shp('HP',V2H)*breathe('HP',2018.84)/119-1):+.1f}%")
def shue(Bz, P): return (10.22 + 1.29 * math.tanh(.184 * (Bz + 8.14))) * P**(-1/6.6)
info(f"Earth's magnetopause at noon: quiet (0 nT, 2 nPa) {shue(0,2):.1f}, storm (-20 nT, 20 nPa) {shue(-20,20):.1f} Earth radii")
def cone(u0, deg):
    p = np.cross(u0, [0, 0, 1.0]); p /= np.linalg.norm(p); return math.cos(math.radians(deg))*u0 + math.sin(math.radians(deg))*p
info("mean surfaces (2.0 nPa) by angle from the nose in the ecliptic, shock/heliopause au: " + ", ".join(f"{d} deg {RT1*shp('TS',cone(NOSE,d)):.0f}/{RH1*shp('HP',cone(NOSE,d)):.0f}" for d in (0, 30, 60, 90, 120, 150, 180)) + f"; north pole {RT1*shp('TS',np.array([0,0,1.])):.0f}/{RH1*shp('HP',np.array([0,0,1.])):.0f}")
yy = np.arange(2011, 2023.6, .1); a = np.array([R_b("TS", V1T, y) for y in yy]); b = np.array([R_b("HP", V1H, y) for y in yy])
info(f"2011-2023 excursion toward Voyager 1: shock {a.max()-a.min():.1f} au (largest {yy[a.argmax()]:.1f}, smallest {yy[a.argmin()]:.1f}), heliopause {b.max()-b.min():.1f} au (largest {yy[b.argmax()]:.1f}); 2026 model 7.7 and 9.3")
fp = lambda n: math.sqrt(n * 1e6 * QE**2 / (EPS0 * ME)) / (2*math.pi)
case("SWX-V19", "plasma frequency at 0.08 electrons/cm3", fp(.08)/1e3, 2.6, 0.05, "kHz")
info(f"plasma frequency: 0.002 /cm3 {fp(.002):.0f} Hz, 0.055 {fp(.055):.0f} Hz, 0.12 {fp(.12):.0f} Hz")
def phi_r(r, phiE, Rt, Rh, s=.35, r0=1.0, step=18.0):
    "modulation potential (MV) at r au; the last 18 MV disappear at the heliopause itself"
    if r >= Rh: return 0.0
    inn = (1 - s) * math.log(Rt / min(max(r, .3), Rt)) / math.log(Rt / r0)
    return max(phiE * inn + (s * phiE - step) * min(1, (Rh - r) / (Rh - Rt)) + step, step)
E70 = TG > .07; cnt70 = lambda ph: trap(J(TG, ph) * E70, TG)
info("modulation and proton flux above 70 MeV relative to interstellar, phi(1 au)=600 MV: " + ", ".join(f"{r:g} au {phi_r(r,600,90,120):.0f} MV {cnt70(phi_r(r,600,90,120))/cnt70(0.):.2f}" for r in (1, 5.2, 10, 30, 60, 90, 105, 115, 119.99, 121)))
fit("SWX-V20", "cosmic-ray step at the heliopause above 70 MeV", 100*(cnt70(0.)/cnt70(phi_r(119.999,600,90,120)) - 1), "9.3", "%", "(the 18 MV step was set to it; Voyager 1 value unconfirmed)")
g = (cnt70(phi_r(10., 600, 90, 120)) / cnt70(phi_r(1., 600, 90, 120)))**(1/9) - 1; info(f"radial gradient 1 to 10 au {100*g:.1f}% per au; 10 to 60 au {100*((cnt70(phi_r(60.,600,90,120))/cnt70(phi_r(10.,600,90,120)))**(1/50)-1):.2f}% per au")
a, b, _ = gcr_free(0.0); info(f"interstellar unshielded dose: {a:.2f} mGy/day, {b:.1f} mSv/day at a point; {b/gcr_free(650)[1]:.1f} times the value at Earth at 650 MV")
def Bpark(r, V=430., Br0=3.5, lat=0.0):
    br = Br0 / r**2; bp = br * OMEGA_SUN * (r*AU - 10*RSUN) * math.cos(lat) / V; return br, bp, math.hypot(br, bp)
def hard_dose(phi, Tmin=.15):
    "dose equivalent from nuclei above Tmin GeV per nucleon, the ones that pass about 10 g/cm2"
    h = 0.0
    for Z, A, F in GROUPS:
        q = TG > Tmin; L = bethe(TG[q]*1000, Z)*.1; h += trap(J(TG[q], phi, 1.0 if Z == 1 else A/Z)*F*L*Q60(L), TG[q])
    return h
info(f"dose equivalent outside the heliosphere over Earth at 650 MV, counting only nuclei above 150 MeV per nucleon: {hard_dose(0.)/hard_dose(650.):.1f} times")
def hardness(phi): return min(1.0, (hard_dose(phi)/hard_dose(400.)) / (gcr_free(phi)[1]/gcr_free(400.)[1]))
PHS = (0, 18, 50, 100, 200, 300, 400)
info("unshielded rates below 400 MV, mGy/day and mSv/day: " + ", ".join(f"{q} MV {gcr_free(float(q))[0]:.2f}/{gcr_free(float(q))[1]:.1f}" for q in PHS[:5]))
info("soft-spectrum factor c(phi) for dose equivalent behind 10 g/cm2 or more: " + ", ".join(f"{q} MV {hardness(float(q)):.2f}" for q in PHS))
for x in (0, 5, 10, 20):
    ci, co = (1 + (hardness(q) - 1) * min(x/10, 1) for q in (18., 0.))
    i_, o_ = KH*gcr_free(18.)[1]*rx(RH, "al", x)*ci, KH*gcr_free(0.)[1]*rx(RH, "al", x)*co
    info(f"heliopause step in dose equivalent behind {x} g/cm2 of aluminum: {i_:.2f} to {o_:.2f} mSv/day at a point ({100*(o_/i_-1):+.0f}%)")
x20 = KH*gcr_free(0.)[1]*rx(RH, "al", 20)*hardness(0.); e20 = KH*gcr_free(650.)[1]*rx(RH, "al", 20)
info(f"behind 20 g/cm2 of aluminum, interstellar space over Earth's distance at 650 MV: {x20/e20:.1f} times ({.51*x20*365.25:.0f} against {.51*e20*365.25:.0f} mSv/year effective)")
xs = np.array([0, .5, .9, 1.0]); info("heliosheath field, nT, at depth fraction 0/0.5/0.9/1: " + "/".join(f"{2.4*Bpark(85.)[1]*(1+2.5*x*x):.2f}" for x in xs))
K = 12
def ripple(u, t, seed, sig, lam=(.15, 1.2), T=(1., 8.)):
    r = np.random.default_rng(seed); k = r.standard_normal((K, 3)); k /= np.linalg.norm(k, axis=1)[:, None]; w = np.exp(r.uniform(math.log(2*math.pi/lam[1]), math.log(2*math.pi/lam[0]), K)); om = 2*np.pi / np.exp(r.uniform(math.log(T[0]), math.log(T[1]), K)); ph = r.uniform(0, 2*np.pi, K)
    return sig * math.sqrt(2 / K) * np.cos((k @ u) * w + om * t + ph).sum()
def boundary(k, u, t, seed, sig):
    "au; synthetic campaign: pressure follows an 11-year cycle whose phase and height come from the seed"
    r = np.random.default_rng(1000 + seed); A = r.uniform(110, 230); ph = r.uniform(0, 11.0); q = SHAPE[k]; ss = (np.arange(60) + .5) * q["tau"] / 10; w = np.exp(-ss / q["tau"])
    P = 1.3 + .009 * ssn(12 * np.mod(t - q["d"] - 1.5 - ss + ph, 11.0) + 6, A); P = float((P * w).sum() / w.sum())
    return (RH1 if k == "HP" else RT1) * shp(k, u) * (P / 2.0)**q["e"] + ripple(u, t, seed + (0 if k == "HP" else 500), sig)
def crossings(k, u, r0, vau, seed, sig, span):
    ts = np.arange(0, span, .02); d = np.array([r0 + vau*q - boundary(k, u, q, seed, sig) for q in ts]); i = np.where(np.diff(np.sign(d)) != 0)[0]
    return [r0 + vau*ts[j] for j in i]
for sd in range(1, 7):
    a = crossings("TS", NHD, 70., 2.9, sd, 1.0, 14.); b = crossings("HP", NHD, 100., 2.9, sd, .8, 12.)
    info(f"campaign {sd}, New Horizons' path at 2.9 au/yr: shock at " + ", ".join(f"{q:.2f}" for q in a) + "; heliopause at " + ", ".join(f"{q:.2f}" for q in b) + " au")
def ne_ism(x): return .055 + .075 * (1 - math.exp(-x / 8.0))
info("electron density beyond the heliopause: " + ", ".join(f"+{x} au {ne_ism(x):.3f} /cm3 ({fp(ne_ism(x))/1e3:.2f} kHz)" for x in (0, 2, 8, 23, 60)))
info("spiral field, nT (radial, azimuthal, total): " + "; ".join(f"{r:g} au " + ", ".join(f"{x:.3g}" for x in Bpark(r)) for r in (.05, .39, 1, 1.52, 5.2, 30, 85)))
info(f"wind just inside the shock at 85 au: {430*slow(85.):.0f} km/s; after a 2.4-fold compression {430*slow(85.)/2.4:.0f} km/s, {n_out(85.)*2.4*1e3:.2f}e-3 /cm3, {2.4*Bpark(85.)[1]:.3f} nT")

sig_cx = lambda EkeV: (4.15 - .531*math.log(EkeV))**2 * (1 - math.exp(-67.3/EkeV))**4.5 * 1e-16      # cm2, hydrogen charge exchange (unconfirmed)
def tail_len(nH, vflow, vrel): return vflow / (nH * sig_cx(5.22e-6 * vrel**2) * vrel * 1e5) / AU      # au; speeds in km/s
info(f"heliotail: charge-exchange length at 0.10 /cm3, flow 100 km/s, relative speed 150 km/s: {tail_len(.10,100,150):.0f} au; range {tail_len(.15,50,200):.0f} to {tail_len(.07,150,120):.0f} au; added to the 125 au tailward shock: {125+tail_len(.10,100,150):.0f} au ({125+tail_len(.15,50,200):.0f} to {125+tail_len(.07,150,120):.0f})")
G180, G120 = (2/.1)**.35, 4**.35
info("heliopause straight down the tail for tail factors exp(-0.8, -0.4, 0, 0.4, 0.8): " + ", ".join(f"{RH1*(G120 + math.exp(z)*(G180-G120))*(1+.075*(-NOSE[2])+.23*NOSE[2]**2):.0f}" for z in (-.8, -.4, 0, .4, .8)) + " au")
def scint(f_GHz, q_rs, S=90.): return min(1.0, (f_GHz/8.4)**-1.4 * (q_rs/3.7)**-1.55 * (.6 + .4*S/90))
info("radio scintillation index for a ray passing the Sun at 4/8/12/20/40 solar radii, S = 90: " + "; ".join(f"{nm} " + "/".join(f"{scint(f, q):.2f}" for q in (4, 8, 12, 20, 40)) for nm, f in (("2.3 GHz", 2.3), ("8.4 GHz", 8.4), ("32 GHz", 32.))))
lam = fom(1e-8, 3, 500); words = 8 * 2**30 / 64
info(f"one gigabyte of commercial memory in 72-bit corrected words: uncorrectable double errors per day, scrubbed daily {words*(72*lam)**2/2:.3f}, hourly {words*(72*lam)**2/2/24:.4f}")

# ----------------------------------------------------------------------------- nuclear
head("SWX-M11 spent reactor")
MU = np.array([.13, .0146, 1.76e-3, 3.17e-4, 5.35e-5, 1.05e-5, 1.14e-6, 1.99e-7, 4.82e-8, 2.62e-9]); GA = np.array([1.96, 1.54, .945, .850, .461, .247, .171, .116, .0649, .0429]) / 100
def decay(P0, burn, t): return float(P0 * (GA * (1 - np.exp(-MU * burn)) * np.exp(-MU * t)).sum())      # ten groups of THP-M16 (document 06)
def spent_dose(P0, burn, t, r, esc=.25): return .5 * esc * decay(P0, burn, t) / (4*math.pi*r*r) * .0031 * 3600
for lab, t in (("1 hour", 3600.), ("1 day", 86400.), ("30 days", 30*86400.), ("1 year", 3.156e7)): info(f"1100 MW engine after a 1 h burn, {lab:7s} later: decay heat {decay(1.1e9,3600,t)/1e3:9.3g} kW, dose rate at 100 m {spent_dose(1.1e9,3600,t,100.):.3g} Gy/h")

# ----------------------------------------------------------------------------- summary
np_, nm_ = sum(o for _, o in RESULTS), sum(not o for _, o in RESULTS)
print("\nmisses: " + ", ".join(c for c, o in RESULTS if not o))
print(f"{np_} PASS, {nm_} MISS, {len(FITS)} FIT (not counted), {time.time()-T_START:.1f} s")
