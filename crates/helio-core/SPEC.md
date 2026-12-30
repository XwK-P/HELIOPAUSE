# helio-core

The interface between the simulation and the programs that show it. A core crate: `no_std` with `alloc`.

**Governing documents:** `docs/tech/01-architecture.md` section 4 and `docs/tech/02-simulation-runtime.md`. The test sequence follows the simulation team's `missions/first-static-firing.md` section 1, and the spoken lines follow the direction's `scenes/night-engine-firing.md` section 5.5.

## The whole game and the night engine

`campaign` is the front of the whole game's core: `Runner`, `World`, `Command`, `View`, `Seen` and what else a program needs of it. Everything below, and every other name at the head of the crate, is the night engine's. `stand/game` brings that to an end.

`VERSION` is the core version: a fingerprint of the source of every crate that the core is built from, of `Cargo.lock` and of the compiler (`build.rs`). A test fired again from its commands gives the same bits only in the same version. Content isn't in it, because that has a fingerprint of its own.

## What it does

A program makes a `Runner` from a `World`, sends stamped commands with `apply`, moves the clock with `advance` and reads the result with `publish`. `publish` gives two things: `View`, which is instruments with sensor bias and noise and is all that a player's interface may read, and `Seen`, the true state for drawing and sound. `rated_exhaust` gives the steady exhaust once, for programs that prepare from it.

## Promises

- How time is split between calls to `advance` changes nothing, bit for bit. The clock stands on a 10 ms grid.
- `fork` is exact, and `hash` covers every field of the World.
- A malformed command is returned to its sender. A well-formed command that the stand cannot obey becomes a `Refused` event with a reason.

## The sequence

Times are seconds from the ignition command.

| Time | What happens |
|---|---|
| −10 | Count starts. The oxygen vent is open and white with vapor |
| −8 | "Recorders on." |
| −5 | Deflector water on, 180 kg/s after 2.5 s |
| −3 | Oxygen vent closes, tanks pressurized |
| 0 | Igniter, and the engine's start command |
| 0.30, 0.31 | Main valves open; first flame, "Ignition." |
| 1.07 | "Mainstage." |
| 14, or as planned | Cutoff, "Shutdown." |
| +3.2 | Main valves shut. Leftover alcohol burns at the nozzle lip |
| +6 | Result, spoken |
| +6.5 to +8.5 | Nitrogen purge |
| +10 | Water off |
| +12 | Safe |

"Shutdown." is spoken at the cutoff command. The direction asks for it both when the valves close and as the jet collapses, and those are now 3.2 s apart.

## Tests

`cargo test -p helio-core`. `tests/first_static_firing.rs` holds the page's targets FIR-V7, V8, V14 and V15 with its tolerances. `tests/runner.rs` holds the promises above.
