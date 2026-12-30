# 5. People and work

How many people the agency has, how the Sites share them, what work costs, and the first weeks of a campaign. Every figure is a first figure (F) unless it has a source. [check_agency.py](checks/check_agency.py) prints those that are worked out, and "our script" means that one here and in documents 6 to 9.

## 5.1 One number, and crews that share it

**The agency on Earth has one number of people.** It is on the Manifest, at the head: "254 people". It grows with Commitments that are kept and shrinks with those that are missed (document 6). Besides that only the Rule Pace can change it (9.1).

**Every Site has crews, and a crew has a share of that number.** The `people` of a crew in its Site's file is both the number of the first day and the weight of its share. With `P` people in the agency, `w` for the crew's own `people` and `W` for the sum over all crews that exist:

> people of a crew = `P × w / W`, hours of a crew in a day = `8 h × P × w / W`

Both are real numbers. Only what is shown is rounded.

| Crew | `people` | File |
|---|---|---|
| `stand` | 20 | `base.stand` (BEN 5.3) |
| `assembly`, `fitters` | 40 and 40 | `base.assembly-building` (BEN 5.3) |
| `designers` | 20 | the same: they do the Studies (7.1) |
| `builders` | 40 | the same: they found Sites and change them (8.1) |
| `pad` | 40 | `base.pad` (3.2) |
| **Together, on the first day at the standard pace** | **200** | |

So on the first day the pad has 40 people, as in document 3, and every table there and in BEN 5.7 holds as it stands.

- **When a Site is founded** its crew takes its share from everybody. With a second pad `W` goes from 200 to 240, and each crew has a sixth less than before. That is the price of a Site beyond its building: it is there every day.
- **When a Site is closed** its crews are gone from `W`, and the others get their share back.
- **The assembly building is always there** and can't be closed, because the designers and the builders sit in it. GDD 7.4 says that all labor is labor at a Site, and theirs is this one.
- **There is no lever to move people** from one crew to another. The player steers by which Sites are open, by what stands first in a line and by what they promise. GDD 7.9 names four ways to raise the flight rate, and a fifth would be a table to be kept balanced. Its evening of Era IV says "You move workforce time on the Manifest", and that is what moving an entry in its line does (1.11).
- **A crew without work waits.** Its hours are gone (GDD 7.4), and nobody else gets them. What waits is seen on the Manifest: a row with a gap.
- **Each pad, each stand and each bay is a Site of its own** with a crew of its own, and each crew works alone. Two pads have two crews, each with its share.
- **Off-world** the people of a Site are those who live there. They aren't part of `P` (9.3).

**Why one number and not one for each Site.** A promise is made by the agency, so the agency gets what it earns. With a number for each Site the player would have to say where new people go, after each promise and for each Site: a list to keep, and no decision in it that the building of a Site doesn't make better.

## 5.2 What work costs

Every kind of work is hours of one crew and a shortest time. It takes `max(shortest, hours ÷ hours of the crew in a day)`.

| Work | Crew | Hours come from | What in the thing drives them |
|---|---|---|---|
| Build a unit | `assembly` | BEN 1.9: `[work.build]` of its parts, and 0.8 of what is new in a new block | Its mass, its material, how many parts and sensors, how much is new |
| Fit or remove sensors, look at what came back, take apart, overhaul, refit | `fitters` | BEN 5.7, 10.3, 10.4 | The same |
| Fire on a stand | `stand` | BEN 5.7 | Sensors, starts, propellant |
| Fly | `pad` | 3.3 | Sensors, engines, full tanks. The largest part is the pad's own |
| A Study | `designers` | 7.2 | Nothing of the player's: each has its figure |
| Found a Site, or change one | `builders` | 8.3 | The values the player sets: thrust, mass, height, diameter of an antenna |
| Train somebody for a flight | `trainers` | 8.8 | How many days of training the flight asks for |
| An inquiry into a death | `board` | 8.8 | Nothing: it has one figure |

- **A later unit of a block costs the same as the second.** The first pays for drawings and tools (BEN 1.9), and that is the whole difference. A curve on top would make the tenth unit cheaper for a reason that nobody sees on the Bench, and the player's own work on the block already does it (GDD 7.9).
- **A tracking station, a ship and a radar work without jobs.** A pass costs nothing but the people who are there every day.
- **What the Bench shows** before a build and the panel before a start is worked out with today's hours of each crew.

## 5.3 When the number changes

The number changes when a Commitment is kept or missed and when Pace is changed, the shares when a crew comes or goes: a Site opens or closes, an inquiry begins or ends (8.8). Each is one moment, and counts for all crews at once.

- **A job that runs** keeps the part of it that is done. With `f` of it done, the rest takes `(1 − f)` of what the whole job would take by the new number, by the rule of 5.2. So the shortest time counts too: a job of 4 days at least that is half done takes 2 days at least from there.
- **All dates of the forecast** are worked out again at that moment (1.7), with the cause `crew` of 1.8. Its words are: "the agency has more people since {promise} was kept", "… fewer people since {promise} was missed", "{Site} is open and has people of its own", "{Site} is closed", "you changed the pace", "ten people sit on the board of inquiry", "the board of inquiry has finished".
- **The forecast itself never counts on a promise.** It is worked out with today's number, also for work behind a promise that will probably be kept. Otherwise the dates would lean on themselves.
- **It does count on Sites:** an entry that founds one changes the shares on the day on which it will be ready, and all dates behind that day know it. So a flight can be booked at a pad that isn't there yet (8.1).
- **What happens is the forecast** that was made after the last change, if nothing breaks and nobody waits (1.7). The one from before a promise was kept is no longer true, and says so by its cause.

## 5.4 Which work goes on side by side

- **A crew does one job at a time.** Jobs overlap only between crews.
- **A unit goes to the bay that is free first,** and to the one with the lower number if both are. It has to fit: a part goes only to a bay that is high and wide enough for it. If the player has named a bay, it waits for that one. If no bay that stands takes it, it waits for one that is being built (row 30, 8.10). If there is none of those either, it can't be ordered (BEN 7.7).
- **With two bays a vehicle is built in both.** Its parts are taken in the order of 1.9, each by the bay that is free first. With one bay nothing changes.
- **A flight names a pad, or "any pad".** With "any" each test takes the pad that bears it and on which it can stand ready first by the forecast, and the one with the lower number if two are equal. That is settled when its first job begins. Until then the test stands in the line of each pad that bears it, and each forecast settles it anew, so a pad that opens in between is used. Then it leaves the other lines, and the next test of its entry goes into them (1.4). So an entry with many tests (9.2) is spread over all pads, and several of its tests are got ready side by side.
- **Studies come one after another,** in the order in which they were booked. So do the works of the builders. The player can move both in their lines, as in 1.11, until they have begun.

## 5.5 What is given back

| What is struck | What it gives back |
|---|---|
| Anything that has not begun | Everything. It cost nothing |
| A `build` | Nothing. The unit is scrapped, and its hours are gone (1.11) |
| A Study | It stops at once, and nothing is lost. What was done stays, and it goes on from there when it is booked again |
| The founding of a Site, or a change to one | The same. The half-built pad stands there, with a line in the list of Sites: "Second pad, 38% built", and "Go on with it". Its kind, its place and its values stay as they are. With other values it is another Site, which begins at nothing |
| A flight that is getting ready | As in 1.11 |

A half-built engine is of a block that the player no longer wants, or they wouldn't have struck it. A pad stands where it stands, and a Study's papers lie in their drawer.

## 5.6 What the player sees

At the head of the Manifest, beside the era's question:

> 254 people. Kept 6 promises, missed 1. Room for 340.

"Room" is 6.4. One action opens the page of the agency, a table with a row for each crew:

| Crew | People | At work on | Until | Waits |
|---|---|---|---|---|
| Pad | 51 | Rocket 6 is set on the pad | 14 May | – |
| Assembly building | 51 | Second stage for Rocket 7 | 2 June | 3 units |
| Designers | 25 | Nothing | – | "2 Studies can begin" |

- **The table has no control but the names.** Each name leads to its row on the chart.
- **"Nothing" is told once and never pushed.** No alert, no color for a crew that waits. An agency may rest.
- **People, never "workforce units" or hours, in what the player reads.** Hours stand on the Bench and in bills, beside the days they make.

## 5.7 The first weeks

The path of CAM 2.5 for a player who takes every offer and publishes nothing, by the rules of documents 1 and 3 and of BEN 5.7 (our script). All times are UTC, as in the game (1.6). By the Sun at the Site it is 5 hours and 22 minutes earlier.

**The campaign begins on 1 January 1951 at 00:22 UTC** (F), with what BEN 5.9 lists. At the Site that is 19:00, and dark, as CAM 2.5 wants it.

| When (UTC) | What happens | From |
|---|---|---|
| 1 January, 00:22 | Firing 1, of the supplied engine number 7 | It stands ready |
| 3 January, 12:26 | The stand is free, and its crew gets number 7 ready again | 2.5 days behind a firing |
| 6 January, 02:50 | Firing 2, in which the player finds where the engine breaks | 2.6 days before one |
| 6 January, 02:54 | Rocket 1 is ordered. Its engine, number 8, is there. Building the rest takes 4,829 h, 15.1 days | 9,890 h less the engine's 5,061 |
| 10 January, 02:54 | The stand is repaired. The firing of each new engine is handed over, and the Manifest appears | 4 days: BEN 5.7 with `repair` |
| 13 January, 17:19 | The program fires number 8, without the player | 3.6 days before a firing, with `mount` |
| 19 January, 19:48 | It fires number 9 | 6.1 days from one to the next |
| 21 January, 05:05 | Rocket 1 is built and goes to the pad | |
| 25 January, 22:17 | The program fires number 10 | |
| 6 February, 20:12 | Rocket 1 stands ready, and the player starts it | 16.6 days before a flight |
| 6 February, 20:22 | It leaves, at 15:00 by the Sun | The count takes 10 minutes: 5 for the gyros, 3 for the oxygen, and the rest rounded up (1.7) |
| 6 February, 20:39 | It is down. Fact 5 of REC 10.4 opens the first Study, and the player begins it. Rocket 2 is ordered, and its flight is handed over | 17 minutes: up to the peak of 207 km in 4, down to 3 km in 6, and from there 6 at the main parachute's 8.3 m/s (BEN 7.8, our estimate) |
| 16 February, 20:22 | The pad is free | 10 days behind a flight |
| 21 February, 22:50 | Rocket 2 is built | |
| 26 February, 20:39 | The Study of separation and fairing has ended | 20 days, 7.2 |
| 10 March, 14:22 | Rocket 2 leaves without the player, at 09:00 by the Sun | |

- **The three lines** of the first Manifest (CAM 2.5) are the firing of each new engine, the building of Rocket 1 and its flight.
- **The first promise** that the Manifest offers on 10 January is "Two flights of the sounding rocket by 30 April 1951" (6.6). Whoever publishes it has 206 people from 10 March on. Whoever promises the first flight above 100 km as well has 20 more from 6 February on, and all that begins behind it takes a tenth less time.
- **The Study is ready at minute 60** of the player's time (CAM 2.5), because Run Ahead carries the 20 days.
- **The hours are those of the formulas** in BEN and are not rounded: 382.41 for `mount` of the sounding rocket, 34.55 for `load`.

## 5.8 For whoever builds it

**Where the numbers stand.** The crews are in the files of their Sites. For `designers` and `builders` that is `[crews]` of `base.assembly-building` (BEN 5.3), 20 and 40 people with 8 h each. Everything that belongs to the whole agency stands in `packs/base/campaign/workforce.toml`, schema `campaign-workforce/1`:

```toml
schema = "campaign-workforce/1"
id     = "base.workforce"

[pace]                              # 9.1
lean     = 0.9
standard = 1.0
generous = 2.5

[promise]                           # 6.3 and 6.4, in shares of the first day's number
never = 0.10
new   = 0.03
known = 0.01
floor = 0.70
room  = 0.10                        # for each fact

[study.separation]                  # and the others of 7.2
name     = "Separation and fairing"
opens    = ["base.separation", "base.fairing"]
asks     = ["burnout-measured"]
hours    = "3200 h"
shortest = "20 d"

[study.generators]
name     = "Radioisotope generators"
opens    = ["radioisotope-generator"]         # a technology in a family that is open already (BEN 7.1)
asks     = ["cell-measured", "study.power"]   # a fact of REC 10.4, or a Study that has ended
hours    = "100000 h"
shortest = "300 d"

[study.crew-cabin]
behind   = ["study.capsule"]        # without which its fact can't come. Only for the list: 7.3
```

The ids in `opens` are those of BEN 7.1. No other file says what a Study opens.

**What the World keeps:**

- The number of people `P`, a whole number, and the number of the first day, which is the sum over the crews that a new campaign has, times the pace.
- The Sites with their values, the sizes that each was last built with (8.1), and the minute in which each was opened (8.10).
- For each job that runs, the part that was done when `P` or `W` last changed, and that moment.
- For each Study and each Site work that was struck, how much of it is done.
- The Commitments (6.9).
- **What a promise's grade is read from** (6.2), because no rule may read the history (technical design 04, section 2). For each block, the Procedures that one of its tests has brought to its end, by the measure of 6.1. A copy stands there under the Procedure that it was made from (6.2). The days of the last 100 liftoffs. And for each number from 1 to 100, the shortest time in which so many flights left, in days, from the day of the first of them to that of the last, both counted. Every liftoff counts there, also that of a flight that was lost. A new liftoff changes these with the 99 before it. On the first day all of it is empty, because nobody wrote a Procedure for what the agency fired before the campaign (REC 6.7).

**Whole minutes.** The minutes that a job needs are a real number of 64 bits and are never rounded. So is the part that is done: minutes gone over minutes needed, added up from one change to the next. A job ends at the first whole minute at which less than a millionth of a minute is left. In a run without a change that is the needed time rounded up, as in document 1.

**The prepared state of the Handover** has 200 people and the crews of the first day (4.1). Commitments, Studies and founding aren't in it, so the designers and the builders have nothing to do there.
