# The shapes of the parts, and the Console's layout

These tests judge `crates/helio-shape` for The Stand: what physics needs of a part, its triangles at five levels, the drawing on the Bench, what stands painted on a part, and where everything on the Console stands. The tests of the Console itself, of the Bench's page and of the Why page follow in the same folder.

```
cargo xtask conform CON-02 PAC-17
cargo test --package conformance-stand-console --test shapes drawing
cargo xtask conform --slow CON-03
```

The first judges two checks by the register. The second runs the tests of one file and shows what they print. The third builds 2,800 parts at five levels each, which takes a few minutes, so `cargo xtask verify` leaves it out and the merge job runs it. The rows are in [`../register/stand-console`](../register/stand-console).

| File | Checks |
|---|---|
| `tests/shapes/integrals.rs` | CON-02 |
| `tests/shapes/surfaces.rs` | CON-04, and that shapes by hand are closed (CON-03) and lit from the right side |
| `tests/shapes/drawing.rs`, `nozzle.rs` | BEN-21, CON-07 |
| `tests/shapes/prints.rs` | CON-01, on one machine. Several are compared by [`same-bits`](../same-bits) |
| `tests/shapes/markings.rs` | ART-31, ART-34 |
| `tests/shapes/console.rs` | PAC-17, PAC-20 |
| `tests/shapes/changes.rs` | PAC-19, as far as `layout_console` and `change` decide it |
| [`../stand-console-extremes`](../stand-console-extremes) | CON-03, on the parts from the pack |

What a test compares with is worked out in `src/` from the documents alone: the profiles (`contour`), walls of the same thickness (`solid`, `outline`), and the steps of the Console (`console/steps`). Those steps are checked against `data/places.txt`, which `check_procedures.py rects` prints. When the document changes, print it again.

## What a builder has to know

**The conventions** are in [docs/tech/06](../../docs/tech/06-content-and-assets.md), section 2, "Where things lie". The tests take them word for word.

- **Every vertex counts.** `build_mesh` may give a vertex as often as it likes, but where triangles meet, the positions have to be the same numbers. The tests put corners together by their bits.
- **A body that is closed also faces outward:** its triangles turn counterclockwise seen from outside. Two bodies may touch or lie in each other.
- **A mesh is `f32`.** At the finest level the tolerance is 0.1 mm for the largest gap between surface and triangles, and rounding takes part of it far from the origin. So leave a little room.
- **A part without `detail` and `painted`** has nothing on its surface. The tests of surfaces and sizes build such parts. All of CON-03 has the detail of its family.
- **What is painted on a part** is the triangles of the material `Stencil`, at every level, and no texture. A patch behind a letter needs another material. It follows the triangles of its body at the same level: it lies on them or at most 1 mm outside, never behind them. Paint that follows the true surface fails at the coarser levels, where the triangles lie up to 20 cm from it. Strokes that are cut at the edges of those triangles pass at every level. `Mesh::stencil`, which the site is lettered with, puts them 1.5 mm out, and that is too far here. Paint may share corners with its body, but then it needs another material, or the tests take both for one body with holes. A digit is read as it is seen from the side to which it faces, level with it, with everything that stands before it. It stands upright on the part's side and reads from left to right, where an engine hangs with its exit down and a tank's x axis goes up. `painted = ["7"]` paints one 7 at least. If the number stands on two opposite sides of the part, the one that shows more ink counts. Three or more around it aren't told apart.
- **How large a digit has to be** follows from the size of the whole part, pumps and lines included: at least a thirtieth of its height, or a third of its width where that is less. Such a digit is there at the level that the renderer shows when it is 9 pixels high. The tests measure it in eighths of a pixel, so make it 2% larger than it has to be.
- **`fill`** begins at the lowest place that holds anything or above it, goes on from each height to a greater one, also in a piece that points down, ends with the full part, and has at least one height between that is neither empty nor full. Every entry is exact.
- **`stations`** may lie anywhere on the part. A test only judges those that cut one wall between its two ends, or two cylinders beside each other, and wants at least one. The second moments of a cut are about its middle, first the one along y.
- **Nothing that physics gets is NaN,** at no design that can exist. The Bench offers a tank without a barrel, whose wall has no volume and so no middle by a division.
- **The angles of a bell** go with the logarithm of its area ratio between the values of PRP-M4. Two of the bells that are measured lie between them.
- **`is_real_mark`** gets the words as they stand on a part: a whole sentence too, and a name in small letters, in capitals, with hyphens or with its words glued together. `data/real-marks.txt` is a sample and no blocklist.
- **What the player changes** (procedures 5.8) is kept in the order in which it was done. `Moved.row` and `Moved.place` count from 1, as in the file, and `ChannelAnchor.row` from 0. The annunciators keep the order of 5.4 without the changes. A draft comes from a file, so `layout_console` has to stand an entry that `change` would never make: it does nothing.
- **A place on the Console is only asked by its name.** The order of `places` and of `folded` is free. Nothing may stand there twice.

**The family files** are judged through the shape that comes out of them. `base.liquid-engine` and `base.tank` need the parameters, all parts of the tables of docs/design/articles/03 (3.11) and 04 (4.10) by their names and metals, and the points to attach to at their places, which `Physical` gives in the frame of the whole part. `outlet-too-wide` compares the parameter `outlet_diameter` with half the `diameter`, and `ShapeDef` only has the pieces: the `line` and the domes. `data/finch.family.toml` has to be read as well. It asks for `throat_diameter > 0.24 m`, and 0.24 m itself is 2,400 steps of 0.1 mm. 2,400 × 0.0001 comes out a little larger, so the count of the steps has to give the number that the decimal gives.

**Not built yet** is no failure: a test that ends with `unimplemented!` counts as "not met yet".

## What the tests don't notice

Whoever reviews the code reads it for these.

- **`uv`, `seed`, `wire` and `material`** of a mesh, and `reflected`. Of a normal only the length is measured, and that it doesn't point behind its triangle. A part all of concrete passes.
- **The surfaces and the volume of a flange, a plate and a bracket,** and the way of the pipes of an engine. They are only built, closed and compared with themselves.
- **`collision`.** A part without any passes, and nobody measures the 1 cm of a hollow one.
- **An opening.** None is in any list, because no document says how it names the piece that it is in.
- **A wall that is thicker than the bend at a throat is wide,** 0.382 throat radii. The document says what it is there, and the smallest engines have one, but only that it closes is tested.
- **Small errors in the physics of anything but a wall of one stretch.** The volume, middle and moments of a bell, a chamber, a solid and a pipe are compared with the triangles, to 1%. What a bell or a chamber holds, the areas of all these, and a cut through them have no test. CON-02 names four shapes.
- **Masses of what a joint trims.** Nothing asks whether a volume is counted twice where two pieces meet.
- **What a part of the tables looks like,** and how large it is, but for the two walls of an engine and the skin of a tank. Nor the axis and the diameter of a point to attach to.
- **Whether a coarser level leaves out** what docs/tech/06, section 2, says it does. CON-04 only sees that nothing is missing at the two finest, that the count never rises, and that the last level has few triangles left.
- **Seams, welds, bolts and soot.** That they are there, and look right, is for the eye.
- **How long it takes.** 100 ms for an Article is measured by nobody here.
- **Between the ends, a wall that is up to 0.1 mm too thick or too thin.** BEN-21 measures it at both ends and where its two sides are closest.
- **A digit that is high enough and hard to read,** because its strokes are thin or its ground has the same color. The test knows only where paint is. That digits differ, that a 7 is heavier above and a 3 on the right, and which side of a 9 and a 2 has the ink, are rough measures. At the two finest levels all ten digits are looked at on two parts by hand alone, one engine and one tank.
- **A number of several digits** beyond two. The heights are those of one digit, and nobody asks whether four of them still fit beside each other.
- **What a word on a part says,** marks that only look like a real one, and a blocklist that has the names of the sample and no others.
- **The Console:** anything that scrolls (step 10, and a bank one step closer that is too high), the order of the faces one step closer, a control two steps closer, what stands there for a reading without a sensor, and the sentences for the player. Nor what happens to a control whose first answer the article doesn't have.
- **Of the player's changes:** an instrument that is moved twice, and a row that has lost its last instrument. The document doesn't say what happens to the numbers of the rows then. Nor what `change` answers for a reading without a sensor or for a strip of a channel that isn't there, and where an instrument goes whose entry names only a bank or only a row.
- **What is random in a run** only shows by chance: CON-01 asks for each part four times.
