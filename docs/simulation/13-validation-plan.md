# 13. Validation plan

This document says how we will show that the simulation is right, in what order, and what we already know is wrong. Every document in this set lists test cases that compare a model with an exact solution or with something that was measured on a real rocket, spacecraft or person. They are gathered in one file, [reference/validation-cases.csv](reference/validation-cases.csv), with the expected value, the tolerance, the source and the milestone at which a build must pass them. Small scripts have already run most of them on the simplified equations. The tables below count the results as they stand, including the misses.

| Decision | What it means |
|---|---|
| Every case belongs to a milestone, and a milestone can't be judged until its cases have run in the game's own code | Players never judge a build whose physics hasn't been checked |
| A result from a design script is evidence for the equations, not for the game | Each case runs again in the real code as a component test or a headless mission |
| Whole flights count for more than parts | Five missions are worked through from start to end with only published data as input: one ground firing and eight real flights |
| A fit is never counted as evidence | If a number was chosen to match a flight, that flight can't prove the model |
| A miss stays visible | Its true error is written down, a build may not make it worse, and the tolerance isn't widened to hide it |

## 1. What the words mean

[Foundations, section 9](00-foundations.md#9-how-we-know-it-is-right) defines the kinds of case, the default tolerances and the labels. The list uses these states.

| State in the list | Meaning today | What it becomes in the game's code |
|---|---|---|
| pass | The design script meets the tolerance | Must pass from the first merge of the model |
| provisional | Meets it against a value that could not be confirmed in an opened source | The same, and the source is still owed |
| miss | Outside the tolerance, with the error stated in the document | A documented miss. The build fails if the error grows. |
| fit | An input or a tolerance was chosen with the answer in view | Kept as a check against accidental change, never as evidence |
| mixed | The row holds several results that differ | Split into one test per result |
| target | Needs the real implementation or data that isn't at hand yet | May fail until the model is built, then as above |

The venue is where a case runs. A **design script** is one of the files in [checks/](checks/). A **component test** calls one model of the game's code. A **headless mission** flies the whole simulation without graphics. The test design keeps the running register and decides which rung blocks a merge ([testing and build](../tech/07-testing-and-build.md)). It reads identifiers, tolerances and wording straight from the tables in the documents, and whoever writes the test for a case adds the number that decides.

The list also says what each row is compared with, in its column `against`. Only the second kind compares the model with a measurement.

| Compared with | Meaning |
|---|---|
| exact | An exact solution, a law of conservation, or our own equations solved another way or more finely. It tests the arithmetic. |
| measured | Measured on a real machine, place or person |
| rating | Published for a machine that exists, by its maker, its operator or a handbook: a rating, a capacity, a mass, a size or a design value. It doesn't say how it was measured, or on which one. |
| model | Worked out or estimated by somebody else: another program, a standard, a reference table, a textbook. Or by us, from something measured or from another of our models |
| plan | A plan, a design or a study of something that hasn't been built or flown, or of a flight before it was flown |
| limit | A limit that we set for our own machines, crews or program |

A row of a mission page names its flight in the column `flight`, by the title in the paragraph "What we put in" of that page. A row that belongs to no single flight leaves it empty. In the column `tolerance`, "in expected" means that the expected value is itself a limit or holds the tolerance in its words, and "exact" that no difference is allowed. "none" marks a row that nobody judges.

**What the list still lacks.** Of the 320 rows that have a result and are compared with a measurement or a rating, 31 have no expected value in a column of its own, 28 of them in document 02, whose tables print only the error. 14 have no source in their row. Some quantities make sense only after the row above them ("the same in July"). The page of [Record 11](../design/record/11-against-the-real-world.md) needs all three, and leaves such a row out until its document is mended.

## 2. How many cases, and when

The milestones are those of the production plan. A row can hold several comparisons, so the scripts report larger numbers than these.

<!-- counts by milestone: written by checks/build_validation_cases.py -->
| Milestone | Pass | Provisional | Miss | Fit | Mixed | Target | All rows |
|---|---|---|---|---|---|---|---|
| Probe | 7 | 0 | 0 | 0 | 0 | 8 | 15 |
| Stand | 64 | 0 | 4 | 8 | 14 | 22 | 112 |
| Seat | 79 | 0 | 18 | 14 | 1 | 6 | 118 |
| Handover | 2 | 0 | 0 | 0 | 0 | 1 | 3 |
| Orbit | 74 | 0 | 11 | 22 | 2 | 27 | 136 |
| Release 1 | 80 | 2 | 24 | 42 | 3 | 22 | 173 |
| Later | 113 | 1 | 52 | 34 | 2 | 41 | 243 |
| **All** | 419 | 3 | 109 | 120 | 22 | 127 | 800 |
<!-- end -->

<!-- counts by document: written by checks/build_validation_cases.py -->
| Document | Pass | Provisional | Miss | Fit | Mixed | Target | All rows |
|---|---|---|---|---|---|---|---|
| [01-orbital-mechanics](01-orbital-mechanics.md) | 39 | 0 | 1 | 4 | 3 | 12 | 59 |
| [02-propulsion](02-propulsion.md) | 37 | 0 | 1 | 9 | 14 | 5 | 66 |
| [03-structures-and-mass](03-structures-and-mass.md) | 28 | 0 | 11 | 14 | 0 | 8 | 61 |
| [04-aerodynamics-atmospheres-entry](04-aerodynamics-atmospheres-entry.md) | 31 | 3 | 12 | 8 | 0 | 12 | 66 |
| [05-attitude-guidance-navigation-communication](05-attitude-guidance-navigation-communication.md) | 32 | 0 | 5 | 9 | 0 | 14 | 60 |
| [06-thermal-and-power](06-thermal-and-power.md) | 19 | 0 | 13 | 6 | 0 | 6 | 44 |
| [07-life-support-and-crew](07-life-support-and-crew.md) | 14 | 0 | 2 | 0 | 1 | 8 | 25 |
| [08-space-weather-and-radiation](08-space-weather-and-radiation.md) | 23 | 0 | 15 | 8 | 1 | 1 | 48 |
| [09-surface-contact-and-landing](09-surface-contact-and-landing.md) | 20 | 0 | 6 | 9 | 0 | 9 | 44 |
| [10-failures-and-reliability](10-failures-and-reliability.md) | 21 | 0 | 4 | 7 | 0 | 12 | 44 |
| [11-off-world-industry](11-off-world-industry.md) | 17 | 0 | 7 | 6 | 0 | 4 | 34 |
| [12-advanced-propulsion-and-deep-space](12-advanced-propulsion-and-deep-space.md) | 17 | 0 | 6 | 2 | 0 | 3 | 28 |
| [14-world-knowledge](14-world-knowledge.md) | 14 | 0 | 2 | 7 | 0 | 5 | 28 |
| [15-prediction-and-explanation](15-prediction-and-explanation.md) | 30 | 0 | 4 | 2 | 2 | 0 | 38 |
| [missions/apollo-11](missions/apollo-11.md) | 24 | 0 | 6 | 9 | 0 | 0 | 39 |
| [missions/booster-recovery](missions/booster-recovery.md) | 22 | 0 | 6 | 7 | 0 | 2 | 37 |
| [missions/escape-probe](missions/escape-probe.md) | 3 | 0 | 1 | 11 | 0 | 4 | 19 |
| [missions/first-static-firing](missions/first-static-firing.md) | 8 | 0 | 1 | 1 | 0 | 21 | 31 |
| [missions/suborbital-mercury-redstone-3](missions/suborbital-mercury-redstone-3.md) | 20 | 0 | 6 | 1 | 1 | 1 | 29 |
| **All** | 419 | 3 | 109 | 120 | 22 | 127 | 800 |
<!-- end -->

**To change a case,** edit the table in the document that owns it, run `python docs/simulation/checks/build_validation_cases.py`, and commit both. The script reports cases without a milestone, identifiers used twice and rows it can't read. Changing a tolerance also needs a written reason in the document.

## 3. What each milestone has to show

These are the few results that decide whether a milestone's physics can be trusted. The list holds the rest.

| Milestone | The flight or test that must come out right | Cases |
|---|---|---|
| Probe | A craft coasts for years at every warp factor and arrives at the same place | ORB-V1, ORB-V3, ESC-T3 |
| Stand | One engine fires for 30 s: thrust, pressure, light, sound and steam match the worked firing, and nothing changes with the frame rate or at 10×. A firing outside its limits fails for the stated cause. | FIR-V7 to FIR-V15, PRP-V3, PRP-V6, PRP-V15, FLR-V1 |
| | The prediction holds what it promises: 99% of healthy firings stay inside the drawn band | PRE-V9, PRE-V19 |
| Seat | Mercury-Redstone 3 from ignition to splashdown, 5 May 1961 | SUB-V2, SUB-V3, SRF-V19 |
| | Mercury-Redstone 4 with the same settings | SUB-V5 |
| Handover | A delegated flight and the same flight watched in Live end identically | MBR-V11 |
| Orbit and return | Saturn V climbs to orbit. The Space Station's orbit decays at the measured rate. A capsule returns from orbit within its limits. | APO-V1, ORB-V29, AER-V32, AER-V20 |
| Release 1 | Pioneer 10 and Voyager 1 pass Jupiter and leave the Sun, and Voyager 1's record of both crossings is reproduced | ESC-T1 to ESC-T4, ORB-V30, SWX-V22 |
| Later | Apollo 11 from launch to splashdown in one piece; two Falcon 9 boosters land; the Mars, Titan and Jupiter entries; the station's heat, power and air | APO-V4 to APO-V8, MBR-V10, AER-V22 to AER-V25, THP-V20 to THP-V22 |

Three groups of tests run at every milestone, whatever it contains.

1. **Warp.** The same mission at each allowed warp factor ends inside the tolerances of [foundations 4.3](00-foundations.md#43-warp-tolerances), with the same failures in the same order. A delegated flight, a table flight and a watched flight give the same campaign.
2. **Repeatability.** The same seed and inputs give the same result to the last bit, on one machine and across those the game supports.
3. **Truth stays hidden.** Replacing the true world by nonsense changes no plan, band or rehearsal (WLD-T2). No alert appears before an instrument shows a cause (PRE-V12). Looking at an object changes nothing about it.

## 4. The real flights

| Page | What is flown | What it tests |
|---|---|---|
| [First static firing at night](missions/first-static-firing.md) | A 93 kN alcohol engine of about 1950 on a stand, 30 s | Start, burn, shutdown, plume, light, sound, steam, failures. No single real firing is published in enough detail, so its parts are checked against the V-2, the Viking and the Redstone. |
| [Mercury-Redstone 3](missions/suborbital-mercury-redstone-3.md) | Launch to splashdown, then Mercury-Redstone 4, Mercury-Redstone 2 and a V-2 with the same code | Ascent, coast, entry load, parachutes, dispersion of the landing point |
| [Escape probe](missions/escape-probe.md) | Pioneer 10 and Voyager 1 past Jupiter and out, and New Horizons as far as Pluto | Gravity assist, power and radio over decades, launch windows from 1955 to 1980 |
| [Apollo 11](missions/apollo-11.md) | Climb, coast to the Moon, landing, ascent and return | Staging, guidance, lunar gravity, entry from the Moon |
| [Booster recovery](missions/booster-recovery.md) | Three Falcon 9 launches with booster landings | Engine relight, supersonic flight engines first, landing guidance, and the cost of a delegated flight |

The game has a page that shows these comparisons to the player. For each real flight it takes a title, a date and a few sentences from the end of the page's introduction, in this form: `**What we put in.** *Title, date.* What went in, and what was set.` A new page needs one such paragraph for each real flight. The first static firing isn't one, so it has none. Which rows belong to which flight, and what each row is compared with, stands in two lists at the head of [the script](checks/build_validation_cases.py). It reports a row or a flight that they leave out.

## 5. Misses that a player could notice

Most misses are small or concern a comparison that the game never shows. These are the ones that change what a player sees or decides. Each document explains its own.

| Miss | What a player would notice | What would fix it | Needed by |
|---|---|---|---|
| The published figures of the Redstone engine contradict each other. The model lies 3% above four flights and 5% below the table (PRP-V3, PRP-V31). | An expert compares the stand's reading with a book | Judge the engine against the flights, which were measured | Stand |
| No measured light level of an engine firing at night was found | The night scene could be three times too bright or too dim | A photometer reading, or photographs with known exposure. Until then one dial scales all light. | Stand |
| A rocket drawn as a plain cone and cylinder has 23% too little drag at Mach 0.6, 12% too little at Mach 1.1 and 11 to 18% too much at Mach 3 to 5 (AER-V43) | Small rockets climb a little too well | Drag of fins, fairings and engine housings from measured shapes | Seat |
| The Redstone climbs as if 5% of its thrust were lost, and only part of the loss is explained (SUB-V3) | A few kilometers of altitude | The flight evaluation reports of more Redstone flights | Seat |
| Calculated dry mass is off by 22% on typical stages and by up to 48% (STR-V9, STR-V15) | A design's paper mass differs from a real vehicle of the same size | More stages with published mass breakdowns | Orbit and return |
| Total heat of a return from the Moon is 24% low (AER-V21) | Heat shields can be thinner than the real ones | The heating of the lee side and the shape of Apollo's real flight path | Later |
| Crowded low orbits produce too few fragments from a satellite breakup, by a factor of 4 (FLR-V12) | Debris grows too slowly | NASA's full breakup model for light satellites | Later |
| All fusion drives compare with paper studies only (ADV-V3 to ADV-V6) | Nothing real to compare with. The build menu says so. | Nothing before such a drive exists | Later |

## 6. Data and tables still to be made or fetched

Some models read tables that a computer has to make once, or data that has to be fetched and packaged. A model without its table can't pass its cases, so each of these jobs belongs to a milestone too. None of them needs a decision, except the two marked with a license question.

The tables that the Stand needs are made. Combustion tables for seven pairs of propellants and for peroxide, and property curves of nine liquids, are in [oracles/stand](../../oracles/stand/README.md) with the scripts that make them. PRP-V32 to V34 check them, except four columns without a second source, which the folder names.

Most tables of the Seat are made too, and are in [oracles/seat](../../oracles/seat/README.md): winds and monthly temperatures at the launch sites, the ground on clear days, water landings of capsules, the drag of noses through the speed of sound, sonic booms, and noise in a cabin.

| First needed by | Table or data | Made from | Used in |
|---|---|---|---|
| Probe | Positions of the Sun, planets and Moon, refitted to one compact format | JPL DE440 | [01](01-orbital-mechanics.md), ORB-M1 |
| Seat | Drag of finned bodies through the speed of sound, as a check of the fins | NACA Report 1160, on the RM-10 research body | [04](04-aerodynamics-atmospheres-entry.md), AER-M8, AER-V52 |
| | Landing load of a real suborbital flight, as a check | The Mercury-Redstone 3 record | [09](09-surface-contact-and-landing.md), SRF-V19 |
| | Elevation of the Earth at 30 m, and 1 m surveys at launch and landing sites | Published elevation data | [09](09-surface-contact-and-landing.md), SRF-M1 |
| | Signatures of 60 faults on 30 sensors for each kind of component, the engine first | Our own models, run with and without each fault | [10](10-failures-and-reliability.md), FLR-M13 |
| Orbit and return | Measured solar and magnetic activity, for replays of real flights | The CelesTrak space weather file | [08](08-space-weather-and-radiation.md), SWX-M1 |
| | Height decay of the Space Station near a solar minimum and maximum | Published orbit elements | [04](04-aerodynamics-atmospheres-entry.md), AER-V32 |
| | Property curves of nitrogen tetroxide and the hydrazines | Published handbooks and the RocketProps package, sources 63 and 64 of document 02 | [02](02-propulsion.md), PRP-M17 |
| | Restart and tank tests with hydrogen | Two NASA reports found but not opened | [02](02-propulsion.md), PRP-V16, PRP-V18 |
| Release 1 | Moons of Jupiter and Saturn, longer than the published span | JPL satellite ephemerides, continued by our own integration | [01](01-orbital-mechanics.md), ORB-M1 |
| | Gravity fields of the Moon, Mars, Jupiter, Saturn and Mercury | Published coefficient files | [01](01-orbital-mechanics.md), ORB-M2 |
| | Dose in the radiation belts behind each thickness of wall | NASA's AP8, AE8 and SHIELDOSE-2 (license question SWX-Q4) | [08](08-space-weather-and-radiation.md), SWX-M8 |
| | Magnetic shielding of the Earth on a 5° grid | Our own tracing of particle paths | [08](08-space-weather-and-radiation.md), SWX-V8 |
| | Cosmic-ray dose behind thick walls and outside the heliopause | A radiation transport program | [08](08-space-weather-and-radiation.md), SWX-M12, SWX-M14 |
| | Debris and meteoroid flux by altitude and year | NASA's ORDEM model | [10](10-failures-and-reliability.md), FLR-M10 |
| | Believed atmospheres of Mars, Venus, Titan and the giant planets | 20,000 synthetic atmospheres for each explanation | [14](14-world-knowledge.md), WLD-M4 |
| Later | Mars climate by season, latitude and dust | Mars Climate Database or Mars-GRAM (license question AER-Q12) | [04](04-aerodynamics-atmospheres-entry.md), AER-M3 |
| | Orbits around libration points for 12 pairs of bodies; orbits of asteroids and comets | Our own integration; JPL small-body elements | [01](01-orbital-mechanics.md), ORB-M11, ORB-M1 |
| | Combustion table of rubber with oxygen, for hybrid motors | NASA's CEA program, once the rubber's composition is chosen | [02](02-propulsion.md), PRP-M1, PRP-M15 |
| | Burning surface of star, finned and slotted solid motors | A distance map of each cross-section | [02](02-propulsion.md), PRP-M14 |
| | Real missions flown before each later start date | Compiled by hand from mission records | [14](14-world-knowledge.md), WLD-M10 |

## 7. What no case covers

- **Feel.** No case says whether a flight is tense or a launch looks right. The executive producer and the players judge that at each milestone.
- **People.** Published data on crews under stress are thin. Fatigue, team cohesion and error rates are Tuned, and the cases only show that the equations do what they say.
- **Colonies and starships.** Nothing like them has been built. The cases check bookkeeping and compare with studies.
- **Combined failures.** Real accidents are used as fixtures for one chain of causes at a time (FLR-V17 to FLR-V24). A chain that never happened in reality can't be checked, only read by a person.

## 8. Cases without a table row of their own

These cases are described in prose in their documents. Their rows stand here so that every identifier can be found in a table.

| Case | Quantity | Expected | Tolerance | Source | Venue | Status | Document |
|---|---|---|---|---|---|---|---|
| CRW-V12 | Apollo 11 cabin pressure, suit stores used and time outside | Mission report | 10% | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| CRW-V13 | Space Station consumables per person and day over a year | Station records | 5% | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| CRW-V14 | Skylab oxygen, water and body-mass changes | Skylab medical results | 10% | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| CRW-V15 | Performance after 17 to 19 hours awake | That at 0.05% blood alcohol; the model gives 77% | 10% | [07](07-life-support-and-crew.md) | Component test | Target | 07 |
| CRW-V16 | Headaches reported on the Space Station against cabin carbon dioxide | Published dose response | Factor 1.5 | [07](07-life-support-and-crew.md) | Component test | Target | 07 |
| CRW-V17 | Twins Study, changes over 340 days | Published study | 20% | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| CRW-V18 | Apollo 13 cabin cooling | Cabin temperature history, to be found | 3 K | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| CRW-V19 | Soyuz 11, 1971: cabin pressure after the valve opened | Investigation record, to be found | 10% in time | [07](07-life-support-and-crew.md) | Headless mission | Target | 07 |
| FLR-V25 | Shutdowns of the Space Shuttle's main engine over its flight and ground-test record | One in 405 engine flights; the class table gives 0.29 | Factor 2 | [10](10-failures-and-reliability.md) | Component test | Target | 10 |
| FLR-V26 | Debris flux at five altitudes | NASA's ORDEM model | Factor 2 | [10](10-failures-and-reliability.md) | Component test | Target | 10 |
| FLR-V27 | Craters on Station covers brought back to Earth | Published counts | Factor 2 | [10](10-failures-and-reliability.md) | Component test | Target | 10 |
| FLR-V28 | Station parts replaced in orbit | Published counts | Factor 2 | [10](10-failures-and-reliability.md) | Component test | Target | 10 |
| MBR-V8 | Touchdown speed for four times the ignition error over once the error | 2; computed 1.98 | 10% | Square-root law | Design script | Fit | missions/booster-recovery.md |
| MBR-V9 | Expendable payload to a 200 km orbit, t | 22.8; computed 24.3 | 5% | Published by the maker | Design script | Miss | missions/booster-recovery.md |
| SUB-V1 | Redstone A-7 engine at sea level and in vacuum, specific impulse, s | Published table and four flights | 5% | [02](02-propulsion.md), PRP-V31 | Component test | Target | missions/suborbital-mercury-redstone-3.md |

These identifiers mark a calculation that a script prints without a published value beside it, or a whole table whose rows share one identifier. They aren't counted again above.

| Case | What it is | Where |
|---|---|---|
| AER-V14 | Electron density at the nose in a radio blackout, 2.3 × 10¹⁹ per m³ for the RAM C-II flight. The one measured value we know is unconfirmed. | [04](04-aerodynamics-atmospheres-entry.md) |
| ESC-V4 | How far errors in the planets' positions move the escape orbits | [Escape probe](missions/escape-probe.md) |
| ESC-V6 | Payload that each period launcher sends past Jupiter | [Escape probe](missions/escape-probe.md) |
| MBR-V4 | All rows of the recovery table for SAOCOM 1A | [Booster recovery](missions/booster-recovery.md#recovery) |
| MBR-V5 | All rows of the recovery table for CRS-12 | [Booster recovery](missions/booster-recovery.md#recovery) |
| PRE-V6 | Width of prediction bands by clock and by event | [15](15-prediction-and-explanation.md) |
| PRP-V23 | Exit pressure that follows from an engine's published thrust | [02](02-propulsion.md) |
| SUB-V4 | Seven different boosters fitted to the same height and range | [Mercury-Redstone 3](missions/suborbital-mercury-redstone-3.md) |
