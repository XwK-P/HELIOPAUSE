# helio-world

The committed state of the world: what is saved, copied and hashed. Today that is one test stand with its engine, tanks and site air.

**Governed by** [docs/tech/02](../../docs/tech/02-simulation-runtime.md), section 2.

**Rules**
- Ordered containers only, and a digest over every field, so two runs can be compared by one number.
- No clocks, files or threads.
