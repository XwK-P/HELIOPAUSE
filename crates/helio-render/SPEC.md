# helio-render

Our renderer. It takes `Seen`, a camera and a target image, and draws one frame with `wgpu`. It doesn't know Bevy.

**Governed by** [docs/tech/03](../../docs/tech/03-rendering-and-planets.md), and for the first scene the [direction sheet](../../docs/direction/scenes/night-engine-firing.md). [docs/tech/x01-night-engine.md](../../docs/tech/x01-night-engine.md) says how a frame is put together.

| Part | Files |
|---|---|
| Frame order, exposure, quality | `lib.rs`, `view.rs`, `frame.rs` |
| The solid world, its shadows and the light it throws back | `scene.rs`, `trace.rs`, `passes/{gbuffer,shadows,bounce,lighting}.rs` |
| Fire | `passes/plume.rs`, `shaders/plume*.wgsl`, the tables of `helio-render-plume` |
| Steam: a small wind tunnel on the graphics card | `passes/steam*.rs`, `shaders/steam*.wgsl` |
| The eye: meter, averaging, glare, film curve | `passes/{meter,taa,glare,output}.rs` |
| Time per pass | `profile.rs` |

**Rules**
- Light is photometric (candela, lux, cd/m²) and linear Rec. 709 until the last pass.
- Images store light times `frame.exposure`, eight times darker than the screen, and `within_range` dims what they can't hold without changing its color.
- Only what WebGPU promises by default: 4 bind groups, 16 sampled textures and 4 storage textures per stage, no 64-bit floats, read-write storage only for `r32float`.
- `HELIO_SHADERS=crates/helio-render/shaders` reads shaders from disk, so a change needs no rebuild. `HELIO_KEEP=FOLDER` keeps the bounced light between runs.
