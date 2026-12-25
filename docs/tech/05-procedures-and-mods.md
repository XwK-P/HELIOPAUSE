# Procedures and mods

A Procedure is anything done over time: a checklist, an ascent program, a pad flow, a probe's orders for the next forty years. The player's hand, a Procedure, a test and our own automated test pilots all change the world through the same commands, so anything flown by hand can be written down, checked, certified and handed over. We build one small language of our own, with physical units checked while typing, shown either as sentences or as text code. It runs on a small machine of ours that counts every instruction, can be saved at any instant, and sleeps through decades of time warp because its waits are conditions the simulation can solve for. Mods in the first release are text files only. Code mods in WebAssembly come later, if at all, because 2026 saw four critical escapes from the leading sandbox.

Status: draft for review, 2026-12-25

## 1. What is built when

| Milestone | Built |
|---|---|
| The Stand | Unit and expression grammars (also used by content files), parser, checker, formatter, code view, machine with `set`, `do`, `wait`, `limit`, `abort`; `helio` flies by Procedure; causes in the event log |
| The Seat | Gates, `hold`, `together`, watches, hand takeover and return, sentence view (read only), stepping in the Simulator |
| The Handover | Sentence editing, a flown flight turned into a draft, certification, runs inside saves and flight jobs |
| Orbit and return | Waits as scheduler events, sampled waits, ground and on-board hosts, light-time, standing orders |
| First public build | Instruction set frozen, kept test corpus, import of shared text, content packs with labels, full keyboard, gamepad and screen-reader use |
| Later releases | Certified tables (III), code mods if approved |

## 2. Decision

**Our own language and machine, in `helio-procedure`.** Reasons: units are part of the type system; a closed set of statements lets the sentence view round-trip exactly; a wait is data the scheduler can read; a running Procedure is a few hundred bytes of plain data in the World.

| Rejected | Why |
|---|---|
| Luau (typed Lua) inside WebAssembly, which our research recommended | It saved mid-execution and matched across processors in our tests, but a saved image was 704 KiB (63 KB compressed) per computer and is valid only for one build of the interpreter, which breaks century-long orders. Sentences could mirror only a subset. |
| Python (Monty) | 6 to 18 times slower than Luau in our tests; limits are by time, so cut-offs do not repeat. |
| Blocks only | Players of Juno: New Origins report that complicated conditions are the bottleneck and ask for text ([thread](https://steamcommunity.com/app/870200/discussions/0/3096727531027778323)). |

The cost is that we build the editor, debugger and documentation ourselves, as kOS volunteers had to ([language server](https://registry.npmjs.org/kos-language-server)).

## 3. A Procedure in the code

```rust
pub struct Source   { text: String }                 // canonical text; what is shared and hashed
pub struct Module   { machine: u16, consts: Vec<Value>, channels: Vec<ChannelRef>,
                      wakes: Vec<WakeExpr>, tasks: Vec<TaskCode>, hash: [u8; 32],
                      debug: DebugMap }               // debug is outside the hash
pub struct Run      { module: [u8; 32], host: HostId, params: Vec<Value>,
                      tasks: Vec<TaskState>, claims: Vec<ChannelId>, bank: u32 }
pub struct TaskState{ pc: u32, regs: Vec<Value>, waiting: Option<WakeId>, rank: Rank }
pub enum  Value     { Num(f64), Int(i64), Bool(bool), State(u16), Vec3([f64; 3]) }
pub trait Host      { fn read(&self, c: ChannelId) -> Estimate;
                      fn emit(&mut self, c: Command, cause: Cause); }
```

A `Run` is a row in the World, so it is copied, hashed, saved and rewound with everything else. `Host` is the only door: `helio-procedure` does not depend on the truth tables or on `Seen` types ([01](01-architecture.md)), and a build check enforces that. Commands issued by a run are logged as events, because a replay issues them again ([04](04-saves-and-replay.md)).

## 4. The language

Three complete examples follow. `#` starts a comment.

```
procedure "Static fire, 3 s" language 1
for family base.stand-finch
runs on ground
given duration: time = 3 s

limit engine[1].chamber_pc below 6.5 MPa else abort "chamber overpressure"
limit engine[1].wall_temp below 900 K else abort "wall too hot"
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
  wait until engine[1].chamber_pc < 0.2 MPa
  set stand.deluge to off
```

```
procedure "Ascent to 190 km" language 1
for family base.mr3
runs on board
given target: length = 190 km

limit nav.q below 45 kPa else abort "dynamic pressure"
limit capsule.cabin_pressure above 55 kPa else abort "cabin leak"
on abort:
  do s1.engine[*].shutdown
  if nav.altitude < 90 km: do tower.fire
  else: do capsule.separate
  start "Entry and recovery"

step "Liftoff":
  do s1.engine[*].start
  gate "Launch commit" needs all(s1.engine[*].chamber_pc > 4.5 MPa) within 3 s else:
    do s1.engine[*].shutdown
    stop "pad shutdown"
  do pad.clamps.release
step "Pitch program":
  wait until nav.speed > 60 m/s
  hold guidance.pitch at table(nav.speed, 60 m/s: 88 deg, 400 m/s: 62 deg, 1500 m/s: 30 deg)
    until s1.propellant_fraction < 2 %
step "Staging":
  do s1.engine[*].shutdown
  wait 0.8 s
  do interstage.separate
  wait 1.5 s
  do s2.engine.start
  wait until s2.engine.chamber_pc > 3 MPa, at most 2 s else abort "no second-stage ignition"
  do tower.jettison
step "Insertion":
  hold guidance.pitch at 12 deg until nav.apoapsis - 2 * nav.apoapsis.sigma > target
  do s2.engine.shutdown
```

```
procedure "Long Shot standing orders" language 1
for family base.longshot
runs on board

whenever power.margin < 5 W:               # the generator fades over decades
  if plasma.power is on: set plasma.power to off
  else if camera.heater is on: set camera.heater to off
  else: set transmitter.rate to low
whenever link.silent_for > 90 d:           # nobody has called: make it easy to be found
  set attitude.mode to earth_point
  set transmitter.antenna to low_gain
when nav.sun_distance > 85 AU:
  set plasma.cadence to 1 min
  call flight "Long Shot is past 85 AU"
repeat every 7 d:
  set attitude.mode to earth_point
  wait until link.up, at most 12 h else continue
  do recorder.playback
  wait 8 h
  set attitude.mode to spin_cruise
```

| Statement | Meaning |
|---|---|
| `set C to E`, `do C` | Issue one command: a value to hold, or a momentary action |
| `wait D`, `wait until B [, at most D else A]` | Sleep for a time or until a condition, with an optional deadline |
| `hold C at E until B [every D]` | Recompute a setting each control period (default 20 ms, our choice) |
| `when B:`, `whenever B:` | A watch: runs its block once, or each time `B` becomes true again |
| `limit E below/above E else A` | A redline checked every step from the run's start to its end |
| `gate "name" needs B [within D] else A` | A Commit Gate: logs go or no-go and marks the rewind point |
| `together:` with `branch:` blocks, `repeat`, `if`, `step`, `let`, `given`, `define` | Parallel branches, loops, choice, grouping, values, parameters, pure functions |
| `abort`, `on abort:`, `start`, `stop`, `call flight`, `ask crew`, `note` | Abort and its handler, chain or end a run, raise an Attention Point, ask a person, write to the Record |

There is no recursion, no growing list and no text handling. The compiler therefore knows the largest memory and stack every Procedure can use. Loops are `repeat N times`, `repeat every D` and `repeat while B`.

## 5. Two views, one tree

**The text is the stored form, and both views edit one lossless syntax tree.** The tree keeps every comment and blank line as attachments to the statement that follows, or to the line's end.

- **Layout is not the player's.** One formatter fixes indentation (two spaces), spacing and number spelling, and collapses runs of blank lines to one. It runs on every commit. Reason: exact round trip needs one spelling per tree.
- **Round trip.** `print(parse(t)) == t` for any formatted `t`, and `parse(print(tree)) == tree` for any tree. Unformatted text is accepted and formatted.
- **Sentences** come from one template per statement kind in the text pack: "Wait until engine 1 chamber pressure is above 4 MPa, for at most 1.5 s; otherwise abort (no ignition)." Comments appear as notes beside the sentence. Templates are translated; keywords in code stay English.
- **Sentence editing is structural.** The player picks a statement, then fills each slot from a list of what fits: channels this vehicle has, of the right dimension. A sentence can be incomplete, shown as an empty slot, but never malformed.

Rejected: sentences as a second syntax to parse, because free prose cannot be parsed reliably; preserving arbitrary layout, because two texts would then mean one tree.

## 6. Types, units and expressions

| Type | Notes |
|---|---|
| Quantity | `f64` in SI base units. The dimension (exponents of m, kg, s, A, K, mol and angle) exists only at compile time |
| `number`, `count`, `bool` | Plain `f64`, `i64`, truth value |
| `time`, `instant` | A duration and a point on the campaign clock, both in ticks |
| State | One of a channel's named values, such as `on` or `earth_point` |
| Vector | Three `f64` with a frame known at compile time; mixing frames is an error |
| Estimate | What a measured channel yields: `value`, `.sigma`, `.age`, `.valid` |

Adding a length to a speed is an error, not advice. A bare number where a quantity is expected is an error. Quantities are compared with `<` and `>` or `within(a, b, tolerance)`, never `==`. Any non-finite result is a fault at once; kOS documents that a stray not-a-number can freeze the game ([kOS](https://ksp-kos.github.io/KOS/structures/misc/config.html)).

**Both grammars live in `helio-units`,** so that `helio-content` and `helio-procedure` share one parser without depending on each other.

```
quantity = number [" "] unit
number   = ["-"] digits ["." digits] [("e"|"E") ["+"|"-"] digits]
unit     = part { ("*" | "/") part }          (* no spaces; "/" is left to right: W/m^2/K *)
part     = symbol ["^" ["-"] digit]
symbol   = whole | prefix base                 (* whole symbols are tried first *)
prefix   = "n" | "u" | "µ" | "m" | "c" | "k" | "M" | "G"
base     = "m"|"g"|"s"|"A"|"K"|"mol"|"rad"|"N"|"Pa"|"J"|"W"|"Hz"|"V"|"ohm"|"Gy"|"Sv"|"L"
whole    = "kg"|"min"|"h"|"d"|"yr"|"deg"|"t"|"AU"|"bar"|"g0"|"%"|"degC"

expr     = and { "or" and }
and      = not { "and" not }
not      = ["not"] compare
compare  = sum [ ("<"|"<="|">"|">="|"=="|"!="|"is"|"is not") sum ]
sum      = term { ("+"|"-") term }
term     = unary { ("*"|"/") unary }
unary    = ["-"] power
power    = atom ["^" integer]
atom     = quantity | number | address | name "(" [expr {"," expr}] ")" | "(" expr ")"
address  = segment { "." segment }
segment  = name [ "[" (integer | "*") "]" ]
```

`yr` is 365.25 days, `g0` is 9.80665 m/s², `degC` is allowed only alone and converts to kelvin. Unit symbols are reserved words. Display units, including feet and pounds, are a presentation setting and never appear in files.

Content files ([06](06-content-and-assets.md)) use `sum` and below, with `sqrt`, `min` and `max`. Procedures add `abs`, `clamp`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan2`, `exp`, `ln`, `floor`, `round`, `norm`, `dot`, `cross`, `table`, `within`, `all` and `any`. All come from `helio-math`.

## 7. Channels and what can be read

A channel is one measured or commandable quantity of a vehicle or Site. Its address has one form everywhere: `engine[3].chamber_pc`. Indices are the unit numbers shown on the console and start at 1; `[*]` means every unit in the bank. Roots beyond the vehicle's own parts are `nav`, `link`, `clock`, `site` and `target`.

**A Procedure reads only estimates,** the same values the instruments show, and only for channels the vehicle has a sensor or computation for. A bare address means its `value`. A failed sensor gives `.valid == false`. A condition on an invalid value is unknown: a wait does not fire on it, and a limit trips once its input has been invalid for 2 s (our choice), because a redline that cannot see is not protecting anything. Addresses are resolved when the Procedure is bound to a vehicle. If a part has left in a breakup, commands to it fault.

## 8. Waits, warp and control

The machine runs at the end of each step for its host. Its commands take effect in the next step.

**Each wait compiles to a `WakeExpr` that the scheduler owns.** The compiler sorts it into one of three kinds and the editor shows which.

| Kind | Example | How it wakes |
|---|---|---|
| Timed | `wait 8 h`, `repeat every 7 d` | At an exact tick |
| Findable | `nav.sun_distance > 85 AU`, `power.margin < 5 W` | Each comparison becomes a zero-crossing function over the trajectory or ledger segments, solved by the event search in [02](02-simulation-runtime.md) section 6. `and` and `or` are re-evaluated at each crossing |
| Sampled | `engine[1].wall_temp > 900 K`, anything using `.sigma`, a `define` with a branch | Evaluated at a fixed period in simulation time: the channel's update period from the foundations, section 5, or `check every D` |

A condition is findable when every channel in it offers its estimate as a segment in the object's current regime, combined only with `+ - * /` and constants. A sampled wait can be up to one period late, the same at every warp. If its channel exists only in Live, as chamber pressure does, the wait keeps the vehicle in Live and the editor says before commit: "This wait limits warp to 10x while it runs." `hold` and `limit` on Live-only channels do the same.

A wake is an event of kind `ProcedureWake`. Its lead time is 60 s if the statements after it issue a command that needs Live, and zero otherwise. It stops warp only through `call flight`, a failed gate or an abort. `whenever` re-arms by the 1% rule in 02.

**One owner per channel.** A run claims every channel it writes; a second run that needs a claimed channel is refused at start. Inside one step, commands to one channel are ranked, and losers are logged as overridden:

1. hand, guard lifted
2. abort handler
3. limit actions
4. hand, unguarded
5. watches
6. steps and holds

**Hand takeover.** Moving a control sends `TakeChannel`. The run keeps running, and its writes to that channel are dropped and logged until `ReturnChannel`. Limits and aborts still act unless the player lifts the guard to send `InhibitLimit`. `Suspend`, `Resume` and `Stop` act on the whole run. Taking a seat in a delegated flight is the same commands after the job joins the campaign (02, section 12).

**Ground or on board.** `runs on board` executes in the vehicle and survives loss of link. `runs on ground` executes at a Site: reads are telemetry, one light-time old and absent without a link, and each command is a message delivered one light-time later. Uploading a Procedure is itself such a command. The checker warns when a ground run has a limit and the predicted round trip exceeds 1 s (our choice). `ask crew` goes to the player in the seat, otherwise to a qualified crew member whose response time comes from `sim-life`; on an uncrewed vehicle it is a compile error.

## 9. Compiler and machine

Text becomes a tree, then a typed tree with addresses and units checked against the vehicle family, then a `Module` for a register machine with fixed-width instructions. Units are gone by then; values are SI.

- **Determinism.** Arithmetic follows the core's rules. Tasks run in a fixed order by rank, then declaration. There are no maps, addresses, clocks or random numbers in the language.
- **Metering.** One instruction costs one unit, including a channel read. A run gets 2,000 per 10 ms step and may bank 20,000 unused (our choices; kOS allows 50 to 2,000 per tick, same link). Out of budget, a task resumes in the next step and the console shows computer load at 100%. Abort handlers and limits draw first from a reserved 500, so a busy loop cannot starve a redline.
- **Faults.** Non-finite value, missing channel, exhausted reserve, bad module. A fault in a task runs the abort handler; a fault there stops the run, leaves settings as last commanded and raises an Attention Point. Every fault names its statement.
- **Saving.** A run changes only inside a step and stops between instructions, so any snapshot is consistent.
- **The promise.** From the first public build, an instruction's number and meaning never change, including the exact math function it calls; changed behavior gets a new instruction. Modules are stored in the campaign and a run finishes on the module it started with (04, section 9).

## 10. Errors, stepping and the Why trace

Checking runs on every edit, in the editor, in `helio procedure check` and on import, with one code path. Target: under 5 ms for 500 statements. An error says where, what and the likely fix:

```
Line 14, "wait until nav.altitude > 70": a length is compared with a plain number.
Did you mean 70 km?
```

In the Simulator the player can stop at a statement, step, and read every value with its unit; stepping back restores a kept copy of the World and runs forward. In a real flight the active statement is highlighted and nothing can be paused. Every command carries its cause (run, statement, wake or limit), so the Why trace can say: "Engine 1 shut down at T+2.31 s because the limit 'chamber pressure below 6.5 MPa' tripped at 6.52 ± 0.03 MPa (Static fire, line 5)."

## 11. Certification and sharing

```rust
pub struct Certification { module: [u8; 32], family: FamilyId, block: [u8; 32],
                           envelope: Envelope, evidence: Vec<RunRef>, table: Option<[u8; 32]> }
```

The envelope is the range of `given` parameters, payload, wind and temperature covered by evidence. An evidence run is a recorded flight that succeeded with reality inside the predicted bands (simulation document 15).

| Change | Effect |
|---|---|
| Comment, note, step name, message text | None: these are outside the module hash |
| Parameter inside the envelope | None |
| Any other edit, or recompiling | New module, uncertified; old evidence is kept as history |
| New block of the Article, or its family changed by adopted content | Void for that block |
| Game update | Stays certified; the table is rebuilt (04) |

A Procedure is shared as its text, alone or inside a `*.share.toml` (04). Import checks it against the player's vehicle, lists every channel it commands and offers to remap missing ones. Evidence never travels.

## 12. Content packs

Mods in the first release are packs of text and fixed assets, loaded like `packs/base` (06).

| A pack may | A pack may not |
|---|---|
| Add families, blocks, vehicles, Sites, materials, scenarios, Procedures, console overlays, sentence templates, translations, textures, sounds | Change physics, constants, step sizes, real bodies, the wall between truth and estimates, random draws, the save format or the Procedure machine |

- **No load order.** Every id starts with its pack's id, and a pack defines ids only in its own namespace. Changing another pack's definition takes a `patch` entry naming the target, the field, the hash of the old value and the new value. Two patches to one field are a conflict that the player resolves by disabling one. Rejected: last loaded wins, which makes results depend on a list nobody reads.
- **Versions.** `pack.toml` has a semantic version and dependency ranges; each file names its schema version; each Procedure names its language version, and old ones parse forever.
- **Labels.** "Unverified": no acceptance pass for this pack hash. "Modified": patches another pack, which also loses that definition's pass. A family without a status label is "speculative". Labels follow the content into the Chronicle and shared recordings.

## 13. Code mods in WebAssembly, later

**Not in the first release.** A later code mod would be a WebAssembly module offering pure functions to the expression grammar, such as a guidance solver: numbers in, numbers out, no imports, its memory saved with the run. It could not issue commands, read channels or touch physics.

- **Sandbox.** Wasmtime's compiler had four critical escapes by hostile modules in 2026, two fixed on 4 December ([advisories](https://rustsec.org/packages/wasmtime.html)), and its fuel count is not a hard time bound (same page). So third-party modules would run in the `wasmi` interpreter, an independent implementation with fuel metering ([crate](https://crates.io/crates/wasmi)); its audits covered older versions.
- **Determinism.** No threads, canonical not-a-number, the mod brings its own math ([Wasmtime's list](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html)).
- **Why wait.** The security record above, a stable interface we have not earned yet, and the Mac App Store's rule against downloaded code ([2.4.5](https://developer.apple.com/app-store/review/guidelines/)).

## 14. Accessibility of the sentence view

The sentence view is a tree of statements, and each statement is one accessible item whose name is its full sentence plus its state ("waiting", "error: needs a unit").

| Input | Use |
|---|---|
| Keyboard | Arrows move between statements and slots, Enter edits, typing filters the list, Alt with arrows moves a statement. Nothing needs dragging |
| Gamepad | D-pad moves, one button edits, lists and a unit-aware stepper fill slots |
| Screen reader | Role, level, position and sentence per item; step changes and faults are announced and captioned |

State is never shown by color alone. **Depends on the engine choice.** With Bevy we expose the tree through AccessKit, which Bevy's interface uses (to be confirmed on 0.20). Under Unreal the same tree goes through its Slate accessibility interface.

## 15. Performance budget

Measured here on one container core (shared 2.8 GHz Xeon, ±50%), 1,000 turns of a small descent integration, about 23 instructions a turn:

| Runner | µs per 1,000 turns |
|---|---|
| Native Rust | 27 |
| Prototype of our register machine, metered every instruction | 51 (2.2 ns per instruction) |
| Luau interpreter, native | 72 |
| WebAssembly from Rust, `wasmi` with fuel | 29 |
| WebAssembly from Rust, Wasmtime compiler | 16 in one test; 27 to 83 in another, depending on settings |

The prototype has no channel reads, a stopped run resumed with the same bits, and a run cut off by budget stopped at the same instruction each time. Real workloads are unmeasured.

| Budget (targets) | Value |
|---|---|
| Worst case per run and step | 2,000 instructions, about 4.5 µs |
| Runs per vehicle, tasks per run | 8 and 16 (our choices) |
| Four Live vehicles, every run at full budget | 144 µs per step, 1.4% of a core at 1x, 14% at 10x |
| Share of the 250 µs vehicle goal | At most 10% in ordinary flight |
| A waiting run | About 300 bytes and no time between wakes; 10,000 waiting runs are about 3 MB |

Waiting runs are limited by event search, not by the machine; the cost per findable condition is unmeasured.

## Acceptance checks

| Id | First due | Check |
|---|---|---|
| PRC-01 | Stand | For 100,000 generated trees, `parse(print(tree)) == tree`, and formatted text survives parse and print byte for byte, comments included |
| PRC-02 | Stand | Every unit and expression in `packs/base` parses with the `helio-units` grammar; a corpus of 200 wrong-unit expressions is rejected with the expected error code |
| PRC-03 | Stand | The static fire above shuts down within one step of a seeded overpressure, and the event log names the limit as cause |
| PRC-04 | Stand | `helio-procedure` builds with no dependency on truth tables or `Seen` types |
| PRC-05 | Stand | A run cut by budget stops at the same instruction on x86-64, ARM64, debug and release |
| PRC-06 | Seat | Two commands to one channel in one step resolve by the rank list; the loser is logged |
| PRC-07 | Seat | Every command the console can send can be written as a statement (shared list with ARC-07) |
| PRC-08 | Handover | Saved and loaded at every step of the ascent above, a run issues the same commands as one never saved |
| PRC-09 | Handover | Editing a comment keeps the module hash; changing any number changes it and clears certification |
| PRC-10 | Orbit | The Long Shot orders run 40 years at 100,000x and at 1,000x issue identical commands at identical ticks |
| PRC-11 | Orbit | A findable wait fires within one tick of the crossing; a sampled wait within one period; the editor's label matches the compiler's kind |
| PRC-12 | Orbit | A ground run at 20 light-minutes acts on telemetry 20 minutes old and its command lands 20 minutes after sending |
| PRC-13 | Public build | Every kept module in the corpus issues its recorded command trace on the new build |
| PRC-14 | Public build | Two packs patching one field fail to load with both named; pack order on disk never changes the content hash |
| PRC-15 | Public build | Every statement kind can be created, edited and deleted by scripted keyboard-only and gamepad-only input, and exposes a non-empty accessible name |
| PRC-16 | Public build | 32 full-budget runs on four Live vehicles cost under 2% of a container core at 1x |

## Open questions

| Question | Who decides |
|---|---|
| Does a flight count as evidence for a Procedure if the hand took a channel during it? | Game design, then Puyang |
| Can `sim-control` supply navigation and power estimates as segments in Coast and Campaign? Without that, standing orders fall back to sampling. | Simulation lead |
| Should the instruction budget be a property of the flight computer as an Article? | Game design |
| Are code mods wanted at all, and in which release? | Puyang |
| May packs add small bodies with their own ephemeris? | Technical director |
| Who models crew response time for `ask crew`? | Simulation lead |

## Sources

- [Simulation foundations](../simulation/00-foundations.md), sections 4, 5 and 7; [game canon](../design/canon-brief.md)
- [02 simulation runtime](02-simulation-runtime.md), [04 saves and replay](04-saves-and-replay.md), [06 content and assets](06-content-and-assets.md)
- kOS processor budget: https://ksp-kos.github.io/KOS_DOC/general/cpu_hardware
- Stormworks source-size limit, which we avoid by limiting work instead: https://steamcommunity.com/app/573090/discussions/0/2574320091916447805
- Second Life's saved Luau scripts: https://github.com/secondlife/slua
- Wasmtime advisories: https://rustsec.org/packages/wasmtime.html
- Our measurements: the scripting benchmarks and the register-machine prototype described in section 15
