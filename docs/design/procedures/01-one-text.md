# 1. One text

A Procedure is one text. Everything that shows a Procedure shows this text, and everything that changes one changes this text. There is no second form that could disagree with it (GDD 2.3).

## 1.1 What a player reads, and what they may change where

| Where | Shows | The player may change | From |
|---|---|---|---|
| **The plan,** on the Bench | Each `given` line as a field: name, value, unit, range (1.3) | The values | the Stand |
| **The limits,** on the Bench beside the plan | Each comparison of every gate and of every rule, as one row (1.4) | The numbers in them | the Stand |
| **The code view,** on the Bench | The whole text (1.5) | Every line | the Stand |
| **The steps,** on the Console | The names of the steps, the one that runs in a bracket, and what it waits for (4.1) | Nothing. A running text can't be edited | the Stand |
| **The sentence view,** on the Bench and the Console | The whole text as sentences (1.2) | Read at the Seat. Changed from the Handover on, on the Bench | the Seat |

**Nothing at the Stand needs the code view** (GDD 8.2). A player who never opens it changes the plan and the limits, makes the Call, answers the gates, takes any control by hand and stops the test. That covers every way to break the supplied article that BEN 5.6 lists. What needs the code view until the sentences can be edited: a rule more or a rule less, another order of the steps, and a throttle that changes during the run.

The code view is never announced as a better way. It is one control on the Bench, "Show the text", and the game opens it for nobody unasked.

## 1.2 How a line of code reads as a sentence

Four rules hold for every statement, now and later:

1. **One line, one sentence.** Both views have the same lines in the same order with the same numbers. A block stands under its line in both.
2. **Nothing is left out and nothing is added.** Two lines of code that differ in what they do have two different sentences. If a sentence can't say a part of a line, the sentence is wrong and gets changed. A sentence never says why a line is there. That is what a comment is for, and comments are shown in both views.
3. **Names come from where the thing is named.** A channel is called what its family file calls it, with its part: `oxygen.vent` is "the vent of the oxygen tank". A `given` line is called what the plan calls it. Where no text names a thing, its id is shown with spaces for the underscores.
4. **A number keeps its digits and its unit.** `1200 kg` reads "1200 kg", never "1.2 t". The field shows the same digits.

The sentences of the statements that a firing uses:

| Code | Sentence |
|---|---|
| `given duration: time = 30 s` | Run for: 30 s |
| `limit A else abort "X"` | At all times: if it is no longer true that {A}, stop the test with "X". |
| `on abort:` | When the test is stopped: |
| `step "X":` | {X}, as a heading |
| `set oxygen.vent to open` | Open the vent of the oxygen tank. |
| `set engine.throttle to throttle` | Set the throttle of the engine to {Throttle}. |
| `do engine.start` | Start the engine. |
| `wait 5 s` | Wait 5 s. |
| `wait until A, at most 3 h else continue` | Wait until {A}. After 3 h, go on anyway. |
| `wait until A, at most 3 h else abort "X"` | Wait until {A}. After 3 h, stop the test with "X". |
| `gate "X" calls Q or R needs A within 2 h else:` | Ask for a go: "X". The Call is {Q} or {R}. It needs: {each row of A}. On a no go, or after 2 h: |
| `note "X"` | Say: "X" |
| `stop "X"` | End here: "X" |
| `abort "X"` | Stop the test with "X". |
| `if A:`, `else:` | If {A}: Otherwise: |
| `let x = E` | Call it {x}: {E} |
| `?` | Something is missing here. |

| Expression | Phrase |
|---|---|
| `A < B`, `<=`, `>`, `>=` | A is under B, at most B, over B, at least B |
| `C is open`, `is not` | C is open, is not open |
| `abs(C - E) < T`, `<=` | C is within T of E, at most T from E |
| `A and B`, `A or B`, `not A` | A and B, A or B, it is not true that A |
| `1.2 * engine.design.chamber_pressure` | 1.2 times the engine's rated chamber pressure |
| Any other arithmetic | "plus", "less", "times", "over", with parentheses where the code has them |

- **A switch has a phrase for each of its states,** in the text of its family: an order ("Open the vent"), and what the Record says afterward ("the vent was opened", REC 4.6). Without one, the sentence is "Set {channel} to {state}." A setting can have one too: "Pitch to 90°."
- **An expression with parentheses inside parentheses** is set as a formula under the sentence, with names in place of ids.
- The full list, with the statements of the Seat and later, is in [document 7](07-every-sentence.md).

## 1.3 The plan as fields

The plan is what BEN 5.4 describes: a value for each `given` line. The fields stand in the order of the text.

| A field has | It comes from |
|---|---|
| Its name | The text pack, by the name of the line: "Run for", "Oxygen loaded" (BEN 5.4). So a copy of a text keeps these names. For a line with a name that the pack doesn't know, that name with spaces and a capital |
| Its range, step and unit | **The control that it sets.** If the text has `set C to name`, the field takes range, step and unit of `C`. With several such lines the range is what they have in common, and the step the coarsest |
| Its range, if it sets no control | The schema of the vehicle, by name. For `vehicle/1` that is `duration`: 1 to 600 s in steps of 1 s |
| Its range, if neither knows it | None. Any number of the right unit |
| Its default | The value in the text |

- **A value beyond its range** goes to the nearest end, and the field says so: "The throttle ends at 1.07."
- **A field off its default** is marked, with the default beside it, and one action puts it back. One more puts all of them back.
- **The plan stays with the draft of the assembly** and not with the text (BEN 5.4). So a changed design keeps its plan, and a plan can be flown with another version of the text.
- **When the player picks another Procedure or edits this one,** each value whose name and type are still there stays. The others go, and one line names them.
- **The code view shows the values of the plan** on the `given` lines and the default in the margin. A value typed there goes into the plan like one typed in its field. The default of a line changes only with "Make this the default", which changes the text (1.6).
- **A step that sets a control again** later in the run, such as a throttle that drops after 10 s, belongs to the text. The field then sets the first value, and it says "changes during the run".

## 1.4 The limits as rows

Under the plan stand the limits, in groups: each gate by its name, then the rules under "Stops the test". Each comparison is one row, by the rules of [3.3](03-commit-gates.md#33-how-a-condition-becomes-rows), so that a limit has the same words here as on the gate's panel. Beside the row stand its numbers as fields. For the supplied text there are four rows and four numbers:

| Group | Row | Field |
|---|---|---|
| Go for firing | Oxygen level: within 0.01 of 0.905 | 0.01 |
| | Alcohol level: within 0.01 of 0.901 | 0.01 |
| | Nitrogen bottles: over 150 bar | 150 bar |
| Stops the test | Chamber pressure: under 19.2 bar | 1.2 times the engine's rated chamber pressure |

- **What can be changed is each number that stands in the comparison itself.** If something is done with it, the phrase of 1.2 stands around the field, as in the last row. What comes from the plan or the design is part of the phrase and is changed where it belongs.
- **Beside each row stands what is predicted:** the planned value at that moment with its band, or for a rule the planned worst. So a limit that the plan would break is seen before the Commit: "planned 17.4 bar, up to 17.8".
- **A number has no range here.** A limit that can never be met is allowed, and the gate then reads no go. The row says at once: "The plan doesn't meet this."
- **Changing one changes the text,** so it makes the player's own copy (1.6).

## 1.5 The code view

- **It is the text as it is stored,** laid out by the formatter (technical design 05, section 9), with the number of each statement in the margin (1.7).
- **It is checked while it is typed,** within 100 ms of the last key (first figure), against the assembly on the Bench and the stand that is planned for it. An error stands under its line in one sentence that names what is wrong and what would be right: "The throttle has no unit, and this is a time." "This engine has no reading 'vibration'. Fit the sensor, or take the line out."
- **While there is an error,** the plan, the limits and the sentences show the last good text in dim ink and can't be changed, and no Commit can be made with it. The panel of the Commit says: "Line 63 of the Procedure has an error."
- **Two warnings don't hold back a Commit:** a text without `on abort` ("If this test is stopped, every control stays where it is") and a text without a `gate` ("This test starts at once"). The second kind only waits for the inspection of the last firing, if one is still to come (3.2).
- **Nothing is lost.** The text as typed is kept with the campaign's drafts, with its errors, after each pause of a second.

## 1.6 The supplied text, a copy, a draft, a version

- **The supplied text never changes.** The first change to its lines, by a limit or in the code view, makes the player's own copy. It gets the id `own.static-fire`, then `own.static-fire-2` and so on, and the name "Static fire 2", which the player can type over. The Bench says so once: "This is now your copy. The supplied one is still there." `own` is the pack id of everything that a player writes.
- **A change of the plan makes no copy,** because the plan isn't the text.
- **A draft** is a text on the Bench. It can be changed at any time, survives a rewind and belongs to no test.
- **A version** is a text that has been run. The starting Commit makes it, as a Commit makes a block out of a draft (BEN 1.4). It is the whole text with the defaults on its `given` lines, it never changes again, and it is named by a number that counts up for each id: "Static fire 2, version 3". The same text run again is the same version.
- **What a test records** (REC 1.3) is the id, the version, and the value of every `given` line.
- **The three-part rule of what a change means for a certification** is in technical design 05, section 11, and a later document of this folder has what the player meets of it. At the Stand nothing is certified.

## 1.7 The number of a line

Every declaration and every statement has a number: its place in the text, counted from 1, blocks included. The header, comments, blank lines and `else` have none. In a version it never changes, so an event can name a line for as long as the campaign lives.

- The `detail` of an event (REC 3.2) names a line by the id of the Procedure, the version and this number. The kind of the name is `step`, `gate`, or `line` for any other.
- **0 is the starting Commit.** It is a gate and no line.
- What the player reads is never the number alone: "Run the engine, line 76: Stop the engine."
