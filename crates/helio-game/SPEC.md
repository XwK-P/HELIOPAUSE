# helio-game

The desktop program, `heliopause`. Bevy gives the window, input and interface; our own renderer draws the picture on the same graphics device; `helio-session` runs the test.

**Governed by** [docs/tech/00](../../docs/tech/00-engine-decision.md), [docs/tech/08](../../docs/tech/08-platforms-and-performance.md), and experiments X-01, X-03 and X-14 in [docs/tech/09](../../docs/tech/09-risks-and-first-experiments.md).

| Module | Does |
|---|---|
| `picture` | Our renderer inside Bevy's frame. It is built on its own thread, so the window answers meanwhile |
| `desk` | The session, the settings, and one step per frame |
| `input` | Keys and pointer into what was asked for |
| `interface` | Guarded switch, strip, captions, choices, benchmark card |
| `sound` | Our synthesizer on the speakers. Without any, the game is silent and goes on |
| `benchmark`, `timing` | X-03 and X-14: whole frames, processor time, time per pass, memory, two files |
| `recording` | A take saved picture by picture, with its sound |

**Use**
- `cargo run --profile play -p helio-game -- --help` lists the options. The `play` profile builds Bevy without its slow last step.
- On a Mac, `tools/mac-app.sh` makes `target/HELIOPAUSE.app`.
- On a machine without a graphics card: `--quick --window 640x360 --inside 320x180`.

**Rules**
- There is one `wgpu`, the one Bevy uses.
- The game never waits for sound, files or shaders.
- A new quality waits for the end of a test, because a new renderer starts without the cloud.
- A benchmark counts only pictures that were really drawn, and stops when the window is hidden.

**Not here yet:** a Record key (TOOL-04), settings that last, gamepads.
