# helio-ui

The control room without its drawing: what the switch does, what the gauges say, where the cameras stand, how a benchmark is run and judged. The desktop game and the browser draw the same things from here.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md) section 3, the [game design](../../docs/design/game-design-document.md) 5.7 (committing) and 8 (interface), and the direction sheet for the night firing.

| Module | Holds |
|---|---|
| `switch` | Lift the guard, then throw the switch. The same key cuts off |
| `strip` | Chamber pressure against time, painted pixel by pixel: predicted dashed, spread hatched, measured solid |
| `gauges` | Label, number and unit of the few values worth watching |
| `captions` | Which line of the control room's loop is shown, and for how long |
| `camera` | The seven places, the slow drift, and walking about |
| `take` | "Three seconds": where the camera is at each moment |
| `benchmark`, `frame_times` | The script of experiments X-03 and X-14, and what their numbers mean |
| `picture_size` | Pixels drawn for a window of any size |

**Rules**
- Reads instruments (`helio-view`) and never the true state (`helio-seen`). `cargo xtask deps` holds this.
- No window, no graphics and no clock. Time comes in as an argument, so everything has a test.
- Whatever color says, words or line style say too.

**Not here yet:** settings that last, other languages, keys the player can change.
