"""Checks for docs/simulation/07-life-support-and-crew.md.

This is evidence for the design, not game code. It reproduces every worked
number in the document and runs each validation case marked "checked".
Published values marked [U] were not confirmed in an opened source; those
comparisons are printed as INFO and never as PASS.
Standard library only. Runs in a few seconds.
"""
import math

R = 8.314462618
G0 = 9.80665
MMHG = 133.322
PSI = 6894.757
LB = 0.45359237
ATM = 101325.0
M = {"O2": 31.998e-3, "N2": 28.0134e-3, "CO2": 44.0095e-3, "H2O": 18.01528e-3,
     "H2": 2.01588e-3, "CH4": 16.0425e-3, "LiOH": 23.948e-3}
MAIR = 28.97e-3
results = []


def case(cid, name, computed, published, tol, unit="", note=""):
    err = (computed - published) / published
    verdict = "PASS" if abs(err) <= tol else "MISS"
    results.append((cid, verdict))
    print(f"{cid:8s} {name:52s} {computed:11.4g} {published:11.4g} {unit:9s}"
          f"{100*err:+8.2f}%  tol {100*tol:g}%  {verdict} {note}")


def info(name, *vals):
    print(f"         {name:52s} " + "  ".join(
        f"{v:.4g}" if isinstance(v, float) else str(v) for v in vals))


def head(t):
    print("\n== " + t)


# ------------------------------------------------------------------ CRW-M1
RQ = 0.87
W_O2, W_CO2 = 16.49e3, 4.63e3       # Weir coefficients, J per litre at STP
VSTP = 22.414                        # L/mol
L_VAP = 2.43e6                       # J/kg, latent heat at skin temperature


def metab(power, rq=RQ):
    """Metabolic power (W) -> kg/s of O2 used and CO2 made."""
    n = power / (W_O2 + W_CO2 * rq) / VSTP
    return n * M["O2"], n * rq * M["CO2"]


RATE = {"sleep": 88.0, "nominal": 139.0, "resistive": 347.0, "aerobic": 968.0}
DEVICE = {"resistive": 39.0, "aerobic": 132.0}
LONG = {"sleep": 8.0, "aerobic": 0.5, "resistive": 1.0, "nominal": 14.5}
SHORT = {"sleep": 8.0, "aerobic": 0.5, "nominal": 15.5}
REST = {"sleep": 8.0, "nominal": 16.0}


def day(s):
    e = sum(RATE[k] * h * 3600 for k, h in s.items())
    d = sum(DEVICE.get(k, 0) * h * 3600 for k, h in s.items())
    return e, d


head("CRW-M1 metabolism")
for k, p in RATE.items():
    o, c = metab(p)
    info(f"{k}: W, g/h O2, g/h CO2", p, o * 3.6e6, c * 3.6e6)
eL, dL = day(LONG)
eS, dS = day(SHORT)
case("CRW-V1a", "daily energy, long protocol", eL / 1e6, 12.778, 0.01, "MJ")
case("CRW-V1b", "daily energy, short protocol", eS / 1e6, 12.027, 0.01, "MJ")
oL, cL = metab(eL / 86400)
oS, cS = metab(eS / 86400)
case("CRW-V2a", "oxygen, long protocol", oL * 86400, 0.90, 0.05, "kg/day")
case("CRW-V2b", "carbon dioxide, long protocol", cL * 86400, 1.08, 0.05, "kg/day")
case("CRW-V2c", "oxygen, short protocol", oS * 86400, 0.84, 0.05, "kg/day")
case("CRW-V2d", "carbon dioxide, short protocol", cS * 86400, 1.01, 0.05, "kg/day")
K_SENS = 6308e3 / 86400 / 12.0       # W/K, fitted: 34 C skin, 22 C cabin
info("sensible heat coefficient k_s, W/K (fit)", K_SENS)
lat = eS - dS - K_SENS * 12.0 * 86400
case("CRW-V3", "evaporated water, short protocol", lat / L_VAP, 2.27, 0.05, "kg/day")
FOOD_PER_O2 = 0.572 * 0.8437 + 0.428 * 0.3483
H2O_PER_O2 = 1 + FOOD_PER_O2 - RQ * M["CO2"] / M["O2"]
info("dry food oxidized and water made, kg per kg O2", FOOD_PER_O2, H2O_PER_O2)


def water(evap, sweat, o2, urine=1.5, fecal=0.1, moist=0.7):
    made = H2O_PER_O2 * o2
    return made, evap + sweat + urine + fecal - made - moist


for nm, ev, sw, o2 in (("reference profile", 1.85, 0.08, 0.82),
                       ("long protocol", 2.52, 0.43, 0.90)):
    info(f"{nm}: metabolic water, drink needed kg/day", *water(ev, sw, o2))

# ------------------------------------------------------------------ CRW-V4
head("Apollo 13 lunar module (oxygen and canister)")
eR, _ = day(REST)
oR, cR = metab(eR / 86400)
info("resting-day mean power W, O2 kg/day, CO2 kg/day", eR / 86400, oR * 86400, cR * 86400)
met_lbh = 3 * oR * 3600 / LB
case("CRW-V4a", "metabolic oxygen, three crew", met_lbh, 0.21, 0.05, "lb/h")
case("CRW-V4b", "oxygen used in 82 h with both cabin leaks",
     (met_lbh + 0.014 + 0.027) * 82, 20.3, 0.05, "lb")
pr = 520 * 1055.06 / 3600
rated = metab(pr)[1] * 3600 * 41
rated2 = metab(pr)[1] * 3600 * 17.9
used = cR * 3600 * 82
used2 = cR * 3600 * 25.5
info("primary: rated CO2 kg, absorbed CO2 kg, ratio", rated, used, used / rated)
info("secondary: rated CO2 kg, absorbed CO2 kg, ratio", rated2, used2, used2 / rated2)


def canister(rated_kg, hours, q_m3h=36.0, vol=17.0, full=1.0, end=1.7):
    """Cabin CO2 (mmHg) with one canister; 60 s steps, closed form per step."""
    g = 3 * cR
    m, load = 0.0, 0.0
    for _ in range(int(hours * 60)):
        u = load / rated_kg
        eta = max(0.0, min(1.0, (end - u) / (end - full)))
        k = q_m3h / 3600 * eta / vol
        n = m + g * 60 if k < 1e-12 else g / k + (m - g / k) * math.exp(-k * 60)
        load += m + g * 60 - n
        m = n
    return m * R * 295 / (M["CO2"] * vol) / MMHG, load


lo, hi = 1.01, 1.7                 # bisection, 40 fixed iterations
for _ in range(40):
    mid = 0.5 * (lo + hi)
    if canister(rated, 82 / 3, end=mid)[0] > 14.9:
        lo = mid
    else:
        hi = mid
END = 0.5 * (lo + hi)
pc, ld = canister(rated, 82 / 3, end=END)
info("canister end of life, x rating (FIT: primary reaches 14.9 mmHg)", END)
info("primary at 27.3 h: mmHg, CO2 absorbed / rating", pc, ld / rated)
pc, ld = canister(rated2, 8.5, end=END)
info("secondary at 8.5 h, same curve: mmHg, absorbed / rating", pc, ld / rated2)
for q in (20.0, 60.0):
    info(f"primary at 27.3 h if canister flow were {q:g} m3/h: mmHg",
         canister(rated, 82 / 3, end=END, q_m3h=q)[0])
V_LM_CM = 17.0
gm = 3 * cR
t149 = 14.9 * MMHG * V_LM_CM * M["CO2"] / (R * 295) / gm / 3600
info("no removal, 17 m3 [U], 0 to 14.9 mmHg: hours", t149)

# ------------------------------------------------------------------ CRW-M3
head("CRW-M3 local air pocket")
for nm, p in (("sleep", 88.0), ("nominal", 139.0)):
    q = metab(p)[1] / M["CO2"] * R * 295 / MMHG * 3600   # mmHg m3 / h
    info(f"{nm}: source mmHg m3/h; excess at 10 L/s; rise/h in 2 m3", q, q / 36, q / 2)


# ------------------------------------------------------------------ CRW-M4
def psi_f(g=1.4):
    return math.sqrt(g) * (2 / (g + 1)) ** ((g + 1) / (2 * (g - 1)))


def blow_c(T=295.0, mm=MAIR, g=1.4):
    """Choked blowdown constant c, m/s: dp/dt = -c CdA p / V."""
    return psi_f(g) * math.sqrt(R * T / mm)


head("CRW-M4 leaks")
C = blow_c()
info("choked flow factor Psi, blowdown constant m/s", psi_f(), C)
V_MIR = 380.0
tau = 11 * 60 / math.log(760 / 690)
cda = V_MIR / (tau * C)
info("Mir: fitted CdA cm2, diameter mm at Cd 0.8", cda * 1e4,
     2e3 * math.sqrt(cda / 0.8 / math.pi))
t550 = tau * math.log(760 / 550) / 60
case("CRW-V5", "Mir: minutes from impact to 550 mmHg", t550, 28.0, 0.10, "min",
     "(read from hatch closure: %.1f min)" % (t550 - 11))
for d_mm in (1.0,):
    a = math.pi / 4 * (d_mm / 1e3) ** 2
    info("4 m3 cabin [U], 1 mm hole: e-folding hours", 4 / (C * a) / 3600)
a115 = 4 * math.log(760 / 50) / (C * 115)
info("4 m3 cabin [U], 760 to 50 mmHg in 115 s [U]: CdA cm2, dia mm",
     a115 * 1e4, 2e3 * math.sqrt(a115 / math.pi))


def mdot(p, cda, T=295.0, pext=0.0, g=1.4, mm=MAIR):
    if p <= pext:
        return 0.0
    r = pext / p
    crit = (2 / (g + 1)) ** (g / (g - 1))
    if r <= crit:
        return cda * p * psi_f(g) * math.sqrt(mm / (R * T))
    return cda * p * math.sqrt(mm / (R * T)) * math.sqrt(
        2 * g / (g - 1) * (r ** (2 / g) - r ** ((g + 1) / g)))


iss = 3.7 * LB / 86400
cda_iss = iss / (ATM * psi_f() * math.sqrt(MAIR / (R * 295)))
info("ISS 3.7 lb/day: kg/day, hole diameter mm at Cd 0.8", iss * 86400,
     2e3 * math.sqrt(cda_iss / 0.8 / math.pi))
V, area = 100.0, 1e-4
p = ATM
for k in range(36000):
    p -= mdot(p, area) * R * 295 / (MAIR * V) * 0.1
exact = ATM * math.exp(-C * area / V * 3600)
case("CRW-V6", "choked blowdown, stepped against closed form", p, exact, 1e-4, "Pa")

# ------------------------------------------------------------------ CRW-M5
head("CRW-M5 hypoxia, using the time-of-useful-consciousness table [U]")
# altitude ft, ambient mmHg, seconds (midpoint)
TUC = [(18000, 379.8, 1500.0), (22000, 321.0, 600.0), (25000, 282.0, 240.0),
       (28000, 247.0, 165.0), (30000, 225.6, 90.0), (35000, 178.8, 45.0),
       (40000, 140.7, 18.0), (43000, 122.0, 10.5)]
PIO2 = [(0.2095 * (b - 47.0), t) for _, b, t in TUC]


def tuc(pio2):
    if pio2 >= PIO2[0][0]:
        return math.inf
    if pio2 <= PIO2[-1][0]:
        return PIO2[-1][1]
    for (a, ta), (b, tb) in zip(PIO2, PIO2[1:]):
        if a >= pio2 >= b:
            w = (a - pio2) / (a - b)
            return math.exp(math.log(ta) + w * (math.log(tb) - math.log(ta)))


def loc_time(vol, cda, dt=0.5, x=0.2095, tmax=864000):
    p, h, t, t550 = ATM, 0.0, 0.0, None
    k = C * cda / vol
    f = math.exp(-k * dt)
    while t < tmax:
        p *= f
        t += dt
        if t550 is None and p < 550 * MMHG:
            t550 = t
        lim = tuc(max(0.0, x * (p / MMHG - 47)))
        h += dt / lim if lim < math.inf else 0.0
        if h >= 1:
            return t550, t, p / MMHG
    return t550, None, p / MMHG


for v in (10.0, 100.0, 400.0, 1000.0):
    for d in (5.0, 10.0, 20.0, 50.0):
        cd = 0.8 * math.pi / 4 * (d / 1e3) ** 2
        a, b, q = loc_time(v, cd, dt=max(0.05, v / (C * cd) / 4000))
        info(f"V {v:g} m3, hole {d:g} mm: min to 550, min to LOC, mmHg",
             a / 60, b / 60 if b else "none", q)

# ------------------------------------------------------------------ CRW-M6
head("CRW-M6 airlock")
for vol, pres in ((4.5, 13.8e3), (4.5, 3.4e3), (4.5, 101.3e3)):
    info(f"{vol} m3 vented from {pres/1e3:g} kPa: kg air lost",
         pres * vol * MAIR / (R * 295))
info("pump work 101.3 to 13.8 kPa, 4.5 m3, 30% efficient, kJ",
     ATM * 4.5 * (math.log(101.3 / 13.8) - (1 - 13.8 / 101.3)) / 0.30 / 1e3)

# ------------------------------------------------------------------ CRW-M7
head("CRW-M7 oxygen loop and hardware")
h2_per_o2 = 2 * M["H2"] / M["O2"]
co2_per_h2 = M["CO2"] / (4 * M["H2"])
h2o_per_co2 = 2 * M["H2O"] / M["CO2"]
h2 = 0.82 * h2_per_o2
frac = h2 * co2_per_h2 / 1.04
info("hydrogen kg/day, fraction of CO2 it can reduce", h2, frac)
info("water returned kg/day, water electrolyzed kg/day", h2 * co2_per_h2 * h2o_per_co2,
     0.82 * 2 * M["H2O"] / M["O2"])
mol = 2 * M["CO2"] / M["O2"]
info("LiOH: kg CO2/kg, water kg/kg CO2, LiOH kg/person-day (75% used)",
     M["CO2"] / (2 * M["LiOH"]), M["H2O"] / M["CO2"],
     1.04 / (M["CO2"] / (2 * M["LiOH"]) * 0.75))
for v in (1.48, 1.85, 2.3):
    info(f"electrolysis at {v} V: MJ/kg O2, W per person", 4 * 96485.33 * v / M["O2"] / 1e6,
         4 * 96485.33 * v / M["O2"] * 0.82 / 86400)
info("plant food, W of lighting per person at 2.5% [tuned]", 12.0e6 / 0.025 / 86400)

# ------------------------------------------------------------------ CRW-M9
head("CRW-M9 fire")
HC_O2 = 13.1e6
info("O2 burned / pressure rise kPa per MJ in 10 m3, sealed", 1 / 13.1,
     0.4 * 1e6 / 10.0 / 1e3)
dp = (29.0 - 16.7) * PSI
dE = dp * 10.0 / 0.4
info("16.7 to 29 psia [U] in 10 m3 [U]: MJ, kg O2, share of cabin O2",
     dE / 1e6, dE / HC_O2, dE / HC_O2 / (16.7 * PSI * 10 * M["O2"] / (R * 295)))
for x, pk in ((0.21, 101.3), (0.265, 70.3), (0.34, 56.5), (1.0, 34.5), (1.0, 115.1)):
    info(f"spread multiplier, O2 {x:g}, {pk} kPa [tuned]",
         (x / 0.21) ** 2 * (pk / 101.3) ** 0.67, "ppO2 kPa", x * pk)

# ------------------------------------------------------------------ CRW-M10/11
head("CRW-M10 suits, CRW-M11 decompression sickness")
for nm, p in (("A7L", 3.75), ("EMU", 4.3), ("Orlan", 5.8), ("exploration", 8.2)):
    info(f"{nm}: psia, kPa", p, p * PSI / 1e3)
L_SUB = 2.50e6
for pw in (200.0, 270.0, 400.0):
    o, c = metab(pw)
    info(f"EVA at {pw:g} W: g/h O2, g/h CO2, kg/h water at 100 W equipment",
         o * 3.6e6, c * 3.6e6, (pw + 100) * 3600 / L_SUB)


O2T, H2OT, CO2T = 0.55, 3.6, 0.65      # kg, suit stores [U]
o, c = metab(270.0)
wrate = 370 * 3600 / L_SUB
info("270 W: hours of oxygen, water, CO2 capacity", O2T / (o * 3600 + 0.01), H2OT / wrate,
     CO2T / (c * 3600))
left = H2OT - 4 * wrate
back = left / (500 * 3600 / L_SUB)
info("after 4 h: water left kg, walking hours at 400 W, walk-back km", left, back,
     (back - 0.5) * 3.6)
for d in (1.0, 2.0, 4.0):
    q = 0.8 * math.pi / 4 * (d / 1e3) ** 2 * 4.3 * PSI * psi_f() * math.sqrt(M["O2"] / (R * 295))
    info(f"suit hole {d:g} mm at 29.6 kPa: kg/h, minutes from 1.2 kg reserve [U]",
         q * 3600, 1.2 / q / 60)


def tissue(p0, pin, mins, half=360.0):
    return pin + (p0 - pin) * 2 ** (-mins / half)


for nm, pc, x, pb, ps in (("14.7 psia air, no prebreathe", 14.7, .7905, 0, 4.3),
                          ("14.7 psia air, 4 h oxygen", 14.7, .7905, 240, 4.3),
                          ("10.2 psia 26.5% O2, 75 min oxygen", 10.2, .735, 75, 4.3),
                          ("8.2 psia 34% O2, 15 min oxygen", 8.2, .66, 15, 4.3),
                          ("14.7 psia air, no prebreathe, 8.2 suit", 14.7, .7905, 0, 8.2)):
    tr = tissue(pc * x, 0.0, pb) / ps
    pdcs = 1 / (1 + math.exp(-7.0 * (tr - 1.90)))
    info(f"{nm}: tissue ratio, P(DCS) [tuned]", tr, pdcs)

tr = .7905 * 14.7 / 5.8
info("sea-level cabin to 5.8 psia suit: ratio, P(any), P(serious = 0.25 any)", tr,
     1 / (1 + math.exp(-7.0 * (tr - 1.90))), 0.25 / (1 + math.exp(-7.0 * (tr - 1.90))))

# ------------------------------------------------------------------ CRW-M12
head("CRW-M12 acceleration")
dph = 1060 * G0 * 0.30 / MMHG
info("eye-to-heart column, mmHg per g", dph)
black = (120 - 20) / dph
case("CRW-V7", "+Gz blackout onset against middle of 4 to 6 g", black, 5.0, 0.20, "g")
info("greyout (50 mmHg) g, loss of consciousness (0 mmHg) g", 70 / dph, 120 / dph)

AXIS = {"+Gx": 3.0, "-Gx": 2.5, "+Gz": 2.0, "-Gz": 1.2, "Gy": 1.5}


def endure(axis, n, decond=1.0):
    """Tuned endurance, seconds: 1800 s at the axis reference level, g^-4."""
    return 1800.0 * (AXIS[axis] * decond / n) ** 4


for ax in AXIS:
    info(f"{ax}: endurance s at 3, 4, 6, 8, 10 g [tuned]",
         *[endure(ax, n) for n in (3, 4, 6, 8, 10)])

# ------------------------------------------------------------------ CRW-M13


def safte(sched, start=7.0, K=0.5, Rc=2880.0, f=0.0026243, sa=0.55, ph=18.0,
          ph2=3.0, beta=0.5, a1=7.0, a2=5.0, imax=5.0, ii=0.04, smax=4.4):
    res, t, aw, si, out = Rc, start, 1e9, 1.0, []
    for asleep, hours in sched:
        for _ in range(int(round(hours * 60))):
            td = t % 24
            c = (math.cos(2 * math.pi * (td - ph) / 24)
                 + beta * math.cos(4 * math.pi * (td - ph - ph2) / 24))
            if asleep:
                si = min(smax, max(0.0, -sa * c + f * (Rc - res)))
                res, aw = min(Rc, res + si), 0.0
            else:
                res, aw = max(0.0, res - K), aw + 1
            e = 100 * res / Rc + (a1 + a2 * (Rc - res) / Rc) * c
            if not asleep and aw < 120:
                e -= imax * math.exp(-aw * ii / max(si, 1e-3))
            t += 1 / 60
            out.append((asleep, e))
    return out


head("CRW-M13 fatigue (SAFTE form, constants [U])")
base = [(0, 16), (1, 8)] * 10
run = safte(base + [(0, 40)])[-2400:]
for h in (2, 8, 16, 17, 19, 24, 36):
    info(f"effectiveness after {h} h awake, %", run[h * 60 - 1][1])
mean = sum(run[k][1] for k in range(17 * 60, 19 * 60)) / 120
info("mean 17 to 19 h awake; 0.05% alcohol equivalent is 77 [U]", mean)
short = safte([(0, 18), (1, 6)] * 14)
w = [e for a, e in short[-1440:] if not a]
full = safte([(0, 16), (1, 8)] * 14)
w8 = [e for a, e in full[-1440:] if not a]
info("mean waking effectiveness, 8 h and 6 h sleep, day 14", sum(w8) / len(w8), sum(w) / len(w))

# ------------------------------------------------------------------ CRW-M16
head("CRW-M16 rotating habitat")
for g in (1.0, 0.38, 0.165):
    info(f"radius m for {g:g} g at 2, 3, 4, 6 rpm",
         *[g * G0 / (rp * 2 * math.pi / 60) ** 2 for rp in (2, 3, 4, 6)])
for rp, r in ((2, 224.0), (4, 56.0), (6, 24.8)):
    w_ = rp * 2 * math.pi / 60
    info(f"{rp} rpm, {r} m: head-foot drop %, Coriolis share at 1 m/s %",
         100 * 1.8 / r, 100 * 2 * w_ * 1.0 / G0)

for rp in (2, 3, 4, 6):
    info(f"{rp} rpm: head-turn rate that reaches 2 rad/s2, rad/s", 2 / (rp * 2 * math.pi / 60))

head("CRW-M15 weightless adaptation")
for nm, g, p_ in (("weightless", 0.0, 1.0), ("Moon", 0.165, 1.0), ("Mars", 0.38, 1.0)):
    info(f"{nm}: load factor pessimistic, default, optimistic",
         (1 - g) ** 0.5, (1 - g), (1 - g) ** 3)


def bone(months, ex, load):
    return 100 * 0.40 * (1 - math.exp(-0.015 * (1 - 0.75 * ex) * load * months / 0.40))


for nm, mo in (("6 months", 6.0), ("12 months", 12.0), ("30 months", 30.0)):
    info(f"hip bone lost %, {nm}: no exercise, full exercise", bone(mo, 0, 1), bone(mo, 1, 1))

# ------------------------------------------------------------------ CRW-M17/18
head("CRW-M17 dose response, CRW-M18 medical events")


def probit(d, d50, slope):
    return 0.5 * (1 + math.erf(slope * math.log(d / d50) / math.sqrt(2)))


for d in (0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0):
    info(f"{d} Gy-Eq: vomiting, death untreated, death treated [tuned]",
         probit(d, 2.0, 2.0), probit(d, 3.5, 5.5), probit(d, 6.5, 5.5))
lam = 0.06 * 4 * 900 / 365.25
info("serious events expected, chance of at least one [rate U]", lam, 1 - math.exp(-lam))

# ------------------------------------------------------------------ CRW-M19
head("CRW-M19 performance")


def psf(pf):
    return min(100.0, math.exp(6.44 * (1 - pf)))


def hep(pf, nominal=1e-3):
    k = psf(pf)
    return nominal * k / (nominal * (k - 1) + 1)


for pf in (1.0, 0.9, 0.75, 0.6, 0.4):
    info(f"PF {pf}: time multiplier, PSF, error probability", 1 / pf, psf(pf), hep(pf))


def d_co2(c):
    return c ** 2 / (c ** 2 + 40.0 ** 2)


def d_hyp(pio2):
    x = max(0.0, 149.0 - pio2)
    return x ** 4 / (x ** 4 + 90.0 ** 4)


info("CO2 impairment at 3, 5, 15, 40 mmHg", *[d_co2(c) for c in (3.0, 5.0, 15.0, 40.0)])
info("hypoxia impairment at PIO2 120, 100, 70 mmHg", *[d_hyp(c) for c in (120.0, 100.0, 70.0)])
info("heat impairment at 2, 4.7, 9.4 kJ/kg", *[0.1 * (q / 4.7) ** 2 for q in (2.0, 4.7, 9.4)])
e19 = run[19 * 60 - 1][1] / 100
pf = e19 * (1 - d_co2(5.0)) * (1 - 0.15)
info("19 h awake, 5 mmHg CO2, moderate motion sickness: PF, time, error", pf, 1 / pf, hep(pf))

# ------------------------------------------------------------------ CRW-V8/9
head("CRW-M2 cabin: conservation, and Coast against Live")


def crew_power(t):
    """Four crew: sleep together 8 h; 1.5 h of exercise each, one at a time."""
    h = (t / 3600.0) % 24
    if h < 8:
        return [RATE["sleep"]] * 4
    out = [RATE["nominal"]] * 4
    k = int((h - 9) // 1.5)
    if 0 <= k < 4 and h >= 9:
        out[k] = RATE["aerobic"] if (h - 9) - 1.5 * k < 0.5 else RATE["resistive"]
    return out


def cabin(dt, hours, vol=100.0, live=True, leak_cda=1e-9):
    """Well-mixed cabin. Every species uses the closed form over one step."""
    x = {"O2": 0.2095, "N2": 0.7905, "CO2": 0.0}
    m = {s: x[s] * ATM * vol * M[s] / (R * 295) for s in x}
    start = sum(m.values())
    a = 4 * 1.04 / 86400 / (2.0 * MMHG) * R * 295 / (M["CO2"] * vol)
    leak = leak_cda * C / vol
    tot = {"o2_used": 0.0, "co2_made": 0.0, "scrub": 0.0, "leak": 0.0, "makeup": 0.0}
    peak = 0.0
    mean = [x_ * 4 for x_ in metab(eL / 86400)]
    for i in range(int(round(hours * 3600 / dt))):
        if live:
            r = [metab(q) for q in crew_power(i * dt)]
            use, make = sum(q[0] for q in r), sum(q[1] for q in r)
        else:
            use, make = mean
        k = a + leak
        c0, eq = m["CO2"], make / k
        m["CO2"] = eq + (c0 - eq) * math.exp(-k * dt)
        gone = c0 + make * dt - m["CO2"]
        tot["scrub"] += gone * a / k
        lost = gone * leak / k
        for sp in ("O2", "N2"):
            d = m[sp] * -math.expm1(-leak * dt)
            m[sp] -= d
            lost += d
        m["O2"] -= use * dt                       # consumption
        m["O2"] += use * dt                       # makeup at the same mean rate
        tot["makeup"] += use * dt
        tot["o2_used"] += use * dt
        tot["co2_made"] += make * dt
        tot["leak"] += lost
        peak = max(peak, m["CO2"])
    bal = (start + tot["makeup"] + tot["co2_made"] - tot["o2_used"] - tot["scrub"]
           - tot["leak"] - sum(m.values()))
    f = R * 295 / (M["CO2"] * vol) / MMHG
    return m["CO2"] * f, peak * f, tot, bal / start


for vol in (25.0, 100.0, 400.0):
    lv = cabin(1.0, 72, vol)
    co = cabin(600.0, 72, vol, live=False)
    info(f"{vol:g} m3: ppCO2 peak Live, mean Coast, mmHg", lv[1], co[0])
live = cabin(1.0, 240)
coast = cabin(600.0, 240, live=False)
ok = abs(live[3]) < 1e-9
print(f"CRW-V8   mass balance residual over 10 days, relative: {live[3]:.2e}  tol 1e-9  "
      + ("PASS" if ok else "MISS"))
results.append(("CRW-V8", "PASS" if ok else "MISS"))
case("CRW-V9a", "CO2 removed in 10 days, Coast against Live",
     coast[2]["scrub"], live[2]["scrub"], 1e-3, "kg")
case("CRW-V9b", "oxygen used in 10 days, Coast against Live",
     coast[2]["o2_used"], live[2]["o2_used"], 1e-3, "kg")

# ------------------------------------------------------------------ Mars example
head("Water loop and 900-day Mars example")
POT = 3.8                        # kg/person-day, about one gallon
crew, days = 4, 900
cd = crew * days
o2, co2, dry, moist = 0.82, 1.04, 0.62, 0.70
made = H2O_PER_O2 * o2
gross = POT + moist + made


def loop(rec, sab):
    collected = gross
    back = rec * collected
    elec = o2 * 2 * M["H2O"] / M["O2"] if sab is not None else 0.0
    ret = (h2 * co2_per_h2 * h2o_per_co2) * sab if sab else 0.0
    return POT + elec - back - ret      # kg water needed per person-day


info("water made by metabolism, gross water in the loop kg/person-day", made, gross)
for nm, rec, sab in (("93.5% recovery, no Sabatier", .935, 0.0),
                     ("98% recovery, no Sabatier", .98, 0.0),
                     ("98% recovery, Sabatier", .98, 1.0)):
    info(f"{nm}: net water kg/person-day (negative is surplus)", loop(rec, sab))
food = 1.8
open_ = {"oxygen": o2 * cd * 1.3, "water": POT * cd * 1.05, "food": food * cd,
         "LiOH": 1.75 * cd}
info("open loop kg: O2 with tanks, water, food, LiOH", *[float(v) for v in open_.values()])
info("open loop total t", sum(open_.values()) / 1e3)
need = max(0.0, loop(.98, 1.0)) * cd
hw = 2500.0
spares = 0.10 * hw * days / 365.25
closed = need + food * cd + hw + spares + 300 * 2
info("closed loop kg: water, food, hardware, spares, reserve total t", need, food * cd, hw,
     spares, closed / 1e3)
info("days of 4-crew cover from 300 kg water if recovery stops", 300 / (4 * POT))
info("same at 2.5 kg/person-day emergency ration", 300 / (4 * 2.5))

print("\nSummary: " + ", ".join(f"{a} {b}" for a, b in results))
