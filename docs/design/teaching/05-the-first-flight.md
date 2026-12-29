# 5. The first flight with a person aboard

The Seat's flight: up through the air to about 190 km and back into the sea, in a quarter of an hour, with the player in the seat. Its Procedures, its cockpit and its gates are [Procedures 8](../procedures/08-the-first-flight.md) and [9](../procedures/09-the-cockpit.md). This document has what leads a newcomer through it: the steps and the sentences word for word, who flies, and what they can learn from what goes wrong. Hints are in [document 6](06-hints.md).

The target is the Seat's own: a newcomer with Help on finishes the flight within an hour, best in about 45 minutes, and can explain one mistake they made (GDD 12.3; [production plan, section 6](../../production/production-plan.md#gate-2-the-seat)).

## 5.1 The shape of it

| Part | Who leads | What the player learns |
|---|---|---|
| **The larger engine, on a larger stand** | The seventeen steps of 2.4, as they stand there | What a newcomer of the Stand learns. This engine will be beneath them later |
| **The count,** in the seat | The steps | The cabin is alive because of what they switched on. Where the flight will go. Who flies. How to get out |
| **The climb,** about two and a half minutes | The flight. Two steps at most | The air is something a gauge can lose. A gate in flight asks once and doesn't wait long |
| **Above the air,** five minutes | The player. Three steps, none of them pressing | Why they come back down. What a stick does where there is no air |
| **The way down** | Whoever has the stick | To hold one thing steady while everything shakes |

- **The engine comes first** because nobody should sit on an engine they have never seen burn. Puyang decided that on 29 December. It is the same family as the Stand's and a larger block (5.13). For a newcomer it is also the calm place in which they meet the Line, the Call, the guard and the gate, so the flight needs no step for these but one look at each.
- **Its firing isn't part of the hour.** Gate 2 measures the flight. The hour begins when the player takes the seat.
- **The rows of the invitation come after those of the flight** (5.4). Whoever wants to break the larger engine first may, and loses days.
- **Nothing here is a lesson with an end.** The steps are gone after one flight. What the player does in the second flight is up to them.

## 5.2 Minute by minute

One player who does what the steps say and nothing else, and leaves the flying to the Copilot until a step gives them the stick. Each act takes them 20 s with the reading of its sentence, as in 1.2, and the answer at the gate for the tower 4 s, because the step for it stands there 40 s before. Run Ahead passes the filling in ten seconds. The gyros take two minutes to level, and the pad fills 10 kg/s. These five are guesses. The flight itself is the table of PAC 8.7.

<!-- flight times: written by checks/check_steps.py -->

| At | What happens | The step that then stands there |
|---|---|---|
| 0:00 | Takes the Seat. The panel is dead | `wake` |
| 0:20 | Switches the battery on | `count` |
| 1:00 | Has started the count, with guard and switch. The Copilot begins, and the tanks fill | `climb-line` |
| 1:20 | Selects the height, and reads its sentence and the Line | `flight-call` |
| 1:40 | Selects the Call, and leaves it | `who` |
| 2:00 | Selects "Who flies" | `way-out` |
| 2:20 | Selects the way out | `ahead` |
| 2:50 | Has used Run Ahead. The tanks are full, the gyros level, the gate is open, and the clock stands | `flight-clock` |
| 3:10 | Starts the clock | `launch-arm` |
| 3:30 | Lifts the guard | `launch` |
| 3:50 | Throws the switch |  |
| 4:03 | **Liftoff** | `air` |
| 4:23 | Selects the dynamic pressure |  |
| 5:27 | The gate for the tower is 40 s away | `gate-ahead` |
| 6:07 | The gate opens | `gate-ahead` |
| 6:11 | Answers go. The tower leaves |  |
| 6:20 | Cutoff |  |
| 6:29 | The capsule is alone |  |
| 6:32 | The gauge says "no air" | `out` |
| 6:52 | Is outside and sees the whole path | `back-in` |
| 7:12 | Is in the seat again | `stick` |
| 7:32 | Pushes the stick, and has pitch |  |
| 9:10 | **The highest point** |  |
| 10:53 | The air is a minute away | `shield` |
| 11:53 | The air can be felt | `shield` |
| 12:24 | The highest load | `shield` |
| 13:36 | The gate for the drogue opens | `shield` |
| 13:40 | Answers go without being told. The drogue opens |  |
| 14:13 | The main parachute opens |  |
| 18:56 | **Splashdown** |  |

The vehicle leaves the ground at 4:03, and the capsule is down at 18:56. That leaves 41 minutes of the hour, and 26 of the 45, for looking around, for a second flight, and for talking about it.

<!-- end -->

**What they see and hear on the way:**

- **In the dead cockpit.** Gray light from the window, and no sound but the wind outside. Every needle rests on its stop. Two controls act before the count: the battery, and the cabin lights. With the battery the lamps come up in rows, the needles swing to where they belong, and the radio hisses.
- **In the count.** The Copilot throws one switch after another. Each moves by itself, with its sentence in the caption row: "Copilot: Switch on the cabin fan." The fan is heard. This is the longest look at the panel that the flight allows, and Run Ahead ends it whenever the player has had enough.
- **At the gate.** Each position answers for its rows: "Pad is go. Propulsion is go. Guidance is go. Cabin is go. Recovery is go. Waiting for your go." Then it is quiet, for up to two hours.
- **In the climb.** "Liftoff." The horizon tilts in the window, the needle of the dynamic pressure climbs, and the cabin shakes most where it peaks. Then the shaking fades with the needle.
- **When the engine stops** the load falls from about six to nothing within a breath. "Cutoff." Then it is silent, and for some seconds nobody says a word.
- **From outside,** the path stands there as one arc from the pad over the top into the sea. That is the picture this flight is for: up, and down again. The orbit of a later flight will be the same picture, with an arc that misses the Earth (8.2).
- **With the stick,** the horizon turns when the player pushes and stops when they let go. The jets knock behind the wall.
- **On the way down** the weight returns, up to about eleven times their own. For the last five minutes they hang under a parachute.

## 5.3 The facts that a flight adds

They continue 2.3 and are frozen with the Seat's interfaces. The steps read them, the hints (6) read them, and in a session with players they go into the same file (3.3).

**A test, in 2.3, is also a flight.** Where a fact of 2.3 is about "the run", "the gate", "a control" or "the starting Commit", it is about that of the stand or the vehicle at whose Console, in whose seat or before whose pad the player is. In all other places it is about the run that the player started last. `result-unseen` ends in the seat and at the desk of that flight too. A test with which a Scenario begins counts as the player's last one, seen and kept. A run that was handed over (7.4) counts for none of these facts until the player opens it. With one stand and no vehicle all this is what 2.3 already says.

**What holds:**

| Fact | Holds while | Known from |
|---|---|---|
| `seated` | the player holds the seat of a vehicle: from Take the Seat, or from the start of a Scenario that begins there, until Leave or until the crew climbs out. Whatever they look at meanwhile (5.9) | the run, the screen |
| `in-seat` | `seated`, and the player looks at the cabin, its panel or one instrument | the screen |
| `at-flight-desk` | the player is at the ground's Console of a flight, at any depth | the screen |
| `at-flight` | `in-seat` or `at-flight-desk` holds | the screen |
| `attends` | the player holds the seat or the desk of a flight. Also while they look from outside | the screen |
| `outside` | the player looks at a vehicle from outside, from any distance | the screen |
| `path-in-view` | the view is so far out that the whole predicted path of the vehicle, from here to its end, is in the picture. `outside` holds too | the screen |
| `path-seen` | `path-in-view` has held in this flight | the screen |
| `vehicle-at-work` | the crew makes a vehicle ready for its count, by jobs that are booked and not done. With the date on which they end | the jobs |
| `vehicle-ready` | a vehicle with a seat stands on the pad, the person named for it is aboard, and nothing is missing but its starting Commit | the gate of the start |
| `rocket-ready` | a vehicle without a seat stands on the pad, and nothing is missing but its starting Commit | the gate of the start |
| `flown` | a vehicle has left the ground while the player was in its seat or at its Console, in this campaign or Scenario. Like `lit-once` it goes on holding when that flight is taken back | the log of events, the screen |
| `panel-alive` | the panel of the vehicle has power | the readings |
| `battery-by-hand` | the battery is off, and the player's hand switched it off or keeps it off | the run (PAC 4.3) |
| `in-the-way` | a control in the player's hand stands elsewhere than the run wants it | the run (PAC 4.3) |
| `copilot-flies` | at least one row of "Who flies" is at "Copilot" | the run (PAC 9.6) |
| `climbing` | from `lifted-off` until the last engine that the plan burns on the way up has stopped, or until `separated` | the log of events |
| `asks-soon` | in a flight, from 40 s before the moment for which a gate that waits for an answer is predicted to open, until it has been answered or has decided by itself. The go gate is none of these. Not after `aborted` | the prediction, the gate |
| `above-air` | the gauge of the dynamic pressure says "no air" (PAC 9.4), no engine burns, the plan has no burn of the climb left, and `air-near` hasn't begun yet in this flight. Not after `aborted`, and not on the ground | the readings, the plan |
| `in-orbit` | no engine burns, and the lowest point of the path is above 140 km (8.2). On this flight never | the readings |
| `past-peak` | the vehicle has begun to come down | the readings |
| `air-near` | from 60 s before the moment at which the load is predicted to pass 0.05 g on the way down, until `chute-open` or `down` | the prediction, the log of events |
| `axis-mine` | pitch, yaw or roll is in the player's hand (PAC 9.6) | the run |

**What happens:**

| Fact | When | Act | Known from |
|---|---|---|---|
| `seat-taken`, `seat-left` | Take the Seat. Leave (PAC 9.6) | act | the command |
| `axis-given {axis} {to}` | The player hands an axis over. `{axis}` is one of the six or `all`, `{to}` is `you`, `copilot` or `procedure`. A stick that is moved gives its axis to `you` | act | the command |
| `answered {gate}` | The player answers a gate that isn't the go gate. With go, no go or past the limit: `answered go` is one with go. If it decided by itself, it has `by` (3.3) and is no act | act | the command |
| `lifted-off`, `separated`, `down` | It is observed (PAC 8.7) | | the log of events |
| `chute-open` | A parachute has opened, the drogue or the main one. With its name | | the log of events |
| `aborted` | An ending takes the flight over, or the text leaves its way at a gate in flight that reads or got no go. A gate whose `else` goes on with the text, such as that of the drogue, is no such case. With what called it: the handle, a rule, a gate, the text or a fault | | the run |

- **`went`** (2.3) has two more places, `seat` and `flight-desk`, and two more views, `outside` and `path`.
- **`selected`** has two more things: `who-flies`, the table of PAC 9.6, `way-out`, the row over the abort (PAC 9.7), and `attitude`, the one face of the three angles.
- **`gate-late`** in a count is measured like at the Stand, against the prediction made when the run began.

## 5.4 The table

This is `packs/base/text/help/steps.toml`, to the letter, as far as the Seat needs it. It goes on from the file of the Stand and has one new key:

| Key | Means |
|---|---|
| `before` | This row and those after it in the file, up to the next `before`, stand in the one list directly before the row that is named |

An entry with nothing but `id` and `when` names a row that the list has already, and adds these facts to its `when`.

Rows in front of the first `before` of a file go to the end of the list. The files are read in a fixed order: `stand/steps.toml`, `help/steps.toml`, `help/campaign.toml` (7.4), `help/orbit.toml` (8.2). So there is still one list, one rule (2.2) and one line on the screen. The rows of a flight stand before all of the Stand's. Those that lead to the vehicle stand just before the invitation, where nothing more urgent is open. The invitation itself is silent in a seat and at the desk of a flight.

Most rows hold in the seat and at the ground's Console alike, by `at-flight`. In a campaign the first flight is an uncrewed one, from the desk (7.3), and whoever has flown that meets only the rows of the cabin when they first take a seat.

```toml
# The guided steps of the first flight. They join the list of the Stand.

[[step]]
id = "flight-clock"
before = "clock"
when = ["at-flight", "clock-held"]
until = []
at = "frame.clock"
words = "The clock stands still, and nothing you order acts until it runs. Start it: {pause}."

[[step]]
id = "power-gone"
when = ["in-seat", "battery-by-hand"]
until = []
at = "control.capsule.power"
words = "Your hand has switched the battery off, and the panel is dead. Switch it on again."

[[step]]
id = "wake"
when = ["in-seat", "not panel-alive", "not battery-by-hand"]
until = ["lifted-off"]
at = "control.capsule.power"
words = "The panel is dead. Switch the battery on: the lamps come up, and the cabin wakes."

[[step]]
id = "flight-give-back"
when = ["at-flight", "gate-late", "in-the-way"]
until = ["go"]
at = "hand"
words = "The run waits. Give back {control}, and the run moves it."

[[step]]
id = "flight-close"
when = ["at-flight", "result-in-view", "not flown", "not loss-waits"]
until = []
at = "result"
words = "This count is over. Keep it and close its panel: the start of the next stands behind it."

[[step]]
id = "count"
when = ["at-flight", "can-start", "start-in-view"]
until = ["lifted-off"]
at = "start.guard"
words = "Start the count. It readies the vehicle and stops at a gate: nothing burns before your go."

[[step]]
id = "gate-ahead"
when = ["at-flight", "asks-soon"]
until = ["answered"]
at = "gate"
words = "Next gate: \"{gate}\". It opens for {seconds} seconds. If every row reads go, answer go."

[[step]]
id = "climb-line"
when = ["at-flight", "run-waits", "not to-orbit"]
until = ["selected nav.altitude_msl", "close-up nav.altitude_msl", "go"]
at = "strip.nav.altitude_msl"
words = "Select the height. Its Line climbs to {peak} and falls: you come down where it ends."
at-without-strips = "gauge.nav.altitude_msl"
words-without-strips = "Select the height. The hollow mark on it is the Line. It will climb to {peak} and fall."

[[step]]
id = "flight-call"
when = ["at-flight", "run-waits"]
until = ["selected call", "call-moved", "go"]
at = "call"
words = "Select your Call: what you expect of this flight. It stands at the plan and may stay there."

[[step]]
id = "who"
when = ["at-flight", "run-waits", "copilot-flies"]
until = ["selected who-flies", "axis-given", "go"]
at = "who-flies"
words = "Select \"Who flies\". The Copilot moves the controls for you, and any row can be yours."

[[step]]
id = "way-out"
when = ["at-flight", "run-waits"]
until = ["selected way-out", "go"]
at = "way-out"
words = "Select the row over the abort: what it would do now, and until when that way out is there."

[[step]]
id = "ahead"
when = ["at-flight", "run-waits", "gate-shut"]
until = ["gate-go"]
at = "frame.run-ahead"
words = "The gate opens on {opens}. Ask any switch what it is, or use Run Ahead."

[[step]]
id = "launch-arm"
when = ["at-flight", "gate-go", "not guard-up"]
until = ["go"]
at = "gate.guard"
words = "Every row reads go. Lift the guard: the switch under it lights the engine, and it leaves."

[[step]]
id = "launch"
when = ["at-flight", "gate-go", "guard-up"]
until = ["go"]
at = "gate.switch"
words = "Throw the switch. Ten seconds later the engine lights, and your plan leaves the ground."

[[step]]
id = "air"
when = ["at-flight", "climbing"]
until = ["selected nav.q", "close-up nav.q", "above-air"]
at = "gauge.nav.q"
words = "Select the dynamic pressure: how hard the air pushes. It peaks, and above the air it ends."

[[step]]
id = "out"
when = ["seated", "above-air", "not path-in-view", "not past-peak", "not in-orbit"]
until = ["path-in-view"]
leads = "path"
words = "The engine is off. Step out until the whole path is there: up, over, and down to the sea."

[[step]]
id = "back-in"
when = ["seated", "outside", "path-seen", "above-air", "not in-orbit"]
until = ["in-seat"]
at = "view.vehicle"
words = "You fall back because you aren't fast enough to miss the Earth. Step in again: {step-in}."

[[step]]
id = "stick"
when = ["in-seat", "above-air", "not axis-mine", "not in-orbit"]
until = ["axis-mine"]
at = "stick"
words = "Push the stick: the jets turn you, and pitch is yours. Let go, and it holds where it points."

[[step]]
id = "shield"
when = ["in-seat", "air-near", "axis-mine"]
until = ["chute-open"]
at = "gauge.attitude"
words = "The air comes back. Keep the solid mark in the hollow one: then the heat shield goes first."

[[step]]
id = "vehicle-ahead"
before = "invitation"
when = ["no-test", "vehicle-at-work"]
until = ["vehicle-ready", "rocket-ready"]
at = "frame.run-ahead"
words = "The rocket is ready on {ready}. Run Ahead goes there, or to what needs you."

[[step]]
id = "seat-clock"
when = ["clock-held", "vehicle-ready", "not seated"]
until = []
at = "frame.clock"
words = "The clock stands still, and nobody can take the Seat until it runs. Start it: {pause}."

[[step]]
id = "take-seat"
when = ["no-test", "vehicle-ready", "not seated"]
until = ["lifted-off"]
leads = "seat"
words = "Your vehicle is on the pad, and {name} is aboard. Take the Seat: you act through them."

[[step]]
id = "invitation"
when = ["not attends"]
```

**Two sentences of 2.4 and two of 2.6 are now worded for both,** because a flight needs them too: `result` says "what happened" where it said "what the engine did", `why` says "the page of {test}" where it said "of firing {firing}", and those of "Procedure" and "band" no longer speak of an engine. Nothing had been built from them yet.

## 5.5 Step by step

| Step | The control | What the player sees happen |
|---|---|---|
| `flight-clock` | The clock in the frame | As `clock` in 2.5 |
| `power-gone` | The battery | The panel is there again. Until then the radio is dead too, so no hint and no call could say this |
| `wake` | The battery, the one lit thing in the bracket | Lamps, needles, the hiss of the radio. The gate's panel shows the starting Commit |
| `flight-give-back` | The mark of the hand on the control | As `give-back` in 2.5 |
| `flight-close` | "Keep it" and then "Close", on the panel of the result (PAC 5.2) | The panel of the starting Commit takes its place |
| `count` | The guard of the starting Commit | The Copilot's hand goes over the switches, one after another, and the tanks begin to fill |
| `gate-ahead` | The gate's panel, which shows its rows before it opens (PAC 3.4) | When it opens, the position calls it and its bar shrinks. After the go the tower leaves with a flash in the window |
| `climb-line` | The strip of the height, or its gauge | The whole flight as a dashed arc, 15 minutes long, before anything has burned |
| `flight-call` | The mark of the Call on that strip, or its rows on the gate's panel | "Call: highest point 189 km. The plan says 189", and the figure can be changed |
| `who` | The table "Who flies" | Six rows, each filled at "Copilot" |
| `way-out` | The row over "Abort the flight" | "Abort: Draining both tanks". One action on it shows what comes after: the tower |
| `ahead` | Run Ahead, on the clock | The tanks fill in seconds. The clock stops at the open gate |
| `launch-arm`, `launch` | Guard and switch on the gate's panel | "We are go." The water runs, the tower's lamp says "armed", and ten seconds later the seat pushes |
| `air` | The gauge of the dynamic pressure | The needle climbs with the shaking, peaks and falls. Later it says "no air" |
| `out` | The action "Step out", as often as it takes, or the vehicle's name in the frame | The Pull-Back, from the panel through the window to the arc of the whole flight, with the vehicle on it |
| `back-in` | The vehicle on its path | The cabin again |
| `stick` | The stick at the right hand | The horizon turns in the window, and the jets knock. The cell "You" in the row "Pitch" fills |
| `shield` | The Attitude: the solid mark for where the nose points, the hollow one for where the run wants it | The shield meets the air first. Weight returns, and the marks stay together |
| `vehicle-ahead` | Run Ahead | Days pass, and the engine that the player has fired sits under the booster. If something else stops the clock on the way, the step stays |
| `seat-clock` | The clock in the frame, at whatever place | The clock runs, and `take-seat` follows. Taking the Seat takes some seconds of the campaign, so it needs a clock that runs (GDD 5.14) |
| `take-seat` | The name of the place in the frame, which leads to the seat | The move into the cabin, which takes some seconds of the campaign |

- **`gate-ahead` teaches the first gate in flight and then is silent.** The gate for the tower comes with a step, the one for the drogue seven minutes later without. Whether players answer the second one themselves is the first sign that something was learned (8.8). A gate that nobody answers decides by its rows, so nothing is lost if they don't.
- **`gate-ahead` stands before `air`,** because the gate has a time and the gauge hasn't.
- **`out` can be missed.** It is there until the highest point. After that `stick` takes its place, so nobody who ignores the first loses the second.
- **`flight-close`, `wake`, `take-seat` and `count` lead back** after a count that came to nothing. When the tanks are empty the crew climbs out and sets every control back, the battery too (PAC 8.6, 4.2). When the pad is ready the person is aboard once more. So these four end only when something has flown.
- **`stick` is the first thing that a newcomer flies,** and it is there where nothing can go wrong: no air pushes, and five minutes are left. Pitch then stays theirs until they give it back. So a newcomer who follows the steps has flown the entry in one axis, with the Copilot on the others. That is GDD 8.5's "fly with me".
- **No step asks for the abort, for a no go, or for a change of the plan.** Rule 1 of 3.1 holds for a flight too.
- **After an abort there is no step,** and a no go at the gate for the tower is one. CONTROL has just said what happens, the row of the way out says what comes, and nothing is asked of the player. Only somebody who then takes an axis themselves gets `shield`, because now it is true for them.
- **In the Simulator the same rows show,** at the same moments. A row that ended there has ended.

**The names in braces that 2.5 doesn't have:**

| Name | Filled with |
|---|---|
| `{control}` | As in 2.5. In `flight-give-back` it is, of the controls that are in the way, the one that was taken last |
| `{gate}` | The words of the gate that comes next |
| `{seconds}` | Its `within`, in whole seconds |
| `{peak}` | The highest point that the plan predicts, in whole kilometers |
| `{ready}` | The date and time at which the last job of the pad's crew ends |
| `{name}` | The name of the person in the seat |

**What the brackets stand around, beyond the names of 4.3:** `control.{channel}`, a switch wherever it hangs. `gate`, the whole panel of the gate. `gauge.attitude`, the Attitude. `who-flies` and `way-out`. `stick`, the real one in the cockpit, or its row on a Console. `view.vehicle`, the marker or the vehicle in the view. `seat` and `path` for `leads`.

## 5.6 The words of the glossary in a flight

They follow the rule of 2.6. An entry whose name the list has already carries no sentence of its own. It adds steps at which that sentence may come up, for a player who sat in the seat before they were at a stand.

```toml
# The words of the glossary in the first flight. They join the list of the Stand.

[[term]]
name = "Take the Seat"
with = ["take-seat"]
words = "Take the Seat: you go to where a crew is, and act through one named person aboard."

[[term]]
name = "Crew"
with = ["wake"]
words = "The Crew: named people, each with a record of what they have flown and been through."

[[term]]
name = "Procedure"
with = ["count"]

[[term]]
name = "Line"
with = ["climb-line"]

[[term]]
name = "Call"
with = ["flight-call"]

[[term]]
name = "Copilot"
with = ["who"]
words = "The Copilot: Help that flies any axis for you, with the same controls and in plain sight."

[[term]]
name = "Run Ahead"
with = ["ahead", "vehicle-ahead"]

[[term]]
name = "Commit Gate"
with = ["launch-arm", "gate-ahead"]

[[term]]
name = "Commit"
with = ["launch"]

[[term]]
name = "Pull-Back"
with = ["out"]
words = "The Pull-Back: one move outward, from a switch to the vehicle, its path and the planets."

[[term]]
name = "boundary"
with = ["stick"]
words = "A boundary: a threshold on the way out that takes one protection away. Here, the air."

[[term]]
name = "Simulator"
when = ["result-in-view", "flown"]
words = "The Simulator: the same Console and vehicle in rehearsal. It is free, and nothing is lost."
```

The words of a cockpit that the glossary doesn't have, such as "drogue", "gyros" or "ram pressure", get their sentence from the instrument itself, by Ask (interface direction, 3.4). None of them comes up by itself.

## 5.7 Who flies at first

PAC 10.5 asks what the Help sets in "Who flies".

- **A setting of the player says it: "Who flies at first: Copilot, Procedure or You".** It counts for each new flight that the player attends, in the seat or at the desk, and fills all six rows. **It starts as "Copilot", for everybody.** Nobody is asked whether they are new, as with the steps (2.2).
- **Why the Copilot and not the Procedure.** Both fly the same flight (PAC 9.6). With the Copilot the player sees every control move and reads what it is for, so the panel explains itself while it works.
- **The title row of the table gives three names to its common states.** They are names and no modes: each only fills the rows, and one touch in a row leaves it.

| Name | The rows | GDD 8.5 |
|---|---|---|
| "Show me" | All six at "Copilot" | You make the Call and answer the gates |
| "Fly with me" | Pitch at "You", or yaw or roll if the player picked that last. The others at "Copilot" | You fly one axis and the Copilot the rest |
| "I fly" | All six at "You", with the text running along: its hollow marks are the Line you fly against | You fly by hand |

- **The names are the same for every ascent, every entry and every descent** of the whole game (8.2).
- **What is set before the count begins belongs to nobody.** The battery that the step `wake` asks for isn't "in the hand" when the count starts, so "Systems" stays at "Copilot" (needed from Procedures, 4.7).
- **An abort gives everything to the text** (PAC 9.7), and the setting doesn't undo that in the same flight. The player can.
- **It changes no outcome** and nothing in the Record but who flew. A flight by the Copilot certifies like any other (GDD 5.11).

## 5.8 Every reading as a sentence, a gauge or full data

The three wordings are those of the interface direction (3.1), and where the line stands is PAC 5.5. All start at Plain (2.7). What a sentence is made of:

> {The phrase of PAC 8.2} is {value}, {state}.

"The height above the sea is 45 km, as planned." The states are the same everywhere in the game, and 2.7 says which one holds when. A control's sentence has where it stands and, if that differs, where the run wants it: "The gyros are off. The run wants them on." Some readings of a flight need a sentence of their own:

| Reading | Plain | In place of it, when |
|---|---|---|
| Attitude | "The nose is 3° above where the run wants it, and 1° to the left." | Within 1° in every angle: "The nose points where the run wants it." Nothing runs: "The nose points 40° above the horizon." |
| Dynamic pressure | The template | In flight, and the gauge says "no air": "There is no air to push. Only the jets can turn you now." On the ground: "You aren't moving through the air." |
| Load | "You weigh 4.4 times your weight, as planned." | Under 0.05 g: "You weigh nothing." |
| Climb rate | "You climb 1.2 km each second, as planned." | Below zero: "You fall 1.2 km each second, as planned." |
| Angle to the airflow | The template | In flight and under 5 kPa: "The air is too thin for this to matter." On the ground: "You aren't moving through the air." |
| Turn rate | "The vehicle turns 2° each second, as asked." | More than 1° a second off what is asked: "The vehicle turns 6° each second, and nobody asked for it." Under 0.1°: "The vehicle isn't turning." |
| Distance from the zone | "By this path you come down 4 km from the middle of the zone." | No path meets the ground yet: "No splashdown can be computed yet." |
| Radio link | "The ground hears you." At the desk: "We hear the capsule." | "Nobody hears you. The capsule is below the horizon of every station." The reason is one of three: horizon, blackout, switched off |
| Gyros level | "The gyros are level." | "The gyros aren't level yet, so no angle can be read." |
| Tower on | "The tower is on the capsule." | "The tower is gone." |
| Parachute | "The main parachute is 0.4 open." | "The main parachute is packed." "The main parachute is open." |
| Down | "The capsule is down." | "The capsule hasn't come down yet." |
| Oxygen left | "Oxygen for 5 h 40 min at this rate." | – |
| Charge | "Charge for 5 h at this rate." | – |
| Any without a valid value | "No reading. The gyros are off." with the first cause that the panel knows | Without power: "No power." |
| On the ground, older than 2 s | The sentence, then "Heard 14 s ago." | – |

- **At the ground's Console "you" is the vehicle:** "It climbs 1.2 km each second", "It falls", "Everything aboard weighs 4.4 times its weight", "Everything aboard floats", "It isn't moving through the air", "Only the jets can turn it now".
- **Any other reading that is yes or no** says its phrase of PAC 8.2, or the phrase with "not".
- **Nobody writes a sentence for one vehicle.** A family brings the phrase of each of its channels, and those of this table where it has such a reading. So a vehicle that a player builds reads the same way.
- **Working and Raw** are the interface direction's for every one of them.
- **For every reading that has a Line** the sentence can be heard, seen and read off as a number. That is GDD 8.4's order, and none is taken away by choosing another.

## 5.9 Going in and out

It continues 2.10. "Step in" and "Step out" have one more ladder in a flight, and it is the Pull-Back (interface direction, 7.1):

| From | Step in leads to | Step out leads to |
|---|---|---|
| One instrument, held up | – | the panel |
| The panel, which fills the window | the instrument that is selected | the cabin with its window |
| The cabin, as the seated person sees it | the panel | the vehicle from outside, close by |
| The vehicle from outside | the cabin | the whole path, with the vehicle as a marker |
| The whole path | the vehicle | the Earth, and further out what GDD 2.5 has |

- **Looking isn't leaving.** The player is still in the seat of the vehicle on every one of these depths, keeps the stick, and the Copilot goes on. Only Leave ends it (PAC 9.6).
- **The gates come along.** While the player is outside, a gate that opens is an alert with "Go there" (PAC 4.7), which leads back in one act.
- **The ground's Console** has the ladder of 2.10 and, from the whole Console outward, this one from "the vehicle from outside" on.

## 5.10 A mistake that a newcomer can explain

Gate 2 asks whether a newcomer "can explain one mistake they made". So each likely mistake has to leave a trace that they can read. These are the likely ones:

| What the player did | What they see at once | Where it stands afterward | Enough as an explanation | Not yet |
|---|---|---|---|---|
| Answered no go at the tower, though every row read go | "No go for the tower", the capsule leaves with the tower and comes down | The result: "Stopped at the gate for the tower" | A no go there ends the flight | It aborted |
| Pulled the abort, to see what it does or by accident | "Abort, abort, abort", and the words of the way out | The result, with the moment | I pulled the handle, and it takes me away from the booster at once | It aborted by itself |
| Took pitch in the climb and pointed the nose out of the airflow | The airflow angle lights, then the rule "Flying sideways in thick air" | The Why trace ends in the hand on the stick | I turned it across the air while the air was still thick | The computer stopped me |
| Took pitch in the climb and held it, while the path should bend | The hollow mark walks away from the solid one | The gap of the Call: higher and closer, or lower and farther | I didn't follow the path, so it went up in place of along | It flew wrong |
| Set the stick to `direct` and let go | The horizon goes on turning | The turn rate on the page of the flight, and the gas that is gone | Nothing stops a turn up there. I have to push the other way | The stick is broken |
| Let the shield point elsewhere when the air came back | The capsule swings, the turn rate lights | The page of the flight, with the attitude at the first air | The shield wasn't ahead | It shook |
| Took a verb and forgot it, such as the drogue | "Dropped: Open the drogue. It is yours" | The dropped order in the log of the flight (PAC 8.11) | I took it, so nobody opened it | The parachute failed |
| Switched the battery off | Everything goes dark, and `power-gone` | The Why trace ends in the switch | I switched off what feeds the panel | It broke |
| Changed the cutoff speed or a height of the parachutes | The Line and the sheet moved with it on the Bench | The gap of the Call, and the row of the result with the value | The later the engine stops, the higher and farther it goes | It went too far |

- **An explanation has two parts:** what the player did or left undone, and what came of it, in their own words. A figure isn't needed. It may come at any time after the flight has ended, when the text of the session asks for it.
- **Asking is allowed here.** Unlike at the Stand, nothing in this row has to happen unasked. The steps still don't help: none names a mistake (3.1).
- **It needs no failure.** A Call that was moved and missed counts, if the player can say why it missed.
- **A player who made no mistake at all** is asked about one thing they did right: "What would have happened if you hadn't?" The text of the session picks the act, by the first line here that is true of their flight, and a replay without that act shows afterward what would have come of it (production plan, section 6):

| They did this | The question | The replay |
|---|---|---|
| Held the shield ahead by hand until the parachute | "You turned the capsule before the air came. What if you had let go of the stick for good after your first push?" | The stick stays in the middle from there on |
| Took an axis above the air and gave it back before the air returned | "You gave the axis back. What if you had kept it and done nothing more?" | The axis stays at "You", with the stick in the middle |
| Anything else, such as leaving all the flying to the Copilot | "You gave the go on the pad. What if nobody had answered that gate?" | The gate runs out |

- **No other act is worth asking about.** Without the battery nothing begins. And the gates in flight decide by their rows when nobody answers, so leaving them out changes nothing.

## 5.11 An assisted flight and a full one

The same flight, the same panel, the same gates. This is all that differs on the screen between a newcomer with every Help on and somebody who has switched all of it off:

| | Every Help on | Every Help off |
|---|---|---|
| The lower right of the frame | The step, and over it the sentence of a term | "Show steps" |
| One bracket | Around what the step or a hint means | None |
| Captions | The loop, the hints and what the Copilot does | The loop |
| "Who flies" | "Copilot", and that mark on each control it holds | "You", or "Procedure" where the player wants it |
| The line of a selected instrument | A sentence | Raw, if they set it |
| The clock | May run at a quarter of its rate | The same. It is a control like any other |
| Before the flight | Any part of it can be flown in the Simulator | The same |

- **Everything else is equal,** to the last instrument: faces, Lines, bands, limits, cautions, calls and what goes on record. TCH-14 checks it.
- **There is no switch for all of it.** Each Help has its own place and its own act: the steps in the frame, the hints beside the captions, the Copilot in "Who flies", the wording at the instrument, the slow clock on the clock. A single "assisted" switch would be a difficulty level (GDD 8).
- **What goes away stays away,** in the next flight and the next campaign, until the player brings it back.

## 5.12 When it goes otherwise

| The player | What the steps do | What the game does |
|---|---|---|
| Takes the seat after the count has begun, from the desk | `wake` never shows, because the panel lives. The others show as they fit | The count goes on |
| Takes the seat and touches nothing | `wake` stays | Nothing begins, and nothing is lost |
| Starts the count and then touches nothing | Each step stays | The gate waits two hours and then drains the tanks, as after a no go |
| Answers no go at the go gate | `flight-close`. When the pad is ready again `take-seat`, `wake` and `count`, one after another | The tanks drain, the crew climbs out, and the controls go back to where they were before the count |
| Takes an axis in the first minute | `air` and `gate-ahead` show as before | They fly. `stick` doesn't come above the air, because one of the angles is theirs already |
| Gives pitch back before the air returns | `shield` doesn't come, or goes | The Copilot flies the entry |
| Is outside when the gate for the tower opens | No step, because `gate-ahead` needs the seat | An alert. If nobody comes in 8 s, the gate decides by its rows |
| Aborts | Nothing until the capsule is down, unless they take an axis again (5.5) | The entry flies itself (PAC 8.5) |
| Loses the capsule | `result` and `why` | The alert, the hold, and the choice to keep it or go back to a gate (REC 1.2) |
| Has hidden the steps | Nothing shows. The rows go on ending | The flight is the same |
| Rehearses in the Simulator first | The rows come there, and are over in the real flight | REHEARSAL stands around every frame |

## 5.13 Open points

- **Which jobs lie between the firing and the vehicle on the pad,** and what orders them, is for the package that builds the Seat's game. The steps only need `vehicle-at-work` and `vehicle-ready`. We take it that the crew sets the fired engine under the booster as a job of its own, once the firing is kept.
- **The larger engine** is a decision of 29 December that two other documents don't have yet. The sheet of its vehicle comes with Articles and the Bench as BEN 7.9, and the line in GDD 12.3 that says "the same engine" has to be changed by a pull request of its own.
- **The window of the capsule.** `out` and `stick` count on the horizon being in it when the shield points ahead. If it isn't, the step `stick` should come while the capsule still points up.
- **Whether five minutes above the air are long or short** for somebody who has just learned what a stick does, only the sessions show. A third step there would fill the silence that the audio direction asks for (its section 3), so there is none.
