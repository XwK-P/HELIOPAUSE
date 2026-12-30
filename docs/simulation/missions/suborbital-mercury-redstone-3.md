# Mercury-Redstone 3 reconstruction

On 5 May 1961 Alan Shepard flew 187 km up and 487 km out over the Atlantic in just over 15 minutes. This page flies that mission from liftoff to splashdown with the game's equations. Given the measured engine and the speed and direction at engine cutoff, the model predicts the peak altitude within 0.4%, the distance within 3.3% and the time of splashdown within 11 s. Over this flight, two others and the engine tests, 31 of 42 cases fall inside tolerance. The two misses that matter most are that our booster reaches its cutoff speed 4.4 s too early, and that the real engine kept pushing for longer after shutdown than the first form of our engine model did. The game now gives engines of this type the longer shutdown that this flight shows.

The same code also flies Mercury-Redstone 4, Mercury-Redstone 2 and a V-2. The numbers come from [check_mission_suborbital.py](../checks/check_mission_suborbital.py), which is evidence for the design and not game code.

| Decision | Reason |
|---|---|
| Build the first crewed suborbital flight from the 61 models in [section 5](#5-which-models-this-flight-needs), and leave the others for later | Leaving out the rest moves the splashdown by about 1 km or less where we could measure it |
| Make "cut the engine at a measured speed" a part the player can fit | It cuts the splashdown error from 28 km to 7 km |
| Give every engine its own shutdown length | A tenth of a second is worth 2.4 km |
| Don't tune the engine model to the published engine tables | They contradict themselves and the flights |

**What we put in.** *Mercury-Redstone 3, 5 May 1961.* The published masses, the engine's thrust and efficiency as measured in this flight, the launch direction, the tilt program, the times of the retrorockets, and the heights at which the parachutes open. How far the rocket first leans over and the speed at which its engine stops were set, once to the published speed and direction at cutoff and once to the published height and distance. Where the height and distance were set, they prove nothing. The capsule's mass after separation and the force of its retrorockets are our estimates.

**What we put in.** *Mercury-Redstone 4, 21 July 1961.* This flight's own liftoff mass, launch direction, engine figures, and speed and direction at cutoff. Everything else is as in Mercury-Redstone 3. Nothing was set to its height or distance.

**What we put in.** *Mercury-Redstone 2, 31 January 1961.* This flight's own engine figures, highest speed and direction at cutoff. Its liftoff mass was never published where we looked, so it has that of Mercury-Redstone 3. Its escape rocket gave the last of the speed, and here the engine burns longer instead.

**What we put in.** *V-2 at its longest range, Second World War.* The published mass, thrust, efficiency and burn time of the type, not of one flight. It is tilted for the longest range, and nothing was set. The published figures disagree with each other, so its misses say little.

## 1. What this flight tests

This is the Mercury-Redstone 3 entry in the [reference missions](../00-foundations.md#reference-missions). It covers a static fire, a powered climb through the air, separation, a coast, three small retrorockets, an entry, two parachutes and a landing at sea. All of it except the static fire can be checked against two reports on the flight.

It doesn't test rotation, hand-flying, tank pressure, structural loads, cabin air, navigation error or the shock of the splashdown. The model is a point mass whose thrust direction is prescribed.

## 2. Inputs, and how far to trust them

Grades: **A** is a figure from the organization that built or flew the vehicle. **B** is flight data, or a published analysis of it. **C** is a secondary source. **D** is Tuned or unconfirmed.

| Input | Value | Source | Grade |
|---|---|---|---|
| Thrust and specific impulse at sea level, measured on this flight | 78,860 lbf (350.8 kN); 214.8 s | [2] | B |
| Liftoff mass; booster empty; spacecraft with escape tower | 66,098, 8,195 and 4,040 lb (29,982, 3,717 and 1,833 kg) | [1], [2] | A |
| Extra thrust in vacuum | 10,588 lbf (47.1 kN) | [4] | C |
| Speed at cutoff, inertial; angle from the vertical | 7,388 ft/s (2,252 m/s); 41°, given to the nearest degree | [1], [2] | B |
| Launch azimuth | 102° | [2] | B, the report also implies 105° |
| Tilt program | Starts at 15.0 s at 0.67° per second, stops at 131.7 s | [2] | A |
| Liftoff thrust; separation delay | 85% of rated; 9.5 s | [2] | A |
| Capsule drag coefficient, blunt end first | 1.55 on 2.81 m² at supersonic speed | [6] | B |
| Retrorockets | Three, 10 s each, lit at 314, 319 and 324 s, 34° pitch | [1] | B |
| Parachutes | 6 ft drogue at 21,000 ft, 63 ft main at 10,000 ft | [1] | A |
| Capsule mass at separation, entry and landing | 1,295, 1,099 and 1,051 kg | Estimates; landing from [8] | D, D, C |
| Retrorocket thrust and specific impulse; separation push; reefed share of the main parachute, open at once, and the time it is held | 1,000 lbf and 230 s; 15 ft/s; 10% and 3 s | Estimates | D |
| Fin area, nose angle, wind (none) | In the script | Estimates | D |
| A-7 engine: chamber pressure, mixture ratio, area ratio | 318 psi, 1.324, 3.61 | [4] | C |
| V-2: launch mass, thrust, specific impulse, burn | 12,700 kg, 25 t, 203 s, 65 s | [4], [7] | C |

**The published A-7 figures conflict.** The usual table [4] gives 82,977 lbf, 355 lb/s and 235 s at sea level. With its chamber pressure and area ratio, that needs a characteristic velocity of 1,753 m/s, and complete combustion could reach only 1,654 m/s. Four Mercury-Redstone flights measured 214.8 to 217.4 s [2]. The flights here use each flight's own measured thrust and specific impulse. The table is used only for the engine test, SUB-V1, and for the thrust gained in vacuum.

## 3. Method

| Phase | Models | Document | Level |
|---|---|---|---|
| All | ORB-M2 gravity with Earth's oblateness, ORB-M10 thrust, fourth-order Runge–Kutta steps of 50 ms, longer in the coast and under the main parachute | [01](../01-orbital-mechanics.md) | F2 |
| Static fire | PRP-M1 and PRP-M2, with the 0.975 throat flow coefficient | [02](../02-propulsion.md#prp-m2-delivered-thrust-and-specific-impulse) | F1 |
| Burn and cutoff | Thrust rising as outside pressure falls; a shutdown worth 0.38 s of full thrust, close to the 0.37 s of the shorter schedule of PRP-M7. Its longer schedule for peroxide turbines, 1.05 s, was fitted to this flight, so using it here would prove nothing | [02](../02-propulsion.md#prp-m7-start-throttle-and-shutdown) | F2 |
| Steering | Open-loop part of GNC-M9: a small kick, then thrust along the airflow, then a fixed direction | [05](../05-attitude-guidance-navigation-communication.md#310-gnc-m9-ascent-guidance) | F2 |
| Air | AER-M1 and AER-M2, AER-M8 drag for the rocket and for the slow capsule, AER-M12 parachutes, AER-M14 heating | [04](../04-aerodynamics-atmospheres-entry.md) | F2 |
| Crew load | CRW-M12 | [07](../07-life-support-and-crew.md#crw-m12-acceleration) | F2 |

Two numbers are left free, the kick angle and the cutoff speed. They are commands of the real vehicle, and we solve for them in two ways:

- **Prediction (SUB-V2, SUB-V5).** They are set to give the published speed and angle at cutoff. Everything after that is a result.
- **Fit (SUB-V3).** They are set to give the published altitude and distance. Those two rows prove nothing, and the other rows are results.

Tolerances are the foundations defaults: 2% on times, 1% on speeds, 5% on engine performance and 10% on loads. We set 5% for altitude, range and the weightless time, 10 km for the splashdown point, and for the V-2 5% on its speed and 10% on its altitude and range. Each row states its own. The published values were known while the model was built, so none of this is a blind test. SUB-V1 belongs in a component test, SUB-V7 in a design script, and the rest in headless missions.

## 4. Results

### Engines on the stand (SUB-V1)

| Quantity | A-7 computed | Published [4] | Error | V-2 computed | Published [4] | Error |
|---|---|---|---|---|---|---|
| Specific impulse at sea level, s | 222.6 | 235 | −5.3% **Miss** | 207.1 | 203 | +2.0% |
| Specific impulse in vacuum, s | 250.1 | 265 | −5.6% **Miss** | 238.3 | 239 | −0.3% |
| Propellant flow, kg/s | 169.1 | 161.0 | +5.0% | 120.5 | 129.7 | −7.1% **Miss** |
| Sea level, against the mean of four flights [2], s | 222.6 | 216.4 | +2.9% | | | |

### Mercury-Redstone 3

| Case | Quantity | Computed | Published | Error | Allowed | Result |
|---|---|---|---|---|---|---|
| SUB-V2 | Apogee, km | 186.7 | 187.5 [5] | −0.4% | 5% | Pass |
| SUB-V2 | Range, km | 471.4 | 487.3 [5] | −3.3% | 5% | Pass |
| SUB-V2 | Splashdown, s | 932.9 | 922 [1] | +1.2% | 2% | Pass |
| SUB-V3 | Apogee; range, km | 187.5; 487.3 | 187.5; 487.3 [5] | 0% | 1% | Fit |
| SUB-V3 | Inertial speed at cutoff, m/s | 2,281 | 2,252 [1] | +1.3% | 1% | **Miss** |
| SUB-V3 | Highest inertial speed, m/s | 2,295 | 2,295 [5] | 0.0% | 1% | Pass |
| SUB-V3 | Highest speed over the ground, m/s | 2,004 | 1,996 [5] | +0.4% | 1% | Pass |
| SUB-V3 | Engine cutoff, s | 137.6 | 142 [1] | −3.1% | 2% | **Miss** |
| SUB-V3 | Peak load going up, g | 5.75 | 6.2 [1] | −7.2% | 10% | Pass |
| SUB-V3 | Highest dynamic pressure, kPa | 29.5 | 28.1 [2] | +5.0% | 10% | Pass |
| SUB-V3 | Time of that, s | 74.4 | 84 [1] | −11.5% | 2% | **Miss** |
| SUB-V3 | Apogee, s | 305.8 | 311 [1] | −1.7% | 2% | Pass |
| SUB-V3 | Entry begins (0.05 g), s | 461.5 | 468 [1] | −1.4% | 2% | Pass |
| SUB-V3 | Weightless, without retrofire, s | 303.9 | 304 [2] | 0.0% | 5% | Pass |
| SUB-V3 | Peak entry load, g | 10.84 | 11.0 [1] | −1.5% | 10% | Pass |
| SUB-V3 | Time of that, s | 492.8 | 500 [1] | −1.5% | 2% | Pass |
| SUB-V3 | Drogue; main parachute, s | 573.4; 613.4 | 578; 615 [1] | −0.8%; −0.3% | 2% | Pass, both |
| SUB-V3 | Splashdown, s | 934.7 | 922 [1], 928 [3] | +1.4% | 2% | Pass |
| SUB-V3 | Splashdown point, km from the published one | 16.3 | 0 [1] | | 10 km | **Miss** |

The capsule hits the water at 8.5 m/s, against about 9.1 m/s in the report [1]. Its main parachute comes to line stretch at 75 m/s and 2.5 kPa, well inside what a reefed ringsail is made for. The script opens it in a simple way: 10% of the full drag at once, held for 3 s, then the rest in 2 s. That is enough for the time of the splashdown, but not for the opening loads. The full rule of [AER-M12](../04-aerodynamics-atmospheres-entry.md#aer-m12-parachutes) lets the canopy grow over seconds. With a reefed share of 15% and the line around the skirt cut after 4 s it gives 1.7 and 4.1 g, where the flight had two spikes of at most 4 g [1] (AER-V46). We found no source for the real share or the real time.

The entry load reaches 64% of the crew limit in CRW-M12, at 10.4 g held for 3.7 s. Document 07 finds 76% from a simpler pulse. Heating peaks at 7.6 W/cm² and totals 165 J/cm², low enough for the solid beryllium heat shield of this flight [1].

### Other flights with the same code

Each row uses that vehicle's own published engine and cutoff data, with two substitutions for Mercury-Redstone 2: the liftoff mass of Mercury-Redstone 3, because none is published, and a longer burn in place of the escape rocket that gave the last of its speed. The V-2 gets no fitting at all. It is tilted for the longest range.

| Case | Quantity | Computed | Published | Error | Allowed | Result |
|---|---|---|---|---|---|---|
| SUB-V5 | Mercury-Redstone 4: apogee; range, km | 197.1; 499.2 | 190.3; 486.2 [2] | +3.6%; +2.7% | 5% | Pass, both |
| SUB-V5 | Highest dynamic pressure, kPa | 29.3 | 29.0 [2] | +1.2% | 10% | Pass |
| SUB-V5 | Peak load up; on entry, g | 5.78; 11.3 | 6.3; 11.1 [2] | −8.3%; +2.0% | 10% | Pass, both |
| SUB-V5 | Weightless time; flight time, s | 315.4; 945.5 | 300 [2]; 937 [5] | +5.1%; +0.9% | 5%; 2% | **Miss**; pass |
| SUB-V5 | Mercury-Redstone 2: apogee; range, km | 254.6; 681.8 | 252.7; 672.3 [5] | +0.7%; +1.4% | 5% | Pass, both |
| SUB-V5 | Mercury-Redstone 2: peak entry load, g; flight time, s | 15.0; 1,002 | 14.7 [2]; 999 [5] | +2.0%; +0.3% | 10%; 2% | Pass, both |
| SUB-V6 | V-2: highest speed, m/s | 1,490 | 1,600 [7] | −6.9% | 5% | **Miss** |
| SUB-V6 | V-2: range; peak altitude, km | 277.9; 76.1 | 320 [7]; 88 [8] | −13.2%; −13.5% | 10% | **Miss**, both |
| SUB-V7 | Range and peak entry load, 50 ms against 25 ms steps | Equal to 0.01% and 0.1% | | | 0.01%; 0.1% | Pass, both |

### What moves the splashdown

The nominal tilt program is stored against time, as the Redstone's was, and one thing is changed at a time. Each cell gives kilometers along the track, positive when long. The three columns are three ways to stop the engine.

| Change | At a measured speed (as flown) | On a timer | When propellant runs out |
|---|---|---|---|
| Thrust +1% | +1.1 | +34.8 | +0.4 |
| Specific impulse +1% | −0.7 | −17.9 | +14.7 |
| Liftoff mass +1% | −1.3 | −33.1 | +8.7 |
| Ascent drag +10% | −0.2 | −5.4 | −5.4 |
| Capsule drag +10% | −0.5 | −0.5 | −0.5 |
| Tilt program +1% | +2.7 | +2.5 | +2.5 |
| Cutoff speed +0.1% | +1.4 | | |
| Shutdown 0.1 s longer | +2.4 | +2.4 | +2.4 |
| Tailwind 10 m/s at all heights | +7.9 | +8.5 | +8.5 |
| Mean wind of May over Cape Canaveral, from the tables of AER-M5 down to the ground | +3.6 | +4.0 | +4.0 |
| Wind that a balloon measured on the launch morning | +2.5 | +3.1 | +3.1 |
| No retrofire | +23.7 | +23.7 | +23.7 |
| **All errors together, one standard deviation** | **7.2** | **28.5** | **10.1** |

A crosswind of 10 m/s moves the point 8.2 km sideways, and 1° of launch heading moves it 8.7 km. About half of the wind's effect comes from below 3 km, mostly while drifting under the main parachute. On an uncrewed test in March 1961, a 119-knot jet stream carried the impact 10 km farther than expected [2]. The wind of Shepard's own morning is known from a balloon sounding, in `oracles/seat/winds/1961-05-05.csv`. It was light, at most 11 m/s below 10 km and 30 m/s at 14 km, so it explains little of the 16 km by which the model misses the splashdown point.

The last row uses the unit spreads of [PRE-M2](../15-prediction-and-explanation.md#pre-m2-starting-widths) for thrust (0.7%), specific impulse (0.5%) and ascent drag (0.5%), the random wind of AER-M5, and our estimates for the rest: 0.3% in mass and accelerometer scale, 0.5% in tilt, and 3% in capsule drag and air density. All of these are fixed when the hardware is built, or by place and time for the weather, so the same flight always ends at the same point.

The drag of the nose follows an older rule for speeds near that of sound. The script also flies the measured table that AER-M8 has now. It lowers the greatest dynamic pressure by 0.5 kPa, 2% closer to the flight, and delays cutoff by 0.1 s.

With speed cutoff, wind causes most of the error. With a timer, thrust does. In the game, a rocket that stops its engine on a clock should therefore scatter widely until the player learns its thrust on the test stand or fits an accelerometer. Once the engine has stopped, most of the uncertainty is gone. On the real flight, the point computed just after cutoff was within 3 miles of where the capsule was picked up [1].

## 5. Which models this flight needs

This is one person's flight, from the drawing board to the sea. Everything not listed can wait. The model names are explained in the [domain documents](../00-foundations.md#6-ownership).

| Stage | Needed for the first version |
|---|---|
| Design and build | PRP-M1, PRP-M2, PRP-M4, PRP-M5, PRP-M6, PRP-M17; STR-M1 to STR-M6 |
| Static fire | PRP-M7, PRP-M18; PRE-M1 to PRE-M4 |
| Climb | ORB-M2, ORB-M3, ORB-M6, ORB-M8, ORB-M10; PRP-M8, PRP-M12; AER-M1, AER-M5, AER-M6, AER-M7, AER-M8, AER-M11; GNC-M1, GNC-M3, GNC-M5, GNC-M14, GNC-M15, GNC-M18 and the open-loop half of GNC-M9; SRF-M3 for the launch pad |
| Separation, coast, escape | STR-M12; PRP-M14, PRP-M16; GNC-M7; ORB-M12 |
| Entry and landing | AER-M9, AER-M12, AER-M14; SRF-M9 |
| Cabin and person | CRW-M2, CRW-M4, CRW-M5, CRW-M12, CRW-M19; THP-M1, THP-M11, THP-M13 |
| Failures and their record | FLR-M1, FLR-M2, FLR-M4, FLR-M9; PRE-M10 |

| Can wait | What it costs here |
|---|---|
| Air above 86 km (AER-M2) | 0.1 km of range |
| Higher gravity terms than oblateness | Less than oblateness itself, which is worth 1.1 km sideways |
| Closed-loop ascent guidance (rest of GNC-M9) | Nothing, because the Redstone flew a stored tilt program [2] |
| Layered heat-shield response (AER-M17), blackout (AER-M18) | The beryllium shield can be one temperature in THP-M1, and the plasma of a 2 km/s entry doesn't block radio (unconfirmed) |
| Bending, slosh and pogo in motion (STR-M8 to STR-M10) | Not measured. Bending fed into the steering on earlier flights [2], so GNC-M6 stability margins should come next |
| Space weather (08), world knowledge (14), long-stay life support | Nothing in 15 minutes |

These cheap effects can't be dropped. Without the thrust gained as air thins, apogee is 13 km low. Without drag on the way up it is 9.7 km high. Without the shutdown tail the capsule lands 8.6 km short.

**Time warp and cost.** Dynamic pressure is below 0.01 Pa from 196 to 411 s, so under automatic control the capsule could run in [Coast](../00-foundations.md#41-regimes) for that stretch, except during retrofire. Flown by hand it stays in Live throughout. The spent booster falls as a simple point mass, so the flight uses one Live place. At 10 ms it takes 93,500 steps. At [document 15's](../15-prediction-and-explanation.md#6-time-warp-packets-and-cost) budget of 10 million operations per simulated second that is 9.3 billion operations, or about 9 s of one core as a [delegated flight job](../00-foundations.md#44-delegated-flights).

## 6. What the misses mean

**The booster climbs too well.** Published thrust, specific impulse, mass and burn time agree with each other: 142 s of burning leaves a mass that gives 6.4 g before drag. The model reaches the same speed with 740 kg more propellant left, so the real vehicle lost more speed on the way up. Half as much drag again moves cutoff by only 1.3 s. Taking away 5% of the thrust while keeping the flow gives cutoff at 141.7 s, 6.05 g, and highest dynamic pressure at 79.5 s, against the 80 s that [2] gives for a normal flight. The four steering vanes in the exhaust would take 0.7% by [PRP-M12](../02-propulsion.md#prp-m12-thrust-vector-control-actuators), so most of this loss is unexplained.

**The real engine took longer to stop.** The published speeds rise by 43 m/s after cutoff, and the model's by 13 m/s. A shutdown worth 1.00 s of full thrust instead of 0.38 s would close the gap, and the SUB-V2 range would then come out at 485.9 km. The report expects zero thrust only about 3.2 s after cutoff, and says that gas trapped at separation added to the push [2]. This is a diagnosis made after seeing the numbers, so we don't count it here. PRP-M7 now gives peroxide-turbine engines a shutdown worth 1.05 s, as a fit to this flight.

**The splashdown point is limited by the records.** The computed point is 6.4 km long and 15.0 km left. The published coordinates are 480.6 km from the pad, while the published range is 487.3 km, which accounts for the length. The report gives the azimuth as 102° in two sections and implies 105° in a third. With 105° the point falls 11.0 km to the right instead. On Mercury-Redstone 4, whose 100° isn't in doubt, it falls 4.4 km to the right of the coordinates in [8].

**The A-7 table is more likely wrong than the engine model.** It asks for more than complete combustion can give. Against four flights, PRP-M2 is 2.9% high, not 5% low.

**Mercury-Redstone 4** misses its weightless time by a hair because its apogee is 3.6% high. The cutoff angle is published to the nearest degree, and 1° is worth about 5 km of apogee.

**The V-2 can't be judged from public figures.** Source [7] alone gives both 1,600 m/s and 5,400 km/h (1,500 m/s), burns from 65 to 70 s, and flows of 125 and 130 kg/s. Two more seconds of burning would give 319 km and 85 km. The flight shows that the code handles a second vehicle, and little more.

**Conclusion for fidelity.** The arc fixes what the passenger feels. Seven different boosters, each fitted to the same altitude and range (SUB-V4), all give 10.8 g on entry, a top speed within 1% and a flight time within 5 s. F2 with a drag table is enough for the path and the loads. The climb needs better data on shutdown and thrust losses, not a finer model.

## 7. Sources

1. NASA, [*Proceedings of a Conference on Results of the First U.S. Manned Suborbital Space Flight*](https://ntrs.nasa.gov/api/citations/19720065957/downloads/19720065957.pdf), June 1961.
2. J. L. Cassidy, R. I. Johnson, J. C. Leveye, F. E. Miller, [*The Mercury-Redstone Project*](https://ntrs.nasa.gov/citations/19670028606), NASA TM X-53107, December 1964. Table 8-1 for the engine and cutoff values, sections 3.3, 7 and 8 for the launch azimuth.
3. L. S. Swenson, J. M. Grimwood, C. C. Alexander, [*This New Ocean*](https://www.nasa.gov/wp-content/uploads/2023/02/SP-4201.pdf), NASA SP-4201. Its flight table gives 15 min 28 s.
4. Aircraft Engine Historical Society, [Redstone engine data](https://enginehistory.org/Rockets/RPE04/RPE04-2.shtml), with a column for the V-2.
5. J. M. Grimwood, [*Project Mercury: A Chronology*, appendix 3](https://www.nasa.gov/wp-content/uploads/static/history/SP-4001/app3.htm), NASA SP-4001.
6. H. T. Baber, H. S. Carter, R. D. English, [*Flight Test of a Little Joe Boosted Full-Scale Spacecraft Model and Escape System for Project Mercury*](https://ntrs.nasa.gov/citations/19670022650), NASA TM X-629, May 1962.
7. v2rocket.com, [*A-4/V-2 Makeup*](http://www.v2rocket.com/start/makeup/design.html).
8. Wikipedia, [*Mercury-Redstone 3*](https://en.wikipedia.org/wiki/Mercury-Redstone_3) (landing mass), [*Mercury-Redstone 4*](https://en.wikipedia.org/wiki/Mercury-Redstone_4) (splashdown point) and [*V-2 rocket*](https://en.wikipedia.org/wiki/V-2_rocket) (peak altitude), read 2026.
