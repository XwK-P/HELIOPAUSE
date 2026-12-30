# 4. The session of the Handover, checks and open points

The first half of this document put to work: one session from the first page to the last, what a builder has to store and to send, the checks, and what is still open.

## 4.1 One session, day by day

Gate 3 (GDD 12.4) from a prepared state. `First hop 1` has just come down, flown by hand from the Console with nobody aboard. Units 2 and 3 of `base.first-hop` stand in the assembly building, finished and with their engines fired. The pad's crew has begun to make it safe. All dates are printed by `checks/check_schedule.py`. The year is 1960, the times are UTC, and 13:22 UTC is 08:00 by the Sun at the Site.

| When | What the player does | What the Manifest says |
|---|---|---|
| 1 March, 13:39 | Makes a draft of the flight, changes one line, and reads that it has to be flown once (PAC 11.8). Then "To the pad" for units 2 and 3 | First hop 2 · First. "Waits for the pad. It is free on 11 March." First hop 3 · First. The same, with "Behind First hop 2" in the queue |
| | Looks at what comes next | "29 March: First hop 2 is ready on its pad" |
| | Run Ahead, 4 s | The clock stops on 29 March, 01:39. "Ready since 29 March. Waits for you." |
| 29 March | Starts the count for 08:00 at the Site and watches from the Console | It leaves at 13:22 and is down at 13:39 |
| 29 March, 13:40 | The flight was clean. Under the verdict stands "First hop 3 needs the same flight. Let it run without you?" The player hands it over | First hop 3 · Delegated. "Waits for the pad. It is free on 8 April." Its tick stands on 26 April, 13:22, and its last day is 27 April |
| | Goes to the Bench and orders an engine with another chamber, 6,455 hours | Engine 9. "Being built. Ready on 18 April." |
| | Run Ahead, 4 s. The next known stop is "Engine 9 is finished" | The pad's crew sets First hop 3 on the pad on the way |
| 18 April, 17:48 | Takes Engine 9 to the stand and starts its count. It is a first | Firing 12 · First. "The crew sets it on the stand. Fires on 22 April." |
| 22 April, 08:12 | Gives the go, and watches the fire | "Stopped at 22 April. The stand is free on 24 April." |
| 22 to 24 April | Reads the page, draws the next chamber | |
| 24 April, 20:24 | The stand is free. The player orders the next engine and presses Run Ahead | |
| **26 April, 12:42** | **Is at the Bench.** The clock passes slowly for four seconds. In the frame: "First hop 3 has left. It flies without you." with "Look" | "On plan. Down at 13:39 UTC." |
| 26 April, 13:39 | | "First hop 3 is down. On plan." |
| 6 May, 13:39 | | "Down, on plan, on 26 April." The pad is free, and that stops the clock |

- **The clock ran 66 days,** and the player pressed Run Ahead about five times. All stops between were theirs: an engine to try, a fire to start, a free stand.
- **What could go otherwise** is what the checks play: a windy day moves First hop 3 to 27 April. A no go of First hop 2 moves both by 2 days. If First hop 2 is lost on its pad, First hop 3 leaves 31 days later, if anybody dares.
- **A shorter session** begins on 29 March with First hop 2 on its pad. The rest is the same.
- **In the first two hours of a campaign** the same rows hold the sounding rocket, the acceptance firing of its engine and the building of the next (CAM 2.5). Those dates come with the second half.

## 4.2 For whoever builds it

**What the World keeps** for each entry are the fields of 1.2, its state, the test that is under way or was last, how often it has been carried out, how many counts in a row have ended in a no go, and the reason if it is held by one of rows 3 to 5 of 1.6. For each Site it keeps the crew's booked jobs in their order, with the end of the one that runs. Times are `SimTime`. They are whole minutes where a rule of this document sets them.

**What is worked out** and never kept: word, line, dates, causes, the list of next stops. One function of the core gives them for a World, the plan of `forecast`: twice the rules of 1.4 and 1.9 on a copy, without physics. So the chart, the frame, a headless run and a test all read the same dates.

**Commands,** each with the entry's `id`. All are refused with a reason if 1.11 says that it is too late:

| Command | Holds | From |
|---|---|---|
| `BookEntry` | The fields of 1.2 | "To the pad", the order of a unit, "Another", "Hand it over" where nothing waited |
| `HandOver`, `TakeBack` | – | PAC 11.5 |
| `ChangeEntry` | The fields that change | Units, window, hours, plan, `times`, `gap`, `tell` |
| `UseVersion` | The version of the text | "Use the new one" (PAC 11.8) |
| `MoveInLine` | The entry that it goes before, or "first" for "Let it go first" | 1.9 |
| `StrikeEntry` | – | 1.11 |
| `GoOn` | – | A held entry of rows 4 and 5, with the unit it takes instead |
| the starting Commit | As in PAC 3.2, with how the player wants to be there (PAC 11.10), and the flag "automatic" when the program gives it | The player, or the World itself by 1.9 and 1.12 |

The names are ours, and the package that freezes the interfaces has the last word on them. The World gives its own starting Commit at the grid time on which the rule becomes true. So a headless run needs no driver for it.

**The rules as a program.** The class `Agency` in [checks/check_schedule.py](checks/check_schedule.py) is 1.4 and 1.7 to 1.12 in about 200 lines, without words and without drawing. Whoever is unsure what a sentence means can play it there. If the two disagree, the text is right, and we want to hear of it.

**How long it may take.** A forecast of 100 entries takes under 1 ms on one core (F): it is a few events for each job. It may be played for each frame while a mark is dragged.

## 4.3 Checks

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| SIT-01 | The rules and numbers of documents 1, 3 and 4: `checks/check_schedule.py` | It ends with 0, and the dates of 4.1 are the ones it prints | The script | Design script |
| SIT-02 | The forecast against what happens: 200 schedules drawn by seed, with 2 to 7 entries on pad, stand and building, where all seven things of 1.7 are so | Each begin, liftoff or fire, end and free Site is the minute of the forecast: 0 differences | 1.7 | Component test |
| SIT-03 | The pad: `base.first-hop` twice in a row, both handed over and all days inside. The same with a no go of the first count, a shutdown, an explosion on the pad. And 40, 80 and 200 people | 28 days from liftoff to liftoff. Then 2.0, 12.5 and 59.0 days until the next can stand ready, and 27.5, 15.0 and 12.5 days, each to 0.1 | SIM 11 (IND-M5), 3.3, 3.4 | Component test |
| SIT-04 | What moves a date: the session of 4.1 with each of the 11 causes of 1.8 brought about once, and 200 schedules of SIT-02 with one to three of them at random | Each date that differs by an hour or more names the cause that was brought about, with its days: 0 others. Without a cause 0 dates move | 1.8 | Component test |
| SIT-05 | The line: the schedules of SIT-02, each entry with those behind it and without them | 0 entries begin later because of one behind. In at least 50 of the 200 one goes first | 1.9. The script has 101 | Component test |
| SIT-06 | Words and lines: each row of 1.6 brought about once, and all 5 ways through the three questions of PAC 11.6 with and without a hand-over | Row, words and figures are those of 1.6 and 1.5: 0 differences. In the Handover no control "Sign" | 1.5, 1.6, PAC 11.6 | Headless mission |
| SIT-07 | Day and hour: 100 series of weather drawn by seed, one flight each, with and without a window | Liftoff at the first full hour of `hours` that lies inside, or at 08:00: 0 others. None outside `hours` or the window. Without a day the entry is held and 1 alert is raised. 86 to 97 in 100 leave by the late date, if the share of days is 0.7 | 1.7, 1.12 | Component test |
| SIT-08 | The session of 4.1, by commands alone, with Run Ahead between them | Each stop comes at the minute and with the reason that the list named before, and no other comes. The clock doesn't stop for First hop 3, from its count to its end | 2.4, 2.5, GDD 5.14 | Headless mission |
| SIT-09 | Taking back, changing, moving and striking, each in each state of 1.4 | Done or refused as 1.11 says: 0 differences. After a strike the hours that were worked are gone, and the unit is back or scrapped | 1.11 | Component test |
| SIT-10 | A late unit and a lost one: First hop 3 with a unit that comes 40 days late, with and without a window that ends before, and with its unit lost. Then an entry for each new unit whose first is lost | The six rules of 1.10: 0 broken. It is held on the day on which the unit's date became known, not on the last day of the window | 1.10, PAC 13.10 | Component test |
| SIT-11 | The chart at four moments of 4.1 and at three scales, in a window of 1280 by 720 points and at twice the text size | Each mark stands within 1 pixel of the date that "As a list" has. 0 names cover each other or are cut. The line for now is there once. Read without color, each mark is still told apart | 2.2, IFC 4.4 | Software graphics |
| SIT-12 | The session of 4.1 with keys alone, and with a gamepad alone | Every act is done: 0 need a pointer. No starting Commit has the first focus | 2.7, IFC 5 | Headless mission |
| SIT-13 | How long Run Ahead takes: 1, 28 and 365 days to the next stop with nothing in the air, and the first and the second flight of a text without the player | 2.0, 4.2 and 5.8 s, each within 0.3 s, where the core keeps up. The first flight takes at least 4 s, the second makes no difference. The place doesn't change | 2.5 | Headless mission |

**Who has to make them pass** is a proposal until the production plan has it:

| Package | Checks |
|---|---|
| The one that writes entries, line and forecast into `crates/helio-world-agency` (4.6) | SIT-02, 03, 04, 05, 07, 09, 10 |
| `handover/schedule` | SIT-06, 11, 12, 13 |
| `handover/game` | SIT-08 |

PAC-42 to 47 check the words of the hand-over itself, RUN-21 that looking changes nothing, and IFC-12 that the clock is held as it says.

What a machine can't measure is what Gate 3 asks people: whether they leave the flight alone, and what they say about it (production plan, section 6).

## 4.4 Decided here, and easy to change

- One entry can be carried out many times (1.2), and a named unit is never replaced by another (1.10).
- An engine's acceptance firing is booked with "To the pad" (1.3).
- A flight leaves between 08:00 and 16:00 by the Sun (1.2), and the program looks again at each full hour (1.12).
- Nobody is made later by somebody behind them (1.9). A Site may stand empty for it. The other choice, first come and always first served, leaves the pad empty more often.
- After three no goes in a row the entry is held (1.12).
- What the span of a date holds and what it doesn't (1.7), and the share of 0.7.
- A vehicle may stand on its pad for as long as it likes without a new `check_out` (1.10). Whether a rule is wanted shows when somebody leaves one there for a year.
- The clock passes the first flight without the player in no less than 4 s (2.5).
- Where the first Sites stand (3.1), and all hours of the pad beyond those that make 28 days (3.2).

## 4.5 The six decision tests (GDD 2.6)

| Question | The schedule | Run Ahead along it | The pad |
|---|---|---|---|
| 1. Which noun? | Site, with entries for Articles and Procedures | Site | Site |
| 2. Prediction, Commit, finding out, hand-over | It is where the hand-over lives. What is predicted is a date | It serves the hand-over | It serves the Commit: the bill stands beside it |
| 3. Which place? | The Manifest | The frame and the Manifest | The Manifest, with its bill on the Bench |
| 4. Headless, and against what? | Yes. Its outside figure is the rhythm of real pads (3.3) | Yes. No outside figure | Yes. SIM 11, and the pad of 1957 in 3.4 |
| 5. Help: work or outcome? | Not Help | Not Help | Not Help |
| 6. Feel-review time | One moment: the first launch that leaves without you (feel list, 7) | The same moment | None |

## 4.6 What this half needs from others

**The production plan**

- **A package that owns `crates/helio-world-agency` in the Handover.** `stand/calendar` writes the first of it, and `orbit/workforce` goes on. Entries, line and forecast lie between, and none of the Handover's packages may write there. We propose `handover/entries`, core, size S, needed by `handover/schedule`.

**Procedures**

- **`begins`** as a name of a stop in PAC 12.7, for "Tell me" on an entry (2.4). It always stops, like a line of the player's own.
- **A unit that is finished** stops Run Ahead only if nothing of the program's takes it, in PAC 4.7 and 12.7 (2.4).
- **How long a count takes** from its plan, as a figure that the core can ask for before the count (1.7).

**Articles and the Bench**

- **The place of the first Sites** in BEN 5.3 is now chosen (3.1): 28.47° N, 80.58° W, and 28.49° N, 80.58° W.
- **`after = "flight"`,** and that the fitters inspect what comes back (3.5).

**Technical design**

- **`after = "flight"`** in document 06, section 7.2, and the schema `work.launch-pad/1`.

**The Record** has all it needs.

## 4.7 Open points

- **What the sessions say about the four seconds.** If players miss the moment, it gets longer, and if they feel pushed to act, the line gets quieter.
- **Whether 28 days feel long** when two flights follow each other with nothing between them. The clock makes them four seconds, but the date on the screen jumps a month.
- **A forecast of the weather** comes with release 1. Then row 17 of 1.6 can say which day looks good.
- **Two pads and one crew,** or a crew for each: second half.
