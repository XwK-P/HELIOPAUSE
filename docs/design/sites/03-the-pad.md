# 3. The pad

What the first pad is, who works on it, and what a flight costs there. The stand and its jobs are in BEN 5.3 and 5.7. Every figure here is a first figure (F) unless it has a source, and our script prints those that are worked out.

## 3.1 Where things stand

BEN 5.3 leaves the place of the stand to this document. All three first Sites stand at the launch site of the campaign, a few kilometers from each other. The files that come with the game have the default one, Cape Canaveral. CAM 2.7 gives it one position, 28.47° N and 80.56° W, and the three stand within 3 km of that point:

| Site | File | Latitude, longitude, height |
|---|---|---|
| `base.stand`, `base.large-stand` | as in BEN 5.3 and 7.9 | 28.47°, −80.58°, 3 m |
| `base.assembly-building` | as in BEN 5.3 | 28.49°, −80.58°, 3 m |
| `base.pad` | `packs/base/sites/pad/pad.site.toml` | 28.45°, −80.56°, 3 m |

- **Another launch site** (CAM 2.7, release 1) moves all of them: the campaign's start puts them at the position of that launch site's file, each as many meters north and east of it as here. Nothing else in these files depends on the place.
- **Moving a unit** from one to the other takes no time of its own. It is in the hours of `mount`.

## 3.2 Its file

The type is `base.launch-pad`, in `packs/base/sites/pad/launch-pad.work.toml` with the schema `work.launch-pad/1`. It has every value and channel of `work.test-stand/1` (BEN 5.3), under `pad`, without the values `thrust`, `engine_length`, `engine_diameter`, `tank_length` and `tank_diameter` and without the reading `thrust`, because nothing on a pad weighs the push of the engine. Besides it has:

| Value | Shown as | Range | Step | The first pad |
|---|---|---|---|---|
| `liftoff_mass` | Carries | 1 to 10,000 t | 1 t | 35 t (BEN 7.7) |
| `vehicle_height` | Tallest vehicle | 1 to 200 m | 1 m | 20 m |
| `vehicle_diameter` | Widest hull, without fins | 0.5 to 20.0 m | 0.1 m | 2.5 m |

The channels `clamps.release` and `wind` are those of PAC 8.2.

```toml
schema = "site/1"
id     = "base.pad"

[position]
body      = "base.earth"
latitude  = "28.45 deg"
longitude = "-80.56 deg"
height    = "3 m"

[works.pad]
type   = "base.launch-pad"
places = 1                          # one vehicle at a time

[works.pad.values]
liftoff_mass     = "35 t"           # too-heavy
vehicle_height   = "20 m"           # too-tall
vehicle_diameter = "2.5 m"          # too-wide
electric_power   = "5 kW"
deluge_flow      = "670 kg/s"       # as on the larger stand, for the same engine
fill_flow        = "10 kg/s"
bottle_pressure  = "200 bar"
gas_flow         = "0.6 kg/s"

[stores]                            # no propellants, as on the stand
nitrogen = { holds = "300 kg", refilled = "0.5 d" }

[crews]
pad = { people = 40, each = "8 h" }

[jobs.make_safe]                    # after the liftoff, a no go or a shutdown
crew     = "pad"
after    = "liftoff"
hours    = "98 h"                   # the vehicle's own hours are added while it stands here with full tanks
shortest = "1 d"

[jobs.read_data]
crew     = "pad"
after    = "make_safe"
hours    = "52 h"
shortest = "0.5 d"

[jobs.restore]                      # the pad itself: what the flame has done to it
crew     = "pad"
after    = "read_data"
hours    = "2720 h"
shortest = "4 d"

[jobs.mount]
crew     = "pad"
hours    = "1851 h"
shortest = "3 d"

[jobs.check_out]
crew     = "pad"
after    = "mount"
hours    = "2568 h"
shortest = "3 d"

[jobs.load]                         # fills the pad's own tanks. The vehicle's are filled in the count
crew     = "pad"
after    = "check_out"
hours    = "98 h"
shortest = "1 d"

[jobs.inspect]                      # only after a shutdown on the pad
crew     = "pad"
hours    = "160 h"
shortest = "1 d"

[jobs.refit]                        # the same: what has to be new before the engine starts again
crew     = "pad"
after    = "inspect"
shortest = "0.5 d"

[jobs.rebuild]                      # only after an explosion on the pad
crew     = "pad"
after    = "read_data"
hours    = "12800 h"
shortest = "30 d"

[jobs.clear]                        # only when a vehicle is taken down
crew     = "pad"
hours    = "1200 h"
shortest = "1 d"
```

- **`after = "liftoff"`** is for a pad what `after = "firing"` is for a stand (technical design 06, 7.2): the job is booked when the vehicle has left, and not when the flight is over. So a pad isn't closed for the months in which its last vehicle is under way. After a no go or a shutdown it is booked at the end of the test.
- **There is no job `count`.** On a pad the count is part of the flight and begins with the starting Commit (PAC 8.3). The half hour isn't charged by itself: its people are the pad's, and their hours for it are in `check_out`.
- **The jobs have the names of BEN 1.9,** so the hours of the parts are added to those of the same name. `restore`, `rebuild` and `clear` are the pad's alone, and no part has hours for them. The line `restore` that BEN 7.2 has under `[work.overhaul]` is something else: hours of the job `overhaul`.
- **`mount` and `check_out` never begin by the end of another flight's job alone.** They belong to the next entry, and its turn comes by 1.9.

## 3.3 What a flight costs

The Site's hours are those of the file. The hours of the parts are the sums of BEN's tables `work.mount`, `work.firing` and `work.turnaround`. For `base.first-hop` with its 54 sensors:

| Job | Site | Parts | Together | Shortest | Days with 40 people |
|---|---|---|---|---|---|
| `mount` | 1,851 h | 549 h | 2,400 h | 3 days | 7.5 |
| `check_out` | 2,568 h | 312 h | 2,880 h | 3 days | 9.0 |
| `load` | 98 h | 222 h | 320 h | 1 day | 1.0 |
| **The count and the flight** | | | | | |
| `make_safe` | 98 h | | 98 h | 1 day | 1.0 |
| `read_data` | 52 h | 108 h | 160 h | 0.5 day | 0.5 |
| `restore` | 2,720 h | | 2,720 h | 4 days | 8.5 |
| **Together** | | | **8,578 h** | | **27.5** |

`make_safe` has none of the vehicle's hours here, because the vehicle is gone. With the wait for the next morning the 27.5 days make **28 days from one liftoff to the next**, the figure of SIM 11 (IND-M5), whose sources are three pads of 1957 to 1959 with 27 to 40 days in the middle. `base.sounding-rocket` takes 8,076 hours and 26.6 days.

| People | 30 | 40 | 60 | 80 | 120 | 200 |
|---|---|---|---|---|---|---|
| Days until the next is ready | 36.3 | 27.5 | 19.2 | 15.0 | 12.5 | 12.5 |

So people help up to 120. From there on the shortest times hold, 12.5 days, and only a second pad brings more. The shortest interval on record at those pads is 13 days.

**The bill at "To the pad"** shows these hours, the hours of what has to be built (3.6), and four dates: the last unit, ready on the pad, the first liftoff, and the pad free again.

## 3.4 When it doesn't leave, or not whole

| What happened | Jobs | Days until the next can stand ready |
|---|---|---|
| A no go before the engine was ordered to start | `make_safe` with the 222 h of the vehicle's full tanks, `load`. The vehicle stays | 2.0, the same one |
| A shutdown on the pad: the engine was ordered to start, and it didn't leave | `make_safe`, `read_data`, `inspect`, `refit`, `check_out`, `load`. The vehicle stays, and its engine has one start more. Its parts add 222, 108, 628 and 60 h to the first four | 14.5, the same one |
| The same, and its engine is lost, as when it burns through at its start | `make_safe`, `read_data`, `inspect`, and there the entry is held. Then "Take {next unit}" books `clear`, `mount` and the others, and "Strike it" books `clear` | 4.0 until it is held, then 21.3 for another one |
| It left, and was lost on the way | as after any flight | 27.5 |
| It exploded on the pad, or fell back on it within 10 s of the liftoff (F) | `make_safe`, `read_data`, `rebuild`, then `mount` and the others for the next | 59.0 |
| It is struck, or taken down | `clear` | 3.8 until the pad is free |

- **59 days** for an explosion: a rocket fell back on its pad on [6 December 1957](https://en.wikipedia.org/wiki/Vanguard_TV-3) and damaged it severely, and the next one left [the same pad on 5 February 1958](https://en.wikipedia.org/wiki/Vanguard_TV-3BU), 61 days later.
- **After a shutdown on the pad** a flight that was handed over is held (1.12). "Go on" lets the program try again.
- **`refit` on the pad is the engine's alone,** 60 hours for each. The parachutes, the capsule and the guidance units have hours of that name too (BEN 10.4), but nothing of theirs is used up when the vehicle hasn't left.
- **When a part is lost on the pad,** the others are whole. After `clear` they are in the assembly building and can fly again.
- **The jobs of the first row** stand in front of all that waits, and the others behind each other in this order, as on the stand (BEN 5.7).

## 3.5 What comes back

A unit that comes down whole is out at sea, and its line says so: "At sea. Back on 28 April." Two days after the splashdown (F) it is in the assembly building. Then the fitters do `inspect` by themselves, with the hours of its parts and at least one day. These jobs stand in the file of the assembly building (BEN 5.3). What they find is in the Record (REC 3.4), and only then can the player order what comes next: `teardown`, `overhaul` or `refit` (BEN 10.3, 10.4).

- **None of it holds the pad.** The next vehicle doesn't wait for the last one's capsule.
- **What wasn't recovered** is gone, and its units are written off on the day of the flight.
- **The ship** isn't an entry in the Handover. From release 1 it is a Site with an area that it can search (second half of this document).

## 3.6 The assembly building

One crew of 40 builds, one unit at a time, 320 hours in a day (BEN 5.3). Built from nothing, with all sensors:

| Vehicle | Hours | Days |
|---|---|---|
| `base.sounding-rocket` | 9,890 | 30.9 |
| `base.first-hop` | 24,269 | 75.8 |

So a pad that can fly every 28 days waits for the building, not the other way round. That is the machine whose parts the player will tune (GDD 7.9), and the Manifest shows it without a word: the row of the pad has gaps, and the row of the building has none. In the Handover the prepared state has the vehicles built.
