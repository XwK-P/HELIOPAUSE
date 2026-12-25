# Failures and reliability

This document decides when a part breaks, what that does to the part, what else it takes with it, and how the player finds out why. It owns component health, failure thresholds, propagation, meteoroid and debris impact, and diagnosis.

**The main result.** Nothing is rolled in flight. Every unit is built with a hidden strength and a hidden life for each way it can fail, and it breaks when a load passes the strength or its use passes the life. Of 15,000 such mechanisms in the script, the same 9,184 failed on the same days in the same order whether time advanced in steps of an hour, half a day or a day. One failure-rate model, fitted to brand-new rockets since 1990, gives a 45% chance of losing the first flight and 9% on the tenth. It then overestimates the losses of five long-running rockets by a factor of 2.1, so experience needs a factor of its own.

| Question | Decision | Reason |
|---|---|---|
| When does a part fail? | When load exceeds that unit's strength, or accumulated use exceeds that unit's life. Both are fixed at build. | Warp, frame rate and order of play can't change the result |
| Why do prototypes explode? | A new design carries hidden design flaws, about 16 for a typical all-new rocket. Tests and flights expose them, and fixes remove them. | A sound metal part with a factor of 1.4 never breaks below 1.36 times its limit load, so margins alone would make every rocket perfect |
| Why do mature rockets still fail? | Build defects, at a rate set by the quality level the player pays for | Soyuz-U failed four to five times as often as the growth model alone allows |
| Is a backup really a backup? | Shared power, location, software and design are followed through a dependency graph. No generic common-cause percentage is used. | One flaw shared by two strings makes the pair 11 times worse in the worked example |
| How far does a failure spread in one step? | Four rounds, then the rest waits for the next step | Fixed cost, and nothing is dropped |
| Meteoroids and debris | Flux by size, altitude and year, fixed daily draws, published shield equations | Shield choice changes the risk by a factor of 100 or more |
| Can the player ruin an orbit? | Yes. A nine-shell debris model runs for the whole campaign. | 600 to 1,000 km punishes careless disposal, 400 to 600 km forgives it |
| What does the player see? | Symptoms, candidate causes and untested items. Never a reliability percentage. | [Foundations](00-foundations.md), section 1 |

Every number comes from [checks/check_10_failures.py](checks/check_10_failures.py). **Most published values are from memory.** Page access was limited while this was written, and only three sources with data could be read: [1], [7] and [21]. Check anything marked "(unconfirmed)" or "memory" against its source.

## 1. What this covers and what the player notices

Covered: health of every component, overstress, wear, early failures, hidden design flaws and build defects, inspection, redundancy, propagation, explosions, meteoroids and debris, sensor faults, software and human error, diagnosis and investigation.

**What the player notices.** Prototypes fail for reasons that a test could have found. A static fire finds some flaws and uses up some life. An engine shows rising vibration before it quits, if a sensor is there to see it. Two backups on one power bus die together. A cold morning can matter more than a worn part. After a loss, the evidence on hand decides how much of the cause can be proved.

**Neighbors.** Document 03 owns loads, margins, structural strength draws and fatigue damage. Document 02 owns engine damage $D$. Document 07 owns cabin leaks and fire. Document 15 owns predictions, the event log and the cause chain. This document supplies the limits they meet and the faults that follow.

**Left out.** Crack growth inside single parts (document 03's fatigue damage covers it). Individual electronic parts (a box is the smallest unit). Reflected and channeled blast waves, which can double pressure near walls. Flight paths of explosion fragments beyond the vehicles and the pad. Sabotage. Failures of ground equipment other than the pad, the propellant supply and test stands.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Use against life | F0 between events, F1 while drivers change | Exact method, Tuned lives | Failure time within 0.012% at 1 s steps. The lives themselves are good to a factor of 2 to 3. |
| Load against strength | F2 | Established, Tuned scatter | Below the scatter of real parts |
| Design flaws and growth | F1 | Established form, fitted | 7 percentage points or less on flights 1 to 5 |
| Build defects | F0 | Tuned | One rate per quality level |
| Propagation | F2 | Established carriers, Tuned timings | Which neighbor is hit depends on simplified geometry |
| Blast on the ground | F1 | Established curve (unconfirmed) | 2% on the curve, a factor of 2 or more in yield |
| Meteoroid flux | F1 | Established (unconfirmed) | A factor of 2 to 3 |
| Debris flux | F1 table | Tuned to object counts | A factor of 3 or more |
| Shield limits | F1 | Established (unconfirmed) | 10% in particle size at 7 km/s |
| Fragments from a breakup | F1 | Established | A factor of 2, and 4 in the worst case tested |
| Debris growth | F1, nine shells | Tuned | Matches one published projection after a fit |
| Diagnosis | F1 | Established method | See FLR-M13 |

## 3. Models

### FLR-M1 Components, condition and faults

**F1. State per component: 2 values, plus 2 per failure mechanism (3 while the object is in Live).** A component is the smallest thing that can be replaced or fail alone: an engine, a valve, a box, a tank, a wheel. A launch vehicle has 100 to 300 of them. Each has a serial number, a design revision, a manufacturing lot, a place in the vehicle, and up to four mechanisms from the class table below.

Each mechanism $j$ has a use $X_j$ and a hidden life $X_j^{\ast}$ in the same unit. Symptoms appear over the last share $w_j$ of the life. The condition that HEALTH carries is the lowest over the mechanisms:

$$c=\min_j\left[1-(1-c_{e,j})\,\mathrm{clamp}\!\left(\frac{X_j/X_j^{\ast}-(1-w_j)}{w_j},0,1\right)\right]$$

$c_{e,j}$ is the condition just before failure, 0.7 unless an owner sets it (Tuned). If $w_j=0$ there is no warning. The owner multiplies its own performance parameter by $c$, as document 07 does for its machines. Owners that already model wear, such as document 02, use $c$ only for faults.

When $X_j\ge X_j^{\ast}$ the mechanism's **fault** switches on. A fault is a row of the table in [section 7](#7-failure-mode-table): an identifier and at most four parameter changes, for example "valve area fixed at its present value". The owner of the parameter applies them. This document never changes another owner's state directly.

```mermaid
stateDiagram-v2
    [*] --> Sound
    Sound --> Degrading: use passes (1-w) of life
    Sound --> Failed: load passes strength, or w = 0
    Degrading --> Failed: use reaches life, or load passes strength
    Degrading --> Sound: overhaul or replacement
    Failed --> Patched: repair in the field
    Failed --> Sound: replacement
    Patched --> Failed: patch life reached
```

**Class table (all Tuned).** "Wear" gives the use unit and the Weibull shape. The life scale is set so that 1% of units fail by their rated life. "Rate" is a constant failure rate, given as a mean life. "Per demand" adds that much use to a mechanism of scale 1 each time.

| Class | Wear: use unit, shape | Rate, mean life | Per demand | Warning $w$ |
|---|---|---|---|---|
| Pump-fed engine | $D$ of PRP-M11, 4 | $10^6$ s of burn | $2\times10^{-4}$ per start | 0.10 |
| Pressure-fed engine | $D$, 4 | $5\times10^6$ s of burn | $5\times10^{-5}$ per start | 0.05 |
| Small thruster | rated pulses, 3 | 100 y | | 0.10 |
| Solid motor | none | | $10^{-4}$ per ignition | 0 |
| Valve, regulator | rated cycles, 2 | 100 y | $10^{-5}$ per cycle | 0.05 |
| Gimbal actuator | rated travel, 3 | 50 y | | 0.10 |
| Tank, structure | $D$ of STR-M13, log-normal by 03 | | | 0.20 |
| Elastomer seal | rated years or cycles, 2.5 | | | 0.30 |
| Wheel, control moment gyro | rated revolutions, 2 | 40 y | | 0.15 |
| Electronics box | none | 300 y | | 0 |
| Computer, power converter, motor drive | none | 50 y | | 0 |
| Battery | cycles from 06, 4 | 100 y | | 0.20 |
| Coolant pump | rated hours, 3 | 15 y | $10^{-4}$ per start | 0.20 |
| Cabin fan, small pump | none | 3 y | | 0.10 |
| Electrolysis or water-processing unit | none | 2.5 y | | 0.20 |
| Life-support valve set | none | 8 y | | 0.05 |
| Deployment, separation device | none | | $10^{-3}$ deployment, $10^{-4}$ separation | 0 |
| Parachute | none | | $2\times10^{-3}$ per opening | 0 |
| Docking mechanism | rated dockings, 2 | 50 y | $10^{-3}$ per docking | 0.05 |
| Excavator, surface processing machine | rated hours, 2 | 0.5 y of running | | 0.20 |
| Fission reactor drive or loop | rated hours, 3 | 30 y | | 0.10 |
| Fusion drive (**Speculative**) | rated hours, 2 | 0.1 y of running | $10^{-3}$ per start | 0.05 |

With these values a mature pump-fed engine has a problem on $3.6\times10^{-4}$ of 160 s burns, so a nine-engine first stage sees an engine-out on 0.32% of flights and a 33-engine stage on 1.2%.

### FLR-M2 Use against hidden life

**Exact between changes of rate. State: use, life, and in Live the rate from the last step. 6 operations per mechanism per step. Longest step: that of the owner of the driver.** This is the method the foundations ask this document to own.

At build, each mechanism gets one uniform number $U$ between 0 and 1 and from it a life:

$$X_j^{\ast}=\eta_j\left(-\ln U_j\right)^{1/\beta_j},\qquad X_j(t)=\int a_j\,dt+\sum_{\text{demands}}x_d,\qquad \text{fault when }X_j\ge X_j^{\ast}$$

Over a fleet this gives $P(\text{failed by }X)=1-e^{-(X/\eta)^\beta}$, the Weibull distribution. $\eta$ is the scale and $\beta$ the shape. Shapes below 1 are early failures, 1 is a constant rate, and 2 to 4 is wear. For 1% failed at a rated life of 1, $\eta=(-\ln 0.99)^{-1/\beta}$, which is 3.16 for shape 4. Then 5% have failed by 1.5 rated lives, 15% by 2 and 56% by 3.

- **An owner that supplies a hazard rate** $\lambda(t)$, such as PRP-M10's instability index or document 08's latch-up rate, uses $\eta=\beta=1$ and $a=\lambda$.
- **The key** of $U$ is (campaign seed, process name, serial number, mechanism number, renewal number). The renewal number goes up by one when the part is replaced or overhauled.
- **Rate.** $a=1$ in the rated condition, times $(L/L_r)^p$ for load and $2^{(T-T_r)/10\,\text{K}}$ for temperature. $L$ is load, speed or pressure and $T$ temperature, with rated values marked $r$. Use $p=3$ for bearings, 4 for other mechanical wear and 0 for electronics. The temperature factor applies to electronics, batteries and polymers and is held between 0.1 and 100. A part switched off ages at 0.1. All Tuned.
- **Step.** Add $\tfrac12(a_n+a_{n+1})\Delta t$. When use passes the life inside a step, the fault time is found by straight-line interpolation. In Coast and Campaign $a$ is constant between events, so $t^{\ast}=t+(X^{\ast}-X)/a$ is known in advance and goes into the event queue.
- **Average the rate, not the driver.** A box cycling by ±30 K ages 2.4 times as fast as one held at the average temperature. A regime that averages over an orbit must pass the average of $a$.

**Why not roll a die each step?** With a hazard of 0.1 per day, the true chance of surviving 10 days is 36.8%. A roll of $p=\lambda\Delta t$ per step gives 34.9% with 1-day steps, 25% with 5-day steps and 0% with one 10-day step, and different units fail each time.

**Hidden faults and warp.** Coast must not stop because a hidden fault has begun, or the warp control itself would reveal it. A fault that starts unseen is therefore carried in Coast as constant rates (a leak, a drain, a lost capacity), all solved in closed form. The player's warp stops when a sensor, a crew member or a limit check could notice.

### FLR-M3 Events from the environment

**Exact. No state. About 40 operations per object, process and day, and more only when something happens.** Meteoroids, small debris and particle hits come from the environment, so their draws belong to a place and a time interval. Simulation time is divided into fixed cells of one day. For object $o$, process $e$ and cell $k$, let $\Lambda(t)$ be the expected number of events since the start of the cell. Event number $n$ of that cell happens when

$$\Lambda(t)\ge\sum_{i=1}^{n}-\ln U(\text{seed},e,o,k,i)$$

Size, direction and place on the vehicle are further draws with the same key. Because a constant-rate process has no memory, restarting the count each day doesn't change the statistics. Hiding a vehicle for ten days changed none of its arrivals on the other 490 days of the test.

### FLR-M4 Load against strength

**F2. State: 1 value (true strength factor), redrawn from its key if needed. 3 operations per limit per step.** Document 03 draws the strength of tanks, shells and fittings and applies the workmanship multiplier $k_w$ from FLR-M6. Everything else with a load limit uses the same form:

$$S=k_w\,k_T(T)\,S_A\,\frac{1+C_v z}{1-2.326\,C_v},\qquad\text{fails when }L\ge S$$

$S_A$ is the rated strength, which 99% of sound parts exceed. $C_v$ is the relative scatter, $z$ a normal draw cut at ±3, and $k_T$ the loss of strength with temperature from STR-M1 (1 for parts without a table). $C_v$ is 3.5% for metal, 8% for stiffened shells, 12% for castings, bonds, struts and seals, and 15% for plain skin (Tuned). The chance that a random sound unit designed with a factor of 1.4 fails is:

| Load over design limit | 1.0 | 1.1 | 1.2 | 1.3 | 1.4 | 1.5 | 1.6 | Never below |
|---|---|---|---|---|---|---|---|---|
| Metal, 3.5% | 0 | 0 | 0 | 0 | 0.9% | 33% | 92% | 1.36 |
| Stiffened shell in buckling, 8% | 0 | 0 | 0 | 0 | 0.9% | 5.4% | 19% | 1.31 |
| Casting, bond or strut, 12% | 0 | 0 | 0 | 0.16% | 0.9% | 2.8% | 7.0% | 1.24 |
| Plain skin in buckling, 15% | 0 | 0 | 0.03% | 0.28% | 0.9% | 2.1% | 4.3% | 1.18 |

Sound parts at rated loads don't break. A break means the load was wrong, the environment was wrong, or the part was not sound. That is why flaws need models of their own.

**Cold seals.** An elastomer seal in a joint that opens under pressure has a hidden lowest temperature, drawn at build with the key of FLR-M2 and fitted to the Shuttle booster record: median 280 K, logistic with scale 4.8 K, so $T_s^{\ast}=280+4.8\ln[U/(1-U)]$. If the joint is pressurized below that temperature the seal is eroded, which an inspection after flight shows. If it is more than 15 K below, the joint leaks and F10 starts (Tuned). With six such joints that gives a leak on 66% of flights at 31 °F, 9% at 53 °F and 0.7% at 75 °F, and 0.4 expected in the 23 earlier flights, where none happened. In the Commission's tests a seal squeezed at 75 °F regained contact in 2.4 s and one at 50 °F had not done so after ten minutes [7]. Other seal designs shift the median.

**Leak or burst.** A crack in a pressure wall becomes critical at depth $a_c=\frac1\pi\left(\frac{K_c}{0.713\,\sigma}\right)^2$, with fracture toughness $K_c$ in MPa√m, hoop stress $\sigma$ in MPa and $a_c$ in m. If $a_c$ is more than the wall thickness, the crack goes through and leaks. Otherwise the wall bursts. For 2219 aluminum with $K_c$ = 33 (unconfirmed), $a_c$ is 17 mm at 200 MPa and 7.1 mm at 310 MPa. Lightly stressed cabins leak, and thick, hard-worked tanks burst.

### FLR-M5 Design flaws and reliability growth

**F1. Established form, fitted. State: 6 values per flaw, held per design, not per vehicle.** The Duane and Crow-AMSAA growth models [14] describe total failures rising as a power of test time. That law appears by itself if a design starts with many flaws whose rates follow a power law. The number of flaws per unit of rate is

$$g(\lambda)=\frac{A s}{\Gamma(1-s)}\,\lambda^{-1-s},\qquad 10^{-4}\le\lambda\le10,\qquad s=0.2,\qquad A=3.32\,f_{team}\,\nu_{new}$$

$\lambda$ is a flaw's chance per flight, strictly the expected count in a nominal flight. The expected number of flaws is $4.88A$. $\nu_{new}$ is the share of component designs that are new, counting a modified design as half. $f_{team}$ falls with experience as $0.5+1.4\times2^{-N}$, where $N$ is the number of all-new designs the agency has brought to ten good flights. A first-time team therefore has 1.9 and an old hand 0.5.

**When a design is frozen**, draw the number of flaws from a Poisson distribution. Give each one a component and a row of the failure-mode table, weighted 50% propulsion, 15% tanks and pressurization, 15% structure and separation, and 20% avionics, software and control (Tuned). Then draw:

| Property | Values | Effect |
|---|---|---|
| Rate $\lambda$ | $\lambda=\left[\lambda_{lo}^{-s}-U(\lambda_{lo}^{-s}-\lambda_{hi}^{-s})\right]^{-1/s}$ | Sets how soon it shows |
| Kind | 70% life, 30% trigger | See below |
| Where it can show | 40% on a component test stand, 30% in an integrated static fire, 30% only in flight | Decides which tests can expose it, as below |
| Hard to fix | 20% | The first fix fails |

A **life flaw** adds one mechanism with shape 1 and scale $X_{ref}/\lambda$ to every unit of the design, where $X_{ref}$ is the use in one reference flight, or 30 days for items that run all the time. Each unit draws its own life. Use counts only in the right setting: a component-stand flaw gathers use anywhere, a static-fire flaw in static fires and flights, and a flight flaw only in flight. A **trigger flaw** is a condition that the design can't take, such as a cold joint, a high horizontal speed or a fast propellant load. The quantity is the one in the cause column of its row. Treat it as normal over the design envelope, with the envelope's ends at ±2 standard deviations. The flaw's limit is the value that a fraction $\lambda$ of flights would pass (at most 0.9), with 2% scatter between units. All units fail it together, so it defeats redundancy. A flight no harsher than earlier good ones can't set it off, which is what the demonstrated range of [document 15](15-prediction-and-explanation.md) protects.

The draws are keyed by campaign seed and design revision. A copy of a design has the same flaws. A revision keeps each flaw with probability $\rho$ from PRE-M1 and gains new ones on the share $1-\rho$, so redesigning is not a free reroll.

**Expected result.** For flaws that can be exposed by $x_i$ flight-equivalents of ground test (share $\phi_i$), flight $n$ is lost with probability $1-e^{-m_n}$, where $q=1-e^{-\lambda}$ and

$$m_n=\sum_i\phi_i\int g(\lambda)\,e^{-\lambda x_i}\left[q(1-q)^{n-1}+0.2\,(n-1)\,q^2(1-q)^{n-2}\right]d\lambda$$

This formula is for tuning only, and 6,000 simulated programs confirm it. "Typical" means 10 flight-equivalents of component testing and 2 of static fire, "light" 3 and 1, "heavy" 50 and 5.

| Chance of losing flight number, % | 1 | 2 | 3 | 5 | 10 | 20 | 50 | 100 | Losses in 100 |
|---|---|---|---|---|---|---|---|---|---|
| First-time team, light tests | 74 | 53 | 40 | 30 | 19 | 12 | 6.0 | 3.5 | 9.6 |
| First-time team, heavy tests | 63 | 40 | 28 | 20 | 13 | 8.7 | 4.9 | 3.0 | 7.3 |
| Typical | 45 | 28 | 20 | 14 | 9.2 | 5.9 | 3.1 | 1.8 | 4.8 |
| Experienced team | 26 | 15 | 10 | 7.4 | 4.7 | 3.0 | 1.5 | 0.9 | 2.5 |
| Experienced, 20% new parts | 5.8 | 3.2 | 2.2 | 1.5 | 1.0 | 0.6 | 0.3 | 0.2 | 0.5 |

**Fit.** $A$ was fitted to brand-new rockets since 1990: 11 of 22 first flights failed, then 6 of 20, 2 of 15, 2 of 13 and 1 of 12 [1]. The data barely fix $s$. Anything from 0.05 to 0.3 fits almost as well, and 0.2 was chosen inside that range. The FAA's guide to failure probability [13] should be compared with it before the fit is final.

### FLR-M6 Build defects, inspection, burn-in and spares

**F0. Tuned. State: 4 values per defect.** Each vehicle built (or each 200 components of a spacecraft or base) gets a Poisson number of defects that would end a mission, spread over its components with the weights in FLR-M5.

| Quality level | Defects per vehicle | Cost and time (Tuned) |
|---|---|---|
| A, crewed standard | 0.001 | 1.6 |
| B, high | 0.005 | 1.2 |
| C, production | 0.022 (fitted to Soyuz-U) | 1.0 |
| D, fast prototype | 0.05 | 0.8 |

A defect is a weak part (60%, $k_w$ uniform between 0.2 and 0.95), a short life (25%, scale multiplied by 0.01 to 0.5) or a wrong assembly (15%, such as swapped lines or a reversed sensor). At $k_w$ = 0.5 a metal part with a factor of 1.4 fails at 0.76 of its limit load, and at 0.7 it fails at 1.07. Thirty percent of defects belong to a whole lot and affect 10 to 100% of its parts. Checking the rest of the lot after one failure is therefore worth the money. Beyond these, small harmless defects with $k_w$ above 0.95 are ten times as common and give inspections something to find.

**Finding them.** For a flaw of size $a$ in mm, a method detects it with probability $\left[1+(a/a_{50})^{-2.5}\right]^{-1}$. Each flaw has one fixed visibility number between 0 and 1 per method and is found if the probability exceeds it. Repeating the same inspection finds nothing new until the flaw grows. A different method can. Flaw size is $20(1-k_w)$ mm for a weak part and $10X/X^{\ast}$ mm for a short life or a life flaw. A wrong assembly is found by the acceptance test in 9 cases of 10 (all Tuned).

| Method | $a_{50}$, mm (Tuned) | Finds | Misses |
|---|---|---|---|
| Visual | 5 | Dents, big cracks, wrong routing | Anything inside |
| Dye penetrant | 0.8 | Surface cracks | Inner flaws |
| Ultrasonic or eddy current | 0.5 | Cracks and voids | Wrong assembly |
| X-ray | 1.5 | Inner voids, loose parts | Tight cracks |
| Proof load to $j$ times limit load | | Every part with true strength below $j$ | Life flaws. Uses fatigue life by STR-M13. |
| Powered acceptance test | | Wrong assembly, dead parts, early failures | Trigger flaws |
| Static fire | | Defects that show under real flow, heat and vibration | Vacuum, staging and flight loads |
| Inspection after flight | | Life flaws past half their life | Trigger flaws never reached |

Reading a crack or a wear state returns the true value with a 20% log-normal error, keyed by serial number and inspection number (Tuned).

**Early failures and burn-in.** Every single-point item, one without a backup, also has an early-failure mechanism with shape 0.35. Its scale is $1.9\times10^7$ years for space-grade parts (0.28% fail in the first year) and 21,500 years for commercial ones (3%). Running it 100 hours on the ground cuts the space-grade figure to 0.23%, and 500 hours to 0.19%. Ten such items plus 12 redundant pairs of boxes reproduce the measured survival of real satellites ([section 8](#8-validation)).

**Repair.** *Replacement* gives a new serial number. *Overhaul* multiplies wear use by 0.2, matching PRP-M11, and leaves flaws in place. A *field patch* restores $c$ to 0.9 at most and adds a shape-1 mechanism with a mean life of 30 days of use (Tuned).

**Spares for 900 days**, from the class table:

| Items | Expected failures | Spares for 90% | For 99% | For 99% if the true rate is twice the estimate |
|---|---|---|---|---|
| 6 fans or small pumps, 3 y | 4.9 | 8 | 11 | 18 |
| 12 valve sets, 8 y | 3.7 | 6 | 9 | 14 |
| 1 electrolysis unit, 2.5 y | 1.0 | 2 | 4 | 6 |
| 10 power converters, 50 y | 0.5 | 1 | 3 | 4 |

The planning screen shows spares against the number of failures they cover.

### FLR-M7 Redundancy that is really independent

**Exact. Run at design time.** Every component lists what it depends on: power bus, data bus, coolant loop, propellant manifold, computer, software version, design revision, lot, compartment, and any part whose burst could reach it (FLR-M8). For a redundant group, gather every direct and indirect dependency of each member as a set of bits and intersect the sets. Anything left in the intersection is a **shared cause**, and the design screen names it: "Both guidance computers run the same software". A hole through two members counts as a shared compartment.

Two strings with a 1% chance each fail together once in 10,000 missions. A flaw of 0.1% shared by both makes it once in 910. A third identical string improves the first figure to one in a million and the second hardly at all.

### FLR-M8 Propagation

**F2.** A failure spreads by physical carriers, each compared with the receiver's ordinary limits. There are no spread probabilities.

| Carrier | From | What reaches the neighbor | Compared with |
|---|---|---|---|
| Fragments | Engine burst, tank or bottle burst, impact | Kinetic energy, along a hidden direction fixed at build | Wall or blast-shield thickness, below |
| Blast | FLR-M9 | Overpressure, one shock travel time later | Overpressure limit |
| Fire, hot gas | Leaks, burn-through | Heat into thermal nodes through HEAT | Temperature limits (03, 06) |
| Leaked fluid | Tanks, lines, loops | Mass into a compartment through FLUID | Flammability, freezing, contamination |
| Lost power, data or cooling | Any node of the dependency graph | Zero supply through POWER, FLUID or COMMAND | Priority list of 06; freezing follows from its thermal model |
| Lost support | Broken fitting | Released part with mass and velocity (03) | Contact, or a new object |

**Fixed depth.** Within one step, new faults are resolved in rounds. Every effect of a round is worked out from the state at the end of the previous round, sorted by component number and then mechanism number, and applied together. After four rounds, effects still waiting go to the front of the next step's queue, 10 ms later in Live. Nothing is discarded, the cost is bounded, and the result doesn't depend on thread order.

**Stopping in time.** Each engine fault grows from first sign to burst over a time drawn once per unit, log-normal around the value below with spread 0.5. If a sensor, its logic and the valves act faster, the engine is lost but contained. A typical chain takes 0.35 s (Tuned).

| Fault | Growth time, median (Tuned) | Contained |
|---|---|---|
| Turbine blade loss | 0.02 s | 0% |
| Instability burn-through | 0.5 s | 76% |
| Bearing or seal distress | 5 s | 100% |
| Hot-gas leak | 30 s | 100% |

**Fragments.** Steel of thickness $h=\left(E/1.4\times10^9\right)^{2/3}/d$ stops a piece with energy $E$ (J) and width $d$ (m), $h$ in m (Ballistic Research Laboratory formula, unconfirmed). Aluminum needs 2.5 times as much (Tuned). A 0.1 kg blade at 400 m/s and 3 cm wide needs 11 mm, and a third of a turbine disk, 5 kg at 300 m/s and 12 cm wide, needs 25 mm. An uncontained engine throws three pieces in the plane of its turbine at hidden angles, and each strikes the first component on its line. A burst tank or bottle throws the pieces of STR-M7, which share 20% of the stored gas energy $pV/(\gamma-1)$ as kinetic energy in proportion to their mass (Tuned).

**Leaks and fire.** A compartment burns when fuel is between its flammability limits by volume (hydrogen 4 to 75%, methane 5 to 15%, kerosene vapor 0.7 to 5%, all unconfirmed), oxygen is present, and something is above 850 K or sparking. Purging with 1 kg/s of nitrogen keeps a hydrogen leak of up to 3 g/s safe, or 30 g/s of methane. Heat released is burned fuel times 120, 50 or 43 MJ/kg for the three fuels. Outside a cabin, fire needs its own oxidizer leak above about 20 km (Tuned). Cabin fires follow document 07.

### FLR-M9 Explosions

**F1. One evaluation per receiver, about 60 operations.** Propellants that mix before they burn explode with an equivalent TNT mass $W=Y m_p$, where $m_p$ is the mass of fuel and oxidizer in the tanks that opened, which STR-M7 supplies. Side-on overpressure at sea level depends on the scaled distance $Z=R/W^{1/3}$ (m/kg$^{1/3}$): $p_0=\exp\left(\sum_i k_i(\ln Z)^i\right)$ kPa. This is Swisdak's simplified fit to the Kingery curves for bursts on the ground [15] (coefficients unconfirmed).

| $Z$ | $k_0$ | $k_1$ | $k_2$ | $k_3$ | $k_4$ |
|---|---|---|---|---|---|
| 0.2 to 2.9 | 7.2106 | −2.1069 | −0.3229 | 0.1117 | 0.0685 |
| 2.9 to 23.8 | 7.5938 | −3.0523 | 0.40977 | 0.0261 | −0.01267 |
| 23.8 to 198.5 | 6.0536 | −1.4066 | | | |

$Z$ is clamped to this range. At air pressure $p_a$, use $Z'=Z\,(p_a/101325)^{1/3}$ and multiply the result by $p_a/101325$. The same 50 t blast gives 143 kPa at 100 m on the ground and 41 kPa at 30 km altitude. The shock moves at $U=340\sqrt{1+6p_0/(7\times101.3)}$ m/s. A table of arrival time against $Z$ is built once.

| How the propellants meet (yield $Y$, unconfirmed or Tuned) | Hydrogen | Methane | RP-1 | Storable |
|---|---|---|---|---|
| Tank opens in flight, ignites at once | 1% | 1% | 1% | 0.5% |
| Vehicle falls back or collapses on the pad | 10% | 10% | 10% | 5% |
| Upper value used for siting | 14% | not settled, use 20% | 20% to 227 t, 10% above | 10% |

| Propellant, falling back on the pad | TNT | 69 kPa: pad structure wrecked | 35 kPa: capsule limit | 7 kPa: thin tanks and light buildings | 1 kPa: windows | Fireball, width and time | Warning needed |
|---|---|---|---|---|---|---|---|
| 30 t RP-1 | 3 t | 56 m | 82 m | 0.26 km | 1.1 km | 104 m, 8 s | 1.0 s |
| 500 t RP-1 | 50 t | 143 m | 209 m | 0.66 km | 2.7 km | 257 m, 20 s | 2.0 s |
| 2,700 t, mostly RP-1 | 270 t | 250 m | 366 m | 1.2 km | 4.8 km | 441 m, 34 s | 2.7 s |
| 4,900 t methane | 490 t | 305 m | 446 m | 1.4 km | 5.8 km | 533 m, 41 s | 3.0 s |

The pressure levels are conventional damage thresholds (unconfirmed). A person is at risk of lung injury above about 100 kPa. The fireball follows $D=2.993\,(m_p/0.4536)^{0.32}$ m and $t=0.232\,(m_p/0.4536)^{0.32}$ s, with $m_p$ in kg, after Gayle and Bransford [2] (coefficients unconfirmed).

**Crew escape.** "Warning needed" is the least time between engine cutoff and explosion for a capsule that starts 40 m above the blast center and leaves at 6 g for 3 s, so that the shock reaches it at 35 kPa or less. The escape is flown by documents 01 to 05. This document supplies the shock, the fireball's heat and the capsule's limit.

**In vacuum there is no blast wave.** The damage is done by fragments and by the gas itself, which pushes with $\sqrt{2m_gE}/(4\pi R^2)$ Pa·s, where $m_g$ is gas mass and $E=4.184\times10^6\,W$ joules. A 10 t stage exploding 50 m from a 10 t craft of 20 m² adds 0.6 m/s.

### FLR-M10 Meteoroids, debris and shields

**F1. State: none. Penetration rates are computed per surface when a vehicle, its altitude band or the year changes, about 2,000 operations per surface.**

**Meteoroids.** The Grün model gives impacts by particles of mass $m$ (g) or more on a tumbling plate at 1 AU, per m² per second (form and coefficients unconfirmed):

$$F=(2200m^{0.306}+15)^{-4.38}+1.3\times10^{-9}(m+10^{11}m^2+10^{27}m^4)^{-0.36}+1.3\times10^{-16}(m+10^6m^2)^{-0.85}$$

Density is 2.5 g/cm³ and speed 20 km/s. Multiply by $r^{-1.8}$ with distance $r$ from the Sun in AU, held at its 3.5 AU value beyond that (Tuned). Near a planet multiply by $1+(v_{esc}/v_\infty)^2$, with $v_\infty=17r^{-0.5}$ km/s and $v_{esc}$ the local escape speed, and by $(1+\cos\theta)/2$, where $\theta$ is the angular radius of the planet with its atmosphere. At 400 km over Earth these are 1.41 and 0.65. Meteor streams and planetary rings can be added as extra terms.

**Debris, 2025.** A density table of debris and dead satellites over 10 cm (Tuned to about 15,000 objects in low orbit) is multiplied by a closing speed of 10 km/s. Smaller sizes follow $(d/10)^{-1.38}$ from 1 to 10 cm, $d^{-2}$ from 1 mm to 1 cm and $d^{-2.6}$ below, with $d$ the width in cm and the pieces joined at their ends. The slopes come from ESA's population counts (unconfirmed). Interpolate the logarithm between columns. Working satellites, about 10,000, are kept apart because they make no small debris until they break. Their density per km³ is 1.55×10⁻⁷ from 480 to 560 km, 1.5×10⁻⁸ from 1,180 to 1,220 km, and 8×10⁻¹⁰, 5×10⁻⁹, 3×10⁻⁹ and 5×10⁻¹⁰ at 400, 580, 700 and 900 km (Tuned).

| Altitude, km | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 1000 | 1200 | 1400 | 1600 | 2000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Debris over 10 cm per km³, × 10⁻⁹ | 0.1 | 0.6 | 2 | 6 | 13 | 20 | 42 | 32 | 24 | 10 | 14 | 4 | 1 |

| Hits per m² of cross-section per year | > 0.1 mm | > 1 mm | > 3 mm | > 1 cm | > 10 cm |
|---|---|---|---|---|---|
| Debris, 400 km | 0.60 | 1.5×10⁻³ | 1.7×10⁻⁴ | 1.5×10⁻⁵ | 6.3×10⁻⁷ |
| Debris, 550 km | 2.7 | 6.7×10⁻³ | 7.4×10⁻⁴ | 6.7×10⁻⁵ | 2.8×10⁻⁶ |
| Debris, 800 km | 13 | 3.2×10⁻² | 3.5×10⁻³ | 3.2×10⁻⁴ | 1.3×10⁻⁵ |
| Meteoroids, 400 km | 1.1 | 3.9×10⁻⁴ | 5.4×10⁻⁶ | 4.5×10⁻⁸ | 4.4×10⁻¹² |
| Meteoroids, 1 AU from the Sun | 1.2 | 4.2×10⁻⁴ | 5.9×10⁻⁶ | 4.9×10⁻⁸ | 4.8×10⁻¹² |

This is a stand-in for NASA's ORDEM model and should be replaced by tables run from ORDEM offline. A campaign that starts before 2025 begins FLR-M11 with shell numbers on a straight line from zero in 1957 to the 2025 values (Tuned), and its ratio to 2025 multiplies this table.

**Shields.** A thin outer sheet breaks a particle into a cloud that spreads across the gap before it meets the wall. The largest particle stopped, in cm, by a two-sheet Whipple shield is (Christiansen's equations [3], coefficients unconfirmed):

$$d_c=\left[\frac{t_w(\sigma/40)^{0.5}+t_b}{0.6(\cos\theta)^{5/3}\rho_p^{0.5}V^{2/3}}\right]^{18/19}\ (V\cos\theta\le3),\qquad d_c=\frac{3.918\,t_w^{2/3}S^{1/3}(\sigma/70)^{1/3}}{\rho_p^{1/3}\rho_b^{1/9}(V\cos\theta)^{2/3}}\ (V\cos\theta\ge7)$$

with a straight line in $V\cos\theta$ between 3 and 7 km/s. $t_w$ is the wall, $t_b$ the bumper and $S$ the gap, in cm. $\sigma$ is the wall's yield strength in ksi, $\rho_p$ and $\rho_b$ the particle and bumper densities in g/cm³, $V$ the speed in km/s and $\theta$ the angle from head-on. A shield stuffed with ceramic and aramid cloth uses:

$$d_c=\frac{2.35\left[t_w(\sigma/40)^{0.5}+0.37m_b\right]}{\rho_p^{0.5}V^{2/3}(\cos\theta)^{4/3}}\ (V\le2.6(\cos\theta)^{-0.5}),\qquad d_c=\frac{0.6(t_w\rho_w)^{1/3}S^{2/3}(\sigma/40)^{1/6}}{\rho_p^{1/3}V^{1/3}(\cos\theta)^{0.5}}\ (V\ge6.5(\cos\theta)^{-1/3})$$

with a straight line in $V$ between, wall density $\rho_w$, and $m_b$ the bumper and cloth together in g/cm². A single wall of $t$ cm stops $d_c=\left[\frac{t\,B^{0.25}}{9.43(\rho_p/\rho_t)^{0.5}(V\cos\theta/C)^{2/3}}\right]^{18/19}$, with $B$ the Brinell hardness (120), $\rho_t$ the wall's density and $C$ the speed of sound in it (5.1 km/s).

| Shield, aluminum | Stops at 3, 7, 11 km/s | Expected holes per 100 m² of cross-section in 10 years: 400 km | 800 km | Cruise at 1 AU |
|---|---|---|---|---|
| 3 mm wall | 1.7, 1.0, 0.7 mm | 3.8 | 40 | 2.2 |
| 4.8 mm wall | 2.6, 1.5, 1.1 mm | 1.0 | 14 | 0.41 |
| 1 mm, 5 cm gap, 3 mm wall | 2.4, 4.9, 3.6 mm | 0.089 | 1.8 | 0.0053 |
| 2 mm, 10 cm gap, 4.8 mm wall | 3.9, 8.4, 6.2 mm | 0.030 | 0.62 | 6.1×10⁻⁴ |
| Stuffed, 11.4 cm gap, 4.8 mm wall | 8.3, 13, 11 mm | 0.0099 | 0.21 | 3.0×10⁻⁵ |

These use debris speeds of 4, 8, 11 and 14 km/s with weights 0.15, 0.25, 0.35 and 0.25, and angles of 15°, 45° and 70° with weights 0.25, 0.5 and 0.25. A fixed sum of 12 terms per surface is enough. In low orbit debris drives the shield, and between planets a thin double wall is enough.

**What a hit does.** The size comes from the flux above the smallest $d_c$ on the surface. A penetration makes a hole of $3(d^3-d_c^3)^{1/3}$ (Tuned) and passes its area to document 07 for a cabin, 02 for a tank and 06 for a radiator. A 10 mm particle at 10 km/s through the fourth shield leaves a 27 mm hole. Smaller particles only wear coatings, windows and solar cells, as a steady rate.

**Large objects are tracked.** Pieces over 10 cm in low orbit pass within 1 km of a station 2.8 times a year at 400 km and 43 times at 800 km. At 550 km there are 160 a year, nearly all of them working satellites. A 100 m² station that never moves would be struck once in 11,000 years at 400 km and once in 700 years at 800 km. Each approach inside 5 km is an event drawn by FLR-M3 with a warning 72 hours ahead and an uncertainty that shrinks as it nears (Tuned). The player chooses to spend propellant or accept it.

### FLR-M11 Breakup, collisions and debris growth

**F1. State: 18 values for the whole campaign, 300 operations per step of 0.1 year.** NASA's standard breakup model [4] gives the number of pieces of at least $L$ meters: $N=0.1M^{0.75}L^{-1.71}$ for a collision and $6L^{-1.6}$ for an exploding stage. Above 40 J per gram of target everything shatters and $M$ is both masses in kg. Below that, $M$ is the projectile's mass times the square of the speed in km/s. A 1,460 kg collision makes 1,200 pieces over 10 cm and 62,000 over 1 cm. A spent stage that explodes makes 240 and 9,500. Speeds relative to the parent are log-normal: $\log_{10}\Delta v$ (m/s) has mean $0.9\chi+2.9$ for collisions or $0.2\chi+1.85$ for explosions and spread 0.4, with $\chi=\log_{10}(\text{area}/\text{mass, m²/kg})$ (unconfirmed). Use $\chi$ normal with mean −0.8 and spread 0.4 (Tuned). The 50 largest pieces become objects for the first day. The rest go into the shells.

**Shells.** Nine shells of 200 km from 200 to 2,000 km hold dead intact objects $I$ and fragments over 10 cm $F$. In a shell of volume $V_s$, with speed 10 km/s, intact pairs collide at $\tfrac12I^2(4a)v/V_s$ and fragments destroy intact objects at $0.3\,IF(1.05a)v/V_s$. Each destroys what it hits and adds pieces from the formula with $M$ = 1,800 or 900 kg, 70% in the same shell and 15% in each neighbor. Drag moves $I/\tau$ and $6F/\tau$ per year to the shell below. The target area $a$ is 5.7 m².

| Shell, km | 200 | 400 | 600 | 800 | 1000 | 1200 | 1400 | 1600 | 1800 |
|---|---|---|---|---|---|---|---|---|---|
| $\tau$, years (Tuned) | 0.4 | 9 | 110 | 900 | 4,000 | 10⁴ | 2×10⁴ | 4×10⁴ | 8×10⁴ |
| $I$ in 2025 (Tuned) | 50 | 400 | 1,000 | 1,100 | 420 | 170 | 450 | 70 | 20 |
| $F$ in 2025 (Tuned) | 100 | 700 | 2,900 | 4,300 | 1,500 | 500 | 900 | 200 | 80 |

The ratio of $F$ to its 2025 value multiplies the debris flux in FLR-M10. Working satellites are assumed to dodge and are left out. Those not removed at the end of their life join $I$ in their shell. With 2,000 satellites launched a year:

| Orbit | Removed at end of life | Fragments there after 25, 50, 100 years |
|---|---|---|
| 400 to 600 km | 50% | ×5.5, ×6.6, ×6.8 |
| | 90% | ×0.4 throughout |
| 600 to 800 km | 50% | ×47, then above 100 |
| | 90% | ×2.7, ×10, ×46 |
| | 99% | ×0.7, ×0.7, ×0.9 |
| 800 to 1,000 km | 90% | ×3.5, ×18, then above 100 |
| | 99% | ×1.2, ×1.7, ×3.7 |

The multiplier is capped at 100, beyond which the model means nothing and the shell is closed to crews and insurance. Around the Moon and Mars, only what the player leaves counts.

### FLR-M12 Sensors, software and people

**Sensors, F2, 5 values each.** A reading is $r=s\,x(t-\tau)+b+d\,t+\text{noise}$, with $x$ the truth. A healthy sensor has $s$ = 1 and small $b$, owned by documents 02, 05 and 06. Faults set $s$ = −1 (installed backwards), $s$ = 4.448 (wrong unit), a jump in bias $b$, a drift $d$, a stuck value, a delay $\tau$ or silence. Three sensors with a middle-value vote give a wrong output for 0.03% of missions if each is bad in 1%. Requiring two of two to agree before an engine is cut trips falsely in 0.01% and misses a real fault in 2%.

**Software.** The game never invents a bug in a player's script. It makes real ones possible. Every data interface declares a unit and a number range, and the simulation applies the real conversion when the two ends disagree. A value outside the range stops the program with an error, on every computer running the same version at once. A script that overruns, reads a stale value or divides by zero does what GNC-M18 says and no more. For the agency's own software, trigger flaws from FLR-M5 are limits on a range, never random crashes.

**People, F1.** Each critical action adds $0.003\,k/P_F^2$ to a person's error count, with $P_F$ the performance factor of CRW-M19 and $k$ 1 for a task from memory, 0.3 with a checklist and 0.06 with a checklist and a second person (Tuned, around the generic error rate of 0.003 used in nuclear safety studies [20], unconfirmed). When the count passes a hidden limit drawn as in FLR-M2 with $\eta=\beta=1$, that action goes wrong, and a new limit is drawn. A hundred critical steps give 0.30, 0.09 or 0.02 errors. The error is a skipped step, the neighboring switch, or a number with two digits swapped. An "are you sure" check catches it if the player looks. Actions that the player performs are never altered.

### FLR-M13 Diagnosis, investigation and return to flight

**F1. 27,000 operations per update at 1 Hz, for the watched vehicle only.** Each sensor gives a residual $r_k$, its reading minus document 15's predicted value, over the band's standard deviation. Each fault mode $m$ has a signature $G_{mk}$, the change in every reading that the fault causes at full size. Signatures are made offline by running the owner models with and without the fault. The score is

$$\ell_m=\max_{v\in\{0.25,\,0.5,\,1,\,1.5,\,2\}}\left[-\tfrac12\sum_k(r_k-vG_{mk})^2\right]-0.5,\qquad \ell_0=-\tfrac12\sum_kr_k^2$$

The display lists causes as **consistent** (within 2 of the best), **unlikely** (within 6) or **ruled out**. With six sensors on an engine and five possible faults, the right cause came first in 99.9% of 4,000 full-size faults and 93% at half size. With thrust and chamber pressure alone it came first in 72% and 55%.

**After a loss**, document 15 walks the cause chain with the evidence that survived. This document supplies the possible parents (the second column of the failure-mode table), the evidence that shows them (the third), and the tests that separate two candidates. An investigation runs through telemetry review (2 weeks), records and sister units (4 weeks), wreckage if recovered (8 weeks) and replica tests (4 weeks each), all Tuned. Real stand-downs before the next flight ran from 135 days (AMOS-6) and 177 (CRS-7) to 513 (Ariane 5), 906 (after Columbia) and 975 (after Challenger) (dates from memory).

| Corrective action | Effect on a design flaw | Cost |
|---|---|---|
| Redesign the part | Removes it, unless marked hard to fix, when only the second attempt does | New parts, which can bring flaws of their own |
| Inspect or screen | Rejects units by FLR-M6 | Time on every unit |
| Operating limit | Avoids a trigger flaw completely | Launch windows, performance |
| Fly as is | None | A known risk, recorded as a decision |

If the wrong cause is fixed, the flaw stays. The return-to-flight board shows which evidence supports the finding and what has not been tested.

### FLR-M14 Player settings

| Setting | Hidden flaws and defects | Life | Strength | Meteoroids and small debris | Player's own mistakes |
|---|---|---|---|---|---|
| Full | On | Unit's own draw | Unit's own draw | On | Real consequences |
| Physics only | Off | Class median for wear, never for constant-rate and early failures | Mean of sound parts | Off, tracked objects stay | Real consequences |
| Off | Off | Counted and shown, no fault | Limit crossings logged and shown, part holds | Off | Real consequences |

In every setting all draws are made and all exposures added, so switching never changes the later draws. Loads, temperatures and flows are computed the same way. With failures off, hitting the ground, running dry and leaving the crew without air still have their physical results, because they are outcomes and not component failures. The setting is logged with the flight.

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Use and limits at each owner's step. Propagation every 10 ms. |
| Coast | Rates averaged over each orbit or day-night cycle, crossing times solved in advance. One daily draw per object for FLR-M3. |
| Campaign | The same as Coast for each unit in service. Delegated flights add the use from their certified table, and any flight that would bring a mechanism past its life is run as a full job. Debris shells step at 0.1 year. |

**Hand-off.** Use $X$ is the only quantity carried, and it is copied unchanged. The rate is recomputed from the new regime's drivers. Daily cells start at fixed times and don't notice a change of regime. Leaving Live requires the propagation queue to be empty, no fire and no growing fault. A blast, a fragment in flight or a leak faster than 1% per hour keeps the object in Live. Faults conserve mass and energy through their owners' packets: a hole moves gas, a break splits momentum by STR-M7.

**Bit-for-bit repeats** need only the shared library's logarithm, exponential, power and square root, a fixed rational approximation to the inverse normal distribution, 50 bisections where a curve is inverted, and sorted queues.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Position, altitude, air pressure, distance from the Sun | |
| LOAD | Load, pressure and temperature with margins | Blast overpressure and gas push on each object |
| HEAT | Component temperatures from 06 | Fire and fireball heat |
| POWER, FLUID | Supply per bus, tank and cabin contents | Shorts, leaks, hole areas |
| DOSE | Doses and particle rates | |
| COMMAND | Actions, for cycles, starts and human error | Altered action after a crew slip |
| MASS, FORCE | Masses and velocities for impacts | Fragments as new objects |
| HEALTH | Use counters from all owners | Condition, active faults, parameter changes |

HEALTH goes out twice. The true copy goes to the owners. The diagnosed copy, with only what sensors and inspections support, goes to displays, scripts and documents 05 and 15.

## 6. Computing cost

| Item | State, 64-bit values | Operations | Longest step |
|---|---|---|---|
| Component in Live, three mechanisms | 11 | 20 | Owner's step, 10 ms to 60 s |
| Vehicle of 200 components, a third of them on 10 ms steps | 2,200 | 0.2 million per second | |
| Component in Coast or Campaign | 3 uses, lives remade from their keys | 0 between events | Event to event |
| Environment draw | 0 | 40 per object, process and day | 1 day, crossing solved exactly |
| Fault round | Queue of up to 64, spilling to the next step | 100 per effect | 10 ms |
| Explosion | 0 | 60 per receiver, once | Event |
| Shield rates | 1 per surface | 2,000 per surface when conditions change | 1 day |
| Debris shells | 18 | 300 | 0.1 y |
| Diagnosis, 60 faults, 30 sensors | 0 | 27,000 per update | 1 s |
| Design flaws | 6 per flaw, 10 to 30 per design | At design freeze | |

Four Live vehicles need about 1 million operations per second. A background vehicle needs 600 values and nothing between events.

## 7. Failure-mode table

This is the starting set. The cause column names the quantity and its limit, with the owning document in brackets. The exact limit is in section 7 of that document. "Use" means use against hidden life in FLR-M2. The symptom column also lists the evidence for document 15. Every row can carry a design flaw (FLR-M5) or a build defect (FLR-M6), which lowers its limit or shortens its life.

| ID | Fault | Cause quantity and limit | What the crew sees | Consequence | Recovery |
|---|---|---|---|---|---|
| F01 | Turbopump bearing worn out | Damage $D$, use [02] | Vibration and turbine temperature rise in the last 10% of life | Less thrust, then cutoff or burst | Throttle down, shut down, fly on with fewer engines |
| F02 | Turbine blades fail | Turbine inlet above 1.1 times rated [02] | Temperature spike for 20 ms | Burst, fragments | None in time; blast shields |
| F03 | Pump overspeed | Inlet margin below 0.4, or gas above 2% [02] | Speed jump, low inlet pressure | Cutoff or burst | Settle propellant, raise tank pressure |
| F04 | Chug | Injector pressure margin below 1 [02] | Thrust swings by 10% | Valves and lines wear ten times faster | Throttle up |
| F05 | High-frequency instability | Hazard from PRP-M10, use | Loud vibration, 0.5 s | Burn-through | Fast cutoff; baffles in the next design |
| F06 | Chamber wall burns through | Wall temperature over PRP-M6 limit [02] | Wall temperature, bright streak, lost performance | Hot-gas leak, fire | Throttle down, more film cooling |
| F07 | Hard start | Pressure spike over 1.5 times rated [02] | Spike at ignition | Chamber breaks | Stop, purge, chill, try again |
| F08 | No ignition | Starts, use [02] | No chamber pressure | No thrust | Second igniter, other engines |
| F09 | Nozzle side load | Separation margin below 1 [02] | Actuator load, shaking | Actuator or nozzle breaks | Throttle up or shut down |
| F10 | Solid motor joint leaks | Seal temperature below the unit's own limit, FLR-M4 [02, 06] | Flame at the joint, slightly low pressure | Burns the neighbor, loss of vehicle | Escape. Limit on launch temperature. |
| F11 | Solid motor case bursts | Pressure over case strength [02, 03] | Pressure rise | Loss of vehicle | Escape |
| F12 | Tank overpressure | Regulator stuck open, pressure over burst [02, 03] | Tank pressure climbs | Vents, then ruptures | Close isolation valve, vent |
| F13 | Helium bottle bursts | Loading rate or temperature outside the demonstrated range; pressure over strength [02] | Strain, small pressure drop | Tank ruptures, pad explosion | Hold and drain. Slower, warmer loading. |
| F14 | Valve stuck or leaking | Cycles, use [02] | Flow and pressure disagree | Wrong mixture, lost branch | Cycle it, isolate, use the backup |
| F15 | Thruster stuck on | Pulses, use [02, 05] | Unwanted rotation, propellant falling | Spin, propellant lost | Close the manifold |
| F16 | Catalyst bed decays | Starts below 390 K [02] | Slow, weak pulses | Weak control | Preheat, change string |
| F17 | Ion thruster grids worn | Propellant used, use [02] | Arcs, falling beam current | Thruster lost | Switch to a spare |
| F18 | Reactor fuel overheats | 1.05 times rated, or too little cooldown flow [02, 06] | Core and gas temperature | Fuel loss, contamination | More flow, shut down, keep distance |
| F19 | Tank ruptures | True rupture margin below 0 [03] | Pressure over plan | Vehicle cut in two | Vent early |
| F20 | Shell buckles | True buckling margin below 0, or pressure lost [03] | Load alarm, tank pressure low | Collapse | Throttle down, restore pressure |
| F21 | Strut or fitting breaks | Load over unit strength × $k_w$ [03] | Shock, then readings from the freed part | Released part, often a tank burst | None in time. Load tests by lot. |
| F22 | Fatigue crack in a reused tank | Damage $D$, use [03] | Pressure decay test, crack found | Leak, or burst if deeper than $a_c$ | Patch, lower pressure, retire |
| F23 | Pogo | Margin below 0 dB [03] | Pulsing at 5 to 30 Hz | Engine cutoff, extra load | Throttle, gas accumulator |
| F24 | Stages fail to part | Device demand, use; clearance below 0 [03] | No separation signal, low acceleration | Stuck stage or contact | Backup command, abort |
| F25 | Panel torn off | Venting difference over 7 kPa [03] | Camera, vibration | Debris strike, lost insulation | Lower climb rate |
| F26 | Equipment shaken loose | Noise and vibration over qualified level × time [03] | Dropouts during ascent | Lost box | Backup unit |
| F27 | Heat shield breached | Bondline temperature, or a hole [04] | Sensors fail one after another, drag off-center | Burn-through, breakup | Inspect in orbit, repair, wait for rescue |
| F28 | Debris strikes the vehicle | Impact energy over panel limit [04, 03] | Launch cameras, impact sensors | Hidden damage to F27 | Inspect before entry |
| F29 | Loss of control in the air | Pressure × angle of attack over limit [04, 05] | Attitude error, load alarm | Breakup | Escape |
| F30 | Parachute fails | Opening load over strength, demand use [04] | Descent too fast | Hard landing | Reserve parachute, engines |
| F31 | Lightning strike | Cloud and field rule broken at launch [04] | Many alarms at once | Power dropout, lost alignment | Reset buses, backup reference |
| F32 | Gimbal actuator jams | `gimbal_travel`, use; stall load [05, 02] | Command and position disagree | Off-center thrust | Shut that engine down, trim with others |
| F33 | Wheel or gyro bearing seizes | `wheel_revolutions`, use; `cmg_bearing_load` over limit [05] | Motor current rises | Less control torque | Unload it, use thrusters |
| F34 | Star tracker blinded | Protons over 1,000 per cm² s, or Sun in view [05, 08] | Lost stars | Attitude drifts | Hold on gyros, turn away |
| F35 | Sensor stuck, drifting or reversed | Build defect, use, dose | Disagrees with its neighbors | False cutoff or wrong steering | Vote it out, inhibit the limit |
| F36 | Number out of range | Value over the declared range [05] | Computer stops, and so does its twin | Guidance lost | Different backup software |
| F37 | Unit mismatch | Two ends declare different units [05] | Residuals that always lean one way | Missed corridor | Independent orbit fix, correction burn |
| F38 | Script overruns or acts on old data | Operations over budget, data age [05] | Late or repeated commands | Wrong burn | Take over by hand |
| F39 | Antenna or transmitter fails | Use, pointing error [05] | Silence, low margin | No contact | Low-gain antenna, timed recovery |
| F40 | Coolant pump fails | Hours, use [06] | Loop flow falls | Boxes overheat in minutes | Second loop, shed load |
| F41 | Radiator or loop punctured | Hole from FLR-M10 [06] | Accumulator level falls | Cooling lost | Isolate the panel |
| F42 | Propellant line freezes | Below 275 K hydrazine, 262 K nitrogen tetroxide [06] | Line temperature, no thrust | Blocked, may burst on thaw | Heaters, turn to the Sun, thaw slowly |
| F43 | Battery runs away | Above 403 K [06] | Temperature and voltage | Fire, neighbors heated | Disconnect, cool, vent |
| F44 | Solar wing stuck | Deployment demand, use [06] | Low current, no end switch | Power short | Shake, spin, spacewalk |
| F45 | Short circuit | Damaged insulation, standing water, use [06, 07] | Current spike, bus voltage drops | Bus lost, spark | Open breakers, restore by priority |
| F46 | Heater switch welds shut | Voltage over switch rating; heater time [06] | Tank temperature at top of scale | Damaged wiring, later a tank burst | Scrap the tank; in flight, lifeboat |
| F47 | Refrigerator or sunshield fails | Use, wrong attitude [06, 02] | Tank pressure climbs | Boil-off | Vent, shade, burn early |
| F48 | Cabin leak | Hole area [07] | Pressure falling | Time left from CRW-M4 | Close hatches, patch, suit up |
| F49 | Carbon dioxide removal stops | Use, dust, canister full [07] | CO₂ climbs over hours | Impairment | Spare canister, adapter |
| F50 | Cabin fan fails | Use [07] | Silence, headache | Bad air pocket by the sleeper | Move, portable fan |
| F51 | Cabin fire | Spark or heat with fuel and oxygen [07] | Smoke, CO | Burns, pressure, toxic air | Cut airflow and power, extinguish, vent |
| F52 | Suit leak or water in helmet | Use, puncture [07] | Oxygen use, wet neck | Minutes to return | Buddy hose, end the walk |
| F53 | Crew slip | Error count over limit (FLR-M12) [07] | An unexpected switch state | Wrong action | Checklist, second person, undo |
| F54 | Computer upset | Particle events [08] | Reset or wrong value | Safe mode | Restart, error-correcting memory |
| F55 | Latch-up | Particle events [08] | Current jump | Part destroyed after 0.1 s | Automatic power cycle |
| F56 | Electronics reach dose limit | Dose over unit limit [08] | Leakage, slow parts | Box fails | Spare, more shielding |
| F57 | Static discharge | Surface voltage over 500 V [08] | Glitches near midnight in high orbit | Upset, damaged cells | Grounding, plasma source |
| F58 | Landing leg collapses | `gear_stroke` or `gear_member_load` over limit [09] | Tilt, leg sensor | Leaning vehicle | Balance on engines, lift off |
| F59 | Tip-over | `tip_margin` below 0 [09] | Tilt rate | Vehicle lost | Go around before contact |
| F60 | Dust in seals and radiators | Dust mass per seal, `ejecta_fluence`, cover on panels [09, 04] | Slow leak, warm loops | Shorter life | Brush, spare seals |
| F61 | Docking latch or seal fails | `scs_load`, `hcs_load`, `hook_preload` or port loads of STR-M16, use [09, 03] | Latch signal, pressure test | No hard dock | Back off, second port |
| F62 | Excavator or drill wears out | Hours × abrasion, use [11] | Motor current, slower output | Production stops | Rebuild, spare teeth |
| F63 | Water or gas plant contaminated | Impurity over the plant's limit [11] | Output and purity fall | Propellant or oxygen short | Clean, replace stack |
| F64 | Orbital weld or joint is weak | Build defect, no proof test [11, 03] | Vibration mode shifts, leak | Section parts | Proof load, clamp |
| F65 | Habitat spin imbalance | Mass offset over trim range [11, 03] | Wobble | Bearing and joint wear | Move ballast, slow the spin |
| F66 | Magnet quench (**Speculative** in drives) | Superconductor temperature over critical [12, 08] | Voltage jump | Field lost in seconds, heat dumped | Dump circuit, cool again |
| F67 | Fusion first wall embrittled (**Speculative**) | Neutron damage, use [12] | Leak, impurity in plasma | Drive down | Change the wall |
| F68 | Dust erodes a starship's bow (**Speculative**) | Mass of dust met at speed [12] | Shield thickness gauge | Holes | Spare shield, slower cruise |
| F69 | Small meteoroid or debris hole | FLR-M10 | Thud, slow pressure loss | F41 or F48 | Find and patch |
| F70 | Collision with a tracked object | Miss distance 0 | Warning 72 hours ahead | Vehicle and orbit lost | Maneuver, shelter |
| F71 | Pad wrecked | Overpressure over 69 kPa | Pad cameras and sensors lost | Months without launches | Rebuild, second pad |
| F72 | Engine or hull damaged at touchdown | `hull_clearance` below 0, `hull_contact_load` or `ground_pressure` over limit [09] | Shock, low chamber pressure at restart | Engine unsafe to restart, leak | Inspect, fly on other engines |

## 8. Validation

The script makes 51 comparisons in about 12 seconds. 47 meet their tolerance and 4 miss. Ten further rows are fits and aren't counted. "Memory" marks a published value that was not read in a source for this document.

| Case | What | Computed | Reference | Tolerance | Result |
|---|---|---|---|---|---|
| FLR-V1a | Failure time, 10 s steps up to one 900-day step | 4×10⁻¹¹ worst error | analytic | 10⁻⁹ | Checked, pass |
| FLR-V1b | Failure time with a varying driver, 1 s steps | −0.012% | analytic | 1% | Checked, pass |
| FLR-V1c | 15,000 mechanisms, three step patterns, units and days that differ | 0 | 0 | 0 | Checked, pass |
| FLR-V2 | 200,000 units against Weibull shapes 0.35, 1 and 4; independence of mechanisms | distance 0.002 or less; correlation 0.0007 | analytic | 0.0036; 0.01 | Checked, pass |
| FLR-V3a | Daily cells: mean arrivals; variance over mean | +0.9%; 1.02 | analytic; 1 | 5%; 7% | Checked, pass |
| FLR-V3b | Arrivals on other days after hiding for ten | 0 changed | 0 | 0 | Checked, pass |
| FLR-V4 | Load against strength, 400,000 units | 2.78% | 2.81%, closed form | 3% | Checked, pass |
| FLR-V5a | Power-law flaws give a power-law growth curve, two values | below 0.001% | analytic | 1% | Checked, pass |
| FLR-V5b | Losses in 20 flights, 6,000 simulated programs | 1.31 | 1.31, formula | 5% | Checked, pass |
| FLR-V6a | Losses in five long records, model unchanged after its fit | 29 | 14 (memory) | factor 1.5 | **Checked, miss** (2.1) |
| FLR-V6b | The same five one by one, with team factor 0.5 | $p$ from 0.26 to 1 | memory | $p\ge0.05$ | Checked, pass |
| FLR-V6c | Five new companies one by one, with team factor 1.9 | $p$ from 0.21 to 1 | memory | $p\ge0.05$ | Checked, pass |
| FLR-V7 | Soyuz-U, 786 flights, growth alone | 4.8 | 22 (memory) | factor 1.5 | **Checked, miss** (0.22) |
| FLR-V8a | Satellites working after 5 and 10 years | 94.8%, 92.6% | 94.3%, 92.2%, Weibull fit in [5] (memory) | 1 point | Checked, pass |
| FLR-V8b | Engines failed at design life | 1.00% | 1% | 10⁻⁶ | Checked, pass |
| FLR-V9 | Two strings with a shared flaw, 2 million missions | 1.12×10⁻³ | 1.10×10⁻³, closed form | 8% | Checked, pass |
| FLR-V10 | Overpressure at six siting distances | −2.2% to +0.6% | explosives safety factors (memory) | 10% | Checked, pass |
| FLR-V11a | Whipple equations meet at 3 and 7 km/s | equal | analytic | 0.1% | Checked, pass |
| FLR-V11b | Station laboratory shield at 7 km/s | 1.31 cm | 1.35 cm (memory) | 10% | Checked, pass |
| FLR-V12 | Pieces over 10 cm: Iridium–Cosmos, Cosmos 1408 | 1,211 and 1,534 | 2,300 and 1,800 (memory) | factor 2 | Checked, pass |
| FLR-V12 | The same for Fengyun-1C | 829 | 3,400 (memory) | factor 2 | **Checked, miss** (0.24) |
| FLR-V13a | Debris shells, 0.1 against 0.05 year steps | 0.002% | analytic | 1% | Checked, pass |
| FLR-V13b | Collisions in 200 years without launches, before any fit | 22.6 | 10.8, from [6] (memory) | factor 2 | **Checked, miss** (2.09) |
| FLR-V13c | Collisions 2005 to 2025, after the fit | 1.35 expected | 1 happened (memory) | $p\ge0.05$ | Checked, pass |
| FLR-V14 | Shuttle seal damage against temperature, two coefficients | 5.085, −0.1156 | 5.085, −0.1156, published fit [8] (memory) | 1% | Checked, pass |
| FLR-V14b | Damaged flights in the table behind that fit, at 63 °F or colder and at 66 °F or warmer | 4, 3 | 4, 3, read in [7] | 0 | Checked, pass |
| FLR-V15 | Reused 16-bit channel, five times the old speed | overflows; the old value doesn't | | | Checked, pass |
| FLR-V16 | Right cause first, six sensors, full-size fault | 99.9% | | 95% | Checked, pass |

**Fits, not counted.** $A$ and five loss rates from [1], which differ from the data by at most 6.3 percentage points. Early-failure scale, from the satellite curve at 1 and 15 years. Debris and satellite totals. Collision area, from the projection in V13b.

**The misses.**
- **V6a.** The five records are Falcon 9 (first 500 flights, 4 losses), the Space Shuttle (135, 2), Ariane 5 (117, 5), Atlas V (100, 1) and Delta II (155, 2), counting partial failures and pad losses. Only successful rockets, mostly from teams with earlier vehicles, live long enough to have such a record, so the sample is favorable. The team factor of 0.5 is a fit to their total. V6b then tests only how the losses are shared out, and it is weak: any count from 1 to 9 would have passed for Falcon 9. Falcon 9 and Ariane 5, and Falcon 1 in V6c, also supplied early flights to the fitted data.
- **V7.** Growth alone can't explain a rocket that kept failing at about 2% after hundreds of flights. The quality level supplies that floor, and level C is fitted to this case.
- **V12.** The breakup model is known to undercount this event. The target was a complete satellite with many light panels. Its real count should be entered as data in campaigns that include it.
- **V13b.** Ten square meters per object was a first guess. Fitting 5.7 m² brings the total to 10.8. The population then stays level for about 50 years and grows by 36% in 200, which is the published story (memory).

**Traceable-cause fixtures.** These replay real events through the whole system. All are targets. Apollo 13, CRS-7 and Ariane 501 are written out as cause chains in [document 15](15-prediction-and-explanation.md). Facts without a source number are from memory and should be checked against [16] to [19].

| Case | Event | Chain through this document | Must reproduce |
|---|---|---|---|
| FLR-V17 | Challenger, January 28, 1986 | F10. Joint at 31 °F, when the coldest earlier launch was 53 °F [7] → seals below their limits → gas leak → hot-gas carrier burns the strut and tank → F19 | The fitted record gives 4.9 of 6 seals damaged at 31 °F and 0.2 at 75 °F. The same vehicle flies at 75 °F. |
| FLR-V18 | Columbia, February 1, 2003 | F28. Foam, 0.76 kg at 236 m/s, 21 kJ on a wing edge → hidden F27 → heating of document 04 | Unseen unless inspected in orbit. Sensor losses in the right order on entry. |
| FLR-V19 | Apollo 13, April 1970 | F46 → F45 → F12 → loss of fuel cells through the dependency graph | Two tanks sharing one bay are not independent |
| FLR-V20 | Falcon 9 CRS-7, June 2015 | F21. The cast end of a strut that holds a helium bottle breaks at 0.2 of its rating (memory). It was an industrial part whose maker advised a factor of 4 [21] → the bottle breaks free → F19, all within 0.9 s [21] | A sound strut never fails below 0.89, so a flaw or defect is needed. The investigation ends with a design error and a bad part both "consistent", as the real one did [21]. |
| FLR-V21 | Falcon 9 AMOS-6, September 2016 | F13, a trigger flaw in propellant loading → pad explosion | Limit on loading conditions prevents it |
| FLR-V22 | Mars Climate Orbiter, September 1999 | F37. Factor of 4.45 in small thruster impulses | Residuals visible before arrival |
| FLR-V23 | Ariane 501, June 1996 | F36, shared by both units | FLR-M7 names the shared software before launch |
| FLR-V24 | STS-51F, July 1985 | F35. Two temperature sensors fail, a healthy engine is cut off | Orbit still reached; inhibiting the limit saves the next engine |

Seven people died aboard Challenger: Francis Scobee, Michael Smith, Judith Resnik, Ellison Onizuka, Ronald McNair, Gregory Jarvis and Christa McAuliffe. Seven died aboard Columbia: Rick Husband, William McCool, Michael Anderson, David Brown, Kalpana Chawla, Laurel Clark and Ilan Ramon. The fixtures exist to test that causes are traced honestly. They are never offered as missions, and the game doesn't stage or score them.

**Other targets.** FLR-V25: Shuttle main engine record. The class table predicts 0.29 shutdowns in 405 engine flights, and one happened (memory), so the test needs the ground-test history in [9]. FLR-V26: debris flux against ORDEM [10] at five altitudes, within a factor of 2. FLR-V27: craters on returned Station covers against the model [11], factor of 2. FLR-V28: Station parts replaced in orbit against the class table [12], factor of 2.

## 9. What is uncertain or speculative

- **Unread sources.** Check the shield coefficients, the Grün constants, the explosive yields, the damage pressures and the launch records first.
- **The class table is Tuned.** Only its electronics and early-failure rows are tied to data. Life-support lives decide long missions and should be replaced with Station experience.
- **Debris flux** is a scaling from object counts. The 1 mm to 1 cm range causes most penetrations and is the least known in reality too.
- **Methane yield** is not settled. Published test programs should set it.
- **Growth.** The exponent $s$ is poorly fixed, and the experience rule rests on two fitted points.
- **Speculative:** lives and faults of fusion drives, starship dust shields and large superconducting magnets (F66 to F68), and any failure statistics for settlements.

## 10. Questions for other teams

- **FLR-Q1 (foundations, section 8).** Design flaws need a row in the chance table: "Design, fixed when a design revision is frozen, from the campaign seed and the revision". This matches PRE-Q2.
- **FLR-Q2 (foundations, section 4.2).** "New failure" on the warp-down list should read "newly detected failure". Otherwise warp reveals hidden faults.
- **FLR-Q3 (02).** Answer to PRP-Q5: yes, send per-start exposures in the same form as the hazard. Please add the time from first sign to burst for each engine fault.
- **FLR-Q4 (foundations, 03).** Agreed with STR-Q7: workmanship multiplies the as-built draw, and LOAD carries an identifier per fitting so that a fault names the part. The packet list in the foundations should say so.
- **FLR-Q5 (07).** Answer to CRW-Q5: yes to condensed water (F45), carbon monoxide and trace index (F49, F51). Do the lives in the class table suit your spares example?
- **FLR-Q6 (08).** Answer to SWX-Q5: yes, a log-normal limit fits. Upsets should use the daily cells of FLR-M3.
- **FLR-Q7 (15).** Answer to PRE-Q5: use the cause and symptom columns of section 7 as parents and evidence. Is a machine-readable version needed now?
- **FLR-Q8 (05).** Please expose declared unit and range on every data interface, including those scripts use.
- **FLR-Q9 (06).** Can heat to neighbors use the same view shares as your thermal network?
- **FLR-Q10 (11, 12).** Rows F62 to F68 are placeholders. Please supply limits.
- **FLR-Q11 (executive producer).** Is a 45% loss rate on the first all-new rocket right for the campaign, given an uncrewed prototype and a cheap restart?

## 11. Sources

**Read.**

- [1] Seradata, [*Maiden flights are becoming more reliable*](https://www.seradata.com/maiden-flights-are-becoming-more-reliable-2/), no date shown. Failures by flight number for brand-new launch vehicles since 1990.
- [7] *Report of the Presidential Commission on the Space Shuttle Challenger Accident*, 1986, [volume 1, chapter 6](https://www.nasa.gov/history/rogersrep/v1ch6.htm). Joint temperatures, damaged flights and seal tests.
- [21] NASA Independent Review Team, [*SpaceX CRS-7 Accident Investigation Report, Public Summary*](https://www.nasa.gov/wp-content/uploads/2018/03/public_summary_nasa_irt_spacex_crs-7_final.pdf), March 12, 2018. Cause, sequence and timing.

**Seen in search results but not read.** Values attributed to these are marked unconfirmed or memory. "Returned by a search" means that the result showed no title, so confirm it before citing.

- [2] Returned by a search for Gayle and Bransford's 1965 NASA report on the size and duration of fireballs: [NTRS 19650022652](https://ntrs.nasa.gov/citations/19650022652).
- [3] NASA Johnson Space Center, *Handbook for Designing MMOD Protection*, JSC-64399, 2009. [NTRS 20090010053](https://ntrs.nasa.gov/citations/20090010053). The catalog page was opened. The equations are in the full text, which was not.
- [4] The NASA standard breakup model, through [*Investigating the risks of debris-generating ASAT tests in the presence of megaconstellations*](https://arxiv.org/pdf/2111.12196), arXiv.
- [5] Returned by a search for Castet and Saleh's satellite reliability fit: [Reliability Engineering and System Safety 94 (11), 2009, 1718–1728](https://econpapers.repec.org/RePEc:eee:reensy:v:94:y:2009:i:11:p:1718-1728).
- [6] Returned by a search for Liou and Johnson's debris projection: [*Risks in space from orbiting* debris, Science, copy at NASA](https://www.nasa.gov/wp-content/uploads/2026/11/sciencemag-risks-in-space-from-orbiting.pdf?emrc=771ac7) and [NTRS 20080029282](https://ntrs.nasa.gov/citations/20080029282).
- [8] Returned by a search for Dalal, Fowlkes and Hoadley's 1989 seal analysis: [DOI 10.1080/01621459.1989.10478858](https://informahealthcare.com/doi/full/10.1080/01621459.1989.10478858).
- [9] Returned by a search on Shuttle main engine reliability growth: [NTRS 20100022111](https://ntrs.nasa.gov/citations/20100022111) and [NTRS 20110008830](https://ntrs.nasa.gov/api/citations/20110008830/downloads/20110008830.pdf).
- [10] Returned by a search on ORDEM 3.1 flux: [NTRS 20190033490](https://ntrs.nasa.gov/citations/20190033490). ESA, [*Space Environment Report 2025*](https://www.esa.int/Space_Safety/Space_Debris/ESA_Space_Environment_Report_2025).
- [11] NASA Safety and Mission Assurance, [*Project Review: MMOD Impacts Found on a Returned ISS Cover*](https://sma.nasa.gov/news/articles/newsitem/2016/08/01/project-review-mmod-impacts-found-on-a-returned-iss-cover), 2016.
- [12] Returned by a search on Station failure rates and spares: [NTRS 20200002558](https://ntrs.nasa.gov/citations/20200002558) and [NTRS 20210017424](https://ntrs.nasa.gov/citations/20210017424).
- [13] FAA, [*Guide ELV Probability Failure Analysis*](https://www.faa.gov/sites/faa.gov/files/space/legislation_regulation_guidance/Guide-ELV-Probability-Failure-Analysis.pdf).
- [14] Department of Defense, [*MIL-HDBK-189C*](https://www.dote.osd.mil/Portals/97/docs/TEMPGuide/MIL-HDBK-189C.pdf), on Duane and Crow-AMSAA growth.
- [15] Returned by a search for Swisdak's simplified airblast equations: [ADA526744](https://apps.dtic.mil/sti/pdfs/ADA526744.pdf). FAA, [*Explosive Siting Requirements*](https://www.federalregister.gov/documents/2012/09/07/2012-21922/explosive-siting-requirements), 2012, for yields and siting distances.
- [16] *Columbia Accident Investigation Board Report*, volume 1, 2003. [Copy](https://ehss.energy.gov/deprep/archive/documents/0308_caib_report_volume1.pdf).
- [17] *Mars Climate Orbiter* mishap report, 1999. [Copy at the University of Glasgow](https://www.dcs.gla.ac.uk/~johnson/Mars/MCO_report.pdf).
- [18] AMOS-6 findings as reported by [Space.com](https://www.space.com/35198-spacex-rocket-explosion-january-8-launch-date.html), January 2017.
- [19] Launch records and STS-51F, Wikipedia: [Falcon 9](https://en.wikipedia.org/wiki/List_of_Falcon_9_and_Falcon_Heavy_launches), [Soyuz-U](https://en.wikipedia.org/wiki/Soyuz-U), [STS-51-F](https://en.wikipedia.org/wiki/STS-51-F).
- [20] [*Technique for human error-rate prediction*](https://en.wikipedia.org/wiki/Technique_for_human_error-rate_prediction), Wikipedia, on the handbook NUREG/CR-1278.
