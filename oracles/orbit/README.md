# Tables for orbit and return

Liquids that spacecraft engines burn, and measurements that the physics of an orbital flight is checked against. Documents [01](../../docs/simulation/01-orbital-mechanics.md), [02](../../docs/simulation/02-propulsion.md) and [04](../../docs/simulation/04-aerodynamics-atmospheres-entry.md) say what the game does with them.

| File | What | Read by the game | Used in |
|---|---|---|---|
| `liquids/<liquid>.csv` | Density, vapor pressure, latent heat, heat capacity, conductivity and viscosity of nitrogen tetroxide, hydrazine, MMH, UDMH and Aerozine-50 | Yes | PRP-M17, PRP-V33 |
| `rl10_transients.csv` | Chamber pressure of a hydrogen engine while it starts and stops, on a stand and in space | No, a check | PRP-M7, PRP-V16 |
| `rl10_start_times.csv` | How long nine starts of that engine took | No, a check | PRP-M7 |
| `hydrogen_tank.csv` | Pressure in a closed tank of liquid hydrogen over hours and days | No, a check | PRP-M17, PRP-V18 |
| `hydrogen_tank_rates.csv` | How fast it rises once the rise is steady | No, a check | PRP-M17, PRP-V18 |
| `station_height.csv` | Three spans of 25 to 30 days in which the Space Station sank without an engine raising it | No, a check | ORB-V29, AER-V32 |

"Read by the game" means through a table of its own. The game never opens this folder while it runs. Whoever builds a model makes its table from the file here, and a test compares the two.

`make_liquids.py` makes the liquids and `make_station.py` the heights. Don't edit those files by hand: change the script and run it again. The other four files are read by eye from two reports of NASA and a paper.

## Reading a file

Lines that start with `#` are notes, and numbers in brackets there are the sources listed below. The liquids have the format of [oracles/stand](../stand/README.md#reading-a-file), with the same cubic between the points and the same logarithms. The other files name their columns in the first line after the notes.

## Liquids

Density is that of the liquid at its own vapor pressure.

| Liquid | Measured | Continued by us | Trust |
|---|---|---|---|
| Nitrogen tetroxide | Density 279 to 351 K, less surely to 378 K [1]. Vapor pressure 262 to 431 K, heat capacity to 294 K, conductivity 278 to 344 K, viscosity 278 to 411 K, latent heat at 294 K [2] | Latent heat from the vapor pressure, see below. Heat capacity above 294 K along the handbook's formula, conductivity in a straight line | Density 0.5%, vapor pressure 6%, viscosity 5%, conductivity 5%, latent heat 3% to 345 K and 6% at 365 K. Heat capacity 2% where measured and 10% at the hot end |
| Hydrazine | Density and viscosity from freezing to 450 K, heat capacity to 464 K [3], vapor pressure to 407 K [3, 4], conductivity at 293 K [5] | Latent heat from its value at 298 K by Watson's rule. Conductivity along the slope of a formula quoted in [5] | Density 0.3%, vapor pressure 3% to 340 K and 10% above, latent heat 5%, heat capacity 3%, viscosity 7%, conductivity 15% |
| MMH | Density 221 to 357 K, vapor pressure to 361 K, heat capacity to 397 K, conductivity 256 to 425 K, viscosity to 353 K [3] | Heat capacity above 397 K along the handbook's formula. Density above 357 K read from a figure whose points the handbook calls provisional [3]. Vapor pressure above 361 K from a few points. Latent heat by Watson's rule. Viscosity above 353 K straight in 1/T | Density 0.5% where measured and 2% above, vapor pressure 3%, latent heat 3%, heat capacity 2% where measured and 5% at the hot end, conductivity 2%, viscosity 5% where measured and 30% at the hot end |
| UDMH | Density 212 to 333 K and at 373 to 463 K, heat capacity to 344 K, conductivity 255 to 395 K, viscosity to 333 K [3], vapor pressure 238 to 463 K [3, 4] | Density in one curve through the points to the critical one. Latent heat by Watson's rule. Heat capacity and conductivity along the handbook's formulas. Viscosity above 333 K straight in 1/T | Density 1%, vapor pressure 6% from 238 to 350 K and 10% outside, where the two sources come to differ by up to 14%, heat capacity 4% where measured and 10% at the hot end, the rest as for MMH |
| Aerozine-50, half hydrazine and half UDMH | Density and viscosity 273 to 343 K, vapor pressure 263 to 518 K, heat capacity 275 to 322 K, conductivity 283 to 425 K [3] | Density above 343 K as if the volumes of the two liquids add, which holds within 2% where it was tested [4]. Latent heat from the two liquids, less the heat of mixing | Density 1% where measured and 2% above, vapor pressure 10%, latent heat 5%, heat capacity 3%, conductivity 2%, viscosity 5% where measured and 30% at the hot end |

RocketProps, a public collection made in part from the same handbooks, agrees with these files at 280 and 340 K: within 0.5% in density, 7.2% in vapor pressure, 3.7% in latent heat, 1.3% in heat capacity, 0.9% in conductivity and 6.6% in viscosity (PRP-V33). Three things differ for a reason:

- **The latent heat of nitrogen tetroxide.** RocketProps lets it fall as the liquid warms, as it does for most liquids. Here it rises, from 0.41 MJ/kg at 293 K to 0.46 at 360 K. Its vapor splits into NO2 as it leaves the liquid, 16% of it at 293 K and 33% at 350 K, and splitting takes heat too. We take the slope of the vapor pressure times the volume of the split vapor (Clapeyron's rule), times 0.99, so that it meets the value measured at 294 K. The heats of formation in the JANAF tables [6] give the same within 3% at 300 and 350 K.
- **The conductivity of hydrazine.** Published values run from 0.05 to 0.54 W/(m K). The handbook's 0.49 is a calculation. We use the measurement of 0.32 [5], whose authors reviewed the others.
- **The latent heat of Aerozine-50** is here the heat that boils a kilogram of the mixture away. RocketProps has the handbook's 0.8 MJ/kg, which holds for the first vapor, and that is mostly UDMH.

Real Aerozine-50 also has a higher vapor pressure than its two parts explain. A mixture of the pure liquids has 23% less at 293 K [4]. The file follows the propellant as delivered.

The handbook prints one number in two ways. The last coefficient of MMH's heat capacity is 3.9142 in its text and 5.9142 in its figure 2.4-12. The points in that figure, and the same formula in degrees Rankine, fit 5.9142, so the file has that.

Hydrazine and its relatives can break down when hot, and hydrazine does it explosively on some metals. The files say what the liquid is like while it lasts.

## Hydrogen engine and tank

**`rl10_transients.csv`** holds six curves of an RL10A-3-3A [8]: two starts and a shutdown on the stand (figures 6.2.1, 6.2.9 and 6.3.1), and two starts and a shutdown on Atlas/Centaur flights (figures 6.2.10, 6.2.13 and 6.3.9). The pressure of a start stays near 0.1 MPa for one and a half seconds or more, and then rises within about 0.3 s. We read the time of that rise to 0.02 s, and pressures to 70 kPa, which is 2% of the full one. In the stops the time is read to 0.005 s.

**`hydrogen_tank.csv` and `hydrogen_tank_rates.csv`** come from a tank that NASA built like a flight tank and hung in a cold vacuum chamber [9, 10]. Needed to compute it:

| Quantity | Value |
|---|---|
| Volume | 4.89 m³ |
| Shape | Flattened ellipsoid, 2.2 m across, 1.2 times as wide as it is high |
| Wall | 14.0 m², 149 kg of aluminum 2219, 2.08 mm thick |
| Heat | Spread evenly over the wall, 28 W at 2.0 W/m² |
| Start | 103 kPa, after boiling steadily at the same heat |

The two jumps in the curve at 0.35 W/m² are left out. The authors put them down to the refilling of the cold guard around the tank. A tank that is 49% full rises slowest, which the authors put down to the shape of the tank.

## The Space Station's height

NASA publishes the path of the Station every two or three days, from its own tracking. Each file is a forecast for 15 days. We use only its first twelve orbits, so that the forecast of the air hardly matters.

| Span | Fell | Mean, m a day |
|---|---|---|
| 19 April to 19 May 2021, quiet sun | 0.316 km | 10.5 |
| 18 March to 17 April 2024, active sun, with the magnetic storm of 24 March | 3.740 km | 125 |
| 25 November to 20 December 2024, active sun | 2.600 km | 105 |

- **Height** is half the long axis of the orbit, less the Earth's radius at the equator. It comes from the energy of position and speed, with the flattening of the Earth counted, as the mean over twelve orbits. Within those orbits single values scatter by 0.06 km, because the finer parts of gravity are left out. The mean is much better: over 23 to 25 hours instead of twelve orbits, the fall of a span changes by 7 m at most.
- **No engine burned to raise it** in any of the three spans. A planned burn stands in the list at the head of a file and is already in its forecast. No planned one was flown within the spans: one of 21 December 2024 was moved to the 22nd. A burn ordered late, to avoid debris, is in neither, and then the next file starts higher than the forecast in the one before. On the morning of 25 November 2024 a cargo ship raised the Station in this way [11], and the next file starts about 250 m higher. The third span begins after that. Within the spans no file starts more than 95 m higher, and that one follows the magnetic storm. In the other two it is 54 m at most. Vehicles came and went, which changes mass and drag, and the table has both.
- **The quiet span is the least sure.** The Station sank by only 316 m, and pushes of 10 to 20 m from small jets would not show.
- **`drag_coefficient`** is not a property of the Station. NASA sets it for the days ahead, and it takes up the errors in the forecast of the air. It ran from 0.1 to 1.2 in the quiet span and from 1.45 to 3.1 in the other two. Use about 2.2 with the area given here.
- **The state** at each time, in the last six columns, lets a mission start where the real Station was.
- **The Sun's activity in those months is not here.** The usual record of it stays out of the repository until its terms have been read by a lawyer.

To make the table again, get the files of the dates in it from [7]. They lie at `https://nasa-public-data.s3.amazonaws.com/iss-coords/<date>/ISS_OEM/ISS.OEM_J2K_EPH.txt`, where the date is that of publication, up to three days after the time in the table. Save them as `oem-<date>.txt` in one folder. The script needs the whole files. Then run `python -I make_station.py <folder>`.

## Sources

1. Mitchell, Melvold and Quaglino, *Engineering properties of rocket propellants*, AFRPL-TR-73-105, 1973, [copy](https://rocketprops.readthedocs.io/en/latest/_static/Rocketdyne_N2O4.pdf). Equations 2a and 3.
2. *USAF propellant handbooks: nitric acid/nitrogen tetroxide oxidizers, volume II*, AFRPL-TR-76-76, 1977, source 63 of [document 02](../../docs/simulation/02-propulsion.md#11-sources). Section 2.3.
3. Marsh and Knox, *USAF propellant handbooks: hydrazine fuels, volume I*, AFRPL-TR-69-149, Bell Aerospace, 1970, [listed](https://ntrl.ntis.gov/NTRL/dashboard/searchResults/titleDetail/AD507864.xhtml) by the US National Technical Reports Library, [copy](https://rocketprops.readthedocs.io/en/latest/_static/AFRPL-TR-69-149Hydrazine_fuels.pdf). The report was confidential for its first 12 years, and its second page asks holders to get the laboratory's approval before they pass it on. We used only pages that it marks as unclassified, and only numbers from them.
4. Copeland and Simmons, *Determination of thermodynamic properties of Aerozine-50*, Atlantic Research for NASA, 1968, [NTRS 19690006888](https://ntrs.nasa.gov/citations/19690006888).
5. DeSain and Brady, *Thermal conductivity and speed of sound measurements of liquid hydrazine (N2H4) at 293.15 K and 0.101 MPa to 2.068 MPa*, Aerospace Corporation report TR-2008(8565)-5, 2008, [copy](https://rocketprops.readthedocs.io/en/latest/_static/n2h4_cond_2008.pdf).
6. NIST-JANAF thermochemical tables, [NO2](https://janaf.nist.gov/tables/N-007.html), [N2O4 as a liquid](https://janaf.nist.gov/tables/N-030.html) and [as a gas](https://janaf.nist.gov/tables/N-032.html).
7. NASA Johnson Space Center, International Space Station trajectory data, files by date in its [public archive](https://nasa-public-data.s3.amazonaws.com/). Read December 2026.
8. Binder, Tomsik and Veres, *RL10A-3-3A rocket engine modeling project*, NASA TM 107318, 1997, [NTRS 19970010379](https://ntrs.nasa.gov/citations/19970010379). Table 6.2.1 and the figures named above.
9. Hasan, Lin and Van Dresar, *Self-pressurization of a flightweight liquid hydrogen storage tank subjected to low heat flux*, NASA TM 103804, 1991, [NTRS 19910011011](https://ntrs.nasa.gov/citations/19910011011). 83% full.
10. Van Dresar, Lin and Hasan, *Self-pressurization of a flightweight liquid hydrogen tank: effects of fill level at low wall heat flux*, 1992, [NTRS 19920009200](https://ntrs.nasa.gov/citations/19920009200). 29% and 49% full.
11. NASA, *Space biology, tech studies fill day as station boosts orbit*, [news of 25 November 2024](https://www.nasa.gov/blogs/spacestation/2024/11/25/space-biology-tech-studies-fill-day-as-station-boosts-orbit).

Sources 1 to 5 and 7 to 11 are public archives and reports of the US government, and work done for it. The JANAF tables [6] are standard reference data of NIST, from which we took heats of formation. RocketProps, source 64 of document 02, is a private author's program under the GPL-3 license. Nothing of it is copied: a check script holds 54 numbers that it puts out, to compare with. The files hold values computed or read from their sources, not copies.
