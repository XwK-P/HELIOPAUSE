# Rendering and planets

HELIOPAUSE draws the real Solar System at real size, from a switch in the cockpit to the edge of the Sun's influence, in one continuous view. The ground you see is the ground you land on. Detail loads ahead of the camera, so there are no loading screens between places. Drawing can never change a flight. Two things are not settled: flying through clouds may ship in a simpler form, and frame rate cannot be proven without a real graphics card, so every speed here is a target.

Status: approved by Puyang, 2026-12-25

## 1. Build order

| Stage | Built | Checks |
|---|---|---|
| The Stand | View boundary, camera-relative drawing, ground plane and sky, consoles, plume, pad smoke, shimmer, burst and debris, exposure | REN-01 to 04, 10, 15, 17, 18 |
| The Seat | Earth tiles and streaming, contact tiles, atmosphere, shell clouds, ocean, splash, parachute, abort motors, cockpit atlas, trajectories, Sun and stars, Pull-Back from a switch to the curve of the Earth | REN-05 to 09, 11, 13, 14, 16, 20 to 23 |
| Orbit and return | Entry plasma, the Moon as a far body, Earth-shadow eclipse, Pull-Back to 150 AU | REN-12, 19 |
| First public build | Close detail for the Moon (terrain tiles) and Jupiter (cloud-top color tiles), a cube map for every other listed body, a label on areas no mission has mapped, reduced flash and reduced motion | REN-25, 26 |
| Later | Volumetric clouds, rings, eclipses by several bodies, the Simulator's estimated terrain, other landable bodies, height packs | REN-24 |

## 2. Boundary with the simulation

**Decision.** The renderer reads the `View`, an immutable snapshot of the World owned by [01-architecture.md](01-architecture.md), and the read-only `StaticData`. It sends no Commands and holds nothing a save needs, so a run gives the same result with or without a window. It needs these contents:

```rust
struct View {                          // helio-view: estimates
    time: SimTime,
    instruments: Vec<InstrumentView>,
    predicted: Vec<TrajectoryRef>,     // predicted and estimated paths, for the map
    tracked: Vec<TrackedView>,         // each craft and Site as the agency knows it: shape,
                                       // estimated path, attitude, band, time of last signal
    terrain: TerrainId,                // truth or estimate, with data hash
}
struct Seen {                          // helio-seen: true positions
    trajectories: Vec<TrajectoryRef>,  // true segments since the last view, none past the clock
    events: Vec<VisualEvent>,          // staging, breakup, burst, splash
    vehicles: Vec<VehicleView>, debris: Vec<DebrisView>, sites: Vec<SiteView>,
    weather: WeatherRef, sea: Option<SeaState>,
}
struct VehicleView {
    id: ObjectId,
    alive: (SimTime, Option<SimTime>),
    attitude: (FrameId, DQuat), attitude_mode: Option<AttitudeMode>,
    shape: ShapeId,
    joints: Vec<f64>,                  // legs, gimbals, parachute
    engines: Vec<EngineFx>,            // pressures, mixture, flow, propellant, health
    nodes: Vec<(NodeId, f32)>,         // kelvin
    air: AirFx,                        // heat flux, Mach, dynamic pressure
    contacts: Vec<FramePos>,
}
```

Body data comes from `StaticData`. The camera belongs to the shell, so Sun direction, eclipse fraction and air at the camera are not in the view: the shell calls pure functions of `sim-orbit` and `sim-atmosphere`. The Bench has no World and hands `helio-shape` output to the renderer.

**Truth.** Near the seat or Console in use, the outside view must show where things really are. Instruments show estimates ([../simulation/00-foundations.md](../simulation/00-foundations.md), section 7), and so does every view of anything farther away ([01](01-architecture.md), section 4). So `Seen` holds true poses in a type that instruments and Procedures cannot name, and drawn future paths use estimates (01).

**Display time** advances by frame time times warp, never past the newest view, and one 10 ms step behind it in Live and Fast. If the simulation is late it holds. Extrapolation is rejected: it draws contacts and staging wrongly.

| Drawn quantity | Rule |
|---|---|
| Position near the seat or Console in use | `state(object, display_time)` from the true segments in `Seen`, in every regime |
| Position in the orbit and Solar System views, and of anything farther away | The estimated path in `View` at display time, with its band and the age of the last signal. A loss not yet reported isn't drawn. In a Pull-Back the change from true to estimated comes where the craft is smaller than its marker |
| Attitude | Live and Fast: interpolate between the views around display time, same id, in one frame. Coast and Campaign: the declared attitude mode |
| Joints, temperatures, effect inputs | Interpolate when both views hold the id, otherwise hold |
| New or ended objects | Drawn only while display time is inside `alive`, so staging switches at the split time |

**Crates** ([01](01-architecture.md), section 3). `helio-view` and `helio-seen` (view types), `helio-tiles` (tile selection and streaming order, no graphics dependency), `helio-render` (passes). None depends on `helio-command` or `helio-core`, so none can build or send a Command.

## 3. Coordinates and depth

**Decision.** The processor subtracts the camera position from each object's position in 64-bit floating-point numbers (f64), through the nearest shared frame, and sends the graphics card 32-bit numbers (f32). One 32-bit float depth buffer (each pixel's distance) serves the whole scene, reversed (1 at the near plane, 0 at infinity), with the near plane at 0.1 m and no far plane.

**Reason.** Both errors grow with distance, as a pixel does (our calculations):

| Quantity | Value |
|---|---|
| f32 position and depth steps | 6 to 12 × 10⁻⁸ of the distance: 1 cm at 100 km, 5 cm at 400 km, 12 km at 1 AU |
| One pixel at 4K, 60° vertical view, image center | 5.35 × 10⁻⁴ of the distance |

The camera is stored as (frame, f64 offset) in the nearest frame, because f64 positions measured from the Solar System's center step by 3.9 mm at 120 AU. The cockpit camera stays 0.16 m from any panel (at 60° and 16:9), keeping the near plane's corners clear.

**Rejected.** f64 in shaders (Apple's Metal has none). Logarithmic depth (it disables early depth rejection).

## 4. Draw order

Opaque surfaces are drawn front to back: cockpit, vehicles and Site, terrain and ocean, far bodies (spheres, then points with phase-correct brightness), Sun and stars. Translucent passes follow, back to front:

1. Atmosphere, over everything behind it, so the Moon and stars redden near the horizon.
2. Rings, then clouds and plumes in one reduced-resolution pass that steps along each view ray (ray marching) in depth order, so a cloud dims a plume behind it. It stores transmittance (the fraction of light passing) and mean depth per pixel.
3. Sorted particles, dimmed by that transmittance when behind that depth.
4. Exposure, anti-aliasing, glare, the tone curve and reduced flash (section 8), which finish the scene.
5. Trajectories and other marks over the world, then the interface.

**Marks over the world come after the scene is finished,** because they are instruments: neither the eye nor fog, glare or blur may change them ([principles of the direction](../direction/00-principles.md), section 2, and IFC-06). A mark's shader reads the scene's depth buffer, which is kept for it, and leaves out what a body in front hides. It takes the depth at the mark's own place without the shift that anti-aliasing gives each frame, so the end of a line that goes behind a body does not tremble. Its edges are smoothed in the shader.

## 5. Planet surface

### 5.1 Structure

**Decision.** Each body is a cube projected onto its reference ellipsoid. Each face is a quadtree: a square tile that splits into four children, level by level. A tile carries 256 × 256 texels (texture samples). The processor splits a tile when a texel would cover more than k pixels:

```
split(tile) = tile_width / 256 > k * distance * pixel_angle     // k = 1 Recommended, 2 Minimum
```

Tiles share one 33 × 33 vertex grid. Vertices slide toward the parent level's heights over the outer 30% of each level's range (the CDLOD method), so level changes do not pop. Skirts below tile edges hide cracks.

**Reason.** It needs only basic shaders, and selection is testable without a graphics card.

**Rejected.** Concurrent binary tree bisection (its 2024 demonstration uses shader f64 and 64-bit atomics; we found no license file). Mesh-shader terrain (fails on software Vulkan in wgpu). Terrain generated on the graphics card (8 of KSP2's 10 costliest calls, by its team's report).

| Level (Earth) | Tile width | Texel | Content |
|---|---|---|---|
| 1 | 5,000 km | 19.5 km | Cube map resolution |
| 9 | 19.5 km | 76 m | Last level of the 60 m base data |
| 10 | 9.8 km | 38 m | Optional 30 m pack |
| 15 | 305 m | 1.2 m | 1 m data at selected sites |
| 22 | 2.4 m | 0.9 cm | Deepest level; procedural |

At 4K, 60 m data is as fine as the screen down to 112 km altitude, 30 m data to 56 km and 1 m data to 1.9 km. Below that, detail is synthesized.

### 5.2 Height truth

**Decision.** `helio-terrain` has one truth and a second function for drawing only.

```rust
// Physics. Finest data plus all procedural detail; never coarser data.
fn height(store: &TileStore, body: BodyId, terrain: TerrainId, face: u8, u: f64, v: f64)
    -> Result<f64, Missing>;        // names the tile to load
// Drawing. That level's filtered tile plus detail at least two grid spacings wide.
fn fill_tile(store: &TileStore, tile: TileId, out: &mut [f32]) -> Result<(), Missing>;
```

- The disk holds every level prefiltered, so filling a coarse tile reads one height tile.
- `TileStore` is part of `StaticData`. The shell's streaming threads, or the harness, fill it; the core never reads files. `Missing` makes `advance` return early and the clock wait.
- Physics pins the data tiles around every vehicle below 2 km height, requested along its predicted path. The render cache cannot evict them.
- Height tiles are lossless and decode to the same integers on every machine.
- `height` holds what is drawn, on every body. It has generated detail only on a body with close detail, because only there is any drawn. On such a body that isn't landable yet, the recipe for detail stops at the size that a footpad would show (simulation document 09), because nothing gives way under it. The recipe is part of `TerrainId`. Where the release ships no heights, it is the reference surface, which for a small body drawn from a shape model is that model. So a vehicle on a world that isn't landable yet stands on the ground the player sees ([02](02-simulation-runtime.md), section 8).
- A foot is one point to the contact model. On a slope a flat pad would show its edge off the ground, 8 cm for a pad of 0.94 m on 10°, so the picture turns each pad to the slope that the contact found under it.
- `TerrainId` includes the hash of height data and detail recipe. A campaign keeps its heights until the player adopts a later release's content ([06](06-content-and-assets.md), section 7), such as the first heights of Mars. An optional height pack changes only its color.

**The 5 cm rule.** The truth has no feature narrower than 15 cm. Tiles within 15 m of a contact point (about 125 per vehicle) are forced to level 22 with a 65 × 65 grid (3.7 cm spacing) and no sliding. There the drawn surface, including shading detail physics ignores, is within 5 cm of `height`. Elsewhere the target is 2 pixels.

The graphics card synthesizes normals and materials per tile from land cover, height, slope, latitude and season. For the ocean, at most 24 swell components are truth and added chop stays under 5 cm.

### 5.3 Tiles and memory

On disk a tile is 16-bit heights, AVIF color (measured 0.5 to 1.0 bits per pixel) and land-cover classes. In graphics memory it is RGBA8 color (256 KB), a synthesized RG8 normal (128 KB) and 33 × 33 own and parent heights: about 0.40 MB per slot in the atlas, a set of texture arrays with our own least-recently-used table.

**Height codec, first choice.** Per-tile offset and scale, 16-bit differences from a neighbor predictor, then Zstandard. Targets: steps of 0.25 m (base data) and 0.02 m (1 m sites), decoding at 100 megapixels per second per thread, 1 ms to fill a tile. The only size measured is 3.0 bits per pixel (JPEG XL lossless, 2 m steps, rugged 90 m terrain); finer steps cost more. Measuring this is the first terrain task.

Tile counts are from our selection script on an Earth-size sphere (±30%):

| Part | 4K, k = 1 | 1440p, k = 1 | 1080p, k = 2 |
|---|---|---|---|
| View plus 25% margin, near the ground | 1,500 | 730 | 200 |
| All-round ring two levels coarse | 420 | 210 | 100 |
| Contact tiles, two vehicles | 250 | 250 | 250 |
| Preload of a selected target, one level coarse | 530 | 300 | 130 |
| **Slots provided** | **2,816** | **1,536** | **768** |
| Atlas memory | 1.13 GB | 0.61 GB | 0.31 GB |

Every body also keeps a cube map (6 × 512², color and coarse height, about 7 MB) in graphics memory at all times: about 150 MB for 21 bodies. Where the release ships no height tiles for a body, its cube map holds no height either, so the body is drawn on the reference surface that physics uses as its ground ([01](01-architecture.md), section 4). A body uses atlas slots only while its cube map texels exceed a pixel, for Earth inside 36,000 km.

## 6. Streaming

Rates depend on speed divided by altitude. A planning simulation (4K, all directions, 25% margin) gave peaks of 128 tiles per second for entry from orbit and 360 for a steep ballistic entry. At 3.0 bits per pixel for height and 1.0 for color those are 4.2 and 11.8 MB/s. That is for height steps of 2 m. At our target of 0.25 m the steep entry could reach 21 MB/s, just over the limit in REN-08, so X-09 ([09](09-risks-and-first-experiments.md)) settles both. A solid-state disk is required.

1. Requests are ordered by time until needed: inside the camera's view first, coarse before fine.
2. Selecting a target starts loading its tiles one level coarse. The tiles under a surface target at every level (about 72) load before the first frame there, so a craft never floats or sinks; the old place stays on screen meanwhile.
3. Tiles are requested along the predicted trajectory 2, 5 and 10 s ahead.
4. Reading, decoding and filling run on worker threads; at most 24 tiles are uploaded per frame.
5. Under time warp, requests are capped at 400 tiles per second (target), dropping the finest first.
6. A fast head turn falls back on the all-round ring.

"Playable detail": every visible tile within one level of its target, contact tiles complete.

**Cold jump at 4K: about 1,500 tiles, 49 MB.** On four threads, color decode takes 0.5 s (AVIF measured at 48 to 59 megapixels per second per thread, ±50%); height decode 0.25 s at target, or 1.2 to 2.0 s at the only rate measured (JPEG 2000); filling 0.4 s at target. Upload takes 1.0 s at 60 frames per second. Synthesis is unmeasured, so the 4 s rule is not yet shown.

## 7. The Pull-Back

**Decision.** The camera is (anchor frame, f64 offset, direction, distance). Distance changes at 0.5 s per factor of ten (target), so 0.2 m to 150 AU takes about 7 s, and can stop anywhere. The anchor moves up the frame tree by blending positions in the shared parent frame. A separate map scene was rejected as a loading boundary. With reduced motion on (game design 8.7), this and every other large camera move is a short fade to the end view, once its tiles are loaded. `Attend` is still stamped when the full move would have ended, so the setting gives no head start. A full move to another place, out and in again, is sped up to take 4 s at most (game design 14.3).

During the move, selection uses k = 4, about one sixteenth of the tiles, and the destination's tiles load first. The move slows before showing a tile more than one level coarser than that. After a stop the view reaches playable detail within 1 s.

**Trajectories.** Each path is a ribbon of constant pixel width, subdivided until its gap to the true curve is under 0.25 pixel, with a vertex at the craft. Vertices are f64 and the camera is subtracted every frame. A path is rebuilt on a worker thread when its prediction changes or the camera's distance to it changes by over 20%. Target: 100,000 vertices in 1 ms of processor time per frame.

## 8. Atmosphere, clouds, light

| Feature | Decision |
|---|---|
| Atmosphere | Hillaire 2020 through Bevy's ray-marched mode, parameters from `sim-atmosphere`; Bruneton 2017 offline as test reference. Our own pass if Bevy's fails REN-13 |
| Cloud field | One field owned by `sim-atmosphere`: monthly average cloud maps and launch weather, broken into individual clouds by noise seeded from campaign seed, place and time, drifting with wind |
| Shell clouds (default) | Two or three stacked shells sampling the field, with parallax and shadows; crossing a deck is fog |
| Volumetric clouds (Later) | Ray-marched below 30 km from the same field, at reduced resolution, reusing earlier frames (reprojection) |
| Eclipses | Sun as a disk, spherical occluders, analytic penumbra |

**The join is unsolved.** With one field, coverage can be made to match, but lighting and parallax differ between shell and volume across the 60 to 30 km cross-fade, and reprojection is weakest at rocket speed.

**Exposure.** Light is computed in physical units and scaled by the exposure before it is written to 16-bit float targets. Sunlight spans 23.4 photographic stops between 0.3 and 1,000 AU. "Eye" exposure closes down within about a second and opens again much more slowly, by the figures of the [art direction](../direction/10-art.md), section 1.2, so stars vanish beside sunlit surfaces; "Camera" exposure is manual. Reduced flash (game design 8.7) is a last pass over the finished scene that limits how fast it may brighten. It changes no light, exposure or instrument value. The interface is drawn over the scene and isn't held back, because a warning or the answer to an input may not come late. With reduced flash on, nothing on it blinks more than once a second, and a surface that covers more than a tenth of the screen fades in and out over at least half a second. REN-26 is measured on the finished picture, interface included.

**The tone curve** is our own, one for every scene: the function `film` in `crates/helio-render/shaders/tone.wgsl`. It is an S-shaped curve on the logarithm of light. A fifth of the color is taken out before it and put back after it, so a hot source goes white in the middle and keeps its color at the edge. Its shape and its strength of color come from AgX, a look by Troy Sobotka, in the short form of Benjamin Wrensch ([license](../../LICENSES/MIT-minimal-agx.txt)). The rest is tuned by judgment. Puyang saw it in the clip of the night firing and liked it (29 December 2026). ART-22 will test it at the Stand. How that check measures hue is still open, because a color turns on its way to white here, by more than the 5° that ART-22 allows if Oklab is the measure, and an orange most of all, toward yellow ([art direction](../direction/10-art.md), open points). The eye's own part, night vision and local adaptation, comes before the curve and isn't part of it. Whoever changes the curve changes every reference picture, so Puyang sees the new look first.

## 9. Physics-driven effects

Each effect is a pure function of view quantities; none feeds back.

| Effect | Inputs | Technique | Stage |
|---|---|---|---|
| Engine plume; separation and abort motors | `EngineFx`, ambient pressure | Ray-marched volume in an envelope that widens as exit over ambient pressure rises; shock diamonds on both sides of matched pressure, fading when strongly under-expanded; lights its surroundings | Stand |
| Pad smoke, steam, dust | Plume pressure on the ground (`sim-surface`), wind | Compute-shader particles, up to 1 million (target) | Stand |
| Heat shimmer | Exhaust temperature, air density | Screen-space refraction | Stand |
| Burst and fireball | `VisualEvent` with energy and propellant masses (`sim-failure`) | Volume and particles; debris follows its own trajectories | Stand |
| Parachute | Inflation in `joints` | Parametric canopy | Seat |
| Splash and wake | Impact velocity, `SeaState` | Particles and foam | Seat |
| Hot surfaces | `nodes` | Black-body glow, scorch per serial number | Seat, if heating shows any |
| Entry plasma | `AirFx` | Glowing shock layer and wake | Orbit and return |

## 10. Vehicles, consoles, sky

**Vehicles.** [06-content-and-assets.md](06-content-and-assets.md) owns meshes, detail levels, lettering and regeneration times. The renderer picks the level with error under one pixel, merges a distant vehicle into one draw, and shows the old mesh until a new one is ready.

**Consoles.** Every instrument is a vector display list drawn by one batched 2D renderer: to the screen in the Console, or into a shared atlas (4,096² Recommended, 2,048² Minimum) that cockpit panels sample. Target: 300 live instruments in 0.8 ms, redrawn only on visible change. Text under 9 pixels high switches to a simplified face. Rejected: one render target per instrument.

**Sky.** Naked-eye stars are points with physical brightness; the catalog is provisional until 06 clears its license.

## 11. Passes, budget and testing

**Depends on the engine choice.** With Bevy 0.20 we use its lighting and shadows and add the passes marked "Ours". Unreal would supply more of them, with terrain as a custom mesh component. No setting changes physics, scale or instrument readings. No render pipeline is created after the main menu, because shader compilation causes hitches.

Targets in milliseconds. One scene is timed so far, the night engine on Puyang's Mac mini, and its plumes, particles and shimmer take 7.7 ms at Recommended and 4.0 at Minimum, more than their row ([measured](x01-night-engine.md#what-it-costs)). The other rows are unproven. Resolutions are our assumption; [08-platforms-and-performance.md](08-platforms-and-performance.md) defines the machines.

| Pass | Source | Recommended, 1440p, 60 fps | Minimum, 1080p, 30 fps |
|---|---|---|---|
| Tile synthesis and uploads | Ours | 1.0 | 1.5 |
| Shadows | Bevy | 1.5 | 2.5 |
| Vehicles, cockpit, Site | Bevy | 2.0 | 4.0 |
| Terrain | Ours | 2.0 | 4.0 |
| Ocean | Ours | 0.7 | 1.2 |
| Atmosphere | Bevy, extended | 0.8 | 1.5 |
| Clouds | Ours | 2.0 | 1.0 |
| Plumes, particles, shimmer | Ours | 2.0 | 3.5 |
| Console atlas | Ours | 0.8 | 1.5 |
| Far bodies, sky, trajectories | Ours | 0.6 | 1.0 |
| Exposure, glare, tone curve, anti-aliasing | Ours | 1.5 | 2.5 |
| Interface | Bevy | 0.5 | 1.0 |
| Headroom | | 1.3 | 8.1 |
| **Total** | | **16.7** | **33.3** |

Terrain is the first row to measure: about 500 tiles and 1 million triangles in view at 1440p (twice that at 4K), plus up to 1 million per vehicle in contact.

**Testing without a graphics card.** Software Vulkan draws on the processor. One simple Bevy scene took 0.9 s per frame at 720p. Our night plume and a throwaway patch of terrain with clouds, air and dust took up to 10.4 s for the first picture at 640 × 360 and about 1 s or less for each later one, with the same pixels on six processor models (X-04, [evidence](evidence/x04-software-pictures.md)). Image tests use 640 × 360, fixed-step volumes and 10,000 particles, limited to 12 s per frame (target, as in [07](07-testing-and-build.md)). The real terrain and the sea are still to be timed.

## Acceptance checks

SV: software Vulkan. CPU: no graphics needed. GPU: real hardware.

| Id | Statement | Runs on |
|---|---|---|
| REN-01 | A scenario gives the same World hash with rendering on and off. | CPU |
| REN-02 | The build fails if `helio-render`, `helio-tiles`, `helio-view` or `helio-seen` depends on `helio-command` or `helio-core`. | CPU |
| REN-03 | At 1 m, 100 km, 1 AU and 1,000 AU, f32 projected positions are within 0.01 pixel of an f64 reference at 4K. | CPU |
| REN-04 | Surfaces 50 cm apart at 400 km and 10 cm apart at 100 km draw in the correct depth order. | SV |
| REN-05 | For 10,000 random cameras, no selected tile above the deepest level has a texel over k pixels, and neighbors differ by one level at most. | CPU |
| REN-06 | Height tiles decode to identical bytes on x86-64, ARM64 and WebAssembly. | CPU |
| REN-07 | With cameras at 2 m, 200 m and 2 km at both settings, drawn triangles are within 5 cm of `height` on a 5 cm grid over contact tiles, and within 2 pixels at 10,000 random points elsewhere. | CPU |
| REN-08 | On recorded entry paths at 4K, the atlas stays within 2,816 slots, requests within 20 MB/s and 400 tiles per second, and no visible tile stays over one level coarse beyond 0.5 s. | CPU |
| REN-09 | A jump to a surface target reaches playable detail within 4 s unselected, or 1 s when selected 3 s before, with no frame over 50 ms. | GPU |
| REN-10 | No render pipeline is created after the main menu. | SV |
| REN-11 | A Pull-Back from a switch to Earth's limb and back (150 AU from Orbit and return) keeps every matrix finite, Earth's center within 0.5 pixel of the ephemeris and every tile within one level of its k = 4 target, and reaches playable detail within 1 s of stopping, with no frame over 50 ms. | SV; timing GPU |
| REN-12 | Through eclipse entries and exits, a white card at the vehicle has brightness, as a fraction of full sunlight, within 0.02 of the sunlit fraction from `sim-orbit`. | SV |
| REN-13 | Atmosphere images at six fixed views score under 0.05 (our starting value) against the offline reference on FLIP, a perceptual difference measure. | SV |
| REN-14 | A gray card facing the Sun displays within one stop of mid-gray at 0.3, 1, 30 and 1,000 AU. | SV |
| REN-15 | Plume width rises monotonically as ambient pressure falls to vacuum, and is zero at zero mass flow. | CPU |
| REN-16 | At 100 frames along a recorded Pull-Back, each ribbon is within 0.25 pixel of the f64 trajectory at 1,000 points, with a vertex at its craft. | CPU |
| REN-17 | With 300 instruments in view, each shows text at least 9 pixels high or its simplified face, and the atlas does not overflow. | SV |
| REN-18 | Every pass runs with shader f64, 64-bit atomics, mesh shaders and ray queries unavailable. | SV |
| REN-19 | Each pass stays within its budget row in `bench/stand-firing`, `bench/pad-liftoff`, `bench/entry-60km` and `bench/cockpit-300`. | GPU |
| REN-20 | Normals read back from the graphics card are within 5° of finite differences of `fill_tile` heights. | SV |
| REN-21 | At 1x, 10x and 100,000x, and across a decoupling (from the Docking prototype also a scene join), every craft drawn from `Seen` is within 0.25 pixel of `state(object, display_time)` and inside its `alive` interval, and every craft drawn from `View` is within 0.25 pixel of its estimated path. Breaking up a distant probe changes neither `Seen` nor `View` before its signal could arrive. | CPU |
| REN-22 | A 90° look in 0.3 s from a cockpit on the pad shows no tile over two levels coarse, reaches one level within 0.5 s and target within 1.5 s. | CPU; timing GPU |
| REN-23 | Atlas plus cube map memory is within 5% of the section 5.3 figures. | SV |
| REN-24 | Installing a height pack leaves a saved campaign's World hash unchanged. | CPU |
| REN-25 | On a recorded low pass of the Moon and of Jupiter, and at a height of six radii (our choice) above every other listed body, no texel of the selected tiles or cube map covers more than k pixels at 4K. A point in an unmapped area shows the label. | CPU; label SV |
| REN-26 | With reduced flash on, a recorded ignition, staging and burst show at most three flashes in any second, as WCAG 2.3.1 defines a flash (our choice of measure). Reduced flash and reduced motion, on or off, give one World hash for the same commands. | SV |

## Open questions

| Question | Who decides |
|---|---|
| Does the cloud join pass review at rocket speed, or do shell clouds stay? | Executive producer, on a build |
| Should the near plane move from 0.1 m to 0.02 m? Reversed depth loses no precision, and cockpit cameras could come closer. | Technical director |

## Sources

- Our measurements: 4-core cloud machine, Intel Xeon 2.8 GHz, Mesa software Vulkan, Bevy 0.20.1; streaming simulation and codec timings with imagecodecs 2026.11.11 on public sample rasters. All ±50%.
- CDLOD: https://raw.githubusercontent.com/fstrugar/CDLOD/master/README.md
- Concurrent binary tree terrain: https://arxiv.org/html/2407.02215v1 and https://raw.githubusercontent.com/AnisB/large_cbt/main/README.md
- KSP2 terrain cost: https://forum.kerbalspaceprogram.com/topic/214806-developer-insights-18-graphics-of-early-access-ksp2
- wgpu features: https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/wgpu-types/src/features.rs
- Hillaire 2020: https://raw.githubusercontent.com/sebh/UnrealEngineSkyAtmosphere/master/LICENSE ; Bevy's version: https://raw.githubusercontent.com/bevyengine/bevy/main/crates/bevy_pbr/src/atmosphere/mod.rs
- Bruneton 2017: https://raw.githubusercontent.com/ebruneton/precomputed_atmospheric_scattering/master/LICENSE
- Volumetric cloud reprojection limits: https://raw.githubusercontent.com/takram-design-engineering/three-geospatial/main/packages/clouds/README.md
- Bevy image tests on software Vulkan: https://raw.githubusercontent.com/bevyengine/bevy/main/.github/workflows/example-run.yml
- FLIP: https://raw.githubusercontent.com/NVlabs/flip/main/README.md
- Simulation requirements: [../simulation/00-foundations.md](../simulation/00-foundations.md)
