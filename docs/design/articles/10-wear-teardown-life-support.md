# 10 Wear, teardown and life support

How parts grow old and how the player learns of it, what taking a unit apart teaches, and how a crew's air, water and food are planned once and then left alone. The numbers come from [check_families.py](checks/check_families.py).

## 10.1 Every unit keeps its use

A unit has two numbers for each way in which it can wear out: how much of it is used, and how much it stands. The first is counted and shown. The second is hidden until it is reached ([FLR-M1 and M2](../../simulation/10-failures-and-reliability.md)). So the sheet compares the use with a **rated life**, which 1 unit in 100 doesn't reach. A line of wear turns to "past" there or a little before, and that is a warning and not a sentence (5.6).

| Kind | What wears | Counted in | Rated for | Shown by |
|---|---|---|---|---|
| Engine | Bearings and hot walls | Rated lives (PRP-M11) | 1 | `wear`, limit 0.8 |
| Tank | Welds, at each filling | Fillings (STR-M13) | `rated_cycles` of 4.5 | `cycles` |
| Hull section, joint, fairing | Welds | Share of a life (STR-M13) | 1 | No line. In Era I it stays under a hundredth |
| Guidance unit | Vanes | Area lost, 10% a minute in the jet | 50% | `vanes-left`. New vanes with each `refit` |
| | Gimbal | Travel, in rad | 2,000 rad (F) | `gimbal-travel`, a line it has with `gimbal` |
| | Battery | Once | 1 | New with each `refit` |
| | Boxes | Years | none | Years on the page of the unit |
| Parachute pack | Nothing. Each opening is a trial of its own | Openings | none | Packed anew for each flight |
| Joint, fairing, retro motor, escape tower, bag, boom | The same | Once | 1 | New for each flight |
| Jets | Valves and catalyst | Pulses | The table of 8.6 | `jet-pulses` |
| Solid motor | Seals, by cold | Coldest grain since it was cast | 278 K | `grain-cold` |
| Power unit | Battery | Swings | `cycles_rated` | `battery-life` |
| | Cells | Dose of fast particles (THP-M12) | none | `cells-left` |
| | Generators | Years (THP-M15) | none | `power-later` of the vehicle |
| Radio, bus, control box | Boxes | Years. Switched off, a tenth of the pace | none | Years on the page of the unit |
| | Boxes, by dose | krad | 9.3 | `parts-dose` |
| Capsule | Ablator | Thickness | What is left | `shield-left`. One entry |
| | Fans, valves | Years of running | none | Years on the page of the unit |
| Instrument | Nothing we count | Years | none | Years on the page of the unit |

- **What has no rated life** fails at a steady rate, however old it is (FLR-M1). The rates are figures of the simulation: a mean life of 300 years for an electronics box, 150 for a computer, a clock or a power converter, 100 for a sensor, 3 for a fan that runs and 8 for the valves of a cabin. The player never sees them, on no page and in no words, because a chance of failure shown is what GDD 5.6 rules out. The page of a unit says "has run 3.2 years". The sentence beside `spares` says what a spare is for: "Boxes give up without warning. A spare that is switched off ages at a tenth of the pace."
- **A part switched off ages at a tenth of the pace.** So does a unit on the shelf, whose battery keeps its charge until the count.
- **Heat ages electronics:** twice the pace for every 10 K above 293 K (FLR-M2). So `inside-warm` is a line about years too, and its words say so.
- **Use stays with the serial number,** whatever vehicle the unit flies in, and through every change of sensors (1.4).

## 10.2 What the crew looks at

After a flight or a firing the crew inspects what came back. What it finds, and what that changes in the agency's belief, is a rule of the simulation (PRE-M3, "What the crew finds after a firing"). For the player it comes to this:

| Job | Looks at | Tells |
|---|---|---|
| `inspect`, in place | Every unit that came back and still works | Wear, only when there is more than expected. Flaws that show from outside, or with the engine's covers off |
| `inspect`, on a lost unit | What is left of it | Its wear always, and what broke |
| `teardown` | A sound unit that the player gives up for some days | Its wear always, and flaws that nobody sees from outside |

- **A flaw that is found lowers a limit** on the sheet of that unit alone (5.5). It never moves the lines of another unit, and says so: "Others of this block may have it too."
- **Finding nothing is no news.** The bands already assume that there is no flaw.
- **What didn't come back can't be inspected.** A booster in the sea at 2 km/s leaves its readings and nothing else. This is one more reason for a parachute.

## 10.3 Taking a unit apart

A firing says much about one engine and little about the next (2.6). A teardown is the other way around: it opens one engine to learn what all of them do inside. At a stand, wear is known to a third, because nobody has seen the inside of an engine that ran. So the player may give one up for a while.

- **Which units:** any unit on hand that no count is waiting for.
- **The job** is `teardown`, in the assembly building. It takes 0.10 of the unit's hours of `build` (F), and at least a day. It puts the unit together again, checks it as after its build, and charges both in the one figure. The unit keeps its serial number, its use and its hidden truth.
- **What it reads:** its wear, to 2% for the Site and 5% for each reading, and it looks for flaws with dye, with ultrasound and with X-rays in place of the eye alone (FLR-M6).
- **It stands in the list of tests** (2.6), among the firings, by its days. Its columns are the same: what it would teach about this unit and about the next. The word "teaches nothing new" follows the same rule.
- **Only an engine teaches its wear this way.** Fillings, pulses and swings are counted exactly, so for the other kinds a teardown looks for flaws and says so.

What it does to the line `wear` of the next engine of the block, from PRE-M2 and M3, with units that have fired:

| Units of the block taken apart | Wear of the next unit is known to, one standard deviation | Firings of 30 s that its band clears |
|---|---|---|
| 0 | 36.1% | 1 |
| 1 | 26.3% | 1 |
| 2 | 24.0% | 2 |
| 4 | 22.3% | 2 |
| 10 | 21.1% | 2 |
| This very unit, once | 5.4% | 3 |

The second column is one standard deviation. A firing of 30 s takes 0.215 of a rated life, and the third column counts how many the worse edge of the 99% band leaves under the limit of 0.8.

- **The first engine opened narrows the band most.** With the second, every other engine of the block can fire twice in place of once before its worse edge reaches the line. After the fourth there is hardly anything left to learn, because units differ by a fifth among themselves.
- **Whoever wants to fire one engine again and again opens that one.** Then the band is that of a single unit: the last row.
- **It costs less than the engine it saves:** 536 hours for the supplied engine, against 5,365 for a new one.

## 10.4 Putting a unit right again

Two more jobs, both in the assembly building. After a flight the player orders both, because many units never fly again. On the stand `refit` follows each firing by itself (5.7).

| Job | What it does | Hours |
|---|---|---|
| `overhaul` | Multiplies the wear so far by 0.2 (FLR-M6). Leaves flaws in place, unless one has been found: then it is mended. Dries and cleans what lay in the sea | 0.35 of the hours of `build` (F), at least 2 days |
| `refit` | Puts in what has to be new for each flight: igniter, vanes, a battery made for one use, parachutes, retro motors, bag, tower, ablator | What it costs to build these, and half of it for a parachute that didn't tear: below |

| Kind | `refit` in `[work.turnaround]` |
|---|---|
| Engine | `60 h` (3.10) |
| Guidance unit | `build_supply + has_vanes * steering_work * engine_count` |
| Parachute pack | `build_canopies * (0.5 + 0.5 * torn)`. `torn` is 1 after a tear and otherwise 0 |
| Capsule | `build_retro + build_landing + build_escape + has_ablator * build_shield` |
| Instrument | `build_boom`, because a boom that is out doesn't fold again |

The other kinds have none. A joint and a fairing come apart in flight, and a solid motor is burned, so the next vehicle gets new ones.

- **Sea water.** An engine, a tank or a hull that lay in the sea can't fly before an `overhaul`. The sheet's reason is `was-in-the-sea`: "The {part} lay in salt water." A box that got wet is lost, unless it sat in a capsule that floated upright. First figures all, because the simulation has no model of rust.
- **An overhauled unit is the same unit.** It keeps its number, its biography and its flaws. Its next inspection starts afresh, because what was hidden may show now.
- **There is no field repair in Era I.** A patch in flight (FLR-M6) comes with crews that stay longer.

## 10.5 Life support is planned once

A cabin's air, water and food are a clock: when each runs out, against the planned end (GDD 7.7). The player sets it on the Bench with five values of the capsule (9.4) and hears of it again only when something goes otherwise.

| Value | Decides |
|---|---|
| `crew` | How fast everything goes |
| `stores` | Oxygen, water and food together. They are bought in days, because nobody plans grams |
| `absorber` | Lithium hydroxide. It is a value of its own, because it is the one that people forget: a cabin full of oxygen kills by what they breathe out |
| `gas`, `cabin_pressure` | How a fire grows, how strong the wall has to be, and how long a leak leaves |

- **A person uses,** in a day of ordinary work (CRW-M1), 0.895 kg of oxygen and gives off 1.085 kg of carbon dioxide, which takes 1.57 kg of lithium hydroxide. They drink 2.75 kg of water in a small cabin (F). 0.35 kg of oxygen a day leak from any cabin, and 12.2 kg of water boil off for each person to carry the warmth away, both as in Mercury (R).
- **Oxygen is loaded for 1.3 times the days,** as in Mercury. The other stocks have no such allowance. So water ends first in the reference capsule, and lithium hydroxide in one that somebody has only given more days.

## 10.6 The clocks

| Cabin | Oxygen, h | Carbon dioxide, h | Water, h | Electricity from 3,000 Wh, h | A fire grows, times that in air |
|---|---|---|---|---|---|
| Of `base.first-hop` | 34 | 31 | 24 | 6.1 | 11.2 |
| `stores` 3 days | 101 | 31 | 72 | 6.1 | 11.2 |
| `stores` 3 days, `absorber` 6 kg | 101 | 92 | 72 | 6.1 | 11.2 |
| `oxygen-nitrogen` at 1.01 bar | 34 | 31 | 24 | 6.1 | 1.0 |
| Two people, base 2.30 m, `cap_radius` 2.46 m | 34 | 15 | 24 | 5.3 | 11.2 |
| The same, `absorber` 4 kg | 34 | 31 | 24 | 5.3 | 11.2 |

- **What the sheet shows** in the group "consumables": four lines, `oxygen`, `carbon-dioxide`, `water` and `food`. The value is the hour of the flight at which it is used up, with its band, and the limit is the planned end. In orbit it is the planned end and one more day (F), because weather can close a landing zone. Electricity is a clock too and stands in the group "power" (`battery`, 7.6). It counts 0.9 of what the battery holds.
- **The band** is that of the person. Nine people in ten use from 31% less to 16% more than the reference at the same work (CRW-M1). The band is that of 99 in 100, like every band (1.6): from 49% less to 25% more. After a person's first flight it is a third as wide, because the agency has seen what they use (F).
- **What the words say.** `oxygen`: "Then no more flows in. The cabin's own air lasts some hours more, and this sheet doesn't count on it." `carbon-dioxide`: "Then what they breathe out stays. In a cabin this small it passes the warning line in a quarter of an hour, and the emergency line in one." `water`: "Then nothing cools the suit." `food`: "Then they go hungry. That is unpleasant and not dangerous on a flight of days."
- **Fire** is a figure and no line: how fast it grows compared with ordinary air (CRW-M9). The words beside it are "in oxygen alone, eleven times as fast". No limit stands there, because there is none: the player decides between that and a heavier cabin.

## 10.7 Reported by exception

**While all goes as planned nothing is said.** The four clocks aren't on the Console, and the controller for the cabin has nothing to report. The readings stand there for whoever wants to look (9.4).

| What | When | How it is said |
|---|---|---|
| A clock leaves its plan | The forecast, from the use of the last half hour (F), runs out before the early edge of its band. It is said once. It is said again only when it has moved by another width of the band, from its early edge to its late one. A second fan that stops, too, moves the clock of carbon dioxide to now | "Oxygen runs out at 19:00, 15 hours earlier than planned" |
| Oxygen low | What the crew breathes in, after the airways have wetted it, is under 193 hPa of oxygen (145 mmHg): `(cabin_pressure − 63 hPa) · oxygen_pressure / cabin_pressure`. Under 169 hPa (127 mmHg) it harms (CRW, section 7) | Caution, then warning (Procedures 4.6) |
| Carbon dioxide high | Its average over an hour is above 4 hPa (3 mmHg). Above 20 hPa (15 mmHg) it is an emergency | The same |
| Cabin pressure falls | Faster than a leak of the plan would explain, by more than the band | Warning. The suit closes by itself under 0.28 bar and holds 0.27 (F), on the same stores |
| A fan stops | `fan_turns` reads "no" while `fan` is `on` | Caution. The crew sets `fan_set` to the second one within a minute, and the clocks go on as before |

- **No servicing, ever.** The crew changes canisters, wipes walls and switches fans over as part of its day, and it is in the plan of its time (CRW-M7, M13). No family file has a control, a job or a reminder for it. BEN-45 checks this. A later document may not add one (GDD 7.7).
- **What the player can do** when a clock moves is a decision about the flight: come home earlier, power down, move a person into another cabin. Each shows its new clocks before it is ordered.
- **Saving:** a crew that sleeps uses 0.63 of what it uses at work (CRW-M1). The clocks go by the day that the plan gives the crew.
- **Later** the loop closes (Era IV): the choices grow by names for machines that win back air and water (6.4), and `stores` then counts what the machines don't return. The clocks and the rule of this section stay as they are.

## 10.8 Dose

Each member of the Crew has a budget, and a flight spends from it (GDD 7.8). The line `crew-dose` of the capsule compares the plan with what is left to the person aboard who has least left: 600 mSv over a career, and 250 mGy-Eq to the blood-forming organs in 30 days (CRW-M17). A hop takes next to nothing, and a day in a low orbit less than a millisievert. Only the inner belt and a storm take more (document 08). So the line is far from its limit on every flight of this era that stays low. It stands there because an orbit that touches the belt changes that, and the player should see it on the Bench.

Who has reached the budget isn't assigned to another flight (GDD 7.6). The 30 days are advice, like every other line.
