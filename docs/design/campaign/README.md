# Campaign design

Status: first version, 26 December 2026, written by the campaign designer. The executive producer left its five open choices to the team, and all five were decided as written on the same day (CAM 6.1). Two rulings were corrected that day after the art direction had read them: the ground under a crewed vehicle at rest on a world that is not yet landable (CAM 4.5), and the night lights near the eye (CAM 4.6). The rule on solid motors was made exact for the Bench design (CAM 2.3).

This folder says what the player does from the first static firing on 1 January 1951 to the crossing of the heliopause. It is the campaign document that the game design document asks for in its section 7.12, and it answers the questions that section 14.4 leaves to it. Release 1, which is Era I, is designed in full. Eras II to V are designed far enough to fix their capstones, their Studies, their new kind of flight and their evening, and to show that the whole arc fits the weekly automated playthrough.

## Reading order

| Document | What it is | Read it when |
|---|---|---|
| [01 How the campaign works](01-how-the-campaign-works.md) | The shape of the five eras, how a player finds direction without missions, how Studies and capstones work, the calendar, Commitments by era, the thirty-minute session of each era | You want the rules every era follows |
| [02 Era I: Fire](02-era-1-fire.md) | Release 1 in full: the families and Studies, the ladder of firsts, the first two hours, the capstone, Sites and launch sites, the Long Shot, reference vehicles, Scenarios, Free Flight | You are building anything in release 1 |
| [03 Eras II to V](03-eras-2-to-5.md) | Each later era: what it takes away, its Studies, its ladder, its capstone as an exact condition, and the answers on suit work, Consoles away from Earth and the way home | You are planning past release 1 |
| [04 Bodies](04-bodies.md) | The list of bodies, their level of detail in each release, which become landable and when, what happens on a world that is not yet landable, and the lights on Earth's night side | You are building worlds or planning data |
| [05 The flight budget](05-flight-budget.md) | What the weekly automated playthrough flies, what it costs, and the rules that keep every capstone inside the budget | You are building the headless campaign or pricing a feature |
| [06 Open questions and asks](06-open-questions-and-asks.md) | What this document asks of the simulation, architecture and other design documents, the five choices decided on 26 December 2026, and the risks | You own one of those documents |
| [07 Appendices](07-appendices.md) | The six decision tests for every feature added here, the reference facts with sources, and the decision log | You want the evidence behind a choice |
| [checks/](checks/) | Two scripts and one data file. They compute every number this document calls "ours". | You want to change a number |

## Authority

1. The game design document wins wherever this document disagrees with it, until it is changed by a pull request ([design README](../README.md)). Where this document wants such a change, document 06 says so and nothing here assumes it.
2. `docs/simulation/` is the source of truth for what the game computes and `docs/tech/` for how it is built. This document quotes their numbers and never replaces them.
3. Several subjects that touch the campaign belong to other design documents: what a kept Commitment earns and what work costs in workforce time (Sites, logistics and the Manifest), the parameters of each family (Articles and the Bench), how people join the Crew (Crew), and each release's feel list and the order in which a release shrinks (the production plan). This document states what the campaign needs from each and leaves the rest to its owner.

## How to cite

Cite by document and section: "CAM 2.6" is section 2.6, the Era I capstone, in document 02. Section numbers are stable. New material gets a new number and old numbers are not reused.

In this document "GDD 6.10" is a section of the game design document. "SIM 08" is the document with that number in `docs/simulation/`, and "TECH 02" the one in `docs/tech/`. The simulation documents were still being corrected when this was written. The copy read is the one on `main` on 26 December 2026, after pull request 8, and each number taken from it is cited where it appears.

## The words must, should and may

They mean what they mean in the game design document (GDD 0.3). **Must** is a requirement on the documents and the code that follow. **Should** is a default that a later document may leave with a stated reason. **May** is an option.

## How to read the numbers

| Mark | Meaning |
|---|---|
| A source in brackets or a GDD, SIM or TECH section | The number is taken from there and not changed. |
| Ours | Our own arithmetic from numbers of the simulation or architecture documents. A script in [checks/](checks/) prints it, so anyone can change an input and run it again. |
| Target | A design aim for tuning, such as an hour of play or a year on the calendar. Only play can confirm it (GDD 10.3). |
| Reference calendar | The dates the team's own automated playthrough aims for at the standard pace. No date in this document is a deadline, a gate or a score (GDD 6.8). |

No real-world number that the design depends on comes from memory (GDD appendix C.1). Document 07, appendix B, gives the source of each. The few facts that could not be checked are marked unconfirmed where they appear and are listed in CAM 6.7.

## What this document settles

| Asked by | Question | Answered in |
|---|---|---|
| GDD 7.12 | The campaign by era: families, Sites, Studies and capstones | CAM 1.4, 2.2 to 2.7, 3.2 to 3.5 |
| GDD 14.4 | The prerequisites for each Study | CAM 1.3, 2.3, and the Study tables of document 03 |
| GDD 14.4, 11.2 | The families open on day one beyond the five | CAM 2.2: none |
| GDD 14.4, 9.1 | The list of launch sites | CAM 2.7 |
| GDD 14.4 | The rules of Free Flight | CAM 2.12 |
| GDD 14.4, 7.5 | Which infrastructure satellites ship in release 1 | CAM 2.8 |
| GDD 14.4 | Consoles for Era IV | CAM 3.4 |
| GDD 14.4 | How far surface work in a suit goes in Era II | CAM 3.2 |
| GDD 14.4, 6.11 | How a crewed flight plan shows its way home | CAM 1.9, 3.5 |
| GDD 14.4, 11.1 | The list of bodies, their detail in each release, the selected small bodies and outer moons | CAM 4.2 to 4.4 |
| GDD 14.4, 11.1 | Air on worlds that are not yet landable, and a crew that touches one | CAM 4.5 |
| Art direction 10, section 2 | Whether Earth's night side shows the lights of settlement | CAM 4.6 |
| GDD 8.8 | What a thirty-minute session can finish in each era | CAM 1.8 |
| GDD 3.3 | All four player types served inside the first two hours | CAM 2.5 |
| GDD 6.9, 10.1 | Every capstone reachable inside the weekly playthrough's flight budget | Document 05 |
| Production plan, `ground/campaign` | Commitments by era, reference vehicles, Scenarios, and a flight budget that counts bands, coasting craft and rehearsals | CAM 1.7, 2.10, 2.11, document 05 |
