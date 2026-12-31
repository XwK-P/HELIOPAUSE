# Articles and the Bench

What the player can design, what each choice costs, and what the Bench shows while a design changes. This is the design document that GDD 2.3, 2.5, 7.4 and 14.4 ask for.

It has two halves. Documents 01 to 06 are the liquid engine and its tanks on a test stand, which is all the first playable stage needs. Documents 07 to 10 are what makes them a rocket, a capsule and a probe: the hull with its fins, the other ten families of Era I, how parts are joined, wear, teardown and life support.

## In one paragraph

A design is a list of values: 22 for an engine, of which 18 can be changed today, and 12 for a tank, of which 10 can. The Bench computes everything else, from thrust to the hours of work, and draws it within 50 milliseconds of each change on a Recommended computer, 80 on a Minimum one. It shows how sure the agency is of every figure, which limit the design is closest to, how long it takes to build and to fire, and what a firing would teach. A rocket is a list of such parts and of the points where they meet, and has one Margin Sheet for the whole. It never says what to do. The player may build a design that is past its limits, and the firing then fails for a reason that can be read afterward.

## Reading order

| Document | What it settles | Who needs it |
|---|---|---|
| [01 Articles](01-articles.md) | Rules for every family: what may be a parameter, blocks, units, Heritage by subsystem, the Margin Sheet, controls, readings, work | Everyone who writes a family file or the design calculation |
| [02 The Bench](02-the-bench.md) | What is on the Bench, how fast it answers, what it says about a bad design, tests that teach, the Commit to build | Whoever builds or tests the Bench |
| [03 Liquid engine](03-liquid-engine.md) | Every value of the engine with range, default and price, its figures, controls, readings and work, and twelve designs to test against | Files, calculation, shapes, tests |
| [04 Tank](04-tank.md) | The same for a tank | The same |
| [05 A firing](05-a-firing.md) | The engine and two tanks on the first stand: the plan, every line of the Margin Sheet with its limit, the ways to break it and the traces they leave, hours and days | Everyone who builds the Stand |
| [06 Checks and open points](06-checks-and-open-points.md) | The checks, the six decision tests, what this document needs from others, sources | Test authors, and the authors of the next design documents |
| [07 Vehicles](07-vehicles.md) | The fourteen kinds of part, what is the same for all of them, how they are joined, what a vehicle gives its parts, its sheet, and the reference vehicles: a sounding rocket, the first crewed rocket and a probe | Everyone who works on a part that flies. Read it before 08 and 09 |
| [08 Rocket families](08-rocket-families.md) | Hull and fins, guidance, parachutes, joints, fairing, jets, solid motor: every value with range, default and price, figures, controls, lines and work | Files, calculation, shapes, tests |
| [09 Spacecraft families](09-spacecraft-families.md) | The same for power, radio, bus, capsule and instruments | The same |
| [10 Wear, teardown and life support](10-wear-teardown-life-support.md) | What wears and what counts it, taking a unit apart, overhaul, a crew's clocks and when they are heard | Failures, the Record, the Workforce, the cockpit |

Cite as "BEN 3.4", which is section 3.4 of document 03. Section numbers are stable. New material gets a new number.

## Where the numbers come from

- **What a design does** is computed by [the simulation](../../simulation/README.md): engines by document 02, shells by 03, failures by 10, bands by 15. Where this document and those disagree on a formula, they win. The tables here use them as [pull request 32](https://github.com/XwK-P/HELIOPAUSE/pull/32) left them on 27 December 2026.
- **How a design is stored** is [technical design 06, section 7](../../tech/06-content-and-assets.md#7-content-as-text).
- **Ranges, defaults, names, limits shown and hours of work** are set here.
- **Every number that is ours** comes out of [check_engine_and_tank.py](checks/check_engine_and_tank.py), which runs the simulation team's own functions. It is evidence, not game code. Run it again after any change to the tables below. The second half has its own, [check_families.py](checks/check_families.py), which builds whole rockets from the functions of the first and flies them with those of the simulation team.
- The game design document wins over all of this.

"First figure" marks a number we chose without a source, to be changed when the game can be played.
