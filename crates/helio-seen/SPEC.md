# helio-seen

The true state of the world, for drawing and sound only: `Seen` is one moment of it.

**Governed by** [docs/tech/03](../../docs/tech/03-rendering-and-planets.md), section 2.

**Rules**
- Instruments, Procedures and the interface must never depend on this crate. They read `helio-view`, where sensors drift and fail.
- Everything here is copied out once per frame. Nothing here can change the simulation.
