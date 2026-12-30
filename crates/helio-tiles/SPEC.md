# helio-tiles

Which tiles of the ground to load, and in what order. It draws nothing.

**Governed by** [docs/tech/03](../../docs/tech/03-rendering-and-planets.md), sections 5 and 6.

**Rules**
- It sees the two view crates and never the core or a command, so what is loaded can't depend on what only the core knows.

**Built by** `seat/planet`. It is empty until then.
