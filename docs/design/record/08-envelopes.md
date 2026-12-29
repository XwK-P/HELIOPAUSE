# 8. Envelopes

An Envelope says where a Procedure has been shown to work: on which block, from which Site, with or without a crew, and under which conditions. Inside it the program may start the Procedure by itself. Outside nothing is forbidden, but somebody has to sign or be there.

Who starts a flight, what a waiver asks and what a change to a text costs is in Procedures document 11. This document has what lies under it: the points, the shape, how both are drawn, how a band lies over them, and why a band is wide.

## 8.1 What it is made of

**An Envelope is a list of points and nothing else.** Each point is one clean run on a block. The region around the points follows from them each time it is asked, by the rule of 8.3, so nobody can edit it, and no page stores it.

| Envelope of | Its points | What reads it |
|---|---|---|
| **A certified text on a block** | One for each run that Procedures 11.2 calls certified | The program, before it starts a flight (Procedures, 11.6) |
| **A block** | One for each clean run, whichever text ran and whoever took a control (Procedures 11.2, questions 1 to 4) | The page of the block. No rule reads it |

- **It widens only by a clean run in new conditions** (GDD 5.5; 7.3, item 5). A veteran at the Console, a rehearsal or a calculation widens nothing.
- **It is never a figure.** No page says how much of anything it covers.
- **A vehicle** has the Envelopes of the texts that fly it, one for each text, and no other. Its parts keep their own Heritage (6.2), and the vehicle has a life like any unit (6.5).

## 8.2 What a point holds

**The conditions of 6.6, taken over the text's own part of the flight,** each with a mark that says whether it was read or stands at its mild edge. Then the test and the run, the Site it started from, whether a crew was aboard, the Site it came down at if it did at one, and the numbers that stood in the limits of the text when it flew.

**The list belongs to the text without the numbers of its limits.** A point counts for a plan only if none of the plan's limits is looser than the point's. So a text whose limit was made stricter keeps every point, with no copy of the list, and one with a looser limit has none until it has flown. That isn't "outside": without a point the text isn't certified, and its next flight is a first (Procedures 11.8). Which way is stricter is said there too.

**A test stand has its own list,** the conditions 1 to 6 and the Site. **Everything else has one list,** 7 to 26, whatever the text does. Nobody says what kind a text is, because a condition that a part doesn't touch stands where it asks nothing:

| Condition | Where it stands when the part doesn't touch it |
|---|---|
| `payload-mass` to `surface-wind`, `burn-time` to `touchdown-speed`, `dose-so-far` | At 0 |
| `air-temperature`, `propellant-temperature` | Left out, on both sides of a comparison |
| `age` | It always has a value |
| `nearest-sun`, `farthest-sun` | At 1 au, as long as the part stays within the reach of the Earth |
| `lowest-link-margin` | At 10 dB, which is also its highest value |
| `landing-site`, `site` | None. None matches none, and nothing else |

These values serve this comparison alone. The hidden offset of a unit always uses what the flight really did (PRE-M1).

So the kinds of Procedure differ only in what they touch. This is what each will run into first:

| A text that | Touches | What usually ends its Envelope |
|---|---|---|
| fires an engine on a stand | 1 to 6 | A throttle or a mixture nobody has fired, `longest-run` |
| counts down and loads | `surface-wind`, `air-temperature`, `propellant-temperature` | The season |
| climbs from a pad | `payload-mass` to `starts`, `age` | `wind-aloft`, `payload-mass` |
| burns in space | `payload-mass`, `peak-acceleration`, `burn-time`, `starts`, `age` | `starts`, on an engine that has never lit twice up there |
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

The rule is PRE-M9's: a plan is inside when its *novelty* is 0.25 or less, where milder values count as covered. Site, crew and landing Site must be the same as in a stored point, and points that differ in one of them aren't looked at.

**How far a condition has been shown** is one number for each condition, and all pages print the same one: the furthest value at which a plan would still be inside if everything else were as in one of the stored runs. The largest such value over all stored runs counts, or for a condition without a harsher side the largest and the smallest. It is rounded toward the safe side at the last digit shown.

**What lies outside** is named, never only stated. The list is the shortest that is true:

1. If no point has the plan's Site, crew or landing Site, that is named first, with both names. The rest is compared with the points there are.
2. For each stored run, put conditions of the plan back to the value of that run, each time the one that lowers the novelty most, until the plan would be inside. Of equal ones take the lower number of 6.6.
3. Of the lists that come of it, the shortest is shown. Of equal ones it is that of the nearest run, which is the one that gives the plan the smallest novelty, and then that of the older run.

**Two sentences say it:**

| When a named condition of the plan is | Sentence |
|---|---|
| further out than it has been shown | "{Condition} {planned}, shown up to {value}." Where lower is harsher: "shown down to {value}". Without a harsher side, whichever side it is on |
| within what has been shown, beside one that is further out | "{Condition} {planned} and {condition} {planned} are inside alone, and not together with it." |
| within what has been shown, and so are all the others | "Small steps add up: each value alone is inside, all together aren't. Compared with flight {number}, {condition} {planned} and {condition} {planned} add the most." The flight is the one that the list comes from |

An example. The ascent of the first hop has been flown clean three times without a crew:

| Condition | Flight 1 | Flight 2 | Flight 3 | Shown |
|---|---|---|---|---|
| Payload over design payload | 0.60 | 0.60 | 0.80 | up to 0.96 |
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
| Heavy and windy | 0.98, 0.72, 0.78, 27, 4.5, 292 | "Payload 0.98 of the design, shown up to 0.96. Wind aloft 27 m/s and highest acceleration 0.78 of its limit are inside alone, and not together with it." |
| A little of all | 0.68, 0.78, 0.76, 25, 5.5, 299 | "Small steps add up: each value alone is inside, all together aren't. Compared with flight 1, payload 0.68 of the design and highest acceleration 0.76 of its limit add the most." |

[check_envelopes.py](checks/check_envelopes.py) works these out and can be read as the rule in 60 lines.

**On record** a condition that made a waiver necessary has the planned value and the value up to which it was shown (3.4). If the planned value lies within what has been shown, small steps have added up.

## 8.4 The page

A certified text has one page for each block it is certified on, in Heritage. From top to bottom:

1. **The head:** "Suborbital ascent, on block 1 of First Hop. From Cape Canaveral, nobody aboard. 3 clean flights, the last on 4 March 1953." If it is certified from two Sites, or with and without a crew, each has a tab, because no point of one counts for the other.
2. **One row for each condition,** in the order of 6.6, with its name, a scale, and the words "Flown at 8 to 21 m/s, shown up to 29". On the scale stand the stretch that has been shown, a dot for each run, and the plan if one is open. The scale begins at the mildest value on it and ends one length scale past whatever lies furthest. Conditions that nothing has touched are one line: "Not touched: heating, touchdown, distance from the Sun."
3. **The map of two conditions** (interface direction, 4.5). The player picks two rows, and the page draws the region in which a plan would be inside if all its other conditions were those of the open plan, or without a plan those of the last run. Each run is a dot. Outside the region stand the axes and the runs that cover nothing, and no more. At first it shows the two conditions in which the plan is furthest from the nearest run, counted in length scales, or without a plan the two in which the runs differ most.
4. **What isn't covered,** with the sentences of 8.3, if an open plan lies outside.
5. **The runs,** a line for each: date, test, the word of Procedures 11.2 with its reason, and "Nobody saw …" for each condition that wasn't read.

- **Runs that certified nothing** are on the page too, as solid dots of half the size. A run in which a unit was lost has the mark of a loss. They cover nothing, and the player sees why the region ends before them.
- **A run that gave way in the list of 32** (PRE-M9) keeps its line and its dot, drawn at half the size with "covered by the flight of 9 May". The region doesn't grow with it any more.
- **The region has no color of its own** and no word such as safe. It is drawn as what was measured is drawn, because that is what it is.
- **It is read aloud** as its rows, one sentence each, and the map isn't needed for anything.

## 8.5 How a band lies over it

The Envelope says where something was shown. The band says what is expected there. On the page of 8.4 the player can lay one over the other: across, one condition; upward, one line of the Margin Sheet, at first the one that is closest in the worst case. The picture has the center of the band, its two drawn edges, the limit, and under the axis the stretch that has been shown.

**It answers one question: how far can I go before somebody has to be there?** Three stretches follow from it, and they stand under the axis in words:

| Stretch | Where | Words |
|---|---|---|
| 1 | Inside, here and in the Envelope of every other text on the way through (Procedures 11.2), and the worst case clears every line | "leaves without you" |
| 2 | Outside, and the worst case still clears every line | "with your signature". Until waivers are built, which release 1 brings, "only with you" |
| 3 | The worst case doesn't clear, or a text on the way through isn't certified | "only with you" |

- **Which conditions can be laid across:** those that a plan or a day sets, which are 1 to 6, `payload-mass`, `wind-aloft` to `starts`, and `age`. The others follow from the flight and can't be turned alone. Their rows say "follows from the plan".
- **How it is worked out:** at nine even steps along the scale. The center moves by the sensitivity of the last prediction (PRE-M7), and the edges widen by the rule that carries a lesson to other conditions (PRE-M3). All other values stay those of the open plan, or of the last run. The band has the dotted edge and the tag of an answer that isn't worked out (interface direction, 7.4) as long as one of its steps lies more than 5% from a value for which runs were made, by the same rule as on the Bench (BEN 2.2).
- **All lines count for the words.** If another line than the drawn one ends a stretch, or another text, its name stands at the end: "only with you, because of the battery".
- **Often the band hardly widens,** because only thrust, drag, the shield's conductivity and wear depend on the conditions (PRE-M1). Then the Envelope ends long before the worst case does. That is the usual reason for a waiver, and the picture shows it.
- **On an instrument** nothing more is drawn. The band is wider there by itself when a plan lies outside.

## 8.6 Why is this band so wide?

Every band can be asked that, at every Console, on the Bench, in the planner and in the Atlas (CAM 1.2). The answer names what the agency hasn't measured or flown. It never names what to build.

**A band's sources** are the groups of hidden inputs that the prediction already has (PRE-M2, PRE-M4), each with what would tell it. For each source the question is: how wide would the band be if this one thing were known exactly? That takes no new run. With `P` the covariance of everything uncertain, `j` the sensitivities of the drawn quantity (PRE-M7) and `g` the entries of one group, the variance that is left is

`V(g) = jᵀ (P − P[:,g] · P[g,g]⁻¹ · P[g,:]) j`

and the band shrinks by the factor `√(V(g) / V)`, with `V = jᵀ P j`.

- **`P` holds everything uncertain:** the belief about the agency's own machines, the estimates of the worlds, and the weather and loads of the day. Without the last, every source would seem to narrow the band more than it does. Whatever doesn't act on this flight stays in `P` with 0 in `j`, such as what one stand gets wrong. Otherwise "only one stand has measured it" could never come out.
- **If the band came from runs** (PRE-M4) and not from sensitivities (PRE-M7), `j` is the slope of a straight line through the runs, for the entries of that group.
- **Rival explanations of the Atlas** are drawn as branches of their own (PRE-M4). Within a branch the formula holds. If more than one branch is drawn, the source that tells them apart is named before any other: "{Quantity} of {world}: firm ground or deep dust, never measured."

| Source | Sentence |
|---|---|
| The offset of a block that has no test | "No firing of block 3." / "No flight of block 3." |
| The offset of a unit | "Engine number 11 has not been fired." |
| Conditions far from every test | "Nothing flown at a wind aloft above 21 m/s." |
| One stand or station behind all tests | "Only one stand has measured it." |
| Wear | "No wear of an engine of this kind has been measured." |
| A quantity of the Atlas (9.3) | "{Quantity} of {world}: no data." / "published, never measured." / "measured once, by {unit}." |
| A forecast | "No weather observations over the ocean." / "Nothing watches the Sun." |
| Where the vehicle is | "No station hears it from 3:10 to 8:40." |
| The weather of the day, how one unit differs from the next, the noise of a burn | "The wind of the day. The balloon tells it." These can't be learned earlier, so they are no gap |

**When it stands there without being asked.** One sentence, in small type at the band's figure, in two cases:

- **The band is wide:** knowing everything that can be learned would at least halve it. This is all that "wide" means here. The sentence names the source that does so alone, or else the fewest that do it together, at most three.
- **The band costs something:** its bad edge is past a limit, or it makes a flight a first or needs a waiver. Then the source that would narrow it most is named, even if it wouldn't halve it.

**When asked** there are up to three sources, the largest first, each with what it would leave: "Miss distance ±3,100 km. The distance of Jupiter: published, never measured. Known, it would be ±240 km." (The figures are only an example.) Sources that would take off less than a tenth aren't listed. If nothing remains that can be learned, it says so: "Nothing more can be learned before the day."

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

- **The outline stays until that text has flown once more on that block** and the result is kept. If two updates come in between, it is still the band of the last flight, because that is what the player remembers.
- **The same happens when a Rule is changed** that the bands depend on, hardware surprises or navigation errors. The line then begins "Worked out anew, because navigation errors are on."
- **The page of an old test never changes.** It shows the band that stood at its gates.

## 8.8 When a flight plan is new

The campaign's budget asks it (CAM 5.5 and its question A3), and so does the player who waits for a band.

**A flight plan is known** when every text on its way through is certified on the blocks it flies, the plan lies inside each of their Envelopes, and each of its values is within 5% of a plan of the same texts that had runs of its own. **Every other plan is new.** So what may leave by itself can still be new, if its payload is another one.

| Plan | What is worked out |
|---|---|
| Known | Nothing. The last runs serve, moved by their sensitivities to the values of this plan and to what the agency believes today (PRE-M7) |
| New, and not inside every Envelope, or with a text that isn't certified | Its own runs (PRE-M4), done before its Commit can be made |
| New, but inside every Envelope | Its own runs, in the background, done before it leaves. Until then quick runs of a point mass give the path, and the band has the dotted edge |
| Known, after an update or a changed Rule | Its own runs, once (8.7) |

So a delegated flight that repeats the last one costs no band, as the budget assumes (CAM 5.5, rule 3), and one with a payload that is 10% heavier costs one. A gate stores only a finished band.
