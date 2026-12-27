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
- An event is told when the clock has passed it, and never before.
- The lead time is 60 s. Warp stops that long before an impact, or at the next grid time if the impact is found later than that. It stops once for each impact.
- A craft whose numbers aren't finite is a fault (docs/tech/02, section 16). The clock stops one lead time before, wherever that was found, and `advance` returns `Progress::Fault` from then on. This result is ours: docs/tech/01 has none for it.
- A command that comes to a craft that no longer exists, or names a body that isn't there, is refused with an event.

**Left out**, because one coasting craft doesn't need it: `Executor` and `NeedsData` (nothing runs in parallel or is loaded), `publish`, `rehearsal`, `what_if`, scenes, pairs, and all regimes but Coast. `allow_campaign` is kept in the World and used by nothing yet.
