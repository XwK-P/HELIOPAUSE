# 7. Checks, needs and open points

## 7.1 Checks

An id is never used twice. PRE-V13 to V17 and V20 already check the log, the walk, the statements and the Last Good Moment against their own mathematics, BEN-18 and BEN-19 fly the ways to break an engine, and SAV-23, 24, 27 and 28 check rewinds and recordings. They aren't repeated here. "The fifteen ways" are the rows of BEN 5.6, in the order of our script.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| REC-01 | The names in the program against 2.1, 3.2 to 3.5, 3.8, 3.9 and 6.6: 3 quantities of a Call, 7 kinds of observation, 7 severities, 45 types with their words, 6 kinds of link, 85 failures, 81 quantities, 21 conditions | Each id and number is the one printed: 0 differences, and 0 names that aren't in a table | 2.1, 3.2 to 3.5, 3.8, 3.9, 6.6 | Component test |
| REC-02 | The tables of this folder against each other, against documents 10 and 15 and against BEN 5.6: `checks/check_traces.py` | Every line of its output says pass | The script | Component test |
| REC-03 | Links: every link written in the fifteen ways, each in 5 campaigns, and in 200 seeded firings with orders by hand | 0 links with a parent type that 3.5 doesn't allow for the child, 0 of the kind `ends` that don't join the two rows of one state, and 0 parents with an id that isn't smaller than the child's | 3.5 | Headless mission |
| REC-04 | States: the same firings. Every row that starts a state of 3.6, and every row that ends one | Never two open states with the same object, type, component and quantity. When the test has ended, 0 are open but those that 3.6 lets stay. Every end row has a link `ends` to its start row | 3.6 | Headless mission |
| REC-05 | The trace as printed: the fifteen ways after `inspect`, with the supplied sensors, in 5 campaigns each | The events, their order, their sentences and their observers are those of the first table of 4.11, but for the numbers in braces and for what 4.11 lists under "What may differ" | 4.11, PRE-M11 | Headless mission |
| REC-06 | A missing sensor: the 6 rows of the second table of 4.11 and the two points under it, in 1 campaign each | Each box says "Unknown beyond this point", its first list is the one printed, and its second list holds the events printed: 0 differences. In the first of the two points no trace is shown and the line of 1.2 is, in the second the trace starts where it says | 4.11 | Headless mission |
| REC-07 | Nothing nobody saw: 100 seeded firings that fail, with 0 to 10 sensors taken off at random, each read as the player can read it: page, trace, Inquiry, Heritage, units, before and after `inspect`, and the moments at which the panel and each page come. For each a second log in which every event without an observation is replaced by another possible cause of 4.5 with the same share, and every number that nobody read by another. The units have 0 to 3 earlier firings each, some with a chug that was seen. For each gap also a log for each entry of its second list, and for each limit seen in an earlier firing, in which that one and no other lies behind the gap | The text read from all logs of a firing is the same to the letter, and it comes at the same moments: 0 differences | GDD 5.10. 1.6, 3.2 | Headless mission |
| REC-08 | Before the result is kept: the fifteen ways, read at the moment the panel opens, and once more after `inspect` in a copy where the result was kept | The free part is there where 4.2 gives one, with its part, and its moment to 0.1 s, and the inspection changes neither. Before keeping, 0 links of the chain are shown, and 0 Inquiries, 0 bands and 0 lines of Heritage have changed since the gate | GDD 5.9. 1.2, 4.1, 4.2 | Headless mission |
| REC-09 | When a result is kept: a firing without a loss at 1x, the same with the clock asked for 2x five seconds after the end, the same with the clock at 10x from before its end, and one with a loss left alone | Kept 60 s of campaign time after the end was seen, kept at that request, kept by the World after 60 s without a command, and not kept after an hour of real time, in which the campaign clock hasn't moved | 1.2 | Headless mission |
| REC-10 | The words of the choice: the plan of 70 s. During the count a unit is ordered and a sensor fitted to number 8. After the loss: keep, and in two copies back to each of the two gates | The words are those of 1.2. For the first gate they name 2 jobs and 2 Commits, for the second none, and these are the rows that are gone afterward: 0 differences | 1.2, GDD 5.9 | Headless mission |
| REC-11 | What a rewind takes: with an Inquiry open that the plan answers, the state of the World just before the first go. Then the count, a sensor fitted to another unit, a firing that fails, three drafts begun, and the way back to that gate | Both states have the same hash, and the Inquiry is open. The drafts are still there: 3 of 3 | 1.5, 5.4, GDD 5.9 | Headless mission |
| REC-12 | The default Call: the supplied plan and the first five plans of BEN 5.6 | "Runs at" is shown first for the supplied plan, for throttle 0.70 and for the oxygen tank at 1.05 bar, and "Stops after" for the other three. Each default is the measure of 2.1 on the predicted trace as drawn, within 0.1% or 0.05 s | 2.2 | Headless mission |
| REC-13 | A Call changes nothing: 20 firings, each with the Call left alone, and moved by a tenth | The campaigns differ in the rows of the Call and in the event of the gate's command alone: 0 other differences | GDD 5.4. 2.5 | Headless mission |
| REC-14 | Nothing is said of a Call: the texts that belong to one, for gaps of 0, half a band and ten bands. Then every text of the pack and every sentence of the reports made in REC-05 to REC-08 | The first three differ in figures alone. In no text a word of a first list that the test keeps: chance, probability, reliability, score, grade, rating, rank, streak, success rate. In the texts of Calls and of what people did, none of a second: correct, wrong, mistake, well done, blame, fault of | GDD 2.4, 5.4. 1.6 | Component test |
| REC-15 | The Last Good Moment of the ways with a loss, each in 1 campaign: the time, and the same firing stopped by the Procedure's own ending 0.05 s before it and 0.1 s after it | Stopped before, no unit is lost. Stopped after, one is. Where the moment is the gate, a no-go saves it | PRE-M12: found to 0.05 s | Headless mission |
| REC-16 | The time to act: the same firings, and five logs made by hand with 1.00, 0.99, 0.05, 0.04 and −1.00 s between first sign and Last Good Moment, each with and without a line past its limit at the gate | The sentences are those of 4.7. "The plan showed this" stands where a line on the shown chain was past its limit at a gate, and nowhere else | 4.7 | Headless mission |
| REC-17 | Shares, causes and references: the plan of 70 s, the plan of 800 kg and 45 s, the wall of steel, and two logs made by hand of a bearing that was to last 2.9 rated lives and gave up after 8 and after 16 firings | The first and third have one origin with "Without this, it would not have happened, and this alone was enough." The second has two, and its words are those that the four runs with and without each give by PRE-M11's rule. The bearing of 8 firings has shares of 59% for earlier use and 41% for the build, each to 1%, the one of 16 shows earlier use alone | 4.8 | Headless mission |
| REC-18 | Inquiries open and join: the fifteen ways. Then the plan of 70 s, the same with an engine without `pump_speed`, and a feed valve shut by hand after 10 s | 1 opens for each way with a loss and 0 for the others. The second firing at 70 s joins the first Inquiry, which then names 2 tests. The third, whose trace is whole and has another origin, opens one of its own | 5.1 | Headless mission |
| REC-19 | Inquiries close: after 70 s, a sensor fitted, the same plan Commited again, then the plan of 30 s. After the wall of steel, number 8 with its nickel wall. After a feed valve shut by hand, the supplied Procedure. After the wall of steel, a signature. After 70 s with an engine without `pump_speed`, the plan of 45 s. Then 70 s once more. All of it again with every row of the history deleted before each Commit | Open, open, closed by the plan. Closed by the design. Closed by the plan. Closed by signature. Closed by the plan, with its cause unknown. The last opens a new Inquiry that names the first one. Without the history the same Inquiries open and close, each in the same way: 0 differences | 5.4, 5.5 | Headless mission |
| REC-20 | What is covered: a failed pump of block 1, with three more blocks: another nozzle, other pumps, and one more sensor | Covered are block 1, the one with the other nozzle and the one with the sensor. Every Commit on them can be made, and carries the line of 5.3 | 5.3 | Headless mission |
| REC-21 | Is it proven: 12 engines. The supplied one, the same with 17, 20 and 30 bar, with an area ratio of 8, a copper wall, baffles, the light build and one more sensor, a block that was built and never fired, a draft equal to it, and a block whose pumps burst | Answer, block, counts and words are those of 6.2: 12 of 12 | 6.2, BEN 1.5 | Component test |
| REC-22 | Tested limits: 30 s, then 70 s with the supplied sensors, then in a copy without `pump_speed` | `pump-speed` holds the highest reading of the first firing, and has failed at the highest reading before the burst of the second, each to the last digit shown. In the copy both marks are empty | 6.4 | Headless mission |
| REC-23 | The life of number 7 after: firing 7, a second at 30 s, a sensor fitted, a third at 70 s, `inspect` | The page has the lines of 6.5 in the order of their dates, one for each act and none for anything else, and its rated life used is 0.2 for each start and 1/2,000 for each measured second at throttle 1.00, to 0.001 | 6.5, 1.3, PRP-M11 | Headless mission |
| REC-24 | The first day, in 20 campaigns | Blocks, units, dates, certifications and Inquiries are those of 6.7, and the player's first firing is number 7. The bands are those of BEN 5.9 to 0.02 percentage points. 0 of the six firings before it has a trace or a "Why?" | 6.7, BEN 5.9 | Headless mission |
| REC-25 | Conditions reached: the supplied plan, throttle 0.90, 1.07, mixture trim 0.05 and oxygen tank at 2.0 bar, then the first without `oxygen_inlet` | Each of the 6 conditions is the figure of 6.6 taken from the readings, to 0.1%. Without the reading, `oxygen-inlet` is the upper edge of the band shown at the go | 6.6 | Headless mission |
| REC-26 | What is drawn is what is read: every sentence, name and figure on the drawn pages of a test, an Inquiry, a unit and Heritage, for the first table of 4.11 | Each equals what the headless program reads: 0 differences | 4.10 | Software graphics |
| REC-27 | In view: the page of the plan of 70 s in a window of 1280 by 720 points, at once and twice the text size | The outcome stays in view while the chain scrolls. Each link's sentence, its observer and the strip of the selected one are whole: 0 cut or covered | 4.10, GDD 8.7 | Software graphics |
| REC-28 | How much is stored: the supplied firing, and the fifteen ways | At most 100 events for the first and 200 for each of the others, with their observations | 3.7: 44, and about 20 more. Twice that and more is a mistake in what is logged | Headless mission |
| REC-29 | A good firing is one: the supplied plan with 20 engines, each also with mixture trim 0.05 | 0 rows of `engine-limit`, `tank-pressure` and `ran-out`, though every start and every stop passes the chugging limit and shakes the nozzle. No outcome, unless a chamber rang | 3.4, 4.2. PRP-M3 | Headless mission |
| REC-30 | A stop by a rule: the igniter 0.06 s late, with a chamber that holds the spike, and the supplied plan with one of the two sensors of `chamber_pc` replaced by one that sticks high after 5 s, with the rule set to act on one sensor alone | In both the outcome is the stop, then the rule, then the reading that passed. After it the first goes on to the spike and the igniter. The second goes on to the failed sensor if its neighbor showed it by then, and otherwise has a gap | 3.5, 4.3, 4.5 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/interfaces` | REC-01, 02 |
| `stand/why` | REC-03, 04, 07, 15, 16, 17, 29, 30 |
| `stand/bands` | REC-12, 21, 24, 25 |
| `stand/content` | REC-14 |
| `stand/saves` | REC-11 |
| `stand/why-view` | REC-26, 27 |
| `stand/game` | REC-05, 06, 08, 09, 10, 13, 18, 19, 20, 22, 23, 28 |

`stand/game` has the largest share because only there a Bench, a clock, a Procedure and an engine meet. A package before it can pass a check in part with a log made by hand, and should.

What a machine can't measure is on the feel list: whether a player who has read the trace can say in their own words why the engine broke, and whether the gap makes them want to fit the sensor.

## 7.2 The six decision tests (GDD 2.6)

| Question | The Why trace | The Inquiry | The Call |
|---|---|---|---|
| 1. Which noun? | Record | Record | Record |
| 2. Prediction, Commit, finding out, hand-over | Finding out | It turns finding out into the next Commit | Prediction |
| 3. Which place? | The Record, with its first line on the Console | The Record, with one line beside a Commit | The Console |
| 4. Headless, and against what? | Yes. Against three real accidents (document 15, section 8), and against chains we wrote down before the engine existed | Yes. Against GDD 7.6. How real boards close is in document 10's sources | Yes. No outside reference: it is a number the player gave |
| 5. Help: work or outcome? | Not Help. "Show the whole chain" saves clicks and changes nothing | Not Help | Not Help |
| 6. Feel-review time | One moment: the first explained failure, and what the player does next | None | The same moment, one minute earlier |

## 7.3 What this document needs from others

**Procedures and the Console**

- **The rule that certifies** is that document's, with GDD 5.11 and PRE-M6: when a test is clean, what it certifies, what clears that, waivers and firsts. It reads the row of the test (1.3), the events of its gates and the belief. The conditions, the points, the shape of an Envelope and the pages that show what came of it stay here (6.6).
- **A line for the Call in a gate.** The language has none yet. We need the quantity, or two with the rule which is shown first. Without the line the gate has `next-gate-after` (2.1).
- **The Commit that starts a count is a gate** like the one at its end: event 33, a copy to go back to, a no-go (1.2).
- **The Procedure's own ending,** as a name that can be run from any moment. The Last Good Moment tries it (4.7).
- **Gates, overrides, aborts, alerts and orders by a rule** as events 33, 32 and 34 with the words of 3.4, one row for each limit that was past, and one row 42 `past-rule` for the reading that a rule acted on.
- **What stops the clock when an inspection ends,** if the player wants that: the Watch Bill.
- **Version of a Procedure:** each line needs an id that lives as long as the version, because `detail` names it (3.2).
- **When two Sites count as one** for a certified Procedure (6.6, condition 21).

**Articles and the Bench**

- **Phrases** for each state of each control and for each value of a design, in the text of the family (4.6).
- **BEN 5.6 says that a tank that runs out early has two causes,** its load and the duration. By 4.8 a load at its default has no share, so the plan of 70 s has one.
- **The two marks of 6.4** may be drawn on the bars of the Margin Sheet. That is the Bench's choice.
- **Lines beside a Commit:** that of 5.3 and the closing line of 5.4. And the line of 1.2 that a result waits to be kept.

**The interface direction**

- **The panel after a test** (1.2) and **the box of a gap** (4.5) for its list of forms, and the rule that the first has no Commit in it: keeping a result isn't a Commit.

**The simulation.** Its team agreed to the fields, the kinds of limit, the severity, the observations and the wider replica test, and takes them into document 15. New since then:

- The link `ends`, and the words `by-rule` of type 2 and `past-rule` of type 42 (3.4, 3.5).
- Type 10 holds the load at which the part gave way and the load it is rated for, in the unit of its line and not as shares (3.4).
- No crossing of four lines is logged during a start or after a stop order, and flame-out has no row (3.4).
- Shares are measured against the references of 4.8 and not against the plan. For wear the reference ends at the limit of the line.
- The readings that show an event, and from when on (4.4).
- The outcomes and the free part (4.2), and the name of a mechanism, which is shown later than PRE-M10 says (4.4).
- Condition 21, `site`, in PRE-M9.

It has agreed to these too, and they are on their way into document 15.

**The technical design** has taken in the three stores, the causes that stay in the World, the tables `test`, `call` and `inquiry`, the list of names and the moment at which a result counts as kept.

**The Crew document:** what 5.3 and 5.7 leave to it.

**The campaign:** the history of 6.7, whose dates and quality level are ours until it has its own.

**The work packages**

- `stand/content` writes the sentences of 4.6, the names and sentences of 3.8 as far as the Stand uses them, the words of 1.2 and 5.7, the phrases of controls and values, and the history of 6.7.
- `stand/why-view` draws the four pages of 1.1 that the Stand has.
- `stand/why` flies the statements of 4.8 and the times of 4.7. Replica tests, corrective work and "Rehearse from here" are later.

## 7.4 Decided here, and easy to change

- The chain opens one link at a time (4.3). If players only ever press "Show the whole chain", that becomes the usual way.
- A person needs 1.0 s (4.7), a test ends 10 s after the last thing happened, a result is kept after a minute (1.2), a state is over after 1 s (3.6).
- The thresholds at which a reading shows an event (4.4), and the two limits of a tank's pressure (3.4).
- An Inquiry closes by itself with the next Commit that changes a named cause (5.4). The other way would be to make the player close each by hand, which is a task and not a decision.
- Fitting a sensor doesn't close an Inquiry.

## 7.5 Open points

- **A silent flight** (1.2, 5.1) can't happen at the Stand. Its check comes with the second half.
- **Free Flight** has a Record of its own (CAM 2.13). Whether its firings can be looked at from the campaign is for the second half.
- **A flight's columns of 4.4 and rows of 4.5** are written stage by stage. The first are due with the Seat.
- **How long an Inquiry into a flight takes.** Document 10 gives weeks for each kind of evidence. At the Stand the two jobs of the stand's crew take their place. The Sites and Crew documents share the answer.
- **Names in other languages.** Sentences are filled from values, so a language that bends its nouns needs more than one form of each name. The text pack should allow that from the start.
