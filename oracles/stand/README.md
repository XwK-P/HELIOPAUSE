# Tables for the Stand

Numbers that [document 02](../../docs/simulation/02-propulsion.md) reads instead of computing: what burning propellants turn into (PRP-M1) and how the liquids behave (PRP-M17). Two scripts make every file here. Don't edit a file by hand: change its script and run it again.

| Files | What | Made by |
|---|---|---|
| `combustion/<pair>.csv` | Hot gas in the chamber, in the nozzle and at its exit, for seven pairs of propellants | `make_combustion.py` |
| `combustion/peroxide.csv` | Gas from hydrogen peroxide on a catalyst, 70% to 100% strong | the same |
| `liquids/<liquid>.csv` | Density, vapor pressure, latent heat, heat capacity, conductivity and viscosity of nine liquids | `make_liquids.py` |

## Reading a file

Lines that start with `#` are notes, and numbers in brackets there are the sources listed below. Each `axis` line then gives a name, the number of points, `linear` or `log`, and the two ends. Points are evenly spaced, in the logarithm if it says `log`. Compute them from the ends, because the file doesn't list them.

After a line such as `[chamber]` come the column names and the rows. A block uses as many of the axes, in order, as its number of rows needs, and the last axis changes fastest. So `[chamber]` has 37 × 9 rows, and `[nozzle]` and `[exhaust]` have 37 × 9 × 16.

Between the points, use the four-point cubic of PRP-M1 along each axis. For axis points numbered 0 to n − 1 and a position u among them, take i as the whole part of u, held between 1 and n − 3, and t = u − i. The value is the sum of points i − 1, i, i + 1 and i + 2 with the weights

−t(t − 1)(t − 2)/6,  (t + 1)(t − 1)(t − 2)/2,  −(t + 1)t(t − 2)/2,  (t + 1)t(t − 1)/6.

For the liquids, interpolate the logarithm of vapor pressure and of viscosity. Outside the ends, hold the edge and raise the "table range" flag.

Units stand in the column names. In the combustion files:

| Name | Meaning |
|---|---|
| `mixture_ratio` | Oxidizer to fuel, by mass |
| `area_ratio` | Nozzle exit to throat |
| `[chamber]` | All values at rest in the chamber |
| `gamma_s` | Isentropic exponent d ln p / d ln ρ of a gas that stays in equilibrium. It isn't the ratio of the heat capacities |
| `cstar` | Characteristic velocity: chamber pressure × throat area / mass flow |
| `cp_frozen`, `cp_equilibrium` | Heat capacity at fixed composition, and with the composition shifting |
| `cf_vacuum` | Vacuum thrust / (chamber pressure × throat area), exit pressure included. Vacuum impulse is `cstar` × `cf_vacuum`, over 9.80665 for seconds |
| `frozen_over_shifting_I` | Vacuum impulse of a gas that keeps its chamber composition, over that of the flow in equilibrium |
| `ln_pe_over_pc` | Logarithm of exit pressure over chamber pressure |
| `mach_exit` | Exit speed over the exit's equilibrium speed of sound |
| `[exhaust]` | Isentropic exponent, molar mass and mole fractions (`x_`) at the exit. A gas has a column if it reaches 0.5% somewhere in the file. The cubic can dip to −0.001 beside a kink, so hold mole fractions at 0 |

## Combustion

The numbers are those of NASA's CEA program, version 3.3.4: an infinitely wide chamber, and a flow that stays in chemical equilibrium. Soot, water drops and ice are left out of the products, because they form more slowly than the gas leaves. That matters at the cold end: in very large nozzles running rich, real steam would condense and give back some heat.

CEA 3.3.4 gives no area ratio for frozen flow, so the script expands that gas itself, with CEA's heat capacities.

How far the interpolated files can differ from CEA:

| Column | 99% of states | Worst |
|---|---|---|
| Chamber temperature | 0.04% | 0.44% |
| Molar mass, `gamma_s`, sound speed, viscosity, frozen heat capacity in the chamber | 0.05% | 0.31% |
| Equilibrium heat capacity | 0.6% | 3.7% |
| `cstar`; vacuum impulse | 0.03%; 0.02% | 0.20%; 0.19% |
| `frozen_over_shifting_I` | 0.03% | 0.21% |
| Exit pressure and temperature | 0.23% | 2.3% |
| Exit Mach number | 0.14% | 1.4% |
| Exit `gamma_s` | 0.23% | 2.7% |
| Exit molar mass; mole fractions | 0.04%; 0.001 | 0.23%; 0.006 |

The middle column holds for 84,000 states spread evenly over the seven files. To find the worst ones, we tried 168,000 more in the two places where the gas changes fastest: the lowest mixture ratios, where soot would form, and exactly enough oxygen. Most of the worst ones lie in kerosene near a mixture ratio of 1.18, the others in Aerozine-50 at 2.249. The worst `gamma_s` at the exit is kerosene's at 1 bar and an area ratio of 2.1.

The peroxide file has one axis, the strength in percent by mass, and one block, `[gas]`. The gas is steam and oxygen only: `steam_mass_share` is the steam, and the rest is oxygen. It doesn't react further, so it has one heat capacity, `cp_J_kgK`, and its `gamma_s` is also the ratio of its heat capacities. The file adds the heat that peroxide and water gave off when they were mixed [6]. Without it, 76% peroxide would come out 20 K too hot. The heat from mixing ethanol and water is left out of the alcohol file. By a rough estimate it would lower `cstar` by a few hundredths of a percent.

Hybrid motors that burn rubber with oxygen have no table yet, because the composition of the rubber isn't settled (PRP-M15).

## Liquids

The first column of each file is density at the liquid's own vapor pressure, or at 1 atm if that is higher. The alcohol above 333 K is an exception: there it follows a mixing rule at 50 bar, raised by the 1.8% that the measurement at 333 K and 1 atm asks for. At 50 bar the real liquid would be 0.6% denser than the file. At its own vapor pressure it would be 0.8% less dense at 433 K and 1.5% at 480 K.

| Liquid | Measured | Continued by us | Trust |
|---|---|---|---|
| RP-1 | Density 270 to 470 K and viscosity 293 to 373 K [2]; conductivity 303 to 648 K [3]; heat capacity 294 to 634 K [5] | Density above 470 K through three densities of [3], raised by 0.9%, the difference between the two samples at 450 K. Vapor pressure through three points [4]. Latent heat from one value [11] by Watson's rule | Density 1%, heat capacity 4%, conductivity 3%, latent heat 15%. Viscosity 5% from 313 to 373 K, 10% colder and 20% hotter: see below. Vapor pressure 40% near boiling and a factor of 2 to 3 below 400 K: Aerojet's sheet, quoted by [4], puts the boiling point at 490 K, not 476 K. We follow NIST's program |
| Peroxide 98%, 90%, 76% | Density 273 to 466 K, vapor pressure 273 to 363 K, viscosity of 98% to 358 K and of 70% to about 335 K, heat capacity to 400 K, conductivity of 98% at 273 and 298 K [6] | Conductivity along the handbook's own estimate, and viscosity along its dashed curves to 393 K. Latent heat from its value at 298 K by Watson's rule. The viscosities of 90% and 76% are interpolated between 98% and 70%, and the vapor pressure, latent heat and heat capacity of 76% between the handbook's 75% and 90% | Density 0.3%, vapor pressure 5% and 10% above 363 K, heat capacity 2%, viscosity 5% where measured and 15% beyond, conductivity 10%, latent heat 4% |
| Ethanol 75% | Density 293 to 333 K [7]; viscosity 273 to 333 K [8]. Heat capacity and conductivity from the correlation of [7], made from other mixtures between 288 and 308 K | Mixing rules on pure ethanol and water at 50 bar [1], corrected by what the measurements showed. Vapor pressure with van Laar's coefficients [9], whose logarithms are taken to go as 1/T because that fits the measurements [10] | From 293 to 333 K: density 0.3%, conductivity 3%, heat capacity and viscosity 6%. Vapor pressure 3% from 309 to 424 K. Beyond: density 2%, heat capacity 8%, conductivity 10%, viscosity 25%, vapor pressure 5% |
| Oxygen, hydrogen (all para), methane, nitrogen | Reference equations in CoolProp [1] | | Density and vapor pressure 0.5%, latent heat 1%, heat capacity 2%, viscosity 5%, conductivity 6%. Near freezing the errors may be larger: see below |

RP-1 varies from batch to batch by about 1% in density and 10% in viscosity. NIST measured four samples at 313 K [3]. The file is 5% above the first, whose composition NIST found unusual, and 2 to 3% below the other three. Only the first was measured colder than 298 K, and there the file is 8 to 10% high, from 273 down to 243 K.

Near freezing, our sources for the pure liquids disagree. Compared with the surveys that document 02 lists as sources 68 to 72, these values of the files are higher:

| Liquid | Value | Higher by |
|---|---|---|
| Hydrogen | Conductivity | 18% at 14 K, 10% at 15 K, 6% at 16 K |
| Hydrogen | Heat capacity | 8% at 14 K, 6% at 15 K, 4% at 16 K |
| Oxygen | Viscosity | 21% at 56 K, 14% at 60 K, 8% at 64 K, 4% at 68 K |
| Nitrogen | Conductivity | 10% at 70 K, 8% at 75 K, 6% at 80 K |
| Nitrogen | Viscosity | 7% at 70 K, 6% at 75 K, 5% at 80 K |

We can't tell which side is right, because the surveys disagree too. At 75 K the file agrees with the viscosity of oxygen in source 68, which PRP-V33 uses, but it is 8% above source 72. From 80 to 126 K it is within 4% of both. In warmer oxygen it agrees with source 72 and falls below source 68, by 16% at 144 K. PRP-V33 judges hydrogen from 16 K, oxygen from 70 K and nitrogen from 80 K.

RP-1 breaks down when hot: half of it in 167 min at 648 K, 30 min at 698 K and 11 min at 773 K [3]. Its file ends at 600 K.

Under a pressure p in Pa, divide the density of RP-1 by 1 − 0.07963578 ln((p + B)/(p₀ + B)), where p₀ is its vapor pressure, or 101,325 if that is higher. Up to 470 K, B = 10⁶ (320.02684 − 285.51955 r + 66.06879 r²) with r = T/273.15 [2]. Above, B = 10⁶ (24.3523 − 0.2509 d + 0.000635 d²) with d = T − 470, which we fitted to 27 densities of [3] within 0.8%. Conductivity rises by the density ratio to the power 2.9 at 300 K, 2.8 at 400 K, 2.2 at 500 K and 1.9 at 550 K, taken from [3].

Peroxide decomposes faster as it warms. Its file says what the liquid is like while it lasts.

Nitrogen tetroxide and the hydrazines are in [oracles/orbit](../orbit/README.md#liquids), in the same format. Only spacecraft engines need them, from the milestone "Orbit and return" on.

## Sources

1. CoolProp 8.1.0, Python package, run for this.
2. Outcalt, Laesecke and Brumback, *Thermophysical properties measurements of rocket propellants RP-1 and RP-2*, Journal of Propulsion and Power 25(5), 2009, [copy](https://typeset.io/pdf/thermophysical-properties-measurements-of-rocket-propellants-3vq015ydib.pdf). Tables 2 and 4, equations 3 to 5 and 8. The minus signs of equation 8 are missing in the copy; only one choice of signs reproduces its table 4, within 0.2%.
3. Magee and others, *Thermophysical properties measurements and models for rocket propellant RP-1: phase I*, NISTIR 6646, 2007, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6646.pdf). Table 10, values corrected for radiation, averaged over each group of points.
4. RocketProps, [page on RP-1](https://rocketprops.readthedocs.io/en/latest/rp1_prop.html): the reference points it quotes from NIST's REFPROP program (64 Pa at 293.15 K, boiling at 475.64 K, critical point at 664 K and 1.861 MPa). The page also shows Aerojet's data sheet.
5. Abdulagatov and Azizov, *Heat capacity of rocket propellant (RP-1 fuel) at high temperatures and high pressures*, Fuel 90, 2011, [copy](https://www.academia.edu/19547413/Heat_capacity_of_rocket_propellant_RP_1_fuel_at_high_temperatures_and_high_pressures). Table 3.
6. Rocketdyne, *Hydrogen Peroxide Handbook*, AFRPL-TR-67-144, 1967, [copy](https://archive.org/details/DTIC_AD0819081). Sections 2.2.2 to 2.2.4, tables 2.1 and 2.3 to 2.8, figures 2.19 and 2.21.
7. Keller, Wlokas, Kohns and Hasse, source 46 of [document 02](../../docs/simulation/02-propulsion.md#11-sources).
8. *Alcohol properties*, source 47 of document 02.
9. Van Laar's coefficients for ethanol and water at 1 atm, 1.6798 and 0.9227, as [Wikipedia](https://en.wikipedia.org/wiki/Van_Laar_equation) quotes them from *Perry's Chemical Engineers' Handbook*.
10. Measured vapor pressure of ethanol and water from NIST's ThermoML archive, source 57 of document 02.
11. Xu, Wang and Billingsley, source 66 of document 02.

## Making them again

```
python -m venv v && v/bin/pip install cea==3.3.4 CoolProp==8.1.0 numpy scipy
v/bin/python make_combustion.py
v/bin/python make_liquids.py
```

Both take under a minute. [check_02_propulsion.py](../../docs/simulation/checks/check_02_propulsion.py) then compares the files with its own combustion solver, and with measurements and other models that the scripts didn't use (PRP-V32 to V34). They judge every column of the combustion files, and most of the liquid files. They test the files at some hundreds of points, so they find a wrong column, but most likely not a single wrong number. Making the files again finds that. No second source was found for the vapor pressure and latent heat of RP-1, the conductivity of peroxide and the heat capacity of the alcohol, so nothing judges those four. For peroxide's vapor pressure only the 90% file is judged. Three vapor pressures of alcohol are marked as fits, because they were in view when the mixing rule was chosen. The programs' licenses (Apache 2.0 for CEA, MIT for CoolProp) allow sharing what they compute, and the published values are cited above.
