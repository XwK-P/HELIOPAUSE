# 4. Checks, needs and open points

## 4.1 Checks

An id is never used twice. These check what a machine can: that the sentences are the ones printed here, that they come at the right moment, fit, and stay out of the measurement. Whether anybody learns anything from them, only the sessions of Gate 1 can show.

IFC-20 checks later that every glossary term can be asked for everywhere. TCH-10 is its small beginning at the Stand. REC-14 looks for words of judgment in the texts of the Record, and TCH-08 does the same here.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| TCH-01 | The tables of this folder against each other, against the glossary of the GDD, REC 4.11 and PAC 6.3: `checks/check_steps.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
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

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/interfaces` | TCH-01 |
| `stand/content` | TCH-02, 08 |
| `stand/console` | TCH-07 |
| `stand/game` | TCH-03, 04, 05, 06, 09, 10, 11 |

TCH-07 is written before the text file exists, so its test takes the sentences from 2.4 and 2.6.

What a machine can't measure is on the feel list: whether the steps are felt as a hand on the shoulder or as a leash, and whether the invitation is heard as one.

## 4.2 The six decision tests (GDD 2.6)

| Question | The guided steps | The log of the sitting |
|---|---|---|
| 1. Which noun? | None of its own. They are words over the Console, the Procedure and the Record | None. It isn't part of the game a player has |
| 2. Prediction, Commit, finding out, hand-over | They lead through the first three once, and then are silent | It measures them |
| 3. Which place? | All of them, in the frame | None |
| 4. Headless, and against what? | Yes: facts in, a row out. No outside reference | Yes. No outside reference |
| 5. Help: work or outcome? | Help. They change what a player has to find out alone, and no command | Neither |
| 6. Feel-review time | The first firing, which is on the list | None |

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

**The interface direction.** It has agreed to the form of 2.1 and to the name of the place as a control, and will take both into its sections 3.3, 4.1 and 8. One thing is left for it: **three brackets have the color of the hand.** That of a guided step, that around controls the Procedure has just moved (PAC 5.5), and the mark of the focus. They need to be told apart at a glance.

**Procedures.** Two sentences for its 5.2, agreed, and they follow in a pull request of their own:

- **The panel of the result has a control "Close"** in its first row. It works once the result is kept.
- **A panel that stood there when the player left for the Bench, the Record or the Manifest is gone when they come back,** if the result is kept by then. Until now it stays until the player closes it, and a newcomer who comes with a new plan would stand before the old result and not find the start.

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

- **How a second campaign begins** for a player whose rows have all ended is for the second half, with hints and Checkrides.
- **Other languages.** Each sentence has 25 cells there too. German and French run longer than English, so some will need another sentence and not a translation.
- **The text face** isn't chosen. The widths here are those of B612, which runs wide. If `stand/content` takes a wider one, the script has to run with it.
- **A gate that opens and reads no go** with nothing in the player's hand has no step. The gate's panel shows which row it is.
- **Whoever leaves the Bench by the name of the place** leaves the changed plan there (2.10). If players do that and wonder, BEN 2.1 could let any way back take it along.
- **Names of keys** can be long on some devices. The script measures with "Page Down". A longer one needs a short form.

## 4.6 If the first sessions run late

By 1.2 the first firing has a minute and a half to spare, and the first explained failure less than one minute. If players are slower than we guess, these are the things to change, in this order. None of them says more to the player.

1. **The next count can start while the crew still works on the last firing,** and its jobs queue. That takes one Run Ahead and one start of the clock out of the way, 45 s in our table, and changes neither days nor cost. This one is agreed and doesn't wait for the sessions. It follows in a pull request of its own, with BEN 5.7 and PAC 3.2, 3.4, 3.8, 4.4 and 4.7, and with the table of 1.2.
2. **The clock could go on at 1x after a Run Ahead,** where it now stands, and at a gate that opens while it runs faster than 10x. That is worth 20 s each time. It would change what the GDD says of an Attention Point (Appendix A), PAC 3.6 and 4.7, technical design 05, section 7, and the sentence about Run Ahead in 2.6. Then the row `clock` could go too.
3. **The row `closer`** can go (2.5).
