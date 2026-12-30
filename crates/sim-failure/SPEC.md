# sim-failure

What goes wrong: the condition and the wear of each unit, sensors that lie, limits that are crossed, and the draws that decide it.

**Governed by** [failures](../../docs/simulation/10-failures-and-reliability.md), [docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md), section 4.

**Rules**
- `ask` answers for every model by its id, with the names of docs/tech/10.
- It depends on foundations and never on another physics crate. `helio-sched` carries numbers from one to the next.
- Mathematics only through `helio-math`, and `no_std`.
- What is random comes from a stream named by campaign, unit and test, so a run played again fails the same way.

**Built by** `stand/failures`. Until then its functions are there with their types and panic when they are called.
