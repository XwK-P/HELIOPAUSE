# 3. The log

Everything the Record explains is read from one log of events. The simulation team designed it ([document 15](../../simulation/15-prediction-and-explanation.md), PRE-M10) and the technical design stores it ([document 04, section 7](../../tech/04-saves-and-determinism.md)). This document fixes what a program has to agree on before the first event is written: the names, the fields, which event may cause which, what starts and ends a state, and the names of the failures.

**These names are final once the first version is built.** A type, a word, a quantity, a failure or a condition keeps its id for as long as the game exists, because a campaign can run for years of play and centuries of game time. New ones are added at the end. The words a player reads can change at any time, since they live in the text pack.

## 3.1 What is stored and what is worked out

A **state** is saved, is part of the World's hash and comes back with a rewind. A **view** is worked out from states whenever it is shown and is never saved as truth.

| State | One row for | Holds | Whose |
|---|---|---|---|
| `event` and `event_cause` | each event, and each link to a cause | 3.2 to 3.5 | the simulation |
| `test` | each test or flight | 1.3 | this folder |
| `call` | each Commit Gate passed that offers a Call | 2.6 | this folder |
| `inquiry` | each Inquiry | 5.6 | this folder |
| Belief | each block, unit and quantity | PRE-M1 to PRE-M3 | the simulation |
| What a unit has used up, its sensors, its block and its quality level | each unit | document 10, FLR-M1 and M6. BEN 1.4 | the simulation, Articles |
| Flaws of a block, flaws that were fixed, and how many all-new designs reached ten good flights | each block, and the agency once | document 10, FLR-M5 and M13 | the simulation |
| Certifications and waivers | each | the document on Procedures | Procedures |

| View | Worked out from |
|---|---|
| The Why trace, its gaps and its wording | `event`, `event_cause`, the public tables of [document 4](04-the-why-trace.md) |
| The three times and the statements about causes | runs from the recording of a failed test (4.7, 4.8). Kept beside the recording so that they needn't be flown again, and worked out anew if they are missing |
| The outcome of a Call before its test has ended | the readings |
| Heritage, tested limits, the nearest tested block | `test`, `event`, the values of the blocks |
| The biography of a unit | `test`, `event` |
| Envelopes and bands as they are drawn | belief and `test` |
| The Chronicle and every page | all of the above |

**Four states belong to the Record,** and two of them are the log. A struck or confirmed candidate, a sensor fitted later and the closing of an Inquiry are events and need no store of their own.

## 3.2 The fields of an event

An event is 56 bytes (PRE-M10). Its fields add up to 52, and the last four are given a use here.

| Field | Holds |
|---|---|
| `time` | When it happened. For an observation, when the instrument or person saw it, delays included |
| `id` | Order in the log |
| `object` | The unit, vehicle, Site, person or block it happened to |
| `component` | The part of it, or the sensor, by the names in the family file: `pumps`, `oxygen_inlet` 1 |
| `type` | 3.4 |
| `quantity` | What `value` measures, and through it the unit. For a failure, 10,000 and the number of the mechanism (3.8) |
| `value`, `limit`, `expected` | By type, in 3.4. SI units. Empty is the number that is no number, never 0 |
| `first link`, `number of links` | Its causes (3.5) |
| `severity` | 3.3 |
| `regime` | Never shown |
| `flags` | Bit 0 known when made, 1 automatic, 2 crewed, 3 on the ground, 4 and 5 the kind of limit, 6 this row ends a state, 7 this row stands for several |
| **`words`** (8 bits, new) | Which of the sentences of its type holds. In the tables below each has a number and a name |
| **`detail`** (24 bits, new) | A name from the campaign's list of names: a step or a gate of a Procedure, a value of a plan, a job, an action, a phase, a phenomenon, a cause of illness |

**The list of names** is part of the log. A name is entered the first time an event uses it, and never changed or removed: its number, its kind and its id, such as `step`, `base.static-fire`, version, line. So a sentence can still name the step of a Procedure that has long been rewritten. If there are more than 16 million, the field has to grow, and we expect less than a thousandth of that.

**The kind of limit** (flags 4 and 5) decides what may be printed:

| Bits | Kind | Example | May the limit be printed? |
|---|---|---|---|
| 0 | Known to the agency: a line of the Margin Sheet, a rating, a law of nature | Throat wall 1,100 K | Always |
| 1 | A gate or a rule of a Procedure | 1.2 times the rated chamber pressure | Always |
| 2 | This unit's own | The speed at which these pumps burst | Only from an observation of the kind "the part itself" |
| 3 | No limit | | |

**An event never tells the player anything by itself.** What a player or a script can read is the event's *observation*, a later event of type 45 (PRE-M10). Its `value` and `time` are what the instrument read, with its error and its delay. Every sentence is filled from the observation. The true event gives only the words, the part, a limit that may be printed and the prediction. An event that was known when it was made is its own observation.

If several observed the same event, the sentence uses the first by id, and the others are listed under it. The kinds of observation are the words of type 45:

| Word | Kind (letter of PRE-M10) | Time that is printed | Numbers that are printed |
|---|---|---|---|
| 1 `reading` | S | the reading's | the reading's |
| 2 `seen` | O | when it was seen | none, unless a camera or a tracking station measured it |
| 3 `crew` | C | when it was said | none |
| 4 `ground-record` | G | the date | the record's |
| 5 `part-itself` | P | "found at the inspection" and its date | what the inspection measured, the unit's own limit included |
| 6 `replica` | R | "shown by a test" and its date | the test's, as those of the replica. It is another unit with a limit of its own, so its number never stands for the unit that failed |
| 7 `report` | the arrival of any of these at the Console | the arrival | none of its own |

## 3.3 Severity

Nothing used this field so far. It decides where a trace starts and whether an Inquiry opens.

| Severity | Meaning | At the Stand |
|---|---|---|
| 0 | For the record | An order, a phase, a job done |
| 1 | A limit passed, nothing broken | Chugging, a hot wall, a dry tank |
| 2 | A part failed or works worse, and its unit can be used or repaired | A stuck vent |
| 3 | One unit lost | Burst pumps, a crushed tank |
| 4 | Several units, the vehicle or part of a Site lost | An explosion |
| 5 | A person ill or hurt | |
| 6 | A person died | |

The severity is what this event did by itself. An engine lost to its pumps has 3 at the burst and 4 at the explosion that follows.

## 3.4 The types

The numbers and the evidence are PRE-M10's. The ids, the words and what each field holds are fixed here. "Limit" and "predicted" without more mean `limit` as it stands and `expected` as the center of the prediction at that moment. A dash is an empty field.

| No. | Id | Said of | `quantity` (unit) | `value`; `limit`; `expected` | `words` | `detail` |
|---|---|---|---|---|---|---|
| 1 | `engine-started` | engine | `start-delay` (s), or `chamber-pressure` (Pa) for 3 | delay after the order, or the highest pressure; limit; planned | 1 lit, 2 did-not-light, 3 spiked | – |
| 2 | `engine-stopped` | engine | `run-time` (s) | time it ran; –; planned | 1 ordered, 2 by-itself | – |
| 3 | `engine-limit` | part of an engine | a line or limit of the engine | at the crossing, and in the row that ends it the worst value; limit; predicted | 1 passed, 2 back-within | – |
| 4 | `engine-part-failed` | part of an engine | mechanism | use over life or load over strength, by the mechanism's cause; the unit's own; – | 1 failed, 2 works-worse | – |
| 5 | `instability` | chamber | `ringing-frequency` (Hz) | frequency; –; – | 1 began, 2 ended | – |
| 6 | `tank-pressure` | gas space of a tank | `gas-pressure` (Pa) | as 3; limit; planned | 1 above, 2 below, 3 back-within | – |
| 7 | `valve-failed` | valve or regulator | mechanism | where it stands, 0 shut to 1 open; –; where it was ordered | 1 stuck, 2 leaks, 3 slow, 4 works-again | the order |
| 8 | `ran-out` | tank, line or bottle | `time-before-plan` (s) | seconds before the planned end, negative after it; –; – | 1 dry, 2 line-empty, 3 flows-again | what ran out |
| 9 | `leak-or-fire` | part | `lost-mass` (kg) | mass lost; –; – | 1 leaks, 2 burns, 3 exploded, 4 ended | what leaks or burns |
| 10 | `load-over-strength` | part of a structure, skin or wall | a line or load, over its design load | load; the unit's own strength; predicted | 1 broke, 2 buckled, 3 gave-way | – |
| 11 | `crack-critical` | part | `crack-length` (m) | length; critical length; – | 1 passed | – |
| 12 | `separation` | joint or mechanism | `move-delay` (s) | delay after the order; –; planned | 1 separated, 2 opened, 3 did-not-move, 4 partly | the order |
| 13 | `breakup` | vehicle | `load-over-limit` | load; the unit's own; predicted | 1 broke-up | the part where it began |
| 14 | `air-load` | vehicle | `air-load` (Pa rad) | as 3; limit; predicted | 1 passed, 2 back-within | – |
| 15 | `heat-shield` | part of the shield | `bond-temperature` (K) | as 3; limit; predicted | 1 passed, 2 back-within, 3 burned-through | – |
| 16 | `parachute` | parachute | `opening-speed` (m/s) | speed; limit; planned | 1 opened, 2 tore, 3 did-not-open, 4 let-go | – |
| 17 | `control` | vehicle | `attitude-error` (rad) | as 3; limit; – | 1 lost, 2 regained | – |
| 18 | `actuator-failed` | actuator, wheel or thruster | mechanism | as 4 | 1 failed, 2 works-worse, 3 works-again | – |
| 19 | `sensor-failed` | sensor | what it reads | its reading; –; that of its neighbors | 1 stuck, 2 drifts, 3 silent, 4 reversed, 5 works-again | – |
| 20 | `computer-stopped` | computer or Procedure | the value out of range | value; end of the range; – | 1 stopped, 2 late, 3 runs-again | the step |
| 21 | `position-fix` | navigation | `position-error` (m) | distance from the fix; limit; expected error | 1 disagrees, 2 agrees-again | – |
| 22 | `power-bus` | bus | `bus-current` (A) | current; limit; – | 1 lost, 2 regained | – |
| 23 | `power-low` | source or battery | `power` (W) or `charge` (J) | value; reserve; predicted | 1 low, 2 back-within | – |
| 24 | `temperature-limit` | part outside an engine | `temperature` (K) | as 3; limit; predicted | 1 above, 2 below, 3 back-within | – |
| 25 | `cooling-lost` | loop | `coolant-flow` (kg/s) | flow; –; planned | 1 lost, 2 regained | – |
| 26 | `cabin-pressure` | cabin or suit | `cabin-pressure` (Pa) | as 3; limit; planned | 1 fell, 2 back-within | – |
| 27 | `cabin-air` | cabin or suit | a gas (Pa) or `humidity` | as 3; limit; planned | 1 passed, 2 back-within | – |
| 28 | `part-failed` | any other part | mechanism | as 4 | 1 failed, 2 works-worse, 3 works-again | – |
| 29 | `crew-limit` | person | `dose`, `workload` and others of document 07 | as 3; limit; predicted | 1 passed, 2 back-within | – |
| 30 | `health` | person | mechanism, `dose`, or empty if unknown | – | 1 fell-ill, 2 was-injured, 3 died, 4 recovered | the cause |
| 31 | `slip` | person | the control or the value | what was entered; –; what was meant | 1 skipped, 2 wrong-switch, 3 wrong-value | the step |
| 32 | `command` | the control that was moved | the control's own | new value; –; value before | 1 by-hand, 2 by-procedure, 3 by-rule | the step, or the Console and person |
| 33 | `gate` | the test or flight | the quantity that is past its limit or closest to it | value; limit; predicted | 1 go, 2 no-go, 3 go-past-limit, 4 time-ran-out | the gate |
| 34 | `abort` | vehicle | – | – | 1 by-hand, 2 by-rule | the action |
| 35 | `phase` | vehicle or test | `time-after-plan` (s) | seconds after the planned time, negative before it; –; – | 1 began, 2 regime, 3 test-ended | the phase |
| 36 | `weather` | Site or vehicle | wind, temperature, cloud | value; –; forecast | 1 differs, 2 as-forecast | – |
| 37 | `lightning` | vehicle or Site | `height` (m) | height; –; – | 1 struck | – |
| 38 | `particle-hit` | part | `particle-width` (m) | width; –; – | 1 struck | what it was |
| 39 | `space-weather` | vehicle or Site | dose rate, field, density | new value; –; value before | 1 began, 2 ended, 3 crossed | the storm or boundary |
| 40 | `contact` | part that touched | `contact-speed` (m/s) | speed; limit; planned | 1 touched-down, 2 struck, 3 docked, 4 parted, 5 left-the-ground | the body or vehicle |
| 41 | `signal` | vehicle | `link-margin` (dB) | margin; 0; planned | 1 lost, 2 regained | the station |
| 42 | `band-left` | channel | the channel's own | reading; edge of the band; center | 1 left, 2 back-inside, 3 overdue | the phase, for 3 |
| 43 | `ground-work` | unit, part or Site | what was measured, or empty | finding; limit for passing; expected | 1 built, 2 inspected, 3 tested, 4 repaired, 5 moved, 6 loaded, 7 sensor-fitted, 8 sensor-removed, 9 calibrated, 10 scrapped, 11 replica-tested | the job, or the finding |
| 44 | `decision` | block, plan, Procedure or Inquiry | the value that was chosen | chosen; –; the reference value (4.8) | 1 design, 2 plan, 3 procedure, 4 waiver, 5 inquiry-closed, 6 reading-refused, 7 block-frozen | the value's name |
| 45 | `observation` | the sensor, person or job | that of the event observed | what was read; limit, if this kind may give it; reading of the neighbors | those of 3.2 | the Console or Site |

- **At a crossing, the value equals the limit.** That is the wrong number to print, because "reached 1,100 K, past its limit of 1,100 K" says nothing. The row that ends the state holds the worst value, and the sentence uses the worst value read before the next event of the chain.
- **Each limit of a gate that is past gets a row of its own,** so an override of two limits is two rows with one time.
- **`decision` is logged only for a value that differs from its reference.** A plan with every default leaves none. The first two Commits of BEN 5.4 and the Commit that builds a unit write these rows.
- **`block-frozen`** is one row for each part of a new block whose values are new, written with the Commit that makes the block. That is the moment at which a design takes its flaws (FLR-M5), so a flaw of the design has this row as its parent.
- **`built`** is the parent of whatever is peculiar to one unit: a flaw from the workshop (FLR-M6), or a limit or life below the average.
- **`reading-refused`** is a reading so far off that the agency didn't take it in (PRE-M3). The test's page shows it.

## 3.5 Links, and which event may cause which

A link has a parent, a child, a kind, flags and a share (PRE-M10). The kinds are `caused` 1, `enabled` 2, `contributed` 3, `commanded` 4 and `observed` 5. Bit 0 of a link's flags says that the parent stands for several merged ones, "earlier use". The parent is then the latest of them.

The groups of parents:

| Group | Types |
|---|---|
| P | 1 to 9, engines, tanks and what leaks |
| S | 10 to 16, structure, separation and entry |
| C | 17 to 21, control, computers, sensors and navigation |
| W | 22 to 25, power and heat |
| L | 26 to 31, cabin, other parts and people |
| E | 36 to 39, weather and space |
| K | 40, contact |
| O | 32, 34, 35, 44: orders, phases and decisions |
| G | 43, ground work, the build of the unit included |

| Child | May be caused by |
|---|---|
| 1 to 8 | P, S, C, W, 28, 31, E, K, O, G |
| 9 | P, S, C, W, 27, 28, 31, E, K, O, G |
| 10 to 16 | P, S, C, W, 28, 31, E, K, O, G |
| 17 | P, S, C, W, 28 to 31, E, K, O, G |
| 18 to 21 | P, S, C, W, 28, 31, E, K, O, G |
| 22 to 25 | P, S, C, W, 28, 31, E, K, O, G |
| 26 to 28 | P, S, C, W, 26 to 28, 31, E, K, O, G |
| 29 to 31 | P, S, C, W, L, E, K, O, G |
| 32 | 31, 32, 33, 34, 35, 41, 42, 44, 45 |
| 33 | 33, 35, 42, 44, 45 |
| 34 | 32, 33, 42, 45 |
| 35 | P, S, C, W, L, K, O, 33, 39, 41 |
| 36, 39 | none |
| 37 | O, because a launch can draw lightning |
| 38 | P, S, K: insulation that comes off and strikes a wing, or a stone thrown up by an engine at landing. Otherwise none |
| 40 | P, S, C, W, L, E, K, O |
| 41 | P, S, C, W, 28, 35, 39, K, O |
| 42 | every type but 42 and 45 |
| 43 | 33, 35, 43, 44, 45 |
| 44 | 42, 43, 44, 45 |
| 45 | `observed` links only, to every type but 45, and to 45 when it is the arrival of a report |

Four rules stand behind the table, and a build for testing refuses a link that breaks one:

1. **A reading causes only decisions.** Hardware never fails because of a `band-left` or an `observation`. An engine that was stopped by a wrong reading was stopped by a `command`, whose parent is that observation, whose parent is the failed sensor.
2. **A decision is never caused by something nobody saw.** A `command`, a `gate`, an `abort` or a `decision` links to the observation it acted on, never to the hidden event behind it. Otherwise the trace of a decision would show what no instrument did.
3. **A phase can cause something, a regime can't.** The load of the last seconds before cutoff belongs to that phase. A row `phase/regime` is the simulation's own affair, causes nothing and is caused by nothing.
4. **A parent has a smaller id than its child.**

**What a cause of zero events looks like.** Every unit has a `built` event, also the ones of the first day, so a unit's own weakness always has a parent. Types 36 and 39 are origins by nature. An order by hand is an origin unless a reading stood behind it.

## 3.6 What starts and what ends a state

The World keeps, for every quantity that an event can set, the id of the last event that set it (PRE-M10). A walk back therefore follows ids and never searches a trace. For that to work, everything that lasts has a row that starts it and a row that ends it.

| State | Starts with | Ends with |
|---|---|---|
| An engine runs | 1 lit or spiked | 2 |
| A limit is passed | 3 passed, 6, 14, 15, 17, 21 to 27, 29 | the same type with its last word but 15's, and at the latest when the part fails or the test ends |
| The chamber rings | 5 began | 5 ended, or 2, or 4 |
| A part doesn't work | 4, 7, 10, 11, 13, 16 tore or did-not-open, 18, 19, 20, 28 | "works again" of the same type, or 43 repaired or scrapped |
| Nothing flows | 8 dry or line-empty | 8 flows-again, or 43 loaded |
| Something leaks or burns | 9 leaks or burns | 9 ended |
| A control stands somewhere | 32 | the next 32 of that control |
| A phase | 35 began | the next 35 began, or 35 test-ended |
| A test | the 33 go of its first gate that starts something | 35 test-ended |
| Weather off the forecast, a storm | 36 differs, 39 began | 36 as-forecast, 39 ended |
| A vehicle on the ground or docked | 40 touched-down or docked | 40 left-the-ground or parted |
| No contact | 41 lost | 41 regained |
| A reading outside its band | 42 left or overdue | 42 back-inside |
| A person ill or hurt | 30 fell-ill or was-injured | 30 recovered or died |

- **The end row points to the start row** with a link of the kind `caused`, whatever else ended it.
- **A state counts as over when it has stayed over for 1 s** (first figure). A value that swings about its limit makes one state and not hundreds. The end row then carries flag 7, and its `expected` field holds how often the limit was crossed.
- **The end row is written when that second is up, with that time,** because ids follow time. The crossing itself was 1 s earlier, and the sentence says so. A state that ends because the part fails or the test ends is closed at once.
- **Nothing is logged while a state lasts,** but for the first observation by each instrument.

## 3.7 How many rows there are

PRE-M10 estimates 600 events for a suborbital flight and 20,000 for eight days to the Moon. A firing at the Stand is smaller. With the supplied article and plan we count 12 `phase` rows, 15 `command` rows, 1 start, 1 stop, 2 gates, 7 `ground-work` rows and an observation for each of the start and the stop by each of 2 sensors and the people at the stand: 44. A plan that breaks something adds about 20. At 56 bytes and 12 for each link, that is under 6 kB.

The technical design allows 20 kB for a notable flight and never drops the chain of a failure. What a routine flight may lose is in its section 7, and nothing in this folder needs more than that, with one addition: **the observations of a kept event are kept with it,** because every sentence is filled from them.

## 3.8 The names of the failures

Each row of [the failure table](../../simulation/10-failures-and-reliability.md#7-failure-mode-table) has an id that a program uses, a name for headings and lists, and a sentence. All three say what happened to the hardware and none names a culprit. The id and its F number are frozen. Names and sentences are text.

A mechanism is printed only when the evidence can tell it from others (4.4). Until then the sentence is "The {part} failed."

| No. | Id | Name | Sentence |
|---|---|---|---|
| F01 | `pump-bearing-worn` | Worn pump bearing | A bearing of the {part} wore out. |
| F02 | `turbine-blades` | Broken turbine blades | The turbine lost blades. |
| F03 | `pump-overspeed` | Pump overspeed | The pumps raced and burst. |
| F04 | `chug` | Chugging | The engine chugged. |
| F05 | `chamber-ringing` | Ringing chamber | The chamber rang until its wall burned through. |
| F06 | `wall-burn-through` | Burned-through wall | The chamber wall burned through at the throat. |
| F07 | `hard-start` | Hard start | The chamber burst on starting. |
| F08 | `no-ignition` | No ignition | The engine did not light. |
| F09 | `nozzle-side-load` | Shaken nozzle | The nozzle was shaken apart by a jet that had left its wall. |
| F10 | `motor-joint-leak` | Leak at a motor joint | The {part} leaked hot gas at a joint. |
| F11 | `motor-case-burst` | Burst motor case | The {part} burst its case. |
| F12 | `tank-overpressure` | Tank overpressure | The {part} was filled with gas past its limit. |
| F13 | `gas-bottle-burst` | Burst gas bottle | A gas bottle of the {part} burst. |
| F14 | `valve-fault` | Stuck or leaking valve | A valve of the {part} stuck or leaked. |
| F15 | `thruster-stuck-on` | Thruster stuck on | The {part} would not stop firing. |
| F16 | `catalyst-decayed` | Spent catalyst | The {part} lost its catalyst. |
| F17 | `ion-grids-worn` | Worn ion grids | The {part} wore through its grids. |
| F18 | `reactor-overheated` | Overheated reactor | The {part} overheated its fuel. |
| F19 | `tank-burst` | Burst tank | The {part} burst. |
| F20 | `shell-buckled` | Buckled shell | The {part} buckled. |
| F21 | `fitting-broken` | Broken strut or fitting | The {part} broke at a fitting. |
| F22 | `tank-crack` | Fatigue crack | The {part} cracked from repeated use. |
| F23 | `pogo` | Pogo | The {part} pulsed along its length. |
| F24 | `stages-stuck` | Stages failed to part | The {part} did not part cleanly. |
| F25 | `panel-torn-off` | Panel torn off | The {part} lost a panel. |
| F26 | `shaken-loose` | Shaken loose | The {part} was shaken loose. |
| F27 | `heat-shield-breached` | Breached heat shield | The {part} let heat through. |
| F28 | `debris-strike` | Debris strike | The {part} was struck by debris. |
| F29 | `loss-of-control-in-air` | Loss of control in the air | The {part} turned across the wind. |
| F30 | `parachute-failed` | Failed parachute | The {part} tore or did not open. |
| F31 | `lightning-strike` | Lightning strike | The {part} was struck by lightning. |
| F32 | `gimbal-jammed` | Jammed gimbal | The {part} jammed. |
| F33 | `wheel-seized` | Seized wheel | The {part} seized. |
| F34 | `star-tracker-blinded` | Blinded star tracker | The {part} lost sight of the stars. |
| F35 | `sensor-fault` | Faulty sensor | The {part} gave a false reading. |
| F36 | `number-out-of-range` | Number out of range | The {part} met a number it could not hold. |
| F37 | `unit-mismatch` | Units that did not match | The {part} passed on a number in another unit than the {part} beside it expected. |
| F38 | `script-overrun` | Late script | The {part} ran late. |
| F39 | `radio-failed` | Failed antenna or transmitter | The {part} fell silent. |
| F40 | `coolant-pump-failed` | Failed coolant pump | The {part} stopped pumping. |
| F41 | `coolant-loop-punctured` | Punctured cooling loop | The {part} lost its coolant. |
| F42 | `propellant-line-frozen` | Frozen propellant line | The {part} froze. |
| F43 | `battery-runaway` | Runaway battery | The {part} overheated by itself. |
| F44 | `solar-wing-stuck` | Stuck solar wing | The {part} did not open fully. |
| F45 | `short-circuit` | Short circuit | The {part} shorted. |
| F46 | `heater-switch-welded` | Welded heater switch | The {part} could not be switched off. |
| F47 | `propellant-cooling-failed` | Failed propellant cooling | The {part} let its propellant warm up. |
| F48 | `cabin-leak` | Cabin leak | The {part} leaked air. |
| F49 | `co2-removal-stopped` | Carbon dioxide removal stopped | The {part} stopped taking up carbon dioxide. |
| F50 | `cabin-fan-failed` | Failed cabin fan | The {part} stopped. |
| F51 | `cabin-fire` | Cabin fire | The {part} caught fire. |
| F52 | `suit-fault` | Suit leak or water in a helmet | The {part} leaked. |
| F53 | `crew-slip` | Slip | The {part} was set wrong. |
| F54 | `computer-upset` | Computer upset | The {part} was upset by a particle. |
| F55 | `latch-up` | Latch-up | The {part} was shorted by a particle. |
| F56 | `electronics-dose` | Electronics at their dose limit | The {part} reached the dose it could take. |
| F57 | `static-discharge` | Static discharge | The {part} was struck by a discharge. |
| F58 | `landing-leg-collapsed` | Collapsed landing leg | The {part} collapsed. |
| F59 | `tip-over` | Tip-over | The vehicle tipped over. |
| F60 | `dust-fouling` | Dust in seals and radiators | The {part} was fouled by dust. |
| F61 | `docking-latch-failed` | Failed docking latch or seal | The {part} did not latch or seal. |
| F62 | `digging-machine-worn` | Worn excavator, drill or furnace | The {part} wore out. |
| F63 | `gas-plant-contaminated` | Contaminated water or gas plant | The {part} was contaminated. |
| F64 | `orbital-joint-weak` | Weak joint made in orbit | The {part} gave way at a joint made in orbit. |
| F65 | `spin-imbalance` | Unbalanced spin | The {part} spun out of balance. |
| F66 | `magnet-quench` | Quenched magnet | The {part} warmed up and lost its field. |
| F67 | `fusion-wall-brittle` | Brittle first wall | The {part} became brittle and cracked. |
| F68 | `bow-pierced` | Pierced bow | The {part} was pierced by a grain of dust. |
| F69 | `small-impact-hole` | Hole from a small impact | The {part} was holed by a particle. |
| F70 | `tracked-collision` | Collision with a tracked object | The {part} was struck by an object that was being tracked. |
| F71 | `pad-wrecked` | Wrecked pad | The {part} was wrecked by a blast. |
| F72 | `touchdown-damage` | Damage at touchdown | The {part} was damaged at touchdown. |
| F73 | `burner-flameout` | Burner out | The {part} went out. |
| F74 | `gas-below-regulation` | Too little gas | The {part} ran short of gas. |
| F75 | `tether-broken` | Broken tether | The {part} broke. |
| F76 | `launch-coil-overheated` | Overheated launch coil | The {part} overheated. |
| F77 | `crop-lost` | Lost crop | The crop died in the dark. |
| F78 | `fusion-wall-overheated` | Overheated first wall | The {part} overheated. |
| F79 | `sail-torn` | Torn sail | The {part} tore. |
| F80 | `radiator-worn-through` | Worn-through radiator | The {part} wore through. |
| F81 | `drive-heating-failed` | Failed drive heating | The {part} lost its heating. |
| F82 | `pulse-store-failed` | Failed energy store | The {part} stopped storing energy. |
| F83 | `fuel-scoop-overheated` | Overheated fuel scoop | The {part} overheated. |
| F84 | `capsule-floats-over` | Capsule floating on its side | The {part} settled on its side. |
| F85 | `vehicle-sunk` | Sunk vehicle | The vehicle sank. |

- **Two rows are not failures of hardware.** F37 and F53 are said of an interface and of a control. Their sentences come from types 20 and 31, which name the step and never the person as the cause of the loss.
- **F06 has two ways in,** a wall that got too hot and a wall that the coolant pushed in (PR 32, BEN 5.6). The sentence fits both. The link above it says which one it was.
- **A later stage may split a row** when a player would need two names. It then adds a mechanism at the end and leaves the old one as it is.
