# 3. Commit Gates

A Commit Gate is a point where the player says go or no go before something that can't be taken back (GDD 5.7). Its form on the screen is the interface direction's, section 5. This document says what stands in it, what it does and what it leaves on record.

## 3.1 The two Commits of a firing

| | The starting Commit | The go gate |
|---|---|---|
| Where it is | On the Console, once an article and a plan have been brought to the stand (BEN 2.1) | In the text: the first `gate` that the run reaches |
| Its title | "Start the count" | The words of the line: "Go for firing" |
| What can't be taken back | The plan is fixed, and days of the stand's crew are spent | The engine lights |
| What it asks | Nothing. A plan past a limit can be started like any other | What `needs` says |
| Its number in the text (1.7) | 0 | 48 |
| No go | There is none. Whoever doesn't want to start leaves it | Runs the `else` block |
| On record | A copy of the campaign to go back to, taken just before the go (REC 1.5), and an event 33 | The same |

- **A text without a `gate`** has only the starting Commit, and that is its go gate as well. The engine then lights when the text says so.
- **A second or third `gate`** in the text of a player is a plain gate (3.6).
- **A run that another run began** with `start` has no go gate. Its first gate is a plain one (technical design 05, section 7).
- **On the first day** the starting Commit lies behind the player. The campaign made it with the supplied text and plan (BEN 5.9). There is no copy from before it, so that firing has one way back and not two.

## 3.2 The starting Commit

Its panel stands at the foot of the right column, where every gate's panel stands, as soon as no test runs and the panel of the last result is closed ([5.2](05-the-console.md#52-the-regions)). The steps panel over it has nothing to show then, so it may grow up to the last 3 rows of cells of that column. From top to bottom:

| Part | For the supplied article | Rows | At least |
|---|---|---|---|
| Title | "Start the count" | 1 | 1 |
| Article and units | "Engine 7, oxygen tank 1, alcohol tank 2" | 1 | 0 |
| The Procedure and its version | "Static fire" | 1 | 1 |
| The plan | Each value that differs from its default, as "Run for 70 s, not 30 s". With none: "All eight values at their default" | one for each | 1 |
| Lines past their limit | One line each, the worst first, with the figures of BEN 5.5: "Oxygen: short by 269 kg, dry after 59 s". With none, the closest limit | one for each | 1 |
| What it costs | "384 h before the fire, 344 h after it". Then "Fire 6 January, stand free 9 January". Then "If it breaks: 2 days, 19 if it explodes" (BEN 5.7). While the crew still works on the last firing, one row before these: "First the crew finishes firing 7". With fewer rows this one goes first, because both dates contain it | 3, or 4 while the crew is busy | 1 |
| An open Inquiry that this answers | Its line (REC 5.4) | 1, if there is one | 1 |
| The Call | The default, to move or leave (3.7) | 2 | 1 |
| The answer | The Commit, under its guard | 2 | 1 |

**If the panel is too high,** it gives up one row at a time, always from the first part in this list that has more than its least: what it costs, the plan, the lines past their limit, article and units, the Call, the answer. A part that has fewer rows than lines ends with how many are missing: "3 more are past their limit". One action on such a row shows the whole part over the space for banks and strips. How a sentence fits its row is in 3.4.

**A line past its limit changes nothing about the Commit.** It is named, and the two actions are the same (GDD 5.7, BEN 2.5).

**When it can't be made,** the control is drawn like any other that can't act, and the reason stands beside it. The first that holds is shown:

| Reason | Words |
|---|---|
| A test of the player's own runs here already, or is being got ready | "Firing 8 is under way." |
| A result isn't kept yet, with a loss or without one (REC 1.2) | "Firing 7 waits for your choice." |
| The text has no `gate`, and an inspection of the last firing is still to come | "No gate here. Wait for the inspection." |
| A part has no unit | "No engine of this design has been built." |
| With somebody aboard: a part is of a grounded block (GDD 7.6) | "Block 2 is grounded for crews." |
| Someone in a seat has stopped flying or has died | "Bishop doesn't fly any more." |
| Someone is aboard another flight | "Bishop is on another flight." |
| Someone is hurt or ill | "Bishop is hurt until 30 Sep." |
| Someone is in training | "Bishop trains until 30 Sep." |
| Someone isn't qualified for a text of the plan (GDD 7.6) | "The commander isn't qualified." |
| Someone hasn't finished basic training | "Bishop can't fly yet." |
| It doesn't go on the stand (BEN 5.2) | The sentence of the Bench |
| The text has an error | "Line 63 of the Procedure has an error." |
| Bands are still open (BEN 2.2) | "Bands are being computed." |

**The seven about a crew** are those of the design of the Crew, section 2.4, which has the whole sentence and the way out for each. They are asked for the planned day of the liftoff and not for the day of the Commit.

**It doesn't wait for a free stand.** The crew may still be at work on the last firing, or on one that the program has started (11.5). That one is no reason to refuse. The player's then stands in line behind it, ahead of every test that hasn't begun ([SIT 1.9](../sites/01-the-schedule.md)). The jobs of the new test then queue behind the ones that are booked, and the fire comes on the same day as if the player had waited (BEN 5.7). What the inspection of the last firing finds may then come after the start. Where the player sees it is in 3.4, and what it can end is in 4.4. Only a text without a `gate` has to wait for that inspection: its starting Commit is its go, and a finding after it would come too late.

**What the Commit does,** in this order and at one moment:

1. It copies the campaign as it stands. That is the copy to go back to, so nothing of what follows is in it. If the crew was still at work, its open jobs are. Whoever goes back sees these done once more, and an inspection among them finds the same, because nothing is drawn anew.
2. It makes the version of the text (1.6) and fixes the plan.
3. It books `mount` if a part isn't on the stand yet, then `check_out`, `load` and `count`, all behind what the crew still has to do.
4. It opens the row of the test (REC 1.3) and logs its events (3.8).
5. It creates the run, which waits for the last job.

**The run starts with its first statement,** when the last job is done. Until then no `limit` watches, nothing is read, and neither the mount nor the values of the design are asked for (technical design 05, section 7). So an engine that `mount` has yet to bring to the stand is no error.

There is one Commit for all of it. A part that has to be mounted is a day more in the bill and no question more.

## 3.3 How a condition becomes rows

`needs` is one condition. The panel shows it as rows, and so does the Bench (1.4). A program does it like this:

1. **Cut the condition at every `and`** that stands outside a function and inside no `or` or `not`. `all(A, B)` counts as `A and B`. Each piece is a row, in the order of the text.
2. **Give each row its form,** the first that fits. C is a channel, or one of its `.sigma` and `.age`. E is anything that needs no reading: numbers, values of the plan, values of the design.

| Piece | Name of the row | Limit | Live value |
|---|---|---|---|
| `C < E`, and the other three signs, also with the sides exchanged | C | under, at most, over, at least E, worked out | C |
| `abs(C - E) < T`, `abs(E - C) < T` | C | within T of E, worked out | C |
| The same with `<=` | C | at most T from E, worked out | C |
| `C is S`, `C is not S` | C | S, "not S" | the state of C |
| `C`, a channel that is true or false | C | yes | yes or no |
| Anything else | The sentence of the piece (1.2) | none | "true" or "not true", and under it each channel in it with its reading |

3. **Work out its state.** "Go" if the piece is true. "No go" if it is false or unknown. An invalid reading shows "no reading", and the piece is then unknown, unless it is true without it: of two sides joined by `or`, one is enough (technical design 05, section 6).

**How a number is written.** One that stands in the text keeps its digits and its unit, and so does a value of the plan. One that was worked out has the decimals of its unit (first figures) and is rounded to the nearest:

| Quantity | Decimals |
|---|---|
| Level, mixture, throttle, position, uncertainty of any of them | 3 |
| Pressure | 2 under 10 bar, 1 from 10 bar on, none from 1,000 bar on |
| Time | 2, in seconds |
| Mass, temperature, speed of a shaft, water | none |
| Thrust, flow, vibration | 1 |
| Pressure of the air, inside a cabin and out, in kPa | 1, and none from 100 kPa on |
| Height | 1 in km, none in m under 1 km |
| Speed of a vehicle | 2 in km/s, none in m/s under 1 km/s |
| Load, angle, turn rate, voltage | 1 |

For the supplied firing:

| Row | Limit | Live, for example | |
|---|---|---|---|
| Oxygen level | within 0.01 of 0.905 | 0.904 | go |
| Alcohol level | within 0.01 of 0.901 | 0.903 | go |
| Nitrogen bottles | over 150 bar | 198 bar | go |

**The gate reads go when every row does.** That is the same as `needs` being true. Only `or` and `not` could make a difference, and pieces with these aren't cut.

**The closest row** is named when a gate is passed with nothing past a limit (3.8). For each row with a number, the share that is used is value over limit for a limit from above, limit over value for one from below, and the distance over T for "within". The largest share is the closest. A row whose value or limit is 0 or less, a row of a state and a row of the last form are never the closest. If no row is left, the field stays empty.

## 3.4 The panel of a gate

It is always on the Console, at the lower right, with or without an open gate. From top to bottom:

| Part | When no gate is open | For the go gate | Rows | At least |
|---|---|---|---|---|
| Title and state | The name of the next `gate` in the text | "Go for firing" with "Go" or "No go" | 1 | 1 |
| The rows (3.3) | The same rows with their live values, in dim ink | The same rows, each with its state | one for each, and one more for each channel under a row of the last form | 1 |
| What happens next | What the text waits for: "Opens in about 1 min 20 s" | "Waiting for your Commit". While the gate reads no go, what the Record will say (3.5) | 1 | 1 |
| The way out | – | "No go: Draining both tanks. 1 h 58 min", which is the time left | 1 | 1 |
| What it spends | What the inspection of the last firing has found since the starting Commit, if it concerns this test: "Found at engine 7: a worn bearing" | The first two that there are of these: the same finding, then the worst line of the Margin Sheet past its limit and how many more there are, "Oxygen: short by 269 kg, and 1 more", then the wear, "Engine 7: 0 to 0.22 of a rated life" | 2 | 1 |
| The Call | The Call, which can still be moved | The same | 2 | 1 |
| The answer | Go and no go, both not to be used yet | Go under its guard, and no go | 2 | 1 |

- **Its height is that of the largest gate** of the whole text and stays the same for the whole test. So nothing moves when a second gate with fewer limits comes next (5.7).
- **If that leaves less than 3 rows for the steps,** it gives up one row at a time: first the second row of what it spends, then of the Call, then of the answer. Then the limits: those that read no go stay, then the first of those that read go, all in the order of the text. The last row counts the rest: "2 more are no go, 7 are go". One action on it shows all of them over the space for banks and strips.
- **In one row** what it spends is the first of the three that there is.
- **A finding concerns this test** if it was made at one of its units, if it is a flaw of a subsystem that one of them shares with the unit where it was found (BEN 1.5), or if it takes a line of this test past its limit. The last can come from the wear of a lost engine, which changes what is believed of the others of its design (simulation document 15, PRE-M3). So a flaw that the wreck of engine 7 shows also stands there for engine 8, whatever block that one is of.
- **It stands there from the moment it is made until the go,** also when the player has read its page. So nobody can Commit without having had it in view. With several the worst stands there, with "and 1 more". One action on the row shows it whole, with the date and with what can still be done: "None of the jobs of firing 8 has begun. Stopping the test costs nothing." If the finding puts a `repair` before the count (BEN 5.7), the new date stands there too: "Fire 8 January, not 6 January." The finding counts for this test: its band and its Margin Sheet are worked out once more, and are there before its first job begins. From then on there is no other band, and the test is judged against this one. A Call that the player hasn't moved goes along with the plan. One that they have moved stays where it is, with what the plan now says beside it (REC 2.2).
- **A row of a limit** shows, from the left: its name, the live value, the limit in small letters 9 parts of 28 high, and never under 9 pixels, and in the last cell the mark of its state: a hollow circle for go, a filled one with a stroke through it for no go. It is round because a box is a caution or a warning (4.5). The unit stands once, with the limit. Where there is room, the word "go" or "no go" stands before the mark, and where there is more, the planned value with its band before that. Name, value and mark are never left out.
- **A sentence that is wider than its row** ends at a whole word with an open mark, and one action on the row shows it whole at the place of the wordings (5.5). The sentences printed here for the supplied firing fit at every window and text size.
- **"Opens in about"** comes from the prediction. Where there is none, or when its time has passed, it says "Opens later". What the text waits for just now is in the steps panel (4.1).
- **The way out** of any gate is the first `note` of its `else` block. If it has none, it is the words of the `stop` or `abort` in it. If it has neither, it is "goes on with the text". Where the block starts another text or calls the ending, the rule of [8.8](08-the-first-flight.md#88-the-gates-and-the-ways-out) says what is shown.
- **After the go gate,** when the text has no further gate, the panel keeps the answer that was given, with its time, and the locked Call. The place never becomes empty, and nothing else uses it until the test has ended.

## 3.5 Go, no go, and going past a limit

**No go** is a plain control. It acts at once and runs the `else` block, also while every row reads go.

**Go at the go gate is always under the guard,** because it lights an engine. At a plain gate that reads go it has none (interface direction, section 5).

**When the gate reads no go,** go can still be given. That is an override:

- The guard is there at every gate, and the face of the control under it says "Go past the limit" in place of "Commit".
- Over it, in the row "What happens next", stands what the Record will say, with the figures of its sentence (REC 4.6): "On record: alcohol level, 0.85 of 0.891". With several rows past their limit it names the first and counts the others: "On record: alcohol level and 1 more".
- Nothing else is asked: no reason, no signature, no second question. The guard is the question.

**What a player saw is what they get.** The command `Commit` carries a mark, `past`, that is set when the control showed "Go past the limit". The core compares:

| `needs` at that moment | Without the mark | With the mark |
|---|---|---|
| Hold | Go | Go. It is logged as a plain go |
| Don't hold | **Refused.** "Alcohol level is no longer within its limit." The gate stays open | Go past the limit |

- **If the gate turns to no go while the guard is up,** the guard falls shut, and the face changes. The other way round it stays up.
- **The panel shows no go at once** and go only when every row has been go for 0.5 s (first figure), so that a reading at the edge doesn't make it flicker. The core knows no such delay.
- **An answer while paused** is chosen and not yet given (GDD 5.14). It is drawn as chosen, says "Acts when the clock runs", and can be taken back until then. That is the driver's work: the command is sent in the first step after the clock runs again (technical design 02, section 7), and then the table above decides.

## 3.6 What a gate does by itself

| | While `needs` hold and nobody answers | At the end of `within`, holding | At the end of `within`, not holding |
|---|---|---|---|
| The starting Commit | It waits. It has no `within` | – | – |
| The go gate, also if it says `auto` | It waits | Runs its `else` | Runs its `else` |
| `gate hold`, a hold point | It waits | Runs its `else` | Runs its `else` |
| A plain `gate` | It waits | **Goes** | Runs its `else` |
| `gate auto` | **Goes at once** | – | Runs its `else` |

This is technical design 05, section 7, for a test that the player attends. What a test does that the program has started is in [11.9](11-handing-it-over.md#119-while-it-flies-without-the-player).

- **Under 10 s** the time left is shown in tenths, and the shrinking bar begins at 60 s (first figure).
- **When a gate opens that waits for an answer,** the clock goes back to 1x. If it ran at more than 10x it stops, as technical design 05 has it. If the player is in another place, an alert rises (4.7).
- **A gate that commits itself** is passed like any other: it has its event, its copy and its locked Call at the default.

## 3.7 The Call at a gate

A gate names what its Call is about, in the text: `calls runs-at or stops-after`. One name or two. The names are those of REC 2.1. A gate that names none has `next-gate-after`.

- **Which of two is shown first** is REC 2.2, and is not in the text.
- **For a firing the Call belongs to the go gate.** The panel of the starting Commit shows the same one. It can be moved from the Bench on, through the whole count, until the go locks it.
- **The starting Commit has a Call of its own only** if the text has no gate.
- **The Call travels with the answer:** the command `Commit` carries the quantity, its value and whether the player moved it.
- **A no go keeps none.**
- **`calls` changes nothing that happens.** So it stays out of the logic hash of technical design 05, section 11.

## 3.8 What goes on record

Every answer is an event 33, `gate` (REC 3.4), said of the test. Its `detail` names the line of the gate, or line 0. Its `component` names what the row is about: part and channel, as `alcohol.level`, or part and line of the Margin Sheet, as `oxygen.left`. Without it both tanks would look the same, because their quantity is.

| What happened | Rows | `words` | `quantity`, `value`, `limit` | Kind of limit |
|---|---|---|---|---|
| Go, nothing past a limit | One | `go` | The closest row (3.3), its reading, its limit. For line 0 the closest limit of the Margin Sheet | 1; for line 0: 0 |
| Go past limits of the gate | One for each row past its limit | `go-past-limit` | That row | 1 |
| The starting Commit with lines of the Margin Sheet past their limit | One for each line | `go-past-limit` | That line, its value at the mean, its limit | 0 |
| The go, with a line of the Margin Sheet that a finding has pushed past its limit since the starting Commit | One more for each line | `go-past-limit` | The same | 0 |
| No go by the player | One | `no-go` | The first row that reads no go, or empty | 1 |
| No answer in time, and the `else` ran | One | `time-ran-out` | The same | 1 |
| A gate that went by itself | As for a go, with flag 1, "automatic" | | | |

- **For "within"** the `limit` is the end of the range that is nearer to the value.
- **For a row with an invalid reading** `value` is empty. For a row of the last form `quantity`, `value` and `limit` are.
- **An override** is a `go-past-limit` of kind 1. It sets the flag "on an override" in the row of the test (REC 1.3). A plan past a line of the Margin Sheet (kind 0) is no override: nobody went past a rule that they had set. The flag matters for certification (technical design 05, section 11).
- **Lines of the sheet are written at the starting Commit only,** because that fixes the plan. The go gate repeats none of them, and adds only what an inspection has changed since.
- **The starting Commit also writes** one event 44 for each value of the plan off its default (BEN 5.4).
- **The orders that the `else` block gives** are events 32, by Procedure.

**How a test ends** decides its `result` (REC 1.3):

| The run ended | `result` |
|---|---|
| At its last statement | 1, reached its end |
| Inside the `else` of a gate, after an answer no go or when the time ran out: at a `stop`, `abort` or `start` in it, or stopped there by an order or a rule | 2, no-go |
| By `AbortRun`, the player's "Stop the test" (4.4). Also before its first statement, while jobs were still booked | 3, stopped early by an order |
| By a `limit`, by an `abort` in the text, by a `stop` that isn't its last statement, or by a fault of the run: a reading that stayed invalid, an order that was refused, too many orders at once (technical design 05, section 7). Also before its first job, when the inspection finds that a unit of this test is lost (4.4) | 4, stopped early by a rule |
| In any of these ways, with a unit lost | 5, lost |

- **5 stands before all others.** It is for a unit that this test lost. One that the last firing lost, and that only the inspection shows, is lost in that one. A player who answers no go and stops the test while the tanks drain has a no-go. A run that leaves the `else` and goes on with the text is judged by how it ends then.
- **An early `stop`** outside the `else` of a gate is the text's own rule, so it counts as 4. It is no fault and leaves no event of its own. Its words, such as "Too little oxygen", stand in the steps panel and are captioned like a `note` of that text (4.9). A run that ended so hasn't shown that it reaches its end (technical design 05, section 11).
- **When 6,** "went on after a failure", takes the place of 1 is for the Record to say, and 7 is for flights. A flight is several runs, and [8.11](08-the-first-flight.md#811-what-goes-on-record) says which of them counts.
- **A player who stops the engine** by its own control hasn't stopped the run: it reaches its end. The order that is the parent of the event `engine-stopped` says who gave it.
