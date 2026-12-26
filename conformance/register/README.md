# The register of checks

Every check the project promises to pass is listed here, with the number that decides it. Tests only measure. `cargo xtask` compares what they measured with this register, so a limit can't be moved inside a test, and moving it here shows. [Test design, section 1](../../docs/tech/07-testing-and-build.md#1-checks-come-from-outside-the-code) says why.

This folder is protected. A change to it may carry documents (`docs/`) and `Cargo.lock`, and nothing else. `cargo xtask guard` refuses the rest.

## What is in the folder

| File | What | Who writes it |
|---|---|---|
| `ids.toml` | Every check id the documents define, with a fingerprint of its words and its limit as written | `cargo xtask register --write` |
| `simulation.toml` | A row for every validation case whose table has the full form (below) | The same command. Only the state is kept from before |
| `<package>/*.toml` | Rows for checks that have a test | The test author of that package |
| `src/` | The code that reads rows, judges a value, and that tests call to report one | The technical director |

An id that is only in `ids.toml` is a target nobody has written a test for yet.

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
```

**The limit** is one of these. A value that is not a number never passes.

| Keys | Passes when the value is |
|---|---|
| `expected` and `within` | at most `within` away, in the row's unit. `within = 0` means equal |
| `expected` and `within_percent` | at most that share of `expected` away |
| `expected` and `within_factor` | between `expected` divided by the factor and `expected` times it |
| `at_least`, `at_most`, or both | not below, not above |

**Every number in a limit must stand in the words of the check** in its document. So must the `error` of a miss, in any column. If a number can't, because the document says "never" and the test counts to zero, a `note` says how it follows from the words.

**The venue** is where it runs: `design script`, `component test`, `headless mission`, `software graphics` or `graphics card`. The first is evidence made before there was code.

**The state**

| State | Meaning | Blocks a merge |
|---|---|---|
| `target` | May still fail | No |
| `passing` | Has passed once | If it fails, or if nothing measures it any more |
| `miss` | Misses its limit, and `error` holds the true distance from it that the document states | If the distance grows |

**`evidence_for`** lists the models a case is evidence for, such as `["STR-M2"]`. **`tuned_for`** lists the models with a number that was chosen after seeing this case. No model may be in both, because a case can't test the number it was used to pick. `cargo xtask tuned` checks it, and also reads the numbers themselves: a comment in `crates/` or `packs/` that calls one Tuned says `Tuned to STR-V9 for STR-M2` or `Tuned by judgment`. In a comment that names a case, "tuned" counts in any capitals.

## Reporting from a test

Each folder beside this one is a test crate, named `conformance-<folder>`.

If its tests need a library that the project doesn't use yet, a change of its own comes first: the exact version in the root `Cargo.toml`, which can't travel with a test, and a line in `docs/decisions/README.md`. The test crate then says `workspace = true`, so the library can be upgraded later without touching a protected path.

```rust
#[test]
fn coast_returns_to_its_start() {
    let error = /* fly it and measure */;
    conformance_register::report("ORB-V1a", "position error in a low orbit after 1 day", error);
}
```

`cargo xtask limits` reads the code of these tests and refuses:

- an id that is not in the register, or is not written out in the call, and a quantity written out there that has no row
- a value written out in the call, such as `report("ORB-V1a", "...", 0.0)`, or under a name that stands for nothing else
- `assert!` and its relatives, and `#[ignore]`
- a row with the venue `software graphics` or `graphics card` that is `passing` or a `miss` and that no test reports any more. Rows of other venues are missed when the tests run, but those of a `design script` never are, because nothing here runs one
- the keys `within`, `within_percent`, `within_factor`, `at_least`, `at_most`, `tolerance` and `limit` in a TOML file of a test
- a macro that reports, asserts or compares in a form that can't be read, such as one the test defines itself
- a script in another language. Tests are written in Rust, so that a limit in one can be found
- what can judge a value or hide a bad one:
  - comparing sizes: `<`, `>`, `<=`, `>=`, `contains` on a range, a range as a pattern, a test of a sign, or a call such as `a.lt(&b)`, `a.partial_cmp(&b)` or `a.is_positive()`
  - comparing with a decimal number
  - `clamp`, `max_by` and its relatives, and `min` or `max` of two values, also handed on as a function, because they pass over a value that is not a number: the largest of NaN and 1 is 1. `conformance_register::largest` and `smallest` of a list don't. They give NaN, which never passes, if the list is empty or holds a NaN or an infinite value
  - a number in the place of one nobody measured, as in `unwrap_or(0.0)`, `or(Some(0.0))` or `unwrap_or_default()`. `unwrap_or(f64::NAN)` is fine, `f64::INFINITY` isn't
  - rounding

A number with a name counts as a number. If something in the last group only steers the test, or handles whole numbers or text that nobody judges, write `// not a limit:` and the reason on the same line or the line above. Sorting with `total_cmp` is fine, but one that is not a number can end up at either end of the list and be cut off there. The command can't find every way to hide a bad value. `if let Some(x) = measured { x } else { 0.0 }` and `measured as i32`, which makes 0 of what is not a number, are two. So a reviewer looks for them too.

A test that can't finish may panic. Its rows then count as not measured, and `cargo xtask conform` prints what the test said.

## Running

```
cargo xtask conform                 run every test here and judge what it reported
cargo xtask conform ORB-V1a TST-12  only these
cargo xtask conform --settle        also set targets that pass now to passing
```

Until the merge job runs, a change that only settles states goes in by itself, and the technical director merges it.

## Changing a check

`cargo xtask register` compares this folder with the documents, and with the commit of `main` that the change grew from. It fails when:

- two documents define the same id, or a table that seems to define one can't be read. A table defines checks when its first column is named `ID`, `Case`, `Check`, `Check ID`, `Test` or `Target`. Under another name, an id with V, T or a number that starts with 0, such as `ORB-V3` or `ART-01`, has to be defined elsewhere
- a document defines an id that is not here, or its words or limit changed there and not here. `cargo xtask register --write` brings the two together, in the same change
- a row names an id that nobody defines, or code or a document names one of a known subject, such as `ORB-V`. Only the list of loosened checks may name one that is gone, and the design scripts under `docs/`, which number their own steps, are not searched
- a row or an id disappears; a row's expected value, unit or venue changes, its limit gets looser, its state goes backward, the error of a miss grows, or `tuned_for` loses a model
- the tolerance in a table reads differently, unless it is a single number that became smaller in the same unit, or the other words of a check hold different numbers than before. Numbers written as words count, up to twelve and except "one". Ids, links, source numbers such as [17] and the columns `Source`, `Venue`, `Evidence for` and `Tuned` don't, and neither does the expected value in a table of the full form (below), because its row says whether it moved

The last two pass when [the list of loosened checks](../../docs/decisions/checks.md) has a new line about the check. An old line in new words is not a new one, and old lines stay with their date and check. A document that loosens a check without another number, such as "always" that becomes "usually" or 2 minutes that become 2 hours, shows only as changed words, so its reviewer has to see it.

So a change to a table of checks also carries `ids.toml`. That makes it a change to a protected path: it may hold documents, `Cargo.lock` and protected files, and the technical director merges it.

## The full form of a validation table

A table in `docs/simulation/` becomes rows by itself when it has the columns below, in any order, with other columns between them. Until then only its ids are here.

| Column | Holds |
|---|---|
| `ID` | One id in full, such as `ORB-V3` or `ORB-V9a` |
| `Quantity` | What is measured, without a second quantity |
| `Expected` | A number, `Above x`, `Below x` or `x to y` |
| `Tolerance` | A number in the row's unit, `x%`, `factor x`, or empty with `Above`, `Below` and `x to y` |
| `Unit` | One unit, or empty |
| `Source` | Where the expected value comes from |
| `Venue` | One of the venues above |
| `Evidence for` | The models it tests, such as `STR-M2, STR-M9`, or empty |
| `Tuned` | The models with a number that was chosen after seeing this case, or empty |

Numbers may be written as `4,679`, `−1.3916` or `6.5 × 10⁻⁵`. `cargo xtask register` names every row it can't read, without failing.
