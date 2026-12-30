# Escape probe: Pioneer 10, Voyager 1 and the player's own

A probe built with the hardware of the 1970s can cross the heliopause, the edge of the Sun's bubble of solar wind, and report it. It has to leave in the right year, on enough rocket, with generators that last. **A Voyager-class probe that swings once past Jupiter reaches the heliopause 35 to 40 years after launch from a good window and still has about 250 W. A Pioneer-class probe takes 42 to 56 years from the same windows, and a straight copy of Pioneer 10 loses both its power and its radio link 27 to 35 years after launch.** A probe launched in October 1955 would cross in 1991, 40 years into a campaign that starts in 1951. One launched in September 1977 would cross in 2012. Windows in 1960 to 1962 and 1972 to 1974 send the probe down the tail of the bubble, where the same flight takes 63 to 87 years by the best estimate and 55 to 156 within the band that the planner draws.

| Decision | Reason |
|---|---|
| The final goal can be met with 1970s hardware, and a Voyager-class probe is the default design. | From a good window it arrives in 35 to 40 years with 249 to 265 W and a working link. |
| The launch planner shows four numbers for each launch date: crossing year, and the watts, bit rate and Jupiter dose that go with it. | The launch year decides the direction, and the direction changes the trip from 35 years to as much as 87. |
| A copy of Pioneer 10 fails. A probe of that size needs six or seven of its generators or one Voyager-type unit, slower telemetry steps, a quarter of its radio power kept in the carrier, and a 64 m or 70 m ground antenna that also sends to it. | Its power falls below what its transmitter needs after 32 years. Its slowest telemetry rate stops closing at 82 au, and the ground loses its carrier, the steady tone a receiver locks onto, at 130 au. The heliopause is at 109 au or more. |
| Probes fly on the full planetary ephemeris. The approximate planet positions used here serve only the planner. | They put Voyager 1 at Jupiter 26 hours early and 1.0% too close. |
| The planner shows every crossing date with a band, taken from the agency's own estimate of the heliopause ([document 14](../14-world-knowledge.md)). In the good windows the band is about 63 years wide once the solar wind has been measured near Earth, 16 once an earlier probe has crossed the heliopause, and 5.5 one year before the crossing. Down the tail it is up to 93 years wide for a Voyager-class probe and 104 for a Pioneer-class one, even when the distance toward the nose is known, and those dates are labeled speculative. | The heliopause moves by about 9 au with the solar cycle, and nobody has measured the tail. |
| Payload against launch energy comes from flying the player's own launcher. | The launcher table here is fitted to one flight each and is only a check. |

The numbers come from [check_mission_escape_probe.py](../checks/check_mission_escape_probe.py), which is evidence for the design and not game code. Of 15 comparisons with published values, 3 pass and 1 misses. The other 11 agree, but an input, the tolerance or the model itself was chosen with the result in view, so they are fits and don't count as passes ([foundations, section 9](../00-foundations.md#9-how-we-know-it-is-right)).

**What we put in.** *Pioneer 10, 3 March 1972.* The launch date and the published date, distance and inclination of its flyby of Jupiter. Two paths fit these, and the one was taken that gives the published plane of its later orbit. How fast its generators fade was fitted to what this probe reported in 1987 and after 29 years, and the radio model lost a reserve of 2 dB after this probe's link had missed. The error allowed for the shape of its later orbit and for its distance in 1987 was chosen after a first run.

**What we put in.** *Voyager 1, 5 September 1977.* The launch date, the published time and distance at Saturn, and an inclination there whose source we still have to find. So its flyby of Jupiter is a prediction, though the error allowed for its distance there was chosen after a first run. We don't know from which plane the inclination was measured. We took the one that puts the probe at the right distance in 2012, so its distances and speed out there prove little.

**What we put in.** *New Horizons, 19 January 2006.* The launch date, and the date and distance of its flyby of Jupiter. How fast it left the Earth is a result. Nothing was set, but the error allowed for its distance at Pluto was chosen after a first run.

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

C3 is launch energy: the square of the speed left after escaping Earth, in km²/s². R_J is Jupiter's radius, 71,492 km. Values marked unconfirmed were entered from memory and still need a source.

| Input | Value | Source |
|---|---|---|
| Planet positions | JPL approximate Keplerian elements, valid 1800 to 2050 | [3]. Document 01 found the Earth position within 11,400 km of JPL Horizons. |
| Pioneer 10 launch and closest approach | 3 March 1972, 01:49 UTC; 4 December 1973, 02:25 UTC | [2] |
| Pioneer 10 flyby | 203,240 km from the center (2.84 R_J), 13.8° to Jupiter's equator | [10] gives 2.84 radii of 71,372 km and 14°. Those move the 1987 distance by 0.01 au. |
| Pioneer 10 escape orbit, epoch 1 January 1987, 01:00 UTC | Semi-major axis −1,033,394,633 km, eccentricity 1.733593601, inclination 26.2489° and node −3.3757° on Earth's equator, distance 5,985,144,906 km | [1], table III |
| Voyager 1 launch | 5 September 1977, 12:56 UTC | [11] |
| Voyager 1 at Jupiter and Saturn | 5 March 1979, 12:05 UTC, 4.89 radii of 71,398 km; 12 November 1980, 23:46 UTC | [4] |
| Voyager 1 at Saturn | 184,300 km from the center, inclination 65.9°, taken as measured from the ecliptic | Distance [12]. The inclination is unconfirmed. |
| Voyager 1 beyond the planets | Termination shock at 94 au in December 2004; heliopause on 25 August 2012 at 121.7 au; 17.04 km/s in September 2012 | [5]; [5] [9] [13]; [11] |
| New Horizons | Launch 19 January 2006, 19:00 UTC, C3 157.75; Jupiter at 32.25 R_J on 28 February 2007; 32.9 au from the Sun at Pluto | [6]; hour of the Jupiter flyby, 05:43 UTC, from [14] |
| Pioneer power | 160 W at launch, about 65 W some 29 years later, losing 2.6 W/yr in 1987, under 60 W at the end | [1], [2] |
| Pioneer radio | 8 W, 2.74 m dish, 70 dBm radiated toward Earth, 16 to 2,048 bit/s; last telemetry on 27 April 2002 at 80 au, last signal on 23 January 2003 at 82.1 au | [2] |
| Probe and solid stage | 258 kg for Pioneer 10 and 822 kg for Voyager 1; solid stage 1,039.6 kg of propellant, 83.1 kg empty, 283.6 s | [7]; [15] |
| Centaur and Saturn V stages | Values in the script | Unconfirmed. [7] lists Centaur at 17,700 kg, 2.1 t more than used here, without saying what that includes. |

## 3. Method

**Reconstruction.** The probe moves under the Sun and the four giant planets. For Pioneer 10, the state at Jupiter is built from the published flyby distance and inclination, and the approach velocity is adjusted until the path, run backward, starts at Earth on the launch date. Earth's own pull is replaced by a launch speed. Voyager 1 must leave Earth on the launch date and pass Saturn at the published time, distance and inclination. Its Jupiter flyby is then a prediction.

**Two inputs were chosen by looking at the answer.** A flyby distance and inclination allow two paths, one leaving north of the ecliptic and one south. For Pioneer 10 the northward one matches the published orbit plane. The escape speed differs by only 2 m/s between them. For Voyager 1 the reference plane of the 65.9° is not known to us. Measured from Saturn's equator it puts the probe at 102 or 135 au in 2012. Measured from the ecliptic it gives 120.9 or 121.4 au, so the ecliptic and the northward path were taken. The Jupiter predictions don't depend on this choice.

**Windows.** A Lambert solver finds the path between two positions in a given time. The script solves 202,624 Earth-to-Jupiter pairs from 1955 to 1980 and gives each a flyby that turns the probe toward Jupiter's direction of motion, which adds the most speed. In the good windows no other flyby plane or distance shortens the trip by more than 3.9%. The trip ends where the path meets the SWX-M14 heliopause at average solar wind pressure, without its ripples.

## 4. Results against published values

All 15 cases are run by the design script. Limits of 1% for speed, 2% of flight time for event times and 5% for performance are foundations defaults.

| Case | Quantity | Computed | Published | Source | Error | Limit | Status |
|---|---|---|---|---|---|---|---|
| ESC-V2a | Pioneer 10 escape speed | 11.318 km/s | 11.332 | [1] | −0.13% | 1% | Checked, pass |
| ESC-V2b | Eccentricity | 1.7318 | 1.7336 | [1] | −0.10% | 1% | Fit (limit) |
| ESC-V2c | Inclination to Earth's equator | 26.28° | 26.25° | [1] | +0.03° | 0.5° | Fit (plane) |
| ESC-V2d | Node on Earth's equator | −3.46° | −3.38° | [1] | −0.08° | 0.5° | Fit (plane) |
| ESC-V2e | Distance, 1 January 1987 | 39.98 au | 40.01 | [1] | −0.07% | 1% | Fit (limit) |
| ESC-V3a | Voyager 1 distance at Jupiter | 345,575 km | 349,136 | [4] | −1.02% | 2% | Fit (limit) |
| ESC-V3b | Time of that flyby | 4 March 1979, 10:26 | 5 March, 12:05 | [4] | −25.6 h | 262 h | Checked, pass |
| ESC-V3c | Speed, 25 August 2012 | 17.00 km/s | 17.04 | [11] | −0.23% | 1% | Fit (plane) |
| ESC-V3d | Distance, 25 August 2012 | 121.44 au | 121.7 | [13] | −0.21% | 1% | Fit (plane) |
| ESC-V3e | Distance, 16 December 2004 | 93.92 au | 94 | [5] | −0.09% | 1% | Fit (plane) |
| ESC-V5a | New Horizons speed after escaping Earth | 12.594 km/s | 12.560 | [6] | +0.27% | 1% | Checked, pass |
| ESC-V5b | New Horizons distance at Pluto | 33.10 au | 32.9 | [6] | +0.60% | 1% | Fit (limit) |
| ESC-V7a | Pioneer 10 power loss in 1987 | 2.62 W/yr | 2.6 | [1] | +0.6% | 5% | Fit (model) |
| ESC-V7b | Pioneer 10 power at the last signal | 62.0 W | under 60 | [2] | +2.0 W | 0 | **Checked, miss** |
| ESC-V8a | Radio margin, 16 bit/s at 80.2 au, April 2002 | +0.2 dB | 0 or more | [2] | | 0 | Fit (reserve) |

"Fit (limit)" means the limit was set after a first run. "Fit (plane)" depends on the choice in section 3. "Fit (model)": THP-M15's row is fitted to this probe's output in 1987 and after 29 years. "Fit (reserve)": this case first missed by 0.8 dB, and GNC-M16 then dropped its 2 dB reserve for telemetry at 40 bit/s or less. ESC-V3b passes only because 2% of an 18-month flight is 11 days. New Horizons uses the window planner with a flyby at 32.2 R_J, so it tests the tool behind section 6. Without any tuning, the reconstruction also puts Pioneer 10 at 82.06 au on the day of its last signal, where [2] gives 82.1.

**Error from the planet positions** (ESC-V4). JPL states errors of up to 400″ and 600,000 km for Jupiter and 600″ and 1,500,000 km for Saturn [3]. Applied one at a time, they move Pioneer 10's escape speed by up to 75 m/s and its 1987 distance by 0.15 au. For Voyager 1 they move the Jupiter flyby by up to 5,400 km and 19 h, and the 2012 distance by 0.30 au.

Cases that need the real implementation, for [document 13](../13-validation-plan.md). The venue for all four is a headless mission.

| Case | Quantity | Expected | Limit | Source |
|---|---|---|---|---|
| ESC-T1 | Voyager 1 at Jupiter on ORB-M1 | 5 March 1979, 12:05 UTC; 4.89 radii | 1 h, 0.1% | [4], JPL Horizons |
| ESC-T2 | Pioneer 10 at Jupiter on ORB-M1 | 4 December 1973, 02:25 UTC; 2.84 radii of 71,372 km | 1 h, 0.1% | [2], [10], JPL Horizons |
| ESC-T3 | Position after 35 years of cruise at the fastest warp, against the same flight in Coast | Equal | 10 km per year | Foundations 4.3 |
| ESC-T4 | Voyager 1's heliopause crossing with the recorded solar cycle | 25 August 2012 | 2% of flight time, 0.7 years | [5] |

## 5. What the misses mean for the chosen fidelity

- **Approximate elements can plan a window but cannot fly it.** Their stated errors explain the 26 h and 1.0% at Jupiter. The game flies on DE440 (ORB-M1) and must meet 1 h and 0.1% in distance (ESC-T1, ESC-T2).
- **The planner must hand over to the integrator.** Adding Jupiter's pull during the approach lowers Pioneer 10's launch energy from 84.7 to 84.1 and its approach speed from 8.76 to 8.52 km/s. The window tables carry an error of that size.
- **Pioneer's generators were weaker at the end than the model says.** THP-M15's SNAP-19 row follows this probe in 1987 and at 29 years, then gives 63 W at the last telemetry and 62 W at the last signal, when the probe had less than 60. The Pioneer lifetimes below are therefore generous by at least a year.
- **The radio model has no margin to spare at S band.** With the 70 m antenna's 63.3 dBi and 20 K, 0.3 dB of small losses and 0.1 dB of air at 30° elevation, Pioneer 10's last telemetry closes by 0.2 dB, and the 16 bit/s link ends at 82 au. With 2 dB held back it would end at 65 au. The carrier measured in 1987 was 1.2 dB stronger than the model's, which a quieter station would explain (GNC-V16f).
- **Slower telemetry alone doesn't save Pioneer's radio.** The receiver must also hold the carrier. GNC-M16 puts about a tenth of Pioneer 10's power there and loses it beyond 130 au into a 70 m antenna, 104 au into 64 m and 48 au into 26 m, at any bit rate. That is for a two-way link, in which the probe sends a station's own signal back. On its own crystal oscillator, which wanders, the probe is lost at 65 au into 70 m.
- **Direction matters more than any of these.** The heliopause is measured only near the nose, the side facing the incoming interstellar gas. SWX-M14 labels the tail speculative.

## 6. The player's probe

The draft vision ends its last era, Heliopause, with this flight. Voyager and ground-antenna values are those of THP-M15 and GNC-M16.

| Class | C3 limit | Closest flyby | Probe and a launcher of the period that could carry it | Power at launch | Radio |
|---|---|---|---|---|---|
| Pioneer | 93 | 2.84 R_J | About 220 kg on Atlas-Centaur with a solid stage | 160 W, four SNAP-19 units | 8 W at 2.3 GHz, 2.74 m dish |
| Voyager | 105 | 4.9 R_J | 822 kg on Titan IIIE-Centaur with a solid stage | 471 W, three units | 12.3 W at 8.4 GHz, 3.66 m dish |
| Fast | 150 | 4.9 R_J | About 410 kg on that Titan, or 6 t on a Saturn V with Centaur | Either | Either |

### What a designer needs

A window opens every 399 days, and each one sends the probe about 30° further around the sky. Windows fall into three groups by the angle between the outgoing path and the nose.

| | Good windows | Side windows | Tail windows |
|---|---|---|---|
| Launch years | 1955 to 1957, 1964 to 1969, 1976 to 1979 | 1959, 1963, 1971, 1975 | 1960 to 1962, 1972 to 1974 |
| Angle from the nose, Voyager class | 7° to 88° | 99° to 115° | 126° to 175° |
| Heliopause on that path | 109 to 137 au | 149 to 169 au | 189 to 312 au, speculative |
| **Voyager class:** years to the crossing; crossing year | 35 to 40; 1991 to 2015 | 44 to 47; 2005 to 2019 | 63 to 87; 2027 to 2060 |
| Its power at the crossing. It falls to 200 W after 57 years. | 249 to 265 W | 227 to 235 W | 139 to 186 W, too little. It needs four or five units. |
| Its radio. 160 bit/s reaches 122 au into a 34 m antenna, 181 au into 64 m and 242 au into 70 m. 40 bit/s, a slower step it already has, reaches twice as far. | Works into all three | Works into all three, at 80 bit/s or less into 34 m | Works into 64 m and 70 m, at 40 bit/s from the farthest |
| **Pioneer class:** years to the crossing; crossing year | 42 to 56; 2006 to 2032 | 45 to 73; 2009 to 2043 | 56 to 97; 2021 to 2068 |
| As flown, power falls below 60 W | 32 years after launch | The same | The same |
| As flown, the 16 bit/s link ends at 82 au into 70 m, or 66 au into 64 m | 27 to 35 years after launch | 26 to 29 years | 25 to 33 years |
| Generators for 60 W at the crossing | 6 or 7 SNAP-19 units, or 1 Voyager-type | 6 to 10, or 1 to 2 | 7 to 16, or 1 to 2 |
| Over a two-way link, with slower steps but a tenth of its power in the carrier, contact ends at 130 au into 70 m, or 104 au into 64 m | Enough in 9 of 13 windows into 70 m, in none into 64 m | Enough in 1 of 4 into 70 m | Never enough |
| Over the same link, with a quarter in the carrier, 4 bit/s reaches 150 au into 70 m and 121 au into 64 m, and 2 bit/s reaches 206 au and 166 au | Enough in every window, but only just into 64 m for 1969 | Enough in 2 of 4 | Enough in 2 of 6 into 70 m |
| The most it could carry at the crossing if the split were chosen for that distance | 3.7 to 9.3 bit/s into 70 m, 2.1 to 5.8 into 64 m, under 1 into 26 m | 1.6 to 6.6 into 70 m | 0.5 to 3.6 into 70 m |
| **Fast class:** years to the crossing; crossing year | 25 to 32; 1980 to 2008 | 29 to 45; 1988 to 2017 | 36 to 67; 1996 to 2039 |

The 60 W and 200 W are the least powers for a working transmitter in THP-M15. With three units the model gives 221 W after 49 years, when Voyager 2 was still returning science from three instruments [8].

**The smallest probe that works** is a Pioneer-size probe with four changes. It carries one Voyager-type generator (157 W and 37.7 kg when new, 80 W after 42 years) or six to seven SNAP-19 units. Its telemetry has steps of 8, 4 and 2 bit/s below the 16 bit/s that flew, and a quarter of its power stays in the carrier. The agency has a 64 m or 70 m antenna, a 20 K receiver and a 0.2 Hz carrier loop, which is how narrowly it can track the carrier, by the crossing year. The link is two-way. So a station has been sending to the probe one round trip before, 30 to 33 hours at 110 to 120 au. And it leaves in a good window with at least the launch energy in the table below.

The antenna is a ground facility that the player builds. GNC-M16 dates the real ones. With the 0.5 Hz loop of 1973 to 1995, which was seldom used, the same 2 bit/s reaches only 130 au into 70 m and 104 au into 64 m. A probe that nobody sends to, with half its power in the carrier, reaches 146 au into 70 m and 117 au into 64 m at 2 bit/s. Launch energy is worth most near the minimum:

| C3 limit, km²/s² | 90 | 93 | 95 | 100 | 105 | 120 | 150 |
|---|---|---|---|---|---|---|---|
| Speed to add above a 185 km orbit, km/s | 6.75 | 6.85 | 6.92 | 7.09 | 7.26 | 7.75 | 8.68 |
| Years to the heliopause, good windows | 47 to 61 | 44 to 53 | 42 to 50 | 38 to 44 | 35 to 40 | 29 to 35 | 25 to 32 |
| SNAP-19 units for 60 W on arrival | 6 to 8 | 6 to 7 | 6 | 5 to 6 | 5 | 4 to 5 | 4 to 5 |

This table uses a flyby at 4.9 R_J or farther. At C3 90 only 8 of the 13 good windows are open. One Voyager-type unit gives 60 W in every column.

Hardware of the late 1950s cannot report the crossing, or even the flyby of Jupiter. With a 5 W radio at 0.96 GHz and a 2.74 m dish, GNC-M16's 26 m antenna of 1958, at 1,500 K and with a 10 Hz loop, loses the carrier 0.3 au out. At 120 au the signal is 51 dB too weak. With the amplifiers of 1962 it holds to 1.7 au. Pioneer's radio into the 26 m antenna of 1964 holds to 4.8 au, which is enough for Jupiter only while Earth is on the near side of the Sun, and into the 64 m antenna of 1966 to 17 au. The narrow loop of 1967 doubles that, to 9.5 and 34 au. In 1976 the plan for the real probe expected its 16 bit/s to end at 22 au, or at 25 with the loop at its narrow setting [16]. Both lie between our 17 and 34. In the plan a wide loop costs the data some strength, 1 dB here, while our rule has a hard edge. A player who launches in October 1955 has until 1991 to build the station that hears a Voyager-class crossing, and until 2008 for a Pioneer-class one.

### Windows

| Window | Least C3 | Declination | From nose | Heliopause, au | Voyager class, years | Crosses | Watts then | Pioneer class, years | Crosses | SNAP-19 units for 60 W | Bit/s into 70 m | Fast class, years |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Oct 1955 | 91 | +29° | 31° | 112 | **35** | 1991 | 264 | 53 | 2008 | 7 | 7.3 | 25 |
| Nov 1956 | 87 | +18° | 58° | 120 | **37** | 1993 | 260 | 51 | 2008 | 7 | 5.8 | 25 |
| Dec 1957 | 77 | +3° | 84° | 134 | **39** | 1996 | 252 | 54 | 2011 | 7 | 4.0 | 26 |
| Jan 1959 | 77 | −13° | 112° | 164 | 46 | 2005 | 229 | 68 | 2026 | 9 | 1.9 | 29 |
| Mar 1960 | 81 | −25° | 143° | 242 | 67 | 2027 | 177 | 97 | 2056 | 16 | 0.5 | 36 |
| Apr 1961 | 84 | −29° | 175° | 312 | 87 | 2048 | 140 | 95 | 2055 | 16 | 1.8 | 59 |
| May 1962 | 85 | −25° | 127° | 192 | 67 | 2029 | 178 | 59 | 2021 | 8 | 3.2 | 67 |
| Jun 1963 | 81 | −6° | 104° | 154 | 46 | 2009 | 230 | 46 | 2009 | 6 | 6.2 | 45 |
| Jul 1964 | 82 | +10° | 67° | 124 | **38** | 2002 | 256 | 42 | 2006 | 6 | 8.4 | 32 |
| Aug 1965 | 88 | +26° | 30° | 112 | **35** | 2001 | 264 | 44 | 2009 | 6 | 9.3 | 27 |
| Oct 1966 | 91 | +32° | 7° | 109 | **35** | 2002 | 264 | 50 | 2016 | 7 | 8.6 | 25 |
| Nov 1967 | 91 | +28° | 34° | 113 | **36** | 2003 | 263 | 53 | 2020 | 7 | 7.0 | 25 |
| Dec 1968 | 86 | +16° | 62° | 122 | **37** | 2005 | 258 | 52 | 2020 | 7 | 5.5 | 25 |
| Dec 1969 | 75 | +1° | 88° | 137 | **40** | 2009 | 249 | 56 | 2025 | 7 | 3.7 | 26 |
| Jan 1971 | 78 | −14° | 115° | 169 | 47 | 2018 | 227 | 73 | 2043 | 10 | 1.6 | 29 |
| Mar 1972 | 81 | −26° | 148° | 268 | 75 | 2046 | 162 | 97 | 2068 | 16 | 0.5 | 38 |
| Apr 1973 | 84 | −29° | 174° | 312 | 87 | 2060 | 139 | 88 | 2061 | 14 | 1.9 | 66 |
| May 1974 | 84 | −23° | 126° | 189 | 63 | 2037 | 186 | 56 | 2030 | 7 | 3.6 | 63 |
| Jul 1975 | 80 | −4° | 99° | 149 | 44 | 2019 | 235 | 45 | 2020 | 6 | 6.6 | 42 |
| Jul 1976 | 83 | +14° | 61° | 122 | **37** | 2013 | 257 | 43 | 2019 | 6 | 8.7 | 31 |
| Sep 1977 | 89 | +27° | 26° | 111 | **35** | 2012 | 265 | 45 | 2022 | 6 | 9.3 | 27 |
| Oct 1978 | 92 | +32° | 10° | 110 | **35** | 2013 | 265 | 51 | 2029 | 7 | 8.4 | 25 |
| Nov 1979 | 90 | +26° | 39° | 114 | **36** | 2015 | 262 | 52 | 2032 | 7 | 6.9 | 25 |

Good windows are in bold. Declination, angle from the nose and heliopause distance are for the Voyager class. The other classes leave in a different direction, mostly by 25° to 35°, so their times don't follow the Voyager column: Pioneer 10 itself left in March 1972 at 168° from the nose and meets this model's heliopause only in 2096, at 313 au. The bit rate is the most that Pioneer's radio could carry at its own crossing distance, with its power split for that distance. A declination above the launch site's latitude (28.5° in Florida) costs payload.

In the good windows the Voyager class takes 530 to 580 days to Jupiter, arrives at 10.5 to 12.0 km/s relative to it, escapes the Sun at 13.8 to 15.7 km/s, and meets the termination shock at 80 to 88 au after 25 years. The heliopause swings by about 9 au over the solar cycle. For an agency that knew its mean distance to 3%, that would leave a 99% band 7.5 years wide on every date in the good windows. The bands that an agency really has at each stage are wider, and stand in [WLD-M1](../14-world-knowledge.md#the-edge-of-the-heliosphere). The error in the distance is shared by all windows, so the planner knows which window crosses sooner far better than it knows either date.

### Dates down the tail

More than 120° from the nose, the heliopause depends on the tail factor $T$ of SWX-M14. The campaign seed fixes its true value, which nobody sees. The agency's estimate in document 14 has a median of 1 and a spread of 0.4 in the logarithm, so the range that holds the true value 99 times in 100 runs from 0.36 to 2.80. The table gives the value for $T$ = 1 and, in brackets, that 99% range for the same path. It is the one band the planner draws. Straight down the tail it runs from 225 to 554 au, where the 90% range is 247 to 437 au.

| Window | Voyager class: heliopause, au | Crosses | Watts then, three units | Pioneer class: heliopause, au | Crosses | Fast class crosses |
|---|---|---|---|---|---|---|
| Jan 1959 | Not in the tail | 2005 | 229 | 215 (191 to 282) | 2026 (2019 to 2048) | 1988 |
| Mar 1960 | 242 (200 to 358) | 2027 (2015 to 2059) | 177 (205 to 121) | 312 (225 to 553) | 2056 (2029 to 2133) | 1996 |
| Apr 1961 | 312 (225 to 554) | 2048 (2023 to 2116) | 140 (187 to 64) | 220 (193 to 296) | 2055 (2043 to 2090) | 2020 (2006 to 2058) |
| May 1962 | 192 (183 to 217) | 2029 (2025 to 2038) | 178 (185 to 159) | Not in the tail | 2021 | 2029 (2025 to 2038) |
| Jan 1971 | Not in the tail | 2018 | 227 | 230 (196 to 325) | 2043 (2032 to 2074) | 2000 |
| Mar 1972 | 268 (210 to 431) | 2046 (2030 to 2092) | 162 (197 to 95) | 312 (225 to 554) | 2068 (2041 to 2145) | 2009 |
| Apr 1973 | 312 (225 to 554) | 2060 (2036 to 2129) | 139 (186 to 64) | 215 (191 to 282) | 2061 (2051 to 2090) | 2039 (2021 to 2090) |
| May 1974 | 189 (182 to 210) | 2037 (2034 to 2044) | 186 (192 to 171) | Not in the tail | 2030 | 2037 (2034 to 2044) |

A Voyager-class probe sent straight down the tail needs five units for 200 W at the middle date and ten at the late edge. The fast class avoids the tail in 1960 and 1972. A crossing down the tail is the only reading that narrows $T$.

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
| Atlas-Centaur, solid stage | 253 | 218 | 173 | 128 | 64 |
| Titan IIIE-Centaur | 650 | 462 | 214 | 0 | 0 |
| Titan IIIE-Centaur, solid stage | 1,152 | 1,010 | 831 | 654 | 411 |
| Saturn V | 3,100 | 1,600 | 0 | 0 | 0 |
| Saturn V with Centaur (studied, not flown) | 14,500 | 13,000 | 11,100 | 9,200 | 6,400 |

### What ends its life

Power and radio are in the table above. Two other limits remain.

| Limit | Pioneer class | Voyager class | What keeps it alive |
|---|---|---|---|
| **Pointing** | 1.7 g of hydrazine per degree of turn. Beyond 100 au the dish can point at the Sun and lose only 0.2 dB. | Its 0.68° beam must follow Earth, or lose up to 5.9 dB | Spin the probe, or carry decades of hydrazine |
| **Electronics** | Four functions at FLR-M1's 150-year mean life: of a fleet without spares, 30% would still work after 45 years; with a switched-off spare of each, 85% | 39% and 90% after 35 years | Spares of everything, switched off until needed |

Fuel decay alone (plutonium-238, 87.7-year half-life) leaves 76% after 35 years. Aging of the thermocouples takes the rest, down to 35% for Pioneer's telluride and 56% for Voyager's silicon-germanium. Pioneer 10 most likely went silent when its bus voltage fell too low to run the transmitter [2]. The electronics figures are fleet statistics used to set FLR-M1, and that 150-year value is itself a fit to these three probes.

## 7. What the runtime must do

- **Regimes.** The probe launches in Live and cruises in Campaign, which uses the Coast integrator for interplanetary flight. The warp drops for the change of sphere of influence and the closest approach at Jupiter, where dose is added at 60 s steps. At the fastest warp the 35-year flight lasts 110 seconds of real time. Held in Coast it would last 3.1 hours.
- **The crossing is an event.** The shock and heliopause crossings are found by solving distance minus $R(\hat u,t)$ of SWX-M14 for its time, so the date doesn't depend on warp, step or frame rate. The surface breathes and ripples, and a probe can cross more than once.
- **Reporting it.** The event log holds the true crossing. The player sees it only if an instrument detects the change in ENV's plasma and field values, POWER still feeds the instrument and transmitter, and LINK carries the data home. The signal takes 15 to 19 h from 110 to 137 au. A probe that crosses dead never reports.
- **Chance.** Nothing is drawn during the flight. Generator output and aging, and the life of each electronic unit, are hidden values fixed when the unit is built. The heliopause's ripples and tail factor and Jupiter's day-to-day radiation come from the campaign seed, and so does the solar cycle once the recorded index ends.
- **What the planner shows.** It works from the agency's estimate of the heliosphere (WLD-M1), never from the true surface, and shows the crossing year with its band and no reliability percentage. The dates on this page use the true mean shape, which the planner reaches once the agency's estimate has closed on it.
- **Cost.** One cruising probe is one Coast-integrator object with steps of days. The 26-year window chart is about 200,000 Lambert solutions, roughly 0.4 billion operations, computed once in the background.

## 8. Open points

- Document 08: Pioneer 10's measured dose at Jupiter has not been compared with SWX-M10's 48 and 285 krad.
- Document 01: ORB-V30 should confirm ESC-V5 and ESC-T1 with JPL Horizons vectors.
- Unconfirmed values not listed in section 2: the 220 s specific impulse behind the hydrazine figure (spin inertia, spin rate and thruster arm are from [1]). GNC-M16's 3 dB coding threshold is Tuned.

## 9. Sources

Opened, except that [13] was read as an abstract:

1. Anderson, Laing, Lau, Liu, Nieto and Turyshev, [Study of the anomalous acceleration of Pioneer 10 and 11](https://arxiv.org/pdf/gr-qc/0104064), 2002. Power, radio, spin and the orbit table of its appendix.
2. Turyshev and Toth, [The Pioneer Anomaly](https://arxiv.org/pdf/1001.3686), 2010.
3. JPL, [Approximate Positions of the Planets](https://ssd.jpl.nasa.gov/planets/approx_pos.html). Elements and stated errors.
4. NASA Space Science Data Coordinated Archive, [Voyager 1/2 Closest Approach Distances/Times](https://nssdc.gsfc.nasa.gov/planetary/voyager-periapse.html).
5. NASA, [Voyager: Interstellar Mission](https://science.nasa.gov/mission/voyager/interstellar-mission).
6. [New Horizons mission design](https://www2.boulder.swri.edu/pkb/ssr/ssr-mission-design.pdf), Southwest Research Institute copy.
7. NASA Historical Data Book, SP-4012 volume III, tables [3.123](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table3.123.htm) for Pioneer 10, [3.127](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table3.127.htm) for Voyager 1 and [1.35](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table1.35.htm) for Titan IIIE-Centaur.
8. NASA, [NASA Engineers Help Prolong Voyager 2's Science Mission](https://science.nasa.gov/blogs/voyager/2026/08/04/nasa-engineers-help-prolong-voyager-2s-science-mission/), August 2026.
9. JPL, [NASA Spacecraft Embarks on Historic Journey Into Interstellar Space](https://www.jpl.nasa.gov/news/nasa-spacecraft-embarks-on-historic-journey-into-interstellar-space), 2013.
10. G. Mead, NASA Goddard, [Magnetic Coordinates for the Pioneer 10 Jupiter Encounter](https://ntrs.nasa.gov/api/citations/19740021138/downloads/19740021138.pdf), NASA TM X-70703, 1974.
11. Wikipedia, [Voyager 1](https://en.wikipedia.org/wiki/Voyager_1). Read December 2026.
12. NASA Planetary Data System, [Voyager mission catalog file](https://pds.nasa.gov/data/pds3/backup/202104-rings/zzold/missionVoyager.CAT).
13. W. Webber, F. McDonald et al., [At Voyager 1 Starting on about August 25, 2012 at a Distance of 121.7 AU From the Sun, a Sudden Disappearance of Anomalous Cosmic Rays and an Unusually Large Sudden Increase of Galactic Cosmic Ray H and He Nuclei and Electron Occurred](https://arxiv.org/abs/1212.0883), 2012.
14. Wikipedia, [New Horizons](https://en.wikipedia.org/wiki/New_Horizons). Read December 2026.
15. Wikipedia, [Star 37](https://en.wikipedia.org/wiki/Star_37). Read December 2026. Row for the TE-M-364-4.
16. D. J. Mudgway, [Uplink-Downlink: A History of the Deep Space Network](https://www.nasa.gov/wp-content/uploads/2023/04/sp-4227.pdf), NASA SP-4227, 2001 (year from memory). Chapter 3, for the 64 m antenna as it was in 1976.
