# Tests of the Stand's core

What the running game does at the Stand, tested before the code was written: its files, and later the running program, Procedures, saves, the calendar of the stand and the commands of `helio`. The physics is tested in `conformance/stand-physics`, by somebody else.

The tests were written from the documents alone, by someone who doesn't write the code. They call the functions of [docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md) and nothing else. The limits are in the [register](../register/stand). If a test asks for something that no document says, or a document seems wrong, ask the test author. Builders may not change this folder.

## Running

```
cargo xtask conform BEN-04                                   one check, as the merge job judges it
cargo test -p conformance-stand --test content -- --nocapture the_tank    the tests with this in their name, with everything they found
```

A test prints each difference in a line of its own: which file, which value, what it is and what it should be. A check that counts differences reports only their number.

**A test that panics** says `not implemented: stand/<package>` as long as the function has no body. That is no failure while its row is a target.

**The documents are read while the tests run,** so a cell that changes in one of them reaches the test by itself. For that reason a change to one of these has to pass these tests too: articles/03, 04 and 05 and teaching/02 (`docs/design`). If a table gets another form than the test can read, the test stops and says where.

## `content`: what the files of the base pack say

Files that the tests name: `families/engine/liquid-engine.family.toml`, `families/tank/tank.family.toml`, `sites/stand/test-stand.work.toml`, `sites/stand/stand.site.toml`, `sites/stand/assembly-building.site.toml` and `text/stand/steps.toml`, all below `packs/base`. How the other files are called is up to the builder.

| Check | What a builder has to know beside its words |
|---|---|
| BEN-04 | The names of a choice and the states of a switch stand in the order of the table. A number may be written in another unit of the same kind: the test compares whole steps and exact sizes. A full scale and the end of a setting are worked out for several values, so their form is free. `touches` may name every subsystem or be left out for "all". No channel and no point has an `if`, since no table has one. A part of the shape may have several pieces, all of the metal in the table |
| | The words under "Shown as" stand in the text pack under `value.<family>.<value>` and `channel.<family>.<channel>` ([docs/tech/10, section 5](../../docs/tech/10-how-a-test-reaches-each-part.md#5-the-sentences-by-key)), to the letter. Two remarks belong to the table and not to the name: "always on the Console" and "shown in millionths". Where one row has two names, each begins with a capital letter: "Longest engine", "Widest engine" |
| TCH-02 | The file has the keys of 2.4 and 2.6. Terms that only Ask shows stand behind those of 2.6 and have `name` and `words` alone |
| TCH-08, REC-14 | A word counts in each form that English gives it, such as "scores" or "ranked". REC-14 looks into everything in `Texts`, and into what stands in quotation marks in the supplied Procedures. The texts "of Calls and of what people did" are those whose keys begin with `call.`, `action.`, `order.`, `choice.`, `result.`, `count.`, `gate.` and `trace.` with `decision`, `command`, `abort`, `gate` or `ground-work` |
| REC-14 | `Texts::say` fills `call.runs-at` and `call.stops-after` with `called`, `measured` and `gap`, and gives the two sentences of [the Record, 2.4](../../docs/design/record/02-the-call.md#24-what-is-shown-afterward) to the letter. A sentence with "gap" in it under any other `call.` key counts as a second wording |
| PAC-24 | The test writes the engine's and the tank's file anew, with one row of `[console]` changed. The `Problem` has the name of the file as it was given, the line on which that row stands, a field that begins with `console.rows`, and the channel's name in `why`. For a channel that stands twice either of its two rows will do |

### What these tests don't notice

- **The hours.** The expressions under `[work]` and the numbers under `[constants]` are the affair of BEN-01 and BEN-02. BEN-04 compares the names of the entries alone.
- **The shape of a part.** Its sizes, its profile and where it stands aren't compared with 3.11 and 4.10. Only its name, its subsystem and its metal are.
- **What a table says in words:** the columns "What it is", "What it does" and "What it trades".
- **The two supplied tanks** of 4.11, the supplied engine and the vehicle. PAC-02 and the checks of the Bench use them.
- **The other words of a family:** an order, what was done, the phrase of a value (articles/01, 1.8). That they are there is the affair of `helio content check` (CON-11).
- **Which rows the Console has.** PAC-24 asks only that a wrong one is refused.
- **`schema` in the file of a Site,** which the game doesn't keep, and jobs that a Site has beyond those printed in 5.3.
- **A word of judgment in another form,** such as "a poor guess". A reviewer reads the texts for that.
- **Languages other than English.** The first one that is added needs lists of its own here (TCH-08).

### How it was tried

On a throwaway pack and loader that did it right, every row gave 0. Then one number, name, text or yes/no in the seven files was changed at a time, 1,499 changes in all. The tests noticed all but 33. Those are the comments, the constants, `schema` of the Sites, `status`, which that loader didn't read, and the wording of texts that no document prints.
