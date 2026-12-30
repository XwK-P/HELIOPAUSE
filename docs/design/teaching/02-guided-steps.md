# 2. Guided steps

The Stand needs steps on the screen. Its first players sit alone. They face some fifty instruments and switches, one of them under a guard, and after the go they have ten seconds to step outside and see the fire. If a player gets lost there, we learn nothing about the game: a failed session would name the idea of predicting when only the screen was at fault.

The smallest form that is enough is one line of text, one bracket and a table of seventeen rows. Hints and Checkrides aren't part of it. They come with the Seat and can go on from the same file.

## 2.1 What a player sees

| Part | What it is |
|---|---|
| **The step** | One line of text: what to do, and why. It stands in the right half of the two rows at the bottom of the frame, beside the captions, in the lower row |
| **The bracket** | It stands around the control that the step means, in the color of the hand. The same mark, small, begins the line of the step, so the two are seen to belong together |
| **The sentence of a term** | When a term of the glossary comes up for the first time, one plain sentence about it stands in the upper row, directly over the step (2.6). It begins with the term |
| **"Hide steps"** | One control at the right end of the lower row. It hides the steps, the bracket and the sentences in one act, and is called "Show steps" from then on. It never moves |

- **In a window under 60 cells wide** there is no room for two halves. The captions take the upper row and the step the lower one, each over the whole width. The sentence of a term stands in the upper row while no caption is there. A caption takes the row at once, and the sentence comes back after it. If a caption needs both rows, the step waits until it is gone. The bracket stays. So the step is always in the lower row and its term over it, at every size.
- **Nothing gives way.** With the captions off or the steps hidden, the other half stays empty, because the frame never moves (interface direction, 4.1).
- **Every sentence fits.** The narrowest place for one is 25 cells (Procedures design, 5.1): 30 less one for the small bracket and four for the control. That is the measure for each sentence of this document and for each translation.
- **There is one bracket at most.** It stands around what the action acts on. For "Step in" that is the stand or the engine, marked over the world. If the control isn't in view where the player is, the bracket stands around the name of the place in the frame, which leads to all other places (4.3).
- **A step names the key or button** that is bound to an action now, on the device that was used last.
- **A step isn't a call on the loop,** and neither is the sentence of a term. They have no speaker and no voice, and are set in the text face. TEST CONDUCTOR says what they always say (PAC 4.9).

The form is the interface direction's (its section 3.3), and it agreed to all of this.

## 2.2 The rule

Each row has facts in `when` and facts in `until`.

1. **A row is open** while every fact in its `when` holds. "not" before a fact turns it around.
2. **A row has ended** for good once a fact in its `until` came true while the row was open, or later. It never comes back, also after a way back to an earlier gate (REC 1.5) and in the next campaign. A row with an empty `until` never ends and shows whenever it is open.
3. **The step that is shown** is the first row of the table that is open and hasn't ended. If there is none, the line is empty.

That is all. So these follow, and nobody has to program them:

| The player | What happens |
|---|---|
| does what the step says | The row ends, and the next open one shows |
| does it while the row is open and another step stands before it | The row ends without having been seen |
| did it once before the row was open, such as Run Ahead while the tanks still filled | The step comes all the same when its row opens, and ends when it is done again |
| does something else | The step stays. Nothing is refused, repeated or timed |
| goes to another place | The step goes with its place, and is there again when the player is |
| hides the steps | Nothing is shown. The rows go on ending as before, so "Show steps" brings the step that fits now |
| starts a second campaign | Only rows that have never ended show |

- **Which rows have ended** is kept with the settings of the player and not with the campaign. One control in the settings, "Show all steps again", forgets it.
- **Steps are on at first,** for everybody. Nobody is asked whether they are new.
- **No step holds anything back.** No control, place, reading or value waits for a step. A player who knows what they are doing can hide them in one act on the first picture, or act and never read one.
- **The core never hears of a step.** Two sittings with the same commands leave the same campaign, with steps or without.

## 2.3 The facts

The list is short on purpose and frozen with the Stand's interfaces. The steps read it, and in a session with players the same facts are written down with their times (3.3).

**What holds.** The first six are the place where the player is.

| Fact | Holds while | Known from |
|---|---|---|
| `at-observation-point` | the player looks at the stand from 1,000 m | the screen |
| `at-engine` | the player looks at the engine from close by | the screen |
| `at-console` | the player is at the Console of the stand, at any depth, or looks at a gauge from there (PAC 5.9) | the screen |
| `at-bench` | the player is at the Bench | the screen |
| `at-record` | the player is in the Record | the screen |
| `at-manifest` | the player is at the Manifest | the screen |
| `run-waits` | a run is there that has begun and isn't being stopped, and its go gate hasn't been answered | the run (PAC 4.1) |
| `gate-shut` | `run-waits` holds, and the go gate hasn't opened yet | the gate (PAC 3.4) |
| `gate-late` | `run-waits` holds, the gate doesn't read go, open or shut, and 60 s of campaign time have passed since the moment for which its opening was predicted when the run began | the run, the prediction |
| `in-hand` | at least one control is in the player's hand | the run (PAC 4.3) |
| `gate-go` | `run-waits` holds, and the go gate is open and reads go | the gate (PAC 3.4) |
| `guard-up` | the guard of the go is up | the screen |
| `firing` | from the go until `engine-stopped`. If the engine never lights, until `test-stopped` or `did-not-light`, and at the latest until `test-ended` | the log of events |
| `burning` | from 8 s after `engine-lit` until the engine is ordered to stop or `engine-stopped` | the log of events |
| `no-test` | no test runs, and none is being got ready | the state of the test (PAC 4.1) |
| `crew-at-work` | a job of the stand is booked and not done, before a firing or after it (BEN 5.7) | the jobs |
| `can-start` | the starting Commit could be made: no reason of PAC 3.2 stands against it. A crew that still works on the last firing is none, unless the text has no gate | the gate of the start |
| `clock-held` | the clock stands and the player didn't pause it: Run Ahead came to its end, or an open gate or a finding of the inspection stopped a clock that ran at more than 10x (PAC 4.7), or a campaign was opened again (7.6). It doesn't hold while the clock waits for the choice after a loss, once the test has ended (REC 1.2) | the driver |
| `result-unseen` | a test of the player's in which the engine lit has ended, and they haven't been at the Console since | the state of the test, the screen |
| `result-in-view` | the panel of a result is on the screen (REC 1.2) | the screen |
| `gap-in-view` | that panel shows a Call with what happened and the gap (REC 2.4). After a no go it doesn't | the screen |
| `lit-once` | an engine has lit in a test of the player's in this campaign, the present one included. It goes on holding when that firing is taken back, like a page that was seen (REC 1.5) | the log of events, the screen |
| `engine-whole` | the Record has a firing of the player's in which the engine lit, that ended with no unit lost, kept or not yet | the Record |
| `loss-waits` | a loss of the player's is observed, and they have neither kept it nor gone back | the log of events |
| `engine-broken` | the Record has a loss of the player's that they kept, and an engine was lost in it | the Record |
| `trace-ready` | the player's last test is kept and has a Why trace: an outcome of severity 1 or more (REC 4.2). If its only outcome is that the player stopped it, the fact doesn't hold. It ends with the next `count-started` | the Record |
| `start-in-view` | the panel of the starting Commit is on the screen | the screen |
| `past-limit` | the Margin Sheet on the Bench has a line past its limit | the screen |
| `new-draft` | the design on the Bench differs from the block it came from | the screen |
| `loss-page` | the page of a test with a loss is open | the screen |
| `heritage-page` | the page of Heritage is open | the screen |

**What happens.** "Act" marks what the player does. Three of them can also come by themselves: a result that keeps itself, a gate whose time runs out, a clock that something stops. Then they are no act. They move no sentence on, and the log says so (3.3).

| Fact | When | Act | Known from |
|---|---|---|---|
| `begun` | The campaign opens, and the first picture stands | act | the log of events |
| `went {place}` | The player goes to another place or view: `observation-point`, `engine`, `console`, `gauge`, `bench`, `record`, `manifest` | act | the screen |
| `to-the-stand` | "To the stand" on the Bench (BEN 2.1). With article, unit and plan. `went console` follows | act | the screen |
| `selected {thing}` | An instrument, the Call or a line of the sheet is selected. `{thing}` is a channel, `call`, or the id of the line | act | the screen |
| `close-up {channel}` | One instrument fills the space (PAC 5.6, two steps closer) | act | the screen |
| `call-moved` | The Call gets another value. With its old value, its new one and the plan's | act | the screen |
| `guard-lifted` | The guard of a Commit goes up | act | the screen |
| `count-started` | A starting Commit is made. With each value of the plan off its default, the units, and the Procedure with its version | act | the command |
| `go` | The go gate is passed. With the Call: its quantity, its value, the plan's value, and whether it was moved | act | the command |
| `no-go` | The go gate is answered no go, or its time runs out | act | the command |
| `control-taken`, `control-moved`, `control-returned` | With the name of the control and where it then stands | act | the command |
| `test-stopped` | "Stop the test" | act | the command |
| `engine-lit`, `engine-stopped`, `did-not-light` | It is observed (REC 4.4). A start with a spike that breaks the engine is `engine-lit` too | | the log of events |
| `limit-lit` | An annunciator lights. With its name and level | | the state of the Console (PAC 4.5) |
| `unit-lost` | The first event of severity 3 or more of a test is observed. With the unit and the part | | the log of events |
| `test-ended` | The test has ended (REC 1.2) | | the log of events |
| `result-kept`, `result-undone` | "Keep it" or kept by itself, "Go back". With the gate | act | the command |
| `result-closed` | "Close" on the panel of the result | act | the screen |
| `ran-ahead` | Run Ahead is used | act | the driver |
| `clock-set` | Any other change of the clock, pause included. With the rate | act | the driver |
| `value-changed` | A value of the plan or of a design, or a limit or a line of the Procedure, is changed on the Bench. With what it was, and the old and new value | act | the screen |
| `trace-opened` | A page with a Why trace is opened. With the test | act | the screen |
| `why` | "Why?" is used on a link, or "Show the whole chain". With the test and the number of links now shown | act | the screen |
| `trace-whole` | Every link up to the end of every branch is shown. With the test | | the screen |
| `asked {thing}` | Ask is used. `{thing}` is a term, a step, a mark or a control | act | the screen |
| `wording-set` | With the instrument and the wording | act | the screen |
| `steps-hidden`, `steps-shown` | With the control of 2.1 | act | the screen |

- **"Known from the screen"** means that the core has no such fact. These are the acts that the Procedures design leaves outside the core (its 4.12).
- **A fact is true for what the player can see** and never for more. No row reads the hidden truth.

## 2.4 The table

This is the first part of `packs/base/text/stand/steps.toml`, to the letter. The keys:

| Key | Means |
|---|---|
| `when`, `until` | The facts of 2.2 |
| `at` | What the bracket stands around, by a name of 4.3. `call` is its mark on the strip, or its rows on the gate's panel where there is no strip |
| `leads` | The place or view to which the step leads. The bracket stands around the name of the place in the frame |
| `words` | The sentence. A name in braces is filled in when the step is shown |
| `at-without-strips`, `words-without-strips` | The same for a window that has no strip (PAC 5.6: at twice the text size, up to 1920 × 1080) |
| `asked` | What Ask on this step shows, in the upper row until the next act. On a step without it Ask shows the first term of 2.6 that names the step in `with` or `given-by`. If there is none either, it answers for the thing in the bracket (interface direction, 3.4) |

```toml
# The guided steps of the Stand, in the order in which they are tried.

[[step]]
id = "clock"
when = ["at-console", "clock-held"]
until = []
at = "frame.clock"
words = "The clock stands still, and nothing you order acts until it runs. Start it: {pause}."

[[step]]
id = "stop"
when = ["at-console", "run-waits", "loss-waits"]
until = []
at = "stop-test"
words = "Something is lost, and the run goes on. Stop the test, and the crew can see what is left."

[[step]]
id = "give-back"
when = ["at-console", "gate-late", "in-hand", "not loss-waits"]
until = ["go"]
at = "hand"
words = "The run waits. Give back {control}, and the run moves it."

[[step]]
id = "step-in"
when = ["at-observation-point", "run-waits"]
until = ["at-console"]
at = "view.stand"
words = "Engine {engine} is on the stand and waits for your go. Step in to its Console: {step-in}."

[[step]]
id = "line"
when = ["at-console", "run-waits"]
until = ["selected engine.chamber_pc", "close-up engine.chamber_pc", "go"]
at = "strip.engine.chamber_pc"
words = "Select the chamber pressure. The dashed Line is what the plan expects of it."
at-without-strips = "gauge.engine.chamber_pc"
words-without-strips = "Select the chamber pressure. The hollow mark on it is the Line: what the plan expects."

[[step]]
id = "call"
when = ["at-console", "run-waits"]
until = ["selected call", "call-moved", "go"]
at = "call"
words = "Select your Call: what you expect. It stands at the plan and may stay there."

[[step]]
id = "fill"
when = ["at-console", "run-waits", "gate-shut", "not loss-waits"]
until = ["gate-go"]
at = "gauge.oxygen.level"
words = "The tanks are filling. Meanwhile, pick any gauge: one sentence says what it measures."

[[step]]
id = "arm"
when = ["at-console", "gate-go", "not guard-up"]
until = ["go"]
at = "gate.guard"
words = "Every row reads go. Lift the guard: the switch under it lights the engine."

[[step]]
id = "commit"
when = ["at-console", "gate-go", "guard-up"]
until = ["go"]
at = "gate.switch"
words = "Throw the switch. The count takes ten seconds, and then the engine lights."

[[step]]
id = "look"
when = ["at-console", "firing"]
until = ["at-observation-point", "at-engine", "engine-stopped"]
leads = "observation-point"
words = "Step out and watch: {step-out}. The light comes at once, the sound three seconds later."

[[step]]
id = "closer"
when = ["at-observation-point", "burning"]
until = ["at-engine", "engine-stopped"]
at = "view.engine"
words = "The engine burns. Pick the flame and step in: {step-in}. There the sound isn't late."

[[step]]
id = "result"
when = ["result-unseen", "not at-console"]
until = ["at-console"]
at = "frame.alert"
words = "The test has ended. Go there: your Call and what happened stand side by side."

[[step]]
id = "start-again"
when = ["at-console", "can-start", "start-in-view", "not lit-once"]
until = ["engine-lit"]
at = "start.guard"
words = "This engine hasn't been lit yet. Start the count, and the crew makes the stand ready."

[[step]]
id = "run-ahead"
when = ["at-console", "crew-at-work", "not no-test"]
until = ["ran-ahead"]
at = "frame.run-ahead"
words = "The gate opens on {opens}. Run Ahead goes there, or to what needs you."

[[step]]
id = "why"
when = ["trace-ready"]
until = ["trace-opened"]
at = "result.open-page"
words = "Open the page of {test}. Its Why trace goes back from what happened, cause by cause."

[[step]]
id = "close"
when = ["at-console", "result-in-view", "not lit-once", "not loss-waits"]
until = []
at = "result"
words = "This test is over. Keep it and close its panel: the start of the next stands behind it."

[[step]]
id = "invitation"
when = ["no-test", "engine-whole", "not result-unseen", "not loss-waits", "not engine-broken"]
until = ["engine-broken"]
leads = "bench"
words = "{fired} engines fired, none broke. {spare} more are ready. What does it take to break one?"
asked = "Any plan can be fired, also past a limit. A broken engine costs days, never the campaign."
```

## 2.5 Step by step

| Step | The control | What the player sees happen | Does it ask for one of the three acts that Gate 1 counts? |
|---|---|---|---|
| `clock` | The clock in the frame | The date runs on, and what the player has chosen at a gate acts (PAC 3.5) | No |
| `stop` | "Stop the test" in the steps panel, under its guard | The run ends, every valve goes where it is safe, and the panel of the result comes after ten seconds (PAC 4.4, REC 1.2) | No |
| `give-back` | The mark of the hand on the control | The control goes to where the run wants it. What the run waited for goes on, and the gate opens and reads go | No |
| `step-in` | The stand in the view, with the action "Step in" | The view moves in, and the Console stands there. In both tanks the level climbs toward its planned mark | No |
| `line` | The strip of chamber pressure, or its gauge where there is no strip | One Plain sentence about it appears. On a gauge, a hollow mark shows the planned value. On the strip the dashed Line shows the whole firing before it has begun, with its band hatched around it (PAC 5.2, 5.5) | No |
| `call` | The mark of the Call on the strip, or its rows on the gate's panel | It says "Call: runs at 16.0 bar. The plan says 16.0", and the figure in it can be changed (REC 2.7) | **No.** It asks the player to look at the Call. It says that the Call may stay where it is, and not that it can be moved |
| `fill` | Any gauge. The bracket stands around the oxygen level, whose bar climbs toward its mark | The sentence of that gauge, such as how much oxygen is in the tank. The bar climbs toward the mark of what the go needs. The step stays until the gate opens, so the wait of about a minute and a half has a reason on the screen | No |
| `arm` | The guard on the gate's panel | The guard goes up, and the switch under it says "Commit". Before that, TEST CONDUCTOR has called the rows and said "Waiting for your go." | No |
| `commit` | The switch under it | "We are go." "Recorders on." Water runs over the deflector, the tanks come up to pressure, "Three. Two. One." | No |
| `look` | The name of the place in the frame, or the action "Step out" | From the whole Console one act leads out, from one bank or instrument one act more for each depth (2.10). The step stays until the player is outside. The stand in the dark, with its lamps and the cloud of the water. The flame lights it, and the roar comes three seconds later. On the Console the test goes on | No |
| `closer` | The flame in the view | The view moves in to the engine: the bright spots stand still in the jet, and the sound comes with the light. The last of the firing is the flare when the engine shuts down | No |
| `result` | "Go there", on the alert | The panel of the result: "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar." Over it the whole trace, along its Line and inside its band | No |
| `start-again` | The guard of the starting Commit | The crew's jobs with their dates | No. It asks for a first firing, and only a player who has had none sees it |
| `run-ahead` | Run Ahead, on the clock | The date runs, over the days in which the crew finishes the last firing and gets this one ready. It stops at the open gate, or when the inspection has found something (PAC 4.7) | No |
| `why` | "Open the page" on the panel of the result, or the name of the place, which leads to the Record, once that panel is gone | What went wrong stands there with "Why?" beside it. Each use of it opens one cause more | No. It says where the answer stands and not what it is |
| `close` | "Keep it" and then "Close", on the panel of a test in which no engine lit. The bracket stands around the panel | The panel of the starting Commit takes its place | No |
| `invitation` | The name of the place in the frame, which leads to the Bench. On the Bench itself there is no bracket | The Bench, with the engine that just fired, its plan, and the limit it comes closest to | It asks a question and names no act (3.1) |

- **Reading steps ask for a look.** Selecting an instrument or the Call changes nothing, so a player can't do them wrong.
- **The look outside is worth a step,** because the Console fills the window and the fire is the thing this game is about. The campaign opens at the observation point for the same reason: whoever stepped in there knows the way back, and the engine is seen in the dark before the first dial is.
- **`fill` can be skipped with Run Ahead,** like any wait. The clock then stops at the open gate, as it does when it was set to more than 10x (PAC 4.7), and `clock` says how it goes on. It stands before all others and comes back each time, because without it a newcomer could throw the switch and see nothing happen. Whoever pauses the game by hand knows it and isn't told.
- **`run-ahead` comes after a starting Commit,** while the crew works. Days lie between that and the open gate: with the supplied engine 2.6, and up to 5.1 when the last firing was just before (BEN 5.7). It never tells anyone to wait before the start, because the start doesn't wait for the crew. After the first Run Ahead it doesn't come again. A clock that was only set faster leaves it standing.
- **`why` belongs to the last test** and goes when the next one begins. While the panel of the result is there it comes first. Later, at the Console, the ways to the next firing stand before it.
- **`stop` is for a tank that is lost while the run waits.** The run would go on filling it for hours.
- **`closer` is the first to go** if the first firing turns out to be crowded. The direction asked for it, so that the engine is seen from close by early on.

**The figures in braces:**

| Name | Filled with |
|---|---|
| `{control}` | The name of the control in the hand in quotation marks, and its part: "Tank pressure" of the alcohol tank, "Fill oxygen" of the stand (BEN 3.8, 4.7, 5.3). With several, the one that was taken last |
| `{engine}` | The number of the engine on the stand |
| `{step-in}`, `{step-out}`, `{pause}` | The key or button that is bound to the action now |
| `{opens}` | The date and time for which the opening of the next gate is predicted |
| `{test}` | The player's last test with its number: "firing 12", or "flight 3" (5) |
| `{fired}` | How many engines the Record has a firing of in which they lit, those from before the campaign included, as a word up to ten. With one, the sentence begins "One engine fired, and it is whole." |
| `{spare}` | How many finished engines have never been fired, in the same form. With one it reads "One more is ready", with none the sentence is left out |

## 2.6 The words of the glossary

GDD 8.4 asks that a term gets one plain sentence beside it when it first appears in guided play, and that the player can call it back.

**The first time.** Of the terms that haven't been given yet, two kinds are tried in this order, each from the top of the list: first those whose `with` names the step that is shown, then those whose `when` holds. The first that is found stands over the step. A term has been given once its sentence was on the screen and the player has acted since (2.3). So there is never more than one, and the player's own pace moves them on. With the steps hidden none appears.

**`given-by`** names a step whose own sentence already says what the term means. The term has been given as soon as that step has been shown.

**Getting it back.** Ask on the word, wherever it stands, shows its sentence again in the same row, also with the steps hidden, until the next act. Ask works on every word of this list from the first picture on, whether it has been given or not. A sentence that was shown by Ask has been given.

**The Line comes before the fire, and the number after it.** GDD 8.4 wants every idea felt first, then seen, then numbered, and names the sound and the plume as the first of these. At the first firing one thing has to come earlier: a prediction that is shown after the fact is none, so the Line stands there before the go. The band with its 99 of 100, which is the number, waits until the engine has burned.

```toml
# The words of the glossary at the Stand, in the order in which they are tried.

[[term]]
name = "Console"
with = ["step-in"]
words = "The Console: the place where you run a test, on a panel made for what stands there."

[[term]]
name = "Line"
given-by = "line"
words = "The Line: what the plan predicts, drawn dashed beside the solid trace of what is measured."

[[term]]
name = "Call"
with = ["call", "result"]
words = "The Call: your own prediction, made before the go. It is kept beside what then happened."

[[term]]
name = "Commit Gate"
with = ["arm"]
words = "A Commit Gate: a go or no-go point. Its limits were set beforehand, and each row is one."

[[term]]
name = "Commit"
with = ["commit"]
words = "Commit: the one act that makes a prediction real, and spends time and hardware on it."

[[term]]
name = "alert"
with = ["result"]
words = "An alert: something needs you. Nothing opens by itself, and \"Go there\" takes you to it."

[[term]]
name = "gap"
when = ["gap-in-view"]
words = "The gap: what happened, less what was predicted. Every gap has a physical cause."

[[term]]
name = "band"
when = ["gap-in-view"]
words = "The band: the hatching. 99 of 100 runs with sound hardware stay inside it to the end."

[[term]]
name = "Record"
when = ["gap-in-view"]
words = "The Record: what came back from every test, and what the agency knows from it."

[[term]]
name = "Bench"
when = ["at-bench"]
words = "The Bench: the place where engines, tanks and the plan of a firing are designed."

[[term]]
name = "Margin Sheet"
when = ["at-bench"]
words = "The Margin Sheet: one line for each limit, and how close this design and plan come to it."

[[term]]
name = "limit"
when = ["at-bench", "past-limit"]
words = "A limit of the sheet: what a part was designed to stand. Past it, a plan can still be fired."

[[term]]
name = "block"
when = ["at-bench", "new-draft"]
words = "A block: one version of a design. A draft that differs becomes a new one when it is built."

[[term]]
name = "Run Ahead"
with = ["run-ahead"]
words = "Run Ahead: the clock runs fast to the next moment that needs you, and stops there."

[[term]]
name = "Procedure"
when = ["at-console", "start-in-view"]
words = "A Procedure: anything done over time, written as steps. What you start here is one."

[[term]]
name = "Why trace"
with = ["why"]
words = "The Why trace: what led to this, as far as instruments saw it. There it ends, and says so."

[[term]]
name = "Inquiry"
when = ["loss-page"]
words = "An Inquiry: the agency's file on why something failed. Keeping a loss opens one."

[[term]]
name = "Last Good Moment"
when = ["loss-page"]
words = "The Last Good Moment: the last point at which another act would still have prevented it."

[[term]]
name = "Heritage"
when = ["heritage-page"]
words = "Heritage: what the agency knows about its hardware, and the tests that showed it."
```

- **The names are those of the GDD's glossary.** The sentences say the same as its definitions, for somebody who has never seen one. The Line gets its sentence in the words of the step itself.
- **Other terms of the glossary** that a player can meet at the Stand by looking around, such as Article or Simulator, have a sentence for Ask too. `stand/content` writes them from the glossary, in the same form and within the same width. They never come up by themselves.

## 2.7 The wording a newcomer starts with

**Every instrument is set to Plain at first, for everybody.** On a Console that hides nothing: the faces always show the Working form, with Line, band, figure and unit, and the wording decides only what the one line of a selected instrument says (PAC 5.5). So a newcomer who picks a gauge gets a sentence, and sees beside it what the sentence was made from.

- **Raw is there from the first picture,** one action on the selected instrument (PAC 5.8). A setting, "Wording at first: Plain, Working or Raw", does it for every instrument that hasn't been set by itself.
- **The Plain sentence says how a reading stands to its Line** in words that are the same everywhere (interface direction, 3.1). "As planned": it is off the plan by at most half of what the band allows on that side. "High but inside the band", or "low": by more, and still in it. "Outside the band since 14.2 seconds": with the time since it left. The half is a first figure. A reading without a Line gets no such word.
- **It holds for the Why trace too** (REC 4.3), and for whatever else gets three wordings later.
- **This setting is the player's** and holds on every Console, also on that of a new engine. A wording that was chosen for one instrument belongs to the Console of its assembly and goes along with that (PAC 5.8).

## 2.8 The first hand on a control

**It gets no word of its own.** Moving a control takes it (PAC 4.3). The mark beside it says "By hand. Give it back.", and the panel of the steps names what is in the hand. A third sentence would say the same again, and most hands on a control are curious and do no harm.

**One case needs a step,** and that is `give-back`. A player who shut a filling valve out of curiosity may sit before a gate that never opens, for up to three hours of the stand's time, with nobody to ask. So if the gate doesn't read go a minute after its time, and something is in the hand, a step says both.

If the sessions show that players fight with the run over a control, a row can be added to the table. That needs no program.

## 2.9 The invitation

GDD 8.4 has the game invite the player "to find where that engine breaks, straight after the first successful firing", and says that the failure must not be scripted.

> Seven engines fired, none broke. Three more are ready. What does it take to break one?

- **The moment:** as soon as the player has seen the result of a firing in which their engine came back whole. Nothing else has to be done first, such as keeping the result. It is the last row of the table, so any step that is needed goes first.
- **The words** say two facts and ask a question. The facts take away what holds a careful person back: an engine isn't precious here. The question doesn't say that breaking one is good, or that anybody expects it, and it names no act and no value.
- **The way there** is the bracket around the place's name, since the Bench is where a plan is changed. Whoever breaks the engine by hand at the Console has answered the question as well.
- **It isn't a task.** Nothing counts, rewards or closes it. It ends when the loss of an engine has been kept, and else stays, or goes with "Hide steps". A crushed tank or a shaking engine doesn't answer its question.
- **It isn't said on the loop.** TEST CONDUCTOR would hardly ask it, and a voice would make it an order.

## 2.10 Going in and out

Three steps use "Step in" and "Step out" (interface direction, section 8). The Stand has five depths, and each act goes one further:

| From | Step in leads to | Step out leads to |
|---|---|---|
| The observation point | what is picked. With nothing picked, and with the stand, that is the Console. With the engine picked it is the engine from close by | – |
| The engine from close by | the Console | the observation point |
| The Console, whole | the bank or strip that is selected | the observation point |
| One bank or strip | the instrument that is selected | the whole Console |
| One instrument | – | its bank, or the whole Console for a strip |

- **On the first picture nothing is picked,** so the first act of the game leads to the Console, whatever the player has or hasn't pointed at.
- **The engine can be picked** from the observation point at any time. The step says so once it burns.
- **None of these closes anything.** The Console goes on while the player is outside, and a panel that stood there still stands there.
- **From the Bench** "To the stand" leads to the Console and takes the plan along (BEN 2.1). The name of the place in the frame leads there too, but it takes nothing along: the starting Commit then has the plan of the last time, and says which values are off their default.
