# The night engine firing

This sheet sets how HELIOPAUSE's first engine test looks and sounds at night, how the player reads it, and how it is judged. It is written first because the scene is being built first: it is experiment X-01 of the technical design ("Can we make one beautiful thing?") and the heart of Gate 1, The Stand (GDD 12.2). It is also signature moment 1 of the game: "The first static fire, whose sound arrives seconds after the light" (GDD 1.5).

Status: direction for the build, third issue, 2026-12-26. The physical numbers come from the simulation's worked page for this firing, [`first-static-firing.md`](../../simulation/missions/first-static-firing.md), and from its plume, light and sound models (PRP-M21, PRP-M22 and PRP-M23 in simulation document 02). Where this sheet and those pages differ, the simulation governs the physics and this sheet governs how it is shown. The worked page has now passed its independent check, and this issue carries the values that check moved.

Corrected after the third issue, with no change to the picture or the sound. The leftover flame and the igniter's spark are now listed as light sources of their own (section 4.1), because each shows while the engine's flow is zero. Check ART-03 names them, so that the rule of no flame without flow no longer forbids the flame that ART-17 requires, and check ART-13 turns off every source, the stars too, before it expects a black cloud. Checks ART-06 and ART-07 measure the eye on a step outside the take, because in the take the light itself is still moving while the eye follows it.

Agreed with the build since then: how the eye meters and adapts within a view (section 4.8), with 3,400 K as the first white balance. ART-19 says how few frames it needs. The local part of the eye changed once after that: it now counts the neighborhood alone, so that the jet's spots keep their contrast.

What changed from the second issue. The light is a little lower: 11,300 candela and not 12,300, which gives 3.1, 0.49 and 0.009 lux at the three positions. The glare where the jet strikes the deflector is 14,000 cd/m² and not 25,000, so it is four times the jet's brightness and not seven. The shutdown flare reaches eight times the steady light and not seven. The stutter does not flicker the light by 25%: it swings the bright spots by about 6%. The leftover flame has a size, 1.5 m wide and 2.9 m tall. The sound has three reference recordings (section 5.6). Colors, the four spots, the white cloud and every sound level are as they were.

What changed from the first issue to the second: four bright spots fit in the jet and not three. The flame is dimmer than first assumed, about as bright as the face of the full Moon. The shutdown takes three seconds and ends in an orange flare, the brightest moment of the firing. There is no flame beyond the deflector, only white cloud. The take is 24 seconds long, not 20.

How to read the labels: **must** is what the scene is judged on. **Should** is what makes it better and may slip to the next round. **Must not** is a known way to make it look or sound fake.

## 1. What the scene has to do

A small engine fires on an improvised steel stand in the dark. Near the stand the flame is the strongest light there is. You see it before you hear it.

Three things are being proved, and every choice below serves one of them.

1. **The flame is a light, not a picture of one.** Everything you see during the firing is lit by the plume, by cloud the plume lights, or by a few small lamps. Take the plume away and the fire-lit part of the frame goes dark (GDD 9.5, "light is never a setting").
2. **The sound is late.** At the observation point the light arrives at once and the roar arrives three seconds later. At shutdown the flame gutters, flares and dies while the roar is still at full strength, and the roar follows three seconds behind (GDD 9.6).
3. **Nothing is canned.** Plume shape, color, brightness and sound all come from the engine's state and the air around it. A different engine would look and sound different without anyone drawing or recording anything (GDD 9.5, 10.1).

**What is judged.** Puyang looks at three stills and one 24-second take beside the three reference photographs in section 3, hears the take beside the three reference recordings in section 5.6, and says, or does not say, "I would put this in the trailer" (technical design 09, X-01). Before that, agents check the numbers in section 8, because where a moment has a physical measure the number comes before the review (GDD 10.4).

## 2. The facts of the scene

Positions and angles were agreed with the simulation thread and the build thread on 2026-12-25. Engine and stand values are the worked page's.

| Fact | Value | Owner |
|---|---|---|
| Engine | Liquid oxygen with 75% alcohol, pumps driven by a hydrogen peroxide turbine, 93 kN at sea level, 16 bar in the chamber, 44.9 kg of propellant a second. This class existed in 1951 | Simulation |
| Nozzle | Exit diameter 0.480 m. The gas leaves at Mach 2.5 and 2,196 K, at 0.77 of the outside pressure. That shortfall is what makes the bright spots in the jet | Simulation |
| Stand | The engine fires straight down. A free jet of 9 exit diameters, 4.3 m, is visible between the nozzle and a deflector whose face stands at 45° and turns the exhaust sideways along the ground | Build thread's layout |
| Water | 180 kg a second onto the deflector, from 5 seconds before the command. That is enough to turn the outflow into dense white cloud. With a third of it, as on a real stand of 1946, there would be clear hot steam and no cloud | Simulation |
| Position A, close | 60 m from the nozzle, 60° off the direction the deflected exhaust travels. No person could stand here: it is a camera and a microphone | Direction |
| Position B, bunker | 150 m, behind the stand at 120° off the exhaust direction, seen through a glazed slit in 0.46 m of concrete | Direction, simulation |
| Position C, observation point | 1,000 m, at 75° off the exhaust direction, in open air on slightly higher ground | Direction |
| Sound delay at 15 °C | 0.18 s at A, 0.44 s at B, 2.94 s at C | Simulation |
| Firing | The worked page fires for 30 seconds, the usual static firing of this engine class. Full pressure comes 1.3 seconds after the command. The shutdown takes 3.2 seconds. The judged take cuts off after 14 seconds (section 6.2) | Simulation, direction |
| Air | Night, 15 °C, clear to 20 km, no Moon, a wind of about 3 m/s that carries the cloud away from A and C | Direction |

Real control points of the period stood 60 to 90 m from the stand and invited spectators about 275 m away. The 1,000 m observation point is the game's own: GDD appendix C.7 calls the three seconds "a design figure for the game's first firing, not a real-world fact".

The nearest real engine of this class burned 95% alcohol. The game's engine is its own design and burns the 75% mixture, which the simulation thread has confirmed.

## 3. The three reference photographs

X-01 asks for three photographs of real engine tests, chosen before work starts by someone who is not building the scene. The art direction chose these three, and the build thread's own search arrived at the same three. They are NASA photographs. The library records name no photographer and no outside rights holder, and NASA's media guidelines allow them to be shown for information with NASA credited and no endorsement implied. They are shown in this document and used nowhere else: not in the game, and not in a trailer or on a store page. Files, sources and terms are in [`../reference/README.md`](../reference/README.md).

| | Photograph | It is the reference for | Do not take from it |
|---|---|---|---|
| R1 | ![R1](../reference/night-engine-firing/r1-beads-marshall-1990.jpg) A 40,000 lbf engine fired at dusk, Marshall Space Flight Center, 1990 (NASA 9018491) | **The jet.** A chain of bright shock nodes in a narrow, see-through jet. Each node is dimmer and softer than the last. The stand's posts show through the gas between nodes. Low spray under the jet, and one streaky reflection on wet ground | The green tint, which is partly film. The count of nodes, which comes from our own flow (section 4.2) |
| R2 | ![R2](../reference/night-engine-firing/r2-key-light-marshall-1997.jpg) A kerosene engine at night from close by, Marshall, 1997 (NASA 9705978) | **The flame as the key light.** Steel that faces the fire is warm and bright, steel that faces away is black, and there is almost no fill. Light falls off fast. Soft-edged shadows point away from the fire. Wet concrete carries a dull warm sheen. Small lamps stay visible as separate cool points | The flame itself. Kerosene burns opaque and creamy with soot, and by the simulation's figures gives some 310 times our light. Ours is dimmer, cleaner and see-through |
| R3 | ![R3](../reference/night-engine-firing/r3-lantern-stennis-2015.jpg) A hydrogen engine at night seen across water, Stennis Space Center, 2015 (NASA SSC-2015-00064) | **The distant view.** A small clipped source at the foot of the stand and a cloud many times larger than the stand, lit from inside, bright near the fire and falling to dark gray on its far side. The stand's own lamps as tiny points. Most of the frame is dark | The strong yellow, which comes largely from a long exposure and sodium lamps. How far the light reaches: in ours the bright part of the cloud is its inner twenty to forty meters |

Four more photographs are listed in the reference list as study material and are not part of the test. The thread building the scene keeps six runners-up of its own in the project's shared files.

**None of the three is an alcohol engine.** We found no color night photograph of an alcohol and oxygen engine with clear reuse terms. The photographs therefore set the photographic qualities: how a plume exposes, how it lights its cloud and its stand, how much of a night frame stays dark. The color, clarity and brightness of our flame come from the simulation and from the evidence in section 4.3.

## 4. The picture

### 4.1 The light sources

Only these exist in the scene. Each is a real feature of the simulation, the Site or the sky, and there is no other light, fill or ambient term (GDD 9.5). Check ART-01 turns them all off and expects black.

| Source | What it is | Level |
|---|---|---|
| Stars | The night sky. No Moon in this scene | About 0.002 lux on the ground. The sky itself is near 0.0002 cd/m² (direction's figure for a dark site) |
| Work lamps | A handful of 150 W incandescent bulbs in enamel shades on the stand, 2,800 to 2,950 K, warm white. One small red lamp on top. No sodium lamps (wrong period) and nothing that looks like a modern white LED | 20 to 50 lux beneath each, so the steel under a lamp is 1.6 to 4 cd/m². A bare bulb is near 60,000 cd/m², twenty times the jet |
| The plume | Emission of the exhaust gas, computed by PRP-M22 from temperature, sodium and soot in each piece of gas | 11,300 cd in all: 6,900 from the free jet and 4,400 from the small zone where it strikes the deflector. The jet's core averages 3,300 cd/m² and the strike zone 14,000 cd/m². The strike zone is a layer 6 cm thick on the plate and faces away from the bunker |
| Igniter | The spark inside the nozzle that lights the engine, from 0.05 s after the command. The first flame at 0.31 s soon outshines it | 50 cd |
| Leftover flame | Alcohol left in the engine after the last flow, burning under the nozzle lip as a lazy, sooty flame at 1,700 K. The simulation gives it a flow of its own, 0.3 kg/s at the last flow, falling with a time constant of 1.5 s. It exists only after the last flow | 9,700 cd at the last flow and 1,300 cd three seconds later, at about 2,200 cd/m². It is 1.5 m wide and 2.9 m tall at first and half that size three seconds later |
| Lit cloud | Steam and spray that scatter the plume's light and, after the last flow, the leftover flame's. It gives no light of its own. This is the largest bright thing in every wide view | 320 cd/m² at 3 m from the fire, 115 at 5 m, 29 at 10 m and 7 at 20 m |
| Hot metal | Anything the simulation heats past about 800 K glows as a black body at its simulated temperature. **Should**, since the technical design builds hot surfaces at The Seat | With the water on, nothing outside the engine gets that hot in this firing. If the water fails, the deflector plates glow, and that is how the player sees it |

The jet's core is roughly as bright as the face of the full Moon, on a column the width of a tree trunk. That is fainter than a clear daytime sky, which is why such a flame is nearly invisible by day and why this test is run at night. The simulation gives its brightness to within a factor of 3 either way, because no measurement of such a firing at night was found. The picture is built so that this does not matter: every fire-lit surface gets its light from the plume and so sits a fixed number of stops under it. A stop is a factor of two in light.

| Surface | Brightness, cd/m² | Stops from the jet's core |
|---|---|---|
| Strike zone on the deflector | 14,000 | 2.1 over |
| First bright spot, with the burning layer around it | 8,500 | 1.4 over |
| Jet between spots | 3,250 | level |
| Cloud 3 m from the fire | 320 | 3.4 under |
| Cloud 10 m from the fire | 29 | 6.8 under |
| Cloud 20 m from the fire | 7 | 8.9 under |
| Steel facing the fire at 3 m; at 5 m; at 10 m | 100; 36; 9 | 5.0; 6.5; 8.5 under |
| Steel under a work lamp | 1.6 to 4 | 10 to 11 under |
| Flat ground 10 m from the fire; 30 m; 100 m | 1.6; 0.07; 0.002 | 11; 15.5; 21 under |
| Night sky; starlit ground | 0.0002; 0.0001 | 24 to 25 under |

Three things follow, and the picture should show all three.

- Within about 15 to 24 m the fire outshines the lamps on anything that faces it. The stand's legs and the undersides of its platforms belong to the fire. The tops of the platforms still belong to their lamps.
- From the first bright spot down to fire-lit steel at the top of the stand is about ten stops. The close view has to hold that in one frame (section 4.8).
- At the observation point the fire adds 0.009 lux, nearly five times starlight and a twenty-seventh of full moonlight. The fire is a fierce small lantern there. It does not turn night into day, and it does not put the stars out.

### 4.2 The plume, zone by zone

| Zone | What it is | How it looks | The common mistake |
|---|---|---|---|
| Nozzle exit | Gas leaving at Mach 2.5 and 2,196 K, below outside pressure | A column the width of the nozzle that draws in by about a tenth over its first half meter and swells back. The nozzle stays a readable dark shape with a lit rim | A fat barrel that bulges at the lip, a flat bright disk, or bloom that swallows the nozzle |
| Bright spots | The outside air squeezes the jet, the gas heats, overshoots, and the pattern repeats every 1.22 m | **Must.** Four spots at 0.48, 1.70, 2.85 and 3.94 m below the nozzle. Each is short, about 0.2 m, yellow-white, and dimmer and softer than the one before. The first is about two and a half times as bright as the gap after it and the second about twice. The fourth sits 0.4 m above the plate in the glare of the strike, so three stand clear | Identical spots, hard painted diamond shapes, or a count that was drawn and not computed |
| Core between spots | Expanded, cooler gas | Pale yellow and see-through. The stand's steel behind the jet reads through it | An opaque flame with a hard edge |
| Burning layer | Unburned fuel in the exhaust burns where it meets air, in a layer that thickens from 2 cm to 15 cm down the jet | A thin, slightly brighter and yellower sheath. Its edge is ragged and alive | One flat color from axis to edge |
| Turbine exhaust | 0.7 kg a second of steam and oxygen from the peroxide turbine, from its own small pipe, from spin-up until about a second after cutoff | **Should.** Clear at the pipe and white within a few pipe widths. It has no light of its own and is lit only by the plume | Leaving it out, or making it a second flame |
| Strike on the deflector | The jet stops against the plate and its gas reheats to about 2,770 K in a layer 6 cm thick | The brightest place on the stand: a small, flat, yellow-white patch about half a meter across, four times the jet's brightness. It gives about two thirds as much light as the whole free jet, from lower down, so it lights the undersides. It faces down the exhaust, so the bunker behind the stand may not see it at all | Lighting the stand only from the thin free jet, or making the strike a large fireball |
| Beyond the deflector | The water quenches what is left of the burning and the outflow leaves at 366 K and 350 m/s | **No flame.** Dense white cloud that leaves the plate fast and flat (section 4.5) | A second flame running along the ground. That belongs to a stand without water |
| Leftover flame | Alcohol left below the valves burns under the nozzle lip after the last flow | A lazy, soft, orange-yellow flame with no spots, 1.5 m wide and 2.9 m tall. It starts almost as bright as the whole jet was. In three seconds it shrinks to half that size and falls to about a tenth of the steady light | Cutting from full flame to nothing in one frame |

**The start**, in seconds after the command, from the worked page. A spark shows inside the nozzle. At 0.31 s the first flame appears: soft, sooty, yellow-orange, and only 0.29 m wide in the 0.48 m nozzle, because the flow has not yet filled it. For a moment at 0.37 s it gives over three times the steady light. Steam puffs from the turbine pipe, and all the frost on the oxygen tank and lines falls in plates over the next two seconds. At 0.6 s the nozzle runs full and the orange clears to pale yellow from the nozzle down. Eight close, faint spots appear and spread along the jet as pressure rises: five at 1.0 s, four at 1.3 s. Pressure overshoots by 9% at 1.3 s and is steady by 2 s.

**The shutdown** is not the start in reverse, and it is the most beautiful part of the firing. After the cutoff command the spots draw together: five at 0.6 s, six at 0.9 s, ten at 1.2 s. At 1.1 s the flow lets go of the nozzle wall, and the jet narrows and turns orange. As the pressure dies the flame grows sooty and far brighter, and at 2.3 s it flares to about eight times the steady light. At 3.2 s the flow ends and the leftover flame takes over. The simulation calls this flare its least certain number: it rests on one assumption about soot at low pressure, and on a slow shutdown fitted to one larger engine. The picture follows whatever the simulation gives.

### 4.3 Color

**Must.** The plume is a translucent **pale yellow**, the color of candlelight, going to yellow-white at the spots and the strike. The first flame and the dying flame are a deeper, sootier orange.

The simulation gives the jet's color as CIE x 0.52, y 0.42, which is where a candle flame sits, and the strike zone's as 0.54, 0.43, a shade deeper. About 70% of the light is sodium's yellow, most of the rest is the glow of a trace of soot, and about 5% is a blue-white glow from burning carbon monoxide.

The best evidence is a 1949 spectrograph study of the V-2's alcohol and oxygen jet (Ballistic Research Laboratories Report 708). Nearly all its visible light came from traces of sodium and other impurities. The hydrocarbon bands that make a flame blue were too weak to detect. A NASA conference paper of 1967, quoted by the simulation, calls an alcohol jet "transparent, and is in fact nearly invisible", while kerosene jets are "optically dense and brilliantly bright".

This also explains the spots. Sodium's light rises about 1.6 times for every 100 K at these temperatures, so the modest heating where the jet is squeezed makes the gas there several times brighter. The spots are bright because they are hot, and the picture should get them from temperature and not from a pattern.

- **Must not** be blue or violet. Blue belongs at most as a faint trace in the burning layer.
- **Must not** look like kerosene: opaque, creamy, sooty. There is no black smoke anywhere in this scene.
- **Must not** be one saturated orange. The brightest parts go to white on screen, with color at their edges (section 4.8).
- The cloud has no color of its own. It takes the color of whatever lights it, so it is warm near the fire and gray to blue-gray where only the sky reaches it.
- **Should.** The picture is balanced for lamp light, near 3,200 K. The work lamps then read as a slightly warm white and the fire as yellow, so the two kinds of light stay apart. Surfaces lit by the fire lose most of their own color, as they do under any sodium light. The balance is the direction's choice and is tuned at the first review. The build's first value is 3,400 K, which keeps a little more yellow in the fire.

### 4.4 Motion

The gas crosses the free jet in about 2 milliseconds. In one frame at 60 frames a second it would travel about 38 m. The eye and the camera both see an average.

- **Must.** The supersonic core looks still: a steady blade of light with steady spots. Fine streaks along the flow are right. Any texture that visibly scrolls is wrong at every speed.
- **Must.** Visible motion belongs to the slow parts: the ragged edge of the burning layer, the cloud, the spray, the leftover flame.
- **Must.** The whole plume does not pulse. The simulation gives its light a flicker of 12%, but most of it is at 300 to 800 times a second. Only 2% is slower than 25 times a second, which is slow enough to see. The light on the stand and cloud comes from the same field as the visible flame, so the two stay in step frame by frame.
- **Must.** A frame shows the average light over the time it stands for. Flicker faster than the frame rate is averaged and never sampled, or it would beat against the display as a slow false flicker.
- Every start and every shutdown passes through a stutter between 100 and 230 times a second, which the simulation calls chug. It is heard (section 5.2). It makes the bright spots swing in and out along the jet by about 6% and hardly changes the total light. That is too fast to see and, by the rule above, is never shown as flashing.

### 4.5 Cloud, vapor and dust

- **Must.** The white cloud leaves the deflector sideways, fast and flat along the ground, in the direction of the exhaust: 350 m/s at the plate and a tenth of that 50 m out. Then it rises. In this wind its center stands about 100 m high only 50 m downwind, so within seconds it is a leaning tower many times the height of the stand. It does not rise straight up from the engine.
- **Must.** It is lit from inside and from below. It is brightest where it leaves the deflector and on faces turned to the fire, with dark creases between billows. Twenty meters from the fire it is already forty times dimmer than at three. Its upper reaches are unlit and are known only by the stars they hide.
- **Must.** Near the source it has crisp, lumpy billows. Higher and farther it becomes soft and thins away where it has mixed with enough air. It drifts with the scene's wind.
- **Must.** After the last flow the cloud is no longer fed. The last of it rises as one slow puff, about 34 m in the first 5 seconds, lit for a few seconds more by the leftover flame.
- **Should.** Before the firing the deflector water runs for 5 seconds as spray, lit by the lamps.
- **Should.** Cold white vapor sinks from the oxygen vent and pools low until the vent closes 3 seconds before the command. Frost whitens the bare oxygen lines, growing a millimeter or two an hour, and falls in plates in the first two seconds of the engine's vibration. A historical account calls the vent plume the sign that the tanks are full.
- **Should.** Dust and grit lift where the outflow meets dry ground beyond the wet concrete.
- **Must not** repeat visibly, sit still like a painted card, or pop when the camera moves.

### 4.6 The stand and the ground

The stand should look improvised, not designed. The best-documented small stand of the period was welded from salvaged steel for 25,000 dollars, and nearly all of that went into its concrete base.

- **Must.** An open steel frame on a heavy concrete foundation, with the engine and its plumbing exposed. Mismatched steel sections, visible welds and bolts, one outside stair, two working platforms, railings that give the eye a sense of size. The build thread's own layout and height stand.
- **Must.** A flame deflector of the elbow type: a steel bucket with rows of small water holes that discharges sideways.
- **Must.** Wet concrete around the stand. Wet ground shows a broad, broken, streaky reflection of the fire. It is not a mirror and it is not dry.
- **Should.** Tanks with their lines: a frosted oxygen tank, an alcohol tank and a small peroxide tank. Cable runs toward the bunker. A plain lamp post or two.
- **Should.** The engine's serial number stenciled where the close view can read it. A serial number carries a machine's whole history in this game (GDD 9.3), and this is the first one the player meets.
- **Must not** show any person, face or figure (GDD 9.4). The stand is cleared before a firing, so the empty site is also the true one. No real names or emblems appear anywhere (GDD 9.7).
- The ground beyond the concrete is open and nearly flat. The build thread's placeholder ground is fine for X-01. The Site's real terrain arrives with its launch site, which is Cape Canaveral by default (campaign design 2.7). The map of Earth's night lights is not drawn on ground near the eye, so it adds no lamp and no glow to this scene (art direction, section 2).

### 4.7 Sky and night

- **Must.** The sky is dark but not black before ignition, and the horizon reads as a silhouette against it.
- **Must.** Stars before ignition, as many as a dark site shows. In the close view all but a handful go out when the eye adapts to the fire, and they return after shutdown. At the observation point they stay, because the fire is far too weak there to close the eye down (section 4.1). The technical design owns where the star data comes from, and a correct statistical star field is acceptable for X-01.
- **Should.** Night seen by the eye loses its color, as real night vision does: below about 0.01 cd/m² the picture goes to gray weighted toward blue-green, and it returns to full color by about 3 cd/m². Lamp-lit and fire-lit surfaces are always in full color.
- **Must not** use a saturated blue "night" grade.

### 4.8 Exposure, glare and tone

The technical design already gives two exposures (03, section 8). The direction fixes how each behaves here. Percentages below are of the pixel value as written to the screen, where 100% is display white.

**Camera exposure** is fixed by hand, like a photograph. The three judged stills use it, because they are compared with photographs, and each has its own setting, as each photograph did.

| Still | Exposed for | Result |
|---|---|---|
| S1, the jet | The gas between the spots at 55% to 75% | The spots stand out as beads and only the strike clips. The stand is lit edges in the dark, as in R1 |
| S2, the key light | Steel that faces the fire from 3 to 5 m at 45% to 70% | The jet clips to a yellow-white blade whose spots are felt as swellings in its glare. The cloud is bright, as in R2 |
| S3, the lantern | The cloud 10 m from the fire at 60% to 90% | A small clipped core, a glowing cloud that fades within a few stand heights, stars above, as in R3 |

**Eye exposure** is what the player sees in play, and the take uses it.

| Behavior | Direction value |
|---|---|
| Toward brighter | Within 0.5 stop of settled in 1 second or less, with no overshoot and no ringing |
| Toward darker | 3 stops in the first 1.5 seconds, then about 1 stop every 4 seconds |
| In the close view at steady burn | Both ends hold in one frame. The gas between the spots stays under 95% and keeps its color, each of the first three spots is visibly brighter than the gap after it, and steel facing the fire within 5 m is at 20% or more. The eye's local part, described under this table, is how the build reaches it |
| At the observation point | The eye stays close to its night setting. The core of the lantern clips over less than 1% of the frame, the cloud glows around it, and the stars stay |
| After shutdown in the close view | The leftover flame holds the stand for a few seconds. The lamp-lit stand returns in about 20 seconds and the stars with it. A real eye takes far longer, and we compress it on purpose |

The eye closes down within about a second and opens again much more slowly, because the slow return of the dark is half of this scene. The technical design has agreed and takes the figures of the art direction, section 1.2 (technical design 03, section 8). The times themselves are still tuned at the first review (section 11).

**How the eye meters, and how it adapts within a view.** The build proposed this and the direction agrees. These are first settings, to be judged at the first review.

- The eye takes its bearing from the whole view. It averages the square roots of brightness, so a fire that fills the view closes it down, and the same fire as a speck a kilometer away leaves it open for the stars.
- It follows 65% of a change, counted in stops, and the rest is seen. A hundred times more light is met by 4.3 stops and not by 6.6, so a night is drawn darker than a floodlit stand.
- Each part of the view also adapts to the light near it, as each part of an eye does. Where the light of the neighborhood is above middle gray, everything there is turned down by three fifths of that distance, counted in stops. Where it is below, everything is turned up by 15% of it. The neighborhood is the same blur that draws the glare, and only the neighborhood counts, not an area's own brightness. So the spots of the jet keep their full contrast against the gaps between them, and the brighter of two neighbors always stays the brighter. This is how the gas between the spots and the steel beside the fire hold in one frame. An earlier setting counted an area's own brightness for half, and the third spot then stood only 3 points above its gap, where ART-16 asks for 4.
- **Must.** The local part never draws the brighter of two neighboring areas as the darker, and the take shows no ring, dark or bright, around the fire or a lamp.
- A known limit of this setting, stated so that it is judged with open eyes. On a surface of even brightness it draws the part beside a strong source darker than the same surface far away: by a full stop on a mid-gray surface, and by nothing on a surface more than about two and a half stops under middle gray. It also brightens the rim of a large bright area. This night has no such surface near the fire, so the take should show neither. A daylight sky around the Sun would show both. The setting therefore belongs to this scene. The game's eye has to meet the art direction's stricter rule before it takes a local part into daylight (art direction, section 1.2 and check ART-22).
- **Must.** Camera exposure has no local part. The three stills are a camera's pictures and are judged beside photographs, so the eye's frames will not match them, and they are not meant to.
- **Should.** At the first review one frame of the take at A is shown twice, with the local part and without it, so that its strength is chosen by eye.

The firing has two swells of light that the eye must ride and not fight. At the start the first third of a second is overexposed and then settles. At shutdown the flare builds over about a second to eight times the steady light, three stops, and the eye follows it up and then down into the dark. Each is one rise and one fall, not a flicker.

**Glare.** The eye scatters about a tenth of the light that enters it into a wide veil. Draw that and nothing else.

- **Must.** Glare conserves energy and applies to every pixel in proportion. It is never switched on by a brightness threshold.
- **Must.** It never erases the nozzle, the deflector or the nearby steel.
- **Should.** Short streaks only on sources that look like points: the bulbs, and the fire itself from position C.
- **Must not** add lens dirt, colored ghost discs, long horizontal streaks, film grain, a dark vignette or color fringing. None of these has a source in the scene.

**Tone.** The picture is carried in physical units and mapped to the screen once.

- **Must.** A bright colored source goes to white at its core and keeps its color at its edges: a white core with a yellow shine.
- **Must not** leave a flat patch of saturated orange or yellow, and must not skew hue toward green or pink as it brightens.
- The builder chooses the transform and shows it beside the photographs. A formula is preferred to a data table, since everything in this game is made from code.

**Flash safety.** A single ignition and a single flare are safe. The risk is fast flicker of the fire lighting a large area.

- **Must.** The take passes the web accessibility rule for flashes (no more than three flashes in any second, WCAG 2.3.1), measured on the recorded frames.
- **Must.** With reduced flash on (GDD 8.7), fire-lit areas never swing by more than 5% of display white more than once a second, and the ignition rise and the shutdown flare are slowed so the frame never exceeds its settled brightness. This limits the display, not the light: exposure, shadows and every instrument stay the same.

### 4.9 Heat shimmer

- **Must.** Shimmer appears only where hot gas lies between the camera and what is behind it: at the plume's edges, over the hot outflow close to the deflector, and above the leftover flame. It moves with the gas.
- **Must.** It is small. The simulation gives a bend of one to five ten-thousandths of a radian, which shifts a background 100 m behind the jet by 1 to 5 cm. That is under a pixel in a wide view and up to three pixels through the long lens. Scale it with the lens.
- **Must not** wobble the whole frame, tint anything, add highlights or touch the interface. If it reads as water or glass it is too strong.

### 4.10 The checklist the picture is judged on

The build thread's reference folder carries a fifteen-point list of what the picture must do and a ten-point list of what would make it look fake. The direction adopts both with one change: the alcohol flame is pale yellow, not blue-violet (section 4.3). Its "at least four" bright spots is right for this layout. The first issue of this sheet said three, and that was wrong.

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
| Vent and frost | Until 3 seconds before the command, near the stand | A thin hiss from the oxygen vent that stops when the vent closes, small ticks from frosted metal | Tank and wall states |
| Water | From 5 seconds before the command until after shutdown | A rush and spatter at the deflector | Water flow |
| Valves | Start and shutdown | Dry clacks, a few of them, close to the stand | Valve commands |
| Igniter | Start | A faint fizz | Engine state: Ignition |
| Light-up | Start | One soft low thump as the chamber lights, with a push of air felt more than heard. A hard bang only if unburned propellant has gathered, which the simulation knows (PRP-M7) | Chamber pressure rise |
| Turbine | Start, running, shutdown | A rising whine at the shaft's own speed and its blade tones, with a hiss of steam from the turbine pipe. Mostly masked at full thrust, heard again as it runs down | Shaft speed |
| Stutter | Every start below about 83% of full pressure, and every shutdown | A rough buzz that climbs from 100 toward 230 Hz and stops as full pressure arrives. At shutdown it returns and falls in pitch | PRP-M9 |
| **The roar** | Full thrust | A broad roar with no musical pitch. For this engine it is strongest across 100 to 300 Hz, far higher and harder than the deep rumble of a big rocket, and it falls slowly toward high frequencies. It comes from the jet and from the deflected outflow, not from the nozzle | Thrust, exhaust speed, exit diameter |
| **Crackle** | Full thrust, in front of and beside the exhaust | A tearing, popping edge on top of the roar, like a sheet being ripped. It is made by sudden pressure rises in the wave, and it is what tells small speakers that the source is powerful. Behind the exhaust there is none | Exhaust speed and the angle to the flow |
| Squeal | Only if the simulation says so | A scream near 1,560 Hz, the chamber's own tone. It also shows on the instruments and in the flame | PRP-M10 |
| Echo | After any loud change | The roar returning late from the bunker wall, the tanks and distant ground, each at its true delay. Outdoors there is no reverberation, only echoes | The Site's named surfaces |
| Shutdown | The 3.2 seconds after cutoff | The roar sinks, roughens into the stutter and drops in pitch as the jet shrinks. It is still at 117 dB at the close position when the flame flares, and silent a second later | Engine state: Shutdown |
| Aftermath | After shutdown | The flutter of the leftover flame, water running, the turbine winding down, hot metal ticking as it cools, wind returning | The flow of leftover alcohol, the water's flow, the turbine's speed, wall temperatures, the wind |

**Must not** use: a recorded rocket, a cinematic "whoosh" or bass drop, a low rumble added for weight, a ringing-ears tone, or any alarm that sounds before an instrument shows its cause.

Crackle cannot be faked with distortion. Listening tests on jet noise found that a signal can match a crackling recording in loudness, spectrum and waveform lopsidedness and still not crackle. What matters is how fast the pressure rises, measured as the skewness of the pressure's rate of change. The simulation makes it by letting each part of the wave travel at a speed that depends on its own pressure, as real loud sound does. Check AUD-04 measures the result.

### 5.3 What each position hears

Levels are the worked page's, at steady burn.

| | A, close, 60 m | B, bunker, 150 m | C, observation point, 1,000 m |
|---|---|---|---|
| Delay | 0.18 s | 0.44 s | 2.94 s |
| Level | 135 dB, past the threshold of pain | 117 dB outside the wall. Inside, behind glass, 68 dB | 106 dB, still very loud |
| Crackle (skewness, where 3 is plainly crackling) | 9.6 | 0.1 | 8.5 |
| Character | Everything at once: water, valves, turbine, light-up, stutter, then a wall of roar with hard crackle. Position A sits in the loudest direction on purpose | A deep rumble you could talk over, nearly all of it below 250 Hz, in a small hard room. It is the strangest of the three and the truest: this is where the people were | First silence. Then the same roar, 28 dB down, with its crackle intact. Loud sound sharpens itself as it travels, so a kilometer of air does not smooth it. No valves, no turbine, no water |
| At shutdown | The roar sinks with the flame | The rumble fades just after the light | The flame gutters, flares and dies in full roar. Then the roar sinks, three seconds late |

With the bunker's slits open and unglazed the level inside is 98 dB. The scene uses glass.

### 5.4 Loudness: the ear

The real difference between the quiet night and the roar is about 105 dB at the close position, and no living room can play that. The direction treats hearing the way the picture treats seeing.

- **Must.** The ear adapts. A window of loudness follows the loudest sound present: it tightens within a few hundredths of a second when something loud arrives and relaxes over several seconds afterward. Quiet sounds below the window fall away during the roar and return slowly after it, as hearing does.
- **Must.** Loudness on the speakers is safe and bounded: peaks never pass 1 dB under full scale, and nothing clips.
- **Must.** Three ranges for three kinds of listening, which change only how wide the window is: wide (headphones, about 40 dB), medium (the default, about 30 dB) and narrow (small speakers or late at night, about 18 dB). They limit the speakers, not the simulation. Delays, spectra and events are identical in all three.
- **Must.** How long the ear takes to open again depends on how far it had closed, and not on the listening range. After this firing the night is back 8 to 15 seconds after the cutoff command at A, outside the bunker's wall and at C. Sooner, and the roar would seem to have cost the ear nothing. Later, and the player would sit in a silence that the stand does not have, deaf to the water, the leftover flame and the ticking metal. Inside the bunker the roar is a rumble of 68 dB, so the ear closes by far less there and the night is back sooner than outside the wall. That is as it should be, and it has no lower limit. At each place the three ranges agree within a second.
- **Must.** The night is back at the first moment from which the ear turns it down by no more than 3 dB beyond what it did before the water was turned on, and keeps to that for 2 seconds. An ear that dips under the 3 dB for a moment and closes again, or that flutters, has not opened. The night has swells of its own, and a gust of wind is one. The ear follows them as it follows any sound, and what it does once the night is back is no part of the recovery. Check AUD-07 measures both rules.
- **Should.** The roar's weight survives small speakers. Its strongest part is from 100 to 300 Hz, and laptop speakers play little of that, so the detail from 300 Hz to 2 kHz and the crackle from 3 to 8 kHz must carry the sense of power. Every build is also heard through a filter that removes everything under 200 Hz, and in mono.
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
| 90% of full pressure | TEST CONDUCTOR | "Mainstage." |
| Cutoff command | TEST CONDUCTOR | "Shutdown." |
| A few seconds after the last flow | TEST CONDUCTOR | "Shutdown at fourteen seconds. All channels recorded. Good test." |

These are the lines of the first build. The whole list for the Stand is the Procedures design's (its section 4.9): it adds the gate's roll call and what is said after a stop, a fault or a loss, and it ties each line to the instrument that shows its moment.

The loop travels by wire, so at the observation point "Ignition" arrives with the light and three seconds before the sound. That is the first lesson in delay, and the game will teach it again at every distance up to the heliopause.

**Should.** The stand's own loudspeaker repeats "All personnel stand clear" across the site. At position C the player hears it twice: at once on the loop, and three seconds later, faint, through the air. It costs almost nothing and it plants the delay before the engine lights.

The tone is the game's: earnest, dry, no exclamation marks (GDD 9.2). The speaker is named by position and never shown.

### 5.6 The three reference recordings

The ear needs real things to judge by, as the eye has section 3. The recordings are listed with their records, time codes, measurements and terms in [the reference list](../reference/README.md#recordings). They are numbered H1 to H3, for heard, so that they are not confused with the stills S1 to S3. They are heard beside the take and nowhere else: the game plays no recorded rocket and samples nothing from them (5.1, rule 2).

| | What it is | What to hear in it | What not to take from it |
|---|---|---|---|
| H1 | A small hybrid motor fired on an open stand for six seconds, recorded close | How hard a small motor starts and stops: full level within half a second, gone within a second and a half. A broad sound with real energy from 250 Hz to 4 kHz, the range that has to carry power on small speakers | Its start has no valves, pumps or stutter, and ours has all three. It does not crackle |
| H2 | A large liquid engine with pumps, running for five minutes on a test stand | That a running engine is restless and has no musical pitch: its level wanders about 4 dB either way from one half second to the next. That starting and stopping happen in steps and not at a switch | Its pitch and its size: it burns hydrogen and has about twenty times our thrust. Its timing: it takes six seconds to reach its first level, and ours is at full pressure in two. The published copy has lost its low end |
| H3 | A Moon rocket's launch heard from kilometers away | What position C should be like in two ways: nothing at all, and then a roar that is low and dull because the air has taken its highs | The slow swell and the long fade, which belong to a rocket climbing away. Ours arrives all at once, 2.9 s late, and ends 3.2 s after cutoff. Its depth, which belongs to a vehicle hundreds of times as powerful. Its harshness: the recorder overloads for more than two minutes |

**What the set cannot show.** Crackle, above all. H1 and H2 do not crackle in the copies we have, and H3 overloads exactly where it would, as did every launch recording we measured. Crackle must not be made by distortion (5.2), so an overloaded recording is the wrong teacher, and a clean one is still wanted. None of the three is an alcohol engine, and none was made inside a bunker. For all of these the written evidence in 5.2 and check AUD-04 govern. None is calibrated, so loudness is judged by 5.4 and never against them. They were chosen by measurement, by an agent that cannot hear. Puyang hears them for the first time at the review of the scene, and that first listen is also the check that each one is clean. The five cuts are kept where they can be played, in the project's shared files at `/mnt/project-files/direction/reference/night-engine-firing/sound/`, and are not in this repository.

## 6. The sequence and the take

### 6.1 The firing

Times are in seconds from the ignition command and come from the worked page. A position hears each moment later by its delay.

| Time | Event | Picture | Sound at the stand |
|---|---|---|---|
| Hours before | Oxygen loaded | Lamps, vent vapor sinking, frost, stars | Night, vent hiss |
| −5 | Deflector water on | Spray in the lamp light | Rush of water |
| −3 | Vent closes, tanks pressurized. The count | The vapor stops | The hiss ends. Valves |
| 0 | Igniter | A spark inside the nozzle | Faint fizz |
| 0.31 | First flame | A soft, narrow, sooty orange flame that for a moment gives over three times the steady light. Steam from the turbine pipe. Frost begins to fall in plates. The frame overexposes | A soft thump and a push of air |
| 0.6 | The nozzle runs full | The orange clears to pale yellow. Eight faint spots spread along the jet | The roar rising, with stutter and the first crackle |
| 1.07 | 90% of full pressure | Five spots, then four | The stutter stops. 132 dB at A |
| 1.3 to 2 | Overshoot, then steady | A steady blade with four spots. White cloud pours from the deflector, then climbs and leans, lit from below. Long soft shadows from the stand's legs. A streaked reflection on wet concrete. The lamp pools sink toward black and the bulbs stay as points. In the close view the stars are gone | Roar and crackle, 135 dB at A |
| Cutoff | Valves begin to close | The spots draw together | The roar sinks |
| +0.4 | Burning roughens | | The stutter returns, falling in pitch |
| +1.1 | The flow lets go of the nozzle wall | The jet narrows and turns orange | The pitch drops |
| +2.3 | The flare | A sooty orange flame at eight times the steady light. The whole stand and the base of the cloud light up | 117 dB at A |
| +3.2 | Last flow | The leftover flame under the nozzle lip, shrinking and fading over seconds. The cloud goes dark from the bottom up and rises away | Silence a fifth of a second later at A, then echo |
| After | Cooling | The lamps slowly reclaim the stand. The last puff of cloud drifts off, hiding stars. The stars return | Flutter of the flame, water, ticking metal, wind |

### 6.2 The 24-second take: "Three seconds"

One continuous take, recorded live with the frame rate shown, in eye exposure. The camera makes one move, the Pull-Back in reverse, and it stays the player's own camera throughout (GDD 9.5). The ignition command falls at 3.0 s and the cutoff command at 17.0 s.

| Clip time | Camera | What happens |
|---|---|---|
| 0 to 3 s | At C, 1,000 m, long lens (about 10° tall, so the stand is a fourteenth of the frame height) | Night. The stand is a small lit lantern on a dark plain under stars. The count appears as captions |
| 3.0 s | Holds | A spark |
| 3.3 s | Holds | First flame. "Ignition." The light swells and steadies, and the cloud begins to climb. **No sound but the night** |
| 4.1 s | Holds | "Mainstage." |
| 6.25 s | Holds | **The roar arrives**, with its crackle |
| 8 to 11 s | Moves from C to A in one smooth push, lens widening to about 26° | The delay shrinks from three seconds to a fifth of one, the sound grows 28 dB, and the plume grows from a spark into a blade |
| 11 to 17 s | At A, 60 m, slowly tightening toward about 18° | The plume and its four spots, the strike, the lit cloud, the stand in hard light, shimmer at the jet's edge |
| 17.0 s | Holds | "Shutdown." The spots draw together, the roar roughens |
| 18.1 s | Holds | The jet narrows and turns orange |
| 19.3 s | Holds | The flare |
| 20.2 s | Holds | Last flow. The leftover flame |
| 20.2 to 24 s | Holds | The flame gutters, the cloud rises dark against the stars, and the lamps begin to come back. "Shutdown at fourteen seconds. All channels recorded. Good test." |

The push happens during steady burn on purpose. The roar is the same from second to second then, so closing the delay skips nothing the player would miss. The engine in this take runs for 14 seconds from command to cutoff and is otherwise the worked page's engine.

With reduced motion on (GDD 8.7), the push from C to A is replaced by a short fade.

**Should.** A second take that never leaves C and runs to about 27 s. It is plainer and it shows the other half of the lesson: the flame flares and goes out in full roar, and the roar takes three more seconds to learn of it.

### 6.3 The three stills

Each is taken from the live program in camera exposure, set as section 4.8 gives it, and laid beside its photograph.

| Still | Position and lens | Moment | Beside | On a 1080-row frame |
|---|---|---|---|---|
| S1, the jet | A, about 10° tall, framed on the free jet and the deflector | Steady burn | R1 | The jet is 49 pixels wide and its spots 126 pixels apart |
| S2, the key light | A, about 26° tall, stand on one side and the cloud leaving to the other | Steady burn | R2 | The stand fills 43% of the height and the jet is 19 pixels wide |
| S3, the lantern | C, about 10° tall | Steady burn, before the sound has arrived | R3 | The jet is 3 pixels wide. The cloud is brighter than 8 cd/m² out to 120 pixels from the fire |

## 7. Reading it

The scene needs very little interface, and what it has follows the rules the interface direction will set for the whole game.

- **Must.** Captions, on by default, with the speaker's name, drawn after exposure and glare so that neither a white-out nor the dark can hide them. At 1080p a caption line is at least 32 pixels tall, and it scales.
- **Must.** The frame rate, shown on the recorded take as X-01 requires.
- **Must.** With the sound off, a viewer still knows the moment of ignition, mainstage and shutdown from the captions.
- **Should.** The firing starts on the player's own Commit, in two separate movements: lift the guard, then throw the switch (GDD 5.7). X-01 does not need it, but it costs little and it puts the game's one verb into its first program.
- **Should.** One instrument strip: chamber pressure against time. It carries the Line as the game will always draw it: the predicted trace as a thin dashed line, its band as a hatched area, and the live trace as a solid heavier line. The three differ in line style and pattern, so they stay apart in gray (GDD 8.7; technical design CON-19). It is drawn after exposure, in one color.
- **Must not** add a health bar, a thrust percentage in a floating label, lens-style overlays or anything else that is not an instrument or a caption.

## 8. The numbers an agent checks first

These are checked before Puyang looks. Ids starting ART and AUD will be defined for the whole game in the art and audio direction. The expected values here are for this scene and are the worked page's. The simulation's own cases FIR-V7 to FIR-V15 check that the engine model reproduces that page. The checks below ask a different question: whether the drawn picture and the rendered sound show what the simulation computed. The arithmetic behind the direction's own figures is in [`../checks/check_night_firing.py`](../checks/check_night_firing.py).

| Id | What is checked | Expected | Venue |
|---|---|---|---|
| ART-01 | Lights out: with every simulated light source set to zero, the world picture | Every pixel black | Software drawing |
| ART-02 | The plume's light equals the simulation's: light falling on a white card facing the engine at A, B and C from the plume alone, at steady burn | 3.1, 0.49 and 0.009 lux, each within 20%. At B the strike zone may be hidden by its own plate, which leaves 0.30 lux from the free jet alone: the check takes whichever the scene's geometry gives | Software drawing |
| ART-03 | No flow, no flame, for each fire by its own flow. The plume follows the engine's mass flow, and the leftover flame follows the flow of leftover alcohol. With that flow set to zero: the fire's emission, its light on the card and its pixel count | Zero for that fire (extends REN-15). Before the first flame the igniter's spark shows, and after the last flow the leftover flame still burns, while the plume is at zero both times. Each is therefore measured apart from the others | Software drawing |
| ART-04 | The bright spots, measured from the brightness profile along the axis of the drawn jet at steady burn | Four, at 0.48, 1.70, 2.85 and 3.94 m below the nozzle, each within 10% of a cell (0.12 m). Each dimmer than the one before | Software drawing |
| ART-05 | The core is still: at fixed exposure in steady burn, the brightness of the free jet from frame to frame, and the position of each spot | Brightness within 4% RMS. Spots move less than 5% of a cell | Recorded frames |
| ART-06 | Eye exposure toward brighter, measured on a step outside the take: with the lamps on and the eye settled in the close view, the plume is switched on at once at its steady light | Within 0.5 stop of settled in 1 s or less. Overshoot under 0.25 stop | Recorded frames |
| ART-07 | Eye exposure toward darker, measured on a step outside the take: with the eye settled at steady burn in the close view, the plume is switched off at once, with no flare and no leftover flame, and the lamps stay on | 3 stops in 1.5 s ± 0.5 s, then no faster than 1 stop per 3 s | Recorded frames |
| ART-08 | No flat saturated patch: in the three stills, any connected area with one screen channel at 98% or more and another at 60% or less | Smaller than 0.2% of the frame | Stills |
| ART-09 | Area at display white in the three stills | Under 2% of the frame at A and under 1% at C | Stills |
| ART-10 | Flash rule on the recorded take (WCAG 2.3.1) | At most 3 flashes in any second. With reduced flash on, at most 1, fire-lit areas swing by more than 5% of display white at most once a second, and no frame of the ignition rise or the shutdown flare is brighter than the settled frame that follows it | Recorded frames |
| ART-11 | Glare conserves energy and has no threshold: total light before and after the glare pass, and the share scattered from a gray card and from a bright one | Totals within 1%. Shares equal | Software drawing |
| ART-12 | Shimmer is bounded: the largest bend anywhere, and the bend where no hot gas lies in front | At most 6 ten-thousandths of a radian, which is the simulation's 5 plus a fifth. Zero | Software drawing |
| ART-13 | The cloud has no light of its own: at steady burn, with the cloud standing, every light source is set to zero (the stars, the lamps, the igniter, the plume's emission and the leftover flame's). The cloud | Black | Software drawing |
| ART-14 | Hot metal follows its temperature, where the scene draws it: the glow of a surface at a known simulated temperature | Black-body brightness within 20% (2.7 cd/m² at 1,000 K, 140 at 1,200 K). No glow under 800 K | Software drawing |
| ART-15 | Cost of plume, particles and shimmer in this scene | Within the row in technical design 03 at Minimum (3.5 ms). X-03 governs Puyang's Mac | Real hardware |
| ART-16 | Both ends hold: one frame of the take at A in steady burn, in eye exposure | Gas between the spots under 95%. Each of the first three spots at least 4 points brighter than the gap after it. Steel facing the fire within 5 m at 20% or more | Recorded frames |
| ART-17 | Start and shutdown follow the simulation: light on the card at A through the whole firing | Highest light after cutoff 8.1 times steady, within 20%, at 2.3 s ± 0.2 s after the cutoff command. At the last flow, 3.2 s after cutoff, the leftover flame gives 9,700 cd, and 3 s later 1,300 cd, each within 30% | Software drawing |
| ART-18 | Stars survive at the observation point: stars brighter than magnitude 4 that show more than 2° from the fire, before ignition and at steady burn | At least four in five remain | Recorded frames |
| ART-19 | Fast flicker is averaged and not sampled: with a test flicker of 25% forced onto the plume's light at 100 and at 230 Hz, far more than the stutter gives, the linear brightness of a fire-lit card in each frame at 30 and 60 frames a second | Within 1% of steady brightness of the true mean of the forced light over that frame's time. The true mean itself still moves from frame to frame, by up to 3.6% at 30 frames a second and 7.2% at 60 for the 100 Hz test, so the check compares with it and not with a flat line. The check does not need the take: each pattern repeats within six frames, so twelve frames of a small fire-lit card are enough for each of the four cases | Recorded frames |
| AUD-01 | Arrival: first engine sound at each position after first flame, and the start of the roar's fall after the cutoff command | 0.18, 0.44 and 2.94 s at 15 °C, within one audio block (CON-15) | Offline render |
| AUD-02 | Level in pascals, before the ear stage, at steady burn | 134.7 dB at A, 116.7 at B outside, 106.5 at C and 67.6 inside the bunker, each within 2 dB | Offline render |
| AUD-03 | Spectrum in third-octave bands from 31.5 Hz to 8 kHz at A, B and C | Each band within 3 dB of the worked page's table | Offline render |
| AUD-04 | Crackle: skewness of the rate of change of pressure, at 48 kHz, at steady burn | 9.6 at A and 8.5 at C, each within 30%. Under 1 at B | Offline render |
| AUD-05 | A camera move bends no pitch: a 1 kHz test source at rest, heard while the listener moves at the take's speed | Frequency within 0.5%. Delay correct at both ends of the move | Offline render |
| AUD-06 | Safe output over the whole take | True peak at or under −1 dBTP. No clipped sample | Offline render |
| AUD-07 | The ear recovers: how far the ear still turns the night down after the cutoff command, compared with before the water was turned on. At A, outside the bunker's wall at B, inside the bunker and at C, at each of the three listening ranges. The night is back at the first moment from which the difference stays at 3 dB or less for 2 s | At A, outside the wall and at C, at the default range: back in 8 to 15 s. Inside the bunker: sooner than outside the wall, with no lower limit. At the wide and the narrow range: within 1 s of the default range at the same place. What the ear does after that, when the night itself swells, is not judged (section 5.4) | Offline render |
| AUD-08 | Silence before arrival: at C, between first flame and 2.9 s later | Engine bands no more than 1 dB above the night | Offline render |
| AUD-09 | The engine is synthesized from its state: halve the exit diameter, or double the thrust | The roar's spectrum moves up one octave (within a third-octave). The level rises 3 dB (within 1 dB) | Offline render |
| AUD-10 | No music from the Commit to 10 s after shutdown | Score silent | Offline render |
| AUD-11 | Captions: every callout has a caption with its speaker in the same frame. With sound off, ignition, mainstage and shutdown | Each shown within 0.1 s | Recorded frames |

Checks that read a recorded frame or an offline render need no graphics card or speakers, so agents can run all but ART-15 on their own (technical design 09, X-04).

## 9. What Puyang judges

Numbers cannot say whether it is good (GDD 9.5). These are the questions for the eye and the ear.

1. Beside R1: is the jet made of light, and can you see through it?
2. Beside R2: does the fire light the stand, and is the dark really dark?
3. Beside R3: is the cloud the lantern, and is most of the frame night?
4. In the take: do the three seconds of silence land? Do you wait for the sound?
5. When the roar arrives, does it feel like power arriving, on whatever you are listening through? Beside H3: does it come out of nothing, low and dull, as sound does after a kilometer of air?
6. Beside H1 and H2: does the close view start and stop as hard as a real motor, and is the steady burn restless and without a musical note?
7. At shutdown: is the flare, and the dark and the quiet after it, as good as the fire?
8. The one verdict the design asks for: do you want to do that again (GDD 10.4)?

One thing to say before the review and not after it: an alcohol flame is modest. It is pale, clear and far dimmer than the kerosene and hydrogen firings in the photographs, and the scene is built to be beautiful because of that and not in spite of it. If the fire reads as too weak, the honest dials are the lamps on the stand, the exposure and the lens. The flame's own brightness belongs to the simulation.

## 10. Budget, and what gives way first

The scene must run on the Minimum machines at 1080p and 30 frames a second, which includes Puyang's Mac mini (technical design 08). Plume, particles and shimmer together have 3.5 ms there and 2.0 ms at Recommended.

The free jet is small on screen even in the close view, so it can be drawn at full sharpness inside a tight volume for less than a blurred full-screen pass would cost. The cloud is the large thing, and most of it is unlit. The published costs we found are from older consoles and graphics cards, not from Apple hardware, so X-03's measurement is what counts.

If the budget runs short, give way in this order. The quality ladder may not change what happens, only how finely it is drawn (technical design 08).

1. Shimmer resolution.
2. Particle count for spray, frost and dust.
3. Steps through the cloud, and the softness of its self-shadowing.
4. Detail in the unlit upper cloud.
5. Softness of shadows on the ground.

Never give way on: the plume lighting the stand, ground and cloud. The bright spots. The stillness of the core. The timing of sound and exposure. Captions.

## 11. Open points

| Point | Owner |
|---|---|
| The flame's brightness, known to a factor of 3, and the shutdown flare, which rests on one assumption. One measured light level of a real alcohol engine at night would settle both | Simulation thread. Direction will pass on any measurement it finds |
| White balance of the world picture, proposed here as lamp light near 3,200 K. The build's first value is 3,400 K | Direction, at the first review with Puyang |
| How the eye meters. Agreed as first settings in section 4.8: the share of a change it follows, 65%, and the strength of its local part, three fifths above middle gray and 15% below, from the neighborhood alone | Direction, at the first review with Puyang |
| A local part of the eye that leaves no ring on an even surface, for scenes in daylight. This scene's local part does not do that (section 4.8) | The package that owns ART-22 at the Stand |
| Where star data comes from, and whether the far view shows the Milky Way | Technical design |
| A clean recording of crackle: every launch recording we measured overloads, and the two engine tests do not crackle in their web copies. Also any recording of an alcohol engine. Puyang's first listen to H1, H2 and H3 is the check that they hold no speech or music | Direction keeps looking. Puyang listens at the first review |
| The speech tool for loop voices. Until then, captions only | Technical design 06 |
| The Site's real terrain and its echo surfaces. The campaign design names the three launch sites and says what a site file must hold (campaign design 2.7) | The package that builds the launch sites |
| Tuning of the ear's window, the dark-adaptation times and the loudness targets | Direction, at the first review with Puyang |

Settled since the first issue: the worked page passed its independent check. The engine burns 75% alcohol. The free jet stays at 9 exit diameters and shows four spots. The deflector gets 180 kg of water a second. The worked firing lasts 30 seconds and the take's lasts 14.

## Sources

Read on the page unless marked. Research notes with every figure and its source are kept with the art and audio direction.

- Simulation, *First static firing at night*, [`docs/simulation/missions/first-static-firing.md`](../../simulation/missions/first-static-firing.md), and models PRP-M21 to PRP-M23 in [`docs/simulation/02-propulsion.md`](../../simulation/02-propulsion.md). Every engine, plume, light and sound value in this sheet is from these two pages.
- Edson, *Optical Studies of the Jet Flame of the V-2 Missile in Flight*, Ballistic Research Laboratories Report 708, 1949: https://apps.dtic.mil/sti/pdfs/AD0801723.pdf
- *Molecular radiation and its application to diagnostic techniques*, conference at Marshall Space Flight Center, 1967, as quoted in simulation document 02: https://ntrs.nasa.gov/api/citations/19680008613/downloads/19680008613.pdf
- Lubert, Gee and Tsutsumi, "Supersonic jet noise from launch vehicles: 50 years since NASA SP-8072", Journal of the Acoustical Society of America, 2022: https://physics.byu.edu/docs/publication/4678
- NASA SP-8072, *Acoustic Loads Generated by the Propulsion System*, 1971: https://ntrs.nasa.gov/api/citations/19710023719/downloads/19710023719.pdf
- Gee and others, crackle and the skewness of the pressure derivative, 2018: https://physics.byu.edu/docs/publication/3145 and Swift, Gee and Neilsen, 2014: https://physics.byu.edu/docs/publication/3067
- Redstone Test Stand, National Historic Landmark nomination: https://npgallery.nps.gov/NRHP/GetAsset/NHLS/76000341_text
- White Sands Missile Range Museum, the 1946 static firing: https://wsmrmuseum.com/2021/05/20/making-history-75-years-ago-at-white-sands/
- Rosen, *The Viking Rocket Story*, 1972: https://ntrs.nasa.gov/api/citations/19770026125/downloads/19770026125.pdf
- Spencer, Shirley, Zimmerman and Greenberg, "Physically-based glare effects for digital images", 1995: https://w1.graphics.cornell.edu/pubs/1995/SSZG95.pdf
- W3C, "Three Flashes or Below Threshold" (WCAG 2.3.1): https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html
- ITU-R BS.1770-5, loudness and true-peak measurement: https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-5-202311-I!!PDF-E.pdf
- Computed here, not read: the stops ladder, sizes on screen, the eye's span and return times, and the take's timeline. Not checked here: the brightness of the full Moon's face (about 2,500 cd/m²), the color of candlelight, the night sky's brightness and the output of a 150 W bulb, which are textbook figures.
