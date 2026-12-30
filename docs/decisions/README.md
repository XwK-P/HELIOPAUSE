# Libraries we use

One short page or row for each library written by someone else: what it is for, why this one, and what we would do without it. Versions are exact and in `Cargo.toml`. A version is adopted once it is 14 days old, unless it fixes a security hole ([docs/tech/07](../tech/07-testing-and-build.md), section 9). Cargo refuses a younger one by itself (`.cargo/config.toml`). `cargo xtask libraries` refuses one without a line here, and any library, also one that another brings along, whose license is not on the list in `xtask/src/spdx.rs`. `cargo xtask advisories` refuses one with a known security hole. What we accept in spite of a warning is listed there with the reason. A library we patched lies in `third_party/` and needs its line and a good license like any other.

`cargo xtask` stops when `Cargo.lock` doesn't fit the manifests, so that nobody forgets it. After a change to them run `cargo check` first, and commit the file.

The [list of checks we loosened](checks.md) is beside this page.

| Library | License | Used by | Why this one | Without it |
|---|---|---|---|---|
| `libm` 0.2.16 | MIT | The core, through `helio-math` only | Gives the same bits on every computer, because it is ordinary Rust and calls nothing of the machine's own. Kept by the Rust project | Copy the dozen functions we call |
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
| `serde_json` 1.0.157 | MIT or Apache-2.0 | `xtask`, the register of checks, the tests in `conformance/`, `helio`, and the two example programs of `helio-ui-console`: the one that those tests start, and one that draws a panel | Reads what Cargo says about our manifests, and what tests report. The headless program talks in lines of JSON. Never part of the game | Parse the manifests ourselves |
| `proc-macro2` 1.0.107 | MIT or Apache-2.0 | `xtask` only | Tells `syn` which line a piece of code stands on. Part of `syn` in all but name | Report the file and not the line |
| `serde` 1.0.230 | MIT or Apache-2.0 | The register of checks, `xtask` and `helio` | Turns text files into our own types and refuses a key we don't know, so a misspelled limit can't be overlooked. The standard way in Rust | Read and check every key by hand |
| `sha2` 0.11.3 | MIT or Apache-2.0 | `xtask`, and the test that fetches the reference data anew | Checksums of downloaded data and of files in the license ledger, the same as every other tool computes. Kept by the RustCrypto project | Call a different program on each system |
| `syn` 3.0.10 | MIT or Apache-2.0 | `xtask` only | Reads Rust code as the compiler does, so a limit hidden in an acceptance test is found however it is written. Nearly every macro in Rust is built on it | Search the text, which is easy to get around by accident |
| `toml` 1.2.3 | MIT or Apache-2.0 | The register of checks, `xtask`, the test that fetches the reference data anew, and `helio` for its scenarios | Reads the format of our own data files, and says where a mistake is. The one Cargo's own team keeps | Write the data files in JSON, which can't hold comments |

## For the scripts beside the documents

The scripts in the folders `checks` under `docs/` calculate the numbers of our documents again. Most need only Python. The others use these two, which are no part of the game. `.github/python.txt` has the exact versions with their checksums, and GitHub's machines install those. For the same ones on your machine: `python3 -m pip install --require-hashes -r .github/python.txt`.

| Library | License | Why this one | Without it |
|---|---|---|---|
| `numpy` 2.5.3 | BSD-3-Clause, with parts under 0BSD, MIT, Zlib and CC0-1.0 | Calculates whole tables at once, so a script takes seconds where plain Python takes minutes | Plain loops, and long waits |
| `scipy` 1.18.1 | BSD-3-Clause | Follows motion through time and finds where a curve crosses zero. Many people have tested it, and it shares nothing with our own code | Write these ourselves, and prove them first |

## Fonts

Both are in `crates/helio-ui/fonts`, with their licenses, and go into the program and the page.

| Font | License | Used for | Why this one |
|---|---|---|---|
| B612 Regular | SIL Open Font License 1.1 | Every readout, choice and caption | Drawn for the screens of aircraft cockpits: digits of equal width, and letters that can't be mistaken for each other |
| Barlow Light | SIL Open Font License 1.1 | The title | Quiet and wide, from the lettering of road signs and machine plates |
