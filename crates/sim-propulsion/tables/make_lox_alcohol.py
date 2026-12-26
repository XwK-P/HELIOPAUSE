"""Builds lox_alcohol.bin, the combustion table of PRP-M1 for liquid oxygen and 75% ethyl alcohol.

It covers only what early alcohol engines need: mixture ratio 0.5 to 2.3 (37 points), chamber pressure
1 to 60 bar (7 points, even in the logarithm) and area ratio 1.5 to 6 (6 points, even in the logarithm).
The equilibrium solver is the design script's own.

Run: python make_lox_alcohol.py <docs/simulation/checks/check_02_propulsion.py> lox_alcohol.bin
Also prints values at points between the nodes, which the crate's tests compare with.
"""
import sys
import types
import numpy as np

source = open(sys.argv[1]).read().removesuffix('main()\n')
prp = types.ModuleType('prp')
exec(compile(source, sys.argv[1], 'exec'), prp.__dict__)
FUEL, OX = prp.Table.PAIRS['LOX/ethanol 75%'][:2]


def solve(mr, pc, eps):
    r = prp.rocket(FUEL, OX, mr, pc, eps, True)
    c, e = r['c'], r['e']
    chamber = [c['T'], c['M'], c['cpf'], r['cstar'], c['gs']]
    nozzle = [r['cfv'], r['ivac_fr']/r['ivac'], np.log(r['pepc']), r['Me'], e['T']/c['T'], e['M'], e['gs']]
    return np.stack(chamber), np.stack(nozzle)


mr = np.linspace(.5, 2.3, 37); lp = np.linspace(0., np.log(60.), 7); le = np.linspace(np.log(1.5), np.log(6.), 6)
g = np.meshgrid(mr, np.exp(lp), np.exp(le), indexing='ij')
chamber, nozzle = solve(*(x.ravel() for x in g))
chamber = np.moveaxis(chamber.reshape(5, 37, 7, 6)[..., 0], 0, -1)
nozzle = np.moveaxis(nozzle.reshape(7, 37, 7, 6), 0, -1)
np.concatenate([chamber.ravel(), nozzle.ravel()]).astype('<f8').tofile(sys.argv[2])
for p in ((1.324, 21.93, 3.61), (.807, 21.93, 3.61), (1.475, 7.3, 2.2), (.93, 1.7, 3.6), (2.12, 33., 5.1)):
    c, n = solve(*(np.array([x]) for x in p))
    print(p, [float(f'{x:.6g}') for x in c[:, 0]], [float(f'{x:.6g}') for x in n[:, 0]])
