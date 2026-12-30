# 05 When someone is hurt or dies

The game design document fixes the frame: a loss is reported on the loop and in the Record, no injury and no death is shown, and the text states the facts plainly and attempts no humor (GDD 7.6, 9.2, 9.4). This document fills it.

## 5.1 The words

**Machines are lost. People die.** The game says "died" of a person and never "lost", "gone", "fallen" or "passed away". It says "hurt" and names no part of the body. It says who, by name, and never a number of people.

- **No comfort and no verdict.** No sentence says that it was quick, that somebody was brave, that it was worth it or whose fault it was.
- **Only what is known** (5.2). Where something isn't known, the sentence says that.
- **Nobody comes back** except by the player's own way back to a gate (GDD 5.9), and the game says plainly what that does (5.5).

| Never said in a text about people | Said instead |
|---|---|
| lost, gone, fallen, passed away, perished, casualty, fatality, victim, souls, body, remains | "died", or the name |
| tragic, tragedy, unfortunately, sadly, sacrifice, hero, brave | nothing |
| he, she, his, her | the name, or "they" |
| "Good test.", "anomaly", "mishap" after somebody was hurt or died | what happened |

## 5.2 What the agency knows

The simulation knows at every moment how each person is. The game shows only what somebody has seen, like every event (REC 3.2). For a person aboard, the agency has one of four things to say:

| State | From when on | Until |
|---|---|---|
| **Well** | The liftoff. Then whenever they speak | Something else is known |
| **Hurt**, **ill** | They say so, somebody beside them says so, or RECOVERY is with them | They can fly again (5.7) |
| **Doesn't answer** | The third question of 5.4 has had no answer | They speak, or one of the lines below holds |
| **Died** | One of the four ways below | – |

**A death is known** as soon as one of these holds, and not before:

1. **Somebody beside them** says it.
2. **The cabin was seen to be destroyed** around them: a breakup, an explosion, or a blow of more than 3.6 on the scale of CRW-M12. Beyond 2.5 the typical person doesn't live, and 3.6 is that for somebody who stands three spreads more. Seen means by a reading, the tracking station, a camera or the ship. After a weaker blow the agency waits for RECOVERY.
3. **RECOVERY** is with them.
4. **Nobody could be alive.** They don't answer, and the late edge of the last clock of their air has passed (BEN 10.6) in a cabin that nobody can have left.

- **Until then nothing gives it away.** A cabin in which somebody has fainted and one in which somebody has died look the same: on the Console, in the list, in the words, in the steps of the clock. PPL-05 tests this with pairs of flights.
- **A person who is awake sees themself.** If the player is in their seat, there is nothing to report.
- **When a death is learned late,** the date of the death is the one that is known: the moment of the breakup, the last sign of life, or "by 13 June" for the fourth way.

## 5.3 When the seat ends

**A seat needs somebody in it who can act.** In the first frame in which the person through whom the player acts can't (unconscious, collapsed, or past the emergency curve of CRW-M12, or dead), the player isn't there any more.

- **The picture goes to the Console of that flight on the ground,** in that frame, without a fade and without a movement of the camera. There is no way to move along, because the eye was that person's. It is the one cut that the direction allows.
- **The sound of the cabin ends with it.** The room of the Console is there, and the ear starts fresh.
- **One line stands in the frame:** "Bishop can't act. You are at the Console." It is the same line, whatever has happened to them.
- **What the player held is given back** to the flight's own text, as when a player leaves (technical design 05, section 7). The flight goes on by its texts. An abort can still be given from the ground, as far as the link reaches.
- **The Console is late by the light,** as always. At the Moon it shows for 1.3 seconds, and at Mars for minutes, a flight on which nothing has happened yet, and it may play a last call from the cabin. That is meant, and it isn't to be mended: the player was there, and the ground doesn't know yet.
- **The seat can be taken again** as soon as the person can act. They say so themselves: "Bishop here." Until then the control "Take the Seat" says "Bishop can't act." With more people aboard, the seats of the others are open all the time.
- **High load narrows the view first,** and then darkens it (CRW-M12). Whoever faints that way sees the dark before the cut.
- **What happened isn't shown anywhere.** No replay, no recording from the cabin and no outside camera shows the time from that frame on inside the cabin. From outside the machine is drawn as it is.

## 5.4 What is said on the loop

These lines join those of PAC 4.9 and 10.2. The order between calls and the rules for the link stay as they are there.

| When | Who | Line |
|---|---|---|
| A line is due from a person aboard, the link is open, and it hasn't come after 5 s. Also 5 s after a warning of the cabin has lit, after `crew-load` was read past its limit and has fallen under 1.5 g, and after a link is back that was gone for more than 10 s | HOME, or CONTROL if nobody is HOME | "Bishop, do you hear us?" |
| No answer after 10 s and the time that light needs both ways | The same | The same, and then a third time |
| No answer to the third | The same | "Bishop does not answer." |
| They can hear and speak | The person | "Bishop here." |
| They are hurt or ill so that they can't work (severity 2 or 5) | The person | "Bishop here. I am hurt." or "I am ill." |
| After an answer | HOME, or CONTROL | "Bishop, we hear you." |
| The cabin was seen to be destroyed | CONTROL | "The capsule broke up." or "The capsule exploded." or "The capsule hit the sea at 61 meters per second.", by the event. Then for each person aboard "Bishop died." |
| Somebody dies beside another | The other | "Bishop died." |
| The fourth way of 5.2 | CONTROL | "The air in the capsule ended at 19:00. Bishop died." |
| RECOVERY is there | RECOVERY | "We are with Bishop." Then for each "Bishop is well.", "Bishop is hurt." or "Bishop died." |

- **The question comes again** each time a link comes back, and once an hour as long as somebody doesn't answer (F).
- **After "died" the loop is silent for a minute** (F). No position speaks a step or an event. Aborts, warnings and what others aboard say are spoken. Everything else is a caption.
- **"Good test." isn't said** of that flight again, nor of any flight on which somebody was hurt (PAC 4.9).
- **The voice doesn't change.** It is the voice that says everything else, at the same pace, and that is where the weight comes from (audio direction 5.2).
- **No music** until the player has chosen on the panel (5.5), and then not before the next place that would have it anyway.

## 5.5 The panel afterward

The panel of REC 1.2 comes when the flight has ended. If others are still aboard, they come first: the clock stops as for a failure, an alert says "Bishop died.", and the panel can be opened from it but doesn't open by itself.

After a death the panel has these parts and no others:

| Part | Words |
|---|---|
| Who | One line for each: "Adaeze Okafor died on 12 June 1960 at 14:09, 41 km above the Atlantic Ocean." The full name first, then date, time and place. "By 13 June" if only that is known |
| Of what | One sentence of the table below |
| The others | One line for each person aboard who lives: "{Name} is well." "{Name} is hurt." |
| The free part | As in REC 4.1: "Capsule number 2, main parachute. 14 min 2 s after the liftoff." It says which part and when, and not why |
| Two controls | **Keep it** and **Go back.** Neither has the focus. The clock holds until the player has chosen |

**The Call isn't on it.** It stands on the page of the flight, and nobody has to read it now. Nor are what is left on hand, how long the ground will take, or what was past its limit at the gate. The last of these is the first thing on the page of the Inquiry (5.8), after the result is kept, when it can be read without paying for it (REC 4.1).

**What each choice does** stands beside it in full, in the frame of REC 1.2:

| Choice | Words |
|---|---|
| Keep it | "The Record keeps this flight and every reading of it, and that {Name} died. An Inquiry opens, and no crew flies on this block until it closes. This flight can't be undone afterward." |
| Go back | "The campaign returns to {gate}, {date and time}. {Name} is aboard {vehicle}, and nothing of this flight has happened. Nothing about them or the vehicle is drawn anew." Then the lines of REC 1.2 on what else is undone |

If the gate lies before the boarding, the words are "{Name} is on the ground". With Permanence on there is only "Keep it" (GDD 8.1).

**Of what a person died** is said by the first cause of the event 30 `died` that somebody has seen (REC 3.5). The first row that fits is taken:

| The cause that was seen (REC 3.4) | Sentence |
|---|---|
| `contact/struck` | "The capsule hit {the sea, the ground or the world} at {speed}." |
| `breakup` | "The capsule broke up." |
| `leak-or-fire/exploded` | "The {unit} exploded." |
| `leak-or-fire/burns` in the cabin, or `cabin-air` with carbon monoxide | "There was a fire in the cabin." |
| `cabin-pressure/fell` | "The cabin lost its air." |
| `cabin-air/passed`, `carbon-dioxide` | "There was too much carbon dioxide in the air." |
| `cabin-air/passed`, `oxygen-share`, or `ran-out/dry` of oxygen | "The oxygen ran out." |
| `ran-out/dry` of water | "The water ran out." |
| `temperature-limit/above`, `/below` in the cabin | "The cabin was too hot to live in." "The cabin was too cold to live in." |
| `crew-limit/passed`, `dose` | "The dose of radiation was more than a person can live through." |
| `crew-load` past the emergency curve | "The load was more than a person can live through." |
| `health/fell-ill` | "They were ill, and it could not be treated aboard." |
| None was seen | "What they died of isn't known." |

## 5.6 What stands in the Record

**The Chronicle** has one line for each person, with the full name, first of its day, and never put together with others (REC 10.7). It is one of these:

| When | Line |
|---|---|
| The vehicle or the capsule was lost, on the pad too | "{Name} died in the loss of {vehicle}." |
| It wasn't, and it was in flight or at sea | "{Name} died aboard {vehicle}." |
| It wasn't, and it stands on a world | "{Name} died aboard {vehicle}, on {world}." |
| They died later, of something that happened on that flight | "{Name} died of what happened aboard {vehicle} on {date}." |
| Only a last day is known | The same line with "by {date}" at its end |

**The page of the person** stays, with everything on it (1.7). "Now" says "Died on 12 June 1960, in the loss of {vehicle}." Their call sign, mark and voice aren't given to anyone else in this campaign.

**The page of the flight** has the trace as after every failure, and one part more: the record of loss of CRW-M20. It lists what would have changed the outcome, with the time until which each was still possible: "Until 14:07: give the abort. Bishop would have lived." It is worked out by the rule of the Last Good Moment (REC 4.7) and says what was possible, never what anybody should have done. If nothing would have changed it: "Nothing that could be done aboard or from the ground would have changed this."

**A later death** (radiation, 20 to 60 days after the dose, CRW-M17) belongs to the flight on which its cause happened, however late it comes. The entry of the flight changes from "hurt" to "died", the Chronicle has its line on the day of the death, and an Inquiry opens or takes it in.

**What has come true stays true.** "Recovered alive" is CAM 2.6's: the recovery's text has ended with that person in the care of a Site. If they die after that, a fact or a capstone that this flight has set isn't taken back (REC 10.3), and the line about the death stands above everything else of its day.

**No ceremony.** The game has no funeral, no flag, no minute of silence that the player has to sit through, no wall of names and no reward for looking at one. It has the page, the line and the player's note. If the player names a Site or a ship after somebody, that is theirs to do.

## 5.7 Hurt or ill

What happens to a body is the simulation's (CRW-M12, M17, M18). What it means for a career:

| Class (CRW-M12, M18) | Severity (REC 3.3) | On this flight | After it (F) |
|---|---|---|---|
| Minor | 1 | Works on | Can fly again after 14 days |
| Moderate | 2 | Can't do a crew's tasks for the rest of the flight. If they are awake, the player can still act through them | Can fly again after 30 days |
| Serious | 5 | The same | Doesn't fly any more (3.3) |
| Beyond | 6 | Died | |

- **"Lasts"** in REC 3.3 means longer than 30 days after the flight.
- **The days count from the recovery** and are shown as a date from the first day on. Nothing about them is drawn, and nobody has to be treated: it is no job and no choice.
- **The Chronicle** has a line for severity 2 and 5: "{Name} was hurt in {vehicle}, when {the event}." or "{Name} fell ill aboard {vehicle}." Space sickness has none.

## 5.8 The Inquiry

An Inquiry after a flight on which somebody was hurt with severity 5 or died is like any other (REC 5), with these differences.

**Its first page,** in place of the sentences of REC 5.7:

| Sentence | Template | When |
|---|---|---|
| 1. Who | "{Name} died in the loss of {vehicle} on {date}." or "{Name} was hurt aboard {vehicle} on {date}." One for each | always |
| 2. Of what | The sentence of the table in 5.5 | after a death |
| 3. What failed | "{Unit}, {part}: {the sentence of the mechanism, REC 3.8}" | always, as far as the trace goes |
| 4. Why | 3a to 3c of REC 5.7 | as there |
| 5. What the agency knew | "At the go the plan was past its limit in one line: {line}, {value} of {limit}." or "At the go every line was inside its limit." For an override: "The gate read no go, and it was passed." | always |
| 6. What was recorded | "{n} of {m} channels were recorded to the end." | always |

Sentence 5 is there after a death in every case, and in the same place, because it is the one that the player will ask. It states what stood on the screen and draws no conclusion.

**It takes time.**

| | Shortest time | Before it can close |
|---|---|---|
| After a death | 56 days from the day it opens | The job `inquiry` is done, and so is every inspection that was booked for this flight |
| After an injury of severity 5 | None | Every inspection that was booked for this flight is done |

- **Why 56 days.** It is the longest single part of an investigation in the simulation's list: 8 weeks for the wreckage (SIM 10). The board on the fire of Apollo 204 was set up on the day of the fire, [27 January 1967](https://www.nasa.gov/history/Apollo204/narr.html), and reported in early April, about ten weeks later (unconfirmed).
- **Who works on it.** A board of 10 people that exists only for this: 80 hours a day, 4,480 in all. The stand's crew and the fitters aren't taken from their work (Sites). So the agency goes on building and flying without a crew, and nothing but the grounding waits.
- **More can be learned** in that time by the player's own acts, as after any failure: a replica, a teardown, a sensor on the next unit. The replica takes 4 weeks of its own (SIM 10).
- **Closing is an act of its own** (REC 5.4), in one of its three ways: another design, another Procedure or plan, or a signature: "The cause is understood and accepted." or "The cause isn't known. We go on without it." The control says until when it has to wait: "The board works until 7 August."
- **The Chronicle** has the line of REC 10.2, kind 10, and no other.

## 5.9 What is grounded

**While such an Inquiry is open, the blocks that it covers are grounded for crews.** Which these are is the Record's rule (REC 5.3): the block of the unit that failed first, and every other block that has the same subsystem with the same values.

| What | Grounded? |
|---|---|
| A start with somebody aboard, with a part of a covered block | Yes. The starting Commit can't be made (2.4). There is no override, no waiver, and no Rule for it |
| A start that was Committed but hasn't lifted off | Yes. The program stops the count, as "Stop the test" does (PAC 4), and the entry is held |
| An entry of the Manifest with a crew | Held, with the reason |
| A new block in which that subsystem has other values | No. This is one way to go on before the Inquiry closes |
| A flight without a crew, a firing, a build | No. The player decides (GDD 7.6). The Commit has the line "Inquiry 3 is open on the escape motor of block 2." |
| Training, also with the covered block | No |
| A crew that is already up | No (5.10) |
| A Scenario, the Simulator, Free Flight | No (CAM 2.12) |

An Inquiry into an injury of severity 5 grounds in the same way. With severity 1 or 2 nobody is grounded.

## 5.10 A crew that is already flying a grounded block

They go on (GDD 7.6). What changes for them:

- **An alert,** at the moment at which the Inquiry opens, one for each such flight: "Juniper is flying block 2, which is grounded: the escape motor. Way home: splashdown 13 June, 08:10 to 08:20." It stops the clock.
- **From then on each Commit Gate of that flight stops the clock,** whatever the Watch Bill says (PAC 12.7). What a gate does when nobody answers isn't changed, because a rule of the ground may not hold up a gate that lets a crew come down.
- **Every way home stays open.** No text is refused, no part is switched off, and no landing is forbidden.
- **The gate shows it** as a row that can be passed: "Block 2: Inquiry 3 is open on its escape motor."
- **They don't have to come home at once.** The player decides that with the way home in view (4.4).

## 5.11 Outside a vehicle, from release 2 on

Release 1 has no work outside (7.3). The rule is made now, because the art direction needs it (its section 7).

- **The player's own person:** as in 5.3. In the first frame in which they can't act, the picture is at the nearest Console with a person at it: in the lander, in the ship, or on the Earth.
- **Somebody else, while a camera looks at them:** in the same frame the view goes to that Console too, and the outside cameras of this place aren't offered until the flight, or the work outside, has ended.
- **Their figure isn't drawn from that frame on,** from any camera, and the suit isn't either. Their mark on the instruments stays where the last reading was, and reads "no reading". This is an exception to the rule that the world is never shown wrong (direction, principles). It rests on GDD 9.4, which says that no injury and no death is shown.
- **A companion is still drawn,** at work. Their Procedure goes to its way back. If they stay to help, the text says so ("Juniper is with Bishop."), and the camera that would show it isn't offered.
- **The loop, the panel and the Record** are those of 5.4 to 5.8. The line of the Chronicle is "{Name} died outside {vehicle}, on {world}." or "…, in orbit around {world}."
