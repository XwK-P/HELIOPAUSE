# A throwaway patch of terrain

It asks one question of experiment X-04 in [document 09](../../docs/tech/09-risks-and-first-experiments.md): can the terrain planned in [document 03](../../docs/tech/03-rendering-and-planets.md) be drawn without a graphics card, fast enough and always the same? The answer is in [the evidence](../../docs/tech/evidence/x04-software-pictures.md). Nothing in the game uses this code, and nothing should: it was written to be timed.

It draws a true-size Earth of made-up hills with the passes that cost the most: 50 to 170 tiles chosen by distance, each given its color and slope on the graphics driver; four shadow cascades; air marched in 32 steps with shadows in it; a layer of cloud at half size in 64 steps; and 10,000 specks of dust.

```
cargo build --release
GALLIUM_OVERRIDE_CPU_CAPS=sse4.1 MESA_SHADER_CACHE_DISABLE=true target/release/terrain-patch --view low --size 640x360 --frames 3 --out low.png
```

The views are `low` (two meters up), `middle` and `high`. For each picture it prints the seconds it took and a fingerprint of its pixels.

**It isn't pretty, and that doesn't matter here.** Close up the ground lies in smooth steps, and from the middle height its noise shows as stripes. Every pixel still runs the same work.
