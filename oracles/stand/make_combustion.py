"""Make the combustion tables of PRP-M1 (docs/simulation/02-propulsion.md) with NASA's CEA program.

    pip install cea==3.3.4 numpy scipy
    python make_combustion.py [pair ...]        all pairs when none is named; about 5 s for each

Each pair gives one text file in combustion/, and peroxide.csv there holds the gas that hydrogen peroxide of any strength
turns into on a catalyst. README.md says how to read them. The numbers are the program's own, for an
infinite-area combustor in shifting equilibrium, except the frozen flow: version 3.3.4 returns no area ratio for it, so
it is expanded here from the chamber's composition with the program's own heat capacities.
"""
import os
import sys
import warnings

import numpy as np
from scipy.interpolate import CubicSpline

import cea

warnings.simplefilter("ignore")
cea.set_log_level(cea.LOG_NONE)

G0, R = 9.80665, 8.314462618
N = (37, 9, 16)                                 # mixture ratios, chamber pressures, area ratios
PC, EPS = (1.0, 400.0), (1.5, 400.0)            # ends of the last two axes, both evenly spaced in the logarithm
# Condensed carbon takes longer to form than the gas spends in the nozzle, and so do drops and ice.
OMIT = ["C(gr)", "H2O(L)", "H2O(cr)"]
O2, NTO = ("O2(L)", 90.17), ("N2O4(L)", 298.15)
# file name: title, fuels with mass share and temperature in K, oxidizer, range of mixture ratio
PAIRS = {
    "lox-ethanol75": ("Oxygen and 75% ethanol with 25% water by mass", [("C2H5OH(L)", 0.75, 298.15), ("H2O(L)", 0.25, 298.15)], O2, (0.7, 2.0)),
    "lox-rp1": ("Oxygen and RP-1", [("RP-1", 1.0, 298.15)], O2, (1.15, 3.8)),
    "lox-lch4": ("Oxygen and methane", [("CH4(L)", 1.0, 111.643)], O2, (1.4, 4.8)),
    "lox-lh2": ("Oxygen and hydrogen", [("H2(L)", 1.0, 20.27)], O2, (2.0, 8.0)),
    "nto-mmh": ("Nitrogen tetroxide and MMH", [("CH6N2(L)", 1.0, 298.15)], NTO, (0.8, 3.6)),
    "nto-udmh": ("Nitrogen tetroxide and UDMH", [("C2H8N2(L),UDMH", 1.0, 298.15)], NTO, (0.8, 3.6)),
    "nto-a50": ("Nitrogen tetroxide and Aerozine-50", [("C2H8N2(L),UDMH", 0.5, 298.15), ("N2H4(L)", 0.5, 298.15)], NTO, (0.8, 3.6)),
}
CHAMBER = ("T_K", "molar_mass_g_mol", "gamma_s", "cstar_m_s", "cp_frozen_J_kgK", "cp_equilibrium_J_kgK", "sound_speed_m_s", "viscosity_uPa_s")
NOZZLE = ("cf_vacuum", "frozen_over_shifting_I", "ln_pe_over_pc", "mach_exit", "T_exit_over_T_chamber")
# Gas at the exit: isentropic exponent, molar mass, then the mole fraction of every species that reaches 0.5% somewhere.
EXHAUST, SPECIES = ("gamma_s_exit", "molar_mass_exit_g_mol"), ("H2O", "CO2", "CO", "H2", "N2", "O2", "OH", "H", "O", "NO", "CH4")

PEROXIDE = ("T_K", "molar_mass_g_mol", "gamma_s", "cstar_m_s", "cp_J_kgK", "sound_speed_m_s", "viscosity_uPa_s", "steam_mass_share")
# Heat given off when peroxide and water are mixed, cal per g of solution, against percent peroxide by mass: Rocketdyne's
# Hydrogen Peroxide Handbook, table 2.1. The program knows only the two pure liquids.
MIXING = ((70, 75, 90, 95, 98, 100), (9.0, 8.15, 4.3, 2.4, 1.0, 0.0))


class Pair:
    def __init__(self, key):
        self.title, fuels, (ox, t_ox), self.mr = PAIRS[key]
        self.names = [f[0] for f in fuels] + [ox]
        self.temps = np.array([f[2] for f in fuels] + [t_ox])
        self.fuel = np.array([f[1] for f in fuels] + [0.0])
        self.oxid = np.array([0.0] * len(fuels) + [1.0])
        self.reac = cea.Mixture(self.names)
        self.prod = cea.Mixture(self.names, products_from_reactants=True, omit=OMIT)
        self.solver = cea.RocketSolver(self.prod, reactants=self.reac, transport=True)
        self.species = {}

    def solve(self, mr, pc, eps):
        w = self.reac.of_ratio_to_weights(self.oxid, self.fuel, mr)
        hc = self.reac.calc_property(cea.ENTHALPY, w, self.temps) / cea.R
        s = cea.RocketSolution(self.solver)
        self.solver.solve(s, w, pc, supar=[float(e) for e in eps], hc=hc, iac=True)
        if not s.converged or s.num_pts != len(eps) + 2:
            raise RuntimeError(f"no solution at mixture ratio {mr}, {pc} bar")
        return s

    def curve(self, name):
        """Heat capacity in J/(kg K) of one gas against the logarithm of temperature, and its two integrals."""
        if name not in self.species:
            t, m = np.linspace(60.0, 4600.0, 909), cea.Mixture([name])
            one = np.array([1.0])
            h = [m.calc_property(cea.ENTHALPY, one, np.array([x])) for x in t]
            s = [1e3 * m.calc_property(cea.ENTROPY, one, np.array([x]), 1.0) for x in t]     # the program gives kJ/(kg K)
            self.species[name] = np.array([h, s])
            self.t = t
        return self.species[name]

    def frozen(self, s, pc, eps):
        """Vacuum impulse in m/s of a flow that keeps the chamber's composition, at each area ratio."""
        mass = {k: v[0] for k, v in s.mass_fractions.items() if v[0] > 1e-9}
        tot = sum(mass.values())
        h, ent = sum(self.curve(k) * (v / tot) for k, v in mass.items())
        tc, rg = s.T[0], R / (s.M[0] * 1e-3)
        fh, fs = CubicSpline(self.t, h), CubicSpline(self.t, ent)
        # at fixed composition ln(p/pc) = (s(T) - s(Tc))/R: walk down in temperature, then read off the area
        t = np.exp(np.linspace(np.log(tc), np.log(max(61.0, 0.02 * tc)), 6000))[1:]
        lp = (fs(t) - fs(tc)) / rg
        u = np.sqrt(2 * (fh(tc) - fh(t)))
        flux = np.exp(lp) * pc * 1e5 / (rg * t) * u
        k = int(flux.argmax())
        c = CubicSpline(t[k - 3:k + 4][::-1], flux[k - 3:k + 4][::-1])
        root = [x for x in c.derivative().roots(extrapolate=False)]
        peak = float(c(root[0])) if root else flux[k]
        lnar = np.log(peak / flux[k + 5:])
        good = np.concatenate([[True], np.diff(lnar) > 0])
        out = CubicSpline(lnar[good], np.stack([lp[k + 5:][good], u[k + 5:][good]]).T)(np.log(eps))
        pe, ue = np.exp(out[:, 0]) * pc * 1e5, out[:, 1]
        return ue + pe * eps / peak


def table(key):
    p = Pair(key)
    ax = np.linspace(*p.mr, N[0]), np.exp(np.linspace(*np.log(PC), N[1])), np.exp(np.linspace(*np.log(EPS), N[2]))
    ch, nz, ex = np.zeros((N[0], N[1], 8)), np.zeros((*N, 5)), np.zeros((*N, 2 + len(SPECIES)))
    for i, mr in enumerate(ax[0]):
        for j, pc in enumerate(ax[1]):
            s = p.solve(mr, pc, ax[2])
            cs, iv = s.c_star[1], s.Isp_vacuum[2:]
            ch[i, j] = s.T[0], s.M[0], s.gamma_s[0], cs, s.cp_fr[0] * 1e3, s.cp_eq[0] * 1e3, s.sonic_velocity[0], s.viscosity[0] * 100
            nz[i, j] = np.stack([iv / cs, p.frozen(s, pc, ax[2]) / iv, np.log(s.P[2:] / s.P[0]), s.Mach[2:], s.T[2:] / s.T[0]]).T
            x = [np.asarray(s.mole_fractions[k])[2:] if k in s.mole_fractions else np.zeros(N[2]) for k in SPECIES]
            ex[i, j] = np.stack([s.gamma_s[2:], s.M[2:], *x]).T
    if not all(np.isfinite(a).all() for a in (ch, nz, ex)):
        raise RuntimeError(f"{key}: CEA gave no value somewhere")
    if ex[..., 2:].sum(-1).min() < 0.997:
        raise RuntimeError(f"{key}: a species is missing from the exhaust")
    return p, ax, ch, nz, ex


def write(key, path):
    p, ax, ch, nz, ex = table(key)
    keep = [k for k, s in enumerate(SPECIES) if ex[..., 2 + k].max() >= 0.005]
    f = lambda v: format(float(v), ".6g")
    with open(path, "w", encoding="utf-8", newline="\n") as o:
        o.write(f"# {p.title}. Combustion table of PRP-M1, made by make_combustion.py with NASA CEA {cea.__version__}.\n")
        o.write(f"# Reactants: {', '.join(f'{n} at {t:g} K' for n, t in zip(p.names, p.temps))}. Left out of the products: {', '.join(OMIT)}.\n")
        for name, how, a in zip(("mixture_ratio", "chamber_pressure_bar", "area_ratio"), ("linear", "log", "log"), ax):
            o.write(f"axis,{name},{len(a)},{how},{a[0]:g},{a[-1]:g}\n")
        o.write(f"[chamber]\n{','.join(CHAMBER)}\n")
        for row in ch.reshape(-1, 8):
            o.write(",".join(map(f, row)) + "\n")
        o.write(f"[nozzle]\n{','.join(NOZZLE)}\n")
        for row in nz.reshape(-1, 5):
            o.write(",".join(map(f, row)) + "\n")
        o.write(f"[exhaust]\n{','.join([*EXHAUST, *('x_' + SPECIES[k] for k in keep)])}\n")
        for row in ex.reshape(-1, ex.shape[-1]):
            o.write(",".join([f"{row[0]:.4f}", f"{row[1]:.4f}", *(f"{row[2 + k]:.4f}".replace("0.0000", "0") for k in keep)]) + "\n")


def write_peroxide(path):
    """Complete decomposition into steam and oxygen at 25 C and 30 bar. Pressure hardly matters, because the steam is kept dry."""
    names, strength = ["H2O2(L)", "H2O(L)"], np.linspace(70.0, 100.0, 13)
    reac, prod = cea.Mixture(names), cea.Mixture(names, products_from_reactants=True, omit=["H2O(L)", "H2O(cr)"])
    solver = cea.RocketSolver(prod, reactants=reac, transport=True)
    f = lambda v: format(float(v), ".6g")
    with open(path, "w", encoding="utf-8", newline="\n") as o:
        o.write(f"# Hydrogen peroxide decomposed on a catalyst, the rest of the liquid water. Made by make_combustion.py with NASA CEA {cea.__version__}.\n")
        o.write("# Liquid at 298.15 K, 30 bar, with the heat of mixing. The gas keeps its composition as it expands, and its steam stays dry.\n")
        o.write(f"axis,peroxide_percent_by_mass,{len(strength)},linear,70,100\n[gas]\n{','.join(PEROXIDE)}\n")
        for x in strength:
            w = np.array([x / 100, 1 - x / 100])
            h = reac.calc_property(cea.ENTHALPY, w, np.array([298.15, 298.15])) - 4184 * np.interp(x, *MIXING)
            s = cea.RocketSolution(solver)
            solver.solve(s, w, 30.0, supar=[2.0], hc=h / cea.R, iac=True)
            if not s.converged:
                raise RuntimeError(f"no solution at {x}%")
            row = s.T[0], s.M[0], s.gamma_s[0], s.c_star[1], s.cp_fr[0] * 1e3, s.sonic_velocity[0], s.viscosity[0] * 100, s.mass_fractions["H2O"][0]
            if not np.isfinite(row).all():
                raise RuntimeError(f"CEA gave no value at {x}%")
            o.write(",".join(map(f, row)) + "\n")


if __name__ == "__main__":
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "combustion")
    os.makedirs(here, exist_ok=True)
    for k in sys.argv[1:] or PAIRS:
        write(k, os.path.join(here, k + ".csv"))
        print(k)
    if len(sys.argv) == 1:
        write_peroxide(os.path.join(here, "peroxide.csv"))
