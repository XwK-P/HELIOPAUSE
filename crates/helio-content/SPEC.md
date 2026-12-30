# helio-content

Typed definitions: families, blocks, vehicles, Sites, materials, bodies, texts, and the closed lists that the guided steps read. It opens no file.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md), section 7, [the guided steps](../../docs/design/teaching/02-guided-steps.md).

**Rules**
- What a pack can say has a type here, and nothing else has. `helio-content-load` fills it.
- A value of a design is a whole number of steps or a name (`Chosen`), so a design has one hash on every machine.
- `Texts::say` alone turns a `Phrase` into words, with units and digits.
- `Happens`, `Holds`, `acts` and `bracket` are frozen: a file of steps names these and no others.
- The Console of a draft (`Draft::console`) is no part of any hash.

**Built by** `stand/content`. Until then its functions are there with their types and panic when they are called.
