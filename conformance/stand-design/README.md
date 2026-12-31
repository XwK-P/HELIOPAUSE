# Tests of the calculation behind the Bench

These tests judge `stand/design`: what `helio-design` makes of a draft. They were written before the code, from the documents and the doors alone, by someone who doesn't write the code. The limits are in the [register](../register/stand-design). `stand/bands` and `stand/why` get their tests in the same thread, and this page grows with them.

Builders may not change anything here. If a test is unclear or wrong, say so to its author, or to the technical director once that thread is closed.

| File in `tests/design` | Check | What it asks |
|---|---|---|
| `figures.rs` | BEN-01 | Twelve engines have the figures of the table in [03, section 3.12](../../docs/design/articles/03-liquid-engine.md) |
| `changes.rs` | BEN-02 | One change at a time has the figures of its row, for engines ([03, section 3.4](../../docs/design/articles/03-liquid-engine.md)) and tanks ([04, sections 4.4 and 4.5](../../docs/design/articles/04-tank.md)) |
| `prices.rs` | BEN-03 | No value moves without something getting worse |
| `sheet.rs` | BEN-05 | The Margin Sheet of the supplied article ([05, section 5.5](../../docs/design/articles/05-a-firing.md)) |
| `plans.rs` | BEN-24 | What the sheet says of other plans, designs, units and stands: 24 cases of [05, sections 5.5 and 5.6](../../docs/design/articles/05-a-firing.md), the igniter's delays, and ten engines whose sheet follows from their figures |
| `heritage.rs` | BEN-06 | A change touches the subsystems that the documents name, and no others |
| `closes.rs` | BEN-07 | A design that can't be made says why, and offers the nearest value that closes |
| `typed.rs` | BEN-09 | A typed result is solved, and stays held |
| `bill.rs` | BEN-17 | Hours, days and dates of a firing, a repair and a new unit ([05, section 5.7](../../docs/design/articles/05-a-firing.md)) |
| `settle.rs` | CON-24, one row of BEN-09 | What `settle` promises for 1,000 random drafts each of an engine, a tank and the whole article |

## Running them

```
cargo xtask conform BEN-01 BEN-02                     only these checks, judged by the register
cargo test -p conformance-stand-design typed::        one file, with what it prints (add -- --nocapture)
```

Every test prints what it measured before it reports, so `--nocapture` shows which value of which design is off and by how much. `cargo test` alone judges nothing: a test that ends with `ok` may still miss its rows.

`settle.rs` settles about 58,000 drafts and works out about 45,000 designs, spread over all processors. The other files need about 400 of each. So on four processors every millisecond that one design takes is a quarter of a minute here, and the 5 ms that [docs/tech/06, section 7.3](../../docs/tech/06-content-and-assets.md) aims at are more than a minute.

## What a builder has to know

**What the tests call.** `helio_content_load::load` with `packs/base`, `helio_content_load::block`, `Block::{written, hash}`, `Family::{offers, value}` and, of `helio_design`, `settle`, `design`, `nearest`, `differ`, `drawings` and `bill`. `movers` has no test here.

**Known is empty.** Every call of `design` gets `Known::default()`. It has to work so before `stand/bands` is built and after it. These tests read the center of a value only, and which lines are past their limit. BEN-25 judges the bands.

**A part alone** has the empty name `""`. In the article the names are `engine`, `oxygen` and `alcohol`. A tank alone has neither `burn_time` nor `inlet_pressure` nor `loaded_mass`, because these need an engine or a plan.

**Sensors.** A part that names some of its sensors, or none, has the counts of its family for the others. `gas_gauge` is among them, but it counts as no sensor in masses, hours and power ([04, section 4.8](../../docs/design/articles/04-tank.md)).

**Figures** come in SI units, under the ids of the documents, each once and with no others beside them.

**Hours.** `Hours.hours` and `Work.hours` count in hours. The jobs in the files of a Site count in seconds.

**Temperatures** are compared by how far they are above 293 K, because 1% of an absolute temperature would hide a large error.

**A typed throat or area ratio** is found to the nearest step. Where several results are held, exit and chamber length go along while the throat is sought for the thrust ([03, section 3.6](../../docs/design/articles/03-liquid-engine.md)). One after the other in turns, without that, never ends for some engines that these tests draw. The thrust of an engine on the way can be less than nothing, so don't take its logarithm.

**A wall on `auto`** counts at its default while results are solved. It is sized once they stand, to the thinnest step that holds. If a finished design is turned into held results, the same design has to come back.

**A finished block** in a draft stays as it is, with its walls, even if a thinner one would hold.

**Reasons.** The tests look for the id. A draft may have more than one reason, and the one that the document names has to be among them. `settle` refuses for what only it can know: `no-wall-holds`, `no-skin-holds`, `out-of-range` and `results-do-not-agree`. No test has a draft for the last one, because none is known. Everything else that keeps a design from closing is up to `design`, which then gives no parts.

**`nearest`** offers a number that closes, and one step nearer to the typed one doesn't. The document starts from the last value of this number that closed. The door has no argument for it, so the tests expect a search from the default. It offers nothing for a name, for a typed result, or when the design doesn't close with the value from before either.

**A firing.** What it gives counts, and not what the supplied one has: each value of the plan, the stand's own limits, what a store still holds, and what each unit has used. A unit that isn't named is new and has to be mounted. A line that is past its limit from before the start, such as a skin under too much pressure, has a `crossed` below zero.

**The parts of a draft** can stand in any order, and a tank with a held burn time may come before its engine. The design has them in the draft's order.

**The bill** is asked twice. `base.stand` has the jobs of a firing. `base.assembly-building` has `build` and the drawings, and the cost of the first unit of a block is the sum of both. `Bill.jobs` is in the order of the table. Jobs still waiting move the dates and stay out of the hours.

## What the tests don't notice

- **Other families.** Only the liquid engine and the tank are tested, and only joined as the supplied article is.
- **Sentences.** The words and numbers of a reason or a line are up to the tests of the Bench. So is the group in which a line stands, because `MarginLine` doesn't have it.
- **A sheet without a plan.** No test reads the lines of a design that got no `Firing`.
- **Which limit is called the closest.** No door of `helio-design` says it. The test works it out from the shares and from `may_be_named`.
- **Small errors.** A wrong step in the calculation that moves every figure by less than the limit of its row passes. It would show up as a figure close to its limit, which `--nocapture` prints.
- **A value offered far from the typed one.** `nearest` is held to the edge that it finds. Between that edge and the typed value there might be a second one. None is known.
- **More than one reason from `settle`.** Where two parts of an article can't be settled, one reason is enough here. For `design` all of them have to come.
- **Values of the whole.** `Draft.values` is for vehicles, and the drafts here have none.
- **A wall so thin that the coolant boils away.** Where `settle` sizes such a wall, the design doesn't close and no figure tells what the rule asked for. About one drawn engine in 1,000 is like that. The test counts these, prints the count and doesn't judge them.
- **Fatigue of a tank.** The line `cycles` is read, but no plan here takes a tank past it.
- **Speed.** How long an edit may take is BEN-10, which belongs to the Bench.

## Where the numbers come from

The tables in `tables/` are copied from the documents word for word. The documents get them from [their own script](../../docs/design/articles/checks/check_engine_and_tank.py), so an error in there would have become the measure of the code. Before the tests were merged, someone who hadn't read the script worked the figures out again from the simulation documents: designs A to J, five rows of the engine's changes, the tanks, the typed results and the bill. They agree within 0.5%, apart from a few where a document left a small choice open. The remaining rows of the changes, the Margin Sheet of a plan and the examples of BEN-07 come from the script alone.

**Changing a table** in the documents means changing it here too, and the lists in the tests stop if a row was added or taken away. A copy that is only out of date in its numbers isn't noticed here.

**Whether the tests can fail** was tried on a stand-in that asks the documents' script. As it is, it passes every row, with all 1,000 drafts. So do four others that read the documents in another way that they allow, such as one that gives no time before the start for a line that is past its limit all along. Then 114 mistakes were planted, one at a time: foam that weighs nothing, a wall one step too thick, a sheet that ignores the throttle, jobs that wait in the wrong order, a hash that changes on the way through text. Two readers who hadn't written the tests had come up with most of them. All but three were noticed by at least one row, and those three stand in the list above: a single reason from `settle`, values of the whole that get lost, and fatigue.
