# Engine and platform decision

We recommend building HELIOPAUSE in **Rust, with the free Bevy engine around it and our own renderer for planets, plumes, clouds and sky**, for Windows and Mac together. The main reason is that AI agents will write everything, and with Bevy they can build the game, fly it and look at pictures of it on the machines they already have. Unreal Engine would give a better picture on day one. It is the strong alternative, and it stays available: the simulation, saves, content and tests don't depend on the engine, so a wrong choice costs us the drawing and interface code, not the game. **This is Puyang's decision.**

Status: recommendation, waiting for Puyang, 2026-12-25

## 1. The options

| | Rust and Bevy, our own planet renderer | Unreal Engine 5.9 around the same Rust simulation |
|---|---|---|
| Picture on day one | Behind. Good materials, shadows and an atmosphere that works from space; no ready clouds, terrain or film-grade lighting | The best there is, on Windows |
| Picture in the long run | As good as what we build. Space suits us: one sun, few objects, real data | Better for launch sites and bases; about the same for planets, which we build ourselves either way |
| Can agents see their work? | Yes, on their own machines, slowly | Only on rented machines with graphics cards |
| Files agents work with | All text | Many are binary, and Epic said in March 2026 that it isn't planning a text form ([Epic staff](https://forums.unrealengine.com/t/saving-unreal-binary-file-assets-as-json-files/2713940)) |
| True scale | Ours to build | Ours to build: one Unreal world ends 0.29 AU from its center, short of the Sun from Earth |
| Mac | First-class through Apple's own graphics system | Works, but several headline features are marked beta or experimental ([Epic](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine)) |
| Consoles | No supported route | Unreal itself runs on them. Our Rust simulation would still need an approved compiler for each: we found one vendor for Xbox and none approved for PlayStation 5 ([Akaganite](https://akaganite-landing-dd5.pages.dev/)) |
| Price | Free | 5% of revenue after the first $1 million, plus rented machines |
| Future | A new version every three to five months that breaks things. We pin one | Unreal 6, in early access from late 2027, drops the current way of writing game code ([Epic](https://www.unrealengine.com/news/an-update-on-blueprints-and-the-path-to-ue6)) |

Others we ruled out:

| Option | Why not |
|---|---|
| Unity | The renderer with the features we need gets [no new features](https://unity.com/topics/render-pipelines-strategy-for-2026), and the one with a future doesn't yet draw relative to the camera, which true scale requires. Agents on cloud machines need a license server, and its headless editor draws nothing |
| Godot 4.8 | Agents work very well in it, and we got a correct picture from it without a graphics card. But it has no way to draw very dense geometry, accepts no AI-written fixes, and we would replace so much of its renderer that little would be left |
| Our own engine from nothing | Every space engine of this kind that we could date took many years or many people. Bevy uses the same graphics library we would, so we can still end up here one piece at a time |
| UNIGINE | Built for simulation and large worlds, but [Windows and Linux only](https://unigine.com/products/community/technical-specs) |
| BRUTAL, behind *Kitten Space Agency* | A toolkit with no renderer, in C#. The studio using it says the game took over 130,000 hours and is still an early test version |

## 2. Why we recommend Bevy

We gave the evidence to three independent AI judges. Two chose without seeing our recommendation, and one was asked to argue against it as hard as it could. All three put Bevy first and were about two-thirds sure. So this is a clear choice, not an easy one.

**Agents can close the loop.** The most useful thing an AI author can have is a fast, honest answer to "did that work?". On our ordinary cloud machines, with no graphics card, we built Bevy 0.20.1, drew a true-size Earth with a 40-meter spacecraft in front of it, and saved the picture from code. A small change rebuilt in six seconds. Bevy's own project [tests itself the same way](https://raw.githubusercontent.com/bevyengine/bevy/main/.github/workflows/example-run.yml). For Unreal 5 we found no working report of drawing without a graphics card, and one where Epic's staff said it [likely can't](https://forums.unrealengine.com/t/running-unreal-editor-game-or-unreal-client-in-a-linux-container/2656254).

![A true-size Earth with a blue horizon and a small crude spacecraft in front of it](images/earth-and-craft-no-graphics-card.png)

*Drawn by our test program on a cloud machine without a graphics card. The spacecraft is a placeholder and the ground is empty. It proves the scale and the working loop, not the look.*

**Everything is text.** Code, shaders, scenes and content can be compared, reviewed and merged line by line, which is how many agents work on one project without damaging each other's work.

**The hard parts are ours either way.** No engine here has a true-scale planet, a frame system that reaches 120 AU, vehicles whose shape changes with every design, or consoles generated from them. The more of the picture we make ourselves, the less a big engine adds.

**Unreal's best features may miss our main objects.** Rockets, consoles and bases are generated while the game runs. Unreal's dense-geometry system is set up in its editor, and one developer reports that its builder [can't be included in a finished game](https://forums.unrealengine.com/t/runtime-dynamic-mesh-nanite-builder/2689146). Others report that the data its lighting wants for generated shapes [crashed finished games](https://forums.unrealengine.com/t/is-the-dynamicmeshcomponents-distance-field-generation-option-editor-only/2244548) and was then dropped; one of them restored it with custom code. These are forum posts, not Epic's word, so it is our least certain reason.

**It suits the art we planned.** The game's look rests on real terrain data, physically correct sunlight, generated machines and plumes driven by simulation. It has no human faces, no walkable interiors and no hand-made levels ([canon](../design/canon-brief.md)), and those are where Unreal's lead is widest.

**We can leave.** Our drawing passes will use the graphics library below Bevy (wgpu) through a narrow interface of our own, never Bevy's internals. So we can replace its renderer piece by piece, as the makers of [*Tiny Glade*](https://80.lv/articles/exclusive-tiny-glade-developers-discuss-bevy-proceduralism-publishers-cozy-games) did.

## 3. The case against us

This is the strongest honest case for Unreal, and our answer.

| The case | Our answer |
|---|---|
| "AAA" is judged on the screen. Unreal ships lighting, dense geometry, clouds, effects and audio that we would spend a long time approaching | True, and most visible at launch sites and bases. So the first experiment is a beauty test with a pass mark ([09](09-risks-and-first-experiments.md), X-01). If we fail it twice, we build the same scene in Unreal and Puyang compares |
| AI has already built impressive Unreal scenes without a person opening the editor | It has: an online game zone in November 2026, on one rented machine with a graphics card, by a mix of models. Its author called it a very good prototype, not a finished game, and looked at every build and bought or generated the art with other services ([Shazoo](https://shazoo.ru/2026/12/01/194915/entuziast-za-nedeliu-potratil-1266-milliardov-tokenov-i-1120-dollarov-v-claude-fable-52-dlia-sozdaniia-mmorpg-na-unreal-engine-59)) |
| The first two gates, a test stand and a cockpit, are ground and interior scenes, where Unreal is strongest | True. We expect Unreal to win a side-by-side of the launch pad for the first year or more. The lead is largest on hand-placed scenery, which we have little of, and it doesn't grow while ours improves |
| Bevy has no large 3D game to its name, two or three paid staff and a breaking release every few months | True. We pin a version, carry our own fixes and use little of it. If Bevy stopped tomorrow, we would still have its source and a working game |
| Bevy accepts no fixes written by AI | True, under its [contribution policy](https://bevy.org/learn/contribute/policies/ai/). Our fixes stay in our copy |
| Models know Unreal's C++ better than the newest Bevy | Partly. On 110 real Unreal tasks the best model passed 46% ([study](https://arxiv.org/html/2607.03525v3)). Bevy changes faster than models learn, so agents work from its pinned source |

**Choose Unreal instead if** consoles matter, or launch sites and colonies must look film-grade in the first release, or the first public trailer matters more than how fast we can change things.

## 4. What each choice costs

| | Bevy | Unreal |
|---|---|---|
| License at $10 million lifetime revenue | $0 | $450,000 (5% of the $9 million above the first million, before the store's share) |
| Seeing pictures while building | $0 for correctness, on the machines we have. Speed and beauty need a graphics card: Puyang's Mac, or a rented one at about $31 for every 10 hours | About $3.12 an hour for each machine at [GitHub's price](https://raw.githubusercontent.com/github/docs/main/content/billing/reference/actions-runner-pricing.md). Five machines for 8 hours on 22 days is about $2,750 a month. A plain rented PC costs less: the online game above paid about $120 for its machine for nine days |
| Time to a first build from nothing | 46 processor-minutes, measured | Epic's ready-made Linux build is about 39 GB packed and 70 GB unpacked, by one [user's report](https://forums.unrealengine.com/t/storage-required-to-install-unreal-engine-5-8-1/2740177), and doesn't fit our cloud machines |
| Work the other choice wouldn't need | Clouds, effects, audio graph, upscaling on the Mac, tools for looking at a scene | A bridge between Rust and Unreal, keeping its physics and world system out of the way, and a decision about Unreal 6 |

## 5. Platforms

| Platform | Proposal |
|---|---|
| Windows | From the first nightly build. 93.6% of [Steam's users](https://store.steampowered.com/hwsurvey/Steam-Hardware-Software-Survey-Welcome-to-Steam) in November 2026 |
| Mac with Apple Silicon | From the first nightly build. Only 2.3% of Steam's users, but it is where we assume Puyang plays every build, and supporting it later costs more |
| Linux | Always builds and passes tests. Sold once a person has played it there |
| Consoles, VR | Not planned |

[08-platforms-and-performance.md](08-platforms-and-performance.md) has the machines, budgets and reasons.

## 6. What past space games teach

| Game | What happened | What we do |
|---|---|---|
| Kerbal Space Program | Every part was its own rigid body joined to its neighbors, so rockets wobbled. Its creator later [moved to one body per vehicle](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2107090&count=60&maxlength=0) with stresses computed inside it | One body per vehicle from the start |
| KSP2 | [Reported causes](https://forum.kerbalspaceprogram.com/topic/224927-summary-ksp2-development-timeline-what-we-know), from anonymous staff: about a year lost to inherited code, promises of colonies and multiplayer before the core worked, speed tests that didn't arrive in time | Clean start; five complete releases; budgets checked on every change |
| Outer Wilds | An engine upgrade [changed the physics](https://www.gamedeveloper.com/design/breaking-the-laws-of-physics) its planets relied on | The engine's physics never decides anything |
| Kitten Space Agency | A veteran team, a real-size Solar System and no loading screens after about a year. After two and a half years, [still an early test version](https://www.gamespress.com/Kitten-Space-Agency-Celebrates-One-Year-of-Pre-Alpha) | Expect the sky quickly and the game slowly |
| Principia, a KSP mod | Real gravity between bodies, smooth at [100,000 times normal speed](https://raw.githubusercontent.com/wiki/mockingbirdnest/Principia/Installing,-reporting-bugs,-and-frequently-asked-questions.md), because it owns the positions of everything | Our core owns every position |
| Juno: New Origins | The closest finished game to ours: engines and tanks with adjustable dimensions, and player programming | Study what its players found hard |
| Microsoft Flight Simulator 2024 | The launch failed because the world had to be [streamed from servers](https://www.pcgamer.com/games/sim/despite-running-load-tests-that-simulated-200-000-users-microsoft-flight-simulator-2024-devs-admit-that-they-completely-underestimated-how-many-players-would-actually-want-to-play-their-game) | Everything is on the player's disk |

We found no finished game that combines true scale, vehicles players design by dimension, working cockpits, bases and interstellar flight.

## 7. If Puyang agrees

1. Bevy 0.20 is pinned, and the first repository skeleton follows [01](01-architecture.md) and [07](07-testing-and-build.md).
2. The six opening experiments in [09](09-risks-and-first-experiments.md) run first. X-01, the beauty test, comes back to Puyang as a picture and a clip.
3. The four events in 09, section 4, reopen this decision.

If Puyang picks Unreal, documents 02, 04, 05 and most of 06 stand. 03, 07 and 08 are rewritten where they are marked "Depends on the engine choice", agents need rented machines, and Puyang has to accept Epic's license first.

## Open questions

| Question | Who decides |
|---|---|
| Engine and platforms | Puyang |

## Sources

Links are inline, read between 2026-12-24 and 2026-12-25. Prices and shares are as of those dates. Our own measurements were made on a shared 4-core cloud machine without a graphics card; treat times as ±50%.

No agent will open Epic's engine code, installers or containers unless Puyang says so.
