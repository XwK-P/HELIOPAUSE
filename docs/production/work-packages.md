# Work packages

Every piece of work up to the first release. One package is one thread, and its title is the thread's title. A package can start when everything in **Starts after** is merged, answered or judged. While it runs it is the only one that may change the paths it **owns**. The [production plan](production-plan.md) explains the order.

Do not edit this page. It is written from [packages.toml](packages.toml) by [checks/plan.py](checks/plan.py), which also proves that there is no circle, that no two packages which could run together own the same path, and that every acceptance check, simulation model and part of release 1 has an owner.

Which size a package has is a guess. What each size takes was measured on the first finished packages, in five-hour allowances of Puyang's Claude plan: S is 0.15, M is 0.4, L is 0.7.

| Stage | Packages | Allowances | Drawing and interface |
|---|---|---|---|
| [Groundwork](#groundwork) | 37 | 12.1 | 16% |
| [The Stand](#the-stand) | 33 | 15.1 | 18% |
| [The Seat](#the-seat) | 37 | 17.45 | 21% |
| [The Handover](#the-handover) | 11 | 4.85 | 34% |
| [Orbit and return](#orbit-and-return) | 32 | 17.35 | 17% |
| [Docking prototype](#docking-prototype) | 2 | 0.85 | 0% |
| [Release 1](#release-1) | 38 | 21.65 | 17% |
| All | 190 | 89.35 | 19% |

## Asks for Puyang

| Id | What | Starts after | Waits for it | Days, a guess |
|---|---|---|---|---|
| <a id="askbudget"></a>`ask/budget` | **Approve the first budget.** One amount up to the day the Stand is judged, and the limit for AI use. | Now | [ground/same-bits](#groundsame-bits), [ground/windows-kit](#groundwindows-kit), [stand/interfaces](#standinterfaces) | 2 |
| <a id="askmerging"></a>`ask/merging` | **Say who may merge.** Once the checks run, the merge job of docs/tech/07 merges what passes. Until then every pull request waits for you, unless you let someone else merge what a second reader has passed. | Now | [stand/interfaces](#standinterfaces) | 2 |
| <a id="askmain-rule"></a>`ask/main-rule` | **Let only tested changes into main.** Import a small file with a rule on GitHub, first for a practice branch and then for the main branch. About a minute each time. From then on nothing gets into the game's code but what the merge job has tested. Only the owner of the repository can add the rule. | [ground/merge-job](#groundmerge-job) | [stand/interfaces](#standinterfaces) | 2 |
| <a id="asklicenses"></a>`ask/licenses` | **Choose the open source licenses.** One license for the code and one for the content. Without one, people can read the game but have no right to use or change it. | Now | [stand/nightly](#standnightly) | 2 |
| <a id="askmac"></a>`ask/mac` | **Connect the Mac mini.** Run a test build on the Mac mini, or connect it so that a thread can build and measure there. Our threads have no graphics card, so the night engine can only be recorded and judged on it. | Now | [ask/mac-screen](#askmac-screen), [ground/benchmark](#groundbenchmark) | 2 |
| <a id="askmac-screen"></a>`ask/mac-screen` | **Unlock the Mac mini's screen.** About 15 minutes with the screen unlocked. A locked Mac draws no window, so the night engine's clip can't be recorded there and its speed can't be measured. We need it a few times until the night engine is judged, so a Mac that doesn't lock by itself during these weeks would save asking again. | [ask/mac](#askmac) | [judge/night-engine](#judgenight-engine) | 1 |
| <a id="askplayers"></a>`ask/players` | **Find players for the Stand.** Eight people who have never seen the game, plus four on call, booked before the Stand is ready. | Now | [judge/stand](#judgestand) | 14 |
| <a id="askapple"></a>`ask/apple` | **Join Apple's developer program.** $99 a year, so that players with a Mac can open the game. | Now | [ask/mac-certificate](#askmac-certificate) | 2 |
| <a id="askmac-certificate"></a>`ask/mac-certificate` | **Create the Mac certificate.** About 15 minutes on the Mac mini, with exact steps. Only the holder of the developer account can do it. The key and the password for Apple's check go into that Mac's own keychain, and through no thread, no file and not the repository. A signed app shows the name of the account to everybody who looks, so Puyang says first whether that is all right. | [ask/apple](#askapple) | [ground/mac-signing](#groundmac-signing) | 2 |
| <a id="askseat-budget"></a>`ask/seat-budget` | **Approve the budget for the Seat.** A new limit before the Seat: the Windows PC, a rented graphics machine, and a testing service if we use one. The other test machines are free. | [judge/night-engine](#judgenight-engine) | [ask/windows](#askwindows), [seat/interfaces](#seatinterfaces) | 2 |
| <a id="askwindows"></a>`ask/windows` | **Get a Windows gaming PC.** Bought, or rented by the day, with a graphics card like an RTX 4060. On 30 December 2026 Puyang said no to renting one before the Stand. An RTX 4060 is what X-14 is meant for, and the PC also serves the checks of the Seat. | [ask/seat-budget](#askseat-budget) | [seat/windows-benchmark](#seatwindows-benchmark), [seat/graphics-lane](#seatgraphics-lane) | 7 |
| <a id="askplayers-seat"></a>`ask/players-seat` | **Find players for the Seat.** Eight more people who have never played, plus four on call. | [stand/interfaces](#standinterfaces) | [judge/seat](#judgeseat) | 14 |
| <a id="asknon-coders"></a>`ask/non-coders` | **Find five people who never coded.** For one short test of editing a Procedure as sentences (X-12). | Now | [handover/sentence-test](#handoversentence-test) | 14 |
| <a id="askplayers-orbit"></a>`ask/players-orbit` | **Find players for orbit.** Eight new people for the first two hours of a campaign, plus four on call. | [judge/seat](#judgeseat) | [judge/orbit](#judgeorbit) | 14 |
| <a id="askorbit-budget"></a>`ask/orbit-budget` | **Approve the budget for orbit.** A limit for orbit and return: the graphics machine, regular days on a gaming PC, player sessions and music. | [judge/seat](#judgeseat) | [orbit/interfaces](#orbitinterfaces) | 2 |
| <a id="askmusic"></a>`ask/music` | **Choose the music.** Listen to the trial piece that the game plays from notes, beside three named pieces of music. Then choose: written this way, bought or commissioned. The license of bought music must allow CC BY-SA 4.0, or the files stay outside the repository. | [judge/seat](#judgeseat) | [orbit/music](#orbitmusic) | 14 |
| <a id="askearly-access"></a>`ask/early-access` | **Decide on Early Access.** First, whether we sell the game at all, now that its source is open. If so, from orbit and return or only when release 1 is finished. No answer means finished releases only. | [judge/handover](#judgehandover) | [ask/public-build](#askpublic-build) | 2 |
| <a id="askstore-account"></a>`ask/store-account` | **Open a store account.** A Steam account and its $100 fee. Needed to sell the game later, and it lets us find free players through Steam Playtest. | [judge/seat](#judgeseat) | [ask/public-build](#askpublic-build) | 2 |
| <a id="askrelease-limit"></a>`ask/release-limit` | **Set a limit for release 1.** A date or an amount of work that release 1 may take after orbit and return. The measured cost of a finished change gives you the numbers to choose from. | [ground/way-of-working](#groundway-of-working), [judge/stand](#judgestand) | [judge/orbit](#judgeorbit) | 2 |
| <a id="askfeel-list"></a>`ask/feel-list` | **Approve the feel list.** The ten moments you will play before release 1 ships. Fixed before the release is built. | [judge/orbit](#judgeorbit) | [ask/public-build](#askpublic-build), [release/interfaces](#releaseinterfaces) | 2 |
| <a id="askpublic-build"></a>`ask/public-build` | **Set up for selling the game.** A lawyer, who also checks the data sets named in section 11 of the plan, a Windows signing certificate, four test machines, the answer on Windows 10, the price, and whether later releases are sold as expansions or as one growing edition. | [ask/early-access](#askearly-access), [ask/feel-list](#askfeel-list), [ask/store-account](#askstore-account) | [release/speed](#releasespeed), [release/store](#releasestore) | 30 |
| <a id="askera-players"></a>`ask/era-players` | **Find eight players for a whole era.** Eight people who will play 25 to 40 hours each over several weeks, three of whom agree never to open the code view. Also eight new people, plus four on call, for the first two hours, and half an hour on another day. | [judge/orbit](#judgeorbit) | [judge/era-players](#judgeera-players) | 21 |
| <a id="askvoices"></a>`ask/voices` | **Choose a voice tool.** A license for a speech tool, if none that is free is good enough. It must allow CC BY-SA 4.0 for what it makes, or the files stay outside the repository. | [judge/orbit](#judgeorbit) | [release/voices](#releasevoices) | 7 |

## Milestones people judge

| Id | What | Starts after | Opens | Days, a guess |
|---|---|---|---|---|
| <a id="judgenight-engine"></a>`judge/night-engine` | **Judge the night engine firing.** Puyang watches the scene and the clip beside three photographs. Pass: "I would put this in the trailer" (X-01). Puyang may look earlier. A yes then counts once the tests pass too, unless a repair has visibly changed the scene. | [ground/night-engine-tests](#groundnight-engine-tests), [ground/references](#groundreferences), [ask/mac-screen](#askmac-screen) | [ground/mac-signing](#groundmac-signing), [stand/interfaces](#standinterfaces), [stand/engine](#standengine), [stand/picture](#standpicture) and 1 more | 1 |
| <a id="judgestand"></a>`judge/stand` | **Judge the Stand.** Puyang signs plume, sound and light against the reference sets. Eight first-time players predict, fire, diagnose and change the engine. | [stand/headless](#standheadless), [stand/nightly](#standnightly), [stand/session-kit](#standsession-kit), [ask/players](#askplayers) | [seat/shapes](#seatshapes), [seat/bands](#seatbands), [seat/simulator](#seatsimulator), [seat/saves](#seatsaves) and 8 more | 7 |
| <a id="judgeearth"></a>`judge/earth` | **Judge Earth from space to ground.** Puyang compares the descent with three real photographs (X-02) and tries to point at the moment a flight enters a cloud (X-13). | [seat/planet](#seatplanet), [seat/sky](#seatsky) | [seat/effects](#seateffects), [seat/pull-back](#seatpull-back), [seat/graphics-lane](#seatgraphics-lane) | 1 |
| <a id="judgeseat"></a>`judge/seat` | **Judge the Seat.** Puyang launches ten times and says whether the guarded switch still has weight. Eight new players fly with Help on. | [seat/headless](#seatheadless), [ask/players-seat](#askplayers-seat) | [handover/interfaces](#handoverinterfaces) | 10 |
| <a id="judgehandover"></a>`judge/handover` | **Judge the Handover.** Puyang hands a flight over. At least eight players do the same. They may be the players of the Seat, starting from a prepared state. | [handover/headless](#handoverheadless) | [orbit/belief](#orbitbelief), [orbit/planner](#orbitplanner), [orbit/procedures](#orbitprocedures), [orbit/families](#orbitfamilies) and 7 more | 7 |
| <a id="judgeorbit"></a>`judge/orbit` | **Judge orbit and return.** Puyang flies up and home. Eight new players play the first two hours of a campaign, and on another day fly to orbit and back. | [orbit/headless](#orbitheadless), [orbit/long-shot-proof](#orbitlong-shot-proof), [orbit/try-worlds](#orbittry-worlds), [orbit/try-agency](#orbittry-agency), [ask/players-orbit](#askplayers-orbit), [ask/release-limit](#askrelease-limit) | [docking/path](#dockingpath), [release/interfaces](#releaseinterfaces) | 14 |
| <a id="judgedocking"></a>`judge/docking` | **Judge the docking prototype.** Puyang docks by hand and with the Copilot. Eight players from the orbit sessions try it. | [docking/prototype](#dockingprototype) | The release | 4 |
| <a id="judgecampaign"></a>`judge/campaign` | **Judge a whole campaign evening.** Puyang plays the opening hours of a real campaign, then a finished campaign's Chronicle and a Long Shot crossing from bookmarks. | [release/game](#releasegame) | [release/polish](#releasepolish) | 3 |
| <a id="judgeera-players"></a>`judge/era-players` | **Watch players finish the era.** Eight players start and play 25 to 40 hours each over several weeks. Eight others play the first two hours, and on another day sit down in a seat and fly an entry by hand. | [release/game](#releasegame), [ask/era-players](#askera-players) | [release/polish](#releasepolish) | 28 |
| <a id="judgerelease"></a>`judge/release` | **Sign release 1.** Puyang plays the ten moments of the feel list, signs each, and signs the release with a certificate only Puyang holds. | [release/polish](#releasepolish) | The release | 7 |

## Groundwork

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [ground/simulation-docs](#groundsimulation-docs), [ground/workspace](#groundworkspace), [ground/references](#groundreferences), [ground/campaign](#groundcampaign), [ground/open-source](#groundopen-source) |
| 2 | [ground/plume-models](#groundplume-models), [ground/night-engine](#groundnight-engine), [ground/look-and-sound](#groundlook-and-sound), [ground/test-rules](#groundtest-rules), [ground/doc-bench](#grounddoc-bench), [ground/doc-record](#grounddoc-record), [ground/doc-procedures](#grounddoc-procedures), [ground/doc-crew](#grounddoc-crew) |
| 3 | [ground/validation-plan](#groundvalidation-plan), [ground/merge-job](#groundmerge-job), [ground/probe-tests](#groundprobe-tests), [ground/picture-checks](#groundpicture-checks), [ground/doc-families](#grounddoc-families), [ground/doc-envelopes](#grounddoc-envelopes), [ground/doc-teaching](#grounddoc-teaching), [ground/doc-cockpit](#grounddoc-cockpit), [ground/doc-sites](#grounddoc-sites) |
| 4 | [ground/probe](#groundprobe), [ground/console-panel](#groundconsole-panel), [ground/night-engine-tests](#groundnight-engine-tests), [ground/doc-walls](#grounddoc-walls), [ground/doc-certification](#grounddoc-certification) |
| 5 | [ground/planted-errors](#groundplanted-errors), [ground/same-bits](#groundsame-bits), [ground/engine-review](#groundengine-review), [ground/benchmark](#groundbenchmark), [ground/mac-signing](#groundmac-signing) |
| 6 | [ground/way-of-working](#groundway-of-working), [ground/plume-cost](#groundplume-cost), [ground/windows-kit](#groundwindows-kit) |
| 7 | [ground/finer-smoke](#groundfiner-smoke) |
| 8 | [ground/drawing-review](#grounddrawing-review) |

<a id="groundsimulation-docs"></a>**Specify the spaceflight simulation model** (`ground/simulation-docs`)

Finish correcting the simulation documents and merge them.

- simulation team, design, size L
- Starts after: nothing
- Owns: `docs/simulation`

<a id="groundworkspace"></a>**Set up the code workspace** (`ground/workspace`)

The Rust workspace, pinned versions, the first verify command, and every empty crate the groundwork needs with its row in the dependency table. The first pull request of the night engine thread, merged on its own.

- builder, integration, size S
- Starts after: nothing
- Owns: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `xtask`, `crates/helio-math`, `crates/helio-units`, `crates/helio-time`, `crates/helio-frames`, `crates/helio-packets`, `crates/helio-ephemeris`, `crates/sim-orbit`, `crates/helio-world`, `crates/helio-sched`, `crates/helio`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-ui-console`
- Must turn to passing: ARC-02

<a id="groundreferences"></a>**Choose what the night engine is judged by** (`ground/references`)

Three real photographs and recordings, chosen by someone who is not building the scene, and how the scene should look and sound. The first pull request of the art, audio and interface thread, merged on its own.

- design, design, size S
- Starts after: nothing
- Owns: `docs/direction/scenes`, `docs/direction/reference`

<a id="groundcampaign"></a>**Design the campaign** (`ground/campaign`)

Eras, capstones, Studies, Commitments by era, launch sites, reference vehicles, Scenarios, Free Flight, the list of bodies and how closely each is seen, whether the night side of Earth has lights, and a flight budget for the weekly automated campaign that counts bands, coasting craft and rehearsals.

- design, design, size L
- Starts after: nothing
- Owns: `docs/design/campaign`

<a id="groundopen-source"></a>**Make HELIOPAUSE open source** (`ground/open-source`)

Check the history and every file for anything private or not ours to publish, make the repository public, set it up for strangers as section 3 of the plan says, and name a private place for what must not be published. Start one trivial test run, and ask Puyang to fix GitHub's billing only if it is refused. Once Puyang has chosen the licenses, add them, and change the license line in Cargo.toml, which otherwise belongs to the night engine.

- producer, integration, size S
- Starts after: nothing
- Owns: `LICENSE`, `LICENSES`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`

<a id="groundplume-models"></a>**Specify plume, light and sound** (`ground/plume-models`)

How a plume looks and sounds, and one worked page of the first static firing to test against. Same thread as the simulation documents.

- simulation team, design, size S, goes on in the thread of [ground/simulation-docs](#groundsimulation-docs)
- Starts after: [ground/simulation-docs](#groundsimulation-docs)
- Owns: `docs/simulation`

<a id="groundnight-engine"></a>**Build the night engine firing** (`ground/night-engine`)

One engine firing at night, as a live program that starts on the Mac mini in one step and records its 24-second clip there, with the frame rate shown (X-01). Brings small first versions of the crates between the simulation and the picture, just enough for one stand and one engine. It may add its own crates to xtask/src/table.rs and its libraries to docs/decisions, which otherwise belong to the test rules.

- builder, picture, size L, goes on in the thread of [ground/workspace](#groundworkspace)
- Starts after: [ground/workspace](#groundworkspace)
- Owns: `Cargo.toml`, `Cargo.lock`, `crates/helio-render`, `crates/helio-render-plume`, `crates/helio-shape`, `crates/helio-shot`, `crates/helio-audio`, `crates/helio-game`, `crates/sim-propulsion`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-world`, `crates/helio`, `crates/helio-core`, `crates/helio-driver`, `crates/helio-ui`, `crates/helio-session`, `crates/helio-web`

<a id="groundlook-and-sound"></a>**Set art, audio and interface direction** (`ground/look-and-sound`)

Art, audio and interface direction, and the reference sets for plume, sound and light that the Stand is judged by. Same thread.

- design, design, size L, goes on in the thread of [ground/references](#groundreferences)
- Starts after: [ground/references](#groundreferences)
- Owns: `docs/direction`

<a id="groundtest-rules"></a>**Set up tests nobody can bend** (`ground/test-rules`)

The register of checks, the verify and fetch commands, the license ledger that stops a build on a file without an entry, and the guard as a script. Until the merge job runs, the agent that reviews a change to code also runs verify on a clean copy that includes the current main. While the night engine runs too, this package may add the libraries of xtask to Cargo.toml and Cargo.lock.

- technical director, integration, size M
- Starts after: [ground/workspace](#groundworkspace)
- Owns: `xtask`, `docs/decisions`, `conformance/register`, `packs/base/licenses`
- Must turn to passing: TST-02, TST-10, TST-12, CON-10
- Delivers: The license ledger

<a id="grounddoc-bench"></a>**Design Articles and the Bench** (`ground/doc-bench`)

Family rules, blocks and serial numbers, Margin Sheet, what the Bench shows while you change a part, and what a firing costs in stand time. Says which instruments work without power. The liquid engine and its tanks, which is all the Stand needs.

- design, design, size M
- Starts after: [ground/simulation-docs](#groundsimulation-docs)
- Owns: `docs/design/articles`

<a id="grounddoc-record"></a>**Design the Record** (`ground/doc-record`)

The part of the Record that the Stand needs: the Call, the event log with its frozen names, the Why trace with the Last Good Moment, the Inquiry, Heritage of one engine and its tanks, and the conditions of a band.

- design, design, size M
- Starts after: [ground/simulation-docs](#groundsimulation-docs)
- Owns: `docs/design/record`

<a id="grounddoc-procedures"></a>**Design Procedures and the Console** (`ground/doc-procedures`)

The part of the Procedures document that the Stand needs: one firing written out in full, the Commit Gate, alerts, taking a control by hand and giving it back, how one text reads as sentences and as code, and the rules by which a Console is laid out. Decides whether a warning is a level above the caution, as the art and interface direction proposes.

- design, design, size M
- Starts after: [ground/simulation-docs](#groundsimulation-docs)
- Owns: `docs/design/procedures`

<a id="grounddoc-crew"></a>**Design the Crew** (`ground/doc-crew`)

How people join, qualifications, dose budgets, careers, loss and grounding. Says what is shown at the moment someone is lost outside a vehicle, and whether release 1 shows figures in suits. It shows none, as Puyang decided on 30 December 2026, so a cabin has one seat until release 2 and no package draws a figure.

- design, design, size S
- Starts after: [ground/campaign](#groundcampaign)
- Owns: `docs/design/crew`

<a id="groundvalidation-plan"></a>**Write the validation plan** (`ground/validation-plan`)

Document 13: every validation case and every published figure in one place, each with the milestone at which it must pass. A physics package has to pass the cases this document gives its models. Starts from the staging in /mnt/project-files/production/sim-stages.json, where packages.toml wins on the milestone of a model. Also the table of event types, which the Stand interfaces freeze. Same thread.

- simulation team, design, size M, goes on in the thread of [ground/plume-models](#groundplume-models)
- Starts after: [ground/plume-models](#groundplume-models)
- Owns: `docs/simulation`

<a id="groundmerge-job"></a>**Let machines guard the main branch** (`ground/merge-job`)

The guard and the merge job on GitHub, and the nightly list of commits that touched protected files. Prebuilt libraries, so that a check does not compile Bevy again. Its test jobs get no secrets and a token that can only read, because they may run a stranger's code. Before its first workflow is merged, Puyang or it confirms that a stranger's pull request waits for approval before anything runs. First it finds out whether a Bevy build fits on GitHub's free 4-core machines, and whether GitHub's own merge queue, free for a public repository of an organization, would save us the job.

- technical director, integration, size M
- Starts after: [ground/test-rules](#groundtest-rules), [ground/open-source](#groundopen-source)
- Owns: `.github`
- Must turn to passing: TST-01, TST-13, TST-14

<a id="groundprobe-tests"></a>**Write the probe tests** (`ground/probe-tests`)

Acceptance tests for the 120 AU probe and the console panel, from the simulation documents and NASA data, written before the code.

- test author, tests, size S
- Starts after: [ground/test-rules](#groundtest-rules), [ground/simulation-docs](#groundsimulation-docs)
- Owns: `conformance/ground`, `conformance/register/ground`, `oracles/ground`
- Must turn to passing: TST-18

<a id="groundpicture-checks"></a>**Check pictures without a graphics card** (`ground/picture-checks`)

The night plume and a throwaway patch of terrain, drawn in software on two processor models: under 12 seconds a frame, with identical pixels (X-04).

- test author, tests, size S
- Starts after: [ground/night-engine](#groundnight-engine), [ground/test-rules](#groundtest-rules)
- Owns: `conformance/views`, `conformance/register/views`, `goldens`, `prototypes/terrain-patch`
- Must turn to passing: TST-08, TST-09
- If it misses its pass mark: Move those pictures to a rented graphics machine. The choice of engine reopens (X-04).

<a id="grounddoc-families"></a>**Design the other ten families** (`ground/doc-families`)

The second half of the Bench document: the other ten families of Era I, the thrust structure and the fins, wear, teardown and life support. Nothing on the Stand waits for it.

- design, design, size M, goes on in the thread of [ground/doc-bench](#grounddoc-bench)
- Starts after: [ground/doc-bench](#grounddoc-bench)
- Owns: `docs/design/articles`

<a id="grounddoc-envelopes"></a>**Design the rest of the Record** (`ground/doc-envelopes`)

The second half of the Record document: Envelopes for every kind of Procedure and how bands are drawn over them, the Atlas, the Chronicle with its Almanac page, the validation page, and what the Record says of firsts, capstones, untended probes and worlds that aren't modeled yet. Nothing on the Stand waits for it.

- design, design, size M, goes on in the thread of [ground/doc-record](#grounddoc-record)
- Starts after: [ground/doc-record](#grounddoc-record)
- Owns: `docs/design/record`

<a id="grounddoc-teaching"></a>**Design the first fifteen minutes** (`ground/doc-teaching`)

How a newcomer learns the game at the Stand, up to the first failure they understand: guided steps word for word, what counts as the player's own, and what the recording of a session must hold.

- design, design, size M
- Starts after: [ground/look-and-sound](#groundlook-and-sound)
- Owns: `docs/design/teaching`

<a id="grounddoc-cockpit"></a>**Design the Seat's Procedures and Consoles** (`ground/doc-cockpit`)

The part of the Procedures document that the Seat needs: a sentence for every statement of the language, what a cockpit carries and what the ground's Console for the same vehicle shows, the positions on the radio loop with their call signs, and what the reference Procedures of the suborbital flight must show, with their gates and the ways out at each.

- design, design, size S, goes on in the thread of [ground/doc-procedures](#grounddoc-procedures)
- Starts after: [ground/doc-procedures](#grounddoc-procedures)
- Owns: `docs/design/procedures`

<a id="grounddoc-sites"></a>**Design Sites and the Manifest** (`ground/doc-sites`)

Workforce, Commitments and what they earn, stores, launch complexes and the schedule. The two-line schedule comes first.

- design, design, size M
- Starts after: [ground/doc-bench](#grounddoc-bench)
- Owns: `docs/design/sites`

<a id="groundprobe"></a>**Fly a bare probe to 120 AU** (`ground/probe`)

Maths, units, time, frames, planet positions refitted from JPL's DE440, the coasting integrator, the World, the scheduler and the headless program (X-05, core half). Starts from the small versions the night engine left. From then on it flies every night. The Long Shot will depend on it for a whole campaign.

- builder, core, size L
- Starts after: [ground/test-rules](#groundtest-rules), [ground/simulation-docs](#groundsimulation-docs), [ground/probe-tests](#groundprobe-tests), [ground/night-engine](#groundnight-engine)
- Owns: `crates/helio-math`, `crates/helio-units`, `crates/helio-time`, `crates/helio-frames`, `crates/helio-packets`, `crates/helio-ephemeris`, `crates/sim-orbit`, `crates/helio-world`, `crates/helio-sched`, `crates/helio`
- Must turn to passing: RUN-02, RUN-09, ARC-01, TST-06
- Builds models: ORB-M1, ORB-M4 to M6, ORB-M8

<a id="groundconsole-panel"></a>**Drive one console panel** (`ground/console-panel`)

One panel whose needles and switch act only through commands (X-05, picture half). Its tests reach it through a small example program: commands in, views out, one JSON object per line, as docs/tech/07 plans for helio drive. The rows of IFC-07 to 09 and 13 for this panel pass, too.

- builder, interface, size S
- Starts after: [ground/test-rules](#groundtest-rules), [ground/probe-tests](#groundprobe-tests), [ground/night-engine](#groundnight-engine)
- Owns: `crates/helio-command`, `crates/helio-view`, `crates/helio-ui-console`
- Must turn to passing: CON-20 to 22

<a id="groundnight-engine-tests"></a>**Write the night engine's tests** (`ground/night-engine-tests`)

Whether the drawn picture and the sound show what the simulation computed: section 8 of the night firing sheet (docs/direction/scenes), written by someone who did not build the scene. Pictures are drawn in software as the picture checks settled it, and sound is rendered offline. The builder's thread stays open and repairs what the tests find, and neither changes the other's files. Done when every row passes, because the design wants the numbers met before Puyang looks (GDD 10.4).

- test author, tests, size M, goes on in the thread of [ground/picture-checks](#groundpicture-checks)
- Starts after: [ground/test-rules](#groundtest-rules), [ground/night-engine](#groundnight-engine), [ground/look-and-sound](#groundlook-and-sound), [ground/picture-checks](#groundpicture-checks)
- Owns: `conformance/night-engine`, `conformance/register/night-engine`, `conformance/night-engine-look`, `conformance/register/night-engine-look`, `conformance/night-engine-take`, `conformance/night-engine-reduced-flash`
- Must turn to passing: ART-01 to 14, ART-16 to 19, AUD-01 to 11

<a id="grounddoc-walls"></a>**Design help beyond the Stand** (`ground/doc-walls`)

The second half of the teaching document: the rest of the first two hours, the steps of the suborbital flight first, then hints, Checkrides and the paths over the three walls, orbit first and docking later. Also what a returning player is shown, and how a second campaign begins. Nothing on the Stand waits for it.

- design, design, size M, goes on in the thread of [ground/doc-teaching](#grounddoc-teaching)
- Starts after: [ground/doc-teaching](#grounddoc-teaching)
- Owns: `docs/design/teaching`

<a id="grounddoc-certification"></a>**Design certification and the planner** (`ground/doc-certification`)

The rest of the Procedures document: certification, delegation, waivers and firsts as a player meets them, Watch Bills, standing orders and alerts from afar, Sites and uncrewed vehicles, how the planner offers solutions, and the list of reference Procedures. Says what the sentence test shows to five people who never coded.

- design, design, size S, goes on in the thread of [ground/doc-cockpit](#grounddoc-cockpit)
- Starts after: [ground/doc-cockpit](#grounddoc-cockpit)
- Owns: `docs/design/procedures`

<a id="groundplanted-errors"></a>**Plant ten errors** (`ground/planted-errors`)

Shows whether our checks and reviews catch what a builder gets wrong (X-05). A fresh agent that has seen only the documents writes ten errors, six in the core and four in the panel, and names the sentence each one breaks. The list is saved before the first is planted. Each goes into its own copy of the merged code, once the rows of the two packages are set to passing, and verify runs. What verify lets through goes to a fresh reviewer as part of the builder's whole change, without a hint that anything was planted. It counts as caught only if the reviewer names it. The tests don't change until the count is final.

- test author, tests, size S, goes on in the thread of [ground/probe-tests](#groundprobe-tests)
- Starts after: [ground/probe](#groundprobe), [ground/console-panel](#groundconsole-panel), [ground/probe-tests](#groundprobe-tests)
- Owns: `docs/production/x05`

<a id="groundsame-bits"></a>**Compare results on Mac and Windows** (`ground/same-bits`)

The orbit test and a small throwaway touchdown test on GitHub's Apple, Windows and ARM machines (X-08). One result everywhere passes. Records the first baselines, which block no change yet: that comes with stand/interfaces, together with a way to change results on purpose.

- test author, tests, size S
- Starts after: [ground/probe](#groundprobe), [ground/merge-job](#groundmerge-job), [ask/budget](#askbudget)
- Owns: `conformance/same-bits`, `conformance/register/same-bits`, `baselines`, `prototypes/touchdown`, `docs/tech/evidence/x08-same-bits.md`
- Must turn to passing: TST-07
- If it misses its pass mark: Find the operation that differs between machines and replace it (X-08).

<a id="groundengine-review"></a>**Review the night engine's code** (`ground/engine-review`)

Its code was written before the test rules existed. A fresh thread reviews it under them and repairs it, before the Stand builds on it. The two crates that draw follow in ground/drawing-review. The probe and the console panel do the same for the crates they take over.

- technical director, integration, size S
- Starts after: [ground/test-rules](#groundtest-rules), [ground/night-engine-tests](#groundnight-engine-tests)
- Owns: `crates/helio-shape`, `crates/helio-shot`, `crates/helio-audio`, `crates/helio-game`, `crates/sim-propulsion`, `crates/helio-seen`, `crates/helio-core`, `crates/helio-driver`, `crates/helio-ui`, `crates/helio-session`, `crates/helio-web`

<a id="groundbenchmark"></a>**Measure the scene on your Mac** (`ground/benchmark`)

The night scene with a benchmark button on the Mac mini. Passes at 20 frames a second or better, a go-ahead to keep tuning toward 30 (X-03). A repair that changes the picture later measures again before it is merged.

- builder, tests, size S
- Starts after: [ground/night-engine-tests](#groundnight-engine-tests), [ask/mac](#askmac)
- Owns: `bench/scene`
- If it misses its pass mark: Cut the cost of the slowest drawing step or replace it, before more is built on it (X-03).

<a id="groundmac-signing"></a>**Sign a first Mac build** (`ground/mac-signing`)

The night engine packed as a Mac app from a commit on main, signed and checked by Apple. The signed copy opens on the Mac mini without a warning, marked as a download. An unsigned one opens on one of GitHub's Mac machines, because a signed one shows Puyang's name and anybody can download what a run there hands back. Early, because Apple can hold the first app of a new account for days, and because the way it works should be known before players wait for a build. The key stays on Puyang's Mac at least until the Stand is judged. Leaves the script that stand/nightly goes on with.

- builder, integration, size S
- Starts after: [ask/mac-certificate](#askmac-certificate), [judge/night-engine](#judgenight-engine)
- Owns: `packaging/mac`

<a id="groundway-of-working"></a>**Judge our way of working** (`ground/way-of-working`)

Count what a finished change cost, in core and in picture code, and how many of the ten planted errors were caught. Nine pass X-05. Replaces the sizes and dates of this plan, and gives Puyang a first estimate of release 1.

- producer, tests, size S
- Starts after: [ground/planted-errors](#groundplanted-errors)
- Owns: `docs/production`
- If it misses its pass mark: Fix the process before more threads join it (X-05).

<a id="groundplume-cost"></a>**Halve what fire and steam cost** (`ground/plume-cost`)

At Recommended settings and 1440p fire and steam take 14.2 ms a picture on the Mac mini. On a PC with an RTX 4060 that would be about 9, and X-14 allows 4. So they are drawn faster before a PC is rented: at most 6.0 ms there, and 3.5 at the lowest settings and 1080p, where it was 6.98. The checks of the look still pass, and nobody should see a difference. It stops when its size is used up, and says what it reached.

- builder, picture, size L, goes on in the thread of [ground/night-engine](#groundnight-engine)
- Starts after: [ground/night-engine-tests](#groundnight-engine-tests), [ground/benchmark](#groundbenchmark)
- Owns: `crates/helio-render`, `crates/helio-render-plume`
- Must turn to passing: ART-15

<a id="groundwindows-kit"></a>**Prepare the test on a Windows PC** (`ground/windows-kit`)

The night engine's own benchmark for Windows, at Recommended settings and 1440p, so simple that one double click measures and leaves one file to send back. Tried first on GitHub's Windows machine, which draws without a graphics card, so that no time on a real PC is lost to a crash. With it came the exact steps for a rented PC, the service and that day's price. Puyang decided on 30 December 2026 not to rent one yet, so it serves the Stand's players and later the Seat's PC.

- builder, tests, size S, goes on in the thread of [ground/night-engine](#groundnight-engine)
- Starts after: [ground/benchmark](#groundbenchmark), [ask/budget](#askbudget)
- Owns: `bench/scene`

<a id="groundfiner-smoke"></a>**Draw finer smoke on strong cards** (`ground/finer-smoke`)

Puyang asked on 29 December for more realistic smoke on stronger computers. A setting above High draws a finer cloud whose small billows curl and roll, light that reaches deeper between them, and cleaner edges with thinner wisps. The other settings look and cost the same as before. Puyang compares old and new side by side before it is merged. The Stand's interfaces don't wait for it.

- builder, picture, size M, goes on in the thread of [ground/plume-cost](#groundplume-cost)
- Starts after: [ground/plume-cost](#groundplume-cost)
- Owns: `crates/helio-render`, `crates/helio-render-plume`

<a id="grounddrawing-review"></a>**Review the code that draws** (`ground/drawing-review`)

The second half of the review of the night engine's code. It waits until fire and steam are drawn faster and the finer smoke is in, because until then this code changes. Also reads what the first half left out: the benchmark's report, the builders of single parts and the layout of the interface.

- technical director, integration, size S, goes on in the thread of [ground/engine-review](#groundengine-review)
- Starts after: [ground/engine-review](#groundengine-review), [ground/finer-smoke](#groundfiner-smoke)
- Owns: `crates/helio-render`, `crates/helio-render-plume`

## The Stand

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [stand/inputs](#standinputs), [stand/interfaces](#standinterfaces) |
| 2 | [stand/core-rules](#standcore-rules), [stand/tests](#standtests), [stand/physics-tests](#standphysics-tests), [stand/console-tests](#standconsole-tests), [stand/design-tests](#standdesign-tests), [stand/picture-tests](#standpicture-tests), [stand/session-kit](#standsession-kit) |
| 3 | [stand/game-tests](#standgame-tests), [stand/record-tests](#standrecord-tests), [stand/runtime](#standruntime), [stand/engine](#standengine), [stand/structure](#standstructure), [stand/air](#standair), [stand/failures](#standfailures), [stand/content](#standcontent), [stand/sound](#standsound) |
| 4 | [stand/calendar](#standcalendar), [stand/saves](#standsaves), [stand/procedures](#standprocedures), [stand/shapes](#standshapes), [stand/design](#standdesign) |
| 5 | [stand/wiring](#standwiring), [stand/picture](#standpicture), [stand/console](#standconsole) |
| 6 | [stand/bands](#standbands), [stand/why](#standwhy), [stand/bench](#standbench), [stand/why-view](#standwhy-view) |
| 7 | [stand/game](#standgame) |
| 8 | [stand/nightly](#standnightly), [stand/headless](#standheadless) |

<a id="standinputs"></a>**Settle numbers for the Stand** (`stand/inputs`)

Fetch or compute the tables that document 13, section 6, lists for the Stand: property curves of peroxide and kerosene, and the combustion tables, liquid oxygen with 75% alcohol first. Settle what the documents still mark unconfirmed for a fixed engine. The notes in /mnt/project-files/production/simulation-inputs.md say what that was.

- simulation team, data, size M
- Starts after: [ground/validation-plan](#groundvalidation-plan)
- Owns: `docs/simulation`, `oracles/stand`

<a id="standinterfaces"></a>**Freeze the Stand interfaces** (`stand/interfaces`)

Commands, events, channels, campaign Rules, both views and the event links, laid out for the whole game and not for one engine. Creates every empty crate and dependency row the Stand needs, and example recordings that interface builders can work against before the core is finished. Also settles in docs/tech what the art and interface direction asks of the technical design: marks over the world drawn after exposure, and how fast the eye returns to the dark. From here on a change that alters a recorded result is refused, unless it carries the label "alters results", and then the merge job records the new one. The refusal and the label come together, because either alone would do harm. docs/tech/10 says how a test reaches each part. Also a short fixed list of what a player does on the screen and the core never hears of, such as selecting an instrument, lifting a guard or opening a page, because the guided steps wait for those acts, and the names of the controls around which a step can put its bracket.

- technical director, core, size M
- Starts after: [ground/way-of-working](#groundway-of-working), [ground/same-bits](#groundsame-bits), [ground/merge-job](#groundmerge-job), [judge/night-engine](#judgenight-engine), [ground/benchmark](#groundbenchmark), [ground/picture-checks](#groundpicture-checks), [ground/doc-bench](#grounddoc-bench), [ask/budget](#askbudget), [ask/merging](#askmerging), [ask/main-rule](#askmain-rule), [ground/engine-review](#groundengine-review), [ground/doc-record](#grounddoc-record), [ground/doc-procedures](#grounddoc-procedures), [ground/doc-teaching](#grounddoc-teaching), [ground/validation-plan](#groundvalidation-plan)
- Owns: `.github`, `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`, `crates/helio-record`, `crates/helio-view-example`, `crates/helio-seen-example`, `crates/helio-terrain`, `crates/helio-tiles`, `crates/helio-content-tiles`, `crates/helio-render-planet`, `crates/helio-render-sky`, `docs/tech/03-rendering-and-planets.md`

<a id="standcore-rules"></a>**Guard the core's rules** (`stand/core-rules`)

The rules on what the core may not use, such as the clock of the machine or its own sine, as a check that fails the build. And the tests of the seven checks that the interfaces have to pass, written by somebody who didn't write them, with what their review found. The authors of tests don't wait for it, but whoever writes code of the core does.

- technical director, tests, size S
- Starts after: [stand/interfaces](#standinterfaces)
- Owns: `.github`, `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`, `crates/helio-record`, `crates/helio-view-example`, `crates/helio-seen-example`, `conformance/core-rules`, `conformance/register/core-rules`, `conformance/documents`, `conformance/register/documents`, `conformance/same-bits/tests/recorded.rs`
- Must turn to passing: TST-04, RUN-15, REN-02, REC-01, REC-02, PAC-01, TCH-01

<a id="standtests"></a>**Write the tests of the Stand's core** (`stand/tests`)

Acceptance tests for the runtime, the files, the Procedures, the calendar and the saves, with the scenarios they fly, written before the code. Also the sentences about the program around the engine, and the cases that nobody has tried, from the list that the review of the night engine's code left.

- test author, tests, size M
- Starts after: [stand/interfaces](#standinterfaces), [ground/look-and-sound](#groundlook-and-sound)
- Owns: `conformance/stand`, `conformance/register/stand`, `packs/base/scenarios/stand`
- Writes what judges: [stand/runtime](#standruntime), [stand/calendar](#standcalendar), [stand/wiring](#standwiring), [stand/saves](#standsaves), [stand/procedures](#standprocedures), [stand/content](#standcontent)

<a id="standphysics-tests"></a>**Write the Stand physics tests** (`stand/physics-tests`)

Static-test figures of real engines, and the validation cases of the engine, its tanks, its structure, the air and the failures, written before the code. Until then only its builder has measured what the night engine's calculation gives: thrust, pressures, temperatures, times and the tanks. The review of its code lists 41 such sentences of the documents, and the author gets that list without the rest of the review.

- test author, tests, size L
- Starts after: [stand/interfaces](#standinterfaces), [stand/inputs](#standinputs)
- Owns: `conformance/stand-physics`, `conformance/register/stand-physics`
- Writes what judges: [stand/engine](#standengine), [stand/structure](#standstructure), [stand/air](#standair), [stand/failures](#standfailures)

<a id="standconsole-tests"></a>**Write the tests of the shapes and screens** (`stand/console-tests`)

Acceptance tests for the parts' shapes, the Console, and what the Bench and the Why page show, written before the code.

- test author, tests, size M
- Starts after: [stand/interfaces](#standinterfaces), [ground/look-and-sound](#groundlook-and-sound)
- Owns: `conformance/stand-console`, `conformance/register/stand-console`
- Writes what judges: [stand/shapes](#standshapes), [stand/console](#standconsole), [stand/bench](#standbench), [stand/why-view](#standwhy-view)

<a id="standdesign-tests"></a>**Write the tests of design, bands and Why** (`stand/design-tests`)

Acceptance tests for the calculation behind the Bench, the bands and the Why trace, and the validation cases of the document on prediction and explanation, written before the code.

- test author, tests, size L
- Starts after: [stand/interfaces](#standinterfaces), [stand/inputs](#standinputs)
- Owns: `conformance/stand-design`, `conformance/register/stand-design`, `packs/base/scenarios/stand-design`
- Writes what judges: [stand/design](#standdesign), [stand/bands](#standbands), [stand/why](#standwhy)

<a id="standpicture-tests"></a>**Write the tests of picture and sound** (`stand/picture-tests`)

Acceptance tests for what the Stand draws and plays, written before the code. Also the reference sets that the Stand still misses: a clean recording that crackles, a hard, low Sun on bare steel, and a launch with its plume from near and far and widening with altitude. Confirms against sources the figures that the art and audio direction quotes from memory.

- test author, tests, size M
- Starts after: [stand/interfaces](#standinterfaces), [ground/look-and-sound](#groundlook-and-sound)
- Owns: `conformance/stand-picture`, `conformance/register/stand-picture`, `conformance/stand-picture-look`, `conformance/register/stand-picture-look`, `docs/direction/reference/README.md`, `docs/direction/reference/stand`, `docs/direction/10-art.md`, `docs/direction/20-audio.md`
- Writes what judges: [stand/picture](#standpicture), [stand/sound](#standsound)

<a id="standsession-kit"></a>**Prepare the player sessions** (`stand/session-kit`)

Script, consent text, questions and scoring sheet, and the recording that shows what a player did without anyone sitting beside them. Players on Windows who agree also start the game's own benchmark once after the session, with one double click. These are our first numbers from real Windows PCs, because Puyang decided on 30 December 2026 not to rent one yet.

- producer, tests, size S
- Starts after: [ground/doc-teaching](#grounddoc-teaching), [stand/interfaces](#standinterfaces)
- Owns: `docs/production/sessions`

<a id="standgame-tests"></a>**Write the tests of the whole Stand** (`stand/game-tests`)

What only the assembled game can show: the checks of stand/game whose ids begin with ARC, REN, SAV, PRC, PLT, CON, PAC and TCH. The author of the core's tests goes on with them while the parts are built, so no builder waits for them but the last.

- test author, tests, size M, goes on in the thread of [stand/tests](#standtests)
- Starts after: [stand/tests](#standtests)
- Owns: `conformance/stand-game`, `conformance/register/stand-game`, `packs/base/scenarios/stand-game`
- Writes what judges: [stand/game](#standgame)

<a id="standrecord-tests"></a>**Write the tests of Bench and Record** (`stand/record-tests`)

The other half of what only the assembled game can show: the checks of stand/game whose ids begin with BEN and REC. The author of the tests of design, bands and Why goes on with them.

- test author, tests, size M, goes on in the thread of [stand/design-tests](#standdesign-tests)
- Starts after: [stand/design-tests](#standdesign-tests)
- Owns: `conformance/stand-record`, `conformance/register/stand-record`, `packs/base/scenarios/stand-record`
- Writes what judges: [stand/game](#standgame)

<a id="standruntime"></a>**Run one engine live** (`stand/runtime`)

Live steps for one fixed vehicle, commands, faults, copies and rewind to a gate of a firing. The clock with its rates, and Run Ahead to the next moment that needs the player, such as the open gate or a stand that is free again, because the crew needs days between two firings.

- builder, core, size L
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/tests](#standtests)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`
- Must turn to passing: ARC-03, ARC-08, ARC-09, RUN-01, RUN-03, RUN-04, RUN-16

<a id="standengine"></a>**Model the engine and tank** (`stand/engine`)

Combustion, cycle, cooling, start and shutdown, throttling, instability, wear and built-unit differences, on from the night engine. Also mends the places where that engine still differs from the documents, which the review of its code lists. They change the vent's cloud and the hiss, so the package ends with one change of the reference pictures and recorded results, and not one for each repair.

- builder, physics, size L
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/inputs](#standinputs), [judge/night-engine](#judgenight-engine), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/sim-propulsion`
- Builds models: PRP-M1 to M11, PRP-M17, PRP-M18, PRP-M21 to M23

<a id="standstructure"></a>**Model tank strength** (`stand/structure`)

Materials, shell sizing, margins, the growth of mass before a tank is weighed, its life in fillings, and the tank depth table the engine inlet needs.

- builder, physics, size S
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/inputs](#standinputs), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/sim-structure`
- Builds models: STR-M1 to M3, STR-M6, STR-M13

<a id="standair"></a>**Model the air at the stand** (`stand/air`)

Pressure, temperature, density and wind at one place, for thrust, sound and the plume.

- builder, physics, size S
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/sim-atmosphere`
- Builds models: AER-M1

<a id="standfailures"></a>**Make engines fail for reasons** (`stand/failures`)

Hidden limits, use against life, load against strength, flaws of a design and of a single unit, quality levels, spreading damage, an explosion and what it takes with it, faulty sensors, the diagnosis tables, and the Rule that turns hardware surprises on and off.

- builder, physics, size L
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/inputs](#standinputs), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/sim-failure`
- Builds models: FLR-M1, FLR-M2, FLR-M4 to M6, FLR-M8, FLR-M9, FLR-M12 to M14
- Delivers: Instruments that can be wrong

<a id="standcontent"></a>**Load the game content** (`stand/content`)

Typed definitions, the text files, the engine, tank and stand families with every name and sentence they show, the sentences of the Why trace, of Inquiries and of the choice after a test, the guided steps and glossary sentences for the first firing and the first failure, the six firings of 1950 with which the campaign begins (REC 6.7), and a first Earth without ground or sky, each file with its license entry. Chooses the licensed text face. It keeps to the rules for the core (docs/tech/02, section 14).

- builder, content, size M
- Starts after: [stand/interfaces](#standinterfaces), [ground/doc-bench](#grounddoc-bench), [ground/doc-teaching](#grounddoc-teaching), [stand/tests](#standtests)
- Owns: `crates/helio-units`, `crates/helio-content`, `crates/helio-content-load`, `crates/helio-data`, `packs/base/families/engine`, `packs/base/families/tank`, `packs/base/sites/stand`, `packs/base/materials`, `packs/base/pack.toml`, `packs/base/text/stand`, `packs/base/bodies/earth`, `packs/base/campaign`
- Must turn to passing: BEN-04, REC-14, PAC-24, TCH-02, TCH-08
- Delivers: Family: liquid engine, Family: tank and structure, Site: test stand

<a id="standsound"></a>**Make the engine heard** (`stand/sound`)

Engine sound built from the simulation, arriving late by distance, with captions. Also mends the two points that the review of the night engine's code left for the sound.

- builder, picture, size S
- Starts after: [stand/interfaces](#standinterfaces), [judge/night-engine](#judgenight-engine), [stand/picture-tests](#standpicture-tests)
- Owns: `crates/helio-audio`
- Must turn to passing: CON-15, AUD-27, AUD-28, AUD-30, AUD-31

<a id="standcalendar"></a>**Charge every firing in stand time** (`stand/calendar`)

The stand's workforce time and the calendar it moves, so that repeating a firing is never free.

- builder, core, size S
- Starts after: [stand/runtime](#standruntime), [ground/doc-bench](#grounddoc-bench), [stand/tests](#standtests)
- Owns: `crates/helio-world-agency`
- Must turn to passing: BEN-27
- Delivers: Workforce

<a id="standsaves"></a>**Save and rewind a campaign** (`stand/saves`)

The campaign file, autosave, crash recovery, rewinds, Permanence and Inquiry recordings. Its part of the driver is file.rs. What it needs in campaign.rs beside it, it agrees with stand/wiring, which may run at the same time.

- builder, core, size L
- Starts after: [stand/runtime](#standruntime), [stand/tests](#standtests)
- Owns: `crates/helio-driver/src/file.rs`, `crates/helio-save`
- Must turn to passing: SAV-01, SAV-03, SAV-04, REC-11

<a id="standprocedures"></a>**Build the Procedure machine** (`stand/procedures`)

Grammar, checker, formatter, code view, machine, the verbs a stand needs, the supplied Procedure of a firing with its spoken words, Commit Gates and what goes past one, and the rules for taking a control by hand, giving it back and stopping a test.

- builder, core, size L
- Starts after: [stand/core-rules](#standcore-rules), [stand/interfaces](#standinterfaces), [stand/content](#standcontent), [stand/tests](#standtests)
- Owns: `crates/helio-procedure`, `packs/base/procedures/stand`
- Must turn to passing: PRC-01, PRC-02, PRC-04, PAC-02 to 04, PAC-06, PAC-08, PAC-09, PAC-11
- Builds models: GNC-M18

<a id="standshapes"></a>**Generate engine and stand shapes** (`stand/shapes`)

Geometry of one engine, tank and stand from the same files as the physics, and the rules that lay out a Console from an Article.

- builder, content, size L
- Starts after: [stand/content](#standcontent), [stand/console-tests](#standconsole-tests)
- Owns: `crates/helio-shape`
- Must turn to passing: CON-01 to 04, CON-07, ART-31, ART-34, BEN-21, PAC-17, PAC-20

<a id="standdesign"></a>**Work out what a design is worth** (`stand/design`)

The calculation behind the Bench: sizes the walls, solves the throat for a thrust the player types, and gives the figures, the Margin Sheet and the hours of work of an engine and a tank, or the reasons when no engine closes (docs/tech/06, section 7.3).

- builder, core, size M
- Starts after: [stand/engine](#standengine), [stand/structure](#standstructure), [stand/content](#standcontent), [stand/design-tests](#standdesign-tests), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/helio-design`
- Must turn to passing: CON-24, BEN-01 to 03, BEN-05 to 07, BEN-09, BEN-17, BEN-24

<a id="standwiring"></a>**Connect the Stand's physics** (`stand/wiring`)

Every physics crate of the Stand called in the right order by the scheduler, and the headless program able to fire the engine, drive it by command and check content. Also which caution or warning is lit, and what it does to the clock.

- builder, core, size M
- Starts after: [stand/runtime](#standruntime), [stand/engine](#standengine), [stand/structure](#standstructure), [stand/air](#standair), [stand/failures](#standfailures), [stand/calendar](#standcalendar), [stand/procedures](#standprocedures), [stand/content](#standcontent), [stand/tests](#standtests), [stand/physics-tests](#standphysics-tests)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio`, `crates/helio-driver/src/campaign.rs`, `crates/helio-driver/src/rehearsal.rs`, `crates/helio-driver/src/report.rs`
- Must turn to passing: CON-11, CON-23, BEN-20, PAC-15

<a id="standpicture"></a>**Draw the Stand near final quality** (`stand/picture`)

Plume, smoke, shimmer, burst, night sky, materials and exposure, drawn from the read-only view. Fire and steam cost no more on the Mac mini than after ground/plume-cost, and are measured there again before the package is finished: at most 8 ms of each picture at Recommended, 1440p and a steady 60 a second, where it was 7.7 on 30 December 2026. That is the technical director's stand-in for X-14 until we have a Windows PC, and whatever misses it is made cheaper before more is built on it. Smoke and steam keep the setting for strong graphics cards.

- builder, picture, size L
- Starts after: [stand/interfaces](#standinterfaces), [stand/shapes](#standshapes), [judge/night-engine](#judgenight-engine), [ground/drawing-review](#grounddrawing-review), [stand/picture-tests](#standpicture-tests)
- Owns: `crates/helio-shot`, `crates/helio-render`, `crates/helio-render-plume`
- Must turn to passing: REN-03, REN-04, REN-15, REN-18, CON-09, PLT-03, ART-21 to 23, ART-27, ART-28

<a id="standconsole"></a>**Generate the stand Console** (`stand/console`)

The frame around every screen, with the clock and its Run Ahead, the name of the place, which leads to the other places, the seat, the alerts and the captions, which the Bench and the Why view then use. A Console laid out by rules from the Article, with the Line on every instrument, the Call at the Commit, controls that the player takes by hand and gives back, and cautions and warnings. For a newcomer, one line that says the next step, a bracket around the control it means, a control that turns the steps off and on, and the sentence of a glossary term when it first comes up and whenever the player asks.

- builder, interface, size L
- Starts after: [stand/interfaces](#standinterfaces), [stand/shapes](#standshapes), [ground/look-and-sound](#groundlook-and-sound), [ground/doc-procedures](#grounddoc-procedures), [stand/console-tests](#standconsole-tests)
- Owns: `crates/helio-ui-console`, `crates/helio-ui`
- Must turn to passing: CON-08, CON-19, IFC-01 to 03, IFC-05, IFC-07, IFC-08, IFC-13, IFC-18, IFC-21, PAC-19, TCH-07
- Delivers: The Line on every instrument, The Call, The Console
- Tries out: Help: guided steps

<a id="standbands"></a>**Predict every reading with bands** (`stand/bands`)

What the agency believes: starting widths, learning from a firing, which conditions a firing has shown, rehearsal runs, and the bands under the Line and the Call and on the figures of the Bench.

- builder, core, size L
- Starts after: [stand/wiring](#standwiring), [stand/design](#standdesign), [stand/inputs](#standinputs), [ground/doc-record](#grounddoc-record), [stand/design-tests](#standdesign-tests)
- Owns: `crates/helio-belief`, `crates/helio-design`
- Must turn to passing: BEN-12, BEN-13, BEN-15, BEN-25, REC-12, REC-21, REC-24, REC-25
- Builds models: PRE-M1 to M9
- Delivers: The Line on every instrument, The Call

<a id="standwhy"></a>**Explain a failure** (`stand/why`)

The event log, the walk back to the true cause, and the Last Good Moment, found by flying copies of the real firing.

- builder, core, size M
- Starts after: [stand/wiring](#standwiring), [ground/doc-record](#grounddoc-record), [stand/design-tests](#standdesign-tests)
- Owns: `crates/helio-belief-why`
- Must turn to passing: REC-03, REC-04, REC-07, REC-15 to 17, REC-29, REC-30
- Builds models: PRE-M10 to M12
- Delivers: The Why trace and the Last Good Moment

<a id="standbench"></a>**Build the Bench for one engine** (`stand/bench`)

Change the engine and tank, see what it does to the prediction at once, and see what a firing costs in stand time.

- builder, interface, size M
- Starts after: [stand/content](#standcontent), [stand/design](#standdesign), [ground/doc-bench](#grounddoc-bench), [ground/look-and-sound](#groundlook-and-sound), [stand/console-tests](#standconsole-tests), [stand/console](#standconsole)
- Owns: `crates/helio-ui-bench`
- Must turn to passing: BEN-23
- Delivers: The Bench

<a id="standwhy-view"></a>**Show the Record of the Stand** (`stand/why-view`)

Four pages of the Record: a test with its Call and its Why trace, Inquiries, units, and Heritage. The trace has the free component and moment, the chain to walk, what stands at a gap, the Last Good Moment, and the Inquiry it opens.

- builder, interface, size L
- Starts after: [stand/interfaces](#standinterfaces), [ground/doc-record](#grounddoc-record), [ground/look-and-sound](#groundlook-and-sound), [stand/console-tests](#standconsole-tests), [stand/console](#standconsole)
- Owns: `crates/helio-ui-record`
- Must turn to passing: REC-26, REC-27
- Delivers: The Why trace and the Last Good Moment

<a id="standgame"></a>**Put the Stand together** (`stand/game`)

The playable program: start, fire, read, change, fire again. Joins bands, the Why trace, saves and the design calculation to the running simulation, adds replay to the headless program, shows each guided step when the fact that starts it is there, and fixes what does not fit together. In a session with players, and only then, it writes what the player did on the screen to a file on that machine, each act with its time. Without it nobody could see afterwards when a player opened the Why trace or tried a Call. The whole picture, Consoles and interface included, takes at most 13 ms on the Mac mini at Recommended, 1440p and a steady 60 a second, the other half of the stand-in for X-14.

- builder, integration, size L
- Starts after: [stand/core-rules](#standcore-rules), [stand/wiring](#standwiring), [stand/bands](#standbands), [stand/why](#standwhy), [stand/saves](#standsaves), [stand/picture](#standpicture), [stand/sound](#standsound), [stand/console](#standconsole), [stand/design](#standdesign), [stand/bench](#standbench), [stand/why-view](#standwhy-view), [stand/game-tests](#standgame-tests), [stand/record-tests](#standrecord-tests)
- Owns: `crates/helio-web`, `crates/helio-session`, `crates/helio-game`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: ARC-04 to 07, REN-01, REN-10, REN-17, SAV-23, SAV-24, SAV-27, SAV-28, PRC-03, PRC-06, PLT-02, SAV-02, SAV-08, CON-25, BEN-08, BEN-10, BEN-11, BEN-14, BEN-16, BEN-18, BEN-19, BEN-22, BEN-26, BEN-28, BEN-29, REC-05, REC-06, REC-08 to 10, REC-13, REC-18 to 20, REC-22, REC-23, REC-28, PAC-05, PAC-07, PAC-10, PAC-12 to 14, PAC-16, PAC-18, PAC-21 to 23, TCH-03 to 06, TCH-09 to 11

<a id="standnightly"></a>**Build for Mac and Windows every night** (`stand/nightly`)

A Mac build that opens without a warning, and a Windows build. No Windows 10 machine has been found yet, so that half of PLT-01 stays open.

- technical director, integration, size S
- Starts after: [stand/game](#standgame), [ground/merge-job](#groundmerge-job), [ground/mac-signing](#groundmac-signing), [ask/licenses](#asklicenses)
- Owns: `.github`, `packaging`
- Must turn to passing: PLT-01, TST-17

<a id="standheadless"></a>**Complete the Stand without a screen** (`stand/headless`)

An agent fires, fails, explains and improves the engine through the Procedure interface, checked against published test figures. Then the build that people judge is frozen.

- test author, tests, size S
- Starts after: [stand/game](#standgame)
- Owns: `conformance/headless-stand`, `conformance/register/headless-stand`
- Must turn to passing: CON-17

## The Seat

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [seat/inputs](#seatinputs), [seat/earth-tests](#seatearth-tests), [seat/interfaces](#seatinterfaces), [seat/windows-benchmark](#seatwindows-benchmark) |
| 2 | [seat/tests](#seattests), [seat/physics-tests](#seatphysics-tests), [seat/earth-data](#seatearth-data) |
| 3 | [seat/paths](#seatpaths), [seat/motors](#seatmotors), [seat/vehicle](#seatvehicle), [seat/air](#seatair), [seat/entry](#seatentry), [seat/control](#seatcontrol), [seat/heat-and-power](#seatheat-and-power), [seat/person](#seatperson), [seat/contact](#seatcontact), [seat/failures](#seatfailures), [seat/runtime](#seatruntime), [seat/planet](#seatplanet), [seat/sky](#seatsky), [seat/definitions](#seatdefinitions) |
| 4 | [seat/shapes](#seatshapes), [seat/wiring](#seatwiring), [seat/pull-back](#seatpull-back), [seat/sound](#seatsound), [seat/graphics-lane](#seatgraphics-lane) |
| 5 | [seat/mercury](#seatmercury), [seat/saves](#seatsaves), [seat/copilot](#seatcopilot), [seat/cockpit](#seatcockpit), [seat/effects](#seateffects) |
| 6 | [seat/vehicle-cost](#seatvehicle-cost), [seat/bands](#seatbands), [seat/help](#seathelp) |
| 7 | [seat/simulator](#seatsimulator) |
| 8 | [seat/game](#seatgame) |
| 9 | [seat/headless](#seatheadless) |

<a id="seatinputs"></a>**Settle numbers for the Seat** (`seat/inputs`)

The tables that document 13, section 6, lists for the Seat, except the elevation of Earth (seat/earth-data) and the fault signatures (seat/failures). Surface properties of materials (THP-Q7) and monthly temperatures of the launch site. Also Mercury-Redstone figures, wind profiles, capsule drag ratios, parachute and heat-shield values, blast data, a period gyro platform and an abort motor, where the documents still mark them unconfirmed. Decides whether the sonic boom is simulated, and how the noise of a part becomes sound in the cabin. Start from the notes in /mnt/project-files/production/simulation-inputs.md.

- simulation team, data, size M, may start before [judge/stand](#judgestand), documents only
- Starts after: [stand/inputs](#standinputs)
- Owns: `docs/simulation`, `oracles/seat`

<a id="seatearth-tests"></a>**Write the Earth tests** (`seat/earth-tests`)

Acceptance tests for tiles, terrain, sky and sea, from public elevation data and photographs from orbit, written before the code (X-02). Also the reference sets for the sky from the ground to orbit and for Earth from orbit.

- test author, tests, size S, may start before [judge/stand](#judgestand) as experiment X-02
- Starts after: [stand/interfaces](#standinterfaces), [ground/look-and-sound](#groundlook-and-sound)
- Owns: `conformance/earth`, `conformance/register/earth`, `docs/direction/reference/earth`

<a id="seatinterfaces"></a>**Freeze the Seat interfaces** (`seat/interfaces`)

Packets, frames, scenes and views for one vehicle from pad to sea. Creates the empty crates, and example recordings of a whole flight with a gate, alerts and warnings, for the cockpit and the sound to be built against.

- technical director, core, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [stand/game](#standgame), [ask/seat-budget](#askseat-budget), [ground/doc-cockpit](#grounddoc-cockpit), [ground/doc-envelopes](#grounddoc-envelopes), [ground/doc-crew](#grounddoc-crew)
- Owns: `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`
- Must turn to passing: PAC-25, REC-31, PPL-01

<a id="seatwindows-benchmark"></a>**Measure the scene on Windows** (`seat/windows-benchmark`)

The night engine's own benchmark on the Windows PC, at Recommended settings and 1440p. Passes at 40 frames a second or better, with no drawing step over twice its row in docs/tech/03 (X-14). Starts from what the Stand's players measured on their own Windows PCs. It comes first in the Seat, because it was meant to come before the Stand, and Puyang decided against renting a PC then.

- builder, tests, size S
- Starts after: [ground/windows-kit](#groundwindows-kit), [judge/stand](#judgestand), [ask/windows](#askwindows)
- Owns: `bench/scene`
- If it misses its pass mark: Cut the cost of the slowest drawing step or replace it, before more is built on it (X-14).

<a id="seattests"></a>**Write the Seat tests** (`seat/tests`)

Acceptance tests for the core, the picture and the interface of a flight, written before the code. Also the reference sets for hardware and instruments, for the sound of a cabin and of the radio loop, and three named pieces of music to judge the score by.

- test author, tests, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [stand/tests](#standtests)
- Owns: `conformance/seat`, `conformance/register/seat`, `packs/base/scenarios/seat`, `docs/direction/reference/seat`

<a id="seatphysics-tests"></a>**Write the flight tests** (`seat/physics-tests`)

The Mercury-Redstone 3 scenario from published figures, and the validation cases of the Seat's models.

- test author, tests, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs)
- Owns: `conformance/seat-physics`, `conformance/register/seat-physics`

<a id="seatearth-data"></a>**Build Earth from real data** (`seat/earth-data`)

Pack a million height tiles to learn how big Earth is (X-09), then coarse global Earth, two detailed sites, stars and clouds, each with its license entry. Needs hundreds of gigabytes of temporary disk.

- builder, data, size L, may start before [judge/stand](#judgestand) as experiment X-02
- Starts after: [stand/content](#standcontent), [seat/earth-tests](#seatearth-tests)
- Owns: `crates/helio-terrain`, `packs/base/bodies/earth`, `packs/base/sky`
- Must turn to passing: REN-06, CON-18
- If it misses its pass mark: Coarser height steps, or coarser land away from Sites (X-09).

<a id="seatpaths"></a>**Move a vehicle under thrust** (`seat/paths`)

Earth's gravity field, the live integrator and thrust.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-orbit`
- Builds models: ORB-M2, ORB-M3, ORB-M10
- Makes bigger: ORB-M1

<a id="seatmotors"></a>**Add steering, abort motor and thrusters** (`seat/motors`)

Engine steering, solid abort motors and small thrusters.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [stand/engine](#standengine), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-propulsion`
- Builds models: PRP-M12, PRP-M14, PRP-M16

<a id="seatvehicle"></a>**Model loads, mass and breakup** (`seat/vehicle`)

Mass properties, loads along the vehicle, staging, breakup, the pressure cabin, and the noise and vibration that reach it.

- builder, physics, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [stand/structure](#standstructure), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-structure`
- Builds models: STR-M4, STR-M5, STR-M7, STR-M12, STR-M14, STR-M11
- Makes bigger: STR-M2, STR-M3, STR-M6

<a id="seatair"></a>**Fly any shape through air** (`seat/air`)

Wind, and the drag, lift and damping of any shape a player builds.

- builder, physics, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [stand/air](#standair), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-atmosphere`
- Builds models: AER-M5, AER-M7 to M11, AER-M20
- Makes bigger: AER-M1

<a id="seatentry"></a>**Come back through the air** (`seat/entry`)

Parachutes, entry heating, the heat shield and what burns up.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [stand/air](#standair), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-atmosphere-entry`
- Builds models: AER-M12, AER-M14, AER-M17, AER-M19

<a id="seatcontrol"></a>**Steer and stabilize the vehicle** (`seat/control`)

Rotation, thrusters, autopilot, stick laws, ascent guidance and navigation error.

- builder, physics, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-control`
- Builds models: GNC-M1, GNC-M3, GNC-M5, GNC-M7, GNC-M9, GNC-M14

<a id="seatheat-and-power"></a>**Heat and power the capsule** (`seat/heat-and-power`)

The thermal network, the power bus and a single-use battery.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-thermal`
- Builds models: THP-M1, THP-M11, THP-M13

<a id="seatperson"></a>**Keep one person alive** (`seat/person`)

Breathing, cabin air, leaks, hypoxia, acceleration and landing injury, and the one named Crew member through whom the player flies.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-life`, `crates/helio-world-crew`
- Must turn to passing: PPL-02
- Builds models: CRW-M1, CRW-M2, CRW-M4, CRW-M5, CRW-M12, CRW-M20

<a id="seatcontact"></a>**Touch ground and sea** (`seat/contact`)

Our own contact model and splashdown, tested from 5 to 500 tons on rough ground (X-07).

- builder, physics, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-surface`
- Builds models: SRF-M1 to M3, SRF-M9
- If it misses its pass mark: Fix the model once. After a second failure use a ready-made library (X-07).

<a id="seatfailures"></a>**Add design flaws and explosions** (`seat/failures`)

Flaws a new design carries, and what a blast does to a capsule leaving it.

- builder, physics, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [seat/inputs](#seatinputs), [stand/failures](#standfailures), [seat/physics-tests](#seatphysics-tests)
- Owns: `crates/sim-failure`
- Makes bigger: FLR-M1, FLR-M2, FLR-M4, FLR-M5, FLR-M8, FLR-M9, FLR-M12, FLR-M13

<a id="seatruntime"></a>**Fly one vehicle pad to sea** (`seat/runtime`)

Ground and local frames, scenes, staging, breakup and Earth's terrain under the vehicle.

- builder, core, size L, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [stand/runtime](#standruntime), [seat/tests](#seattests)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio-frames`

<a id="seatplanet"></a>**Draw Earth from space to ground** (`seat/planet`)

Terrain tiles and streaming around one launch site, from 400 km down to a parked vehicle (X-02, terrain half).

- builder, picture, size L, may start before [judge/stand](#judgestand) as experiment X-02
- Starts after: [seat/earth-data](#seatearth-data), [stand/picture](#standpicture), [seat/earth-tests](#seatearth-tests)
- Owns: `crates/helio-tiles`, `crates/helio-render-planet`
- Must turn to passing: REN-05, REN-07, REN-08, REN-20, REN-23

<a id="seatsky"></a>**Draw air, clouds and sea** (`seat/sky`)

Atmosphere, shell clouds, ocean, Sun and stars (X-02, sky half), and the cloud crossing test (X-13).

- builder, picture, size L, may start before [judge/stand](#judgestand) as experiment X-02
- Starts after: [stand/picture](#standpicture), [seat/earth-data](#seatearth-data), [seat/earth-tests](#seatearth-tests)
- Owns: `crates/helio-render-sky`
- Must turn to passing: REN-13, REN-14, ART-24, ART-36

<a id="seatdefinitions"></a>**Define the capsule and its parts** (`seat/definitions`)

Hull sections with fins, capsule and heat shield, separation, thrusters, recovery, guidance and instruments, each in one supplied configuration: definitions, masses and the plain shapes the physics needs. No finish. Also a larger test stand, because the engine of the first crew is fired on one before it flies. The separation half of CON-06 already holds here. The docking prototype completes it.

- builder, content, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/interfaces](#seatinterfaces), [stand/content](#standcontent), [stand/shapes](#standshapes), [stand/bands](#standbands), [ground/doc-families](#grounddoc-families), [seat/tests](#seattests), [ground/doc-sites](#grounddoc-sites)
- Owns: `crates/helio-shape`, `crates/helio-content`, `crates/helio-design`, `packs/base/families/capsule`, `packs/base/families/separation`, `packs/base/families/thrusters`, `packs/base/families/recovery`, `packs/base/families/guidance`, `packs/base/families/instruments`, `packs/base/families/structure`, `packs/base/reference/first-hop`, `packs/base/sites/pad`, `packs/base/sites/large-stand`
- Must turn to passing: CON-05, CON-26, CON-27, BEN-30, BEN-31
- Delivers: Site: pad

<a id="seatshapes"></a>**Finish the capsule and its parts** (`seat/shapes`)

The visible detail of the capsule, its parts, the pad and the larger stand, down to the level a hand touches.

- builder, content, size M
- Starts after: [judge/stand](#judgestand), [seat/definitions](#seatdefinitions), [stand/shapes](#standshapes), [ground/look-and-sound](#groundlook-and-sound), [seat/tests](#seattests)
- Owns: `crates/helio-shape`, `assets/clutter`
- Must turn to passing: CON-14

<a id="seatwiring"></a>**Connect the Seat's physics** (`seat/wiring`)

Every flight model called in the right order for one vehicle from pad to sea, headless.

- builder, core, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/runtime](#seatruntime), [seat/paths](#seatpaths), [seat/motors](#seatmotors), [seat/vehicle](#seatvehicle), [seat/air](#seatair), [seat/entry](#seatentry), [seat/control](#seatcontrol), [seat/heat-and-power](#seatheat-and-power), [seat/person](#seatperson), [seat/contact](#seatcontact), [seat/failures](#seatfailures), [seat/definitions](#seatdefinitions), [seat/tests](#seattests), [seat/physics-tests](#seatphysics-tests), [seat/earth-data](#seatearth-data)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio`
- Must turn to passing: RUN-07, RUN-08, RUN-20

<a id="seatpull-back"></a>**Build the Pull-Back** (`seat/pull-back`)

From a switch to the curve of the Earth, with trajectories drawn on it.

- builder, picture, size M
- Starts after: [judge/stand](#judgestand), [judge/earth](#judgeearth), [seat/tests](#seattests), [seat/interfaces](#seatinterfaces)
- Owns: `crates/helio-render-paths`, `crates/helio-ui-map`
- Must turn to passing: REN-11, REN-16, ART-26, IFC-06
- Delivers: The Pull-Back

<a id="seatsound"></a>**Make the cabin heard** (`seat/sound`)

Cabin layers, sound inside and outside the air, and radio calls as captions, with the lines for somebody who is hurt, does not answer or has died. Also one short trial piece of music for the Pull-Back, written as notes and played by the game, which Puyang hears before choosing the music.

- builder, picture, size M
- Starts after: [judge/stand](#judgestand), [stand/sound](#standsound), [seat/tests](#seattests), [seat/vehicle](#seatvehicle)
- Owns: `crates/helio-audio`, `packs/base/text/radio`, `assets/music`
- Must turn to passing: AUD-12, AUD-14, AUD-15, AUD-23, AUD-24, AUD-29, AUD-25, AUD-26

<a id="seatgraphics-lane"></a>**Test on real graphics cards** (`seat/graphics-lane`)

A nightly run on a rented graphics machine and regular runs on the Windows PC. Prices an organization against a rented machine first. A rented machine fetches merged code by itself and is never registered with GitHub, because strangers can send code there.

- technical director, integration, size S
- Starts after: [judge/stand](#judgestand), [ask/windows](#askwindows), [seat/windows-benchmark](#seatwindows-benchmark), [judge/earth](#judgeearth)
- Owns: `.github`, `bench/machines`
- Must turn to passing: REN-09, REN-22

<a id="seatmercury"></a>**Reproduce Mercury-Redstone 3** (`seat/mercury`)

The real 1961 flight, headless, on the game's own Articles set to published values, driven by a file of commands.

- test author, tests, size M, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/wiring](#seatwiring), [seat/physics-tests](#seatphysics-tests)
- Owns: `conformance/headless-mercury`, `conformance/register/headless-mercury`, `packs/base/reference/mercury`
- Must turn to passing: RUN-05

<a id="seatsaves"></a>**Save a flight at any moment** (`seat/saves`)

Saves during contact and staging, bug reports, and one campaign carried from an old build to a new one (X-10).

- builder, core, size M
- Starts after: [judge/stand](#judgestand), [seat/wiring](#seatwiring), [stand/saves](#standsaves), [seat/tests](#seattests)
- Owns: `crates/helio-save`
- Must turn to passing: SAV-10, SAV-13, SAV-14, SAV-19 to 21, RUN-18

<a id="seatcopilot"></a>**Teach the Copilot to fly** (`seat/copilot`)

Procedure statements for flight, the Copilot by axis and by phase, and taking an axis back.

- builder, core, size L
- Starts after: [judge/stand](#judgestand), [stand/procedures](#standprocedures), [seat/wiring](#seatwiring), [ground/doc-procedures](#grounddoc-procedures), [seat/tests](#seattests)
- Owns: `crates/helio-procedure`, `packs/base/procedures/suborbital`
- Must turn to passing: PRC-05, PRC-18, PAC-26, PAC-27, PAC-35, PAC-36
- Makes bigger: GNC-M18
- Delivers: The Copilot, Procedure: suborbital flight

<a id="seatcockpit"></a>**Generate the cockpit and controls** (`seat/cockpit`)

A cockpit of a few dozen working controls from the Article, with stick, throttle, keyboard and gamepad. Also the way to the Console when the person in the seat can no longer act, and the panel after a death.

- builder, interface, size L
- Starts after: [judge/stand](#judgestand), [stand/console](#standconsole), [seat/shapes](#seatshapes), [seat/tests](#seattests)
- Owns: `crates/helio-ui-console`, `crates/helio-ui-cockpit`, `crates/helio-ui-input`, `crates/helio-ui-record`
- Must turn to passing: ART-32, IFC-09, IFC-14, IFC-16, IFC-17, PAC-32, PAC-33, PAC-38
- Delivers: The Seat

<a id="seateffects"></a>**Draw splash, chute and separation** (`seat/effects`)

Parachute, splash, abort motors, separation, char, and the wear that a part's record gives it.

- builder, picture, size M
- Starts after: [judge/stand](#judgestand), [judge/earth](#judgeearth), [stand/picture](#standpicture), [seat/shapes](#seatshapes), [seat/tests](#seattests)
- Owns: `crates/helio-render-effects`
- Must turn to passing: ART-30

<a id="seatvehicle-cost"></a>**Measure what one vehicle costs** (`seat/vehicle-cost`)

One full vehicle step: 250 microseconds is the goal, 2.25 milliseconds the limit (X-06). Sets the time warp we can promise.

- builder, tests, size S, may start before [judge/stand](#judgestand) if Puyang allows working ahead
- Starts after: [seat/mercury](#seatmercury)
- Owns: `bench/vehicle`
- If it misses its pass mark: Coarser steps for slow models, and fewer flights computed at once (X-06).

<a id="seatbands"></a>**Predict a whole flight** (`seat/bands`)

Bands for ascent, entry and splashdown, and the scoring that names a fault.

- builder, core, size M
- Starts after: [judge/stand](#judgestand), [stand/bands](#standbands), [seat/mercury](#seatmercury), [seat/tests](#seattests)
- Owns: `crates/helio-belief`, `crates/helio-belief-why`
- Builds models: PRE-M13
- Makes bigger: PRE-M1 to M5, PRE-M7, PRE-M8, PRE-M11, PRE-M12

<a id="seathelp"></a>**Help a first-time pilot** (`seat/help`)

More guided steps, which go on from the file and the line of the Stand, radio hints, and every reading as a sentence, a gauge or full data, as far as an assisted newcomer needs them for this flight.

- builder, interface, size M
- Starts after: [judge/stand](#judgestand), [ground/doc-walls](#grounddoc-walls), [seat/copilot](#seatcopilot), [seat/tests](#seattests)
- Owns: `crates/helio-ui-help`, `packs/base/text/help`
- Must turn to passing: IFC-20, TCH-12, TCH-13, TCH-15 to 17
- Delivers: Help: guided steps, Help: plain, working or raw wording, Help: flight-controller hints

<a id="seatsimulator"></a>**Build the Simulator** (`seat/simulator`)

Rehearsal from belief alone, by code that cannot reach the truth, replay from the Last Good Moment, and the slow clock, in the Simulator and in real flights.

- builder, core, size M
- Starts after: [judge/stand](#judgestand), [seat/runtime](#seatruntime), [seat/bands](#seatbands), [seat/tests](#seattests)
- Owns: `crates/helio-driver`, `crates/helio-ui`
- Must turn to passing: RUN-13, IFC-15
- Delivers: The Simulator, Help: a slow clock

<a id="seatgame"></a>**Put the Seat together** (`seat/game`)

The larger engine on its stand, then cold panel to splashdown with no loading screen, and the same flight in the Simulator. Fixes what does not fit together.

- builder, integration, size L
- Starts after: [seat/simulator](#seatsimulator), [seat/saves](#seatsaves), [seat/copilot](#seatcopilot), [seat/cockpit](#seatcockpit), [seat/effects](#seateffects), [seat/pull-back](#seatpull-back), [seat/sound](#seatsound), [seat/help](#seathelp), [seat/graphics-lane](#seatgraphics-lane), [seat/mercury](#seatmercury), [seat/vehicle-cost](#seatvehicle-cost), [seat/earth-data](#seatearth-data), [seat/tests](#seattests)
- Owns: `crates/helio-game`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: RUN-19, SAV-25, PRC-16, REN-21, TST-03, TST-11, TST-19, PLT-04, PLT-06, PLT-08, PLT-11, PAC-28 to 31, PAC-34, PAC-37, PAC-39, BEN-32, TCH-14, TCH-18, PPL-03 to 06

<a id="seatheadless"></a>**Fly the Seat without a screen** (`seat/headless`)

An agent flies the flight, then changes the Article and shows that Console, cockpit, Simulator and flight all follow. Then the build that people judge is frozen.

- test author, tests, size S
- Starts after: [seat/game](#seatgame)
- Owns: `conformance/headless-seat`, `conformance/register/headless-seat`

## The Handover

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [handover/sentence-test](#handoversentence-test), [handover/interfaces](#handoverinterfaces) |
| 2 | [handover/tests](#handovertests) |
| 3 | [handover/jobs](#handoverjobs), [handover/certify](#handovercertify), [handover/draft](#handoverdraft), [handover/entries](#handoverentries), [handover/margins](#handovermargins) |
| 4 | [handover/schedule](#handoverschedule) |
| 5 | [handover/game](#handovergame) |
| 6 | [handover/headless](#handoverheadless) |

<a id="handoversentence-test"></a>**Test sentences with non-coders** (`handover/sentence-test`)

A throwaway mock-up of editing a Procedure as sentences, with three real Procedures (X-12). Four of five people must manage it.

- builder, interface, size S, may start before [judge/seat](#judgeseat) as experiment X-12
- Starts after: [ground/doc-certification](#grounddoc-certification), [stand/procedures](#standprocedures), [ask/non-coders](#asknon-coders)
- Owns: `prototypes/sentences`
- If it misses its pass mark: Redesign the sentence view before the Handover (X-12).

<a id="handoverinterfaces"></a>**Freeze the Handover interfaces** (`handover/interfaces`)

Flight job records, the entries of the schedule with their commands, Envelopes and alerts. Creates the empty crates.

- technical director, core, size S
- Starts after: [judge/seat](#judgeseat), [ground/doc-envelopes](#grounddoc-envelopes), [ground/doc-certification](#grounddoc-certification), [ground/doc-sites](#grounddoc-sites)
- Owns: `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`
- Must turn to passing: REC-32, PAC-40, SIT-01

<a id="handovertests"></a>**Write the Handover tests** (`handover/tests`)

Watched against unattended, taking over at random moments, and certification.

- test author, tests, size M
- Starts after: [handover/interfaces](#handoverinterfaces)
- Owns: `conformance/handover`, `conformance/register/handover`, `packs/base/scenarios/handover`

<a id="handoverjobs"></a>**Fly a flight unattended** (`handover/jobs`)

Flight jobs, playback, alerts by exception, and taking over at any moment.

- builder, core, size L
- Starts after: [handover/interfaces](#handoverinterfaces), [handover/tests](#handovertests)
- Owns: `crates/helio-driver`, `crates/helio-sched`, `crates/helio-world`, `crates/helio`
- Must turn to passing: RUN-11, RUN-12, RUN-14, RUN-21, SAV-26
- Delivers: Certification and the hand-over, Run Ahead, through decades to the crossing

<a id="handovercertify"></a>**Certify a Procedure** (`handover/certify`)

Envelopes, the conditions they record, worst-case margins, and what clears a certification.

- builder, core, size L
- Starts after: [handover/interfaces](#handoverinterfaces), [ground/doc-envelopes](#grounddoc-envelopes), [handover/tests](#handovertests)
- Owns: `crates/helio-belief`, `crates/helio-procedure`
- Must turn to passing: PRC-07, REC-33, PAC-41
- Makes bigger: PRE-M3, PRE-M6, PRE-M9, PRE-M10, GNC-M18
- Delivers: Certification and the hand-over

<a id="handoverdraft"></a>**Turn a flight into sentences** (`handover/draft`)

Capture the hand-flown flight as a draft, and edit it as sentences or as code.

- builder, interface, size L
- Starts after: [handover/interfaces](#handoverinterfaces), [handover/sentence-test](#handoversentence-test), [handover/tests](#handovertests)
- Owns: `crates/helio-procedure-draft`, `crates/helio-ui-procedure`
- Must turn to passing: PRC-08
- Delivers: Procedures as sentences and as code

<a id="handoverentries"></a>**Keep the schedule** (`handover/entries`)

The entries of the schedule, the line at each Site, what holds an entry, and the forecast that every date on the Manifest comes from. Also the hours of the pad and of the assembly building.

- builder, core, size M
- Starts after: [handover/interfaces](#handoverinterfaces), [ground/doc-sites](#grounddoc-sites), [handover/tests](#handovertests)
- Owns: `crates/helio-world-agency`, `packs/base/sites/pad`, `packs/base/sites/stand`
- Must turn to passing: SIT-02 to 05, SIT-07, SIT-09, SIT-10
- Delivers: The Manifest

<a id="handovermargins"></a>**Show the worst case** (`handover/margins`)

A small Margin Sheet that a delegated flight must clear. Also the page of an Envelope in the Record, with the region that its flights have shown.

- builder, interface, size M
- Starts after: [handover/interfaces](#handoverinterfaces), [ground/doc-families](#grounddoc-families), [ground/doc-envelopes](#grounddoc-envelopes), [handover/tests](#handovertests)
- Owns: `crates/helio-ui-bench`, `crates/helio-design`, `crates/helio-ui-record`
- Must turn to passing: BEN-33
- Delivers: The Margin Sheet

<a id="handoverschedule"></a>**Build the two-line schedule** (`handover/schedule`)

The first Manifest: its chart, its lines and its list, along which the Run Ahead of the Stand carries the clock.

- builder, interface, size M
- Starts after: [handover/entries](#handoverentries), [handover/tests](#handovertests)
- Owns: `crates/helio-ui-manifest`
- Must turn to passing: SIT-11
- Delivers: The Manifest, Run Ahead, through decades to the crossing

<a id="handovergame"></a>**Put the Handover together** (`handover/game`)

Fly, capture, edit, supervise, certify, then let it leave without you. Fixes what does not fit together.

- builder, integration, size L
- Starts after: [handover/jobs](#handoverjobs), [handover/certify](#handovercertify), [handover/draft](#handoverdraft), [handover/schedule](#handoverschedule), [handover/margins](#handovermargins), [handover/tests](#handovertests)
- Owns: `crates/helio-game`, `crates/helio-save`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: IFC-12, REC-34, REC-35, REC-37, PAC-42 to 44, PAC-46, PAC-47, SIT-06, SIT-08, SIT-12, SIT-13

<a id="handoverheadless"></a>**Hand over without a screen** (`handover/headless`)

One flight flown from the same state unattended, unattended and opened, and supervised. Then the build that people judge is frozen.

- test author, tests, size S
- Starts after: [handover/game](#handovergame)
- Owns: `conformance/headless-handover`, `conformance/register/headless-handover`

## Orbit and return

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [orbit/inputs](#orbitinputs), [orbit/interfaces](#orbitinterfaces), [orbit/earth](#orbitearth), [orbit/try-agency](#orbittry-agency) |
| 2 | [orbit/tests](#orbittests), [orbit/physics-tests](#orbitphysics-tests) |
| 3 | [orbit/paths](#orbitpaths), [orbit/engines](#orbitengines), [orbit/bending](#orbitbending), [orbit/entry](#orbitentry), [orbit/guidance](#orbitguidance), [orbit/heat-and-power](#orbitheat-and-power), [orbit/life](#orbitlife), [orbit/small-physics](#orbitsmall-physics), [orbit/runtime](#orbitruntime), [orbit/families](#orbitfamilies), [orbit/workforce](#orbitworkforce) |
| 4 | [orbit/far-space](#orbitfar-space), [orbit/launcher](#orbitlauncher) |
| 5 | [orbit/wiring](#orbitwiring) |
| 6 | [orbit/belief](#orbitbelief), [orbit/procedures](#orbitprocedures), [orbit/picture](#orbitpicture), [orbit/saves](#orbitsaves), [orbit/music](#orbitmusic), [orbit/try-worlds](#orbittry-worlds) |
| 7 | [orbit/planner](#orbitplanner), [orbit/long-shot-proof](#orbitlong-shot-proof) |
| 8 | [orbit/first-hours](#orbitfirst-hours) |
| 9 | [orbit/game](#orbitgame) |
| 10 | [orbit/speed](#orbitspeed) |
| 11 | [orbit/headless](#orbitheadless) |

<a id="orbitinputs"></a>**Settle numbers for orbit** (`orbit/inputs`)

The tables that document 13, section 6, lists for orbit and return. The record of solar and magnetic activity stays out of the repository until a lawyer has read its terms. Also upper-air density, cooling and radiator values, the light of the hot gas at entry, 1950s tracking accuracy and turbine gas data. For the Long Shot proof also generator data, radio thresholds and data rates, antenna dates and the lowest transmitter power. Start from the notes in /mnt/project-files/production/simulation-inputs.md.

- simulation team, data, size M, may start before [judge/handover](#judgehandover), documents only
- Starts after: [seat/inputs](#seatinputs)
- Owns: `docs/simulation`, `oracles/orbit`

<a id="orbitinterfaces"></a>**Freeze the orbit interfaces** (`orbit/interfaces`)

Interfaces for orbital flight, coasting fleets, the planner, workforce, Commitments and Studies. Creates the empty crates.

- technical director, core, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [handover/game](#handovergame), [ask/orbit-budget](#askorbit-budget), [ground/doc-sites](#grounddoc-sites)
- Owns: `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`
- Must turn to passing: SIT-14

<a id="orbitearth"></a>**Ship all of Earth** (`orbit/earth`)

Earth at 60 m everywhere, inside the size limit X-09 set. Also finds one measured map of night lights that we may use, and ships it with its credit. Its code says of a point and of an area whether it is sea, and makes the second file of a launch site (docs/design/sites/08, section 8.9).

- builder, data, size M
- Starts after: [judge/handover](#judgehandover), [seat/earth-data](#seatearth-data), [ground/doc-sites](#grounddoc-sites)
- Owns: `packs/base/bodies/earth`, `crates/helio-terrain`

<a id="orbittry-agency"></a>**Try release 1's agency roughly** (`orbit/try-agency`)

The same for the agency, its people and its Record.

- builder, integration, size L
- Starts after: [judge/handover](#judgehandover), [ground/campaign](#groundcampaign), [ground/doc-envelopes](#grounddoc-envelopes), [ground/doc-crew](#grounddoc-crew), [ground/doc-sites](#grounddoc-sites), [ground/doc-walls](#grounddoc-walls), [ground/doc-certification](#grounddoc-certification)
- Owns: `prototypes/agency`
- Tries out: Commitments, Crew, Grounding by Inquiry, Record: Heritage, Record: Atlas, Record: Chronicle with its Almanac page, Record: Inquiries, The validation page, Waivers, Shareable files, The four Rules, Checkrides, The accessibility floor, Six Scenarios, Disclosure of AI authorship, A headless campaign, static fire to crossing

<a id="orbittests"></a>**Write the orbit tests** (`orbit/tests`)

Acceptance tests for the planner, Procedures, saves and the first hours, written before the code. Also the reference sets for reentry and landing.

- test author, tests, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [handover/tests](#handovertests)
- Owns: `conformance/orbit`, `conformance/register/orbit`, `packs/base/scenarios/orbit`, `docs/direction/reference/orbit`

<a id="orbitphysics-tests"></a>**Write the orbital flight tests** (`orbit/physics-tests`)

The Saturn V and Falcon 9 ascents as reference flights, and the validation cases of the orbital models.

- test author, tests, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs)
- Owns: `conformance/orbit-physics`, `conformance/register/orbit-physics`

<a id="orbitpaths"></a>**Plan and predict orbits** (`orbit/paths`)

Eclipses, averaged orbits, planning tools and predicted paths.

- builder, physics, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [seat/paths](#seatpaths), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-orbit`
- Builds models: ORB-M7, ORB-M9, ORB-M11, ORB-M12
- Makes bigger: ORB-M2, ORB-M4, ORB-M5, ORB-M8, ORB-M10

<a id="orbitengines"></a>**Cluster and restart engines** (`orbit/engines`)

Clusters, restarts, and tanks that slosh and boil.

- builder, physics, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs), [seat/motors](#seatmotors), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-propulsion`
- Builds models: PRP-M13
- Makes bigger: PRP-M1, PRP-M4 to M8, PRP-M12, PRP-M16 to M18

<a id="orbitbending"></a>**Bend and slosh the launcher** (`orbit/bending`)

Bending, slosh, launch noise and vibration.

- builder, physics, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [seat/vehicle](#seatvehicle), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-structure`
- Builds models: STR-M8, STR-M9
- Makes bigger: STR-M1 to M5, STR-M7, STR-M12, STR-M11

<a id="orbitentry"></a>**Return from orbital speed** (`orbit/entry`)

The upper air, long entries, side heating, burn-through and the radio blackout.

- builder, physics, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs), [seat/air](#seatair), [seat/entry](#seatentry), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-atmosphere`, `crates/sim-atmosphere-entry`
- Builds models: AER-M2, AER-M13, AER-M15, AER-M16, AER-M18, AER-M21
- Makes bigger: AER-M7, AER-M9, AER-M11, AER-M17, AER-M19

<a id="orbitguidance"></a>**Point, track and talk** (`orbit/guidance`)

Attitude modes, disturbance, entry guidance, tracking, link budget and light time.

- builder, physics, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs), [seat/control](#seatcontrol), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-control`
- Builds models: GNC-M4, GNC-M6, GNC-M8, GNC-M12, GNC-M15 to M17
- Makes bigger: GNC-M3, GNC-M5, GNC-M7, GNC-M9, GNC-M14

<a id="orbitheat-and-power"></a>**Balance heat and power in orbit** (`orbit/heat-and-power`)

Sunlight, insulation, loops, radiators, cold tanks, solar arrays, batteries and radioisotope generators.

- builder, physics, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs), [seat/heat-and-power](#seatheat-and-power), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-thermal`
- Builds models: THP-M2 to M7, THP-M9, THP-M12, THP-M15
- Makes bigger: THP-M1, THP-M11, THP-M13

<a id="orbitlife"></a>**Support a crew for days** (`orbit/life`)

Life-support machines, water and food, suits, fatigue, carbon dioxide and weightlessness.

- builder, physics, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/inputs](#orbitinputs), [seat/person](#seatperson), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-life`
- Builds models: CRW-M3, CRW-M7, CRW-M8, CRW-M10, CRW-M13 to M15, CRW-M19
- Makes bigger: CRW-M1, CRW-M2

<a id="orbitsmall-physics"></a>**Add solar cycle and redundancy** (`orbit/small-physics`)

The solar cycle, independent redundancy, and settling on the ground.

- builder, physics, size S, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [seat/failures](#seatfailures), [seat/contact](#seatcontact), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-spaceweather`, `crates/sim-failure`, `crates/sim-surface`
- Builds models: SWX-M1, FLR-M7, SRF-M5
- Makes bigger: FLR-M1, FLR-M2, FLR-M8, FLR-M12, FLR-M13, SRF-M1

<a id="orbitruntime"></a>**Coast a fleet at high warp** (`orbit/runtime`)

Changes of regime, a coasting fleet, and the campaign clock.

- builder, core, size L, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/interfaces](#orbitinterfaces), [orbit/tests](#orbittests)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`
- Delivers: Run Ahead, through decades to the crossing

<a id="orbitfamilies"></a>**Open the first part families** (`orbit/families`)

Hull sections with fins, guidance, recovery and instruments that the player shapes at the Bench, not only the engine and tank. All are open on day one of a campaign. Also the sounding rocket that a campaign begins with, as a vehicle file.

- builder, content, size L
- Starts after: [judge/handover](#judgehandover), [seat/shapes](#seatshapes), [handover/margins](#handovermargins), [ground/doc-families](#grounddoc-families), [orbit/tests](#orbittests)
- Owns: `crates/helio-shape`, `crates/helio-content`, `crates/helio-design`, `crates/helio-ui-bench`, `packs/base/families/recovery`, `packs/base/families/guidance`, `packs/base/families/instruments`, `packs/base/families/structure`, `packs/base/reference/sounding-rocket`
- Must turn to passing: BEN-34, BEN-35, BEN-37, BEN-38, BEN-48
- Delivers: Family: guidance and avionics, Family: recovery, Family: instruments

<a id="orbitworkforce"></a>**Give the agency a workforce** (`orbit/workforce`)

The workforce, how it grows and shrinks, Pace, the first promises and the first Study, enough for the opening hours.

- builder, core, size M
- Starts after: [judge/handover](#judgehandover), [ground/doc-sites](#grounddoc-sites), [ground/campaign](#groundcampaign), [orbit/tests](#orbittests), [orbit/interfaces](#orbitinterfaces)
- Owns: `crates/helio-world-agency`, `packs/base/campaign`
- Must turn to passing: REC-45, SIT-16 to 18
- Delivers: Studies

<a id="orbitfar-space"></a>**Model the far edge and Jupiter's belts** (`orbit/far-space`)

The solar wind, the heliopause the Long Shot crosses, Jupiter's radiation, and the dose behind shielding.

- builder, physics, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/small-physics](#orbitsmall-physics), [orbit/inputs](#orbitinputs), [orbit/physics-tests](#orbitphysics-tests)
- Owns: `crates/sim-spaceweather`, `crates/sim-spaceweather-dose`
- Builds models: SWX-M4, SWX-M10, SWX-M11, SWX-M14

<a id="orbitlauncher"></a>**Add a two-stage launcher** (`orbit/launcher`)

Stages, fairing, power and communications families, and a one-person orbital capsule, with shapes.

- builder, content, size L
- Starts after: [orbit/families](#orbitfamilies), [orbit/tests](#orbittests)
- Owns: `crates/helio-shape`, `crates/helio-content`, `crates/helio-design`, `packs/base/families/capsule`, `packs/base/families/separation`, `packs/base/families/fairing`, `packs/base/families/power`, `packs/base/families/communications`, `packs/base/families/structure`, `packs/base/reference/orbital`
- Must turn to passing: BEN-40

<a id="orbitwiring"></a>**Connect the orbital physics** (`orbit/wiring`)

Every orbital model called in the right order, for one crewed craft and a coasting fleet, headless.

- builder, core, size M, may start before [judge/handover](#judgehandover) if Puyang allows working ahead
- Starts after: [orbit/runtime](#orbitruntime), [orbit/paths](#orbitpaths), [orbit/engines](#orbitengines), [orbit/bending](#orbitbending), [orbit/entry](#orbitentry), [orbit/guidance](#orbitguidance), [orbit/heat-and-power](#orbitheat-and-power), [orbit/life](#orbitlife), [orbit/small-physics](#orbitsmall-physics), [orbit/tests](#orbittests), [orbit/physics-tests](#orbitphysics-tests), [orbit/far-space](#orbitfar-space)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: RUN-10

<a id="orbitbelief"></a>**Know where a craft is** (`orbit/belief`)

Bands on a coasting craft and on the upper air, narrowed by tracking.

- builder, core, size M
- Starts after: [judge/handover](#judgehandover), [orbit/wiring](#orbitwiring), [orbit/tests](#orbittests)
- Owns: `crates/helio-belief`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: REC-39
- Builds models: PRE-M14, WLD-M1, WLD-M2, WLD-M4
- Makes bigger: PRE-M4, PRE-M7 to M13

<a id="orbitprocedures"></a>**Fly plans and standing orders** (`orbit/procedures`)

Burns and aims, waits that last years, ground runs, standing orders and the Watch Bill.

- builder, core, size L
- Starts after: [judge/handover](#judgehandover), [handover/certify](#handovercertify), [orbit/wiring](#orbitwiring), [orbit/tests](#orbittests)
- Owns: `crates/helio-procedure`, `packs/base/procedures/orbit`, `packs/base/procedures/long-shot`
- Must turn to passing: PRC-09 to 13, PRC-17, PAC-50
- Makes bigger: GNC-M18
- Delivers: Procedure: ascent to orbit, Procedure: deorbit, entry and splashdown

<a id="orbitpicture"></a>**Draw reentry and far worlds** (`orbit/picture`)

Entry plasma, the Moon and planets from afar, eclipses, the lights on Earth's night side and the Pull-Back to 150 AU. Finds the sources for the colors of the Moon, Jupiter and the distant bodies.

- builder, picture, size M
- Starts after: [judge/handover](#judgehandover), [seat/pull-back](#seatpull-back), [orbit/paths](#orbitpaths), [orbit/tests](#orbittests), [orbit/wiring](#orbitwiring), [orbit/earth](#orbitearth)
- Owns: `crates/helio-render`, `crates/helio-render-sky`, `crates/helio-render-effects`, `crates/helio-render-paths`, `crates/helio-render-planet`, `packs/base/bodies/moon`, `packs/base/bodies/jupiter`, `packs/base/bodies/far`
- Must turn to passing: REN-12, ART-29, ART-37

<a id="orbitsaves"></a>**Bookmark and back up campaigns** (`orbit/saves`)

Saves under warp, backups and bookmarks.

- builder, core, size M
- Starts after: [judge/handover](#judgehandover), [seat/saves](#seatsaves), [orbit/wiring](#orbitwiring), [orbit/tests](#orbittests)
- Owns: `crates/helio-save`
- Must turn to passing: SAV-07

<a id="orbitmusic"></a>**Add music and a distant radio** (`orbit/music`)

A radio loop that is late by the time light takes and falls silent when the signal is lost, in sound and in captions. Music for the quiet stretches, made the way Puyang chose, that never covers a sound the player needs.

- builder, picture, size M
- Starts after: [judge/handover](#judgehandover), [ask/music](#askmusic), [ground/look-and-sound](#groundlook-and-sound), [orbit/tests](#orbittests), [orbit/wiring](#orbitwiring)
- Owns: `assets/music`, `crates/helio-audio`, `crates/helio-ui`
- Must turn to passing: AUD-21, AUD-22, AUD-16, AUD-17

<a id="orbittry-worlds"></a>**Try release 1's worlds roughly** (`orbit/try-worlds`)

A rough working version, without finish, of every part of release 1 outside the agency that has none yet. It shows the real size of release 1 while there is still time to cut (risk 15).

- builder, integration, size L
- Starts after: [judge/handover](#judgehandover), [orbit/wiring](#orbitwiring), [ground/campaign](#groundcampaign), [ground/doc-families](#grounddoc-families)
- Owns: `prototypes/worlds`
- Tries out: Launch weather, Space weather, Radioisotope generators, opened by a Study, Family: solid motor, Family: probe bus, Family: power, Family: communications, Family: capsule and heat shield, Family: reaction control, Family: separation and fairing, Procedure: uncrewed lunar flyby, A 64 to 70 m antenna that can hear the crossing, Site: assembly building, Site: range and tracking stations, Site: recovery ship, Several launch sites, Reference vehicles, A satellite launcher with a satellite, Navigation and relay satellites, Close detail for Earth, the Moon and Jupiter, others from afar, Free Flight, Spoken radio voices

<a id="orbitplanner"></a>**Build the trajectory planner** (`orbit/planner`)

Plan a burn by dragging it, with its band, from the Pull-Back.

- builder, interface, size L
- Starts after: [judge/handover](#judgehandover), [orbit/belief](#orbitbelief), [ground/doc-certification](#grounddoc-certification), [orbit/tests](#orbittests)
- Owns: `crates/helio-ui-map`
- Must turn to passing: RUN-22, RUN-23, IFC-19, PAC-55
- Delivers: Trajectory planning, interplanetary included

<a id="orbitlong-shot-proof"></a>**Prove the Long Shot is buildable** (`orbit/long-shot-proof`)

A probe made of parts that release 1 has, with a plain probe bus and standing orders, flies headless to the heliopause and still has power and a link at the crossing. The game design wants this before orbit and return is judged.

- test author, tests, size M
- Starts after: [ground/probe](#groundprobe), [orbit/wiring](#orbitwiring), [orbit/procedures](#orbitprocedures), [orbit/launcher](#orbitlauncher)
- Owns: `conformance/headless-long-shot`, `conformance/register/headless-long-shot`, `packs/base/reference/long-shot`
- Delivers: Procedure: the Long Shot and its standing orders
- If it misses its pass mark: Change the reference probe, its window or the Era I parts, with the simulation team and the campaign design.

<a id="orbitfirst-hours"></a>**Build the first two hours** (`orbit/first-hours`)

A new campaign from the first firing to the first hand-over, a start screen that puts a player in a seat within five minutes, the orbit Scenario with its Copilot, and the path over the orbit wall. Also the Earth's page of the Atlas and the first lines of the Chronicle, to which these hours lead.

- builder, interface, size L
- Starts after: [orbit/workforce](#orbitworkforce), [orbit/planner](#orbitplanner), [orbit/families](#orbitfamilies), [orbit/launcher](#orbitlauncher), [orbit/procedures](#orbitprocedures), [ground/doc-walls](#grounddoc-walls), [ground/campaign](#groundcampaign), [orbit/tests](#orbittests)
- Owns: `crates/helio-ui-record`, `crates/helio-ui-help`, `crates/helio-ui-manifest`, `crates/helio-ui-start`, `packs/base/text`, `packs/base/procedures/sounding-rocket`
- Must turn to passing: IFC-11, TCH-19 to 21, SIT-15
- Delivers: A campaign from 1 January 1951, Procedure: sounding rocket, Help: guided steps

<a id="orbitgame"></a>**Put orbit and return together** (`orbit/game`)

Uncrewed first, then crewed: launch, orbit, a day of living there, deorbit and splashdown. Fixes what does not fit together.

- builder, integration, size L
- Starts after: [orbit/tests](#orbittests), [orbit/wiring](#orbitwiring), [orbit/planner](#orbitplanner), [orbit/procedures](#orbitprocedures), [orbit/saves](#orbitsaves), [orbit/first-hours](#orbitfirst-hours), [orbit/launcher](#orbitlauncher), [orbit/picture](#orbitpicture), [orbit/earth](#orbitearth), [orbit/music](#orbitmusic)
- Owns: `crates/helio-game`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: RUN-25, SAV-05, BEN-36, BEN-39, BEN-45, BEN-46, REC-36, REC-41, PAC-49, PAC-51

<a id="orbitspeed"></a>**Meet the frame rate on real machines** (`orbit/speed`)

Tune every pass until the Mac mini and the Windows PC hold their frame rates.

- builder, picture, size L
- Starts after: [orbit/game](#orbitgame), [seat/graphics-lane](#seatgraphics-lane), [orbit/tests](#orbittests)
- Owns: `bench`, `crates/helio-render`, `crates/helio-render-planet`, `crates/helio-render-plume`, `crates/helio-render-sky`, `crates/helio-render-effects`
- Must turn to passing: REN-19, PLT-05, PLT-10

<a id="orbitheadless"></a>**Fly orbit without a screen** (`orbit/headless`)

The first weekly campaign run, with planted errors that must fail a test. The agent that plays follows the nine rules of docs/design/campaign/05, section 5.5. Then the build that people judge is frozen.

- test author, tests, size M
- Starts after: [orbit/speed](#orbitspeed)
- Owns: `conformance/headless-orbit`, `conformance/register/headless-orbit`

## Docking prototype

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [docking/path](#dockingpath) |
| 2 | [docking/prototype](#dockingprototype) |

<a id="dockingpath"></a>**Design the path to docking** (`docking/path`)

How a newcomer learns to dock, one axis at a time, from a decision to a latch.

- design, design, size S
- Starts after: [judge/orbit](#judgeorbit), [ground/doc-walls](#grounddoc-walls)
- Owns: `docs/design/docking`

<a id="dockingprototype"></a>**Build the docking prototype** (`docking/prototype`)

Two craft in one scene, a relative-motion display with its band, a probe and drogue, and a latch. Not part of release 1.

- builder, integration, size L
- Starts after: [docking/path](#dockingpath)
- Owns: `prototypes/docking`
- Must turn to passing: RUN-06, CON-06

## Release 1

Packages in one row can run at the same time. A row can start before the row above it is finished, as soon as each package's own needs are met.

| Step | Packages |
|---|---|
| 1 | [release/inputs](#releaseinputs), [release/interfaces](#releaseinterfaces) |
| 2 | [release/tests](#releasetests), [release/physics-tests](#releasephysics-tests) |
| 3 | [release/paths](#releasepaths), [release/weather](#releaseweather), [release/storms](#releasestorms), [release/hardware](#releasehardware), [release/hazards](#releasehazards), [release/worlds](#releaseworlds), [release/agency](#releaseagency), [release/names](#releasenames), [release/families](#releasefamilies), [release/worlds-close](#releaseworlds-close), [release/sites](#releasesites), [release/voices](#releasevoices), [release/procedures](#releaseprocedures), [release/saves](#releasesaves) |
| 4 | [release/radiation](#releaseradiation), [release/founding](#releasefounding), [release/record](#releaserecord), [release/crew-families](#releasecrew-families), [release/more-sites](#releasemore-sites) |
| 5 | [release/wiring](#releasewiring), [release/manifest](#releasemanifest), [release/crew](#releasecrew), [release/solid-motors](#releasesolid-motors), [release/satellites](#releasesatellites) |
| 6 | [release/long-shot](#releaselong-shot), [release/access](#releaseaccess) |
| 7 | [release/library](#releaselibrary), [release/way-home](#releaseway-home) |
| 8 | [release/campaign](#releasecampaign) |
| 9 | [release/headless](#releaseheadless) |
| 10 | [release/game](#releasegame) |
| 11 | [release/speed](#releasespeed), [release/store](#releasestore) |
| 12 | [release/polish](#releasepolish) |

<a id="releaseinputs"></a>**Settle numbers for release 1** (`release/inputs`)

The tables that document 13, section 6, lists for release 1: moons of Jupiter and Saturn, gravity fields, radiation belts and cosmic rays, debris, and 20,000 sampled atmospheres. The belt data stay out of the repository until a lawyer has read their terms. Also check values from JPL Horizons, solid grain tables, and monthly temperatures for each of the three launch sites, because our general formula is 10 K or more too cold in winter in northern Europe and on the Alaskan coast. And the campaign document's open asks for release 1, S1 to S10 in docs/design/campaign/06. Start from the notes in /mnt/project-files/production/simulation-inputs.md. Also what ends a state in which a person can't act, which docs/design/crew/07, section 7.8, leaves open.

- simulation team, data, size L, may start before [judge/orbit](#judgeorbit), documents only
- Starts after: [orbit/inputs](#orbitinputs)
- Owns: `docs/simulation`, `oracles/release`

<a id="releaseinterfaces"></a>**Freeze the release interfaces** (`release/interfaces`)

The last large change to shared parts before release. Creates the empty crates. Settles how the build of the content gets the results of the tests, which the Record shows against real missions.

- technical director, core, size M
- Starts after: [judge/orbit](#judgeorbit), [ask/feel-list](#askfeel-list)
- Owns: `Cargo.toml`, `Cargo.lock`, `xtask`, `crates/helio-packets`, `crates/helio-command`, `crates/helio-view`, `crates/helio-seen`, `crates/helio-core`

<a id="releasetests"></a>**Write the release tests** (`release/tests`)

The tests still missing from the register, for the agency, the Record, crews and sharing. Also the reference sets for Jupiter and for the Moon from a low pass.

- test author, tests, size L
- Starts after: [release/interfaces](#releaseinterfaces)
- Owns: `conformance/release`, `conformance/register/release`, `packs/base/scenarios/release`, `docs/direction/reference/release`

<a id="releasephysics-tests"></a>**Write the release flight tests** (`release/physics-tests`)

Acceptance flights for every family, body and reference Procedure, and the remaining validation cases.

- test author, tests, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs)
- Owns: `conformance/release-physics`, `conformance/register/release-physics`

<a id="releasepaths"></a>**Reach the Moon and Jupiter** (`release/paths`)

Transfers, flybys, Jupiter's moons and lunar orbits.

- builder, physics, size M
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/paths](#orbitpaths), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-orbit`, `crates/helio-ephemeris`
- Makes bigger: ORB-M1, ORB-M2, ORB-M5, ORB-M9, ORB-M11, ORB-M12

<a id="releaseweather"></a>**Make weather matter on the ground** (`release/weather`)

Launch weather, lightning, sea state, and the air of other worlds.

- builder, physics, size M
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/entry](#orbitentry), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-atmosphere`
- Builds models: AER-M3, AER-M4, AER-M6
- Makes bigger: AER-M2, AER-M5, AER-M7, AER-M8, AER-M10, AER-M14
- Delivers: Launch weather

<a id="releasestorms"></a>**Let the Sun storm** (`release/storms`)

Flares, coronal mass ejections, solar wind, particle storms, geomagnetic activity and their forecasts.

- builder, physics, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/small-physics](#orbitsmall-physics), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-spaceweather`
- Builds models: SWX-M2, SWX-M3, SWX-M5, SWX-M6, SWX-M15
- Delivers: Space weather

<a id="releasehardware"></a>**Finish the vehicle physics** (`release/hardware`)

Pogo, flat spin, solid motor grains and loading on the pad. Also the plain surface that a crewed vehicle rests on where a world is not yet landable (campaign ask S8). Landing legs come with the landings of release 2, so a crewed vehicle that touches the Moon in release 1 will hardly ever lift off again.

- builder, physics, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/bending](#orbitbending), [orbit/guidance](#orbitguidance), [orbit/heat-and-power](#orbitheat-and-power), [orbit/engines](#orbitengines), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-structure`, `crates/sim-control`, `crates/sim-thermal`, `crates/sim-industry`, `crates/sim-propulsion`, `crates/sim-surface`
- Builds models: STR-M10, GNC-M2, GNC-M13, IND-M5, SRF-M15
- Makes bigger: STR-M4, STR-M5, STR-M7, STR-M8, GNC-M3, GNC-M4, GNC-M8, GNC-M14 to M17, THP-M1 to M6, THP-M11 to M13, THP-M15, PRP-M4, PRP-M5, PRP-M14, SRF-M3

<a id="releasehazards"></a>**Finish crew and failure physics** (`release/hazards`)

Fire, radiation in people, decompression sickness, build defects, meteoroids and the hardware surprises rule.

- builder, physics, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/life](#orbitlife), [orbit/small-physics](#orbitsmall-physics), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-life`, `crates/sim-failure`
- Builds models: CRW-M9, CRW-M11, CRW-M17, FLR-M3, FLR-M10
- Makes bigger: FLR-M1, FLR-M2, FLR-M4 to M6, FLR-M13
- Delivers: The four Rules

<a id="releaseworlds"></a>**Learn other worlds with probes** (`release/worlds`)

What the agency believes about each body in 1951, and how probe data narrows it. Feeds the Atlas.

- builder, core, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/belief](#orbitbelief), [release/tests](#releasetests)
- Owns: `crates/helio-belief`
- Builds models: WLD-M3, WLD-M5 to M7, WLD-M9, WLD-M10
- Makes bigger: WLD-M1, WLD-M2, WLD-M4, PRE-M1 to M4, PRE-M9 to M11, PRE-M13, PRE-M14
- Delivers: Record: Atlas

<a id="releaseagency"></a>**Run the agency** (`release/agency`)

Every kind of promise and what a kept one earns, and all Studies with their prerequisites.

- builder, core, size M
- Starts after: [release/interfaces](#releaseinterfaces), [orbit/workforce](#orbitworkforce), [ground/doc-sites](#grounddoc-sites), [release/tests](#releasetests)
- Owns: `crates/helio-world-agency`, `packs/base/campaign`
- Must turn to passing: SIT-21, SIT-26
- Delivers: Workforce, Commitments, Studies

<a id="releasenames"></a>**Write the lists of names** (`release/names`)

Given and family names from 24 naming traditions for the people of the agency, each checked against an open source, and the tool that keeps the names of real astronauts out.

- builder, content, size S
- Starts after: [release/interfaces](#releaseinterfaces), [ground/doc-crew](#grounddoc-crew), [release/tests](#releasetests)
- Owns: `packs/base/names`, `tools/names`
- Must turn to passing: PPL-07
- Delivers: Crew

<a id="releasefamilies"></a>**Finish the probe families** (`release/families`)

Probe bus, power with radioisotope generators opened by a Study, and communications in full, with shapes and Bench pages.

- builder, content, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/inputs](#releaseinputs), [orbit/launcher](#orbitlauncher), [ground/doc-families](#grounddoc-families), [release/tests](#releasetests)
- Owns: `crates/helio-shape`, `crates/helio-content`, `crates/helio-design`, `crates/helio-ui-bench`, `packs/base/families/probe`, `packs/base/families/power`, `packs/base/families/communications`
- Must turn to passing: BEN-41, BEN-42
- Delivers: Family: probe bus, Family: power, Family: communications, Radioisotope generators, opened by a Study

<a id="releaseworlds-close"></a>**Bring the Moon and Jupiter close** (`release/worlds-close`)

Close detail for both, every other listed body from afar, and a crewed vehicle seen at rest on the ground that is drawn.

- builder, picture, size L
- Starts after: [release/interfaces](#releaseinterfaces), [orbit/speed](#orbitspeed), [release/inputs](#releaseinputs), [release/tests](#releasetests)
- Owns: `packs/base/bodies/moon`, `packs/base/bodies/jupiter`, `packs/base/bodies/far`, `crates/helio-render-planet`, `crates/helio-tiles`, `crates/helio-terrain`
- Must turn to passing: REN-25, ART-20, ART-35, ART-25, ART-38
- Delivers: Close detail for Earth, the Moon and Jupiter, others from afar

<a id="releasesites"></a>**Build three launch sites** (`release/sites`)

The assembly building, recovery ship, range stations, and the three launch sites Cape Canaveral, Kourou and Kodiak, each with the site file that docs/design/campaign/06 asks for (A7).

- builder, content, size L
- Starts after: [release/interfaces](#releaseinterfaces), [ground/campaign](#groundcampaign), [ground/doc-sites](#grounddoc-sites), [seat/earth-data](#seatearth-data), [orbit/earth](#orbitearth), [release/tests](#releasetests)
- Owns: `packs/base/sites`, `packs/base/bodies/earth`
- Must turn to passing: SIT-24
- Delivers: Site: assembly building, Site: recovery ship, Site: range and tracking stations, Several launch sites

<a id="releasevoices"></a>**Give the radio a voice** (`release/voices`)

A bank of synthetic radio phrases. Every call keeps its caption.

- builder, picture, size M, number 4 to be cut
- Starts after: [release/interfaces](#releaseinterfaces), [ask/voices](#askvoices), [ground/look-and-sound](#groundlook-and-sound), [seat/sound](#seatsound), [release/tests](#releasetests)
- Owns: `crates/helio-audio`, `assets/voices`
- Must turn to passing: CON-16, AUD-18 to 20
- Delivers: Spoken radio voices

<a id="releaseprocedures"></a>**Finish the Procedure language** (`release/procedures`)

The whole grammar, waivers, content packs, shareable files, and editing by keyboard or gamepad alone.

- builder, core, size L
- Starts after: [release/interfaces](#releaseinterfaces), [orbit/procedures](#orbitprocedures), [ground/doc-certification](#grounddoc-certification), [release/tests](#releasetests)
- Owns: `crates/helio-procedure`, `crates/helio-procedure-draft`, `crates/helio-ui-procedure`, `crates/helio-content-load`
- Must turn to passing: PRC-14, PRC-15, CON-13, SAV-16, SAV-17, REC-56, PAC-52
- Makes bigger: GNC-M18
- Delivers: Waivers, Shareable files, Procedures as sentences and as code

<a id="releasesaves"></a>**Harden saves for players** (`release/saves`)

Damaged files, older versions, cloud copies, ground patches and offline play.

- builder, core, size L
- Starts after: [release/interfaces](#releaseinterfaces), [orbit/saves](#orbitsaves), [release/tests](#releasetests)
- Owns: `crates/helio-save`, `corpus`
- Must turn to passing: SAV-06, SAV-11, SAV-12, SAV-18, TST-05, PLT-09

<a id="releaseradiation"></a>**Make radiation hurt** (`release/radiation`)

Belts, planetary fields, cosmic rays and effects on hardware, and the models of far space in full.

- builder, physics, size L
- Starts after: [release/storms](#releasestorms), [release/physics-tests](#releasephysics-tests)
- Owns: `crates/sim-spaceweather`, `crates/sim-spaceweather-dose`
- Builds models: SWX-M7 to M9, SWX-M13
- Makes bigger: SWX-M1, SWX-M4, SWX-M10, SWX-M11, SWX-M14
- Delivers: Space weather

<a id="releasefounding"></a>**Found and grow Sites** (`release/founding`)

Founding, changing and closing Sites, stores and throughput, several pads for one entry, and the antenna of 64 to 70 m that can hear the crossing. Tunes the calendar of the era at three paces.

- builder, core, size M
- Starts after: [release/agency](#releaseagency), [release/sites](#releasesites), [release/tests](#releasetests)
- Owns: `crates/helio-world-agency`, `packs/base/campaign`
- Must turn to passing: SIT-22, SIT-23, SIT-25
- Delivers: Workforce, A 64 to 70 m antenna that can hear the crossing

<a id="releaserecord"></a>**Build the whole Record** (`release/record`)

Heritage, Atlas, Chronicle with its Almanac page, Inquiries, and the validation page that lists real missions.

- builder, interface, size L
- Starts after: [release/interfaces](#releaseinterfaces), [release/worlds](#releaseworlds), [ground/doc-envelopes](#grounddoc-envelopes), [release/tests](#releasetests)
- Owns: `crates/helio-ui-record`, `packs/base/text/chronicle`
- Must turn to passing: REC-52 to 54
- Delivers: Record: Heritage, Record: Atlas, Record: Chronicle with its Almanac page, Record: Inquiries, The validation page

<a id="releasecrew-families"></a>**Finish the crewed families** (`release/crew-families`)

Capsule and heat shield, reaction control, and separation and fairing, shaped by the player at the Bench instead of supplied in one configuration.

- builder, content, size L
- Starts after: [release/families](#releasefamilies), [release/tests](#releasetests)
- Owns: `crates/helio-shape`, `crates/helio-content`, `crates/helio-design`, `crates/helio-ui-bench`, `packs/base/families/capsule`, `packs/base/families/thrusters`, `packs/base/families/separation`, `packs/base/families/fairing`
- Must turn to passing: BEN-44
- Delivers: Family: capsule and heat shield, Family: reaction control, Family: separation and fairing

<a id="releasemore-sites"></a>**Add more launch sites** (`release/more-sites`)

Launch sites beyond the first three.

- builder, content, size M, number 1 to be cut
- Starts after: [release/sites](#releasesites), [release/tests](#releasetests)
- Owns: `packs/base/sites/more`
- Delivers: Several launch sites

<a id="releasewiring"></a>**Connect the last physics** (`release/wiring`)

Every new model of release 1 called in the right order, in the game and in the headless program. A crewed vehicle that touches a world that is not yet landable stays a working vehicle (campaign ask A6).

- builder, core, size M
- Starts after: [release/paths](#releasepaths), [release/weather](#releaseweather), [release/radiation](#releaseradiation), [release/hardware](#releasehardware), [release/hazards](#releasehazards), [release/agency](#releaseagency), [release/tests](#releasetests)
- Owns: `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`

<a id="releasemanifest"></a>**Grow the Manifest** (`release/manifest`)

Many flights at once, stores, queues, alerts by exception, the panel of a waiver, Run Ahead through decades, and both dates of a race on one row, such as the antenna's and the Long Shot's.

- builder, interface, size L
- Starts after: [release/founding](#releasefounding), [orbit/first-hours](#orbitfirst-hours), [release/procedures](#releaseprocedures), [release/tests](#releasetests)
- Owns: `crates/helio-ui-manifest`, `crates/helio-ui`
- Must turn to passing: IFC-22, IFC-26, PAC-45
- Delivers: The Manifest, Run Ahead, through decades to the crossing

<a id="releasecrew"></a>**Build crew careers** (`release/crew`)

Joining, with the name and the mark a person keeps for life, training and qualifications, dose budgets, careers, the page of a person, loss, and grounding by an Inquiry. Works out the best return still open for every crewed flight.

- builder, core, size L
- Starts after: [release/interfaces](#releaseinterfaces), [ground/doc-crew](#grounddoc-crew), [release/hazards](#releasehazards), [release/radiation](#releaseradiation), [release/record](#releaserecord), [release/names](#releasenames), [release/sites](#releasesites), [release/tests](#releasetests)
- Owns: `crates/helio-world-crew`, `crates/helio-ui-crew`
- Must turn to passing: PPL-08, PPL-10, PPL-11, PPL-13 to 15, PPL-19, PPL-21, PPL-24
- Delivers: Crew, Grounding by Inquiry

<a id="releasesolid-motors"></a>**Add the solid motor family** (`release/solid-motors`)

Solid motors a player can design.

- builder, content, size S, number 3 to be cut
- Starts after: [release/crew-families](#releasecrew-families), [release/tests](#releasetests), [release/hardware](#releasehardware)
- Owns: `packs/base/families/solid`
- Must turn to passing: BEN-47
- Delivers: Family: solid motor

<a id="releasesatellites"></a>**Let players build satellite networks** (`release/satellites`)

Navigation and relay satellites as things the player designs and keeps running.

- builder, content, size M, number 2 to be cut
- Starts after: [release/crew-families](#releasecrew-families), [release/procedures](#releaseprocedures), [release/tests](#releasetests)
- Owns: `packs/base/reference/satellites`, `packs/base/procedures/satellites`
- Delivers: Navigation and relay satellites

<a id="releaselong-shot"></a>**Fly the Long Shot** (`release/long-shot`)

The reference probe, its Jupiter window, its standing orders and the reading of the crossing, plannable without the code view, with a list of windows that shows what each one costs and gains. Also the lunar flyby.

- builder, integration, size L
- Starts after: [release/wiring](#releasewiring), [release/families](#releasefamilies), [release/procedures](#releaseprocedures), [orbit/planner](#orbitplanner), [orbit/long-shot-proof](#orbitlong-shot-proof)
- Owns: `packs/base/reference/long-shot`, `packs/base/procedures/long-shot`, `packs/base/procedures/lunar-flyby`, `crates/helio-ui-map`, `crates/helio-ui-console`
- Must turn to passing: IFC-04, IFC-25, PAC-48, PAC-54, PAC-56, PAC-59
- Delivers: Procedure: the Long Shot and its standing orders, Procedure: uncrewed lunar flyby, Trajectory planning, interplanetary included

<a id="releaseaccess"></a>**Make it playable for everyone** (`release/access`)

Text sizes, contrast, captions, reduced flash and motion, one-handed input, and every control by keyboard or gamepad.

- builder, interface, size M
- Starts after: [release/manifest](#releasemanifest), [release/record](#releaserecord), [release/procedures](#releaseprocedures), [release/tests](#releasetests)
- Owns: `crates/helio-ui-input`, `crates/helio-ui-settings`, `crates/helio-render-effects`, `crates/helio-ui`
- Must turn to passing: REN-26, IFC-10
- Delivers: The accessibility floor

<a id="releaselibrary"></a>**Ship vehicles, Scenarios and Free Flight** (`release/library`)

A finished vehicle for every reference Procedure, a satellite launcher with its satellite, the Procedures of a radar session and of a satellite's disposal, Scenarios 1 to 8 of docs/design/campaign/02, section 2.11, and the sandbox. Scenario 9 comes from release/headless.

- builder, content, size L
- Starts after: [release/crew-families](#releasecrew-families), [release/procedures](#releaseprocedures), [release/long-shot](#releaselong-shot), [release/sites](#releasesites), [release/tests](#releasetests)
- Owns: `packs/base/reference/library`, `packs/base/reference/scenarios`, `packs/base/procedures/library`, `crates/helio-ui-start`
- Must turn to passing: PAC-57
- Delivers: Reference vehicles, Six Scenarios, Free Flight, A satellite launcher with a satellite

<a id="releaseway-home"></a>**Show the way home before a flight** (`release/way-home`)

Two rows in the planner and on every Commit Gate: the best return still open for a crew, and that a world is not landable in this release.

- builder, interface, size S
- Starts after: [release/long-shot](#releaselong-shot), [release/crew](#releasecrew), [release/sites](#releasesites), [release/tests](#releasetests)
- Owns: `crates/helio-ui-map`, `crates/helio-ui-console`
- Must turn to passing: IFC-23, IFC-24, PPL-20
- Delivers: Trajectory planning, interplanetary included, Crew

<a id="releasecampaign"></a>**Build the whole Era I campaign** (`release/campaign`)

1 January 1951 to the crossing: Studies, Commitments, capstones, Checkrides, all Help and the four Rules.

- builder, integration, size L
- Starts after: [release/agency](#releaseagency), [release/manifest](#releasemanifest), [release/crew](#releasecrew), [release/way-home](#releaseway-home), [release/record](#releaserecord), [release/library](#releaselibrary), [ground/campaign](#groundcampaign), [release/wiring](#releasewiring), [release/worlds](#releaseworlds), [release/procedures](#releaseprocedures), [release/saves](#releasesaves)
- Owns: `packs/base/campaign`, `crates/helio-world-agency`, `crates/helio-ui-help`, `packs/base/text`, `crates/helio-world`, `crates/helio-sched`, `crates/helio-driver`, `crates/helio`
- Must turn to passing: BEN-43, TCH-22, TCH-23, REC-42 to 44, REC-46, REC-47, REC-50, REC-38, REC-40, PAC-53, PAC-58, PPL-09, PPL-12, PPL-16 to 18, PPL-22, PPL-23, SIT-19, SIT-20
- Delivers: A campaign from 1 January 1951, The four Rules, Help: guided steps, Help: plain, working or raw wording, Help: flight-controller hints, Checkrides

<a id="releaseheadless"></a>**Play the campaign without a screen** (`release/headless`)

An agent plays from the first firing to the crossing every week, and writes the starting points later eras need. It also flies the three copies of the Long Shot that docs/design/campaign/02, section 2.9, compares. The one nobody tends must lose something (risk 9). Scenario 9, the last five years before the crossing, is cut from this run's own save, so that every moment on the feel list has a Scenario.

- test author, tests, size L
- Starts after: [release/campaign](#releasecampaign), [release/tests](#releasetests), [release/saves](#releasesaves), [release/worlds-close](#releaseworlds-close), [release/physics-tests](#releasephysics-tests)
- Owns: `conformance/headless-release`, `conformance/register/headless-release`, `packs/base/scenarios/last-watts`
- Must turn to passing: TST-16, CON-12, REC-48, REC-49, REC-51, REC-55, REC-57, PPL-25
- Delivers: A headless campaign, static fire to crossing, Six Scenarios

<a id="releasegame"></a>**Put release 1 together** (`release/game`)

The first build with everything in it. Fixes what does not fit together.

- builder, integration, size L
- Starts after: [release/headless](#releaseheadless), [release/access](#releaseaccess), [release/solid-motors](#releasesolid-motors), [release/satellites](#releasesatellites), [release/more-sites](#releasemore-sites), [release/voices](#releasevoices)
- Owns: `crates/helio-game`
- Must turn to passing: RUN-24

<a id="releasespeed"></a>**Fit the size and speed limits** (`release/speed`)

Forty gigabytes, and the frame rate on all four test machines.

- builder, picture, size L
- Starts after: [release/game](#releasegame), [ask/public-build](#askpublic-build), [release/tests](#releasetests)
- Owns: `bench`, `crates/helio-render`, `crates/helio-render-planet`, `crates/helio-render-plume`, `crates/helio-render-sky`, `crates/helio-render-effects`, `crates/helio-tiles`
- Must turn to passing: PLT-07

<a id="releasestore"></a>**Prepare the store and support** (`release/store`)

Store page with its AI disclosure, crash reports, signing, privacy, and the way back to the last good build.

- builder, integration, size M
- Starts after: [release/game](#releasegame), [ask/public-build](#askpublic-build)
- Owns: `store`, `.github`, `crates/helio-game-reports`
- Must turn to passing: TST-15
- Delivers: Disclosure of AI authorship

<a id="releasepolish"></a>**Fix what people found** (`release/polish`)

Notes from Puyang and the players, worst first. Agents cannot close a note themselves.

- builder, integration, size L
- Starts after: [judge/campaign](#judgecampaign), [judge/era-players](#judgeera-players), [release/speed](#releasespeed), [release/store](#releasestore)
- Owns: `crates`, `packs`

## Release 1, part by part

What [game design](../design/game-design-document.md) 11.2 and 11.7 ask of release 1, and which package delivers it. A part with several packages grows in that order.

| Part | Section | Delivered by |
|---|---|---|
| The Line on every instrument | 5.4 | [stand/bands](#standbands), [stand/console](#standconsole) |
| The Call | 5.4 | [stand/bands](#standbands), [stand/console](#standconsole) |
| The Why trace and the Last Good Moment | 5.10 | [stand/why](#standwhy), [stand/why-view](#standwhy-view) |
| Instruments that can be wrong | 5.6 | [stand/failures](#standfailures) |
| The Simulator | 5.8 | [seat/simulator](#seatsimulator) |
| The Copilot | 5.13 | [seat/copilot](#seatcopilot) |
| Certification and the hand-over | 5.11, 5.12 | [handover/jobs](#handoverjobs), [handover/certify](#handovercertify) |
| Run Ahead, through decades to the crossing | 5.14 | [handover/jobs](#handoverjobs), [handover/schedule](#handoverschedule), [orbit/runtime](#orbitruntime), [release/manifest](#releasemanifest) |
| The Margin Sheet | 5.11 | [handover/margins](#handovermargins) |
| Trajectory planning, interplanetary included | 5.3 | [orbit/planner](#orbitplanner), [release/long-shot](#releaselong-shot), [release/way-home](#releaseway-home) |
| The Seat | 2.5 | [seat/cockpit](#seatcockpit) |
| The Console | 2.5 | [stand/console](#standconsole) |
| The Bench | 2.5 | [stand/bench](#standbench) |
| The Manifest | 2.5 | [handover/entries](#handoverentries), [handover/schedule](#handoverschedule), [release/manifest](#releasemanifest) |
| The Pull-Back | 2.5 | [seat/pull-back](#seatpull-back) |
| Help: guided steps | 8.1 | [seat/help](#seathelp), [orbit/first-hours](#orbitfirst-hours), [release/campaign](#releasecampaign) |
| Help: plain, working or raw wording | 8.1 | [seat/help](#seathelp), [release/campaign](#releasecampaign) |
| Help: flight-controller hints | 8.1 | [seat/help](#seathelp), [release/campaign](#releasecampaign) |
| Help: a slow clock | 8.1 | [seat/simulator](#seatsimulator) |
| Checkrides | 8 | [release/campaign](#releasecampaign) |
| The four Rules | 8.1 | [release/hazards](#releasehazards), [release/campaign](#releasecampaign) |
| The accessibility floor | 8.7 | [release/access](#releaseaccess) |
| Shareable files | 7.11 | [release/procedures](#releaseprocedures) |
| Procedures as sentences and as code | 2.3 | [handover/draft](#handoverdraft), [release/procedures](#releaseprocedures) |
| Waivers | 5.11 | [release/procedures](#releaseprocedures) |
| Workforce | 7.4 | [stand/calendar](#standcalendar), [release/agency](#releaseagency), [release/founding](#releasefounding) |
| Commitments | 7.4 | [release/agency](#releaseagency) |
| Studies | 6.7 | [orbit/workforce](#orbitworkforce), [release/agency](#releaseagency) |
| Crew | 7.6 | [release/names](#releasenames), [release/crew](#releasecrew), [release/way-home](#releaseway-home) |
| Grounding by Inquiry | 7.6 | [release/crew](#releasecrew) |
| Launch weather | 11.2 | [release/weather](#releaseweather) |
| Space weather | 11.2 | [release/storms](#releasestorms), [release/radiation](#releaseradiation) |
| Family: liquid engine | 11.2 | [stand/content](#standcontent) |
| Family: tank and structure | 11.2 | [stand/content](#standcontent) |
| Family: guidance and avionics | 11.2 | [orbit/families](#orbitfamilies) |
| Family: recovery | 11.2 | [orbit/families](#orbitfamilies) |
| Family: instruments | 11.2 | [orbit/families](#orbitfamilies) |
| Family: solid motor | 11.2 | [release/solid-motors](#releasesolid-motors) |
| Family: separation and fairing | 11.2 | [release/crew-families](#releasecrew-families) |
| Family: reaction control | 11.2 | [release/crew-families](#releasecrew-families) |
| Family: capsule and heat shield | 11.2 | [release/crew-families](#releasecrew-families) |
| Family: probe bus | 11.2 | [release/families](#releasefamilies) |
| Family: power | 11.2 | [release/families](#releasefamilies) |
| Family: communications | 11.2 | [release/families](#releasefamilies) |
| Radioisotope generators, opened by a Study | 6.7 | [release/families](#releasefamilies) |
| Procedure: sounding rocket | 11.2 | [orbit/first-hours](#orbitfirst-hours) |
| Procedure: suborbital flight | 11.2 | [seat/copilot](#seatcopilot) |
| Procedure: ascent to orbit | 11.2 | [orbit/procedures](#orbitprocedures) |
| Procedure: deorbit, entry and splashdown | 11.2 | [orbit/procedures](#orbitprocedures) |
| Procedure: uncrewed lunar flyby | 11.2 | [release/long-shot](#releaselong-shot) |
| Procedure: the Long Shot and its standing orders | 6.10 | [orbit/long-shot-proof](#orbitlong-shot-proof), [release/long-shot](#releaselong-shot) |
| Site: test stand | 11.2 | [stand/content](#standcontent) |
| Site: assembly building | 11.2 | [release/sites](#releasesites) |
| Site: pad | 11.2 | [seat/definitions](#seatdefinitions) |
| Site: range and tracking stations | 11.2 | [release/sites](#releasesites) |
| A 64 to 70 m antenna that can hear the crossing | 6.10 | [release/founding](#releasefounding) |
| Site: recovery ship | 11.2 | [release/sites](#releasesites) |
| Several launch sites | 9.1 | [release/sites](#releasesites), [release/more-sites](#releasemore-sites) |
| Record: Heritage | 7 | [release/record](#releaserecord) |
| Record: Atlas | 7 | [release/worlds](#releaseworlds), [release/record](#releaserecord) |
| Record: Chronicle with its Almanac page | 7 | [release/record](#releaserecord) |
| Record: Inquiries | 7 | [release/record](#releaserecord) |
| The validation page | 10.6 | [release/record](#releaserecord) |
| Reference vehicles | 11.2 | [release/library](#releaselibrary) |
| A satellite launcher with a satellite | 11.2 | [release/library](#releaselibrary) |
| Navigation and relay satellites | 7.5 | [release/satellites](#releasesatellites) |
| Six Scenarios | 11.2 | [release/library](#releaselibrary), [release/headless](#releaseheadless) |
| Free Flight | 11.2 | [release/library](#releaselibrary) |
| Close detail for Earth, the Moon and Jupiter, others from afar | 11.1 | [release/worlds-close](#releaseworlds-close) |
| Spoken radio voices | 9.6 | [release/voices](#releasevoices) |
| A campaign from 1 January 1951 | 3.3 | [orbit/first-hours](#orbitfirst-hours), [release/campaign](#releasecampaign) |
| A headless campaign, static fire to crossing | 11.7 | [release/headless](#releaseheadless) |
| The license ledger | 10.5 | [ground/test-rules](#groundtest-rules) |
| Disclosure of AI authorship | 10.6 | [release/store](#releasestore) |

## Left for later releases

- Acceptance checks: SAV-09, SAV-15, SAV-22, RUN-17, RUN-26, RUN-27, REN-24, ART-33, AUD-13, REC-58
- Simulation models: ADV-M1 to M16, CRW-M6, CRW-M16, CRW-M18, FLR-M11, GNC-M10, GNC-M11, IND-M1 to M4, IND-M6 to M13, ORB-M13, PRP-M15, PRP-M19, PRP-M20, SRF-M4, SRF-M6 to M8, SRF-M10 to M14, STR-M15, STR-M16, SWX-M12, THP-M8, THP-M10, THP-M14, THP-M16, THP-M17, WLD-M8
