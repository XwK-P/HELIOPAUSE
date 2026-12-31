# Procedures and mods

A Procedure is anything done over time: a checklist, an ascent program, a probe's orders for forty years. The player's hand, a Procedure, a test and our automated test pilots operate a vehicle through the same commands, so a hand-flown flight can become a Procedure, be certified and handed over. We build one small language of our own, with physical units checked while typing, shown as sentences or as code. Its machine charges for every instruction, can be saved at any instant, and sleeps through decades of time warp because its waits are conditions the simulation can solve for. First-release mods can't contain programs: they are text files, pictures and sounds. Mods with code may come later; the best-known tool for running strangers' code safely had at least five critical security flaws in 2026.

Status: approved by Puyang, 2026-12-25

## 1. What is built when

| Milestone | Built |
|---|---|
| The Stand | Grammar, checker, formatter, code view, machine, Stand statements (section 4), gates, taking a control by hand and giving it back, `AbortRun` |
| The Seat | Seat statements, `start`, `.wanted`, taking an axis by hand, what an abort takes out of the hand, `Leave`, the Copilot by axis and by phase, the ways out, read-only sentences, stepping |
| The Handover | Sentence editing, flight to draft, certification, flights that leave by themselves |
| Orbit and return | Flight plans (`burn` and aims), waits and limits in Coast and Campaign, ground runs, new orders to a running text, passing a vehicle from one Console to another, standing orders, the Watch Bill, a two-stage test ascent |
| First public build | The whole grammar, `for site` and `for route` included; waivers; frozen instructions and costs; content packs; screen-reader use |
| Later releases | Pad flows and routes as content (release III); code mods if approved |

**Scope.** Procedures operate vehicles, and later Sites. Building, scheduling, crew assignment and session commands such as `Hold` go through `helio` as command files.

## 2. Decision

**Our own language and machine, in `helio-procedure`.** Units are in the type system, a closed set of statements lets sentences and code convert both ways without loss, a wait is data the scheduler can read, and a running Procedure is a few hundred bytes. The cost is building the editor and debugger ourselves.

Rejected: Luau (typed Lua) inside WebAssembly, which our research recommended. An image saved mid-run was 704 KiB (63 KB compressed) and valid only for one build of the interpreter, which breaks century-long orders.

## 3. A Procedure in the code

```rust
// from helio-record: ChannelId, Value, Estimate, RunId. From helio-command: Command, GateId
pub struct Cause { run: RunId, line: u32 }
pub trait Host   { fn read(&self, channel: &ChannelId) -> Option<Estimate>; // none if invalid
                   fn state(&self, channel: &ChannelId) -> Option<Value>;   // of a switch
                   fn read_at(&self, channel: &ChannelId) -> Option<SimTime>;
                   fn emit(&mut self, command: Command, why: Cause);
                   fn say(&mut self, words: &str, why: Cause); }
pub struct Run   { id: RunId, module: Arc<Module>, given: Vec<Value>, state: State,
                   tasks: Vec<u64>, claims: Vec<ChannelId>, latched: Vec<ChannelId>,
                   ordered: Vec<(ChannelId, Value)> }  // its last order for each, dropped ones too
```

`helio-procedure` depends only on foundations and `helio-command` ([01](01-architecture.md)); `helio-sched` implements `Host`. So a Procedure cannot name truth tables or `helio-seen`. `line` is the number of a line (section 11), and the module holds the hash of its text. What the hand holds, the last place of each stick, and what the Copilot has belong to no run and are tables of the World.

## 4. The language

Values are illustrative. The ascent below is there for its statements, and the one that ships stands in the [design of Procedures](../design/procedures/08-the-first-flight.md), 8.4. `base.static-fire` uses only Stand statements and is printed whole in the [design of Procedures](../design/procedures/02-the-static-fire.md).

```
procedure "Suborbital ascent" id base.first-hop-ascent language 1
for vehicle base.first-hop
runs on board

given cutoff: speed = 2.2 km/s

limit nav.q < 45 kPa else abort "dynamic pressure"

on abort:
  do engine[*].shutdown
  do capsule.separate
  if tower.armed is on: do tower.fire
  else: note "no tower to fire"
  start base.first-hop-entry

step "Ignition":
  gate "Go for launch" needs all(pad.ready, capsule.ready) within 10 min else:
    stop "scrub"
  do engine[1].start
  gate auto "Launch commit" needs engine[1].chamber_pc > 2 MPa within 3 s else:
    do engine[1].shutdown
    stop "pad shutdown"
  do pad.clamps.release

step "Pitch program":
  hold guidance.pitch at table(nav.ground_speed, 60 m/s: 88 deg, 400 m/s: 62 deg, 1500 m/s: 40 deg)
      until nav.inertial_speed - 2 * nav.inertial_speed.sigma > cutoff
      or engine[1].chamber_pc < 0.5 MPa,
      at most 150 s else abort "no cutoff"

step "Cutoff":
  if nav.inertial_speed < cutoff - 100 m/s: abort "engine out"
  do engine[1].shutdown
  do tower.jettison
  do capsule.separate
  start base.first-hop-entry
```

A text can also have no steps, such as the standing orders of a probe: mostly `when`, `whenever` and `repeat every` lines, and no end. The supplied ones of the Long Shot are in the [design of Procedures](../design/procedures/12-far-from-the-desk.md), 12.6.

The id after `for vehicle` is a vehicle definition ([06](06-content-and-assets.md), section 7). To use a Procedure on another vehicle, the game checks it against that vehicle, as on import, and keeps a copy that names it.

Due at The Stand: the first four rows, `gate`, `given`, `let`, `if`, `step`, `note` and `on abort`. Due at Orbit and return: `burn`, `aim` and `quiet`. The rest are due at The Seat. A statement ends at once unless its row says otherwise.

| Statement | Rules |
|---|---|
| `set C to E`, `do C` | A `set` to the current value sends no command, but claims and latches all the same. A setting stands at a value if the two differ by less than a hundredth of its step. The checker refuses a plain number outside the control's range |
| `wait T`; `wait until B, bound` | Ends when `B` is true, even at once, or at the bound. A missing bound is an error, here and in `hold` |
| `stop`, `abort`, `alert flight` | `stop` skips the handler. `alert flight` sends a message, and warp stops when it is received (section 7, Light-time) |
| `limit B else abort` | Lasts with the run; trips when `B` is false. An unknown `B` doesn't trip it (section 6) |
| `hold C at E until B, bound` | Recomputes `E` ten times a second until `B`; the last value stays |
| `gate` | Ends when it commits or its `else` runs, at the latest when `within` expires (section 7). `calls` names the quantity of its Call, or two to choose from, by the ids of the [Record](../design/record/02-the-call.md) (2.1) |
| `var x = E`, `set x to E` | A `var` can change; a `let` cannot |
| `together:` with `and:` | Branches run in written order; ends with the last |
| `repeat N times:`, `repeat every T:` | An overrunning turn skips the missed start |
| `when B:`, `whenever B:` | Fires when `B` turns true or is true when armed. `when` fires once. `whenever` never overlaps itself and re-arms once `B` has cleared by the larger of 1% and 3 sigma (our choice) |
| `burn` | Ends at cutoff, or at its bound. See below |
| `quiet K` | In the Watch Bill only. Turns off one named warp stop, such as `sphere_change`. The names are in the [design of Procedures](../design/procedures/12-far-from-the-desk.md), 12.7 |
| `start id` | Only as a last statement. The new run inherits the claims and the last orders |

**A flight plan is part of a Procedure.** The planner in the orbit view ([game design](../design/game-design-document.md) 5.3) edits a draft like this one. Dragging a burn rewrites the numbers in its `burn` and `aim` lines, or the `given` values they name, and nothing else.

```
procedure "Moon flyby" id base.moon-flyby language 1
for vehicle base.lunar-probe
runs on board

given departure: date = 1959-10-04T02:24
given push: speed = 3.14 km/s

aim past_moon: flyby moon with across = -7900 km, down = 0 km, arrival = 1959-10-06T14:16

on abort:
  do engine[*].shutdown
  alert flight "The flight past the Moon was given up"

step "Leave Earth":
  burn "Departure" with engine[1] at departure by push, 0 m/s, 0 m/s,
      at most 8 min else abort "long burn"

step "Correct":
  wait 23 h
  gate hold "Correct the path" needs nav.inertial_speed.sigma < 1 m/s within 2 h else:
    stop "no go for the correction"
  burn "Correction 1" with engine[2] at departure + 26 h toward past_moon using 30 m/s,
      at most 5 min else continue
  if not past_moon.solved: alert flight "Flyby is off target"
```

- **What a burn does.** It turns the craft, settles the tanks, lights the engine early by the time half the burn takes, and cuts off when the estimated change of speed is reached. All of that is ordinary commands.
- **When it begins.** At its `at` time, less half its bound, less the computed time to turn and settle, less 60 s. Its `at most` counts from ignition, and `forever` is refused. If the run gets there after ignition was due, no engine lights and the `else` applies.
- **`by`** gives the change of speed along the motion, out of the orbit's plane, and outward.
- **`toward`** solves for the change that meets the aim. The core solves it when the burn begins, in full gravity, from the agency's estimate (simulation document 01, ORB-M11). The simulation team expects 50 to 120 ms at worst. If ten rounds don't converge, or the answer needs more than the `using` allowance, no engine lights and the `else` applies. `solved` speaks of the last burn toward the aim that the run came to: it is false from the beginning of that burn until its cutoff, and stays false if no engine lights. When no engine lights, the run reports the push that was needed beside the one that was allowed. A gate that stands directly before such a burn shows the push that the core finds when the gate opens, so whoever answers knows what they approve. The allowances add up to the correction propellant on the Margin Sheet.

| Aim | Goals it can name | For |
|---|---|---|
| `flyby` body | `across`, `down` (the aim point beside the body), `arrival` | Flybys, gravity assists, free returns |
| `orbit` body | Up to three of `periapsis`, `apoapsis`, `period`, `inclination`, `node` | Reaching or trimming an orbit |
| `place` body | `latitude`, `longitude`, `angle` at the top of the air, or at a `height` where there is none | Entries and descents. Landing guidance takes over from there |
| `meeting` craft | `arrival` | Rendezvous |

## 5. Grammar

**The grammar lives in `helio-units`,** so `helio-content` and `helio-procedure` share one parser without depending on each other. Each one-line `decl` and `stmt` ends its line.

```
file     = header {decl} {stmt}
header   = "procedure" string "id" id "language" integer NL
           "for" ("vehicle"|"site"|"route") id NL "runs on" ("board"|"ground") NL
           (* or "for agency" NL "runs on ground" NL *)
decl     = "given" name ":" type "=" expr | "limit" expr "else abort" string
         | "aim" name ":" ("flyby"|"orbit"|"place"|"meeting") id "with" goal {"," goal}
         | "on abort:" block
goal     = name "=" expr
stmt     = "step" string ":" block | "set" (address|name) "to" expr
         | ("var"|"let") name "=" expr | "do" address | "wait" expr
         | "wait until" expr "," bound
         | "hold" address "at" expr "until" expr "," bound
         | "gate" ["auto" | "hold"] string ["calls" id ["or" id]]
           "needs" expr "within" expr "else:" block
         | "burn" string "with" address "at" expr
           ("by" expr "," expr "," expr | "toward" (name|"?") "using" expr) "," bound
         | "if" expr ":" block ["else:" block] | ("when"|"whenever") expr ":" block
         | "together:" block {"and:" block} | "quiet" name | "?"
         | "repeat" (integer "times" | "every" expr) ":" block
         | "start" (id|"?") | ("stop"|"abort"|"alert flight"|"note") string
bound    = "forever" | "at most" expr "else" ("abort" string | "continue")
block    = stmt | NL INDENT stmt {stmt} DEDENT

expr     = and {"or" and}
and      = ["not"] compare {"and" ["not"] compare}
compare  = sum [("<"|"<="|">"|">="|"is"|"is not") sum]
sum      = term {("+"|"-") term}
term     = unary {("*"|"/") unary}
unary    = ["-"] atom ["^" integer]       (* -2^2 is -4 *)
atom     = date | quantity | number | address | "(" expr ")"
         | name "(" [expr {"," expr}] ")" | "table(" expr {"," expr ":" expr} ")"
address  = "?" | segment {"." segment}
segment  = name ["[" (integer|"*") "]"]

date     = digits "-" digits "-" digits "T" digits ":" digits [":" digits]
quantity = number [" "] unit
number   = digits ["." digits]
unit     = part {("*"|"/") part}
part     = symbol ["^" ["-"] digit]
symbol   = whole | [prefix] base          (* longest match *)
prefix   = "n"|"u"|"µ"|"m"|"c"|"k"|"M"|"G"
base     = "m"|"g"|"s"|"A"|"K"|"mol"|"rad"|"N"|"Pa"|"J"|"W"|"Hz"|"V"|"ohm"|"Gy"|"Sv"|"L"|"T"
whole    = "kg"|"min"|"h"|"d"|"yr"|"deg"|"t"|"AU"|"bar"|"g0"|"Wh"|"%"
```

- A block is indented two spaces; four more continue a statement. `#` starts a comment. A block on the same line as its statement holds one statement without blocks of its own, so an `else:` always belongs to the statement it lines up with.
- A `name` is lower-case letters, digits and `_`, starting with a letter. An `id` joins names and digits with `.` or `-`. A `type` is a dimension such as `speed`, or `date`, `number`, `count` or `bool`.
- Quoted words in the statement grammar are reserved, except `on`. After a dot in an address any word is allowed, so `engine[1].start` is a channel. Only `design`, `loads`, `sigma`, `age`, `valid` and `wanted` have a meaning of their own there (section 6). A unit is read only directly after a number, so `min(a, b)` is a call.
- A Procedure is stored as a text file whose name ends in `.procedure`.
- `is` compares states, counts and truth values; quantities have no equality test. `?` is a gap from the sentence view, which saves but will not run. A new empty block holds one `?`.
- Temperatures are written in kelvin. The interface can show Celsius, but text can't use it, because the minus sign in `-40 degC` would apply after the conversion.

Content files ([06](06-content-and-assets.md)) use `sum` and below with `sqrt`, `min` and `max`. Procedures may call all of `helio-math`, plus `all` and `any`.

**Types.** A quantity is an `f64` in SI whose dimension, angle included, exists only at compile time. Adding a length to a speed is an error, as is a bare number for a quantity. Seconds round to the nearest tick only where a wait uses them. A `date` is written in UTC, as the game shows it, and stored as a tick of simulation time. A date plus a duration is a date.

## 6. Channels

A channel is one measured or commandable quantity of a vehicle or Site: `engine[3].chamber_pc`. Indices count from 1; `[*]` means every such part still attached. Navigation channels name their reference: `nav.ground_speed`, `nav.inertial_speed`, `nav.altitude_msl`. A part family's file (06) lists the regimes each channel and verb works in.

**A Procedure reads only estimates,** as the instruments do, each with `.sigma`, `.age` and `.valid`. While a value is invalid, a comparison on it is unknown, and so is its `not`. `or` is true if one side is true, `and` is false if one side is false, whatever the other is. Otherwise one unknown side makes the whole unknown. An unknown condition doesn't end a wait or hold, fire a `when` or trip a limit; an `if` takes its `else`. When the condition of a wait, hold or limit has been unknown for 2 s (our choice), that is a fault.

**One reading, several sensors.** `engine.chamber_pc` is one reading, made of all sensors fitted (simulation document 10, FLR-M12). `engine.chamber_pc[2]` is the second sensor alone, invalid only when that one is silent.

**The design of a part can be read too.** `engine.design.chamber_pressure` is a value of its block or one of its calculated figures, never the agency's estimate and never the truth. The host gives the number once, when the run starts, so a stored module can serve another block. It is always valid and has no `.sigma` and no `.age`. No family may call a channel `design`.

**What is switched off first when electricity runs short** can be ordered too. `guidance.loads.sender` is the priority of that load, a setting from 0 to 6 in whole steps ([06](06-content-and-assets.md), 7.1).

**What the flight's run wants can be read too.** `guidance.pitch.wanted` is the value that the run of the flight (section 7) ordered last for a control, also if the order was dropped or the Copilot has the axis. Only a control with a state has one, because a verb is an act of its moment. It passes on with `start`. An abort that empties the hand (section 7) forgets it, and for the three angles so does a change of the zero that they count from. Without such an order, or when the part is gone, it is invalid, and that is never a fault, however long it lasts. It has no `.sigma` and no `.age`. On the ground it arrives with the telemetry. The Copilot flies by it.

**What a vehicle stands on** has a name of its own in an address, by the kind of its works: `pad`, or `stand` for `work.test-stand/1`. `stand.design.thrust` reads a value of the works. The checker needs the Site of the plan for this. The Commit is refused if the vehicle can't be mounted on such works, and a run whose vehicle isn't mounted when it starts is a fault. When the vehicle leaves, these channels are gone, like those of a lost part.

## 7. Running, warp and control

**Runs execute at grid times** (multiples of 10 ms, [02](02-simulation-runtime.md)), after commands are delivered and in order of run id. Their commands take hold at once. A run starts with its first statement. Before that, while the jobs that its Commit booked are still under way, no limit is armed and nothing is read, neither a channel nor the design.

**Each wait and limit compiles to a `WakeExpr` that the scheduler owns.** A wake records the exact tick of its crossing; the run resumes at the next grid time.

| Kind | Wakes |
|---|---|
| Timed: `wait 8 h` | At its tick |
| Findable: `nav.sun_distance > 85 AU`. Every channel offers its estimate as a segment in the object's regime | By the event search of 02; also checked when armed and on both sides of each segment boundary, so no jump is missed |
| Sampled: `engine[1].throat_wall_temp > 900 K`, or anything using `.sigma` | At the channel's update period in simulation time: up to one period late, at every warp |

- **Regimes.** A wait holds its vehicle in the coarsest regime that offers its channels. A limit holds nothing; in a regime that doesn't offer its channel, it shows as suspended. A channel whose part is gone is a fault. Gone means separated or taken off. A part that broke where it stands keeps its channels: its readings are invalid, and the 2 s of section 6 apply.
- **Attitude modes.** `set attitude.mode` on a coasting craft is a slew of computed duration and propellant, legal in Coast and Campaign.
- **Lead time** is 60 s if the statements after a wake issue a command that needs Live, otherwise zero. A burn's is in section 4.

**Claims.** A run claims every channel it writes, and every one that a text which it can reach by `start` writes. So nobody else has the parachutes when the entry begins. A second run needing one is refused unless started with `take`, which drops the first run's writes there meanwhile. Editing never touches a running copy. Only new orders do.

**New orders** ([design of Procedures](../design/procedures/12-far-from-the-desk.md), 12.5) are the command `ReplaceRun`. It carries the whole new text with its plan, and a table that says which of its lines goes on with which line of the old one. A line goes on with another if both say the same, the plan values in them have the same numbers, and the blocks that they stand in go on with each other too. A `repeat` of which only the number changed also goes on. The two runs change places at one grid time, once the orders have arrived and no burn is lit. The new run goes on from where the old one really stands, and not from where anybody expected it to be:

- **A line that goes on with an old one takes over its state:** a wait its end, a `repeat` the turns that it has done, a `var` and a `let` their values, and a `when` that has fired stays fired. The body of a `when` or `whenever` that is under way goes on.
- **If the line at which the old run stands was changed or taken out,** the new one begins with the first line behind those that the old one had finished in that block. If the block is gone too, the same is asked of the block around it. Each branch of a `together` and each body that is under way has a place of its own.
- **What stays in force is that of the new text:** its limits, its aims, its handler, and every `when` and `whenever` that stands before the place. One that is new or changed is armed at the change of places, and the body of a changed one ends. If its condition is true by then, it fires at once, so the Console says before the sending which ones probably will.
- **A change to any other line that has already run does nothing.** The Console names such lines before the orders are sent, from the prediction, and the next report says what came of it.
- **Claims, last orders, the hand and the go pass on.** A flight that was handed over is the player's own from the change of places on, and goes on like a first that is left to run. A go that was given at its gate stays given, and so does the player's own that was given beforehand. The program's falls away, because it was for the old text: when orders arrive before the go, the go gate waits for the player, also if the old text goes on. While the go is still to be given, the first gate that the new run reaches is the go gate. If the new text has none left ahead, the old run goes on, because nobody could give the go.
- **The vehicle checks the text against what is aboard.** If a part that it needs is gone, the old run goes on, and the next report says so.
- **If the old run has ended by then,** the orders do nothing. Whatever runs goes on, and the next report says so.

**Ownership is held, not decided step by step.** A write latches its channel at the writer's rank, and lower-ranked writes are dropped and logged. Steps and holds do not latch. The others, highest first:

1. The hand with the guard lifted, until the guard closes or an abort (below). This is for guarded controls that have a state, which no family has yet.
2. An abort handler, until its block ends, and in flight for each control at most 10 s after it was set (first figure). What it sets leaves the hand. A run that it starts is a run like any other.
3. The hand, until `ReturnChannel`, `Leave` or an abort (below), and on a test stand until the test has ended.
4. The body of a `when` or `whenever`, until it ends.

An order by hand takes its control by itself, also if the control stands there already. `TakeChannel` alone is for a verb, and for all controls of an axis at once.

**A stick takes its axis,** which is the setting and the stick of that angle. It does so only with an order that is more than a tenth of the way out, after one that was a tenth or less, or as the first of all. Any other order for a stick that isn't in the hand does nothing. So one that is let go, or trembles about the middle, takes nothing. When the link closes, the vehicle takes the stick as let go. The shell sends the place of each stick anew when the clock starts to run, after loading and when a link opens. Such a message moves a stick that is in the hand and never takes one.

**A verb has no state that a hand could hold.** Pressing `engine.shutdown` latches nothing, and neither does its lifted guard. A run's order for the same verb always acts. Otherwise a player with a hand on Stop would hold back the rule that stops the engine. A player who wants a verb for themselves, such as the cutoff of a burn, sends `TakeChannel` for it on purpose.

**Giving back** (`ReturnChannel`). A control with a state goes to the value that the run ordered last, also if that order was dropped. A verb that was taken and ordered meanwhile isn't made up, because it was an act of its moment. The Console names it. A control whose part is gone leaves the hand.

**Verbs that need a go.** `start` of an engine is refused, with a reason in words, unless the vehicle has a test or flight under way whose go gate has been passed. After a no-go, while the run's handler runs, and after the end of the test it is refused again. The schema of the family says this (`family.engine/1`) and not the file, so a mod can't leave it out. On a test stand every other control is refused too while no test runs ([design of Procedures](../design/procedures/04-running-a-test.md), 4.2). On a pad it is the same, but for the battery of the guidance unit that leads and the lights of the cabin, because without them somebody in the cockpit sees no panel. What was set before the starting Commit isn't in the hand when the run begins (there, 9.1).

**Aborts.** An abort cancels the run's other tasks, disarms its limits and runs the handler once. There, a command to an absent part, a refused command or a faulting statement is skipped, and every `if` needs an `else`, which an unreadable condition takes. Elsewhere a fault is an abort: a non-finite value, a missing or long-invalid channel, a refused command, or over 16 commands from one run in one step (our choice; a command to `[*]` counts as one). A write that the hand holds back, or that finds no power, isn't refused. It has no effect. If the run has no handler, it stops, the vehicle keeps its last commands and the player is alerted.

**What an abort takes out of the hand.** The run of a flight is the one that its starting Commit began, and after it any that follows by `start` or replaces it. If none of these is running any more, it is the next one that the player starts on the vehicle without `take`. When it aborts and has a handler that orders something or starts a text, three things happen at that grid time, before the first statement of the handler:

- Every control of the vehicle, and of what it stands on, leaves the hand, and the Copilot ends. A guard that is up has to be closed once before it counts again. A hand-over that was to end at the next gate is forgotten.
- Every claim that another run took from the flight's run goes back to it, and that run's latch there ends. What it writes there from then on is dropped. The last orders are forgotten, so a control that is given back stays where it is until something orders it.
- The stick goes to the middle. No other control moves until something orders it.

So a run that the handler starts finds its controls free, and a player who flew every axis doesn't have to open the parachutes too. Without such a handler nothing leaves the hand, because nobody else would fly.

While the handler's block runs, the hand and the Copilot can't have a control that the handler has set less than 10 s ago, and no other run can `take` one that the handler writes. An ending can last for minutes, and when it runs because no reading is left, the player may have to steer. The hand can take any other control at once, and what it takes then stays in the hand when the next run begins. An order that left a distant Console before the abort could be seen there does nothing.

When any other run aborts, and on a test stand, the hand loses only what the handler sets, when it sets it, and what a run that it starts writes itself, at that start. So nobody loses the stick because a small text beside the flight gives up.

**The player can order it.** `AbortRun` aborts a run at the next grid time, or one light-time later from a distant Console. A run whose jobs are still under way just ends, and its handler doesn't run. One begun by `start` always runs its handler, also at its first grid time. The checker warns about a text without a handler, because then `AbortRun` leaves every control where it is.

**Gates.** A `gate` is a Commit Gate. `needs` is checked at every grid time until the gate ends. While it holds, a player in the seat or at the Console may `Commit`. While it doesn't, the gate reads no-go and only lifting the guard commits. A `Commit` says whether its control showed no-go. The core judges `needs` when the command takes hold, one light-time after it was sent. If `needs` fails then, a `Commit` that didn't show no-go is refused, so nobody goes past a limit that they didn't see. If `needs` holds, the go is an ordinary one, whatever the control showed. Either way they may answer `NoGo` instead, which runs the gate's `else` block at once. If `within` expires first, the gate commits itself if its `needs` hold at that moment. Otherwise it runs its `else` block and, on a flight the player isn't flying, alerts them. In the Simulator the player may also send any gate, condition, bound or limit down the branch they choose, so that every branch can be rehearsed.

A `gate auto` commits itself as soon as `needs` holds. So does any gate on a flight the player isn't attending (02, section 7), or whose signal round trip is longer than its `within`, whether the flight is delegated, waived or a first left to run on its Procedures. Asking for more than 10x releases the vehicle but doesn't end attendance: the clock stops when the next gate opens, and the gate waits. Two kinds of gate never commit themselves, and run their `else` when `within` expires without an answer. One is the gate that starts a test or flight, unless its go was given beforehand: by the program for a delegated or waived one, or by the player with the starting Commit of one without a crew that they let run by itself. With a crew aboard, one that the player starts always waits for the player's go. The other is a `gate hold`, a hold point (game design 5.7) that a Procedure places where the vehicle can wait. On any flight it stops the clock and alerts the player when it opens, so that a Console up to about 2 minutes away can approve or abort. Every gate passed is a point the player can rewind to ([04](04-saves-and-replay.md)).

**The starting Commit and the go gate.** A run that the player starts begins with a Commit that is no line of its text. It is a gate all the same: an event, and a copy to go back to, the one that is always kept. The go gate is the first `gate` that such a run reaches, and it is what this document calls the gate that starts a test or flight. It doesn't commit itself, also if it says `auto`, unless its go was given beforehand. Such a go takes effect no sooner than the planned hour of the liftoff asks, if there is one, and the `within` of the go gate counts from that moment. It stands, also after somebody took the flight over and left it again, and what the program asks once more at the go (below) is asked then too. **With a crew aboard it doesn't stand:** when somebody takes the flight over before the go, the go gate waits for the player. When new orders arrive before the go, the program's go doesn't stand on any flight (above). From the moment at which it falls away, the flight counts as a first of the player's own: the clock stops when its go gate opens, and the program asks nothing more. A text without a `gate` has only the starting Commit, which is then its go gate. A run begun by `start` has neither, and its first gate is like any other.

**How long a count takes** is worked out before it begins, because the player and the schedule choose the hour of the liftoff and not that of the count. It is the time from the first statement to the liftoff in the planned run from which the predicted trace comes, where nothing breaks and each gate is answered as it opens. It is rounded up to a whole minute, so a count can be done early. The core gives it with the design of the flight.

**The program asks again at the go.** While the go gate of a delegated or waived flight is open, the core also asks whether every condition, as it is measured now, lies inside the Envelope or within the value that the waiver was signed for, and whether the worst case still clears every limit (section 11). While one of these fails, the gate is judged as if its `needs` didn't hold, whatever they say: it reads no-go, doesn't commit itself, and runs its `else` when `within` expires.

**Light-time.** `runs on ground` executes at a Site: reads are one light-time old, and commands and uploads arrive one light-time later. A player at a Console has the light time between that Console and the vehicle. Consoles stand on Earth and wherever named Crew are, aboard a vehicle or at a Site (game design 5.13). Using a crew's Console means taking the seat there, and it needs a working link to the vehicle: line of sight and enough data rate. Every command, a `Commit` included, takes hold one light-time after it is sent, and only over an open link. The Console shows the last readings received there, with their age (simulation document 05, GNC-M17 and M18). An alert from a vehicle with no crew aboard stops the clock when its signal arrives, and not while the link is down. On a crewed vehicle the seat has no delay, and an alert stops the clock at once.

**Waiting for the link.** Without an open link a command is refused, unless the player has said that it may wait. Then the World keeps it, sends it at the grid time at which the link opens, and lets the player call it back until then. So it leaves at the same tick at every warp, also when nothing stops the clock for it.

**Which Console has a vehicle.** A vehicle obeys its own seat and one other Console, and the World keeps which one that is. Commands from any other are refused with that reason. It passes on by two commands in either order, one from each Console, and takes effect when the second has reached the vehicle. When no signal of its Console has reached the vehicle for ten round trips between those two, and for at least 10 minutes (first figures), the word of the other is enough. The vehicle decides this, so it never obeys two. So a silent Earth doesn't keep a crew from its own lander ([design of Procedures](../design/procedures/12-far-from-the-desk.md), 12.3).

**The Copilot** (game design 8.3) flies what the player hands to it: one axis or all of them, until the player says otherwise or until the next gate, where each axis goes back to the one who had it. The controls of an axis are those whose family file names it (06, 7.1). The Copilot has no plan of its own. It does what the flight's run orders, with the same controls as the hand, so they move on the Console and carry its mark.

- **Pitch, yaw and roll** it flies with the stick, and there it is a shipped Procedure, one for each. An order of the flight's run for the setting of that angle isn't carried out but kept, and the Copilot moves the stick until the vehicle stands where `.wanted` says (section 6). Without such an order it holds the angle that it found. As with the hand, the setting follows the attitude meanwhile. The Copilot has the delay of a person and the light time of the Console in use. When the angle goes back to the flight's run, the setting goes to the kept order. While the link is closed that is so too, so a flight never waits for a Copilot that can't reach it.
- **Every other control** it moves when the flight's run orders it: at that grid time, in that place among the orders, and with the effect that the order has without a Copilot. So no order waits for a second run, and none is lost when one text goes on with the next.

- **One verb once.** When the player accepts an offer of the Help, the Copilot does the verb that it named, at that grid time and with the rank of the hand. It holds nothing after that, and the axis stays with whoever has it. For the certification the verb counts as taken (section 11).

Touching a control takes it back, and `ReturnChannel` hands it over again. The Copilot works only at the seat or Console in use: `Leave` ends it, as an abort that empties the hand does, and the vehicle's own Procedure has those channels again. If the vehicle has no running Procedure, the interface says so before it sends `Leave`.

**The Watch Bill** (game design 5.14) is the one Procedure `for agency`, and it may be empty. It can read the estimates of every craft and Site. An address in it begins with the short name of the craft or Site, which no two share. The World keeps the number of the craft beside the text, so a new name changes only the text, and a line about a craft that is gone does nothing. The Watch Bill may only use `when`, `whenever`, `if`, `note`, `alert flight` and `quiet`. It can add to the default warp stops of foundations section 4.2 and turn any of them off, except predicted impact, storm onset and newly detected failures on a crewed vehicle. On a flight whose crew has a grounded block aboard (game design 7.6), each gate stops the clock too, whatever the Watch Bill says. On an unattended flight a planned event, such as a maneuver, an entry or a change of sphere, doesn't stop the clock unless the Watch Bill asks. A flight whose figures its text reads, in any branch, is run in full and never from a table (02, section 11), so a Watch Bill that reads every flight slows the highest warp.

**What the core tells the Console about a flight,** beside its readings: who has each axis, and the ways out. A way out is what a no go or an abort would do first if it came now, with the moment until which that is so. What it would do is read off the checked tree with the present readings. The moment is the end of the gate's `within` for a no go, and comes from the predicted trace for an abort. The rules for both are in the [design of Procedures](../design/procedures/08-the-first-flight.md), 8.8.

## 8. Compiler and machine

The tree, checked against the vehicle, compiles to a module for a register machine without maps, clocks or random numbers.

- **Metering.** Each instruction has a fixed, published cost in units of about 2.2 ns. A run gets 2,000 units per 10 ms step, 500 of them reserved for limits and the handler, and cannot bank them (our choices). A task out of budget resumes next step.
- **Costs.** Arithmetic, compare and branch cost 1 (measured); `sin` and its kin 15, from the 30 to 32 ns our research measured; `table`, `all`, `any` and `[*]` 2 per point or part. The rest are set at The Stand.
- **Logging.** A run's commands are events (04). A `hold` logs only its start and end.
- **Speed** is that of a release build, which PRC-04 measures. In a debug build this crate stays as little optimized as the others, so that comparing the two means something.

**Measured here.** A prototype metering every instruction ran 23,000 instructions of arithmetic and branches in 51 µs on one core of a shared 2.8 GHz Xeon (±50%); native Rust took 27 µs. It resumed a stopped run with identical bits and cut a run off at the same instruction each time.

## 9. Two views, one tree

**The text is the stored form, and both views edit one lossless syntax tree,** comments included.

- **Layout is fixed** by one formatter on every commit, so `print(parse(t)) == t`. The tree keeps no spaces and no breaks, so all of it follows from these rules, and the texts printed in the documents are laid out by them:
  - **A block** goes in by two characters and begins under its statement. Only behind `if` and its `else` it stands on the same line, if it is one statement without a block and without a comment, and both fit on that one line together.
  - **A blank line** stands before everything behind the header that is in no block, except between two declarations of one kind and between two statements that aren't a `step`. Inside a block there is none.
  - **A comment** stands over its line, as `# ` and its words. A blank line comes before both.
  - **A line** has at most 100 characters. A statement that is longer is broken before `needs`, `within` and `at most`, before the `until` of a `hold` and before the `else` of a `limit`, at all of these places. A condition that is still too long for its line is broken at its loosest joints outside of brackets: before each `or`, or before each `and` if it has no `or`. The same goes for a piece of it that is still too long. A table is broken behind its commas, with each line as full as it can be. All that follows the first line of the statement goes four characters further in than it.
  - **One space** stands between two words, numbers, texts or values in brackets, on both sides of a sign that joins two values, behind `,` and `:`, and between a number and its unit. None stands before `,` or `:`, inside brackets next to them, between the name of a function or a channel and its bracket, behind a minus sign that belongs to one value, around `^`, or inside a unit.
  - **What has no such place,** such as a message, stays whole however long it is.
- **Sentences** come from translated templates: one per statement, a display name per channel, a phrase per operator and function. The rules for them are in the [design of Procedures](../design/procedures/01-one-text.md), 1.2. The ascent's cutoff reads "inertial speed, less twice its uncertainty, is above cutoff"; its table is a two-column grid.
- **Sentence editing is structural.** The player picks a statement and fills each slot from this vehicle's channels of the right dimension, or with nested slots for arithmetic. An empty slot is `?`. While the code has a syntax error, sentences show the last good version, grayed.
- **Access.** Each statement is one accessible item named by its sentence and state. **Depends on the engine choice:** AccessKit under Bevy (to be confirmed on 0.20), Slate under Unreal.

X-12 ([09](09-risks-and-first-experiments.md)) tests a mock-up with people before we build editing. At The Handover the real view must pass the same test.

Rejected: blocks only, where players of Juno: New Origins call complicated conditions "the bottleneck" ([thread](https://steamcommunity.com/app/870200/discussions/0/3096727531027778323)); sentences as a second syntax; free layout, which gives one tree two texts.

## 10. From a flown flight to a draft

**A recorded flight becomes drafts by fixed rules, and the player then edits them.** Each text in which a control was taken gives one. Every text before it on the way there is copied, because its last line has to start the draft ([design of Procedures](../design/procedures/11-handing-it-over.md), 11.4).

1. Each gate passed becomes a step that opens with that `gate`. Its `needs` are the limits the player set for it. Its `within`, its `else` block and the `on abort` handler come from the Procedure the flight was flown with, or from the reference Procedure if there was none. Only a limit set for the whole flight becomes a `limit` line.
2. Each switch or button command becomes `do` or `set`. Each stretch of continuous control becomes a `hold` on the target it was steering to, such as `guidance.pitch` or an acceleration, at a `table(...)` of at most 8 points. The table is fitted to the vehicle's estimated state, within 2% of the target's range (our choice). The position of a stick or throttle is never written.
3. A command within 2 s of the previous one follows a timed `wait`. Any other waits on the first channel in a fixed list that rose or fell steadily, such as ground speed; the editor offers others.

The flight is flown once more as a flight job from the original launch record, with the unedited drafts and copies in their places. Each of them is judged by itself. If its run was clean in the recorded flight (section 11), but for the hand and the Copilot, and is clean in the job too, the recorded flight is its first evidence.

## 11. Identity, certification and sharing

A Procedure is named by its `id`. Its **logic hash** covers the checked tree without comments, notes, step names, messages, `calls` and the values on `given` lines, plus the language version and the logic hashes of Procedures it starts, whose modules are stored with it. Its **form** is the same hash without the numbers of those limits whose stricter side can be told (below), and with the forms of the Procedures it starts.

**A certification** belongs to a form on a block of an Article. It holds at most 32 points, one for each clean run ([Record](../design/record/08-envelopes.md), 8.1). A point has the conditions that its run reached, the Site the flight started from and the one it came down at, if there are such, whether a crew was aboard, and the numbers of the limits it flew with. The Envelope is what lies around the points, and simulation document 15 owns its shape and the statistics. A plan counts a point only if none of its own limits is looser than the point's. So a stricter version needs no flight of its own, and the looser limits of two flights don't add up: one flight must have had all of them at least as loose. Each version keeps the module to which it was compiled when it was committed, and launches with that one. **A flight leaves by itself only if every text on its way through is certified,** and with a crew if one is aboard ([design of Procedures](../design/procedures/11-handing-it-over.md), 11.6).

**A run is clean** when it ended at its last statement, no unit was lost in it, none of its gates was passed on an override, and nothing that a limit depends on was read worse than the bad edge of its band (game design 5.11). The limits are every gate limit, every `limit` line and every limit on the Margin Sheet. A run ended by an earlier `stop`, an abort or a fault, or inside a gate's `else`, didn't succeed. Each run of a flight is judged on its own part, the override, the hand and the Copilot included: what went wrong in the entry takes nothing from the ascent. A run in which the hand or the Copilot took a channel is evidence only for the draft made from it. A text without an end counts as ended once the first turn of its last `repeat every` is over, or after 30 days if that is later (first figure), and runs on. The questions in their order, and the words for them, are in the [design of Procedures](../design/procedures/11-handing-it-over.md), 11.2.

**Which limit is stricter.** A number belongs to a limit if it stands in the `needs` or the `within` of a gate or in a `limit` line, and so does a `given` value that is used nowhere else. A `given` value that the text also orders something with, such as the throttle, the loads or the speed of the cutoff, is a setting, and the Envelope judges it. When two versions or plans are compared, a setting has the same value on both sides. To compare two versions, the side of a comparison that has no reading in it is worked out with the numbers of each. Where the reading has to stay under it, the smaller result is the stricter one, and where it has to be over it, the larger, on whichever side the reading stands. For the `within` of a gate it is the shorter time. That can't be said under a `not`, in an `or` or an `any`, beside an `is`, with a reading on both sides, or of a number on the side of the reading, such as the 0.9 in `abs(oxygen.level - 0.9) < 0.01`. A number there is part of the form, and changing it is like any other edit. If it is a `given` value, a point counts only for a plan with the same value.

**Version, plan, number.** A version is a committed text with the defaults on its `given` lines, and `source` names it. The plan is the set of values that the starting Commit carries, and is no part of the version. A line's number counts every `decl` and every `stmt` in the order of the text from 1, those in blocks included. Comments don't count. 0 is the starting Commit. What a player writes has ids that begin with `own.`, and no pack may be called `own`. Two players can both have an `own.ascent`. So the id in the header is no part of the logic hash either, `start` counts through the logic hash of what it starts and not through its name, and an import whose id is taken asks for a new one.

| Change | Effect |
|---|---|
| Comment, note, step name, message; a setting that keeps the flight inside the Envelope, also if a limit compares with it; a `given` value that stands only in limits and makes none of them looser | None |
| Numbers of limits, one or several, all of them stricter | New logic hash, same form. It stays certified |
| Numbers of limits, also through a `given` value, so that no clean run had all its limits at least as loose, or with a crew aboard none that had a crew too | Has to be flown before it can leave by itself, because no point counts for it. In a text that another starts, that holds for the flight of both |
| Game update | Stays certified and keeps launching its stored module; only an edited one meets the new compiler. Its bands are computed again, and it won't launch unattended while any margin is negative |
| Any other edit, also to a Procedure that it starts | New logic hash and new form, uncertified |
| New orders to a run under way (section 7) | The new version gets a point from this flight only if every line that ran before the change goes on in it |
| New block of the Article, or one of its families changed by adopted content | Outside the Envelope for that block: it flies on a waiver, or as a first |

**Waivers** (game design 5.11). When a certified Procedure is scheduled outside its Envelope, the core works out the worst case inside the wider band (simulation document 15). If that clears every limit on the Margin Sheet, the program raises a waiver and alerts the player. Signing it is a logged Commit, and reaches as far as the planned values that the waiver showed. The flight then runs unattended, and a clean one widens the Envelope. If any limit isn't cleared, no waiver is offered and the flight is a first. The first flight of a Procedure with a crew aboard is always a first, whatever its worst case.

**Inside the Envelope** a flight launches unattended only if its worst case, on what the agency believes by then, still clears every limit. If new evidence such as a teardown means it no longer does, that flight is a first too: the Manifest holds it and alerts the player. The certification stands.

A Procedure is shared as its text (04), without evidence. Import checks it against the player's vehicle and lists every channel it commands.

**Errors and causes.** One checker runs on every edit, in `helio procedure check` and on import. In the Simulator a run can be stepped by statement. Every command carries its cause for the Why trace.

## 12. Mods

**First-release mods are content packs:** text and fixed assets, loaded like `packs/base` (06). A pack may not change physics, real bodies, the wall between truth and estimates, random draws, the save format or the Procedure machine.

**Packs have no load order.** Every id starts with its pack's id. Changing another pack's definition takes a `patch` entry naming the field, the hash of the old value and the new value; the result loses its acceptance pass and is labeled "modified". Two patches to one field are a conflict. Rejected: last loaded wins.

**Code mods are not in the first release.** One would offer pure functions to expressions from a WebAssembly sandbox, which keeps untrusted code away from the rest of the computer. Wasmtime, the earlier plan, had at least five critical escapes in its Cranelift compiler in 2026 ([advisories](https://rustsec.org/packages/wasmtime.html)), so we would use `wasmi`, an independent interpreter with metering ([crate](https://crates.io/crates/wasmi)).

## Acceptance checks

| Id | First due | Check |
|---|---|---|
| PRC-01 | Stand | For 100,000 generated trees, `parse(print(tree)) == tree` |
| PRC-02 | Stand | Every Procedure here and every expression in `packs/base` parses, as do `3 s`, `min(a, b)` and `-2^2` (as -4); `nav.altitude_msl == 70 km`, `-40 degC` and 48 other listed strings fail |
| PRC-03 | Stand | After a seeded overpressure `base.static-fire` orders the shutdown at the first grid time at which the reading of the chamber pressure is past its limit, and the same with either of the two sensors of that reading silent. With both silent, or with one that jumps by 10 of its spreads, it orders the shutdown within 3 s, for want of a valid reading. A dead sensor that no line of the text reads stops nothing |
| PRC-04 | Stand | A run cut by budget stops at the same instruction on x86-64, ARM64, debug and release. 32 runs spending full budgets on the costliest instruction mix take under 200 µs per step on the machine of section 8 |
| PRC-05 | Seat | Aborted at every statement, with the engine missing, and with every `nav` channel invalid, the ascent always separates the capsule, and later throttle commands change nothing |
| PRC-06 | Stand; unattended flights at Handover | A gate waits for the player's `Commit` on a flight the player attends, also above 10x, reads no-go whenever its `needs` fail, and runs its `else` at once on a `NoGo`, even while they hold. At expiry it commits if its `needs` hold and runs its `else` if not, but a `gate hold`, and the gate that starts a test or flight whose go nobody gave beforehand, always run their `else`. The go is given beforehand for a delegated or waived one, where what the program asks again at the go counts like the gate's `needs`, and for one without a crew that the player let run by itself. With a crew aboard, none that the player started leaves without their go, however it was begun, nor does one that the program started and that somebody took over before the go. No flight that the program started, with a crew or without, leaves without the player's go once new orders have arrived before the go, also if the old text goes on. Any other gate on a delegated, waived or first flight nobody attends commits itself when `needs` holds, and a no-go alerts the player |
| PRC-07 | Handover | Editing a comment or making limits stricter, one or three at once, keeps the certification, and so it does in a started Procedure. A looser limit clears it if no clean run had all limits at least as loose, also on a `given` line that only limits use. With a crew aboard only clean runs with a crew count for this. In a started Procedure it clears that one, and the flight can't leave by itself. A number under a `not`, any other number outside the `given` lines, or any other change to a started Procedure clears it. A run that ends in a gate's `else`, or that passed a gate on an override, certifies nothing, and the run after it in the same flight still does. After a compiler change a certified Procedure launches its stored module |
| PRC-08 | Handover | Drafts from 20 recorded ascents parse, have at most 40 statements and, flown again, stay inside the flights' bands. Each has the gates and gate limits of its flight, and none sets a stick or throttle position |
| PRC-09 | Orbit | Over 40 years in Coast, the Long Shot orders issue the same commands at the same ticks with `advance` calls of 1 hour and of 30 days. Campaign keeps their order: timed commands at the same ticks, others within 1% of the time since launch (our choice) |
| PRC-10 | Orbit | The supplied orders of the Long Shot through a silence of 200 days, with both radio sets sound and with the second one dead. The dish is held to the Earth until a signal arrives again, and the radio set is changed every 90 days. With four instruments on, a step loss of power that leaves less than the reserve switches off all of them but the ion telescope, and the sender never goes off |
| PRC-11 | Orbit | A findable wait records its crossing within 1 µs. A stepped input, a condition true at arming, and noise that stays within 1 sigma of a `whenever` threshold each fire once |
| PRC-12 | Orbit | A ground run at 20 light-minutes reads telemetry 20 minutes old, and its command lands 20 minutes after sending. A hand command and a `Commit` from a Console are delayed the same way, and an alert from the craft stops the clock 20 minutes after it was sent. From the Console of a crew 0.1 light-seconds away, each of these delays is 0.1 s |
| PRC-13 | Orbit | The Moon flyby's corrections are the same bits on x86-64 and ARM64. An aim that can't be met, or needs more than its allowance, lights no engine, and leaves the aim not `solved`, also after an earlier correction that was good. Dragging a burn changes only that burn's numbers. A burn reached after its ignition time lights no engine |
| PRC-14 | Public build | Two packs patching one field fail to load. Every statement kind can be made and edited by keyboard alone and by gamepad alone |
| PRC-15 | Public build | A certified Procedure scheduled 10% over its heaviest payload, and one on a new block, each raise a waiver when the worst case clears every limit, fly unattended once signed, and widen the Envelope after a clean flight. With one limit not cleared, or with a crew aboard for the first time, no waiver is offered and the flight waits for the player's own Commit. When new evidence takes the worst case of a scheduled flight inside the Envelope past a limit, that flight is held and the player alerted |
| PRC-16 | Seat | With the Copilot on every axis the suborbital flight is completed, and so it is in six more flights with the Copilot on one axis each. Any one axis can be taken back at any moment with one action. `Leave` in the middle of the turn after the separation still ends with the heat shield ahead. Every Copilot command appears as a moved control, and after `Leave` it issues none |
| PRC-17 | Orbit; storm onset at Public build | A delegated flight whose readings all stay inside the 99% band, and a planned Long Shot maneuver, don't stop Run Ahead. The three fixed stops on a crewed craft still do, whatever the Watch Bill says |
| PRC-18 | Seat | At 50 moments from the start of the engine to the separation the flight's run aborts, each in a copy in which just before every control that is still there went into the hand, but for one axis that the Copilot has and for roll, which a side run has taken, and the stick is held out. At that grid time nothing is in the hand, the side run has lost roll, the Copilot has nothing, the stick stands in the middle, and what any other control is set to has changed by the handler's orders alone. The stick takes nothing until it has been let go. Where the handler lasts longer than a grid time, pitch taken again meanwhile is still in the hand when the next run has begun. When a second run beside the flight aborts instead, only what its handler sets, and what the run that it starts writes itself, has left the hand |

## Open questions

| Question | Who decides |
|---|---|
| Can `sim-control` supply estimates as segments, and attitude slews in closed form, in Coast and Campaign? If not, standing orders cap warp | Simulation lead |
| Does the game ship on the Mac App Store? Rule 2.4.5(iv) bars downloading "additional code, or resources to add functionality" ([guidelines](https://developer.apple.com/app-store/review/guidelines/)), which may cover packs. Are code mods wanted? | Puyang |

## Sources

- [Simulation foundations](../simulation/00-foundations.md), sections 4, 5 and 7; [game design](../design/game-design-document.md), sections 5, 7 and 12
