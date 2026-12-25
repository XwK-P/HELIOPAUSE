# Procedures and mods

A Procedure is anything done over time: a checklist, an ascent program, a probe's orders for forty years. The player's hand, a Procedure, a test and our automated test pilots operate a vehicle through the same commands, so a hand-flown flight can become a Procedure, be certified and handed over. We build one small language of our own, with physical units checked while typing, shown as sentences or as code. Its machine charges for every instruction, can be saved at any instant, and sleeps through decades of time warp because its waits are conditions the simulation can solve for. First-release mods can't contain programs: they are text files, pictures and sounds. Mods with code may come later; the best-known tool for running strangers' code safely had at least five critical security flaws in 2026.

Status: draft for review, 2026-12-25

## 1. What is built when

| Milestone | Built |
|---|---|
| The Stand | Grammar, checker, formatter, code view, machine, Stand statements (section 4) |
| The Seat | Seat statements, gates, hand takeover, read-only sentences, stepping |
| The Handover | Sentence editing, flight to draft, certification, `start` |
| Orbit and return | Flight plans (`burn` and aims), waits and limits in Coast and Campaign, ground runs, standing orders, the Watch Bill, a two-stage test ascent |
| First public build | Frozen instructions and costs, content packs, screen-reader use |
| Later releases | Pad flows and routes, as `for site` and `for route` (release III, our proposal); code mods if approved |

**Scope.** Procedures operate vehicles, and later Sites. Building, scheduling, crew assignment and session commands such as `Hold` go through `helio` as command files.

## 2. Decision

**Our own language and machine, in `helio-procedure`.** Units are in the type system, a closed set of statements lets sentences and code convert both ways without loss, a wait is data the scheduler can read, and a running Procedure is a few hundred bytes. The cost is building the editor and debugger ourselves.

Rejected: Luau (typed Lua) inside WebAssembly, which our research recommended. An image saved mid-run was 704 KiB (63 KB compressed) and valid only for one build of the interpreter, which breaks century-long orders.

## 3. A Procedure in the code

```rust
// from helio-command: ChannelId, Value, Estimate (section 6), Command
pub struct Cause { run: u64, statement: u32 }
pub trait Host   { fn read(&self, c: ChannelId) -> Estimate;
                   fn emit(&mut self, c: Command, why: Cause); }
pub struct Run   { module: [u8; 32], source: [u8; 32], host: HostId,
                   tasks: Vec<TaskState>, claims: Vec<ChannelId>, latched: Vec<ChannelId> }
```

`helio-procedure` depends only on `helio-math`, `helio-units`, `helio-time` and `helio-command` ([01](01-architecture.md)); `helio-sched` implements `Host`. So a Procedure cannot name truth tables or `helio-seen`. `source` is the hash of the text.

## 4. The language

Values are illustrative. `base.static-fire`, not shown, uses only Stand statements.

```
procedure "Suborbital ascent" id base.mr3-ascent language 1
for family base.mr3
runs on board
given cutoff: speed = 2.2 km/s
limit nav.q < 45 kPa else abort "dynamic pressure"
on abort:
  do engine[*].shutdown
  if tower.armed is on: do tower.fire
  else: do capsule.separate
  start base.mr3-entry

step "Ignition":
  gate "Go for launch" needs all(pad.ready, capsule.ready) within 10 min else: stop "scrub"
  do engine[1].start
  gate auto "Launch commit" needs engine[1].chamber_pc > 2 MPa within 3 s else:
    do engine[1].shutdown
    stop "pad shutdown"
  do pad.clamps.release
step "Pitch program":
  hold guidance.pitch at table(nav.ground_speed, 60 m/s: 88 deg, 400 m/s: 62 deg, 1500 m/s: 40 deg)
      until nav.inertial_speed - 2 * nav.inertial_speed.sigma > cutoff
      or engine[1].chamber_pc < 0.5 MPa, at most 150 s else abort "no cutoff"
step "Cutoff":
  do engine[1].shutdown
  do tower.jettison
  do capsule.separate
  start base.mr3-entry
```

```
procedure "Long Shot standing orders" id base.longshot-orders language 1
for family base.longshot
runs on board

whenever power.margin < 5 W:
  set plasma.power to off
  wait 1 h
  if power.margin < 5 W: set transmitter.rate to low
  alert flight "Long Shot is shedding load"
whenever link.silent_for > 90 d:
  set attitude.mode to earth_point
  wait until link.silent_for < 1 d, forever
repeat every 7 d:
  set attitude.mode to earth_point
  do recorder.playback
  wait 8 h
  set attitude.mode to spin_cruise
```

Due at The Stand: the first four rows and `given`, `let`, `if`, `step`, `note`. Due at The Handover: `start`. Due at Orbit and return: `burn`. The rest are due at The Seat. A statement ends at once unless its row says otherwise.

| Statement | Rules |
|---|---|
| `set C to E`, `do C` | A `set` to the current value sends nothing |
| `wait T`; `wait until B, bound` | Ends when `B` is true, even at once, or at the bound. A missing bound is an error, here and in `hold` |
| `stop`, `abort`, `alert flight` | `stop` skips the handler. `alert flight` stops warp |
| `limit B else abort` | Lasts with the run; trips when `B` is false |
| `hold C at E until B, bound` | Recomputes `E` ten times a second until `B`; the last value stays |
| `gate` | Ends on commit or no-go (section 7) |
| `var x = E`, `set x to E` | A `var` can change; a `let` cannot |
| `together:` with `and:` | Branches run in written order; ends with the last |
| `repeat N times:`, `repeat every T:` | An overrunning turn skips the missed start |
| `when B:`, `whenever B:` | Fires when `B` turns true or is true when armed. `when` fires once. `whenever` never overlaps itself and re-arms once `B` has cleared by the larger of 1% and 3 sigma (our choice) |
| `burn` | Ends at cutoff, or at its bound. See below |
| `start id` | Only as a last statement. The new run inherits the claims |

**A flight plan is part of a Procedure.** The planner in the orbit view ([game design](../design/game-design-document.md) 5.3) edits a draft like this one. Dragging a burn rewrites its `given` values and nothing else.

```
procedure "Moon flyby" id base.moon-flyby language 1
for family base.lunar-probe
runs on board
given departure: date = 1959-10-04T02:24
given push: speed = 3.14 km/s
aim past_moon: flyby moon with across = -7900 km, down = 0 km, arrival = 1959-10-06T14:16

step "Leave Earth":
  burn "Departure" with engine[1] at departure by push, 0 m/s, 0 m/s,
      at most 8 min else abort "long burn"
step "Correct":
  burn "Correction 1" with engine[2] at departure + 26 h toward past_moon using 30 m/s,
      at most 5 min else continue
  if not past_moon.solved: alert flight "Flyby is off target"
```

- **What a burn does.** It turns the craft, settles the tanks, lights the engine early by the time half the burn takes, and cuts off when the estimated change of speed is reached. All of that is ordinary commands.
- **`by`** gives the change of speed along the motion, out of the orbit's plane, and outward.
- **`toward`** solves for the change that meets the aim. The core solves it when the burn's lead time begins, in full gravity, from the agency's estimate (simulation document 01, ORB-M11). The simulation team expects 50 to 120 ms at worst. If ten rounds don't converge, or the answer needs more than the `using` allowance, no engine lights, `solved` is false and the `else` applies. The allowances add up to the correction propellant on the Margin Sheet.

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
           "for" ("family"|"site"|"route") id NL "runs on" ("board"|"ground") NL
           (* or "for agency" NL "runs on ground" NL *)
decl     = "given" name ":" type "=" expr | "limit" expr "else abort" string
         | "aim" name ":" ("flyby"|"orbit"|"place"|"meeting") id "with" goal {"," goal}
         | "on abort:" block
goal     = name "=" expr
stmt     = "step" string ":" block | "set" (address|name) "to" expr
         | ("var"|"let") name "=" expr | "do" address | "wait" expr
         | "wait until" expr "," bound
         | "hold" address "at" expr "until" expr "," bound
         | "gate" ["auto"] string "needs" expr "within" expr "else:" block
         | "burn" string "with" address "at" expr
           ("by" expr "," expr "," expr | "toward" name "using" expr) "," bound
         | "if" expr ":" block ["else:" block] | ("when"|"whenever") expr ":" block
         | "together:" block {"and:" block}
         | "repeat" (integer "times" | "every" expr) ":" block
         | "start" id | ("stop"|"abort"|"alert flight"|"note") string
bound    = "forever" | "at most" expr "else" ("abort" string | "continue")
block    = stmt | NL INDENT stmt {stmt} DEDENT

expr     = and {"or" and}
and      = ["not"] compare {"and" ["not"] compare}
compare  = sum [("<"|"<="|">"|">="|"is"|"is not") sum]
sum      = term {("+"|"-") term}
term     = unary {("*"|"/") unary}
unary    = ["-"] atom ["^" integer]       (* -2^2 is -4 *)
atom     = date | quantity | number | address | "?" | "(" expr ")"
         | name "(" [expr {"," expr}] ")" | "table(" expr {"," expr ":" expr} ")"
address  = segment {"." segment}
segment  = name ["[" (integer|"*") "]"]

date     = digits "-" digits "-" digits "T" digits ":" digits [":" digits]
quantity = number [" "] unit
number   = digits ["." digits]
unit     = part {("*"|"/") part}
part     = symbol ["^" ["-"] digit]
symbol   = whole | [prefix] base          (* longest match *)
prefix   = "n"|"u"|"µ"|"m"|"c"|"k"|"M"|"G"
base     = "m"|"g"|"s"|"A"|"K"|"mol"|"rad"|"N"|"Pa"|"J"|"W"|"Hz"|"V"|"ohm"|"Gy"|"Sv"|"L"
whole    = "kg"|"min"|"h"|"d"|"yr"|"deg"|"t"|"AU"|"bar"|"g0"|"%"|"degC"
```

- A block is indented two spaces; four more continue a statement. `#` starts a comment.
- A `name` is lower-case letters, digits and `_`, starting with a letter. An `id` joins names and digits with `.` or `-`. A `type` is a dimension such as `speed`, or `date`, `number`, `count` or `bool`.
- Quoted words in the statement grammar are reserved, except `on`. A unit is read only directly after a number, so `min(a, b)` is a call.
- `is` compares states, counts and truth values; quantities have no equality test. `?` is a gap from the sentence view, which saves but will not run.

Content files ([06](06-content-and-assets.md)) use `sum` and below with `sqrt`, `min` and `max`. Procedures may call all of `helio-math`, plus `all` and `any`.

**Types.** A quantity is an `f64` in SI whose dimension, angle included, exists only at compile time. Adding a length to a speed is an error, as is a bare number for a quantity. Seconds round to the nearest tick only where a wait uses them. A `date` is written in UTC, as the game shows it, and stored as a tick of simulation time. A date plus a duration is a date.

## 6. Channels

A channel is one measured or commandable quantity of a vehicle or Site: `engine[3].chamber_pc`. Indices count from 1; `[*]` means every such part still attached. Navigation channels name their reference: `nav.ground_speed`, `nav.inertial_speed`, `nav.altitude_msl`. A family's file lists the regimes each channel and verb works in.

**A Procedure reads only estimates,** as the instruments do, each with `.sigma`, `.age` and `.valid`. A comparison on an invalid value is false. When the input of a wait, hold or limit has been invalid for 2 s (our choice), that is a fault.

## 7. Running, warp and control

**Runs execute at grid times** (multiples of 10 ms, [02](02-simulation-runtime.md)), after commands are delivered and in order of run id. Their commands take hold at once.

**Each wait and limit compiles to a `WakeExpr` that the scheduler owns.** A wake records the exact tick of its crossing; the run resumes at the next grid time.

| Kind | Wakes |
|---|---|
| Timed: `wait 8 h` | At its tick |
| Findable: `nav.sun_distance > 85 AU`. Every channel offers its estimate as a segment in the object's regime | By the event search of 02; also checked when armed and on both sides of each segment boundary, so no jump is missed |
| Sampled: `engine[1].wall_temp > 900 K`, or anything using `.sigma` | At the channel's update period in simulation time: up to one period late, at every warp |

- **Regimes.** A wait holds its vehicle in the coarsest regime that offers its channels. A limit holds nothing; where its channel is missing, it shows as suspended.
- **Attitude modes.** `set attitude.mode` on a coasting craft is a slew of computed duration and propellant, legal in Coast and Campaign.
- **Lead time** is 60 s if the statements after a wake issue a command that needs Live, otherwise zero.

**Claims.** A run claims every channel it writes. A second run needing one is refused unless started with `take`, which drops the first run's writes there meanwhile. Editing never touches a running copy; "Send new orders" issues `ReplaceRun`, which swaps two runs at one grid time.

**Ownership is held, not decided step by step.** A write latches its channel at the writer's rank, and lower-ranked writes are dropped and logged. Steps and holds do not latch. The others, highest first:

1. The hand with the guard lifted, until the guard closes.
2. An abort handler, until its run and any run it starts end.
3. The hand (moving a control sends `TakeChannel`), until `ReturnChannel`.
4. The body of a `when` or `whenever`, until it ends.

**Aborts.** An abort cancels the run's other tasks, disarms its limits and runs the handler once. There, a command to an absent part or a faulting statement is skipped, and every `if` needs an `else`. Elsewhere a fault is an abort: a non-finite value, a missing or long-invalid channel, or over 16 commands from one run in one step (our choice). If the run has no handler, it stops, the vehicle keeps its last commands and the player is alerted.

**Gates.** A `gate` is a Commit Gate. `needs` is checked until true, then a player in the seat or at the Console must `Commit`. If `within` expires first, the gate is no-go and runs its `else` block. Lifting the guard commits despite a failed need. A `gate auto`, or any gate in a delegated flight, commits itself. Every gate passed is a point the player can rewind to ([04](04-saves-and-replay.md)).

**Ground runs.** `runs on ground` executes at a Site: reads are one light-time old, and commands and uploads arrive one light-time later.

**The Watch Bill** (game design 5.14) is the one Procedure `for agency`. It reads the estimates of every craft and Site, and may only use `when`, `whenever`, `if`, `note` and `alert flight`. It adds to the fixed warp stops of foundations section 4.2 and cannot remove them.

## 8. Compiler and machine

The tree, checked against the vehicle family, compiles to a module for a register machine without maps, clocks or random numbers.

- **Metering.** Each instruction has a fixed, published cost in units of about 2.2 ns. A run gets 2,000 units per 10 ms step, 500 of them reserved for limits and the handler, and cannot bank them (our choices). A task out of budget resumes next step.
- **Costs.** Arithmetic, compare and branch cost 1 (measured); `sin` and its kin 15, from the 30 to 32 ns our research measured; `table`, `all`, `any` and `[*]` 2 per point or part. The rest are set at The Stand.
- **Logging.** A run's commands are events (04). A `hold` logs only its start and end.

**Measured here.** A prototype metering every instruction ran 23,000 instructions of arithmetic and branches in 51 µs on one core of a shared 2.8 GHz Xeon (±50%); native Rust took 27 µs. It resumed a stopped run with identical bits and cut a run off at the same instruction each time.

## 9. Two views, one tree

**The text is the stored form, and both views edit one lossless syntax tree,** comments included.

- **Layout is fixed** by one formatter on every commit, so `print(parse(t)) == t`.
- **Sentences** come from translated templates: one per statement, a display name per channel, a phrase per operator and function. The ascent's cutoff reads "inertial speed, less twice its uncertainty, is above cutoff"; its table is a two-column grid.
- **Sentence editing is structural.** The player picks a statement and fills each slot from this vehicle's channels of the right dimension, or with nested slots for arithmetic. An empty slot is `?`. While the code has a syntax error, sentences show the last good version, grayed.
- **Access.** Each statement is one accessible item named by its sentence and state. **Depends on the engine choice:** AccessKit under Bevy (to be confirmed on 0.20), Slate under Unreal.

At The Handover we test the view with people: four of five non-programmers should explain the ascent, change one threshold and predict the effect.

Rejected: blocks only, where players of Juno: New Origins call complicated conditions "the bottleneck" ([thread](https://steamcommunity.com/app/870200/discussions/0/3096727531027778323)); sentences as a second syntax; free layout, which gives one tree two texts.

## 10. From a flown flight to a draft

**A recorded flight becomes a draft by fixed rules, and the player then edits it.**

1. Each gate passed starts a step, the player's limits become `limit` lines, and the handler comes from the family's reference Procedure.
2. Each switch or button command becomes `do` or `set`. Each continuous control becomes `hold ... at table(...)` of at most 8 points, fitted within 2% of the control's range (our choice).
3. A command within 2 s of the previous one follows a timed `wait`. Any other waits on the first channel in the family's list that rose or fell steadily, such as ground speed; the editor offers others.

The unedited draft is flown as a flight job from the original launch record. If that flight was clean (section 11) and the draft's is too, the recorded flight is its first evidence.

## 11. Identity, certification and sharing

A Procedure is named by its `id`. Its **logic hash** covers the checked tree without comments, notes, step names and messages, plus the language version and the logic hashes of Procedures it starts, whose modules are stored with it. A certification records the logic hash, the module that flew, the vehicle block, an Envelope (the conditions covered) and the evidence, which is its clean flights. A flight is clean when it succeeded and nothing a limit depends on was worse than the bad edge of its band (game design 5.11). Simulation document 15 owns the statistics and the shape of the Envelope. A flight in which the hand took a channel is evidence only for the draft made from it.

| Change | Effect |
|---|---|
| Comment, note, step name, message; parameter inside the Envelope | None |
| Game update | Stays certified and keeps launching its stored module; only an edited one meets the new compiler. Its bands are computed again, and it won't launch unattended while any margin is negative |
| Any other edit, including to a Procedure it starts | New logic hash, uncertified |
| New block of the Article, or its family changed by adopted content | Void for that block |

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
| PRC-02 | Stand | Every Procedure here and every expression in `packs/base` parses, as do `3 s`, `min(a, b)` and `-2^2` (as -4); `nav.altitude_msl == 70 km` and 49 other listed strings fail |
| PRC-03 | Stand | `base.static-fire` shuts down at the first grid time after a seeded overpressure. With each sensor failed in turn, it aborts or alerts the player within 3 s |
| PRC-04 | Stand | A run cut by budget stops at the same instruction on x86-64, ARM64, debug and release. 32 runs spending full budgets on the costliest instruction mix take under 200 µs per step on the machine of section 8 |
| PRC-05 | Seat | Aborted at every statement, with the engine missing, and with every `nav` channel invalid, the ascent always separates the capsule, and later throttle commands change nothing |
| PRC-06 | Seat | A gate waits for a player's `Commit`, is no-go at expiry, and commits itself in a flight job |
| PRC-07 | Handover | Editing a comment keeps the certification; changing a number, or a started Procedure, clears it. After a compiler change a certified Procedure launches its stored module |
| PRC-08 | Handover | Drafts from 20 recorded ascents parse, have at most 40 statements and, flown again, stay inside the flights' bands |
| PRC-09 | Orbit | Over 40 years in Coast, the Long Shot orders issue the same commands at the same ticks with `advance` calls of 1 hour and of 30 days. Campaign keeps their order, with times inside foundations section 4.3 |
| PRC-10 | Orbit | Through a 200-day silence and a 10 W step loss of power, the orders hold `earth_point` until the link returns, with plasma off and the transmitter low |
| PRC-11 | Orbit | A findable wait records its crossing within 1 µs. A stepped input, a condition true at arming, and noise of 1 sigma around a `whenever` threshold each fire once |
| PRC-12 | Orbit | A ground run at 20 light-minutes reads telemetry 20 minutes old, and its command lands 20 minutes after sending |
| PRC-13 | Orbit | The Moon flyby's corrections are the same bits on x86-64 and ARM64. An aim that can't be met, or needs more than its allowance, lights no engine. Dragging a burn in the planner changes only `given` values |
| PRC-14 | Public build | Two packs patching one field fail to load. Every statement kind can be made and edited by keyboard alone and by gamepad alone |

## Open questions

| Question | Who decides |
|---|---|
| Can `sim-control` supply estimates as segments, and attitude slews in closed form, in Coast and Campaign? If not, standing orders cap warp | Simulation lead |
| Do `for site` and `for route` arrive in release III? | Game design |
| Does the game ship on the Mac App Store? Rule 2.4.5(iv) bars downloading "additional code, or resources to add functionality" ([guidelines](https://developer.apple.com/app-store/review/guidelines/)), which may cover packs. Are code mods wanted? | Puyang |

## Sources

- [Simulation foundations](../simulation/00-foundations.md), sections 4, 5 and 7; [game design](../design/game-design-document.md), sections 5, 7 and 12
