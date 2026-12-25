# Escape probe: Pioneer 10, Voyager 1 and the player's own

The planned models give Pioneer 10's escape speed within 0.13%, Voyager 1's flyby distance at Jupiter within 1%, and Voyager 1's distance at the heliopause within 0.13% once one uncertain input is chosen to suit. **A Voyager-class probe with one Jupiter flyby reaches the heliopause 35 to 40 years after launch from a good window, with power to spare. A Pioneer-class probe takes 42 to 56 years from the same windows and runs out of power 10 to 23 years before it arrives.** A probe launched in October 1955 would cross in 1991, 40 years into a campaign that starts in 1951. One launched in September 1977 would cross in 2012.

The numbers come from [check_mission_escape_probe.py](../checks/check_mission_escape_probe.py), which is evidence for the design and not game code. It runs 15 comparisons: 7 pass, 5 agree but depend on an input choice made by looking at the answer and are marked FIT, and 3 miss.

**Most published values still need checking.** Web access ran out while this page was written, and of the sources that hold flight data only [1] and [2] could be read. Every other published value comes from memory and is marked (unconfirmed).

## 1. What this flight tests

It tests whether errors stay small over the longest flight in the game, and which limit ends a probe first.

| Phase | Models | Level |
|---|---|---|
| Launch energy and windows | ORB-M11 planning tools, in [01](../01-orbital-mechanics.md) | F1 |
| Cruise and flybys | ORB-M4 integrator, with simplified planet positions in place of ORB-M1, in 01 | F2 |
| Dose at Jupiter; shock and heliopause distance | SWX-M10, SWX-M14, in [08](../08-space-weather-and-radiation.md) | F1 |
| Generator output | THP-M15, in [06](../06-thermal-and-power.md) | F0 |
| Radio link | GNC-M16, in [05](../05-attitude-guidance-navigation-communication.md) | F1 |
| Electronics life | FLR-M1, in [10](../10-failures-and-reliability.md) | F1 |

## 2. Inputs, and how far to trust them

C3 is launch energy: the square of the speed left after escaping Earth, in km²/s². Jupiter's radius (R_J) is 71,492 km.

| Input | Value | Reliability |
|---|---|---|
| Planet positions | JPL approximate Keplerian elements, valid 1800 to 2050 [3] | Element values and stated errors from memory. [01](../01-orbital-mechanics.md) found its Earth position within 11,400 km of JPL Horizons. |
| Pioneer 10 launch and closest approach | 3 March 1972; 4 December 1973, 02:25 UTC | Read [2]. The script uses 01:49 for the launch (unconfirmed) and 02:26. |
| Pioneer 10 flyby | 2.84 R_J, 13.8° to Jupiter's equator | Unconfirmed |
| Voyager 1 dates | 5 September 1977, 12:56; Jupiter 5 March 1979, 12:05; Saturn 12 November 1980, 23:46 UTC | Unconfirmed [4] |
| Voyager 1 at Saturn | 184,300 km from the center, inclination 65.9°, taken as measured from the ecliptic | Unconfirmed [4]. The reference plane was chosen by us; see section 3. |
| Pioneer power | 160 W at launch, 65 W about 29 years later, losing 2.6 W/yr in 1987, under 60 W at the end | Read [1], [2] |
| Pioneer radio | 8 W, 2.74 m dish, 70 dBm radiated toward Earth, 16 bit/s at the slowest | Read [2] |
| Voyager power and radio | As in documents 06 and 05 | See there |
| Upper-stage masses and specific impulse | In the script | Unconfirmed |

## 3. Method

**Reconstruction.** The probe moves under the Sun and four giant planets. For Pioneer 10, the state at Jupiter is built from the published flyby distance and inclination, and the approach velocity is adjusted until the path, run backward, starts at Earth on the launch date. Earth's own pull is replaced by a launch speed.

Voyager 1 must leave Earth on the launch date and pass Saturn at the published time, distance and inclination. Its Jupiter flyby is then a prediction.

**Two choices were made by looking at the answer.** A flyby distance and inclination allow two paths, one leaving north of the ecliptic and one south. For Pioneer 10 we took the northward one because its orbit plane matches. The escape speed differs by only 2 m/s, but the plane is a fit. For Voyager 1 we did not know which plane the 65.9° refers to. Measured from Saturn's equator it puts the probe at 102 or 135 au in 2012. Measured from the ecliptic it gives 120.9 or 121.4 au, so we took the ecliptic and the northward path. The Jupiter predictions don't depend on this.

**Windows.** A Lambert solver finds the path between two positions in a given time. We solved 202,624 Earth-Jupiter pairs from 1955 to 1980 and gave each a flyby that turns the probe toward Jupiter's direction of motion, which adds the most speed. In the better windows, no other flyby plane or distance shortened the trip by more than 4%. Travel time ends where the path meets the SWX-M14 surface at average solar wind pressure.

## 4. Results against published values

| Case | Quantity | Computed | Published | Error | Limit | Result |
|---|---|---|---|---|---|---|
| ESC-V2a | Pioneer 10 escape speed | 11.318 km/s | 11.332 † | −0.13% | 1% | PASS |
| ESC-V2b | Eccentricity | 1.7318 | 1.7336 † | −0.10% | 1% | PASS |
| ESC-V2c | Inclination to Earth's equator | 26.28° | 26.25° † | +0.03° | 0.5° | FIT |
| ESC-V2d | Node on Earth's equator | −3.46° | −3.38° † | −0.08° | 0.5° | FIT |
| ESC-V2e | Distance, 1 January 1987 | 39.98 au | 40.01 † | −0.07% | 1% | PASS |
| ESC-V3a | Voyager 1 distance at Jupiter | 345,575 km | 348,890 † | −0.95% | 2% | PASS |
| ESC-V3b | Time of that flyby | 4 March 1979, 10:26 | 5 March, 12:05 † | −25.6 h | 262 h | PASS |
| ESC-V3c | Speed, 25 August 2012 | 17.00 km/s | 17.0 † | 0.0% | 1% | FIT |
| ESC-V3d | Distance, 25 August 2012 | 121.44 au | 121.6 † | −0.13% | 1% | FIT |
| ESC-V3e | Distance, 16 December 2004 | 93.92 au | 94.0 † | −0.09% | 1% | FIT |
| ESC-V5a | New Horizons launch energy | 158.6 | 157.7 † | +0.57% | 2% | PASS |
| ESC-V5b | New Horizons distance at Pluto | 33.10 au | 32.9 † | +0.60% | 1% | PASS |
| ESC-V7a | Pioneer 10 power loss in 1987 | 2.42 W/yr | 2.6 [1] | −6.9% | 5% | **MISS** |
| ESC-V7b | Pioneer 10 power at the last signal | 62.3 W | under 60 [2] | +2.3 W | 0 | **MISS** |
| ESC-V8a | Radio margin, 16 bit/s at 80.2 au, April 2002 | −0.8 dB | 0 or more | −0.8 dB | 0 | **MISS** |

† Unconfirmed. The foundations set the limits of 1% for speed, 2% for time and 5% for performance. We chose the others after a first run, so those passes are weaker evidence. New Horizons uses the window planner with a flyby at 32.2 R_J, so it tests the tool behind the tables in section 6.

**Error from the planet positions** (ESC-V4). JPL's stated errors are up to 400″ and 600,000 km for Jupiter and 600″ and 1,500,000 km for Saturn (unconfirmed). Applied one at a time, they move Pioneer 10's escape speed by up to 75 m/s and its 1987 distance by 0.15 au. For Voyager 1 they move the Jupiter flyby by up to 5,400 km and 19 h, and the 2012 distance by 0.30 au.

## 5. What the misses mean for the chosen fidelity

- **Approximate elements can plan a window but cannot fly it.** ESC-V3b passes only because 2% of an 18-month flight is 11 days. Errors in the elements explain it. The game flies on DE440 (ORB-M1) and should meet 1 h and 0.1% in distance.
- **The planner must hand over to the integrator.** Adding Jupiter's pull during the approach lowers Pioneer 10's launch energy from 84.7 to 84.1 and its approach speed from 8.76 to 8.52 km/s. The window tables carry an error of that size.
- **The radio model is slightly pessimistic at S band.** Pioneer 10's link worked where the model says it falls 0.8 dB short. The assumed noise (20 K) and coding threshold (3 dB) are unconfirmed. With GNC-M16's further 2 dB reserve, the game would lose Pioneer 10 at 58 au instead of 80.
- **Pioneer's generators faded faster than the model at the end.** We kept the Voyager aging exponent and fitted one number, $b$ = 0.0805, to the 65 W point (Voyager's is 0.0317). The model then loses power 7% too slowly in 1987 and is at least 2 W high at the last signal. The Pioneer lifetimes below are therefore generous.
- **Direction matters more than any of these.** The heliopause is measured only near the nose, the side facing the incoming interstellar gas. Beyond about 120° from it, distances are speculative.

## 6. The player's probe

The draft vision, not yet approved, ends the first release by launching a small escape probe.

| Class | C3 limit | Closest flyby | Probe | Arrival from good windows |
|---|---|---|---|---|
| Pioneer | 93 | 2.84 R_J | About 220 kg on Atlas-Centaur with a solid stage | 42 to 56 years |
| Voyager | 105 | 4.9 R_J | 825 kg on Titan IIIE-Centaur with a solid stage | 35 to 40 years |
| Fast | 150 | 4.9 R_J | About 410 kg on that Titan, or 6 t on a Saturn V with Centaur | 24 to 33 years |

### Windows

A window opens every 399 days, and each one sends the probe about 30° further around the sky. **The direction decides the mission.** Good windows come in runs: 1955 to 1957, 1964 to 1969 and 1976 to 1979. Those of 1960 to 1962 and 1972 to 1974 aim toward the tail. Pioneer 10 went there, 168° from the nose, and meets this model's heliopause only in 2096, at 313 au. A Voyager-class probe that is ready in March 1960 crosses in 2027. If the player waits for July 1964, it crosses in 2002.

| Window | Least C3 | Declination | From nose | Heliopause, au | Pioneer, years | Voyager, years | Fast, years | Voyager class crosses |
|---|---|---|---|---|---|---|---|---|
| Oct 1955 | 91 | +29° | 31° | 112 | 53 | **35** | 25 | 1991 |
| Nov 1956 | 87 | +18° | 58° | 120 | 51 | **37** | 25 | 1993 |
| Dec 1957 | 77 | +3° | 84° | 134 | 54 | **39** | 26 | 1996 |
| Jan 1959 | 77 | −13° | 112° | 164 | 68 | 46 | 29 | 2005 |
| Mar 1960 | 81 | −25° | 143° | 242 | 97 | 67 | 36 | 2027 |
| Apr 1961 | 84 | −29° | 175° | 312 | 95 | 87 | 59 | 2048 |
| May 1962 | 85 | −25° | 127° | 192 | 59 | 67 | 67 | 2029 |
| Jun 1963 | 81 | −6° | 104° | 154 | 46 | 46 | 45 | 2009 |
| Jul 1964 | 82 | +10° | 67° | 124 | 42 | **38** | 32 | 2002 |
| Aug 1965 | 88 | +26° | 30° | 112 | 44 | **35** | 27 | 2001 |
| Oct 1966 | 91 | +32° | 7° | 109 | 50 | **35** | 25 | 2002 |
| Nov 1967 | 91 | +28° | 34° | 113 | 53 | **36** | 25 | 2003 |
| Dec 1968 | 86 | +16° | 62° | 122 | 52 | **37** | 25 | 2005 |
| Dec 1969 | 75 | +1° | 88° | 137 | 56 | **40** | 26 | 2009 |
| Jan 1971 | 78 | −14° | 115° | 169 | 73 | 47 | 29 | 2018 |
| Mar 1972 | 81 | −26° | 148° | 268 | 97 | 75 | 38 | 2046 |
| Apr 1973 | 84 | −29° | 174° | 312 | 88 | 87 | 66 | 2060 |
| May 1974 | 84 | −23° | 126° | 189 | 56 | 63 | 63 | 2037 |
| Jul 1975 | 80 | −4° | 99° | 149 | 45 | 44 | 42 | 2019 |
| Jul 1976 | 83 | +14° | 61° | 122 | 43 | **37** | 31 | 2013 |
| Sep 1977 | 89 | +27° | 26° | 111 | 45 | **35** | 27 | 2012 |
| Oct 1978 | 92 | +32° | 10° | 110 | 51 | **35** | 25 | 2013 |
| Nov 1979 | 90 | +26° | 39° | 114 | 52 | **36** | 25 | 2015 |

Declination, angle from the nose and heliopause distance are for the Voyager class; the others mostly leave 25° to 35° to one side, Pioneer further around the sky and Fast less far. A declination above the launch site's latitude (28.5° in Florida) costs payload. In the bold rows the Voyager class takes 530 to 580 days to Jupiter, arrives at 10.5 to 12.0 km/s relative to it, escapes at 13.8 to 15.7 km/s, and meets the termination shock at 80 to 88 au after 25 years.

Launch energy is worth most near the minimum. For September 1977 the trip takes 53 years at C3 90, 42 at 95, 35 at 105 and 27 at 150. The heliopause also swings by about 9 au over the solar cycle. With 3% uncertainty in its scale, that puts about ±3 years on every date in the good windows.

### Flyby distance

At 10.6 km/s of approach speed, 2.7 R_J turns the path exactly along Jupiter's motion, and passing closer gains nothing. Staying farther out is cheap at first.

| Closest approach, R_J | Escape speed, km/s | Years to heliopause | Dose behind 2.74 g/cm² of aluminum, krad | Behind 0.69 g/cm², krad |
|---|---|---|---|---|
| 2.7 | 14.62 | 34.1 | 46 | 275 |
| 4.9 | 14.18 | 35.1 | 35 | 207 |
| 6 | 13.77 | 36.0 | 26 | 156 |
| 8 | 12.93 | 38.0 | 13 | 77 |
| 10 | 12.04 | 40.3 | 3.9 | 23 |
| 15 | 9.79 | 47.2 | 0.14 | 0.8 |

These are for September 1977. The same model gives 48 and 285 krad for Pioneer 10, which kept working for another 29 years. Its measured dose still has to be compared. A probe with ordinary 10 krad parts and 1 cm of aluminum should stay outside 9 R_J, which adds about four years to a pass at 4.9 R_J.

### Launchers

Stage-by-stage payload estimates, in kg (ESC-V6). The lower stages' contribution is fitted to one flight each: 258 kg for Pioneer 10 and 825 kg for Voyager 1 (unconfirmed). The same numbers give C3 −2.5 for Surveyor 1 at 995 kg and 18.9 for Viking at 3,527 kg. We could not compare any of this with published launcher curves [7], so treat it as an estimate. A 100 m/s error in the stages changes the payload by 5%.

| C3, km²/s² | 85 | 93 | 105 | 120 | 150 |
|---|---|---|---|---|---|
| Atlas-Centaur, solid stage | 253 | 218 | 173 | 128 | 63 |
| Titan IIIE-Centaur | 657 | 469 | 220 | 0 | 0 |
| Titan IIIE-Centaur, solid stage | 1,157 | 1,014 | 834 | 657 | 412 |
| Saturn V | 3,100 | 1,600 | 0 | 0 | 0 |
| Saturn V with Centaur (studied, not flown) | 14,500 | 13,000 | 11,100 | 9,200 | 6,400 |

A vehicle of the player's own needs 6.6 km/s above a 185 km orbit for C3 85, 7.3 for 105 and 8.7 for 150.

### What ends its life

| Limit | Pioneer class | Voyager class | What keeps it alive |
|---|---|---|---|
| **Power** | 160 W falls to 60 W in 33 years. Only 49 to 37 W is left at the crossing. | 471 W falls to 265 to 249 W at the crossing and 200 W after 57 years | More or better generators, or a faster flight |
| **Radio at 120 au** | 4 bit/s into a 70 m antenna, 2 into 64 m, 0.2 into 26 m | 350, 220 and 22 bit/s | X band, a 3.7 m dish, a large ground antenna, storing data to send slowly |
| **Attitude propellant** | 1.7 g of hydrazine per degree of turn. Beyond 100 au the dish can point at the Sun and lose only 0.2 dB. | Its narrow beam must follow Earth, or lose up to 6 dB | Spin the probe, or carry decades of hydrazine |
| **Electronics** | At FLR-M1's mean lives, 9% of probes without spares work after 45 years, and 55% with a switched-off spare of each unit | 15% and 67% after 35 years | Spares of everything, switched off until needed |

Fuel decay alone (plutonium-238, 87.7-year half-life) would leave 76% after 35 years. Aging of the thermocouples takes the rest, down to 36% for Pioneer's telluride and 56% for Voyager's silicon-germanium. Pioneer 10 went silent when its bus voltage fell too low to run the transmitter [2].

**So a straight copy of Pioneer 10 is dead before it arrives.** Three designs live:

1. **Voyager class** in a bold window. Recommended by default. Voyager 2 was still being operated in August 2026, 49 years after launch [9].
2. **A light probe on the big rocket.** At C3 150 even Pioneer-type generators still give 72 to 60 W after 24 to 33 years, about what Pioneer 10 last ran on. Its radio still needs improving.
3. **A slow probe with better generators.** For 100 W after 45 years it needs two Voyager-type units, or nine Pioneer-type units.

Hardware of the late 1950s cannot do this. A 5 W, 0.96 GHz radio with a 2.74 m dish, into a 26 m antenna with 300 K of noise (our assumptions), would send one bit in ten minutes from 120 au. A player who launches early must improve the ground stations during the flight.

The window planner should show four numbers for each launch date: the crossing year, and the watts, bit rate and Jupiter dose that go with it. At the fastest warp, the 35-year flight lasts 110 seconds of real time. Commands at the crossing take 15 to 19 h each way.

## 7. Sources

Opened:

1. Anderson, Laing, Lau, Liu, Nieto and Turyshev, [Study of the anomalous acceleration of Pioneer 10 and 11](https://arxiv.org/pdf/gr-qc/0104064), 2002. The orbit table in its appendix was cut off.
2. Turyshev and Toth, [The Pioneer Anomaly](https://arxiv.org/pdf/1001.3686), 2010.

Found by search and not opened, except where noted. Check the unconfirmed values here first:

3. JPL, [Approximate Positions of the Planets](https://ssd.jpl.nasa.gov/planets/approx_pos.html).
4. JPL's table of Voyager hyperbolic orbital elements, listed under [Trajectory Information](https://lasp.colorado.edu/mop/missions/voyager/voyager-trajectory/) by LASP, University of Colorado. The LASP page opened and holds no numbers itself. Its link to the JPL table no longer works.
5. JPL, [NASA Spacecraft Embarks on Historic Journey Into Interstellar Space](https://www.jpl.nasa.gov/news/nasa-spacecraft-embarks-on-historic-journey-into-interstellar-space). For the Voyager 1 crossing.
6. [New Horizons mission design](https://www2.boulder.swri.edu/pkb/ssr/ssr-mission-design.pdf), Southwest Research Institute copy.
7. NASA Historical Data Book, SP-4012 volume III, tables [1.22](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table1.22.htm), [1.35](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table1.35.htm) and [3.123](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table3.123.htm). For launchers and Pioneer 10.
8. [A Three-dimensional Map of the Heliosphere from IBEX](https://collaborate.princeton.edu/en/publications/a-three-dimensional-map-of-the-heliosphere-from-ibex/). For the heliopause away from the nose.
9. NASA, [NASA Engineers Help Prolong Voyager 2's Science Mission](https://science.nasa.gov/blogs/voyager/2026/08/04/nasa-engineers-help-prolong-voyager-2s-science-mission/), August 2026.
