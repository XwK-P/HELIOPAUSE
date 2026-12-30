# 6. Hints

A hint is a question on the radio loop. It comes when an instrument shows that something the player does by hand goes another way than they may have meant. If they do nothing, a mark follows, and then the Copilot's offer to do it (GDD 8.3). It is Help like any other: it moves nothing without a yes, and a flight with hints is worth as much as one without.

The Stand has none. Its loop has one speaker, and Gate 1 has to know that nobody asked (3.1). They begin with the Seat, in its flight and in the rehearsal of it.

## 6.1 A hint, a step, a caution

| | A step (2, 5) | A hint | A caution (PAC 4.5) |
|---|---|---|---|
| **When** | The next thing to do, whether anything is off or not | Something in the player's hand drifts, before it is a limit | A reading has passed a limit |
| **What it is** | One line that says what and why | A question, then a mark, then an offer | A lit word and a sound |
| **Who says it** | Nobody. It is text in the frame | A position on the loop, the one whose part it is about (PAC 10.1) | The instrument, and in flight that position |
| **How often** | Until it has been done once in a lifetime | Each time, but twice in a flight at most | Always |
| **Switched off** | In one act, "Hide steps" | In one act, "No hints" | Never |

- **"No hints"** stands beside a hint while it is there, and in the settings. "Hints again" brings them back. They are on at first, for everybody.
- **Hiding the steps doesn't silence the hints,** and the other way round. Each Help is set on its own (GDD 8.1).

## 6.2 The three levels

| Level | What the player gets | How it ends |
|---|---|---|
| **The question** | One short call by a position. It names what an instrument shows, and asks what the player makes of it. It never names the answer | The player acts, or `when` is over |
| **The cue** | The bracket stands around the thing that answers the question, and the call is seen in the caption row again. While it stands there, a guided step has its line but no bracket | The same |
| **The offer** | In the caption row, not on the loop: "Copilot: I can turn the shield ahead and hold it. {accept}" | The player accepts, acts, or `when` is over |

- **To accept is one action,** bound to a key or button like any other, and it is the hand-over of PAC 9.6: the Copilot has these axes until the player takes them back. For a verb it does it once. So a demonstration is nothing that the player couldn't have asked for at any time.
- **An offer needs the captions,** because it is only text. While they are off, the hint stays at its cue: the question is heard, the bracket stands, and "accept" does nothing. Otherwise one key would hand over an axis for an offer that nobody has read. With the captions on again the offer comes.
- **Acting means** any order of the player to the control or the axis that the hint is about. It stops the hint at once, whatever the act was. A hint isn't right and the player isn't wrong.
- **If the thing is still so 15 s after the first act since the last level,** the next level comes, without the question being asked again. Further acts move nothing, so somebody who flies all the time gets the next level too.
- **The seconds between the levels** are in the table. They count on the player's own clock and not on that of the campaign, because they are time to read and think. So a slow clock gives more of the flight to each, and a pause gives any amount.

## 6.3 The rule

A hint begins when every fact in its `when` has held for `held` seconds without a break, and nothing of this list stands against it:

1. **Hints are off,** or the Checkride that they belong to is passed (8.6).
2. **No radio link.** The question comes from the ground. In a blackout or below the horizon nobody asks, and there is no cue and no offer either, because the ground doesn't know (GDD 8.3). On the pad the wire is the link.
3. **An ending runs, a warning is lit,** or a gate in flight waits for an answer.
4. **The clock runs at more than 10x.**
5. **It has begun twice in this flight,** or its offer was taken in this flight, or any hint, this one too, ended less than 20 s ago. The figures in this list are first figures.

**If one of 1 to 4 begins while a hint is running, the hint ends,** at whatever level it stands, and 5 decides whether it may come again.

If the loop is speaking, the question waits until it has been free for one second. If `when` is over by then, it isn't asked at all. With two hints at once the first in the table goes. In the order of PAC 10.2 a hint is the last of all calls.

- **Only what is in the player's hand gets a hint.** Every row but `row` has a fact for that, or one that begins only when the thing is in the hand. What the Copilot or the Procedure flies badly is a caution and not the player's business.
- **A position asks about what it can see.** On the ground these are the ground's readings, as old as they are there. So far from Earth a hint comes late by the light time. Past a round trip of three seconds, where calls turn into letters (audio direction, 5.3), it is only its question, with its age. A mark or an offer about something that old would help nobody.
- **Nothing breaks the quiet** of a flight that goes well. If nothing is in the hand, no hint comes above the air.
- **The core never hears of a hint.** An accepted offer reaches it as the command of the hand-over, like one by hand.

## 6.4 The hints of the first flight

The first part of `packs/base/text/help/hints.toml`, to the letter. These facts add to 5.3. All hold only while a vehicle flies, but for `row-waits`.

| Fact | Holds while | Known from |
|---|---|---|
| `across-the-air` | the dynamic pressure, times the angle between the nose and where the run wants it, is over three fifths of what the hull is built for (`wind_allowance`, BEN 7.4), and the dynamic pressure is over 5 kPa. And the air comes from farther off the nose than it would if the nose were there. So no hint comes for the wind of the day, nor for a nose that is turned into it | the run, the readings |
| `path-off` | an engine of the climb burns, and the highest point of the Line ahead, as it stands now (PAC 9.8), is outside the band that it had at the go. The Line flies the rest of the text from where the vehicle is, so this isn't the height of a coast from here | the readings, the prediction |
| `turning-on` | the vehicle turns more than 2° a second faster than anybody asks for, and the stick has been in the middle for 2 s | the readings, the stick |
| `gas-going` | the level of the jets is under 0.5, and the air hasn't come back | the readings |
| `off-the-mark` | an angle in the player's hand is more than 10° from where the run wants it, and no closer than 2 s ago | the run, the readings |
| `drogue-late`, `main-late` | that verb is in the player's hand, the parachute is packed, and the capsule has fallen 0.3 km past where the text would have opened it | the run, the readings |
| `row-waits` | the go gate has read no go because of one and the same row since it opened, or for 20 s, and `in-the-way` doesn't hold | the gate |

```toml
# The hints of the first flight, in the order in which they are tried.

[[hint]]
id = "airflow"
when = ["axis-mine", "climbing", "across-the-air"]
held = 1
who = "GUIDANCE"
asks = "The air comes from {side}. Where does your nose point?"
cue = "gauge.attitude"
offers = "I can turn the nose back into the air. {accept}"
gives = ["pitch", "yaw"]
after = [3, 3]

[[hint]]
id = "drogue"
when = ["drogue-late"]
held = 1
who = "RECOVERY"
asks = "You have the drogue. What does the height say?"
cue = "control.chutes.drogue"
offers = "I can open the drogue now. {accept}"
does = "chutes.drogue"
after = [3, 3]

[[hint]]
id = "main"
when = ["main-late"]
held = 1
who = "RECOVERY"
asks = "You have the main parachute. How far is the water?"
cue = "control.chutes.main"
offers = "I can open the main parachute now. {accept}"
does = "chutes.main"
after = [3, 3]

[[hint]]
id = "shield"
when = ["axis-mine", "air-near", "off-the-mark"]
held = 5
who = "GUIDANCE"
asks = "The air is coming back. Where does your heat shield point?"
cue = "gauge.attitude"
offers = "I can turn the shield ahead and hold it there. {accept}"
gives = ["pitch", "yaw", "roll"]
after = [8, 8]

[[hint]]
id = "path"
when = ["axis-mine", "climbing", "path-off"]
held = 5
who = "GUIDANCE"
asks = "Your high point goes to {high}, the plan to {peak}. Where does the Line point?"
cue = "gauge.attitude"
offers = "I can bring the nose back to the Line. {accept}"
gives = ["pitch"]
after = [10, 10]

[[hint]]
id = "turning"
when = ["axis-mine", "above-air", "turning-on"]
held = 3
who = "GUIDANCE"
asks = "You let go, and you are still turning. What would stop you out here?"
cue = "control.guidance.stick_law"
offers = "I can stop the turn and put you on the mark. {accept}"
gives = ["pitch", "yaw", "roll"]
after = [10, 10]

[[hint]]
id = "gas"
when = ["axis-mine", "above-air", "gas-going"]
held = 1
who = "GUIDANCE"
asks = "Half the gas of your jets is gone. What do you still need it for?"
cue = "gauge.jets.level"
offers = "I can hold you on the mark with short pushes. {accept}"
gives = ["pitch", "yaw", "roll"]
after = [10, 10]

[[hint]]
id = "row"
when = ["row-waits"]
held = 20
who = "{position}"
asks = "{row} is no go. What does that row wait for?"
cue = "gate.row"
after = [20]
```

| Key | Means |
|---|---|
| `id` | Its name in the log and in 8.6. A step may have the same one |
| `when`, `held` | 6.3 |
| `who` | The position that asks. `{position}` is that of the row (PAC 10.1) |
| `asks` | The question. The names in braces are figures that an instrument shows |
| `cue` | What the bracket stands around, by a name of 4.3 or 5.5. `gate.row` is the row in question |
| `offers` | What the Copilot says. `{accept}` is the key or button of that action |
| `gives` | The axes that it gets by the yes. An axis that it has already stays with it |
| `does` | The verb that it does once by the yes |
| `after` | The seconds from the question to the cue, and from the cue to the offer. With one figure there is no offer |

`{side}` is the side from which the air comes, as the nose sees it: "above", "below", "the left" or "the right", by the larger of the two parts of the airflow angle (4.7). A part counts only if it would be smaller with the nose where the run wants it, so the hint never names the side of a wind. `{high}` is the highest point of the Line ahead and `{peak}` that of the plan, in whole kilometers. `{row}` is the name of the row as the gate's panel has it, such as "Alcohol level" (PAC 3.3). For a row that is a whole sentence it is "One row".

## 6.5 Hint by hint

| Hint | What has usually happened | What the question leads to | What if nobody acts |
|---|---|---|---|
| `airflow` | The player flies pitch in the climb and lags behind the Line | The nose follows the path and not the horizon | The hint comes from 1,800 Pa rad on. At 3,000 the caution lights, at 3,750 the rule ends the climb (PAC 8.4). In the thickest air that is 2.9°, 4.8° and 6.0°. So this hint is the fastest, and there even its offer can come too late |
| `drogue`, `main` | They took the verb, by its guard or its cell, and forgot it | Whoever takes a job has it | For the drogue nothing lights, because nobody gave the order. For the main parachute a warning does, about half a kilometer deeper (PAC 9.9). The steps panel says that the order was dropped (PAC 9.6) |
| `shield` | They have flown pitch above the air and look out of the window | The shield, and not the nose, meets the air | The capsule swings when the air comes. The air may turn it by itself, and it may not |
| `path` | They held the nose too high or too low for some time | A leaning path trades height for distance | The Call misses, and nothing else |
| `turning` | The stick stands on `direct` | Nothing brakes a turn where there is no air. The other laws of the stick do it for you | The gas goes, and the caution of the turn rate lights |
| `gas` | They played with the stick, which is what it is there for | Gas is needed once more, for the shield | At 0.3 the caution lights |
| `row` | The wind, or a tank that isn't full yet | A gate waits for something that can be named | The gate runs its two hours out |

- **The figures put the question before the caution** wherever things go slowly. If they go fast the caution is first, and the hint goes on beside it: it asks for a reason and the caution gives none. Only a warning stops it (6.3).
- **No hint for the gates in flight,** because the voices call them and the step `gate-ahead` has explained them (5.4). And none for what the Copilot does.
- **A hint isn't logged as a fault.** In the Record the captions of the loop stand as they were (audio direction, 5.4), and a yes stands there as a hand-over.

**What a session writes down** (3.3): `hint-asked`, `hint-shown` and `hint-offered`, each with its id, `hint-acted` when the player acts on one, and `offer-taken`. The last two are acts.

## 6.6 The hints on the way to orbit and home

The second part of the same file. The facts are those of the path in 8.2. The figures in them are first figures until the Procedure of that ascent is written, and the sentences hold for any launcher.

| Fact | Holds while |
|---|---|
| `high-only` | the engine burns, the lowest point of the path is under the ground, and its highest point is over the band that the plan gives it for this moment. In a good ascent the high point is far up long before the low point moves, so its height alone says nothing |
| `push-due` | the vehicle coasts, the axis "Engine" is the player's, the moment at which the plan lights the last stage was 2 s ago or more, and that stage hasn't been lit yet in this flight |
| `enough` | the axis "Engine" is the player's, it burns, the lowest point of the path is above 140 km, and for half a second the speed has been past the one at which the plan stops the engine |
| `burn-off` | within 60 s of the burn that leads home, the nose is more than 10° from where that burn wants it |
| `not-home` | that burn has ended, the player had the engine or an angle during it, and the lowest point of the path is still above 80 km |
| `quiet-soon` | the blackout is predicted to begin within 60 s |

```toml
# The hints on the way to orbit and home. They join the list of the first flight.

[[hint]]
id = "low-point"
when = ["axis-mine", "to-orbit", "high-only"]
held = 3
who = "GUIDANCE"
asks = "Your high point is climbing. What is your low point doing?"
cue = "path.in-air"
offers = "I can bring the nose down toward the horizon. {accept}"
gives = ["pitch"]
after = [8, 8]

[[hint]]
id = "push"
when = ["push-due"]
held = 1
who = "PROPULSION"
asks = "You are near the top of your path. What does a push here lift?"
cue = "path.burn"
offers = "I can light the stage. {accept}"
gives = ["engine"]
after = [4, 4]

[[hint]]
id = "enough"
when = ["enough"]
held = 0
who = "PROPULSION"
asks = "Your low point has left the air. What does the engine still do for you?"
cue = "control.engine.shutdown"
offers = "I can stop the engine. {accept}"
gives = ["engine"]
after = [1, 1]

[[hint]]
id = "way-home"
when = ["axis-mine", "burn-off"]
held = 5
who = "GUIDANCE"
asks = "The burn for home is close. Which way do you have to push to come down?"
cue = "gauge.attitude"
offers = "I can turn you against your path. {accept}"
gives = ["pitch", "yaw", "roll"]
after = [8, 8]

[[hint]]
id = "not-home"
when = ["not-home"]
held = 5
who = "GUIDANCE"
asks = "Your low point is at {low}. Does the air reach that high?"
cue = "path.in-air"
after = [10]

[[hint]]
id = "quiet"
when = ["axis-mine", "quiet-soon", "off-the-mark"]
held = 5
who = "GUIDANCE"
asks = "We lose you in a minute. Which way will you point until we hear you again?"
cue = "gauge.attitude"
offers = "I can hold the shield ahead until then. {accept}"
gives = ["pitch", "yaw", "roll"]
after = [8, 8]
```

- **`path.in-air`** is the cue of GDD 8.3: the part of the path that lies inside the air, drawn heavier on the Pull-Back, with "in the air" beside it. If the player is at the panel, the bracket stands around the reading of the low point, and "Step out" shows the rest.
- **`{low}`** is the height of the lowest point of the path, in whole kilometers.
- **`path.burn`** is the arrow of the next burn on the path (interface direction, 7.2).
- **`enough` hurries,** as `airflow` does. Each second too long lifts the far side by some 130 km at four times the weight. The hint can't save the first of them. The slow clock can, because its levels count on the player's clock.
- **`shield`, `turning` and `gas`** come on this flight too, as they stand in 6.4.
- **Landing and docking** get hints of their own with their paths (8.4, 8.5).

## 6.7 The words

- **Every question ends with a question mark** and has at most two sentences. The first says what an instrument shows, the second asks. The answer can be seen from where the player sits.
- **No question has a word of rule 3 in 3.1,** none names what to press, and none hurries: no "now", no "quickly", no "careful". An offer may say "now".
- **It fits two rows of captions** with the name of the position before it, at every window and text size (TCH-15).
- **No name that a player typed is in one,** because a voice has to say it.
- **When a question is spoken,** the voice is that of the position, no other than for its calls. It isn't a teacher.
