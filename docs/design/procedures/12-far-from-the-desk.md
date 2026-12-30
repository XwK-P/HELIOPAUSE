# 12. Far from the desk

Which Consoles there are away from the Earth, what they can do across a delay, what a vehicle without a crew does by itself, and what stops the clock for the player (GDD 5.12 to 5.14, 6.10). One rule stands over all of it: light-time is a Law, and no Help shortens it.

## 12.1 Where a Console stands

A Console is always somewhere, and the delay runs from there (GDD 5.13).

| Place | What stands there | What it opens |
|---|---|---|
| The control room on Earth | A desk with the Console of [document 5](05-the-console.md) | Every test, vehicle and machine that a wire or a radio link reaches, one at a time |
| A vehicle with a crew | Its cockpit ([document 9](09-the-cockpit.md)) | Its own vehicle. And on a second panel any other that it has a link to |
| A Site with people, away from Earth | A desk like the one on Earth, under the lights of that place | The Site's own machines by wire, vehicles by link |
| A vehicle or a Site without people | Nothing | It is opened from one of the others |

- **The same thing opens the same Console,** wherever it is opened from. It is laid out from the Article by the ten steps of 5.6. Only the material differs, and the delay.
- **A Site gets its Console the same way:** each machine that stands there is a part with a bank, in the order in which they were built. A machine that runs a Procedure `for site` has the steps panel of 4.1.
- **Another Console is another place.** Going to it is a Pull-Back of a few seconds (GDD 5.12), away from Earth it means taking the Seat there, and the player acts through the named person who sits at it. The Record keeps the name.
- **The second panel in a cockpit** lies on the glass, as an instrument does that is held up (9.1), and is laid out for that window. The annunciators of the own vehicle stay above it in their rows, and its warnings sound as always. One action puts it away. "Who flies" is kept for each vehicle by itself: with a hand on the lander the crew's own ship is flown by its text or the Copilot, but not by the Copilot of both. It works at one Console at a time.
- **Release 1 builds** the desk on Earth and the cockpit. The second panel comes with the first lander that a crew commands, in release 2. What the core needs for it is in 12.3: which Console each vehicle answers to.

## 12.2 What the delay leaves

| Round trip | For example | The Console has | What it hasn't, it says |
|---|---|---|---|
| Under 0.3 s | Earth orbit, a ship and its lander | Everything. All six axes can be taken | |
| Up to 3 s | The Moon from Earth: 2.6 s | Every control and every set value. No stick: pitch, yaw and roll are ordered as angles | "Too far to fly by hand: 2.6 s there and back" |
| Up to 2 min | A probe on its first days | Go and no go at a `gate hold`, the abort, new orders | "Too far for single orders" |
| More | Mars, Jupiter, the Long Shot | New orders (12.5) | "It answers in 1 h 24 min. Send new orders instead" |

- **The Copilot has the player's delay** and can have the axes that the hand could have (GDD 8.3). In the last two rows it has none.
- **What falls away stays in its bank,** dim, crossed and with the reason beside it, like any control that can't act (5.5). Its readings go on. A bank is folded only when the space asks for it (5.6). The Console changes from one row to another only when nobody holds a control, and says so on the strip of the delay a minute before.
- **The core knows none of this.** An order takes effect when it arrives, whenever that is (technical design 05, section 7). These rows are the Console's, so that nobody is offered what can't work.

**An order on its way.** A control stands where the player has put it. A thin mark stands where the vehicle last said that it is. Between the two the face says "sent", then "should have arrived", and when the report shows it, the mark joins the control. If the report shows something else, the mark stays, and the face says "not taken". Without a link an order can't be sent, and the control says why and until when: "Behind the Moon until 14:32". New orders and an answer at a hold point can be left to wait for it: "Send when it is heard again". The core holds them and sends them when the link opens, also if the clock doesn't stop for it (`contact`, 12.7).

**Readings** are the last ones received, each with its age (9.2). A reading that comes from memory after a gap is drawn on the strip where it belongs, and the gap closes.

## 12.3 Passing a vehicle on

A vehicle obeys its own seat, if somebody sits in it, and one other Console at a time (CAM 3.4). The two weigh the same, and the later order counts (9.2). Passing is about that other Console.

- **It is passed at a hold point,** a `gate hold` or any moment when its text only waits. On the Console that has it: "Pass to {place}". On the other: "Take over from {place}". Both have to say it, and the order of the two doesn't matter.
- **It changes when the word arrives** at the vehicle. Until then the old Console has it. Between the two the text goes on.
- **If no signal of its Console reaches the vehicle** for ten times the round trip between these two, and at least 10 min (first figures), it accepts another that asks alone. A signal is enough, with or without an order in it, so a Console that has nothing to say keeps its vehicle. The vehicle decides that, so it never has two. A crew isn't kept from its lander by a silent Earth.
- **On record** is who had it until when, and who from then on.

## 12.4 A vehicle without a crew

It has the Console of 5.6, and three things there are different.

- **The top line** has the round trip, the age of the last report, and the next time when it can be heard: "Next pass: 14:10 to 14:21".
- **The strips** show, by the length of what its text waits for: 10 min, 1 day, 1 month, 1 year, 10 years. For more than a day they draw the mean, the lowest and the highest value of each step.
- **The steps panel** shows a text without steps as its list of sentences: those that wait for something first, each with what it waits for and what that reads now.

Always on such a Console, whatever its Article, are power made and used, the propellant that turns it, how strong its signal is and how long it has heard nothing (13.10).

## 12.5 New orders

A running text can't be edited. What can be done is to send another version in its place.

1. **"Change its orders"** on the Console opens the running text as a draft: its plan as fields, its limits as rows, its sentences.
2. **The draft can be rehearsed** from the estimate of the vehicle's state at the time when the orders would arrive.
3. **One panel shows what will be sent:** the lines that change, old beside new, when it arrives, and what the vehicle will probably have done by then. A line that acts once, in its turn, will not act again if it has run by then, and the panel says so: "Correction 1 will have begun before this arrives. Your change to it does nothing." It also names each changed `when` whose condition will hold already: "This acts as soon as it arrives."
4. **"Send"** is guarded, because nothing brings it back. It is no Commit: it starts nothing.
5. **On arrival** the two texts change places at one moment, and the vehicle goes on from where it really is. If a burn is lit then, they change after it. If the vehicle's computer finds an error in the new one, it keeps the old one. The next report says what came of it, line by line where it isn't what the panel said.

**What goes on and what begins anew.** The whole new text is sent, with a table of which of its lines goes on with which line of the old one. Nothing is cut out, so it doesn't matter whether the vehicle is ahead of the prediction or behind it.

- **A line goes on** if it says the same in both texts, with the same values of the plan, in blocks that go on too. It keeps its state: a wait its end, a `repeat` its turns, a `var` and a `let` their values. A `when` that has fired stays fired.
  A `repeat` of which only the number was changed goes on too, and keeps the turns that it has done.
- **The place** is the line at which the old text stood. If that one was changed or taken out, it is the first line behind those that had been finished in its block. If the block is gone too, the same is asked of the block around it. The body of a `when` that is under way has a place of its own.
- **What watches is in force at once,** as the new text has it: the limits, the aims, the ending, and each `when` and `whenever` that stands before the place. A changed one of these two is armed anew. One behind the place is armed when the run gets there, as always.
- **Any other line** acts when the run comes to it. So a changed or a new one before the place does nothing.
- **If the text has ended** by the time its new orders arrive, they do nothing. Whatever runs then goes on, and the next report says so.
- So a new aim point for a probe under way doesn't order its departure a second time, and no correction is left out.
- **A new version is a changed text** (11.8). A vehicle that had been handed over is the player's own from the change of places on, and flies on like a first that is left to run. If the orders arrive before the go, the program's go falls away, because it was for the old text, and the go gate waits for the player. A go by "Let it run" (11.10) stands. If the new version has no gate left for a go that is still to come, the vehicle keeps the old one. If the new version ends well, this flight certifies it only if every line that had run before goes on in it. Otherwise it stays uncertified until somebody flies it from the start.
- **Standing orders go by the same rule.** There the place is the `repeat` at the end, so every `when` stands before it, and whichever is changed is armed anew. The supplied ones look at how things stand and not at how often something has happened, so that does no harm.

## 12.6 Standing orders, and the Long Shot's

Standing orders are a Procedure like any other. They have no gate, they have mostly `when` and `whenever` lines, and they never end by themselves. This is the supplied text for the reference probe of [BEN 7.10](../articles/07-vehicles.md#710-the-reference-probe-baselongshot).

```
procedure "Long Shot standing orders" id base.longshot-orders language 1
for vehicle base.longshot
runs on board

given turn_interval: time = 30 d
given longest_silence: time = 90 d
given first_distance: length = 36 AU
given second_distance: length = 51 AU
given third_distance: length = 73 AU
given power_reserve: power = 3 W

set radio.sender to on
set radio.rate to step_5
# The signal weakens with the distance. Sending more slowly makes up for it,
# and what the instruments say has to fit into what is left.
when nav.sun_distance > first_distance - 3 AU:
  alert flight "In a year it sends more slowly, and four instruments are left"
when nav.sun_distance > first_distance:
  set plasma.on to off
  set field.on to off
  if nav.sun_distance < second_distance: set radio.rate to step_4
when nav.sun_distance > second_distance - 3 AU:
  alert flight "In a year it sends more slowly, and two instruments are left"
when nav.sun_distance > second_distance:
  set waves.on to off
  set glow.on to off
  if nav.sun_distance < third_distance: set radio.rate to step_3
when nav.sun_distance > third_distance - 3 AU:
  alert flight "In a year it sends more slowly, and one instrument is left"
when nav.sun_distance > third_distance:
  set cosmic_rays.on to off
  set radio.rate to step_2
# As the generator weakens, the sender comes before the instruments.
when power.made < power.used + 2 * power_reserve:
  alert flight "In a few years power runs short, and one instrument is left"
when power.made < power.used + power_reserve:
  set plasma.on to off
  set field.on to off
  set waves.on to off
  set glow.on to off
  set cosmic_rays.on to off
# If nobody speaks to it, its radio may be broken. There is a second one.
whenever radio.silent_for > longest_silence:
  set bus.aim to earth
  alert flight "Nothing heard from Earth, so the other radio comes next"
  wait 1 d
  repeat 400 times:
    if radio.silent_for > 1 d:
      if radio.set is first: set radio.set to second
      else: set radio.set to first
      wait until radio.silent_for < 1 d, at most longest_silence else continue
# Earth drifts out of the beam of the dish.
repeat every turn_interval:
  set bus.aim to earth
  wait 1 d
  set bus.aim to free
```

As sentences (the script prints the whole):

```text
  9  The first time that the distance from the Sun is over first distance less 3 AU:
 10    Raise an alert: "In a year it sends more slowly, and four instruments are left"
 11  The first time that the distance from the Sun is over first distance:
 12    Switch off the plasma probe.
 13    Switch off the magnetometer.
 14    If the distance from the Sun is under second distance:
 15      Send at step 4.
 16  The first time that the distance from the Sun is over second distance less 3 AU:
 17    Raise an alert: "In a year it sends more slowly, and two instruments are left"
 18  The first time that the distance from the Sun is over second distance:
 19    Switch off the plasma-wave receiver.
 20    Switch off the ultraviolet photometer.
 21    If the distance from the Sun is under third distance:
 22      Send at step 3.
 23  The first time that the distance from the Sun is over third distance less 3 AU:
 24    Raise an alert: "In a year it sends more slowly, and one instrument is left"
 25  The first time that the distance from the Sun is over third distance:
 26    Switch off the cosmic-ray telescope.
 27    Send at step 2.
```

- **The three distances** come from what an antenna of 64 m hears at each step (BEN 7.10: 38, 54 and 77 AU), less a twentieth. When the player builds another antenna, the planner offers the new ones.
- **At 4 bits a second one instrument can speak,** and the supplied orders keep the low-energy ion telescope. It says something all the way, and at the boundary it is the clearest. But near the end two or three thin regions look to it as if the probe were outside. Only the density of the gas tells them from the real thing, and only the plasma-wave receiver hears that. It is silent for decades, so these orders have switched it off long before. Its page on the Bench says what it is for.
- **So whoever leaves the text as it is** gets a crossing read on one instrument, and perhaps in the wrong year (CAM 2.9). Whoever changes one word in line 19 keeps the other one. The lines about the power, 30 to 35, keep the ions too and want the same change. With one generator they act some seventy years after the launch. What comes after them the power unit does by itself (BEN 9.1): some years later it switches off the last instrument, and the sender only after that.
- **No line of it can harm the probe.** It fires no engine and never switches the sender off. While it waits for a word from Earth it points there, goes on sending, and tries one radio after the other. So a dead second set, or a ground that was only silent for a while, costs it three months and not its life.
- **It looks at how things stand.** Put aboard a probe that is already 60 AU out, the lines for the first two distances act at once, one after the other and with their alerts, and those for the third wait. If somebody changes only the first distance there, its lines act once more, and the probe goes on sending at step 3.

**The ten decisions of the Long Shot** (CAM 2.9). Each can be made without the code view, and each has a default that a player accepts by going on. The last column says what brings it before them.

| Decision | Where the player makes it | What the supplied texts do | What stops the clock |
|---|---|---|---|
| The first correction | The planner, "Solve" at the correction point (13.5) | It is flown 20 days out, within its allowance | The escape text alerts 3 days before |
| The distance of the pass | The aim point in the planner, sent as new orders | The distance that was planned at the start | The escape text alerts 150 days before Jupiter, 30 days before the second correction flies there |
| At Jupiter | Nowhere. There is nothing to decide | It runs | Nothing planned. A caution does |
| Turning the dish | The field "Turn interval" | Every 30 days | Nothing |
| The data rate | The three fields "First distance" to "Third distance" | At 36, 51 and 73 AU | Its own alert, a year before each |
| The antenna that can hear it | The Manifest (interface direction, 4.4) | Nothing. Nobody builds it by itself | The stop `out_of_reach`, 5 years before (12.7) |
| Spares | The field "Longest silence", or the other radio set as new orders | The other set after 90 silent days, and again every 90 days until something is heard. The brain changes over by itself (BEN 9.3) | Its own alert, or the stop `silence` |
| Which instruments stay on | The sentences "Switch off …" under the power | When 3 W are left over, all go off but the ions | Its own alert, at 6 W, a few years before |
| Which ones get the few bits | The same sentences, under the three distances | In the end the ions alone | The same alerts as for the data rate, and the warning at the termination shock |
| The crossing year once more, and "Is this it?" | The Call "Crosses the edge", offered again with each warning (REC 2.1, 2.2) | It stands at the date that the estimate has then | The warning at the termination shock, and the one at each edge |

- **A word from Earth** is whatever the receiver can hold on to: an order, or only the carrier of a station. The ground sends one by itself at every pass that is planned, so a probe that nobody tends hears the Earth as long as a station can reach it.
- **Far out, a probe that hears nothing can't be heard either.** Its signal then comes from its own oscillator, which wanders too much for a narrow loop. From about 75 AU on an antenna of 64 m loses it, and from 104 AU on one of 70 m (BEN 7.10). So there the stop `silence` tells the player that something is wrong, and not the probe's own alert. It comes back when its other radio hears the Earth.
- **An alert from the probe is as old as its light.** At 118 AU it is 16 h 21 min old, and what the player answers arrives as late again. So a decision of the late years is made in the orders beforehand and not in the hour.
- **The sentences can be edited** from the Handover on (1.1), so in release 1 every row above is a field, a word in a sentence, or a mark in the planner.
- **What the years will bring** is shown before the launch: the planner's strip of time has each of these lines at the date when it is expected to act, with its band.

## 12.7 What stops the clock

Each has a name for the Watch Bill. "Stops" means that the clock goes back to 1x, or stands if it ran at more than 10x, and that an alert rises (4.7).

| Name | What | A flight that the player attends | Unattended, without a crew | Unattended, with a crew | Can be turned off |
|---|---|---|---|---|---|
| `impact` | A predicted impact | stops | stops | stops | not with a crew |
| `storm` | A storm that brings dose begins | stops | stops | stops | not with a crew |
| `failure` | A failure is newly detected, or something is lost | stops | stops | stops | not with a crew |
| `warning` | One lights | 1x until it is acknowledged | stops | stops | yes |
| `caution` | One lights | at most 100x until it is acknowledged | stops | stops | yes |
| `alert` | A flight's own text says `alert flight` | stops | stops | stops | yes |
| `gave_up` | A run was stopped and has no ending | stops | stops | stops | yes |
| `no_go` | A gate says no go, or its time ran out, or a count was ended by its own text before the engine was ordered to start | stops | stops | stops | yes |
| `trace` | A trace has left its band | marks it, no more | stops | stops | yes |
| `attitude` | It turns against its order | stops | stops | stops | yes |
| `reserve` | Something used up falls below what the plan holds back | stops | stops | stops | yes |
| `new_world` | A world isn't as the agency believed | stops | stops | stops | yes |
| `hold_point` | A `gate hold` has opened | stops | stops | stops | yes, and it then ends by its `else` |
| `gate` | Any other gate has opened | stops | only the go gate of a first that waits for the player (11.10) | only the go gate of a first, which always waits | yes |
| `begins` | The count begins of a test that the player wants to attend, or of an entry for which they pressed "Tell me" on the Manifest | stops | only after "Tell me" | only after "Tell me" | no, because they asked for it |
| `ended` | A flight or test has ended without a loss | no | if it was a first | if it was a first | yes |
| `entry` | An entry into an atmosphere, 15 min ahead | stops | no | no | yes |
| `maneuver`, `closest_approach`, `sphere_change` | Planned events | stops | no | no | yes |
| `contact` | The link has opened, and an order that waited for it has left (12.2) | stops | stops | stops | yes |
| `silence` | The ground has heard nothing for three times the longest gap that the plan has, and at least a day (first figures) | stops | stops | stops | yes |
| `out_of_reach` | In 5 years no station of the agency will hear it any more | stops | stops | stops | yes |
| `to_sign`, `held`, `first_ready` | A waiver, a held entry, or one for which only the player's Commit is missing: a vehicle is ready on its pad, or a firing has its unit and a free stand | – | stops | stops | yes |
| `job_done` | The place is free, a unit is finished that no open entry has, an inspection has found something (4.7) | – | only Run Ahead | only Run Ahead | yes |

- **The first three are the simulation's** (foundations, 4.2, rule 6), and are locked for every vehicle with a crew, attended or not.
- **A line of the player's own** in the Watch Bill always stops the clock. Who doesn't want it takes the line away.
- **From a vehicle without a crew** the clock stops when the signal arrives. While the link is down nothing from the vehicle can stop it, and the entry on the Manifest shows an older and older report. The stop `silence` is the ground's own: "Nothing heard for 41 days".
- **From a vehicle with a crew** it stops at once, because the seat is aboard. The cabin's caution reaches the player with the time that is left to act.
- **A crew that is flying when its block is grounded** goes on (GDD 7.6), and each gate of that flight stops the clock, whatever the Watch Bill says. The gates themselves go or run their `else` as always.
- **What nobody has detected stops nothing.** The stop would tell it (foundations, 4.2).
- **Several at once** are one stop. The list has the one first that leaves the least time (interface direction, 6.1).

## 12.8 The Watch Bill

It is one text for the whole agency, and a page of sentences to the player. It opens from the clock: "What stops it".

| On the page | What the player can do |
|---|---|
| The three locked lines, with a closed lock: "For a vehicle with a crew: a predicted impact" | Read them |
| The other rows of 12.7, each with a switch | Turn a row off. That writes a `quiet` line, and turning it on takes the line away |
| Own lines, as sentences: "Each time that the charge of the weather satellite is under 0.4: raise an alert" | Change every gap, take a line away |
| "Stop for something else…" | Pick a vehicle, a reading, over or under, and a value. That writes a `when` line. "Each time" makes it a `whenever` |

```
procedure "Watch Bill" id own.watch-bill language 1
for agency
runs on ground

quiet closest_approach
when long_shot.nav.sun_distance > 90 AU:
  alert flight "Long Shot is past 90 AU"
whenever weather_satellite.power.battery_level < 0.4:
  alert flight "The weather satellite is short of power"
```

- **The supplied one is empty.** Everything then stops as the table says.
- **It acts at once,** when the page is left. It commands nothing, so it needs no flight, no Commit and no certification.
- **A vehicle is addressed by its short name:** the name that the player gave it, in small letters, with underscores. If it is renamed, the game changes the line too. A vehicle that is gone leaves a line that says so and does nothing.
- **It reads what the agency knows,** with the age it has, and never the truth.
- **A line that reads a flight costs something:** that flight is then always worked out in full (technical design 05, section 7). The page says so when a line reads more than ten.
- **It can't hide a loss.** An event of the Record is written whether or not the clock stopped, and the next time that the player looks, the entry says "3 things happened since you looked".

## 12.9 Run Ahead

- **Before it is used** it shows the next known stop and its date, and one step closer the next five, each with its reason (interface direction, 6.2). Dates with a band have it: "Termination shock, between 1996 and 2018".
- **It ends at the first stop of 12.7,** with one line that says what happened and one control that leads there. After an answer, or without one, the same control goes on.
- **A stop that needs nothing** can be turned off where it stands: "Don't stop for this again" writes the `quiet` line of the Watch Bill. The three locked ones don't have it.
- **Whatever was open stays open.** Run Ahead answers no gate, signs no waiver and starts no first. If something waits for an answer that would be lost, it says so once before it goes: "The waiver for 4 March will run out on the way."
