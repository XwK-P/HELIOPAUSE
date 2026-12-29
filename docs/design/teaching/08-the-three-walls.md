# 8. The three walls, Checkrides and targets

Players of this kind of game stop at three places: the first orbit, the first landing on another world, and the first docking (GDD 3.4). This document has the way over the first as something to build and test, an outline for the second, and the order of the steps for the third, which `docking/path` designs after the orbit milestone has been judged. Then the Checkrides, what each Scenario teaches, and every target with the session that measures it.

## 8.1 One thing to understand at each

A wall isn't a lack of skill. At each of them the thing that seems obvious is wrong, and no amount of trying helps until that is seen.

| Wall | What seems obvious | What is so | Where it is felt first |
|---|---|---|---|
| **Orbit** | Going up far enough keeps you up | Height doesn't. You have to move so fast along the Earth that you fall past it. Then the low point of your path comes out of the ground, and out of the air | On the suborbital flight, which goes to 190 km and falls back (5) |
| **Another world** | Getting there is the hard part | What you need to stop and to get back has to be carried there. On a world without air nothing brakes you but the engine | In the first hover in the Simulator (8.4) |
| **Docking** | Push toward the target | A push changes your orbit too, so you drift off the line you aimed along. You push, wait, look and correct | In the first push from 200 m, which misses (8.5) |

- **Felt, then seen, then numbered** (GDD 8.4) is the order at each of them. The number comes last: 7.8 km/s, a burn time with its band, a closing speed.
- **No wall has instruments or rules of its own** (GDD 8.5). Each path is made of the steps, the hints, the Copilot, the Simulator, the slow clock and the Pull-Back.
- **None of these paths is known to work.** Only newcomers who have crossed can show it (GDD 10.3).

## 8.2 The way to orbit

It stands on the suborbital flight. Whoever has flown that knows the seat, the gates, the stick, and has seen an arc that ends in the sea. Whoever starts here instead meets the rows of 5.4 on the way, by the same rule.

**Five stretches.** Each can be started by itself from the first minute, and none has to be done before another.

| | Stretch | Who flies | Starts from | It is done when |
|---|---|---|---|---|
| A | **The arc that comes back** | "Fly with me" | Scenario 2, or the campaign | The player has seen the whole path from outside, and come down |
| B | **Show me** | The Copilot. The player makes the Call, answers the gates, and goes outside to look | Scenario 3, in the seat of the capsule launcher, with the count near its end | The low point is above the air and nothing burns |
| C | **Fly with me** | Pitch is the player's, in the last burn | The same ascent in the Simulator, from any of its gates. Or a whole ascent | The same |
| D | **I fly** | All six axes are the player's, against the hollow marks | The same, whole | The same |
| E | **Home** | One axis at least is the player's from the end of the burn to the parachute | The orbit that B, C or D reached, or Scenario 4 | The capsule is down |

**The three levels** are the three names of 5.7 and no modes. In an ascent they mean:

| Phase | Show me | Fly with me | I fly |
|---|---|---|---|
| Count and Call | The player | The player | The player |
| Every gate | The player | The player | The player |
| Off the pad and through the air | Copilot | Copilot, or the player if they picked the name earlier | The player, pitch against the hollow mark |
| First stage off, second lit | Copilot | Copilot | The player, by the verbs of "Sequence" and "Engine" |
| The last burn, above the air to cutoff: nose down toward the horizon | Copilot | **The player has pitch** | The player |
| Cutoff | Copilot, at the measured speed | Copilot | The player, when the low point is where the plan has it |
| What stays on the screen | Line, band, hollow marks, the path in the Pull-Back, at every level | | |

- **What they show the player is the same picture at every level:** the low point of the path climbs out of the Earth while the engine burns. At the start of the last burn it is thousands of kilometers under the ground. In its last seconds it rushes up through the surface and through the air. This is the moment in which the wall is understood, and the step `rise` sends the player outside for it.
- **From one level to the next** nothing pushes. `one-axis` offers pitch in the last burn, from the first ascent after one by the Copilot on, until the player has taken an axis there. A name fills its rows at the moment it is picked (5.7), so whoever picks "Fly with me" on the pad flies pitch through the air too.
- **The slow clock** helps most at the cutoff, where a second too long at four times the weight lifts the far side by some 130 km. At a quarter rate it is four seconds to look.
- **In the campaign** the first orbit is uncrewed, near hour five, and is flown from the ground's Console (GDD 8.5; CAM 2.4). All rows here hold at the desk too, but for `quiet`, which is for somebody inside. The launcher may be the player's own or the reference launcher.
- **A player who fails** goes back to a gate, or into the Simulator from the Last Good Moment (GDD 5.9, 5.10). The most likely failure is a burn that points too high: the high point climbs, the low point stays under the ground, and the hint `low-point` asks about it (6.6).

**The facts,** beside those of 2.3, 5.3 and 6:

| Fact | Holds while | Known from |
|---|---|---|
| `to-orbit` | the plan of this flight ends its climb in an orbit | the plan |
| `burn-home` | the plan of this flight has a burn that leads home. A satellite has none | the plan |
| `last-burn` | the engine burns that the plan lets run to orbit, and the dynamic pressure says "no air" | the readings, the plan |
| `in-orbit` | as in 5.3: no engine burns, and the lowest point of the path is above 140 km (first figure: from there down the air ends an orbit within a day) | the readings |
| `shown-once` | an ascent to orbit has ended `in-orbit` with every axis at "Copilot" or "Procedure", in the Simulator, in a Scenario or for real. It belongs to the player and goes with them into every campaign (7.7) | the log of events |
| `home-soon` | the flight is in orbit, and the gate of the burn that leads home is less than 10 min away or open | the prediction |
| `way-down` | that burn has ended, the capsule is alone, and `air-near` doesn't hold yet | the log of events |
| `quiet-soon` | as in 6.6 | the prediction |

`link-lost` and `link-back` happen when the radio link ends and is there again (PAC 10.2). `selected` has the reading `nav.low_point`.

```toml
# The guided steps on the way to orbit and home. They join the list.

[[step]]
id = "low-line"
before = "climb-line"
when = ["at-flight", "run-waits", "to-orbit"]
until = ["selected nav.low_point", "close-up nav.low_point", "go"]
at = "strip.nav.low_point"
words = "Select the low point of your path. It begins under the ground. Its Line comes out of it."
at-without-strips = "gauge.nav.low_point"
words-without-strips = "Select the low point of your path. It is under the ground. The burn has to lift it out."

[[step]]
id = "one-axis"
before = "air"
when = ["at-flight", "last-burn", "shown-once", "not axis-mine"]
until = ["axis-given"]
at = "who-flies"
words = "Pick \"Fly with me\": pitch is yours, the Copilot has the rest, and takes it back any time."

[[step]]
id = "rise"
when = ["attends", "last-burn", "not path-in-view"]
until = ["path-in-view"]
leads = "path"
words = "Step out, {step-out}, until you see your whole path. Its far side is rising."

[[step]]
id = "miss"
when = ["path-in-view", "last-burn"]
until = ["in-orbit"]
at = "path.low-point"
words = "This is the low point. Once it is above the air, the fall goes on, and misses the Earth."

[[step]]
id = "round"
when = ["attends", "in-orbit", "burn-home", "not home-soon"]
until = ["ran-ahead"]
at = "frame.run-ahead"
words = "Nothing burns, and you don't come down. Look around. Run Ahead goes to the way home."

[[step]]
id = "home-in"
when = ["attends", "outside", "home-soon"]
until = ["at-flight"]
at = "view.vehicle"
words = "The way home is close, and its gate needs you. Step in again: {step-in}."

[[step]]
id = "home"
when = ["at-flight", "home-soon"]
until = ["selected attitude", "answered"]
at = "gauge.attitude"
words = "To come home, push against your path: the low point sinks into the air. Select Attitude."

[[step]]
id = "down"
when = ["at-flight", "way-down", "not axis-mine"]
until = ["axis-given"]
at = "stick"
words = "The way down can be yours. Push the stick, and keep the solid mark in the hollow one."

[[step]]
id = "quiet"
when = ["in-seat", "quiet-soon"]
until = ["link-lost"]
at = "gauge.attitude"
words = "Soon the glowing air shuts out the radio. Nobody will answer. The needles go on working."

[[term]]
name = "Line"
with = ["low-line"]
```

This is `packs/base/text/help/orbit.toml`. The vehicle, its Procedures and its gates aren't designed yet, so the figures in the facts may move, and the sentences hold for any launcher. No glossary term comes up here that hasn't had its sentence before: "low point" and "path" are plain words.

- **`climb-line` and `stick` keep silent on this flight** until it comes down (5.4). The one says that the path falls into the sea, and the other would take the nose off the mark just before the burn for home. `down` offers the stick after it.
- **A satellite** that nobody is aboard of has the same rows as far as `miss`. Then it is where it belongs, and the line is empty.
- **`miss` says what `rise` shows,** at the moment at which it happens, because GDD 8.4 wants the effect on the world itself. Whether the player has understood it is asked later, in their own words (7.5).
- **The flown path and the path ahead** are the solid and the dashed line of the interface direction (7.2). The part under the ground is drawn thin and the part inside the air heavier (6.6).
- **`down` is there because the milestone asks for an entry flown by hand,** and a newcomer who isn't told may not know that they can. Not doing it costs nothing.

**What an agent shows before any player is asked** (TCH-20):

1. In "Show me" an agent that does what the steps say, answers go at each gate that reads go, and does nothing else, is in orbit and home again.
2. In "Fly with me" a pilot with the delay of a person (GNC-M7) who only holds the solid mark in the hollow one reaches the orbit inside its band, and gets no hint.
3. In "I fly" the same pilot does it on all axes, with the engine stopped at the mark, and gets no hint.
4. A pilot who holds the nose 20° too high in the last burn gets the hint `low-point`. If they accept its offer, they still reach orbit with the reserve of the reference Procedure.
5. From liftoff to splashdown, by the shortest way home and with Run Ahead, all of B and E fits into 60 minutes, so that 30 of the 90 are left for reading and for errors.

**What only players show:** the row of the orbit milestone in 8.8.

## 8.3 The same three levels for every descent

GDD 8.5 applies them to a descent too. In an entry "Fly with me" is pitch, or roll for a capsule that steers with its lift. In a powered landing it is the thrust first, then the angles (8.4). The table "Who flies" is the same, and so is the rule that the player answers every gate at every level.

## 8.4 Another world: an outline

The second release builds this. What is known now:

| Order | What the player does | What it teaches |
|---|---|---|
| 1 | **Reads a fall against its Line.** The entry of Era I, as flown in stretch E | A descent has a Line and a band like a climb |
| 2 | **Hovers.** In the Simulator, 100 m over the Moon, with the thrust only. Angles by the Copilot | On a world without air only thrust brakes, and too much sends you up again |
| 3 | **Lands from 500 m,** then with one angle, then with all | Speed over the ground has to be gone before the height is |
| 4 | **Lands from orbit:** "Show me", then "Fly with me", then "I fly" | When to begin braking. The later, the cheaper, and the less room is left |
| 5 | **Comes back.** The ascent from the ground there, to the orbit in which the rest waits | What was brought is what there is. The Margin Sheet had said so before the Commit on Earth |

- **The path must contain:** a reference Procedure for the descent and one for the return (GDD 8.5), the predicted landing as a hatched ellipse on the ground, the gate from which an abort still reaches orbit ("until when" is the row of PAC 9.7 again), the reserve as seconds of hover, a replay from the Last Good Moment as a rehearsal, and a flight without a crew first.
- **It has to make visible** why a landing fails: too fast sideways, too late, too little left. Each is a hint with a question.
- **It will be measured like orbit is,** by newcomers who land and come back, and say in their own words why the last kilometers cost what they cost. The figure belongs to the plan of that release.

## 8.5 Docking: the order, and what the path must contain

`docking/path` designs this after the orbit milestone. Its test is set: players from the orbit sessions dock with Help on within 45 minutes, starting 200 m away, and explain why pushing straight at the target misses it (production plan, section 6). The order, from one axis to a latch:

1. **Look.** The target in the middle, the player's own path beside it, the engine off. Drift is there before anybody has pushed.
2. **Push once toward it, and miss.** In the Simulator. The dashed path bends away from the line. This is what the wall is made of, so it comes before any explanation.
3. **Stop.** To be at rest beside the target is the first thing that can be held, and the place to which every trouble returns.
4. **One axis:** forward and back, on the line of the port. The Copilot holds the attitude and the two other directions.
5. **Two, then three axes,** with the attitude by the Copilot. Then the swap: the player turns, the Copilot translates.
6. **The gates,** at decreasing distance, each with its highest closing speed, set beforehand. A no go leads back to rest.
7. **Contact and latch,** at the speeds of the standard port (GNC, SRF).
8. **The way there** last: from another orbit to 200 m. It is planned and corrected, not flown by eye.

**The path must contain:** a display with the target in the middle that draws where the player will drift, with its band (GDD 8.5). The Copilot by axis in all six. A way back to rest from anywhere, by one act. Limits for the closing speed at each gate. The slow clock. Hints that ask about drift and not about buttons. The jets' gas on the sheet and always in view. A Checkride for the last 50 m. And it must be possible with one hand.

**What it takes over from here:** the list, the rule and the form of the steps (2.2, 5.4), the hints (6), the three names (5.7), the Checkrides (8.6). It has to invent none of these.

## 8.6 Checkrides

A Checkride is for somebody who can do it already. It starts in the middle of the thing, in the Simulator, says in one sentence what to do, and shows no step and no hint. Who does it never sees the teaching for that idea again. It grants nothing (GDD 8.6).

- **Where they are:** one page in the Simulator with all of them, from the first minute. And with Ask on any guided step, which shows "I know this" beside its sentence and leads to the one that ends it.
- **During a Checkride no row and no hint shows, and none ends.** Only a pass ends them. So whoever tries and doesn't make it has lost nothing.
- **What a pass does:** every row, sentence and hint of the idea has ended, by the same list that a step uses (2.2). One line says so: "The steps for this stay away now." One act brings them back, "Show its steps again".
- **What it doesn't do:** it narrows no band, certifies nothing, is no entry in the Chronicle, and no other thing in the game asks whether it was passed.
- **If it doesn't end as it should,** the panel says what happened like after any rehearsal: "The shield was 40° off when the air came." "Take it again" stands beside it. No word says "failed", nothing is counted, and any number of tries is free.
- **Each start draws new small differences,** as every rehearsal does (GDD 5.8), so it can't be learned by heart.
- **Other Help is allowed,** a pause and the slow clock among it. Only what is tested has to be the player's own: an axis at "You", an answer at a gate.
- **It has no time limit** but that of the thing itself.

This is `packs/base/text/help/checkrides.toml`. `steps` and `hints` are what a pass ends. The terms that go with those steps have been given then too. `start` names a saved state, which `release/campaign` makes. The facts of `pass` have to come true in this order, and each act among them has to be the player's. `yours` names the axes that have to be at "You", without a break, from the fact in `from` until the last one of `pass`. A run in which a unit is lost or `aborted` happens is never a pass.

```toml
# The Checkrides of release 1.

[[checkride]]
id = "firing"
title = "Fire an engine"
start = "The supplied engine on its stand, nothing booked"
task = "Fire it by the plan that is there, and keep the result."
pass = ["count-started", "go", "engine-lit", "ended-whole"]
steps = ["step-in", "line", "call", "fill", "arm", "commit", "look", "closer", "result", "start-again", "run-ahead", "close"]
hints = []

[[checkride]]
id = "cause"
title = "Find a cause"
start = "The page of a firing in which an engine was lost. Which one, the draw decides"
task = "Find what caused it, and show in a rehearsal that it needn't happen."
pass = ["trace-whole", "cause-changed", "ended-whole"]
steps = ["why"]
hints = []

[[checkride]]
id = "seat"
title = "From the dead panel to the separation"
start = "The seat of the first flight's vehicle, panel dead, ready for its count"
task = "Take it up until the capsule is free."
pass = ["count-started", "go", "lifted-off", "answered go", "separated"]
steps = ["wake", "count", "gate-ahead", "climb-line", "flight-call", "who", "way-out", "ahead", "launch-arm", "launch", "air", "flight-close", "vehicle-ahead", "take-seat"]
hints = ["row"]

[[checkride]]
id = "attitude"
title = "Point a capsule"
start = "Above the air, 3 min before it comes back, the shield 120° away, 0.6 of the gas"
task = "Turn the shield ahead by hand and hold it until the load has passed its highest."
yours = ["pitch", "yaw", "roll"]
from = "air-near"
pass = ["held-on-the-mark"]
steps = ["stick", "shield"]
hints = ["shield", "turning", "gas"]

[[checkride]]
id = "climb"
title = "Fly a climb"
start = "The first flight's vehicle, 10 s before its engine lights"
task = "Fly pitch by hand until the engine stops, and come out at the height that the plan has."
yours = ["pitch"]
from = "lifted-off"
pass = ["lifted-off", "engine-stopped", "path-in-band"]
steps = []
hints = ["airflow", "path"]

[[checkride]]
id = "orbit"
title = "Reach orbit"
start = "The capsule launcher on its pad, the gate open"
task = "Bring it into orbit with every axis yours."
yours = ["pitch", "yaw", "roll", "engine", "sequence", "systems"]
from = "lifted-off"
pass = ["go", "lifted-off", "in-orbit"]
steps = ["low-line", "one-axis", "rise", "miss", "round", "out", "back-in"]
hints = ["low-point", "push", "enough"]

[[checkride]]
id = "home"
title = "Come home from orbit"
start = "In orbit, 20 min before the burn that leads home"
task = "Bring it down with the angles in your hand."
yours = ["pitch", "yaw", "roll"]
from = "way-down"
pass = ["way-down", "chute-open", "down", "ended-whole"]
steps = ["home-in", "home", "down", "quiet"]
hints = ["way-home", "not-home", "quiet", "drogue", "main"]

[[checkride]]
id = "hand-over"
title = "Hand something over"
start = "The Manifest with a certified firing that is due"
task = "Let it run without you, and see that it did."
pass = ["handed-over", "ended-whole"]
steps = ["hand-over", "sign"]
hints = []
```

| Fact | When |
|---|---|
| `cause-changed` | act. A rehearsal of that firing is started, from its beginning or from the Last Good Moment, with exactly one change: to the setting, the value or the act in which the trace ends |
| `ended-whole` | The run that was started last has ended, with no unit lost, and nobody stopped it by hand |
| `held-on-the-mark` | Each angle was within 5° of the hollow mark from 0.05 g until the load has fallen by a fifth from its highest |
| `path-in-band` | The engine has stopped, and the predicted highest point lies inside the band of the go |

- **Seven rows have no Checkride,** because each is there for a trouble and shows whenever that is there: `clock`, `stop`, `give-back`, `flight-clock`, `seat-clock`, `flight-give-back` and `power-gone`. Two have none because they ask an open question: `invitation` and `higher`. And eight only lead to a place once: `rocket`, `instrument`, `order`, `to-the-pad`, `watch`, `came-back`, `study-offer` and `study`. "Hide steps" takes all of these away too.
- **Later releases add theirs** with the paths they build. The next are the landing and the last 50 m of a docking.

## 8.7 What each Scenario teaches

The nine of CAM 2.11. In each the ordinary rows show, as far as they are new to the player. None has text of its own beyond its title and one sentence.

| # | Scenario | What a newcomer can say or do afterward | Rows and hints that come up | Its Checkride |
|---|---|---|---|---|
| 1 | A static fire on the stand, with one Call | "The game said what would happen, and then it did." They can read a Line and make a Call | 2.4 | `firing` |
| 2 | The suborbital flight, cold panel to splashdown | "I went up 190 km and fell back." They can wake a panel, answer a gate, and turn a capsule | 5.4, 6.4 | `seat`, `attitude`, `climb` |
| 3 | Ascent to orbit, with the Copilot | "Going up isn't enough. You have to go sideways until you miss the Earth" | 5.4, 8.2, 6.6 | `orbit` |
| 4 | Entry from orbit to splashdown | How to come down on purpose, and how to hold a thing steady when nobody answers | 8.2 from `round` on, `gate-ahead` and `shield`, 6.4, 6.6 | `home` |
| 5 | A failed flight to diagnose | "It broke there because of that, and until then it could have been saved." They can read a trace back to its end | `why`, and the terms of the Record | `cause` |
| 6 | The hand-over: certify an ascent, then watch it leave | What "certified" means, and that a flight runs as well when they are elsewhere | 5.4 and 8.2 on the flight that certifies, as far as they are new. Then `hand-over`, `sign` | `hand-over` |
| 7 | The window | A date is a choice with a price: the same probe arrives decades earlier or later | None. The list of windows says it (interface direction, 7.4) | – |
| 8 | The step | Out there an instrument finds something before any eye could | None. It is for looking | – |
| 9 | Last watts | What it is like to give up one instrument for another year, and what a campaign adds up to | None | – |

- **Scenario 2 begins with the panel dead and the tanks full.** CAM 2.11 lets it start "two minutes before launch". With a dead panel it is about four: the gyros take two to level, and the text gives the filling two (PAC 8.3). Run Ahead passes them. The same steps show as in 5.2.
- **1 to 6 can be somebody's very first contact** with the game, so they have to work without anything before them. TCH-19 begins each with a new player.
- **7 to 9 are for whoever knows the game or watches.** They show no step, and Ask answers for everything.
- **The sentence under each title** says what one does there and how long it takes: "Fly to orbit with the Copilot. About twenty minutes."

## 8.8 Every target, and who measures it

The figures are those of the GDD (3.3, 8.4, 8.8, 12) and of the [production plan, section 6](../../production/production-plan.md#6-the-judging-points). None of them comes from the trophy data of GDD 3.4. All are measured with people who are new to the game, at the normal clock rate, by the rule of the plan: 7 or 8 of 8 pass, 4 or fewer fail, else four more play.

| Target | Figure | Kind | Session | Again at |
|---|---|---|---|---|
| First firing in a campaign | within 5 min | Requirement of the GDD. Measured at the Stand, passes or fails at Orbit | The Stand | Orbit, release 1 |
| First explained failure | within 15 min | Target | The Stand | Orbit, release 1 |
| They predict, and they change and test again, unasked | both, within 60 min | Pass | The Stand | – |
| They name the true cause | within 5 min of the alert | Pass | The Stand | – |
| They finish the flight with Help on, and explain a mistake | within 60 min, target 45 | Pass | The Seat | – |
| On a vehicle that nobody has tuned they find a named reading and a named switch | within 60 s each | Pass | The Seat | – |
| They leave an unattended flight alone, and call the hand-over a reward when asked openly | both | Pass | The Handover | – |
| They can edit and certify the captured Procedure | – | Watched | The Handover | Release 1 |
| Seated in a vehicle | within 5 min of starting the game | Pass | Orbit, second sitting | Release 1 |
| Orbit, entry by hand, home, and why going up isn't enough | within 90 min | Pass | Orbit, second sitting | – |
| Firing, failure explained, own vehicle flown, a flight handed over | within 2 h | Pass | Orbit, first sitting | Release 1 |
| They go on when told that they may stop | at the end of those 2 h | Pass | Orbit, first sitting | Release 1 |
| First orbit in a campaign, with Help | about 5 h | Target | Release 1, the eight who play an era | – |
| Docked from 200 m, and why a straight push misses | within 45 min | Pass | Docking prototype | Release 2 |
| In a seat within 5 min, and an entry flown by hand, by the same eight | within the 2 h | Pass | Release 1 | – |
| Era I finished | 25 to 40 h, by five of eight, one of them without the code view | Pass | Release 1 | – |
| Landed on another world and back | set by the plan of release 2 | – | Release 2 | – |
| A sitting of thirty minutes finishes one thing | 30 min | Requirement of the GDD | Release 1, by Puyang's feel list | – |
| All five eras | about 150 h | Target | None before the last release | – |

**What we add.** These are watched and reported beside the others. None is a pass condition, and none is a figure that a step could be made for.

| Watched | What it tells | We hope for (first figure) | Session |
|---|---|---|---|
| The gate for the drogue is answered by the player, without a step, after the one for the tower had one | Something was learned and not only followed | 6 of 8 | The Seat |
| After a hint's question the player acts before the offer | The question was one | More than half of all hints | The Seat, Orbit |
| Minutes from the first picture until the steps are hidden, by those who hide them | For whom they are too much | – | All |
| Whoever had the stick once takes an axis again in the next flight | The stick was worth it | 6 of 8 | The Seat, if they fly twice. Orbit |
| Sentences called back by Ask, by word | Which word isn't understood | – | All |

- **Once sessions have begun, none of these is lowered** (production plan, section 8).
- **A session measures what is on the screen that day.** If a row or a hint is reworded after some of the eight have played, the report says which of them saw which.

## 8.9 Open points

- **Release 1 asks the same eight players for more than fits.** In two hours they should fire, explain a failure, fly their own vehicle and hand a flight over, and also sit in a seat within five minutes and fly an entry by hand. 7.3 fills the two hours without the seat, and the seat's flight takes about twenty minutes more. The production plan could give the seat a sitting of its own, as it does at Orbit and return.
- **The gates of an ascent to orbit** aren't written, so whether `gate-ahead` is enough for three to seven of them is open.
- **How long a newcomer looks** at the path during the last burn, while the gates and the cutoff come. If it is too much at once, `rise` moves to the coast before the last stage, and the burn is seen from the seat.
- **140 km as the height above which an orbit lasts** is a guess that depends on the size of the capsule and on the Sun. The game should take it from the predicted life of the orbit, one day.
- **The stick or the keys.** Whether pitch by hand is bearable with keys and with a gamepad is for the feel list of the Seat. The path needs it, because most newcomers will have nothing else.
