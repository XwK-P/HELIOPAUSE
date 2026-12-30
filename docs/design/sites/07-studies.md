# 7. Studies

How long each Study takes, who does it, and how the Manifest offers one. What a Study opens, what it asks for and the problem it answers are CAM 1.3 and 2.3. The facts it asks for are in REC 10.4.

## 7.1 Who does them

**The designers do all Studies.** They are a crew of the assembly building (5.1), where the drawings are. GDD 14.4 asks which Site does a Study, and this is the answer. A Study that needed the stand or the pad would have to stand in a line with firings, and the player would wait for paper behind a fire.

- **One at a time,** in the order in which they were booked (5.4).
- **The hours are the agency's own** and hang on nothing that the player built.
- **The designers don't work on blocks.** What a new block costs in drawings is in its first unit (BEN 1.9).

## 7.2 What each takes

| Study | Hours | At least | With the 20 designers of the first day | The reference agency (8.5) |
|---|---|---|---|---|
| Separation and fairing | 3,200 | 20 days | 20 days | February to March 1951 |
| Reaction control | 30,000 | 90 days | 188 days | December 1951 to May 1952 |
| Communications | 30,000 | 90 days | 188 days | October 1952 to March 1953 |
| Solid motor | 30,000 | 90 days | 188 days | – |
| Capsule and heat shield | 80,000 | 270 days | 500 days | March 1953 to May 1954 |
| Probe bus | 24,000 | 90 days | 150 days | April to October 1956 |
| Power | 24,000 | 90 days | 150 days | October 1956 to March 1957 |
| Crew cabin | 40,000 | 180 days | 250 days | September 1958 to June 1959 |
| Radioisotope generators | 100,000 | 300 days | 625 days | June 1959 to December 1960 |

- **The first is short on purpose.** CAM 2.5 wants it ready at the end of the player's first hour, and TCH 7.3 "days later" in the campaign.
- **The others are chosen so that the calendar of CAM 1.6 comes out** (8.5). No outside figure says what a Study of this kind costs, because no real one was cut out so.
- **The generators are the longest,** because their fact comes late and the Long Shot waits for nothing else then.

## 7.3 How the Manifest offers one

Two lists of lines in the part "Studies" of the Manifest (2.1), and nothing else (CAM 1.3):

- **Those that can begin:** "Reaction control. Opened by Rocket 5, which turned over in the coast. 188 days." with the control "Begin".
- **Those that lack one fact:** "Crew cabin. It needs a capsule that came back from orbit." without a control.

**What stands there:** the name of the Study, the test that showed the fact (REC 10.4) or the fact that is missing, in the words of this table, and the days by today's number of designers. A Study behind another says from when: "188 days, from 3 March on".

| Fact that is missing | Words |
|---|---|
| `burnout-measured` | "a flight whose speed was read when its engine stopped" |
| `turned-without-air` | "a trace of a vehicle turning where fins no longer hold it" |
| `signal-ended` | "a flight that was still flying when its signal ended" |
| `second-stage` | "a flight with a second stage" |
| `battery-empty` | "something that worked above the air until its battery was empty" |
| `orbit` | "an orbit" |
| `entry-traced` | "a payload followed on its way down" |
| `back-from-orbit` | "a capsule that came back from orbit" |
| `cell-measured` | "a solar array read in sunlight above the air" |

**What counts as lacking one fact.** CAM 1.3 wants a short list that never shows a tree. But eight of the nine Studies ask for a single fact, so on the first day all eight would stand there, down to "a capsule that came back from orbit". So for the list, and only for the list, a Study counts as a fact where nobody can get the fact without it:

| Study | Can't get its fact without |
|---|---|
| Solid motor, power, probe bus | The Study of separation: nothing parts, and nothing reaches an orbit |
| Crew cabin | The Study of the capsule |
| Generators | The Study of power, which it asks for anyway |

This counts only while the fact itself is missing.

- **On the first day** four lines stand there: separation, reaction control, communications and the capsule. There are never more than six.
- **A Study that lacks two or more isn't mentioned,** also not as a number.
- **To begin a Study** needs only what CAM 2.3 asks for.
- **Lines that lack a fact come after those that can begin,** both in the order of 7.2.

## 7.4 Begin, wait, end

- **"Begin" is a Commit** with two actions, as TCH 7.4 has it (`study-started`). Its panel says what the Study opens, its days and its last day, and what waits behind it.
- **If the designers are busy** it is booked behind, and the list has it as "Next".
- **Struck,** it stops at once and keeps what is done (5.5). "Go on with it" books it again.
- **At its end** its family or technology is open on the Bench from that minute. That is a stop of the clock, `job_done`, and a line of the Chronicle (REC 10.2). It stops Run Ahead also if something else was booked behind it, because a Study that ends unseen would be a gift nobody unwraps, unless the player has made this stop quiet (PAC 12.7).
- **What is open stays open.** A rewind to a time before the end takes it back like everything else.

**For whoever builds it.** A Study is an entry of the schedule of kind `study`, place `designers`, with the states of a `build` (1.4): `waiting`, `under way`, `ended`, `struck`. The fields are those of 1.2 without units, plan and gate. The table `[study.*]` of `packs/base/campaign/workforce.toml` (5.8) holds for each its name, what it opens, what it asks for, hours and shortest time, and `behind` for the list. It opens a family or a technology and nothing smaller (CAM 1.3, rule 5).
