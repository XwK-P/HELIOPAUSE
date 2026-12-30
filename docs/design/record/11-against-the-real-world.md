# 11. Against the real world

GDD 10.6 says that the game is checked against real missions, and that a player can test the claim. This is the page where they do it. It is a leaf at the back of the Record, beside the Almanac, and also behind "How this was checked" on the title page's credits. No campaign changes it.

**It is written by the build and never by hand.** Every figure on it comes from the same files that decide whether a change may enter the game. If a check gets worse, the page of the next release says so without anybody's doing.

## 11.1 What is on it

| Part | What it lists | From |
|---|---|---|
| **Whole flights** | Each real flight that the program of this release flies from start to end: Mercury-Redstone 3, and later those of simulation document 13, section 4. For each its table of 11.2 | The cases of the documents under `docs/simulation/missions/` |
| **Parts** | Measurements on real engines, tanks, wires, wings, entries, crews, one table for each document of the simulation | The other cases against a measured source or a maker's rating |
| **What we missed** | Every row of the two above whose comparison is outside its tolerance, once more together | Their state "miss" |
| **What was set, not found** | The effects where no good public data exist and a number was chosen by us (evidence label Tuned), with what it was set against and how far off it may be | The table "Effect" at the head of each document of the simulation, the rows whose label has the word Tuned |
| **What was never flown** | The families and technologies of this release that are ground-tested, studied or speculative, with one sentence on what kind of evidence there is | The technology status in the data of the families |
| **What we didn't check** | The words of simulation document 13, section 7 | That section |

- **The parts of the release only.** A case that no code of this release has run isn't on the page. How many there are says one line at its foot: "242 more comparisons wait for models that this release doesn't have."
- **Comparisons with an exact solution** of the equations are named by their number alone: "168 further checks compare the program with an exact solution. They test the arithmetic and not the world." A player who wants to see them finds the list on the project's public page.
- **The first sentence of the page** says what the claim is and where it ends: "These are the real flights and measurements that this simulation was compared with. It says nothing about machines that nobody has built."

## 11.2 A flight and its table

> **Mercury-Redstone 3**, 5 May 1961. Flown by the program from the vehicle's published data, from ignition to splashdown.
>
> | | Measured | The program | Apart by | Allowed | |
> |---|---|---|---|---|---|
> | Time of the highest air pressure | 84 s | 74.4 s | 11.4% | 2% | **missed** |
> | Engine cutoff | 142 s | 137.6 s | 3.1% | 2% | **missed** |
> | Greatest height | 187.5 km | 187.5 km | under 0.1% | 5% | set |
> | Highest speed, counted from the stars | 2,295 m/s | 2,295 m/s | under 0.1% | 1% | |
>
> The first turn after the liftoff and the speed at cutoff were chosen so that height and distance come out. So these two rows prove nothing, and are marked.
> Sources: …

(The figures are those of the design script today, case SUB-V3. The page has whatever the program's own run gives when it is built.)

1. **Each row has** the quantity, the published value, the program's own value, how far apart, how much is allowed, and one word if there is one: **missed**, or **set** for a row where a number was chosen with the answer in view. Nothing marks a row that is inside. Where the published value is a rating, a mass or a size that its maker, its operator or a handbook gives for the machine, "rated" stands beside it, because nobody says how it was measured. There is no tick, no green and no count of good rows.
2. **A row that was set isn't evidence,** and the flight's text says what was set. A flight in which only set rows are inside says so.
3. **Sources are plain citations:** author, title, year, number of the report. A link where it is public. No picture, no badge, and no living person but as the author of a source (GDD 9.7).
4. **The order.** Rows that were missed come first, the worst on top. The others follow in the order of the flight. Among flights the year counts. A real flight that was flown in two ways, once with the published cutoff and once with one that was set, has a table for each.
5. **A target** that isn't built yet isn't there. **A provisional value,** whose source nobody has opened, says "source not seen by us".

**Never on this page:** a figure for the whole, such as "accurate to 2%" or "412 of 450", a grade, a star, or a word like "realistic". The GDD forbids a percentage of success, and here it would also be untrue, because the rows can't be added.

## 11.3 How it is made

- **A generated file.** The build writes `validation` from [validation-cases.csv](../../simulation/reference/validation-cases.csv) (what, expected, tolerance, unit, source, document, flight, what it is compared with, status) and from the results that the conformance run wrote for the very commit that is released, `out/conformance/results.json` (value, state, error). So it is made after that run, and no check of that run reads the finished page.
- **It lies beside the data packs and in none of them.** A pack that got it would have another hash than the one that was tested, and a campaign would take it over with the pack.
- **In a developer's build,** where nothing was run, the page says so and has no tables: "Nothing was checked for this build."
- **A value that a design script found** is never used. It is evidence for the equations and not for the game (simulation document 13).
- **A row without a value of its own run** isn't written, and the build says which ones it left out.
- **The words.** A row whose state in the register (`conformance/register/simulation.toml`) is `miss` has "missed". One whose `status` in the list is `fit` has "set", because the register doesn't know which rows were chosen with the answer in view.
- **What the list says about a row:** its column `flight` names the real flight and `against` says what it is compared with. The parts take the rows with `measured` and `rating`. What the list still lacks is in simulation document 13, section 1, and the simulation's team fills it in before release 1. The build names each row that lacks something and leaves it out.
- **What is needed besides:** for each real flight a title, its date, and two or three sentences on what was put in and what was set. They stand in its document right after the introduction, one paragraph for each flight, and the build takes them from there: `**What we put in.** *Mercury-Redstone 3, 5 May 1961.* Two or three sentences.` Where a document lacks one the build names it.
- **The page has the release's name and the day of its check.** An update brings a new one with it. The Record keeps no old ones: what changed for the agency's own machines is told by 8.7.
- **It needs no campaign** and reads nothing of one. It is the same for everybody.

## 11.4 How the rest of the game leads there

- **On a component's page,** below what a band consists of, "What the model leaves out" leads to the rows of that effect: "How far this model is from real engines."
- **On the Bench,** the technology status of a family leads to its line under "What was never flown", if it has one.
- **Nowhere else.** No page of a player's flight has a comparison with a real one beside it, and no design is called better or worse than history's.
