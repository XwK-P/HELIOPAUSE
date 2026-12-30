# Platforms and performance

We build for Windows and Apple Silicon Macs together from the first nightly build, keep Linux working all along because our own tests run on it, and plan no console release. Puyang chose this with the engine on 2026-12-25. Windows is where the buyers are: 93.6% of Steam's users in November 2026, against 2.3% on Macs. We build for Windows 11, which 73% have. Windows 10 isn't planned, but we keep starting the nightly build on it in case Puyang wants it. The Mac is there because Puyang judges every build on one, a Mac mini with an M6 chip and 16 GB, and because it costs little to keep both working from the start and a lot to add one later. The simulation runs the same on every machine we support. Only the picture, the highest time warp and the number of unattended flights computed at once depend on how fast a computer is. Every speed here is a target. Only the night engine's has been measured on a real graphics card so far (section 3).

Status: approved by Puyang, 2026-12-25

## 1. Decisions

| Topic | Proposal | Reason | Rejected |
|---|---|---|---|
| Windows 11, x86-64 | First-class from the first nightly | The market | |
| Windows 10 | Not supported, unless Puyang asks for it before the first public build. The nightly build is started on it, so that stays possible | 20% of Steam's users, falling by almost a point a month | Dropping it unseen |
| macOS on Apple Silicon | First-class from the first nightly | It is Puyang's machine. About 90% of Mac players on Steam | Intel Macs: macOS 27 no longer runs on them, and macOS 28 drops most support for Intel-only programs ([MacRumors](https://www.macrumors.com/2026/09/24/macos-golden-gate-features-removed/)) |
| Linux and SteamOS | Builds and passes every test from day one. Sold as a native build once a person has played it there | 4.2% of Steam and growing; our agents work on it | Promising it before anyone has played it |
| Steam Machine, Valve's living-room PC | Tested after orbit and return. Aim for Valve's Verified mark | One fixed machine, about as fast as an RTX 3060, so above our Minimum: 6 cores, 16 GB, 8 GB of graphics memory ([review](https://gamersnexus.net/pre-built-pc/valve-steam-machine-review-gpu-cpu-benchmarks-steamos-test-thermals-noise-and-price)). Verified asks for [1080p at 30 frames a second](https://partner.steamgames.com/doc/steamhardware/compat) | |
| Steam Deck | Not a target. Try it after orbit and return | Four slow processor cores, shared memory and a small screen for dense instruments | |
| Consoles | Not planned in any release | No proven route for a Rust game with its own renderer, and nothing in the design needs one | Designing for one just in case |
| Virtual reality | Not planned | 1.6% of Steam users have a headset; the game design makes no promise | |
| Store | Steam first | It has the players, cloud saves and test branches | |

**Depends on the engine choice.** With Unreal, consoles would become easier to reach but not free of doubt, because our Rust simulation still needs an approved compiler on each. The Mac would become the weaker platform, because several of Unreal's best features are still marked beta or experimental there ([00](00-engine-decision.md)).

**What a console would take.** Bevy's makers say consoles "don't have tier 1 support" because of secrecy agreements ([Bevy 0.15](https://bevy.org/news/bevy-0-15/)). One company says its Rust compiler can already be used to ship on Xbox and is preview-only on PlayStation 5; it is an invitation-only test version and names no released game ([Akaganite](https://akaganite-landing-dd5.pages.dev/)). The next Xbox is announced to play PC games ([Xbox](https://news.xbox.com/en-us/2026/03/11/project-helix-building-next-generation-of-xbox/)), so a Windows game may reach it without a port. We look again before release III.

## 2. What players own

[Steam's survey for November 2026](https://store.steampowered.com/hwsurvey/Steam-Hardware-Software-Survey-Welcome-to-Steam), and its [Mac page](https://store.steampowered.com/hwsurvey/?platform=mac):

| | All of Steam | Macs on Steam |
|---|---|---|
| System | Windows 93.6% (Windows 11 73%, Windows 10 20%), Linux 4.2%, macOS 2.3% | |
| Memory | 16 GB 41%, 32 GB 37%, 8 GB 7% | 16 GB 44%, 8 GB 28%, 24 GB 12% |
| Graphics memory | 8 GB 35%, 12 GB 21%, 16 GB 17%, 6 GB 7%, 4 GB 6% | Shared with main memory |
| Processor cores | 8 cores 29%, 6 cores 27%, 4 cores 12% | 10 cores 36%, 8 cores 33% |
| Screen | 1920 × 1080 50%, 2560 × 1440 22%, 3840 × 2160 5% | 1470 × 956 and similar laptop sizes |
| Free disk | 17% have under 100 GB, 24% have 100 to 249 GB | |
| Common graphics | RTX 5070, 3060, 4060 and 3050 class, 3 to 4% each | M4 17%, M1 14%, M5 12%, M2 10% |

Memory prices more than doubled during 2026 ([PC Games Hardware](https://www.pcgameshardware.de/RAM-Hardware-154108/Specials/DDR5-prices-December-2026-RAM-barometer-1562045/)), and one forecast has them leveling off only in the second half of 2027 ([TechPowerUp](https://www.techpowerup.com/355289/dram-prices-may-level-off-in-late-2027-before-dropping-in-2028?cp=2)). So we shouldn't count on players owning much more memory by our first release. That is why 16 GB of main memory and 8 GB of graphics memory must be comfortable, not merely enough to start.

## 3. Machines we design for

These are our proposals. They become promises only after measurement on the machines themselves.

| | Minimum | Recommended (the reference machine) | High | Ultra |
|---|---|---|---|---|
| Aim | 1080p, 30 frames a second | 1440p, 60 frames a second | 4K, 60, with upscaling | 4K, 60, scaled up from 1440p |
| Windows processor | 6 cores, 2020 class | 8 cores, 2023 class | 8 or more, newest | Same |
| Windows graphics | GTX 1660 or RTX 3050, 6 GB | RTX 4060 class, 8 GB | RTX 5070 class or better, 12 GB | RTX 5080 class or better, 16 GB |
| Mac | M2 with 16 GB, about 1280 × 800 scaled up | M5 Pro or M4 Max with 24 GB, 1440p scaled up from about 1080p | M5 Max | M5 Max with 40 graphics cores |
| Memory | 16 GB | 16 GB (32 GB comfortable) | 32 GB | Same |
| Disk | Solid-state, required | Same | Same | Same |
| System | Windows 11; macOS 26 | Same | Same | Same |

High and Ultra are for players who want more. Neither is a gate, and nothing is held back for them. Ultra differs from High in its smoke alone: the same cloud, with finer billows, torn rims and deeper shade between them.

**Most Macs are weaker than our Windows Minimum.** About 60% of Macs on Steam have base chips. *Cyberpunk 2077* at 1080p runs at 26 frames a second on a base M4 without upscaling, 39 with it, and 13 on an M1 laptop even with it ([Tom's Hardware](https://www.tomshardware.com/laptops/gaming-laptops/cyberpunk-2077-has-been-tested-on-several-apple-silicon-generations-results-range-from-around-13-to-105fps-at-1080p-depending-on-mac-and-game-settings-tested)). Our scenes are different, so this is a warning and not a prediction. It means the first Mac release needs an upscaler, and that an M1 will be tried but isn't promised. The same chip can also be 40% faster in a laptop with a fan than in one without ([Notebookcheck](https://www.notebookcheck.net/Apple-MacBook-Air-13-M5-gasps-for-air-as-MacBook-Pro-14-M5-shows-40-higher-gaming-performance-in-Cyberpunk-2077.1264788.0.html)), so a test names the laptop, not only the chip.

**Puyang's Mac sits between our two Mac classes.** The base M6 has 12 processor cores, 12 graphics cores and a fan ([Apple](https://support.apple.com/en-us/128108)). On one graphics test it scores 88,922, against 40,148 for our Minimum, the M2, and 131,180 for an M5 Pro ([Geekbench](https://browser.geekbench.com/metal-benchmarks)). That is 2.2 times the first and two thirds of the second. It runs *Cyberpunk 2077* at 1080p, without upscaling, at 56 frames a second on medium settings and 38 on ultra ([a personal test](https://nyaa.sh/reviews/mac-mini-m6-gaming), on a 24 GB machine). What follows from that:

- **What we aim for there:** a 1080p picture scaled up to Puyang's screen, at 30 frames a second or better. The night engine, timed there on 30 December 2026 at Minimum, runs at 211, and its slowest 1% at 118 ([measured](x01-night-engine.md#what-it-costs)). It has no terrain, sea or clouds, so for the later scenes this is still a goal. Sixty at full settings is not a promise on this machine. The Windows PC and the faster Macs will look better than what Puyang sees.
- **What it tells us about weaker Macs:** a 1080p picture has twice the pixels we ask of an M2. So Minimum settings at 1080p on this Mac load each unit of graphics power about as hard as the Minimum picture loads an M2. It hints at the M2 result and doesn't replace testing one.
- **Memory is a real test.** Its 16 GB is exactly our Minimum, so the 10 GB limit of section 5 applies to it in full.
- **What it can't show:** battery behavior, a laptop's heat, or anything on Windows.

Where other documents say "the reference machine", they mean the Recommended Windows PC. It doesn't exist yet. On 2026-12-30 Puyang decided against renting one for now. So experiment X-14 ([09](09-risks-and-first-experiments.md)) waits for the PC that checks need regularly from The Seat, and is judged before the work on The Seat's speed begins. A rented one will do until the first public build. Until orbit and return we gate on counts (section 5), and until X-14 is judged The Stand also has a limit in milliseconds on the Mac mini ([09](09-risks-and-first-experiments.md)). An 8 GB Mac isn't supported: 28% of Mac players on Steam have one, but the game, its terrain cache and the system would share those 8 GB.

An M1 and an M2 lack hardware ray tracing, and an M1 lacks 64-bit atomics, which is one reason our own drawing code needs neither.

## 4. What the graphics layer may rely on

| Feature | Rule | Why |
|---|---|---|
| Vulkan 1.3 level features on Windows and Linux; Metal 3 on Macs | Required | Every machine in section 3 has them |
| Compute shaders, indirect drawing, storage textures, texture arrays | Required | The base of our terrain, plume and console passes |
| 64-bit floating-point numbers in shaders | Never used | Apple's Metal has none |
| 64-bit atomics | Optional only | An M1 has none, an M2 only minimum and maximum |
| Mesh shaders | Optional only | The library we use turns them off on [Apple's virtual machines](https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/wgpu-hal/src/metal/adapter.rs), and they fail on software drawing, so our tests couldn't see them |
| Hardware ray tracing | Optional, later | Bevy's version is experimental and has no noise removal on the Mac ([Bevy 0.20](https://bevy.org/news/bevy-0-20/)) |
| Upscaling | Temporal anti-aliasing with our own resolution scale at first. DLSS on NVIDIA cards. Apple's MetalFX by the first Mac release. AMD's FSR after that | Bevy 0.20.1 ships DLSS only. A third-party [MetalFX add-on](https://docs.rs/bevy_metalfx) for it exists; we haven't tried it. AMD's own kit now supports the graphics system we use, by a [news report](https://www.gamingonlinux.com/2026/10/amd-fsr-sdk-2-4-is-out-with-fsr-upscaling-4-1-2-for-older-hardware-and-vulkan-support/) |
| HDR display output | Planned, after orbit and return | Not in Bevy 0.20.1; merged for a later version |

**The quality ladder.** Settings may change resolution, terrain detail, shadow quality, cloud and plume steps, particle counts and console sharpness. They may never change physics, scale, instrument readings, what a gauge can show, or whether the ground under a landing leg is right.

## 5. Budgets

Per-pass graphics budgets are in [03](03-rendering-and-planets.md), section 11. Simulation costs are in [02](02-simulation-runtime.md), section 15. The rest is here. All are targets.

| Budget | Windows Minimum | Mac Minimum | Recommended |
|---|---|---|---|
| Frame | 33.3 ms | 33.3 ms | 16.7 ms |
| Slowest frame during a change of place | 50 ms | 50 ms | 50 ms |
| Main thread, per frame | 12 ms | 12 ms | 6 ms |
| Simulation, one player-flown vehicle at 1x | 40% of one core | 40% of one core | 25% at most, 5% as the goal ([02](02-simulation-runtime.md), section 15) |
| Main memory, whole game | 8 GB | 10 GB for both together | 10 GB |
| Graphics memory, whole game | 5 GB | in the 10 GB | 6.5 GB |
| Disk reads while flying, peak | 20 MB/s | 20 MB/s | 20 MB/s |
| Start to main menu | 20 s | 20 s | 10 s |
| Main menu to a loaded campaign | 20 s | 20 s | 10 s |
| Input to picture | 80 ms | 80 ms | 50 ms |

A 16 GB Mac shares one pool between the game's memory, its graphics and the system, so it gets its own, smaller limit.

**Where we expect the memory to go** (estimates; only the terrain rows come from a count in [03](03-rendering-and-planets.md)):

| Part | Windows Minimum | Mac Minimum | Recommended |
|---|---|---|---|
| Graphics: terrain cache and body maps | 0.46 GB | 0.46 GB | 0.76 GB |
| Graphics: frame images and shadows | 1.0 GB | 0.7 GB | 2.0 GB |
| Graphics: vehicles, Sites, consoles, textures | 2.3 GB | 1.6 GB | 2.5 GB |
| Graphics: effects, driver and spare | 1.2 GB | 0.7 GB | 1.2 GB |
| Main: campaign, copies and flight jobs | 2.5 GB | 2.0 GB | 3.5 GB |
| Main: terrain heights and content | 2.0 GB | 1.5 GB | 2.5 GB |
| Main: sound, program, engine and spare | 3.5 GB | 3.0 GB | 4.0 GB |

**Until orbit and return, we gate on counted work instead of time** ([07](07-testing-and-build.md), section 6). The counts stay in force afterwards. These limits apply on any computer, including one with no graphics card, and a change that breaks one doesn't merge.

| Count, per frame unless stated | Limit at Recommended |
|---|---|
| Draw calls | 3,000 |
| Triangles sent, all passes but shadows | 4 million |
| Terrain tiles drawn; uploaded | 750; 24 |
| Bytes uploaded to graphics memory | 16 MB |
| Live particles | 1 million |
| Render pipelines created after the main menu | 0 |
| Full-screen passes at full resolution | 12 |
| Memory allocations on the main thread | 200 |

**Laptops.** Half of what we target runs on a battery and a small fan. So the game drops to 30 frames a second when paused or in the background, unattended flight jobs use at most half the cores on battery power, and a "quiet" setting caps the frame rate. Whether flights should compute at full speed while the player is only reading at the Bench is an open question in [01](01-architecture.md).

## 6. Install size

| Part | Estimate |
|---|---|
| Program, content files, sound, textures | 5 GB |
| Earth at 60 m | About 31 GB at height steps of 2 m, the only lossless rate we have measured ([06](06-content-and-assets.md)). Our target of 0.25 m steps costs more, perhaps 20 GB more |
| The Moon and Jupiter at close detail | About 3 GB (the Moon at 100 m, 3 bits a texel for height and 1 for color, all levels; Jupiter adds little) |
| Every other body at distant detail: light, shape and cube map | 1 GB |
| **First full release** | **40 GB at 2 m steps, which is all of our limit, and up to about 60 GB at our 0.25 m target, which is over it. X-09 in [09](09-risks-and-first-experiments.md) decides** |
| Later: the Moon's landing sites, and Mars | Not known until heights are packed without loss |

We propose a limit of **40 GB for the first release and 80 GB for the last**. We haven't shown that the first limit holds. If heights without loss don't fit, Earth's far-from-Site land is stored coarser, not the ground near launch and landing Sites. Finer Earth data (30 m) is an optional free download. Seventeen percent of Steam's users have under 100 GB free, which is why this isn't larger. The Stand and The Seat need under 3 GB.

## 7. Input

| Device | Support |
|---|---|
| Mouse and keyboard | Everything, from the first build |
| Gamepad | Flying and consoles from The Seat; everything, including writing Procedures, by the first public build |
| Flight sticks, throttles, pedals, button boxes | Any device the system reports, with a mapping screen, from orbit and return |
| Head tracking | From orbit and return, on systems whose tracking software offers an open interface |

All input becomes Commands ([01](01-architecture.md)), so a control can be remapped, recorded and replayed the same way. The analog value a stick sends is stored in the command, so a replay doesn't need the stick.

## 8. Shipping to players

- **Mac.** A single Apple Silicon program, signed and scanned by Apple before release. It needs an Apple developer membership at $99 a year ([07](07-testing-and-build.md)).
- **Windows.** Signed as well, because Windows warns about unsigned programs. The yearly cost depends on the certificate seller and needs a quote.
- **Steam.** Saves sync through Steam Cloud ([04](04-saves-and-replay.md)). The game runs fully offline and has no account of its own.
- **Early Access.** Of 91 games that left Early Access in 2026, 21% earned more at full release than at their first launch, and the median stay was 15 months ([GameDiscoverCo](https://newsletter.gamediscover.co/p/what-happened-to-early-access-graduates)). So the first public build is the launch that counts. We propose no public sale until the first release is finished, as the game design defines it (section 11.7). Selling earlier, once orbit and return is done, would be Early Access and needs Puyang's yes.

## Acceptance checks

| Id | First due | Check |
|---|---|---|
| PLT-01 | Stand | The nightly job produces a Mac build and a Windows build. Each starts, runs a scripted static fire and exits cleanly. The Windows build does so on Windows 11 and on a Windows 10 machine |
| PLT-02 | Stand | Every count in section 5 is measured for each benchmark flight, and exceeding one blocks the merge |
| PLT-03 | Stand | The game draws its test views with 64-bit floating-point shader numbers, 64-bit atomics, mesh shaders and ray tracing all turned off |
| PLT-04 | Seat | During a flight from pad to splashdown at Minimum settings, a 16 GB Windows PC stays under 8 GB of main and 5 GB of graphics memory, and a 16 GB Mac under 10 GB in total with no growth in swapped memory |
| PLT-05 | Orbit | On the reference PC, and on Puyang's Mac at Minimum settings and 1080p, each benchmark flight meets its class's frame budget in 99% of frames, and no frame passes 50 ms. Before the first public build, the same on one Minimum PC, one Minimum Mac and a Steam Machine |
| PLT-06 | Seat | No quality setting changes the World hash of a scripted flight |
| PLT-07 | Public build | The packed install of the first full release is at most 40 GB |
| PLT-08 | Seat, Public build | At The Seat a flight can be flown from pad to splashdown with a gamepad alone, and with a keyboard alone. By the first public build, so can everything the interface offers |
| PLT-09 | Public build | With networking disabled, a new campaign can be started, played, saved and loaded |
| PLT-10 | Orbit, with the power state faked; on a real laptop at Public build | On battery power, flight jobs use at most half the cores, and a paused game draws at most 30 frames a second |
| PLT-11 | Seat | From key press to changed picture takes at most 50 ms on the reference machine, measured by the game from the input event to the shown frame. Once that PC is bought, a person confirms it by filming the screen |

## Open questions

| Question | Who decides |
|---|---|
| Buy or rent the reference PC? The Seat needs it for X-14 and for input delay, and orbit and return for speed. For now Puyang wants none | Puyang, before The Seat |
| Three more test machines before the first public build: a Minimum PC, a Minimum Mac (best as an M2 laptop, because Puyang's Mac is a desktop) and a Steam Machine | Puyang |
| Do we give up Windows 10? We assume yes | Puyang, before the first public build |
| Is the open source game sold at all? If so, in Early Access after orbit and return, or as a full release only? We assume a full release | Puyang |
| Do the Minimum machines hold 30 frames a second with our terrain and plumes, and does the MetalFX add-on work with our drawing code? | [First experiments](09-risks-and-first-experiments.md) |

## Sources

Links are inline. The Steam pages were read from copies stored on 2026-12-10 and 2026-12-23. The machine classes, budgets and counts are our own estimates. The terrain cache figures come from [03](03-rendering-and-planets.md).
