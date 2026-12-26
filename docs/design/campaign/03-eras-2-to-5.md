# 03 Eras II to V

Releases 2 to 5 add one era each (GDD 11.1). This document designs them in outline. Each era will get a pass as detailed as document 02 when its release is planned.

## Contents

- [3.1 What is fixed now and what is not](#31-what-is-fixed-now-and-what-is-not)
- [3.2 Era II: Moon](#32-era-ii-moon)
- [3.3 Era III: Cadence](#33-era-iii-cadence)
- [3.4 Era IV: Worlds](#34-era-iv-worlds)
- [3.5 Era V: Heliopause](#35-era-v-heliopause)

## 3.1 What is fixed now and what is not

Five things about each later era are fixed by this document, because release 1 has to be built so that they remain possible.

1. **The capstone,** as an exact condition in the Record (CAM 1.4).
2. **The session no earlier era had** (CAM 1.8).
3. **The flights worth flying by hand,** and how each differs in the hand from every flight before it.
4. **The reconnaissance that comes first,** as readings the Atlas lacks.
5. **The decision the game design document assigns to this document for that era:** how far work in a suit goes (Era II), which Consoles command what (Era IV), and the way home (Era V).

Three things are first proposals.

- **The ladders.** Each is the team's reference order of firsts and the list that the flight budget counts (document 05). None is ever a screen (CAM 1.2).
- **The Studies.** Each follows the rules of CAM 1.3. The prerequisites will be fixed when the era's Articles are designed.
- **The decades.** The reference calendar beyond Era I is a guess for the Sites document to tune.

Every answer key named here is a real flight from GDD appendix C.6, or one of the simulation team's reconstructions in SIM `missions/`.

## 3.2 Era II: Moon

**Can we go somewhere and land?** (GDD 6.3)

| | |
|---|---|
| Protection removed | Earth's magnetic shelter |
| The player leaned on | The ground watching every minute, and an ocean underneath |
| The wait | Days |
| Capstone | First crewed lunar landing and return (CAM 1.4) |
| Worth flying by hand | The first docking, and the lunar descent |
| Session new in this era | An arrival (CAM 1.8) |
| Landable world added | The Moon |
| Reference calendar | The 1960s |

### What is new in the hand

| Flight | What the hand does | Why no flight of Era I was like it |
|---|---|---|
| The first docking | Closes on another vehicle at centimeters a second, in a place where thrusting toward the target does not bring it closer for long | Every flight of Era I had one vehicle and the Earth. This one has a second vehicle, and the only numbers that matter are measured from it. |
| The lunar descent | Brakes from orbital speed to a stop at a chosen spot in about twelve minutes, with propellant as the clock | An entry of Era I gave its speed to the air and could land anywhere on an ocean. Here nothing helps, the ground is rock, and a go-around costs the landing. |

Rendezvous and docking is the steepest wall in the genre, and the teaching document owns its path (GDD 3.4, 8.5). The campaign's part is the order: the first docking happens in Earth orbit, with a way home under it, long before the docking that brings a crew back from the Moon.

### Reconnaissance first

Robots go first (GDD 6.3, 7.5). Each row is a wide band the player meets while designing the lander, with what is missing named on it (CAM 1.2).

| The Atlas lacks | Flight that measures it | What narrows | If it is skipped |
|---|---|---|---|
| Maps of a landing site: slope, rocks, height | A lunar orbiter with a camera | The band on the descent's last minute, and the choice of site | The lander carries propellant to hover and look |
| Soil strength | A soft lander | The legs | The legs are sized for the worst case (GDD 6.3) |
| The Moon's uneven gravity | Tracking the orbiter for some weeks | Where a low orbit will be an hour from now. In 1968 the real residuals were a thousand times the usual tracking error (SIM 14). | The descent starts from the wrong place, and the correction comes out of the hover |
| Dose beyond the shelter, quiet and in a storm | A counter on anything that leaves, and the solar observatory of Era I | The storm shelter's wall, and the warning time | The shelter is sized for the worst storm in the Atlas, which is a guess |
| The far side | Any probe that passes behind the Moon | Maps of the 41 percent that is never seen from Earth (SIM 14, unconfirmed there) | Nothing in this era lands there |

### Reference ladder

| # | First | Answer key | Shortest path |
|---|---|---|---|
| 1 | A heavy launcher flies, uncrewed | SIM `missions/apollo-11.md` for its ascent | Yes |
| 2 | Two crewed vehicles meet in orbit, and then dock | Gemini 6A and 7, 15 December 1965. Gemini 8, 16 March 1966. | Yes |
| 3 | Work outside in a suit, in Earth orbit | Voskhod 2, 18 March 1965 | No |
| 4 | A lunar orbiter maps a landing site | None in GDD appendix C.6 yet | Yes |
| 5 | A robot lands softly and tests the soil | Luna 9, 3 February 1966 | Yes |
| 6 | A crew goes around the Moon and comes back | Apollo 8, December 1968 | No |
| 7 | **Capstone:** a crew lands on the Moon and returns | Apollo 11, 20 July 1969, and SIM `missions/apollo-11.md` | Yes |

- **The storm is an event and has no rung.** Sooner or later a storm warning arrives while a crew is beyond the shelter. The warnings are the simulation team's: a flare is seen at once, fast protons about an hour ahead, and a solar shock one to four days ahead, each only if the agency has the instrument (SIM 08, SWX-M15). The move to shelter is a Procedure with a Commit Gate.
- **A crew behind the Moon is alone.** In a 100 km lunar orbit a vehicle is out of Earth's sight for up to 46 of every 118 minutes (SIM 05). The burn that brakes into lunar orbit happens there. This is the player's first taste of what Era IV makes permanent, and a relay satellite is the answer the player can build.
- **The landing site becomes a Site** when a crew lands: a mapped place with what was left on it. It has no life support of its own in this era. The lunar base is Era IV's (GDD 6.5).

### Studies, as first proposals

Every Study of Era II has the Era I capstone as a prerequisite (CAM 1.3, rule 7).

| Study | The further fact in the Record | The problem the player has met |
|---|---|---|
| Docking hardware | Two Articles of the agency were in orbit at once, with their closest approach in the Record | They passed, and nothing could join them |
| Lunar lander | An Article of the agency orbited the Moon, or reached its surface as an impact or a contact | It got there, and nothing aboard could set it down |
| Storm shelter | A dose trace from beyond Earth's magnetic shelter, in Heritage | The agency has measured what a crew would sit in |
| Suit for work outside | None | |

The heavy launcher needs no Study. It is a larger design in families that have been open since Era I, on a stand and a pad that had to grow first (CAM 1.3, rule 6).

**No flight is flown only to open a Study.** On the reference path the orbiter of rung 4 supplies the lander Study's fact as soon as it has braked into lunar orbit, so the Study can run while the orbiter maps, and the robot lander of rung 5 is built in the family it opens. An impact supplies the same fact: a probe aimed at the Moon in Era I, or an orbiter whose braking burn failed (CAM 1.3, rule 4). A flyby does not, because an agency that has only passed the Moon has not yet had to stop there.

### How far work in a suit goes

The game design document leaves this to the Crew document and to this one (GDD 14.4), and says that surface work is first-person and functional and not a character-action game (GDD 6.3). For release 2:

- **The suit is the smallest Article** (GDD 6.3). It has a Margin Sheet, a consumables clock and a Line like any other.
- **Work outside is a Procedure of a few steps.** Leave the vehicle. Then do one or more of four things: set down an instrument, take a sample, inspect a named part of the vehicle, or free or replace a named part. Then come back. The egress is a Commit Gate, and its limits are the suit's consumables and the walk back.
- **Every step writes to the Record.** A sample narrows the Atlas, an instrument set down becomes part of the Site, an inspection narrows Heritage. Nothing outside is collected, counted or scored.
- **The walk-back circle is the boundary.** A person on foot must be able to return on what is left, with half an hour in reserve. The circle is drawn on the ground and shrinks as time passes (SIM 07). At the simulation team's design rate its radius is still 7.6 km after four hours outside, far more than a first landing needs.
- **The player is one person at a time** (GDD 5.12). The other Crew member follows the Procedure, and the player may change seats.
- **In orbit the same rules hold.** The circle is replaced by the reach of the tether and the handholds.
- **What release 2 leaves out:** driving a vehicle on the surface, building, and anything that needs a third hand. Driving belongs with the lunar base in Era IV.

The six decision tests for this are in appendix A.

### The Long Shot in this era

On the reference calendar the Long Shot leaves in July 1964, four years after the Era I capstone. With release 2 installed, Era I's finale is therefore an event of Era II's decade. Nothing is wrong with that: a capstone gates Studies, and no date opens or closes an era (GDD 6.8).

By the time the crews go to the Moon the probe is past Jupiter. It is a line on the Manifest whose instruments report, days later, the same solar storms the crews hid from.

## 3.3 Era III: Cadence

**Can we do it every week?** (GDD 6.4)

| | |
|---|---|
| Protection removed | The player's own attention |
| The player leaned on | Being present at every flight |
| The wait | The same flights, fifty times |
| Capstone | A station sustained for a year by delegated routes (CAM 1.4) |
| Worth flying by hand | A booster landing flown from the Console, and a station approach |
| Session new in this era | Refly or retire (CAM 1.8) |
| Landable world added | None. This era adds no destination. |
| Reference calendar | The 1970s and 1980s |

### What is new in the hand

| Flight | What the hand does | Why no earlier flight was like it |
|---|---|---|
| A booster landing, flown from the Console | Chooses the moment the engine lights. At a fixed throttle, lighting 0.1 seconds late means reaching the ground at about 21 m/s, and guidance that adjusts the throttle allows seconds (SIM `missions/booster-recovery.md`). One number is watched: the predicted stopping height. | The lunar descent could hover. A booster cannot: the lowest thrust of its engine is more than it weighs (the same page). Nobody is aboard, so it is flown from a Console within sight, and a loss costs a vehicle with a past. |
| A station approach | Brings a crew or a cargo vehicle to a Site that has people in it | The first docking of Era II joined two vehicles of the player's own flight. This target was not launched today, it weighs many times more, and the approach is the first run of a route that will be flown without the player fifty times. |

Most of this era is not flown at all, and that is its subject (GDD 6.4). Its real work happens on the Bench, in the Record and on the Manifest.

### What the era is made of

| New thing | What it is in the five nouns | What the player decides |
|---|---|---|
| An object with a past | An Article's serial number now has a biography: every flight, load and repair (GDD 6.4) | Whether this booster flies again, and on what |
| Teardown as evidence | Opening a recovered booster narrows its wear bands | What to open, since opening costs workforce time and the flight it could have flown |
| The launch complex as a machine | A Site whose output is flight rate | Where the slow step is: a pad, a bay, propellant loading, or people |
| Routes | A certified Procedure between two Sites, flown on the program's authority (GDD 7.3) | Which flights to certify, and what conditions each Envelope covers |
| Fleet tools | Templates, bulk orders and alerts by exception. The Sites document owns them (GDD 14.4). | Nothing. They exist so that fifty flights cost one decision. |
| A second launch site | A Site, founded when flight rate is the problem (CAM 2.7) | Where, for which orbits |

### Reference ladder

| # | First | Answer key | Shortest path |
|---|---|---|---|
| 1 | A booster tries to land and is lost | None needed | Yes |
| 2 | A booster lands | The first landing of an orbital booster, 22 December 2015, and SIM `missions/booster-recovery.md` | Yes |
| 3 | A recovered booster is opened | None needed: the reference is the player's own wear bands | Yes |
| 4 | A booster flies a second time | 30 March 2017 | Yes |
| 5 | A station's first module reaches orbit | Salyut 1, 19 April 1971 | Yes |
| 6 | A crew lives aboard, and a second module is joined | None in GDD appendix C.6 yet | Yes |
| 7 | The crew route and the cargo route are certified and handed over | None needed | Yes |
| 8 | A reboost is flown by route | None needed | No |
| 9 | **Capstone:** the station's year | None. No real station was ever supplied without a controller watching. | Yes |

- **Reuse is not a prerequisite of the capstone.** A station can be kept alive by launchers that are thrown away. Reuse is what makes a year of routes affordable in workforce time, and the order of rungs 1 to 4 and 5 to 6 is the player's.
- **The year is not watched.** Run Ahead carries it and stops only for an alert. The Manifest shows the station's ledger both ways from the first day (CAM 1.4).
- **What the year costs.** A station of three needs about 10 tonnes of supplies a year with an open loop and about 4 with a closed one (ours, from the simulation team's 900-day example in SIM 07). The reboost need changes with the solar cycle (GDD 6.4). The reference path flies four crew flights and eight cargo and reboost flights in the year (document 05).
- **A failed flight does not end the year** if the stores covered the gap. That is the reason a prudent player stocks the station before starting, and the ledger shows how many missed flights the stores can absorb.

### Studies, as first proposals

| Study | The further fact in the Record | The problem the player has met |
|---|---|---|
| Reusable boosters | A spent stage of the agency tracked from separation to impact, with its trace in Heritage | Every flight so far has thrown its booster away, and the trace shows what it went through on the way down |
| Habitat modules | None beyond the Era II capstone | A crew has lived for days in a vehicle built to be left |

### The Long Shot in this era

It is one more machine that flies without the player, and its standing orders are the oldest Procedure the agency still has in service. Whatever it finds out there arrives as an alert among the fleet's alerts.

## 3.4 Era IV: Worlds

**Can we stay?** (GDD 6.5)

| | |
|---|---|
| Protection removed | The quick way home, and live conversation |
| The player leaned on | A way home within days, and an answer from the ground while the problem is still happening |
| The wait | Months to years |
| Capstone | A Mars colony that lasts a full window without resupply from Earth (CAM 1.4) |
| Worth flying by hand | Mars entry, descent and landing, and berthing at the shipyard |
| Session new in this era | The letter (CAM 1.8) |
| Landable worlds added | Mars, Phobos, Deimos and one near-Earth asteroid (CAM 4.3) |
| Reference calendar | The 1990s to the 2030s |

### What is new in the hand

| Flight | What the hand does | Why no earlier flight was like it |
|---|---|---|
| Mars entry, descent and landing | Flies an entry that ends in a powered landing: the air is thick enough to burn and too thin to land on | It is Era I's entry and Era II's descent in one flight with no pause between. Nobody on Earth can help, because Earth is 3 to 22 minutes away (GDD 6.1). |
| Berthing at the shipyard | Joins a section to a ship that masses hundreds of tonnes | Docking joined two vehicles of similar size. Here the thing flown is small, the thing approached is the reason for the decade, and a bump is counted in months of work. |

### Reconnaissance first

| The Atlas lacks | Flight that measures it | What narrows |
|---|---|---|
| Mars's air. In 1951 its surface pressure could be anything from 9.4 to 766 mbar (SIM 14). | A flyby that watches its radio signal pass behind the planet, then an entry probe | The whole entry band: heat shield, parachute and landing engines |
| Winds, dust and seasons | An orbiter over a Mars year | The day chosen for a landing |
| Landing-site maps, soil and ice | An orbiter with a camera, then a lander | The legs, and whether propellant can be made there |
| Ice at the Moon's poles | A lunar polar orbiter, then a lander | Whether the lunar base can fill a depot |
| Phobos and Deimos | A pass close by | Whether a crew can work from there (see Consoles below) |

A Mars probe can leave in Era I, and nothing stops it (GDD 6.9). Because every body has its air from release 1 (CAM 4.5), a player who sends an entry probe in 1962 has that band narrowed thirty years early.

### Reference ladder

| # | First | Shortest path |
|---|---|---|
| 1 | Propellant is moved from one vehicle to another in orbit, and a depot is filled | Yes |
| 2 | A ship too big to launch is assembled at the shipyard | Yes |
| 3 | A fission reactor is started through its Commit Gates | Yes |
| 4 | A lunar base makes propellant for the depot | No |
| 5 | Mars reconnaissance: a flyby, an entry probe, an orbiter, a lander | Three of the four |
| 6 | A nuclear thermal engine is fired on the stand, and then flies a departure burn | Yes |
| 7 | Cargo lands on Mars, a window ahead of the crew it serves | Yes |
| 8 | A crew lands on Mars and returns | Yes |
| 9 | A colony of the founding headcount is in place, with a named Crew member present | Yes |
| 10 | **Capstone:** the colony lasts a full window on its own stores and loops | Yes |

- **The order the Studies ask for.** The flyby of rung 5 leaves before rung 3 on the reference path. The measured output of its array at Mars's distance is the fact that opens the reactor Study, unless the robot lander of Era II was kept alive through a lunar night, which supplies it sooner. The entry probe's trace then opens the Study for Mars entry and landing vehicles, and the lander is built in that family. The shortest path flies the flyby, the entry probe and the lander, and leaves out the orbiter.
- **Mars sets the calendar.** Windows return every 780 days (appendix B.4). The reference path uses about seven of them (ours), so this era is the longest on the calendar and must not be the longest at the desk. Almost all of it is Run Ahead.
- **Everything done tonight is for two years from now.** That is the era's session, and it is why standing orders are written as sentences and rehearsed against the worst day in the Atlas (CAM 1.8).
- **The power plant decides how soon a crew can come home.** Making a kilogram of methane and oxygen on Mars takes about 9.3 kWh, and refilling a 1,200 tonne ship within a 500-day stay needs about a megawatt running day and night and 590 tonnes of mined ice (SIM 11). The player meets this on the way-home row (CAM 1.9).
- **The capstone may be met by plan or by accident** (GDD 6.5): a supply flight fails or is held, and the colony lasts. Food as supplied for twelve people for 780 days is about 22 tonnes (ours, from SIM 07), which is what "its own stores" must cover if the crops do not.
- **The colony is never called self-sufficient** (CAM 1.4). Equipment wears out, and the share of parts a colony cannot make sets how large it can grow (SIM 11).

### Studies, as first proposals

Every Study of Era IV has the Era III capstone as a prerequisite.

| Study | The further fact in the Record | The problem the player has met |
|---|---|---|
| Ships assembled in orbit | None: the station was the school | A ship for Mars does not fit on any pad |
| Habitats with closed-loop life support | None: the station's year is the fact | In the year's ledger, water and air were the heaviest lines |
| Fission reactors | Heritage holds a Site or vehicle that went through a lunar night on stored power, or the measured output of an array at Mars's distance | Sunlight at Mars is 43 percent of Earth's, and the night on the Moon lasts two weeks |
| Nuclear thermal propulsion | A reactor of the agency has run at power | The Margin Sheet of a chemical ship for Mars is mostly propellant |
| Mars entry and landing vehicles | An Article of the agency entered Mars's air, with its trace in the Atlas | The air has been measured, and neither a capsule nor a lunar lander fits it |

### Consoles in this era

The game design document asks which Consoles a crewed vehicle and a Site carry, and how a crew's Console commands an uncrewed vehicle near it (GDD 14.4, 5.13). The Procedure language document owns the Console itself. The campaign needs these rules, because Era IV is built on them.

1. **A Console stands wherever named Crew are:** aboard a vehicle, at a Site on a surface, at a station. Earth's Consoles are those of the Sites on Earth.
2. **A Console can command any vehicle of the agency it has a working link to.** What it can do depends only on the round trip between them, by the limits the game design document already sets (GDD 5.13).

| Round trip | What the Console can do | Where this occurs in Era IV |
|---|---|---|
| Under about 0.3 seconds | Fly the vehicle by hand | A crew in Mars orbit, or on Phobos or Deimos, landing cargo on Mars. A colony landing its own supply flights. |
| Up to about 3 seconds | Move and wait | Earth to the Moon |
| About 3 seconds to 2 minutes | Approve or abort at a hold point | A crew a few million kilometers out, on approach |
| Beyond | Nothing live. The vehicle runs its standing orders. | Earth to Mars, always |

3. **A vehicle answers to one Console at a time.** Passing it from one to another is a hand-over at a hold point, and the Record names which Console held it.
4. **The player Takes the Seat at any Console where Crew are** and acts through the person there (GDD 7.6). The player is the program and may sit on Earth in the morning and in Mars orbit in the afternoon.
5. **A Console never widens what physics allows.** A crew that is close can fly a lander by hand. It cannot fly one that has no link, no power or no propellant.

This gives a crew in orbit a real job and gives Phobos and Deimos a purpose in the campaign. An uncrewed lander sent from Earth runs its Procedure or nothing (GDD 6.5). The same lander with a crew overhead can be flown down. The first people at Mars therefore do not have to land to matter.

When Mars passes behind the Sun, the link to Earth stops for a time, and the simulation raises it as an event (SIM 05). For the colony that is a dated silence the Manifest shows years ahead. It is the smallest version of what Era V is made of.

### The Long Shot in this era

On the reference calendar the termination shock and then the crossing arrive in these decades, read by an agency whose attention is on Mars. The crossing is Scenario 9 of CAM 2.11 lived in full: an alert, a step in a trace, and the Chronicle read back from 1951.

## 3.5 Era V: Heliopause

**Can we leave?** (GDD 6.6)

| | |
|---|---|
| Protection removed | Useful sunlight, and then the Sun's bubble |
| The player leaned on | Sunlight, and the ground's judgment in time to matter |
| The wait | Years to decades |
| Capstone | A crewed crossing of the heliopause (CAM 1.4) |
| After it | The coda, and the flight home (GDD 6.11) |
| Worth flying by hand | A descent to an outer moon, the fusion start, and the approach to the machine the coda follows |
| Session new in this era | Ask and wait (CAM 1.8) |
| Landable worlds added | The selected outer moons (CAM 4.4) |
| Reference calendar | The 2040s to the 2080s |

### Three acts

| Act | What happens | Why it comes then |
|---|---|---|
| 1. The outer system | Probes and then crews go to Jupiter and beyond on the fission power of Era IV. The fuel for what follows is found and gathered. | It is where useful sunlight ends (GDD 6.6), and where the fuel is. |
| 2. The ship | Fusion propulsion is opened by its Study and tested. The starship is laid down at a shipyard founded decades earlier, fueled, and flown on a shakedown. | A drive labeled speculative earns narrow bands only by being run (GDD 6.6). |
| 3. The expedition | Departure, the long burn, the termination shock, the crossing. Then the coda, and home. | |

### What is new in the hand

| Flight | What the hand does | Why no earlier flight was like it |
|---|---|---|
| A descent to an outer moon | Lands on ice, under a planet that fills the sky, with the Sun a bright star | The technique is the Moon's. The situation is not: the ground is most of an hour away by light, and no reactor means no way home. |
| The fusion start | Takes the drive through its sequence: charge the coil, heat a thin plasma for ten seconds, and let it reach full density on its own power (SIM 12, ADV-M6). Each step is a Commit Gate. | Every engine before this lit in a second, and a failed start was a scrub. Here a failed start can put the plasma's whole heat into the wall. |
| The approach to the machine the coda follows | Finds a small, silent probe on its track, far beyond the heliopause, and stops beside it | It is a rendezvous with something that was launched before the pilot was born. The ship's own drive is the hazard: nothing may sit within 20 degrees of its exhaust out to about a kilometer and a half (SIM 12, scaled by us to the worked ship). So the ship brakes on a line offset from the probe's track, stops the drive, and closes the last kilometers on small thrusters. |

### The fuel

The simulation team's worked ship carries 3.2 tonnes of helium-3 (SIM 12). There are two places to get it, and neither is easy (SIM 11, IND-M13).

| Source | What a kilogram takes | What it means for the campaign |
|---|---|---|
| Lunar soil | About 118,000 tonnes of soil heated, at 10 parts per billion | The fuel for one ship strips about 74 km² to a depth of 3 m (ours, from the same table). It needs no new destination, only the lunar base grown very large. |
| The air of a giant planet | About 30 tonnes of gas at Uranus, 34 at Jupiter | It needs a machine that works in a giant planet's air and climbs back out, which is act 1's hardest flight. Extraction is labeled speculative. |

Which source the reference path uses is open, and document 06 asks the simulation team for the cost of each in flights. Either way the Record's "fuel in store" is the date that act 2 waits for (CAM 1.7).

### The expedition in numbers

These figures come from `checks/check_campaign_numbers.py`, which uses the simulation team's ideal law for a ship of fixed power and reproduces the four stop times the team publishes (SIM 12, ADV-M10). They are for a ship that stops at each end on one load of propellant. The simulation team's own headline, 3.4 years to 120 au, is for a ship that flies past.

| Journey | Nominal ship | Optimistic ship |
|---|---|---|
| Out to a stop just beyond a heliopause at 124 au | 6.7 years | 3.9 years |
| Out and home | 13.3 years | 7.9 years |
| Out, on to the reference Long Shot, and home, leaving in 2060 | 23.0 years, with the catch at about 280 au | 13.2 years, at about 270 au |
| The same, for each decade the departure is delayed | 1.4 years more | |

What follows from them:

- **The heliopause does not need fusion, and a crew does.** A probe reaches 120 au in 34 years at the Voyagers' speed and in about 14 on nuclear-electric power (SIM 12). Only a fusion ship stops there and comes back within a career.
- **The coda nearly doubles the journey.** The game design document says the ship and its supplies are sized for the catch and not only for the crossing (GDD 6.11). The numbers show how much that is.
- **The machine recedes while the agency prepares.** A probe with Pioneer 10's escape speed gains 2.4 au a year. This is what sets the era's tempo (CAM 1.6): an expedition that leaves a decade sooner with a slightly worse ship can be the shorter journey.
- **The drive is serviced on the way.** The simulation team gives the drive one random fault per year of running and a first wall that lasts 3.6 years, both labeled speculative (SIM 12). Over the longest journey above, that is about 23 faults and 6 wall changes. They are the events of the cruise, and "ask and wait" is the session made of them (CAM 1.8).
- **A question and its answer take a day and a half.** At 124 au the signal is 17 hours old each way.

### Dose is the price

This is the hardest fact in the campaign, and the design must not hide it.

Behind 20 g/cm² of aluminum, the simulation team gives 229 mSv a year of effective dose at Earth's distance and 833 mSv a year in interstellar space, against a career limit of 600 mSv, which it takes from NASA's standard for crew health (SIM 08, SIM 07). The ship spends its journey between those two rates.

| Journey | Dose behind 20 g/cm² of aluminum | Times the career limit |
|---|---|---|
| Out and home, Optimistic ship, 7.9 years | 1.8 to 6.6 Sv | 3 to 11 |
| Out and home, Nominal ship, 13.3 years | 3.1 to 11.1 Sv | 5 to 18 |
| With the coda from 2060, Nominal ship, 23.0 years | 5.3 to 19.1 Sv | 9 to 32 |

The ranges are ours: the low end holds the rate at Earth's distance for the whole journey, and the high end holds the interstellar rate.

- **Nobody dies of this in flight.** In the simulation team's model, career dose adds 5 percent of lifetime risk of fatal cancer per sievert, shown as a number with a band and never drawn as an in-game death (SIM 07). The Margin Sheet shows what the flight will spend of each person's budget before the Commit, and anyone who reaches the budget is not assigned to another flight (GDD 7.6).
- **So the expedition is the last flight of everyone aboard,** and the Margin Sheet says so with a name on each line. This is where the game's last Commit gets its weight, and no text needs to add any.
- **Shielding is the starship's central design problem.** The simulation team describes two helps. A magnetic shield of 4 GV, labeled speculative, stops most cosmic rays over the sides of a cabin for 125 tonnes in the Nominal case (SIM 12, ADV-M14; SIM 08). Mass does the rest: tanks and stores around the place where the crew sleeps. A faster ship is the third help, since dose is rate times time.
- **The numbers above are not a design.** Nobody has yet sized the round-trip ship with its shield, and document 06 asks the simulation team for it. If no ship of the Nominal class can bring the dose of the crossing and the coda within a few times the career limit, the game design document's coda needs a second look, and that question goes to the vision thread (document 06).

### The way home in this era

The rule is CAM 1.9, and it does not change. Era V is where it is tested.

- **Home is a Site with a supply line.** The Site the starship carries keeps its crew for years, and it does not count as home, because it has no next delivery (CAM 1.9).
- **The crossing has a gate after it.** A ship sized for the catch arrives at the heliopause with two returns open: home now, or home after the catch. Going on is a Commit Gate, and its no-go branch is the turn for home. The way-home row shows both, each with its date and with the worst case on propellant, wall life, consumables and dose.
- **A ship that was not sized for the catch reads "none" on the second row,** and the gate reads no-go. The player may override it on their own Commit, as anywhere (CAM 1.9). Nothing in the game makes the coda happen.
- **If no machine of the player's crossed before the crew, there is no coda** (GDD 6.11), and no gate.
- **The flight home is open play** (GDD 6.11). The campaign does not end at the crossing or at the catch, and the Chronicle's last entry of the expedition is an arrival.

### Studies, as first proposals

| Study | The further fact in the Record | The problem the player has met |
|---|---|---|
| Fusion propulsion, labeled speculative | The Era IV capstone, and a reactor-powered Article of the agency that worked beyond Jupiter | The flight took years, and the Margin Sheet of the same ship with a crew does not close on consumables or dose |

The starship needs no Study of its own. It is an Article that carries a Site (GDD 6.6), built from families that are open by then.

### The Long Shot in this era

It is first the evidence that narrows the crew's last Call: a crossing one of the agency's own machines has already read (GDD 6.6). The simulation team's bands show what that evidence is worth: a probe sent after an earlier crossing starts with a band of 16 years, where the first started with 63 (SIM 14). Then it is a place. The probe the crew stops beside is the Article the player built in release 1, with its serial number, its spare transmitter switched on or not, and whatever the player's standing orders left of it.
