# 2. The Call

A Call is a prediction that the player makes on the world itself, before going (GDD 5.4). It costs nothing, changes nothing and is never scored. It is there because a trace is worth watching once you have said where it will go.

## 2.1 Three kinds

| Kind | Drawn on | Example |
|---|---|---|
| **A value** | The scale of an instrument or its strip | Chamber pressure 15.8 bar |
| **A time** | A strip of time, a date line | The engine stops after 59.0 s. The probe crosses in 1996 |
| **A place** | The ground, a map, an orbit | Where the capsule comes down |

There is no fourth. Whether something will fail isn't a Call of its own: "it stops after 40 s of 70 s" says so, and more.

**A Call has one quantity** from this list. The list is part of the program and only grows.

| No. | Id | Kind | Shown as | Measured as | From |
|---|---|---|---|---|---|
| 1 | `runs-at` | value, Pa | Runs at | The average of `chamber_pc` over the steady part of the run (2.3) | the Stand |
| 2 | `stops-after` | time, s | Stops after | From the start command to the last moment at which `chamber_pc` read at least half of its planned steady value | the Stand |

Later stages add the peak height, the burnout, the landing point, an arrival and the year of a crossing. Each names its measure in one sentence like these, taken from a reading and never from the truth.

## 2.2 Where and when it is made

**One Call for each Commit Gate that offers one.** The Procedure names the quantity, because only it knows what its gate is about. A gate that names none has no Call. The supplied Procedure for a firing has one Commit Gate, the one that fires, and so one Call.

**At the Stand:**

- **It is there from the plan on.** As soon as a plan stands on the Bench, its Call stands on the strip of chamber pressure, at the plan. It is drawn beside both Commits of a firing (BEN 5.4), and can be moved until the gate passes.
- **It offers two quantities,** "Runs at" and "Stops after". The first is the one shown, unless a line of the Margin Sheet is past its limit. Then the second is, because then the question is when it ends (CAM 2.5, minutes 7 to 15). The player can switch between them, and only the one that is showing at the gate is kept.
- **The default is the plan's own answer:** the measure of 2.1, taken from the predicted trace as drawn, which is the run at the mean (BEN 2.2). For the supplied plan that is 16.0 bar, and 30 s and the tail of the shutdown. For the plan of 70 s it is 59 s, since that is when the Line ends. The Call never makes the player warn the plan of something it knows.
- **When the plan changes, a Call that wasn't moved goes with it.** One that was moved stays where the player put it and is marked "plan now says 16.4 bar".
- **At the go it is locked.** A Call can't be made or moved once its gate has passed.

**In flight** each Commit Gate carries its Call on the gate's panel (interface direction, 5), at the plan, and moving it is never needed to go. A gate that commits itself, and every gate of a delegated flight, keeps the default.

**Some Calls wait for years.** The crossing year of an escape probe is called at its Commit and again at the termination shock, and both are kept (CAM 2.9, 2.12). An open Call stands on the page of its flight and nowhere else asks for attention.

## 2.3 How the outcome is measured

- **By the instruments, in the same way as the default.** The steady part runs from 3 s after the start command to the stop command, or to the moment of `engine-stopped` if that comes first (BEN 5.5). With two sensors on one channel, the channel's own reading is taken, as the Console shows it.
- **When:** at the end of the test (1.2), or when the thing called has happened, whichever is earlier.

| Outcome | When | Words |
|---|---|---|
| `measured` | The reading was there | "Ran at 15.8 bar. Gap −0.2 bar." |
| `not-reached` | It never came to it: no light, or less than 3 s of run for `runs-at` | "The engine did not run long enough to tell." |
| `not-observed` | It may have happened, and no instrument told | "No reading." |

**The gap** is what was measured less what was called, with its sign and unit, rounded like any figure (interface direction, 2.3).

## 2.4 What is shown afterward

On the strip the outcome is marked beside the Call. Below stand three figures and nothing else: what was called, what it was, and the gap. On the page of the test the plan's own value and its band at the gate stand below them in smaller type, for a player who wants to see who was closer.

The game has no words for a good Call or a bad one. It says "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar." in every case, with no color, sound or mark that depends on the size of the gap. The flight controller doesn't mention it.

## 2.5 What is done with it

It is kept, and that is all.

- **No rule reads a Call.** Not certification, not an Envelope, not a band, not a Study, not a capstone, not the clock and not the choice between keeping and going back.
- **No page counts, averages, sorts or ranks Calls,** and none says how many lay inside the band. They can't be exported as a table by the game either, though a program that reads the save can do as it likes.
- **It changes no hash but its own.** Two campaigns that differ only in a moved Call have the same blocks, tests, events, belief and certifications.
- **It travels with a shared recording** if the player includes it, which the export asks. The default is not to.

**One use is welcome:** the page of a test can be opened years later, and there stands what the player thought that evening.

## 2.6 The row of a Call

An open Call stands in the World. When its outcome is known, it is written once to the history.

| Field | Holds |
|---|---|
| `gate` | The event of the gate it belongs to |
| `quantity` | From 2.1 |
| `value` | One number, or two for a place: the coordinates on the ground |
| `plan` | The default at that moment, in the same form |
| `band` | The two edges of the plan's band for this quantity at the gate |
| `moved` | Whether the player moved it |
| `outcome`, `measured`, `when` | From 2.3 |

The value goes with the Commit: the command that passes the gate carries the quantity and the value, so a campaign that is played again from its commands has the same Calls (technical design 01).

## 2.7 Making it without a mouse

The Call is moved by dragging its mark, by the arrow keys in steps of the last digit shown, or by typing a number. It is read aloud as "Call: runs at 15.8 bar. The plan says 16.0". With the Plain wording the strip is a sentence with the number to change in it (interface direction, 3.1 and 9).
