# Principles of the direction

This page holds what the art, audio and interface direction share. The three documents apply it to their own subjects, and the scene sheets apply all of it to one scene. It is short on purpose: a rule is here only if at least two of the three documents need it.

Status: first issue, 2026-12-26.

Order of authority. The game design document sets the limits. The simulation documents say what is physically true. The technical design says what the supported hardware can draw and play. The direction decides how a true thing is shown and heard within those three. Where this page and one of them differ, they are right and this page has a fault to fix.

How to read the labels: **must** is what work is judged on. **Should** makes it better and may slip. **Must not** is a known way to break the game's promise. "GDD 9.5" is a section of the game design document, and "technical design 03" is a document in `docs/tech`. Checks are numbered ART for art, AUD for audio and IFC for interface.

## 1. What the direction is for

The design defines the game's ambition in one sentence (GDD 9.5):

> "AAA" here means depth, trust and finish, plus light, plumes, sky and sound that make you want to do it again. It does not mean cinematics, faces or hand-made set pieces.

Three things follow for everyone who makes a picture, a sound or a screen.

1. **Spectacle is a true thing shown well.** The beauty in this game is the beauty of real events: a flame that lights its own steam, a sound that arrives late, a sunrise from orbit every ninety minutes. The direction never invents an event to be beautiful. It finds the true one and gives it room.
2. **Agents make everything, so everything is made by rule.** No artist paints a plume and no sound designer records an engine (GDD 10.1). A look or a sound exists because a system produces it from the state of the simulation, for every design the player can build, including ones nobody has seen.
3. **One person judges, and has few hours.** Agents can prove that a picture is correct. Only the executive producer can say that it is good, and those hours are the scarcest thing in the project (GDD 10.4). So every subject gets numbers that agents meet first, and a reference set of real photographs or recordings that the judgment is made beside.

## 2. Two registers

Everything the player sees or hears belongs to one of two registers. This is the most important rule in the direction, because it is how the game keeps its promise to be honest about what is known.

| | The world | The instruments |
|---|---|---|
| What it shows | What is there. Around the player's seat or Console it is the simulation's true state (GDD 9.5) | What the agency knows: readings, estimates, plans and predictions, each with its band and its age (GDD 5.3, 8.2) |
| How it is made | Rendered from the simulation's state under physical light, and synthesized from it in physical sound | Drawn from channels as flat marks and type, and spoken or captioned from templates |
| What it resembles | A photograph taken by an eye that adapts, and what a listener standing there would hear | A drawing, a gauge, a printed page, a voice on a radio loop |
| How it can be wrong | It cannot. If it is wrong, that is a bug | It can, and it says how wrong it may be. A sensor fails, an estimate ages, a band is wide |
| Where it lives in the code | What the technical design calls the seen state | What it calls the view. Interface code may never read the seen state (technical design 01, ARC-02) |

- **Must.** Two things that are there are left out of the world on purpose, and nothing else is. The player has no body (GDD 9.1), so the seat the player has taken shows nobody in it. And somebody who can no longer act outside a vehicle is not drawn from that frame on, because no injury and no death is shown (GDD 9.4, Crew design 5.11). Neither is a reason to leave out anything else.
- **Must.** Every element belongs to exactly one register and looks and sounds like it. Nobody should ever have to wonder whether a thing on screen is the world or a claim about the world.
- **Must not** dress an instrument as the world. An estimated position is never drawn as a lit, shaded spacecraft. A predicted landing point is never a glowing patch on rendered ground. A vehicle farther than about 45,000 km from the player's seat or Console, or from Earth when no seat is taken, is drawn as the agency's estimate (GDD 9.5), so out there a vehicle is only ever an instrument mark. Bodies stay in the world at every distance, because where a planet is and how it is lit are known.
- **Must not** dress the world as an instrument. No outline glows around hardware, no highlight pulses on the switch to press, no icon floats in the scene lit by the scene. The world is never annotated by changing how it is lit.
- **Must.** A mark laid over the world is an instrument and looks like one: the marker of a Call (GDD 5.4), a trajectory, a label, the band around a path. Its width on screen is constant, and its brightness does not depend on the scene's exposure, fog, bloom or blur. It may be hidden by a body that stands in front of it, because that is information. The technical design draws these marks after the scene is finished, and keeps the scene's depth for them (technical design 03, section 4).
- **Must.** Where the two registers meet inside the world, the line between them is the glass. A cockpit panel is hardware: it is lit by the cabin, it ages, it reflects. What a working instrument shows on its face is the instrument register, the same drawing the Console shows flat (technical design 03, section 10). Every visible switch works (GDD 9.5).
- **Must.** The same split holds for sound. The roar, the cabin's rumble and the silence of vacuum are the world. The radio loop, the callouts and the alert are instruments: they report, they can be late, and they can be lost (GDD 9.6). Music is neither, and section 6 keeps it out of the way.

The world may show something no instrument has reported. A plate can glow before any gauge reads hot, and a careful player may notice. That is the simulation being honest, and it is allowed. What is forbidden is the reverse: an instrument, an alert or the score knowing something that no sensor has observed (GDD 9.6, and the simulation's rule that an alarm may only name an observed event).

## 3. The player has an eye and an ear

**Light is never a setting** (GDD 9.5), and neither is loudness. The world is carried in physical units, in candela per square meter and in pascals, and it reaches the screen and the speakers through one model of an eye and one model of an ear.

- **Must.** The only sources of light are those the simulation holds: the Sun, bodies that reflect it, stars, flames, hot surfaces, and lamps that are real parts of an Article or a Site and draw power. There is no fill light, no ambient term and no rim light. With every source off, the picture is black.
- **Must.** The eye adapts as an eye does: quickly toward bright, slowly toward dark. It cannot see stars beside a sunlit surface (technical design 03, section 8). The ear adapts too: a loud sound masks quiet ones, and they return slowly.
- **Must.** Settings fit the device and never the world. Screen brightness, contrast, the reduced flash limit, the width of the loudness window and the volume belong to the player's equipment. None of them changes what happened, when it happened or what an instrument reads (technical design 08).
- **Must.** Instruments are legible whatever the world is doing. A working, lit instrument is drawn inside the range a person can read, in a bright cabin at noon and in a dark one at night. Section 5 says what else legibility must survive.
- **Must not** grade the picture toward a mood. No tint for danger, no desaturation for loss, no vignette for tension. White balance is one stated choice per kind of place, and the art direction fixes it.

## 4. Name the driver

**Must.** Every visible or audible thing in the world names the simulated quantity that drives it. If it cannot, it is cut.

| What you see or hear | What drives it |
|---|---|
| The shape, color and brightness of a plume | The engine's state and the air around it |
| Frost, soot, scorching, dust, wear | Wall temperatures, burn history and the unit's own counters |
| The glow of reentry | The simulated heating of each zone of the vehicle |
| The loudness and pitch of an engine | Thrust, exhaust speed and nozzle size |
| The shake of a camera | The acceleration of whatever the camera stands on |
| A voice breaking up on the loop | The simulated signal |

Three rules come out of this.

- **Must.** Nothing is authored for one vehicle, one scene or one moment. If a signature moment needs something special, the rule that makes it must work everywhere it applies.
- **Must.** The same state gives the same picture and the same sound on every run, so a recorded flight can be drawn again exactly (technical design 01, ARC-05). Randomness is seeded from the state.
- **Should.** Measured data and physical light come before invented art. Where the game must invent, as for a distant body nobody has mapped, it says so on the instrument that shows it (GDD 9.5, 11.1).

## 5. Nothing is known one way only

The accessibility floor is a requirement on the systems that generate Consoles and callouts, not a mode added later (GDD 8.7).

- **Must.** No flight-critical fact reaches the player by sound alone, by color alone or by motion alone. Every callout is text before it is voice. The predicted trace, the live trace and the band differ in line and pattern as well as in color.
- **Must.** The player is never required to read the world picture to fly. Everything needed to complete a flight is on instruments, because instruments are what the accessibility floor can guarantee. The picture is there to be believed and enjoyed, and the careful eye may learn from it.
- **Must.** Text can be scaled and every layout holds at every size. Reduced motion and reduced flash change how a moment is presented and never whether it happens or when.

## 6. Dry, earnest, warm

The design's tone is earnest, dry and warm, with no exclamation marks, superlatives or jokes (GDD 9.2). That is a rule for pictures and sounds as much as for words.

- **Must not** celebrate. No fanfare, no confetti, no slow motion, no score, no "mission complete" banner. When a first flight works, the flight controller says "Good test", and the Record gains a page.
- **Must not** dramatize failure. No red wash, no alarm that the vehicle does not carry, no sad music. A loss is reported plainly on the loop and in the Record, and no injury or death is shown (GDD 9.4).
- **Must.** People are present as names, call signs, voices and records, never as faces (GDD 9.4). Affection comes from what the player knows about a person or a machine, and the direction's job is to keep that knowledge within reach: a serial number that can be read, a suit that can be recognized, a voice that can be told from another.
- **Must.** The camera and the microphone stand where the player is, and the game never takes them away to show an event (GDD 9.5). There are no cutscenes.
- **Must.** Music is sparse. It stays out while engines run and at Commit Gates, and it never knows anything an instrument has not shown (GDD 9.6).
- **Must not** use a real nation, flag, agency, company, program or living person, in a picture, a marking, a patch or a voice (GDD 9.7).

Restraint is not coldness. The warmth is in the hardware looking as used as its record says, in a controller's voice the player has heard for forty hours, and in the Chronicle's one dry line about a probe that "has asked for nothing since launch" (GDD 9.2, 9.3).

## 7. One grammar: the Line

The game's central act is to predict, commit and find out, and its central picture is the Line: a predicted trace with its band, and the live trace drawn beside it (GDD 5.3).

- **Must.** The three marks look the same everywhere: on a Console gauge, on the trajectory in the Pull-Back, on a date in the Manifest and on a plot in the Record. The interface direction fixes them once.
- **Must.** Every shown quantity carries its status where it is shown: whether it is measured, estimated or planned, how old it is, and whether the thing behind it has flown, been tested, been studied or is speculative.
- **Must not** show a chance of success, a reliability percentage or a score (GDD 5.6).
- **Must.** No place outside the four exists, in picture or in sound. The Bench, the Console, the Manifest and the Record are joined by the Pull-Back, and there is no loading screen, menu world or map mode between them (GDD 2.5).

## 8. What may give way

The game must run at 30 frames a second at 1080p on the Minimum machines (technical design 08). When the budget is short, quality gives way in an order that each document states for its subject. The principle is the same everywhere.

- **May give way:** resolution, the number of steps through a volume, particle counts, the softness of shadows, the sharpness of a console's atlas, the detail of things far away.
- **Must not give way:** what happens, when it happens, what an instrument reads, whether light and sound come from their true sources, the delay of sound, captions, and whether the ground under a landing leg is right.

A cheaper picture of the truth is acceptable. A better-looking picture of something else is not.

## 9. How direction is checked

The design separates three kinds of evidence and forbids confusing them (GDD 10.3). The direction uses them like this.

| Evidence | Who | What it settles here |
|---|---|---|
| Correctness | Agents | That the picture and sound agree with the simulation, that budgets hold, that every instrument can be read and reached at every text size and on every input device, and that every rule above with a number is met |
| Feel | The executive producer | Whether a subject is good, judged beside its reference set, and whether a moment on the feel list is worth doing again |
| Teaching | Newcomers | Whether a first-time player can read a Console and find the next thing to do |

- **Must.** Every check states a quantity, an expected value, a tolerance, a unit, the source of the expected value and where the check runs, so that it can enter the conformance register (technical design 07). A table of checks may name the source once for all its rows. A rule that cannot be written that way is a matter of feel, and the document says so.
- **Must.** Numbers come first. Where a moment has a physical measure, agents meet it before the executive producer is asked to look (GDD 10.4).
- **Must.** Each subject has a reference set, fixed before the subject is built by someone who is not building it, with what each item is for and what must not be copied from it. The sets and their rules are in [`reference/`](reference/README.md).
- **Must.** A generated subject is reviewed on designs picked at random as well as on the showpieces (GDD 9.5).
- **Must.** Every feature a direction document adds answers the design's six decision tests (GDD 2.6): which noun, where the prediction, Commit, finding out and hand-over are, which of the four places, whether an agent can do it headlessly, whether it is Help that changes only the work, and what it costs in feel-review time.

## 10. Open points

| Point | Owner |
|---|---|
| How a mechanical instrument is read when its lighting has no power. The world would show it dark, and section 3 promises that working, lit instruments are legible | Interface direction proposes, game design agrees |
| White balance for each kind of place | Art direction, at the first review |
