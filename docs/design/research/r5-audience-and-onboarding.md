# R5: Audience and onboarding for a realistic spaceflight game

Legend: **[S#]** = verified at the numbered source below (read 2026-12-25 through a summarising fetch tool, so quotes are as relayed). **[M]** = from memory, unverified. The shared fetch budget ran out, so KSP 1's current player count, stream viewership, Orbiter and MSFS 2024 numbers stayed unverified.

## Key facts

**Audience size**
- KSP 1 "has sold more than 5 million units worldwide" (Take-Two, Feb 2023) [S1]. Steam concurrency today is in the low thousands [M].
- Spaceflight Simulator (2D, mobile-first): about 45.8M Google Play installs, 596K ratings, 4.71 stars, still about 97K installs a week (third-party estimate, crawled 2026-12-16) [S3].
- Juno: New Origins: 200K to 500K Steam owners; mean playtime 8h42, median 1h28 (SteamSpy, self-flagged as out of date) [S4].
- Microsoft Flight Simulator (2020): 15M+ players across PC, Xbox and Game Pass by June 2024 [S5].
- Factorio: 3.5M by Dec 2022, about 4M by Sept 2024; Space Age 400K+ in its first days [S6].
- Scott Manley: 1.9M subscribers, 800M views (undated infobox) [S7]. Starship and Artemis II streams drew very large live audiences; no figures checked [M].
- Orbiter: free since 2000, open-sourced 2021, small hardcore base [M].
- Derived: the free 2D mobile tier is roughly ten times KSP; a subscription-distributed flight sim about three times; KSP and Factorio are peers.

**Where players stop** (KSP on PS4, Exophase-tracked players; console and tracker bias apply, and the "satellite" trophy is my proxy for first orbit) [S2]

| Milestone | Earned |
|---|---|
| Reach space and land safely | 51.0% |
| First satellite in space | 20.9% |
| Flag on the Mun | 9.4% |
| Mun and back | 8.4% |
| Eve flyby | 4.1% |
| First docking | 4.0% |
| Land on Moho | 1.5% |

**After KSP 2**
- Launched Feb 2023 promising "an upgraded onboarding experience" [S1]. Last major update Dec 2023; studio closed mid-2024; sold with Private Division around Jan 2025; still sold as $50 Early Access in March 2026, when Windows Central called it "the scam that won't die" [S9]. Steam stood at 56% positive over 18,000+ reviews in May 2024 [S8].
- Kitten Space Agency (RocketWerkz, with ex-KSP developers): free public pre-alpha since 14 Nov 2025, funded by the studio and community contributions, real solar system. Anniversary coverage lists ship construction, life support, space weather and interstellar travel [S10][S12]. Its Discord reached about 25,000 by March 2025, "literally rocket scientists, professors" among them [S11].
- My reading of 2024 to 2026 sentiment: the anger is aimed at a publisher and at paid early access, not at the genre; goodwill has moved to KSP 1 mods [M] and to free, openly developed projects [S8][S9][S12].

## What players love
- The Mun as conversion moment: "making it to Mun is the turning point at which a player sees the light" [S13].
- Failure as comedy: one teacher is recommended for showing "that explosions are a fun part of the game" [S13].
- Real science learned by doing; Manley's audience grew from tutorials on "how to reach Kerbin orbit" [S7].
- Goals: Microsoft's surveys found every player type, core simmer to casual, most wanted goals for their flights [S18].
- Mods and community continuation; KSP 1 is still the game people play [M].
- Free, open development (KSA) [S12].

## What players complain about or still cannot get
- Tutorials that teach "the hows and whats" but "can't explain the whys", leaving newcomers to "meander around its sandbox aimlessly" [S14].
- "A real dearth of quality tutorials for beginners"; the best video guides go stale [S13].
- No in-flight key hints or contextual help [S13].
- Missing planning instruments: KSP 2 launched without thrust-to-weight display, thermal simulation or mods [S15]; KSP 1 lacked a delta-v readout for years [M].
- Autopilot exists only as a mod, yet many learned from it: "I learned much of how to fly in KSP by watching MechJeb try - and sometimes *fail*"; "I very nearly burned out on KSP's learning wall before I discovered MechJeb" [S13].
- Accessibility: KSP 2's navball dark mode "unreadable for me without leaning in and squinting", 8-pixel titles, patchy keyboard UI, hover sounds "a sensory overload nightmare", colour-blindness raised but unanswered [S16]. No spaceflight game I know matches MSFS 2024's options [M][S17].
- Promised then undelivered scope: colonies, interstellar, multiplayer [M]. The HELIOPAUSE pitch uses the same nouns.
- DCS: intimidating menu, no first-run guidance, a hard free starter aircraft, despite interactive training missions [S21].

## Lessons for HELIOPAUSE

1. Name three walls (first orbit, first landing and return, first docking) and design a path over each. About one in five tracked players put a satellite up and one in twenty-five docked [S2].
2. Every guided step must show why, with the orbit visibly changing as the burn happens. KSP 2's tutorials failed newcomers by teaching procedure without reasons [S14].
3. Ship a watchable flight director with three levels: show me, fly with me, I fly. Players learned by watching MechJeb, and the pitch already promises scripted autonomy [S13].
4. Put delta-v, thrust-to-weight, transfer windows and alarms in the base game from the first build. Veterans objected to their absence in KSP 2, and newcomers cannot plan a mission without them [S15].
5. Give a goal spine that doubles as the tutorial from minute one. Every MSFS player type asked for goals, and KSP 2 without progression lost its newcomers [S18][S14].
6. Let experienced players test out with a check flight. MSFS 2024 lets pilots go straight to the certification exam, and veterans were KSP 2's "real audience" [S18][S15].
7. Keep assistance, realism and accessibility as three separate menus with presets plus individual toggles. MSFS does this and aims its full-assist preset at newcomers and players with accessibility needs [S17].
8. Set a launch-day accessibility floor: colour-blind-safe navball and map, text size, high contrast, narration, full remapping, adaptive-controller support, sound-clutter control. These are colour-coded instruments, and the genre's best-known sequel shipped them unreadable [S16][S17].
9. Make the first minutes look like the real game and teach through open problems. Wube's rule was "teaching by experimentation instead of jumping through arbitrary tasks", inside a free demo that is both tutorial and teaser [S19].
10. Make the game teachable by outsiders through shareable scenarios, save states and replays. With no human staff, community teachers will carry onboarding as Manley did, and their guides must not go stale [S7][S13].
11. Promise only what is playable. This audience paid $50 for a sequel that stopped updating [S9], and its unmet promises match the pitch's feature list [M].

**Player types to name** (experience, from first-timer to 1,000-hour veteran, is a second axis)

| Type | Comes from | First two hours must deliver |
|---|---|---|
| Newcomer-enthusiast | launch streams, Spaceflight Simulator, school | a guided first orbit with the why, a cheap and funny failure, one moment worth sharing |
| Builder-engineer | KSP, Juno | a rocket built and static-fired in ten minutes, readouts that explain each failure, orbit in their own design |
| Pilot | MSFS, DCS, Orbiter | a cockpit seat in a ready-made craft within five minutes, a hand-flown landing scenario, adjustable assists |
| Director-automator | Factorio, management games | visible programme goals, one repeated task delegated or scripted, a glimpse of fleet scale |

## Surprises and open questions
- Docking (4.0%) is rarer than an Eve flyby (4.1%): the wall is close-range manoeuvring, not distance [S2].
- Veterans are split on assists: one warns that starting with autopilots and copied designs will "hinder learning and exploring" [S13]. The flight director therefore has to explain what it is doing, not only do it.
- Half of Juno's owners may stop before 90 minutes (weak data) [S4].
- The biggest tier is 2D and free [S3]. Does HELIOPAUSE have an on-ramp at that level?
- The nearest rival is free and lists life support, space weather and interstellar travel [S10]. What does a paid AAA game answer with?
- Wube built a new-player campaign, then returned to the old tutorial in April 2020 [S20]; reasons unverified. With no human QA, who are our test newcomers?

## Sources
- S1 https://taketwointeractivesoftwareinc.gcs-web.com/news-releases/news-release-details/kerbal-space-program-2-launches-early-access-today
- S2 https://www.exophase.com/game/kerbal-space-program-ps4/trophies/
- S3 https://appgoblin.info/apps/com.StefMorojna.SpaceflightSimulator
- S4 https://www.steamspy.com/app/870200
- S5 https://www.windowscentral.com/gaming/15-million-unique-pilots-have-taken-to-the-sky-in-microsoft-flight-simulator
- S6 https://levvvel.com/statistics/factorio/
- S7 https://en.wikipedia.org/wiki/Scott_Manley
- S8 https://www.pcgamer.com/games/sim/kerbal-space-program-fans-react-with-anger-over-intercept-games-closure-and-you-know-what-that-means-review-bombing-on-steam
- S9 https://www.windowscentral.com/gaming/pc-gaming/kerbal-space-program-2-is-the-scam-that-wont-die
- S10 https://cogconnected.com/2026/11/kitten-space-agency-celebrates-first-anniversary-with-more-updates-on-the-way/
- S11 https://www.pcgamer.com/games/sim/dean-hall-kitten-space-agency-inspiration-gdc-interview
- S12 https://www.pcgamesn.com/kitten-space-agency/public-pre-alpha-test
- S13 https://forum.kerbalspaceprogram.com/topic/192561-the-new-player-experience-what-can-be-done-to-get-beginners-into-the-game-more-easily-this-time
- S14 https://pcgamer.com/kerbal-space-program-2s-early-access-launch-is-only-for-seasoned-astronauts
- S15 https://www.gamesradar.com/new-players-might-love-kerbal-space-program-2-but-its-veteran-community-is-far-from-convinced
- S16 https://forum.kerbalspaceprogram.com/topic/219151-can-we-talk-about-accessibility
- S17 https://www.flightsimulator.com/accessibility-msfs-2024/
- S18 https://news.xbox.com/en-us/2024/11/15/microsoft-flight-simulator-2024-creating-career-mode-for-all-players/
- S19 https://factorio.com/blog/post/fff-241
- S20 https://forums.factorio.com/83562
- S21 https://www.skywardfm.com/post/dcsworld-newcomer-experience-and-how-to-improve-it
