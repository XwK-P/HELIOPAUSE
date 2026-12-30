# 02 Era I: Fire

Release 1 is Era I (GDD 11.2). This document designs it in full: what is open on the first day, what a Study opens and why, the order of firsts from the stand to the heliopause, the first two hours, the capstone, the Sites, the Long Shot, and what ships beside the campaign.

## Contents

- [2.1 The era at a glance](#21-the-era-at-a-glance)
- [2.2 What is open on the first day](#22-what-is-open-on-the-first-day)
- [2.3 Studies](#23-studies)
- [2.4 The ladder](#24-the-ladder)
- [2.5 The first two hours](#25-the-first-two-hours)
- [2.6 The capstone](#26-the-capstone)
- [2.7 Sites and launch sites](#27-sites-and-launch-sites)
- [2.8 Infrastructure satellites](#28-infrastructure-satellites)
- [2.9 The Long Shot](#29-the-long-shot)
- [2.10 Reference vehicles and reference Procedures](#210-reference-vehicles-and-reference-procedures)
- [2.11 Scenarios and the feel list](#211-scenarios-and-the-feel-list)
- [2.12 Free Flight](#212-free-flight)
- [2.13 The four Rules in a campaign](#213-the-four-rules-in-a-campaign)
- [2.14 Crew in Era I](#214-crew-in-era-i)
- [2.15 If release 1 must shrink](#215-if-release-1-must-shrink)

## 2.1 The era at a glance

**Can we get up, and get back?** (GDD 6.2)

| | |
|---|---|
| Protection removed | The air |
| The wait | Seconds on the stand, about nine minutes to orbit |
| Capstone | First crewed orbit and return (CAM 2.6) |
| Finale | The Long Shot's launch (CAM 2.9). It is not part of the capstone (GDD 6.9). |
| Worth flying by hand | Reentry (GDD 6.2) |
| Families | Twelve: five open on the first day and seven opened by Studies, with two technologies opened by Studies of their own |
| Length on a first play | 25 to 40 hours (target, GDD 8.8) |

The hours of a first play should divide roughly as follows. These are targets for the automated playthrough to tune against and for real players to confirm.

| Stretch | Rungs of CAM 2.4 | Hours |
|---|---|---|
| The stand and the first flights | 1 to 6 | 4 |
| Orbit, the belts and the first delegated launch | 7 to 9 | 5 |
| Coming back from orbit, and past the Moon | 10 and 11 | 7 |
| The crew: the capsule flown empty, the optional hop, the capstone | 12 to 14 | 8 |
| Radar, the window and the Long Shot's launch | 15 and 16 | 6 |
| The decades of tending to the crossing | | 2 |
| Detours, failures and designs of the player's own | | The rest |

## 2.2 What is open on the first day

Exactly the five families the game design document requires are open on 1 January 1951 (GDD 11.2). No sixth is added.

| Family | What the first hours need from it |
|---|---|
| Liquid engine | The supplied engine as a design the player can change, and any other engine the family allows, with wide bands |
| Tank and structure | Tanks, a thrust structure and fins |
| Guidance and avionics | Gyros, a timer, vanes or a gimbal, a cutoff command, and two small things described below |
| Recovery | Parachutes, flotation and a beacon |
| Instruments | Stand gauges, upper-air instruments, a radiation counter, a camera and attitude sensors |

**A battery and a range radio belong to guidance and avionics.** A sounding rocket needs electricity for minutes and a radio to the horizon, and neither the power family nor the communications family is open yet. So the guidance and avionics family must carry a one-use battery that lasts hours and a telemetry and command link that works within sight of the range. Anything that must last longer needs the power family, and anything that must be heard further needs the communications family. This is a requirement on the Articles document.

**Why no sixth family.** Each of the other seven answers a problem the player should meet first (CAM 1.3, rule 3), and the first two hours have no room for one more. The game design document also requires that the first complete flight need only these five (GDD 11.2).

**What holds a design back on the first day** is the Site and the bands (CAM 1.3, rule 6). The stand has a thrust rating. The pad is small. The agency has flown nothing, so every design that is not the supplied engine starts with wide bands, and the Margin Sheet shows what those cost in payload. Nothing on the Bench is greyed out for lack of progress.

## 2.3 Studies

Nine Studies belong to Era I: seven open a family and two open a technology that carries its own technology status label (GDD 6.7). Every prerequisite follows the rules of CAM 1.3. The hour is a target for an assisted first-time player on the reference path.

### Family Studies

| Study | Prerequisite in the Record | Kind | The problem the player has just met | Hour |
|---|---|---|---|---|
| Separation and fairing | A sounding flight that ran to its end, with its speed and mass at burnout in Heritage | Done and measured | The Margin Sheet shows that no single stage of this kind reaches orbit, however thin its tank. | 1 to 2 |
| Reaction control | A trace from above the air on which the vehicle's attitude no longer answers its fins or vanes | Measured | In the coast the vehicle tumbles, and nothing on the Console stops it. | 2 to 3 |
| Communications | A flight whose telemetry ended while the vehicle was still flying | Done | The trace on the Line stops at the horizon and the band opens out. The Why trace of anything that happened after it says "not observed". | 3 |
| Solid motor | A flight with a second stage | Done | Every upper stage so far has cost a liquid engine and its acceptance firing. A push that can wait and needs no plumbing is wanted for last stages, for braking far from Earth and for more lift at the pad. | 3 on |
| Power | An Article that worked above the air until its battery ran out | Done | The first satellite falls silent in days with everything on it healthy. | 5 to 6 |
| Probe bus | An Article of the agency completed an orbit | Done | The first satellite is an instrumented last stage. It cannot point, store a reading or be told anything. | 5 to 6 |
| Capsule and heat shield | A payload tracked into entry from above 100 km, recovered or lost, with its entry trace in Heritage | Measured | Coming down is harder than going up: the trace names the part that burned. | 4 to 7 |

- **The capsule Study accepts a loss.** A nose cone that broke up on the way down, with a trace to show where, satisfies it as well as one fished out of the sea (CAM 1.3, rule 4).
- **The solid motor is on no required path.** It is third in the game design document's order of things to drop (GDD 11.2). No reference vehicle on the ladder may depend on it, so that dropping it breaks nothing.
- **The rule is about the family, not about every small motor.** The solid motor family is a motor the player shapes: a stage, a last push, added lift. The small motors with fixed properties that the simulation team lists for escape, retrofire and separation (SIM 02, PRP-M14) are not of that family. Each belongs to the part that fires it and opens with that part: the escape motor with the crew cabin, whose Study covers the abort system, the retro motors with the capsule, and the motors that push two stages apart with the joint. None has a Study of its own. The slice's own vehicle already flies this way: its capsule comes with an abort system as a real part of the Article (GDD 12), and the real flight it is checked against carried an escape tower and fired three small retrorockets (SIM `missions/`).
- **The order is not fixed.** The prerequisites can be met in several orders. A player who flies a guided rocket over the horizon before staging one opens communications before separation.

### Technology Studies

| Study | Family and label | Prerequisite in the Record | The problem the player has just met | Hour |
|---|---|---|---|---|
| Crew cabin | Capsule and heat shield; flown | An uncrewed capsule of the agency recovered from orbit | The agency has the vehicle and the Procedure. The Record does not yet say a person would have lived. | 13 to 17 |
| Radioisotope generators | Power; flown | The power family is open, and Heritage holds the measured output of a solar array of the agency in sunlight above the air | The Margin Sheet of any probe planned for Jupiter shows the array it would need: sunlight there is 3.7 percent of Earth's (GDD appendix C.4). | 14 to 18 |

- **The crew cabin Study is how crews come after machines.** The game design document says crews fly after orbit and return have been shown without them (GDD 3.3). Making that a prerequisite in the Record needs no new rule. The technology covers the pressure cabin, the couch, the cabin suit, life support for hours to days and the abort system. A crewed suborbital hop then remains the player's choice before crewed orbit, as the game design document says.
- **The generator Study needs neither the capstone nor the lunar flyby.** A measured array states the problem, and a flyby does not. So a fast player may launch the Long Shot before flying a crew (GDD 6.9).
- **Nothing else in Era I is a Study.** Kerosene, hydrogen, storable propellants, turbopump cycles, gimbals and cutoff on measured speed are all designs inside open families (CAM 1.3, rule 5). Where one of them needs something the agency lacks, that thing is a Site expansion, such as storage for liquid hydrogen at the stand and the pad.

### What the families must allow

The game design document requires that power, communications and instruments allow a probe that works for decades and reads the crossing (GDD 11.2). From the simulation team's study of the escape probe, that means the following, as requirements on the Articles document.

| Family | Must allow | Source |
|---|---|---|
| Power | A radioisotope generator of the Voyagers' type (157 W and 37.7 kg when new, 80 W after 42 years) and a smaller unit of the SNAP-19 type. The solar cell and the batteries of the first satellites: a silicon cell of 1958 that gives 119 W from a square meter facing the Sun at Earth's distance, and silver-zinc and nickel-cadmium batteries. | SIM `missions/escape-probe.md`, section 6; SIM 06 |
| Communications | Telemetry that steps down to 2 bits a second, and the share of transmitter power left in the carrier as a design choice. A quarter of the power there keeps the reference probe in contact to its crossing. A tenth loses it at 131 au into a 70 m antenna. Both hold only while the station also sends to the probe. | The same study |
| Instruments | A plasma probe, a magnetometer, a low-energy ion telescope, a cosmic-ray telescope and a plasma-wave receiver, which are the five instruments that read the termination shock and the heliopause. An ultraviolet photometer, which finds the direction of the heliosphere's nose from beyond Earth's hydrogen glow. | SIM 08, "How the player knows"; SIM 14, WLD-M6 |
| Probe bus | Spin stabilization, and a switched-off spare of each electronic unit. In the study 85 percent of such probes still work after 45 years, against 30 percent without spares. | The same study |

**The first solar cells are worn down by the belts they help to find.** In the simulation team's figures the cell of 1958 loses a quarter of its power after 4 × 10¹² electrons per square centimeter, a hundredth of what the later kind of silicon cell stands (SIM 06). So the height of an early satellite's orbit decides how long it lives, and rung 8 tells the player why.

## 2.4 The ladder

The ladder is the team's reference order of firsts. It is the path the automated playthrough flies and the path the reference vehicles serve. It is never shown to the player as a list (CAM 1.2), and most rungs can be taken in another order.

Each rung names its answer key: the published real flight or the simulation team's reconstruction that an agent checks the rung against (GDD 2.6, question 4). Real dates are from GDD appendix C.6.

| # | First | Vehicle | Answer key | New for the player | Record gains | Reference date | Hour |
|---|---|---|---|---|---|---|---|
| 1 | First static fire | The supplied engine on the stand | SIM `missions/first-static-firing.md` | The Line, the band, the Call, a Commit Gate | A trace inside its band | January 1951 | 0:05 |
| 2 | First explained failure | The same engine, pushed past its limits on purpose | The same | The Why trace and the Last Good Moment | A tested limit, with the part and the moment named | January 1951 | 0:15 |
| 3 | First hand-over | The acceptance firing of the next unit | None needed: the reference is the player's own band | A certified Procedure, the Manifest | The first delegated run | February 1951 | 0:30 |
| 4 | First flight above 100 km | A one-stage sounding rocket on the supplied engine | The V-2 flight in SIM `missions/suborbital-mercury-redstone-3.md` | Launch weather, a band that narrows in flight, recovery | The first measured rows of the upper air in the Atlas | 1951 | 1:00 |
| 5 | First staged flight | A two-stage sounding rocket | None found yet (document 06) | Separation, ignition in free fall | Staging in Heritage | 1952 | 2:30 |
| 6 | First guided flight over the horizon | A guided suborbital rocket with an instrumented nose | Mercury-Redstone 3, 5 May 1961, for the path | Guidance, a downrange station, a payload tracked into entry | A measured miss, and an entry trace | 1953 | 3:30 |
| 7 | First orbit | A small launcher, with an instrumented last stage as its satellite | Sputnik 1, 4 October 1957 | Orbit, the first of the three walls (GDD 3.4) | An Article in orbit, and the high air measured by its decay | 1956 | 5 |
| 8 | The belts | A satellite with a radiation counter | Explorer 1, launched 1 February 1958 | Reconnaissance: an instrument finds a hazard nobody predicted | The radiation belts in the Atlas, before any crew crosses them | 1956 | 6 to 7 |
| 9 | First delegated launch to orbit | The small launcher with a weather satellite | None needed | A launch that leaves without the player | A route-ready ascent, and better launch forecasts | 1957 | 8 to 9 |
| 10 | First return from orbit | An uncrewed capsule on the capsule launcher | Discoverer 13, 11 August 1960 | Deorbit, entry at orbital speed, the recovery ship's search band | Heat shield and entry in Heritage. The crew cabin Study can begin. | 1958 | 10 to 13 |
| 11 | First flight past the Moon | An uncrewed lunar probe on the capsule launcher with an upper stage | Luna 1, launched 2 January 1959 | A path corrected on the way, a deep-space station, a little over a second of light time (GDD 6.3) | The solar wind measured beyond Earth's magnetic field, and a link measured at lunar distance | 1959 | 14 to 16 |
| 12 | The crew capsule flies empty | The crew capsule on the capsule launcher | None needed | Life support run for a whole flight, the abort system | Narrow bands on the vehicle a person will ride | 1959 | 17 to 20 |
| 13 | First person above the air (the player's choice) | The crew capsule on a suborbital booster | Mercury-Redstone 3: 187.5 km, 15 minutes 22 seconds | A named Crew member, the guarded switch, a seat in the vehicle | The first crewed flight, and a Crew member's first flight record | 1960 | 20 to 21 |
| 14 | **Capstone: first crewed orbit and return** | The crew capsule on the capsule launcher | Vostok 1, 12 April 1961 | Entry flown from the seat | The capstone and the bookmark | 1960 | 22 to 26 |
| 15 | First planetary radar echo | The deep-space station with a radar transmitter | The radar measurement of the astronomical unit in 1961 (SIM 14) | Knowing where the planets are, in kilometers | The astronomical unit to a few hundred kilometers | 1961 | 27 |
| 16 | **Finale: the Long Shot leaves** | An escape probe on the capsule launcher with two upper stages | Pioneer 10 for the path. The Voyagers for power, radio and instruments. | A Commit whose finding out is decades away | A machine on its way out, and a predicted crossing year kept as a Call | July 1964 | 28 to 33 |

### What is flown by hand and what is handed over

| # | By hand, if the player wishes | Handed over once it is certified |
|---|---|---|
| 1 and 2 | The count, the start and the cutoff | Nothing yet |
| 3 | Nothing, which is the point | The acceptance firing of every later unit |
| 4 | The Commit, and the parachute command | The same sounding flight with another instrument |
| 5 and 6 | Pitch from the Console, with the Copilot on any axis | Acceptance firings of each new stage, and the downrange station's passes |
| 7 | The last stage's ignition, at the moment the Line names | The ascent, after one clean flight |
| 8 and 9 | Nothing | The whole flight |
| 10 | The deorbit burn and the entry attitude, from a Console while a station can see the capsule | The ascent |
| 11 | The size of the correction, approved at a hold point | The ascent and the injection |
| 12 | The entry, from a Console | The ascent |
| 13 and 14 | Everything, from the seat. Reentry is the flight worth flying by hand in this era. | Nothing: the first flight of a Procedure with a crew aboard is always a first (GDD 7.3, item 8). The ascent may still run its certified Procedure under the player's own Commit. |
| 15 | Nothing. The first echo is a Call. | The radar sessions that follow |
| 16 | The launch Commit | Everything after it, on standing orders |

### Notes on the ladder

- **Two launchers, not one.** The game design document puts first orbit near hour five (GDD 8.8), and a launcher that can carry a capsule cannot be reached by then. The reference path therefore has a small launcher, grown from the guided rocket, and a capsule launcher that first flies at about hour ten. A player may design one launcher for both.
- **The first delegated launch comes before the capsule.** Orbit is certified by hour seven. Handing it over is the first large reward for prediction, it fills the slower hours of capsule development with launches the player does not have to fly, and it puts the weather satellite to work before any crew depends on a forecast.
- **The lunar flyby is reconnaissance for the Long Shot.** It is the first flight to correct its path on the way, the first to need a deep-space station, and the first to carry a plasma probe beyond Earth's magnetic field, which is where the agency's knowledge of the solar wind begins (CAM 2.9). The game design document calls it the stepping stone (GDD 6.2). One pass is a first contact and not yet a distance to the heliopause: that takes a year of wind readings, which the solar observatory supplies (CAM 2.8).
- **Rungs 12 and 13 are choices.** Flying the crew capsule empty narrows its bands before anyone rides it. In the simulation team's model a new launcher with typical ground tests is lost on its first flight in 45 percent of cases and on its third in 20 percent, so an uncrewed first flight decides who is aboard when a new design fails (SIM 10). The game says this through the bands on the Margin Sheet and never as a chance of success (GDD 5.6; appendix B.3, item 9). The suborbital hop is a first of its own, on the booster of the guided rocket.
- **Rungs 11 and 15 may come before or after the capstone,** and the Long Shot may come before it (CAM 2.9).
- **Timer cutoff against cutoff on measured speed** is the kind of design lesson the early rungs teach. In the simulation team's reconstruction, cutting the engine at a measured speed brings the splashdown error from 28 km to 7 km (SIM `missions/suborbital-mercury-redstone-3.md`). Both are designs in the guidance and avionics family. The player finds the difference as a band.

## 2.5 The first two hours

The game design document sets what each of four player types must have had within two hours, and four facts about the campaign that shape it (GDD 3.3). This section places them. Minutes are targets. The teaching document owns the guided steps themselves.

Three ways in must be offered before any play: begin a campaign, take a seat in a Scenario, or open Free Flight. Nobody is asked what kind of player they are.

### The campaign's first two hours

This is the path of a player who accepts every default and every offered reference.

| Minute | What happens | What it delivers |
|---|---|---|
| 0 to 1 | Begin. No form: every setting has a default (CAM 1.5). | |
| 1 to 4 | The stand, at night, with the supplied engine mounted. Three guided steps, each shown on the engine itself: read the Line and its band, make the Call on chamber pressure, arm. | The Line and the Call |
| 4 | One Commit Gate, and a short firing. Light, then sound. | Static fire within five minutes, which is signature moment 1 of GDD 1.5 |
| 5 to 7 | The trace against its band and the Call. The Bench opens and shows which limit this engine is closest to. | The first Call that lands inside its band, which is signature moment 2. Either can be shared as a replay. |
| 7 to 15 | The invitation to find where it breaks. The player frees one setting, makes the Call on when it will fail, and Commits. It fails. The Why trace names the part and the moment. Heritage gains a tested limit. | An explained failure within fifteen minutes, by the player's own choice |
| 15 to 22 | The Bench shows the reference sounding rocket as a finished design. One choice: which instrument rides. | A Margin Sheet read once, with one number that matters |
| 22 to 30 | The second engine unit needs its acceptance firing. The player has done this twice, the Procedure is certified, and the game offers to hand it over. The Manifest appears, three lines long, with the era's question at its head. | The first hand-over, and the Manifest |
| 30 to 45 | The clock jumps to launch day. Wind, the Call on peak height, two or three Commit Gates. | |
| 45 to 60 | The flight, the parachute, the recovery. The band narrows as the flight goes on. The Atlas gains its first measured rows. | A complete flight with Help on, inside the first hour. Its replay can be shared. |
| 60 to 75 | The separation and fairing Study is ready, and the Margin Sheet says why two stages are wanted. | A reason to go on |
| 75 to 95 | The third unit flies the same Procedure with another instrument, delegated, while the player lengthens the tank at the Bench. | A flight that leaves without the player |
| 95 to 120 | The longer rocket is a new block, so its flight is a first, on the player's own Commit. | A vehicle with one change of the player's own, flown |

### How the other three types differ

| Type | Where their two hours differ | Row of GDD 3.3 it meets |
|---|---|---|
| Builder-engineer | After the explained failure they stay at the Bench and shape an engine and tank of their own, and order a unit. While it is built they supervise the reference sounding flight. Their engine's first firing shows design truth: it is not quite the calculation. By the end their own vehicle has flown, or is on the pad with its acceptance firing handed over. | An engine and tank shaped on the Bench and fired, with a Margin Sheet from the first design. Their own design flown, in the campaign or in Free Flight. |
| Pilot | They take a seat first. The suborbital Scenario puts them in a generated cockpit, in which every switch works, within two minutes. The orbit and entry Scenarios follow. They open the campaign at about minute ninety and reach the first firing and the explained failure before two hours. | A seat in a reference vehicle within five minutes, and a hand-flown entry with the Copilot available |
| Director-automator | After the explained failure they open the firing Procedure itself, change one line, supervise one run of the change and hand the acceptance series over at about minute thirty. They supervise the sounding flight once, then publish a short series as a Commitment and let it run. | The era's question in view. A certified Procedure of their own, handed over and running without them. |

### The four facts, placed

| Fact of GDD 3.3 | Where the campaign keeps it |
|---|---|
| The first engine is supplied, with Heritage | CAM 1.5. Four built units, so nothing in the first hour waits on a build. |
| The first hand-over happens inside two hours, and the Manifest first appears then | Minute 22 to 30: the acceptance firing. A sounding flight is handed over by minute 95. |
| Orbit is not promised in two hours, and is available from the first minute as a Scenario | CAM 2.11, Scenario 3. In the campaign first orbit is rung 7, near hour five. |
| The first flights are uncrewed, and crews fly after orbit and return have been shown without them | Rungs 4 to 12, and the crew cabin Study (CAM 2.3) |

The explained failure is the player's own experiment and never an ambush. If hardware surprises are on and a unit happens to have a flaw, a failure may also come unasked, and the Why trace treats it the same way. The first two hours must not depend on that happening.

## 2.6 The capstone

**First crewed orbit and return** is achieved when the Record holds one flight with all of the following.

1. A vehicle with at least one named Crew member aboard completed at least one full revolution of Earth: 360 degrees swept about Earth's center in the inertial frame, from engine cutoff at insertion to the start of the deorbit burn.
2. The vehicle stayed above 100 km for the whole of that revolution.
3. Every Crew member aboard at launch was recovered alive: the recovery Procedure reached its end with each of them in the care of a Site of the agency.

What the condition leaves out, on purpose:

- **Who flew.** The flight may be hand-flown, supervised or mixed, with any Help (CAM 1.4).
- **Whether it was clean.** An override, a wrong Call or a trace outside its band does not void it. A capstone is not a certification.
- **The vehicle.** A crew recovered after leaving a damaged capsule has still come back.
- **Injuries.** The Chronicle records them. They do not void the capstone.

What does not count:

- A flight that came down before a full revolution. It is recorded as a first of its own, such as a crewed abort survived.
- A flight that was rewound, or flown in a Scenario, the Simulator or Free Flight.
- A flight on which a Crew member was lost. The Chronicle records what happened, an Inquiry opens, and the capstone is still ahead.

The bookmark is set at the moment condition 3 becomes true (GDD 6.9). The Chronicle records the capstone, the crew, the vehicle's serial number and the date.

**Answer key.** Vostok 1 on 12 April 1961, for one revolution with a recovery. The reference vehicle's flight is checked against the simulation team's reconstructions of ascent, orbit and entry, and not against the date.

## 2.7 Sites and launch sites

### Sites in Era I

The game design document lists the Sites of release 1: the test stand, the assembly building, the pad, the range and tracking stations, and a recovery ship (GDD 11.2). Founding and expanding them is done on the Manifest and paid in workforce time (GDD 7.4). The Sites document owns their costs. The campaign needs them in this order, each for a reason the player has just met.

| Site | From | Why then | It grows by |
|---|---|---|---|
| Test stand | The first day | The first five minutes | Thrust rating, run time, the propellants it can store, a second position |
| Assembly building | The first day | Serial numbers are built here | Bays and height, and from rung 10 on a building in which pilots train ([design of Sites, 8.8](../sites/08-the-sites-of-era-1.md#88-for-the-crew)) |
| Pad and range | The first day, as a small pad for sounding rockets | The first flight | An orbital pad for rung 7, crew access for rung 13, storage for liquid hydrogen if the player wants it, a second pad |
| Range tracking station | The first day | Telemetry to the horizon | Radar, receivers |
| Downrange tracking stations | Rung 6, after a signal is lost over the horizon | A satellite at 400 km is over one station for at most 6.2 minutes (SIM 05) | Number, antenna size, receivers |
| Recovery ship | Rung 6 | An entry misses by tens of kilometers, and the sea is large | What it can lift, and a second ship |
| Deep-space station | Rung 11 | The Moon and beyond | Antenna size, a radar transmitter for rung 15, receiver noise, and how narrowly it can track a carrier |

- **Each tracking station is a Site,** and a relay satellite is the other way to get coverage (CAM 2.8).
- **One pad sets the pace of an early agency.** In the simulation team's figures a pad of this period needs 28 days from one launch to the next, a scrub after loading closes it for 2 more, and a loaded rocket with bare oxygen tanks may be held for 2 hours at most (SIM 11). The pad and not the propellant limits such a site to about one launch a month. The reference path launches about twice a year in Era I (ours, `checks/check_flight_budget.py`), so one pad carries it. A second pad is the first Site expansion that buys flight rate, and a player who wants it has met the reason on the Manifest.
- **The big antenna.** The reference Long Shot needs a ground antenna of 64 to 70 m, a receiver at 20 K and a carrier loop of 0.2 Hz by its crossing year, and not before. A loop that narrow works only while the station also sends to the probe (GDD 6.10; SIM `missions/escape-probe.md`, section 6). All of it must be buildable with only release 1 installed (GDD 11.2). Nobody knows the crossing year to better than decades (CAM 2.9), but the probe's distance on any date is known to the kilometer, and each antenna holds the carrier out to a distance the link budget gives. So the Manifest shows the build's finishing date, with its band, beside the date on which the probe passes out of the present antenna's reach, and the planner's crossing band lies over both. A player who builds late is betting that the boundary is far. That one comparison is the tension of the middle decades, and it needs no new screen.
- **No date gates any Site work.** The simulation documents give the years in which real antennas and receivers came into service (SIM 05, GNC-M16). In a campaign those years belong to the Almanac. What a station can be given hangs on workforce time, never on the calendar (GDD 6.8). The design of Sites has it so ([8.1](../sites/08-the-sites-of-era-1.md#81-founding-changing-closing)), and document 06 asks the simulation team to confirm it.

### Launch sites

The player chooses the launch site from a list of real locations at different latitudes, and the list has a recommended default (GDD 9.1). The game design document leaves the list to this document (GDD 14.4), and the production plan builds three sites for release 1 (`release/sites`).

- **One launch site per campaign until Era III.** A second launch site may be founded when flight rate becomes the problem (CAM 3.3).
- **Sites are named by their place,** which the rule on real names allows. No facility, agency or program name is used (GDD 9.7).
- **Three sites must ship in release 1.** The others are the first thing to drop if the release must shrink (GDD 11.2).

| Order | Site | Latitude and longitude | Ground's eastward speed (ours) | Lowest inclination reached directly | Climate class (SIM 04) | What it teaches |
|---|---|---|---|---|---|---|
| 1, the default | Cape Canaveral | 28.47° N, 80.56° W | 409 m/s | 28.5° | Tropical and subtropical coast | The middle case. The real answer keys of Era I and II left from here, so reconstructions compare directly. Open sea to the east. Summer thunderstorms make launch weather matter from the first year. |
| 2 | Kourou | 5.24° N, 52.77° W | 463 m/s | 5.2° | Tropical and subtropical coast | The most help from Earth's rotation and the lowest inclinations, so it is the easy site for payload. Its tracking stations, recovery zones and weather are its own, and none of the real answer keys of Era I left from it. |
| 3 | Kodiak | 57.44° N, 152.34° W | 250 m/s | 57.4° | Middle latitudes, land and sea | The hard site for payload: about half the help from rotation, and no low inclinations. In exchange its satellites pass over most of the Earth, which is what a weather satellite wants. Layered cloud is common in its climate class. |

Beyond the first three, in the order they should be added:

| Site | Latitude and longitude | Why it is worth having | What it needs that the first three do not |
|---|---|---|---|
| Mahia Peninsula | 39.26° S, 177.86° E | The southern hemisphere and an open ocean | Nothing new |
| Tyuratam | About 46.0° N, 63.0° E | An inland site: stages fall on land, and capsules come down on land | Recovery on land, and drop zones on land |
| Woomera | 30.96° S, 136.50° E | A desert range in the south | The same |
| Alcântara | 2.32° S, 44.37° W | The nearest to the equator | Nothing new |
| Andøya | 69.29° N, 16.02° E | A polar site, beyond 65 degrees, with its own climate class | Nothing new |

Coordinates and their sources are in appendix B.2. The eastward speeds are from `checks/check_campaign_numbers.py`.

What each site file must hold, for `release/sites`:

- its position. Its climate row follows from its latitude and surface class, and a site file may replace it (SIM 04);
- its monthly mean temperatures, which the simulation team asks for in every launch site's file because its general formula reads 10 K or more too cold on some coasts (SIM 06, THP-M8);
- the directions in which a launch may leave, derived from the coast and terrain in the game's own Earth data, never typed from memory;
- where stages fall and where a capsule can be recovered, by the same derivation;
- the horizon of its tracking station.

**The site matters to the Long Shot.** An orbit reaches a departure direction only if its inclination is at least that direction's angle from the equator, and a site cannot launch directly to an inclination below its own latitude. The help from rotation is the equator's 465 m/s times the cosine of the inclination flown (ours).

| Window, and its departure direction in the study | Kourou | Cape Canaveral | Kodiak |
|---|---|---|---|
| July 1964, +10° | 458 m/s | 409 m/s | 250 m/s |
| October 1966, +32° | 394 m/s | 394 m/s | 250 m/s |

So a low site is never worse, its advantage shrinks as the departure direction moves away from the equator, and a high site pays about 150 to 200 m/s on every escape, which is a few percent of the mass its upper stages can send. The study's remark that a direction above the site's latitude costs payload is the same fact seen from one site (SIM `missions/escape-probe.md`). The planner must show the cost for the player's own site where the windows are compared, and not when the campaign is created, where nobody can use it.

## 2.8 Infrastructure satellites

The game design document names four kinds of infrastructure satellite and leaves it to this document to say which ship in release 1 (GDD 7.5, 14.4).

| Order | Satellite | What it changes | The problem that makes the player want it | In release 1 |
|---|---|---|---|---|
| 1 | Weather | Launch forecasts | A scrubbed launch, and a forecast band that says "no observations over the ocean" | Must ship |
| 2 | Solar observatory | Warnings: a flare seen at once, a particle storm about an hour ahead, the arrival of a solar shock one to four days ahead (SIM 08, SWX-M15). In a high orbit, the two readings the Long Shot's window needs (CAM 2.9). | The belts found at rung 8, and a window list on which every window looks the same | Must ship |
| 3 | Relay | Coverage: when a vehicle can be heard and commanded | An entry that happened out of sight of every station | Should ship |
| 4 | Navigation | Position and velocity estimates: 1.5 m and 0.05 m/s up to 3,000 km (SIM 05) | Long searches for a capsule | First to drop |

Rules for all four:

- **Each is an ordinary Article flown by ordinary Procedures.** What it changes is a forecast, a warning or a link, through the Atlas or the link model. It never grants a direct bonus (GDD 7.2).
- **None is ever an objective.** Each appears as the missing input named on a wide band (CAM 1.2).
- **The first delegated launch to orbit should carry the weather satellite.** A flight nobody watches then improves every flight they do watch.
- **They wear out.** Replacing them is delegated work that continues through the Long Shot's decades.

**The solar observatory is the Long Shot's reconnaissance.** Its warnings matter little in Era I and earn their place in Era II, when storms become dangerous to crews (GDD 6.3). Its other work matters at once. Flown in an orbit that rises beyond Earth's magnetic field and hydrogen glow, its plasma probe reads the solar wind for a year, which is the reading that first puts a distance on the heliopause, and its ultraviolet photometer finds the direction of the nose (SIM 14, WLD-M6). Without the first the planner's crossing band is centuries wide, and without the second it cannot tell a good window from a tail window (CAM 2.9). Both instruments are designs in the instruments family, and nothing about the satellite is special: any Article that carries them to such an orbit does the same.

Two things are open in the simulation documents. The launch forecast's error does not yet depend on whether the agency has weather observations (SIM 04), so a weather satellite would change nothing. And each warning names the source it needs, which are solar imaging, an X-ray monitor, a detector for fast protons, a coronagraph and a monitor 1.5 million km sunward of Earth (SIM 08), without saying which of them an agency of the 1950s can build as an instrument, or where each must fly. Document 06 asks for both.

The game design document's order of things to drop has navigation and relay satellites "as things the player builds" second (GDD 11.2). This document agrees and puts navigation first of the two.

## 2.9 The Long Shot

The Long Shot is the small probe launched on an escape trajectory as Era I's finale (GDD 6.10). The game design document fixes its rules: it has no private rules, its window is a real decision, it must still have power and a link when it arrives, the ground has decades to catch up, it is tended and not watched, and every release contains the whole journey. This section settles what the campaign adds.

### Which probe is the Long Shot

**The Long Shot is the first uncrewed Article of the agency whose flight plan, at the Commit for its escape burn, predicts that it leaves the Sun for good.**

- The Chronicle records it as a first, like any other, and that entry is all the title is. It gives the probe no rule of its own.
- The title is given at that Commit and never moves. A Long Shot that misses Jupiter and falls back is still the Long Shot. Later probes are escape probes. The game design document already says what the coda follows if the Long Shot was lost or has not crossed (GDD 6.11).
- The player may rename the Article. The Chronicle keeps both names.
- The stage that sent it escapes too, on nearly the same path. It is not an Article with a flight plan of its own, so it takes no title. It is simulated like everything else and can be found.

### What it needs, and what it does not

It needs the probe bus, power, communications and instruments families, and radioisotope generators (CAM 2.3). It does not need the capstone, because a gate never acts on physics (GDD 6.9). The reference path puts it after the capstone for honest reasons: its launcher is the capsule launcher, and the agency does not yet know enough to aim it or to choose its window.

### What the agency should know before it chooses a window

Four readings turn the window from a guess into a decision. None is a gate. Each is a band the planner shows, wide until something is measured.

| Reading | Without it | How the agency gets it |
|---|---|---|
| Where Jupiter is, in kilometers | The 1951 value of the astronomical unit may be wrong by −136,000 to +76,000 km (SIM 14). At Jupiter's distance that is several times as much, so the aim band at the flyby is wide and the corrections are costly. | Rung 15: a radar echo from a planet narrows it to a few hundred kilometers. Tracking the lunar probe helps too. |
| How far the boundary is | From 1 January 1955 every campaign holds the published theory, which puts the heliopause 200 to 2,000 au out. From that alone the planner's crossing band is more than 300 years wide (SIM 14). | A plasma probe that reads the solar wind beyond Earth's magnetic field for one year. Rung 11 makes first contact and the solar observatory completes the year (CAM 2.8). The band is then 63 years wide. |
| Which way the nose points | The planner must use one shape for every direction (SIM 14). Every window then shows nearly the same band, and the choice between a crossing in 2006 and one in 2055 is blind. | An ultraviolet photometer beyond Earth's hydrogen glow, which finds the direction to about 10 degrees (SIM 14). The solar observatory carries one. |
| How hard Jupiter's radiation is | "No data" until something passes (SIM 14). | The Long Shot itself. A second probe then knows the dose before it chooses its pass. Document 06 asks whether a ground antenna that hears Jupiter's radio noise gives a first wide estimate. |

### The band on the crossing year

The game design document requires the planner to show the predicted crossing year with its band before the Commit (GDD 6.10). It is the one band the planner draws anywhere: the range that holds the truth 99 times in 100, computed from the agency's own estimate of the heliosphere. The simulation team gives it for the larger probe of its study on a good window, which truly crosses 36.5 years after launch on average (SIM 14, "The edge of the heliosphere"). The last column reads those years on the reference window and is ours.

| What the agency knows | Crossing, years after launch | Width of the band | Read on a launch in July 1964 |
|---|---|---|---|
| The theory of 1955 only | From 5 years to not within 1,000 au | Over 300 years | No year can be named |
| The solar wind near Earth, measured for one year | 20 to 83 | 63 years | 1984 to 2048 |
| The same, and this probe has crossed the termination shock | 26 to 48 | 22 years | 1990 to 2012 |
| For a later probe: an earlier one has crossed the heliopause | 29 to 46 | 16 years | 1994 to 2010 |
| One year before this probe crosses | 35.5 to 41.6 | 5.5 years | 2000 to 2006 |

No moment before the crossing gives a band of two to three years. The game design document said so until it was corrected to the figures above on 26 December 2026. The study does not give this table for the smaller reference probe, whose flight is longer, and document 06 asks for it.

Three things follow for the campaign.

1. **The window is still a real decision, because the order of the windows is known far better than any date.** The error in the distance is shared by every window (SIM `missions/escape-probe.md`). Once the nose has been found, the planner can say that July 1964 crosses decades before April 1961, while it cannot say within thirty years when either will. The window list must therefore show each window's difference from the selected one, with the band of that difference, and not only two wide bands side by side. Document 06 asks the simulation team for that band.
2. **The probe is built for a date nobody knows.** One generator of the reference type falls to the 60 W a working transmitter needs about 60 years after launch, and two do so after about 100 (ours, a steady yearly loss through the study's two points). One generator covers the true crossing and the middle of the band, and leaves the probe silent if the boundary lies in the band's late part. A second covers the whole band and adds 37.7 kg to a probe of about 260 kg, which the launcher pays for in launch energy, and so in years of flight. The Margin Sheet must show the probe's power at the early edge, the middle and the late edge of the band, so the player sees which part of the band the probe can report from. The reference probe carries one generator.
3. **The crossing year is a Call that is offered twice, and the Record keeps both.** The first is at the Commit, with a band of two generations. The second is when the probe has crossed the termination shock, which is a first of its own and cuts the band to 22 years. In the last year the band is five to six years wide, and what remains is the Call at each false edge (the table under "Tending it"). The gap is never scored (GDD 5.4). What the player sees over the decades is their own prediction growing sharp.

### The window

A window to Jupiter opens every 399 days, and each sends the probe about 30 degrees further around the sky (SIM `missions/escape-probe.md`). The planner must list at least the next eight windows, so that the tail windows and the good ones beyond them are seen together. For each it shows the launch energy, the departure direction against the launch site's latitude, the predicted crossing year with its band, labeled speculative down the tail, and the difference from the selected window.

These rows are from the simulation team's study, for the true mean shape of the heliosphere. They are what is true in the game's world, which the team needs in order to place the reference path. They are not what the planner shows in 1964, which is the agency's estimate with its band. "Larger probe" is the study's Voyager class and "smaller probe" its Pioneer class, which is the size of the reference probe.

| Window | Least launch energy, km²/s² | Departure direction | Angle from the nose | Larger probe crosses | Smaller probe crosses |
|---|---|---|---|---|---|
| December 1957 | 77 | +3° | 84° | 1996 | 2011 |
| January 1959 | 77 | −13° | 112° | 2005 | 2026 |
| March 1960 | 81 | −25° | 143° | 2027 | 2056 |
| April 1961 | 84 | −29° | 175° | 2048 | 2055 |
| May 1962 | 85 | −25° | 127° | 2029 | 2021 |
| June 1963 | 81 | −6° | 104° | 2009 | 2009 |
| **July 1964** | **82** | **+10°** | **67°** | **2002** | **2006** |
| August 1965 | 88 | +26° | 30° | 2001 | 2009 |
| October 1966 | 91 | +32° | 7° | 2002 | 2016 |

The departure direction and the angle from the nose are the study's, for the larger probe. The other classes leave Jupiter in a direction that differs mostly by 25 to 35 degrees, which is why the smaller probe's years do not follow the same order. Dates down the tail are speculative: for the larger probe in April 1961 the study gives 2048, between 2023 and 2116, and that band stays as wide when the distance toward the nose is known, because only a crossing down the tail reads the tail.

**The reference window is July 1964.** It has the shortest flight of any window in the study for the smaller probe, its crossing is inside what a 64 m antenna can hear, and it gives Era I its last lesson: an agency standing in 1960 with a finished launcher, and a photometer that has found the nose, sees four windows in a row that are worse than waiting (CAM 1.6).

### The reference probe and its launcher

The shipped reference probe must keep power and a link to the crossing on a good window (GDD 6.10). It is the smallest probe that works in the simulation team's study.

| Item | Value | Source |
|---|---|---|
| Size | That of Pioneer 10. For sizing the launcher this document uses 260 kg. | The study; the mass is ours, a working figure |
| Power | One generator of the Voyagers' type: 157 W new, 80 W after 42 years. A working transmitter needs 60 W. | The study |
| Radio | 8 W at 2.3 GHz into a 2.74 m dish, with steps of 16, 8, 4 and 2 bits a second, and a quarter of its power in the carrier | The study |
| Pointing | Spin-stabilized. Turning costs 1.7 g of hydrazine per degree. Beyond 100 au it points at the Sun and loses 0.2 dB. | The study |
| Spares | A switched-off spare of each electronic unit | The study |
| Instruments | Plasma probe, magnetometer, low-energy ion telescope, cosmic-ray telescope, plasma-wave receiver | CAM 2.3 |
| Launch energy | Up to 93 km²/s², the limit of the study's smaller class. The window's least is 82. | The study |
| Jupiter pass | No closer than 2.84 Jupiter radii, the pass Pioneer 10 flew and outlived by 29 years. Its shielding and parts are chosen for that dose: 46 krad behind 2.74 g/cm² of aluminum. | The study |
| Flight | Leaves in July 1964, passes Jupiter within two years, and crosses in about 2006, 42 years after launch. The signal is then 15 to 19 hours old. | The study |

**The distance of the pass is the player's choice, made blind.** A closer pass is a faster flight and a larger dose, and before the first pass nobody knows how large (SIM 14). In the study's table for the larger probe, a pass at 2.7 Jupiter radii crosses after 34.1 years with 46 krad behind 2.74 g/cm² of aluminum, and one at 10 radii after 40.3 years with 3.9 krad. A probe built from ordinary parts should stay outside 9 radii. The reference probe is the team's design, and the team knows the answer. A player's own first probe meets the question honestly: the dose line of its Margin Sheet says "no data". The study does not give the smaller probe's flight time for a distant pass, and document 06 asks for it.

**The reference launcher is the capsule launcher with two upper stages.** The mass that must reach a 185 km orbit for a probe of 260 kg is ours, by the rocket equation, with no allowance for burn losses or an adapter. The speed to add comes from the same formula that reproduces the study's table.

| Launch energy, km²/s² | Speed to add | Two storable stages | One hydrogen stage |
|---|---|---|---|
| 82, the least for July 1964 | 6.47 km/s | 3.5 to 5.3 t | 2.2 t |
| 93, the reference | 6.85 km/s | 4.2 to 6.7 t | 2.7 t |

The range for storable stages runs from good ones (310 s, a tenth of each stage structure) to poor ones (285 s, 12 percent). So a capsule launcher that lifts five to seven tonnes to low orbit sends the reference Long Shot without hydrogen, and a builder who masters hydrogen needs less than three. The nearest real stack in the study, an Atlas-Centaur with a solid last stage, sends 218 kg to the reference energy.

The tracking equipment matters as much as the rocket. In the study the station of the late 1950s loses the carrier 0.3 au out. The station of 1964 holds Pioneer's radio to 4.8 au, which is enough for Jupiter only while the Earth is on the near side of the Sun. With a quarter of the power in the carrier, as in the reference probe, it is 7.6 au, which is always enough. The player meets this with the lunar probe at rung 11.

### Tending it

The Long Shot is tended, not watched (GDD 6.10). For it, Run Ahead stops only for the decisions below, for a caution, and for what the instruments find. A cruising probe tests the daily means of its readings, so it stays in the fastest regime of time and still raises a warning within about a week of the termination shock and within days of the heliopause, and a warning stops the clock (SIM 14, WLD-M9). Run Ahead cannot carry the player past either. Every decision has a default: the reference standing orders already contain an answer, and a player who goes ahead accepts it. A player who never opens the code view must be able to make every one of them (GDD 11.2).

| When | The decision | If it is not made |
|---|---|---|
| Weeks after launch | The first correction, from the ground's tracking | The aim at Jupiter stays as wide as the launch left it |
| Months before Jupiter | Keep or move the distance of the pass, on what tracking says about the aim. Close is fast, and the dose is unknown. | It flies wherever the launch and the first correction left it |
| At Jupiter | Nothing: more than half an hour away by light, it runs on standing orders (GDD 6.10) | The same |
| Every few years | Turn the dish to keep Earth in its beam, spending hydrazine | The link fades as Earth drifts out of the beam |
| As the signal weakens | Step the data rate down, and choose what is sent | Silence, well before the boundary |
| Before the probe passes out of the present antenna's reach | Build the antenna and the receiver that can hear it (CAM 2.7). The date is known, and whether the boundary lies before it is not. | Nobody is listening |
| At the first sign of age | Switch to the spare transmitter, receiver or computer | The unit fails in service. If the orders cannot switch, that is the end. |
| As power falls toward 60 W | Which instruments stay on | The bus sags and the transmitter stops |
| At the termination shock | Which instruments get the few bits there are. The second Call on the crossing year, with a band cut from 63 years to 22. | A step in one trace, or none |
| In the last half astronomical unit | The false edges: two or three thin regions where the particles change as if the probe were outside, and the plasma density does not (SIM 08). "Is this it?" is a Call. | A crossing read on one instrument, perhaps in the wrong year |

- **An untended probe is not a failure.** With no orders after launch it falls silent somewhere short of the boundary, coasts on, and crosses unheard. A crew may find it in Era V and learn then what happened to it. The Record must word this as what it is.
- **The default orders are the same Procedure the player can read.** Nothing saves the Long Shot quietly (GDD 6.10).
- **This is where an automated run must lose something by not deciding** (GDD 13.1, risk 9). The weekly playthrough flies three copies of the reference probe: tended by the reference decisions, left on the default orders, and left with no orders after launch. The three crossing reports must differ: several instruments and a firm date, then one instrument and a doubtful date, then nothing. If the first two come out the same, tending has become upkeep and the design has failed. The three cruises cost the budget almost nothing (document 05).

### The decades with only release 1 installed

With only release 1 installed, Run Ahead carries the player from 1964 to the crossing (GDD 11.2). No decade may be only waiting, and no chore may be invented to fill one.

| Stretch | What can stop the clock |
|---|---|
| 1964 to 1966 | The corrections and Jupiter: two sessions |
| The later 1960s | A second escape probe on a window of 1965 to 1969, which leaves in another direction and passes Jupiter knowing the dose. A second crossing is a second point on the heliosphere's shape, and it may come first. Whichever probe crosses first cuts the band of every later probe from 63 years to 16 at its launch (SIM 14). Satellites replaced by delegated launches. |
| The 1970s | The good windows of 1976 to 1979 for a larger probe, and the tail windows before them: a crossing down the tail is the only reading of how long the tail is (the study). The antenna, if the player builds early. |
| The 1980s and 1990s | The antenna and its receiver. The termination shock, and the second Call. The spare. The data rate. |
| The last years | Power, the falling wind speed that brings the band to five or six years, the false edges, the crossing. Then the Chronicle, read back from 1951. |

That is about a dozen stops and an hour or two at the desk (target). The crossing belongs to whichever of the player's machines reads it first (GDD 6.10), which gives the second probe its point.

### The Long Shot across the releases

| Era | What the Long Shot is |
|---|---|
| I | A prediction with a year on it, and a band two generations wide |
| II | A line on the Manifest that passed through the same solar storms the crews hid from |
| III | One more machine that runs without the player. Its standing orders are the oldest Procedure still in service. |
| IV | On the reference calendar, the termination shock and then the crossing, read by an agency whose attention is on Mars |
| V | The evidence that narrows the crew's own last Call, and then a place to go (CAM 3.5) |

## 2.10 Reference vehicles and reference Procedures

Release 1 should ship a vehicle to fly each reference Procedure, the slice's vehicle among them, and a satellite launcher with a satellite (GDD 11.2). Importing one into a campaign is Help, it needs its families open, and it arrives with no Heritage (GDD 8.1, 11.2). In a campaign each therefore appears exactly when the player could have designed it.

The names below are working titles. Shipped names are the game's own and must pass the content build's check against real marks (GDD 9.7; TECH 06). The ids already used in the architecture documents are kept.

| Reference vehicle | What it is | Families it needs | Reference Procedures | Rung |
|---|---|---|---|---|
| The supplied engine | The one small engine the agency starts with | Open on the first day | Static fire (`base.static-fire`). Acceptance firing. | 1 to 3 |
| Sounding rocket | One stage on the supplied engine, with a parachute and one instrument | Open on the first day | Uncrewed sounding flight | 4 |
| Two-stage sounding rocket | The same with a second stage | Separation and fairing | Staged sounding flight | 5 |
| Suborbital booster with capsule (`base.first-hop`) | The slice's vehicle (GDD 12) | Separation and fairing, reaction control, capsule and heat shield, with the crew cabin | Suborbital ascent (`base.first-hop-ascent`). Entry and splashdown (`base.first-hop-entry`). | 6, 13 |
| Small launcher and its satellite | The satellite launcher the game design document asks for. Its first satellite is an instrumented last stage. | Separation and fairing | Ascent to orbit | 7 to 9 |
| Weather satellite | The first payload of a delegated launch | Probe bus, power, communications | None of its own | 9 |
| Capsule launcher | Five to seven tonnes to low orbit (ours, CAM 2.9) | Separation and fairing, reaction control | Ascent to orbit | 10 to 16 |
| Orbital capsule | Uncrewed, then with the crew cabin | Capsule and heat shield, reaction control, power, communications | Deorbit, entry and splashdown | 10, 12, 14 |
| Lunar probe (`base.lunar-probe`) | A flyby probe with a plasma probe, a magnetometer and a camera | Probe bus, power, communications | Uncrewed lunar flyby (`base.moon-flyby`) | 11 |
| Escape probe (`base.longshot`) | The reference probe of CAM 2.9 | Probe bus, power with radioisotope generators, communications | Escape trajectory with a Jupiter assist. Standing orders (`base.longshot-orders`). | 16 |

- **The six reference Procedures of GDD 11.2 are all here:** the sounding flight, the suborbital flight, ascent to orbit, deorbit with entry and splashdown, the lunar flyby, and the Long Shot's escape with its standing orders.
- **Three more should ship,** because the ladder hands them over: the acceptance firing, the planetary radar session, and the disposal of a satellite at the end of its life.
- **No reference vehicle on the ladder uses a motor of the solid motor family** (CAM 2.3). The fixed small motors of a capsule or a joint are not of that family, and the reference capsules carry them.
- **The escape probe is a design. The Long Shot is a first in the Chronicle.** A player's own probe can be the Long Shot, and the reference probe flown second is an escape probe.
- **The supplied engine and the slice's booster are different engines.** The simulation team's first firing is a 93 kN engine, and its suborbital reconstruction flies on about 350 kN (SIM `missions/`). In the campaign the suborbital booster's engine is one the player has developed by rung 6, or the reference one.

## 2.11 Scenarios and the feel list

A Scenario is a saved starting situation made of the five nouns (GDD 2.2). Release 1 should ship at least the six the game design document lists, and the production plan asks for a Scenario for every moment on the feel list (GDD 11.2, 10.4; production plan, section 7). The production plan owns the feel list. This table shows that its ten proposed moments can each start from a Scenario.

| # | Scenario | Starts | For | Feel-list moment it starts (production plan, section 7) |
|---|---|---|---|---|
| 1 | A static fire on the stand, with one Call | The stand at night, engine mounted | Everyone | 1, the first static fire. 2, the first Call inside its band. |
| 2 | The suborbital flight, cold panel to splashdown | The seat, two minutes before launch | Pilot | 4, the guarded switch with a crew aboard |
| 3 | Ascent to orbit, with the Copilot from the first minute | The seat on the capsule launcher | Pilot, launch-watcher | 5, cutoff, silence and sunrise |
| 4 | Entry from orbit to splashdown | In orbit, twenty minutes before the deorbit burn | Pilot | 6, reentry on needles through the blackout |
| 5 | A failed flight to diagnose | The Record of a lost ascent, with its Why trace and Last Good Moment | Builder-engineer | 3, a failure explained with the Why trace |
| 6 | The hand-over: certify an ascent, then watch it leave | The Console, one flight before certification | Director-automator | 7, the first launch that leaves without you |
| 7 | The window | 1960, a finished probe and launcher, the planner's list of windows | Director-automator | 8, the Long Shot's departure for Jupiter |
| 8 | The step | A Long Shot three decades out, the termination shock a few weeks ahead | Launch-watcher | 9, the termination shock as a step in the data |
| 9 | Last watts | The last five years before a crossing, then the crossing and the Chronicle | Director-automator | 10, the crossing, and the Chronicle of that whole campaign |

Scenarios 1 to 6 are the game design document's. Scenarios 7 to 9 are added for the feel list.

- **Scenario 9 must be cut from the automated playthrough's own save,** so that the Chronicle the executive producer reads is that of a real campaign of several decades and not a written sample (GDD 10.4).
- **Two more may ship:** a lunar flyby that is one correction short, for the lesson that a planned path is corrected on the way, and a launch day with a live forecast, for go and no-go.
- **Every Scenario is also a regression test** (GDD 10.1), and each names the answer key of the rung it comes from (CAM 2.4).

## 2.12 Free Flight

Free Flight is a sandbox on any date with everything in the installed releases unlocked, under the same Laws. Hardware surprises are off by default, there is no workforce, it keeps its own Record, and nothing in it enters a campaign (GDD 11.2). The game design document leaves the rest to this document (GDD 14.4).

1. **Dates.** Any date for which the game has an ephemeris may be chosen as the start. The Sun follows its record where one exists and the seed afterward, as in a campaign (GDD 6.8).
2. **Capacity is free.** Builds and Site works are immediate, stores are full, and every family and technology in the installed releases is open. There are no Studies, no workforce, no Commitments and no grounding by Inquiry.
3. **The Laws hold** (GDD 8.1). Mass, propellant, heat, loads, consumables, dose and light-time delay apply exactly as in a campaign.
4. **The Atlas starts complete.** One setting gives "the Atlas as of this date" instead, from the simulation team's dated table (SIM 14), for players who want the Mars of 1965 with its wide bands.
5. **Start anywhere a vehicle can physically be:** a stand, a pad, an orbit, a cruise, an approach. The starting state is saved with the flight.
6. **The four Rules can be set.** Hardware surprises are off by default and can be turned on. Navigation errors are on. Permanence is off. Pace has no meaning without a workforce.
7. **Everything else works:** the Line, the Call, Commit Gates, the Why trace, certification and hand-over, all in Free Flight's own Record. A player can learn the hand-over here.
8. **Any moment can be saved as a Scenario** and shared (GDD 7.11).
9. **Free Flight has no eras, capstones or bookmarks.** A crewed orbit flown here is a flight and nothing more.
10. **A world that is not yet landable behaves as in a campaign** (CAM 4.5). Free Flight unlocks what is installed and nothing beyond it.

A Free Flight design enters a campaign as any shared file does: once its families are open, with no Heritage (GDD 7.11).

## 2.13 The four Rules in a campaign

The four Rules and their defaults are the game design document's (GDD 8.1). This is what each means for Era I's content, so that the game can say so when a player changes one.

| Rule | Default | What turning it the other way does to Era I |
|---|---|---|
| Permanence | Off | On: a loss stands, and a bookmark opens only as a new campaign (GDD 6.9). The first crewed launch becomes a decision that cannot be taken back. |
| Hardware surprises | On | Off: a static fire has almost nothing left to teach (GDD 8.1), so acceptance firings lose their reason and rungs 1 to 3 become a formality. The game should say so when it is turned off. Tests made while it is off teach the Record nothing about hardware. |
| Navigation errors | On | Off: corrections shrink to burn errors and what the Atlas has wrong. Rung 15 keeps its point, because the astronomical unit is the Atlas's error and not a navigation error. |
| Pace | Standard | CAM 1.6. It moves the calendar and nothing else. |

The whole Sun from the seed is chosen with the seed and is not a Rule (GDD 8.1). With it on, the reference calendar's remarks about the solar cycle no longer apply, and nothing else in this document changes.

## 2.14 Crew in Era I

Release 1 has named pilots and flight controllers (GDD 11.2). The Crew document owns how people join, train and are grounded (GDD 7.6, 14.4). The campaign needs the following from it.

- **Flight controllers from the first firing.** Their callouts are the hints of GDD 8.3.
- **Pilots in time for the crew cabin Study,** so that a crew exists when the capsule does.
- **A crew's first flight is always a first** (GDD 7.3, item 8), so rungs 13 and 14 run only on the player's own Commit, and no waiver is offered.
- **The way home on every crewed flight plan,** from the first (CAM 1.9).
- **No crew is lost unannounced** (GDD 5.12). The abort system of the crew cabin is a real part of the Article, and each abort has its own Commit Gate with a limit that expires.
- **A loss opens an Inquiry and grounds what the Inquiry covers** (GDD 7.6). The campaign cannot be lost by it: the capstone is still ahead, and the workforce has a floor (GDD 7.4).

## 2.15 If release 1 must shrink

The production plan owns the order in which things are dropped (GDD 14.4), and the game design document gives the starting order: launch sites beyond the first three, navigation and relay satellites as things the player builds, the solid motor family, and spoken voices (GDD 11.2). This is what the campaign can give up after those, least costly first, and what it cannot.

| Order | What goes | What is lost |
|---|---|---|
| 1 | The two Scenarios marked "may" in CAM 2.11 | Nothing on the feel list |
| 2 | The planetary radar rung, with the astronomical unit narrowed by tracking the agency's own probes instead | One kind of Site work |
| 3 | The crewed suborbital hop as a reference Procedure in the campaign. The slice's vehicle and its Scenario stay. | A choice on the ladder |
| 4 | The second escape probe as a reference design | The lesson about the heliosphere's shape, until a later release |
| 5 | Three of the Long Shot's tending decisions: the flyby distance, the turns of the dish, and the false edges | Depth in the last chapter. The seven that remain are the correction, Jupiter, the antenna, the spare, the data rate, power, and the shock. |

Never dropped from the campaign: the supplied engine and the first explained failure, the first hand-over, a delegated launch to orbit, the capstone as CAM 2.6 states it, the Long Shot with a real window and real tending, and the crossing reached by Run Ahead. These are the game design document's own list (GDD 11.2), applied.
