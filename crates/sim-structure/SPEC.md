# sim-structure

What holds: the mass of tanks and frames, the loads on them, the shocks of a closing valve or a hard start, and what breaks first.

**Governed by** [structures and mass](../../docs/simulation/03-structures-and-mass.md), [docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md), section 4.

**Rules**
- `ask` answers for every model by its id, with the names of docs/tech/10.
- It depends on foundations and never on another physics crate. `helio-sched` carries numbers from one to the next.
- Mathematics only through `helio-math`, and `no_std`.

**Built by** `stand/structure`. Until then its functions are there with their types and panic when they are called.
