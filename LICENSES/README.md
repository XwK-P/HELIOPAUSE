# Licenses

Copyright (C) 2026 XwK-P and the HELIOPAUSE contributors.

| What | License | Text |
|---|---|---|
| Code: everything that isn't listed below, including the scripts and tables that belong to it | GNU General Public License, version 3 or (at your option) any later version, with the additional permission below | [LICENSE](../LICENSE) |
| Art, sound, and written documents, including everything under `docs/` except its scripts, and the game's content under `packs/` | Creative Commons Attribution-ShareAlike 4.0 International | [CC-BY-SA-4.0.txt](CC-BY-SA-4.0.txt) |
| Material made by others | Its own terms, listed below or in the `licenses.toml` beside it | |

The program is distributed in the hope that it will be useful, but without any warranty, not even the implied warranty of merchantability or fitness for a particular purpose. The license text has the details.

## Additional permission for Steam's library

This is an additional permission under section 7 of the GNU General Public License, version 3:

> If you modify this Program, or any covered work, by linking or combining it with the Steamworks SDK (or a modified version of that library), containing parts covered by the terms of the Valve Corporation Steamworks SDK Access Agreement, the licensors of this Program grant you additional permission to convey the resulting work.

The game doesn't use Steam's library today. The permission is here so that it can.

## Material made by others

| Files | Whose | Terms |
|---|---|---|
| The photographs under `docs/direction/reference/`, listed one by one in [its README](../docs/direction/reference/README.md) | NASA | Not under our license. NASA's pictures are generally not subject to copyright in the United States. Credit NASA, and don't suggest that it endorses you ([NASA's guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/)) |
| The typefaces B612 and Barlow in `crates/helio-ui/fonts/` | The B612 Project Authors; The Barlow Project Authors | SIL Open Font License 1.1, in the `-OFL.txt` files beside them |
| The film curve in `crates/helio-render/shaders/tone.wgsl`, which was shaped after one | Troy Sobotka's look AgX, in the [short form](https://iolite-engine.com/blog_posts/minimal_agx_implementation) by Missing Deadlines (Benjamin Wrensch) | MIT, in [MIT-minimal-agx.txt](MIT-minimal-agx.txt). It also covers the first versions of `output.wgsl` in our history, which held that code itself |

The libraries we use, with their licenses, are listed in [docs/decisions](../docs/decisions/README.md). Short quotations in the documents belong to their authors, who are named and linked beside them.
