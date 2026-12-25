# Architecture

HELIOPAUSE is built as two programs in one. The first is **the core**: a library that holds the whole campaign and computes everything that happens in it, with no window, graphics or sound. The second is **the shell**: everything the player sees, hears and touches. The shell can only ask the core what is true and send it commands. This split lets AI agents build and check the physics on ordinary cloud machines, lets the same code fly a mission a thousand times overnight, and means the engine can be changed later without rewriting the game.

Status: draft for review, 2026-12-25

## 1. The rules everything else follows

| # | Rule | What it buys |
|---|---|---|
| 1 | The core has no engine, window, graphics, clock, file or network access. Anything it needs is passed in. | It runs headless, in tests, and under any engine. |
| 2 | A campaign is one value, a **World**. It can be copied, saved, compared and run on its own. | The Simulator, delegated flights, rewinds, saves and tests are all the same mechanism. |
| 3 | **Commands** are the only way to change a World. The player's hand, a Procedure, a test and an agent all send the same commands. | Everything a player can do can be automated and replayed. |
| 4 | Views and events are the only way out. Drawing, sound and interface code never holds a World. | A drawing bug can never change a flight. |
| 5 | The same World and the same commands give the same result, bit for bit, on every supported computer. | A bug seen on a Mac can be replayed on a cloud machine. |
| 6 | Vehicles, sites, worlds and Procedures are data in text files, never special cases in code. | The game grows by adding files, and mods use the same path. |
| 7 | One definition drives everything about a machine: its shape, mass, behavior, console and cost. | The rocket on the Bench, on the pad and in the cockpit can't disagree. |

Rejected: letting the engine's own physics and object system hold the game state. An engine physics upgrade broke the planets of *Outer Wilds* during its development, and KSP2's team reportedly lost about a year to inherited code ([evidence](00-engine-decision.md#6-what-past-space-games-teach)).

## 2. The big picture

```
          keyboard, gamepad, sticks                 command line, tests, agents
                     |                                          |
   +-----------------v------------------+        +--------------v----------------+
   |  helio-game  (the shell)           |        |  helio  (the harness)         |
   |  window, input, interface, audio,  |        |  run, measure, compare,       |
   |  drawing, camera                   |        |  hash, take pictures          |
   +-----------------+------------------+        +--------------+----------------+
                     |                                          |
   +-----------------v------------------------------------------v-------------+
   |  helio-driver    threads, warp, flight jobs, loading terrain             |
   +-----------------+---^----------------------------------------------------+
          commands   |   |  views, history
   +-----------------v---+----------------------------------------------------+
   |  the core                                                                |
   |  helio-sched     decides who advances, how far, in what regime           |
   |  helio-world     state tables, copies, hashes                            |
   |  helio-belief    what the agency knows and predicts                      |
   |  helio-procedure the Procedure language and its machine                  |
   |  sim-*           twelve physics crates, one per simulation document      |
   |  foundations     math, units, time, frames, ephemeris, terrain height,   |
   |                  geometry, content                                       |
   +-----------------^------------------------------------------+-------------+
                     |  read only, shared                       |
   +-----------------+------------------+        +--------------v----------------+
   |  planet data, part families, Sites |        |  helio-save                   |
   |                                    |        |  one file per campaign        |
   +------------------------------------+        +-------------------------------+
```

The core is written in Rust whichever engine is chosen. Rust defines ordinary floating-point arithmetic exactly ([RFC 3514](https://raw.githubusercontent.com/rust-lang/rfcs/master/text/3514-float-semantics.md)), and its compiler rejects memory errors and data races that would otherwise need a careful human reviewer. C++ would work with strict compiler flags. C# was rejected because its standard allows extra precision in intermediate results.

## 3. Crates

A crate is Rust's unit of code that compiles on its own. Small crates keep rebuilds short and let several agents work at once without collisions. The groups are in order: a crate may depend only on groups above it, and within a group only on crates listed before it.

| Group | Crates, in order | May depend on |
|---|---|---|
| Foundations | `helio-math`, `helio-units`, `helio-time`, `helio-frames`, `helio-packets`, `helio-ephemeris`, `helio-terrain`, `helio-shape`, `helio-content`, `helio-data` | Earlier foundations |
| Physics | `sim-orbit`, `sim-propulsion`, `sim-structure`, `sim-atmosphere`, `sim-control`, `sim-thermal`, `sim-life`, `sim-spaceweather`, `sim-surface`, `sim-failure`, `sim-industry`, `sim-deepspace` | Foundations. **Never each other** |
| Campaign | `helio-command`, `helio-procedure`, `helio-belief`, `helio-world`, `helio-view`, `helio-seen`, `helio-sched`, `helio-core` | Foundations, physics, earlier campaign crates |
| Outside the core | `helio-content-load` (reads text files), `helio-save` (the campaign file), `helio-tiles` (which terrain to load, in what order), `helio-driver` (runs the core) | The core, but `helio-tiles` never sees `helio-core` |
| Shell | `helio-render`, `helio-audio`, `helio-ui` | Named crates only, see below |
| Programs | `helio`, `helio-game` | Everything. They connect the parts and hold no rules |

**A crate is created by the first change that needs it.** We built this whole graph as empty crates with the interface below: it compiles, has no cycles, and the core compiles without Rust's standard library.

| Crate | What a builder needs to know |
|---|---|
| `helio-packets` | The packets named in the [simulation foundations](../simulation/00-foundations.md), such as ENV, MASS and FORCE. Also a trait for each model one physics owner needs from another, such as heat into a tank; `helio-sched` passes the implementation in |
| `helio-terrain` | The height function, tile decoding and `TileStore`, the tile cache |
| `helio-shape` | Geometry as plain arrays, with no graphics. It is in the core because mass, collision shape and attachment points come from the same geometry as the picture |
| `helio-content` | Typed definitions and their checks. Reading text files is outside the core, in `helio-content-load` |
| `helio-command` | Commands, events and channel addresses and values (`ChannelId`, `Value`, `Estimate`). Drawing and sound may not depend on it |
| `helio-belief` | What the agency knows: estimates, bands, predicted paths (simulation documents 14 and 15) |
| `helio-view`, `helio-seen` | Two halves of what leaves the core: estimates and instruments, and true positions for drawing |
| `helio-sched` | Calls the physics in the order the foundations set. Starts no threads |
| `helio-core` | Re-exports the interface in section 4 and nothing else |
| `helio-driver` | Used by both programs. Owns the threads, turns warp into a target time, runs flight jobs and rehearsals, loads what the core asks for. The only crate that holds a running campaign |

| Shell crate | May depend on |
|---|---|
| `helio-render`, `helio-audio` | Foundations, both view crates, `helio-tiles`, and the pure functions of `sim-orbit` and `sim-atmosphere` for sunlight and air |
| `helio-ui` (interface, consoles, maps) | Foundations, `helio-view`, `helio-command`, `helio-procedure`. **Never `helio-seen`**, so an instrument can't show the truth by mistake |

**How the rules are enforced.** `cargo xtask deps` compares every manifest with a table in the repository, on every change. Foundation and physics crates also build for a target that has no standard library ([02](02-simulation-runtime.md), RUN-15), except `sim-surface`, whose contact library needs it. A crate over the size limit in [07](07-testing-and-build.md) is split into `<crate>-<part>`; the parts of one crate may depend on each other.

## 4. The interface between core and shell

This is the most important boundary in the project. It is small on purpose.

```rust
pub struct SimTime(i64);                            // 100 ns ticks of TDB since J2000
pub struct FramePos { frame: FrameId, pos: DVec3 }  // meters in a named frame
pub struct Stamped { at: SimTime, source: SourceId, seq: u64, cmd: Command }

pub struct Runner { /* a World, plus results that can be derived from it */ }
impl Runner {
    fn new(world: World) -> Runner;                 // a new campaign, or one from helio-save
    fn apply(&mut self, c: Stamped) -> Result<(), Malformed>;
    fn advance(&mut self, until: SimTime, data: &Arc<StaticData>, effort: Effort,
               exec: &dyn Executor) -> Progress;
    fn publish(&self, data: &StaticData, before: Option<&Published>) -> Published;
    fn take_history(&mut self) -> HistoryBatch;     // to the campaign file
    fn supply(&mut self, job: RecordHash, result: Arc<JobTimeline>);
    fn fork(&self) -> Runner;                       // an exact copy
    fn rehearsal(&self, seed: Seed) -> Runner;      // built from the agency's estimates
    fn world(&self) -> &World;                      // for helio-save
    fn hash(&self) -> StateHash;
}

pub enum Progress {
    Reached(SimTime), Stopped(SimTime, EventId), RanOutOfEffort(SimTime),
    NeedsData(SimTime, Vec<Need>),                  // a terrain tile or a flight job
    WrongData,                                      // the World expects other static data
}
pub struct Published { view: Arc<View>, seen: Arc<Seen> }
pub trait Executor { fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)); }
```

- **`Runner` and `World`.** The World is the campaign's state: what is saved, copied and hashed. The Runner adds what can be computed again, such as trajectories ahead of the clock and finished flight jobs. Losing that part changes no result.
- **`apply` only queues.** It refuses what is wrong whatever the state: a bad value, an unknown target, a time not after the clock, a repeated number. Each source numbers its own commands from zero. Times round up to the next 10 ms unless the command names a finer instant inside one object. Whether a command is *allowed* is decided when its time comes, inside `advance`. A refusal is an event with a reason the interface can show. So it doesn't matter how early a command was sent.
- **`advance`** moves the campaign clock toward `until`. `Effort` ([02](02-simulation-runtime.md), section 6) limits the work of one call. It changes how far the call gets, never the result of getting there.
- **`exec`** runs numbered tasks on whatever threads the caller has. Tests pass one that uses a single thread, or shuffles the order.
- **`Stopped`** is how warp ends before danger. The list of reasons is in simulation foundations, section 4.2.
- **`StaticData`** holds the ephemeris, terrain heights and content. It never changes: a new content pack makes a new `StaticData`, adopted by a logged command that puts its hash in the World ([06](06-content-and-assets.md)). `advance` returns `WrongData` if the two don't match. Its hash covers what the data is, not which tiles happen to be loaded. The tile cache inside can only be filled, from any thread.
- **Missing data.** If the core needs a height that isn't in memory, `advance` returns `NeedsData` and the clock waits. It never uses a coarser height instead, because then the result would depend on disk speed.
- **`View` and `Seen`.** The view holds trajectories, instrument values and estimates with their uncertainty. `Seen` holds where things really are, for drawing and sound. They are separate crates so the compiler keeps instruments honest. `publish` shares unchanged parts with the one before.
- **Truth** beyond what a camera could see, such as a hidden flaw, is in neither. Only debugging tools and the Record's failure analysis read it.

An Unreal shell would use the same functions through a C interface, with the view passed as flat arrays.

## 5. What runs where

| Thread group | Work | Priority |
|---|---|---|
| Main | Input, interface, camera, building the frame | Highest |
| Render | Handing work to the graphics card | Highest |
| Audio | Sound mixing | Highest, never waits for anything |
| Simulation | One coordinator calling `advance` for the player's campaign, and its pool of workers | High |
| Streaming | Reading and decoding terrain and textures | Normal |
| Background | Flight jobs, Simulator preparation, certification runs | Low, gives way to everything |
| Save | Compressing and writing a copied World | Low |

One moment of play goes like this:

1. The main thread turns input into commands stamped for the next 10 ms step.
2. The simulation applies them, advances, and publishes a new view. It doesn't wait for a frame.
3. The main thread takes the newest view and chooses a display time one step behind it. Every position comes from evaluating a trajectory at that time, at any warp. Attitudes are interpolated between views.
4. The camera's position is subtracted in double precision, and everything goes to the graphics card as single-precision offsets from the camera.

The delay from input to picture is therefore at most two steps (20 ms) plus one frame. The simulation can't make the picture stutter, and a slow picture can't change the simulation.

## 6. How the game's ideas map to the code

| In the game | In the architecture |
|---|---|
| **Article** | A definition file, a serial-numbered record with its hidden flaws, and a compiled runtime vehicle |
| **Procedure** | A syntax tree with two views, sentences and code, compiled for the Procedure machine in [05](05-procedures-and-mods.md) |
| **Site** | A ledger with stores, queues and workforce that advances from event to event |
| **Crew** | Records read by `sim-life` and changed only by commands and events |
| **Record** | Heritage, the Atlas and open Inquiries live in the World, because rules read them. The Chronicle is history, kept in the campaign file ([04](04-saves-and-replay.md)) |
| The Simulator | `rehearsal`: a World built from the agency's estimates alone, by a function that is never given the truth, with its own seed |
| Rewinding to a Commit Gate | Restoring the copy taken at that gate |
| A delegated flight | A `fork` run at full fidelity in the background, handed back with `supply`, then played back |
| Take the Seat during a played-back flight | Restoring the flight job's nearest kept state and running forward to the current moment |
| Run Ahead | `advance` until `Stopped` |
| Zero loading screens | One World, one scene, and terrain fetched ahead of the camera. A jump to a distant surface is covered by a 2 to 4 second camera move ([03](03-rendering-and-planets.md)) |
| Generated consoles | `helio-shape` lays out a console from the vehicle definition; the shell draws it |
| The Pull-Back | A camera move through the frame tree. Nothing is loaded or swapped as a scene |

## 7. The shell

**Depends on the engine choice.** With Bevy, the shell is a Rust program that uses Bevy for the window, input, entity system, asset loading, interface and basic lighting. Our own code adds planets, atmosphere extensions, clouds, plumes, sky, cockpit displays and the Pull-Back. Bevy's objects are a throwaway picture of the current view: they can be deleted and rebuilt at any time without losing anything.

With Unreal, the same role is played by a C++ module, and the renderer, effects and audio come from the engine. Planet surfaces, frames beyond 0.29 AU, runtime vehicle geometry and consoles would still be ours.

The shell also contains a control port, off by default in shipped builds. It accepts the same commands and can take screenshots, so agents can play and inspect the real game, not only the core. `helio shot` uses it to draw a picture on a machine with no window or graphics card.

## 8. Three seams we expect to use

| Seam | If this goes wrong | We can |
|---|---|---|
| Core to shell | The engine stalls, changes terms or can't reach the visual bar | Write a new shell. The core, content, saves and tests stay. |
| Renderer inside the shell | Bevy's renderer can't do what we need | Replace it and keep the rest of Bevy, as *Tiny Glade*'s developers did |
| Contact physics | Rapier can't handle heavy landings | Swap in Jolt behind `sim-surface`. Everything else is our own code |

Each seam costs a little every day in extra types and copying. We pay it at these three places and nowhere else. In particular there is no general plug-in system, no abstraction over graphics libraries, and no networking layer.

## 9. What is built first

The first playable slice has three gates (see the game design), with a bare probe before them and orbit and return after. The architecture grows with them. Each later document has its own table of what is built when.

| Gate | Core | Shell | Left out on purpose |
|---|---|---|---|
| **Probe**, first week | Maths, time, frames, ephemeris, `sim-orbit`, World, scheduler: one coasting craft, event search, hash | None, only `helio` | Everything else |
| **The Stand** | Commands, events, saves; one engine and tank; the Procedure machine with a handful of verbs | One generated console with predicted traces, one test stand, plume, sound | Planets beyond a ground plane and sky, warp above 10x |
| **The Seat** | Ground-fixed and local frames, Earth's terrain near the site, atmosphere, one vehicle from pad to splashdown, `rehearsal` for the Simulator | Earth from ground to space, generated cockpit, Pull-Back | Docking, multiple vehicles in contact |
| **The Handover** | Flight jobs, certification, worst-case margins, playback, taking over mid-flight | A two-line schedule and a minimal Margin Sheet | Colony ledgers, the full Manifest |
| **Orbit and return** | Coasting fleets, high warp, bookmarks | The Moon and planets as far bodies, reentry glow, Pull-Back to 150 AU | Landing anywhere but Earth |

The probe flies to 120 AU at maximum warp in every nightly test from then on, because clock, precision and save mistakes are cheapest to fix before anything depends on them.

## Acceptance checks

| Id | Check |
|---|---|
| ARC-01 | The core builds and passes its tests on a machine with no graphics driver or window system installed. |
| ARC-02 | `cargo xtask deps` fails on any dependency missing from its table: one physics crate on another, the core on the shell, `helio-ui` on `helio-seen`, `helio-render` on `helio-command`. |
| ARC-03 | A command refused when its time comes gives the same event and hash whether it was queued a year ahead or one step ahead. |
| ARC-04 | Replaying a recorded player session through the harness gives the hash the game recorded. |
| ARC-05 | Deleting every shell object mid-flight and rebuilding from the current view gives the same picture, within the image tolerance in [07](07-testing-and-build.md). |
| ARC-06 | With the renderer artificially slowed to 5 frames per second, a scripted flight ends with the same hash as at 60. |
| ARC-07 | Every command the interface can send can also be sent from a Procedure or the command line. A generated list proves there are no exceptions. |
| ARC-08 | Two forks of one Runner advance on different threads without affecting each other or the original. |
| ARC-09 | Emptying everything a Runner holds beyond its World, at 100 random moments of a flight, changes no hash. |

## Open questions

| Question | Who decides |
|---|---|
| Which engine is the shell | Puyang, see [00](00-engine-decision.md) |
| How large a view grows with hundreds of vehicles, and whether instruments need their own faster channel | Settled by the first performance test |
| Whether a distant probe on the outside view is drawn where it is or where tracking puts it. We assume where it is; the map shows the estimate | Game design |
| Whether flight jobs may use every core while the player is at the Bench | Settled by playtesting on a laptop, where heat and fan noise matter |

## Sources

- Rust floating-point semantics: https://raw.githubusercontent.com/rust-lang/rfcs/master/text/3514-float-semantics.md
- C# standard on extra precision: https://raw.githubusercontent.com/dotnet/csharpstandard/draft-v8/standard/types.md
- *Tiny Glade* and Bevy: https://80.lv/articles/exclusive-tiny-glade-developers-discuss-bevy-proceduralism-publishers-cozy-games
- Unreal world size limit and past space games: see [00-engine-decision.md](00-engine-decision.md)
