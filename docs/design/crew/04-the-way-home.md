# 04 The way home

Every crewed flight shows one row: how the people aboard come home from here. The campaign asks for it from the first crewed flight on, so that nobody meets it for the first time at 120 astronomical units (CAM 1.9). The interface direction says how it stands on the screen (its section 5, IFC-23). This document says what it means, how it is found and what it says.

## 4.1 The rule

- **"A way home exists" is a limit that every Commit Gate of a crewed flight carries,** without the player's doing. When there is none, its row reads no go, and so does the gate.
- **A crew may go without a way home, but only by the player's own act:** a changed limit in the text or a go past the limit, on a Commit of their own (GDD 5.7). The Record names it as an override: "No way home when they left."
- **The program never does it.** No waiver covers it, and no delegated flight goes past such a gate (GDD 5.11, CAM 1.9).
- **Why it isn't forbidden.** GDD 2 leaves every decision about risk with the player, and a rescue, a second ship that is already on its way or a crew that stays for good are plans too. What the game owes them is that nobody finds out afterward.

This settles the campaign's proposal of CAM 1.9 as it stands there.

## 4.2 What counts

**Home** is any Site that can keep these people until its next delivery (CAM 1.9). In release 1 that is the Earth, by way of the recovery ship.

**A return** is a flight plan from the state of this moment to a home: which texts run, when they begin, and where they come down.

**It counts as a way home** if in the worst case (the edge of the band that has 99 of 100, BEN 1.6) all of these hold:

| Quantity | Holds if | From |
|---|---|---|
| Propellant | What the burns of the return need is there, for each thing that burns | `left` lines of the Margin Sheet |
| What the cabin uses up | Oxygen, the canisters against carbon dioxide, water, food and electricity last until the splashdown | BEN 10.6 |
| The load and the landing | `crew-load` and `landing` are inside their limits | BEN 7.6, CRW-M12 |
| The shield | Its lines are inside their limits for this entry | BEN 9.4 |
| Dose | The return takes nobody past what is left of their budget, or past the limit that the player has set for this flight | 3.1, 3.2 |
| Wear | Every part that has to work once more has that much left | BEN 10.1 |
| Working parts | No part that the return needs is known to have failed | The readings |
| The ship | It reaches the splashdown within 24 hours (F) | Sites |

**The ship** makes 15 knots, so 24 hours are about 650 km around its place (Sites). In orbit most passes come down somewhere else. So the way home there is the next pass that comes down in reach of a ship, and the question is whether the cabin lasts that long. With one ship and an orbit at 220 km that is 19 hours at most, with two 13, with three under 10 (Sites worked it out). A player who gives the capsule stores for half a day and has one ship will therefore meet a "none" on the planner, before anybody is aboard.

**During the climb and the count** the return is the text's own way out from this moment (PAC 8.8): the tower, the separation, or getting out of the capsule on the pad.

## 4.3 Which one is shown

1. **The plan's own return,** if it counts.
2. **Otherwise the earliest one that counts.** Tried are the text for the return of this vehicle with a start at each moment at which it could begin, in steps of a minute, from now until the first clock of the cabin runs out. The texts of the plan, those of the player for this vehicle, and those supplied with the game are tried in that order at each moment.
3. **Otherwise "none",** with what closes it (4.5).

- **It is worked out** on the planner whenever the plan changes, at each gate, when a reading leaves its band, when a part is seen to fail, and once every ten minutes of a flight in between (F).
- **It uses what the agency believes** and never the truth. A leak that nobody has seen doesn't show.

## 4.4 The words of the row

| Case | Words |
|---|---|
| Home is the sea, one ship is in reach | "Way home: splashdown 14:32 to 14:41. Recovery ship inside the band." |
| The band reaches out of the ship's | "Way home: splashdown 14:32 to 14:41. The ship is there 6 h later." |
| It isn't the plan's own return | The same, and: "Not as planned: {text}, start at 13:05." |
| It is on another day | The date stands before the time: "Way home: splashdown 13 June, 08:10 to 08:20. Recovery ship inside the band." |
| On the pad | "Way home: out of the hatch, before the go." After the go: "Way home: the escape tower. Splashdown 2 km off the coast." |
| Home is a Site (release 2 on) | "Way home: {Site}, 4 to 6 March 1974." |

**Under it stand the lines that limit it,** the one with the least room first, at most four: "Oxygen ends 9 h after the splashdown." "Retro motors: 1 of 3 to spare." "Dose: 14 of 600 mSv." The planner shows all of them, the row on a gate the first two, and one action the rest. The figures are those of the Margin Sheet, to the digit.

"Inside the band" means that the ship reaches every place of the band within 24 hours. These are the final words that IFC's section 5 asks for.

## 4.5 "None"

"Way home: none." and one sentence on what closes it. If several do, the one that would close it first in time.

| What closes it | Sentence |
|---|---|
| Propellant | "The burn home needs {speed}, and {speed} are left at worst." |
| A clock of the cabin | "The {oxygen} ends at {time}, and the next splashdown near a ship is at {time}." |
| The load or the landing | "Every return from here is harder than a person can take: {load}, and the limit is {load}." |
| The shield | "The shield holds {quantity} of this entry, and it needs {quantity}." |
| Dose | "Every return brings {Name} {dose}, and {dose} are left." |
| Wear | "The {part} is good for {quantity} more, and the return needs {quantity}." |
| A part that has failed | "The return needs the {part}, and it has failed." |
| The ship | "No ship can reach a splashdown within 24 h." |
| The vehicle stands on a world and can't leave it | "The liftoff needs the engine that the vehicle stands on, and an engine that has touched the ground is unsafe to restart." |
| It won't stay upright | "The vehicle is not predicted to stay standing on this ground." |
| There is no text for it | "No Procedure of this vehicle comes home from here." |

**At the gate** the player's go is under its guard, and beside it stands: "No way home exists. Going is your override, and the Record will name it."

**When it happens in flight,** when the row turns to "none" between two gates, an alert comes at once and stops the clock like a failure: "{Call sign} has no way home: {the sentence}." It comes once. If the row turns back, a line says so: "{Call sign} has a way home again: splashdown {time}." What the player does then is the game: another place to come down, less electricity, a rescue, or waiting for a ship to move.
