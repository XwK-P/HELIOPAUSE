# X-01: one engine firing at night

How the first playable scene is put together, for whoever builds on it. It answers experiments X-01 and X-03 in [09](09-risks-and-first-experiments.md): one rocket engine tested at night, run live on a Mac mini (M6, 16 GB) and good enough to show in the trailer.

- **What it must look and sound like:** the [direction sheet](../direction/scenes/night-engine-firing.md).
- **What happens and when:** [the first static firing](../simulation/missions/first-static-firing.md) and PRP-M1 to M23 in [the propulsion model](../simulation/02-propulsion.md).
- **How to run it:** `cargo run --release -p helio-game -- --windowed`, or `tools/mac-app.sh --run` for a Mac app. `--help` lists the rest.

## The scene

Meters, y up, the origin on the ground under the nozzle. The jet points down, strikes a water-cooled steel deflector and leaves along +x. Cameras stand on the +z side: A at 60 m, B in a bunker at 150 m behind glass, C at 1,000 m. `StandLayout` in `helio-shape` holds every position that two parts share.

## Parts

| Part | Crates | Reads | Gives |
|---|---|---|---|
| Engine and stand | `sim-propulsion`, `helio-command`, `helio-core`, `helio-driver` | commands | `Seen` (the truth, for drawing and sound) and `View` (instrument readings) |
| Geometry | `helio-shape` | the layout, the engine's shape | 400,000 triangles in a tenth of a second |
| Fire | `helio-render-plume`, then `passes/plume.rs` | the engine's `Plume` | the jet's light in a table, 10 light sources, the picture of the jet |
| Steam | `passes/steam*.rs` | water flow, engine, wind | a wind tunnel of 0.9 million cells on the graphics card, 2 million at Recommended |
| Picture | `helio-render` | `Seen`, a camera | one frame in a texture |
| Sound | `helio-audio` | `Seen`, a listener | samples |
| One sitting | `helio-session`, `helio-ui` | controls | the test sequence, the 24-second take, captions, instruments |
| Program and web page | `helio-game`, `helio-web` | all of it | the window |

`helio-render` never sees Bevy. It gets Bevy's own `wgpu` device and draws into its texture, so the same code also runs in a browser and on a machine without a screen (`helio-shot`).

## One frame

1. The exposure follows what the meter read from the last frame. The light sources take the engine's state.
2. The steam's air moves in steps of a thirtieth of a second: carry, push, make it free of divergence, thicken and thin. The work of a step is spread over the pictures until it is due, and a picture between two steps shows the cloud carried on by its own flow. So the same moment looks the same at any rate of pictures from 20 a second up. Below that the cloud falls behind. Clear, even air has nothing to sharpen and no small eddies, so that work is done in three tenths of the box.
3. Two layers of fine billows, each a second old at most, are carried along by the air. Where it has drawn them out of shape, brief ones take their place.
4. Light is worked out through the steam from each source, on a coarse grid with many scatterings, at most 70 times a second. In the first second of a fire, this and the reflection (step 5) are worked out for every picture.
5. Everything is drawn twice: as the wet ground mirrors it, at half size and at most 70 times a second, and then from the camera.
   Each time: solids (position, material), steam (marched with few rays, see below) and surfaces (10 fire lights with shadows, 8 lamps, bounced light, starlight). Then the fire and the steam in front of it and behind it are laid over the picture in one go.
6. The meter reads the picture. Averaging over frames smooths edges and noise.
7. The veil of glare is made. The last pass adds shimmer, glare, the eye's local adaptation, night vision and the film curve.

**The steam's box** reaches from 24 m behind the bucket to 150 m past it and 135 m up. Cells are smallest at the bucket. Above 75 m the cloud thins out, so the cloud never ends in a flat lid.

**The air** is clear enough to see 20 km through (`HAZE`), which still leaves a faint glow around the fire. It lights up only where the fire or a lamp reaches it. What the fire gives to a stretch of air is worked out exactly. How much of that stretch lies in shadow comes from a few rays, one in sixteen, that look closely. The rays between them take over what those found, so the first pictures of a fire show clean shafts of shadow and no specks.

**Few rays.** At High every pixel has a view ray through the steam, and every picture follows them all. At Minimum and Recommended a ray stands for 2 × 2 pixels, at Ultra for one, and each picture follows only one ray in four. They take turns by a fixed pattern of 16 pictures, and averaging over pictures fills in the rest. Every ray is followed in the first second after a fire starts, again after the jet does, and in the first picture after a cut, when there is nothing to fill in from. The pattern depends on the picture's number alone. Between pictures, `taa.wgsl` pulls the old color toward what the new one shows around a pixel. In a cloud drawn with few rays that look has to reach past the pixels that share a ray, or each picture's rays stand alone as grain. Where steam is so fast that no earlier picture helps, every ray is first held near to what the rays beside it found (`steam_air_smooth.wgsl`), and `taa.wgsl` shows what lies around a pixel instead of the pixel's own ray.

**Where steam meets steel.** Beside the edge of a post, the ray for 2 × 2 pixels ended on the post for some of them and went past it for others. So each ray says how far it got, and a pixel takes those that ended near its own surface (`steam_composite.wgsl`). Where none of the four nearest did, it asks the twelve around them. The average over pictures remembers how much of a pixel was steam. Where a cloud comes out from behind a post or drifts over one, its edge starts anew and doesn't drag the post's old color along. Against the sky there is nothing to drag, so its edge is averaged there and stays soft. The jet doesn't drift with the steam around it, so what shines like fire in line with it is averaged where it is. Nor does a lamp: what is as bright as fire, and several times as bright as everything beside a pixel, is left out of what the cloud looks like there.

**The start.** The exhaust's front needs time to cross the pad: it gets as far as the root of time and flow lets it (Hill and Ouellette, 1999), and no water boils ahead of it. The fire's light also jumps by more than ten times within a few pictures, which would leave dark rings and doubled edges in everything that remembers earlier ones. So light spreading through the steam, and the picture averaged over frames, are first scaled by how much the light has changed since (`steam_kindled` and `kindled`), the picture only where it shows that change, and there it forgets faster.

**The cloud's shaded side.** The coarse grid knows how much light seeps through the cloud, but not its billows. Two short looks toward the light shape them. Each look asks how deep it ends up under the surface and not only whether it hits steam, so the shade turns softly around a billow and leaves no flat patches. Where a billow hides the light, the second look goes along the cloud's surface instead, because what reaches the shade comes past the billows beside it.

**Ultra** draws High's cloud more finely. Its air, its light and its amount of steam are the same. Before the billows are looked up, their places are bent by eddies of 5 m down to 65 cm, which belong to the air and go with it. One more look at the noise adds folds of 9 cm down to 1. Large billows keep a calm face, and the cloud's surface is harder. A third look toward the light, darker creases and brighter crests let each billow stand out. The light grid already knows the shade behind the largest billows, so there the third look adds nothing and the creases less: when both darkened it in full, a column seen from its shaded side went black. Seen from five places, the cloud sends out 92 to 109 percent of High's light. A finer grid for the air was tried and dropped: at 288 × 144 × 168 cells it moved another and smoother cloud and cost 3.4 times as much.

Seen edge on, that hard surface looked cut out with scissors. So Ultra knows where a view ray only grazes the cloud (`grazing`). There the finest billows tear the steam, it fades over a few tenths of a meter, thin shreds hang in the air beside it, and the sky shows through. Only this rim takes short steps and a closer search for where the steam begins: done everywhere, both cost more and made the faces grainy. Averaging over pictures weighs steam by how much it hides. Shreds hide little, so they were averaged with the empty sky beside them and were gone after a few pictures. Before the sky they now weigh far more. With that, one ray in four looks about the same at the rims as every ray does.

**Bounced light** is traced on the processor's own copy of the scene once, for each light source by itself, and kept. A frame only weighs the results by how bright each source is.

**Light units.** Candela, lux and cd/m², in linear Rec. 709. Images hold light times `frame.exposure`, eight times darker than the screen shows it, because a lamp's bulb is a million times brighter than the wall it lights. `within_range` dims what still doesn't fit without changing its color.

**The eye.** The meter takes the mean of the square roots of brightness and follows 65% of a change in stops. Then each part of the view is darkened by three fifths of the stops by which the light around it lies above middle gray, or brightened by 15% of those below. The night hides what that costs: an even gray surface would be drawn darker beside a strong source than far from it, so a scene by day needs a neighborhood that ends at strong edges. While the whole eye still closes, its parts already adapt to what will be left to them. White is lamplight at 3,400 K. With reduced flash on, `passes/reduced_flash.rs` lets no part of the screen grow brighter by more than 0.35 of its white per second, and never past where it settles. A part that has just grown darker comes back nine times more slowly, so a flickering fire keeps the brightness of its darker moments. The interface is drawn over the scene and keeps to rules of its own ([03](03-rendering-and-planets.md), section 8). `Exposure::Fixed` gives a camera instead, for the stills beside the photographs.

## What it costs

The Mac mini (M6, 12 graphics cores), the whole game through one firing, five runs for each setting, 30 December 2026:

| What | Recommended, 2560 × 1440 | Minimum, 1920 × 1080 | Allowed at Minimum |
|---|---|---|---|
| Frames a second, average | 118 | 211 | 20 at least, 30 wanted |
| Slowest 1% of frames | 58 a second | 118 a second | |
| Longest frame | 20 ms | 11 ms | 50 ms |
| Memory | 1.20 GB | 0.88 GB | 10 GB |
| Fire and steam | 5.7 ms | 2.9 ms | 7.0 ms, twice the 3.5 ms row in [03](03-rendering-and-planets.md) |
| Of that, drawing the steam | 3.6 ms | 2.0 ms | |
| Moving its air | 0.9 ms | 0.2 ms | |
| The light in it | 0.6 ms | 0.3 ms | |
| The jet | 0.6 ms | 0.4 ms | |

The seven cameras of the benchmark average 96 (the stand from 34 m) to 157 frames a second (C, the observation point) at Recommended, and 172 to 276 at Minimum. On this Mac the rows overlap. Surfaces are lit while the rays through the steam are still on their way, so most of that light counts as steam: leaving it out made a picture 2.5 ms shorter at Recommended and 1.0 ms at Minimum, and its own row shows 0.2 and 0.1.

The benchmark draws as fast as it can. The cloud's air moves 30 times a second at any rate of pictures, and its light and the reflection follow at most 70 times a second. So at a steady 60 pictures a second each of them carries more of that work. Started from the command line, the benchmark therefore fires a second time and moves the scene on by a sixtieth of a second with every picture, however fast it draws. Its report shows both columns, `Free run` and `Steady 60`. Only the first is judged. At a steady 60 a picture takes 10.7 ms at Recommended, 7.7 of them for fire and steam, and 6.0 and 4.1 at Minimum. The slowest 1% would be 57 a second at Recommended, just short of 60.

X-14 allows 4.0 ms for fire and steam at Recommended on a Windows PC with a card like an RTX 4060. Public tests put such a card at 1.1 to 1.6 times the speed of this Mac. By the same count it would need 3.6 to 5.2 ms, so only a run there can tell. That run waits for The Seat's PC, and until then The Stand has a limit on this Mac ([09](09-risks-and-first-experiments.md)).

The other two settings at 2560 × 1440 and a steady 60, two runs at High and five at Ultra, 30 December 2026, commit 1ac12ea. High's other three rows come from a build made only for measuring (ac9833c, never merged), which draws the same picture in the same time:

| What | High | Ultra |
|---|---|---|
| Time of a picture | 26.3 ms | 22.6 ms |
| Fire and steam | 23.6 ms | 19.8 ms |
| Frames a second beside the cloud | 30 | 25 |
| Slowest 1% of frames | 18 a second | 15 a second |

Ultra is meant for cards two to three times as fast as this Mac. On average it costs less than High although it draws more, because it follows one ray in four. Beside the cloud, where rims fill much of the picture, it costs more. The rims take about 5 of the 22.6 ms. Before it had them, every ray took 37.7 ms a picture instead of 17.7 and showed more grain, not more detail. The longest picture, 116 ms, is the first after a cut, when every ray is followed. Beside the cloud a picture takes about half as long again for part of every half second, while one layer of billows takes over from the other and both are looked up. `--benchmark-ultra` measures it, alone or after `--benchmark-both`. Nothing waits for its result, so its report gives no go-ahead and no part of its picture has a limit. While it was built, 25 ms was the most that fire and steam were allowed on average at a steady 60.

High follows one view ray for every pixel in every picture. Recommended and Minimum follow one ray in 16 pixels, and four times as many while a fire is new. High takes shorter steps through the cloud as well, which finds the thinnest wisps. Within 8 m of the camera the others do so too, or their cloud would have grainy holes there. At full size their cloud is softer than High's. The 24-second take was recorded live at High at 40 frames a second on average and 33 at the lowest, before the cloud's work was spread evenly.

**One ray in four was tried at High too,** on 30 December 2026, and dropped. At 1ac12ea it took 15.1 ms a picture instead of 26.3, and the cloud had less grain. But moving steam lost much of its fine detail. An independent reader compared moving pictures with a still average of the same moment, 4 s into the firing at 1280 × 720 (0968216, the trial, against 4295297). In a patch of steam in the view `hero` it showed 66 percent of the structure 2 to 4 pixels wide, where High shows 89 and Recommended 47. In a patch in `downstream` it was 85, against 93 and 66. A second after the flame starts, when the rays begin to take turns, the cloud also turned soft within five pictures. High would have lost much of what sets it apart from Recommended.

The whole frame, with the time of each pass, comes from the game's own benchmark (`--benchmark`, or `--benchmark-both` for Recommended and then Minimum). `bench/scene/windows/pack.sh` makes a zip that measures both on any Windows PC after a double click, with Vulkan and with Direct3D 12: eight firings in about ten minutes. GitHub's Windows machine makes one too and starts it once: `gh api -X POST repos/XwK-P/HELIOPAUSE/actions/workflows/windows-kit.yml/dispatches -f ref=main`. It takes about an hour, and `windows-kit` stays on the page of the run for 30 days. A computer whose screen is locked, or that is used from afar with nobody connected, shows no window and gives nothing to draw to. There `--no-window` lets the benchmark and a recorded take draw into memory instead. The picture and the work are the same, and only the hand-over to the screen is missing.

## What to know before changing it

- Look at every picture you make: `cargo run --release -p helio-shot -- --out out/a.png --camera A --firing 14 --from -1 --at 8`. Add `--quality minimum --settle 16` for a picture as the game shows it at Minimum, where the rays take 16 pictures to go around. `HELIO_SHADERS=crates/helio-render/shaders` reads shaders from disk, so a change needs no rebuild.
- Thin bright things, such as a bulb or the far jet, are smaller than a pixel. Averaging over frames would lose their light, so the glare is made from the newest frame before averaging.
- Wires strung through open air (`Mesh::wire`) are drawn at least a pixel wide and darker by as much, or they would break into dashes when the camera moves.
- The fire is as large as what it lights is near, so a soft shadow looks its samples up beside the lit point. On a surface they have to stay on that surface (`surface_visibility` in `light.wgsl`), or half of them lie behind it and steel beside the engine shades itself.
- Look at the cloud at full size and in motion, from the camera beside the engine, before you trust a cheaper way to draw it. At half size its grain can't be seen.
- A cloud's edge is averaged over frames only if everything beside it, the sky too, is taken from where the cloud was (`steam_nearby` in `taa.wgsl`).
- The scene has no ambient light, no lens effects, no grain and no vignette (ART-20, ART-21). Anything that glows must be a source in the simulation.
- The jet, its light on the stand and its sound all come from one `Plume`. Nothing is timed by hand.
