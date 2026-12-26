# HELIOPAUSE simulation model

These documents say what HELIOPAUSE computes, how faithfully, and how we will know it is right. They cover everything from a first static fire to a ship crossing the heliopause, the boundary where the Sun's wind ends. They contain no game code. How the simulation runs in software is the subject of the [technical design](../tech/README.md), and what the player does with it is in the [game design](../design/README.md).

**Status.** Puyang approved the design documents on 2026-12-25. Every document that describes a model or a reference flight has since been checked against its sources by an independent reviewer and corrected. The numbers will keep changing as better data is found and the real code runs the tests.

## What we decided

| Decision | What it means for the player |
|---|---|
| **Real gravity, always.** Every craft feels the Sun, the planets and the major moons at once. | Orbits drift, Lagrange points and free-return paths exist, and a trip needs small course corrections. Of three lunar trips planned with the usual simplified method to pass 100 km above the Moon, two hit it and one cleared it by 9 km when flown in the full model. |
| **Engines and vehicles come from design choices.** There is no parts list with fixed statistics. | Chamber pressure, propellant, tank diameter and material decide thrust, efficiency and weight. Calculated vacuum efficiency lands within 2% of ten real hydrogen engines that played no part in setting the model up. |
| **What you see and hear comes from the same numbers.** The exhaust, its light, the steam and the sound follow from the engine's state. | An engine that runs badly looks and sounds different. The [first night firing](missions/first-static-firing.md) is worked out second by second. |
| **No dice in flight.** Each unit's strength and flaws are fixed when it is built, each person's limits when they join, and the weather by the campaign. | A failure always has a cause the player can find. Doing the same thing again gives the same result. The game never shows a reliability percentage. |
| **A prediction shows an honest band.** The band drawn on the screen holds the whole trace on 99% of healthy firings and flights, and that is tested. | A trace that leaves the band means something. Repeating the same test barely narrows the band. A different test does. |
| **Time warp never changes the answer.** It runs up to ten million times real time, about three seconds per year. | Warping doesn't dodge risk, wear, radiation or boil-off, and the clock stops for danger. |
| **Flights that nobody watches are really computed**, in full or from a table made of full flights. | Opening one shows what happened and changes nothing. |
| **The Sun is alive.** One eruption causes the particle storm, the radio blackout and the extra drag on low satellites. | Storms come at rates that match history, but nobody can look up the date of the next one. |
| **The heliopause moves.** Its distance changes with direction and with the solar cycle. | Players find it with their own instruments, and never twice at the same distance. |
| **The agency starts with 1951's knowledge.** Plans use what it believes. Flights meet the truth. | Scientists then thought Mars had more than ten times its real air pressure. Probes go first for a reason. |
| **Speculative technology is labeled.** Fusion drives need something nobody has demonstrated. Faster-than-light travel and reactionless drives are out. | Every design shows whether its technology has flown, been tested on the ground, been studied, or is speculative. |

## How well the models do today

Small scripts in [`checks/`](checks/) compare the simplified equations with exact solutions and with published data. The [validation plan](13-validation-plan.md) counts every result, says which must pass before each milestone, and lists the misses a player could notice.

<!-- counts: written by checks/build_validation_cases.py -->
Of 734 rows, 380 pass, 107 miss and 105 are fits, which prove nothing by themselves. 119 are targets that wait for the game's own code, and the other 23 are provisional or hold mixed results.
<!-- end -->

The scripts are evidence for the design. The game's own code has to pass the same tests again.

The weakest areas:

- **Vehicle dry mass.** Across 14 real stages the calculated mass has a typical error of 22%, and the worst case, Centaur, comes out 48% too heavy.
- **Light of a rocket exhaust.** No published measurement of an engine firing at night was found, so its brightness is known within a factor of three.
- **Crew performance and off-world equipment.** Little public data exists, so most of these numbers are our own estimates and are labeled "Tuned".
- **Unconfirmed values.** Some published numbers were entered from memory and are marked "(unconfirmed)" where they appear. They need a check against the source before anyone builds on them.

## What still needs a person

| Question | Who | When it is needed |
|---|---|---|
| May tables of the radiation belts and of the climate of Mars be shipped under their owners' terms? A legal review is needed for both, and for the credit that the record of solar activity asks for ([SWX-Q4](08-space-weather-and-radiation.md#10-questions-for-other-teams), [AER-Q12](04-aerodynamics-atmospheres-entry.md#10-questions-for-other-teams)). | Puyang, with a lawyer | Belts by release 1, Mars later |
| Should an engine that rides on nuclear explosions ("pulsed Orion") be in the game at all ([ADV-Q1](12-advanced-propulsion-and-deep-space.md#10-questions-for-other-teams))? It is off until this is answered. | Puyang | Long after release 1 |
| Nearly half of the first flights of an all-new rocket fail, as in the 1950s. Is that right for a game ([FLR-Q2](10-failures-and-reliability.md#10-questions-for-other-teams))? | Game design | Before orbit and return |

## Documents

Read [00 Foundations](00-foundations.md) first. It sets the levels of fidelity, units, time-warp rules, who owns which quantity, how chance works, and what the simulation needs from the software. After that, each document stands on its own.

| Document | Covers |
|---|---|
| [00 Foundations](00-foundations.md) | Shared rules |
| [01 Orbital mechanics](01-orbital-mechanics.md) | Gravity, flight paths, planning tools |
| [02 Propulsion](02-propulsion.md) | Engines, tanks, and the exhaust's light, sound and steam |
| [03 Structures and mass](03-structures-and-mass.md) | Vehicle mass, loads, breakup, slosh |
| [04 Aerodynamics, atmospheres and entry](04-aerodynamics-atmospheres-entry.md) | Air, weather, drag and lift, heating, heat shields |
| [05 Attitude, guidance, navigation and communication](05-attitude-guidance-navigation-communication.md) | Control, autopilots, knowing where you are, radio |
| [06 Thermal and power](06-thermal-and-power.md) | Temperatures, radiators, solar, fuel cells, reactors |
| [07 Life support and crew](07-life-support-and-crew.md) | Air, water, food, spacesuits, health, workload |
| [08 Space weather and radiation](08-space-weather-and-radiation.md) | The Sun, radiation, shielding, the heliosphere |
| [09 Surface contact and landing](09-surface-contact-and-landing.md) | Terrain, landing gear, docking, dust, rovers |
| [10 Failures and reliability](10-failures-and-reliability.md) | Hidden flaws, wear, chain reactions, debris |
| [11 Off-world industry](11-off-world-industry.md) | Fuel and metals from local material, shipyards, colonies |
| [12 Advanced propulsion and deep space](12-advanced-propulsion-and-deep-space.md) | Fusion, sails, trips past the heliopause |
| [13 Validation plan](13-validation-plan.md) | Every test in one place, ordered by milestone |
| [14 World knowledge](14-world-knowledge.md) | What the agency believes in 1951 and how missions improve it |
| [15 Prediction and explanation](15-prediction-and-explanation.md) | Uncertainty bands, the event log, why a failure happened |

| Real flights and worked examples | Shows |
|---|---|
| [First static firing at night](missions/first-static-firing.md) | One engine on a stand from first flame to dark: pressures, light, sound and steam |
| [Mercury-Redstone 3](missions/suborbital-mercury-redstone-3.md) | The first American in space, launch to splashdown |
| [Escape probe](missions/escape-probe.md) | Pioneer 10 and Voyager 1, and what a player's first probe out of the Solar System needs |
| [Apollo 11](missions/apollo-11.md) | To the Moon and back |
| [Booster recovery](missions/booster-recovery.md) | Landing a Falcon 9 first stage |

| Reference | Holds |
|---|---|
| [Shared constants](reference/constants.md) | Values used by more than one document |
| [The five boundaries](reference/boundaries.md) | What instruments read at the edge of the air, the belts, Earth's pull, the solar wind and the heliopause |
| [All validation cases](reference/validation-cases.csv) | The list behind document 13 |
| [First firing, second by second](reference/first-static-firing.csv) | The table behind the night firing |

To run a script: `python docs/simulation/checks/check_01_orbits.py`. It needs numpy and scipy.
