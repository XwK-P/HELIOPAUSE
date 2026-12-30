# 3. What counts as the player's own

Gate 1 asks whether players predict, change something and test again **unasked**, and whether they name the true cause of a failure within five minutes of the alert (GDD 12.2, [production plan, section 6](../../production/production-plan.md#gate-1-the-stand)). Every step on the screen is a chance to spoil that measurement. This document says what the steps leave alone, what is counted, and what is written down for it.

## 3.1 What a step may not say

1. **No step asks for one of the three acts.** None tells the player to move the Call or to say what will happen, to change a value, or to fire again after an engine has burned.
2. **No step names a value of the plan or of a design,** as a hint or as an example. These words appear in none: "throttle", "igniter", "duration", "70 s", "tank pressure", "steel", "holes". Neither do "move the Call", "move it", "change", "again and", "fire again", "guess" and "predict". One thing is left out of this: `give-back` names the control that is in the player's own hand, whatever it is called.
3. **No step says how somebody did,** and none hurries or praises. So none has a word of the lists in REC-14, which are "chance", "probability", "reliability", "score", "grade", "rating", "rank", "streak", "success rate", "correct", "wrong", "mistake", "well done", "blame" and "fault of". Nor has any "must", "should", "easy", "try again" or "congratulations", and none ends with an exclamation mark.
4. **No step names a cause.** `why` says where the answer stands. If the trace is read aloud by the steps, nobody has diagnosed anything.

No sentence of a term has a word of rule 3 either. The second and third rule are checked by a program (TCH-08). Each other language brings its own two lists. The first and fourth are for whoever changes a sentence.

**The invitation asks a question and says two facts.** GDD 12.2 decides that following it doesn't count as being asked, and 3.2 goes by that. We keep its text as bare as it can be all the same: no value, no place where the edge is, and nothing on how to begin. Whoever uses Ask on it gets one sentence more, which names none of these either (2.4). What a player does after it still counts.

**The person beside the player,** if there is one, and the text of the session keep the same four rules. That is for `stand/session-kit`.

## 3.2 Three acts, and when each counts

**A firing,** in this section, is a test in which the engine lit.

| Act | It counts when | It doesn't count when |
|---|---|---|
| **Predict** | The engine lights with a Call that the player set, and that stands off the plan by at least the last digit shown. Set means: they moved it after their last change to the plan, and the recording shows them choose a figure and leave it. Or they say or write before the go what a reading or the engine will do in this firing, in a way that can turn out otherwise and that the screen doesn't say already: "the pumps will burst", "it will hold for 60" | The mark slipped, or was put back. The Call was left over from another plan. They repeat the Line, the Call as the plan set it, or a line of the Margin Sheet: with 70 s these say by themselves that it ends after 59. Or they say "let's see". Or the one who runs the session asked them |
| **Change** | After their first firing, the player changes something at the Bench: a value of the plan, a value of the design, or a limit or a line of the Procedure. And it is in what the next firing lights | It was put back before the count started. Or a hand moved a control on the Console during the run. That is written down and reported beside it |
| **Test again** | The engine lights with that change | The count ends in a no go or a stop, or the engine doesn't light |

**A player passes the first row of Gate 1** when all three have happened at least once in the session. Change and test again belong together: the second counts for the change it tests. A prediction may come before or after them, and in any firing. Where the scorers can't tell whether an act counts, it doesn't.

- **An act that a step asked for never counts.** By 3.1 there is none after the first firing. Before it, steps ask for the start and the go, and so nothing before it counts as a change or as testing again.
- **A Call set in the first firing counts.** The step beside it asks only to select it, and says that it may stay at the plan (2.4).
- **Following the invitation counts** (GDD 12.2).
- **A firing that was taken back** ("Go back") was a firing all the same, for the next change and the next test, and for the steps too (`lit-once`). A prediction for the same firing over again, with nothing changed, doesn't count: the player has seen how it goes, and it goes the same way (GDD 5.9).
- **The strongest evidence is what comes later.** Once the loss of an engine is kept and its trace opened, the screen asks a player who followed the steps for nothing any more, but to start a clock that stands and to help a run that is stuck (`stop`, `give-back`). What they predict, change and fire from then on is theirs without any doubt. The report therefore has two columns, before and after that moment. The pass goes by both together.

**What is left as the player's own,** then, is everything after the first result: which value, how far, what they expect of it, whether they fire, what they make of it, and whether they do it again.

## 3.3 The log of the sitting

In a session with players the game writes the facts of 2.3 to a file as they happen. `stand/game` builds it, `stand/session-kit` reads it, and it lies beside the recording of screen and voice.

- **Only if asked to.** The game does it when it is started with the option for a session and a number for the file. Without it nothing is written, and no menu offers it.
- **It stays on that machine.** The game sends it nowhere.
- **It holds no person.** No name, no text the player typed, no path, and no name of the machine or its user. A unit stands there by its serial number and not by a name that the player gave its design, and a value or a limit that the player wrote into the Procedure by the number of its line. The number of the file is all that ties it to a session.
- **One line for each fact,** as JSON, in the order in which they happened:

```json
{"t": 11.42, "date": "1951-01-01T00:22:11", "fact": "went", "with": {"place": "console"}, "step": "step-in", "term": "Console"}
{"t": 196.03, "date": "1951-01-01T00:25:16", "fact": "go", "with": {"quantity": "runs-at", "value": 15.2, "plan": 16.0, "unit": "bar", "moved": true}, "step": "commit", "term": "Commit"}
```

| Field | Holds |
|---|---|
| `t` | Seconds since the first picture, on the clock of the machine. It runs on while the game is paused |
| `date` | The date in the campaign |
| `fact` | One of the names in 2.3. One that happens has one line each time. One that holds has a line each time it begins and each time it ends, with `"now": true` or `false` |
| `by` | `"itself"`, if an act came without the player (2.3). Otherwise the field is missing |
| `with` | What 2.3 says after "with", by name |
| `step`, `term` | What stood in the two rows just before, or nothing |

The first line also has the version of the game, the size of the window, the size of the text and the language. The dates above are an example.

**What a player says** isn't in it. That is on the recording, and whoever scores the session puts its times on the same clock: `t` 0 is the first picture.

## 3.4 Naming the cause

**The true cause is the last line of the trace:** "the deepest link in the simulation's event log that the engine's instruments could show, beyond the free component and moment" (GDD 12.2). At the Stand that is something that was done, chosen or built, or the use an engine has had. What broke, what an instrument showed, and the state in between are links on the way there. If the trace ends in more than one line, any one of them is enough.

The clock starts at the alert and stops when the player says or writes what the middle column has, in words of their own. No figure and no name of a part is needed. "Because I ran it too long" is enough. "It blew up" isn't, and "it ran dry" isn't yet.

| Way | Enough | Not yet |
|---|---|---|
| Throttle 0.70 | It was throttled down too far | It shook. The pressure was too low for the flame |
| 70 s with the supplied load | It was to run too long for what was loaded | The pumps burst. The tank ran dry |
| 800 kg of alcohol, 45 s | Too little alcohol was loaded, or it was to run too long for it | The pumps burst. The alcohol ran out |
| Igniter 0.12 s late | It was lit too late | It exploded at the start. The pressure jumped. There was liquid in the chamber |
| Oxygen tank at 1.05 bar | The oxygen tank was set to too little pressure | It got weaker. The pump didn't get enough |
| Alcohol gas supply off at ignition | The gas for the alcohol tank was turned off | The tank collapsed. The pressure fell |
| Oxygen feed valve shut after 10 s | The valve was shut | The pumps burst. No oxygen came |
| Oxygen vent open after 10 s | The vent was opened | It got weaker. The pressure went out of the tank |
| Alcohol drained with vent shut and gas off | It was drained, or the vent was shut | The tank collapsed. The pressure fell |
| One engine fired until its bearing fails | It was worn from all the firings, or this one was weaker than most | The pumps failed. It shook more and more |
| Holes of 2.5 mm | The holes were made too fine | It burned through. The chamber rang |
| A wall of steel | The wall was made of steel, or steel can't take it | It burned through. The wall got too hot |
| A wall of 1.2 mm | The wall was made too thin | It burned through. The coolant pushed it in |
| A bell with area ratio 12 | The bell was made too wide | The nozzle broke. The jet left the wall |
| An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar | The skin was made too thin, or the pressure was set too high, or the relief valve opens too late | The tank burst. The pressure was over the limit |

- **For any other failure** the last line of its trace decides in the same way. `stand/session-kit` prints the whole trace of each failure for the scorers, from the saved campaign, also when the player never opened it. For a unit that fails for a flaw of its own that line names the flaw, and naming only the part isn't enough.
- **Reading a line aloud isn't naming.** The player says it in their own words, or draws a conclusion from it, such as "so I'd have to load more".
- **Said before the alert** it counts from the moment at which the player confirms it afterward, and "as I said" does.
- **Of several guesses** the one counts on which they settle. A wrong cause isn't the end: the clock runs on, and the report says how many came before.
- **A silent player** has named the cause when, within the five minutes, they change just the thing that stands at the end of the trace, and in the direction that helps, such as 50 s after 70. What a player did outweighs what they said (production plan, section 6).
- **The game never asks.** No step and no panel does. Before the session its text asks for one thing, in the same words for everybody: to say aloud what they are thinking, all the way through. It names none of the acts of 3.2 and no failure. Six questions come at the end and are too late for this row.
- **Without a recording of the voice** a player can only pass this row by the change. The session's text says so when it asks for consent.
- **The first minute is short.** After a loss the trace opens when the test has ended and the result is kept. For a planned run of 70 s that is some 25 s after the alert, for an engine that explodes at the start about 16 s, and for a wall or a nozzle that breaks there up to 44 s. The five minutes count from the alert all the same.

**A player passes the second row of Gate 1** when they have named the true cause of at least one failure in the session within five minutes of that failure's own alert. The report says of each failure what it was, and whether and when its cause was named, the first one before all. A loss that was taken back is a failure like any other. **A player who had no failure hasn't passed.** They have shown nothing about diagnosing, and the report counts them apart, because the fault may lie with the invitation.

## 3.5 The marks

| Mark | It is the moment of | From |
|---|---|---|
| **First firing** | the first `engine-lit` | the log |
| **Failure** | a test of the player's with a `unit-lost`, or one without it in which a limit was passed and that has a trace (REC 4.2, severity 1). The report says which of the two. A test that the player only stopped is none | the log |
| **Alert** | the `unit-lost` of that test, or its first `limit-lit` if nothing was lost. Each failure has its own | the log |
| **First explained failure** | the first `trace-whole` of a test that is a failure | the log |
| **Cause named** | the end of the sentence that has what 3.4 asks | the recording, by those who score |
| **Own prediction, change, test** | the last `call-moved` before the go, or the sentence. The last `value-changed` before the count. The `engine-lit` | the log, and the recording for what was said and meant |

| Target | Value | Set by |
|---|---|---|
| From the first picture to the first firing | 5 minutes | Production plan, section 6 |
| From the first picture to the first explained failure | 15 minutes | The same |
| From the alert to the cause named | 5 minutes, pauses included | The same. Gate 1 passes or fails by it |
| First firing without a word from outside | every player | Here |
| No step but `fill`, `look` and `invitation` stands for more than a minute while the player acts | every step, for 6 of 8 players | Here, first figure |

- **The first two are measured and don't decide the gate.** Minutes are reported for each player, together with how many of eight are within. We call such a target met when six of eight are.
- **Once sessions have started no target is lowered.** Adding one is allowed.
- **The fifth shows where a sentence fails.** A step that stands while the player does other things wasn't understood, or wasn't wanted. The recording says which.
- **These are targets and not results.** What we know so far is that the times of 1.2 add up if an act takes 20 s. How long a newcomer takes, and whether they understand a single one of these sentences, nobody knows until eight of them have sat down.
