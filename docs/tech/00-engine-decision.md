# Engine and platform decision

**Puyang chose Bevy on 2026-12-25**, for Windows and Mac together. HELIOPAUSE is built in **Rust, with the free Bevy engine around it and our own renderer for planets, plumes, clouds and sky**. AI agents will write everything, and with Bevy they can build the game, fly it and check that a picture is correct on the ordinary machines they already have. Unreal Engine gives a better picture on day one, and nobody has yet shown AI agents building a renderer as good as Unreal's. So we recommended this as a lean, not a certainty, and X-01, one of the experiments that came before any feature work, was designed to prove it wrong cheaply. It passed. The simulation, saves, content and tests don't depend on the engine, so a wrong choice costs the drawing and interface code, not the game. Section 4 of [09](09-risks-and-first-experiments.md) lists what would reopen the decision.

Status: decided by Puyang, 2026-12-25. Sections 1 to 6 are the case as it stood when they chose.

## 1. The options

| | Rust and Bevy, our own planet renderer | Unreal Engine 5.9 around the same Rust simulation |
|---|---|---|
| Picture on day one | Behind. Good materials, shadows and an atmosphere that works from space. No ready-made clouds, terrain or film-grade lighting | The best there is, on Windows |
| Picture in the long run | As good as what we build. Space suits us: one sun, few objects, real data | Better for launch sites and bases. In space, close to even, because most of the planet is ours to build either way |
| Can agents check a picture is correct? | Yes, on their own machines: small stills, seconds each | Probably only on a rented machine with a graphics card, or on a Mac. We haven't tried (section 2) |
| Can agents judge beauty, motion and speed? | No. That needs a graphics card and a person | No. The same |
| Files agents work with | All text | Many are binary, and Epic said in March 2026 that it isn't planning a text form ([Epic staff](https://forums.unrealengine.com/t/saving-unreal-binary-file-assets-as-json-files/2713940)). Its C++ code is text |
| Tools for agents | Bevy's released remote control can't yet send input or take pictures, so we write that | An official, experimental [tool](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) lets agents drive the editor and a finished game |
| True scale | Ours to build. Bevy's positions are 32-bit | Partly built in: 64-bit positions out to 0.29 AU, and a free globe add-on, [Cesium](https://raw.githubusercontent.com/CesiumGS/cesium-unreal/main/README.md). Its world data is an online subscription we can't ship. Beyond 0.29 AU, ours to build |
| Mac | Runs directly on Apple's graphics system. We haven't tested it. No built-in upscaler, though a [third-party one](https://docs.rs/bevy_metalfx) exists | Runs, with its own upscaler. Several headline features need an M2 or later and are marked beta or experimental ([Epic](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine)) |
| Consoles | No proven route | Unreal runs on them. Our Rust simulation would still need an approved compiler for each. One vendor claims Xbox; we found none confirmed for PlayStation 5 ([Akaganite](https://akaganite-landing-dd5.pages.dev/), an undated vendor page) |
| Price | Free | 5% of revenue after the first $1 million, or 3.5% for releases Epic accepts into its program |
| Future | A new version every three to five months that breaks things. We pin one | We could pin 5.9 the same way, but it may be the last large Unreal 5 release. Unreal 6 drops Blueprints and the Actor framework ([Epic](https://www.unrealengine.com/news/an-update-on-blueprints-and-the-path-to-ue6)). A thin shell of ours would use little of either |

Others we ruled out:

| Option | Why not |
|---|---|
| Unity | The renderer with the features we need gets [no new features](https://unity.com/topics/render-pipelines-strategy-for-2026). Its only supported route for agents on cloud machines needs an Enterprise contract ([Unity](https://unity.com/products)) and [draws nothing](https://docs.unity.com/en-us/engine/7000.0/manual/building-and-publishing/docker/introduction) |
| Godot 4.8 | Better than Bevy today on several points: Mac upscaling, HDR, a true-scale mode, and console tools due in 2027. Agents work very well in it, and we got correct pictures without a graphics card. It lost because our planet renderer and simulation in Rust would sit inside a C++ engine: two languages, two builds, and a true-scale version we must compile ourselves. Three AI judges ranked it third, fourth and fourth |
| Our own engine from nothing | Every space engine of this kind that we could date took many years or many people. Bevy uses the same graphics library we would, so we can still end up here one piece at a time |
| UNIGINE | Built for simulation and large worlds, but [Windows and Linux only](https://unigine.com/products/community/technical-specs) |
| BRUTAL, behind *Kitten Space Agency* | A toolkit with no renderer, in C#. The studio using it reports over 130,000 hours of work on a game that is still an early test version |

## 2. Why we recommended Bevy

**Agents can close the loop.** The most useful thing an AI author can have is a fast, honest answer to "did that work?". On our cloud machines, with no graphics card, we built Bevy 0.20.1, drew a true-size Earth with a 40-meter spacecraft in front of it, and saved the picture from code. A small change rebuilt in six seconds. Bevy's own project [tests itself the same way](https://raw.githubusercontent.com/bevyengine/bevy/main/.github/workflows/example-run.yml). For Unreal 5 we found no working report of drawing without a graphics card, and one where Epic's staff said it [likely can't](https://forums.unrealengine.com/t/running-unreal-editor-game-or-unreal-client-in-a-linux-container/2656254).

![A true-size Earth with a blue horizon and a small crude spacecraft in front of it](images/earth-and-craft-no-graphics-card.png)

*Drawn by our test program on a cloud machine without a graphics card. The spacecraft is a placeholder and the ground is empty. It proves the scale and the working loop, not the look.*

**When Puyang chose, we had run nothing on a real graphics card or a Mac, and we have never run Unreal.** The loop above proves correctness only. The first speed measured since then is that of the night engine on Puyang's Mac mini: 211 frames a second on average, at the lowest settings ([measured](x01-night-engine.md#what-it-costs)).

**Everything is text.** Code, shaders, scenes and content can be compared, reviewed and merged line by line, which is how many agents work on one project without damaging each other's work.

**The hardest parts are ours either way.** No engine here includes a true-scale planet that works offline with our physics, a frame system that reaches 120 AU, or consoles generated from vehicles whose shape changes with every design.

**It suits the art we planned.** The look rests on real terrain data, physically correct sunlight, generated machines and plumes driven by simulation. There are no human faces, no walkable interiors and no hand-made levels ([game design](../design/game-design-document.md)), and those are where Unreal's lead is widest.

**We can leave.** Our drawing code will use the graphics library below Bevy (wgpu) through a narrow interface of our own, never Bevy's internals. The makers of *Tiny Glade* kept Bevy's core and wrote their own renderer because their needs [outgrew Bevy's](https://80.lv/articles/exclusive-tiny-glade-developers-discuss-bevy-proceduralism-publishers-cozy-games). It isn't free: we would then also have to draw the interface ourselves.

**Unreal's best features may help us less than they seem.** Our rockets, consoles and bases are generated while the game runs, and Unreal's dense-geometry system is prepared in its editor. One developer reports that its builder [can't be included in a finished game](https://forums.unrealengine.com/t/runtime-dynamic-mesh-nanite-builder/2689146). Others report that the data its lighting wants for generated shapes [crashed finished games](https://forums.unrealengine.com/t/is-the-dynamicmeshcomponents-distance-field-generation-option-editor-only/2244548), though one has since made it work. Bevy is no better here: its own dense geometry is experimental and [not suitable](https://docs.rs/crate/bevy_pbr/0.20.1/source/src/meshlet/asset.rs) for generated shapes. So this narrows Unreal's lead; it isn't an advantage for Bevy.

## 3. The case against us

| The case for Unreal | Our answer |
|---|---|
| **Nobody has shown AI agents building a renderer of this quality** | True, and it is the biggest risk in this plan. In one game-building test the best agent scored 55% on mechanics and 37% on art ([study](https://arxiv.org/pdf/2606.17861)). X-01 in [09](09-risks-and-first-experiments.md) tests it before any feature work |
| "AAA" is judged on the screen. Unreal ships lighting, dense geometry, clouds, effects and audio that we would spend a long time approaching | True, most of all at launch sites, and our first two milestones, a test stand and a cockpit, are that kind of scene. We expect Unreal to win a side-by-side there for the first year or more. The question for X-01 is whether ours is good enough, not whether it wins |
| AI has already built impressive Unreal scenes | It has. In November 2026 agents built an online game zone in nine days without a person opening the editor. Its author reviewed every build and called it a very good prototype, not a finished game ([Shazoo](https://shazoo.ru/2026/12/01/194915/entuziast-za-nedeliu-potratil-1266-milliardov-tokenov-i-1120-dollarov-v-claude-fable-52-dlia-sozdaniia-mmorpg-na-unreal-engine-59)). Another project made one playable shooter level from a three-line prompt in about 44 hours ([Wccftech](https://wccftech.com/claude-fable-5-2-builds-playable-gears-of-war-e-day-clone-from-three-line-prompt-but-estimated-cost-reaches-15000/)). We found nothing comparable for Bevy |
| Bevy has no large 3D game to its name and only two or three paid staff. One studio [left it for Unity](https://deadmoney.gg/news/articles/migrating-away-from-rust) in 2025 after a year, citing breaking updates and AI tools that lagged behind it | True. We pin a version, use little of it, and have agents work from its source. If Bevy stopped tomorrow, we would still have that source and a working game |
| Bevy won't take our fixes | True in practice. Its [policy](https://bevy.org/learn/contribute/policies/ai/) allows careful AI help but bans commits written by AI. Our fixes stay in our copy |
| Models know Unreal's C++ better than the newest Bevy | Probably. On 110 real Unreal tasks the best model passed 46% ([study](https://arxiv.org/html/2607.03525v3)). We still have no such number for Bevy. X-05 measured what a finished change costs instead ([costs](../production/production-plan.md#9-money)) |

**Unreal would be the better choice if** launch sites and colonies must look film-grade in the first release, or the first trailer matters more than how fast we can change things, or consoles matter, or you want faces, cutscenes or walkable interiors. The game design assumes none of those three, but that is still your decision ([its section 14.1](../design/game-design-document.md), rows 1 and 8). If you change either, tell us, because this choice leans on both.

**A second opinion, with its limits.** Three AI judges read the evidence we gathered. Two chose without seeing our recommendation, and one was asked to argue for Unreal as hard as it could. All three put Bevy first, each about two-thirds sure ([their reasons](evidence/engine-judges.md)). They share the gaps in our evidence, so this checks our reasoning, not our facts.

## 4. What each choice costs

| | Bevy | Unreal |
|---|---|---|
| License at $10 million lifetime revenue | $0 | $450,000 at the standard 5% of the $9 million above the first million, before the store's share. $315,000 if the game qualified for [Epic's 3.5% rate](https://www.unrealengine.com/news/whats-changing-in-the-unreal-engine-eula-with-5-9); we haven't checked what that requires |
| A machine with a graphics card | $0.55 to $3.12 an hour, needed for looks and speed. We guess 10 to 40 hours a month, so $6 to $125 | The same price, and probably needed for every picture. Five machines for 8 hours on 22 days: about $480 to $2,750 a month |
| Work the other choice wouldn't need | Clouds, effects, advanced lighting, dense geometry, sound engine, HDR output, Mac upscaling, tools for looking at a scene. We guess 30,000 to 60,000 lines of code | A bridge between Rust and Unreal, and keeping its physics and world system out of the way. We guess a few thousand lines |
| AI usage | The largest cost under either choice, and when Puyang chose we couldn't estimate it. The two Unreal projects above used $6,528 (nine days) and about $14,700 (44 hours, one level) of AI at list price. The nine-day project's author actually paid $1,120, a rented PC included, by using subscriptions. Ours has been measured since, as shares of the Claude plan ([costs](../production/production-plan.md#9-money)) | Same |

The low machine price is our own division of the roughly $120 that the nine-day project paid for its cloud PC, so the real hourly price may have been higher. The high one is [GitHub's](https://raw.githubusercontent.com/github/docs/main/content/billing/reference/actions-runner-pricing.md) for Linux; its Windows machine with a graphics card costs $6.12 an hour. Unreal's full Linux editor takes about 70 GB, by one [user's report](https://forums.unrealengine.com/t/storage-required-to-install-unreal-engine-5-8-1/2740177), and doesn't fit the cloud machines we have now.

**This plan can fail in two ways.** The bigger risk is that the picture never gets good enough: the judge who argued against us expected "a correct, tested game that looks amateur" ([their reasons](evidence/engine-judges.md)). The other is that a good picture takes too long: agents spend their effort rebuilding what Unreal ships, and the game itself waits. So we count it. If drawing and interface work takes more than half of all work between two milestones, the engine decision reopens ([09](09-risks-and-first-experiments.md), section 4).

## 5. Platforms

| Platform | Proposal |
|---|---|
| Windows | From the first nightly build. 93.6% of [Steam's users](https://store.steampowered.com/hwsurvey/Steam-Hardware-Software-Survey-Welcome-to-Steam) in November 2026 |
| Mac with Apple Silicon | From the first nightly build. Only 2.3% of Steam's users, but Puyang plays every build on one, and supporting it later costs more |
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

## 7. What was decided, and what happens next

Puyang was offered three answers: Bevy with our own renderer, Unreal 5.9, or one scene built in both. They chose the first, with Windows and Mac together, Linux kept working and no consoles.

- **Bevy 0.20 is pinned.** Where another document says "Depends on the engine choice", its Bevy half applies. The Unreal half stays as a record of what a change would mean.
- **X-01, the beauty test, comes back as a program and a clip** that Puyang judges on their Mac ([09](09-risks-and-first-experiments.md)).
- **If it fails twice,** drawing work stops and Puyang chooses: accept Epic's license so that we can build the same scene in Unreal and compare, accept the look as it is, or change what the first release must show.

## 8. Epic's license

No agent will open Epic's engine code, installers or containers unless Puyang says so.

## Open questions

| Question | Who decides |
|---|---|
| Do you accept Epic's license, so that we may build a comparison scene? | Puyang, only if our own look fails twice. Until you say yes, we open nothing more |

## Sources

Links are inline, read on 2026-12-24 and 25. Prices and shares are as of those dates. Our own measurements were made on a shared 4-core cloud machine without a graphics card; treat times as ±50%. "We guess" means no measurement or source stands behind the number.
