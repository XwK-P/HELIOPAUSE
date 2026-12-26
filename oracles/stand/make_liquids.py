"""Make the liquid property tables of PRP-M17 (docs/simulation/02-propulsion.md) from published measurements.

    pip install CoolProp==8.1.0 numpy
    python make_liquids.py

Each liquid gives one text file in liquids/. README.md says how to read the files, where every number came from and how
far to trust it; numbers in square brackets here are its source numbers.
"""
import os

import numpy as np
from CoolProp import __version__ as COOLPROP
from CoolProp.CoolProp import PropsSI

ATM, CAL = 101325.0, 4184.0
COLUMNS = ("density_kg_m3", "vapor_pressure_Pa", "latent_heat_J_kg", "heat_capacity_J_kgK", "conductivity_W_mK", "viscosity_Pa_s")


def grid(lo, hi, step):
    return np.linspace(lo, hi, round((hi - lo) / step) + 1)


def poly(points, degree, t):
    """A polynomial through or among (temperature, value) points, in a scaled variable, read at t."""
    x, y = np.array(points, float).T
    return np.polyval(np.polyfit((x - x[0]) / 100, y, degree), (t - x[0]) / 100)


def rp1():
    t = grid(230, 600, 10)
    # Density: the Rackett fit of [2], measured from 270 to 470 K. Its critical point of 574 K is only a fitting constant,
    # so above 470 K the curve is joined to the densities listed in [3], which lie 0.9% lower at 450 K on another sample.
    rackett = lambda x: 287.67129 * 0.53365016 ** -(1 + (1 - x / 574.26284) ** 0.62886640)
    low = np.arange(230.0, 471.0, 20)
    x = np.concatenate([low, [504.0, 547.5, 608.8]])
    y = np.concatenate([rackett(low), 1.009 * np.array([630.5, 588.6, 503.6])])
    basis = lambda q: np.stack([(1 - q / 664.0) ** (k / 3) for k in range(5)]).T
    rho = basis(t) @ np.linalg.lstsq(basis(x), y, rcond=None)[0]
    # Vapor pressure: 63.95 Pa at 293.15 K, 1 atm at 475.64 K and 1.861 MPa at the critical temperature of 664 K [4].
    z = lambda q: 1 - 475.64 / q
    m = np.array([[z(293.15), z(293.15) ** 2], [z(664.0), z(664.0) ** 2]])
    c1, c2 = np.linalg.solve(m, np.log(np.array([63.9478, 1.861e6]) / ATM))
    pv = ATM * np.exp(c1 * z(t) + c2 * z(t) ** 2)
    latent = 350e3 * ((664.0 - t) / (664.0 - 298.15)) ** 0.38                           # value at 298.15 K [11], Watson's rule
    cp = poly([(293.76, 2016), (334.15, 2151), (373.42, 2298), (434.65, 2531), (475.45, 2699), (535.32, 2965), (576.63, 3229), (633.84, 3565)], 3, t)      # [5]
    k = poly([(302.5, .1107), (353.8, .1017), (403.2, .0925), (450.6, .0844), (504.0, .0765), (547.5, .0716), (608.8, .0671)], 2, t)                       # [3]
    r = t / 273.15
    nu = 1e-6 * np.exp(2.55848 - 3.505197 / r - 3.41204 * np.log(r) + 2.15509 * r ** -3.145151)                                                            # [2]
    return "RP-1", t, (rho, pv, latent, cp, k, nu * rho), (
        "Density and viscosity measured from 270 to 470 K and from 293 to 373 K [2], conductivity from 303 to 648 K [3], heat capacity from 294 to 634 K [5].",
        "Heat capacity is at 1 atm up to 373 K and at 100 bar above. Half the kerosene breaks down in 167 min at 648 K, 30 min at 698 K and 11 min at 773 K [3].",
        "Under pressure p in Pa, divide density by 1 - 0.07963578 ln((p + B)/(p0 + B)), where p0 is the larger of vapor pressure and 101325. Up to 470 K, B = 1e6 (320.02684 - 285.51955 r + 66.06879 r^2) with r = T/273.15 [2].",
        "Above 470 K, with d = T - 470, B = 1e6 (24.3523 - 0.2509 d + 0.000635 d^2), fitted to 27 densities of [3] from 504 to 609 K and 4 to 69 MPa within 0.8%.")


def peroxide(w):
    """Hydrogen peroxide with w percent of it by mass, the rest water, from the handbook [6]."""
    t = {98: grid(270, 460, 10), 90: grid(260, 460, 10), 76: grid(240, 460, 10)}[w]
    c = t - 273.15
    rho = 1e3 * (1.0479 + 2.455e-3 * w + 1.781e-5 * w * w - 6.76e-4 * c - 2.4e-7 * c * c - 3.98e-6 * w * c)
    fits = {98: (7.89728, 1797.84, 134089), 90: (7.67297, 1606.47, 157563), 75: (7.39108, 1351.86, 185863)}
    log_p = lambda s: np.log(10) * (fits[s][0] - fits[s][1] / t - fits[s][2] / t ** 2) + np.log(133.322)
    pv = np.exp(log_p(w) if w in fits else log_p(75) + (log_p(90) - log_p(75)) * (w - 75) / 15)
    at = lambda xs, ys: float(np.interp(w, xs, ys))
    strengths = (70, 75, 90, 95, 98, 100)
    tc = 273.15 + at((0, 95, 98, 100), (374, 452, 456.5, 460))
    latent = CAL * at(strengths, (438, 427, 389, 376, 368, 364)) * ((tc - t) / (tc - 298.15)) ** 0.38                                       # Watson's rule
    cp = CAL * np.full(len(t), at(strengths, (.738, .720, .663, .645, .633, .626)))
    # Conductivity in Btu/(h ft F): 98% at 0 C, 25 C, 260 F and 550 F, and 50% at 25 C
    k = 1.730735 * poly([(273.15, .321), (298.15, .339), (399.82, .368), (560.93, .334)], 2, t) * (1 + (98 - w) / 48 * (.347 / .339 - 1))
    # Viscosity in cP read from the chart for 98% and 70%, on a line in log viscosity against 1/T with a slight bend
    chart = {98: ((0, 1.82), (20, 1.26), (25, 1.158), (50, .81), (60, .72), (80, .58), (120, .42)), 70: ((0, 1.95), (20, 1.23), (25, 1.123), (50, .75), (104, .40))}
    log_mu = {s: poly([(1e5 / (a + 273.15), np.log(b)) for a, b in v], 2, 1e5 / t) for s, v in chart.items()}
    mu = 1e-3 * np.exp(log_mu[70] + (log_mu[98] - log_mu[70]) * (w - 70) / 28)
    seen = "Density measured from 273 to 466 K, heat capacity nearly constant to 400 K" + {
        98: ", vapor pressure from 273 to 363 K, viscosity from 273 to 358 K [6].",
        90: ", vapor pressure from 273 to 363 K [6]. Viscosity lies between that of 98%, measured to 358 K, and of 70%, to about 335 K.",
        76: " [6]. Vapor pressure lies between that of 75% and 90%, measured from 273 to 363 K, and viscosity between that of 98%, to 358 K, and of 70%, to about 335 K."}[w]
    return f"Hydrogen peroxide, {w}% with {100 - w}% water by mass", t, (rho, pv, latent, cp, k, mu), (
        seen,
        "It decomposes faster as it warms, and the handbook warns of runaway: these are the properties of the liquid while it lasts.")


def ethanol75():
    """75% ethanol with 25% water. Known near room temperature [7, 8]; beyond, mixing rules on the pure liquids [1]."""
    t = grid(260, 480, 10)
    fe, xe = 0.75, (0.75 / 46.068) / (0.75 / 46.068 + 0.25 / 18.0153)
    # the pure liquids at 50 bar, water held at 273.2 K below its freezing point
    pure = lambda o, q: np.array([[PropsSI(o, "T", max(float(a), low), "P", 5e6, f) for a in np.atleast_1d(q)] for f, low in (("Ethanol", 0.0), ("Water", 273.2))])
    rules = {"D": lambda a: 1 / (fe / a[0] + (1 - fe) / a[1]),
             "C": lambda a: fe * a[0] + (1 - fe) * a[1],
             "L": lambda a: fe * a[0] + (1 - fe) * a[1] - 0.72 * fe * (1 - fe) * (a[1] - a[0]),                                            # Filippov
             "V": lambda a: np.exp(xe * np.log(a[0]) + (1 - xe) * np.log(a[1]))}
    meas = {"D": ((293.15, 856), (313.15, 838), (333.15, 820)), "C": ((293.15, 3250), (313.15, 3390), (333.15, 3520)),
            "L": ((293.15, .221), (313.15, .220), (333.15, .219)), "V": ((273.2, 4.2e-3), (293.15, 2.2e-3), (313.15, 1.3e-3), (333.15, .82e-3))}
    out = {}
    for o, m in meas.items():
        q, v = np.array(m).T
        ratio = v / rules[o](pure(o, q))
        if o == "V":            # the excess of the mixture over the rule fades as the liquid warms: a line in 1/T, not below 1
            f = np.exp(np.maximum(np.polyval(np.polyfit(1 / q, np.log(ratio), 1), 1 / t), 0))
        else:                   # the measured ratio, held beyond the last measurement
            f = np.interp(t, q, ratio)
        out[o] = rules[o](pure(o, t)) * f
    q, v = np.array(meas["V"][:3]).T                                                    # colder than 293 K, straight through the measurements in 1/T
    out["V"] = np.where(t < 293.15, np.exp(np.polyval(np.polyfit(1e3 / q, np.log(v), 2), 1e3 / t)), out["V"])
    a12, a21 = 1.6798, 0.9227                                                                                                              # van Laar constants [9]
    xw = 1 - xe
    fade = 352.7 / t                                                                                                                       # their logarithms go as 1/T, as heats of mixing suggest [10]
    ge, gw = np.exp(a12 * (a21 * xw / (a12 * xe + a21 * xw)) ** 2 * fade), np.exp(a21 * (a12 * xe / (a12 * xe + a21 * xw)) ** 2 * fade)
    p_sat = lambda f, a: PropsSI("P", "T", a, "Q", 0, f)
    boil = lambda f, a: PropsSI("H", "T", a, "Q", 1, f) - PropsSI("H", "T", a, "Q", 0, f)

    def cold(fun, a, log):
        """Water below its freezing point: straight on from 274 and 279 K, the pressure in ln p against 1/T."""
        if a >= 274:
            return fun("Water", a)
        u, v = fun("Water", 274.0), fun("Water", 279.0)
        return u * (v / u) ** ((1 / a - 1 / 274) / (1 / 279 - 1 / 274)) if log else u + (v - u) * (a - 274) / 5

    pv = np.array([xe * e * p_sat("Ethanol", a) + xw * w * cold(p_sat, a, True) for a, e, w in zip(map(float, t), ge, gw)])
    latent = np.array([fe * boil("Ethanol", a) + (1 - fe) * cold(boil, a, False) for a in map(float, t)])
    return "Ethanol, 75% with 25% water by mass", t, (out["D"], pv, latent, out["C"], out["L"], out["V"]), (
        "Density measured from 293 to 333 K, heat capacity and conductivity from the correlation of [7] there, viscosity measured from 273 to 333 K [8]. Beyond, mixing rules on the pure liquids at 50 bar.",
        "At its own vapor pressure the liquid would be 0.8% less dense at 433 K and 1.5% at 480 K.",
        "Vapor pressure from the pure liquids [1] with van Laar's activity coefficients [9], within 3.2% of measurements from 309 to 424 K [10]. Latent heat is that of boiling the whole mixture away.")


def saturated(title, fluid, t):
    q = lambda o, s=0: np.array([PropsSI(o, "T", float(a), "Q", s, fluid) for a in t])
    return title, t, (q("D"), q("P"), q("H", 1) - q("H"), q("C"), q("L"), q("V")), (f"Everything along the saturation line from CoolProp {COOLPROP} [1].",)


LIQUIDS = {
    "rp1": rp1,
    "peroxide98": lambda: peroxide(98), "peroxide90": lambda: peroxide(90), "peroxide76": lambda: peroxide(76),
    "ethanol75": ethanol75,
    "oxygen": lambda: saturated("Oxygen", "Oxygen", grid(56, 144, 4)),
    "hydrogen": lambda: saturated("Hydrogen, all para", "ParaHydrogen", grid(14, 31, 1)),
    "methane": lambda: saturated("Methane", "Methane", grid(92, 180, 4)),
    "nitrogen": lambda: saturated("Nitrogen", "Nitrogen", grid(64, 120, 4)),
}


def write(key, path):
    title, t, columns, notes = LIQUIDS[key]()
    values = np.array(columns).T
    if not (np.isfinite(values).all() and (values > 0).all()):
        raise ValueError(f"{key}: a value is missing or not positive")
    with open(path, "w", encoding="utf-8", newline="\n") as o:
        o.write(f"# {title}. Liquid properties of PRP-M17, made by make_liquids.py.\n")
        o.writelines(f"# {n}\n" for n in notes)
        o.write(f"axis,temperature_K,{len(t)},linear,{t[0]:g},{t[-1]:g}\n[liquid]\n{','.join(COLUMNS)}\n")
        o.writelines(",".join(format(float(v), ".5g") for v in row) + "\n" for row in values)


if __name__ == "__main__":
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "liquids")
    os.makedirs(here, exist_ok=True)
    for name in LIQUIDS:
        write(name, os.path.join(here, name + ".csv"))
        print(name)
