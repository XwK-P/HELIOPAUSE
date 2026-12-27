# 1. The Record

The Record is the fourth of the four places (GDD 2.5). The player goes there to understand what happened, and the agency's knowledge lives there: what has been tested, how well it can be predicted, what failed and why.

This document says what gets into it, when, and what comes out again with a rewind. It is written for a campaign of decades. Where the Stand needs only a part, it says which.

## 1.1 What is in it

| Page | Holds | At the Stand |
|---|---|---|
| **Tests** | One page for each test and flight, latest first (1.4) | yes |
| **Heritage** | Each family, its blocks and their subsystems: what is proven, how far, and by what ([document 6](06-heritage.md)) | yes |
| **Units** | The life of each unit (6.5) | yes |
| **Inquiries** | Open ones first (5) | yes |
| Envelopes | Each certified Procedure and where it may run | from the Seat on |
| The Atlas | What the agency has measured of worlds | from the Seat on |
| The Chronicle | The history of the program, by date | from the first release |
| The validation page | How the simulation compares with the real world | from the first release |

The last four are the second half of this design.

**The game never moves the player to the Record.** After a test, the panel of 1.2 has a control "Open the page". An Inquiry, a certification or a new page puts one line into the frame, and nothing blinks or counts unread pages.

## 1.2 When a test ends, and when its result is kept

**A test begins** at the go of the gate that starts it (event 33). A count that ends in a no-go is a test too, and its page is short.

**A test has ended** when its Procedure has run to its end or been left, no engine runs, nothing burns or leaks, and 10 s have passed since the last observed event of severity 1 or more or the last engine stopped, whichever is later. If something won't stop, it has ended 60 s after the last engine stopped. Both are first figures. The 10 s are those after which the score may play again (audio direction). The end is an event 35 `test-ended`.

**Then one panel appears,** on the Console, or as an alert if the player is elsewhere:

| Part | Shows |
|---|---|
| The Call and what happened (2.4) | "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar." |
| The free part, if something failed (4.1) | "Engine number 7, pumps. 59.1 s after the start." |
| What is lost and what it takes to go on | "Lost: engine number 7. The stand is closed for 2.0 days after the inspection. Engines on hand: 3." |
| Two controls | **Keep it** and **Go back**, with one line for each gate that can be gone back to. After a firing on a stand, "Keep it" has the focus (GDD 5.9). After a flight neither has |

**What each choice does stands beside it,** in full and before it is chosen (GDD 5.9):

| Choice | Words |
|---|---|
| Keep it, nothing failed | "The Record keeps every reading and your Call. This firing can't be undone afterward." |
| Keep it, something failed | "The Record keeps every reading, your Call and the loss of engine number 7, and shows what caused it as far as the readings go. An Inquiry opens. This firing can't be undone afterward." |
| Go back | "The campaign returns to {gate}, {date and time}. The Record loses this firing, its readings and your Call. Engine number 7 is whole again and has the same hidden faults. Drafts stay." If the clock ran on in between, a line follows for each kind of thing that goes: "Also undone: 2 jobs, 1 firing, 3 Commits." |

- **After a loss** (an outcome of severity 3 or more) the clock holds until the player chooses (technical design 04, section 5). Closing the panel is no choice. The Bench, the Record and the Manifest stay open to look at, and any act that would need the clock asks for the choice first.
- **Without a loss** the clock runs on. The result counts as kept when the player chooses so, when a minute of campaign time has passed (first figure), or when the clock is asked to run faster than 1x. GDD 5.9 calls this letting the clock run on.
- **A delegated flight** follows the same rules. Its loss is an alert, and the panel opens from there.
- **With Permanence on,** or in a gate the save no longer holds, "Go back" is absent, and the words "can't be undone" with it.
- **The Record of an open test exists before its result is kept.** Its page can be read, with every trace. What waits for the choice is the chain (4.1), the Inquiry, the bands and Heritage.

**What keeping does,** in this order, in one step of the World:

1. The belief takes in the readings (PRE-M3). The bands on the Bench narrow at that moment and not after `read_data`, which is the work of the stand's crew and closes the stand while it lasts.
2. The conditions reached and the extremes go into the row of the test (1.3), and Heritage follows from them.
3. A Procedure is certified, or not (GDD 5.11).
4. If something failed, an Inquiry opens or is joined (5.1).
5. The gates of that test are given up.

## 1.3 The row of a test

One row for each test or flight. While the test runs it stands in the World, and when its result is kept it is written once to the history and never changed. `docs/tech/` calls this table `flight`. A program can use either name, and the game says "test" for a firing and "flight" for a flight.

| Field | Holds |
|---|---|
| `id` | Its number, counted up in the campaign |
| `kind` | `firing`, `flight`, or `ground` for a proof load, a leak test and the like |
| `procedure` | Id and version of the Procedure, and every value it was given |
| `article` | The block of the assembly, and for each part its unit and that unit's block on that day |
| `go` | The event of the gate that started it |
| `started`, `ended`, `kept` | Three times. The first is the start command or liftoff, from which all times on the page are counted. It is empty if there was none |
| `result` | 1 reached its end, 2 no-go, 3 stopped early by an order, 4 stopped early by a rule, 5 lost, 6 went on after a failure |
| `outcome` | The event of 4.2, or none |
| `inquiry` | The Inquiry it opened or joined, or none |
| `conditions` | For each condition of its kind (6.6): the value reached |
| `extremes` | For each line of the Margin Sheet: the worst value read, and the center and the bad edge shown at the last gate passed before it |
| `used` | For each unit and each counter (life, fillings, starts): the rated amount this test took |
| `charged` | Hours and days |
| `flags` | A first, flown by hand, on an override, pinned by the player, from before the campaign (6.7) |
| `recording` | The name of its full record, if it is kept (technical design 04, section 7) |

A line of the Margin Sheet that no reading showed has its extreme empty. It isn't filled from the plan.

## 1.4 The page of a test

From top to bottom:

1. **The head:** what was tested, when, and how it ended, in one sentence. "Firing 2. Liquid engine, block 1, number 7. 11 January 1951, 21:40. Lost after 59.1 s."
2. **The Call** and its outcome (2.4).
3. **The strip of time,** with the start, the stop, each gate, each crossing, the Last Good Moment and the first sign.
4. **The Why trace,** if there is an outcome (4). Its Inquiry stands beside it.
5. **What it taught:** the bands that narrowed, before and after, for this unit and for the next, and conditions reached for the first time. These are the numbers that the Bench listed before the firing (BEN 2.6), so the player can hold the promise against the result. "Nothing new" is a possible entry.
6. **The readings:** each trace with its Line, and the gap as a plot of its own (interface direction, 4.5). A reading that the agency refused says so: "Too far off to believe. Not taken into the bands."
7. **The orders:** the Procedure as it ran, with every order by hand and every lifted guard, and the caption log (audio direction).

## 1.5 What a rewind takes, and what it can't

A rewind to a gate restores the whole campaign as it was at that gate (GDD 5.9; technical design 04, section 5). Every state of 3.1 is part of it.

| Goes | Stays |
|---|---|
| Every event, link and observation since the gate | Drafts of designs and Procedures, also those begun since. A block first made since then is a draft again |
| Every row of a test, Call and Inquiry since then. An Inquiry closed since then is open again | What is true and hidden: designs, units, people, weather |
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
- **Nothing nobody saw** (3.2).
- **No blame.** A person's order is named as an order, with its step. The name of a Crew member stands with what they did and with what they saw, never as a cause (3.8, GDD 9.2).
- **No best move.** It names what would have shown more, what was changed and what can be opened. It never proposes a value.
