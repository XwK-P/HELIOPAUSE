# The register of checks

Every check the project promises to pass is listed here, with the number that decides it. Tests only measure. `cargo xtask` compares what they measured with this register, so a limit can't be moved inside a test, and moving it here shows. [Test design, section 1](../../docs/tech/07-testing-and-build.md#1-checks-come-from-outside-the-code) says why.

This folder is protected. A change to it may carry documents (`docs/`) and `Cargo.lock`, and nothing else. `cargo xtask guard` refuses the rest.

## What is in the folder

| File | What | Who writes it |
|---|---|---|
| `ids.toml` | Every check id the documents define, with a fingerprint of its words and its limit as written | `cargo xtask register --write` |
| `simulation.toml` | A row for every validation case whose table has the full form (below) | The same command. Only the state and the error are kept from before |
| `<package>/*.toml` | Rows for checks that have a test | The test author of that package |
| `src/` | The code that reads rows, judges a value, and that tests call to report one | The technical director |

An id is three capitals, a hyphen, perhaps V or T, and a number. A part of a check adds one or two small letters, a capital or both, as in `ORB-V9a` and `ADV-V4eC`. A table may shorten what follows the first: `ORB-V2a, b`, `PRP-V3, V4`, `SWX-V9a–d` or `ADV-V4fC, N, O`. Elsewhere a whole id stands for its parts, so a text or a line in the list of loosened checks may name `ORB-V9` or `ADV-V4f`. A row of the register names one id in full. Ids with another letter, such as `STR-M2` for a model, are no checks. An id that is only in `ids.toml` is a target nobody has written a test for yet.

## A row

```toml
[[check]]
id       = "TST-09"                             # as in the document
quantity = "worst window, 4 × 4 pixels blacked out"  # what the test measured; one row for each quantity
at_least = 0.01                                 # the limit
unit     = "FLIP"                               # "" for a pure number
source   = "docs/tech/07, section 5"            # where the limit comes from
venue    = "software graphics"
state    = "target"
note     = "The limit for a window in section 5."  # needed here, because the check's own words don't hold 0.01
```

**The limit** is one of these. A value that is not a number never passes.

| Keys | Passes when the value is |
|---|---|
| `expected` and `within` | at most `within` away, in the row's unit. `within = 0` means equal |
| `expected` and `within_percent` | at most that share of `expected` away |
| `expected` and `within_factor` | between `expected` divided by the factor and `expected` times it |
| `at_least`, `at_most`, or both | not below, not above |

**Every number in a limit must stand in the words of the check** in its document. If its table has a column for the tolerance, `within`, `within_percent` and `within_factor` must stand in there. That is a column whose name holds `tolerance`, `allowed`, `limit`, `permitted`, `largest error` or `maximum error`. A condition of the test, such as the load it runs under, never stands in such a column, because a smaller number there counts as stricter. A number with a percent sign counts for `within_percent`, and for `within` only if the row's unit is %. One without counts for `within` and `within_factor`. If a number can't stand there, because the document says "never" and the test counts to zero, a `note` says how it follows from the words.

**The venue** is where it runs: `design script`, `component test`, `headless mission`, `software graphics`, `graphics card` or `several machines`. The first is evidence made before there was code, and no test may report such a row. The last compares what several machines found, so one machine alone can't measure it: each of them writes a file first, and the test reads those files. When a test takes the script's place, the row gets the venue where the test runs, and may start again as a target, whatever its state was. A miss can keep its `error` then, and in `simulation.toml` it does. The state of a design script's row repeats what the document says, and no test confirms it.

**The state**

| State | Meaning | Blocks a merge |
|---|---|---|
| `target` | May still fail. With an `error` it is known to miss its limit by that much (below) | No |
| `passing` | Has passed once | If it fails, or if nothing measures it any more |
| `miss` | Misses its limit, and `error` holds the true distance from it that the document states | If the distance grows |

**The `error` of a miss** is the whole distance from what is wanted, not from the limit, and without a sign. It must stand in the document, in any column, and for a generated row somewhere in its table. What the test measures is rounded to as many decimals as the error has, so a document that says 6.9% holds the miss at 6.9 and one that says 7% lets it grow to 7.4, and `error = 7.0` holds it at 7.0. Write as many as should hold. Where rounding could hide more than a tenth of the error, it needs one digit more: 4.0 and not 4, 0.10 and not 0.1. An error of 0 is no miss. Fewer decimals are a step back if they let more pass, as when 7.04 becomes 7.

| Limit | `error` is |
|---|---|
| `within` | The distance from `expected`, in the row's unit |
| `within_percent` | The same in percent of `expected`, and the document has it with its percent sign |
| `within_factor` | How many times too large or too small, or the share itself: 5.0 and 0.20 are the same |
| `at_least`, `at_most` | How far past the limit, in the row's unit |

**A target may have an `error` too,** by the same rules. That is for a test which is written before the code that it measures, when the document already says how far off that will be. The first measurement then tells a known miss from a new mistake:

| What the test measures | `cargo xtask conform` says | The merge job sets the row to |
|---|---|---|
| Within the limit | `pass` | `passing`, and the `error` goes |
| Outside of it, and no farther than the `error` | `first miss`, "a miss of 6.9%, as the document states" | `miss` |
| Farther | `not yet`, "a miss of 8.1%, and the document states 6.9%" | Nothing. It blocks nothing either |

Of a row that is a `miss` already, `conform` says the same behind the word `miss`. If that is farther than the `error`, it fails, and the line begins with `FAIL`. When such a row passes, its `error` goes too.

**`evidence_for`** lists the models a case is evidence for, such as `["STR-M2"]`. **`tuned_for`** lists the models with a number that was chosen after seeing this case. No model may be in both, because a case can't test the number it was used to pick. `cargo xtask tuned` checks it, and also reads the numbers themselves: a comment in `crates/` or `packs/` that calls one Tuned says `Tuned to STR-V9 for STR-M2` or `Tuned by judgment`. In a comment that names a case, "tuned" counts in any capitals.

## Reporting from a test

Each folder beside this one is a test crate, named `conformance-<folder>`.

If its tests need a library that the project doesn't use yet, a change of its own comes first: the exact version in the root `Cargo.toml`, which can't travel with a test, and a line in `docs/decisions/README.md`. The test crate then says `workspace = true`, so the library can be upgraded later without touching a protected path.

After adding the crate, run `cargo check` and commit `Cargo.lock`. Until it fits, `cargo xtask` stops.

A test is often written before the code it calls. A function that doesn't exist yet would stop every acceptance test from building, so it comes first, in a change of code, with its signature and `todo!()` as its body. Or the test holds such a stand-in until then. A test that panics is no failure while its row is a target.

If a function that a test uses gets a new name, that takes three changes, because a test never travels with code: the new name beside the old one, then the tests, then the old name goes. The guard judges everything a branch changed since it left `main`, so a commit of its own is not enough.

```rust
#[test]
fn coast_returns_to_its_start() {
    let error = /* fly it and measure */;
    conformance_register::report("ORB-V1a", "position error in a low orbit after 1 day", error);
}
```

`cargo xtask limits` reads the code of these tests and refuses:

- an id that is not in the register, or is not written out in the call, and a quantity written out there that has no row, in `report` and in `not_here`
- a value written out in the call, such as `report("ORB-V1a", "...", 0.0)`, or under a name that stands for nothing else
- `assert!` and its relatives, and `#[ignore]`
- a row with the venue `software graphics`, `graphics card` or `several machines` that is `passing` or a `miss` and that no test reports any more. Rows of a `component test` or a `headless mission` are missed when the tests run
- the keys `within`, `within_percent`, `within_factor`, `at_least`, `at_most`, `tolerance` and `limit` in a TOML file of a test
- a macro that reports, asserts or compares in a form that can't be read, such as one the test defines itself
- a script in another language. Tests are written in Rust, so that a limit in one can be found
- a row with the venue `design script` that a test reports
- a test crate that isn't named after its folder
- what can judge a value or hide a bad one:
  - comparing sizes: `<`, `>`, `<=`, `>=`, `contains` on a range, a range as a pattern, a test of a sign, or a call such as `a.lt(&b)`, `a.partial_cmp(&b)` or `a.is_positive()`
  - comparing with a decimal number
  - `clamp`, `max_by` and its relatives, and `min` or `max` of two values, also handed on as a function, because they pass over a value that is not a number: the largest of NaN and 1 is 1. `conformance_register::largest` and `smallest` of a list don't. They give NaN, which never passes, if the list is empty or holds a NaN or an infinite value
  - a number in the place of one nobody measured, as in `unwrap_or(0.0)`, `or(Some(0.0))` or `unwrap_or_default()`. `unwrap_or(f64::NAN)` is fine, `f64::INFINITY` isn't
  - leaving out runs that failed: `flatten`, or a question such as `ok()`, `is_ok()`, `is_some()`, `is_finite()` or `is_nan()` inside `filter`, `filter_map`, `flat_map`, `retain`, `partition`, `take_while`, `skip_while` or `map_while`. A run that failed gives `f64::NAN`
  - rounding

A number with a name counts as a number. If something in the last group only steers the test, or handles whole numbers or text that nobody judges, write `// not a limit:` and the reason on the same line or the line above. Sorting with `total_cmp` is fine, but one that is not a number can end up at either end of the list and be cut off there. The command can't find every way to hide a bad value, so a reviewer looks for these too:

- `if let Some(x) = measured { x } else { 0.0 }`, and a loop that starts at `0.0` and may never run
- `if let Ok(x) = run(seed) { all.push(x) }` and `flat_map(run)`, which leave out the runs that failed
- `measured as i32`, which makes 0 of what is not a number

Report each quantity once in a run, such as the largest of a list and not every value of it. A folder in `tests/` needs a `main.rs` that names its files, or Cargo never builds them. A test that can't finish may panic. Its rows then count as not measured, which fails for those that are `passing` or a `miss`, and `cargo xtask conform` prints what the test said.

A test that reports nothing counts too. If one fails in a package that has met all its rows, `cargo xtask conform` fails and names it. Beside a row that is missed it can't tell the two apart, because a test that misses its row may panic as well. A package in which no test reports is tested with our own code, by `cargo xtask verify`.

Only for the venues `software graphics`, `graphics card` and `several machines` may a test say that this machine can't measure: `conformance_register::not_here("REN-10", "worst pixel", "no graphics driver")`, once it has looked for a driver and found none. One that compares several machines says it when nobody handed it their files. Once it has any, it says how many machines it expects, and reports `f64::NAN` if one of them is missing or two files are of the same machine: a machine always agrees with itself. A test that ends with neither has failed, on every machine. For a row with another venue `cargo xtask limits` refuses the call. Of the tests of our own rules, `conformance/rules-planting/src/odd.rs` lists the cases whose file names a Mac or Windows can't hold: those alone are left out there, never on Linux, and `cargo xtask conform` prints how many and why.

## Running

```
cargo xtask conform                 run every test here and judge what it reported
cargo xtask conform ORB-V1a TST-12  only these
cargo xtask conform --quick         only the packages of tests that `verify` runs too
cargo xtask conform --slow          only those that say they are slow
cargo xtask conform --slow=2/3      the second of three parts of these
cargo xtask conform --settle        also set the states that were earned now
```

`cargo xtask verify` runs them too, all but the slow ones. A package of tests that takes minutes says so in its `Cargo.toml`, the whole package or nothing:

```toml
[package.metadata.conformance]
slow = true
```

`verify` and `conform --quick` name it, and its rows count as `not here`. If a slow and a quick package share an id, and one of them computes the quantity it reports, a row that only one of the two names in full belongs to that one, and a row that neither does belongs to the one that computes. The merge job runs the slow ones too, for every change that isn't only documents, on three machines side by side. `--slow=2/3` deals the slow packages out one by one in the order of their names and takes the second and every third after it. So a new one falls to a part by itself. A part with none says so, writes an empty list of results and passes, and a part that can't be, such as `4/3`, is refused. A run is as long as its longest part, so a test of more than about 7 minutes belongs in a package of its own, or in several. Making a package slow that wasn't loosens a check for whoever reads only `verify`.

Without `--settle` it also writes `out/conformance/results.json`: a list with one entry for each row it judged, and with `--slow` only for the rows of the slow packages that ran, such as

```json
{ "id": "ORB-V1a", "quantity": "position error in a low orbit after 1 day", "verdict": "first pass", "values": [0.0002] }
```

The verdict is `holds`, `first pass` for a target or a miss that is now within its limit, `first miss` for a target that is as far off as its `error` says, `not yet` for any other target or miss that isn't within its limit, also for a target that nothing measured, `not here` for a row that this machine can't measure or `verify` left out, or `broken`. `values` holds what the test reported, with `null` for what isn't a number. An entry may hold more than that.

`cargo xtask settle <file> ...` takes such files of several machines and sets a row to `passing` if one says `first pass` and none says `not yet` or `broken`. A target with an `error` it sets to `miss` under the same condition if one says `first miss`, also if another says `first pass`. It leaves the row of a design script alone, because no test confirms it. It sets nothing and fails if a file can't be read, or if a row that is `passing` or a `miss` is `not here` in every file that has it, for then nothing measures it any more. Only a row for a graphics card may be, until there is a machine with one. That is how the merge job does it. A change that only settles states goes in by itself, with the technical director's word.

## Changing a check

`cargo xtask register` compares this folder with the documents, and with the commit of `main` that the change grew from. While you merge `main`, it and the guard judge your files as they will after the commit of the merge. Like every check, they read the copy of the repository in which you started `cargo`, also if two copies share a build. The program itself then comes from the copy that built it last, so while two copies differ in `xtask/`, give each a target folder of its own. It fails when:

- two documents define the same id, or a table that seems to define one can't be read. A table defines checks when its first column is named `ID`, `Case`, `Check`, `Check ID`, `Test` or `Target`, unless it stands in a block of code or in a comment (`<!--`), where no reader sees it. In such a table a cell that was meant to be an id and isn't, such as `ORB-V3-1` or `ORB V3`, fails too, and so does any name in a table where other rows have ids. An empty cell goes on with the row above it, a check or not, and fails with none above, and an id with another letter, such as `FLR-F1`, may stand there. Under another name, an id with V, T or a number that starts with 0, such as `ORB-V3` or `ART-01`, has to be defined elsewhere
- a document defines an id that is not here, or its words or limit changed there and not here. `cargo xtask register --write` brings the two together, in the same change
- a row names an id that nobody defines, or code or a document names one of a known subject, such as `ORB-V`. Only the list of loosened checks may name one that is gone, and the design scripts under `docs/`, which number their own steps, are not searched
- a number changed in the words of a check, and a row that holds it in its limit stayed as it was. For a row with a `note`, any number counts. If several rows hold it, as many of them have to follow. Correct the row, or say in its note how it follows from the new words. Of the other rows of such a check the command prints a note
- the tolerance in a table changed to a number that no row of the check has, or to another unit, and the check has a row with a tolerance that stayed as it was. If that row is about another tolerance in the same cell, its note says which
- a row or an id disappears, or a check has fewer rows in its tables; a row of this folder whose quantity only got other words, with the same numbers, is still the same one; a row's expected value, unit or venue changes, its limit gets looser, its state goes backward, its `error` grows or is taken away before it passes, or `tuned_for` loses a model. A design script may give way to a test, also in a row that gets other words, but its `error` may not grow then either
- the tolerance in a table reads differently, unless it is a single number that became smaller in the same unit, it got the unit that its row already named after a comma, as in `Speed, m/s`, or in a cell with a number and its unit, such as `7 m`, as when a table gets the column `Unit`, or it stood in the other words before, as in "at most 5 ms", and moved into a column of its own. In a column that may hold the expected value too, such as `Expected (tolerance)`, a smaller number counts as well. In one such as `Error (limit)`, with the word in brackets, the tolerance is what stands in the last brackets and after them, and the error before them doesn't count. Under `Allowed error` the whole cell is the tolerance
  Rows of one check that get other words in the same change are matched by the numbers beside the tolerance, then by the words they kept, then by their order. The message names both rows, so if it compares the wrong two, reword them in one change and move them in another
- the unit of a row in the column `Unit` changes, or the other words of a check hold different numbers than before. A new row of a check counts as such a change if it holds a number, also in its tolerance. Numbers written as words count, up to twelve and except "one"

In the last two, bold and other Markdown, ids, where links lead, source numbers such as [17] (so write a range as 5 to 10 and not as [5, 10]), numbers that name what they link to, such as [08](../../docs/tech/08-platforms-and-performance.md), and the columns `Source`, `Source of the pass value`, `Document`, `Where`, `Venue`, `Where it runs`, `Runs on`, `Evidence for` and `Tuned` don't count, nor do columns that say how it went: `Computed`, `Result`, `Status` and `Error`, with a unit after them or not, such as `Computed, kg`. Columns with other words in their names, such as `Result must be`, do count. Neither does an expected value that a row of the register holds before and after, because the row says whether it moved

The last three pass when [the list of loosened checks](../../docs/decisions/checks.md) has a new line about the check in its table, which ends at an empty line, and not indented, in a block of code or in a comment. Every column is filled, and not with "?" or "-" or with words that begin like something still to be written: "to do", "to-do", "to be", "TODO", "TBA", "TBD", "WIP", "later", "fill in", "pending", "not known", or "unknown" without more. What says something can begin with other words. An old line in new words is not a new one, and old lines stay with their date and check. A document that loosens a check without another number, such as "always" that becomes "usually" or 2 minutes that become 2 hours, shows only as changed words, so its reviewer has to see it. The same goes for two expected values of one check that trade places, because the numbers of a check are compared as a whole.

So a change to a table of checks also carries `ids.toml`. That makes it a change to a protected path: it may hold documents, `Cargo.lock` and protected files, and the technical director merges it.

## The full form of a validation table

A table in `docs/simulation/` becomes rows by itself when it has the columns below, in any order, with other columns between them. Until then only its ids are here.

| Column | Holds |
|---|---|
| `ID`, or another name for the first column of checks | One id in full, such as `ORB-V3` or `ORB-V9a` |
| `Quantity` | What is measured, without a second quantity |
| `Expected` | A number, `Above x`, `Below x` or `x to y` |
| `Tolerance` | A number in the row's unit, `x%`, `factor x`, or empty with `Above`, `Below` and `x to y` |
| `Unit` | One unit, or empty |
| `Source` | Where the expected value comes from |
| `Venue` | One of the venues above |
| `Evidence for` | The models it tests, such as `STR-M2, STR-M9`, or empty |
| `Tuned` | The models with a number that was chosen after seeing this case, or empty |

Numbers may be written as `4,679`, `−1.3916` or `6.5 × 10⁻⁵`. `cargo xtask register` names every row it can't read, and every table that lacks only one or two of the columns, without failing.

Giving an old table the full form needs no line in the list of loosened checks as long as each number stays where it was, in the tolerance or outside it. These need one, and one line can name all the checks of a table:

- a tolerance that shared a cell with the expected value, as in `Closed form (10⁻⁶)`
- a limit that moves from the tolerance to `Expected`, as `13.5 or more` or `0.03 to 0.32`, and `range`, which goes
- a row that several ids share and that is split
- a unit that stood nowhere in the row

A row that only gets another quantity keeps its state, if it is the only one of its check or everything else about it stays.
