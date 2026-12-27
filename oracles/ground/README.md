# Reference data of the 120 AU probe

What NASA's own files and software say about the planets, about time and about eight flights. The tests in [conformance/ground](../../conformance/ground) compare the game with these tables. One script, [make.py](make.py), makes all of them. Don't edit a table by hand: change the script and run it again.

| File | What | Checks |
|---|---|---|
| `planets.csv` | Places and velocities of 11 bodies in DE440 at 553 instants each, from 1951 to 2149, from the Solar System's barycenter | ORB-V45 |
| `axes.csv` | The axes that turn with the same bodies, at 25 instants each, from pck00011 | ORB-V47 |
| `dates.csv` | Dates in UTC and the same instants in TDB: 50 at random from 1951 to 1971, 100 from 1972 to 2149, and three around each leap second | ORB-V46 |
| `flights.csv` | Two years of cruise: one beside the Earth's orbit, one as Voyager 1 flew it from 2 January 1981 | ORB-V24, ESC-T3 |
| `passes.csv` | Where six flights start: past the Moon, into the Moon, from an orbit around the Sun past the Earth, into the Earth, past Jupiter, and 200 days around the Sun | ORB-V48 |
| `events.csv` | What happens on them (ORB-M8), and the body that the craft's numbers are kept about after each event (ORB-M6) | ORB-V48 |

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

**Planets.** One random instant in each of 150 equal parts of the campaign, its two ends and J2000. A fitted curve is worst at the ends of its segments, and the tests don't know where the game's segments begin. So there are 400 more instants, close together over one stretch that is at least as long as a segment of ORB-M1. At least one end lies in it, with instants close to both of its sides. The bodies from Mars outward are the barycenters of a planet and its moons.

**Dates.** SPICE counts seconds in a double, which near 2149 holds them only to about 1 µs. So the script counts ticks in whole numbers and takes only the difference between TDB and UTC from SPICE. Before 1972 SPICE holds TAI minus UTC at 9 s, and so does the game. Every fifth of the random dates has no fraction of a second.

**Flights.** The forces are those of ORB-M5 for a sphere far from every planet: all 11 bodies as points, the Sun's relativity term and full sunlight, without shadows. They are flown with an order-8 Runge–Kutta method in 730 equal steps. Three other runs show how good that is. A fresh agent wrote the third with its own reader for DE440 and its own code for the forces.

| Flight | Half as many steps | A second method, the extrapolated midpoint rule | A program written apart from this one |
|---|---|---|---|
| Beside the Earth's orbit | 0.001 m | 0.02 m | 0.06 m |
| Voyager 1 | 0.002 m | 0.06 m | 0.007 m |

The check allows 1 km, so the reference is 10,000 times better than what it judges.

**Passes.** The forces are the same, without sunlight. The steps are 240 seconds near the Earth and the Moon, an hour past Jupiter and 6 hours around the Sun, and every function whose zero is an event (ORB-M8) is looked at after each step. Where its sign changes, the time is halved down to 10 ns, each time with a new step from the same start. The nodes use the poles of pck00011. The spheres of influence are those of ORB-M6, with the numbers in [conformance/ground](../../conformance/ground/README.md#the-scenario): *a* (μ/μ of the Sun)^0.4 in three digits, with *a* the half axis of the mean orbit at J2000 from JPL. Apart from a closest approach to the origin, which is an apsis too, no two events come within a step of each other. No two of a flight have the same kind and body.

Three other runs show how good the times are. The third is by the program of a reviewer, who wrote their own reader for DE440, forces, step control and search for events. The table gives the largest difference in the time of any event.

| Flight | Half as many steps | A second method, the extrapolated midpoint rule | A program written apart from this one |
|---|---|---|---|
| Past the Moon | 0.012 ms | 0.06 ms | 0.01 ms |
| Into the Moon | 0.007 ms | 0.009 ms | 0.007 ms |
| Past the Earth | 0.028 ms | 0.09 ms | 0.04 ms |
| Into the Earth | 0.005 ms | 0.006 ms | 0.003 ms |
| Past Jupiter | 0.001 ms | 0.007 ms | 0.001 ms |
| Around the Sun | 0.001 ms | 0.001 ms | 0.04 ms |

The check allows 1 ms, and 1 s for the edges of a sphere of influence.

## Making them again

```
cargo xtask fetch oracles/ground
pip install numpy==2.5.5 scipy==1.18.1 spiceypy==8.4.0
python3 -I oracles/ground/make.py
```

It takes about two minutes. The random instants have fixed seeds, so the same versions give the same files.
