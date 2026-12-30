# Art direction

This document sets how the world of HELIOPAUSE looks: its light, its sky, its fire, its ground and its hardware. It covers the first of the two registers in [the principles](00-principles.md), the world. How instruments, Consoles and the Bench are drawn is in the interface direction, and how the world sounds is in the audio direction.

Status: first issue, 2026-12-26. It applies the principles to the five subjects the game design document says must look superb (GDD 9.5), answers the questions that document hands to the art direction (GDD 14.4), and has been worked through once in full for one scene, [the night engine firing](scenes/night-engine-firing.md).

How to read the labels: **must** is what work is judged on. **Should** makes it better and may slip. **Must not** is a known way to make the picture false. Where a statement about physics here differs from a simulation document, the simulation is right.

## 1. The picture as a whole

### 1.1 What kind of picture it is

The world is drawn as an eye would see it from where the player is. It is not a film: it has no director, no lens kit and no grade. It is closest to a careful photograph taken by a witness, which is why the reference sets are photographs.

- **Must.** Light is carried in physical units from source to screen (technical design 03, section 8) and mapped to the display once, by one fixed curve. Only the eye of section 1.2 stands between the light and that curve. As brightness rises the curve takes every color to white as a photograph does: paler first and then white, smoothly, so a bright flame goes pale and then white. It never clips to a flat, saturated patch, and no color stays short of white however bright it gets.
- **Must.** On its way to white a color keeps its hue or leans toward its brighter neighbor, and does nothing else. One of the screen's three primaries, or two of them in equal parts, is thinned with white and nothing more, so a red lamp stays red until it is white. Any other color leans toward the equal mix of its two strongest primaries, which is yellow, cyan or magenta. So a flame that is orange at its dim edge is amber where it is brighter, yellow near its core and white in it. Photographs of fire show that, and the eye itself sees warm light yellower as it grows brighter (the shift named after Bezold and Brücke). A color never leans past that neighbor, never turns back and never jumps, so no flame turns green or pink. Toward the dark it leans the other way, toward its strongest primary, and the dim edge of firelight is a little redder than its middle.
- The colors meant here are those that reach the curve. The eye sets the white of the place before it (section 1.2), so at a night Site the screen's own green reaches the curve with a tenth of blue in it, and leans toward cyan as any mixed color does. That lean is the white of the place and not the curve.
- Hue is counted here as the direction of a color from the screen's white in the CIE 1976 chromaticity diagram, and a color thinned with white keeps that direction. A measure that follows the eye, such as Oklab, reads the same thinning as a turn: 8° to 11° for the screen's red and 10° to 18° for its blue, by how pale a color is still counted. The eye sees every pale color a little off its pure one (the Abney effect). That turn is the eye's own, the same as it would make of real light thinned with white, and it is not held against the curve.
- **Must.** The only light is light with a source (principles, section 3). The sources are the Sun, bodies that reflect it, the stars, flames and exhausts, surfaces hot enough to glow, entry plasma, lightning, and lamps that are parts of an Article or a Site.
- **Must.** Light that has bounced counts, because it is real: sunlit ground lights the underside of a lander, the Earth lights the night side of the Moon, and a cloud lit by a plume lights the stand. Where the budget cannot carry a bounce, the surface goes dark. It does not get a fill.
- **Must not** add anything a lens or a film would add and an eye does not: lens flares, ghost discs, long streaks, dirt, color fringes, film grain, vignettes, or blur with distance. The game has no depth of field in play, because an eye focuses where it looks.
- **Must.** Black is allowed. Space is black. A lunar shadow with nothing to bounce light into it is black. Most of a night frame is night.

### 1.2 The eye

Exposure is the eye's adaptation, and the technical design provides two kinds (technical design 03, section 8).

| | Eye exposure | Camera exposure |
|---|---|---|
| Used for | Everything the player sees in play | Stills made for review and comparison with photographs, and nothing in play |
| Behavior | Adapts to what is in view | Fixed by hand for the shot |

- **Must.** The eye adapts quickly toward bright and slowly toward dark. Toward bright it settles within about a second. Toward dark it recovers three stops in the first second or two and then about a stop every four seconds, so stepping from full daylight into starlight takes more than a minute. A real eye takes many minutes to reach full dark adaptation, and the game compresses that on purpose. The night firing sheet gives the worked case.
- **Must.** The eye meters the whole of what the player is looking at, in such a way that a bright source that fills the view closes it down and the same source as a speck in the distance hardly moves it. A weight toward the center of view is allowed. The eye holds its setting through short flashes so that a flash looks like a flash.
- **Must.** The eye follows only part of a change in a scene's light, and the rest is seen: a night is drawn darker than a floodlit stand, and dusk darker than noon. How large the part is depends on the level of light. It is set at reviews, scene by scene, until one rule covers them all. The night firing holds the first value, 65% of the change counted in stops (its sheet, section 4.8).
- **Should.** Each part of the eye adapts a little to the light that falls near it, as a real eye does, so that it reads a flame and the steel beside it at once where a camera must choose. This local part works only from the light in the picture. It never draws the brighter of two neighboring areas as the darker. On a surface of even brightness it leaves no ring around a bright source and no bright rim along an edge: the surface is drawn the same everywhere, within a tenth of a stop (ART-22). A plain blur as the neighborhood meets that only at under half the strength the night firing uses, so the game's eye will need a neighborhood that stops at strong edges. Camera exposure has no local part. The night firing uses a plain blur at full strength. That does not meet this rule on bright surfaces, which its scene does not have, and it is that scene's setting only (its sheet, section 4.8).
- **Must.** The tenth of a stop of that rule and of its check is counted in the light of the finished screen, after the curve of section 1.1, because that is what an eye sees. It is read from the picture before the picture is rounded to the display's steps, and a difference smaller than one of the 255 steps of an 8-bit display does not count. The curve is steep near black, so a difference that no such screen can show would otherwise count as a large one.
- **Must.** Glare is the scatter inside an eye: about a tenth of the light from a bright source spreads into a soft veil around it, with no threshold. It conserves energy. A source that looks like a point may carry short streaks, as it does to a real eye (the night firing sheet, section 4.8). That is the whole of bloom.
- **Should.** In very dim light the eye loses color, as eyes do. Below about 3 cd/m² color fades, and below about 0.01 cd/m² the world is nearly gray, a gray weighted toward blue-green as night vision is (the night firing sheet, section 4.7). This is a property of the eye model that depends only on brightness, and it is what makes moonlight and the outer Solar System look as they do. Instruments are not affected.
- **Must.** From a seat the eye is the eye of the person whose seat it is. Under a load from head to foot it sees less: the view narrows from its edge when the simulation's blood pressure at the eye falls below 50 mmHg, and it is dark below 20 (simulation CRW-M12). The picture darkens from the edge inward and does nothing else. It gets no blur, no tint and no pulse. Whoever faints that way has seen the dark first (Crew design 5.3). The frame of the interface is not affected.
- **Must.** A frame shows the average light over the time it stands for. Fast flicker is averaged, never sampled, and fast motion smears by exactly that much.
- **Must.** White balance is fixed per kind of place and stated here. It never adjusts itself.

| Place | White is | Why |
|---|---|---|
| Daylight on any world, and space in sunlight | Sunlight above the atmosphere | The Sun is white. Skies, dust and sunsets then take their true colors against it |
| A Site at night | A lamp near 3,200 K | An eye settles on the lamps it works under, so starlight is cool and fire is warm |
| A cabin | The cabin's own lighting | The same reason |
| Far from the Sun | Sunlight | It is the same light, only less of it |

### 1.3 The camera

- **Must.** The camera stays with the player, and the game never takes it away to show an event (GDD 9.5). Every signature moment is seen from where the player already is.
- **Must.** The camera is always somewhere a witness could be: in a seat, at a Console's window, on the ground of a Site, on the outside of a vehicle, or along the Pull-Back from a switch to the Solar System (GDD 2.5). It does not pass through hardware, and in a cockpit it keeps the technical design's distance from the panels.
- **Must.** The camera moves only when the thing it stands on moves or the player moves it. It shakes when the simulation says its support accelerates: a seat under thrust, ground under a pressure wave. The reduced motion setting damps the shake on screen and changes nothing else.
- **Must not** stage a shot. No slow motion, no cut to a better angle, no automatic framing of the interesting thing.
- **Must.** The game has one kind of cut. In the first frame in which the person whose seat the player has taken can no longer act, the picture is at that flight's Console on the ground, without a fade and without a move of the camera. There is no way to move along, because the eye was that person's (Crew design 5.3). The game design asks that no injury and no death be shown, and says what the player sees instead: in that frame the picture goes to that flight's Console on the ground (GDD 9.4). The executive producer approved this cut on 30 December 2026. Nothing of the cabin from that frame on is shown anywhere: in no replay, in no recording and from no camera. From outside the vehicle is drawn as it is.

### 1.4 The same world at every distance

The Pull-Back is one continuous move, so the world has no separate "map look" (GDD 2.5, technical design 03, section 7).

- **Must.** A body looks like itself from the surface, from orbit and from across the Solar System: the same data, the same light, less detail.
- **Must.** Beyond the range where the game holds the true state, about 45,000 km from the player's seat or Console, or from Earth when no seat is taken (GDD 9.5), a vehicle is not drawn as hardware at all. It is an instrument mark at the agency's estimate, with its band and its age. Bodies stay in the world at every distance, because where a planet is and how it is lit are known.
- **Must.** Reduced motion replaces the move with a short fade and changes nothing else (GDD 8.7).

## 2. Sky and atmosphere

**What must be true:** "The real sky for the date and place, continuous from the pad through the limb to black, as the Pull-Back requires (section 2.5)" (GDD 9.5).

| Element | Direction | Driven by |
|---|---|---|
| The Sun | A disk of the true size and brightness, darker toward its edge. At 1 AU it is half a degree across. From Jupiter it is a fifth of that, and from the heliopause it is a point: the brightest star in the sky, and still bright enough to cast a shadow. **Must not** be a sprite with rays | Ephemeris, distance |
| Stars | Points with physical brightness and color, never sprites, never twinkling in vacuum. In air they twinkle near the horizon and redden as they set. They are invisible beside a sunlit surface near the Sun, because the eye is adapted to the surface, and they appear when the eye is in shadow or far from the Sun | Catalog, eye exposure |
| The Milky Way | **Should.** Faint, and seen only by a dark-adapted eye. It is the reward for looking away from every bright thing | A source the technical design has yet to clear |
| Air | One scattering model for every world with air, set by the simulation's atmosphere for that world. Blue days, red sunsets and the twilight arch on Earth. A butterscotch day and a blue glow around the setting Sun on Mars, which is what its dust does | Atmosphere composition and dust (technical design 03, section 8) |
| The limb | From orbit the air is a thin bright line, blue at its top, that carries sunrise and sunset colors around the edge of the night side. It is the same air the player launched through | The same model |
| Clouds | One cloud field, shared with the weather the simulation flies in (technical design 03). The player sees the deck the rocket will punch through, and afterward sees its shadow from above. Clouds are lit by the Sun, the sky and the ground, and they shadow the ground | Cloud field, wind |
| Night on a world with air | Starlight, moonlight when the Moon is up, and the Site's own lamps. Moonlight is sunlight four hundred thousand times weaker, and with the eye model of section 1.2 it comes out pale and nearly colorless. No blue night grade is painted over it | Ephemeris, phase |
| Earth's night side | The lights of settlement, from one measured map of the light that leaves the ground at night (campaign design 4.6). The map says how much light leaves each cell of ground, and the game adds nothing to it. That light then passes through the air, the clouds and the eye as every other light does: cloud hides a city, haze dims one near the limb, and a lit cabin drowns them all. Beside it, as before, are moonlight, lightning from the weather's storms and the lamps of the player's own Sites | The map, the cloud field, eye exposure |
| Eclipses and shadow | A vehicle entering a planet's shadow passes through the red ring of every sunset on that world. The light does not switch off, it sets | The simulation's Sun and eclipse query (ORB-M7) |

- **Must.** The sky is continuous from the pad to orbit. There is no cut, no skybox swap and no altitude at which "space" begins. The blue thins, the horizon curves, the stars come out as the eye allows.
- **Must.** What the weather shows is what the weather is. A launch held for clouds is held under clouds the player can see.
- **Must not** paint a nebula, a galaxy backdrop or a lens-flared Sun. The real sky is mostly black with points in it, and it is the more moving for it.
- **Must.** Earth's night side shows the lights of settlement, because Earth is inhabited in the campaign's world (campaign design 4.6). They come from one published map measured from orbit, used as it is. The same map serves the whole campaign: the pattern is that of the map's own year, in 1951 as in any later year, and the credits say what the map is and when it was measured.
- **Must not** redraw the map. No light is added, moved, sharpened or made to flicker, nothing is generated beneath a cell of it, and it does not grow with the years. No name, line or label marks anything on it (GDD 9.7). Where the measured pattern follows a border, it shows as it does from orbit and nothing points it out.
- **Must.** The whole map may be dimmed by one factor and is never brightened. The first value of the factor is 1: what leaves the ground is what was measured. What reaches the player is less, by the air, the clouds and the eye.
- **Must.** Such a map holds brightness and no color, so the lights get one color, the same for the whole map and the whole campaign: that of a lamp near 2,200 K, a first value to judge when Earth from orbit is first reviewed. The credits say that the color is chosen and not measured. The map's figure is a radiance over the band of the sensor that measured it. It is turned into visible light once, by the spectrum of that one lamp, and the package that does so states the figure it used.
- **Must.** The map says how much light leaves a cell about half a kilometer across, and nothing about where in the cell a lamp stands. It is therefore drawn only where a cell is small in the view, so that a cell never shows as a cell: in full where a cell is smaller than a hundredth of the view's height, fading to nothing where it would be a fiftieth, and not at all where it would be larger (first values). Magnification counts: a magnified view of far ground follows the same rule. In a view 60° tall with no magnification the map is drawn in full beyond about 45 km from the eye, where a cell is about as wide as the Moon in the sky, and not at all within about 22 km. Ground near the eye never glows. At a Site by night the only lamps are the Site's own, as the night firing sheet has it.
- **Must.** How much of the map is drawn depends on nothing but how large a cell is in the view. It never depends on the place, the date or what the player has built.
- **Must.** The map also holds the lamps of real launch sites, whether or not the player has built there, which the campaign design accepts. Seen from above, a player's Site adds its own lamps to the map's.
- **Must.** The lights are scenery. No instrument reads them, nothing the player does changes them, and no other rule of this direction depends on them. If no map can be cleared for use (technical design 06, section 5), the night side is dark except for moonlight, lightning and the player's own Sites. The two candidates read so far are in the [reference sets](reference/README.md).

## 3. Engine plumes

**What must be true:** "Generated from the engine's definition and the air around it. Two engine designs have different plumes, and one engine's plume changes with altitude" (GDD 9.5).

A plume is the exhaust's own light, computed by the simulation from the temperature and contents of each piece of gas (PRP-M21 and PRP-M22 in simulation document 02). The art direction does not choose a plume's color or brightness. It says what a plume must show, so that a wrong one can be recognized.

| What the player should be able to read | What makes it |
|---|---|
| **The propellants.** Alcohol burns pale, clear yellow. Kerosene is yellow-white, opaque with soot, and several hundred times brighter. Hydrogen is the faintest of the large jets: a dim yellow-orange from traces of sodium, about a sixth as bright as alcohol over most of its length, and showing mostly at its spots. Methane is close to alcohol and about twice as bright. Storable propellants are dimmer than alcohol. Solid motors are blinding white with a column of smoke. An ion engine is a faint glow, seen only in the dark | Flame temperature, soot, and what the exhaust carries. The comparisons are the simulation's, for jets of one size (PRP-M22), and its light model decides |
| **The air outside.** At the pad the air squeezes the jet into a narrow column with a chain of bright spots. As the rocket climbs the spots stretch and fade, and the jet swells. In vacuum it opens into a wide, thin, nearly invisible fan that only glows close to the nozzle | Pressure at the nozzle exit against pressure outside |
| **Health.** A steady core means a healthy engine. A sooty, narrow, orange flame means low pressure. A streak down one side means a burning wall. Every start and every shutdown passes through an unsteady flame for a moment | Chamber pressure, mixture, and the simulation's failure models |
| **The cycle.** An engine that dumps its turbine exhaust shows a second, cooler, sootier jet or a plume of steam beside the main one | The engine's definition |
| **Power.** A bigger engine has a bigger jet, not a brighter texture. Brightness per area comes from the gas, and total light from how much gas there is | Flow and size |

- **Must.** The plume lights what is around it: the vehicle, the pad, the ground, its own smoke and steam. This is most of what makes a launch beautiful, and it is never faked with a separate light.
- **Must.** The core of a healthy jet is steady. Visible motion belongs to the slow parts: the ragged edge where exhaust burns in air, smoke, steam, dust.
- **Must.** Clustered engines interact. Jets merge downstream, and at altitude hot gas is drawn back up between the nozzles (simulation AER-M11). Both show.
- **Must.** Smoke, steam and dust are pushed by the exhaust and the wind and are lit, shadowed and seen through like any cloud. On an airless world dust does not billow. It leaves in flat, fast sheets close to the ground and falls back along straight paths, and under a descending lander it can hide the surface (simulation SRF-M7).
- **Must not** use a recorded flame, a looping texture, a cone with a gradient, or one plume for all engines.
- **Should.** Heat shimmer, where hot gas lies between the eye and what is behind it, and nowhere else.

A clean flame by day is one of the hard cases. The jet of the first engine is fainter than a clear daytime sky, so in daylight it is close to invisible, as the reference photographs show. The same plume is drawn by day and by night, and nothing brightens it for the day. What tells the eye that the engine runs is the shimmer behind it, the cloud of steam, the dust, the frost falling from the tank, and the sound.

A plume in vacuum is the other: it is physically almost invisible, and the temptation is to draw it anyway. The direction is to keep it true. A burn in orbit is known by its glow at the nozzle, by its light on the vehicle, by the instruments and, inside, by the sound the structure carries.

## 4. Reentry

**What must be true:** "The glow follows the simulated heating. It is never a canned effect" (GDD 9.5).

- **Must.** The glow comes from two things the simulation computes: the hot gas in front of the vehicle, and the vehicle's own surface. Each zone of the skin has its own temperature and glows at that temperature, dull red, then orange, then yellow-white, and stays dark where it is cool (the simulation divides the skin into up to 16 zones).
- **Must.** The hot spot is where the simulation puts it. A vehicle flying at an angle glows on the side that faces the flow. One that loses a tile glows there first.
- **Must.** The trail behind the vehicle is long, bright and seen from the ground as a moving star with a tail. From inside, the window shows the color of the glowing gas rising and fading as the heating does, flickering as the flow does. It lights the cabin, because it is a light source.
- **Must.** Fast returns look different. Above about 9 km/s the gas itself radiates strongly, and the simulation heats the vehicle with it. The glow is then brighter and whiter than any return from low orbit.
- **Must.** Scorching stays. A heat shield chars as it works, and the simulation's char never un-chars. A capsule on the recovery ship is visibly the one that came through, and a reusable vehicle carries its history on its skin.
- **Must.** A breakup is hardware coming apart as the simulation says: a few large pieces on their own paths, each glowing by its own heating, and a spray of small ones. Nothing is shown of anyone aboard (GDD 9.4).
- **Must not** play a fireball overlay, tint the screen, or start the glow at a fixed altitude.

The radio blackout belongs to this subject but not to this register. The world shows fire at the window. The loop going quiet is an instrument, and the audio and interface direction own it.

## 5. Terrain under real light

**What must be true:** "Built from public science data (section 10.1), with the Sun at its true angle and strength: hard shadows on the Moon, dim light in the outer system. Areas no mission has mapped are labeled as unmapped (section 11.1)" (GDD 9.5).

- **Must.** The ground the player sees is the ground the vehicle touches. Picture and physics read the same heights, down to the scale of a landing leg (technical design 03, section 5.2).
- **Must.** The Sun is at its true place and strength for the date. On an airless world shadows are hard-edged and black except for light bounced from sunlit ground nearby. Long shadows at a low Sun are how a pilot reads slope and rocks, so they must be exact.
- **Must.** The surface behaves like the material it is. Lunar soil is dark, about as reflective as worn asphalt, and it throws light back toward the Sun, so the ground is brightest around the shadow of the observer's own vehicle. Ice is bright. Water shows the Sun's glitter and the color of the sky.
- **Must.** Far from the Sun the world is truly dimmer. The eye adapts, so a sunlit plain at Saturn is still readable. What tells the player how far they have come is everything else: the Sun is small, shadows are razor-edged, stars stand in the sky at noon, and the color has begun to drain out of the dimmest scenes.
- **Must.** Where data ends, the picture says so. Detail finer than the measurements is generated by stated rules for craters and rocks, the same rules the simulation uses for the ground's hazards. An area that no real mission has mapped has no measurements at all. Its ground is generated by the same rules and kept plain, and it carries the word "unmapped" on every instrument that shows it (GDD 9.5). It is never dressed up as known.
- **Must.** Earth from orbit is the showpiece of this subject: oceans with glitter, land in its true colors by season, cloud shadows, snow, the thin line of air.
- **Must not** exaggerate relief, deepen colors, or add atmosphere to an airless world for depth. The Moon's horizon is close and sharp, and distance on it is hard to judge. That difficulty is real and the game keeps it.

That label is about what real missions have measured. What the agency in the campaign has surveyed is a separate matter, and it belongs to the instruments. The world shows what is there and the Atlas shows what the agency knows, and on new ground they differ. Before any flight of the player's has imaged the far side of the Moon, a player flying over it sees the real terrain out of the window while the Atlas's map of it is blank and marked "not yet surveyed". That is the two registers doing their work.

### 5.1 Levels of detail for bodies

The design gives every body one of two levels of detail in each release, and the campaign design fixes the list: which bodies, the level of each in each of the five releases, and the release in which each becomes landable (GDD 11.1, campaign design 4.2 to 4.4). The art direction says what each level has to hold up to.

| Level | Holds up from | What it needs |
|---|---|---|
| Distant | A flyby: the body fills the view for minutes and is never closer than a few radii | True size, shape, rotation, phase, color and brightness. Bands and storms on a giant planet. Rings that are lit from behind when seen from the far side and that cast and take shadows. No surface detail the data does not hold |
| Close | A low pass: the horizon is curved and features cross the view | Measured heights and color where they exist, generated detail below them by the stated rules, correct shadows, air and clouds where the body has them |
| Landable | Standing on it | Everything in "close", plus ground that is right under a landing leg, rocks and slopes that match what the instruments report, and dust that answers to an engine |

- **Must.** Every body on the list is present from the first release at its true place, size and brightness, so the sky is right everywhere (GDD 11.1).
- **Must.** Release 1 gives close detail to Earth, the Moon and Jupiter, which the Long Shot passes. Jupiter is the first thing in the game that is not home, and it gets a reference set of its own.
- **Must.** Every other body on the list has distant detail in release 1. Later releases bring bodies close in the order the campaign design sets, and the reference sets are planned by its releases ([reference sets](reference/README.md)).
- **Must.** A world's air does not wait for its ground. Every body that has air has it from release 1, whatever its level of detail (campaign design 4.5). Venus, Mars, Titan and the giant planets show their true limb, haze and sky from the first release, and a probe that enters such air sees that world's sky above ground that is still soft.
- **Must.** If a release must shrink, bodies give up close detail in the order the campaign design sets (4.3 and 4.4). A body that gives up close detail keeps distant detail. No body on the list ever leaves the sky.
- **Must.** A body with distant detail is honest about it up close. If a vehicle comes nearer than the level was built for, the surface stays soft and the instruments mark it "unmapped at this range". It does not sharpen into invented features.
- **Open.** The colors of the Moon, Jupiter and the distant bodies have no cleared data source yet (technical design 06, section 5). The reference sets for those bodies wait for it.

**A vehicle at rest on a world that is not yet landable.** A vehicle that touches such a world softly comes to rest on a plain surface: rigid, with no soil, no dust and no rocks, and lying on the ground as it is drawn, slope included (campaign design 4.5, and simulation document 09, SRF-M15). With a crew aboard, what the touch did not break goes on working, and nothing can be done outside the vehicle. With nobody aboard the vehicle is inert from its first touch. The world carries no label, so what the player sees there has to be honest by itself.

- **Must.** The ground is drawn as that body's level of detail holds it, and nothing is added for the occasion: no rocks, no dust that answers the engine, no prints under the vehicle and no scorch. The picture shows no relief that the surface under the vehicle does not have: nothing generated that is finer than 7 m, and nothing generated at all on a body with distant detail (SRF-M15). Up close it stays soft, as any ground does when it is seen from nearer than its level was built for.
- **Must.** The vehicle is seen to rest on the ground that is drawn. It never hangs above that ground or stands sunk into it. The same holds for every vehicle on such a world, crewed or not, from its first touch until it is at rest: a body has one ground in each release, the one the installed release draws.
- **Must.** The vehicle is drawn in the stance in which it came to rest, with what the touch dented or broke. In release 1 no vehicle has landing legs, so it stands on the rim of its nozzle or lies on its hull, and on a slope it may slide or topple (SRF-M15).
- **Must not** set the vehicle upright, level it, or give it legs or a stand for the picture.
- **Must not** close for the picture what a rigid surface leaves open. A flat part rarely lies flush on such ground: the edge of a pad stands half a centimeter off the ground or in it in the middle case, and of a vehicle with four legs one foot often stays in the air, 8 to 12 cm up in the middle case (SRF-M15). Both are drawn as they are.
- **Must.** The sky, the Sun, the shadows and the vehicle's own lights are true there, as everywhere, and the plume is the engine's true plume in that world's air or in vacuum, up to the ground. What a plume does to the ground, and the ground to the plume, is not computed on such a world (SRF-M15), so none of it is drawn: no sheet of gas spreading over the ground, no dust and no scorch.
- **Must not** show a figure outside the vehicle.
- The words that say the surface is not modeled in the installed release belong to the planner, the Commit Gate and the Record (interface direction, section 5).

### 5.2 The crossing

The heliopause is the game's destination, and it has no picture. "The game never displays the crossing. It shows up in the instruments the ship carries" (simulation document 08). The art direction's whole task there is restraint: a small Sun among the stars, a machine lit faintly from one side, and a trace on an instrument that changes. **Must not** draw a boundary, a glow, a wall or a shock.

## 6. Hardware

**What must be true:** "Generated from the Article's definition. Its styling follows the technology in use, not the calendar. Every visible switch works" (GDD 9.5).

### 6.1 It looks the way it was made

All hardware is generated from the definition of an Article, by rules about how such a part is built (technical design 06, section 3). The art direction adds no ornament. Its rules are these.

- **Must.** Shape comes from function and nothing else. A tank is the shape that holds its pressure. A radiator is as large as the heat it must lose, which is why a nuclear ship is mostly radiator. A vehicle built in orbit and never meant to land is an open truss with tanks and panels hung on it. Nothing is streamlined that never meets air.
- **Must.** Surface comes from manufacture: plates of a stock width with seams between them, domes made of gores, a ring of bolts around every flange and hatch, welds where welds would be. A thin-walled tank that only holds its shape under pressure shows it.
- **Must.** Finish comes from thermal design, because a finish is simulation data: how much sunlight a surface absorbs and how well it radiates (simulation THP-M3). White paint where a part must stay cool in sunlight, black where it must radiate, bare metal, foam, foil blankets with their creases. A vehicle's colors are therefore a diagram of its heat.
- **Must.** Markings carry real information at the real place: serial number, propellant, hazard, fill and drain ports. High-contrast patterns on a rocket are there so that tracking cameras can read its roll. The agency's name and a mission patch are the only decoration, and both are generated (GDD 9.1).
- **Must not** show a real flag, emblem, agency, company or program name, or anything that could be mistaken for one (GDD 9.7). Generated names and marks pass the blocklist in technical design 06.

### 6.2 It looks as used as its record says

"Hardware should look as used as its record says" (GDD 9.3). Wear is never a texture choice. It is read from the unit.

| What shows | Read from |
|---|---|
| Frost on bare cold tanks and lines, and its falling at ignition | Wall temperature |
| Soot around nozzles and up the flanks of a reused booster | Burn history and wear counters |
| Scorch and char on a heat shield | Peak heating of each zone |
| Discolored metal near engines | Peak temperature |
| Dust on a surface vehicle, which also changes how hot it runs | Dust cover in the thermal model |
| Yellowed paint and darkened blankets after years in sunlight | Age in the thermal model |
| Small pits and holes | Recorded impacts |
| Parts glowing: radiators on a hot ship, a nozzle after a burn | Temperature |

- **Must.** Two units of the same design with different histories look different, and the same unit looks the same every time it is drawn.
- **Must.** A unit's serial number can be read on the hardware wherever the unit appears, since its biography is reached from there (GDD 9.3).
- **Must.** New hardware looks new and clean, with the small flaws of manufacture and none of use.

### 6.3 Styling follows technology

Hardware does not look like a year. It looks like the technology its definition uses, so an agency that keeps flying old designs keeps their look, and one that develops a new material early gets its look early.

| What the Article uses | What it looks like |
|---|---|
| Riveted and welded sheet metal, steel structures, pressure-fed and early pump-fed engines | Visible rivets and frames, thick paint, external plumbing, simple cylinders and cones |
| Milled and chemically thinned aluminum, sprayed foam, ablative shields | Clean barrels with machined patterns inside, orange or white foam, blunt capsules |
| Reusable tiles and blankets, composites, deep-throttling engines | Tile patterns, soot on flown boosters, landing legs and fins, black composite |
| Structures built in orbit, large radiators, nuclear power | Trusses, kilometers of panel seen edge-on, a reactor far from the crew behind a shadow shield |
| Technology the game labels speculative | The same rules, applied to the published study. It looks engineered, not magical, and its label is shown wherever it is named |

The same holds for instruments. A cockpit's dials, tapes, lamps and screens follow the avionics the Article carries, and the interface direction fixes how each kind is drawn.

### 6.4 Cockpits

The cockpit is a Console inside the vehicle (GDD 2.5). It is where the two registers meet.

- **Must.** The panel, its switches and its structure are hardware and follow every rule above. They are lit by the cabin lights, by the window and by their own lamps, all of which are real loads.
- **Must.** Every visible switch works (GDD 9.5). A panel has no dummy controls and no painted detail that looks like a control.
- **Must.** What an instrument shows on its face is the instrument register, legible whatever the cabin's light (principles, section 3).
- **Must.** The window shows the world, through glass that reflects the cabin faintly when the cabin is brighter than the outside.
- **Must not** show the player. There is no avatar, no hands, no body, no reflection of a face (GDD 9.1, 9.4).
- **Must not** show the inside of a cabin from outside (GDD 9.4). The pane of a cabin's window is coated against glare. From outside it is a dark mirror, and when the cabin is lit at night it is a glow without shapes (Crew design 7.3).

### 6.5 Sites and launch structures

- **Must.** A Site is hardware on real terrain and follows the same rules: built from function, marked with real information, lit by its own lamps.
- **Must.** A Site looks improvised when it is new and grows by what the player builds there. Its first stand is welded steel and a concrete block.
- **Must.** Nothing is shown inside. A bunker, a control room and a habitat are seen from outside, with lit windows when their power is on (GDD 9.4).

## 7. People without faces

"The art direction document must say how one suited figure is told from another without a face" (GDD 9.4).

Crew are seen as suited figures with the visor down, aboard a vehicle or at work outside it. Flight controllers are never shown. No face appears anywhere: not behind a visor, not in a service record, not on a patch.

The first release draws no figure in a suit, and its cabins have one seat. The executive producer decided that on 30 December 2026, on the Crew design's recommendation (its 7.3): a neighbor's knee and glove could not have been hidden, and an empty couch where somebody sits would have shown the world wrong. So the rules of this section hold from the first figure on, which release 2 brings, and ART-33 has nothing to measure before then. ART-32 holds from the first release, because half of it is about the cockpit. The mark is given when a person joins all the same, and on that person's page it is drawn flat, as an instrument sign.

A figure is told from another in four ways, and the first three do not depend on color.

1. **Bands.** Every Crew member has a personal mark, given when they join and kept for life: a pattern of one to four bands, each narrow or wide, worn on the upper arms and the lower legs, and one of six plain shapes on the crown of the helmet, so that the mark can be seen from any side. The pattern is what identifies. That gives 180 marks that can be told apart in gray, and color multiplies them. No two people who serve at the same time share a mark in gray. Real spacesuits have used colored stripes for exactly this.
2. **Lettering.** The call sign is on the chest, the back and the helmet, in letters large enough to read when the figure is a sixth of the screen's height.
3. **The label.** Looking at a figure brings up its call sign and name as an instrument mark. This is the path that always works, at any distance, for any player.
4. **The suit.** A suit is a unit with a serial number and a record, and it wears as its record says: dust to the knees after a walk, scuffed gloves, a patch from each mission. Over a campaign a veteran's suit looks like a veteran's suit.

- **Must.** The visor is opaque, and it mirrors the world. It shows the ground, the vehicle and the sky. It never shows a face, and never the player.
- **Must.** Figures move as people in suits move: slowly, stiffly, with the bounce of the local gravity. Their motion comes from the task the simulation says they are doing. They do not gesture, act or perform (GDD 9.4, 11.3).
- **Must.** Figures differ in height and build as their records say, within what a suit shows.
- **Must not** show injury or death. A figure is never shown limp, damaged or drifting. A loss is reported on the loop and in the Record (GDD 7.6, 9.4).
- **Must.** When somebody outside a vehicle can no longer act, nothing of it is shown (Crew design 5.11). If it is the player's own person, or a camera is looking at them, the view is in that frame at the nearest Console with a person at it, as from a seat (section 1.3), and the outside cameras of that place are not offered until the flight, or the work outside, has ended. From that frame on neither the figure nor its suit is drawn, from any camera. Its mark on the instruments stays where the last reading was and reads "no reading". A companion is still drawn, at work. This is one of the two things that the world leaves out on purpose (principles, section 2).

Affection in this game comes from knowing someone's record and hearing their voice (GDD 9.3). The picture's part is small and exact: the player should be able to say "that one is Okafor" from across a crater.

## 8. Fire, water and failure

Events that are not one of the five subjects follow the same rules. Each is driven by a simulation quantity and none is an animation (technical design 03, section 9).

| Event | Direction | Driven by |
|---|---|---|
| A burst tank or an explosion | A fireball of the size and duration the propellant mass gives, then smoke. Debris on its own paths. Seen from where the player is, lit by itself. It is over quickly, and what remains is a quiet, damaged stand | Simulation FLR-M9 |
| Parachutes | Cloth that opens in stages and can tear | Inflation state |
| Splashdown | Spray and foam sized by the impact and the sea | Impact speed, sea state |
| Staging and separation | Small jets, bolts, a brief puff. Mostly silent picture, structure-borne sound | Separation events |
| Lightning | A real light source that can show the cloud a rocket is about to enter | Weather |

- **Must.** A failure is shown as plainly as a success. No slow motion, no linger, no dramatic angle. The player learns what happened from the Record's Why trace, and the picture's job is not to contradict it.
- **Must not** recreate a real accident, in look or in framing.

## 9. What gives way

When the frame budget is short (technical design 03, section 11, and 08), each subject gives way in its own order. No step changes what happens.

| Subject | Gives way first | Then | Never |
|---|---|---|---|
| Sky | Cloud detail at distance | Steps through the air | The Sun's place and strength, star positions, the continuity from ground to orbit |
| Plumes | Shimmer | Particle counts, steps through smoke | The plume lighting its surroundings, its shape against the outside pressure, the steadiness of its core |
| Reentry | Detail in the trail | Steps through the glowing gas | Where the vehicle glows, and that the glow follows the heating |
| Terrain | Small rocks far away | Shadow softness, texture sharpness | Heights under a vehicle, shadow directions, the "unmapped" label |
| Hardware | Bolts and seams at distance | Reflections in visors and windows | Serial numbers at reading distance, wear that follows the record, working switches |

## 10. Reference sets

A subject is done when the executive producer signs it off beside its set (GDD 9.5). The rules for a set are in [`reference/`](reference/README.md). Each is fixed before its subject is built, by someone who is not building it.

| Set | Needed for | What it must hold |
|---|---|---|
| Night engine firing | Gate 1, The Stand | Fixed: three photographs and three recordings |
| The Stand by day | Gate 1, The Stand | Fixed: three photographs, D1 to D3. A hard, low Sun on bare steel is still wanted |
| Plume at altitude | The first flight | A launch in the first seconds, and a plume widening with altitude seen from the ground |
| Sky from the ground to orbit | The Seat | Twilight from the ground, the limb from orbit, a sunrise from orbit, stars from a dark site |
| Earth from orbit | The Seat | Glitter on ocean, cloud shadows, a coastline at a known time of day |
| Reentry | Orbit and return | A return seen from the ground, the view from a window, a flown heat shield |
| Hardware and instruments | The Seat | A period cockpit, a flown capsule, a reused booster |
| The Moon | Release 1 for the view from a low pass, release 2 for the surface | From orbit at low and high Sun. Surface photographs at low, middle and high Sun, the Earth above the horizon, dust under an engine |
| Jupiter | Release 1, for the Long Shot | The planet from a flyby at several phases |
| Mars | Release 4 | A day, a sunset, a dust storm |

- **Must.** A generated subject is judged on designs picked at random, beside the showpieces: the reference Articles at three extremes of their parameters, five designs with their plumes picked at random, a console and a launch structure, once per milestone (technical design 06, section 9).
- **Must.** Each set says what it cannot show, as the night firing set does.

## 11. Checks

These checks hold for every scene. Checks ART-01 to ART-19 are in the night firing sheet. The technical design's own checks already cover exact heights (REN-07, CON-18), a white card through an eclipse (REN-12), a gray card from 0.3 to 1,000 AU (REN-14), the unmapped label (REN-25) and the reduced flash limit (REN-26), and are not repeated here.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| ART-20 | No light without a source: in one scene of each kind (Site by day, Site by night, orbit, cockpit, surface of an airless body), every source in the list of section 1.1 is turned off | The world is black: no pixel above 0.1% of display white. Instrument marks are unchanged | Section 1.1. Principles, section 3 | Software drawing |
| ART-21 | No effect of a lens or a film: the list of passes that the renderer runs | It holds none of lens flare, ghost disc, long streak, dirt, color fringe, grain, vignette or depth of field | Section 1.1 | Build |
| ART-22 | Tone curve: ramps from 6 stops under mid-gray to 10 stops over, each as bright as the gray ramp at every stop: gray, each of the screen's three primaries, each two of them in equal parts, and five mixed colors, given as parts of the screen's red, green and blue light: the night firing's flame 1, 0.28, 0.01 (its CIE x 0.52, y 0.42), a sky blue 0.25, 0.45, 1, a violet 0.35, 0.1, 1, a blue-green 0, 0.7, 1 and a rose 1, 0.1, 0.4. The ramps go into the curve itself, behind everything that belongs to the eye, with at least 16 points to a stop. And the eye's local part, with eye exposure held so that mid-gray stays where it is: a white disc 6 stops over mid-gray on an even field, once with the field at mid-gray and once with it 6 stops under, and an even field 2 stops over mid-gray that fills half the view beside black | Brightness on screen never falls as scene light rises. Every ramp ends in white, all three parts within 3 of the 255 steps of an 8-bit display from full, no more than 4 stops after the gray ramp does. From the stop at which one part of a ramp first stands at full, which is within half a step of 255, until its white, its weakest part rises by at least 4 steps in every half stop that lies whole between the two. Hue is the direction from the screen's white in the CIE 1976 chromaticity diagram, counted while the brightest part stands at 3 steps or more and the color is at least a tenth as far from white as its ramp gets. On the ramp of a primary and of two in equal parts it moves by less than 2°. On a mixed ramp it moves, from mid-gray up, only toward the equal mix of its two strongest primaries, never past it and by no more than 25° in any one stop, and from mid-gray down only away from it, by no more than 30° in all. A turn of less than half a degree the wrong way, or past that mix, does not count. Where the gray ramp reaches white, the flame's hue is nearer to yellow's than to its own at mid-gray. Around the disc, on both fields, brightness on screen rises with distance from its edge by no more than a tenth of a stop. The bright half is drawn the same everywhere, within a tenth of a stop. The tenth of a stop is counted in the light of the finished screen, read before the picture is rounded to the display's steps, and a difference smaller than one of the 255 steps of an 8-bit display does not count. The ramps are read before the picture is rounded, too | Sections 1.1 and 1.2 | Software drawing |
| ART-23 | The eye toward dark: from a sunlit gray card to starlight | Three stops in 1.5 s ± 0.5 s, then no faster than one stop per 3 s and no slower than one per 6 s | Section 1.2. The night firing sheet, section 4.8 | Recorded frames |
| ART-24 | Stars against the Sun: a sunlit gray card fills a tenth of a view 60° tall at 1080p, eye exposure | At 1 AU no star shows. At 30 AU every star brighter than magnitude 1 shows | Section 2. Technical design 03, section 8 | Recorded frames |
| ART-25 | One world at every distance: a marked region 500 km across on an airless body, seen along one line of sight from ten distances between 2,000 and 100,000 km, corrected for exposure | Its mean brightness and color within 5% from step to step | Section 1.4 | Recorded frames |
| ART-26 | No hardware beyond the true state: a vehicle 100,000 km from the seat | Drawn as an instrument mark only | GDD 9.5 | Recorded frames |
| ART-27 | Plumes differ by design and by altitude: two engine definitions at sea level, and one at 1, 0.3, 0.05 and 0 atmospheres | The two differ in color or shape by more than the frame-to-frame noise. The width of the jet one exit diameter down rises at each step. At 1, 0.3 and 0.05 atmospheres the first bright spot's distance follows PRP-M21 within 10%, and at zero pressure there are no spots | GDD 9.5. Simulation PRP-M21 | Software drawing |
| ART-28 | A plume lights its surroundings: a white card 10 m from a running engine, with the plume's emission on and forced to zero | Light on the card equals the simulation's figure within 20%, and is zero with emission off | Simulation PRP-M22 | Software drawing |
| ART-29 | Reentry glow follows heating: each zone's brightness against its simulated surface temperature over a recorded entry | Black-body brightness within 20% above 1,000 K. No glow below 800 K. The brightest zone is the simulation's hottest | Section 4. Black-body brightness in simulation document 02 | Software drawing |
| ART-30 | Wear follows the record: two units of one design, one new and one with ten flights, and the same flown unit drawn twice | Soot and scorch cover more area on the flown unit. The two drawings of the same unit are identical | GDD 9.3. Section 6.2 | Software drawing |
| ART-31 | Serial numbers can be read: the serial number of a unit that fills a quarter of the frame's height at 1080p | Letters at least 9 pixels high, or a third as high as the unit is wide where that is less | Section 6.2. Technical design 03, section 10 | Recorded frames |
| ART-32 | No face and no player: every figure the generator can make, and every cockpit | No head or face geometry exists. The visor lets nothing through. No mesh is attached to the camera | GDD 9.4 | Build |
| ART-33 | Figures can be told apart without color: 1,000 random crews of up to twelve, drawn from 180 serving Crew, in gray, each figure 180 pixels tall | No two figures in a crew share both band pattern and crown shape. Each narrow band is at least 4 pixels wide and each wide band at least twice that | Section 7 | Recorded frames |
| ART-34 | No real marks: every generated name, patch and marking in 1,000 random Articles | None matches the blocklist of technical design 06 | GDD 9.7. Technical design 06 | Build |
| ART-35 | Detail levels are honest: a body with distant detail seen from a tenth of its radius | No feature is sharper than its data. Instruments that show it read "unmapped at this range" | GDD 9.5 and 11.1. Section 5.1 | Recorded frames |
| ART-36 | Stars have their true brightness: 20 catalog stars from magnitude 0 to 5 in one frame, at a fixed camera exposure | The brightness of each on screen, relative to the others, within 0.2 magnitude of the catalog | The star catalog's own magnitudes | Software drawing |
| ART-37 | Earth's night lights are the map and nothing more. With a map installed, three views of the night side, each 60° tall: from 400 km up, the same view magnified 30 times, and from 2 m above ground that the map shows lit. In the first, the light that the renderer gives 1,000 lit cells of the map and 1,000 dark ones chosen at random, read before air, cloud and eye. With no map installed: the ground of the night side seen from 400 km up | The light of each lit cell is the map's value turned into light by the one stated conversion, times one factor that is the same for all cells within 5% and no greater than 1. No light leaves a dark cell. All lit cells have one color. The magnified view and the view from the ground show none of the map's light, because a cell would be larger there than a fiftieth of the view's height. With no map installed, the ground of the night side gives off no light of its own except at the player's Sites | Section 2. Campaign design 4.6 | Software drawing, with light read inside the renderer |
| ART-38 | One ground on a world that is not yet landable: on the Moon with only release 1 installed, a crewed vehicle and an uncrewed one, each brought down softly at ten places chosen at random, five where the ground slopes by less than 2° and five where it slopes by 10° to 20°, and seen where it has come to rest, standing or lying, from a point 20 m from it and 5 m above the ground, first from across the slope, in a view 60° tall at 1080p. And the same views with the vehicle removed | At each point where the simulation reports the vehicle bearing on the ground, the drawn vehicle and the drawn ground meet within 2 pixels: no wider gap, and no more of the vehicle under the ground. Each such point is judged in a view where neither other ground nor the vehicle stands before it. The camera goes around the vehicle in steps of 45° until there is one, and a point that no step shows is judged from the drawn shapes. With the vehicle's shadow and its own light left out, the ground is drawn the same with the vehicle as without it. No figure is outside the vehicle | Section 5.1. Campaign design 4.5. Simulation document 09, SRF-M15 | Software drawing |

Whether any of it is beautiful is not a check. It is judged, beside a reference set, by one person (GDD 10.3).

## 12. The design's six questions

The art direction adds four things that the game design document does not already describe. Each answers the six decision tests (GDD 2.6).

| | Personal bands on suits | The eye's loss of color in the dark | Styling by technology | Detail levels made visible ("unmapped at this range") |
|---|---|---|---|---|
| 1. Which noun | Crew | Site and Article. It is part of how both are seen, and it adds no state to either | Article | Record, through the Atlas, where the label is shown |
| 2. Prediction, Commit, finding out, hand-over | Supports finding out and hand-over: the player knows who is doing the work they delegated | Supports finding out, by making distance and darkness felt | Supports prediction: what an Article looks like tells what it is made of | Supports prediction: the player knows what is not known before committing to a pass |
| 3. Which place | The world as seen from a Console, and the Manifest's Crew list, which shows the same pattern | Wherever the world is seen | The Bench, as a drawing, and the world | The Console and the Pull-Back |
| 4. Headless, and against what | Yes: the pattern is data on the Crew record. No outside reference is needed | Not applicable. The curve follows published thresholds of human vision | Yes: the look is a function of the definition. Reference photographs per technology | Yes: the label is a channel. The reference is the survey coverage of the data itself |
| 5. Help | Not Help | Not Help. Instruments are unaffected | Not Help | Not Help |
| 6. Feel-review time | Covered by the first moment on the feel list with a crew outside a vehicle | Covered by the night firing and by the first view far from the Sun | Covered by each milestone's contact sheet | None. Agent evidence is enough |

## 13. Open points

| Point | Owner |
|---|---|
| Data sources for star positions and colors, the Milky Way, cloud climatology, and the color of the Moon, Jupiter and the distant bodies | Technical design 06 |
| How the simulated heating of a zone and of the gas in front of it becomes light at a window. The surface is a black body at its temperature. The gas needs a stated model | Simulation and art direction |
| Which measured map of Earth's night lights is cleared for use, and its credit. Two candidates are in the reference sets, and neither is cleared | Technical design 06, section 5 |
| The color of Earth's night lights, the factor that may dim them and the sizes of a cell in the view between which the map fades. All are first values | Art direction, when Earth from orbit is first reviewed |
| The thresholds at which the eye loses color, quoted here from memory of the standard ranges of vision, and the history of colored bands on real suits | Art direction confirms both before the first review |
| More than 180 suited Crew serving at once, which would need a larger set of marks | Art direction, if a campaign reaches it |
| The join between shell clouds and volume clouds at rocket speed, which the technical design lists as unsolved. A launch through a cloud deck is a signature view | Technical design |
