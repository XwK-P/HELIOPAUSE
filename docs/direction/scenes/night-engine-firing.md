# The night engine firing

This sheet sets how HELIOPAUSE's first engine test looks and sounds at night, how the player reads it, and how it is judged. It is written first because the scene is being built first: it is experiment X-01 of the technical design ("Can we make one beautiful thing?") and the heart of Gate 1, The Stand (GDD 12.2). It is also signature moment 1 of the game: "The first static fire, whose sound arrives seconds after the light" (GDD 1.5).

Status: direction for the build, 2026-12-26. Physical numbers marked *provisional* are this sheet's own estimates. The simulation team is writing the plume, light and sound models (PRP-M21 to PRP-M23) and a worked page for this firing (`docs/simulation/missions/first-static-firing.md`). When those land, their numbers replace the provisional ones here, and the look and the rules stay.

How to read the labels: **must** is what the scene is judged on. **Should** is what makes it better and may slip to the next round. **Must not** is a known way to make it look or sound fake.

## 1. What the scene has to do

A small engine fires on an improvised steel stand in the dark. The flame is the only strong light for a kilometer. You see it before you hear it.

Three things are being proved, and every choice below serves one of them.

1. **The flame is a light, not a picture of one.** Everything you see during the firing is lit by the plume, by steam the plume lights, or by a few small lamps. Take the plume away and the frame goes dark (GDD 9.5, "light is never a setting").
2. **The sound is late.** At the observation point the light arrives at once and the roar arrives three seconds later. At shutdown the light dies and the roar goes on for three more seconds (GDD 9.6).
3. **Nothing is canned.** Plume shape, color, brightness and sound all come from the engine's state and the air around it. A different engine would look and sound different without anyone drawing or recording anything (GDD 9.5, 10.1).

**What is judged.** Puyang looks at three stills and one 20-second take beside the three reference photographs in section 3 and says, or does not say, "I would put this in the trailer" (technical design 09, X-01). Before that, agents check the numbers in section 8, because where a moment has a physical measure the number comes before the review (GDD 10.4).

## 2. The facts of the scene

Agreed with the simulation thread and the build thread on 2026-12-25.

| Fact | Value | Owner |
|---|---|---|
| Engine | Liquid oxygen with 75% alcohol, turbopump driven by a hydrogen peroxide turbine, 93 kN at sea level. This class existed in 1951 | Simulation |
| Nozzle | Exit diameter about 0.4 m, exit Mach about 2.5, exit pressure 0.87 to 1.0 bar, so close to matched at sea level. *Provisional* | Simulation |
| Stand | The engine fires straight down. A free jet of 9 exit diameters (about 3.6 m) is visible between the nozzle and a water-cooled deflector that turns the exhaust sideways along the ground | Build thread's layout |
| Position A, close | 60 m from the nozzle, about 60° off the direction the deflected exhaust travels. No person could stand here: it is a camera and a microphone | Direction |
| Position B, bunker | 150 m, behind the stand at about 120° off the exhaust direction, seen through a slit | Direction |
| Position C, observation point | 1,000 m, at about 75° off the exhaust direction, in open air on slightly higher ground | Direction |
| Sound delay at 15 °C | 0.18 s at A, 0.44 s at B, 2.94 s at C | Computed, section 8 |
| Firing length | The worked page sets it. Real firings of this engine class ran 15 to 68 seconds, most often about 30 | Simulation |
| Air | Night, clear, no Moon, a light wind that carries the steam away from A and C | Direction |

Real control points of the period stood 60 to 90 m from the stand and invited spectators about 275 m away. The 1,000 m observation point is the game's own: GDD appendix C.7 calls the three seconds "a design figure for the game's first firing, not a real-world fact".

One open point for the simulation thread: the nearest real engine of this class burned 95% alcohol by one account, not 75%. The game's engine is its own design, so 75% stands unless the simulation thread changes it.

## 3. The three reference photographs

X-01 asks for three photographs of real engine tests, chosen before work starts by someone who is not building the scene. The art direction chose these three, and the build thread's own search arrived at the same three. They are NASA photographs. The library records name no photographer and no outside rights holder, so they are United States government works, free to reuse with credit to NASA and without implying NASA's endorsement. Files, sources and rights are in [`../reference/README.md`](../reference/README.md).

| | Photograph | It is the reference for | Do not take from it |
|---|---|---|---|
| R1 | ![R1](../reference/night-engine-firing/r1-beads-marshall-1990.jpg) A 40,000 lbf engine fired at dusk, Marshall Space Flight Center, 1990 (NASA 9018491) | **The jet.** A chain of bright shock nodes in a narrow, see-through jet. Each node is dimmer and softer than the last. The stand's posts show through the gas between nodes. Low spray under the jet, and one streaky reflection on wet ground | The green tint, which is partly film. The count of nodes, which comes from our own flow (section 4.2) |
| R2 | ![R2](../reference/night-engine-firing/r2-key-light-marshall-1997.jpg) A kerosene engine at night from close by, Marshall, 1997 (NASA 9705978) | **The flame as the key light.** Steel that faces the fire is warm and bright, steel that faces away is black, and there is almost no fill. Light falls off fast. Soft-edged shadows point away from the fire. Wet concrete carries a dull warm sheen. Small lamps stay visible as separate cool points | The flame itself. Kerosene burns opaque and creamy with soot. Ours is dimmer, cleaner and see-through |
| R3 | ![R3](../reference/night-engine-firing/r3-lantern-stennis-2015.jpg) A hydrogen engine at night seen across water, Stennis Space Center, 2015 (NASA SSC-2015-00064) | **The distant view.** A small clipped source at the foot of the stand and a steam cloud many times larger than the stand, lit from inside, bright near the fire and falling to dark gray on its far side. The stand's own lamps as tiny points. Most of the frame is dark | The strong yellow, which comes largely from a long exposure and sodium lamps |

Six more photographs in the same folder are study material and not part of the test.

**None of the three is an alcohol engine.** We found no color night photograph of an alcohol and oxygen engine with clear reuse terms. The photographs therefore set the photographic qualities: how a plume exposes, how it lights its steam and its stand, how much of a night frame stays dark. The color and clarity of our flame come from the simulation and from the evidence in section 4.3.

## 4. The picture

### 4.1 The light sources

Only these exist in the scene. Each is a real feature of the simulation, the Site or the sky, and there is no other light, fill or ambient term (GDD 9.5). Check ART-01 turns them all off and expects black.

| Source | What it is | Level |
|---|---|---|
| Stars | The night sky. No Moon in this scene | About 0.002 lux on the ground |
| Work lamps | A handful of incandescent floodlights on the stand, 2,800 to 2,950 K, warm white. One small red lamp on top. No sodium lamps (wrong period) and nothing that looks like a modern white LED | 20 to 50 lux on the working levels. Filaments are tiny points near 10⁷ cd/m² |
| The plume | Emission of the exhaust gas, from the simulation's light model | *Provisional* 10³ to 10⁵ cd/m², far dimmer than kerosene. PRP-M22 owns the number |
| Lit steam | Steam and spray that scatter the plume's light. This is the largest bright thing in every wide view | Two to four and a half stops under the plume beside it |
| Hot metal | **Should**, since the technical design builds hot surfaces at The Seat. The deflector and anything else the simulation heats past about 800 K glows as a black body at its simulated temperature | From the HEAT packet |

A stop is a factor of two in light. Because every lit surface gets its light from the plume, each sits a fixed number of stops under it whatever the plume's true brightness turns out to be. This ladder is the direction's estimate and the reference photographs agree with its shape:

| Surface | Stops under the plume |
|---|---|
| Steam beside the plume | 2 to 4.5 |
| Stand steel a few meters from the fire, facing it | 5 to 8 |
| Flat ground 10 m away | about 9 |
| Flat ground 30 m away | about 14 |
| Flat ground 100 m away | about 19 |
| Starlit ground | 22 to 29 |

So in any exposure that shows the steam, the unlit night is black, the stand is lit edges against darkness, and the steam is both the key light and the backdrop.

### 4.2 The plume, zone by zone

| Zone | What it is | How it looks | The common mistake |
|---|---|---|---|
| Nozzle exit | Gas leaving at about Mach 2.5 and 1,700 to 1,800 K, close to outside pressure | A column the width of the nozzle. It does not bulge and it has no flat bright disk across it. The nozzle stays a readable dark shape with a lit rim | A fat barrel, a bright disk, or bloom that swallows the nozzle |
| Shock cells | Weak crossing shocks reheat the gas every 3 exit diameters or so (about 1.2 m) | **Must.** Bright nodes with dim, clear gas between them. Three fit above the deflector in this layout, each softer than the one before. Spacing stretches as chamber pressure rises at start and collapses at shutdown | Identical nodes, hard painted diamond shapes, or a count that was drawn and not computed |
| Core between nodes | Expanded, cooler gas | Dim and see-through. The stand's steel behind the jet reads through it | An opaque flame with a hard edge |
| Outer mantle | The engine runs fuel-rich and cools its wall with alcohol, so the jet has a skin of unburned fuel that burns where it meets air | A thin warmer, brighter sheath that thickens downstream. Slightly ragged, alive at its edge | One flat color from axis to edge |
| Turbine exhaust | Steam and oxygen from the peroxide turbine, from its own small duct | **Should.** A white jet that does not glow. It is lit only by the plume, and where its oxygen touches the fuel-rich mantle the mantle brightens | Leaving it out, or making it a second flame |
| Deflector | The jet is re-shocked, slowed and turned | The hottest, largest bright area in the scene and the main source of light on the stand. Cooling water flashes to steam here | Lighting the stand only from the thin free jet |
| Deflected flame | Afterburning exhaust running along the trench | A ragged, slower, visibly moving flame that dissolves into steam with no boundary | A hard end to the flame |
| Residual flame | Propellant left below the valves after shutdown | A lazy, soft, yellow flame at the nozzle lip for a few seconds, with no nodes | Cutting from full flame to nothing in one frame |

The start runs these in order: sparks from the igniter in the nozzle, a soft ragged low-pressure flame with no nodes (the nozzle is not yet running full), a burst of steam from the turbine exhaust, then within about a second the jet attaches, straightens and hardens while the nodes appear and stretch to full spacing. The simulation's start model (PRP-M7) sets the times. Shutdown is the same in reverse and then the residual flame.

### 4.3 Color

**Must.** The plume is a translucent **yellow-orange**, whiter at the nodes, deeper orange toward the edges and the tail.

The best evidence is a 1949 spectrograph study of the V-2's alcohol and oxygen jet (Ballistic Research Laboratories Report 708). Nearly all its visible light came from traces of sodium and other impurities. The hydrocarbon bands that make a flame blue were too weak to detect, and the report mentions no soot. Sodium needs only parts per billion to color a flame, and a fuel that is a quarter water carries far more than that.

This also explains the nodes. Sodium's light rises about 1.8 times for every 100 K near 2,000 K, so the modest heating at each shock makes the gas there many times brighter than the gas between. The nodes are bright because they are hot, and the simulation should produce them from temperature and not from a pattern.

- **Must not** be blue or violet. Blue belongs at most as a faint trace in the outer mixing layer.
- **Must not** look like kerosene: opaque, creamy, sooty. There is no black smoke anywhere in this scene.
- **Must not** be one saturated orange. The hottest parts go to white on screen, with color at their edges (section 4.8).
- The steam has no color of its own. It takes the color of whatever lights it, so it is warm near the fire and gray to blue-gray where only the sky reaches it.
- The lamps are a different white from the fire and stay recognizably so.

### 4.4 Motion

The gas crosses the free jet in about 2 milliseconds. In one frame at 60 frames a second it would travel about 30 m. The eye and the camera both see an average.

- **Must.** The supersonic core looks still: a steady blade of light with steady nodes. Fine streaks along the flow are right. Any texture that visibly scrolls is wrong at every speed.
- **Must.** Visible motion belongs to the slow parts: the ragged edge of the mantle, the deflected flame, the steam and the spray.
- **Must.** The fire's unsteadiness shows as fine moving structure and as slow changes under 3 times a second. The whole plume does not pulse in brightness. The light on the stand and steam comes from the same field as the visible flame, so the two stay in step frame by frame.
- If the simulation says the engine is chugging (PRP-M9), the plume, its light and the sound all show it together, and only then.

### 4.5 Steam, vapor and dust

- **Must.** The steam cloud leaves the deflector sideways, along the ground, in the direction of the exhaust. It is larger than the stand within a few seconds and keeps growing. It does not rise straight up from the engine.
- **Must.** It is lit from inside. It is brightest where it leaves the deflector and on faces turned to the fire, with dark creases between billows, and it falls to dark gray on its far side and top. It is never evenly white, and it never glows on the side away from the fire.
- **Must.** Near the source it has crisp, lumpy billows. Farther away it becomes soft, flat haze. It drifts with the scene's wind.
- **Should.** Low spray and mist hug the wet ground under and beyond the jet.
- **Should.** Before the firing, cold white vapor vents from the oxygen tank and pools low, lit only by the lamps. Frost whitens the oxygen lines. A historical account calls the vent plume the sign that the tanks are full.
- **Should.** Dust and grit lift where the deflected exhaust meets dry ground beyond the trench.
- **Must not** repeat visibly, sit still like a painted card, or pop when the camera moves.

### 4.6 The stand and the ground

The stand should look improvised, not designed. The best-documented small stand of the period was welded from salvaged steel for 25,000 dollars, and nearly all of that went into its concrete base.

- **Must.** An open steel frame on a heavy concrete foundation, with the engine and its plumbing exposed. Mismatched steel sections, visible welds and bolts, one outside stair, two working platforms, railings that give the eye a sense of size. The build thread's own layout and height stand.
- **Must.** A flame deflector of the elbow type: a steel bucket with rows of small water holes that discharges sideways into a trench.
- **Must.** Wet concrete around the stand. Wet ground shows a broad, broken, streaky reflection of the fire. It is not a mirror and it is not dry.
- **Should.** Tanks with their lines: a frosted oxygen tank, an alcohol tank and a small peroxide tank. Cable runs toward the bunker. A plain lamp post or two.
- **Should.** The engine's serial number stenciled where the close view can read it. A serial number carries a machine's whole history in this game (GDD 9.3), and this is the first one the player meets.
- **Must not** show any person, face or figure (GDD 9.4). The stand is cleared before a firing, so the empty site is also the true one. No real names or emblems appear anywhere (GDD 9.7).
- The ground beyond the concrete is open and nearly flat. The build thread's placeholder ground is fine for X-01. The Site's real terrain arrives with the campaign's launch site.

### 4.7 Sky and night

- **Must.** The sky is dark but not black, and the horizon reads as a silhouette against it.
- **Should.** Stars before ignition, as many as a dark site shows. They vanish when the eye adapts to the fire and return slowly after shutdown. The technical design owns where the star data comes from, and a correct statistical star field is acceptable for X-01.
- **Should.** Night seen by the eye loses its color, as real night vision does: below about 0.01 cd/m² the picture goes to gray weighted toward blue-green, and it returns to full color by about 3 cd/m². Lamp-lit and fire-lit surfaces are always in full color.
- **Must not** use a saturated blue "night" grade.

### 4.8 Exposure, glare and tone

The technical design already gives two exposures (03, section 8). The direction fixes how each behaves here.

**Camera exposure** is fixed by hand, like a photograph. The three judged stills use it, because they are compared with photographs. Set it so that the brightest tenth of the lit steam sits between 60% and 90% of display white. The plume's hottest parts then clip to white by two to four stops, as they do in the references, and only a few percent of the frame is clipped.

**Eye exposure** is what the player sees in play, and the 20-second take uses it.

| Behavior | Direction value |
|---|---|
| Toward brighter | Within 0.5 stop of settled in 1 second or less, with no overshoot and no ringing |
| Toward darker | 3 stops in the first 1.5 seconds, then about 1 stop every 4 seconds |
| What that means after shutdown | The lamp-lit stand returns in about 15 seconds and the stars in about a minute. A real eye takes ten times longer, and we compress it on purpose |
| What it meters | The lit steam and structure, not the plume's core |

The technical design says eye exposure adapts "over about a second". The direction keeps that toward brighter and asks for the slower return toward darker, because the slow return of the dark is half of this scene. It is one parameter, and it is listed in section 11.

At ignition the first third of a second is overexposed and then settles. That flash is correct, and it is one rise, not a flicker.

**Glare.** The eye scatters about a tenth of the light that enters it into a wide veil. Draw that and nothing else.

- **Must.** Glare conserves energy and applies to every pixel in proportion. It is never switched on by a brightness threshold.
- **Must.** It never erases the nozzle, the deflector or the nearby steel.
- **Should.** Short streaks only on sources that look like points: the lamps, and the fire itself from position C.
- **Must not** add lens dirt, colored ghost discs, long horizontal streaks, film grain, a dark vignette or color fringing. None of these has a source in the scene.

**Tone.** The picture is carried in physical units and mapped to the screen once.

- **Must.** A bright colored source goes to white at its core and keeps its color at its edges: a white core with a yellow-orange shine.
- **Must not** leave a flat patch of saturated orange or yellow, and must not skew hue toward green or pink as it brightens.
- The builder chooses the transform and shows it beside the photographs. A formula is preferred to a data table, since everything in this game is made from code.

**Flash safety.** A single ignition is safe. The risk is fast flicker of the fire lighting a large area.

- **Must.** The take passes the web accessibility rule for flashes (no more than three flashes in any second, WCAG 2.3.1), measured on the recorded frames.
- **Must.** With reduced flash on (GDD 8.7), fire-lit areas never swing by more than 5% of display white more than once a second, and the ignition rise is slowed so the frame never exceeds its settled brightness. This limits the display, not the light: exposure, shadows and every instrument stay the same.

### 4.9 Heat shimmer

- **Must.** Shimmer appears only where hot gas lies between the camera and what is behind it: over the deflected exhaust, at the plume's edges and above hot metal. It moves with the rising air.
- **Must.** It is small. Real shimmer bends light by a thousandth of a radian or less, which is under a pixel on a wide view and a few pixels through a long lens. Scale it with the lens.
- **Must not** wobble the whole frame, tint anything, add highlights or touch the interface. If it reads as water or glass it is too strong.

### 4.10 The checklist the picture is judged on

The build thread's reference folder carries a fifteen-point list of what the picture must do and a ten-point list of what would make it look fake. The direction adopts both with two changes: the number of shock nodes is whatever the flow gives (three in this layout, not "at least four"), and the alcohol flame is yellow-orange, not blue-violet (section 4.3).

## 5. The sound

### 5.1 Rules

1. **Sound is computed in real units and arrives when it would.** Every source is worked out as pressure in pascals at the listener, delayed by distance over the speed of sound in the scene's air. Only then is it fitted to the speakers (section 5.4).
2. **The engine's sound is synthesized from the engine.** Its loudness follows thrust times exhaust speed and its pitch follows exhaust speed over nozzle diameter. A bigger engine roars lower, a faster exhaust roars louder. No recording of a real rocket is played (technical design 06).
3. **The listener stands where the camera stands.** Moving the camera changes delay, loudness and tone. It never bends pitch: only real bodies moving through air do that.
4. **No music.** The score stays out from the Commit until well after shutdown (GDD 9.6).
5. **Nothing is known by sound alone.** Every callout has a caption, and every event the player must know appears on screen (GDD 8.7, 9.6).

### 5.2 The layers

| Layer | When | Character | Driven by |
|---|---|---|---|
| Night | Always | Light wind over open ground. Very quiet. This silence is what the roar is measured against | Wind from the scene's air |
| Vent and frost | Before the firing, near the stand | A thin hiss from the oxygen vent, small ticks from frosted metal | Tank and wall states |
| Valves | Start and shutdown | Dry clacks, a few of them, close to the stand | Valve commands |
| Igniter | Start | A fizz and crackle of sparks, small | Engine state: Ignition |
| Light-up | Start | One soft low thump as the chamber lights. A harder bang only if unburned propellant has pooled, which the simulation knows (PRP-M7) | Chamber pressure rise |
| Turbine | Start, running, shutdown | A rising whine at the shaft's own speed and its blade tones, with a hiss of steam from the turbine exhaust. Mostly masked at mainstage, heard again as it runs down | Shaft speed |
| **The roar** | Mainstage | A broad roar with no musical pitch. For this engine its strongest band is near 90 to 130 Hz, far higher and harder than the deep rumble of a big rocket. It falls slowly toward high frequencies. It comes mostly from the deflector and the deflected flame, not from the nozzle | Thrust, exhaust speed, exit diameter |
| **Crackle** | Mainstage, in the loud direction | A tearing, popping edge on top of the roar, like a sheet being ripped. It is made by sudden pressure rises in the wave, and it is what tells small speakers that the source is powerful | Exhaust speed and the angle to the flow |
| Water and steam | From deluge on until well after shutdown | Hiss, spatter and a soft steam roar at the deflector | Water flow, deflector temperature |
| Chug and squeal | Only if the simulation says so | A low stutter (chug) or a steady tone at the chamber's own frequency (instability). Both also show on the instruments and in the flame | PRP-M9, PRP-M10 |
| Echo | After any loud change | The roar returning late from the bunker wall, the tanks and distant ground, each at its true delay. Outdoors there is no reverberation, only echoes | The Site's named surfaces |
| Shutdown | Shutdown | The roar collapses in under half a second. A chuff, the turbine winding down, the flutter of the residual flame | Engine state: Shutdown |
| Aftermath | After shutdown | Steam hiss fading, water running, hot metal ticking as it cools, wind returning | Wall temperatures |

**Must not** use: a recorded rocket, a cinematic "whoosh" or bass drop, a low rumble added for weight, a ringing-ears tone, or any alarm that sounds before an instrument shows its cause.

Crackle cannot be faked with distortion. Listening tests on jet noise found that a signal can match a crackling recording in loudness, spectrum and waveform lopsidedness and still not crackle. What matters is how fast the pressure rises, measured as the skewness of the pressure's rate of change. Check AUD-04 measures exactly that.

### 5.3 What each position hears

Levels are *provisional*. The spread covers the simulation's present formula (STR-M11) and the measured loud direction of real rockets, before the deflector and cooling water take 3 to 10 dB away.

| | A, close, 60 m | B, bunker, 150 m | C, observation point, 1,000 m |
|---|---|---|---|
| Delay | 0.18 s | 0.44 s | 2.94 s |
| Level outdoors | 130 to 138 dB, at the edge of pain | 122 to 130 dB | 106 to 114 dB, very loud |
| Character | Everything at once: valves, turbine, light-up, then a wall of roar with hard crackle. Position A sits in the loudest direction on purpose | Heard from inside: a deep, dull rumble through the wall and a thinner, brighter leak through the slit, in a small hard room. About 80 to 90 dB | First silence. Then a softer, deeper roar with the top taken off by a kilometer of air, and crackle arriving as soft thumps and ticks. No valves, no turbine |
| At shutdown | The roar stops almost with the light | The rumble stops just after the light | The light dies and the roar continues for three seconds, then stops, then the echo |

### 5.4 Loudness: the ear

The real difference between the quiet night and the roar is about 80 dB, and no living room can play that. The direction treats hearing the way the picture treats seeing.

- **Must.** The ear adapts. A window of loudness follows the loudest sound present: it tightens within a few hundredths of a second when something loud arrives and relaxes over several seconds afterward. Quiet sounds below the window fall away during the roar and return slowly after it, as hearing does.
- **Must.** Loudness on the speakers is safe and bounded: peaks never pass 1 dB under full scale, and nothing clips.
- **Must.** Three ranges for three kinds of listening, which change only how wide the window is: wide (headphones, about 40 dB), medium (the default, about 30 dB) and narrow (small speakers or late at night, about 18 dB). They limit the speakers, not the simulation. Delays, spectra and events are identical in all three.
- **Should.** The roar's weight survives small speakers. Its strongest band is near 100 Hz, which laptop speakers cannot play, so the detail from 300 Hz to 2 kHz and the crackle from 3 to 8 kHz must carry the sense of power. Every build is also heard through a filter that removes everything under 200 Hz, and in mono.
- **Should.** A game controller rumbles with the low part of the arriving sound, and so it too arrives late.
- The radio loop is worn at the ear, so it stays inside the window: during the roar it is never more than about 14 dB under the loudest sound. It can still be lost when its signal is lost, which is a different matter (GDD 9.6).

Starting targets, to be tuned by ear at the first review: before ignition the night sits 35 to 40 loudness units below where the roar will sit. At the default range the roar's loudest few seconds measure about −12 LUFS.

### 5.5 Callouts and captions

Voices are optional for X-01, because the speech tool is not chosen yet (technical design 06). Captions are not optional. Each callout is a line of templated text with its speaker, shown at the moment it is spoken.

| When | Speaker | Line |
|---|---|---|
| Before the count | TEST CONDUCTOR | "All personnel stand clear." |
| | TEST CONDUCTOR | "Recorders on." |
| Last seconds | TEST CONDUCTOR | "Three. Two. One." |
| First flame | TEST CONDUCTOR | "Ignition." |
| Full thrust | TEST CONDUCTOR | "Mainstage." |
| Valves closed | TEST CONDUCTOR | "Shutdown." |
| A few seconds later | TEST CONDUCTOR | "Shutdown at fourteen seconds. All channels recorded. Good test." |

The loop travels by wire, so at the observation point "Ignition" arrives with the light and three seconds before the sound. That is the first lesson in delay, and the game will teach it again at every distance up to the heliopause.

**Should.** The stand's own loudspeaker repeats "All personnel stand clear" across the site. At position C the player hears it twice: at once on the loop, and three seconds later, faint, through the air. It costs almost nothing and it plants the delay before the engine lights.

The tone is the game's: earnest, dry, no exclamation marks (GDD 9.2). The speaker is named by position and never shown.

## 6. The sequence and the take

### 6.1 The firing

Times are from first flame and come from the simulation's start and shutdown model. The values here are only to show the order.

| Time | Event | Picture | Sound at the stand |
|---|---|---|---|
| Before | Tanks full, stand clear | Lamps, vent vapor, frost, stars | Night, vent hiss |
| −3 s | Count | The same | Valves |
| 0 | Igniter, then first flame | Sparks, then a soft ragged yellow flame lighting the underside of the stand | Fizz, then a soft thump |
| 0 to 0.8 s | Turbine spins up | Steam from the turbine exhaust. The jet attaches and hardens, nodes appear and stretch. The frame overexposes, then settles. Stars vanish | Rising whine, steam, the roar building |
| 0.8 s on | Mainstage | Steady blade with three nodes. Steam cloud growing sideways along the ground, lit from inside. Long soft shadows from the stand's legs. Reflection on wet concrete. Lamps reduced to small points | Roar and crackle |
| Shutdown | Valves close | Nodes shorten and vanish in under half a second. Residual flame at the nozzle lip. The steam goes dark from the inside out | Roar collapses, chuff, turbine winding down |
| After | Cooling | Lamps slowly reclaim the stand. The deflector glows dull red if it got hot. Steam drifts off. Stars return over a minute | Hiss, water, ticking metal, echo, wind |

### 6.2 The 20-second take: "Three seconds"

One continuous take, recorded live with the frame rate shown, in eye exposure. The camera makes one move, the Pull-Back in reverse, and it stays the player's own camera throughout (GDD 9.5).

| Clip time | Camera | What happens |
|---|---|---|
| 0 to 3 s | At C, 1,000 m, long lens (about 10° tall, so the stand is about a twelfth of the frame height) | Night. The stand is a small lit lantern on a dark plain under stars. The count appears as captions |
| 3 s | Holds | First flame. "Ignition." The light swells, the steam begins to spread. **No sound but the night** |
| 3.8 s | Holds | "Mainstage." |
| 5.9 s | Holds | **The roar arrives.** |
| 8 to 11 s | Moves from C to A in one smooth push, lens widening to about 26° | The delay shrinks, the sound grows harder and brighter, the plume grows from a spark into a blade |
| 11 to 17 s | At A, 60 m, slowly tightening toward about 18° | The plume, its nodes, the lit steam, the stand in hard light, shimmer over the exhaust |
| 17 s | Holds | "Shutdown." The blade collapses. Residual flame |
| 17 to 20 s | Holds | Dark returns. The red glow, the drifting steam, the ticking. "Good test." |

The firing in this take lasts 14 seconds. If the worked page fixes a different length for the game's first firing, the take keeps its shape and its ending moves.

With reduced motion on (GDD 8.7), the push from C to A is replaced by a short fade.

**Should.** A second take that never leaves C. It is plainer and it shows the other half of the lesson: the light goes out and the roar keeps coming for three seconds.

### 6.3 The three stills

Each is taken from the live program in camera exposure and laid beside its photograph.

| Still | Position and lens | Moment | Beside |
|---|---|---|---|
| S1, the jet | A, about 10° tall, framed on the free jet and the deflector | Mainstage | R1 |
| S2, the key light | A, about 26° tall, stand on one side and the deflected flame and steam running to the other | Mainstage | R2 |
| S3, the lantern | C, about 10° tall | Mainstage, before the sound has arrived | R3 |

## 7. Reading it

The scene needs very little interface, and what it has follows the rules the interface direction will set for the whole game.

- **Must.** Captions, on by default, with the speaker's name, drawn after exposure and glare so that neither a white-out nor the dark can hide them. At 1080p a caption line is at least 32 pixels tall, and it scales.
- **Must.** The frame rate, shown on the recorded take as X-01 requires.
- **Must.** With the sound off, a viewer still knows the moment of ignition, mainstage and shutdown from the captions.
- **Should.** The firing starts on the player's own Commit, in two separate movements: lift the guard, then throw the switch (GDD 5.7). X-01 does not need it, but it costs little and it puts the game's one verb into its first program.
- **Should.** One instrument strip: chamber pressure against time. It carries the Line as the game will always draw it: the predicted trace as a thin dashed line, its band as a hatched area, and the live trace as a solid heavier line. The three differ in line style and pattern, so they stay apart in gray (GDD 8.7; technical design CON-19). It is drawn after exposure, in one color.
- **Must not** add a health bar, a thrust percentage in a floating label, lens-style overlays or anything else that is not an instrument or a caption.

## 8. The numbers an agent checks first

These are checked before Puyang looks. Ids starting ART and AUD will be defined for the whole game in the art and audio direction. The expected values here are for this scene. "PRP-M21", "PRP-M22" and "PRP-M23" are the simulation's plume, light and sound models. The arithmetic behind the figures is in [`../checks/check_night_firing.py`](../checks/check_night_firing.py).

| Id | What is checked | Expected | Venue |
|---|---|---|---|
| ART-01 | Lights out: with every simulated light source set to zero, the world picture | Every pixel black | Software drawing |
| ART-02 | The plume's light equals the simulation's: light falling on a white card at A, B and C from the plume alone | Within 20% of PRP-M22 | Software drawing |
| ART-03 | No flow, no flame: at zero mass flow the plume's emission, its light on the card and its pixel count | Zero (extends REN-15) | Software drawing |
| ART-04 | Shock-cell spacing, measured from the brightness profile along the axis of the drawn jet | Within 15% of PRP-M21 (about 1.2 m). Nodes above the deflector equal PRP-M21's count (three). Each node dimmer than the one before | Software drawing |
| ART-05 | The core is still: at fixed exposure in mainstage, the brightness of the free jet from frame to frame, and the position of each node | Brightness within 5% RMS. Nodes move less than 5% of a cell | Recorded frames |
| ART-06 | Eye exposure toward brighter, after ignition | Within 0.5 stop of settled in 1 s or less. Overshoot under 0.25 stop | Recorded frames |
| ART-07 | Eye exposure toward darker, after shutdown | 3 stops in 1.5 s ± 0.5 s, then no faster than 1 stop per 3 s | Recorded frames |
| ART-08 | No flat saturated patch: in the three stills, any connected area with one screen channel at 98% or more and another at 60% or less | Smaller than 0.2% of the frame | Stills |
| ART-09 | Clipped area in the three stills | Under 5% of the frame at A and under 1% at C | Stills |
| ART-10 | Flash rule on the recorded take (WCAG 2.3.1) | At most 3 flashes in any second. With reduced flash on, at most 1, and fire-lit areas swing under 5% of display white | Recorded frames |
| ART-11 | Glare conserves energy and has no threshold: total light before and after the glare pass, and the share scattered from a gray card and from a bright one | Totals within 1%. Shares equal | Software drawing |
| ART-12 | Shimmer is bounded: the largest bend anywhere, and the bend where no hot gas lies in front | At most 1.5 thousandths of a radian. Zero | Software drawing |
| ART-13 | Steam has no light of its own: with the plume's emission zero and lamps off, the cloud | Black | Software drawing |
| ART-14 | Hot metal follows its temperature, where the scene draws it: the glow of a surface at a known simulated temperature | Black-body brightness within 20%. No glow under 800 K | Software drawing |
| ART-15 | Cost of plume, particles and shimmer in this scene | Within the row in technical design 03 at Minimum (3.5 ms). X-03 governs Puyang's Mac | Real hardware |
| AUD-01 | Arrival: first engine sound at each position after first flame, and last after shutdown | 0.18, 0.44 and 2.94 s at 15 °C, within one audio block (CON-15) | Offline render |
| AUD-02 | Level in pascals, before the ear stage, at each position | Within 2 dB of PRP-M23 | Offline render |
| AUD-03 | Spectrum in third-octave bands from 31.5 Hz to 8 kHz, and the strongest band | Each band within 3 dB of PRP-M23. Strongest band within one third-octave of PRP-M23's | Offline render |
| AUD-04 | Crackle: skewness of the rate of change of pressure, at 48 kHz, at A in mainstage and at low thrust | Within PRP-M23's range at mainstage (expected well above 3). Under 1 at low thrust | Offline render |
| AUD-05 | A camera move bends no pitch: a 1 kHz test source at rest, heard while the listener moves at the take's speed | Frequency within 0.5%. Delay correct at both ends of the move | Offline render |
| AUD-06 | Safe output over the whole take | True peak at or under −1 dBTP. No clipped sample | Offline render |
| AUD-07 | The ear recovers: the night's level after shutdown | Back within 3 dB of its level before ignition in 8 to 15 s | Offline render |
| AUD-08 | Silence before arrival: at C, between first flame and 2.9 s | Engine bands no more than 1 dB above the night | Offline render |
| AUD-09 | The engine is synthesized from its state: halve the exit diameter, or double the thrust | The strongest band rises one octave (within a third-octave). The level rises 3 dB (within 1 dB) | Offline render |
| AUD-10 | No music from the Commit to 10 s after shutdown | Score silent | Offline render |
| AUD-11 | Captions: every callout has a caption with its speaker in the same frame. With sound off, ignition, mainstage and shutdown | Each shown within 0.1 s | Recorded frames |

Checks that read a recorded frame or an offline render need no graphics card or speakers, so agents can run all but ART-15 on their own (technical design 09, X-04).

## 9. What Puyang judges

Numbers cannot say whether it is good (GDD 9.5). These are the questions for the eye and the ear.

1. Beside R1: is the jet made of light, and can you see through it?
2. Beside R2: does the fire light the stand, and is the dark really dark?
3. Beside R3: is the steam the lantern, and is most of the frame night?
4. In the take: do the three seconds of silence land? Do you wait for the sound?
5. When the roar arrives, does it feel like power arriving, on whatever you are listening through?
6. At shutdown: is the dark and the quiet afterward as good as the fire?
7. The one verdict the design asks for: do you want to do that again (GDD 10.4)?

## 10. Budget, and what gives way first

The scene must run on the Minimum machines at 1080p and 30 frames a second, which includes Puyang's Mac mini (technical design 08). Plume, particles and shimmer together have 3.5 ms there and 2.0 ms at Recommended.

The free jet is small on screen even in the close view, so it can be drawn at full sharpness inside a tight volume for less than a blurred full-screen pass would cost. The published costs we found are from older consoles and graphics cards, not from Apple hardware, so X-03's measurement is what counts.

If the budget runs short, give way in this order. The quality ladder may not change what happens, only how finely it is drawn (technical design 08).

1. Shimmer resolution.
2. Particle count for spray and dust.
3. Steps through the steam, and the softness of its self-shadowing.
4. Resolution of the deflected flame.
5. Softness of shadows on the ground.

Never give way on: the plume lighting the stand, ground and steam. The shock nodes. The stillness of the core. The timing of sound and exposure. Captions.

## 11. Open points

| Point | Owner |
|---|---|
| Final values for plume structure, light and sound at the three positions (PRP-M21 to M23), and the firing's length | Simulation thread |
| Alcohol strength of the game's first engine: 75% as agreed, or 95% as one account of the nearest real engine says | Simulation thread |
| Whether the free jet stays at 9 exit diameters (three nodes) or grows to about 12 (four) | Build and simulation threads. Direction is content with three |
| Where star data comes from, and whether the far view shows the Milky Way | Technical design |
| The speech tool for loop voices. Until then, captions only | Technical design 06 |
| The Site's real terrain and its echo surfaces | Campaign |
| Eye exposure returning to the dark more slowly than the "about a second" in technical design 03, section 8 | Direction asks, technical design agrees or objects |
| Tuning of the ear's window, the dark-adaptation times and the loudness targets | Direction, at the first review with Puyang |

## Sources

Read on the page unless marked. Research notes with every figure and its source are kept with the art and audio direction.

- Edson, *Optical Studies of the Jet Flame of the V-2 Missile in Flight*, Ballistic Research Laboratories Report 708, 1949: https://apps.dtic.mil/sti/pdfs/AD0801723.pdf
- Lubert, Gee and Tsutsumi, "Supersonic jet noise from launch vehicles: 50 years since NASA SP-8072", Journal of the Acoustical Society of America, 2022: https://physics.byu.edu/docs/publication/4678
- NASA SP-8072, *Acoustic Loads Generated by the Propulsion System*, 1971: https://ntrs.nasa.gov/api/citations/19710023719/downloads/19710023719.pdf
- Gee and others, crackle and the skewness of the pressure derivative, 2018: https://physics.byu.edu/docs/publication/3145 and Swift, Gee and Neilsen, 2014: https://physics.byu.edu/docs/publication/3067
- Redstone Test Stand, National Historic Landmark nomination: https://npgallery.nps.gov/NRHP/GetAsset/NHLS/76000341_text
- White Sands Missile Range Museum, the 1946 static firing: https://wsmrmuseum.com/2021/05/20/making-history-75-years-ago-at-white-sands/
- Rosen, *The Viking Rocket Story*, 1972: https://ntrs.nasa.gov/api/citations/19770026125/downloads/19770026125.pdf
- Spencer, Shirley, Zimmerman and Greenberg, "Physically-based glare effects for digital images", 1995: https://w1.graphics.cornell.edu/pubs/1995/SSZG95.pdf
- W3C, "Three Flashes or Below Threshold" (WCAG 2.3.1): https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html
- ITU-R BS.1770-5, loudness and true-peak measurement: https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-5-202311-I!!PDF-E.pdf
- Shock-cell spacing (Prandtl and Pack vortex-sheet model, as given in): https://arxiv.org/pdf/2012.04818
- Computed here, not read: nozzle exit conditions, cell spacing, delays, levels, framing and the stop ladder.
