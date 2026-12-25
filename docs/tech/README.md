# Technical design

These documents say how HELIOPAUSE is built, by AI agents, so that a wrong answer is caught by a machine and a dull one by Puyang. The game is one simulation of the whole campaign with a picture drawn around it. The simulation is ours, runs without a screen, and gives the same result every time. For the picture we recommend the free Bevy engine with our own drawing code for planets, plumes, clouds and sky. That choice is Puyang's and is still open.

Status: draft for review, 2026-12-25. No game code exists yet.

## The documents

| Document | The question it answers |
|---|---|
| [00 Engine decision](00-engine-decision.md) | Which engine and platforms, why, and the best case against our choice |
| [01 Architecture](01-architecture.md) | What are the parts, and which may talk to which? |
| [02 Simulation runtime](02-simulation-runtime.md) | How do time warp, precision, contact and unattended flights work? |
| [03 Rendering and planets](03-rendering-and-planets.md) | How do we draw a real-size Solar System without loading screens? |
| [04 Saves and replay](04-saves-and-replay.md) | How does a century-long campaign survive crashes and updates? |
| [05 Procedures and mods](05-procedures-and-mods.md) | How do players program their vehicles, and what can they change? |
| [06 Content and assets](06-content-and-assets.md) | Where do shapes, planets, sound and text come from without artists? |
| [07 Testing and build](07-testing-and-build.md) | How do we trust code that AI wrote, and what does that cost each month? |
| [08 Platforms and performance](08-platforms-and-performance.md) | Which computers, and how fast must it be? |
| [09 Risks and first experiments](09-risks-and-first-experiments.md) | What could sink us, and which cheap test finds out first? |

To read only two, read 00 and 09. What the game is comes from the [game design document](../design/game-design-document.md), and the physics from the [simulation documents](../simulation/00-foundations.md). These say how both run as software.

## The design in ten decisions

1. **A core and a shell.** The simulation is a library with no window. The picture, sound and controls can only read a copy of its state and send it commands.
2. **One truth.** Drawing, frame rate, settings and where the player looks never change what happens.
3. **The same bits every time.** The same campaign and commands give the same result on any number of processor cores, and on every computer once we have proved it on real Macs and Windows.
4. **Everything that moves is a smooth curve in time**, computed from the pull of the Sun, planets and moons. That is what makes fast time warp exact.
5. **One vehicle, one body**, with bending and fuel slosh added. Not hundreds of parts on springs.
6. **One way to act.** Hands, Procedures, tests and automated pilots all use the same commands.
7. **A small language of our own** for Procedures, with physical units checked while typing.
8. **One campaign, one file**, saved continuously, that opens in every later version.
9. **Shapes are computed from the same files as the physics.** What you see is what is simulated.
10. **The author of a change can't edit the test that judges it.**

## What we know and what we don't

| Tried in small programs | Not tried yet |
|---|---|
| A true-size Earth and a spacecraft in one picture, without a graphics card | Any real graphics card. No frame rate here is measured |
| The same orbit, bit for bit, on three kinds of Intel build, an emulated ARM processor and in a browser format | Real Macs, real Windows machines |
| Four landers touching down at once for 8% of a processor core | Landings over 120 tons, or on rough ground |
| A runaway script stopped at exactly the same instruction, in a ready-made engine and in a prototype of ours | The real Procedure machine |
| The code structure in document 01, as empty crates: it compiles with no cycles | Unreal, in any form |
| Time warp with 16 pulling bodies and 1,000 craft | The full cost of one real vehicle, which sets the top speed |

## What we need from Puyang

Choices about the game itself are listed in the [game design document](../design/game-design-document.md), section 14.1. These are the technical ones. Until you answer, design work goes on and only throwaway experiments are built. No game code depends on a default you haven't seen.

| When | Decision | Our default |
|---|---|---|
| Now | Engine and platforms ([00](00-engine-decision.md)) | We recommend Bevy, Windows and Mac together, no consoles. No drawing code is kept until you choose |
| Now | Do you accept Epic's license, so that we may build a comparison scene in Unreal if ours disappoints? | No, so no comparison |
| Now | Which Mac do you have, and will you run a test build on it and judge two test scenes? ([09](09-risks-and-first-experiments.md)) | We assume Apple Silicon with 16 GB |
| Before code starts | A monthly limit for test machines ([07](07-testing-and-build.md)) | $500, of which we expect to use about $260 |
| Before code starts | A paid GitHub plan and an Apple developer membership ([07](07-testing-and-build.md)) | Ask again when each is needed |
| Before The Seat | A Windows gaming PC, bought or rented ([08](08-platforms-and-performance.md)) | Rented by the day |
| Before the first public build | Three more test machines, a lawyer, voice actors, music ([06](06-content-and-assets.md), [08](08-platforms-and-performance.md)) | None bought |
| Before the first public build | Do we give up Windows 10, which a fifth of Steam's users still run? ([08](08-platforms-and-performance.md)) | Test it, then decide |
| Before the first public build | Early Access or full release only ([08](08-platforms-and-performance.md)) | Nothing on sale until orbit and return is finished |
| Later | Code mods ([05](05-procedures-and-mods.md)) | Not planned |

## Rules for these documents

- One document owns each fact; others link to it. If two disagree, the owner wins and the other is a bug.
- The simulation documents own what is computed. These own how it runs.
- Every promise has an acceptance check with an id, such as `RUN-05`. A check that can't be run isn't a check.
- Numbers say whether they were measured, sourced or guessed.
- Sections marked "Depends on the engine choice" change if Puyang picks another engine.
