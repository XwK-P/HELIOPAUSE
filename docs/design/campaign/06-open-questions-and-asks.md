# 06 Open questions and asks

This document collects what the campaign design could not settle alone: the five choices that shape what the player lives through and how they were decided, what it asks of the simulation and architecture teams and of the game design document, what it hands to the later design documents, and where it is still unsure of itself.

Nothing here blocks the first playable slice. The items marked **release 1** must be answered before release 1's content is built.

## Contents

- [6.1 The five choices, decided](#61-the-five-choices-decided)
- [6.2 Asks to the simulation team](#62-asks-to-the-simulation-team)
- [6.3 Asks to the architecture team](#63-asks-to-the-architecture-team)
- [6.4 Questions for the game design document](#64-questions-for-the-game-design-document)
- [6.5 What the later design documents receive](#65-what-the-later-design-documents-receive)
- [6.6 The risk of the same evening four times](#66-the-risk-of-the-same-evening-four-times)
- [6.7 Open inside this document](#67-open-inside-this-document)

## 6.1 The five choices, decided

These are choices this document made that shape what the player lives through. The first version put them to the executive producer, each with a default and an alternative. The executive producer left them to the team, and on 26 December 2026 the senior producer decided all five as written. They are settled, and the alternatives below are kept as the record of what was not chosen. One part of choice 4 stays open, and its row says which.

| # | Decided | The alternative, not taken | Where |
|---|---|---|---|
| 1 | The reference Long Shot leaves in **July 1964**, four years after the reference capstone, because every window from 1960 to 1963 arrives later than waiting does. With only release 1 installed, the era then ends on a launch and about two hours of tending across four decades. | Leave in December 1957, before the capstone on the reference calendar. The lesson about windows is lost, and the agency has had no time to build a station that can hear a probe at Jupiter. | CAM 1.6, 2.9 |
| 2 | A campaign has **no other scientists.** Nothing enters the Atlas unless the agency measured it, so the player must fly a plasma probe, an ultraviolet photometer and a radar session before the Long Shot's window can be chosen well. The one exception is the simulation team's: the theory of 1955 on the heliosphere's size (CAM 1.5). | Let the world's real discoveries arrive on their real dates. It is easier and it rewards waiting. | CAM 1.5 |
| 3 | The three launch sites of release 1 are **Cape Canaveral, Kourou and Kodiak,** named as places. | Other sites from the list in CAM 2.7, or invented places | CAM 2.7 |
| 4 | By the simulation team's figures, the crew of the last expedition **spends several careers' worth of radiation dose,** and the game shows that plainly on the Margin Sheet with a name on each line. It is the last flight of everyone aboard. | A shorter expedition without the coda, a faster ship, or a different ending. **Still open:** the simulation team has not yet sized the ship (ask S11). If its figures would change this ending, the choice returns to the senior producer and to the game design thread (CAM 6.4, question 1). | CAM 3.5 |
| 5 | A crew that touches a world the installed release cannot yet land on **stays alive in a working vehicle and may leave.** In release 1 no vehicle has landing legs, so such a crew will hardly ever be able to leave, and the way-home row says so before the Commit (CAM 4.5). | Refuse the descent at its Commit Gate | CAM 4.5 |

## 6.2 Asks to the simulation team

Each ask names the document it concerns and why the campaign needs it.

### For release 1

| # | Ask | Why the campaign needs it | Concerns |
|---|---|---|---|
| S1 | **The crossing band for the smaller probe, and the band on the difference between two windows.** The first form of this ask, the agency's estimate of the heliosphere, was answered on 26 December 2026 (SIM 14, "The edge of the heliosphere"). Its table is for the larger probe. The campaign needs the same table for the smaller one, and the range of the difference in crossing year between two windows once the nose has been found. Please also confirm that a cruising probe's warning needs its instruments on and a link that is heard. | The reference probe is the smaller one. The window list must show what the planner really knows, which is the order of the windows (CAM 2.9). | SIM 14; SIM `missions/escape-probe.md` |
| S2 | **Where the two readings for the window can be made.** Answered in part on 26 December 2026: an ultraviolet photometer beyond Earth's hydrogen glow finds the direction of the nose, and one year of wind readings near Earth gives the first distance (SIM 14, WLD-M6). What remains: from which orbits each works, and whether the year may come from a satellite that leaves Earth's magnetic field for part of each revolution. | CAM 2.8 puts both instruments on the solar observatory in one high orbit. | SIM 14, SIM 08 |
| S3 | **A launch forecast that depends on what the agency can observe.** The forecast error grows with lead time only, so a weather satellite changes nothing. | The first delegated launch carries a weather satellite, and the game design document's own example of a flow starts with one (GDD 7.2). | SIM 04 |
| S4 | **The sources of space-weather warnings as instruments.** Which of the five an agency of the 1950s can build, how heavy each is, and where each must fly. | The solar observatory is an Article the player builds in release 1 (CAM 2.8). | SIM 08, SWX-M15; SIM 14 |
| S5 | **A solar cell and batteries of the 1950s and 1960s.** Answered on 26 December 2026: a silicon cell of 1958, and silver-zinc and nickel-cadmium batteries (SIM 06). Nothing remains. | The power family opens because a satellite's battery ran out (CAM 2.3). | SIM 06 |
| S6 | **The smaller escape probe, in full.** For each window: its departure direction at Earth, its distance at the pass of Jupiter, its direction afterward and its crossing distance. And its flight time when it passes Jupiter at 9 radii or beyond. | The reference probe is the smaller one, and the study tabulates those columns for the larger (CAM 2.9). | SIM `missions/escape-probe.md` |
| S7 | **What the agency can know of Jupiter's radiation before the first pass.** Does a ground antenna that hears Jupiter's radio emission give the Atlas a first wide estimate? | The distance of the pass is chosen blind today (CAM 2.9). A wide band is better than "no data" and still honest. | SIM 14, SIM 08 |
| S8 | **A plain surface under a crewed vehicle** on a body that is not yet landable: rigid, one friction value, lying on the ground the installed release holds for that body, which is its height tiles where the release ships them and its reference surface where it ships none. The first touch of any vehicle is found on the same ground. Settled on 27 December 2026: it takes the slope of the ground, for every vehicle that touches softly (SIM 09, SRF-M15). The first version of this ask said "at the reference shape", which was wrong for the Moon in release 1. | The ruling on contact (CAM 4.5). A resting vehicle must be seen to rest on the drawn ground. | SIM 09; TECH 03, section 5.2 |
| S9 | **Confirm two readings.** First, that the option to receive outside science is never offered in a campaign, with the theory of 1955 as the one entry that arrives by date (CAM 1.5). Second, that the years in which real antennas and receivers came into service gate nothing in a campaign and serve the Almanac and Free Flight. | CAM 1.5, 2.7 | SIM 14, WLD-M10; SIM 05, GNC-M16 |
| S10 | **The technologies that carry their own technology status label inside a family.** In particular whether the crew cabin does. | A Study may open a family or such a technology and nothing smaller, so the list of possible Studies is this list (CAM 1.3). | SIM 00, section 2 |

### For later releases

| # | Ask | Why | Concerns |
|---|---|---|---|
| S11 | **The round-trip fusion ship, sized with its shield.** For a crew that stops beyond the heliopause and returns, and for the same with the catch: mass, trip time, and the dose each crew member takes behind the shield the ship can carry. | CAM 3.5 computes 5 to 32 times the career limit behind 20 g/cm² of aluminum. That is not yet a design. | SIM 12, SIM 08, SIM 07 |
| S12 | **Helium-3, as a number of flights.** What gathering 3.2 tonnes costs from lunar soil and from a giant planet's air. | It decides act 1 of Era V and whether Uranus needs close detail (CAM 3.5, 4.2). | SIM 11, IND-M13; SIM 12, ADV-M15 |
| S13 | **The walking speed.** The walk-back rule uses 1 m/s and the surface document gives 0.85 m/s for walking on the Moon. | The walk-back circle is the boundary of work in a suit (CAM 3.2). | SIM 07, SIM 09 |
| S14 | **Constants for Bennu and Ceres.** | CAM 4.3 | SIM `reference/constants.md` |
| S15 | **Saturn's radiation.** By the placeholder, Enceladus sits near the peak of Saturn's belts with a dose rate like Ganymede's. | It decides whether a crew can work on Enceladus (CAM 4.4). | SIM 08, SWX-M10 |

## 6.3 Asks to the architecture team

| # | Ask | Why | Concerns |
|---|---|---|---|
| A1 | **What does one run inside a band cost?** The simulation team counts about 100 microseconds a vehicle step and the architecture goal is 250. At the goal, the shortest path through the campaign no longer fits the weekly run from release 4. (**Release 1** is safe either way.) | Bands are two thirds of the budget (CAM 5.4). | TECH 02, section 15; SIM 15, section 6 |
| A2 | **Can a band that certifies be made from 26 runs that share their steps,** as the planner's quick band is? | It is the first remedy if A1 comes out dear (CAM 5.6). The simulation team must agree. | TECH 02, section 13 |
| A3 | **When is a flight plan new?** The ledger assumes one band for each new flight plan and none for a flight inside that plan's Envelope. | CAM 5.5, rule 3 | TECH 02; the Record document |
| A4 | **May the weekly run be split by era,** each part starting from the reference bookmark before it? | CAM 5.6, remedy 3 | TECH 07 |
| A5 | **What does building a certified table cost?** The ledger flies every delegated flight in full and does not count on tables. | CAM 5.5, rule 4 | TECH 02, section 11 |
| A6 | **An exception for a crewed vehicle that touches a body that is not yet landable.** Today what is left "takes no more commands". A crewed vehicle must stay a working vehicle. It rests on the same height that physics and the picture already share, and the first touch of any vehicle is found there (S8). (**Release 1.**) | CAM 4.5 | TECH 02, section 8; TECH 03, section 5.2 |
| A7 | **A site file.** It holds a launch site's position, its monthly mean temperatures, an optional climate row, the directions in which a launch may leave, where stages may fall, where a capsule can be recovered, and the horizon of its tracking station. The last four are derived from the game's own Earth data. (**Release 1.**) | CAM 2.7 | TECH 06 |
| A8 | **Three copies of the Long Shot in the weekly run,** compared by their crossing reports, and Scenario 9 cut from that run's own save. (**Release 1.**) | CAM 2.9, 2.11 | TECH 07 |

## 6.4 Questions for the game design document

These go to the thread that owns the game design document. None asks for a change today.

1. **The coda, once the ship is sized.** If the simulation team's answer to S11 shows that no ship of the Nominal class brings the dose of the crossing with the coda within a few times the career limit, should the coda stay as the game design document describes it (GDD 6.11)? Options this document can see: the coda stays and is the hardest Commit in the game, as CAM 3.5 has it; the coda becomes the work of a second, uncrewed ship; or the expedition is planned for the crossing alone and the catch is open play.
2. **"Nothing can be operated there."** CAM 4.5 reads this as: no Site, no work outside and no surface vehicle, while a crewed vehicle that rests there keeps working. Is that reading acceptable (GDD 6.9, 11.1)?
3. **The crossing band.** The game design document's two to three years was corrected to the simulation team's bands on 26 December 2026: 63 years at the Commit for a first probe (GDD 6.10; SIM 14). CAM 2.9 uses the corrected figures and draws two consequences the game design thread may want to see. The Call on the crossing year is offered twice, at the Commit and at the termination shock. And a probe's power is sized against a band and not a date, so the number of generators is a real choice.
4. **Answer keys the Almanac lacks.** GDD appendix C.6 has no real first for several rungs of the ladders: a staged sounding flight, a lunar orbiter, a weather satellite, a second station module, and the Mars flyby, orbiter and landing. Candidates from memory, all unconfirmed: Luna 10 for the lunar orbiter (1966), TIROS-1 for the weather satellite (1960), Mariner 4 for the Mars flyby (1965), Mariner 9 for the orbiter (1971) and Viking 1 for the landing (1976).
5. **Three more reference Procedures** than GDD 11.2 lists: the acceptance firing, the planetary radar session, and the disposal of a satellite (CAM 2.10). They are small. Are they welcome?
6. **The reference calendar puts the Long Shot's launch inside Era II's decade** when release 2 is installed (CAM 3.2). This follows from the rule that no date gates an era. It is stated here so that nobody is surprised.

## 6.5 What the later design documents receive

Each row is a requirement this document places on a document that does not exist yet.

| Document | Receives | From |
|---|---|---|
| Articles and the Bench | The twelve families of Era I and what each must allow. A probe's Margin Sheet shows its power at the early edge, the middle and the late edge of the crossing band. A one-use battery and a range radio inside guidance and avionics. Radioisotope generators and the crew cabin as technologies with their own Studies. No reference vehicle on the ladder may need a motor of the solid motor family, and the fixed small motors for escape, retrofire and separation belong to the part that fires them. Site capacity and wide bands hold a design back, never permission. | CAM 1.3, 2.2, 2.3 |
| Sites, logistics and the Manifest | The Sites of Era I in the order the ladder needs them. No date gates any Site work. The big antenna buildable with only release 1. The Manifest's short list of Studies. The rules that keep Commitments from becoming missions. The reference calendar as the tuning target of the standard pace. The founding headcount of a colony, 12 as a first figure. The site file. | CAM 1.3, 1.6, 1.7, 2.7, 3.4 |
| Crew | Flight controllers from the first firing and pilots in time for the crew cabin Study. The way-home row on every crewed flight plan from Era I, and "a way home exists" as a default gate limit. How far work in a suit goes in release 2. | CAM 1.9, 2.14, 3.2 |
| Record | The exact condition of each capstone, and the ledger test for Eras III and IV. The Long Shot's title as a first in the Chronicle. A named gap on every wide band. An untended probe recorded as what it is. | CAM 1.2, 1.4, 2.9 |
| Procedure language and the Console | Every tending decision of the Long Shot has a default and can be made without opening the code view. The Console rules of Era IV. Standing orders written as sentences. | CAM 2.9, 3.4 |
| Interface | The planner's list of at least eight windows with crossing year, band, difference from the selected window, launch energy and the cost for the player's own site. The finishing date of a build beside the date on which the probe passes out of the present antenna's reach. The way-home row. The words a Commit Gate uses before a contact on a world that is not yet landable. | CAM 2.7, 2.9, 4.5 |
| Teaching and assists | The first two hours for four types of player. Scenarios 1 to 9. The explained failure as the player's own experiment. | CAM 2.5, 2.11 |
| Art direction | The list of bodies with their levels of detail, and the order in which outer moons and small bodies would be dropped. The ruling that Earth's night side shows the lights of settlement from one measured map, which is not drawn near the eye and has one chosen color. A crewed vehicle at rest on a world that is not yet landable is seen to rest on the ground that is drawn. | CAM 4.2 to 4.6 |
| Audio direction | No list of positions on the radio loop. This document gives the Crew of Era I and the Consoles away from Earth. Which positions a Site and a vehicle carry, and their call signs, belong to the Procedure language and the Console document (GDD 14.4). | CAM 2.14, 3.4 |
| Production plan | The Scenario behind each moment of the proposed feel list. What release 1 can give up after the game design document's own order. The rules for the weekly run. | CAM 2.11, 2.15, 5.5 |

## 6.6 The risk of the same evening four times

The game design document names the danger that late eras feel like early ones with bigger numbers (GDD 13.1, risk 8). The design answers it in CAM 1.1 and 1.8. These are the places where it could still go wrong, with the sign to watch for.

| Risk | Where | The sign | The answer if it shows |
|---|---|---|---|
| Reconnaissance is the same evening in every era: launch an orbiter, wait, read a band | Eras II, IV and V | A playtester in Era IV says they have done this before | Each era's reconnaissance must differ in what it asks of the player, and shrink in desk time. In Era II the player flies it. In Era IV it is a delegated series with one decision. In Era V it is the Long Shot's own data, already in the Record. |
| A landing is a landing | Eras II, IV and V | The Mars and outer-moon descents feel like the lunar descent with other numbers | CAM 3.2 to 3.5 say how each differs in the hand. If a playtest cannot feel the difference, the later one should be supervised and not flown. |
| Development firings repeat | Every era | An evening on the stand in Era IV feels like Era I's | By Era III acceptance firings are delegated. Only an engine of a new kind (reusable, nuclear, fusion) returns the player to the stand, and each has a session of its own. |
| The year of the station and the window of the colony are both waiting | Eras III and IV | Players leave the clock running and walk away | Both are Run Ahead with a ledger that can be read in a glance. The session of each era (CAM 1.8) is what is done before the wait. |
| Tending the Long Shot becomes upkeep | Era I's last chapter and every era after | The automated run's tended and untended copies report the same crossing | The three-copy check of CAM 2.9, run weekly from release 1 |
| The Era V cruise is a queue of faults | Era V | Twenty-three faults handled the same way | Faults must differ by what they close on the way-home row. A fault that changes nothing there is handled by standing orders and does not stop the clock. |

## 6.7 Open inside this document

- **The later eras' Studies and ladders are first proposals** (CAM 3.1).
- **The decades of Eras II to V** are guesses until the Sites document tunes the workforce.
- **Uranus's level of detail in release 5** waits on S12.
- **The reference probe's mass, 260 kg,** is a working figure for sizing the launcher.
- **The life of a generator,** about 60 years for one and 100 for two, is our reading of two points in the study. The simulation's own aging law decides.
- **The capsule launcher's five to seven tonnes** to low orbit comes from the rocket equation with no losses. A flown reconstruction will move it.
- **Hours of play** in CAM 2.1, 2.4 and 2.5 are targets. Only sessions with real players can confirm them (GDD 8.8).
- **Three facts are from memory and marked so:** the surface gravity of Ceres, the orbit radii of Enceladus and Titan, and the candidates in CAM 6.4, question 4.
- **Tanegashima and Sriharikota** were considered as launch sites and left out, because their coordinates could not be confirmed in the sources used for appendix B.2.
