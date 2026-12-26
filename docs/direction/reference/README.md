# Reference sets

The game design document asks the art direction to fix a reference set for each subject that has to look superb, and the audio direction to fix its own (GDD 9.5, 9.6). A subject is done when Puyang signs it off beside its set. Agents check that a picture is correct. Only the set and Puyang's eye say whether it is good.

Rules for every set:

- Real photographs or recordings of the real thing. Nothing generated, and nothing from another game or a film.
- Only material that is in the public domain or under a license that allows commercial reuse without a share-alike condition, which is the same rule the game's own content follows (technical design 06, CON-10). Each file is listed with its source and its terms.
- Chosen before the subject is built, by someone who is not building it.
- Each picture or recording says what it is the reference for, and what must not be copied from it.
- A file is kept in this repository only when its terms let us republish it and someone has looked at or listened to all of it. Anything else is listed by its record and its time codes, and working copies stay in the project's shared files.
- A reference is for judging. Nothing in a set is ever shipped in the game, sampled, traced or used in a trailer, a store page or an advertisement.

## Night engine firing

The set for the first static fire at night: three photographs and three recordings. It is used by [the scene sheet](../scenes/night-engine-firing.md), by experiment X-01 and by Gate 1.

### Photographs

All three photographs come from the NASA Image and Video Library. Its records name no photographer and no outside rights holder for any of them. NASA's media guidelines say that NASA content "generally [is] not subject to copyright in the United States", that it may be used "for educational or informational purposes, including photo collections, textbooks, public exhibits, computer graphical simulations and Internet Web pages", and that "NASA should be acknowledged as the source of the material": https://www.nasa.gov/nasa-brand-center/images-and-media/. That covers showing them here with their source. The same guidelines ask for clearance before an image that shows a NASA logo is used as cover art or in promotional content, and R3 shows the NASA emblem on the stand, so these pictures stay in this document and go nowhere else. Credit NASA, and do not imply that NASA endorses the game. No real emblem may appear in the game (GDD 9.7).

| File | What it is | Record | Source |
|---|---|---|---|
| [`r1-beads-marshall-1990.jpg`](night-engine-firing/r1-beads-marshall-1990.jpg) | A 40,000 lbf Pratt & Whitney engine for the National Launch System, fired at Test Stand 116, Marshall Space Flight Center, at dusk. The record does not name its propellants | NASA 9018491, dated 1990-09-05 | https://images.nasa.gov/details/9018491 |
| [`r2-key-light-marshall-1997.jpg`](night-engine-firing/r2-key-light-marshall-1997.jpg) | A duration test of the 40K Fastrac II engine (liquid oxygen and kerosene) at Test Stand 116, Marshall, at night | NASA 9705978, dated 1997-06-09 | https://images.nasa.gov/details/9705978 |
| [`r3-lantern-stennis-2015.jpg`](night-engine-firing/r3-lantern-stennis-2015.jpg) | The first RS-25 test (liquid oxygen and liquid hydrogen) on the A-1 Test Stand, Stennis Space Center, a 500-second firing at night | NASA SSC-2015-00064, dated 2015-01-09 | https://images.nasa.gov/details/SSC-2015-00064 |

The art direction chose these on 2026-12-26 from eighteen candidates. The thread building the scene searched separately and arrived at the same three. Its working folder, `/mnt/project-files/reference/night-engine-firing/`, holds the library's original files, six runners-up and a point-by-point reading of each photograph.

**What the photographs cannot show.** None of the three is an alcohol and oxygen engine, and we found no color night photograph of one with clear reuse terms. The set fixes the photographic qualities. The flame's color and clarity come from the simulation and from the written evidence in the scene sheet, section 4.3.

### Recordings

The game plays no recorded rocket. Its engine sound is computed from the engine (scene sheet, 5.1), and these three recordings are for the ear to judge by, as the photographs are for the eye. Puyang hears the take beside them. They are numbered H1 to H3, for heard, because S1 to S3 are the scene's stills.

| | What it is | Record | Passages to hear |
|---|---|---|---|
| H1 | A 14-inch hybrid rocket motor, solid fuel with gaseous oxygen, fired on an open stand at Marshall Space Flight Center. A 16-second clip that holds one firing of about 6 seconds | NASA PSI_Test-ID_28, dated 2025-04-28, credit NASA: https://images.nasa.gov/details/PSI_Test-ID_28 | The firing, 0:00 to 0:10 |
| H2 | RS-25 engine No. 2063, liquid oxygen and liquid hydrogen, fired on the Fred Haise Test Stand at Stennis Space Center. 5 min 28 s, about five minutes of it burning | NASA SSC_2026-01-22_RS-25_Engine_Test, dated 2026-01-22, no photographer named: https://images.nasa.gov/details/SSC_2026-01-22_RS-25_Engine_Test | The start, 0:05 to 0:45. The shutdown, 4:58 to 5:28 |
| H3 | The launch of Artemis II from Launch Complex 39B at Kennedy Space Center, heard by a microphone the record calls South Beach. 14 min 44 s, sound only. The library's original is one channel at 192 kHz | NASA KSC-20260401-AU-LMM01-0001-Artemis_II_Live_Launch_Coverage_South_Beach, dated 2026-04-01, credit NASA/Lorne Mathre: https://images.nasa.gov/details/KSC-20260401-AU-LMM01-0001-Artemis_II_Live_Launch_Coverage_South_Beach | The arrival, 7:50 to 8:50. The fade, 9:56 to 10:36 |

All three come from the NASA Image and Video Library, and none names an outside rights holder. The record of H3 is marked "PAO Approved For Release". NASA's media guidelines cover audio and video in the same words as images.

**The cuts are not kept in this repository.** Nobody has listened to them yet, so nobody can say that no voice or music lies under the engine. The five listening copies are in the project's shared files, at `/mnt/project-files/direction/reference/night-engine-firing/sound/`, and anyone can cut them again from the records with the time codes above.

What each one is for:

| | H1, a small motor close by | H2, an engine on a test stand | H3, a launch from far away |
|---|---|---|---|
| Hear in it | How hard a small motor starts and stops, and how much of its sound sits between 250 Hz and 4 kHz | A running engine that is restless and has no musical pitch. A start and a stop that happen in steps | Great power from far off: nothing at all, then a roar that is low and dull because the air has taken its highs |
| Do not take from it | A start with no valves, pumps or stutter. The absence of crackle | Its pitch and size (hydrogen, about twenty times our thrust), its slow start, its missing low end | The slow swell and the long fade of a rocket that climbs away. The depth of a vehicle hundreds of times as powerful. The harshness of its loudest minutes, which is partly the recorder overloading |

What was measured, on the library's web copies. Levels are in dB relative to full scale, because no copy is calibrated.

| | H1 | H2 | H3 |
|---|---|---|---|
| Start | 20 dB above the background within 0.1 s, full level within half a second | Sound begins at 0:11. A first level by 0:17, held to 0:23, and the running level by 0:25 | Background until 8:00.7. Then 10 dB up in 0.8 s, 20 dB up in 6 s, and full level, 37 dB over the background, after 15 s |
| Running | 5.5 s. The level holds within 1.5 dB either way | 4 min 45 s. The level wanders about 4 dB either way from one half second to the next | About a minute at full level |
| Stop | 9 dB down in the first half second, 25 dB down within a second and a half | A step down of 5 dB at 5:12, held four seconds. Then 16 dB in two seconds, and a quiet tail of seven seconds | A fade of about two and a half minutes |
| Balance by octave | Broad. The octaves from 250 Hz to 4 kHz lie within 6 dB of each other, and the strongest is at 1 kHz | Strongest from 1 to 4 kHz. Every octave under 250 Hz is 19 dB or more below the total | Low. Strongest at 125 Hz. The 2 kHz octave is 16 dB below the total in the loud minute and 25 dB below during the fade |
| Crackle: skewness of the rate of change, where 3 is plainly crackling | −0.1, none | −0.1, none | Not usable. It reads 13.7 during the fade, but the recording is overloaded there, and the figure may be the recorder's and not the air's. After 10:50, where nothing overloads, it reads −0.2 |
| Peak over average | 14 dB | 22 dB | 10 to 13 dB in the loud minute, flattened by the overload |
| Faults | The background changes after the firing. Ignore the clip after 0:09 | A narrow tone at 6,984 Hz stands 20 dB above its surroundings, cause unknown. The record does not say where the microphone stood | Overloaded from 8:09 to 10:50: the wave is cut off flat on its positive side, in the library's original file as in the web copy, so it happened at the microphone or the recorder. Both channels of the web copy are the same |
| Checked for speech and music | No narrow tones. The level is too steady for a voice | No narrow tones but the one above. The level is too steady for a voice | No narrow tones. The loud moments have no pitch, so they are not voices |

The numbers can be made again with [`measure_recording.py`](../checks/measure_recording.py). Its skewness is the statistic that check AUD-04 applies to the game's own sound.

The art and audio direction chose these on 2026-12-26 from nine recordings it fetched and measured. The thread building the scene took no part.

**What the set cannot show.**

- **Crackle.** No recording in the set shows it in a way that can be trusted. The scene asks for hard crackle at position A and at position C (skewness 9.6 and 8.5). H1 and H2 measure as not crackling, and their web copies may have lost what they had. H3 overloads exactly where it would crackle. So did every other launch recording we measured: six microphones at three launches all sit at full scale through the loud part. Crackle must never be made by distortion (scene sheet, 5.2), so an overloaded recording is the wrong teacher. The written evidence in the scene sheet and check AUD-04 govern, and a clean recording is still wanted.
- **Our engine.** None is an alcohol and oxygen engine of 93 kN. H1 is smaller and H2 and H3 are far larger, so none of them gives the pitch.
- **The bunker.** No recording was made behind 0.46 m of concrete.
- **Loudness.** None is calibrated. Loudness is judged by the scene sheet, 5.4.
- **A listener.** They were chosen from the records and from measurement, by an agent that cannot hear. Puyang's first listen is also the check that each is what its record says. If one holds a voice or music, the direction replaces it.

Also measured, and kept as study material:

| What it is good for | Record |
|---|---|
| The same launch as H3 from a microphone on the causeway. If the two files start together, as their equal length suggests, the sound arrives 21 s later there, so about 7 km farther off. Duller still, and overloaded harder | NASA KSC-20260401-AU-LMM01-0001-Artemis_II_Live_Launch_Coverage_Causeway: https://images.nasa.gov/details/KSC-20260401-AU-LMM01-0001-Artemis_II_Live_Launch_Coverage_Causeway |
| A full 500-second firing on the same stand as H2, with 97 s of the stand's own noise before the engine starts | NASA SSC_2025-06-20_RS-25_Engine_Test: https://images.nasa.gov/details/SSC_2025-06-20_RS-25_Engine_Test |

### Photographs kept as study material

Study material, not part of any test:

| What it is good for | Record |
|---|---|
| A vertical engine firing down at night: a see-through plume, sparkling deluge water, a glowing flame pit | NASA 9400164, 1993: https://images.nasa.gov/details/9400164 |
| A long jet against a purple dusk sky, with camera tripods for scale | NASA 9614482, 1996: https://images.nasa.gov/details/9614482 |
| A small engine on a busy stand, wet concrete with a streaky sheen | NASA 9413153, 1994: https://images.nasa.gov/details/9413153 |
| A whole stand at late dusk, steam running from white through amber to black | NASA SSC-20040819-S04145, 2004: https://images.nasa.gov/details/SSC-20040819-S04145 |

## The Stand by day

The set for the test stand in daylight: three photographs. With the night set above it makes up what Gate 1 is judged beside for plume and light. The night set's recordings serve by day too, because sound does not change with the light.

All three photographs come from the NASA Image and Video Library, from the collection of the Marshall Space Flight Center. Their records name no photographer and no outside rights holder. The terms are those quoted for the night set above: credit NASA, and do not imply that NASA endorses the game. D1 was taken before NASA existed, on a United States Army program, and is published in NASA's library like the rest. D3 shows the words "U.S. ARMY" on the stand and "UNITED STATES" on the stage. Nothing of that kind goes into the game (GDD 9.7), and like the night set these pictures stay in this document and go nowhere else.

| File | What it is | Record | Source |
|---|---|---|---|
| [`d1-no-flame-redstone-early-1950s.jpg`](stand-by-day/d1-no-flame-redstone-early-1950s.jpg) | A Redstone rocket (liquid oxygen and alcohol) fired in a small steel stand at the Redstone Test Stand, by day, in black and white | NASA 9513303, "early 1950's" | https://images.nasa.gov/details/9513303 |
| [`d2-clear-jet-j2-1960s.jpg`](stand-by-day/d2-clear-jet-j2-1960s.jpg) | A J-2 engine (liquid oxygen and liquid hydrogen) in a static firing, seen from close by against daylight. The record gives no date beyond the 1960s | NASA 6975832 | https://images.nasa.gov/details/6975832 |
| [`d3-cloud-saturn-1-1960.jpg`](stand-by-day/d3-cloud-saturn-1-1960.jpg) | One of the first firings of a Saturn I first stage (eight engines, liquid oxygen and kerosene) at Marshall, under an overcast sky | NASA 9808562, 1960 | https://images.nasa.gov/details/9808562 |

The art direction chose these on 2026-12-26 from twelve candidates and looked at each in full. No person can be recognized in any of them.

| | What to see in it | What not to take from it |
|---|---|---|
| D1 | The scene itself: an engine of our kind, with about four times our thrust, in a stand of our time, running in daylight. **No flame can be seen.** What shows that the engine is running is haze, dust and vapor drifting from the base, frost on the tank, and everything standing well back: a sandbag wall, a trailer with a loudspeaker, hoses, a board walk. This is how plain a small stand is, and how little a clean flame gives the eye by day | Its grays. It is a black and white negative, so it teaches nothing about color and little about brightness |
| D2 | A clean jet close up by day: below the nozzle there is no bright flame, only pale streaks and a white floor of vapor. The hardware is lit from two sides at once, cool daylight from behind and warm firelight from the right. Bare metal, lines and frost are all readable | Its size and its propellant. It burns hydrogen and has about ten times our thrust. Our alcohol flame is a little more visible than this, pale yellow, and still loses to the sky |
| D3 | The cloud by day: it is the largest thing in the picture, far larger than the stand, lit gray by the sky and warm only where it is near the flame, and it leans with the wind. Green ground and a dull sky give the true key of an overcast day | Its flame. Eight kerosene engines have about seventy times our thrust and give many thousands of times our light, so they show plainly by day. Ours would not |

**What the set cannot show.** A color photograph of an alcohol flame by day, which we did not find with clear terms. The pale yellow of our jet in daylight comes from the simulation. A hard, low Sun on bare steel is also missing: D2 has daylight from behind and D3 an overcast sky. Until a better picture is found, sunlight on hardware is judged against the white card and gray card checks of the technical design and against ordinary experience of sunlit steel.

Study material, not part of any test:

| What it is good for | Record |
|---|---|
| A small methane engine in daylight, from a stand camera: a faint blue cone under the nozzle and frosted lines. A video frame with blown highlights | NASA SSC-20120625-S01319P, 2012: https://images.nasa.gov/details/SSC-20120625-S01319P |
| A large stand at dusk under a deep blue sky, with a kerosene flame smeared by a long exposure | NASA 6413599, 1964: https://images.nasa.gov/details/6413599 |
| A rocket of our time waiting in its stand, in black and white: the shape of a 1950s stand, its ladders and platforms | NASA 9306795, late 1950s: https://images.nasa.gov/details/9306795 |

## Sets still to fix

Each set below is fixed before its subject is built, by someone who is not building it, and under the rules at the top of this page. The art direction (section 10) and the audio direction (section 10) say what each must hold.

| Set | Kind | Needed before |
|---|---|---|
| A clean recording that crackles | Recording | The Stand is judged |
| A hard, low Sun on bare steel, to add to the Stand by day | Photograph | The Stand is judged |
| Plume at altitude, and a launch at several distances | Photographs and recordings | The first flight |
| Sky from the ground to orbit, and Earth from orbit | Photographs | The Seat is judged |
| The default launch site, Cape Canaveral: its coast, ground cover and weather by day and at night (campaign design 2.7) | Photographs and recordings | The first flight |
| Hardware and instruments | Photographs | The Seat is judged |
| The cabin, and the loop | Recordings | The Seat is judged |
| Reentry, and entry and landing | Photographs and recordings | Orbit and return is judged |
| Earth's night side from orbit, as an eye sees it: the lights of settlement under clear air, under cloud and near the limb (campaign design 4.6) | Photographs | Orbit and return is judged |
| The score | Three named pieces of music, not kept | Orbit and return is judged |
| Jupiter, and the Moon from a low pass | Photographs | Release 1 |
| Every body that has distant detail in release 1, from the distance of a flyby: the Sun, Mercury, Venus, Mars with Phobos and Deimos, Bennu, Ceres, Io, Europa, Ganymede, Callisto, Saturn with its rings, Titan, Enceladus, Uranus, Neptune, Triton, and Pluto with Charon (campaign design 4.2) | Photographs | Release 1 |
| The other two launch sites of release 1, Kourou and Kodiak, as for Cape Canaveral | Photographs and recordings | Release 1 |
| The Moon's surface | Photographs | Release 2 |
| Mars from a low pass and from its surface, and its sound. Phobos, Deimos and Bennu from close by and from their surfaces (campaign design 4.2 and 4.3) | Photographs and recordings | Release 4 |
| Ceres, Europa, Ganymede, Callisto, Titan and Enceladus from a low pass and from their surfaces, Saturn and its rings from close by, and Titan's sound (campaign design 4.2 and 4.4) | Photographs and recordings | Release 5 |

If a release must shrink, the campaign design sets which bodies give up close detail first: Bennu and then Deimos in release 4, and Ganymede, then Enceladus, then Europa in release 5 (campaign design 4.3 and 4.4). Their sets are then not needed for that release.

## The map of Earth's night lights

This is not a reference set. A reference is looked at beside the game and never used in it, and this map would be used in the game: the art direction draws the lights on Earth's night side from one measured map, as it is (art direction, section 2, and campaign design 4.6). Clearing a map for use belongs to the license manifest (technical design 06, section 5). What follows is what the art direction needs from the map, and what two candidates say about themselves.

The map to seek is an average over a year, with fires, fishing fleets and aurora removed, in physical units, on a grid fine enough for a view from orbit. If only a map of a single night can be cleared, the campaign design is told before anything is built on it.

Both candidates were read on their own pages on 26 December 2026. Neither is cleared, and neither page settles its terms.

| Candidate | What its page says | What its page does not say |
|---|---|---|
| NASA Black Marble, the yearly product VNP46A4: https://ladsweb.modaps.eosdis.nasa.gov/missions-and-measurements/products/VNP46A4 | A yearly composite of night lights, corrected for moonlight and for the air, on a global grid of 15 arc seconds, from 2012 on. Radiance in nW·cm⁻²·sr⁻¹. It comes as one composite with snow on the ground and one without. It gives a citation and the identifier 10.5067/VIIRS/VNP46A4.002 | Any license or terms of use. Whether fires, boats or aurora are removed from the yearly product |
| Earth Observation Group, the annual product VNL V2, of which V2.2 is the latest, in its layer "average-masked": https://eogdata.mines.edu/products/vnl/ | An average over a year, made from monthly averages without cloud, on a grid of 15 arc seconds from 75° N to 65° S, in nW/cm²/sr. Sunlit, moonlit and cloudy readings are left out, outliers are removed to discard burning, and the background is set to zero. "Many" of its data are under the Creative Commons Attribution 4.0 license, and it asks for credit to the Earth Observation Group, Payne Institute for Public Policy | Whether aurora is removed. Whether this product is among the "many": the license document it points to has not been read |

A cell of 15 arc seconds is about 460 m at the equator, which is the "half a kilometer" of the art direction.

The credits name the map, say when it was measured, and say that the color of the lights is chosen and not measured (art direction, section 2).
