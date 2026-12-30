# Interface direction

This document sets how the player reads HELIOPAUSE and controls it: the marks every instrument is drawn with, the type, the color, the four places and the move that joins them, the clock, alerts, and input. It covers the second of the two registers in [the principles](00-principles.md), the instruments. How the world looks is in the art direction, and how the loop and the alerts sound is in the audio direction.

Status: first issue, 2026-12-26. The game design document assigns the interface "the four places, the Pull-Back and its trajectory planner, the Line, alerts by exception, Console layout, Run Ahead and the clock, the accessibility floor and input" (GDD 7.12). This document gives the direction for each. What each Article's Console contains, the grammar of Procedures and the content of the Record belong to their own documents, and this one says how they are drawn and handled.

How to read the labels: **must** is what work is judged on. **Should** makes it better and may slip. **Must not** is a known way to make the interface dishonest or hard to read.

## 1. The interface as a whole

### 1.1 What kind of interface it is

The instruments show what the agency knows (principles, section 2). They are drawn, flat and typographic. They resemble an engineering drawing, a gauge, a schedule and a printed page, because those are the forms in which people who do this work have always written down what they know.

- **Must.** Everything in the instrument register is made of lines, simple filled shapes and lettering, drawn by the one vector renderer the technical design provides (technical design 03, section 10).
- **Must not** imitate materials. A flat instrument has no bezel, screw, glass reflection, shadow, glow or gradient. Hardware belongs to the world, where a cockpit panel is really lit and really ages (art direction, section 6.4).
- **Must not** decorate. Nothing moves unless a value changed or the player moved it. There is no idle animation, no transition for its own sake, and no element whose only purpose is to fill space. This is also what the frame budget needs: an instrument is redrawn only when it visibly changes.
- **Must.** The same thing looks the same in every place. A band is drawn the same way on a gauge, on a trajectory, on a date and on a plot in the Record (principles, section 7).

### 1.2 Six rules for everything shown

1. **Every figure says what it is.** A shown quantity carries its value, its unit, whether it is measured, estimated or planned, how old it is, and its band (section 2.3).
2. **Nothing is said one way only.** No meaning is carried by color alone, sound alone or motion alone (GDD 8.7).
3. **Going ahead is always possible.** No routine action needs a form or a prompt. Every input has a default that is accepted by going ahead (GDD 5.3).
4. **The interface never takes the controls away.** Nothing opens by itself over an instrument, and nothing takes the input from where the player put it. Alerts arrive in one fixed place (section 6).
5. **Anything can be asked what it is.** One action on any mark, figure, control or word gives its name, one plain sentence about it, and where its value comes from (section 3.4).
6. **Quiet means healthy.** A Console in good order is still and nearly without color. Color and sound are spent only on exceptions.

### 1.3 What the interface never shows

- A chance of success, a reliability figure or a score (GDD 5.6).
- A reward: no banner, badge, star, medal, level or progress bar. The Record gaining a page is the reward (principles, section 6).
- A face, a portrait or an avatar (GDD 9.4).
- A place outside the four: no main menu world, no map mode, no loading screen between places (GDD 2.5).
- Knowledge the agency does not have. An instrument shows an estimate and never the truth behind it (technical design 01, ARC-02).

## 2. The marks

### 2.1 The Line

The Line is the predicted trace with its band, drawn beside the live trace (GDD 5.3). It is three marks, and they differ in pattern, so they can be told apart in gray, at any size and by any eye.

| Mark | Pattern | On a strip of time | On a gauge or tape | As a figure | On a path | On a date |
|---|---|---|---|---|---|---|
| **Predicted** | A thin dashed line | Dashed trace | Hollow pointer | Small figure after the word "plan" | Dashed path ahead of the vehicle | Hollow tick |
| **Band** | Hatching at 45° inside one thin solid edge | Hatched area around the predicted trace | Hatched arc or segment | A range, "20.4 to 21.9" | Hatched ribbon as wide as the band | Hatched span |
| **Live** | A solid line, twice as heavy as the predicted one | Solid trace | Solid needle or filled bar | The large figure | Solid path behind the vehicle | Solid tick |

- **Must.** Every quantity a Console shows has all three (GDD 5.3).
- **Must.** The band has one edge, and it is the edge the rules read (GDD 5.5). A display may show where the value is most likely to be as denser hatching inside the band. That inner region has no edge line, because no rule reads it.
- **Must.** The gap is shown as a figure on request and on every plot in the Record: the live value minus the predicted one, with its sign and unit.
- **Must.** The moment a live trace leaves its band is marked (GDD 5.3). A small flag is set on the trace at the crossing, with its time, and it stays there. From the crossing on, the live trace is drawn doubled, as two parallel lines, until it returns. Both marks are patterns and need no color.
- **Must.** Limits are drawn as bars across the scale and always named, because there are three kinds (GDD glossary). A gate limit is a plain bar with the word "gate". A limit on the Margin Sheet is a bar with short strokes on its forbidden side and the word "limit". A hidden limit is never drawn, because the agency does not know it.
- **Must not** draw a plan as a solid line, a guess as a measurement, or a perfect ellipse as the truth. Near one body the planner may draw the simple ellipse, as a dotted line labeled "two-body approximation" (GDD 5.3).

Line weights are counted in units. One unit is 1/720 of the screen's height, multiplied by the text size setting, and never less than one pixel. The predicted trace and the band's edge are one unit wide. The live trace is two. Dashes are six units long with gaps of four. Hatch lines are one unit wide and six apart.

### 2.2 The Call

The Call is the player's one explicit prediction, made on the world itself (GDD 5.4): a landing marker on the ground, a burnout time on a strip.

- **Must.** It is drawn in the color of the player's hand (section 2.4) and with its own shape, an open circle crossed by two short lines, so that it is never mistaken for the plan or for the truth.
- **Must.** The plan is the default Call, already in place. The player moves it or leaves it.
- **Must.** Afterward the outcome is marked beside it with the gap as a figure. Nothing else is said. Calls are kept and never scored (GDD 5.4).

### 2.3 What a figure says about itself

| Status | How it is shown |
|---|---|
| Measured | A plain figure with its unit |
| Estimated | The figure with the tag EST and its band |
| Planned or predicted | The figure with the tag PLAN, in the hollow or dashed form of section 2.1 |
| Old | An age beside it, such as "4 min old". Any reading older than its own refresh period shows its age, and every reading that crossed a light-time delay always does (GDD 8.2) |
| Lost | The words "no reading" in place of the figure, or "no power" where that is the cause. The face stays in its place. Held up, the instrument also shows the time of the last report. The mark of a person outside a vehicle who can no longer act stays where the last reading was and reads "no reading" (Crew design 5.11) |
| Suspect | The figure struck through once with the tag SUSPECT, when the agency has detected a fault in the sensor. An undetected fault shows nothing, because nobody knows |
| Unmapped | Cross-hatching and the word "unmapped", on maps and on any figure taken from one, where no real mission has mapped the ground (GDD 9.5) |
| Not yet surveyed | Wide hatching and the words "not yet surveyed", where the agency in this campaign has not yet measured what is shown |
| Rehearsal | Everything in the Simulator carries the word REHEARSAL in the frame, and the frame's border is drawn dashed (section 4.6) |

- **Must.** A figure is never more exact than what is known. In the Working wording, a figure is rounded so that its last digit is no finer than a tenth of the band's half-width. The Raw wording shows everything.
- **Must.** A technology status label (flown, ground-tested, studied or speculative) is shown wherever its family or technology is named: on the Bench, on the Margin Sheet, in the heading of a Console and in the Record (GDD 6.7).
- **Must.** Units are the simulation's, and the same quantity has the same unit everywhere. Times are campaign dates, or time since a named event.

### 2.4 Color

Color is the second way anything is said, never the first. The palette is small on purpose.

| Role | Used for | On the dark ground | On the light ground |
|---|---|---|---|
| Ground | The surface instruments are drawn on | `#0C0F12` | `#F2EFE6` |
| Ink | Lines, figures, lettering | `#E9E6DD` | `#14171A` |
| Dim ink | Scales, grids, labels, unlit annunciators | `#A3A8AD` | `#454B51` |
| Hand | What the player has set, selected or is holding, and the Call | `#7FB2FF` | `#1B46A6` |
| Caution | A caution, and a live trace outside its band | `#FFB000` | `#6E4700` |
| Warning | A warning | `#FF6F87` | `#9E1238` |

- **Must.** Instruments are light marks on a dark ground by default, in every place. The world is dark most of the time, the four places are joined by one continuous move, and a bright page after a night firing would undo the eye. A light ground is offered for the Bench, the Manifest and the Record.
- **Must.** Every color has at least seven times the contrast of its ground, measured as the Web Content Accessibility Guidelines measure it. Each of the ten colors above passes, from 7.0 to 15.6. They are starting values to be judged on the first contact sheet.
- **Must.** High contrast (GDD 8.7) uses white on black or black on white, keeps every pattern, and thickens every line by half.
- **Must.** There is no color for "good". A healthy reading is ink. Green is not used for state at all.
- **Must.** Every state that has a color also has a shape. An annunciator that is not lit is a thin dotted outline. A caution is a solid outlined box. A warning is a filled box with its lettering reversed. A selection is a bracket (section 2.6). What the hand has taken carries a solid lozenge (section 4.3). The state of a gate's row is a circle, hollow for go and filled with a stroke through it for no go (section 5). On a Console a box is an annunciator and never anything else.
- **Must.** A mark laid over the world carries a thin dark casing on both sides, so that it reads over black sky and over sunlit ground alike. Its brightness on screen does not depend on the scene's exposure (principles, section 2).

### 2.5 Lettering

The game has two faces.

| | The lettering | The text face |
|---|---|---|
| Used for | Instruments, labels, figures, the frame, and the stencils on hardware | The Record, the Chronicle, Procedures as sentences, guided steps, anything read as prose |
| What it is | A single-stroke letter of even weight, like the lettering on engineering drawings and stenciled on tanks. It is made by a script, as the technical design plans (technical design 06) | A plain face made for long reading, licensed for a sold game, with its entry in the manifest |
| Why | The same hand is on the drawing, the gauge and the hardware, so the agency has one handwriting. Claude can make it and check it | A drawn-by-rule letter is tiring over a page |

- **Must.** Figures are all the same width, so columns line up and a changing number does not jitter.
- **Must.** These are told apart at every size: 0 and O, 1 and l and I, 5 and S, 8 and B, 2 and Z.
- **Must.** Sizes are given as the height of a capital letter at 1080p, and they scale with the screen and with the text size setting, from three quarters to twice the default. A Console is laid out on square cells, 28 pixels at this scale, one cell for one line of text, and it keeps at least 30 of them across (Procedures design 5.1). So in a window narrower than 14 to 9 the largest sizes are held back, and the setting says so: "The text can't get larger in this window." A window of 16 to 10 or wider reaches every size.

| Use | Capital height at 1080p, default setting |
|---|---|
| The main figure of an instrument | 18 px |
| Prose, captions, labels a flight depends on | 12 px |
| Secondary labels and scales | 9 px |

- **Must.** Nothing a flight depends on is drawn smaller than 9 pixels at any setting. Below that the renderer switches to its simplified face (technical design 03), which is for panels seen from across a cockpit and for a Console seen whole. Anything shown that small can be brought closer by one action (section 4.3).
- **Must.** The lettering is narrow. Until it is made, instruments are set in B612, an open face whose files and license are in `crates/helio-ui/fonts`, and the short names on a Console's faces are measured in it at capitals 12 pixels high (Procedures design 5.5). A line set in the drawn lettering is no wider than the same line in B612 at the same capital height, so every name still fits its face when the lettering takes B612's place.
- **Must.** Words are in sentence case. Capitals are for tags of one word, such as EST and PLAN, and for call signs.

### 2.6 Three brackets

A bracket says "this one". Three things say it, and they are told apart at a glance: by shape, by weight and by whose color they have.

| Bracket | Who points | Shape | Color |
|---|---|---|---|
| The focus | The player. The next input goes here (section 8) | Two upright brackets, one at each side of the control and as tall as it, two units thick. They stand six units from the control | Hand |
| The step | The game's Help: what a guided step or the cue of a hint means (section 3.3) | Four corners with nothing between them, one unit thick. They stand three units from the control, inside the place of the focus. One such corner, small, begins the line of the step | Hand |
| The run | The running Procedure: the step it is on in the steps panel, and for 2 s each control that it has just moved (section 4.3, Procedures design 5.5) | Two upright brackets like the focus, one unit thick. Around a control they stand three units from it | Ink |

- **Must.** The hand color is the player's (section 2.4). The step's bracket has it because it shows where the hand is asked to go. The run's bracket is in ink, as every mark of the run is (section 4.3), because nothing that the vehicle does by itself is the hand's.
- **Must.** The focus has a place of its own, so it is seen whole together with either of the others. That matters most for the step, because a player who follows a step moves the focus onto the very control that the step means.
- **Must.** The step and the run share a place. When the run has just moved the very control that a step means, the run's bracket is left out there for those 2 s, so that nothing hangs on color alone. The steps panel still marks the step that the run is on, and the control itself shows where it stands and where the run wants it (section 4.3).
- **Must.** While a guard is down, its cover is drawn close around the switch, where a thin bracket would stand and could not be seen. The step's and the run's bracket then stand around guard and switch together, as one thing. With the guard up, each has its own.
- **Must.** They differ without color too (IFC-01): the focus from the run by one unit of weight, and the step from both by its shape.
- **Must.** A bracket around one control never touches a neighbor or a bracket around it. The six units of the focus are the widest any of them reaches.

## 3. Reading

### 3.1 Three wordings

Every instrument can be read three ways, chosen per instrument at any time (GDD 8.1). They are the same reading.

| Wording | What it is | Example |
|---|---|---|
| **Plain** | One sentence, with the one number that matters and the state in words | "Chamber pressure is steady at 21.2 bar, as planned." |
| **Working** | The instrument: a gauge, tape or strip with the Line, the figure and the unit | A strip with dashed plan, hatched band and solid live trace, reading 21.2 bar |
| **Raw** | Everything: the figure at full precision, unit, status, age, the predicted value, both edges of the band, each limit, and the channel's address | `engine[1].chamber_pc 21.17 bar, measured, 0.02 s old, plan 21.05, band 20.4 to 21.9, gate 18.0` |

- **Must.** Changing the wording is one action and moves nothing else on the Console.
- **Must.** A Plain sentence comes from a template and says the state in fixed words: "as planned", "high but inside the band", "outside the band since 14.2 seconds". It never offers an opinion.
- **Must.** Any instrument can be set to Raw from the first minute (GDD 8.4). Which wording a newcomer starts with belongs to the teaching document.

### 3.2 Words

The tone is earnest, dry and warm, with no exclamation marks, superlatives or jokes (GDD 9.2).

- **Must.** Text says what is known, how it is known and what is not known. "Contact lost at 14:02. Last report: all channels normal."
- **Must.** Buttons are verbs that say what will happen: "Commit", "Hold", "Take the Seat". None says "OK".
- **Must.** Glossary terms are used exactly as the game design document defines them and are never replaced by a friendlier word.
- **Must.** A name the player typed is shown as typed. Generated names follow the art direction's rule against real names.
- **Should.** The Chronicle is written in one voice: short, past tense, one fact to a line, as an agency's own log would be. An Inquiry reads like an engineering finding: what failed, when, how it is known and what remains unknown, with no word of blame.

### 3.3 Guided steps

The teaching design decides what is taught and when (its sections 2, 5 and 6). The interface gives a guided step its form (GDD 8.4).

- **Must.** A step shows the control to use, one line saying what to do and why, and the effect on the world as it happens.
- **Must.** The line stands in the right half of the two rows at the bottom of the frame, in the lower row, and the captions have the left half (section 4.1). It never covers the control or the instrument it names. When a term of the glossary comes up for the first time, its one plain sentence stands in the upper row, directly over the step, and begins with the term.
- **Must.** Neither half gives way to the other. With the captions off or the steps hidden, the other half stays empty, because the frame never moves. A caption is never shortened, held back or moved for a step.
- **Must.** In a window under 60 cells wide (Procedures design 5.1) there is no room for two halves. The captions take the upper row and the step the lower one, each over the whole width. The sentence of a term stands in the upper row while no caption is there. A caption takes that row at once, and the sentence comes back after it. If a caption needs both rows, the step waits until it is gone, and its bracket stays. No window is narrower than 30 cells, so the narrowest place for a line is 25: 30, less one for the small bracket and four for the control.
- **Must.** A step is not a call on the loop, and neither is the sentence of a term. They have no speaker and no voice, and they are set in the text face (section 2.5).
- **Must.** The control is pointed out by the step's bracket (section 2.6), in the instrument register. The same mark, small, begins the line of the step, so that the two are seen to belong together. In a cockpit the bracket is a mark laid over the panel, and for an action on the world, such as "Step in", it is a mark laid over the world (section 2.4). Neither the panel nor the world is ever lit, tinted or made to glow (principles, section 2).
- **Must.** There is one such bracket at most. It stands around what the action acts on and never around empty space. If that is not in view where the player is, it stands around the name of the place in the frame, which leads to every other place (section 4.1). It never moves the focus (section 1.2).
- **Must.** A step names the key or button that is bound to its action now, on the device that was used last.
- **Must.** One control, "Hide steps", stands at the right end of the lower row and never moves. It hides the step, its bracket and the sentences of terms in one act, and reads "Show steps" from then on.
- **Must.** A step waits. It has no timer and does not repeat itself. And nothing waits for a step: no control, place, reading or value is held back until one has been done (teaching design 2.2).
- **Must.** The cue of a hint is the same bracket, around the thing that answers the hint's question, and the question is seen again in the caption line. While the cue stands, a guided step keeps its line and has no bracket (teaching design 6.2). The offer that follows the cue is text in the caption line, with the action that accepts it (section 8). "No hints" stands beside a hint while it is there.
- **Must.** An offer needs the captions, because it is only text. While they are off, a hint stays at its cue: the question is heard, the bracket stands, and "Accept" does nothing. Otherwise one input would hand over an axis for an offer that nobody has read. With the captions on again the offer comes (teaching design 6.2).

### 3.4 Asking what something is

One action, the same in every place, asks any mark, figure, control or word what it is. The answer is its name, one plain sentence, the channel or record its value comes from, and its status. For a glossary term it is the sentence the player was given when the term first appeared (GDD 8.4). For a control it is also the Procedure step that the control performs, since every control is one (GDD 2.3).

This is how the game keeps its promise that nothing shown is decoration: if a thing can be seen, it can be asked about, and it has an answer.

## 4. The four places

### 4.1 The frame

A thin frame is present in every place and all along the Pull-Back. It never moves, and the game never hides it.

| Part | Where | What it shows |
|---|---|---|
| The clock | Top left | The campaign date and time, and the rate as a word and a figure: paused, slow, real time, a multiple, or Run Ahead |
| The seat | Top center | Where the player is: the place, the Console or seat, and for a vehicle commanded from afar the round trip and what it allows, such as "round trip 2.6 s: move and wait" (GDD 5.13). The name of the place is also the control that leads to every other place |
| Alerts | Top right | Open alerts, the soonest first (section 6) |
| The caption line | Bottom, two rows | In the left half the loop's callouts with their speakers. In the right half the current guided step in the lower row, the sentence of a new term over it, and "Hide steps" at the right end (section 3.3). Captions are on by default. A player may turn them off, and one action turns them on again at any moment (GDD 8.7) |

- **Must.** The name of the place in the frame is a control. It lists the four places, always in the same order: the Bench, the Console, the Manifest and the Record (GDD 2.5). A place that is still closed stands in the list with one line saying what opens it. The entry of the Console names the Console it leads to. The named views of the place where the player is, such as the observation point of a stand, stand in a second group. Going to an entry is a move like any other and never a cut (section 7.1), and "Back" undoes it. The list works while the game is paused, and it covers neither the clock nor the alerts.
- **Must.** A seat that can be taken stands in that list too, as the control "Take the Seat". It is the one entry that is more than a move. It acts only while the clock runs, the move takes its few seconds on the campaign clock (GDD 5.14), and "Back" does not undo it: a seat is left by leaving it.
- **Must.** When a seat ends because its person can no longer act, the seat at the top of the frame says so in one line for as long as it holds: "Bishop can't act. You are at the Console." It is the same line whatever has happened to them. It is not an alert and has no "Go there", because there is nowhere to go. A try at "Take the Seat" is answered with "Bishop can't act." The control reads what the agency knows and never the truth, so it gives nothing away. That the seat ends in that frame is settled. That the picture is at that flight's Console on the ground in the same frame is the cut of the art direction's section 1.3, a proposal that waits for the executive producer (Crew design 5.3).

### 4.2 The Bench

The Bench is where the player designs (GDD 2.5). **The Bench draws. It does not photograph.**

- **Must.** An Article at the Bench is a technical drawing generated from its definition: sections and elevations in thin lines, with its dimensions on it. The player changes a design by dragging a dimension or typing its figure.
- **Must.** The Margin Sheet is beside the drawing at all times, and every change to the drawing changes the sheet at once, bands included.
- **Must.** Hidden edges are not drawn as dashed lines, because a dashed line means a prediction everywhere in this game. A section view shows what is inside.
- **Must.** A design is not shown as a lit, shaded object standing in a place. It does not exist yet. The built Article is seen for the first time in the world, at its Site, and that is worth keeping.
- **Must.** A Procedure at the Bench is one text with two views, sentences and code (GDD 2.3). The sentence view is set in the text face and the code view in the lettering. A change in one is a change in the other.
- **Should.** A plain unlit form view, in lines, that can be turned by hand, for checking how parts sit together.

### 4.3 The Console

A Console is generated from an Article's channels: the generator groups them by system, picks an instrument for each kind of channel, places them by how critical they are, and folds identical units into one bank (technical design 06). The direction adds the rules of arrangement.

| Rule | What it means |
|---|---|
| A command sits beside its answer | A switch and the reading that shows it worked are neighbors. Nobody throws a valve and looks elsewhere for the pressure |
| The order of use is the order of reading | Systems run left to right in the order the Procedure uses them. Within a system, the flow runs top to bottom |
| Annunciators are one group | Along the top, in as many rows as they need, each always at the same place, each with its name always legible. The supplied engine on its stand has 20 (Procedures design 5.2). Unlit, an annunciator is a thin dotted outline in dim ink, so the player knows what could light before it does |
| The gate has one panel | Every Console has the same Commit Gate panel in the same place (section 5) |
| Three depths | Whole: every system as one bank with its annunciators. Working: the instruments of the systems in use. Close: one instrument with its strip of time and its Raw data. The player moves between depths, and nothing is lost by folding |
| Kinds are few | Guarded switch, switch, setting, gauge, level, figure, annunciator and strip of time, and one line that stands for any of them in a folded bank. The technical design names four of these, the direction added the plain switch, the strip of time and the figure, and the Procedures design the setting, the level and the line (its section 5.5). A setting and a level are tapes, one lying and one upright. A player who has learned one Console can read any other |

- **Must.** A guarded control takes two separate actions, lifting the guard and throwing the switch, and never two inputs held together (GDD 8.7).
- **Must.** A control held by the Copilot is tagged with the word "Copilot" and is seen to move (GDD 8.3). Taking it back is one action.
- **Must.** The step the running Procedure is on is marked in the steps panel with the run's bracket (section 2.6). While the run waits at that step, the same bracket stands around every control that the step has moved, for 2 s after each order (Procedures design 5.5). So the player can always see what the vehicle is doing and what it has just done.
- **Must.** A control that cannot act in time across the light-time is not removed. It is drawn in dim ink, crossed with one stroke, and it says why: "out of reach: round trip 8 min" (GDD 5.13).

**What a control shows** (Procedures design 4.3, 4.4 and 5.5). A control shows where it stands, where the running Procedure wants it, and whether the player has taken it.

| Mark | Shape | Means |
|---|---|---|
| Where it stands | Solid, like the live mark of section 2.1 | The state of the control now |
| Where the run wants it | Hollow, like the predicted mark of section 2.1: a hollow pointer on a tape, a hollow tick over one state of a switch. One unit wide, in ink | The last order of the running Procedure for this control. An order is the plan of a control, so it has the plan's form |
| By hand | A solid lozenge in the hand color, which fills the one cell kept for it beside the control | The player has taken this control. The mark is itself the control that gives it back, in one action, and it says so: "By hand. Give it back." |

- **Must.** The cell of the hand is empty until the control is taken, and nothing else ever stands in it.
- **Must.** A control that ends the whole run has cut corners, and no other control has them. At the Stand that is "Stop the test": a guarded bar with cut corners across the steps panel, always at the same place, with its words written out. The engine's own stop is an ordinary guarded switch in the engine's bank, and a sentence calls it "Stop the engine". So the two stops differ in place, in shape and in words.

**How far the player may rearrange a Console** (GDD 14.4). The player may move, resize and fold any instrument, change its wording, add an instrument for any channel the Article has, and save the arrangement with the Article's block. The player may not remove a guarded command or a critical channel from the Console altogether, move, change or hide the annunciators, or change the steps panel or the Commit Gate panel. Which of these freedoms the player has from the Stand on, and which come with the Seat, is the Procedures design's to say (its section 5.8). An arrangement survives the Article's regeneration, and an instrument whose channel has gone is reported (technical design 06).

**The cockpit** is a Console inside the vehicle (GDD 2.5). Its panel is hardware, and its instrument faces are these same drawings.

- **Must.** Any instrument in a cockpit can be held up: one action brings it flat to the screen at the chosen text size, with all three wordings. Lettering on a panel cannot grow, so this is how scalable text is kept in a cockpit (GDD 8.7).
- **Must.** An instrument without power shows nothing, in the cockpit and when held up, and says "no power".

### 4.4 The Manifest

The Manifest is where the player schedules (GDD 2.5). It is a chart of time.

- **Must.** Time runs left to right, with one vertical line for now. Sites, vehicles and Crew are rows.
- **Must.** A date is drawn with the marks of the Line: a hollow tick for the plan, a hatched span for its band, a solid tick for what happened. A window is a span with its edges hatched as wide as their uncertainty.
- **Must.** A Commitment is a dated mark with its name, and it shows its distance from the plan it depends on.
- **Must.** A queue is shown as a queue: each vehicle in its place in line, with what it is waiting for (GDD 7.9).
- **Must.** Where something is being built to reach a thing that is moving out of reach, the Manifest shows both dates on one row: the build's finishing date with its band, and the date on which the thing passes beyond what the present equipment can reach. For the Long Shot these are the finishing date of the antenna and its receiver, and the date on which the probe passes out of the present antenna's reach, with the planner's band on the crossing year lying across both (campaign design 2.7). The second date has a narrow band, because the probe's distance on any date is well known, and the crossing band is decades wide. The player reads the bet off one row, and it opens no screen.
- **Must.** The clock's controls are here and in the frame, and they are the same controls.

### 4.5 The Record

The Record is where the player understands what happened (GDD 2.5). It reads like printed pages.

- **Must.** A flight's page shows each trace with its Line, and the gap as a plot of its own.
- **Must.** A Why trace is a chain drawn from the outcome back toward its cause. Each link names the instrument that saw it and the time. A link nobody saw is an open, hatched box that says "unknown beyond this point", and several causes are a fork. The trace never fills a gap with a guess (GDD 5.10).
- **Must.** The Last Good Moment is marked on the flight's strip of time, with the actions the flight offered there. Beside it is one control, "Rehearse from here", which opens the Simulator (GDD 5.10).
- **Must.** An Envelope is drawn as the region that has been demonstrated, with each test and flight as a point in it. Outside it only the axes are drawn.
- **Must.** When an update to the game has recomputed a band on a certified Procedure (GDD 14.4), the Record shows the old band as a dotted outline beside the new one on that Procedure's page until its next flight, with one line saying what changed. If a margin has gone negative, that is an alert.
- **Must.** Maps in the Atlas show what the agency has measured. An area the agency has not yet surveyed is hatched and labeled "not yet surveyed". An area that no real mission has mapped is cross-hatched and labeled "unmapped".

### 4.6 The Simulator

The Simulator is a Console in rehearsal (GDD 5.8). It looks exactly like the real one, with one difference that can never be missed: the frame's border is dashed, and the word REHEARSAL stands beside the clock. A rehearsal is a prediction, and it wears the prediction's pattern.

## 5. The Commit

Commit is the one verb (GDD 2.4), and it has one control.

- **Must.** A Commit that starts a test or a flight, signs a waiver or publishes a Commitment is made with one control, which looks the same and sits in the same place in every place: at the lower right of whatever is being committed. It is a guarded control. Passing a Commit Gate is also a Commit (GDD 2.4), and it is made on the gate's panel below, by the gate's own rules.
- **Must.** Beside it, before it is thrown, is what is being predicted: the Call, and the lines of the Margin Sheet that this Commit spends.
- **Must.** There is no "are you sure" question. The guard is the question.
- **Must not** give Commit the starting focus, or bind it to the same input as accepting or moving on.

**The Commit Gate panel** shows a gate the same way everywhere (GDD 5.7).

| Part | What it shows |
|---|---|
| The limits | One row for each gate limit: its name, its live value, the limit, and in the last cell the mark of its state, a hollow circle for go and a filled circle with a stroke through it for no go. The mark is never left out. Where the row has room, the word "go" or "no go" stands before the mark, and where it has more, the planned value with its band before that (Procedures design 3.4) |
| The gate's state | "Go" when every row is go, "no go" otherwise |
| What happens next | What the gate will do by itself and when: "Goes in 12 s", "Runs the no-go branch in 12 s", at a hold point "Waiting for your answer", or at the gate that starts a test or a flight "Waiting for your Commit" |
| The ways out | Each abort option still open, with the time left to it as a figure and a shrinking bar. Under ten seconds the figure is in tenths |
| The way home | On every gate of a crewed flight, one row: the best return still open from here, or "none" (below) |
| What the release lacks | On every gate of an approach to a world that is not landable in the installed release, one row that says so (below) |
| The Call | The default, in place, to move or leave |
| The answer | Go and no go. When the gate reads no go, go is under a guard, and the Record keeps the override. At the gate that starts a test or a flight, go is the guarded Commit control |

- **Must.** The panel can be answered while paused, and the answer acts when the clock resumes (GDD 5.14).
- **Must.** In a small window the panel shows fewer rows, and it never hides a no go. The rows that read no go stay, the last row counts the rest, as in "2 more are no go, 7 are go", and one action on it shows them all (Procedures design 3.4).

**The way home.** Every crewed flight plan shows its way home, from the first crewed flight on (campaign design 1.9). The Crew document owns the rule. This is how it is shown.

- **Must.** It is one row, the same in the planner and on every Commit Gate of a crewed flight: the best return still open from here, with its arrival date and place, and the worst case left on each line of the Margin Sheet that limits it, among propellant, consumables, dose and wear. Each figure has its band, like any other.
- **Must.** The row is the same in every era, and only its figures grow. In Era I it is a splashdown with its date, its band of time and its place, and whether the recovery ship is inside the band: "Way home: splashdown 12 June, 14:32 to 14:41, 310 km east of Kodiak. Recovery ship inside the band." The words of every case are the Crew design's, and they are final (its 4.4). Home is any Site that can keep the crew, and the row names it.
- **Must.** When no return clears every limit inside its bands, the row reads "none". "A way home exists" is a gate limit that every crewed gate carries by default, so it has its own row among the limits. With the way home at "none" that row reads no go, and so does the gate. The way-home row then reads "Way home: none." and one sentence on what closes it, in the Crew design's words (its 4.5).
- **Must.** Going past it is the player's own act. Go is under its guard, as at any gate that reads no go, and beside the guard stands what the Record will say: "No way home exists. Going is your override, and the Record will name it." It is a statement and not a question, because the guard is the question.
- **Must.** A loss in flight that closes the last way home is an alert at once, as any broken limit is (section 6.1). Its line names the quantity that ran out and the date, in the Crew design's words: "{Call sign} has no way home.", the sentence on what closes it, and since when (its 4.5). If the row turns back, a line says that too.

**A world that is not yet landable.** Before a world is landable, a vehicle that reaches its surface is recorded as a contact or an impact, and the planner and every Commit Gate say so before the flight (GDD 6.9). The campaign design rules what happens to a crew there and leaves the words to this document (campaign design 4.5).

- **Must.** When a flight plan's path touches a world that is not landable in the installed release, the planner and every Commit Gate of the approach carry one row that says so, always in view. It names the limit of the installed release. It invents no cause, and it never calls a soft contact a failure. It says nothing of a liftoff, which is the way-home row's to say.

| Case | First wording, with the Moon as the example |
|---|---|
| Nobody aboard | "The surface of the Moon is not modeled in the installed release. The vehicle will be recorded as a contact or an impact and will take no more commands. Everything measured up to the touch is kept." |
| Crew aboard | "The surface of the Moon is not modeled in the installed release. The vehicle will come to rest on a plain surface that follows the ground as drawn. What the touch does not break goes on working. Nothing can be done outside it." |
| Crew aboard, if the plain surface cannot be built in time, which is the campaign design's fallback | The plan cannot be Committed. In place of the Commit control stands the reason: "The surface of the Moon is not modeled in the installed release, so a crewed vehicle cannot be Committed to touch it." |

- **Must.** On a crewed descent to such a world the way-home row is there as on any crewed flight, and here too it is a reading of the plan and not a rule of its own (campaign design 4.5). It shows a return only for a plan that lifts off on an engine that never touched the ground, from a stance that the planner predicts will hold. Then it shows the liftoff with its bands, which are wide on a plain surface, and says why: "Liftoff bands are wide, because the surface is plain."
- **Must.** For any other plan the row reads "none" and names what closes the way home, as the alert of section 6.1 names the quantity that ran out. The words are the Crew design's (its 4.5): "Way home: none. The liftoff needs the engine that the vehicle stands on, and an engine that has touched the ground is unsafe to restart." and "Way home: none. The vehicle is not predicted to stay standing on this ground." The gate then reads no go before the Commit, and going is the player's override, as on any crewed flight. In release 1 no vehicle has landing legs (simulation document 09, SRF-M15), so this is what the row nearly always reads there. Nothing softens it for the occasion.
- **Must.** After the touch nothing is locked and nothing is promised. With a crew aboard, the controls and instruments are those of any flight, and what the touch broke reads as broken on the same instruments and alerts as anywhere: an engine whose nozzle touched the ground reads as unsafe to restart (simulation document 09, section 7). With nobody aboard the vehicle is inert, and its controls are drawn like any control that cannot act (section 4.3): in dim ink, crossed with one stroke, with the reason, "inert: the surface is not modeled in the installed release".
- **Must.** Afterward the Record says the same in its own pages, and the Chronicle records a contact and never a landing. No capstone and no first is shown for it (campaign design 4.5).
- **Must.** Limits are set at the Bench, on the Procedure, on a panel of the same form.

## 6. Alerts and the clock

### 6.1 Alerts by exception

| Level | Raised by | Shown as | Sound |
|---|---|---|---|
| Alert | An Attention Point (GDD 5.14) | One line in the frame: what, where, since when, and one control, "Go there" | The alert's two notes, once |
| Caution | A reading past a limit, or a reading that must be there and is gone (Procedures design 4.5 and 4.6) | Its annunciator lit as a solid outlined box in the caution color | One stroke |
| Warning | A level of its own, with limits of its own: past such a limit something can be lost before a person has understood why (Procedures design 4.5) | Its annunciator lit as a filled box in the warning color, with its lettering reversed | The sounder, until acknowledged |

- **Must.** The player is alerted, never called (GDD glossary). An alert does not open a window, stop the player's hands or repeat itself.
- **Must.** The alert's line and its two notes are for what the place the player is in does not show by itself. What its instruments, its steps or its gate panel show has no alert line there (Procedures design 4.7). Another Console is another place. So a caution on the Console in front of the player has no line in the frame, and the closing of the last way home has one in the Seat too, because no annunciator shows it (section 5).
- **Must.** Open alerts are listed with the one that leaves the least time to act first, and each shows that time when it is known.
- **Must.** "Go there" starts the Pull-Back to the place of the alert. Taking the Seat there is a separate control and takes its few seconds on the clock (GDD 5.14).
- **Must.** An alert from far away says how old it is. "Raised 14 min ago at the vehicle."
- **Must.** The Watch Bill is a Procedure and is edited as one. The three stops that it cannot silence are shown in it as locked lines (GDD 5.14).
- **Must.** An annunciator is named after its reading and never after a cause. It reports what the reading is now, predicts nothing and stops nothing (Procedures design 4.5).
- **Must.** An annunciator is lit until seen. It goes dark only when its reading is back inside its limit and the player has acknowledged it. A reading that flickers about its limit is one caution and one stroke.
- **Must.** Acknowledging is one action for everything that is lit, and its target is the annunciators themselves. It silences the sounder at once, also while the game is paused. An annunciator whose reading is still past its limit stays lit and is silent.

### 6.2 The clock

- **Must.** Pause is one action, always available, and is not Help. While paused the player can look at anything and move between places (GDD 5.14).
- **Must.** The rate is always shown as a word and a figure. When something caps it, the clock says what: "held to 100 times by a caution on the tanker".
- **Must.** Run Ahead is one control. Before it is used it shows the next known Attention Point and its date. It cannot show an unknown one, and it says so: "Next known stop: Commit Gate 2, in 41 days."
- **Must.** During Run Ahead the Manifest's chart runs under the line for now, and the date is always legible. Run Ahead ends at an Attention Point and never at a menu (GDD 5.14).
- **Must.** The slow clock is Help and is labeled as Help where it is set (GDD 8.1).

### 6.3 Delay

Light-time delay is a Law (GDD 8.2), and the interface makes it visible.

- **Must.** A Console that commands a distant vehicle shows a strip between the two, with the one-way time on it. A command sent is a mark that travels out along the strip, and a report is a mark that travels back. The player sees the question leave and the answer not yet arrive.
- **Must.** Every reading on that Console shows its age (section 2.3), and the vehicle's marker in the Pull-Back says "as of" its age.

## 7. The Pull-Back and the planner

The Pull-Back is one continuous move from a switch to the vehicle, its orbit and the whole Solar System (GDD 2.5). Its far end is where trajectories are planned.

### 7.1 The move

- **Must.** It is one move with no cut, it can stop anywhere, and it takes about half a second for each factor of ten in distance (technical design 03, section 7). With reduced motion it is a short fade.
- **Must.** A scale bar with a figure is always shown, and so is the name of what the view is centered on.
- **Must.** Marks appear and fade by scale, and labels never pile up. When there is no room, the order of keeping is: the vehicle of the player's seat, its target, anything with an open alert, and then the rest.
- **Must.** A body too small to see gets a ring and its name, so it can be found. The ring is an instrument mark of constant size. The body itself stays in the world.
- **Must.** Beyond about 45,000 km from the player's seat or Console, or from Earth when no seat is taken, a vehicle is a marker at the agency's estimate, with its band and its age (GDD 9.5).

### 7.2 A path

A planned trajectory is a Line (GDD 5.3).

| Mark | Drawn as |
|---|---|
| The path ahead | A dashed line, with its band as a hatched ribbon that widens along the way |
| The path flown | A solid line |
| The vehicle | A marker at the estimate, with a small hatched ellipse for its uncertainty and "as of" its age |
| A burn by a set amount | An arrow on the path with its figure |
| A burn toward an aim point | An arrow on the path joined by a thin line to a ringed aim point |
| A correction point | A small diamond on the path with its propellant allowance |
| An arrival | A hatched ellipse where the band crosses the target, and for a landing the same on the ground |
| The simple ellipse | A dotted line labeled "two-body approximation" |

- **Must.** The player drags a burn and watches the path and its band move (GDD 5.3). The Margin Sheet's propellant line is in view while they do.
- **Must.** Under every burn its sentence is shown in plain words, saying which of the two forms it is (GDD 5.3).
- **Must.** A band that is wider than the screen is not hidden. The ribbon runs off the edges and a figure gives its width.

### 7.3 Frames

A path looks different depending on what it is drawn against, so the frame is always named on screen, in words: "Drawn against the Earth, not turning."

| Frame | Offered when |
|---|---|
| Around a body, not turning | Near any one body. The default |
| Fixed to a turning body | Launch, landing and anything over a surface |
| Turning with two bodies | Paths that depend on both, such as a free return or a Lagrange point |
| Around the Sun | Between planets |
| Beside a target | Meeting another vehicle |

- **Must.** The planner picks the frame that suits where the path is and says which it picked. The player can change it with one action, and the path redraws without the plan changing.

### 7.4 Solutions

- **Must.** The planner offers solutions to pick from, as a short list and as marks on a strip of time: each with its departure, its arrival, its propellant with a band, and its flight time (GDD 5.3).
- **Must.** Options appear at once. A solution not yet worked out in full gravity is drawn as a dotted sketch tagged "approximate". When the full model has sharpened it, the sketch is replaced by the dashed path and its band. There is no spinner and no wait.
- **Must.** A correction on request is one control at a correction point: "Solve". The result is a burn like any other, and its cost comes out of the allowance on the Margin Sheet.
- **Must.** Where the choice is between launch windows, the list holds at least the next eight, so that poor windows and the good ones beyond them are seen together (campaign design 2.9). One window is the selected one. Each row shows the window's date, its launch energy, its departure direction beside what the player's own launch site can reach, what that direction costs from this site (campaign design 2.7), the predicted date of what the flight is for with its band, and that date's difference from the selected window's with the band of the difference. For the Long Shot the date is the crossing year.
- **Must.** The difference is drawn with its own band and is never left to be read off two dates. The error that both windows share cancels in it, so the planner can say that one window arrives decades before another while it cannot say within thirty years when either arrives. Two wide bands side by side would hide the one thing the player can know.
- **Must.** A figure that rests on a part of the model which the simulation documents call speculative carries the tag "speculative" in its row, as a crossing down the heliosphere's tail does. A band too wide to give a date says so in words: "No year can be named."
- **Must.** The cost of the player's launch site is shown here, where windows are compared. It is not shown where a campaign is created, because nobody can use it there (campaign design 2.7).

## 8. Input

All input becomes Commands, so every control can be remapped, recorded and replayed (technical design 08, section 7).

- **Must.** The campaign can be completed with mouse and keyboard alone, and with a gamepad alone (GDD 8.7). Sticks, throttles and head tracking are supported, and every control on a generated Console can be bound to them.
- **Must.** Every action can be rebound, on every device.
- **Must.** A small set of actions means the same thing in every place:

| Action | What it does everywhere |
|---|---|
| Point and act | Choose a control and use it |
| Ask | What is this (section 3.4) |
| Step in, step out | Go one depth closer or further: Console depths, and the Pull-Back |
| Places | Open the list at the name of the place in the frame (section 4.1) |
| Hold up | Bring an instrument flat to the screen |
| Wording | Plain, Working, Raw |
| Next alert | Move to the soonest open alert |
| Acknowledge | Mark every lit caution and warning as seen, and silence the sounder |
| Accept | Take what the caption line offers, such as the Copilot's offer at the end of a hint (teaching design 6.2). With the captions off there is no offer, and it does nothing. It is never the input of a Commit (section 5) |
| Captions, steps | Turn the captions off or on, and hide or show the guided steps (sections 3.3 and 4.1) |
| Pause, slow, Run Ahead | The clock |
| Back | Undo the last move of the view. It never undoes a Commit |

- **Must.** "Step in" and "Step out" walk one ladder, one depth for each act. At a stand it runs from a single instrument to its bank or strip, to the whole Console and to the observation point, with the engine from close by as a rung beside the Console (teaching design 2.10). In a flight it runs from a single instrument to the panel, with no bank between them, then to the cabin, the vehicle from outside, its path, and on outward along the Pull-Back (teaching design 5.9). "Step in" leads to what is picked or selected. With nothing picked it leads one depth in: from a stand's observation point to its Console, from outside a vehicle to its cabin, and from the path to the vehicle. Each is a move and never a cut (section 7.1). Neither closes anything: what ran goes on, and a panel that stood there still stands there. Stepping out of a cabin is looking and not leaving. The player keeps the seat and the stick at every depth, and only leaving the seat ends it (Procedures design 9.6).
- **Must.** Everything that can be pointed at can also be reached by moving a focus from control to control, in the order of use. The focus is a bracket in the hand color, two units thick (section 2.6).
- **Must.** No action needs two inputs held together, a timed hold, a rapid repeat or a quick double press. Where a hold is the natural form, as on a throttle, a latching alternative exists.
- **Must.** Every phase can be completed with one hand, with the Copilot on the other axes (GDD 8.7).
- **Must.** A pointer target is at least 28 pixels in each direction at 1080p and the default text size, and grows with the setting.
- **Must.** From an input to the picture that answers it takes no longer than the technical design allows: 80 ms on the Minimum machine and 50 ms on the Recommended one (technical design 08).
- **Should.** Writing a Procedure with a gamepad works by choosing sentences and filling their blanks from lists, since every Procedure reads as sentences. Typing is never the only way.

## 9. The accessibility floor

The floor ships with release 1, and every Console the generator can make must meet it (GDD 8.7).

| Floor item | How the interface meets it | Checked by |
|---|---|---|
| Color-independent instruments | Every mark differs from every other in pattern or shape (sections 2.1 to 2.4) | IFC-01, CON-19 |
| Scalable text | All text scales from three quarters to twice the default, layouts flow again at each size, and a cockpit instrument can be held up | IFC-07, IFC-16 |
| High contrast | White on black or black on white, patterns kept, lines thickened | IFC-05 |
| Full remapping | Every action, every device | IFC-09 |
| One-handed options | No chords, guards in two steps, the Copilot on other axes | IFC-09 |
| Reduced flash | A last pass over the scene limits how fast it brightens. The interface is drawn over the scene and is not held back, because a warning or the answer to an input may not come late. It keeps the limit by how it is made: with reduced flash on, nothing on it blinks more than once a second, and a surface larger than a tenth of the screen fades in and out over at least half a second. The marks of this direction light and stay lit (section 6.1) (technical design 03, section 8) | REN-26, on the finished picture |
| Reduced motion | The Pull-Back as a fade. No instrument moves except to show a change | IFC-10 |
| Captions on every callout | The caption line is part of the frame, on by default and never more than one action away | IFC-10, AUD-11 |

Beyond the floor, narration for the Bench, the Manifest and the Record reads what the Plain wording already says, and the Ask action reads its answer aloud (GDD 8.7).

## 10. What gives way

When the budget is short, the sharpness of instruments on a cockpit panel gives way first, then how often a strip of time is redrawn, then the number of labels in the Pull-Back. These never give way: any figure a flight depends on, the frame, the caption line, the Commit Gate panel, the held-up view of an instrument, and the response to an input.

## 11. Checks

The technical design already checks that a fresh Console shows every guarded command and critical channel (CON-08), that Consoles keep their marks apart in gray at every text size (CON-19), that a flight can be flown on each device alone (PLT-08) and that input is answered in time (PLT-11). These checks add the direction's own rules.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| IFC-01 | Marks differ without color: every style in the instrument renderer's style table | Each pair of styles differs in dash pattern, hatching, line weight by at least one unit, or shape | GDD 8.7. Section 2 | Build |
| IFC-02 | The Line is everywhere: every channel shown on the Console of every reference Article | Each has a predicted trace, a band and a live trace | GDD 5.3 | Headless run |
| IFC-03 | Leaving the band is marked: 20 recorded flights in which a trace leaves its band | A flag at the crossing within one frame, kept to the end. The live trace doubled while outside | GDD 5.3. Section 2.1 | Recorded frames |
| IFC-04 | Age is shown: a Console commanding a vehicle 4 light-minutes away | Every reading shows an age within 1 s of the true one. The vehicle's marker says "as of" the same age | GDD 8.2. Section 2.3 | Recorded frames |
| IFC-05 | Contrast: every color role on each ground, and every pair in high contrast | At least 7 to 1 on both grounds, and at least 15 to 1 in high contrast | Section 2.4. The contrast measure of the Web Content Accessibility Guidelines | Build |
| IFC-06 | Marks over the world do not follow the eye: one mark over a scene at noon and at night, with fog and with glare | Width equal. Brightness on screen within 2% | Principles, section 2 | Recorded frames |
| IFC-07 | Text scales: every reference Article's Console at three quarters, one, one and a half and two times the default | No text a flight depends on under 9 px. No text clipped or overlapping. CON-08 still holds | GDD 8.7. Technical design 03, section 10 | Software drawing |
| IFC-08 | Targets: every control on those Consoles | At least 28 px each way at the default size. A guard and its switch are separate targets | Section 8 | Software drawing |
| IFC-09 | One input at a time: every action in the input table, on each device | Reachable by single inputs in sequence. None needs an input held for a set time, a repeat or a double press. Each can be rebound | GDD 8.7. Section 8 | Build |
| IFC-10 | The frame stays: every frame of a session that visits all four places and the Pull-Back, with reduced motion on and off | Clock, seat and alerts present in every frame, and the caption line in every frame unless the player turned it off. With reduced motion, no instrument moves without a change of value | Section 4.1. GDD 8.7 | Recorded frames |
| IFC-11 | Nothing takes the controls: the same session, with ten alerts raised | No element opened by the game covers an instrument or moves the focus | Section 1.2 | Headless run |
| IFC-12 | Going ahead: starting a test, flying a certified Procedure, scheduling a flight and answering a gate | Each completes with no field filled in | GDD 5.3 | Headless run |
| IFC-13 | Commit stands apart: every control that starts a test or a flight, signs a waiver or publishes a Commitment | Never the starting focus. Not bound to the input that accepts. Takes two actions, guard and switch. What is being predicted is in view | Section 5 | Build and headless run |
| IFC-14 | The gate panel is whole: every open Commit Gate in 20 recorded flights | Each gate limit beside its live value. Each open abort option with its time left, equal to the simulation's to the last digit shown. What the gate will do by itself is stated. With the gate reading no go, go takes two actions | GDD 5.7. Section 5 | Recorded frames |
| IFC-15 | A rehearsal is labeled: every frame in the Simulator, and every frame outside it | REHEARSAL and the dashed border present in all of the first and none of the second | Section 4.6. GDD 5.8 and 5.10 | Recorded frames |
| IFC-16 | Held up: every instrument in the cockpit of every reference Article | One action brings it flat at the chosen text size | GDD 8.7. Section 4.3 | Headless run |
| IFC-17 | Three wordings: every instrument | Offers all three. The figure in the Plain sentence equals the Working figure. Changing the wording moves no other instrument | GDD 8.1. Section 3.1 | Headless run |
| IFC-18 | No false precision: every Working figure | Its last digit is no finer than a tenth of the band's half-width | Section 2.3 | Headless run |
| IFC-19 | The frame is named: every path shown in the planner | A frame name is on screen. Every simple ellipse carries its label | Section 7.3. GDD 5.3 | Recorded frames |
| IFC-20 | Everything can be asked: every mark type, control kind, tag and glossary term | Each has a name and one sentence | Section 3.4. GDD 8.4 | Build |
| IFC-21 | The words keep the tone: every text template | No exclamation mark. No word on the list of superlatives. No chance of success, reliability figure or score | GDD 9.2 and 5.6 | Build |
| IFC-22 | Alerts are whole: every alert line in 20 recorded flights | Each says what, where and since when, shows its age if it came from afar, sounds once and has "Go there". What the instruments, the steps or the gate panel of the place the player is in show has no alert line there, and everything else that raises an alert has one | GDD 5.14. Section 6.1. Procedures design 4.7 | Recorded frames |
| IFC-23 | The way home is shown: the planner and every Commit Gate of 10 recorded crewed flights, in 2 of which the last return closes in flight | The way-home row is present on each, and the row on a gate equals the planner's at the same moment. It gives an arrival date and place and the worst case left on each line of the Margin Sheet that limits the return, each equal to the Margin Sheet's to the last digit shown, or it reads "none". Where it reads "none", the limit "a way home exists" reads no go, the gate reads no go and go takes two actions. In the 2 flights an alert is raised within one frame of the row first reading "none", and it names the quantity that ran out and the date | Section 5. Campaign design 1.9 | Recorded frames and headless run |
| IFC-24 | The limit of the release is said before the flight: the planner and every Commit Gate of 6 recorded approaches to a world that is not landable in the installed release, 3 with nobody aboard and 3 with a crew aboard, in a vehicle that has no landing legs and whose plan sets it down on the nozzle of the engine that its liftoff needs | The row that says so is in view on the planner before the Commit and on every gate of the approach. With a crew aboard it says that the vehicle will come to rest on a plain surface and that nothing can be done outside it, and it says nothing of a liftoff. With nobody aboard it says that the vehicle will take no more commands. In the 3 crewed approaches the way-home row reads "none" on the planner before the Commit and on every gate, it names what closes the way home, and the gate reads no go. For a soft contact the row and the Record use none of the words failure, crash or loss, and the Record calls the touch a contact. If the plain surface is not built, the 3 crewed plans cannot be Committed, and the reason stands in place of the Commit control | Section 5. Campaign design 4.5. Simulation document 09, SRF-M15. GDD 6.9 | Recorded frames and headless run |
| IFC-25 | Windows can be compared: the planner's list of windows for an escape by way of Jupiter, opened on 5 dates in each of 3 recorded campaigns, one from each launch site of release 1 | At least 8 windows are listed. Each row has its date, its launch energy, its departure direction, the cost of that direction from this site, the predicted crossing year with its band, and its difference from the selected window with a band. Each figure and band equals the planner's own to the last digit shown. The band of the difference is the planner's band for the difference itself and is not worked out from the two crossing bands. A crossing down the tail is tagged "speculative", and a band too wide to give a year says so in words | Section 7.4. Campaign design 2.7 and 2.9 | Headless run |
| IFC-26 | Two dates on one row: a recorded campaign in which something is being built to reach a thing that is moving out of reach, with three things given: the build's finishing date with its band, the date of passing out of reach with its band, and the band on the date that the build is for | The Manifest shows both dates on one row, each with its band, equal to what was given to the day. The third band is drawn across both. No screen opens to show them | Section 4.4. Campaign design 2.7 | Recorded frames |

Whether a Console is pleasant to use is not a check. It is judged at the feel review (GDD 10.4).

## 12. The design's six questions

The interface direction adds six things that the game design document does not already describe. Each answers the six decision tests (GDD 2.6).

| | Asking what something is | Holding up an instrument | The strip that shows delay | Run Ahead naming its next known stop | Figures rounded to their band | One lettering for drawings, gauges and hardware |
|---|---|---|---|---|---|---|
| 1. Which noun | All five. It reads what a thing already is | Article, through its Console | Procedure: a command on its way | Procedure and Site, through the Manifest | Record: a band is what the agency knows | Article |
| 2. Prediction, Commit, finding out, hand-over | Finding out | Finding out | Commit and finding out: the player sees that an answer cannot be back yet | Hand-over: the player sees what the program will next ask of them | Prediction: a figure claims no more than is known | Supporting. It serves reading every prediction and every result |
| 3. Which place | All four | The Console | The Console and the Pull-Back | The Manifest and the frame | All four | All four, and the world |
| 4. Headless, and against what | Yes. The answers are data, and IFC-20 counts them | Yes. It is a view of the same channel | Yes. The times are the simulation's light times | Yes. The next scheduled Attention Point is known to the clock | Yes. IFC-18 computes it | Yes. The lettering is made and checked by script |
| 5. Help | Not Help. It changes no work | Not Help. It is the accessibility floor | Not Help. It shows a Law | Not Help. It shows the schedule the player made | Not Help | Not Help |
| 6. Feel-review time | None | A minute in the first cockpit on the feel list | Seen at the first flight beyond the Moon | None | None | Judged once on the first contact sheet |

## 13. Open points

| Point | Owner |
|---|---|
| The drawn lettering of section 2.5 is not made yet. Instruments are set in B612 until it is | Art direction and the technical design (06) |
| The dotted outline of an unlit annunciator, the lozenge of the hand, the cut corners of a control that ends a run, the circles of a gate's row and the three brackets of section 2.6 with their distances are first forms, to be judged on the first contact sheet of a Console. The tightest place for the brackets is a guarded switch, and that sheet has to show all three there | Interface direction, when the first Console is reviewed |
| The text face: which licensed face, and which languages the game ships in. A script beyond Latin needs a face of its own | Technical design 06 |
| The color values, which pass the contrast measure and have not yet been looked at by a person or tried against the common kinds of color blindness | Executive producer, on the first contact sheet |
| The planner's solutions and how correction allowances are set. This document gives how they are shown | The Procedure language and the Console |
| Whether the Bench should offer more than drawings. The direction says no and keeps the built Article for the world | Executive producer, at the first Bench review |
| Instruments that would work without power, such as a mechanical gauge. The art and interface direction treat an instrument's face as a drawing, and the Articles document should say which instruments need no power | Articles and the Bench |
| Small screens. The sizes here assume a desk or a television. A handheld is not a target (technical design 08) | Technical design |
| The band on the difference between two windows' crossing years, and the crossing band for the smaller probe. This document gives how they are shown | Simulation, on the campaign design's ask S1 |
| The final wording of the rows for a world that is not yet landable. The wordings in section 5 are first wordings. Those of the way-home row are final (Crew design 4.4 and 4.5) | The Record document for what the Record says |
