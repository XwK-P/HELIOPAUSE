# helio-shape

Geometry made by code: plain arrays of points and triangles, no graphics.

- `article` makes the shape of a part out of its design, for the picture and for the drawing on the Bench. `console` lays out a Console in whole cells and carries out what the player changes in it. **Built by** `stand/shapes`.
- The rest builds the test stand at night: engine, tower, deflector, tanks, piping, lamps, vehicles and desert, about 400,000 triangles in a tenth of a second.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md), section 2, and the scene's [direction sheet](../../docs/direction/scenes/night-engine-firing.md).

**Axes:** meters, y up, the origin on the ground below the nozzle. The deflector turns the exhaust toward +x. The cameras stand on the +z side.

**Rules**
- The same design gives the same shape, and the same channels, window and text size the same Console, on every machine.
- A Console that has no room is given closer, with its banks folded, or as one list. Nothing is left out in silence: `without_instrument` names it.
- `StandLayout` holds every position that two parts share. Drawing, steam and sound read it, so tell them before changing one.
- The same layout and engine shape give the same stand on every machine: mathematics only through `helio-math`, `no_std`.
- `Mesh::reflected` counts the triangles at the front of the list that the wet ground mirrors. Small parts stay out of it.
- No part hides the free jet from camera A (`tests/scene.rs`), and lamps give 20 to 50 lux where people work, but 18.5 on the lowest steps of the stair (`tests/light.rs`). From the bunker one looks out through a slit 0.10 m high (`tests/scene.rs`). Its glass isn't drawn.
