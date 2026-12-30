# X-08: the same bits on every machine

Replays between players rest on one thing: every computer has to calculate a flight exactly as every other one does, down to the last bit. So does the check that a change of the code altered no result. Experiment X-08 in [document 09](../09-risks-and-first-experiments.md) asked whether real Macs, Windows machines and ARM processors do that. The pass mark was set in advance: one hash everywhere, in every flight.

**It passed on 2026-12-29.** Linux, ARM, a Mac and Windows gave the same 101,613 answers, and the same 37,295 of a throwaway trial of contact. Nothing had to be replaced.

## The machines

All are GitHub's own, and all flew the same commit, `27fb691`, in [run 52565230272](https://github.com/XwK-P/HELIOPAUSE/actions/runs/52565230272). Each built the programs itself with Rust 1.100.1 (LLVM 23.1.5), optimized as for players.

| Name | System | Processor |
|---|---|---|
| linux | Ubuntu 24.04 | AMD EPYC 7763 |
| arm | Ubuntu 24.04 | 64-bit ARM, which doesn't tell its model |
| mac | macOS 15 | Apple M1, as a virtual machine |
| windows | Windows Server 2025 | AMD EPYC, by its numbers a 9V74 |

This project's cloud machine, an Intel Xeon with Linux, flew the same code by hand. It gave the same answers too, built in three ways: as for players, without optimization, and for its own processor's newest instructions.

## What was compared

[`conformance/same-bits`](../../../conformance/same-bits/README.md) flies on each machine and writes every answer to a file, and then compares the files.

| | What | Answers |
|---|---|---|
| The probe | 17 flights: past 120 au in 35 years, a year between the planets, low orbits and transfers, 20 turns of Mercury, close passes, an orbit around the Moon. The hash of the World, the place and the clock at up to 1,279 moments of each | 9,324 |
| The first engine | 3 firings, with the hash every hundredth of a second. Every second each number in the World and in what is shown and heard | 77,323 |
| The sky | Places and axes of 11 bodies on 40 days from 1951 to 2146, and dates | 886 |
| `helio-math` | 32 functions, each on 2 million fixed inputs and 40 edges such as infinities | 14,080 fingerprints and edge values |

A flight's start is written out in numbers. If a machine computed it with its system's own sine, the flights would already begin with different last bits.

**No answer differs.** To not rest on our own comparison alone, we also took the SHA-256 of all these lines of each file. It begins with `a0d497c7f9758b7c` for the four machines and for the cloud machine's three builds.

**The systems' own functions do differ**, on the same inputs: `exp`, `log`, `sin`, `cos`, `tan`, `tanh`, `pow`, `atan2` and `hypot`, all nine that were tried. So the machines aren't alike by themselves. `helio-math` makes them so, and the comparison sees it when they aren't.

## Can the comparison miss a difference?

Before it was used we planted faults in a copy of `helio-math` and let one machine fly with it:

| Planted | Found |
|---|---|
| The last bit of one sine in 2 million | That function and the block of 5,000 inputs that holds it |
| The last bit of 1 root in 65,536 | That function, and one step of one firing, at second 20.73 |
| The last bit of 1 root in 1,024 | That function, 14 of the 17 flights and all 3 firings, each with the first moment that differs. In the flight past 120 au that was day 250 |

The second line says why the functions are compared by themselves: a fault that is rare enough passes nearly every flight. The tests of TST-07 repeat this with a planted bit in a file and in a function, and with files that are cut off, spoiled, old, nearly empty or missing.

## The landing

Flights and firings have no contact with the ground, and contact is the arithmetic we worried about most. [Document 09 of the simulation](../../simulation/09-surface-contact-and-landing.md) has the models for it. [A throwaway program](../../../prototypes/touchdown/README.md) computes with them:

- four landings of the lunar module, a thousandth of a second at a time: legs that crush in stages, pads that stick, sink or slide, on slopes of up to 12° and on three soils (SRF-M2, M3 and M4)
- a rover's wheels on 8 soils and 6 slopes (SRF-M8)
- three dockings, caught by springs and dampers (SRF-M11)

It ran once on each machine. All 37,295 answers agree: 19,244 of the landings, 18,003 of the dockings and 48 of the wheels. After every step of a landing and a docking there is a fingerprint of the state. It is not a tested model of a landing. Its strokes and slides were only looked at.

## Why a few test results still differed on the Mac

When the acceptance tests first ran on the four machines, 21 rows about the game differed a little between them. One was an orbit, ORB-V1a: the Mac was 0.11341948 m from the known answer and the others 0.11341638 m.

That comes from the test and not from the game. The test computed the orbit's start with the system's own sine and cosine. We changed the last bit of one of the six numbers of that start on Linux. Linux then measured 0.11341948156583234 m, the Mac's result to the last digit. The same orbit, started from written numbers, is among the flights above and agrees everywhere. The test now takes the start from `helio-math`.

We haven't traced the other 20. 19 are measurements of sound that differ by 0.0002 or less, and one is a gauge's error at the 13th decimal. None changes whether its row passes. Whoever wants a test to give one number everywhere takes its sines from `helio-math`. Some tests of our own merge rules also came out differently on the Mac and on Windows. They calculate nothing of the game, so they are no part of this question.

## What this doesn't show

- **Code that isn't written yet.** Air, structures, crews and the game's real contact come later. Each brings flights of its own, and from then on they are compared as well.
- **Every input.** Two million of a function's 2⁶⁴ inputs are few. What speaks for the rest is how the functions are made: from sums, products, quotients and roots, which one standard (IEEE 754) fixes to the last bit for all these processors.
- **Every machine.** We had one processor model of each kind. Intel Macs and Windows on ARM weren't tried.
- **Another compiler.** All used one version of Rust, which the project pins. A new one gets the same comparison.
- **What is not a number.** In the results of functions we count it as one value, whatever its bits, because Intel's and ARM's processors write it differently. In a flight none may appear.
- **Pictures and sound.** They are made from the flight and never flow back into it.

## What happens next

The results are recorded in [`baselines/flights.toml`](../../../baselines/README.md). The merge job compares Linux with ARM before a change goes in and refuses one that alters a recorded result, unless its label says so ([document 07](../07-testing-and-build.md), section 3). The nightly job compares all four machines. The files of this run stay on GitHub for 30 days. Its commit was on a branch for practice, which won't be kept. A later commit gives the same hashes unless it changed the core or the compiler, and the check says so if they differ.
