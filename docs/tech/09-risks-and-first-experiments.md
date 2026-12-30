# Risks and first experiments

Four things could sink this project technically: the picture may not be beautiful enough, the game may be too slow on a real computer, building our own renderer may crowd out the game, and a large codebase written by AI may rot faster than it grows. None can be settled by writing more documents. This document ranks the risks, gives each an early test with a pass mark set in advance, and says what we do if it fails. Six tests came before any feature work, and all six have their answers (X-11, X-04, X-03, X-05, X-01 and X-08). A seventh, X-14, needs a Windows gaming PC. We have none until The Seat, so the speed on Windows stays an open risk until then.

Status: approved by Puyang, 2026-12-25. The results of X-11 and X-04 added on 2026-12-26, those of X-03, X-05, X-01 and X-08 on 2026-12-29.

## 1. The risks, worst first

| # | Risk | Why we believe it | What limits the damage | Tested by |
|---|---|---|---|---|
| 1 | **The picture isn't good enough.** | AI scored best at 55% on game mechanics but only 37% on art in a game-building test ([study](https://arxiv.org/pdf/2606.17861)). We found no example of agents building a renderer of this quality. Bevy's best lighting features are still marked experimental | The scene suits us: one sun, few objects, real terrain data, generated machines. The renderer can be replaced without touching the game ([01](01-architecture.md), section 8) | X-01, X-02 |
| 2 | **It is too slow on real hardware.** | We have timed one scene on a real graphics card, the night engine on Puyang's Mac mini ([measured](x01-night-engine.md#what-it-costs)). Nothing has been timed on a Windows PC, and every other frame budget is an estimate | Budgets are counted before they are timed ([08](08-platforms-and-performance.md)), and The Stand has a limit on the Mac mini (X-14 below) | X-03, X-14 |
| 3 | **Renderer work crowds out the game.** | We rebuild clouds, effects, sound and tools that Unreal ships, and our only size for that work is a guess. AI use is limited to what Puyang's Claude plan allows | We count it: what each change costs, and the share that goes into drawing and interface. It was about a third of the first work we counted, and over four tenths with the tests of pictures and sound ([production plan](../production/production-plan.md#9-money)). Over half reopens the engine choice (section 4) | X-01, X-05, then every milestone |
| 4 | **The code rots.** | In one study structure worsened in 77% of long AI coding runs ([study](https://arxiv.org/abs/2603.24755)). In another the best model finished 18.5% of long chains of dependent tasks ([study](https://arxiv.org/pdf/2611.07166)) | Small crates, outside tests, size limits, weekly cleanup ([07](07-testing-and-build.md), section 9) | X-05, then every week |
| 5 | **The scope swallows us.** | KSP2 reportedly promised colonies and multiplayer before its core flew well, and work on it stopped ([00](00-engine-decision.md#6-what-past-space-games-teach)) | Each release is complete on its own. Three gates, each with a stop rule, come first | The gates themselves |
| 6 | **One person can't review it all.** | Taste, tension and teaching need people, and there is one executive producer | About two hours of play per milestone, on a fixed list; machines check everything else. The hours are our guess, and nobody has been asked to find first-time players yet | X-02, X-12 |
| 7 | **Unattended flights are too expensive.** | They set the top time warp. Our target of 250 µs per vehicle step is unproven; a simplified stand-in took 10 µs ([02](02-simulation-runtime.md), section 15) | The clock slows, the physics doesn't. Certified tables take over for routine flights | X-06 |
| 8 | **Landing physics misbehaves.** | We use our own contact model from the simulation documents, not a proven library. A library has no soil, crushing struts or docking rings, and one saved near touchdown changed a leg load by up to 5.7% ([02](02-simulation-runtime.md), section 8) | It sits behind one crate, so a library stays the fallback | X-07 |
| 9 | **Results differ between computers.** | They match on Linux, ARM, a Mac and Windows, for every flight and firing built so far ([measured](evidence/x08-same-bits.md)). What comes later, such as air and contact with the ground, is compared as it is built | Only replays and shared proofs depend on it. Saves and play don't | X-08 |
| 10 | **The engine moves under us.** | Bevy ships a breaking release every three to five months, takes no AI-written fixes and has two or three paid people | We pin one version, upgrade at most once between our releases, and carry our own patches | Every upgrade |
| 11 | **Planet data doesn't fit or can't be shipped.** | Lossless heights at our target step could make Earth alone about 50 GB. A few sources have unclear terms | Coarser land away from Sites; a license list that stops the build ([06](06-content-and-assets.md)) | X-09 |
| 12 | **Old campaigns break.** | A century-long save must survive every update | Saves store everything they use, and a collection of old ones is tested on every change ([04](04-saves-and-replay.md)) | X-10 |
| 13 | **AI-made work brings legal or store trouble.** | Purely machine-made work may have no US copyright, and Steam requires disclosure | Little is generated by AI services; a lawyer before the first public build | Not a test |

## 2. What we already tried

Small throwaway programs, on a shared cloud machine with 4 processor cores and no graphics card. Treat times as ±50%.

| Question | Result |
|---|---|
| Can the engine draw a true-size Earth and a 40 m spacecraft in one picture, with no window and no graphics card? | Yes. Correct blue horizon seen from 400 km, 1.9 s per 1080p frame with two copies running |
| Does the same orbit calculation give the same bits everywhere? | Yes for 300,000 steps on x86-64 (three builds), emulated ARM64 and WebAssembly, using a shared maths library. The computer's own maths functions disagreed in up to 18% of calls |
| How fast can we warp? | With the pull of 16 bodies and no finer detail, one core does 0.4 million steps a second for a lone craft and about 3.5 million when 100 or 1,000 share work. From the full model's operation counts we expect 100 craft at 100,000x to need about one and a half cores ([02](02-simulation-runtime.md), section 15) |
| Can a rocket be many rigid bodies joined together? | No. A 70 m stack of 40 bodies bent 7 m under a side load; a real one would bend an estimated 0.1 to 0.3 m. We use one body per vehicle |
| What does landing contact cost? | Four landers at 1,000 steps a second took 8% of one core with a ready-made library (Rapier). Our own model should cost less, by its operation count; X-07 measures it |
| Can a runaway script be stopped safely? | Yes, in a ready-made script engine and in a prototype of our own: it stopped at exactly the same instruction every time. The real Procedure machine must repeat this (PRC-04) |
| How long does a change take to see? | A first build of the engine took 46 processor-minutes. Changing one file and rebuilding took 6 seconds |

## 3. The first experiments

Each has a pass mark set now, so nobody can move it afterwards. "Cloud" means the machines we already have. A round is at most two weeks of work; when it ends we judge what exists.

**Before any feature work, in this order.** Puyang chose Bevy on 2026-12-25, so none of these waits for the engine any more. **X-11 failed on 2026-12-25 without a test:** all our threads push as one GitHub user, whatever plan we pay for. Its fallback applies, together with a guard check ([07](07-testing-and-build.md), section 1). **X-04 passed on 2026-12-26:** six Intel and AMD processor models drew identical pictures. The first picture of a program took up to 8.1 s, or 10.4 s with other work beside it, and later ones about 1 s or less ([evidence](evidence/x04-software-pictures.md)). **X-03 met its pass mark on 2026-12-29:** 115 frames a second where 20 were needed, and no pass over twice its row. Fire and steam came close, with 6.91 to 6.98 ms of the 7.0 allowed ([measured](x01-night-engine.md#what-it-costs)). Their row itself is 3.5 ms. They have been made cheaper since and take 2.9 ms there. **X-14 no longer comes before feature work.** At Recommended settings and 1440p fire and steam take 5.7 ms on the Mac mini when it draws as fast as it can, as the benchmark counts, where 4.0 are allowed on the Windows PC ([measured](x01-night-engine.md#what-it-costs)). An RTX 4060 is about 1.6 times as fast as that Mac by 3DMark's Steel Nomad Light (10,683 to 6,852 points, from [NanoReview](https://nanoreview.net/en/gpu-compare/geforce-rtx-4060-vs-apple-m5-gpu-10-core) and [Notebookcheck](https://www.notebookcheck.net/Apple-M6-12-Core-GPU-Benchmarks-and-Specs.1401995.0.html)), and 1.1 times by Geekbench, though on different lists for the two systems (101,613 to 88,922, [08](08-platforms-and-performance.md#3-machines-we-design-for)). So there they would take 3.6 to 5.2 ms, and only a run can tell. On 2026-12-30 Puyang decided against renting a gaming PC for now, knowing that we would build on speeds measured only on the Mac. So X-14 stays open. It is judged on the Windows PC that The Seat needs anyway, before the work on The Seat's speed (`seat/graphics-lane` in the [plan](../production/work-packages.md)) begins. Two things stand in for it until then. The first Windows figures come from The Stand's test players: at least two of the eight play on their own Windows PC, and if they agree, they start the benchmark once. And on the Mac mini, at Recommended settings, 1440p and a steady 60 pictures a second, a picture of the whole Stand takes at most 13 ms, with at most 8 ms of it for fire and steam. Counted like that, at a steady 60, the night engine took 10.7 and 7.7 on 30 December 2026. If even the least of the public ratios holds, 13 ms become 11.8 of the 16.7 ms that a picture has on an RTX 4060. The rest is for what the Mac can't show. Meeting both limits doesn't mean that X-14 would pass, because its mark for fire and steam is stricter. Whatever makes The Stand miss these two limits is made cheaper before more is built on it. **X-05 passed on 2026-12-29:** our checks caught all ten planted errors, where nine were needed ([what happened](../production/x05/README.md)). That is a smaller success than it sounds. Eight of the ten broke sentences that the tests are made from, and those tests had been sharpened many times before. Outside the count, one more error got past every check. A fresh reviewer read a copy with two errors that no check there saw and found one. So the rules of [07](07-testing-and-build.md) stay, with one more for whoever writes tests (its section 1). Line for line, picture code cost about as much as core code ([costs](../production/production-plan.md#9-money)). **X-01 passed on 2026-12-29:** Puyang watched the clip and wrote "the engine clip looks really good. Excellent work." We take that for the yes that the mark asks for, unless Puyang says otherwise. Its scene began on 2026-12-25 beside the others instead of after them, before the rules of X-05 existed. So its code is reviewed again under those rules before The Stand builds on it: the calculation and the sound are done, and the part that draws follows once its finer smoke is in. **X-08 passed on 2026-12-29:** Linux, ARM, an Apple M1 and Windows gave the same 101,613 answers from 17 flights, 3 firings, the sky and our maths library, and the same 37,295 from a small landing with contact ([evidence](evidence/x08-same-bits.md)). Nothing had to be replaced.

| Id | Question | What we build | Pass | If it fails | Needs |
|---|---|---|---|---|---|
| X-11 | Can each role push under its own identity? | Four GitHub identities with path limits ([07](07-testing-and-build.md)) | A push outside a role's paths is refused | The technical director approves protected paths by hand | Paid GitHub plan |
| X-05 | Does our way of working hold, for picture code too? | `helio-time`, `helio-frames` and the 120 AU probe, plus one console panel driven by commands, under the full rules of [07](07-testing-and-build.md) | All checks pass. The test-author role plants ten errors, some in each part, and at least nine are caught before merge. We report cost and tries per finished change, for core and picture code separately | Fix the process before adding people to it | Cloud, GitHub |
| X-08 | Do results match on real Macs and Windows? | The orbit test and a small touchdown test on GitHub's Apple, Windows and ARM machines | One hash everywhere | Find the operation that differs and replace it | The public repository |
| X-01 | Can we make one beautiful thing? | The Stand's engine test as a program that runs live, and a 24-second clip from it: one generated engine, test stand, plume, smoke, heat shimmer and night lighting | Puyang says "I would put this in the trailer", beside three photographs of real engine tests chosen before work starts by someone who isn't building it. The clip is recorded live, with its frame rate shown | One more round. If that fails too and Puyang has accepted Epic's license, the same scene is built in Unreal and compared as in section 4. Without the license, drawing work stops and Puyang chooses: accept it for a comparison, accept the look as it is, or change what the first release must show | A graphics card or Puyang's Mac |
| X-03 | Is it close enough to the speed we need on a real Mac? | X-01 with a "run benchmark" button | On Puyang's Mac mini (M6, 16 GB), at Minimum settings and 1080p ([08](08-platforms-and-performance.md), section 3). The whole frame, Bevy's part included, is within 1.5 times the Minimum budget, and no single pass is over twice its row in [03](03-rendering-and-planets.md). This is a go-ahead to keep tuning, not proof of speed: 1.5 times the budget is 20 frames a second, and this scene has no terrain, sea or clouds. We report the real frame rate to Puyang. The promise itself is PLT-05 | Cut the pass's cost or replace its method before building more on it | Puyang's Mac, a few minutes |
| X-14 | The same question on a Windows PC, before the work on The Seat's speed | The same benchmark on the Windows PC that The Seat needs | Both marks of X-03, at Recommended settings and 1440p: 40 frames a second or better, and no single pass over twice its row in [03](03-rendering-and-planets.md). The mark is meant for an RTX 4060. If the PC has another card, its times are first multiplied by how much faster it is, by the larger of the two ratios in Geekbench's public lists. On 29 December 2026 that was 1.14 for an L4 and 1.44 for an A10G ([OpenCL](https://browser.geekbench.com/opencl-benchmarks): 97,537 for the RTX 4060, 111,552 and 109,895; [Vulkan](https://browser.geekbench.com/vulkan-benchmarks): 101,613, the L4 only in a shared form at 107,175, and 145,863) | The same | The Seat's Windows PC, bought or rented |
| X-04 | Can agents check their own pictures? | The plume pass and a terrain patch on software drawing, on two processor models | Under 12 s a frame at 640 × 360, and identical pixels with pinned software | Those views move to a rented graphics machine, and the engine choice reopens | Cloud |

**During The Stand and The Seat**

| Id | Question | What we build | Pass | If it fails |
|---|---|---|---|---|
| X-02 | Does the view from space to ground hold up? | Earth from real data around one launch site, from 400 km down to a parked vehicle | REN-05 and REN-07 pass on the recorded descent, REN-13's six sky views pass, no gap shows between tiles in any frame, and Puyang says it holds beside three real photographs | Fix the weakest pass. After two failures, as in X-01 |
| X-06 | What does a real vehicle cost? | One full vehicle step with the first real models | 250 µs on one core. Between that and 2.25 ms, work goes on, but the time warp we can promise is worked out again and shown to Puyang. Over 2.25 ms fails | Coarser steps for slow models; fewer flights computed at once |
| X-07 | Does contact hold? | Our own contact model: touchdown, bounce and latch from 5 to 500 t, on slopes and rough ground | Within 5% of worked answers for distance and peak load, landers come to rest and stay there, and saving at any moment changes nothing (SAV-21) | Fix the model once. If it fails again, use a ready-made library (Rapier or Jolt) and accept that a save near touchdown can change a landing slightly |
| X-09 | How big is Earth? | Lossless packing of one million height tiles, at 60 m and height steps of 0.25, 0.5, 1 and 2 m | Earth fits in 31 GB at 0.25 m steps and decodes at 100 megapixels a second per core | Coarser steps, or coarser land away from Sites. Our rough figure at 0.25 m is up to 51 GB, so this is likely |
| X-10 | Do saves survive change? | A campaign saved by one build and converted for the next, which has one changed model | Mass, momentum, energy and stocks kept to one part in 10¹² | Fix before anyone outside plays |
| X-12 | Can a newcomer read and change a Procedure? | A throwaway mock-up of sentence editing, with three real Procedures | Four of five people who have never coded explain the ascent, change one limit correctly and predict the effect, without help | Redesign the sentence view before The Handover |
| X-13 | Can a flight cross a cloud layer without a visible change? | Shell clouds and a volumetric prototype at rocket speed | Puyang can't point at the moment of change | Ship shell clouds |

## 4. When we would change engine

Puyang chose Bevy on our evidence, and evidence can change. Any one of these reopens the decision in [00](00-engine-decision.md):

1. X-01, X-02 or a later look test fails twice.
2. On Puyang's Mac or a Windows gaming PC, any pass stays over twice its budget after one attempt to fix it and one to replace it.
3. X-04 fails, so agents can't check our own drawing without a graphics card. That was our main reason for Bevy.
4. Between two milestones, drawing and interface work takes more than half of all work, by AI cost.
5. An upgrade of Bevy takes more work than writing our own replacement for the parts we use. The answer then is our own shell on the same graphics library, not another engine.
6. A console release becomes a goal.
7. Unreal turns out to draw correct pictures without a graphics card. All three judges said this would change their minds ([their reasons](evidence/engine-judges.md)). We can't test it unless Puyang accepts Epic's license.

If we compare with Unreal, the comparison is fair: the same generated engine and console in both, the same time limit, viewed on Puyang's machine, without telling them which is which. Hardware is generated while the program runs, as it will be in the game. Nothing starts until Puyang accepts Epic's license.

A change of engine keeps the core, content, saves, Procedures and tests, which is most of the project. It loses the drawing passes, interface and input code.

## 5. What we decided not to worry about yet

| Topic | When it matters |
|---|---|
| Multiplayer | Not in any planned release |
| Code mods | After Procedures and content packs are public ([05](05-procedures-and-mods.md)) |
| Hardware ray tracing | After orbit and return |
| Certified tables for 10,000,000x | Release III, when routes exist |
| Mars terrain | Release IV |

## Open questions

| Question | Who decides |
|---|---|
| Will you judge X-02? | Puyang |
| Do you accept Epic's license, so that we may build a comparison scene if X-02 or a later look test fails? Downloading the engine means accepting it, so no agent may do it unasked | Puyang |

## Sources

Studies are linked where used. Our own measurements were made on 2026-12-25 with Rust 1.97 to 1.101, Bevy 0.20.1, Rapier 0.36.1, Wasmtime 52 and Mesa 25.2.8.
