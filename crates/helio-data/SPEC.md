# helio-data

What never changes while a campaign runs: the planets, the ground and the definitions, with one fingerprint of all of it.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 4.

**Rules**
- The fingerprint covers what the data is, and not which tiles are in memory.
- New content makes a new `StaticData`, which the logged command `AdoptContent` adopts. The core refuses to go on with other data than its World was made with.
