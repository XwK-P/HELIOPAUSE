# Direction: art, audio and interface

These documents say how HELIOPAUSE looks, how it sounds, and how the player reads and controls it. The game design document sets the limits ([GDD](../design/game-design-document.md) sections 8 and 9). The technical design says what the machine can afford ([tech](../tech/README.md)). The simulation documents own every physical number. Direction owns what is left: what the player's eye and ear are given, in what order, and how we tell whether it is good.

Status: first issue of every document, 2026-12-26. On the same day the three directions took in what the campaign design hands them: the list of bodies, the lights on Earth's night side, the launch sites, and what the planner and the Commit Gate must show ([campaign design](../design/campaign/README.md), section 6.5). On 2026-12-29 they followed the simulation's ruling on a vehicle that touches a world that is not yet landable (simulation document 09, SRF-M15), and the interface and audio direction took in the design of Procedures and the Console ([its section 6.5](../design/procedures/06-checks-and-open-points.md)). On 2026-12-30 the audio direction took in the simulation's models of the sonic boom and of sound in a cabin (AER-M20 and STR-M11). On the same day the art direction said what a color may do on its way to white under the built tone curve, and how ART-22 measures it. And all three took in the Crew design: the cut when a seat ends, a voice for life, the final words of the way home, and what is left out when somebody outside a vehicle can no longer act. The interface direction then took in the teaching design: the form of a guided step, the name of the place as a control, and three brackets that are told apart. On the same day the executive producer approved the cut when a seat ends and decided that the first release draws no figure in a suit, and the direction says so. The night engine firing was settled first, because that scene is being built first. Read the principles before any of the three directions.

| Document | The question it answers | State |
|---|---|---|
| [The night engine firing](scenes/night-engine-firing.md) | How does the first static fire look and sound at night, and how is it judged? | Direction for the build |
| [Reference sets](reference/README.md) | Which real photographs and recordings is each subject judged beside, and may we use them? | First set fixed, the rest listed |
| [Principles](00-principles.md) | What do art, audio and interface share? | First issue |
| [Art direction](10-art.md) | How does the world look: light, sky, plumes, reentry, terrain, hardware, and people without faces? | First issue |
| [Audio direction](20-audio.md) | How does it sound: the world, the radio loop, alerts and the score? | First issue |
| [Interface direction](30-interface.md) | How does the player read and control it: the Line, the four places, the Pull-Back, alerts, the clock, input and the accessibility floor? | First issue |

`checks/` holds the small scripts behind the figures these documents quote. They are evidence for the direction, not game code.

## Check numbers

Each document issues checks that an agent can run without a person. The numbers continue from one document to the next and are never reused.

| Numbers | Where |
|---|---|
| ART-01 to ART-19, AUD-01 to AUD-11 | [The night engine firing](scenes/night-engine-firing.md), section 8 |
| ART-20 to ART-38 | [Art direction](10-art.md), section 11 |
| AUD-12 to AUD-31 | [Audio direction](20-audio.md), section 12 |
| IFC-01 to IFC-26 | [Interface direction](30-interface.md), section 11 |

What no check can settle, whether a thing is beautiful, sounds right or feels good to use, is judged by the executive producer beside a reference set (GDD 9.5, 10.3).
