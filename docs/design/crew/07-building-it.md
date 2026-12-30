# 07 Building it

## 7.1 Which stage needs what

| Stage | What of this folder |
|---|---|
| The Stand | Nothing. TEST CONDUCTOR is a voice, and the name behind it comes with release 1 |
| The Seat | One person, who comes with the Scenario (below). Document 5 up to 5.6, because the first capsule can already kill somebody. An Inquiry opens as after any loss, since the Stand has them (REC 1.1), and nothing is grounded, because there is no crew to ground |
| Orbit and return | The same person, and 5.11's rule for a cabin that nobody can leave |
| Release 1 | Everything else: joining, names, training, careers, the page and the list, grounding with the board and the words of 5.8, the way home with its row and its search, HOME |

**The supplied person.** The flight of the Seat has Adaeze Okafor, call sign Bishop, voice 0 of the pilots, born in 1929. `tolerance = "typical"` means the multiplier 1 and, for each of the nine thresholds, the value that the simulation gives for the typical person: the median of its distribution where it has one, and the middle class where the draw is between classes (SIM 07, section 6). That document prints the nine, so that the reference flight comes out alike on every machine and no figure stands in two places. The entry stands in the file of the Scenario:

```toml
[[people]]
seat      = 1
given     = "Adaeze"
family    = "Okafor"
tradition = "igbo"
call_sign = "Bishop"
voice     = 0
born      = 1929-03-08
tolerance = "typical"      # or "drawn", with a `number` as in 1.3
```

**A Scenario, the Simulator and Free Flight** have people without a career:

- A Scenario names its own, as above. They are qualified for what it flies.
- The Simulator takes the people of the plan that is rehearsed, with the mean for every tolerance (GDD 5.8).
- Free Flight makes people when a seat is filled, by the rule of 1.4 from the seed of that session. They are qualified for everything, nobody trains, nobody ages out, nothing is grounded, and the dose counts as always, because radiation is a Law (GDD 8.1).
- **A bookmark** has its people as they are (6.1). A campaign that starts from the game's own bookmark of the capstone has three pilots, one of whom has flown.

## 7.2 Rows, commands and events

**The row of a person,** in the World as long as they are with the agency, and written once to the history when they leave or die:

| Field | Holds |
|---|---|
| `key` | `pilot` or `controller`, for a controller the position, and the number (1.3) |
| `name`, `typed_name` | Tradition, and the two names. What the player has written instead, or nothing |
| `born`, `joined` | Two dates |
| `mark`, `call_sign`, `voice`, `height` | 1.3 to 1.6. Empty for a controller, whose voice is the position's |
| `basic` | The day on which basic training was finished, or empty (2.2) |
| `qualified` | A list: cabin hash, capsule family, text hash, the family of the text (2.1), the day, and the job or flight that gave it |
| `known` | `well`, `hurt`, `ill`, `no-answer` or `died`, since when, until when, and the event that says so. This is 5.2, and the only state that a page, a caption or a rule reads |
| `flights` | For each: the test (REC 1.3), seat, time, highest load with its duration, dose as read |
| `dose` | The sum of what was read |
| `flying_ended` | Empty, or the date and one of `dose`, `age`, `injury`, `asked` |
| `post` | Empty, or `position`, `site` or `teacher`, with its id and date |

**What is hidden** stands beside it in the part of the save that no page and no script can read (TECH 04, section 3): the nine tolerances, the multiplier until the first flight has ended, what has been filled up of each limit, and how the person really is.

**The row of a flight** has the field `aboard` of REC 1.3, with an entry for each seat: the person, and at the end of the flight how they were, their dose and the highest load.

**Commands.** Each is written to the log like every command (TECH 04). Those with a C are Commits.

| Command | Has | Refused if |
|---|---|---|
| `ask-for-pilots` C | How many, 1 to 7 | The Study hasn't ended, or more than 14 could then fly |
| `train` C | The kind, the people, the flight plan | Somebody of them can't (2.4, the second to the fifth reason, and the seventh for a flight training), the group is too large, or the capsule's block has no unit |
| `stop-training` | The job | It has ended |
| `end-flying` C | The person | They have stopped already, or are aboard |
| `give-post` | The person, the post | They can still fly, or the post is taken |
| `name-person` | The person, the text | It is empty or longer than 40 letters |
| `change-call-sign` | The person, the word | They have flown, or it was given to somebody |

Who sits where is a part of the flight plan and comes with the starting Commit.

**Events.** Type 46 `person` of the Record (REC 3.4) has five words: 1 `joined`, 2 `trained`, 3 `last-flight`, 4 `took-post`, 5 `left`. It is said of the person, has severity 0 and is known when it is made. Falling ill, being hurt, dying and recovering are type 30 `health`, and reaching the dose is type 29 `crew-limit`. The state "doesn't answer" has no event, because nothing has happened that anybody knows of. It stands in the row with its time.

## 7.3 Does release 1 show a figure in a suit?

**Decided: no, on 30 December 2026. And so a cabin of release 1 seats one person.** The executive producer chose it from the two below, on this document's recommendation. The table and the reasons stay, because release 2 needs the figure and will ask the same questions.

| Moment of release 1 | Would it show a figure? |
|---|---|
| The seat | No. The player is in it, and no body of theirs is ever drawn (GDD 9.4, ART-32) |
| **The next couch, in a cabin for two or three** | **Yes.** The Bench allows 1 to 3 people today (BEN 9.4). A support for the head hides the neighbour's helmet, but a knee and the glove on the stick stay in view whenever the player looks down to that side. An empty couch where somebody sits would show the world wrong |
| From outside, through the window of a lit cabin at night | Only if we let the camera see in. The pane has a coating against glare. From outside it is a dark mirror, and at night a glow without shapes |
| After the splashdown | No. The crew stays in the capsule until it stands on the ship, and the flight ends there. If they have to get out before that, the seat ends as the hatch opens, and RECOVERY says how it goes |
| On the pad, before the count | No. The flight begins with the hatch shut |
| Work outside | There is none in release 1 (CAM 3.2) |
| The page of a person | No. It has the mark, drawn flat, as an instrument sign |

**What is lost without a figure.** A capsule for two or three, which the real programs built from 1964 on, with somebody beside the player who can take over. Neither crewed flight of the first era needs it: the hop and the first orbit are flown by one. The player knows people by their voice, their call sign and their page.

**What a yes costs.** One package more for a seated figure: the suit in the couch, moved only by its task, with visor, bands and lettering, and the tests ART-32 and ART-33 in full. Suited people are what a team like ours does worst (GDD 14.1, row 8), and release 2 needs them walking on the Moon anyway, with time to do it well.

**What follows from a no:**

- `crew` of `base.capsule` has the range 1 to 1 in release 1 and 1 to 3 from release 2 on (BEN 9.4, changed with this document and marked there as open until the answer). The Bench shows no value whose range is a single number, so the player sees no gap. Nothing in the simulation or in the rules here changes.
- ART-33 waits for release 2. ART-32 stays, because half of it is about the cockpit.
- The mark is given all the same, so that a pilot of the first era wears it on the Moon.

**If the answer is yes,** the plan needs a package `release/figures` after `release/crew`, and nothing else in this folder changes.

## 7.4 Checks

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| PPL-01 | The tables of this folder against each other and against PAC 10.1, REC 3.4 and CAM 2.4, and its arithmetic: `checks/check_crew.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| PPL-02 | What a page, a caption or a script can read of the people a stage has, before their first flight and after it: the supplied person at the Seat, 100 made by the generator from release 1 on | None of the nine tolerances, none of the multiplier and nothing of what has been filled up of a limit. After the first flight the use of air with its band and nothing else: 0 leaks | 1.3, 7.2 | Component test |
| PPL-03 | The seat in 5 flights of the supplied vehicle: a cabin that loses its air with the suit's regulator failed as well, until the person faints, and whose pressure comes back in time, the same without the pressure coming back, a capsule that breaks up on the way down, parachutes that don't open, and one with no trouble | The seat ends in the first frame in which the person can't act by the simulation's reckoning (CRW-M5, M12), and never in the fifth. The next frame is the Console of that flight, with the line of 5.3, and holds no sound of the cabin. In the first flight the seat can be taken again in the frame in which they say "Bishop here.", and in no earlier one | 5.3 | Headless mission |
| PPL-04 | What is said in the same 5 flights, and in the second and the fourth again with the link cut from the liftoff on, so seven runs in all | The lines of 5.4 that belong to each, with their speakers and their times, and no others of that table: 0 differences from the list that this check prints. Each death is said once, however many ways of 5.2 come true. After "Bishop died." 60 s without a step or an event. "Good test." never | 5.4 | Headless mission |
| PPL-05 | What gives a death away: 20 cases, each flown three times from one recorded set of readings of the vehicle, with only the person's hidden state different: fainted, dead, and nothing happened to them | Fainted and dead are the same up to the moment at which one of the four ways of 5.2 holds. The third is the same up to the first line that the person says or that is due from them, because somebody who is well answers. The captions, the frames, the steps of the clock and what a script can read are compared: 20 of 20. The control "Take the Seat" is offered in every run in which nobody has tried it | 5.2, 5.3 | Headless mission |
| PPL-06 | The panel after a death, for each row of the table of causes in 5.5 for which the Seat's own models have a death (struck, breakup, exploded, the cabin's pressure without a suit, and none seen), and once with Permanence on | The parts and words of 5.5 and no others, neither control with the focus, the clock held. The cause is the first row that fits a seen event, so the explosion stands before the breakup it caused. After "Go back" the person is as at the gate, with the same tolerances. With Permanence no "Go back" | 5.5 | Headless mission |
| PPL-07 | The lists of names: every file, and every pair of a given and a family name in it against `never.toml` | 24 traditions with at least 40 and 40 names, and in each at least 15 given names marked for women and 15 for men. The rules on form and the three on real people hold, with names compared as 1.4 says: 0 names against them. Every name has its entry in Wikidata, and every file its entry in the manifest | 1.4 | Component test |
| PPL-08 | The generator, for 1,000 seeds, with 100 pilots and 40 controllers each, who join in three different orders of days, and once more in a campaign opened from a bookmark | Name, age, birthday, tolerances and height are the same for each person in the first three. In the fourth the names, marks, call signs and voices are the same and the tolerances of whoever joins after the bookmark are not, which is 1.3's own rule. In any 24 pilots in a row 24 traditions. No family name twice among the 140. No mark and no voice twice among those who are there, no call sign twice at all. Ages from 28 to 38 and from 28 to 45, each year within a fifth of its share | 1.3 to 1.6 | Component test |
| PPL-09 | Joining in a campaign played from the first day to the first crewed flight, and a second one, without ever asking for pilots, played to the empty flight of the crew capsule | CONTROL on the first day, the others on the days of the table in 1.2, each with one line of the Chronicle. "Ask for pilots" is there from the day on which the Study ended and not before. Without pilots nothing else is held up, and CABIN joins all the same | 1.2 | Headless mission |
| PPL-10 | Fifteen trainings: each of the four kinds for 1, 2 and 3 people, then a `flight-short` for 2 while another runs, a `basic` for 3 that is broken off and booked again, and a `flight-long` for 2 of whom one is hurt | Days and hours of 2.2, the second begins when the first ends, nobody is qualified by the one that was broken off and nobody of that group can be booked for a flight training until it is done, the last is refused with the words of 2.4. The ways out in the row are the same as in the player's own rehearsal | 2.2 | Component test |
| PPL-11 | What counts as the same: 10 changes of a capsule and 10 of a text, five of each kind in the table of 2.1, among them another booster whose banks are folded, and a new gate in a copy of a supplied text | The qualification still holds in the ten that change nothing, and a `change` of 5 days is asked for in the other ten: 20 of 20 | 2.1 | Component test |
| PPL-12 | A crewed start against each of the 7 reasons of 2.4, against each pair that one person can have at once, and against a dose past the budget. Each is asked for a plan that flies on the day itself and for one that flies 40 days later | Refused with the words of the first that holds, each no longer than 37 characters with any call sign and any of the twelve months. No override is offered. The later plan is refused only where the reason still holds on its own day. With the dose the start can be made with one act, and the line stands past its limit beside the Commit | 2.4, 3.2 | Headless mission |
| PPL-13 | The dose of two people. A: two short flights, then one that reaches 600 mSv before its end, then one more that is tried. B: a flight planned past the budget and Committed, with a gate in the middle of it, then one more that is tried | The sum of the readings. One alert when 600 is reached. That flight goes on, and flying ends at the recovery with its line. B's flight is Committed with one act, and from then on its own gates read the plan's worst case as the limit. The last flight of each is refused with the words of 2.4 | 3.1 to 3.3 | Component test |
| PPL-14 | Sixty years with 14 pilots, the 6 positions and three Sites of which two have had no launch, without a flight | Nobody's flying ends before 60 or after it. The first pilot whose flying ends takes HOME, the second the Site with the most launches, the third and fourth the two others in the order in which they opened, and the fifth teaches. Each has a post 30 days after their last day, with its own line. Everyone leaves at 67. No position is empty for a day. No figure of a job, a band or an Envelope differs from a run without people | 3.3 to 3.6 | Component test |
| PPL-15 | The page and the row in the list of a person with 6 flights, a training, an illness and a post | Every part of 1.7 with the values of its row, and each row of 1.8 with its words. None of the words of REC-14's first list, and no total over a group | 1.7, 1.8 | Component test |
| PPL-16 | Landings of each class of 5.7, an illness of each class, a dose that kills 40 days later, and the panel for every row of 5.5 that PPL-06 leaves out and for which the simulation has a death | Severity, days and end of flying by the table. The late death is an event of its own with its alert and no two controls, the row of its flight is byte for byte the one that was written, the page says it below its head, the Chronicle has its line on that day, and no fact and no capstone is taken back | 5.5 to 5.7 | Headless mission |
| PPL-17 | Four Inquiries: after a death in which a part failed, after a death in which nothing of the vehicle failed, after an injury of severity 5, and after one of severity 2, each with every row of 5.9 | Grounded exactly where the table says: the blocks of the earliest seen event on a part that led to it and has severity 2 or more or is a leak or a crack, and in the second none, with the sentence of 5.9. The panel of 5.5 names that same part, and the free part of REC 4.1 where the two differ is not what is grounded. Nowhere in the fourth. An Inquiry into a death can't be closed before its 56th day, counted from the day the death was known, or before its last inspection. The board's hours are taken from no other job | 5.8, 5.9 | Headless mission |
| PPL-18 | A crew in orbit whose block is grounded, once with an empty Watch Bill and once with one that has a `quiet` for every name | One alert with the words of 5.10. The clock stops at each gate in both. With nobody answering, the gates end as in the same flight without the Inquiry, and the crew comes home | 5.10 | Headless mission |
| PPL-19 | The way home from 200 moments of 10 crewed flights, against a search of its own that tries every text at the same whole minutes, in the other order | The same text and the same start: 200 of 200. Where one finds none, so does the other. For 5 of the 200 moments a second run tries every text at every second and prints how many returns the minutes miss, as a figure to read and not a pass value | 4.3 | Component test |
| PPL-20 | The row for each case of 4.4 and each of 4.5, on the planner and at a gate of the same moment, and the alert when it turns to "none" | The words, with a date and a place in each and the figures of the Margin Sheet to its last digit. The planner and the gate show the same lines. The alert comes once, names what closed it with its date, and the Watch Bill can silence it | 4.4, 4.5 | Component test |
| PPL-21 | 1,000 tries of the program, on its own authority, to start or go on with a crewed flight whose way home reads "none" | None goes | 4.1 | Component test |
| PPL-22 | The words: every text in the packs that is about a person, and what PPL-04, 06, 15 and 16 produced | None of the words in the left column of 5.1 as whole words, with "lost" and "gone" allowed only where no person is their subject, as `checks/check_crew.py` tests them in this folder. No total of people | 5.1 | Component test |
| PPL-23 | HOME: the loop of one crewed flight with the position held and without | The same lines at the same times. Three kinds of them (3.5) have another speaker, whose voice is the one that this person had in flight | 3.5 | Headless mission |
| PPL-24 | Each command of 7.2, once as it should be and once against each reason for refusing it, and each word of event 46 | The row and the event that belong to it, and the line of the Chronicle for each word but `trained`, which has none. A refused one changes nothing | 7.2 | Component test |
| PPL-25 | The weekly campaign | A pilot is qualified for the hop on the day on which the crew capsule has flown empty. Every person's row, page and lines agree at the end. If somebody died, their line is there, and the campaign went on | 2.3, 5.6 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `seat/interfaces` | PPL-01 |
| `seat/person` | PPL-02 |
| `seat/game` | PPL-03, 04, 05, 06 |
| `release/names` | PPL-07 |
| `release/crew` | PPL-08, 10, 11, 13, 14, 15, 19, 21, 24 |
| `release/way-home` | PPL-20 |
| `release/campaign` | PPL-09, 12, 16, 17, 18, 22, 23 |
| `release/headless` | PPL-25 |

**Four of them rest on the two open points of 7.8,** and change with Puyang's answer: PPL-03 and PPL-05 on the cut to the Console and on one seat, PPL-06 and PPL-16 on the words at a death. Until the answer they measure this document's proposal, and whoever writes them should read 7.8 first.

What a machine can't measure is on the feel list: whether the cut to the Console is understood as what it is, whether the minute of silence is right, and whether a player who has kept a loss says afterward that the game was honest with them.

## 7.5 The six decision tests (GDD 2.6)

| Question | Joining, training, careers | The way home | Hurt or died |
|---|---|---|---|
| 1. Which noun? | Crew | Crew, as a reading of an Article against a Procedure | Crew |
| 2. Prediction, Commit, finding out, hand-over | The Commit: who flies, and what it costs to be ready | The prediction: what comes after the Commit | The finding out |
| 3. Which place? | The Manifest and the Record | The planner and the Console | The Console and the Record |
| 4. Headless, and against what? | Yes, against the tables here | Yes, against a search by force (PPL-19) | Yes, against the simulation's truth (PPL-05) |
| 5. Help: work or outcome? | Not Help. That controllers join by themselves saves work and changes no outcome | Not Help | Not Help |
| 6. Feel-review time | A quarter of an hour with the page of a person | With the first crewed orbit, which is on the list | One flight that ends badly, on the list at the Seat |

## 7.6 What this document needs from others

**Done in the change that brought this folder in,** in files that their owners lent us: type 46 `person` in REC 3.4 with its causes and its words, the same row in PRE-M10 of the simulation's document 15, "1 to 46" in the Record's `check_traces.py`, REC 5.3, 5.7, 10.2, 10.7 and 12 brought into line with documents 3 and 5 here, `crew` of BEN 9.4 at 1 to 1 for release 1 until Puyang answers, and the owners of the 25 checks in `docs/production/packages.toml`, written by the production thread.

**Done since, by their own threads:** PAC 3.2 has the seven reasons of 2.4 in the place of its two, PAC 10.2 the three more triggers for the question into the silence (5.4), and PAC 10.7 "when they can't act" in the place of "when they are hurt or unconscious" (pull request 157).

**Still asked for,** each from the thread that owns it:

- **The game design document,** now that the executive producer has approved the three places of 5.1, 5.3 and 5.6 (7.7): GDD 7.6 and 9.2 to say "died" of a person where they say "the loss of a Crew member", and GDD 9.4 to say what the player sees instead of an injury or a death, which is the cut of 5.3 and the list of 5.6. GDD 14.4 can then drop the question. Until that change the game design's own words win, by the rule of authority in the repository's README, and this folder says so in each of the three places.

- **The technical design** (taken over by its thread): that a silent flight with somebody aboard hasn't ended while anybody aboard doesn't answer, and that from the frame in which nobody aboard can act a vehicle's events, alerts and end count for the ground as they do with no crew aboard (5.3, 5.6). Its document 04, sections 2 and 5. REC 1.2 and 10.7 say the first with this change, in their author's words.
- **The simulation** (settled, and in that folder's next change): the multiplier scales the nine thresholds no longer and isn't shown (1.3), a tolerance that is drawn again comes from the seed, the person's number and the count of their cases, and CRW-M18 says that the days off are this document's (5.7). The days themselves, and the 60 days for a dose, came from that thread. **One thing there has no owner,** and 7.8 has it: what ends each state in which a person can't act.
- **The campaign:** "the first flight controller" in CAM 1.5 and 2.14, which say flight controllers in the plural, because only CONTROL is there on the first day (1.2).
- **The art, sound and interface direction** (agreed): the cut of 5.3, a voice for life, and the rule for outside a vehicle in its section 7. New: the coating of the capsule's window (7.3), and the words of 4.4 and 4.5 as the final ones of its section 5, which IFC leaves open.
- **The Bench:** `crew` back to 1 to 3 if Puyang says yes to figures (7.3).
- **Sites** (agreed): the training building with its simulator and its crew of 6, the board of 10, the ship's 15 knots and the longest wait for a splashdown, which its script now works out as 19 hours with one ship, 13 with two and 9 with three. Its 8.8 lets "Ask for pilots" book the building in the same Commit where none stands, since building it takes 120 days, so the player still has one decision and the training waits for the building (1.2).

## 7.7 Decided here, and easy to change

**Two things the executive producer decided,** both on 30 December 2026, and neither is ours to change:

- **Release 1 draws no figure in a suit,** and a cabin of release 1 has one seat (7.3).
- **The three places where the words at a death go past the letter of GDD 7.6 and 9.4 are approved:** the cut to the ground Console (5.3), "died" in the place of "lost" (5.1), and the list of what would have changed the outcome (5.6). The game design document is asked to say the same (7.6).

The rest of this section is ours:

- Pilots join without a choice between candidates (1.2).
- Everyone aboard needs the whole qualification, not only the commander (2.4).
- A qualification never runs out by time (2.1).
- Flying ends at 60, work at 67 (3.3, 3.4).
- HOME has three lines, and only a pilot whose flying has ended can hold it (3.5).
- An injury of the class "serious" that comes from a load ends flying, and a serious illness costs 90 days (5.7).
- The question comes after 5 s, three times, 10 s apart, and again each hour (5.4).
- A minute of silence on the loop, and none that the player has to sit through (5.4, 5.6).
- The names of astronauts who flew before 1975 aren't used as family names (1.4).
- Every number marked (F).

## 7.8 Open points

- **What ends a state in which a person can't act** has no owner. For several conditions the simulation's document 07 stops there and says nothing further, and the thread that owns it couldn't write that part. Nothing in this folder waits for it: whether somebody is alive is the simulation's alone (5.2), somebody in such a state doesn't answer until it says more, and PPL-06 lists only the causes whose models exist. Whoever takes it should put it in document 07 and not here, and this folder will cite it.
- **The days of training** are too short or too long only for a player who has to wait for them. To be looked at with the first eight people who play the whole era.
- **Whether three spreads are the right edge** for calling a death from a reading (5.2), when RECOVERY needs hours to get there.
- **Names in other scripts and other word orders,** when the game is translated.
- **The report date of the Apollo 204 board** (5.8) and the text of NASA-STD-3001 itself on what counts for the career dose (3.1), which we have read only in the agency's own summary.
