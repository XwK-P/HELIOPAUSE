# 12. Checks, needs and open points of the second half

Documents 8 to 11, and what they changed in the first half. [Document 7](07-checks-and-open-points.md) has the same for the Stand.

## 12.1 Checks

An id is never used twice. PRE-V12 checks where the region around a run ends and how a band widens beyond it, PRC-07 and the checks of the Procedures design say who may start a flight, and WLD-T2 checks that no plan or band knows the truth. They aren't repeated here.

"A log made by hand" is a file of rows of 3.4 with their observations, written for the test. It takes the place of a flight where only what is on record matters.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| REC-31 | The names that came with the second half, in the program against the tables: Calls 4 to 6, results 1 to 9, the fields of a run, words 6 and 7 of type 40, word 8 of type 44, quantities 301 to 326, conditions 22 to 26 | Each id and number is the one printed: 0 differences | 1.3, 2.1, 3.4, 3.9, 6.6 | Component test |
| REC-32 | The tables of documents 6, 8 and 10 against each other and against CAM 2.3, the two tables of the example in 8.3 and the ledger of 10.6: `checks/check_envelopes.py` | No line of its output begins with FAIL, and it ends with "All good." | The script | Component test |
| REC-33 | Inside, outside and its name: the example of 8.3, and 300 random sets of 1 to 40 runs with a plan each, with temperatures that are missing, and Sites, crews and limits that don't match | Inside or not, "shown up to" for each condition, the runs that are left of more than 32, and the sentences are those of the script: 0 differences. If each named condition is put back to the value of the run that gave the list, the plan is inside: every time | 8.3, PRE-M9 | Component test |
| REC-34 | The points and runs of a flight: the first flight as the Procedures design supplies it, flown whole, given up at 30 s, and with the sensor of the heat shield taken off, each in 3 campaigns | One entry of `runs` for each text that began, in order. Each condition has the value that 6.6 and 8.2 name for that text's own part, worked out from the log and the traces, to 0.1%. Each one without a reading is the mild edge of the band at the go, marked as not read. The text that was given up has its own result, and those before it have result 1 | 1.3, 6.6, 8.2 | Headless mission |
| REC-35 | Part by part: a flight of three texts, with a loss in none, in the second, and in the third 30 s after it began. Each once with the clock at 1x and once at 100x. Then the way back to the first gate | What the first text taught is taken in 60 s of campaign time after it has ended and the second has begun, or at a Commit Gate before that, at the same tick for both clocks. After an observed loss nothing more is. After the way back the World has the hash it had before that gate: 0 differences | 1.2, 1.5 | Headless mission |
| REC-36 | A text without an end: standing orders whose loop takes 7 days, and one of 90 days | The point is taken 30 and 90 days after they began, and they run on with an empty result. When the vehicle falls silent later, the result stays empty, the flight stays open and the point stays | 1.2 | Headless mission |
| REC-37 | The drawn region: the page of an Envelope with 1, 3 and 32 runs, for 6 pairs of conditions, sampled at 4,000 places each | Inside the drawn outline exactly where the rule says inside, but for places closer to it than 1 point. Each small dot is a run that covers nothing | 8.4 | Software graphics |
| REC-38 | The three stretches: 5 certified texts with their bands, one condition of each at the nine steps of the page. The program is asked the three questions of Procedures 11.6 for that condition moved alone, on the last day of the entry's window | The words under each step are "leaves without you" exactly where it would start the flight by itself, "with your signature" exactly where nothing but the Envelope stands in its way, and "only with you" everywhere else: 0 differences | 8.5. Procedures, 11 | Headless mission |
| REC-39 | Why so wide: 12 bands made by hand, each with one source that is wide, with two that hide each other, or with none that can be learned | The source named is the one whose exact value leaves the narrowest band, found by working the band out again with it fixed. A sentence stands there unasked exactly where everything that can be learned would at least halve the band or the band costs something. With two that hide each other it names both | 8.6 | Component test |
| REC-40 | After an update: a campaign with four certified texts opened with a model that moves no line by a digit, one line of one text by a third of its band, and one worst case past its limit | Nothing said. One line with old and new figures and a dotted outline, which go when that text has flown and its run was taken in. An alert, the entry held, and the certification still there. The pages of all older tests are the same to the letter | 8.7, GDD 14.3 | Headless mission |
| REC-41 | When a plan is new: a certified ascent planned again as it was, with the payload and every value of its texts 4% off, with a payload 10% heavier inside the Envelope, outside it, and after hardware surprises were turned off | 0 runs, 0 runs, its own runs in the background and done before it leaves, its own runs before the Commit, its own runs. The band shown for the second differs from that of its own runs by at most a tenth of its width | 8.8, PRE-M4, PRE-M7 | Headless mission |
| REC-42 | The Atlas says only what was read: 20 campaigns in pairs that have different worlds and are fed the same readings. Every page of the Atlas, before the first flight, after a satellite with a counter and after a probe past Jupiter | The text of both is the same to the letter: 0 differences. Before the first reading, the pages of all worlds have the same sheets and rows, but for the Earth's "Weather" and the second row where two explanations stand (9.2) | 9.1, 9.5, 1.6 | Headless mission |
| REC-43 | From a warning to a name: a satellite with a counter that crosses the belts for 3 days, the same with a counter that sticks high, and one without a counter | Warning, then value, then name with one line in the Chronicle, in this order and on the days that 9.5 gives. In the second the warning stands until the fault is known, and no name comes. In the third 0 lines | 9.5 | Headless mission |
| REC-44 | Ground that isn't modeled: the four cases of 9.7 on the Moon, a crew that lifts off again, a crew that dies there, and the first of them opened in a version that has the ground | Event, result, panel, Inquiry, unit and Chronicle are those of the table. The death has an Inquiry whose trace names the go past "Way home: none" and no text that names the surface as a cause. In the later version every old line is the same | 9.7 | Headless mission |
| REC-45 | Each fact of 10.4 from a log made by hand that meets its condition, from one that misses each part of it by a little, and, but for facts 3, 7 and 20, from one where it happened and no instrument read it. Facts 10, 16 and 21 to 23 also from readings that come while standing orders run on. For fact 23 a log with three thin regions before the edge | True, false, false: 0 differences for the 23. With the reading brought in later by a recovery, the third becomes true on that day. The facts in standing orders are true with their last reading, on the day it arrives. No thin region sets fact 23, and the edge does after 34 days | 10.3, 10.4 | Component test |
| REC-46 | Studies without history: the nine Studies of CAM 2.3, each asked for with its fact and without, then with every row of the history deleted, and after the way back to a gate before the fact | Open, not open with the lacking fact named, open, not open. An imported vehicle, a Scenario, the Simulator and Free Flight set 0 facts | 10.3, 10.4, CAM 1.3 | Headless mission |
| REC-47 | The end of Era I, from logs made by hand: one orbit and home, 359° at the start of the burn that brings it down with 70° more after it, an orbit with an engine of the vehicle burning in it, two halves with a lowest point of 99 km between, a crew that came home in another vehicle, one of three who died on the way down, one hurt, one flight not kept yet | Only the first, third, fifth and seventh end the era, each when the last person is recovered and the flights are kept. The bookmark is there in the same step and the clock runs on | 10.5, CAM 1.4 | Headless mission |
| REC-48 | The Chronicle of the weekly campaign from 1951 to the crossing, and a log made by hand with one event of each of the 18 kinds | Each kind has the line of 10.2, with the values of its row. 0 lines for what 10.2 leaves out, 0 flights and machines with two lines on one day that the table of 10.2 makes one, at most 60 lines in a year (first figure), and for every five years from its launch at least one of the Long Shot. A crossing whose report needs 17 hours has the day on which the report came | 10.1, 10.2 | Headless mission |
| REC-49 | The words: every text of the pack that belongs to documents 8 to 11, and every page and line made in REC-34 to REC-48 | None of the words of REC-14's first list, and none of: safe, successful, mission accomplished, historic, great, amazing, unfortunately, complete (of a page or a list), percent of anything covered, "of 365", "of 780", or an exclamation mark | GDD 5.4, 9.2. 10.1 | Component test |
| REC-50 | Silence, from flights with a transmitter that stops: one with a planned end, a probe on its standing orders, one behind the Moon as planned, one whose power had fallen for years, and one heard again after 41 days | Page and Chronicle are those of 10.7. 0 Inquiries. The first ends with result 7 and keeps itself, the second stays open. No text says why, but for the fourth | 1.2, 10.7 | Headless mission |
| REC-51 | The untended probe: the three copies of the Long Shot that CAM 2.9 has flown, and from logs made by hand one with a recorder and one without that cross the edge in silence and are found later | The lines of 10.7. The fact `edge-crossed` is true for the copies that were heard, false for the silent ones, and becomes true for the one with a recorder on the day it is found. 0 Inquiries, and 0 texts that say what somebody should have done | 10.7, CAM 2.9 | Headless mission |
| REC-52 | The Almanac against GDD appendix C.6, in a campaign on 3 October 1957, on 4 October 1957 and in 2030 | The rows are those of C.6 up to that day: 0 differences. Closed at first. No real flight is named on any other page of the campaign but that of document 11 and the credits. | 10.8, GDD 6.8 | Headless mission |
| REC-53 | How the page against the real world is made, from files made by hand in the form of `validation-cases.csv`, the register and `results.json`, with 40 cases of every state: one that got worse, one that passes for the first time, one that didn't run, one that only a design script has run, and a document without its paragraph "What we put in". | Each figure and each word is that of its source: 0 differences. The two that weren't run aren't on the page, and the build names them and the document. | 11.1 to 11.3 | Component test |
| REC-54 | What is drawn is what is read: the pages of an Envelope, the Atlas, a year of the Chronicle, the Almanac and document 11, in a window of 1280 by 720 points at once and twice the text size | Each sentence, name and figure equals what the headless program reads, and none is cut or covered: 0 differences. In a build for which no check was run, document 11's page has its one sentence | GDD 8.7 | Software graphics |
| REC-55 | How much is stored: the weekly campaign at its end | At most 32 points for each text and block, 16 lines of history for each quantity of the Atlas, 200 facts, 10,000 lines of the Chronicle, and together less than 1 MB in a closed save | 8.1, 9.2, 10.2. First figures | Headless mission |
| REC-56 | Sharing: an Article, a Procedure, a Scenario and a recording exported from a campaign and brought into another, the recording once with the Calls and once without | The files hold what 10.9 lists under "Carries" and nothing of what stands under "Doesn't carry", found by looking for each name, date and figure of the first campaign. No page of the recording shows a hidden limit of its units, though its file holds them. In the second campaign 0 facts, 0 points, 0 rows of tests and 0 bands have changed | 10.9, GDD 7.11 | Headless mission |
| REC-57 | Records that aren't a campaign's: a firing in Free Flight, a Scenario played and left, and a campaign begun from a bookmark that came with the game | Free Flight has its tests, bands and Inquiries on the next start, and no fact, Chronicle or ledger. The Scenario leaves nothing. The third has the first line of 10.8 and the facts of its past | 10.8 | Headless mission |
| REC-58 | The ledger: 500 random supply histories of a station and 500 of a colony, with deliveries that count, that don't, and that a player took over on the way | The first day of the period is that of the script: 0 differences. The line "Without …" on the Manifest has the figures that the same prediction gives once the deliveries of the period that don't count are taken out | 10.6 | Component test |

**Who has to make them pass:**

| Package | Checks | Because there |
|---|---|---|
| `seat/interfaces` | REC-31 | the names are written, before anybody uses them. The crossing of a height and the fields of a run are needed there first |
| `handover/interfaces` | REC-32 | nothing of the game is needed for it, and the next package builds on the rule |
| `handover/certify` | REC-33 | the rule is built |
| `handover/game` | REC-34, 35, 37 | a whole flight, its certification and the page of an Envelope meet |
| `orbit/belief` | REC-39 | bands first rest on what isn't known of a world |
| `orbit/workforce` | REC-45 | the first Studies ask for facts |
| `orbit/game` | REC-36, 41 | standing orders and the planner fly |
| `release/record` | REC-52, 53, 54 | the Almanac and the page against the real world are built, and all pages are drawn |
| `release/procedures` | REC-56 | files can be shared |
| `release/campaign` | REC-38, 40, 42, 43, 44, 46, 47, 50 | waivers, the Manifest, older versions, crews, worlds, Studies, the Scenarios, the Long Shot and the Record are all there |
| `release/headless` | REC-48, 49, 51, 55, 57 | the campaign runs from 1951 to the crossing, with the three copies, and every page has been made once |
| a later release | REC-58 | stations and colonies come with it. The script checks the rule until then |

REC-01 stays as it is. It counts the names of the first half, as the Stand freezes them, and those that came since are REC-31's. REC-45 at `orbit/workforce` needs logs made by hand for the facts that no flight of that stage can reach, which is what its words ask for.

**For the feel list:** whether the Chronicle of a whole campaign reads well after forty hours (GDD 10.4). Whether a player who sees "with your signature" under a scale knows what to do to get past it. Whether somebody who finds "nothing heard since" on the page of a probe looks for the reason.

## 12.2 The six decision tests (GDD 2.6)

| Question | Envelopes | The Atlas | The Chronicle | Against the real world |
|---|---|---|---|---|
| 1. Which noun? | Record | Record | Record | Record |
| 2. Prediction, Commit, finding out, hand-over | Hand-over | Prediction | Finding out, over decades | None. It is what the claim of the game rests on (GDD 10.6) |
| 3. Which place? | The Record. The map of two conditions may also lie on the Bench | The Record. Its bands are wherever a plan is | The Record | The Record, a leaf at the back |
| 4. Headless, and against what? | Yes. Against the rule in two classes of Python | Yes. Against pairs of worlds with the same readings | Yes, for what it says. How it reads, only a person can tell | Yes. It is made from the checks |
| 5. Help: work or outcome? | Not Help | Not Help | Not Help | Not Help |
| 6. Feel-review time | Part of the first hand-over | None | One reading of a whole campaign | None |

## 12.3 What was handed to this document, and where it is

| Asked by | What | Where |
|---|---|---|
| GDD 14.4 | The conditions an Envelope records for each kind of Procedure | 6.6, 8.2 |
| | How an Inquiry closes | 5.4 |
| | The validation page | 11 |
| | The voice of the Chronicle and of Inquiry reports | 10.1, and 5.7 |
| | How a band is shown that an update has worked out anew | 8.7 |
| CAM 06 | The exact condition of each capstone | 10.5 |
| | The ledger test for Eras III and IV | 10.6 |
| | The Long Shot's title as a first in the Chronicle | 10.4, fact 20 |
| | A named gap on every wide band | 8.6 |
| | An untended probe recorded as what it is | 10.7 |
| CAM 06, A3 | When a flight plan is new | 8.8 |
| CAM 4.5 | What the Record says of a world whose ground isn't modeled | 9.7 |
| 7.5, as first issued | A check for a silent flight. Whether Free Flight can be looked at from the campaign | REC-50. 10.8: no, but as a recording |
| Procedures | Whether two Sites count as one | 6.6: no |

## 12.4 What this half needs from others

**Procedures and the Console.** The five questions of its 11.2 and the order in which it asks them, which `verdict` stores (1.3). The rows of a waiver on record are 3.4's.

**The simulation.** Its team has agreed to conditions 22 to 26 with their scales, to the one list for all that flies, to Sites that are never one, and to the formula of 8.6, and takes them into PRE-M9. It writes the paragraph "What we put in" for each real flight (11.3).

**The technical design.** Its team has agreed to the fields of `runs`, the taking in of a part (1.2), the points with the limits as they flew (8.2), the table of facts in the World (10.3), the bands kept for each certification (8.7), result 8 and the words 6 and 7 of a contact, and takes them into its documents 04 and 05. New since then: result 9, for a run that new orders replaced, a row of history for each line of the Chronicle (10.2), and a line for all of this in its table of sizes, less than 1 MB.

**The interface direction.** The form of 8.5, a band over a scale with the stretch that has been shown and three stretches in words. An exception to its 4.5: outside the region of an Envelope the dots of the runs stand too, and those that cover nothing are of half the size (8.4). That its rows for ground that isn't modeled are final (its section 5).

**Sites, logistics and the Manifest.** [Its document](../sites/README.md) has answered all of it: the reserves of a station and a colony and what is life-critical there in 9.3, the entry of 10.6 in 9.2, and when a Commitment is made, kept, missed or dropped in 6.1 and 6.7.

**The simulation** fills three things into its list of cases for the page against the real world: the real flight a row belongs to, whether it is compared with a measurement or with an exact solution, and a figure for each tolerance (11.3).

**Crew.** The words after a death (10.7) are there. "Recovered alive" stays as CAM 2.6 has it. Who counts as living at a place comes with the first Site away from the Earth.

**The campaign.** That a crossing counts as detected, for the Long Shot and for the last capstone, once it has been read for 34 days or the density has changed (10.4), so that the Chronicle doesn't answer the Call at a false edge. The Scenario that starts from the game's own bookmark carries its facts and its Chronicle (10.8).

**The work packages.** `seat/interfaces` waits for this document, and `release/campaign` for `release/saves`, which REC-40 and REC-44 need. `release/record` writes the lines of 10.2, 10.4 and 10.5 and the rows of the Almanac, each with its source. The page of an Envelope is needed at the Handover. The Earth's page of the Atlas and the first lines of the Chronicle are needed at Orbit and return, where the first two hours of a campaign lead to them ([teaching, 7.4 and 7.6](../teaching/07-the-first-two-hours.md)).

## 12.5 Decided here, and easy to change

- **"Wide" means that what can be learned would halve the band** (8.6). If players see too many such sentences or too few, the half is the number to move.
- **A part of a flight is taken in after a minute** (1.2), as a kept result is.
- **Facts are only what a Study, a capstone or a line needs.** A table of all firsts would have become the list of trophies that the GDD doesn't want.
- **The Chronicle has no line for a clean routine flight.** A year has one for each kind, at its end.
- **The Almanac runs up to today** and doesn't show what is still to come in the real history.
- **Free Flight can't be opened from a campaign.** The other way would need two Records open at once.
- **Fact 3, `handed-over`, and fact 15, `left-by-itself`,** are the only facts about the program doing something alone. Each comes once.

## 12.6 Open points

- **How often a line about the Long Shot comes.** Every five years at least (10.2). Whoever reads the Chronicle of the weekly campaign decides whether that is too rare.
- **What a crew far from home knows** of the Atlas and the Chronicle (9.3), when light needs hours. It waits for the document on Crew and for release 2.
- **Names in other languages,** as in 7.5. A Chronicle keeps the names of its day and is filled in the reader's language, so its templates need the same forms.
- **How conditions of later kinds are measured** (8.2, the second table).
