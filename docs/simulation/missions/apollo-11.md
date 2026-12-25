# Apollo 11 reconstruction

The engineering-level (F2) models chosen in the domain documents reproduce Apollo 11 from launch to parachute altitude, with 36 of 46 cases inside tolerance. Peak entry deceleration comes out at 6.42 g against 6.56 g flown, and the speed at entry interface within 0.3 ft/s. Ten cases miss. [Section 5](#5-what-the-misses-mean) takes them in turn. One has no explanation yet, and for the third stage's second burn and the time of Mach 1 we have only a suspected cause.

**The published values still need checking against their sources.** The NASA pages were found by search but could not be opened while this was written, so the flight values were entered from memory. Treat every "published" figure here as (unconfirmed), and treat a pass as provisional until someone has compared the digits. [Inputs](#2-inputs-and-how-far-to-trust-them) says which of them have been cross-checked, and how.

The numbers come from [check_mission_apollo.py](../checks/check_mission_apollo.py), which is evidence for the design and not game code.

## 1. What this flight tests

This is the first reference mission in [foundations section 9](../00-foundations.md#reference-missions). One flight uses most of the flight models, in conditions from full sea-level pressure to lunar orbit.

| Phase | Models | Document | Level |
|---|---|---|---|
| Ascent to parking orbit | PRP-M2 thrust, PRP-M8 inlet pressure, AER-M1 standard atmosphere, GNC-M9 pitch program | [02](../02-propulsion.md), [04](../04-aerodynamics-atmospheres-entry.md), [05](../05-attitude-guidance-navigation-communication.md) | F2, inlet F1 |
| Translunar injection | ORB-M4 coast, ORB-M10 finite burn | [01](../01-orbital-mechanics.md), 02 | F2 |
| Coasts to and from the Moon | ORB-M1 body positions, ORB-M4 integrator, ORB-M6 frames | 01 | F2 |
| Lunar orbit insertion and return burn | ORB-M10, PRP-M2 | 01, 02 | F2 |
| Powered descent | GNC-M10 landing guidance | 05 | F2 |
| Ascent from the Moon | GNC-M9, PRP-M2 | 05, 02 | F2 |
| Entry | AER-M1, AER-M11 three-degree-of-freedom entry | 04 | F2 |

It doesn't test rotation, slosh, structural margins, heating, navigation error or crew systems. Document 04 checks the heating on this same entry as AER-V21.

## 2. Inputs, and how far to trust them

| Input | Values | Meant to come from | Cross-check made here |
|---|---|---|---|
| Stage and vehicle masses at ignition | 2,938,315 kg in total, split into dry mass and each propellant | [1] | Parts add to the published totals exactly, to the pound |
| State at translunar injection | 180.581 n mi, 35,545.6 ft/s, 7.367° | [1] | Gives the separately published orbital energy to 1 part in 100,000. Document 01's author opened this page and has the same digits. |
| States at the first midcourse correction | Before: 109,475.3 n mi, 5,025.0 ft/s. After: 109,477.2 n mi, 5,010.0 ft/s | [1], [2] | The altitude and speed before the correction match document 01. Both states lead to the published arrival times within 6 s. |
| States at lunar orbit insertion and at the return burn | Position, speed, angles | [1], [2] | The insertion state, run backward 49 h, meets the midcourse state within 7 n mi and 0.2 ft/s |
| S-IVB thrust | 202,603 lbf and 201,061 lbf | [1] | The first figure is also in document 05's check |
| Lunar module masses and descent ignition state, entry state | 33,401.6 lb, 48,814 ft (14.9 km) and 5,560 ft/s at descent ignition; 36,194.4 ft/s, −6.48° at entry | [1], [2], [5] | Same digits in the checks for documents 04 and 05 |
| Event times | See results | [1], [3] | None, apart from those used in the arcs above |
| First-stage engine specific impulse | 265 s at sea level, 304.1 s in vacuum | [Document 02](../02-propulsion.md) | Read there from a university page |
| Nominal specific impulse: second-stage J-2, third-stage J-2, service, descent and ascent engines. Second-stage and service engine thrust. | 424, 427, 314.5, 303 and 310 s; 230,000 lbf per J-2 and 20,500 lbf | Memory | None that is independent |
| Saturn V drag against Mach number, unused propellant at each cutoff, propellant burned before release, hydrogen vented in orbit, crew altitude calls | In the script | Memory | None. These are the weakest inputs. |

Two conventions in the published tables matter. Altitude at injection is measured from the ellipsoid, not from a sphere: only that reading reproduces the published energy. Headings in the lunar state tables are measured from Earth's north axis and not the Moon's. Reading them the other way makes the return trajectory pass 32,000 km above Earth.

## 3. Method

Each phase starts from the published state at its beginning, so an error stays in the phase that made it. The exception is the launch, which runs without a reset from release to orbit.

The coasts use point-mass gravity from Earth, Moon and Sun plus Earth's oblateness (its equatorial bulge, J₂), integrated with the method of ORB-M4. The script's Moon position is a truncated series that agrees with JPL Horizons within 10 km on three test dates. The game would use the JPL ephemeris.

Some inputs were fitted to published values. The fitted quantities are not counted as results.

| Phase | Fitted or prescribed | To match |
|---|---|---|
| First stage | One pitch-over angle, 1.13° | Altitude at first-stage cutoff |
| Second and third stage | Two constants of a linear tangent steering law | Altitude and flight-path angle at insertion |
| Translunar injection | Pitch angle and its rate | Altitude and flight-path angle at injection |
| Lunar orbit insertion | Fixed pitch and yaw | Flight-path angle at cutoff; an orbit plane that contains the landing site |
| Descent | Ignition point. The last 145 s follow the crew's altitude and speed calls. | Throttle-down 121 s before the approach phase |
| Lunar ascent | Two steering constants | Insertion altitude and climb rate |
| Return burn | Fixed pitch and yaw; engine thrust taken from the insertion burn | Flight-path angle and orbit plane at cutoff |
| Transearth coast | Size of one correction at 150:29:57 | Entry angle of −6.48° |
| Entry | One bank angle after the first peak, 71.2° | Range of 1,497 n mi |

Burns end when the published cutoff speed is reached. Burn times, propellant and velocity change are therefore predictions, and speeds at those cutoffs are not. Tolerances are the defaults in foundations where one exists: 2% on event times, 1% on velocities, 10% on loads. We chose the others: 5% on orbit altitudes, 2% on masses, 1° on position and 0.5° on inclination, all before the first full run. The limits on the Moon's position (20 km), on closest approach (50 km) and on its time after the correction (0.2%) were set after exploratory runs had shown the size of those errors. For scale, rounding of the published midcourse state alone is worth 19 km at the Moon.

## 4. Results

Units are those of the published tables, so that the digits can be compared directly. One nautical mile (n mi) is 1.852 km.

### Launch and translunar injection

| Case | Quantity | Computed | Published | Error | Result |
|---|---|---|---|---|---|
| APO-V0a | Moon position in this script against Horizons, km | 9.5 | 0 | 20 km allowed | Pass |
| APO-V1a | First-stage cutoff, s | 164.9 | 161.63 | +2.0% | Pass, at the limit |
| APO-V1b | Speed at that cutoff, ft/s | 9,002 | 9,068.6 | −0.7% | Pass |
| APO-V1c | Mach 1, s | 67.8 | 66.3 | +2.3% | **Miss** |
| APO-V1d | Maximum dynamic pressure, time, s | 78.8 | 83.0 | −5.1% | **Miss** |
| APO-V1e | Maximum dynamic pressure, lb/ft² | 670 | 735.17 | −8.9% | Pass |
| APO-V1f | Peak first-stage acceleration, g | 3.83 | 3.94 | −2.7% | Pass |
| APO-V1g | Second-stage burn, s | 384.7 | 384.22 | +0.1% | Pass |
| APO-V1h | Peak second-stage acceleration, g | 1.82 | 1.82 | +0.1% | Pass |
| APO-V1i | Speed at second-stage cutoff, ft/s | 22,767 | 22,690.8 | +0.3% | Pass |
| APO-V1j | Altitude there, n mi | 101.87 | 101.142 | +0.7% | Pass |
| APO-V1k | Third-stage first burn, s | 143.8 | 147.13 | −2.3% | **Miss** |
| APO-V1l | Orbital cutoff, no reset since release, s | 699.7 | 699.33 | +0.1% | Pass |
| APO-V1m | Mass in orbit, lb | 299,406 | 297,848 | +0.5% | Pass |
| APO-V1n | Inclination, no yaw steering, deg | 31.91 | 32.521 | −0.61° | **Miss** |
| APO-V2a | Third-stage second burn, s | 333.0 | 346.83 | −4.0% | **Miss** |
| APO-V2b | Longitude at injection, deg | −165.37 | −164.84 | −0.53° | Pass |
| APO-V2c | Latitude at injection, deg | 9.74 | 9.98 | −0.24° | Pass |

### Coast to the Moon, and what patched conics would have done

| Case | Quantity | Computed | Published | Error | Result |
|---|---|---|---|---|---|
| APO-V3a | Closest approach, coasting from injection, h:min:s | 75:15:53 | 75:05:21 | +0.24% of the coast | Pass |
| APO-V3b | Altitude then, km | 1,211 | 1,660 | −449 km | **Miss** |
| APO-V3f | Altitude from the state just before the correction, km | 348 | 333 | +14 km | Pass |
| APO-V3c | Closest approach after the correction | 75:53:30 | 75:53:35 | −5 s, 0.2% allowed | Pass |
| APO-V3d | Altitude then, km | 101 | 114 | −13 km | Pass |
| APO-V3e | Speed at insertion ignition, ft/s | 8,269 | 8,250 | +0.2% | Pass |

A patched conic uses only Earth's gravity up to the Moon's sphere of influence, 66,183 km from the Moon, and only the Moon's inside it.

| Same starting state | N-body | Patched conic | Patched-conic error |
|---|---|---|---|
| Injection | 1,211 km at 75:15:53 | 3,666 km at 75:36:03 | +2,455 km, 20 min late |
| After the midcourse correction | 101 km at 75:53:30 | 901 km at 76:51:00 | +800 km, 58 min late |

A crew relying on the second row would be nearly an hour late for a burn made behind the Moon. In the N-body model, leaving out the Sun changes closest approach by 196 km, and leaving out Earth's oblateness changes it by 1,573 km.

### Lunar orbit, landing and lunar ascent

| Case | Quantity | Computed | Published | Error | Result |
|---|---|---|---|---|---|
| APO-V4a | Insertion burn at nominal thrust, s | 370.9 | 357.53 | +3.8% | **Miss** |
| APO-V4b | Propellant used, lb | 24,179 | 24,024 | +0.6% | Pass |
| APO-V4c | Velocity change, ft/s | 2,934 | 2,917.5 | +0.6% | Pass |
| APO-V4d, e | Orbit, n mi | 167.5 by 59.6 | 169.7 by 60.0 | −1.3%, −0.7% | Pass, both |
| APO-V5a | Approach phase begins, s after ignition | 514 | 507 | +1.4% | Pass |
| APO-V5b | Touchdown if left automatic, s | 720 | 714 (flight plan) | +0.8% | Pass |
| APO-V5c | Passing 400 ft, s | 642 | 610 | +5.3% | **Miss** |
| APO-V5d | Touchdown as flown, s | 786.9 | 754.7 | +4.3% | **Miss** |
| APO-V5e | Mass at touchdown, lb | 16,043 | 16,153.2 | −0.7% | Pass |
| APO-V5f | Descent propellant left, lb | 543 | 770 | −227 lb, 1.2% of the load (2% allowed) | Pass |
| APO-V6a | Lunar ascent burn, s | 434.0 | 434.9 | −0.2% | Pass |
| APO-V6b | Mass at insertion, lb | 5,876 | 5,928.6 | −0.9% | Pass |
| APO-V6c, d | Orbit, n mi | 48.3 by 9.1 | 48.0 by 9.4 | +0.7%, −3.6% | Pass, both |

### Return and entry

| Case | Quantity | Computed | Published | Error | Result |
|---|---|---|---|---|---|
| APO-V7a | Return burn, thrust taken from the insertion burn, s | 150.8 | 151.41 | −0.4% | Pass |
| APO-V7b | Mass afterward, lb | 26,835 | 26,792.7 | +0.2% | Pass |
| APO-V7c | Velocity change, ft/s | 3,241 | 3,279 | −1.2% | **Miss** |
| APO-V7d | Coast to entry interface, s | 214,648 | 214,612 | +0.02% | Pass |
| APO-V7e | Speed at entry interface, ft/s | 36,194.1 | 36,194.4 | under 0.01% | Pass |
| APO-V8a | Peak deceleration, g | 6.42 | 6.56 | −2.2% | Pass |
| APO-V8b | Entry interface to drogue altitude, s | 546 | 541 | +0.9% | Pass |

The return arc also reaches entry interface at 3.16° S, 171.82° E on a heading of 50.20°. The published point is 3.19° S, 171.96° E and 50.18°. The one fitted correction is 4.2 ft/s, and the crew's was 4.8 ft/s.

The misses are not numerical. Halving the step size changes the burns, launch and entry by at most 0.25%. In the descent it moves the hand-over to the crew by one 2 s guidance cycle and the propellant left by 16 lb.

## 5. What the misses mean

**A published state vector can't start a lunar coast unaided (V3b).** Adding 0.67 m/s to the 10,834 m/s injection speed gives the published altitude and, with nothing else changed, brings the arrival time within 31 s. A small error in the starting state therefore explains both numbers. Half a unit in the last digit of the published speed is already worth 10 km at the Moon. Reference missions in the game need a midcourse correction in their procedure, and scoring should use its size, not the raw miss distance.

**Engines need their own measured values, not type nominals (V4a).** The service engine burned faster than its nominal 20,500 lbf implies. Taking 21,133 lbf from the propellant used and burn time at insertion predicts the return burn within 0.4%. This is what the per-serial-number thrust offset in [foundations section 8](../00-foundations.md#8-chance) is for. A reference mission must be able to load the real unit's offset.

**The third-stage burns are short for different reasons (V1k, V2a).** The first follows from the second stage: its cutoff speed is 76 ft/s high, which is about 3.5 s of third-stage thrust. The second burn needs about 4% less average thrust than the published steady value. Thrust build-up or a lower mixture ratio early in the burn could do that, but we haven't confirmed either.

**Inlet pressure matters on a tall first stage (V1a).** At constant flow the first stage runs dry 3.5% late. The inlet gain already in PRP-M8 cuts that to 2.0%. Keep it switched on for boosters.

**The standard atmosphere is the wrong one for Florida in July (V1d).** With a tropical profile the peak rises to 711 lb/ft² at 7.44 n mi, against 735 lb/ft² and 7.33 n mi flown, and comes at 86.0 s. Mach 1 gets later, not earlier, so the simple pitch program is probably also at fault (V1c). Launch weather from document 04 should reach the ascent model.

**The approach guidance is slow near the ground (V5c, V5d).** It passes 512 ft at 632 s, and the flight plan says 606 s. The likely cause is the approach targets marked Tuned in GNC-M10, which we have not varied here. The crew's phase is prescribed from 400 ft, so touchdown is late by the same 32 s. At 8.8 lb/s near touchdown, that delay costs about 280 lb, more than the whole propellant shortfall.

**Orbit planes can't be left out (V1n, V4).** The ascent had no yaw steering and misses the inclination. An early version of the insertion burn stayed in the arrival plane and came out 1.4% low in velocity change. Adding the 4.9° turn that puts the orbit over the landing site brought it to +0.6%.

**One miss is unexplained (V7c).** The return burn's time and propellant agree within 0.5%, but its velocity change is 1.2% low. Check the published figure first.

**Conclusion for fidelity.** F2 is enough for every phase flown here. Patched conics are not acceptable for flight or for planning a burn. No miss points to a need for F3 models at run time. The next improvements are better inputs: measured engine performance, launch-day air, and the source values themselves.

## 6. Sources

None of these was opened for this page. Each was found by search, and its address is given so that the values can be checked.

1. NASA SP-4029, *Apollo by the Numbers: A Statistical Reference*: [cover page](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_00a_Cover.htm), [Apollo 11 timeline](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11i_Timeline.htm), [Apollo 11 summary](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11a_Summary.htm), [translunar injection table](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-24_Translunar_Injection.htm). [Document 01](../01-orbital-mechanics.md) lists its Apollo 11 translunar page as opened.
2. NASA, *Apollo 11 Mission Report*: [PDF](https://www.nasa.gov/wp-content/uploads/static/apollo50th/pdf/A11_MissionReport.pdf), [second copy](https://www.nasa.gov/wp-content/uploads/static/history/alsj/a11/a11mr_NoMissingPages_19700008096.pdf).
3. NASA, Saturn V launch vehicle flight evaluation report, AS-506: [PDF](https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf). Use this first for engine performance, propellant residuals and the third-stage second burn.
4. *Apollo/Saturn V Postflight Trajectory AS-506*: [archive.org](https://archive.org/details/apollo-saturn-v-postflight-trajectory-as-506/page/n19/mode/2up). Use this for the pitch program and the injection state.
5. NASA, Apollo 11 entry analysis, dated 20 February 1970 in its file name: [PDF](https://www.nasa.gov/wp-content/uploads/static/history/afj/ap11fj/pdf/19740072963_as11-entry-analysis-19700220.pdf).
6. JPL Horizons vectors for the Moon, as stored in [check_01_orbits.py](../checks/check_01_orbits.py).

The lunar series in the script follows the form in Meeus, *Astronomical Algorithms*, entered from memory (unconfirmed) and tested against [6].
