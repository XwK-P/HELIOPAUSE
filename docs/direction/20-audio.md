# Audio direction

This document sets how HELIOPAUSE sounds: what the world sounds like from where the player is, what the radio loop says and how, what a Console's own sounds are, and where music may and may not be. It applies [the principles](00-principles.md) to sound, and it has been worked through once in full for one scene, [the night engine firing](scenes/night-engine-firing.md).

Status: first issue, 2026-12-26. The game design document gives five rules for audio (GDD 9.6): sound arrives late at a distance, the cabin carries structure-borne rumble, vacuum is silent, the radio loop is the human presence, and the score is sparse. Everything here follows from those five and from the technical design's plan to synthesize sound from the simulation (technical design 06, section 8).

How to read the labels: **must** is what work is judged on. **Should** makes it better and may slip. **Must not** is a known way to make the sound false. Where a statement about physics here differs from a simulation document, the simulation is right.

## 1. The sound as a whole

### 1.1 What kind of sound it is

The world is heard as an ear would hear it from where the player is. It is not a film mix. Nothing is sweetened, nothing is added for weight, and silence is used wherever silence is true.

Sound has the same two registers as the picture (principles, section 2).

| | The world | The instruments |
|---|---|---|
| What it is | Pressure waves that reach the listener through air or structure | What the agency knows and says |
| Sounds | Engines, air, water, weather, mechanisms, the cabin | The radio loop, alerts, a Console's sounders |
| Made by | Synthesis from the simulation's state, in real units | Templated text spoken from a phrase bank, and a small set of tones |
| Obeys | Distance, the speed of sound, the air, the structure | Light time, the link, the instrument that it reports |
| Loudness | Follows the adapting ear (section 4) | Worn at the ear, so always inside the ear's window |

- **Must.** Every world sound has a source, a path and a driver. The source is a thing in the simulation. The path is air or structure. The driver is the simulated quantity that sets its level and character (principles, section 4).
- **Must.** Every world sound is worked out as pressure in pascals at the listener and only then fitted to the speakers.
- **Must.** The listener stands where the camera stands. Moving the camera changes delay, loudness and tone. It never bends pitch: only real bodies moving through air do that.
- **Must not** play a recorded rocket, add a low rumble for weight, use a cinematic swell, drop or sting, or play any tone that stands for ringing ears.
- **Must not** put a body in the seat. There is no breathing, no heartbeat and no gasp. The player has no avatar (GDD 9.1), and the people aboard are heard on the loop.

### 1.2 The four paths

| Path | Rule | Driven by |
|---|---|---|
| Through air | Late by distance over the speed of sound in that air. Quieter with distance, duller with distance as the air absorbs the high bands, and sharper again where the sound is loud enough to steepen itself | The simulation's sound model (PRP-M23) and the scene's air |
| Through structure | Inside a vehicle the player hears what its structure carries: engines, pumps, thrusters, valves, staging, and the air rushing over the skin | The simulation's level for each zone of the vehicle (STR-M11) and its events |
| Through vacuum | Nothing. An outside view in vacuum carries no sound from the vehicle, however large the engine | Outside pressure |
| By radio or wire | The loop. It is not sound from the world. It travels at the speed of light, so it arrives before the roar and long after the event at planetary distances | Light time and link (section 5) |

The paths are the lessons. At the first static firing the light arrives, then the callout, then three seconds later the roar. At the edge of space the roar outside thins away and only the structure's rumble is left. At engine cutoff in orbit the cabin goes quiet except for its fans. None of this is staged. It is what the rules give.

### 1.3 Where the ear is

| Where the player is | What is heard |
|---|---|
| On the ground of a Site, outside | The world through the air, with true delays and echoes from the Site's real surfaces. The loop |
| In a bunker or behind glass | The world through the wall: low, dull and much quieter. The loop. The Console's own sounds |
| In a cockpit | The structure, the cabin's own machinery, the air outside while there is air. The loop |
| On the outside of a vehicle | In air, the rush of the air and whatever sound the air can still bring. In vacuum, nothing |
| Along the Pull-Back | The world's sound falls away as the listener leaves it, by the same rules. Past the air there is none. The loop stays, because it is worn at the ear |
| At the Bench, the Manifest and the Record | No world. Quiet, small sounds of the controls. The score may play |
| In a replay from the Record | The flight as it sounded, rendered again from what was recorded, from wherever the listener now stands |

- **Must.** The Simulator sounds like the real thing, because it is a Console in rehearsal fed by what the agency believes (GDD 5.8).
- **Must.** Nothing is heard from inside a place that is never shown. There is no control room murmur, no crowd and no applause (GDD 9.4). The loop is the only human presence.
- **Must.** When the person whose seat the player has taken can no longer act, the sound of the cabin ends in that frame, together with the picture (Crew design 5.3). Nothing fades and nothing rings on. What is heard next is the Console on the ground. Its ear starts fresh: how far the cabin had closed the ear is not carried over (section 4). The cut is the art direction's (its section 1.3).

## 2. The world

### 2.1 Engines

The engine's sound is synthesized from the engine (technical design 06). The night firing sheet gives the full list of layers for one engine. The rules for all engines are these.

| What the player should be able to hear | What makes it |
|---|---|
| **Size.** A bigger nozzle roars lower. A small engine is a hard, mid-pitched roar, and a great booster is a pounding below hearing with a roar above it | Pitch follows exhaust speed over nozzle diameter |
| **Power.** A faster, heavier exhaust is louder | Level follows thrust times exhaust speed |
| **Direction.** Loudest in front of and beside the exhaust, where it also crackles. Smooth and much quieter behind it | The angle between the listener and the exhaust's final direction |
| **Distance.** Late, duller and still crackling. At ten kilometers a launch arrives half a minute after the light | The path through the air |
| **Health.** A steady roar is a healthy engine. A rough buzz is chug, and it climbs and falls in pitch with chamber pressure. A scream is the chamber's own tone, and the simulation gives the chamber about half a second from its first sign. A bang at start means unburned propellant | The simulation's combustion models, and never a random variation |
| **The machinery.** Pumps whine at their shaft speed, mostly hidden under full thrust and heard again as they run down. Valves clack. Vents hiss until they close | Shaft speed, valve events, tank states |
| **The cycle and the propellant.** A solid motor is rougher and cannot be throttled or stopped. A hydrogen engine starts in steps. An ion engine makes no sound that reaches anyone | The engine's definition |

- **Must.** The roar has no musical pitch, and it is restless: its level wanders from moment to moment as real jets do.
- **Must.** Crackle is made by letting loud sound steepen as it travels, as the simulation does. It is never made by distortion (the sheet, section 5.2).
- **Must.** Clustered engines are one larger source with a lower pitch, by the simulation's rule, and are not a chorus of small ones.
- **Must.** A start and a shutdown are sequences, and each step in them is an event in the simulation.

### 2.2 Air, weather and worlds

- **Must.** Outdoors there is no reverberation, only echoes: each named surface of a Site returns the sound at its true delay.
- **Must.** Wind, rain and surf come from the weather the simulation flies in. Thunder follows its lightning by three seconds for every kilometer.
- **Must.** A world's air is that world's sound. On Mars the air is about a sixtieth as dense as Earth's: everything is far quieter, the high bands die within tens of meters, and sound travels at about 240 m/s, so it is later than on Earth. The same model runs with each world's air, and no world gets a sound of its own by hand. Every world that has air has it from the first release (campaign design 4.5), so the model runs with each of those airs from then on, for anything that carries an ear into them.
- **Must.** Flight through air is heard. Inside, the rush over the skin grows with dynamic pressure, is loudest near its greatest value, and is gone by the edge of space (section 2.3). On the outside of the vehicle, once it is faster than sound, the engines cannot be heard through the air at all.
- **Must.** An explosion is a pressure pulse with the size the simulation gives it, late by its distance. From far away it is a flash, a silence and then one blunt thump. Nothing lingers and nothing is added.
- **Must.** A body faster than sound is heard by its boom, as the simulation computes it (simulation AER-M20): one or two bangs at the moment when the cone of pressure that the body drags along passes the listener, with the simulation's rise and its time between the two. A returning capsule is a double thump out of a clear sky, minutes before the splash: 25 to 77 pascals from a capsule of Mercury's size, and 9 to 38 under an Apollo's path with 0.14 to 0.5 seconds between the bangs. A climbing rocket lays a louder one on the ground far downrange, because its plume is far wider than the rocket. Beyond the edge that the simulation gives, nobody hears it. A camera that travels with the body is never passed by its cone, so it hears none.
- **Must.** The boom is a pressure wave like every other sound here: two sharp rises with a slow fall between them, each rise as long as the simulation draws it, between 4 and 43 thousandths of a second. A short front is a crack. A long one is a dull thud that small speakers hardly play. It **must not** be a recording or an effect, and it is not sharpened, lengthened or given a rumble so as to be noticed. Indoors it comes through the wall, as everything does.

### 2.3 The cabin

"Inside a vehicle you hear what its structure carries" (GDD 9.6).

| Sound | Character | Driven by |
|---|---|---|
| Engines | A rumble and a vibration, lower and duller than the roar outside. Rough running is felt at once | The roar through the wall while there is air outside, until the vehicle is faster than sound, and the engine through the structure always (simulation STR-M11). Chug and thrust |
| Air over the skin | A rising roar with a rattle through the speed of sound, fading as the air thins. It turns shriller as the vehicle gets faster. What stands ahead of the cabin makes it louder: behind an escape tower the sound pressure is two to four times as high from Mach 1.6 on, which is 6 to 12 dB | Dynamic pressure, Mach number and what stands ahead of the cabin (STR-M11) |
| Staging and separation | One sharp bang through the structure and a change in everything that follows | Separation events |
| Thrusters | Knocks, each one a real pulse. A busy autopilot can be heard working | Actuator commands |
| Pumps, fans and valves | The cabin's constant hum. It is the sound of the vehicle being alive, and its stopping is the first sign of lost power | The electric power that each load draws (STR-M11) |
| Cabin air | A cabin at low pressure carries sound poorly: everything aboard grows thin and quiet as pressure falls. In a cabin without gas a suited crew member hears only what the couch carries and the suit's own fan. A leak hisses | The density and the sound speed of the cabin's gas (STR-M11), and how fast its pressure falls |
| Entry | The air returns as a low roar that builds with the heating. Thrusters knock. The loop is gone. Then the jolt of each parachute stage, and the water | Dynamic pressure, events |
| Landing on an airless world | The descent engine through the structure, a thud through the legs, engine stop, and the fans | Contact events |
| A touch on a world that is not yet landable | The same, through whatever touches first: the rim of the nozzle or the hull, where the vehicle has no legs. If it topples, the fall and the second blow come through the structure too. No dust and no grit on the skin, because the plain surface has none (simulation document 09, SRF-M15) | Contact events |

- **Must.** The cabin is as loud as the simulation says, band by band (STR-M11). Its worked cabin, a capsule like Mercury's at sea-level pressure, hears 113 dB at ignition on the pad, 127 dB at the greatest dynamic pressure behind its escape tower, 99 dB from the same engine near cutoff outside the air, and 72 dB from a fan of 100 W. So the loudest thing on the way up is the air and not the engine.
- **Must.** Engine cutoff in orbit is quiet. The hum of the cabin is all that is left, and the player should notice the quiet arrive. In the worked cabin with one such fan running, it is a fall of 27 dB.
- **Must.** The ear in a cabin is the ear of the Crew member whose seat the player has taken. With the helmet closed it hears the cabin 20 dB quieter, as the simulation counts it for that person's noise dose (STR-M11).
- **Must.** Above 120 dB outside a helmet, talk over the radio becomes doubtful (STR-M11), and a cabin can pass that around the greatest dynamic pressure. The loop is not turned up to save it. It is heard under the noise, a call may be missed, and its caption stands (section 5.4).
- **Should.** A game controller carries the low part of what the structure carries.

### 2.4 Mechanisms and small sounds

Short layers triggered by events are allowed (technical design 06). They are for things that synthesis from physics would not do better: a valve, a latch, cloth, spatter, grit under a wheel.

- **Must.** Each layer has a named driver for when it sounds and how loudly. None is used for anything an engine or a plume does.
- **Must.** A control sounds like the control it is. A guarded switch has a guard and a switch. This is world sound: the panel is hardware.
- **Must not** loop a layer audibly. Any layer that runs for more than a few seconds is varied by its driver.

## 3. Silence

Silence is the material this game has most of, and it is never filled for comfort.

| Silence | Why it is there |
|---|---|
| The seconds between light and sound | The first lesson in delay |
| Vacuum outside | A law of the game (GDD 9.6) |
| The cabin after cutoff | The player has arrived somewhere |
| The loop in blackout | The link is really lost |
| The gap before a distant crew answers | Light time, which grows with every boundary crossed |
| After a loss | Nothing the game could play would be right |
| The loop for a minute after somebody is said to have died. The minute is a first figure, to be tuned at the first listening | No step and no event is spoken. Aborts, warnings and whoever else is aboard are heard, and everything else is a caption (Crew design 5.4) |

- **Must.** A silence that carries information has a visible counterpart: a caption line for the lost link, an age on a delayed call, the instruments of an engine that is running unheard.

## 4. The ear

The real difference between a quiet night and a rocket is more than a hundred decibels, and no room can play that. The direction treats hearing the way the picture treats seeing (principles, section 3). The night firing sheet gives the worked case, and the rules hold everywhere.

- **Must.** The ear adapts. A window of loudness follows the loudest sound present. It tightens within a few hundredths of a second when something loud arrives and relaxes over several seconds afterward. Quiet sounds below the window fall away and return slowly.
- **Must.** The window does not open without limit. A quiet place stays quiet on the speakers.
- **Must.** Output is safe and bounded. Peaks never pass 1 dB under full scale, and nothing clips.
- **Must.** Three ranges fit three kinds of listening: wide for headphones, medium by default, and narrow for small speakers or late at night. They change only the width of the window. Delays, spectra and events are identical in all three.
- **Must.** How long the ear takes to open again depends on how far it had closed, and not on the listening range. After a quieter sound the quiet is back sooner (the night firing sheet, section 5.4 and AUD-07).
- **Must.** The loop and the alerts are worn at the ear, so they stay inside the window however loud the world is.
- **Must.** The game works in mono and on small speakers. A big engine's weight is below what a laptop can play, so the bands from 300 Hz to 2 kHz and the crackle above them must carry the sense of power.
- **Should.** With headphones, direction is rendered for two ears. With more speakers, sources are placed among them. A large source has its true size: the low part of a roar comes from far down the exhaust.
- **Should.** Control over clutter, in three steps: everything, the essentials (no ambience, ticks or echoes), and the loop and alerts only (GDD 8.7). It changes the mix and nothing else.

## 5. The loop

"The radio loop is the human presence" (GDD 9.6). Flight controllers and crews speak on one loop, and it is the only place in the game where people are heard.

### 5.1 Voices

- **Must.** Voices are openly synthetic and never passed off as human actors. They are made ahead of time as a bank of phrases by a licensed speech tool (technical design 06).
- **Must.** Every voice passes through the radio: a narrow band from about 300 to 3,400 Hz, with the link's own noise. The band is the costume. It makes a synthetic voice sound like what it is, a voice on a radio.
- **Must.** The set is small and its voices cannot be confused: they differ in pitch, pace and timbre. Each position on the loop has a voice of its own, and a controller who takes a position over sounds like the one before (Procedures design 10.1). Each pilot is given a voice on joining, and it stays with them for life, so a veteran is known by ear. They keep it when they later speak from the ground at the position HOME, which only somebody whose flying has ended can hold (Crew design 1.6 and 3.5).
- **Must.** AUD-19 leaves room for 28 voices: seven steps of 3 semitones between a mean pitch of 85 and 255 Hz, times four steps of 15% in pace between 110 and 190 words a minute. Six belong to the positions and 22 to pilots (Crew design 1.6). When none is free, a new pilot shares the voice that has been silent longest, by the Crew design's order, which is the one the player hears least. The voice of somebody who died is given to nobody else in that campaign.
- **Must.** A speaker is identified by call sign or position at the start of a call, in the caption always. No flight hangs on telling two voices apart by ear.
- **Must not** imitate a real person, a real recording, or the signalling tones of any real program. The loop has its own keying sound: a soft click as a speaker opens and closes the channel.
- **Must not** suggest a nation by accent (GDD 9.7).

### 5.2 What is said

Every callout is templated text before it is voice (GDD 9.6). The loop says five kinds of thing.

| Kind | Example | Comes from |
|---|---|---|
| A step | "Recorders on." | The Procedure reaching the step |
| A gate | "Propulsion is go." | Each gate limit beside its live value (GDD 5.7) |
| An event | "Mainstage." | The simulation's event log, as far as an instrument shows it |
| An alert | "Chamber pressure low." | An instrument outside its limit, where a position on the loop watches that system |
| A hint | "Your high point is climbing. What is your low point doing?" | A simulation fact that an instrument shows, such as a trace leaving its band. Hints are Help. They go from a question to a cue to the Copilot's offer, and the teaching design owns them (its section 6, GDD 8.3) |

- **Must.** Which of the five kinds a place uses is said by the design of that place. At the Stand the loop has one speaker, TEST CONDUCTOR, who says steps, the gate and events. No caution and no warning is spoken there as such: they have their sounders. A rule that trips is an event of the run, so the conductor says "Stop, stop, stop." and the words of the rule, although the rule lights a warning too (Procedures design 4.9).
- **Must.** A hint is a callout like any other: captioned, late by the light time and lost in the blackout (GDD 8.3). A flight controller's voice speaks it, never a narrator's. Only its question is spoken. The cue is a mark, and the offer is text in the caption line and never a voice (teaching design 6.2). A hint is the last in the order of calls: its question waits until the loop has been free for one second, and if its reason has passed by then it is not asked at all (teaching design 6.3).
- **Must.** The loop says only what an instrument shows. It never knows more than the agency knows, and it never warns before the instrument does.
- **Must.** Phrases are short, in a fixed order and from fixed lists: who is called, who is calling, the message. Numbers are spoken as an operator would speak them, and a unit is said once.
- **Must.** The tone is the game's: earnest, dry and warm (GDD 9.2). Nobody shouts, cheers or despairs. "Good test." means that the test gave its data and nothing else, so it is said of a loss too, as in the game design's own sample: "The engine is gone. All channels recorded. Good test." It is said of every firing whose engine lit and whose channels were all recorded. It is left out when the engine did not light, when the power was off at any time since the start, and when somebody was hurt or has died (Procedures design 4.9). A loss is reported in the same voice as anything else, and that restraint is where the weight comes from. What is said when somebody is hurt or dies is the Crew design's (its 5.1 and 5.4). Whoever can no longer act says nothing, and the ground asks into the silence.
- **Must.** The loop does not chatter. When calls queue behind one another at the speaker's end, a call that would have to wait more than two seconds to be spoken is dropped from the voice and kept in the caption log. This has nothing to do with light time, which delays a call and never drops it. During a dynamic phase the highest priority call wins. A gate's roll call is one call: its lines are said in turn, and none is dropped for waiting behind the one before.
- **Must.** A name the player typed is shown in the caption and never spoken (GDD 9.6).
- **Should.** At a Commit Gate the loop answers in turn, one short "go" or "no go" for each row of the gate: "Oxygen level is go." Where one speaker has the whole loop, as at the Stand, that speaker reads every row (Procedures design 4.9). A roll call has at most six lines. A gate with more rows than that is called by the rows that read no go, five of them at most, and one last line: "All other limits are go.", or how many more are no go. It is the gate's own state read aloud, and it gives the player the rhythm of a real count.

### 5.3 The signal

The loop is a simulated signal (GDD 9.6).

- **Must.** It is late by the light time. A crew at the Moon is 1.3 seconds late, at Mars between 3 and 22 minutes, and at the heliopause 15 hours or more: 17 hours at 124 au, where the campaign design has the crew stop, and 15 to 19 where the Long Shot crosses in the simulation's study (campaign design 2.9 and 3.5). The caption of a late call carries its age.
- **Must.** Beyond about three seconds of round trip, calls are written as whole messages that expect no reply. The loop stops being a conversation and becomes a correspondence, which is what it would be.
- **Must.** It weakens as the link weakens: noise rises, and words are lost when the simulation's link margin is gone. An old analog link fades into hiss. A later digital one stays clean and then breaks into gaps.
- **Must.** It drops out in the entry blackout, for exactly as long as the simulation says. The caption line shows the loss. Nothing covers the silence.
- **Must.** A wire is not a radio. On a Site the loop is carried by wire and is clean and instant, and the Site's loudspeaker repeats it through the air, late.

### 5.4 Captions

- **Must.** Every callout has a caption that names its speaker, shown when the call is heard. Captions are on by default and can never be unavailable (GDD 8.7).
- **Must.** The caption log keeps every call of a flight with its time, including those the voice dropped, and it goes into the Record.
- **Should.** Sound captions, off by default: the world's significant sounds are captioned in brackets when they arrive, such as "[roar arrives, 3 seconds after the light]". No flight-critical fact depends on them, but the delay is one of the game's lessons and a deaf player should have it too.
- **Should.** Narration for the Bench, the Manifest and the Record (GDD 8.7) uses a plain, unfiltered synthetic voice that cannot be mistaken for a voice on the loop.

## 6. Alerts and a Console's sounds

| Sound | What it is | Rule |
|---|---|---|
| The alert | One short, calm pair of notes, the same in every place | Sounds once with each alert line: when an Attention Point raises an alert that the place the player is in does not show by itself (GDD 5.14). What that place's own instruments show has their sounders and no alert notes (Procedures design 4.7). The player is alerted, never called: it does not repeat or nag |
| A warning | The Console's sounder, repeating in a fixed rhythm | Sounds when a warning annunciator lights, and stops when the player acknowledges it |
| A caution | One stroke of a second sounder | Sounds once when a caution annunciator lights. A reading that flickers about its limit is one caution and one stroke, until its annunciator has gone dark (Procedures design 4.5) |
| A control | The control's own mechanical sound | World sound (section 2.4) |
| The Commit | One firm, dry, mechanical sound, the same everywhere in the game | Sounds when the player Commits, and at no other time |

- **Must.** A sounder never sounds before its instrument shows the cause, and never without one (GDD 9.6, pillar 2).
- **Must.** Warning, caution and alert differ in rhythm as well as in pitch, so they can be told apart on any speaker and by a listener who hears pitch poorly.
- **Must.** A Console's sounders are hardware of its Article and follow its technology: a bell and a buzzer on an early Console, tones on a later one.
- **Must not** use a rising tone, a heartbeat, or any sound whose urgency grows by itself. Urgency is in the instrument.

The Commit is the one verb of the game, so it gets one sound. It is not a reward. It is the sound of something that cannot be taken back.

## 7. The score

"The score is sparse. Music should stay out while engines run and at Commit Gates. It must never warn of anything an instrument has not shown" (GDD 9.6).

### 7.1 Where music may be

| Music may play | Music never plays |
|---|---|
| At the Bench, the Manifest and the Record | From the Commit that starts a test or a burn until ten seconds after its instruments show the last engine stopped, whether the engine is heard or not |
| On the Pull-Back, once the listener has left the vehicle | From shortly before a Commit Gate opens until it is answered |
| In coasting flight, with nothing pending | While a warning is unacknowledged |
| During Run Ahead | During a failure, and after a loss until the player has chosen on the panel of the result. After somebody has died, also not before the next place that would have music anyway (Crew design 5.4) |

- **Must.** The score reads only what the instruments show: the place, whether an engine runs, whether a gate or a warning is open. It never reads the true state of the world. A fault that no instrument has shown cannot change one note.
- **Must.** Music enters and leaves by fading over several seconds. It has no stings, no hits and no swells timed to events.
- **Must.** The score does not judge. It plays no fanfare for a success and no lament for a failure, and it does not know the difference.
- **Should.** Music is present for less than a quarter of an ordinary session.

### 7.2 What it is like

The game's tone is earnest, dry and warm, and so is its music. It is slow, with few voices, long tones and room between the notes. It has no drums driving it forward and no choir telling the player what to feel. It leaves space for the loop, and it would rather stop than compete.

- **Should.** The score thins with distance from Earth. Near home it has several voices. Each boundary crossed takes something away, and at the heliopause it is close to a single held tone. The distance is the simulation's, so the driver is named.
- **Must not** be period pastiche. The campaign starts in 1951 and has no fixed calendar after that, so the music belongs to no decade.

### 7.3 How it is made

Generated music is barred, the technical design lists music as a purchase still to be quoted (technical design 06, section 6), and the production plan asks the executive producer to choose music that is bought or commissioned. The direction above holds whoever makes it. This document proposes a second way to try before that choice is made.

| | Written as notes and played by the game | Bought |
|---|---|---|
| What it is | Scores written as data by the same tools that write the code, performed by the game's own synthesizer | Recordings licensed for a sold game, its trailers and players' streams |
| For | Makeable by Claude. Can follow distance and place exactly. No license | Likely to sound better at once |
| Against | A synthesizer's timbre can sound cheap, and nobody on the team can hear it but the executive producer | Cost. A file that cannot go into a public repository |

The proposal is to try the first way on one short piece for the Pull-Back and let the executive producer judge it beside the reference set. If it does not pass, the music is bought or commissioned as the plan says.

## 8. The clock

- **Must.** Up to ten times normal speed, steady sounds keep their normal pitch (technical design 06). Above that, only ambience remains: a burst that happens then is not heard, and not made up for later.
- **Must.** A voice is never played faster or higher than it was made. Under a fast clock, calls appear as captions only.
- **Must.** Paused, the world is silent. The slow clock (GDD 8.1) slows events and does not lower pitch.

## 9. What gives way

When the audio budget is short, quality gives way in this order: the number of echoes, the number of small layers, the detail of sources far away, and the rendering for two ears. These never give way: delay, silence in vacuum, the loop and its captions, alerts, and safe output.

## 10. Reference sets

"The audio direction document must fix its own reference set" (GDD 9.6). The rules for a set are in [`reference/`](reference/README.md). A reference is listened to beside the game and never played in it or sampled.

| Set | Needed for | What it must hold |
|---|---|---|
| Night engine firing | Gate 1, The Stand | Fixed: three recordings, H1 to H3 |
| Crackle | Gate 1 | One clean recording of a large rocket, with no overload, that plainly crackles. None has been found yet: every launch recording measured so far overloads in its loud part |
| A launch at several distances | The first flight | The same launch from near and from far, with the delay and the loss of high bands |
| The cabin | The Seat | An ascent recorded from inside: rumble, the air, staging, cutoff and the quiet after |
| The loop | The Seat | Flight controllers and a crew on a loop through an ascent, for the cadence and brevity of the calls. For rhythm only: no voice or tone is imitated |
| Entry and landing | Orbit and return | A cabin through entry, parachutes and landing |
| The boom | Orbit and return | A returning capsule or stage recorded from the ground: the double thump, and how long before the landing it comes |
| Another world | Release 4 | Microphone recordings made on Mars |
| A world with thick air | Release 5, when Titan becomes landable (campaign design 4.4) | Any recording made in Titan's air. From memory, a probe recorded sound during its descent there in 2005. Unconfirmed |
| The score | Orbit and return | Three pieces of existing music that have the wanted restraint, named and not kept |

Each set says what it cannot show, as the night firing set does. Recordings are kept in the repository only when their terms allow it and someone has listened to all of them. The agents that choose and measure recordings cannot hear them, so every set's first listening is the executive producer's.

## 11. What is needed when

| Gate | Sound that must exist | From the technical design's stages |
|---|---|---|
| The Stand | Engine synthesis, the paths through air and wall, the ear, the alert, the Commit, captions. Voices are optional | Engine synthesis, captions |
| The Seat | The cabin, flight through air, sounders, the loop as captions, and voices if the speech tool is chosen | Cabin layers, radio as captions |
| Orbit and return | The signal's delay and loss, entry, the boom of a return, the score | Phrase bank, music |
| Release 1 | The phrase bank and its voices. The production plan chooses the speech tool after orbit and return is judged | |

## 12. Checks

These checks hold for every scene. Checks AUD-01 to AUD-11 are in the night firing sheet. The technical design's CON-15 (silence in vacuum, arrival time) and CON-16 (every template value has a phrase or is caption-only) are not repeated.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| AUD-12 | Every kind of source is late by its distance: an explosion, a thunderclap, a loudspeaker and a landing thud, each at 100 m, 1 km and 10 km in air at 15 °C | First arrival at 0.29, 2.94 and 29.4 s, each within one audio block | Simulation PRP-M23: distance over the speed of sound | Offline render |
| AUD-13 | Another world's air: a test source at 1 km on Mars and on Earth | Arrival at the distance over that air's sound speed, within one audio block | Simulation PRP-M23, with that world's air | Offline render |
| AUD-14 | Inside and outside in vacuum: an engine at full thrust, cabin pressurized, outside pressure zero | A listener 10 m outside hears nothing. In the cabin the engine is at least 20 dB above the fans, and doubling the thrust raises it by 3 dB within 1.5 dB | GDD 9.6. Simulation STR-M11 | Offline render |
| AUD-15 | Thin cabin air: a fan running while cabin pressure falls from 101 kPa to zero | The fan's airborne level falls at every step, and at zero only its structure-borne part is left | Section 2.3 | Offline render |
| AUD-16 | The loop is late by light time: a call sent from 384,400 km and from 1 AU | Voice and caption begin 1.28 s and 499 s after sending, within 0.05 s, and in the same frame as each other | Light time: distance over 299,792 km/s | Offline render and recorded frames |
| AUD-17 | The loop drops out: a recorded entry with blackout | No speech from the vehicle between the simulation's start and end of blackout (AER-M18). The caption line shows the loss within 0.5 s | Simulation AER-M18 | Offline render and recorded frames |
| AUD-18 | Voices are on a radio: every phrase in the bank, through the loop | Level outside 300 to 3,400 Hz at least 30 dB under the level inside | Section 5.1 | Build |
| AUD-19 | Voices can be told apart: every pair in the set | Mean pitch differs by at least 3 semitones, or speaking rate by at least 15% | Section 5.1 | Build |
| AUD-20 | No voice is sped up: any call at any clock rate | Played at its made rate within 1%, or shown as a caption only | Section 8 | Offline render |
| AUD-21 | The score keeps out: 20 recorded tests and flights | Score silent from 10 s before a Commit Gate opens until it is answered, from the Commit that starts a test or a burn until 10 s after its instruments show the last engine stopped, while a warning is unacknowledged, and after a loss until it is accepted | GDD 9.6. The night firing sheet, AUD-10 | Offline render |
| AUD-22 | The score cannot warn: one flight rendered twice, once with a fault that no instrument shows until a time T | The score's samples are identical in both up to T | GDD 9.6. Section 7.1 | Offline render |
| AUD-23 | Sounders follow instruments: every alert line, and every caution and warning that lights in the place the player is in, in 20 recorded flights | Each has its sound. The sound begins no earlier than the frame in which its instrument shows the cause, and no more than 0.1 s after. A caution or a warning in another place sounds no sounder where the player is, and what has no alert line has no alert notes | GDD 9.6. Section 6. Procedures design 4.7 | Offline render and recorded frames |
| AUD-24 | Nothing by sound alone: every alert, caution, warning and callout template | Each has a visible state or a caption | GDD 8.7 and 9.6 | Build |
| AUD-25 | Safe output everywhere: one scene of each kind, at each of the three ranges | True peak at or under −1 dBTP. No clipped sample | Section 4. The night firing sheet, AUD-06 | Offline render |
| AUD-26 | Mono holds: the same scenes folded to one channel as half the sum of left and right | Each third-octave band no more than 4 dB under the mean power of the two channels | Section 4 | Offline render |
| AUD-27 | The clock: steady sources at a quarter of normal speed, at 2 to 10 times, above 10, while it stands still, and at normal speed again after each of the last two | Pitch within 1% of normal up to 10 times, and when it is normal again. Above 10, no engine, mechanism, event or voice, and the ambience goes on. What happened then isn't made up for later. While the clock stands still, all is silent | Section 8. Technical design 06, section 8 | Offline render |
| AUD-28 | Engines have no recording: the inputs of the engine synthesizer | No sample is played. The manifest holds no engine sound | Technical design 06, section 8 | Build |
| AUD-29 | Layers are driven: every sound-effect layer | Each has a named driver for its level or its rate | Section 2.4 | Build |
| AUD-30 | Repeatable: `render_audio` run twice on the same views, in one program and in two, and with the views handed over from another thread | Identical samples | Technical design 06, section 8 | Offline render |
| AUD-31 | A burst is one blow as strong as the simulation says: 1.5 MJ heard from 60 m, and 4 MJ from 60 and from 150 m, in the open at sea level, in the list of events for its ten seconds. The one of 1.5 MJ also at a quarter of normal speed and at 10 times, 2 s after a faster clock, a second time after a rewind, while the link to the sound refuses pictures, and in a picture that stays for a tenth of a second among others of 1/144 s, at normal speed and at 10 times | Highest pressure 0.83, 1.31 and 0.36 kPa, each within 30%, and 0.83 kPa in all the other cases. It is heard once | Simulation FLR-M9, with one kilogram of TNT for every 4.184 MJ. Section 8 | Offline render |

Whether any of it sounds right is not a check. It is judged, beside a reference set, by one person (GDD 10.3).

## 13. The design's six questions

The audio direction adds five things that the game design document does not already describe. Each answers the six decision tests (GDD 2.6).

| | The adapting ear and its three ranges | The Commit's one sound | The go and no go round at a gate | Sound captions | The score thinning with distance |
|---|---|---|---|---|---|
| 1. Which noun | Site and Article. It is part of how both are heard, and it adds no state to either | Procedure: a Commit starts one, passes its gate or signs its waiver | Procedure | Site and Article, as heard | Article: the vehicle the player is with, whose distance from Earth drives it |
| 2. Prediction, Commit, finding out, hand-over | Finding out: it makes a hundred decibels fit a room | Commit | Commit: the gate's state is heard before the answer | Finding out | Supporting. It serves the hand-over: it is heard while Procedures run unattended, on the Pull-Back and during Run Ahead |
| 3. Which place | Wherever the world is heard | All four | The Console | Wherever the world is heard | The Pull-Back, the Manifest and the Record |
| 4. Headless, and against what | Yes. It is a stage after the pascals, tested by AUD-06, AUD-07 and AUD-25 | Yes. It is an event | Yes. It is the gate limits read out, and CON-16 covers its phrases | Yes. Each caption is an event with a time | Yes. The driver is distance |
| 5. Help | Not Help. It is a setting that fits the device | Not Help | Not Help. It changes no limit and no answer | Not Help. It is accessibility | Not Help |
| 6. Feel-review time | The night firing covers it | Heard at every Commit on the feel list. No time of its own | One gate in the first flight on the feel list | None | One listening with the score's first piece |

## 14. Open points

| Point | Owner |
|---|---|
| The speech tool and its license, and how many voices a phrase bank can afford | Technical design 06 |
| The music: written as notes and played by the game, or bought (section 7.3) | Executive producer, after one trial piece |
| The list of console positions and their call signs beyond the Stand, where the loop has one speaker, TEST CONDUCTOR (Procedures design 4.9). This document supplies how they sound. The campaign design gives no such list: it names the Crew of Era I and says where Consoles stand away from Earth (campaign design 2.14, 3.4 and 6.5) | The Procedure language and the Console (GDD 14.4) |
| A check that the rendered boom has the simulation's moment, rise and time between its bangs, as AUD-12 has for other sources. A new check needs an owner in the production plan first | Audio direction and the production plan, before orbit and return is built |
| Absorption of sound in air that is not Earth's. The simulation's formula is for Earth's air | Simulation |
| A clean recording that crackles, and any recording of an alcohol engine | Audio direction |
| The loudness targets in the night firing sheet, which are starting values to be tuned at the first listening | Executive producer |
| Figures quoted here from memory and still to be confirmed against a source: the density of the air on Mars, the speed of sound there and how fast that air takes the high bands, and the band of a voice radio | Audio direction, before the first review |
| Whether 28 voices that pass AUD-19 can be told apart by ear through the radio's band. Only seven of them differ in pitch alone, pace cannot be heard in a call of two words, and the check does not measure timbre. The count is a reckoning, and no voice has been made yet. Meanwhile the caption carries all of it, because it always says who speaks (section 5.1) | Audio direction with the technical director, when the speech tool is chosen (technical design 06) |
