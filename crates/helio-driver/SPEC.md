# helio-driver

Runs the core for the programs that show it: real time in, 10 ms steps out, commands stamped for the next step.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md) sections 3 to 5.

- `Driver` holds the one running world. `advance(dt)` moves it, `send` hands it a command, `view` and `seen` say what may be shown and drawn.
- `skip_into_test` runs a test up to a moment of its clock without showing it, for takes.
- `rehearse` fires engines the agency might have, ahead of time, to predict the pressure and its spread.

**Rules**
- The number of frames a second never changes what happens. A test holds this.
- After a pause of more than a quarter of a second, the clock goes on from there and doesn't catch up.

**Not here yet:** its own thread, warp, more than one rehearsal at a time.
