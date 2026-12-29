# 7. The first two hours

What leads a player from the first explained failure to the end of the second hour, for each of the four player types of GDD 3.2 and 3.3, and what somebody sees who comes back or begins again. The minutes are those of the campaign design (CAM 2.5) and are targets. The first fifteen are [document 1](01-the-first-fifteen-minutes.md).

`orbit/first-hours` builds this, two milestones after the Stand. Until then the sessions of the Stand, the Seat and the Handover will have shown which of it holds. So this document fixes the way, the rows and their words, and leaves the figures open to what those sessions say.

## 7.1 The start screen

Three ways in, and nobody is asked who they are (CAM 2.5):

| Entry | The sentence under it | What it opens |
|---|---|---|
| **Begin a campaign** | "One agency, one small engine, 1951. The way leads out to where the Sun's wind ends." | The first picture of 1.2, at once. Everything that could be set has a default, and stands behind one entry more, "Choose first" |
| **Take a seat** | "A finished vehicle, minutes before it leaves. Nothing here touches a campaign." | The Scenarios (8.7), those with a seat first: the suborbital flight, the ascent to orbit, the entry |
| **Free Flight** | "Every part and any date. Nothing has to be earned, and nothing is kept for a campaign." | Free Flight (CAM 2.12) |

- **With a campaign on this computer "Go on" stands before them** (7.6).
- **"Begin a campaign" is chosen at first,** so two acts lead from the start of the game to the stand. Three lead to a seat: "Take a seat", the Scenario, its start.
- **Seated within five minutes** of starting the game is a target of the orbit milestone. It is a matter of loading times and of these three acts, and no step has to help.
- **A Scenario begins with the same steps** as a campaign, by the same rule. Whoever starts in a seat meets `wake` first and `step-in` later or never.

## 7.2 Four types, and nobody is sorted

The types are for us, to see whether each finds what they came for. The game has no notion of them. What tells them apart is where they go, and the rows are made so that each way has its own.

| Type | What GDD 3.3 wants within two hours | The way there | Rows that lead, and where they stop |
|---|---|---|---|
| **Launch-watcher** | A firing in five minutes, an explained failure in fifteen, a complete flight with Help, a moment to share | The campaign, as in 7.3 | All of them, one after another. They follow the line, and it carries them to the end of the first hour |
| **Builder-engineer** | An engine and tank of their own, fired. A failure with its cause. Their own design flown | The campaign. After the failure they stay at the Bench | None after the invitation. The rows wait, because none has a time. When they come to the sheet of the first rocket, `instrument` is there |
| **Pilot** | A seat in five minutes. A cockpit in which everything works. An entry by hand | "Take a seat", then the suborbital flight, then orbit and entry. The campaign after about an hour and a half | Those of document 5, then of 8.2. In the campaign the rows of 2.4 come as for anybody, but the sentences for Line, Call and gate have been given |
| **Director-automator** | The era's question in view. A Procedure of their own that is certified and runs without them | The campaign. After the failure they open the Procedure | `hand-over`, sooner than the others see it, and nothing about editing. The rest they find in the sentences of the Procedure itself, which is its own manual (PAC 1) |

**As facts that a program can read,** for the sessions of the orbit milestone and for an agent before them (TCH-19):

| Type | Within two hours the log has |
|---|---|
| Launch-watcher | `engine-lit` by 5:00. `trace-whole` by 15:00. `down` of a flight that began with the steps shown, with `result-kept`. `replay-kept` |
| Builder-engineer | `engine-lit` with an engine and a tank of blocks that the player made. `trace-whole`. `lifted-off` with a part of a block that they made, in the campaign or in Free Flight |
| Pilot | `in-seat` by 5:00, counted from the start of the game. `down` with `axis-given` to `you` in force from the first air to the parachute |
| Director-automator | `handed-over` for a Procedure whose text the player changed, and then `test-ended` of a run of it that they didn't attend |

A person counts for the type whose row they fill first. Nobody has to be all four.

## 7.3 Minute by minute, from the failure on

The player who accepts every default and every offer. The first two columns are CAM 2.5.

| Minute | What happens | The row that stands there | New words |
|---|---|---|---|
| 15 | The page of the lost engine is read | – | |
| 15 to 22 | The Bench has a finished design, the sounding rocket. One thing in it is open: which instrument rides. Then it is ordered | `rocket`, `instrument`, `order` | Article, reference vehicle |
| 22 to 30 | The rocket needs an engine, and a new engine needs its first firing. The Procedure for that is certified by now. The Manifest opens, three lines long | `hand-over`, `sign` | Manifest, certified, hand-over, delegated flight, era |
| 30 to 45 | Days pass, and the launch day comes. The count, the wind as a row of the gate, the Call on how high it goes | `vehicle-ahead`, `to-the-pad`, then of 5.4: `count`, `climb-line`, `flight-call`, `who`, `way-out`, `ahead`, `launch-arm`, `launch` | Those of 5.6 |
| 45 to 60 | The rocket leaves. The player sees it from outside, then its strips. The parachute, the recovery, the first page of the Atlas | `watch`, `air`, `came-back` | Atlas |
| 60 to 75 | The flight has made a Study possible. The player starts it at the Manifest, and days later the sheet says what a second stage would bring | `study-offer`, `study`, then `higher` | Study |
| 75 to 95 | The next rocket flies the same Procedure with another instrument, without the player, who is at the Bench | None, as long as that rocket is under way. They have handed over once and know how | – |
| 95 to 120 | A longer tank makes a new block, and its flight is a first | `higher`, wherever the player isn't at the Bench, until this rocket's count begins | block, first |

- **`gate-ahead` comes in this flight too,** if the rocket's Procedure has a gate in flight that asks. CAM 2.5 gives it two or three gates in all.
- **No step speaks of a run that was handed over,** neither that it runs nor that the player may leave it, and none leads back to it (7.5). Gate 3 asks whether players leave it alone. `higher` keeps silent while one is under way, and at the Bench, where the player is at work on an answer.
- **What the player skips is skipped.** A player who never opens the sounding rocket can draw their own, and the rows after it fit any vehicle.

## 7.4 The rows of the campaign

`packs/base/text/help/campaign.toml`, as far as the first two hours need it. These facts add to 2.3 and 5.3:

| Fact | Kind | Holds while, or happens when |
|---|---|---|
| `engine-known` | holds | the Record has a kept loss of an engine of the player's, or three kept firings of the player's in which it came back whole |
| `rocket-seen` | holds | a design that can fly has been on the Bench in this campaign |
| `rocket-open` | holds | such a design is on the Bench now |
| `rocket-complete` | holds | `rocket-open`, nothing in it is missing, and no unit of it is ordered or built |
| `can-hand-over` | holds | a certified Procedure of the agency's is due, because a vehicle that is ordered waits for that unit's test or because the player has booked it. It would run inside its Envelope, and hasn't been handed over |
| `runs-alone` | holds | a run that was handed over is under way, from the beginning of its count to its end |
| `atlas-new` | holds | the Atlas has a row that a flight of the player's has measured, and the player hasn't opened it |
| `study-offered` | holds | the Record has just fulfilled what a Study asks for (CAM 1.3), and it hasn't been started |
| `study-new` | holds | a Study has ended, and what it opened hasn't been looked at on the Bench |
| `flown-kept` | holds | the Record has a kept flight of the player's that came to its end |
| `instrument-set` | act | the player picks what rides in the nose |
| `vehicle-ordered` | act | "To the pad" on the Bench: the design is ordered, built and set on its pad by the crew |
| `study-started` | act | the Commit that starts a Study, at the Manifest |
| `replay-kept` | act | a replay is saved as a clip or shared |
| `handed-over {procedure}` | act | the hand-over is signed. With whether the player had changed its text |
| `atlas-opened`, `study-opened` | act | that page, or that family on the Bench, is opened |
| `own-flown` | happens | a vehicle with a block of the player's own in it leaves the ground |

```toml
# The guided steps of the first two hours of a campaign. They join the list.

[[step]]
id = "higher"
when = ["no-test", "flown-kept", "not result-unseen", "not loss-waits", "not runs-alone", "not at-bench"]
until = ["own-flown"]
leads = "bench"
words = "It went {peak} high, and its design is open. What would take one higher?"
asked = "Any design can be flown. Its Margin Sheet says beforehand which limit is the closest."

[[step]]
id = "watch"
before = "air"
when = ["at-flight-desk", "firing"]
until = ["outside"]
leads = "outside"
words = "Step out and watch it leave: {step-out}. The Console goes on, and its strips keep it all."

[[step]]
id = "sign"
before = "invitation"
when = ["at-manifest", "can-hand-over"]
until = ["handed-over"]
at = "manifest.hand-over"
words = "Give it a day and hand it over. You are alerted if its trace leaves the band."

[[step]]
id = "hand-over"
when = ["no-test", "can-hand-over", "not loss-waits"]
until = ["handed-over"]
leads = "manifest"
words = "{due} is due. Its certified Procedure can run without you."

[[step]]
id = "to-the-pad"
when = ["no-test", "rocket-ready", "not at-flight"]
until = ["at-flight-desk"]
leads = "flight-desk"
words = "Your rocket is on its pad. Go to its Console: the count of the launch starts there."

[[step]]
id = "rocket"
when = ["no-test", "engine-known", "not rocket-seen", "not loss-waits"]
until = ["rocket-open"]
leads = "bench"
words = "A rocket for this engine is drawn at the Bench. Open it: its Line says how high it goes."

[[step]]
id = "instrument"
when = ["at-bench", "rocket-open"]
until = ["instrument-set", "lifted-off"]
at = "bench.instrument"
words = "One choice is open: what rides in its nose. Each measures something nobody knows yet."

[[step]]
id = "order"
when = ["at-bench", "rocket-complete"]
until = ["vehicle-ordered"]
at = "bench.to-the-pad"
words = "Nothing is missing. \"To the pad\" orders it built, and the sheet says by what day."

[[step]]
id = "came-back"
when = ["atlas-new"]
until = ["atlas-opened"]
leads = "record"
words = "The rocket measured what nobody had measured. Open the Atlas: it is in the Record."

[[step]]
id = "study-offer"
when = ["no-test", "study-offered", "not at-bench"]
until = ["study-started"]
leads = "manifest"
words = "Your flight opens a Study: \"{study}\". The Manifest says how long it takes."

[[step]]
id = "study"
when = ["study-new", "no-test"]
until = ["study-opened"]
leads = "bench"
words = "A Study has ended. \"{study}\" is open at the Bench: see what it brings."

[[term]]
name = "Article"
when = ["at-bench", "rocket-open"]
words = "An Article: anything engineered, made of other Articles. Here, engine, tanks and a nose."

[[term]]
name = "reference vehicle"
with = ["rocket"]
words = "A reference vehicle: a finished design from the library. You may fly it or alter it."

[[term]]
name = "certified"
with = ["hand-over"]
words = "Certified: it has been shown to go as its band said. So it may run without you there."

[[term]]
name = "Manifest"
with = ["sign"]
words = "The Manifest: the place that says what runs when, and what the program is there to find."

[[term]]
name = "hand-over"
with = ["sign"]
words = "The hand-over: a certified Procedure begins to run on the program's word, not on yours."

[[term]]
name = "delegated flight"
when = ["at-manifest"]
words = "A delegated flight: one that leaves without your Commit, inside what has been shown."

[[term]]
name = "Atlas"
with = ["came-back"]
words = "The Atlas: what the agency knows about the worlds, the Sun and the weather."

[[term]]
name = "Study"
with = ["study-offer", "study"]
words = "A Study: workforce time spent to open a new kind of part. It ends with something to draw."

[[term]]
name = "first"
when = ["at-flight", "start-in-view", "flown-kept"]
words = "A first: a flight that nothing certified covers. It leaves only on your own Commit."

[[term]]
name = "era"
when = ["at-manifest"]
words = "An era: a stage of the program with one question. This one stands at the head of the page."
```

| Name in braces | Filled with |
|---|---|
| `{peak}` | After a flight: the highest point it reached, in whole kilometers |
| `{study}` | The name of what the Study opens |
| `{due}` | What is due, by its name: "The first firing of engine 5", "The next flight of the sounding rocket", "The ascent of Vehicle 3" |

- **`higher` is the second open question of the game,** made like the invitation (2.9): one fact, one question, no act and no value. It stands at the very end of the list and goes when a vehicle with a block of the player's own has flown.
- **`rocket` waits for `engine-known`,** so the invitation has its time first. Somebody who doesn't want to break anything is asked no more after three good firings.
- **`sign` and `hand-over` stand before `rocket`,** so a director who stays with the Procedure and books a test themselves sees them first. For everybody else nothing is due until the rocket has been ordered and waits for its engine.
- **`hand-over` says what is so,** and not that it would be good. Whether handing over feels like a promotion is what Gate 3 asks (production plan, section 6), and a line that praises it would spoil the answer.
- **The names for the brackets** are those of 4.3 and 5.5, and `bench.instrument`, `bench.to-the-pad` and `manifest.hand-over`. "To the pad" stands beside "To the stand" (BEN 2.1) and does the same for a vehicle.
- **The era's question** stands at the head of the Manifest from its first opening. It needs no step, only the sentence for "era".

## 7.5 What a step may not say from here on

The four rules of 3.1 were made for Gate 1. What the later milestones ask of players spoils as easily:

| What is asked (production plan, section 6) | So no step |
|---|---|
| Seat: a newcomer explains a mistake they made | names a mistake, or says after a flight what would have been better |
| Handover: players leave the unattended flight alone, and describe the hand-over as a reward when asked an open question | says that they may leave it, that they can look, that anything is running, or that a hand-over is a step up |
| Orbit: players choose to go on when told that they may stop | says what comes next at the end of the second hour, or promises anything |
| Orbit: they explain why going up isn't enough | is still on the screen when they are asked. `back-in` (5.4) says it once, on another day, and 8.2 lets them see it |
| Docking: they explain why pushing straight at the target misses it | says so in words before they have missed it once (8.5) |

- **The words of rule 2** (3.1) that name values and parts of the Stand hold for every row of every file. A row for the Bench may say "design".
- **Rule 3 holds everywhere:** no judgment, no praise, no hurry.

## 7.6 A player who comes back

Somebody opens the game after three weeks. They have forgotten which rocket is on which pad, what they wanted, and perhaps how the stick works. The game knows all of the first, some of the second and none of the third.

**The panel "Where you are"** comes with "Go on". It lies over the place in which the player stopped, with the clock standing, and is closed by one act. From top to bottom:

| Part | What it says | Rows |
|---|---|---|
| The date and the place | "14 March 1954. At the Bench." | 1 |
| Needs you | The open alerts, the soonest first, each with "Go there" (interface direction, 6.1). With none: "Nothing needs you before 2 April." | up to 3 |
| Runs | What is under way without the player, by its next moment: "Firing 31, handed over, 16 March" | up to 3 |
| Last time | The last entries of the Chronicle from the last sitting, one fact a line | up to 3 |
| You were at | What was open and not finished: a draft with its difference, a page with its trace half open, a count | up to 2 |
| Again | The last things that the player has flown by hand, each with one act: "Fly the entry in the Simulator" | up to 3 |
| The clock | "The clock stands. It runs when you start it." With the control beside it | 1 |

- **It says only what the game knows and shows elsewhere.** No advice, no "welcome back", no word about how long they were away.
- **It comes each time a campaign is opened,** after a day as after a year, because the game can't know what somebody remembers. A setting leaves it out.
- **The clock doesn't start** until the player starts it. If the game was left in the middle of a flight, that is where it stands, and "Runs" begins with it: "Your flight, 2:14 after the liftoff. The Copilot has all six axes."
- **Rows that have ended don't come back by themselves.** Three things bring teaching back, and the panel names none of them: Ask on any word or control gives its sentence, each idea of 8.6 has "Show its steps again", and "Show all steps again" is in the settings (2.2).
- **`clock` and `flight-clock`** hold after opening a campaign too (2.3), so at a Console and in a seat the line says it as well.

## 7.7 A second campaign

It begins like the first: the same night, the same stand, the same engine with its Line (CAM 1.5). The steps that have ended don't show (2.2). So whoever did them all once sees an empty line and does as they like, from the first second.

- **What is kept with the player:** ended rows, sentences that were given, passed Checkrides, whether an orbit has been shown (`shown-once`, 8.2), the wording, "Who flies at first", "No hints", keys and all settings of comfort. **What is kept with the campaign:** everything else.
- **The invitation has ended too,** once an engine was broken in any campaign. The second question, `higher`, ends in the same way.
- **What is new isn't said.** A new campaign has a new seed: the designs differ from their calculation in another way, and so do the units, the people and the weather (GDD 5.6). The bands show it, as they always have. What the player learned about the supplied engine is true of that one and not of this one, and the first firing past an old limit shows that better than a sentence.
- **The start screen** has the Rules of the last campaign ready behind "Choose first", and one line: "Steps show only what is new to you. Show all again." With the control behind the last three words.
- **Somebody else at the same computer** uses that control. Whoever wants to keep two people's settings apart uses two accounts of the computer. The game has no profiles, unless the store brings them (first figure, 4.8).
- **Whoever wants to skip an era** starts from a reference bookmark (GDD 6.9). Rows of the skipped era that never showed come when they fit, because their facts are the same everywhere. The Checkrides (8.6) are the short way to be rid of them.
- **With all rows ended and "Permanence" on,** nothing here is different. No Rule changes what is taught.
