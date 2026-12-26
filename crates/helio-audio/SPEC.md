# helio-audio

The sound of the stand, made from arithmetic: what the engine sends out, when it reaches the listener, and what an ear makes of it. No recording is played.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md) section 8, the simulation team's sound model (PRP-M23 in `02-propulsion.md`, with the tables of `missions/first-static-firing.md`), and the direction sheet for the night firing, section 5. Where this crate and a document disagree, the document wins, except for the differences below.

| Module | Holds |
|---|---|
| `link`, `cue` | One video frame as plain numbers, and how it crosses to the audio thread |
| `timeline` | What the stand sent out, by the moment it left. A listener reads it `distance / speed of sound` later |
| `roar`, `turbulence`, `steepen`, `equalizer`, `jet` | The roar: the page's level in each octave; five stretches of noise; pressure that outruns itself into crackle; the two brought together |
| `pulse` | The push of a start and the pull of a stop, with both terms of PRP-M23 measured over 0.11 s, and the stutter |
| `machinery`, `hiss`, `water`, `shots`, `night` | Pump, turbine, valves, igniter, water, leftover flame, ticking metal, wind |
| `acoustics`, `echo`, `bunker` | Distance, air, ground, echoes from the bunker's wall and the water tower, and the room behind glazed slits |
| `ear`, `voice`, `synth` | An ear that adapts, and the limiter. `Synth::render` gives samples, `render_pressure` pascals |

**Rules**
- Everything is in pascals until `ear`. The three listening ranges change only `ear`.
- `render` never allocates, locks or panics, whatever it is given, and nothing passes −1 dBTP.
- A listener who moves bends no pitch. One who is suddenly elsewhere starts afresh.
- The first frame of a scene tells how the stand has been all along: a sound that begins in the middle of a burn has no light-up.
- A new scene number fades the old sound out in 0.03 s, starts over in place and fades in. The stream stays open. `muted` fades the same way.
- The synthesizer makes `Synth::RATES`. Whoever opens the speakers compares their rate with `sample_rate()`, or everything would play at a wrong pitch.
- When the link is full a frame is refused, and the next one takes over its time. After a stall the latest state counts.
- Sound comes from where things are drawn. Tests compare the places with helio-shape. An echo needs a drawn surface.
- An air pressure of zero is silent.
- What a frame says decides what is heard. The same frames give the same samples.

**Checks**, with the page's numbers in them: `tests/sound_model.rs` (FIR-V13 to V15, AUD-02, AUD-03), `tests/direction.rs` (AUD-01, AUD-04 to AUD-09), `tests/safety.rs`. AUD-06 is checked at all three ranges. AUD-10 and AUD-11 belong to the game. `--example firing` writes a firing or the 24-second take as WAV.

**Choices that the documents leave open or that differ**
- The stutter is heard only. It follows chamber pressure as PRP-M9 describes, at 3% where the page's example has 10%, because the simulation doesn't model it.
- The roar wanders by about 2 dB from one half second to the next. The page is steady, real engines are not.
- Below 7.5% of chamber pressure, from about 32.8 s on, the page's table takes a shortcut and falls up to 9 dB below PRP-M23's own formula. The formula is used.
- Every light-up is a soft one, because `Seen` doesn't tell how much unburned propellant had gathered.
- The tanks beside the engine return too little to hear: at most 0.36 dB in any third octave at the three positions. They are left out.
- The mountains are left out too. Their echo would come 25 s and more after the last flow, against AUD-07's 8 to 15 s of returning night. After the last flow the echo at 60 m is over within 0.7 s and lies under the leftover flame.
- Numbers marked "Tuned by judgment" are ours. The sheet's section 11 leaves the ear's times open until the first review of the scene.

**Not here yet:** a hard start, the squeal of PRP-M10, more than one engine at different places, sound through structure, voices, recorded layers.
