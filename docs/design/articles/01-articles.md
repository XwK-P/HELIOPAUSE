# 01 Articles

Rules that hold for every family, from an engine to a crew cabin. The engine and the tank ([03](03-liquid-engine.md), [04](04-tank.md)) are the first to follow them.

## 1.1 Words

| Word | Meaning | Where it is defined |
|---|---|---|
| **Article** | Anything engineered | GDD 2.3 |
| **Family** | A set of design rules with a list of values to choose | GDD 2.3 |
| **Value** | One number or one choice of a design. In files a *parameter* | here |
| **Figure** | A number the calculation works out from the values | [Technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation) |
| **Draft** | A design that can still change | Technical design 06, 7.2 |
| **Block** | A design that can't change any more. Its number counts up in its family | GDD 2.3 |
| **Unit** | One built Article with a serial number, a hidden truth of its own, wear and a biography | GDD 2.3 |
| **Subsystem** | A part of a family that keeps or loses Heritage as a whole | 1.5 |
| **Assembly** | An Article made of Articles, such as an engine with its tanks | GDD 2.3. In files a *vehicle* |
| **Plan** | The values a firing or flight is given | Procedures. For the stand, 5.4 |
| **Line** | On the Margin Sheet, one figure with its band and its limit. The Line on an instrument (GDD 5.3) is always written with a capital | 1.6 |

The words on screen are Article, block, unit, serial number and Margin Sheet, and the names in the "Shown as" columns. "Parameter", "schema" and "vehicle draft" stay in files.

## 1.2 What may be a value

A family offers a value only if all five hold. They keep a family short, and keep out wishes that nothing in the simulation answers.

1. **The simulation uses it.** Something the player can see or lose is computed from it, by a named model.
2. **It has a price both ways.** From a sound design, turning it up costs something and turning it down costs something. A value that is best at one end is a rule, and the family fixes it.
3. **It is a thing.** One sentence says what it is in the metal: a diameter, a thickness, a speed. A "quality" or "technology level" isn't one. How carefully a unit is built belongs to the order to build it (1.7).
4. **It isn't said already.** No two values set the same thing. Whatever follows from others is a figure.
5. **Its range is the model's.** The range ends where a table or a formula ends, not where a design stops being wise. Whether a design is wise is what the Margin Sheet is for.

A price may lie elsewhere than on the stand. The Bench then says where: "costs mass, which only a rocket feels".

A choice with a single name today is still a value of the block, so a later name changes no old block. The Bench shows it as text, not as a menu, and says nothing about names to come.

## 1.3 Setting values

How values, steps, `auto` and held results are stored is in [technical design 06, 7.1 to 7.3](../../tech/06-content-and-assets.md#71-family-files). For the player it comes to this:

- **Drag it or type it** (interface direction 4.2). A drag moves by whole steps. A typed number is rounded to the nearest step, and the rounded one is shown.
- **A number typed outside the range** isn't taken. The Bench says where the range ends and why it ends there.
- **`auto`** stands where the calculation can size a part, such as the skin of a tank. It shows the number it gives and the rule behind it. Typing a number replaces it, and one action brings it back.
- **A result can be typed too,** where the family lists it (3.6, 4.6, 5.2), and can be held while other values change.
- **Changing a choice** may move a number to a new default, because its range depends on the choice. The Bench names every number that moved, and one undo brings all of them back.
- **Undo** goes back through every edit of the draft in this sitting, without limit.

## 1.4 From a draft to a unit

| Step | What starts it | What it costs | What can be undone |
|---|---|---|---|
| A new draft | Changing any value of a block on the Bench, or copying a block, or opening a design shared as text | Nothing | Everything |
| Editing | Any edit | Nothing. An edit is not a Command | Everything |
| Rehearsing | Taking the draft to the Simulator (GDD 5.8) | Nothing. It doesn't make a block | Everything |
| **A new block** | The Commit to build a unit, or a certification or published Commitment that names the draft | Workforce time for the unit | Only by a rewind to before the Commit |
| A new unit | The same Commit, or a later one for the same block | Workforce time | The same |

**When does a change start a new block?** Always, if any value or the number of any sensor differs from the block it came from. There is no change too small to count. Two drafts with the same values and sensors are the same block, whoever drew them and in whatever order. The name, notes, held results and the plan of a firing don't count.

**What a block is called.** The player may name a draft, and the block keeps the name: "Kestrel, block 3". Without a name it is called by its family: "Liquid engine, block 3". The number counts up in the family over the whole campaign and is never used again. So the oxygen tank is block 1 and the alcohol tank block 2 of the same family. A unit adds its serial number, which counts up within the block: "Kestrel, block 3, number 2".

**An assembly** has a block of its own that names the blocks of its parts. Its unit is put together from units, and its serial number is a list of theirs until a later document gives vehicles names. On the stand no work belongs to it but mounting.

## 1.5 Which subsystems keep their Heritage

Each family lists its subsystems, and for each value the subsystems it touches. The lists for engine and tank are in 3.1 to 3.3 and 4.1 to 4.3.

- **A subsystem keeps its Heritage** if no value that touches it has changed. A value that `auto` has changed counts like one that the player changed.
- **A subsystem that was touched** starts from what the nearest tested design gives it. How far a change moves it is computed from the values (PRE-M1), and the word for the player is "near", "some way" or "far", with the figures' bands showing the rest.
- **Sensors touch nothing.** A block that differs only in sensors is a new block and keeps all its Heritage.
- **A value that no model of PRE-M1 describes,** such as another kind of damping, counts as one whole step away: 0.61 of what was known stays.
- **Hidden flaws of a design** sit in one subsystem each. An untouched subsystem keeps its flaws with its Heritage, found or not. That is a reason to leave a proven part alone, and a reason to test it again when it fails.

What Heritage holds, how it is shown and how an Envelope carries over is for the Record document. The Bench needs two things from it: for each subsystem, whether it is kept, and for each figure the band.

**While the player edits,** the drawing marks each touched subsystem with a small triangle, the revision mark of engineering drawings, and the word "changed". The sheet's head counts them: "Chamber and cooling changed, 3 of 5 kept from block 1".

## 1.6 The Margin Sheet

Every Article has one, from the first draft on. It is always in view beside the drawing (interface direction 4.2).

**Seven groups,** always in the order of GDD 2.3: mass, propellant, power, heat, consumables, dose, wear. The last is headed "Loads and wear" and holds every load that can break a part as well as the life it has used. A group without lines stays in place and says "none on this stand", so the sheet looks the same for a tank and for a starship.

**A line has seven parts:**

| Part | Rule |
|---|---|
| Id | One short word that never changes, such as `throat-wall`. Traces, waivers and certifications refer to it |
| Name | From the text pack, in three wordings (interface direction 3.1) |
| Value | The center of the prediction for the worst moment of the plan |
| Band | The 99% band, the hatched part of the bar (interface direction 2.1), written as ± |
| Limit | One number and where it comes from, or the word "none" and why |
| Bar | How much of the limit is used, full scale 125%. The limit is the bar with short strokes of the interface direction, at the same place on every line |
| Answer | Asked what it is, a line says one sentence and names the values that move it, the strongest first |

**Three states of a line,** told apart by the stroke and by a word, never by color alone:

| State | When | Word |
|---|---|---|
| Within | The whole band is on the good side of the limit | none |
| Close | The center is within, the band reaches past the limit | "may pass its limit" |
| Past | The center is past the limit | "past its limit" |

- **A margin is the distance left to the limit,** in the unit of the line (GDD 2.3). The share of the limit that is used serves only to compare lines of different kinds.
- **The head of the sheet names one line,** the closest limit, in one sentence with a number. Each schema says which lines may be named (5.5).
- **The status of the family,** such as "flown", stands at the head of the sheet and wherever the family is named (GDD 6.7).
- **Beside each value stands the change** from the block the draft came from: "835 K, +148". No change, no figure.
- **No line is a chance.** No percentage of success, reliability figure, grade or score may appear on the sheet (GDD 5.6). A hidden flaw or a unit's own strength is never on it either, because the agency doesn't know them. The sheet says "times the strength of this unit" where that decides.
- **An assembly has one sheet.** It holds the lines of the parts under the name of the part, and the lines that need more than one part. A line about the whole takes the place of the same line of a part.
- **A family's schema fixes its lines** and their limits. A mod can add a family but not a line, because every line is computed.

Limits on the sheet also decide what can be certified, delegated and waived (GDD 7.3, items 4, 7 and 8). So a limit is where trouble begins, not where the part breaks: 1.2 times rated pressure for a chamber that bursts at 1.8.

## 1.7 Building with care

How carefully a unit is built is the quality level of its order, A to D of FLR-M6, and not a value of its block. A costs 1.6 times the hours, B 1.2, C 1.0 and D 0.8, and each leaves its own share of defects. The Bench asks for it at the Commit to build, with C as the default, and shows hours and days for all four. It says in words what a level does, never as a chance: "Every weld is X-rayed and every part is tested alone."

Two units of one block may have different levels. Their Heritage is the same block's, because the design is.

## 1.8 Controls, readings and power

A family lists its channels, and the Console is generated from them ([technical design 06](../../tech/06-content-and-assets.md)). Three rules belong here.

**A sensor is something the player buys.**

| It costs | How much |
|---|---|
| Mass | 0.2 kg with its wire, on the line `instruments` |
| Power | 5 W, on the line `electric-power` |
| Work | 8 hours when built, 4 before each firing, 2 after it |
| Trouble | A sensor can fail and mislead. One of ten on an engine does in 0.1% of firings of 30 s (FLR-M12) |

First figures, except the last. In return it narrows bands and buys links of the Why trace (GDD 5.10). A second sensor of the same kind settles which of two readings is wrong only together with other channels, a third by itself.

**Kinds of channel.** `command.guarded`, `command.switch`, `command.setting`, `measure.pressure`, `measure.temperature`, `measure.flow`, `measure.speed`, `measure.vibration`, `measure.level`, `measure.position`, `measure.force`, `measure.strain`. Later families add kinds.

**Instruments without power.** An instrument works without power only if the quantity itself moves the needle, with no wire between. At the Stand there are three:

| Instrument | Moved by | Where |
|---|---|---|
| Tube gauge for pressure | The gas straightens a bent tube | Each tank (`gas_gauge`), the stand's nitrogen bottles |
| Dial thermometer | A strip of two metals bends | The stand, for outside air |
| Clock | A spring | The blockhouse |

- **It is read where it hangs.** A camera, a crew member beside it, or the player walking the camera there can read it. No wire leads away. So it isn't on a Console, a Procedure can't read it, and it draws no strip of time.
- **It is coarse:** 1.5% of full scale, one standard deviation (first figure).
- **It costs nothing** on the sheet and in work, and a tank has one unless the player takes it off.
- **Everything else is dead without power,** a level by float with a remote dial included. It shows nothing and says "no power" (interface direction 4.3). Its last reading is not left on the dial.
- **A cockpit** will add an altimeter, a gauge for cabin pressure, a hand compass and a wrist watch. That is for the document's second half.

## 1.9 Work

All work is paid in hours of labor (GDD 7.4), and the Bench shows it before the Commit. The hours of a design stand in its family file, in four tables:

| Table | Charged | Engine | Tank |
|---|---|---|---|
| `[work.build]` | For each unit, when it is built | 3.10 | 4.9 |
| `[work.mount]` | When the part goes onto the stand | 3.10 | 4.9 |
| `[work.firing]` | Before every firing | 3.10 | 4.9 |
| `[work.turnaround]` | After every firing | 3.10 | 4.9 |

**From hours to days.** An entry adds its hours to the job of the same name, together with the hours of the other parts and of the Site (5.7). A job then takes its hours divided by what its crew works in a day, and not less than the shortest time the Site gives for it. Jobs on the stand follow one another. A build is one job in the assembly building.

**The first unit of a block costs more.** It pays for new drawings and tools: 0.8 times the build hours of every subsystem that its block changed, compared with the nearest block that has been built. "Nearest" is the block that leaves the fewest hours to pay. So a change of the injector's holes adds 699 hours to an engine of 4,893, or two days, and a new chamber pressure adds 3,460, or eleven.

**Hours are few on purpose.** An early engine of this size took some 50,000 hours to build, by [a cost relation for engines](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L07.costing/483F24L07.costing.pdf) and [200,000 dollars for a year of one person's work](https://core.ac.uk/download/357604024.pdf). We count a tenth: the hours that hold up the calendar. The rest is done by an agency that the game never shows.

**What is not here:** how many people a Site has, how the workforce grows, how a queue is ordered, and whether the tenth unit is cheaper than the first. The Sites document decides these (GDD 14.4). It may change the first figures of 5.3 and must keep the names of the jobs.

A price may depend on values, on calculated figures and on the plan. It may never depend on what the agency believes or on the hidden truth, because a price would then give away a flaw.
