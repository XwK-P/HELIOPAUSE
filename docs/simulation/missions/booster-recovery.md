# Falcon 9 booster recovery reconstruction

A point-mass (F2) model flies three Falcon 9 launches from liftoff to touchdown at the launch site, and 39 of 44 cases fall inside tolerance. On the two flights that were not used to set the descent model, peak dynamic pressure on the way down agrees within 5%, and landing-burn ignition comes within 4 s and 500 m of the webcast. Five cases miss. The largest is a mass: the model lands with about 12 t more than the published empty booster, and we can't yet say why.

For the player, the landing comes down to ignition time. At a fixed throttle, lighting the engine 0.1 s late means touching down at about 21 m/s. Guidance that adjusts the throttle turns that into a window of seconds.

The numbers come from [check_mission_booster.py](../checks/check_mission_booster.py), which is evidence for the design and not game code.

## 1. What this flight tests

This is the booster recovery entry in the [reference missions](../00-foundations.md#reference-missions). After separation the booster turns around and makes up to three more burns. The boostback burn sends it back toward the launch site. The entry burn slows it before the dense air. The landing burn ends at the ground, on one engine whose lowest thrust is more than the vehicle weighs, so it can't hover.

The flight tests engine relight, drag with engines forward, guidance with a throttle floor, and two vehicles under power at once. It also gives a realistic budget for a [delegated flight job](../00-foundations.md#44-delegated-flights). It doesn't test rotation, grid fins, wind, slosh, leg loads or navigation error.

## 2. Inputs, and how far to trust them

No public source gives masses, throttle settings and measured trajectory together. The flight data are speed and altitude read from the launch webcasts, 30 times a second, by a volunteer project that states no accuracy [3]. Every "published" flight value below is our reading of those files.

Grades: **A** is the manufacturer's own figure. **B** is flight data, or a published analysis of it. **C** is a secondary source. **D** is Tuned or unconfirmed.

| Input | Value | Source | Grade |
|---|---|---|---|
| Thrust per engine at sea level; lowest throttle | 845 kN; 57% | [1] | A |
| Upper-stage thrust | 981 kN | [1] | A |
| Vacuum thrust per engine; specific impulse, sea level and vacuum | 914 kN; 282 s, 311 s | [2] | C |
| Booster empty mass; propellant | 22.2 t; 410.9 t | [2] | C |
| Upper stage empty mass; propellant; specific impulse | 4.0 t; 107.5 t; 348 s | [2] | C |
| Speed and altitude against time | In the script, every 2 s | [3] | B |
| Dynamic pressure and drag deceleration in flight | Derived from [3] with the US Standard Atmosphere 1976 | [3] | B, without that day's weather |
| Heating limit for ship landings | 200 kW/m² on a 0.5 m nose radius, from a reconstruction of SES-10 | [4] | B |
| Payloads: SAOCOM 1A; CRS-11; CRS-12 (Dragon with cargo) | 3.05 t; 9.4 t; 10.0 t (unconfirmed) | Estimates | D |
| Fairing mass, separation-to-ignition delay, pad coordinates | In the script (unconfirmed) | Estimates | D |
| Drag against Mach number, both directions | In the script | Tuned | D |

The flight computer's choices are also inputs, read from the webcast. They are commands, not results.

| Command | SAOCOM 1A | CRS-11 | CRS-12 |
|---|---|---|---|
| Throttle-down | 87%, T+50 to 79 s | 83%, T+50 to 74 s | 80%, T+49 to 89 s |
| Throttle afterward | 89 to 90% | 98 to 100% | 100% |
| Main engine cutoff; boostback start, s | 141.2; 157.7 | 144.2; 162.0 | 146.5; 164.5 |
| Apogee aimed for, km | 134.1 | 120.0 | 118.3 |
| Entry burn, start altitude; end speed | 56.0 km; 587 m/s | 48.4 km; 953 m/s | 50.3 km; 863 m/s |

## 3. Method

| Phase | Models | Document | Level |
|---|---|---|---|
| All | Oblate-Earth gravity from ORB-M2; ORB-M10 thrust; fourth-order Runge–Kutta steps of 10 ms | [01](../01-orbital-mechanics.md) | F2 |
| Burns | PRP-M2 thrust with ambient pressure; a 1.2 s start close to PRP-M7; PRP-M13 clusters | [02](../02-propulsion.md) | F2 |
| Air | AER-M1 standard atmosphere; drag coefficient against Mach number | [04](../04-aerodynamics-atmospheres-entry.md) | F2, drag Tuned |
| Boostback | Pitch, heading and cutoff solved to reach the pad with the commanded apogee | This page | F2 |
| Landing | Backup law of GNC-M11, constant deceleration, with drag added | [05](../05-attitude-guidance-navigation-communication.md#312-gnc-m11-fuel-optimal-powered-descent) | F1 |

A plume firing into the oncoming air pushes the bow shock away and removes most of the drag (unconfirmed here). The model reduces drag in proportion to the thrust coefficient $C_T=F/(qA)$, where $F$ is thrust, $q$ dynamic pressure and $A$ the booster's cross-section. Drag reaches zero at $C_T=6$ (Tuned).

**What was fitted.** CRS-11 is the calibration flight and its recovery is not counted. Three numbers were set on it: a drag scale of 1.25, the limit $C_T=6$, and 75% throttle in the entry burn. The liftoff thrust of CRS-11 and CRS-12 was read from their first 46 s, because those older boosters come out about 6% below today's published figure. The pitch-over angle of each flight was set to match altitude just before cutoff, so altitude at separation is not a result.

**Tolerances.** Foundations set 2% on event times, 1% on speeds, 10% on loads and 2% of the load on propellant. We chose 10% for burn durations and ignition altitude, because the webcast shows starts and stops only to about 1 s. We set our own limits, also shown in the tables, while building the model, so those passes are not a blind test.

## 4. Results

### Ascent and separation

| Case | Quantity | Computed | Webcast or published | Error | Result |
|---|---|---|---|---|---|
| MBR-V1 | SAOCOM 1A liftoff thrust, MN | 7.49 | 7.605 [1] | −1.5% | Pass (5%) |
| MBR-V2 | CRS-11 speed at cutoff, m/s | 1,740 | 1,684 | +3.3% | **Miss** |
| MBR-V2 | CRS-12 speed at cutoff, m/s | 1,660 | 1,655.5 | +0.3% | Pass |
| MBR-V2 | CRS-11, CRS-12 altitude at T+100 s, km | 23.75, 22.67 | 23.79, 22.52 | −0.2%, +0.7% | Pass, both (2%) |
| MBR-V3 | CRS-11, CRS-12 maximum dynamic pressure, kPa | 23.3, 21.8 | 22.9, 21.9 | +1.8%, −0.4% | Pass, both |

These speeds assume full thrust after the throttle-down. The recoveries below start from ascents with the throttle read all the way to cutoff, which end 0.6% (SAOCOM 1A), 1.6% (CRS-11) and 0.8% (CRS-12) fast. Cutoff comes at 72.6, 60.8 and 60.3 km, against 72.7, 61.5 and 60.3 km.

### Recovery

Each cell gives computed / webcast.

| Quantity | SAOCOM 1A, MBR-V4 | Error | CRS-12, MBR-V5 | Error |
|---|---|---|---|---|
| Boostback end, s | 197.0 / 196.5 | +0.3% | 212.3 / 212.5 | −0.1% |
| Apogee, s | 232.5 / 232.0 | +0.2% | 249.2 / 249.6 | −0.2% |
| Speed at apogee, m/s | 302.6 / 301.1 | +0.5% | 473.5 / 460.6 | +2.8% **Miss** |
| Entry burn start, s | 361.5 / 360.7 | +0.2% | 368.9 / 369.6 | −0.2% |
| Speed there, m/s | 1,255 / 1,252 | +0.2% | 1,231 / 1,227 | +0.3% |
| Entry burn duration, s | 23.8 / 25.1 | −5.2% | 13.5 / 13.9 | −2.6% |
| Peak dynamic pressure, kPa | 44.3 / 45.0 | −1.6% | 62.5 / 60.0 | +4.2% |
| Peak drag deceleration, m/s² | 27.2 / 27.4 | −0.7% | 41.0 / 38.6 | +6.3% |
| Landing burn start, s | 438.2 / 436.5 | +0.4% | 429.4 / 433.2 | −0.9% |
| Altitude there, km | 4.40 / 4.88 | −9.9% | 4.68 / 4.59 | +1.9% |
| Speed there, m/s | 311.6 / 310.6 | +0.3% | 323.4 / 316.9 | +2.0% **Miss** |
| Landing burn duration, s | 28.6 / 33.5 | −14.8% **Miss** | 29.7 / 32.6 | −9.0% |
| Touchdown, s | 466.8 / 470 | −0.7% | 459.1 / 465.8 | −1.4% |

All other entries pass, the ignition altitude of SAOCOM 1A only just. Apogee time and entry-burn start are weak tests, because the altitudes behind them are commands. The SAOCOM 1A webcast stops at 11.9 m/s, so its touchdown time is extrapolated. The simulated touchdowns are at 0.25 m/s.

| Case | Quantity | Computed | Reference | Result |
|---|---|---|---|---|
| MBR-V6 | Drag area over mass on five other flights, as a ratio to CRS-11, Mach 2.7 to 1 | 0.99 to 1.04 | 1 | Pass, all five (10%) |
| MBR-V7 | SAOCOM 1A mass at touchdown, t | 34.8 | 22.2 empty [2] | **Miss**: +12.6 t, 8.2 t allowed |

SAOCOM 1A burns 30.7 t in boostback, 14.2 t in the entry burn and 7.0 t in landing. For CRS-12 the figures are 35.8, 7.2 and 7.0 t. We found no published figures to compare.

**Heating.** The proxy is Sutton–Graves heating on a 0.5 m sphere. It peaks at 2.5 to 6.4 W/cm² on these three flights. Without its entry burn, SAOCOM 1A would reach 18.7 W/cm², 169 kPa and 7.7 g, against 2.5 W/cm², 44 kPa and 2.8 g. The same proxy, applied to SES-10 from its webcast state at cutoff, reaches the limit of [4] if an 18 s entry burn ends at 1,633 m/s. We found no published end speed to compare. Heating of the base by the engines' own exhaust, which flight data show rising during the entry burn [5], is not modeled.

### Ignition time and touchdown speed

If the throttle is fixed at the value that just stops the booster (84.7% here), an ignition error $\delta t$ becomes a height error $\delta h$ of about 220 m per second, and touchdown speed is about $\sqrt{2a\,\delta h}$, with $a$ the net deceleration. Near touchdown, thrust over weight is 1.30 at the lowest throttle and 2.44 at full.

| Ignition error | Late: touchdown speed | Early: stops at, then falls and hits at |
|---|---|---|
| 0.05 s | 14 m/s | 11 m, 15 m/s |
| 0.1 s | 21 m/s | 22 m, 21 m/s |
| 0.2 s | 29 m/s | 43 m, 29 m/s |
| 0.5 s | 46 m/s | 108 m, 46 m/s |
| 1.0 s | 64 m/s | 214 m, 65 m/s |

Because of the square root, a quarter of the error still leaves half the speed. By the same law, the 6 m/s that [document 09](../09-surface-contact-and-landing.md#srf-m4-landing-gear) uses to size a booster leg allows 9 ms. MBR-V8 checks the law in two ways, a speed ratio of 1.998 against 2 and 20.5 m/s against 21.1 m/s, and both pass.

Other errors act like late ignition. At fixed throttle, thrust 1% low equals 0.29 s, 500 kg of extra mass 0.42 s, and drag 5% low 0.22 s.

Guidance that recomputes the throttle absorbs these errors until it reaches full thrust.

| Case with throttle guidance | Result |
|---|---|
| Ignition window for touchdown under 2 m/s | From at least 16 s early (the end of the scan) to 2.0 s late |
| 2.1, 2.3, 2.6 and 3.1 s late | 10, 23, 35 and 50 m/s |
| 4 s early; 8 s early | Lands safely, uses 7.9 t; 8.8 t instead of 7.0 t |
| Lowest throttle 70% instead of 57% | 5.5 s early to 2.0 s late |
| Booster of 25.8 t at touchdown instead of 34.8 t | 7.0 s early to 1.2 s late |
| Three engines instead of one, fixed throttle | Saves 2.4 t, but 0.1 s late means 42 m/s |

### Payload penalty

Payload is to a 200 km circular orbit, due east from Florida (MBR-V9).

| Booster | Computed | Published [2] | Error | Share lost |
|---|---|---|---|---|
| Expended | 24.2 t | 22.8 t | +6.3%, pass (10%) | None |
| Lands on a ship | 19.4 t | 18.5 t | +5.0%, pass (10%) | 19.8% against 18.9%, pass (5 points) |
| Returns to launch site | 14.9 t | None found | | 39% |

The ship case ends its entry burn where heating stays at the 200 kW/m² limit. That replaced a dynamic pressure limit we had guessed, which gave a 24% loss. Both recovery cases also carry the unexplained 12 t from MBR-V7. Without it the ship payload would be 21.6 t and the loss 11%, and both would miss.

### Live vehicles and computing cost

The SAOCOM 1A booster and upper stage are in flight together for 326 s and under power together for 92 s. Both must stay in Live, because the booster's quiet stretch (below 0.01 Pa from T+197 to 296 s) falls inside the upper stage's burn. If both fairing halves are also recovered, one Falcon 9 uses up the [four guaranteed Live places](../00-foundations.md#5-step-sizes). A triple-core rocket with fairing recovery needs six.

| Delegated flight job, launch to touchdown and orbit | Value |
|---|---|
| Steps at 10 ms, booster and upper stage | 46,679 and 61,100 |
| Steps at 1 ms, for 5 s of leg contact | 5,000 |
| Operations per vehicle, from the cost tables in documents 01, 02, 03, 05 and 06, with aerodynamics assumed | 1.4 million per simulated second, plus engines |
| Whole flight, with landing guidance | 1.9 billion operations |
| Time on one core at a billion useful operations per second | 1.9 s per job, 9 minutes for 300 |
| The same if each vehicle used the 10 million per second in [document 15](../15-prediction-and-explanation.md#6-time-warp-packets-and-cost) | 11 s per job, 54 minutes for 300 |

Budget 11 s per job until real code has been measured. Steps of 50 ms change touchdown time by 0.04 s and peak dynamic pressure by less than 0.001%, so 10 ms is ample for the trajectory.

## 5. What the misses mean

**The landing burn is too short because real boosters ease off near the ground.** From 50 m/s to touchdown the model takes 4.6 to 4.7 s and the webcasts show 6.6 to 7.4 s. That is most of the gap on the two cargo flights and 2 of 5 s on SAOCOM 1A, whose burn also starts 0.5 km higher than computed. A constant-deceleration law is good enough for background boosters. A booster the player watches should fly the full GNC-M11 guidance with a gentler final phase.

**The backup law needs drag in its ignition test.** As written in document 05, it compares $v^2/2h$ with thrust alone. On SAOCOM 1A that lights the engine at 26 km and 666 m/s, 11 s after the entry burn. Here the script predicts the burn with drag and lights at the last moment that still stops in time.

**Loss of drag behind the plume has to be modeled.** Leaving it out moves landing ignition down to 3.5 km on SAOCOM 1A and 3.6 km on CRS-12, 22 to 29% below the webcast. The simple rule used here is enough, but document 04 must own it, and it needs the exhaust packet requested as [PRP-Q1](../02-propulsion.md#10-questions-for-other-teams).

**Speeds that miss by 2 to 3% trace partly to ascent.** Reading the throttle all the way cuts the CRS-11 cutoff miss from 3.3% to 1.6%. The rest probably lies in the unpublished masses of older versions. A cutoff 1% fast raises apogee speed by 1.9%, which explains about half of the CRS-12 miss. The landing-burn speed is close to terminal velocity, so 2% there is worth 4% in mass or drag, about the scatter between flights in MBR-V6.

**The 12 t is unexplained.** All three boosters land at 34 to 35 t. A heavier upper stage, 1% in specific impulse or 1% in propellant each move this by 1.5 t or less. Either the secondary-source empty mass leaves something out, or real boosters land with several tonnes of propellant. The published ship payload favors a real 12 t of some kind, because the model overshoots without it. [Document 03](../03-structures-and-mass.md#targets-which-need-the-real-implementation) is right not to calibrate on that empty mass (STR-V24).

**Conclusion for fidelity.** F2 with a drag table by Mach number is enough for the flight path and loads of a recovery, and nothing here calls for F3 at run time. Propellant can't be judged from public data. Ignition must be solved as an event inside the step, because 10 ms is already worth about 6 m/s at fixed throttle. During descent the display should show the predicted stopping height, because ignition time controls it directly.

## 6. Sources

1. SpaceX, [*Falcon User's Guide*](https://www.spacex.com/media/falcon-users-guide-2025-05-09.pdf), May 2025. It gives total liftoff thrust as 7,605 kN in one place and 7,686 kN in a table. We use the first, which is nine times 845 kN.
2. Wikipedia, [*Falcon 9 Full Thrust*](https://en.wikipedia.org/wiki/Falcon_9_Full_Thrust), read 2026.
3. shahar603, [*Telemetry-Data*](https://github.com/shahar603/Telemetry-Data), GitHub, last changed January 2020. Speed and altitude read from SpaceX webcasts.
4. S. Stappert, J. Wilken, L. Bussler, M. Sippel (DLR), [*A Systematic Assessment and Comparison of Reusable First Stage Return Options*](https://elib.dlr.de/133400/1/IAC-2019_D2_3_10_draft_final.pdf), IAC-19-D2.3.10, 2019. It puts the payload loss for return to launch site at 50% or more for its own launchers, to a higher orbit than ours.
5. R. Braun, B. Sforzo, C. Campbell, [*Advancing Supersonic Retropropulsion Using Mars-Relevant Flight Data: An Overview*](https://ntrs.nasa.gov/api/citations/20170008535/downloads/20170008535.pdf), 2017.

Two press kits turned up in a search but could not be opened: [SAOCOM 1A](https://sky-brokers.com/wp-content/uploads/2025/06/SpaceX-SAOCOM-1A-Press-Kit.pdf) and [CRS-11](https://sky-brokers.com/wp-content/uploads/2025/03/SpaceXNASA-CRS-11-Mission-Press-kit.pdf). Compare their planned event times with the webcast readings first. We found no peer-reviewed reconstruction that tabulates a Falcon 9 trajectory.
