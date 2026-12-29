# helio-command

What a player can ask of the simulation, and what it reports back. A foundation of the core: `no_std`, no logic.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 4, and [docs/tech/02](../../docs/tech/02-simulation-runtime.md).

**Rules**
- A command carries its source and that source's own running number, so a replay gives the same run.
- Every refusal says why in a sentence the interface can show.
- A channel has an address, `ChannelId`. A Console names what it switches by that address alone. `Throw` carries this order until the simulation has two-way channels.
- Drawing and sound may not depend on this crate.
