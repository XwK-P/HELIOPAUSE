# helio-save

The campaign file: it takes what leaves the core once a second, keeps whole Worlds, and gives back a World that goes on as if nothing had been.

**Governed by** [docs/tech/04](../../docs/tech/04-saves-and-replay.md).

**Rules**
- Nobody else opens the file.
- When `write` returns, a loss of power takes nothing of that second.
- A World is read back and compared before it counts as kept.
- Rows are counted from the start of the campaign. One that is there already is left alone.

**Built by** `stand/saves`. Until then its functions are there with their types and panic when they are called.
