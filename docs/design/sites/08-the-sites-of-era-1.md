# 8. The Sites of Era I

What Sites there are up to release 1, what each costs and brings, how the launch complex is tuned, the calendar of the reference agency, and what the file of a launch site holds. Every figure is a first figure (F) unless it has a source. Why the campaign needs each Site, and when, is CAM 2.7.

## 8.1 Founding, changing, closing

GDD 7.9 wants all of this on the Manifest, by setting parameters, and paid in workforce time.

**"Found a Site"** stands above the rows of the chart. It opens a panel with the kinds of 8.3, one line each. The player picks one and sets its values. The panel shows the hours, the first day on which it will be ready, what its crew takes from the others ("Each other crew has 41 people in place of 47"), and what it moves. "Begin" is a Commit with two actions.

| Act | What it costs | When it holds |
|---|---|---|
| Found | The hours of 8.3, by the crew `builders` | From the minute the work ends. Its crew comes then, not before (5.1) |
| Let a size grow by a quarter at most, or change what is fitted | The hours of 8.3 with the new values less those with the old ones, at least 10,000 h and 90 days | From the end of the work, or from the moment when the place is next free |
| Let a size grow by more | The hours and the least days of 8.3 as for a new one. What is fitted to it isn't paid for again (8.3) | The new one is built beside the old, which stays in use until then. It is the same Site: name, crew and what is fitted to it go over |
| Close | Nothing | When nothing stands there any more, see below |
| Open again | 10,000 h, at least 90 days | As for founding |

- **Everything can be founded from the first day.** No Site asks for a date, a fact or a Study (CAM 2.7). What holds a player back is that a pad for 300 t takes 40 builders 466 days, and that nothing they could fly fills it.
- **While it is changed it stays in use,** because the new part is built beside the old. An exception would be a gap in the line that nobody planned.
- **Sizes grow by a quarter at most** over what the place was last built with, by founding or anew (F): thrust, run time, mass, height, diameter, flows and what a ship lifts. The ground and the towers bear no more. That is why more than that costs a new one. An antenna doesn't grow by quarters at all: every larger one is a new one.
- **What is only fitted** can be anything at any time: a receiver, a loop, a transmitter, access for a crew, storage for hydrogen, a training building.
- **Values never get worse.** Which way is better stands in the table of 8.3.
- **A Site that isn't there yet can be booked.** An entry may name a pad that is being built or enlarged. Its line is row 30 of 1.6, "Waits for {Site}. It opens on {date}.", and the forecast has all dates behind it.
- **Closing** is a Commit with two actions. The panel lists the entries that name the Site. From the Commit on no new job begins there but those that clear it: the one that runs is finished, and what stands on a pad is flown if its count can begin within 30 days (F), and otherwise taken down (`clear`, 3.2). Then the Site is closed. Entries that name it are held with row 31, "Held: {Site} is closed.", and "Another place" or "Strike it" stand beside it. Entries for "any pad" go to another by themselves.
- **Where it stands** is the player's choice only for tracking stations and ships (8.6, 8.7). Everything else stands at the launch site: the next pad 2 km north of the last, the next stand 1 km south of the last, a bay at the assembly building.
- **Names** are the kind and a number, "Second pad", "Large stand", and stations are named by their place. The player can write their own.
- **One work at a time** (5.4). The order is the player's, and a Site that waits can be moved up in its line.

## 8.2 The launch complex as a machine

Its output is flights in a year. The Manifest shows where each vehicle waits, and that is the whole interface (GDD 7.9). What the four ways of GDD 7.9 bring in Era I, for `base.first-hop`:

| Way | What it does | How much |
|---|---|---|
| Add a pad | Two pads with a crew each, all crews a sixth smaller | 22 flights a year in place of 13. A third pad: 29 |
| Add a bay | The same for building | 8.0 built in a year in place of 4.8. A third: 10.3 |
| More people | All jobs that aren't at their shortest time | 300 people: 19 flights from one pad, 7.2 built in one bay |
| Revise the block | Fewer sensors, engines and parts, less that is new | Building: all of it. The pad: at most the 1,191 h of 8,578 that are the vehicle's (3.3) |
| Edit the pad flow | In Era I the jobs of 3.2 are the flow, and they can't be edited. From Era III it is a Procedure `for site` (9.2) | – |

**Days between two liftoffs, by people and pads** (our script):

| People in the agency | One pad | Two pads, each | Three pads, each |
|---|---|---|---|
| 140 | 38.9 | 46.4 | 54.0 |
| 200 | 27.5 | 32.8 | 38.1 |
| 300 | 19.2 | 22.5 | 25.8 |
| 400 | 15.0 | 17.5 | 20.0 |
| 600 | 12.5 | 13.1 | 14.2 |

- **In Era I building is the narrow place,** by nearly three to one. A second pad changes nothing for an agency that builds five rockets a year, and the row of the pad with its gaps says so.
- **The reference agency flies about twice a year** (CAM 2.7), so one pad carries it. It founds others because its rockets outgrow them.

## 8.3 What founding costs

| Kind | Values the player sets | Hours of the builders | At least | Its crew |
|---|---|---|---|---|
| Test stand, `base.test-stand` | thrust, sizes and flows of BEN 5.3 | 60,000 + 10 for each kN | 180 days | `stand`, 20 |
| Launch pad, `base.launch-pad` | liftoff mass, height, diameter and flows of 3.2 | 125,000 + 80 for each tonne | 300 days | `pad`, 40 |
| … access for a crew | yes or no | + 20,000 | | |
| … storage for liquid hydrogen, also at a stand | tonnes, 0 to 500 | + 30,000 + 100 for each tonne, if any | | |
| Bay of the assembly building, `base.assembly-bay` | height, diameter | 50,000 + 500 for each meter of height | 180 days | `assembly`, 40 |
| Tracking station, `base.tracking-station` | antenna 3 to 18 m, noise, loop | 100 × (diameter in m)² + 8,000 × √(1,000 K ÷ noise) + 8,000 × √(6 Hz ÷ loop) | 15 days for each meter | `station`, 10 |
| Deep-space station, `base.deep-space-station` | antenna 18 to 70 m, noise, loop | the same | the same | `station`, 20 |
| … a transmitter for radar | kilowatts, 0 to 500 | + 20,000 + 1,000 for each kW, if any | | |
| Recovery ship, `base.recovery-ship` | what it lifts, 1 to 20 t | 5,500 + 500 for each tonne | 60 days | `ship`, 20 |
| … a training building, at the assembly building | yes or no | 20,000 | 120 days | `trainers`, 6 |

**The values,** with what stands in the panel when it opens. "Better" is the way in which a value may change later. All first figures:

| Value | Least | At the start | Greatest | Better |
|---|---|---|---|---|
| Stand: thrust | 50 kN | 700 kN | 10,000 kN | more |
| Stand: engine length and width, tank length and width | those of BEN 5.3 | 4 and 2.5 m, 12 and 4 m | 10 and 10 m, 60 and 10 m | more |
| Stand: run time at full thrust | 60 s | 200 s | 1,000 s | more |
| Stand and pad: flows and electric power | those of BEN 5.3 and 3.2 | by the ratio of the thrust or the mass to that of the first one | the same | more |
| Pad: liftoff mass | 5 t | 45 t | 500 t | more |
| Pad and bay: height | 10 m | 30 m | 100 m | more |
| Pad and bay: diameter of the hull | 2.5 m | 4 m | 12 m | more |
| Station: antenna | 3 m | 9 m | 18 m | more |
| Deep-space station: antenna | 18 m | 26 m | 70 m | more |
| Receiver noise | 1,000 K | 1,000 K | 20 K | less |
| Carrier loop | 6 Hz | 6 Hz | 0.2 Hz | less |
| Transmitter | none | none | 500 kW | more |
| Hydrogen storage | none | none | 500 t | more |
| Access for a crew, training building | no | no | yes | yes |
| Ship: lifts | 1 t | 5 t | 20 t | more |

"By the ratio" means that the player sets the thrust or the mass and gets the rest with it. Whoever wants another flow types it. Only the values in the column of the hours above cost anything.

**What that makes,** with the 40 builders of the first day, and what we have to hold it against:

| Site | Hours | Days | Outside figure |
|---|---|---|---|
| Stand for 700 kN | 67,000 | 209 | [A stand of 1953](https://en.wikipedia.org/wiki/Redstone_Test_Stand) was put together from salvaged metal while the permanent one waited until 1957. Ours of the first day is like the first of them, this one like the second |
| Stand for 4,000 kN | 100,000 | 313 | – |
| Pad for 45 t | 128,600 | 402 | A pair of pads for a rocket of about this size [was built in 1956 and first used in 1957](https://en.wikipedia.org/wiki/Cape_Canaveral_Launch_Complex_17) |
| Pad for 300 t | 149,000 | 466 | [Work on one for a larger rocket began in 1960. It was dedicated on 5 June 1961, and the first rocket left on 27 October](https://en.wikipedia.org/wiki/Cape_Canaveral_Launch_Complex_34) |
| Bay of 45 m | 72,500 | 227 | – |
| Station with a dish of 9 m | 24,100 | 135 | – |
| Station with a dish of 26 m | 83,600 | 390 | In service from 1958 (SIM 05, GNC-M16) |
| Station with a dish of 64 m | 425,600 | 1,330, and 960 at least | [33 months, 1,004 days, from the start of the contractor's design to the first operations in March 1966](https://ntrs.nasa.gov/api/citations/19740022460/downloads/19740022460.pdf) |
| … the same in place of a smaller one, whose receiver and loop go over to it | 409,600 | 1,280, and 960 at least | – |
| … its receiver from 1,000 K to 20 K | 48,569 | 152 | 1,500 K in 1958, 60 K from the middle of 1962, 25 K in 1971, 20 K in 1987 (GNC-M16). The 1,000 K of the start are ours |
| … its loop from 6 Hz to 0.2 Hz | 35,818 | 112 | 10 Hz in 1958, 6 Hz in 1964, 0.2 Hz in 1995 (the same). The 6 Hz of the start are ours |
| … a transmitter of 10 kW | 30,000 | 94 | – |

- **Mass and thrust count for little, and the first tonne for much.** The pads of the reference agency, for 45 and for 300 t, are a sixth apart. What makes a pad dear is that there is one: the ground, the trench, the blockhouse, the lines. A steeper price would hold the small launcher back less and the capsule launcher more than the calendar of CAM 1.6 allows.
- **What is fitted** is paid for once and goes over to a Site that is built anew (8.1): at a pad or a stand access and hydrogen, at a station the receiver and the loop, which are the last two terms of its formula, and the transmitter.
- **The antenna's price goes with its area,** and the time that it takes with its diameter.
- **Receiver and loop have no date.** Whoever wants 20 K in 1959 pays the hours. The real years stand in the Almanac (CAM 2.7).

## 8.4 In the order of the ladder

What the reference agency founds, when and why. Which Sites there are and why then is CAM 2.7's. In the script the enlarged pad is "pad 3".

| Rung (CAM 2.4) | Site | Its values | The reason the player has just met |
|---|---|---|---|
| 1 to 4 | On the first day: a stand, the assembly building with one bay, a small pad with its range and a tracking station of 9 m | 250 kN. The bay is 20 m high and takes 2.5 m, as the pad does. 35 t | – |
| 5 | The stand, built anew and larger | 700 kN | The engine for a longer rocket pushes harder than the first stand holds. It also has to bear one engine of the capsule launcher later, which has 660 kN |
| 6 | Recovery ship | 5 t | The nose came down where nobody was |
| 6 | Downrange station | 9 m | The signal ended at the horizon |
| 7 | Second pad | 45 t, 30 m | The launcher is taller than the first pad takes |
| 7 | Second bay | 45 m, 4 m | The building and not the pad holds the flights back (3.6). The player who thinks ahead builds the bay so large that the parts of the next launcher fit too |
| 7 | Second downrange station | 9 m | A satellite is over one station for six minutes |
| 10 | Second stand, for a whole stage | 4,000 kN | Five engines on one frame, 3.3 MN together (BEN 7.11) |
| 10 | The first pad, built anew and larger | 300 t, 45 m | The capsule launcher weighs 265.7 t (BEN 7.11) |
| 10 | Training building | – | Pilots can join, and becoming one takes half a year |
| 11 | Deep-space station | 26 m | The Moon is a thousand times as far as a satellite |
| 13, 14 | Access for a crew on that pad, from which the hop leaves too | – | Somebody is to climb in |
| 15 | Transmitter | 10 kW | Where the planets are, in kilometers |
| 16 | The deep-space station, built anew and larger, then its receiver and its loop | 64 m, 20 K, 0.2 Hz | The Long Shot will pass out of reach |

**The range's own people** are the pad's crew: they run its station, and a boat brings back what comes down within 100 km of the pad (F).

**One launch site** in a campaign until Era III (CAM 2.7).

## 8.5 The calendar of the reference agency

Our script plays the ladder of CAM 2.4 on the people of document 5, with the flights and firings of CAM's own ledger (`flight_budget.toml`), three flights that are lost and two new engines built and fired after each. The agency publishes what lies within the year ahead of it, and keeps it. This is what tunes the standard pace (CAM 1.6).

| Rung | CAM | Our script | People |
|---|---|---|---|
| First static fire | January 1951 | January 1951 | 200 |
| First flight above 100 km | 1951 | February 1951 | 220 |
| First staged flight | 1952 | December 1951 | 254 |
| First guided flight | 1953 | October 1952 | 268 |
| **First orbit** | **1956** | April 1956 | 316 |
| The belts | 1956 | September 1956 | 322 |
| First delegated launch to orbit | 1957 | June 1957 | 344 |
| **First return from orbit** | **1958** | September 1958 | 368 |
| First flight past the Moon | 1959 | July 1959 | 392 |
| The crew capsule flies empty | 1959 | February 1960 | 398 |
| First person above the air | 1960 | April 1960 | 418 |
| **Capstone** | **1960** | September 1960 | 438 |
| First planetary echo | 1961 | December 1960 | 466 |
| **The Long Shot** can leave | July 1964 | ready in August 1961, and waits for its window | 468 |
| The big antenna with receiver and loop | before the crossing | April 1964 | 474 |
| **The crossing** | about 2006 | that of the window (CAM 2.9) | |

- **It is a program and never hesitates.** It books each work in the minute in which it can. A person loses weeks here and there, so the script should come out early rather than late.
- **Four rungs lie outside their year,** by three months at most: the staged and the guided flight, the empty capsule and the echo. The three that CAM 1.6 names lie inside.
- **1 January:** 1951: 200 people, 1953: 274, 1955: 280, 1957: 322, 1959: 370, 1961: 466. Between 1953 and 1955 hardly anything can be promised, because everything is being built. Those are the years in which a player founds and studies.
- **It leaves out** weather, held gates and the player's own detours, and it lumps the jobs of a pad into one before the flight and one behind it. `check_schedule.py` plays those rules exactly, for weeks and not for years.

## 8.6 Tracking stations

- **Where:** anywhere on land, on the globe of the Atlas. While the player moves the mark, the globe shows which part of the chosen path the station hears and for how many minutes, by its horizon and 10° of elevation (GNC-M17). The game has no borders that would be in the way (GDD 9.7).
- **What it hears** is worked out by the link budget of GNC-M16 from its antenna, noise and loop. No table of ranges stands here.
- **The big antenna's line** (CAM 2.7) is on the row of the Long Shot on the chart: the date on which it passes out of the present antenna's reach, the date on which the new one is ready, and the band of the crossing. The stop `out_of_reach` comes five years before (PAC 12.7), and it isn't early for everybody: the 64 m take 2.6 years at least, 3.5 with the 40 builders of the first day, and 6.4 with 200 people and all the Sites of 8.4. So the panel of the Long Shot's Commit has both dates too: when it passes out of the present antenna's reach, and when a larger one would be ready if it were begun that day.
- **The band of the antenna's date** (CAM 2.7, IFC 4.4) is what the promises that are open can still move. It begins on the day on which it would be ready if all of them were kept today, and ends on that on which it would be if all were missed. With no promise open the date has no band, because no job is longer or shorter by chance (1.7). This is the only date with such a band: everywhere else the forecast leaves promises out (5.3).
- **A station has no jobs and no line.** Several vehicles in its sky at once are heard at once, except by an antenna of 18 m and more, which follows one. Which one is the player's order in a list at the station, those with a crew first.

## 8.7 The recovery ship

- **A ship is a Site that moves.** Its place is a point at sea, set in the plan of a flight: "Where the ship waits". By itself that is the middle of the band in which the capsule comes down.
- **It makes 15 knots, 28 km/h,** so it covers about 650 km in a day. "The ship is in place" is a row of the gate of a flight that needs it, and its forecast knows when it will be.
- **It finds and lifts** what comes down within 650 km inside of 24 hours, if the capsule is no heavier than it lifts. Farther off it takes longer by the same speed. Two ships have an area each. So a ship grows by what it lifts, and whoever wants to cover more sea founds a second one (CAM 2.7).
- **How long until the next pass in reach.** From an orbit 220 km up, at 32.5°, a capsule waits at most 17 hours for a path that comes within 650 km of one ship at 25° N, and 19 if the ship lies at 30° N. It is 13 with two and 9 with three, in the Atlantic, near Hawaii and in the western Pacific at 25° N (our script). The document on the crew uses these for "a way home exists": the next pass comes before air, water or power run out.

## 8.8 For the crew

These are agreed with the author of the document on the crew, which owns what they do for a person.

- **The training building** belongs to the assembly building and is fitted to it (8.3), so the list of Sites in GDD 11.2 stays as it is. It has one place, the work `simulator`, and brings the crew `trainers` with 6 people. If none is there or under way when the player asks for the first pilots, that Commit books it too, with its hours in the panel, and their training waits for it. Its job `train` takes 48 h, one day, for each day of training: 180 days to become a pilot, 30 for a hop, 60 for an orbit.
- **An inquiry into a death** is the job `inquiry` of 4,480 h, at least 56 days, by a crew `board` of 10 people that exists only while one is open. All others have a little less in those weeks, by 5.1.

When the reference agency has the building, in September 1957, it has 346 people, of whom 6.0 are trainers, and a day of training takes a day. With 200 people and the same Sites it takes 1.7 days. Its pilots have their half year behind them when the Study of the cabin ends in June 1959, and train for the hop and for the orbit in the three months after it, while the first capsule with a cabin is being built.

## 8.9 The file of a launch site

CAM 2.7 and its ask A7 name what a launch site's file must hold. There are two files for each: one that people write, and one that a program makes from the game's own data of the Earth.

```toml
# packs/base/sites/launch/cape-canaveral.launch.toml
schema = "launch-site/1"
id     = "base.cape-canaveral"
name   = "Cape Canaveral"

[position]                          # CAM 2.7, appendix B.2
body      = "base.earth"
latitude  = "28.47 deg"
longitude = "-80.56 deg"
height    = "3 m"

[temperature]                       # monthly means from January on, with their source (SIM 06, THP-M8)
means  = ["…", "…"]                 # twelve, in K
source = "…"

[climate]                           # optional: a row that replaces the one of SIM 04
```

```toml
# packs/base/sites/launch/cape-canaveral.made.toml: written by a program, never by hand
clear   = [0, 0, …]                 # 360 numbers: km of open sea in each direction, from north over east
horizon = [0.1, …]                  # 36 angles: how high the land stands, every 10°
```

| What A7 asks for | How it comes about |
|---|---|
| Directions in which a launch may leave | `clear[a]` is the distance along the great circle from the site in direction `a` to the first land, beginning 20 km out so that the site's own coast doesn't count. A launch may leave in direction `a` if `clear` is at least 1,000 km there and in the two degrees to both sides |
| Where stages may fall | Where the area in which the stage comes down is sea, by the rule below. The plan works the area out, and the map of the Earth says what is sea. No list of zones |
| Where a capsule can be recovered | The same for its own area, and a ship in reach (8.7) |
| Horizon of its tracking station | The highest angle of the land in 50 km around, seen from 10 m above the ground, in each of 36 directions |

- **Land and sea** come from the Earth's own data (SIM 09, SRF-M1), so no file ever says where a coast is. A tile of 1° whose surface class is `sea` is sea, and one of `coast` is sea wherever the height grid has 0 m or less. All others are land, also where they lie under the level of the sea.
- **An area is sea if 1,000 stated points of it are.** The area is an ellipse around the place where the thing most probably comes down, with the half-axes `a` along the path and `b` across it, in which it comes down 99 times in 100 (F). Point `k`, from 0 to 999, lies `a × r × cos φ` along the path and `b × r × sin φ` across it, with `r = √((k + ½) ÷ 1,000)` and `φ = k × 137.508°`. So the points are spread evenly. Each is laid on the globe along the great circle from the middle.
- **Whose code it is:** `orbit/earth` writes it in `crates/helio-terrain`: whether a point and whether an area is sea, and the program that makes the second file. The first capsules that come down need the same. `release/sites` makes the files of its three launch sites with it.
- **To hold it against:** the range at Cape Canaveral [allowed directions from 37° to 114°](https://en.wikipedia.org/wiki/Eastern_Range). By our rule, from Cape Hatteras in the north and the Abacos in the south, it is 33° to 118° (our script). The made file may lie within 8° of the real one.
- **A launch in a direction that isn't allowed** isn't a warning but a line of the plan past its limit, "Falls on land", like any other (BEN 2.5). The player can go ahead with two actions. The simulation knows nobody on the ground, so the Record says where it fell and no more.
- **Sites inland** (CAM 2.7, Tyuratam and Woomera) come with `release/more-sites`. There the rule for stages needs land without towns in place of sea, and that is theirs to write.
- **The offsets of 3.1** put stand, building and pad around the position.

## 8.10 For whoever builds it

- **A kind of Site** is a pattern: a Site file as in BEN 5.3 and 3.2, whose values the player sets. What it costs stands beside the workforce, so that all prices of the agency lie in one folder:

```toml
# packs/base/campaign/founding.toml
schema = "campaign-founding/1"
id     = "base.founding"

[launch-pad]
pattern  = "base.pad"
hours    = "= 125000 h + 80 h * liftoff_mass / 1 t"
shortest = "300 d"

[launch-pad.values]                       # least, at the start, greatest, and which way is better (8.3)
liftoff_mass = { least = "5 t", start = "45 t", greatest = "500 t", better = "more" }

[launch-pad.fit.crew_access]              # what is fitted has a table each, and costs its hours only if it is fitted
hours    = "20000 h"

[launch-pad.fit.hydrogen]
hours    = "= 30000 h + 100 h * hydrogen / 1 t"
values   = { hydrogen = { least = "0 t", start = "0 t", greatest = "500 t", better = "more" } }

[tracking-station]
pattern  = "base.tracking-station"
hours    = "= 100 h * antenna / 1 m * antenna / 1 m"
shortest = "= 15 d * antenna / 1 m"

[tracking-station.fit.receiver]           # a station always has one, so founding it costs these hours too
always   = true
hours    = "= 8000 h * sqrt(1000 K / noise)"
values   = { noise = { least = "1000 K", start = "1000 K", greatest = "20 K", better = "less" } }
```

- **What stands under `fit`** can be changed at any time and by anything, and isn't paid for again when the Site is built anew. All other values are sizes, which grow by a quarter at most (8.1). A thing that is fitted later takes 90 days at least, or its own `shortest`, such as the 120 of the training building.

- **What the player founds** is kept in the World as the pattern's id, the values that differ from it, the sizes that it was last built with, its place, its name, the minute it was opened and whether it is closed. Without the sizes it could grow by a quarter again and again.
- **Founding, changing and opening again are entries** of the schedule, kind `site`, place `builders`, with the states of a `build`.
- **Two rows more for 1.6,** from the campaign on: 30, `waiting`, "Waits for {Site}. It opens on {date}.", which stands before row 13, and for a `build` that waits for its bay before row 28. And 31, `held`, "Held: {Site} is closed.", which stands before row 7.
- **Stores:** only nitrogen has a store in Era I (3.2). Propellants are always there, but for liquid hydrogen, which needs the storage of 8.3 at the stand or the pad. Without it the line says "This pad has no storage for liquid hydrogen." Stores that run out begin with depots and stations.
