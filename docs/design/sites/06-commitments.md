# 6. Commitments

What the player can promise, what it is worth, how it is judged, and why it never becomes a mission. The words of the Chronicle are REC 10.2's, the rules that bind a menu are CAM 1.7's, and what a Commitment is comes from GDD 7.4. In the game's texts it is a "promise", with "Commitment" as the word of the glossary.

## 6.1 What can be promised

A Commitment is one sentence with a date: "{goal} by {date}". The goal is one of five kinds, because the Record has to be able to say whether it was reached.

| Kind | The goal | Kept at the moment when |
|---|---|---|
| `first` | A fact of the Record that doesn't hold yet: one of the ten firsts below, or another that an entry's own plan would bring (6.6) | the fact becomes true (REC 10.3) |
| `test` | One test of a block with a Procedure and the values of its plan: "First hop 3 flies", "The large engine is fired for 60 s" | such a test counts, see below |
| `series` | `n` flights, 2 to 100, of one block, of one Procedure, of units that are named, or of any kind. "Six flights this year on two boosters" | the `n`-th counts |
| `work` | A unit, a Study or a Site is finished | the job ends |
| `reading` | A row of the Atlas known to within a width that the player sets, at most half of today's. "The air at 200 km to within 10%" | the band of the row is no wider (REC 9.2) |

**When a test counts.** It has to come to its end, and to be on record.

- **A firing** has one text. It counts when that run has the result 1 or 6 (REC 1.3), which is an end with an outcome on the way or without one, and the test is kept.
- **A flight** is one text after another, and the one that its entry names is only the count, which ends at the go. So a flight counts when all texts on its way through (PAC 11.2), up to the first that has no end, have the result 1 or 6, and the last of these is on record: the test is kept, or for a flight that goes on that part is taken in (REC 1.2). A text that new orders have replaced (result 9) is passed over, and the new one stands for it.
- **What follows from it.** A vehicle that shuts its engine down on the pad after the go counts for nothing, and so does one that gives up on the way. "First hop 3 flies" is kept when it is down, and not when it leaves. A satellite counts when its climb is taken in, and nobody waits for the end of orders that have none.

**Only what begins after the promise counts,** a test by the first gate that it passes, a job by its end. If a fact, or the reading that brings a row to its width, comes from a test that had begun before the promise, the promise is dropped, neither kept nor missed: "An echo from Venus: a flight brought it that had left before the promise." So nobody promises what they have seen already and not kept yet.

**The ten firsts** of Era I, by the facts of REC 10.4 and 10.5, and the words by which 6.6 finds them:

| Fact | As a goal | Found by |
|---|---|---|
| `above-100-km` | "A flight above 100 km" | 100 km, space |
| `second-stage` | "Two stages parted in flight" | stage, stages |
| `orbit` | "An orbit around the Earth" | orbit, satellite |
| `left-by-itself` | "A launch into orbit that needs nobody" | nobody, by itself |
| `back-from-orbit` | "A capsule back from orbit" | back, capsule |
| `passed`, for each world | "A probe past {world}" | the name of the world |
| `person-above-100-km` | "A person above 100 km and back" | person, pilot |
| `first-crewed-orbit` | "A person in orbit and back" | person or pilot, and orbit |
| `echo`, for each world | "An echo from {world}" | echo, radar |
| `long-shot` | "A probe on its way out of the Solar System" | Solar System, stars |

- **No list of them is ever shown** (CAM 1.2). How the player comes to one is in 6.6.
- **The other facts** are never found by writing, because their names would give them away. Nobody is told that a belt could be found before it is (CAM 2.4, rung 8).
- **Later eras add their own firsts** with their facts, and their own kinds, such as so many people at a place by a date (CAM 1.7).
- **Its own words.** The sentence is written by the menu, and the player can write another in its place, 80 characters at most: "A weather satellite before the first crew flies." The Chronicle and the Manifest show theirs. What is judged is always the goal, which stands under it in small type, and never the player's words.
- **The date** is the last day on which it can be kept, a day in UTC like all dates of the game (1.6): at least 30 days and at most 10 years after the day of the promise (F).
- **Three at a time** (F). Whoever has three open promises can make a fourth when one of them has ended.
- **The same goal can't be promised twice at once.** It is the same if all that its `goal` holds (6.9) is the same but the number and the width, whatever the date. So a probe past Venus and one past Mars are two goals. After one was missed it can be promised again.
- **One flight may keep several promises,** each with its own stake: the first flight, "above 100 km" and one of two. That is meant. Whoever stakes more on one flight takes one of three places for it, and loses as much if it fails.

## 6.2 How new it is

What a promise is worth hangs on what the agency has done by the day it is made, and on nothing else. GDD 7.4 leaves to this document how novelty or risk is measured, and this is the measure:

| Grade | When |
|---|---|
| **Never reached** | One of the ten firsts, for its fact doesn't hold |
| **New** | A `test` of a Procedure that no test of this block has brought to its end yet, in any version and with any values. "To its end" is measured as in 6.1. A `series` of more flights than have ever left in so many days. A `reading`. Any other fact |
| **Known** | Any other `test` or `series`. Every `work`, because it needs nothing but time |

- **"In so many days"** are those from the day of the promise to its last day, both counted. So many flights in the shortest time that the agency ever needed for them is what they are compared with (5.8). All flights that left count for it, of any block, also those that were lost.
- **The grade is fixed at the promise** and stands beside it. If the test is flown before its day in another way, it is still "New" for this promise.
- **It is read from the World,** which keeps for it what each block has done and how fast flights have followed each other (5.8), and never from the history, which no rule reads. Nor is it the word on the schedule (1.5). A line changed in the text takes away the certification (PAC 11.8), but it doesn't make an old thing new. A new block does, and it has to be built.
- **A copy counts as the Procedure it was made from.** The first change to a supplied text makes a copy with an id of its own (PAC 1.6). Without this rule each copy would make the same firing new once more.
- **No number of ours judges how hard something is.** Not the risk of a loss, and not the width of a band, because then the best promise would be the worst design. A thing never reached is a risk by itself: a new launcher is lost on its first flight in 45 cases of 100 (SIM 10).

## 6.3 What it is worth

| Grade | Share of the first day's number | At the standard pace |
|---|---|---|
| Never reached | 10% | 20 people |
| New | 3% | 6 people |
| Known | 1% | 2 people |

**Kept, so many people more. Missed, so many fewer.** It is one figure, and it stands in the panel before the player publishes: "Kept: 20 people more. Missed: 20 fewer."

**The sooner the date, the more it counts:**

| The date is | Counts |
|---|---|
| at most 365 days after the promise | in full |
| at most 730 days | half |
| later | a quarter |

So "An orbit by the end of 1956" is worth 20 people if it is said in 1956, 10 in 1955 and 5 in 1954. Whoever promises early takes a smaller stake for a longer wait. Whoever waits until the launcher stands on its pad takes the whole stake on one flight.

- **Rounded to whole people,** halves up, and never less than one.
- **At once.** On the day the promise is kept, the people are there, and all crews work faster from that minute (5.3).
- **Nothing for how early it came.** Kept is kept.

## 6.4 The floor and the room

- **The floor.** A missed promise never takes the agency under 70% of the first day's number: 140 people at the standard pace. There every job of 5.2 that isn't at its shortest time takes 1.43 times as long as on the first day, and nothing is closed or forbidden.
- **The way back.** From the floor three goals that were never reached bring back the people of the first day, or ten that are new. At the floor a missed promise costs nothing more, and that is meant: whoever is down there should try.
- **The room.** A kept promise never takes it over `first day × (1 + 0.1 × n)`, where `n` is the number of facts of REC 10.4 and 10.5 that hold, those for each world counted once. On the day the Manifest appears two facts hold, an engine has run and its failure is explained, and there is room for 240 people. When the program has fired the first engine it is 260, after the first flight 300. With the 19 facts that the reference agency has at the end of our script it is 580.
- **So easy promises end by themselves.** An agency that promises the same sounding flight again and again stands at 300 people until its Record holds something more. Our script keeps 200 such promises in a row for it.
- **The panel tells what really comes:** "Kept: 4 people more, and then there is no more room until the Record has something new." "Missed: 5 fewer, and then no fewer."
- **Who is over the room** stays there. The room only limits what a kept promise adds. Facts are never lost but by a rewind.

## 6.5 What comes of it

The same work, done by agencies that differ only in their promises (our script, standard pace):

| The agency | First orbit | Capstone | Long Shot ready | People at the end |
|---|---|---|---|---|
| keeps all | April 1956 | September 1960 | August 1961 | 474 |
| misses every fourth | July 1956 | August 1961 | October 1962 | 378 |
| misses every second | October 1956 | October 1963 | January 1966 | 186 |
| publishes nothing | July 1957 | October 1965 | November 1967 | 200 |
| misses all until 1960, then keeps all | January 1960 | March 1968 | July 1969 | 318 |
| misses all | January 1960 | October 1971 | October 1974 | 140 |

- **Nobody is lost.** The worst of them has its capstone eleven years after the first and still has the whole of Era II before it.
- **Whoever publishes nothing** can still send the Long Shot through the last good window, that of December 1969 (SIM `missions/escape-probe.md`, section 6), and has kept every person of the first day. That holds at the lean pace too (9.1).
- **Who keeps every second one** gets there two years before whoever says nothing, but ends with fewer people. In the script it is the late, dear ones that it misses, and it never promises them again. A player can.

## 6.6 The panel

"Make a promise" stands at the head of the Manifest, and in the panel of each entry, where the goal is filled in already.

| Row | What it holds |
|---|---|
| What | A field to write in, with the goals that fit |
| By | The date, by a control that moves in days, months and years. Under it the forecast: "By the plan as it stands: 26 April 1956", or "Not in the plan" |
| In your words | The sentence |
| What it is worth | "New. Kept: 6 people more. Missed: 6 fewer." |

**What the field offers:**

- **While it is empty:** the entries of the schedule, each as a `test` or a `work`, and every fact that the plan of one of them would bring. For one of the ten that is its goal, for another fact its words are "What {entry} is to show".
- **While the player writes:** entries, blocks, drafts of the Bench, Studies, Sites and rows of the Atlas by any letters of their names. A draft becomes a block when the promise is published (BEN 1.4). One of the ten firsts is offered only when a word is there in full that finds it (6.1), three at most. "orb" finds nothing of that kind. "orbit" finds "An orbit around the Earth" on the first day too, because then it is the player who has said it.
- **The words that find** stand beside the goals in the text files, so that each language has its own.

**What a plan would bring.** When an entry gets its plan, a predicted run of it is made on mean values (GDD 5.8). That run is judged by the rules of REC 10.4 as if it had been flown, and the facts that come out and don't hold yet are what the entry would bring. An entry without a predicted run would bring none, and nothing is worked out for the panel alone.

**None of this is in the World.** A predicted run comes from cores in the background, at a moment that no two computers share. So these facts stand beside the World like a drawn prediction, and only the panel and the suggestions read them. `commitment.publish` carries the fact itself, and the World doesn't ask where it came from.

**Publishing is a Commit** (GDD 7.4) with the two actions of IFC 5, the second of them "Publish". After it the promise can't be taken back, changed or moved. A rewind to a gate before it undoes it (GDD 5.9), like everything else.

**What the Manifest suggests.** Three at most, as single lines under the open promises, and only while fewer than three are open. Each comes from a date that sky or Record already holds (CAM 1.7, rule 2):

| Where the date comes from | The goal | Its date |
|---|---|---|
| A flight in the forecast that would bring one of the ten firsts | That `first` | Forecast and half the time until then on top, to the end of that month |
| A window of the sky that an entry waits for | That `test` | The last day of the window |
| Any other flight in the forecast | That `test` | As in the first row |
| A Site or a Study that is under way | That `work` | As in the first row |

- **In this order,** and in a row the one whose forecast is sooner. A suggestion that would lie less than 30 days ahead or more than 3 years isn't made.
- **The very first** comes with the first hand-over and is a modest one (CAM 1.7, rule 4): two flights of the vehicle whose first flight is booked then. Its date is worked out as in the first row, as if a second one had been ordered at that minute. In the weeks of 5.7 that is made on 10 January. The second rocket would be down on 5 March, half the time more ends on 1 April, and so it reads "Two flights of the sounding rocket by 30 April 1951". It stands alone. The others come when it has been published or put away, or its date is over.
- **A suggestion opens the panel** with everything filled in. It never publishes. "Not this one" takes it away for good.
- **The Manifest never suggests what the plan doesn't hold,** but for the second rocket of the very first one. It never says that a promise would be wise, and never counts how many were left.

## 6.7 Made, kept, missed

| Moment | What happens |
|---|---|
| Published | It stands in the World, at the head of the Manifest, "To do: …" with its date and the forecast beside it, and as a mark on the chart (2.2). The Chronicle has its line (REC 10.2, kind 15) |
| Its goal is reached before midnight behind its last day | It is kept, at the moment of 6.1. The people come, and the Chronicle has its line. The clock doesn't stop for it. A flight that was handed over and has brought it stops the clock at its end only if it was a first (2.6) |
| It is midnight behind its last day, and the goal isn't reached | It is missed. The same, with the other figure. What ends in that very minute is late |
| A test, or the part of a flight that the goal asks for, begins before that midnight and ends after it | It counts by the moment of its end. Late is late |
| A test, or the part of a flight that the goal asks for, has ended before that midnight and isn't on record yet | The promise waits until it is, by the player's choice at the result or by itself a minute after the end (REC 1.2), and for nothing else. Then it is kept or missed, as if that had been known at midnight |
| What the goal names changes | The goal keeps its own copy of block, Procedure, values and units, and a change to the entry doesn't touch it. A later version of the text counts, and so does a copy that was made from it (6.2). Other values don't. For a `test` any unit of the block counts, unless the player has switched on "This unit" in the panel |

- **One sentence says it** in the game, on the Manifest and in the corner where alerts stand, without being one: "Kept: An orbit by the end of 1956. 20 people more, 316 together." and "Missed: … 20 fewer, 276 together."
- **No sound of failure, no letter, no face.** A missed date is a line and a number.
- **The forecast warns before.** When the forecast passes the date, the line turns to "To do: … by 31 December 1956. By the plan as it stands: 12 February 1957." It never raises an alert.

## 6.8 Never a mission

What CAM 1.7 asks, and where it is kept:

| Rule of CAM 1.7 | Where |
|---|---|
| 1. The player can always write their own | 6.1: five kinds and their own words |
| 2. Suggested only where a date is there already | 6.6 |
| 3. Three at most, and none required | 6.6. Publishing nothing changes nothing (6.5) |
| 4. The first with the first hand-over, a modest one | 6.6 |
| 5. A Commit Gate never reads a Commitment | The program that judges a gate isn't given them. They are no input of a gate's question or of a certification. No text of a gate, a scrub or the loop may name one |
| 6. A capstone can be published like any other goal | It is one of the ten |

- **No list of what could be promised,** no score of how many were kept but the two counts of 5.6, and no reward but people.
- **An open promise stops nothing** and moves nothing in the line. The player who wants to keep it moves the line themselves.

## 6.9 For whoever builds it

**A Commitment** in the World:

| Field | What it is |
|---|---|
| `id` | A running number, never used again |
| `goal` | The kind, and what it names, as a copy: a fact with its world. A block, a Procedure, the values of its plan and, with "This unit", a unit. A number `n` with block, Procedure or units. For a work its unit, its Study or its Site, and not its entry, because "Go on with it" books a new one (5.5). A row of the Atlas with a width |
| `words` | The player's sentence, empty if the menu's stands |
| `made`, `last` | The minute of the promise, and midnight behind its last day |
| `grade`, `worth` | 6.2, and the people of 6.3 after date and rounding |
| `state`, `when` | open, kept, missed or dropped, and the minute |
| `count` | For a `series`: how many have counted |

**One command:** `commitment.publish` with goal, words and date. If the goal names a draft of the Bench, the command carries the whole block (BEN 1.4). If it is a fact, it carries that and not the entry whose plan would bring it (6.6). It is refused with a reason if three are open, if the date is out of its limits, if the goal is reached already, or if the same goal is open already (6.1). "Not this one" is no command of the World but stands beside it, like a draft.

**In what order things happen** in one minute:

1. A test ends and is kept or taken in, and jobs end.
2. Facts are set (REC 10.3).
3. Promises are missed, the older first, whose `last` is this minute or earlier, whose goal wasn't reached in time, and for which no test or part of a flight that ended before `last` still waits to go on record.
4. The others are judged, and those whose goal was reached in time are kept, the older first, with the room by the new facts.
5. The number of people changes once for each, and at the end jobs and forecast are worked out again.

**In time** is what a test, a part of a flight or a job has reached that ended before `last`, also if it goes on record only after it. **Which tests a promise waits for:** a `test` and a `series` for those that the goal names, and a `first` and a `reading` for any, because nobody knows what a test has shown until it is on record. If its result then doesn't count, step 3 of that same minute ends the promise.
