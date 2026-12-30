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

**The documents are read while the tests run,** so a cell or a list of words that changes in one of them reaches the test by itself. For that reason a change to one of these has to pass these tests too: in `docs/design` articles/03, 04 and 05, teaching/02 and 03 and record/07. If a table gets another form than the test can read, or a unit that it doesn't know, the test stops and prints the cell or the table that it can't read.

A few things stand in words or in a sentence there and in the test a second time. Whoever changes one of them has to change the test too:

- in articles/03 and 04 which readings are always on the Console, where the channels work, the points to attach to and `[detail]`, and in 05 the points, where the channels work, and that a stand has no work and no subsystems
- the range and default of the tank's regulator and of the two loads. If their cells say something else, the test stops
- the two sentences of a Call: in record/02, 2.4, "Called 16.0 bar…", and in record/01, 1.2, "Called 59.0 s…"

## `content`: what the files of the base pack say

Files that the tests name: `families/engine/liquid-engine.family.toml`, `families/tank/tank.family.toml`, `sites/stand/test-stand.work.toml`, `sites/stand/stand.site.toml`, `sites/stand/assembly-building.site.toml` and `text/stand/steps.toml`, all below `packs/base`. How the other files are called is up to the builder.

| Check | What a builder has to know beside its words |
|---|---|
| BEN-04 | The names of a choice and the states of a switch stand in the order of the table. A number may be written in another unit of the same kind: the test compares whole steps and exact sizes. It knows the units of [docs/tech/05, section 5](../../docs/tech/05-procedures-and-mods.md) that a file of the Stand needs, and stops at any other, such as a degree or something per minute. A full scale and the end of a setting are worked out for several values, so their form is free. `touches` may name every subsystem or be left out for "all". No channel and no point has an `if`, since no table has one. A part of the shape may have several pieces, all of the metal in the table. Where the table names a choice, the file says `material = "= wall_material"` (docs/tech/06, section 2), and the game may keep the "=" or not |
| | The words under "Shown as" stand in the text pack under `value.<family>.<value>` and `channel.<family>.<channel>` ([docs/tech/10, section 5](../../docs/tech/10-how-a-test-reaches-each-part.md#5-the-sentences-by-key)), to the letter. Two remarks belong to the table and not to the name: "always on the Console" and "shown in millionths". Where one row has two names, each begins with a capital letter: "Longest engine", "Widest engine" |
| | The game keeps everything that stands in a family file. The test writes the engine's and the tank's file anew, with the names in each table from Z to A, and with a changed `status`, an `if` on a channel and on a point, one more constant, other hours for `assembly`, and another `pitch`. Of a piece of the shape it compares every field with the shipped file. A piece takes from its part what it doesn't say itself. `Family::text` is the file as it is, to the letter, and lists stand in the order of the file, not of the alphabet. The crate `toml` gives them in the order of the alphabet unless its feature `preserve_order` is on |
| | `outside_pressure` of the stand is shown in kPa, and every other pressure in bar ([docs/tech/06, 7.1](../../docs/tech/06-content-and-assets.md#71-family-files)) |
| TCH-02 | The file has the keys of 2.4 and 2.6. Terms that only Ask shows stand behind those of 2.6 and have `name` and `words` alone |
| TCH-08, REC-14 | A word counts in each form that English gives it, such as "scores" or "ranked". REC-14 looks into everything in `Texts`. The texts "of Calls and of what people did" are those whose keys begin with `call.`, `action.`, `order.`, `choice.`, `result.`, `count.`, `gate.`, `refused.`, `do.` and `done.`, and those of `trace.` with `decision`, `command`, `abort`, `gate`, `ground-work` or `slip`. The pack needs at least one text of each of these ten groups and of `trace.`, or the test stops |
| REC-14 | `Texts::say` fills `call.runs-at` and `call.stops-after` with `called`, `measured` and `gap`, and gives the two sentences of [the Record, 2.4](../../docs/design/record/02-the-call.md#24-what-is-shown-afterward) and [1.2](../../docs/design/record/01-the-record.md) to the letter, with one decimal, for gaps of any size. A sentence with "gap" in it under any other `call.` key counts as a second wording |
| | The row about the supplied Procedures turns with `stand/procedures`, which writes them, and not with `stand/content` |
| PAC-24 | The test writes the files of engine, tank and stand anew, with one row of `[console]` changed. It reads the first two with `helio_content_load::family` and the third with a whole copy of the pack. A channel of another file is as wrong as one that is nowhere. The `Problem` has the name of the file, the line on which that row stands, a field that begins with `console.rows`, and the channel's name in `why`. For a channel that stands twice either of its two rows will do |

### What these tests don't notice

- **The hours.** The expressions under `[work]` and the numbers under `[constants]` are the affair of BEN-01 and BEN-02. BEN-04 compares the names of the entries, and that the game has the expressions of the file. The tables `teardown` and `overhaul` may be there already or not (articles/07, 7.1).
- **The shape of a part.** Whether its sizes, its profile and its place in the file are those of 3.11 and 4.10. Only its name, its subsystem and its metal are compared with them, and of a point only its name and its kind. That the game keeps what the file says is tested. An argument that is a list, such as the path of a pipe, isn't.
- **What a table says in words:** the columns "What it is", "What it does" and "What it trades".
- **The two supplied tanks** of 4.11, the supplied engine and the vehicle. PAC-02 and the checks of the Bench use them.
- **The other words of a family:** an order, what was done, the phrase of a value (articles/01, 1.8). That they are there is the affair of `helio content check` (CON-11). The short names on the faces belong to PAC-17.
- **Which rows the Console has.** PAC-24 asks only that a wrong one is refused.
- **A unit of the wrong kind in the shape or in `[detail]`.** The loader has to refuse it (CON-11).
- **`position` and `axis`,** which come with the first flight, and `schema` in the file of a Site, which the game doesn't keep.
- **Jobs that the Site of the stand has beyond those printed in 5.3.** The assembly building may have no others than its printed ones.
- **The reports.** REC-14 also asks for the sentences of the reports made in REC-05 to REC-08. Those are read where these reports are made, in `conformance/stand-game`. Until that is there, REC-14 is not whole, though its rows pass.
- **A word of judgment in another form,** such as "a poor guess". A reviewer reads the texts for that.
- **Languages other than English.** The first one that is added needs lists of its own here (TCH-08).

### How it was tried

On a throwaway pack and loader that did it right, every row gave 0. Then one number, name, text or yes/no in the seven files was changed at a time, 1,601 changes in all. The tests noticed all but 63. Those are the comments, the names of the constants, `schema` of the Sites, the form of a part of the shape, the status of the stand, and the wording of texts that no document prints.

After that the loader itself was made to do it wrong in 16 ways, one at a time, such as skipping `status` or `if`, losing the hours, sorting the lists, taking a channel of another file into a row, or saying more about a large gap. Each was noticed. Somebody who hadn't written the tests had found most of these ways through an earlier version.
