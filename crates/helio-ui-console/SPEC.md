# helio-ui-console

Consoles: needles and switches that act only through views and commands. Today it generates one panel of round gauges and two-way switches from a list of channels. This is the trial panel of the groundwork, not the Stand's Console.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md), section 2 and CON-20 to CON-22, and [docs/direction/30](../../docs/direction/30-interface.md). What the tests ask of the panel is in [conformance/ground](../../conformance/ground/README.md).

**How it goes**
- `Panel::new` lays out the channels in the order of use, with dials as large as the text size leaves room for, or says why it can't.
- `show` replaces the last `ConsoleView`. `click`, `next` and `accept` are the player's inputs. The first and the last may return a `Throw`.
- `marks` is everything to draw, the lowest first, in pixels. `controls` is every place that answers to the player.

**Rules**
- What a panel draws follows from its channels, its size, the last view, the lifted guards and the focus, and from nothing else. A thrown lever stays where it is until a view moves it.
- A channel needs no code of its own. Only its unit and its scale tell gauges apart.
- Sizes in the code are pixels at 1080 lines and the default text size. No capitals are ever lower than 9 pixels (`sizes.rs`).
- Lettering is measured from the font itself (`lettering.rs`), so no word is drawn where it has no room. A panel with too many channels for its size is refused, not squeezed.
- A plan is hollow, its band hatched, a live value solid. Outside the band the needle is doubled and in the color of caution. A value past an end of the scale rests there beside an arrow, and the figure prints it.

**Trying it:** `cargo run --example panel` reads and answers lines of JSON. `cargo run --example picture < requests > panel.svg` reads the same lines and draws the last state.
