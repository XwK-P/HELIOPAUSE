# 8. Envelopes

An Envelope says where a Procedure has been shown to work: on which block, from which Site, with or without a crew, and under which conditions. Inside it the program may start the Procedure by itself. Outside nothing is forbidden, but somebody has to sign or be there.

Who starts a flight, what a waiver asks and what a change to a text costs is in Procedures document 11. This document has what lies under it: the points, the shape, how both are drawn, how a band lies over them, and why a band is wide.

## 8.1 What it is made of

**An Envelope is a list of points and nothing else.** Each point is one clean run on a block. The region around the points follows from them each time it is asked, by the rule of 8.3, so nobody can edit it, and no page stores it.

| Envelope of | Its points | What reads it |
|---|---|---|
| **A certified text on a block** | One for each run that Procedures 11.2 calls certified. A draft that was made from a flight and certified by it (Procedures 11.4) has the point of that flight's part | The program, before it starts a flight (Procedures, 11.6) |
| **A block** | One for each clean run, whichever text ran and whoever took a control (Procedures 11.2, questions 1 to 4) | The page of the block. No rule reads it |

- **It widens only by a clean run in new conditions** (GDD 5.5; 7.3, item 5). A veteran at the Console, a rehearsal or a calculation widens nothing.
- **It is never a figure.** No page says how much of anything it covers.
- **A vehicle** has the Envelopes of the texts that fly it, one for each text, and no other. Its parts keep their own Heritage (6.2), and the vehicle has a life like any unit (6.5).

## 8.2 What a point holds

**The conditions of 6.6, taken over the text's own part of the flight,** each with a mark that says whether it was read (6.6, rule 1). Then the test and the run, the Site it started from, whether a crew was aboard, the Site it came down at if it did at one, and the numbers that stood in the limits of the text when it flew.

**The list belongs to the text without the numbers of its limits.** A point counts for a plan only if none of the plan's limits is looser than the point's. So a text whose limit was made stricter keeps every point, with no copy of the list, and one with a looser limit has none until it has flown. That isn't "outside": without a point the text isn't certified, and its next flight is a first (Procedures 11.8). Which way is stricter is said there too.

**A test stand has its own list,** the conditions 1 to 6 and the Site. **Everything else has one list,** 7 to 26, whatever the text does. Nobody says what kind a text is, because a condition that a part doesn't touch stands where it asks nothing:

| Condition | A part touches it when | Otherwise it stands |
|---|---|---|
| `payload-mass` | an engine of the vehicle runs in it | at 0 |
| `peak-air-pressure`, `peak-acceleration`, `peak-heating`, `total-heat`, `touchdown-speed`, `dose-so-far` | No question: without air, thrust, a touch or radiation the reading is 0 by itself | |
| `burn-time`, `starts` | an engine runs in it. Both then count the engine's whole life up to the end of this part, firings on a stand included, for the engine with the largest share | at 0 |
| `wind-aloft` | it passes through the heights for which the balloon gives winds | at 0 |
| `surface-wind` | the vehicle stands on the ground or touches it, in air | at 0 |
| `air-temperature` | it begins on the ground, in air | without a value |
| `propellant-temperature` | a tank is filled, or an engine lights that draws a liquid. It is that of the liquid that boils coldest in the stage that lights first, at that moment or at the end of the filling | without a value |
| `age` | Always. It counts in whole days, at least 1, from launch or the last refit, and before the first launch from the day the vehicle was put together | |
| `nearest-sun`, `farthest-sun` | it leaves the reach of the Earth | at 1 au |
| `lowest-link-margin` | a report was due | at 10 dB, which is also its highest value |
| `landing-site`, `site` | it touches the ground at a Site, or begins at one | without a name, which matches only the same |

These values serve this comparison alone. The hidden offset of a unit always uses what the flight really did (PRE-M1).

So the kinds of Procedure differ only in what they touch. This is what each will run into first:

| A text that | Touches | What usually ends its Envelope |
|---|---|---|
| fires an engine on a stand | 1 to 6 | A throttle or a mixture nobody has fired, `longest-run` |
| counts down and loads | `surface-wind`, `air-temperature`, `propellant-temperature` | The season |
| climbs from a pad | `payload-mass` to `starts`, `age` | `wind-aloft`, `payload-mass` |
| burns in space | `payload-mass`, `peak-acceleration`, `propellant-temperature`, `burn-time`, `starts`, `age` | `starts`, on an engine that has never lit twice up there |
| waits, points, measures and sends, such as standing orders | `age`, `nearest-sun`, `farthest-sun`, `lowest-link-margin`, `dose-so-far` | `farthest-sun` out to 10 au, which is less light and a colder bus. After that `lowest-link-margin` |
| comes back through air | `peak-air-pressure`, `peak-acceleration`, `peak-heating`, `total-heat`, `wind-aloft`, `surface-wind`, `touchdown-speed`, `age` | `total-heat`, when it comes from a higher orbit |
| works at a Site: a pass of a tracking station, a radar session | `surface-wind`, `air-temperature`, `lowest-link-margin` | `lowest-link-margin`, when the target is farther away |

**Kinds that later eras bring** add conditions of their own, by the four rules of 6.6 and with the next free numbers. What they will need is known in outline, and the documents of those eras fix it:

| Kind | What it needs that isn't in the list |
|---|---|
| Closing in and docking | The block of the other vehicle's port, which must match. The speed at the touch is `touchdown-speed`, over what the port takes |
| Landing on a world without an ocean | The slope and the strength of the ground, over what the legs were built for |
| A booster that comes back | Nothing: `peak-heating` to `touchdown-speed`, and the landing Site |
| A mining shift, a colony's standing orders | How hard the ground is, power and stores at the start. Fixed by the document on Sites |
| A route | Nothing. It is a chain of texts, and each has its own Envelope |

## 8.3 Inside, outside, and what to call it

The rule is PRE-M9's: a plan is inside when its *novelty* is 0.25 or less, where milder values count as covered.

**Which runs a plan is compared with:** those with the same Site, crew and landing Site, none of whose limits is stricter than the plan's (8.2). If no run is left for the reason of a limit, the text isn't certified, and nothing here is asked.

**The conditions without a harsher side,** the mixture on a stand and the two temperatures, have no mild edge, so a missing value needs a rule of its own. As long as the plan has none, because its day isn't fixed yet, the condition is left out for all runs. If the plan has one, a run without it isn't compared, as with another Site.

**How far a condition has been shown** is worked out one way, and all pages print the same: go from the value of each stored run on, in steps of a hundredth of the length scale and with everything else as in that run, to the last step that is still inside. The furthest such value over all these runs counts. For a condition without a harsher side it is done both ways, which gives a stretch around each run. Stretches that meet are one. Every such number is rounded toward the safe side at the last digit shown, and a planned value that lies further out is rounded away from it, so the two never look the same.

**What lies outside** is named, never only stated. The list is the shortest that is true:

1. If no run agrees with the plan in all that has to be the same (Site, crew, landing Site, and that a condition without a harsher side was read), take the one that differs in the fewest of them, and of equal ones the latest. What it differs in is named first, with both names, and the plan is outside in any case. The rest of the plan is compared with this run and those that have the same as it.
2. For each stored run, put conditions of the plan back to the value of that run, each time the one that lowers the novelty most, until the plan would be inside. Of equal ones take the lower number of 6.6.
3. Of the lists that come of it, the shortest is shown. Of equal ones it is that of the nearest run, which is the one that gives the smallest novelty when the plan is raised to its harsher values, and then that of the older run.

**These sentences say it,** in this order. Conditions that share a sentence keep the order of the list:

| When a named condition of the plan is | Sentence |
|---|---|
| something that has to be the same | "From {Site}, flown from {Site}." "With a crew, flown without one." or "Without a crew, flown with one." "Down at {Site}, flown to {Site}." Where there is none, "no Site". "{Condition} {planned}, never read." |
| further out than it has been shown | "{Condition} {planned}, shown up to {value}." Where lower is harsher: "shown down to {value}". Without a harsher side all its stretches: "shown from {value} to {value} and from {value} to {value}" |
| within what has been shown, beside one that is further out | "{Condition} {planned} and {condition} {planned} are inside alone, and not together with it." For a single one "is", and beside several that are further out "with them" |
| within what has been shown, and so are all the others | "Small steps add up: each value alone is inside, all together aren't. Compared with flight {number}, {condition} {planned} and {condition} {planned} add the most." The flight is the one that the list comes from. If the list has one condition, it alone "adds the most" |

An example. The ascent of the first hop has been flown clean three times without a crew:

| Condition | Flight 1 | Flight 2 | Flight 3 | Shown |
|---|---|---|---|---|
| Payload over design payload | 0.60 | 0.60 | 0.80 | up to 0.95 |
| Highest air pressure over its limit | 0.70 | 0.74 | 0.69 | up to 0.81 |
| Highest acceleration over its limit | 0.72 | 0.72 | 0.75 | up to 0.82 |
| Wind aloft | 8 m/s | 21 m/s | 12 m/s | up to 29 m/s |
| Wind at the pad | 3.0 m/s | 4.5 m/s | 2.0 m/s | up to 6.5 m/s |
| Air temperature | 293 K | 296 K | 288 K | 282 to 301 K |
| Burn over design life | 0.07 | 0.07 | 0.07 | up to 0.19 |

| Plan | Payload, air pressure, acceleration, wind aloft, wind at the pad, temperature | It says |
|---|---|---|
| A calm day | 0.50, 0.68, 0.70, 5, 2.0, 292 | Inside |
| A windy one | 0.60, 0.72, 0.72, 34, 4.0, 295 | "Wind aloft 34 m/s, shown up to 29." |
| Heavy and windy | 0.98, 0.72, 0.78, 27, 4.5, 292 | "Payload 0.98 of the design, shown up to 0.95. Wind aloft 27 m/s and highest acceleration 0.78 of its limit are inside alone, and not together with it." |
| A little of all | 0.68, 0.78, 0.76, 25, 5.5, 299 | "Small steps add up: each value alone is inside, all together aren't. Compared with flight 1, payload 0.68 of the design and highest acceleration 0.76 of its limit add the most." |
| Wind and payload | 0.70, 0.74, 0.76, 25, 4.5, 293 | "Small steps add up: each value alone is inside, all together aren't. Compared with flight 1, wind aloft 25 m/s adds the most." |
| A hot day | 0.50, 0.68, 0.70, 5, 2.0, 304.2 | "Air temperature 305 K, shown from 282 to 301 K." |
| A calm day elsewhere | 0.50, 0.68, 0.70, 5, 2.0, 292 | "From Kourou, flown from Cape Canaveral." |

[check_envelopes.py](checks/check_envelopes.py) holds the whole rule in two short classes, and compares these two tables with it.

**On record** a condition that made a waiver necessary has the planned value and the value up to which it was shown (3.4). If the planned value lies within what has been shown, small steps have added up, or it is inside alone and not together with another.

## 8.4 The page

A certified text has one page for each block it is certified on, in Heritage. From top to bottom:

1. **The head:** "Suborbital ascent, on block 1 of First Hop. From Cape Canaveral, nobody aboard. 3 clean flights, the last on 4 March 1953." If it is certified from two Sites, to two landing Sites, or with and without a crew, each has a tab, because no point of one counts for the other.
2. **One row for each condition,** in the order of 6.6, with its name, a scale, and the words "Flown at 8 to 21 m/s, shown up to 29". On the scale stand the stretch or stretches that have been shown, a dot for each run, and the plan if one is open. The scale begins at the mildest value on it and ends one length scale past whatever lies furthest. Conditions that nothing has touched are one line: "Not touched: heating, touchdown, distance from the Sun."
3. **The map of two conditions** (interface direction, 4.5). The player picks two rows, and the page draws the region in which a plan would be inside if all its other conditions were those of the open plan, or without a plan those of the last run. Each run is a dot. Outside the region stand the axes and the dots of the runs, and no more. A run that covers can stand there too, when the other conditions of the plan are harsher than its own. At first it shows the two conditions in which the plan is furthest from the nearest run, counted in length scales, or without a plan the two in which the runs differ most.
4. **What isn't covered,** with the sentences of 8.3, if an open plan lies outside.
5. **The runs,** a line for each: date, test, the word of Procedures 11.2 with its reason, and "Nobody saw …" for each condition that wasn't read.

- **Runs that certified nothing** are on the page too, as solid dots of half the size. A run in which a unit was lost has the mark of a loss. They cover nothing, and the player sees why the region ends before them.
- **A run that gave way in the list of 32** (PRE-M9) keeps its line and its dot, drawn at half the size, with "Gave way to the flight of 9 May". The run goes that the others cover best: each stored run is asked as if it were a plan, against all the others, and the one with the smallest novelty goes, of equal ones the older. The new one always stays. The date is that of the nearest run that is left, which is the one that gives the smallest novelty. So the region hardly ever gets smaller by it.
- **The region has no color of its own** and no word such as safe. It is drawn as what was measured is drawn, because that is what it is.
- **It is read aloud** as its rows, one sentence each, and the map isn't needed for anything.

## 8.5 How a band lies over it

The Envelope says where something was shown. The band says what is expected there. On the page of 8.4 the player can lay one over the other: across, one condition; upward, one line of the Margin Sheet, at first the one that is closest in the worst case. The picture has the center of the band, its two drawn edges, the limit, and under the axis the stretch that has been shown.

**It answers one question: how far can I go before somebody has to be there?** Three stretches follow from it, and they stand under the axis in words:

| Stretch | Where | Words |
|---|---|---|
| 1 | Inside, here and in the Envelope of every other text on the way through (Procedures 11.2), and the worst case clears every line | "leaves without you" |
| 2 | Outside, the worst case still clears every line, and a waiver may be offered (Procedures 11.7) | "with your signature". The early builds before release 1 have no waivers. There it says "only with you" |
| 3 | The worst case doesn't clear, a text on the way through isn't certified, or it would be the first with a crew aboard | "only with you" |

- **Which conditions can be laid across:** those that a plan or a day sets, which are 1 to 6, `payload-mass`, `wind-aloft` to `starts`, and `age`. The others follow from the flight and can't be turned alone. Their rows say "follows from the plan".
- **How it is worked out:** at nine even steps along the scale. Between two of them the edges are straight lines. The center moves by the sensitivity of the last prediction (PRE-M7), and the edges widen by the rule that carries a lesson to other conditions (PRE-M3). All other values stay those of the open plan, or of the last run. The band has the dotted edge and the tag of an answer that isn't worked out (interface direction, 7.4) as long as one of its steps lies more than 5% from a value for which runs were made, by the same rule as on the Bench (BEN 2.2).
- **All lines count for the words.** If another line than the drawn one ends a stretch, or another text, its name stands at the end: "only with you, because of the battery".
- **Often the band hardly widens,** because only thrust, drag, the shield's conductivity and wear depend on the conditions (PRE-M1). Then the Envelope ends long before the worst case does. That is the usual reason for a waiver, and the picture shows it.
- **On an instrument** nothing more is drawn. The band is wider there by itself when a plan lies outside.

## 8.6 Why is this band so wide?

Every band can be asked that, at every Console, on the Bench, in the planner and in the Atlas (CAM 1.2). The answer names what the agency hasn't measured or flown. It never names what to build.

**A band's sources** are the groups of hidden inputs that the prediction already has (PRE-M2, PRE-M4), each with what would tell it. For each source the question is: how wide would the band be if this one thing were known exactly? That takes no new run. With `P` the covariance of everything uncertain, `j` the sensitivities of the drawn quantity (PRE-M7) and `g` the entries of one group, the variance that is left is

`V(g) = jᵀ (P − P[:,g] · P[g,g]⁻¹ · P[g,:]) j`

and the band shrinks by the factor `√(V(g) / V)`, with `V = jᵀ P j`.

- **`P` holds everything uncertain:** the belief about the agency's own machines, the estimates of the worlds, and the weather and loads of the day. Without the last, every source would seem to narrow the band more than it does. Whatever doesn't act on this flight stays in `P` with 0 in `j`, such as what one stand gets wrong. Otherwise "only one stand has measured it" could never come out.
- **An entry without any spread** is left out of `g`, since there is nothing to learn about it: the offsets of a campaign without hardware surprises, for example. A group with no entry left is no source.
- **If the band came from runs** (PRE-M4) and not from sensitivities (PRE-M7), `j` is the slope of a straight line through the runs, for the entries of that group.
- **Rival explanations of the Atlas** are drawn as branches of their own (PRE-M4). Within a branch the formula holds. If more than one branch is drawn, the source that tells them apart is named before any other: "{Quantity} of {world}: firm ground or deep dust, never measured."

| Source | Sentence |
|---|---|
| The offset of a block | "No firing of block 3." / "No flight of block 3." If there are some and it still leads: "Only one firing of block 3." / "Only 2 flights of block 3." |
| The offset of a unit | "Engine number 11 has not been fired." |
| Conditions far from every test | "Nothing flown at a wind aloft above 21 m/s." |
| One stand or station behind all tests | "Only one stand has measured it." |
| Wear | "No wear of an engine of this kind has been measured." |
| A quantity of the Atlas (9.3) | "{Quantity} of {world}: no data." / "published, never measured." / "measured once, by {unit}." |
| A forecast | "No weather observations over the ocean." / "Nothing watches the Sun." |
| Where the vehicle is | "No station hears it from 3:10 to 8:40." |
| The weather of the day, how one unit differs from the next, the noise of a burn | "The wind of the day. The balloon tells it." These can't be learned earlier, so they are no gap |

**When it stands there without being asked.** One sentence, in small type at the band's figure, in two cases:

- **The band is wide:** knowing everything that can be learned would at least halve it. This is all that "wide" means here. The sentence names the source that does so alone, or else the fewest that do it together, at most three. If three aren't enough, it says: "No single thing. It is many small ones."
- **The band costs something:** its bad edge is past a limit, or it makes a flight a first or needs a waiver. Then the source that would narrow it most is named, even if it wouldn't halve it.

**When asked** there are up to three sources, the largest first, each with what it would leave: "Miss distance ±3,100 km. The distance of Jupiter: published, never measured. Known, it would be ±240 km." (The figures are only an example.) Sources that would take off less than a tenth aren't listed. Two or three that would do it only together are listed together. If even that takes off less than a tenth, and everything together would still take off a tenth or more, it says: "No single thing. It is many small ones." If nothing remains that can be learned, it says so: "Nothing more can be learned before the day."

- **The sentence names a thing and not a way.** Whether a radar, a probe or waiting is the answer is the player's to find.
- **Two sources can hide each other,** when either alone would leave the band wide. Then the sentence names both.

## 8.7 When an update works a band out anew

A new version of the game can hold a better model. A certified Procedure stays certified, its points stay as they were flown, and its bands are worked out again (GDD 14.3).

**What the player sees** is on the page of that Procedure, until its next flight (interface direction, 4.5):

- **The old band as a dotted outline** beside the new one, for each line of the Margin Sheet and each `needs` of its gates, at the plan of its last flight.
- **One line above them:** "Worked out anew with version 2.1. Propellant left: 120 to 210 kg, before 140 to 220 kg." It names the line that moved most, counted in widths of its old band. If more moved, "and 3 more" opens them.
- **If no line moved by as much as its last digit shown,** nothing is said and nothing drawn.
- **If a worst case doesn't clear its limit any more,** that is an alert, and the entry is held: "Suborbital ascent is held. With version 2.1 the worst case of propellant left is 12 kg short." The next flight is then a first (Procedures, 11.6), and one that ends well usually narrows the band enough.

**What is kept for it:** for each certification the center and both edges of each of these lines at the plan of its last flight, and the version that worked them out. When the campaign is opened in a new version, the same plan is worked out again before the clock can start.

- **The outline stays until that text has flown once more on that block** and that run has been taken in (1.2). If two updates come in between, it is still the band of the last flight, because that is what the player remembers.
- **The same happens when a Rule is changed** that the bands depend on, hardware surprises or navigation errors. The line then begins "Worked out anew, because navigation errors are on."
- **The page of an old test never changes.** It shows the band that stood at its gates.

## 8.8 When a flight plan is new

The campaign's budget asks it (CAM 5.5 and its question A3), and so does the player who waits for a band.

**A flight plan is known** when every text on its way through is certified on the blocks it flies, the plan lies inside each of their Envelopes, and each value that the plan gives its texts, and the payload, is within 5% of that of a plan of the same texts that had runs of its own. The day and its weather aren't among them, because the sensitivities carry the band from one to another. **Every other plan is new.** So what may leave by itself can still be new, if its payload is another one.

| Plan | What is worked out |
|---|---|
| Known | Nothing. The last runs serve, moved by their sensitivities to the values of this plan and to what the agency believes today (PRE-M7) |
| New, and not inside every Envelope, or with a text that isn't certified | Its own runs (PRE-M4), done before its Commit can be made |
| New, but inside every Envelope | Its own runs, in the background, done before it leaves. Until then quick runs of a point mass give the path, and the band has the dotted edge |
| Known, after an update or a changed Rule | Its own runs, once (8.7) |

So a delegated flight that repeats the last one costs no band, as the budget assumes (CAM 5.5, rule 3), and one with a payload that is 10% heavier costs one. A gate stores only a finished band.
