# Simulation foundations

This document sets the rules that every other simulation document follows: what we choose to simulate, how faithfully, what happens under time warp, who owns which quantity, and how we decide that a model is right. The physics itself is in documents 01 to 12. The validation plan is in document 13, what the agency knows about each world is in document 14, and prediction and explanation are in document 15.

It says what the game computes. How that runs in software (threads, engine, data layout, networking) belongs to the architecture documents. Where a physical fact forces a software property, it is listed in [section 10](#10-what-the-simulation-needs-from-the-software).

## 1. Principles

1. **Real numbers.** True scale, SI units, real constants. A Saturn V in the game needs the velocity the real one needed.
2. **Model what the player can see, decide on, or die from.** An effect earns its cost if it changes a decision, a display, or an outcome. If it does none of these, we leave it out and write down the error that causes.
3. **One truth at every speed.** Time warp changes how the answer is computed, never what the answer is. The tolerances are in [section 4](#4-time-warp).
4. **Everything fails for a reason, and nothing is rolled in flight.** Each failure traces back to a modeled cause, such as a load, a temperature, wear, a defect or a mistake. Chance enters only when a design is drawn up, when a unit is built, when a person joins the crew, and in the environment ([section 8](#8-chance)). The game never shows a reliability percentage.
5. **Assists change the work, not the universe.** An easier game gives the player an autopilot, a co-pilot or clearer instruments. It does not give them a smaller Earth or a stronger engine. Two campaign rules, navigation errors and hardware surprises, can be switched on or off at any time, and the change applies from that moment to every unit and flight. Switching one off removes a source of error and leaves every equation as it is.
6. **Say what we don't know.** Measured values, engineering correlations, tuned numbers and speculation are labeled as such, in the documents and in the game's own technical displays.

## 2. Fidelity levels

Each effect in documents 01 to 12 is assigned one of four levels.

| Level | Name | What it is | Typical use |
|---|---|---|---|
| F0 | Ledger | Closed-form or rate-times-time bookkeeping. Exact between events. | A colony's oxygen stock over a decade |
| F1 | Reduced | Averaged or low-order equations, or lookup tables built from better models | Orbit decay of a parked satellite, cabin air as one mixed volume |
| F2 | Engineering | Time-stepped equations with lumped parameters and published correlations. This is what a design engineer would use for a first sizing pass. | Rocket flight, tank pressure, heat-shield conduction |
| F3 | Reference | Computational fluid dynamics, finite elements, particle transport, high-degree gravity fields. **Never runs in the game.** It is run offline to build tables for F1 and F2 and to measure their error. | Aerodynamic coefficient tables, radiation dose-depth curves |

Choose the lowest level that keeps the error smaller than what the player can notice or act on. A domain document that picks F2 over F1 has to say what the player gains. One that picks F1 over F2 has to say how large the error is.

### Evidence labels

Every model and number carries one of these labels.

| Label | Meaning |
|---|---|
| Measured | Taken from flight or test data |
| Established | Standard engineering model or correlation, with a published source and a known range of validity |
| Tuned | Chosen by us so that the game behaves well where no good public data exists. The document says what it was tuned against. |
| Speculative | Consistent with known physics, but nobody has shown that it works |

### Technology status

Every piece of technology a player can build also carries a status, and the game shows it to the player.

| Status | Meaning | Examples |
|---|---|---|
| Flown | Has worked in space | Hydrogen–oxygen engines, ion thrusters, oxygen from Martian air (MOXIE) |
| Ground-tested | Has worked at relevant scale on the ground | Solid-core nuclear thermal rockets (NERVA), the KRUSTY fission reactor |
| Studied | Published engineering design built on known physics, with no full-scale test | Megawatt-class nuclear electric propulsion, large rotating habitats |
| Speculative | Needs something nobody has demonstrated | Fusion rockets with net thrust power |

Anything that breaks known physics is out: no faster-than-light travel, no reactionless drives, no gravity without mass or spin.

## 3. Units, time, frames and numbers

**Units.** SI everywhere inside the simulation: meters, kilograms, seconds, kelvin, radians, pascals, watts, sieverts. Displays may convert. Document tables may use km, bar, degrees or days where that is easier to read, always with the unit written out.

**Time.** The independent variable is Barycentric Dynamical Time (TDB), counted from the J2000 epoch, which is the time argument of the JPL planetary ephemerides. UTC, mission elapsed time and local solar time are display conversions. UTC follows NASA's SPICE toolkit: the leap seconds of its file [naif0012](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/lsk/naif0012.tls), none after the last one in the file, and TAI minus UTC held at 9 s before 1972. Real clocks ran differently then, so a date is 11.6 s away from the real instant in January 1951, 7.4 s in May 1961 and 1.4 s in July 1969. No model reads UTC, so this only moves the date that is shown. A test against a flight before 1972 counts time from launch, or converts its UTC with the historical table. The ship's own clock differs from TDB by relativistic effects, which are below 0.01 ms per second for everything slower than 0.004 c and only matter to starships ([document 12](12-advanced-propulsion-and-deep-space.md)).

**Frames.** All inertial axes are parallel to the International Celestial Reference Frame (ICRF).

| Frame | Origin | Used for |
|---|---|---|
| Barycentric | Solar System barycenter | Heliocentric cruise, planet positions |
| Body-centered inertial | Center of the dominant body, axes parallel to ICRF | Orbits, ascent, entry |
| Body-fixed | Same origin, rotating with the body using IAU rotation models | Atmosphere, gravity harmonics, terrain, landing sites |
| Local | A point near the vehicle, moving with it or fixed to the ground | Contact, docking, everything within about 10 km |
| Vehicle | Vehicle structural reference point. +X toward the nose along the main thrust axis, +Z toward the belly or "down" in a normal attitude, +Y completes a right-handed set (starboard) | Forces, moments, mass properties |

Attitude is a unit quaternion, scalar first, that rotates a vector from the vehicle frame to the inertial frame.

**Range.** The simulation is valid from 0 to 1,000 AU from the Sun and up to 0.1 c. At 0.1 c, Newtonian momentum is 0.5% low, so relativistic corrections to momentum and clocks switch on above 0.01 c.

**Precision.** Double precision alone is not enough far from the Sun. At 150 AU (2.24 × 10¹³ m), neighboring double-precision numbers are 3.9 mm apart, which is too coarse for docking or landing contact. Contact and docking therefore always run in the local frame. The requirement is 0.1 mm relative position resolution inside a local scene, anywhere in the valid range.

## 4. Time warp

### 4.1 Regimes

There is one campaign clock, and everything in the campaign shares it. The warp factor is the rate of that clock.

Each vehicle, base or facility is also in one of four regimes, which decide how its state is computed. The regime depends on what is physically happening to the object and on what it has been told to do. It never depends on what the player is looking at, because looking must not change what is true. Selecting a satellite only shows its estimated state. A logged command, such as taking its controls, or a simulated event moves it to a finer regime. When a booster is landing in Live, a probe near Saturn can stay in Coast, and both advance on the same clock at 1×. The player's warp factor can't exceed the limit of the finest regime that any object needs at that moment. The clock can always be paused, which stops every regime together. Below 1× the steps are the same size and simply come less often.

| Regime | Highest warp factor | What runs | Allowed when |
|---|---|---|---|
| **Live** | 1×, and down to ¼× as an aid | Everything at the levels chosen in documents 01 to 12, mostly F2 | Always |
| **Fast** | 2× to 10×, as the hardware allows | The same equations with the same step sizes as Live, run more often per real second | Always. If the machine can't keep up, the warp factor drops. The step size never grows. |
| **Coast** | 10× to 100,000× | Orbits with all perturbations and an adaptive step. Declared attitude modes in place of rigid-body rotation. Orbit-averaged or quasi-steady heat and power. Event-driven consumables. | No contact, thrust acceleration at or below 0.01 m/s², dynamic pressure below 0.01 Pa, a stable declared attitude mode, and no structural transient still settling. For crews: no fire, no spacewalk, no hypoxia, and cabin pressure falling by less than 1% per hour |
| **Campaign** | up to 10,000,000× (one year in about 3 s) | Averaged orbital elements for closed orbits with periods below 6 hours. The Coast integrator for every other orbit and for interplanetary cruise. Ledgers for bases, crews and industry, and for uncrewed craft in routine operation (ORB-M13). | Same as Coast, and no scheduled event inside the next step |

There are three exceptions. A landed or floating vehicle or a docked stack that has settled is frozen to its support and may enter Coast or Campaign. A rover driving a planned route may do so as well, taking its energy and time from a table of its own wheel model ([document 09](09-surface-contact-and-landing.md)). Outside work on a base's standing schedule is also not a reason to leave Campaign. It is charged to the base's ledger as hours, suit use, tool wear and dose ([document 11](11-off-world-industry.md)), and the base returns to Live when a limit is reached. A job that the player commands step by step runs in Live.

### 4.2 Rules

1. **Same answer.** A mission flown at any allowed mix of warp factors ends within the tolerances in section 4.3 of the same mission in Live.
2. **No skipped events.** Every event is found by solving for its time in simulation time, not by checking once per frame. Examples are an apsis, an eclipse edge, a tank running dry, a dose limit, a closest approach, a scheduled burn and a failure. The object changes to a finer regime before the event, with enough lead for the player to act. A failure is the exception. It is found just as exactly, but the clock doesn't slow down ahead of it, because that would give away a hidden flaw.
3. **No free lunch.** Warping never reduces risk, wear, dose, boil-off or crew workload. Hazards accumulate over simulation time and use, not over frames.
4. **Conserved handoffs.** A regime change conserves mass, linear and angular momentum, stored energy, heat and consumables. What a coarser regime doesn't track, such as slosh or bending, must have decayed first, or its remaining momentum and energy are moved into the rigid body and the propellant's heat. On the way back it restarts at rest.
5. **Repeatable chance.** The order of play, the frame rate and the warp factor cannot change a random draw. [Section 8](#8-chance) says how draws are made.
6. **Warp stops for danger.** The default warp-down list is: predicted impact or atmosphere entry, sphere-of-influence change, closest approach to a target, maneuver, consumable below the player's reserve, cabin limit, or a component limit that the agency knows about, within one warp step, solar particle event onset, newly detected failure, loss of attitude control, a warning that the world is not as the agency believed ([document 14](14-world-knowledge.md)), communications window for a time-critical command. Atmosphere entry warns 15 minutes ahead by default, because a capsule returning from the Moon reaches peak heating about two minutes after it first touches the air. A failure that nobody has detected doesn't stop the warp, since that would reveal it. The player can add to the list. Predicted impact, solar particle event onset and newly detected failures cannot be turned off for crewed vehicles.

### 4.3 Warp tolerances

These compare a warped run with the same run in Live, or with the finest regime that can practically be run for that long.

| Quantity | Coast | Campaign |
|---|---|---|
| Position on a closed orbit | 10 m after 1 day | Semi-major axis within 1% of the real decay or 100 m, whichever is larger, node within 0.1° after 30 days. Position along the orbit is not guaranteed; see below. |
| Position in interplanetary cruise | 1 km after 1 year | 10 km after 1 year |
| Propellant, gas and water stocks | 0.1% of the amount used | 1% of the amount used |
| Battery state of charge | 2 percentage points | Not tracked. Minimum depth per orbit is checked against the limit. |
| Component temperature | 5 K on the hot and cold extremes | Same extremes, no history |
| Radiation dose | 1% | 1%, with solar particle events still resolved in time. Low Earth orbit reaches 1% only for stays of 60 days or more, so a crewed vehicle on a shorter stay takes its dose from Coast. |
| Failures | Same failures in the same order, times within 1% of the exposure | Same failures, and equal fleet statistics to within sampling error |

In Campaign the exact position along a low orbit is lost, as it would be in reality: density forecasts are not good enough to predict it weeks ahead. A vehicle that needs its phase, for a rendezvous or a deorbit target, is moved to Coast before the first phasing maneuver, and its position is then fixed for good. Vehicles under station-keeping stay inside their control box, and the propellant for that is charged to the ledger.

### 4.4 Delegated flights

An agency with a mature fleet flies dozens of routine missions a year that nobody watches. These would hold the campaign clock at 1× to 10× during every ascent and landing, so they are computed off the clock.

1. **Flight job.** When a delegated flight is committed, its powered and atmospheric phases run as a separate job from a snapshot of the campaign, with the same equations, step sizes and random draws as Live. The result is a timeline of positions, consumables, wear and events, which the campaign plays back as its clock passes those times. Because the design's hidden offset, the hardware truth of each unit and the environment are all fixed by the campaign seed, the outcome is the one the player would have seen by watching. A job must finish before the clock reaches its launch time. If it can't, the clock waits. A booster recovery flight costs roughly 10 seconds of one processor core ([worked budget](missions/booster-recovery.md)).
2. **Certified table.** At the fastest warp factors there isn't time for a job per flight. When a vehicle and flight profile are certified, a few hundred jobs with spread-out payloads, winds, temperatures and component conditions are run in the background and reduced to a table of propellant margin, wear, peak and accumulated loads, the reading that each commit gate checks, the value at each call, and the worst value of whatever a caution or an alert in the flight's own procedure checks. Campaign advances each flight from the table. **The table never decides a failure.** A craft that ends its flight in orbit is placed in the orbit of its flight plan at the planned time, with full batteries less what the table says was used. The table adds the flight's use and loads to that unit's own running totals, and whether a hidden limit is reached follows from those totals ([section 8](#8-chance)). The table is read at the flight's own payload, forecast conditions and component condition. It must reproduce the mean of its jobs within 1% and each single job within 5%, and it is rebuilt when the vehicle or profile changes. Some flights run as a full job instead:
   - one that would bring any total within 10% of a limit, or that lies outside the range of the jobs
   - one whose table figures, moved 5% toward the limit, would cross the limit of a commit gate or a caution, or set off an alert in the flight's own procedure
   - one whose path and time meet an event of the environment that can hit a vehicle, such as lightning, a debris or meteoroid strike or a solar storm. Those events follow from the seed, so they can be looked up at the commit.
   - the first firing or flight of a new unit
   - one whose data would narrow any prediction band by more than 1% of its width
   - one that the player has chosen to fly or supervise, or whose figures are read by the watch rules in force at the commit
   - one whose procedure has a hold point, where the clock stops for the player's answer

   The choice is made when the flight is committed, from these rules alone. If a table isn't finished by then, the clock waits for it, so the speed of the computer never decides between a table and a job. A flight from a table moves to its full job, starting from the scaled figures of rule 4, when it is about to meet a vehicle that the player is flying, when the player changes one of its standing rules, or when a change to the watch rules makes them read its figures.
3. **Alerts.** A job knows how the flight ends before the campaign clock gets there, and that must never show. Whether to stop the clock for a job is decided only from what the vehicle's own instruments show in the timeline: a caution, a no-go at a commit gate, or a trace outside the band that holds the whole trace on 99% of healthy flights. The test is the same for flights that end well and flights that don't, so a stop never gives away the outcome, and about 1 healthy flight in 100 stops the clock for nothing. A failure with no warning sign stops the clock when it happens. For an uncrewed vehicle, each of these moments is when the signal reaches the console that commands it.
4. **Looking and taking over.** The player can open any delegated flight at any moment. For a flight that was advanced from a table, the full job is then run from the launch snapshot so that there is something to see. Its propellant, reactant, battery charge, wear and load readings are scaled by one factor each, constant over the flight and at most 5% from 1, so that they end at the table's totals. The player therefore reads the campaign's own figures, and looking changes nothing. A table flight is checked only on its totals and gate readings, as a real agency checks a routine flight. About 1 healthy flight in 100 has a trace that leaves its band, and the player may be the first to see that when opening the recording. The game then marks the trace wherever it is drawn. Nothing is stored, no alert is raised and the clock doesn't stop, because a campaign may not depend on what the player looked at. Taking over is a command. The flight goes on in Live from exactly what was on the screen: position, speed and temperatures from the job, and propellant, wear and loads as displayed. Its totals at the end can differ from the table's by up to 5%, because it was then really flown. On an uncrewed vehicle the signal delay limits what the player can do ([document 05](05-attitude-guidance-navigation-communication.md) gives the limits by round trip). Flights outside the certified payload, wind or temperature range can't be delegated by table.
5. **What an unopened flight shows.** A delegated flight that nobody has opened shows the same things whichever way it was computed. During a phase that a job or a table computes, that is its flight plan, with the planned figures marked as planned and each commit gate and call at its planned time. Between phases it shows the agency's estimate, like every craft. It is listed as on plan throughout, and a distant vehicle without a crew also shows the age of its last report. Its measured figures appear when the end of the flight is reported to the agency, or at once if an alert stops the clock. Opening it shows the readings themselves, with the table's value at each gate and call, so that the screen and the report agree.

The game design decides what earns certification: a flight certifies its procedure when the procedure reached its stated end, no commit gate was passed on an override, and nothing that a limit depends on was worse than the bad edge of its band. Better than predicted is fine. A limit is any commit-gate limit or any limit on the vehicle's margin sheet. For a flight to run unattended, the simulation also needs the bad edge itself to clear every limit in that flight's conditions. The statistics are in [document 15](15-prediction-and-explanation.md).

## 5. Step sizes

Live needs these rates or better. They are upper limits on step size, taken from the fastest thing each model resolves. The architecture may run faster or group models differently.

| Model group | Longest step | Set by |
|---|---|---|
| Contact, docking, landing gear, and the rigid-body motion of any vehicle in contact | 1 ms | Contact stiffness of landing gear and docking hardware |
| Rigid-body motion, engine thrust, control loops, bending modes | 10 ms | Bending modes are kept up to 10 Hz, which gives 10 samples per cycle |
| Engine ignition and shutdown, thruster pulses | exact | Solved as events inside the step. At a fixed throttle, lighting a booster's landing engine one 10 ms step late means touching down at about 6 m/s. |
| Slosh, tank pressure, propellant feed | 20 ms | Slosh below 1 Hz, valve response around 50 ms |
| Aerodynamic heating and heat-shield conduction | 50 ms | Implicit in depth, follows the entry pulse |
| Component temperatures, power buses, cabin air | 1 s | Fastest player-visible time constants are tens of seconds. Bus faults are events. |
| Life-support machinery, crew state | 10 s | Slow processes |
| Crew g-load and oxygen supply to the brain | 0.1 s | Only above 1.5 g or while cabin pressure is falling. Consciousness can be lost in 5 to 10 s. |
| Radiation dose, space weather, surface weather | 60 s | Solar particle event onset takes minutes |
| Planet and moon positions | Interpolated, exact to 1 m | |

Pogo, the 5 to 30 Hz coupling between structure and propellant feed, is too fast for the bending model. Document 03 evaluates it as a stability margin, not as motion in time.

At least four vehicles must be able to run in Live at the same time. That is the case of two side boosters returning while the core and upper stage are still under power. Fairing halves and debris fly as simpler point-mass bodies and don't count.

## 6. Ownership

One document owns each quantity. The others read it.

| Quantity | Owner | Main readers |
|---|---|---|
| Position, velocity, gravity including the Sun's relativistic term, Sun direction, eclipse, encounter prediction | 01 | all |
| Thrust, mass flow, engine walls, exhaust plume, tank state, propellant loading and transfer, the reactor core of a nuclear thermal rocket | 02 | 01, 03, 04, 05, 06, 09 |
| Mass, center of mass, inertia, loads, margins, bending and slosh modes, pogo margin, launch acoustics, shield map | 03 | 05, 08, 10 |
| All neutral atmospheres from the ground to the exobase, wind, dust, launch weather, sea state, aerodynamic forces, surface heating, heat-shield response, entry radio blackout | 04 | 01, 03, 05, 06 |
| Attitude, control torques, guidance, navigation estimates, communications links | 05 | all |
| Component temperatures, radiators, sunlight and planet heating, boil-off heat, ground temperature, electric power including fission, the decay-heat equation for every reactor | 06 | 02, 03, 07, 10 |
| Cabin air, water, food, crew health and performance, spacesuits, response to dose and gravity | 07 | 10 |
| Solar activity indices, solar wind, magnetic fields, heliosphere, radiation environment, shielding, dose delivered to crew and parts | 08 | 04, 05, 07, 10 |
| Terrain and soil properties, landing gear, docking contact, plume effects on the ground, wheels | 09 | 03, 10 |
| Component health, failure thresholds and propagation, meteoroid and debris impact, diagnosis | 10 | all |
| Resource extraction, off-world manufacturing, orbital construction, settlement-scale ledgers | 11 | 06, 07 |
| Fusion and other speculative propulsion, sails, momentum and clock corrections above 0.01 c, precursor interstellar flight | 12 | 01, 06, 08 |
| Validation cases, reconstructed missions, order in which models are needed | 13 | all |
| The agency's estimate of each world, and how missions improve it; true ore grades | 14 | 01, 04, 05, 08, 09 |
| The agency's estimate of its own hardware, predicted traces and bands, event log, cause chains | 15 | 05, 10 |

### What passes between them

These names are used in every document. Units are SI.

| Packet | Owner | Contents |
|---|---|---|
| **ENV** | 01, 04, 06, 08 | position and velocity, latitude, longitude, altitude, gravity vector and gradient; air density, temperature, pressure, sound speed, wind, composition, water vapor, dust optical depth and fall rate, cloud state, surface electric field, sea state; radio loss from entry plasma per antenna; Sun direction, solar flux, solar zenith angle and hour angle, eclipse fraction averaged over the step, ground temperature; magnetic field, solar and geomagnetic activity indices, solar wind velocity, density and temperature, local radiation environment with proton intensity above 10 and 30 MeV, flare X-ray flux, scintillation index for a path and frequency |
| **MASS** | 03 | mass, center of mass, inertia tensor, their rates, propellant positions, slosh and bending mode parameters, and the shield map: mass per area in 48 directions around each dose point, with hydrogen-rich material counted separately |
| **FORCE** | each source | force, moment and point of application, one set per source: engines, aerodynamics, thrusters, contact, solar pressure. Aerodynamics also gives normal force and its slope with angle for 24 body segments, and pressure on each external panel. In Campaign it gives drag area over mass for each attitude mode, and density as a function to be called. |
| **PLUME** | 02 | per engine: nozzle position and direction, thrust, mass flow, exit pressure, exit Mach number, exit temperature, exit radius, ratio of specific heats, gas constant, propellant class, exhaust composition and soot fraction, radius at which the flow has separated inside the nozzle, tail-off after shutdown |
| **HEAT** | each source | heat flow into named thermal nodes, in W or W/m² with area. Document 06 adds the mass of frost on each outer node. |
| **POWER** | 06 | supply and demand per bus, state of charge, priority of each load |
| **FLUID** | 02, 07 | mass, temperature and pressure of each tank and cabin volume, and flows between them |
| **DOSE** | 08 | absorbed dose and dose equivalent per crew member at four body depths, dose per electronics group, solar-cell damage fluence, each by radiation source, as rates and totals |
| **LOAD** | 03 | per structural station and per named fitting: acceleration, axial force (positive in compression), bending moment, pressure, temperature, margin against the limit; seat acceleration; largest safe product of dynamic pressure and angle of attack |
| **GROUND** | 09 | terrain height and normal, slope, highest elevation per 1° tile and per body, surface class, soil class and parameters, rock hazard, contact state, whether the vehicle is frozen to its support, optical depth of raised dust along a line of sight, dust carried in per airlock cycle |
| **CREW** | 07 | per person: performance factor by task type, incapacitation, suit state and mobility factor, alarms |
| **STOCK** | 11 | per site: solids, spare parts, labor hours, production rates, the limiting resource, time to the next event |
| **HEALTH** | 10 | per component: condition from 0 to 1, active faults, and the parameter changes those faults cause. It exists twice: the true copy goes to the models, and the diagnosed copy goes to displays, scripts and documents 05 and 15. |
| **BELIEF** | 14, 15 | mean and covariance of what the agency believes about each design, each serial number and each world |
| **PREDICT** | 15 | per instrument channel: predicted value, band and event windows for each flight phase |
| **NAV** | 05 | estimated position, velocity and attitude, their covariance, time of the last fix, status of each sensor |
| **LINK** | 05 | per link: data rate, margin, light time, next contact window, data waiting to be sent |
| **COMMAND** | 05 | requested attitude, throttle, valve and switch states, from the pilot, a script or an autopilot |

Every value declares its unit and its valid number range, and so does every value that a player script reads or writes.

Order inside one Live step: read COMMAND, update ENV, compute MASS, compute every FORCE, HEAT and LOAD from the same state, apply HEALTH changes, integrate, then resolve events. Loops that are stiff across owners, such as tank pressure with boil-off, are solved together by the owner of the faster half.

## 7. Truth and knowledge

The simulation computes the true state. The crew, ground controllers and flight computers only know what sensors, tracking and telemetry tell them. Displays show estimates with an uncertainty, and scripts read estimates, not truth. [Document 05](05-attitude-guidance-navigation-communication.md) owns the error models. Switching navigation errors off is a campaign rule that makes the estimate equal the truth. The path still differs from the plan, because of burn errors and because the agency's model of a world is not the world.

The same split applies to failures. A sensor can be wrong, and a component can be close to failing while its gauge looks normal.

It applies to the worlds as well. The agency has an estimate, with an uncertainty, of each destination's gravity, atmosphere, terrain, soil and radiation. Planning tools and the training simulator use that estimate. The vehicle meets the truth. A flyby, orbiter, probe or lander measures particular quantities with particular instruments, and the estimate moves toward the truth as the data comes in. [Document 14](14-world-knowledge.md) gives the starting estimates and how each kind of mission improves them.

**Predictions.** Every quantity an instrument shows also has a predicted value and an uncertainty band, computed before the flight from what the agency believes about its hardware and the destination, and updated during the flight. The band drawn on an instrument is the one that holds the whole trace, on every displayed quantity, on 99% of healthy flights. Certification, unattended flight and alerts all read that same band, so there is one edge to watch. The narrower band that holds the true value on 90% of flights at any one moment is used to test the predictions, and a display may shade it inside the other without an edge. More than half of healthy flights leave the narrow band briefly at some point. [Document 15](15-prediction-and-explanation.md) owns prediction, bands, the event log and the chain of causes behind each failure.

**Rehearsals.** The training simulator runs on a copy of the campaign state and never changes the original. Two things in the copy are deliberately different. It uses the agency's beliefs in place of the truth, both for the destination and for the vehicle's design offset, unit differences and hidden limits, which are drawn from what the agency believes about them. And it uses a different random seed. Without that, a rehearsal would reveal the real failures and the real weather in advance.

**After-flight analysis.** Finding the causes of a failure, and the last moment at which it could have been avoided, needs a second kind of copy that runs on the truth with the same seed. It may show the player only a time, an action and causes that the investigation has already uncovered.

## 8. Chance

Given how a unit was built and what the environment did, the outcome of a flight follows from what the vehicle went through. There is no dice roll during a flight.

| Source | When it is fixed | Examples |
|---|---|---|
| Design | From the campaign seed, as a smooth function of the design's own parameters, so neither copying a design nor changing it slightly can redraw it | The gap between calculated and real performance that every unit of a type shares |
| Hardware | When the unit is built, per serial number | True strength, true thrust and specific impulse, dry-mass error, hidden flaws, the amount of accumulated wear or damage at which each mechanism gives way |
| People | When a crew member joins, per person | Tolerance to g, radiation and motion sickness, the accumulated exposure at which a medical event occurs, and tremor and reaction time, which apply only when the crew acts on its own and never filter the player's own input |
| Environment | From the campaign seed, as a function of place and time | Weather, solar flares, meteoroid arrivals, the individual particle that upsets a computer |

Every draw comes from a counter-based generator keyed by campaign seed, process, and the serial number, the person, or the place and simulation-time interval. A design's offset is not a fresh draw per design. The seed fixes one smooth function of the design's own numbers for each family of designs, so a small change moves the offset only a little ([PRE-M1](15-prediction-and-explanation.md#pre-m1-three-kinds-of-offset)).

A mechanism that looks random in statistics, such as a valve that sticks once in a thousand cycles, is handled by a **threshold fixed at build**. The unit is given a hidden limit drawn from the right distribution. Use, load and time add up an exposure, and the fault happens when the exposure reaches the limit. Over a fleet this reproduces the published failure statistics exactly. For one unit it is certain and repeatable, warp can't change it, and inspection or testing can discover it. [Document 10](10-failures-and-reliability.md) owns the method.

Rewinding a flight doesn't redraw anything, so the same choices give the same result. A replay from the last good moment is different. It is a rehearsal in the simulator, so it runs on what the agency believes, with the causes that the flight revealed set to their true values ([PRE-M12](15-prediction-and-explanation.md#pre-m12-the-last-good-moment)).

## 9. How we know it is right

Each domain document lists validation cases with an identifier such as `ORB-V3`. There are three kinds.

| Kind | Question | Default tolerance |
|---|---|---|
| Analytic | Does the code solve the equations? Closed-form solutions, conservation laws, convergence under smaller steps | 10⁻⁶ relative, or the integrator's design tolerance |
| Component | Does one model match published test or flight data? | 5% for performance, 10% for loads and temperatures, 20% for peak heating. A domain document may set its own with a reason. |
| Mission | Does a whole reconstructed flight come out right, with only that vehicle's published data as input? | Event times within 2%, velocities within 1%, propellant remaining within 2% of the load |

A case is **checked** when a script in [`checks/`](checks/) reproduces it today with the simplified equations in the documents. It is a **target** when it needs the real implementation. It is a **fit** when an input or a tolerance was chosen after seeing the answer, and a fit is never counted as a pass. The scripts are evidence for the design, not game code, and nothing in the game should import them.

A model that misses its tolerance is either fixed or documented with its true error. The tolerance is not widened to make the test pass.

Some quantities need their own default:

| Quantity | Tolerance |
|---|---|
| Absolute temperature | 10 K. The 10% default applies to temperature differences. |
| Upper-atmosphere density | 30%, because measured densities scatter by that much |
| Burn duration read from a webcast | 10% |
| Planetary flyby on the JPL ephemeris | 1 hour and 0.1% of the flyby distance |
| A path that amplifies small starting errors, such as a lunar transfer | Scored by the size of the correction burn that would remove the miss, 5 m/s or less |

### Reference missions

The domain documents share these where they can, so that one reconstructed flight tests many models. A reconstruction may use the measured performance of the actual engines and the measured weather of the launch day, because the question is whether the equations are right. It has to say so.

| Mission | Tests |
|---|---|
| Apollo 11 and the Saturn V | Ascent, translunar injection, lunar orbit insertion, powered descent, lunar-return entry |
| Falcon 9 booster recovery | Reuse, engine relight, propulsive landing |
| Space Shuttle | Winged entry, reaction control, reusable heat shield |
| International Space Station | Orbit decay, life support, power, thermal control, control moment gyros |
| Mars Science Laboratory and Perseverance | Mars entry, parachute, powered descent |
| Stardust and Apollo 4 | High-speed entry heating |
| Artemis I | Distant retrograde orbit, skip entry |
| Dawn and Deep Space 1 | Electric propulsion |
| NERVA NRX and XE′ ground tests, KRUSTY | Nuclear thermal propulsion, fission power |
| Mercury-Redstone 3 | Suborbital crewed flight from cold panel to splashdown, the subject of the first playable slice |
| Pioneer 10 and 11 | An escape trajectory by way of Jupiter on early hardware |
| Voyager 1 and 2, New Horizons, Parker Solar Probe | Gravity assists, deep-space cruise, solar wind, heliosphere |

## 10. What the simulation needs from the software

These are requirements on the architecture, with the physical reason for each.

1. Contact and docking run in a local frame with 0.1 mm resolution at any distance up to 1,000 AU ([section 3](#3-units-time-frames-and-numbers)).
2. Simulation time resolves 1 µs over at least 200 years. A single double-precision count of seconds is only just short of that, at 0.95 µs spacing after 200 years, so time needs a split or integer representation. The architecture plans a 64-bit count of 100 ns ticks from J2000 TDB, which meets this.
3. Regime is set per object, and objects in different regimes advance to the same simulation time.
4. Step sizes stay at or below those in [section 5](#5-step-sizes) whatever the frame rate.
5. Runs repeat exactly from the same seed and inputs. The physics needs this on one build and platform. The architecture plans to go further and repeat bit for bit across platforms, so models use only basic arithmetic, square roots and one shared portable math library, and no sum may depend on thread order.
6. The simulation runs without rendering, faster than real time, so that validation missions and player scripts can be tested automatically.
7. Every quantity in the packet table can be recorded over time, because failure investigation, player telemetry and validation all read the same record.
8. A campaign can be saved in any regime and restored to the same state.
9. Every failure, limit crossing, command and regime change is written to an event log with links to the events that caused it. The log holds the truth. The player sees an event only once an instrument or a person has detected it, which includes the crossing of the heliopause.
10. A campaign state can be copied and the copy run independently, with its own seed and its own version of the world, for rehearsals ([section 7](#7-truth-and-knowledge)) and for delegated flight jobs ([section 4.4](#44-delegated-flights)). Several copies can run at once in the background.

## 11. Layout of a domain document

Each domain document has the same sections: what it covers and what the player notices, fidelity decisions with the error each one leaves, the models with parameters and sources, behavior under time warp, inputs and outputs using the packet names above, computing cost (state size per object and rough floating-point operations per step), limits that feed the failure model, validation cases, what is uncertain or speculative, questions for other teams, and sources.

Constants shared by more than one document are in [reference/constants.md](reference/constants.md). A domain document doesn't restate them with different digits.
