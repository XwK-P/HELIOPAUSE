# The same bits on every machine

Our flights must come out alike on every computer, down to the last bit (TST-07, [document 07](../../docs/tech/07-testing-and-build.md), section 3). This package finds out whether they do. One part flies them on the machine it runs on and writes every answer to a file, a sheet. The other reads the sheets of several machines and names each answer that isn't the same on all of them.

```
cargo run --release --package conformance-same-bits -- fly same-bits.txt
cargo run --release --package conformance-same-bits -- compare handed
SAME_BITS="$PWD/handed" cargo xtask conform TST-07
```

Flying takes about 10 seconds once it is built. For the comparison each sheet lies in a folder of its own, which names the machine: `handed/same-bits-linux/same-bits.txt`, `same-bits-arm`, `same-bits-mac` and `same-bits-windows`. A folder may say more, as in `same-bits-linux-debug`.

## What is flown

- **The probe**, through `helio drive`: past 120 au in 35 years, a year between the planets, low orbits, transfer orbits, 20 turns of Mercury, six passes of planets and the Moon, and an orbit around the Moon. The scenarios are in `flights/`. Every few minutes or days of a flight the sheet has the hash of the World, the place and the clock, and at its end the events and what its `helio run` command prints.
- **The first engine**, through `helio-core`: three firings with the hash after every hundredth of a second, and every second each number in the World and in what is shown and heard of it.
- **The sky**: places and axes of 11 bodies on 40 days from 1951 to 2146, and some dates as numbers.
- **Every function of `helio-math`** on 2 million fixed inputs, with one fingerprint for each 5,000 of them, and at 40 edges such as infinities and the smallest numbers. Half of the inputs are any 64 bits, and half lie in the function's usual range. The flights reach only some of these.

Every start is written out in numbers. A start computed with the system's own sine differs between machines, and then the flights would compare mathematics libraries and not our core.

**The system's own functions** are in the sheet too, on the same inputs. They count for nothing. They show that machines do differ, and that the comparison sees it.

**What is not a number** counts as one value in the results of functions, whatever its bits. Intel's processors set the sign of a new one and ARM's don't, and no rule says which is right. In a flight none may appear at all.

## What the comparison says

For each flight that differs it names the first moment, what differs there and who said what:

```
differs: past 120 au, first at day 250 (moment 27 of 1281), in 2508 of its 3840 answers
  day 250, place
    linux, arm, windows: … "r":[-1567151548003.0535,-590743240270.78,145768572504.15387],"v":[…]}
    mac: … "r":[-1567151548003.0535,-590743240270.78,145768572504.15384],"v":[…]}
```

`compare-all` prints every answer that differs. If a function does, `values sin 37` prints the inputs and results of block 37 on any machine, bit for bit, and `diff` of two of them names the input.

- An answer that only some machines gave differs.
- Fewer than two sheets, a sheet that can't be read or was cut off, and sheets of different commits are no result.
- The check TST-07 also wants to know whose sheets it has. Linux and ARM must be there, and those that `SAME_BITS_OF` names besides them, as in `SAME_BITS_OF="mac windows"`. If one is missing or there twice, there is no result either: a machine always agrees with itself.
- The comparison takes the names of the flights from the sheets and knows none itself. So a change can add a flight.
- Sheets of other machines are only data. They have a largest size, and one with a control sign, `::` or `##[` is refused, because GitHub's machines obey a printed line with these.

Without `SAME_BITS` the check says that this machine alone can't measure it, and the tests only try the comparison itself: differences of one bit are planted in a sheet and in a function, and spoiled sheets are handed over.

## Recorded hashes

[`baselines/flights.toml`](../../baselines/README.md) has what all machines agreed on. A hash that isn't as recorded is shown and stops nothing.

## Adding a flight

Put its scenario into `flights/`, with its start in numbers and a `[[check]]`, and a line into the table in `src/flights.rs`. A new function of `helio-math` gets a line in `src/maths.rs`. Until then every sheet names it as one that nobody tries.
