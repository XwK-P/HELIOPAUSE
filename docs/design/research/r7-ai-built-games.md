# R7 — Designing a game that only AI agents will build

Marking: **[Vn]** = verified, source n listed at the end. **[M]** = from memory, unverified. The shared web-fetch budget ran out before I could check the playtesting-research, generative-3D and small-team-history sources, so those are [M].

## Key facts

**Large software built by agents**
- Anthropic, Feb 2026: 16 parallel Claude agents, ~2,000 sessions, ~2 weeks, just under $20,000, produced a ~100,000-line C compiler that builds Linux 6.9. The author credits "extremely high-quality tests" and a known-good oracle (GCC). Weaknesses: slow output code, frequent regressions, and "it is easy to see tests pass and assume the job is done" [V1].
- Cursor, Jan 2026: hundreds of agents, about a week, over 1 million lines, a browser from scratch. Flat coordination failed ("No agent took responsibility for hard problems"); planner, worker and judge roles with periodic fresh starts worked [V2]. An independent check found pages "mostly correct" with visible glitches [V3].
- METR, Nov 2026: frontier time horizon "up to 27 hours" on verifiable tasks, with the warning that containerised evals "could overestimate real-world capabilities" [V4].

**Agent-built games (self-reported, compiled Nov 2026) [V5]**
- Documented builds are small: 15,000 to 70,000 lines, days of work, hundreds of dollars. I found no public agent-built game near HELIOPAUSE's scope.
- Saltline: one FPS level from an 8-hour unattended run (~$550); models, textures and sounds all generated in code. Cordon 9: 70,519 lines, no asset files.
- Void Explorer: 2,048 procedural star systems and 10,000+ landable planets, with a debug hook exposing flight state and draw calls to agent tests; draw calls fell from 119 to 77 after agent profiling. It is a vendor showcase.
- Codex Mortis: one developer plus Claude Code, ~9 months, 200 spells, 31 heroes, 97 Steam reviews at "Very Positive". The codebase outgrew agent context and was rebuilt on a data-oriented foundation; human testers found ~100 bugs, many where the agent patched one of several duplicated code paths. Developer's verdict: "a good programmer and a poor architect."
- Aiden's Revenge: the model, unprompted, wrote a bot that played all 12 stages headlessly and checked screenshots. Grumbulus: all art drawn in code, music from a procedural sequencer; feel improved only through human notes such as "power-ups feel weak."

**Market**
- 49.9% of Steam games released in October 2026 disclosed generative AI (1.7% in January 2024), but only 14% of 2026 games with 1,000+ reviews did [V6].
- Steam's disclosure covers content "consumed by players" (art, sound, writing), not coding tools [V7].

**Open data and licences**
- NASA content is "generally … not subject to copyright in the United States"; commercial use is allowed without implied endorsement; the insignia and logotype "are not in the public domain"; current astronauts' names and likenesses cannot be used commercially [V8].
- USGS global Mars elevation at 200 m: "MOLA (CC0) and HRSC (CC BY-SA 3.0 IGO)" [V9]. ESA's CC BY-SA requires credit and that derivatives carry the same licence [V10].
- Gaia data are "CC BY-NC 3.0 IGO"; commercial use of ESA science-archive data needs prior authorisation from ESA [V11, V12].
- JPL/NAIF: "Use of SPICE components in commercial products is allowed", no fees; unmodified kernels may be redistributed; mirroring the unmodified Toolkit is prohibited [V13].
- [M] USGS-hosted Moon (LOLA, LROC), Mercury, Pluto and outer-moon mosaics are US-government products, generally public domain with citation requested. Hipparcos is ESA data, so probably under the same terms as Gaia. JAXA, ISRO and CNSA data carry their own terms.

**Small-team precedents [M, all unverified]**
- Elite (1984, two programmers): eight galaxies of 256 systems from seeds, in about 22 KB.
- Dwarf Fortress (two brothers): text graphics for 16 years; depth from simulated history.
- No Man's Sky (about 15 people): 18 quintillion rule-generated planets; launch criticised as repetitive.
- SpaceEngine, Orbiter, Children of a Dead Earth: essentially one developer each, using real catalogues plus procedural fill, instrument-panel realism, and physically derived hardware with no characters.

## What players love
- Emergent stories from deep, legible systems, not authored content [M].
- Real places: the actual Moon under the lander, the real sky [M].
- Trustworthy simulation; austere presentation is forgiven when the numbers are right (Orbiter, Children of a Dead Earth) [M].
- Systemic breadth and steady updates: the best-received agent-built game had ~32 updates in six months [V5].

## What players complain about or still cannot get
- AI replacing human craft. Arc Raiders' AI voice lines drew player criticism and some were re-recorded; its CEO: "A real professional actor is better than AI" [V14]. Bloomberg calls PC gamers "obstinately hostile" to AI [V15].
- Procedural sameness: endless worlds that feel alike (No Man's Sky at launch) [M].
- Agent-built games that function but feel flat without human tuning, hitch at scale ("15fps with 100" enemies), and turn inconsistent where systems interlock without one data model [V16, vendor blog].
- Bugs that pass the agents' own tests [V1, V5].
- [M] Generated characters and animation remain inconsistent in style; late-2026 state not verified.

## Lessons for HELIOPAUSE

1. **Build a checkable simulation first.** Agents excel where an oracle exists, and real spaceflight supplies oracles: ephemerides, mission records, published vehicle data [V1, V13].
2. **Generate everything from parameters and data; ship no hand-made assets.** The strongest agent-built games make geometry, textures and sound in code, so no art pipeline can break [V5].
3. **Choose an engineered, inorganic look: hardware, terrain, light and instruments.** Rockets and planets are parametric and physically derivable, and UI is what agents build most reliably [V5, V16].
4. **Show no human faces, bodies or cutscenes.** Crew appear as suits, vital signs, names and radio voices, which removes the content agents do worst and players punish hardest [V14, V15].
5. **Treat all voice as radio.** Synthetic call-outs suit band-limited mission-control chatter, whereas AI standing in for actors is what Arc Raiders was criticised for [V14].
6. **Use the real Solar System as the content.** NASA and USGS terrain and JPL ephemerides are commercially usable and give a world no agent has to invent [V8, V9, V13].
7. **Keep a licence ledger from day one.** HRSC-blended Mars is share-alike and Gaia is non-commercial without ESA permission, so default to CC0 and US-government sources [V9–V12].
8. **Never use the NASA insignia or living astronauts' likenesses.** Both are explicitly outside the public domain [V8].
9. **One data model, and one way to do each thing.** Agent-built games broke on duplicated code paths and interlocking systems, so features should be data rows in a few universal systems [V5, V16].
10. **Get scope from interacting rules, not content volume.** Elite and Dwarf Fortress scaled through systems, while No Man's Sky showed that quantity without systemic difference reads as sameness [M].
11. **Make the game fully playable by agents: headless control, deterministic replay, telemetry, scripting.** Agent playtest bots already find bugs, and the pitch's autonomous-landing scripting is the same interface [V5].
12. **Give feel numerical targets from real vehicles and spend the executive producer's time on feel.** No source shows agents judging fun; human notes were the only demonstrated fix [V5, V16].
13. **Design for scalable visuals and expose performance metrics in the game.** Agent code tends to run slowly, and the one documented agent speed-up came where the numbers were exposed to it [V1, V5].
14. **Ship in complete stages: pad, orbit, Moon, planets, heliopause.** Long-horizon coherence and regressions are the measured weak points, so each era must be a tested foundation for the next [V1, V2, V4].
15. **Disclose AI authorship openly and compete on simulation trust.** Disclosure is mandatory for player-facing content, and widely reviewed games rarely carry the label, so quality must be unmistakable [V6, V7].
16. **Avoid launch multiplayer, character-driven story, creatures, and bespoke hand-tuned missions.** Each depends on networking, animation or human-judged craft, the areas reported to break [V16].

## Surprises and open questions
- Gaia is non-commercial by default, and the best global Mars elevation map is share-alike. How far share-alike reaches into a shipped game needs legal advice.
- Public agent-built games top out near 70,000 lines; non-game projects reach 1 million or more. HELIOPAUSE has no direct precedent.
- Only 14% of 2026 Steam games with 1,000+ reviews disclose AI, against roughly half of all new releases.
- Can agents judge visual quality and consistency, beyond screenshot checks for breakage? I found no evidence.
- Demonstrated in-code audio is small-scale; several showcase games used third-party music and voice generators [V5]. Whether Claude-written synthesis reaches the pitch's quality bar is untested.
- How many hours of feel review can one executive producer give? That is probably the binding constraint.
- "AAA" should probably mean depth and trust, not cinematic spectacle. This needs the executive producer's decision.

## Sources
1. https://www.anthropic.com/engineering/building-c-compiler
2. https://cursor.com/blog/scaling-agents
3. https://simonwillison.net/2026/Jan/19/scaling-long-running-autonomous-coding/
4. https://metr.org/blog/2026-11-20-q4-2026-capability-update/
5. https://nativefirst.ai/blog/agent-built-games-2026/
6. https://dexerto.com/gaming/almost-half-of-all-new-steam-games-use-ai-now-3423933
7. https://www.pcgamer.com/software/ai/steam-updates-ai-disclosure-form-to-specify-that-its-focused-on-ai-generated-content-that-is-consumed-by-players-not-efficiency-tools-used-behind-the-scenes/
8. https://www.nasa.gov/nasa-brand-center/images-and-media/
9. https://astrogeology.usgs.gov/search/map/mars_mgs_mola_mex_hrsc_blended_dem_global_200m
10. https://www.esa.int/Services/Creative_Commons_Attribution-ShareAlike_3.0_IGO_CC_BY-SA_3.0_IGO_Licence
11. https://cosmos.esa.int/web/gaia-users/license
12. https://cosmos.esa.int/web/esdc/terms-and-conditions
13. https://naif.jpl.nasa.gov/naif/rules.html
14. https://www.pcgamer.com/games/third-person-shooter/embark-ceo-says-a-real-professional-actor-is-better-than-ai-after-the-studio-re-records-some-arc-raiders-dialog-with-real-humans
15. https://www.bloomberg.com/news/articles/2026-02-25/ai-mistakes-are-infuriating-gamers-as-developers-seek-savings
16. https://www.strayspark.studio/blog/vibe-coding-game-development-2026
