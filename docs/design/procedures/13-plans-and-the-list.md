# 13. The planner, the supplied Procedures, checks and open points

## 13.1 Asking for a path

The planner is the far end of the Pull-Back (interface direction, 7). It opens from a draft on the Bench, from a Console, or from a body that the player has selected. It asks three things, and each has an answer already:

| Question | Answers | At first |
|---|---|---|
| Where to? | A body, a Site, another vehicle | The body or vehicle that is in the middle of the view |
| What for? | Pass it, circle it, come down on it, meet it. These are the four aims of the language | Circle it, if the vehicle has the push to stop there. Otherwise pass it |
| From when? | A date | The first day on which this vehicle can be ready, as the Manifest has it. For one in flight: now, plus the time that an order needs |

What the answers leave open is a field with a value in it: how near, how high, how steep, how many people have to come back. For a crew the first solution offered is one that comes home by itself, if there is one.

## 13.2 What it offers

- **At least three solutions, at most twelve,** at once and as sketches, sharpened one after the other (interface direction, 7.4). For windows between planets at least eight.
- **Each row** has its departure, its arrival, the push of every burn, what is left of the propellant in the worst case, and the time it takes. What the flight is for, such as a crossing year, stands first where there is one. Windows between planets have what the interface direction, 7.4, asks for besides.
- **In the order of their dates.** Selected is the first whose worst case clears every line of the Margin Sheet. If none does, none is selected, and each row says which line it breaks and by how much. Among launch windows one is always selected (interface direction, 7.4): the first that clears every line, or else the one with the earliest middle estimate of what the flight is for.
- **A row that can't be flown** from the player's Site, or with this vehicle, stays in the list in dim ink with its reason. So the player sees what a better engine would open.
- **If nothing is found,** the planner says what stood in the way and shows the nearest thing that works: "No path with this push. The least is 3.12 km/s, on 6 October."
- **"Solve"** at a correction point does the same for one burn, from the vehicle's state as the agency knows it now. It has one answer.

**Dragging.** A burn has three arrows (along the path, out of its plane, outward) and a mark on the path for its time. Each is a field too, with the steps 1 m/s and 1 min, or a tenth of that while a key is held. An aim point is a ring that can be moved on the disk around the body. The path follows while it moves.

**Two paths side by side.** "Keep this one" leaves the present path as a dim line, and the next one is drawn beside it with the differences of push, arrival and propellant.

## 13.3 What it writes

The plan is lines of a text, and nothing else is kept (technical design 05, section 4).

| The player | The text gets |
|---|---|
| Takes a solution | In a draft of the supplied text for this aim (13.6): its `aim` line, its `burn` lines with their dates, its correction points. If a value has a `given` line, the value there |
| Drags a burn that goes by a set amount | The three numbers behind `by`, and its date |
| Moves an aim point | The goals behind `with` |
| Moves, adds or takes away a correction point | The date, or the whole `burn … toward` line in the step that the player is in |
| Changes a frame, keeps a path, asks for solutions | Nothing |

- **Under every burn stands its sentence** (7.3), so the player always sees which form it has: a set push, or toward an aim with an allowance.
- **Where 13.6 has no text for the aim,** such as circling another planet or meeting a vehicle, the planner writes a new draft: the header for this vehicle, the aim, a step for each burn and each correction, and an ending that shuts the engines down.
- **What the planner can't express** it leaves alone. A text with a `repeat` or an `if` around a burn is drawn as it would run by the prediction, and the burns inside can be looked at and not dragged. One line says so.
- **For a running text** the draft is sent as new orders (12.5).

## 13.4 What a path is drawn against

The five frames are those of the interface direction, 7.3. Which one comes by itself:

| The part of the path in view | Frame |
|---|---|
| The target is a vehicle and nearer than 500 km | Beside the target |
| It has a piece inside the reach of a moon and a piece outside of it, around the same planet. Or it stays near a Lagrange point | Turning with the two |
| It begins or ends on the surface or in the air, inside the reach of one body. A closed orbit never counts here | Fixed to the turning body |
| It lies whole inside the reach of one body | Around it, not turning |
| Any other | Around the Sun |

- **The first row from the top that holds** counts. "Reach" is the sphere of influence of simulation document 01, and inside a moon's reach the moon is the one body.
- **The frame changes** only when the view has come to rest and another row has counted for a second. Then the name of the frame changes, and the path bends into its new shape in half a second. With reduced motion it is a short fade.
- **A frame that the player has chosen stays** until they leave the planner or choose "By itself".
- **The band is drawn in the same frame,** so a path that looks tangled in one frame can be read in another without the plan changing.

## 13.5 Corrections and their allowances

Every path to another body has correction points, and each has an allowance (GDD 5.3).

1. **How many, and when.** The planner tries one, two and three points at 5, 10, 20, 40, 60 and 80% of the way. For each choice it carries the band of the state along the path: the errors of the burn before, what tracking will have learned by then, and what the correction itself adds. It takes the fewest points that bring the miss in the worst case under what is allowed, and among these the ones with the smallest sum of allowances.
2. **What miss is allowed** is a field beside the aim. At first it is a tenth of the distance at which the body's surface is passed, and for an entry what the next text's first gate asks.
3. **The allowance of a point** is the bad edge of the push that it will need (PRE-M6), rounded up to a whole m/s. That is the number behind `using`.
4. **The supplied texts take 1.5 times that** (first figure). It is the larger reserve that GDD 8.3 wants of them, and the vehicle carries it.
5. **On the Margin Sheet** they are one line, "corrections", which is their sum as propellant. On the path each is a small diamond with its number.

- **If a correction needs more,** no engine lights (technical design 05, section 4). The supplied texts go on with `else continue`, and the line after it alerts if the aim isn't `solved`. The steps panel and the entry show the two numbers beside the burn: "needs 41 m/s, may use 30". The next point tries again, and the player can give it more from what is left.
- **What isn't used** stays on the sheet as propellant left. Arriving with it is a good flight.
- **For the Long Shot** the first point is at 20 days, when tracking has seen enough, and the second at 120 days before Jupiter. The player is asked 30 days before that (12.6).

## 13.6 The supplied Procedures of release 1

GDD 11.2 asks for one for every hard maneuver of the era. Each comes with a vehicle that can fly it (CAM 2.10), and each has to show one thing that no text before it has. "Alone" says whether it is made to be handed over, so that it has no `gate hold`.

| Id | What it does | What it has to show | Alone | From |
|---|---|---|---|---|
| `base.static-fire` | Fires an engine on the stand (document 2). With 5 s in the plan it is the acceptance firing of a new unit | A plan, a limit, two Commits. And at the Handover what a certified text is | yes | the Stand |
| `base.sounding-flight` | A rocket without a crew goes straight up and comes down on its parachute | A first flight in which the text ends on the ground. One gate | yes | Orbit and return |
| `base.staged-sounding` | The same with two stages | Something is left behind, and the text goes on without it | yes | Orbit and return |
| `base.first-hop-count`, `-ascent`, `-entry`, `-drain` | The suborbital flight (document 8) | Four texts, an ending for each, ways out, a person aboard | without a crew | the Seat |
| `base.orbit-ascent` | To a circular orbit, for one or two stages after the first | A path that is judged by the orbit and no longer by the height: "What is your low point doing?" And a last cutoff that waits for a speed | yes | Orbit and return |
| `base.capsule-return` | Out of orbit, entry, splashdown | One burn toward a place. After it there is no way back, and its gate says so | without a crew | Orbit and return |
| `base.moon-flyby` | From orbit past the Moon, without a crew | A window. A burn by a set amount, a burn toward an aim, and a hold point before it (CAM 2.4) | no | release 1 |
| `base.radar-session` | One night of radar at a planet | A text `for site`, without a vehicle | yes | release 1 |
| `base.disposal` | Brings a satellite down over an empty sea at the end of its life | That somebody has to plan the end | yes | release 1 |
| `base.longshot-escape` | From orbit past Jupiter and out | Two corrections and a pass that nobody can watch | yes | release 1 |
| `base.longshot-orders` | The decades after it (12.6) | Orders that wait for things | no end | release 1 |

- **Each flight has a count like `base.first-hop-count`** before it and a drain for its no go. They are written for the vehicle and follow the pattern of 8.3 and 8.6.
- **What a machine can see that they keep to:** every wait has an end and every text an ending, except standing orders. At most four gates that a player answers. A table only for a climb.
- **What a reader has to see:** every number that a player might want to change is a `given` line or stands in a limit, and it stands there once. Two numbers that are equal and mean something else stay two. A comment says why, in one line.
- **Larger reserves** are three things, all on the Margin Sheet: corrections at 1.5 times (13.5), engine cutoffs that keep 2% of the propellant, and a plan whose worst case keeps 10% of each limit of the sheet (first figures). The one exception is the power of the Long Shot at the late edge of its crossing years, which the player sees before they choose a window. The `limit` lines of a text are for trouble and stay as they are printed. A copy that the player has changed carries what the player gave it.
- **They are certified like any other.** They come without evidence, so the first flight of each is a first.
- **They can be finished without the code view.** For each, everything that its Scenario or its rung asks is a field, a limit, a solution of the planner or a gate.

## 13.7 The test of the sentences with people

Experiment X-12 asks whether somebody who has never coded can read and change a Procedure. It decides whether the sentence view is built as document 7 has it. `handover/sentence-test` builds a throwaway page for it and runs it with five people, 30 minutes each.

**What the page has.** The sentences of three texts, printed by the scripts of this folder. Behind each number and each word that can change, a gap that opens. The line of 11.8 under a changed sentence. For the ascent one picture beside it: the path with the marks of its events. Nothing moves, nothing is flown, and there is no code.

| Text | Why it is in the test | Minutes |
|---|---|---|
| `base.first-hop-ascent` (8.4) | It has everything: rules, an ending, a gate, a table, two things at once | 15 |
| `base.moon-flyby` (technical design 05, section 4) | Dates, and the two kinds of burn | 7 |
| `base.longshot-orders` (12.6) | Sentences that wait, without an order in time | 7 |

**What is said to each person,** and nothing more: "This is what a rocket has been told to do. Read it as long as you like. I'll ask you what it does, and I'll ask you to change something. I can't help you, and it isn't you who is being tested."

| Text | Task | It counts if |
|---|---|---|
| Ascent | **A.** "Tell me what will happen, from the start to the end." | At least five of these six are said, in any words: the engine is lit and checked before the rocket is let go; it leans over more and more as it gets faster; the engine is stopped at a speed; a tower is thrown away on the way if all is well; the capsule leaves the rocket; if something goes wrong the engine stops and the tower pulls the capsule away |
| | **B.** "The doctor says it must not turn faster than 6 degrees in a second. Change that." | The rule about the turn rate has 6, and nothing else has changed |
| | **C.** "When will your change matter, and what happens then?" | Both: only if it turns faster than that, and then the flight is stopped and the capsule taken away |
| | **C2.** "This text has flown well and may fly without anybody. May it still, after your change?" | Yes, because it is stricter. The line under the sentence says so |
| Flyby | **D.** "It burns twice. What is the difference?" | One is a push of a fixed size at a fixed time. The other is as large as it has to be to hit the point, up to a limit |
| | **E.** "What happens if the second one would need 40 meters a second?" | The engine isn't lit, and an alert comes |
| Orders | **F.** "Nobody has talked to it for a hundred days. What does it do?" | It turns to Earth, raises an alert and changes to its other radio |
| | **G.** "At the very end you want to hear the plasma-wave receiver and not the ion telescope. Change that." | Under the third distance only the wave receiver is left on. One word in line 19 does it. The lines about the power are asked about, and don't count |

- **The mark is that of X-12:** four of the five do A, B and C without help. If not, the sentence view is changed before it is built, and tried again with five others.
- **C2 and D to G decide about single sentences.** One that two or more people get wrong is worded anew in document 7.
- **The minutes** are for whoever leads the test. Taking longer is no miss.
- **Written down** are the number of the person from 1 to 5, each task as done or not, the time for it, and the words of the text that they stumbled over. No name, no recording, no age. The result goes into this section as one table.
- **Whoever wrote the sentences doesn't lead the test.**

## 13.8 Checks

They continue [10.3](10-the-loop-and-the-checks.md#103-checks).

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| PAC-40 | The texts and tables of documents 11 to 13 against the grammar, against BEN and against PRE-M9: `checks/check_handover.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| PAC-41 | The verdict on 40 made runs: each question of 11.2 failed alone and with each other one, a worst value exactly at its bad edge, a quantity that nothing read, a spare that took over, a plan with a line of the sheet past its limit, a text without an end | Verdict and first reason by 11.2: 40 of 40. What nothing read is named and is no reason | 11.2 | Component test |
| PAC-42 | The five flights of the table in 11.2, flown with the supplied vehicle and every row of "Who flies" at "Procedure" but the one that the table names | Each text has the verdict of the table. The points of ascent and entry hold only what their own part reached | 11.2, 11.3 | Headless mission |
| PAC-43 | Drafts of the first flight, flown three times without wind: with pitch by hand in the climb, with a hand in the entry, and with the Copilot from the liftoff on | Which texts become drafts, which are copied and which are certified: as in 11.4, three of three. The flight with the drafts in their places does without the player what the player did: every worst value of the part by hand is inside its bad edge | 11.4 | Headless mission |
| PAC-44 | One entry of the Manifest through its life: made, a day outside the Envelope and then one inside, a finding that takes the worst case past a limit, a firing that clears it again, taken back, handed over again, a new version of the text, a new block | Its word and its line after each step are those of 11.5, 11.6 and 11.8. It starts by itself exactly when the word is "delegated" and the day allows | 11.5 to 11.8 | Headless mission |
| PAC-45 | Waivers: one condition outside, three outside, a new block. Each signed, refused, and left without an answer. One signed for a planned wind, with a day at that value and one past it | The panel has the rows of 11.7 with the core's own numbers. Only the signed ones fly. On the day at the signed value the flight goes. On the one past it the go gate reads no go and runs its `else`, and the entry waits. For each signed or refused one the log has a row for each condition, one for the closest line, and the word "refused" where it was | 11.6, 11.7 | Headless mission |
| PAC-46 | 30 edits of a certified text, at least four for each row of the table in 11.8 but the first. Among them the number behind a `not`, one in an `or`, a throttle that a gate compares with, a value on both sides, two limits at once, both stricter and one of them looser | The line under the changed sentence is that of 11.8, before the draft is saved. After saving, the core agrees: 30 of 30 | 11.8 | Component test |
| PAC-47 | An unattended flight: planned, with a gate that doesn't hold, with a `gate hold`, looked at for a minute, taken over and left again without touching anything, once before the go and once after it. And two with a crew: a first, begun with "Let it run", and one that was handed over, taken over before the go and left again | The gates go or run their `else` by 11.9, and only the `gate hold` stops the clock on a healthy flight. A go that was given stands: the flight that was taken over before it leaves by itself. While looked at, no control answers and no hash changes. The flights that were only taken over are certified. The two with a crew don't leave without a go: the clock stops when the go gate opens, and without an answer it runs its `else` | 11.9, 11.10 | Headless mission |
| PAC-48 | The Console of one vehicle at a round trip of 0.2, 0.4, 2.6, 4, 100, 140 and 5,000 s, and one order on its way at each | It has what the row of 12.2 says, and says what it hasn't. The order shows as sent, as arrived after half the round trip, and as seen after the whole, each to 0.1 s | 12.2 | Component test |
| PAC-49 | A vehicle passed between two Consoles: in both orders, with both ordering in the same second, with the old one out of reach, and with an old one that has the link and orders nothing. Once more with its own crew aboard, who order from the seat meanwhile | At every moment exactly one of the two is obeyed, and the seat always. The other can take it alone after 10 round trips and at least 10 min without a signal, not before, and never from the one that is only silent | 12.3 | Component test |
| PAC-50 | New orders to a running text with a wait, a `repeat`, a `var`, a `let`, a `when` that has fired and a burn: one that changes a line before the place where it stands, one behind it, one that takes that line out. Each arrives once while the vehicle is short of the predicted place and once while it is past it. One that changes a `when` that hasn't fired. One that arrives after the text has ended. And one that doesn't compile aboard | No order acts twice and none is missing, six of six. The texts change places at one grid time, after a burn that is lit. The panel had named each change that does nothing. The changed `when` acts by its new condition. The last two change nothing, and the next report says so | 12.5 | Headless mission |
| PAC-51 | Every cell of the table in 12.7 that isn't "–", but for `storm`, `to_sign` and `new_world`, raised once with the empty Watch Bill and once with one that has a `quiet` for every name. Run Ahead is on in half of the cases | The clock does what the cell says. With the second Watch Bill it goes on, but for `begins`, and for `impact` and `failure` with a crew aboard | 12.7 | Component test |
| PAC-52 | The page of the Watch Bill, by keyboard alone: every row turned off and on, one line of its own made, changed and taken away, a vehicle renamed that a line names | The text after each step is the one that 12.8 gives, and it compiles. The three locked rows can't be moved | 12.8 | Component test |
| PAC-53 | The decisions of the Long Shot in 12.6, all but the one at Jupiter, each made otherwise than the default in one recorded campaign in which the code view stays closed. The ground is kept silent for 100 days once | Nine of nine can be made and reach the vehicle, the Manifest or the Record. The clock has stopped for each whose last column names a stop, and for the distances and the power before the text acted | 12.6, GDD 11.2 | Headless mission |
| PAC-54 | What the planner writes: each row of 13.3 done to the Moon flyby, and to a text with a burn inside a `repeat` | Only the lines that the row names have changed, and the text compiles. In the second text no burn can be dragged, and one line says why | 13.3 | Component test |
| PAC-55 | The frame that comes by itself on 10 paths that the test brings along, by 13.4: an ascent, an entry and a landing on the Moon; an orbit at 185 km, an orbit of the Moon, the pass of Jupiter seen from close by and a meeting at 600 km; a free return; a transfer to Jupiter; a meeting at 400 km | In this order: three fixed to the turning body, four around the body, one turning with the two, one around the Sun, one beside the target. A frame that the player chose stays through all 10 | 13.4 | Component test |
| PAC-56 | Corrections on 1,000 drawn flights of the Moon flyby with the allowances that the planner gives, before the 1.5. And one flight with a good first correction and a second one that needs more than it may use | At least 980 need no more than the allowance at every point, and no choice with fewer points, or with as many and a smaller sum, meets the miss that is allowed. In the one flight no engine lights for the second, and the text alerts | 13.5, PRE-M6 | Headless mission |
| PAC-57 | Every supplied Procedure of 13.6 against its vehicle | It compiles without a message and keeps to what 13.6 says a machine can see. Those marked "yes" under "Alone" hold no `gate hold` | 13.6 | Component test |
| PAC-58 | `storm`, `to_sign` and `new_world` of 12.7, by the method of PAC-51 | As in PAC-51. `storm` goes on ringing with a crew aboard, whatever the Watch Bill says | 12.7 | Component test |
| PAC-59 | The reference probe with its supplied orders, at 100 AU, twice: with a dead second radio set and a ground that is silent for 100 days and then speaks at each pass, and with a first set that breaks | It hears the Earth within 95 days after the ground speaks again, and after the set broke. The sender was never off, and the alert came before the first change of the set | 12.6 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `handover/interfaces` | PAC-40 |
| `handover/certify` | PAC-41 |
| `handover/game` | PAC-42, 43, 44, 46, 47 |
| `orbit/procedures` | PAC-50 |
| `orbit/planner` | PAC-55 |
| `orbit/game` | PAC-49, 51 |
| `release/procedures` | PAC-52 |
| `release/manifest` | PAC-45 |
| `release/long-shot` | PAC-48, 54, 56, 59 |
| `release/campaign` | PAC-53, 58 |
| `release/library` | PAC-57 |

What a machine can't measure is on the feel list: whether the first hand-over feels earned, whether the player lets go of the second flight without fear and without boredom, and whether Run Ahead ever stops for something that nobody wanted to know.

## 13.9 The six decision tests (GDD 2.6)

| Question | Certification and waivers | Consoles far away | Watch Bill | Planner |
|---|---|---|---|---|
| 1. Which noun? | Record and Procedure | Console, of an Article or a Site | Procedure | Procedure |
| 2. Prediction, Commit, finding out, hand-over | The hand-over, which is a Commit. So is a waiver | Finding out, late | The hand-over: what the program asks back | Prediction |
| 3. Which place? | The Manifest and the Bench | The Console, the Seat | The Manifest | The far end of the Pull-Back |
| 4. Headless, and against what? | Yes, against PRE-M9 and made flights | Yes, against the light time | Yes, against a list | Yes, against ORB-M11 |
| 5. Help: work or outcome? | Not Help | Not Help: delay is a Law | Not Help | Solutions are Help: work, and no outcome |
| 6. Feel-review time | The first hand-over, on the list | With the first far flight | Together with Run Ahead | The Moon flyby |

## 13.10 What this part needs from others

**The Record** has answered. One entry for each text of a flight with its own result, worst values and verdict is in REC 1.3, the parts of a flight that goes on in 1.2, the rows of a waiver in 3.4, what a point holds in 8.2, and what lies outside in 8.3. One thing is new: `verdict` stays empty for a run that new orders replaced (11.2).

**The technical design** (document 05)

- A text without an end counts as ended for its certification after its first turn (11.2).
- An override and a hand count against the run that they happen in, and not against the whole flight (11.2). Section 11 judges each run on its own part, but says "a flight" in both of these places, and so does PRC-07.
- A certification also holds the Site that the flight comes down at (11.3).
- The go gate goes by itself also on a first without a crew for which the player chose "Let it run" at the starting Commit (11.10). Section 7 has that only for delegated and waived flights.
- New orders are the whole text with a table of the lines that go on (12.5), and the texts change places after a burn that is lit.
- The length of a count is worked out from its plan before it begins, and the core can be asked for it. The starting Commit shows the hour of the liftoff by it (11.10).
- When no engine lights because an aim needs too much, the run reports the push that it needs (13.5).
- `solved` speaks of the last burn toward the aim that the run came to, and is false from the beginning of that burn until its cutoff (13.5). So a second correction that needs too much raises its alert also after a good first one.
- The flyby in its section 4 gets an ending and the hold point before its correction.
- The names of the stops for `quiet` (12.7), the short name of a vehicle as the first word of an address in the Watch Bill (12.8), and a Watch Bill without a line.
- The orders of the Long Shot in its section 4 were a sketch from before the probe had parts. The whole text is in 12.6, with the names of BEN. PRC-10 asks for a transmitter that goes "low" and for `earth_point`. With this text it is "with one instrument on, the dish held to the Earth, and the radio set changed every 90 days until the link returns".

**The Bench**

- **`radio.silent_for`,** how long the vehicle has heard nothing, which the text of 12.6 waits for. The computer of the bus counts it, so it stays valid with a radio set that is broken or dead. That is the case it is for. It and `radio.signal` are always on the Console (12.4).
- **The steps of the data rate** are written `step_1` to `step_8`, because a name in the language has no hyphen (technical design 05, section 5).
- **`power.used`** is what has to be made for all that is switched on, with the tenth that is lost on the way. Read without it, the line about 3 W comes after the sender has failed.

**The simulation.** The daily test of WLD-M9 has to warn on the low-energy ion telescope too. By the supplied orders the plasma probe and the magnetometer are off from 40 AU on and the cosmic-ray telescope from 82, and the termination shock lies between 80 and 98. Two of the ten decisions wait for that warning.

**The game design.** GDD 5.11 says that reality was no worse than the bad edge. We ask what was read (11.2), as the Record does. Otherwise the page would tell the player what no instrument showed.

**The campaign.** The acceptance firing is no text of its own but `base.static-fire` with 5 s in the plan (11.5). CAM 2.10 counts it among three more that should ship, so two are left.

**The document on Sites, logistics and the Manifest,** when it is written: how an entry is made and moved, its window, and what an entry that was handed over does when its unit is late. This document has only the word on it and the answers (11.5 to 11.7).

## 13.11 Decided here, and easy to change

- The five questions and their order (11.2), and that an unread quantity is no reason against.
- Standing orders are judged after one turn, or 30 days (11.2).
- Two Sites are never one (11.3).
- The program waits for the weather before it asks for a waiver (11.6).
- A waiver is for one flight, and reaches as far as the values that it shows (11.7).
- A first without a crew is watched and not flown, if the player goes on with every default (11.10).
- A new version never slips into a flight that has been handed over (11.8).
- What a Console puts away with distance, and that the core doesn't know of it (12.2).
- New orders are guarded, and no Commit (12.5).
- Which instrument the Long Shot's supplied orders keep to the end (12.6).
- The supplied Watch Bill is empty (12.8).
- New orders are sent whole, and a line that has run isn't run again (12.5).
- One to three correction points, chosen by the smallest sum, and 1.5 times for the supplied texts (13.5).
- Which three texts the test with people has, and what counts as an answer (13.7).
- Every number marked as a first figure.

## 13.12 Open points

- **How a Site's work is certified,** such as a mining shift. The four rules of REC 6.6 hold for it, and its conditions come with the Sites.
- **Routes:** what happens between two flights of one route when the first is late, is for the document on the Manifest.
- **A Lagrange point as a target.** Interface direction and simulation have it, and the language has no aim for it.
- **Whether a very small correction should be left out.** The text would have to read what a burn needs before it begins.
- **Whether a crew's own text can be changed by the crew** while nobody can reach them, as a named person's decision. Here only the player changes texts.
- **What X-12 shows.** Its table comes into 13.7.
