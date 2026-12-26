# R3: KSP mod ecosystem digest

[S#] = verified (URLs at end); [M] = from memory, unverified.

## Key facts

- KSP1's last major version shipped in June 2021 and KSP2 is abandoned, yet KSP1 set a new all-time concurrent-player peak in April 2026 after Artemis II. [S17]
- Popularity figures are cumulative CKAN download counts (3,902 modules, fetched 2026-12-25) [S1]; they include re-downloads and dependency installs, and some top entries look botted [S12], so read them as rank order.
- **Real Solar System / Realism Overhaul** (1.33M / 0.99M): true-scale Solar System; parts with "realistic stats and sizes". [S15] Friction: triple the delta-v to orbit, engines with limited restarts and throttling, a "steep learning curve". [S3][S19]
- **RP-1** (0.58M; 483 GitHub stars [S20]): the career layer; programs with funding curves and deadlines replace contracts; launch complexes are built for one vehicle's mass, size and propellants; salaried staff, tooling, build and rollout time, crew training, simulations. [S2][S3][S7] Friction: without the CKAN installer "you will have a VERY BAD TIME"; first-timers take "about a real-life year" to land crew on the Moon. [S5][S6]
- **Principia** (not on CKAN; 942 GitHub stars; still monthly, "Lindelöf" December 2026): n-body gravity, Lagrange points, sun-synchronous orbits. [S5][S8] Friction: manual install, new save, recommended pre-reading; incompatible with multiplayer and with any mod that changes orbits during time warp. [S8]
- **Kerbalism** (0.71M): life support, stress, radiation, component lifetimes, science over time, an editor mission planner, background simulation of every vessel. [S9]
- **TAC / USI / Snacks life support** (0.84M / 0.58M / 0.13M): TAC tracks food, water, oxygen and electricity [S12]; USI adds habitation limits [M]. Players are told to "only pick one". [S21]
- **RemoteTech / RealAntennas** (0.69M / 0.25M): probes need a link home; light-speed signal delay; a flight computer queues commands through gaps; crewed command stations remove the delay. [S11] Friction: delay is a toggle even here [S11]; stock adopted relay networks in 2016 [S17] without delay [M].
- **kOS / kRPC** (0.43M / 0.09M): in-game "scriptable autopilot"; external control from Python, C++, C#, Java or Lua. [S14]
- **MechJeb** (mainly distributed from its own build server [S22]; CKAN shows 75k, add-on MechJebForAll 0.31M): autopilot and ascent guidance. RP-1 says orbit without computer help is "incredibly difficult" and "Nearly all players" use MechJeb or kOS. [S3]
- **TestFlight** (0.21M): "Fly your parts to gain flight data and make them more reliable". [S14] Friction: 50% success on a first orbital launch is "entirely reasonable". [S4]
- **Kerbal Construction Time / KRASH** (0.23M / 0.24M): vessels take time to build, less with reused parts; KRASH flies a design from the pad or any orbit, then restores the save. [S16] RP-1 now does both itself. [S4][S5]
- **Procedural Parts / RealFuels** (1.09M / 0.77M): parts generated "in a range of sizes and shapes" [S14]; real propellants and engine configurations [M], each RP-1 variant with its own reliability, thrust and specific impulse. [S2]
- **FAR** (1.05M, plus 0.40M original): replaces "part-centered" aerodynamics with a model "based on real-life physics". [S14] Friction: break-ups, harder aircraft. [M]
- **MKS / WOLF** (0.52M): bases, habitation, resource chains [S21]; WOLF abstracts finished bases into "background bases" with no "catch-up or rendering load". [S13] Friction: routes cannot be edited; physical base links are "kraken bait". [S13]
- **Routine Mission Manager / KSTS** (45k / 39k): record a flight, then repeat it automatically in the background; RMM covers only Kerbin and its moons. [S12] StageRecovery / FMRS (0.45M / 0.35M) do likewise for boosters [M]; RP-1 blacklists both for balance. [S5]
- **Visuals**: EVE clouds 4.48M (the most-downloaded module of all), Scatterer atmospheres 2.71M, Parallax terrain [M] 2.19M, Waterfall plumes [M] 1.37M, TUFX post-processing 0.66M, Deferred lighting 0.59M, Firefly reentry effects 0.57M. [S1] Friction: the best volumetric clouds are "paid"; RO ships three graphics tiers and recommends 32 GB RAM for High. [S5][S6]
- **Instruments**: RasterPropMonitor (cockpit displays [M]) 2.08M, Kerbal Engineer 1.94M, Kerbal Alarm Clock 1.34M, Trajectories 1.14M. [S1]

## What players love

- Reality as the opponent: "RP-1 is the real platinum level for all virtual astronauts." [S18]
- Constraints that give every part a job: Kerbalism motherships with "each and every single part having a carefully considered purpose". [S10]
- Hazards made visible: "What I love about Kerbalism is radiation, and rendering it and the Van Allen belts beautifully in the UI." [S10]
- Passive science: Kerbalism's "science rework" is a favourite [S10]; its authors call it "a relaxing background mechanism instead of the stock click-spammy system". [S9]

## What players complain about or still cannot get

- **One coherent game.** RP-1 tells players to assume unlisted mods are incompatible [S6]; Kerbalism flags MKS and far-future packs as likely to cause issues [S9]; Principia excludes multiplayer [S8]. Nobody gets n-body, deep life support, colonies and multiplayer together.
- **Time warp that holds up.** Kerbalism automation breaks above ×1000 [S10]; Principia is "janky" at 1,000,000× with vessels [S8]; the Persistent Thrust mod (thrust under warp [M]) can stop RO engines producing thrust. [S6]
- **A reachable late game.** "Most players never get there"; late tech nodes are empty; a FAQ covers running out of programs. [S4][S5]
- **Long missions.** Kerbalism was balanced for "past and current" technology and missions of about a dozen years; EVA servicing "adds nothing to the experience". [S10]
- **Dice.** RP-1's own docs point players frustrated by random engine failures to reverting or a deterministic alternative. [S3][S5]
- **Far-future at realism grade.** KSP Interstellar Extended has 1.01M downloads [S1]; an RP-1 compatibility question went unanswered on the page sampled. [S18]

## Lessons for HELIOPAUSE

1. **Ship true scale, n-body trajectories, life support, comms, reliability, build time and logistics as one balanced ruleset with depth options.** Players today need a curated installer and still cannot combine them.
2. **Make guidance core, in three tiers: hand-flying, built-in guidance, scripting.** At true scale the RP-1 team says nearly everyone flies ascents by computer, so hand-flying belongs to moments that reward it.
3. **Offer scripting as both an in-world flight computer and an external interface.** kOS and kRPC serve different players, and an external interface lets our AI agents playtest without human QA.
4. **Put simulation at the centre of the design loop.** Build time plus failure is only fair with rehearsal from any pad, orbit or surface, which is why RP-1 absorbed KRASH.
5. **Give time a first-class calendar.** "Why am I still in the VAB when I try to launch a rocket?" is a standing FAQ [S4] and an alarm clock has 1.34M downloads.
6. **Fund programmes, not contracts, and author the whole arc with selectable starting eras.** RP-1's programmes are its signature, but a launchpad-to-heliopause game fails if, as there, most players never reach the Moon.
7. **Make reliability earned, legible and tunable, including a deterministic mode.** Players like test flights buying down risk and resent opaque dice.
8. **Offer life support at selectable depth, planned in the editor, without chores.** Four mods exist at four depths, and Kerbalism is praised for its planner and visualisation and criticised for manual servicing.
9. **Simulate everything in the background and let players fly a mission once, then delegate it.** Kerbalism, WOLF, RMM and StageRecovery are all workarounds for this gap, without which colonies and reusable fleets are grind.
10. **Pair signal delay with onboard autonomy, and make delay a rule option.** RemoteTech couples delay to a command queue and still lets players switch it off.
11. **Build vehicles parametrically, with production economics.** Procedural Parts exceeds 1M downloads, RP-1's tooling makes rocket families emerge, and a team without artists cannot hand-model a parts catalogue.
12. **Treat spectacle and instruments as day-one scope.** The leading visual mods outrank every gameplay mod and each major instrument mod exceeds 1M downloads.
13. **Teach unlearning in-game.** RO relies on a "False KSP Lessons" page, videos and Discord. [S3][S19]

## Surprises and open questions

- Visual mods beat all gameplay mods. With no human artists this is our largest exposure.
- Logistics automation has small numbers (RMM 45k) against MKS's 0.52M. Weak demand or weak implementations? Unknown.
- Principia has no download figure, so this data cannot say whether n-body should be default or optional.
- Kitten Space Agency, in free public pre-alpha since 14 November 2025 and staffed partly by "notable KSP modders", promises seamless planets, modding and multiplayer [S17]; which mod features it has absorbed was not verified.
- Limits: the page-fetch budget ran out, so Principia's forum, Reddit and Steam reviews were not sampled; player quotes come from two forum pages (2023, 2024) and developer-written docs.

Sources:
S1 https://raw.githubusercontent.com/KSP-CKAN/CKAN-meta/master/download_counts.json
S2 https://github-wiki-see.page/m/KSP-RO/RP-1/wiki/Introduction-and-Overview
S3 https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/Am-I-ready-for-RO-RP%E2%80%901%3F.md
S4 https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/New-FAQs.md
S5 https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/Extra-Mods-to-Consider.md
S6 https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/Installation.md , https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/RO-&-RP-1-Express-Installation-for-1.12.5.md
S7 https://raw.githubusercontent.com/wiki/KSP-RO/RP-1/Launch-Complexes-and-Programs-Conversion-Guide.md
S8 https://raw.githubusercontent.com/mockingbirdnest/Principia/master/README.md , https://raw.githubusercontent.com/wiki/mockingbirdnest/Principia/Installing,-reporting-bugs,-and-frequently-asked-questions.md , https://github.com/mockingbirdnest/Principia
S9 https://raw.githubusercontent.com/Kerbalism/Kerbalism/master/README.md
S10 https://forum.kerbalspaceprogram.com/topic/190382-15-110-kerbalism-311/page/67
S11 https://raw.githubusercontent.com/RemoteTechnologiesGroup/RemoteTech/gh-pages/index.md
S12 https://spacedock.info/api/browse/top?game_id=3102 , https://spacedock.info/api/mod/362 , https://spacedock.info/api/mod/2303 , https://spacedock.info/api/search/mod?query=scatterer , https://spacedock.info/api/search/mod?query=Realism%20Overhaul
S13 https://forum.kerbalspaceprogram.com/topic/154587-112x-modular-kolonization-system-mks/page/452
S14 https://raw.githubusercontent.com/KSP-CKAN/NetKAN/master/NetKAN/TestFlight.netkan (same folder: kOS, kRPC, ProceduralParts, FerramAerospaceResearchContinued)
S15 https://raw.githubusercontent.com/KSP-RO/RealismOverhaul/master/RealismOverhaul.netkan , https://raw.githubusercontent.com/KSP-RO/RealSolarSystem/master/RealSolarSystem.netkan
S16 https://raw.githubusercontent.com/linuxgurugamer/KRASH/master/README.md , https://raw.githubusercontent.com/linuxgurugamer/KCT/master/README.md
S17 https://en.wikipedia.org/wiki/Kerbal_Space_Program , https://en.wikipedia.org/wiki/Kerbal_Space_Program_2 , https://en.wikipedia.org/wiki/RocketWerkz
S18 https://forum.kerbalspaceprogram.com/topic/190040-rp-1-realistic-progression-one-for-ksp-1123/page/25
S19 https://raw.githubusercontent.com/wiki/KSP-RO/RealismOverhaul/False-KSP-Lessons.md
S20 https://github.com/KSP-RO/RP-1
S21 https://raw.githubusercontent.com/UmbraSpaceIndustries/MKS/master/README.md , https://raw.githubusercontent.com/wiki/UmbraSpaceIndustries/MKS/Home.md
S22 https://raw.githubusercontent.com/MuMech/MechJeb2/dev/README.md
