# 03 Dose and careers

## 3.1 The budget

**Every person has 600 mSv for life,** the same for every age and sex. It is the limit of NASA's standard: "total career effective radiation dose due to space flight radiation exposure shall be less than 600 mSv" ([NASA, technical brief on radiation](https://www.nasa.gov/wp-content/uploads/2023/03/radiation-protection-technical-brief-ochmo.pdf); CRW-M17).

- **What counts:** the effective dose from everything outside and aboard, from the liftoff to the splashdown: belts, storms, cosmic rays, and later a reactor of the agency's own. The simulation has it for each person (SIM 08).
- **What doesn't count:** life on the ground, and the X-rays of a doctor. The standard counts only what comes from spaceflight.
- **Who reads it.** Everybody aboard has a small dosimeter, which is part of the suit and no Article. The reading reaches the ground with the other readings of the cabin, or at the recovery. Until then the ground has the figure of the plan. For somebody who doesn't come back it stays at the last reading.
- **What is left** stands on the page of the person and in the list as "14 of 600 mSv".

**How far it is away.** At the height of a space station the simulation gives 0.67 mSv a day under a quiet Sun (SWX-V13). A stay of 30 days, the longest that a capsule has stores for, takes 20 mSv, a thirtieth of the budget. 600 mSv are 895 days there. So nobody comes near the limit in the first era by staying low. The inner belt changes that within hours, and so does a storm outside the Earth's field, which is why the figure is there from the first flight.

## 3.2 Before a flight

The line `crew-dose` of the Margin Sheet (BEN 10.8) has the dose of the plan with its band, and as its limit what is left to the person aboard who has the least left. The line names that person.

- **Past its limit it is a line like any other.** The gate reads no go, and the player can go past it (GDD 5.7). So somebody can be sent on a flight that uses up their budget, as a decision with a name on it. The crossing of the last era needs that (CAM 5). The program never does it by itself: a flight whose worst case doesn't clear every line isn't authorized (GDD 7.3).
- **Going past it sets the limit for that flight.** For each person whose budget the plan passes, the limit is from then on the worst case of that plan. Otherwise every gate of a long flight would read no go for something that was decided at the first.
- **The way home counts it too** (4.2).
- **Two more figures are advice.** 250 mGy-Eq to the blood-forming organs in 30 days, and 500 in a year (CRW-M17). They stand under the line only when a plan takes more than half of one of them. They hold nobody back.

## 3.3 How flying ends

| Cause | When | Words on the page |
|---|---|---|
| **The budget** | The dose has reached 600 mSv | "Has had the dose of a career." |
| **Age** | The 60th birthday (F). Only a liftoff on that day or after it is refused. Whoever is aboard comes home first | "Flew until 60." |
| **A bad injury** | An injury of the class "serious" (5.7) | "Was hurt in {vehicle} and doesn't fly any more." |
| **The player** | The act "Ends flying" on the page, with its guard. It can't be taken back | "Stopped flying on {date}." |

- **On the day the budget is reached** the flight goes on, because nothing in the air can be done about it and the crew is needed. One alert says it: "{Name} has reached 600 mSv. This is their last flight." If the plan didn't have it, no return can count any more for this person's dose, so the row of the way home names it and the player decides at the next gate (4.5).
- **The flying ends when they are recovered,** or on the ground at once. On that day the Chronicle gets its line: "{Name} flew for the last time, and took {the position or the Site}." (REC 10.2, kind 6). For somebody who had never flown it is: "{Name} stopped flying, and took {the same}."
- **Nobody is grounded for good by a count of flights,** and nobody retires while they are aboard.
- **Why 60.** It is a first figure. A person who joins between 28 and 38 can then fly for 22 to 32 years, which is long enough to be known by, and short enough that a program of a century sees four generations.

## 3.4 What happens to a person who stops

They go on working for the agency, on the ground. The player can choose among what is free, on the page of the person or in the alert that says it. If the player does nothing for 30 days, the program takes the first of this list that is free:

1. The position HOME (3.5).
2. The command of a Site that has none (3.6), the Site with the most launches first.
3. Teaching at the training building. There is always room.

They can be given something else later, at any time.

- **None of it changes a figure.** No veteran widens an Envelope, shortens a training or makes a crew work faster (GDD 7.3, 7.6). What they bring is a voice and a name that the player knows, in a place where the player keeps meeting it.
- **At 67 (F) a person leaves the agency,** on their birthday: "{Name} left the agency." A controller does too. For a position the next holder joins on the same day, with "{Name} joined." So a position has a new name once in about thirty years, and the same voice.
- **The game doesn't follow them after that.** Nobody dies of age in it, nobody dies by a draw, and no line says what became of them.

## 3.5 At a Console

**HOME is the seventh position** (PAC 10.1). It speaks to crews and to nobody else, and only someone who has been a pilot can hold it. While nobody does, CONTROL says its lines, so nothing is missing from the loop. There is one HOME at a time.

| HOME says | When (all else as in PAC 10.2 and 5.4) |
|---|---|
| "We read you again." | The link to a crew is back after more than 10 s |
| "{Call sign}, do you hear us?" and "{Call sign} does not answer." | 5.4 |
| "{Call sign}, we hear you." | A crew has answered such a call |

Every gate, step, abort and alert stays CONTROL's, because a listener has to know without thinking who gives an order. So the text of the loop is the same with and without HOME. What is different is the voice: it is the one that the player has heard from the cockpit for years.

## 3.6 In command of a Site

- **One person for each Site,** and a Site can do without. The name stands at the head of the Site's page, with the date.
- **In release 1 that is all.** The commander gives no orders of their own, asks for nothing and has no effect on any job.
- **From the first Site away from the Earth on** the commander is the person through whom the player acts there (GDD 5.13), and the CONTROL of that Site (PAC 10.1) has their voice. So a pilot whom the player brought up in the first era can be the one who answers from the Moon in the second. That is what the career is for.
