# sim-atmosphere

The air around a body: pressure, density, temperature and the speed of sound at a height, the wind and its gusts, and the forces on a shape in a flow.

**Governed by** [the air](../../docs/simulation/04-aerodynamics-atmospheres-entry.md), [docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md), section 4.

**Rules**
- `ask` answers for every model by its id, with the names of docs/tech/10.
- It depends on foundations and never on another physics crate. `helio-sched` carries numbers from one to the next.
- Mathematics only through `helio-math`, and `no_std`.

**Built by** `stand/air`. Until then its functions are there with their types and panic when they are called.
