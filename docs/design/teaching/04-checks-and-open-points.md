# 4. Checks, needs and open points

## 4.1 Checks

An id is never used twice. These check what a machine can: that the sentences are the ones printed here, that they come at the right moment, fit, and stay out of the measurement. Whether anybody learns anything from them, only the sessions of Gate 1 can show.

IFC-20 checks later that every glossary term can be asked for everywhere. TCH-10 is its small beginning at the Stand. REC-14 looks for words of judgment in the texts of the Record, and TCH-08 does the same here.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| TCH-01 | The tables of this folder against each other, against the glossary of the GDD, REC 4.11 and PAC 6.3: `checks/check_steps.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| TCH-02 | The file `packs/base/text/stand/steps.toml` | Its steps and terms are those of 2.4 and 2.6, to the letter and in their order. Every fact in it is on the program's list, every place it names for a bracket exists on the supplied article, and every name in braces is filled: 0 left over | 2.3 to 2.6 | Component test |
| TCH-03 | The rule: every sequence of `checks/sequences.toml`, fed to the program as facts | The step and the term named there after each moment: 0 differences | 2.2, 2.6 | Component test |
| TCH-04 | An agent that has only the lines on the screen and the acts of 2.3. It does what a step says after 20 s, leaves the Call, and at the invitation sets 70 s on the Bench, or in a second run throttle 0.70 | In the first firing the engine lights within 5 min. The trace is whole within 15 min, in both runs. No step stays that it couldn't follow. This says that the way exists, and nothing about newcomers | Production plan, section 6. 1.2 | Headless mission |
| TCH-05 | The commands of the first run of TCH-04, sent again with the steps hidden from the first picture | The hash of the campaign is the same at the end | GDD 8.1. 2.2 | Headless mission |
| TCH-06 | "Hide steps" on the first picture, in each place, with mouse, keys and controller. Then through the first firing, and "Show steps". Then the game is closed and opened again | One act. No step, bracket or sentence of a term is drawn until they are shown again, and then the one that the rule gives. The choice and the ended rows are there after the restart | 2.1, 2.2 | Component test |
| TCH-07 | Every step and term as drawn, at the eight window sizes of PAC 5.1, with captions on and off, with a caption of one row and of two | Every sentence is whole, in its row, and within 25 cells. Nothing else is covered. There is one bracket at most, at least 2 cells wide, around the thing that `at` or `leads` names, or around the place's name when that isn't in view. With a caption of two rows in a window under 60 cells the step waits | 2.1 | Component test |
| TCH-08 | Every sentence of the steps in the text pack, in each language, against the lists of 3.1 | No word of either list | 3.1 | Component test |
| TCH-09 | The log of the sitting: the two runs of TCH-04 with it and without it, once with a pause of 30 s and once with a file number typed as a name with spaces | Every fact of 2.3 that happened is in it once, in order, within 0.1 s, with what "with" asks for. The pause is in `t`. The campaign's hash is the same with and without. Without the option there is no file. No path, no name of a user or machine, no typed text. A file number that isn't a number is refused | 3.3 | Headless mission |
| TCH-10 | Ask on each term of 2.6 in each place where its word stands, with steps shown and hidden, and before and after its first time | Its sentence, in the row of 2.1, until the next act | GDD 8.4. 2.6 | Component test |
| TCH-11 | A new player's settings: the first line of each instrument and of the first Why trace. Then one act to Raw, 1 s after the first picture of the Console. Then a second engine is mounted | Plain everywhere. The Raw line at once. The wording chosen is still there on the second engine | 2.7. GDD 8.4 | Component test |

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
- **The driver says** when the clock stands and when it runs, and when it was asked to run faster.

**`stand/console`**

- **The line, the bracket and "Hide steps"** as in 2.1, and the sentence of a term in the row over the step.
- **Names for the brackets:** `view.stand`, `view.engine`, `strip.{channel}`, `gauge.{channel}`, `call`, `hand`, `gate.guard`, `gate.switch`, `start.guard`, `result.open-page`, `frame.alert`, `frame.clock`, `frame.run-ahead`, and the places for `leads`.
- **The name of the place in the frame is a control.** It lists the four places, always in the same order, each with one line saying what opens it if it is still closed. The entry of the Console names the Console. The views, such as the observation point, stand in a second group. Going there is a move and "Back" undoes it, it works while the game is paused, and it covers neither clock nor alerts.
- **Run Ahead at the Stand.** The clock needs it from the first evening, because a second firing is five days away.

**`stand/content`** writes `packs/base/text/stand/steps.toml` from 2.4 and 2.6, and the sentences for the other terms that Ask can meet at the Stand.

**`stand/game`** joins facts, steps and frame, keeps which rows have ended with the player's settings, opens the campaign at the observation point with the first run just begun, and writes the log of 3.3.

**`stand/session-kit`** takes over the rules of 3.1 for its own text, 3.2 and 3.4 for the scoring sheet, and 3.5 for the marks.

**The interface direction.** It has agreed to the form of 2.1 and to the name of the place as a control, and will take both into its sections 3.3, 4.1 and 8. One thing is left for it: **three brackets have the color of the hand.** That of a guided step, that around controls the Procedure has just moved (PAC 5.5), and the mark of the focus. They need to be told apart at a glance.

**Procedures and the Record** need nothing new. Their panels and sentences are used as they stand.

## 4.4 Decided here, and easy to change

- **There are guided steps at the Stand,** one line and fifteen rows (2).
- **The step `call` asks for a look at the Call and not for a Call.** CAM 2.5 has a step "make the Call on chamber pressure". The Call stands at the plan by itself, so it is made in any case, and asking a player to move it would make Gate 1 blind for the one thing it is there to see.
- **The campaign opens at the observation point,** and the first step leads to the Console. The other way round, the first picture of the game would be a wall of gauges.
- **One step sends the player outside during the count.** They miss ten seconds of trace, which is all there again when they come back.
- **Plain at first, for everybody** (2.7).
- **No word at the first hand on a control,** except when the gate is late for it (2.8).
- **The invitation doesn't wait for "Keep it"** (2.9), and a shaking engine that lives doesn't end it.
- **A hand on a valve is no "change"** for Gate 1, and is reported beside it (3.2).
- **What counts as the cause** for each way (3.4).
- **A measured target is met when six of eight meet it** (3.5).
- **The numbers marked as guesses or first figures:** 60 s until a gate is late, 8 s until the flame is steady, 20 s for an act.

## 4.5 Open points

- **How a second campaign begins** for a player whose rows have all ended is for the second half, with hints and Checkrides.
- **Other languages.** Each sentence has 25 cells there too. German and French run longer than English, so some will need another sentence and not a translation.
- **The text face** isn't chosen. The widths here are those of B612, which runs wide. If `stand/content` takes a wider one, the script has to run with it.
- **Names of keys** can be long on some devices. The script measures with "Page Down". A longer one needs a short form.

## 4.6 If the first sessions run late

By 1.2 the first firing has a minute and a half to spare, and the first explained failure little more than a minute. If players are slower than we guess, these are the things to change, in this order. None of them says more to the player.

1. **The count could be started while the crew still works on the last firing,** and its jobs would queue. That takes one Run Ahead and one start of the clock out of the way, 45 s in our table. It is a change to PAC 3.2 and BEN 5.7.
2. **The clock could go on at 1x after a Run Ahead that the player asked for themselves,** where it now stands. At the gate that is worth 20 s. It is a change to technical design 05, section 7.
3. **The row `closer`** can go (2.5).
