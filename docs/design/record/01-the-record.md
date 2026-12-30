# 1. The Record

The Record is the fourth of the four places (GDD 2.5). The player goes there to understand what happened, and the agency's knowledge lives there: what has been tested, how well it can be predicted, what failed and why.

This document says what gets into it, when, and what comes out again with a rewind. It is written for a campaign of decades. Where the Stand needs only a part, it says which.

One example runs through this folder. Engine number 7 of block 1 fires for 30 s in the first hour of 1 January 1951. All times here are UTC, and at the stand it is still the evening before ([design of Sites, 5.7](../sites/05-people-and-work.md#57-the-first-weeks)). That is firing 7, since six were made before the campaign (6.7). On 6 January the player fires it again with a plan of 70 s and the supplied load, and loses it after 59.1 s. That is firing 8.

## 1.1 What is in it

| Page | Holds | At the Stand |
|---|---|---|
| **Tests** | One page for each test and flight, latest first (1.4) | yes |
| **Heritage** | Each family, its blocks and their subsystems: what is proven, how far, and by what ([document 6](06-heritage.md)) | yes |
| **Units** | The life of each unit (6.5) | yes |
| **Inquiries** | Open ones first (5) | yes |
| **Envelopes** | Each certified Procedure and how far it has been shown to work ([document 8](08-envelopes.md)) | from the Handover on |
| **The Atlas** | What the agency has measured of worlds, the Sun and the weather ([document 9](09-the-atlas.md)) | the Earth's page from Orbit and return on, all from the first release |
| **The Chronicle** | The history of the program, by date, with its Almanac ([document 10](10-the-chronicle.md)) | its first lines from Orbit and return on, all from the first release |
| **Against the real world** | How the simulation compares with real flights and measurements ([document 11](11-against-the-real-world.md)) | from the first release |

**The game never moves the player to the Record.** After a test, the panel of 1.2 has a control "Open the page". An Inquiry, a certification or a new page puts one line into the frame, and nothing blinks or counts unread pages.

## 1.2 When a test ends, and when its result is kept

**A test begins at the go of its first Commit Gate** (event 33). For a firing that is the Commit that starts the count: it fixes the plan and books the days (BEN 5.4). The gate at the end of the count, which fires, is the second. A count that ends in a no-go at that second gate is a test too, and its page is short. The first gate knows no no-go: whoever doesn't want the test leaves it, and nothing is on record.

**A test has ended** when all of these are true:

- Its Procedure has run to its end or been left. After a no-go, the branch that drains the tanks counts.
- No engine runs.
- Nothing is *observed* to burn or leak. A leak that nobody saw doesn't delay the end, or the time of the panel would tell of it.
- 10 s have passed since the last observed event of this test with severity 1 or more, the last stop of an engine or the last step of the Procedure, whichever is latest.

A test that is stopped before the first statement of its Procedure has ended at once, because nothing was loaded and nothing ran. If something won't stop burning, the test has ended 60 s after the last engine stopped. A flight that has fallen silent has ended when its planned end and the time that light needs have passed without a report ([technical design 04, section 5](../../tech/04-saves-and-replay.md)). Its result is "contact lost". That is not an observed loss, so the World keeps it by itself like that of a good flight. **A silent flight with somebody aboard hasn't ended** while anybody aboard doesn't answer ([Crew, 5.2](../crew/05-when-someone-is-hurt-or-dies.md#52-what-the-agency-knows)). Until then there is no panel and no result, the clock runs, and the gates stay. The player can go back to one of them at any time, as during every flight (GDD 5.9). The 10 s and the 60 s are first figures. The 10 s are those after which the score may play again (audio direction). The end is an event 35 `test-ended`.

**Then one panel appears,** on the Console, or as an alert if the player is elsewhere:

| Part | Shows |
|---|---|
| The Call and what happened (2.4) | "Called 59.0 s. Stopped after 59.1 s. Gap +0.1 s." |
| The free part, if something was lost (4.1) | "Engine number 7, pumps. 59.1 s after the start." |
| What passed a limit, if nothing was lost and the outcome (4.2) has severity 1 or 2 | "The engine chugged from 0.9 s after the start." with the control "Why?", which works once the result is kept |
| Each line of the Margin Sheet that was past its limit at the go and that no sensor read | "The plan was past the limit of the oxygen pump's inlet. No sensor read whether it was passed." |
| What is lost and what it takes to go on | "Lost: engine number 7. The crew is busy until 10 January: 2.0 days to measure, 2.0 for the repair. Engines on hand: 8, 9 and 10." |
| Two controls | **Keep it** and **Go back**. After a firing on a stand, "Keep it" has the focus (GDD 5.9). After a flight neither has |

**After a death** this panel has the parts that the [document on the Crew, 5.5](../crew/05-when-someone-is-hurt-or-dies.md#55-the-panel-afterward), lists, and no others of the table above.

**"Go back" offers every gate of this test that is kept,** the last one first (GDD 5.9). For a firing these are two:

- "To the gate, before the start: 6 January, 23:23. The plan stands."
- "To the plan, before the count: 4 January, 09:10. The plan can be changed."

**What each choice does stands beside it,** in full and before it is chosen (GDD 5.9):

| Choice | Words |
|---|---|
| Keep it, nothing past a limit | "The Record keeps every reading and your Call. This firing can't be undone afterward." |
| Keep it, a limit passed and nothing lost | The same, and: "It then shows what led to it." |
| Keep it, something lost | "The Record keeps every reading, your Call and the loss of engine number 7, and shows what caused it as far as the readings go. An Inquiry opens. This firing can't be undone afterward." |
| Go back | "The campaign returns to {gate}, {date and time}. The Record loses this firing, its readings and your Call. Engine number 7 is whole again. Nothing about it is drawn anew. Drafts stay." If the clock ran on since that gate, a line follows for each kind of thing that goes: "Also undone: 2 jobs and 3 Commits." If the last firing was inspected since that gate, a line says so: "The crew inspects firing 7 once more, and finds the same." |

- **After a loss** (an outcome of severity 3 or more) the clock holds until the player chooses (technical design 04, section 5). The panel can't be closed before that ([Procedures, 5.2](../procedures/05-the-console.md#52-the-regions)). The Bench, the Record and the Manifest stay open to look at, and any act that would need the clock asks for the choice first.
- **Without an observed loss** the clock runs on, and the World keeps the result by itself when a minute of campaign time has passed since the end was seen (first figure). GDD 5.9 calls this letting the clock run on. The time left stands beside "Go back": "Kept by itself in 48 s, or when the clock is set faster."
- **Asking for a faster clock keeps the result too.** That is an act of the game's driver and not a rule of the World, which doesn't know how fast the clock runs: at the moment the player asks for more than 1x, the driver sends the command `keep` for each open result without a loss, and then runs faster. For a flight that ends while the clock already runs faster, nobody sends anything, and the minute decides ([technical design 04, section 5](../../tech/04-saves-and-replay.md)).
- **On the Bench,** as long as a result waits, one line says what it holds back: "3 bands will narrow when firing 7 is kept", with the control "Keep it" beside it.
- **The next count can't start before the result is kept,** with a loss or without one ([Procedures, 3.2](../procedures/03-commit-gates.md#32-the-starting-commit)). So on one stand two results never wait at once.
- **A delegated flight** follows the same rules. Its loss is an alert, and the panel opens from there.
- **With Permanence on,** or for a gate that the save no longer holds, that way back is absent. With none left, the words "can't be undone" go too.
- **The Record of an open test exists before its result is kept.** Its page can be read, with every trace. What waits for the choice is the chain (4.1), the Inquiry, the bands and Heritage.
- **In a flight that goes on after a loss,** the player may keep the loss before the flight has ended (4.1). That closes the way back to every gate of this flight up to then, and the choice says so.

**What keeping does,** in this order, in one step of the World:

1. The belief takes in the readings (PRE-M3). If a run was worse than a bad edge and nothing was lost, the band is widened just before (PRE-M6). The bands on the Bench narrow at that moment and not after `read_data`, which is work of the stand's crew and keeps it busy.
2. Each run in the row (1.3) gets its verdict: its Procedure is certified, or which of the five questions said no first (Procedures 11.2). At the Stand nothing is certified yet. If it was certified, its point goes to the Envelopes of its text and of its block. If only question 5 said no, because a hand had taken a control, it goes to that of the block alone (8.1).
3. The row of the test (1.3) is closed and becomes history. Heritage follows from it.
4. If something failed, an Inquiry opens or is joined (5.1).
5. The facts that this test shows for the first time are set (10.3), and the Chronicle gets its lines. The Stand has neither yet.
6. The gates of that test are given up.

**A flight that goes on is taken in part by part.** A crossing to the Moon lasts days and an escape probe flies for decades, and what the climb has taught shouldn't wait for them. A flight is one text after another, each with a run of its own in the row. When a run has ended, the next one has begun and no loss was observed, the World takes in that part by itself a minute of campaign time later. A Commit Gate of the next text, passed before the minute is over, does it at once.

- **Taking in a part** does the steps 1, 2 and 5 for it. The row stays open, and nothing of it is history yet. No panel comes, and one line says it: "The climb is on record. 5 bands narrowed."
- **In Heritage** (6.2, 6.4, 8.1) the flight counts as a kept test from then on, with what its parts have shown so far, and as one test however many parts it has. The chain of whatever passed a limit in that part can be opened too (4.1).
- **When the flight itself is kept,** steps 1 and 2 are done only for the runs that weren't taken in before. Step 5 then looks at the whole flight, because some facts need more than one run, and a fact that is set isn't set again.
- **The flight that is under way isn't touched by it.** It goes on with the belief that it was launched with, sharpened only by its own readings (PRE-M8). What a part has taught counts from the next plan on. Otherwise the readings of the climb would count twice in the same flight.
- **The gates stay.** The way back to each kept gate of the whole flight is open until the flight itself is kept (technical design 04, section 5). Going back takes along what the parts have taught, like everything since that gate.
- **A loss stops it.** Once a loss was observed, nothing more is taken in until the player has chosen, and the choice is about the whole flight. If they keep the loss and the flight goes on (4.1), every part that has ended is taken in then, and the later ones follow one by one as before. The row is closed when the flight itself is kept.
- **A text without an end,** such as a probe's standing orders, counts as ended for this rule when the first turn of its last `repeat every` is over, or 30 days after it began if that is later (first figure). Its point is taken then, and it runs on. Its result stays empty until something ends it.

## 1.3 The row of a test

One row for each test or flight. While the test runs, its row stands in the World and is filled as things happen, so that keeping needs no look back into the log. When its result is kept, it is written once to the history and never changed. In code the table is `test`. The game says "firing" for a test on a stand and "flight" for a flight.

| Field | Holds |
|---|---|
| `id` | Its number, counted up in the campaign |
| `kind` | `firing`, `flight`, or `ground` for a proof load, a leak test and the like |
| `flight-plan` | The number of the flight plan that this flight belongs to. Flights Committed as one plan share it. A firing has none |
| `runs` | One entry for each Procedure that ran, in the order in which they began, with the fields of the next table. A firing has one |
| `article` | The block of the assembly, and for each part its unit and that unit's block on that day |
| `gates` | The events of the gates it passed, the one that began it first |
| `began`, `started`, `ended`, `kept` | Four times. The second is the start command or liftoff, from which all times on the page are counted. It is empty if there was none, and the page then gives the time of day |
| `result` | 1 reached its end, 2 no-go, 3 stopped early by an order, 4 stopped early by a rule, 5 lost, 6 went on after a failure, 7 contact lost, 8 touched ground that the release doesn't model (9.7), 9 replaced by new orders. When 1 to 5 hold is in [Procedures, 3.8](../procedures/03-commit-gates.md#38-what-goes-on-record). 6 takes the place of 1 if an outcome of severity 2 or more stands in the row and the run reached its end all the same. For the whole test it is the result of the first run that didn't reach its end, and 1 or 6 if each did. A run with the result 9 doesn't count for it. With a unit lost (4.2) it is 5 |
| `outcomes` | The events of 4.2, the worst first, at most four |
| `free` | For each outcome the event of its free part (4.2), as it was when the test ended |
| `inquiry` | The Inquiry it opened or joined, or none |
| `used` | For each unit and each counter (life, fillings, starts): the rated amount this test took, which is the planned rate times the measured seconds (PRP-M11) |
| `charged` | Hours and days of its own jobs, also of those that the crew still has to do after it |
| `flags` | A first, flown by hand ([Procedures, 4.3](../procedures/04-running-a-test.md)), on an override (a row `go-past-limit` whose limit a gate set, and not a line of the Margin Sheet), pinned by the player, from before the campaign (6.7) |
| `recording` | The name of its full record, if it is kept (technical design 04, section 7) |
| `aboard` | For each seat the person, and at the end how they were, their dose and the highest load ([Crew, 7.2](../crew/07-building-it.md#72-rows-commands-and-events)). Empty without a crew |

**A run,** an entry of `runs`:

| Field | Holds |
|---|---|
| `procedure` | Id and version of the text, and every value it was given |
| `began`, `ended` | Two times. The end of one that runs on is empty |
| `result` | 1 to 9, as above, for this text alone |
| `by` | 1 the player started it, 2 the program under a certification, 3 the program with a waiver, and the event of the first control that a person or the Copilot took, if one did |
| `conditions` | For each condition of its kind (6.6): the value reached during its own part |
| `extremes` | For each line of the Margin Sheet: the worst value read during its own part, and the center and the bad edge that the last gate before that part showed. If the run passes a gate of its own on the way, the line has one entry for the stretch before it and one for the stretch after it, each with its own worst value and its own edges. The same for each comparison in the `needs` of a gate, with the reading at the go, and for each `limit` line of the text, with the worst reading of the run (GDD 5.11) |
| `verdict` | 0 certified, or the number of the question of Procedures 11.2 that said no first. Empty until the part is taken in, and always at the Stand |

A line or limit that no reading showed has its extreme empty. It isn't filled from the plan. A line that belongs to two runs, such as the wear of an engine that both use, stands in each with its own worst value.

**The next count may start while the crew still works on the last firing** (BEN 5.7), so two tests can overlap in the log. A job belongs to the test that booked it, and so does what it finds: the inspection of firing 7 stands on the page of firing 7, also when firing 8 has begun. Any other event belongs to the test that uses the hardware or runs the Procedure it is about.

- **A loss that only the inspection finds** changes nothing in the row of a kept test. The page says it below its head, with the date: "The inspection found the pumps of engine number 7 broken. Repair of the stand: 320 hours, 2.0 days." So the hours that such a loss adds stand on the page and not in `charged`, and the page also says if a `refit` falls away. In Heritage the unit counts as lost in that firing, and an Inquiry opens (5.1).
- **A count that such a finding ends** ([Procedures, 4.4](../procedures/04-running-a-test.md#44-stopping-the-test)) has a row like any test: result 4, nothing charged and no start. It has no Call, because that is locked at the go, and a text without a gate waits for the inspection before its count can start.

## 1.4 The page of a test

From top to bottom:

1. **The head:** what was tested, when, and how it ended, in one sentence. "Firing 8. Liquid engine, block 1, number 7. 6 January 1951, 23:24. Lost after 59.1 s."
2. **The Call** and its outcome (2.4).
3. **The strip of time,** with the start, the stop, each gate, each crossing, the Last Good Moment and the first sign.
4. **The Why trace,** one for each outcome (4). Its Inquiry stands beside it. Below it stands the line of 1.2 for each limit that the plan was past and no sensor read, or a page that says nothing would look as if the limit had held.
5. **What it taught:** the bands that narrowed, before and after, for this unit and for the next, and conditions reached for the first time. These are the numbers that the Bench listed before the firing (BEN 2.6), so the player can hold the promise against the result. From the Handover on also, for each Procedure that ran, its verdict with the first reason (Procedures 11.2). "Nothing new" is a possible entry. What the inspection finds can move bands once more, on the day it is done (PRE-M3), and stands below with its date. The wear of an engine that was taken apart stands there also when it was no finding, because it narrows a band: "Wear of engine 7: 0.20 rated lives read, 0.22 believed."
6. **The readings:** each trace with its Line, and the gap as a plot of its own (interface direction, 4.5). A reading that the agency refused says so: "Too far off to believe. Not taken into the bands."
7. **The orders:** each Procedure as it ran, with every order by hand and every lifted guard, and the caption log (audio direction).

## 1.5 What a rewind takes, and what it can't

A rewind to a gate restores the whole campaign as it was just before the go of that gate (GDD 5.9; technical design 04, section 5). The World of 3.1 is put back, and the history written since is taken off its end.

| Goes | Stays |
|---|---|
| Every event, link and observation since the gate | Drafts of designs and Procedures, also those begun since. A block first made since then is a draft again |
| Every row of a test, Call and Inquiry since then. An Inquiry that this very Commit closed (5.4) is open again | What is true and hidden: designs, units, people, weather |
| Narrower bands, conditions reached, tested limits, certifications, waivers | Files the player exported: recordings, shared designs and Procedures |
| What units used up since then, sensors fitted, units built, jobs done, hours and days | Settings, and bookmarks in files of their own |
| Entries of the Chronicle and the Atlas since then | What the player has seen |

- **The Record says nothing about it.** No page carries a mark that time was taken back, and nothing counts how often it was. The GDD calls a rewind ordinary play.
- **Notes and pins on pages that go, go with them.** The words of the choice say how many.
- **An exported recording of a test that no longer happened** opens as a replay with the line "Not in this campaign's Record".

## 1.6 What the Record never shows

These hold for every page, every report and every sentence of this folder.

- **No chance of success, no reliability figure, no grade, score, rank or streak** (GDD 2.4, 5.6, 8.1). Counts of tests are facts and may be shown: "7 firings by 7 units, 1 engine lost". A share worked out from them may not.
- **No hidden truth:** no life left of a unit, no list of flaws, no "true value" beside a reading.
- **Nothing nobody saw** (3.2), and nothing that tells it in another way: not the length of a wait, not an empty place, not the order of a list.
- **No blame.** A person's order is named as an order, with its step. The name of a Crew member stands with what they did and with what they saw, never as a cause (3.8, GDD 9.2).
- **No best move.** It names what would have shown more, what was changed and what can be opened. It never proposes a value.
