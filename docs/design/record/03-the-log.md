# 3. The log

Everything the Record explains is read from one log of events. The simulation team designed it ([document 15](../../simulation/15-prediction-and-explanation.md), PRE-M10) and the technical design stores it ([document 04, section 7](../../tech/04-saves-and-replay.md)). This document fixes what a program has to agree on before the first event is written: the names, the fields, which event may cause which, what starts and ends a state, and the names of the failures.

**These names are final once the first version is built.** A type, a word, a quantity, a failure or a condition keeps its id for as long as the game exists, because a campaign can run for years of play and centuries of game time. New ones are added at the end. The words a player reads can change at any time, since they live in the text pack.

## 3.1 What is stored and what is worked out

There are three kinds of store, and it matters which one a thing is in. The technical design keeps them apart ([document 04, section 2](../../tech/04-saves-and-replay.md)).

- **The World** is saved, is part of its hash and comes back with a rewind. Everything that a rule reads is here.
- **The history** is saved and never rewritten. A rewind takes it off the end. Pages read it and no rule does: deleting all of it would change nothing that happens.
- **A view** is worked out from the other two whenever it is shown. It is never saved as truth, though a slow one may be kept beside a recording.

| In the World | Holds | Whose |
|---|---|---|
| The open rows of `test`, `call` and `inquiry` | 1.3, 2.6, 5.6 | this folder |
| **The causes of what may still fail,** and of what is still being asked about. Which events stay, with what, and for how long is said in one place, technical design 04, section 2. They belong to no vehicle, so they outlive it | rows of `event` and `event_cause` | the technical design |
| The open states of 3.6, with their worst value so far, true and as each instrument read it | numbers | the simulation |
| The list of names (3.2) | each name with its number | this folder |
| What rules read of Heritage: for each block and subsystem the number of kept tests and of units, and for each block and Procedure its points (6.6) | counts and points | this folder |
| The facts: each thing done that a capstone or the prerequisite of a Study can name, with the test that showed it (CAM 1.3) | the table of 10.3 | this folder |
| The ledger of a station or colony | days and deliveries (10.6) | this folder |
| Belief | each block, unit and quantity | the simulation, PRE-M1 to M3 |
| What a unit has used up, its sensors, its block and its quality level | each unit | the simulation, FLR-M1 and M6. Articles, BEN 1.4 |
| Flaws of a block, flaws that were fixed, and how many all-new designs reached ten good flights | each block, and the agency once | the simulation, FLR-M5 and M13 |
| Certifications and waivers | each | Procedures |

| In the history | Written |
|---|---|
| `event` and `event_cause` | as they happen |
| The closed rows of `test`, `call` and `inquiry` | once, when they close |
| The lines of the Chronicle (10.2) | as they come true |

| View | Worked out from |
|---|---|
| The Why trace, its gaps and its wording | the causes, or the same rows in the history for a page of long ago, and the public tables of [document 4](04-the-why-trace.md) |
| The three times and the statements about causes | runs from the recording of a failed test (4.7, 4.8). Kept beside the recording so that they needn't be flown again, and worked out anew if they are missing |
| Heritage pages, tested limits, the nearest tested block | `test`, `event`, the values of the blocks |
| The biography of a unit | `test`, `event` |
| Envelopes and bands as they are drawn | belief, points |
| Every page | all of the above |

**No rule may read a view.** Whether an Inquiry opens, joins, covers a block or closes follows from the walk over the causes (4.2 to 4.5), which the World can make whenever it needs to, and at a gap from the list in the row of the Inquiry (5.6). It never follows from the times of 4.7 or the statements of 4.8.

A struck or confirmed candidate, a sensor fitted later and the closing of an Inquiry are events and need no store of their own.

## 3.2 The fields of an event

An event is 56 bytes (PRE-M10). Its fields add up to 52, and the last four are given a use here.

| Field | Holds |
|---|---|
| `time` | When it happened. For an observation, when the instrument or person saw it, delays included |
| `id` | Order in the log |
| `object` | The unit, vehicle, Site, person or block it happened to. A part with a serial number of its own is an object |
| `component` | The part of it, or the sensor: 24 bits for its name in the family file, as a number of the list of names, and 8 bits for which one of several. `pumps`, `oxygen_inlet` 1 |
| `type` | 3.4 |
| `quantity` | What `value` measures, and through it the unit: a number of 3.9. For a failure, 10,000 and the number of the mechanism (3.8) |
| `value`, `limit`, `expected` | By type, in 3.4. SI units. A choice such as a metal is the number of its name. A field can be empty, and empty is never 0. How it is stored is the technical design's affair |
| `first link`, `number of links` | Its causes (3.5) |
| `severity` | 3.3 |
| `regime` | Never shown |
| `flags` | Bit 0 known when made, 1 automatic, 2 crewed, 3 on the ground, 4 and 5 the kind of limit, 6 this row ends a state, 7 this row stands for several |
| **`words`** (8 bits, new) | Which of the sentences of its type holds. In the tables below each has a number and a name |
| **`detail`** (24 bits, new) | A number of the list of names: a line, a step or a gate of a Procedure ([Procedures, 1.7](../procedures/01-one-text.md)), the Console for what a hand does, a value of a plan, a job, an action, a phase, a phenomenon, a cause of illness |

**The list of names** turns names into numbers: a name's number, its kind and its id, such as `step`, `base.static-fire`, version, line. Line 0 is the Commit that starts the count. So a sentence can still name the step of a Procedure that has long been rewritten.

- A name gets its number when the World takes in the first event that uses it. A rehearsal, or a job that runs ahead of the clock, carries the name as text, so what is worked out early can't change the numbers.
- The list is in the World and comes back with a rewind. A name in it is never changed or removed.
- **A number never leaves the campaign.** Recordings, reports and whatever a script reads carry the name.
- If there are more than 16 million, the field has to grow, and we expect less than a thousandth of that.

**The kind of limit** (flags 4 and 5) decides what may be printed:

| Bits | Kind | Example | May the limit be printed? |
|---|---|---|---|
| 0 | Known to the agency: a line of the Margin Sheet, a rating, a law of nature | Throat wall 1,100 K | Always |
| 1 | A gate or a rule of a Procedure | 1.2 times the rated chamber pressure | Always |
| 2 | This unit's own | The life of this unit's bearing | Only from an observation of the kind "the part itself" |
| 3 | No limit | | |

**An event never tells the player anything by itself.** What a player or a script can read is the event's *observation*, a later event of type 45 (PRE-M10). Its `value` is what the instrument read, with its error. Its `time` is when, with the delay and no error, so that an observation never comes before its event. Every sentence is filled from the observation. The true event gives only the words, the part, a limit that may be printed and the prediction. An event that was known when it was made is its own observation.

**An observation has a quantity of its own:** that of the instrument. A worn bearing is an event about life and is read in g. Its `limit` is the event's limit turned into that quantity, if there is one. 4.4 says for each event which channel shows it, in which quantity and from when on.

If several observed the same event, the sentence uses the first by id, and the others are listed under it. The kinds of observation are the words of type 45:

| Word | Kind (letter of PRE-M10) | Time that is printed | Numbers that are printed |
|---|---|---|---|
| 1 `reading` | S | the reading's | the reading's |
| 2 `seen` | O | when it was seen | none, unless a camera or a tracking station measured it, or a gauge was read by eye (4.4) |
| 3 `crew` | C | when it was said | none |
| 4 `ground-record` | G | the date | the record's |
| 5 `part-itself` | P | "found at the inspection" and its date | what the inspection measured, the unit's own limit included |
| 6 `replica` | R | "shown by a test" and its date | the test's, as those of the replica. It is another unit with a limit of its own, so its number never stands for the unit that failed |
| 7 `report` | the arrival of any of these at the Console | the arrival | none of its own |

## 3.3 Severity

Nothing used this field so far. It decides where a trace starts and whether an Inquiry opens. The severity is what this event did by itself: a chamber that bursts has 3, and the explosion that follows has 4.

| Severity | Meaning | These events have it |
|---|---|---|
| 0 | For the record | Every word that isn't named below, and every row that ends a state |
| 1 | A limit passed or an order not followed, nothing broken | `engine-started/did-not-light`, `engine-started/spiked`, `engine-stopped/by-itself`, `engine-stopped/by-rule`, `engine-limit/passed`, `tank-pressure/above`, `tank-pressure/below`, `ran-out/dry`, `ran-out/line-empty`, `leak-or-fire/leaks`, `crack-critical`, `air-load/passed`, `heat-shield/passed`, `computer-stopped/late`, `position-fix/disagrees`, `power-low/low`, `temperature-limit/above`, `temperature-limit/below`, `cabin-pressure/fell`, `cabin-air/passed`, `crew-limit/passed`, `abort`, `lightning`, `particle-hit`, `signal/lost` when the plan didn't say so, `contact/touched-down` past its limit |
| 2 | A part failed or works worse, and its unit can be used or repaired | `engine-part-failed/works-worse`, `instability/began`, `valve-failed/stuck`, `valve-failed/leaks`, `valve-failed/slow`, `leak-or-fire/burns`, `separation/did-not-move`, `separation/partly`, `parachute/tore`, `parachute/did-not-open`, `control/lost`, `actuator-failed/works-worse`, `sensor-failed`, `computer-stopped/stopped`, `power-bus/lost`, `cooling-lost/lost`, `part-failed/works-worse` |
| 3 | One unit lost | `engine-part-failed/failed`, `load-over-strength`, `heat-shield/burned-through`, `actuator-failed/failed`, `part-failed/failed`, `contact/struck` |
| 4 | Several units, the vehicle or part of a Site lost | `leak-or-fire/exploded`, `breakup` |
| 5 | A person's life in danger, or a person hurt for more than 30 days after the flight | |
| 6 | A person died | `health/died` |

- **`failed` has 2 instead of 3** where the part can be replaced without scrapping its unit. At the Stand no part of an engine can.
- **`health/fell-ill` and `was-injured`** have 1 when it passes by itself or needs no more than the kit aboard, 2 when the person can't work for the rest of the flight, and 5 when it threatens their life or lasts longer than 30 days after the flight ([Crew, 5.7](../crew/05-when-someone-is-hurt-or-dies.md#57-hurt-or-ill)). Space sickness has 1.

## 3.4 The types

The numbers are PRE-M10's. The ids, the words and what each field holds are fixed here. "Limit" and "predicted" without more mean `limit` as it stands and `expected` as the center of the prediction at that moment. A dash is an empty field.

| No. | Id | Said of | `quantity` (unit) | `value`; `limit`; `expected` | `words` | `detail` |
|---|---|---|---|---|---|---|
| 1 | `engine-started` | engine | `start-delay` (s), or `chamber-pressure` (Pa) for 3 | delay after the order, or the highest pressure; limit; planned | 1 lit, 2 did-not-light, 3 spiked | – |
| 2 | `engine-stopped` | engine | `run-time` (s) | time it ran; –; planned | 1 ordered, 2 by-itself, 3 by-rule | – |
| 3 | `engine-limit` | part of an engine | the line of the Margin Sheet, or `turbine-temp` | at the crossing, and in the row that ends it the worst value; limit; predicted | 1 passed, 2 back-within, 3 cut-short | – |
| 4 | `engine-part-failed` | part of an engine | mechanism | use over life or load over strength, by the mechanism's cause; the unit's own; – | 1 failed, 2 works-worse | – |
| 5 | `instability` | chamber | `ringing-frequency` (Hz) | frequency; –; – | 1 began, 2 ended | – |
| 6 | `tank-pressure` | gas space of a tank | `gas-pressure` (Pa) | as 3; limit; planned | 1 above, 2 below, 3 back-within, 4 cut-short | – |
| 7 | `valve-failed` | valve or regulator | mechanism | where it stands, 0 shut to 1 open; –; where it was ordered | 1 stuck, 2 leaks, 3 slow, 4 works-again | the order |
| 8 | `ran-out` | tank, line or bottle | `time-before-plan` (s) | seconds before the planned end, negative after it; –; – | 1 dry, 2 line-empty, 3 flows-again | what ran out |
| 9 | `leak-or-fire` | part | `lost-mass` (kg) | mass lost; –; – | 1 leaks, 2 burns, 3 exploded, 4 ended | what leaks or burns |
| 10 | `load-over-strength` | part of a structure, skin or wall | the line, such as `skin`, in its unit | the load at which it gave way; the load it is rated for; predicted | 1 broke, 2 buckled, 3 gave-way | – |
| 11 | `crack-critical` | part | `crack-length` (m) | length; critical length; – | 1 passed | – |
| 12 | `separation` | joint or mechanism | `move-delay` (s) | delay after the order; –; planned | 1 separated, 2 opened, 3 did-not-move, 4 partly | the order |
| 13 | `breakup` | vehicle | `load-over-limit` | load; the unit's own; predicted | 1 broke-up | the part where it began |
| 14 | `air-load` | vehicle | `air-load` (Pa rad) | as 3; limit; predicted | 1 passed, 2 back-within, 3 cut-short | – |
| 15 | `heat-shield` | part of the shield | `bond-temperature` (K) | as 3; limit; predicted | 1 passed, 2 back-within, 3 burned-through, 4 cut-short | – |
| 16 | `parachute` | parachute | `opening-speed` (m/s) | speed; limit; planned | 1 opened, 2 tore, 3 did-not-open, 4 let-go | – |
| 17 | `control` | vehicle | `attitude-error` (rad) | as 3; limit; – | 1 lost, 2 regained, 3 cut-short | – |
| 18 | `actuator-failed` | actuator, wheel or thruster | mechanism | as 4 | 1 failed, 2 works-worse, 3 works-again | – |
| 19 | `sensor-failed` | sensor | the channel's own | its reading; –; that of its neighbors | 1 stuck, 2 drifts, 3 silent, 4 reversed, 5 works-again | – |
| 20 | `computer-stopped` | computer or Procedure | the value out of range | value; end of the range; – | 1 stopped, 2 late, 3 runs-again | the step |
| 21 | `position-fix` | navigation | `position-error` (m) | distance from the fix; limit; expected error | 1 disagrees, 2 agrees-again, 3 cut-short | – |
| 22 | `power-bus` | bus | `bus-current` (A) | current; limit; – | 1 lost, 2 regained, 3 cut-short | – |
| 23 | `power-low` | source or battery | `power` (W) or `charge` (J) | value; reserve; predicted | 1 low, 2 back-within, 3 cut-short | – |
| 24 | `temperature-limit` | part outside an engine | `temperature` (K) | as 3; limit; predicted | 1 above, 2 below, 3 back-within, 4 cut-short | – |
| 25 | `cooling-lost` | loop | `coolant-flow` (kg/s) | flow; –; planned | 1 lost, 2 regained, 3 cut-short | – |
| 26 | `cabin-pressure` | cabin or suit | `cabin-pressure` (Pa) | as 3; limit; planned | 1 fell, 2 back-within, 3 cut-short | – |
| 27 | `cabin-air` | cabin or suit | `carbon-dioxide`, `oxygen-share` or `humidity` | as 3; limit; planned | 1 passed, 2 back-within, 3 cut-short | – |
| 28 | `part-failed` | any other part | mechanism | as 4 | 1 failed, 2 works-worse, 3 works-again | – |
| 29 | `crew-limit` | person | `dose`, `workload`, or `load-over-limit` for the load on the body | as 3; limit; predicted | 1 passed, 2 back-within, 3 cut-short | – |
| 30 | `health` | person | mechanism, `dose`, or empty if unknown | – | 1 fell-ill, 2 was-injured, 3 died, 4 recovered | the cause |
| 31 | `slip` | person | the control or the value | what was entered; –; what was meant | 1 skipped, 2 wrong-switch, 3 wrong-value | the step |
| 32 | `command` | the control that was moved | plain, 1 to 22 of 3.9 | new value; –; value before | 1 by-hand, 2 by-procedure, 3 by-rule | the line, or the Console and person |
| 33 | `gate` | the test or flight | the line or reading that is past its limit or closest to it | value; limit; predicted | 1 go, 2 no-go, 3 go-past-limit, 4 time-ran-out | the gate |
| 34 | `abort` | the test or vehicle | – | – | 1 by-hand, 2 by-rule | the line, the job, or the Console and person |
| 35 | `phase` | vehicle or test | `time-after-plan` (s) | seconds after the planned time, negative before it; –; – | 1 began, 2 regime, 3 test-ended | the phase |
| 36 | `weather` | Site or vehicle | `wind`, `temperature`, `cloud` | value; –; forecast | 1 differs, 2 as-forecast | – |
| 37 | `lightning` | vehicle or Site | `height` (m) | height; –; – | 1 struck | – |
| 38 | `particle-hit` | part | `particle-width` (m) | width; –; – | 1 struck | what it was |
| 39 | `space-weather` | vehicle or Site | `dose-rate`, `field-strength`, `density` | new value; –; value before | 1 began, 2 ended, 3 crossed | the storm or boundary |
| 40 | `contact` | part that touched | `contact-speed` (m/s) | speed; limit; planned | 1 touched-down, 2 struck, 3 docked, 4 parted, 5 left-the-ground, 6 rested-unmodeled, 7 struck-unmodeled | the body or vehicle |
| 41 | `signal` | vehicle | `link-margin` (dB) | margin; 0; planned | 1 lost, 2 regained | the station |
| 42 | `band-left` | channel | the channel's own | reading; edge of the band, or the rule's limit for 4; center | 1 left, 2 back-inside, 3 overdue, 4 past-rule, 5 cut-short | the phase for 3, the line of the rule for 4 |
| 43 | `ground-work` | unit, part or Site | what was measured, plain, or empty | finding; limit for passing; expected | 1 built, 2 inspected, 3 tested, 4 repaired, 5 moved, 6 loaded, 7 sensor-fitted, 8 sensor-removed, 9 calibrated, 10 scrapped, 11 replica-tested | the job, or the finding |
| 44 | `decision` | block, plan, Procedure or Inquiry | the kind of the value, plain | chosen; –; the reference value (4.8) | 1 design, 2 plan, 3 procedure, 4 waiver, 5 inquiry-closed, 6 reading-refused, 7 block-frozen, 8 waiver-refused | the value's name |
| 45 | `observation` | the sensor, person or job | what the instrument reads (4.4) | what was read; the event's limit in the same quantity, if it may be printed; reading of the neighbors | those of 3.2 | the Console or Site |
| 46 | `person` | person | – | – | 1 joined, 2 trained, 3 last-flight, 4 took-post, 5 left | the Commit, the job, or the position or Site |

- **At a crossing, the value equals the limit.** That is the wrong number to print, because "reached 1,100 K, past its limit of 1,100 K" says nothing. The row that ends the state holds the true worst value, which nobody may see. Each instrument that saw the state adds an observation of that row with the worst value that *it* read, and the sentence uses that. While the state is still open, it uses the worst read so far.
- **A start and a shutdown pass through some limits every time,** and that is no event. Every engine chugs on the way up and shakes its nozzle. So a crossing of `chug`, `separation`, `oxygen-suction` or `fuel-suction` is logged only between the end of the start and the stop order, which is where the Margin Sheet judges those lines (BEN 5.5). The start has ended when the chamber has reached 90% of the pressure asked for (4.4), and at the latest after 3 s or twice the time that this engine takes to 90% by PRP-M7's table, whichever is longer. For the engines of the Stand that is 3 s. If one of these limits is past at that moment, the row is written then. If it breaks its part before that, the row is written just before the row of the broken part.
- **When the flame goes out,** no row says so. The event that put it out stands for it: the tank that ran dry first, the line that ran empty, or the suction that was lost. It is the parent of the pumps' overspeed. A tank that runs dry after that is a row of its own and no parent of it.
- **`burnout` and `coolant-outlet`** log no crossing, because no instrument tells them apart from a hot wall. What they do shows as `throat-wall`, whose parents are then the values that moved them.
- **`tank-pressure`** has two limits. `above` is the lower of the relief pressure and the pressure the skin is rated for (lines `relief` and `skin`). `below` is nine tenths of the planned pressure (4.4) for 1 s, or 0.05 bar under the outside air at once, whichever comes first. First figures.
- **At a `load-over-strength` the load equals the unit's own strength,** since that is when it gives way. So the row needs no third number: the value is what this unit held, and the limit what it is rated for.
- **`cut-short`** ends a state that didn't end by itself: the part failed, or the test was over. To write "back within" would be false. The word has no sentence.
- **`past-rule`** says that a reading passed the limit of a rule that watches it, whatever made it read so. It is known when made, because the Console shows it.
  When a rule gives up because it had no valid reading for 2 s, the row is the same with an empty `value`.
- **A rule that stops the test** leaves a chain: the reading (42 `past-rule`), the stop (34 `by-rule`), the orders of the ending (32 `by-procedure`), and what those orders did, such as 2 `by-rule`. Each is the parent of the next. When the player stops the test, the chain begins with 34 `by-hand`.
- **An order of the run that finds its control already there** leaves no row (technical design 05, section 4). What follows from where that control stands then has the parent that the order would have had: the value of the plan or the line of the Procedure that differs from its reference. A new tank with a relief valve at 8 bar starts at 7.5 bar, so a plan of 7.5 bar moves nothing, and the plan itself is the cause.
- **`ground-work/loaded`** is written for each tank when its filling ends, with the amount that is then in it. Its parent is what decided that amount: the value of the plan, or the order by hand that moved the load or the fill switch. The run's own order for the load says the same as the plan and is no link of its own.
- **Each limit of a gate that is past gets a row of its own,** so an override of two limits is two rows with one time. Its `component` says what the row is about: part and channel, as `alcohol.level`, or part and line of the Margin Sheet, as `oxygen.left`. Without that, both tanks would look the same.
- **A hand that takes a control where it already stands** leaves a `command/by-hand` too, with the same value before and after. From then on the hand is why it stands there. An order of the run that the hand held off has no row ([Procedures, 4.3](../procedures/04-running-a-test.md)).
- **An early `stop` in the text** has no row. It shows in the result of the test (1.3).
- **`decision` is logged only for a value that differs from its reference.** A plan with every default leaves none. The Commit that starts a count writes those of the plan (BEN 5.4), and the Commit that builds a unit those of the design.
- **`block-frozen`** is one row for each part of a new block whose values are new, written with the Commit that makes the block. That is the moment at which a design takes its flaws (FLR-M5), so a flaw of the design has this row as its parent.
- **`inspected`** is one row for each thing that was found. A unit that was taken apart also has a row for its wear, whether that was a finding or not, because the reading always enters the belief (PRE-M3). If there is neither, one row without a value says that the inspection was done. For wear the value is what the crew read, `expected` what the agency believed, and `limit` the reading above which it is a finding.
- **`built`** is the parent of whatever is peculiar to one unit: a flaw from the workshop (FLR-M6), or a limit, a life or an offset that differs from the average.
- **`reading-refused`** is a reading so far off that the agency didn't take it in (PRE-M3). The test's page shows it.
- **`rested-unmodeled` and `struck-unmodeled`** are a touch on ground that the installed release doesn't model (9.7). Neither causes anything. Only an observation, and the row that ends the state, link to them.
- **`person`** came with the [document on the Crew](../crew/README.md) and with release 1. Its rows are known when they are made and have severity 0. Falling ill, being hurt, dying and recovering stay with type 30.
- **`waiver` and `waiver-refused`** are several rows with one time, and the go of the signature is the parent of each. There is one for each condition that is outside its Envelope (8.3): `quantity` is the condition, `value` what is planned, `expected` how far it was shown. One more is for the line of the Margin Sheet that comes closest to its limit in the worst case, with that worst case and the `limit`. For a Site, a landing Site and a block that hasn't flown, `value` and `expected` are the numbers of two names, as with `choice`. For `crew-aboard` they are 0 and 1, or 1 and 0. For a condition without a harsher side `expected` is the end of a stretch that lies nearest to the plan, or the planned value itself if that lies within one. It is empty for one that was never read. `detail` names the Procedure. When nobody answered in time there is no row.

## 3.5 Links, and which event may cause which

A link has a parent, a child, a kind, flags and a share (PRE-M10). The kinds are `caused` 1, `enabled` 2, `contributed` 3, `commanded` 4, `observed` 5 and, new here, `ends` 6: from the row that ends a state to the row that began it. The walk follows every kind but `ends`. It comes to an `observed` link only by way of a decision that acted on a report (45), and goes on from there to what the report was about. Nothing leaks by that, because what has been reported is observed. Bit 0 of a link's flags says that the parent stands for several merged ones, "earlier use". The parent is then the latest of them.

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
| 34 | 32, 33, 42, 43, 45 |
| 35 | P, S, C, W, L, K, O, 33, 39, 41 |
| 36, 39 | none |
| 37 | O, because a launch can draw lightning |
| 38 | P, S, K: insulation that comes off and strikes a wing, or a stone thrown up by an engine at landing. Otherwise none |
| 40 | P, S, C, W, L, E, K, O |
| 41 | P, S, C, W, 28, 35, 39, K, O |
| 42 | every type but 42 and 45 |
| 43 | 32, 33, 35, 43, 44, 45 |
| 44 | 32, 33, 42, 43, 44, 45 |
| 45 | `observed` links only, to every type but 45, and to 45 when it is the arrival of a report |
| 46 | 29, 30, 35, 43, 44, 46 |

**A link of the kind `ends`** is outside this table. It is allowed between the two rows of one state of 3.6 and nowhere else, whatever their types.

Four rules stand behind the table, and a build for testing refuses a link that breaks one:

1. **A reading causes only decisions.** Hardware never fails because of a `band-left` or an `observation`. An engine that was stopped by a wrong reading was stopped by a `command` of the ending. Its parent is the stop by the rule (34), whose parent is the reading that passed the rule's limit (42 `past-rule`), whose parent is the failed sensor.
2. **A decision links to what it acted on,** never straight to the hidden event behind it: to the reading (42), to the report (45), to the finding of a job (43), to the gate or to the order before. What made the reading read so is the reading's own parent. The walk goes on to it as to any other event, and if nobody saw it there is a gap. So a trace never shows by way of a decision what no instrument did. An inspection counts as an instrument here: a count that ends because the inspection of the last firing found its engine broken is a 34 `by-rule` with `inspect` as its `detail` and that inspection, an event 43, as its parent.
3. **A phase can cause something, a regime can't.** The load of the last seconds before cutoff belongs to that phase. A row `phase/regime` is the simulation's own affair, causes nothing and is caused by nothing.
4. **A parent has a smaller id than its child.**

**What a cause of zero events looks like.** Every unit has a `built` event, also the ones of the first day, so a unit's own weakness always has a parent. Types 36 and 39 are origins by nature. An order by hand is an origin unless a reading stood behind it.

## 3.6 What starts and what ends a state

The World keeps, for every quantity that an event can set, the id of the last event that set it (PRE-M10). A walk back therefore follows ids and never searches a trace. For that to work, everything that lasts has a row that starts it and a row that ends it.

| State | Starts with | Ends with |
|---|---|---|
| An engine runs | 1 lit or spiked | 2, also when a failure ends it |
| A limit is passed | 3 passed, 6, 14, 15, 17, 21 to 27, 29 | the same type, back within its limit or regained. If the part fails or the test ends first: the same type, `cut-short` |
| The chamber rings | 5 began | 5 ended, or 2, or 4 |
| A part doesn't work | 4, 7, 10, 11, 13, 16 tore or did-not-open, 18, 19, 20, 28 | "works again" of the same type, or 43 repaired or scrapped |
| Nothing flows | 8 dry or line-empty | 8 flows-again, or 43 loaded |
| Something leaks or burns | 9 leaks or burns | 9 ended |
| A control stands somewhere | 32 | the next 32 of that control. When the test ends, all of them are over without a row, because the crew sets every control back |
| A phase | 35 began | the next 35 began, or 35 test-ended |
| A test | the 33 go of its first gate that starts something | 35 test-ended |
| Weather off the forecast, a storm | 36 differs, 39 began | 36 as-forecast, 39 ended |
| A vehicle on the ground or docked | 40 touched-down, rested-unmodeled or docked | 40 left-the-ground or parted |
| No contact | 41 lost | 41 regained |
| A reading outside its band | 42 left or overdue | 42 back-inside or cut-short |
| A person ill or hurt | 30 fell-ill or was-injured | 30 recovered or died |

- **A state is told from another by its object, its type, its component and its quantity.** The pumps can race, draw bubbles and wear at the same time, in three states. Two engines that race side by side have a state each. Two states with the same four can't be open at once. The row that ends one has the same object, also if it is of another type. So a line that runs empty is said of its tank, with the line as `component`.
- **The end row points to the start row** with a link of the kind `ends`, besides its links to whatever ended it.
- **A state counts as over when it has stayed over for 1 s** (first figure). A value that swings about its limit makes one state and not hundreds. The end row then carries flag 7, and its `expected` field holds how often the limit was crossed.
- **The end row is written when that second is up, with that time,** because ids follow time. The crossing itself was 1 s earlier, and the sentence says so. A state that ends because the part fails or the test ends is closed at once.
- **Nothing is logged while a state lasts,** but for the first observation by each instrument. When it ends, each of these instruments gets one more: the worst value it read.
- **When a test ends,** every open limit and every reading outside its band is closed. What can stay open is a broken part, an empty tank, and a leak or a fire that won't stop. In the next test a control without an order stands at its default ([Procedures, 4.2](../procedures/04-running-a-test.md)).

## 3.7 How many rows there are

PRE-M10 estimates 600 events for a suborbital flight and 20,000 for eight days to the Moon. A firing at the Stand is smaller. With the supplied article and plan we count 7 `phase` rows (one for each of the 6 steps and one for the end of the test), 22 `command` rows, 1 start, 1 stop, 2 gates, 7 `ground-work` rows, and for the start and the stop one observation each by 2 sensors and by the people at the stand: 46. A plan that breaks something adds about 20. At 56 bytes and 12 for each link, that is under 6 kB.

The technical design allows 20 kB for a notable flight and never drops the chain of a failure. What a routine flight may lose is in its section 7, and nothing in this folder needs more than that, with one addition. **Observations are kept with their event,** because every sentence is filled from them: all of them for a notable flight, and for a routine one only the first of each event, which is the one the sentence uses.

## 3.8 The names of the failures

Each row of [the failure table](../../simulation/10-failures-and-reliability.md#7-failure-mode-table) has an id that a program uses, a name for headings and lists, and a sentence. All three say what happened to the hardware and none names a culprit. The id and its F number are frozen. Names and sentences are text.

A mechanism is printed only when the evidence can tell it from others (4.4). Until then the sentence is "The {part} failed."

A part's name can be a plural, such as "pumps", so every sentence works with one and with several, and its verb stands in the past.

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
| F11 | `motor-case-burst` | Burst motor case | The case of the {part} burst. |
| F12 | `tank-overpressure` | Tank overpressure | Gas filled the {part} past the limit. |
| F13 | `gas-bottle-burst` | Burst gas bottle | A gas bottle of the {part} burst. |
| F14 | `valve-fault` | Stuck or leaking valve | The {part} stuck or leaked. |
| F15 | `thruster-stuck-on` | Thruster stuck on | The {part} would not stop firing. |
| F16 | `catalyst-decayed` | Spent catalyst | The catalyst of the {part} is spent. |
| F17 | `ion-grids-worn` | Worn ion grids | The grids of the {part} wore through. |
| F18 | `reactor-overheated` | Overheated reactor | The fuel in the {part} overheated. |
| F19 | `tank-burst` | Burst tank | The {part} burst. |
| F20 | `shell-buckled` | Buckled shell | The {part} buckled. |
| F21 | `fitting-broken` | Broken strut or fitting | The {part} broke at a fitting. |
| F22 | `tank-crack` | Fatigue crack | The {part} cracked from repeated use. |
| F23 | `pogo` | Pogo | The {part} pulsed along its length. |
| F24 | `stages-stuck` | Stages failed to part | The {part} did not part cleanly. |
| F25 | `panel-torn-off` | Panel torn off | The {part} lost a panel. |
| F26 | `shaken-loose` | Shaken loose | Shaking tore the {part} loose. |
| F27 | `heat-shield-breached` | Breached heat shield | Heat came through the {part}. |
| F28 | `debris-strike` | Debris strike | Debris struck the {part}. |
| F29 | `loss-of-control-in-air` | Loss of control in the air | The {part} turned across the wind. |
| F30 | `parachute-failed` | Failed parachute | The {part} tore or did not open. |
| F31 | `lightning-strike` | Lightning strike | Lightning struck the {part}. |
| F32 | `gimbal-jammed` | Jammed gimbal | The {part} jammed. |
| F33 | `wheel-seized` | Seized wheel | The {part} seized. |
| F34 | `star-tracker-blinded` | Blinded star tracker | The {part} lost sight of the stars. |
| F35 | `sensor-fault` | Faulty sensor | The {part} gave a false reading. |
| F36 | `number-out-of-range` | Number out of range | The {part} met a number too large to hold. |
| F37 | `unit-mismatch` | Units that did not match | The {part} passed on a number in another unit than the receiver expected. |
| F38 | `script-overrun` | Late script | The {part} ran late. |
| F39 | `radio-failed` | Failed antenna or transmitter | The {part} fell silent. |
| F40 | `coolant-pump-failed` | Failed coolant pump | The {part} stopped pumping. |
| F41 | `coolant-loop-punctured` | Punctured cooling loop | The {part} lost its coolant. |
| F42 | `propellant-line-frozen` | Frozen propellant line | The {part} froze. |
| F43 | `battery-runaway` | Runaway battery | Heat ran away in the {part}. |
| F44 | `solar-wing-stuck` | Stuck solar wing | The {part} did not open fully. |
| F45 | `short-circuit` | Short circuit | The {part} shorted. |
| F46 | `heater-switch-welded` | Welded heater switch | The {part} could not be switched off. |
| F47 | `propellant-cooling-failed` | Failed propellant cooling | The {part} let the propellant warm up. |
| F48 | `cabin-leak` | Cabin leak | The {part} leaked air. |
| F49 | `co2-removal-stopped` | Carbon dioxide removal stopped | The {part} stopped taking up carbon dioxide. |
| F50 | `cabin-fan-failed` | Failed cabin fan | The {part} stopped. |
| F51 | `cabin-fire` | Cabin fire | The {part} caught fire. |
| F52 | `suit-fault` | Suit leak or water in a helmet | The {part} leaked. |
| F53 | `crew-slip` | Slip | A slip set the {part} differently from the plan. |
| F54 | `computer-upset` | Computer upset | A particle upset the {part}. |
| F55 | `latch-up` | Latch-up | A particle shorted the {part}. |
| F56 | `electronics-dose` | Electronics at their dose limit | The dose in the {part} reached the limit. |
| F57 | `static-discharge` | Static discharge | A discharge struck the {part}. |
| F58 | `landing-leg-collapsed` | Collapsed landing leg | The {part} collapsed. |
| F59 | `tip-over` | Tip-over | The vehicle tipped over. |
| F60 | `dust-fouling` | Dust in seals and radiators | Dust fouled the {part}. |
| F61 | `docking-latch-failed` | Failed docking latch or seal | The {part} did not latch or seal. |
| F62 | `digging-machine-worn` | Worn excavator, drill or furnace | The {part} wore out. |
| F63 | `gas-plant-contaminated` | Contaminated water or gas plant | Contamination stopped the {part}. |
| F64 | `orbital-joint-weak` | Weak joint made in orbit | The {part} gave way at a joint made in orbit. |
| F65 | `spin-imbalance` | Unbalanced spin | The {part} spun out of balance. |
| F66 | `magnet-quench` | Quenched magnet | The {part} warmed up and lost the field. |
| F67 | `fusion-wall-brittle` | Brittle first wall | The {part} became brittle and cracked. |
| F68 | `bow-pierced` | Pierced bow | A grain of dust pierced the {part}. |
| F69 | `small-impact-hole` | Hole from a small impact | A particle made a hole in the {part}. |
| F70 | `tracked-collision` | Collision with a tracked object | An object that was being tracked struck the {part}. |
| F71 | `pad-wrecked` | Wrecked pad | A blast wrecked the {part}. |
| F72 | `touchdown-damage` | Damage at touchdown | The touchdown damaged the {part}. |
| F73 | `burner-flameout` | Burner out | The {part} went out. |
| F74 | `gas-below-regulation` | Too little gas | The {part} ran short of gas. |
| F75 | `tether-broken` | Broken tether | The {part} broke. |
| F76 | `launch-coil-overheated` | Overheated launch coil | The {part} overheated. |
| F77 | `crop-lost` | Lost crop | The crop died in the dark. |
| F78 | `fusion-wall-overheated` | Overheated first wall | The {part} overheated. |
| F79 | `sail-torn` | Torn sail | The {part} tore. |
| F80 | `radiator-worn-through` | Worn-through radiator | The {part} wore through. |
| F81 | `drive-heating-failed` | Failed drive heating | The heating of the {part} failed. |
| F82 | `pulse-store-failed` | Failed energy store | The {part} stopped storing energy. |
| F83 | `fuel-scoop-overheated` | Overheated fuel scoop | The {part} overheated. |
| F84 | `capsule-floats-over` | Capsule floating on its side | The {part} settled on its side. |
| F85 | `vehicle-sunk` | Sunk vehicle | The vehicle sank. |

- **Two rows are not failures of hardware.** F37 and F53 are said of an interface and of a control. Their sentences come from types 20 and 31, which name the step and never the person as the cause of the loss.
- **F06 has two ways in,** a wall that got too hot and a wall that the coolant pushed in (PR 32, BEN 5.6). The sentence fits both. The link above it says which one it was.
- **A later stage may split a row** when a player would need two names. It then adds a mechanism at the end and leaves the old one as it is.

**Which failure an event stands for,** where it isn't of a type that names its mechanism. A heading, an Inquiry and the comparison of two failures (5.1) use this:

| Event | Failure |
|---|---|
| `engine-started/did-not-light` | F08 |
| `engine-limit/chug` | F04 |
| `instability/began` | F05 |
| `tank-pressure/above` | F12 |
| `valve-failed` | F14 |
| `load-over-strength/wall-strength` | F06 |
| `load-over-strength/skin` | F19 |
| `load-over-strength/outside-pressure` | F20 |
| `sensor-failed` | F35 |
| `computer-stopped/stopped` | F36 |
| `computer-stopped/late` | F38 |
| `lightning` | F31 |
| `particle-hit` | F28 |

Any other event stands for the failure of its nearest parent in the shown chain that names one, and otherwise for none.

## 3.9 The quantities

One list for `quantity` in every row, frozen like the types. Numbers from 10,001 on are the mechanisms of 3.8. New quantities go to the end of their block, and new blocks begin at 401.

**1 to 99, plain:** what a channel reads, a control sets or a plan chooses. `detail` or `component` says which.

| No. | Id | Unit | No. | Id | Unit |
|---|---|---|---|---|---|
| 1 | `pressure` | Pa | 12 | `length` | m |
| 2 | `temperature` | K | 13 | `ratio` | – |
| 3 | `flow` | kg/s | 14 | `choice` | the number of its name |
| 4 | `rotation` | rad/s | 15 | `switch` | the number of its state's name |
| 5 | `vibration` | m/s², root mean square | 16 | `speed` | m/s |
| 6 | `force` | N | 17 | `angle` | rad |
| 7 | `level` | share of full | 18 | `power` | W |
| 8 | `position` | share open | 19 | `energy` | J |
| 9 | `strain` | – | 20 | `current` | A |
| 10 | `time` | s | 21 | `voltage` | V |
| 11 | `mass` | kg | 22 | `count` | – |

The first nine are the kinds of measured channel of [technical design 06](../../tech/06-content-and-assets.md), section 7.

**101 to 199, the lines of the Margin Sheet** (BEN 5.5), each in the unit of its value there:

| No. | Id | No. | Id | No. | Id |
|---|---|---|---|---|---|
| 101 | `dry-mass` | 110 | `nitrogen` | 119 | `wall-strength` |
| 102 | `instruments` | 111 | `boil-off` | 120 | `wear` |
| 103 | `left` | 112 | `chamber-pressure` | 121 | `relief` |
| 104 | `pump-power` | 113 | `pump-speed` | 122 | `skin` |
| 105 | `electric-power` | 114 | `oxygen-suction` | 123 | `outside-pressure` |
| 106 | `throat-wall` | 115 | `fuel-suction` | 124 | `cycles` |
| 107 | `burnout` | 116 | `chug` | 125 | `thrust-on-stand` |
| 108 | `coolant-outlet` | 117 | `tone` | | |
| 109 | `turbine-gas` | 118 | `separation` | | |

**201 to 299, what the types of 3.4 add:**

| No. | Id | Unit | No. | Id | Unit |
|---|---|---|---|---|---|
| 201 | `start-delay` | s | 217 | `coolant-flow` | kg/s |
| 202 | `run-time` | s | 218 | `cabin-pressure` | Pa |
| 203 | `turbine-temp` | K | 219 | `carbon-dioxide` | Pa |
| 204 | `ringing-frequency` | Hz | 220 | `oxygen-share` | Pa |
| 205 | `gas-pressure` | Pa | 221 | `humidity` | share |
| 206 | `time-before-plan` | s | 222 | `dose` | Sv |
| 207 | `lost-mass` | kg | 223 | `dose-rate` | Sv/s |
| 208 | `crack-length` | m | 224 | `workload` | share |
| 209 | `move-delay` | s | 225 | `time-after-plan` | s |
| 210 | `load-over-limit` | – | 226 | `wind` | m/s |
| 211 | `air-load` | Pa rad | 227 | `cloud` | share |
| 212 | `bond-temperature` | K | 228 | `height` | m |
| 213 | `opening-speed` | m/s | 229 | `particle-width` | m |
| 214 | `attitude-error` | rad | 230 | `contact-speed` | m/s |
| 215 | `position-error` | m | 231 | `link-margin` | dB |
| 216 | `bus-current` | A | 232 | `field-strength` | T |
| | | | 233 | `density` | 1/m³ |
| | | | 234 | `charge` | J |

**301 to 399, the conditions of 6.6:** 300 and the number of the condition, so `peak-air-pressure` is 308. Each is a figure in the unit that 6.6 gives, mostly a share. For `crew-aboard` it is 0 or 1, and for `site` and `landing-site` the number of the name.
