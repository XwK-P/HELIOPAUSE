# A throwaway landing

It asks one question of experiment X-08 in [document 09](../../docs/tech/09-risks-and-first-experiments.md): does the arithmetic that contact needs come out alike on every machine, down to the last bit? The orbits and the first engine have no contact. Nothing in the game uses this code, and nothing should: it was written to be compared.

By the models of [document 09 of the simulation](../../docs/simulation/09-surface-contact-and-landing.md), and with `helio-math`:

- **Four landings** of the lunar module at 1 ms a step (SRF-M2, M3 and M4). Pads stick to soil that gives way or slide on it, struts crush in stages, and the hull turns freely. Slopes of 0 to 12°, on lunar soil, a soft spot and wet clay.
- **A rover's wheels** on 8 soils and 6 slopes, with the slip found by 40 bisections (SRF-M8). In 11 of the 48 cases the wheel digs in: its slip ends just below 1, and its energy is a huge number without meaning.
- **Three dockings**, caught by springs and dampers in six directions (SRF-M11). A made-up turn mixes the directions, because the springs alone never would.

```
cargo run --release --locked --manifest-path prototypes/touchdown/Cargo.toml -- touchdown.txt
```

It takes less than a second. Of a landing it writes every number of its state every 50 ms, and the fingerprint of them after every step. A docking has the fingerprint of every step and its place at the end, and a wheel only its four results. The file has the form of the sheets of `conformance/same-bits`, so that program compares it too: `same-bits compare handed touchdown.txt`.

**It is not a tested model.** Its strokes and slides were only looked at to see that a landing looks like one.
