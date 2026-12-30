# 07 Building it

## 7.1 Which stage needs what

| Stage | What of this folder |
|---|---|
| The Stand | Nothing. TEST CONDUCTOR is a voice, and the name behind it comes with release 1 |
| The Seat | One person, who comes with the Scenario (below). Document 5 up to 5.6, because the first capsule can already kill somebody. Without an Inquiry the panel says "Keep it" without its second sentence |
| Orbit and return | The same person. The row of the way home from the plan's own return (4.3, step 1), and the words of 4.4 |
| Release 1 | Everything else: joining, names, training, careers, the page and the list, Inquiries and grounding, the best return, HOME |

**The supplied person.** The flight of the Seat has Adaeze Okafor, call sign Bishop, voice 0 of the pilots, born in 1929. Every tolerance and the multiplier are 1, the typical person, so that the reference flight comes out alike on every machine. The entry stands in the file of the Scenario:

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
- Free Flight makes people when a seat is filled, by the rule of 1.4 from the seed of that session. They are qualified for everything, nobody trains, nobody ages out, nothing is grounded, and the dose counts as always, because it is a Law (GDD 8.2).
- **A bookmark** has its people as they are (6.1). A campaign that starts from the game's own bookmark of the capstone has three pilots, one of whom has flown.

## 7.2 Rows, commands and events

**The row of a person,** in the World as long as they are with the agency, and written once to the history when they leave or die:

| Field | Holds |
|---|---|
| `key` | `pilot` or `controller`, for a controller the position, and the number (1.3) |
| `name`, `typed_name` | Tradition, and the two names. What the player has written instead, or nothing |
| `born`, `joined` | Two dates |
| `mark`, `call_sign`, `voice`, `height` | 1.3 to 1.6. Empty for a controller, whose voice is the position's |
| `qualified` | A list: cabin hash, capsule family, text hash, text id, the day, and the job or flight that gave it |
| `known` | `well`, `hurt`, `ill`, `no-answer` or `died`, since when, until when, and the event that says so. This is 5.2, and the only state that a page, a caption or a rule reads |
| `flights` | For each: the test (REC 1.3), seat, time, highest load with its duration, dose as read |
| `dose` | The sum of what was read |
| `flying_ended` | Empty, or the date and one of `dose`, `age`, `injury`, `asked` |
| `post` | Empty, or `position`, `site` or `teacher`, with its id and date |

**What is hidden** stands beside it in the part of the save that no page and no script can read (TECH 04, section 3): the nine tolerances, the multiplier until the first flight has ended, what has been filled up of each limit, and how the person really is.

**The row of a flight** has one field more than REC 1.3 lists: `aboard`, with an entry for each seat: the person, and at the end of the flight their state, dose and highest load.

**Commands.** Each is written to the log like every command (TECH 04). Those with a C are Commits.

| Command | Has | Refused if |
|---|---|---|
| `ask-for-pilots` C | How many, 1 to 7 | The Study hasn't ended, or more than 14 could then fly |
| `train` C | The kind, the people, the flight plan | Somebody of them can't (2.4, the second to the fifth reason), the group is too large, or the capsule's block has no unit |
| `stop-training` | The job | It has ended |
| `end-flying` C | The person | They have stopped already, or are aboard |
| `give-post` | The person, the post | They can still fly, or the post is taken |
| `name-person` | The person, the text | It is empty or longer than 40 letters |
| `change-call-sign` | The person, the word | They have flown, or it was given to somebody |

Who sits where is a part of the flight plan and comes with the starting Commit.

**Events.** Type 46 `person` of the Record (REC 3.4) has five words: 1 `joined`, 2 `trained`, 3 `last-flight`, 4 `took-post`, 5 `left`. It is said of the person, has severity 0 and is known when it is made. Falling ill, being hurt, dying and recovering are type 30 `health`, and reaching the dose is type 29 `crew-limit`. The state "doesn't answer" has no event, because nothing has happened that anybody knows of. It stands in the row with its time.

## 7.3 Does release 1 show a figure in a suit?

**Recommended: no. And so a cabin of release 1 seats one person.** Puyang decides it.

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

- `crew` of `base.capsule` has the range 1 to 1 in release 1 and 1 to 3 from release 2 on. The Bench shows no value whose range is a single number, so the player sees no gap. Nothing in the simulation or in the rules here changes.
- ART-33 waits for release 2. ART-32 stays, because half of it is about the cockpit.
- The mark is given all the same, so that a pilot of the first era wears it on the Moon.

**If the answer is yes,** the plan needs a package `release/figures` after `release/crew`, and nothing else in this folder changes.

## 7.4 Checks

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| PPL-01 | The tables of this folder against each other and against PAC 10.1, REC 3.4 and CAM 2.4, and its arithmetic: `checks/check_crew.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| PPL-02 | What a page or a script can read of 100 people, before their first flight and after it | None of the nine tolerances, nor what has been filled up of a limit. The multiplier only after the first flight: 0 leaks | 1.3, 7.2 | Component test |
| PPL-03 | The seat in 5 flights of the supplied vehicle: a load that makes the person faint and lets them come round, a cabin that loses its air in space, a capsule that breaks up on the way down, parachutes that don't open, and one with no trouble | The seat ends in the first frame in which the person can't act, and never in the fifth. The next frame is the Console of that flight, with the line of 5.3, and holds no sound of the cabin. In the first flight the seat can be taken again in the frame in which they say "Bishop here." | 5.3 | Headless mission |
| PPL-04 | What is said in the same 5 flights, and in the second and the fourth again with the link cut | The lines of 5.4 that belong to each, with their speakers, and no others of that table: 0 differences. After "Bishop died." 60 s without a step or an event. "Good test." never | 5.4 | Headless mission |
| PPL-05 | What gives a death away: 20 pairs of flights with the same readings, in one of which the person has fainted and in the other has died | Up to the moment at which one of the four ways of 5.2 holds, captions, frames, the list, the steps of the clock and what a script can read are the same in both: 20 of 20 | 5.2 | Headless mission |
| PPL-06 | The panel after a death, for each row of the table of causes in 5.5, and once with Permanence on | The parts and words of 5.5 and no others, neither control with the focus, the clock held. After "Go back" the person is as at the gate, with the same tolerances. With Permanence no "Go back" | 5.5 | Headless mission |
| PPL-07 | The lists of names: every file, and every pair of a given and a family name in it against `never.toml` | 24 traditions with at least 40 and 40 names. The five rules on form and the three on real people hold: 0 names against them. Every name has its entry in Wikidata noted, and every file its entry in the manifest | 1.4 | Component test |
| PPL-08 | The generator, for 1,000 seeds, with 100 pilots and 40 controllers each, who join in three different orders of days | Each person is the same in all three. In any 24 pilots in a row 24 traditions. No family name twice among the first 200 people. No mark and no voice twice among those who are there, no call sign twice at all. Ages from 28 to 38 and from 28 to 45, each year within a fifth of its share | 1.3 to 1.6 | Component test |
| PPL-09 | Joining in a campaign that is played from the first day to the first crewed flight, twice, once without ever asking for pilots | CONTROL on the first day, the others on the days of the table in 1.2, each with one line of the Chronicle. "Ask for pilots" is there from the day on which the Study ended and not before. Without pilots nothing else is held up | 1.2 | Headless mission |
| PPL-10 | Twelve trainings: each kind for 1, 2 and 3 people, a second one while the first runs, one broken off, one with a hurt person | Days and hours of 2.2, the second begins when the first ends, nobody is qualified by the one that was broken off, the last is refused with its words. The ways out in the row are the same as in the player's own rehearsal | 2.2 | Component test |
| PPL-11 | What counts as the same: 10 changes of a capsule and 10 of a text, five of each kind in the table of 2.1 | The qualification still holds in the ten that change nothing, and a `change` of 5 days is asked for in the other ten: 20 of 20 | 2.1 | Component test |
| PPL-12 | A crewed start against each of the 6 reasons of 2.4, against each pair of them, and against a dose past the budget | Refused with the words of the first that holds, each no longer than 37 characters with any call sign. No override is offered. With the dose the start can be made, and the gate reads no go | 2.4, 3.2 | Headless mission |
| PPL-13 | The dose over 5 flights of one person: two short, one that reaches 600 mSv before its end, one planned past the budget and Committed, and one tried after that | The sum of the readings. One alert when 600 is reached. The flight goes on, and flying ends at the recovery with its line. In the fourth the limit is that of the plan. The fifth is refused | 3.1 to 3.3 | Component test |
| PPL-14 | Sixty years with 14 pilots and the 6 positions, without a flight | Nobody's flying ends before 60 or after it. Each has a post 30 days later by the list of 3.4. Everyone leaves at 67. No position is empty for a day. No figure of a job, a band or an Envelope differs from a run without people | 3.3 to 3.6 | Component test |
| PPL-15 | The page and the row in the list of a person with 6 flights, a training, an illness and a post | Every part of 1.7 with the values of its row, and each row of 1.8 with its words. None of the words of REC-14's first list, and no total over a group | 1.7, 1.8 | Component test |
| PPL-16 | Landings of each class of 5.7, and a dose that kills after 30 days | Severity, days and end of flying by the table. The late death changes the entry of its flight, has a line on its own day, and takes back no fact and no capstone | 5.6, 5.7 | Headless mission |
| PPL-17 | An Inquiry after a death, one after an injury of severity 5, and one after severity 2, each with every row of 5.9 | Grounded in the first two exactly where the table says, and nowhere in the third. The first can't be closed before day 56 or before its last inspection, the second not before its last inspection. The board's hours are taken from no other job | 5.8, 5.9 | Headless mission |
| PPL-18 | A crew in orbit whose block is grounded, once with an empty Watch Bill and once with one that has a `quiet` for every name | One alert with the words of 5.10. The clock stops at each gate in both. With nobody answering, the gates end as in the same flight without the Inquiry, and the crew comes home | 5.10 | Headless mission |
| PPL-19 | The way home from 200 moments of 10 crewed flights, against a search that tries every text at every second | The same text, and the start within one minute. Where one of the two finds none, so does the other: 200 of 200 | 4.3 | Component test |
| PPL-20 | The row for each case of 4.4 and each of 4.5, and the alert when it turns to "none" | The words, with the figures of the Margin Sheet. The alert comes once and stops the clock | 4.4, 4.5 | Component test |
| PPL-21 | 1,000 tries of the program, on its own authority, to start or go on with a crewed flight whose way home reads "none" | None goes | 4.1 | Component test |
| PPL-22 | The words: every text in the packs that is about a person, and what PPL-04, 06, 15 and 16 produced | None of the words in the left column of 5.1, and no total of people | 5.1 | Component test |
| PPL-23 | HOME: the loop of one crewed flight with the position held and without | The same lines at the same times. Three kinds of them (3.5) have another speaker, whose voice is the one that this person had in flight | 3.5 | Headless mission |
| PPL-24 | Each command of 7.2, once as it should be and once against each reason for refusing it, and each word of event 46 | The row, the event and the line of the Chronicle that belong to it. A refused one changes nothing | 7.2 | Component test |
| PPL-25 | The weekly campaign | A pilot is qualified for the hop on the day on which the crew capsule has flown empty. Every person's row, page and lines agree at the end. If somebody died, their line is there, and the campaign went on | 2.3, 5.6 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `seat/interfaces` | PPL-01 |
| `seat/person` | PPL-02 |
| `seat/game` | PPL-03, 04, 05, 06 |
| `release/crew` | PPL-07, 08, 10, 11, 13, 14, 15, 19, 21, 24 |
| `release/way-home` | PPL-20 |
| `release/campaign` | PPL-09, 12, 16, 17, 18, 22, 23 |
| `release/headless` | PPL-25 |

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

- **The Record** (agreed): type 46 in its 3.4, its 5.3, 5.7 and 10.7 as in 5.6 to 5.9 here. New: the field `aboard` in 1.3.
- **The simulation:** a word on two things. The limits for illness rest while a person is on the ground (1.1). And the days off after an injury (5.7), which CRW-M18 leaves to "a treatment requirement in skill, equipment and days off". Its PRE-M10 gets type 46 too.
- **Sites** (agreed): the training building with its simulator and its crew of 6, the board of 10, the ship's 15 knots and the longest wait for a splashdown. That the building stands when the first pilots join, without another decision of the player.
- **Procedures** (agreed): a name behind each position, call signs for life, HOME, the question into the silence, and the stop at each gate of a grounded crew. New: the reasons of 2.4 in the place of its two, and three triggers more for the question (5.4).
- **The Bench:** `crew` with the range 1 to 1 in release 1, if Puyang says no to figures (7.3).
- **The art, sound and interface direction** (agreed): the cut of 5.3, a voice for life, and the rule for outside a vehicle in its section 7. New: the coating of the capsule's window (7.3), and the words of 4.4 and 4.5 as the final ones of its section 5.
- **The campaign:** nothing new. Its 1.9 stands as it is (4.1).
- **The production plan:** `packs/base/names` as a path of `release/crew`, and `release/crew` before `release/way-home` as it is now.

## 7.7 Decided here, and easy to change

- Pilots join without a choice between candidates (1.2).
- Everyone aboard needs the whole qualification, not only the commander (2.4).
- A qualification never runs out by time (2.1).
- Flying ends at 60, work at 67 (3.3, 3.4).
- HOME has three lines (3.5).
- An injury of the class "serious" ends flying (5.7).
- The question comes after 5 s, three times, 10 s apart, and again each hour (5.4).
- A minute of silence on the loop, and none that the player has to sit through (5.4, 5.6).
- The names of astronauts who flew before 1975 aren't used as family names (1.4).
- Every number marked (F).

## 7.8 Open points

- **Figures in release 1** (7.3). Puyang.
- **How the moment of a death is told** goes past the letter of GDD 7.6 and 9.4 in three places: the cut to the Console (5.3), "died" instead of "lost" (5.1), and the list of what would have changed the outcome (5.6), which comes from the simulation. Puyang.
- **The days of training** are too short or too long only for a player who has to wait for them. To be looked at with the first eight people who play the whole era.
- **Whether three spreads are the right edge** for calling a death from a reading (5.2), when RECOVERY needs hours to get there.
- **Names in other scripts and other word orders,** when the game is translated.
- **The report date of the Apollo 204 board** (5.8) and the text of NASA-STD-3001 itself on what counts for the career dose (3.1), which we have read only in the agency's own summary.
