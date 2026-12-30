# 02 Training and seats

## 2.1 What a person is qualified for

**Basic training** makes a pilot. After it a person can learn flights.

**After that a person is qualified for a text in a cabin,** such as "Orbit and return, in the capsule". A list of these pairs is all that the game knows about what somebody can do. There are no levels, and nobody becomes a better pilot by a number: no training and no flight changes the physics, a tolerance or an Envelope (GDD 7.3, 7.6). How fast somebody works in the simulation hangs on sleep, air and load (CRW-M19) and on nothing here.

**What counts as the same cabin, and as the same text.** Hardware and texts change all the time, and nobody should have to learn an old cockpit anew because the heat shield got thicker.

| | It is the same if | So this changes nothing | And this does |
|---|---|---|---|
| **Cabin** | The faces of its panel that belong to parts on the seat's side of every separation stand in the same places (PAC 9.2, 9.5) | A thicker shield, more stores, another booster, whose banks are folded and leave on the way | A second tank with its valves, another way of steering, one seat more |
| **Text** | It has the same steps with the same gates, limits by kind, and ways out. Values of the plan, comments and the numbers in a limit don't count | A pitch table for a heavier capsule, a limit that is 5% tighter | A new gate, another ending, a step that a hand has to do |

In code each is a hash: of those faces with their places, and of the text's tree without its numbers. A pair is stored as the two hashes with the id of the capsule's family and the family of the text. **The family of a text** is the id of the supplied or written text that it came from, which a copy keeps (PAC 1.6). So `own.orbit-2` has the family of `base.orbit`, and a new gate in it costs the 5 days of a `change` and not the 30 of a flight training.

**A pair is won in two ways** (GDD 7.6): by training (2.2), and in flight. Everybody who was aboard and was recovered alive (REC 1.2, CAM 2.6) is from then on qualified for every text that ran to its end with them aboard, in this cabin. So a crew that had to come home by a text it had never trained is qualified for it afterward.

**A pair is never lost by time.** It ends with flying (3.3). It just doesn't fit any more when the cabin or the text has changed.

## 2.2 Training

Training is a job on a Site, like a build or an inspection (BEN 5.7). It is booked with a Commit, on the Manifest or from the starting Commit (2.4), for a group of people who train together.

| Training | For | People together | Days | Hours of the trainers |
|---|---|---|---|---|
| `basic` | Becoming a pilot. Booked by itself when pilots join, and again for anybody who hasn't finished it | 1 to 7 | 180 (F) | 8,640 |
| `flight-short` | A flight plan with a text that somebody in the group isn't qualified for, if the plan takes less than an hour from the liftoff to the splashdown | 1 to 3 | 30 (F) | 1,440 |
| `flight-long` | The same, if it takes an hour or more | 1 to 3 | 60 (F) | 2,880 |
| `change` | The same, if everybody in the group has already been qualified for texts of these ids in a cabin of this family, so that only the hashes differ | 1 to 3 | 5 (F) | 240 |

- **What it costs.** The training building has a crew of its own, 6 people for 8 hours a day, and does one training at a time. So a day of training is 48 hours, and a second group waits until the first is done. No other work of the agency waits for it (Sites).
- **What a group trains** is a flight plan: all of its texts, its return, and every way out they have. When the job ends, each person is qualified for all of them.
- **What has to exist.** The block of the capsule, at least one unit of it Committed to be built, and a version of each text. The Commit that books the training makes that version, as a starting Commit does (PAC 1.6). Nothing needs to have flown.
- **What happens in it.** The program flies the plan in the Simulator once as planned and once for each way out, with a failure that calls for it, on mean values. That is a rehearsal like the player's own (GDD 5.8), and it uses the same code. It is worked out when the job is booked.
- **What it says.** The row of the training lists each way out with what came of it: "Lived." or "Nobody lives through a stop between 61 and 74 s after the liftoff: the parachute has no time to open." That is a finding about the vehicle and no exam for the people. The training ends on its day either way, and the line stands beside the starting Commit until the plan has changed.
- **The player can sit in.** Any of these runs can be flown by hand in the Simulator, as often as the player likes. It costs no days and changes nothing about the job. A rehearsal that isn't booked as training trains nobody (GDD 5.8).
- **It can be broken off.** The days are gone, and nobody has learned anything that counts. A pilot whose `basic` was broken off has no day in the field `basic` of their row (7.2). They can be booked for `basic` again, and until it is done they can't be booked for a flight training and can't be put in a seat. The seventh reason of 2.4 says so.
- **A person in training** can't fly in that time. Hurt or ill people aren't booked.

**What real programs took.** The first group of cosmonauts began on 15 March 1960, and the first three were picked on 18 January 1961, after ten months ([NASA](https://nasa.gov/history/60-years-ago-soviets-select-their-first-cosmonauts)). Our 180 and 60 days to a first orbit are eight. For the first American in space the trainers ran 55 to 60 hours a week in the three months before the flight, and he flew 120 simulated flights in them over his whole training ([SP-4201, chapter 11](https://www.american-spacecraft.org/documents/sp-4201/chapter-11.html)). Our 30 days are shorter, because the group does nothing else.

## 2.3 How it lies in the first era

Dates of the reference campaign (CAM 2.4) with the figures of 2.2. The script works them out.

| Day | What |
|---|---|
| In 1958 | The first capsule comes back from orbit. The Study of the crew cabin begins |
| 31 December 1958, the latest day of that year | The player asks for three pilots |
| 29 June 1959 | Basic training ends |
| 29 July 1959 | They are qualified for the hop |
| 27 September 1959 | They are qualified for the orbit |
| In 1959 | The crew capsule flies empty |
| In 1960 | The hop, if the player wants it. Then the first crewed orbit and return |

So training never decides the date of the first crewed flight, if the player thinks of it when the Study begins. If they don't, the starting Commit tells them (2.4).

## 2.4 What a seat asks for

A flight plan with a crew cabin has a row for each seat. The player puts people into seats when they make the plan, and can change that until the starting Commit. In release 1 a cabin has one seat, which follows from 7.3 and waits for Puyang with it. The rules are written for several, so that none of them changes when the second one comes.

- **What the plan proposes:** the people who are ready on that day and qualified for every text of the plan, in the order in which they joined, as many as there are seats. If there are none, it proposes those who are ready, and shows which training they lack.
- **A seat can stay empty.** A flight with nobody aboard is an uncrewed flight, whatever the cabin has (PAC 11.2, `crew-aboard`).
- **Seat 1 has the commander.** The player acts through that person unless they pick another seat. The flight has the commander's call sign (1.5).
- **With two people in one cabin,** each can do everything that the panel can. Changing from one to the other is a Pull-Back of a few seconds (GDD 5.12).

**When a crewed start can't be made.** [PAC 3.2](../procedures/03-commit-gates.md#32-the-starting-commit) has the list of reasons, of which the first that holds is shown in the place of the control. With somebody aboard these seven stand in it, in this order, where that list has its two about a crew. One row of the panel has room for about 37 characters, so the words are short, a month is written in three letters, and one action on the row shows the whole.

**Each of them is asked for the planned day of the liftoff,** which the plan gives, and not for the day of the Commit. So a plan that flies on 12 June can be Committed on 1 May with somebody who trains until 30 May or is hurt until then. Whoever is aboard another flight on that day is the third row, and the dose is asked for the whole flight (3.2).

| Reason | In the row | The whole, and one act beside it |
|---|---|---|
| A part of the vehicle is grounded (5.8) | "Block 2 is grounded for crews." | "Inquiry 3 is open on the escape motor of block 2." Opens the Inquiry |
| Someone in a seat has stopped flying or has died | "Bishop doesn't fly any more." | "{Name} stopped flying on {date}." or "{Name} died on {date}." Choose another |
| Someone is aboard another vehicle, or on an earlier plan that isn't over by then | "Bishop is on another flight." | "{Name} is aboard {vehicle} until {date}." Choose another |
| Someone is hurt or ill | "Bishop is hurt until 30 Sep." With "ill" for an illness | "{Name} was hurt on {date} and can fly again on {date}." Choose another |
| Someone is in training | "Bishop trains until 30 Sep." | "{Name} is in training for {texts} until {date}." The plan moves to that date |
| Someone isn't qualified for a text of the plan | "The commander isn't qualified." For another seat "Bishop isn't qualified." | "{Name} hasn't trained {text} in this cabin. That takes {days} days and is done on {date}." Books the training, with a Commit of its own, and the plan moves to that date |
| Someone hasn't finished basic training | "Bishop can't fly yet." | "{Name} is not a pilot yet. Basic training takes 180 days." Books it, with a Commit of its own |

- **None of these can be overridden,** because each says that something is missing, and none that something is dangerous. What is dangerous is a line of the Margin Sheet, and there the player decides (GDD 5.7). The one exception is a grounded block, and GDD 7.6 has it so.
- **The dose isn't among them.** A plan that would take somebody past the budget is a line of the Margin Sheet past its limit (3.2).
- **When the last job before the run is done,** the same is asked again. If one holds now, the run doesn't begin and the entry of the Manifest is held, as for any other reason (PAC 12.7, `held`).

## 2.5 The person through whom the player acts

- **In the Seat** the player is in the place of one named person: their eyes, their ears, their call sign. What the player does is written to the Record with that person's name (REC 3.4, `command`).
- **The simulation never touches the player's hands.** A tired person works slower at the crew's own tasks, and the stick in the player's hand answers as always (CRW-M19).
- **What that person feels** the player reads on instruments, and the interface shows a narrowing view by the vision of CRW-M12.
- **Anybody aboard can say what they see.** The lines of PAC 10.2 for "the person aboard" are the commander's. If the commander can't act, the person in the next seat has them.
- **When that person can't act any more,** the seat ends (5.3).
