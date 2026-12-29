# Procedures and the Console

How the player operates what they have built: the text of a Procedure, the Commit Gates in it, the panel of instruments it runs on, and what happens when the player takes a control into their own hand. The game design document asks for this document in its section 14.4. It says why (GDD 2.3 to 2.5, 5.3 to 5.14, 8.2, 8.3), and this folder says how, down to the lines, names, places and sentences that a program needs.

Status: 29 December 2026. Documents 1 to 6 cover what the first playable stage, the Stand, waits for: one engine and two tanks on a test stand. Documents 7 to 10 add what the second one, the Seat, needs: one person in a capsule, up and back down. Documents 11 to 13 add what the Handover and everything after it need: Procedures that run without the player, near and far.

## In one paragraph

A firing is a text of 85 numbered lines. The player never has to see it: on the Bench its plan is eight values, and its limits are four numbers. Whoever opens it can change every line. One Commit starts the count, and one more lights the engine. Between and after them the text runs by itself on the Console, a panel that the game lays out from the engine and tanks the player designed. Every control on it works by hand at any moment, and one action gives it back. One guarded control stops the test. A caution says that a reading is past a limit, a warning that something can break before the player has understood why. None of them stops anything. Only the text does that, and the player's hand.

A flight is the same thing longer. Four texts follow one another, from a cold panel to the splashdown, with four gates between them. At each gate, and at any other moment, one row says what a way out would do now and until when it is there. The cockpit is the Console as a panel of real switches, with what the person in the seat can act on. The ground sees all of it, as far as the radio reaches. Six axes can each be flown by the Procedure, by the Copilot or by the player.

A text that has once done what was predicted is certified, and may do it again without the player, inside what that flight has shown. Outside it the program asks for a signature, or for the player's own Commit. Far from the Earth the delay decides what a Console can do, and the text does the rest. The clock runs ahead until something needs the player, and one page of sentences says what that is.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 One text](01-one-text.md) | What a player reads and changes where, how a line of code reads as a sentence, the plan and the limits as fields, drafts and versions | Everyone who builds the language, the Bench or the Record |
| [02 The static fire](02-the-static-fire.md) | `base.static-fire`, the Procedure supplied for a firing, whole, with its times and its orders | Everyone at the Stand |
| [03 Commit Gates](03-commit-gates.md) | The two Commits of a firing, how a gate lists its limits, what it does by itself, go, no go, going past a limit, the Call | The machine, the Console, the Record, tests |
| [04 Running a test](04-running-a-test.md) | The states of a test, controls by hand and given back, stopping, cautions and warnings with their limits, alerts, what is said on the loop, what is logged | The core, the Console, the Record, tests |
| [05 The Console](05-the-console.md) | How a panel is laid out from an Article, how far the player may rearrange it, instruments that hang on a tank | The Console, the family files, tests |
| [06 Checks and open points](06-checks-and-open-points.md) | The checks for the Stand, the six decision tests, what this document needs from others, what was decided here | Test authors, and the authors of later documents |
| [07 Every sentence](07-every-sentence.md) | A sentence for each statement, declaration and expression that document 1 doesn't have | Everyone who builds the language or shows a text |
| [08 The first flight](08-the-first-flight.md) | The four texts of the suborbital flight, the channels they need, the times, the gates and the ways out | Everyone at the Seat |
| [09 The cockpit](09-the-cockpit.md) | What the cockpit carries and what the ground shows, new faces, who flies, the abort, strips and cautions in flight | The cockpit, the family files, the Copilot, tests |
| [10 The loop and the checks](10-the-loop-and-the-checks.md) | The positions with their call signs, what is said in a flight, the checks PAC-25 to 39, needs and open points | The sound, the core, test authors |
| [11 Handing it over](11-handing-it-over.md) | The rule that certifies, the Envelope in words, the first hand-over, waivers and firsts, what a change costs, a flight without the player | Everyone at the Handover, and the authors of the Record and the Manifest |
| [12 Far from the desk](12-far-from-the-desk.md) | Where Consoles stand, what a delay leaves them, new orders, the Long Shot's standing orders, what stops the clock, the Watch Bill, Run Ahead | Orbit and return, release 1 |
| [13 Plans and the list](13-plans-and-the-list.md) | The planner's questions, solutions and frames, corrections and their allowances, the supplied Procedures of release 1, the test of the sentences with people, the checks PAC-40 to 57, needs and open points | The planner, `handover/sentence-test`, test authors |

Cite as "PAC 3.4", which is section 3.4 of document 03. Section numbers are stable. New material gets a new number.

## Words

Most words are those of the GDD's glossary. These are used here in one sense only:

| Word | Means |
|---|---|
| Plan | The values that a run is given: one for each `given` line |
| Run | One execution of a Procedure, from its first statement to its last order. The starting Commit creates it, and it waits until the booked jobs are done |
| Starting Commit | The Commit that begins a test: it books the jobs and creates the run. It is a gate, and it is no line of the text |
| Go gate | The first `gate` that a run started by a Commit reaches. For a firing it lights the engine |
| Rule | A `limit` line: it watches a reading and stops the test |
| Ending | The `on abort` block: what the text does when it is stopped early |
| Way out | What a no go or an abort would do now, with the moment until which it is there (8.8) |
| Point | What one clean run has shown, as one number for each condition (REC 6.6). The Envelope is the region around the points |
| Way through | The first text of a flight and every one that the last statement of the one before starts (11.2) |
| Held | An entry that the program was to start, and doesn't, because its worst case doesn't clear (11.6) |
| Axis | A group of controls that one hand, the Copilot or the Procedure has: pitch, yaw, roll, engine, sequence, systems (9.6) |
| Order | A command that a run, a rule or a hand gives to a control |
| Planned | What the predicted trace has for this moment, as the Console draws it |

## Where the numbers come from

- **The language** is [technical design 05](../../tech/05-procedures-and-mods.md). This folder adds what a firing needs, and the additions stand there.
- **Controls, readings and limits** of the engine, the tanks and the stand are [Articles and the Bench](../articles/README.md), cited as BEN.
- **What is logged** is [the Record](../record/README.md), cited as REC.
- **How it looks and sounds** is the [interface](../../direction/30-interface.md) and the [audio direction](../../direction/20-audio.md).
- **The figures that are ours** come out of [check_procedures.py](checks/check_procedures.py), which reads the text of the firing and the tables of this folder. It parses the text by the grammar, follows it second by second, compares every name with the tables of BEN, lays the Console out at eight window sizes, and measures every name against its face. Those of the first flight come out of [check_first_flight.py](checks/check_first_flight.py), which does the same with its four texts and the cockpit, and flies them with the simulation's own program. [check_handover.py](checks/check_handover.py) reads the texts of document 12, prints them as sentences, and works out what documents 11 to 13 say about Envelopes, data rates and verdicts. All three are evidence, not game code. Run them again after any change to a table.
- The game design document wins over all of this.

"First figure" marks a number chosen without a source, to be changed when the game can be played.
