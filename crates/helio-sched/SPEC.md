# helio-sched

Moves the campaign clock: which object is computed how far, and when what is known becomes state.

**Governed by** [docs/tech/02](../../docs/tech/02-simulation-runtime.md), sections 5 to 7, and the interface in [docs/tech/01](../../docs/tech/01-architecture.md), section 4, whose names it uses.

**Use:** `Runner::new(world)`, `apply` a stamped command, `advance` the clock, `take_history` for the events, `world` to save it.

**One pass of `advance`** carries out the commands that are due, computes whole steps of each craft past the search horizon, finds the next time at which something must happen, and writes the state up to then into the World. The next time is the earliest of
- the time asked for, or the end of the known sky;
- the next command;
- a stop ahead of an impact;
- the time up to which events have been searched for, less the longest lead time.

**Rules**
- How the time is split into calls, `Effort::passes` and `Effort::look_ahead` change nothing in the World or the history. Everything ahead of the clock can be worked out again: a Runner made anew from its World goes on in the same way.
- `look_ahead` has no limit but the end of the known sky. Each step ahead stays in memory until the clock has passed it: in low Earth orbit about 0.3 MB and 9 ms of work for a day. The caller keeps it small.
- An event is told when the clock has passed it, and never before. A copy made with `fork` starts with an empty batch, so what happened before is told once.
- The lead time is 60 s. Warp stops that long before an impact, or at the next grid time if the impact is found later than that. It stops once for each impact, so for a second one of the same time it stops again one grid time later. The first command that changes a craft's path has to clear `warned`, or the next impact comes without a stop.
- A craft whose numbers aren't finite is a fault (docs/tech/02, section 16). The clock stops one lead time before, wherever that was found, and `advance` returns `Progress::Fault` from then on. Commands due at that time go on waiting, so the World is that of the last commit.
- A command to a craft that isn't there when its time comes, or that names a body that isn't there, is refused with an event. `apply` can't tell, because then it would matter how early a command was sent.

**What is only a frame yet.** `publish`, `rehearsal`, `what_if`, `supply_band`, `Executor` and the `NeedsData` answer have their types and no content. `stand/wiring` builds them.

**Left out**, because one coasting craft doesn't need it: the fault of 1,000 events at one time, stops ahead of a closest approach or a change of sphere, scenes, pairs, and all regimes but Coast. Warp stops on the true path here. In the game it stops on what the agency can know by then (docs/tech/02, sections 7 and 12). `allow_campaign` is kept in the World and used by nothing yet.
