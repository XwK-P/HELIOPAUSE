# 1. The schedule

What stands on the Manifest, what it says, and when each thing on it happens. `handover/schedule` builds the first form of it, with two lines. `orbit/workforce`, the first two hours and release 1 add rows and never change these rules.

The words for who may start a flight are those of the Procedures document, sections 11.5 to 11.10. This document takes them over and has no others.

## 1.1 What the Manifest is in the Handover

A chart of time with a row for each Site that has something to do, and the dates on it. Two rows fill up in the Handover:

| Row | What is on it |
|---|---|
| **The pad** | The flight that the player starts, and behind it the one that leaves without them |
| **The player's own work** | The engine they have ordered, on the row of the assembly building, and its first firing, on the row of the stand |

So "two lines" are the flight that needs nobody and the work that needs the player. A row that has nothing booked isn't drawn, so there are never more rows than Sites at work. In the first two hours of a campaign all three have something: that is the Manifest "three lines long" of CAM 2.5.

- **It opens with the era's question at its head:** "Can we get up, and get back?" (CAM 2.5).
- **It appears when the first entry is booked** that isn't the player's own test under way: the first hand-over, or the first order of a vehicle, whichever comes first. Before that the place stands in the frame like the others, and says "Nothing is booked."
- **Nothing has to be done here.** A player who only presses the starting Commit and Run Ahead never needs this place. Whoever wants to know why a date is what it is finds the answer here.

## 1.2 What an entry holds

**An entry is one decision:** what is to be done, with which units, where and when. It can be carried out once or many times, so fifty flights can be one entry. Each time is a **test**, a flight or a firing, with a row of its own in the Record (REC 1.3). A count that ends in a no go has such a row too, with the result 2, but the entry isn't carried out by it and stays open (1.12).

| Field | What it holds | Default | Changed by the player |
|---|---|---|---|
| `id` | A number that counts up and is never used twice | the next | never |
| `kind` | `build`, `firing`, `flight`, or `job` for what the player orders for one unit: `fit_sensor`, `teardown`, `overhaul` | | never |
| `site`, `work` | The Site, and there the pad or the stand | the one from which it was ordered | for a firing or a flight that hasn't begun, to another that bears it |
| `text` | The Procedure with its version, and the values of its plan | the text last used for this block | the values, and the version with "Use the new one" (PAC 11.8) |
| `block` | The block of the article or the vehicle | | never. A new block is a new entry |
| `units` | Either named units, or "each new unit of this block" | named, by the order | yes |
| `starts` | `player` or `program` | `player` | with "Hand it over" and "Take it back" (PAC 11.5) |
| `from`, `until` | The first and the last moment for a liftoff or for a fire. Either may be empty | both empty: as soon as it can be, for as long as it takes | yes |
| `hours` | For a flight, the hours of the day between which it may lift off, by the mean Sun at the Site | 08:00 to 16:00 (F) | yes |
| `times` | `once`, or a number, or `each` with "each new unit" | `once`. After a hand-over from the line under a verdict: `each` for a firing, `once` for a flight | yes |
| `gap` | The least time from one start of this entry to its next | 0 | yes, with `times` over 1 |
| `tell` | Whether the clock stops when it begins (2.5) | no | yes |
| `place` | Its place in the line of its Site (1.9) | the last | yes |

These are what the World keeps. What follows from them isn't kept but worked out each time: its word (1.5), its state (1.4), its dates (1.7).

**In the Handover** three of them can be changed, those that PAC 11.5 names: what (`text`), for which units (`units`), and when (`from`, `until`, `hours`). `times`, `gap` and `place` have no control there yet, and hold what the default says. All fields are in the data from the start.

**A repair is no entry.** `repair`, `rebuild`, `refit` and all other jobs that a test brings with it belong to the entry of that test, and are drawn with it.

## 1.3 How an entry comes about

| What the player does | Where | A Commit? | What is booked |
|---|---|---|---|
| Orders a unit | Bench | yes (BEN 1.9) | A `build` |
| Starts a count on a stand | Stand, or its entry | yes (PAC 3.2) | A `firing` that has begun. If it stood on the Manifest already, that entry begins |
| "To the pad" | Bench | yes | For each part without a unit a `build`. For each engine that hasn't fired its acceptance firing. Behind them the `flight` |
| "Hand it over" under a verdict | Stand, Bench | no (PAC 11.5) | The entry that waits for this text gets `starts = program`. If there is none, one is made |
| "Another" on an entry that has ended | Manifest | only if a unit has to be built | The same once more, with the next unit |
| Orders `teardown`, `overhaul` or a sensor | Bench | as BEN has it | A `job` |

- **"To the pad"** asks for one Commit for all of it, and its bill has every hour. The acceptance firings go to the smallest stand that bears the engine. The player may strike them (1.11), and then flies an engine that nobody has fired.
- **The program books nothing by itself,** and it never starts what isn't certified (PAC 11.10).
- **An engine's acceptance firing is a first** until its text is certified, like any other. From then on PAC 11.5 offers to hand it over.

## 1.4 The states

| State | From | To |
|---|---|---|
| `waiting` | It is booked | Its first job is booked with the crew |
| `getting ready` | Then | The last job before the count is done. On a stand the count is the last job (BEN 5.7), so what follows is the fire |
| `ready` | Then, only for a flight | The count begins |
| `under way` | The run's first statement | The test has ended (REC 1.2) |
| `ended` | Then | It stays so. The jobs behind it run on, and it lets its Site go when the last of them is done |
| `struck` | The player has struck it (1.11) | |

`held` isn't a state but lies over `waiting` and `ready`: the program could go on, and doesn't (1.6).

**Where a stand and a pad differ:**

| | On a stand | On a pad |
|---|---|---|
| What the starting Commit does | It begins the entry: `mount`, `check_out`, `load` and `count` are booked, and the fire follows by itself up to the first gate | It begins the count. `mount`, `check_out` and `load` were done before |
| What begins the jobs | The starting Commit, the player's or the program's | "To the pad" was the word for it. They begin by themselves when it is the entry's turn |
| Until when "Take it back" can be pressed | Until the program has booked `mount` or `check_out` | Until the count begins |
| How long the thing stands there | Only for its own test | A finished vehicle may stand on its pad and wait for its day |

**A `job` and a `build`** have only `waiting`, `under way` and `ended`.

**An entry with several tests** goes back to `waiting` when one has ended and another is to come. It says so (1.6).

## 1.5 Its word

Every `firing` and every `flight` has one word. It is the first of these that is true:

| Word | When | Drawn |
|---|---|---|
| **First** | One of the first two questions of PAC 11.6 has the answer no | outlined |
| **Certified** | Both have the answer yes, and it isn't handed over | outlined |
| **Waiver** | It is handed over, and the third question has the answer no | hatched |
| **Delegated** | It is handed over, and all three have the answer yes | filled |

- **"Certified"** here means: this could be handed over. The control "Hand it over" stands beside it.
- **A certified firing or flight that the player starts** is still "Certified" while it runs. That it is their own Commit is said by its line.
- **When the questions are asked** is in PAC 11.6. Between those moments the word stands still.
- **Waivers can be signed from release 1 on.** Until then an entry with the word "Waiver" waits like one after "Not this one" (PAC 11.7): the player Commits it themselves, changes the plan, or strikes it. Its line is that of `held`, with the sentence of REC 8.3 as the reason.
- **A `build` and a `job` have no word.** Nobody can fly them.

## 1.6 Its line

Under its name an entry has one line. It is the first of this table that is true. In braces is what the program fills in.

| # | State | When | Words | Control on the line |
|---|---|---|---|---|
| 1 | `waiting`, `ready` | `held` by the second question | "Held: {line of the Margin Sheet} would be {amount} short in the worst case." (PAC 11.6) | "Look" at the Margin Sheet |
| 2 | | `held` by the third, before release 1 | "Held: {sentence of REC 8.3}" | the starting Commit |
| 3 | | `held`: its window is over, or can't be met any more | "Held: its window ended on {date}." or "Held: {unit} comes on {date}, and the window ends on {date}." | "Move the window" |
| 4 | | `held`: a named unit is lost or scrapped | "Held: {unit} was lost on {date}." | "Take {next unit}", or "Order one" |
| 5 | | `held`: no go (1.12) | "Held: three counts have ended in a no go." or, on a stand, "Held: {test} ended in a no go." | "Its page" |
| 6 | `waiting` | A unit isn't there, and is being built or tested | "Waits for {unit}. It comes on {date}." | "Go there" |
| 7 | | A unit isn't there, and nothing makes one | "Waits for {unit}. Nobody is building it." | "Order one" |
| 8 | | "Each new unit", and none is booked | "Waits for the next unit of block {n}. Done {k} times." | none |
| 9 | | A result here isn't kept yet | "{test} waits for your choice." (PAC 3.2) | "Go there" |
| 10 | | Another has the Site | "Waits for the {pad}. It is free on {date}." | none |
| 11 | | It would hold up one ahead of it (1.9) | "Waits its turn. It would make {entry} {n} days later." | "Let it go first" |
| 12 | | `from` or `gap` | "Not before {date}." | none |
| 13 | | `starts` is `player`, and nothing of the above | "Ready to start. Waits for you." | the starting Commit |
| 14 | `getting ready` | | "The crew {doing}. {Ready, Fires} on {date}." | none |
| 15 | `ready` | `starts` is `player` | "Ready since {date}. Waits for you." | the starting Commit |
| 16 | | `starts` is `program`, and no day has been outside yet | "Leaves on {date}, {time} UTC, when the weather allows." | "Take it back" |
| 17 | | A day was outside | "Waits for the weather: {condition} {planned}, shown up to {shown}." and "Next look at {time} UTC." | "Take it back" |
| 18 | `under way` | `starts` is `program`, no trouble | "On plan. {next event} at {time} UTC." (PAC 11.9) | "Look", "Take over" |
| 19 | | Trouble | the sentence of PAC 11.9 | "Go there", "Take over" |
| 20 | | The player took it over | "Taken over by you." | "Go there" |
| 21 | | The player started it and is at another place | "Runs since {time} UTC. {next event} at {time} UTC." With a gate that waits: "{gate} waits for you." | "Go there" |
| 22 | `ended` | | "{result} on {date}." Behind it, while jobs are open: "The {pad} is free on {date}." | "Its page" |
| 23 | `struck` | | "Struck on {date}." It is gone the next time the Manifest is opened | none |
| 24 | `build`, `job` | `waiting` | "Waits for the {crew}. {n} before it." | none |
| 25 | | `under way` | "Being built. Ready on {date}." For a vehicle: "{k} of {n} parts are built. All on {date}." | none |

- **{doing}** is the job that runs: `mount` "sets it on the {pad}", `check_out` "checks it out", `load` "fills the stores", `count` "counts", `make_safe` "makes it safe after the no go".
- **{result}** has the words of the row in the Record (PAC 3.8). A flight that did what its text says: "Down, on plan". A loss has the first line of its page: "Lost: the pump burst".
- **{next event}** is "Liftoff", then "Down", or for a firing "Fire", then "Stop", at the times of the plan. When the engine has lit, the time is that of the run.
- **Times** are in UTC. A date alone means a day in UTC. A moment less than 48 hours away has its time too.
- **A second line** stands under it when a date has moved (1.8), until the player leaves the Manifest.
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

where `s` is the share of days on which the Site's climate for that month lies inside the Envelope. So nine flights in ten leave between the two. Where no climate is known, `s` is 0.7 (F) and `n` is 2: the simulation counts on three counts in ten that don't end in a liftoff (SIM 11, IND-M5). Everything behind such a flight inherits its two dates. Our script plays it 200 times with days drawn by chance, and 91% leave inside.

- **A date is shown with its band** if the two differ by more than a day: "26 April to 2 May". Otherwise the first is shown.
- **What the band doesn't hold** is a loss, a player who waits, or a hold in the count. The Manifest says so once, where the marks are explained: "If nothing breaks and nobody waits."
- **Moments are whole minutes.** A job that ends between two ends at the later one.
- **When it is played:** at each Command that touches a Site, at the end of each test, when a result is kept, when the program has looked at the weather, when a question of PAC 11.6 has another answer, and when somebody looks at the Manifest. It isn't kept in the World and changes no hash (RUN-21).

**The day and hour of a liftoff.** A flight lifts off inside `hours`, 08:00 to 16:00 by the mean Sun at the Site, which is UTC plus the longitude at 15 degrees to the hour. So it leaves by daylight, and the ship finds the capsule before dark. The program begins the count so early that the liftoff comes at the first allowed moment. How long the count takes is what its plan says, 40 minutes for `base.first-hop` with its tanks full and its gyros level (F, PAC 8.3). A player who starts a count themselves isn't bound by `hours`. The forecast takes it that they keep to them.

## 1.8 What moves a date

A date moves only because one of the seven things of 1.7 wasn't so. Nothing else can move it, and that is the rule that a test holds against it (SIT-04). The entry then says by how much and why, on its second line: "{n} days later: {cause}." or "{n} days earlier: {cause}."

| Cause | What wasn't so | Words of {cause} |
|---|---|---|
| `weather` | 6 | "no day inside until {date}" |
| `no_go` | 3 | "{test} didn't go. {its gate}" |
| `hold` | 5 | "the count of {test} was held for {time}" |
| `loss` | 3 | "the {pad} is repaired after {test}" |
| `unit` | 2, 3 | "{unit} was lost", or "{unit} comes later", with the cause of that behind it |
| `inspection` | 3 | "the inspection of {test} found something" |
| `player` | 4, 5 | "{test} waited for you" |
| `order` | 7 | "you put {entry} ahead of it", "you struck {entry}", "you changed its window" |
| `design` | 1 | "{entry} takes {n} hours more", after another version, another plan or a new sensor |
| `crew` | 1 | "the {Site} has more people", "the {Site} has fewer people" (second half of this document) |
| `question` | 3 | "{entry} is held" |

- **How the cause is found.** The core plays the forecast before and after the thing that happened. What differs by an hour or more is moved by it. So no cause is ever guessed.
- **Several since the player last looked:** the one that moved it most, and "and {k} more". One action opens all of them, in their order.
- **What counts as before** is what the player saw when they last had the Manifest open. That one figure for each entry stands in the campaign file beside the World, like a draft.
- **A date that moves stops nothing.** Only when it makes a window impossible is the entry held (row 3 of 1.6), which raises an alert once.

## 1.9 Who comes first

Each pad, each stand and the assembly building has a line, in the order in which the tests were booked. The player can change the order. Three rules say whose turn it is:

1. **Nobody in line is made later by somebody behind them.** The first in line that can begin, begins. One behind it may go first only if its Site is free again before the one ahead could begin: its jobs, its count, its test and the jobs behind it, and for a flight that waits for weather the late date.
2. **What the player starts comes first.** A starting Commit on a stand goes in front of everything that hasn't begun. If the crew is at work on another test, it waits for that one alone.
3. **What has begun is finished.** The crew leaves no job half done, and nothing pushes a test off its stand.

- **Who ahead could begin when** is counted from the day on which its units are there and from its `from`. One that is held, or waits for a unit that nobody builds, has no such day, so everybody may pass it.
- **"Let it go first"** on row 11 of 1.6 sets rule 1 aside for this one entry, and says before what it costs: "First hop 3 leaves on 14 May instead of 26 April."
- **The program begins a firing** when the stand has been let go, the last result there is kept, and no starting Commit of the player's waits. So the player always gets in between two acceptance firings.
- **One count of the player's can wait** on a stand, not two (BEN 5.7). Of entries that were handed over any number can.
- **The assembly building** builds one unit at a time. The parts of a vehicle are built in the order in which its sheet lists them, engine first.

Our script draws 200 schedules by chance. In 101 of them somebody goes first, and in none of 866 places is anybody later for it.

## 1.10 When a unit is late, and when one is lost

PAC 13.10 asks what an entry does that was handed over and whose unit is late.

1. **It keeps its word and its place in line,** and its line says what it waits for and until when (row 6).
2. **Its dates move,** with the cause of the unit's own delay: "9 days later: Engine 9 comes later, because the stand is repaired after Firing 11."
3. **Others may use the time,** by rule 1 of 1.9.
4. **If its window can't be met any more** by the forecast, it is held at once and not on the last day. So the player has all the time there is to move the window.
5. **If the unit is lost,** an entry for named units is held. One for "each new unit" goes on with the next.
6. **It never takes another unit by itself,** for whoever named one meant that one.

**A flight that waits on its pad** when its day is outside stays there. It asks again at each full hour of its `hours`, and leaves at the first that lies inside. It needs no new `check_out`, however long it stands (4.4).

**Between two tests of one entry** `gap` counts from the last real start, not from the planned one. So a series that is late stays late by that much and never catches up with two flights at once. If a window of the sky was missed, it takes the next. This is the answer to PAC 13.12.

## 1.11 Changing, moving and striking

| Act | Until when | What it does |
|---|---|---|
| "Hand it over", "Take it back" | Until the program's Commit (1.4) | Sets `starts`. No job is undone: a vehicle on its pad stays there |
| Change units, window, hours, values of the plan | Until its first job begins. For a flight the window, the hours and the plan until its count begins | The questions of PAC 11.6 are asked again |
| "Use the new one" | The same | The new version. If its loads differ, `load` is booked once more |
| Move it in line | Until its first job begins | 1.9. Only among those that haven't begun |
| "Strike it" | At any time but `under way` | See below |
| "Another" | When it has ended | 1.3 |

**None of these is a Commit** but the starting ones, and each shows the new dates of everything it moves before it is let go. While the player drags a mark or turns a value, the chart draws the forecast that would result, in outline over the one that holds.

**Striking an entry:**

- **Before its first job** it costs nothing.
- **While the crew is getting it ready** the job that runs is finished, and the rest falls away. Hours that were worked are gone, like all time (GDD 7.4). A vehicle that stands on the pad, whole or half, is taken down with the job `clear` (3.2), and its units go back to the assembly building.
- **A `build` that runs** can be struck too. The unit is scrapped, and its hours are gone. The control says how many: "1,900 hours of work are lost."
- **A flight behind a struck unit** waits, with row 7 of 1.6.

What is `under way` isn't struck but ended, at its place, by the ways of PAC 4.4.

## 1.12 A day outside, and a no go

| | A day outside | A no go |
|---|---|---|
| What it is | The forecast for the hour of the liftoff isn't inside the Envelope | The go gate says no, or its time runs out |
| When | Before the count, so nothing is in the tanks | With full tanks |
| What it costs | A day, or some hours | The crew makes it safe and fills the stores again: 2 days (3.4) |
| What the program does | It looks again at the next full hour of `hours` | It begins a new count when the crew is done, at the first hour that lies inside |
| What stops the clock | Nothing | The stop `no_go` (PAC 12.7) |
| How often | Until the window ends | After the third no go in a row the entry is held: "Held: three counts have ended in a no go." (F) |

**Which wind counts** at which moment is in PAC 11.6. Before release 1 there is no forecast: the wind of the day itself stands for it, as the balloon measures it.

- **Another reason than the weather,** such as a tank that doesn't fill, is treated alike. The three in a row are there for that case.
- **On a stand** no weather speaks. A firing that the program started and that ended in a no go holds its entry at once, because a reading was wrong and the next count would find it again.
- **A stop on the pad after the engine was ordered to start** is no such no go: the engine has run. The flight is over, its entry has been carried out, and what the crew does then is in 3.4.
