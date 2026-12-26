# Reference data of the 120 AU probe

What NASA's own files and software say about the planets, about time and about two flights. The tests in [conformance/ground](../../conformance/ground) compare the game with these tables. One script, [make.py](make.py), makes all of them. Don't edit a table by hand: change the script and run it again.

| File | What | Checks |
|---|---|---|
| `planets.csv` | Positions of 11 bodies in DE440 at 553 instants each, from 1951 to 2149, from the Solar System's barycenter | ORB-V45 |
| `axes.csv` | The axes that turn with the same bodies, at 25 instants each, from pck00011 | ORB-V47 |
| `dates.csv` | Dates in UTC and the same instants in TDB: 100 at random from 1972 to 2149, and three around each leap second | ORB-V46 |
| `flights.csv` | Two years of cruise: one beside the Earth's orbit, one as Voyager 1 flew it from 2 January 1981 | ORB-V24, ESC-T3 |

Times are whole ticks of 100 ns TDB since J2000. Everything else is in meters, meters per second and kilograms along the ICRF axes. Lines that start with `#` are notes, and the first line after them names the columns.

## Sources

`cargo xtask fetch oracles/ground` downloads the three files of [fetch.toml](fetch.toml) into `data/`, which Git ignores, and checks their sha256.

| File | From | What it holds |
|---|---|---|
| `de440.bsp` | JPL, 1550 to 2650 | Positions of the planets, the Sun and the Moon |
| `naif0012.tls` | NAIF | Leap seconds to 2017, and the formula for TDB minus TT |
| `pck00011.tpc` | NAIF, from the IAU's report of 2015 | Poles and prime meridians |

NASA's SPICE toolkit, version N0067, reads them, through the Python package spiceypy 8.4.0. The start of the second flight comes from JPL Horizons, read on 26 December 2026. The masses of the bodies are those of [constants.md](../../docs/simulation/reference/constants.md).

## How the tables are made

**Planets.** One random instant in each of 150 equal parts of the campaign, its two ends and J2000. A fitted curve is worst at the ends of its segments, and the tests don't know where the game's segments begin. So there are 400 more instants, close together over one stretch as long as a segment of ORB-M1. At least one end lies in it, with instants close to both of its sides. The bodies from Mars outward are the barycenters of a planet and its moons.

**Dates.** SPICE counts seconds in a double, which near 2149 holds them only to about 1 µs. So the script counts ticks in whole numbers and takes only the difference between TDB and UTC from SPICE.

**Flights.** The forces are those of ORB-M5 for a sphere far from every planet: all 11 bodies as points, the Sun's relativity term and full sunlight, without shadows. They are flown with an order-8 Runge–Kutta method in 730 equal steps. Three other runs show how good that is. A fresh agent wrote the third with its own reader for DE440 and its own code for the forces.

| Flight | Half as many steps | A second method, the extrapolated midpoint rule | A program written apart from this one |
|---|---|---|---|
| Beside the Earth's orbit | 0.001 m | 0.02 m | 0.06 m |
| Voyager 1 | 0.002 m | 0.06 m | 0.007 m |

The check allows 1 km, so the reference is 10,000 times better than what it judges.

## Making them again

```
cargo xtask fetch oracles/ground
pip install numpy==2.5.5 scipy==1.18.1 spiceypy==8.4.0
python3 -I oracles/ground/make.py
```

It takes about 20 seconds. The random instants have fixed seeds, so the same versions give the same files.
