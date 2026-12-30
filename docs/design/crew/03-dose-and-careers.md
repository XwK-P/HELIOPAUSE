# 03 Dose and careers

## 3.1 The budget

**Every person has 600 mSv for life,** the same for every age and sex. It is the limit of NASA's standard: "total career effective radiation dose due to space flight radiation exposure shall be less than 600 mSv" ([NASA, technical brief on radiation](https://www.nasa.gov/wp-content/uploads/2023/03/radiation-protection-technical-brief-ochmo.pdf); CRW-M17).

- **What counts:** the effective dose from everything outside and aboard, from the liftoff to the splashdown: belts, storms, cosmic rays, and later a reactor of the agency's own. The simulation has it for each person (SIM 08).
- **What doesn't count:** life on the ground, and the X-rays of a doctor. The standard counts only what comes from spaceflight.
- **Who reads it.** Everybody aboard has a small dosimeter, which is part of the suit and no Article. The reading reaches the ground with the other readings of the cabin, or at the recovery. Until then the ground has the figure of the plan. For somebody who doesn't come back it stays at the last reading.
- **What is left** stands on the page of the person and in the list as "14 of 600 mSv".

**How far it is away.** At the height of a space station the simulation gives 0.67 mSv a day under a quiet Sun (SWX-V13). A stay of 30 days, the longest that a capsule has stores for, takes 20 mSv, a thirtieth of the budget. 600 mSv are 895 days there. So nobody comes near the limit in the first era by staying low. The inner belt changes that within hours, and so does a storm outside the Earth's field, which is why the figure is there from the first flight.

## 3.2 Before a flight

The line `crew-dose` of the Margin Sheet has the dose of the plan with its band. Its limit is BEN 9.4's: what is left of the budget of the person aboard who has the least left, and 250 mGy-Eq to the blood-forming organs in 30 days, whichever binds first (CRW-M17). The line names that person and says which of the two it is against.

- **Past its limit it is a line like any other,** and no gate limit. It stands past its limit beside the Commit and on the gate's panel, and changes nothing about either (PAC 3.2, GDD 5.7, BEN 2.5). So somebody can be sent on a flight that uses up their budget, with one act and no second question, as a decision with a name on it. The crossing of the last era needs that (CAM 3.5). The program never does it by itself: a flight whose worst case doesn't clear every line isn't authorized, so no waiver is offered and no delegated flight starts (GDD 5.11, 7.3).
- **Going past it sets the limit for that flight.** For each person whose budget the plan passes in its worst case, the limit is from then on that worst case. The line at the Commit says so: "Bishop's budget: 640 mSv at worst, and 600 are left. This flight sets that as their limit." The way home is read at its worst case too (4.2), so the two agree and no gate of a long flight reads "none" for something that was decided at the first.
- **The way home counts it too** (4.2).
- **The 500 mGy-Eq of a year** (CRW-M17) stand under the line when a plan takes more than half of them. They hold nobody back, as no line does.

## 3.3 How flying ends

| Cause | When | Words on the page |
|---|---|---|
| **The budget** | The dose has reached 600 mSv | "Has had the dose of a career." |
| **Age** | The 60th birthday (F). Only a liftoff on that day or after it is refused. Whoever is aboard comes home first | "Flew until 60." |
| **A bad injury** | An injury of the class "serious" (5.7) | "Was hurt in {vehicle} and doesn't fly any more." |
| **The player** | The act "Ends flying" on the page, with its guard. It can't be taken back | "Stopped flying on {date}." |

- **On the day the budget is reached** the flight goes on, because nothing in the air can be done about it and the crew is needed. One alert says it: "{Name} has reached 600 mSv. This is their last flight." If the plan didn't have it, no return can count any more for this person's dose, so the row of the way home names it and the player decides at the next gate (4.5).
- **The flying ends when they are recovered,** or on the ground at once. On that day the Chronicle gets one line: "{Name} flew for the last time.", or "{Name} stopped flying." for somebody who never flew. The post has a line of its own on the day it is taken (3.4), because a line is never changed (REC 10.1).
- **Nobody is grounded for good by a count of flights,** and nobody retires while they are aboard.
- **Why 60.** It is a first figure. A person who joins between 28 and 38 can then fly for 22 to 32 years, which is long enough to be known by, and short enough that a program of a century sees four generations.

## 3.4 What happens to a person who stops

They go on working for the agency, on the ground. The player can choose among what is free, on the page of the person or in the alert that says it. If the player does nothing for 30 days, the program takes the first of this list that is free:

1. The position HOME (3.5).
2. The command of a Site that has none (3.6), the Site with the most launches first.
3. Teaching at the training building. There is always room.

They can be given something else later, at any time.

- **The day the post is taken** the Chronicle has its line: "{Name} took {the position}." "{Name} took command of {Site}." "{Name} teaches at the training building." (REC 10.2, kind 6). It is the event `took-post` (7.2).
- **Of two Sites with the same number of launches,** and of Sites that have had none, the one that opened first is taken. Only a Site that launches, builds or tests can have a commander. A tracking station can't.
- **None of it changes a figure.** No veteran widens an Envelope, shortens a training or makes a crew work faster (GDD 7.3, 7.6). What they bring is a voice and a name that the player knows, in a place where the player keeps meeting it.
- **At 67 (F) a person leaves the agency,** on their birthday: "{Name} left the agency." A controller does too. For a position the next holder joins on the same day, with "{Name} joined." So a position has a new name once in about thirty years, and the same voice.
- **The game doesn't follow them after that.** Nobody dies of age in it, nobody dies by a draw, and no line says what became of them.

## 3.5 At a Console

**HOME is the seventh position** (PAC 10.1). It speaks to crews and to nobody else, and only a pilot whose flying has ended can hold it, whether they ever flew or not. While nobody does, CONTROL says its lines, so nothing is missing from the loop. There is one HOME at a time.

| HOME says | When (all else as in PAC 10.2 and 5.4) |
|---|---|
| "We read you again." | The link to a crew is back after more than 10 s |
| "{Call sign}, do you hear us?" and "{Call sign} does not answer." | 5.4 |
| "{Call sign}, we hear you." | A crew has answered such a call |

Every gate, step, abort and alert stays CONTROL's, because a listener has to know without thinking who gives an order. So the text of the loop is the same with and without HOME. What is different is the voice: it is the one that the player has heard from the cockpit for years.

## 3.6 In command of a Site

- **One person for each Site,** and a Site can do without. The name stands at the head of the Site's page, with the date.
- **In release 1 that is all.** The commander gives no orders of their own, asks for nothing and has no effect on any job.
- **Which Consoles a vehicle and a Site carry** is PAC's and the campaign's (GDD 14.4, CAM 3.4). What this document adds is who may sit at one: anybody of the Crew who is at that place, and in release 1 that is the Earth alone.
- **From the first Site away from the Earth on** the commander is the person through whom the player acts there (GDD 5.13), and the CONTROL of that Site (PAC 10.1) has their voice. So a pilot whom the player brought up in the first era can be the one who answers from the Moon in the second. That is what the career is for.
