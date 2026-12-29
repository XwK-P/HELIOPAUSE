# 04 Bodies

The game design document asks this document for the list of bodies, their level of detail in each release, the selected small bodies and outer moons, and two rulings: whether a world that is not yet landable has its air, and what happens to a crew aboard a vehicle that touches one (GDD 11.1, 14.4). The art direction document owns how each body looks.

## Contents

- [4.1 Rules for the list](#41-rules-for-the-list)
- [4.2 The list](#42-the-list)
- [4.3 The selected small bodies](#43-the-selected-small-bodies)
- [4.4 The selected outer moons](#44-the-selected-outer-moons)
- [4.5 Air and contact on a world that is not yet landable](#45-air-and-contact-on-a-world-that-is-not-yet-landable)
- [4.6 Earth's night side](#46-earths-night-side)

## 4.1 Rules for the list

1. **Every body on the list is present from release 1** as true-scale gravity, light and data, so it can be orbited, flown past and observed (GDD 11.1).
2. **Each body has one of two levels of detail in each release.** Close holds up from a low pass. Distant holds up from a flyby (GDD 11.1). A level never goes down in a later release.
3. **Landable means a vehicle can touch down and a Site can stand there** (GDD 11.1). A body becomes landable in one release and stays so.
4. **Areas no mission has mapped are labeled as unmapped** (GDD 11.1). The game never invents terrain and presents it as real.
5. **The list is short on purpose.** Every body at distant detail in release 1 shares one gigabyte of the install (TECH 08), and every landable body needs terrain, a contact model and an answer key.
6. **A body is on the list because the campaign uses it.** The right-hand column of CAM 4.2 says what for. A body that is only scenery is not listed, and its pull is still felt wherever the simulation includes it (SIM 01).
7. **A world is chosen where real data exists.** Each landable body below has been mapped by a real mission closely enough to stand a Site on, which is also what gives the agents an outside reference (GDD 2.6, question 4).

The body file of the architecture documents already holds everything this list needs: the detail level, whether the body is landable, its air, and the mask of unmapped areas (TECH 06).

## 4.2 The list

"R1" to "R5" are the releases. "Never" means not in any of the five releases.

| Body | R1 | R2 | R3 | R4 | R5 | Landable from | What the campaign uses it for |
|---|---|---|---|---|---|---|---|
| The Sun | Distant | Distant | Distant | Distant | Distant | Never | Light, the solar cycle, storms. Nothing lands. |
| Mercury | Distant | Distant | Distant | Distant | Distant | Never | A flyby target, and gravity assists |
| Venus | Distant | Distant | Distant | Distant | Distant | Never | Flybys, entry probes and gravity assists. Its air is present (CAM 4.5). |
| Earth | Close | Close | Close | Close | Close | R1 | Everything in Era I |
| The Moon | Close | Close | Close | Close | Close | R2 | The lunar flyby of Era I. Era II. The base of Era IV. |
| Mars | Distant | Distant | Distant | Close | Close | R4 | Era IV |
| Phobos | Distant | Distant | Distant | Close | Close | R4 | A place for a crew's Console over Mars (CAM 3.4) |
| Deimos | Distant | Distant | Distant | Close | Close | R4 | The same |
| Bennu | Distant | Distant | Distant | Close | Close | R4 | The first small body: contact at almost no gravity |
| Ceres | Distant | Distant | Distant | Distant | Close | R5 | The first stop beyond Mars, with ice |
| Jupiter | Close | Close | Close | Close | Close | Never | The Long Shot passes it (GDD 11.1). Its air is present, and it has no surface. |
| Io | Distant | Distant | Distant | Distant | Distant | Never | A hazard to fly past: Jupiter's radiation is at its worst there |
| Europa | Distant | Distant | Distant | Distant | Close | R5 | A landing for robots |
| Ganymede | Distant | Distant | Distant | Distant | Close | R5 | A landing for short stays |
| Callisto | Distant | Distant | Distant | Distant | Close | R5 | The crewed outer moon of Era V |
| Saturn | Distant | Distant | Distant | Distant | Close | Never | Gravity assists, and Titan's and Enceladus's sky |
| Titan | Distant | Distant | Distant | Distant | Close | R5 | The one outer world with thick air: an entry and a landing under a parachute |
| Enceladus | Distant | Distant | Distant | Distant | Close | R5 | A landing for robots, at a hundredth of Earth's gravity |
| Uranus | Distant | Distant | Distant | Distant | Open | Never | A possible source of fusion fuel (CAM 3.5). Close only if the fuel comes from here. |
| Neptune | Distant | Distant | Distant | Distant | Distant | Never | A flyby target |
| Triton | Distant | Distant | Distant | Distant | Distant | Never | A flyby target |
| Pluto and Charon | Distant | Distant | Distant | Distant | Distant | Never | A flyby target on the way out |

The heliosphere is not a body. It is present from release 1 as the simulation team's model, with its termination shock and heliopause (SIM 08), because the Long Shot crosses it in every release.

What the table settles for release 1:

- **Close:** Earth, the Moon and Jupiter, as the game design document requires. The architecture documents plan the Moon as terrain tiles and Jupiter as cloud-top color tiles (TECH 03).
- **Distant:** every other body, in about one gigabyte together (TECH 08).
- **Landable:** Earth.

## 4.3 The selected small bodies

The game design document asks this document to name the selected small bodies and to assign each to release 4 or 5 (GDD 11.1).

| Body | Release | Gravity at the surface | Why this one |
|---|---|---|---|
| Phobos | 4 | 0.006 m/s² | It is in the sky of the colony, and a crew there can fly a lander down to Mars by hand (CAM 3.4) |
| Deimos | 4 | 0.003 m/s² | The same, from further out and with an easier arrival |
| Bennu | 4 | Far less than either | A near-Earth asteroid that a real mission has mapped closely and touched. It teaches contact where "landing" means matching speed. |
| Ceres | 5 | About 0.3 m/s² (unconfirmed) | The largest body between Mars and Jupiter, mapped from orbit, with ice. It is Era V's first stop on fission power. |

- **Gravity** for Phobos and Deimos is ours, from the simulation team's constants. The simulation documents treat Phobos, Deimos, Bennu and other bodies under 100 km as triaxial ellipsoids (SIM 01). They do not yet list Bennu's or Ceres's constants, and document 06 asks for them.
- **Three in release 4 is the most that release should carry.** If it must shrink, Bennu goes first and Deimos second. Phobos stays, because the Console rule of CAM 3.4 needs one place over Mars.
- **Not selected:** Vesta, Eros, a comet nucleus and the metal asteroid Psyche. Each would be a fine place. None is needed by the campaign, and each costs what a landable world costs. More landable worlds are later and not promised (GDD 11.5).

## 4.4 The selected outer moons

All outer moons become landable in release 5 (GDD 11.1). Five are selected, in the order the campaign needs them.

| Order | Moon | Gravity | Dose where it orbits | What a crew can do there | Why this one |
|---|---|---|---|---|---|
| 1, must | Callisto | 1.24 m/s² | The least of Jupiter's large moons by far: the simulation team calls it nearly safe | Land and stay | It is the crewed outer-moon descent of Era V (GDD 6.6) |
| 2, must | Titan | 1.35 m/s² | None to speak of: it orbits far outside Saturn's belts, which are a placeholder in the simulation documents | Land and stay | The only moon with thick air. It gives Era V an entry, which no other outer world has. |
| 3, should | Europa | 1.31 m/s² | About 50,000 times Callisto's | Nothing: the limit for 30 days is passed within hours, even behind 20 g/cm² | A landing for machines, and the place where the dose line of the Margin Sheet says no before any rule does |
| 4, should | Enceladus | 0.11 m/s² | By the same placeholder, close to Ganymede's. It orbits near the peak of Saturn's belts. | A few days, if the placeholder holds | A landing for machines, and contact at a hundredth of Earth's gravity, on ice |
| 5, may | Ganymede | 1.43 m/s² | About 800 times Callisto's | A few days | The step between Europa and Callisto |

- **Gravity** is ours, from the simulation team's constants. **Dose** compares the simulation team's rates in silicon at each moon's distance from its planet (SIM 08, SWX-M10). That is not the dose to a person, so the comparison shows orders of magnitude and nothing finer. The rates at Saturn are a placeholder there, labeled poorly known. All of it is printed by `checks/check_campaign_numbers.py`.
- **Io and Triton stay distant and are not landable.** Near Io the same table gives four times Europa's rate, and Triton would be a sixth world for one flight.
- **If release 5 must shrink,** the moons go in reverse order: Ganymede, then Enceladus, then Europa. Callisto and Titan stay.
- **The game never forbids a crew at Europa.** The Margin Sheet shows the dose, a default gate limit reads no-go, and the player decides (CAM 1.9, GDD 7.6).

## 4.5 Air and contact on a world that is not yet landable

### Air

**Every body that has air has it from release 1.** The simulation team's models cover Mars, Venus, Titan and the giant planets (SIM 04, AER-M3), and each applies in every release, whether or not the body is landable.

1. **A gate never acts on physics** (GDD 6.9). Air that appeared with a later release would be a wall of exactly that kind.
2. **Aerobraking and entry heating are real paths.** A probe that brakes in Mars's air in Era I has done something true, and it must cost and gain what it really would.
3. **An entry is the best reconnaissance there is.** A probe that enters Mars's air returns a trace to the Atlas up to the moment it touches (SIM 14), thirty years before release 4 lets anything work on the ground.
4. **It is nearly free.** An atmosphere is a small table. What a landable world costs is its terrain and its contact model.

So what a world lacks before it is landable is its surface, and only that.

### Contact

The game design document says that before a world is landable, a vehicle that reaches its surface is recorded as an impact or a contact, and nothing can be operated there. The planner and every Commit Gate say so before the flight, the Record names the limit of the installed release, no cause is invented, and a soft contact is not a failure and opens no Inquiry (GDD 6.9). The first version of the architecture documents gave such a body no contact model at all: what was left stayed where it touched and took no more commands.

For a machine that was right but for the picture, because it would have stood on one foot. For a crew it would strand people on a world for a reason that is not physics, which the game must never do. The ruling is by case.

| | Arrives hard | Arrives softly |
|---|---|---|
| **Nobody aboard** | An impact, as the game design document says. The Record names the limit of the release. Everything measured up to the touch is kept. | A contact, as the game design document says. The vehicle is inert from then on. Everything measured up to the touch is kept. |
| **Crew aboard** | Physics decides, as on any world in any release. Mostly it is a loss: an Inquiry opens, as for any loss of a Crew member (GDD 7.6), and its cause is the flight. Those who live through it are treated as after a soft touch. | A contact. The vehicle comes to rest on the ground as it is drawn, slope included, and what the touch didn't break goes on working: its life support, power, link and engines run as they did in flight. It may lift off if it still can, which in release 1, without landing legs, will hardly ever be so. Nothing can be done outside it: no Site, no work in a suit, no vehicle driven. |

What the fourth case needs:

- **A plain surface under every vehicle that touches softly.** It is a minimal contact for a body that is not yet landable: a rigid surface with one friction value, with no soil, no dust and no rocks (SIM 09, SRF-M15). It holds a vehicle from the first touch until it has come to rest, with a crew or without, because a vehicle that stopped at its first touch would stand on one foot with the others in the air. One without a crew is inert all the same: its engines stop, its valves close and it takes no command. What is left after a hard touch settles on the same surface. A touch is soft up to 3 m/s (SIM 09, SRF-M15). A crew that lives through a harder one is treated as after a soft one. On ground that is too steep a vehicle slides or topples, and what breaks then is physics, on any world. With a crew aboard its cause is in the flight. With nobody aboard it belongs to the touch, names the limit of the release and opens no Inquiry (TECH 02, section 8).
- **One ground for each body in each release.** The plain surface lies on the ground that the installed release holds for that body, which is the one height that physics and the picture share (TECH 03, section 5.2): the body's height tiles where the release ships them, and its reference surface where it ships none. The first touch of any vehicle, with a crew or without, is found on that same ground. The first version of this document put the plain surface at the body's reference shape, and that was wrong. The Moon has close detail in release 1, and its ground lies kilometers above and below that shape, so a resting vehicle would have hung over a crater floor or stood sunk in a highland. The surface takes the slope of that ground, so the vehicle is seen to rest on the ground that is drawn (art direction 10, section 5.1).
- **Honest words.** The planner and every Commit Gate of the descent say, before the flight, that the surface here is not modeled in the installed release, and that the vehicle will rest on a plain one and can do nothing outside. The Record says the same. The Chronicle records a contact and not a landing.
- **No capstone and no first.** A crew that touches the Moon with only release 1 installed has made a contact. The Era II capstone is a landing, and it belongs to release 2, where the Moon has its ground.
- **The way home still rules.** The descent is a crewed flight plan, so its gates carry the way-home row (CAM 1.9). On a plain surface the liftoff's bands are wide, and the gate says so. In release 1 no vehicle has landing legs, and one that stands on its engine can't light it safely. So the row will nearly always read "none", and the gate no-go (CAM 1.9). The row is a reading of the plan and not a rule: it shows a return only for a plan that lifts off on an engine that never touched the ground, from a stance the planner predicts will hold.

If the plain surface cannot be built in time for release 1, the fallback is narrower and worse: a crewed vehicle cannot be Committed to a path that touches such a world, the gate says why, and an unplanned touch is treated by the first row. The fallback refuses something physics allows, which is why it is only a fallback.

The six decision tests for this ruling are in appendix A.

## 4.6 Earth's night side

The art direction leaves one question about Earth to this document: whether its night side shows the lights of settlement. Until it is answered, that side is dark except for moonlight, lightning and the player's own Sites (art direction 10, section 2).

**Earth's night side should show them.**

- **Earth is inhabited in the campaign's world.** Everything up to 1 January 1951 happened as in history (GDD 9.1), and the agency's people live there. A planet with no lights would say otherwise, on the first night pass of the first orbit.
- **The pattern must be measured.** It comes from one published map of night lights made from satellite data, used as it is. The game invents no city and moves none. The map to seek is an average over a year with fires, fishing fleets and aurora removed, because a single night's wildfire would otherwise burn in the same place for a century.
- **One map serves the whole campaign.** The pattern is that of the map's own year, in 1951 as in 2060. The campaign simulates no growth of settlement, and a history of lights drawn for it would be invented. The credits say what the map is and when it was measured. The art direction may dim the whole map by one factor, must never brighten it, and must not redraw it. The map is the ground's own light. Passing it through the game's air, clouds and eye, as every other light passes, is not redrawing: cloud hides a city, and a lit cabin drowns one.
- **The map is not drawn nearer than it can speak.** A cell of such a map is about half a kilometer across. From the ground it would be a square of glowing soil, and it would glow under the player's own test stand, because the map holds the lamps of real launch sites. So the art direction draws the map only where a cell is small in the view, fades it as a cell grows and draws nothing where a cell would show as a cell. By its first values, a view 60° tall with no magnification shows the map in full beyond about 45 km from the eye and not at all within about 22 km (art direction 10, section 2). This is within the ruling, which protects the pattern, on three conditions. How much of the map is drawn depends only on how large a cell is in the view, and never on the place, the date or what the player has built. A magnified view follows the same rule. And from orbit and from high flight, seen without magnification, nothing is held back.
- **The lights have one chosen color.** The map holds brightness and no color. The art direction gives the lights one color, the same everywhere and through the whole campaign, and the credits should say that the color is chosen and not measured. A color that differed from place to place would be invented.
- **It is scenery.** No instrument reads it, no Procedure depends on it, and nothing the player does changes it. The player's own Sites light themselves, as the art direction already says. The map also shows the lamps of real launch sites whether or not the player has built there, which is accepted, and a player's own Site adds its lamps on top.
- **No names, lines or labels** (GDD 9.7). Where the real pattern follows a border, it shows as it does from orbit and nothing marks it.
- **If no map can be cleared for use, the night side stays as the art direction has it now,** and nothing in this document depends on the lights. Clearing a source belongs to the license manifest (TECH 06, section 5).
