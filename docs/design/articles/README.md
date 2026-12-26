# Articles and the Bench

What the player can design, what each choice costs, and what the Bench shows while a design changes. This is the design document that GDD 2.3, 2.5, 7.4 and 14.4 ask for.

The first half is here: the liquid engine and its tanks on a test stand, which is all the first playable stage needs. The other ten families of Era I, wear, teardown and life support follow in a second half. So do the thrust structure and the fins, which share a family with the tank (CAM 2.2) and which no stand needs.

## In one paragraph

A design is a list of values: 22 for an engine, of which 18 can be changed today, and 12 for a tank, of which 10 can. The Bench computes everything else, from thrust to the hours of work, and draws it within 50 milliseconds of each change on a Recommended computer, 80 on a Minimum one. It shows how sure the agency is of every figure, which limit the design is closest to, how long it takes to build and to fire, and what a firing would teach. It never says what to do. The player may build a design that is past its limits, and the firing then fails for a reason that can be read afterward.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 Articles](01-articles.md) | Rules for every family: what may be a parameter, blocks, units, Heritage by subsystem, the Margin Sheet, controls, readings, work | Everyone who writes a family file or the design calculation |
| [02 The Bench](02-the-bench.md) | What is on the Bench, how fast it answers, what it says about a bad design, tests that teach, the Commit to build | Whoever builds or tests the Bench |
| [03 Liquid engine](03-liquid-engine.md) | Every value of the engine with range, default and price, its figures, controls, readings and work, and ten designs to test against | Files, calculation, shapes, tests |
| [04 Tank](04-tank.md) | The same for a tank | The same |
| [05 A firing](05-a-firing.md) | The engine and two tanks on the first stand: the plan, every line of the Margin Sheet with its limit, the ways to break it and the traces they leave, hours and days | Everyone who builds the Stand |
| [06 Checks and open points](06-checks-and-open-points.md) | The checks, the six decision tests, what this document needs from others, sources | Test authors, and the authors of the next design documents |

Cite as "BEN 3.4", which is section 3.4 of document 03. Section numbers are stable. New material gets a new number.

## Where the numbers come from

- **What a design does** is computed by [the simulation](../../simulation/README.md): engines by document 02, shells by 03, failures by 10, bands by 15. Where this document and those disagree on a formula, they win. The tables here use them as [pull request 32](https://github.com/XwK-P/HELIOPAUSE/pull/32) had them on 26 December 2026. Its rules for the mass of walls and pumps are being rebuilt for large engines. When it is merged, the script runs again and the masses in 3.4, 3.5, 3.12 and 5.8 are refreshed. The supplied engine hardly changes.
- **How a design is stored** is [technical design 06, section 7](../../tech/06-content-and-assets.md#7-content-as-text).
- **Ranges, defaults, names, limits shown and hours of work** are set here.
- **Every number that is ours** comes out of [check_engine_and_tank.py](checks/check_engine_and_tank.py), which runs the simulation team's own functions. It is evidence, not game code. Run it again after any change to the tables below.
- The game design document wins over all of this.

"First figure" marks a number we chose without a source, to be changed when the game can be played.
