# X-04: pictures without a graphics card

Agents work on machines that have no graphics card. Experiment X-04 in [document 09](../09-risks-and-first-experiments.md) asked whether they can check their own pictures there: Mesa's software Vulkan driver had to draw the night plume and a patch of terrain in under 12 s a frame at 640 × 360, with identical pixels on two processor models.

**It passed on 2026-12-26.** Seven processor models from two makers drew the same pixels, and the slowest picture took 1.5 s. The choice of Bevy stands on this point.

## What was drawn

| | The night plume | The terrain |
|---|---|---|
| Program | The game's own renderer, with its quality for checks (`Quality::CHECK`) | [A throwaway](../../../prototypes/terrain-patch/README.md) with the passes that [document 03](../03-rendering-and-planets.md) plans |
| Pictures | 8 moments and cameras of one firing: lamps, first flame, engine, jet, stand, ground, the view from 1 km, last flame | 3 heights over a true-size Earth: 2 m up, middle and high |
| Machines | This project's cloud machine and 16 of GitHub's, twice | The same, with the pinned settings once |
| Time for one picture | 0.15 to 1.1 s | First picture 0.7 to 1.5 s, because the driver builds its shaders. After that 0.2 to 0.6 s |
| Pixels that differ | None | None |

Every machine had 4 processor cores, Ubuntu 24.04, `mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5 and its LLVM 20.1.2. The settings were `GALLIUM_OVERRIDE_CPU_CAPS=sse4.1` and `MESA_SHADER_CACHE_DISABLE=true`. The program was built once and copied to all of GitHub's machines. The cloud machine built its own.

| Processor | Machines | Slowest terrain | Slowest plume |
|---|---|---|---|
| AMD EPYC 7763 | 7 | 1.4 s | 0.6 s |
| AMD EPYC 9V74 | 11 | 1.2 s | 0.6 s |
| AMD EPYC 9V45 | 5 | 1.0 s | 0.4 s |
| Intel Xeon Platinum 8370C | 1 | 1.4 s | 0.7 s |
| Intel Xeon Platinum 8573C | 3 | 1.3 s | 0.6 s |
| Intel Xeon 6975P-C | 5 | 1.0 s | 0.5 s |
| Intel Xeon at 2.1 GHz, model 207, of the cloud machine | 1 | 1.5 s | 1.1 s, two copies side by side |

In the first run the terrain was drawn without the settings by mistake. All 17 machines agreed then too, but on other pixels than with them, so the settings are part of what an approved picture belongs to.

GitHub's machines are chosen by chance, so nobody can order a model. These are the ones that two runs of 16 happened to get.

## What made the pixels differ at first

Pinned as [document 07](../07-testing-and-build.md) asks, an emulated Intel Nehalem and an emulated AMD EPYC drew the plume with 1 of 100 pixels off by 1 of 255. The cause was one instruction. When a picture's format encodes for the screen by itself (`Rgba8UnormSrgb`), Mesa's driver takes roots with `rsqrtps`, the processor's quick guess at 1 over a root, and every maker guesses differently. Mesa's setting for the instruction level doesn't change that.

**The rule for every picture that a check compares:** draw into a format that stores light as it is, such as `Rgba16Float` or `Rgba8Unorm`, and encode for the screen in our own code. Pictures for people can keep the quick format.

Two things that looked likely turned out harmless. The driver asks LLVM to build for the processor it finds, and four different names gave the same pictures. The C library picks faster versions of its single-precision functions on newer processors, and they gave the same results in every bit. Its double-precision ones don't, so the game's own `helio-math` still has its place.

## What this doesn't show

- **Speed on a graphics card.** That is X-03 and X-14.
- **The real planet.** The terrain here is made up and simpler than the real one will be. It leaves room: 12 s is eight times the slowest picture.
- **Another driver.** A new Mesa or LLVM may draw differently, and then every approved picture is drawn and looked at again.
- **ARM processors.** They have other instructions, so approved pictures belong to 64-bit Intel and AMD machines.
