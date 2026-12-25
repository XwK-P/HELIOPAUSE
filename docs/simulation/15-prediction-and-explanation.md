# Prediction and explanation

## 1. What this covers

This document supplies the mathematics for two promises. Before a flight, every instrument shows a predicted trace with an uncertainty band. After a flight, every failure can be traced back to its physical causes, as far as the vehicle's instruments allow. It owns the agency's estimate of its own hardware, the bands, the range of conditions in which a vehicle has been demonstrated, the event log, the cause chain, and the last moment at which the flight could have been saved. Identifiers start with PRE.

**What the player notices.** Weighing the vehicle narrows the band more than a tenth static fire does. A design that copies an old one starts with a narrow band, and a radical one starts with a wide band. The band shrinks as a flight goes well. A failed flight always names the part and the moment, and better instruments reveal more of what came before.

**Main results**, all from [checks/check_15_prediction.py](checks/check_15_prediction.py), which flies a one-person suborbital rocket that we made up:

- Over 2,048 hidden truths, the 90% band on apogee held the truth 89.7 to 90.8% of the time in each of six test programs.
- Nine more identical static fires narrowed the apogee band by 1.7%. One flight of a sister unit narrowed it by 52%.
- A band that is right 90% of the time at each moment is left at some point by 57% of healthy flights. Certification therefore needs a second, wider band ([PRE-M6](#pre-m6-two-bands)).
- 26 rehearsal runs, chosen by rule, predicted the band's width within 0.3%. Random sampling still missed by 4.5% with 256 runs.

The facts of the three real accidents in [section 8](#8-three-accidents-as-worked-examples) come from memory. Their reports were found but could not be opened, so those facts are all marked unconfirmed.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Belief about hardware, normal in the logarithm of each parameter | F1 | Established method [1, 2] | Exact when effects are small. Coverage stays within 1.5 points here. |
| Widths of the starting beliefs | F0 table | Tuned | Realism of the widths. Coverage is unaffected, because truth is drawn from the same table. |
| Band from 2n chosen runs | F2 runs, F1 statistics | Established [3, 4] | 0.3% in width and 2.5% of a half width in center, for smooth responses |
| Band from sensitivities, during design edits | F1 | Established | 2% of a half width after a 5% edit, 35% after a 20% edit |
| In-flight updating | F1 | Established | Coverage 88.7% at burnout instead of 90% |
| Cause links | Exact record | Rules chosen by us | Causes with a share below 10% are not shown |
| Last good moment | F2 runs | Definition chosen by us | 0.05 s, if the outcome switches at most once between two marks |

**Left out.** Unequal tails on the band, which would need many more runs for a small gain. Learning that passes from a new design back to its parent. Overlooked physics: the prediction uses the same equations as the truth, so the agency's only mistakes are in parameters. Offsets that vary with conditions ([PRE-M1](#pre-m1-three-kinds-of-offset)) stand in for errors of theory.

## 3. Models: belief

### PRE-M1 Three kinds of offset

**F1.** Each uncertain parameter $j$ has a nominal value from the design tools. The truth differs by a hidden offset $x_j$ in two parts, and the true value is $\text{nominal}\times e^{x_j}$. (The script uses $1+x_j$, which is the same within 1% for offsets up to 12%.) A measurement adds two more terms:

$$x_{ij}=g_j(\mathbf d,\mathbf z)+u_{ij},\qquad y=x_{ij}+b_s+\epsilon$$

| Symbol | Name | Shared by | Fixed when |
|---|---|---|---|
| $g_j$ | Type offset, spread $\tau_j$ | Every unit of the design | By the campaign seed, as a function of the design |
| $u_{ij}$ | Unit offset, spread $\sigma_j$ | One serial number $i$ | At build |
| $b_s$ | Setup bias, spread $\beta$ | Every test on facility $s$ until it is recalibrated | At calibration |
| $\epsilon$ | Repeat noise, spread $r$ | Nothing | Per test, keyed by test number |

**The type offset is a fixed random function, not a draw per design.** Otherwise a player could copy a bad design and get a fresh draw. Let $\mathbf w$ hold the design variables $\mathbf d$ and the operating conditions $\mathbf z$, each divided by a correlation length, which is the distance over which behavior stays alike. With $K=64$ waves [5]:

$$g_j(\mathbf w)=\tau_j\sqrt{\tfrac2K}\sum_{k=1}^{K}\cos(\boldsymbol\omega_k\cdot\mathbf w+\phi_k),\qquad \mathrm{corr}(\mathbf w,\mathbf w')=e^{-|\mathbf w-\mathbf w'|^2/2}$$

Each component of $\boldsymbol\omega_k$ is a unit normal draw and $\phi_k$ is uniform from 0 to $2\pi$, keyed by campaign seed, family, parameter and $k$. The same design always returns the same offset. A design 0.05 lengths away returned 0.233 against 0.242.

| Coordinate | Correlation length (Tuned) |
|---|---|
| Engine: ln chamber pressure, ln thrust, ln expansion ratio, mixture ratio over best | 0.5, 1.0, 0.7, 0.15 |
| Structure: ln diameter, ln load per area, ln tank pressure | 0.7, 0.7, 0.7 |
| Shape: nose bluntness, length over diameter, flare angle | 0.3, 4, 10° |
| Drag against flight condition: $\ln(1+\text{Mach})$ | 0.35 |
| Heat shield against condition: ln heat flux, ln pressure | 0.7, 1.0 |

Different propellant pairs, engine cycles, materials and shield types are separate families with separate functions. A parameter that varies with a flight condition is stored at up to five knots, with straight lines between them. Truth and belief use the same knots. Drag uses Mach 0.4, 0.9, 1.2, 2 and 4.

**A new block** (a revised design) starts from its nearest relative at distance $\delta=|\mathbf w-\mathbf w'|$. With $\rho=e^{-\delta^2/2}$ and $m$, $V$ the relative's mean and variance:

$$m_{new}=\rho m,\qquad V_{new}=\rho^2V+(1-\rho^2)\tau^2$$

For several parameters at once, $V$ and $\tau^2$ become the relative's covariance matrix and the starting one. A small revision keeps nearly everything learned, and a design two lengths away starts almost fresh.

### PRE-M2 Starting widths

**F0, Tuned.** One standard deviation in percent, for the first block of a family. The status labels are those of the [foundations](00-foundations.md#technology-status). Thrust and specific impulse follow PRP-M18 in [document 02](02-propulsion.md). Dry mass and unit strength follow [document 03](03-structures-and-mass.md). The other values are our choices, not measured industry data.

| Parameter | Flown | Ground-tested | Studied | Speculative | Unit spread |
|---|---|---|---|---|---|
| Thrust | 2 | 3 | 5 | 10 | 0.7 |
| Specific impulse | 1 | 1.5 | 3 | 10 | 0.5 |
| Specific impulse, part that appears only at altitude | 0.6 | 1 | 2 | 3 | 0 |
| Dry mass, by growth allowance of 5, 10 or 15% (STR-M3) | 2, 4 or 6 | same | same | same | 0.5 |
| Drag coefficient, per knot | 12 | 15 | 20 | 25 | 0.5 |
| Heat-shield conductivity | 10 | 15 | 25 | 35 | 3 |
| Strength over allowable | 3 | 5 | 8 | 12 | 3.5 in strength, 8 or 15 in buckling (03) |
| Wear rate | 30 | 40 | 60 | 80 | 20 |

For dry mass the belief is centered 60% of the way into the allowance, as document 03 draws it. The example vehicle uses a plain 3% spread around its nominal mass. Document 03 draws strength per part only, so the shared strength offset is a proposal ([PRE-Q8](#10-questions-for-other-teams)).

**The builder and the predictor read the same table.** The generator draws truth from these widths and the agency starts its belief with them. That is why the bands are honest, and a later change must alter both together. Only the draw is secret.

Rare hidden flaws from [document 10](10-failures-and-reliability.md) are not in this table. The band describes a healthy vehicle ([PRE-M4](#pre-m4-rehearsal-runs)).

### PRE-M3 Learning from a test

**F1, Established.** The belief is a mean vector $\mathbf m$ and covariance matrix $P$ over all type offsets, unit offsets and setup biases. A test gives readings $\mathbf y$ with a matrix $H$ that says which offsets each reading feels, and repeat noise $R$:

$$S=HPH^T+R,\qquad K=PH^TS^{-1},\qquad \mathbf m\leftarrow\mathbf m+K(\mathbf y-H\mathbf m),\qquad P\leftarrow P-KHP$$

Average $P$ with its transpose afterwards. Take readings one at a time, so that $S$ is a single number and nothing has to be inverted.

**Why repeating a test teaches little.** The setup bias is one of the unknowns, and every repeat on a stand carries the same one. For one parameter after $n$ repeats, the variance for the unit and its lower limit are

$$V_n=\left[\frac1{\tau^2+\sigma^2}+\frac1{\beta^2+r^2/n}\right]^{-1},\qquad V_\infty=\left[\frac1{\tau^2+\sigma^2}+\frac1{\beta^2}\right]^{-1}$$

For another unit of the type, after $N$ units with one test each on that stand, the variance is $\left[1/\tau^2+1/(\beta^2+(\sigma^2+r^2)/N)\right]^{-1}+\sigma^2$. The tables use the specific impulse of a new engine: $\tau$ = 1%, $\sigma$ = 0.5%, and biases of 0.25% each on thrust and flow, so $\beta$ = 0.354%, with $r$ = 0.212%.

| Repeats on one engine, one stand | 1 | 2 | 4 | 10 | 100 | Limit |
|---|---|---|---|---|---|---|
| Uncertainty of that engine, % | 0.387 | 0.363 | 0.351 | 0.343 | 0.338 | 0.337 |
| Uncertainty of the next engine, % | 0.739 | 0.731 | 0.727 | 0.725 | 0.723 | |

| Different engines, one test each | 1 | 4 | 10 | 30 |
|---|---|---|---|---|
| Uncertainty of the next engine, % | 0.739 | 0.645 | 0.620 | 0.607 |

Four tests on four separate stands give 0.203%. An agency that wrongly treats four repeats on one stand as independent claims that same 0.203% while its real error is about 0.337%.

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
| Teardown | Wear depth, cracks | 2% | 5% | Parts not opened |

**A proof test gives a one-sided fact**, so it doesn't fit the update above. If the strength belief is normal with mean $m$ and spread $s$ and the part survives load $L$, keep $m$ and $s$ and store $L$ as a floor. With $\alpha=(L-m)/s$ and $\Phi$ the normal distribution function, the value at probability $p$ is

$$q_p=m+s \Phi^{-1}\left[\Phi(\alpha)+p(1-\Phi(\alpha))\right]$$

For $m$ = 1.50, $s$ = 0.10 and $L$ = 1.40 times design load, the 90% range moves from 1.336 to 1.664 before the test to 1.416 to 1.673 after it. Ten identical proof tests leave the same range, and each one adds wear. To carry the lesson to the type, replace the belief by a normal one with $\lambda=\varphi(\alpha)/(1-\Phi(\alpha))$, mean $m+s\lambda$ and spread $s\sqrt{1-\lambda(\lambda-\alpha)}$, where $\varphi$ is the normal density.

**Learning from a flight.** Use 16 to 32 readings per flight: speed and altitude at even fractions of each phase, event times, peaks. Compute $H$ and the predicted readings $\mathbf h(\mathbf x)$ from $2n+1$ quick runs around the current best estimate $\mathbf x$, starting at $\mathbf x=\mathbf m$. Then set $\mathbf x\leftarrow\mathbf m+K[\mathbf y-\mathbf h(\mathbf x)-H(\mathbf m-\mathbf x)]$, always with the $\mathbf m$ and $P$ held before the flight. Do this three times, then update $P$ once. Weather and loading of the day join the state as temporary unknowns and are dropped afterwards.

**What would a test teach?** $P$ after an update doesn't depend on the readings, so the Bench can show the answer before the test is run. If $\mathbf j$ is the sensitivity of a predicted quantity to the offsets, one reading with row $\mathbf h$ lowers its variance by $(\mathbf j^TP\mathbf h)^2/(\mathbf h^TP\mathbf h+r^2)$. Show this narrowing beside each available test. In the example, dry mass causes 58% of the variance in apogee, specific impulse 20%, drag 11%, thrust 5%, the altitude part 4%, and load the rest.

**Out of range.** Hold type spreads at 80% at most. Above 20%, use the 128 Sobol runs of PRE-M4, because the response is no longer nearly linear. If a reading lies more than 5 standard deviations from its prediction ($\sqrt S$), don't absorb it. Log a "reading disagrees with belief" event, because the likely cause is a faulty sensor or a hidden flaw.

## 4. Models: bands

### PRE-M4 Rehearsal runs

**F2 runs.** A rehearsal is a headless flight in a copy of the campaign. Its hardware offsets come from the belief, its winds and density from the forecast, its navigation errors from GNC-M14, and its seed differs from the real one. Order the uncertain inputs into a vector of $n$ values with mean $\boldsymbol\mu$ and covariance $C$. Weather enters as the few strongest patterns of its forecast error.

**Default: $2n$ chosen runs.** With $C=LL^T$ and $\mathbf e_k$ the unit vector along input $k$, fly the runs

$$\boldsymbol\mu\pm\sqrt n L\mathbf e_k,\qquad k=1\ldots n$$

The plain average of the runs is the center and their mean squared deviation, divided by $2n$, is the variance. These are the points of the cubature filter [3], a relative of unscented sampling [4] whose weights are all equal and positive. The runs lie $\sqrt n$ spreads from the center, which is 3.6 for the 13 inputs tested here and 4.9 for 24. If that distance alone pushes a run over a limit, use the sensitivities of PRE-M7 with steps of one spread instead, which cost the same number of runs and missed the band width by 0.6%. Limit $n$ to 24: rank inputs by their share of variance in the instruments shown and hold the rest at their mean, provided that they add less than 1% together.

| Method, 13 uncertain inputs | Runs | Error in band width | Error in center, in half widths |
|---|---|---|---|
| Random | 32 | 12.5% | 10.1% |
| Random | 64 | 8.7% | 7.4% |
| Random | 256 | 4.5% | 4.6% |
| Even-spread random (scrambled Sobol [6]) | 64 | 3.8% | 2.4% |
| Same | 128 | 1.6% | 2.5% |
| Chosen points | 26 | 0.3% | 2.5% |

Errors are root mean square over four outputs, against 65,536 runs.

**When the chosen points aren't enough.** They assume that outputs respond smoothly. If any of the runs has a different sequence of events from the others (an engine cut early, a limit crossed, another guidance branch), switch to 128 Sobol runs and take the 5th and 95th percentiles of each group of runs with the same sequence. Show the largest group as the band and the others as named branches.

**Failures inside rehearsals.** Hidden limits are drawn from belief too, so some rehearsals fail. Remove those runs from the band. Report each mechanism as a named threat with its smallest margin, for example "pump inlet pressure comes within 4% of its limit near the end of the burn". Never report how many runs failed, because that is a reliability percentage. The band therefore means: this is what a healthy vehicle will do.

**Quick runs.** Trajectory quantities don't need the full vehicle. Point-mass flight with attitude held on its program, stepped with a fourth-order Runge–Kutta method at up to 1.5 s and landing exactly on each event, reproduced a converged run within 0.002% in apogee and 0.004% in peak dynamic pressure. Quick runs serve sensitivities, learning from flights and large design edits. Bands on temperatures, tanks, control and loads need full runs with the step sizes of the [foundations](00-foundations.md#5-step-sizes).

### PRE-M5 Lining up by event

**F1.** Compare runs at the same point of the flight, not at the same clock time. A flight is divided by its events (ignition, liftoff, staging, shutdown, apex, chute, contact), and each trace is stored against the fraction $s$ from 0 to 1 of its phase, with 64 even samples per phase. Event times get bands of their own.

Without this, bands near events are useless. Burnout in the example falls between 85.3 and 92.5 s in 90% of flights. Lined up by the clock, the 90% band on acceleration is 64 m/s² wide around burnout, because it covers both full thrust and free fall. Lined up by event, it is never wider than 8.0 m/s².

**Live display.** The current phase has not ended, so its fraction isn't known. Plot the band against time since the last event, using the center run's phase length to convert $s$ to seconds. Draw the next event as a time window. When it happens, restart the comparison from it. If the window passes without the event, log "event overdue". An event counts when a sensor reports it, never when only the truth knows it.

### PRE-M6 Two bands

**F1.** With center $c$ and standard deviation $s$ for one channel at one point of the flight:

| Band | Limits | Means | Used for |
|---|---|---|---|
| Moment band | $c\pm1.645s$ | At any given moment, 90% of healthy flights are inside | The band drawn beside every instrument |
| Whole-trace band | $c\pm f_{90}s$ | 90% of healthy flights stay inside on every channel for the whole phase | Marking a gap that deserves attention |
| Certification band | $c\pm f_{99}s$ | 99% do so | Deciding whether reality matched the prediction |

The distinction matters because a flight has many chances to step outside. In the example, with 35 predicted values, only 42.7% of healthy flights stayed inside all their moment bands. If certification used the moment band, more than half of all perfect flights would be refused.

To find the factors, keep the $2n$ runs as a matrix $D$ of deviations from the center divided by $\sqrt{2n}$, one row per run and one column per channel and sample. Divide each column by its $s$ to get $\hat D$, multiply 2,000 fixed vectors of $2n$ unit normal draws by $\hat D$, and take the largest absolute value in each product. The 90th and 99th percentiles of those are $f_{90}$ and $f_{99}$. The example gave 2.57 and 3.35, and 89.2% and 98.6% of flights stayed inside. Vehicles with more channels need larger factors, so compute them for each flight plan.

An instrument reading adds its own error. The drawn band uses $\sqrt{s^2+\sigma_{sensor}^2}$, because it is compared with a reading.

### PRE-M7 Instant feedback while designing

**F1.** For each channel, sample and event time, store the center $c$, the sensitivities $J$ to the $n$ hidden offsets, and the sensitivities $J_p$ to the design values on screen. All come from two runs per input. When a design value changes by $\Delta\mathbf p$:

$$c'=c+J_p\Delta\mathbf p,\qquad s'^2=\sum_k(J L\mathbf e_k)^2$$

$J$ is held fixed, and $L$ changes only when belief does. The linear band's half width was within 0.6% of the reference.

| Edit: propellant, dry mass | Apogee, exact | Apogee, linear | Error in half widths |
|---|---|---|---|
| +2%, +1% | 207.04 km | 207.11 km | 0.004 |
| +5%, +2.5% | 209.67 | 210.17 | 0.02 |
| +10%, +5% | 213.27 | 215.27 | 0.09 |
| +20%, +10% | 217.78 | 225.47 | 0.35 |

Start new quick runs in the background when any design value has moved more than 5%, and at once if the edit adds, removes or reorders an event. Until they finish, draw the band dashed.

### PRE-M8 Updating in flight

**F1.** Early readings narrow the rest of the band without new runs, because the stored runs already show how early and late values move together. Take one reading $y$ of channel-sample $i$ with error $\sigma$. With $\mathbf a$ the $i$-th column of $D$ divided by $\sigma$:

$$q=1+\mathbf a\cdot\mathbf a,\quad \mathbf g=D^T\mathbf a,\quad \mathbf c\leftarrow\mathbf c+\frac{\mathbf g(y-c_i)}{\sigma q},\quad D\leftarrow D-\frac{1-1/\sqrt q}{\mathbf a\cdot\mathbf a} \mathbf a\mathbf g^T$$

The new variance of each column is its sum of squares. Feed in navigation speed and altitude and any slow, trusted channel once every 5 s. Never use the truth, and never use two readings that share a sensor bias as if they were independent: add the bias as another row of $D$.

| Point in the flight | Half width of the apogee band | Coverage |
|---|---|---|
| Before launch | 9.81 km | 90.1% |
| 1/4 of the burn | 8.17 km | 89.9% |
| 1/2 | 4.68 km | 89.7% |
| 3/4 | 1.54 km | 88.8% |
| Burnout | 0.17 km | 88.7% |

The loss at burnout is real: three further sets of 2,048 seeds gave 87.9 to 88.8%. By then the band is so narrow that the errors of the linear method show. Widen $s$ by 5% in the last third of a phase, which gave 89.9 to 90.3% at burnout over the four sets. The script prints only the first set. To repeat the others, change its seed 1951 to 7, 8 and 9.

**When something goes wrong.** The display must not give away what the sensors have not seen.

1. An undetected fault changes nothing in the band. The live trace walks out of it, and that gap is the clue. With a hidden thrust loss at half burn, acceleration leaves a band of three standard deviations, plus a small allowance for the sensor, after 0.2 s for a 10% loss and 14.4 s for a 5% loss. A 2% loss never leaves it. Speed takes 16.6 s and 38.5 s for the same two losses.
2. When a trace stays outside its whole-trace band for 0.5 s, log a gap event and stop updating the band from that channel. Otherwise the band would follow the fault and hide it.
3. When a sensor, the crew or an automatic system identifies the fault, freeze the old band and draw it faded as "the plan". Start new runs from the estimated current state, with the fault included. If document 10's diagnosis lists several candidates, give each its own runs and draw the envelope of their bands.
4. Until new runs finish, show the estimated trace without a band and the words "prediction being recomputed".
5. Use quick runs for the new band first, and full ones when the next decision point is far enough away.

### PRE-M9 Range of demonstrated conditions

**F1, Tuned limits.** The range says where a vehicle block and a procedure have been shown to work together. Delegated flights must stay inside it ([foundations, section 4.4](00-foundations.md#44-delegated-flights)). Each pair stores up to 32 clean flights, each as a point in the conditions below, divided by the length scale. When the list is full, a new flight replaces whichever stored one lies closest to another.

| Condition | Length scale | Harsher is |
|---|---|---|
| Payload mass over design payload | 0.3 | higher |
| Peak dynamic pressure, peak acceleration, each over design limit | 0.15 | higher |
| Wind aloft, surface wind | 15 m/s, 4 m/s | higher |
| Air temperature at launch, propellant temperature | 12 K, 5 K | neither |
| Burn time and starts, each over design life | 0.25 | higher |
| Peak heat flux, total heat, each over design value | 0.2 | higher |
| Touchdown speed over design limit | 0.2 | higher |
| Time since launch or refurbishment, natural logarithm | 0.7 | higher |

**Novelty** $\nu$, from 0 to 1, is the share of the condition-dependent uncertainty that the demonstrated flights leave at a new point $\mathbf z$. With $k(\mathbf z,\mathbf z')=e^{-|\mathbf z-\mathbf z'|^2/2}$, $\mathbf k$ its values against the stored flights and $\mathcal K$ its matrix among them:

$$\nu(\mathbf z)=1-\mathbf k^T(\mathcal K+0.05 E)^{-1}\mathbf k$$

where $E$ is the identity matrix. A point is **inside the range** when $\nu\le0.25$. The limit is Tuned.

| Demonstrated so far, along one condition | Edge of the range beyond the last flight, in lengths |
|---|---|
| One flight | 0.49 |
| Ten identical flights | 0.53 |
| Two flights 1 length apart | 0.56 |
| Three flights 1 length apart | 0.58 |

Two flights join into one unbroken range if they are at most 1.71 lengths apart. Small differences add up: a flight that is 0.25 lengths off on each of five conditions has $\nu$ = 0.30 and is outside.

**Milder conditions count as covered.** For conditions where harsher is higher, also compute $\nu$ at the points obtained by raising $\mathbf z$ to each stored flight's harsher values, and use the smallest result.

**Extrapolation penalty.** Outside the range nothing is forbidden, but the band widens by itself. Add an independent offset with variance $\nu\tau_z^2$ to thrust, drag, conductivity and wear, where $\tau_z$ is half the starting width in PRE-M2. The same term belongs in the truth, as a type offset over these conditions, or coverage would fail. At 1 length beyond a single flight $\nu$ is 0.65, and at 2 it is 0.98.

A flight adds a point when it met its goals and stayed inside the certification band. The display shows the range one condition at a time, with the others at the values planned.

## 5. Models: the record and its explanation

### PRE-M10 Event log

**Exact record.** Each event takes 64 bytes and is never edited. The log covers the whole life of a serial number, from design decision to scrapping, because causes often lie on the ground.

| Field | Type | Meaning |
|---|---|---|
| time | 64-bit integer | 100 ns ticks from J2000 TDB |
| id | 32-bit | Order within the campaign's log |
| object, component | 32-bit each | Serial numbers |
| type | 16-bit | From the event table |
| quantity | 16-bit | Which quantity, and through it the unit |
| value, limit | 64-bit real each | Value at the event and the limit that it met |
| expected | 32-bit real | Center of the prediction at that moment |
| first link, number of links | 32-bit, 8-bit | Where its causes are stored |
| severity, regime, flags | 8-bit each | Flags: seen live, automatic, crewed, on the ground |
| first seen, seen by | 64-bit, 32-bit | Time and sensor of the first observation, zero if none |

A link takes 12 bytes: child and parent ids, kind, flags, and share in units of 0.01%. A parent must have a smaller id than its child, so loops can't form. An event with no first observation is hidden: no display, script or alarm may mention it until a sensor or the cause walk reveals it. This answers SWX-Q8 of [document 08](08-space-weather-and-radiation.md), where the log must not announce the heliopause before the player's instruments do.

| Kind of link | Meaning | Example |
|---|---|---|
| Caused | The parent started the child | Strut breaks, bottle comes loose |
| Enabled | The parent made it possible, earlier | Switch rated for the wrong voltage |
| Contributed | The parent supplied part of a sum | Hot turbine added wear |
| Commanded | A person, script or autopilot ordered it | Fans on |
| Observed | A sensor reported the parent | Pressure reading |

**What is logged.** Commands and their source, procedure steps, phase changes, regime changes, limits crossed in either direction, fault onset and every change in HEALTH, first contact, environment onsets, first observation by each sensor, gap events, and on the ground every design decision, build, inspection, test, repair, transport and calibration.

**How links are made.** Each quantity that an event can change remembers the id of the last event that changed it. When a limit is crossed, the inputs of that comparison are known, and their remembered ids become the parents. The hidden limit is one of the inputs, and its parent is the build record of that unit.

**Shares.** Let $M$ be the natural logarithm of exposure over limit. Compare $M$ at the actual inputs with $M$ at the reference inputs, which are the prediction's center and the believed limit. The share of an input is the change it makes, averaged over all orders of switching the inputs from reference to actual (the Shapley value). This takes $2^k$ evaluations for $k$ inputs. Allow at most six and group the rest. Where the comparison is only yes or no, divide the share equally among the parents. An input that worked against the failure has a negative share. The report lists it but the walk doesn't follow it.

An engine using the damage law of PRP-M11 shows it. The plan reached 75% of its limit. In reality chamber pressure ran 3% high, the turbine 15 K hot, and the unit's limit was 20% low, so damage reached 216% of the limit. The turbine accounts for 57% of the change, pressure for 22%, and the weaker unit for 21%.

**Storage.** Raw traces at 10 Hz are too large to keep for long flights. Keep the fewest samples whose connecting lines stay within 0.1% of full scale: of 889 samples per trace in the example, 17 to 39 remained. Sensor noise isn't stored, because the keyed generator can remake it.

| Flight | Events (estimate) | Events and links | Raw 10 Hz traces | Thinned traces (estimate) |
|---|---|---|---|---|
| Suborbital, 15 min, 150 channels | 600 | 0.05 MB | 5.4 MB | 0.2 MB |
| Ascent, 10 min, 400 channels | 2,000 | 0.16 MB | 9.6 MB | 0.4 MB |
| Moon mission, 8 days, 600 channels | 20,000 | 1.6 MB | 16,600 MB | 20 MB |

Keep the full record for failures, first flights and anything the player pins. For routine flights keep events, peaks and the demonstrated point.

### PRE-M11 Walking back to the causes

**Exact algorithm.** The walk starts at the failure and goes from each event to its parents, latest first. What it may show depends on **evidence**. Each event type lists the kinds of evidence that would reveal it: a sensor channel that was fitted, working and received on the ground, a ground record, a recovered part, or a test done afterwards. The component that failed and the time are always known, at no cost.

```text
shown = {failure};  todo = [failure]
while todo is not empty:
    e = latest event in todo; remove it
    for each link (e, parent, kind, share) with share >= 10%:
        if some evidence for parent is available:
            draw the link; if parent is new, add it to shown and todo
        else:
            mark a gap below e
    if e has no links with share >= 10%: e is an origin
```

It visits each event and link at most once. Data counts only if it reached the ground or a recorder that was recovered. A sensor whose last seconds were still waiting for transmission reveals nothing about them.

**At a gap** the report says "unknown beyond this point" and gives two lists, both built from public knowledge and never from the hidden log. The first holds logged events that could cause this kind of failure according to the failure table of document 10, including innocent ones. The second holds the instruments that would have told them apart. The player can then spend workforce time on a **replica test**: a rehearsal or stand test with one candidate built in. The result is read from the record: if the candidate is a true parent, the link becomes shown, and if not, it is struck off.

**Several causes.** After the walk, test each shown origin. Copy the true state from before that origin, set it to its reference value, and fly again to the time of the failure plus one phase.

| Result | Wording |
|---|---|
| Removing it alone prevents the failure | "Without this, the failure would not have happened" |
| Removing it alone changes nothing, but removing it with one other does | "Either of these was enough" |
| Neither | "Contributed", with its share |

Five origins need at most 15 runs (5 single, 10 pairs). This follows the idea that a cause is something whose removal, in the right circumstances, changes the outcome [7]. Give a wording only to origins that are shown.

**Text** comes from templates filled with the record's fields: "At [time], [component] [verb for type]. [Quantity] reached [value], above its limit of [limit]; [expected] was predicted." An origin gets a category: design, build, procedure, command, environment, or earlier damage.

### PRE-M12 The last good moment

**Definition.** Take the failure at time $t_F$ and a list of actions that the crew, controllers or automatic systems could really have taken: shut down, throttle, abort, hold, skip the next step, switch to a backup. Let $S(t)=1$ if, in an exact copy of the true flight, starting at least one of them at time $t$ avoids the loss. The last good moment is

$$t^\ast=\sup\{t<t_F: S(t)=1\}$$

"Avoids the loss" means that the crew survives, or for uncrewed flights that the vehicle is recovered or can continue. The action starts at $t$, so the report also gives the moment at which the order had to be decided, which is earlier by reaction time and by signal travel time.

**Computation.** $S(t)$ can switch more than once. An escape system may be useless around peak dynamic pressure and work again later. Bisection over the whole flight is therefore wrong. In the test, plain bisection returned 38.0 s, the start of the bad interval, where the true answer was 59.0 s.

1. Collect marks: go/no-go points, staging, changes in available abort modes, and every event on the cause chain.
2. Go backwards through the intervals between marks. In each, try just before its end, its middle and its start.
3. In the first interval where something works, bisect to 0.05 s. Bisection is valid if $S$ switches at most once between two marks.
4. If no interval works, search the ground record: for each decision on the shown chain, latest first, try "part rejected" or "step not done".

Copies start from snapshots taken every 10 s and at every mark, and run until safe or lost. The tests needed 4 to 16 runs.

**Relation to go/no-go points.** The report gives three times together: the last good moment, the last go/no-go point before it at which "no go" would have saved the flight, and the first moment at which any instrument showed a problem. If the first sign came before the last good moment, there was time to act. If it came after, no action in flight could have been expected, and the lesson is about instruments or design. The report must say so plainly, especially after a loss of crew.

**These copies use the truth**, unlike rehearsals. They run only after the flight has ended, and they may show only a time, an action and the parts of the chain already revealed. When the player replays from the last good moment, set the revealed causes to their true values and leave everything else at belief. If the replay then doesn't fail, the chain is incomplete, and the game says so.

## 6. Time warp, packets and cost

**Warp.** Events carry solved times, so the log, links and shares are the same at any warp. In Coast, bands on orbit and consumables use the orbit-averaged equations and are updated at each navigation fix. In Campaign, only event times, stocks and margins have bands, from sensitivities. Belief changes only at logged events. A delegated flight writes the same log and is judged against the same bands.

| Packet | Read | Written |
|---|---|---|
| ENV, MASS, FORCE, HEAT, POWER, FLUID, DOSE, LOAD | Every channel an instrument shows | |
| HEALTH | Faults, damage, hidden limits (cause analysis only) | |
| COMMAND | Every command, with its source | |
| BELIEF (new) | | Mean and covariance of offsets, per block and serial number |
| PREDICT (new) | | Per channel: phase, center, spread, both factors, event windows |

| Object | State | Work | When |
|---|---|---|---|
| Belief of one block with its active units | Up to 96 values and their covariance, 37 kB | 28,000 operations per reading | After a test |
| Hidden type offsets | None stored; remade from the seed | 64 cosines per value | At design and build |
| Sensitivities, 200 channels × 200 samples × 36 inputs | 5.8 MB | 2.9 million operations to redraw every band | On each edit |
| Runs matrix $D$, $n$ = 24 | 7.7 MB | 7.7 million operations per reading | One to four readings per 5 s |
| Demonstrated range | 32 points × 12 values, 3 kB | 35,000 operations per query | On plan change |
| Quick run, 90 steps | 10 values | about 0.1 million operations | Batches of 2n |
| Full run, 9-minute ascent | One vehicle copy | 54,000 steps of 10 ms | 48 runs per prediction |

We budget 10 million operations per simulated second for a full run. The sibling documents published so far add up to roughly 4 million. At a billion useful operations per second, one ascent then takes 5.4 core-seconds and a 48-run prediction 259, or about half a minute on eight background cores. A 15-minute suborbital flight takes 432 core-seconds. The Bench therefore shows bands from quick runs at once and replaces them when the full ones arrive.

**Handed to document 10:** predicted margins that fall inside the whole-trace band (inspection advised), wear added by each proof test or static fire, and readings that disagree with belief by more than 5 standard deviations.

## 7. Validation

The script runs 60 comparisons in about 35 seconds. 59 meet their tolerance.

### Calibration

A 90% band is right when it holds the truth in 90% of independent campaigns. For each of 2,048 seeds the script draws hidden type offsets, unit offsets, stand biases, weather and loads. It then simulates the tests with noise, updates the belief, predicts the flight of unit B with 26 runs, and flies the true unit B with the same equations. Sampling error is 0.66 points, and the tolerance is 2 points, about three times that.

| What the agency did | Apogee half width | Peak dynamic pressure half width | Apogee coverage | Mean coverage, 35 values |
|---|---|---|---|---|
| Nothing | 22.17 km | 3.51 kPa | 90.8% | 90.4% |
| 1 static fire of B | 19.61 | 2.40 | 90.1% | 89.8% |
| 10 static fires of B, same stand | 19.53 | 2.39 | 90.5% | 89.9% |
| 1 static fire, B weighed | 9.81 | 2.21 | 90.1% | 90.1% |
| 10 static fires, B weighed | 9.64 | 2.21 | 89.9% | 90.1% |
| Sister unit A fired, weighed and flown; B fired and weighed | 4.67 | 0.93 | 89.7% | 89.4% |
| *Control:* 10 fires, weighed, repeats wrongly taken as independent | 9.11 | 2.20 | 87.8% | 84.0% |

The lowest coverage among the headline values was 88.5%, for peak dynamic pressure after the sister unit's flight. The last row shows that the test can catch a false belief. Its mean coverage falls to 84.0%, the worst value to 59.4%, and the 90% range for the engine's specific impulse holds the truth only 46.6% of the time.

**The release test** repeats this on the real implementation, for one vehicle of each family and at least 2,000 seeds. Coverage must be within 2 points of 90% for each headline quantity and averaged over all channels, and the truth's rank within the predicted distribution must be uniform (ten bins, chi-square probability above 0.01). Flights with a failure are left out and counted separately. Among predictions that pass, narrower is better [8].

### Cases

| Case | What | Computed | Reference | Status |
|---|---|---|---|---|
| PRE-V1 | Update against closed form, 1 to 100 repeats | equal to 10⁻¹² | Analytic | Checked, pass |
| PRE-V2 | Correlation of type offsets at 0, 0.5, 1, 2 lengths | 1.007, 0.885, 0.604, 0.133 | 1, 0.882, 0.607, 0.135 | Checked, pass (0.03) |
| PRE-V3 | Belief after a proof test, mean and spread | 1.5288, 0.07935 | Numerical integration | Checked, pass (0.01%) |
| PRE-V4 | Flight model: rocket equation; 60 against 1,200 steps | −5 × 10⁻⁵%; −0.0014% | Analytic | Checked, pass |
| PRE-V5 | Band width from 26 chosen and 128 Sobol runs | 0.3%, 1.6% | 65,536 runs | Checked, pass (3%, 5%) |
| PRE-V6 | Acceleration band by event and by clock, m/s² | 8.0, 64.1 | | Shown, no reference |
| PRE-V7 | Linear center after a 5% edit, in half widths | 0.02 | Exact run | Checked, pass (0.2) |
| PRE-V8 | Coverage of apogee and mean of 35 values, six programs | 89.4 to 90.8% | 90% | Checked, pass (2 points) |
| PRE-V8 | Rank histogram, chi-square probability | 0.17 | above 0.01 | Checked, pass |
| PRE-V8 | Control: burnout speed coverage when repeats are taken as independent | 88.2% | below 87% | Checked, **miss** |
| PRE-V8 | Control: specific impulse coverage, same mistake | 46.6% | 45.1%, closed form | Checked, pass (3 points) |
| PRE-V9 | Flights wholly inside the 90% and 99% whole-trace bands | 89.2%, 98.6% | 90%, 99% | Checked, pass |
| PRE-V10 | Apogee coverage after updating at half burn and burnout | 89.7%, 88.7% | 90% | Checked, pass (2.5 points) |
| PRE-V11 | Time for a hidden thrust loss to show | see PRE-M8 | | Shown, no reference |
| PRE-V12 | Edge of the range after one flight | 0.4888 | 0.4888, closed form | Checked, pass |
| PRE-V13 | Event record size | 64 bytes | 64 | Checked, pass |
| PRE-V14 | Walk against brute force on 2,000 random logs | 0 differences | 0 | Checked, pass |
| PRE-V14 | Necessity test on four known combinations | 4 of 4 | 4 | Checked, pass |
| PRE-V15 | Three accidents: origins reached with full evidence | 3 of 3 | 3 | Checked, pass; see below |
| PRE-V16 | Last good moment, four cases | within 0.05 s | Closed form | Checked, pass (0.1 s) |
| PRE-V18 | Saturn V first-stage thrust and flow, predicted before flight and rebuilt after, for several flights [9] | | Inside bands made from the PRE-M2 widths | Target |
| PRE-V19 | Calibration on the real implementation, every family | | 90 ± 2% | Target |
| PRE-V20 | Same log, shares and chain at any warp and on any platform | | Identical | Target |

PRE-V17 is the cost estimate, not a comparison.

**The miss.** Before running the control we guessed that burnout speed would show the mistake clearly, with coverage below 87%. It came out at 88.2%, because 77% of the remaining variance in burnout speed comes from drag and the altitude part, which a static fire can't see, so an error in the engine estimate hardly matters there. The threshold was a poor guess, not an error in the model. We kept the case as it was and added the specific-impulse control, which has a closed-form answer.

**What these cases don't show.** Truth and prediction share one set of equations and one table of widths, so good coverage proves that the mathematics is sound, not that the widths are realistic. PRE-V18 is the case that would test them. PRE-V15 checks bookkeeping on hand-made logs, not whether the full simulation would produce those accidents.

## 8. Three accidents as worked examples

The [Apollo 13 Review Board report](https://www.nasa.gov/wp-content/uploads/static/history/afj/ap13fj/pdf/report-of-a13-review-board-19700615-19700076776.pdf) [10], NASA's [public summary on CRS-7](https://www.nasa.gov/wp-content/uploads/2018/03/public_summary_nasa_irt_spacex_crs-7_final.pdf) [11] and the [Ariane 501 inquiry report](https://www.dcs.gla.ac.uk/~johnson/teaching/safety/reports/ariane5.html) [12] were found by search but couldn't be opened. **Every fact, time and number in this section is from memory and unconfirmed.** Check each against its report before it becomes a fixture. The game itself uses fictional agencies. These cases test the machinery and are not content.

### Apollo 13, oxygen tank 2, April 1970

An oxygen tank in the service module failed on the way to the Moon. The three crew members came home using the lunar module.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Heater supply on the ground raised from 28 to 65 V; thermostat switches never changed to match | origin: design | Ground records |
| Tank shelf dropped about 5 cm at the factory | origin: earlier damage | Ground records |
| Tank would not empty normally after a countdown test | the drop, probably | Replica test |
| Heaters run for about 8 hours to boil the oxygen off | the tank not emptying | Ground records |
| Switches welded shut | 65 V supply; long heating | Replica test |
| Heater tube reached about 1,000 °F; the gauge could not read that high | welded switches; long heating | Replica test, or a gauge with a wider range |
| Insulation on the fan wires damaged | the heat | Replica test |
| Fans switched on, a routine step | origin: command | Voice, current trace |
| Short circuit about 3 s later | damaged insulation; fans | Current trace |
| Fire in the tank, pressure rising | the short | Tank pressure |
| Tank failed about 93 s after the fans were started | the fire | Always known |

| Evidence available | Events shown, of 11 | Origins reached |
|---|---|---|
| None | 1 | none, unknown beyond this point |
| Flight data | 4 | the fan command |
| Flight data and ground records | 4 | the fan command, with the ground events listed as candidates |
| The same and replica tests | 11 | voltage mismatch, the drop, the fan command |

The third row is the useful lesson. The paperwork was there, but the damaged wiring that connects it to the short left no trace in flight, so only tests afterwards could close the gap. Replica tests did that in the real investigation. The fan command was needed for the failure, and it was a correct, routine action. The template for a commanded origin must therefore say "the order was correct and the hardware was already damaged" when the command was inside its procedure. The last good moment lies on the ground, at the decision to fly the tank after the long heating.

### Falcon 9, CRS-7, June 2015

A strut that held a helium bottle inside the second stage's oxygen tank broke about 139 s after liftoff. Helium escaped, the tank burst and the cargo flight was lost. Nobody was aboard. From the first sign to the end of the data took about 0.9 s.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Industrial-grade part used without the margin that its maker advised | origin: design | Ground records |
| This part weaker than its rating | origin: build | Tests on parts from the same batch |
| Acceleration of about 3.2 g loads the strut | origin: normal flight | Accelerometer |
| Strut breaks at a load far below its rating | all three | Vibration sensors, by the arrival times of the shock |
| Bottle breaks free, helium released | the strut | Helium pressure |
| Tank pressure rises past its limit | the helium | Tank pressure |
| Tank bursts | the pressure | Always known |

With tank pressure alone the walk shows 2 of 7 events. With the flown instruments it shows 5, reaches the normal acceleration as an origin and reports two hidden parents. With records and batch tests it shows all 7. The company and NASA's review team weighed the two remaining origins differently, the company favoring a defective part and NASA's team calling the choice of part a design error. The game must be able to say the same: "several causes, and the evidence doesn't separate them". The necessity test does separate them, so its wording is held back until the replica tests are done. The 0.9 s also shows why evidence counts only once it is received. The last good moment in flight doesn't exist, because no action could be taken in the time.

### Ariane 501, June 1996

The first Ariane 5 turned sharply about 37 s after its main engine started, broke up and destroyed itself. It carried four Cluster science satellites and no people.

| Event | Parents | Evidence that shows it |
|---|---|---|
| Alignment software kept from Ariane 4, where it had a use after liftoff | origin: design | Software records |
| One number conversion left without protection | origin: design | Software records |
| No test made with the new rocket's trajectory | origin: procedure | Software records |
| Horizontal speed much higher than on Ariane 4 | origin: normal flight | Guidance data |
| Backup inertial unit stops on the overflow, 36.6 s | the four above | Guidance data |
| Active unit stops on the same overflow, 0.07 s later | the same four | Guidance data |
| Flight computer reads an error message as flight data | both units | Guidance data |
| Nozzles swing fully over | the false data | Nozzle position |
| Angle of attack passes 20° | the nozzles | Attitude |
| Boosters separate and the vehicle destroys itself, about 39 s | the angle | Always known |

Attitude alone shows 2 of 10 events, nozzle position adds one, and inertial unit data brings it to 7 with all software causes still hidden. Software records complete it. This fixture tests **common causes**. A naive report would list two failed units as two causes. The walk passes through both and finds the same four origins behind them, so the text must read "both units failed for the same reason, and the backup could not help". The last good moment is again on the ground, where any one of three decisions would have been enough.

## 9. What is uncertain or speculative

- **The accident facts are unconfirmed**, as stated above.
- **The starting widths are Tuned.** Three sources could anchor them and were found but not opened: the X-33 aerodynamic uncertainty report [13] for drag, a paper on statistical modeling of heat-shield uncertainty [14] for conductivity, and the AIAA mass properties standard [15], which document 03 also needs, for mass growth.
- **Mass growth isn't normal.** Document 03 cuts growth off at zero, which puts about 7% of designs exactly there. Coverage with that cut hasn't been tested.
- **Coverage was tested only for one rocket type** in vertical flight, with 13 uncertain inputs and no wind steering, staging or guidance. Entry, landing and docking have sharper branches.
- **The range table and its 0.25 limit** are design choices. Playtests should set them.
- **The 10% cut on shares** could hide a failure made of many small causes. If the shown shares add up to less than 70%, the report must say "many small causes".

Nothing here is Speculative in the sense of the foundations.

## 10. Questions for other teams

- **PRE-Q1 (02).** PRP-M18 says that the type offset shrinks with test experience and that four tests bring 1% down to 0.12%. Here the hidden offset never changes and only the agency's uncertainty shrinks. On one stand it can't fall below the stand's own bias: with bias on both thrust and flow, the limit for one engine is 0.34%. Can 02 adopt this wording?
- **PRE-Q2 (foundations, section 8).** Type offsets need a row in the chance table: "Design, from the campaign seed as a function of the design".
- **PRE-Q3 (foundations, section 7).** "A 90% band has to contain the true trace 90% of the time" should name the moment band, and certification should name the 99% whole-trace band.
- **PRE-Q4 (foundations, section 7).** After-flight copies that use the truth are a third kind of copy, beside rehearsals and delegated flights. May they be added, with the limits on what they reveal?
- **PRE-Q5 (10).** The cause walk needs, for each failure type, its possible parent types and the evidence that reveals each. Can the failure table carry both columns?
- **PRE-Q6 (04, 14).** Can forecast errors in wind and density be supplied as at most six patterns with their spreads?
- **PRE-Q7 (05).** Which data are still aboard, untransmitted, when a vehicle is lost? The walk needs the delay of each channel.
- **PRE-Q8 (03).** Growth should be one draw per design and not per vehicle, or weighing one unit teaches nothing about the next. Is it? Can strength also get an offset shared by the whole type, so that a test to destruction teaches something about the units that fly?
- **PRE-Q9 (all owners).** Every owner needs to name the uncertain parameters behind its channels, so that they can join the PRE-M2 table.

## 11. Sources

No page could be opened while this was written. Each source below was seen in a search result, by title or by file name, but **not read**. Dates and full titles beyond what the results showed are from memory. Methods marked Established are standard, and the script checks their equations independently.

1. Gelman and Hill, *Data Analysis Using Regression and Multilevel/Hierarchical Models*, 2006. [Copy at Carnegie Mellon](https://www.stat.cmu.edu/~brian/valerie/617-2022/0%20-%20books/0521867061%20-%20Andrew%20Gelman%20-%20Data%20Analysis%20Using%20Regression%20and%20Multilevel~Hierarchical%20Models%20%5b2006%5d.PDF).
2. Kennedy and O'Hagan, *Bayesian calibration of computer models*, 2001. [Copy at Ohio State](https://www.asc.ohio-state.edu/statistics/comp_exp/jour.club/kennedy01.pdf). Background for offsets that vary with conditions.
3. Arasaratnam and Haykin, *Cubature Kalman Filters*, IEEE Transactions on Automatic Control, 2009. [IEEE](https://ieeexplore.ieee.org/document/4982682/references).
4. Julier and Uhlmann, *Unscented Filtering and Nonlinear Estimation*, Proceedings of the IEEE, 2004. [IEEE](https://ieeexplore.ieee.org/abstract/document/1271397).
5. Rahimi and Recht, *Random Features for Large-Scale Kernel Machines*, 2007. [NeurIPS](https://papers.nips.cc/paper/3182-random-features-for-large-scale-kernel-machines).
6. Owen, *On dropping the first Sobol' point*, 2020. [arXiv 2008.08051](https://arxiv.org/abs/2008.08051).
7. Halpern and Pearl, *Causes and Explanations: A Structural-Model Approach. Part I: Causes*. [arXiv cs/0011012](https://arxiv.org/abs/cs/0011012).
8. Gneiting, Balabdaoui and Raftery, *Probabilistic forecasts, calibration and sharpness*, Journal of the Royal Statistical Society B, 2007. [Copy at the University of Washington](https://sites.stat.washington.edu/people/raftery/Research/PDF/Gneiting2007jrssb.pdf).
9. NASA, *Saturn V Flight Evaluation Trend Report, AS-501 through 508*. [Copy at ibiblio](https://www.ibiblio.org/apollo/Documents/Saturn_V_Flight_Evaluation_Trend_Report_AS-501_thru_508.pdf).
10. NASA, *Report of Apollo 13 Review Board*, 15 June 1970, linked in section 8. NASA also has a [short account of the accident](https://nssdc.gsfc.nasa.gov/planetary/lunar/ap13acc.html).
11. NASA Independent Review Team, *SpaceX CRS-7 Accident Investigation Report, Public Summary*, 2018, linked in section 8. See also SpaceNews, [*NASA investigation linked 2015 Falcon 9 failure to design error*](https://spacenews.com/nasa-investigation-linked-2015-falcon-9-failure-to-design-error/), and NASA's blog, [*SpaceX Details Preliminary Investigation Findings*](https://blogs.nasa.gov/spacex/2015/07/21/spacex-details-preliminary-investigation-findings/), 21 July 2015.
12. Ariane 501 Inquiry Board, report dated Paris, 19 July 1996, linked in section 8. See also ESA, [*Ariane 501 – Presentation of Inquiry Board report*](https://www.esa.int/Newsroom/Press_Releases/Ariane_501_-_Presentation_of_Inquiry_Board_report).
13. Returned by a search for the X-33 aerodynamic uncertainty model: [NTRS 19980055123](https://ntrs.nasa.gov/citations/19980055123). The result showed no title. Confirm it before citing.
14. Returned by a search for work by Wright, Bose and Chen on heat-shield uncertainty: [NTRS 20080018722](https://ntrs.nasa.gov/citations/20080018722). The result showed no title. Confirm it before citing.
15. ANSI/AIAA S-120A-2015, *Mass Properties Control for Space Systems*. [Standard's page](https://webstore.ansi.org/standards/aiaa/ansiaiaa120a2015).
