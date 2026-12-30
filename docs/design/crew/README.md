# The Crew

The named people of the agency: how they join, what they have to learn before they fly, how much radiation a career may take, what they do afterward, and what the player hears and reads when one of them is hurt or dies. The game design document asks for this document in its section 14.4. It says why there are people in the game (GDD 7.6, 9.4), and this folder says how, down to the names, dates, sentences and rules that a program needs.

Status: 30 December 2026. Documents 1 to 5 and 7 cover release 1. Document 6 is one page on releases 2 to 5.

**Two things in it are proposals and wait for Puyang** (7.8). Until each is answered the approved game design holds, and nothing here settles it:

1. **Whether release 1 draws a figure in a suit** (7.3). This folder is written for the answer "no", and so for a cabin of one seat. The rules are written for several seats all the same, so a yes changes only 7.3 and the range of `crew` in BEN 9.4.
2. **Three places where the words at a death go past the letter of GDD 7.6 and 9.4:** the cut to the ground Console (5.3), "died" in the place of "lost" (5.1), and the list of what would have changed the outcome (5.6). Each is marked where it stands.

## In one paragraph

A person has a name, a call sign, a voice and a page that remembers what they did. Flight controllers are there from the first firing. Pilots join when the player asks for them, a few at a time, and learn to fly while the crew cabin is being built. Nobody has a score. What a person can do is a list of flights they are qualified for, and training costs days and the time of the people who train them. Every flight says how its crew comes home, and nobody leaves without that unless the player decides it. When someone dies, the game says so in plain words and at once, shows nothing of it, and holds back every other crew from the same hardware until the player has answered what happened.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 The people](01-the-people.md) | Who joins when, what is fixed on that day, names, call signs, voices and marks, the page of a person | Whoever builds people, names, voices or the Manifest |
| [02 Training and seats](02-training-and-seats.md) | What a person is qualified for, how long the training takes and what it costs, what a seat asks for, the reasons why a crewed start can't be made | The same, and whoever builds the planner or the starting Commit |
| [03 Dose and careers](03-dose-and-careers.md) | The budget of radiation, how flying ends, and what a person does at a Console or in command of a Site | Whoever builds people or the Chronicle |
| [04 The way home](04-the-way-home.md) | What counts as a way home, how the best one is found, the words of the row and of "none" | Whoever builds the planner or a Commit Gate |
| [05 When someone is hurt or dies](05-when-someone-is-hurt-or-dies.md) | What the agency knows and from when on, what is said on the loop, when the seat ends, the panel, the Record, the Inquiry, grounding, and what is shown outside a vehicle | Everyone at the Seat and after it |
| [06 The later releases](06-the-later-releases.md) | One page: what must stay possible, and how far work in a suit goes | Whoever changes a rule of this folder |
| [07 Building it](07-building-it.md) | Rows, commands and events, which stage needs what, whether release 1 shows a figure in a suit, the checks and their owners, needs and open points | Whoever builds or tests any of it |
| [checks/check_crew.py](checks/check_crew.py) | The script that works out the numbers of this folder and tests its tables against each other and against other documents | Whoever changes a number |

**Citing.** "PPL 5.4" is section 5.4 of document 05. Checks are PPL-01 and up. "PPL" stands for people, because the simulation's crew models already have CRW. Section numbers are stable, new material gets a new number, and old ones are not used again.

## Words

| Word | Here |
|---|---|
| Person | A named member of the Crew. The game says the name or the call sign, or "they" |
| Pilot | A person who can take a seat in a vehicle. In release 1 everyone aboard is one |
| Controller | A person who holds a position on the radio loop. The loop says the position, the pages say the name |
| Position | A place on the loop with a voice: CONTROL, PAD, PROPULSION, GUIDANCE, CABIN, RECOVERY (PAC 10.1), and HOME (3.5) |
| Text | One Procedure, as in PAC. A flight is several texts, one after another |
| Qualified | Allowed to take a seat on a flight with this text and this cabin (2.1) |
| Way out | What a stop or an abort does from here (PAC 8.8) |
| Lost | Said of machines. Never said of a person |

## Where the numbers come from

- **What a body stands, uses and dies of** is the simulation's (SIM 07 with its models CRW-M1 to M20, and SIM 08 for the dose).
- **Hours of work, the simulator and the recovery ship** belong to the documents on Sites. The figures here are agreed with their author.
- **The words of a loss** follow the frame that the Record leaves for them (REC 1.2, 5.3 to 5.7, 10.7).
- **"(F)"** marks a first figure. It is ours, chosen without a source, and can be changed by anyone who finds a better one.
- **What a real program did** stands beside our figures where we found it, with its source and with "unconfirmed" where we haven't read it there ourselves.
