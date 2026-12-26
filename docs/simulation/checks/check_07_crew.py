"""Checks for docs/simulation/07-life-support-and-crew.md.

Evidence for the design, not game code. It reproduces every worked number in
the document and runs each validation case marked "checked". Published values
that could not be confirmed in an opened source are printed as INFO and never
as PASS. Standard library only; runs in a few seconds.
"""
import math
import random

R = 8.314462618
G0 = 9.80665
MMHG = 133.322
PSI = 6894.757
LB = 0.45359237
ATM = 101325.0
M = {"O2": 31.998e-3, "N2": 28.013e-3, "CO2": 44.010e-3, "H2O": 18.015e-3,
     "H2": 2.016e-3, "CH4": 16.043e-3, "LiOH": 23.948e-3}
MAIR = 28.97e-3
results = []


def case(cid, name, computed, published, tol, unit="", note=""):
    err = (computed - published) / published
    verdict = "PASS" if abs(err) <= tol else "MISS"
    results.append((cid, verdict))
    print(f"{cid:9s} {name:52s} {computed:11.4g} {published:11.4g} {unit:9s}"
          f"{100*err:+8.2f}%  tol {100*tol:g}%  {verdict} {note}")


def info(name, *vals):
    print(f"          {name:52s} " + "  ".join(
        f"{v:.4g}" if isinstance(v, float) else str(v) for v in vals))


def head(t):
    print("\n== " + t)


# ------------------------------------------------------------------ CRW-M1
RQ = 0.860                           # BVAD Table 3-31, nominal activity
W_O2, W_CO2 = 16.49e3, 4.63e3        # Weir coefficients, J per litre at STP
VSTP = 22.414                        # L/mol
L_VAP = 2.43e6                       # J/kg, latent heat at skin temperature
T_SKIN = 307.0                       # K, 34 C
M_BODY = 82.0                        # kg, reference crew member
C_BODY = 3.47e3                      # J/(kg K), specific heat of the body


def metab(power, rq=RQ):
    """Metabolic power (W) -> kg/s of O2 used and CO2 made (Weir)."""
    n = power / (W_O2 + W_CO2 * rq) / VSTP
    return n * M["O2"], n * rq * M["CO2"]


# ICES-2021-365 Table 4, kJ/h -> W
RATE = {"sleep": 317 / 3.6, "nominal": 500 / 3.6,
        "resistive": 1251 / 3.6, "aerobic": 3487 / 3.6}
DEVICE = {"resistive": 39.0, "aerobic": 132.0}
LONG = {"sleep": 8.0, "aerobic": 0.5, "resistive": 1.0, "nominal": 14.5}
SHORT = {"sleep": 8.0, "aerobic": 0.5, "nominal": 15.5}
REST = {"sleep": 8.0, "nominal": 16.0}
AWAKE = {"nominal": 24.0}


def day(s):
    e = sum(RATE[k] * h * 3600 for k, h in s.items())
    d = sum(DEVICE.get(k, 0) * h * 3600 for k, h in s.items())
    return e, d


head("CRW-M1 metabolism")
for k in ("sleep", "nominal", "resistive", "aerobic"):
    o, c = metab(RATE[k])
    info(f"{k}: W, g/h O2, g/h CO2", RATE[k], o * 3.6e6, c * 3.6e6)
eL, dL = day(LONG)
eS, dS = day(SHORT)
case("CRW-V1a", "daily energy, long protocol", eL / 1e6, 12.778, 0.01, "MJ")
case("CRW-V1b", "daily energy, short protocol", eS / 1e6, 12.027, 0.01, "MJ")
oL, cL = metab(eL / 86400)
oS, cS = metab(eS / 86400)
case("CRW-V2a", "oxygen, long protocol", oL * 86400, 0.895, 0.05, "kg/day")
case("CRW-V2b", "carbon dioxide, long protocol", cL * 86400, 1.085, 0.05, "kg/day")
case("CRW-V2c", "oxygen, short protocol", oS * 86400, 0.84, 0.05, "kg/day")
case("CRW-V2d", "carbon dioxide, short protocol", cS * 86400, 1.01, 0.05, "kg/day")

# --- heat balance with vasomotor control, insensible floor and sweating
K_REF = 6.308e6 / 86400 / (34.0 - 24.0)   # W/K, fitted to the long protocol
K_MIN, K_MAX = 3.0, 12.0                  # W/K, vasoconstricted / vasodilated
Q_INS = 0.885 * L_VAP / 86400             # W, respired water (BVAD 0.885 kg/d)
C_EVAP = 0.194                            # W/Pa, maximum evaporation slope
Q_SHIV = 350.0                            # W, largest shivering heat


def p_sat(t_c):
    return 611.2 * math.exp(17.62 * t_c / (243.12 + t_c))


def heat(power, device, t_cab_c, rh=0.40, k_ref=K_REF):
    """Returns sensible W, evaporated W, shivering W, storage rate W."""
    need = power - device
    e_max = max(0.0, C_EVAP * (p_sat(34.0) - rh * p_sat(t_cab_c)))
    dt = T_SKIN - (t_cab_c + 273.15)
    q_s = k_ref * dt                              # the resting split
    if need - q_s > e_max:                        # too hot: vasodilate
        q_s = min(K_MAX * dt, need - e_max)
    elif need - q_s < Q_INS:                      # too cold: vasoconstrict
        q_s = max(K_MIN * dt, need - Q_INS)
    q_l = min(max(need - q_s, Q_INS), max(Q_INS, e_max))
    shiver = min(Q_SHIV, max(0.0, q_s + q_l - need))
    return q_s, q_l, shiver, need + shiver - q_s - q_l


info("k_s reference (fit, 24 C), min, max, W/K", k_ref := K_REF, K_MIN, K_MAX)
info("insensible latent floor W; max evaporation at 24 C 40% RH, 27 C 75% RH",
     Q_INS, C_EVAP * (p_sat(34.0) - 0.40 * p_sat(24.0)),
     C_EVAP * (p_sat(34.0) - 0.75 * p_sat(27.0)))
qs, ql, sh, st = heat(eL / 86400, dL / 86400, 24.0)
case("CRW-V3a", "sensible heat, long protocol (k_s fitted here)",
     qs * 86400 / 1e6, 6.308, 0.05, "MJ/day")
qs, ql, sh, st = heat(eS / 86400, dS / 86400, 24.0)
case("CRW-V3b", "sensible heat, short protocol", qs * 86400 / 1e6, 6.283, 0.05, "MJ/day")
case("CRW-V3c", "evaporated water, short protocol", ql * 86400 / L_VAP, 2.27, 0.05, "kg/day")
for t_c, act, rh in ((18.0, "sleep", 0.40), (3.0, "sleep", 0.40),
                     (27.0, "nominal", 0.75), (35.0, "resistive", 0.75)):
    qs, ql, sh, st = heat(RATE[act], DEVICE.get(act, 0.0), t_c, rh)
    info(f"{act} at {t_c:g} C, {100*rh:g}% RH: sensible, latent, shiver W,"
         " storage kJ/kg per hour", qs, ql, sh, st * 3600 / M_BODY / 1e3)
info("heat-storage limits as core temperature change, K: -4.1, +4.7, +15 kJ/kg",
     -4.1e3 / C_BODY, 4.7e3 / C_BODY, 15e3 / C_BODY)

# --- mass balance of the reference day (BVAD Table 3-31)
O2_D, CO2_D, FOOD_D, POT_D, FOODW_D, METW_D = 0.895, 1.085, 0.800, 3.217, 0.760, 0.490
URINE_D, FECALW_D, RPW_D = 1.420, 0.101, 2.946
SOLIDS_OUT = 0.032 + 0.027 + 0.061          # fecal, perspired, urine solids
dry_per_o2 = (FOOD_D - SOLIDS_OUT) / O2_D
h2o_per_o2 = (FOOD_D - SOLIDS_OUT + O2_D - CO2_D) / O2_D
info("dry food oxidized and water made per kg O2 (from the published day)",
     dry_per_o2, h2o_per_o2)
case("CRW-V1c", "metabolic water from the published mass balance",
     h2o_per_o2 * O2_D, METW_D, 0.05, "kg/day")
water_in = POT_D + FOODW_D + METW_D
water_out = URINE_D + FECALW_D + RPW_D
case("CRW-V1d", "water out against water in, published day", water_out, water_in, 0.01, "kg/day")

# ------------------------------------------------------------------ CRW-V4
head("Apollo 13 lunar module: oxygen and canister")
eR, _ = day(REST)
oR, cR = metab(eR / 86400)
eA, _ = day(AWAKE)
oA, _ = metab(eA / 86400)
info("resting-day mean power W, O2 kg/day, CO2 kg/day", eR / 86400, oR * 86400, cR * 86400)
met_lbh = 3 * oR * 3600 / LB
case("CRW-V4a", "metabolic oxygen, three crew, 8 h sleep", met_lbh, 0.21, 0.05, "lb/h")
case("CRW-V4b", "oxygen used in 82 h, with cabin leaks 0.014 and 0.027 lb/h",
     (met_lbh + 0.014 + 0.027) * 82, 20.3, 0.05, "lb")
info("same case with the crew awake throughout, lb/h (sensitivity)", 3 * oA * 3600 / LB)
pr = 520 * 1055.06 / 3600
rated = metab(pr)[1] * 3600 * 41
rated2 = metab(pr)[1] * 3600 * 17.9
info("primary canister rating, secondary rating, kg CO2", rated, rated2)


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
    return m * R * 297 / (M["CO2"] * vol) / MMHG, load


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
info("secondary at 8.5 h, same curve: mmHg, absorbed / rating",
     *canister(rated2, 8.5, end=END))
for q in (20.0, 60.0):
    info(f"primary at 27.3 h if canister flow were {q:g} m3/h: mmHg",
         canister(rated, 82 / 3, end=END, q_m3h=q)[0])


# ------------------------------------------------------------------ CRW-M3
def pocket(power, v_z, q_z, t=297.0):
    """Steady excess (mmHg), initial slope (mmHg/h), time constant (h)."""
    g = metab(power)[1]
    steady = g * R * t / (M["CO2"] * q_z) / MMHG
    slope = g * R * t / (M["CO2"] * v_z) / MMHG * 3600
    return steady, slope, v_z / q_z / 3600


head("CRW-M3 local air pocket")
for nm, p, v, q in (("ventilated work", RATE["nominal"], 1.0, 0.010),
                    ("ventilated sleep station", RATE["sleep"], 2.0, 0.010),
                    ("sleep station, fan failed, weightless", RATE["sleep"], 2.0, 0.0003),
                    ("sleep station, fan failed, Moon", RATE["sleep"], 2.0,
                     0.0003 + 0.003 * math.sqrt(1.62 / G0)),
                    ("sleep station, fan failed, Mars", RATE["sleep"], 2.0,
                     0.0003 + 0.003 * math.sqrt(3.71 / G0))):
    s, sl, tc = pocket(p, v, q)
    info(f"{nm}: plateau mmHg, first-hour slope mmHg/h, time constant h", s, sl, tc)


# ------------------------------------------------------------------ CRW-M4
def psi_f(g=1.4):
    return math.sqrt(g) * (2 / (g + 1)) ** ((g + 1) / (2 * (g - 1)))


def blow_c(T=297.0, mm=MAIR, g=1.4):
    """Choked blowdown constant c, m/s: dp/dt = -c CdA p / V."""
    return psi_f(g) * math.sqrt(R * T / mm)


head("CRW-M4 leaks and depressurization")
C = blow_c()
info("choked flow factor Psi, blowdown constant m/s at 297 K", psi_f(), C)
V_MIR = 380.0
tau = 11 * 60 / math.log(760 / 690)
cda = V_MIR / (tau * C)
info("Mir: fitted CdA cm2, hole diameter mm at Cd 0.8", cda * 1e4,
     2e3 * math.sqrt(cda / 0.8 / math.pi))
t550 = tau * math.log(760 / 550) / 60
case("CRW-V5", "Mir 1997: minutes from impact to 550 mmHg", t550, 28.0, 0.10, "min",
     "(from hatch closure: %.1f min)" % (t550 - 11))
a1 = 0.8 * math.pi / 4 * (1.0 / 1e3) ** 2
info("Soyuz 11, 4 m3 [U], 1 mm hole at Cd 0.8: e-folding time h", 4 / (C * a1) / 3600)
a115 = 4 * math.log(760 / 50) / (C * 115) / 0.8
info("Soyuz 11, 4 m3 [U], 760 to 50 mmHg in 115 s [U]: CdA cm2, diameter mm at Cd 0.8",
     a115 * 0.8 * 1e4, 2e3 * math.sqrt(a115 / math.pi))
iss = 3.7 * LB / 86400
cda_iss = iss / (ATM * psi_f() * math.sqrt(MAIR / (R * 297)))
info("ISS 3.7 lb/day [U]: kg/day, hole diameter mm at Cd 0.8", iss * 86400,
     2e3 * math.sqrt(cda_iss / 0.8 / math.pi))
info("BVAD design leakage 0.09 kg/day/module: diameter mm at Cd 0.8",
     2e3 * math.sqrt(0.09 / 86400 / (ATM * psi_f() * math.sqrt(MAIR / (R * 297)))
                     / 0.8 / math.pi))
# analytic: the closed form at a 600 s step against a 0.1 s reference
V, area = 100.0, 0.8 * 1e-4
k = C * area / V
coarse = ATM * math.exp(-k * 600) ** 6
fine = ATM
for _ in range(36000):
    fine *= math.exp(-k * 0.1)
case("CRW-V6", "closed-form blowdown, 600 s steps against 0.1 s", coarse, fine, 1e-6, "Pa")


def mdot(p, cda, T=297.0, pext=0.0, g=1.4, mm=MAIR):
    if p <= pext:
        return 0.0
    r = pext / p
    crit = (2 / (g + 1)) ** (g / (g - 1))
    if r <= crit:
        return cda * p * psi_f(g) * math.sqrt(mm / (R * T))
    return cda * p * math.sqrt(mm / (R * T)) * math.sqrt(
        2 * g / (g - 1) * (r ** (2 / g) - r ** ((g + 1) / g)))


# ------------------------------------------------------------------ CRW-M5
head("CRW-M5 hypoxia, with the FAA time-of-useful-consciousness table")
TUC = [(379.8, 1500.0), (321.0, 600.0), (282.0, 240.0), (247.0, 165.0),
       (225.6, 90.0), (178.8, 45.0), (140.7, 18.0), (122.0, 10.5)]
PIO2 = [(0.2095 * (b - 47.0), t) for b, t in TUC]
info("table p_I range, mmHg", PIO2[0][0], PIO2[-1][0])


def tuc(pio2):
    if pio2 >= PIO2[0][0]:
        return math.inf
    if pio2 <= PIO2[-1][0]:
        return PIO2[-1][1]
    for (a, ta), (b, tb) in zip(PIO2, PIO2[1:]):
        if a >= pio2 >= b:
            w = (a - pio2) / (a - b)
            return math.exp(math.log(ta) + w * (math.log(tb) - math.log(ta)))


def ramp(pio2, p_ramp=PIO2[0][0], width=10.0):
    """Debt rate (1/s): zero above the table, rising smoothly into it."""
    if pio2 >= p_ramp:
        return 0.0
    t = tuc(pio2)
    f = min(1.0, (p_ramp - pio2) / width)
    return f / t


info("debt rate 1/s at p_I 69.7, 67, 60, 49 mmHg",
     *[ramp(x) for x in (69.7, 67.0, 60.0, 49.0)])


def loc_time(vol, cda, dt=0.5, x=0.2095, tmax=864000):
    p, h, t, t550 = ATM, 0.0, 0.0, None
    kk = C * cda / vol
    f = math.exp(-kk * dt)
    while t < tmax:
        p *= f
        t += dt
        if t550 is None and p < 550 * MMHG:
            t550 = t
        h += dt * ramp(max(0.0, x * (p / MMHG - 47)))
        if h >= 1:
            return t550, t, p / MMHG
    return t550, None, p / MMHG


info("after a rapid decompression to 25,000, 30,000, 35,000, 40,000 ft: t_u, s",
     *[max(10.5, tuc(0.2095 * (b - 47.0)) / 2) for b in (282.0, 225.6, 178.8, 140.7)])
info("time to 47 mmHg at 1 kPa/s and then 90 s more, s", (ATM - 6266) / 1000 + 90)

for v in (10.0, 100.0, 400.0):
    for d in (5.0, 10.0, 20.0, 50.0):
        cd = 0.8 * math.pi / 4 * (d / 1e3) ** 2
        a, b, q = loc_time(v, cd, dt=max(0.05, v / (C * cd) / 4000))
        info(f"V {v:g} m3, hole {d:g} mm: min to 550, min to no action, mmHg",
             a / 60, b / 60 if b else "none", q)

# ------------------------------------------------------------------ CRW-M6
head("CRW-M6 airlocks")
V_AL = 3.7                             # m3, free gas in a two-person airlock (BVAD section 4.6)


def vent_mass(p, vol=V_AL, T=297.0):
    return p * vol * MAIR / (R * T)


def pump_work(p1, p0=ATM, vol=V_AL, eff=0.30):
    """Isothermal work to move gas from the lock into a reservoir at p0."""
    r = p1 / p0
    return p0 * vol * ((1 - r) - r * math.log(1 / r)) / eff


for p1 in (101.3e3, 13.8e3, 3.4e3):
    info(f"{V_AL} m3 vented from {p1/1e3:g} kPa: kg air lost", vent_mass(p1))
for p1 in (13.8e3, 3.4e3):
    info(f"pump to {p1/1e3:g} kPa: ideal MJ, MJ at 30% efficiency",
         pump_work(p1, eff=1.0) / 1e6, pump_work(p1) / 1e6)
# analytic: the closed form against numerical quadrature of the same integral
n = 20000
r0 = 13.8e3 / ATM
quad = sum(V_AL * math.log(1 / (r0 + (1 - r0) * (i + 0.5) / n)) * ATM * (1 - r0) / n
           for i in range(n))
case("CRW-V6b", "airlock pump work, closed form against quadrature",
     pump_work(13.8e3, eff=1.0), quad, 1e-6, "J")
info("limit of pump work as the end pressure goes to zero, MJ (ideal)", ATM * V_AL / 1e6)

# ------------------------------------------------------------------ CRW-M7
head("CRW-M7 life-support machines")
h2_per_o2 = 2 * M["H2"] / M["O2"]
co2_per_h2 = M["CO2"] / (4 * M["H2"])
h2o_per_co2 = 2 * M["H2O"] / M["CO2"]
h2 = O2_D * h2_per_o2
co2_red = h2 * co2_per_h2
info("hydrogen kg/day, CO2 reduced kg/day, fraction of the day's CO2",
     h2, co2_red, co2_red / CO2_D)
info("Sabatier water kg/day, water electrolyzed kg/day", co2_red * h2o_per_co2,
     O2_D * 2 * M["H2O"] / M["O2"])
li_per_co2 = M["CO2"] / (2 * M["LiOH"])
info("LiOH: kg CO2 per kg LiOH, LiOH kg/person-day at 75% use, with packaging",
     li_per_co2, CO2_D / (li_per_co2 * 0.75), CO2_D / (li_per_co2 * 0.75) * 1.16)
for v in (1.48, 1.85):
    info(f"electrolysis at {v} V: MJ/kg O2, W per person",
         4 * 96485.33 * v / M["O2"] / 1e6, 4 * 96485.33 * v / M["O2"] * O2_D / 86400)

# ------------------------------------------------------------------ CRW-M9
head("CRW-M9 fire")
HC_O2 = 13.1e6
info("kg O2 per MJ burned; pressure rise kPa per MJ in a sealed 10 m3 cabin",
     1 / 13.1, 0.4 * 1e6 / 10.0 / 1e3)
dE = (29.0 - 16.7) * PSI * 10.0 / 0.4
info("16.7 to 29 psia [U] in 10 m3 [U]: MJ, kg O2, share of the cabin O2",
     dE / 1e6, dE / HC_O2, dE / HC_O2 / (16.7 * PSI * 10 * M["O2"] / (R * 297)))
for x, pk in ((0.21, 101.3), (0.265, 70.3), (0.34, 56.5), (1.0, 34.5), (1.0, 115.1)):
    info(f"spread multiplier, O2 {x:g}, {pk:g} kPa [tuned]",
         (x / 0.21) ** 2 * (pk / 101.3) ** (2 / 3), "ppO2 kPa", x * pk)

# ------------------------------------------------------------------ CRW-M10
head("CRW-M10 spacesuits")
L_SUB = 2.50e6
O2T, H2OT, CO2T = 0.55, 3.6, 0.65      # kg, suit stores [U]
EVA_O2 = 0.092                         # kg/CM-h including leakage (BVAD 4-69)
EVA_W_POLE, EVA_W_EQ = 0.3375, 0.625   # kg/CM-h cooling water (BVAD 4-69)
EVA_CO2 = 0.109                        # kg/CM-h (BVAD 4-70)
info("BVAD design EVA rate W; oxygen h, polar water h, equatorial water h, CO2 h",
     352.0, O2T / EVA_O2, H2OT / EVA_W_POLE, H2OT / EVA_W_EQ, CO2T / EVA_CO2)
o, c = metab(352.0)
case("CRW-V10a", "oxygen use at the design EVA rate", o * 3600, 0.086, 0.05, "kg/h")
case("CRW-V10b", "carbon dioxide at the design EVA rate", c * 3600, 0.109, 0.05, "kg/h")
info("sublimator water at 352 W plus 100 W equipment, kg/h", (352 + 100) * 3600 / L_SUB)
left = H2OT - 4 * EVA_W_POLE
back = left / ((500 + 100) * 3600 / L_SUB)
info("after 4 h at the poles: water left kg, walking hours, walk-back km",
     left, back, max(0.0, back - 0.5) * 3.6)
for d in (1.0, 2.0, 4.0):
    q = 0.8 * math.pi / 4 * (d / 1e3) ** 2 * 4.3 * PSI * psi_f() * math.sqrt(
        M["O2"] / (R * 297))
    info(f"suit hole {d:g} mm at 29.6 kPa: kg/h, minutes on a 1.2 kg reserve [U]",
         q * 3600, 1.2 / q / 60)

# ------------------------------------------------------------------ CRW-M11
head("CRW-M11 decompression sickness")


def tissue(p0, pin, mins, half=360.0):
    return pin + (p0 - pin) * 2 ** (-mins / half)


def p_dcs(tr):
    return 1 / (1 + math.exp(-7.0 * (tr - 1.90)))


for nm, pc_, x, pb, ps in (("14.7 psia air, no preparation", 14.7, .7905, 0, 4.3),
                           ("14.7 psia air, 4 h oxygen", 14.7, .7905, 240, 4.3),
                           ("10.2 psia 26.5% O2, 75 min oxygen", 10.2, .735, 75, 4.3),
                           ("8.2 psia 34% O2, 15 min oxygen", 8.2, .66, 15, 4.3),
                           ("14.7 psia air, no preparation, 8.2 psia suit", 14.7, .7905, 0, 8.2)):
    tr = tissue(pc_ * x, 0.0, pb) / ps
    info(f"{nm}: tissue ratio, fleet share [tuned]", tr, p_dcs(tr))
tr58 = .7905 * 14.7 / 5.8
info("sea-level cabin to a 5.8 psia suit: ratio, any case, serious (0.25 of any)",
     tr58, p_dcs(tr58), 0.25 * p_dcs(tr58))
info("NASA-STD-3001 [V2 11032]: serious cases under 15% at 5.8 psia, read")

# ------------------------------------------------------------------ CRW-M12
head("CRW-M12 acceleration")
PH, dph = 130.0, 22.0                    # mmHg and mmHg per g, FAA training text
info("height of blood that weighs 22 mmHg at 1 g, m", dph * MMHG / 1060 / G0)
for b, nm in ((0.0, "no compensation"), (20.0, "settled compensation")):
    info(f"{nm}: greyout (50 mmHg), blackout (20), zero flow, g",
         (PH + b - 50) / dph, (PH + b - 20) / dph, (PH + b) / dph)
case("CRW-V7a", "+Gz greyout onset against the published 3 to 4 g",
     (PH - 50) / dph, 3.5, 0.20, "g")
case("CRW-V7b", "+Gz blackout onset against the published 4 to 6 g",
     (PH + 20 - 20) / dph, 5.0, 0.20, "g")

# NASA-STD-3001 Rev F Tables 6.5-1 and 6.5-3, seated, m/s2
LIMITS = {
    ("x", "emergency"): [(0.5, 373), (120, 86.3), (300, 73.5), (1200, 49.0)],
    ("x", "nominal"): [(0.5, 186), (5, 157), (300, 73.5)],
    ("x", "deconditioned"): [(0.5, 137), (10, 98.1), (30, 78.5), (50, 61.8),
                             (90, 49.0), (120, 42.2), (150, 39.2), (10000, 39.2)],
    ("z", "emergency"): [(0.5, 167), (120, 58.8), (1200, 37.3)],
    ("z", "nominal"): [(0.5, 81.4), (5, 62.8), (1200, 39.2)],
    ("z", "deconditioned"): [(0.5, 19.6), (15, 12.3), (30, 9.81), (36, 9.12),
                             (50, 8.53), (80, 7.55), (120, 6.28), (170, 4.90),
                             (1000, 4.90)],
    ("y", "emergency"): [(0.5, 49.0), (1000, 19.6)],
    ("y", "nominal"): [(0.5, 29.4), (1000, 19.6)],
    ("y", "deconditioned"): [(0.5, 19.6), (100, 9.81), (10000, 9.81)],
    # the negative direction of each axis, same tables
    ("-x", "emergency"): [(0.5, 284), (120, 75.5), (300, 60.8), (1200, 42.2)],
    ("-x", "nominal"): [(0.5, 216), (5, 147), (120, 58.8), (400, 39.2)],
    ("-x", "deconditioned"): [(0.5, 132), (10, 78.5), (30, 58.8), (50, 46.1),
                              (90, 39.7), (100, 39.2), (10000, 39.2)],
    ("-z", "emergency"): [(0.5, 63.7), (120, 22.6), (1200, 15.7)],
    ("-z", "nominal"): [(0.5, 58.8), (5, 37.3), (60, 21.6), (1200, 9.81)],
    ("-z", "deconditioned"): [(0.5, 1.96), (10000, 1.96)],
}


def a_limit(axis, cond, t):
    """Limit acceleration (m/s2) for a duration t (s), log-log interpolated."""
    pts = LIMITS[(axis, cond)]
    if t <= pts[0][0]:
        return pts[0][1]
    if t >= pts[-1][0]:
        return pts[-1][1]
    for (t0, a0), (t1, a1) in zip(pts, pts[1:]):
        if t0 <= t <= t1:
            w = math.log(t / t0) / math.log(t1 / t0)
            return math.exp(math.log(a0) + w * math.log(a1 / a0))


def worst_ratio(trace, axis, cond, levels=200):
    """Largest ratio of time above a level to the time the limit allows."""
    peak = max(a for _, a in trace)
    worst, worst_a = 0.0, 0.0
    for i in range(1, levels + 1):
        a = peak * i / levels
        t_above = 0.0
        for (t0, a0), (t1, a1) in zip(trace, trace[1:]):
            if a0 >= a and a1 >= a:
                t_above += t1 - t0
            elif a0 >= a or a1 >= a:
                t_above += (t1 - t0) * abs((max(a0, a1) - a) / (a1 - a0))
        if t_above <= 0:
            continue
        ratio = a / a_limit(axis, cond, t_above)
        if ratio > worst:
            worst, worst_a = ratio, a
    return worst, worst_a


for cond in ("nominal", "deconditioned", "emergency"):
    info(f"+Ax {cond}: limit m/s2 at 1, 10, 30, 100, 300 s",
         *[a_limit("x", cond, t) for t in (1, 10, 30, 100, 300)])
info("+Az deconditioned: limit m/s2 at 1, 30, 120, 1000 s",
     *[a_limit("z", "deconditioned", t) for t in (1, 30, 120, 1000)])
info("-Ax nominal: limit m/s2 at 1, 10, 30, 100, 300 s",
     *[a_limit("-x", "nominal", t) for t in (1, 10, 30, 100, 300)])

# Mercury-Redstone 3 entry pulse, from the flight report: 0.05 g at 468 s,
# 11.0 g at 500 s, back to about 1 g at 520 s, sinusoidal in shape.
MR3 = [(468 + 32 * i / 64, 11.0 * G0 * math.sin(math.pi / 2 * i / 64))
       for i in range(65)]
MR3 += [(500 + 20 * i / 40, 11.0 * G0 * math.sin(math.pi / 2 * (40 - i) / 40))
        for i in range(1, 41)]
r_mr3, a_mr3 = worst_ratio(MR3, "x", "nominal")
info("MR-3 entry: peak g, worst level g, time above it s", 11.0, a_mr3 / G0,
     sum(1 for _, a in MR3 if a >= a_mr3) * 0.5)
v7c = "PASS" if r_mr3 <= 1.0 else "MISS"
results.append(("CRW-V7c", v7c))
print(f"CRW-V7c   MR-3 entry against the seated +Ax nominal limit: worst "
      f"ratio {r_mr3:.3f}, limit 1.000  {v7c}")
print(f"          MR-3 worst ratio {r_mr3:.3f} against nominal, "
      f"{worst_ratio(MR3, 'x', 'deconditioned')[0]:.3f} against deconditioned, "
      f"{worst_ratio(MR3, 'x', 'emergency')[0]:.3f} against emergency")
SOY = [(0, 8 * G0), (30, 8 * G0), (30.01, 0.0)]
info("ballistic entry 8 g for 30 s [U]: ratio nominal, deconditioned",
     worst_ratio(SOY, "x", "nominal")[0], worst_ratio(SOY, "x", "deconditioned")[0])

# --- landing impact: one damped spring per axis (NTRS 20205003915, Tables 2 and 3)
BRK = {"+x": (62.8, 0.20), "-x": (56.0, 0.04), "y": (58.0, 0.07),
       "+z": (52.9, 0.224), "-z": (47.1, 0.24)}
STAND = {"+x": 6.3, "-x": 5.0, "y": 2.7, "+z": 2.7}      # dynamic response limits, standing
SEAT = {"+x": 35.0, "-x": 28.0, "y": 15.0, "+z": 15.2, "-z": 13.4}


def dr_peak(axis, pulse, tend, dt=1e-4):
    """Largest dynamic response, in g, to a seat acceleration pulse(t) in m/s2."""
    w, z = BRK[axis]
    x = v = t = best = 0.0
    a = pulse(0.0)
    while t < tend:
        # Newmark average acceleration, unconditionally stable
        a1 = pulse(t + dt)
        acc = a - 2 * z * w * v - w * w * x
        d = (a1 - 2 * z * w * (v + dt / 2 * acc) - w * w * (x + dt * v + dt * dt / 4 * acc)) / (
            1 + z * w * dt + w * w * dt * dt / 4)
        x += dt * v + dt * dt / 4 * (acc + d)
        v += dt / 2 * (acc + d)
        a, t = a1, t + dt
        best = max(best, w * w * x / G0)
    return best


def half_sine(peak, rise):
    return lambda t: peak * math.sin(math.pi * t / (2 * rise)) if 0 < t < 2 * rise else 0.0


# Figure 14A of the source, read from the page at 400 dpi: the height of each curve in
# pixels above 10 m/s2, where one decade is 353.25 pixels; rise time is time to the peak
FIG = {"+x": (462.5, 361.0, 272.5, 230.0, 263.0, 278.0),
       "-x": (428.5, 326.5, 238.5, 195.5, 228.5, 244.0),
       "y": (318.5, 215.5, 124.5, 76.0, 114.5, 144.0),
       "+z": (365.5, 262.0, 168.5, 107.5, 125.5, 150.0)}
for sub, (ax, px) in zip("abcd", FIG.items()):
    row = []
    for rt, h in zip((0.005, 0.01, 0.02, 0.045, 0.1, 0.5), px):
        allowed = STAND[ax] / dr_peak(ax, half_sine(1.0, rt), 2 * rt + 0.12)
        row.append(allowed / 10 ** (1 + h / 353.25))
    info(f"allowed peak over published curve, {ax}, six rise times", *row)
    case("CRW-V20" + sub, f"impact, standing {ax}, worst of six rise times",
         max(row, key=lambda q: abs(q - 1)), 1.0, 0.05)
info("-x limit computed with the +x constants, over the published curve",
     *[STAND["-x"] / dr_peak("+x", half_sine(1.0, rt), 2 * rt + 0.12) / 10 ** (1 + h / 353.25)
       for rt, h in zip((0.005, 0.045, 0.5), (428.5, 195.5, 244.0))])
for ax in ("+x", "+z"):
    info(f"seated limit {ax}, half-sine with 45 ms and 0.5 s rise: allowed peak, g",
         *[SEAT[ax] / dr_peak(ax, half_sine(G0, rt), 2 * rt + 0.12) for rt in (0.045, 0.5)])
info("speed change allowed in a very short hit, seated +x, +z, m/s",
     *[SEAT[ax] / dr_peak(ax, half_sine(math.pi / 0.004, 0.001), 0.12) for ax in ("+x", "+z")])

# ------------------------------------------------------------------ CRW-M13
head("CRW-M13 fatigue (SAFTE form, constants [U])")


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
            out.append((asleep, max(0.0, min(100.0, e))))
    return out


run = safte([(0, 16), (1, 8)] * 10 + [(0, 40)])[-2400:]
for h in (8, 16, 19, 24, 36):
    info(f"effectiveness after {h} h awake, %", run[h * 60 - 1][1])
info("mean 17 to 19 h awake; the 0.05% alcohol comparison is 77 [U]",
     sum(run[k][1] for k in range(17 * 60, 19 * 60)) / 120)
w6 = [e for a, e in safte([(0, 18), (1, 6)] * 14)[-1440:] if not a]
w8 = [e for a, e in safte([(0, 16), (1, 8)] * 14)[-1440:] if not a]
info("mean waking effectiveness on 8 h and 6 h of sleep, day 14",
     sum(w8) / len(w8), sum(w6) / len(w6))

# ------------------------------------------------------------------ CRW-M15/16
head("CRW-M15 weightless adaptation, CRW-M16 rotating habitats")
for g, nm in ((0.0, "weightless"), (1.62, "Moon"), (3.71, "Mars")):
    info(f"{nm}: load factor pessimistic (p=0.5), default (1), optimistic (3)",
         (1 - g / G0) ** 0.5, 1 - g / G0, (1 - g / G0) ** 3)


def loss(months, r_pct, b_max, ex=0.0, load=1.0):
    return 100 * b_max * (1 - math.exp(-r_pct / 100 * (1 - 0.75 * ex) * load
                                       * months / b_max))


for mo in (6.0, 12.0, 30.0):
    info(f"hip bone lost % at {mo:g} months: no exercise, full exercise",
         loss(mo, 1.5, 0.40), loss(mo, 1.5, 0.40, ex=1.0))
for mo in (1.0, 6.0):
    info(f"aerobic capacity and strength lost % at {mo:g} months, no exercise",
         loss(mo, 25.0, 0.25), loss(mo, 5.0, 0.25))
for rp in (2, 3, 4, 6):
    w_ = rp * 2 * math.pi / 60
    info(f"{rp} rpm: radius for 1 g and Mars g (m), head-foot drop at 1 g %,"
         " head turn for 2 rad/s2",
         G0 / w_ ** 2, 3.71 / w_ ** 2, 100 * 1.8 / (G0 / w_ ** 2), 2 / w_)

# ------------------------------------------------------------------ CRW-M17/18
head("CRW-M17 dose response, CRW-M18 medical events as thresholds")


def probit(d, d50, k):
    return 0.5 * (1 + math.erf(k * math.log(d / d50) / math.sqrt(2)))


for d in (0.5, 1.0, 2.0, 3.5, 6.0):
    info(f"{d} Gy-Eq: vomiting, death untreated, death treated [U]",
         probit(d, 2.0, 2.0), probit(d, 3.5, 5.5), probit(d, 6.5, 5.5))
# A hidden exposure limit per person, redrawn after each event, reproduces the
# published fleet statistics; this is a design check of the mechanism.
rng = random.Random(20260101)
lam = 0.06                               # serious events per person-year [U]
trials, crew, years = 20000, 4, 900 / 365.25
counts = [0] * 8
for _ in range(trials):
    n = 0
    for _c in range(crew):
        limit = rng.expovariate(lam)
        while limit <= years:
            n += 1
            limit += rng.expovariate(lam)
    counts[min(n, 7)] += 1
mean_n = sum(i * c for i, c in enumerate(counts)) / trials
exp_n = lam * crew * years
case("CRW-V11a", "threshold mechanism: mean serious events, crew of four, 900 days",
     mean_n, exp_n, 0.05, "events")
case("CRW-V11b", "threshold mechanism: chance of at least one",
     1 - counts[0] / trials, 1 - math.exp(-exp_n), 0.05, "")

# ------------------------------------------------------------------ CRW-M19
head("CRW-M19 performance factor")


def psf(pf):
    return min(100.0, math.exp(6.44 * (1 - pf)))


def hep(pf, nominal=1e-3):
    k_ = psf(pf)
    return nominal * k_ / (nominal * (k_ - 1) + 1)


for pf in (1.0, 0.9, 0.75, 0.6):
    info(f"PF {pf}: time multiplier, shaping factor, error probability",
         1 / pf, psf(pf), hep(pf))


def d_co2(c):
    return c ** 2 / (c ** 2 + 40.0 ** 2)


def d_hyp(pio2):
    x = max(0.0, 149.0 - pio2)
    return x ** 4 / (x ** 4 + 90.0 ** 4)


info("CO2 impairment at 3, 5, 15, 40 mmHg", *[d_co2(c) for c in (3.0, 5.0, 15.0, 40.0)])
info("hypoxia impairment at p_I 120, 100, 70 mmHg", *[d_hyp(c) for c in (120.0, 100.0, 70.0)])
info("heat impairment at 2, 4.7, 9.4 kJ/kg", *[0.1 * (q / 4.7) ** 2 for q in (2.0, 4.7, 9.4)])
pf = run[19 * 60 - 1][1] / 100 * (1 - d_co2(5.0)) * (1 - 0.15)
info("19 h awake, 5 mmHg CO2, moderate motion sickness: PF, time, error rate",
     pf, 1 / pf, hep(pf))

# ------------------------------------------------------------- CRW-V8, CRW-V9
head("CRW-M2 cabin: conservation, and Coast against Live")
SCRUB_K = 4 * CO2_D / 86400 / (2.0 * MMHG)    # kg/(s Pa), holds 2 mmHg for four


def crew_power(t, n=4):
    """Four crew: sleep together 8 h; 1.5 h of exercise each, one at a time."""
    h = (t / 3600.0) % 24
    if h < 8:
        return [RATE["sleep"]] * n
    out = [RATE["nominal"]] * n
    k_ = int((h - 9) // 1.5)
    if 0 <= k_ < n and h >= 9:
        out[k_] = RATE["aerobic"] if (h - 9) - 1.5 * k_ < 0.5 else RATE["resistive"]
    return out


def fresh(vols, leak_cda):
    x = {"O2": 0.2095, "N2": 0.7905, "CO2": 0.0}
    return {"vols": list(vols), "leak": leak_cda,
            "m": [{s_: x[s_] * ATM * v * M[s_] / (R * 297) for s_ in x} for v in vols],
            "tot": {"o2_used": 0.0, "co2_made": 0.0, "scrub": 0.0, "leak": 0.0,
                    "draw": 0.0}, "peak": 0.0, "t": 0.0}


def merge(st, on):
    """Coast joins compartments that an open hatch connects; Live splits them."""
    vols, m = st["vols"], st["m"]
    if on and len(m) > 1:
        st["m"] = [{s_: sum(d[s_] for d in m) for s_ in m[0]}]
        st["vols"] = [sum(vols)]
        st["split"] = vols
    elif not on and len(m) == 1 and "split" in st:
        share = [v / sum(st["split"]) for v in st["split"]]
        st["m"] = [{s_: m[0][s_] * f for s_ in m[0]} for f in share]
        st["vols"] = list(st["split"])
    return st


def advance(st, dt, hours, live=True):
    """Step a cabin forward. Coast uses the mean day and merged volumes."""
    st = merge(st, not live)
    vols, m, tot = st["vols"], st["m"], st["tot"]
    share = [v / sum(vols) for v in vols]
    mean = [q * 4 for q in metab(eL / 86400)]
    for i in range(int(round(hours * 3600 / dt))):
        if live:
            r = [metab(q) for q in crew_power(st["t"] + i * dt)]
            use, make = sum(q[0] for q in r), sum(q[1] for q in r)
        else:
            use, make = mean
        for j, v in enumerate(vols):
            uj, mj = use * share[j], make * share[j]
            a = SCRUB_K * share[j] * R * 297 / (M["CO2"] * v)
            leak = st["leak"] * share[j] * C / v
            kk = a + leak
            eq = mj / kk
            c0 = m[j]["CO2"]
            m[j]["CO2"] = eq + (c0 - eq) * math.exp(-kk * dt)
            gone = c0 + mj * dt - m[j]["CO2"]
            tot["scrub"] += gone * a / kk
            lost = gone * leak / kk
            for sp in ("O2", "N2"):
                d = m[j][sp] * -math.expm1(-leak * dt)
                m[j][sp] -= d
                lost += d
            m[j]["O2"] -= uj * dt
            set_pt = 0.2095 * ATM * v * M["O2"] / (R * 297)
            if m[j]["O2"] < set_pt - 0.002 * v:      # regulator with a deadband
                tot["draw"] += set_pt - m[j]["O2"]
                m[j]["O2"] = set_pt
            tot["o2_used"] += uj * dt
            tot["co2_made"] += mj * dt
            tot["leak"] += lost
            st["peak"] = max(st["peak"], m[j]["CO2"] * R * 297 / (M["CO2"] * v) / MMHG)
    st["t"] += hours * 3600
    return st


def balance(st, vols):
    x = {"O2": 0.2095, "N2": 0.7905, "CO2": 0.0}
    start = sum(x[s_] * ATM * sum(vols) * M[s_] / (R * 297) for s_ in x)
    t = st["tot"]
    return (start + t["draw"] + t["co2_made"] - t["o2_used"] - t["scrub"]
            - t["leak"] - sum(sum(d.values()) for d in st["m"])) / start


for vol in (25.0, 100.0, 400.0):
    lv = advance(fresh((vol,), 1e-9), 1.0, 72)
    co = advance(fresh((vol,), 1e-9), 600.0, 72, live=False)
    info(f"{vol:g} m3: ppCO2 peak in Live, mean in Coast, mmHg", lv["peak"],
         co["m"][0]["CO2"] * R * 297 / (M["CO2"] * vol) / MMHG)
# the lagged two-compartment update that the merge rule replaces
V2, Q_EX = 10.0, 0.07
d_, seq = 0.97, []
for _ in range(4):
    d_ = -d_ * (1 - 2 * math.exp(-Q_EX / V2 * 600))
    seq.append(d_)
info("two 10 m3 compartments at a 600 s step, lagged flow: difference per step", *seq)
info("largest step that keeps the lagged form monotone, s (0.69 V/Q)", 0.69 * V2 / Q_EX)

VOLS, LEAK = (60.0, 40.0), 2e-7
live = advance(fresh(VOLS, LEAK), 1.0, 240)
mixed = advance(advance(advance(fresh(VOLS, LEAK), 1.0, 48),
                        600.0, 144, live=False), 1.0, 48)
res = balance(live, VOLS)
ok = abs(res) < 1e-9
print(f"CRW-V8    mass balance residual over 10 days, relative: {res:.2e}  "
      f"tol 1e-9  " + ("PASS" if ok else "MISS"))
results.append(("CRW-V8", "PASS" if ok else "MISS"))
info("mixed-regime residual, relative", balance(mixed, VOLS))
case("CRW-V9a", "CO2 removed in 10 days, 2 d Live, 6 d Coast, 2 d Live",
     mixed["tot"]["scrub"], live["tot"]["scrub"], 1e-2, "kg")
case("CRW-V9b", "air leaked over the same 10 days", mixed["tot"]["leak"],
     live["tot"]["leak"], 1e-2, "kg")
case("CRW-V9c", "oxygen drawn from the tank over the same 10 days",
     mixed["tot"]["draw"], live["tot"]["draw"], 1e-2, "kg")
case("CRW-V9d", "cabin CO2 at the end of the run",
     sum(d["CO2"] for d in mixed["m"]), sum(d["CO2"] for d in live["m"]), 5e-2, "kg")

# ------------------------------------------------------------------ CRW-M8
head("CRW-M8 water loop and the 900-day Mars example")
W_USE = 3.8                       # kg/person-day: 3.217 intake plus hygiene [U]
w_elec = O2_D * 2 * M["H2O"] / M["O2"]
w_sab = co2_red * h2o_per_co2


def net_water(rec, sab):
    return W_USE + w_elec - rec * (W_USE + FOODW_D + METW_D) - (w_sab if sab else 0.0)


info("water electrolyzed and Sabatier water, kg/person-day", w_elec, w_sab)
for nm, rec, sab in (("93.5% recovery, no Sabatier", .935, 0),
                     ("98% recovery, no Sabatier", .98, 0),
                     ("98% recovery with Sabatier", .98, 1)):
    info(f"{nm}: net water kg/person-day (negative is a surplus)", net_water(rec, sab))
crew, days = 4, 900
cd = crew * days
FOOD_PACK = 2.39                  # kg/person-day as supplied, with packaging
N_MOD, LEAK_MOD = 4, 0.09         # modules, kg/day each (BVAD Table 4-1)
AIRLOCK = vent_mass(13.8e3) * 60             # kg of air, 60 cycles pumped to 13.8 kPa
leak_air = LEAK_MOD * N_MOD * days + AIRLOCK
open_ = {"oxygen with tanks (1.3)": O2_D * cd * 1.3,
         "water with tanks (1.05)": W_USE * cd * 1.05,
         "food as supplied": FOOD_PACK * cd,
         "LiOH with packaging": CO2_D / (li_per_co2 * 0.75) * 1.16 * cd,
         "air make-up (leak and airlocks)": leak_air}
for k_, v in open_.items():
    info(f"open loop, {k_}: t", v / 1e3)
info("open loop total, t", sum(open_.values()) / 1e3)
HW, RESERVE = 2500.0, 600.0
# FLR-M6 per-class spares per year on an assumed mix (Tuned): 40% electrolysis and water
# processing at 12%, 20% fans and small pumps at 10%, 40% valve sets and the rest at 4%
spares = (0.40 * 0.12 + 0.20 * 0.10 + 0.40 * 0.04) * HW * days / 365.25
closed = {"water make-up": max(0.0, net_water(.98, 1)) * cd,
          "food as supplied": FOOD_PACK * cd, "equipment": HW, "spares": spares,
          "air make-up": leak_air, "reserves of water and oxygen": RESERVE}
for k_, v in closed.items():
    info(f"closed loop, {k_}: t", v / 1e3)
info("closed loop total, t", sum(closed.values()) / 1e3)
info("days of cover for four from 300 kg of water: full use, with electrolysis,"
     " emergency ration", 300 / (crew * W_USE), 300 / (crew * (W_USE + w_elec)),
     300 / (crew * 2.5))

print("\nSummary: " + ", ".join(f"{a} {b}" for a, b in results))
print("Passes: %d, misses: %d" % (sum(1 for _, b in results if b == "PASS"),
                                  sum(1 for _, b in results if b == "MISS")))
