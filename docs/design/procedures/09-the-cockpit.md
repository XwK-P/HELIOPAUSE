# 9. The cockpit and the ground's Console

One vehicle, two places to fly it from (GDD 5.2). The cockpit is a panel of real switches in front of a person. The ground's Console is the screen of [document 5](05-the-console.md), at the desk. Both show the same channels with the same faces, and both give the same commands. This document says what each of them carries, where it stands, and who flies. Documents 3 to 5 hold for both, except where it says otherwise.

## 9.1 One panel, in two materials

- **The cockpit's panel is laid out in cells** like the Console, and one cell is 16 mm. It has 68 × 35 cells, which is 1.09 × 0.56 m. The eye of the person in the seat is 0.7 m in front of it. At 1080 lines and a field of view of 60° from top to bottom a capital is then 9.2 pixels high, over the least that the interface direction allows (9).
- **It is a full window of the Console** at 1920 × 1080 with text 1, without the frame's three rows (5.2). The frame isn't hardware: the clock, the alerts and the captions belong to the player and lie over every view.
- **Its switches, guards and needles are things** that move, have a shadow and catch the light. What is printed or drawn on them is what the face of 5.5 has. A cell of the hand is a small lamp.
- **Two controls stand off the panel.** The stick is at the right hand and serves pitch, yaw and roll. The abort handle is at the left hand (9.7).
- **Held up,** the panel or one instrument of it comes close and lies flat on the glass (interface direction, IFC-05). A window with 68 × 38 cells or more shows it as it hangs. In a smaller window, or with larger text, it is laid out for that window by the ten steps of 5.6. So whoever needs large letters flies from the seat with the same instruments, and one action puts them back on the wall.
- **Without power the panel is dead:** needles at rest, lamps dark, tapes blank. Held up, it says "no power". The switches still move, and what they are set to counts once there is power. A control of another state than the text's plan has the thin mark of 4.3 then.
- **Four things work without power** and belong to the cabin and not to the panel: an altimeter, a gauge for the cabin's pressure, a compass and a watch (BEN 1.8). No Procedure can read them.

## 9.2 What the cockpit carries, and what the ground shows

| Part | In the cockpit | On the ground's Console |
|---|---|---|
| That stays with the seat: `guidance` with `nav`, `jets`, `capsule`, `chutes` | Every channel. Nothing is put away, because nobody rearranges a cockpit | Everything that step 1 of 5.6 shows |
| That leaves on the way: `engine`, the tanks, `tower` | A folded bank (step 8 of 5.6), and in it only what is always on the Console, guarded, or part of an axis other than `systems` | Everything that step 1 shows |
| That stands on the ground: `pad` | Nothing | Everything that step 1 shows |

- **Whether a part stays** is read off the assembly: what is on the same side of every separation as the seat. Nobody lists it by hand.
- **The rule works for any vehicle.** The seat knows what can kill the person in it and what they can act on. The rest is for the ground, which has the room and the people.
- **What isn't there can still be asked.** One step closer (5.6) works in the cockpit too, and shows one bank whole on the glass.
- **The readings are the same,** sensor by sensor, but the ground has them later and only while a radio link is open. Each reading on the ground is the last one received. When it is older than 2 s, its age stands in place of the plan's figure, and the needle stays where it was, in dim ink. A ship that hears the capsule hands on what it hears. The caution for a lost link is in 9.9.
- **The ground commands too.** An order given there travels by radio and acts when it arrives. If no link is open, the control says so and does nothing. In this flight the way takes a few thousandths of a second. Where it takes longer, the control shows the order on its way (technical design 05, section 8).
- **An order from the seat and one from the ground weigh the same.** Both are the player's hand, and the later one counts.
- **When the pad's wire falls off** at liftoff, its readings end as "no reading", without a caution. They were the pad's, and the flight has left it.

In the cockpit of the first flight that makes 39 controls that all work: 32 of the vehicle, the stick, the abort handle, go, no go, acknowledge, the table of who flies, and the length of the strips. GDD 12.3 asks for "a few dozen working controls and no decorative ones".

## 9.3 The banks

The rows follow 5.4. The controls of the pad stand beside their answers as they did at the stand. An answer that 5.3 doesn't have:

| Control | Its answers |
|---|---|
| `guidance.pitch`, `guidance.yaw`, `guidance.roll`, and the stick | The Attitude (9.4) |
| `guidance.gyros` | `guidance.level` |
| `jets.supply` | `jets.gas_pressure` |
| `capsule.power` | `capsule.bus_voltage` |
| `capsule.radio` | `capsule.link` |
| `capsule.oxygen` | `capsule.oxygen_pressure` |
| `capsule.fan` | `capsule.co2_pressure` |
| `capsule.vent` | `capsule.outside_pressure`, `capsule.cabin_pressure` |
| `chutes.drogue`, `chutes.main` | `chutes.drogue_open`, `chutes.main_open` |

| Bank | Row | Channels, in order |
|---|---|---|
| guidance | 1 flying | `attitude`, `guidance.pitch`, `guidance.yaw`, `guidance.roll`, `nav.turn_rate`, `nav.altitude_msl`, `nav.inertial_speed`, `nav.q`, `nav.load`, `nav.climb_rate`, `nav.ground_speed`, `nav.angle_of_attack`, `nav.off_the_zone` |
| guidance | 2 gyros | `guidance.gyros`, `guidance.level`, `guidance.zero`, `guidance.stick_law`, `guidance.ram_pressure` |
| capsule | 1 power | `capsule.power`, `capsule.bus_voltage`, `capsule.radio`, `capsule.link`, `capsule.battery_level`, `capsule.cabin_pressure` |
| capsule | 2 air | `capsule.oxygen`, `capsule.oxygen_pressure`, `capsule.fan`, `capsule.co2_pressure` |
| capsule | 3 cabin | `capsule.oxygen_level`, `capsule.cabin_temp`, `capsule.lights` |
| capsule | 4 outside | `capsule.vent`, `capsule.outside_pressure`, `capsule.shield_temp`, `capsule.down` |
| capsule | 5 leaving | `capsule.separate`, `capsule.tower_on`, `capsule.bag` |
| jets | 1 | `jets.supply`, `jets.gas_pressure`, `jets.level` |
| chutes | 1 | `chutes.drogue`, `chutes.drogue_open` |
| chutes | 2 | `chutes.main`, `chutes.main_open`, `chutes.release` |
| tower | 1 | `tower.arming`, `tower.fire`, `tower.jettison` |

**A row higher than 4 cells** is filled like one of 4 (step 3 of 5.6): faces that are lower than the row stand one under the other, from the left, until the column is full.

**The ground's Console** has these banks and those of 5.4, by the ten steps. The order of the groups is that of the first control that any of the flight's texts moves. The stick stands there in a row of its own under the gyros, with three faces. The window is the player's, so the result differs:

| Window, text | Cells | Lines of the folded list | The list fits |
|---|---|---|---|
| 1920 × 1080, 0.75 | 91 × 51 | 43 | yes |
| 1920 × 1080, 1 | 68 × 38 | 43 | yes |
| 1920 × 1080, 1.5 | 45 × 25 | 43 | yes |
| 1920 × 1080, 2 | 34 × 19 | 43 | no, it scrolls |
| 1280 × 720, 1 | 60 × 34 | 43 | yes |
| 1280 × 720, 2 | 34 × 19 | 43 | no, it scrolls |
| 1280 × 800, 2 | 30 × 19 | 43 | no, it scrolls |
| 1280 × 1080, 2 | 30 × 25 | 43 | no, it scrolls |

Where it doesn't fit, step 10 holds: the guarded controls stay in view at the head and the rest scrolls. A flight has more to show than a stand, and a small window with large letters can't hold it all. The cockpit's rule helps there too: the player may fold the banks of the pad and the booster to their titles once they have left (5.8).

## 9.4 Faces that a flight adds

| Face | For | Cells | What stands where |
|---|---|---|---|
| Attitude | `nav.pitch`, `nav.yaw`, `nav.roll` with their rates | 8 × 8 | Row 1: its name, and from where the angles count: "from the horizon", "from the path". Below, a square of 7 × 7: a solid mark for where the nose points, a hollow one for where the run wants it, the band around that. The horizon is a line across it, with the ground hatched. Roll is a pointer on the square's upper edge. The rate of pitch is a needle at the right edge, that of yaw at the lower edge, that of roll on the upper one. The three figures stand in the corners |
| Setting of an axis | `guidance.pitch`, `guidance.yaw`, `guidance.roll` | 6 × 2 | As a Setting (5.5). Its hand is that of the axis |
| Stick | `command.stick` | 6 × 2 | Only on a Console. Row 1: its name and its figure. Row 2: a tape with zero in the middle, which springs back, one step at each end, and the cell of the hand. In the cockpit it is the real stick |
| Switch with three states | `guidance.stick_law` | 7 × 2 | As a Switch, with a third target |
| Verb with a hand | A guarded control in a flight | 5 × 2 | As a Guarded switch, and at its end the cell of the hand (9.6) |

- **Dynamic pressure** has a scale by powers of ten, from 10 Pa to 100 kPa, on its gauge and on its strip. When the value is less than twice its uncertainty, the gauge says "no air", and its needle rests on the lower stop. In this flight that is at about 79 km, 2:29 on the way up. That is no fault, and it lights nothing.
- **Height** has the Kármán line as a thin stroke with its name on the strip: "Kármán line, 100 km (a convention)". Nothing happens at it, and no voice says it.
- **So the first boundary is a reading** (GDD 6.1, 12.3): dynamic pressure falls along its Line until there is none. The rudders on the fins lose their grip with it, and after the cutoff only the jets turn the vehicle. The player sees that before the height passes 100 km, and sees that the two are not the same thing.
- **The planned mark** of a reading in flight is the predicted trace at this moment, with its band, as in 5.5.

## 9.5 Where it all hangs

The panel has the regions of 5.2, without the frame: annunciators over the whole width, the right column with a quarter of it, and the space for banks and strips. Three things differ from the ten steps:

1. **The right column** has "Who flies" (9.6) at its top, then the steps panel, then the gate panel. The steps panel ends with "Abort the flight" in two rows. Over it stands the row of the way out, and over that the row "By hand".
2. **No bank is folded but those of 9.2,** and the player can't fold any. The banks are placed one by one, the widest first, and equally wide ones in the order of the first control that the texts move. Each goes to the highest place where it fits, and of equally high ones to the leftmost.
3. **The strips** take the rows under the lowest bank.

For the first flight, by the script:

```text
annunciators     at  0, 0   68 × 2    25 of them
guidance         at  0, 2   31 × 11
capsule          at 31, 2   20 × 13
chutes           at  0,13   15 × 5
oxygen           at 15,13   11 × 6    folded
alcohol          at 26,15   11 × 6    folded
tower            at 37,15   11 × 4    folded
engine           at  0,18   11 × 5    folded
jets             at 11,19    9 × 5
strips           at  0,24   51 × 9    3 of 3 rows
who flies        at 51, 2   17 × 8
steps            at 51,10   17 × 7
gate             at 51,17   17 × 18    9 limits at most
```

- **It never changes in a flight,** and it is the same in every flight of the vehicle. A cockpit is learned by hand. So the player can't move its instruments either. The strips can be chosen (5.8).
- **A vehicle whose banks don't fit** gets a larger panel: 6 cells more in width and 3 in height, until they do. The content check says how large it is, and the cabin has to have the wall for it.
- **Everything is within reach.** The shoulders are 0.75 m from the panel, and its far corner is 0.9 m from the nearer one. Under high load an arm can't be lifted. So whatever may be needed above 3 g is at the hands too: the abort handle at the left, and on the head of the stick go under its guard, no go, and the button that acknowledges. The gate of the tower opens at 4.4 g. The parachutes open by the text.

## 9.6 Who flies

"Who flies" is a table of at least 12 × 8 cells: a title, and one row each for "All" and the six axes. Its columns are the name, 3 cells wide, "Procedure" with 4, "Copilot" with 3 and "You" with 2. A wider column gives the rest to the name. It stands at the top of the right column, in the cockpit and on the ground's Console. Where that would leave the steps panel less than 3 rows, it is one row, "Who flies: Procedure" or "Who flies: mixed", and one action opens it over the space for banks and strips.

| Axis | Its controls |
|---|---|
| Pitch, Yaw, Roll | The setting and the stick of that angle |
| Engine | Start, stop, throttle |
| Sequence | The tower, the separation, the bag, the parachutes |
| Systems | Every other control on board |

- **Each axis has exactly one flying it,** and that cell is filled. Touching another cell of the row hands the axis over. The row "All" does it for all six.
- **Every control on board belongs to exactly one axis,** by the field `axis` in its family's file. A control without the field belongs to `systems`.
- **"You" is `TakeChannel`** for every control of the axis, and "Procedure" gives them back (4.3). Touching a single control takes that one alone, as at the Stand. Then the cell "You" of its axis is half filled.
- **Moving the stick takes its axis** when it comes out of the middle by more than a tenth. A push in pitch takes pitch and leaves yaw and roll with whoever had them. A stick that is out already takes nothing: after an abort, or after its axis went to somebody else, it has to have been back in the middle once. When the radio link closes, the stick on the ground counts as let go. A Copilot on the ground leaves its angles to the text until the link is open again, and then goes on.

**The Copilot** flies as a person would, with the same controls and in plain sight:

- **What it aims at** is what the running text last wanted for the controls of the axis: the hollow marks. For an angle it moves the stick until the solid mark lies in the hollow one. For a switch or a verb it moves the switch, and it opens the guard first.
- **When it does so:** a verb or a switch at the grid time of the text's order. It knows the text, so its hand is on the guard before. Only the stick has the delay and the uncertainty of a trained person. So a flight with the Copilot on every axis meets the same gates and ends within the band of one by the Procedure, and the Help changes no outcome (GDD 8.3).
- **Every control it holds is marked "Copilot"** (interface direction). The mark takes the place of the hand's.
- **It says what each input is for** with the sentence of the statement that wanted it, in the caption row: "Copilot: Let the tower go." It isn't said on the loop, because it is no call.
- **Where no text runs,** or the running one wants nothing for the axis, it holds the three angles as they were, and moves nothing else.
- **It never answers a gate, never aborts and never acknowledges.** These are the player's.
- **For pitch, yaw and roll it is a Procedure itself,** shipped with the game, one for each, which flies the stick (technical design 05). It has no secret knowledge: it reads what the panel shows. In the other three axes it is no text of its own. There it moves the control when the text orders it, at that grid time and in that place among the orders.

**Until when:** the title row of the table has a switch, "until I change it" or "until the next gate". With the second, every axis goes back at the next gate to the one who had it before. So one phase can be handed over and no more.

**A verb is taken with the cell of the hand** at its end, without doing it. From then on it is the player's: an order of the text for it is dropped, logged, and named in the steps panel ("Dropped: Let the tower go. It is yours"). A rule or an ending stands above that and does it all the same. Doing the verb by its guard and switch needs no taking. Afterward the text's own order for it finds it done, and does nothing.

**Leaving** the seat, or the desk, for another place is the command `Leave`. It ends every Copilot, and gives every axis and every control in the hand back to the vehicle's own Procedure (technical design 05, section 7). It is one action in the frame. It says first what comes of it, and asks only when nothing would fly the vehicle: "Suborbital ascent flies all six axes from here." Or: "Nothing runs on this vehicle. Everything stays as it is. Leave?" From the seat to the desk is leaving too, so the same words come up there.

**The Procedure can be sent away from all six axes** and still counts, waits, watches its rules and asks at its gates. So flying by hand means "You" in the row "All", with the text running along: its hollow marks show what it would do, and its ending is there when it is needed. A flight without any text has no ending and no way out, and the panel says so in their place.

**Every phase can be flown with one hand:** whoever flies one axis can leave the other five to the Copilot. No guard has a time limit between its two acts, and nothing has to be held down but the stick.

## 9.7 Getting out

- **"Abort the flight"** is the last thing in the steps panel, where "Stop the test" stands at the Stand, and in the cockpit it is also the handle at the left hand. Both have a guard and are the command `AbortRun`. On the desk and in the seat its place never changes.
- **Over it stands the way out,** always, with and without an open gate: what the abort would do now, and until when. What that is and where it comes from is in [8.8](08-the-first-flight.md#88-the-gates-and-the-ways-out).
- **With nothing running** the control does nothing, and says so: "Nothing runs. Each control is yours."
- **An abort takes everything out of the hand.** By the handle, by a rule, by an `abort` in the text such as the no go for the tower, or by a fault: every axis and every verb goes back to the text, and every Copilot ends. A player who flew all six axes themselves would otherwise have to open the parachutes too, in the worst minute of the flight. Who holds the stick out at that moment feels it go stiff, and it moves nothing until it has been let go once (9.6). "Who flies" shows "Procedure" in every row.
- **After it the hand can take again.** In flight a control that the ending has set can't be taken until the ending's own block is over, or for 10 s after it was set if that comes first (first figure). At the Stand it is always the whole ending (4.3). The ending of the entry waits for minutes, so whoever falls back to earth with dead gyros and the parachutes on air pressure can steer by hand. What an ending starts, such as the entry, is a run like any other, and every axis and verb can be taken from it.
- **A text without `on abort`** takes nothing out of the hand when it ends early, because nobody else would fly then.
- **The clock** goes to 1x at an abort and stays until the player changes it.

## 9.8 The strips in flight

- **The list,** in this order: height, dynamic pressure, inertial speed, load, chamber pressure, the level of each tank. The cockpit has the first three of it. The Call of the go gate is on the strip of its reading: `highest-point` on that of the height.
- **The player chooses how much time a strip shows:** 30 s, 2 min, 10 min, or the whole flight. It is one switch for all strips at the left end of the lowest one. It starts at 2 min.
- **The paper stands still.** The live mark walks along it. When it has passed four tenths of the width, the paper moves by a tenth of the width at once. So the way ahead is always longer than the way behind, and nothing ever glides.
- **The figures count from the liftoff,** first the planned one and then the real one. Before it they count down. In the entry they go on counting.
- **Ahead of the live mark** stands the Line with its band, as the trace has it now. When a wait ends at another time than planned, the Line ahead moves along (4.5). After an abort the Line is that of the ending and of what it starts.
- **A gate** is a thin stroke across all strips, with its name on the lowest, from where it is expected to open. A way out that ends is one too, with an open end at its lower edge: "tower".

## 9.9 Cautions and warnings in flight

They add to [4.6](04-running-a-test.md#46-the-limits-at-the-stand), and the rules of 4.5 hold. The cockpit has an annunciator for each reading of 4.6 or of this table that it carries, the ground for every one. All are first figures.

| Reading | On its annunciator | Caution | Warning | When |
|---|---|---|---|---|
| `nav.q` | Dyn. pressure | Over the rated one of the hull, 36 kPa | Over 1.25 times that | until the separation |
| `nav.load` | Load | Over 0.8 of what a person stands (CRW-M12) | Over it | – |
| `nav.altitude_msl`, `nav.inertial_speed` | Height, Speed | No valid value for 1 s, as for every reading that is always on the Console (4.6) | – | as below |
| `nav.angle_of_attack` | Airflow angle | Over 5° for 1 s | Over 10° | until the separation, while the dynamic pressure is over 5 kPa |
| Attitude | Attitude | More than 5° off where the turn that `guidance` has under way should be by now, for 3 s | – | while the Procedure or the Copilot has the axis |
| `nav.turn_rate` | Turn rate | More than 5° per second over what is asked for, for 1 s | More than 20° per second over it | – |
| `guidance.level` | Gyros | Not level any more | An angle has no valid value | from the first time they were level after switching on |
| `jets.gas_pressure` | Jets gas | Under 0.8 of rated | – | from 1 min after the supply was opened until it is shut |
| `jets.level` | Jets level | 0.3 or less | 0.1 or less | until the capsule is down |
| `capsule.cabin_pressure` | Cabin | Under 34.5 kPa | Under 25 kPa | while a person is aboard |
| `capsule.oxygen_pressure` | Oxygen part | Under 17 kPa | Under 12 kPa | the same |
| `capsule.oxygen_level` | Oxygen left | 0.3 or less | 0.1 or less | the same, until the capsule is down |
| `capsule.co2_pressure` | CO₂ part | Over 1 kPa | Over 2 kPa | the same |
| `capsule.cabin_temp` | Cabin temp. | Over 45 °C | – | the same |
| `capsule.battery_level` | Charge | 0.3 or less | 0.1 or less | – |
| `capsule.bus_voltage` | Voltage | Under 0.9 of nominal for 1 s | Under 0.8 of it, where parts begin to drop out (THP-M11) | while the battery is on |
| `capsule.shield_temp` | Heat shield | – | Over what its material stands (THP) | – |
| `capsule.link` | Radio | No link for 5 s | – | while the radio is on, where the predicted trace has a link |
| `chutes.drogue_open` | Drogue | Not open 3 s after the order | – | – |
| `chutes.main_open` | Main | Under 0.9 open 8 s after the order | Not open 4 s after the order | – |

- **For a flight that goes as planned none of these lights,** as at the Stand. At its highest, 11.1 g, the load reaches 65% of what a person stands.
- **A reading of `nav` or `guidance` can only be missed once it was there.** Until the gyros are level for the first time it has no valid value, and that lights nothing.
- **In flight a warning is also spoken** ([10.2](10-the-loop-and-the-checks.md#102-what-is-said-in-a-flight)).
- **When the booster has left,** its annunciators go dark and stay dark. A part that went by an order isn't lost.

## 9.10 With less motion, and in the dark

- **Reduced motion** (interface direction): the paper of the strips moves by whole screens in place of tenths, the panel comes up without a flight of the camera, and the shaking of the cabin moves no instrument. The numbers are the same.
- **The shaking never moves the glass.** An instrument that is held up stands still. The panel on the wall shakes with the cabin by at most a tenth of a cell.
- **The cabin lights** light the panel. Without them the lamps and tapes glow by themselves as long as there is power, and the hatching of the switches is still 9 pixels at full contrast when it is held up.
- **Nothing is told by color or by sound alone** (interface direction): every state here is a shape, a place or a word too.
