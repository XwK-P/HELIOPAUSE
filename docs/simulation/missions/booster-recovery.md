# Falcon 9 booster recovery reconstruction

This page flies three real Falcon 9 launches with the game's equations, from liftoff to the landing of the booster back at the launch site, and compares them with the speed and altitude shown in the launch webcasts. One flight sets the model's drag and the other two test it. On those two, the strongest air load on the way down agrees within 7%, the landing burn starts within 6 s and touchdown comes within about 5 s. Of 28 counted cases, 22 fall inside tolerance and 6 miss. The largest miss is a mass: the model lands with about 12 t more than the published weight of an empty booster, and public data can't say why.

For the player, the landing comes down to when the engine lights. At a fixed throttle, 0.1 s late means hitting the ground at about 21 m/s. Guidance that adjusts the throttle allows seconds.

| Decision | Reason |
|---|---|
| Fly boosters with engineering-level equations (F2) and a table of drag against speed. Nothing finer runs in the game. | Loads agree within 7% and event times within 2% on the two test flights |
| Light the engine at the exact moment, not at the nearest 10 ms step | At a fixed throttle, 10 ms is already worth 6 to 7 m/s at touchdown |
| Give boosters throttle guidance and a gentle last 60 m | The booster then lands below 2 m/s even if ignition is 2.4 s late, and the last seconds take about as long as on the webcasts |
| Remove most of the drag when an engine fires into the wind | Without this, the landing burn starts 18 to 28% too low |
| Show the predicted stopping height during descent | It is the one number that ignition time controls |
| Don't judge the model by the published empty mass | It can't be reconciled with the flights |
| Allow 10 s of one processor core for a recovery flown off the clock | 9.4 s at the budget for a full run |

The numbers come from [check_mission_booster.py](../checks/check_mission_booster.py), which is evidence for the design and not game code.

**What we put in.** *SAOCOM 1A, 8 October 2018.* The booster's thrust as read from the first 46 s of its own climb, the maker's figure for the upper stage, masses from secondary sources, and the flight computer's commands as read from the webcast. The first lean was set to give the altitude just before the engines stop. Three things were set on another flight, CRS-11: the strength of the drag on the way down, how far a firing engine shields the booster from it, and the flow of the entry burn. How the drag changes with speed is an average of six flights, this one among them. So the way down was also flown with the drag of CRS-11 alone, and what depends on drag has to agree both times.

**What we put in.** *CRS-11, 3 June 2017.* The same kinds of input. This is the flight that the model was set on: the strength of its drag, how far a firing engine shields the booster, and the flow of the entry burn. So how its booster comes back proves nothing and isn't counted.

**What we put in.** *CRS-12, 14 August 2017.* The same kinds of input as for SAOCOM 1A, and the same three things set on CRS-11. This flight too is one of the six behind the drag, and its way down was also flown with the drag of CRS-11 alone.

## 1. What this flight tests

After separation the booster turns around and makes three more burns. The boostback burn sends it toward the launch site, and the entry burn slows it before the dense air. The landing burn uses one engine, whose lowest thrust is more than the vehicle weighs, so it can't hover.

As one of the [reference missions](../00-foundations.md#reference-missions), this flight tests engine relight, drag with engines forward, guidance with a lowest throttle, and two vehicles under power at once. It doesn't test rotation, grid fins, wind, slosh, leg loads or navigation error. The model is a point mass.

## 2. Inputs, and how far to trust them

The flight data are speed and altitude read from the webcasts 30 times a second by a volunteer project that states no accuracy [3]. Every webcast value below is our reading of those files. The planned times in two press kits [6], [7] are 1 to 4 s earlier than our readings, except that CRS-11 landed 15 s later than planned.

Grades: **A** is the manufacturer's own figure. **B** is flight data, or a published analysis of it. **C** is a secondary source. **D** is Tuned or unconfirmed.

| Input | Value | Source | Grade |
|---|---|---|---|
| Thrust per engine at sea level | 845 kN, down to 57% of that | [1] | A |
| Upper-stage thrust | 981 kN | [1] | A |
| Vacuum thrust per engine; specific impulse in vacuum | 914 kN; 311 s | [2] | C |
| Booster empty mass; propellant | 22.2 t; 410.9 t | [2] | C |
| Upper stage empty mass; propellant; specific impulse | 4.0 t; 107.5 t; 348 s | [2] | C |
| Fairing | 1.7 t | [2] | C |
| Spacecraft: SAOCOM 1A; CRS-11; CRS-12 | 3.05 t; 8.2 t; 8.4 t. The last two are the Dragon capsule and its cargo plus 1.3 t of propellant (unconfirmed). | [9], [10] | C, D |
| Time from cutoff to upper-stage ignition | 11 s | [6] | A |
| Speed and altitude against time | In the script, every 2 s | [3] | B |
| Dynamic pressure and drag deceleration in flight | The drag from the change of the webcast's speed, the pressure from its speed in the US Standard Atmosphere 1976 | [3] | B, the pressure without that day's weather |
| Heating limit for ship landings | 200 kW/m² on a 0.5 m nose radius, from a reconstruction of SES-10 | [4] | B |
| Drag, engines first | The table in [AER-M11](../04-aerodynamics-atmospheres-entry.md#aer-m11-engine-plumes-and-the-vehicles-own-flow) | Tuned | D |
| Drag, nose first; pad coordinates | In the script (unconfirmed) | Tuned | D |

The throttle range is quoted at sea level. Air pressure takes the same 69 kN from the thrust at every setting, so the lowest throttle is 60% of full propellant flow, not 57%. The published thrusts and 311 s in vacuum imply 287.5 s at sea level, while [2] gives 282 s. The model keeps the thrusts and 311 s.

The flight computer's choices are commands, read from the webcast. They are inputs, not results.

| Command | SAOCOM 1A | CRS-11 | CRS-12 |
|---|---|---|---|
| Launch azimuth; tilt from vertical at 50 m/s, held for 8 s | 192.4°; 0.61° | 43°; 1.71° | 43°; 1.49° |
| Throttle-down | 87%, T+50 to 79 s | 83%, T+50 to 74 s | 80%, T+49 to 89 s |
| Throttle afterward | 89 to 90% | 98 to 100% | 100% |
| Main engine cutoff; boostback start, s | 141.2; 157.7 | 144.2; 162.0 | 146.5; 164.5 |
| Boostback on one engine at the start and at the end, three between, s | 4.5; 4.5 | 5.0; 5.0 | 4.2; 4.0 |
| Apogee aimed for, km | 134.1 | 120.0 | 118.3 |
| Entry burn, start altitude; end speed | 56.0 km; 587 m/s | 48.4 km; 953 m/s | 50.3 km; 863 m/s |
| Entry burn on one engine before three, s | 3.6 | 3.4 | 3.4 |

## 3. Method

| Phase | Models | Document | Level |
|---|---|---|---|
| All | Oblate-Earth gravity from ORB-M2; ORB-M10 thrust; fourth-order Runge–Kutta steps of 10 ms | [01](../01-orbital-mechanics.md) | F2 |
| Burns | PRP-M2 thrust with ambient pressure; PRP-M13 clusters; thrust rising in a straight line from 0.3 to 1.2 s after the command, slightly slower than PRP-M7's gas generator | [02](../02-propulsion.md) | F2 |
| Air | AER-M1 standard atmosphere; drag coefficient against Mach number; AER-M14 heating on a reference sphere | [04](../04-aerodynamics-atmospheres-entry.md) | F2, drag Tuned |
| Boostback | Pitch, heading and cutoff solved to reach the pad with the commanded apogee. Pitch grows linearly through the burn. | This page | F2 |
| Landing | Backup law of GNC-M11 with its 60 m gate, simplified | [05](../05-attitude-guidance-navigation-communication.md#312-gnc-m11-fuel-optimal-powered-descent) | F1 |

**Drag while firing.** The plume pushes the bow shock away and removes most of the drag. The model multiplies drag by $\max(0,\,1-C_T/6)$, where $C_T=F/(qA)$, $F$ is thrust, $q$ dynamic pressure and $A$ the 10.5 m² cross-section. This is AER-M11's rule below Mach 1, used here at every speed. The full law changes ignition altitude and peak loads by 0.2% or less.

**Landing.** The engine lights at the last moment from which a burn at 85% of full flow, drag included, slows the booster to the gate speed at 60 m. The gate speed is 24 to 25 m/s here. The throttle then holds a constant deceleration to the gate, and GNC-M11's final phase takes over. GNC-M11 itself solves for a nearly constant throttle twice a second, which makes the last seconds 0.4 to 0.7 s longer than here. Drag has to be in the ignition test: without it the SAOCOM 1A engine would light at 26 km, 11 s after the entry burn.

**What was fitted.** CRS-11 is the calibration flight and its recovery is not counted. Three numbers were set on it: the scale of the drag table, the limit of 6 in the plume rule, and 75% flow in the entry burn. Each booster's thrust was read from the first 46 s of its flight, because the older CRS-11 and CRS-12 boosters come out 6 to 7% below today's published figure. The tilt was set to match altitude 3 s before cutoff.

**What counts.** Tolerances are the defaults of [foundations section 9](../00-foundations.md#9-how-we-know-it-is-right). A case whose input or tolerance was chosen after seeing the answer is a *fit*. It is not counted, whatever its error. That covers every case with a limit of our own, and the landing-burn durations, because GNC-M11's gate was chosen after these webcasts were read. No counted row changes its result without the gate.

The shape of the drag table averages six flights, including the two tested here. Each descent was therefore run again with drag above Mach 1 taken from CRS-11 alone (*held out*). A row that depends on drag passes only if both runs pass.

## 4. Results

Every case runs in the design script.

### Ascent and separation

| Case | Quantity | Computed | Published | Error | Allowed | Source | Status |
|---|---|---|---|---|---|---|---|
| MBR-V1 | SAOCOM 1A liftoff thrust, the maker's figure [1] against the one behind the webcast's speed, MN | 7.605 | 7.49 | +1.5% | 5% | [3] | Pass |
| MBR-V2 | CRS-11 speed at cutoff, m/s | 1,741 | 1,684 | +3.4% | 1% | [3] | **Miss** |
| MBR-V2 | CRS-12 speed at cutoff, m/s | 1,661 | 1,655.5 | +0.3% | 1% | [3] | Pass |
| MBR-V2 | CRS-11, CRS-12 altitude at T+100 s, km | 23.75, 22.67 | 23.79, 22.52 | −0.2%, +0.7% | 2% | [3] | Fit, both |
| MBR-V3 | CRS-11, CRS-12 maximum dynamic pressure, from the webcast's speed in our own air, kPa | 23.3, 21.8 | 22.9, 21.9 | +1.8%, −0.4% | 10% | [3] | Fit, both |

The cutoff speeds assume full thrust after the throttle-down. The recoveries below start from ascents with the throttle read all the way to cutoff, which end 0.6% (SAOCOM 1A), 1.7% (CRS-11) and 0.8% (CRS-12) fast.

### Recovery

Each cell gives computed / webcast [3], then the error, then the error of the held-out run where drag matters. All rows of SAOCOM 1A are case MBR-V4 and all rows of CRS-12 are MBR-V5.

| Quantity | Allowed | SAOCOM 1A, MBR-V4 | Error; held out | CRS-12, MBR-V5 | Error; held out |
|---|---|---|---|---|---|
| Boostback end, s | 2% | 198.4 / 199.3 | −0.4% | 212.9 / 212.5 | +0.2% |
| Apogee, s | 2% | 232.3 / 232.0 | +0.1% | 249.1 / 249.6 | −0.2% |
| Speed at apogee, m/s | 1% | 303.5 / 301.1 | +0.8% | 477.4 / 460.6 | +3.6% **Miss** |
| Entry burn start, s | 2% | 361.2 / 360.7 | +0.2% | 368.8 / 369.6 | −0.2% |
| Speed there, m/s | 1% | 1,255 / 1,252 | +0.2% | 1,232 / 1,227 | +0.4% |
| Entry burn duration, s | 10% | 23.8 / 25.1 | −5.1% | 13.7 / 13.9 | −1.1% |
| Peak dynamic pressure, from the webcast's speed in our own air, kPa | 10% | 44.3 / 45.0 | −1.6%; +2.8% | 62.9 / 60.0 | +4.8%; +5.5% |
| Peak drag deceleration, m/s² | 10% | 27.2 / 27.4 | −0.8%; −0.6% | 40.9 / 38.6 | +6.0%; +2.0% |
| Landing burn start, s | 2% | 437.8 / 436.5 | +0.3%; +0.1% | 428.6 / 433.2 | −1.1%; −1.2% |
| Altitude there, km | 10% | 4.45 / 4.88 | −8.8%; −7.4% Fit | 4.89 / 4.59 | +6.5%; +8.7% Fit |
| Speed there, m/s | 1% | 312.5 / 310.6 | +0.6%; +2.3% **Miss** | 329.2 / 316.9 | +3.9%; +6.5% **Miss** |
| Landing burn duration, s | 10% | 30.8 / 33.5 | −8.0%; −8.0% Fit | 32.9 / 32.6 | +1.0%; +1.3% Fit |
| Touchdown, s | 2% | 468.7 / 470 | −0.3%; −0.5% | 461.5 / 465.8 | −0.9%; −1.0% |

Entries without a label pass. The webcast shows no dynamic pressure. Ours is its speed in the standard atmosphere, so a wrong density would spoil both sides alike. Apogee time and entry-burn start are weak tests, because the altitudes behind them are commands. The SAOCOM 1A webcast stops at 11.9 m/s, so its touchdown time is extrapolated.

| Case | Quantity | Computed | Reference | Allowed | Status |
|---|---|---|---|---|---|
| MBR-V6 | Orbital energy after 200 s without thrust or air, relative change | Below 10⁻¹² | 0 | 10⁻⁶ | Pass |
| MBR-V7 | SAOCOM 1A mass at touchdown, t | 34.6 | 22.2 empty [2] | 8.2 t, 2% of the load | **Miss**, +12.4 t |

SAOCOM 1A burns 30.8 t in boostback, 14.2 t in the entry burn and 7.3 t in landing. For CRS-12 the figures are 36.3, 7.3 and 7.4 t. None is published.

**Heating.** Sutton–Graves heating on a 0.5 m sphere peaks at 25 to 64 kW/m² on these three flights. Without its entry burn, SAOCOM 1A would reach 187 kW/m², 170 kPa and 7.7 g, against 25 kW/m², 44 kPa and 2.8 g. For SES-10, with an assumed 60 t at cutoff, an 18 s entry burn at full thrust has to end at 1,633 m/s to stay at the limit of [4] (about 20 m/s less or more for 5 t more or less). No end speed is published. The exhaust also heats the base during the entry burn [5]. Document 04 models that.

### Ignition time and touchdown speed

If the throttle is fixed at the value that just stops the booster (84.7% flow here), an ignition error $\delta t$ becomes a height error $\delta h$ of about 214 m per second. The touchdown speed is about $\sqrt{2a\,\delta h}$, with $a$ the net deceleration near the ground, 10.1 m/s². Thrust over weight there is 1.39 at the lowest throttle and 2.43 at full.

| Ignition error | Late: touchdown speed | Early: stops at, then falls and hits at |
|---|---|---|
| 0.01 s | 7 m/s | 2 m, 6 m/s |
| 0.05 s | 15 m/s | 11 m, 14 m/s |
| 0.1 s | 21 m/s | 21 m, 20 m/s |
| 0.2 s | 29 m/s | 43 m, 29 m/s |
| 0.5 s | 46 m/s | 107 m, 46 m/s |
| 1.0 s | 64 m/s | 214 m, 65 m/s |

A quarter of the error still leaves half the speed. The 6 m/s that [document 09](../09-surface-contact-and-landing.md#srf-m4-landing-gear) uses to size a booster leg allows 8 ms. MBR-V8 compares the model with this law: the speed ratio for four times the error is 1.98 against 2 (10% allowed), and the speed at 0.1 s is 20.8 m/s in both (5%). Both are fits, because the limits are ours.

Other errors act like late ignition. At fixed throttle, thrust 1% low equals 0.29 s, 500 kg of extra mass 0.42 s, and drag 5% low 0.23 s. In the game such errors are fixed when the booster is built, and the weather by the campaign seed, so a hard landing always has a cause that can be found. Guidance that recomputes the throttle absorbs them until it reaches full thrust.

| Case with throttle guidance and the 60 m gate | Result |
|---|---|
| Ignition window for touchdown under 2 m/s | From at least 16 s early (the end of the scan) to 2.4 s late |
| 2.5, 2.7, 3.0 and 3.5 s late | 12, 25, 38 and 53 m/s |
| 4 s early; 8 s early | Lands safely, uses 8.1 t; 9.0 t instead of 7.3 t |
| Lowest throttle 70% instead of 57% | 5.0 s early to 2.2 s late |
| Booster of 25.9 t at touchdown instead of 34.6 t | 6.0 s early to 1.3 s late |
| Constant deceleration to the ground, no gate | 15 s early to 2.0 s late, uses 7.0 t |
| Three engines instead of one, fixed throttle | Saves 2.7 t, but 0.1 s late means 41 m/s |

### Payload penalty

Payload is to a 200 km circular orbit, due east from Florida (MBR-V9). We assume that an expended booster keeps 2 t of propellant and the upper stage 0.6 t, and that the fairing leaves 60 s after upper-stage ignition.

| Booster | Computed | Published [2] | Error | Allowed | Share of payload lost | Status |
|---|---|---|---|---|---|---|
| Expended | 24.3 t | 22.8 t | +6.5% | 5% | None | **Miss** |
| Lands on a ship | 19.4 t | 18.5 t | +4.7% | 5% | 20.2% against 18.9%, 5 points allowed | Fit, both |
| Returns to launch site | 14.9 t | None found | | | 39% | |

The ship case starts its entry burn at 60 km and ends it where heating stays at the 200 kW/m² limit. It is a fit because that limit was adopted after seeing the published payload. Both recovery cases carry the unexplained 12 t. Without it the ship payload would be 21.5 t and the loss 11%. SpaceX's chief executive once put the penalty for a reusable booster at 30 to 40% [8], without saying which kind of landing.

### Live vehicles and computing cost

The SAOCOM 1A booster and upper stage are in flight together for 327 s and under power together for 95 s. The booster could run in Coast from T+198 to 296 s, while its dynamic pressure is below 0.01 Pa, but the clock can't pass 10× because the upper stage is still burning. One Falcon 9 takes two of the [four guaranteed Live places](../00-foundations.md#5-step-sizes), and a triple-core rocket with two returning side boosters takes all four.

| Delegated flight job, launch to touchdown and orbit | Value |
|---|---|
| Steps at 10 ms, booster with the stack before separation; upper stage after it | 46,900; 47,000 |
| Steps at 1 ms, for 5 s of leg contact | 5,000 |
| Operations per vehicle, from the cost sections of documents 01 to 06 | 1.7 million per simulated second, plus 40,000 per running engine |
| Whole flight, with convex landing guidance | 2.0 billion operations |
| Time on one core at the 10 million operations per simulated second that [document 15](../15-prediction-and-explanation.md#6-time-warp-packets-and-cost) budgets until real code is measured | 9.4 s per job, 47 minutes for 300 |

A recovery advanced from a certified table follows [foundations section 4.4](../00-foundations.md#44-delegated-flights): the table gives propellant margin, wear and loads, and never decides whether the landing succeeds. Steps of 50 ms change touchdown time by 0.07 s, so 10 ms is ample for the trajectory as long as ignition is solved as an event.

### Targets for the real implementation

GNC-V24 in [document 05](../05-attitude-guidance-navigation-communication.md#8-validation) and AER-V34 in [document 04](../04-aerodynamics-atmospheres-entry.md#targets-for-the-real-implementation) test their own parts of this flight.

| Case | Quantity | Expected | Allowed | Source | Venue | Status |
|---|---|---|---|---|---|---|
| MBR-V10 | SAOCOM 1A and CRS-12 with the full models (rotation, tank state, GNC-M11's convex plan, AER-M11), from the commands in section 2 | The webcast values of the recovery table; touchdown at or below 2 m/s | As in that table | [3] | Headless mission | Target |
| MBR-V11 | The same flight as a delegated job and in Live | Identical event times, propellant and peak loads | None | Foundations 4.4 | Headless mission | Target |

## 5. What the misses mean

**Speed at cutoff and apogee.** Reading the throttle all the way cuts the CRS-11 cutoff miss from 3.4% to 1.7%. The rest probably lies in the unpublished masses of older versions. A cutoff 1% fast raises apogee speed by 1.9%, and 1 t more spacecraft mass lowers it by 1.0% on CRS-12. Together these explain at most two thirds of that miss.

**Speed at landing-burn start.** It is close to terminal velocity, so 1% there is worth 2% in mass or drag. Drag area over mass varies between six flights by up to 4% on average and 11% at a single Mach number, and the model doesn't have the air density of the day. On CRS-12 the model also lights 330 m higher. The webcast speed at that altitude is 322 m/s, which leaves a difference of 2.4%.

**The 12 t is unexplained.** All three boosters land at 34 to 35 t. Taking the published 282 s at sea level as correct, with the thrusts, removes 2.9 t. An upper stage 4 t heavier or 1% more propellant moves the result by 1.4 t or less. Either the published empty mass leaves something out, or real boosters land with several tonnes of propellant. [Document 03](../03-structures-and-mass.md#targets-which-need-the-real-implementation) doesn't use that empty mass (STR-V24).

**Expendable payload.** The model is 1.5 t optimistic. Reserves and steering losses that aren't published would lower it.

**The end of the landing burn.** With a constant deceleration to the ground, the last 50 m/s take 4.6 to 4.7 s and the SAOCOM 1A burn is 14.6% too short. With the 60 m gate they take 6.8, 7.1 and 7.2 s, against 6.6, 7.3 and 7.4 s on the webcasts. The gate height was chosen to match these flights, so this is a fit.

## 6. Sources

1. SpaceX, [*Falcon User's Guide*](https://www.spacex.com/media/falcon-users-guide-2025-05-09.pdf), May 2025. It gives total liftoff thrust as 7,605 kN in one place and 7,686 kN in a table. We use the first, which is nine times 845 kN. The lowest throttle is 108,300 of 190,000 lbf at sea level.
2. Wikipedia, [*Falcon 9 Full Thrust*](https://en.wikipedia.org/wiki/Falcon_9_Full_Thrust), read 2026. Propellant is the sum of its tank capacities. It gives 934 kN for the upper stage, where we follow [1].
3. shahar603, [*Telemetry-Data*](https://github.com/shahar603/Telemetry-Data), GitHub, last changed January 2020. Speed and altitude read from SpaceX webcasts.
4. S. Stappert, J. Wilken, L. Bussler, M. Sippel (DLR), [*A Systematic Assessment and Comparison of Reusable First Stage Return Options*](https://elib.dlr.de/133400/1/IAC-2019_D2_3_10_draft_final.pdf), IAC-19-D2.3.10, 2019. For its own launchers it puts the payload loss of a return to the launch site at 50% or more, to a higher orbit than ours.
5. R. Braun, B. Sforzo, C. Campbell, [*Advancing Supersonic Retropropulsion Using Mars-Relevant Flight Data: An Overview*](https://ntrs.nasa.gov/api/citations/20170008535/downloads/20170008535.pdf), 2017.
6. SpaceX, [*SAOCOM 1A press kit*](https://sky-brokers.com/wp-content/uploads/2025/06/SpaceX-SAOCOM-1A-Press-Kit.pdf), 2018. Planned event times.
7. SpaceX and NASA, [*CRS-11 press kit*](https://sky-brokers.com/wp-content/uploads/2025/03/SpaceXNASA-CRS-11-Mission-Press-kit.pdf), 2017. Planned event times.
8. SpaceNews, [article on Falcon 9 prices and performance](https://spacenews.com/?p=59703), quoting Elon Musk.
9. Wikipedia, [*SpaceX CRS-11*](https://en.wikipedia.org/wiki/SpaceX_CRS-11) and [*SpaceX CRS-12*](https://en.wikipedia.org/wiki/SpaceX_CRS-12), read 2026. Capsule 4.2 t, cargo 2.71 and 2.91 t.
10. eoPortal, [*SAOCOM*](https://www.eoportal.org/satellite-missions/saocom). It gives 3,050 kg for the identical SAOCOM 1B, and other figures elsewhere on the page.
