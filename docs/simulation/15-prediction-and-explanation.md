# Prediction and explanation

## 1. What this covers

Before a flight, every instrument shows the trace the agency expects, with an uncertainty band around it. After a flight, every failure can be traced back to its physical causes, as far as the evidence allows. This document gives the mathematics for both. It owns the agency's estimate of its own hardware, the bands, the range of conditions in which a vehicle has been demonstrated, the event log, the cause chain, the scoring of possible faults, and the last moment at which a flight could have been saved. Identifiers start with PRE.

**What the player notices.** Weighing the vehicle narrows the band more than a tenth static fire does. A design that copies an old one starts with a narrow band, and a radical one starts with a wide band. The band shrinks as a flight goes well. A failed flight always names the part and the moment, and better instruments reveal more of what came before.

**Main results**, from [checks/check_15_prediction.py](checks/check_15_prediction.py), which flies an invented suborbital rocket in thousands of simulated campaigns, each with its own hidden truth:

- The 90% band on apogee held the truth in 89.6 to 90.8% of 2,048 campaigns, for each of seven test programs.
- Once a vehicle has been static-fired and weighed, the engine is no longer the main unknown. Nine more fires on the same stand narrow the apogee band by 1.7%, ten fires on ten stands by 7.2%, and firing, weighing and flying a sister unit by 52%.
- A band that is right 90% of the time at each moment is left at some point by 57% of healthy flights. Certification therefore uses a wider band ([PRE-M6](#pre-m6-two-bands-and-certification)).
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
| Cause links | Exact record | Rules chosen by us | Causes with a share below 10% are not shown |
| Last good moment | F2 runs | Definition chosen by us | 0.05 s, if the outcome switches at most once between two marks |

**Left out.** Unequal tails on the band, learning that passes from a new design back to its parent, and overlooked physics. The prediction uses the same equations as the truth, so the agency is wrong only about parameters. Offsets that vary with conditions stand in for errors of theory.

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

**The type offset never changes, and copying a design can't redraw it.** Testing only shrinks the agency's uncertainty about it. It is a fixed random function of the design variables $\mathbf w$ and of the flight's conditions $\mathbf z$, which are the 13 conditions of [PRE-M9](#pre-m9-range-of-demonstrated-conditions). Each is divided by a correlation length, the distance over which behavior stays alike:

$$g_j=\tau_j\left[\sqrt{1-\gamma^2} f_{1}(\mathbf w)+\gamma f_{2}(\mathbf w,\mathbf z)\right],\qquad f(\mathbf v)=\sqrt{\tfrac2K}\sum_{k=1}^{K}\cos(\boldsymbol\omega_k\cdot\mathbf v+\phi_k)$$

There are $K=64$ waves [5]. Each component of $\boldsymbol\omega_k$ is a unit normal draw and $\phi_k$ is uniform from 0 to $2\pi$, keyed by campaign seed, family, parameter and $k$. Two points a distance $\delta$ apart then have a correlation of $e^{-\delta^2/2}$. $\gamma$ is ½ for thrust, drag, conductivity and wear and 0 for the rest (Tuned).

| Design variable | Correlation length (Tuned) |
|---|---|
| Engine: ln chamber pressure, ln thrust, ln expansion ratio, mixture ratio over best | 0.5, 1.0, 0.7, 0.15 |
| Structure: ln diameter, ln load per area, ln tank pressure | 0.7, 0.7, 0.7 |
| Shape: nose bluntness, length over diameter, flare angle | 0.3, 4, 10° |
| Within a flight, drag: $\ln(1+\text{Mach})$ | 0.35 |
| Within a flight, heat shield: ln heat flux, ln pressure | 0.7, 1.0 |

Different propellant pairs, engine cycles, materials and shield types are separate families with separate functions. A parameter that varies within a flight is stored at up to five knots, with straight lines between them, in truth and belief alike. Drag uses Mach 0.4, 0.9, 1.2, 2 and 4.

**A new block** (a revised design) starts from its nearest relative at distance $\delta$ in $\mathbf w$. With $\rho=e^{-\delta^2/2}$, $\mathbf m$ and $P$ the relative's mean and covariance of type offsets, and $P_0$ the starting covariance:

$$\mathbf m_{new}=\rho \mathbf m,\qquad P_{new}=\rho^2P+(1-\rho^2)P_0$$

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
| Buckling load, plain or stiffened skin, mean 1.54 or 1.23 | 8.5 or 4.5 | same | same | same | 12.3 or 6.6 |
| Wear rate | 30 | 40 | 60 | 80 | 20 |

Mass growth is drawn once per design, so weighing one unit teaches something about the next. The belief about it is centered 60% of the way into the allowance. The example vehicle uses a plain 3% spread.

**The builder and the predictor read the same table.** The generator draws truth from these widths and the agency starts its belief with them. A later change must alter both together, or the bands stop being honest. With the campaign rule for hidden hardware flaws switched off, type and unit spreads are zero and every limit sits at its typical value. Bands then hold only weather, loading, wear and navigation.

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
| Teardown | Wear depth, cracks | 2% | 5% | Parts not opened |

A ground test counts at its own temperature, burn time and age. Conditions it can't produce, such as wind or dynamic pressure, are taken as those of the planned flight.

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

**What would a test teach?** $P$ after an update doesn't depend on the readings, so the Bench shows the narrowing beside each available test before it is run. If $\mathbf j$ is the sensitivity of a predicted quantity to the offsets, one reading with row $\mathbf h$ lowers its variance by $(\mathbf j^TP\mathbf h)^2/(\mathbf h^TP\mathbf h+r^2)$. In the untested example vehicle, dry mass causes 58% of the variance in apogee, specific impulse 20%, drag 11%, thrust 5%, the altitude part 4%, and load the rest.

**Out of range.** Hold type spreads at 80% at most. Above 20%, use the 128 Sobol runs of PRE-M4, because the response is no longer nearly linear. If a reading lies more than 5 standard deviations ($\sqrt S$) from its prediction, don't absorb it. Log a "reading disagrees with belief" event, because the likely cause is a faulty sensor or a hidden flaw.

## 4. Models: bands

### PRE-M4 Rehearsal runs

**F2 runs.** A rehearsal is a headless flight in a copy of the campaign, with a seed that differs from the real one. Its hardware offsets come from belief, its navigation errors from GNC-M14, and its winds and density from the forecast patterns of [document 04](04-aerodynamics-atmospheres-entry.md#forecast-errors-for-document-15) and the world estimates of [document 14](14-world-knowledge.md), at most six patterns each. If document 14 holds several explanations of a world with a weight of 5% or more, fly one set of runs for each and draw them as named branches.

**Default: $2n$ chosen runs.** Order the $n$ uncertain inputs into a vector with mean $\boldsymbol\mu$ and covariance $C=LL^T$. With $\mathbf e_k$ the unit vector along input $k$, fly the runs

$$\boldsymbol\mu\pm\sqrt n L\mathbf e_k,\qquad k=1\ldots n$$

The plain average of the runs is the center and their mean squared deviation is the variance. These are the points of the cubature filter [3], a relative of unscented sampling [4] whose weights are all equal and positive. The runs lie $\sqrt n$ spreads from the center, which is 3.6 for the 13 inputs tested here and 4.9 for 24. If that distance alone pushes a run over a limit, use the sensitivities of PRE-M7 with steps of one spread instead, which cost the same number of runs and missed the band width by 0.6%. Limit $n$ to 24: rank inputs by their share of variance in the instruments shown and hold the rest at their mean, provided that they add less than 1% together.

| Method, 13 uncertain inputs | Runs | Error in band width | Error in center, in half widths |
|---|---|---|---|
| Random | 256 | 4.7% | 4.8% |
| Even-spread random (scrambled Sobol [6]) | 128 | 1.6% | 2.5% |
| Chosen points | 26 | 0.3% | 2.5% |

Errors are root mean square over four outputs, against 65,536 runs.

**Branches.** The chosen points assume that outputs respond smoothly. If any run has a different sequence of events from the others (an engine cut early, a limit crossed, another guidance branch), switch to 128 Sobol runs and group them by sequence. In each group of 20 or more, take the 5th and 95th percentiles, at rank $p(N+1)$ of $N$ runs. Show the largest group as the band and the others as named branches. A group under 20 is named without a band.

As a test, the example vehicle was given a commanded cutoff at 1,680 m/s, with a 0.1% error in navigated speed. In 30% of the campaigns the propellant ran out first. The apogee band was ±0.78 km after a commanded cutoff and ±7.2 km after running dry, with 91.4% and 90.2% coverage.

**Failures inside rehearsals.** Hidden limits are drawn from belief too, so some rehearsals fail. Remove those runs from the band. Report each mechanism as a named threat with its smallest margin, for example "pump inlet pressure comes within 4% of its limit near the end of the burn". Never report how many runs failed, because that is a reliability percentage.

**Quick runs.** Point-mass flight with attitude held on its program, stepped with a fourth-order Runge–Kutta method at up to 1.5 s and landing exactly on each event, reproduced a converged run within 0.002% in apogee and 0.003% in peak dynamic pressure. Quick runs serve sensitivities, learning from flights and large design edits. Bands on temperatures, tanks, control and loads need full runs with the step sizes of the [foundations](00-foundations.md#5-step-sizes).

### PRE-M5 Lining up by event

**F1.** Compare runs at the same point of the flight, not at the same clock time. A flight is divided by its events (ignition, liftoff, staging, shutdown, apex, chute, contact), and each trace is stored against the fraction $s$ from 0 to 1 of its phase, with 64 even samples per phase. Event times get bands of their own.

Burnout in the example falls between 85.3 and 92.5 s in 90% of flights. Lined up by the clock, the 90% band on acceleration is therefore 64 m/s² wide around burnout, covering both full thrust and free fall. Lined up by event, it is never wider than 8.0 m/s².

**Live display.** Until a phase ends, its fraction isn't known. Draw the band ahead using the center run's phase length, and the next event as a time window. A reading at time $t$ since the last event is compared with every stored run at that same $t$, never with the stored fraction ([PRE-M8](#pre-m8-updating-in-flight)). When the event is observed, restart the comparison from it. If the window passes without it, log "event overdue". An event counts when a sensor reports it, never when only the truth knows it.

### PRE-M6 Two bands and certification

**F1.** With center $c$ and standard deviation $s$ for one channel at one point of the flight:

| Band | Limits | Means | Used for |
|---|---|---|---|
| Moment band | $c\pm1.645s$ | At any given moment, 90% of healthy flights are inside | The band drawn beside every instrument |
| Whole-trace band | $c\pm f_{90}s$ | 90% of healthy flights stay inside on every channel for the whole phase | Marking a gap that deserves attention |
| Bad edge of the 99% whole-trace band | $c+f_{99}^{+}s$, or $c-f_{99}^{+}s$ where low is bad | 99% of healthy flights are never worse than this on any quantity with a limit | Certification |

A flight has many chances to step outside. In the example, with 35 predicted values, only 42.7% of healthy flights stayed inside all their moment bands. The factors came out at 2.57 and 3.12, and 89.2% and 98.9% of flights kept to them. Vehicles with more channels need larger factors, so compute them for each flight plan.

To find the factors, keep the $2n$ runs as deviations from the center divided by $\sqrt{2n}$, one row per run and one column per channel and sample. Divide each column by its $s$, and multiply 20,000 fixed vectors of $2n$ unit normal draws by the result. The 90th percentile of the largest absolute value in each product is $f_{90}$. The 99th percentile of the largest value in the bad direction, over the quantities with a limit only, is $f_{99}^{+}$. A drawn band adds the instrument's own error, $\sqrt{s^2+\sigma_{sensor}^2}$, because it is compared with a reading.

**Certification.** A flight certifies a procedure when all three of these hold:

1. The flight met its goals.
2. Every quantity with a limit was no worse than the bad edge fixed at commit. The live band can't be used, because it follows the readings. Better than predicted is fine.
3. The bad edge itself cleared every limit before launch. A vague prediction therefore certifies nothing.

A vehicle that came out worse than the bad edge and survived was lucky. It isn't certified, and its band widens: before learning from the flight, multiply the covariance of the type offsets that the quantity feels by $(z/f_{99}^{+})^2$, at most 4, where $z$ is its distance from the center in standard deviations (Tuned, not yet tested). Unattended operation needs condition 3 for the planned conditions of each flight.

### PRE-M7 Instant feedback while designing

**F1.** For each channel, sample and event time, store the center $c$, the sensitivities $J$ to the $n$ hidden offsets, and the sensitivities $J_p$ to the design values on screen. All come from two runs per input. When a design value changes by $\Delta\mathbf p$:

$$c'=c+J_p\Delta\mathbf p,\qquad s'^2=\sum_k(J L\mathbf e_k)^2$$

$J$ is held fixed, and $L$ changes only when belief does. The linear band's half width was within 0.6% of the reference.

Raising propellant by 5% and dry mass by 2.5% put the linear center 0.02 half widths from the exact one. Edits twice and four times as large put it 0.09 and 0.35 off.

Start new quick runs in the background when any design value has moved more than 5%, and at once if the edit adds, removes or reorders an event. Until they finish, draw the band dashed.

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

1. An undetected fault changes nothing in the band. The live trace walks out of it. When a trace stays outside its whole-trace band for 0.5 s, log a gap event and stop updating from that channel, or the band would follow the fault and hide it.
2. The narrowed band is also the better alarm. In an otherwise average vehicle that loses thrust at half burn, acceleration raised the gap event after 0.5 s for losses of 5% or more and after 1.1 s for 2%. With the band left as it was at launch, a 5% loss took 12.1 s and a 2% loss never showed.
3. When a sensor, the crew or an automatic system identifies the fault, freeze the old band and draw it faded as "the plan". Start new quick runs from the estimated current state with the fault included, then full runs if the next decision point is far enough away. If [PRE-M13](#pre-m13-naming-the-fault) lists several candidates, give each its own runs and draw the envelope of their bands.
4. Until new runs finish, show the estimated trace without a band and the words "prediction being recomputed".

### PRE-M9 Range of demonstrated conditions

**F1, Tuned limits.** The range says where a vehicle block and a procedure have been shown to work together. Delegated flights must stay inside it ([foundations, section 4.4](00-foundations.md#44-delegated-flights)). Each pair stores up to 32 certifying flights (PRE-M6), each as a point in the 13 conditions below, divided by the length scale. When the list is full, a new flight replaces whichever stored one lies closest to another.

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

**Novelty** $\nu$, from 0 to 1, is the share of the condition-dependent offset that the demonstrated flights leave unknown at a new point $\mathbf z$. With $\mathbf k$ and $\mathcal K$ as in PRE-M3, taken over the stored flights, and $E$ the identity matrix:

$$\nu(\mathbf z)=1-\mathbf k^T(\mathcal K+0.05 E)^{-1}\mathbf k$$

A point is **inside the range** when $\nu\le0.25$ (Tuned).

Along one condition, the range reaches 0.49 lengths beyond a single flight, 0.53 beyond ten identical ones and 0.58 beyond three flights one length apart. Two flights join into one unbroken range if they are at most 1.71 lengths apart. Small differences add up: a flight that is 0.25 lengths off on each of five conditions has $\nu$ = 0.30 and is outside.

**Milder conditions count as covered.** For conditions where harsher is higher, also compute $\nu$ at the points obtained by raising $\mathbf z$ to each stored flight's harsher values, and use the smallest result. This decides only whether a flight counts as demonstrated. It doesn't narrow the band.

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
| severity, regime, flags | 8-bit each | Flags: observed, seen live, automatic, crewed, on the ground |
| first seen, seen by | 64-bit, 32-bit | Time and sensor of the first observation, valid only with the flag "observed" |

A link takes 12 bytes: child and parent ids, kind, flags, and a signed 16-bit share in units of 0.01%. Ids are given out as the campaign clock passes each event, in order of time, then object, then the object's own count, so background jobs can't change them. Inside a flight job or rehearsal they are provisional. If cause and effect fall in the same tick, the effect moves one tick later. A parent then always has a smaller id than its child, and loops can't form.

An event without the flag "observed" is hidden: no display, script or alarm may mention it until a sensor, a person or the cause walk reveals it.

| Kind of link | Meaning | Example |
|---|---|---|
| Caused | The parent started the child | Strut breaks, bottle comes loose |
| Enabled | The parent made it possible, earlier | Switch rated for the wrong voltage |
| Contributed | The parent supplied part of a sum | Hot turbine added wear |
| Commanded | A person, script or autopilot ordered it | Fans on |
| Observed | A sensor reported the parent | Pressure reading |

**What is logged.** Commands and their source, procedure steps, phase changes, regime changes, limits crossed in either direction, fault onset and every change in HEALTH, first contact, environment onsets, first observation by each sensor, gap events, and on the ground every design decision, build, inspection, test, repair, transport and calibration.

**How links are made.** Each quantity that one event can set remembers the id of the last event that changed it. When a limit is crossed, the inputs of that comparison are known, and their remembered ids become the parents. The hidden limit is one of the inputs, and its parent is the build record of that unit. Wear, dose and fatigue are sums, so each counter of [document 10](10-failures-and-reliability.md) keeps a list of up to eight contributors: the event that closes a flight or logged episode, with the planned and the actual amount it added. When the list is full, the two smallest merge into "earlier use". Every contributor becomes a parent.

**Shares.** Let $M$ be the natural logarithm of exposure over limit. Compare $M$ at the actual inputs with $M$ at the reference inputs, which are the planned amounts and the believed limit. The share of an input is the change it makes, averaged over all orders of switching the inputs from reference to actual (the Shapley value). This takes $2^k$ evaluations for $k$ inputs. Allow at most six and group the rest. When an input is a whole trace, such as chamber pressure during one burn, switching it means integrating the owner's wear law along the recorded or the predicted trace. Where the comparison is only yes or no, divide the share equally among the parents. If the plan itself already reached the limit, each contributor's share is its part of the sum. An input that worked against the failure has a negative share, which the report lists and the walk doesn't follow.

Two examples use the damage law of PRP-M11. In one long burn, the plan reached 75% of the limit. In reality chamber pressure ran 3% high, the turbine 15 K hot, and the unit's limit was 20% low, so damage reached 216% of it. The turbine takes 57% of the change, pressure 22%, and the weaker unit 21%. In the other, four flights were each planned to use 15% of the limit. The second ran hot and used 35%, the unit's limit was 25% low, and it failed during the fourth. The second flight and the weak unit take 50% each, and the flights that went as planned take none.

**Storage.** Keep the fewest samples of each trace whose connecting lines stay within 0.1% of full scale: of 889 samples per trace in the example, 17 to 39 remained. Sensor noise isn't stored, because the keyed generator can remake it. We estimate 600 events for a 15-minute suborbital flight, 2,000 for an ascent and 20,000 for an 8-day Moon mission, or 0.05, 0.16 and 1.6 MB with their links, and 0.2, 0.4 and 20 MB of thinned traces. Keep the full record for failures, first flights and anything the player pins, and otherwise events, peaks and the demonstrated point.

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

It visits each event and link at most once. Data counts only if it reached the ground or a recorder that was recovered. Document 05 gives the delay of each channel, and with it what was still aboard when the vehicle was lost.

**At a gap** the report says "unknown beyond this point" and gives two lists, both built from public knowledge and never from the hidden log. The first holds logged events, innocent ones included, that could cause this kind of failure according to [document 10's fault table](10-failures-and-reliability.md). The second holds the instruments, from the same table, that would have told them apart. The player can then spend workforce time on a **replica test**: a rehearsal or stand test with one candidate built in. The result is read from the record: if the candidate is a true parent, the link becomes shown, and if not, it is struck off.

**Several causes.** After the walk, test the shown origins together, at most the five with the largest shares. Fly every combination with each origin either at its true value or at its reference value, and ask whether the same component still fails by the time of the failure plus one phase. Five origins need 31 runs, since the flight itself is the combination with all of them true.

| Result | Wording |
|---|---|
| Removing it alone prevents the failure | "Without this, the failure would not have happened" |
| It alone, with the others at reference, still brings the failure | "This alone was enough" |
| A smallest group that has to be removed together | "At least one of these was needed" |
| None of the above | "Contributed", with its share |

If the failure comes even with every origin at reference, the report says "this would have happened even as planned". The idea that a cause is something whose removal, in the right circumstances, changes the outcome is from [7].

For an origin in flight, the copy starts from the snapshot before it. For an origin on the ground, the copy starts at the beginning of the failed flight with one parameter changed: a weak unit gets the believed limit, an earlier flight its planned contribution, a design choice its reference value, and the unit's wear counters are added up again. This is exact when the origin acts only through parameters and counters. Otherwise the wording gains the word "probably".

**Text** comes from templates filled with the record's fields: "At [time], [component] [verb for type]. [Quantity] reached [value], above its limit of [limit]; [expected] was predicted." An origin gets a category: design, build, procedure, command, environment, or earlier damage.

### PRE-M12 The last good moment

**Definition.** Take the failure at time $t_F$ and a list of actions that the crew, controllers or automatic systems could really have taken: shut down, throttle, abort, hold, skip the next step, switch to a backup. Let $S(t)=1$ if, in an exact copy of the true flight, starting at least one of them at time $t$ avoids the loss. The last good moment is

$$t^\ast=\sup\{t<t_F: S(t)=1\}$$

"Avoids the loss" means that the crew survives, or for uncrewed flights that the vehicle is recovered or can continue. The action starts at $t$, so the report also gives the moment at which the order had to be decided, which is earlier by reaction time and by signal travel time.

**Computation.** $S(t)$ can switch more than once, so bisection over the whole flight is wrong. In the example, an escape system is blocked above 30 kPa and the engine fails at 70 s. Plain bisection returned 29.9 s, the start of the blocked interval, where the true answer was 69.0 s.

1. Collect marks: go/no-go points, staging, changes in available abort modes, and every event on the cause chain.
2. Go backwards through the intervals between marks. In each, try just before its end, its middle and its start.
3. In the first interval where something works, bisect to 0.05 s. Bisection is valid if $S$ switches at most once between two marks.
4. If no interval works, search the ground record: for each decision on the shown chain, latest first, try "part rejected" or "step not done", as a parameter change at the start of the failed flight.

Copies start from snapshots taken every 10 s and at every mark, and run until safe or lost. The tests needed 3 to 14 runs.

**The report gives three times together:** the last good moment, the last go/no-go point before it at which "no go" would have saved the flight, and the first moment at which any instrument showed a problem. If that first sign came after the last good moment, no action in flight could have been expected, and the lesson is about instruments or design. The report must say so plainly, especially after a loss of crew.

**These copies use the truth and the same seed**, unlike rehearsals. They run only after the flight has ended, and they may show only a time, an action and the parts of the chain already revealed. When the player replays from the last good moment, set the revealed causes to their true values and leave everything else at belief. If the replay then doesn't fail, the chain is incomplete, and the game says so.

### PRE-M13 Naming the fault

**F1, Established.** After a gap event, readings are scored against the fault modes of [document 10](10-failures-and-reliability.md#flr-m13-diagnosis-investigation-and-return-to-flight), which supplies each mode's signature $\mathbf G_m$: the change in every reading that the fault causes at full size. Let $\mathbf r$ hold the readings minus their band centers, and $S$ their joint covariance, which is the sum of the products of their stored deviations (PRE-M8) plus sensor noise on the diagonal:

$$\ell_m=\max_{v\in\{0.25,\,0.5,\,1,\,1.5,\,2\}}\left[-\tfrac12(\mathbf r-v\mathbf G_m)^TS^{-1}(\mathbf r-v\mathbf G_m)\right]-0.5,\qquad \ell_0=-\tfrac12\mathbf r^TS^{-1}\mathbf r$$

List a cause as **consistent** within 2 of the best score, **unlikely** within 6, and **ruled out** beyond that. With six readings and six possible faults, five seconds after onset, the right one was listed as consistent in 99.6% of 4,000 full-size faults and 98.4% at half size, in lists of 1.5 and 1.9 causes on average. Treating each sensor on its own lengthens the lists to 2.0 and 2.7. A thrust loss and extra drag pull the same way, so they stay listed together until another instrument separates them. In 2.5% of healthy cases some fault beat "nothing wrong" by more than 2, which is why the list appears only after a gap event.

### PRE-M14 Bands while coasting

**F1.** Most instruments of a long mission show stocks and orbits, which need no runs. A stock $A$ used at rate $\rho_A$ has a two-value belief with covariance $P$. Its band at a time $t$ ahead is

$$A-\rho_At\pm1.645\sqrt{P_{AA}-2tP_{A\rho}+t^2P_{\rho\rho}}$$

The window for running out goes from the time when the lower edge reaches zero to the time when the upper edge does. A gauge reading updates the belief through PRE-M3. In the example, a stock with 1% uncertainty in amount and 10% in rate had a window from day 43 to day 60, which ten days and one gauge reading narrowed to days 46 to 55. The window held the truth in 90.5% and 89.9% of 20,000 cases.

The band on a predicted path is the navigation covariance of document 05 carried along the path by [ORB-M12](01-orbital-mechanics.md#orb-m12-predicted-path), plus the density patterns where there is drag.

## 6. Time warp, packets and cost

**Warp.** Events carry solved times, so the log, links and shares are the same at any warp. Coast uses PRE-M14 and updates at each navigation fix or gauge reading. In Campaign, only event times, stocks and margins have bands, from sensitivities. Belief changes only at logged events. A delegated flight writes the same log and is judged against the same bands, and its certified table never decides a failure.

| Packet | Read | Written |
|---|---|---|
| ENV, MASS, FORCE, PLUME, HEAT, POWER, FLUID, DOSE, LOAD, GROUND, CREW, STOCK | Every channel an instrument shows | |
| HEALTH | Diagnosed copy. The true copy only for after-flight analysis | |
| COMMAND | Every command, with its source | |
| BELIEF | World estimates from document 14 | Mean and covariance of offsets, per block and serial number |
| PREDICT | | Per channel: phase, center, spread, both factors, event windows |

| Object | State | Work | When |
|---|---|---|---|
| Belief of one block with its active units | Up to 96 values and their covariance in double precision, 74 kB | 28,000 operations per reading | After a test |
| Hidden type offsets | None stored; remade from the seed | 64 cosines per value | At design and build |
| Sensitivities, 200 channels × 200 samples × 36 inputs | 5.8 MB | 2.9 million operations to redraw every band | On each edit |
| Stored runs, 48 × 200 channels × 200 samples | 7.7 MB | 15,000 operations per reading, 5,000 per sample redrawn | One to four readings per 5 s |
| Band factors, 60 channels × 64 samples | 2 values | 7.4 billion operations | Once per flight plan, in the background |
| Gap test | 1 counter per channel | 10 operations per channel | 10 Hz |
| Demonstrated range | 32 points × 13 values, 3 kB | 35,000 operations per query | On plan change |
| Quick run, 90 steps | 10 values | about 0.1 million operations | Batches of 2n |
| Full run, 9-minute ascent | One vehicle copy | 54,000 steps of 10 ms | 48 per prediction, up to 31 per cause test, about 15 per last good moment |

We budget 10 million operations per simulated second for a full run. At a billion useful operations per second, one ascent takes 5.4 core-seconds, a 48-run prediction 259 and a 31-run cause test 167. The Bench therefore shows bands from quick runs at once and replaces them when the full ones arrive.

**Handed to document 10:** predicted margins that fall inside the whole-trace band (inspection advised), wear added by each proof test or static fire, and readings that disagree with belief by more than 5 standard deviations.

## 7. Validation

The script makes 94 comparisons in under a minute: 90 pass, 2 miss and 2 are fits. Of the passes, 32 compare with a closed form, a converged run or an exhaustive search, 46 count how often a band holds the truth, and 12 are bookkeeping, where the right answer is known by construction and a pass shows only that the rule was coded as written.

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

**The release test** repeats this on the real implementation, for one vehicle of each family and at least 2,000 seeds. Coverage must be within 2 points of 90% for each headline quantity and averaged over all channels, and the truth's rank within the predicted distribution must be uniform (ten bins, chi-square probability above 0.01). Flights with a failure are left out and counted separately. Among predictions that pass, narrower is better [8].

### Cases

Every checked case runs in the design script. PRE-V6, V11, V17 and V21 are printed results without a reference: the bands by clock and by event, the time for a fault to show, the cost and the fault lists.

| Case | Quantity | Computed | Expected (tolerance) | Status |
|---|---|---|---|---|
| PRE-V1 | Uncertainty after 1, 2, 4, 10 and 100 repeats | equal to 10⁻¹² | Closed form (10⁻⁶) | Checked, pass |
| PRE-V2 | Correlation of type offsets at 0, 0.5, 1, 2 lengths | 1.007, 0.885, 0.604, 0.133 | 1, 0.882, 0.607, 0.135 (0.03) | Checked, pass |
| PRE-V2 | Coverage of a new block's starting range, 0.5 and 1 length from its relative | 90.0%, 90.0% | 90% (1 point) | Checked, pass |
| PRE-V3 | Belief after a proof test: unit mean and spread; type mean shift and spread | 1.5288, 0.07935; 0.0093, 0.0533 | Numerical integration (0.01%; 0.2%) | Checked, pass |
| PRE-V4 | Flight model: burnout speed; apogee with 60 steps | −5 × 10⁻⁵%; −0.0014% | Rocket equation (0.01%); 1,200 steps (0.1%) | Checked, pass |
| PRE-V5 | Error in band width, 26 chosen and 128 Sobol runs | 0.3%, 1.6% | 65,536 runs (3%, 5%) | Checked, pass |
| PRE-V7 | Linear center after a 5% edit, in half widths | 0.02 | Exact run (0.2) | Checked, pass |
| PRE-V8 | Coverage of apogee and mean of 35 values, seven programs | 89.4 to 90.8% | 90% (2 points) | Checked, pass |
| PRE-V8 | Rank histogram, chi-square probability | 0.17 | above 0.01 | Checked, pass |
| PRE-V8 | Coverage with a branch: commanded cutoff, propellant run dry | 91.4%, 90.2% | 90% (2 points; 3.8 for 574 flights) | Checked, pass |
| PRE-V8 | Control: burnout speed coverage when repeats are taken as independent | 88.2% | below 87% | Checked, **miss** |
| PRE-V8 | Control: specific impulse coverage, same mistake | 45.8% | 45.1%, closed form (3 points) | Checked, pass |
| PRE-V9 | Flights inside the whole-trace band; none worse than the bad edge | 89.2%, 98.9% | 90% (2 points), 99% (1 point) | Checked, pass |
| PRE-V10 | Apogee coverage at 1/4, 1/2, 3/4 burn, with and without tank gauge, and after burnout | 88.7 to 91.0% | 90% (2 points) | Checked, pass |
| PRE-V10 | Control: readings compared at the same burn fraction | 72.1% | below 87% | Checked, pass |
| PRE-V10 | One reading at a time against all at once | equal to 10⁻⁹ | Direct solution (10⁻⁶) | Checked, pass |
| PRE-V12 | Edge of the range after one flight | 0.4888 | 0.4888, closed form (0.1%) | Checked, pass |
| PRE-V12 | Coverage 0 to 3 lengths beyond one and three flights, 20,000 cases each | 89.7 to 90.3% | 90% (1 point) | Checked, pass |
| PRE-V13 | Size of an event and of a link | 64, 12 bytes | 64, 12 | Bookkeeping, pass |
| PRE-V14 | Walk against exhaustive search, 2,000 random logs | 0 differences | 0 | Checked, pass |
| PRE-V14 | Cause statements against the rule itself, 1,000 random failure rules with 2 to 5 causes | 0 false | 0 | Checked, pass |
| PRE-V15 | Three accidents: origins that the evidence can reach | 3 of 3 | 3 | Bookkeeping, pass |
| PRE-V16 | Last good moment in four flights of the test vehicle | within 0.03 s | Every 0.01 s tried (0.1 s) | Checked, pass |
| PRE-V18 | Saturn V first stage: flights inside the 90% band on thrust and on specific impulse | 6 and 8 of 8 | at least 6 | Two fits |
| PRE-V18 | The same on propellant flow | 5 of 8 | at least 6 | Checked, **miss** |
| PRE-V19 | Calibration on the real implementation, every family | | 90% (2 points) | Target, headless mission |
| PRE-V20 | Same log, shares and chain at any warp and on any platform | | Identical | Target, headless mission |
| PRE-V22 | Stock runs out inside its window | 90.5%, 89.9% | 90% (1 point) | Checked, pass |

**The control that missed.** Burnout speed was expected to show the mistake clearly. But 77% of its remaining variance comes from drag and the altitude part, which a static fire can't see, so an error in the engine estimate hardly matters there. The threshold was a poor choice, not an error in the model.

### Are the widths right

Coverage above proves the mathematics, not the realism, because truth and prediction share one table of widths. PRE-V18 compares the deviations from prediction of eight Saturn V first stages [9] with what PRE-M2 allows a flown engine type after one firing of the complete stage. These stages were test-fired before launch [16]. That the predictions used those firings is our assumption (unconfirmed).

| Quantity | Predicted spread | Spread in flight (root mean square) | Inside the 90% band |
|---|---|---|---|
| Thrust | 0.43% | 0.53% | 6 of 8 |
| Specific impulse | 0.49% | 0.11% | 8 of 8 |
| Propellant flow | 0.25% | 0.48% | 5 of 8 |

Fewer than six inside would happen by chance less than 5% of the time. The widths were fixed before the flight data was read and that counting rule after, so the two cases that meet it are fits. Thrust and flow moved together while specific impulse hardly moved. That points to the propellant's temperature and inlet pressure on the day, which the prediction has to include as uncertain inputs ([PRE-Q10](#10-questions-for-other-teams)). It also suggests that the specific-impulse widths are too wide for a mature engine. We haven't changed them, because eight flights of one stage are too few.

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
| Tank or its tubing failed, telemetry lost 93.6 s after the fans started | the fire | Always known |

With no telemetry the walk shows 1 of 11 events. Flight data shows 4 and reaches the fan command. Adding ground records still shows 4, with the ground events listed as candidates. Adding replica tests shows all 11 and reaches three origins: the voltage mismatch, the drop and the fan command. The paperwork was there, but the damaged wiring that connects it to the short left no trace in flight, so only the board's tests could close the gap.

The fan command was a correct, routine action. The template for a commanded origin must therefore say "the order was correct and the hardware was already damaged" when the command was inside its procedure. The last good moment lies on the ground, at the decision to fly the tank after the long heating. The first sign was there too: the tank's temperature gauge went off scale, and the heater current showed that the switches never opened.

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
| Tank ruptures | the blow | Always known |

With tank pressure alone the walk shows 2 of 7 events, and with the flown instruments 5. With records and tests on similar parts it shows 6, and one parent stays hidden without the broken part. The company named a material defect as the most probable reason. NASA's team found it equally credible that the rod end was damaged in manufacture, wrongly installed or damaged by other work, or that another part of the strut broke, and called the choice of part a design error. The game must be able to say the same: "several causes, and the evidence doesn't separate them", with all candidates listed and no cause wording for the hidden one. No last good moment exists in flight.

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
| Boosters separate and the vehicle destroys itself, from about 39 s | the angle | Always known |

Attitude alone shows 2 of 10 events, nozzle position adds one, inertial unit data brings it to 7, and software records complete it. This fixture tests **common causes**. The walk passes through both failed units and finds the same four origins behind them, so the text must read "both units failed for the same reason, and the backup could not help". The last good moment is again on the ground.

## 9. What is uncertain or speculative

- **The starting widths are Tuned**, and the Saturn V comparison shows that at least the engine rows need work. For drag, the X-33 program allowed errors of 0.0125 to 0.0225 in drag coefficient, and the Shuttle Orbiter's was mispredicted by up to 0.02 near Mach 1 [14]. That looks tighter than 12%, but neither can be turned into a percentage without the nominal coefficients. Nobody has yet anchored conductivity [15] or mass growth [17].
- **Mass growth isn't normal.** Document 03 cuts growth off at zero, which puts about 7% of designs exactly there. Coverage with that cut hasn't been tested.
- **Coverage was tested for one rocket type** in vertical flight, with 13 uncertain inputs, one branch and one navigation error. Staging, entry, landing and docking are left to PRE-V19.
- **Conditions.** The share $\gamma$, the length scales and the 0.25 limit are design choices. Playtests should set them.
- **The 10% cut on shares** could hide a failure made of many small causes. If the shown shares add up to less than 70%, the report must say "many small causes".

Nothing here is Speculative in the sense of the foundations.

## 10. Questions for other teams

- **PRE-Q9 (all owners).** Please name the uncertain parameters behind your channels, so that they can join the PRE-M2 table.
- **PRE-Q10 (02).** On eight Saturn V flights, thrust and flow moved together by about 0.5% while specific impulse barely changed. PRP-M8 gives the change in flow with inlet pressure. Please add the change with propellant temperature and the usual spread of both on launch day, so that they can join the PRE-M2 table.
- **PRE-Q11 (10).** PRE-M13 scores faults with the joint covariance of the readings. Can FLR-M13 keep the signatures and drop its own score? The wear counters also need the planned amount beside the actual one for up to eight contributors.
- **PRE-Q12 (game design).** Certification asks for a goal met, no limit-bearing quantity worse than predicted, and a prediction that cleared every limit. Is one such flight enough for unattended operation, or should there be more?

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
