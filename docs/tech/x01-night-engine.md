# X-01: one engine firing at night

How the first playable piece is put together, for the people and agents building it.
It answers experiments X-01 and X-03 in [09](09-risks-and-first-experiments.md): a rocket engine test
at night, run live on a Mac mini (M6, 16 GB), that Puyang would put in the trailer.

## What it must look like

Three photographs of real tests, and a list of what they show, are in the project folder
`/mnt/project-files/reference/night-engine-firing/` (README.md). The list is the bar.
The engine burns liquid oxygen and 75% ethyl alcohol, 93 kN, like the 1951 Viking engine:
a see-through jet with bright shock diamonds, thin orange edges, no black smoke, and a very large
cloud of steam from the deluge water, lit from inside.

## Scene

Meters, y up, origin on the ground under the nozzle. The jet points down, hits a water-cooled steel
bucket and leaves along +x through a concrete trench. Cameras stand on the +z side.
`StandLayout` in `helio-shape` holds every number that two parts share. Add to it, but tell the
integrator before changing a number.

## Parts and owners

| Part | Where | Reads | Gives |
|---|---|---|---|
| Stand, engine, site geometry | `helio-shape`, `shaders/materials.wgsl` | - | `build_scene` |
| Engine and stand simulation | `sim-propulsion`, `helio-command`, `helio-view`, `helio-core` | - | `Seen`, `View` through `Runner` |
| Fire | `helio-render-plume`, `passes/plume.rs`, `shaders/plume*.wgsl` | `Seen` | the jet, 16 emitters |
| Steam | `passes/steam*.rs`, `shaders/steam*.wgsl` | emitters, solids | the cloud, its light |
| Surfaces, light, lens, screen | the rest of `helio-render` | all of it | the picture |
| Sound | `helio-audio` | `Seen` | samples |
| Window, buttons, benchmark, browser | `helio-game`, `helio-web`, `xtask` | all of it | the program |

## One frame

1. `Renderer::advance(&Seen, dt)`: exposure, emitter brightness, wetness.
2. Steam: move the grid, then light it.
3. Solid scene into the G-buffer, twice: from the camera, and mirrored in the wet ground at half size.
4. Surfaces lit by 16 emitters (static cube shadow maps), 8 lamps, moon, sky, bounced light, the cloud.
5. The jet, marched at full size, over the surfaces.
6. Steam and air, marched at half size in two layers: in front of the jet and behind it.
7. Heat shimmer, averaging over frames, bloom, exposure, film curve, grain.

Light is photometric (candela, lux, cd/m²) and linear Rec. 709. Anything written to a 16-bit float
target is multiplied by `frame.exposure` first.

## Rules for everyone

- Only what WebGPU promises by default: at most 4 bind groups, 16 sampled textures and 4 storage
  textures per stage, no 64-bit floats in shaders, read-write storage only for r32float.
- `helio-render` depends on `helio-seen` and foundations, never on `helio-command` or `helio-core`.
- Core crates (`helio-*` below the shell, `sim-*`) are `no_std`, take math from `helio-math`, use f64,
  ordered containers, no clocks and no random source except seeded ones.
- Files stay under 800 lines, functions under 60. Clear names, few comments, no unused options.
- Costs: at Minimum the whole frame has 33 ms on the Mac mini at 1080p; aim for half of that.
- Look at every picture you make. `cargo run --release -p helio-shot -- --out out/x.png --camera hero`.
  `HELIO_SHADERS=crates/helio-render/shaders` reads shaders from disk, so a change needs no rebuild.
