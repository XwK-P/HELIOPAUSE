# How a newcomer learns the game

What somebody who has never played reads, does and sees, and how we find out whether it works. The game design document asks for this document in its section 7.12 and binds it in 8.4: the teaching happens inside the campaign, on the agency's own hardware, with no rules of its own.

Status: both halves, 29 December 2026. Documents 01 to 04 cover what the first playable stage, the Stand, waits for: the first fifteen minutes, up to the first failure the player understands. Documents 05 to 08 go on from there: the first flight in the seat, hints, the first two hours of a campaign, and the way over the three walls. Nobody has played any of this yet. The targets here are targets, and only the sessions with newcomers can show that the teaching works.

## In one paragraph

A campaign opens at night, a kilometer from a test stand whose tanks are filling. One line of text at the bottom of the frame says what to do next and why, and a bracket stands around the control it means. It leads into the Console, past one reading and one prediction, to the switch that lights the engine, and outside again to see it burn. That takes less than four minutes if an act takes twenty seconds. Then the line asks one question, "What does it take to break one?", and leads no further. What the player tries, what they expect of it and what they make of it is their own, and it is what Gate 1 counts. When an engine breaks, the Why trace names the cause. Whoever wants none of this hides it in one act.

In the seat the same line wakes a dead cabin, shows where the flight will go, and is nearly silent once the engine burns. Above the air it offers the stick, where nothing can go wrong. When something in the player's hand drifts, a voice on the radio asks a question before anybody offers help. The first orbit, the first landing and the first docking each turn on one idea that has to be seen and not told, and each is reached in three levels: watch, fly one axis, fly all. Whoever can do a thing already shows it once and is never taught it.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 The first fifteen minutes](01-the-first-fifteen-minutes.md) | The way through, minute by minute, what happens when it goes otherwise, and what each of the fifteen ways to break the engine looks like | Everyone at the Stand |
| [02 Guided steps](02-guided-steps.md) | The line, the bracket, the rule that shows a step, its facts, every step and every glossary sentence word for word, the wording a newcomer starts with, the invitation | The Console, the text files, the game program, tests |
| [03 What counts](03-what-counts.md) | What a step may not say, which acts are the player's own, the log of a sitting, what names the cause, marks and targets | Whoever prepares, holds or scores a session, and whoever changes a sentence |
| [04 Checks and open points](04-checks-and-open-points.md) | The checks of both halves, what this document needs from others, what was decided here | Test authors, and the authors of later documents |
| [05 The first flight](05-the-first-flight.md) | The Seat's flight minute by minute, its facts, steps and terms word for word, who flies at first, every reading as a sentence, what a newcomer's mistake looks like, an assisted flight beside a full one | The Seat: help, cockpit, Copilot, Pull-Back, and its sessions |
| [06 Hints](06-hints.md) | When a voice asks, what it asks, what it shows and what it offers, and when it is silent | The Seat, the sound, and the orbit milestone |
| [07 The first two hours](07-the-first-two-hours.md) | The start screen, the ways of four kinds of players, the rows of a campaign, coming back, beginning again | The orbit milestone and the first release |
| [08 The three walls](08-the-three-walls.md) | The way to orbit in full, landing and docking as outlines, the Checkrides, what each Scenario teaches, every target | The orbit milestone, `docking/path`, the first release, and whoever plans sessions |

Cite as "TCH 2.1", which is section 2.1 of document 02. Section numbers are stable. New material gets a new number.

## Words

Most words are those of the GDD's glossary. These are used here in one sense only:

| Word | Means |
|---|---|
| Step | One row of the tables in 2.4, 5.4, 7.4 and 8.2, and its line on the screen |
| Hint | A question on the radio loop, then a mark, then an offer (6) |
| Checkride | A thing done once in the Simulator that ends the steps and hints for it (8.6) |
| Row | Something that has facts for its beginning and its end. A step, a term and a hint are rows |
| Fact | Something the program knows and the player can see, such as "the gate is open" (2.3, 5.3, 6.4, 6.6, 7.4, 8.2) |
| Act | A fact that the player causes |
| Place | The Bench, the Console, the Manifest or the Record. The observation point and the look from close by are views and no places |
| Way | One of the fifteen ways to break the supplied engine (BEN 5.6) |

## Where the numbers come from

- **What the engine does** is [Articles and the Bench](../articles/README.md), cited as BEN. **When** is [Procedures](../procedures/README.md), cited as PAC. **What the trace says** is [the Record](../record/README.md), cited as REC.
- **The targets** are those of the [production plan](../../production/production-plan.md), section 6.
- **The form on the screen** is the [interface direction](../../direction/30-interface.md), section 3.3.
- **Times and widths** come out of [check_steps.py](checks/check_steps.py), which reads the tables of this folder. It follows the rule through [twenty-two ways](checks/sequences.toml) a player may go at the Stand, [thirteen](checks/flight-sequences.toml) in flight and in a campaign and [twenty-one](checks/hint-sequences.toml) with hints, adds up the minutes, measures every sentence, and compares names, times and the fifteen ways with the other documents. It is evidence, not game code. Run it again after any change to a table.
- The game design document wins over all of this.

"First figure" marks a number chosen without a source, to be changed when the game can be played.
