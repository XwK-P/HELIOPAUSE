# 4. Checks, needs and open points

## 4.1 Checks

An id is never used twice. These check what a machine can: that the sentences are the ones printed here, that they come at the right moment, fit, and stay out of the measurement. Whether anybody learns anything from them, only the sessions of Gate 1 can show.

IFC-20 checks later that every glossary term can be asked for everywhere. TCH-10 is its small beginning at the Stand. REC-14 looks for words of judgment in the texts of the Record, and TCH-08 does the same here.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| TCH-01 | The tables of this folder against each other, against the glossary of the GDD, REC 4.11 and PAC 6.3, and against the names and times of the first flight in Procedures: `checks/check_steps.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| TCH-02 | The file `packs/base/text/stand/steps.toml` | Its steps and terms are those of 2.4 and 2.6, to the letter and in their order. Every fact in it is on the program's list, every name for a bracket is on that of `stand/interfaces`, and every name in braces is one of 2.5: 0 left over | 2.3 to 2.6 | Component test |
| TCH-03 | The rule: every sequence of `checks/sequences.toml`, fed to the program as facts | The step and the term named there after each moment: 0 differences | 2.2, 2.6 | Component test |
| TCH-04 | An agent goes through 1.2. Up to the invitation it has only the lines on the screen: it does what a step says 20 s after it appears, and leaves the Call. From 4:49 on it does the acts of the table in 1.2, at their times, whatever stands on the screen. In a second run it sets throttle 0.70 in place of the 70 s | In the first firing the engine lights within 5 min. The trace is whole within 15 min, in both runs. Every step that shows is that of the table, and each can be done as it says. This shows that the way exists, and nothing about newcomers | Production plan, section 6. 1.2 | Headless mission |
| TCH-05 | The commands of the first run of TCH-04, sent again with the steps hidden from the first picture | The hash of the campaign at the end is the same | GDD 8.1. 2.2 | Headless mission |
| TCH-06 | "Hide steps" on the first picture, in each place, with mouse, keys and controller. Then through the first firing, and "Show steps". Then the game is closed and opened again | One act. No step, bracket or sentence of a term is drawn until they are shown again, and then the one that the rule gives. The choice and the ended rows are there after the restart | 2.1, 2.2 | Component test |
| TCH-07 | Every step and term as drawn, at the eight window sizes of PAC 5.1, with captions on and off, with a caption of one row and of two | Every sentence is whole, in its row, and within 25 cells. Nothing else is covered. There is one bracket at most, at least 2 cells wide, around the thing that `at`, `at-without-strips` or `leads` names, or around the place's name when that isn't in view. With a caption of two rows in a window under 60 cells the step waits | 2.1 | Component test |
| TCH-08 | Every sentence of the steps and of their `asked` in the text pack against both lists of 3.1, and every sentence of a term against that of rule 3. In each language, with the lists of that language | No word of them | 3.1 | Component test |
| TCH-09 | The log of the sitting. The two runs of TCH-04 with it and without it, the first with a pause of 30 s in it. A third in which a draft gets a typed name, a line of the Procedure is written by the player, a result keeps itself and a gate runs out. And the option with something that isn't a number | Each time a fact of the second table of 2.3 happens there is one line, and each time one of the first begins or ends there is one with `now`, in order, with what "with" asks for. `t` is within 0.1 s of the moment at which the program had the fact, the pause included. The two facts that came alone have `by`. The campaign's hash is the same with and without. Without the option there is no file. No path, no name of a user or machine, no typed text. What isn't a number is refused | 3.3 | Headless mission |
| TCH-10 | Ask on each term of 2.6 and on each step, wherever the word or the step stands, with steps shown and hidden, before its first time and after | For a term its sentence. For a step its `asked`, else its term, else the answer for the thing in the bracket, as 2.4 has it. Each in the upper row, until the next act. A term that Ask has shown doesn't come up by itself any more | GDD 8.4. 2.4, 2.6 | Component test |
| TCH-11 | A new player: the line of each instrument the first time it is selected, and the first Why trace. Then Raw for one instrument, 1 s after the first picture of the Console. Then the setting "Wording at first" on Raw, and a second assembly brought to the stand | Plain for all. The Raw line at once. On the second Console Raw for all | 2.7. GDD 8.4. PAC 5.8 | Component test |
| TCH-12 | The files `packs/base/text/help/steps.toml` and `help/hints.toml`, as far as the first flight goes | Their rows are those of 5.4, 5.6 and 6.4, to the letter and in their order. Every fact, every name for a bracket, every channel and every name in braces is on the program's list: 0 left over | 5.3 to 5.6, 6.4 | Component test |
| TCH-13 | The rule with more than one file: the cases of `checks/flight-sequences.toml` that aren't marked `later`, with the files that are there, and every case of `sequences.toml` with the same files | The step and the term named there after each moment: 0 differences | 2.2, 2.6, 5.4 | Component test |
| TCH-14 | The flight of TCH-18, three times by the same commands: with steps, hints and Plain, then with "Hide steps", "No hints" and Raw from the first picture, then with every axis at "Procedure" in place of "Copilot" | The first two: the hash of the campaign at the end is the same, and every caution, limit, band, call and gate comes at the same moment. Their pictures differ in what 5.11 lists and in nothing else. The third: the same result of the flight, and the highest point and the splashdown inside the band that the plan gave them | GDD 8.1. 5.7, 5.11 | Headless mission |
| TCH-15 | Hints. The cases of `checks/hint-sequences.toml` that aren't marked `later`. The facts of 6.4, worked out from made-up readings a little on each side of every figure there, and from an example recording of a good flight with pitch by hand on the way down. Every question and offer as drawn, at the eight window sizes of PAC 5.1. "No hints" while one stands there | The levels named there, each in its second: 0 differences. Each fact begins and ends where 6.4 says, within 0.1 s, and the good flight raises no hint. Every caption is whole, in two rows at most. One act silences them all, and the steps stay | 6.2 to 6.4, 6.7 | Component test |
| TCH-16 | "Who flies": a new player's first flight, in the seat and at the desk. The setting on each of its three values. One row changed by hand. An abort | All six rows at "Copilot" at first, and then as the setting says. The title row names a state of 5.7 exactly while the rows are its rows, and none otherwise. After an abort the text has all six, whatever the setting | 5.7. PAC 9.7 | Component test |
| TCH-17 | Each reading of PAC 8.2 at Plain: on the plan, off it on each side, outside the band, without a valid value, and at each case of the table in 5.8 | The sentence of the template or of that table, to the letter, with the value as the gauge has it | 2.7, 5.8 | Component test |
| TCH-18 | An agent flies the first flight and has only the lines on the screen: it does what a step says 20 s after it appears, and answers the gate for the tower 4 s after it opens. Then once more, as the same player. Then each act of the table in 5.10, in the Simulator. Then a new player, who answers no go on the pad and counts a second time | First: the steps are those of 5.2 in their order, each can be done as it says, no hint is asked, each fact of 5.3 begins and ends where 5.3 says, and the capsule is down with result 1 within 45 min of taking the seat. Second, up to the splashdown: no step shows but `flight-clock`. The mistakes: what "at once" and "afterward" say is on the screen. After the no go the steps lead back to a count. This shows that the way exists, and nothing about newcomers | Production plan, section 6. 5.2, 5.10 | Headless mission |
| TCH-19 | Four agents, one for each type of 7.2, go its way in a new campaign or from "Take a seat". Then each of the Scenarios 1 to 6 with a new player | The facts of the table in 7.2 are in the log within two hours. Each Scenario begins with a step that can be done, and each step that shows can be done as it says | GDD 3.3. 7.2, 8.7 | Headless mission |
| TCH-20 | The way to orbit: the five points of 8.2 | What each point says | GDD 8.5. 8.2 | Headless mission |
| TCH-21 | The files `help/campaign.toml`, `help/orbit.toml` and the second part of `help/hints.toml`. Every case of `checks/flight-sequences.toml` and of `checks/hint-sequences.toml`. The facts of 6.6, worked out as in TCH-15 | Their rows are those of 7.4, 8.2 and 6.6, to the letter. The step, the term and the level named there: 0 differences. Each fact begins and ends where 6.6 says | 6.6, 7.4, 8.2 | Component test |
| TCH-22 | Each Checkride: by an agent that can do it, by one that does nothing, by one that takes the axes and hands them back at once, by one that aborts, by one that answers no go where that ends the flight, and started twice. Then "Show its steps again" | The first passes, by the facts in their order, and its rows and hints never show again, until the last act brings them back. None of the others passes, nothing is counted, and every row and hint is as it was. The two starts differ. No step and no hint shows in any of them. The campaign's hash is the same before and after | GDD 8.6. 8.6 | Headless mission |
| TCH-23 | A sitting that ends at the Bench with a draft, in a count, in a flight, and with an alert open, each opened again. Then a second campaign, by a player whose rows have all ended | The panel "Where you are" has the rows of 7.6 with what is so, the clock stands, and one act closes it. In the second campaign no step shows but those that never end, and what 7.7 keeps with the player is kept | 7.6, 7.7 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/interfaces` | TCH-01 |
| `stand/content` | TCH-02, 08 |
| `stand/console` | TCH-07 |
| `stand/game` | TCH-03, 04, 05, 06, 09, 10, 11 |
| `seat/help` | TCH-12, 13, 15, 16, 17 |
| `seat/game` | TCH-14, 18 |
| `orbit/first-hours` | TCH-19, 20, 21 |
| `release/campaign` | TCH-22, 23 |

TCH-07 is written before the text file exists, so its test takes the sentences from 2.4 and 2.6.

The checks of `seat/help` run on the example recordings of `seat/interfaces`, because the flight isn't put together yet when they are due. Those that need a whole flight belong to `seat/game`.

What a machine can't measure is on the feel list: whether the steps are felt as a hand on the shoulder or as a leash, and whether the invitation is heard as one.

## 4.2 The six decision tests (GDD 2.6)

| Question | The guided steps | The log of the sitting | Hints | Checkrides |
|---|---|---|---|---|
| 1. Which noun? | None of its own. They are words over the Console, the Procedure and the Record | None. It isn't part of the game a player has | None of their own. They are questions about the instruments | None of their own. They are saved states in the Simulator |
| 2. Prediction, Commit, finding out, hand-over | They lead through the first three once, and then are silent | It measures them | Finding out: they ask what an instrument shows | Finding out, in rehearsal |
| 3. Which place? | All of them, in the frame | None | The Console and the seat | The Simulator |
| 4. Headless, and against what? | Yes: facts in, a row out. No outside reference | Yes. No outside reference | Yes: facts in, a level out. No outside reference | Yes. No outside reference |
| 5. Help: work or outcome? | Help. They change what a player has to find out alone, and no command | Neither | Help. The offer is a hand-over that the player says yes to | They end Help, and grant nothing |
| 6. Feel-review time | The first firing, which is on the list | None | The entry with Help on | None |

## 4.3 What this document needs from others

**`stand/interfaces`**

- **The facts of 2.3 as a list of the program,** each with its values. Those that are acts of the screen reach the steps and the log and never the core.
- **The names for the brackets:** `view.stand`, `view.engine`, `strip.{channel}`, `gauge.{channel}`, `call`, `hand`, `gate.guard`, `gate.switch`, `stop-test`, `start.guard`, `result`, `result.open-page`, `frame.alert`, `frame.clock`, `frame.run-ahead`, and the places for `leads`.

**`stand/runtime`** builds the clock and Run Ahead, and says when the clock stands and why, at which rate it runs, and when Run Ahead is used.

**`stand/console`**

- **The line, the bracket and "Hide steps"** as in 2.1, and the sentence of a term in the row over the step.
- **The name of the place in the frame is a control.** It lists the four places, always in the same order, each with one line saying what opens it if it is still closed. The entry of the Console names the Console. The views, such as the observation point, stand in a second group. Going there is a move and "Back" undoes it, it works while the game is paused, and it covers neither clock nor alerts.
- **The way in and out** of 2.10, for its part.

**`stand/bench` and `stand/why-view`** hand on the facts that arise with them: `to-the-stand`, `value-changed`, `past-limit` and `new-draft` the first, `trace-opened`, `why`, `trace-whole`, `loss-page` and `heritage-page` the second.

**`stand/content`** writes `packs/base/text/stand/steps.toml` from 2.4 and 2.6, and the sentences for the other terms that Ask can meet at the Stand.

**`stand/game`** joins facts, steps and frame, keeps which rows have ended with the player's settings, opens the campaign at the observation point with the first run just begun, and writes the log of 3.3.

**`stand/session-kit`** takes over the rules of 3.1 for its own text, 3.2 and 3.4 for the scoring sheet, and 3.5 for the marks.

**The interface direction** has the form of 2.1 in its section 3.3, the name of the place as a control in 4.1, and the actions in 8. Its section 2.6 tells three brackets apart: that of a step or a cue, that of the focus, and that of the running Procedure (PAC 5.5).

**Procedures and the Bench** have taken in what a newcomer needs between two firings:

- **The next count can start while the crew still works on the last firing** (BEN 5.7, PAC 3.2). Days and cost stay as they are. It takes one Run Ahead and one start of the clock out of the way.
- **What the inspection finds after that** stops a clock that runs fast and stands on the panel of the go (PAC 3.4, 4.7).
- **The panel of the result has a control "Close",** and is gone after a visit to another place, if the result is kept by then (PAC 5.2). Otherwise a newcomer who comes with a new plan would stand before the old result and not find the start.

**The Record** needs nothing new. Its panel and sentences are used as they stand.

## 4.4 Decided here, and easy to change

- **There are guided steps at the Stand,** one line and seventeen rows (2).
- **The step `call` asks for a look at the Call and not for a Call.** CAM 2.5 has a step "make the Call on chamber pressure". The Call stands at the plan by itself, so it is made in any case, and asking a player to move it would make Gate 1 blind for the one thing it is there to see.
- **The Bench opens when the first test has ended,** whatever came of it, and from then on for good. That is how we read GDD 3.3, which has it open straight after the first firing. "Opens" means that the player can go there. Nothing takes them there by itself. The Record opens at the same moment, the Console is open from the start, and the Manifest comes later (CAM 2.5).
- **The Line comes before the fire** at the first firing, and the number of the band after it (2.6).
- **The campaign opens at the observation point,** and the first step leads to the Console. The other way round, the first picture of the game would be a wall of gauges.
- **One step sends the player outside during the count.** They miss ten seconds of trace, which is all there again when they come back.
- **Plain at first, for everybody** (2.7).
- **No word at the first hand on a control,** except when the gate is late for it (2.8).
- **The invitation doesn't wait for "Keep it"** (2.9), and only the loss of an engine ends it. A shaking engine that lives doesn't, and neither does a crushed tank.
- **A hand on a valve is no "change"** for Gate 1, and is reported beside it (3.2).
- **A player without a failure hasn't passed** the second row of Gate 1, and one who said nothing can pass it by what they changed (3.4).
- **A measured target is met when six of eight meet it** (3.5).
- **The numbers marked as guesses or first figures:** 60 s until a gate is late, 8 s of flame until `closer`, 20 s for an act.

## 4.5 Open points

- **How a second campaign begins** was open here. It is 7.7 now.
- **Other languages.** Each sentence has 25 cells there too. German and French run longer than English, so some will need another sentence and not a translation.
- **The text face** isn't chosen. The widths here are those of B612, which runs wide. If `stand/content` takes a wider one, the script has to run with it.
- **A gate that opens and reads no go** with nothing in the player's hand has no step. The gate's panel shows which row it is.
- **Whoever leaves the Bench by the name of the place** leaves the changed plan there (2.10). If players do that and wonder, BEN 2.1 could let any way back take it along.
- **Names of keys** can be long on some devices. The script measures with "Page Down". A longer one needs a short form.

## 4.6 If the first sessions run late

By 1.2 the first firing and the first explained failure each have about a minute and a half to spare. If players are slower than we guess, these are the things to change, in this order. None of them says more to the player.

1. **The clock could go on at 1x after a Run Ahead,** where it now stands, and at a gate that opens while it runs faster than 10x. That is worth 20 s each time. It would change what the GDD says of an Attention Point (Appendix A), PAC 3.6 and 4.7, technical design 05, section 7, and the sentence about Run Ahead in 2.6. Then the row `clock` could go too.
2. **The row `closer`** can go (2.5).

## 4.7 What the second half needs from others

**`seat/interfaces`**

- **The facts of 5.3 and 6.4,** as those of 2.3, and whether they hold, from the recordings. And the levels of a hint for the log (6.5).
- **The names for the brackets** of 5.5, and `gate.row`, `path.in-air`, `path.burn` and `path.low-point`.
- **One action "accept",** bound to a key, a button of the controller and a click on the offer.
- **Three settings of the player:** "Who flies at first", "No hints", and the list of ended rows by the names of their files.

**Procedures** has added these, for `seat/copilot` and `seat/cockpit` to build:

- **The Copilot does a single verb once after a yes,** such as opening the drogue, without getting its axis for good (6.2, PAC 9.6).
- **A control that was set before the starting Commit isn't in the hand** when the count begins (PAC 9.1). Otherwise the battery, which has to be on first, would stay there through the whole flight.
- **Two controls act before the count,** the battery and the cabin lights (PAC 9.1).
- **The strips show the whole flight until the liftoff,** and go to two minutes then (PAC 9.8).
- **Run Ahead also stops when a vehicle is ready on its pad** (PAC 4.7).
- **The airflow angle has two parts,** up or down and left or right, for the hint that names the side (PAC 8.2).
- **A warning when the capsule falls past the last parachute and none was ever ordered** (PAC 9.9), for a player who has hidden the hints.

**`seat/cockpit`** makes "Who flies" and the row over the abort selectable, and gives the title row of the table its three names (5.7).

**`seat/pull-back`** says when the whole path is in view, draws the part of the path inside the air heavier with "in the air" beside it, and lets a bracket stand around the vehicle, the low point and the next burn.

**`seat/simulator`** shows the same rows and hints as a real flight, and offers the slow clock in both.

**`seat/game`** orders the jobs between the firing of the larger engine and the vehicle on its pad, and begins the hour of Gate 2 when the seat is taken (5.1).

**The interface direction.** The list at the name of the place also has the seat that can be taken, as the control "Take the Seat". Unlike the other entries it acts only while the clock runs, and the move takes some seconds of the campaign (GDD 5.14). The step `take-seat` leads there, and `seat-clock` stands before it because of the clock.

**The audio direction.** A hint is the last in the order of calls (its 5.1), and an offer is text and never a voice.

**The Procedure of the ascent to orbit** (`orbit/procedures`) names the burn that ends the climb and the burn that leads home, so that `last-burn` and `home-soon` can be told, and gives the low point of the path as a reading, `nav.low_point`.

**`orbit/first-hours`** puts "To the pad" on the Bench beside "To the stand" (7.4), and may reword every row of 7.4 and 8.2 after the sessions of the Seat and the Handover, with the script and by the rules of 7.5.

**`release/campaign`** makes the saved states from which the Checkrides start.

**`docking/path`** takes over the order and the list of 8.5.

**The session texts.** They ask for the explained mistake after the flight has ended, and not before. For a flight without one they pick the act to ask about by the table in 5.10, and the replay is ready.

## 4.8 Decided in the second half, and easy to change

- **The rows of a flight stand before those of the Stand** in one list (5.4). There is no second list and no "tutorial flight".
- **The Copilot has all six axes at first, for everybody,** and one step offers the stick where nothing pushes (5.5, 5.7).
- **One gate in flight has a step and the other has none** (5.5). So the second shows whether the first taught anything.
- **The three levels of GDD 8.5 are names for the rows of "Who flies"** and no modes (5.7).
- **No switch for all Help at once** (5.11).
- **Hints only for what is in the player's hand,** at most twice in a flight, and none during a warning or an ending (6.3).
- **Hints are on at first,** and apart from the steps (6.1).
- **A question comes back after 15 s if the act didn't help,** as the next level and not again as a question (6.2).
- **The first flight of a campaign is uncrewed and flown from the desk,** as CAM 2.5 has it, and meets the same rows (5.4, 7.3).
- **One open question more,** `higher`, at the end of the second hour (7.4).
- **"Where you are" comes with every opening of a campaign** and gives no advice (7.6).
- **Rows, sentences and Checkrides belong to the player and not to the campaign,** and the game has no profiles (7.7).
- **A Checkride has no word for failing** and no count of tries, and only a pass ends a row (8.6).
- **After an abort the line is empty** (5.5).
- **`higher` is silent at the Bench and while a run that was handed over is under way** (7.4). That is for Gate 3, which asks whether players leave it alone.
- **The numbers marked as guesses or first figures:** 40 s of notice before a gate, 60 s before the air, 4 s for an answer, the seconds and angles of the hints, 140 km for an orbit that lasts.
