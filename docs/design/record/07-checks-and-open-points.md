# 7. Checks, needs and open points

## 7.1 Checks

An id is never used twice. PRE-V13 to V17 and V20 already check the log, the walk, the statements and the Last Good Moment against their own mathematics, BEN-18 and BEN-19 fly the ways to break an engine, and SAV-23, 24, 27 and 28 check rewinds and recordings. They aren't repeated here. "The fifteen ways" are the rows of BEN 5.6, in the order of our script.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| REC-01 | The names in the program against 2.1, 3.2 to 3.4, 3.8 and 6.6: 2 quantities of a Call, 7 kinds of observation, 7 severities, 45 types with their words, 85 failures, 20 conditions | Each id and number is the one printed: 0 differences, and 0 names that aren't in a table | 2.1, 3.2 to 3.4, 3.8, 6.6 | Component test |
| REC-02 | The tables of this folder against each other, against documents 10 and 15 and against BEN 5.6: `checks/check_traces.py` | Every line of its output says pass | The script | Component test |
| REC-03 | Links: every link written in the fifteen ways, each in 5 campaigns, and in 200 seeded firings with orders by hand | 0 links with a parent type that 3.5 doesn't allow for the child, and 0 parents with an id that isn't smaller than the child's | 3.5 | Headless mission |
| REC-04 | States: the same firings. Every row that starts a state of 3.6, and every row that ends one | Never two open states of one kind on one part. When the test has ended, 0 are open but failed parts, controls and an empty tank. Every end row links to its start row | 3.6 | Headless mission |
| REC-05 | The trace as printed: the fifteen ways after `inspect`, with the supplied sensors, in 1 campaign each | The events, their order, their sentences and their observers are those of the first table of 4.11, but for the numbers in braces, and but for branches that have a share of a tenth or more and say so | 4.11, PRE-M11 | Headless mission |
| REC-06 | A missing sensor: the 8 rows of the second table of 4.11, in 1 campaign each | Each box says "Unknown beyond this point", its first list is the one printed, and its second list holds the events printed: 0 differences | 4.11 | Headless mission |
| REC-07 | Nothing nobody saw: 100 seeded firings that fail, with 0 to 10 sensors taken off at random, each read as the player can read it: page, trace, Inquiry, Heritage, units, before and after `inspect`. For each a second log in which every hidden number and every event without an observation is changed | The text read from both logs is the same to the letter: 0 differences | GDD 5.10, 3.2 | Headless mission |
| REC-08 | Before the result is kept: the fifteen ways, read at the moment the panel opens | The free part is there where 4.2 gives one, with the part and the moment of 4.11's events, to 0.1 s. 0 links of the chain, 0 Inquiries, 0 bands and 0 lines of Heritage have changed since the gate | GDD 5.9. 1.2, 4.1 | Headless mission |
| REC-09 | When a result is kept: a firing without a loss at 1x, the same with the clock asked for 2x five seconds after the end, and one with a loss left alone | Kept 60 s after the end, kept at that request, and not kept after an hour of real time, in which the campaign clock hasn't moved | 1.2 | Headless mission |
| REC-10 | The words of the choice: the plan of 70 s, then keep. In a copy, 2 jobs, 1 further firing and 3 Commits later, back to the first gate | The words are those of 1.2. The numbers named are those of the rows that are gone afterward: 0 differences | 1.2, GDD 5.9 | Headless mission |
| REC-11 | What a rewind takes: the state of the World at a gate, and after a failed firing, its Inquiry, a sensor fitted and the way back | Both have the same hash. The drafts begun in between are still there: 3 of 3 | 1.5, GDD 5.9 | Headless mission |
| REC-12 | The default Call: the supplied plan and the first five plans of BEN 5.6 | "Runs at" is shown first for the supplied plan and "Stops after" for the five. Each default is the measure of 2.1 on the predicted trace as drawn, within 0.1% or 0.05 s | 2.2 | Headless mission |
| REC-13 | A Call changes nothing: 20 firings, each with the Call left alone, and moved by a tenth | The campaigns differ in their Call rows and in the event of the gate's command alone: 0 other differences | GDD 5.4. 2.5 | Headless mission |
| REC-14 | Nothing is said of a Call: the texts that belong to one, for gaps of 0, half a band and ten bands. Then every text of the pack and every sentence of the reports made in REC-05 to REC-08 | The first three differ in figures alone. In all of them 0 words of a list that the test keeps: chance, probability, reliability, score, grade, rating, rank, streak, correct, wrong, success rate, well done, blame, fault of | GDD 2.4, 5.4. 1.6 | Component test |
| REC-15 | The Last Good Moment of the ways with a loss, each in 1 campaign: the time, and the same firing stopped by the Procedure's own ending 0.05 s before it and 0.1 s after it | Stopped before, no unit is lost. Stopped after, one is. Where the moment is the gate, a no-go saves it | PRE-M12: found to 0.05 s | Headless mission |
| REC-16 | The time to act: the same firings | The sentence of 4.7 is the one that belongs to the time between first sign and Last Good Moment, with 1.0 s and 0.05 s as its limits. All three sentences occur | 4.7 | Headless mission |
| REC-17 | Causes and references: the plan of 70 s, the plan of 800 kg and 45 s, and the wall of steel | The first and third have one origin with "Without this, it would not have happened, and this alone was enough." The second has two, and its words are those that the four runs with and without each give by PRE-M11's rule | 4.8 | Headless mission |
| REC-18 | Inquiries open and join: the fifteen ways, and the plan of 70 s twice | 1 opens for each way with a loss and 0 for the others. The second firing at 70 s joins the first Inquiry, which then names 2 tests | 5.1 | Headless mission |
| REC-19 | Inquiries close: after 70 s, a sensor fitted, the same plan Commited again, then the plan of 30 s. After the wall of steel, a unit with the nickel wall. After the wall of steel, a signature. Then 70 s once more | Open, open, closed by the plan. Closed by the design. Closed by signature. The last opens a new Inquiry that names the first one | 5.4, 5.5 | Headless mission |
| REC-20 | What is covered: a failed pump of block 1, with three more blocks: another nozzle, other pumps, and one more sensor | Covered are block 1, the one with the other nozzle and the one with the sensor. Every Commit on them can be made, and carries the line of 5.3 | 5.3 | Headless mission |
| REC-21 | Is it proven: 12 engines. The supplied one, the same with 17, 20 and 30 bar, with an area ratio of 8, a copper wall, baffles, the light build and one more sensor, a block that was built and never fired, a draft equal to it, and a block whose pumps burst | Answer, block, counts and words are those of 6.2: 12 of 12 | 6.2, BEN 1.5 | Component test |
| REC-22 | Tested limits: 30 s, then 70 s with the supplied sensors, then in a copy without `pump_speed` | `pump-speed` holds the highest reading of the first firing, and has failed at the highest reading before the burst of the second, each to the last digit shown. In the copy both marks are empty | 6.4 | Headless mission |
| REC-23 | The life of number 7 after: the first firing, a second at 30 s, a sensor fitted, a third at 70 s, `inspect` | The page has the lines of 6.5 in the order of their dates, one for each act and none for anything else, and its rated life used is 0.2 for each start and 1/2,000 for each second at full thrust, to 0.001 | 6.5, PRP-M11 | Headless mission |
| REC-24 | The first day, in 20 campaigns | Blocks, units, dates, certifications and Inquiries are those of 6.7. The bands are those of BEN 5.9 to 0.02 percentage points. 0 of the six firings has a trace or a "Why?" | 6.7, BEN 5.9 | Headless mission |
| REC-25 | Conditions reached: the supplied plan, throttle 0.90, 1.07, mixture trim 0.05 and oxygen tank at 2.0 bar, then the first without `oxygen_inlet` | Each of the 6 conditions is the figure of 6.6 taken from the readings, to 0.1%. Without the reading, `oxygen-inlet` is the upper edge of the band shown at the go | 6.6 | Headless mission |
| REC-26 | What is drawn is what is read: every sentence, name and figure on the drawn pages of a test, an Inquiry, a unit and Heritage, for the first table of 4.11 | Each equals what the headless program reads: 0 differences | 4.10 | Software graphics |
| REC-27 | In view: the page of the plan of 70 s in a window of 1280 by 720 points, at once and twice the text size | The outcome stays in view while the chain scrolls. Each link's sentence, its observer and the strip of the selected one are whole: 0 cut or covered | 4.10, GDD 8.7 | Software graphics |
| REC-28 | How much is stored: the supplied firing, and the fifteen ways | At most 100 events for the first and 200 for each of the others, with their observations | 3.7: 44, and about 20 more. Twice that and more is a mistake in what is logged | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/interfaces` | REC-01, 02 |
| `stand/why` | REC-03, 04, 07, 15, 16, 17 |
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

- **Who writes the rule that certifies:** we propose that the Procedures document does, with GDD 5.11 and PRE-M6, and that the Record stores what it needs (1.3) and shows what came of it. The conditions stay here (6.6).
- **A line for the Call in a gate.** The language has none yet. We need: the quantity, or two with the rule which is shown first. Without the line, the gate has no Call.
- **The Procedure's own ending,** as a name that can be run from any moment. The Last Good Moment tries it (4.7).
- **Gates, overrides, aborts and alerts** as events 33, 32 and 34 with the words of 3.4, and one row for each limit that was past.
- **What stops the clock when an inspection ends,** if the player wants that: the Watch Bill.
- **Version of a Procedure:** each line needs an id that lives as long as the version, because `detail` names it (3.2).

**Articles and the Bench**

- **A noun phrase for each control,** such as "the oxygen tank's vent", in the text of the family (4.6).
- **The two marks of 6.4** may be drawn on the bars of the Margin Sheet. That is the Bench's choice.
- **The line of 5.3 and the closing line of 5.4** beside the Commit that builds or fires.

**The interface direction**

- **The panel after a test** (1.2) and **the box of a gap** (4.5) for its list of forms, and the rule that the first has no Commit in it: keeping a result isn't a Commit.

**The simulation**

- The two new fields, the kinds of limit, the severity, the observation's numbers, the worst value in the end row and the wider replica test (3.2 to 3.6, 4.5). The team has agreed and takes them into document 15.
- **The name of a mechanism** is shown later than PRE-M10 says: only once the part is inspected or the crossing is shown (4.4).

**The technical design**

- `test` for its table `flight`, with the fields of 1.3. `call` and `inquiry` as in 2.6 and 5.6.
- The list of names (3.2) as part of the log and of the hash.

**The Crew document:** what 5.3 and 5.7 leave to it.

**The campaign:** the history of 6.7, whose dates and quality level are ours until it has its own.

**The work packages**

- `stand/content` writes the sentences of 4.6, the names and sentences of 3.8 as far as the Stand uses them, the words of 1.2 and 5.7, the noun phrases of the controls, and the history of 6.7.
- `stand/why-view` draws the four pages of 1.1 that the Stand has. Its row in the plan names the trace and the Inquiry, and not yet the pages of units and Heritage.
- `stand/why` flies the statements of 4.8 and the times of 4.7. Replica tests, corrective work and "Rehearse from here" are later.

## 7.4 Decided here, and easy to change

- The chain opens one link at a time (4.3). If players only ever press "Show the whole chain", that becomes the usual way.
- A person needs 1.0 s (4.7), a test ends 10 s after the last thing happened, a result is kept after a minute (1.2), a state is over after 1 s (3.6).
- An Inquiry closes by itself with the next Commit that changes the cause (5.4). The other way would be to make the player close each by hand, which is a task and not a decision.
- Fitting a sensor doesn't close an Inquiry.

## 7.5 Open points

- **Free Flight** has a Record of its own (CAM 2.13). Whether its firings can be looked at from the campaign is for the second half.
- **A flight's columns of 4.4 and rows of 4.5** are written stage by stage. The first are due with the Seat.
- **How long an Inquiry into a flight takes.** Document 10 gives weeks for each kind of evidence. At the Stand the two jobs of the stand's crew take their place. The Sites and Crew documents share the answer.
- **Names in other languages.** Sentences are filled from values, so a language that bends its nouns needs more than one form of each name. The text pack should allow that from the start.
