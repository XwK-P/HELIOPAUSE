# Procedures and mods

A Procedure is anything done over time: a checklist, an ascent program, a probe's orders for the next forty years. The player's hand, a Procedure, a test and our automated test pilots operate a vehicle through the same commands, so a flight flown by hand can be turned into a Procedure, certified and handed over. We build one small language of our own, with physical units checked while typing, shown either as sentences or as text code. It runs on a small machine of ours that charges for every instruction, can be saved at any instant, and sleeps through decades of time warp because its waits are conditions the simulation can solve for. Mods in the first release can't contain programs: they are text files, pictures and sounds. Mods with their own code may come later; the best-known tool for running strangers' code safely had seven critical security flaws in 2026.

Status: draft for review, 2026-12-25

## 1. What is built when

| Milestone | Built |
|---|---|
| The Stand | All three grammars, parser, checker, formatter, code view; the machine with every statement marked Stand in section 4; `helio` flies by Procedure |
| The Seat | Statements marked Seat, gates, hand takeover, read-only sentences, stepping |
| The Handover | Sentence editing, flight to draft, certification, `start`, runs in saves and flight jobs |
| Orbit and return | Waits and limits as scheduler events in Coast and Campaign, the ground host with light-time, standing orders, `ReplaceRun`, a two-stage ascent in the test set |
| First public build | Frozen instructions and costs, import of shared text, content packs with labels, full keyboard, gamepad and screen-reader use |
| Later releases | `for site` and `for route` (release III, our proposal), certified tables (III), code mods if approved |

**Scope.** Procedures operate vehicles, and later Sites. Building, scheduling, crew assignment, adopting content and session commands such as `Hold` go through `helio` as plain command files. Pad flows and routes wait for `for site` and `for route`; until then a watch bill is a list of settings.

## 2. Decision

**Our own language and machine, in `helio-procedure`.** Units are in the type system, a closed set of statements lets sentences round-trip exactly, a wait is data the scheduler can read, and a running Procedure is a few hundred bytes in the World.

Rejected:

- **Luau (typed Lua) inside WebAssembly, which our research recommended.** In our tests it saved mid-execution and gave the same bits on x86 and an emulated ARM processor, but a saved image was 704 KiB (63 KB compressed) per computer and valid only for one build of the interpreter, which breaks century-long orders.
- **Blocks only.** Players of Juno: New Origins call complicated conditions "the bottleneck" and ask for text ([thread](https://steamcommunity.com/app/870200/discussions/0/3096727531027778323)).

The cost: we build the editor and debugger ourselves, as kOS volunteers had to ([language server](https://registry.npmjs.org/kos-language-server)).

## 3. A Procedure in the code

```rust
// helio-command supplies ChannelId, Value and Command
pub struct Estimate { value: Value, sigma: f64, age_s: f64, valid: bool }
pub struct Cause    { run: u64, statement: u32, wake: Option<u32> }
pub trait Host      { fn read(&self, c: ChannelId) -> Estimate;
                      fn emit(&mut self, c: Command, why: Cause); }
pub struct Module   { machine: u16, consts: Vec<Value>, channels: Vec<ChannelRef>,
                      wakes: Vec<WakeExpr>, tasks: Vec<TaskCode>,
                      children: Vec<[u8; 32]>, logic: [u8; 32], hash: [u8; 32] }
pub struct SourceMap { text: [u8; 32], spans: Vec<Span>, names: Vec<String> }
pub struct Run      { module: [u8; 32], source: [u8; 32], host: HostId,
                      params: Vec<Value>, tasks: Vec<TaskState>,
                      claims: Vec<ChannelId>, latched: Vec<ChannelId> }
```

`helio-procedure` depends on `helio-math`, `helio-units`, `helio-time` and `helio-command` only ([01](01-architecture.md), section 3). `helio-world` stores `Run` rows and `helio-sched` implements `Host`, so a Procedure cannot name truth tables or `helio-seen`. A command the World refuses comes back as an event. `SourceMap` holds what the machine does not need: statement positions, step names, message texts and display units.

## 4. The language

Values in the examples are illustrative.

```
procedure "Static fire, 3 s" id base.static-fire language 1
for family base.stand-finch
runs on ground
given duration: time = 3 s
limit engine[1].chamber_pc < 6.5 MPa else abort "chamber overpressure"
on abort:
  do engine[1].shutdown
  set stand.deluge to on

step "Chill":
  set stand.deluge to on
  wait until engine[1].inlet_temp < 95 K, at most 120 s else abort "no chill"
step "Fire":
  do engine[1].start
  wait until engine[1].chamber_pc > 4 MPa, at most 1.5 s else abort "no ignition"
  wait duration
  do engine[1].shutdown
step "Safe":
  wait until engine[1].chamber_pc < 0.2 MPa, at most 10 s else continue
  set stand.deluge to off
```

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
  wait until nav.ground_speed > 60 m/s, at most 30 s else abort "slow off the pad"
  hold guidance.pitch at table(nav.ground_speed, 60 m/s: 88 deg, 400 m/s: 62 deg, 1500 m/s: 40 deg)
      until nav.inertial_speed - 2 * nav.inertial_speed.sigma > cutoff
      or engine[1].chamber_pc < 0.5 MPa, at most 150 s else abort "no cutoff"
step "Cutoff":
  do engine[1].shutdown
  do tower.jettison
  wait 10 s
  do capsule.separate
  start base.mr3-entry
```

```
procedure "Long Shot standing orders" id base.longshot-orders language 1
for family base.longshot
runs on board

whenever power.margin < 5 W:               # the generator fades
  set plasma.power to off
  wait 1 h
  if power.margin < 5 W: set transmitter.rate to low
whenever link.silent_for > 90 d:
  set attitude.mode to earth_point
  wait until link.silent_for < 1 d, forever
when nav.sun_distance > 85 AU:
  set plasma.cadence to 1 min
  call flight "Long Shot is past 85 AU"
repeat every 7 d:
  set attitude.mode to earth_point
  do recorder.playback
  wait 8 h
  set attitude.mode to spin_cruise
```

| Statement | Ends | Rules | Due |
|---|---|---|---|
| `set C to E`, `do C` | At once | One order. A `set` to the current value sends nothing | Stand |
| `wait T`; `wait until B, bound` | When the time has passed; when `B` is true, at once if it already is, or the bound expires | Every `wait until` and `hold` needs `at most` or `forever`, or the checker reports an error | Stand |
| `given`, `let`, `define`, `if`, `step`, `note` | At once | Parameters, values that never change, pure functions, choice, a named group, a line in the Record | Stand |
| `stop`, `abort`, `call flight` | At once | `stop` ends the run without the handler. `call flight` stops warp and calls the player | Stand |
| `limit B else abort` | With the run | Trips when `B` is false | Stand |
| `hold C at E until B, bound` | As `wait until` | Recomputes `E` every 20 ms (our choice) and leaves the last value set | Seat |
| `gate` | On commit or no-go | Section 7 | Seat |
| `var x = E`, `set x to E` | At once | A number that can change, for integrating controllers | Seat |
| `together:` with `and:` | When every branch has ended | Branches are tasks, run in written order | Seat |
| `repeat N times:`, `repeat every T:` | After `N` turns; never | A turn that overruns `T` skips the missed start and logs it | Seat |
| `when B:`, `whenever B:` | With the enclosing block; before the first step, with the run | Fires when `B` turns true, or is true when armed. `when` fires once. `whenever` never overlaps itself and fires again only after `B` has cleared by the larger of 1% and 3 sigma | Seat |
| `start id` | Ends this run | Legal only as the last statement of a run or handler. The new run inherits the claims in the same step | Handover |

A run ends after its last statement. There is no recursion, growing list or text handling, so the compiler knows each Procedure's largest memory use.

## 5. Grammar

**All three grammars live in `helio-units`,** so `helio-content` and `helio-procedure` share one parser without depending on each other.

```
file     = header { decl } { stmt }
header   = "procedure" string "id" id "language" integer NL
           "for" ("family" | "site" | "route") id NL "runs on" ("board" | "ground") NL
decl     = "given" name ":" type "=" expr NL | "limit" expr "else" "abort" string NL
         | "define" name "(" [name ":" type {"," name ":" type}] ")" "=" expr NL
         | "on abort:" block
stmt     = "step" string ":" block | ("set" | "var") target ("to" | "=") expr NL
         | "do" address NL | "let" name "=" expr NL | "wait" expr NL
         | "wait until" expr "," bound NL
         | "hold" address "at" expr "until" expr "," bound NL
         | "gate" ["auto"] string "needs" expr "within" expr "else:" block
         | "if" expr ":" block ["else:" block] | ("when" | "whenever") expr ":" block
         | "together:" block {"and:" block}
         | "repeat" (integer "times" | "every" expr) ":" block
         | ("start" id | ("stop" | "abort" | "call flight" | "note") string) NL
bound    = "forever" | "at most" expr "else" ("abort" string | "continue")
block    = simple-stmt | NL INDENT stmt {stmt} DEDENT
target   = address | name

expr     = and { "or" and }
and      = not { "and" not }
not      = ["not"] compare
compare  = sum [ ("<" | "<=" | ">" | ">=" | "is" | "is not") sum ]
sum      = term { ("+" | "-") term }
term     = unary { ("*" | "/") unary }
unary    = ["-"] power                    (* -2^2 is -4 *)
power    = atom ["^" integer]
atom     = quantity | number | address | "?" | "(" expr ")"
         | name "(" [expr {"," expr}] ")" | "table" "(" expr "," pair {"," pair} ")"
pair     = expr ":" expr
address  = segment { "." segment }
segment  = name [ "[" (integer | "*") "]" ]

quantity = number [" "] unit
number   = digits ["." digits] [("e" | "E") ["+" | "-"] digits]
unit     = part { ("*" | "/") part }      (* no spaces; W/m^2/K reads left to right *)
part     = symbol ["^" ["-"] digit]
symbol   = whole | [prefix] base          (* whole first, then the longest match *)
prefix   = "n"|"u"|"µ"|"m"|"c"|"k"|"M"|"G"
base     = "m"|"g"|"s"|"A"|"K"|"mol"|"rad"|"N"|"Pa"|"J"|"W"|"Hz"|"V"|"ohm"|"Gy"|"Sv"|"L"
whole    = "kg"|"min"|"h"|"d"|"yr"|"deg"|"t"|"AU"|"bar"|"g0"|"%"|"degC"
```

Lexical rules:

- A file is UTF-8 lines. A block is indented two spaces; a line indented four more continues its statement; tabs are errors. `#` starts a comment. A string sits in double quotes on one line.
- `digits` is one or more of 0 to 9, and `integer` is `digits`. A `name` is a lower-case letter followed by lower-case letters, digits or `_`. An `id` is names and digits joined by `.` or `-`.
- Every quoted word in the statement grammar is reserved, except `on`, which is a keyword only in `on abort:` and `runs on`. Unit symbols are not reserved: a unit is read only directly after a number, so `min(a, b)` is a call. Binary operators have spaces around them.
- `set` takes `to` and `var` takes `=`. `is` compares states, counts and truth values; quantities have no equality test.
- `?` is a gap left in the sentence view. It parses and saves, but the Procedure will not run.
- `yr` is 365.25 days, `g0` is 9.80665 m/s², and `degC` is allowed only alone.

Content files ([06](06-content-and-assets.md)) use `sum` and below with `sqrt`, `min` and `max`. Procedures add `abs`, `clamp`, the trigonometric functions, `exp`, `ln`, `floor`, `round`, `norm`, `dot`, `cross`, `near`, `all` and `any`, all from `helio-math`.

| Type | Notes |
|---|---|
| Quantity | `f64` in SI. Its dimension (exponents of m, kg, s, A, K, mol, angle) exists only at compile time |
| `number`, `count`, `bool`, state | `f64`, `i64`, truth value, a channel's named value such as `on` |
| Vector | Three `f64` in a frame known at compile time |
| Estimate | What a measured channel yields: value, `.sigma`, `.age`, `.valid` |

Adding a length to a speed is an error, as is a bare number where a quantity is expected. Angle is tracked so that `12` cannot stand for `12 deg`; multiplying by a length drops it, so spin rate times radius is a speed. Seconds are `f64` in expressions and are rounded to the nearest tick, ties to even, only where a wait or an instant uses them. A non-finite result is a fault; kOS documents that a stray not-a-number can freeze the game ([kOS](https://ksp-kos.github.io/KOS/structures/misc/config.html)).

## 6. Channels

A channel is one measured or commandable quantity of a vehicle or Site, with one address form everywhere: `engine[3].chamber_pc`. Indices are console unit numbers, from 1; `[*]` means every such part still attached. Other roots: `nav`, `link`, `clock`, `site`, `target`. Navigation channels name their reference: `nav.ground_speed`, `nav.air_speed`, `nav.inertial_speed`, `nav.altitude_msl`. A family's file lists, for each channel and verb, the regimes it works in, and the editor shows them.

**A Procedure reads only estimates,** the values the instruments show, and only for channels the vehicle senses or computes. A comparison on an invalid value (a failed sensor) is false. When the input of a wait, hold or limit has been invalid for 2 s (our choice), the run aborts if it has a handler and otherwise calls the player.

## 7. Running, warp and control

**When runs execute.** At each grid time, after commands are delivered, due runs execute in order of run id on the estimates of that time, and their orders take hold at that same grid time. Timed waits on a vehicle in Live or Fast count 10 ms steps.

**Each wait and limit compiles to a `WakeExpr` that the scheduler owns.** A wake records the exact tick of its crossing; the run then executes at the next grid time.

| Kind | Example | How it wakes |
|---|---|---|
| Timed | `wait 8 h` | At its tick |
| Findable | `nav.sun_distance > 85 AU` | The event search in [02](02-simulation-runtime.md), section 6. The condition is also evaluated when armed and on both sides of every segment boundary, so a jump is not missed |
| Sampled | `engine[1].wall_temp > 900 K`, anything using `.sigma` | Evaluated at the channel's update period in simulation time (foundations, section 5); up to one period late at every warp |

A condition is findable when every channel in it offers its estimate as a segment in the object's regime, combined with `+ - * /` and constants.

- **Regimes.** A wait holds its vehicle in the coarsest regime that offers all its channels, and the editor says so: "This wait limits warp to 10x while it runs." A limit never holds a vehicle. One whose channel is missing in the current regime is shown as suspended and is armed again on return.
- **Attitude modes.** `set attitude.mode` on a coasting craft is a slew of computed duration and propellant, legal in Coast and Campaign. Without that, the Long Shot's weekly playback would force Live twice a week.
- **Lead time.** A wake is an event whose lead time is 60 s if the statements after it issue a command that needs Live, otherwise zero. It stops warp only through `call flight`, a gate that needs the player, or an abort.

**Claims.** A run claims every channel it writes. A second run that needs one is refused, unless the player starts it with `take`; the first run's writes to that channel are then dropped and logged until the second ends. `ReplaceRun` stops one run and starts another at one grid time, as one upload. Editing never touches a running copy; "Send new orders" issues `ReplaceRun`.

**Ownership is held, not decided step by step.** A write latches its channel at the writer's rank, and writes of lower rank are dropped and logged.

| Rank, highest first | Latched until |
|---|---|
| Hand with the guard lifted | The guard is closed |
| Abort handler | The run, and any run it starts, has ended |
| Hand (`TakeChannel`) | `ReturnChannel` |
| Watch body | The body ends |
| Steps and holds | No latch |

**Aborts.** An abort cancels every other task of the run, disarms its limits and runs the handler once; a later trip is only logged. In the handler a command to an absent part is logged and skipped, a statement that faults is skipped and the next one runs, and every `if` needs an `else`. A fault outside the handler is an abort. The faults are a non-finite value, a missing channel, more than 16 orders from one run in one step (our choice) and a bad module.

**Gates.** A `gate` is a Commit Gate. `needs` is checked until it is true or `within` expires. With a player in the seat or at the Console, the gate then waits for their `Commit`, and expiry without one is no-go. Lifting the guard commits despite a failed need and is logged. A `gate auto`, and any gate in a delegated flight, commits itself when `needs` holds. No-go runs the `else` block. A commit by the player marks the rewind point ([04](04-saves-and-replay.md)).

**Hand takeover.** Moving a control sends `TakeChannel`. The run continues. Limits and aborts still act unless the player lifts a guard to send `InhibitLimit`.

**Ground or on board.** `runs on board` executes in the vehicle and survives loss of link. `runs on ground` executes at a Site: reads are telemetry one light-time old, absent without a link, and each command, including an upload, arrives one light-time later. Until Orbit and return both behave as on board. The checker warns when a ground run has a limit and the round trip exceeds 1 s.

## 8. Compiler and machine

The typed tree, checked against the vehicle family, compiles to a `Module` for a register machine.

- **Determinism.** Arithmetic follows the core's rules, tasks run in a fixed order, and the language has no maps, clocks or random numbers.
- **Metering.** Each instruction has a fixed, published cost in units of about 2.2 ns on a container core. A run gets 2,000 units per 10 ms step, 500 of them reserved for limits and the handler, and cannot bank them (our choices; kOS allows 50 to 2,000 instructions per update, same link). Out of budget, a task resumes next step.
- **Logging.** A run's orders are events, since a replay issues them again ([04](04-saves-and-replay.md)). A `hold` logs its start and end; its values are in the recorded trace.
- **Saving.** A run changes only at grid times and stops between instructions, so every snapshot is consistent.
- **The promise.** From the first public build an instruction's number, meaning and cost never change, including the exact math function it calls. New behavior gets a new instruction.

| Instruction group | Operands | Cost |
|---|---|---|
| Move, constant, `+ - * /`, compare, branch | Registers | 1 |
| `sqrt`, `abs`, `min`, `max`, `clamp`, `floor`, `round` | Registers | 2 |
| Read a channel field; emit an order | Channel index | 4 |
| `sin`, `cos`, `tan`, their inverses, `exp`, `ln` | Registers | 15 |
| `table`; `all`, `any` and orders over `[*]` | Count | 2 per point or part |
| `norm`, `dot`, `cross` | Vector registers | 6 |
| Arm or cancel a wake, start or end a task | Index | 10 |

Only the first row's cost is measured (section 14). The cost of 15 follows the 30 to 32 ns our research measured for one `sin`; the rest are estimates to measure at The Stand.

## 9. Two views, one tree

**The text is the stored form, and both views edit one lossless syntax tree.** Comments and blank lines stay in the tree.

- **Layout is fixed.** One formatter sets indentation, spacing, wrapping and number spelling, and it runs on every commit, so `print(parse(t)) == t` and `parse(print(tree)) == tree`.
- **Sentences** come from the text pack: a template per statement, a display name per channel and a phrase per operator and function. Templates are translated; keywords are not.
- **Sentence editing is structural.** The player picks a statement and fills each slot from a list of this vehicle's channels of the right dimension. A slot can also hold arithmetic, built as nested slots. An empty slot is `?`.
- While the code has a syntax error, the sentence view shows the last good version, grayed.

| Code | Sentence |
|---|---|
| `wait until engine[1].chamber_pc > 4 MPa, at most 1.5 s else abort "no ignition"` | Wait until engine 1 chamber pressure is above 4 MPa. If that takes more than 1.5 s, abort: "no ignition". |
| `nav.inertial_speed - 2 * nav.inertial_speed.sigma > cutoff` | inertial speed, less twice its uncertainty, is above cutoff |
| `all(pad.ready, capsule.ready)` | every one of: pad ready, capsule ready |
| `hold guidance.pitch at table(nav.ground_speed, ...)` | "Hold pitch by ground speed:" above a two-column grid |
| `if` inside `whenever` | An indented sentence under its parent |

Each statement is one accessible item whose name is its sentence plus its state ("waiting", "error: needs a unit"). State is never shown by color alone. Arrows or the D-pad move between statements and slots, one key or button edits, and typing or a stepper filters the list. Nothing needs dragging. Step changes and faults are announced. **Depends on the engine choice.** Bevy exposes the tree through AccessKit (to be confirmed on 0.20); Unreal, through Slate accessibility.

Whether newcomers understand the view is judged with people at The Handover: we ask that four of five non-programmers explain the ascent, change one threshold and predict the effect.

Rejected: parsing sentences as a second syntax; keeping arbitrary layout, which gives one tree two texts.

## 10. From a flown flight to a draft

**A recorded flight becomes a draft Procedure by fixed rules, and the player then edits it.**

1. Each gate the player passed starts a step. Limits the player set become `limit` lines. The handler is copied from the family's reference Procedure.
2. Each switch or button command becomes `do` or `set`.
3. Each continuous control becomes `hold ... at table(...)` of at most 8 points, fitted within 2% of the control's range (our choice).
4. A command within 2 s of the previous one is triggered by `wait` and the time. Any other is triggered by the first channel in the family's list for that phase that rose or fell steadily, such as ground speed in ascent. The editor offers the alternatives.

The draft, exactly as generated, is flown as a flight job from the original launch record. If it stays inside that flight's predicted bands, the flight is its first evidence. Any later edit follows section 11.

## 11. Identity, certification and sharing

A Procedure is named by its `id`. Its **logic hash** covers the checked tree without comments, notes, step names and message texts, plus the language version and the logic hashes of Procedures it starts. Compiled children are stored with the parent. A certification records the logic hash, the module that flew, the vehicle family and block, an Envelope (the ranges of `given` parameters, payload, wind and temperature covered) and the evidence flights. Evidence is a recorded flight that succeeded with reality inside the predicted bands (simulation document 15). A flight in which the hand took a channel is evidence for the draft made from it, not for the Procedure that was running.

| Change | Effect |
|---|---|
| Comment, note, step name, message text; parameter inside the Envelope | None |
| Game update | None. A certified Procedure keeps launching its stored module; its table is rebuilt (04). Only an edited Procedure meets the new compiler |
| Any other edit, including to a Procedure it starts | New logic hash, uncertified |
| New block of the Article, or its family changed by adopted content | Void for that block |

A Procedure is shared as its text, alone or in a `*.share.toml` (04). Import checks it against the player's vehicle and lists every channel it commands. Evidence never travels.

**Errors and stepping.** One checker runs on every edit, in `helio procedure check` and on import (target: 5 ms for 500 statements):

```
Line 14, "wait until nav.altitude_msl > 70": a length is compared with a plain number.
Did you mean 70 km?
```

In the Simulator the player can stop at a statement, step, and read every value with its unit; stepping back restores a kept copy of the World. Every order carries its cause, so the Why trace can say: "Engine 1 shut down at T+2.31 s because the limit 'chamber pressure below 6.5 MPa' tripped at 6.52 ± 0.03 MPa."

## 12. Content packs

Mods in the first release are packs of text and fixed assets, loaded like `packs/base` (06).

| A pack may add | A pack may not change |
|---|---|
| Families, blocks, vehicles, Sites, materials, scenarios, Procedures, console overlays, translations, textures, sounds | Physics, constants, step sizes, real bodies, the wall between truth and estimates, random draws, the save format, the Procedure machine |

- **No load order.** Every id starts with its pack's id. Changing another pack's definition takes a `patch` entry naming the target, the field, the hash of the old value and the new value. Two patches to one field are a conflict; the player disables one. Rejected: last loaded wins.
- **Versions.** `pack.toml` has a semantic version and dependency ranges. Each file names its schema version and each Procedure its language version; old ones parse forever.
- **Labels.** "Unverified": no acceptance pass for this pack hash. "Modified": patches another pack, whose definition loses its pass. A family without a status label is "speculative". Labels follow content into shared recordings.

## 13. Code mods in WebAssembly, later

**Not in the first release.** A later code mod would be a WebAssembly module offering pure functions to the expression grammar, such as a guidance solver: numbers in, numbers out, no imports. It could not issue commands, read channels or touch physics.

- **Runner.** A sandbox runs untrusted code so that it cannot reach the rest of the computer. Wasmtime, the earlier plan, had seven critical advisories in 2026, six of them in its two compilers, and its fuel count is not a hard time bound ([advisories](https://rustsec.org/packages/wasmtime.html)). Mods would therefore run in the `wasmi` interpreter, an independent implementation with fuel metering ([crate](https://crates.io/crates/wasmi)) whose audits covered older versions.
- **Store rules.** Apple's Mac App Store rule 2.4.5(iv) bars apps that download "additional code, or resources to add functionality" ([guidelines](https://developer.apple.com/app-store/review/guidelines/)). That may cover downloading content packs inside the game as well as code. On that store, packs would have to be opened by the player from a file, or we skip the store.

## 14. Performance budget

Measured here on one container core (shared 2.8 GHz Xeon, ±50%): 1,000 turns of a small descent integration, 23 instructions a turn on our machine.

| Runner | µs per 1,000 turns |
|---|---|
| Native Rust | 27 |
| Prototype of our register machine, metered every instruction | 51 (2.2 ns per instruction) |
| WebAssembly from Rust in `wasmi`, with fuel | 29; 171 on a vector test |
| Luau's interpreter | 72 |

The prototype resumed a stopped run with identical bits and cut a run off at the same instruction each time. It timed arithmetic and branches only; real workloads are unmeasured.

| Budget (targets) | Value |
|---|---|
| One run in one step, at most | 2,000 units, about 4.5 µs |
| Four Live vehicles with 8 runs each (our limit), all at full budget | 144 µs per step: 1.4% of a core at 1x, 14% at 10x |
| A waiting run | About 300 bytes, no time between wakes; 10,000 are about 3 MB |

Waiting runs are limited by event search, whose cost per findable condition is unmeasured.

## Acceptance checks

| Id | First due | Check |
|---|---|---|
| PRC-01 | Stand | For 100,000 trees generated from the grammar in section 5, `parse(print(tree)) == tree`; formatted text survives byte for byte, comments included |
| PRC-02 | Stand | Every code block in this document and every expression in `packs/base` parses. The 50 strings in `grammar-accept.txt` parse and the 50 in `grammar-reject.txt` fail, among them `3 s`, `min(a, b)`, `-2^2` as -4, and `nav.altitude_msl == 70 km` rejected |
| PRC-03 | Stand | The static fire shuts down at the first grid time after a seeded overpressure, and the event log names the limit |
| PRC-04 | Stand | The dependency list of `helio-procedure` is exactly `helio-units`, `helio-math`, `helio-time` |
| PRC-05 | Stand | A run cut by budget stops at the same instruction on x86-64, ARM64, debug and release |
| PRC-06 | Stand | With each sensor of the static fire failed in turn, the run aborts or calls the player within 3 s and never waits without end |
| PRC-07 | Seat | The ascent is aborted at every statement, again with the engine missing and again with every `nav` channel invalid. The capsule separates each time, and a throttle command in each of the next 500 steps changes nothing |
| PRC-08 | Seat | A gate with a player waits for `Commit` and goes no-go at expiry; the same gate in a flight job commits itself |
| PRC-09 | Handover | Saved and loaded at every step of the ascent, a run issues the same orders as one never saved |
| PRC-10 | Handover | Editing a comment or message keeps the logic hash and the certification; changing a number, or a started Procedure, clears it. After a compiler change a certified Procedure launches its stored module |
| PRC-11 | Handover | Drafts from 20 recorded ascents parse, have at most 40 statements and, flown from the same records, stay inside the flights' bands |
| PRC-12 | Orbit | Run headless, the Long Shot orders issue identical orders at identical ticks over 40 years in Coast with `advance` calls of 1 hour and of 30 days. In Campaign they issue the same orders in the same order, at times within foundations section 4.3 |
| PRC-13 | Orbit | Through a 200-day silence and a 10 W step loss of power, the orders end with `attitude.mode` at `earth_point` until the link returns, plasma off and the transmitter low |
| PRC-14 | Orbit | A findable wait records its crossing within 1 µs and acts at the next grid time; a sampled wait within one period. A stepped input and a condition true at arming fire once; an input with noise of 1 sigma around its threshold fires `whenever` once |
| PRC-15 | Orbit | A ground run at 20 light-minutes reads telemetry 20 minutes old; its command lands 20 minutes after sending |
| PRC-16 | Public build | Every kept module issues its recorded orders on the new build |
| PRC-17 | Public build | Two packs patching one field fail to load; pack order never changes the content hash |
| PRC-18 | Public build | Every statement kind can be created and edited by keyboard-only and gamepad-only scripts and has an accessible name |
| PRC-19 | Public build | 32 runs on four Live vehicles, each spending its full budget on the instruction mix that takes longest per unit, cost under 2% of a container core at 1x, and no step exceeds 250 µs |

## Open questions

| Question | Who decides |
|---|---|
| Can `sim-control` supply estimates as segments, and attitude-mode slews in closed form, in Coast and Campaign? If not, standing orders fall back to sampling and cap warp. | Simulation lead |
| Do pad flows and routes arrive as `for site` and `for route` in release III, and is a watch bill ever a Procedure? | Game design |
| Does the game ship on the Mac App Store, given rule 2.4.5(iv)? | Puyang |
| Are code mods wanted, and in which release? | Puyang |

## Sources

- [Simulation foundations](../simulation/00-foundations.md), sections 4, 5 and 7; [game canon](../design/canon-brief.md)
- Our measurements: section 14
