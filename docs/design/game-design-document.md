# HELIOPAUSE game design document

Status: first version, 25 December 2026, revised the same day after an adversarial review (section 0.5). Written by the creative director for review by the executive producer.

The one-page summary is [vision.md](vision.md). This document is the long form.

## Contents

- [0. About this document](#0-about-this-document)
- [1. The game](#1-the-game)
- [2. Pillars and the content contract](#2-pillars-and-the-content-contract)
- [3. Audience](#3-audience)
- [4. How HELIOPAUSE stands apart](#4-how-heliopause-stands-apart)
- [5. Core loops](#5-core-loops)
- [6. Progression](#6-progression)
- [7. How the systems fit together](#7-how-the-systems-fit-together)
- [8. Realism and accessibility](#8-realism-and-accessibility)
- [9. World, tone and presentation](#9-world-tone-and-presentation)
- [10. Built by AI](#10-built-by-ai)
- [11. Scope and release plan](#11-scope-and-release-plan)
- [12. The first playable slice](#12-the-first-playable-slice)
- [13. Risks](#13-risks)
- [14. Open decisions](#14-open-decisions)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Decision log](#appendix-b-decision-log)
- [Appendix C. Reference facts](#appendix-c-reference-facts)

## 0. About this document

### 0.1 What it is for

This is the top-level design of HELIOPAUSE. It fixes what the game is, who it is for, what the player does, how the journey is divided, how the major systems relate, where realism stops and help begins, and what the first playable build has to prove. Every later document (detailed systems, campaign, art, audio, interface, production) builds on it and must agree with it.

It does not design any system in detail. Where a later document will do that, section 7.12 says which one.

### 0.2 How to read it

- Sections 1 and 2 are the vision. If you read nothing else, read those.
- Sections 3 and 4 say who the game is for and how it stands apart from its neighbors.
- Sections 5 to 8 are the design: what the player does, how the journey unfolds, how the systems fit together, and how the game stays honest and still lets people in.
- Sections 9 and 10 cover the world, tone and presentation, and what follows from the game being built by AI.
- Sections 11 to 13 are the scope and release plan, the first playable slice and the risks.
- Section 14 lists the open decisions: those for the executive producer, what the design, simulation and architecture teams have asked of each other, and what is left for the later design documents.
- Appendix A is the glossary. The capitalized terms in this document (Article, Procedure, Site, Crew, Record, Commit and the rest) are defined there and are used the same way everywhere.
- Appendix B is the decision log and Appendix C the reference facts.

Section and subsection numbers are stable, and later documents cite this one by number, for example "GDD 5.9" for the rewind rule.

### 0.3 The words must, should and may

- **Must** is a requirement on later documents. Changing it means changing this document.
- **Should** is a default. A later document may depart from it and must say why.
- **May** is an option.

Numbers marked as targets or as provisional are starting points for the document that owns them, not measurements.

### 0.4 What this document does not own

| Subject | Owner |
|---|---|
| What the game computes: orbits, propulsion, heating, life support, space weather, failures, time warp, validation | `docs/simulation/` |
| How the software is built: engine, platforms, data, performance, saves, tools | `docs/tech/` |

This document says what the player experiences and what the design needs from those two. It does not choose a numerical method or an engine. Where this document quotes a physical number, Appendix C gives the source, and where it relies on a simulation rule it names the simulation document that owns the rule.

Both sets of documents are being written alongside this one and arrive in their own pull requests. "Simulation foundations" means `docs/simulation/00-foundations.md`, and "simulation document 15" means the document with that number in the same folder. "Architecture document 05" means the document with that number in `docs/tech/`. A reader who cannot find a cited document yet should read the citation as a requirement on it.

### 0.5 How it was made

Seven research digests were gathered first (the landscape of space games, the simulation niche, the mod scene, management and automation games, the audience, real spaceflight reference facts, and what an all-AI team builds well). Six vision concepts were then written independently from different starting points: the engineer, the pilot, the director, the newcomer, the minimalist, and a house concept. Three judges scored them blind. All three chose the minimalist's structure and named the ideas from the other five worth grafting onto it. This document is that synthesis. Appendix B records which ideas were adopted, which were rejected, and why. The digests are in [research/](research/).

The finished draft was then read by seven adversarial reviewers, each with a different brief: consistency, the letter of the rules, a newcomer's first two hours, a veteran's physics, scope, the needs of the later authors, and the facts. Two verifiers tried to refute each of the 92 findings. Three were refuted, and this version fixes the other 89, together with the conditions the simulation and architecture teams sent after reading the draft. Five checkers then read the fix pass against the findings, the other teams' conditions and the vision page. They found 12 of the 89 fixes incomplete and raised about fifty further points, most of them small. This version corrects them, and the points that belong to the simulation team have been sent to it.

## 1. The game

### 1.1 High concept

HELIOPAUSE is a spaceflight and aerospace engineering simulator. You run one space program from its first static fire to a crewed crossing of the heliopause, in the real Solar System at true scale on one clock.

You design each machine, test it, fly it from a Console generated from your design, and trace every surprise to a physical cause. When you can predict a flight reliably, your agency flies it without you under the same physics, and you reach further out.

There is no money and no tech tree. The only form of progress is the Record: what the agency knows and has proven, which cannot be lost. What the agency has is capacity, which can be lost and rebuilt (sections 2.3 and 6.7).

The campaign starts on 1 January 1951 with the history of spaceflight unwritten (section 9.1). It has five eras, one per release, and every release contains the whole journey: by the time you finish one, a machine of yours has crossed the heliopause, or one is on its way and you can Run Ahead until it does. In the fifth, a crew of yours crosses it (sections 6.10, 6.11 and 11.1).

### 1.2 The name

The heliopause is where the Sun's wind gives way to the gas between the stars. Voyager 1 crossed it on 25 August 2012 at about 121 AU, and Voyager 2 on 5 November 2018 at 119 AU (Appendix C.5).

Almost everything in the game happens inside the Sun's weather, and the last capstone is leaving it. Like the other four physical boundaries, the heliopause is read on instruments (section 6.1).

Later documents must write HELIOPAUSE for the game and "the heliopause" for the place.

### 1.3 The fantasy

You are a space program. You are the signature on the readiness sheet and, when it matters, the one in the seat.

The readiness sheet is a figure of speech. No such object exists in the game.

| Half | What it means in play |
|---|---|
| The signature | You decide a machine is ready, and you Commit. You set each Commit Gate's limits beforehand, while calm. A first runs only on your own Commit. Publishing a Commitment and signing a waiver are Commits too (sections 5.7, 7.3 and 7.4). |
| The seat | You fly one thing at a time, and everything else runs on Procedures. You can Take the Seat in any crewed vehicle at any moment. An uncrewed vehicle is commanded from a Console with the real light-time delay (sections 5.12 and 5.13). |

The player is the program. There is no avatar and no persistent person. When the player takes a seat, they act through a named Crew member. If that person is lost, the program goes on.

Your role changes by era, from test conductor to expedition architect (section 6).

### 1.4 The feelings we design for

The six feelings are ranked by importance.

| Rank | Feeling | What causes it in play |
|---|---|---|
| 1 | "I called it" | The live trace stays inside the band shown at the last Commit Gate, or your Call lands (sections 5.3 and 5.4). |
| 2 | Dread at a guarded switch, turning into calm | At a Commit Gate, the limits you set while calm sit beside the live values. You honor them, or you lift the guard to override one (section 5.7). |
| 3 | The satisfaction of naming a cause | After a failure, the Why trace leads back from the failed component toward a physical cause, as far as your instrumentation reaches (section 5.10). |
| 4 | The pride of watching something leave without you | A delegated flight departs on schedule while you work elsewhere (section 5.12). |
| 5 | Awe at real scale | The Pull-Back runs from a switch to the whole Solar System in one continuous move (section 2.5). |
| 6 | Tenderness for machines and people with histories | A serial number or a service record shows everything a booster or a Crew member has been through (section 9.3). |

The order is a tie-break: when two feelings compete for the same moment or screen space, the higher one wins. It is not a build order, because spectacle is a first-slice priority (section 12).

### 1.5 Signature moments

The systems must be able to produce these thirteen moments. The numbers are labels, not an order. Era names the era or eras each belongs to. Feeling gives ranks from section 1.4.

| # | Moment | Era | Feeling |
|---|---|---|---|
| 1 | The first static fire, whose sound arrives seconds after the light. | I | 2, 5 |
| 2 | The first Call that lands inside its band. | I | 1 |
| 3 | Engine cutoff, silence, and sunrise over the limb. | I | 2, 5 |
| 4 | Reentry flown on needles through the radio blackout. | I | 2 |
| 5 | The first launch that leaves without you. | I | 4 |
| 6 | A hand-flown lunar descent with four percent propellant. | II | 2 |
| 7 | Opening booster seven after its tenth flight. | III | 3, 6 |
| 8 | A storm warning in transit, and the crew moving to shelter. | II, IV | 2, 6 |
| 9 | The Mars colony lasting a full window without resupply from Earth. | IV | 1, 5 |
| 10 | The termination shock arriving as a step in the solar wind trace, first in the Long Shot's data and later from the seat. | I, V | 1 |
| 11 | "We're outside": the commander's callout on the radio loop when the instruments agree. | V | 1 |
| 12 | Floodlights on the Long Shot, as the last crewed flight catches it and slows beside it. | V | 6 |
| 13 | Reading the Long Shot's crossing from data that left the probe more than half a day earlier. | I | 4, 5 |

None is a cutscene or an authored set piece (sections 9.5 and 11.3). Each must arise from the simulation in an ordinary campaign, inside the four places (section 2.5). Booster seven and four percent are examples, not scripted events or tuning targets. Each release's feel list is proposed from these moments and from the era's flights worth flying by hand (section 10.4).

Moment 11 follows the last Call, which the player made beforehand. Moment 13 is how release 1 ends. Its Era I tag, like moment 10's, marks the Long Shot's launch. The crossing is an event on the campaign clock, decades later, not an end-of-era screen.

The Long Shot has no private rules. It can go silent or be lost, and a silent probe keeps coasting and can still be found on its track. The agency can launch another escape probe at any time, in any era, and the crossing belongs to whichever of the player's machines reads it first (section 6.10). Moment 12 belongs to the Long Shot. If the Long Shot was lost on the way or has not crossed, it falls on the first of the player's machines that did. If none did, the campaign has no moment 12 (section 6.11).

### 1.6 The spine

The spine is four beats: **Predict. Commit. Find out. Hand it over.** That one act is the whole game. Two things change between the first static fire and the heliopause:

- **The wait grows.** Three seconds on the test stand, nine minutes to orbit, three days to the Moon, months to Mars, decades to the edge. Appendix C.7 gives the real flights behind those figures. As the wait grows, hands give way to checklists, scripts and standing orders, and those are one thing: a Procedure.
- **The protections fall away.** Each of the six boundaries you cross removes something that was keeping you safe: the air, Earth's magnetic shelter, your own attention, the quick way home and live conversation, useful sunlight, and finally the Sun's own bubble. Five are physical places and one, your own attention, is not (section 6.1).

Later documents must check each feature against this act, using the decision tests in section 2.6. The statement of the spine:

> In everything you do, you say what your machine will do, you make it irreversible, you read the gap between the prediction and what happened, and you trace that gap to a physical cause. When you can predict something reliably, your agency does it without you and you reach for something further away.

## 2. Pillars and the content contract

Every later document is checked against this section.

### 2.1 The five pillars

A later document must not include anything a pillar rules out.

#### Pillar 1. One act at every scale

A static fire, a lunar descent, a supply route and a crossing that takes decades are the same act in the same four places.

- **In play.** You learn the act once, on the test stand. Eras change the wait and the protection (section 6), never the act or the places. Example: the route that resupplies your Era III station is a Procedure written at the Bench, run at a Console and scheduled on the Manifest, with the same Line and bands as your first static fire.
- **Rules out.** Era-specific minigames, a separate tycoon or colony-builder mode, any feature with its own interface or private rules, forms to fill in before routine actions.
- **Test.** Does this feature bring a screen or a rule that nothing else in the game uses?

#### Pillar 2. The truth, legibly

Physics, scale, light and the one clock everything shares are never settings. Every prediction shows its uncertainty. Every failure has a physical cause, and once word of it can reach the agency the game names at least the failed component and the moment. Help changes the work, never the outcome. Speculative technology is labeled as speculative.

- **In play.** What the agency does not know is drawn as a band. How far up the chain of causes you can see depends on what you instrumented (section 5.10). Chance enters in four places only: in how far a design's real performance lies from the calculated one, when each unit is built, when a person joins the Crew, and in the environment (section 5.6). Gravity is always the sum of the Sun, the planets and the moons, so every long flight is planned and then corrected on the way (section 5.3). Example: a reference Procedure (section 8.3) will fly your lunar descent, and the extra propellant it burns is real propellant your design must carry.
- **Rules out.** Dice at flight time, physics difficulty modes, secret rescue nudges, unforecast weather, flight-critical facts with no instrument.
- **Test.** When this goes wrong, what is the physical cause, which instrument showed it coming, and which component and moment will the Why trace name?

#### Pillar 3. You built it, and you can sit in it

The design on the Bench is the same object on the stand, in the cockpit, in the script and in the fleet. Its Console is generated from it. Wherever your crews are, you can Take the Seat.

- **In play.** Each machine has one definition, and every switch you see acts on a real part of it. Example: add a second tank at the Bench, and its valves and gauges appear on the Console at the stand and on the one in the cockpit. You are the program, so in the seat you act through a named Crew member (section 2.3).
- **Rules out.** A fixed parts catalog as the main way to build, hand-built hero cockpits, decorative switches, stand-in vehicles with private rules.
- **Test.** Does it work, with nothing authored by hand, on an Article that nobody on the team has seen?

#### Pillar 4. Proven once, routine forever

You have one seat. What you have predicted and demonstrated runs without you, under the same physics, and you can inspect it, improve it or take it back at any moment.

- **In play.** Hand-over is the reward for understanding, and it frees your seat for the next first (section 5.12). Example: once your satellite ascent is certified (section 5.11), the Manifest schedules the next one, it leaves while you work at the Bench, and you are alerted when its instruments show it heading for trouble. Taking a flight back means Take the Seat on a crewed vehicle, or a Console with the real light-time delay on an uncrewed one (section 5.13).
- **Conditions.** A test or flight that no certified Procedure covers, even with a waiver, is a first: it runs only on your own Commit, and the program never schedules one as routine. A changed Procedure must be flown before it runs on the program's authority. A delegated flight may be advanced from a table built from full runs, but no failure is ever taken from a table (sections 5.11 and 7.3).
- **Rules out.** Compulsory repetition, send-mission buttons for things never demonstrated, a cheaper second rulebook for unattended flights, any penalty for delegating your own proven work, purchased technology.
- **Test.** Once the player has demonstrated this, can it be delegated under the same physics, and what alerts the player?

#### Pillar 5. A real place, with people in it

The real Solar System at true scale on one clock, a sky and a sound worth the trip, and named crews whose air, radiation dose and careers are the stakes.

- **In play.** One calendar runs for every vehicle and Site, so time spent on one thing is spent everywhere. Example: when a solar storm arrives during a lunar transit, the dose comes out of each Crew member's lifetime dose budget.
- **Rules out.** Fictional or miniature systems, instanced places, anonymous crews, time as a free resource, austerity as an excuse for dull sights and sounds.
- **Test.** Where in the real Solar System does it happen, and which named Crew members, if any, have something at stake?

### 2.2 The content contract

Everything in the game is one of **five nouns**, acted on by **one verb**, shown in **four places**. A feature that needs a sixth noun or a fifth place needs a change to the vision first.

- **The list of nouns is closed.** Other canon terms are parts of a noun: a Margin Sheet belongs to an Article, an Envelope to Heritage, a queue and a workforce to a Site, an Inquiry to the Record.
- **Not nouns.** The worlds, their weather and the Sun are the stage. What the agency knows of them is the Atlas, and forecasts come from the Atlas. A Scenario is a saved starting situation made of the five nouns. Studies and Commitments are not nouns either (section 7.1).
- **There is no money and no tech tree.** Both are locked here and await the executive producer's confirmation (section 14.1). The scarce things are the calendar, Site throughput, workforce time and Crew careers (section 7.4).

### 2.3 The five nouns

#### Article

Anything engineered, from a suit to a starship.

- **Contains.** A parametric definition, from which its form and Console are generated, and one Margin Sheet: mass, propellant, power, heat, consumables, dose, wear. Each line carries the limit the design sets for it, and a margin is the distance left to that limit.
- **Levels.** A family is a set of design rules, not a list of parts. A block is a design revision: changing a parameter starts a new block, which keeps Heritage on the subsystems the change did not touch. A serial number is one built unit with its own fixed truth, wear and biography.
- **Assemblies.** An Article may be built from other Articles, as a vehicle is built from an engine, a tank and a capsule, or a ship at a shipyard from the sections delivered to it. Each part keeps its own block, serial number, Heritage and wear. The assembled Article has the one Margin Sheet and the one Console, made up from its parts. A Procedure is certified on the block of the Article it operates, and changing a part starts a new block of every Article that contains it.
- **Generated or earned.** A Study opens each family that is not open at the start (section 6.7). A Site builds each serial number with workforce time (section 7.4).
- **Relations.** Built and serviced at Sites, operated by Procedures, crewed by Crew, known through Heritage.

#### Procedure

Anything done over time.

- **Contains.** Steps in one language for checklists, guidance programs, pad flows, routes, standing orders and Watch Bills. It reads as sentences and edits as code, both views of the same thing. A later document must not split it in two. Standing orders are a Procedure left with a vehicle or crew too far away for timely commands or help.
- **Generated or earned.** Every control on a Console is also a Procedure step, and a hand-flown flight is captured as a draft Procedure. A Procedure is certified on an Article block for an Envelope (section 5.11). The Procedure interface, through which the player's hand, a script or a test agent issues steps (section 10.1), reaches the player's actions in all four places. The Commits that are the player's own, such as a first or a waiver, can be issued through it by the player or by a test agent, and are never steps in a Procedure.
- **Relations.** Written at the Bench, run at a Console by hand, by Copilot or unattended. A delegated Procedure on a schedule between two Sites is a route (section 7.3).

#### Site

A place where Articles are put to work. A test stand, a pad, a shipyard and a colony are the same kind of object.

- **Contains.** Stores, throughput, a queue and a workforce. A Site's own fixed works, such as the structure of a stand, the tower of a pad or the antenna of a tracking station, are part of the Site and are set by its parameters. They are not Articles. Everything built at a Site or delivered to it is an Article.
- **Generated or earned.** Generated from parameters, which the player sets on the Manifest when founding or expanding the Site (section 7.9). The Earth-side workforce grows when the agency keeps its Commitments. Off-world, the workforce is the people living there, bounded by the Site's life support, and they arrive by transport (section 7.4).
- **Relations.** Builds and services Articles, hosts Crew, anchors routes. A starship is an Article that carries a Site.

#### Crew

Named people with service records, qualifications, lifetime dose budgets and careers: pilots, flight controllers, a colony's commander and specialists (section 7.6). Service records and qualifications belong to Crew, and the Chronicle refers to them.

- **Generated or earned.** Tolerance to acceleration, radiation and motion sickness is fixed when a person joins (simulation foundations, section 8), so a medical event is never a roll. Qualifications are earned. No skill bonus alters physics, and a veteran at a Console or in command of a Site does not widen any Envelope.
- **The player.** The player is the program, with no avatar and no persistent person. The player can Take the Seat only where a crew is (section 5.13), acting through a named Crew member. If that person is lost, the program goes on.
- **Relations.** Crew ride Articles and work at Sites. Colonists who are not named Crew are headcount in the Site's workforce (section 11.4).

#### Record

What came back: what the agency knows and has proven. It is the only form of progress, and it cannot be lost.

- **Contains.** Heritage (what you know about your hardware and Procedures, including every Envelope), the Atlas (what you know about the worlds, the Sun and the weather), the Chronicle (what your program has done) and Inquiries (why things failed).
- **Generated or earned.** Earned by real tests, flights and teardowns. The agency starts with Heritage on one small engine (section 3.3). A rewound flight leaves nothing in the Record (section 5.9). An imported Article or Procedure arrives as a design with no Heritage (section 7.11). No points, currency or levels exist beside the Record.
- **Capacity.** Workforce, Sites, built Articles, stores and Crew qualifications are capacity: what the agency has, which can be lost and rebuilt. A later document must not call capacity progress.
- **Relations.** Every other noun writes to it. Heritage narrows the bands on hardware and Procedures (section 5.5), and the Atlas narrows them on the stage. An Envelope belongs to an Article block, or to a Procedure on an Article block, and it widens only by demonstration. The prerequisites of every Study, era gates included, are in the Record (sections 6.7 and 6.9).

### 2.4 The verb

**Commit** is the moment a prediction becomes irreversible: igniting an engine on the stand, passing a Commit Gate, signing a waiver. Publishing a Commitment is also a Commit: a prediction about a date, made in public.

- Every activity must contain a Commit, with a prediction the player can see before it. A delegated flight runs on a Commit the player has already made: the hand-over, and the schedule they put on the Manifest. The player does not Commit each time (section 7.3).
- What happens after a real Commit is permanent and goes into the Record. The rewind rule (section 5.9) is the only exception. A rehearsal commits nothing and adds nothing to the Record (section 5.8).

### 2.5 The four places and the Pull-Back

| Place | What the player does there | What it shows |
|---|---|---|
| **Bench** | Designs | Articles and Procedures as designs |
| **Console** | Operates, in rehearsal or for real | Procedures in action |
| **Manifest** | Schedules, including windows and the clock, and founds and expands Sites | Sites, Crew and time |
| **Record** | Understands what happened | The Record |

- Console also names one generated panel: an Article's Console. The cockpit is a Console inside the vehicle. The Simulator is a Console in rehearsal (section 5.8). Neither is a fifth place.
- The **Pull-Back** joins the places: one continuous move from a switch to the vehicle, its orbit and the whole Solar System. The orbit and Solar System views are its far end, not a fifth place. They are instruments, so they show the agency's estimate and its age (section 9.5). Trajectories are planned there (section 5.3).
- No loading screen separates two places inside one campaign (section 14.3).

### 2.6 Decision tests

A later document must answer these six questions for every feature it adds.

| # | Question | A passing answer |
|---|---|---|
| 1 | Which noun is it? | One of the five, or the noun it is part of. |
| 2 | Where are the prediction, the Commit, the finding out and the hand-over? | What is predicted and on which instrument, what becomes irreversible, what the Record gains, what then runs unattended. A supporting feature names the activity it serves. |
| 3 | Which of the four places does it live in? | The place or places. A screen, mode or map that belongs to none of them is a fifth place. |
| 4 | Can an agent do it headlessly, and against what outside reference? | Yes, through the Procedure interface the player uses. The reference is a published real-mission figure, public science data, a published study or an independent team's figures (section 10.1). If none exists, the answer must say so. |
| 5 | Does this Help change the work or the outcome? | The work only: who does it, how it is worded, how it is rehearsed, how fast the clock runs (section 8.1). A feature that is not Help says so. |
| 6 | What does it cost in executive producer feel-review time? | Nothing, if agent evidence is enough. Otherwise, the moment on the feel list (section 10.4) that covers it. |

A feature that cannot answer question 1 or 3 waits for a change to the vision. One that cannot answer question 2, 4 or 5 must be redesigned or cut.

## 3. Audience

### 3.1 Design target

HELIOPAUSE is designed first for two players: the launch-watcher who wants to understand, and the builder-engineer who already does. One arrives without the knowledge and the other brings it, and both want to know why the machine did what it did. The spine asks that question at every scale (section 1.6), so one game serves both.

The pilot and the director-automator are served without being the target (section 3.2).

When a later document has to choose whose first hour to protect, it must choose the two target players. When their needs conflict in the first hours, the default must go to the launch-watcher and the builder's path must be one action away.

### 3.2 Four types and an experience axis

| Type | Comes from | Wants | Served from |
|---|---|---|---|
| Launch-watcher (newcomer-enthusiast) | Launch streams, school | To understand what they just watched | The start, on the test stand |
| Builder-engineer | Kerbal Space Program, Juno: New Origins | To design a machine and learn exactly why it failed | The Bench, which opens straight after the first firing |
| Pilot | Microsoft Flight Simulator, DCS World, Orbiter | A seat, working controls and a hard flight flown by hand | Minute five, by reference vehicles and Scenarios |
| Director-automator | Factorio, management games | To make a hard thing routine, then run many of them | The first hand-over, inside the first two hours of a campaign |

Experience is the second axis, from first-timer to genre veteran, and every type exists at every level. Under the same Laws, a first-timer is carried by Help and a veteran clears the teaching by Checkride, which grants nothing else (sections 8.1 and 8.6).

Types describe players, not modes. All four play one campaign, and a feature must not serve one type through its own interface or private rules (pillar 1, section 2.1).

Sizes, from research digests R1 and R5: Kerbal Space Program has sold more than 5 million units and set a reported all-time record of 20,875 concurrent Steam players on 12 April 2026, credited to the Artemis II mission and a sale. That is one case with two causes, but it suggests a real mission can turn launch-watchers into players. Microsoft Flight Simulator (2020) passed 15 million players by June 2024. The free mobile audience is out of scope for this document.

### 3.3 The first two hours

SteamSpy estimates, flagged by the site as out of date, put median playtime at 1 hour 28 minutes for Juno: New Origins and 1 hour 9 minutes for DCS World on Steam (research digests R5 and R2). Half of those who try could be gone within ninety minutes, so the first two hours must deliver the following.

| Type | Must have happened within two hours |
|---|---|
| Launch-watcher | A static fire in the first five minutes. Within a target of fifteen minutes, a failure that the Why trace explains and the game receives as data (section 8.4). One complete flight finished with Help on, each guided step showing why on the world itself. One signature moment (section 1.5), which they can share as a replay. |
| Builder-engineer | An engine and tank they shaped on the Bench and fired on the stand, with the Line and its band on every instrument and a Margin Sheet from the first design. A failure whose Why trace names the component and the moment. Their own design flown, in the campaign or in Free Flight. |
| Pilot | A seat in a reference vehicle within five minutes, through Free Flight or a Scenario. A generated cockpit in which every switch works. A hand-flown entry, with the Copilot available on any axis at no penalty. |
| Director-automator | The era's question in view as the program's goal. A certified Procedure of their own, handed over in the campaign and running without them. |

Four facts about the campaign shape these rows.

- **The first engine is supplied.** The agency starts with Heritage on one small engine, so its bands are narrow and the first Call can be won. It carries enough instruments for the Why trace to reach a physical cause for each way the player can break it on the stand. The Bench opens straight after the first firing. After the first successful firing the game invites the player to find where that engine breaks, which earns the first explained failure (section 8.4).
- **The first hand-over must happen inside the first two hours.** Any Procedure can be handed over, not only a flight (section 5.12). This one is an acceptance firing on the stand or a sounding-rocket flight, so all four parts of the spine appear in those hours. The Manifest first appears at this hand-over, as a short schedule (section 6.2). The first delegated launch to orbit is a satellite launch, later (section 6.2).
- **Orbit is not promised in the first two hours.** It must be available from the first minute as a Scenario with the Copilot (section 11.2). The campaign target, not a measurement, is a first orbit within about five hours for an assisted newcomer (section 8.8).
- **The first flights are uncrewed.** The newcomer's first complete campaign flight is an uncrewed sounding rocket, which ships as a reference Procedure with a vehicle to fly it (section 11.2). Crews fly after orbit and return have been shown without them, and a crewed suborbital hop before crewed orbit is the player's choice. Until then the pilot's seat is in a Scenario or Free Flight, and campaign vehicles are flown from a Console (section 5.13).

Section 8, the Scenario list in section 11.2 and the campaign document must place all four rows inside the first two hours.

### 3.4 The three walls

The genre loses players at three walls: first orbit (Era I in HELIOPAUSE), rendezvous and docking (Era II), and landing on another world and coming back (Era II). The best measurement we have is trophy data for Kerbal Space Program on PlayStation 4, among players tracked by Exophase (research digest R5).

| Milestone | Earned by | Wall |
|---|---|---|
| Reach space and land safely | 51.0% | Before the first wall |
| First satellite in space | 20.9% | First orbit |
| Flag on the Mun | 9.4% | Landing on another world |
| Mun and back | 8.4% | Landing on another world and coming back |
| Eve flyby | 4.1% | None, only distance |
| First docking | 4.0% | Rendezvous and docking |

What the table says:

- Docking is as rare as an Eve flyby. We read the docking wall as close-range maneuvering, not distance.
- About half never earned the first row, a flight like the one the first playable slice is built around (section 12).

Its caveats:

- It is one game on one platform, and players who register with a trophy tracker are not a random sample.
- "First satellite in space" is our proxy for first orbit.
- A missing trophy does not say whether the player failed, quit or never tried.
- It measures another game's teaching, so it gives the order and rough height of the walls, not a forecast for HELIOPAUSE.

Later documents must not quote these figures as targets. Each wall gets a path in section 8.5, and the docking path is still to be designed (section 14.4). Our own rates are measured with real newcomers (section 10.3).

### 3.5 The hardcore simulation audience

Players who buy full-fidelity space simulators are few. Reentry holds 97 percent positive from 1,365 Steam reviews, and SteamSpy's estimate for Children of a Dead Earth, flagged as stale, is 50,000 to 100,000 owners (research digest R2). Set those against the 15 million players of Microsoft Flight Simulator in section 3.2. DCS World has far more owners by the same kind of estimate, 5 to 10 million on Steam, but it is free and half of them play for about an hour or less. These players are the veteran end of the experience axis, not a fifth type.

Their endorsement matters more than their headcount, because this audience audits. Two rules follow.

- They must be served by the same game under the same Laws, never by a harder physics mode (pillar 2). What they can change is a campaign Rule, such as Permanence or navigation errors (section 8.1).
- Every claim they can check must survive checking: each switch does something (pillar 3), each physical threshold matches appendix C, and speculative technology is labeled (pillar 2).

### 3.6 Who the game is not for

Later documents must not add features to win players who want the following.

| If you want | What you find here |
|---|---|
| Space combat | None. It is a non-goal (section 11.6). |
| Aliens | The real Solar System (pillar 5). |
| Faster-than-light travel | The Laws, light-time delay among them, and speculative drives labeled as speculative (sections 8.1 and 8.2). |
| A character-driven story | You are the program, with no avatar (section 1.3). Named Crew and a Chronicle written as the program happens. No faces, cutscenes or authored story missions (section 11.3). |
| A city-builder without flight | Colonies are Sites inside the same act, never a separate mode (pillar 1). |
| Multiplayer | None in any of the five releases (section 11.3). Articles, Procedures, Scenarios and replays are shareable from the first (section 7.11). |

## 4. How HELIOPAUSE stands apart

### 4.1 The landscape

Twelve neighbors matter. Every fact was checked at a source in December 2026, and a row says when its evidence is older.

| Neighbor | Does well | Where it stops | What we take or avoid |
|---|---|---|---|
| Kerbal Space Program 1 | More than 5 million sold by February 2023, and an all-time Steam player record in April 2026. In a March 2020 forum thread, a poster recommends one teacher for showing "that explosions are a fun part of the game". | Autopilot is a mod, and in the same 2020 thread one player reports a dearth of beginner tutorials. In trophy data, one tracked player in twenty-five docked (section 3.4, with its caveats). | Failure as good news (section 9.2). Teaching and the Copilot inside the game (sections 8.3 and 8.4). |
| Kerbal Space Program 2 (a caution) | No strength verified. Its 2019 announcement promised colonies, interstellar travel and multiplayer. | Shipped in 2023 as an early-access sandbox. One roadmap milestone arrived. Last patch June 2024. Still sold at $49.99. | Prove a small core first (section 12). Sell only what is playable (section 11.7). |
| Juno: New Origins | Procedural parts, and Vizzy, a drag-and-drop programming language. | Progress is contracts, milestones and a tech tree. | Parametric Articles and a Procedure language readable as sentences (section 2.3). Studies, not a tech tree (section 6.7). |
| Kitten Space Agency | Free, in public pre-alpha since November 2025. Lists life support, space weather and interstellar travel. | Still pre-alpha. Its pre-alpha shows a sketch of the real Solar System, and the finished game is reported to use a fictional one (Space.com). Recheck before any public comparison. | Its stated lesson: build the foundation first (section 12). Our answer is section 4.4. |
| The modded Kerbal Space Program 1 stack (Realism Overhaul with RP-1, Principia, Kerbalism, kOS) | True scale, n-body gravity, life support and radiation on every vessel, programs with deadlines, build time, a scriptable autopilot. | Engines can fail at random, and RP-1's documentation tells frustrated players to revert or install a mod without random failures. Players are told to assume that any mod not marked compatible is incompatible. See section 4.3. | The depth, as one ruleset. Hardware truth fixed at build, and no random failure rate (section 5.6). |
| Orbiter | Free, open source since July 2021, and used as a classroom teaching aid. | "There are no weapons, explosions, or scores in Orbiter" (The Space Review, 2005). | Physics that can be taught from, with goals and an ending added (section 6). Acceptance flights that reproduce the published figures of real missions (section 10.1). |
| Reentry | Mercury, Gemini and Apollo, with an in-game academy and a checklist per spacecraft. 97 percent positive on Steam. | Three historic programs, after seven years of early access. | Checklists in the cockpit. Ours are Procedures on a Console generated from the Article (section 2.3). |
| Children of a Dead Earth | A 1:1 Solar System with n-body gravity. Delta-v and acceleration update live as you design a ship, down to its nozzles. | Its ships carry railguns. Combat is a non-goal here (section 11.6). | Show the numbers: one Margin Sheet per Article (section 2.3). |
| Factorio | In Space Age, platforms are built by remote view and scheduled like cargo trains. | Platforms are never hand-piloted. A reviewer lost one to a hazard the game had not flagged. | Routes on a schedule, and a clock that drops out of warp and alerts you when a flight shows trouble (section 5.12). |
| Mars Horizon (a caution about abstraction) | A core loop of mission planning, launching and reinvesting rewards that one review called "extremely solid". | Every mission resolves through one minigame. Auto-resolving forfeits a reward bonus of about 50 percent. | The Manifest and Commitments: a calendar with consequences (section 7.4). No minigames, and no penalty for delegating (section 2.1). |
| X4: Foundations (a caution about two rulebooks) | You can teleport into any ship you own. Its standing orders become your objectives, and its pilot resumes them when you leave. | In a 2021 forum thread, players report that combat resolves by different rules when they are absent, and that they game the gap. | Take the Seat (section 5.13). One rulebook for watched and delegated flights (section 7.3). |
| Flight simulators (DCS World, Microsoft Flight Simulator) | DCS World supports hardware from gamepads to 1:1 replica cockpits. Microsoft Flight Simulator (2020) passed 15 million players by June 2024, and the 2024 edition lets pilots go straight to the certification exam. | SteamSpy puts DCS World's playtime at a median of 1 hour 9 minutes against a mean of 13 hours 10, and flags its own data as stale. Microsoft's 2024 edition launched at 24 percent positive on Steam. | Checkrides that remove teaching for veterans and grant nothing (section 8.6). Help by axis, phase and instrument (section 8.1). A stated definition of finished (section 11.7). |

### 4.2 Our combination

Six claims. The research did not find any of them in full in a neighbor.

1. **One act from the stand to the heliopause, with an ending in every release.** The game is one act at every scale: predict, Commit, find out and hand it over (section 1.6). By the time you finish any release, a machine of yours has crossed the heliopause, or one is on its way and you can Run Ahead until it does (section 6.10).
2. **Prediction and diagnosis as the play.** You predict on the Line and with the Call, read the gap, and trace it to a physical cause (sections 5.3, 5.4 and 5.10). There are no dice at flight time (section 5.6).
3. **Hand-over under the same physics.** A Procedure you have certified by flight runs without you inside its Envelope, with no penalty and under the same physics and draws as a watched flight (sections 5.12 and 7.3). No failure is ever taken from a table. Taking the flight over means Take the Seat on a crewed vehicle (section 5.13), or a Console with the real light-time delay on an uncrewed one. The nearest things found are two Kerbal Space Program 1 mods that record a flight and repeat it in the background.
4. **A Console generated from your own design.** Reentry's cockpits belong to three historic programs. Ours belong to whatever you build, and every control is also a Procedure step (section 2.3).
5. **The real Solar System, its physical boundaries, and reconnaissance in place of science points.** Of the six boundaries on the way outward, five are physical places in the real Solar System (section 6.1). Probes narrow the Atlas, and the Simulator is only as good as the Atlas (sections 5.8 and 7.5).
6. **Honest labels and a finished product at every release.** Every technology shows its real-world status, from flown to speculative (section 6.7), and each release meets section 11.7's definition of finished.

A later document must not trade away one of the six to gain a feature.

### 4.3 The closest existing thing

The closest existing thing to this game is a stack of mods for Kerbal Space Program 1 that tells first-time players to expect about a real-life year before a crewed Moon landing. We are building that depth as one balanced game with a way in.

That sets three requirements on later documents:

- **One ruleset.** Every system ships under the same rules, with one way to do each thing (section 10.1).
- **A way in.** Help changes the work and never the outcome (section 8.1).
- **An arc that ends.** Each era has a capstone, and every release contains the whole journey to the crossing (sections 6.9 and 6.10).

### 4.4 The answer to a free rival

Kitten Space Agency costs nothing, and its feature list already overlaps ours. We do not compete on feature lists. We sell a finished game with an ending, a way in for newcomers, and a simulation checked against real missions.

| What we sell | What makes it true | Owner |
|---|---|---|
| A finished game with an ending | Each release meets the definition of finished and contains the whole journey to the crossing | Sections 11.7 and 6.10 |
| A way in for newcomers | A path over each of the three walls, tested with real newcomers. The docking path is still to be designed (section 14.4) | Section 8.5 |
| A simulation checked against real missions | Where a real mission exists, an acceptance flight reproduces its published figures, and the Record should carry a validation page that lists those missions and how close the simulation came | Sections 10.1 and 10.6 |

A later document must not add a feature because a rival lists it. Price and early access are not decided here (section 14.1). Section 13 tracks the risk.

## 5. Core loops

HELIOPAUSE has one act: predict, Commit, find out, hand it over (section 1.6). These are its time scales and rules.

### 5.1 The four loops

Time scales are real time at the desk, not campaign time (5.14). Section 8.8 holds the time targets. The flight loop also covers a stand test.

| Loop | Time scale | What you do | What you decide | What it leaves behind |
|---|---|---|---|---|
| Moment | Seconds | Read the Line, act, watch the trace answer | Hold, correct, continue or abort | A trace and its gap |
| Flight | Ten to forty minutes | Rehearse, set limits, Commit, fly, supervise or let it run, read the Record | Each limit, each go or no-go, whether to rewind (5.9) | Data, wear, a certification or an Inquiry |
| Session | Thirty minutes to two hours | Several tests or flights toward one goal | What to test, what to hand over, which first to Commit | Something permanent in the Record |
| Campaign | Tens of hours per era | Turn the era's firsts into routine and reach its capstone | Which Studies to run, what robots learn first, where Sites and Crew go | A fuller Record, working Sites and routes, a free seat |

### 5.2 The Record links the loops

Each loop feeds the next:

1. A test or flight writes data.
2. Data narrows bands and widens Envelopes.
3. A Procedure is certified for an Envelope (5.11).
4. Certification frees the seat: the Procedure runs inside its Envelope without you (5.12).
5. A free seat reaches further.

The Record is the only form of progress: what the agency knows and has proven. It cannot be lost. Workforce, Sites, built Articles, stores and Crew qualifications are capacity: what the agency has, which can be lost and rebuilt. No later document may record progress outside the Record, award points or currency (section 6.7), or call capacity progress.

### 5.3 The Line and the gap

The Line is the predicted trace. Every instrument draws it, with its band, beside the live trace. The gap is the difference between them, live on the Console and afterward in the Record.

- Every quantity a Console shows must have a predicted trace and a band (`docs/simulation/`, foundations section 7).
- No routine action may require a form or a prompt: every input it needs has a default the player can accept by going ahead.
- The Console must mark the moment a live trace leaves its band.

**The path is a Line too.** Gravity is always the sum of the Sun, the planets and the moons (section 8.1), so a planned trajectory is a predicted path with a band. It is never a perfect ellipse presented as the truth.

- A flight plan is part of a Procedure. The player shapes it in the Pull-Back's orbit view (section 2.5), from the Bench before the flight or from the Console during it, and its windows appear on the Manifest.
- The player drags a burn and watches the path and its band move. The planner offers solutions to pick from, such as transfer windows, free returns and flyby targets. Options appear at once, and the chosen one sharpens in the full gravity model (section 14.2). The path drawn is the agency's estimate of where the vehicle is and will go (section 9.5).
- A planned burn is written into the Procedure in one of two forms, burn by a set amount or burn toward an aim point, and the sentence view must say which in plain words (section 14.3).
- Corrections are normal operations. Every transfer plan must carry correction points and a propellant allowance for them on the Margin Sheet. Arriving with the allowance unspent is a good flight.
- Orbits drift, and station-keeping costs propellant. Places that exist only because several bodies pull at once, such as Lagrange points, free-return paths and gravity assists, are real and usable.
- Near one body the planner may draw the simple ellipse as a labeled approximation, for teaching.

### 5.4 The Call

At a first (5.11) and at each Commit Gate there is one Call: an explicit prediction made on the world itself, such as a landing marker or a burnout time. The word Call means only this prediction, never an alert (5.14).

- The plan is the default Call, accepted by going without touching it.
- A Call changes neither the flight nor its certification (5.11). A wrong Call costs nothing.
- Calls and gaps are kept in the Record and never scored.

### 5.5 Bands and Envelopes

A band is the uncertainty of a prediction. An Envelope is the set of conditions under which an Article or a Procedure has been demonstrated (section 7.3). Inside its Envelope a thing has narrow bands. Outside, wide ones.

- A band must hold the truth as often as it claims (`docs/simulation/`, foundations section 7).
- A band is not a guarantee. In this document the worst case inside a band means its bad edge. The coverage is the same for certification, delegation, waivers and the alert: 99 percent of healthy flights, by the simulation team's choice in document 15. The player can see it.
- Only new information narrows a band: a test in new conditions, a flight, a teardown, a probe's measurement. Repeating a test in the same conditions teaches almost nothing.
- There is one band, with one edge. On every displayed quantity the Line draws the band that holds the whole trace on 99 percent of healthy flights. Certification, delegation, waivers and the alert on an unattended flight all read it, so the edge the player watches is the edge the rules use (simulation foundations, sections 4.4 and 7). A display may shade a narrower band inside it, where the value is most likely to be at each moment. That shading has no edge, and no rule reads it. The price of one wide band is that a small fault may stay inside it. The gap between the Line and the live trace still shows it (5.3).
- A changed design starts from the bands of its tested relatives, the nearest counting most, widened by how far the change moved it. A small change keeps most of what was known, and a different propellant, engine cycle, material or shield type starts wide (5.6).
- An Envelope belongs to an Article block, or to a Procedure on an Article block. It is stored in the Record, under Heritage.
- An Envelope widens only by demonstration in a real test or flight. A veteran at a Console or in command of a Site does not widen any Envelope.

### 5.6 No dice at flight time

Chance enters in four places only:

- **When a design is drawn.** A design's real performance lies some way from the calculated one. That gap is its design truth. Every unit of the design shares it, the campaign seed fixes it, and copying the design never redraws it. The gap varies smoothly with the design's own numbers, so a small change keeps nearly the same gap and cannot be used to redraw it. A different propellant, engine cycle, material or shield type has a gap of its own (`docs/simulation/`, document 15).
- **When hardware is built.** Each unit's true strength and flaws are fixed then. They are its hardware truth. Design truth and hardware truth are drawn under either setting of the Rule hardware surprises (section 8.1). While it is off they are masked: every design performs as calculated and every unit is exactly as designed.
- **When a person joins the Crew.** Their tolerance to acceleration, radiation and motion sickness is fixed then.
- **In the environment.** Weather, space weather and debris are fixed by the campaign seed (section 6.8) and forecast from the Atlas with honest uncertainty.

Given those, what happens is decided by what the vehicle went through (`docs/simulation/`, foundations section 8).

- No display or rule may give a part or a flight a chance of success. The coverage a band states (5.5) is a claim about the prediction, not a failure rate.
- No failure is ever taken from a table, and no random failure rate is ever applied, whether a flight is watched or not (5.12).
- Every failure must have a physical cause, and the game must name at least the failed component and the moment once word of the failure can reach the agency (5.10).

### 5.7 Commit Gates

A Commit Gate is a go/no-go point before an irreversible action. A stand test has one to three, and an ascent or a descent has three to seven. A long mission has gates for each such phase. Every test and flight has at least one: the Commit that starts it.

- Limits belong to the Procedure and are set before the flight, while calm. These are gate limits. The Margin Sheet has limits of its own (section 2.3), and each unit has hidden ones (5.6).
- A shipped Procedure arrives with its gate limits set. They are the default, accepted by going without changing them, and the player may change any of them.
- In flight each limit sits beside its live value. A value outside its limit makes the gate read no-go. Going anyway means lifting a guard, and the Record keeps the override.
- Each gate shows the abort options still open and when each expires. The player may answer no-go at any open gate, and its no-go branch runs at once.
- On a flight the player is not flying, a no-go raises an alert (5.14). If the player is not there, or light-time keeps them from acting, the limits stand and the Procedure's own no-go branch runs. This covers the Long Shot (section 6.10).
- The same holds if the player is present and does not act in time: a gate inside its limits goes, and a gate outside them runs the no-go branch. Only a delegated or waived flight starts without the player, on the Commit they already made (sections 2.4 and 5.11). Every other test or flight waits for the Commit that starts it.
- A hold point is a Commit Gate that a Procedure places where the vehicle can wait. It does not go by itself: the vehicle waits there for the answer, so a Console up to about 2 minutes away by round trip can still approve or abort (5.13). On any flight, delegated ones included, a hold point stops the clock and raises an alert.

### 5.8 The Simulator

Rehearsal is free and unlimited. The Simulator is the Console in rehearsal, with the same Article, Procedure and generated Console.

- It runs on what the agency believes: its estimate of the hardware and of the destination, with a different random seed. It cannot reveal a real unit's flaws or the real weather.
- A rehearsal adds nothing to the Record. It narrows no band, widens no Envelope and certifies nothing. It teaches the player.
- A rehearsal runs on a copy of the campaign, so the campaign clock waits while the player rehearses. Any branch of a Procedure can be rehearsed, no-go branches included.
- A rehearsal counts toward a Crew qualification only when it is scheduled as training, which costs workforce time and calendar days (section 7.6).

### 5.9 The rewind rule

The campaign Rule Permanence (section 8.1) is off by default. With Permanence off:

- The player may rewind a real test or flight, delegated flights included, to any of its Commit Gates that the game still keeps, the last by default, at any time during the flight or when it ends. The whole campaign returns to that moment.
- The game always keeps the starting gate of every flight in progress and every gate of the flight the player is on. Beyond those it keeps a limited number of gates, about 24 by default (`docs/tech/`), and the middle gates of delegated flights go first. The flight's entry on the Manifest shows which gates are kept. A backup, or a copy carried to another computer, may hold fewer, and the entry says so (section 14.3).
- The rewound time leaves nothing in the Record: no data, no narrower band, no wider Envelope, no certification, no Inquiry. This is deliberate: the campaign is back before that data existed. Designs and Procedure text written since that gate survive as drafts at the Bench, with no Heritage, no Envelope and no certification.
- Design truth, hardware truth, crew tolerances and campaign weather are never rerolled. Each is tied to the campaign seed and to the design, the serial number, the person, or the place and time (`docs/simulation/`, foundations section 8), so nothing built or hired after a rewind differs. Within one version of the game the same choices give the same result, inside the warp tolerances named in section 8.1 (section 14.3).
- The player sees what happened before choosing, including the free part of the Why trace (5.10). The game does not pretend the player has forgotten it. The choice must state what accepting keeps and what rewinding discards. After a stand test, accepting is the default.
- If instead the player accepts what happened, the Record keeps all the data, and a failure opens an Inquiry. A result is accepted when the player chooses to keep it, or lets the clock run on after the flight ends. The offer to rewind that flight closes then.
- The player may also keep and load ordinary saves. A save need not be at a Commit Gate, and loading one has the same consequence for the Record.

With Permanence on there is one continuous save and no rewind. Turning Permanence off later opens no rewind or save from before the change (section 8.1).

### 5.10 The Why trace

After any failure that an instrument or a person has detected, the Record shows the failed component and the moment, free. A failure that nothing has detected yet, such as a spare unit that fails while switched off, stays unknown until something detects it, and the clock does not stop for it (simulation foundations, section 4.2). For a distant vehicle with no crew aboard they appear no sooner than a signal sent at that moment could reach the agency (section 8.2). If no report can arrive, the Record shows contact lost, with the time of the last report, and names the component only when a later report, an inspection or a recovery brings the evidence.

- Extra instrumentation buys the upstream chain. A link appears only where an instrument on the Article could see it and its reading reached the agency, and instruments cost mass and power on the Margin Sheet.
- Every sentence is templated from the simulation's event log (`docs/simulation/`, document 15). The trace may say "several causes" or "unknown beyond this point". It must never guess.
- It marks the Last Good Moment: the last moment at which a different action could still have avoided the outcome. The actions considered are the ones the flight itself offered: a hold, a shutdown, an abort option still open, or a no-go at a Commit Gate (5.7). If none of them would have avoided the outcome after the Commit that started the test or flight, the Last Good Moment is that Commit.
- The player can replay from the Last Good Moment in the Simulator with one change. The replay runs on the agency's belief, including whatever the flight just revealed, and is labeled a rehearsal. It adds nothing to the Record.

### 5.11 Certified means predicted

A flight certifies a Procedure on an Article block when it succeeded, passed no gate on an override, and reality was no worse than the bad edge of the band on any quantity a limit depends on. Such a flight is clean. A test certifies the same way.

In the certification rule above, a limit is every gate limit (5.7) and every limit on the Margin Sheet (section 2.3). The limits on the Margin Sheet always count, so removing gate limits cannot empty the test. A flight that passed a gate on an override is not clean and does not certify. Loosening a gate limit is a change that must be flown, and tightening one is not.

- A Procedure succeeded when it reached its own stated end. Each Procedure run in a long mission is judged on its own part, and a run that ends on a no-go branch has not succeeded.
- A branch that a clean flight did not take is certified with the Procedure as written. It gained no data, so its bands stay wide (5.5), and it still runs when a limit breaks (5.7).
- The test is one-sided: doing better than predicted is fine.
- The bands that count are the ones shown at the last Commit Gate passed before that part of the flight (5.7).
- A lucky escape is a flight that was worse than the predicted worst case and survived anyway. It does not certify. It widens the band, and the next flight usually will certify.
- The exact statistics behind the test belong to simulation document 15 (section 14.2).
- One clean flight certifies a narrow Envelope, and more clean flights widen it. No document may require a fixed number of repeats.
- A flight flown by hand, by Copilot, by a borrowed reference Procedure or by the player's own script certifies equally. A flight flown by hand or by Copilot certifies the draft Procedure captured from it (section 2.3). A capture records actions, targets and conditions as steps. It never records where the stick and throttle were from moment to moment.
- A certified Procedure is certified as flown. Change what it does and the change must be flown before it runs on the program's authority. A supervised flight counts.

Later documents must use these four words exactly.

- **Certified.** A Procedure is certified on an Article block for an Envelope, by the rule above.
- **Delegated.** A delegated flight is a certified Procedure running inside its Envelope on the program's authority: the Manifest schedules it and the player does not Commit each time. A delegated Procedure on a schedule between two Sites is a route.
- **Waiver.** Outside the Envelope, if the worst case inside the wider band still clears every limit on the Margin Sheet, the program raises a waiver. Signing it is a Commit. The flight then runs unattended, and a clean waived flight widens the Envelope. A waiver can never override a limit that the worst case does not clear. A new block is outside the Envelope: it flies on a waiver if the worst case inside its wider bands still clears every limit on the Margin Sheet, and otherwise its next flight is a first. No waiver is offered for the first flight of a Procedure with a crew aboard.
- **First.** A first is any test or flight that no certified Procedure covers, even with a waiver. The first flight of a Procedure with a crew aboard is always a first (section 7.3). A flight inside the Envelope whose worst case no longer clears every limit on the Margin Sheet, for example after a teardown, is also a first: the Manifest holds it and raises an alert. A first runs only on the player's own Commit. The player may fly it, supervise it, or let it run on its Procedures, which is the only choice beyond light-time reach, as with the Long Shot (section 6.10). The program will not schedule a first as routine.

Wide bands certify easily but force fat margins. A delegated or waived flight runs only where the worst case inside the band still clears every limit on the Margin Sheet, so a wider band holds back reserve the payload cannot use. Knowledge buys payload, physically. A certification is never withdrawn. Only this worst-case test stops a flight from running on the program's authority.

### 5.12 The one-seat rule and the hand-over

The one-seat rule: the player can fly one thing at a time, and everything else runs on Procedures.

- Nothing forbids two firsts from overlapping. The Manifest marks the overlap, and the one the player is not flying runs on its Procedures, unprotected by any Envelope.
- With two emergencies at once the rule holds: the other crew runs its own emergency Procedures, and moving between seats is a Pull-Back (section 2.5) of a few seconds. The game never pauses one emergency for another.

The hand-over is the step at which a certified Procedure becomes delegated (5.11). Any Procedure can be handed over, not only a flight. In a campaign the first hand-over is an acceptance firing on the stand or a sounding-rocket flight (section 3.3).

- Delegating carries no penalty. A delegated flight is decided by the same physics, design truth, hardware truth and campaign weather as a watched one, and its data and wear count the same (section 7.3).
- A delegated flight inside its Envelope may be advanced from a table built from full runs, for propellant, wear and loads. The table adds use and load to each unit's own totals. Whether a unit reaches one of its hidden limits is decided by its own accumulated use and load, and any flight that would come within 10 percent of a hidden limit, or that could come near a gate limit or a caution, is run in full. The table never decides a failure (5.6; `docs/simulation/`, foundations section 4.4). A flight is advanced from the table only when it repeats conditions the Record already knows, so its data would narrow no band by more than about 1 percent of the band's width. A new unit's first firing or flight is always run in full, and so is any flight the player flies or supervises, which is decided at its Commit. Looking changes nothing: if the player opens a flight that is being advanced from the table, the game shows it and the campaign's figures stay as they were. Taking over is a command, and from then on the flight runs in full (section 7.3). The game does not say which way a flight was computed.
- The player can inspect, take over or change a delegated flight at any moment. Taking over means Take the Seat on a crewed vehicle, or a Console with the real light-time delay on an uncrewed one (5.13). A change must be flown first (5.11).
- If a delegated flight shows that it is heading for trouble, the clock is out of warp by then and the player is alerted. What shows it is what a watched flight would show on the vehicle's own instruments: a caution, a no-go at a Commit Gate, or a trace leaving its band (5.5). The alert never comes from hardware truth that no instrument has shown, and a failure with no warning sign is alerted when it is first detected, which is usually when it happens. The test is the same for every flight, good or bad, so the stop itself gives nothing away. A flight advanced from a table is tested on its totals and gate readings alone, because a table holds no traces (section 7.3).
- On a crewed flight the alert is the crew's first caution. It reaches the player at once, because the seat is aboard (5.13), with time to act wherever physics allows it. A report from an uncrewed vehicle reaches a Console at the speed of light, with its age. No crew is lost unannounced.

### 5.13 Take the Seat

Any crewed vehicle anywhere can be entered at any moment, including a delegated flight in progress. The player is the program and has no avatar (section 1.3). In the seat they act through a named Crew member, from the cockpit, which is a Console inside the vehicle. If that person is lost, the program goes on.

- Light-time delay is a Law everywhere (section 8.2). In the seat there is no delay, because the Crew member is aboard.
- Uncrewed vehicles are commanded from a Console at the speed of light. The delay is the light time between the vehicle and the Console that commands it. That Console shows the vehicle's state as last received, with its age.
- Consoles stand on Earth and wherever named Crew are, aboard a vehicle or at a Site. A crew in orbit around Mars can command a lander below them with almost no delay, while they have a working link to it: line of sight and enough data rate (`docs/simulation/`, document 05). To use such a Console the player Takes the Seat there, and the one-seat rule holds (5.12).
- What a Console can do depends on the round trip. Under about 0.3 seconds the vehicle can be flown by hand. Up to about 3 seconds, which covers the Moon from Earth, the player can move and wait: drive a rover slowly, or supervise an automatic landing. From about 3 seconds to about 2 minutes the player can still approve or abort at planned hold points (5.7). Beyond that a vehicle runs its Procedures or nothing. The figures are the simulation team's (section 14.2). In this document light-time reach means a round trip short enough for the action in question.
- The Copilot shares the player's delay and cannot stand in for a Procedure beyond light-time reach (section 8.3).
- The player can only be where their people are, and no Help or Rule may lift that. It is why crews go.

### 5.14 Run Ahead and the Watch Bill

Run Ahead advances the clock to the next Attention Point, never to a menu. An Attention Point is a moment that needs the player, such as a Commit that is theirs to make, a delegated flight showing trouble, a waiver to sign, or anything the Watch Bill names. What it raises is an alert.

- A quiet ship may run fast (`docs/simulation/`, foundations section 4), and an unresolved caution caps the rate.
- The Watch Bill is a Procedure that says what alerts the player. It cannot silence the three stops the simulation team fixes for crewed vehicles: predicted impact, the onset of a storm that brings dose, and newly detected failures (`docs/simulation/`, foundations section 4.2).
- With only release 1 installed, Run Ahead carries the player through the decades of decisions to the crossing of the heliopause (section 6.10).
- A slow clock, down to a quarter speed, is Help (section 8.1) in the Simulator and in real flights.
- Pause is always available. While paused the player can look at anything and move between places, and controls act only when the clock runs. Take the Seat is a control like any other: it acts only when the clock runs, and the move takes its few seconds on the campaign clock (5.12). The one exception is the answer at an open Commit Gate, which may be chosen while paused and acts when the clock resumes.

### 5.15 Worked example: one flight

It is Era I, with Permanence off. Figures in both examples are illustrative.

Your capsule makes its first hop, uncrewed. No certified Procedure covers it, so it is a first: it runs on your Commit, and you fly it from the Console. You rehearse, find no fault, and set limits for three Commit Gates: ignition, liftoff and tower jettison. At liftoff you make the Call: burnout at 142 seconds, inside the plan's band of 139 to 145.

At 88 seconds the chamber-pressure trace sags out of its band, and the Console marks the moment. At Gate 3 the pressure is under your limit. The gate reads no-go, and the tower abort expires in eight seconds. You lift the guard and go. The tower leaves. Half a second later the engine fails, and with the tower gone the capsule is lost.

Before you choose, you see the free part of the Why trace: fuel pump, 124.5 seconds. You accept the loss. The Record keeps the data, your override and your unscored Call, and an Inquiry opens. The tank-pressure sensor you fitted buys one more link: tank pressure had been falling since 88 seconds. Nothing upstream was instrumented, so the trace ends "unknown beyond this point".

The Last Good Moment is the instant before you lifted the guard. You replay from it in the Simulator with one change, the abort. The replay is a labeled rehearsal on what the agency now believes, and it adds nothing to the Record.

Had you rewound instead, the whole campaign would have returned to Gate 3 with the same hidden fault and nothing from the rewound time in the Record, and you would still know what you had seen.

### 5.16 Worked example: one session in Era III

On the Manifest, the station's supply route has three flights this month. Two are delegated and need nothing from you.

Thursday's cargo is 300 kg above the heaviest the Procedure has flown, outside the Envelope. The program has raised a waiver, because the worst case inside the wider propellant band still clears every limit on the Margin Sheet. You sign, which is a Commit, and the flight will run unattended.

A teardown is waiting too: booster seven, opened after its tenth flight, has narrowed the wear band on a turbopump bearing toward its bad edge. At the Bench you enlarge the bearing. That starts a new block, which keeps Heritage on everything the change did not touch (section 2.3). The turbopump's bands are wider again, so you add a stand test to the Manifest.

You press Run Ahead. Thursday's flight leaves and returns clean without stopping the clock, and the Envelope now reaches the heavier mass. Then you are alerted: the new turbopump is on the stand. The worst case inside its wider bands does not clear every limit on the Margin Sheet, so no waiver is offered and the test is a first. The Commit is yours, and so is the Call.

## 6. Progression

Progress in HELIOPAUSE is the Record growing. As it grows, the seat moves outward. Each era ships as one release (section 11.1). Every era must add at least one new kind of flight worth flying by hand, and each era subsection names its own. An era's role names the player's work, never a person: the player is the program (section 1.3).

### 6.1 The boundary ladder

The journey outward crosses six boundaries. Five are physical places and one, your own attention, is not. Each removes one protection.

| Boundary | Where it really is | What it removes | The reading that marks it |
|---|---|---|---|
| The air (Era I) | No edge: the air thins gradually. By convention, the Kármán line at 100 km. | Pressure, breath, lift, steering, and a soft way to slow down. | Dynamic pressure falls to nothing on its Line. Aerodynamic controls stop answering. |
| Earth's magnetic shelter (Era II) | The radiation belts (inner about 1,000 to 12,000 km up, outer about 13,000 to 60,000 km), then the magnetopause, about ten Earth radii sunward and moving with the solar wind. | Earth's field between the crew and a solar storm. | Dose rate rises and falls through each belt. At the magnetopause the magnetometer trace leaves Earth's field for the field carried by the solar wind. |
| Your own attention (Era III) | Not a place: the moment the Manifest shows two flights that overlap. It first shows itself in Era I. Era III is the era about it. | Watching everything you fly. | The overlap, marked on the Manifest (section 5.12). |
| The quick way home and live conversation (Era IV) | The edge of Earth's neighborhood: Earth's sphere of influence, about 925,000 km from Earth's center. Light time there is still seconds. At another planet the trip home waits for a planetary window, and light time is minutes: 3 to 22 at Mars. | An abort home in days, and a ground Console that answers while the problem is still happening. | Beyond the edge, the age of the last report on a Console on Earth grows from seconds into minutes, the abort options at a Commit Gate show the last return to Earth expire, and the earliest return on the Manifest is a window. At the edge itself the planner switches its main body from Earth to the Sun, which is a convention and not a reading. |
| Useful sunlight (Era V) | Gradual, with no line: 43 percent of Earth's sunlight at Mars, under 4 percent at Jupiter, about 1 percent at Saturn. Large arrays still work. Their mass is what fails. | Power from sunlight at a mass worth carrying. | Array output falls along its Line until power no longer closes on the Margin Sheet. |
| The Sun's bubble (Era V) | The termination shock, then the heliopause. Voyager 1 and Voyager 2 crossed the shock at 94 and 84 AU and the heliopause at 121 and 119 AU (appendix C.5). The distance depends on direction. Both boundaries move with the Sun's activity. In the game the shock lies at about 75 to 95 AU and the heliopause at about 105 to 125 AU in the directions the Voyagers took. No probe has crossed toward the tail. There the game's model puts the heliopause much farther, and that distance is labeled a model (`docs/simulation/`). | The solar wind, which keeps out most galactic cosmic rays. | A step in the solar wind trace at the termination shock. At the heliopause solar particles fall away, galactic cosmic rays rise and the plasma thickens. |

- Every physical boundary must have a reading on an instrument that an Article can carry. No crossing is marked only by a message.
- The player learns to read a crossing at the first boundary, on the first flight above the Kármán line, so that the last crossing is a climax and not a puzzle.
- No force changes at the edge of Earth's neighborhood, because the simulation always adds up the pull of the Sun, the planets and the moons. It must never be described as where Earth's gravity ends.

Sources and verification status are in appendix C, which also carries the Hill sphere, the limit for staying in orbit around Earth. The physical models are in `docs/simulation/`.

### 6.2 Era I: Fire

**Can we get up, and get back?**

- **Protection removed:** the air.
- **The wait:** seconds to minutes.
- **Your role:** test conductor, then pilot.
- **Capstone:** first crewed orbit and return.
- **New problems:** engines that survive themselves, staging, orbit (the first of the three walls, section 3.4), reentry, the first crew, the first delegated launch.
- **Articles:** the release 1 families (section 11.2), from one engine and tank on a stand to a crewed capsule and a probe. A Study in this era opens radioisotope generators, a technology within the power family (section 6.7). The Long Shot needs them.
- **Sites:** the test stand, the assembly building (where serial numbers are built), the pad, the range and tracking stations, and a recovery ship.
- **Procedures:** stand and pad checklists, ascent guidance, entry, the first certified Procedures, the first standing orders.
- **Worth flying by hand:** reentry.

The first flights are uncrewed, and crews fly after orbit and return have been shown without them (section 3.3). The first hand-over is an acceptance firing on the stand or a sounding-rocket flight. The first delegated launch to orbit is a satellite launch, later. The Manifest appears at the first hand-over, as a short schedule, and grows with the second simultaneous obligation.

The first satellites discover the radiation belts, a hazard the Atlas gains before crews cross it in Era II. That is the first lesson in reconnaissance. Launch weather and space weather are active from release 1.

An uncrewed lunar flyby is available as the stepping stone to the Long Shot (section 6.10), whose launch is the era's finale.

*An evening in this era.* Last night's engine burned through its throat at eleven seconds, and the Why trace named the component and the moment. Tonight at the Bench you change the wall to a metal that carries the heat away faster, which starts a new block. You make the Call on burn time and Commit. The light reaches you first, the sound seconds later, and the trace stays inside its band to cutoff.

### 6.3 Era II: Moon

**Can we go somewhere and land?**

- **Protection removed:** Earth's magnetic shelter.
- **The wait:** days.
- **Your role:** commander.
- **Capstone:** first crewed lunar landing and return.
- **New problems:** a path to the Moon that is planned and then corrected on the way (section 5.3), rendezvous and docking, radiation belts and solar storms, a hand-flown lunar descent, working on a surface. Two of the three walls are here, each with a path (section 8.5): rendezvous and docking, the steepest, whose path is still to be designed, and landing on another world and coming back.
- **Articles:** docking hardware, a lunar lander, storm shelter, and the suit for work outside. It is the smallest Article, with its own consumables clock. The suit a crew wears in the cabin from Era I is part of the capsule, in the capsule and heat shield family (section 11.2).
- **Sites:** the lunar landing site.
- **Procedures:** rendezvous, docking, powered descent, the move to shelter when a storm is forecast, and surface work, which is first-person and functional and not a character-action game.
- **Worth flying by hand:** the lunar descent and the first docking.

Robots go first: an orbiter for landing-site maps, a lander for soil strength. Until they report, the Atlas bands on terrain and soil are wide, and the legs have to be sized for the worst case.

The Moon is a little over a second away by light. From a Console on Earth a robot there cannot be flown by hand, but it can be moved a step at a time with a wait after each: a rover driven slowly, an automatic landing supervised (section 5.13). A crew there is days from home, and a solar storm arrives sooner than any rescue. Storms become dangerous to crews in this era.

*An evening in this era.* The lander probe's soil data is in, and the Atlas band on bearing strength is finally narrower than the margin on the legs. You rehearse the descent in the Simulator with a slow clock, then Take the Seat. At the last Commit Gate the propellant sits just inside the limit you set while calm, and the abort option is about to expire. You continue, and land with four percent.

### 6.4 Era III: Cadence

**Can we do it every week?**

- **Protection removed:** your own attention.
- **The wait:** the same flights, fifty times.
- **Your role:** chief of operations.
- **Capstone:** a station sustained for a year by delegated routes.
- **New problems:** reuse, wear and teardown, scripted booster landings, launch-complex throughput, fleets, a station kept alive by routes.
- **Articles:** reusable boosters, and habitat modules for the station. Serial numbers now carry biographies: every flight, load and repair.
- **Sites:** the launch complex, treated as a machine whose output is flight rate, and the station.
- **Procedures:** scripted booster landings, pad flows and routes.
- **Worth flying by hand:** a booster landing flown from the Console, and a station approach.

This era adds no destination. Most flights now leave without you. The firsts still run only on your own Commit (section 7.3), such as the first landing of a new booster design.

Teardown of recovered hardware is evidence: opening a booster narrows its wear bands. A reused booster flies on the program's authority only while the worst case inside those bands still clears every limit on its Margin Sheet. When it no longer does, the booster's next flight is a first (section 5.11).

Fleet tools (templates, bulk orders, exception-only alerts) ship with the first fleet. Low-orbit drag follows the solar cycle, so the station's reboost need changes from year to year.

*An evening in this era.* The Sun is near maximum, and the station is sinking faster than forecast. The reboost route needs one more flight a month, and the Manifest shows the pad queue full. You spend the evening inside the pad flow and find two days of turnaround in propellant loading. You publish the new date as a Commitment. You took no seat tonight, and the flight rate went up.

### 6.5 Era IV: Worlds

**Can we stay?**

- **Protection removed:** the quick way home, and live conversation.
- **The wait:** months to years.
- **Your role:** program director.
- **Capstone:** a Mars colony that lasts a full window without resupply from Earth.
- **New problems:** ships too big to launch, orbital shipyards, depots, transfer windows, light-time delay, closed life support, Mars, colonies with their own workforce.
- **Articles:** ships assembled at an orbital shipyard, Mars entry and landing vehicles, habitats with closed-loop life support, fission reactors and nuclear thermal propulsion.
- **Sites:** the shipyard, depots, a lunar base with propellant made on the Moon, and the colony with its own Sites.
- **Procedures:** assembly flows, depot routes, and standing orders for vehicles nobody can talk to live.
- **Worth flying by hand:** Mars entry, descent and landing, and berthing at the shipyard.

Mars reconnaissance narrows the entry bands before anyone rides them. A crewed landing can be hand-flown, because you Take the Seat and are there with no delay. An uncrewed one runs its Procedure or nothing, unless a crew is close enough to command it from their own Console (section 5.13).

Closed-loop life support is a progression axis: the time a crew lasts without resupply grows from hours toward decades (section 7.7).

A colony sits stable once built correctly and needs attention only to expand or for a named event. The capstone tests that, by plan or by accident: a flight fails or the player holds it, and the colony lasts the full window on its own stores and its own loop.

*An evening in this era.* The Mars window opens in five weeks, and the ship is still at the shipyard with one tank section in the queue. You move workforce time on the Manifest and check the depot route that will fuel her. The crew will be twenty minutes away by light at Mars, so you read their standing orders once more, as sentences. Run Ahead brings the window, and you Take the Seat for the departure burn.

### 6.6 Era V: Heliopause

**Can we leave?**

- **Protection removed:** useful sunlight, then the Sun's bubble.
- **The wait:** years to decades.
- **Your role:** expedition architect, then a seat among the crew.
- **Capstone:** a crewed crossing of the heliopause. The coda is catching the Long Shot, or the first of your machines that crossed if the Long Shot was lost or has not crossed (section 6.11).
- **New problems:** the outer system on nuclear power, fusion drives labeled speculative, years without resupply, standing orders for a crew nobody can help.
- **Articles:** fusion propulsion, and the starship, an Article that carries a Site.
- **Sites:** the Site the starship carries. The ship is laid down at a shipyard you founded decades earlier.
- **Procedures:** standing orders for a crew more than half a light-day from help.
- **Worth flying by hand:** a descent to an outer moon, the fusion start, and the approach to the machine the coda follows (section 6.11).

The outer system comes first, on the fission power opened in Era IV, because that is where useful sunlight ends. The crewed expedition follows.

Fusion propulsion opens in this era through a Study like any other family. Tests narrow its bands but never change its label, speculative, which states real-world status.

The last Call is "when will we cross". Its band is wide because the boundary moves with the Sun's activity and lies at a different distance in each direction (section 6.1). A crossing that one of your probes has already read, the Long Shot's or another's, is the evidence that narrows it. From a good launch window the band is 63 years wide at launch once the solar wind has been measured near Earth, 16 years once an earlier probe has read its crossing, and 5 to 6 years in the last year before this one's. Down the tail it stays decades wide and is labeled speculative: a probe launched in April 1961 is predicted to cross in 2048, between 2023 and 2116 (section 14.2).

*An evening in this era.* The ship has been quiet for months and the clock has been running fast. An alert stops it: the solar wind trace has stepped down at the termination shock, earlier than predicted and still inside the band. You Take the Seat. The standing orders you wrote years ago already cover the next watch, so you change nothing. You make the last Call, and Run Ahead.

### 6.7 How progress is earned

The Record is the only form of progress, and it cannot be lost (section 2.3). There are no points of any kind, and nothing is bought.

| What is gained | How it is earned | What it changes |
|---|---|---|
| A family open for design | A Study: workforce time, with prerequisites in the Record | It appears on the Bench with wide bands and its technology status label |
| Narrower bands | New information from stand tests, flights and teardown (section 5.5) | Thinner margins, so more payload |
| A wider Envelope | Demonstration only: flights in new conditions, including clean waived flights (section 7.3) | More conditions in which a Procedure runs delegated |
| A certified Procedure | A test or flight that succeeded, with reality no worse than the bad edge of its predicted band on any quantity a limit depends on (section 5.11) | A free seat, and a route between two Sites |
| A narrower Atlas | Probes, orbiters, landers and observatories (section 7.5) | A Simulator the player can believe at that world, and better forecasts |

- A Study opens a family, or a technology within one that carries its own technology status label, such as radioisotope generators in the power family. Inside what is open, any design may be drawn.
- Every family and every such technology carries a technology status label: flown, ground-tested, studied or speculative (simulation foundations, section 2). The label states real-world status, so no Study, test or flight changes it.
- A Study grants permission to design, never performance.
- Test data never unlocks parameter ranges. A design far from anything tested shows wide bands.
- A flight made with Help earns the same progress as one made without (section 8.1).
- An accepted loss is progress: it adds data and an Inquiry. A rewound flight leaves nothing in the Record (section 5.9).

Workforce (section 7.4), Sites, built Articles, stores and Crew qualifications are capacity: what the agency has, which can be lost and rebuilt. Capacity is never progress.

### 6.8 The calendar

- The campaign starts on 1 January 1951 and runs on real dates. The planets are where they really are, so every window is the real one.
- The Sun's eleven-year cycle follows the real record while one exists and is generated from the campaign seed afterward. Individual storms are always generated from the campaign seed, at rates that fit the cycle, so nobody can look up a storm's date. An option chosen with the seed, when the campaign is created, generates the whole Sun from the seed (sections 7.8 and 8.1).
- Eras gate on capstones, never on dates. No date opens an era, closes one or ends a campaign.
- Time is still scarce: windows pass, Crew careers end and the solar cycle turns.
- Real dates of real firsts appear only on the Almanac, an optional page of the Chronicle, never as a score or a deadline.

### 6.9 Era gates and bookmarks

An era gate is a prerequisite in the Record. Achieving an era's capstone is the prerequisite for the next era's Studies. A gate must never act on physics: nothing stops an Era I probe from flying past Mars. Before a world is landable (section 11.1), a vehicle that reaches its surface is recorded as an impact or a contact, and nothing can be operated there. This is a limit of the installed release, not of the physics. The planner and every Commit Gate say so before the flight, the Record says so by name, and no cause is invented for it. A soft contact is not a failure and opens no Inquiry.

The game keeps a bookmark at each capstone: the whole campaign state at that moment, with its seed, every design's and every serial number's fixed truth and every Crew member's fixed tolerances. A bookmark must load in every later release. The Era I capstone is the first crewed orbit and return. The Long Shot's launch is Era I's finale, not part of the capstone, and the bookmark is set at the capstone.

- **When the last installed era's capstone is achieved,** play continues. Once an escape probe is on its way, the player can Run Ahead to the crossing (section 6.10). If none is, the game says so, and the agency can launch one.
- **When a later release arrives,** a campaign may continue from wherever it is, or from a bookmark. From a bookmark, everything after that date is played again, the Long Shot's flight included. Returning to one of a campaign's own bookmarks is loading an earlier save, so it needs Permanence off (section 8.8). With Permanence on, a bookmark opens only as a new campaign, whose Chronicle says where it started. Like a campaign started from a reference bookmark, it takes a new seed for everything drawn after the bookmark's date.
- **Starting later.** Each release also ships a reference bookmark for every earlier era, taken from the team's own headless playthrough, so a player can start at any installed era with a reference agency. This is how a veteran skips an era (section 8.6). That playthrough flies a modest fleet, and the campaign document must keep every capstone reachable inside its budget (section 10.1).

With Permanence off, nothing is rerolled across a campaign's own bookmark, so a replayed stretch meets the same Sun. A campaign started from a reference bookmark, or opened from a bookmark with Permanence on, takes a new seed for everything drawn after the bookmark's date, so its storms cannot be looked up. A design that existed at the bookmark keeps its design truth, and a later change to it stays close to the old gap (section 5.6). A vehicle in mid-flight continues under the newer release's physics, so an identical result is not promised (section 14.3).

### 6.10 The Long Shot

The Long Shot is a small probe launched as Era I's finale on a chemical escape trajectory with a Jupiter assist. Jupiter is more than half an hour away at the speed of light, so the flyby runs on standing orders.

- **It has no private rules.** It is an Article with a serial number, flown by Procedures, and its trajectory has a reference Procedure like every hard maneuver (section 8.3). Its flight is a first, so it runs only on the player's own Commit, and beyond light-time reach only on its Procedures, no-go branches included (sections 5.7 and 7.3). It can go silent or be lost. A silent probe keeps coasting and can still be found on its track. The agency can launch another escape probe at any time, in any era.
- **Its launch window is a real decision.** Jupiter sends a probe a different way in each window, and the distance to the heliopause depends on direction (section 6.1). Windows open a little more than a year apart. In the simulation team's study, a probe of Voyager's class crosses 35 to 40 years after launch in 13 of the 23 launch windows from 1955 to 1980. The windows of 1960 to 1962 and 1972 to 1974 point down the tail and take 63 to 87 years by the middle estimate, or 55 to 156 years across the band that the planner draws. Those dates are labeled speculative, because no probe has measured the tail (section 14.2). Before the Commit, the planner must show the predicted crossing year with its band, which on a good window is 63 years wide for the first probe and 16 for one that follows a crossing. The order of the good windows is known far better than any date, because their dates share the same unknown.
- **It must still have power and a link when it arrives.** Pioneer 10 is the real reference for the path, and the Voyagers, which read the crossing, are the reference for power, communications and instruments (appendix C.5). In the same study a copy of Pioneer 10 runs out of power 32 years after launch and never reports a crossing, and the game lets that happen. The smallest probe that works is the size of Pioneer 10 with one generator of Voyager's type and a radio that steps down to 2 bits a second with a quarter of its power in the carrier. It takes 42 to 56 years on a good window. The shipped reference probe must keep power and a link to the crossing on a good window.
- **The ground has decades to catch up.** The antennas of the 1950s cannot hear the crossing. A probe of Voyager's class launched in October 1955 crosses in about 1991, and on a good window a 34 m antenna can hear it. The smallest probe that works crosses in about 2008 and needs 64 to 70 m. The antenna is needed by the crossing year and not before, so the player has decades to build it. That tracking station must be buildable with only release 1 installed (section 11.2).
- **It is tended, not watched.** Its radioisotope generators fade over decades, and the player decides which instruments stay on. For the Long Shot, Run Ahead (section 5.14) stops only for those decisions, for a caution, and for what the instruments find.
- **It is reconnaissance.** It reads the termination shock long before a crew does. Its heliopause crossing is read from data that left the probe more than half a day earlier, on whichever instruments still have power.
- **The crossing belongs to whichever of the player's machines reads it first.** That machine need not be the Long Shot, and no rule orders the crossings.
- **Every release contains the whole journey.** By the time a player finishes any release, a machine of theirs has crossed the heliopause, or one is on its way and they can Run Ahead until it does. If the Long Shot is lost and no other escape probe is flying, the game says so, and the agency can launch another. The crossing is an event on the campaign clock, not an end-of-era screen. With only release 1 installed, Run Ahead carries the player through the decades of decisions to the crossing.

### 6.11 The ending and after

The last capstone is a crewed crossing of the heliopause. The crew reads it on instruments, as every physical boundary before it was read, and you can Take the Seat for it, acting through a named Crew member as in every seat (section 5.13). In the coda the last crewed flight follows the track of the Long Shot, catches it, silent or not, and slows beside it. If the Long Shot was lost or has not crossed, the coda follows the first of your machines that did cross. By then that machine is well beyond the heliopause and still receding, so the ship and its supplies are sized for the catch and not only for the crossing. If no machine of yours crossed before the crew, there is no coda, and the crew's reading is the first. The Chronicle records the crossing, and the coda when there is one. There is no cutscene (section 11.3) and no end screen.

The expedition is planned as a round trip. After the crossing and the coda the crew still has to come home.

The campaign then continues as open play, with every Site, route and crew still active, and the flight home is its first business. Nothing further is promised.

## 7. How the systems fit together

HELIOPAUSE has no system with private rules. Every system here is a behavior of one of the five nouns and reaches the player through the four places (sections 2.3 and 2.5). This section also defines throughput (section 7.4) and states the contracts that later documents must keep.

### 7.1 The systems map by noun

| Noun | Systems that belong to it | Takes in | Gives out |
|---|---|---|---|
| **Article** | Families, blocks and serial numbers; the Margin Sheet; the generated Console; wear and teardown; life support | Opened families, bands from Heritage, workforce time | A vehicle with one Margin Sheet and one Console; traces, measurements and teardown evidence |
| **Procedure** | Checklists, guidance, pad flows, routes, standing orders, Watch Bills; Commit Gates; certification | An Article block, a draft flown or written, the Atlas and its forecasts | Flights and routes on the Manifest, Attention Points, a free seat |
| **Site** | Stores, throughput, queue and workforce; launch complexes, tracking stations, depots, shipyards, colonies | Article definitions, pad flows, deliveries by route, people by transport, kept or missed Commitments | Workforce time, built and turned-around Articles, flight rate, stores for departing vehicles |
| **Crew** | Service records, qualifications and training; lifetime dose budgets; careers | Training time, flights, dose | Seats the player can take, people for Consoles and Site commands |
| **Record** | Heritage with its Envelopes, the Atlas with its forecasts, the Chronicle, Inquiries; the Why trace | Traces from every test and flight, probe and observatory measurements, teardowns | Narrower bands, wider Envelopes, forecasts, Study prerequisites, named causes |

A Site is a place where Articles are put to work. Its own fixed works are part of the Site, everything built there or delivered to it is an Article, and a starship is an Article that carries a Site (section 2.3).

The worlds, their weather and the Sun are the stage, not a sixth noun. What the agency knows of them is the Atlas, and forecasts come from the Atlas, with bands.

Studies and Commitments are not nouns either. A Study is work, paid in workforce time, that opens a family or a technology within one (section 6.7). A Commitment is a dated goal on the Manifest (section 7.4).

Only the Record is progress: what the agency knows and has proven, which cannot be lost. Workforce, Sites, built Articles, stores and Crew qualifications are capacity: what the agency has, which can be lost and rebuilt. A later document must not call capacity progress.

### 7.2 The four flows

Four things move between the systems. A later document must not add a fifth, such as a currency or a points total (section 2.2).

| Flow | Starts as | Passes through | Ends as |
|---|---|---|---|
| Knowledge | Stand tests, flights, teardowns, probes | Heritage and the Atlas | Narrower bands on the Line, then thinner margins on the Margin Sheet, then payload |
| Time | Workforce and throughput at each Site | Queues and Commitments on the Manifest | Windows met or missed, and a workforce that grows or shrinks |
| Mass and energy | Propellant, power, heat and consumables | Each Article's Margin Sheet and each Site's stores, joined by routes | A vehicle that can depart, and a Site that lasts until the next delivery |
| People | Crew who join and train | Qualifications, flights and lifetime dose, in service records | A career at a Console or in command of a Site |

Knowledge pays for the rest. A delegated or waived flight runs only where the worst case inside the band still clears every limit on the Margin Sheet (sections 5.11 and 7.3). A narrower band is therefore a thinner margin, and a thinner margin on the same vehicle is payload.

The flows cross. A weather satellite narrows the launch forecast, fewer pad flows scrub, a published date is kept and the Earth-side workforce grows. A later document must not replace those steps with a direct bonus.

### 7.3 The delegation contract

The contract is collected here, and everything that runs unattended must meet every item that applies to it. "Flight" below covers any Procedure run for real, from a stand firing to a colony's supply route.

1. **Same physics.** An unattended flight runs under the same equations and the same draws as a watched one (simulation foundations, section 4.4). There is no second rulebook and no success percentage. Item 2 is the only shortcut.
2. **No failure is ever taken from a table.** A delegated flight inside its Envelope may be advanced from a table built from full runs, for propellant, wear and loads. The table adds use and load to each unit's own totals. Whether a unit reaches one of its hidden limits is decided by its own accumulated use and load, and any flight that would come within 10 percent of a hidden limit is run in full. So is any flight that could come near a gate limit or a caution, or that meets lightning, debris or a storm. No random failure rate is ever applied (simulation foundations, section 4.4). A flight is advanced from the table only when it repeats conditions the Record already knows, so its data would narrow no band by more than about 1 percent of the band's width, which is the simulation team's starting value. A new unit's first firing or flight is always run in full, and so is any flight the player flies or supervises, which is decided at its Commit. Looking changes nothing: if the player opens a flight that is being advanced from the table, the game shows it in full, the figures they read there are the campaign's, and the campaign keeps the table's figures exactly. Taking over is a command. The flight continues from exactly what was on the screen and runs in full from then on, so its propellant use, wear and loads may end up to 5 percent from the table's, and 1 percent on average. A flight advanced from the table records its totals. The game does not say which way a flight was computed, and knowing it gives no advantage.
3. **Same pay.** An unattended flight costs the same workforce time and wear as one flown from the seat, and its data counts the same in the Record. The rewind rule covers it the same way (section 5.9).
4. **Certified.** A Procedure is certified on an Article block for an Envelope. A real flight certifies it when the flight succeeded and reality was no worse than the bad edge of the band on any quantity a limit depends on (section 5.11), whoever or whatever flew it. A limit there means every gate limit and every limit on the Margin Sheet. A lucky escape does not certify, and neither does a rehearsal or a flight that passed a gate on an override. A Procedure is certified as flown: a change to what it does must be flown before it runs on the program's authority, and a supervised flight counts.
5. **What an Envelope records.** An Envelope is stored in the Record, under Heritage, and belongs to an Article block or to a Procedure on an Article block. A Procedure's Envelope records the Article block, whether a crew was aboard, and every condition its bands depend on. For a launch these are the mass range flown, the Site and the weather range. The Record document lists them for each kind of Procedure. One clean flight records a narrow Envelope. It widens only by demonstration: clean flights in new conditions.
6. **Delegated.** A delegated flight is a certified Procedure running inside its Envelope on the program's authority: the Manifest schedules it and the player does not Commit each time. A delegated Procedure on a schedule between two Sites is a route.
7. **Waiver.** Outside the Envelope, if the worst case inside the wider band still clears every limit on the Margin Sheet, the program raises a waiver. Signing it is a Commit. The flight then runs unattended, and a clean waived flight widens the Envelope. A waiver can never override a limit that the worst case does not clear. A new block is outside the Envelope: it flies on a waiver if the worst case inside its wider bands still clears every limit on the Margin Sheet, and otherwise its next flight is a first. No waiver is offered for the first flight of a Procedure with a crew aboard.
8. **First.** A first is any test or flight that no certified Procedure covers, even with a waiver. The first flight of a Procedure with a crew aboard is always a first. A flight inside the Envelope whose worst case no longer clears every limit on the Margin Sheet is also a first: the Manifest holds it and raises an alert. A first runs only on the player's own Commit, and the program will not schedule one as routine. The player may fly it, supervise it, or let it run on its Procedures, which is the only choice beyond light-time reach, as with the Long Shot (section 6.10).
9. **One seat.** The player can fly one thing at a time, and everything else runs on Procedures (section 5.12). Nothing forbids two firsts from overlapping: the Manifest marks the overlap, and the one the player is not flying runs on its Procedures, unprotected by any Envelope. Two emergencies at once do not suspend the rule: the other crew runs its own emergency Procedures, moving between seats is a Pull-Back of a few seconds, and the game never pauses one emergency for another.
10. **Named deviations.** When an unattended flight departs from its prediction, the cause is physical and of five kinds: a named design's design truth, a named serial number's wear or hardware truth, a named Crew member's fixed tolerance, the environment (weather, space weather or debris), or conditions off the Envelope (section 5.6). It is never an unnamed roll, and the Why trace works exactly as on a watched flight (section 5.10).
11. **The alert.** If an unattended flight shows that it is heading for a failure, a broken limit or a missed target, the clock is out of warp by then and an Attention Point raises an alert. What shows it is what a watched flight would show on the vehicle's own instruments: a caution, a no-go at a Commit Gate, or a trace leaving its band, which holds the whole trace on 99 percent of healthy flights (section 5.5). The alert never comes from hardware truth that no instrument has shown, and a failure with no warning sign is alerted when it is first detected, which is usually when it happens. The simulation computes an unattended flight ahead of the clock, and that foresight is used only to stop the clock at the right moment, never earlier. The test is the same for every flight, good or bad, so the stop itself gives nothing away. About one healthy flight in a hundred therefore stops the clock for nothing (section 14.2). A flight advanced from a table (item 2) is the one exception. A table holds totals and gate readings and no traces, so that flight is tested on those alone. Item 2 lets a table be used only where nothing is near a limit, so any stop this skips would have been a false alarm. If the player opens such a flight and a trace is found outside its band, the trace is marked wherever it is drawn, live or from the Record. Nothing is stored, nothing is alerted and the clock does not stop. A report from an uncrewed vehicle reaches a Console at the speed of light, with its age (section 8.2). A crew's first caution reaches the player at once, because the seat is aboard (section 5.13), with time to act wherever physics allows it, and no crew is lost unannounced (section 5.12). The Watch Bill (section 5.14) cannot silence the three stops the simulation team fixes for crewed vehicles: predicted impact, the onset of a storm that brings dose, and newly detected failures.
12. **Taking over.** A flight nobody has opened shows its plan and the words "on plan" on the Manifest until it ends or an alert stops the clock, however it was computed. For a distant vehicle with no crew aboard, the entry also shows the age of the last report. The player can inspect any unattended flight at any moment and take it over. Taking over means Take the Seat on a crewed vehicle (section 5.13), or a Console with the real light-time delay on an uncrewed one. If a Commit Gate's limit is broken and the player is not there, does not act in time, or is kept from acting by light-time, the limits stand and the Procedure's own no-go branch runs (section 5.7). This covers the Long Shot.

### 7.4 Workforce and Commitments

There is no money (section 2.2). The scarce things are the calendar, Site throughput, workforce time and Crew careers.

- **Every Site has a workforce and a throughput.** The workforce is the labor the Site can spend each day. Throughput is the rate at which the Site's facilities pass work, such as vehicles through a pad. The queue is the order of that work.
- **All work at a Site is paid for in workforce time:** design Studies, builds, integration, tests, turnaround and training.
- **Nothing is bought and nothing is banked.** Unused workforce time is gone. What carries forward is capacity and the Record (section 7.1).
- **A Commitment is a goal with a date that the player publishes.** Publishing is a Commit: a prediction about a date, made in public.
- **Kept Commitments grow the Earth-side workforce, and missed ones shrink it toward a floor.** The floor must leave enough workforce for the agency to recover, so a campaign can stall but cannot be lost. A campaign that publishes nothing should keep its workforce and not grow it. How much a kept Commitment earns, and how risk or novelty is measured, is open for the Sites, logistics and Manifest document (section 14.4). The pace Rule (section 8.1) sets how generous the workforce is.
- **Off-world, a Site's workforce is the people living there,** bounded by its life support. They arrive by transport (section 7.10).
- **The Bench shows the work a design will cost.** Before the player Commits to a build, the Bench must show the workforce time the design takes to build and to turn around. What each kind of work costs, and what in an Article drives it, is open for the Articles and the Sites documents (section 14.4).
- **Reuse pays in flight rate per unit of work.** A build is replaced by a turnaround, so the same workforce flies more often. No single task gets shorter.

### 7.5 Reconnaissance and infrastructure

There are no science points. Probes and infrastructure pay off in what the agency knows: narrower bands, longer warnings and better coverage.

Reconnaissance narrows the Atlas's estimate of each world's gravity, air, terrain, soil and radiation. Each kind of mission measures particular quantities (`docs/simulation/`). The Simulator rehearses on the Atlas and the real flight meets the world, so a landing planned on a thin Atlas has wide bands and needs fat margins. Robots go first for that reason (section 6.3).

Infrastructure improves what the agency knows from day to day, which is why the player launches it.

- Relay satellites give coverage: when a vehicle can be heard and commanded.
- Weather satellites improve launch forecasts.
- Solar observatories lengthen storm warnings.
- Navigation satellites tighten position estimates, while the navigation errors Rule is on (section 8.1).

The campaign document decides which of these ship in release 1 (section 11.2).

### 7.6 Crew

Crew are named people (sections 2.3 and 9.4).

- **Presence.** Seats exist only where crews are, so only where a crew is can the player act without light-time delay: aboard their vehicle, or from their Console on an uncrewed vehicle close by (section 5.13). The player acts there through a named Crew member, and if that person is lost the program goes on.
- **Judgment on board.** A crew carries out its Procedures and standing orders on the spot. Nothing waits for a signal from Earth.
- **Qualifications.** They are earned in flight and in Simulator sessions scheduled as training, and training takes workforce time and calendar days (section 5.8). A seat on a flight should require the qualification for that Article and Procedure. No qualification changes the physics. Qualifications and service records belong to Crew, and the Chronicle refers to them.
- **Joining.** How people join the Crew, and how many, is for the Crew document (section 7.12).
- **Dose.** Every Crew member has a lifetime dose budget. The Margin Sheet shows what a flight will spend of it before Commit, and anyone who reaches the budget is not assigned to another flight.
- **Careers.** A flying career ends at the Console or in command of a Site. A veteran there widens no Envelope (section 7.3).
- **Loss.** When a Crew member dies, an Inquiry opens. The Crew and Record documents should apply four defaults. The Article blocks involved are grounded for crewed flight until the Inquiry closes. It closes when the player accepts a finding and Commits to a corrective action: a design change (a new block), a Procedure change, or a signed statement that the cause is understood and accepted. Crews already flying a grounded block continue, and the player is alerted. Uncrewed flights continue at the player's discretion.

### 7.7 Life support intent

Consumables are a clock on the Margin Sheet: when the crew's air, water or food runs out, against the planned end of the flight.

Closure of the loop is a progression axis from hours to decades. Closed loops arrive with the ships and colonies of Era IV, and an Era V starship goes years without resupply (sections 6.5 and 6.6).

Life support is planned at the Bench and reported by exception: the player sizes it once and hears of it again only when its clock leaves its band. Nobody swaps filters by hand, and a later document must not add a servicing task for the player.

### 7.8 Space weather intent

The Sun is the campaign's season, on an eleven-year cycle. Storms and low-orbit drag follow it.

- The cycle follows the real record while one exists and is generated from the campaign seed afterward. Individual storms are always generated from the campaign seed, at rates that fit the cycle, so nobody can look up a storm's date. An option chosen when the campaign is created generates the whole Sun from the seed (sections 6.8 and 8.1).
- Forecasts come from the Atlas, carry honest uncertainty shown as a band, and improve with the player's own solar observatories.
- Storms are named causes of three effects: drag, radio blackouts and dose. Each appears by name in Why traces and in alerts, and the Watch Bill cannot silence the onset of a storm that brings dose for a crewed vehicle (section 7.3).
- A campaign's storms never change. A rewind meets the same storm at the same time (section 5.9), and the Simulator does not reveal it in advance (section 5.8).

### 7.9 Launch-complex logistics

A pad flow is a Procedure, a launch complex is a Site, and turnaround is throughput. A pad flow is therefore written, rehearsed, certified and handed over like a flight.

The complex is tuned like a machine whose output is flight rate. The Manifest shows where each vehicle waits in the queue. The player raises the rate in four ways: edit the pad flow, revise the Article block so that it turns around with less work, add capacity such as a second pad, or grow the workforce (section 7.4). There is no separate logistics interface.

The player founds or expands a Site on the Manifest by setting its parameters, and the work is paid in workforce time. An orbital shipyard is the same kind of Site in orbit. Its assembly flow is a Procedure that joins delivered Articles into a larger Article (section 2.3), and its throughput is set by its workforce, its stores and the routes that feed it.

### 7.10 Colonies

A colony is a Site whose workforce is the people living there (section 7.4). Its named Crew are its commander and specialists. Everyone else is headcount with needs and jobs (section 11.4).

- Life support bounds the population, and people arrive by transport. To grow a colony, the player adds life-support capacity first.
- A colony built correctly is stable: its stores, capacity and routes balance, and it asks for nothing. The Era IV capstone tests this (section 6.5).
- It needs attention only for expansion or a named event, such as a missed window or a storm. Each raises an alert that names its cause.

### 7.11 Sharing and mods

From release 1, Articles, Procedures, Scenarios and replays are shareable files.

In a campaign, an imported Article or Procedure arrives as a design with no Heritage in the player's agency. A blueprint is not experience. An imported Article needs its families open, starts with wide bands, and takes this campaign's design truth and hardware truth. An imported Procedure is uncertified until it is flown here. A reference design imports the same way, and importing one is Help (sections 8.1 and 11.2).

Families and bodies are data, so the game is moddable by construction. A mod may add families and bodies. It may not change Laws in a campaign that claims to be standard (section 8.1). A mod that needs a sixth noun or a fifth place is outside what the game supports.

### 7.12 Which later document details what

| Later document | What it details |
|---|---|
| Articles and the Bench | Family rules, blocks, serial numbers and assemblies, Margin Sheet lines and their limits, which controls and readings each Article has, what in a design drives its workforce cost, wear and teardown, life support sizing |
| The Procedure language and the Console | Both views of the language, Commit Gates, certification, waivers and firsts, what raises an alert, taking over, which Consoles command which vehicles, routes, Watch Bills |
| Sites, logistics and the Manifest | Stores, throughput and queues, workforce, Commitments and what they earn, launch complexes, fleet tools, depots, shipyards, colonies |
| Crew | How people join, qualifications and training, dose budgets, careers, loss and grounding |
| The Record | Heritage with its Envelopes and the conditions each kind of Procedure records, how bands narrow, how probe data updates the Atlas, forecasts, what closes an Inquiry, the Chronicle |
| Teaching and assists | Help, the paths over the three walls, hints, Checkrides |
| Interface | The four places, the Pull-Back and its trajectory planner, the Line, alerts by exception, Console layout, Run Ahead and the clock, the accessibility floor and input |
| Art direction | Sky, plumes, reentry, terrain and hardware |
| Audio direction | Sound, the radio loop and callouts |
| The campaign by era | Families, Sites, Studies and capstones per era, Scenarios, reference vehicles, Free Flight, the four Rules, the list of bodies and their level of detail in each release |
| The production plan | Build order, evidence, the feel-review budget |

## 8. Realism and accessibility

HELIOPAUSE has no difficulty level. The physics is the same for every player. What varies is how much of the work you do yourself, and four Rules chosen per campaign.

### 8.1 The three lists (Laws, Help, Rules)

Every realism or assistance decision sits in exactly one of three lists, and a later document must not move it. Pause (below) and the settings of section 8.7 are outside the lists, because they change neither the simulation nor who does the work. The choice of how the Sun is generated is outside them too, because it is made once, with the campaign seed (below).

**Laws never change.** They hold in every campaign and Scenario, in Free Flight and in the Simulator. No Help or Rule touches one.

| Law | What it means in play |
|---|---|
| True scale | Every body and distance is full size, so orbit costs its real price. |
| Gravity and orbital motion | Gravity is always the sum of the Sun, the planets and the moons. Every vehicle is on a trajectory at all times, watched or not, and a long transfer is planned and then corrected on the way (section 5.3). |
| The rocket equation | Mass and propellant decide how far a vehicle goes, and propellant is never free. |
| Atmosphere | Air resists the way up, brakes the way down and carries weather. |
| Heating and loads | A structure asked for more heat or force than it can take breaks. |
| Power and heat limits | Every watt has a source, and its waste heat has to leave. |
| People need air and water | Crew consumables are a clock that never stops. |
| Radiation | Dose builds up in crews and electronics with place and solar activity. |
| Light-time delay | Commands and reports travel at the speed of light between a vehicle and the Console that commands it (section 8.2). |
| One clock | A campaign has one calendar, and time spent on one thing passes for everything. A rehearsal runs on a copy, so the calendar waits while the player is in the Simulator (section 5.8). |

**Help changes the work and never the outcome** (section 2.6). With any Help on or off, the same inputs give the same flight, within the warp tolerances of simulation foundations, section 4.3. Each item is set on its own, down to one instrument, axis or phase, at any time. There is no penalty: a flight flown with Help writes to the Record and certifies on the same terms as one flown without (section 5.11).

| Help | What it does |
|---|---|
| Copilot | Flies any axis or phase you hand it by visibly moving the real controls. |
| Reference Procedures | A conservative shipped Procedure for every hard maneuver, borrowed for any flight. |
| Reference vehicles | A finished Article from the reference vehicle library (section 11.2), imported in a campaign once its families are open. It arrives with no Heritage, so its bands start wide (section 7.11). |
| Guided steps | The teaching of section 8.4. Each step shows the control, the reason and the effect, and a Checkride turns the steps off for one idea. |
| Plain, Working or Raw wording | The same reading as a sentence, a gauge or full data, chosen per instrument. |
| Flight-controller hints | Radio callouts that go from a question to a cue to a demonstration. |
| The Simulator | Free, unlimited rehearsal on what the agency believes (section 5.8). |
| A slow clock | Down to a quarter speed, in the Simulator and in real flights. The whole campaign slows together, so the one-clock Law holds. |
| Checkrides | A practical test that removes the teaching for one idea and grants nothing (section 8.6). |

Pause is always available and is not Help. While paused the player can look at anything and move between places, and controls act only when the clock runs (section 5.14).

**Rules are chosen when a campaign starts.** Each has a default, so starting a campaign needs no choice. They may be changed during it, and the Chronicle notes each change.

| Rule | Campaign default | What it changes |
|---|---|---|
| Permanence | Off | Off: the player may rewind a real test or flight to any of its Commit Gates still kept, and may keep and load ordinary saves. On: one continuous save and no rewind (section 5.9). |
| Hardware surprises | On | Off: every design performs as calculated and every unit is exactly as designed, with no hidden flaws and no unit-to-unit spread. Every limit sits at its typical value. Wear remains, because wear is physics, and exceeding a limit still breaks hardware. The hardware part of every band then shrinks to nothing, so a static fire has almost nothing left to teach, and gaps come only from weather, navigation and what the agency does not know about other worlds. |
| Navigation errors | On | Off: every vehicle's estimate of its position and velocity equals the truth (`docs/simulation/`). That changes where a vehicle goes, so it is a Rule and not Help. Corrections then shrink to burn errors and to the difference between the Atlas and the world. |
| Pace | Standard | How generous the workforce is (section 7.4). Transfer times and windows do not move. |

A change to a Rule applies from that moment to every unit and flight.

- Design truth and hardware truth are drawn under either setting of hardware surprises (section 5.6). While the Rule is off they are not applied, and they apply again when it is turned back on. A unit that passed its hidden limit while the Rule was off does not break at the moment the Rule returns (`docs/simulation/`, document 10). Tests and flights made while it is off teach the Record nothing about hardware.
- When hardware surprises or navigation errors is turned on, certifications stand, bands are recomputed for the new setting, and the player is told if a margin has gone negative.
- Turning Permanence off opens no rewind or save from before the change.

Whether the whole Sun is generated from the campaign seed (section 6.8) is chosen with the seed when the campaign is created. It is off by default, cannot be changed afterward and is not a Rule.

### 8.2 Why light-time delay is a Law

Even RemoteTech, the Kerbal Space Program mod that models signal delay, offers the delay as a toggle. HELIOPAUSE does not, for three reasons. It is physics (pillar 2). Losing live conversation is a protection Era IV removes (section 6.5). And it is why crews go: an uncrewed vehicle far from every Console runs its Procedures or nothing, and a Console stands only on Earth and where a crew is (section 5.13).

The Law holds everywhere.

- Taking over a flight means Take the Seat on a crewed vehicle, or a Console with the real delay on an uncrewed one.
- The delay is the light time between a vehicle and the Console that commands it. What can still be done across it depends on the round trip (section 5.13).
- A Console shows a distant vehicle's state as last received, with its age. So do the orbit and Solar System views (section 9.5).
- A failure on a distant vehicle with no crew aboard is reported no sooner than its signal could arrive (section 5.10).
- The game does not police what the player themselves knows.

A player who never wanted to program meets the delay when the Long Shot passes Jupiter on standing orders, and again at Mars, where it is 3 to 22 minutes one way (appendix C.3). Three things keep that from becoming a wall.

- **Reference Procedures.** Every hard maneuver beyond light-time reach ships with one. The player chooses it, keeps or changes the gate limits it arrives with (section 5.7), and reads the result.
- **Procedures as sentences.** Standing orders read as sentences and are edited in place. The code view is the same Procedure (section 2.3).
- **Take the Seat.** On a crewed vehicle you act through a Crew member who is aboard, so nothing delays the controls. A crewed Mars landing can be flown by hand.

A player who never opens the code view must be able to finish every era, and release 1 must prove it on the Long Shot. The evidence is a real player who does it (sections 10.3 and 11.7).

### 8.3 The assists in detail

**The Copilot** is your hands. You hand it an axis or a phase and take it back with one action. It flies to the plan by moving the stick, throttle and switches on your Console, and it says what each input is for, so watching it is the lesson. It has no controls you lack and carries no extra reserves: every correction it makes burns real propellant. It works only at the Console or seat you are using, and it shares your light-time delay, so beyond light-time reach it cannot stand in for a Procedure on an uncrewed vehicle (section 5.13). When you leave, the vehicle runs on its Procedure, and you are told first if it has none.

**Reference Procedures.** A reference Procedure holds larger reserves than a tuned one, and the vehicle pays for them in real propellant, shown on the Margin Sheet before Commit. Only shipped reference Procedures pay that price. An edited copy is the player's own, and once it is certified by flight it carries whatever margins the player gave it. To run delegated, the worst case inside its bands must still clear every limit on the Margin Sheet (section 5.11).

**Reference vehicles.** A reference vehicle (section 11.2) can be imported once its families are open, then changed at the Bench like any design. It arrives with no Heritage, so its bands start wide and it has to be tested (section 7.11).

**Corrections.** A newcomer is never asked to do the sums. The planner solves a correction on request (section 5.3). Within light-time reach the Copilot flies it, and beyond that the reference Procedure for the transfer carries its correction burns.

**Hints.** A hint is a captioned radio callout, templated from a simulation fact such as a trace leaving its band, so each can be checked (section 10.1). On a first ascent the question is "Your high point is climbing. What is your low point doing?" The cue is the Pull-Back marking the part of the orbit still inside the atmosphere. The demonstration is the Copilot offering to pitch toward the horizon. A hint stops as soon as you act and never moves a control unless you accept the demonstration. A hint travels on the radio loop like any callout (section 9.6). It does not arrive during the reentry blackout, and far from Earth it arrives late by the light time. In those phases the Help is what is aboard or done beforehand: the Copilot, the wording of each instrument, and rehearsal in the Simulator.

### 8.4 How the game teaches

Teaching must happen inside the campaign, on the agency's own Articles and in the same four places. A separate tutorial with its own rules would break pillar 1.

The default order for every idea is feel it, then see it, then number it. For an engine that means the sound and the plume, then the trace against the Line, then a burn time with its band. The order sets defaults and is never a gate on experts: any instrument can be set to Raw from the first minute.

Five points bind the teaching and assists document (section 7.12):

- The first static fire must happen within five minutes of starting a campaign, on the supplied engine (section 3.3). Starting a campaign needs no choice: the Rules and the launch site have defaults (sections 8.1 and 9.1).
- The first explained failure within fifteen minutes is a target. The game earns it by inviting the player to find where that engine breaks, straight after the first successful firing. The failure must not be scripted: pushing an engine past a limit breaks it under either setting of hardware surprises.
- Every guided step must show the control to use, one sentence saying why, and the effect on the world itself as it happens.
- A newcomer's first complete flight and first hand-over must come inside the first two hours (section 3.3).
- The first time a glossary term appears in guided play, one plain sentence beside it says what it means, and the player can recall that sentence wherever the term appears.

### 8.5 The path over each wall

Each path over a wall (section 3.4) is built from the Help above and ordinary instruments, so no wall gets a private mechanic. Each can be rehearsed, and flown, with a slow clock. None counts as working until real newcomers have crossed it (section 10.3).

**First orbit (Era I).** Ascent guidance has three levels. In "show me", the Copilot flies the whole ascent while you make the Call and decide go or no-go at each Commit Gate. In "fly with me", you fly one axis or phase and the Copilot flies the rest. In "I fly", you fly by hand against the Line. At every level the Pull-Back shows the far side of the orbit rise as the engine burns. The launcher can be the player's own or a reference launcher, imported and then changed at the Bench (section 11.2). Orbit is available from the first minute as a Scenario with the Copilot. In the campaign it is not promised in the first two hours, and the first orbit is uncrewed, so the three levels are used from a Console (section 3.3).

**Landing on another world and coming back (Era II).** The Line draws the predicted descent with its band. Reference Procedures exist for the descent and the return. A failed descent can be replayed from its Last Good Moment as a rehearsal (section 5.10). The three levels of the ascent ("show me", "fly with me", "I fly") apply to the descent too. The Era I reentry teaches reading a descent against its Line. Powered descent is new in Era II and is taught there, first in the Simulator.

**Rendezvous and docking (Era II).** A relative-motion display puts the target at the center and draws where you will drift, with its band. Copilot by axis holds attitude while you translate, then you swap. The approach is staged into Commit Gates at decreasing range, each with a closing-speed limit set beforehand.

The docking path is a list of parts, not yet a design. Docking is the steepest wall, so its path must get its own design in the teaching and assists document, and an early prototype as the second milestone after the slice (section 12.7).

### 8.6 Checkrides

A Checkride is a short practical test attached to a taught idea, available from the first minute. It runs in the Simulator, so it is free like any rehearsal (section 5.8). Pass it and the guided steps for that idea stop appearing. It removes teaching and grants nothing: it does not narrow a band, widen an Envelope, certify a Procedure or achieve a capstone. Capability in a campaign still comes only from real tests and flights.

A veteran who wants to skip an era starts from a reference bookmark (section 6.9).

### 8.7 Accessibility floor and input

The floor ships on launch day of release 1, and every later release must keep it. These settings sit outside the three lists: they change presentation and input, never the simulation.

| Floor item | Requirement |
|---|---|
| Color-independent instruments | Nothing carries meaning by color alone. Predicted trace, live trace and band differ in line style and pattern. |
| Scalable text | All text scales, and generated Consoles lay themselves out again at each size. |
| High contrast | Every instrument and screen has a high-contrast presentation. |
| Full remapping | Every action on every supported device can be rebound. |
| One-handed options | No action needs two inputs held together: a guard is lifted, then the switch is thrown. Every phase must be completable one-handed, with the Copilot on the other axes. |
| Reduced flash | Limits sudden changes of brightness on screen. It limits the display, not the light in the simulation (section 9.5). |
| Reduced motion | The Pull-Back and other large camera moves can be shown as a short fade. |
| Captions on every radio callout | Every callout is captioned with its speaker. Captions are on by default and can never be unavailable: callouts are templated text before they are voice (section 9.6). |

Beyond the floor, the game should offer narration for the Bench, the Manifest and the Record, and control over sound clutter. Pause and the slow clock (section 8.1) serve a player who needs more time, and the answer at an open Commit Gate may be chosen while paused (section 5.14).

Consoles are generated from Articles, so these are requirements on the generator and must hold for every vehicle a player can design.

Mouse and keyboard, and gamepad, come first, and the campaign must be completable on either alone. Sticks, throttles and head tracking are supported, and every control on a generated Console must be bindable to a stick or throttle input. VR is not a launch promise (section 11.5).

### 8.8 Session shape and campaign length

A thirty-minute session must finish one thing and leave something permanent in the Record (section 5.1): a test series, a short flight or a pass over the Manifest. The campaign document must name, for each era, what such a session can finish.

The game can be stopped at any moment, mid-flight included, and resumed in the same state (`docs/simulation/`), under either setting of Permanence. Loading an earlier save has the same consequence for the Record as a rewind, and needs Permanence off (section 5.9).

No flight is shortened to fit a session. Run Ahead carries a stretch that needs no decision to the next Attention Point (section 5.14), and a delegated flight runs without you.

All time figures are reconciled here, in real time at the desk.

| What | Real time | Status |
|---|---|---|
| A flight, rehearsal included (section 5.1) | Ten to forty minutes | Design range |
| A true-scale ascent to orbit | About nine minutes | A real figure (appendix C.7) |
| A newcomer's first complete flight, with Help | About 45 minutes | Target. It includes the teaching. The slice's pass line is one hour (section 12.3). |
| A session that finishes one thing | Thirty minutes | Requirement |
| First static fire in a campaign | Within five minutes | Requirement (section 8.4) |
| First explained failure | Within fifteen minutes | Target (section 8.4) |
| First complete flight and first hand-over | Within two hours | Requirement (section 8.4) |
| First orbit in a campaign, for an assisted newcomer | About five hours | Target (section 3.3) |
| One era on a first play | 25 to 40 hours | Target |
| The whole arc of five eras | About 150 hours | Target |

The figures assume the normal clock rate. The slow clock is meant for chosen phases, and the production plan must say how time added by it is counted at gate 2 (section 12.3).

Targets are not measurements. Only sessions with real players can confirm them (section 10.3).

## 9. World, tone and presentation

This section fixes the setting, the voice, the sources of warmth, and the look and sound. The art direction, audio direction and Record documents (section 7.12) must agree with it.

### 9.1 Setting and identity

The setting is our Earth, our sky and our Solar System on the real calendar from 1 January 1951. In the game's world everything up to that date happened as in history, which is why the agency starts with Heritage on one small engine (section 3.3). From that date the history of spaceflight is unwritten, and every first is yours to make. The Almanac lists what came after in real history (section 6.8).

The player's agency is the only space program in the campaign world. There are no rivals.

The player is the program. There is no avatar and no persistent person. When the player takes a seat, they act through a named Crew member. If that person is lost, the program goes on (section 1.3).

| What is yours | Rule |
|---|---|
| The agency's name | The player chooses it, and the Chronicle is written under it. |
| The launch site | The player chooses it from a list of real locations at different latitudes. Latitude sets how much of Earth's rotation a launch gets for free and the lowest orbital inclination a launch can reach directly. The list has a recommended default, so starting a campaign needs no choice. The first playable slice has one fixed site (section 12). |
| Mission patches | Generated from the flight's own facts, such as its Article, destination and crew call signs. None is hand-drawn. |
| Names of Articles and serial numbers | The player names each Article they design and may name any serial number. |

Every name has a generated default, because pillar 1 rules out forms before routine actions (section 2.1). Section 9.7 says which real names the game may use.

### 9.2 Tone and humor

The voice is earnest, dry and warm.

| Quality | Rule |
|---|---|
| Earnest | The game never mocks the player, a Crew member or a failed machine. No slapstick, no mascot. |
| Dry | The text states the fact and stops. No exclamation marks, no superlatives, no jokes. Humor is understatement about a true fact. |
| Warm | The text names people and machines, and notices what they have been through. |

An explosion on the test stand is good news, because it is data, and the game says so with an engineer's understatement. A failure report must say what was recorded as well as what was lost.

Three samples of the voice, with placeholder names and values.

| Where | Sample |
|---|---|
| Flight-controller callout, engine lost on the stand | "Shutdown at eleven seconds. The engine is gone. All channels recorded. Good test." |
| Inquiry summary | "Engine serial 004 failed 11 seconds into its third static fire. The chamber wall burned through at the throat. Unknown beyond this point: the engine carried no wall-temperature sensor. Every channel it did carry was recorded." |
| Chronicle entry, printed under its date | "The Long Shot passed Jupiter today and now has the speed to leave the Sun. It has asked for nothing since launch." |

Callouts, Inquiries and Chronicle entries are templated from simulation facts (section 10.1), so the voice lives in which facts a template selects and where it stops.

The dryness is for hardware. When Crew are hurt or die, the text states the facts plainly, says "died" and not "lost", and attempts no humor.

### 9.3 Where affection comes from

There are no faces, so tenderness (section 1.4) has four other sources.

| Source | What carries it | Rule |
|---|---|---|
| Named Crew | Service records, call signs, voices on the radio loop | Never shown as a count: a list of who is aboard gives names or call signs. Colonists beyond the named Crew are headcount (section 11.4). |
| Machines with biographies | Each serial number's history of tests, flights, wear and teardowns (section 2.3) | The biography must be reachable wherever the unit appears. Hardware should look as used as its record says. |
| The Long Shot | One small probe that coasts outward for the rest of the campaign, heard from or silent (section 6.10) | It is the heart of the game. The Chronicle must report it in every era, so that the floodlights of Era V fall on a machine you have known for decades. |
| The Chronicle | The program's history, written as it happens | It uses the voice of section 9.2, dates every entry on the real calendar, and keeps what people and machines did after their service ends. |

### 9.4 Crews on screen

- The player is never shown, because there is no avatar (section 9.1).
- Crew aboard a vehicle or at work outside it are suited figures with the visor down. Each has a service record, a call sign and a voice on the radio loop (section 9.6).
- Flight controllers are names on Console positions and voices on the loop. They are never shown as figures.
- Colonists at work outside are suited figures. Nothing is shown inside.
- Crew names come from a generator that draws on many naming traditions and avoids the full names of real astronauts.
- No face is shown anywhere: not in a cockpit, not in a service record, not on a patch (section 10.1 gives the reason).
- The art direction document must say how one suited figure is told from another without a face.
- There are no cutscenes, performed scenes or walkable interiors (section 11.3).
- The death of a Crew member is reported on the loop and in the Record (section 7.6). No injury or death is shown. In the frame in which the person through whom the player acts can't act any more, the picture goes to that flight's Console on the ground. Afterward the Record lists what would have changed the outcome, as after every failure.

### 9.5 Visual direction and the meaning of "AAA"

The definition, which the executive producer is asked to confirm (section 14.1):

> "AAA" here means depth, trust and finish, plus light, plumes, sky and sound that make you want to do it again. It does not mean cinematics, faces or hand-made set pieces.

Spectacle is a first-slice priority, not polish for later (section 12).

Five things must look superb.

| Subject | What must be true |
|---|---|
| Sky and atmosphere | The real sky for the date and place, continuous from the pad through the limb to black, as the Pull-Back requires (section 2.5). |
| Engine plumes | Generated from the engine's definition and the air around it. Two engine designs have different plumes, and one engine's plume changes with altitude. |
| Reentry | The glow follows the simulated heating. It is never a canned effect. |
| Terrain under real light | Built from public science data (section 10.1), with the Sun at its true angle and strength: hard shadows on the Moon, dim light in the outer system. Areas no mission has mapped are labeled as unmapped (section 11.1). |
| Hardware with its instruments | Generated from the Article's definition. Its styling follows the technology in use, not the calendar. Every visible switch works (pillar 3). |

Three rules apply to all five.

- **The picture agrees with the simulation.** The world on screen shows the simulation's true state, even where an instrument, which shows an estimate, reads differently. This holds around the player's seat or Console, out to a round trip of about 0.3 seconds, which is about 45,000 km, and around Earth when no seat is taken. Everything farther is drawn as the agency's estimate. The orbit and Solar System views, and any view of a distant uncrewed vehicle, are instruments: they show the agency's estimate, with its band and its age (section 8.2).
- **Light is never a setting (pillar 2).** Light comes only from sources that exist in the simulation. The camera's exposure adapts, and lamps are real features of Articles. The reduced flash setting (section 8.7) limits the display, not the light.
- **The camera stays with the player.** The game never takes the view away to show an event. That includes every signature moment (section 1.5).

The bar is a reference set and a signature. The art direction document must fix a reference set for each subject, and a subject is done when the executive producer signs it off against that set. For generated subjects the review includes designs picked at random. Agents check that a picture is correct, not that it is good (section 10.3).

### 9.6 Audio direction

| Rule | What you hear |
|---|---|
| Sound arrives late at a distance | The delay is the real travel time. At the first static fire the light reaches you seconds before the sound. |
| The cabin carries structure-borne rumble | Inside a vehicle you hear what its structure carries: engines, pumps, thrusters and staging. |
| Vacuum is silent | An outside view in vacuum carries no sound from the vehicle. |
| The radio loop is the human presence | Flight controllers and crews speak on one loop. It is a simulated signal: it drops out in the reentry blackout and arrives late by the light time (section 8.2). |
| The score is sparse | Music should stay out while engines run and at Commit Gates. It must never warn of anything an instrument has not shown. |

Radio voices are a small set of distinct, openly synthetic voices. They are band-limited and never passed off as human actors (section 10.1). Each speaker has a call sign, and named Crew may be recognizable by ear. Voices speak call signs, positions, numbers and phrases from fixed lists. A name the player typed appears in the caption and in text, and is not spoken.

Every callout is templated text before it is voice, so every callout has a caption that names its speaker. Captions are on by default and can never be unavailable (section 8.7).

No flight-critical fact may be carried by sound alone (pillar 2).

The audio direction document must fix its own reference set, signed off as in section 9.5.

### 9.7 Real names

Real things appear as facts.

Barred as game content:

- nations, borders and flags
- agency and company names and insignia
- program names
- living people

Allowed:

- physical geography and place names
- official names of celestial bodies and surface features
- scientific eponyms, such as the Kármán line
- real dates

The Almanac, the validation page (section 10) and the credits may name historical missions, sources and dead historical figures as plain citations, never with logos.

Real dates do not extend to solar storms, which are always generated from the campaign seed (section 7.8).

Reference vehicles and reference Procedures carry the game's own names, even where their acceptance flights reproduce a real mission's figures (section 10.1).

## 10. Built by AI

HELIOPAUSE is designed and built entirely by AI agents under one human executive producer. The research found no public agent-built game near this scope (research digest R7). Section 11.3 owns the cut list, and the production plan owns hours and process.

### 10.1 Design rules

Each rule is a requirement on later documents. Facts about other games and projects come from research digest R7.

| Rule | What it requires | Reason |
|---|---|---|
| Systems over assets | Articles, Consoles and Sites are generated from parameters, and worlds come from public science data. A new Article family arrives as a definition and the outside reference it is checked against. A feature must not depend on a hand-made model, panel or level. | Several small agent-built games made all geometry, textures and sound in code, so no art pipeline could break. None is near this scope, and in-code sound at this quality is untested (research digest R7). |
| One data model | Every feature is data in the five nouns (section 2.3), with one way to do each thing. | In one agent-built game, human testers found about 100 bugs, many where an agent had fixed only one of several duplicated code paths. |
| The Procedure interface is the test harness | An agent plays through the interface the player uses, without rendering and with no private shortcut. The interface reaches the player's actions in all four places (section 2.3). Every release must be completed headlessly by an agent, from static fire to crossing, before it ships. That playthrough flies a modest fleet: the architecture team's estimate is about 1,200 powered flights in a weekly five-hour run, and the campaign document must keep every capstone reachable inside that budget (section 14.3). | The most-tested rules are the ones the player uses. |
| History is the oracle | Where a real mission exists, an Article family, a reference Procedure or a body that a reference Procedure visits ships with an acceptance flight that reproduces its published figures. A body that no reference Procedure visits is checked against published orbit and physical data, without a flight (section 11.7). Where none exists (families labeled studied or speculative, places nobody has visited), the reference is the published study or science data, checked by an independent team (section 10.2), and the technology status label tells the player which kind of evidence stands behind it. Tolerances belong to `docs/simulation/`. | Agents do their best work against a known-good outside reference. The author of an agent-built C compiler credited its tests and a reference compiler. |
| The library is the regression suite | Each reference vehicle and Scenario (section 11.2) carries its expected result, and agents fly them again whenever the game changes. | The pilot's way in doubles as testing. |
| No live language model in the shipped game | Why traces, Inquiry summaries, hints, radio callouts and Chronicle entries are templated from simulation facts, so an agent can check every sentence against those facts. | A sentence written live by a model cannot be checked before the player reads it. |
| No faces or performances | No faces, cutscenes or acted characters. Voices are radio callouts and openly synthetic (sections 9.4 and 9.6). | The research judged this the work agents do worst and players punish hardest. Arc Raiders re-recorded some AI voice lines with actors after player criticism. |

### 10.2 The traps of self-testing

An all-AI team tests its own work. Three traps follow, and each gets a rule.

1. **Agents cannot be newcomers.** Every agent already knows orbital mechanics, so an agent reaching orbit shows nothing about whether a person can learn to. No agent run counts as evidence of teaching.
2. **An author's tests share the author's mistakes.** A test written by the agents who wrote a system carries the same misconception, and passes. The expected result of every test of the simulation must therefore come from outside its authors: from the references the fourth design rule names (section 10.1), from other public science data, or from an independent team's own figures. An independent team means agents who did not write the system under test and who work from published sources. Outside data is preferred, because agents built on the same model can share a mistake. A feature with no outside reference must say so (section 2.6).
3. **Green tests can hide a dull game.** The compiler's author warned that "it is easy to see tests pass and assume the job is done". The research found no case of agents judging fun, and human notes were the only fix it saw work. Headless completion is required for a release and is never enough (section 11.7).

### 10.3 Three kinds of evidence

The three kinds are never confused. A later document must say which kind supports each claim.

| Evidence | Who gives it | What it settles | What it cannot settle |
|---|---|---|---|
| Correctness | Agents | The game does what the design and the outside references say: acceptance flights, headless completion, the regression suite, each Why trace checked against the event log, and automated runs of the rendered interface on each main input device and at each text size, which check that every control can be read and reached. | Whether the game is enjoyable or learnable. |
| Feel | The executive producer | Whether each moment on the feel list (section 10.4) is worth doing again. | Whether a first-time player can learn it. |
| Teaching | Real newcomers | Whether first-time players learn the game and get over the three walls (sections 3.4 and 8.5). | Whether the numbers are right. |

A release needs all three (section 11.7), and the slice's stop rules use the same split (section 12.1). A studio with no human staff has no default source of newcomers, so the production plan must name where they come from, how their sessions are observed and the targets each release must meet (section 11.7).

### 10.4 The feel list

The feel list is a fixed list of about ten moments per release that the executive producer plays. The creative director proposes each release's list from the signature moments in section 1.5 and the flights worth flying by hand in sections 6.2 to 6.6, and the executive producer approves it. The executive producer's hours are the scarcest resource in the project, and the production plan must budget them. Section 2.6 makes every feature that needs feel review name the moment that covers it.

- **Fixed.** The list is approved before the release is built. A moment added later should replace one.
- **Playable at once.** Each moment should be reachable as a Scenario, so a review begins at the guarded switch and not an hour before it.
- **Numbers first.** Where a moment has a physical measure, such as how long the sound of a static fire takes to arrive, agents must meet the number before the review.
- **One verdict.** Either "I want to do that again", or a note in the executive producer's own words, such as "the switch has no weight". Agents act on the note and the moment is played again. Agents cannot pass a moment themselves, and an unsigned moment holds the release (section 11.7).
- **The Chronicle counts.** Each release's list should include reading the Chronicle of one complete campaign, because no agent can say whether templated text still reads well after forty hours.

### 10.5 The license ledger

The project keeps a license ledger from day one.

- Every dataset, generation model and voice must have a ledger entry before it enters the game: source, license, required credit, conditions on redistribution and derived work, and where the game uses it.
- Public-domain and CC0 data are preferred. A share-alike or non-commercial dataset needs a recorded decision before use. Two examples from the research: the USGS global Mars elevation map at 200 m blends a CC0 dataset with a share-alike one, and Gaia star data is non-commercial without prior authorization from the European Space Agency.
- A license to use data is not a license to use a name or a mark. Section 9.7 owns the rule for real names.

### 10.6 Disclosure

This is a decision for the executive producer (section 14.1). The recommendation is to say openly that the game is built by AI and checked against real missions.

- **Steam requires disclosure.** Its rule covers AI-made art, sound and writing that ships with the game and is "consumed by players", and AI-made assets in marketing materials. For us that means at least the written lines, the synthetic radio voices and any AI-made marketing material.
- **The label is common, but rare among widely reviewed games.** By one Reddit user's count of developers' own declarations, reported by Dexerto, about 40 percent of 2026 Steam releases disclosed generative AI, and about half of October's releases did. Among 2026 games with 1,000 or more reviews, 14 percent did. Bloomberg describes PC gamers as "obstinately hostile" to AI. That is the reason to pair the disclosure with the claim below.
- **"Checked against real missions" is a claim a player can test.** Every public claim of accuracy should point to an acceptance flight and its published source. The Record should include a validation page that lists the real missions the simulation was checked against and how close it came. The page may name missions and sources as plain citations (section 9.7). The claim reaches only as far as real missions do. Beyond them, the technology status label says which kind of evidence applies (section 10.1). Inside a flown family, numbers with no public source, such as unit-to-unit spread and wear limits, carry the simulation team's evidence label (simulation foundations, section 2), and the validation page lists them as tuned.

Section 13.1 tracks the risk.

## 11. Scope and release plan

This section fixes what ships, in what order, and what does not ship. Section 6 owns the eras and section 12 owns the first playable slice.

### 11.1 The five releases

HELIOPAUSE ships as five releases, one per era, in era order. Each extends the same game and campaign, and each is a finished game.

| Release and era | What becomes playable | Landable worlds | The crossing |
|---|---|---|---|
| 1. Fire | Static fire to crewed orbit and return, the first delegated launch, the Long Shot | Earth | A machine of yours |
| 2. Moon | Rendezvous and docking, radiation belts and solar storms as dangers to crews, a hand-flown lunar descent, work on a surface | Adds the Moon | A machine of yours |
| 3. Cadence | Reuse, fleets, launch-complex throughput, a station kept alive by routes | None added | A machine of yours |
| 4. Worlds | Orbital shipyards, depots, fission reactors, nuclear thermal propulsion, a lunar base, propellant made on the Moon, closed life support, Mars, colonies | Adds Mars and selected small bodies | A machine of yours |
| 5. Heliopause | The outer system on nuclear power, fusion drives labeled speculative, a crewed starship | Adds the selected outer moons and more of the selected small bodies | A crew too, then the coda (section 6.11) |

Five rules hold for every release.

- **One game.** A release adds content in the five nouns. It must not add a noun, a place, or a second way to do something an earlier release already does (section 2.2).
- **The whole journey.** By the time a player finishes any release, a machine of theirs has crossed the heliopause, or one is on its way and they can Run Ahead until it does. The crossing is an event on the campaign clock, not an end-of-era screen, and it belongs to whichever of the player's machines reads it first (section 6.10).
- **One campaign.** The game keeps a bookmark at each capstone, and a campaign may also continue from wherever it is when a new release arrives. Each release also ships a reference bookmark for every earlier era, taken from the team's own headless playthrough, so a player can start at any installed era with a reference agency (section 6.9).
- **Every body from the start.** Every body on a list the campaign document fixes is present from release 1 as true-scale gravity, light and data, so it can be orbited, flown past and observed. The list gives each body one of two levels of detail in each release: close, which holds up from a low pass, or distant, which holds up from a flyby. Release 1 must give close detail to Earth, the Moon and Jupiter, which the Long Shot passes. Areas no mission has mapped are labeled as unmapped.
- **Landable worlds.** Landable means a vehicle can touch down and a Site can stand there. Before a world is landable, a vehicle that reaches its surface is recorded as an impact or a contact, and nothing can be operated there. This is a limit of the installed release, not of the physics. The planner and every Commit Gate say so before the flight, the Record says so by name, and no cause is invented for it. A soft contact is not a failure (section 6.9). The campaign document must name the selected small bodies and outer moons, assign each small body to release 4 or 5, and assign the outer moons to release 5.

### 11.2 Release 1 in detail

Release 1 is Era I. It ships every mechanic in section 5 that Era I can use, all four places, the Pull-Back, all Help, the four Rules at their defaults (Permanence off, hardware surprises on, navigation errors on, pace standard; section 8.1), the accessibility floor (section 8.7) and shareable files (section 7.11). Launch weather and space weather are active. With only release 1 installed, Run Ahead carries the player through the decades of decisions to the crossing.

**Systems.** Workforce and Commitments (section 7.4), Crew (section 7.6), grounding by Inquiry, and launch and space weather ship in release 1. Routes between two Sites, fleet tools, depots and colonies arrive with the era that needs them (section 6). The campaign document decides which infrastructure satellites of section 7.5 are in release 1.

**Articles.** Release 1 should ship twelve parametric families.

- At least these five must be open on day one: liquid engine, tank and structure, guidance and avionics, recovery, and instruments. The campaign document sets the rest: solid motor, separation and fairing, reaction control, capsule and heat shield, probe bus, power, and communications.
- Radioisotope generators are a technology within the power family and open by a Study in Era I (section 6.7). The Long Shot needs them. No other nuclear technology is in release 1.
- Power, communications and instruments must allow a probe that operates for decades and reads the crossing at the heliopause. The Voyagers are the reference for that (section 6.10).
- An added family must answer an Era I problem in section 6.2.

**Procedures.** The whole Procedure language (section 2.3), and a reference Procedure for every hard maneuver in the era:

- an uncrewed sounding-rocket flight, which needs only the five families open on day one and is the newcomer's first complete campaign flight (section 3.3)
- the suborbital flight of section 12
- ascent to orbit
- deorbit, entry and splashdown
- an uncrewed lunar flyby
- the Long Shot's escape trajectory with a Jupiter assist, and its standing orders

The last item puts interplanetary trajectory planning (section 5.3) inside release 1 (the Long Shot risk in section 13.1). A player who never opens the code view must still be able to plan and Commit it (section 8). The launch window is a real decision, so before the Commit the planner must show the predicted crossing year with its band. The shipped reference probe must keep power and a link to the crossing on a good window, and the tracking station that can hear it, with an antenna of 34 to 70 m depending on the probe, must be buildable in release 1 (section 6.10).

**Sites.** The test stand, the assembly building (where serial numbers are built), the pad, the range and tracking stations, and a recovery ship.

**Crew.** Named pilots and flight controllers (section 7.6).

**Record.** All four parts: Heritage, the Atlas, the Chronicle with its Almanac page, and Inquiries.

**Reference vehicles.** A small library of finished Articles with no private rules, each shipped with the reference Procedures that fly it. They are for Scenarios and Free Flight. In a campaign a reference vehicle can be imported once its families are open, and it arrives with no Heritage (section 7.11). Importing one is Help (section 8.1). Release 1 should ship a vehicle to fly each reference Procedure above, the slice's vehicle among them (section 12), and a satellite launcher with a satellite.

**Scenarios.** A Scenario is a saved starting situation made of the five nouns (section 2). It is shareable and needs no campaign. Release 1 should ship at least these, one or more for each player type (section 3.2):

- a static fire on the stand, with one Call
- the suborbital flight, cold panel to splashdown
- ascent to orbit, with the Copilot available from the first minute
- entry from orbit to splashdown
- a failed flight to diagnose, with its Why trace and Last Good Moment
- the hand-over: certify an ascent, then watch it leave without you

**Free Flight.** A sandbox on any date with everything in the installed releases unlocked, under the same Laws (section 8.1). Hardware surprises are off by default and there is no workforce. Free Flight keeps its own Record. Neither it nor anything flown in a Scenario enters a campaign. A Free Flight design enters a campaign as any shared file does (section 7.11).

Reference vehicles, Scenarios and Free Flight are the pilot's five-minute route to a seat and the team's regression suite (section 10.1).

**If release 1 must shrink.** The production plan owns the order in which things are dropped (section 14.4). This document's starting order, first to go first: launch sites beyond the first three, navigation and relay satellites as things the player builds, the solid motor family, and spoken voices, with captions kept. The Line, the Call, the Why trace, the hand-over, crewed orbit and return, and the Long Shot are never on that list.

### 11.3 The cut list

Cut means decided against for all five releases. Each cut is a decision for the executive producer to confirm (section 14.1).

| Cut | What the game has instead |
|---|---|
| Multiplayer | Shareable Articles, Procedures, Scenarios and replays from release 1 (section 7.11) |
| Faces and cutscenes | Named Crew with service records and voices on the radio loop, and suited figures where anyone is shown (section 9.4) |
| Walkable interiors | The cockpit as a Console inside the vehicle, and Take the Seat (section 5.13) |
| Authored story missions | Capstones, the player's own Commitments, and the Chronicle (sections 6 and 7) |
| A money economy | Workforce time and Commitments (section 7.4) |
| Runway aircraft as a focus | Rockets and spacecraft. Winged vehicles are in section 11.5. |

A cut item must not return in a later document or release unless this section changes first.

### 11.4 The faked list

Faked means the game models the effect and not each thing behind it. A fake may reduce what is drawn and who is named. It must not change an outcome, hide a cause or add chance (section 5.6).

| Faked | What is modeled | What is not |
|---|---|---|
| Colonists other than a colony's named Crew, who are its commander and specialists | Headcount with needs and jobs: the Site's workforce, bounded by its life support and arriving by transport (section 7.10) | Individual people |
| Ground crews | Turnaround time, paid in workforce time at a Site (section 7.4) | Individual workers |
| Bases, from Era IV on | Generated Sites like any other (section 2.3) | Interiors. Nothing is shown inside (section 9.4). |
| Callouts | Templated text from simulation facts, in openly synthetic radio voices, with captions on by default and never unavailable (sections 9 and 10) | Performed or freely written speech |

Headcount obeys the Laws: every person counted needs air and water. Nothing else may be faked unless it is added to this table. The surface of a world that is not yet landable is not a fake. It is a limit of the installed release (section 11.1).

A delegated flight inside its Envelope may be advanced from a table built from full runs, for propellant, wear and loads. That is not a fake: no failure is ever taken from a table, and no random failure rate is ever applied (section 7.3).

### 11.5 Later, not promised

None of these is planned for any of the five releases, and none is rejected for good.

- **Cooperative mission control.** Multiplayer is cut (section 11.3).
- **VR.** Not a launch promise. Head tracking is supported (section 8.7).
- **Winged vehicles and spaceplanes.** Section 14.1 holds the decision. The Space Shuttle is in the simulation team's validation set only to check the models, and it adds no winged vehicles to scope.
- **Targets beyond the heliopause.** After the coda the campaign continues as open play (section 6.11).
- **More landable worlds.** Every other body on the campaign document's list is already present as gravity, light and data (section 11.1).

No store text, trailer or in-game text may present one as coming. A later document must not add scope to prepare for one unless this section changes first.

### 11.6 Non-goals

A non-goal is outside the subject of the game. It will not move to section 11.5.

- **Combat.** No weapons, no hostile vehicles and no enemy.
- **Aliens.** The worlds come from public science data (section 10). Nothing is invented to live on them.
- **Faster-than-light travel.** Nothing that breaks known physics is in the game (`docs/simulation/`).
- **Real-nation politics.** The player's agency is the only space program in the campaign world. Nations, borders, flags, the names and insignia of real agencies and companies, program names and living people are not game content (section 9.7).
- **Character role-playing.** The player is the program, with no avatar and no persistent person (section 1.3). Crew have service records, not skill bonuses that alter physics (section 2.3).

### 11.7 What "finished" means

A release is finished when all four conditions hold for the build that ships. Each is one kind of evidence (section 10.3), and no condition stands in for another.

- **Headless campaign (correctness).** An agent completes the campaign from the first static fire to the crossing, through the Procedure interface the player uses (section 10.1). That playthrough flies a modest fleet, about 1,200 powered flights in a weekly five-hour run by the architecture team's estimate, and every capstone must be reachable inside that budget.
- **Acceptance flights (correctness).** Every family, body and reference Procedure in the release passes its acceptance flight, within the tolerances in `docs/simulation/`. Where a real mission exists, the flight reproduces its published figures. Where none exists (families labeled studied or speculative, places nobody has visited), the reference is the published study or science data, checked by an independent team, and the technology status label tells the player which kind of evidence stands behind it (section 10.1). A body that no reference Procedure visits passes by matching published orbit and physical data, without a flight.
- **Feel list (feel).** The executive producer has played the release's fixed list of moments and signed it (section 10.4).
- **Newcomer session (teaching).** A session with real first-time players meets targets written down before it ran. The production plan must set each release's targets. They must include several players who play the release's era from start to finish over many sessions, at least one of them without opening the code view. For release 1 they must also include the first two hours of section 3.3.

Of the four, only the headless campaign and the acceptance flights are repeated over everything a release contains. From release 2 on, the agent should also complete the new era from the reference bookmark for the era before it.

We sell only what is playable. Later eras may be named as where the program is going, never as contents of a release that lacks them. Price, whether a release is sold as an expansion or as a cumulative edition, and whether any build is offered before it is finished are executive producer decisions (section 14.1).

## 12. The first playable slice

The first playable slice is **"Stand to Splashdown"**: one engine, one capsule and one suborbital flight, built as three gates. It holds the whole spine (section 1.6) at its smallest size. Each gate has its own stop rule, made of pass conditions and a stop condition, so that a failure names the idea that failed.

A gate here is a build milestone, not a Commit Gate (section 5.7). The slice is not the opening of a campaign, whose order section 3.3 sets.

### 12.1 How the gates work

- The gates are built and judged in order: The Stand, The Seat, The Handover. Each keeps everything from the gate before it.
- A mechanic that is in the slice works as sections 5 and 7 define it. The slice leaves things out, but it must not put a private rule in their place.
- The rewind rule applies in the slice as section 5.9 states it, with Permanence off.
- Every pass condition names its judge: players, the executive producer or agents (section 10.3).
- At least eight players play each gate. They are real people who have not played the slice before, except where gate 3 reuses gate 2 players. Every player threshold is at least three quarters of them.
- If a gate misses any pass condition, work on later gates stops. The idea the failure names is redesigned and judged again, with new players if players were the judge. The work in section 12.5 continues.
- Every number in a stop rule is provisional. The production plan owns the final figures and the source of players (section 14.4).

### 12.2 Gate 1: The Stand

You say what an engine will do, fire it, and read the gap. Then you change it at the Bench and fire it again.

**Contents**

- One parametric engine and tank. The first engine is supplied with Heritage, so its bands are narrow and the first Call can be won. The Bench opens straight after the first firing, and the engine carries the instruments section 3.3 requires.
- One test stand, and one Console generated from the Article.
- The Line on every instrument, and the Call at the Commit that starts each firing.
- Static fire with bands, which narrow when a firing brings new information (section 5.5).
- A calendar cost for each firing, charged as workforce time at the stand (section 7.4), so that repeating one is never free.
- The Why trace, which marks the Last Good Moment.
- Plume, sound and light near final quality (sections 9.5 and 9.6).

**Pass conditions**

| Hypothesis | Passes if | A failure names |
|---|---|---|
| Predicting is fun | At least three quarters of the players do both without being asked: they predict, by moving a Call off the plan or by saying before a firing what the trace will do, and they change something at the Bench and test again. | The Call and the Line |
| Diagnosing is fun | At least three quarters name the true cause of a failure within five minutes of it. The true cause is the deepest link in the simulation's event log that the engine's instruments could show, beyond the free component and moment. | The Why trace |
| Agent-made spectacle passes the executive producer's eye | The executive producer signs off plume, sound and light against the reference sets (sections 9.5 and 9.6). The sets must exist before the gate is judged. | Generated spectacle |

"Without being asked" means without a prompt from whoever runs the session. The game's own invitation to find where the engine breaks (section 8.4) does not count as asking.

**Stop condition.** Every row must pass. Until then, gate 2 is not built.

The times section 8.4 sets for the first static fire and the first explained failure are first measured here.

### 12.3 Gate 2: The Seat

You take the seat on top of the engine you tested and fly it above the Kármán line and back to the sea.

**Contents**

- An engine of the same family, which the player has fired on the stand, under a one-person capsule, on one pad at one fixed launch site (section 9.1).
- The capsule comes with what the flight needs, each in one supplied configuration: separation, reaction control, a heat shield, a parachute and an abort system. Each is a real part of the Article with no private rule (section 12.1). Only the engine and tank need be open at the Bench in the slice.
- One named Crew member aboard. A seat exists only where crews are, and the player flies through that person (section 5.13).
- One true-scale flight above the Kármán line, from cold panel to splashdown, with no loading screen. It is a first, so it runs on the player's own Commit (section 5.11).
- A cockpit generated from the Article, with a few dozen working controls and no decorative ones.
- Three or four Commit Gates, with limits set beforehand and aborts that expire.
- An entry flown by hand.
- The Simulator, which also gives the Why trace its replay from the Last Good Moment (section 5.10).
- The Pull-Back, from a switch to the curve of the Earth.
- The Help an assisted newcomer needs. The Copilot must be part of it, and the teaching and assists document (section 7.12) names the rest.

This flight is the first crossing of a boundary, and the cockpit must show it as a reading on an instrument (section 6.1).

**Pass conditions**

| Hypothesis | Passes if | A failure names |
|---|---|---|
| There is tension at the guarded switch | The executive producer still feels the guarded switch on the tenth launch. | Commit Gates as the source of tension |
| One definition drives everything | An agent changes the Article's definition at the Bench. The stand Console, the cockpit, the Simulator and the flight all follow, with nothing authored by hand for that vehicle. On a changed Article the team has not tuned, a first-time player finds a named reading and a named switch without help. | Generation from one definition (pillar 3) |
| An assisted newcomer finishes a flight in about 45 minutes | At least three quarters of the assisted newcomers (first-time players with Help on) finish a flight within an hour and can explain one mistake they made. | The teaching and the Help (section 8) |

Forty-five minutes is the design target (section 8.8). One hour is the pass line. Both are counted at the normal clock rate, and the production plan says how time added by a slow clock is counted.

**Stop condition.** Every row must pass. Until then, gate 3 is not built.

### 12.4 Gate 3: The Handover

The flight you flew becomes a Procedure, and the next one leaves while you are at the Bench.

**Contents, in order**

1. The hand-flown gate 2 flight is captured as a draft Procedure that reads as sentences (section 2.3). The capture should run from liftoff to splashdown.
2. The player edits the draft, as sentences or as code.
3. The edited Procedure flies once, uncrewed, with the player supervising from the Console, on the player's own Commit, because a change must be flown before the program runs it. A clean flight certifies it for an Envelope (section 5.11). A lucky escape does not, and it flies supervised again.
4. The Procedure then flies unattended, as a delegated flight (section 7.3), while the player works at the Bench. Both flights are uncrewed, so the second sits inside the Envelope the first recorded.
5. The player can inspect that flight at any moment and take it over from the Console (section 5.12).

The gate also needs:

- A two-line schedule on the Manifest that holds the unattended flight, with Run Ahead (section 5.14) to carry the clock along it.
- A minimal Margin Sheet, by this gate at the latest. A delegated flight must clear every limit on it in the worst case inside every band (section 5.11).

To keep a session short, the gate may start from a prepared state and may reuse gate 2 players. A prepared state stands in for the gate 2 flight only. Steps 2 to 5 are always the player's own.

**Pass conditions**

| Hypothesis | Passes if | A failure names |
|---|---|---|
| Handing over feels like promotion | At least three quarters of the players leave the unattended flight to run without taking it over, and describe the hand-over as a reward. | Hand-over as the reward for understanding (pillar 4) |
| The unattended flight matches the same flight run watched | An agent runs one flight three times from the same campaign state: unattended, unattended and opened, and supervised from its Commit. The first two leave the campaign in exactly the same state. The third agrees with them within 5 percent on propellant use, wear and loads, which is the simulation team's tolerance, however the unattended run is computed (section 7.3). | The delegation contract |

**Stop condition.** Every row must pass. Until then, the next milestone is not built.

### 12.5 What runs alongside

Two pieces of work start in the first week and continue through all three gates. Neither has a player-facing part.

**The headless agent.** An agent completes each gate without rendering, through the same Procedure interface the player uses (section 10.1). Its results are checked against published figures, never figures from the agents who built the gate (section 10.2).

- The real-flight reference for gates 2 and 3 is Mercury-Redstone 3. The simulation team's reconstruction of it is validation work and is exempt from the gate order. `docs/simulation/` owns it and its tolerances.
- Gate 1 has no flight. It is checked against published static-test figures for an engine of that vehicle's class.
- The reference flight uses the slice's own Articles, set to that vehicle's published values, never a stand-in vehicle with private rules (pillar 3).
- A gate should not go to players until the agent has completed it.

**The bare probe.** A bare probe is propagated to 120 AU at maximum warp, to expose clock and save problems early. The Long Shot (section 6.10) will depend on both for a whole campaign.

- It passes when the run completes with the clock and the save intact.
- A failure blocks nothing in the slice. It must be fixed before the orbit-and-return milestone (section 12.7).
- The simulation team's Long Shot study runs alongside it (section 14.2). Before the same milestone it must show a probe that the Era I families can build and that still has power at the crossing.

### 12.6 What is excluded

Each item below would add ideas to a gate, and a failed gate could then no longer name the one that failed.

| Excluded | Why | Where it arrives |
|---|---|---|
| Orbit | The act and the hand-over can be proven without it. | The next milestone (section 12.7) |
| Docking | Its path needs its own design first (section 8.5). | A prototype (section 12.7), then Era II (section 6.3) |
| Booster landing | It adds throttling, landing guidance and ground contact before the act itself is proven. | Era III |
| The full Manifest | The Manifest starts as a short schedule at the first hand-over and grows with the second simultaneous obligation (section 6.2). Gate 3 needs only a two-line schedule. | Later in Era I |
| Stations | A station lives on routes, and a route needs the hand-over proven first. | Era III |
| Solar storms | The flight lasts minutes and stays inside Earth's magnetic shelter. | Release 1 has space weather (section 6.2). Storms become dangerous to crews in Era II (section 6.3). |

A later document must not add an excluded item to the slice. If a gate cannot be built without one, this section changes first.

### 12.7 The next milestones

| Order | Milestone | Why it comes then |
|---|---|---|
| 1 | Orbit and return | First orbit is the first of the three walls (section 3.4). Its path (section 8.5) first meets real newcomers here, and so do the first two hours of a campaign (section 3.3). |
| 2 | An early docking prototype | Docking is the steepest wall, and its path is not yet a design (section 8.5). |

Each milestone should state its pass conditions and its stop condition, in the form used here, before it is built.

## 13. Risks

Fifteen risks could sink HELIOPAUSE. Each has an answer in the design and an early signal that the answer is failing. This section owns the signals. The sections cited own the answers. Gates 1 to 3 are the slice gates of section 12.

### 13.1 The risk table

| # | Risk | Why it could sink the game | The design's answer | Earliest signal that the answer is failing |
|---|---|---|---|---|
| 1 | Fun cannot be unit-tested | Agents can prove a build correct but not worth playing, so every test can pass on a dull game. | Three kinds of evidence, never confused: agents for correctness, the executive producer for feel, real newcomers for teaching (section 10.3). | A gate is passed on agent evidence while a feel moment is unplayed or failed. |
| 2 | Prediction and diagnosis feel like homework | The spine is the whole game. If the Call reads as a form, nothing is left. | Prediction is ambient on the Line. Explicit Calls come only at firsts and Commit Gates, default to the plan, cost nothing when wrong and are never scored (section 5.4). The Why trace gives the failed component and the moment free. | Gate 1: too few first-time players change something and test again unasked, or name a failure's true cause, to pass the stop rule (section 12.2). |
| 3 | Generated Consoles feel sterile | Pillar 3 rules out hand-built hero cockpits, so no artist can rescue a dull Console. | Layout rules and the player's own rearrangement (section 14.4), and executive producer notes on a few finished reference vehicles. The notes feed back into the rules, never into hand-made layouts. | Gate 1: the stand Console needs hand layout to be readable. Gate 2: a first-time player cannot find a named reading and a named switch on a changed Article the team has not tuned (section 12.3). Later: the same note returns after the rules change. |
| 4 | The spectacle bar without artists | The game claims "AAA" with no artists. The research found no evidence that agents can judge whether a picture is good. | Section 9.5 defines "AAA" and the bar: a reference set and the executive producer's sign-off. Gate 1 needs plume, sound and light near final quality. | Gate 1 is built with no reference set, or its static fire fails the executive producer's eye. |
| 5 | Trust in delegated flights | The hand-over is the reward. If you doubt an unattended flight you re-fly it, and pillar 4 fails. | The delegation contract (section 7.3): the same physics, no failure ever taken from a table, a stated Envelope, named deviations, an alert when the flight's own instruments show trouble, and taking over at any moment. | Gate 3: the unattended run leaves the simulation team's tolerance of the same flight run watched, or players re-fly delegated flights because they doubt them. |
| 6 | Hidden hardware truth feels like dice with better manners | Each unit's true strength is hidden, so a loss inside the displayed band can read as a roll. | Chance enters only when a design is drawn, when a unit is built, when a person joins the Crew, and in the environment. None is rerolled, so the same choices give the same result. Every Commit Gate shows the band, and every failure has a physical cause (sections 5.6 and 5.9). | Gate 1: players say "bad luck" and name no cause. Agent runs: traces leave their bands more often than simulation document 15 allows. |
| 7 | The Procedure language is a single point of failure | Checklists, routes, standing orders and the test harness are one language. If non-programmers cannot write it, they stop at Mars. | One text with two views, sentences and code. A player who never opens the code view must be able to finish every era (section 8.2). A hand-flown flight becomes a draft Procedure, and reference Procedures and Take the Seat cover the rest. | A later document specifies a step the sentence view cannot express. Gate 3: a newcomer cannot edit and certify the captured Procedure. |
| 8 | Late eras feel like early ones with bigger numbers | One act at every scale can become one evening repeated for five eras. | Every era must add at least one new kind of flight worth flying by hand. Each era asks its own question, removes a protection, lengthens the wait and changes your role (section 6). | The campaign document names a thirty-minute session for an era (section 8.8) that an earlier era already had, the executive producer's note on an era's new feel moments says they play like an earlier era's (section 10.4), or an agent finishes the era on the previous era's Procedures. |
| 9 | The Long Shot hides scope, and the finale is a wait | Release 1 needs a gravity-assist escape in the era of first orbit. The crossing comes decades later as an instrument reading. | The trajectory has a reference Procedure (section 11.2). The probe has no private rules: it can be lost, and another escape probe, launched in any era, can read the crossing first. The planner shows the predicted crossing year with its band before the Commit. Run Ahead carries you through decades of decisions about power and instruments. You learn to read a crossing at the first boundary (section 6.10). | Planning it needs tools release 1 does not list, a later document gives it a private rule, a headless run that makes no tending decision loses nothing, or the simulation team's figures show no Era I probe with power left at the crossing (section 14.2). |
| 10 | Real ascent and cruise durations | Scale and the clock are Laws. An ascent takes about nine real minutes and a cruise takes months. | Commit Gates give an ascent its beats, Run Ahead carries quiet stretches, and a delegated flight runs while you work elsewhere (section 5). | Gate 2: players ask to skip part of their first flight. Gate 3: players wait out the two-line schedule instead of using Run Ahead. Later: a thirty-minute session leaves nothing in the Record. |
| 11 | Coherence and save compatibility across five releases | One campaign spans five releases. Regressions and long-run coherence are the measured weak points of agent-built software. | The content contract and one data model (sections 2.2 and 10.1), a headless completion of every release (section 11.7), a bookmark at each capstone, and reference bookmarks from that playthrough (section 6.9). | A later document needs a sixth noun or a second way to do one thing, or the 120 AU probe does not finish with the clock and the save intact (section 12.5). |
| 12 | Testing on newcomers with no human staff | Agents already know orbital mechanics and cannot stand in for newcomers. | Newcomer sessions are part of every slice gate and every release (sections 12.1 and 11.7). The production plan must name the source of people. | Gate 1 is ready and no first-time players are booked, or an agent run is offered as evidence of teaching. |
| 13 | A free rival | Feature for feature against a game that costs nothing, we lose on price. | We sell a finished game with an ending in every release, a way in for newcomers, and a simulation checked against real missions (section 4.4). | Public text sells a feature that is not playable, or a later document justifies a feature by a rival's list. |
| 14 | Hostility to AI authorship | PC players are reported as hostile to AI in games and may judge this one unplayed. | Disclose openly (section 10.6). Show no faces or performances. Tie every accuracy claim to an acceptance flight and its published source. Beyond real missions, the technology status label says which evidence applies. The Record should carry a validation page. | At the first public showing, comment is on authorship and none on the acceptance flights, or an outside player finds a published figure wrong. |
| 15 | Release 1 is too large | It ships every mechanic Era I can use, all four places, twelve families and the Long Shot, and no agent-built game near this scope exists (section 10). | The slice proves a small core first (section 12). Section 11.2 separates what must ship from what should, and gives a starting order for what is dropped. | At the orbit-and-return milestone (section 12.7), an item of section 11.2 has no owner document or no working prototype. |

### 13.2 Rules for later documents

- The production plan must name who reads each signal (an agent, the executive producer or a newcomer session, section 10.3) and when.
- A signal that fires should stop the work that depends on it, as the slice's stop rules do (section 12.1). For the 120 AU probe that work is the orbit-and-return milestone, not the slice (section 12.5).

Five answers are incomplete. Section 14 lists each as open.

- The signals for risks 1 to 7, 10 and 12 depend on the executive producer's hours or on real first-time players. The hours have no budget yet, and the players have no source. This is the table's largest exposure.
- Risk 6's agent signal waits on statistics that simulation document 15 has drafted and not yet finished.
- Risk 9 waits on the simulation team's Long Shot study: a probe the Era I families can build that still has power at the crossing.
- Risk 13 has no decision yet on price or early access.
- Risk 15 has a starting order for what is dropped and no final one.

## 14. Open decisions

### 14.1 Decisions for the executive producer

Each of these changes the product. The document assumes the answer shown so that work can continue, and each can be reversed at the cost shown.

| # | Decision | What this document assumes | If the answer is different |
|---|---|---|---|
| 1 | What "AAA" means | Depth, trust and finish, plus light, plumes, sky and sound that make you want to do it again. No cinematics, faces or hand-made set pieces (section 9.5). | Cinematic content needs human artists or a generated-content pipeline the team does not have. Sections 9, 10 and 11 change. |
| 2 | Release shape | Five complete releases, one per era, each a finished game that reaches the heliopause. Only what is playable is sold (sections 11.1 and 11.7). | A single large release reopens a scope risk of the kind reported, though disputed, among the causes of Kerbal Space Program 2's failure (research digest R1). |
| 3 | Price, early access and the answer to a free rival | Not decided here. The design assumes finished releases and makes no assumption about price (section 4.4). | None for the design. The production plan needs it. |
| 4 | How each release is sold | Not decided here: an expansion to the earlier releases, or a cumulative edition (section 11.7). | As row 3. |
| 5 | Money and a tech tree | There is neither. Work costs workforce time, and the Earth-side workforce grows when the agency keeps its Commitments (section 7.4). Studies open families, and test data narrows their bands (section 6.7). | A currency adds a budget, prices and an income model to sections 6 and 7 and to the logistics document. A tech tree is purchased technology, which pillar 4 rules out (section 2.1). |
| 6 | Multiplayer | None in any of the five releases. Articles, Procedures, Scenarios and replays are shareable files from the first release (section 7.11). | Multiplayer has to be an architecture decision from the first day. It cannot be added late. |
| 7 | Authored story missions | None. Every signature moment arises from the simulation in an ordinary campaign (section 1.5). | Each scripted mission has to be written and kept working across five releases. Sections 1.5 and 11.3 change. |
| 8 | How people are shown | Named Crew as suited figures with visors down, service records and voices on a radio loop. No faces, no walkable interiors (section 9.4). | Faces and performed characters are the content an all-AI team does worst (section 10.1). |
| 9 | Radio voices | Openly synthetic, band-limited, captions always available (section 9.6). | Text-only callouts cost some presence. Human voice actors are outside the all-AI constraint. |
| 10 | Setting | Our Earth and sky on the real calendar from 1 January 1951, with the history of spaceflight after that date unwritten. No real nations, companies, programs, insignia or living people (sections 9.1 and 9.7). | A fictional or contemporary setting changes the Almanac, the Chronicle and the reference vehicles. |
| 11 | One agency, no rivals | The player's agency is the only space program in the campaign world (section 9.1). | A rival is a second program to simulate, and it turns the calendar into a race. |
| 12 | Aircraft | Runway aircraft are not a focus (section 11.3). Winged vehicles and spaceplanes are on the "later, not promised" list (section 11.5). | HELIOPAUSE is billed as an aerospace simulator. If wings are wanted in the five releases, they belong in Era III and add an Article family, a flight regime and Sites. |
| 13 | The campaign Rules and their defaults | Permanence off, hardware surprises on, navigation errors on, pace standard. Rules may change during a campaign. A change applies from that moment to every unit and flight, design truth and hardware truth are kept under either setting, and the Chronicle notes each change (section 8.1). | Hardware surprises off by default leaves a first campaign no hidden flaws to find. |
| 14 | The rewind rule | With Permanence off, the player may rewind a real test or flight, during it or when it ends, to any of its Commit Gates still kept, the last by default: the whole campaign returns to that moment, the rewound time leaves nothing in the Record, and nothing is rerolled, so the same choices give the same result. An accepted loss keeps its data and opens an Inquiry, and with Permanence on there is one continuous save and no rewind (section 5.9). The player keeps what they saw, so a rewind gives foresight of storms and of a unit's flaws. Permanence on is for players who refuse that. | Permanence by default raises the stakes and the cost of any defect in the game itself. |
| 15 | Light-time delay | It is a Law everywhere and cannot be switched off (section 8.2). | As an option it removes the main reason for Procedures and for crews beyond the Moon. |
| 16 | Disclosure | The game says openly that it is built by AI and checked against real missions (section 10.6). | Steam requires disclosure of AI-made content in any case. |
| 17 | Your own time, and real newcomers | Feel is judged by you on a fixed feel list that you approve for each release (section 10.4), and teaching by sessions with real first-time players (sections 10.3 and 12.1). Both need a budget of hours and a source of people. | Without them the game can pass every automated test and still be dull or unlearnable. |

### 14.2 Between design and simulation

Agreed with the simulation team while this document was written. The simulation document that owns each item is named where one is assigned.

| Subject | State |
|---|---|
| Assists change the work and never the physics | Agreed. Simulation foundations, principle 5. |
| Technology status labels (flown, ground-tested, studied, speculative), shown to the player | Agreed. Simulation foundations, section 2. |
| Time warp gives the same outcome at any speed, within the tolerances of simulation foundations, section 4.3, and stops for danger | Agreed. Simulation foundations, section 4. |
| The campaign starts on 1 January 1951. The solar cycle follows the real record while one exists and is generated from the campaign seed afterward. An option generates the whole Sun from the seed. | Agreed. Simulation document 08. |
| Storms are always generated from the campaign seed, at rates that fit the cycle, so nobody can look up a storm's date (section 6.8) | Agreed. Simulation document 08. |
| Delegated flights run off the campaign clock with the same equations and draws as watched ones | Agreed. Simulation foundations, section 4.4. |
| No failure is ever taken from a table. Any delegated flight that would come within 10 percent of a hidden limit runs in full (section 7.3). | Agreed. Simulation foundations, section 4.4. |
| Certification is one-sided: reality must be no worse than the bad edge of the band on any quantity a limit depends on (section 5.11) | Agreed. The statistics are drafted in simulation document 15. |
| The agency's knowledge of each world, with uncertainty that missions reduce | Agreed. Simulation document 14. |
| Rehearsals run on a copy that uses the agency's estimates and a different seed | Agreed. Simulation foundations, section 7. |
| One table of the five physical boundaries, with the instrument reading that marks each (section 6.1) | Agreed. |
| The edge of Earth's neighborhood shown to the player is Earth's sphere of influence, about 925,000 kilometers from Earth's center. It is never described as where Earth's gravity ends (section 6.1). | Agreed. Simulation document 01. |
| Gravity is always the sum of the Sun, the planets and the moons. A plan is a predicted path with a band, plus planned correction burns, and corrections are normal operations (section 5.3). | Agreed. Simulation document 01. |
| The trajectory planner: the player drags a burn and the path and band follow, and offered solutions appear at once and sharpen when chosen (section 5.3) | Agreed as feasible. The simulation team's targets are 50 milliseconds for the path and 250 for the band, estimated from operation counts. The architecture team will measure them. |
| Navigation errors is a campaign Rule, not Help (section 8.1) | Agreed. Simulation foundations, section 7, and simulation document 05. |
| No dice at flight time. Chance enters in four places only: when a design is drawn (its design truth, shared by every unit of the design), when a unit is built, when a person joins the Crew, and in the environment, all fixed by the campaign seed. Wear and load decide the rest. | Agreed. Simulation foundations, section 8. |
| With hardware surprises off, the design gap, unit-to-unit spread and hidden flaws are all zero, every limit sits at its typical value, and wear still counts (section 8.1) | Agreed. |
| A predicted value with a band for every displayed quantity, and a cause chain for every failure | Agreed. Simulation document 15. On every displayed quantity the Line draws one band, which holds the whole trace on 99 percent of healthy flights. Certification, unattended flight, waivers and the alert all read it. A display may shade the narrower moment-by-moment band inside it, without an edge (section 5.5). |
| The Long Shot: a chemical escape trajectory with a Jupiter assist, plannable in Era I | Agreed (`docs/simulation/missions/escape-probe.md`). Pioneer 10 is the real reference for the path. It fell silent at about 82 AU, so the Voyagers are the reference for power, communications and reading the boundary (appendix C.5). A probe of Voyager's class crosses 35 to 40 years after launch in 13 of the 23 launch windows from 1955 to 1980: those of 1955 to 1957, 1964 to 1969 and 1976 to 1979. The windows of 1960 to 1962 and 1972 to 1974 point down the tail and take 63 to 87 years by the middle estimate, or 55 to 156 years across the band that the planner draws, and those dates are speculative. A copy of Pioneer 10 runs out of power 32 years after launch and never reports a crossing. The smallest probe that works is Pioneer's size with one generator of Voyager's type and a radio that steps down to 2 bits a second with a quarter of its power in the carrier. With only a tenth there, the signal is lost at 130 AU into a 70 m antenna. That probe takes 42 to 56 years and needs a ground antenna of 64 to 70 m by the crossing year, and a probe of Voyager's class can be heard with 34 m on a good window. The band on a date in a good window comes from the agency's own estimate in simulation document 14: about 63 years wide once the solar wind has been measured near Earth, 16 once an earlier probe has crossed. Of the study's 15 comparisons with flight data, 3 pass, 11 are fits and 1 misses. |
| Remote control by round-trip delay: by hand under about 0.3 seconds, move and wait up to about 3 seconds (which covers the Moon from Earth), approve or abort at planned hold points up to about 2 minutes, and Procedures or nothing beyond (section 5.13) | Agreed. The figures are the simulation team's. |
| How wide a newly opened family starts (section 6.7) | Agreed. Simulation document 15. The simulation team's starting choices put the uncertainty in thrust at 2 percent for flown technology, 3 for ground-tested, 5 for studied and 10 for speculative. |
| The two boundaries of the Sun's bubble are ranges that depend on direction and move with the Sun (section 6.1) | Agreed. With the real solar record the model puts Voyager 1's heliopause crossing at 118 AU against the real 121, and Voyager 2's at 123 against the real 119 (appendix C.5). The model's size was set from those crossings, so this is a fit and not a prediction. |
| The alert on an unattended flight comes only from what the vehicle's own instruments show (section 7.3) | Agreed after the adversarial review. Simulation foundations, section 4.4. The test is the same for every flight, good or bad: a caution, a gate no-go, or a trace outside the band that holds the whole trace on 99 percent of healthy flights. About one healthy flight in a hundred stops the clock for nothing. A failure with no sign stops it when it happens. For an uncrewed vehicle, each moment is when the signal reaches the Console that commands it. |
| A flight is advanced from a table only when its data would narrow no band by more than about 1 percent of the band's width (section 7.3) | Agreed after the adversarial review. Simulation foundations, section 4.4. The 1 percent is the simulation team's starting value. A new unit's first firing or flight, and any flight the player flies or supervises from its Commit, runs in full. Opening an unattended flight changes nothing in the campaign. Taking it over may move its propellant use, wear and loads by at most 5 percent, and by 1 percent on average. The figures the player reads on opening such a flight are the campaign's own, and taking over continues from exactly what was on the screen. A table flight is tested on its totals and gate readings alone. A trace found outside its band on opening is marked wherever it is drawn, and it stores nothing and stops nothing. Any flight that could come near a gate limit or a caution runs in full. |
| A flight nobody has opened shows its plan and the words "on plan" until it ends or an alert stops the clock, however it was computed (section 7.3) | Agreed. Simulation foundations, section 4.4. The design adds the age of the last report for a distant vehicle with no crew aboard. |
| A Console where a crew is commands a nearby uncrewed vehicle with the local delay (section 5.13) | Agreed after the adversarial review, with the same delay limits. It needs a working link: line of sight and enough data rate. Simulation document 05. |
| Design truth across a design change (section 5.6) | Agreed. Simulation document 15. The gap is a smooth function of the design's own numbers, so nearby designs have nearly the same gap: raising an engine's chamber pressure by 10 percent keeps a correlation of 0.98 with the old gap, and raising it by 65 percent keeps 0.61. A different propellant, engine cycle, material or shield type has a gap of its own. A new block's bands start from its tested relatives, the nearest counting most, by the same rule, so truth and belief agree. |
| A Rule may change at any time during a campaign, and design truth and hardware truth are drawn under either setting (section 8.1) | Agreed. Simulation foundations, principle 5. Simulation document 10 covers a unit that passed its hidden limit while the Rule was off. |
| A failure is named, alerted and stopped for once an instrument or a person has detected it. The stop that cannot be silenced for a crew is the onset of a storm that brings dose (sections 5.10 and 5.14). | Agreed. Simulation foundations, section 4.2. |
| Tremor and reaction time, which the simulation fixes for each person, apply only when a crew acts on its own. They never filter the player's input (section 2.3). | Agreed. Simulation foundations, section 8. |
| A rehearsal draws its design gap, unit differences and hidden limits from the agency's beliefs (section 5.8) | Agreed. Simulation foundations, section 7. |
| One-sided certification and its coverage (section 5.5) | Agreed. Simulation document 15. One band for each instrument is set so that 99 percent of healthy flights stay inside it on every trace for the whole flight. It is about 30 percent wider than a band that holds 90 percent of flights, so small faults show later: in the simulation team's example a thrust loss of 3 percent leaves the band within half a second, and a loss of 2 percent does not leave it before burnout. One clean flight certifies a Procedure for a narrow range of conditions. |
| The forecast band for the last Call (section 6.6) | Agreed. Simulation document 08. In the model the heliopause near the front of the bubble, where Voyager 1 crossed, moves by about 9 AU over a solar cycle, and the agency learns its mean distance only from its own probes (document 14). The drawn band, which holds the truth 99 times in 100, is therefore 63 years wide on a good launch window once the solar wind has been measured near Earth, 22 once this probe has crossed the termination shock, 16 if an earlier probe has crossed the heliopause, and 5.5 one year before the crossing. The two to three years given here before were a narrower kind of range, for an agency that already knew the distance. Down the tail nothing has been measured. Straight down it the model gives about 310 AU, with a band of 225 to 554 AU. For a launch in April 1961 that is a crossing in 2048, between 2023 and 2116, and it is labeled speculative. |
| Gates 2 and 3 of the first playable slice are validated against Mercury-Redstone 3 (section 12.5) | Agreed. |

One item is still open between the two: **the cost of fleets.** The simulation team's estimate is about 11 seconds of one processor core for each booster-recovery job, and both tables and full runs are needed. It stays an estimate until the architecture team measures it.

### 14.3 Between design and architecture

The architecture team has confirmed that it can build to all of the following. Several carry a condition, which this document adopts.

| What the design asked for | State |
|---|---|
| "Zero loading screens" means no loading screen between any two places inside one campaign: Bench to test stand to pad to orbit to another vehicle to the Simulator and back. Starting the game and loading a save are not covered. | Agreed, with a condition. A jump to a distant vehicle or Site is a Pull-Back that takes a moment, about two to four seconds, while the ground there is prepared. The design must not promise an instant cut to a surface the player has not targeted. |
| All five nouns are defined as data, and Consoles are generated from the Article's definition | Agreed |
| One Procedure interface serves the player's hand, checklists, scripts and the team's own agents, and the game can be played through it without rendering | Agreed |
| Deterministic replay, and shareable files for Articles, Procedures, Scenarios and replays from the first release | Agreed, with a condition. Re-running a flight from its inputs gives the identical result only on the same version of the simulation. A shared replay carries the recorded flight, which plays on any later version, and the inputs, which re-run exactly on the matching version. |
| One campaign save that grows across five releases and more than a century of game time, with a bookmark at each capstone (section 6.9) | Agreed, with a condition. Bookmarks carry forward, but a vehicle in mid-flight continues under the new version's physics. The design must not promise that a continued flight ends exactly as it would have in the older version. |
| Rewind to a Commit Gate, and ordinary saves with Permanence off (section 5.9) | Agreed, with a condition. The game keeps a limited number of gates, about 24 by default, and the flight's entry on the Manifest shows which. The middle gates of delegated flights go first, and no gate of the flight the player is on is dropped. The starting gate of every flight in progress is always kept, outside that number, in the campaign file and in named saves. A gate is up to about 10 MB, so a backup, or a copy carried to another computer, may hold fewer, and the entry says so. |
| The same choices give the same result (section 5.9) | Agreed, within one version of the game. |
| After a rewind, designs and Procedure text written since the gate survive as drafts at the Bench, with no Heritage, Envelope or certification | Agreed |
| With Permanence on, a bookmark opens only as a new campaign | Agreed. Its Chronicle says where it started, and it takes a new seed for everything drawn after the bookmark's date, as a campaign started from a reference bookmark does (section 6.9). |
| A headless playthrough of every release, which also makes the reference bookmarks (sections 6.9 and 10.1) | Agreed, with a condition. The playthrough flies a modest fleet: about 1,200 powered flights in a weekly five-hour run, by the architecture team's estimate. The campaign document must keep every capstone reachable inside that budget. |
| Planned burns in the Procedure language (section 5.3) | Agreed. The language has two forms, burn by a set amount and burn toward an aim point (architecture document 05), and the sentence view must say each plainly. |
| A certified Procedure stays certified when a new version changes its result. Its bands are recomputed, and the player is told if a margin has gone negative. | Agreed |
| Every body on the campaign document's list at one of two levels of detail in each release (section 11.1) | Agreed, with a cost. Close detail for the Moon adds about 3 GB, and release 1 then uses the whole of the architecture team's 40 GB install limit. If Earth does not pack well, land far from Sites gets coarser. |
| The world around the seat or Console is the true state, and distant views are instruments (section 9.5) | Agreed. The true picture reaches a round trip of about 0.3 seconds from the seat or Console in use, about 45,000 km, or from Earth when none is taken. |
| A player can answer no-go at any open gate (section 5.7) | Agreed. Its no-go branch runs at once. |
| A hold point is a Commit Gate that never goes by itself (sections 5.7 and 5.13) | Agreed. It stops the clock and raises an alert on any flight, delegated ones included. |
| A capture records actions, targets and conditions as steps, never stick and throttle positions (section 5.11) | Agreed |
| No multiplayer and no live language model in the shipped game | Agreed |
| Mouse and keyboard and gamepad first; sticks, throttles and head tracking supported; VR not promised | Agreed |

Nothing is open between the two at this version. Two figures are still to be measured by the architecture team: the planner's speed (section 14.2) and the cost of fleets.

### 14.4 For the later design documents

| Question | Document that should answer it |
|---|---|
| The grammar of the Procedure language, and how one text reads as sentences and edits as code | Procedure language and the Console |
| The rules that lay out a generated Console, and how far the player may rearrange it | Interface; Procedure language and the Console |
| The parameters of each Article family and what the Bench shows while they change | Articles and the Bench |
| The prerequisites for each Study | Articles and the Bench; campaign |
| The families open on day one beyond the five in section 11.2 | Campaign |
| The list of launch sites (section 9.1) | Campaign |
| The rules of Free Flight beyond section 11.2 | Campaign |
| The menu of Commitments and the workforce floor | Sites, logistics and the Manifest |
| How much a kept Commitment earns, and how its novelty or risk is measured (section 7.4) | Sites, logistics and the Manifest |
| What each kind of work costs in workforce time, what in an Article drives it, where the Bench shows it, whether the Earth-side workforce is one pool or held per Site, and which Site does a Study (section 7.4) | Articles and the Bench; Sites, logistics and the Manifest |
| Which infrastructure satellites ship in release 1 (section 7.5) | Campaign |
| Fleet tools: templates, bulk orders, exception-only alerts | Sites, logistics and the Manifest |
| The trajectory planner: its frames, the solutions it offers, and how correction allowances are set (section 5.3) | Interface; Procedure language and the Console |
| The designed path over rendezvous and docking, with an early prototype | Teaching and assists |
| Which Consoles a crewed vehicle and a Site carry, and how a crew's Console commands an uncrewed vehicle near it (section 5.13) | Procedure language and the Console; Crew; campaign for Era IV |
| The conditions an Envelope records for each kind of Procedure (section 7.3) | Record; Procedure language and the Console |
| The newcomer targets in sections 3 and 8, and who measures them | Teaching and assists; production plan |
| How far surface work in a suit goes | Crew; campaign for Era II |
| How people join the Crew (section 7.6) | Crew |
| How a crewed flight plan shows its way home, and whether a crew may ever be Committed without one (section 6.11) | Crew; campaign for Era V |
| The list of bodies, their level of detail in each release, and the selected small bodies and outer moons (section 11.1) | Campaign; art direction |
| Whether a world that is not yet landable has its air, for aerobraking and entry heating, and what happens to a crew aboard a vehicle that touches one (section 11.1) | Campaign; simulation |
| How an Inquiry closes and what grounding covers (defaults in section 7.6) | Crew; Record |
| The validation page in the Record (section 10.6) | Record; simulation |
| The voice of the Chronicle and of Inquiry reports | Record; art and audio direction |
| The reference set that defines the visual and audio bar | Art direction; audio direction |
| Each release's feel list, proposed by the creative director and approved by the executive producer (section 10.4) | Production plan |
| Hours of executive producer review per release, where newcomers come from, and the final stop-rule numbers for the slice | Production plan |
| The license ledger for every dataset, generation model and voice (section 10.5) | Production plan; architecture |
| The final order in which release 1 shrinks if it runs over (section 11.2) | Production plan |
| How the player is shown a band that an update has recomputed on a certified Procedure (section 14.3) | Interface; Record |

## Appendix A. Glossary

### A.1 How to read this glossary

One entry per canonical term, in alphabetical order that ignores a leading "the". Each is the short form of a rule, and the last column names the section that owns it.

- A later document must use each term with this meaning, spelling and capitals, and must not coin a synonym.
- A capital marks the defined meaning. The rewind rule and the one-seat rule are not among the Rules.
- An opening "Noun", "Place", "Help" or "Rule" names the term's list (sections 2.3, 2.5 and 8.1).
- The simulation team's own terms are defined in `docs/simulation/`, not here.

### A.2 Terms

| Term | Definition | Section |
|---|---|---|
| **alert** | What an Attention Point raises. The player is alerted, never called. On an unattended flight it comes from what the vehicle's own instruments show. | 5.14, 7.3 |
| **Almanac** | An optional Chronicle page giving the real dates of real firsts. Never a score. | 6.8 |
| **Article** | Noun. Anything engineered. Parametric, generated from its definition, with families, blocks and serial numbers. An Article may be built from other Articles. | 2.3 |
| **Atlas** | Part of the Record: what the agency knows about the worlds, the Sun and the weather. Forecasts come from it. | 2.3 |
| **Attention Point** | A moment that needs the player. Run Ahead stops the clock there. | 5.14 |
| **band** | The uncertainty of a prediction. New information narrows it. On a trace it holds the whole trace on 99 percent of healthy flights, and it is the one band the Line draws and the rules read. | 5.5 |
| **Bench** | Place. Where the player designs Articles and Procedures. | 2.5 |
| **block** | A design revision of an Article. It keeps Heritage on the subsystems the change did not touch. | 2.3 |
| **bookmark** | A saved point the game keeps at each capstone. Each release also ships a reference bookmark for every earlier era, so a player can start at any installed era. With Permanence on, a bookmark opens only as a new campaign with a new seed for what comes after. | 6.9 |
| **boundary** | One of six thresholds on the journey outward, each removing one protection. Five are physical places, and the player's own attention is not. | 6.1 |
| **the Call** | The player's one explicit prediction, made on the world itself at a first or a Commit Gate. The plan is the default Call. | 5.4 |
| **capacity** | What the agency has, which can be lost and rebuilt: workforce, Sites, built Articles, stores and Crew qualifications. Never called progress. | 2.3 |
| **capstone** | Each era's gating achievement: the prerequisite in the Record for the next era's Studies. Dates do not gate eras. | 6.9 |
| **certified** | A Procedure is certified on an Article block for an Envelope. A flight certifies it when it succeeded, passed no gate on an override, and reality was no worse than the bad edge of the band on any quantity a limit depends on. A certification is never withdrawn. | 5.11 |
| **Checkride** | Help. A test in the Simulator that removes teaching and grants nothing. | 8.6 |
| **Chronicle** | Part of the Record: what the program has done, written as it happens. | 2.3 |
| **clean** | Said of a flight or test that succeeded and passed no gate on an override, with reality no worse than the bad edge of the band on any quantity a limit depends on. A clean flight certifies. | 5.11 |
| **Commit** | The one verb. The player makes what they predicted irreversible. | 2.4 |
| **Commit Gate** | A go/no-go point with gate limits set beforehand. A shipped Procedure arrives with them set, and the player may change them. A stand test has one to three, and an ascent or a descent three to seven. | 5.7 |
| **Commitment** | A dated goal the player publishes, which is a Commit. Keeping it grows the Earth-side workforce, and missing it shrinks it toward a floor. | 7.4 |
| **Console** | Place. Where the player operates Articles and Procedures, in rehearsal or for real. Also one generated panel ("a Console"). A cockpit is a Console inside the vehicle. Consoles stand on Earth and wherever named Crew are. | 2.5, 5.13 |
| **Copilot** | Help. Flies any axis or phase by visibly moving the real controls. | 8.3 |
| **Crew** | Noun. Named people with service records, qualifications, lifetime dose budgets and careers. In lowercase, "a crew" is the people aboard one vehicle. | 2.3 |
| **delegated flight** | A certified Procedure running inside its Envelope on the program's authority: the Manifest schedules it and the player does not Commit each time. A table may advance it but never decides a failure. | 5.11, 7.3 |
| **design truth** | The gap between a design's calculated performance and its real one. Every unit of the design shares it, the campaign seed fixes it, and neither copying the design nor a small change to it redraws it. | 5.6 |
| **Envelope** | The conditions under which an Article block, or a Procedure on an Article block, has been demonstrated. A Procedure's Envelope records the block, whether a crew was aboard, and every condition its bands depend on. Bands are narrow inside it and wide outside, and it widens only by demonstration. | 5.5, 7.3 |
| **era** | One of five campaign stages: Fire, Moon, Cadence, Worlds, Heliopause. Each asks one question. | 6 |
| **family** | A parametric set of design rules for Articles, not a list of parts. | 2.3 |
| **first** | Any test or flight that no certified Procedure covers, even with a waiver. The first flight of a Procedure with a crew aboard is one, and so is a flight inside the Envelope whose worst case no longer clears every limit on the Margin Sheet. A first runs only on the player's own Commit. | 5.11 |
| **flight** | A Procedure run for real. In the delegation contract (section 7.3) the word also covers a stand test and a supply route. A long mission is several Procedures run in turn, and each is judged on its own part. | 5.11, 7.3 |
| **Free Flight** | A sandbox on any date with everything unlocked. Its Record never enters a campaign. | 11.2 |
| **gap** | The difference between a prediction and what happened. The player traces it to a physical cause. | 5.3 |
| **hand-over** | The step at which a certified Procedure becomes delegated. Any Procedure can be handed over, not only a flight. | 5.12 |
| **hardware truth** | Each unit's true strength and flaws, fixed when it is built and never rerolled. It includes the unit's hidden limits. | 5.6 |
| **Help** | The list of assists. Each changes the work, never the outcome, at any time with no penalty. | 8.1 |
| **Heritage** | Part of the Record: what the agency knows about its hardware and Procedures, including every Envelope. | 2.3 |
| **hold point** | A Commit Gate that a Procedure places where the vehicle can wait. It does not go by itself, so a Console up to about 2 minutes away by round trip can approve or abort there. | 5.7, 5.13 |
| **Inquiry** | Part of the Record: why a thing failed. It opens when the player accepts a loss. By default it closes when they accept a finding and Commit to a corrective action. | 2.3, 7.6 |
| **Last Good Moment** | The last moment at which a different action, among those the flight itself offered, could still have avoided the outcome. The Why trace marks it. | 5.10 |
| **Laws** | The list of things that never change, such as true scale and light-time delay. | 8.1 |
| **light-time reach** | A round trip between a vehicle and the Console that commands it short enough for the action in question: about 0.3 seconds to fly by hand, about 3 seconds to move and wait, about 2 minutes to approve or abort at a hold point. | 5.13 |
| **limit** | Three kinds, always named. A gate limit is set on a Procedure at a Commit Gate, by the player or by default. A limit on the Margin Sheet is a design value of the Article that a margin is measured against. A hidden limit is part of a unit's hardware truth. Where the certification rule says "a limit", it means every gate limit and every limit on the Margin Sheet. | 5.7, 5.11 |
| **the Line** | The predicted trace, with its band, that every instrument draws beside the live one. | 5.3 |
| **the Long Shot** | The small probe launched on an escape trajectory as Era I's finale. It has no private rules and can go silent or be lost. | 6.10 |
| **lucky escape** | A flight that was worse than the predicted worst case and survived anyway. It does not certify, and it widens the band. | 5.11 |
| **Manifest** | Place. Where the player schedules Sites, Crew, windows and the clock, and founds and expands Sites. | 2.5 |
| **Margin Sheet** | The one sheet every Article has: mass, propellant, power, heat, consumables, dose, wear. Each line carries the limit the design sets for it. | 2.3 |
| **one-seat rule** | The player can fly one thing at a time, and everything else runs on Procedures. Nothing forbids two firsts from overlapping. | 5.12 |
| **Permanence** | Rule, off by default. On, it leaves one continuous save and no rewind. | 8.1 |
| **Procedure** | Noun. Anything done over time, in one language that reads as sentences and edits as code. | 2.3 |
| **Pull-Back** | One continuous move from a switch to the vehicle, its orbit and the whole Solar System. It joins the four places. | 2.5 |
| **Record** | Noun and place. What came back: what the agency knows and has proven. It is the only form of progress, cannot be lost, and is where the player understands what happened. | 2.3 |
| **reference Procedure** | Help. A conservative shipped Procedure for a hard maneuver. It costs real propellant margin. | 8.3 |
| **reference vehicle** | A finished vehicle from the small shipped library. Importing one into a campaign is Help. | 8.1, 11.2 |
| **release** | One of five shipped stages of the game, one per era. Each is complete and contains the whole journey to the heliopause. | 11.1 |
| **rewind rule** | With Permanence off, the player may rewind a real test or flight to any of its Commit Gates still kept. The whole campaign returns to that moment, the rewound time leaves nothing in the Record, and nothing is rerolled. | 5.9 |
| **route** | A delegated Procedure on a schedule between two Sites. | 7.3 |
| **Rules** | The four settings chosen when a campaign starts: Permanence (default off), hardware surprises (on), navigation errors (on) and pace (standard). Each may be changed later. A change applies from that moment, and the Chronicle notes it. | 8.1 |
| **Run Ahead** | Advances the clock to the next Attention Point, never to a menu. | 5.14 |
| **Scenario** | A saved starting situation made of the five nouns. It is not a noun. | 2.2 |
| **serial number** | One built unit of an Article, with its own hardware truth, wear and biography. | 2.3 |
| **the Simulator** | Free, unlimited rehearsal that runs on what the agency believes, with a different random seed. | 5.8 |
| **Site** | Noun. A place where Articles are put to work: its own fixed works, and the stores, throughput, queue and workforce around them. | 2.3 |
| **standing orders** | A Procedure left with a vehicle or crew too far away for timely commands or help. | 2.3 |
| **Study** | Workforce time, with prerequisites in the Record, that opens a family, or a technology within one, for design, with wide bands. | 6.7 |
| **Take the Seat** | The player goes to where a crew is, aboard any crewed vehicle or at a Site with named Crew, at any moment, and acts through a named Crew member. | 5.13 |
| **technology status label** | The real-world status of a family, or of a technology within one: flown, ground-tested, studied or speculative. Nothing the player does changes it. | 6.7 |
| **throughput** | The rate at which a Site's facilities pass work. | 7.4 |
| **waiver** | Raised by the program when a certified Procedure would run outside its Envelope and the worst case inside the wider band still clears every limit on the Margin Sheet. Signing it is a Commit. | 5.11 |
| **Watch Bill** | The player's Procedure that says what alerts them. | 5.14 |
| **Why trace** | The Record's explanation of a failure, in templated plain language from the simulation's event log, as far as the instruments' readings reached the agency. | 5.10 |
| **workforce** | The labor at a Site. Work is paid for in workforce time, not money. | 7.4 |

## Appendix B. Decision log

This log records which ideas the design adopted, which it rejected, and why, so that no later document brings back a rejected idea under a new name.

Six concepts came first: A (engineer), B (pilot), C (house), D (director), E (newcomer) and F (minimalist). Three judges scored them blind, and all three chose F as the base. The reasons below are the judges' reasons, shortened. Rows marked "editors' review" came from the editors' review of this document, and rows marked "adversarial review" from the review described in section 0.5. Their reasons are the creative director's.

### B.1 How to use this log

- The section named in each row owns the rule. If a row and its section differ, the section wins.
- A later document must not reintroduce an idea from B.3 under any name. Reopening one means changing this document first.
- The cut list (section 11.3) and what the pillars rule out (section 2.1) bind in the same way.
- "Split" marks an idea on which the judges disagreed and the creative director decided.
- A quoted phrase in B.3 is a concept's or a judge's wording, not a canon term.
- An adopted row can still await the executive producer (section 14.1).

### B.2 Adopted

| Idea, as adopted | From | Why |
|---|---|---|
| Five complete releases, each containing the whole journey to the heliopause. The Long Shot launches as Era I's finale (sections 6.10 and 11.1). | F | Every release is a finished game, and the first already keeps the title's promise. |
| A closed content contract with cut and faked lists (sections 2.2 and 11). | F | One data model stops agent-built work from forking, and later documents can be checked against it. |
| The Line and the Call (sections 5.3 and 5.4). | F (Line), E (Call) | Prediction needs no separate step on the Line and takes seconds as a Call. The gap is a number agents can test. |
| Bands and Envelopes in place of a tech tree, and a Simulator that runs on belief (sections 5.5 and 5.8). | A, B, C, F | Testing becomes the rational move, and knowledge replaces reliability dice. |
| The Why trace, the Last Good Moment, and instrumentation as a design choice (section 5.10). | A, E | It teaches the fix, and every chain can be checked against the simulation's event log. |
| Commit Gates, on a Console generated from the Article (sections 2.3 and 5.7). | B | Tension comes from rules and numbers, and a cheap design decision becomes a caution light in flight. |
| The Copilot, and a clock rate earned by a quiet ship (sections 5.14 and 8.3). | B | Newcomers learn by watching guidance fly. One rule covers a short coast and a six-year cruise. |
| The one-seat rule, Take the Seat, and certification for an Envelope, with a waiver or a first outside it (sections 5.11 to 5.13 and 7.3). | D | Fleets and colonies grow out of flying, not beside it. Any crewed flight stays open to the player's hands, and delegation is legible and hard to exploit. |
| The Manifest, Run Ahead, Commitments, and no money (sections 2.2, 5.14 and 7.4). | D, F | A published date gives lateness a cost without cash. |
| Named Crew with careers and dose budgets, and the solar cycle as the campaign's season (sections 7.6 and 7.8). | D | Human stakes for the price of text. Space weather gets a rhythm that can be forecast. |
| Serial numbers, teardown, and blocks that keep Heritage on untouched subsystems (sections 2.3 and 6.4). | A, D | Reuse becomes a story about booster seven, and tinkering is not punished. |
| One Procedure language for hands, checklists and scripts (section 2.3). | A, B, E, F | One interface serves the cockpit, delegation and the agents' test harness. |
| The Pull-Back (section 2.5). | E | Planning and uncrewed flight carry most of the game after the Moon, and a cockpit cannot show them. |
| The boundary ladder, and science as reconnaissance (sections 6.1 and 7.5). | C | Eras get boundaries that players can check, five of the six physical, and robots get a reason to go first. |
| Reference Procedures that pay for caution in real propellant. The player's own Procedures never pay (section 8.3). | F | Anyone can finish, and flying well is rewarded in spare margin. |
| Checkrides, Plain, Working or Raw wording, the accessibility floor and technology status labels (sections 6.7 and 8). | E | Veterans skip the teaching, newcomers read sentences, and fusion carries an honest label. |
| The rewind rule, with design truth, hardware truth, crew tolerances and campaign weather never rerolled (section 5.9). | F | One loss cannot destroy a campaign, and a rewind never changes what a unit is. |
| History as the oracle, reference vehicles as the regression suite, headless completion, the feel list and real newcomers (section 10). | A, E, F | Agents work best against an outside reference and cannot stand in for newcomers. |
| A suborbital first slice in three gates with stop rules (section 12). | B, E (size, stop rules), a judge (gates) | A failed gate names the idea that failed, before orbit is built. |
| A slow clock, down to a quarter speed, as Help in real flights and in the Simulator (sections 5.14 and 8.1). | E; editors' review | It changes the work and not the outcome. E proposed it partly for motor accessibility. |
| Reference bookmarks for every earlier era in each release, taken from the team's own headless playthrough (section 6.9). | Editors' review | A player can start at any installed era. That is how a veteran skips one, since Checkrides grant nothing (section 8.6). |
| Trajectories are planned as predicted paths with correction burns, in gravity summed from every body at all times (section 5.3). | Simulation team; editors' review | It is how real flights are navigated, and it turns course correction into the same act as everything else: predict, Commit, find out. |
| Navigation errors as a campaign Rule, not Help (section 8.1). | Editors' review | It changes where a vehicle goes, and Help may only change the work. |
| Every era adds at least one new kind of flight worth flying by hand (sections 6.2 to 6.6). | Editors' review | It answers the risk that late eras feel like early ones with bigger numbers (section 13.1). |
| Design truth as a fourth place where chance enters (section 5.6). | Simulation team | A design's real performance differs from the calculated one in every unit alike, and that is what a first static fire finds out. |
| An alert on an unattended flight comes only from what its own instruments show (section 7.3). | Adversarial review | An alert drawn from hidden hardware truth would tell the player more about a delegated flight than about a watched one. |
| A Console stands wherever named Crew are, and commands a nearby uncrewed vehicle with the local delay (section 5.13). | Adversarial review | The light-time Law is about the distance between sender and receiver. It is one more reason crews go. |
| Assemblies: an Article may be built from other Articles (section 2.3). | Adversarial review | Engines under capsules and ships laid down at a shipyard both rely on it, and Heritage has to be kept with the part. |
| Three named kinds of limit, and a certification test that reads every gate limit and every limit on the Margin Sheet (sections 5.7 and 5.11). | Adversarial review | Otherwise a player could make certification easier by setting fewer limits. |
| Every body on a fixed list, at one of two levels of detail in each release (section 11.1). | Adversarial review | Release 1 cannot owe a close view of every moon in the Solar System. |

### B.3 Rejected

| # | Idea | From | Why it was rejected | What we do instead |
|---|---|---|---|---|
| 1 | Permanent loss with no rewind, as the only mode | B, D, E | Some lost crews will be the game's own defects, and a loss forty hours in ends a campaign. Split: one judge wanted permanence as the default, with a return on offer. | Permanence is a Rule, off by default (sections 5.9 and 8.1). |
| 2 | A rewind that keeps the lost flight's data | F | With the data kept, a real flight is a free test. Split: two judges would have kept the attempt in the Record. Discarding it is deliberate. | Accept the loss and the Record keeps all the data, or rewind and it keeps none. The player sees what happened before choosing (section 5.9). |
| 3 | Certification by a fixed count such as three clean flights, a hand-flown flight required before automation, or a ban on "unearned autopilots" | B, D, F | A fixed count invites three identical launches. At true scale most ascents will be flown by guidance, and newcomers learn by watching it. | One clean flight certifies a narrow Envelope, however it was flown, and doing better than predicted is fine. Only running on the program's authority is earned (section 5.11). |
| 4 | A formal Call before every action, and "Confidence", a currency that buys thinner margins | E | The first is paperwork by the fiftieth burn. The second is a points shop that grades the player, and margins are physical. | Prediction is ambient on the Line. Calls come at firsts and Commit Gates, and the gap is never scored (sections 5.3 and 5.4). |
| 5 | No term, gauge or equation shown before its problem, as a hard rule | E | It cannot coexist with a Console that exposes every switch, or with veterans who want Raw data. | Feel it, then see it, then number it is the default layering, never a gate (section 8.4). |
| 6 | Cause chains built only from the player's own instruments, or written as free prose | A, E | To a newcomer a blank is an unexplained explosion. One confident false explanation destroys trust. | The failed component and the moment are always free. Wording is templated from the event log (section 5.10). |
| 7 | No stand-in of any kind for vehicles nobody is watching | A | It guarantees a performance wall or a broken pillar when the player owns the most machines. | The delegation contract, under which no failure is ever taken from a table (section 7.3). Stand-ins with private rules stay ruled out (section 2.1). |
| 8 | Parameter ranges that open only as far as test data | F | It is a tech tree in disguise. Split: one judge wanted to adopt it. | Any design may be drawn inside what a Study has opened. Outside the Envelope its bands are wide (sections 5.5 and 6.7). |
| 9 | Reliability as a number, or delegated outcomes drawn from a reliability record | C, D | A per-flight chance of success is a die, however it is worded. | No chance of success is shown for any part or flight, and no random failure rate is applied. Chance enters in four places only (section 5.6). |
| 10 | The Manifest as the first screen | D | It is the wrong first screen for three of the four player types. | It appears at the first hand-over as a short schedule, and grows with the second simultaneous obligation (section 6.2). |
| 11 | The crossing date as the only score, and a "ghost" that judges the player's dates against real ones | C, D | Both push players to rush and to skip tests and side goals. | No score. Real dates of real firsts appear only on the Almanac, an optional page (section 6.8). |
| 12 | Every era closes only when its hard thing is delegated | D | It makes automation compulsory for players who want to hand-fly. Split: two judges favored it. | An era's capstone is the prerequisite for the next era's Studies. Era I's is the first crewed orbit and return, and only Era III's names delegated routes (section 6.9). |
| 13 | "The cockpit is the interface" as a pillar: no overlays or map, reach and sight lines as design constraints, a human sign-off on every cockpit | B | Planning and fleets need a map and a schedule. Reach and sight lines are a separate ergonomics simulator. Nobody can sign off a panel for every player design. | The cockpit is a Console inside the vehicle, and the Console is one of four places (section 2.5). Feel is judged on the feel list (section 10.4). |
| 14 | Generations of pilots who inherit a "Logbook" | B | It is character content, and it competes with the program as the thing that continues. | The player is the program, with no avatar. Named Crew have careers, and the Chronicle keeps the history (sections 1.3, 7.6 and 9.3). |
| 15 | No characters, and a first release without a crew or a true cockpit | F | Nobody mourns a Margin Sheet, and the fantasy includes the seat (section 1.3). | Crew is one of the five nouns, the cockpit is a generated Console, and crews fly in Era I (sections 2.3 and 6.2). |
| 16 | The Long Shot's crossing as a reward for decades of warp | F | As a wait, it is the weakest possible ending for the first release. | Run Ahead carries the player through decades of decisions about power and instruments. The Long Shot can be lost, and the crossing belongs to whichever of the player's machines reads it first (section 6.10). |
| 17 | Seven eras, with the outer planets as their own | C | With the rest of C's plan it cannot be shipped. The outer planets' new problem is mostly dimmer sunlight. | Five eras. The outer planets fold into Era V (section 6.6). |
| 18 | A first slice with orbit, a station or a booster landing | A, C, D, E, F | With everything in one slice, a failure does not say which idea failed. | "Stand to Splashdown", suborbital, in three gates (section 12). |
| 19 | Veterans whose experience widens an Envelope | D; editors' review | It widens an Envelope without a demonstration, against the definition. One judge had adopted it. | An Envelope widens only by demonstration. A veteran at a Console or in command of a Site widens none (sections 5.5 and 7.6). |
| 20 | A change to a Rule that applies only to units built afterward | Adversarial review | It leaves a mixed fleet whose units obey different rules, and the Chronicle's line about the change no longer says what the campaign is. | A change applies from that moment to every unit and flight, and design truth and hardware truth are kept under either setting (section 8.1). |

## Appendix C. Reference facts

This appendix holds the real-world numbers and dates the document quotes: the name and the spine (section 1), the boundary ladder (section 6), the slice's reference flight (section 12) and the starting list for the Almanac (section 6). It records facts, not design decisions.

### C.1 How to use this appendix

- Every row has a source and a status. **Verified** means the value was read on 25 December 2026 on the linked page or a stored copy of it. **Verified (computed)** means the value is arithmetic on verified values. **Not verified** means a later document must not use the row until it is confirmed. Every row in this version is verified.
- A later design document must cite a row here and must not quote a real-world number from memory. A missing number must be verified and added here, with its source, before it is used.
- Player-facing text may round a row but must not state it more sharply than the row does. "About 120 AU" is supported. "The heliopause is at 120 AU" is not.
- Dates are UTC. Where the date at the launch site differs, the row gives both.
- The simulation's constants and acceptance figures are in `docs/simulation/` and are not restated here.

### C.2 Boundaries and distances

| Boundary | Where it is | Source | Status |
|---|---|---|---|
| Kármán line | 100 km altitude by the international (FAI) definition. The United States military and NASA use 50 miles, about 80 km. | [Space.com](https://www.space.com/karman-line-where-does-space-begin), [Wikipedia](https://en.wikipedia.org/wiki/K%C3%A1rm%C3%A1n_line) | verified |
| Inner radiation belt | About 1,000 to 12,000 km altitude. Its lower edge can fall to roughly 200 km at the South Atlantic Anomaly. | [Wikipedia](https://en.wikipedia.org/wiki/Van_Allen_radiation_belt) | verified |
| Outer radiation belt | About 13,000 to 60,000 km altitude | [Wikipedia](https://en.wikipedia.org/wiki/Van_Allen_radiation_belt) | verified |
| Dayside magnetopause | About 10 Earth radii from Earth's center, which is about 64,000 km (computed). NASA gives 10.5 on average. Typical range 6 to 15. A strong solar wind pushes it inside geosynchronous orbit, at 6.6 radii, a few times a year. | [NOAA](https://www.spaceweather.gov/phenomena/earths-magnetosphere), [NASA](https://pwg.gsfc.nasa.gov/Education/wmpause.html), [Wikipedia](https://en.wikipedia.org/wiki/Magnetopause) | verified |
| Earth's equatorial radius | 6,378 km | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html) | verified |
| Earth's Hill sphere | 1.47 million km (0.0098 AU), about 1.5 million km. The limit for staying in orbit around Earth at all. | [Wikipedia](https://en.wikipedia.org/wiki/Hill_sphere) | verified |
| Earth's sphere of influence | 0.929 million km from Earth's center. The simulation team's own figure is about 925,000 km (`docs/simulation/`). This is the marker the player sees for the edge of Earth's neighborhood (section 6.1): the distance at which trajectory planning switches from Earth to the Sun as the main body. No force changes there. | [Wikipedia](https://en.wikipedia.org/wiki/Sphere_of_influence_%28astrodynamics%29) | verified |

The termination shock and the heliopause are in C.5.

### C.3 One-way light time

Light time is distance divided by the speed of light, 299,792.458 km/s. One AU is 149,597,870.7 km ([Wikipedia](https://en.wikipedia.org/wiki/Astronomical_unit), verified). Distances are read from the source. Every light time is computed from them.

| To | Distance from Earth | One-way light time | Source | Status |
|---|---|---|---|---|
| The Moon | 384,400 km mean (363,300 to 405,500 km) | 1.28 s (1.21 to 1.35 s) | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html) | verified (computed) |
| Mars | 54.6 to 401.4 million km | 3.0 to 22.3 min | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html) | verified (computed) |
| Jupiter | 588.5 to 968.5 million km | 32.7 to 53.8 min | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html) | verified (computed) |
| Saturn | 1,205.5 to 1,658.6 million km | 67.0 to 92.2 min | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html) | verified (computed) |
| 120 AU | 17.95 billion km from the Sun | 16.6 h. Earth's position in its orbit changes this by at most 8.3 min. | [Wikipedia](https://en.wikipedia.org/wiki/Astronomical_unit) | verified (computed) |
| 105 to 125 AU, the game's range for the heliopause in the directions the Voyagers took (section 6.1) | 15.7 to 18.7 billion km from the Sun | 14.6 to 17.3 h, which is more than half a day | [Wikipedia](https://en.wikipedia.org/wiki/Astronomical_unit) | verified (computed) |

### C.4 Sunlight

Values are at each planet's mean distance from the Sun.

| At | Sunlight | Fraction of Earth's | Source | Status |
|---|---|---|---|---|
| Earth | 1,361.0 W/m² | 100% | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html) | verified |
| Mars | 586.2 W/m² | 43.1%. Across its orbit, 36 to 52% (computed). | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html) | verified |
| Jupiter | 50.26 W/m² | 3.7% | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html) | verified |
| Saturn | 14.82 W/m² | 1.1% | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html) | verified |
| 120 AU | 0.09 W/m² | 0.007%, by the inverse-square law | [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html) | verified (computed) |

A flown example: the Juno orbiter's solar arrays could make about 14 kW at Earth's distance and about 500 W at Jupiter ([JPL](https://www.jpl.nasa.gov/news/nasas-juno-spacecraft-breaks-solar-power-distance-record), verified).

### C.5 The Voyager crossings

| Fact | Value | Source | Status |
|---|---|---|---|
| Launches | Voyager 2 on 20 August 1977. Voyager 1 on 5 September 1977. | [Wikipedia](https://en.wikipedia.org/wiki/Voyager_2), [Wikipedia](https://en.wikipedia.org/wiki/Voyager_1) | verified |
| Termination shock, where the solar wind drops abruptly below the speed of sound | Voyager 1 in December 2004 at 94 AU. Voyager 2 in August 2007 at 84 AU. | [NASA](https://science.nasa.gov/mission/voyager/interstellar-mission) | verified |
| Heliopause, Voyager 1 | 25 August 2012 at 121 AU, 35.0 years after launch (computed). NASA's mission page says "about 122 AU". | [Wikipedia](https://en.wikipedia.org/wiki/Heliosphere), [NASA](https://science.nasa.gov/mission/voyager/interstellar-mission) | verified |
| Heliopause, Voyager 2 | 5 November 2018 at 119 AU, 41.2 years after launch (computed) | [Nature Astronomy](https://www.nature.com/articles/s41550-019-0929-2/) | verified |
| What the instruments showed | Particles from the Sun fell sharply. Galactic cosmic rays rose and stayed high. The plasma outside was denser and colder. The magnetic field just outside was parallel to the field inside, so its direction did not mark the crossing. | [NASA](https://www.nasa.gov/solar-system/voyager-2-illuminates-boundary-of-interstellar-space/) | verified |
| Instrument choice | Voyager 1's plasma instrument stopped working in 1980, so its crossing was confirmed later, by its plasma wave instrument. | [NASA](https://science.nasa.gov/mission/voyager/interstellar-mission) | verified |
| The boundary moves | The probes crossed at different distances and at different points in the roughly 11-year solar cycle. Scientists expect the heliopause to move in and out with the Sun's activity. The source gives no range. | [NASA](https://www.nasa.gov/solar-system/voyager-2-illuminates-boundary-of-interstellar-space/) | verified |
| Shielding | The heliosphere keeps out more than 70% of cosmic-ray radiation | [NASA](https://www.nasa.gov/solar-system/voyager-2-illuminates-boundary-of-interstellar-space/) | verified |
| Direction of each crossing | Voyager 1 left close to the front of the heliosphere, relative to the bubble's movement through space. Voyager 2 left closer to the flank. | [NASA](https://www.nasa.gov/solar-system/voyager-2-illuminates-boundary-of-interstellar-space/) | verified |
| The only craft outside | Voyager 1 and Voyager 2 are the only spacecraft to have operated outside the heliosphere. | [NASA](https://science.nasa.gov/mission/voyager/interstellar-mission) | verified |
| Pioneer 10's last signal | Received on 23 January 2003, when the probe was 12.2 billion km from Earth. NASA gives that as about 80 AU, and it is 81.6 AU (computed). Its radioisotope generators had decayed too far to power the transmitter. Its launch mass was 258 kg. | [NASA](https://science.nasa.gov/mission/pioneer-10), [Wikipedia](https://en.wikipedia.org/wiki/Pioneer_10) | verified |
| One light-day from Earth | Voyager 1 on 18 November 2026, at 25.9 billion km and about 61,000 km/h, which is about 3.6 AU a year (computed) | [JPL](https://www.jpl.nasa.gov/news/nasas-voyager-1-makes-history-reaching-one-light-day-from-earth/) | verified |

### C.6 Real firsts

The Flight column identifies the real flight so the row can be checked. The Almanac, the validation page and the credits may name it as a plain citation (section 9.7). It is not game content anywhere else. The first two rows predate the campaign's start date (section 6.8).

| First | Date (UTC) | Flight | Source | Status |
|---|---|---|---|---|
| Liquid-propellant rocket flight | 16 March 1926 | Goddard's rocket, Auburn, Massachusetts | [Wikipedia](https://en.wikipedia.org/wiki/Robert_H._Goddard) | verified |
| Object known to pass 100 km | 20 June 1944 | V-2 MW 18014, apogee 176 km | [Wikipedia](https://en.wikipedia.org/wiki/MW_18014) | verified |
| Artificial satellite | 4 October 1957 (5 October local) | Sputnik 1 | [Wikipedia](https://en.wikipedia.org/wiki/Sputnik_1) | verified |
| Radiation belts detected | Launched 1 February 1958 (31 January local) | Explorer 1 | [Wikipedia](https://en.wikipedia.org/wiki/Explorer_1) | verified |
| Spacecraft to reach escape velocity and pass the Moon | Launched 2 January 1959. Passed the Moon 4 January 1959. | Luna 1 | [Wikipedia](https://en.wikipedia.org/wiki/Luna_1) | verified |
| Capsule recovered from orbit | 11 August 1960 | Discoverer 13, recovered from the Pacific Ocean | [Space.com](https://www.space.com/space-exploration/aug-11-1960-1st-object-successfully-recovered-from-orbit), [Wikipedia](https://en.wikipedia.org/wiki/Discoverer_13) | verified |
| Human in orbit | 12 April 1961 | Vostok 1 | [Wikipedia](https://en.wikipedia.org/wiki/Vostok_1) | verified |
| Spacewalk | 18 March 1965 | Voskhod 2. Alexei Leonov spent 12 minutes outside. | [Astronomy](https://www.astronomy.com/today-in-the-history-of-astronomy/march-18-1965-the-first-spacewalk/) | verified |
| Crewed rendezvous | 15 December 1965 | Gemini 6A with Gemini 7 | [NASA](https://nasa.gov/history/55-years-ago-the-spirit-of-76-the-first-rendezvous-in-space) | verified |
| Soft landing on the Moon | 3 February 1966 | Luna 9 | [Wikipedia](https://en.wikipedia.org/wiki/Luna_9) | verified |
| Docking | 16 March 1966 | Gemini 8 with an Agena target | [NASA](https://www.nasa.gov/history/55-years-ago-gemini-viii-the-first-docking-in-space/), [Wikipedia](https://en.wikipedia.org/wiki/Gemini_8) | verified |
| Crew to leave low Earth orbit and reach the Moon | Launched 21 December 1968. Entered lunar orbit 24 December 1968. | Apollo 8 | [Wikipedia](https://en.wikipedia.org/wiki/Apollo_8) | verified |
| Crewed lunar landing | 20 July 1969 | Apollo 11 | [Wikipedia](https://en.wikipedia.org/wiki/Apollo_11) | verified |
| Space station | Launched 19 April 1971 | Salyut 1 | [Wikipedia](https://en.wikipedia.org/wiki/Salyut_1) | verified |
| Soft landing on Mars | 2 December 1971 | Mars 3. Its transmission stopped after about 20 s. | [Wikipedia](https://en.wikipedia.org/wiki/Mars_3) | verified |
| Jupiter flyby, and first spacecraft on a trajectory out of the Solar System | Launched 3 March 1972 (2 March local). Closest approach 4 December 1973 (3 December local). | Pioneer 10 | [NASA](https://science.nasa.gov/mission/pioneer-10), [Wikipedia](https://en.wikipedia.org/wiki/Pioneer_10) | verified |
| Working Mars lander | 20 July 1976 | Viking 1 | [Wikipedia](https://en.wikipedia.org/wiki/Viking_1) | verified |
| Saturn flyby | 1 September 1979 | Pioneer 11 | [NASA](https://science.nasa.gov/mission/pioneer-11) | verified |
| Flight of a crewed orbital vehicle built to be reused | 12 April 1981 | Columbia, on its first flight | [NASA](https://www.nasa.gov/centers/marshall/history/this-week-in-nasa-history-first-space-shuttle-mission-sts-1-launches-april-12-1981.html) | verified |
| Reflight of a crewed orbital vehicle | 12 November 1981 | Columbia, on its second flight | [Wikipedia](https://en.wikipedia.org/wiki/STS-2) | verified |
| Uranus flyby, then Neptune flyby | 24 January 1986, then 25 August 1989 | Voyager 2 | [Wikipedia](https://en.wikipedia.org/wiki/Voyager_2) | verified |
| Rocket to reach space and land under its own power | 23 November 2015 | New Shepard, apogee 100.5 km | [Guinness World Records](https://www.guinnessworldrecords.com/world-records/506600-first-controlled-landing-by-a-suborbital-rocket) | verified |
| Landing of an orbital rocket's first stage | 22 December 2015 (21 December local) | Falcon 9 flight 20 | [Wikipedia](https://en.wikipedia.org/wiki/Falcon_9_flight_20) | verified |
| Reflight of an orbital-class first stage | 30 March 2017 | The SES-10 launch | [Wikipedia](https://en.wikipedia.org/wiki/SES-10) | verified |
| Booster caught by its launch tower | 13 October 2024 | Starship flight test 5 | [Wikipedia](https://en.wikipedia.org/wiki/Starship_flight_test_5) | verified |

The first playable slice's reference flight (section 12) is not a first, so it is not in the table. Mercury-Redstone 3 flew on 5 May 1961, crewed and suborbital, with an apogee of 187.5 km and a flight time of 15 min 22 s ([NASA](https://www.nasa.gov/history/60-years-ago-alan-shepard-becomes-the-first-american-in-space/), [Wikipedia](https://en.wikipedia.org/wiki/Mercury-Redstone_3), verified).

### C.7 The waits in the spine

Section 1.6 uses round figures for how long each wait lasts. These are the real flights behind them.

| Wait, as section 1.6 words it | A real flight | Source | Status |
|---|---|---|---|
| Nine minutes to orbit | The Space Shuttle's main engines cut off 8 minutes 30 seconds after liftoff. | [Wikipedia](https://en.wikipedia.org/wiki/Space_Shuttle) | verified |
| Three days to the Moon | Apollo 11 lifted off on 16 July 1969 at 13:32:00 and began lunar orbit insertion on 19 July at 17:21:50, which is 75 hours 50 minutes, or 3.2 days. | [NASA](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11i_Timeline.htm) | verified |
| Months to Mars | The Perseverance rover launched on 30 July 2020 and landed on 18 February 2021, which is 203 days, or about seven months (computed). | [NASA](https://science.nasa.gov/blogs/perseverance-mars-rover/2020/07/30/successful-launch-sends-perseverance-on-seven-month-journey-to-mars) | verified |
| Decades to the edge | Voyager 1 took 35.0 years to reach the heliopause and Voyager 2 took 41.2 (C.5). | C.5 | verified (computed) |

The three seconds on the test stand is a design figure for the game's first firing, not a real-world fact.
