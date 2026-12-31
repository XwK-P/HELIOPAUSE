# Tests of the Stand's sound

These tests judge what `helio-audio` makes of the Stand: CON-15, AUD-27, AUD-28, AUD-30 and AUD-31. They were written from the documents, before the code, by somebody who doesn't write the code. Those of the picture come later. The limits are in the [register](../register/stand-picture), as for every check. How the first engine sounds is judged by [night-engine](../night-engine), and stays as it is.

```
cargo xtask conform AUD-27                                                       # one check, against its limits
cargo test -p conformance-stand-picture --test sound -- --nocapture vacuum       # one file of tests, and what it measured
```

The second way says "ok" whatever was measured, because only `conform` knows the limits. All tests take a bit more than a minute on four cores.

## What a synthesizer has to do to pass

**Every source is asked by itself**, in calm air without anything else going on. Eight go on: the roar, the pumps, the turbine's steam, the oxygen that chills the engine, the igniter, the leftover flame, the water, the tank's vent. Four happen: `Burst`, `Fireball`, `BurnThrough` and `Shed` in `Seen::events`. Each of the twelve has to reach the threshold of hearing, 20 micropascals, at 60 m in air. At 1,500 m it has to change at least one sample, or the row of its arrival can't be measured.

**Two scenes are compared**, one with the source and one without. The first sample that differs is the arrival, and what is left of the difference is what the source adds. So the rest of the night has to be the same in both, sample by sample. A source that draws from the same chance as the wind would fail everything.

- **Arrival** (CON-15). A source stands where `StandLayout` puts it: the roar, the pumps, the chill, the igniter and the leftover flame at `nozzle_exit`, the steam at `turbine_exhaust`, the water at `impact`, the vent at `vent`. An event has its own `place`. The moment is that of the event, `at`, and not that of the first picture which shows it, and sound goes at `SiteAir::sound_speed`. The limit is 0.021 s to both sides.
- **Vacuum** (CON-15). Zero is wanted, and not something very quiet. A vacuum may come with 0 K, for which the speed of sound is zero.
- **The clock** (AUD-27). Its speed comes from the views alone ([docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md), section 2.4). While it stands still all is silent, and nobody sets `muted` for that. After a pause or a fast second the engine comes back. The division of two such numbers rarely gives exactly 10, and 10 times still counts as slow enough. The pitch of a sound without a tone is measured by the shift at which its spectrum fits best over that at normal speed. Chance moves this by up to 0.4% within the 200 s that are taken, if other noise is drawn at each speed.
- **Bursts** (AUD-31). An event stays in the list for ten seconds, and its `number` says that it is the same one. After a rewind the same number may come again, and then it is another burst. A burst keeps its strength at every speed of the clock up to ten times, also in a picture that stays longer than the ones before it. The pressure is that of FLR-M9 with `energy` over 4.184 MJ for a kilogram of TNT.
- **No recording** (AUD-28). The source in `crates/helio-audio/src` takes in no file. No sound in `packs/` or `crates/` has a word for an engine or its exhaust anywhere in its name. A valve of the engine is a mechanism, so its sound may be a recording and shouldn't have the word in its name.
- **Repeatable** (AUD-30). The same samples, bit for bit: in a second run, in another program, through `scene_link` from another thread and through `scene_values`. Three pictures may wait in the link at once, and none of them may be refused.

## What these tests don't notice

- Whether it sounds right. Nobody but a person hears that. Beyond the threshold of hearing, loudness is asked of a burst alone, and up to 150 m. Farther out than FLR-M9's table reaches, which for 4 MJ is 195 m, nobody has said yet how the pressure falls.
- A fireball, a flame through a wall or something shed may sound like anything, as long as it sounds and comes in time.
- How long a delay lasts while the clock runs fast or slow. No document says whether it is counted in the world's time or in the player's.
- What becomes of a sound that is on its way when the clock is turned up or stopped, or when the air goes.
- Whether a fireball, a flame through a wall or something shed still sounds under a slow or a fast clock. A burst is tried for all of them.
- The pitch of the wind. Its gusts make it too uneven to measure to 1%.
- A click or a gap when the clock changes its speed.
- A recording that is written into the source as a list of numbers, or that stands in `packs/` under a harmless name. A reviewer has to see that.

## That they can fail

They were tried on a small synthesizer made for this, which passes all of them, and on 36 that make one mistake each. Every mistake was caught:

- The wrong moment: one speed of sound for every temperature, a vent without a delay, delays counted from the foot of the stand, delays that are right only at 48,000 samples a second, an event that begins when it is first seen.
- Events: a second burst that is lost, a kind that is never played, a burst that begins anew with every picture, one that comes twice, one that is half as strong or one and a half times, one that falls with the square of the distance, one that is heard only at normal speed, one that is taken for the same after a rewind.
- Vacuum: everything goes on, or only the events do, or 0 K gives sound.
- The clock: pitch that follows it, or follows it only below normal speed, or is 2% higher when it runs fast. The engine or the events heard above ten times, events made up for afterward, an engine that never comes back. The ambience gone at once, or fading out. A pause that isn't silent. Its speed taken from the seconds that came with the picture before, so that one slow picture reads as a fast clock, or as a mean over a quarter of a second, by which the same goes wrong at ten times.
- Everything but bursts too quiet to hear.
- Chance drawn from the time of day or from the program's number. A link that leaves out the events or the wind, that loses pictures without a word, or whose refused pictures read as a fast clock.

Three others pass, as they should: one that draws other noise at each speed of the clock, with up to 0.4% where 1% is allowed, one that works out each blow anew from the list of events and remembers none, and one that counts delays in the world's time and not in the player's.

On the sound of the night engine 41 of the 80 rows are met before anything is changed. What it lacks are the events, a clock, silence in a pause and the height of the vent: heard from above, the vent is 0.039 s off.
