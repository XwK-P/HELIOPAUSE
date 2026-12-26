# Tables for the Stand

Numbers that [document 02](../../docs/simulation/02-propulsion.md) reads instead of computing: what burning propellants turn into (PRP-M1) and how the liquids behave (PRP-M17). Two scripts make every file here. Don't edit a file by hand: change its script and run it again.

| Files | What | Made by |
|---|---|---|
| `combustion/<pair>.csv` | Hot gas in the chamber and nozzle, for seven pairs of propellants | `make_combustion.py` |
| `combustion/peroxide.csv` | Gas from hydrogen peroxide on a catalyst, 70% to 100% strong | the same |
| `liquids/<liquid>.csv` | Density, vapor pressure, latent heat, heat capacity, conductivity and viscosity of nine liquids | `make_liquids.py` |

## Reading a file

Lines that start with `#` are notes, and numbers in brackets there are the sources listed below. Each `axis` line then gives a name, the number of points, `linear` or `log`, and the two ends. Points are evenly spaced, in the logarithm if it says `log`. Compute them from the ends, because the file doesn't list them.

After a line such as `[chamber]` come the column names and the rows. A block uses as many of the axes, in order, as its number of rows needs, and the last axis changes fastest. So `[chamber]` has 37 × 9 rows and `[nozzle]` 37 × 9 × 16.

Between the points, use the four-point cubic of PRP-M1 along each axis. Interpolate the logarithm of vapor pressure and of viscosity. Outside the ends, hold the edge and raise the "table range" flag. Units stand in the column names. `cp` is heat capacity, `cf` thrust coefficient, `pe` and `pc` exit and chamber pressure.

## Combustion

The numbers are those of NASA's CEA program, version 3.3.4: an infinitely wide chamber, and a flow that stays in chemical equilibrium. Soot, water drops and ice are left out of the products, because they form more slowly than the gas leaves. That matters at the cold end: in very large nozzles running rich, real steam would condense and give back some heat.

`frozen_over_shifting_I` is the vacuum impulse of a gas that keeps its chamber composition, over that of the flow in equilibrium. CEA 3.3.4 gives no area ratio for frozen flow, so the script expands that gas itself, with CEA's heat capacities.

The peroxide file adds the heat that peroxide and water gave off when they were mixed [6]. Without it, 76% peroxide would come out 20 K too hot.

Hybrid motors that burn rubber with oxygen have no table yet, because the composition of the rubber isn't settled (PRP-M15).

## Liquids

The first column of each file is density at the liquid's own vapor pressure, or at 1 atm if that is higher.

| Liquid | Measured | Continued by us | Trust |
|---|---|---|---|
| RP-1 | Density 270 to 470 K and viscosity 293 to 373 K [2]; conductivity 303 to 648 K [3]; heat capacity 294 to 634 K [5] | Density above 470 K through three densities of [3], raised by 0.9%, the difference between the two samples at 450 K. Vapor pressure through three points [4]. Latent heat from one value [4] by Watson's rule | Density 1%, heat capacity 3%, conductivity 3%, viscosity 5% where measured and 20% beyond, latent heat 10%. Vapor pressure is good to 15% near boiling and to a factor of 2 at room temperature, where it is under a thousandth of an atmosphere |
| Peroxide 98%, 90%, 76% | Density 273 to 466 K, vapor pressure 273 to 363 K, viscosity of 98% and 70% to about 390 K, heat capacity to 400 K, conductivity of 98% at 273 and 298 K [6] | Conductivity along the handbook's own estimate. Latent heat from its value at 298 K by Watson's rule. 76% lies between the handbook's 75% and 90% | Density 0.3%, vapor pressure 5% and 10% above 363 K, heat capacity 2%, viscosity 5%, conductivity 10%, latent heat 3% |
| Ethanol 75% | Density, heat capacity and conductivity 293 to 333 K [7]; viscosity 273 to 333 K [8] | Mixing rules on pure ethanol and water at 50 bar [1], corrected by what the measurements showed. Vapor pressure with van Laar's coefficients [9], whose logarithms are taken to go as 1/T because that fits the measurements [10] | 1 to 2% where measured, and 3% for vapor pressure from 309 to 424 K. Beyond: density 2%, heat capacity 8%, conductivity 10%, viscosity 25%, vapor pressure 5% |
| Oxygen, hydrogen (all para), methane, nitrogen | Reference equations in CoolProp [1] | | Better than 1%, viscosity and conductivity 5% |

RP-1 varies from batch to batch by about 1% in density. It breaks down within minutes above 600 K, where its file ends. Under pressure its density rises by the formula in the file's header, and its conductivity by the density ratio to the power 2.9 at 300 K, 2.8 at 400 K, 2.2 at 500 K and 1.9 at 550 K, taken from [3].

Peroxide decomposes faster as it warms. Its file says what the liquid is like while it lasts.

Nitrogen tetroxide and the hydrazines have no curves yet. Only spacecraft engines need them, from the milestone "Orbit and return" on.

## Sources

1. CoolProp 8.1.0, Python package, run for this.
2. Outcalt, Laesecke and Brumback, *Thermophysical properties measurements of rocket propellants RP-1 and RP-2*, Journal of Propulsion and Power 25(5), 2009, [copy](https://typeset.io/pdf/thermophysical-properties-measurements-of-rocket-propellants-3vq015ydib.pdf). Tables 2 and 4, equations 3 to 5 and 8. The minus signs of equation 8 are missing in the copy; only one choice of signs reproduces its table 4, within 0.2%.
3. Magee and others, *Thermophysical properties measurements and models for rocket propellant RP-1: phase I*, NISTIR 6646, 2007, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6646.pdf). Table 10, values corrected for radiation, averaged over each group of points.
4. RocketProps, [page on RP-1](https://rocketprops.readthedocs.io/en/latest/rp1_prop.html): the reference points it quotes from NIST's REFPROP program (64 Pa at 293.15 K, boiling at 475.64 K, critical point at 664 K and 1.861 MPa) and from Aerojet (latent heat of 125 Btu/lb at 68 °F).
5. Abdulagatov and Azizov, *Heat capacity of rocket propellant (RP-1 fuel) at high temperatures and high pressures*, Fuel 90, 2011, [copy](https://www.academia.edu/19547413/Heat_capacity_of_rocket_propellant_RP_1_fuel_at_high_temperatures_and_high_pressures). Table 3.
6. Rocketdyne, *Hydrogen Peroxide Handbook*, AFRPL-TR-67-144, 1967, [copy](https://archive.org/details/DTIC_AD0819081). Sections 2.2.2 and 2.2.3, tables 2.1 and 2.3 to 2.8, figures 2.19 and 2.21.
7. Keller, Wlokas, Kohns and Hasse, source 46 of [document 02](../../docs/simulation/02-propulsion.md#11-sources).
8. *Alcohol properties*, source 47 of document 02.
9. Van Laar's coefficients for ethanol and water at 1 atm, 1.6798 and 0.9227, as [Wikipedia](https://en.wikipedia.org/wiki/Van_Laar_equation) quotes them from *Perry's Chemical Engineers' Handbook*.
10. Measured vapor pressure of ethanol and water from NIST's ThermoML archive, source 57 of document 02.

## Making them again

```
python -m venv v && v/bin/pip install cea==3.3.4 CoolProp==8.1.0 numpy scipy
v/bin/python make_combustion.py
v/bin/python make_liquids.py
```

Both take under a minute. [check_02_propulsion.py](../../docs/simulation/checks/check_02_propulsion.py) then compares the files with its own combustion solver and with measurements that the scripts didn't use (PRP-V32 to V34). The programs' licenses (Apache 2.0 for CEA, MIT for CoolProp) allow sharing what they compute, and the published values are cited above.
