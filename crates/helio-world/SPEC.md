# helio-world

The committed state of the world: what is saved, copied and hashed.

- `campaign::World` is that of the game: a clock, coasting craft among the planets, and what tests plant in it (`Planted`). `stand/wiring` adds the tables for what the agency owns, knows and does.
- `World` at the head of the crate is the test stand of the night engine, with its tanks and site air. `helio-core` runs it, until `stand/game` replaces it.

**Governed by** [docs/tech/02](../../docs/tech/02-simulation-runtime.md), sections 2 and 6, and [docs/tech/04](../../docs/tech/04-saves-and-replay.md), section 3, for the hash.

**Rules**
- Ordered containers only. No clocks, files or threads.
- Every struct of the campaign is declared with `helio_math::state!`, which marks each field as `saved`, `label` or `cache`. An unmarked field doesn't compile, but a wrong mark does. The hash walks the saved ones by name. `any_change_of_state_changes_the_hash` has a line for each of them, and a new one needs its own.
- Each object has a hash of its own, and the World's goes over those. `object_hashes` names the object that differs.
- The World holds what is certain: a craft at its anchor, the start of the step that spans the clock. Steps ahead of the clock belong to the Runner.
- `waiting` holds commands that have not taken hold, because a saved campaign must carry them out, too.
- `Craft::truth` is where a craft really is. Only tools may ask for it.

**Ours, where the documents leave it open**
- `warned` belongs to the state: warp stops once ahead of an impact, and a saved campaign must not stop for the same one again.
- `HoldOrigin` exists for tests. It changes no force.
