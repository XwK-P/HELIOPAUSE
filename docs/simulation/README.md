# HELIOPAUSE simulation model

These documents say what HELIOPAUSE computes, how faithfully, and how we will know it is right. They cover everything from a first static fire to a ship crossing the heliopause, the boundary where the Sun's wind ends. They contain no game code. How the simulation runs in software is the architecture team's subject.

**Status: draft.** The table at the end of this page shows which documents have been through independent review and correction.

## What we decided

| Decision | What it means for the player |
|---|---|
| **Real gravity, always.** Every craft feels the Sun, the planets and the major moons at once. | Orbits drift, Lagrange points and free-return paths exist, and a trip needs small course corrections. Of three lunar trips planned with the usual simplified method to pass 100 km above the Moon, two hit it and one cleared it by 9 km when flown in the full model. |
| **Engines and vehicles come from design choices.** There is no parts list with fixed statistics. | Chamber pressure, propellant, tank diameter and material decide thrust, efficiency and weight. Calculated vacuum efficiency lands within 2% of twelve real engines. |
| **No dice in flight.** Each unit's strength and flaws are fixed when it is built, each person's limits when they join, and the weather by the campaign. | A failure always has a cause the player can find. Doing the same thing again gives the same result. The game never shows a reliability percentage. |
| **Every instrument has a prediction with an honest band.** | A 90% band holds the real value 90% of the time, and that is tested. Repeating the same test barely narrows it. A different test does. |
| **Time warp never changes the answer.** It runs up to ten million times real time, about three seconds per year. | Warping doesn't dodge risk, wear, radiation or boil-off, and the clock stops for danger. |
| **The Sun is alive.** One eruption causes the particle storm, the radio blackout and the extra drag on low satellites. | Storms come at rates that match history, but nobody can look up the date of the next one. |
| **The heliopause moves.** Its distance changes with direction and with the solar cycle. | Players find it with their own instruments, and never twice at the same distance. |
| **The agency starts with 1951's knowledge.** Plans use what it believes. Flights meet the truth. | Scientists then thought Mars had more than ten times its real air pressure. Probes go first for a reason. |
| **Speculative technology is labeled.** Fusion drives need something nobody has demonstrated. Faster-than-light travel and reactionless drives are out. | Every design shows whether its technology has flown, been tested on the ground, been studied, or is speculative. |

## How well the models do today

Each document has a small script in [`checks/`](checks/) that compares its simplified equations with published data. Misses are reported, not hidden. The scripts are evidence for the design, and nothing in the game should import them.

The weakest areas so far:

- **Vehicle dry mass.** Across 14 real stages the calculated mass has a typical error of 22%, and the worst case, Centaur, comes out 48% too heavy.
- **Crew performance and off-world equipment.** Little public data exists, so most of these numbers are our own estimates and are labeled "Tuned".
- **Unconfirmed values.** Some published numbers were entered from memory and are marked "(unconfirmed)" where they appear. They need a check against the source before anyone builds on them.

To run a script: `python docs/simulation/checks/check_01_orbits.py`. It needs numpy and scipy.

## Where to start

Read [00 Foundations](00-foundations.md) first. It sets the fidelity levels, units, time-warp rules, who owns which quantity, how chance works, and what the simulation needs from the software. After that, each document stands on its own.

## Documents

| Document | Covers | Reviewed |
|---|---|---|
| [00 Foundations](00-foundations.md) | Shared rules | Agreed with the vision and architecture teams |
| [01 Orbital mechanics](01-orbital-mechanics.md) | Gravity, flight paths, planning tools | In progress |
| [02 Propulsion](02-propulsion.md) | Chemical, solid, nuclear thermal and electric engines, tanks | Reviewed, corrections in progress |
| [03 Structures and mass](03-structures-and-mass.md) | Vehicle mass, loads, breakup, slosh | Reviewed, corrections in progress |
| [04 Aerodynamics, atmospheres and entry](04-aerodynamics-atmospheres-entry.md) | Air, weather, drag and lift, heating, heat shields | Reviewed, corrections in progress |
| [05 Attitude, guidance, navigation and communication](05-attitude-guidance-navigation-communication.md) | Control, autopilots, knowing where you are, radio | Reviewed, corrections in progress |
| [06 Thermal and power](06-thermal-and-power.md) | Temperatures, radiators, solar, fuel cells, reactors | Reviewed, corrections in progress |
| [07 Life support and crew](07-life-support-and-crew.md) | Air, water, food, spacesuits, health, workload | Reviewed, corrections in progress |
| [08 Space weather and radiation](08-space-weather-and-radiation.md) | The Sun, radiation, shielding, the heliosphere | In progress |
| [09 Surface contact and landing](09-surface-contact-and-landing.md) | Terrain, landing gear, docking, dust, rovers | In progress |
| [10 Failures and reliability](10-failures-and-reliability.md) | Hidden flaws, wear, chain reactions, debris | In progress |
| [11 Off-world industry](11-off-world-industry.md) | Fuel and metals from local material, shipyards, colonies | In progress |
| [12 Advanced propulsion and deep space](12-advanced-propulsion-and-deep-space.md) | Fusion, sails, trips past the heliopause | In progress |
| 13 Validation plan | Every test in one place, ordered by release | Not written yet |
| [14 World knowledge](14-world-knowledge.md) | What the agency believes in 1951 and how missions improve it | In progress |
| [15 Prediction and explanation](15-prediction-and-explanation.md) | Uncertainty bands, the event log, why a failure happened | Reviewed, corrections in progress |
| [Shared constants](reference/constants.md) | Values used by more than one document | |

Reconstructed real flights: [Apollo 11](missions/apollo-11.md), [Falcon 9 booster recovery](missions/booster-recovery.md), [an escape probe from the 1950s to 1970s](missions/escape-probe.md). Mercury-Redstone 3 is being written.
