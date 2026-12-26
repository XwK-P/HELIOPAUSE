# Engine choice: what three judges said

On 2026-12-25 we gave three AI judges the evidence we had gathered on Bevy, Unreal, Unity, Godot and an engine of our own. Each worked alone. The first two didn't know what we recommended. The third was told our recommendation and asked to break it. They read only our evidence, so they share its gaps. This is a condensed record of what they returned; it supports [the engine decision](../00-engine-decision.md).

| | Judge 1 | Judge 2 | Judge 3, arguing against us |
|---|---|---|---|
| First choice | Bevy with our own drawing code | Bevy with our own drawing code | Bevy, "only with a dated look test on real graphics hardware" and Unreal as the named fallback |
| Confidence | 66% | 67% | 70% |
| Order after that | Our own engine, Godot, Unreal, Unity | Unreal, our own engine, Godot, Unity | Unreal, our own engine, Godot, Unity |

## Reasons they shared

- Agents can see correct pictures in Bevy on the machines they already have. Only Bevy and Godot were shown doing that.
- Planet terrain, loading, frames and precision are ours to build in every engine.
- One language, one build, all text.
- Unreal's lead is largest on fixed scenery placed by hand, which this game hardly has.
- Puyang reviews on a Mac, where several of Unreal's best features are unfinished.

## The strongest case they made against Bevy

- "The Bevy plan puts agents on the work they do worst." Agents score lowest on visuals and art, and Bevy gives them the least finished renderer to lean on.
- No large 3D game has shipped on Bevy's own renderer, and its best-known title replaced it.
- The first milestone, a small ground scene with fire, smoke and night light, "suits Unreal best".
- Rented graphics machines are cheap, and Bevy needs them too, so that isn't a good reason to reject Unreal.
- The most likely failure is "a correct, tested game that looks amateur".

## What would change their minds

| Trigger | Named by |
|---|---|
| The first scene fails Puyang's eye after two honest attempts | All three |
| Launch sites, bases and interiors become the heart of the look | 2 and 3 |
| Unreal gives rockets generated during play full lighting and shadows, at a playable speed, on Puyang's Mac | 2 and 3 |
| Unreal draws correct pictures without a graphics card on our cloud machines | All three |
| Bevy is too slow on the Mac, and the cause is Bevy. Judges 1 and 2 would then build our own engine, not switch to Unreal | All three |
| One Bevy upgrade costs more than about a week of agent work. Then our own engine | 1 and 3 |
| Consoles become a requirement | 1 and 2 |

## What they told us to do first

Their advice shaped the experiments in [09](../09-risks-and-first-experiments.md): a look test with a pass mark set in advance, a speed test on Puyang's real Mac, a flight from the pad to 120 AU checked for shimmer, an offline reference picture to compare light against, and keeping content free of anything that belongs to one engine. Two of them also wanted a short, time-limited test of Unreal's weak point once Epic's license is accepted. We haven't planned that test. Unless Puyang chooses Unreal, we build in it only if our own look fails twice or Puyang asks for the first scene in both engines ([00](../00-engine-decision.md), section 7), and only after Puyang accepts the license.
