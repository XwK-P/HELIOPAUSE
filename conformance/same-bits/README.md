# The same bits on every machine

Our flights must come out alike on every computer, down to the last bit (TST-07, [document 07](../../docs/tech/07-testing-and-build.md), section 3). This package finds out whether they do. One part flies them on the machine it runs on and writes every answer to a file, a sheet. The other reads the sheets of several machines and names each answer that isn't the same on all of them.

```
cargo run --release --package conformance-same-bits -- fly same-bits.txt
cargo run --release --package conformance-same-bits -- compare handed
SAME_BITS="$PWD/handed" SAME_BITS_COMMIT="$(git rev-parse HEAD)" cargo xtask conform TST-07
```

Flying takes about 10 seconds once it is built. For the comparison each sheet lies in a folder of its own, which names the machine: `handed/same-bits-linux/same-bits.txt`, `same-bits-arm`, `same-bits-mac` and `same-bits-windows`. A folder may say more, as in `same-bits-linux-debug`.

## What is flown

- **The probe**, through `helio drive`: past 120 au in 35 years, a year between the planets, low orbits, transfer orbits, 20 turns of Mercury, six passes of planets and the Moon, and an orbit around the Moon. The scenarios are in `flights/`. Every few minutes or days of a flight the sheet has the hash of the World, the place and the clock, and at its end the events and what its `helio run` command prints.
- **The first engine**, through `helio-core`: three firings with the hash after every hundredth of a second, and every second each number in the World and in what is shown and heard of it.
- **The shapes** of docs/tech/06 (CON-01): what `helio-shape` makes of a fixed list of parts, their mass and every level of their triangles, and of the first engine and tanks out of `packs/base`. The list is `src/prints.rs` of [`stand-console`](../stand-console). What a machine can't build is an answer too. TST-07 counts one that differs like any other, and the row of CON-01 also wants everything built.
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
- Sheets that don't name their commit, or that were flown with changes that no commit has, are none either.
- The check TST-07 also wants to know whose sheets it has. Linux and ARM must be there, and those that `SAME_BITS_OF` names besides them, as in `SAME_BITS_OF="mac windows"`. If one is missing or there twice, there is no result: a machine always agrees with itself.
- `SAME_BITS_COMMIT` names the commit that all of them must have flown. Without it, sheets of an old one pass as well. The line that the check always prints says which it was.
- It counts the flights and functions too, so sheets with little in them don't pass. The merge job compares with the program and the register of `main`. So whoever takes one away lowers that row of the register in a change before it, and a sheet of a new form needs a change before it that can read both.
- `helio` may refuse only one thing, and only after an impact: to say where the craft is. A sheet with any other refusal is no sheet, and `fly` doesn't write one. Machines that all refuse a question agree, and nothing was calculated.
- The comparison takes the names of the flights from the sheets and knows none itself. So a change can add a flight.
- Sheets of other machines are only data. They have a largest size, and one with a control sign, `::` or `##[` is refused, because GitHub's machines obey a printed line with these. Of what a sheet or its folder says, only a short piece is shown.

Without `SAME_BITS` the check says that this machine alone can't measure it, and the tests only try the comparison itself: differences of one bit are planted in a sheet and in a function, and sheets that are spoiled, missing, old or nearly empty are handed over.

## Recorded hashes

[`baselines/flights.toml`](../../baselines/README.md) has what the machines agreed on. If a hash isn't as recorded, TST-07 says so and passes all the same: how many, and the first five by name. The merge job is stricter (`settle`): it refuses a change that alters a recorded result, unless its pull request has the label "alters results", and then records the new one. New flights it records without a label, if the change touches this package, because they can come from nowhere else. `record` does it by hand and wants the sheets of all four machines.

Four things need the label though nobody would think of it:

- **A new or renamed field** of the World or of what is shown. The sheets of the firings hold every number by its name.
- **Another question about the sky, a firing or a function.** Only the probe's flights record what was asked (`content`).
- **A family file of `packs/base` that gives an engine or a tank another shape.** The shapes record what was asked only for the parts that no file describes.
- **The first change after one to `fingerprint` or `of`,** which make the recorded hashes. The merge job judges a change with the program of `main`, so such a change goes in as if nothing had happened, and the next one finds nothing as recorded. Follow it at once with a small change outside `docs/` that has the label.

## Adding a flight

Put its scenario into `flights/`, with its start in numbers and a `[[check]]`, and a line into the table in `src/flights.rs`. Its name has at most 80 letters, digits, spaces and the signs `,`, `:`, `_` and `-`, because it is recorded. A new function of `helio-math` gets a line in `src/maths.rs`. Until then every sheet names it as one that nobody tries, if it stands in the `lib.rs` of `helio-math`. Nobody looks for new ones in its other files.
