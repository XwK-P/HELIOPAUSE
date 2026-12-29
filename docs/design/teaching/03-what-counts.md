# 3. What counts as the player's own

Gate 1 asks whether players predict, change something and test again **unasked**, and whether they name the true cause of a failure within five minutes of the alert (GDD 12.2, [production plan, section 6](../../production/production-plan.md#gate-1-the-stand)). Every step on the screen is a chance to spoil that measurement. This document says what the steps leave alone, what is counted, and what is written down for it.

## 3.1 What a step may not say

1. **No step asks for one of the three acts.** None tells the player to move the Call or to say what will happen, to change a value, or to fire again after an engine has burned.
2. **No step names a value of the plan or of a design,** as a hint or as an example. These words appear in none: "throttle", "igniter", "duration", "70 s", "tank pressure", "steel", "holes". Neither do "move the Call", "move it", "change", "again and", "fire again", "guess" and "predict".
3. **No step says how somebody did,** and none hurries or praises. So none has a word of the lists in REC-14, which are "chance", "probability", "reliability", "score", "grade", "rating", "rank", "streak", "success rate", "correct", "wrong", "mistake", "well done", "blame" and "fault of". Nor has any "must", "should", "easy", "try again" or "congratulations", and none ends with an exclamation mark.
4. **No step names a cause.** `why` says where the answer stands. If the trace is read aloud by the steps, nobody has diagnosed anything.

The second and third rule are checked by a program (TCH-08). Each other language brings its own two lists. The first and fourth are for whoever changes a sentence.

**The invitation asks a question and says two facts.** GDD 12.2 decides that following it doesn't count as being asked, and 3.2 goes by that. We keep its text as bare as it can be all the same: no value, no place where the edge is, and nothing on how to begin. Whoever uses Ask on it gets one sentence more (2.4), because then the player did the asking.

**The person beside the player,** if there is one, and the text of the session keep the same four rules. That is for `stand/session-kit`.

## 3.2 Three acts, and when each counts

| Act | It counts when | It doesn't count when |
|---|---|---|
| **Predict** | The player passes a go gate with a Call that they moved and that stands off the plan by at least the last digit shown. Or they say or write before the go what a reading or the engine will do in this firing, in a way that can turn out otherwise: "it won't make it to 70" | They read out what the plan says, or say "let's see". Or somebody asked them |
| **Change** | A value of the plan or of the design was changed on the Bench since their last firing, and the change is in the plan or unit that the next go lights | It was put back before the count started. Or the hand moved a control on the Console during the run. That is written down and reported beside it |
| **Test again** | They pass a go gate with that change, and the engine is ordered to start | The count ends in a no go |

**A player passes the first row of Gate 1** when all three have happened at least once in the session, in any order. Change and test again belong together: the second counts for the change it tests.

- **An act that a step asked for never counts.** By 3.1 there is none, so nothing has to be taken off.
- **A Call moved in the first firing counts.** The step beside it says that it may stay at the plan (2.4). Whoever moves it wanted to.
- **Following the invitation counts** (GDD 12.2).
- **The strongest evidence is what comes later.** Once a loss is kept and its trace opened, no step is left to show for a player who followed them: nothing on the screen asks for anything. What a player predicts, changes and fires from then on is theirs without any doubt. The report therefore has two columns, before and after that moment. The pass goes by both together.

**What is left as the player's own,** then, is everything after the first result: which value, how far, what they expect of it, whether they fire, what they make of it, and whether they do it again.

## 3.3 The log of the sitting

In a session with players the game writes the facts of 2.3 to a file as they happen. `stand/game` builds it, `stand/session-kit` reads it, and it lies beside the recording of screen and voice.

- **Only if asked to.** The game does it when it is started with the option for a session and a number for the file. Without it nothing is written, and no menu offers it.
- **It stays on that machine.** The game sends it nowhere.
- **It holds no person.** No name, no text the player typed, no path, and no name of the machine or its user. The number of the file is all that ties it to a session.
- **One line for each fact,** as JSON, in the order in which they happened:

```json
{"t": 11.42, "date": "1951-01-01T21:00:11", "fact": "went", "with": {"place": "console"}, "step": "step-in", "term": "Console"}
{"t": 196.03, "date": "1951-01-01T21:03:16", "fact": "go", "with": {"quantity": "runs-at", "value": 15.2, "plan": 16.0, "unit": "bar", "moved": true}, "step": "commit", "term": "Commit"}
```

| Field | Holds |
|---|---|
| `t` | Seconds since the first picture, on the clock of the machine. It runs on while the game is paused |
| `date` | The date in the campaign |
| `fact` | One of the names in 2.3. A fact that holds is written twice, when it begins and when it ends, with `"now": true` or `false` |
| `with` | What 2.3 says after "with", by name |
| `step`, `term` | What stood in the two rows just before, or nothing |

The first line also has the version of the game, the size of the window, the size of the text and the language. The dates above are an example.

**What a player says** isn't in it. That is on the recording, and whoever scores the session puts its times on the same clock: `t` 0 is the first picture.

## 3.4 Naming the cause

The clock starts at the alert and stops when the player says or writes what the middle column has, in any words. No figure and no name of a part is needed. "Because I ran it too long" is enough, "it blew up" is not.

**The rule behind the table:** it is enough to name what was done or chosen, or the state it led to that breaks the engine by itself, such as an empty tank. It isn't enough to name what broke, or what an instrument showed.

| Way | Enough | Not yet |
|---|---|---|
| Throttle 0.70 | Throttled too far, or too little pressure for a steady flame | It shook. It buzzed |
| 70 s with the supplied load | The tank ran dry, or it was to run longer than there was liquid for | The pumps burst. They ran too fast |
| 800 kg of alcohol, 45 s | The alcohol ran out, or too little was loaded for the time | The pumps burst |
| Igniter 0.12 s late | It was lit too late, or there was already liquid in the chamber when it was lit | It exploded at the start. The pressure jumped |
| Oxygen tank at 1.05 bar | Too little pressure in the oxygen tank, or the pump didn't get enough | It was weak. The pressure sank |
| Alcohol gas supply off at ignition | The gas for the alcohol tank was off, or nothing filled the space that the alcohol left | The tank collapsed |
| Oxygen feed valve shut after 10 s | The valve was shut, or the oxygen was cut off | The pumps burst |
| Oxygen vent open after 10 s | The vent was open, or the pressure went out of the oxygen tank | It got weaker |
| Alcohol drained with vent shut and gas off | It was drained with everything shut, or nothing filled the space that the alcohol left | The tank collapsed |
| One engine fired until its bearing fails | It was worn from all the firings, with or without "and it was a weak one" | The pumps failed. It shook |
| Holes of 2.5 mm | The holes were too fine, or this injector makes the chamber ring | It burned through. It screamed |
| A wall of steel | Steel doesn't take the heat, or doesn't pass it on | It burned through. It got too hot |
| A wall of 1.2 mm | The wall was too thin | It burned through |
| A bell with area ratio 12 | The bell was too wide for the ground, or the jet left its wall | The nozzle broke. It shook |
| An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar | The skin was too thin for the pressure, or too much pressure for that skin | The tank burst |

- **If a unit fails for a flaw of its own,** its trace ends there, and naming that flaw or that part is enough.
- **A wrong cause isn't the end.** The clock runs on, and the first right one stops it. The report says how many came before.
- **The game doesn't know when a cause is named.** No step and no panel asks. If the session needs a question, such as "What happened?", the session's own text asks it, in the same words for everybody and never before the trace is open or four minutes have passed.
- **The first minute is short.** After a loss the trace opens when the test has ended and the result is kept. For a planned run of 70 s that is some 25 s after the alert, and for an engine that breaks while it starts, 44 s. The five minutes count from the alert all the same.

## 3.5 The marks

| Mark | It is the moment of | From |
|---|---|---|
| **First firing** | the first `engine-lit` | the log |
| **First failure** | the first test of the player's with a `unit-lost`, or without one but with a limit passed that has a trace (REC 4.2, severity 1). The report says which of the two | the log |
| **Alert** | the `unit-lost` of that test, or its first `limit-lit` if nothing was lost | the log |
| **First explained failure** | the first `trace-whole` | the log |
| **Cause named** | the end of the sentence that has what 3.4 asks | the recording, by those who score |
| **Own prediction, change, test** | the `go` with a moved Call, or the sentence. The last `value-changed` before the count. The `go` that lights it | the log, and the recording for what was said |

| Target | Value | Set by |
|---|---|---|
| From the first picture to the first firing | 5 minutes | Production plan, section 6 |
| From the first picture to the first explained failure | 15 minutes | The same |
| From the alert to the cause named | 5 minutes, pauses included | The same. Gate 1 passes or fails by it |
| First firing without a word from outside | every player | Here |
| No step but `fill` and `step-in` stands for more than a minute while the player acts | every step, for 6 of 8 players | Here, first figure |

- **The first two are measured and don't decide the gate.** Minutes are reported for each player, together with how many of eight are within. We call such a target met when six of eight are.
- **Once sessions have started no target is lowered.** Adding one is allowed.
- **The fifth shows where a sentence fails.** A step that stands while the player does other things wasn't understood, or wasn't wanted. The recording says which.
- **These are targets and not results.** What we know so far is that the times of 1.2 add up if an act takes 20 s. How long a newcomer takes, and whether they understand a single one of these sentences, nobody knows until eight of them have sat down.
