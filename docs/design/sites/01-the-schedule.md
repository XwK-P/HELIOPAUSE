# 1. The schedule

What stands on the Manifest, what it says, and when each thing on it happens. `handover/schedule` builds the first form of it, with two lines. `orbit/workforce`, the first two hours and release 1 add rows and never change these rules.

The words for who may start a flight are those of the Procedures document, sections 11.5 to 11.10. This document takes them over and has no others.

## 1.1 What the Manifest is in the Handover

A chart of time with a row for each Site that has something to do, and the dates on it. The game design asks for "a two-line schedule" (GDD 12.4). The two lines are two lines of work:

| Line | What is on it | Where it is drawn |
|---|---|---|
| **The flights** | The one that the player starts, and behind it the one that leaves without them | The row of the pad |
| **The player's own work** | The engine they have ordered, and its first firing | The row of the assembly building while it is built, then that of the stand |

So there are up to three rows for two lines, because the engine moves from one Site to the next. A row that has nothing booked isn't drawn. In the first two hours of a campaign all three have something: that is the Manifest "three lines long" of CAM 2.5.

- **It appears at the first hand-over** (GDD 6.2), and from then on its place stands in the frame like the others. What was ordered before is on it from the start. Until then each entry stands on the Bench, under the design of its engine or its vehicle, with its name, its line and the controls of 1.6. There the first flight is started, there "Use the new one" is pressed, and there "Go there" leads from the clock.
- **It opens with the era's question at its head:** "Can we get up, and get back?" (CAM 2.5).
- **Nothing has to be done here.** A player who only starts what is theirs and uses Run Ahead never needs this place. Whoever wants to know why a date is what it is finds the answer here.

## 1.2 What an entry holds

**An entry is one decision:** what is to be done, with which units, where and when. It can be carried out once or many times, so fifty flights can be one entry. Each time is a **test**, a flight or a firing, with a row of its own in the Record (REC 1.3). A count that ends in a no go has such a row too, and so has a shutdown on the pad. But the entry isn't carried out by them and stays open (1.12). **A no go** in this document is every count that ends before the engine is ordered to start: the go gate says no or runs out of time, the text gives up by itself, as with "The tanks don't fill" (PAC 8.3), or somebody presses "Stop the test".

| Field | What it holds | Default | Changed by the player |
|---|---|---|---|
| `id` | A number that counts up and is never used twice | the next | never |
| `kind` | `build`, `firing`, `flight`, or `job` for what the player orders for one unit: `fit_sensor`, `teardown`, `overhaul`, `refit` (BEN 10.3, 10.4). From the campaign on also `study` (7.4) and `site` (8.10) | | never |
| `site`, `work` | The Site, and there the pad or the stand. From the campaign on also "any" that bears it (5.4) | the one from which it was ordered | for a firing or a flight that hasn't begun, to another that bears it |
| `text` | The Procedure with its version, and the values of its plan | the text last used for this block | the values, and the version with "Use the new one" (PAC 11.8) |
| `units` | Either named units, one for each test, or "each new unit of this block" | named, by the order | yes |
| `block` | The block of the article or the vehicle | that of the units | only with the units. The questions of PAC 11.6 are then asked again |
| `aboard` | For a flight, who is in which seat, or nobody | nobody | until its count begins. The questions of PAC 11.6 are then asked again |
| `starts` | `player` or `program` | `player` | with "Hand it over" and "Take it back" (PAC 11.5) |
| `from`, `until` | The first and the last moment for a liftoff or for a fire. Either may be empty | both empty: as soon as it can be, for as long as it takes | yes |
| `hours` | For a flight, the hours of the day between which it may lift off, by the mean Sun at the Site | 08:00 to 16:00 (F) | yes |
| `times` | `once`, or a number, or `each` with "each new unit" | `once` | yes |
| `gap` | The least time from one start of this entry to its next | 0 | yes, with `times` over 1 |
| `tell` | Whether the clock stops when it begins (2.4) | no | yes |
| `place` | Its place in the line of its Site (1.9) | the last | yes |
| `started` | What the player's own starting Commit has fixed, once it is given (1.4): the plan, the hour, and how they want to be there (PAC 11.10) | empty | by the Commit |

These are what the World keeps. What follows from them isn't kept but worked out each time: its word (1.5), its line (1.6), its dates (1.7).

**In the Handover** four of them can be changed: the three that PAC 11.5 names, what (`text`), for which units (`units`) and when (`from`, `until`, `hours`), and besides who is aboard (`aboard`). Of `place` there is only "Let it go first" (1.9). `times` and `gap` have no control yet, and hold what the default says. All fields are in the data from the start.

**What `units` means:**

- **One unit belongs to one flight.** An order that names a unit of another open flight is refused: "Unit 3 already belongs to First hop 3." The same unit may stand in a firing before its flight.
- **A unit is there for a flight** when it has been built, and when no firing that names it is still to come. So a flight waits for the acceptance firing of its engine, and if the player strikes that firing, it doesn't.
- **Who is aboard** is chosen at "To the pad". It holds for each test of the entry. An entry for "each new unit" has nobody aboard, until the document on the crew says how crews take turns: nobody is sent off in a vehicle that isn't built yet.
- **For a firing** `units` and "each new unit" are about the engine. The tanks are whichever stand on the stand, and without any it waits with row 9 of 1.6.

**A repair is no entry.** `repair`, `rebuild`, `restore` and all other jobs that a test brings with it belong to the entry of that test, and are drawn with it. So does the `refit` after a firing. Only one that the player orders for a unit in the assembly building is a `job`.

## 1.3 How an entry comes about

| What the player does | Where | A Commit? | What is booked |
|---|---|---|---|
| Orders a unit | Bench | yes (BEN 1.9) | A `build`. For a vehicle one `build` for each part |
| Starts a count on a stand | Stand, or its entry | yes (PAC 3.2) | A `firing`, started. If one stood on the Manifest for these units already, it is that one |
| "To the pad" | Bench | yes | For each part without a unit a `build`. For each engine that hasn't fired its acceptance firing, unless an entry for each new unit will do it. Behind them the `flight`, with who is aboard |
| "Hand it over" on an entry | Manifest, Bench | yes, without a guard, because it can be taken back (PAC 11.5) | Nothing. The entry gets `starts = program` |
| "Hand it over" under a verdict | Stand, Bench | the same | The next entry in line that waits for this text gets `starts = program`, and keeps its units. If none waits, one is made, for each new unit of this block |
| "Another" on an entry that has ended | Manifest | only if a unit has to be built | The same once more, with the next unit |
| Orders `teardown`, `overhaul`, `refit` or a sensor | Bench | as BEN has it | A `job` |

- **"To the pad"** asks for one Commit for all of it, and its bill has every hour. The acceptance firings go to the smallest stand that bears the engine. The player may strike them (1.11), and then flies an engine that nobody has fired.
- **One hand-over is for one entry.** If three wait for the same text, the other two have "Hand it over" beside their own names.
- **The program books nothing by itself,** and it never starts what isn't certified (PAC 11.10).
- **An engine's acceptance firing** is `base.static-fire` with 5 s in the plan (PAC 11.5). The player's own firings have certified that text, so it can be handed over from the second engine on.

## 1.4 The states

| State | From | To |
|---|---|---|
| `waiting` | It is booked | Its first job begins |
| `getting ready` | Then | The last job before the count is done. On a stand the count is the last job (BEN 5.7), so what follows is the fire |
| `ready` | Then, for a flight. For a firing only if it is held by then | The count begins. A firing's fire begins |
| `under way` | The run's first statement | The test has ended (REC 1.2) |
| `ended` | Then | It stays so. The jobs behind it run on, and it lets its Site go when the last of them is done |
| `struck` | The player has struck it (1.11) | |

`held` isn't a state but lies over `waiting`, `getting ready` and `ready`: it could go on, and doesn't (1.6). A crew that is at work on it finishes its jobs. A firing then stands at the end of its count, and the stand is taken until the player has decided. That is an alert, as on a pad (1.10).

**Where a stand and a pad differ:**

| | On a stand | On a pad |
|---|---|---|
| What the starting Commit does | It books `mount`, `check_out`, `load` and `count` behind what the crew still has to do, and the fire follows by itself up to the first gate | It sets the hour of the count. `mount`, `check_out` and `load` were done before |
| What begins the jobs | The starting Commit, the player's or the program's. Until the first of them begins the entry is `waiting`, and the player can leave it without cost (PAC 4.4) | "To the pad" was the word for it. They begin by themselves when it is the entry's turn |
| When the count of the player's own test begins | As soon as its turn comes | At the first moment that `hours` allows, or at once if the player says "Now". The panel has both, with the time: "Count from 12:52 UTC, liftoff at 13:22" |
| Until when "Take it back" can be pressed | Until the program has begun `mount` or `check_out` | Until the count begins |
| How long the thing stands there | Only for its own test | A finished vehicle may stand on its pad and wait for its day |

**A `job` and a `build`** have only `waiting`, `under way` and `ended`.

**An entry with several tests** goes back to `waiting` when one has ended and another is to come. It says so (1.6).

**From release 1 on several tests of one entry go on at once,** because a flight can last longer than the `gap` to the next, and so can the work before it:

- **The next one goes into line when the first job of the one before it begins.** So several can be got ready at a time, each on a place of its own (5.4). On one pad nothing changes, for the next has to wait until it is free.
- **Each has a line of its own,** and the state of the entry is that of the one that leaves next. If the entry is held, all of them wait that haven't left.
- **None leaves before the one ahead of it,** which 1.10 makes sure of by the way in which it counts the `gap`.

So a route is one entry, and only its first test at the Site counts for the line there.

## 1.5 Its word

A `firing` or a `flight` has one word, which says who has to start it. The words are those of PAC 11.1:

| Word | When | Drawn |
|---|---|---|
| **First** | One of the first two questions of PAC 11.6 has the answer no | outlined |
| **Waiver** | It is handed over, and the third question has the answer no | hatched |
| **Delegated** | It is handed over, and all three have the answer yes | filled |
| none | The first two have the answer yes, and it isn't handed over | no sign |

- **"Certified" belongs to the text** and stands beside its name (PAC 11.1), on every entry whose first question has the answer yes. An entry without a word is one of these: the player may start it themselves, or press "Hand it over", which stands there.
- **When the questions are asked** is in PAC 11.6. Between those moments the word stands still.
- **Waivers can be signed from release 1 on.** Until then an entry that would need one is a first, and waits for the player (PAC 11.7): they Commit it themselves, change the plan, or strike it.
- **A `build` and a `job` have no word.** Nobody can fly them.

## 1.6 Its line

Under its name an entry has one line. It is the first of this table that is true. In braces is what the program fills in.

| # | State | When | Words | Control on the line |
|---|---|---|---|---|
| 1 | not yet `under way` | `held`: handed over, not started by the player, and the first question has the answer no | "Held: {text} has to be flown first." | "Start it" or "Take it back", see below |
| 2 | | `held`: the same with the second | "Held: {line of the Margin Sheet} would be {amount} short in the worst case." (PAC 11.6) | the same, and "Look" at the Margin Sheet |
| 3 | | `held`: the same with the third, before release 1 | "Held: {sentence of REC 8.3}" | the same |
| 4 | | `held`: its window is over, or can't be met any more | "Held: its window ended on {date}." or "Held: it can leave on {date}, and the window ends on {date}." | "Move the window" |
| 5 | | `held`: a named unit is lost or scrapped | "Held: {unit} was lost on {date}." | "Take {next unit}", or "Order one" |
| 6 | | `held`: a no go or a shutdown (1.12) | "Held: three counts have ended in a no go." On a stand: "Held: {test} ended in a no go." If somebody stopped it: "Held: the count of {test} was stopped." After a shutdown: "Held: {test} shut its engine down on the pad." | "Go on", "Its page" |
| 7 | `waiting` | A unit isn't there, and is being built or tested | "Waits for {unit}. It comes on {date}." Of several the last | "Go there" |
| 8 | | A unit isn't there, because its firing waits for the player | "Waits for {unit}. {test} waits for you." | "Go there" |
| 9 | | A unit isn't there, and nothing makes one | "Waits for {unit}. Nobody is building it." | "Order one" |
| 10 | | "Each new unit", and none is booked | "Waits for the next unit of block {n}. Done {k} times." | none |
| 11 | | A result at this Site isn't kept yet | "{test} waits for your choice." (PAC 3.2) | "Go there" |
| 12 | | `from` or `gap` | "Not before {date}." | none |
| 13 | | One with a date is ahead of it, and by 1.9 it can't go first | "Waits its turn. It would make {entry} {n} days later." Of several the one that would lose most. If none would: "Waits its turn behind {entry}." | "Let it go first" |
| 14 | | What has the {pad} is held there, so nobody knows until when (1.10) | "Waits for {entry}, which is held on the {pad}." | "Go there" |
| 15 | | Another has the Site or comes before it, its own last test still has it, or the stand was let go within the last minute (1.9) | "Waits for the {pad} until {date}." If the player has started it: "Started. Waits for the stand until {date}." | On a stand "Start it", if it is the player's and not started |
| 16 | | `starts` is `player`, and nothing of the above | "Ready to start. Waits for you." | "Start it" |
| 17 | `getting ready` | | "The crew {doing}. {Ready, Fires} on {date}." | none |
| 18 | `ready` | `starts` is `player`, and it isn't started | "Ready since {date}. Waits for you." | "Start it" |
| 19 | | The player has started it | "Leaves on {date}, {time} UTC." | "Go there" |
| 20 | | `starts` is `program`, and no day has been outside yet | "Leaves on {date}, {time} UTC, when the weather allows." | "Take it back" |
| 21 | | A day was outside | "Waits for the weather. {sentence of REC 8.3} Next look at {time} UTC." | "Take it back" |
| 22 | `under way` | The player took it over | "Taken over by you." | "Go there" |
| 23 | | `starts` is `program`, no trouble | "On plan. {next event} at {time} UTC." (PAC 11.9). From release 1 on, for a far vehicle: "Last heard {age} ago." | "Look", "Take over" |
| 24 | | Trouble | the sentence of PAC 11.9 | "Go there", "Take over" |
| 25 | | The player started it and is at another place | "Runs since {time} UTC. {next event} at {time} UTC." With a gate that waits: "{gate} waits for you." | "Go there" |
| 26 | `ended` | | "{result} on {date}." Behind it, while jobs are open: "The {pad} is free on {date}." | "Its page" |
| 27 | `struck` | | "Struck on {date}." It is gone the next time the Manifest is opened | none |
| 28 | `build`, `job` | `waiting` | "Waits for the {crew}. {n} before it." | none |
| 29 | | `under way` | "Being built. Ready on {date}." or, for a job, "The fitters {doing}. Ready on {date}." | none |

- **Rows 1 to 25 are for a firing and a flight,** rows 28 and 29 for a build and a job, and the two between them for all.
- **What rows 1 to 3 offer.** On a stand "Start it". On a pad the same once the vehicle stands there ready, and before that "Take it back", because a held flight never gets onto its pad. What the player has started isn't held by a question any more.
- **"Start it"** isn't the Commit. It opens the panel of the starting Commit in the part under the chart (2.3).
- **{date} in row 15** is the day on which this entry's own first job begins by the forecast, not the day on which the one before it is done.
- **{doing}** is the job that runs: `mount` "sets it on the {pad}", `check_out` "checks it out", `load` "fills the stores", `count` "counts", `make_safe` "makes it safe", `read_data` "reads the data", `inspect` "inspects it", `refit` "puts in what has to be new".
- **{result}** has the words of the row in the Record (PAC 3.8). A flight that did what its text says: "Down, on plan". A loss has the first line of its page: "Lost: the pump burst".
- **{next event}** is "Liftoff", then "Down", or for a firing "Fire", then "Stop", at the times of the plan. After the liftoff or the start of the engine they count from the real one, and they stay those of the plan until the end is reported. The core has worked the flight out ahead by then (technical design 02, 12), and a time that knew better would give away how it ends.
- **Times** are in UTC. A date alone means a day in UTC. A moment less than 48 hours away has its time too.
- **A second line** stands under it when a date has moved (1.8), until the player leaves the Manifest.
- **A vehicle that is being built** has a `build` for each part. The line of its flight is row 7, with the part that comes last.
- **A number that shrinks isn't shown.** "In 26 days" would change all the time and say no more than the date. Only the clock's own control counts down (IFC 6.2).

## 1.7 Where its dates come from

**The core works out the dates by playing its own rules ahead,** on a copy of the agency's state, without any physics. So the Manifest never says a date that the game wouldn't keep, and nothing else in the program may work out a date by itself. It takes for granted:

| | The forecast takes it that |
|---|---|
| 1 | Each job takes its hours divided by the crew's hours in a day, and not less than its shortest time. **No job is ever longer or shorter by chance** |
| 2 | Each unit is there on the day on which its last job ends |
| 3 | Each test does what its plan says, and nothing breaks |
| 4 | Each result is kept at the moment at which its test ends |
| 5 | The player starts what waits for them at the first moment at which it can be started |
| 6 | The weather allows a flight on the first day (early), or on the n-th (late) |
| 7 | Nothing is booked, moved or struck |

**Two dates for a flight that waits for weather.** The forecast is played twice. In the first, each flight that the program starts leaves on its first day. In the second it leaves on its n-th, with

```
n = ⌈ ln 0.1 / ln(1 − s) ⌉
```

where `s` is the share of days on which the Site's climate for that month lies inside the Envelope. So nine flights in ten leave between the two. Where no climate is known, `s` is 0.7 (F) and `n` is 2. Everything behind such a flight inherits its two dates. Our script plays it 200 times with days drawn by chance, and 91% leave inside.

- **A date is shown with its band** if the two differ by a day or more: "26 to 27 April". Otherwise the first is shown. The chart follows the same rule (2.2).
- **What the band leaves out** is a loss, a player who waits, a no go, or a count that takes longer. The Manifest says so once, where the marks are explained: "If nothing breaks and nobody waits."
- **Moments are whole minutes of UTC.** A job that ends between two ends at the later one.
- **A firing or a flight takes what its plan says,** from the first statement to the end, with the filling. The run itself is physics and ends some seconds or minutes beside it. What follows is then counted from the real end.
- **When it is played:** at each Command that touches a Site, at the end of each test, when a result is kept, when the program has looked at the weather, when a question of PAC 11.6 has another answer, at the last call of a window (1.10), and when somebody looks at the Manifest. It isn't kept in the World and changes no hash (RUN-21). Only the hold of rule 4 in 1.10 comes from it.

**The day and hour of a liftoff.** A flight lifts off inside `hours`, 08:00 to 16:00 by the mean Sun at the Site, which is UTC plus the longitude at 15 degrees to the hour, to the nearest minute. So it leaves by daylight, and the ship finds the capsule before dark.

- **The program aims at a full hour** of `hours`: 08:00, 09:00 and so on, or the first moment of the window if there is one. It takes the first that leaves time for the count, and at each it asks once whether the day is inside (1.12).
- **It begins the count so early** that the liftoff comes at that moment. How long the count takes is what its plan says, 30 minutes for `base.first-hop` with full tanks (F): 5 for the gyros (BEN 8.2), 21 for 12,550 kg of oxygen at 10 kg/s, and the rest rounded up. If the count is done sooner, the program gives its go no sooner than the planned liftoff asks. So nothing leaves before its hour.
- **A player's own flight** does the same, unless they say "Now" (1.4). The forecast takes it that they don't.

## 1.8 What moves a date

A date moves only because one of the seven things of 1.7 wasn't so. Nothing else can move it, and that is the rule that a test holds against it (SIT-04). The entry then says by how much and why, on its second line: "{n} days later: {cause}." or "{n} days earlier: {cause}."

| Cause | What wasn't so | Words of {cause} |
|---|---|---|
| `weather` | 6 | "no day inside until {date}" |
| `no_go` | 3 | "{test} didn't go. {its gate}", or in place of the gate the words with which its text gave up. After a shutdown on the pad: "{test} shut its engine down on the pad" |
| `slow` | 3 | "{test} took {time} longer than planned" |
| `loss` | 3 | "the {pad} is repaired after {test}" |
| `unit` | 2, 3 | "{unit} was lost", or "{unit} comes later", with the cause of that behind it |
| `inspection` | 3 | "the inspection of {test} found something" |
| `player` | 4, 5 | "{test} waited for you" |
| `order` | 7 | "you put {entry} ahead of it", "you started {entry}", "you struck {entry}", "you changed its window" |
| `design` | 1 | "{entry} takes {n} hours more", after another version, another plan or a new sensor |
| `crew` | 1 | Everybody works faster or slower, because the agency has more or fewer people or shares them with a new Site. The words are in 5.3 |
| `question` | 3 | "{entry} is held" |

- **How the cause is found.** The core plays the forecast before and after the thing that happened. What differs by an hour or more is moved by it. So no cause is ever guessed.
- **A player who waits** is no thing that happens at a moment. While they wait, the dates behind move along with the clock. The wait is closed as one cause when the entry begins, or when the player opens the Manifest, whichever comes first.
- **What is kept for it** is a list beside the World, like a draft: for each move the entry, the cause, the test or entry that it names, and by how much. It is emptied when the player leaves the Manifest.
- **Several since the player last looked:** the line has the one that moved it most, and "and {k} more". One action opens all of them, in their order.
- **After going back** to an earlier gate (GDD 5.9) or loading a save the list is empty and nothing is compared. The whole campaign is another one then.
- **A date that moves stops nothing.** Only when it makes a window impossible is the entry held (row 4 of 1.6), which raises an alert once.

## 1.9 Who comes first

Each pad, each stand and the assembly building has a line, in the order in which the tests were booked. The player can change the order. Three rules say whose turn it is:

1. **Whoever goes ahead may cost those before them three days at most (F).** The first in line that can begin, begins. One behind it may go first only if its Site is free again no later than three days after the date from which the one ahead could begin. That counts its jobs, its count, its test and the jobs behind it, and for a flight that waits for weather the late date. If the one ahead has a window that ends, the three days are none.
2. **What the player starts comes first.** A starting Commit on a stand goes in front of everything that hasn't begun. If the crew is at work on a test that the program started, it waits for that one alone (PAC 3.2).
3. **What has begun is finished.** The crew leaves no job half done, and nothing pushes a test off its stand.

- **The date from which one ahead could begin** is the later of two: the day on which its unit is there, and its `from` less the days that it needs before. For the unit nothing else is counted that waits in line somewhere before it. So the date is the earliest that is possible, and never too late.
- **No date, and so no objection,** has an entry that is held, one that waits for a unit that nobody builds, and one that waits for the player's Commit, its own or that of the firing before it. Everybody may pass these. So nothing stands still because the player is somewhere else.
- **On a pad only a flight that the program starts** may go ahead of one that has a date. Nobody knows when the player will come to start theirs. A flight of their own waits behind it, also if it would cost it nothing, and its line has "Let it go first".
- **`from` in the line.** The crew begins so early that a flight stands ready a day before its `from` (F). A firing begins so that its fire comes at `from`. Until then the Site is free for others.
- **"Let it go first"** on row 13 of 1.6 moves the entry in front of the one that it would delay, and says before what it costs: "First hop 3 leaves on 14 May instead of 26 April."
- **The program begins a firing** when the last result there is kept, and no sooner than one minute after the stand was let go. The clock has stopped then if a firing of the player's can begin (2.4). So whoever wants to come first can always do it.
- **One count of the player's can wait** on a stand, not two (BEN 5.7). Of entries that were handed over any number can.
- **A firing of the player's in the forecast** keeps its place in line and begins when its turn comes. The dates don't count on a Commit that would push others back.
- **The assembly building** builds one unit at a time. The parts of a vehicle are built in the order in which its sheet lists them, engine first.

Our script draws 200 schedules by chance. In 123 of them somebody goes first, and in none of 784 places is anybody more than 1.3 days later for it.

## 1.10 When a unit is late, and when one is lost

PAC 13.10 asks what an entry does that was handed over and whose unit is late.

1. **It keeps its word and its place in line,** and its line says what it waits for and until when (row 7).
2. **Its dates move,** with the cause of the unit's own delay: "9 days later: Engine 9 comes later, because the stand is repaired after Firing 11."
3. **Others may use the time,** by rule 1 of 1.9.
4. **If its window can't be met any more,** it is held at once and not on the last day. So the player has all the time there is to move the window.
5. **If the unit is lost,** an entry for named units is held. One for "each new unit" goes on with the next. On a pad the lost one is taken down first (3.4).
6. **It never takes another unit by itself,** for whoever named one meant that one.

**How rule 4 is worked out.** After each of the moments of 1.7 but the last, the core looks at the first dates. Of the entries that can't leave inside their window it holds the one whose window ends first, and plays the forecast again without it, until none is left. Before each time it lets go of those that it held for this reason alone. So an entry comes free by itself when time has been won back. Looking at the Manifest never does this, because looking changes nothing.

- **While the player waits, time runs out for those behind them,** and nothing happens at which the core would look. So it works out one moment more, the last call: the first minute at which one more entry can't leave inside its window if the player has started nothing until then. It plays the forecast with the player idle until some minute, and finds the last call by halving the time between now and the end of the last window. At that minute it looks again.
- **Behind an entry that is held on its pad or stand** nobody has a date (row 14 of 1.6). A window there holds its entry only when it is out of reach whatever happens: when it couldn't leave inside even if the place were free this minute. That moment is a last call too.

**A flight that waits on its pad** when its day is outside stays there. It asks again for each full hour of its `hours`, and leaves at the first that lies inside. It needs no new `check_out`, however long it stands (4.4). If it is held there, for whatever reason, the pad is taken until the player has decided. That is an alert, and it stops the clock (2.6).

**Between two tests of one entry** `gap` counts from the last real start, not from the planned one. So a series that is late stays late by that much and never catches up with two flights at once. If a window of the sky was missed, it takes the next. From release 1 on the next test is in line before the one ahead of it has left (1.4). Until that one has left, `gap` counts from its planned start, and moves with it. This is what a route needs of the schedule.

## 1.11 Changing, moving and striking

| Act | Until when | What it does |
|---|---|---|
| "Hand it over", "Take it back" | Until the program's Commit (1.4) | Sets `starts`. No job is undone: a vehicle on its pad stays there |
| Change units, who is aboard, window, hours, values of the plan | Until its first job begins. For a flight all but the units until its count begins. Not after a starting Commit of the player's, which fixes them (PAC 3.2) | The questions of PAC 11.6 are asked again |
| "Use the new one" | The same | The new version. If its loads differ, `load` is booked once more |
| Move it in line | Until its first job begins | 1.9. Only among those that haven't begun |
| "Strike it" | At any time but `under way` | See below |
| "Go on" | While it is held by row 5 or 6 | The entry isn't held any more. With row 5 it takes the unit that was chosen. The counting of no goes begins anew |
| "Another" | When it has ended | 1.3 |

**Of these only "Hand it over" is a Commit,** beside the starting ones, and each shows the new dates of everything it moves before it is let go. While the player drags a mark or turns a value, the chart draws the forecast that would result, in outline over the one that holds.

**Striking an entry:**

- **Before its first job** it costs nothing.
- **While the crew is getting it ready** the job that runs is finished, and the rest falls away. Hours that were worked are gone, like all time (GDD 7.4). On a stand that is all (PAC 4.4). A vehicle that stands on the pad, whole or half, is taken down with the job `clear` (3.2), and its units go back to the assembly building.
- **A `build` that runs** can be struck too. The unit is scrapped, and its hours are gone. The control says how many: "1,900 hours of work are lost."
- **A flight behind a struck `build`** waits with row 9 of 1.6 if the build hadn't begun. If it had, its unit is scrapped, and row 5 holds the flight.

What is `under way` isn't struck but ended, at its place, by the ways of PAC 4.4.

## 1.12 When it doesn't leave

| | A day outside | A no go | A shutdown on the pad |
|---|---|---|---|
| What it is | The forecast for the hour of the liftoff isn't inside the Envelope | The count ends before the engine is ordered to start: the go gate says no or runs out of time, the text gives up, or somebody stops it (1.2) | The engine was ordered to start, and the vehicle didn't leave |
| When | Before the count, so nothing is in the tanks | With tanks that are full, or on the way there. The jobs are the same | With full tanks, and the engine has run |
| What it costs | Some hours, or a day | On a pad the crew makes it safe and fills the stores again: 2 days (3.4). On a stand it only makes it safe, half a day, and lets the stand go (PAC 4.4) | 14.5 days (3.4) |
| What the program does | It looks again for the next full hour of `hours` | On a pad it begins a new count when the crew is done, at the first hour that lies inside. On a stand the entry is `waiting` again and held | The entry is held |
| What stops the clock | Nothing | The stop `no_go` (PAC 12.7), also if the text gives up by itself | The stop `failure` |
| How often | Until the window ends | After the third no go in a row the entry is held (F) | |

**Which wind counts** at which moment is in PAC 11.6. Before release 1 there is no forecast: the wind of the day itself stands for it, as the balloon measures it.

- **From release 1 on a waiver can end the waiting.** If the forecast has no day inside for the rest of the window, the program asks for one, at the latest 24 hours before the window ends (PAC 11.6). The entry is held by its window only when nobody has signed. This adds a line for that case, and changes nothing in the rules above.
- **At the go the day is asked once more** (PAC 11.6). If the wind has risen past what is covered, the gate reads no go, and that is a no go like any other.
- **A no go for another reason than the weather,** such as a tank that doesn't fill, is treated alike. The three in a row are there for that case.
- **If somebody has stopped the count** of an entry that was handed over, the program doesn't begin another by itself. The entry is held at once, and "Go on" lets it.
- **On a stand one no go is enough.** The weather has no say there, so a reading was wrong, and the next count would find it again. "Go on" puts the entry back in its place in the line, with all jobs before the fire.
- **After a shutdown** the test is over and has its row. If its engine is whole, the vehicle stays on its pad, the engine has one start more, and the crew inspects it, puts in what has to be new and checks it out again (3.4). Meanwhile the entry is held, so that somebody looks at what stopped it. "Go on" lets the program try again. If the engine is lost, 3.4 says what comes next.
- **If the test was the player's own,** none of this holds it: the entry waits for them, as before. Only a lost unit does.
