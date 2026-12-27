# The Record

This folder designs the fourth place of the game: where predictions, tests and failures are remembered and explained. The game design document asks for it in its section 14.4. It says why (GDD 2.3, 5.4, 5.9 to 5.11, 7.6), and this folder says how, down to the names, fields, sentences and rules that a program needs.

Status: first half, 27 December 2026. It covers what the first playable stage, the Stand, waits for. The second half follows in the same folder.

**In one paragraph.** Before a firing, the player says where the trace will go. That is the Call, and it is kept and never judged. Afterward the player keeps the result or goes back, knowing what each choice costs. If something broke, the Record says at once which part and when. The Why trace then walks back from there, one event at a time, as far as a sensor, a person or the wreck can carry it, and where it stops it says "unknown beyond this point" and names the reading that would have gone further. It marks the last moment at which something could still have been done. An Inquiry holds the question open until the player changes something or accepts the cause, and on a stand it holds nothing up. Every test leaves a mark in Heritage: what is proven, how far it was pushed, and what each unit has been through.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01-the-record.md](01-the-record.md) | What gets into the Record and when, the choice after a test, what a rewind takes, the page of a test, what is never shown | Everyone |
| [02-the-call.md](02-the-call.md) | The Call: what it is about, when it is made, how it is measured, what is done with it | Whoever builds the Console and the Commit |
| [03-the-log.md](03-the-log.md) | **Frozen names:** what is stored where, event types and their fields, severity, which event may cause which, what starts and ends a state, 85 failures and 81 quantities | Whoever writes an interface, a model that logs, or a save |
| [04-the-why-trace.md](04-the-why-trace.md) | What is free, how the walk goes, which reading shows which event, what stands at a gap, the sentences, the Last Good Moment, and the trace of each way to break the supplied engine | Whoever builds the walk or its view |
| [05-the-inquiry.md](05-the-inquiry.md) | When an Inquiry opens, what it covers, how it closes, its words | The same, and the document on Crew |
| [06-heritage.md](06-heritage.md) | Which subsystem is proven and by what, tested limits, the life of a unit, **the frozen conditions of a band**, and the first day | Whoever builds bands, the Bench or a scenario |
| [07-checks-and-open-points.md](07-checks-and-open-points.md) | 30 checks with their owners, what we ask of others, what is open | Whoever builds or tests any of it |
| [checks/check_traces.py](checks/check_traces.py) | The script that reads the tables of 03 and 04, tests them against each other and prints the traces | Whoever changes a table |

**The second half,** in a later pull request: Envelopes for every kind of Procedure and how bands are drawn over them, the Atlas, the Chronicle and its Almanac, the validation page, and what the Record says of firsts, capstones, untended probes and worlds that aren't modeled yet.

**Citing.** "REC 4.5" is section 4.5 of document 04. Checks are REC-01 and up. Section numbers are stable, new material gets a new number, and old ones are not used again.

## Words

| Word | Here |
|---|---|
| Test | A firing on a stand or a flight, from the go of its first gate until it has ended |
| Kept | Accepted, in the words of GDD 5.9. The game says "Keep it" |
| Outcome | The worst thing that happened in a test. There can be two that have nothing to do with each other (4.2) |
| Free part | Which part was lost first and when: what the Record tells without being asked (4.1) |
| Mechanism | The way in which a part failed, one of the 85 of 3.8 |
| Origin, gap | Two of the ends of a trace (4.5) |
| Reference | What a cause is compared with: the default of a plan, the value of the block a design came from (4.8) |
| Observation | The event by which an instrument or a person saw another event (3.2) |

## Where the numbers come from

- **The walk, the log, the statements, the Last Good Moment and the conditions** are the simulation team's (documents 10 and 15). We fix their names and what is shown.
- **The ways to break an engine, prices, jobs and first bands** are from the [Bench document](../articles/README.md), which computed them.
- **A number called "first figure"** is ours, chosen without a source, and can be changed by anyone who finds a better one.
- **Real accidents** test the tables for more than a stand: Apollo 13, CRS-7 and Ariane 501, as document 15 tells them.
