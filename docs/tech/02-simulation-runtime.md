# Simulation runtime

The whole campaign shares one clock, but not everything needs the same detail. A landing booster is computed a hundred times per simulated second, a probe at 120 AU in steps of days. Vehicles affect each other only at fixed instants 10 ms apart, so the result is the same at any frame rate and on any number of processor cores. On a slow computer the clock slows; the physics doesn't change. Flights nobody watches set the top speed: with 20 a year and our cost goal met, we expect time warp to hold about 26,000x on four cores and 100,000x on eight.

Status: approved by Puyang, 2026-12-25

Physics, step sizes and tolerances belong to the [simulation foundations](../simulation/00-foundations.md) ("foundations"). Of its four regimes, Live and Fast compute everything in 10 ms steps, Coast flies orbits in long steps and Campaign uses averages. A "container core" is one core of the shared 2.8 GHz Xeon cloud machine we measured on (±50%).

## 1. What is built when

| Milestone ([01](01-architecture.md)) | New runtime parts |
|---|---|
| Probe, first week | World, grid, Coast for one craft to 120 AU, event search |
| The Stand | Live for one fixed vehicle, commands, copies, views, faults |
| The Seat | Frames, terrain, contact, staging, breakup, Simulator |
| The Handover | Flight jobs |
| Orbit and return | Regime changes, coasting fleet, Campaign |
| Docking prototype | Docking, scenes in flight |
| Release III | Four Live vehicles, dozens of flight jobs a year, certified tables |
| Release IV | Bases, and fleets in Campaign |

## 2. The World

A World is a set of typed tables, including truth, belief and waiting commands, with stable 64-bit ids.

- **It holds committed state only:** a Live object as it is at the clock, and a coasting craft as it was at its *anchor*, the start of the step that spans the clock. Anything later is derived, kept outside and never hashed.
- **Copies share storage** in 64 KiB chunks until one writes. For 128 MiB that took 0.03 ms on a container core, against 53 ms in full.
- **A new id is a hash of the parent's id, the event's time and the piece number,** so debris has one id in a flight job, a rerun and the campaign. Serial numbers of built units and numbers of Crew members are not such ids. The World counts units per family and people for the agency, and a component is numbered from its unit, its place in it and how often it has been replaced there. What is hidden in a unit or a person is keyed by these numbers, never by an id or a time (foundations, section 8), so after a rewind the next unit or person is the same whenever it is built or hired.
- **Static data** (planets, terrain, content) stays outside; the World holds its hash. It changes only by a logged command, which cuts every object (section 5) and drops all derived results. Existing vehicles [keep their definitions](04-saves-and-replay.md).

## 3. Time and the 10 ms grid

`SimTime` is a signed 64-bit count of 100 ns ticks of TDB since J2000 (±29,227 years). Durations become `f64` seconds only inside a model.

**Objects affect each other only at multiples of 10 ms, called grid times.** Commands, messages, scene and regime changes take hold there, in order of time, source id and sequence number. Events inside one object, such as an engine cutoff, happen at their own tick, and a command may name one. Rejected: interaction at any tick, which would stop every Live vehicle for the others' events.

## 4. Frames and precision

A position is a frame id and three `f64` meters, converted through the two frames' lowest common ancestor. Neighboring `f64` values are 3.9 mm apart at 120 AU and 31 mm at 1,000 AU, but under 0.02 mm inside any planet's sphere of influence. Local scenes need 0.1 mm (foundations).

| Where a Live craft is | Its state is kept as | It changes |
|---|---|---|
| Under 1 km above ground | A position fixed to the ground | Above 2 km |
| Everywhere else | An offset from a local origin | The origin moves when the offset passes 10 km |

These limits belong to simulation document 01 (ORB-M3 and ORB-M6). Coasting craft use the frame of the dominant body, which changes at 1.0 sphere of influence going in and 1.1 going out. `sim-orbit` owns all of it.

A **local origin** is a point in free fall, moved by the same integrator as a coasting craft. So a Live craft that feels only gravity follows its Coast path exactly. One subtraction gives a joining craft's relative state, wrong by up to 3.9 mm per axis at 120 AU. From then on **the relative state is the state**; barycentric positions are derived from it. Each member feels its own forces plus the difference in gravity from the origin's. A lone craft's origin moves to the craft itself; a scene's moves to the center of mass of its members, with one offset for all, when that has drifted 10 km. Rejected: higher-precision numbers, which slow every model.

## 5. Trajectories

**Every coasting craft feels the Sun, the planets and the large moons at all times.** A sphere of influence only chooses which frame a craft's numbers are kept in; crossing one changes no force. So a planned path is a prediction that real flights correct on the way, as the simulation documents require.

**Everything that moves is stored as polynomial segments**, read by one function, `state(object, time)`. Our accuracy targets are 1 m for planets and in cruise, 1 cm near a body and 1 mm in Live.

- **Coast uses the adaptive integrator that [orbital mechanics](../simulation/01-orbital-mechanics.md) chose** (DOP853). A step is a whole number of ticks, and its size depends only on the craft's state: about 220 s in low orbit, days in cruise. Rejected: sizes in powers of two, which let craft share the work of locating planets but need more steps, and the steps are already few. A craft that needs less than 10 ms goes Live.
- **Integrators ignore waiting commands and messages,** so the result is the same whether a command was queued a year ahead or sent at the last moment.
- **The cut.** When something changes a craft at time *g*, the segment others have read stands up to *g*. The state at *g* comes from one shorter step from the anchor to *g*, and *g* becomes the new anchor. The path may jump by up to the accuracy target.

## 6. The scheduler

`advance`, from [01](01-architecture.md), moves the clock by repeating the loop below. Only step 4 is parallel.

```rust
struct Effort { passes: u32, look_ahead: SimDuration }
enum Need     { Tile(TileId), FlightJob(RecordHash), Band(BandHash), Table(TableHash) }
enum Progress { Reached(SimTime), Stopped(SimTime, EventId),
                RanOutOfEffort(SimTime), NeedsData(SimTime, Vec<Need>), WrongData,
                Fault(SimTime, ObjectId) }
```

```
1 deliver   apply commands and messages due, run due Procedures
            (document 05) and apply theirs, cut what they change
2 regroup   scene joins, leaves and frame changes due
3 regime    regime changes due
4 extend    Live: one 10 ms step
            others: whole steps past the search horizon + look_ahead
5 search    events of single objects, then of pairs
6 next      earliest of: until; clock + 10 ms if anything is Live;
            next command, message or regime change; next event that
            stops warp or affects another object, rounded up to the
            grid; time searched minus the longest lead
7 commit    write state up to next, log events, move the clock
8 return    if warp stops, until is reached or passes run out
```

An event's **lead time** is how long before it an object changes regime: 60 s unless the event's kind sets another (our choice). A failure has none, and it changes no regime until an instrument has shown it, because a clock slowing for it would give it away. Until then the craft coasts on with the effects as constant rates (simulation document 10, FLR-M2). A break-up whose signal has not arrived is computed off the clock, like a flight job (section 12). An event first found inside its lead time changes the regime at the next grid time. **The search horizon** is the clock plus the longest lead time of any kind. It is never shortened, because results depend on it; `look_ahead` is only a cache.

**Missing data.** If a terrain tile, job result, committed band or certified table isn't in memory, `advance` returns `NeedsData` at the last commit. The caller loads it and calls again.

**Finding events.** Each condition is a function that crosses zero, fitted over a segment as a polynomial in Bernstein form. If its coefficients can't rule out a crossing, the segment is halved until each root stands alone. A bound on closing speed rules out most pairs. Rejected: checking only step ends, which [misses double crossings](https://ar5iv.labs.arxiv.org/html/2204.09948).

## 7. Regimes and warp

At each grid time an object gets the finest of these:

1. what its physical state requires (foundations, section 4.1);
2. what an event within its lead time requires;
3. Live, if it is *held*;
4. Coast, or Campaign if the World's `allow_campaign` flag is set.

The shell sends a logged `Attend` when the player takes a vehicle's seat or Console, and `Leave` when they give it up, at any warp. `Attend` names the vehicle and the seat or Console it is commanded from, because the light-time delay runs between them. While they attend at 10x or less it also sends `Hold`, and `Release` when they leave or ask for more. Asking for over 100,000x sets `allow_campaign`; asking for less clears it. Everything else coasts whenever physics allows, even at 1x.

- Live and Fast are one computation. Changing warp within a regime changes no bit of the result.
- An object goes coarser once the conditions of foundations section 4.1 have held for 5 s. Slosh and bending need not die away, which can take hours. With thrust off, bending stress under 1% of its limit and the slosh wave under a tenth of the tank's radius, their momentum goes into the rigid body and their energy into the propellant's heat (simulation document 03, section 4). After 120 s this happens in any case, and is logged.
- No model may ask which object the player is watching. The shell never tells the core.
- Separation, moving mechanisms, manual thrusters and all but low thrust need Live. On such a command a coasting vehicle first goes Live, with the rotation of its attitude mode and no bending or slosh.
- A Procedure that loops every step keeps its vehicle in Live. One that waits on a condition holds it only in the coarsest regime that offers the channels the condition reads ([05](05-procedures-and-mods.md)).

The **driver** ([01](01-architecture.md), `helio-driver`), the loop that calls `advance`, turns warp into `until`. A slow clock, down to a quarter speed, and pause are only smaller values of `until`, so they change no result. While paused the shell sends no command to a vehicle, so moving a control then does nothing (game design 5.14). The one exception is the answer at an open Commit Gate, which is sent when the clock resumes. `Attend` counts as such a command: the clock runs while the player moves to the seat, and it is sent when they arrive. When the player asks for more than 1x, the driver first sends the command that accepts each open result without an observed loss ([04](04-saves-and-replay.md), section 5). Only the driver sees real time. If calls take too long it pauses background jobs, cuts `look_ahead`, then lets the clock slow.

## 8. Scenes and contact

A **scene** is a group of craft near enough to touch, stepped together in one frame and regime.

| Rule | Value (our choices) |
|---|---|
| Join | Gap under 10 km, relative speed under 200 m/s |
| Leave | Gap over 12 km or relative speed over 250 m/s |
| Contact steps on | From 1 s before predicted contact, if closing slower than 50 m/s |
| Faster hits | Found as events, sent to the impact model in `sim-failure` |

**A body that isn't landable in the installed release** (its body file says so, [06](06-content-and-assets.md), section 7) has a ground but no soil. The first touch is one event, a soft contact up to the speed that simulation document 09 (SRF-M15) gives and an impact above it, that names the limit of the release as its reason (game design 6.9). A hard touch with a crew aboard is the exception: it is an impact as on any other world, its causes are in the flight, and a loss opens an Inquiry (campaign design 4.5). After a soft one, the vehicle settles by the same contact as on any world: each contact point asks the one height function of physics and picture ([03](03-rendering-and-planets.md), section 5.2) and meets a rigid surface with one friction value (simulation document 09, SRF-M15), without soil, dust or rocks. So the vehicle takes the slope of the ground that is drawn, and on ground that is too steep it slides or topples. Wreckage of a hard hit settles on the same surface. With nobody aboard, the first touch makes the vehicle inert: its Procedures end, its valves close, what was on goes off, and from then on it takes no command, from outside or from a Procedure. With a crew aboard it takes them, and what the touch didn't break goes on working. The crew may order a liftoff, but nothing promises that it works: in release 1 no vehicle has landing legs, and one that stands on its engine can't light it safely. Nothing can be done outside the vehicle (campaign design 4.5). Otherwise no cause chain is built for the touch, and a soft contact opens no Inquiry. With nobody aboard, whatever breaks after a soft first touch belongs to that touch. With a crew aboard, a vehicle that breaks after it has its causes in the flight, like any other. A failure before the touch keeps its own causes. The planner and every Commit Gate say so beforehand when the predicted path reaches such a body.

**All contact forces come from the simulation's own model** (simulation document 09, SRF-M3, M4, M8 and M11): legs, pads, wheels, soil, docking rings, and hull points where two hulls touch. `sim-surface` runs it in ten 1 ms steps with other forces held. Fittings take the 1 ms peak, structural stations the 10 ms mean, and bending modes all ten values. A geometry library may answer only how far apart two hulls are and where, and keeps no memory between steps.

**Rejected: a ready-made physics library such as Rapier.** We tried it first. It has no soil, crushing struts or docking rings, and it remembers its last solution. A save would have to rebuild that memory, and in our test one rebuild within a second of touchdown changed the peak leg load by up to 5.7%. With our own model all of the state is ours and is saved. Rapier, or Jolt, stays the fallback if experiment X-07 ([09](09-risks-and-first-experiments.md)) fails.

## 9. Vehicles

One connected assembly is one rigid body plus up to 20 bending and slosh modes, with loads at up to 40 stations and every separable joint. Rejected: one body per part. A 70 m stack of 40 bodies bent 7.1 m in our test; a real one would bend an estimated 0.1 to 0.3 m.

Staging names the joints to cut; breakup finds those past their load limit. The rest is the same.

1. Step to the exact moment and remove the joints. Each connected group of parts is a piece.
2. Each piece keeps the vehicle's spin and its own local velocity. Its bending modes start at their static deflection and its slosh keeps its motion. Bending energy left over is booked as heat, so momentum and energy are conserved.
3. The piece with the active command part, or else the heaviest, keeps the vehicle's id.
4. At most 12 pieces stay full vehicles: first those with crew, a command part, a running Procedure or engine, or a player's tag, then the heaviest. The rest join up to three debris classes that carry the remaining mass and momentum (simulation document 03, STR-M7).

Docking merges two assemblies by the same rules.

## 10. One Live step

Foundations section 6 sets the order inside a 10 ms step. Contact runs ten times per step, motion and control every step, and slower models every *n*th step, with the largest *n* that foundations section 5 allows. Fast models hand flows to slow ones as totals; slow values are held between updates.

**Engine and thruster events never split the vehicle's step.** The engine or jet model starts or ends its own sequence at the exact tick and gives the step its total impulse and when in the step it acted (simulation documents 01, ORB-M3, and 02, PRP-M7 and M16), however many there are. Any other event splits the step at its tick, and events at one tick share a split. After eight such splits the rest are applied together at the next grid time, in order, and this is logged. A threshold can fire again only after its value moves back by 1% (our choice).

**A model may deliver a result a fixed number of steps after it read its inputs:** 50 for landing guidance, for example. The inputs, or the work done so far, are saved as state, and the result takes hold at its step on every machine. Our own interior-point solver in `sim-control`, with a fixed number of iterations, is accepted (this answers GNC-Q9).

## 11. Campaign, bases and certified tables

- **Interplanetary cruise** is integrated as in Coast, to the same tolerance of 1 mm per step (ORB-M4).
- **Low closed orbits** become averaged elements plus a nominal angle along the orbit, good enough to draw but not to find encounters. On return to Coast that angle becomes the true one. A maneuver that depends on it sets a lead time covering its first phasing burn.
- **Background satellites**, up to thousands, follow closed formulas that cost almost nothing. A satellite is background because of what it is and what it has been told to do, never because nobody is looking at it. Selecting one shows its estimated position and changes nothing. It becomes a full craft when a logged command gives it a task, or when the simulation predicts that something will pass close.
- **Bases, depots and parked craft** are ledgers. Each store has an amount and a rate, so the time it runs out, fills or crosses a reserve is solved directly.
- **Certified tables** (foundations, section 4.4) will be designed here for release III. A table adds use and load to each unit's own totals and never decides a failure. It also holds the value of each Call, and the worst value of whatever a Commit Gate, a caution or an alert in the flight's own Procedure checks. So the flight report is as full as a job's. Some flights always run as full jobs:
  - one that would bring any unit within 10% of a hidden limit, or lies outside the table's range;
  - one that would cross a gate limit or a caution, or fire an alert in its own Procedure, if the table's figures were 5% worse;
  - one whose time and path meet an event that can hit a vehicle, such as lightning, debris, a meteoroid or a solar storm. The seed fixes these, so they can be looked up;
  - a new unit's first firing or flight, and one whose data would narrow a band by more than 1% of its width;
  - one the player has chosen to fly or supervise, one whose Procedure has a hold point, and one whose figures the Watch Bill reads.

  This is settled at the Commit, from these rules alone, so neither warp nor looking plays a part. If the table a flight needs is still being built at its Commit, `advance` returns `NeedsData` and the clock waits, so the choice never depends on the computer's speed either. A phase's totals enter the World only when it ends, and the interface doesn't say which way a flight was computed.
- **Opening a table-flown flight changes nothing** (game design 7.3). Its full job is run from the launch record (section 12), only to be shown.
  - Each reading of propellant, reactant, battery charge, wear and load is scaled by one constant factor, at most 5% from 1, so that it ends at the table's total. Each gate and Call shows the table's value. The World keeps the table's figures.
  - A table holds no traces, so the flight is tested on its totals and gate readings alone. If the opened job has a trace that leaves its band, the view marks it, live or in the Record, and works the mark out each time from the job and the band. Nothing is stored, nothing is alerted and the clock runs on.
  - Taking over is a logged command: the core computes the same job and factors itself, and the flight goes Live from exactly what was on the screen. The core does the same without the player one lead time before the flight plan meets a held vehicle.
  - After a logged change to anything in the launch record, a Rule included, or one that makes the Watch Bill read the flight, the full job goes on from those figures. From that moment its totals count and it stops the clock as section 12 says.
- **A flight nobody has opened shows its plan** while a job or a table computes a phase of it, whichever of the two it is: each gate and Call at its planned time, with planned figures marked as planned. Between phases it shows the agency's estimate, as any craft does. Its Manifest entry says "on plan" throughout and, for a distant vehicle with no crew aboard, gives the age of the last report. Measured figures appear once its end is reported, or at once if an alert stops the clock. Coming close enough to see a flight in the outside view opens it. Which flights are open is a setting of the view and not part of the World.

## 12. Flight jobs and the Simulator

A **flight job** computes one powered or atmospheric phase of any flight running unattended (game design 7.3) on a copy of the World. Between phases the craft coasts in the campaign. When the player leaves a flight they were flying, its job starts from that moment.

| Topic | Rule |
|---|---|
| Record | Launch time, vehicle with its design truth and hidden flaws, the settings of hardware surprises and navigation errors, site, payload, Procedure version, the belief and the bands it was launched with, seed, static data hash, and the objects its plan will meet. With a crew aboard also the recovery ships with their orders, and the texts that can bring it home ([section 15](#15-compute-budget)) |
| Unplanned meetings | If a finished timeline passes within joining distance of another object, that is added and the job reruns |
| Running early | The timeline depends only on the record. If that has changed at launch, the job reruns while the clock waits |
| Playback | The World and its hash hold the record and what has happened by the clock. Events, wear, debris and used stores enter the tables only then |
| Ownership | Until it ends, the job owns every object it has joined. A station it docks with takes its state from the timeline |
| Change after launch | A change to anything in the record is appended to it with its time. The job reruns from the last kept state before then while the clock waits |
| End | The pieces join the campaign once each can coast, has settled or is destroyed. At three times the planned simulated duration the player is alerted instead |
| Kept states | Every 10 simulated seconds, for flights in progress and the next eight, about 50 MB each (estimate). A save holds the record, the timeline and the last kept state |
| Taking the seat | The last kept state is run forward to the clock, and the flight goes Live in the campaign. This also happens one lead time before meeting a held vehicle |
| Trouble ahead | The job knows how the flight ends, and that must never show. The job stops the clock only for what the vehicle's own instruments show (foundations, section 4.4): a caution, a newly detected failure, a gate that ends in its `else`, a way home that is lost, or a reading outside the band that holds the whole trace on 99% of healthy flights. The clock stops at that moment and never earlier. `alert flight`, the Watch Bill and the three fixed stops on a crewed vehicle stop it as on any other flight ([05](05-procedures-and-mods.md), section 7). With no crew aboard, the moment is when the signal reaches the Console that commands the vehicle. A failure that gives no warning stops the clock when it happens, and a fault nobody has detected yet doesn't stop it. The test is the same for every flight, so about one healthy flight in a hundred stops the clock for nothing. Until the stop, a flight nobody has opened shows its plan (section 11), and an opened one shows what the instruments read up to the clock and nothing from beyond it |

**The Simulator** uses a World built from belief, by code that can't reach the truth tables. Design truth and hidden flaws are drawn from the agency's uncertainty with a new seed, so rehearsals vary (simulation document 15). A rehearsal can also start from a kept moment of a flight, for the player's replay from the Last Good Moment ([01](01-architecture.md), section 4). The campaign clock waits while the player is in the Simulator (game design 5.8).

**The schedule** ([design of Sites](../design/sites/01-the-schedule.md)). The World keeps the entries, the line at each Site and the booked jobs. It begins a job or a count by itself, at the first grid time at which the rules allow it. That is no command from outside, so the log doesn't hold it and a replay does it again ([04](04-saves-and-replay.md), section 2). Dates aren't kept. One function works them out by playing the same rules ahead on a copy, without physics, and it never looks at a flight job that has run early, so no date gives away how a flight ends. The World holds an entry whose window can't be met by the same function, so a change to it can alter results ([07](07-testing-and-build.md), section 3).

From release 1 on several tests of one entry can be got ready at once, each on a place of its own, while others are under way ([1.4](../design/sites/01-the-schedule.md#14-the-states)). The World then keeps a state and booked jobs for each of them.

**People** ([design of Sites, 5.3](../design/sites/05-people-and-work.md#53-when-the-number-changes)). How long a job takes hangs on how many people the agency has. When that number or the shares of the crews change, each job that runs keeps the part of it that is done, and the rest is worked out by the new number. The World adds to that part only at such a change, or when the job is struck, and never at a step, so neither the length of a step nor a save moves the end of a job. The function that works out dates never counts on a promise that is still open.

## 13. Views and predicted paths

After `advance` returns, `publish` builds an immutable `View` and `Seen` from committed state. `Seen` holds the true segments of each object near the seat or Console in use ([01](01-architecture.md), section 4) since the previous view and none past the clock, so the shell can evaluate any moment between. `View` holds only estimates, with their age, and predicted paths. Future paths on the map come from predictions, never from look-ahead.

**A predicted path** starts from the agency's estimate of the craft, not from its true state, and flies the planned burns through the same gravity code as the real craft. It runs on background threads from a copy, so it can't change the World, and a newer request cancels it. Its **band** is the spread of about 26 such paths with different errors.

| Step | Target on one core | Basis |
|---|---|---|
| Path of a lunar transfer, redrawn while the player drags a burn | 50 ms | About 4 million operations, counted for `sim-orbit`; not timed |
| Its band | 250 ms. A quick approximate band follows the drag | 26 paths sharing their steps |
| Low lunar orbit, about ten times the work | 50 ms with coarser gravity during the drag, full gravity on release | The Moon's uneven pull |
| Chart of transfer windows, about 20,000 simple solutions | Fills while the player watches; the one they pick is refined in full gravity within 1 s | The simulation team's estimate |

**A correction burn in a Procedure** ([05](05-procedures-and-mods.md), section 4) solves for its aim inside the core, as part of the simulation, so it repeats exactly. The simulation team counts up to 120 million operations, 50 to 120 ms, for ten rounds, and expects half that.

A path shown at full quality is exactly what the core computes for that estimate and plan, so a saved plan redraws the same on every machine.

## 14. Determinism rules

| Rule | Enforcement |
|---|---|
| No clock, files, network, threads or platform math in models | Every crate of the core, so foundations, physics and campaign, must also build for `x86_64-unknown-none`, a target without Rust's standard library (`cargo xtask bare`). `helio-math` takes `sqrt` from the processor, which rounds it correctly |
| No fused multiply-add, built-in `min`, `max` or `clamp`, `HashMap` or `HashSet` | Banned in the same crates by Clippy, Rust's lint tool, with the list in `clippy.toml` (`cargo xtask banned`). No line in the code can lift the ban. `clamp` gives the same everywhere, but it stops the game when its limits are crossed. `helio_math` has a `min`, `max` and `clamp` that do neither. `libm::fma` is fine as well, because it rounds once and gives the same bits everywhere, on a processor without the instruction too. For whole numbers the built-in ones are fine, and a crate's own tests may use all of it |
| No code that a check can't see | A crate of the core may ask only for `test` or `debug_assertions`, each alone, in `cfg`, and for `test` in `cfg_attr`. Its code starts at `src/lib.rs` and takes in more with `mod` alone, so without `include!`, `#[path]` or a `[lib]` in its manifest. Nothing else there is called `cfg`, `cfg_attr`, `cfg_select` or `include`, and inside brackets or a macro's arguments nothing is called `path` before a `=`. Only `helio-core` has a build script, for the version of the core (`cargo xtask lints`). Code for one system, for one kind of build, for all but Clippy or from another place would pass the two rules above unread |
| Other people's code | Approved by hand and pinned. The only library we expect in a physics crate is the geometry library in `sim-surface`. If it needs the standard library, that crate is exempt from the first rule. The crates that depend on it would then fail that rule with it, so the change that brings the library also has to say how they are tested. Contact has its own scenario in the [processor tests](07-testing-and-build.md) |
| Fixed summation order | Parallel tasks write to numbered slots; one thread adds them |
| No mixing of units, frames, truth and belief | Distinct types; frame ids compared in test builds |

## 15. Compute budget

**Vehicle cost has a limit and a goal.** The limit is four Live vehicles in one core at 1x, which leaves 2.25 ms per vehicle and step after overhead (2%) and contact (8%, what four landers cost with a ready-made library; by its operation count our own model needs about 1%). The goal is 250 µs, because delegated flights run the same code. Neither is proven, but the evidence is good. A simplified 500-part stand-in took 10 µs on a container core. The simulation documents count about 4 million operations per simulated second for a vehicle in flight and budget 10 million ([15](../simulation/15-prediction-and-explanation.md), section 6), which at a billion useful operations a second is 40 to 100 µs a step. These are averages over a flight. A powered landing peaks near 15 million a second (150 µs a step), and solving its guidance at ignition adds about 1 ms a step for half a second. Both are inside the limit.

**100 craft at 100,000x, nobody Live** (a year passes in 316 s):

| Work | Arithmetic | Container cores |
|---|---|---|
| 40 craft in low Earth orbit | 40 × 18 million operations a second (counted for `sim-orbit`), at about one billion a second per core (our measured gravity rate) | 0.72 |
| 60 craft in cruise or high orbits | Under 1 million operations a second each | 0.06 or less |
| Radiation dose for the 40, which are inside Earth's belts | 60 s steps of 6,000 operations (simulation document 08) | 0.40 |
| Heat for the 40 | One repeating-orbit solution every 3 days, at most 11 million operations (06) | 0.17 |
| Navigation for the 40 | 1,000 operations a simulated minute (05) | 0.07 |
| Events, 4,950 pairs of craft | Measured on invented orbits | 0.05 |
| Regimes, ledgers, commits | Estimate | 0.05 |
| **Total** | | **about 1.5** |

The table is the worst case. An uncrewed craft that has kept its orbit for 60 days takes its dose from Campaign's orbit table instead, solar particle events excepted, which removes most of the radiation line for a settled fleet. The simulation team checked that table to 0.2% over 180 days; at 30 days it is 1.1% off, so the 60 days can't be shortened.

**The Moon is the expensive place.** Its uneven gravity makes a craft in low lunar orbit cost about 230 million operations a second at 100,000x, a quarter of a core each. More than a few of them slow the clock. Averaged orbits are the way past that.

**Flight jobs come on top**, on all but three performance cores, and at least one. At the goal, one core computes 40 vehicle-seconds per second. For release III we assume 20 flights a year of 2,400 vehicle-seconds; release I has one.

| Background cores | Warp at the goal | Warp at the limit |
|---|---|---|
| 1 (four-core machine) | 26,000x | 2,900x |
| 4 (seven cores; eight with the fleet above, which needs about 1.5 at this speed) | 105,000x | 12,000x |

**Predicted bands on the Bench** use the same background cores. A quick set of simplified runs takes milliseconds and shows at once. The full set, 48 complete ascents, is about 259 core-seconds by the simulation team's count (document 15, section 6): half a minute on eight background cores, over four minutes on one. The number that sets the band's width comes from one large matrix product, 77 billion operations by their count, which took 7.5 s on one container core in our test, without fused multiply-add. All of this is stopped and restarted when the player edits, and flight jobs that are due come first.

A band that is only drawn may arrive at any time. The band a flight is judged against is a different thing: it is fixed at the Commit and saved ([04](04-saves-and-replay.md), section 3). The core updates it from readings at fixed times, spread over many steps by the rule in section 10.

**The way home** of a crewed flight ([design of the Crew, 4.3](../design/crew/04-the-way-home.md#43-which-one-is-shown)) can end a gate, though never one that leads home, and it can raise an alert. So the World asks for it itself, at the grid times that follow from 4.3, and the answer is part of its state and the same on every computer. It starts from the agency's estimate and takes the plan's own return first, then the others from the earliest start on, up to the first one that counts. The clock waits until the answer is there. For each return it asks in this order:

- **The cheap questions:** has no part failed that it needs, do wear and dose allow it, do the cabin's clocks last until the splashdown, and can a ship be there in time? One quick run (document 15, PRE-M4) with every input at its mean gives time and place. Half a day has 720 starts for each text, and most of them end here.
- **The path,** by quick runs, about 26 for a band. They judge the propellant, and the cheap questions once more in the worst case. We estimate 40 ms of one core.
- **The load, the landing and the shield,** which need full runs. At the cost that simulation document 04 gives, 26 entries of 500 s take 20 to 40 s of one core. That is too much for every ten minutes of a flight, so a cheaper way is an open question below.

If none counts, the return that 4.5 of that design speaks of goes through all of these, because its sentence names what closes it in an order of its own. What the go gate costs, which asks for a way home from every later point of the plan, has to be measured.

**10,000,000x** (a year passes in 3.2 s) is for campaigns with few craft near planets. By the simulation team's counts an averaged low Earth orbit costs 0.012 core, an averaged low lunar one 0.65, and a base with ten events a day 0.12. A craft in a high orbit is still integrated and costs about 0.1; one in cruise, such as the Long Shot, under 0.001. The fleet above with 20 bases would need about 3 cores if its 60 distant craft are in cruise and 9 if all are in high orbits. When cores run short, the clock slows in proportion.

## 16. When something goes wrong

A crashed task, a NaN or infinity, and 1,000 events from one object at one time are faults. The World stays at the last commit. What the core finds itself it reports: the clock stops one lead time before the bad number, wherever that was found, so the World never holds it, and from then on `advance` returns `Fault` with the time and the object. A crash is a panic. The driver catches it, throws that Runner away and makes the last commit again from the last snapshot and the commands since. Either way the game pauses, writes a report with the last snapshot and the commands since, and offers the last Commit Gate or autosave. A fault in a flight job ends only that job, and the player is alerted at launch.

Rejected: replacing a bad number with zero, which invents physics.

## Acceptance checks

"One hash" means the World's hash at equal clock is the same in every case listed.

| Id | First due | Check |
|---|---|---|
| RUN-01 | Stand | Random `advance` intervals from 10 ms to 1 day, and `passes` cut tenfold: one hash |
| RUN-02 | Probe; content change at Stand | `look_ahead` of zero, 1 and 30 days, also with a content change mid-flight: one hash |
| RUN-03 | Stand | 1, 4 and 16 threads with shuffled tasks: one hash |
| RUN-04 | Stand | A log applied all at once, or each command at the last moment: one hash |
| RUN-05 | Seat, Orbit | Mercury-Redstone 3, later a one-day low orbit and return, meet foundations section 4.3 on 20 seeded random warp schedules |
| RUN-06 | Docking prototype | A docking from equal scene coordinates at 120 AU, 1,000 AU and in empty space follows one relative path within 0.1 mm |
| RUN-07 | Seat | A capsule lighter than 12 other pieces stays a full vehicle |
| RUN-08 | Seat; docking at its prototype | Staging, breakup, docking and 1,000 frame changes conserve mass, momentum and energy (with booked heat) to one part in 10⁹ |
| RUN-09 | Probe | Known events are found within 1 µs, including two crossings in one step and a grazing pass |
| RUN-10 | Orbit | At 1x with one vehicle landing Live, 100 other craft stay in Coast |
| RUN-11 | Handover | A flight run as a job (early, late or paused at random) and watched Live gives the same events, ids, wear and end state |
| RUN-12 | Handover | A changed input before launch causes one rerun. A target moved during playback, with the job finished early or late: one hash |
| RUN-13 | Seat | Changing hidden truth leaves a rehearsal's hash unchanged |
| RUN-14 | Handover | Taking over at 100 random times gives exactly the job's state. Until it is opened, its end is reported or an alert stops the clock, a phase computed by a job publishes only its plan |
| RUN-15 | Stand | Each banned function and type, and `extern crate std`, fails the build |
| RUN-16 | Stand | A forced crash or NaN leaves the last commit's hash, and the report reproduces the fault |
| RUN-17 | Release III | Four 500-part, 33-engine vehicles in contact use under one core at 1x on the [reference machine](08-platforms-and-performance.md) |
| RUN-18 | Seat; playback at Handover; docking at its prototype | Copying or saving at 100 random moments of a landing, docking or playback: one hash |
| RUN-19 | Seat | A missing terrain tile under a leg returns `NeedsData`, and the final hash is unchanged |
| RUN-20 | Seat | A 33-engine cutoff, and nine bolts firing at nine ticks of one step, cause no fault. 33 cutoffs at 33 different ticks of one step end within 1 mm/s of the same cutoffs computed with 33 splits |
| RUN-21 | Handover | Building a view changes no hash. Changing a job's timeline after the clock changes no view before the stop. A crewed job with a slow leak and no earlier caution stops when its first reading leaves the 99% band of section 12. An uncrewed job whose engine fails without warning stops when that signal reaches the Console, and warp doesn't drop before |
| RUN-22 | Orbit | With the estimate set equal to the truth, a predicted lunar transfer and the coasting craft that then flies it end within the foundations' section 4.3 tolerances. Predicting changes no hash |
| RUN-23 | Orbit | A lunar transfer path redraws within 50 ms and its band within 250 ms on the reference machine |
| RUN-24 | Public build | With the Moon not landable, a soft touch and a hard hit with nobody aboard each leave one event that names the limit of the release, no cause chain for the touch, and no Inquiry for the soft one. A hard hit with a crew aboard has its causes in the flight, and a loss opens an Inquiry. Later commands to a craft with nobody aboard are refused. One with a crew takes them, a liftoff included, and what comes of them is physics. The planner and each gate had named the limit |
| RUN-25 | Orbit | While paused, moving a control and taking a seat send nothing, and a `Commit` answered at an open gate takes hold on resuming |
| RUN-26 | Release III | One table-flown flight is run unattended, then unattended and opened, then supervised from its Commit. The first two leave one hash, and the third agrees within 5% on propellant, wear and loads. Taken over at 100 random moments, it goes on from the figures on the screen, and replaying the log gives one hash |
| RUN-27 | Release III | 1,000 flights chosen for a table are also run in full. None breaks a gate limit, raises a caution, fires an alert of its own Procedure or fails, and every total and gate reading is within 5% of the table's and within 1% on average. Each Call is too, or, if it names a time or a place, within the band shown at the Commit. While unopened, a job flight and a table flight publish views with the same fields filled |

## Open questions

| Question | Who decides |
|---|---|
| What opening a table-flown flight shows during the minute or so that its full job takes | Interface lead, with us, before release III |
| How the load, the landing and the shield of a way home are judged every ten minutes of a crewed flight without 20 s of work each time. A table for each vehicle and text over the speed and the angle of the entry is one way. It must give the figures that the planner shows | Whoever builds the way home, with us and the simulation team |
| How close is "close" for a background satellite to become a full craft, so that one launch to low orbit doesn't wake the whole fleet | `sim-orbit` owner, with us |

## Sources

- [Rust's floating-point rules](https://raw.githubusercontent.com/rust-lang/rfcs/master/text/3514-float-semantics.md)
- Principia's [polynomial trajectories](https://raw.githubusercontent.com/mockingbirdnest/Principia/master/physics/continuous_trajectory_body.hpp) and [integrators](https://raw.githubusercontent.com/mockingbirdnest/Principia/master/ksp_plugin/integrators.cpp)
- One rigid body per vehicle, shown by KSP's creator on [small model aircraft](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2107090&count=60&maxlength=0)
