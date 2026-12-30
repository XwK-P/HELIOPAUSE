# helio-procedure

Procedures: one text in two views, the checker, and the small machine that runs what it compiles.

**Governed by** [docs/tech/05](../../docs/tech/05-procedures-and-mods.md), [one text](../../docs/design/procedures/01-one-text.md).

**Rules**
- Both views edit one tree, and each has every line once and in the same order. `written` is the one way to write a text, and reading that gives the same tree.
- A run knows its vehicle or stand only through a `Host`, which `helio-sched` implements. So it can't read the truth.
- A step of 10 ms has a budget of 2,000 units, and 500 of them are kept for limits and the ending.
- `Hands` decides which orders reach a control that somebody has in the hand. The ending always gets through, and so does a verb.
- A run and the hands beside it are part of the World: everything that it remembers is hashed.

**Built by** `stand/procedures`. Until then its functions are there with their types and panic when they are called.
