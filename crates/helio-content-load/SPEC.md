# helio-content-load

Reads content packs, blocks and drafts from TOML, and writes drafts.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md), sections 7.1 to 7.4.

**Rules**
- Everything that is wrong comes back at once, each with file, line and field, so that the author of a file can mend it.
- A draft that was written and read again is the same draft.
- It is the only crate that reads these files. `helio-content` holds what comes out.

**Built by** `stand/content`. Until then its functions are there with their types and panic when they are called.
