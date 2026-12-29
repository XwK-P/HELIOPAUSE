# X-04: pictures without a graphics card

Agents work on machines that have no graphics card. Experiment X-04 in [document 09](../09-risks-and-first-experiments.md) asked whether they can check their own pictures there: Mesa's software Vulkan driver had to draw the night plume and a patch of terrain in under 12 s a frame at 640 × 360, with identical pixels on two processor models.

**It passed on 2026-12-26.** Six processor models from two makers drew the same pixels. The slowest picture took 8.1 s: the first of the plume's program, for which the driver builds its shaders. The first of the terrain's took up to 1.6 s, and later ones about 1 s or less. With other work beside it, the cloud machine once needed 10.4 s for the slowest. The choice of Bevy stands on this point.

## What was drawn

| | The night plume | The terrain |
|---|---|---|
| Program | The game's own renderer, with its quality for checks (`Quality::CHECK`) | [A throwaway](../../../prototypes/terrain-patch/README.md) with most of the passes that [document 03](../03-rendering-and-planets.md) plans |
| Pictures | 8 moments and cameras of one firing: lamps, first flame, engine, jet, stand, ground, the view from 1 km, last flame | 3 heights over a true-size Earth: 2 m up, middle and high |
| Machines | This project's cloud machine and 48 of GitHub's, in three runs of 16 | The same |
| First picture | 4.3 to 8.1 s | 0.7 to 1.6 s |
| Later pictures | 0.2 to about 1 s | 0.2 to 0.6 s |
| Pixels that differ between machines | None | None |

The time of a picture counts the drawing alone. Before the first one the plume's program also builds the scene and lets two seconds of steam rise, which took about 11 s more on the cloud machine (timed once, without a log).

Every machine had 4 processor cores, Ubuntu 24.04, `mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5 and its LLVM 20.1.2. The settings were `GALLIUM_OVERRIDE_CPU_CAPS=sse4.1` and `MESA_SHADER_CACHE_DISABLE=true`. The programs were built once and copied to all of GitHub's machines. The cloud machine built its own.

| Processor | Machines | Terrain, slowest first and later picture | Plume, slowest first and later picture |
|---|---|---|---|
| AMD EPYC 7763 | 10 | 1.6 s, 0.6 s | 8.1 s, 0.7 s |
| AMD EPYC 9V74 | 16 | 1.3 s, 0.5 s | 6.8 s, 0.6 s |
| AMD EPYC 9V45 | 7 | 1.0 s, 0.4 s | 5.2 s, 0.5 s |
| Intel Xeon Platinum 8370C | 2 | 1.5 s, 0.6 s | 7.6 s, 0.7 s |
| Intel Xeon Platinum 8573C | 5 | 1.4 s, 0.6 s | 7.4 s, 0.7 s |
| Intel Xeon 6975P-C | 8 | 1.1 s, 0.4 s | 5.7 s, 0.5 s |
| The cloud machine, which hides its name. By its numbers it is a Xeon Platinum 8573C too | 1 | 1.4 s, 0.6 s | 8.1 s, 1.0 s, with other work beside it |

[x04-machines.csv](x04-machines.csv) has a line for each machine. The logs are the runs of the workflow X-04 with the numbers in its first column. Every time is the slowest of its kind on that machine, in seconds:

- `terrain_first_s` is the first of three pictures of a height, and `terrain_later_s` the second and third.
- `firing_first_s` is the program's very first picture. `firing_other_first_s` is the first of the eight pictures drawn of each later moment. Only the third run and the cloud machine noted these two. `firing_last_s` is the last of the eight. Those between weren't noted.
- `terrain_pictures` and `firing_pictures` stand for all pictures of a machine: the first 8 digits of the SHA-256 of the codes that stand beside the file names at the end of its log, in the order of the names and with a space between them.

**The three runs differ from each other in these ways,** so pictures are compared within a run:

- In the first, the terrain was drawn without the settings by mistake. All machines agreed then too, but on other pixels than with them. So the settings are part of what an approved picture belongs to.
- In the first two, 81 of 100 pixels below the horizon showed no ground in the view from 2 m up: a mistake of the prototype threw the nearest tiles away. The review of this experiment found it. The third run has them, up to 250 tiles in a view.
- Before the third, the game's renderer had changed, and all eight of its pictures with it.

GitHub's machines are chosen by chance, so nobody can order a model. These are the ones that three runs of 16 happened to get.

The program that draws the plume is `conformance/views`. It comes with the checks TST-08 and TST-09, in a change of its own.

## What made the pixels differ at first

Pinned as [document 07](../07-testing-and-build.md) asked then, an emulated processor drew the plume with 1 of 100 pixels off by 1 of 255 from the real cloud machine. An emulated Intel Nehalem and an emulated AMD EPYC agreed with each other, because the emulator (QEMU) computes for both in the same way. The cause was one instruction. When a picture's format encodes for the screen by itself (`Rgba8UnormSrgb`), Mesa's driver takes roots with `rsqrtps`, the processor's quick guess at 1 over a root. Its makers only promise how far off the guess may be, so it can differ from one processor to the next. Mesa's setting for the instruction level doesn't change that. We never drew such a format on two real processors: from then on all pictures were drawn without it, and they agree.

**The rule for every picture that a check compares:** draw into a format that stores light as it is, such as `Rgba16Float` or `Rgba8Unorm`, and encode for the screen in our own code. Pictures for people can keep the quick format.

Two things that looked likely turned out harmless when tried by hand on the cloud machine. The driver asks LLVM to build for the processor it finds, and four different names gave the same pictures. The C library picks faster versions of its single-precision functions on newer processors, and they gave the same results in every bit. Its double-precision ones don't, so the game's own `helio-math` still has its place. Neither these trials nor the emulated ones left a record beyond this section.

## What this doesn't show

- **Much room for the first picture.** 8 to 10 s of 12 is close. A renderer with many more shaders would need them built before the first picture is timed, or a longer limit for that one.
- **Bevy's own passes.** Neither program uses them. Document 03 then took shadows, air, exposure, glow and anti-aliasing from Bevy, and only our own versions were drawn here. Since 29 December exposure, glare and anti-aliasing are ours there too.
- **The real planet.** The terrain is made up and simpler than the real one will be. It has no sea and no finer tiles under a vehicle's wheels.
- **Speed on a graphics card.** That is X-03 and X-14.
- **Another driver.** A new Mesa or LLVM may draw differently, and then every approved picture is drawn and looked at again.
- **ARM processors.** They have other instructions, so approved pictures belong to 64-bit Intel and AMD machines.
