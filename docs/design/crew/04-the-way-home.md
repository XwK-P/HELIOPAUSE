# 04 The way home

Every crewed flight shows one row: how the people aboard come home from here. The campaign asks for it from the first crewed flight on, so that nobody meets it for the first time at 120 astronomical units (CAM 1.9). The interface direction says how it stands on the screen (its section 5, IFC-23). This document says what it means, how it is found and what it says.

## 4.1 The rule

- **"A way home exists" is a limit that every Commit Gate of a crewed flight carries,** without the player's doing. When there is none, its row reads no go, and so does the gate.
- **How it joins the gate.** The program adds it to the gate's `needs` as one more piece whenever somebody is aboard, so it becomes a row like any other (PAC 3.3). Its name is `way-home`, as a limit and as a piece of `needs`, and a text can name it to change it like any other gate limit (PAC 1.4). It is judged whenever the gate is judged: at a `gate auto` when `needs` is tried, and at the end of a gate's `within` when nobody has answered. So a gate that would go by itself doesn't while the row reads no go, and runs its `else` instead (PAC 8.8).
- **At the gates that lead home it is shown and doesn't count:** the burn out of orbit, and every gate after it. A no go there would keep the crew up, which 5.10 forbids. The row stands on the panel with its words, grey, and no row of a gate that brings people down ever reads no go for want of a way home.
- **A changed limit is a decision in the Record** (REC 3.4, type 44) and no override, like any limit a text sets. On a flight that the program starts or runs by itself the supplied limit holds, whatever the text says, so no delegated flight can go without a way home (GDD 5.11, CAM 1.9).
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
| The ship | A ship is at every place of the band when the capsule comes down, or reaches the last of them within 24 hours of the splashdown (F), sailing from where it is now | Sites |

**The ship** makes 15 knots, so in 24 hours it covers about 650 km (Sites), counted from where it stands now and not from the moment of the splashdown. In orbit most passes come down somewhere else. So the way home there is the next pass that comes down in reach of a ship, and the question is whether the cabin lasts that long. With one ship and an orbit at 220 km that is 19 hours at most, with two 13, with three under 10 (Sites worked it out). A player who gives the capsule stores for half a day and has one ship will therefore meet a "none" on the planner, before anybody is aboard.

**During the climb and the count** the return is the text's own way out from this moment (PAC 8.8): the tower, the separation, or getting out of the capsule on the pad.

## 4.3 Which one is shown

1. **The plan's own return,** if it counts.
2. **Otherwise the one with the earliest start that counts.** Tried are the texts for the return of this vehicle, with a start at each whole minute of campaign time from the next one until the first clock of the cabin runs out. The texts of the plan, those of the player for this vehicle, and those supplied with the game are tried in that order at each of those minutes. A return that could begin between two of them is not found, and PPL-19 tries the same minutes.
3. **Otherwise "none",** with what closes it (4.5).

- **The go gate asks for more:** a way home from every later point of the plan as the planner works it out, and not only from now. Otherwise every plan leaves on a plain go, because the hatch stands open on the pad and the tower is there in the climb, and the player would learn in orbit that there is no way down. If one point has none, the row reads no go and names the first: "Way home: none from 13:05 on." Every later gate asks for now alone, because by then the plan is what it is.
- **It is worked out** on the planner whenever the plan changes, at each gate, when a reading leaves its band, when a part is seen to fail, and once every ten minutes of a flight in between (F).
- **It uses what the agency believes** and never the truth. A leak that nobody has seen doesn't show.

## 4.4 The words of the row

| Case | Words |
|---|---|
| Home is the sea, one ship is in reach | "Way home: splashdown 12 June, 14:32 to 14:41, 310 km east of Kodiak. Recovery ship inside the band." |
| A ship reaches the far end of the band later | "Way home: splashdown 12 June, 14:32 to 14:41, 310 km east of Kodiak. The ship is at its far end 6 h later." |
| It isn't the plan's own return | The same, and: "Not as planned: {text}, start at 13:05." |
| Home is a Site of the Earth, from release 2 on | "Way home: {Site}, {date}, {time}." |
| On the pad | "Way home: out of the hatch, before the go." After the go: "Way home: the escape tower. Splashdown today, 2 km off the coast of {Site}." |
| Home is a Site (release 2 on) | "Way home: {Site}, 4 to 6 March 1974." |

**Under it stand the lines that limit it,** the one with the least room first: "Oxygen ends 9 h after the splashdown." "Way down: 104% of what the return needs, with one motor of the pack missing." "Dose: 14 of 600 mSv." The planner and the gate show the same lines at the same moment, as IFC-23 asks. The figures are those of the Margin Sheet, to the last digit it shows, and the name of the line is the Bench's.

"Inside the band" means that a ship is at every place of the band at the time of the splashdown. These are the final words that IFC's section 5 asks for.

## 4.5 "None"

"Way home: none." and one sentence on what closes it. It speaks of one return: the plan's own, if there is one, and otherwise the one with the earliest start of those tried (4.3). If several things close that one, the first of the table below is named, because that is the order in which the player can do something about them.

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

**When it happens in flight,** when the row turns to "none" between two gates, an alert comes at once: "{Call sign} has no way home. {The sentence}, and it was {date, time}." It stops the clock like any other alert, and the Watch Bill can silence it like any other (PAC 12.7). It comes once. If the row turns back, a line says so: "{Call sign} has a way home again: splashdown {date}, {time}." What the player does then is the game: another place to come down, less electricity, a rescue, or waiting for a ship to move.
