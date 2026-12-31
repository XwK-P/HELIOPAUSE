# Prediction and explanation

## 1. What this covers

Before a flight, every instrument shows the trace the agency expects, with an uncertainty band around it. After a flight, every failure can be traced back to its physical causes, as far as the evidence allows. This document gives the mathematics for both. It owns the agency's estimate of its own hardware, the bands, the range of conditions in which a vehicle has been demonstrated, the event log, the cause chain, the scoring of possible faults, and the last moment at which a flight could have been saved. Identifiers start with PRE.

**What the player notices.** Weighing the vehicle narrows the band more than a tenth static fire does. A design that copies an old one starts with a narrow band, and a radical one starts with a wide band. The band shrinks as a flight goes well. Once a failure has been detected, its report always names the part and the moment, and better instruments reveal more of what came before.

**Main results**, from [checks/check_15_prediction.py](checks/check_15_prediction.py), which flies an invented suborbital rocket in thousands of simulated campaigns, each with its own hidden truth:

- The 90% band on apogee held the truth in 89.6 to 90.8% of 2,048 campaigns, for each of seven test programs.
- Once a vehicle has been static-fired and weighed, the engine is no longer the main unknown. Nine more fires on the same stand narrow the apogee band by 1.7%, ten fires on ten stands by 7.2%, and firing, weighing and flying a sister unit by 52%.
- A band that is right 90% of the time at each moment is left at some point by 61% of healthy flights. Instruments therefore draw one wider band, which holds the whole trace of every quantity on 99% of healthy flights. Certification, unattended flight and alerts all read that same band ([PRE-M6](#pre-m6-the-drawn-band-and-certification)).
- 26 rehearsal runs, chosen by rule, predict the band's width within 0.3%. Random sampling still misses by 4.7% with 256 runs.
- The mathematics works, but the assumed widths are not yet realistic. Eight Saturn V first stages varied twice as much in propellant flow as our widths allow, and four times less in specific impulse ([section 7](#are-the-widths-right)).

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Belief about hardware, normal in the logarithm of each parameter | F1 | Established [1, 2] | Exact when effects are small. Coverage stays within 1.5 points here. |
| Widths of the starting beliefs | F0 table | Tuned | See the Saturn V comparison. Coverage is unaffected, because truth is drawn from the same table. |
| Band from 2n chosen runs | F2 runs, F1 statistics | Established [3, 4] | 0.3% in width and 2.5% of a half width in center, for smooth responses |
| Band from sensitivities, during design edits | F1 | Established | 2% of a half width after a 5% edit, 35% after a 20% edit |
| Updating the band in flight | F1 | Established | Coverage 88.7 to 91.0% |
| One drawn band for display, certification and alerts | F1 | Established | It held the whole trace on 98.7% and 98.5% of healthy flights, where 99% was intended |
| Cause links | Exact record | Rules chosen by us | Causes with a share below 10% are not shown |
| Last good moment | F2 runs | Definition chosen by us | 0.05 s, if the outcome switches at most once between two marks |

**Left out.** Unequal tails on the band, and overlooked physics. The prediction uses the same equations as the truth, so the agency is wrong only about parameters. Offsets that vary with conditions stand in for errors of theory.

## 3. Models: belief

### PRE-M1 Three kinds of offset

**F1.** Each uncertain parameter $j$ has a nominal value from the design tools. The truth is $\text{nominal}\times e^{x_j}$, with a hidden offset $x_j$. A measurement $y$ adds two more terms:

$$x_{ij}=g_j(\mathbf w,\mathbf z)+u_{ij},\qquad y=x_{ij}+b_s+\epsilon$$

| Symbol | Name | Shared by | Fixed when |
|---|---|---|---|
| $g_j$ | Type offset, spread $\tau_j$ | Every unit of the design | By the campaign seed, as a function of the design |
| $u_{ij}$ | Unit offset, spread $\sigma_j$ | One serial number $i$ | At build |
| $b_s$ | Setup bias, spread $\beta$ | Every test on facility $s$ until it is recalibrated | At calibration, keyed by the facility's serial number |
| $\epsilon$ | Repeat noise, spread $r$ | Nothing | Keyed by facility and start time of the test |

**The type offset never changes, and copying a design can't redraw it.** Testing only shrinks the agency's uncertainty about it. It is a fixed random function of the design variables $\mathbf w$ and of the flight's conditions $\mathbf z$, which are the first 13 conditions of [PRE-M9](#pre-m9-range-of-demonstrated-conditions). Each is divided by a correlation length, the distance over which behavior stays alike:

$$g_j=\tau_j\left[\sqrt{1-\gamma^2} f_{1}(\mathbf w)+\gamma f_{2}(\mathbf w,\mathbf z)\right],\qquad f(\mathbf v)=\sqrt{\tfrac2K}\sum_{k=1}^{K}\cos(\boldsymbol\omega_k\cdot\mathbf v+\phi_k)$$

There are $K=64$ waves [5]. Each component of $\boldsymbol\omega_k$ is a unit normal draw and $\phi_k$ is uniform from 0 to $2\pi$, keyed by campaign seed, family, parameter and $k$. Two points a distance $\delta$ apart then have a correlation of $e^{-\delta^2/2}$. $\gamma$ is ½ for thrust, drag, conductivity and wear and 0 for the rest (Tuned).

| Design variable | Correlation length (Tuned) |
|---|---|
| Engine: ln chamber pressure, ln thrust in vacuum, ln expansion ratio, mixture ratio over best, ln $k_{tech}$ ([PRP-M4](02-propulsion.md#prp-m4-from-choices-to-an-engine)) | 0.5, 1.0, 0.7, 0.15, 0.5 |
| Structure: ln diameter, ln load per area, ln tank pressure | 0.7, 0.7, 0.7 |
| Shape: nose bluntness, length over diameter, flare angle | 0.3, 4, 10° |
| Within a flight, drag: $\ln(1+\text{Mach})$ | 0.35 |
| Within a flight, heat shield: ln heat flux, ln pressure | 0.7, 1.0 |

With these lengths, 10% more chamber pressure keeps a correlation of 0.98 with the old offset, and 65% more keeps 0.61.

**An engine offset reads only the variables of its own part.** A change elsewhere leaves it alone, so an engine with a new nozzle keeps what its tests taught about combustion:

| Offset | Variables |
|---|---|
| Thrust; specific impulse; heat into the wall; tone index | ln chamber pressure, ln thrust, mixture ratio over best |
| Specific impulse, part that appears only at altitude | ln expansion ratio, ln chamber pressure |
| Wear rate | ln chamber pressure, ln thrust, ln $k_{tech}$ |
| Mass of the engine | ln thrust, ln $k_{tech}$ |

The type of injector element is one more variable of all these offsets but the altitude part and the mass. Like-on-like, unlike, coaxial and pintle each have an axis of their own, on which the chosen type stands at $1/\sqrt2$ and the others at 0. Two different types are then one correlation length apart, which keeps 0.61 of the old offset (Tuned).

Different propellant pairs, engine cycles, materials and shield types are separate families with separate functions. A parameter that varies within a flight is stored at up to five knots, with straight lines between them, in truth and belief alike. Drag uses Mach 0.4, 0.9, 1.2, 2 and 4.

**A new block** (a revised design) starts from what tests taught about its relatives. These are the tested blocks of the same family, up to eight of them, for which the belief keeps the type offsets side by side in $\mathbf m$ and $P$. For each offset $j$, let $\mathbf k_j$ hold $e^{-\delta^2/2}$ between the new block and each relative, in the variables that this offset reads, $\mathcal K_j$ the same among the relatives, and $\mathbf c_j=\mathcal K_j^{-1}\mathbf k_j$. With $C$ the matrix that has the $\mathbf c_j$ in its rows, and $D$ diagonal:

$$\mathbf m_{new}=C\,\mathbf m,\qquad P_{new}=CPC^T+D,\qquad D_{jj}=\tau_j^2\,(1-\mathbf k_j\cdot\mathbf c_j)$$

$P$ here is the whole belief of PRE-M3, with the unit offsets and the setup biases, and $C$ has zeros in their columns. The covariance of the new block with everything else in the belief is $CP$. It stays there, so a test of the new block also teaches about its relatives, and the reverse. Its link to the setup biases counts as much: two blocks tested on one stand share that stand's error. A belief that forgot it would lose what a chain of blocks has taught. If each block has 10% more chamber pressure than the last and each is tested once, the sixth would start with 13 times the right spread. A belief that forgot only the biases can even reach a negative variance.

This is the rule by which PRE-M3 carries a lesson to other conditions. With one relative, $\mathbf c_j$ is the single number $\rho_j=e^{-\delta_j^2/2}$. Of relatives closer than 0.05 lengths to each other in the variables of an offset, only the one with the smallest variance in $P$ counts for it, or the oldest of equals. A block that was never tested is no relative. So ten steps of 5% without a test leave the same band as one step of 65%, as they should, because the truth moved just as far. A ninth tested block replaces the one that is farthest from it.

The four parameters with $\gamma>0$ are held in two pieces (PRE-M3). $f_1$ follows the rule as it stands, with $(1-\gamma^2)\tau_j^2$ for $\tau_j^2$. For $\gamma f_2$ each pair of a relative and one of its anchor conditions counts as one relative, with the squared distances in design and in conditions added up and $\gamma^2\tau_j^2$ for $\tau_j^2$. The new block starts with the anchors of the relative that is nearest in the variables of that parameter. Its anchors share what nobody knows yet, so $D$ isn't diagonal there: between anchors $a$ and $a'$ of the new block it holds $\gamma^2\tau_j^2(e^{-\delta_{aa'}^2/2}-\mathbf k_a\cdot\mathbf c_{a'})$.

At half a length, a well-tested relative cuts the starting spread to 55% of a fresh design's, and at one length to 82%.

### PRE-M2 Starting widths

**F0, Tuned.** One standard deviation in percent, for the first block of a family. The status labels are those of the [foundations](00-foundations.md#technology-status). Unit spreads and stand biases of the engine rows follow PRP-M18 in [document 02](02-propulsion.md). Mass and strength follow STR-M3 and STR-M6 in [document 03](03-structures-and-mass.md). The rest are our choices, not measured industry data.

| Parameter | Flown | Ground-tested | Studied | Speculative | Unit spread |
|---|---|---|---|---|---|
| Thrust | 2 | 3 | 5 | 10 | 0.7 |
| Specific impulse | 1 | 1.5 | 3 | 10 | 0.5 |
| Specific impulse, part that appears only at altitude | 0.6 | 1 | 2 | 3 | 0 |
| Dry mass, by growth allowance of 5, 10 or 15% | 2, 4 or 6 | same | same | same | 0.5 |
| Drag coefficient, per knot | 12 | 15 | 20 | 25 | 0.5 |
| Heat-shield conductivity | 10 | 15 | 25 | 35 | 3 |
| Strength over allowable, mean 1.09 | 2.0 | same | same | same | 2.9 |
| Heat into the chamber wall, on $h_g$ of PRP-M6 | 5 | 10 | 15 | 25 | 3 |
| Tone index $S$ of PRP-M10 | 8 | 15 | 20 | 30 | 3 |
| Injector pressure drop | none | none | none | none | 5 |
| Pump efficiency | none | none | none | none | 1 |
| Mixture trim | none | none | none | none | 1.5 |
| Spool time; shutdown impulse | none | none | none | none | 5; 5 |
| Burn rate of a solid motor | none | none | none | none | 0.5 |
| Thrust direction; thrust offset | none | none | none | none | 0.1° per axis; 3 mm |
| Buckling load, plain or stiffened skin, mean 1.54 or 1.23 | 8.5 or 4.5 | same | same | same | 12.3 or 6.6 |
| Wear rate | 30 | 40 | 60 | 80 | 20 |

**Engine rows.** The unit spreads of thrust and specific impulse stand for the throat area and combustion efficiency of PRP-M18, 0.5% each. The rows from injector drop to thrust offset take their spreads from the same model. It gives them no offset shared by the type, so a test of one unit says nothing about the next. They reach the instruments through the engine model. When the injector drop is a quarter of chamber pressure, 5% of it moves manifold pressure by 1%. A mixture trim of 1.5% empties one tank 0.45 s before the other in a 30 s firing ([first static firing](missions/first-static-firing.md)).

Mass growth is drawn once per design, so weighing one unit teaches something about the next. The belief about it is centered 60% of the way into the allowance. The example vehicle uses a plain 3% spread.

**Launch-day conditions** join the uncertain inputs under their own names, and their spread is measured instead of believed once sensors read them: oxygen temperature 0.7 K, fuel temperature 5 K and tank pressure 2% ([PRP-M8](02-propulsion.md)), air density and wind ([AER-M1 and AER-M5](04-aerodynamics-atmospheres-entry.md)).

**Heat and tone.** Wall and coolant temperatures teach the agency about the heat. No instrument reads the tone index, so its band narrows only with the status of the family. That is why a flown family starts at 8%.

**Every other channel** gets its band from the Tuned coefficients behind it, which its own document lists. They join this table when the first vehicle that shows the channel is built. A channel with no named parameter shows its value with the note "no prediction band yet", never a band of zero width.

**The builder and the predictor read the same table.** The generator draws truth from these widths and the agency starts its belief with them. A later change must alter both together, or the bands stop being honest. While the campaign rule "hardware surprises" is off ([FLR-M14](10-failures-and-reliability.md#flr-m14-the-hardware-surprises-rule)), type and unit spreads are zero and every limit sits at its typical value. Bands then hold only weather, loading, wear and navigation.

Design flaws and build defects from [document 10](10-failures-and-reliability.md) are not in this table. The band describes a healthy vehicle.

### PRE-M3 Learning from a test

**F1, Established.** The belief is a mean vector $\mathbf m$ and covariance matrix $P$ over all type offsets, unit offsets and setup biases. A test gives readings $\mathbf y$ with a matrix $H$ that says which offsets each reading feels, and repeat noise $R$:

$$S=HPH^T+R,\qquad K=PH^TS^{-1},\qquad \mathbf m\leftarrow\mathbf m+K(\mathbf y-H\mathbf m),\qquad P\leftarrow P-KHP$$

Work in double precision and average $P$ with its transpose afterwards. Take readings one at a time, so that $S$ is a single number and nothing has to be inverted.

**Why repeating a test teaches little.** Every repeat on a stand carries the same setup bias. For one parameter after $n$ repeats, the variance for the unit and its lower limit are

$$V_n=\left[\frac1{\tau^2+\sigma^2}+\frac1{\beta^2+r^2/n}\right]^{-1},\qquad V_\infty=\left[\frac1{\tau^2+\sigma^2}+\frac1{\beta^2}\right]^{-1}$$

For another unit of the type, after $N$ units with one test each on that stand, the variance is $\left[1/\tau^2+1/(\beta^2+(\sigma^2+r^2)/N)\right]^{-1}+\sigma^2$. The numbers use the specific impulse of a new engine: $\tau$ = 1%, $\sigma$ = 0.5%, and biases of 0.25% each on thrust and flow, so $\beta$ = 0.354%, with $r$ = 0.212%.

| Repeats on one engine, one stand | 1 | 2 | 4 | 10 | 100 | Limit |
|---|---|---|---|---|---|---|
| Uncertainty of that engine, % | 0.387 | 0.363 | 0.351 | 0.343 | 0.338 | 0.337 |
| Uncertainty of the next engine, % | 0.739 | 0.731 | 0.727 | 0.725 | 0.723 | |

Testing different engines once each helps the next one more: 0.645% after 4, 0.620% after 10 and 0.607% after 30.

Four tests on four separate stands give 0.203%. An agency that wrongly treats four repeats on one stand as independent claims that same 0.203%, while its real error is 0.359%.

**What each test measures** (Tuned, except the stand biases from PRP-M18):

| Test | Reads | Setup bias | Repeat noise | Says nothing about |
|---|---|---|---|---|
| Static fire at sea level | Thrust, flow | 0.25% each, per stand | 0.15% | Altitude part, drag, mass |
| Fire in an altitude cell | The same plus the altitude part | 0.35% | 0.2% | Drag, mass |
| Weighing | Dry mass | 0.1%, per scale | below 0.02% | Everything else |
| Wind tunnel | Drag at chosen knots | 3%, per tunnel and model | 1% | Mass, engine |
| Arc-jet sample | Shield conductivity | 8%, per facility | 3% | Unit differences |
| Proof load on the flight article | Strength is at least $L$ | 0.5% on $L$ | none | How much more it can take |
| Test to destruction | Strength of the unit destroyed | 1% | none | Unit offset of the others |
| Flight | Every offset that moves a recorded trace | Tracking and sensor biases from [document 05](05-attitude-guidance-navigation-communication.md) | Weather and load of the day | Offsets that move no trace |
| Inspection in place, by the job `inspect` | Cracks, and wear if there is more than expected | 20%, per unit | 5% | What is hidden inside |
| Teardown, or `inspect` on a lost unit | Wear, cracks | 2%, per Site | 5% | Parts not opened |

A stand also reads chamber and manifold pressure with a bias of 0.5%, temperatures with 1%, and shaft speed (PRP-M18). These narrow the injector, pump and mixture rows of PRE-M2 for the unit tested.

**How far off each reading may be.** One standard deviation, as a share of the reading. What the table above, PRP-M7 and PRP-M18 don't say is a first figure:

| Reading | Setup bias, per stand or scale | Repeat noise | Why |
|---|---|---|---|
| Thrust; flow of both propellants together | 0.25% | 0.15% | The table above |
| Mixture ratio, from the two flows | 0.35% | 0.21% | A first figure: one flow over the other, each off by 0.25% and 0.15% |
| Chamber pressure, each manifold | 0.5% | 0.15% | PRP-M18, noise as for thrust |
| Wall and coolant temperature | 1% | 0.15% | PRP-M18, noise as for thrust |
| Pump speed | none | 0.15% | A counter counts turns and doesn't drift. Noise as for thrust |
| Time to 90% thrust | none | 3% | Every start differs by 0.03 s (PRP-M7), and the first engine takes 1.07 s. An expander, with 0.3 s, gets a figure of its own when the first one comes |
| Shutdown impulse | 0.5% | 2% | Every shutdown differs by that much. The impulse is chamber pressure over rated pressure, summed over time (PRP-M7), so it has the bias of a pressure |
| Dry mass, weighed | 0.1% | 0.02% | The table above, with the most that it allows |

Thrust has its own bias, flow another, each manifold one more, and so on. All readings of one kind on one stand share theirs. A stand's conditions move no offset ([PRE-M9](#pre-m9-range-of-demonstrated-conditions)), so all firings count as made under the same ones.

When a flight is predicted, a ground test counts at its own temperature, burn time and age. Conditions it can't produce, such as wind or dynamic pressure, are taken as those of the planned flight.

**What the crew finds after a firing.** The job `inspect` ([BEN 5.7](../design/articles/05-a-firing.md#57-what-a-firing-costs)) looks at a unit in place, or takes it apart if it was lost ([FLR-M6](10-failures-and-reliability.md#flr-m6-build-defects-inspection-burn-in-and-spares)). What it finds enters the belief when the job is done. It counts for the next test too, even if that one has been started already.

- **In place, the crew reports wear only when there is more than expected.** That is a reading above the 90% range in which the belief expected it. The first look finds this on one sound engine in twenty, and later looks seldom, because what can't be seen stays the same. It is a finding, and the reading enters the belief. Otherwise the crew reports nothing and nothing changes. That leaves the band a little too wide, on the safe side: the 90% range then holds 92 to 93% (PRE-V24).
- **An engine that is taken apart always gives a reading of its wear.** It is a finding if it lies above the 90% range that was expected of it. It is also one if it lies above the center of that range and takes a line of a test that is being got ready past its limit.
- **How a reading enters.** It is the logarithm of the damage $D$ of one engine. In truth a firing $f$ adds $e^{x_f}\Delta D_f$. Here $\Delta D_f$ is what PRP-M11 counts, and $x_f$ is the wear offset of the type under the conditions of that firing plus the wear offset of the unit. The truth counts with the true pressures and temperatures, and the agency with those that its instruments read, or with the planned ones where nothing read them. The belief holds the wear $\hat D=\sum_f\Delta D_f\,e^{m_f}$. The hidden part of a look in place is one more offset, held for each unit like a setup bias. The belief expects $\ln\hat D$ plus its mean of that hidden part, which is 0 until a first reading has entered. The row of $H$ is the mean of the rows of the $x_f$, each weighted by the share of its firing in $\hat D$, with a 1 for the hidden part. For an engine that was taken apart the bias of the Site stands in the place of the hidden part. An overhaul shrinks the parts of $\hat D$ that came before it, and the unit starts with a new hidden part of 20%.
- **The line `wear` of the Margin Sheet** starts from $\hat D$ and adds the next firing at the believed rate. As long as the campaign has brought no such reading from an engine of this family, $\hat D$ is what was counted. The count of rated lives on the page of the unit stays a count.
- **A flaw moves a limit and no offset.** The bands stay those of a healthy vehicle. If a crack of size $a$ in mm makes a part weak, the belief gives the part $k_w=1-a/20$, but no less than 0.2. A limit that guards the strength of this part then stands no higher than $k_w$ times its rated strength $S_A$ (FLR-M4), and the limits of all other parts stay. On the Stand, weak pumps lower `pump-speed`, a weak cooled wall lowers `wall-strength`, and a weak tank shell lowers `skin` and `outside-pressure`. A weak chamber lowers `chamber-pressure`, once $k_w$ times the burst pressure is less than the limit that stands there. If the crack shortens a life, the belief takes that life to be $10X/a$. $X$ is the use it believes in, for wear $\hat D$ after the readings of the same inspection. If this is less than one rated life, the limit of the line that shows this use is multiplied by it. If no line shows it, no limit moves.
- **Every flaw that is found is a finding,** also one that moves no limit, such as a wrong assembly. Other units that may share it get no new number, and for them the finding itself is the warning. Finding no flaw changes nothing, because the bands assume none.
- **What teaches nothing.** How long one bearing lasted says nothing about the next, because lives are drawn one by one (FLR-M2). A life or a strength that was lower than believed is a finding for the Why trace ([REC 4.4](../design/record/04-the-why-trace.md)) and moves no band. The fillings of a tank are counted, so reading its fatigue adds nothing until vehicles are reused and the life of a unit joins the table of PRE-M2. With hardware surprises off (FLR-M14), the crew finds nothing, because every engine wears as counted. A firing made in that state keeps $x_f=0$, in truth and in the belief, also when they are switched on later. The wear of the six engines that were fired before the campaign was not written down, so on the first day the band has the full width of PRE-M2.

An example. Engine number 7 has made its first firing with the supplied plan, which counts as 0.215 rated lives. The expected range ends at 0.43. The crew reads 0.50, so it reports a finding. The bands are those of the sheet, 99%:

| | Nothing found | 0.50 read in place | 0.50 read on a lost engine |
|---|---|---|---|
| Used so far, in rated lives | 0.215 ± 0.20 | 0.41 ± 0.19 | |
| `wear` after a second firing, limit 0.8 | 0.43 ± 0.40 | 0.81 ± 0.37 | |
| `wear` after the first firing of another engine | 0.215 ± 0.20 | 0.33 ± 0.25 | 0.38 ± 0.26 |

The finding takes the second firing of number 7 past its limit. A reading between 0.43 and 0.49 would be a finding too, but would not take it that far. One above 1.7 lies more than 5 standard deviations off. It is a finding that isn't absorbed (see "Out of range" below), so no line moves. The other engine learns part of it. A teardown teaches hardly more about it, because units differ by 20% themselves.

**A proof test gives a one-sided fact**, so it doesn't fit the update above. If the strength belief has mean $m$ and spread $s$ and the part survives load $L$, keep both and store $L$ as a floor. With $\alpha=(L-m)/s$ and $\Phi$ the normal distribution function, the value at probability $p$ is

$$q_p=m+s \Phi^{-1}\left[\Phi(\alpha)+p(1-\Phi(\alpha))\right]$$

For $m$ = 1.50, $s$ = 0.10 and $L$ = 1.40 times design load, the 90% range moves from 1.336 to 1.664 before the test to 1.416 to 1.673 after it. Repeating the test leaves the same range and adds wear.

The lesson for the rest of the type goes through the covariance. Strength is the sum $\mathbf h\cdot\mathbf x$ of a type and a unit offset. With $\varphi$ the normal density and $\lambda=\varphi(\alpha)/(1-\Phi(\alpha))$, give the sum the mean $m'=m+s\lambda$ and variance $v'=s^2[1-\lambda(\lambda-\alpha)]$:

$$\mathbf m\leftarrow\mathbf m+\frac{P\mathbf h}{s^2}(m'-m),\qquad P\leftarrow P-\frac{(P\mathbf h)(P\mathbf h)^T}{s^2}\left(1-\frac{v'}{s^2}\right)$$

In the example, the belief about another unit moves only from 1.500 ± 0.100 to 1.509 ± 0.098.

**Learning from a flight.** Use 16 to 32 readings per flight: speed and altitude at even fractions of each phase, event times, peaks. Compute $H$ and the predicted readings $\mathbf h(\mathbf x)$ from $2n+1$ quick runs around the current best estimate $\mathbf x$, starting at $\mathbf x=\mathbf m$. Then set $\mathbf x\leftarrow\mathbf m+K[\mathbf y-\mathbf h(\mathbf x)-H(\mathbf m-\mathbf x)]$, always with the $\mathbf m$ and $P$ held before the flight. Do this three times, then update $P$ once. Weather and loading of the day join the state as temporary unknowns and are dropped afterwards.

**Carrying the lesson to other conditions.** For the four parameters with $\gamma>0$, belief holds $f_1$ and the value of $\gamma f_2$ at up to four anchor conditions. A flight within 0.25 lengths of an anchor uses it. Any other flight makes a new one, which replaces the oldest when all four are taken. For a new condition $\mathbf z$, let $\mathbf k$ hold $e^{-\delta^2/2}$ between $\mathbf z$ and each anchor, $\mathcal K$ the same among the anchors, and $\mathbf c=\mathcal K^{-1}\mathbf k$. The value at $\mathbf z$ is $\mathbf c$ times the anchor values, plus an unknown rest with variance $\gamma^2\tau^2(1-\mathbf k\cdot\mathbf c)$. The band widens by itself as a plan moves away from what has been flown:

| Lengths beyond a single demonstrated flight | 0 | 0.5 | 1 | 2 | 3 |
|---|---|---|---|---|---|
| Spread for the next unit, over the starting type spread | 0.49 | 0.54 | 0.64 | 0.76 | 0.79 |
| Coverage of the 90% range | 89.7% | 89.9% | 90.0% | 89.9% | 90.3% |
| Coverage if the agency ignores that offsets change with conditions | 89.7% | 86.0% | 78.5% | 69.4% | 67.4% |

**What would a test teach?** $P$ after an update doesn't depend on the readings, so the Bench shows the narrowing beside each available test before it is run. It assumes that the crew finds nothing afterward. If $\mathbf j$ is the sensitivity of a predicted quantity to the offsets, one reading with row $\mathbf h$ lowers its variance by $(\mathbf j^TP\mathbf h)^2/(\mathbf h^TP\mathbf h+r^2)$. In the untested example vehicle, dry mass causes 58% of the variance in apogee, specific impulse 20%, drag 11%, thrust 5%, the altitude part 4%, and load the rest.

**Out of range.** Hold type spreads at 80% at most. Above 20%, use the 128 Sobol runs of PRE-M4, because the response is no longer nearly linear. If a reading lies more than 5 standard deviations ($\sqrt S$) from its prediction, don't absorb it. Log a "reading disagrees with belief" event, because the likely cause is a faulty sensor or a hidden flaw.

## 4. Models: bands

### PRE-M4 Rehearsal runs

**F2 runs.** A rehearsal is a headless flight in a copy of the campaign, with a seed that differs from the real one. Its design offsets, unit differences and hidden limits are drawn from belief, its navigation errors from GNC-M14, and its winds and density from the forecast patterns of [document 04](04-aerodynamics-atmospheres-entry.md#forecast-errors-for-document-15) and the world estimates of [document 14](14-world-knowledge.md), at most six patterns each. If document 14 holds several explanations of a world with a weight of 5% or more, fly one set of runs for each and draw them as named branches.

**Default: $2n$ chosen runs.** Order the $n$ uncertain inputs into a vector with mean $\boldsymbol\mu$ and covariance $C=LL^T$. With $\mathbf e_k$ the unit vector along input $k$, fly the runs

$$\boldsymbol\mu\pm\sqrt n L\mathbf e_k,\qquad k=1\ldots n$$

The plain average of the runs is the center and their mean squared deviation is the variance. These are the points of the cubature filter [3], a relative of unscented sampling [4] whose weights are all equal and positive. The runs lie $\sqrt n$ spreads from the center, which is 3.6 for the 13 inputs tested here and 4.9 for 24. If that distance alone pushes a run over a limit, use the sensitivities of PRE-M7 with steps of one spread instead, which cost the same number of runs and missed the band width by 0.6%. Limit $n$ to 24: rank inputs by their share of variance in the instruments shown and hold the rest at their mean, provided that they add less than 1% together.

| Method, 13 uncertain inputs | Runs | Error in band width | Error in center, in half widths |
|---|---|---|---|
| Random | 256 | 4.7% | 4.8% |
| Even-spread random (scrambled Sobol [6]) | 128 | 1.6% | 2.5% |
| Chosen points | 26 | 0.3% | 2.5% |

Errors are root mean square over four outputs, against 65,536 runs. The half width of those is half the distance from their 5th to their 95th percentile. That of all others is 1.645 standard deviations, because no run here takes another branch.

**A firing on a stand** needs no other method. The test fires the engine of the [first static firing](missions/first-static-firing.md) for 30 s with the loads and tank pressures of the [supplied plan](../design/articles/05-a-firing.md#54-the-plan). It has these 14 uncertain inputs and no others:

- **Type and unit:** thrust, specific impulse and heat into the wall, with the spreads of PRE-M2 for a type that has flown.
- **Unit alone:** injector drop, pump efficiency, mixture trim, spool time and shutdown impulse, also from PRE-M2.
- **The day:** oxygen temperature 0.7 K, alcohol temperature 5 K, each tank's pressure 2%, and each load 0.3% (Tuned).

The 28 chosen runs miss the width by 0.2%, 128 Sobol runs by 1.9% and 256 random runs by 4.7%, against 16,384 runs. Half widths are measured as above. The errors are root mean square over ten values: thrust, chamber pressure and both flows at half time, the throat wall and the oxygen pump's suction margin at cutoff, what is left in each tank, the time to 90% pressure and the shutdown impulse. For the Sobol and the random runs they are also over 16 sets with different seeds. PRE-V25 asks the same of the game's own engine. There 4,096 Sobol runs are enough to compare with, because the width between their percentiles is within 1% of the reference. A firing on the Bench can have up to 24 uncertain inputs, and then 48 chosen runs and one at the mean.

**Branches.** The chosen points assume that outputs respond smoothly. If any run has a different sequence of events from the others (an engine cut early, a limit crossed, another guidance branch), switch to 128 Sobol runs and group them by sequence. In each group of 20 or more, take the 5th and 95th percentiles, at rank $p(N+1)$ of $N$ runs, as the moment band, and put the drawn edges $f_{99}/1.645$ times as far from its middle ([PRE-M6](#pre-m6-the-drawn-band-and-certification)). Show the largest group as the band and the others as named branches. A group under 20 is named without a band.

As a test, the example vehicle was given a commanded cutoff at 1,680 m/s, with a 0.1% error in navigated speed. In 30% of the campaigns the propellant ran out first. The apogee band was ±0.78 km after a commanded cutoff and ±7.2 km after running dry, with 91.4% and 90.2% coverage. The drawn edges held 99.9% and 99.8%.

**Failures inside rehearsals.** Because hidden limits are drawn too, some rehearsals fail. Remove those runs from the band. Report each mechanism as a named threat with its smallest margin, for example "pump inlet pressure comes within 4% of its limit near the end of the burn". Never report how many runs failed, because that is a reliability percentage.

**On the Bench** the runs of a firing plan switch off the breaking, and nothing else. A tank still runs dry, a pump still races, though only up to its burst speed (PRP-M7), and a wall still heats past its limit. Otherwise a design past a limit would leave no run to draw, just when the player needs the picture. The trace goes on past the crossing, and the limit it crossed is the named threat. Crossing a limit therefore doesn't make another sequence of events here. An early cutoff, a pump that races or a dry tank does. One more run has every input at its mean. The figures that the Bench prints come from that run, while each band stays centered on the average of the others.

**Quick runs.** Point-mass flight with attitude held on its program, stepped with a fourth-order Runge–Kutta method at up to 1.5 s and landing exactly on each event, reproduced a converged run within 0.002% in apogee and 0.003% in peak dynamic pressure. Quick runs serve sensitivities, learning from flights and large design edits. Bands on temperatures, tanks, control and loads need full runs with the step sizes of the [foundations](00-foundations.md#5-step-sizes).

### PRE-M5 Lining up by event

**F1.** Compare runs at the same point of the flight, not at the same clock time. A flight is divided by its events (ignition, liftoff, staging, shutdown, apex, chute, contact), and each trace is stored against the fraction $s$ from 0 to 1 of its phase, with 64 even samples per phase. Event times get bands of their own.

Burnout in the example falls between 85.3 and 92.5 s in 90% of flights. Lined up by the clock, the 90% band on acceleration is therefore 64 m/s² wide around burnout, covering both full thrust and free fall. Lined up by event, it is never wider than 8.0 m/s².

**Live display.** Until a phase ends, its fraction isn't known. Draw the band ahead using the center run's phase length, and the next event as a time window. A reading at time $t$ since the last event is compared with every stored run at that same $t$, never with the stored fraction ([PRE-M8](#pre-m8-updating-in-flight)). When the event is observed, restart the comparison from it. If the window passes without it, log "event overdue". An event counts when a sensor reports it, never when only the truth knows it.

### PRE-M6 The drawn band and certification

**F1.** With center $c$ and standard deviation $s$ for one channel at one point of the flight:

| Band | Limits | Means | Used for |
|---|---|---|---|
| Drawn band | $c\pm f_{99}s$ | 99% of healthy flights stay inside on both sides, on every displayed quantity, for the whole flight | The band on every instrument, certification, unattended flight, gap events and alerts |
| Moment band | $c\pm1.645s$ | At any given moment, 90% of healthy flights are inside | Testing the predictions. A display may shade it inside the drawn band, without an edge |

The **bad edge** of a quantity with a limit is the drawn edge on the side of that limit. Coverages and half widths in this document are those of the moment band unless the text says otherwise.

A flight has many chances to step outside. The example has 131 predicted values: 32 samples of the burn on each of four traces, the apogee, the peak dynamic pressure and the burn time. Only 39.4% of healthy flights stayed inside all their moment bands. The factor $f_{99}$ came out at 3.42, and 98.7% of flights kept to it. Vehicles with more channels need a larger factor, so compute it for each flight plan. It grows slowly: with 8 samples per trace it was 3.35. For the firing of PRE-M4 it is 3.62, over 864 values of the start, the burn and the shutdown, and 98.8% of 4,096 healthy firings kept to it.

**What one edge costs.** The drawn edge lies 2.1 times as far out as the moment band. It is about 30% wider than an edge that 90% of flights keep to, and 7% wider than one that guards only the bad side of quantities with a limit. A small fault therefore shows later, or not at all ([PRE-M8](#pre-m8-updating-in-flight)).

To find the factor, keep the $2n$ runs as deviations from the center divided by $\sqrt{2n}$, one row per run and one column per channel and sample. Divide each column by its $s$, and multiply 20,000 fixed vectors of $2n$ unit normal draws by the result. The 99th percentile of the largest absolute value in each product is $f_{99}$. A drawn band adds the instrument's own error, $\sqrt{s^2+\sigma_{sensor}^2}$, because it is compared with a reading.

**Certification.** A commit gate is a point that the flight passes only on a "go", and the first one, which starts the flight, is the Commit. The limits that count are those of every commit gate and those on the vehicle's margin sheet, the list of its limits and the margin to each. A flight certifies its procedure when both of these hold:

1. The procedure reached its own stated end, and no commit gate was passed on an override.
2. No quantity that a limit depends on was worse than the bad edge of the band shown at the last commit gate passed before that part of the flight. Store the band at each gate for this, because the live band follows the readings. Better than predicted is fine.

One clean flight is enough, for a narrow range of conditions ([PRE-M9](#pre-m9-range-of-demonstrated-conditions)), and more clean flights widen that range. For a flight to run unattended, the bad edge itself must also clear every limit in that flight's conditions. Wide bands certify easily but then block unattended flight, so a vague prediction gains nothing.

A vehicle that came out worse than the bad edge and survived was lucky. It isn't certified, and its band widens: before learning from the flight, multiply the covariance of the type offsets that the quantity feels by 4 (Tuned). If the widths of PRE-M2 are right, only 0.03% of flights escape in this way. If the true spread is 1.5 to 3 times the table's, the next unit then lies inside its 90% band in 89 to 90% of cases, against 68 to 84% without the rule (PRE-V23).

### PRE-M7 Instant feedback while designing

**F1.** For each channel, sample and event time, store the center $c$, the sensitivities $J$ to the $n$ hidden offsets, and the sensitivities $J_p$ to the design values on screen. All come from two runs per input. When a design value changes by $\Delta\mathbf p$:

$$c'=c+J_p\Delta\mathbf p,\qquad s'^2=\sum_k(J L\mathbf e_k)^2$$

$J$ is held fixed, and $L$ changes only when belief does. The linear band's half width was within 0.6% of the reference.

Raising propellant by 5% and dry mass by 2.5% put the linear center 0.02 half widths from the exact one. Edits twice and four times as large put it 0.09 and 0.35 off.

Start new quick runs in the background when any design value has moved more than 5%, and at once if the edit adds, removes or reorders an event. Until they finish, draw the band dashed.

**Which unknown makes a band wide.** The same sensitivities tell how wide a band would be if one group $g$ of hidden inputs were known exactly, such as the type offsets of an engine or the density of an atmosphere. That takes no new run. Let $P$ be the covariance of everything uncertain: the belief of PRE-M3, the world estimates, and the weather and loads of the day. $P_{\cdot g}$ holds its columns of the group, $P_{g\cdot}$ the rows and $P_{gg}$ both. With $\mathbf j$ the sensitivities of the quantity, the variance that is left is

$$V_g=\mathbf j^T\left(P-P_{\cdot g}P_{gg}^{-1}P_{g\cdot}\right)\mathbf j$$

and the band shrinks by the factor $\sqrt{V_g/V}$, where $V=\mathbf j^TP\mathbf j$.

- $\mathbf j$ has a 0 for what doesn't act on this flight, such as the setup bias of a stand, but $P$ keeps it. Knowing that bias would sharpen what its firings said about the engine, and so narrow the band. Entries that are already known exactly are left out of the group.
- If the band came from the 128 runs of PRE-M4, $\mathbf j$ is the slope of a straight line through those runs whose sequence of events is the one shown.
- Rival explanations of a world are branches of their own (PRE-M4), and the formula holds within one. When more than one branch is drawn, name what would tell them apart before anything else.
- The parts of several groups don't add up to the whole, because tests tie the groups together. Each figure is also the best case: a real test leaves more than exact knowledge would.

### PRE-M8 Updating in flight

**F1.** Early readings narrow the rest of the band without new runs, because the stored runs show how early and late values move together. For any channel at any time, let $\mathbf d$ hold its deviations in the $2n$ runs divided by $\sqrt{2n}$, plus one entry for each bias that several readings share, such as a gauge's, equal to that bias's spread for its own readings and zero otherwise. Keep a vector $\boldsymbol\eta$ (zero at the start of the phase) and a square matrix $T$ (identity) of the same size. For a reading $y$ with noise $\sigma$ at time $t$ since the last event, evaluate every stored run at that $t$, letting runs that have passed the next event use their next phase. Then:

$$\mathbf a=\frac{T\mathbf d}{\sigma},\quad q=1+\mathbf a\cdot\mathbf a,\quad \boldsymbol\eta\leftarrow\boldsymbol\eta+T^T\mathbf a \frac{y-c-\mathbf d\cdot\boldsymbol\eta}{\sigma q},\quad T\leftarrow T-\frac{1-1/\sqrt q}{\mathbf a\cdot\mathbf a} \mathbf a (T^T\mathbf a)^T$$

Any other channel now has center $c+\mathbf d\cdot\boldsymbol\eta$ and spread $|T\mathbf d|$. Feed in navigated speed and altitude, tank level and any slow, trusted channel once every 5 s, never the truth. Comparing with the runs at the same burn fraction instead would need the final burn time, which nobody knows yet. That mistake drops coverage to 72% at half burn.

| Point in the flight | Apogee half width, speed and altitude read | Coverage | With a tank gauge (0.3% bias) | Coverage |
|---|---|---|---|---|
| Before launch | 9.81 km | 90.1% | 9.81 km | 90.1% |
| 1/4 of the burn | 9.24 km | 89.6% | 8.85 km | 89.7% |
| 1/2 | 6.51 km | 89.7% | 5.76 km | 88.7% |
| 3/4 | 5.66 km | 91.0% | 4.12 km | 89.5% |
| After burnout, new runs | 0.16 km | 90.1% | | |

What remains late in the burn is mostly how long the engine will still run. A tank gauge narrows that, and a commanded cutoff nearly removes it. **When an event is observed, start new quick runs** from the estimated state and the updated belief, and set $\boldsymbol\eta$ and $T$ back.

**When something goes wrong,** the display must not give away what the sensors have not seen.

1. An undetected fault changes nothing in the band. The live trace walks out of it. When a trace stays outside the drawn band for 0.5 s, log a gap event and stop updating from that channel, or the band would follow the fault and hide it. For channels that sense the world, the warning of [WLD-M9](14-world-knowledge.md) is logged as a gap event too. With that delay, the factor $f_{99}$ from launch still serves the narrowing band. When three traces were checked every second of the burn, 11% of healthy flights had at least one reading outside, and 0.6% raised a gap event.
2. The narrowed band is also the better alarm. In an otherwise average vehicle that loses thrust at half burn, acceleration raised the gap event after 0.5 s for losses of 3% or more. A 2% loss didn't show before burnout, though an edge that 90% of flights keep to would have caught it after 1.1 s. With the band left as it was at launch, a 5% loss took 18.7 s and a 3% loss didn't show.
3. When a sensor, the crew or an automatic system identifies the fault, freeze the old band and draw it faded as "the plan". Start new quick runs from the estimated current state with the fault included, then full runs if the next decision point is far enough away. If [PRE-M13](#pre-m13-naming-the-fault) lists several candidates, give each its own runs and draw the envelope of their bands.
4. Until new runs finish, show the estimated trace without a band and the words "prediction being recomputed".

### PRE-M9 Range of demonstrated conditions

**F1, Tuned limits.** The range says where a vehicle block and a procedure have been shown to work together. A flight can run unattended only inside it. Each pair stores up to 32 certifying flights (PRE-M6), each as a point in the 17 measured conditions below, divided by their length scales. They are taken over the part of the flight that this procedure ran. What adds up over a life, such as burn time, starts and dose, is taken at the end of that part.

| Condition | Length scale | Harsher is | Moves a hidden offset |
|---|---|---|---|
| Payload mass over design payload | 0.3 | higher | yes |
| Peak dynamic pressure, peak acceleration, each over design limit | 0.15 | higher | yes |
| Wind aloft, surface wind | 15 m/s, 4 m/s | higher | yes |
| Air temperature at launch, propellant temperature | 12 K, 5 K | neither | yes |
| Burn time and starts of the engine in its whole life so far, each over design life | 0.25 | higher | yes |
| Peak heat flux, total heat, each over design value | 0.2 | higher | yes |
| Touchdown speed over design limit | 0.2 | higher | yes |
| Time since launch or refurbishment in days, natural logarithm. Less than 1 day counts as 1 | 0.7 | higher | yes |
| Smallest distance from the Sun in au, natural logarithm | 0.25 | lower | no |
| Largest distance from the Sun in au, natural logarithm. More than 10 au counts as 10 | 0.25 | higher | no |
| Lowest margin of the radio link while a report was due. More than 10 dB counts as 10 | 3 dB | lower | no |
| Radiation dose so far over the dose that the electronics are rated for | 0.25 | higher | no |
| Crew aboard, yes or no | must match exactly | | |
| Site that it starts from | must match exactly | | |
| Site where it comes down | must match exactly | | |

**The first 13 conditions move hidden offsets** ([PRE-M1](#pre-m1-three-kinds-of-offset)). The next four are for flights that go far out or last for years, and decide only whether a flight counts as demonstrated. A vehicle that stays near the Earth is at 1 au. Beyond 10 au sunlight adds less than a tenth of a warm probe's heat, so going farther asks nothing new of a probe with its own generators. One that lives on solar arrays has its power on the margin sheet, and that has to clear its limit in any case (PRE-M6). The weaker signal is in the link margin. The signal also takes longer to arrive, but that time is known exactly, so no flight has to show it.

**What must match** doesn't enter the distance. A flight is compared only with stored flights that have the same two Sites and the same flag for a crew. So flights without a crew never cover the first flight of a procedure with one, and flights from one Site never cover the first from another, whose water, gas and weather are its own. A landing at one Site shows nothing about another either, with other ground, air and guidance. Two Sites are never one, even on the same coast. A stored flight also doesn't count for a plan if a limit in the text of the procedure is looser now than it was on that flight.

**One list serves everything that flies,** so nobody has to say what kind a procedure is. A condition that its part of the flight didn't touch stands where it asks nothing. That is 0 for payload, loads, winds, wear, heat, touchdown and dose, 1 au for both distances and 10 dB for the link. The two temperatures are left out for all flights when the plan has none, for example because its day isn't fixed. When the plan has one, a stored flight that never read it isn't compared. The time since launch or refurbishment always has a value. These stand-ins serve only this comparison and never the hidden offset. A part that starts away from any Site, or ends in a splashdown or a landing away from one, has no Site there. It is compared only with flights that have none there either.

**Novelty** $\nu$, from 0 to 1, is the share of the condition-dependent offset that the demonstrated flights leave unknown at a new point $\mathbf z$. With $\mathbf k$ and $\mathcal K$ as in PRE-M3, taken over the stored flights, and $E$ the identity matrix, and with all 17 conditions counted as if they moved the offset:

$$\nu(\mathbf z)=1-\mathbf k^T(\mathcal K+0.05 E)^{-1}\mathbf k$$

A point is **inside the range** when $\nu\le0.25$ (Tuned).

Along one condition, the range reaches 0.49 lengths beyond a single flight, which is 7 m/s of wind aloft, 13% farther from the Sun or 1.5 dB of link margin. It reaches 0.53 lengths beyond ten identical ones and 0.58 beyond three flights one length apart. Two flights join into one unbroken range if they are at most 1.71 lengths apart. Small differences add up: a flight that is 0.25 lengths off on each of five conditions has $\nu$ = 0.30 and is outside.

**Milder conditions count as covered.** For conditions where harsher is higher, also compute $\nu$ at the points obtained by raising $\mathbf z$ to each stored flight's harsher values. Where harsher is lower, lower $\mathbf z$ instead. Use the smallest result. This decides only whether a flight counts as demonstrated. It doesn't narrow the band.

**When the list is full,** the flight that the others cover best is dropped, be it a stored one or the new one. That is the one with the smallest $\nu$, milder conditions counted as covered, and of those within $10^{-9}$ of the smallest the oldest. Here $\nu$ is taken against the other flights that count wherever this one counts: the same Sites, the same flag, and no limit in the text of the procedure stricter than its own. Without any such flight it is 1. So a flight under looser limits can cover one under stricter limits, but never the reverse. Dropping one of the two flights that lie closest to each other would be simpler, but it loses much more of the range when the flights are far apart.

**A procedure for a test stand** has other conditions, which decide only whether a firing counts as demonstrated and move no offset:

| Condition | Length scale | Harsher is |
|---|---|---|
| Lowest thrust over rated | 0.15 | lower |
| Highest thrust over rated | 0.10 | higher |
| Mixture ratio over best | 0.05 | neither |
| Longest run over design life | 0.25 | higher |
| Lowest pressure at each pump inlet over the lowest it was designed for | 0.15 | lower |
| Site of the stand | must match exactly | |

## 5. Models: the record and its explanation

### PRE-M10 Event log

**Exact record.** Each event takes 56 bytes and is never edited. The log covers the whole life of a serial number, from design decision to scrapping, because causes often lie on the ground.

| Field | Type | Meaning |
|---|---|---|
| time | 64-bit integer | 100 ns ticks from J2000 TDB |
| id | 32-bit | Order within the campaign's log |
| object | 32-bit | Serial number of the unit, vehicle, Site or person that it happened to |
| component | 32-bit | The part of it, or the sensor: its name in 24 bits, and in 8 bits which one of several |
| type | 16-bit | From the [event table](#event-types) |
| quantity | 16-bit | Which quantity, and through it the unit: a number from 1 to 9,999 in a list that is frozen like the event types, or a fault (below the event types) |
| value, limit | 64-bit real each | Value at the event and the limit that it met |
| expected | 32-bit real | Center of the prediction at that moment |
| first link, number of links | 32-bit, 8-bit | Where its causes are stored |
| severity, regime, flags | 8-bit each | Severity: 0 for the record only, 1 limit passed, 2 part failed, 3 unit lost, 4 several units or the vehicle lost, 5 person hurt, 6 person died. Flags: known when made, automatic, crewed, on the ground, two bits for the kind of limit, this row ends a state, this row stands for several |
| words | 8-bit | Which of the sentences of its type holds, such as lit, did not light, spiked |
| detail | 24-bit | A name from the campaign's list of names: a step, a gate, a value of a plan, a job, a phase, a cause. A name gets its number when the World takes the event in. In a rehearsal or a flight job the event carries the name itself |

The design document on the Record fixes the numbers behind these fields: the words of each type, the names, what each type holds in value, limit and expected, and which type may cause which.

**The kind of limit** says what may be printed. 0 is a limit that the agency knows and 1 one that a gate or a rule set, and both are always printed. 2 is the unit's own limit, which is printed only once that part itself has been tested or opened. 3 means that there is no limit. The rule holds for everything that a script or a query can read, and not only for what is printed. No instrument knows a unit's own limit. So when one is passed and nothing breaks, no sensor observes that, and the event stays hidden until the part is tested or opened. When the part breaks, the break is observed, and the reading at that moment is honest evidence of what it could bear. Where a limit may not be printed, or there is none, the sentence leaves out the clause that names it, with or without square brackets: "The shaft speed of the pumps reached 14,300 rpm". A replica is another unit with a limit of its own, so its number is printed as the replica's.

**What lasts has a row that starts it and a row that ends it.** The row that ends a state carries a link of the kind "ends" to the row that began it. At a crossing the value equals the limit, which says nothing. So where the quantity has a limit, the row that ends the state holds the worst value. That is the truth and isn't shown. Its observation holds the worst value that the sensor read, and that is the {value} in the sentence of the row that began the state. While the state is open, it is the worst that the sensor has read so far. Such a state ends when the quantity has been back inside its limit for 1 s (Tuned), and the row is written, and dated, when the second is up, because ids follow time. If the part fails or the test ends first, the state ends at that moment, and the row says that it was cut short.

A link takes 12 bytes: child and parent ids, kind, flags, and a signed 16-bit share in units of 0.01%. Ids are given out as the campaign clock passes each event, in order of time, then object, then the object's own count, so background jobs can't change them. Inside a flight job or rehearsal they are provisional. If cause and effect fall in the same tick, the effect moves one tick later. A parent then always has a smaller id than its child, and loops can't form.

An undetected fault must not show in any log that the player or a script can query. The first observation is therefore a later event of its own. Its object and component name what made it: a sensor by its unit and its name, a person or a job on the ground by the object alone. Its value is what that sensor or person gave, error included. Its time is when they gave it, delay included and without any error, so it never comes before the event. An "observed" link points to the event it reveals. Reports are filled from the observation and not from the hidden event. Until that row exists, displays, scripts, alarms and queries leave the event out, id included. Commands, procedure steps and ground decisions carry the flag "known when made" and need no such row.

| Kind of link | Meaning | Example |
|---|---|---|
| Caused | The parent started the child | Strut breaks, bottle comes loose |
| Enabled | The parent made it possible, earlier | Switch rated for the wrong voltage |
| Contributed | The parent supplied part of a sum | Hot turbine added wear |
| Commanded | A person, script or autopilot ordered it | Fans on |
| Observed | The child is an observation of the parent. The walk comes here only by way of a decision that acted on a report, and goes on to the event that the report was about | Pressure reading |
| Ends | The child ends the state that the parent began. It is no cause, and the walk of PRE-M11 doesn't follow it | Turbine back within its limit |

#### Event types

The number in the first column is the type field. New types go at the end, and no number is used twice. For a fault, the quantity field holds 10,000 plus its F number in [document 10](10-failures-and-reliability.md#7-failure-mode-table), and {fault} is the name given there. A limit crossed back uses the same type with the sentence "{quantity} of {part} returned within its limit".

| Letter | Kind of evidence |
|---|---|
| K | Known when made: commands, decisions, procedure steps |
| S | The sensor channels named, if they were fitted, working and received |
| O | A view from outside: tracking, ground cameras, another craft |
| C | A report by the crew |
| G | A ground record: design, build, inspection, loading, transport |
| P | The part itself, recovered or opened. On a test stand the wreck is at hand, so this counts as soon as it has been inspected or repaired. |
| R | A replica test |

| Type | Event | Owner | Evidence that reveals it | Sentence |
|---|---|---|---|---|
| 1 | Engine starts | 02 | S chamber pressure; O | {part} lit {value} s after the order. / {part} did not light. / {part} spiked to {value} on starting, past its limit of {limit}. |
| 2 | Engine stops | 02 | S chamber pressure, acceleration; O | {part} stopped after {value} s of a planned {expected} s. |
| 3 | Engine limit crossed | 02 | S wall or turbine temperature, shaft speed, inlet or manifold pressure, vibration for a separated jet or used life; R | {quantity} in {part} reached {value}, past its limit of {limit}; {expected} was predicted. |
| 4 | Engine part fails | 02, 10 | S vibration, chamber pressure; P | {part} failed: {fault} [after using {value} of its life]. |
| 5 | Combustion instability | 02 | S vibration; P, R | The chamber of {part} rang at {value} Hz. |
| 6 | Tank pressure leaves its range | 02 | S tank pressure | Pressure in {part} reached {value}, above / below its limit of {limit}; {expected} was planned. |
| 7 | Valve or regulator fails | 02 | S valve position, flow, pressure; P, R | {part} stuck open / stuck shut / leaked when it was ordered to {action}. |
| 8 | Propellant or pressurant runs out | 02 | S level, tank pressure | {part} ran out {value} s before / after the planned time. |
| 9 | Leak, fire or explosion | 02, 07, 10 | S pressure, temperature, smoke; O, C, P | {part} leaked / burned / exploded [and lost {value} kg]. |
| 10 | Load passes strength | 03 | S strain, acceleration; P, R | {part} broke / buckled at {value}. It is rated for {limit}. |
| 11 | Crack passes its critical size | 03 | G, P | A crack of {value} mm in {part} passed the critical {limit} mm. |
| 12 | Separation or deployment | 03 | S separation switch, camera; O, C | {part} separated / opened / did not move {value} s after the order. |
| 13 | Vehicle breaks up | 03 | O, end of all channels, P | The vehicle broke up at {part} [, where the load was {value} of its limit]. |
| 14 | Air load passes its limit | 04 | S air data, attitude; O | Dynamic pressure times angle of attack reached {value}, past the limit of {limit}. |
| 15 | Heat shield passes its limit | 04 | S bond temperature; P | The bond under {part} reached {value} K, past its limit of {limit} K. |
| 16 | Parachute acts | 04 | S line load, descent rate; O, C, P | {part} opened / tore / did not open at {value} m/s; {expected} m/s was planned. |
| 17 | Control lost or regained | 05 | S attitude, turn rate; O, C | The vehicle was {value}° off its commanded attitude, past the limit of {limit}°. |
| 18 | Actuator, wheel or thruster fails | 05, 02 | S position, motor current, turn rate; P, R | {part} failed: {fault}. |
| 19 | Sensor fails | 10 | S compared with its neighbors; G, P | {part} read {value} while the sensors around it gave {expected}. |
| 20 | Computer or script stops | 05 | S computer status; G | {part} stopped because {quantity} was {value}, outside its range of {limit}. |
| 21 | Position fix disagrees | 05 | S navigation; O | The estimated position was {value} from the fix; {expected} was expected. |
| 22 | Power bus lost or restored | 06 | S bus voltage, current; C, R | {part} lost / regained power [after a current of {value} A]. |
| 23 | Power source or battery runs low | 06 | S voltage, charge, current | {part} fell to {value}; {expected} was predicted, and the reserve is {limit}. |
| 24 | Temperature limit crossed | 06 | S temperature; P, R | {part} reached {value} K, past its limit of {limit} K. |
| 25 | Cooling lost | 06 | S flow, loop level; P | Coolant flow in {part} fell to {value}; {expected} was planned. |
| 26 | Cabin or suit pressure falls | 07 | S cabin or suit pressure; C | Pressure in {part} fell to {value}, below the limit of {limit}. |
| 27 | Cabin air leaves its limits | 07 | S gas sensors; C | {quantity} in {part} reached {value}, past the limit of {limit}. |
| 28 | Any other part fails, such as a life-support machine, landing leg, antenna or drill | 05, 06, 07, 09, 11, 12 | S the channels in the symptom column of its fault; C, P, R | {part} failed: {fault}. |
| 29 | Crew limit reached | 07 | S suit or medical sensor; C | {quantity} for {person} reached {value}, past the limit of {limit}. |
| 30 | Illness, injury or death | 07 | C; S medical sensor; O | {person} fell ill / was injured / died. The cause was {cause}. / The cause is not known. |
| 31 | Crew slip | 10 | S switch position; C | {person} skipped {step} / moved {part} in place of the switch beside it / entered {value} in place of {expected}. |
| 32 | Command | 05 | K | {source} ordered {action} [, step {step} of {procedure}]. |
| 33 | Gate decision | 05 | K | {source} called go / no go / go against the limit at {gate}, with {quantity} at {value} and a limit of {limit}. |
| 34 | Abort starts | 05 | K; O | {source} started the abort by {action}. |
| 35 | Phase or regime changes | 05 | K if a procedure ordered it, otherwise S the channel that marks it; a regime is never shown | {phase} began {value} s before / after the planned time. |
| 36 | Weather differs from the forecast | 04 | S air data; G pad and balloon readings | {quantity} was {value}; {expected} was forecast. |
| 37 | Lightning strikes | 04 | S bus voltage; O, C | Lightning struck the vehicle at a height of {value} km. |
| 38 | Particle or debris hits | 10 | S pressure, impact sensor; C, P | A particle about {value} mm wide struck {part}. |
| 39 | Solar storm or boundary met | 08 | S dose, particle or field sensor; G solar monitors | The vehicle met {phenomenon}: {quantity} went from {expected} to {value}. |
| 40 | Touchdown, contact or docking | 09 | S contact switch, acceleration; O, C | {part} touched down / struck the ground / docked at {value} m/s; its limit is {limit} m/s. |
| 41 | Contact lost or restored | 05 | S received signal | Contact was lost / came back [with a margin of {value} dB]; {expected} was the planned time. |
| 42 | Reading leaves its band | 15 | S the channel itself | {quantity} read {value}; the band ended at {limit}. / {phase} is overdue by {value} s. |
| 43 | Ground work | 10, 11 | G | {part} was built / inspected / tested / repaired / moved [, and the record says {finding}]. |
| 44 | Design or planning decision | 15 | G | {source} chose {action} for {part}. |
| 45 | First observation, or its report | 15 | The observation itself | {source} showed {event}. / The report reached {console}. |
| 46 | A person joins, trains or stops | 07 | G | {person} joined / was trained for {action} / flew for the last time / took {place} / left the agency. |

A sentence begins with its time, or with its date for work on the ground. Slashes separate the words or sentences to choose from. A clause in square brackets is printed only if evidence supports its number, so a unit's hidden limit appears only after that part itself was tested or opened. The same holds for {expected} when no prediction existed. {fault} is printed once the part has been inspected, or once the crossing that caused the fault is itself shown. Until then the sentence is "{part} failed", because a chamber pressure that drops doesn't say what broke.

**What is logged.** Commands and their source, procedure steps, phase changes, regime changes, limits crossed in either direction, fault onset and every change in HEALTH, first contact, environment onsets, first observation by each sensor, the worst value it read when a state ends, gap events, and on the ground every design decision, build, inspection, test, repair, transport and calibration.

**What every good firing does is no event.** An engine passes some limits on each start and shutdown: it chugs on the way up, its nozzle shakes, and the suction of its pumps dips. Such crossings are logged only between the end of the start and the order to stop. The start has ended when the chamber has reached 90% of its planned pressure, and at the latest after 3 s or twice the time to 90% of PRP-M7's table, whichever is longer (Tuned).

**How links are made.** Each quantity that one event can set remembers the id of the last event that changed it. When a limit is crossed, the inputs of that comparison are known, and their remembered ids become the parents. The hidden limit is one of the inputs, and its parent is the build record of that unit. One job on the ground is one event for all the parts it built. A part gets an event of its own only when something about it was found or replaced, never because it has a hidden flaw, which such an event would give away. Wear, dose and fatigue are sums, so each counter of [document 10](10-failures-and-reliability.md) keeps a list of up to eight contributors: the event that closes a flight or logged episode, with the planned and the actual amount it added. Episodes that added at most a tenth more than planned share one entry, "earlier use", which holds the sums of both amounts and the latest of their events. When the list is full, the entry with the smallest excess joins it too. Every entry becomes a parent.

**Shares.** Let $M$ be the natural logarithm of exposure over limit. Compare $M$ at the actual inputs with $M$ at the reference inputs. The reference of a value in a plan is its default in the procedure, and that of a value in a design is its value in the block that the design came from. For a unit's own limit it is the believed one, and for earlier use what those plans said, but no more than the limit that the agency works to. If those plans add up to more, the reference of each is cut in the same proportion. The plan itself is no reference, because a plan that asks for too much would then leave nothing to explain. The design document on the Record lists them all. The share of an input is the change it makes, averaged over all orders of switching the inputs from reference to actual (the Shapley value). This takes $2^k$ evaluations for $k$ inputs. Allow at most six and group the rest. When an input is a whole trace, such as chamber pressure during one burn, switching it means integrating the owner's wear law along the recorded or the predicted trace. Where the comparison is only yes or no, divide the share equally among the parents. When $M$ at the reference inputs is zero or above too, to within $10^{-6}$, the limit is reached without any change and there is nothing to share out. All shares are then zero, and the report says that this would have happened even as planned. A load under a millionth of its limit counts as a millionth (Tuned), so that $M$ exists also where the load at the reference inputs pushes the other way, such as the outside air against a tank that still has its gas. An input that worked against the failure has a negative share, which the report lists and the walk doesn't follow.

Two examples use the damage law of PRP-M11. In one long burn, a plan with all its values at their defaults reached 75% of the limit. In reality chamber pressure ran 3% high, the turbine 15 K hot, and the unit's limit was 20% low, so damage reached 216% of it. The turbine takes 57% of the change, pressure 22%, and the weaker unit 21%. In the other, four flights were each planned to use 15% of the limit. The second ran hot and used 35%, the unit's limit was 25% low, and it failed during the fourth. The second flight and the weak unit take 50% each, and the flights that went as planned take none.

**Storage.** Keep the fewest samples of each trace whose connecting lines stay within 0.1% of full scale: of 889 samples per trace in the example, 17 to 39 remained. Sensor noise isn't stored, because the keyed generator can remake it. We estimate 600 events for a 15-minute suborbital flight, 2,000 for an ascent and 20,000 for an 8-day Moon mission, or 0.04, 0.15 and 1.5 MB with their links, and 0.2, 0.4 and 20 MB of thinned traces. Keep the full record for failures, first flights and anything the player pins, and otherwise events, peaks and the demonstrated point. For a routine delegated flight, keep only its flight row, peaks, demonstrated conditions and every event that the campaign still links to.

### PRE-M11 Walking back to the causes

**Exact algorithm.** The walk starts at the failure and goes from each event to its parents, latest first. What it may show depends on **evidence**. The [event table](#event-types) lists for each event type the kinds of evidence that would reveal it. The component that failed and the time are free, but only once an instrument or a person has detected the failure and, for an uncrewed craft, once that report can have reached the agency. If no report can arrive, the agency's account says "contact lost" and gives the time of the last report, until a later report, an inspection or a recovery brings the evidence. A flight counts as fallen silent once its planned end and the time that light needs have passed without a report ([technical design 04](../tech/04-saves-and-replay.md), section 5). A fault that nobody has detected stays hidden.

```text
shown = {failure};  todo = [failure]
while todo is not empty:
    e = latest event in todo; remove it
    for each link (e, parent, kind, share) of any kind but "ends", with share >= 10%:
        if some evidence for parent is available:
            draw the link; if parent is new, add it to shown and todo
        else if parent is a contributor to a counter:
            add its share to the line "earlier use"
        else:
            mark a gap below e
    if e has no such links: e is an origin
```

It visits each event and link at most once. Data counts only if it reached the ground or a recorder that was recovered. Document 05 gives the delay of each channel, and with it what was still aboard when the vehicle was lost.

A contributor to a counter (PRE-M10) needs evidence of its own. Everybody knows that the flight or firing took place, but not that it used more than planned. So it is shown by itself only if what made it so was seen, such as a chug in that firing. Otherwise the report adds its share to one line, "earlier use", which stands for all the flights of that unit and names none. The log keeps every contributor as a parent all the same.

**At a gap** the report says "unknown beyond this point" and gives two lists, both built from public knowledge and never from the hidden log. The first holds logged events, innocent ones included, that could cause this kind of failure according to [document 10's fault table](10-failures-and-reliability.md). The second holds the instruments, from the same table, that would have told them apart. The player can then spend workforce time on a **replica test**: a rehearsal or stand test with one candidate built in. The result is read from the record. If the candidate is a true cause, it becomes shown and is joined to the gap, and the walk goes on from it. If not, it is struck off. A true cause is any event beyond the gap that the walk could reach over links with a share of 10% or more, and not only a direct parent. Without a sensor on the pump, "the oxygen tank ran dry" is two links beyond the burst pump and still a right answer. The two are then joined "through steps that nobody saw".

**Several causes.** After the walk, test the shown origins together, at most the five with the largest shares. Fly every combination with each origin either at its true value or at its reference value, and ask whether the same component still fails by the time of the failure plus one phase. Five origins need 31 runs, since the flight itself is the combination with all of them true.

| Result | Wording |
|---|---|
| Removing it alone prevents the failure | "Without this, the failure would not have happened" |
| It alone, with the others at reference, still brings the failure | "This alone was enough" |
| A smallest group that has to be removed together | "At least one of these was needed" |
| None of the above | "Contributed", with its share |

If the failure comes even with every origin at reference, the report says "this would have happened even as planned". The idea that a cause is something whose removal, in the right circumstances, changes the outcome is from [7].

For an origin in flight, the copy starts from the snapshot before it. For an origin on the ground, the copy starts at the beginning of the failed flight with one parameter changed: a weak unit gets the believed limit, an earlier flight its reference use, a design choice its reference value, and the unit's wear counters are added up again. This is exact when the origin acts only through parameters and counters. Otherwise the wording gains the word "probably".

**Text** comes from the sentences of the [event table](#event-types), filled with the record's fields. An origin gets a category: design, build, procedure, command, environment, or earlier damage.

### PRE-M12 The last good moment

**Definition.** Take the failure at time $t_F$ and the actions that the flight itself offered: a hold, a shutdown, an abort option still open, or a no-go at a commit gate. Let $S(t)=1$ if, in an exact copy of the true flight, starting at least one of them at time $t$ avoids the loss. The last good moment is

$$t^\ast=\sup\{t<t_F: S(t)=1\}$$

If nothing helps after the Commit that started the flight, the last good moment is that Commit. It is never earlier, because the player replays from it.

"Avoids the loss" means that the crew survives, or for uncrewed flights that the vehicle is recovered or can continue. The action starts at $t$, so the report also gives the moment at which the order had to be decided, which is earlier by reaction time and by signal travel time. Reaction time is 1.0 s for a person, and for a rule one step plus the time for which it asks its limit to be passed (Tuned). It is the same for everybody, because a crew member's own reaction time is hidden truth. One second fits an alarm that was expected and one action that was planned. A surprise takes people longer.

**Computation.** $S(t)$ can switch more than once, so bisection over the whole flight is wrong. In the example, an escape system is blocked above 30 kPa and the engine fails at 70 s. Plain bisection returned 29.9 s, the start of the blocked interval, where the true answer was 69.0 s.

1. Collect marks: commit gates, staging, changes in available abort modes, and every event on the cause chain.
2. Go backwards through the intervals between marks. In each, try just before its end, its middle and its start.
3. In the first interval where something works, bisect to 0.05 s. Bisection is valid if $S$ switches at most once between two marks.
4. If no interval works, return the Commit.

Copies start from snapshots taken every 10 s and at every mark, and run until safe or lost. The tests needed 6 to 13 runs.

**Lessons from the ground** are reported apart from the last good moment. For each ground decision on the shown chain, latest first, try "part rejected" or "step not done", as a parameter change at the start of the failed flight, and name those that would have prevented the loss.

**The report gives three times together:** the last good moment, the last commit gate before it at which "no go" would have saved the flight, and the first moment at which any instrument showed a problem. If that first sign came after the moment at which the order had to be decided, no action in flight could have been expected, and the lesson is about instruments or design. The report must say so plainly, especially after a loss of crew.

**These copies use the truth and the same seed**, unlike rehearsals. They run only after the flight has ended, and they may show only a time, an action and the parts of the chain already revealed. When the player replays from the last good moment, set the revealed causes to their true values and leave everything else at belief. If the replay then doesn't fail, the chain is incomplete, and the game says so.

### PRE-M13 Naming the fault

**F1, Established.** After a gap event, readings are scored against the fault modes of [document 10](10-failures-and-reliability.md#flr-m13-diagnosis-investigation-and-return-to-flight), which supplies each mode's signature $\mathbf G_m$: the change in every reading that the fault causes at full size. Let $\mathbf r$ hold the readings minus their band centers, and $S$ their joint covariance, which is the sum of the products of their stored deviations (PRE-M8) plus sensor noise on the diagonal:

$$\ell_m=\max_{v\in\{0.25,\,0.5,\,1,\,1.5,\,2\}}\left[-\tfrac12(\mathbf r-v\mathbf G_m)^TS^{-1}(\mathbf r-v\mathbf G_m)\right]-0.5,\qquad \ell_0=-\tfrac12\mathbf r^TS^{-1}\mathbf r$$

List a cause as **consistent** within 2 of the best score, **unlikely** within 6, and **ruled out** beyond that. With six readings and six possible faults, five seconds after onset, the right one was listed as consistent in 99.6% of 4,000 full-size faults and 98.4% at half size, in lists of 1.5 and 1.9 causes on average. Treating each sensor on its own lengthens the lists to 2.0 and 2.7. A thrust loss and extra drag pull the same way, so they stay listed together until another instrument separates them. The top score alone was right in only 85% of full-size faults, so show the list and never a single name. The list always ends with "the world is not as believed" ([document 14](14-world-knowledge.md)), which has no signature. In 2.5% of healthy cases some fault beat "nothing wrong" by more than 2, which is why the list appears only after a gap event. The scores are then renewed once a second, at the cost given in [section 6](#6-time-warp-packets-and-cost).

### PRE-M14 Bands while coasting

**F1.** Most instruments of a long mission show stocks and orbits, which need no runs. A stock $A$ used at rate $\rho_A$ has a two-value belief with covariance $P$. Its band at a time $t$ ahead is

$$A-\rho_At\pm f\sqrt{P_{AA}-2tP_{A\rho}+t^2P_{\rho\rho}}$$

with $f$ = 1.645 for the moment band. The drawn band uses $f_{99}$ over all the stocks shown. For a single stock 3.03 is enough at any length of time, because only two values are unknown. The window for running out goes from the time when the lower drawn edge reaches zero to the time when the upper one does. A gauge reading updates the belief through PRE-M3. In the example, a stock with 1% uncertainty in amount and 10% in rate had a window from day 38 to day 72, which ten days and one gauge reading narrowed to days 43 to 60. These windows held the truth in 99.7% and 99.8% of 20,000 cases, and those of the moment band in 90.5% and 89.9%.

The band on a predicted path is the navigation covariance of document 05 carried along the path by [ORB-M12](01-orbital-mechanics.md#orb-m12-predicted-path), plus the density patterns where there is drag. For a lunar transfer this linear band takes about 12 million operations, so it can follow a burn that the player is dragging. The 26 chosen runs take 104 million.

## 6. Time warp, packets and cost

**Warp.** Events carry solved times, so the log, links and shares are the same at any warp. Coast uses PRE-M14 and updates at each navigation fix or gauge reading. In Campaign, only event times, stocks and margins have bands, from sensitivities. Belief changes only at logged events. A delegated flight writes the same log and is judged against the same drawn band. The [foundations](00-foundations.md#44-delegated-flights) say when it may be advanced from a certified table, which never decides a failure. One of those rules asks whether the flight's data would narrow any prediction band by more than 1% of its width, and the formula of [PRE-M3](#pre-m3-learning-from-a-test) answers it at commit, from the readings planned for the flight. When the flight runs as a job, its gap events are among the alerts that can stop the clock. A flight advanced from a table is checked only on its totals and gate readings. If the player opens it and a trace leaves its band, the trace is marked wherever it is drawn, but no gap event is logged, no alert is raised and no belief changes.

| Packet | Read | Written |
|---|---|---|
| ENV, MASS, FORCE, PLUME, HEAT, POWER, FLUID, DOSE, LOAD, GROUND, CREW, STOCK, NAV, LINK | Every channel an instrument shows, always as the sensors of documents 05 and 10 report it and never the true value | |
| HEALTH | Diagnosed copy. The true copy only for after-flight analysis | |
| COMMAND | Every command, with its source | |
| BELIEF | World estimates from document 14 | Mean and covariance of offsets, per block and serial number |
| PREDICT | | Per channel: phase, center, spread, event windows. Per flight plan: $f_{99}$ |

| Object | State | Work | When |
|---|---|---|---|
| Belief of one block with its active units | Up to 96 values and their covariance in double precision, 74 kB | 28,000 operations per reading | After a test |
| Hidden type offsets | None stored; remade from the seed | 64 cosines per value | At design and build |
| Sensitivities, 200 channels × 200 samples × 36 inputs | 5.8 MB | 2.9 million operations to redraw every band | On each edit |
| Stored runs, 48 × 200 channels × 200 samples | 7.7 MB | 15,000 operations per reading, 5,000 per sample redrawn | One to four readings per 5 s |
| Factor of the drawn band, 200 channels × 200 samples | 1 value | 77 billion operations | Once per flight plan, in the background |
| Gap test | 1 counter per channel | 10 operations per channel | 10 Hz |
| Fault scores (PRE-M13), 60 faults × 30 readings | None; signatures are document 10's | 0.12 million operations | 1 Hz while a gap event is open |
| Demonstrated range | 32 points × 17 values, two Sites, a flag and the limits in the text, about 5 kB | 0.1 million operations per query | On plan change |
| Quick run, 90 steps | 10 values | about 0.1 million operations | Batches of 2n |
| Full run, 9-minute ascent | One vehicle copy | 54,000 steps of 10 ms | 48 per prediction, up to 31 per cause test, about 15 per last good moment |

We budget 10 million operations per simulated second for a full run. At a billion useful operations per second, one ascent takes 5.4 core-seconds, a 48-run prediction 259 and a 31-run cause test 167. The Bench therefore shows bands from quick runs at once and replaces them when the full ones arrive.

**Handed to document 10:** predicted margins that fall inside the drawn band (inspection advised), wear added by each proof test or static fire, and readings that disagree with belief by more than 5 standard deviations.

## 7. Validation

The script makes 104 comparisons in under a minute: 97 pass, 4 miss and 3 are fits. Of the passes, 36 compare with a closed form, a converged run or an exhaustive search, 48 count how often a band holds the truth, and 13 are bookkeeping, where the right answer is known by construction and a pass shows only that the rule was coded as written.

### Calibration

For each of 2,048 seeds the script draws hidden type offsets, unit offsets, stand biases, weather and loads. It then simulates the tests with noise, updates the belief, predicts the flight of unit B with 26 runs, and flies the true unit B with the same equations. Sampling error is 0.66 points, and the tolerance is 2 points, about three times that.

| What the agency did | Apogee half width | Peak dynamic pressure half width | Apogee coverage | Mean coverage, 35 values |
|---|---|---|---|---|
| Nothing | 22.17 km | 3.51 kPa | 90.8% | 90.4% |
| 1 static fire of B | 19.61 | 2.40 | 90.1% | 89.8% |
| 10 static fires of B, same stand | 19.53 | 2.39 | 90.5% | 89.9% |
| 1 static fire, B weighed | 9.81 | 2.21 | 90.1% | 90.1% |
| 10 static fires, B weighed | 9.64 | 2.21 | 89.9% | 90.1% |
| 10 fires on ten stands, B weighed | 9.10 | 2.20 | 89.6% | 89.6% |
| Sister unit A fired, weighed and flown; B fired and weighed | 4.67 | 0.93 | 89.7% | 89.4% |
| *Control:* 10 fires, weighed, repeats wrongly taken as independent | 9.11 | 2.20 | 87.8% | 84.0% |

The lowest coverage among the headline values was 88.5%, for peak dynamic pressure after the sister unit's flight. In the control, the worst value falls to 59.4%.

**The release test** repeats this on the real implementation, for one vehicle of each family and at least 2,000 seeds. Coverage must be within 2 points of 90% for each headline quantity and averaged over all channels, the drawn band must hold the whole trace on 99% of flights within 1 point, and the truth's rank within the predicted distribution must be uniform (ten bins, chi-square probability above 0.01). Flights with a failure are left out and counted separately. Among predictions that pass, narrower is better [8].

### Cases

Every checked case runs in the design script. PRE-V6 and V17 are printed results without a reference: the bands by clock and by event, and the cost.

| Case | Quantity | Computed | Expected (tolerance) | Status |
|---|---|---|---|---|
| PRE-V1 | Uncertainty after 1, 2, 4, 10 and 100 repeats | equal to 10⁻¹² | Closed form (10⁻⁶) | Checked, pass |
| PRE-V2 | Correlation of type offsets at 0, 0.5, 1, 2 lengths | 1.007, 0.885, 0.604, 0.133 | 1, 0.882, 0.607, 0.135 (0.03) | Checked, pass |
| PRE-V2 | Coverage of a new block's starting range, 0.5 and 1 length from its relative | 90.0%, 90.0% | 90% (1 point) | Checked, pass |
| PRE-V2 | Six blocks in a chain, each tested once on the same stand and started from all before it: mean and spread of a seventh, against one solution with all six tests | equal to 10⁻¹² | Direct solution (10⁻⁹) | Checked, pass |
| PRE-V3 | Belief after a proof test: unit mean and spread; type mean shift and spread | 1.5288, 0.07935; 0.0093, 0.0533 | Numerical integration (0.01%; 0.2%) | Checked, pass |
| PRE-V4 | Flight model: burnout speed; apogee with 60 steps | −5 × 10⁻⁵%; −0.0014% | Rocket equation (0.01%); 1,200 steps (0.1%) | Checked, pass |
| PRE-V5 | Error in band width, 26 chosen and 128 Sobol runs | 0.3%, 1.6% | 65,536 runs (3%, 5%) | Checked, pass |
| PRE-V7 | Linear center after a 5% edit, in half widths | 0.02 | Exact run (0.2) | Checked, pass |
| PRE-V8 | Coverage of apogee and mean of 35 values, seven programs | 89.4 to 90.8% | 90% (2 points) | Checked, pass |
| PRE-V8 | Rank histogram, chi-square probability | 0.17 | above 0.01 | Checked, pass |
| PRE-V8 | Coverage with a branch: commanded cutoff, propellant run dry | 91.4%, 90.2% | 90% (2 points; 3.8 for 574 flights) | Checked, pass |
| PRE-V8 | Apogee coverage before any test, when true mass growth is cut off at zero | 92.1% | 90% (2 points) | Checked, **miss** |
| PRE-V8 | Control: burnout speed coverage when repeats are taken as independent | 88.2% | below 87% | Checked, **miss** |
| PRE-V8 | Control: specific impulse coverage, same mistake | 45.8% | 45.1%, closed form (3 points) | Checked, pass |
| PRE-V9 | Flights wholly inside the drawn band, 131 values: unit B weighed; sister unit flown too | 98.7%, 98.5% | 99% (1 point) | Checked, pass |
| PRE-V10 | Apogee coverage at 1/4, 1/2, 3/4 burn, with and without tank gauge, and after burnout | 88.7 to 91.0% | 90% (2 points) | Checked, pass |
| PRE-V10 | Control: readings compared at the same burn fraction | 72.1% | below 87% | Checked, pass |
| PRE-V10 | One reading at a time against all at once | equal to 10⁻⁹ | Direct solution (10⁻⁶) | Checked, pass |
| PRE-V11 | Healthy flights without a gap event, live band | 99.4% | 99% (1 point) | Checked, pass |
| PRE-V12 | Edge of the range after one flight | 0.4888 | 0.4888, closed form (0.1%) | Checked, pass |
| PRE-V12 | Coverage 0 to 3 lengths beyond one and three flights, 20,000 cases each | 89.7 to 90.3% | 90% (1 point) | Checked, pass |
| PRE-V13 | Size of an event and of a link | 56, 12 bytes | 56, 12 | Bookkeeping, pass |
| PRE-V14 | Walk against exhaustive search, 2,000 random logs | 0 differences | 0 | Checked, pass |
| PRE-V14 | Cause statements against the rule itself, 1,000 random failure rules with 2 to 5 causes | 0 false | 0 | Checked, pass |
| PRE-V15 | Three accidents: origins that the evidence can reach | 3 of 3 | 3 | Bookkeeping, pass |
| PRE-V15 | Events shown before anyone has detected the failure, and after | 0, 1 | 0, 1 | Bookkeeping, pass |
| PRE-V16 | Last good moment in five flights of the test vehicle, one with no way out after the Commit | within 0.03 s | Every 0.01 s tried (0.1 s) | Checked, pass |
| PRE-V18 | Saturn V first stage: flights inside the 90% band on thrust and on specific impulse | 6 and 8 of 8 | at least 6 | Two fits |
| PRE-V18 | The same on propellant flow | 5 of 8 | at least 6 | Checked, **miss** |
| PRE-V19 | Calibration on the real implementation, every family: moment band; drawn band | | 90% (2 points); 99% (1 point) | Target, headless mission |
| PRE-V20 | Same log, shares and chain at any warp and on any platform | | Identical | Target, headless mission |
| PRE-V21 | Right fault ranked first of six, full size | 84.9% | 100% (5 points) | Checked, **miss** |
| PRE-V22 | Stock runs out inside its window, moment band | 90.5%, 89.9% | 90% (1 point) | Checked, pass |
| PRE-V23 | Next unit inside its 90% band after a lucky escape, true spread twice the table's | 90.0% | 90% (2 points) | Fit: the factor of 4 was chosen here |
| PRE-V24 | Sound engines on which the first look in place finds more wear than expected | 5.0% | 5% (0.5 points) | Checked, pass |
| PRE-V24 | Wear after one more firing inside its 90% range, engines with a finding, after one look and after five | 90.1%, 90.2% | 90% (1 point) | Checked, pass |
| PRE-V24 | The same for all engines after five looks | 92.8% | at least 90% | Checked, pass |
| PRE-V24 | Wear after the first firing of another engine inside its 90% range, once one was taken apart | 90.0% | 90% (1 point) | Checked, pass |
| PRE-V25 | A firing of 30 s on the stand with the 14 inputs of PRE-M4: error in band width, 28 chosen runs and 128 Sobol runs | 0.2%, 1.9% | 16,384 runs (3%, 5%) | Checked, pass |

**Flights and firings.** PRE-V4, V5, V7, V9 and V16 judge the predictions of a rocket in flight, so they are due at "The Seat", where the first one flies. Four of them test methods that are built earlier, for "The Stand". There the checks below judge the same methods on a firing. PRE-V4 tests the arithmetic of the flight, and there PRP-V8 tests that of the engine:

| Judged in flight by | On a firing by | Which asks |
|---|---|---|
| PRE-V4, the flight itself | PRP-V8 | The engine in time, with steps of 10 ms against 1 ms, within 0.5% |
| PRE-V5, how many runs | PRE-V25 | Band width within 3% with the chosen runs and 5% with 128 |
| PRE-V7, the shifted band | [BEN-12](../design/articles/06-checks-and-open-points.md) | Centers within 0.10 half widths and widths within 10%, for a move of 5% in each number |
| PRE-V9, the drawn band | PRE-V19 | 99% of healthy firings wholly inside, within 1 point |
| PRE-V16, the last good moment | [REC-15](../design/record/07-checks-and-open-points.md) | A stop 0.05 s before it saves every unit, and one 0.1 s after it doesn't |

Two things wait for the flight: the rocket equation of PRE-V4, and the search of PRE-V16 where an action works, stops working and works again.

**The misses.** With mass growth cut off at zero, the band before any test is a little too wide, which errs on the safe side. Weighing the vehicle ends the effect. In the PRE-V8 control, burnout speed was expected to show the mistake clearly. But 77% of its remaining variance comes from drag and the altitude part, which a static fire can't see, so an error in the engine estimate hardly matters there. The threshold was a poor choice, not an error in the model. The fault ranking (PRE-V21) falls short because a thrust loss and extra drag give the same readings, so the higher score is right only 55% of the time for those two, against 99.8% for the other four faults. PRE-V18 is discussed below.

### Are the widths right

Coverage above proves the mathematics, not the realism, because truth and prediction share one table of widths. PRE-V18 compares the deviations from prediction of eight Saturn V first stages [9] with what PRE-M2 allows a flown engine type after one firing of the complete stage. These stages were test-fired before launch [16]. That the predictions used those firings is our assumption (unconfirmed).

| Quantity | Predicted spread | Spread in flight (root mean square) | Inside the 90% band |
|---|---|---|---|
| Thrust | 0.43% | 0.53% | 6 of 8 |
| Specific impulse | 0.49% | 0.11% | 8 of 8 |
| Propellant flow | 0.25% | 0.48% | 5 of 8 |

Fewer than six inside would happen by chance less than 5% of the time. The widths were fixed before the flight data was read and that counting rule after, so the two cases that meet it are fits. Thrust and flow moved together while specific impulse hardly moved. That points to the propellant's temperature and inlet pressure on the day, which the prediction now includes as uncertain inputs ([PRE-M2](#pre-m2-starting-widths)). By document 02's figures they explain less than half of the scatter. It also suggests that the specific-impulse widths are too wide for a mature engine. We haven't changed them, because eight flights of one stage are too few.

## 8. Three accidents as worked examples

These cases test the machinery and are not content, since the game itself uses fictional agencies. The facts come from the [Apollo 13 Review Board report](https://www.nasa.gov/wp-content/uploads/static/history/afj/ap13fj/pdf/report-of-a13-review-board-19700615-19700076776.pdf) [10], NASA's [public summary on CRS-7](https://www.nasa.gov/wp-content/uploads/2018/03/public_summary_nasa_irt_spacex_crs-7_final.pdf) [11] and the [Ariane 501 inquiry report](https://www.dcs.gla.ac.uk/~johnson/teaching/safety/reports/ariane5.html) [12]. Links and evidence lists are our reading of them.

### Apollo 13, oxygen tank 2, April 1970

An oxygen tank in the service module failed on the way to the Moon. The three crew members came home using the lunar module.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Heater supply on the ground raised to 65 V; thermostat switches still made for 28 V | origin: design | Ground records |
| Tank shelf dropped about 5 cm at the factory | origin: earlier damage | Ground records |
| Tank would not empty normally after a countdown test | the drop, probably | Replica test |
| Heaters run for about 8 hours to boil the oxygen off | the tank not emptying | Ground records |
| Switches welded shut | 65 V supply; long heating | Replica test |
| Heater tube reached about 1,000 °F; the gauge went off scale | welded switches; long heating | Replica test, or a gauge with a wider range |
| Insulation on the fan wires damaged | the heat | Replica test |
| Fans switched on, a routine step | origin: command | Voice, current trace |
| Short circuit 2.7 s later | damaged insulation; fans | Current trace |
| Fire in the tank, pressure rising from 16 s | the short | Tank pressure |
| Tank or its tubing failed, telemetry lost 93.6 s after the fans started | the fire | The failure itself, once detected |

With nothing but the crew's report of the failure, the walk shows 1 of 11 events. Flight data shows 4 and reaches the fan command. Adding ground records still shows 4, with the ground events listed as candidates. Adding replica tests shows all 11 and reaches three origins: the voltage mismatch, the drop and the fan command. The paperwork was there, but the damaged wiring that connects it to the short left no trace in flight, so only the board's tests could close the gap.

The fan command was a correct, routine action. The template for a commanded origin must therefore say "the order was correct and the hardware was already damaged" when the command was inside its procedure. The decision to fly the tank after the long heating is named as a lesson from the ground. The last good moment can't be earlier than the Commit that started the flight, when the insulation was already damaged and any later use of the fans could set it off. The first sign came before launch: the tank's temperature gauge went off scale, and the heater current showed that the switches never opened.

### Falcon 9, CRS-7, June 2015

About 139 s after liftoff, a strut that held a helium bottle inside the second stage's oxygen tank broke. The bottle shot up into the tank dome, the tank ruptured and the cargo flight was lost. Nobody was aboard. From the first sign to the last data took 0.8 to 0.9 s. NASA's team rates each cause in this chain as credible, not proven.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Industrial-grade cast rod end used without screening or the 4:1 margin that its maker advised | origin: design | Ground records |
| This strut weaker than it should be | origin: unresolved, see below | The broken part itself |
| Acceleration of about 3.2 g [13] loads the strut | origin: normal flight | Accelerometer |
| Strut breaks at about a fifth of its rated load [13] | all three | Vibration sensors, by the arrival times of the shock (our reading) |
| Bottle breaks free, helium line ruptures | the strut | Helium pressure |
| Bottle strikes the dome as pressure rises | the bottle | Tank pressure |
| Tank ruptures | the blow | The failure itself, once detected |

With tank pressure alone the walk shows 2 of 7 events, and with the flown instruments 5. With records and tests on similar parts it shows 6, and one parent stays hidden without the broken part. The company named a material defect as the most probable reason. NASA's team found it equally credible that the rod end was damaged in manufacture, wrongly installed or damaged by other work, or that another part of the strut broke, and called the choice of part a design error. The game must be able to say the same: "several causes, and the evidence doesn't separate them", with all candidates listed and no cause wording for the hidden one. After liftoff the flight offered no action that would have kept the vehicle, so the last good moment is the Commit.

### Ariane 501, June 1996

The first Ariane 5 lost its guidance 36.7 s after its main engine started, turned sharply, broke up and destroyed itself. Nobody was aboard.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Alignment software kept from Ariane 4, with no use on Ariane 5 after liftoff | origin: design | Software records |
| Three of seven risky number conversions left without protection | origin: design | Software records |
| No test made with the new rocket's trajectory | origin: procedure | Software records |
| Horizontal speed much higher than on Ariane 4 | origin: normal flight | Guidance data |
| Backup inertial unit stops on the overflow | the four above | Guidance data |
| Active unit stops on the same overflow, 0.05 to 0.07 s later | the same four | Guidance data |
| Flight computer reads an error message as flight data | both units | Guidance data |
| Nozzles swing fully over | the false data | Nozzle position |
| Angle of attack passes 20° | the nozzles | Attitude |
| Boosters separate and the vehicle destroys itself, from about 39 s | the angle | The failure itself, once detected |

Attitude alone shows 2 of 10 events, nozzle position adds one, inertial unit data brings it to 7, and software records complete it. This fixture tests **common causes**. The walk passes through both failed units and finds the same four origins behind them, so the text must read "both units failed for the same reason, and the backup could not help". The last good moment is again the Commit, and the lessons are on the ground.

## 9. What is uncertain or speculative

- **The starting widths are Tuned**, and the Saturn V comparison shows that at least the engine rows need work. For drag, the X-33 program allowed errors of 0.0125 to 0.0225 in drag coefficient, and the Shuttle Orbiter's was mispredicted by up to 0.02 near Mach 1 [14]. That looks tighter than 12%, but neither can be turned into a percentage without the nominal coefficients. Nobody has yet anchored conductivity [15] or mass growth [17].
- **Mass growth isn't normal.** Document 03 cuts growth off at zero, which puts 7.6% of designs exactly there. The belief stays normal, and its 90% band before any test then holds 92.1% of flights (PRE-V8).
- **Coverage was tested for one rocket type** in vertical flight, with 13 uncertain inputs, one branch and one navigation error, and for the drawn band of one firing. Staging, entry, landing and docking are left to PRE-V19.
- **Conditions.** The share $\gamma$, the length scales and the 0.25 limit are design choices. Playtests should set them.
- **The 10% cut on shares** could hide a failure made of many small causes. If the shown shares add up to less than 70%, the report must say "many small causes".

Nothing here is Speculative in the sense of the foundations.

## 10. Questions for other teams

None are open.

## 11. Sources

**Read**, in the parts used here.

- [3] Arasaratnam and Haykin, *Cubature Kalman Filters*, IEEE Transactions on Automatic Control, 2009. [Copy](https://scispace.com/pdf/cubature-kalman-filters-13gbzxhdp7.pdf).
- [8] Gneiting, Balabdaoui and Raftery, *Probabilistic forecasts, calibration and sharpness*, Journal of the Royal Statistical Society B, volume 69, 2007. [Copy at the University of Washington](https://sites.stat.washington.edu/people/raftery/Research/PDF/Gneiting2007jrssb.pdf).
- [9] NASA, *Saturn V Flight Evaluation Trend Report, AS-501 through 508*, table 5. [Copy at ibiblio](https://www.ibiblio.org/apollo/Documents/Saturn_V_Flight_Evaluation_Trend_Report_AS-501_thru_508.pdf).
- [10] NASA, *Report of Apollo 13 Review Board*, 15 June 1970, chapters 4 and 5, linked in section 8. The 28 V rating is from NASA's [short account of the accident](https://nssdc.gsfc.nasa.gov/planetary/lunar/ap13acc.html).
- [11] NASA Independent Review Team, *SpaceX CRS-7 Accident Investigation Report, Public Summary*, 2018, linked in section 8.
- [12] Ariane 501 Inquiry Board, report dated Paris, 19 July 1996, linked in section 8.
- [13] Universe Today, [*Faulty support strut likely caused SpaceX Falcon 9 rocket failure*](https://www.universetoday.com/articles/faulty-support-strut-likely-caused-spacex-falcon-9-rocket-failure-elon-musk), 2015, quoting the company: 3.2 g, a rating of 10,000 lbf and failure at 2,000 lbf. NASA's summary gives none of the three.
- [14] Cobleigh, *Development of the X-33 Aerodynamic Uncertainty Model*, NASA/TP-1998-206544, 1998. [NTRS 19980055123](https://ntrs.nasa.gov/citations/19980055123).
- [16] NASA, [*55 Years Ago: First Saturn V Stage Tested in Mississippi Facility*](https://www.nasa.gov/history/55-years-ago-first-saturn-v-stage-tested-in-mississippi-facility).

**Abstract only.**

- [5] Rahimi and Recht, *Random Features for Large-Scale Kernel Machines*, 2007. [NeurIPS](https://papers.nips.cc/paper/3182-random-features-for-large-scale-kernel-machines).
- [6] Owen, *On dropping the first Sobol' point*, 2020. [arXiv 2008.08051](https://arxiv.org/abs/2008.08051).
- [7] Halpern and Pearl, *Causes and Explanations: A Structural-Model Approach. Part I: Causes*. [arXiv cs/0011012](https://arxiv.org/abs/cs/0011012).
- [15] Wright, Grinstead and Bose, *A Risk-Based Approach for Aerothermal/TPS Analysis and Testing*, 2007. [NTRS 20080018722](https://ntrs.nasa.gov/citations/20080018722).

**Not read.** The methods are standard, and the script checks their equations independently.

- [1] Gelman and Hill, *Data Analysis Using Regression and Multilevel/Hierarchical Models*, 2006. [Copy at Carnegie Mellon](https://www.stat.cmu.edu/~brian/valerie/617-2022/0%20-%20books/0521867061%20-%20Andrew%20Gelman%20-%20Data%20Analysis%20Using%20Regression%20and%20Multilevel~Hierarchical%20Models%20%5b2006%5d.PDF).
- [2] Kennedy and O'Hagan, *Bayesian calibration of computer models*, 2001. [Copy at Ohio State](https://www.asc.ohio-state.edu/statistics/comp_exp/jour.club/kennedy01.pdf).
- [4] Julier and Uhlmann, *Unscented Filtering and Nonlinear Estimation*, Proceedings of the IEEE, 2004. [IEEE](https://ieeexplore.ieee.org/abstract/document/1271397).
- [17] ANSI/AIAA S-120A-2015, *Mass Properties Control for Space Systems*. [Standard's page](https://webstore.ansi.org/standards/aiaa/ansiaiaa120a2015).
