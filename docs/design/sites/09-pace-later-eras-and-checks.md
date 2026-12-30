# 9. Pace, later eras, checks and open points

How the Rule Pace works, what has to stay possible after Era I, how people off the Earth count, and for the second half of this document its checks, asks and open points.

## 9.1 Pace

Pace is a Rule, chosen when a campaign starts (GDD 8.1). It has three settings, and each is one number: how many people the agency has on the first day.

| Setting | Of the standard | People on the first day | Least | A promise never reached, new, known |
|---|---|---|---|---|
| Lean | 0.9 | 180 | 126 | 18, 5, 2 |
| **Standard** | 1 | 200 | 140 | 20, 6, 2 |
| Generous | 2.5 | 500 | 350 | 50, 15, 5 |

- **Everything else follows from that number:** the floor, the room and what a promise is worth are shares of it (6.3, 6.4). Costs, shortest times, windows, weather, bands and the facts that a Study asks for don't move (CAM 1.6).
- **Hours at the desk don't change.** At a lean pace the clock jumps farther between two things that the player does.
- **What the player reads** beside the setting: "Lean. 180 people on the first day. Work takes about a ninth longer." and "Generous. 500 people. Most work takes half the time or less."
- **Changed during a campaign,** the number of people is multiplied by the new setting over the old, at that minute, and rounded, halves up: 274 at the standard pace become 247 at the lean one. The first day's number becomes that of the new setting, and floor, room and the worth of promises still open are worked out anew from 6.3 and 6.4 with the date on which they were made. Jobs that run keep the part that is done (5.3). The Chronicle notes it (GDD 8.1).

**What CAM 1.6 asks of each,** and what our script finds. It plays the ladder of CAM 2.4 for agencies of different fortune:

| Setting | The agency | First orbit | Capstone | Long Shot ready | People at the end |
|---|---|---|---|---|---|
| Generous | keeps all | April 1954 | April 1957 | September 1957 | 1,185 |
| Generous | is new to this: half more work, misses every fourth | August 1954 | July 1957 | December 1957 | 1,055 |
| Generous | publishes nothing | August 1954 | May 1958 | April 1959 | 500 |
| Standard | keeps all | April 1956 | September 1960 | August 1961 | 474 |
| Lean | keeps all | October 1956 | September 1961 | September 1962 | 427 |
| Lean | misses every fourth | October 1956 | October 1962 | January 1964 | 341 |
| Lean | publishes nothing | April 1958 | May 1967 | September 1969 | 180 |

- **Generous:** a careful player who is new to this has the capstone in July 1957, before the window of December 1957, as CAM 1.6 wants. That is why the number is so high. The shortest times hold most of what 500 people do, so twice the people aren't twice as fast.
- **Lean:** the capstone comes before the good windows of 1964 to 1969 close, and the Long Shot is ready for the last of them, that of December 1969. That holds also for whoever publishes nothing, because CAM 1.7 wants that nobody has to. So the setting can't be much leaner than this: with 170 people that agency would come ten months too late.
- **Who misses nearly every promise** comes too late for those windows at any pace but the generous one, and sends the Long Shot from 1976 on, when the next good ones open (SIM `missions/escape-probe.md`, section 6).

## 9.2 What must stay possible later

Eras II to V aren't designed here. These are the things that the data and the rules of documents 1 to 8 must not stand in the way of. Every figure on this page is a first guess.

| Later | What it needs | How it is there from the start |
|---|---|---|
| **Fifty flights for one decision** (GDD 6.4) | One hand-over, no more acts, and alerts only when something is wrong | An entry holds `times` or "each new unit" and a `gap` (1.2). Several of its tests can be got ready and be under way at once (1.4), on any pad (5.4). A delegated flight stops nothing (2.6). What isn't there yet is the control for `times`, and it comes with release 1 |
| **Templates and bulk orders** | An entry with everything filled in, and forty engines in one order | "Another" is a template for one. A `build` may have `times` too. Then its line says "12 of 40 built" |
| **Four hundred entries on one chart** | Rows that fold | One row for each Site and not for each entry (2.2), and "4 flights" where names would overlap |
| **A promise about the rate** | "One flight a week for a year" | It is a `series` (6.1). Its bound of 100 rises with the era, and with it what the World keeps of the last liftoffs (5.8) |
| **The pad flow as a Procedure** (GDD 7.9) | Steps that the player moves side by side, rehearses and certifies | The jobs of 3.2 have names, hours, a crew and an `after`. The text of Era III orders those same jobs, and today's order is its first version. The evening of GDD 6.4 finds two days in it |
| **Boosters that come back** | Inspection, teardown and refit as the narrow place | They are jobs of the fitters already (3.5, BEN 10) |
| **A second launch site** (Era III) | Two sets of pads and one agency | A Site belongs to a launch site, and the people are one number for all (5.1) |
| **A Site in orbit:** station, depot, shipyard (Eras II to IV) | A place without a latitude, with stores that run out and routes that fill them | `[position]` may name a vehicle in place of a body. Stores have an amount and a time to fill (3.2). A route is an entry with a `gap` (1.10) |
| **A ship that is assembled** | One entry whose units come from many flights | A flight waits for its units, whatever makes them (1.2) |
| **Windows of other worlds** | One chance in 26 months, and what to do when it is missed | `from`, `until`, and rule 4 of 1.10, which holds an entry as soon as it can't be in time |
| **A starship that carries a Site** (GDD 6.6) | Crews, stores and jobs aboard, half a light-day from anybody | The same as a Site in orbit. Its people are its own workforce (9.3) |
| **Four deliveries that count** (REC 10.6) | Next to each route: whether the player touched one of its flights | The test's row in the Record has it (REC 1.3, `by`). The Manifest shows what the ledger of REC 10.6 says for each station or colony, both ways, in the entry of that place |
| **Standing orders of a shift** in a station or a colony (PAC) | Work that nobody books | Like the jobs of every day in 9.3: inside the hours of the crew and never an entry |

- **People at home** may be some thousand in Era IV. The room of 6.4 grows with the facts of each era by the same rule, and nothing else has to change.
- **Nothing here may turn into a list to be kept.** If a later era needs the player to look at each flight, its design is wrong and not the player.

## 9.3 People who live off the Earth

- **The workforce of a Site off the Earth is the people who live there** (GDD 7.10). They aren't part of the agency's number, and no promise adds to them. Its crews share them by the rule of 5.1, with `P` the headcount and 8 hours a day for each (F).
- **They come by transport and are bounded by life support.** So a colony's own bill is people, days and stores, and the Earth's workforce pays only for what it sends.
- **Founding a colony** takes 12 people (F), one of them a named person (REC 10.6, CAM 1.4). That is the smallest number with two for each of the jobs that somebody has to do every day, one awake and one asleep: power, air and water, food, health, repair, command. It is also the number in CAM 1.7's example, "Twelve people on Mars".
- **Reserves,** which REC 10.6 leaves to us: a station 30 days, a colony 90 (F). A reserve is what those who live there today use in so many days. A ship reaches a station within weeks, and a colony has to mend what broke by itself.
- **What is life-critical:** air, water and food, and what takes carbon dioxide out of the air if the loop doesn't do it. For a station also the propellant that holds its orbit until its reserve ends.
- **A colony that is built right asks for nothing** (GDD 7.10). Its jobs of every day are inside the 8 hours and never on the Manifest. Only founding, expanding and repairing are entries.

## 9.4 For whoever builds it

| Package | What it needs of documents 5 to 9 |
|---|---|
| `orbit/interfaces` | What the World keeps (5.8, 6.9, 7.4, 8.10), the commands, and the schema `campaign-workforce/1`. All of it for release 1, so that nothing is frozen twice |
| `orbit/workforce` | 5.1 to 5.6 without the panels, Pace (9.1), the first Study, the promises of the kinds `first`, `test`, `series` and `work`, what a grade is read from (5.8), the suggestions, the floor and the room. All ten firsts are judged here, because a fact is a fact whoever brings it, and REC-45 has them there already. No founding |
| `orbit/earth` | Land and sea, and the program that makes a launch site's second file (8.9) |
| `orbit/first-hours` | 5.7 in the player's hands, and the panels of 5.6, 6.6 and 7.3 as far as these hours need them |
| `release/agency` | The rest of documents 6 and 7: `reading`, the facts that aren't among the ten firsts, all Studies |
| `release/founding` | Document 8 but for 8.9: founding, changing and closing, stores, "any pad" with several tests of one entry at once (1.4, 5.4), stations, ships and antennas, the calendar |
| `release/manifest` | The words and panels of 5.6, 6.6, 7.3 and 8.1 on the Manifest of release 1, with the row of the promises on the chart |
| `release/sites` | The files of 8.9 for three launch sites |
| `release/campaign` | What can only be tried on a whole campaign: SIT-19 and SIT-20 |

**Commands,** beside those of 4.2, each refused with a reason:

| Command | Holds |
|---|---|
| `commitment.publish` | Goal, words, date (6.9). For a draft of the Bench the whole block |
| `BookEntry` of kind `study` | The Study. "Begin" and "Go on with it" are the same: what is done of it counts |
| `BookEntry` of kind `site` | Found, change or open again, with the pattern, its values, its place and its name. Or "Go on with it", with the half-built Site and nothing else (5.5) |
| `CloseSite` | The Site (8.1) |
| `PlaceShip` | The ship, and the point at sea at which it is to be, with a time |
| `SetRule` | Pace (GDD 8.1) |

**The rules as a program.** [checks/check_agency.py](checks/check_agency.py) has the rules of people, promises, Studies and Sites in the class `Play`, about 60 lines. It plays days, not minutes, and lumps the jobs of a test. For the first weeks (5.7) it uses the class `Agency` of `check_schedule.py`, which plays minutes. It also reads documents 5 to 9 and fails if one of the figures that it prints for them stands there otherwise.

**Worked out by hand,** for a test that runs nothing of ours. An agency at the standard pace with the crews of 5.1:

| | What happens | What comes of it |
|---|---|---|
| 1 | A second pad opens | 240 shares. Each pad 33.3 people, `designers` 16.7. `mount` of 2,400 h takes 9.0 days in place of 7.5 |
| 2 | `mount` of 2,400 h began at day 0, 00:00. On day 3, 00:00, the first flight above 100 km keeps its promise: 200 people become 220 | 0.4 is done. The rest takes 1,440 h ÷ 352 h = 4.0909 days. It ends on day 7, 02:11 |
| 3 | A goal never reached is missed at 200, then two more | 180, 160, 140. A fourth: 140 |
| 4 | Two facts hold. Four `new` promises are kept one after another | 206, 212, 218, 224. The room is 240 |
| 5 | Two facts hold, 236 people. A `new` promise is kept | 240, not 242 |
| 6 | A goal never reached, published for a day 400 days ahead, at 200 people | Worth 10. A `known` one so far ahead: 1 |
| 7 | The Study of reaction control on the first day | 187.5 days. With 220 people from the first day on: 170.5 |
| 8 | A pad for 45 t, then changed to carry 56 t | 128,600 h, 401.9 days. The change would be 880 h by the formula, so it is 10,000 h. The new pad's crew counts by then, the builders are 33.3 people, and that is 37.5 days. It takes 90, because no change takes less |
| 9 | 145 people, five facts. In the same minute one goal never reached is missed and another is kept | The missed one first: 140. Then 160 |
| 10 | 274 people at the standard pace, and the player sets it to lean | 246.6, so 247. A `new` promise that is open is worth 5 from then on, in place of 6 |

## 9.5 Checks

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| SIT-14 | The rules and numbers of documents 5 to 9: `checks/check_agency.py` | It ends with 0. That includes that every row and figure which it prints for these documents stands in them | The script | Design script |
| SIT-15 | The first weeks: the campaign's own start, with the acts of 5.7 by command, all days inside, and each test ending as its plan says | Each job of 5.7 ends within 10 minutes of its time, because the script has the hours of the engine's jobs and of building rounded to whole ones, and half an hour of the stand's crew is 5 minutes. Each liftoff is at a full hour by the Sun, at most one beside that of 5.7. On 10 January one promise is suggested, that of 6.6 with its date. Published and kept, there are 206 people from the end of the second flight on | 5.7, 6.6 | Component test |
| SIT-16 | People and crews: rows 1, 2, 7 and 10 of 9.4, then 200 agencies drawn by seed with 1 to 14 Sites and 126 to 1,200 people, while the test changes the number of people and the list of Sites one to five times under running jobs | The four rows as they stand. The people of all crews add up to the agency's to 1 part in 10⁹. Each job ends in the minute that 5.8 gives when its parts are added up in whole fractions: 0 others. The forecast made after the last change is what happens: 0 differences | 9.4, 5.1, 5.3, 5.8 | Component test |
| SIT-17 | Promises judged: `test`, `series`, `work` and each of the ten firsts, whose facts the test sets by hand, each with its goal reached a day early, in the last minute, in the minute of midnight and never. With its unit lost, with other values, with a copy of its text, with a flight that shuts its engine down on the pad after the go, with a test that ended before midnight and isn't on record yet, once with a result that counts and once with one that doesn't, and with a flight that was under way when it was made. Then the grade of 200 promises drawn by seed, after 150 flights of which some were lost. Rows 3 to 6 and 9 of 9.4 | State, moment, grade and number of people as in 6.1 to 6.3, 6.7 and 6.9, the grade of a `series` worked out by the test from all 150 flights: 0 differences | 6.1 to 6.3, 6.7, 6.9, 9.4 | Component test |
| SIT-18 | Floor and room: at each pace 300 agencies drawn by seed, each with 200 promises of all grades and dates, kept and missed, while 0 to 19 facts come true | Never under the floor. No promise that is kept lifts an agency over its room. After 20 missed in a row three goals never reached that are kept, each published for a day within the year, bring back at least the people of the first day | 6.4 | Component test |
| SIT-19 | What the Manifest gives away: the reference campaign stopped at 30 moments, each time when the predicted runs of all entries are there. Then the panel of a promise empty, then with each letter, each pair of letters and each word of the ten goals written in it, the suggestions, and the list of Studies | The ten firsts: 0 are offered that don't hold, but those that an entry's plan would bring and those whose own word of 6.1 is written in full. Of the other facts 0 names. The list of Studies is that of 7.3. Three suggestions at most, none without a date in the sky or in the forecast but the very first | CAM 1.2, 1.3, 1.7, 6.6, 7.3 | Headless mission |
| SIT-20 | A promise and a gate: ten flights of the reference campaign, each with no promise, with one that it would keep, and with one that it would miss and whose last day comes after it, so that the number of people is the same until then | The same questions, answers, certification and run: 0 differences. The words of no gate, no scrub and no first page of a loss hold a promise | CAM 1.7, rule 5 | Headless mission |
| SIT-21 | Studies: each of the nine in a World where it lacks nothing and in one where it lacks one thing, and the five of the second table of 7.3 where they lack two. The list on the first day. Then each begun, struck half way, gone on with, and ended, with another behind it | A line with "Begin", a line without a control, no line. Four lines on the first day. It ends when its hours are done, and none are lost: 0 differences. What it opens is open in that minute and not before, and Run Ahead stops | 7.2 to 7.4 | Component test |
| SIT-22 | Sites: each kind of 8.3 founded with its least, its starting and its greatest values, then with a size grown by a quarter, by a quarter once more, and by more, with what is fitted changed, closed and opened again. One struck half way and gone on with, and one struck and begun with other values. Row 8 of 9.4 | Hours and least days by the formulas of 8.3 to 0.1%, and for a change by 8.1. The second quarter on top of the first counts as more, and what is fitted is never paid for twice. A value that would get worse is refused. Its crew counts from the minute it opens until the minute it is closed. What was done counts only for the same values. Each entry that named a closed Site is held with row 31: 0 differences | 8.1, 8.3, 5.5, 9.4 | Component test |
| SIT-23 | The calendar, from the output of `check_agency.py --table`. It has the two orders of work with the hours of each job, as they are and with half more work. And for each row of 6.5 and 9.1 its pace, its order of work, which job's end keeps a promise and which misses one, and the day of each rung. The core plays the twelve rows by its own rules | Each rung on the day that this output has for it, within 1 day: the core plays whole minutes and the script none, and the longest chain has under a thousand jobs. In the first row, first orbit, first return and capstone lie in the years of CAM 1.6 | That output, CAM 1.6 | Component test |
| SIT-24 | The file of each launch site: the made file worked out anew from the Earth as it ships. Then 100 areas drawn by seed for stages and 100 for capsules | The made file is the shipped one: 0 differences. At Cape Canaveral the open directions begin within 8 degrees of 37 and end within 8 degrees of 114. Whether an area is sea is what its 1,000 points of 8.9 say, each looked up in the map by itself: 0 others. Each position within 0.01 degree of CAM's, each temperature within 0.5 K of its source | The range's own directions (8.9), CAM 2.7 | Component test |
| SIT-25 | Fifty flights for one decision: one delegated entry for "any pad" with 50 tests of `base.first-hop` and a `gap` of 7 days, each flight taken as 20 days long, all units built. 400 people, three pads, all days inside. There a flight takes 12.55 days until it is ready, so two are got ready at once | One hand-over and 0 other acts. Each liftoff is 7 days after the one before: 0 others. The clock stops 0 times, and the forecast is what happens. A forecast of 400 entries stops at most 20 times for each test in it (F), where a stop is a moment at which it looks who can go on | 9.2, 5.4, GDD 6.4 | Component test |
| SIT-26 | Promises of release 1: a `reading` and three facts that aren't among the ten, each kept, missed and dropped. A satellite whose orders have no end. Three promises on one flight. "A probe past Mars" while "A probe past Venus" is open | As in SIT-17. The satellite counts when its climb is taken in. The flight keeps all three. Both probes can be promised | 6.1, 6.7 | Component test |

**Who has to make them pass** is for the plan (`docs/production/packages.toml`):

| Package | Checks |
|---|---|
| `orbit/interfaces` | SIT-14 |
| `orbit/workforce` | SIT-16, 17, 18 |
| `orbit/first-hours` | SIT-15 |
| `release/agency` | SIT-21, 26 |
| `release/founding` | SIT-22, 23, 25 |
| `release/sites` | SIT-24 |
| `release/campaign` | SIT-19, 20 |

IFC-26 checks the two dates of the big antenna and the probe on one row. REC-45 checks the facts.

## 9.6 Decided here, and easy to change

- One number of people, shared by weight, and no lever to move them (5.1).
- No learning curve beyond the first unit of a block (5.2).
- Kept and missed count the same (6.3). The floor of 70%, and the room of a tenth for each fact (6.4).
- Three open promises, 30 days to 10 years ahead, and none can be taken back (6.1, 6.6).
- Whatever a promise names, only what begins after it counts (6.1).
- All Studies by one crew, one at a time (7.1). Which Studies the list shows (7.3).
- Everything can be founded from the first day (8.1), one work at a time.
- Three paces and their numbers (9.1).
- 12 people to found a colony, 30 and 90 days of reserve (9.3).
- Every figure of 7.2 and 8.3, as long as the calendar comes out.

## 9.7 The six decision tests (GDD 2.6)

| Question | People and crews | Commitments | Studies and Sites |
|---|---|---|---|
| 1. Which noun? | Site | Record: it is judged by what the Record holds | Site, and Articles that a Study opens |
| 2. Prediction, Commit, finding out, hand-over | They give the prediction its dates | The goal is a prediction, publishing is a Commit, the day finds out | The hours are predicted, "Begin" is a Commit |
| 3. Which place? | The Manifest | The Manifest | The Manifest |
| 4. Headless, and against what? | Yes. Against real pads (8.3) and the calendar of the first space age | Yes. No outside figure: it is a rule of the game | Yes. Sites against real ones where we found them (8.3). For Studies there is none, and we say so (7.2) |
| 5. Help: work or outcome? | Not Help. Pace is a Rule (GDD 8.1) | Not Help | Not Help |
| 6. Feel-review time | None | One moment: "Kept" for the first time, with the people that come | None |

## 9.8 What this half needs from others

**The campaign**

- **CAM 1.3, the list of Studies:** eight of the nine ask for a single fact, so the rule "lack exactly one fact" shows nearly all of them on the first day. 7.3 counts a Study as a fact where nobody gets the fact without it. If that is right, one sentence in CAM 1.3 should say so.
- **CAM 2.7, two rows of its table:** the assembly building also grows by a training building, from rung 10 on (8.8). And the ship grows by a second ship and not by a search range (8.7).
- **CAM 2.7, "what the Record holds":** no Site of Era I asks for a fact here. Hours alone hold them back (8.1).

**Articles and the Bench**

- **`designers` and `builders`** in `[crews]` of the assembly building (BEN 5.3), 20 and 40 people with 8 h (5.1), and its height and diameter, 20 m and 2.5 m.
- **The evening on which the campaign opens** (BEN 5.9) is that of 31 December by the Sun at the Site. In UTC, which the game shows, it is 1 January 1951 already (5.7).
- **The room of two bays** in what the Bench predicts for a vehicle: its parts are built side by side (5.4).
- **A place for the line of an entry** on the Bench until the Manifest appears (1.1): under the design of its engine or vehicle, with its name, its line and its controls.

**Technical design**

- **The schemas** `campaign-workforce/1` (5.8), `launch-site/1` (8.9) and `campaign-founding/1` (8.10), and that `people` in a Site file is a share (5.1).
- **What a grade is read from** (5.8), in the list of what the World holds of the Record (document 04, section 2).
- **Several tests of one entry that are got ready at once** (1.4), in document 02.
- **`[position]` of a Site** that names a vehicle in place of a body, from Era II on (9.2).

**The Record**

- **The kind `reading`** of a promise asks a row of the Atlas for the width of its band (6.1). REC 9.2 has the rows.
- **A fourth form of kind 15** in REC 10.2 for a promise that is dropped (6.1): "Dropped: {its own words}. {Name} had left before it was made."
- **The evening of 1 January 1951** in REC 1 is that of 31 December at the Site, as above.
- **REC 12's question** when a Commitment is made, kept and missed is answered in 6.7, and the reserves in 9.3.

**Teaching**

- **The first minute of a campaign** is 1 January 1951, 00:22 UTC (5.7), when it is dark at the Site. The example in TCH 3 has 21:00, when the Sun is up there.

**The simulation**

- **Land and sea** by 8.9: the class of the tile, and on a coast the height grid. SIM 09 has one class for each degree, which is too coarse for a coast by itself.

**The interface direction** has the mark of a promise (IFC 4.4), and 2.2 gives it a row. The part "Studies" of the Manifest is in 2.1.

**The crew** (the document is being written at the same time) has the training building, the trainers, the board and the ships as agreed (8.7, 8.8).

## 9.9 Open points

- **Whether a promise feels like a promise** when the panel shows what it is worth. If players read only the number, the number goes under a fold.
- **Whether 1953 to 1955 are too quiet.** Three and a half years lie between the first guided flight of the reference agency and its first orbit, and for most of them it builds. Run Ahead carries them in a minute, but a player may miss a reason to fly. More sounding flights are open to them, and `reading` promises pay for these.
- **Whether three grades are enough** when the second hundred of flights comes.
- **The prices of 8.3 beside one another.** Only the pads and the antenna have an outside figure.
- **What a landing pad for boosters and a shipyard cost,** with their eras.
