# 6. Heritage

Heritage is what the agency has shown to work: which subsystem, in which design, how far. Its pages are a view, and the few counts and points that rules read stand in the World (3.1). Nobody edits it, and it can't be lost except by going back in time.

This is the part that the Stand needs: one engine and its tanks. [Document 8](08-envelopes.md) adds Envelopes, which join a design with a Procedure. A whole vehicle has a life (6.5) and Envelopes, and no other Heritage of its own.

## 6.1 Four questions

| Question | Asked by | Answer |
|---|---|---|
| Is this subsystem proven, and by which block? | The Bench, for each subsystem of a draft | 6.2 |
| How well is this figure known, and from what? | The Bench and the Margin Sheet | 6.3 |
| How far has this been pushed? | The player, looking for a limit | 6.4 |
| What has this unit been through? | The player, before choosing a unit | 6.5 |

## 6.2 Is it proven?

For a subsystem of a draft or a block, look at the values that touch it (BEN 1.5), as they are settled, so a skin that `auto` made thicker counts as changed.

**A block is tested** in a subsystem if at least one unit of it has a kept test in which that subsystem worked: for an engine, one in which it ran for 3 s or more; for a tank, one in which it was filled and under pressure. A test that failed counts too, since it showed something.

| Answer | When | Words on the Bench |
|---|---|---|
| `kept` | Some tested block has every one of these values the same. It can be the block itself | "Kept from block 1: 7 firings by 7 units" |
| `changed` | None has, but some tested block of the family exists | "Changed. Near block 1", "Changed. Some way from block 1", "Changed. Far from block 1" |
| `untested` | No block of this family has been tested | "Nothing like it has been tested" |

- **Which block is named:** for `kept`, the one with the most kept tests, and of several the lowest number. For `changed`, the tested block with the highest likeness by the variables of document 10 (FLR-M5), of several the one with the most tests, then the lowest number. The words for the likeness are those of BEN 1.5.
- **A block that was built and never tested** proves nothing. A draft equal to it reads `changed` toward the nearest tested one, with "Block 3 is the same and has not been fired."
- **A failure stays with the subsystem.** If a kept subsystem has failed, the words go on: "7 firings by 7 units, 1 burst". An open Inquiry is named after it.
- **Sensors touch nothing,** so a block that differs only in sensors keeps all (BEN-29).
- **An assembly** has no Heritage of its own at the Stand. Its page lists its parts.

## 6.3 How well is a figure known?

For each figure with a band, three things:

1. **The band,** from the belief (PRE-M1 to PRE-M3), for the unit that is chosen or, without one, for the next unit of the block.
2. **Whose tests are in it:** "from 1 firing of this unit and 6 of its block".
3. **The nearest tested block,** if the block itself is untested: of the up to eight relatives from which the band is made, the one with the smallest distance in the variables that this quantity reads (PRE-M1), named as in 6.2. It can be another block than the one of the subsystem, because a figure reads its own variables.

**How a band gets narrower** is the simulation's (PRE-M3), and what the player can expect of a test is on the Bench before it is made (BEN 2.6). What the Record adds is the history: the page of a block draws the half-width of each figure over its tests, one step for each. It shows at a glance that the first firing of a unit taught much and the fifth nothing.

**A band can also widen:** after a lucky escape (GDD 5.11, PRE-M6), after a repair, with time. The step then goes up and names its reason in one sentence.

## 6.4 How far has it been pushed?

**A tested limit** belongs to a subsystem's values and to one line of the Margin Sheet that has a limit. It has two marks:

| Mark | Is |
|---|---|
| **Held** | The value furthest toward the limit, or past it, that a unit reached in a kept test without that part failing |
| **Failed at** | The value closest to the safe side at which a unit failed, if the shown chain of that failure passes through this line. Without a chain there is no mark |

Both name unit and test, both are readings, and both are empty where nothing read them. A reading at the end of its scale says so (4.4). "Pump speed: held 10,690 rpm (number 7, firing 7). Failed at 12,310 rpm (number 7, firing 8)." The gap between the two is what the agency doesn't know, and the player can go and look.

**This is what "Heritage gains a tested limit" means** (CAM 2.5, minutes 7 to 15). After the plan of 70 s, two lines gain a mark: `pump-speed` failed, and for the plan itself "Longest run: 59.0 s on 1,560 kg of oxygen and 1,200 kg of alcohol".

- **A mark is a fact about one unit.** Another unit holds a little more or less, and one sentence under the table says so.
- **A mark moves no band and closes no gate.** The Bench may draw the two marks on the bar of a line.

## 6.5 The life of a unit

Every unit has a page, from the day it was built, also after it is gone. It is read from the log and the rows of tests.

**The head:** family, block, serial number, quality level, where it is, and what it is now: on hand, on the stand, in use, lost, scrapped. Then what it has used of its rated lives: "Bearings: 0.43 of 1. Fillings: 7 of 6,590,000." These are the rated amounts, never the hidden life.

**Then one line for each of these,** by date:

| Line | From the event | Example |
|---|---|---|
| Built | `ground-work/built` | "Built at quality level C, in 4,893 hours" |
| A sensor fitted or taken off | `sensor-fitted`, `sensor-removed` | "Vibration, a second sensor. Now of block 2" |
| Inspected, with whatever was found, in one line | `inspected` | "Inspected. Nothing found", or "Inspected. More wear than expected: 0.50 rated lives, where 0.22 was believed" |
| Each test | the row of the test | "Firing 7: 30.0 s. Used 0.215 of its bearings. 93.6 kN" |
| Moved or mounted, once for each change of place | `moved` | "Mounted on the stand" |
| Repaired, lost, scrapped | `repaired`, the outcome, `scrapped` | "Lost in firing 8, after 59.1 s: the pumps raced and burst". If only the inspection showed it: "Found lost at the inspection of firing 8" |

Routine lines of the same kind in a row are drawn as one: "12 firings, 30 s each, 3 January to 9 March". The allowance of the save, 12 kB for the service life of a vehicle or Site ([technical design 04, section 7](../../tech/04-saves-and-replay.md)), is enough for several hundred tests of one unit.

## 6.6 The conditions a band is learned from

A test shows that something works *under the conditions it was made in*. The Record keeps those as a point: one number for each condition of its kind. The Envelope is the region around the points ([document 8](08-envelopes.md)). The names below are frozen, new ones come at the end, and a point keeps its form for as long as the campaign lives.

**A condition has** an id, a number, a unit (most are a share of something), a length scale, a harsher side, a reading or an event that says what was reached, and a value of the plan that says what is intended. The numbers are PRE-M9's.

**For a firing on a test stand:**

| No. | Id | What it is | Length scale | Harsher | Reached, from | Planned, from |
|---|---|---|---|---|---|---|
| 1 | `lowest-thrust` | Lowest thrust over the engine's `thrust` | 0.15 | lower | `thrust` of the stand, lowest over the steady part | the predicted trace, with `throttle` |
| 2 | `highest-thrust` | Highest thrust over the engine's `thrust` | 0.10 | higher | the same, highest | the same |
| 3 | `mixture` | Mixture ratio over the best one of its propellants (document 02) | 0.05 | neither | `oxygen_flow` over `fuel_flow`, average over the steady part | `mixture_trim` |
| 4 | `longest-run` | Time from start to stop over the design life in seconds (PRP-M11) | 0.25 | higher | `chamber_pc`, the events 1 and 2 | `duration`, or until a tank is dry |
| 5 | `oxygen-inlet` | Lowest pressure at the oxygen pump's inlet over `pump_inlet_pressure` | 0.15 | lower | `oxygen_inlet` | the predicted trace |
| 6 | `fuel-inlet` | The same for the fuel pump | 0.15 | lower | `fuel_inlet` | the same |

PRE-M9 counts the inlets as one condition "at each pump inlet". They are two numbers, so they have two names. The steady part is that of 2.3.

**For everything that flies,** used from the Seat on. The conditions are taken over the part of the flight that one Procedure ran (1.3):

| No. | Id | Length scale | Harsher | Reached, from | Planned, from |
|---|---|---|---|---|---|
| 7 | `payload-mass` | 0.3 of the design payload | higher | the mass loaded, on record | the Manifest |
| 8 | `peak-air-pressure` | 0.15 of the limit | higher | air data, or tracking | the predicted trace |
| 9 | `peak-acceleration` | 0.15 of the limit | higher | the accelerometer | the predicted trace |
| 10 | `wind-aloft` | 15 m/s | higher | the last balloon before this part | the forecast for the time of this part, before the go the balloon |
| 11 | `surface-wind` | 4 m/s | higher | the wind gauge where this part stands on the ground or touches it | the forecast for that place and time, before the go its gauge |
| 12 | `air-temperature` | 12 K | neither | the thermometer where it stands | the same, with its thermometer |
| 13 | `propellant-temperature` | 5 K | neither | `liquid_temp` of the tank, at the moment that 8.2 names | the predicted trace |
| 14 | `burn-time` | 0.25 of the design life | higher | the events 1 and 2 of each engine over its whole life, the largest share | the life of the engine so far and the predicted trace |
| 15 | `starts` | 0.25 of the design life | higher | the same | the same |
| 16 | `peak-heating` | 0.2 of the design value | higher | the bond temperature, by the shield's own calculation | the predicted trace |
| 17 | `total-heat` | 0.2 of the design value | higher | the same | the predicted trace |
| 18 | `touchdown-speed` | 0.2 of the limit | higher | radar or tracking | the predicted trace |
| 19 | `age` | 0.7 in the natural logarithm of days since launch or refit | higher | the log | the planned day |
| 20 | `crew-aboard` | must match | | the log | the Manifest |
| 21 | `site` | must match | | the log | the Manifest |
| 22 | `landing-site` | must match | | the Site it came down at, on record | the Site it aims at |
| 23 | `nearest-sun` | 0.25 in the natural logarithm of the distance in au | lower | tracking | the predicted path |
| 24 | `farthest-sun` | 0.25 in the natural logarithm of the distance in au. More than 10 au counts as 10 | higher | tracking | the predicted path |
| 25 | `lowest-link-margin` | 3 dB. More than 10 dB counts as 10 | lower | the receiver at the other end, the lowest while a report was due | the predicted trace |
| 26 | `dose-so-far` | 0.25 of what the electronics are rated for | higher | the dosimeter | the reading so far and the prediction for this part |

A planned value is always the center of the prediction, and not its worst case. The worst case is asked by the Margin Sheet.

Conditions 22 to 26 came with the Envelopes, for flights that come back to a place, go far out or last for years. The simulation's team has agreed to their scales, which are first figures. A vehicle that stays within the Earth's reach stands at 1 au. Beyond 10 au sunlight adds less than a tenth of a warm probe's heat, so farther out nothing new is asked of it. What the distance does to the signal is in `lowest-link-margin`, and what it does to a vehicle on solar arrays is on its Margin Sheet, which has to clear anyway. Conditions 22 to 26 decide only what counts as shown. No hidden offset depends on them (PRE-M1), so they widen no band.

`site` counts for a firing too, since a stand gives its own water, gas and weather (GDD 7.3, item 5). For a flight it is the Site it starts from, and a Procedure that starts away from any Site has none to match. Two Sites are never one, also on the same coast: the wind, the ground equipment and the way to the sea differ, and a waiver settles it with one flight.

**Four rules** hold for every kind of Procedure, also those that later documents add (a mining shift, a route, a standing order):

1. **What no instrument read was not shown.** If the reading of a condition is missing, the point takes the mild edge of the band that was shown at the go: the edge on the side away from "harsher". For "neither" it takes the center, if that band was no wider than one length scale. The true value was then at most half a scale away, which is as far as one flight reaches (PRE-M9). If the band was wider, the point has no value there. A firing without `oxygen_inlet` thus claims the highest inlet pressure that was likely, and not the lowest.
2. **There are two lists.** A test stand has conditions 1 to 6 and `site`. All that flies has one list, 7 to 26, and what a part doesn't touch stands where it asks nothing (8.2). No text has to say what kind it is. A kind of Procedure that needs a condition which isn't there adds it with all the fields above and the next number.
3. **A condition added later is empty in older points.** Such a point counts as if its part hadn't touched the new condition (8.2).
4. **Only what was taken in counts:** a kept test, or a part of a flight (1.2). A run in which a unit was lost keeps its point, for the page and for tested limits, but the point covers nothing.

**Which tests a point covers with** is PRE-M9: only clean ones, at most 32 for a block and a Procedure. The Bench's words "reaches 60% thrust" (BEN 2.6) compare the plan's point with those of all kept tests of this block in which no unit was lost.

## 6.7 The first day

The agency has a past when the campaign begins (GDD 6.4, BEN 5.9). The scenario that starts a campaign, in `packs/base/campaign`, writes it into the states as if it had been played:

| What | How it is written |
|---|---|
| Blocks | Engine block 1 and tank blocks 1 and 2, each with `decision/block-frozen` for every part, 2 October 1950 |
| Units | Engines number 1 to 10, oxygen tank number 1 and alcohol tank number 2, each with `ground-work/built` at quality level C |
| Six firings | On 17 and 24 November and 1, 8, 15 and 22 December 1950, engines 1 to 6 in this order, 30.0 s each, with the supplied plan. They are firings 1 to 6, so the player's first is number 7 |
| What they left | For each a row of a test with its point and its extremes, the events of start and stop with their observations, and the belief of BEN 5.9 |
| Engines 1 to 6 | `inspected`, then `scrapped` two days after their firing, with the finding "Taken apart. Nothing wrong found" |
| Engine 7 | `moved` to the stand on 30 December 1950 |
| The tanks | Filled six times, weighed |
| Certifications, Inquiries, Calls, failures | None |

- **The dates and the quality level are first figures.** The scenario file holds them, and the campaign document may change them.
- **The six firings aren't flown.** Their readings come from the hidden truth of this campaign's units by the rule for a static fire (PRE-M3), so two campaigns differ in them as they do in everything else. If a unit would have failed in its 30 s, the scenario takes the next draw for that unit, because this history says that none did.
- **Their pages say so:** "From before the campaign. Only the figures were kept." They have no traces, no recording and no "Why?". How far the six engines were worn wasn't written down either, so the band of `wear` has its full width on the first day (PRE-M3).
- **They certify nothing.** Their crews worked from paper, and no Procedure was captured, so there is none that could be certified. The first certified Procedure is the player's.

## 6.8 The page of Heritage at the Stand

One column for each family with its blocks, latest first. A block opens to its subsystems, one line each with the words of 6.2 and the tests behind it, then its tested limits (6.4), then its figures with their half-width over the tests (6.3), then its units. Everything on it is a link: a test to its page, a unit to its life, a block to the Bench.
