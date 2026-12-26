"""Design evidence for docs/simulation/11-off-world-industry.md. Not game code.

Reproduces the worked numbers in the document and runs every validation case
marked "checked". Standard library, numpy and scipy only. Nothing in the game
may import it. Run: python check_11_industry.py

Labels in the printout
  read      the published value was read in the source that the document cites
  memory    the published value is widely quoted but was not confirmed in a source
  analytic  closed form, or a second and independent way of computing the same thing
  FIT       the published value set a parameter, so it is not a validation
A comparison outside its tolerance prints MISS. The tolerances are those of the document.
"""
import math
import time

import numpy as np
from scipy.integrate import quad
from scipy.optimize import linprog
from scipy.special import erf

T_START = time.time()
RESULTS = []


def head(t):
    print("\n== " + t)


def val(name, x, unit=""):
    print(f"    {name:78s} {x:13.6g} {unit}")


def case(cid, what, got, pub, tol, unit="", src="analytic", mode="rel"):
    """mode rel: tol is a fraction. abs: same unit. ratio: within a factor tol."""
    if mode == "rel":
        err = (got - pub) / pub
        ok, e, t = abs(err) <= tol, f"{100*err:+.2g}%", f"{100*tol:g}%"
    elif mode == "abs":
        err = got - pub
        ok, e, t = abs(err) <= tol, f"{err:+.2g}", f"{tol:g}"
    else:
        err = got / pub
        ok, e, t = 1 / tol <= err <= tol, f"x{err:.2f}", f"factor {tol:g}"
    flag = "fit" if src == "FIT" else ("PASS" if ok else "MISS")
    print(f"{cid:9s} {what:64s} computed {got:11.5g} published {pub:11.5g} {unit:9s} "
          f"error {e:>9s} tol {t:9s} {src:8s} {flag}")
    RESULTS.append((cid, flag))
    return ok


# ------------------------------------------------------------------ constants
R = 8.314462618        # J/(mol K), reference/constants.md
F = 1.602176634e-19 * 6.02214076e23   # C/mol
G0 = 9.80665
YEAR = 365.25 * 86400.0
DAY = 86400.0
SOL = 88775.244        # s, mean solar day on Mars (unconfirmed)
KWH = 3.6e6
AMU = 1.66053907e-27
AT = {'H': 1.008, 'C': 12.011, 'N': 14.007, 'O': 15.999, 'Si': 28.085, 'Fe': 55.845,
      'Ti': 47.867, 'Al': 26.982, 'Mg': 24.305, 'Ca': 40.078}
SP = {'H2': {'H': 2}, 'O2': {'O': 2}, 'H2O': {'H': 2, 'O': 1}, 'CO2': {'C': 1, 'O': 2},
      'CO': {'C': 1, 'O': 1}, 'CH4': {'C': 1, 'H': 4}, 'N2': {'N': 2},
      'FeTiO3': {'Fe': 1, 'Ti': 1, 'O': 3}, 'Fe': {'Fe': 1}, 'TiO2': {'Ti': 1, 'O': 2},
      'FeO': {'Fe': 1, 'O': 1}, 'SiO2': {'Si': 1, 'O': 2}, 'Si': {'Si': 1},
      'Al2O3': {'Al': 2, 'O': 3}, 'Al': {'Al': 1}, 'MgO': {'Mg': 1, 'O': 1}, 'Mg': {'Mg': 1},
      'CaO': {'Ca': 1, 'O': 1}, 'Ca': {'Ca': 1}, 'MgSiO3': {'Mg': 1, 'Si': 1, 'O': 3}}
M = {s: sum(AT[e] * n for e, n in f.items()) for s, f in SP.items()}   # g/mol
# standard enthalpies of formation at 298 K, kJ/mol
HF = {'H2O(l)': -285.83, 'H2O': -241.826, 'CO2': -393.51, 'CO': -110.53, 'CH4': -74.87,
      'O2': 0.0, 'H2': 0.0, 'FeTiO3': -1235.5, 'Fe': 0.0, 'TiO2': -944.7, 'FeO': -272.0,
      'SiO2': -910.7, 'Si': 0.0, 'Al2O3': -1675.7, 'Al': 0.0, 'MgO': -601.6, 'Mg': 0.0,
      'CaO': -634.9, 'Ca': 0.0}

# ================================================================== IND-M1 recipes
head("IND-M1 Recipes: element balance and integer mass closure")
# moles, negative = consumed
RECIPES = {
    'water electrolysis': {'H2O': -2, 'H2': 2, 'O2': 1},
    'CO2 electrolysis': {'CO2': -2, 'CO': 2, 'O2': 1},
    'Sabatier': {'CO2': -1, 'H2': -4, 'CH4': 1, 'H2O': 2},
    'methane plant, net': {'CO2': -1, 'H2O': -2, 'CH4': 1, 'O2': 2},
    'ilmenite reduction, net': {'FeTiO3': -2, 'Fe': 2, 'TiO2': 2, 'O2': 1},
    'carbothermal, net': {'MgSiO3': -1, 'Si': 1, 'MgO': 1, 'O2': 1},
    'silica electrolysis': {'SiO2': -1, 'Si': 1, 'O2': 1},
    'alumina electrolysis': {'Al2O3': -2, 'Al': 4, 'O2': 3},
}
Q = 1_000_000   # integer mg of each species per kg of total feed


def integer_recipe(mol):
    """Coefficients in integer mg per 1,000,000 mg of feed. The largest product closes the sum."""
    feed = -sum(n * M[s] for s, n in mol.items() if n < 0)
    c = {s: int(round(Q * n * M[s] / feed)) for s, n in mol.items()}
    ins = [s for s in c if c[s] < 0]
    big_in = min(ins, key=lambda s: c[s])
    c[big_in] -= sum(c[s] for s in ins) + Q
    big_out = max((s for s in c if c[s] > 0), key=lambda s: c[s])
    c[big_out] += -sum(c.values())
    return c


worst_el, worst_sum = 0.0, 0
INTREC = {}
for name, mol in RECIPES.items():
    bal = {}
    for s, n in mol.items():
        for e, k in SP[s].items():
            bal[e] = bal.get(e, 0) + n * k
    assert all(v == 0 for v in bal.values()), name
    c = integer_recipe(mol)
    INTREC[name] = c
    worst_sum = max(worst_sum, abs(sum(c.values())))
    for e in bal:
        el = sum(c[s] * SP[s].get(e, 0) * AT[e] / M[s] for s in c)
        worst_el = max(worst_el, abs(el) / Q)
    print("    " + name.ljust(26) + ", ".join(f"{s} {v/Q:+.6f}" for s, v in c.items()))
case('IND-V1', 'Integer recipes: worst total-mass residue', worst_sum, 0, 0, 'mg', mode='abs')
case('IND-V1', 'Integer recipes: worst element residue per kg of feed', worst_el, 0, 2e-6, 'kg/kg', mode='abs')

# ================================================================== IND-M3 chemistry energy
head("IND-M3 Electrochemical oxygen and least energies")
KV = 4 * F / (M['O2'] * 1e-3) / KWH    # kWh per kg O2 per volt
val("Energy per kg O2 per volt of cell", KV, "kWh/(kg V)")


def e_o2(v, eta_f=1.0):
    return KV * v / eta_f


def rxn(h):  # kJ per kg O2 -> kWh/kg
    return h / (M['O2'] * 1e-3) / 3600


H_split = {'H2O(l)': 2 * 285.83, 'CO2': 2 * (393.51 - 110.53), 'FeO': 2 * 272.0, 'SiO2': 910.7,
           'TiO2': 944.7, 'Al2O3': 1675.7 * 2 / 3, 'MgO': 2 * 601.6, 'CaO': 2 * 634.9}
for k, h in H_split.items():
    val(f"{k}: enthalpy to free 1 kg O2 (298 K)", rxn(h), "kWh/kg")
val("Water, thermoneutral voltage", 285.83e3 / (2 * F), "V")
val("Water at 1.85 V per cell", e_o2(1.85), "kWh/kg O2")
val("Water at 1.85 V per cell, per kg H2", e_o2(1.85) * M['O2'] / (2 * M['H2']), "kWh/kg H2")
val("Heat released by Sabatier per kg CH4", (4 * 0 - (HF['CH4'] + 2 * HF['H2O'] - HF['CO2'])) / M['CH4'] / 3.6, "kWh/kg")

# liquefaction: w_min = T0*ds - dh from T0, 1 atm to saturated liquid at 1 atm (CoolProp 8.1.0)
LIQ = {  # T0: (dh kJ/kg, ds kJ/kgK)
    'O2': {300: (406.1, 3.4710), 250: (360.2, 3.3038), 200: (314.5, 3.0998)},
    'CH4': {300: (914.1, 6.6883), 250: (804.8, 6.2899), 200: (698.7, 5.8167)},
    'H2 (normal)': {300: (3958.3, 53.4645), 250: (3248.3, 50.8764), 200: (2557.1, 47.7938)},
    'H2 (para)': {300: (4455.8, 56.7922), 250: (3702.9, 54.0456), 200: (2918.4, 50.5413)},
    'N2': {300: (433.2, 4.0076), 250: (381.1, 3.8177), 200: (329.0, 3.5850)},
}


def wmin(g, T0):
    dh, ds = LIQ[g][T0]
    return (T0 * ds - dh) * 1e3 / KWH


for g in LIQ:
    val(f"{g}: least work to liquefy from 300 / 250 / 200 K: 300 K", wmin(g, 300), "kWh/kg")
    val("      250 K", wmin(g, 250), "kWh/kg")
    val("      200 K", wmin(g, 200), "kWh/kg")
case('IND-V3', 'Oxygen liquefaction minimum, 300 K', wmin('O2', 300) * 3600, 635.6, 0.01, 'kJ/kg', 'memory')
case('IND-V3', 'Methane liquefaction minimum, 300 K', wmin('CH4', 300) * 3600, 1091, 0.01, 'kJ/kg', 'memory')
case('IND-V3', 'Nitrogen liquefaction minimum, 300 K', wmin('N2', 300) * 3600, 768.1, 0.01, 'kJ/kg', 'memory')
case('IND-V3', 'Hydrogen liquefaction minimum, 300 K, no spin conversion', wmin('H2 (normal)', 300) * 3600, 12019, 0.01, 'kJ/kg', 'memory')

# MOXIE by Faraday's law
def soxe_rate(I, cells):
    """O2 mass flow, kg/s, for a stack of cells in series carrying current I (A)."""
    return cells * I * M['O2'] * 1e-3 / (4 * F)


for amp, pub in ((2.0, 6.0), (1.6, 4.8), (1.2, 3.6)):
    case('IND-V2', f'MOXIE oxygen rate, 10 cells in series at {amp} A', soxe_rate(amp, 10) * 3.6e6, pub, 0.02, 'g/h', 'read')
RUNS = [(59, 5.4), (74, 6.9), (71, 6.9), (96, 8.9), (82, 8.1), (73, 6.9), (74, 6.8)]   # minutes, grams
val("MOXIE, first seven runs: grams", sum(g for _, g in RUNS))
val("      mean rate", sum(g for _, g in RUNS) / sum(t for t, _ in RUNS) * 60, "g/h")
val("      share of the CO2 intake (55 g/h) used at 6 and 8 g/h", 6 * 2 * M['CO2'] / M['O2'] / 55, f"and {8*2*M['CO2']/M['O2']/55:.2f}")
val("MOXIE at 300 W and 6 g/h, compressor and heaters included", 0.300 / 0.006, "kWh/kg")

# ================================================================== IND-M4 extraction
head("IND-M4 Extraction chains on the Moon, Mars and small bodies")
L_SUB, L_FUS_ICE, C_ICE = 2.84e6, 3.34e5, 2.05e3
C_R, L_MELT = 1.05e3, 4.8e5     # regolith mean heat capacity above 300 K, heat of melting


def c_reg_cold(T):               # document 06, THP-M8, J/(kg K)
    return max(20.0, -3.6125 + 2.7431 * T + 2.3616e-3 * T**2 - 1.234e-5 * T**3 + 8.9093e-9 * T**4)


def polar_ice(w, T0=50.0, Ts=230.0, eta=0.6, r_w=0.9):
    """Heat, kWh per kg of water caught, to sublimate ice from soil with ice mass fraction w."""
    q_r = quad(c_reg_cold, T0, Ts)[0]
    q_i = quad(lambda T: 90.0 + 7.5 * T, T0, Ts)[0]     # cold ice, J/(kg K), linear fit
    return ((1 - w) / w * q_r + q_i + L_SUB) / eta / r_w / KWH


for w in (0.01, 0.027, 0.056, 0.085, 0.30):
    val(f"Polar ice, {100*w:.1f}% by mass: heat per kg water", polar_ice(w), "kWh/kg")
W_EL = e_o2(1.85) * M['O2'] / (2 * M['H2O'])
val("Electrolysis per kg water at 1.85 V", W_EL, "kWh/kg")
FO2 = M['O2'] / (2 * M['H2O'])
ETA_LIQ = {'O2': 0.25, 'CH4': 0.25, 'H2': 0.20}
A_SYS = 1.40    # allowance on electricity, not on heat, for pumps, controls and growth (fitted below, IND-V14)


def e_liq(g, T0, G=20.0):
    """kWh per kg. G is the rated output in kg/h; liquefiers below 20 kg/h are less efficient."""
    key = {'O2': 'O2', 'CH4': 'CH4', 'H2': 'H2 (para)'}[g]
    return wmin(key, T0) / (ETA_LIQ[g] * min(1.0, (G / 20.0) ** 0.33))


for g in ('O2', 'CH4', 'H2'):
    val(f"Liquefaction with real plant, {g}, 250 K rejection", e_liq(g, 250), "kWh/kg")


def polar_propellant(w, T0rej=250):
    """kWh per kg of usable propellant at 6:1; the leftover oxygen is kept but not counted."""
    # 1 kg water -> 0.888 O2 + 0.112 H2; at 6:1 hydrogen limits
    h = 1 - FO2
    prop = 7 * h
    e = polar_ice(w) + A_SYS * (W_EL + h * e_liq('H2', T0rej) + FO2 * e_liq('O2', T0rej))
    return e / prop, prop, e


for w in (0.01, 0.027, 0.056, 0.085):
    a, prop, e = polar_propellant(w)
    val(f"Polar H2/O2 propellant at 6:1, ice {100*w:.1f}%", a, "kWh/kg propellant")
val("Propellant per kg of water at 6:1", polar_propellant(0.056)[1], "kg/kg")
val("Dirt dug per kg of propellant at 5.6% ice and 90% recovery", 1 / 0.056 / 0.9 / polar_propellant(0.056)[1], "kg/kg")


def melt_split(y, x_feo=0.18, x_si=0.45):
    """Least energy, kWh per kg O2, to take y kg of oxygen per kg of soil: iron oxide first, then silica, then alumina."""
    a = min(y, x_feo * AT['O'] / M['FeO'])
    b = min(y - a, x_si * M['O2'] / M['SiO2'])
    return (a * rxn(H_split['FeO']) + b * rxn(H_split['SiO2']) + (y - a - b) * rxn(H_split['Al2O3'])) / y


def dry_oxygen(route, y, T=1300.0):
    """(heat, electricity) in kWh per kg O2 before liquefaction. y = kg O2 per kg of soil fed."""
    if route == 'H2':        # hydrogen reduction, no heat recovered from the tailings
        return C_R * (T - 250) / y / 0.8 / KWH, e_o2(1.85)
    if route == 'CH4':       # carbothermal, 1900 K
        heat = (C_R * (1900 - 250) + L_MELT) / y / 0.7 / KWH
        return heat + max(0.0, rxn(H_split['SiO2']) - rxn(H_split['H2O(l)'])) / 0.7, e_o2(1.85)
    melt = (C_R * (1900 - 250) + L_MELT) / y / KWH      # molten electrolysis, heated by its own current
    return 0.0, (melt + melt_split(y)) / 0.75


def dry_total(route, y, G, T=1300.0):
    q, e = dry_oxygen(route, y, T)
    return q + A_SYS * (e + e_liq('O2', 250, G))


G10 = 10e3 / (YEAR / 3600 * 0.7)         # kg/h for 10 t a year at 70% running
for r, ys in (('H2', (0.01, 0.02, 0.035)), ('CH4', (0.08, 0.12, 0.20)), ('MRE', (0.15, 0.25, 0.35))):
    for y in ys:
        val(f"Oxygen by {r}, yield {100*y:.1f}% of soil, 10 t/yr plant: total with liquefaction", dry_total(r, y, G10), "kWh/kg O2")
val("Least splitting energy of the melt at 15, 25, 35% yield", melt_split(.15), f"{melt_split(.25):.2f}, {melt_split(.35):.2f} kWh/kg")
val("Mean cell voltage that total implies for molten electrolysis at 25%", dry_oxygen('MRE', .25)[1] / KV, "V")
val("Most oxygen hydrogen can take, 5% FeO soil", 0.05 * M['O2'] / 2 / M['FeO'] * 100, "% of soil")
val("Most oxygen hydrogen can take, 18% FeO soil", 0.18 * M['O2'] / 2 / M['FeO'] * 100, "% of soil")

# --- Mars


def frost_co2(p):            # frost point, K, from 194.65 K at 1 atm and a heat of deposition of 590 kJ/kg
    return 1 / (1 / 194.65 - R * math.log(p / 101325) / (5.9e5 * M['CO2'] * 1e-3))


for p_ in (0.95 * 400, 0.95 * 610, 0.95 * 870):
    val(f"Frost point of CO2 at a partial pressure of {p_:.0f} Pa", frost_co2(p_), "K")
val("Pressure of CO2 left over a 140 K plate", 101325 * math.exp(-5.9e5 * M['CO2'] * 1e-3 / R * (1 / 140 - 1 / 194.65)), "Pa")


def co2_intake(T_rej=250.0, T_c=140.0, f_c=0.15):
    """Freeze CO2 out of the air: cool from 210 K, then deposit. Cooler as in document 06, THP-M7."""
    q = 0.75e3 * (210 - T_c) + 5.9e5
    return q / f_c * (T_rej / T_c - 1) / KWH


val("Collecting Martian CO2 by freezing at 140 K", co2_intake(), "kWh/kg CO2")
val("Collecting it with a compressor instead, 7 mbar to 1 bar, 50% of isothermal",
    R * 250 / (M['CO2'] * 1e-3) * math.log(1e5 / 700) / 0.5 / KWH, "kWh/kg CO2")


def mars_o2(V=1.35, util=0.5, heat=1.0, G=20.0):
    co2 = 2 * M['CO2'] / M['O2'] / util
    return A_SYS * (co2 * co2_intake() + e_o2(V) + heat + e_liq('O2', 250, G)), co2


e1, co2need = mars_o2()
val("Liquid oxygen from Martian air, plant scale (1.35 V, half the CO2 used)", e1, "kWh/kg O2")
val("CO2 handled per kg O2", co2need, "kg/kg")


SULFATE, TYPICAL = (0.086, 423.0), (0.013, 573.0)     # water yield and baking temperature, read in [14]


def mars_water(src):
    if src == 'ice':          # melt in place from 210 K
        return (C_ICE * 63 + L_FUS_ICE + 4186 * 10) / 0.5 / KWH
    w, T = src
    return ((C_R * 0.85 * (T - 210)) / w + 2.9e6) / 0.6 / KWH


for n_, s_ in (('ice', 'ice'), ('sulfate soil, 8.6% at 423 K', SULFATE), ('clay soil, 2.7% at 573 K', (0.027, 573.0)), ('typical soil, 1.3% at 573 K', TYPICAL)):
    val("Mars water from " + n_, mars_water(s_), "kWh/kg water")


def mars_plant(m_prop, of, days, src='ice', duty=0.9):
    """Methane-oxygen plant. Returns dict of masses (kg), energies (kWh) and mean electric power (kW)."""
    ch4 = m_prop / (1 + of)
    o2 = m_prop - ch4
    co2 = ch4 * M['CO2'] / M['CH4']
    h2o = ch4 * 2 * M['H2O'] / M['CH4']
    split = 2 * h2o                       # half of it comes back from the Sabatier reactor
    o2_made = ch4 * 2 * M['O2'] / M['CH4']
    hrs = days * 24 * duty
    e = {'water': h2o * mars_water(src), 'electrolysis': split * W_EL, 'CO2': co2 * co2_intake(),
         'liquefy O2': o2 * e_liq('O2', 250, o2 / hrs), 'liquefy CH4': ch4 * e_liq('CH4', 250, ch4 / hrs)}
    e['allowance 40%'] = (A_SYS - 1) * (sum(e.values()) - e['water'])       # on electricity, not on heat
    tot = sum(e.values())
    return dict(ch4=ch4, o2=o2, co2=co2, h2o=h2o, o2_made=o2_made, e=e, tot=tot,
                kW=tot / (days * 24 * duty), per=tot / m_prop)


for nm, a in (('Ascent vehicle, 30 t, O/F 3.3', (30e3, 3.3, 480)), ('Large return ship, 1,200 t, O/F 3.6', (1.2e6, 3.6, 500))):
    p = mars_plant(*a)
    val(nm + ": methane", p['ch4'] / 1e3, "t")
    val("      oxygen needed / made", p['o2'] / 1e3, f"t, made {p['o2_made']/1e3:.1f} t")
    val("      water dug / CO2 taken", p['h2o'] / 1e3, f"t, CO2 {p['co2']/1e3:.1f} t")
    for k, v in p['e'].items():
        print(f"          {k:16s} {v/a[0]:7.3f} kWh/kg propellant")
    val("      energy per kg of propellant", p['per'], "kWh/kg")
    val("      total energy", p['tot'] / 1e6, "GWh")
    val("      mean electric power, plant running 90% of the time", p['kW'], "kW")
ideal = mars_plant(1.0, 4.0, 1)
val("Share of ideal: enthalpy to make 1 kg of 4:1 methane-oxygen", 0.2004 * 890.6 / M['CH4'] / 3.6, "kWh/kg")
val("Heating value stored in 1 kg of propellant at 3.6 (802.3 kJ/mol CH4 burnt with all O2)",
    (3.6 / 4.6) / (4 * AT['O'] * 1e-3) * 802.3 / 3600, "kWh/kg")
val("Electricity put in over energy released, 3.6:1", mars_plant(1.2e6, 3.6, 500)['per'] / 2.72537)
val("Large ship with 8.6% sulfate soil in place of ice: mean power", mars_plant(1.2e6, 3.6, 500, SULFATE)['kW'], "kW")

# --- the published ascent-vehicle plant: 6,978 kg CH4 and 22,728 kg O2 in 480 days of 24 h
# The study sizes three modules at 40% each, so its power covers 1.2 times the need, and it adds 20% for growth [14].
MAV = (6978.0 + 22728.0, 22728.0 / 6978.0, 480)
H480, CAP = 480 * 24, 1.2
pm = mars_plant(*MAV, src=TYPICAL, duty=1.0)
case('IND-V14', 'Ascent plant: water needed', pm['h2o'], 15701, 0.01, 'kg', 'read')
case('IND-V14', '      oxygen made with that methane', pm['o2_made'], 27912, 0.01, 'kg', 'read')
case('IND-V14', '      CO2 taken in', pm['co2'] / H480, 1.67, 0.01, 'kg/h', 'read')
case('IND-V14', '      soil dug at 2% water', pm['h2o'] / 0.02 / 1e3, 785.05, 0.01, 't', 'read')


def study(src):
    """Power by part, kW, for the study's plant at 1.2 times the need, with our allowance on electricity."""
    G = {'O2': 22728 * CAP / H480, 'CH4': 6978 * CAP / H480}
    p = {'soil heat': pm['h2o'] * mars_water(src), 'electrolysis': A_SYS * 2 * pm['h2o'] * W_EL, 'CO2': A_SYS * pm['co2'] * co2_intake(),
         'O2 liq': A_SYS * 22728 * e_liq('O2', 250, G['O2']), 'CH4 liq': A_SYS * 6978 * e_liq('CH4', 250, G['CH4'])}
    return {k: v * CAP / H480 for k, v in p.items()}


typ, ric = study(TYPICAL), study(SULFATE)
oxy = mars_o2(G=22728 * CAP / H480)[0] * 22728 * CAP / H480
case('IND-V14', '      soil heat, typical soil', typ['soil heat'], 18, 0.10, 'kW', 'read')
case('IND-V14', '      soil heat, water-rich soil', ric['soil heat'], 4, 0.10, 'kW', 'read')
case('IND-V14', '      electrolysis of water (bar in chart)', typ['electrolysis'], 23.5, 0.10, 'kW', 'FIT')
case('IND-V14', '      CO2 freezer and Sabatier (bar in chart)', typ['CO2'], 3.3, 0.10, 'kW', 'read')
case('IND-V14', '      liquefying oxygen (bar in chart)', typ['O2 liq'], 3.1, 0.10, 'kW', 'FIT')
case('IND-V14', '      liquefying methane (bar in chart)', typ['CH4 liq'], 3.2, 0.10, 'kW', 'FIT')
case('IND-V14', '      total, water-rich soil', sum(ric.values()), 38, 0.10, 'kW', 'FIT')
case('IND-V14', '      total, typical soil', sum(typ.values()), 52, 0.10, 'kW', 'FIT')
case('IND-V14', '      total, oxygen only from the air', oxy, 34, 0.10, 'kW', 'FIT')

# --- published lunar plants
case('IND-V17', 'Hydrogen reduction, 10% ilmenite enriched 6x, 47% converted, 1,173 K', dry_total('H2', 0.10 * 6 * 0.47 * INTREC['ilmenite reduction, net']['O2'] / Q, 100e3 / (YEAR / 3600 * 0.7), 1173.0), 24.3, 0.24, 'kWh/kg', 'FIT')
case('IND-V18', 'Molten electrolysis, 10 t/yr at 70% running: 2015 paper', dry_total('MRE', 0.25, G10) * G10, 32.7, 0.10, 'kW', 'FIT')
case('IND-V18', '      same plant in the thesis of the same year', dry_total('MRE', 0.25, G10) * G10, 56.5, 0.10, 'kW', 'read')
G_CR = 10e3 / (YEAR / 3600)              # the study runs all year; its power, 55.7 kW, includes a 30% margin [17]
case('IND-V22', 'Carbothermal plant of 10 t/yr running all year, 12% yield', dry_total('CH4', 0.12, G_CR) * G_CR, 55.7, 0.10, 'kW', 'read')
case('IND-V19', 'Polar plant, 2,178 t of oxygen a year with its hydrogen, per kg of oxygen', polar_propellant(0.056)[2] / FO2, 11.3, 0.10, 'kWh/kg', 'read')

# --- equipment mass: kg of installed plant per kg/h of output at 1 kg/h, scaling as capacity**0.85
EQ = {'digging and hauling, soil': 4.3, 'baking soil, water': 415, 'melting ice, water': 60, 'water electrolysis, water': 85,
      'CO2 intake, CO2': 60, 'Sabatier, CH4': 450, 'air electrolysis, O2': 170, 'liquefy O2': 22, 'liquefy CH4': 59,
      'liquefy H2': 550, 'hydrogen reduction, O2': 600, 'carbothermal, O2': 500, 'molten electrolysis, O2': 230,
      'metal refining and casting, metal': 700}


def power_mass(kw):
    """t. Straight line through document 06's worked plants: 1.3 t at 28 kW, 13.4 t at 1,020 kW."""
    return 1.3 + (13.4 - 1.3) / (1020 - 28) * (kw - 28)


def plant_mass(parts):
    return sum(EQ[k] * o**0.85 for k, o in parts.items())


def mars_equipment(p, days, duty=0.9, grade=None):
    """grade None: ice melted in place. Otherwise soil of that water content is dug and baked."""
    h_ = days * 24 * duty
    src = {'melting ice, water': p['h2o'] / h_} if grade is None else {
        'digging and hauling, soil': p['h2o'] / grade / h_, 'baking soil, water': p['h2o'] / h_}
    return plant_mass({**src, 'water electrolysis, water': 2 * p['h2o'] / h_, 'CO2 intake, CO2': p['co2'] / h_,
                       'Sabatier, CH4': p['ch4'] / h_, 'liquefy O2': p['o2'] / h_, 'liquefy CH4': p['ch4'] / h_})


case('IND-V14', 'Ascent plant mass, soil with 1.3% water', mars_equipment(pm, 480, 1.0 / CAP, 0.013) / 1e3, 1.7, 0.05, 't', 'FIT')
o_ = 22728 * CAP / H480
case('IND-V14', '      oxygen only', plant_mass({'air electrolysis, O2': o_, 'CO2 intake, CO2': o_ * co2need, 'liquefy O2': o_}) / 1e3, 0.93, 0.05, 't', 'FIT')
for nm, a in (('Ascent vehicle plant, 30 t in 480 days', (30e3, 3.3, 480)), ('Large ship plant, 1,200 t in 500 days', (1.2e6, 3.6, 500))):
    val(nm + ": equipment without power", mars_equipment(mars_plant(*a), a[2]) / 1e3, "t")
    val("      power plant, line through the two plants of THP-M16", power_mass(mars_plant(*a)['kW']), "t")
for r, k, y in (('H2', 'hydrogen reduction, O2', 0.02), ('CH4', 'carbothermal, O2', 0.12), ('MRE', 'molten electrolysis, O2', 0.25)):
    o = G10                                   # 10 t a year, running 70% of the time
    m_ = plant_mass({k: o, 'digging and hauling, soil': o / y, 'liquefy O2': o})
    e = dry_total(r, y, G10)
    val(f"Lunar oxygen, 10 t/yr by {r}: equipment without power", m_ / 1e3, "t")
    val("      soil fed", 10 / y, "t/yr")
    val("      power while running", e * o, "kW")
case('IND-V18', 'Molten electrolysis plant of 10 t/yr: mass less power and storage, with 38% margin',
     plant_mass({'molten electrolysis, O2': G10, 'digging and hauling, soil': G10 / 0.25}) / 1e3, 0.27 * 1.38, 0.10, 't', 'FIT')
val("Sintering a landing pad 30 m in radius and 0.1 m thick at 2,300 kg/m3", math.pi * 900 * 0.1 * 2300 / 1e3, "t")
val("      electricity", math.pi * 900 * 0.1 * 2300 * C_R * 1100 / 0.5 / KWH / 1e3, "MWh")

# --- asteroids and Titan
def bake(w, T=900.0, T0=200.0, eta=0.6):
    return (1.0e3 * (T - T0) / w + 3.5e6) / eta / KWH


for nm, w in (('CM-like, 8%', 0.08), ('CI-like, 15%', 0.15)):
    val(f"Asteroid water by baking, {nm}", bake(w), "kWh/kg water")
val("Titan ice, 94 K to 293 K water, 80% of heat used", (1.55e3 * 179 + L_FUS_ICE + 4186 * 20) / 0.8 / KWH, "kWh/kg")


def psat_o2(T):  # Clausius-Clapeyron from 90.19 K
    return 101325 * math.exp(-213.1e3 * M['O2'] * 1e-3 / R * (1 / T - 1 / 90.19))


val("Oxygen vapor pressure at 94 K (Titan's air is 147 kPa)", psat_o2(94) / 1e3, "kPa")

# --- metals
head("IND-M6 Metals, glass and closure")
for m, ox, n_o, n_m in (('Fe', 'FeO', 1, 1), ('Si', 'SiO2', 2, 1), ('Al', 'Al2O3', 3, 2), ('Ti', 'TiO2', 2, 1), ('Mg', 'MgO', 1, 1)):
    r_o2 = n_o * AT['O'] / (n_m * AT[m])
    val(f"{m} from {ox}: least energy / with 45% efficiency / oxygen by-product",
        rxn(H_split[ox]) * r_o2, f"kWh/kg; {rxn(H_split[ox])*r_o2/0.45:.1f} kWh/kg; {r_o2:.2f} kg O2/kg")
val("Cast or fused regolith at 1900 K, 60% efficient", (C_R * 1650 + L_MELT) / 0.6 / KWH, "kWh/kg")
val("Sintered regolith at 1350 K, 50% efficient", C_R * 1100 / 0.5 / KWH, "kWh/kg")

BOM = {  # share of equipment mass, and the tier at which it can be made locally (Tuned)
    'plates, beams, housings': (0.44, 2), 'tanks and pipes': (0.14, 3), 'motors and wiring': (0.12, 3),
    'glass, ceramic, insulation': (0.08, 2), 'solar cells and mirrors': (0.05, 3),
    'polymers, seals, lubricants': (0.06, 4), 'bearings, gears, precision parts': (0.05, 4),
    'catalysts, electrodes, membranes': (0.03, 5), 'electronics and sensors': (0.03, 5)}
val("Parts list adds to", sum(v[0] for v in BOM.values()))


def closure(tier):
    return sum(s * (0.95 if t <= tier else 0.0) for s, t in BOM.values())


for t in (1, 2, 3, 4, 5):
    val(f"Closure ratio at tier {t}", closure(t))


def grow(M0, u, L, C, I, T, n=200000):
    """Euler reference for dM/dt = min(uM, I/(1-C)) - M/L, t and t/yr."""
    m, dt = M0, T / n
    for _ in range(n):
        m += dt * (min(u * m, I / (1 - C)) - m / L)
    return m


def grow_exact(M0, u, L, C, I, T):
    g, cap = u - 1 / L, I / (1 - C)
    m_s = cap / u
    if M0 >= m_s:
        t_s = 0.0
        m1 = M0
    elif g <= 0:
        return M0 * math.exp(g * T), math.inf
    else:
        t_s = math.log(m_s / M0) / g
        m1 = m_s
    if T <= t_s:
        return M0 * math.exp(g * T), t_s
    return cap * L + (m1 - cap * L) * math.exp(-(T - t_s) / L), t_s


gx, ts = grow_exact(100, 0.5, 10, closure(4), 10, 20)
val("Closure used in the growth example", closure(4))
val("Growth from 100 t with 10 t/yr of imports: switch to import-limited at", ts, "yr")
val("      mass after 20 years", gx, "t")
val("      ceiling L*I/(1-C)", 10 * 10 / (1 - closure(4)), "t")
for t in (2, 3, 4, 5):
    val(f"      ceiling with 10 t/yr at tier {t}", 10 * 10 / (1 - closure(t)), "t")
case('IND-V4', 'Industrial growth, closed form against small steps', gx, grow(100, 0.5, 10, closure(4), 10, 20), 1e-6, 't')

# ================================================================== IND-M2 ledger engine
head("IND-M2 Rates, events and the stock ledger")
EPS_MG = 1000        # a stock is flagged at 1 g from a limit, or at what the shortest step can move if that is more
RELEASE = 0.005      # and stays flagged until it is 0.5% of capacity away, or twice the flag distance if that is more
DT_MIN = 60.0        # events closer together than this are merged, s
MAX_PIVOTS = 200


class Proc:
    """One recipe. coef: integer mg per 1e6 mg of feed. cap: kg of feed per s. power: J per kg of feed.
    weight: worth of running at full capacity."""

    def __init__(self, name, coef, cap, power=0.0, weight=1e-3):
        self.name, self.coef, self.cap, self.power, self.weight = name, coef, cap, power, weight
        pos = [k for k in coef if coef[k] > 0]
        self.close = max(pos, key=lambda k: coef[k]) if pos else None


def simplex(c, A, b):
    """Maximize c.x with A x <= b, x >= 0, b >= 0. Dense tableau, Bland's rule, at most MAX_PIVOTS pivots.
    The starting point x = 0 is feasible and every pivot keeps it feasible."""
    m, n = len(A), len(c)
    T = [list(A[i]) + [1.0 if j == i else 0.0 for j in range(m)] + [b[i]] for i in range(m)]
    z = [-v for v in c] + [0.0] * (m + 1)
    basis = [n + i for i in range(m)]
    piv = 0
    while piv < MAX_PIVOTS:
        col = next((j for j in range(n + m) if z[j] < -1e-10), None)
        if col is None:
            break
        row, best = None, None
        for i in range(m):
            if T[i][col] > 1e-9:
                q = T[i][-1] / T[i][col]
                if row is None or q < best - 1e-15 or (abs(q - best) <= 1e-15 and basis[i] < basis[row]):
                    row, best = i, q
        if row is None:
            break
        pv = T[row][col]
        T[row] = [v / pv for v in T[row]]
        for i in range(m):
            f = T[i][col]
            if i != row and f != 0.0:
                T[i] = [u - f * w for u, w in zip(T[i], T[row])]
                T[i][-1] = max(T[i][-1], 0.0)
        f = z[col]
        z = [u - f * w for u, w in zip(z, T[row])]
        basis[row] = col
        piv += 1
    x = [0.0] * n
    for i, j in enumerate(basis):
        if j < n:
            x[j] = T[i][-1]
    return x, piv


def dispatch(procs, floor, ceil, supply):
    """Rates in kg of feed per s, and the number of pivots."""
    n = len(procs)
    A, b = [], []
    for i in range(n):                                   # x_i <= 1
        A.append([1.0 if j == i else 0.0 for j in range(n)])
        b.append(1.0)
    for ks, sg in ((sorted(floor), -1.0), (sorted(ceil), 1.0)):
        for k in ks:
            row = [sg * p.coef.get(k, 0) / Q * p.cap for p in procs]
            sc = max(abs(v) for v in row)
            if sc > 0:
                A.append([v / sc for v in row])
                b.append(0.0)
    row = [p.power * p.cap for p in procs]
    sc = max(row)
    if sc > 0:
        A.append([v / sc for v in row])
        b.append(supply / sc)
    x, piv = simplex([p.weight for p in procs], A, b)
    return [min(1.0, max(0.0, x[i])) * procs[i].cap for i in range(n)], piv


class Ledger:
    def __init__(self, stock, cap, procs, shortest=DT_MIN):
        self.S = {k: int(round(v * 1e6)) for k, v in stock.items()}      # mg
        self.C = {k: int(round(v * 1e6)) for k, v in cap.items()}
        self.P, self.carry, self.t, self.events = procs, [0.0] * len(procs), 0.0, 0
        self.rem = [{k: 0 for k in p.coef} for p in procs]               # millionths of a mg owed, per process and commodity
        self.cache, self.lost, self.trims, self.maxpiv = {}, 0, 0, 0
        self.fl, self.ce = set(), set()
        self.lo, self.hi = {}, {}            # flag distances, mg: all users, or all makers, at capacity for the shortest step
        for k in self.S:
            use = sum(max(0, -p.coef.get(k, 0)) * p.cap for p in procs)
            make = sum(max(0, p.coef.get(k, 0)) * p.cap for p in procs)
            self.lo[k] = max(EPS_MG, int(use * shortest))
            self.hi[k] = max(EPS_MG, int(make * shortest))

    def release(self, k, near):
        return max(2 * near, int(RELEASE * self.C[k]))

    def flags(self):
        for k in self.S:
            if self.S[k] <= self.lo[k]:
                self.fl.add(k)
            elif self.S[k] > self.release(k, self.lo[k]):
                self.fl.discard(k)
            if self.S[k] >= self.C[k] - self.hi[k]:
                self.ce.add(k)
            elif self.S[k] < self.C[k] - self.release(k, self.hi[k]):
                self.ce.discard(k)

    def rates(self, supply):
        self.flags()
        key = (frozenset(self.fl), frozenset(self.ce), supply)
        if key not in self.cache:
            r, piv = dispatch(self.P, self.fl, self.ce, supply)
            self.cache[key] = r
            self.maxpiv = max(self.maxpiv, piv)
        return self.cache[key]

    def deltas(self, n):
        """Whole milligrams per commodity, and what is left over. The remainder waits for the next interval, so the
        sum over any number of intervals is the same as one interval that spans them all."""
        d, rem = {k: 0 for k in self.S}, [dict(r) for r in self.rem]
        for i, p in enumerate(self.P):
            q = {}
            for k, c in p.coef.items():
                if k != p.close:
                    q[k], rem[i][k] = divmod(self.rem[i][k] + n[i] * abs(c), Q)
            short = sum(v if p.coef[k] > 0 else -v for k, v in q.items())
            for k in sorted(q):                          # never take back a product that may have been shipped:
                if short > 0 and p.coef[k] > 0:          # a smaller one waits instead
                    back = min(short, q[k])
                    q[k] -= back
                    rem[i][k] += back * Q
                    short -= back
            for k, v in q.items():
                d[k] += v if p.coef[k] > 0 else -v
            if p.close:
                d[p.close] -= short                      # the largest product takes the rounding
        return d, rem

    def advance(self, dt, r):
        """Apply rates for dt to all processes at once. Total mass is conserved to the milligram."""
        n = []
        for i in range(len(self.P)):
            x = r[i] * dt * 1e6 + self.carry[i]
            n.append(int(math.floor(x)))
            self.carry[i] = x - n[i]
        order = sorted(range(len(self.P)), key=lambda i: (self.P[i].weight, i))
        for rnd in range(33):
            d, rem = self.deltas(n)
            bad = [k for k in sorted(self.S) if self.S[k] + d[k] < 0 or self.S[k] + d[k] > self.C[k]]
            if not bad:
                break
            self.trims += 1
            if rnd >= 31:                                # last resort: nothing runs in this step
                n = [0] * len(n)
                self.lost += 1
                continue
            k = bad[0]
            low = self.S[k] + d[k] < 0
            gap = -(self.S[k] + d[k]) if low else self.S[k] + d[k] - self.C[k]
            for i in order:                              # least valuable gives way first
                c = self.P[i].coef.get(k, 0)
                if (c < 0) == low and c != 0 and n[i] > 0:
                    cut = min(n[i], gap * Q // abs(c) + 2)
                    n[i] -= cut
                    gap -= cut * abs(c) // Q
                    if gap <= 0:
                        break
        for k in self.S:
            self.S[k] += d[k]
        self.rem = rem
        self.t += dt

    def run(self, t_end, power, breaks):
        """Event-driven. power(t) is constant between the times in breaks."""
        bi = 0
        while self.t < t_end - 1e-6:
            while bi < len(breaks) and breaks[bi] <= self.t + 1e-6:
                bi += 1
            t_next = min(t_end, breaks[bi] if bi < len(breaks) else t_end)
            r = self.rates(power(self.t + 1.0))        # the supply just after the event
            dt = t_next - self.t
            for k in sorted(self.S):
                s_ = sum(r[i] * p.coef.get(k, 0) for i, p in enumerate(self.P))     # mg/s
                if s_ < -1e-3 and k not in self.fl:
                    dt = min(dt, (self.S[k] - self.lo[k] + 2) / -s_)
                elif s_ > 1e-3 and k not in self.ce:
                    dt = min(dt, (self.C[k] - self.hi[k] + 2 - self.S[k]) / s_)
                if s_ > 1e-3 and k in self.fl:                     # a flag being lifted is an event too
                    dt = min(dt, (self.release(k, self.lo[k]) + 2 - self.S[k]) / s_)
                elif s_ < -1e-3 and k in self.ce:
                    dt = min(dt, (self.S[k] - self.C[k] + self.release(k, self.hi[k]) + 2) / -s_)
            self.advance(min(max(dt, DT_MIN), t_next - self.t), r)
            self.events += 1


def polar_plant(shortest=DT_MIN):
    w = 0.056
    w9 = int(w * 0.9 * Q)
    ice = {'ore': -Q, 'water': w9, 'tailings': Q - w9}
    c_o = int(0.895 / 1.075 * Q)
    P = [Proc('crew', {'O2': -c_o, 'water': -(Q - c_o), 'waste': Q}, 12 * 1.075 / DAY, 0, 1e3),
         Proc('dig and bake', ice, 0.25, polar_ice(w) * KWH * w * 0.9),
         Proc('electrolysis', INTREC_W, 0.010, A_SYS * W_EL * KWH),
         Proc('liquefy O2', {'O2': -Q, 'LOX': Q}, 0.010, A_SYS * e_liq('O2', 250) * KWH, 1e-2),
         Proc('liquefy H2', {'H2': -Q, 'LH2': Q}, 0.0012, A_SYS * e_liq('H2', 250, 0.0012 * 3600) * KWH, 1e-2),
         Proc('ship out', {'LOX': -857143, 'LH2': -142857, 'sold': Q}, 0.004, 0, 1.0)]
    stock = {'ore': 1e8, 'water': 5e3, 'tailings': 0, 'H2': 20, 'O2': 500, 'LOX': 0, 'LH2': 0, 'waste': 0, 'sold': 0}
    cap = {'ore': 1e9, 'water': 2e4, 'tailings': 1e9, 'H2': 50, 'O2': 2e3, 'LOX': 6e4, 'LH2': 1e4, 'waste': 1e6, 'sold': 1e9}
    return Ledger(stock, cap, P, shortest)


INTREC_W = {'water': -Q, 'H2': INTREC['water electrolysis']['H2'], 'O2': INTREC['water electrolysis']['O2']}
T_LUN = 29.530589 * DAY


def power_ridge(t):
    return 300e3 if (t % T_LUN) < 0.8 * T_LUN else 15e3


yrs = 2
brk = sorted([n * T_LUN for n in range(1, 30)] + [(n + 0.8) * T_LUN for n in range(30)])
L1 = polar_plant()
m0 = sum(L1.S.values())
L1.run(yrs * YEAR, power_ridge, brk)
val("Events in two years of a polar propellant plant", L1.events)
val("Most pivots in one dispatch", L1.maxpiv)
val("Trim rounds used / last resorts", L1.trims, f"/ {L1.lost}")
val("Propellant shipped", L1.S['sold'] / 1e9, "t")
val("Soil dug", (1e14 - L1.S['ore']) / 1e9, "t")
h = 900.0
L2 = polar_plant(h)
for n in range(int(round(yrs * YEAR / h))):
    L2.advance(h, L2.rates(power_ridge(L2.t + 1.0)))
case('IND-V5', 'Two-year plant, events against 15-minute steps: shipped', L1.S['sold'] / 1e9, L2.S['sold'] / 1e9, 0.01, 't')
case('IND-V5', '      soil dug', (1e14 - L1.S['ore']) / 1e9, (1e14 - L2.S['ore']) / 1e9, 0.01, 't')
case('IND-V5', '      oxygen and water the crew got, share of need, events', L1.S['waste'] / 1e6 / (12 * 1.075 * L1.t / DAY), 1, 1e-6, '')
val("      same share in the 15-minute steps", L2.S['waste'] / 1e6 / (12 * 1.075 * L2.t / DAY))
case('IND-V5', '      total mass change, events', sum(L1.S.values()) - m0, 0, 0, 'mg', mode='abs')
case('IND-V5', '      total mass change, steps', sum(L2.S.values()) - m0, 0, 0, 'mg', mode='abs')



def dispatch_list(procs, floor, ceil, supply, passes=32):
    """The rejected method: go down a fixed list and hand out what each resource has left, repeated to settle."""
    n, r = len(procs), [p.cap for p in procs]
    for it in range(passes):
        lim = [[1.0] * n]
        left = supply
        for i, p in enumerate(procs):
            g = min(r[i] * p.power, left)
            left -= g
            lim[0][i] = g / (p.cap * p.power) if p.power > 0 else 1.0
        for ks, sg in ((sorted(floor), 1), (sorted(ceil), -1)):
            for k in ks:
                left = sum(max(0, sg * p.coef.get(k, 0)) * r[i] for i, p in enumerate(procs)) / Q
                row = [1.0] * n
                for i, p in enumerate(procs):
                    c = max(0, -sg * p.coef.get(k, 0)) / Q
                    if c > 0:
                        g = min(r[i] * c, left)
                        left -= g
                        row[i] = g / (p.cap * c)
                lim.append(row)
        r = [procs[i].cap * min(row[i] for row in lim) for i in range(n)]
    return r


for label, order in (('ore first', (0, 1, 2, 3, 4, 5)), ('product first', (0, 5, 4, 3, 2, 1))):
    L3, cache3 = polar_plant(h), {}
    L3.P, L3.rem = [L3.P[i] for i in order], [L3.rem[i] for i in order]
    for n in range(int(round(yrs * YEAR / h))):
        L3.flags()
        key3 = (frozenset(L3.fl), frozenset(L3.ce), power_ridge(L3.t + 1.0))
        if key3 not in cache3:
            cache3[key3] = dispatch_list(L3.P, L3.fl, L3.ce, key3[2])
        L3.advance(h, cache3[key3])
    val(f"Same plant run by a fixed priority list, {label}: shipped", L3.S['sold'] / 1e9, f"t ({100*L3.S['sold']/L2.S['sold']:.0f}% of the optimizer)")

# the same work cut into one interval, 1,000 or 60,000: 1 mg of feed a minute, half to each product, and a recipe with three products
for nm, co in (('half and half', {'feed': -Q, 'a': Q // 2, 'b': Q // 2}), ('three products', {'feed': -Q, 'a': 333333, 'b': 71, 'c': Q - 333404})):
    got = []
    for cuts in (1, 1000, 60000):
        L4 = Ledger({**{k: 0 for k in co}, 'feed': 1.0}, {k: 10.0 for k in co}, [Proc(nm, co, 1.0)])
        for _ in range(cuts):
            L4.advance(60000.0 / cuts, [1e-6 / 60])
        got.append(dict(L4.S))
    case('IND-V26', f'One interval against 1,000 and 60,000, {nm}: largest difference', max(abs(got[0][k] - g[k]) for g in got for k in co), 0, 1, 'mg', mode='abs')
    print("     ", got)

# 1 mg of feed per interval, and a customer who takes all of the largest product at once
co = {'feed': -Q, 'large': Q // 2, 'a': Q // 4, 'b': Q // 4}
L5, took, owed = Ledger({**{k: 0 for k in co}, 'feed': 1.0}, {k: 10.0 for k in co}, [Proc('shipped at once', co, 1.0)]), 0, 0
for _ in range(4000):
    L5.advance(60.0, [1e-6 / 60 * (1 + 1e-12)])
    took += L5.S['large']
    L5.S['large'] = 0
    owed = max(owed, *L5.rem[0].values())
case('IND-V26', 'Largest product shipped after each of 4,000 intervals: smaller products made', L5.S['a'] + L5.S['b'], 2000, 2, 'mg', mode='abs')
val("      largest product shipped, mg; feed used, mg; most ever owed, mg; intervals that didn't run", took, f"; {1_000_000 - L5.S['feed']}; {owed / Q:.2f}; {L5.lost}")

# the same for 300 random recipes with two feeds and two to six products, 1 to 5 mg of feed per interval
rr, owed, split, idle = np.random.default_rng(26), 0, 0, 0
for _ in range(300):
    w = rr.random(int(rr.integers(2, 7)))**2 + 1e-6
    c = [int(Q * v / w.sum()) for v in w]
    c[0] += Q - sum(c)
    f1 = int(rr.integers(1, Q))
    co, per, ends = {'f1': -f1, 'f2': f1 - Q, **{f'p{i}': v for i, v in enumerate(c)}}, int(rr.integers(1, 6)), []
    for cuts in (3000, 1):
        L5, took = Ledger({k: float(k[0] == 'f') for k in co}, {k: 10.0 for k in co}, [Proc('random', co, 1.0)]), 0
        big = L5.P[0].close
        for _ in range(cuts):
            L5.advance(1.0, [1e-6 * per * 3000 / cuts * (1 + 1e-12)])
            took += L5.S[big]
            L5.S[big] = 0
            owed = max(owed, *L5.rem[0].values())
        ends.append({**L5.S, big: took})
        idle += L5.lost
    split = max(split, max(abs(ends[0][k] - ends[1][k]) for k in co))
val("      300 random recipes: most ever owed, mg; 3,000 intervals against one, mg; intervals that didn't run", owed / Q, f"; {split}; {idle}")

# random networks: compare the dispatch with an independent solver, then run them through time
rng = np.random.default_rng(11)


def random_net():
    ks = [f"k{j}" for j in range(8)]
    ps = []
    for i in range(12):
        a, b, c_ = rng.permutation(8)[:3]
        f = int(rng.integers(1, Q))
        ps.append(Proc(f"p{i}", {ks[a]: -Q, ks[b]: f, ks[c_]: Q - f}, float(rng.uniform(0.1, 10)) / 1e3,
                       float(rng.uniform(0, 5e3)), float(rng.uniform(0.01, 1))))
    return ks, ps


worst, mp = 0.0, 0
for trial in range(200):
    ks, ps = random_net()
    r, piv = dispatch(ps, set(ks[:4]), set(ks[6:]), 40.0)
    mp = max(mp, piv)
    A = [[-p.coef.get(k, 0) / Q * p.cap for p in ps] for k in ks[:4]] + [[p.coef.get(k, 0) / Q * p.cap for p in ps] for k in ks[6:]]
    A.append([p.power * p.cap for p in ps])
    s_ = linprog([-p.weight for p in ps], A_ub=A, b_ub=[0] * 6 + [40.0], bounds=[(0, 1)] * 12, method='highs')
    worst = max(worst, abs(-s_.fun - sum(p.weight * x / p.cap for p, x in zip(ps, r))))
val("Random networks of 12 processes: most pivots", mp)
case('IND-V6', 'Dispatch against an independent solver, 200 networks: worst gap', worst, 0, 1e-7, '', mode='abs')
bad_mass, out, lastr, ev = 0, 0, 0, 0
for trial in range(40):
    ks, ps = random_net()
    Lr = Ledger({k: float(rng.uniform(0, 100)) for k in ks}, {k: 200.0 for k in ks}, ps)
    m_ = sum(Lr.S.values())
    Lr.run(30 * DAY, lambda t: 40.0, [])
    bad_mass = max(bad_mass, abs(sum(Lr.S.values()) - m_))
    out = max(out, -min(Lr.S.values()), max(Lr.S[k] - Lr.C[k] for k in ks))
    lastr += Lr.lost
    ev = max(ev, Lr.events)
case('IND-V6', 'Random networks, 40 runs of 30 days: mass change', bad_mass, 0, 0, 'mg', mode='abs')
case('IND-V6', '      worst stock below empty or above full', max(out, 0), 0, 0, 'mg', mode='abs')
val("      most events in one run", ev)
val("      last-resort steps used", lastr)

# lunar plants with random sizes, stocks and power: the crew must always be served in full
short, trims = 1.0, 0
for trial in range(20):
    L4 = polar_plant()
    for p in L4.P[1:]:
        p.cap *= float(rng.uniform(0.5, 2))
    L4 = Ledger({k: v / 1e6 * float(rng.uniform(0.1, 1)) for k, v in L4.S.items()}, {k: v / 1e6 for k, v in L4.C.items()}, L4.P)
    day_, night_ = float(rng.uniform(80e3, 500e3)), float(rng.uniform(12e3, 40e3))
    L4.run(YEAR / 2, lambda t: day_ if (t % T_LUN) < 0.8 * T_LUN else night_, brk)
    short = min(short, L4.S['waste'] / 1e6 / (12 * 1.075 * L4.t / DAY))
    trims += L4.trims
case('IND-V6', '20 random lunar plants, half a year: least share of crew need met', short, 1, 1e-6, '')
val("      trim rounds used in all of them", trims)

# ================================================================== IND-M12 reduce and expand
head("IND-M12 A detailed base becomes a ledger and comes back")


FOOD = 0.680 / 0.895                  # kg of dry food oxidized per kg of oxygen, CRW-M1


def met(P, q=1.085 / 0.895 * 31.998 / 44.009):         # CO2 over O2 of the reference day in CRW-M1
    n = P / ((16490 + 4630 * q) * 22.414)
    return n * M['O2'] * 1e-3, q * n * M['CO2'] * 1e-3       # kg/s


SCHED = [(8, 88), (0.5, 968), (1, 347), (14.5, 139)]          # document 07 day


class Base:
    """Twelve people, four compartments, tanks. A stand-in for documents 06 and 07 at 60 s."""

    def __init__(self):
        self.V = [220.0, 180.0, 300.0, 100.0]
        self.T = 295.0
        self.gas = {'O2': [21.2e3 * v * M['O2'] * 1e-3 / (R * 295) for v in self.V],
                    'N2': [79e3 * v * M['N2'] * 1e-3 / (R * 295) for v in self.V],
                    'CO2': [300.0 * v * M['CO2'] * 1e-3 / (R * 295) for v in self.V]}
        self.tank = {'O2': [410.123456789, 77.7], 'H2O': [900.31, 1500.77], 'CO2': [12.3], 'H2': [0.8],
                     'CH4': [0.0], 'N2': [310.0], 'food': [2600.0], 'solids': [0.0]}
        self.tcap = {'O2': [600, 300], 'H2O': [2000, 2000], 'CO2': [400], 'H2': [40], 'CH4': [400], 'N2': [400],
                     'food': [4000], 'solids': [1e5]}
        self.n = [4, 3, 4, 1]

    def totals(self):
        out = {}
        for k in sorted(set(self.gas) | set(self.tank)):
            out[k] = math.fsum(self.gas.get(k, [])) + math.fsum(self.tank.get(k, []))
        return out

    def step(self, t, dt):
        """Crew breathe on a schedule; scrubbers follow CO2; machines run on daylight."""
        hr = (t % DAY) / 3600
        a = 0.0
        for d, P in SCHED:
            if hr < a + d:
                break
            a += d
        o, c = met(P)
        for j in range(4):
            o_, c_ = o * self.n[j] * dt, c * self.n[j] * dt
            f_ = FOOD * o_
            self.gas['O2'][j] -= o_
            self.gas['CO2'][j] += c_
            self.tank['food'][0] -= f_
            self.tank['H2O'][0] += o_ + f_ - c_            # metabolic water by balance
            # scrubber, sized to hold about 2 mmHg
            pco2 = self.gas['CO2'][j] * R * self.T / (M['CO2'] * 1e-3 * self.V[j])
            s = min(self.gas['CO2'][j], 1.8e-7 * self.n[j] / 4 * pco2 * dt)
            self.gas['CO2'][j] -= s
            self.tank['CO2'][0] += s
            m = max(0.0, 21.2e3 * self.V[j] * M['O2'] * 1e-3 / (R * self.T) - self.gas['O2'][j])
            self.gas['O2'][j] += m
            self.tank['O2'][0] -= m
        if 6 <= hr < 18:                                     # daylight: 7 kW peak spare power
            pw = 7e3 * math.sin(math.pi * (hr - 6) / 12)
            w = pw * dt / (W_EL * KWH)
            h2 = w * (1 - FO2)
            self.tank['H2O'][1] -= w
            self.tank['O2'][0] += w - h2
            self.tank['H2'][0] += h2
        c_h2 = min(self.tank['H2'][0], 3.0e-6 * dt * 1.2)
        co2 = c_h2 * M['CO2'] / (4 * M['H2'])
        if co2 <= self.tank['CO2'][0]:
            ch4 = co2 * M['CH4'] / M['CO2']
            self.tank['H2'][0] -= c_h2
            self.tank['CO2'][0] -= co2
            self.tank['CH4'][0] += ch4
            self.tank['H2O'][1] += c_h2 + co2 - ch4


def reduce_base(b):
    """Integer milligram stocks plus the rounding remainder of each commodity, and the template."""
    S, rem = {}, {}
    for k, v in b.totals().items():
        S[k] = int(round(v * 1e6))
        rem[k] = v - S[k] / 1e6
    tmpl = {'gas': {k: list(v) for k, v in b.gas.items()}, 'w': {k: [x / max(sum(v), 1e-30) for x in v] for k, v in b.tank.items()}}
    return S, rem, tmpl


def expand_base(S, rem, tmpl, b):
    """Cabins first at their set masses, then tanks by template share up to capacity, last tank takes the rest."""
    short = {}
    for k in sorted(S):
        left = S[k] / 1e6 + rem[k]
        if k in b.gas:
            want = math.fsum(tmpl['gas'][k])
            phi = min(1.0, left / want)
            short[k] = phi
            b.gas[k] = [phi * x for x in tmpl['gas'][k]]
            left = left - math.fsum(b.gas[k])
        if k in b.tank:
            caps = b.tcap[k]
            m_ = [min(c, left * w) for c, w in zip(caps, tmpl['w'][k])]
            rest = left - math.fsum(m_)
            for j in range(len(m_)):
                add = min(rest, caps[j] - m_[j]) if j < len(m_) - 1 else rest
                m_[j] += add
                rest -= add
            b.tank[k] = m_
    return short


b1 = Base()
before = b1.totals()
S, rem, tm = reduce_base(b1)
b2 = Base()
expand_base(S, rem, tm, b2)
after = b2.totals()
case('IND-V7', 'Base to ledger and back: worst change of any commodity', max(abs(after[k] - before[k]) for k in before), 0, 1e-9, 'kg', mode='abs')

ND = 30
t0b = time.time()
dt = 60.0
for n in range(int(ND * DAY / dt)):
    b1.step(n * dt, dt)
det = b1.totals()
# ledger with daily mean rates
o_d = sum(met(P)[0] * d * 3600 for d, P in SCHED) * 12
c_d = sum(met(P)[1] * d * 3600 for d, P in SCHED) * 12
w_d = 7e3 * 2 / math.pi * 12 * 3600 / (W_EL * KWH)
h_made = w_d * (1 - FO2)
h_used = min(h_made, 3.6e-6 * DAY)
co2_used = h_used * M['CO2'] / (4 * M['H2'])
ch4 = co2_used * M['CH4'] / M['CO2']
rate = {'O2': -o_d + w_d - h_made, 'CO2': c_d - co2_used, 'food': -FOOD * o_d,
        'H2O': o_d * (1 + FOOD) - c_d - w_d + h_used + co2_used - ch4, 'H2': h_made - h_used, 'CH4': ch4, 'N2': 0.0, 'solids': 0.0}
gross = {'O2': o_d, 'CO2': c_d, 'food': FOOD * o_d, 'H2O': w_d, 'H2': h_made, 'CH4': ch4}
worst = 0.0
for k in gross:
    led = before[k] + rate[k] * ND
    e = (led - det[k]) / (gross[k] * ND)
    worst = max(worst, abs(e))
    print(f"    {k:5s} after 30 days: detailed {det[k]:10.3f} kg, ledger {led:10.3f} kg, difference {100*e:+.3f}% of turnover")
case('IND-V8', '30 days, ledger against detailed base: worst error over turnover', worst, 0, 0.01, '', mode='abs')
case('IND-V8', '      sum of ledger rates', math.fsum(rate.values()), 0, 1e-9, 'kg/day', mode='abs')


# ================================================================== IND-M5 launch site and depots
head("IND-M5 Launch-site propellant and orbital depots")


def site(m_prop, of, per_day, loss=0.10, e_lox=0.45, e_ch4=0.35):
    ch4 = m_prop / (1 + of)
    lox = m_prop - ch4
    return lox * (1 + loss), ch4 * (1 + loss), per_day * (1 + loss) * (lox * e_lox + ch4 * e_ch4) / 24


T_SHIP, T_BOOST = 38 * 60 + 53 - (2 * 60 + 10), 34 * 60 + 43 - (2 * 60 + 50)
val("Countdown of May 2026: ship load / booster load", T_SHIP / 60, f"/ {T_BOOST/60:.1f} min")
val("      mean flow for 5,000 t in the longer of the two", 5000 / T_SHIP, "t/s")
val("      of which oxygen by volume at 1,141 kg/m3", 5000 * 3.6 / 4.6 / T_SHIP / 1.141, "m3/s")
lo, me, kw = site(5.0e6, 3.6, 1.0)
val("Large two-stage vehicle, 5,000 t: oxygen per launch with 10% loss", lo / 1e3, "t")
val("      methane per launch", me / 1e3, "t")
val("      mean power for one launch a day (oxygen from air, methane from gas pipeline)", kw / 1e3, "MW")
val("      20 t road tankers of oxygen per launch", lo / 20e3)
val("      least work to separate oxygen from air", R * 300 * (math.log(1 / 0.2095) + 0.7905 / 0.2095 * math.log(1 / 0.7905)) / (M['O2'] * 1e-3) / KWH, "kWh/kg")


def cadence(make, store, m, loss, scrub_loss, p_scrub, t_pad, boil=0.0, t_scrub=0.0):
    """Launches per day that production and pad allow. kg/day, kg, kg per launch, days."""
    use = m * (1 + loss) + m * scrub_loss * p_scrub / (1 - p_scrub)
    return min((make - boil * store) / use, 1 / (t_pad + t_scrub * p_scrub / (1 - p_scrub)))


def burst(make, store, m, loss, dt):
    """Launches that full storage can support at a spacing of dt days."""
    use = m * (1 + loss)
    if make * dt >= use:
        return math.inf
    return math.floor((store - make * dt) / (use - make * dt))


def burst_loop(make, store, m, loss, dt):
    s_, n = store, 0
    while s_ >= m * (1 + loss) - 1e-6:
        s_ -= m * (1 + loss)
        n += 1
        s_ += make * dt
    return n


val("Example: 1,200 t/day of oxygen, 10,000 t stored, 3,600 t per launch: sustained rate", cadence(1.2e6, 1e7, 3.6e6, .1, .05, .2, 1.0), "launches/day")
val("      launches in a burst one day apart", burst(1.2e6, 1e7, 3.6e6, .1, 1.0))
case('IND-V9', 'Burst formula against a day-by-day loop', burst(1.2e6, 1e7, 3.6e6, .1, 1.0), burst_loop(1.2e6, 1e7, 3.6e6, .1, 1.0), 0, 'launches', mode='abs')


# a small launcher of the 1950s and 1960s. Oxygen budget of one Atlas-Centaur countdown at Complex 36 (General Dynamics, 1965), US gallons
sl_at, sl_ce, sl_bo, sl_bl, sl_cb, sl_ch = 18960, 2775, 40 * 60, 10 * 60, 3 * 70, 4000
val("Atlas-Centaur countdown: oxygen lost to chilling, boil-off and bleeds, share of the load", (sl_bo + sl_bl + sl_cb + sl_ch) / (sl_at + sl_ce))
val("      boil-off of a full uninsulated tank, share per hour", sl_bo / sl_at)
val("      oxygen in the Atlas tank", sl_at * 3.785412e-3 * 1141 / 1e3, "t")
for sl_nm, sl_fuel, sl_lox, sl_rate, sl_both, sl_chill, sl_top in (("V-2", 3.8, 4.9, 6., 0, 10, 5), ("Redstone class, 25 t", 11., 14., 6., 0, 10, 5), ("Thor class, 45 t", 14., 31., 100., 1, 5, 2), ("Atlas class, 120 t", 36., 82., 100., 1, 5, 2)):
    sl_tf, sl_to = sl_fuel * 1e3 / sl_rate / 60, sl_lox * 1e3 / sl_rate / 60
    val(f"Time to load, {sl_nm}", (max(sl_tf, sl_chill + sl_to) if sl_both else sl_tf + sl_chill + sl_to) + sl_top, "min")
val("Launches a month, 25 t launcher (14 t of oxygen), 5 t of oxygen a day, 20 t stored, 28-day pad", 30 * cadence(5e3, 2e4, 14e3, .33, .33, .3, 28., t_scrub=2.))


def tankers(need, d, b, dt):
    """Deliveries of d kg, dt days apart, boil-off b kg/day, until need kg is aboard."""
    if d <= b * dt:
        return math.inf
    return math.ceil((need - b * dt) / (d - b * dt) - 1e-12)


def tankers_loop(need, d, b, dt):
    s_, n = 0.0, 0
    while True:
        s_ += d
        n += 1
        if s_ >= need - 1e-6:
            return n
        s_ -= b * dt
        if n > 10000:
            return math.inf


for d, b, dt in ((100e3, 500, 1), (100e3, 500, 7), (100e3, 5000, 7), (150e3, 500, 7)):
    val(f"Tanker flights to put 1,200 t aboard: {d/1e3:.0f} t each, {b/1e3:.1f} t/day lost, every {dt} days", tankers(1.2e6, d, b, dt))
case('IND-V9', 'Tanker formula against a loop, worst of 400 cases',
     max(abs(tankers(1.2e6, d, b, dt) - tankers_loop(1.2e6, d, b, dt)) for d in np.linspace(60e3, 200e3, 20)
         for b in np.linspace(0, 5e3, 10) for dt in (1, 5.3)), 0, 0, 'flights', mode='abs')

# ================================================================== IND-M7 assembly
head("IND-M7 Orbital assembly")


def truss(bays, longerons=3):
    """Triangular truss: struts and nodes."""
    return bays * 3 * longerons + longerons, (bays + 1) * longerons


ns, nn = truss(10)
val("Ten-bay triangular truss, struts and nodes", ns, f"struts, {nn} nodes")
T_STRUT = 25.5 * 60 / ns
val("Two-person time per strut implied by the 1985 flight experiment", T_STRUT, "s (fit)")
val("315-strut reflector frame at that rate", 315 * T_STRUT / 60, "min")


def wright(t1, n, lr=0.85):
    """Total time for n repeats when each doubling multiplies unit time by lr."""
    b = math.log(lr) / math.log(2)
    return t1 * sum(k**b for k in range(1, n + 1))


val("Time for 100 repeats at an 85% learning curve, as a multiple of the first", wright(1, 100))
val("Closed form n^(1+b)/(1+b) with half-step correction", ((100.5)**(1 + math.log2(.85)) - 0.5**(1 + math.log2(.85))) / (1 + math.log2(.85)))
ISS_M, ISS_N, ISS_H = 419.7, 159, 1002.6      # t, spacewalks, hours, read
val("Station assembly: spacewalk hours per tonne", ISS_H / ISS_M, "h/t (fit)")
val("      suited crew-hours per tonne", 2 * ISS_H / ISS_M, "h/t (fit)")
val("      hours per spacewalk", ISS_H / ISS_N, "h")


def eva_cost(hours=6.5, overhead=5.0, inside=1.0):
    """Crew-hours spent per crew-hour outside: two people outside, one helping inside."""
    return (2 * (hours + overhead) + inside * hours) / (2 * hours)


val("Crew-hours spent per suited crew-hour of work", eva_cost())
T_MOD = ISS_H / wright(1, round(ISS_M / 20))      # first 20 t module, so that 21 of them take the station's hours
val("First 20 t module, with 85% learning over the station's 21", T_MOD, "h of spacewalk (fit)")
val("A 5,000 t ship of 20 t modules at the station's average: spacewalk hours", 5000 * ISS_H / ISS_M, "h")
val("      same with 85% learning over 250 modules", T_MOD * wright(1, 250), "h")
val("      years at three spacewalks a week", T_MOD * wright(1, 250) / 6.3 / 3 / 52)
for n_ in (1, 100):
    b_ = 1 + math.log2(.85)
    val(f"      closed form of the learning sum over the sum, {n_} joints", ((n_ + .5)**b_ - .5**b_) / b_ / wright(1, n_))
# structural consequence
val("Axial load ratio, 4 g ascent against 0.01 g orbital thrust", 4 / 0.01)


def beam_ei(m_l, L, f):
    """Stiffness for the first bending mode of a free uniform beam at f Hz."""
    return m_l * L**4 * (2 * math.pi * f / 22.373)**2


EI = beam_ei(2000.0, 200.0, 0.1)
val("Spine 200 m, 2 t per m, first mode 0.1 Hz: EI", EI, "N m2")
A_l = EI / (70e9 * 3 * 5.0**2 / 6)       # three longerons on a 5 m triangle: I = A b^2/2
A_l = EI / (70e9 * 5.0**2 / 2)
val("      area of each of three aluminum longerons, 5 m side", A_l * 1e4, "cm2")
val("      longeron mass for the whole spine", 3 * A_l * 200 * 2700, "kg")
val("      longeron area needed for 0.01 g alone (400 t, 100 MPa)", 400e3 * 0.0981 / 3 / 100e6 * 1e4, "cm2")
val("      longeron area needed for 4 g (400 t, 100 MPa)", 400e3 * 39.2 / 3 / 100e6 * 1e4, "cm2")

# ================================================================== IND-M8 mass drivers and tethers
head("IND-M8 Mass drivers and tethers")
for nm, v, a in (('Lunar mass driver, 2.4 km/s, 1,000 m/s2', 2400, 1000), ('      same, 30 m/s2 for people', 2400, 30)):
    val(nm + ": length", v * v / 2 / a / 1e3, "km")
val("      electricity at 70%", 0.5 * 2400**2 / 0.7 / KWH, "kWh/kg")
val("      mean power for 600,000 t a year", 0.5 * 2400**2 / 0.7 * 6e8 / YEAR / 1e6, "MW")


def tether_ratio(v, vc):
    """Tether mass over tip mass for a tapered arm spinning with tip speed v; vc = sqrt(2 sigma/rho)."""
    x = v / vc
    return math.sqrt(math.pi) * x * math.exp(x * x) * erf(x)


def tether_num(v, vc):
    # A(r) sigma = tip force + load carried; integrate the taper directly
    L = 1.0e5
    w = v / L
    s_ = 1.0
    rho = 2 * s_ / vc**2
    A0 = w * w * L / s_                   # per kg of tip mass
    return quad(lambda r: rho * A0 * math.exp(rho * w * w * (L * L - r * r) / (2 * s_)), 0, L)[0]


VC = math.sqrt(2 * 5.8e9 / 2 / 1560)     # Zylon at half its strength
val("Characteristic speed of Zylon at half of 5.8 GPa", VC, "m/s")
for v in (1000, 1700, 2400, 3500):
    val(f"Arm mass over payload at {v} m/s tip speed", tether_ratio(v, VC))
case('IND-V10', 'Tether mass ratio, closed form against integration, 2.4 km/s', tether_ratio(2400, VC), tether_num(2400, VC), 1e-6)


# ================================================================== IND-M9 habitats
head("IND-M9 Habitats and shielding")


def shell(p, V, rho, sig, SF, shape=2.0):
    """Pressure shell mass, kg. shape 2 for cylinders, 1.5 for spheres."""
    return shape * p * V * rho * SF / sig


V8 = math.pi * 16 * 20
val("Cylinder 8 m by 20 m, volume", V8, "m3")
val("      aluminum shell at 101 kPa, 400 MPa, factor 2", shell(101325, V8, 2800, 400e6, 2), "kg")
val("      woven polymer restraint, 1.0 GPa in cloth, factor 4", shell(101325, V8, 1400, 1.0e9, 4), "kg")
A8 = 2 * math.pi * 4 * 20 + 2 * math.pi * 16
val("      debris, bladder and insulation layers at 12 kg/m2", 12 * A8, "kg")
for nm, g, rho in (('Moon', 1.625, 1800), ('Mars', 3.71, 1800)):
    val(f"{nm}: soil depth whose weight balances 55 kPa", 55e3 / rho / g, "m")
    val("      upward pressure left under 3 t/m2 of cover at 55 kPa", (55e3 - 3000 * g) / 1e3, "kPa")
val("Rotation rate for 1 g at 830 m", math.sqrt(9.81 / 830) * 30 / math.pi, "rpm")
val("Radius for 1 g at 2 rpm", 9.81 / (2 * math.pi / 30)**2, "m")
val("Radius for 0.38 g at 4 rpm", 0.38 * 9.81 / (4 * math.pi / 30)**2, "m")

# Stanford torus, 1975
RT, rT, PT = 830.0, 65.0, 50.8e3
A_t = 4 * math.pi**2 * RT * rT
V_t = 2 * math.pi**2 * RT * rT**2
val("Torus surface area", A_t / 1e6, "km2")
val("Torus volume", V_t / 1e6, "million m3")
case('IND-V11', 'Torus shield mass from area at 4.5 t/m2', A_t * 4.5e3 / 1e9, 9.9, 0.10, 'Mt', 'read')
case('IND-V11', 'Torus surface area', A_t / 1e6, 2.1, 0.05, 'km2', 'read')
rho_air = (22.7e3 * M['O2'] + 26.6e3 * M['N2'] + 1.1e3 * M['H2O'] + 0.4e3 * M['CO2']) * 1e-3 / (R * 293)
case('IND-V11', 'Torus air mass at half pressure', rho_air * V_t / 1e6, 44.0, 0.10, 'kt', 'read')


val("Ring tension of the shield if it spun, over the pressure force", 9.9e9 / (2 * math.pi * RT) * (math.pi / 30)**2 * RT * RT / (PT * math.pi * rT**2))
val("Shield mass per person, 10,000 people", A_t * 4.5 / 1e4, "t")
val("Buried habitat, 40 m2 of roof per person at 3 t/m2", 40 * 3, "t of soil per person")

# ================================================================== IND-M10 food
head("IND-M10 Food, people and labor")
Y_WHEAT, Y_MIX, HI, E_BIO = 1.0, 0.76, 0.45, 17.5   # g dry mass per mol of light, edible share, MJ per kg dry
LED = 3.0                              # micromol of light per J of electricity
E_DAY = 12.78                          # MJ per person-day, document 07


def crop(ppfd, hours, y=Y_MIX):
    """Edible energy per m2 per day (MJ), biomass (g/m2/day), lamp power (W/m2, day mean)."""
    dli = ppfd * hours * 3600 / 1e6
    bio = y * dli
    return bio * HI * E_BIO / 1e3, bio, ppfd / LED * hours / 24


# Lunar Palace 1: 120 m2 for four, half at 300 to 800 for 24 h, half at 250 to 800 for 12 h, 73% of dry food grown inside
def palace(y):
    e_ = 60 * crop(550, 24, y)[0] + 60 * crop(525, 12, y)[0]
    return e_ / (0.5 * (7800 + 8700) * 4184e-6)


case('IND-V12', 'Lunar Palace 1: share of food grown inside, wheat yield', palace(Y_WHEAT), 0.73, 0.15, '', 'read')
case('IND-V12', 'Lunar Palace 1: share of food grown inside, mixed yield', palace(Y_MIX), 0.73, 0.15, '', 'FIT')
case('IND-V12', 'Wheat at 150 mol/m2/day: total growth', Y_WHEAT * 150, 138, 0.15, 'g/m2/d', 'read')
case('IND-V12', '      edible growth', Y_WHEAT * HI * 150, 60, 0.15, 'g/m2/d', 'read')
for ppfd, hr in ((300, 16), (600, 16), (1000, 20)):
    e_, bio, w_ = crop(ppfd, hr)
    val(f"Crops at {ppfd} umol/m2/s for {hr} h: area per person", E_DAY / e_, "m2")
    val("      lamp electricity per person", E_DAY / e_ * w_ / 1e3, "kW")
val("      with wheat yield throughout", E_DAY * 1e6 / 86400 / (Y_WHEAT * HI * E_BIO / 1e3 * LED) / 1e3, "kW")
val("Electricity to food energy, mixed crops", Y_MIX * HI * E_BIO / 1e3 * LED, "(J/J)")
for nm, sol, tr in (('Earth orbit', 1361, 0.7), ('Mars, clear day mean', 586.2 * 0.8 / math.pi, 0.6)):
    dli = sol * tr * 0.45 * 4.57 * 86400 / 1e6
    val(f"Sunlit crops, {nm}: light", dli, "mol/m2/day")
    val("      area per person (light capped at 100 mol)", E_DAY / (min(dli, 100) * Y_MIX * HI * E_BIO / 1e3), "m2")
val("Solar array area on Mars to light one person's crops, 25% cells, daily mean 150 W/m2",
    E_DAY * 1e6 / 86400 / (Y_MIX * HI * E_BIO / 1e3 * LED) / 0.25 / 150, "m2")
_o, _c = 0.895, 1.085                    # kg of oxygen and CO2 per person-day, CRW-M1; food and water by balance
_f = 0.680
_w = _o + _f - _c
_t = _c + _w
val("Crop recipe, reverse of CRW-M1: CO2 and water in", _c / _t, f"and {_w/_t:.4f}")
val("      oxygen and dry biomass out", _o / _t, f"and {_f/_t:.4f}")
_C = _c / _t * AT['C'] / M['CO2']
_H = _w / _t * 2 * AT['H'] / M['H2O']
val("      biomass by mass: carbon, hydrogen, oxygen", _C / (_f / _t), f"{_H/(_f/_t):.4f} {1-(_C+_H)/(_f/_t):.4f}")


SPARES = {'habitat': 0.004, 'life support': 0.084, 'crops, 80 kg/m2': 0.02, 'power and heat rejection': 0.02,
          'shops and vehicles': 0.05}      # share of mass a year, from FLR-M6


def settlement(N, food_local=1.0, pop_work=0.6):
    e_, bio, w_ = crop(600, 16)
    area = N * E_DAY / e_ * food_local
    kw = {'crop lamps': area * w_ / 1e3, 'air and water': 0.45 * N, 'quarters, work, vehicles': 1.5 * N}
    kw['pumps, coolers 15%'] = 0.15 * sum(kw.values())
    ptot = sum(kw.values())
    eq = {'habitat': 4.0 * N, 'life support': 0.8 * N, 'crops, 80 kg/m2': 0.08 * area,
          'power and heat rejection': power_mass(ptot), 'shops and vehicles': 3.0 * N}
    m = sum(eq.values())
    hours = {'crops 0.02 h per m2 per day': 0.02 * area * 365.25, 'maintenance 15 h per t per year': 15 * m,
             'health, teaching, kitchen, administration': 500 * N}
    return area, kw, ptot, eq, m, sum(SPARES[k] * v for k, v in eq.items()), hours, N * pop_work * 1900


imports = {}
for fl in (1.0, 0.25):
    a_, kw_, pt, eq_, m_, sp_, hrs, have = settlement(100, fl)
    print(f"    Settlement of 100 people on Mars, {100*fl:.0f}% of food grown locally")
    val("crop area", a_, "m2")
    for k, v in kw_.items():
        val("  power: " + k, v, "kW")
    val("power total", pt, "kW")
    for k, v in eq_.items():
        val("  equipment: " + k, v, "t")
    val("equipment total", m_, "t")
    val("spares by FLR-M6", sp_, f"t/yr ({100*sp_/m_:.1f}% of equipment)")
    val("whole machines retired after 20 years", m_ / 20, "t/yr")
    for t in (0, 3, 4):
        val(f"  spares and replacements imported at tier {t}", (sp_ + m_ / 20) * (1 - closure(t)), "t/yr")
    for k, v in hrs.items():
        val("  labor: " + k, v, "h/yr")
    val("labor needed / available", sum(hrs.values()), f"/ {have:.0f} h/yr ({100*sum(hrs.values())/have:.0f}%)")
    food = (1 - fl) * 0.80 * 100 * 365.25 / 1e3          # dry food solids of CRW-M1
    val("dry food imported", food, "t/yr")
    imports[fl] = food + (sp_ + m_ / 20) * (1 - closure(3))
    val("food, spares and replacements imported at tier 3", imports[fl], "t/yr")
    val("life in the growth equation, 1/(spares share + 5%)", 1 / (sp_ / m_ + 0.05), "years")
    val("radiator, two-sided, 300 K, sink ignored / 210 K sink", pt / 0.70, f"m2 / {pt/0.70/(1-(210/300)**4):.0f}")
val("Cargo saved by the full farm", imports[0.25] - imports[1.0], "t/yr")
val("Oxygen breathed by 100 people", 0.895 * 100 * 365.25 / 1e3, "t/yr")
val("Water moving through 60 m2 of crops at 6.1 kg/m2/day: latent heat", 60 * 6.1 * 2.45e6 / 86400 / 1e3, "kW per person")

# population
head("IND-M11 Population")
for N in (100, 500, 5000):
    ne = N / 3
    val(f"Founders {N}, one third breeding: diversity kept after 10 generations", (1 - 1 / (2 * ne))**10)


def people(N, tfr, years):
    """100 one-year ages, both sexes together. Births spread evenly over ages 20 to 39, half of them girls."""
    n = np.zeros(100)
    n[20:45] = N / 25
    surv = np.where(np.arange(100) < 80, 0.9985, 0.89)      # yearly survival by age
    for _ in range(years):
        births = n[20:40].sum() * 0.5 * tfr / 20
        n[1:] = n[:-1] * surv[:-1]
        n[0] = births * 0.995
    return n


for tfr in (0.0, 1.5, 2.1, 3.0):
    n = people(1000, tfr, 50)
    val(f"1,000 settlers aged 20 to 45, {tfr} children per woman, no arrivals: people after 50 years", n.sum())
    val("      share aged 20 to 65", n[20:65].sum() / n.sum())

# ================================================================== IND-M13 fusion fuel
head("IND-M13 Fusion fuel")
U3 = 3.01603
E_HE3 = 18.353e6 * 1.602176634e-19 / (U3 * AMU)
val("Energy per kg of helium-3 burned with deuterium", E_HE3 / 1e14, "e14 J/kg")


def moon_he3(ppb, eta_rec=0.85, dT=700.0, c=0.95e3, recov=0.85):
    soil = 1e9 / ppb / recov
    return soil, soil * c * dT * (1 - eta_rec)


for ppb in (4, 10, 20):
    so, q = moon_he3(ppb)
    val(f"Lunar soil at {ppb} ppb: soil per kg", so / 1e3, "t")
    val("      heat with 85% recovered", q / 1e9, "GJ")
    val("      fusion energy over that heat", E_HE3 / q)
    val("      ground stripped 3 m deep for 1 t of helium-3", so * 1e3 / 1700 / 3 / 1e6, "km2")
val("Without heat recovery at 10 ppb", E_HE3 / moon_he3(10, 0.0)[1])
case('IND-V13', 'Heat for a 556 t/h lunar miner, 30 to 700 C, 85% recovery', 556e3 / 3600 * 0.95e3 * 670 * 0.15 / 1e6, 12.3, 0.10, 'MW', 'read')
val("Heat capacity that the published 82 MW without recovery implies", 82e6 / 157 / 670, "J/(kg K)")
for nm, he_h2, r34 in (('Jupiter', 0.157, 1.66e-4), ('Saturn (helium poorly known)', 0.0337, 1.66e-4), ('Uranus (isotope ratio assumed)', 0.152 / 0.848, 1.66e-4)):
    x = he_h2 * r34 * U3 / (2.016 + he_h2 * 4.0026)
    val(f"{nm}: helium-3 by mass", x * 1e6, "ppm")
    val("      gas processed per kg", 1 / x / 1e3, "t")
x_u = 0.152 / 0.848 * 1.66e-4 * U3 / (2.016 + 0.152 / 0.848 * 4.0026)
q_u = 1 / x_u * 3.36 / 0.2 * KWH
val("Uranus: liquefying all the gas at 20% of ideal, heat rejected at 300 K", q_u / 1e12, "TJ per kg")
val("      fusion energy over that work", E_HE3 / q_u)
v_u = math.sqrt(5793951.3e9 / 25559e3)
val("Uranus: orbital speed at cloud tops / after the planet's spin", v_u / 1e3, f"km/s / {(v_u - 2*math.pi*25559e3/(0.71833*86400))/1e3:.1f}")
D_H = 155.76e-6
wat = M['H2O'] / (2 * D_H) / 2.0141
val("Earth water per kg of deuterium", wat / 1e3, "t")
val("Mars water per kg of deuterium at 5.5 times Earth's ratio", wat / 5.5 / 1e3, "t")
val("Electricity to split that Earth water once", wat * W_EL / 1e3, "MWh per kg D")


def pivot_ops(nproc, limited):
    rows = nproc + limited + 1
    return rows * (nproc + rows + 1) * 2


head("Cost")
val("Operations per event, 30 processes, 8 limited resources, 20 pivots", 20 * pivot_ops(30, 8))
val("      at the cap of 200 pivots", 200 * pivot_ops(30, 8))
val("One settlement, an event a day, one year in 3 s", 20 * pivot_ops(30, 8) * 365 / 3 / 1e6, "million operations/s")

print()
print(f"{len(RESULTS)} checks, {sum(f=='PASS' for _, f in RESULTS)} PASS, "
      f"{sum(f=='MISS' for _, f in RESULTS)} MISS, {sum(f=='fit' for _, f in RESULTS)} fit; "
      f"{time.time()-T_START:.1f} s")
