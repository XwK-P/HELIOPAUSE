# 4. The session of the Handover, checks and open points

Documents 1 to 3 put to work: one session from the first page to the last, what a builder has to store and to send, the checks, and what is still open.

## 4.1 One session, day by day

Gate 3 (GDD 12.4) from a prepared state, which stands in for the flight of gate 2 and for nothing else. `First hop 1` has just come down. The player flew it from the seat, with one person aboard. Units 2 and 3 of `base.first-hop` stand in the assembly building, finished and with their engines fired, and the pad's crew has been at work since the liftoff. All dates are printed by `checks/check_schedule.py`. The year is 1960, the times are UTC, and 13:22 UTC is 08:00 by the Sun at the Site.

| When | What the player does | What the game says |
|---|---|---|
| 1 March, 13:39 | Makes a draft of the flight, changes one line, and reads that it has to be flown once (PAC 11.8). Then "To the pad" for units 2 and 3, with nobody aboard | The bill on the Bench, and from then on the entry's line there (1.1): "First hop 2 is ready on its pad on 29 March. Liftoff 29 March, 13:22 UTC. The pad is free on 8 April." The clock: "Next known stop: First hop 2 is ready on its pad, 29 March" |
| | Run Ahead, 4 s | The clock stops on 29 March, 01:22 |
| 29 March, 01:22 | "Start it", on the entry at the Bench. In the panel "Watch it", from the Console, and the hour as it stands: "Count from 12:52 UTC, liftoff at 13:22". Commits | "Leaves on 29 March, 13:22 UTC." |
| | Run Ahead, 2 s | "First hop 2 begins its count", and the clock stops at 12:52 |
| 29 March, 12:52 | Is at the Console, and gives the go | It leaves at 13:22 and is down at 13:39 |
| 29 March, 13:40 | The flight was clean. Under the verdict stands "First hop 3 needs the same flight. Let it run without you?" The player hands it over | The Manifest appears. First hop 3 · Delegated. "Waits for the pad until 8 April." Its tick stands on 26 April, 13:22, and its last day is 27 April |
| | Goes to the Bench and orders an engine with another chamber, 6,447 hours | Engine 9. "Being built. Ready on 18 April." |
| | Run Ahead, 4 s. The next known stop is "Engine 9 is finished" | The pad's crew sets First hop 3 on the pad on the way |
| 18 April, 17:12 | Goes to the stand and starts the count of Firing 12 | "The crew sets it on the stand. Fires on 22 April." Mounting it takes a day more than usual, because it is new there |
| | Run Ahead, 3 s | "Firing 12 begins", and the clock stops on 22 April, 07:37 |
| 22 April, 07:40 | The tanks are full after 155 s, and the gate opens. Gives the go, sees the fire, and keeps the result | "Reached its end on 22 April. The stand is free on 24 April." |
| | Is at the Bench again, with what the firing has shown. Run Ahead twice: to the free stand on 24 April, then on | The next known stop is "The pad is free", 6 May |
| 26 April, 12:52 | Nothing | "On plan. Liftoff at 13:22 UTC." The clock runs slowly here: the flight takes 4 s |
| 13:22 and 13:39 | Nothing | The clock: "First hop 3 has left." Then "First hop 3 is down. On plan." |
| 6 May, 13:22 | | "Down, on plan, on 26 April." The pad is free, and that stops the clock |

- **The clock ran 66 days,** and the player pressed Run Ahead six times. All stops between were theirs: a flight to watch, an engine to try, a fire to start, a free stand.
- **What could go otherwise** is what the checks play: a windy day moves First hop 3 to 27 April. A no go of First hop 2 moves both by 2 days. If First hop 2 is lost on its pad, First hop 3 leaves 31 days later, if anybody dares.
- **If a session has to be shorter,** First hop 2 may stand on its pad already when it begins. The player's edit still comes first, and "Use the new one" brings it into that flight before the count. The edit, the flight that is watched, the hand-over and the look at what left by itself are always the player's own (GDD 12.4).
- **In the first two hours of a campaign** the same rows hold the sounding rocket, the acceptance firing of its engine and the building of the next (CAM 2.5). There the first hand-over is that firing, and the Manifest appears with it. Those dates are in 5.7.

## 4.2 For whoever builds it

**What the World keeps** for each entry are the fields of 1.2, its state, the tests that are under way and the last one, how often it has been carried out, how many counts in a row have ended in a no go, and the reason if it is held by one of rows 4 to 6 of 1.6. For each Site it keeps the crew's booked jobs in their order, with the end of the one that runs. For all of them together it keeps the next last call of 1.10. Times are `SimTime`. Where a rule of this document sets one, it is a whole minute of UTC.

**What is worked out** and never kept in the World: word, line, dates, the list of next stops. The list of causes stands beside it (1.8). One function of the core gives them for a World, the plan of `forecast`: twice the rules of 1.4 and 1.9 on a copy, without physics. So the chart, the frame, a headless run and a test all read the same dates.

**Commands,** each with the entry's `id`. All are refused with a reason if 1.11 says that it is too late:

| Command | Holds | From |
|---|---|---|
| `BookEntry` | The fields of 1.2, with who is aboard | "To the pad", the order of a unit, "Another", "Hand it over" where nothing waited |
| `HandOver`, `TakeBack` | – | PAC 11.5 |
| `ChangeEntry` | The fields that change | Units, who is aboard, window, hours, plan, `times`, `gap`, `tell` |
| `UseVersion` | The version of the text | "Use the new one" (PAC 11.8) |
| `MoveInLine` | The entry that it goes before | "Let it go first", and later any move in the line (1.9) |
| `StrikeEntry` | – | 1.11 |
| `GoOn` | For row 5 the unit that it takes instead | A held entry of rows 5 and 6 |
| the starting Commit | As in PAC 3.2, with how the player wants to be there (PAC 11.10), for a flight the hour or "now" (1.4), and the flag "automatic" when the program gives it | The player, or the World itself by 1.9 and 1.12 |

The names are ours, and the package that freezes the interfaces has the last word on them. The World gives its own starting Commit at the grid time on which the rule becomes true. So a headless run needs no driver for it.

**The rules as a program.** The class `Agency` in [checks/check_schedule.py](checks/check_schedule.py) plays 1.4 and 1.7 to 1.12 in about 330 lines, without words and without drawing. Whoever is unsure what a sentence means can play it there. If the two disagree, the text is right, and we want to hear of it. It leaves out the questions of PAC 11.6, for which it takes a hold from outside, changes to an entry that is booked, `fit_sensor` and the other jobs for one unit, the inspection that finds a loss, two flights of one entry at once, and the player's "Now".

**Schedules worked out by hand.** The forecast is the rules themselves, played ahead. So a comparison of the two can't show that a rule was built wrongly. These cases can. Nobody has to run anything for them: a flight of `base.first-hop` needs 17.5 days until it is ready (3.3) and 30 minutes of count, and holds the pad for 10 days from its liftoff. A firing of the supplied article with the supplied plan needs 2.6 days, runs for 209 s, which are 4 minutes here (PAC 2.2), and holds the stand for 2.5 days more. "Fires" is the first statement of its run. All cases begin at 00:00 of day 0 by the Sun at the Site, with everything free, all units there and all entries handed over, if nothing else is said.

| | What is booked | What comes of it (day, time by the Sun) |
|---|---|---|
| 1 | Flight A | Ready 17, 12:00. Leaves 17, 13:00. Down 13:17. Pad free 27, 13:00 |
| 2 | Flights A and B | B begins 27, 13:00 and leaves 45, 08:00 |
| 3 | A, and its first count ends in a no go | Leaves 19, 14:00 |
| 4 | A, and day 17 is outside | Leaves 18, 08:00 |
| 5 | A with a window that ends on day 10, and B | A is held at once. B leaves 17, 13:00 |
| 6 | A, not before day 30, 12:00 | Begins 12, 00:00. Ready 29, 12:00. Leaves 30, 12:00 |
| 7 | A, whose unit comes on day 20, and B | B would hold the pad until day 28 at the latest, more than three days too long. A begins 20, 00:00 and leaves 37, 13:00. B leaves 65, 08:00 |
| 8 | The same, and the unit comes on day 26 | B goes first and leaves 17, 13:00. A begins 27, 13:00 and leaves 45, 08:00 |
| 9 | As 7, and the player lets B go first | As 8 |
| 10 | A for two units, with a gap of 40 days | The first leaves 17, 13:00. The second begins 39, 01:00 and leaves 57, 13:00 |
| 11 | Firing 1, the player's own and started on day 3. Behind it firing 2 | Firing 2 begins 0, 00:01 and fires 2, 14:25. The stand is free 5, 02:29, and firing 1 begins |
| 12 | The same, and the player starts firing 1 at once | Firing 1 begins 0, 00:00 and fires 2, 14:24. The stand is free 5, 02:28, and firing 2 begins 02:29 |
| 13 | Flight A, and the acceptance firing of its engine, which is new on the stand, so that `mount` adds a day | The firing begins 0, 00:01. A begins 6, 02:29 and leaves 23, 15:00 |
| 14 | A and B, with 80 people on the pad | A leaves 9, 08:00. Pad free 15, 02:00. B leaves 24, 09:00 |
| 15 | A and B, and A is struck on day 5, 00:00 | The crew finishes `mount` on 7, 12:00 and clears the pad. B begins 11, 06:00 |
| 16 | A, the player's own, who never starts it. Behind it B with a window that ends on day 60, 00:00 | B is held 31, 15:31. Until 15:30 A could still leave 31, 16:00, and B 59, 08:00 |
| 17 | A, of which each count ends in a no go. Behind it B with the same window | A is held 21, 15:00. B is held 42, 03:31. Until 03:30 it could still leave 59, 16:00, if the pad came free |

**How long it may take.** A forecast of 100 entries takes under 1 ms on one core (F): it is a few events for each job. It may be played for each frame while a mark is dragged. The last call of a window (1.10) is dearer, because it plays about 17 forecasts for each entry with a window that is to be judged, one for each halving of the time that is left. Whoever builds it should measure that case with many windows, and may keep the answer until something touches the Site.

## 4.3 Checks

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| SIT-01 | The rules and numbers of documents 1, 3 and 4: `checks/check_schedule.py` | It ends with 0, and the dates of 4.1 are the ones it prints | The script | Design script |
| SIT-02 | The forecast against what happens: the 17 cases of 4.2, then 200 schedules drawn by seed, with 2 to 7 tests on pad and stand, windows, gaps and units that are still being built, where all seven things of 1.7 are so | The 17 cases have the times of 4.2. In all 217 each begin, liftoff or fire, end and free Site is the minute of the forecast: 0 differences | 4.2, 1.7 | Component test |
| SIT-03 | The pad: `base.first-hop` twice in a row, both handed over and all days inside, the first leaving at 08:00 by the Sun. The same with a no go of the first count, a shutdown, one that costs the engine, an explosion on the pad. And 40, 80 and 200 people | 28 days from liftoff to liftoff. Then 2.0, 14.5, 25.2 and 59.0 days until the next can stand ready, and 27.5, 15.0 and 12.5 days, each to 0.1 | SIM 11 (IND-M5), 3.3, 3.4 | Component test |
| SIT-04 | What moves a date: the session of 4.1 with each of the 11 causes of 1.8 brought about once, and 200 schedules of SIT-02 with one to three of them at random | Each date that differs by an hour or more names the cause that was brought about, with its days: 0 others. Without a cause 0 dates move | 1.8 | Component test |
| SIT-05 | The line: the schedules of SIT-02, each entry that has a date with those behind it and without them | 0 entries begin more than 3 days later because of those behind. In at least 50 of the 200 one goes first | 1.9. The script has 1.3 days and 123 | Component test |
| SIT-06 | Words and lines: each row of 1.6 brought about once, and the four rows of the table in PAC 11.6 with and without a hand-over, the first of them once for the text and once for the crew | Row, words and figures are those of 1.6 and 1.5: 0 differences. In the Handover no control "Sign" | 1.5, 1.6, PAC 11.6 | Headless mission |
| SIT-07 | Day and hour: 100 series of weather drawn by seed, one flight each, with and without a window | Liftoff at the first full hour of `hours` that lies inside, or at the first moment of the window: 0 others. None outside `hours` or the window. Without a day the entry is held and 1 alert is raised. 86 to 97 in 100 leave by the late date, if the share of days is 0.7 | 1.7, 1.12 | Component test |
| SIT-08 | The session of 4.1, by commands alone, with Run Ahead between them | Each stop comes with the reason that the list named before, and no other comes: at the minute if a job ends or a count begins, within 5 minutes if a run decides it. The clock doesn't stop for First hop 3, from its count to its end | 2.4, 2.5, GDD 5.14 | Headless mission |
| SIT-09 | Taking back, changing, moving, striking and going on, each in each state of 1.4 | Done or refused as 1.11 says: 0 differences. After a strike the hours that were worked are gone, and the unit is back or scrapped | 1.11 | Component test |
| SIT-10 | A late unit and a lost one: First hop 3 with a unit that comes 40 days late, with and without a window that ends before, and with its unit lost. Then an entry for each new unit whose first is lost | The six rules of 1.10: 0 broken. It is held on the day on which the unit's date became known, not on the last day of the window, and free again when the unit comes in time after all | 1.10, PAC 13.10 | Component test |
| SIT-11 | The chart at four moments of 4.1 and at three scales, in a window of 1280 by 720 points and at twice the text size | Each mark stands within 1 pixel of the date that "As a list" has. 0 names cover each other or are cut. The line for now is there once. Read without color, each mark is still told apart | 2.2, IFC 4.4 | Software graphics |
| SIT-12 | The session of 4.1 with keys alone, and with a gamepad alone | Every act is done: 0 need a pointer. No starting Commit has the first focus | 2.7, IFC 5, IFC 8 | Headless mission |
| SIT-13 | How long Run Ahead takes: 1, 28 and 365 days to the next stop with nothing in the air, and the first and the second flight of a text without the player | 2.0, 4.2 and 5.8 s, each within 0.3 s, where the core keeps up. The first flight takes at least 4 s, the second makes no difference. The place doesn't change | 2.5 | Headless mission |

**Who has to make them pass** (`docs/production/packages.toml`):

| Package | Checks |
|---|---|
| `handover/interfaces` | SIT-01, and with it the commands and fields of 4.2 |
| `handover/entries` | SIT-02, 03, 04, 05, 07, 09, 10. It writes entries, line and forecast in `crates/helio-world-agency`, and owns the files of pad, stand and assembly building |
| `handover/schedule` | SIT-11 |
| `handover/game` | SIT-06, 08, 12, 13, because each of them plays certification, flights and margins together |

The checks of the Procedures document for its section 11 are about the words of the hand-over itself. RUN-21 checks that looking changes nothing, IFC-12 that a flight can be scheduled with no field filled in, and IFC-13 that the Commit stands apart.

What a machine can't measure is what Gate 3 asks people: whether they leave the flight alone, and what they say about it (production plan, section 6).

## 4.4 Decided here, and easy to change

- One entry can be carried out many times (1.2), and a named unit is never replaced by another (1.10).
- An engine's acceptance firing is booked with "To the pad" (1.3).
- A flight leaves between 08:00 and 16:00 by the Sun (1.2), and the program looks again at each full hour (1.12).
- Whoever goes first costs those before them three days at most (1.9). With none the pad would stand empty for weeks to spare somebody a day. With more, a line would mean little.
- What waits for the player holds nobody up (1.9).
- After three no goes in a row the entry is held (1.12).
- What the span of a date holds and what it doesn't (1.7), and the share of 0.7.
- The program aims at full hours (1.7).
- A vehicle may stand on its pad for as long as it likes without a new `check_out` (1.10). Whether a rule is wanted shows when somebody leaves one there for a year.
- The clock passes the first flight without the player in no less than 4 s, and says in its own part of the frame that it has left and is down (2.5).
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

**The interface direction**

- **A second row in the clock's part of the frame** (IFC 4.1), for a flight that leaves while the clock runs ahead (2.5).

**Procedures**

- **The starting Commit while the program's test is being got ready** (PAC 3.2). It is refused there with "Firing 8 is under way." That was right while all firings were the player's. Now it should be refused only if a test of the player's own runs there or waits there, and otherwise stand in line behind the crew's work (1.9).
- **The stop `no_go`** (PAC 12.7) also for a count that its text gives up by itself, such as with "The tanks don't fill". Today no stop names that.

**Technical design**

- **`after = "liftoff"`** in document 06, section 7.2, and the schema `work.launch-pad/1`.

**The Record** has all it needs. **Procedures** has written in the rest of what we asked for: the stops `begins` and `first_ready` (PAC 12.7), a finished unit as a stop only if no open entry has it, the hour of the count in the starting Commit (PAC 11.10), and that document 05 works out from a plan how long its count takes. **Articles and the Bench** has taken over the places of the first Sites (3.1) and the four jobs of the fitters (3.5) in BEN 5.3 and 5.7. **The production plan** has the package that writes the schedule, `handover/entries` (4.3).

## 4.7 Open points

- **What the sessions say about the four seconds.** If players miss the moment, it gets longer, and if they feel pushed to act, the line gets quieter.
- **Whether 28 days feel long** when two flights follow each other with nothing between them. The clock makes them four seconds, but the date on the screen jumps a month.
- **Whether the row in the clock's part** draws players to the flight or lets them go on. If it draws them, it says only that the flight is down.
- **A forecast of the weather** comes with release 1. Then row 21 of 1.6 can say which day looks good.
