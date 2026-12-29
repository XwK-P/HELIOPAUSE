# How a newcomer learns the game

What somebody who has never played reads, does and sees, and how we find out whether it works. The game design document asks for this document in its section 7.12 and binds it in 8.4: the teaching happens inside the campaign, on the agency's own hardware, with no rules of its own.

Status: first half, 29 December 2026. It covers what the first playable stage, the Stand, waits for: the first fifteen minutes, up to the first failure the player understands. The second half follows in the same folder. Nobody has played any of this yet. The targets here are targets, and only the sessions with newcomers can show that the teaching works.

## In one paragraph

A campaign opens at night, a kilometer from a test stand whose tanks are filling. One line of text at the bottom of the frame says what to do next and why, and a bracket stands around the control it means. It leads into the Console, past one reading and one prediction, to the switch that lights the engine, and outside again to see it burn. That takes less than four minutes if an act takes twenty seconds. Then the line asks one question, "What does it take to break one?", and leads no further. What the player tries, what they expect of it and what they make of it is their own, and it is what Gate 1 counts. When an engine breaks, the Why trace names the cause. Whoever wants none of this hides it in one act.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 The first fifteen minutes](01-the-first-fifteen-minutes.md) | The way through, minute by minute, what happens when it goes otherwise, and what each of the fifteen ways to break the engine looks like | Everyone at the Stand |
| [02 Guided steps](02-guided-steps.md) | The line, the bracket, the rule that shows a step, its facts, every step and every glossary sentence word for word, the wording a newcomer starts with, the invitation | The Console, the text files, the game program, tests |
| [03 What counts](03-what-counts.md) | What a step may not say, which acts are the player's own, the log of a sitting, what names the cause, marks and targets | Whoever prepares, holds or scores a session, and whoever changes a sentence |
| [04 Checks and open points](04-checks-and-open-points.md) | The checks, what this document needs from others, what was decided here | Test authors, and the authors of later documents |

Cite as "TCH 2.1", which is section 2.1 of document 02. Section numbers are stable. New material gets a new number.

## What the second half holds

Hints on the loop. The way over each wall, and the Checkrides. How an assisted flight and a full one differ on the screen. The four player types after their first half hour, the first hand-over among them. Terms beyond the Stand. What a returning player is shown.

## Words

Most words are those of the GDD's glossary. These are used here in one sense only:

| Word | Means |
|---|---|
| Step | One row of the table in 2.4, and its line on the screen |
| Row | Something that has facts for its beginning and its end. A step and a term are rows |
| Fact | Something the program knows and the player can see, such as "the gate is open" (2.3) |
| Act | A fact that the player causes |
| Place | The Bench, the Console, the Manifest or the Record. The observation point and the look from close by are views and no places |
| Way | One of the fifteen ways to break the supplied engine (BEN 5.6) |

## Where the numbers come from

- **What the engine does** is [Articles and the Bench](../articles/README.md), cited as BEN. **When** is [Procedures](../procedures/README.md), cited as PAC. **What the trace says** is [the Record](../record/README.md), cited as REC.
- **The targets** are those of the [production plan](../../production/production-plan.md), section 6.
- **The form on the screen** is the [interface direction](../../direction/30-interface.md), section 3.3.
- **Times and widths** come out of [check_steps.py](checks/check_steps.py), which reads the tables of this folder. It follows the rule through [twenty-two ways](checks/sequences.toml) a player may go, adds up the minutes, measures every sentence, and compares the fifteen ways with the other documents. It is evidence, not game code. Run it again after any change to a table.
- The game design document wins over all of this.

"First figure" marks a number chosen without a source, to be changed when the game can be played.
