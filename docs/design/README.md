# Design documents

This folder holds the vision for HELIOPAUSE and the top-level game design. Every later document (detailed systems, campaign, art, audio, interface, production) builds on what is here.

## Reading order

| Document | What it is | Read it when |
|---|---|---|
| [vision.md](vision.md) | The game on one page: the spine, the pillars, the content contract, the five eras | You have five minutes |
| [game-design-document.md](game-design-document.md) | The top-level game design document. Sections are numbered so other documents can cite them. | You are about to design or build anything |
| [campaign/](campaign/) | The campaign design document: what the player does from the first static firing to the heliopause, with release 1 in full, the list of bodies and the flight budget of the weekly automated playthrough | You are building or planning anything a player lives through |
| [articles/](articles/) | What the player can design, what each choice costs, and what the Bench shows while a design changes. The first half: the engine and its tanks on the stand | You are building the Stand, a family file or the Bench |
| [record/](record/) | How predictions, tests and failures are remembered and explained: the Call, the event log and its names, the Why trace, Inquiries, Heritage and Envelopes, the Atlas, the Chronicle, and the page that compares the simulation with real flights | You are building anything that logs an event, shows a failure, learns from a test, or asks what the program has done |
| [procedures/](procedures/) | How the player operates what they have built. The first half: the Procedure of a firing written out in full, Commit Gates, taking a control by hand, cautions and warnings, and the rules that lay out a Console | You are building the Procedure machine, a Console, or anything a player touches during a test |
| [teaching/](teaching/) | How a newcomer learns the game. The first fifteen minutes and the first flight with every guided step and glossary sentence, hints on the radio, the first two hours, the way to orbit, Checkrides, and what a session with players counts and writes down | You are building the Console, the cockpit or their texts, or preparing a session with players |
| [sites/](sites/) | When things happen and who does the work: what stands on the Manifest, where its dates come from and what moves them, how the clock runs along them, the agency's people, its Commitments, Studies and Sites up to release 1, and Pace | You are building the schedule, a Site or anything that waits for a date |
| [crew/](crew/) | The people of the agency: who joins and how they are named, training, seats, dose and careers, the way home, and what the game shows and says when someone is hurt or dies. Release 1 in full, one page for the later releases | You are building the Crew, the Manifest, or anything that names a person |
| [research/](research/) | The seven research digests the vision was built on, with sources and verification marks | You want the evidence behind a decision |

## Authority

1. The game design document is the source of truth for what the game is. Where another design document disagrees with it, the game design document wins until it is changed by a pull request.
2. `docs/simulation/` is the source of truth for what the game computes, and `docs/tech/` for how the software is built. The game design document states what the player experiences and leaves those subjects to them. Section 14 lists what each side has asked of the other.
3. The research digests are evidence, not design. An idea that appears only in a digest is not part of the game.
4. Appendix B of the game design document lists ideas that were considered and rejected, with the reason. A later document that wants one of them back should argue for it in a pull request against the game design document, not adopt it quietly.

## How to cite

Cite by section number: "GDD 5.9" for the rewind rule, "GDD 7.3" for the delegation contract. Section numbers are stable. New material gets a new number and old numbers are not reused.

## Changing the vision

The pillars and the content contract (GDD section 2) are meant to be hard to change. A proposal that needs a sixth noun, a fifth place, or an exception to a pillar is a change to the vision. It should be made as its own pull request, and the executive producer decides.
