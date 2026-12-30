# Technical design

These documents say how HELIOPAUSE is built, by AI agents, so that a wrong answer is caught by a machine and a dull one by Puyang. The game is one simulation of the whole campaign with a picture drawn around it. The simulation is ours, runs without a screen, and gives the same result every time. For the picture we use the free Bevy engine with our own drawing code for planets, plumes, clouds and sky, which Puyang chose on 2026-12-25.

Status: approved by Puyang, 2026-12-25.

## The documents

| Document | The question it answers |
|---|---|
| [00 Engine decision](00-engine-decision.md) | Which engine and platforms Puyang chose, why, and the best case against it |
| [01 Architecture](01-architecture.md) | What are the parts, and which may talk to which? |
| [02 Simulation runtime](02-simulation-runtime.md) | How do time warp, precision, contact and unattended flights work? |
| [03 Rendering and planets](03-rendering-and-planets.md) | How do we draw a real-size Solar System without loading screens? |
| [04 Saves and replay](04-saves-and-replay.md) | How does a century-long campaign survive crashes and updates? |
| [05 Procedures and mods](05-procedures-and-mods.md) | How do players program their vehicles, and what can they change? |
| [06 Content and assets](06-content-and-assets.md) | Where do shapes, planets, sound and text come from without artists? |
| [07 Testing and build](07-testing-and-build.md) | How do we trust code that AI wrote, and what does that cost each month? |
| [08 Platforms and performance](08-platforms-and-performance.md) | Which computers, and how fast must it be? |
| [09 Risks and first experiments](09-risks-and-first-experiments.md) | What could sink us, and which cheap test finds out first? |
| [10 How a test reaches each part](10-how-a-test-reaches-each-part.md) | Which function does a test call, with what, before the part is built? |

To read only two, read 00 and 09. What the game is comes from the [game design document](../design/game-design-document.md), and the physics from the [simulation documents](../simulation/00-foundations.md). These say how both run as software.

## The design in ten decisions

1. **A core and a shell.** The simulation is a library with no window. The picture, sound and controls can only read a copy of its state and send it commands.
2. **One truth.** Drawing, frame rate, settings and where the player looks never change what happens.
3. **The same bits every time.** The same campaign and commands give the same result on any number of processor cores, and on Linux, ARM, a Mac and Windows alike. We compare them again for each new part of the game.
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
| A true-size Earth and a spacecraft in one picture, without a graphics card | How fast a planet draws. The night engine is the only scene timed on a real graphics card, Puyang's Mac mini ([measured](x01-night-engine.md#what-it-costs)). Every other frame rate here is an estimate |
| The same flights, firings and a small landing, bit for bit, on Linux, ARM, a Mac and Windows ([X-08](evidence/x08-same-bits.md)) | Intel Macs, Windows on ARM, and everything that isn't built yet |
| Four landers touching down at once with a ready-made physics library, which we then dropped because it can't be saved exactly | Our own model of legs, soil and docking, up to 500 tons and on rough ground |
| A runaway script stopped at exactly the same instruction, in a ready-made engine and in a prototype of ours | The real Procedure machine |
| The code structure in document 01, as empty crates: it compiles with no cycles | Unreal, in any form |
| Orbits of 1,000 craft with 16 pulling bodies at high time warp | The full cost of one real vehicle, which sets the top speed |

## What we need from Puyang

Choices about the game itself are listed in the [game design document](../design/game-design-document.md), section 14.1. These are the technical ones. There is no date after which we assume an answer. The [production plan](../production/production-plan.md#2-what-we-need-from-puyang) says when each one is due and what waits for it. If this table and the plan differ, the plan wins.

**Decided on 2026-12-25:** Rust and Bevy with our own renderer, for Windows and Mac together, with Linux kept working and no consoles ([00](00-engine-decision.md)). This leans on two answers in the game design: what "AAA" means, and that there are no faces or walkable interiors (its section 14.1, rows 1 and 8). We read Puyang's approval of the design on 2026-12-25 as yes to both.

**Decided on 2026-12-26:** one budget of up to $1,000 until The Stand is judged, for test machines, the Apple membership and one day's rent of a Windows gaming PC (X-14). Nothing is spent on AI beyond the Claude plan ([production plan](../production/production-plan.md#9-money)). Later that day: the game is open source and its repository public, which makes GitHub's standard test machines free ([07](07-testing-and-build.md)). The Mac mini is connected.

**Decided on 2026-12-29:** Puyang has judged the night engine (X-01) and likes it, the rule on GitHub that lets only tested changes into the main branch is on, and Puyang has joined Apple's developer program.

**Decided on 2026-12-30:** no Windows gaming PC is rented for now. We build on speeds measured on the Mac mini, and the test on such a PC (X-14) comes with the one that The Seat needs ([09](09-risks-and-first-experiments.md)).

| When | Decision | If you don't answer |
|---|---|---|
| Before The Seat, then before orbit and return | A new limit. It covers a rented machine with a graphics card, about $31 a month, and days on a gaming PC, for which we have no quote. Other test machines are free ([07](07-testing-and-build.md)) | The next milestone's code doesn't start. We warn you at 75% and work stops at the limit |
| Soon | A certificate for test builds, made on your Mac mini, so that players with a Mac can open the game ([07](07-testing-and-build.md), section 6). Everyone who has a signed copy can read the name of your developer account in it | Players with a Mac have to override a warning by hand |
| When it is built, beside The Stand | Will you judge the view from space to the ground? ([09](09-risks-and-first-experiments.md), X-02) | What builds on that view waits |
| Before The Stand is judged | Your time and test players. We guess two hours of play per milestone, plus X-02. Someone must find at least eight first-time players per gate and five people who have never coded (X-12) | The milestone waits. The search for the Stand's players began on 29 December 2026 |
| Before The Seat | A Windows gaming PC for regular use, bought or rented. The speed test X-14 is its first job ([08](08-platforms-and-performance.md)) | Rented by the day |
| Before orbit and return | Music, bought or commissioned ([06](06-content-and-assets.md)) | The milestone can't be finished |
| After orbit and return | The license of a speech tool for the synthetic radio voices, if the one we pick isn't free ([06](06-content-and-assets.md)) | Radio stays as captions unless a free speech tool is good enough |
| Before orbit and return is finished | Do we sell the game at all, now that its source is open? If so, Early Access, or full releases only? Early Access would mean selling the game at that point, so everything below marked "Before the first public build" would be due by then ([08](08-platforms-and-performance.md)) | Full releases only. Nothing is sold until the first one is finished, including the crossing |
| Before the first public build | Four test machines: one Windows gaming PC that is always the same, a Minimum PC, a Minimum Mac and a Steam Machine. Also a lawyer and a Windows signing certificate ([06](06-content-and-assets.md), [08](08-platforms-and-performance.md)) | None bought, and the first public build can't ship |
| Before the first public build | Do we support Windows 10, which a fifth of Steam's users still run? ([08](08-platforms-and-performance.md)) | Windows 11 only. We will still start every nightly build on Windows 10, so you can say yes later. We haven't found a machine for that yet |
| Only if our look fails twice | Do you accept Epic's license, so that we may build a comparison scene in Unreal? | No comparison. Drawing work stops until you decide |
| Later | Code mods ([05](05-procedures-and-mods.md)) | Not planned |

## Rules for these documents

- One document owns each fact; others link to it. If two disagree, the owner wins and the other is a bug.
- The simulation documents own what is computed. These own how it runs.
- Every promise has an acceptance check with an id, such as `RUN-05`. A check that can't be run isn't a check.
- Numbers say whether they were measured, sourced or guessed.
- Sections marked "Depends on the engine choice" describe Bevy, and say what Unreal would change if the decision is ever reopened ([09](09-risks-and-first-experiments.md), section 4).
