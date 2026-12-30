# helio-terrain

How high the ground is. The core and the picture ask the same tiles, so a leg stands where the ground is drawn.

**Governed by** [docs/tech/03](../../docs/tech/03-rendering-and-planets.md), section 5.

**Rules**
- A height that isn't in memory is an error with the tile that has to come first, never a coarser height.
- A body without heights has its reference surface as its ground.

**Built by** `moon/terrain`. Until then no body has heights, and `height` gives 0.
