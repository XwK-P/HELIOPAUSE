# Content and assets

HELIOPAUSE has no human artists, and the player sets the dimensions of every machine, so nothing can be modeled in advance. The game computes the shape of every Article, launch structure and console as it runs, from the text file that also gives the simulation its mass and connection points. Only fixed things (surface textures, rocks, typefaces) are made ahead of time, by scripts. Planets come from public science data, and a license list stops the build on any input with non-commercial, share-alike or unknown terms. AI services may make concept images and, after a trial, rocks and sound-effect layers, but not vehicles or music, and no language model runs in the game. Radio voices are openly synthetic, as the game design asks. Engine sound is computed from the simulation. Two purchases are needed, neither before the gate called The Seat: a lawyer's time and music. The license of a speech tool may be a third. No quotes exist.

Status: approved by Puyang, 2026-12-25

## 1. What is built first

Gates are those of [01-architecture.md](01-architecture.md); The Handover adds nothing here. Counts and sizes are our estimates.

| Gate | Geometry | Surface | Data | Sound and text |
|---|---|---|---|---|
| The Stand | Revolve, extrusion, shell, pipe, flange, plate, bracket, bevel, opening; one engine, tank, stand and console | 8 materials; welds, fasteners, stencils, soot | None | Engine synthesis; captions |
| The Seat | Capsule, truss, sweep, cockpit panels, the touch level | Ablator char | Coarse global Earth, two 1 m sites, stars, clouds: under 3 GB | Cabin layers; radio as captions |
| Orbit and return | Stiffened panels, insulation | About 40 materials; frost | Earth at 60 m | Phrase bank, music |
| Docking prototype | Docking interfaces | | | |
| First public build | | | The Moon and Jupiter at close detail, the other listed bodies at distant detail | |
| Later releases | Blankets | | Moon landing sites (II), Mars (IV) | Generator trial, public mod tools |

The files of the Stand (section 7) grow once, at the Seat, by what a vehicle that flies needs: `[given]`, `[loads]`, `if`, new kinds of joint and channel, values and passes of a vehicle, and jobs on one unit. Nothing at the Stand reads them.

## 2. One definition, many products

`helio-shape` is a core library that uses only `helio-math`: no GPU, files or clock. Rejected: meshes modeled offline, which cannot follow a parameter; a solid-modeling kernel such as OpenCascade, a large C++ dependency with no promise of identical results across platforms.

```rust
fn build_physical(def: &ShapeDef) -> Result<Physical, ShapeError>;
fn build_mesh(def: &ShapeDef, level: Level) -> Result<Mesh, ShapeError>;
fn layout_console(of: &ConsoleOf, rules: &ConsoleRules) -> ConsoleDef;
fn change(of: &ConsoleOf, asked: &Change) -> Result<Changes, NoChange>;

struct ShapeDef { /* the pieces of a part, every field a number by now */ }
struct Physical {                 // f64, SI, part frame
    elements: Vec<Element>,
    stations: Vec<Station>,       // along, section area, second moments, thickness
    collision: Vec<Vec<DVec3>>,   // the corners of each convex piece
    attach: Vec<AttachPoint>,     // stable id, kind, place, axis, diameter
}
struct Element {
    name: String, material: String,
    mass: f64, wall_volume: f64,
    fill: Vec<(f64, f64, DVec3)>,          // fill height, enclosed volume, centroid
    outer_area: f64, inner_area: f64,
    center: DVec3,
    second_moments: [f64; 6],              // of the wall, per unit density
}
```

- **Physics never depends on pictures.** The core calls `build_physical` synchronously when a block is committed; it has no level argument. Each piece brings its density. `sim-structure` adds fluids and owns the mass of a vehicle ([foundations](../simulation/00-foundations.md), section 6). Where a family's schema has the figure `dry_mass`, that figure is the mass: every element's share is scaled by one factor, so that they add up to it.
- **Meshes belong to the shell.** `build_mesh` runs on worker threads, cached by a hash of definition, parameters, level and library version. The old mesh shows until the new one is ready. Targets shared with [03-rendering-and-planets.md](03-rendering-and-planets.md), unmeasured: 100 ms per Article, 1 s per vehicle.
- **Integrals are exact**: closed-form or polygon integrals, never sampled from triangles. A shell has constant thickness along the surface normal.
- **No volume is counted twice.** There are no general boolean operations, only parametric openings (hatch, vent, window). Features meet at a declared joint that trims one to the other's surface: a bracket ends on the skin, truss members at the node fitting.
- **Hollow stays hollow.** A closed solid collides as one cylinder, cone or convex hull. A shell, nozzle, fairing, drogue or truss bay emits convex wall staves, enough to keep the inner gap within 1 cm (our target). The render mesh is never used.
- **Wear is visual.** The shader reads counters and noise keyed by serial number (section 8). Persistent scorch masks are deferred.

**Where things lie.** Two programs that follow these give the same numbers.

- **A part's x axis is its own:** from the throat to the exit of an engine, and upward in a tank. `along` of a station and the height of a filling are places on it.
- **`at` is the middle of the first end of a profile:** the throat of a bell, the injector's end of a chamber, the rim of a dome. From there the profile runs along `axis`. The points of a pipe are counted from `at` in the axes of the part, and `bend` is the radius of its middle line.
- **A profile is the inside of its wall.** The wall goes outward from it, which is why the documents on Articles say "inside" at every diameter. `offset` first moves the inside outward along its normal. Both ends of the wall are cut along the normal too. Where a wall is thicker than a bend of its profile is wide, as at a small throat, it is still all that lies outside the profile, between those two cuts and no farther from the profile than its thickness, so its outer side never crosses itself. The profile of a solid is its surface. A pipe with a thickness is `diameter` wide inside, and one without is a rod.
- **Each piece gives one element,** in the order of the pieces. An opening gives none: it is taken out of the piece that it is in.
- **The second moments of an element** are ∫x² dV and the like about its own middle, and not moments of inertia. Those of a station are ∫y² dA and ∫z² dA of a flat cut across the x axis, about the middle of the cut. Its thickness is that of the wall along its normal, and where the cut goes through several walls that of the one with the largest area. The two areas are those of the two faces of the wall, without its ends.
- **Every body of a mesh is closed by itself.** The corners of its triangles lie on the true surface, and where triangles meet, their corners are the same to the last bit. What is painted on it, such as a stencil or a seam, may be open. It follows the triangles of that body in the same level: it lies on them or at most 1 mm outside, never behind them.
- **What is written on a part stands upright on its side** and reads from left to right, the way the part itself stands: an engine hangs with its exit down, and a tank's x axis goes up. Its letters are triangles of the material `Stencil` at every level, and never part of a texture.
- **Every level shows something.** However small a part is, its largest piece is never left out.

**Levels of detail.** Each level tessellates the definition again; nothing is decimated. A round feature gets the finer of the chord tolerance (largest gap between surface and triangles) and the minimum side count. Values are estimates.

| Level | Chord tolerance | Minimum sides | Omits features under |
|---|---|---|---|
| Touch (console and cockpit parts) | 0.1 mm, about one 4K pixel at 0.2 m | 32 | Nothing |
| 0 | 2 mm | 24 | Nothing |
| 1 | 2 cm | 12 | 10 cm |
| 2 | 20 cm | 8 | 1 m |
| 3 | Shell of about 200 triangles per Article | | All but main bodies |

**How parameters reach geometry.**

1. Any field may be an expression: a string starting with `=`. The closed grammar has parameter names, material properties, numbers with units, `+ - * /`, whole powers, `sqrt`, `min` and `max`. `helio-content` checks units and evaluates expressions before `build_physical` runs. A field that takes an id may name a choice: `material = "= wall_material"`.
2. Profiles are built-in generators with named arguments: `bell` (throat and exit diameter, length percent), `chamber` (throat diameter, contraction ratio, length), `dome` (diameter, aspect: depth over radius), `ogive`, `cone`, `polyline`.
3. Wall thickness is always a field: a number, or an expression, which may name a parameter that was sized at the Bench ([section 7.3](#73-the-design-calculation)). Sizing ends there. `build_physical` takes the number as it stands, and in a running World `sim-structure` judges it against true loads and never changes it.

**Consoles.** `layout_console` takes a `ConsoleOf`: the parts of a stand or a whole vehicle in their banks, their channels, which of them the text moves first, and what the player has changed. It gives the place of everything in whole cells ([Procedures design](../design/procedures/05-the-console.md), sections 5.1 to 5.8). A channel is one commandable or measured quantity with an address such as `engine[3].chamber_pc`, shared with Commands and Procedures ([05-procedures-and-mods.md](05-procedures-and-mods.md)). The generator groups channels by system, picks an instrument by channel type (guarded switch, gauge, tape, annunciator), places by criticality, and folds identical units into one bank. Player edits are an overlay keyed by channel, kept with the draft or the vehicle and re-applied after regeneration; an edit whose channel has gone is reported. `change` carries out one edit or says why it isn't allowed. The lever of a switch shows the ordered position. The view changes it as soon as `apply` takes the command, and changes it back if the command is refused. What the craft itself reports is shown by the reading beside the switch.

## 3. Making generated hardware read as real

Detail follows how the part is made. Each rule is data in the family file, tuned against reference photographs.

- **Seams and fasteners.** A barrel is rings no taller than the family's stock plate width, each with a longitudinal seam; domes split into gores. Every flange and access panel gets a bolt circle at a pitch set by fastener diameter.
- **Insulation.** A declared tank layer (none, sprayed foam, internal, blanket) with thickness and material. It is an `Element`, so it has mass, and `sim-thermal` reads it for boil-off. Default: none for liquid oxygen, foam for liquid hydrogen. Bare cold tanks frost from wall temperature.
- **Stencils and soot.** Stencils print real data (serial number, propellant, hazard marks) at the actual ports. Soot follows the wear counters.

Small detail other than letters (section 2) comes from one texture atlas, placed as thin quads on the surface. Base materials tile at true physical scale in the part's own frame, using coordinates in meters that `helio-shape` generates along each profile and around each circumference; irregular shapes use three-axis projection in that frame. Rejected: a unique texture per part, which a parametric part cannot have; tiling in world space, which slides across a moving hull.

Each entry in the material library, one text file, holds render parameters and the density, allowable stress and optical properties the simulation reads. Agency, maker and family names are fictional and checked against a blocklist of real marks; NASA's insignia "are not in the public domain" ([NASA](https://www.nasa.gov/nasa-brand-center/merchandise-approvals/)).

## 4. Offline pipeline for fixed assets

Each fixed asset (detail atlas, material textures, stencil glyphs, ground clutter, icons) is made by a committed Python script.

- **Tools.** Blender 5.2 LTS through its `bpy` package, and build123d 0.15.0, both pinned. Blender is under the GPL, so nothing of it ships ([Blender](https://www.blender.org/about/license/)).
- **Geometry.** glTF 2.0 binary (`.glb`), meters, tangents, no embedded textures, no compression extension. Each level is a mesh named `name_lodN`, read by our loader.
- **Textures.** A `.glb` names materials from the material library, which points to standalone KTX2 files with mip levels. Compression is applied to the whole pack.

**Depends on the engine choice.** Bevy 0.20.1 loads KTX2 files, but its glTF loader lists `KHR_texture_basisu`, `EXT_meshopt_compression`, `KHR_mesh_quantization` and Draco as unsupported ([source](https://raw.githubusercontent.com/bevyengine/bevy/v0.20.1/crates/bevy_gltf/src/lib.rs)), hence this contract. Unreal would import the same files at build time.

## 5. Planet data and the license manifest

Drawing and streaming are in 03. The pipeline is scripted and resumable:

1. Fetch and verify checksums. Read at reduced resolution only from sources confirmed as cloud-optimized (Copernicus DEM, WorldCover); otherwise fetch whole files one at a time.
2. Convert heights to the reference ellipsoid. GLO-30 heights are, as we recall, above the EGM2008 geoid; confirm in its handbook.
3. Inside Sites, remove tree canopy and buildings using WorldCover classes, because GLO-30 is a surface model.
4. Merge by priority: GLO-30, GLO-90 where tiles are missing, GEBCO below sea level, then a sea surface.
5. Reproject to cube-sphere tiles, build the pyramid and encode. Heights are quantized to integers and stored losslessly, as 03 requires; color may be lossy.
6. Pack and write the manifest entry.

Sizes are our estimates from compression measured on a small, mountain-biased sample (plus or minus 40%), with lossy heights at 0.9 bits per pixel: Earth alone at 60 m about 16 GB; all bodies about 41 GB with Earth at 60 m and Mars at 100 m, or 80 GB with Earth at 30 m. Lossless heights measured 3.0 bits per pixel on rugged ground. At that rate everywhere, and at height steps of 2 m, Earth alone at 60 m is about 31 GB. Our target of 0.25 m steps could add about 20 GB ([08](08-platforms-and-performance.md), section 6).

Mars waits for release IV. The 5 m CTX mosaic is 5.6 TB of zip files without overviews, so it cannot be read in part. Working plan: the THEMIS infrared mosaic at 100 m globally, CTX zips for landing sites only.

```toml
[[asset]]
id       = "earth.height.glo30"
source   = "https://registry.opendata.aws/copernicus-dem/"
license  = "Copernicus-DEM"
class    = "attribution"      # public-domain | attribution | purchased | ours
origin   = "measured-data"    # procedural-code | human-made | ai-written | generated
use      = "terrain"          # texture | clutter | sound-effect | music | voice | text ...
evidence = "https://..."
notice   = "..."              # text the license requires
conditions = "..."            # on redistribution and derived work
made_with  = "..."            # if generated: the id of the model's or voice's own entry
sha256   = "..."
```

Every shipped dataset, texture, typeface, sound, 3D model and text pack has an entry. So does every generation model and synthetic voice, before its first output enters the game. AI-made marketing material has one too, with `use = "marketing"`, because Steam's disclosure covers it (game design 10.6). A `territory` or `revenue_cap` field fails the build. Credits and the store disclosure are generated from the manifest.

| Cleared | Evidence |
|---|---|
| Copernicus DEM GLO-30 and GLO-90 | Free; its notice must be passed on to users, so the end-user agreement needs a clause ([license](https://documentation.dataspace.copernicus.eu/APIs/SentinelHub/Data/DEM/resources/license/License-COPDEM-30.pdf)) |
| GEBCO sea floor | Public domain; acknowledge ([GEBCO](https://www.gebco.net/data-products/gridded-bathymetry/terms-of-use)) |
| ESA WorldCover color composites and land cover | CC BY 4.0 ([composites](https://raw.githubusercontent.com/awslabs/open-data-registry/main/datasets/esa-worldcover-vito-composites.yaml), [classes](https://raw.githubusercontent.com/ESA-WorldCover/esa-worldcover-datasets/main/README.md)) |
| Moon LOLA points; Mars CTX and HiRISE terrain models, THEMIS mosaics | CC0 ([LOLA](https://raw.githubusercontent.com/awslabs/open-data-registry/main/datasets/nasa-usgs-lunar-orbiter-laser-altimeter.yaml), [CTX](https://raw.githubusercontent.com/awslabs/open-data-registry/main/datasets/nasa-usgs-controlled-mro-ctx-dtms.yaml), [HiRISE](https://raw.githubusercontent.com/awslabs/open-data-registry/main/datasets/nasa-usgs-mars-hirise-dtms.yaml), [THEMIS](https://raw.githubusercontent.com/awslabs/open-data-registry/main/datasets/nasa-usgs-themis-mosaics.yaml)) |
| CTX global mosaic V01 | "Free use ... for all purposes", acknowledge ([Caltech](https://murray-lab.caltech.edu/CTX/index.html)) |
| JPL DE440 | Unmodified kernels may be redistributed; a modified one must carry the modifier's name, not the producer's ([NAIF](https://naif.jpl.nasa.gov/naif/rules.html)). Our repacked segments ship under our name, as derived from DE440. |

| Held | Needed by | Fallback |
|---|---|---|
| Cloud, snow and ice climatology: no source chosen | The Seat | Procedural, from latitude, season and land cover |
| Yale Bright Star Catalog (chosen in 03): terms not read | The Seat | Written ESA permission for Hipparcos |
| Milky Way: no source | The Seat | Procedural model |
| SLDEM2015 Moon height: no license stated | First public build | LOLA points |
| Color of the Moon, Jupiter and the bodies at distant detail: no source chosen | Orbit and return, which first draws the Moon and planets as far bodies | None yet |
| MOLA-only Mars height: page not read | Release IV | None found |

The technical director owns each held row; the lawyer confirms. Forbidden as non-commercial, share-alike or barred from offline use: [EOX Sentinel-2 cloudless](https://cloudless.eox.at/license-non-commercial) from 2018; [Gaia](https://cosmos.esa.int/web/gaia-users/license), and NASA Deep Star Maps 2020 built from it (inheritance is our inference); the USGS MOLA plus HRSC Mars blend; [Cesium ion](https://cesium.com/legal/terms-of-service/) and Google 3D Tiles.

## 6. Generative AI, disclosure and purchases

| Use | Rule | Reason |
|---|---|---|
| Vehicle, structure and console geometry | Banned | Output cannot follow a parameter; we found no evidence of dimensionally exact, mating parts |
| Music | Banned | ElevenLabs excludes games above US$500,000 lifetime revenue below its enterprise plans ([terms](https://elevenlabs.io/eleven-music-model-specific-terms)) |
| Radio voices | Openly synthetic, with a radio's narrow sound, and labeled as such. Made ahead of time as a bank of phrases, never imitating a real person, by a tool licensed for a sold game with no revenue cap or territory limit; `origin = "generated"`, `use = "voice"` | [Game design](../design/game-design-document.md) 9.6; Puyang confirms there (14.1, row 9) |
| A language model running in the game | Banned | [game design](../design/game-design-document.md) |
| Shipped text and translations: radio templates, failure explanations, hints, checklists, Almanac | Written with AI tools, as the code is; fixed templates; `origin = "ai-written"`. Disclosed on the store page (game design 10.6; 14.1, row 16) | There are no human writers |
| Concept images | Allowed, never shipped | Not consumed by players |
| Rocks, ground clutter, sound-effect layers | Allowed after a 10-part trial passes review. Paid hosted plan with no territory limit, private outputs, `origin = "generated"`. | Irregular natural shapes suit generators; ElevenLabs permits its sound effects in games ([terms](https://elevenlabs.io/sound-effects-terms)) |

Generated assets may have no US copyright: the Copyright Office holds that "prompts alone do not provide sufficient human control" ([Copyright Office](https://www.copyright.gov/ai/)).

Steam asks about AI content that "ships with your game, and is consumed by players", narrative and localization included ([Steamworks](https://partner.steamgames.com/doc/gettingstarted/contentsurvey)). Our disclosure is generated from `origin`: the program and its text were written with AI tools; vehicles, worlds and engine sound are computed from engineering parameters and public science data; then every `generated` asset by name.

Purchases, all needing quotes: a lawyer before the first public build (machine-made work, the Copernicus clause, CC BY against store copy protection, trademarks); music for orbit and return; the license of a speech tool, if the one we pick isn't free; optionally a generator plan. Audio licenses must grant perpetual worldwide rights for game, trailers and players' streams with no revenue cap. The repository is public, so a bought file goes into it only if its license lets anyone pass it on. Otherwise it stays outside, and the ledger names where.

## 7. Content as text

Content files are TOML 1.0, except Procedures, which use the language in 05 and are referred to by id. A field with a physical dimension is a string whose unit must match it (grammar from `helio-units`, shared with 05). Ratios and counts are plain numbers. Any other form is an error. Schemas are generated from the Rust types in `helio-content`.

| Kind | Contents | Written by | First gate |
|---|---|---|---|
| Family | Parameter ranges, shape, joints, channels, work, detail rules, acceptance ([7.1](#71-family-files)) | Us, modders | Stand |
| Block | A family id and a value for every parameter ([7.2](#72-drafts-and-blocks)) | The Bench | Stand |
| Vehicle | Parts, each a named block or another vehicle, joints between their attachment points, and the values of the whole ([7.2](#72-drafts-and-blocks)). Its hash covers the hashes of its parts and is its own block, the one a certification names (05, section 11), so changing any part starts a new block of everything that contains it | The Bench | Stand |
| Site | Position, and parameters that set its fixed works, throughput, starting stores, queue and workforce. A fixed work, such as the structure of a stand or the tower of a pad, has a type written like a family, but it is part of the Site and not an Article (game design 2.3): no block, Heritage or Margin Sheet. Its number only keys its test bias (simulation document 15, PRE-M1) ([7.2](#72-drafts-and-blocks)) | Us; the Manifest, when the player founds or expands a Site | Stand; the Manifest at the first public build |
| Launch site | The place that Sites on the ground share: position, name and the mean temperature of each month, schema `launch-site/1`. Beside it lies a second file that a program makes from the game's own data of the Earth: how far the sea is open in each direction in km, and how high the land stands around in degrees. Its lists are plain numbers, the one exception to the rule above ([design of Sites, 8.9](../design/sites/08-the-sites-of-era-1.md#89-the-file-of-a-launch-site)) | Us; the second file is never written by hand | Release 1 |
| Agency | People, Pace, what a promise is worth and the Studies (`campaign-workforce/1`), and what it costs to found or change a Site (`campaign-founding/1`), in `packs/base/campaign` | Us | Orbit and return; founding with release 1 |
| Console overlay | Player edits by instrument id | The Bench | Stand |
| Materials, text pack, scenario, manifest | | Us | Stand |
| Body | Ephemeris id, rotation model, ordered terrain list, atmosphere, detail level (close or distant), whether it is landable, and a mask of the areas no mission has mapped. GM and radii are never retyped: the file names an entry in `reference/constants.md`. | Us | Stand, for `base.earth` without terrain, because a Site names its body; the others at the Seat |

### 7.1 Family files

```toml
# finch.family.toml, a file for tests, values illustrative
schema = "family.engine/1"
id     = "base.finch"
status = "flown"

[parameters]
propellants      = { one_of = ["lox-ethanol75", "lox-lh2"], default = "lox-ethanol75" }
chamber_pressure = { min = "3 MPa", max = "8 MPa", step = "0.01 MPa", default = "5 MPa" }
throat_diameter  = { min = "0.10 m", max = "0.30 m", step = "0.1 mm", default = "0.20 m" }
area_ratio       = { min = 6, max = 60, step = 0.1, default = 16, touches = ["nozzle"] }
nozzle_wall      = { min = "1 mm", max = "10 mm", step = "0.1 mm", default = "auto", touches = ["nozzle"] }

[parameters.mixture_ratio]
by            = "propellants"
lox-ethanol75 = { min = 0.7, max = 2.0, step = 0.01, default = 1.3 }
lox-lh2       = { min = 2.0, max = 8.0, step = 0.01, default = 5.5 }

[constants]
handling = { by = "propellants", lox-ethanol75 = 1.0, lox-lh2 = 1.6 }

[shape.nozzle]
subsystem = "nozzle"
primitive = "shell"
profile   = "bell"
throat_diameter = "= throat_diameter"
exit_diameter   = "= throat_diameter * sqrt(area_ratio)"   # 0.80 m at the defaults
length_percent  = 80
material  = "nickel-alloy"
thickness = "= nozzle_wall"

[channels]
start      = { type = "command.guarded", critical = true }
throttle   = { type = "command.setting", min = 0.4, max = 1.1, step = 0.01, default = 1.0 }
chamber_pc = { type = "measure.pressure", full_scale = "= 1.25 * chamber_pressure", sensors = { min = 1, max = 3, default = 1 } }

[work.build]                                               # hours of one person's labor
nozzle = "= 40 h + 90 h * sqrt(dry_mass / 500 kg)"

[work.turnaround]
refit = "= 30 h * handling"                                # the job that these hours belong to
```

The example is shortened. The file the tests use has every parameter the schema names.

**The schema and the family file share the work.** `family.engine/1` fixes, in code, everything that needs a computation: the parameters the physics reads, the propellants, cycles and injectors we can model, the subsystems, the calculated figures that `[work]` may name, the lines of the Margin Sheet with their limits, and the pairs that 7.3 can solve. A family file must have every parameter its schema names. It may add others, which only its own shape and work can use. The documents on Articles and the Bench list the contents for each kind.

**A file names only what works today.** A choice grows by adding names, in the schema's own list too, and the schema keeps its version, because a block stores the name it chose. What a later milestone brings stands in the documents until then.

**Parameters.**

- **A choice** has `one_of` in place of a range. Materials name an entry of the material library, so a mod can add one. Propellants, cycles and injectors are lists of the schema, because their tables and models are part of the program. A name that also stands in the family's list of technologies stays closed until its Study is done.
- **`by`** makes a range, or a choice, depend on one choice. Every name of that choice has a line, and a chain of `by` may not loop. When the player picks another name, a value inside the new range stays, rounded to the new step, and any other goes to the new default. The Bench says which. `touches` stands beside `by` and holds for every name, and `step` stands in each line. `by`, `step` and `touches` can't be names in a choice. Ranges are plain numbers and never expressions, so tests can try every name and every extreme.
- **`step`** is the finest change the Bench makes. Every range has one. A value is a whole number of steps, counted from zero, and is kept as that count. One function of `helio-units` turns the count into SI, for the Bench, the file and the core alike, so nobody ever compares two roundings of one number.
- **`default = "auto"`** is for a number the simulation can size, such as a wall by STR-M2 ([simulation document 03](../simulation/03-structures-and-mass.md)).
- **`[constants]`** are numbers that depend on a choice, for expressions, which can't read a choice themselves. Whatever uses the constant uses the choice.
- **What the vehicle gives.** An expression may name a figure that the part's block keeps from its vehicle, such as `engine_count` in the hours of a guidance unit ([7.2](#72-drafts-and-blocks)).
- **`touches`** lists the subsystems a parameter belongs to. A new block keeps its Heritage on each subsystem that no changed value touches, a wall that `auto` made thicker included. A parameter without `touches` touches them all. Each part of the shape names its `subsystem`, and the check refuses a part that uses a parameter which doesn't touch it.

**Shape, points to attach to and detail.**

| Table | Fields |
|---|---|
| `[shape.<part>]` | `subsystem`, `material`, `primitive` (section 1), `profile` with its arguments, `thickness`. `offset` puts a wall parallel to its profile. `at` and `axis` place the part, and `joint = "part.face"` ends it on another one (section 2) |
| `[[shape.<part>.pieces]]` | The same fields once for each piece, where one part is several pieces, such as two domes or two pipes. A piece that not every design has, such as a fourth fin, has an `if`, as a channel does: `if = "fin_count > 3"` |
| `[attach.<id>]` | `kind`, `on` (a part of the shape) and `at`. The kinds at the Stand are `thrust`, `propellant-line` and `tank`. A part that flies adds `ring`, with the `diameter` of its flange, `inside` and `skin`. A point of the kind `inside` that has a `volume` is a room, and one without is the foot of a box. A point may have an `if` too, such as the frame for a second engine. It keeps its id, and no joint can name it in a design that doesn't have it |
| `[detail]` | The values of section 3: `fastener`, a diameter; `pitch`, between two bolts and in fastener diameters; `plate_width` |

**Channels.**

| Field | Meaning |
|---|---|
| `critical` | Always on a fresh Console. A measured channel then needs `min = 1` sensor or more |
| `regimes` | Where it works: `live`, `coast`, `campaign`. `live` includes Fast, because the two are one computation, and is the default |
| `full_scale` | The end of the gauge, a number or an expression, which may also name a calculated figure, such as the pump speed. The Console rounds it up to a round number |
| `sensors` | How many may be fitted. The number chosen is a value of the block. It touches no subsystem, so a block that differs only in its sensors keeps all its Heritage |
| `needs_power` | `false` for an instrument that works without power, such as a mechanical gauge. `true` is the default. Such an instrument is read where it hangs. It is on no Console, and a Procedure that names it doesn't pass its check |
| `states`, `default` | For a switch: the names of its states, such as `["shut", "open"]`, and the one it starts in |
| `min`, `max`, `step`, `default` | For a setting. The ends and the default may be expressions. The default is rounded to its step and has to lie between the ends. `step` is one click of the control. The simulation takes any value between the ends and refuses others |
| `if` | For a channel that not every design has, one comparison: `if = "radio_power > 0 W"`. It has `>` or `<` between two expressions, which name values, constants and given figures of the block and nothing else. When it is false, this design doesn't have the channel. It is on no Console, also not in `rows`, and a Procedure that names it doesn't pass its check |
| `axis` | For a control: `pitch`, `yaw`, `roll`, `engine` or `sequence`, the axis that it is flown with ([design of Procedures](../design/procedures/09-the-cockpit.md), 9.6). A control on board without it belongs to `systems` |
| `position` | The position on the loop that speaks for this channel, from the closed list of the [design of Procedures](../design/procedures/10-the-loop-and-the-checks.md), 10.1. At the head of the file it holds for the whole family |
| `shown_in` | `"kPa"`, for a pressure of air. Any other pressure is shown in bar |

A command is a `command.guarded`, a verb under a guard; a `command.switch`; a `command.setting`; or a `command.stick`, which goes from -1 to 1, is 0 when nobody holds it, and has no field but `axis`, `critical` and `regimes`.

Every kind of measured channel has one dimension, frozen with its name, and one unit on the screen, in which the full scale is rounded up:

| Kind | Dimension | Shown in |
|---|---|---|
| `measure.pressure` | pressure, absolute | bar |
| `measure.temperature` | temperature | K |
| `measure.flow` | mass per time | kg/s |
| `measure.rotation` | angle per time | rpm |
| `measure.vibration` | acceleration, root mean square | g |
| `measure.force` | force | kN |
| `measure.level`, `measure.position` | a plain number | a share |
| `measure.strain` | a plain number | millionths |
| `measure.height` | length | km, and m under 1 km |
| `measure.speed` | speed | km/s, and m/s under 1 km/s |
| `measure.load` | acceleration, without that of gravity | g |
| `measure.angle` | angle | ° |
| `measure.turn` | angle per time | ° per second |
| `measure.voltage` | voltage | V |
| `measure.power` | power | W |
| `measure.signal` | power, drawn by its logarithm | dBm |
| `measure.dose` | absorbed dose | krad |
| `measure.dose-rate` | absorbed dose per time | mGy/h |
| `measure.field` | magnetic flux density | nT |
| `measure.count-rate` | a number per time | per second |
| `measure.state` | true or false | the family's words for yes and no |

- **A state is a contact** and not a sensor that measures: no `sensors`, no `full_scale`, no band, no cost.
- **The scale of a signal** begins at -180 dBm and not at 0, and its end is rounded up to whole tens.
- **A file writes other units than the screen shows** where the grammar of 05 has no such unit: watts for a signal, grays for a dose, hertz for counts. -50 dBm is `10 nW`, and 100 krad are `1 kGy`.

How well a sensor measures, and what several of them do together, belongs to the simulation documents and is not in the file. No channel may be called `design`, `loads`, `sigma`, `age`, `valid` or `wanted`, because a Procedure reads the design of a part, and what goes with a reading or an order, by these words ([05](05-procedures-and-mods.md), section 6).

**The order on the Console.** A file can say in which rows its channels stand:

```toml
[console]
rows = [
  ["gas_setting", "gas_supply", "vent", "vent_position", "gas_pressure"],   # from top to bottom, as the flow runs
  ["liquid_temp", "level"],
]
```

`rows` is optional. Every name has to be a channel of this file and may stand once. Channels that no row names follow in the order of the file. Order and grouping are all it says: no positions, sizes or colors. What the generator makes of it is in the [design of the Console](../design/procedures/05-the-console.md).

**Work.** `[work.build]`, `[work.mount]`, `[work.firing]` and `[work.turnaround]` say what a design costs in hours of labor, entry by entry. `[work.mount]` is charged when a part goes onto the stand, `[work.firing]` before every firing. An expression here may also name calculated figures, such as `dry_mass`, and in `[work.firing]` and `[work.turnaround]` figures of the plan, such as `loaded_mass`, from a closed list of the schema. In `[work.build]` and `[work.mount]` it never names one. Until there is a plan, the Bench shows a firing with full tanks. Calculated figures are the calculation's own numbers, never the agency's estimate and never the truth. Otherwise a test would change the price of a design, and a price could give away a hidden flaw.

**Jobs on one unit.** `[work.teardown]` and `[work.overhaul]` say what it costs to take a unit apart and to put it right again ([design of Articles, 10.3 and 10.4](../design/articles/10-wear-teardown-life-support.md#103-taking-a-unit-apart)). A kind without the table doesn't have the job. An entry of `[work.turnaround]` is charged with the job of its name, and not at all if that job is never ordered. In these three tables an expression may also name the unit's own hours of building: `build_hours` for all of them, and one entry of `[work.build]` by its name with `build_` in front. No parameter or constant may have such a name. What the last use left behind comes from the schema, such as `torn` of a parachute pack, which is 1 after a tear and otherwise 0.

```toml
[work.teardown]
open_up = "= 0.10 * build_hours"

[work.turnaround]
refit   = "= build_canopies * (0.5 + 0.5 * torn)"
```

**What a part draws.** `[loads]` lists what hangs on the electric line of the part's stage ([simulation document 06](../simulation/06-thermal-and-power.md), THP-M11):

```toml
[loads]
receiver = { power = "= copies * 14.7 W * has_radio", priority = 1 }
sender   = { power = "= copies * 4 * radio_power", priority = 2 }
```

- **The schema names the loads** and says in code when each one draws, such as valves while they are open. The file gives the power and the priority, from 0 to 6. Loads with the highest number are switched off first, and among equals the one that comes first by the name of its part and then by its own. The figure `power` of the part is the sum of all.
- **What sensors draw stands in no file.** The program adds the load `sensors` to every part that has some, an engine and a tank too: 5 W for each that needs power, with priority 1. So no file may name a load like that.
- **The player may change a priority,** by hand or in a Procedure. `guidance.loads.sender` is its address, a setting from 0 to 6 in whole steps. It belongs to the unit and not to the block, so it costs nothing and makes no new block. A fresh Console doesn't show it.

**A family may list technologies,** such as radioisotope generators in the power family. Each has an id and its own `status`, and a Study can open it on its own. A block that uses one names it, shows its label and meets the acceptance rule for that status.

### 7.2 Drafts and blocks

```toml
schema = "block/1"
family = "base.finch"

[values]                       # every parameter, defaults included
area_ratio       = 16
chamber_pressure = "5 MPa"
mixture_ratio    = 1.3
nozzle_wall      = "3.4 mm"
propellants      = "lox-ethanol75"
throat_diameter  = "0.2 m"

[sensors]
chamber_pc = 2

[solve]                        # in a draft only
nozzle_wall     = "auto"
throat_diameter = "thrust = 230 kN"
```

| | Draft | Block |
|---|---|---|
| Kept in | The campaign file, beside the World and outside its hash ([04](04-saves-and-replay.md), section 2), so it survives a rewind. Also a text file to share | The World, by its hash |
| Changes | Freely. An edit is not a Command | Never |
| Turns into the other | At a Commit to build a unit of it, at a Commit that changes the sensors of a finished unit, or when a certification or a published Commitment names it | After a rewind to a time before that Commit |

- **A block stores every value,** so a later change of a family's default changes no block.
- **A block's hash covers the hash of its family's text, its values, its sensors and what its vehicle gave it** (`[given]`, below), and is kept with the family's. So two drafts that agree in these are the same block. Its name, its number, comments and `[solve]` don't count. Numbers count up for each family in each campaign.
- **A block is written in one way only:** parameters and sensors in alphabetical order, and each number as the shortest decimal of its steps in the unit of its `min`. So `200 mm` in a draft becomes `0.2 m`.
- **The Commit carries the whole block** and never points to a draft, which could be edited later.
- **Hidden truth never depends on a design's name, number or `[solve]`.** It is drawn from the campaign seed and the design's own numbers and choices, by the rules of simulation documents [10](../simulation/10-failures-and-reliability.md) (FLR-M5) and [15](../simulation/15-prediction-and-explanation.md) (PRE-M1). What those rules don't name, such as the number of sensors, redraws nothing. What the agency has learned and fixed takes flaws out of a design and never puts one in ([04](04-saves-and-replay.md), section 3).
- **Rehearsing a draft in the Simulator does not make it a block.**
- **A block in a pack has an `id`,** such as `base.stand-engine`, which doesn't count in its hash. A scenario lists by id the blocks that the agency starts with, and that order gives them their numbers.
- **A vehicle has drafts too.** Its draft lists its parts by name, and each is a draft or a block. A block that a rewind takes back becomes a draft again with a number of its own, and the part then names it, as `draft = 3` in the campaign file. The driver puts in what that draft holds now before it calls `settle`, and puts it in for good before the draft is thrown away. A vehicle's draft has a `[solve]` of its own for the pairs that join two parts, such as `oxygen.barrel_length = "oxygen.burn_time = 90 s"`, which the vehicle's schema lists. A result may belong to a stage, such as `stage1.speed_gained`, so no part may be called `stage` with a number. The Commit turns the parts into blocks first and then the vehicle.
- **A vehicle has values of its own,** in `[values]`, for what belongs to no part. `vehicle/1` fixes in code which there are, with range, step and default, as a family's schema does. In Era I it is one, `wind_allowance`, the wind for which walls and steering are sized. They count in the vehicle's hash.
- **A vehicle too is written in one way only** where it stands for good, in a Commit and in the World: its parts by name in alphabetical order, each with the hash of its block, then its joints by the text of `from`, then its values. Its hash covers these three.

```toml
schema = "vehicle/1"
id     = "base.stand-article"

[parts]                        # in a pack the id of a block, in a draft also a table with a whole draft, in the campaign file a hash
engine  = "base.stand-engine"
oxygen  = "base.stand-oxygen-tank"
alcohol = "base.stand-alcohol-tank"

[[joints]]
from = "oxygen.outlet"
to   = "engine.oxygen_inlet"

[[joints]]
from = "alcohol.outlet"
to   = "engine.fuel_inlet"
```

**What a vehicle gives its parts.** Some parts can't be worked out alone. A wall has to know what stands on it, and a parachute what hangs on it. So `vehicle/1` works out a list of figures, such as `line_load` or `landing_mass`, and the schema of a part names those that it takes, each with the figure that counts while the part is alone on the Bench ([design of Articles, 7.4](../design/articles/07-vehicles.md#74-what-a-part-is-given-by-its-vehicle)). A part never names the vehicle or another part.

- **A block keeps those on which its shape, its mass, its hours or what it draws depend,** in a table `[given]`. The schema says which these are, and which subsystems each one touches, as `touches` does for a value. They count in the hash. So a guidance unit made for other engines is another block, and what a unit costs still depends on its block alone.
- **The others leave no trace in the block.** `line_load` only sizes a wall, whose number is a value already, and stands on a line of the sheet. So a heavier nose makes no new block of a tank whose wall stays as it was.
- **A part that is already a block** keeps what it was given, whatever vehicle it goes into. If the vehicle asks more of it, a line of the sheet is past its limit, and that refuses nothing.
- **The program writes `[given]`,** each figure in SI units as the shortest decimal that reads back as the same number. A draft has no such table.

```toml
[given]                        # in the block of a guidance unit
engine_count    = 1
engine_pressure = "1600000 Pa"
engine_throat   = "0.12 m"
engine_thrust   = "93800 N"
```

**Joints of a vehicle that flies** are of three kinds more ([design of Articles, 7.3](../design/articles/07-vehicles.md#73-how-parts-are-joined)).

| Kind | Rule |
|---|---|
| `ring` | Two flanges, whose diameters may differ by 10 mm. One ring carries one part. Only a fairing and the payload under it share one |
| `inside` | The foot of a box in a room. A room takes many boxes. The joint may have a `height`, from the lower end of the room to the middle of the box. Without it the box stands in the middle |
| `skin` | What a box has outside, such as an antenna. It needs no joint. The program puts it on the wall of the part in which the box stands. Only the vanes of a guidance unit go elsewhere, to the exits of the engines of its stage |

**A vehicle names no Site.** Every attachment point has a kind (section 2). When an article is mounted, a fixed work of the Site takes each of its free points with a free point of its own of the same kind, the parts in alphabetical order, and the work's own points too. If one is missing, the article doesn't fit there.

**A Site file** gives a position, and for each fixed work its type, its places and its values. The type is a file of its own with a schema such as `work.test-stand/1`. It is written like a family, with `[parameters]`, a shape, points to attach to and channels, but without subsystems and work. Beside the works stand the stores, the crews and the jobs.

- **A job** names its crew, the job it follows (`after`), its hours and its shortest time. `hours` is what the Site itself adds. Hours and shortest time are 0 if left out. `after = "firing"` follows the firing. `after = "liftoff"` follows the liftoff from a pad and not the end of the flight, so the pad isn't closed for as long as its last vehicle is under way. After a no go or a shutdown on the pad it follows the end of the test. A job without `after` follows nothing. A crew does one job at a time, in the order in which they were booked, and finishes what it has begun. When a job ends, everything that its end books is in the queue before the crew takes the next one. A job that names in `after` one of the same firing goes in right behind that one, before all that the crew hasn't begun. So `repair` stands before a count that was already waiting, and before `refit`.
- **Some jobs wait for an order.** The player gives `teardown` and `overhaul` to one unit that no count is waiting for. They have no `after`. The Site says which crew does them and in what shortest time, and the unit how many hours they take (7.1). `refit` follows every firing on a stand. After a flight nothing books it until the player orders it, because many a unit never flies again.
- **A store** has `holds`, what it has when full, and `refilled`, the time in which an empty one fills up, at a steady rate that begins as soon as something is taken.
- **A crew** is a number of people and the hours of each in a day. Where there is a campaign the number is only the weight of the crew's share in the people of the whole agency ([design of Sites, 5.1](../design/sites/05-people-and-work.md#51-one-number-and-crews-that-share-it)). On the first day at the standard pace it is also what the crew has.
- **`[position]`** names a body with a latitude, a longitude and a height. For a Site in orbit or aboard a starship, from Era II on, it names a vehicle in place of them.
- **What depends on the article** that stands on a work can't be in the file of its type, because a file names nothing of another. The schema holds it. In `work.test-stand/1` that is one rule: the settings `oxygen_load` and `alcohol_load` end at the `capacity` of the tank that they fill, rounded down to a whole step, and they start there when that tank is mounted. The file gives the range that no tank exceeds ([design of Articles, 5.3](../design/articles/05-a-firing.md)). In `work.launch-pad/1`, the schema of a pad, it is another: `make_safe` has the hours of the vehicle's parts only while the vehicle stands there with full tanks, and not after it has left ([design of Sites, 3.2](../design/sites/03-the-pad.md)).

```toml
schema = "site/1"
id     = "base.stand"

[position]
body      = "base.earth"
latitude  = "28.47 deg"
longitude = "-80.58 deg"
height    = "3 m"

[works.stand]
type   = "base.test-stand"
places = 1

[works.stand.values]
thrust = "250 kN"              # and the others that the type lists

[stores]
nitrogen = { holds = "300 kg", refilled = "0.5 d" }

[crews]
stand = { people = 20, each = "8 h" }

[jobs.check_out]
crew     = "stand"
after    = "mount"
hours    = "60 h"
shortest = "1 d"
```

**What a Site costs** stands in `campaign-founding/1` and not in the Site file ([design of Sites, 8.10](../design/sites/08-the-sites-of-era-1.md#810-for-whoever-builds-it)). Each kind of Site has a table with the `pattern` that it is founded from, its `hours` and its `shortest` time. Under `values` stand the sizes that the player sets, each with `least`, `start`, `greatest` and which way is `better`. What is only fitted, such as access for a crew or a receiver, has a table of its own under `fit`, with hours, values and a `shortest` time in the same form. Without `shortest` it takes 90 days. Its hours count only if it is fitted, and `always = true` marks what every Site of the kind has. An expression in such a table names values of that table and nothing else. So no comparison is needed for "if there is any".

### 7.3 The design calculation

One pair of functions, in the core crate `helio-design` ([01](01-architecture.md), section 3), works out everything the Bench shows, for one part or for a vehicle with all its parts. The Bench, the tests, `helio` and the core itself call them. The types are frozen with the other interfaces of the Stand.

```rust
/// Solves what the player holds, sizes what is "auto", and rounds each to its step.
fn settle(content: &Content, draft: &Draft) -> Result<Values, Vec<Reason>>;
/// Figures with their bands, Margin Sheet, work, and the reasons when no engine closes.
/// `values` holds each part with its family, and `Design` a result for each part and for the whole.
/// `firing` is the plan, what the Site offers, and for each part the unit that fires, with the life and the fillings it has used.
/// Without a unit both count as 0. Without a firing, the lines, figures and hours that need it are absent.
fn design(content: &Content, values: &Values, firing: Option<&Firing>, known: &Known) -> Design;
```

- **`settle` works in a fixed order.** First the pairs, such as thrust and throat diameter. The player types either one of a pair, and may hold a result, such as a thrust, through later edits. Then the walls, each after everything it carries. While pairs are solved, a wall on `auto` counts as the default its schema names, 2.5 mm for an engine. A part that is already a block never changes. A sized number is rounded up to its `step`, a solved one to the nearest. A sized number below its range takes the low end. One above it, and a solved number outside its range, is a reason. The Bench shows the thrust that comes out, not the one typed, and every margin is judged with the rounded numbers.
- **Pairs that depend on each other** are solved in the schema's order, round after round, until no value moves by more than a hundredth of its step, in at most 20 rounds. Only then is each rounded, once. The rounds start from the defaults and not from what is on the screen, so the same draft gives the same values however the player got there. On the way a value stays inside its range. One that ends at an end of it and misses its result is `out-of-range`. If one still moves after 20 rounds, the reason is `results-do-not-agree`. The hardest case known, three held results of an engine, takes 11 rounds ([design of Articles, 3.6](../design/articles/03-liquid-engine.md#36-results-the-player-can-type)).
- **A vehicle settles in passes,** because a wall carries what stands on it and is itself a load. First each part settles on its own, with the figures that count while it stands alone. Then every wall that the vehicle loads, and any other such number on `auto`, goes back to its thinnest step. Each pass does three things. It solves the vehicle's own pairs with the masses that the last pass left. It works out what the vehicle gives its parts. And it settles again each part for which one of these has changed, but a number that the vehicle loads only grows, to the first step that holds. The passes end after one in which no wall grew, no figure that a block keeps changed, and no solved value moved by more than a hundredth of its step. Then the solved values are rounded, once, and the passes go on with these numbers until nothing changes any more.
  - Neither the order of the parts nor the walls of an older draft matter.
  - A figure that a block keeps and that hangs on a mass is rounded by the schema, such as `landing_mass` up to a whole kilogram. Otherwise the passes would never end.
  - If 20 passes in all aren't enough, the reason is `walls-never-settle` with the part whose wall still grows, or `results-do-not-agree` if only a solved value still moves. Our reference vehicles take two or three.
  - A wall is never thinner than its load asks for. It can end one step thicker, because parts below it that grow heavier make the liftoff gentler for what is above.
- **`known` is what the agency knows,** which the bands need, and nothing else. The truth is never an argument.
- **A firing is a plan, a Site and the units.** `settle` never sees one, so the same draft gives the same values on every stand. A block is built without one, and what a unit costs to build depends on its block alone.
- **Five more pure functions in `helio-design`** answer what the Bench asks besides: the nearest value that closes, sought from the last one that did, the values that move a line of the sheet, the subsystems that differ between two blocks, the hours for drawings and tools given the built blocks, and hours into days for a Site. The first two need many calls of `design` and are outside the 5 ms below. The nearest value is worked out when a design doesn't close and the hand has rested for 100 ms, the values that move a line when the player picks it. The core charges with the same functions, so what is shown is what is charged.
- **The core calls `design` again when the player Commits,** and works with its own answer, not with the one on the screen. It refuses a value outside its range or off its step, and a design that has no solution. A negative margin refuses nothing, because building a bad engine is the player's right.
- **The interface never calls physics.** `helio-driver` runs the functions on a worker thread, and the result reaches the Bench as a part of `helio-view`.
- **New runs of a firing are a separate background job** on a rehearsal copy, stopped and started again at every edit ([02](02-simulation-runtime.md), section 15).
- **Targets, unmeasured:** 5 ms for both functions together and 1 s for the new runs of a stand firing, on a Minimum computer ([08](08-platforms-and-performance.md)).

### 7.4 Checks and changes

**Checks.** The loader and `helio content check` run only schema, unit and reference checks, with the rules of 7.1, naming file, line and field. `helio content accept` runs physics cases in the harness and records a pass against the pack hash. An `[acceptance]` entry has `case` (an id in the simulation documents' format, such as `ORB-V3`), `params`, `quantity`, `expected`, `tolerance` and `source`. Flown and ground-tested families need a measured figure, studied ones a published design figure, speculative ones only conservation and limit checks. Acceptance is mandatory for `packs/base`, whose entries live in `conformance/`, where the family's author can't edit them ([07](07-testing-and-build.md)); a mod carries its own. A mod without a pass loads labeled "unverified".

**When content changes.**

1. The campaign file stores the resolved text of every family, block, vehicle, Site, body and text template it uses, addressed by hash. Tiles and the ephemeris are recorded by hash only.
2. A campaign opens on its stored definitions even if a pack was patched or a mod removed.
3. "Adopt new content" is an explicit one-way step at load. It lists the changes and is logged as a Command, so replays stay valid. Built units keep their block.
4. The Bench inside a campaign reads that campaign's content. Live reload of an edited file applies only to a Bench session outside a campaign. A developer switch forks the World with new static data, marked not replayable.

The base game is `packs/base`, loaded by the same code as a mod: a folder with `pack.toml` (id, version, dependencies, license) and files of these kinds. What mods may script is in 05. The page that compares the simulation with real flights ([Record](../design/record/11-against-the-real-world.md), 11) is made after the last conformance run of a release, so its file lies beside the packs and belongs to none: the hash that was tested stays the hash that ships.

## 8. Audio, and what presentation reads

Audio reads simulation views and never writes. `render_audio(views, listener, duration)` returns samples offline for tests.

- **Engines.** Synthesized: noise bands shaped by acoustic power and spectrum, crackle at high power, turbopump tones.
- **Propagation.** Delay of distance over sound speed, air absorption, silence in vacuum, structure-borne sound inside a vehicle.
- **Mechanisms and cabin.** Short layers triggered by events.
- **Radio.** Text is templated from simulation facts and doubles as the caption. Speech is assembled from a bank of synthetic phrases through a radio filter, arrives late by the light-time and drops out in the reentry blackout. Roles and call signs come from a fixed recorded list; names the player types appear only in captions.
- **Under warp.** Up to 10x, steady synthesis at normal pitch; above that, ambience only.

Audio and wear need more than the `VehicleView` of 03 lists today:

| Quantity | Owner |
|---|---|
| Chamber pressure, mass flow, mixture, exhaust velocity, nozzle exit diameter, turbopump speed | `sim-propulsion` |
| Acoustic power and spectrum | `sim-structure` |
| Valve and mechanism events | Event log |
| Ambient pressure, sound speed | ENV |
| Per serial number: firing seconds, thermal cycles, entry heat load, age | `sim-failure` |

**Depends on the engine choice.** With Bevy the synthesizer is the crate `helio-audio` ([01](01-architecture.md), section 3), which `helio-game` connects to Bevy's sound output; under Unreal, a MetaSounds source reading the same views.

## 9. How visuals are reviewed

1. **Geometry assertions** fail the build: closed surfaces, triangle budgets, integrals, joints, channel anchors.
2. **Fixed renders.** Six views of each reference Article at fixed parameters, light and camera, drawn by the game on software Vulkan with Mesa pinned. Measured: 1 to 2 s per frame without a GPU.
3. **Golden images**, compared by the measure in [07](07-testing-and-build.md), section 5. Advisory until calibrated and shown stable across driver versions.
4. **Model critique.** A vision model checks the views against a defect list. Advisory only: the best 2025 model spotted 45.2% of image changes ([VideoGameQA-Bench](https://arxiv.org/html/2505.15952v2)).
5. **Contact sheet.** Once per milestone Puyang judges taste, beside the reference set for each subject (game design 9.5): reference Articles at three parameter extremes, five designs with their plumes that the merge job picks at random from the parameter ranges (five is our choice), a console and a launch structure.

Calibration: render each reference Article with seeded defects (missing bolt circle, stencil or hatch, flipped normals, wrong material, black texture) and with harmless changes, and set thresholds between the groups. A mean alone fails: two different renderers scored 0.0054 on a simple scene and 0.083 on a detailed one. A replaced golden image needs approval from someone who didn't make the change, the technical director included; the before and after pair goes on the next contact sheet.

## Acceptance checks

| Id | Statement |
|---|---|
| CON-01 | `build_physical` output and every mesh level of each reference Article hash identically on Windows, macOS and Linux, x86-64 and ARM64, whichever levels were built and however long workers took. |
| CON-02 | Integrals of a cylinder, cone, sphere and 2:1 elliptical dome shell match closed forms to 1e-9 relative. The dome reference is the Steiner formula for a constant-thickness offset. |
| CON-03 | At all pairwise combinations of parameter extremes and 1,000 seeded random points per family: where the shape can't exist, which is exactly where `settle` or `design` gives `chamber-too-short` or `outlet-too-wide`, `build_physical` returns a `ShapeError` and there is no mesh. At every other one, every mesh level is closed and attachment ids are unchanged, and a point with an `if` is there exactly when that is true. |
| CON-04 | At each level no triangle edge midpoint or centroid is farther from the analytic surface than the tolerance, round features have the minimum sides, and an Article's triangle count never rises at a coarser level. |
| CON-05 | For a bracket on a barrel and for a truss node, the error in total wall volume is under 1% of the joined feature's volume. |
| CON-06 | At every separation joint of every reference Article the halves have zero contact penetration at separation; a probe reaches its docked position in a drogue. |
| CON-07 | The nozzle exit diameter built from `finch.family.toml` at defaults is 0.80 m, and from the first engine's own file, `liquid-engine.family.toml`, 0.480 m. |
| CON-08 | A fresh console shows every guarded command and critical channel at least once, no instrument names a missing channel, and overlays survive regeneration. |
| CON-09 | Six views of a part are unchanged when vehicle, camera and lights are moved and rotated together. |
| CON-10 | The build fails, naming the file, on: a shipped file or text pack with no manifest entry; an empty `notice`, `evidence` or `origin`; a non-commercial, share-alike or unknown class; a `territory` or `revenue_cap`; `origin = "generated"` with a `use` other than clutter, sound-effect, voice or marketing, or with no `made_with`; any Blender file; a name on the trademark blocklist. |
| CON-11 | Every `packs/base` file passes `helio content check`. A bare number where a unit is required, or a unit of the wrong dimension, fails with file, line and field. |
| CON-12 | `packs/base` loaded from the mod folder gives the same content hash, and every base family has a recorded acceptance pass for that hash. |
| CON-13 | A save made with pack version N opens under N+1 and with its mod folder deleted, World hash unchanged. After "adopt new content" its replay still reproduces. |
| CON-14 | Every `.glb` passes the glTF validator, embeds no texture, and loads headlessly in the pinned shell with the expected mesh, level and material counts. |
| CON-15 | `render_audio` gives an external listener silence at zero ambient pressure. At sea level the first sample arrives at distance over sound speed, within one audio block. |
| CON-16 | Every value a radio template can emit has a phrase in the bank or is on the caption-only list; each call's caption equals its template output. |
| CON-17 | Every seeded defect exceeds its asset's image threshold and no harmless change does. |
| CON-18 | Terrain at each surveyed reference point is within 5 m of its surveyed ellipsoid height, and no ocean point lacks data. |
| CON-19 | At each text size and in high contrast, consoles for every reference Article and for the parameter extremes of CON-03 keep CON-08, show predicted trace, live trace and band apart in grayscale, and need no two inputs held together. |
| CON-20 | A gauge read off its own lines, by where the needle, the plan pointer and the band's edges stand among the ticks, gives the values of the view to within 0.5% of the scale. Beyond an end of the scale the needle rests at that end, and the drawing differs from that of a reading at the end itself. Without a reading there is no needle, and the plan and its band stay. |
| CON-21 | Throwing a switch that has no guard, or whose guard is up, sends one command with the switch's address and the position it was thrown to. Nothing else sends one. No input moves a needle or a lever: only a new view does. |
| CON-22 | What a panel of gauges and switches draws follows from the last view, its size and settings, which guards are up and where the focus is, and from nothing else. After 10,000 random inputs and views, a panel built anew from those draws exactly the same. |
| CON-23 | `helio content check` refuses a family file, naming file, line and field, for each of these: a parameter's range without a step, or with an end or a default that isn't a whole number of steps; a default outside its range; a propellant, cycle or injector that the schema doesn't list, or a material that the library doesn't have; a `by`, also of a constant, that names no choice, misses one of its names or loops; a part of the shape that uses a parameter which doesn't touch its subsystem; a critical measured channel that allows no sensor; a `[work]` entry that names an unknown figure or doesn't come out in hours; a missing parameter that the schema names. |
| CON-24 | For every base family, and for a vehicle of one engine, an oxygen tank and a fuel tank, at its defaults and at 1,000 seeded random drafts, `settle` gives values that a second `settle` leaves unchanged, each on its step and in its range. It gives a reason only where a scan of the held values finds no solution either, or where a wall's rule asks for more than the top of its range. A sized wall is no thinner than its rule asks for, and less than one step thicker unless it stands at the low end of its range. No step to either side of a solved value comes closer to what the player typed. In a vehicle, a part that is already a block comes back unchanged. A block written as text and read again has the same bits and the same hash. |
| CON-25 | At the drafts of CON-24, the figures, margins and work that the core works out at the Commit equal the Bench's bit for bit, and work is the same whatever the agency knows. The core refuses, by name, a value outside its range or off its step and a design without a solution, and takes one with a negative margin. |
| CON-26 | `helio content check` refuses, naming file, line and field: an `if` that names a choice or a calculated figure, or that isn't one comparison; an entry of `[loads]` that the schema doesn't name or that is called `sensors`, whose power isn't a power, or whose priority isn't a whole number from 0 to 6; a `measure.state` with sensors or a full scale; an expression that names a given figure which the block doesn't keep; a parameter called `build_hours`; in a vehicle an unknown key in `[values]`, a part called `stage1`, a `height` on a joint that isn't `inside`, and two parts on one ring that aren't a fairing and its payload. |
| CON-27 | For `base.sounding-rocket` and `base.first-hop` as drafts, with each pair of the vehicle's `[solve]` held at five results, at the defaults and at 200 seeded random values of the parts: `settle` gives the same bits with the parts listed in three other orders and when it is asked again from its own answer. With the walls and the given figures as they ended, what was typed lies between the results two steps below a solved value and two steps above it. A tank that the pair holds to the same time goes along. No wall is thinner than the first step that its rule allows, or more than one step thicker than that. A heavier nose that leaves a tank's wall as it was leaves its block as it was, and other engines make another block of the guidance unit. |

## Open questions

| Question | Who decides |
|---|---|
| Does Valve treat assets computed by AI-written code as AI content? | Puyang, by asking Steamworks support |
| Which speech tool's license and quality suit the phrase bank? | Technical director, before orbit and return |
| Do the Copernicus licenses, which do not name commerce, cover a paid game? Is our DE440 repack acceptable to NAIF? | Lawyer |
| Which Earth rotation model does `helio-frames` use? | Technical director |
| What height quantization step keeps lossless Earth tiles within the install budget? | Technical director, with 03 |
| Are software-rendered images stable across driver versions? | Technical director, by experiment in [09-risks-and-first-experiments.md](09-risks-and-first-experiments.md) |

## Sources

Links are inline where each fact is used. Also used:

- Project documents: [simulation foundations](../simulation/00-foundations.md) and its `reference/constants.md`, [game design](../design/game-design-document.md), [01-architecture.md](01-architecture.md).
- [Blender 5.2 LTS](https://www.blender.org/releases/5-2/), [build123d](https://pypi.org/pypi/build123d/json), [FLIP](https://raw.githubusercontent.com/NVlabs/flip/main/README.md), [EU AI Act, Article 50](https://artificialintelligenceact.eu/article/50/).
- Measured here, on a shared 4-CPU Linux container without a GPU: shell rendering on software Vulkan, FLIP scores, compression rates on sample rasters.
