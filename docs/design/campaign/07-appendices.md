# 07 Appendices

## Contents

- [Appendix A. Decision tests](#appendix-a-decision-tests)
- [Appendix B. Reference facts and their sources](#appendix-b-reference-facts-and-their-sources)
- [Appendix C. Decision log](#appendix-c-decision-log)

## Appendix A. Decision tests

A later document must answer six questions for every feature it adds (GDD 2.6). This document adds no noun, no place and no verb. It adds the features below, and each row answers the six questions in order.

| Feature | 1. Noun | 2. Prediction, Commit, finding out, hand-over | 3. Place | 4. Headless, and the outside reference | 5. Help? | 6. Feel-review cost |
|---|---|---|---|---|---|---|
| The way-home row (CAM 1.9) | Procedure: it is a reading of a flight plan against the Article's Margin Sheet | It predicts the best return still open. Each crewed Commit Gate reads it. The Record keeps the gate's limit and any override. A delegated flight carries the same limit. | The Pull-Back's planner, and the Console at each gate | Yes. Apollo 11's return in SIM `missions/apollo-11.md` for Era II. No outside reference exists for Era V. | Not Help | None |
| The ledger test (CAM 1.4) | Record | It predicts a Site's stocks with the uncounted deliveries removed. The Commit is the route's. The year or the window is the finding out. The routes run unattended. | The Manifest and the Record | Yes. The supply figures of SIM 07. No real station was supplied without controllers, and the answer says so. | Not Help | None |
| A named gap on a wide band (CAM 1.2) | Record: the Atlas and Heritage | It serves every prediction, by saying what would narrow it | Wherever a band is drawn | Yes. An agent reads the named gap as text. The reference is the simulation team's instrument table (SIM 14). | Not Help. It is shown to everyone. | None |
| The window list (CAM 2.9) | Procedure: a flight plan | It predicts a crossing year with its band for each window. The Commit is the launch. The crossing is read decades later. Tending runs on standing orders. | The Pull-Back's planner | Yes. The simulation team's study of the escape probe, with Pioneer 10 and the Voyagers behind it. | Not Help. Taking the reference window is Help, and it changes the work only. | The feel-list moment "the Long Shot's departure for Jupiter" |
| The Long Shot's title, and defaults for every tending decision (CAM 2.9) | Record for the title. Procedure for the standing orders. | Each decision predicts what the probe will still be able to report. The Commit is the order sent. The finding out is the next report. The orders run unattended. | The Manifest and the Console | Yes. Three copies are compared each week. The reference is the same study. | The default orders are Help: they change who decides, and never what the probe can do. | The feel-list moments for the termination shock and the crossing |
| Planetary radar at a tracking station (CAM 2.4) | Site | It predicts the echo's delay. The Commit is the session. The Atlas gains the astronomical unit. Later sessions are delegated. | The Console of the station, and the Record | Yes. The radar value of 1961 in SIM 14. | Not Help | None |
| Launch sites and the site file (CAM 2.7) | Site | It serves every launch: it sets the inclinations reached and the help from rotation | The Manifest, which founds Sites (GDD 2.5), and the Pull-Back's planner, where a window is compared | Yes. Published coordinates (appendix B.2) and the simulation team's Earth constants. | Not Help | None |
| The Manifest's short list of Studies, and suggested Commitments (CAM 1.3, 1.7) | Site: the workforce and its queue | A Study's finishing date is predicted, starting it is a Commit, and the family opens. A suggested Commitment is a dated prediction the calendar judges. | The Manifest | Yes. No outside reference exists for a workforce, and tuning is headless. | Not Help | None |
| Work in a suit (CAM 3.2) | Article for the suit, Procedure for the work | It predicts consumables at the hatch on return. The Commit is the egress. The Record gains a sample, an instrument or an inspection. A crew repeats a certified outside task without the player. | The Console, in first person | Yes. Apollo 11's time outside, and the walk-back rule of SIM 07. | Not Help | One moment on release 2's feel list |
| A crew's Console commanding a vehicle near it (CAM 3.4) | Crew, acting through a Console generated from the Article | The same as any flight. What changes is which Console holds the vehicle, and the Record names it. | The Console | Yes. The round-trip limits of GDD 5.13 are checked as arithmetic. No outside reference exists for a crew flying a lander from Mars orbit. | Not Help | One moment on release 4's feel list |
| A crewed vehicle that stays a working vehicle after a soft contact (CAM 4.5) | Article | It predicts the contact speed and the liftoff's wide bands. The gate says what the release lacks. The Record gains a contact. Nothing is handed over. | The Console and the planner | Yes. The reference is the simulation team's contact model, reduced to a plain surface. | Not Help | None |
| "The Atlas as of this date" in Free Flight (CAM 2.12) | Record | It serves planning, by setting bands from what was known on a date | The Record | Yes. The dated table of SIM 14. | Not Help. It is a setting of Free Flight. | None |

## Appendix B. Reference facts and their sources

Numbers taken from the game design document, the simulation documents or the architecture documents are cited where they appear and are not repeated here. This appendix holds the real-world facts this document brought in itself. Each was read in its source on 25 or 26 December 2026. The few facts that could not be checked are marked unconfirmed where they appear and are listed in CAM 6.7.

### B.1 Sources

| Key | Source |
|---|---|
| [W1] | Wikipedia, *List of rocket launch sites*, read through a mirror of the page. <https://en.wikipedia.org/wiki/List_of_rocket_launch_sites> |
| [G1] | J. McDowell, *General Catalog of Artificial Space Objects*, table of launch sites, updated 24 December 2026. <https://www.planet4589.org/space/gcat/tsv/tables/sites.tsv> |
| [W2] | Wikipedia, *List of solar cycles*, which gives the smoothed sunspot numbers of the Royal Observatory of Belgium, version 2.0. <https://en.wikipedia.org/wiki/List_of_solar_cycles> |
| [N1] | NASA Goddard Space Flight Center, *Mars Fact Sheet*. <https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html> |
| [S1] | `docs/simulation/reference/constants.md` |

### B.2 Launch sites

| Site | Latitude | Longitude | Source | Cross-check |
|---|---|---|---|---|
| Cape Canaveral | 28.46675° N | 80.55852° W | [W1] | [G1] gives 28.4600, −80.5400 |
| Kourou | 5.23739° N | 52.76950° W | [W1] | [G1] gives 5.2333, −52.7517 |
| Kodiak | 57.43533° N | 152.33931° W | [W1] | [G1] gives 57.4359, −152.3378 |
| Mahia Peninsula | 39.26044° S | 177.86431° E | [W1] | |
| Tyuratam | 46.0° N | 63.0° E | [G1], which rounds both | |
| Woomera | 30.95875° S | 136.50366° E | [W1] | |
| Alcântara | 2.3160° S | 44.3676° W | [W1] | |
| Andøya | 69.2943° N | 16.0207° E | [G1] | |

The game's own site files must take their coordinates from a primary survey when the sites are built. These are good to the precision the campaign design needs, which is a tenth of a degree.

The eastward speed of the ground at each site follows from the Earth's equatorial radius, 6,378.1366 km, and its sidereal rotation, 0.99726968 days [S1]: 465 m/s at the equator, times the cosine of the latitude.

### B.3 The Sun over the reference calendar

The Sun follows its real record while one exists (GDD 6.8). These are the cycles the reference calendar of CAM 1.6 passes through, from [W2].

| Cycle | Starts | Maximum | Smoothed sunspot number at maximum | What the reference campaign is doing |
|---|---|---|---|---|
| 18 | February 1944 | May 1947 | 219 | The campaign starts on its declining side |
| 19 | April 1954 | March 1958 | 285, the highest in the record | First orbit and first return from orbit. The capstone of 1960 comes as it declines. |
| 20 | October 1964 | November 1968 | 157 | The Long Shot leaves at the minimum before it. Era II's crews fly as it rises. |
| 21 | March 1976 | December 1979 | 233 | Era III: a strong maximum thickens the high air under a station |
| 22 | September 1986 | November 1989 | 213 | |
| 23 | August 1996 | November 2001 | 180 | The reference Long Shot crosses in about 2006, as it ends |
| 24 | December 2008 | April 2014 | 116 | |
| 25 | December 2019 | October 2024 | 161 | |

With the whole Sun generated from the seed, none of this applies (CAM 2.13).

### B.4 Mars

| Quantity | Value | Source |
|---|---|---|
| Synodic period, the mean time between windows | 779.94 days | [N1] |
| Sidereal orbit period | 686.980 days | [N1] |
| Length of day | 24.6597 hours | [N1] |

The Era IV capstone uses 780 days (CAM 1.4).

### B.5 Real firsts used as answer keys

Every real first named in documents 02 and 03 is taken from GDD appendix C.6 with its date unchanged: Sputnik 1, Explorer 1, Luna 1, Discoverer 13, Vostok 1, Mercury-Redstone 3, Voskhod 2, Gemini 6A and 7, Luna 9, Gemini 8, Apollo 8, Apollo 11, Salyut 1, Pioneer 10, and the first landing and first reflight of an orbital booster. Where a rung has no entry there, the ladder says so, and CAM 6.4 asks for one.

## Appendix C. Decision log

### C.1 How this document was made

Two campaign concepts were written independently before this document: one starting from the whole arc of five eras, and one starting from the player at the desk in the first hours. The campaign designer compared them with each other and with an earlier set of notes, re-read the game design document's rules against each disagreement, and checked every number against the simulation and architecture documents or computed it in the scripts under `checks/`. Where the concepts and the notes disagreed, the tables below say which way this document went.

### C.2 Adopted

| # | Decision | Reason | Where |
|---|---|---|---|
| 1 | Exactly five families are open on the first day, with a one-use battery and a range radio inside guidance and avionics | The game design document requires that the first flight need only the five. A sounding rocket still needs minutes of electricity and a radio to the horizon. | CAM 2.2 |
| 2 | A Study's prerequisite is one fact that states the problem the Study solves, and it never counts | A count is a grind, and a fact names the flight that showed the need | CAM 1.3 |
| 3 | The generator Study needs a measured solar array, not the lunar flyby and not the capstone | A measured array states the problem at Jupiter. A flyby does not. | CAM 2.3 |
| 4 | The capsule Study accepts a payload that broke up, if its entry was tracked | A loss is progress, and the trace of a breakup teaches more than a recovery | CAM 2.3 |
| 5 | The first delegated launch to orbit comes before the capsule | Orbit is certified by hour seven. Handing it over is the first large reward for prediction, and it fills the slow hours of capsule development. | CAM 2.4 |
| 6 | The reference path has two launchers | First orbit is due near hour five, and a launcher that carries a capsule cannot be had by then | CAM 2.4 |
| 7 | A planetary radar session is a rung | The distance scale of 1951 cannot aim a probe at Jupiter | CAM 2.4, 2.9 |
| 8 | The Long Shot is the first uncrewed Article whose flight plan, at the Commit for its escape burn, predicts that it leaves the Sun for good. The title never moves. | Accidents, spent stages and a lost first probe all need an answer, and a title that moves would be a private rule | CAM 2.9 |
| 9 | The reference capstone is about 1960 and the reference Long Shot leaves in July 1964 | A plausible pace, the tracking station's reach, and the lesson that four windows in a row are worse than waiting | CAM 1.6 |
| 10 | The agency is the only source of knowledge in a campaign | A closed list of Rules, a world with one space program, and no progress for waiting | CAM 1.5 |
| 11 | The way home is shown on every crewed flight plan from Era I | It should be learned when it is easy | CAM 1.9 |
| 12 | The capstones of Eras III and IV are judged by removing the deliveries that do not count from a ledger | The player may still fly for pleasure, and a failed flight does not restart the year | CAM 1.4 |
| 13 | Era III's own session is "refly or retire", Era IV's is "the letter", Era V's is "ask and wait" | Each is a session no earlier era could have had | CAM 1.8 |
| 14 | Dose is the central limit of Era V, and the document says what the expedition costs its crew | The simulation team's own figures put it at several times a career limit | CAM 3.5 |
| 15 | The small bodies and outer moons are named, and Europa is landable while its dose forbids a crew | "Mapped" is a claim about data, and physics should say no before a rule does | CAM 4.3, 4.4 |
| 16 | A crew that touches a world not yet landable stays alive in a working vehicle | Stranding a crew for a reason that is not physics breaks the game's first promise | CAM 4.5 |
| 17 | The budget is counted in five kinds of work, and the weekly run flies the shortest path | A count of flights alone hides two thirds of the cost | Document 05 |
| 18 | Three copies of the Long Shot are flown each week and must report different crossings | It is the only check that tending is a decision and not upkeep | CAM 2.9 |
| 19 | The launch sites of release 1 are Cape Canaveral, Kourou and Kodiak | A middle case with the real answer keys, the easy site, and the hard site with its own reward | CAM 2.7 |
| 20 | The window list shows each window's difference from the selected one, and the crossing year is a Call offered at the Commit and again at the termination shock | The simulation team's band at the Commit is 63 years wide, and what the planner really knows is the order of the windows | CAM 2.9 |
| 21 | The solar observatory carries the plasma probe and the ultraviolet photometer that the Long Shot's window needs | It gives the satellite with the thinnest use in Era I a reason the player has just met, and it needs no new kind of Article | CAM 2.8 |
| 22 | Earth's night side shows the lights of settlement, from one measured map that never changes | The campaign's Earth is inhabited, a generated pattern would be invented, and a history of lights would be too | CAM 4.6 |
| 23 | The five choices put to the executive producer stand as written, including the last expedition as its crew's last flight | The executive producer left them to the team, and the senior producer decided them on 26 December 2026. The sizing of the ship stays open with the simulation team (ask S11). | CAM 6.1 |
| 24 | The plain surface under a crewed vehicle lies on the ground the installed release holds for the body, and the first touch of any vehicle is found there | The art direction showed that the reference shape, which the first version named, lies kilometers from the Moon's drawn ground in release 1 | CAM 4.5 |
| 25 | The night-light map is not drawn near the eye, and its lights have one chosen color | A cell of the map is half a kilometer across and holds brightness only. What is drawn depends on nothing but how large a cell is in the view, so the pattern stays the measured one. | CAM 4.6 |
| 26 | The rule that no reference vehicle needs a solid motor is about the solid motor family. The fixed small motors for escape, retrofire and separation belong to the part that fires them. | The Bench design asked. The slice's own capsule comes with an abort system, and the real flight it is checked against fired retrorockets, so the wider reading never held. The purpose is only that dropping the family breaks nothing. | CAM 2.3, 2.12 |
| 27 | Landing legs are not brought forward to release 1. A crew that touches a world not yet landable will hardly ever be able to leave there. | Production decided it on 27 December 2026, after the simulation team tried the plain surface. No rung of Era I stands a crew on another world, and the reason is physics, said before the Commit. | CAM 4.5 |

### C.3 Rejected

| # | Idea | Why it was rejected | Replaced by |
|---|---|---|---|
| 1 | A sixth family open on the first day | The first two hours have no room for it, and every later family answers a problem the player should meet first | CAM 2.2 |
| 2 | A Study that asks for a number of flights or firings | Repeats teach the Record nothing (GDD appendix B.3) | CAM 1.3, rule 2 |
| 3 | Hydrogen, kerosene or an engine cycle as a Study | A Study opens a family or a technology with its own label and nothing smaller (GDD 6.7) | A Site expansion where storage is the limit |
| 4 | An Era I that ends in 1958, with the Long Shot leaving in December 1957 on the reference calendar | The pace is implausible, the agency has had no time to build the station that hears Jupiter, and the lesson of the bad windows is lost | CAM 1.6. The early window stays open to a fast player. |
| 5 | Discoveries by the world's other scientists arriving on their real dates | CAM 1.5 gives three reasons | The dated table serves the Almanac and Free Flight |
| 6 | The way home as a line of the Margin Sheet | It depends on the flight plan and not on the Article alone | A row in the planner and at each crewed Commit Gate |
| 7 | "A pad-flow edit" as Era III's session, and "a fusion test series" as Era V's | A pad flow is a queue, and a test series is Era I on a bigger stand | CAM 1.8 |
| 8 | A second near-Earth asteroid in release 4 | It costs what a landable world costs and teaches what the first one did | One asteroid, and Ceres in release 5 |
| 9 | A cap on the number of flights in each era as the whole budget | Flights are a fifth of the cost | The ledger of document 05 |
| 10 | Launch sites named after their facilities or programs, or invented places | Real names of agencies and programs are not used (GDD 9.7), and the game design document asks for real locations (GDD 9.1) | Place names |
| 11 | Tanegashima and Sriharikota on the list of sites | Their coordinates could not be confirmed in the sources used | CAM 6.7 |
| 12 | Driving a vehicle on the Moon in release 2 | It is a second kind of surface play in an era that already has two walls | It comes with the lunar base in Era IV |
| 13 | A rule that the crew must reach the coda, or that orders the crossings | The crossing belongs to whichever machine reads it first, and nothing in the game makes the coda happen (GDD 6.10, 6.11) | A Commit Gate at the crossing |
| 14 | Rehearsals in the weekly automated run | Rehearsals are for people | Document 05, rule 6 |
| 15 | Calling the Era IV colony self-sufficient | No loop in the simulation documents closes | "Lasts a full window on its own stores and loops" |
| 16 | Showing the ladder to the player as a list of firsts to achieve | It would be a mission list (GDD 2.2, 7.5) | The four sources of direction in CAM 1.2 |
| 17 | A flyby of Jupiter at 10 radii or more for the reference probe | The study's dates for the smaller probe assume a closer pass, and no figure exists yet for a distant one | The pass Pioneer 10 flew, with the distant pass as the player's choice (CAM 2.9; CAM 6.2, S6) |
| 18 | A crossing band of two to three years at the Commit | The simulation supports it at no moment before the crossing. Its band at the Commit is 63 years wide for a first probe. | The simulation team's bands, and a Call offered twice (CAM 2.9) |
