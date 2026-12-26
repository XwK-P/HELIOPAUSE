# Libraries we use

One short page or row for each library written by someone else: what it is for, why this one, and what we would do without it. Versions are exact and in `Cargo.toml`. A version is adopted once it is 14 days old, unless it fixes a security hole ([docs/tech/07](../tech/07-testing-and-build.md), section 9).

| Library | License | Used by | Why this one | Without it |
|---|---|---|---|---|
| `libm` 0.2.16 | MIT | The core, through `helio-math` only | Gives the same bits on every computer, because it is ordinary Rust and calls nothing of the machine's own. Kept by the Rust project | Copy the dozen functions we call |
| `serde_json` 1.0.154 | MIT or Apache-2.0 | `xtask` only | Reads what Cargo says about our manifests. Never part of the game | Parse the manifests ourselves |
| `bevy` 0.20.1 | MIT or Apache-2.0 | `helio-game` | Window, input and the interface over the picture, on every desktop system. Only those parts are switched on: our own renderer draws the scene, on the graphics device that Bevy opens. The choice itself is in [docs/tech/00](../tech/00-engine-decision.md) | `winit` and a small interface of our own, as in the browser |
| `wgpu` 30.0.2 | MIT or Apache-2.0 | `helio-render`, `helio-shot`, `helio-game`, `helio-web` | One graphics interface over Metal, Vulkan, DirectX and WebGPU. There may be only one version, the one Bevy uses | A renderer per system |
| `glam` 0.33.2 | MIT or Apache-2.0 | Drawing, the interface and the programs. Never the core | Vectors and matrices as Bevy and shaders want them | Our own |
| `bytemuck` 1.25.2 | Zlib, MIT or Apache-2.0 | `helio-render` | Hands plain numbers to the graphics card without unsafe code of ours | Copy them field by field |
| `cpal` 0.18.2 | Apache-2.0 | `helio-game` | Opens the speakers on macOS, Windows and Linux and asks for samples. Bevy's own sound plays files, and ours is computed | Bevy's sound with a source of our own, which uses `cpal` too |
| `png` 0.18.1 | MIT or Apache-2.0 | `helio-shot`, `helio-game` | Writes pictures of checks and saved takes | A picture format without compression |
| `pollster` 1.0.3 | MIT or Apache-2.0 | `helio-shot` | Waits for the graphics card in a program without a window | Ten lines of our own |
| `wasm-bindgen` 0.2.130 | MIT or Apache-2.0 | `helio-web` | Connects Rust to the page. `wgpu` needs it in a browser anyway. The tool `wasm-bindgen-cli` must have the same version | None for WebGPU |
| `wasm-bindgen-futures` 0.4.80 | MIT or Apache-2.0 | `helio-web` | Lets Rust wait for the browser's graphics card without blocking the page. Part of `wasm-bindgen` | Callbacks by hand |
| `web-sys` 0.3.107 | MIT or Apache-2.0 | `helio-web` | The browser's own functions by their names, here only the canvas. Part of `wasm-bindgen` | Declare each function ourselves |

## Fonts

Both are in `crates/helio-ui/fonts`, with their licenses, and go into the program and the page.

| Font | License | Used for | Why this one |
|---|---|---|---|
| B612 Regular | SIL Open Font License 1.1 | Every readout, choice and caption | Drawn for the screens of aircraft cockpits: digits of equal width, and letters that can't be mistaken for each other |
| Barlow Light | SIL Open Font License 1.1 | The title | Quiet and wide, from the lettering of road signs and machine plates |
