# helio-ui

The control room without its drawing: what the switch does, what the gauges say, where the cameras stand, how a benchmark is run and judged. The desktop game and the browser draw the same things from here.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md) section 3, the [game design](../../docs/design/game-design-document.md) 5.7 (committing) and 8 (interface), and the direction sheet for the night firing.

| Module | Holds |
|---|---|
| `screen` | `Screen`, the one trait of every page and Console: what it is shown, what the hand does, what it draws, and what it asks for |
| `draw` | Shapes, lettering, colors, and the closed list of what a drawn piece is there for |
| `frame` | What stands around every place: place, clock, "Run to…" and the alerts |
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
- The same `Given`, window and preferences give the same drawing. A test reads a screen by roles and names (docs/tech/10, section 2.4) and never by its pixels.
- Whatever color says, words or line style say too.

`frame` and what every screen shares are **built by** `stand/console`. **Not here yet** for the night engine: settings that last, other languages, keys the player can change.
