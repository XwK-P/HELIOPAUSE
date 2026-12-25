# R2: The high-fidelity end of space and flight simulation

Marking: [S#] = verified, URL in the source list at the end. [M] = from memory, unverified. The shared page-fetch budget ran out after 15 searches; what that left unverified is listed in the last section.

## Key facts

- **Reentry** left early access on 7 Nov 2025 after seven years (began 15 Nov 2018): 97% positive from 1,365 Steam reviews, $34.99, Mercury/Gemini/Apollo programs, a "Space Flight Academy", a manual and step-by-step checklist per spacecraft, OpenXR VR, Workshop [S1][S2].
- **Orbiter**: freeware by Martin Schweiger, MIT-licensed since July 2021, "Orbiter 2024" released 31 Dec 2024, used as a classroom teaching aid [S3]. Its standing rests on add-ons such as NASSP, which runs the original Apollo guidance software [M].
- **Children of a Dead Earth** (2016): 89% positive from 918 reviews, $19.99, N-body 1:1 solar system, freeform ship design where nozzles and railguns are tuned in detail and delta-v, acceleration and inertia update live [S4]. SteamSpy estimates 50,000 to 100,000 owners (flagged stale) and 9 peak concurrent players [S5].
- **Flight of Nova**: solo developer, early access since May 2022 and staying "until at least 2028", 93% of 556 reviews, $29.99, TrackIR and HOTAS support, 15 training missions, full-scale planet [S6].
- **Rogue System**: pitched as "DCS in space" [M]; early access 2016, 63% positive of 200 reviews, publisher says development is "currently on-hold", one developer [S7].
- **NASA-style procedure sims** (NASSP, Space Shuttle Mission 2007, SpaceX's browser docking simulator) sell authentic flight-plan procedures with mission control in the loop [M].
- **MSFS**: the 2020 edition passed 15 million players and one billion flights by June 2024 [S8]. MSFS 2024 launched at 24% positive on Steam (low of 16.85%) after server-bound loading failures and bugs [S9]; in 2025 Jorg Neumann said roughly half of players use Career Mode [S10].
- **Navigraph 2026 survey** (42,332 responses, self-selected enthusiasts): MSFS 2024 49.5%, MSFS 2020 27.8%, X-Plane 12 about 12%; about 21% hold a pilot licence; largest age band 15 to 19; immersion is the top motivation, then creativity and mastery [S11]. 9.7% fly primarily in VR; 63.4% own a joystick, 64.9% a throttle quadrant, 59.3% pedals, 28.2% a HOTAS; 19.6% use a game controller; 10.3% have a home cockpit; 76.3% spent $100 or more on software in a year; 97% are male [S12]. Top aircraft are the Fenix Airbus (42.4%) and PMDG 737 (31.5%) [S11], both study-level add-ons [M].
- **DCS World**: free base with two aircraft and two maps, paid modules, hardware from gamepads to 1:1 replica cockpits, reportedly used in VR by a USAF A-10C training squadron; most RAZBAM modules were delisted in April 2025 after a dispute [S13]. Steam edition: 5 to 10 million owners estimated (flagged stale), 1,068 peak concurrent, total playtime average 13h10 against a median of 1h09 [S14]. ED's CEO called the market "small but growing" in 2023 [S15].
- **Scale** (my inference from the above): the accessible flight sim counts players in tens of millions; each hardcore space sim has hundreds to about 1,400 reviews, which suggests tens of thousands of buyers.

## What players love

- **Causality behind every switch.** To DCS and MSFS players, "fully interactive" means every control is clickable and wired to a simulated system, a cold-and-dark start is possible, real manuals and checklists work unmodified, every control binds to hardware, and the cockpit is operable in VR [M].
- **Ritual and earned competence**: the cold start, the checklist flow, the first unassisted docking. Immersion and mastery are the stated motives [S11][S12].
- **Procedures as gameplay.** Reentry's Academy plus manual and checklist per craft is the best-received model in the space niche [S1][S2].
- **Inspectable truth.** CoaDE derives hardware from textbook equations and shows its numbers [S4].
- **Openness.** Orbiter's add-on scene has outlived its commercial rivals [M]; Reentry and CoaDE ship Workshop support [S2][S4].
- **Hardware as part of the hobby** [S12].

## What players complain about or still cannot get

- **No reason to fly.** Orbiter has no goals or career [M]; DCS players keep asking for a dynamic campaign [M], which ED said in 2023 was still in development [S15].
- **Teaching by PDF and YouTube.** Orbiter and DCS lean on long manuals and community guides; CoaDE teaches orbits better than it teaches its designer [M].
- **Never finished.** Seven-year early access (Reentry) [S1], open-ended early access (Flight of Nova) [S6], stalled (Rogue System) [S7], modules pulled from sale (DCS) [S13].
- **Broken launches** (MSFS 2024) [S9].
- **Single points of failure.** Flight of Nova [S6] and Rogue System [S7] are solo works; Reentry, Orbiter and CoaDE largely so [M].
- **Nobody combines it.** Deep cockpits (Reentry), rigorous design tools (CoaDE), continuous atmosphere-to-orbit flight (Flight of Nova) and a career layer live in separate games [M]. That gap is HELIOPAUSE's opening.

## Lessons for HELIOPAUSE (concrete design implications, each one sentence of claim and one of reasoning)

1. **Make depth real and help scalable, per system instead of per difficulty mode.** DCS's one-hour median playtime [S14] suggests most people who try a free study sim leave almost at once, while veterans accept auto-start and assists as long as the full manual path exists [M].
2. **Treat the cockpit as a view onto the systems model.** The pitch's "fully interactive cockpit" will be read as a study-level promise, and because players design their own vehicles, cockpits and checklists must follow from each design's systems instead of being hand-authored one by one.
3. **Ship an academy and in-cockpit interactive checklists as core features.** Reentry's 97% [S2] rests on teaching procedures inside the spacecraft, where Orbiter and DCS send players to documents [M].
4. **Give every procedure a purpose through the agency campaign.** About half of MSFS 2024 players use Career Mode [S10], and goal-less sandboxes are this genre's oldest complaint [M].
5. **Make failures and off-nominal procedures the payoff.** A checklist only matters if skipping a step can hurt, and recoverable emergencies produce the stories players retell [M].
6. **Show the numbers in every design tool.** CoaDE earned trust by exposing live delta-v, mass and performance consequences [S4], and this audience audits claims.
7. **Support sticks, throttles, pedals, head tracking and VR fully, but design for mouse, keyboard and gamepad first.** Even among enthusiasts only 9.7% are VR-primary and 28.2% own a HOTAS [S12].
8. **Go deep on a few flagship vehicles before going wide.** Enthusiasts concentrate on a handful of deep aircraft [S11], and Reentry succeeded with three programs [S1].
9. **Commit to launch-day stability and a visible definition of "finished".** MSFS 2024's rating collapse [S9] and the niche's stalled projects [S7] make reliability a differentiator.
10. **Plan for mods and shared designs from day one.** Add-ons kept Orbiter alive for two decades [M], and a community supplies breadth the core team should not attempt.
11. **Court the hardcore for credibility, not revenue.** Their games reach tens of thousands of owners [S5] against 15 million MSFS players [S8], so their endorsement matters more than their headcount.

## Surprises and open questions

- VR is under 10% even among dedicated simmers [S12]; a VR-first design would be a mistake.
- The largest enthusiast age band is 15 to 19 [S11], not retirees.
- Reentry launched to 97% after seven years of early access [S2]; patience exists when progress is steady and honest.
- Open: can cockpits generated for player-designed craft reach study-level credibility? I know of no shipped game that proves it [M].
- Open: how does checklist-paced real-time play coexist with multi-year transfers?
- Open: which flagship vehicles anchor the "few but deep" set?
- **Not verified** (fetch budget exhausted): MSFS 2024 total players; DCS's total player base (its standalone client is outside Steam's charts [M]); community definitions of "study-level"; NASSP details; Reentry criticisms beyond store data. SteamSpy figures are estimates the site itself flags as stale.

## Sources

- [S1] https://www.pcgamesn.com/reentry/out-now-1-0-update
- [S2] https://store.steampowered.com/app/882140/Reentry__A_Space_Flight_Simulator/
- [S3] https://en.wikipedia.org/wiki/Orbiter_(simulator)
- [S4] https://store.steampowered.com/app/476530
- [S5] https://steamspy.com/app/476530
- [S6] https://store.steampowered.com/app/1069190/Flight_Of_Nova
- [S7] https://store.steampowered.com/app/366000
- [S8] https://www.windowscentral.com/gaming/15-million-unique-pilots-have-taken-to-the-sky-in-microsoft-flight-simulator
- [S9] https://gamesradar.com/games/microsoft-flight-simulator/microsoft-flight-simulator-2024-disastrous-launch-meant-it-briefly-surpassed-overwatch-2-as-one-of-the-worst-rated-games-on-steam-ever
- [S10] https://msfsaddons.com/2025/11/19/msfs-2024-was-born-premature-but-one-year-later-the-baby-is-doing-well/
- [S11] https://fselite.net/content/2026-navigraph-survey-decoded-msfs-xplane12/
- [S12] https://static.navigraph.com/survey/FlightSim_Community_Survey%202026.pdf
- [S13] https://en.wikipedia.org/wiki/Digital_Combat_Simulator
- [S14] https://steamspy.com/app/223750
- [S15] https://stormbirds.blog/2023/12/16/summarizing-viafs-interview-with-eagle-dynamics-ceo-nick-grey
