# 6. Checks, needs and open points

## 6.1 Checks

An id is never used twice. PRC-01 to 06 already check the language, the machine, a stop by the rule and what each kind of gate does. CON-08, CON-19 and IFC-01 to 21 check the drawn Console, BEN-18 flies the ways to break an engine, and REC-10 and 11 check the ways back. They aren't repeated here. "The fifteen ways" are the rows of BEN 5.6. "The supplied firing" is the supplied article with the supplied text and plan.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| PAC-01 | The text of 2.1 and the tables of 2.2, 2.3, 3.2, 3.4, 4.6, 5.1 to 5.6 against the grammar, against BEN 3.8, 3.9, 4.7, 4.8, 5.3 and 5.4 and against each other: `checks/check_procedures.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| PAC-02 | The file `packs/base/procedures/stand/static-fire.procedure`, and the four changes of 2.6. Compiled against the supplied article, the ten test designs of BEN 3.12 with the supplied tanks, an engine and tanks with the fewest sensors, and with the most | The file is the text of 2.1 to the letter, with 85 numbered lines. It compiles without a message on all 13 articles, and each change does on the supplied one. `engine.chamber_pc[2]` is refused where one sensor is fitted, with the name of the sensor in the message | 2.1, 2.4, 2.6 | Component test |
| PAC-03 | The words the Stand shows for conditions: the 12 of 6.2 | Rows, names, limits and phrases are those printed there: 0 differences | 3.3, 1.2 | Component test |
| PAC-04 | The plan as fields: the 8 lines of the supplied text for the supplied article, and 4 lines of texts made for the test: one that sets the pressure of both tanks, one that sets nothing, one that no text pack names, and one with a value typed past its range | Names, units, ranges, steps and defaults are those of BEN 5.4. The line for both tanks ends at the lower relief pressure, the second has no range, the third shows its id with spaces, and the last goes to the end of its range and says so | 1.3, BEN 5.4 | Component test |
| PAC-05 | Copy, draft and version: a value of the plan changed, a limit changed, the text run twice, a default changed and run, and a way back to before the first run | No copy after the first, one with the id `own.static-fire` after the second, and the supplied text unchanged. One version after two runs, a second after the third. The draft is there after the way back, and its versions are gone | 1.6 | Headless mission |
| PAC-06 | The supplied firing in time, with a stand and engine that answer as BEN 5.3 says: go given 1 s after the gate opens, a no go, and nobody answering | Each order at the time of 2.2, to 10 ms, and the gate opens 155.3 s after the run began, to 0.5 s. The rows of 2.3: 22, 12 and 12 orders, at most 7 at one moment. The third runs its `else` 2 h after the gate opened | 2.2, 2.3 | Component test |
| PAC-07 | "Stop the test" at 200 moments spread evenly from the first statement to 1 s before the last order, each in a copy, half of them with every control in the player's hand but the power and the two verbs | Ordered at the next grid time. 4.0 s later both feed valves, both drains, gas, fills and water are shut or off and both vents open: 200 of 200. The engine is off within 3.3 s of the order. `result` is 3 | 4.3, 4.4, PRP-M7 | Headless mission |
| PAC-08 | The hand on Stop: a seeded overpressure 10 s after the start, with the guard of Stop up, with Stop's guard up and down again, and with the throttle in the hand | The order to stop comes at the same grid time in all three as without a hand | 4.3 | Component test |
| PAC-09 | Taking and giving back: each control but the two verbs and the power, taken at 3 moments (while the tanks fill, at the gate, 5 s after the start) and moved to another state or by 5 steps, and given back 3 s later, while the text moves it in between or doesn't. Go is given 1 s after the gate opens | While it is in the hand no order of the run moves it. After it is given back it stands where the run last wanted it, or stays if the run never wanted anything. Every other control gets the same orders in the same sequence as without the hand, and from the gate on at the same times. A control that was taken where it stood behaves the same. The flag "flown by hand" is set, and each taking is an event 32 | 4.3 | Component test |
| PAC-10 | What may act: every control, `engine.start` and "Stop the test" in each of the 6 rows of 4.2, sent by command | Acts or is refused as 4.2 says, with its words: 0 differences | 4.2 | Headless mission |
| PAC-11 | The answer at the go gate: each pair of "`needs` hold or not" and "with the mark `past` or without" | Go, refused, go, go past the limit | 3.5 | Component test |
| PAC-12 | What the gates leave on record: the plan of 70 s started and fired, a go with 1,200 kg of alcohol asked for and the fill switched off by hand at 1,000 kg, a no go, no answer, a player who answers no go and then stops the test, an early `stop` of the text, a gate whose `else` goes on with the text, the starting Commit of a text without a gate, and four tests started before the inspection of the last firing, with hardware prepared so that it finds nothing, wear at the engine of this test that pushes a line past its limit, a flaw in the wreck of another engine that this one shares, or this engine lost | The rows, words, quantities, components, limits, kinds and results of 3.8, one row for each limit past. The flag "on an override" is set in the second and in no other. The closest row is the one with the largest share. The wear and the flaw stand in "What it spends" from the end of the inspection until the go, and the go with the wear has one row more, of kind 0. The lost engine ends the test before its first job, with the result 4 and 0 h charged | 3.3, 3.8 | Headless mission |
| PAC-13 | The starting Commit: the panel for the supplied plan, for 70 s, and with an engine that must be mounted. The start at once after a good firing was kept, after one that broke the pumps, and with another engine, each beside a copy of the campaign in which the player waited for the free stand. And each of the 7 reasons of 3.2 | The parts, words and rows of 3.2, the bill and the two dates equal to those of BEN 5.7. The copy to go back to has no job, no row and no event of this test. At once or later, the fire comes on the date that the panel gave, the date is the same, and so are the hours of each job. Refused in each of the 7 cases with its words, and with the first when two hold | 3.2, BEN 5.7 | Headless mission |
| PAC-14 | Annunciators in the supplied firing with 20 engines, and in the fifteen ways, each in the first of its campaigns in which the engine or tank does what BEN 5.6 says | None lights in the 20. In the fifteen, those of 6.3 light, in its order, each no earlier than its reading passes the limit of 4.6 and within 20 ms of it. Others may light | 4.6, 6.3 | Headless mission |
| PAC-15 | Lit until seen, with a made reading: past its limit for 0.5 s, for 5 s, twice, and in and out ten times in 5 s, each acknowledged before and after it is back. Then past the limit of the warning while its caution is acknowledged. At 1x, 100x and 1,000x | Lit until it has been back for 1 s and is acknowledged. After that the next time is a new one, so the ten are one. The warning is new. A warning brings the clock to 1x, a caution to 100x at most, until it is acknowledged. The clock never goes up by itself | 4.5, 4.7 | Component test |
| PAC-16 | What is said: the captions of the supplied firing with a go, with a no go, stopped at 14 s by "Stop the test" and by "Stop the engine", stopped by the rule, with an igniter that fails, with a wall that burns through, and with the power off from 10 s on. And the call of a gate with 8 limits, of which 2 and 7 read no go | The lines of 4.9 that belong to each, in their order, each within 0.1 s of what it stands for. "Good test." after the go, after both stops by hand, after the rule and after the loss, and in no other | 4.9 | Headless mission |
| PAC-17 | The layout for the supplied article, one with the fewest sensors and one with the most, at the eight sizes of 5.1, and with gates of 1, 3 and 12 limits. And the short names of 5.5 and 4.6 | The rectangles are those of steps 1 to 10 in 5.6. With 3 limits they equal those that `check_procedures.py rects` lists, to the cell: 0 differences. In all 72, every guarded control, every channel that is always there and "Stop the test" is inside the window, and nothing overlaps. No name is wider than its face | 5.1 to 5.6 | Component test |
| PAC-18 | Nothing moves by itself: the layout and the axis of the strips, read every second of the fifteen ways | One layout from the starting Commit to the panel of the result: 0 changes. One axis from the go until that panel is closed, which holds every reading in between. It only becomes longer, by 10 s at a time, when the test runs past its end | 5.5, 5.7 | Headless mission |
| PAC-19 | The player's changes: each kind of 5.8 that the Stand has, made at one size and read at the other seven. Then the sensor of a moved instrument taken off and fitted again. Then taking away each guarded control and each channel that is always there, moving an annunciator, and changing the gate panel | Bank, row, place, folding and wording hold at all sizes, as far as 5.8 lets them. The annunciators stand where they stood. One line names the change without an instrument, and it is back with the sensor. The last group is refused, each with a reason. The block of the assembly is the same before and after | 5.8 | Component test |
| PAC-20 | The bank of the supplied engine without its `[console]`. And that of a family made for the test, with 40 channels, once without `[console]` and once with a row that names 5 of them | The first is 26 × 13 cells, with the rows that `check_procedures.py` lists. Order of the file, in rows of at most 26 cells. The 5 first, then the rest in the order of the file | 5.4 | Component test |
| PAC-21 | The gauges: read by eye at each of the four, in 100 campaigns, and once with the power off. A Procedure that names one | The figure is a whole division. Over all 400 readings the error has a spread of 1.6% of the full scale, give or take 0.2 points: 1.5% of the gauge, and up to half a division of the eye. The gauges read on without power, when no other instrument does. The Procedure doesn't compile | 5.9, BEN 1.8 | Headless mission |
| PAC-22 | Without the code view: an agent that has only the acts of 1.1 outside it, goes through the first two tables of BEN 5.6, and changes each of the four limits of 1.4 | Each of the 9 ways breaks or shakes the engine as BEN 5.6 says, and each changed limit is the one that acts | GDD 8.2. 1.1 | Headless mission |
| PAC-23 | While the game is paused: a warning acknowledged, a control taken and given back, an answer given at the gate and taken back, and one that isn't, with a level that falls past its limit in the first step after the clock runs again | The sounder is silent at once, and the warning is acknowledged in that step. The control stands as if nothing had happened, and no order is logged. The first answer does nothing. The second is refused, and the gate stays open | 3.5, 4.2, 4.3 | Headless mission |
| PAC-24 | Family files whose `[console]` names a channel that isn't in the file, or one twice | Neither loads, and the message names the row and the channel | 5.4, technical design 06, 7.1 | Component test |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/interfaces` | PAC-01 |
| `stand/procedures` | PAC-02, 03, 04, 06, 08, 09, 11 |
| `stand/content` | PAC-24 |
| `stand/shapes` | PAC-17, 20 |
| `stand/wiring` | PAC-15 |
| `stand/console` | PAC-19 |
| `stand/game` | PAC-05, 07, 10, 12, 13, 14, 16, 18, 21, 22, 23 |

What a machine can't measure is on the feel list: whether the first count feels like a count, and whether a player with a hand on Stop trusts that the hand helps.

## 6.2 Twelve conditions and their rows

For PAC-03. The article is the supplied one, with the supplied plan.

| Condition | Rows: name, limit |
|---|---|
| The `needs` of line 48 | Oxygen level, within 0.01 of 0.905. Alcohol level, within 0.01 of 0.901. Nitrogen bottles, over 150 bar |
| `oxygen.level > 0.5` | Oxygen level, over 0.5 |
| `0.5 < oxygen.level` | Oxygen level, over 0.5 |
| `engine.chamber_pc <= 1.1 * engine.design.chamber_pressure` | Chamber pressure, at most 17.6 bar |
| `oxygen.vent is open and stand.deluge is not off` | Vent of the oxygen tank, open. Water, not off |
| `all(oxygen.level > 0.5, alcohol.level > 0.5)` | Oxygen level, over 0.5. Alcohol level, over 0.5 |
| `oxygen.level > 0.5 or alcohol.level > 0.5` | One row: "oxygen level is over 0.5 or alcohol level is over 0.5", with both levels under it |
| `not engine.pump_temp > 150 K` | One row: "it is not true that pump metal is over 150 K", with the temperature under it |
| `oxygen.gas_pressure - alcohol.gas_pressure < 1 bar` | One row: "gas pressure of the oxygen tank less gas pressure of the alcohol tank is under 1 bar", with both under it |
| `oxygen.level.sigma < 0.02` | Oxygen level, uncertainty: under 0.02 |
| `(oxygen.level > 0.5 and alcohol.level > 0.5) and stand.nitrogen_pressure > 150 bar` | Three rows, in this order |
| `abs(oxygen.gas_pressure - oxygen_pressure) <= 0.2 bar` | Gas pressure of the oxygen tank, at most 0.2 bar from 2.4 bar |

**A reading that several parts have** is named with its part: "Oxygen level", "Gas pressure of the oxygen tank". The family file gives the name, and the text pack a short form with the part, where it has one.

## 6.3 What lights in each of the fifteen ways

For PAC-14. In the order in which they light. "C" is a caution, "W" a warning.

| Way (BEN 5.6) | Annunciators |
|---|---|
| Throttle 0.70 | Chamber C |
| 70 s with the supplied load | Oxygen level W, alcohol level W or both, then chamber W, pump speed W |
| 800 kg of alcohol, 45 s | Alcohol level W, chamber W, pump speed W |
| Igniter 0.12 s late | Chamber W |
| Oxygen tank at 1.05 bar | Oxygen inlet C |
| The alcohol tank's gas off at ignition | Alcohol gas C, alcohol inlet C, alcohol gas W |
| A feed valve shut 10 s after ignition | That liquid's inlet C, chamber W, pump speed W |
| The oxygen vent opened 10 s after ignition | Oxygen inlet C, oxygen gas C |
| The alcohol tank drained with vent shut and gas off | Alcohol gas W |
| The same engine again and again | Vibration C, before the pumps fail |
| Holes of 2.5 mm | Vibration W |
| A wall of steel | Throat wall W, chamber W |
| A wall of 1.2 mm | Chamber W |
| A bell with area ratio 12 | Vibration C, if the nozzle holds until the start has ended. Then chamber W |
| The thin alcohol tank at 7.5 bar | Alcohol gas W |

Eight of these were tried on a small model of our own of the engine and its tanks, with 20 engines each: the first three, the oxygen tank at 1.05 bar, the gas off, the feed valve shut, the vent opened, and the area ratio of 12. So were the supplied firing, whole and stopped after 1.5 s and 14 s, and one at throttle 0.90, and there nothing lit. Where both levels of one annunciator are passed within one step, it lights as the warning.

## 6.4 The six decision tests (GDD 2.6)

| Question | A gate and going past it | Taking a control by hand | The Console and its layout |
|---|---|---|---|
| 1. Which noun? | Procedure | Procedure: the hand gives the same orders | Console, the place and the panel of an Article (GDD 2.5) |
| 2. Prediction, Commit, finding out, hand-over | The Line and the Call beside the limits are the prediction, and the gate is the Commit | It serves the finding out. Giving back is the hand-over | It serves all four |
| 3. Which place? | The Console. Limits are set on the Bench | The Console | The Console |
| 4. Headless, and against what? | Yes, by the commands `Commit` and `NoGo`. No outside reference: the rules are GDD 5.7 | Yes. No outside reference | Yes, the layout is a list. Against our own script, which is no outside reference |
| 5. Help: work or outcome? | Not Help | Not Help | Not Help. The wordings are (GDD 8.1), and change what is read and never what is |
| 6. Feel-review time | The first firing, which is on the list | The same | None |

## 6.5 What this document needs from others

**Articles and the Bench**

- **Two settings of the stand,** agreed: `oxygen_load` "Fill oxygen to" and `alcohol_load` "Fill alcohol to", type `command.setting`, in steps of 1 kg, up to the capacity of the tank that is mounted. The control starts there when a tank is mounted. The fill switch fills to this and keeps it there.
- **The order at the start,** agreed: the oxygen feed valve opens with the filling and not 2 s before the start, because it cools the pump. The gate asks for nothing about the pump's temperature.
- **The rows of 5.4** as `[console] rows` in the files of engine, tank and stand.
- **Phrases** for each control, as in 1.2: one for the order, one for what was done.
- **What valves do when the power goes,** agreed: no order acts. Springs shut the valves of the engine, with the times of an ordinary stop, and it stays off until someone starts it again. The valves of the tanks and of the stand stay where they are (4.8).
- **When the run begins,** agreed: when the booked jobs are done, so the tanks fill at the end of `count` (2.2). And one Commit books `mount` as well (3.2).
- **Each control of tanks, engine and stand goes back to its default** when the crew makes the stand safe (4.2).

**The Record**

- **About 22 orders** in a supplied firing and not 15 (2.3), and one row for each of 6 steps.
- **`past-rule` with an empty `value`** for a reading that stayed invalid (4.10).
- **A line of the Margin Sheet past its limit** is written once, at the starting Commit, with kind 0, and only a row of kind 1 is an override (3.8).
- **There is no no go at the starting Commit** (REC 7.3 left that to us). A player who doesn't want the test doesn't start it, and nothing is on record.
- **`detail` of the events 32, 34 and 42** is the line of the text for what the run does, and the Console for what the hand does (4.10). The number 0 is the starting Commit alone (1.7). `component` of an event 33 names part and channel, or part and line of the Margin Sheet, because both tanks have the same quantities (3.8).
- **REC 4.4 compares with "planned"** for the chamber pressure and the vibration. These two need the measures of 4.6, the pressure asked for and a sound engine's vibration, because a prediction with a wide band would hide a failed start. The planned pressure of a tank is that of 4.5, also after a stop or a no go. Otherwise every early stop would end with the finding that both tanks had lost their pressure. And the pressure that a pump needs at its speed is the formula of 4.6.
- **The state "a control stands somewhere"** (REC 3.6) ends with the test, because the crew then sets every control back (4.2).
- **An order by hand that takes a control where it stands** is an event 32 too (4.3). Otherwise the hand could hold a vent open against the text and leave no trace.
- **An early `stop` in the text** outside a gate's `else` gives the result 4 (3.8). So does a test that ends before its first job, because the inspection of the last firing found one of its units lost (4.4).

**The interface and audio direction**

- **Annunciators** need more than one row of cells: the supplied article has 20 (5.2). They stay one group along the top, each in its place.
- **Two words for a stop,** "Stop the engine" and "Stop the test", with two shapes (4.4).
- **The mark of where the run wants a control** (4.3), for the table of marks.
- **The warning is a level of its own** (4.5), as both directions proposed.
- **The mark of the hand is a control,** the one that gives back (4.3, 5.5).
- **Short names on faces** are measured in the game's small lettering (5.5). If gauges get the drawn lettering of the interface direction, section 2.5, it can't be much wider, or the names need another look.
- **The largest text** is held back in a window that is tall and narrow, so that 30 cells fit across (5.1).
- **The callout for an alert** of the audio direction, section 5.2, isn't used at the Stand. A caution is shown and sounded, and nobody speaks it (4.9).

**The technical design.** What this document adds to the language stands in documents 05 and 06 since the same pull request.

**The simulation**

- **How several sensors make one reading** is written into FLR-M12 by its team (4.8).
- **What a finding of the inspection changes in the belief** isn't settled. Document 10 gives a reading of wear an error of 20% (FLR-M6). Document 15 has a row "Teardown" with 5% (PRE-M3). Which of the two the job `inspect` is, nobody says. 3.4 needs to know, and so does the case with the wear in PAC-12.
- **The predicted trace runs through the whole text from the go on,** with the count before the start and the ten seconds after the last order (4.5).

**The teaching document.** Which wording a newcomer starts with, and whether the first hand on a control needs a word.

## 6.6 Decided here, and easy to change

- A warning is a level of its own, and 30 s is its measure (4.5).
- **The next count can start while the crew still works on the last firing** (3.2, BEN 5.7). Days and cost are the same. Until 29 December the start waited for a free stand. To go back to that, the reason "Busy until 9 January: inspection." returns to 3.2, and what the inspection finds is always known before the start.
- Pressing Start or Stop takes nothing into the hand, and a lifted guard holds back nothing that wants to stop an engine (4.3).
- Touching a control takes it, without a question (4.3).
- Between tests the stand is locked (4.2). Open controls would let a player break a tank with no test on record.
- An override asks for no reason (3.5).
- The ending leaves liquid in the tanks (2.5).
- One Commit books `mount` too (3.2).
- A control stands with its answer, even if that is in the bank of another part (5.3).
- All annunciators keep one place, whatever the Procedure does first and whatever the player moves (5.2).
- "Good test." is said of every test that gave its data, a loss included, as in the sample of GDD 9.2 (4.9).
- The gate panel is as high as the largest gate of the text needs, for the whole test (3.4).
- The times and shares marked "first figure".

## 6.7 Open points

- **How much of the ending should hold back the hand.** Now a hand can't move what the ending has moved until it is over, 4 s at the Stand. A longer ending in flight may need another rule. The document for the Seat decides.
- **A text that a player shares** with another: which article it is shown on, and what is said of limits that make no sense there. That comes with sharing.
- **More than one firing at once.** The first stand has one place. A second stand has a second Console, and nothing here speaks against it.
- **Sentences in other languages.** Phrases are filled from names, so a language that bends its nouns needs more than one form of each (REC 7.5).
