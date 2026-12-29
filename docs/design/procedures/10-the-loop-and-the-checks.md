# 10. The loop in flight, checks and open points

## 10.1 The positions

At the Stand one voice has the loop (4.9). From the first flight on there is a controller for each kind of thing that can go wrong, and the person aboard. A position is a role with a voice. It isn't a member of the Crew and has no name, no pay and no mood (GDD 9.2).

| Position, as in the caption | Speaks for | Its parts and readings |
|---|---|---|
| CONTROL | The flight: gates, answers, steps, aborts | None. It has the voice of TEST CONDUCTOR |
| PAD | The pad, until the liftoff | `pad` |
| PROPULSION | The engine and what feeds it | `engine`, tanks, hull |
| GUIDANCE | Where it is and where it points | `guidance`, `nav`, `jets` |
| CABIN | The person and what keeps them alive | `capsule` without its separation, its shield and its bag |
| RECOVERY | Getting out and coming down | `tower`, `chutes`, the separation, the shield, the bag, the ship at the splashdown |
| The call sign of the flight | What the person aboard sees, hears and feels | – |

- **Each family names its position** with one field, `position`, in its file, and a channel can name another one. A family without it belongs to PROPULSION on the pad side of the separation and to CABIN on the other.
- **The list is fixed** and ships with the game. A vehicle without a part has no controller for it: a rocket without a crew has no CABIN. Later stages add positions, and none is ever renamed.
- **A Site has its own CONTROL** later, and is called by the name of the Site.
- **One voice, one position,** for the whole campaign (audio direction). A listener knows after three flights who is speaking.

**The call signs.** A flight with a person aboard has one, and it stands for the person and the capsule both. It comes from this fixed list, because a voice has to say it:

Bishop, Canyon, Dover, Emerald, Garnet, Harbor, Indigo, Juniper, Lantern, Marble, Needle, Orchard, Pepper, Quarry, Raven, Saddle, Timber, Velvet, Willow, Zephyr.

- **The next one that wasn't used** is offered with the plan, and the player can take any other. After the twentieth flight the first comes again with a number: "Bishop Two".
- **No two begin with the same letter,** each has two syllables or three, and none sounds like a number, a position or a word of the loop. So they can be told apart on a narrow band.
- **A name that the player types** for a vehicle or a person stands in captions and in the Record and is never spoken (technical design 06).
- **Before release** the list goes through the search for marks and for names of real flights that all names in the game go through. One that fails is taken off, and the next letter follows.

## 10.2 What is said in a flight

The rules of 4.9 hold: nothing is said that no instrument has shown, each line is said once, and a `note` of a supplied text is said as it is written. The notes are spoken by CONTROL. What a flight adds:

| When | Who | Line |
|---|---|---|
| The go gate has been open for 1 s | Every position with a row in it, in the order of the text | "Pad is go." "Propulsion is go." Or: "Cabin is no go. Cabin pressure." CONTROL at the end: "Waiting for your go." |
| Any other gate that waits for an answer opens | CONTROL | Its name and the time: "Let the tower go. Eight seconds." |
| The answer | CONTROL | "We are go.", "No go.", "Going past the limit." |
| A gate that went by itself | CONTROL | "Liftoff.", its name |
| "Ignition." and "Mainstage." | PROPULSION | As in 4.9 |
| Dynamic pressure has fallen by a twentieth from its highest | GUIDANCE | "Highest dynamic pressure is behind us." |
| The first order to stop the engine, if it ran | PROPULSION | "Cutoff." |
| The tower's reading ends, by an order | RECOVERY | "The tower is away." |
| The booster's readings end, by an order | RECOVERY | "The capsule is free." |
| 10 s after the cutoff | GUIDANCE | The Call's reading, as the instruments predict it: "Highest point will be 189 kilometers." |
| The gauge says "no air" for the first time, on the way up | The person aboard | "The air is gone. The sky is black." |
| The climb rate passes zero, over 50 km | GUIDANCE | "Highest point, 189 kilometers." |
| The load passes 0.05 g on the way down | The person aboard | "I have weight again." |
| The load has fallen by a fifth from its highest on the way down | CABIN | "Highest load, 11 g. It is falling." |
| `drogue_open` reads 0.9, `main_open` reads 0.9 | The person aboard | "The drogue is open." "The main parachute is open." |
| The capsule is down | CONTROL | The note of the text. Then 4 s later RECOVERY: "The ship hears you." if there is a link |
| A caution | The position of its reading | "Cabin pressure, caution." |
| A warning | The same | "Cabin pressure, warning." with the reading: "30 kilopascal." |
| An abort, a rule that trips, a run that gives up | CONTROL | "Abort, abort, abort." and the words of the rule. Then the note of the ending |
| A radio link that was lost for more than 10 s is back | CONTROL | "We read you again." |

- **A position with rows that are go and rows that aren't** says that it is no go and names the first row that isn't. So a call has at most six lines, one for each position on the ground, and CONTROL's last one.
- **The 100 km line is never spoken.** Nothing happens there (9.4).
- **On the pad the loop is a wire:** full in tone and without delay. From the liftoff it is a radio. Its delay, its noise and its silences are those of the link (audio direction, 5). When the ground can't hear the capsule, only the person aboard is heard in the cabin, and only in the cabin.
- **What the ground says about the vehicle** it has from the ground's readings. So in the cabin a warning lights before it is spoken, and with no link nobody speaks it.
- **If two calls fall together,** the order is: abort, warning, gate, answer, event, caution, step. The audio direction has the rest.
- **A hint of the Help** is said by the position whose part it is about.
- **Every line is a caption too,** with the position before it: "GUIDANCE: Highest point, 189 kilometers." The whole loop can be set to captions only.

## 10.3 Checks

They continue [6.1](06-checks-and-open-points.md#61-checks). PRC-05 already aborts the ascent at every statement, and PRC-16 already flies with the Copilot on every axis. "The planned flight" is the supplied vehicle with the four texts, the values of 8.10, and each gate answered with go when it opens.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| PAC-25 | The tables of documents 7 to 9 against the grammar, against BEN and against each other, the four texts, and the flight that comes of them: `checks/check_first_flight.py` | It ends with the code 0, and no line of its output begins with "FAIL" | The script | Component test |
| PAC-26 | The four files of 8.3 to 8.6 in the game's packs, compiled against the supplied vehicle | They are the texts printed there, to the letter, and compile without a message. 38, 64, 44 and 20 numbered lines | 8.3 to 8.6 | Component test |
| PAC-27 | The sentences that the game shows for the four texts and for one text made for the test that has every statement and expression of the language | The first four equal what the script prints, the fifth is filled from the tables of 1.2 and 7: 0 differences | 1.2, 7 | Component test |
| PAC-28 | The planned flight in time | Its events in the order of 8.7. With the figures of the reconstruction, each within 2 s of it up to the separation and within 2% after that | 8.7 | Headless mission |
| PAC-29 | The way out shown, read at 100 moments spread evenly from the start of the engine to the order for the main parachute, and at each the abort given in a copy, with a Copilot on one axis and all others in the player's hand. In half of the 100 the stick is held out from before the abort to the end | The first `note` that the run comes to is the one that was shown, and the capsule comes down on an open main parachute: 100 of 100. Each "until" that is shown lies within 0.5 s of the moment at which the row changes | 8.8 | Headless mission |
| PAC-30 | The entry with every channel of `nav` made invalid at 20 moments spread evenly from the separation to 10 km on the way down. The abort handle pulled twice, 1 s apart, at 10 moments between the cutoff and the separation. And the same 10 with pitch taken by hand, 9 s and again 11 s after the ending has set it | Drogue and main parachute open where the outside pressure passes 45 and 70 kPa, to 1 s: 20 of 20. In the 10 the heat shield is within 10° of the path when the load passes 0.05 g, and both parachutes open. In the other 10 the hand is refused at 9 s, and at 11 s the stick turns the capsule | 8.5 | Headless mission |
| PAC-31 | The result of a flight: planned, no go at each gate that asks, an engine that reaches 0.8 of its pressure, the abort handle in the count, in the climb and in the entry, a rule that trips, a lost capsule | 1; 2, 2 and 1; 2; 3, 3 and 3; 4; 5 | 8.11 | Headless mission |
| PAC-32 | The panel of the cockpit, for the supplied vehicle and one with a second set of parachutes | The rectangles of 9.5, to the cell. The second panel holds everything that 9.2 wants, nothing overlaps, and there are at least 3 strips | 9.2, 9.5 | Component test |
| PAC-33 | Every control in the cockpit, moved once by command and once by the pointer | Each gives the order of its channel, or says why not: 39 of 39 do something | GDD 12.3, 9.2 | Headless mission |
| PAC-34 | One flight watched from the seat and from the desk, with the link cut for 20 s in the climb, and an order given from each side before, during and after | The ground's reading equals the last one that was sent. Over 2 s old it shows its age. During the cut the ground's order is refused with words and the seat's acts | 9.2 | Headless mission |
| PAC-35 | Each of the six axes given to each of the three, one control taken by itself, the stick pushed in pitch only, one phase handed over until the next gate | Each control on board belongs to exactly one axis. Only the axis that was named changes hands. After the gate it is back | 9.6 | Component test |
| PAC-36 | A verb kept by the hand: the tower's, over its gate, in the planned flight and before an abort | The text's order is dropped, logged and named. The ending lets the tower go all the same | 9.6 | Component test |
| PAC-37 | Annunciators in the planned flight with 20 vehicles from different seeds. And each row of 9.9 with a made reading | None lights in the 20. Each row lights at its figures and not before | 9.9 | Headless mission |
| PAC-38 | The strips over the planned flight at each of the four lengths, and the gauge of the dynamic pressure | The paper moves only in jumps of a tenth, and more of it lies ahead of the live mark than behind. The gauge says "no air" exactly while the value is under twice its uncertainty | 9.4, 9.8 | Component test |
| PAC-39 | What is said: the captions of the planned flight, of a no go for the tower, of an abort at 100 s, and of a leak in the cabin with the link cut | The lines of 10.2 that belong to each, with their speakers, each within 0.1 s of when its reading shows it, plus the light time. No call has more than 6 lines | 10.2 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `seat/interfaces` | PAC-25 |
| `seat/copilot` | PAC-26, 27, 35, 36 |
| `seat/cockpit` | PAC-32, 33, 38 |
| `seat/game` | PAC-28, 29, 30, 31, 34, 37, 39 |

What a machine can't measure is on the feel list: whether the gate of the tower is a decision and not a reflex, whether the row of the way out is read in time, and whether a player with the abort handle in hand on the pad knows what it does.

## 10.4 The six decision tests (GDD 2.6)

| Question | The ways out | Who flies | The positions on the loop |
|---|---|---|---|
| 1. Which noun? | Procedure | Procedure | Console |
| 2. Prediction, Commit, finding out, hand-over | The Commit: it says what a no go costs before it is given | The hand-over, one axis at a time | The finding out |
| 3. Which place? | The Seat and the Console | The same | The same |
| 4. Headless, and against what? | Yes, against the run itself | Yes, against PRC-16 | Yes, the captions are a list. No outside reference |
| 5. Help: work or outcome? | Not Help | The Copilot is: it does work and changes no outcome (GDD 8.3) | Not Help |
| 6. Feel-review time | The first flight, which is on the list | The same | The same |

## 10.5 What this half needs from others

**The other ten families** ([Articles and the Bench](../articles/README.md))

- **The channels of 8.2** with their kinds, their phrases and their short names. Other names are fine, and the texts follow.
- **Two new fields for each family:** `axis` for a control (9.6) and `position` (10.1). And the rows of 9.3.
- **Rudders on the fins** of the booster, coupled with its vanes, so that the air can be felt to go (8.2, 9.4).
- **Rated figures** that the texts and cautions use: `jets.design.gas_pressure`, the highest dynamic pressure of the hull, what the heat shield stands.
- **The landing bag.** On water a capsule of this size at 8.9 m/s peaks at 26 g without one, and on land at 49 to 65 g (SRF-M9). An abort on the pad may come down on land.
- **Which engine the booster has.** GDD 12.3 says "the same engine", and the campaign (2.10) says another one. A rough run says that the supplied engine at 1.07 of its thrust lifts a capsule of 1.4 t to between 97 and 157 km, with a booster of 1.1 to 0.7 t without its liquids, and one of 1.8 t to less than 100 km. The texts are right for both, and only their numbers change.

**The technical design** (documents 05 and 06)

- **An abort takes every channel of the vehicle out of the hand** and ends the Copilot (9.7). Section 7 has now only that the ending writes above the hand.
- **An ending holds back the hand** only while its own block runs, and in flight at most 10 s after it has set a control (9.7). In section 7 it does so until its end, and the runs that it starts do too.
- **What the running text last wanted** for a control with a state must be readable for the Copilot's texts, such as `guidance.pitch.wanted` (9.6). An abort forgets it. So a control that is given back after an abort stays where it is until the text orders something.
- **A new kind of control,** `command.stick`: from −1 to 1, and back to 0 when it is let go.
- **Two more things that the core works out:** the ways out with their times (8.8), and who has each axis.

**The Record**

- **Two Calls,** agreed: `highest-point`, a height, and `comes-down-at`, a place on the ground.
- **The result of a flight** made of several runs, agreed (8.11).

**The simulation**

- **The main parachute opens at 3.0 kPa,** which a reefed ringsail stands, as its team has found. It has to stay reefed for at least 4 s after its lines are taut, and the figure in AER-M12 is being corrected.
- **What the tower does to a capsule on the pad,** with the wind and the direction it pushes. The script here goes straight up.

**The interface and audio direction**

- **Five new faces** (9.4), the table "Who flies", and the paper of the strips that jumps and never glides (9.8).
- **Six voices on the ground and one aboard** (10.1), and the phrases of 10.2.

**The teaching document.** What the Help sets in "Who flies" for a first flight. Here every axis starts with the Procedure.

## 10.6 Decided here, and easy to change

- One flight is four texts, and the entry is the same after a good ascent and after an abort (8.1).
- Until the go every way out drains the tanks, and from the go on the abort handle fires the tower, on the pad too (8.8).
- An abort gives everything back to the text (9.7).
- A no go for the tower ends the flight and saves the capsule. It doesn't mean "keep the tower for now" (8.8).
- The cockpit doesn't have the pad's controls, and those of the booster only where they are guarded, always there, or part of an axis (9.2).
- The player can't move the instruments of a cockpit (9.5).
- The panel is 68 × 35 cells of 16 mm (9.1).
- "Who flies" has six axes. Everything that is none of the first five is `systems` (9.6).
- The Copilot follows the text's wishes and has no plan of its own (9.6).
- The strips start at 2 min and jump by a tenth (9.8).
- Cautions and warnings are spoken in flight, and not at the Stand (10.2).
- The call signs (10.1), and every number marked as a first figure.

## 10.7 Open points

- **Where the zone of the splashdown is** and how large. The campaign has the ground track, and this document only its distance.
- **Sounds and words of the person aboard** when they are hurt or unconscious. The rule is that they say nothing then. How the loop deals with the silence is for the document about the Crew.
- **Two people in one cabin,** with two seats and one panel, comes with the next vehicle.
- **What the rest of this folder still owes:** certification, waivers and firsts as a player meets them, Watch Bills and alerts from afar, the Consoles of a Site and of a vehicle without a crew, the planner's frames and solutions, the reference Procedures of release 1, and what the test of the sentences with people shows (X-12).
