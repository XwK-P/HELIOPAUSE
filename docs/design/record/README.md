# The Record

This folder designs the fourth place of the game: where predictions, tests and failures are remembered and explained. The game design document asks for it in its section 14.4. It says why (GDD 2.3, 5.4, 5.9 to 5.11, 7.6), and this folder says how, down to the names, fields, sentences and rules that a program needs.

Status: complete, 29 December 2026. Documents 1 to 7 are the first half and cover what the first playable stage, the Stand, waits for. Documents 8 to 12 are the second half.

**In one paragraph.** Before a firing, the player says where the trace will go. That is the Call, and it is kept and never judged. Afterward the player keeps the result or goes back, knowing what each choice costs. If something broke, the Record says at once which part and when. The Why trace then walks back from there, one event at a time, as far as a sensor, a person or the wreck can carry it, and where it stops it says "unknown beyond this point" and names the reading that would have gone further. It marks the last moment at which something could still have been done. An Inquiry holds the question open until the player changes something or accepts the cause, and on a stand it holds nothing up. Every test leaves a mark in Heritage: what is proven, how far it was pushed, and what each unit has been through. An Envelope draws how far a Procedure has been shown to work, so that the player sees what the program may do without them. The Atlas says the same of the worlds, and the Chronicle tells what the program has done, in its own dry words, for as long as the campaign lasts.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01-the-record.md](01-the-record.md) | What gets into the Record and when, the choice after a test, what a rewind takes, the page of a test, what is never shown | Everyone |
| [02-the-call.md](02-the-call.md) | The Call: what it is about, when it is made, how it is measured, what is done with it | Whoever builds the Console and the Commit |
| [03-the-log.md](03-the-log.md) | **Frozen names:** what is stored where, event types and their fields, severity, which event may cause which, what starts and ends a state, 85 failures and the quantities | Whoever writes an interface, a model that logs, or a save |
| [04-the-why-trace.md](04-the-why-trace.md) | What is free, how the walk goes, which reading shows which event, what stands at a gap, the sentences, the Last Good Moment, and the trace of each way to break the supplied engine | Whoever builds the walk or its view |
| [05-the-inquiry.md](05-the-inquiry.md) | When an Inquiry opens, what it covers, how it closes, its words | The same, and the document on Crew |
| [06-heritage.md](06-heritage.md) | Which subsystem is proven and by what, tested limits, the life of a unit, **the frozen conditions of a band**, and the first day | Whoever builds bands, the Bench or a scenario |
| [07-checks-and-open-points.md](07-checks-and-open-points.md) | The Stand's 30 checks with their owners, what we ask of others, what is open | Whoever builds or tests any of it |
| [08-envelopes.md](08-envelopes.md) | What a point holds, inside and outside and how to name it, the page, the band laid over it, why a band is wide, what an update changes, when a flight plan is new | Whoever builds certification, the planner or a Margin Sheet |
| [09-the-atlas.md](09-the-atlas.md) | The pages of the worlds, how something new gets its name, and what is said where the release has no ground | Whoever builds beliefs about worlds, or a contact |
| [10-the-chronicle.md](10-the-chronicle.md) | The voice, what gets a line, **the facts that Studies and eras ask for**, the ledger, silence, the Almanac, what a shared file carries | Whoever builds Studies, capstones, the Chronicle or sharing |
| [11-against-the-real-world.md](11-against-the-real-world.md) | The page that compares the simulation with real flights, and how the build makes it | Whoever builds the packs or the Record |
| [12-checks-second-half.md](12-checks-second-half.md) | 28 checks with their owners, needs and open points | Whoever builds or tests any of it |
| [checks/check_traces.py](checks/check_traces.py) | The script that reads the tables of 03 and 04, tests them against each other and prints the traces | Whoever changes a table |
| [checks/check_envelopes.py](checks/check_envelopes.py) | The rule of 8.3 and the ledger of 10.6 in Python, with the examples, and the names of 6.6 and 10.4 against each other | Whoever builds either rule |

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
| Run | One Procedure's part of a test. A firing has one, a flight has one for each text that flew it (1.3) |
| Point | The conditions that one run reached. An Envelope is a list of them (8.2) |
| Fact | Something the program has done once, which a Study or an era's end may ask for (10.3) |
| Observation | The event by which an instrument or a person saw another event (3.2) |

## Where the numbers come from

- **The walk, the log, the statements, the Last Good Moment and the conditions** are the simulation team's (documents 10 and 15). We fix their names and what is shown.
- **The ways to break an engine, prices, jobs and first bands** are from the [Bench document](../articles/README.md), which computed them.
- **A number called "first figure"** is ours, chosen without a source, and can be changed by anyone who finds a better one.
- **Real accidents** test the tables for more than a stand: Apollo 13, CRS-7 and Ariane 501, as document 15 tells them.
