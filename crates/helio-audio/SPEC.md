# helio-audio

The sound of the stand, made from arithmetic: what the engine sends out, when it reaches the listener, and what an ear makes of it. No recording is played.

**Governed by** [docs/tech/06](../../docs/tech/06-content-and-assets.md) section 8, the simulation team's sound model (PRP-M23 in `02-propulsion.md`, with the tables of `missions/first-static-firing.md`), and the direction sheet for the night firing, section 5. Where this crate and a document disagree, the document wins, except for the differences below.

| Module | Holds |
|---|---|
| `link`, `cue` | One video frame as plain numbers, and how it crosses to the audio thread |
| `timeline` | What the stand sent out, by the moment it left. A listener reads it `distance / speed of sound` later |
| `roar`, `turbulence`, `steepen`, `equalizer`, `jet` | The roar: the page's level in each octave; five stretches of noise; pressure that outruns itself into crackle; the two brought together |
| `pulse` | The push of a start, the pull of a stop, the stutter |
| `machinery`, `hiss`, `water`, `shots`, `night` | Pump, turbine, valves, igniter, water, leftover flame, ticking metal, wind |
| `acoustics`, `echo`, `bunker` | Distance, air, ground, tanks, hills, and the room behind glazed slits |
| `ear`, `voice`, `synth` | An ear that adapts, and the limiter. `Synth::render` gives samples, `render_pressure` pascals |

**Rules**
- Everything is in pascals until `ear`. The three listening ranges change only `ear`.
- `render` never allocates, locks or panics, whatever it is given, and nothing passes −1 dBTP.
- A listener who moves bends no pitch. One who is suddenly elsewhere starts afresh.
- An air pressure of zero is silent.
- What a frame says decides what is heard. The same frames give the same samples.

**Checks**, with the page's numbers in them: `tests/sound_model.rs` (FIR-V13 to V15, AUD-02, AUD-03), `tests/direction.rs` (AUD-01, AUD-04 to AUD-09), `tests/safety.rs`. AUD-10 and AUD-11 belong to the game. `--example firing` writes a firing or the 24-second take as WAV.

**Choices that the documents leave open or that differ**
- The stutter is heard only. It follows chamber pressure as PRP-M9 describes, at 3% where the page's example has 10%, because the simulation doesn't model it.
- The roar wanders by about 2 dB from one half second to the next. The page is steady, real engines are not.
- In the last 0.3 s before the last flow the page's table falls below its own formula. The formula is used.
- A hard start is louder with more unburned propellant, by our own gentler scale and not by PRP-M23's formula.

**Not here yet:** the squeal of PRP-M10, more than one engine at different places, sound through structure, voices, recorded layers.
