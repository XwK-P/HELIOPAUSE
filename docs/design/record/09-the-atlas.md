# 9. The Atlas

The Atlas is what the agency knows about the worlds, the Sun and the space between them. It begins in 1951 with what was published then, some of it wrong, and it changes only when something of the agency's measures (GDD 7.5). The Simulator, the planner and every forecast work from it. The real flight meets the world itself.

How a reading changes an estimate is the simulation's ([document 14](../../simulation/14-world-knowledge.md)). This document says what the player sees of it, when, and in which words. It never shows the truth, and nothing on it may tell that there is something the agency has missed (1.6).

## 9.1 The pages

One page for each world of the installed release, one for the Sun, and one for the space between the planets. **Every world has the same sheets with the same quantities,** whether or not there is anything to find, so a row that says "no data" tells nothing (9.5):

| Sheet | Holds, by the quantities of WLD-M1 |
|---|---|
| **Where it is** | Position along its orbit, distance scale, how it turns, seasons |
| **Mass and pull** | Mass parameter, size and shape, gravity by degree |
| **Air** | Pressure, density and temperature against height, what it is made of, wind in three layers, dust |
| **Ground** | The map (9.4), slope, rocks, temperature by day and by night, the strength of the soil, ore |
| **Around it** | Radiation, magnetic field, stones and dust |
| **Weather,** for the Earth | For each Site the forecast with its band, for as many days as it says anything |

The Sun's page has its activity, the forecast of storms and what watches it. The page between the planets has what lies between them, cosmic rays, stones and dust, and from 1 January 1955 on, when the first estimate of it was published, the edge of the heliosphere.

**The first page is the Earth's.** The first thing that the Atlas gains in a campaign is a few rows of the upper air, from the first sounding rocket (CAM 2.4), and one guided step leads there ([teaching, 7.4](../teaching/07-the-first-two-hours.md)).

## 9.2 A quantity

Each quantity is one row, and says three things: its value with its band, how that is known, and since when.

| Status (WLD-M1) | Row |
|---|---|
| No data | "Radiation around Venus: no data." |
| Published | "Air pressure at the ground of Mars: 6 to 1,200 mbar. Published, never measured." |
| Measured | "Air pressure at the ground of Mars: 4.1 to 9.7 mbar. Measured by Mars probe 1, 14 July 1961." |

The numbers here are examples. The measuring unit is the last one that narrowed the band by a tenth or more, and the date is that on which its reading arrived.

- **The band is the one band of the game,** the range that holds the truth 99 times in 100 (GDD 5.5), so from the 0.5% to the 99.5% point of the estimate. Document 14 prints ranges of 90%. They are for its own tests, and no page shows them.
- **Two explanations are two rows.** Where rival explanations each have a weight of more than 5% and their 90% ranges don't overlap (WLD-M2), each has a band of its own, with its name: "Firm ground: …" and under it "Deep dust: …". Their order is always the same. No page shows a weight, also not by the order, because that would be a chance. Under 5% its row goes, as it does from the branches of a plan (PRE-M4). Under 1% it is refuted (document 14), and a line of the history says so: "Deep dust: given up after Moon lander 1." The two components of an ordinary published value, as published and with its method in doubt, aren't rival explanations. They say the same with more or less trust, so they are one row with one band.
- **A row opens to its history:** the published value, then a line for each measurement that narrowed the band by a tenth or more: date, unit, instrument, the band after it. A plot draws the bands one under the other. At most 16 lines are kept with each quantity, and when it is full, the one that narrowed least goes (first figure).
- **What an instrument gets wrong in general** is part of the estimate, so three flybys leave a wider band than one flyby and one probe. The history shows it: the second line of the same kind moved almost nothing.
- **"Why so wide?"** works on each row (8.6), and names what hasn't been measured.
- **A promise can ask for a width** ([design of Sites, 6.1](../sites/06-commitments.md#61-what-can-be-promised)): "The air at 200 km to within 10%". That is half of the band as a share of the value halfway between its two ends, or in the unit of the row where the row's zero means nothing, as with a year or an angle. With two explanations it counts from the lowest end of the two bands to the highest.

## 9.3 When a reading enters

- **At the moment it reaches somebody who can use it:** the Earth, or a crew that it reaches. A reading aboard a lost vehicle is lost (WLD-M6).
- **It doesn't wait for the end of a flight** or for a result to be kept. A probe that flies for forty years teaches as it goes. Going back to a gate takes the readings with it, like everything else (1.5).
- **One line of the history a day,** at most, for each quantity and unit, dated with the day.
- **A crewed vehicle carries a copy** of the Atlas as of its last contact. In release 1 there is no difference that anybody could notice, and there is one Atlas. The document on Crew settles it for the years when light needs hours.

## 9.4 Maps

A map shows what has been surveyed, at the detail at which it was surveyed, and never more. It never borrows a height or a picture from the world itself.

| Area | Drawn as |
|---|---|
| Surveyed | Heights averaged over the spacing of the survey, with its height error (WLD-M7) |
| Not yet surveyed by the agency | Hatched, "not yet surveyed" |
| Mapped by no real mission | Cross-hatched, "unmapped". That comes from the body's file and stays so also after the player's own survey, which then lies over it: "Surveyed by {unit}. No real map exists: this ground is made up." |

- **Pointing at a place** says how well it is known: "Heights every 100 m, to 100 m. Position to 300 m. By Moon orbiter 1." Slope and rocks have a row where a source read them.
- **On it stand** the agency's Sites, where its machines rest, where its wrecks lie as far as anybody knows, and each place where soil was measured. Each leads to the page of its unit. A silent machine stands where it was last known, with the date.
- **A plan can be laid over it:** the region in which a vehicle will come down, drawn once for each explanation (WLD-M8).
- **Next to each edge that rests on it** a plan says "published, never measured" or "no data", if that is so (WLD-M9, fairness rule 2). A plan with a crew lists it among the open threats, which the player has to acknowledge.

## 9.5 Something new

**The Atlas doesn't hint at what nobody suspects.** In 1951 that is so of the Earth's belts, the solar wind, the lumpy pull of the Moon and Jupiter's radiation. Each world has a row for radiation, a magnetic field and a finer pull, and each says "no data", the Moon's as well as Jupiter's. The word for what is there comes with the measurement. The page doesn't count what is missing.

Three steps lead to it:

1. **A warning.** A channel shows what the belief can't explain (WLD-M9). One line stands at the top of that world's page, and in the log of the flight: "Not as expected: the particle counter of Satellite 1, 2,100 km up, 3 May 1956. The counter, its power supply, or the world is not as believed." The names of the faults come from the simulation (PRE-M13). "Or the world is not as believed" is always the last.
2. **A measurement.** The belief has taken in the readings, and either the next day gave no warning, or the vehicle is no longer where it read them. A probe crosses the Earth's belts once, in hours. The row has a value now.
3. **A name.** The row gets its word, and one line stands in the Chronicle: "The Earth has belts of radiation. Satellite 1 measured them, 2,100 km up." The warning goes from the head of the page and stands in the history of the row.

If it was the counter, the line goes when the fault is known: "Not as expected, 3 May 1956: the counter had failed." If neither is ever settled, the line stays.

**What can be found** in release 1:

| The row before | Afterward |
|---|---|
| "Radiation around {world}: no data." | "Belts of radiation: {dose rate} at {height}", one line for each shell that was crossed. Where there is none: "Radiation: {dose rate}, no more than between the planets" |
| "Magnetic field: no data." | "Magnetic field: {strength} at the equator", or "none stronger than {value}" |
| "What lies between the planets: no data." | "Solar wind: {speed}, {density}" |
| "Pull, finer than its flattening: no data." | "Uneven pull: known down to features of {size}" |
| "Stones and dust: published, never measured." | "Holes in a square meter of 1 mm aluminum: {number} a year. Measured by …" |
| "Air above 120 km: published, never measured." | The same row. If the new band lies outside the old one, its history says "Not where it was published" |
| No row before 1955. Then "Edge of the heliosphere: published, never measured." | A row for the shock and one for the edge, with date and distance of each unit's reading, once it counts as one (10.4). The direction of the nose, once two units have read it |

## 9.6 What it does

- **It makes the bands of plans.** That is all its effect. It opens nothing, pays nothing, and nothing in the game asks how complete it is.
- **It answers "why so wide?"** wherever a plan rests on it (8.6).
- **Studies ask it for facts** (10.4), such as the output of a solar cell above the air.
- **A forecast says what it rests on:** "Wind aloft on 4 March: 6 to 31 m/s. No weather observations over the ocean."
- **It has no list of worlds visited** and no marks for firsts. What was done there is the Chronicle's.

## 9.7 Where the release ends

Every world with air has its air, its pull and its radiation in each release. Until a release makes it landable, one thing is missing: its ground ([CAM 4.5](../campaign/04-bodies.md#45-air-and-contact-on-a-world-that-is-not-yet-landable)). The Record says so by name, invents no cause, and calls nothing a failure that wasn't one.

**On its page** the sheet "Ground" begins with one line: "The surface of the Moon is not modeled in the installed release. Vehicles can reach it. What they find there is a plain surface and says nothing about the Moon." What had been published by 1951, and what the agency's own probes surveyed, stands below as on any world. A touch adds nothing to the soil.

**Before the touch** the rows of the planner and of each gate are those of the interface direction, section 5. They are right as they stand, and are final with this document.

**After it,** by what arrived and how. If no instrument told of the touch, because the vehicle was silent by then or behind the Moon, the result is 7 and the words are those of 10.7.

| | Nobody aboard, up to 3 m/s | Nobody aboard, faster | A crew aboard, up to 3 m/s | A crew aboard, faster |
|---|---|---|---|---|
| Event 40, `words` | 6 `rested-unmodeled` | 7 `struck-unmodeled` | 6 `rested-unmodeled` | 2 `struck`, as on any world |
| The test's `result` | 8, touched ground that the release doesn't model | 8 | None yet: the flight goes on | What it is on any world |
| The panel after the test | "Moon probe 2 touched the Moon at 1.4 m/s." | "Moon probe 2 struck the Moon at 2,310 m/s." | None | As after any loss |
| Below it, always | "The surface of the Moon is not modeled in the installed release, so its flight ends here. Every reading that arrived counts." | The same | – | "The surface of the Moon is not modeled in the installed release." |
| Inquiry | None | None | None | As on any world, and its cause is in the flight |
| The unit | "At rest on the Moon since 4 May 1966. It takes no commands: the surface was not modeled in the release of that time." | "Struck the Moon on 4 May 1966." | In use. Its page has the line for a crew, below | Lost, or as after a soft touch |
| The Chronicle | "Moon probe 2 came to rest on the Moon. Contact ended with the touch." | "Moon probe 2 struck the Moon." | "Pathfinder 3 touched the Moon with Vance and Ortiz aboard, and came to rest." | The words of 10.7 if somebody died |

(Names of units and people here are made up.)

- **It is a contact and never a landing,** in every text. No fact of 10.4 comes true by it, so no first and no capstone. The first soft touch of a world by the agency's machine is an ordinary line of the Chronicle.
- **What failed before the touch** has its causes and its Inquiry like anywhere (technical design 02, section 8).
- **What the touch broke, with nobody aboard,** isn't listed as broken. The unit is at rest or it struck.

**A crew at rest there.** The vehicle is a working vehicle that can't go anywhere, or hardly ever can. The words are plain, because these people are in danger and the game knows it:

- **On the page of the flight,** below its head, as long as they are there: "At rest on the Moon since 4 May 1966, 13:20. The surface is not modeled in the installed release, so nothing can be done outside. Aboard: Vance, Ortiz. Air for 6 to 8 days."
- **The figure is that of the store that ends first,** with its band, from the vehicle's own sheet. The entry on the Manifest has the same words, and the same store raises its caution and its alert as on any flight.
- **The way home** is the row of the interface direction, and says "none" where there is none.
- **If they lift off again,** the flight goes on, and the Chronicle has a line for it: "Pathfinder 3 left the Moon."
- **If they die there,** the vehicle, the store and the plan are the cause, never the missing surface. An Inquiry opens (GDD 7.6). Its trace ends at the decisions that brought them there: the go at the last gate, past the row that said "Way home: none", is an override and stands in the chain by name.
- **The release is named once in each text** and not repeated as an excuse. The sentence always says what is missing in the game and never what the crew "couldn't" do.

**When a later release brings the ground,** nothing on record is rewritten. The old lines say "not modeled in the release of that time". The machine that came to rest stays as it is, on the ground that the save has kept for it. The first landing on that world is still ahead. A crew that is still alive there takes up its work under the new release, on that same ground.
