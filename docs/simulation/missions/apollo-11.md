# Apollo 11 reconstruction

The flight models planned for the game reproduce Apollo 11 from release at the pad to parachute altitude. Of 39 comparisons with published flight data, 24 pass and 6 miss. The other 9 agree only because an input was added or tuned after a run had shown its result, so they are marked Fit and don't count as passes. Starting from the state after the midcourse correction, the spacecraft passes the Moon at 103 km against 114 km published, and 1 s late. The lander touches down with 840 lb of descent propellant left against 770 lb. Deceleration at entry peaks at 6.50 g against 6.56 g.

| Decision | Reason |
|---|---|
| The engineering-level (F2) models are enough for every phase flown here. | No miss points to a need for a finer model at run time. |
| Patched conics, which follow one body's gravity at a time, are not used for flight or for planning a burn. | They put the closest approach to the Moon about 670 km too high and nearly an hour late. |
| Every engine carries its own measured thrust, specific impulse and mixture schedule. | At its rated thrust, the engine that brakes into lunar orbit burns 13 s too long. |
| Launch models include thrust decay after cutoff, the thrust of vented gas, and pressurizing gas that stays aboard. | Decay and pressurizing gas alone are worth about 2,850 lb in orbit. |
| A lunar mission plans a midcourse correction and is scored by its size. | An error of 2.2 ft/s at departure moves the closest approach by 446 km. |

The numbers come from [check_mission_apollo.py](../checks/check_mission_apollo.py), which is evidence for the design and not game code.

**What we put in.** *Apollo 11, 16 to 24 July 1969.* The measured masses, the measured thrust and flow of the rocket's engines and of the lander's ascent engine, the strongest wind near the greatest air load, and the positions and speeds that the ground tracked. The engine that brakes into lunar orbit has its rated thrust there, and on the way home the thrust that follows from the published masses and time of the first burn. The lander's descent engine has figures close to those of three other flights, and the drag of the rocket is our own estimate. Each part of the flight starts from the published state at its beginning, so an error doesn't carry over into the next. The first lean, the direction of each burn and the bank during entry were set to reach the published orbits, landing site and splashdown, and what they were set to isn't counted as a result. Nine more figures agree only because an input was added or changed after a run had shown them, and they are marked.

## 1. What this flight tests

This is the first of the [reference missions](../00-foundations.md#reference-missions).

| Phase | Models run |
|---|---|
| Ascent to orbit | PRP-M8 inlet gain ([02](../02-propulsion.md)), AER-M1 atmosphere with its warm-day rule ([04](../04-aerodynamics-atmospheres-entry.md)), GNC-M9 pitch program and guidance ([05](../05-attitude-guidance-navigation-communication.md)) |
| Parking orbit and translunar injection | ORB-M4 coast and ORB-M10 finite burn ([01](../01-orbital-mechanics.md)), GNC-M9 |
| Coasts to and from the Moon | ORB-M1 body positions, ORB-M4, ORB-M6 frames |
| Lunar orbit insertion and return burn | ORB-M10 |
| Powered descent; ascent from the Moon | GNC-M10; GNC-M9 |
| Entry | AER-M1, AER-M13 |

All run at level F2 except the inlet gain, which is F1. In the game, the long coasts run in Coast and everything else in Live or Fast. That includes the parking orbit, whose dynamic pressure of about 0.01 Pa is at the limit for Coast.

As foundations allows, engine thrust and flow are measured flight values, so the engine model PRP-M2 is not tested. Neither are rotation, slosh, structural margins, heating, navigation or crew systems. Document 04 checks the heating of this entry as AER-V21.

## 2. Inputs

Units are those of the published tables. One nautical mile (n mi) is 1.852 km. The S-IC, S-II and S-IVB are the three stages of the Saturn V.

| Launch and injection | Value | Source |
|---|---|---|
| Mass at release; at S-IC cutoff | 6,391,218 lb less 1,457 lb of frost and purge gas; 1,823,866 lb | [3] p. 20-9 |
| S-II at full thrust; at cutoff | 1,449,440 lb; 471,542 lb | [3] p. 20-9 |
| S-IVB at full thrust, first burn; second burn | 366,841 lb; 295,161 lb | [3] p. 20-9 |
| Dropped: interstage ring at 192.3 s, escape system at 197.9 s | 8,779 lb; 8,910 lb | [3] |
| S-IC at release, five engines | 34.35 MN, 13,220 kg/s; 2,982 N s/kg in vacuum | [3] fig. 5-3, read by eye |
| S-IC center engine cutoff | 135.20 s | [3] |
| S-II start | 1,295 lb burned by 166.2 s, then 987,000 lbf until 168.5 s | [3] 6.2, p. 20-9 |
| S-II, five engines; four from 460.62 s | 1,155,859 lbf, 2,721.4 lb/s; 920,167 lbf, 2,175 lb/s | [3] 6.3, table 6-1, fig. 6-3 |
| S-II at low mixture ratio from 498.0 s | 690,400 lbf, 427.5 s | [3] 6.3, fig. 6-3 |
| S-IVB first burn | 202,603 lbf, 428.7 s | [3] table 7-1 |
| S-IVB second burn, first 118.2 s; then | 793 kN, 187.5 kg/s; 201,061 lbf, 428.7 s | [3] 7.9, fig. 7-7, table 7-2 |
| Thrust-decay impulse: S-IC center, S-IC outboard, S-II | 597,903; 2,385,694; 130,820 lbf s | [3] 5.4, 6.4 |
| Hydrogen vent in orbit, 758.5 to 9,320.4 s | 94.5 N on average | [3] fig. 7-3, read by eye |
| Pad; flight azimuth | 28.608° N, 80.6041° W; 72.058° | [1] |
| Pitch program | 13.2 to 160.0 s | [3] |
| Ground air temperature | 302.6 K | [3] table A-1 |
| Wind | 9.6 m/s from 297° at 11.40 km, the strongest near maximum dynamic pressure, fading above and below it like the jet stream of AER-M5 | [3]; shape from 04 |
| Drag coefficient on 79.5 m² | 0.28 at Mach 0.6, 0.52 at Mach 1.2, 0.20 from Mach 6 | (unconfirmed), compared with a real curve in [section 5](#5-what-the-misses-mean); full curve in the script |

| Moon and entry | Value | Source |
|---|---|---|
| Service engine | 20,500 lbf (rated), 314.5 s | (unconfirmed), as in 02 |
| Spacecraft before insertion; before the return burn | 96,061.6 lb; 36,965.7 lb | [1] |
| Lunar module at descent ignition | 33,401.6 lb; 49,376 ft, 5,564.9 ft/s, +0.03° | [1]; [2] table 5-III |
| Descent engine | 92.7% of 46,706 N, 303 s | GNC-M10 in 05, whose sources give 301.1 to 306.9 s for three flights |
| Descent propellant loaded; used before this burn | 18,184 lb; 268.0 lb | [2] 9.13.1; [1] |
| Ascent stage at liftoff; propellant loaded | 10,776.6 lb; 5,238 lb | [1]; [2] |
| Ascent engine, mean of two readings | 3,451.5 lbf, 309.1 s | [2] table 9.9-I |
| Lunar ascent target | 60,300 ft, 5,537.0 ft/s forward, 32 ft/s up | [2] table 5-V |
| Command module; lift-to-drag ratio | 12,095.5 lb; 0.30 | [1] |
| Its drag coefficient on a 1.956 m radius | 1.414 | Panel method of 04 |

| State | Time | Altitude, n mi | Latitude | Longitude | Speed, ft/s | Path angle | Heading |
|---|---|---|---|---|---|---|---|
| S-IVB first cutoff (target) | 0:11:39.33 | 103.202 | 32.4865° N* | 53.4588° W | 25,561.6 | 0.011° | 88.414° |
| Parking orbit | 0:11:49.33 | 103.176 | 32.5027° N* | 52.6491° W | 25,567.9 | 0.012° | 88.848° |
| S-IVB second cutoff (target) | 2:50:03.03 | 173.3 | 9.52° N | 165.61° W | 35,568.3 | 6.913° | 59.934° |
| Translunar injection | 2:50:13.03 | 180.581 | 9.983° N | 164.8373° W | 35,545.6 | 7.367° | 60.073° |
| Correction, ignition | 26:44:58.64 | 109,475.3 | 5.99° N | 11.16° W | 5,025.0 | 77.05° | 120.88° |
| Correction, cutoff | 26:45:01.77 | 109,477.2 | 6.00° N | 11.17° W | 5,010.0 | 76.88° | 120.87° |
| Lunar orbit insertion, ignition | 75:49:50.37 | 86.7 | 1.57° S | 169.58° W | 8,250.0 | −9.99° | −62.80° |
| Return burn, ignition | 135:23:42.28 | 52.4 | 0.16° S | 164.02° E | 5,376.0 | −0.03° | −62.77° |
| Return burn, cutoff | 135:26:13.69 | 58.1 | 0.50° N | 154.02° E | 8,589.0 | 5.13° | −62.60° |
| Entry interface | 195:03:05.7 | 400,000 ft | 3.19° S | 171.96° E | 36,194.4 | −6.48° | 50.18° |

Orbit, injection and entry states are from [1], the second cutoff from [1], [2] and [3], and the rest from [2] table 7-II. Latitudes are geodetic except those marked *, which are geocentric. Speeds are inertial, relative to Earth or, for the lunar states, to the Moon. Three conventions are easy to get wrong:

- Altitudes near Earth are measured from the ellipsoid. Only that reading of the injection state gives the separately published orbital energy, to 7 parts in a million.
- Lunar altitudes in the state table are measured from the mean radius, 1,737.4 km. Those in the descent, lunar ascent and low orbits are measured from the landing-site radius, 937.14 n mi [2].
- Lunar headings are measured from Earth's north axis. Read from the Moon's axis, the return trajectory misses Earth by 32,000 km.

Published states are tracking estimates, not truth. Starting from one is like starting from the game's navigation estimate.

## 3. Method

Each phase starts from the published state at its beginning, so an error stays in the phase that made it. The launch runs from release to orbit without a reset. Coasts use point-mass gravity from Earth, Moon and Sun plus Earth's oblateness (its equatorial bulge, J₂), with body positions from JPL Horizons [5].

| Phase | Steering | Set to match |
|---|---|---|
| First stage | Vertical rise, one tilt of 1.904° over 10 s, then thrust along the airspeed until 160.0 s | Altitude at S-IC cutoff, 35.701 n mi |
| S-II, S-IVB and second burn | GNC-M9, which solves for the rest of the climb again every cycle | Published altitude, speed, path angle and orbit plane at cutoff |
| Lunar orbit insertion | Fixed inertial attitude to 5,479.0 ft/s | Path angle of −0.20° at cutoff, plane through the landing site |
| Descent | GNC-M10. From 400 ft the altitudes and speeds follow the crew's calls [4], so this part tests propellant use and not guidance. | Ignition 487 km short of the site, so that throttle-down comes 121 s before the approach phase |
| Lunar ascent | 10 s vertical, then GNC-M9 | Target above |
| Return burn | Fixed inertial attitude to 8,589.0 ft/s | Path angle and plane at cutoff |
| Coast to Earth | One correction at 150:29:57 | Entry angle of −6.48° |
| Entry | Full lift past the first peak, then a bank of 76.0° from 82 s, reversed every 60 s | Range of 1,497 n mi |

Burns end at the published cutoff speed or, for the S-IC and S-II, at the published cutoff mass. Quantities steered to are not counted as results.

Tolerances are the foundations defaults where one exists: 2% on event times, 1% on velocities, 10% on loads, 5% on engine performance, 2% of the load on propellant, and 5 m/s on the correction that would remove a trajectory miss. Three are ours: 5% on altitudes, 1° on position, and 2% of the amount used for V4b.

Halving the step size changes every result by less than 0.1%.

## 4. Results

These cases run in the design script. The game repeats them as headless missions with the same inputs and tolerances.

### Launch and injection

| Case | Quantity | Computed | Published | Error | Allowed | Source | Status |
|---|---|---|---|---|---|---|---|
| APO-V1a | S-IC cutoff, s | 159.68 | 161.63 | −1.21% | 2% | [1] | Pass |
| APO-V1b | Speed there, ft/s | 9,086 | 9,068.6 | +0.20% | 1% | [1] | Fit |
| APO-V1c | Mach 1, s | 64.8 | 66.3 | −2.26% | 2% | [1] | **Miss** |
| APO-V1d | Maximum dynamic pressure, s | 76.05 | 83.0 | −8.37% | 2% | [1] | **Miss** |
| APO-V1e | Maximum dynamic pressure, lb/ft² | 695 | 735.17 | −5.40% | 10% | [1] | Pass |
| APO-V1f | Peak S-IC acceleration, g | 4.01 | 3.94 | +1.77% | 10% | [1] | Pass |
| APO-V1n | S-IC flow before center cutoff, kg/s | 13,662 | 13,430 | +1.73% | 5% | [3] | Pass |
| APO-V1g | S-II burn, s | 382.66 | 384.22 | −0.41% | 2% | [1] | Pass |
| APO-V1h | Peak S-II acceleration, g | 1.83 | 1.82 | +0.58% | 10% | [1] | Pass |
| APO-V1i | Speed at S-II cutoff, ft/s | 22,696 | 22,690.8 | +0.02% | 1% | [1] | Fit |
| APO-V1j | Altitude there, n mi | 101.96 | 101.142 | +0.81% | 5% | [1] | Pass |
| APO-V1k | S-IVB first burn, s | 148.36 | 147.13 | +0.84% | 2% | [1] | Fit |
| APO-V1l | Orbital cutoff, s | 697.1 | 699.33 | −0.33% | 2% | [1] | Fit |
| APO-V1m | Mass there, lb | 297,908 | 298,026 | −118 | 4,722 | [3] | Fit |
| APO-V2a | S-IVB second burn, s | 349.2 | 346.83 | +0.69% | 2% | [1] | Fit |
| APO-V2b | Mass at second cutoff, lb | 138,988 | 139,308 | −320 | 4,722 | [3] | Pass |
| APO-V2c | Distance between cutoff points | 0.74° | 0 | 0.74° | 1° | [1], [2] | Fit |

A run without the launch effects in [section 5](#5-what-the-misses-mean) missed all these Fit cases except V2a, which missed by 3.2% until the low mixture ratio at the start of the burn was included. The added values are measured and none was adjusted, but they were looked for because of the misses. The cases marked Pass were inside tolerance before and after.

### Coast to the Moon

| Case | Quantity | Computed | Published | Allowed | Source | Status |
|---|---|---|---|---|---|---|
| APO-V3a | Correction needed from the injection state, m/s | 5.79 | 0 | 5 | [2] | **Miss** |
| APO-V3b | The same from the state at correction ignition | 0.11 | 0 | 5 | [2] | Pass |
| APO-V3c | The same from the state at correction cutoff | 0.09 | 0 | 5 | [2] | Pass |
| APO-V3d | Speed at lunar orbit insertion, ft/s | 8,261 | 8,250 (+0.14%) | 1% | [2] | Pass |
| APO-V3e | Altitude gained per 1.6 ft/s at injection, n mi | 176.8 | 177.4 (−0.31%) | 5% | [2] | Pass |

V3a to V3c give the correction that would restore the published closest approach, made no earlier than the real one. An exact match would need none. From injection, the script passes the Moon at 1,213 km at 75:16:00, and [2] gives 1,660 km at 75:05:21. From correction ignition it gives 349 km against 333 km, 2 s late. Rounding of the published correction state alone is worth 19 km.

A patched conic uses only Earth's gravity until 66,183 km from the Moon, and only the Moon's inside that.

| Model | From injection | From correction cutoff |
|---|---|---|
| Earth, Moon, Sun and oblateness | 1,213 km at 75:16:00 | 103 km at 75:53:36 |
| Leaving out the Sun | +196 km, +4.9 min | +132 km, +3.3 min |
| Leaving out oblateness | +1,573 km, −43.2 min | No change |
| Patched conic against Earth and Moon only | +673 km, +58.9 min | +668 km, +54.2 min |
| Patched conic against the full model | +2,455 km, +20.2 min | +800 km, +57.5 min |

### At the Moon

| Case | Quantity | Computed | Published | Error | Allowed | Source | Status |
|---|---|---|---|---|---|---|---|
| APO-V4a | Insertion burn at rated thrust, s | 370.9 | 357.53 | +3.75% | 2% | [1] | **Miss** |
| APO-V4b | Propellant used, lb | 24,179 | 24,024 | +0.65% | 2% | [1] | Pass |
| APO-V4c | Velocity change, ft/s | 2,934 | 2,917.5 | +0.57% | 1% | [1] | Pass |
| APO-V4d | Orbit high point, n mi | 167.5 | 169.7 | −1.28% | 5% | [1] | Pass |
| APO-V4e | Orbit low point, n mi | 59.6 | 60.0 | −0.69% | 5% | [1] | Pass |
| APO-V5a | Approach phase begins, s | 514 | 507 | +1.38% | 2% | [1] | Pass |
| APO-V5b | Touchdown if left automatic, s | 716 | 714 (plan) | +0.25% | 2% | [6] | Fit |
| APO-V5c | Passing 400 ft, s | 620 | 621 | −0.16% | 2% | [4] | Fit |
| APO-V5d | Descent propellant left, lb | 840 | 770 | +70 | 364 | [2] | Pass |
| APO-V6a | Lunar ascent burn, s | 441.4 | 434.88 | +1.50% | 2% | [1] | Pass |
| APO-V6b | Propellant used, lb | 4,929 | 4,767 | +162 | 105 | [2] | **Miss** |
| APO-V6c | Velocity change, ft/s | 6,079 | 6,070.1 | +0.15% | 1% | [1] | Pass |

V5 times count from descent ignition. V5b and V5c are fits because document 05 fitted the approach targets to the flight plan. The lander passes 512 ft at 612 s, and the plan says 606 s. V5d is a pass because it was inside its tolerance before that fit as well. The insertion burn has to turn the orbit plane by 4.9° to pass over the landing site. Without that turn, V4c comes out 1.4% low.

### Return and entry

| Case | Quantity | Computed | Published | Error | Allowed | Source | Status |
|---|---|---|---|---|---|---|---|
| APO-V7a | Return burn, thrust from the insertion burn, s | 150.8 | 151.41 | −0.42% | 2% | [1] | Pass |
| APO-V7b | Velocity change, ft/s | 3,241 | 3,279 | −1.16% | 1% | [1] | **Miss** |
| APO-V7c | Correction needed on the way home, m/s | 1.36 | 0 | 1.36 | 5 | [1] | Pass |
| APO-V8a | Peak deceleration, g | 6.50 | 6.56 | −0.89% | 10% | [1] | Pass |
| APO-V8b | Entry interface to drogue parachutes, s | 543.5 | 541.2 | +0.42% | 2% | [1] | Pass |

The correction in V7c is 4.5 ft/s, and the crew's was 4.8 ft/s. After it, the script reaches entry interface 31 s late, at 3.16° S, 171.83° E and 36,194.1 ft/s. Peak deceleration comes at 81 s, before the bank that is set to match the range. Entering 0.1° steeper raises it to 6.98 g.

## 5. What the misses mean

**The first minutes of the climb are too low and too early (V1c, V1d).** Maximum dynamic pressure comes at 5.97 n mi and not 7.33. Changing drag by 20%, using standard air, or leaving out or tripling the wind moves either time by 0.3 s or less, so none of these is the cause. The likely one is the single tilt that stands in for the flown pitch table. We haven't confirmed that. The wind of that day was light and from behind. It lowers maximum dynamic pressure by 6 lb/ft² and puts 170 lb more in orbit.

**The drag curve is our own.** The curve that document 04 gives for the Atlas–Centaur, taken from flight ([AER-M8](../04-aerodynamics-atmospheres-entry.md#aer-m8-component-build-up-mach-0-to-5)), is 3 to 17% higher up to Mach 0.6 and from Mach 2, and up to 86% higher around Mach 1. With it the first stage still burns out at 159.7 s, because its propellant sets that time, but 48 ft/s slower, and the mass in orbit falls by 1,208 lb.

**Small launch effects add up.** Each row reruns the launch with one change.

| Change | S-IC cutoff, s | Speed at S-II cutoff, ft/s | Mass in orbit, lb |
|---|---|---|---|
| No change | 159.7 | 22,696 | 297,908 |
| S-IC thrust at standard inlet pressure | 164.0 | 22,505 | −4,237 |
| No thrust-decay impulses | 159.7 | 22,626 | −1,744 |
| Pressurizing gas counted as lost | 159.7 | 22,646 | −1,114 |
| All three of these | 164.0 | 22,384 | −7,071 |
| No inlet gain | 162.3 | 22,617 | −1,791 |
| Drag up 20%; down 20% | 159.7 | 22,658; 22,735 | −846; +851 |
| Atlas–Centaur drag | 159.7 | 22,642 | −1,208 |
| No wind | 159.7 | 22,689 | −170 |

The inlet gain in PRP-M8 raises S-IC flow by 3.3% between release and center cutoff, and the flight showed 1.6%. Without the gain, cutoff comes 0.4% late instead of 1.2% early, so the gain is too strong for this engine. In orbit, the hydrogen vent raises altitude at the second ignition from 97.5 to 103.8 n mi, against 105.8 published.

**A published injection state can't start a lunar coast unaided (V3a).** The state comes from [1] and the closest approach from the spacecraft trajectory in [2], a separate reconstruction. Adding 2.18 ft/s at injection restores the altitude and brings the time within 20 s, so a small error in the starting state explains the whole miss.

**Rated thrust is not flown thrust (V4a).** The published masses and burn time imply 21,133 lbf, which gives 359.9 s. A reference mission must load the real unit's offset, which [foundations section 8](../00-foundations.md#8-chance) fixes per serial number. V7a uses the same thrust but is a weak test: the published masses give the same flow, 67.19 lb/s, for both burns, so they look calculated and not measured.

**Some published figures don't agree with each other (V6b, V7b).** The published velocity change and masses need a specific impulse of 315.7 s from the lunar ascent engine, which delivered 309.1 s. They need 315.1 s from the service engine at insertion and 316.6 s on the return burn. The thrusters drew another 69 lb from the ascent tanks [2], which explains part of the first gap. The rest is unexplained.

## 6. Sources

Opened:

1. NASA SP-4029, *Apollo by the Numbers*: [summary](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11a_Summary.htm), [ascent](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11d_Ascent_Phase.htm), [Earth orbit](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11e_Earth_Orbit_Phase.htm), [translunar](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11f_Translunar_Phase.htm), [lunar orbit](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11g_Lunar_Orbit_Phase.htm), [transearth](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11h_Transearth_Phase.htm), [timeline](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11i_Timeline.htm), [ignition weights](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-19_Ground_Ignition_Weights.htm), [injection](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-24_Translunar_Injection.htm), [mission weights](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-37_Selected_Mission_Weights.htm), [entry](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-40_Entry_Splashdown_and_Recovery.htm).
2. NASA, [Apollo 11 Mission Report](https://www.nasa.gov/wp-content/uploads/static/apollo50th/pdf/A11_MissionReport.pdf), 1969.
3. NASA, [Saturn V Launch Vehicle Flight Evaluation Report, AS-506](https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf), MPR-SAT-FE-69-9, 1969.
4. NASA, Apollo 11 Lunar Surface Journal, [The First Lunar Landing](https://www.nasa.gov/wp-content/uploads/static/history/alsj/a11/a11.landing.html).
5. JPL, [Horizons](https://ssd.jpl.nasa.gov/api/horizons.api) vectors for Moon and Sun, July 1969, ephemeris DE441.

Not opened:

6. F. V. Bennett, [Mission Planning for Lunar Module Descent and Ascent](https://www.nasa.gov/wp-content/uploads/static/history/alsj/nasa-tnd-6846pt.1.pdf), NASA TN D-6846, 1972. The planned times of 606 s and 714 s are taken from [document 05](../05-attitude-guidance-navigation-communication.md).
7. [Apollo/Saturn V Postflight Trajectory AS-506](https://archive.org/details/apollo-saturn-v-postflight-trajectory-as-506/page/n19/mode/2up). Look here for the flown pitch table and the wind at every height.
