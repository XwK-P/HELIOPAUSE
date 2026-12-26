# Escape probe: Pioneer 10, Voyager 1 and the player's own

A probe built with the hardware of the 1970s can cross the heliopause, the edge of the Sun's bubble of solar wind, and report it. It has to leave in the right year, on enough rocket, with generators that last. **A Voyager-class probe that swings once past Jupiter reaches the heliopause 35 to 40 years after launch from a good window and still has about 250 W. A Pioneer-class probe takes 42 to 56 years from the same windows, and a straight copy of Pioneer 10 loses both its power and its radio link 27 to 35 years after launch.** A probe launched in October 1955 would cross in 1991, 40 years into a campaign that starts in 1951. One launched in September 1977 would cross in 2012. Windows in 1960 to 1962 and 1972 to 1974 send the probe down the tail of the bubble, where the same flight takes 63 to 87 years.

| Decision | Reason |
|---|---|
| The final goal can be met with 1970s hardware, and a Voyager-class probe is the default design. | From a good window it arrives in 35 to 40 years with 249 to 265 W and a working link. |
| The launch planner shows four numbers for each launch date: crossing year, and the watts, bit rate and Jupiter dose that go with it. | The launch year decides the direction, and the direction changes the trip from 35 years to as much as 87. |
| A copy of Pioneer 10 fails. A probe of that size needs five to seven of its generators or one Voyager-type unit, slower telemetry steps, and a 64 m or 70 m ground antenna. | Its power falls below what it last ran on after 33 years, and its slowest telemetry rate stops closing at 82 au. The heliopause is at 109 au or more. |
| Probes fly on the full planetary ephemeris. The approximate planet positions used here serve only the planner. | They put Voyager 1 at Jupiter 26 hours early and 1.0% too close. |
| Every crossing date is shown with a band: two to three years in the good windows, about twenty years either way straight down the tail, where dates are labeled speculative. | The heliopause moves by about 9 au with the solar cycle, and nobody has measured the tail. |
| Payload against launch energy comes from flying the player's own launcher. | The launcher table here is fitted to one flight each and is only a check. |

The numbers come from [check_mission_escape_probe.py](../checks/check_mission_escape_probe.py), which is evidence for the design and not game code. Of 15 comparisons with published values, 3 pass and 2 miss. The other 10 agree, but an input or the tolerance was chosen after a run had shown the result, so they are fits and don't count as passes ([foundations, section 9](../00-foundations.md#9-how-we-know-it-is-right)).

## 1. What this flight tests

It tests whether errors stay small over the longest flight in the game, and which limit ends a probe first.

| Phase | Models | Level |
|---|---|---|
| Launch energy and windows | ORB-M11 planning tools, in [01](../01-orbital-mechanics.md) | F1 |
| Cruise and flybys | ORB-M4 integrator, with approximate planet positions in place of ORB-M1, in 01 | F2 |
| Dose at Jupiter; shock and heliopause distance | SWX-M10, SWX-M14, in [08](../08-space-weather-and-radiation.md) | F1 |
| Generator output | THP-M15, in [06](../06-thermal-and-power.md) | F0 |
| Radio link | GNC-M16, in [05](../05-attitude-guidance-navigation-communication.md) | F1 |
| Electronics life | FLR-M1, in [10](../10-failures-and-reliability.md) | F1 |

## 2. Inputs

C3 is launch energy: the square of the speed left after escaping Earth, in km²/s². R_J is Jupiter's radius, 71,492 km. Values marked (unconfirmed) were entered from memory and still need a source.

| Input | Value | Source |
|---|---|---|
| Planet positions | JPL approximate Keplerian elements, valid 1800 to 2050 | [3]. Document 01 found the Earth position within 11,400 km of JPL Horizons. |
| Pioneer 10 launch and closest approach | 3 March 1972, 01:49 UTC; 4 December 1973, 02:25 UTC | [2] |
| Pioneer 10 flyby | 2.84 R_J from the center, 13.8° to Jupiter's equator | Unconfirmed. [7] gives 130,000 km above the clouds, which is 2.82 R_J. |
| Pioneer 10 escape orbit, epoch 1 January 1987 | Semi-major axis −1,033,394,633 km, eccentricity 1.733593601, inclination 26.2489° and node −3.3757° on Earth's equator, distance 5,985,144,906 km | Unconfirmed. It is the appendix table of [1], which was cut off in the copy we read. |
| Voyager 1 launch | 5 September 1977, 12:56 UTC | Unconfirmed |
| Voyager 1 at Jupiter and Saturn | 5 March 1979, 12:05 UTC, 4.89 radii of 71,398 km; 12 November 1980, 23:46 UTC | [4] |
| Voyager 1 at Saturn | 184,300 km from the center, inclination 65.9°, taken as measured from the ecliptic | Unconfirmed. [4] gives 3.09 radii, 186,400 km, which moves the 2012 distance by under 0.1 au. |
| Voyager 1 beyond the planets | Termination shock at 94 au in December 2004 [5]; heliopause on 25 August 2012 [5] [9] at 121.6 au and 17.0 km/s (unconfirmed; [5] says "about 122") | |
| New Horizons | Launch 19 January 2006, 19:00 UTC, C3 157.75; Jupiter at 32.25 R_J on 28 February 2007; 32.9 au from the Sun at Pluto | [6]. The hour of the Jupiter flyby, 05:43, is unconfirmed. |
| Pioneer power | 160 W at launch, about 65 W some 29 years later, losing 2.6 W/yr in 1987, under 60 W at the end | [1], [2] |
| Pioneer radio | 8 W, 2.74 m dish, 70 dBm radiated toward Earth, 16 to 2,048 bit/s; last telemetry on 27 April 2002 at 80 au, last signal on 23 January 2003 at 82.1 au | [2] |
| Probe and stage masses, specific impulses | 258 kg for Pioneer 10 [7]; 825 kg for Voyager 1 and the stage values in the script | Unconfirmed |

## 3. Method

**Reconstruction.** The probe moves under the Sun and the four giant planets. For Pioneer 10, the state at Jupiter is built from the published flyby distance and inclination, and the approach velocity is adjusted until the path, run backward, starts at Earth on the launch date. Earth's own pull is replaced by a launch speed. Voyager 1 must leave Earth on the launch date and pass Saturn at the published time, distance and inclination. Its Jupiter flyby is then a prediction.

**Two inputs were chosen by looking at the answer.** A flyby distance and inclination allow two paths, one leaving north of the ecliptic and one south. For Pioneer 10 the northward one matches the published orbit plane. The escape speed differs by only 2 m/s between them. For Voyager 1 the reference plane of the 65.9° is not known to us. Measured from Saturn's equator it puts the probe at 102 or 135 au in 2012. Measured from the ecliptic it gives 120.9 or 121.4 au, so the ecliptic and the northward path were taken. The Jupiter predictions don't depend on this choice.

**Windows.** A Lambert solver finds the path between two positions in a given time. The script solves 202,624 Earth-to-Jupiter pairs from 1955 to 1980 and gives each a flyby that turns the probe toward Jupiter's direction of motion, which adds the most speed. In the good windows no other flyby plane or distance shortens the trip by more than 3.9%. The trip ends where the path meets the SWX-M14 heliopause at average solar wind pressure, without its ripples.

## 4. Results against published values

All 15 cases are run by the design script. Limits of 1% for speed, 2% of flight time for event times and 5% for performance are foundations defaults.

| Case | Quantity | Computed | Published | Source | Error | Limit | Status |
|---|---|---|---|---|---|---|---|
| ESC-V2a | Pioneer 10 escape speed | 11.318 km/s | 11.332 | [1] † | −0.13% | 1% | Checked, pass |
| ESC-V2b | Eccentricity | 1.7318 | 1.7336 | [1] † | −0.10% | 1% | Fit (limit) |
| ESC-V2c | Inclination to Earth's equator | 26.28° | 26.25° | [1] † | +0.03° | 0.5° | Fit (plane) |
| ESC-V2d | Node on Earth's equator | −3.46° | −3.38° | [1] † | −0.08° | 0.5° | Fit (plane) |
| ESC-V2e | Distance, 1 January 1987 | 39.98 au | 40.01 | [1] † | −0.07% | 1% | Fit (limit) |
| ESC-V3a | Voyager 1 distance at Jupiter | 345,575 km | 349,136 | [4] | −1.02% | 2% | Fit (limit) |
| ESC-V3b | Time of that flyby | 4 March 1979, 10:26 | 5 March, 12:05 | [4] | −25.6 h | 262 h | Checked, pass |
| ESC-V3c | Speed, 25 August 2012 | 17.00 km/s | 17.0 | † | +0.02% | 1% | Fit (plane) |
| ESC-V3d | Distance, 25 August 2012 | 121.44 au | 121.6 | † | −0.13% | 1% | Fit (plane) |
| ESC-V3e | Distance, 16 December 2004 | 93.92 au | 94 | [5] | −0.09% | 1% | Fit (plane) |
| ESC-V5a | New Horizons speed after escaping Earth | 12.594 km/s | 12.560 | [6] | +0.27% | 1% | Checked, pass |
| ESC-V5b | New Horizons distance at Pluto | 33.10 au | 32.9 | [6] | +0.60% | 1% | Fit (limit) |
| ESC-V7a | Pioneer 10 power loss in 1987 | 2.42 W/yr | 2.6 | [1] | −6.9% | 5% | **Checked, miss** |
| ESC-V7b | Pioneer 10 power at the last signal | 62.3 W | under 60 | [2] | +2.3 W | 0 | **Checked, miss** |
| ESC-V8a | Radio margin, 16 bit/s at 80.2 au, April 2002 | +0.2 dB | 0 or more | [2] | | 0 | Fit (reserve) |

† Unconfirmed. "Fit (limit)" means the limit was set after a first run. "Fit (plane)" depends on the choice in section 3. "Fit (reserve)": this case first missed by 0.8 dB, and GNC-M16 then dropped its 2 dB reserve for telemetry at 40 bit/s or less. ESC-V3b passes only because 2% of an 18-month flight is 11 days. New Horizons uses the window planner with a flyby at 32.2 R_J, so it tests the tool behind section 6. Without any tuning, the reconstruction also puts Pioneer 10 at 82.06 au on the day of its last signal, where [2] gives 82.1.

**Error from the planet positions** (ESC-V4). JPL states errors of up to 400″ and 600,000 km for Jupiter and 600″ and 1,500,000 km for Saturn [3]. Applied one at a time, they move Pioneer 10's escape speed by up to 75 m/s and its 1987 distance by 0.15 au. For Voyager 1 they move the Jupiter flyby by up to 5,400 km and 19 h, and the 2012 distance by 0.30 au.

Cases that need the real implementation, for [document 13](../13-validation-plan.md). The venue for all four is a headless mission.

| Case | Quantity | Expected | Limit | Source |
|---|---|---|---|---|
| ESC-T1 | Voyager 1 at Jupiter on ORB-M1 | 5 March 1979, 12:05 UTC; 4.89 radii | 1 h, 0.1% | [4], JPL Horizons |
| ESC-T2 | Pioneer 10 at Jupiter on ORB-M1 | 4 December 1973, 02:25 UTC; 2.84 R_J | 1 h, 0.1% | [2], JPL Horizons |
| ESC-T3 | Position after 35 years of cruise at the fastest warp, against the same flight in Coast | Equal | 10 km per year | Foundations 4.3 |
| ESC-T4 | Voyager 1's heliopause crossing with the recorded solar cycle | 25 August 2012 | 2% of flight time, 0.7 years | [5] |

## 5. What the misses mean for the chosen fidelity

- **Approximate elements can plan a window but cannot fly it.** Their stated errors explain the 26 h and 1.0% at Jupiter. The game flies on DE440 (ORB-M1) and must meet 1 h and 0.1% in distance (ESC-T1, ESC-T2).
- **The planner must hand over to the integrator.** Adding Jupiter's pull during the approach lowers Pioneer 10's launch energy from 84.7 to 84.1 and its approach speed from 8.76 to 8.52 km/s. The window tables carry an error of that size.
- **Pioneer's generators faded faster than the model at the end.** THP-M15's SNAP-19 row keeps the Voyager aging exponent and fits one number, $b$ = 0.0805, to the 65 W point. It then loses power 7% too slowly in 1987 and is at least 2 W high at the last signal. The Pioneer lifetimes below are therefore generous by a year or two.
- **The radio model has no margin to spare at S band.** With the 70 m antenna's 63.3 dBi and 20 K, 0.3 dB of small losses and 0.1 dB of air at 30° elevation, Pioneer 10's last telemetry closes by 0.2 dB, and the 16 bit/s link ends at 82 au. With 2 dB held back it would end at 65 au.
- **Direction matters more than any of these.** The heliopause is measured only near the nose, the side facing the incoming interstellar gas. SWX-M14 labels the tail speculative and puts it at 310 au straight down the tail, with one standard deviation from 266 to 376 au and two from 237 to 474.

## 6. The player's probe

The draft vision ends its last era, Heliopause, with this flight. Voyager and ground-antenna values are those of THP-M15 and GNC-M16.

| Class | C3 limit | Closest flyby | Probe and a launcher of the period that could carry it | Power at launch | Radio |
|---|---|---|---|---|---|
| Pioneer | 93 | 2.84 R_J | About 220 kg on Atlas-Centaur with a solid stage | 160 W, four SNAP-19 units | 8 W at 2.3 GHz, 2.74 m dish |
| Voyager | 105 | 4.9 R_J | 825 kg on Titan IIIE-Centaur with a solid stage | 471 W, three units | 12.3 W at 8.4 GHz, 3.66 m dish |
| Fast | 150 | 4.9 R_J | About 410 kg on that Titan, or 6 t on a Saturn V with Centaur | Either | Either |

### What a designer needs

A window opens every 399 days, and each one sends the probe about 30° further around the sky. Windows fall into three groups by the angle between the outgoing path and the nose.

| | Good windows | Side windows | Tail windows |
|---|---|---|---|
| Launch years | 1955 to 1957, 1964 to 1969, 1976 to 1979 | 1959, 1963, 1971, 1975 | 1960 to 1962, 1972 to 1974 |
| Angle from the nose, Voyager class | 7° to 88° | 99° to 115° | 126° to 175° |
| Heliopause on that path | 109 to 137 au | 149 to 169 au | 189 to 312 au, speculative |
| **Voyager class:** years to the crossing; crossing year | 35 to 40; 1991 to 2015 | 44 to 47; 2005 to 2019 | 63 to 87; 2027 to 2060 |
| Its power at the crossing. It falls to 200 W after 57 years. | 249 to 265 W | 227 to 235 W | 139 to 186 W |
| Its 160 bit/s link | Closes into a 34 m antenna to 122 au, 64 m to 181 au, 70 m to 242 au | Needs 64 m or 70 m | Needs 70 m, and fails beyond 242 au |
| **Pioneer class:** years to the crossing; crossing year | 42 to 56; 2006 to 2032 | 45 to 73; 2009 to 2043 | 56 to 97; 2021 to 2068 |
| As flown, power falls below 60 W | 33 years after launch | The same | The same |
| As flown, the 16 bit/s link ends at 82 au into 70 m, or 66 au into 64 m | 27 to 35 years after launch | 26 to 29 years | 25 to 33 years |
| Generators for 60 W at the crossing | 5 to 7 SNAP-19 units, or 1 Voyager-type | 6 to 9, or 1 to 2 | 7 to 14, or 1 to 2 |
| What its radio can carry at the crossing. A 4 bit/s step reaches 164 au into 70 m and 132 au into 64 m. | 3.9 to 9.0 bit/s into 70 m, 2.5 to 5.8 into 64 m, 0.5 to 1.2 into 26 m | 2.0 to 6.5 into 70 m | 1.1 to 3.9 into 70 m |
| **Fast class:** years to the crossing; crossing year | 25 to 32; 1980 to 2008 | 29 to 45; 1988 to 2017 | 36 to 67; 1996 to 2039 |

The 60 W is what Pioneer 10 last ran on [2], and 200 W is our assumption for a Voyager-size probe: the model gives 221 W after 49 years, when Voyager 2 was still returning science from three instruments [8]. Both are for document 06 to confirm.

**The smallest probe that works** is a Pioneer-size probe with four changes. It carries one Voyager-type generator (157 W and 37.7 kg when new, 80 W after 42 years) or five to seven SNAP-19 units. Its telemetry has steps of 8, 4 and 2 bit/s below the 16 bit/s that flew. The agency has a 64 m or 70 m antenna with a 20 K receiver by the crossing year. And it leaves in a good window with at least the launch energy in the table below. Launch energy is worth most near the minimum:

| C3 limit, km²/s² | 90 | 93 | 95 | 100 | 105 | 120 | 150 |
|---|---|---|---|---|---|---|---|
| Speed to add above a 185 km orbit, km/s | 6.75 | 6.85 | 6.92 | 7.09 | 7.26 | 7.75 | 8.68 |
| Years to the heliopause, good windows | 47 to 61 | 44 to 53 | 42 to 50 | 38 to 44 | 35 to 40 | 29 to 35 | 25 to 32 |
| SNAP-19 units for 60 W on arrival | 6 to 8 | 6 to 7 | 5 to 6 | 5 to 6 | 5 | 4 to 5 | 4 |

This table uses a flyby at 4.9 R_J or farther. At C3 90 only 8 of the 13 good windows are open. One Voyager-type unit gives 60 W in every column.

Hardware of the late 1950s cannot report the crossing. A 5 W radio at 0.96 GHz with a 2.74 m dish and no coding, into GNC-M16's 26 m antenna of 1958 at 1,000 K, would send one bit in 21 minutes from 120 au. A player who launches in 1955 has until 1991 to build the ground station.

### Windows

| Window | Least C3 | Declination | From nose | Heliopause, au | Voyager class, years | Crosses | Watts then | Pioneer class, years | Crosses | SNAP-19 units for 60 W | Bit/s into 70 m | Fast class, years |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Oct 1955 | 91 | +29° | 31° | 112 | **35** | 1991 | 264 | 53 | 2008 | 7 | 7.2 | 25 |
| Nov 1956 | 87 | +18° | 58° | 120 | **37** | 1993 | 260 | 51 | 2008 | 6 | 5.8 | 25 |
| Dec 1957 | 77 | +3° | 84° | 134 | **39** | 1996 | 252 | 54 | 2011 | 7 | 4.2 | 26 |
| Jan 1959 | 77 | −13° | 112° | 164 | 46 | 2005 | 229 | 68 | 2026 | 9 | 2.3 | 29 |
| Mar 1960 | 81 | −25° | 143° | 242 | 67 | 2027 | 177 | 97 | 2056 | 14 | 1.1 | 36 |
| Apr 1961 | 84 | −29° | 175° | 312 | 87 | 2048 | 140 | 95 | 2055 | 14 | 2.2 | 59 |
| May 1962 | 85 | −25° | 127° | 192 | 67 | 2029 | 178 | 59 | 2021 | 7 | 3.5 | 67 |
| Jun 1963 | 81 | −6° | 104° | 154 | 46 | 2009 | 230 | 46 | 2009 | 6 | 6.2 | 45 |
| Jul 1964 | 82 | +10° | 67° | 124 | **38** | 2002 | 256 | 42 | 2006 | 5 | 8.2 | 32 |
| Aug 1965 | 88 | +26° | 30° | 112 | **35** | 2001 | 264 | 44 | 2009 | 6 | 9.0 | 27 |
| Oct 1966 | 91 | +32° | 7° | 109 | **35** | 2002 | 264 | 50 | 2016 | 6 | 8.3 | 25 |
| Nov 1967 | 91 | +28° | 34° | 113 | **36** | 2003 | 263 | 53 | 2020 | 7 | 6.9 | 25 |
| Dec 1968 | 86 | +16° | 62° | 122 | **37** | 2005 | 258 | 52 | 2020 | 6 | 5.6 | 25 |
| Dec 1969 | 75 | +1° | 88° | 137 | **40** | 2009 | 249 | 56 | 2025 | 7 | 3.9 | 26 |
| Jan 1971 | 78 | −14° | 115° | 169 | 47 | 2018 | 227 | 73 | 2043 | 9 | 2.0 | 29 |
| Mar 1972 | 81 | −26° | 148° | 268 | 75 | 2046 | 162 | 97 | 2068 | 14 | 1.1 | 38 |
| Apr 1973 | 84 | −29° | 174° | 312 | 87 | 2060 | 139 | 88 | 2061 | 12 | 2.3 | 66 |
| May 1974 | 84 | −23° | 126° | 189 | 63 | 2037 | 186 | 56 | 2030 | 7 | 3.9 | 63 |
| Jul 1975 | 80 | −4° | 99° | 149 | 44 | 2019 | 235 | 45 | 2020 | 6 | 6.5 | 42 |
| Jul 1976 | 83 | +14° | 61° | 122 | **37** | 2013 | 257 | 43 | 2019 | 5 | 8.4 | 31 |
| Sep 1977 | 89 | +27° | 26° | 111 | **35** | 2012 | 265 | 45 | 2022 | 6 | 9.0 | 27 |
| Oct 1978 | 92 | +32° | 10° | 110 | **35** | 2013 | 265 | 51 | 2029 | 6 | 8.2 | 25 |
| Nov 1979 | 90 | +26° | 39° | 114 | **36** | 2015 | 262 | 52 | 2032 | 6 | 6.8 | 25 |

Good windows are in bold. Declination, angle from the nose and heliopause distance are for the Voyager class. The other classes leave in a different direction, mostly by 25° to 35°, so their times don't follow the Voyager column: Pioneer 10 itself left in March 1972 at 168° from the nose and meets this model's heliopause only in 2096, at 313 au. The bit rate is what the Pioneer radio supports at its own crossing distance. A declination above the launch site's latitude (28.5° in Florida) costs payload.

In the good windows the Voyager class takes 530 to 580 days to Jupiter, arrives at 10.5 to 12.0 km/s relative to it, escapes the Sun at 13.8 to 15.7 km/s, and meets the termination shock at 80 to 88 au after 25 years. The heliopause swings by about 9 au over the solar cycle, and its scale is uncertain by 3%. Together they put two to three years on every date in the good windows.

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

These are for September 1977. SWX-M10 gives 48 and 285 krad for Pioneer 10's pass, which the probe outlived by 29 years. A probe with ordinary 10 krad parts and 1 cm of aluminum should stay outside 9 R_J, which adds about four years to a pass at 4.9 R_J.

### Launchers of the period

This table is only a check on what the player's own launcher gives when flown ([02](../02-propulsion.md)). Payloads are in kg (ESC-V6). The lower stages' contribution is fitted to one flight each, Pioneer 10 and Voyager 1, and no published curve was compared [7]. A 100 m/s error in the stages changes the payload by 5%.

| C3, km²/s² | 85 | 93 | 105 | 120 | 150 |
|---|---|---|---|---|---|
| Atlas-Centaur, solid stage | 253 | 218 | 173 | 128 | 63 |
| Titan IIIE-Centaur | 657 | 469 | 220 | 0 | 0 |
| Titan IIIE-Centaur, solid stage | 1,157 | 1,014 | 834 | 657 | 412 |
| Saturn V | 3,100 | 1,600 | 0 | 0 | 0 |
| Saturn V with Centaur (studied, not flown) | 14,500 | 13,000 | 11,100 | 9,200 | 6,400 |

### What ends its life

Power and radio are in the table above. Two other limits remain.

| Limit | Pioneer class | Voyager class | What keeps it alive |
|---|---|---|---|
| **Pointing** | 1.7 g of hydrazine per degree of turn. Beyond 100 au the dish can point at the Sun and lose only 0.2 dB. | Its 0.68° beam must follow Earth, or lose up to 5.9 dB | Spin the probe, or carry decades of hydrazine |
| **Electronics** | Four functions at FLR-M1's 150-year mean life: of a fleet without spares, 30% would still work after 45 years; with a switched-off spare of each, 85% | 39% and 90% after 35 years | Spares of everything, switched off until needed |

Fuel decay alone (plutonium-238, 87.7-year half-life) leaves 76% after 35 years. Aging of the thermocouples takes the rest, down to 36% for Pioneer's telluride and 56% for Voyager's silicon-germanium. Pioneer 10 most likely went silent when its bus voltage fell too low to run the transmitter [2]. The electronics figures are fleet statistics used to set FLR-M1, and that 150-year value is itself a fit to these three probes.

## 7. What the runtime must do

- **Regimes.** The probe launches in Live and cruises in Campaign, which uses the Coast integrator for interplanetary flight. The warp drops for the change of sphere of influence and the closest approach at Jupiter, where dose is added at 60 s steps. At the fastest warp the 35-year flight lasts 110 seconds of real time.
- **The crossing is an event.** The shock and heliopause crossings are found by solving distance minus $R(\hat u,t)$ of SWX-M14 for its time, so the date doesn't depend on warp, step or frame rate. The surface breathes and ripples, and a probe can cross more than once.
- **Reporting it.** The event log holds the true crossing. The player sees it only if an instrument detects the change in ENV's plasma and field values, POWER still feeds the instrument and transmitter, and LINK carries the data home. The signal takes 15 to 19 h from 110 to 137 au. A probe that crosses dead never reports.
- **Chance.** Nothing is drawn during the flight. Generator output and aging, and the life of each electronic unit, are hidden values fixed when the unit is built. The heliopause's ripples and Jupiter's day-to-day radiation come from the campaign seed as functions of place and time, and so does the solar cycle once the recorded index ends. The planner shows the crossing year with its band and never a reliability percentage.
- **Cost.** One cruising probe is one Coast-integrator object with steps of days. The 26-year window chart is about 200,000 Lambert solutions, roughly 0.4 billion operations, computed once in the background.

## 8. Open points

- Document 08: crossing dates from 2027 to 2068 rest on a tail of 310 au, which nobody has measured. Pioneer 10's measured dose at Jupiter has not been compared with SWX-M10's 48 and 285 krad.
- Document 05: GNC-M16 has no floor below which a receiver loses the carrier, so it lets a 26 m antenna take 1 bit/s from 120 au. Each radio also needs its ladder of rates stated.
- Document 06: the lowest bus power at which each class still runs its transmitter (60 W and 200 W here are assumptions), and a second late data point for the SNAP-19 row.
- Document 01: ORB-V30 should confirm ESC-V5 and ESC-T1 with JPL Horizons vectors.
- Unconfirmed values not listed in section 2: Pioneer's spin inertia, spin rate and thruster arm behind the hydrazine figure, and the 3 dB coding threshold.

## 9. Sources

Opened, except where noted:

1. Anderson, Laing, Lau, Liu, Nieto and Turyshev, [Study of the anomalous acceleration of Pioneer 10 and 11](https://arxiv.org/pdf/gr-qc/0104064), 2002. Power and radio were read; the orbit table in its appendix was cut off.
2. Turyshev and Toth, [The Pioneer Anomaly](https://arxiv.org/pdf/1001.3686), 2010.
3. JPL, [Approximate Positions of the Planets](https://ssd.jpl.nasa.gov/planets/approx_pos.html). Elements and stated errors.
4. NASA Space Science Data Coordinated Archive, [Voyager 1/2 Closest Approach Distances/Times](https://nssdc.gsfc.nasa.gov/planetary/voyager-periapse.html).
5. NASA, [Voyager: Interstellar Mission](https://science.nasa.gov/mission/voyager/interstellar-mission).
6. [New Horizons mission design](https://www2.boulder.swri.edu/pkb/ssr/ssr-mission-design.pdf), Southwest Research Institute copy.
7. NASA Historical Data Book, SP-4012 volume III, table [3.123](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table3.123.htm) for Pioneer 10. Tables [1.22](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table1.22.htm) and [1.35](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table1.35.htm), for launchers, were not opened.
8. NASA, [NASA Engineers Help Prolong Voyager 2's Science Mission](https://science.nasa.gov/blogs/voyager/2026/08/04/nasa-engineers-help-prolong-voyager-2s-science-mission/), August 2026.
9. JPL, [NASA Spacecraft Embarks on Historic Journey Into Interstellar Space](https://www.jpl.nasa.gov/news/nasa-spacecraft-embarks-on-historic-journey-into-interstellar-space), 2013.
