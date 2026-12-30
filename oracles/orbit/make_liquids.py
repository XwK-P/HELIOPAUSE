"""Make the tables of the storable propellants for PRP-M17 (docs/simulation/02-propulsion.md) from published measurements.

    pip install numpy
    python -I make_liquids.py

Each liquid gives one text file in liquids/. README.md says where every number came from and how far to trust it. Numbers
in square brackets here are its source numbers.
"""
import os

import numpy as np

ATM, CAL, MMHG, R = 101325.0, 4184.0, 133.322, 8.314462
COLUMNS = ("density_kg_m3", "vapor_pressure_Pa", "latent_heat_J_kg", "heat_capacity_J_kgK", "conductivity_W_mK", "viscosity_Pa_s")


def grid(lo, hi, step):
    return np.linspace(lo, hi, round((hi - lo) / step) + 1)


def to_critical(t, tc, rho_c, seen):
    """Density along the saturation line: a series in (1 - T/Tc)^(1/3) through (temperature, density) points, to the critical point."""
    q, v = np.array(seen, float).T
    basis = lambda a: np.stack([(1 - a / tc) ** (k / 3) for k in (1, 2, 3, 4)]).T
    return rho_c + basis(t) @ np.linalg.lstsq(basis(q), v - rho_c, rcond=None)[0]


def wagner(t, tc, pc, seen):
    """Vapor pressure through (temperature, pressure) points to the critical point, in the form of Wagner."""
    q, p = np.array(seen, float).T
    basis = lambda a: np.stack([(1 - a / tc) ** k * tc / a for k in (1, 1.5, 3)]).T
    return pc * np.exp(basis(t) @ np.linalg.lstsq(basis(q), np.log(p / pc), rcond=None)[0])


def watson(t, value, at, tc):
    return value * ((tc - t) / (tc - at)) ** 0.38


def beyond(t, log_mu, last):
    """Viscosity from a formula for its decimal logarithm in cP; above the last measurement, straight on in 1/T."""
    slope = (log_mu(last) - log_mu(last - 0.01)) / (1 / last - 1 / (last - 0.01))
    return 1e-3 * 10 ** np.where(t <= last, log_mu(t), log_mu(last) + slope * (1 / t - 1 / last))


def tetroxide():
    t = grid(265, 385, 10)
    tc, pc, mass = 431.35, 98 * ATM, 0.092011                                                                                              # [2]
    c = lambda a: a - 273.15
    near = lambda a: 1e3 * (1.4901 - 1.80169e-3 * c(a) - 2.71835e-5 * c(a) ** 2 + 5.093e-7 * c(a) ** 3 - 3.614e-9 * c(a) ** 4)             # [1], equation 2a, no nitric oxide, 279 to 351 K
    wide = lambda a: 1e3 * (1.4905 - 2.124e-3 * c(a) - 5.01e-6 * c(a) ** 2)                                                                # [1], equation 3, to 378 K
    q = np.arange(263.0, 379.0, 4)
    rho = to_critical(t, tc, 550.4, [(a, near(a) if 279 <= a <= 351 else wide(a)) for a in q])
    log_p = lambda a: 9.82372 - 2331.98 / a + 84567 / a ** 2                                                                               # [2], 262 to 431 K
    pv = MMHG * 10 ** log_p(t)

    def latent(a):
        """The slope of the vapor pressure times the vapor's volume (Clapeyron). Part of the vapor splits into NO2, which takes heat too."""
        p = MMHG * 10 ** log_p(a)
        rise = p * np.log(10) * (2331.98 / a ** 2 - 2 * 84567 / a ** 3)
        k = 0.1486e5 * np.exp(-57111 / R * (1 / a - 1 / 298.15))                                                                           # [6], N2O4 = 2 NO2
        split = np.sqrt(k / (k + 4 * p))
        z = 1 + 9 / 128 * (p / pc) * (tc / a) * (1 - 6 * (tc / a) ** 2)                                                                    # Berthelot's rule for a real gas
        return a * rise * ((1 + split) * z * R * a / (p * mass) - 1 / np.interp(a, t, rho))

    cp = CAL * (0.360 + 8.82e-4 * c(t) - 1.03e-5 * c(t) ** 2 + 1.77e-7 * c(t) ** 3)                                                        # [2], measured to 294 K
    k = lambda a: 418.4 * (-3.294e-4 + 5.566e-6 * a - 1.144e-8 * a ** 2)                                                                   # [2], through 278, 311 and 344 K
    cond = np.where(t <= 344.26, k(t), k(344.26) + (t - 344.26) * 418.4 * (5.566e-6 - 2 * 1.144e-8 * 344.26))
    mu = 1e-3 * (7.533 - 6.167e-2 * t + 2.055e-4 * t ** 2 - 3.234e-7 * t ** 3 + 1.966e-10 * t ** 4)                                        # [2], 278 to 411 K
    return "Nitrogen tetroxide", t, (rho, pv, latent(t) * 99 * CAL / latent(294.35), cp, cond, mu), (
        "Density measured from 279 to 351 K and known to 378 K [1]. Vapor pressure from 262 to 431 K, heat capacity to 294 K, conductivity from 278 to 344 K, viscosity from 278 to 411 K [2].",
        "The latent heat is measured at 294 K [2]. Elsewhere it follows from the vapor pressure, and it hardly falls, because more and more of the vapor splits into NO2 [6].")


def hydrazine_parts(t):
    rho = 1e3 * (1.23078 - 6.2668e-4 * t - 4.5284e-7 * t ** 2)                                                                             # [3], 273 to 450 K
    seen = [(a, MMHG * 10 ** (8.9288 - 2320.2 / a)) for a in np.arange(275.0, 341.0, 5)] + 5 * [(387.0, ATM)]                              # [4], and the boiling point on which the others agree [3]
    return rho, wagner(t, 653.0, 145 * ATM, seen), watson(t, 10700 * 4.184 / 0.0320453, 298.15, 653.0)                                     # [3], [4]


def hydrazine():
    t = grid(275, 455, 10)
    rho, pv, latent = hydrazine_parts(t)
    pure = lambda a: 0.88415 - 1.3949e-3 * a + 3.0074e-6 * a ** 2                                                                          # [3], 275 to 353 K
    grade = lambda a: 0.29512 + 2.0193e-3 * a - 1.8559e-6 * a ** 2                                                                         # [3], 331 to 464 K, with 2.5% water
    cp = CAL * np.where(t <= 345, pure(t), pure(345) * grade(t) / grade(345))
    k = lambda a: 0.4008 - 1.5493e-4 * a - 4.8625e-7 * a ** 2                                                                              # quoted in [5]
    mu = 1e-3 * 10 ** (3.1788 - 0.015384 * t + 1.5395e-5 * t ** 2)                                                                         # [3], 275 to 450 K
    return "Hydrazine", t, (rho, pv, latent, cp, 0.32 * k(t) / k(293.15), mu), (
        "Density and viscosity measured from the melting point at 274.7 K to 450 K, heat capacity to 464 K [3], vapor pressure to 407 K [3, 4], conductivity at 293 K [5].",
        "Hydrazine can break down explosively when it is hot, above all on metals that speed it up. These are the properties of the liquid while it lasts.")


def udmh_parts(t):
    low = lambda a: 1e3 * (1.06041 - 7.7507e-4 * a - 4.8648e-7 * a ** 2)                                                                   # [3], 212 to 333 K
    high = [(373.15, 707.3), (403.15, 669.3), (433.15, 628.1), (463.15, 581.2)]                                                            # [3], table 2.5-1, brought down from 21 to 25 bar to the vapor pressure
    rho = to_critical(t, 523.0, 275.0, [(a, low(a)) for a in np.arange(216.0, 334.0, 6)] + high)
    cold = [(a, MMHG * 10 ** (6.73578 - 875.89 / a - 140001 / a ** 2)) for a in np.arange(238.0, 270.0, 5)]                                # [3]
    warm = [(a, MMHG * 10 ** (8.2611 - 1807.6 / a)) for a in np.arange(273.0, 391.0, 5)]                                                   # [4]
    hot = [(a, ATM * 10 ** (4.9439 - 1659.84 / a)) for a in np.arange(338.0, 464.0, 5)]                                                    # [3], equation 2.5-2
    return rho, wagner(t, 523.0, 59.0 * ATM, cold + warm + hot), watson(t, 8366 * 4.184 / 0.060102, 298.15, 523.0)                               # [3], [4]


def udmh():
    t = grid(220, 460, 10)
    rho, pv, latent = udmh_parts(t)
    cp = CAL * (0.4071 + 8.838e-4 * t)                                                                                                     # [3], 216 to 344 K
    k = 418.4 * (6.7975e-4 - 1.0187e-6 * t)                                                                                                # [3], 255 to 395 K
    mu = beyond(t, lambda a: -0.25411 - 623.532 / a + 181151.8 / a ** 2, 333.0)                                                            # [3], 218 to 333 K
    return "Unsymmetrical dimethylhydrazine, UDMH", t, (rho, pv, latent, cp, k, mu), (
        "Density measured from 212 to 333 K and at 373 to 463 K, heat capacity to 344 K, conductivity from 255 to 395 K, viscosity to 333 K [3], vapor pressure from 238 to 463 K [3, 4].",)


def mmh():
    t = grid(225, 455, 10)
    low = lambda a: 1e3 * (1.15034 - 9.3949e-4 * a)                                                                                        # [3], 221 to 357 K
    high = [(377, 795), (423, 741), (453, 702), (483, 658), (515, 610), (543, 563)]                                                        # read from figure 2.4-4 of [3]
    rho = to_critical(t, 585.0, 290.0, [(a, low(a)) for a in np.arange(221.0, 358.0, 6)] + high)
    pv = np.where(t < 360.8, MMHG * 10 ** (7.11158 - 1104.571 / t - 152227.6 / t ** 2), ATM * 10 ** (4.5106 - 1355.07 / t - 98237.8 / t ** 2))   # [3]
    cp = CAL * (0.6528 - 1.7284e-5 * t + 5.9142e-7 * t ** 2)                                                                               # [3], figure 2.4-12, 221 to 397 K. The text misprints 3.9142
    k = 418.4 * (3.4025e-4 + 2.200e-6 * t - 4.545e-9 * t ** 2)                                                                             # [3], 256 to 425 K
    mu = beyond(t, lambda a: -7.9944 + 6123.96 / a - 1.7458e6 / a ** 2 + 1.8509e8 / a ** 3, 353.0)                                         # [3], 221 to 353 K
    return "Monomethylhydrazine, MMH", t, (rho, pv, watson(t, 9648 * 4.184 / 0.0460724, 298.15, 585.0), cp, k, mu), (                      # [3]
        "Density measured from 221 to 357 K and less surely to 543 K, vapor pressure to 361 K and at a few points above, heat capacity to 397 K, conductivity from 256 to 425 K, viscosity to 353 K [3].",)


def aerozine():
    t = grid(270, 450, 10)
    line = lambda a: 1e3 * (1.17423 - 9.2417e-4 * a)                                                                                       # [3], 273 to 343 K
    mixed = lambda a: 1 / (0.5 / hydrazine_parts(a)[0] + 0.5 / udmh_parts(a)[0])                                                           # the volumes add [4]
    edge = np.array([343.15])
    rho = np.where(t <= edge, line(t), mixed(t) * line(edge) / mixed(edge))
    pv = np.where(t < 343.13, MMHG * 10 ** (9.55828 - 2820.587 / t + 181627.9 / t ** 2), ATM * 10 ** (5.2379 - 2086.62 / t + 99387.3 / t ** 2))   # [3], 263 to 344 K, and 370 to 518 K
    latent = 0.5 * hydrazine_parts(t)[2] + 0.5 * udmh_parts(t)[2] - 3.75 * CAL                                                             # less the heat that mixing already took [3]
    cp = CAL * (0.51241 + 7.3624e-4 * t)                                                                                                   # [3], 275 to 322 K
    k = 418.4 * (7.1983e-4 + 3.7467e-7 * t - 1.6736e-9 * t ** 2)                                                                           # [3], 283 to 425 K
    mu = beyond(t, lambda a: -0.28445 - 501.489 / a + 166602.5 / a ** 2, 343.0)                                                            # [3], 273 to 343 K
    return "Aerozine-50, half hydrazine and half UDMH by mass", t, (rho, pv, latent, cp, k, mu), (
        "Density and viscosity measured from 273 to 343 K, vapor pressure from 263 to 518 K, heat capacity from 275 to 322 K, conductivity from 283 to 425 K [3].",
        "Vapor pressure is that of the propellant as delivered. A mixture of the pure liquids has 23% less at 293 K, 11% less at 353 K and the same at 390 K [4]. Latent heat is that of boiling the whole mixture away: the first vapor is mostly UDMH.")


LIQUIDS = {"tetroxide": tetroxide, "hydrazine": hydrazine, "mmh": mmh, "udmh": udmh, "aerozine50": aerozine}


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
