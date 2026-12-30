# helio-view

What the control room sees: readings, estimates, the plan, and what is asked of the player. Never the hidden truth.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 4, [docs/direction/30](../../docs/direction/30-interface.md), and for the pages [the Record](../../docs/design/record/README.md).

| Module | Holds |
|---|---|
| root | `View`: the clock, the Console's readings, the gate that waits, the Site with its jobs, stores and people. `Given` is everything that a screen may draw from |
| `console` | One article: its channels, its parts, the plan and its bands, the run, and the alerts |
| `bench` | A design with its lines, its figures and what moves them |
| `pages` | The pages of the Record |
| `night` | The night engine's instruments, until `stand/game` replaces it |

**Rules**
- A reading has its sensor's bias, noise and limits already in it, and its age.
- The interface and Procedures know the world only through this crate.
- It holds no finished words. A sentence is a `Phrase`, and `helio-content` has the text.
- It says only what changes. The name, the scale and the unit of a channel stand in the family file.
- What the agency can't know isn't here, so no page can give it away.
