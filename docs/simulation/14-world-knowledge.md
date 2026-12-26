# World knowledge

This document defines what the player's agency believes about each world, and how missions improve that belief. The simulated Solar System uses today's best data. The agency starts on 1 January 1951 with what was published then, error bars included, and its planning tools and rehearsals use only that. Flights meet the truth ([foundations, section 7](00-foundations.md#7-truth-and-knowledge)). Identifiers start with WLD.

**Main decisions**

| Decision | Reason |
|---|---|
| Every published value is kept with two explanations side by side: "the value and its error are right" and "the method was wrong". New data shifts the weight between them. | Published errors were too small. Of 20 values published before 1951 that we did not use for tuning, 9 held today's value inside their own 90% range. With the second explanation added, 17 do. |
| Each kind of instrument has a small hidden bias at each world, fixed for the campaign. | A second flight with the same instrument teaches little. A different instrument teaches a lot. |
| The agency learns how much a world changes from day to day, as well as its average. | One visit gives the average air, not the air on landing day. When we set the daily change by hand and too low, only 53% of flights stayed inside a band meant to hold 90%. |
| A quantity nobody has measured is shown as "no data", never as zero. | Nobody in 1951 had grounds to say that space near Earth was free of radiation. |
| Every danger that comes from a world has a named early sign, and a test checks that the sign comes well before the harm. | The game may let the player be wrong. It may not ambush the player. |
| An escape probe's crossing year is shown as the range that holds the truth 99 times in 100. | Its width is 63 years once the solar wind has been measured near Earth, 22 once a probe has crossed the termination shock, and 5.5 one year before the crossing. |

**Most important result.** A 1951 agency plans a Mars lander for air at 85 millibars. Its plan opens the parachute 41 km up, touches down at 8 m/s, and accepts entries as steep as 39° below the horizon. In the real air, at 6 millibars, the same lander reaches parachute speed 7 km up and hits the ground at 23 m/s. Any entry steeper than 15.4° arrives too low for the parachute to work. One flyby that sends its radio beam through the Martian air moves the plan onto the truth.

All numbers marked as ours come from [checks/check_14_world_knowledge.py](checks/check_14_world_knowledge.py).

## 1. What this covers and what the player notices

1. **The plan has honest edges.** A landing marker is a region, an entry corridor has blurred sides, and both shrink when data comes back.
2. **Robots go first for a reason.** The training simulator flies in the believed world. If the belief is wrong, a perfect rehearsal can still end in a lost vehicle.
3. **The kind of mission matters more than the number.** The first flyby changes the plan. The third identical flyby hardly moves it.
4. **Strange readings deserve attention.** A counter that falls silent, or a spacecraft that drifts from its predicted path, is how the player finds something nobody expected.

This document owns the agency's estimates of worlds, the effect of instruments on them, the true ore grades that [document 11](11-off-world-industry.md) digs, the agency's estimate of the heliotail factor of document 08, and the register of world dangers. The rest of the truth belongs elsewhere: gravity and planet positions to [01](01-orbital-mechanics.md), atmospheres and dust to [04](04-aerodynamics-atmospheres-entry.md), tracking noise to [05](05-attitude-guidance-navigation-communication.md), radiation and plasma to [08](08-space-weather-and-radiation.md), terrain and soil to [09](09-surface-contact-and-landing.md). True sizes, rotation rates, mass parameters and oblateness are the values in [reference/constants.md](reference/constants.md); an oblateness $J_2$ is always used with the reference radius listed beside it there. Beliefs about hardware and the drawing of bands belong to [15](15-prediction-and-explanation.md).

**Campaign rules.** Neither campaign rule makes a world known. With navigation errors off, the vehicle's estimated state equals its true state, but plans are still made in the believed world. With hardware surprises off, an instrument has no hidden flaw and no unit-to-unit spread. The noise and class bias of WLD-M6 stay, because they describe the method of measurement at that world.

**Left out.** Rival scientists and disputes about interpretation, errors in the laws of physics, places outside the Solar System, and anything no plan or display uses, such as interior structure or surface age.

## 2. Fidelity decisions

| Effect | Level | Label | Error it leaves |
|---|---|---|---|
| Single numbers: a mixture of normal distributions with instrument biases, updated exactly | F1 | Established method, Tuned weights | None beyond rounding when a reading is linear in the stored number. Agrees with a numerical solution to about 10⁻⁵. |
| How wrong published values are (weight 0.7, factor 7) | F0 | Fit to 18 published values, then tested on 20 others | Fails for Pluto's mass, which was wrong by a factor of about 400 |
| Air: logarithm of density at 28 heights with a full covariance | F1 | Established method, Tuned start | Features thinner than the height step (5 km at Mars) are not learned |
| Day-to-day change, learned from repeated soundings | F1 | Established method, Tuned start | Bands are too wide after only one or two visits: 98 to 99% of flights stayed inside a 90% band |
| Gravity: error per harmonic degree, not per coefficient | F1 | Established signal model, simplified noise | The degree at which signal equals noise is 24 to 42% below the degree of five published models ([WLD-M6](#wld-m6-instruments-and-what-they-teach)) |
| Map error between measured points, from a slope power law | F1 | Established | 0.5% against a simulated surface. Cliffs depart from the law. |
| Instrument noise and bias | F0 table | Measured where cited, otherwise Tuned | Given with each row of WLD-M6 |

## 3. Models

### WLD-M1 The estimate and where it starts

**The record.** Each quantity at each world has a status and an estimate. The status is *no data*, *published* or *measured*. The estimate is a mixture of up to four components. Component $i$ stands for one explanation and has a weight $w_i$ (the weights add up to 1), a mean vector $\mathbf m_i$ and a covariance matrix $P_i$. The vector is

$$\mathbf x=(q,\;b_1,\;\dots,\;b_K)$$

where $q$ is the stored number and $b_k$ is the hidden bias of instrument class $k$ at this world, in the same units as $q$. $K$ is the number of classes that can read the quantity, at most five, or six for the heliosphere, which has only two components. The true $b_k$ is a normal draw with spread $\beta_k$ (from WLD-M6), keyed by campaign seed, world, quantity and class, so it is an environment draw in the sense of the [foundations](00-foundations.md#8-chance). Each component starts with $\mathbf m_i=(m,0,\dots,0)$ and a diagonal $P_i$ holding $s^2,\beta_1^2,\dots,\beta_K^2$.

Quantities that are positive and uncertain by more than a few percent are stored as natural logarithms, fractions between 0 and 1 as $\ln[q/(1-q)]$, and signed or well-known quantities as they are. A spread of 0.10 in the logarithm is about 10%.

| Quantity | Form | Stored as |
|---|---|---|
| Distance scale of the Solar System | One number, shared by all worlds | Relative error $f$ of the astronomical unit |
| Planet position | Three numbers per planet: along the orbit, radial, across | km |
| Mass parameter $GM$ | One number | Logarithm |
| Gravity harmonics | One relative error per degree $n$ (WLD-M6) | Ratio to the expected size |
| Radius and shape | Mean radius and flattening | km, plain number |
| Rotation | Spin rate, negative when retrograde; pole direction | Turns per day, degrees |
| Surface pressure, density and temperature against height | Field over height, 28 points (WLD-M4) | Logarithm of density |
| Composition | One number per main gas | $\ln[q/(1-q)]$ |
| Surface temperature | Day and night value | Logarithm |
| Wind | Mean and spread in three layers: below 10 km, 10 to 40 km, above | m/s |
| Dust in the air | Optical depth, clear and in a storm | Logarithm |
| Terrain height and roughness | Field: map spacing, height error and position error per 1° tile (WLD-M7) | m |
| Soil strength | $k_\phi$ of [SRF-M2](09-surface-contact-and-landing.md#srf-m2-soil), friction angle, cohesion, per terrain unit | Logarithm, degrees, logarithm |
| Ore grade | Field over 100 m cells, correlation length 100 m (WLD-M7) | Logarithm |
| Radiation belts | Dose rate behind 1 g/cm² at the shells or distances listed in document 08 | Logarithm |
| Magnetic field | Dipole strength, tilt | Logarithm, degrees |
| Interplanetary medium | Speed and density of the solar wind; meteoroid flux as a factor on document 10's model | Logarithms |
| Heliosphere | Mean distance $R_n$ of the heliopause toward the nose, the side facing the incoming interstellar gas; direction of the nose; tail factor $T$ of document 08 (SWX-M14) | Logarithm, degrees, logarithm |

Belts, magnetic fields, the solar wind and the heliosphere start as no data. After first contact the agency holds the dose rate at each shell or distance and the dipole strength. The heliosphere has an estimate from 1955 on ([below](#the-edge-of-the-heliosphere)).

**Published values and the two explanations.** A published value $v$ with standard deviation $e$ becomes two components with the same mean. Older papers often give a *probable error*, the range that holds half the cases; multiply it by 1.4826 to get $e$.

| Component | Weight | Spread |
|---|---|---|
| As published | $1-W$ = 0.30 | $e$ |
| Method in doubt | $W$ = 0.70 | $7e$. For a quantity inferred through a chain of assumptions, not measured directly, at least 1.5 in the logarithm |

The 90% range of the pair is $\pm10.3\,e$. The weight and the factor 7 were fitted to 18 published values from 1833 to 1965 (best fit 0.75 and 6.6). The least spread of 1.5, a factor of 4.5, is Tuned and was chosen with the Mars result in view. Two published values of one quantity are combined by multiplying their mixtures, which gives four components.

**What was believed around 1951, against the truth.** The agency's range is the 90% range the game starts from.

| Quantity | Belief around 1951 | Agency's 90% range | Truth | How it was overturned |
|---|---|---|---|---|
| Mars surface pressure | 85 ± 4 mbar, in general use until 1963 [1] | 9.4 to 766 mbar | 5 to 6.5 mbar at zero height, by season | Spectra in 1964 and 1965 gave 17 to 56 mbar [1]. Mariner 4 found 4.5 to 5.0 and 8 to 9 mbar at two places in 1965 [20]. |
| Venus surface temperature | Unknown. Cloud tops near freezing [6]. A 1940 calculation gave about 400 K [7]. | 240 to 634 K | 735 K | Microwaves showed 560 to 620 K in 1956 [6]. Mariner 2 showed in 1962 that the heat came from the surface [7]. |
| Venus rotation | Anything from one day to 225 days (unconfirmed) | Three explanations, below | 243 days, backward | Radar: 247 ± 5 days, retrograde, in 1964 [4] |
| Mercury rotation | Locked to the Sun at 88 days (unconfirmed) | Two explanations, below | 58.65 days | Radar, 1965 (unconfirmed) |
| Astronomical unit | Two values that disagreed by 142,000 km: 8.790 ± 0.001″ of solar parallax and 8.79835 ± 0.00039″ (probable errors) [2] | 149,462,000 to 149,674,000 km | 149,597,871 km | Radar in 1961: 149,598,000 ± 300 and 149,598,600 ± 250 km [4] |
| Mass of the Moon | Earth is 81.375 ± 0.026 times heavier (probable error) [2] | 80.98 to 81.77 | 81.3006 | Tracking of spacecraft |
| Pluto's mass | About 0.9 Earth masses, or 1/360,000 of the Sun [5] | Outside every range from our rule | 0.0024 Earth masses with its moons | See the note below |
| Lunar soil | Unmeasured. Deep dust was argued from 1955 (unconfirmed) until the landers of 1966 [22]. | 2,000 to 2.4 million N/m³ of stiffness | 820,000 N/m³ typical in document 09 | Surveyor: 5.5 N/cm² at 5 cm depth [10], which is 1.1 million N/m³ |
| Lunar far side | 59% of the surface seen from Earth (unconfirmed). The rest was open. | No data | Few dark plains, higher ground | Luna 3 photographed 70% of the far side in October 1959 [21] |
| Lunar mass concentrations | Not suspected | No data above degree 2 | [ORB-M2](01-orbital-mechanics.md#orb-m2-gravity-fields) | Tracking residuals three orders of magnitude above the usual 0.1 mm/s in 1968 [8] |
| Air density above 120 km | Extrapolated from sounding rockets | Factor of 27 either way at 200 km (Tuned) | [AER-M2](04-aerodynamics-atmospheres-entry.md#aer-m2-earth-thermosphere-120-to-2500-km) | Satellite orbits forced a new standard model in 1959. At 300 km its density is 90% below the 1956 model, and at 120 km 18% above it [11]. |
| Earth's radiation belts | Not suspected | No data | [SWX-M8](08-space-weather-and-radiation.md#swx-m8-earths-trapped-belts) | Explorer 1, 1958 [12] |
| Solar wind | Argued from comet tails in 1951 [23]; theory followed in 1958 but was not generally accepted [14] | No data | [SWX-M4](08-space-weather-and-radiation.md#swx-m4-solar-wind-and-its-magnetic-field) | Mariner 2 in 1962: a continuous wind of 400 to 700 km/s [14] |
| Meteoroid flux | Meteors counted, their masses assumed (unconfirmed) | Factor of 44 either way (Tuned) | Document 10 | Punctures counted in panels on Explorer and Pegasus satellites [16] |
| Jupiter's radiation | Not suspected before radio bursts were found in 1955 (unconfirmed) | No data | [SWX-M10](08-space-weather-and-radiation.md#swx-m10-jupiter-and-the-other-giants) | In November 1973 it was still open whether Pioneer 10 would survive [24] |
| Size of the heliosphere | No estimate until 1955, then 200 to 2,000 au [15] | No data, and 70 to 5,700 au from 1955 | 80 au to the shock and 110 au to the heliopause, toward the nose | Voyager 1 and 2 |

*Pluto* shows where the rule fails. Its mass had been read from errors in Neptune's orbit that were not caused by Pluto. Pluto therefore gets a third explanation, "the signal was not Pluto": weight 0.5, spread 3.0 in the logarithm, with the other two weights halved. This is a fit.

**Starting values for the planets.** Apply the two-explanation rule to every mass and radius. Radii without a source are Tuned. Masses are given as the Sun's mass divided by the planet's, with a standard deviation.

| World | Sun's mass over the planet's | Radius, km | Position error along the orbit (Tuned beyond Venus) |
|---|---|---|---|
| Mercury | 6,120,000 ± 64,000 [2] | 2,500 [4] ± 75 | 1″, 281 km [4] |
| Venus | 408,645 ± 308 [2] | 6,200 ± 75, cloud tops | 0.5″, 262 km [4] |
| Mars | 3,110,000 ± 11,400 [2] | 3,400 ± 30 | 0.5″, 553 km |
| Jupiter | 1,047.355 ± 0.044 [5] | 69,900 ± 400 | 1″, 3,800 km |
| Saturn | 3,501.6 ± 1.15 [3] | 58,000 ± 600 | 1″, 6,900 km |
| Uranus | 22,934 ± 9 [3] | 25,000 ± 800 | 1.5″, 21,000 km |
| Neptune | 19,314 ± 33 [3] | 23,000 ± 2,000 | 2″, 44,000 km |
| Pluto | 360,000, spread 0.18 in the logarithm [5] | 2,900 ± 1,000 | 5″, 143,000 km |
| Moon | From the ratio above | 1,738 ± 1 | Negligible |
| Other moons, asteroids | Factor of 2 in mass | ± 10%, or a factor of 2 below 100 km across | Negligible; 5″ for asteroids |

Turn a ratio into $GM$ with $GM_\odot=0.01720209895^2\,A^3/86400^2$, where $A$ is the believed astronomical unit in km. This adds $3f$ to the logarithm of every planet's $GM$. Add its spread in quadrature and ignore the correlation, which is slightly pessimistic.

**Other starting values** (Tuned unless marked above). A row with several entries is a set of rival explanations: weight, mean, spread.

| Quantity | Start |
|---|---|
| Astronomical unit | 0.60: 149,550,929 ± 64,104 km. 0.26: 149,532,676 ± 9,812 km. 0.14: 149,657,424 ± 23,700 km. |
| Venus spin rate, turns per day | 0.4 "locked": 0.00445 ± 0.00002. 0.4 "weeks": 0 ± 0.04. 0.2 "a day": 0 ± 1. |
| Mercury spin rate | 0.9 "locked": 0.011368 ± 0.00002. 0.1 "free": 0 ± 0.03. |
| Oblateness $J_2$ | Known to 5% for the Moon, 1% for Earth and Mars, 2% for Jupiter and Saturn. No data for Venus and Mercury. |
| Venus surface temperature | 0.6 "temperate": 330 K, 0.15. 0.4 "hothouse": 400 K, 0.40. |
| Venus surface pressure | 4 bar, 1.6 |
| Titan surface pressure | 0.1 bar, 1.5 |
| Lunar soil stiffness $k_\phi$ | 0.6 "firm": 800,000 N/m³, 0.8. 0.4 "deep dust": 8,000 N/m³, 1.2. |
| Mars soil stiffness | 0.85 "firm": 800,000 N/m³, 1.0. 0.15 "drift": 20,000 N/m³, 1.2. |
| Friction angle; cohesion; every rocky world | 33° ± 6°; 300 Pa, 1.2 |
| Slope at 20 m; ground covered by rocks | 7°, 0.6; 5%, 1.0 |
| Earth's air density above 80 km | AER-M2 for a quiet Sun, times a factor that rises linearly in the logarithm from 1 at 160 km to 3 at 300 km and stays there, because the 1956 model was too dense at height [11]. Spread 0.1 at 80 km, 0.5 at 120, 1.2 at 160, 2.0 from 200 km up. Errors at two heights are correlated by $e^{-\lvert\Delta z\rvert/200\,\mathrm{km}}$. |
| Mars wind, three layers | 0 ± 10, ± 30, ± 60 m/s |
| Mars dust optical depth | 0.3, 1.0 clear. Storms known from telescopes; depth 2, 1.0. |
| Meteoroid flux factor | 1, 2.3 |
| Heliotail factor $T$ | 1, 0.4, from 1955. This is the distribution that document 08 draws the true value from, and only a crossing down the tail reads it. A predicted tail crossing therefore carries a 90% range of 0.52 to 1.93 in $T$, and a 99% range of 0.36 to 2.80 ([escape probe](missions/escape-probe.md)). |
| Soil and roughness of worlds with no entry | Status no data. Planning uses the lunar rows with every spread doubled and says so. |

#### The edge of the heliosphere

On 1 January 1955 the distance $R_n$ goes from no data to published in every campaign, because a theory needs no instrument. The published 200 to 2,000 au [15] is read as a 90% range. It gives a mean of 632 au and a spread of 0.70 in the logarithm with a weight of 0.30, and, as an inferred quantity, a second explanation with a spread of 1.5 and a weight of 0.70. The readings of WLD-M6 narrow it. The rest follows from $R_n$:

- **Termination shock.** $R_n/1.4$, with a further spread of 0.10, until a probe has crossed it. Models put the ratio between 1.33 and 1.52 [28].
- **Other directions.** $R_n$ times the shape factor of SWX-M14 for the angle from the nose, with a further spread of 0.05 (Tuned). More than 120° from the nose, $T$ enters as well. Until an ultraviolet photometer has found the nose, the factor is 1.35 with a spread of 0.30 in every direction, which is what the shape gives over the whole sky.

**The crossing year.** The planner flies the path to 3,000 boundaries drawn from this estimate. Each swings by 4.5 au either way in 11 years with an unknown phase and carries a ripple of 0.8 au. In the last year before a crossing the phase is known, because the boundary follows the wind measured near Earth 1.6 years earlier (SWX-M14). By then the probe has also read the falling wind speed (WLD-M6). It did so on its own path, so for this probe the further spread of 0.05 for the shape is left out. A crossing that hasn't happened yet is a reading as well: the planner drops every boundary that the probe has already passed. It draws the one band that the player sees anywhere, which holds the truth 99 times in 100 ([PRE-M6](15-prediction-and-explanation.md#pre-m6-the-drawn-band-and-certification)). The table is for a Voyager-class probe 60° from the nose, which crosses at 121 au, on average 36.5 years after launch. Ends and widths are medians of 300 campaigns.

| What the agency knows | Crossing, 99% range, years after launch | Width, years | Width of the 68% range |
|---|---|---|---|
| Theory of 1955 only | From 5 to not within 1,000 au, which is 311 years | Over 300 | Over 300 |
| Solar wind pressure near Earth, for one year | 20 to 83 | 63 | 23 |
| The same, and a probe has crossed the termination shock | 26 to 48 | 22 | 8.5 |
| For a later probe: an earlier one has crossed the heliopause | 29 to 46 | 16 | 6.4 |
| One year before this probe crosses | 35.5 to 41.6 | 5.5 | 2.0 |

**No moment before the crossing gives a drawn band of two to three years.** That figure is the width of the 68% range, 3.1 years, for an agency that knew the mean distance to 3%, and its 99% range would be 7.5 years. If the mean distance were known exactly, the solar cycle and the ripples would still leave 3.6 years. Once the instruments have read the crossing and the data is home, its date is known to about a day. Straight down the tail with $R_n$ known, the 99% range of $T$ alone puts the heliopause between 225 and 554 au, which a Voyager-class probe reaches 62 to 156 years after launch ([escape probe](missions/escape-probe.md#dates-down-the-tail)).

### WLD-M2 The update rule

There is one rule for every quantity. A reading $z$ by an instrument of class $k$, with noise $r$, is

$$z=g\,q+b_k+\epsilon,\qquad \epsilon\sim N(0,r^2)$$

$g$ is 1 unless WLD-M6 says otherwise. Let $\mathbf h$ be the row vector with $g$ in the first place, 1 in the place of $b_k$, and 0 elsewhere. For every component $i$:

$$\nu_i=z-\mathbf h\mathbf m_i,\qquad S_i=\mathbf hP_i\mathbf h^T+r^2,\qquad \mathbf k_i=P_i\mathbf h^T/S_i$$

$$\mathbf m_i\leftarrow\mathbf m_i+\mathbf k_i\nu_i,\qquad P_i\leftarrow P_i-\mathbf k_iS_i\mathbf k_i^T,\qquad \ln w_i\leftarrow\ln w_i-\frac{\nu_i^2}{2S_i}-\frac12\ln S_i$$

Then average each $P_i$ with its transpose, subtract the largest $\ln w_i$ from all of them, and divide the weights by their sum. Store $\ln w_i$, not $w_i$, because a refuted explanation can fall below 10⁻³⁰⁰. Never delete a component, or the result would depend on the order of the data. If the quantity changes from day to day, add its daily variance (WLD-M5) to $r^2$, and divide the sum by the number of separate days averaged.

**What is shown.** The believed value at probability $p$ solves $\sum_iw_i\Phi[(x-m_i)/s_i]=p$, with $\Phi$ the normal distribution function, $m_i$ the first entry of $\mathbf m_i$ and $s_i^2$ the first entry of $P_i$. Use 80 bisections between $\min(m_i-12s_i)$ and $\max(m_i+12s_i)$. The 90% range runs from $p$ = 0.05 to 0.95. When two explanations each hold more than 5% and their ranges don't overlap, show two ranges with their names.

**Why repeats stop helping.** Start from a spread of 1.5 and read with noise 0.15 and a class bias of 0.10. The spread after 1, 4, 16 and 400 readings is 0.179, 0.125, 0.107 and 0.100. The same number of readings from a second class with the same errors brings it to 0.071.

**What would a mission teach?** For each component, $P_i$ after an update doesn't depend on the reading. The planner can therefore show the narrowing of the heaviest component for each instrument before launch.

**First reading of a quantity with no data.** Create one component with mean $z/g$ and a spread of 2.3 in the logarithm (a factor of ten), or three times the reading for a quantity not stored as a logarithm, then absorb the reading by the rule.

**A reading far outside every explanation** is held, not absorbed. Compute the two-sided tail probability $P_t=2\min[F(z),1-F(z)]$, with $F$ the distribution function of the predicted reading (weights $w_i$, means $\mathbf h\mathbf m_i$, variances $S_i$). If $P_t<10^{-6}$, log "reading disagrees with belief" and keep the reading aside, because the likely cause is a faulty instrument. If a second reading, from a different class or a different spacecraft, also has $P_t<10^{-6}$ and the two differ by no more than $3\sqrt{r_1^2+\beta_1^2+r_2^2+\beta_2^2}$, the old estimate is dropped. Start one component with mean $z_1/g$ and spread $3\sqrt{r_1^2+\beta_1^2}$, then absorb the second reading. Because the restart is centered on the first reading, its 90% range is slightly wide: it should hold the truth in 91.5% of cases, and it held 92.1% in a test with the truth 40 published spreads away.

### WLD-M3 The distance scale and the planets

**F1.** In 1951 the angles between planets were known well, but not the scale in kilometers. A planned path is right in astronomical units and wrong in kilometers by the factor $1+f$. Three things follow, with $V_\infty$ the planned departure speed relative to Earth and $D$ the distance from Earth to the planet at arrival:

- the departure speed is wrong by $|f|V_\infty$;
- the planet stands $|f|D$ from where tracking in kilometers expects it;
- without a course correction, the spacecraft misses by the distances below.

| Transfer | Belief used | Speed error | Miss without correction | Range error at arrival |
|---|---|---|---|---|
| Venus, 109 days, 1962 | 8.790″ | 1.53 m/s | 32,500 km (5.4 radii) | 29,100 km |
| | 8.79835″ | 1.31 m/s | 28,000 km (4.6 radii) | 25,000 km |
| | Radar, 500 km error | 0.01 m/s | 213 km | 191 km |
| Mars, 229 days, 1964 | 8.790″ | 1.60 m/s | 100,400 km (30 radii) | 110,500 km |
| | 8.79835″ | 1.37 m/s | 86,200 km (25 radii) | 94,900 km |
| | Radar, 500 km error | 0.01 m/s | 657 km | 723 km |

The spread of the aim point at arrival is the quadrature sum of the scale part, the position error of WLD-M1, and the navigation error of [GNC-M14](05-attitude-guidance-navigation-communication.md#315-gnc-m14-navigation-error). Optical sightings of the planet from the spacecraft remove the first two. An agency that sends probes before it has a planetary radar or an onboard camera must aim for a distant flyby.

### WLD-M4 What the agency believes about the air

**F1.** The state is the logarithm of density (kg/m³) at 28 evenly spaced heights. Between them it is linear. Above the top, it continues with the last slope.

| World | Lowest height | Step | Top |
|---|---|---|---|
| Mars | −5 km | 5 km | 130 km |
| Venus | 0 | 8 km | 216 km |
| Titan | 0 | 48 km | 1,296 km |
| Jupiter, Saturn, Uranus, Neptune, from the 1 bar level | −100 km | 40 km | 980 km |
| Earth, above document 04's sounding-rocket range | 80 km | 20 km | 620 km |

**Start.** Draw 20,000 synthetic atmospheres per explanation, integrate each upward in hydrostatic balance (the equation of [AER-M3](04-aerodynamics-atmospheres-entry.md#aer-m3-mars-venus-titan-and-the-giant-planets)), and store the mean and covariance of $\ln\rho$ at the 28 heights. This is done once, offline. $N$ is a unit normal draw. Temperature falls at rate $L$ from $T_0$ and doesn't go below $T_{min}$, which is itself held at 100 K or more.

| Mars, 1951 | As published (0.30) | Method in doubt (0.70) |
|---|---|---|
| Surface pressure | $85e^{0.047N}$ mbar | $85e^{1.5N}$ mbar |
| Molar mass, g/mol | $28.2+0.3N$ (nitrogen) | Uniform from 28 to 44 |
| $T_0$, K | $230+10N$ | $230+15N$ |
| $L$, K/km | $3.7e^{0.2N}$ | $3.7e^{0.35N}$ |
| $T_{min}$, K | $170+15N$ | $160+25N$ |

For Venus and Titan use the pressures and temperatures of WLD-M1, molar mass uniform from 28 to 44 (Titan 16 to 28), $L=8e^{0.35N}$ (Titan $1e^{0.35N}$) and $T_{min}=200+30N$ (Titan $80+15N$). For the giant planets start from 1 bar with $130+30N$ K, $L$ = 0 and molar mass $2.5+0.4N$. All of these are Tuned.

**Update.** A sounding gives a vector $\mathbf z$ at the heights $I$ that it covers. The rule of WLD-M2 applies with $\mathbf h$ replaced by the matrix that picks those heights, and the class bias enters as an error shared by the whole profile:

$$R=\frac{r^2\mathbf 1+D_{II}}{n_d}+\beta_k^2\,\mathbf J$$

$\mathbf 1$ is the unit matrix, $\mathbf J$ a matrix of ones, $D$ the day-to-day covariance of WLD-M5 and $n_d$ the number of separate days averaged. $S_i$ becomes a matrix. Solve with it by Cholesky factors, and use half the logarithm of its determinant in $\ln w_i$. A repeat by the same class must not count its bias twice, so average all soundings of one class into one $\mathbf z$ and redo the update from the state without that class.

**For [document 15](15-prediction-and-explanation.md).** Each component with a weight of 5% or more goes out as a mean profile and at most six patterns, the leading eigenvectors of $P_i+D$ scaled by the square roots of their eigenvalues. Document 15 flies one set of runs per such component and draws them as named branches. For Mars, six patterns carry 98.8%, 95.1% and 91.7% of the variance after a flyby, an entry probe and years in orbit. Divide every pattern by the square root of that share so that the total variance is kept.

### WLD-M5 How much a world changes from day to day

**F1.** The agency doesn't know at first how variable a world is. For a single number it assumes a daily spread of $s$ = 0.20 in the logarithm with a trust of $\nu$ = 3 days (Tuned). Readings $y_j$ from $n$ separate days in one season give

$$s^2\leftarrow\frac{\nu s^2+\sum_j(y_j-\bar y)^2}{\nu+n-1},\qquad \nu\leftarrow\nu+n-1$$

The 90% half-width for a future day is $s$ times the 95% point of Student's distribution with $\nu$ degrees of freedom. With a true daily spread of 0.10:

| Separate days | 0 or 1 | 3 | 10 | 100 |
|---|---|---|---|---|
| Believed daily spread | 0.200 | 0.164 | 0.130 | 0.104 |
| 90% half-width | 0.471 | 0.330 | 0.232 | 0.173 |

For a profile, replace $s^2$ by the matrix $D$ and the sum by $\sum_j(\mathbf y_j-\bar{\mathbf y})(\mathbf y_j-\bar{\mathbf y})^T$, with $\nu$ = 10. The scatter includes the instrument's noise. It is left in, which makes $D$ slightly too large, because subtracting it can leave a matrix that is no longer a valid covariance. The starting $D$ has entries $\sigma_a\sigma_b e^{-|z_a-z_b|/15\,\mathrm{km}}+0.20^2$, where $\sigma$ is 0.05 at the ground, 0.10 at 30 km and 0.25 from 100 km up, linear between (Tuned). That is for Mars. Elsewhere the 15 km become three height steps of WLD-M4, and the heights of $\sigma$ scale with the top of the table. For Earth above 80 km, $\sigma$ is 0.25 at every height and the constant term is left out. A single visit teaches nothing about change. Seasons are kept apart: Mars has four, each 90° of solar longitude, and a season without data uses the mean of the others with $D$ doubled.

### WLD-M6 Instruments and what they teach

A reading is made from the truth: $z=g\,q_{true}+b_k+r\,\xi$, with the day's real weather included and $\xi$ a unit normal draw keyed by campaign seed, instrument serial number and the reading's time interval. It counts only when the data has reached Earth or a crew that can use it. Data still aboard a lost vehicle is lost.

Noise and bias are standard deviations, in the logarithm where a percentage is given. Values without a source are Tuned.

| Class | Mission | Improves | Noise $r$ | Bias $\beta$ | Real result behind it |
|---|---|---|---|---|---|
| Telescope spectrum | Earth | Surface pressure, composition | 0.2 to 0.6 | 0.6 | Mars: 17 ± 3 (probable error) to 56 ± 31 mbar in 1964 and 1965 [1] |
| Rocket ultraviolet spectrum | Sounding rocket | Surface pressure | 0.5 | 0.3 | Mars: 6 ± 3 mbar if the air is carbon dioxide [1] |
| Microwave receiver | Earth, flyby | Surface temperature | 5% | 15% from Earth, 5% on a flyby | Venus: 560 to 620 K [6] |
| Planetary radar | Earth | Astronomical unit | 300 km | 200 km | ± 250 to 300 km in 1961 [4] |
| | | Spin period | 2% | 1% | 247 ± 5 days [4] |
| | | Radius | 50 km | 20 km | Venus 6,100 ± 50 km [4] |
| Flyby tracking | Flyby | $GM$ | 15 parts per million | 5 | Venus: 408,520 ± 6 from Mariner 2 and 5 [3] |
| Close tracking | Impact, orbiter | $GM$ | 1.3 parts per million | 0.5 | Earth plus Moon: 328,900.12 ± 0.44 from Rangers [3] |
| Orbiter tracking | Low orbiter | Gravity harmonics | Formula below | | Mars to degree 120 [18], Moon to degree 100 before 2011 [19] |
| Radio occultation | Flyby | Density, 0 to 30 km | 5% | 10% | Mariner 4: 4.5 to 5.0 and 8 to 9 mbar [20] |
| | | Surface pressure at zero height | 16%, because the height of the ground under the beam is not known | 10% | |
| | | Radius under the beam | 0.25 km | 0.25 km | Mariner 9: 0.25 to 2.1 km [20] |
| Entry probe | Probe or lander | Density 0 to 100 km, temperature, wind on the way down | 3%, 2%, 3 m/s | 3%, 1%, 2 m/s | |
| Mass spectrometer | Probe or lander | Composition | 2% | 2% | |
| Orbital sounder | Orbiter | Density 0 to 100 km, daily change, dust | 2% per day | 2% | |
| Surface station | Lander | Pressure, season, dust, wind near the ground | 1%; 3% when reduced to zero height | 1% | |
| Camera | Flyby, orbiter | Terrain (WLD-M7) | | | Luna 3: 70% of the far side [21] |
| Laser altimeter | Orbiter | Terrain height | 1 m | 1 m | Mars: 1 m vertical, grid of about 1 × 2 km, 100 m in position [17] |
| Footpad loads | Lander | Soil stiffness | 30%, plus 0.405 between spots | 30% | Surveyor: 1.8 N/cm² at 2 cm, 5.5 at 5 cm [10] |
| Soil scoop | Lander, rover | Friction angle, cohesion | 2°, 20% | 1°, 20% | Surveyor: 35 to 37°, 350 to 500 Pa [10] |
| Neutron spectrometer | Orbiter | Ore grade, mean over 40 km | 0.5 | 0.5 | |
| Drill core | Lander, rover, crew | Ore grade of one 100 m cell | 0.30; 0.05 for iron oxide | 0.05 | |
| Particle counter | Any | Dose rate per region | 30% | 30% | Explorer 1 [12] |
| Magnetometer | Any | Field strength | 1 nT; 0.03 nT on a boom, between planets | 0.5 nT; 0.02 nT | |
| Plasma probe | Any beyond the magnetosphere | Solar wind speed, density | 3%, 20% | 2%, 10% | Mariner 2: 400 to 700 km/s [14] |
| | One year of wind near Earth | $R_n$, from its pressure against the interstellar gas | 10% | 25% | Shock put at 50 to 100 au in 1971 [26] |
| | More than half way from the shock to the heliopause | $R_n$, from the fall of the outward speed | 2% | 5% | |
| Plasma probe with magnetometer | Crossing of the termination shock | $R_n$, as 1.4 times the shock | 4% | 10% | Voyager 1: 94 au in 2004 ([escape probe](missions/escape-probe.md)) |
| | Crossing of the heliopause | $R_n$ | 4% | 5% | Voyager 1: 121.7 au in 2012 |
| Cosmic-ray telescope | Any | Rate above 70 MeV | 1% per day | 1% | |
| | Two years beyond 5 au | $R_n$, from the rise of the rate with distance | 20% | 40% | 42 to 88 au in 1986 [27] |
| Plasma-wave receiver | Beyond 10 au, after a great solar storm | $R_n$, from the delay until radio noise at 2 to 3 kHz begins | 13% | 25% | 116 to 177 au in 1993 [15]; 153 to 158 au in 2003 [28] |
| Ultraviolet photometer | Beyond Earth's hydrogen glow | Direction of the nose | 5° | 10° | OGO 5: close to the ecliptic plane [26] |
| Drag tracking | Satellite of known mass and shape, below about 600 km | Earth's air density at the height of its orbit | Formula below | 10% for a sphere, 25% otherwise | Drag computed beforehand was 20 to 30% wrong [29] |
| Puncture panels | Any | Meteoroid flux | $1/\sqrt{n+0.5}$ | 0.3 | Five holes fix the rate between 0.48 and 1.8 times the true one [16]. Our form gives 0.50 to 2.02. |

A reading of $R_n$ is made from the true mean surface of SWX-M14 along the probe's path and turned into a nose distance with the shape factor of the surface that was read (for a crossing of the shock, the shock's own), so it carries the shape's error as part of its bias.

**Air density from drag.** A satellite that loses $\Delta a=\bar\rho\,(C_dA/m)\sqrt{\mu a}\,t$ of semi-major axis in $t$ seconds runs ahead of its predicted place. From $N$ evenly spaced fixes with an error $\sigma_s$ along the track (m), the noise in the logarithm of density is

$$r=\frac{17.9\,\sigma_s}{n\,t\,\Delta a}\cdot\frac{(N-1)^2}{\sqrt{N(N^2-1)(N^2-4)}}$$

with $n$ the mean motion (rad/s). For 0.005 m²/kg at 400 km and ten fixes a day good to 300 m (Tuned, the radio tracking of the late 1950s), $r$ is 21% after one day, 4% after two and 0.8% after four. At 300 km it is 3% after one day. The reading enters WLD-M4 at one height. A month of tracking one sphere at 300 km cuts the spread there from 2.0 to 0.11, but only to 1.6 at 200 and 400 km, so an agency needs satellites at several heights.

For panels, the reading is $\ln[(n+0.5)/E]$, with $n$ the holes counted and $E$ the number the believed flux predicts. It works for $n$ = 0.

**Gravity from tracking.** The rms change in speed along the line of sight that degree $n$ causes in a circular orbit at radius $r_o$ is

$$\Delta v_n=\frac{\mu}{R^2}\,(n+1)\,\frac{K_g}{n^2}\sqrt{2n+1}\left(\frac{R}{r_o}\right)^{n+2}\frac1{n\,\omega},\qquad \omega=\sqrt{\mu/r_o^3}$$

$\mu$ is $GM$ in m³/s², $R$ the reference radius (m), and $K_g$ the typical size of a coefficient times $n^2$: 2.4 × 10⁻⁴ for the Moon, 1.3 × 10⁻⁴ for Mars, 1.0 × 10⁻⁵ for Earth, 1.2 × 10⁻⁵ for Venus and 4 × 10⁻⁵ for Mercury. The coefficient files behind [ORB-M2](01-orbital-mechanics.md#orb-m2-gravity-fields) give the same to 6% for the last three planets over degrees 10 to 26. Earth's file gives 0.6 × 10⁻⁵, so the value used, Kaula's round figure, is on the high side. With Doppler noise $\sigma_v$ (m/s), one sample every $\Delta t$ and total tracking time $T$, the relative error of degree $n$ is

$$\delta_n=\frac{\sigma_v}{\Delta v_n}\sqrt{\frac{(n+1)^2\,\Delta t}{T}}$$

Before any orbiter, $\delta_n$ is infinite above degree 2 and the status is no data. A degree is shown as *resolved* when $\delta_n<1$. The planner's coefficients are

$$\bar C_{nm}^{\,believed}=\frac{\bar C_{nm}+\delta_n K_g n^{-2}\,\xi_{nm}}{1+\delta_n^2}$$

which is the true value plus a keyed error, shrunk toward zero by the weight the data deserves. Its rms error is $K_gn^{-2}\delta_n/\sqrt{1+\delta_n^2}$. $\xi_{nm}$ is a unit normal draw that doesn't change as $\delta_n$ shrinks, so the believed field glides toward the true one without a jump. At the start, degree 2 has the errors given in WLD-M1.

| One polar orbiter, 0.1 mm/s, samples every 10 s | After 1 day | 30 days | 365 days |
|---|---|---|---|
| Moon, 100 km | degree 55 | 73 | 87 |
| Mars, 300 km | 44 | 57 | 67 |
| Venus, 250 km | 48 | 68 | 85 |
| Mercury, 400 km | 25 | 32 | 37 |

The formula misses the 10% tolerance for all five real models tested (WLD-V8). Published models are solved past the degree where signal equals noise, with a smoothing rule holding the weak terms, which is the likely but untested reason. The use here is safe: a plan that trusts fewer degrees is only more careful.

### WLD-M7 Maps, soil and ore

**Terrain.** The agency's map is not stored as heights. Each 1° × 1° tile holds five numbers: map spacing $d$ (m), height error $e_v$, position error $e_h$, slope estimate, and rock estimate. The believed height is document 09's true surface averaged over $d$, plus a smooth keyed error of rms $e_v$ at spacing $d$. A tile with no data shows nothing. The error of the map between its points is

$$e_{map}^2=e_v^2+\left[c_H\,s(d)\,d\right]^2,\qquad s(d)=s_0\left(\frac{d}{20\,\mathrm m}\right)^{H-1},\qquad c_H=\sqrt{\frac{2}{(2H+1)(2H+2)}-\frac16}$$

$s_0$ is the rms slope at 20 m and $H$ the roughness exponent of [SRF-M1](09-surface-contact-and-landing.md#srf-m1-terrain). $c_H$ is 0.343, 0.217 and 0.101 for $H$ = 0.6, 0.8 and 0.95. On a lunar plain (4°, $H$ = 0.8) this gives 0.7 m for points 59 m apart, 6.9 m at 1 km and 44 m at 10 km.

| Map source | Spacing $d$ | Height error $e_v$ | Position error: one pass, floor | Slope and rocks |
|---|---|---|---|---|
| Telescope, Moon's near side | 1 km | 500 m | 1 km, 1 km | No |
| Telescope, Mars | 100 km | 3 km | 100 km, 50 km | No |
| Flyby camera | 1 to 5 km | 1 km | 10 km, 5 km | No |
| Orbiter camera | 5 to 100 m | 100 m | 1 km, 300 m | Slope to 0.3; rocks wider than $3d$ |
| Laser altimeter | 1 km | 1 m [17] | 300 m, 100 m [17] | Slope to 0.2 |
| Radar mapper, through cloud | 5 km | 100 m | 1 km, 300 m | Slope to 0.5 |
| Landmark tracking by crew or lander camera | Unchanged | 10 m | 30 m, 10 m | No |
| Beacon on the ground | Unchanged | 1 m | 0, 0 | At the site |

These are Tuned except where cited. The laser mapping of Mars improved positions by two orders of magnitude [17], which puts the earlier error near 10 km. For a body that document 09 leaves to this document, the height error is 5% of the radius before a flyby and that of the map source afterwards. Position error falls continuously with the number of passes $N_p$ and stops at the floor $e_f$:

$$e_h^2=\left[\frac1{e_0^2}+\frac1{e_f^2+e_1^2/N_p}\right]^{-1}$$

with $e_0$ the error before this source and $e_1$ the one-pass error. GNC-M15 reads $e_h$ from BELIEF as the map error of a target.

**Soil.** A lander reads the stiffness at its own pads, so the spread between spots (0.405 in the logarithm, from SRF-M2) adds to its noise. For the Moon, the 1951 range of 2,000 to 2.4 million N/m³ becomes 420,000 to 2.0 million after one lander, and the weight of the deep-dust explanation falls from 0.40 to 0.0007. The result holds for the terrain unit where it landed; for other units on the same world, add a spread of 0.5.

**Ore, true field.** The true grade $w$ (mass fraction) of a 100 m cell is

$$\ln w=\ln\bar w+s_d\,\eta-\tfrac12s_c^2+s_c\sqrt{\tfrac2{64}}\sum_{j=1}^{64}\cos(\mathbf k_j\cdot\mathbf r+\phi_j),\qquad |\mathbf k_j|=\frac1{\ell}\sqrt{(1-0.999u_j)^{-2}-1}$$

with $\mathbf r$ the position in the site, $\ell$ = 100 m, $\eta$ a unit normal draw per deposit, $u_j$ uniform from 0 to 1, and the directions of $\mathbf k_j$ and the phases $\phi_j$ uniform. All are keyed by campaign seed and deposit. The correlation between cells is $e^{-r/\ell}$. The generated field gave 0.389 and 0.114 at 100 and 200 m against 0.368 and 0.135.

| Resource | Where | Typical grade $\bar w$ | Spread between deposits $s_d$ | Spread between cells $s_c$ | Cap |
|---|---|---|---|---|---|
| Water ice | Shadowed polar craters | 5.6% | 0.52 | 0.977 | 30% |
| Iron oxide | Lunar highlands; lunar plains | 5%; 18% | 0.15 | 0.10 | 25% |
| Helium-3 | Lunar plains | 10 parts per billion | 0.5 | 0.3 | 30 parts per billion |

The water values come from the LCROSS result, 5.6 ± 2.9% by mass [25], whose relative error is 0.52. With $s_c$ = 0.977, two cells 100 m apart differ by a factor of three in the rms sense, as document 11 asks. The iron and helium grades are document 11's. Every spread and cap but the water value of $s_d$ is Tuned.

**Ore, belief.** Use the same statistics as a prior and solve for all cells of a site at once. For the cells with cores, with covariance $C_{ab}=s_c^2e^{-r_{ab}/\ell}+s_d^2$, the update is that of WLD-M2 with $R=r^2\,\mathbf 1$ and $r$ the drill-core noise. The mean grade of the site comes from 400 draws of $e^{\ln w}$. Plan with the mean, and dig with the cell values. For water:

| Cores in a site of 1 km² | 0 | 1 | 3 | 10 | 30 |
|---|---|---|---|---|---|
| Highest over lowest mean grade in the 90% range | 6.5 | 5.0 | 3.7 | 2.2 | 1.6 |
| One undrilled cell, factor either way | 6.2 | 5.9 | 5.5 | 4.8 | 4.3 |

Ten cores make a site plannable. Even 30 leave the cells between them poorly known, so a mine keeps sampling as it digs.

### WLD-M8 From belief to a landing plan

**F1 to F2.** Entry corridors and landing regions are computed as follows.

1. For each explanation with a weight of 5% or more, draw atmospheres: mean, plus the Cholesky factor of $P_i$ times unit normals, plus the factor of $D$ times unit normals. Document 15's chosen runs replace random draws when only six patterns are used. A rehearsal draws its one world the same way, with its own seed.
2. Fly each with the planner of [AER-M13](04-aerodynamics-atmospheres-entry.md#aer-m13-entries-skips-aerobraking-and-aerocapture).
3. The corridor's shallow edge is the shallowest angle that doesn't skip out. Its steep edge is the steepest that still reaches parachute speed above the least height and stays below the load limit. Draw each edge as the band from the 5% to the 95% point. The safe corridor is the part inside both bands.
4. The landing region is an ellipse for each explanation: the covariance of the landing points, scaled by 4.605, which holds 90% of a two-dimensional normal distribution. In the tests it held 89 to 90% of the runs.
5. Mark the plan "published, never measured" if any quantity that sets an edge has that status. Never show the share of runs that failed, because that is a reliability percentage. Show each limit that comes within the band as a named threat with its margin.

**Worked example.** A Mars lander with a ballistic coefficient of 80 kg/m² enters at 6,000 m/s, 13° below the horizon, at 125 km. Its parachute opens at Mach 2 (430 m/s), needs at least 5 km of height, and was sized to land at 8 m/s in the 1951 air. No load limit is applied. Ranges are 90%.

| What the agency knows | Density at the ground, kg/m³ | Mach 2 height, km | Distance flown, km | Touchdown, m/s | Shallow edge | Steep edge |
|---|---|---|---|---|---|---|
| 1951 belief | 0.133 (0.018 to 1.5) | 41 (13 to 62) | 395 (277 to 600) | 7.8 (2.3 to 21) | 7.0 to 9.3° | 39 to 90° |
| After one flyby occultation | 0.0136 (0.0082 to 0.022) | 7.3 (1.6 to 12.4) | 655 (614 to 701) | 24 (19 to 31) | 9.3 to 10.3° | 10 to 23° |
| After one entry probe as well | 0.0136 (0.0089 to 0.021) | 7.1 (2.5 to 11.8) | 655 (619 to 692) | 24 (20 to 30) | 9.8 to 10.3° | 10 to 22° |
| After years in orbit as well | 0.0145 (0.0121 to 0.0175) | 7.1 (5.1 to 9.1) | 654 (638 to 670) | 24 (21 to 26) | 9.8 to 10.0° | 13.0 to 17.5° |
| **Truth** | 0.0147 | 7.1 | 653 | 23 | 9.75° | 15.4° |

The 1951 plan draws two landing regions. "As published" is 112 × 44 km and centered 365 km downrange. "Method in doubt" is 477 × 43 km and centered at 439 km. The real landing point, at 653 km, lies outside both. The later regions are 135, 119 and 83 km long and all centered within 3 km of the truth.

The truth lies just outside the 1951 band, as it did in history, where it was twenty standard deviations from the published value. The flyby corrects the value. Only repeated soundings from orbit show the daily change, which is what opens a corridor (10.0 to 13.0°) that is safe on 90% of days. The design must still change: at 24 m/s the lander needs rockets, airbags or a larger canopy.

### WLD-M9 How a danger nobody suspected shows itself

**The test.** Document 15 publishes a predicted value and band for every instrument channel (PREDICT). For the channels that sense the world, the band includes the spread of the estimates here. Where the status is no data, the prediction uses only what is believed to exist: cosmic rays alone near Earth, or a gravity field that stops at degree 2. For each channel, take one reading per 10 minutes of simulation time and compute $P_t$ as in WLD-M2.

| Result | What happens |
|---|---|
| $P_t<0.001$ once | Mark: a quiet mark on the trace. It is not a caution in the sense of the [foundations](00-foundations.md#44-delegated-flights) and never stops the clock. Expected about once per 1,000 readings by chance. |
| $P_t<0.001$ in two of three readings in a row | Warning: an event in the log, which document 15 treats as a gap event. By chance this happens twice per million readings, which is once per channel in 9.5 years. |
| $P_t<10^{-6}$ | The reading is held (WLD-M2) and a warning is given at once |

The warning is on the default warp-down list of the foundations.

**Between planets** the test runs on daily means in every regime, because a cruise of decades is flown in Campaign. On each day it takes, for each channel, the mean of the last 7 days and compares it with the 27 days before those, which is one turn of the Sun. A difference of more than 4 times their daily scatter is a warning (Tuned). The scatter starts from the daily spread of WLD-M5 (0.20 with a trust of three days, and 0.02 for cosmic rays). With four channels (wind speed, density, field and cosmic rays) there was one false warning in about 250 years of cruise. The termination shock raised a warning within 7 days of the crossing for 98% of probes, after 5 days in the middle case, and the heliopause for all of them, after 2. A great solar storm that passes in two days raises one for 1% of probes, because the storm is over before the week is.

A warning between planets stops the clock and brings the craft to Live. The record of 34 days then starts again. A second crossing before it is full, as when the shock overtakes the ship, shows on the traces but gives no new warning. The date of a crossing is read back from the traces, to about a day.

**The warning doesn't name the cause.** It lists the hardware faults that document 10 finds consistent with the reading and, always, "the world is not as believed". The team that flew Explorer 1 was first told that its counter had stopped working [13]. A second instrument of another kind, or a second vehicle, tells the two apart.

**Counters that go silent.** A Geiger counter with dead time $\tau_d$ reads $n\,e^{-n\tau_d}$ for a true rate $n$. With $\tau_d$ = 100 µs (Tuned), a true rate of 30 per second reads 29.9, 10,000 reads 3,680, and 100,000 reads 4.5. Explorer 1 counted normally near the low point of its orbit and not at all near the top, about 2,500 km up [12]. A counter with a second, shielded or smaller tube doesn't saturate in the same place, and the shop says so.

**Fairness rules.**

1. Every entry in the register names a sign, an instrument that shows it, and the exposure at which harm begins. On a reference approach with only the instruments every vehicle carries (tracking, crew dosimeter, cabin and tank gauges, accelerometer), the first warning must come at 10% of the harmful exposure or less.
2. Entries and landings happen once and leave no time to react. For these the sign is the plan itself: the status "published, never measured" or "no data" is shown next to each edge, and a crewed plan lists it as an open threat that the player must acknowledge. The game never blocks the launch.
3. **Which craft must stay in Coast.** A *region* is the space inside the sphere of influence of one planet or moon ([ORB-M6](01-orbital-mechanics.md#orb-m6-frames-and-dominant-body)). The space between the planets, out to 1,000 au, is not a region, so a probe crosses the outer Solar System in Campaign. A region has no data for a craft while the agency holds no estimate that passes the test there, for some quantity that the craft's instruments read along its orbit. An estimate passes once it has absorbed one day of readings and the next day has given no warning (Tuned). For Campaign the record of 34 daily means must be full as well. Until then the craft's 10-minute readings are scheduled events, which by the foundations' rule for Campaign keep it in Coast or finer. Afterwards it may use Campaign, where the test runs on daily means as it does between planets. A warning puts the region back to no data.

| Danger | What the 1951 plan says | First sign | Sign against harm |
|---|---|---|---|
| Earth's radiation belts | Cosmic rays only | Counter climbs, then falls silent; dosimeter climbs | Warning within 20 minutes of entry. Protons at 1.5 Earth radii give 0.52 Gy per hour behind 1 g/cm², so 1 Gy takes 1.9 hours of continuous stay. |
| Lunar mass concentrations | Smooth orbit | Tracking residuals of 0.13 m/s at 200 km, 1,300 times the usual 0.1 mm/s. Real residuals were three orders above normal [8]. | On the first orbit. A subsatellite released by Apollo 16 at 97 × 120 km came within 10 km of the surface after 2.5 weeks and hit after 35 days and 425 orbits [9]. |
| Denser or thinner upper air | Orbit lasts as planned | Orbital period shrinks at the wrong rate | One day of tracking. Decay takes days to years. |
| Thin air on Mars | Parachute works at 41 km | Earth spectra, then a radio occultation; band edges; status mark | Before launch only (rule 2) |
| Heat and pressure on Venus | 240 to 634 K | Microwave brightness from Earth; a probe that warms and falls silent on the way down | Uncrewed probe, or status mark (rule 2) |
| Soft or steep ground | Two explanations of the soil | First lander's leg loads; shadows in orbital pictures; hover pictures | Status mark (rule 2) |
| Jupiter's radiation | No data | Radio bursts from Earth; counter rising far out | From 26 to 9 Jupiter radii the dose rate grows about 50,000-fold (SWX-M10), over more than a day of approach |
| Mars dust storm | Storms seen from Earth | Dust depth rises over days; solar power falls | Days |
| Meteoroids | Factor of 44 | Holes in panels, small tank leaks | Counted in months |
| Solar particle events | See document 08 | X-ray flare, first protons | [SWX-M15](08-space-weather-and-radiation.md#swx-m15-forecasts-and-warnings) |

### WLD-M10 Starting on a later date

The truth is the same for every start date. The agency's belief is built by running the 1951 start through WLD-M2 with a dated list of readings up to the chosen day.

The same list can serve a 1951 campaign through the option **outside science**, which is off by default. With it on, the rows marked "Earth" arrive on their dates whether or not the player acts, because they came from observatories and theorists outside any space agency. With it off, the agency is the only source of knowledge and gets such a reading only by building the telescope, radar or receiver itself. A player who does so with the option on gets the reading earlier, and the dated row of that class then adds little, because it shares the class bias. The theory of the heliosphere, the first entry of 1955, arrives in every campaign ([WLD-M1](#the-edge-of-the-heliosphere)).

| Date | Reading | Class | Origin |
|---|---|---|---|
| 1955 | Heliosphere 200 to 2,000 au [15]; radio bursts from Jupiter: status published, dose 10 Gy per day behind 2.74 g/cm² at 3 radii, spread 2.3 (unconfirmed, Tuned) | Theory, radio | Earth |
| 1956 | Venus 590 K, 5% [6] | Microwave | Earth |
| 1958 | Belts found [12] | Counter | Flight |
| 1959, October | 70% of the lunar far side mapped at 5 km [21] | Flyby camera | Flight |
| 1961 | Astronomical unit 149,598,000 ± 300 and 149,598,600 ± 250 km [4] | Radar | Earth |
| 1962, December | $GM$ of Venus [3]; solar wind 400 to 700 km/s [14]; no belts at Venus [6] | Flyby | Flight |
| 1964 | Venus turns once in −247 ± 5 days [4]; Mars 25 ± 15 and 17 ± 3 mbar (the second a probable error) [1] | Radar, telescope | Earth |
| 1965 | Mars 56 ± 31 mbar; 6 ± 3 mbar from a rocket above the air [1] | Telescope, rocket | Earth |
| 1965, July | Mars 4.5 to 5.0 and 8 to 9 mbar [20], entered as 4.9 mbar at zero height | Occultation | Flight |
| 1966 to 1968 | Lunar soil at five sites [10] | Footpads, scoop | Flight |
| 1967 | Venus's air is mostly carbon dioxide [7] | Entry probe | Flight |
| 1968 | Lunar gravity beyond degree 2 [8] | Orbiter tracking | Flight |
| 1970 | Venus surface 747 ± 20 K (unconfirmed) | Entry probe | Flight |
| 1971 to 1972 | Mars 2.8 to 10.3 mbar at many places [20] | Occultation | Flight |
| 1973, December | Jupiter's radiation and field | Counter, magnetometer | Flight |
| 1976 | Mars 6.0 mbar at zero height from two landers (unconfirmed) | Surface station | Flight |
| 1999 to 2001 | Mars terrain, 1 m [17] | Laser altimeter | Flight |
| 2012 | Lunar gravity to degree 300 or better [19] | Orbiter tracking | Flight |

For every other real mission the list holds only the date, the world and the instrument classes. The game makes its readings with WLD-M6, using a fixed seed. Compiling that list is a data task for implementation.

| Start | Astronomical unit, error of the 90% range | Mars surface pressure | Venus surface temperature |
|---|---|---|---|
| 1951 | −136,000 to +76,000 km | 9.4 to 766 mbar | 240 to 634 K |
| 1962 | +27 to +939 km | Same | 411 to 707 K |
| January 1965 | Same | 8.9 to 85 mbar | Same |
| January 1966 | Same | 4.3 to 7.6 mbar | Same |
| 1977 | Not computed here | 5.7 to 6.3 mbar | 716 to 770 K |

The radar range of 1961 misses the truth by 27 km, because one of the two real groups was 730 km high. In the middle of 1965, with all four readings from Earth and before the flyby, the Mars range is 6.4 to 25 mbar. For later starts the real estimates of the heliosphere in WLD-M6 are absorbed on their dates. The 90% range of $R_n$, whose true value is 110 au, runs from 68 to 166 au in 1971, 63 to 134 in 1986, 82 to 147 in 1993, 85 to 150 in 2003, 102 to 137 in 2004 and 101 to 120 in 2012.

## 4. Behavior under time warp

An update is an event, not a step. It happens when data arrives, and costs the same in every regime. There is no longest step. Nothing here depends on what the player is looking at.

| Regime | What runs |
|---|---|
| Live, Fast, Coast | Readings are taken when an instrument passes over its target. The warning test takes one reading per channel per 10 minutes of simulation time in all three, and daily means between planets. |
| Campaign | Survey instruments deliver one batch per day: the mean of the day's readings and their number. The warning test reads the same daily means (WLD-M9). Between planets a warning therefore comes on the same day in every regime. In a region with data, a slow change that the 10-minute test would catch in Coast can take up to 7 days longer in Campaign. |

A batch of $n$ readings of one class on one day equals $n$ single updates exactly, because only their mean matters. Order doesn't matter either, so data that arrives late from a distant probe is absorbed as it comes. A delegated flight writes its readings into the same queue with their arrival times. A flight whose data would narrow a band by more than 1% of its width runs as a full job, never from a table ([foundations, section 4.4](00-foundations.md#44-delegated-flights)).

Out of range: spreads in the logarithm are held between 10⁻⁶ and 5. Heights outside a profile's table use its end slopes. A mixture never grows beyond four components, since only the shipped start and the restart rule create them.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | True air, field, radiation and gravity at the instrument | |
| GROUND | True height, slope, soil at the pads | |
| LOAD | Leg loads, entry deceleration | |
| HEALTH, diagnosed copy | State of each instrument. A reading from an instrument known to be faulty isn't used. | |
| LINK | Arrival time of each reading, from the data waiting to be sent | |
| PREDICT | Predicted band per channel, for WLD-M9 | |
| **BELIEF**, part for worlds | | Per quantity: status, components (name, weight, mean, spread), 90% range. Per atmosphere: mean and up to six patterns per component, scale factor. Per tile: the five map numbers. Per site: mean ore grade and cell means and spreads. Gravity coefficients and $\delta_n$. |
| Event log | | Warning, held reading, restarted estimate, status change, explanation refuted (weight below 1%) |

The true ore field goes to document 11 as a function of resource, site and cell. Rehearsals read a world drawn from BELIEF in place of ENV and GROUND.

## 6. Computing cost

Nothing here runs inside the 10 ms vehicle step.

| Object | State | Work |
|---|---|---|
| One quantity, 4 components, 5 classes | 4 × (1 + 6 + 21) = 112 numbers | About 700 operations per reading, 5,000 for a 90% range |
| All single quantities of 20 main worlds, 20 each | 45,000 numbers, 360 kB | Only at events |
| One atmosphere, 28 heights, 2 components, 1 season | 2 × (28 + 406) + 406 = 1,274 numbers, 10 kB | About 100,000 operations per sounding |
| Map of a large world | 64,800 tiles × 5 numbers, 1.3 MB in single precision | 20 operations per tile imaged |
| Ore site with 30 cores | 30 readings | 15,000 to solve, 1 million for the mean grade |
| Corridor and landing region | None | 128 entries per explanation, about 1 million operations each, on a background core |
| Warning test | 34 daily means per channel | 100 operations per channel per 10 minutes, or per day between planets |
| Crossing year of one probe | None | 3,000 draws, about 3 million operations, on a background core |

## 7. Limits that feed the failure model

None. World dangers act through the limits of documents 04, 08, 09 and 10.

## 8. Validation

The script runs 45 cases: 30 pass, 7 miss and 8 are fits. Five more are targets for the real implementation. The venue of every scripted case is the design script. [Document 13](13-validation-plan.md) collects them. "Tail" is the cumulative probability at which the truth falls. "Consistency" as a source means that the truth was drawn from the same kind of model that the agency uses.

| ID | Quantity | Computed | Expected | Tolerance | Unit | Source | Status |
|---|---|---|---|---|---|---|---|
| WLD-V1 | Update rule, 5% and 95% points after one reading | 1.3554, 1.9442 | 1.3554, 1.9442 | 10⁻⁴ | ln mbar | Numerical solution on a grid | Checked (2) |
| WLD-V2 | Spread after 400 readings of one class | 0.10006 | 0.10006 | 10⁻⁹ relative | none | Closed form | Checked |
| WLD-V3 | Median after four readings, forward against backward | 1.8286 | 1.8286 | 10⁻⁹ | ln mbar | Analytic | Checked |
| WLD-V4 | Truth inside the 90% range, 4,000 synthetic campaigns | 89.7 | 90 | 1.5 | % | Consistency | Checked |
| WLD-V5 | True Mach 2 height at Mars inside the band after flyby, probe, orbiter | 7.14 | 1.6 to 12.4, 2.5 to 11.8, 5.1 to 9.1 | Inside | km | Truth from AER-M3 | Checked (3) |
| WLD-V6 | Arrival-day flights inside the 90% band over 160 campaigns, after flyby, probe, orbiter | 98.8, 98.1, 88.8 | 90 | 85.0 to 94.4, the central 95% of a binomial | % | Consistency | **Missed** twice: the first two bands are too wide. Checked for the orbiter. |
| WLD-V7a | Two-explanation rule on the 18 values that set it, each left out in turn | 17 | 18 | 13.5 or more | count | [1], [2], [3] | **Fit** |
| WLD-V7b | The same rule on 20 other values from before 1951 | 17 | 18 | 16 or more, the 5% point of a binomial | count | [2], [3] | Checked |
| WLD-V7c | True Mars pressure inside the range before any flyby | Tail 5.0 | | 5 to 95 | % | [1] | **Fit**, and outside by a hair (4.97) |
| WLD-V8 | Highest gravity degree: Lunar Prospector, GRAIL, Mars Global Surveyor, Mars Reconnaissance Orbiter, Magellan | 72, 242, 57, 78, 87 | 100 [19], 420, 75, 120 [18], 120 (others unconfirmed) | 10% | degree | Published fields | **Missed** (5), 24 to 42% low |
| WLD-V9 | Chance marks per 1,000 readings; chance warnings per million | 0.97; 2.03 | 1; 2.00 | 10%; 15% | count | Analytic | Checked (2) |
| WLD-V10 | Height error between map points, $H$ = 0.6, 0.8, 0.95 | 0.341, 0.216, 0.100 | 0.343, 0.217, 0.101 | 2% | share of slope × spacing | Simulated surface | Checked (3) |
| WLD-V11 | Lunar Orbiter speed residuals if only degree 2 is believed | 0.13 | 0.1, three orders above 0.1 mm/s | 0.03 to 0.32 | m/s | [8] | Checked |
| WLD-V12 | Restarted estimates that hold the truth | 92.1 | 91.5 | 1.5 | % | Analytic | Checked |
| WLD-V13 | True mean ore grade inside the 90% range with 0, 1, 3, 10, 30 cores | 88.5, 91.5, 89.0, 86.8, 90.8 | 90 | 4 | % | Consistency | Checked (5) |
| WLD-V14a | True astronomical unit inside the 1951 range | Tail 73 | | 5 to 95 | % | [2], [4] | **Fit**: both published values helped set the rule |
| WLD-V14b | True Venus temperature inside the 1951 range | Tail 97 | | 5 to 95 | % | [6] | **Fit**, and outside |
| WLD-V15 | Correlation of the ore field at 100 and 200 m | 0.389, 0.114 | 0.368, 0.135 | 0.05 | none | Analytic | Checked (2) |
| WLD-V16 | Steps of the real sequence from 1955 to 2012 whose 90% range holds the true $R_n$ | 7 | 7 | 6 or more | count | [15], [26], [27], [28] | **Fit**: the biases were chosen with these results in view |
| WLD-V17 | Noise of the density from one day of drag tracking, 10 and 30 fixes, 4,000 simulated days | 21.6, 13.9 | 21.4, 14.0 | 10% | % | Closed form | Checked (2) |
| WLD-V18a | Probes warned within 7 days of the termination shock and of the heliopause by the daily test | 98.2, 100 | 100 | 5 | % | Synthetic wind | **Fit** (2): the rule was chosen with these results in view |
| WLD-V18b | False warnings of the daily test in 35 years of cruise, four channels | 0.14 | 0 | 1 | count | Synthetic wind | **Fit**, for the same reason |
| WLD-V19 | Crossing inside the 99% range, 300 campaigns: pressure known, shock crossed, heliopause crossed by an earlier probe, one year before | 99.7, 100, 97.7, 99.7 | 99 | 97.3 or more, which allows 8 misses | % | Consistency | Checked (4) |

The consistency cases show that the mathematics agrees with itself, not that the starting spreads are right. WLD-V7b and WLD-V11 are the tests against history. The bands of WLD-V6 are too wide after one or two visits because the starting daily spread (0.20) is twice that of the test atmosphere (0.10 at the ground, Tuned), and a single visit cannot correct it. The table of [3] was read from a machine scan with scrambled columns. One error in it, 470 for the 1943 mass of Venus, was assigned by elimination, and the count of 17 in WLD-V7b is the same with the other candidate.

**Targets for the real implementation**

| ID | Quantity | Expected | Tolerance | Venue |
|---|---|---|---|---|
| WLD-T1 | Fairness: exposure at the first warning, for a scripted vehicle with minimum instruments on the reference approach to every danger in the register | Below the harmful exposure | 10% of it or less | Headless mission |
| WLD-T2 | A rehearsal never reads a true value: replace the truth by nonsense and repeat | Same result | Identical to the bit | Component test |
| WLD-T3 | Same missions at different warp factors | Same estimates and warning times | 10⁻⁹ on estimates | Headless mission |
| WLD-T4 | Landings inside the 90% band, 200 full campaigns against document 04's real Mars weather | 90% | 85 to 97% | Headless mission |
| WLD-T5 | A start in 2026: quantities inside their 90% range | 90% | 85% or more | Component test |

## 9. What is uncertain or speculative

- **The starting spreads are mostly our judgment.** The published values of the masses, the astronomical unit and the Mars pressure are sourced. Radii, soil, wind, dust, Venus's pressure and the outer planets are not. A historian of the period should review the two starting tables.
- **The two-explanation rule rests mainly on planet masses.** It may be too kind or too harsh for other fields. Pluto shows that it can fail badly.
- **The offset of the 1951 upper-air belief** is known from one source at two heights [11]. Its shape between them is Tuned.
- **Entry probe, orbital sounder, mass spectrometer and neutron spectrometer accuracies** are Tuned. The Viking entry results exist in print and should replace the first of them.
- **Ore statistics below 1 km are invented.** No ice deposit off Earth has been drilled on a grid.
- **The tail of the heliosphere is Speculative** in document 08.
- **The readings of the heliosphere's size** rest on five published estimates. No probe has tested the reading from the falling wind speed, and it sets the width of the band in the last year.

## 10. Questions for other teams

None are open.

## 11. Sources

1. D. G. Rea, *The Atmosphere and Surface of Mars: A Selective Review*, [NASA CR 68136](https://ntrs.nasa.gov/api/citations/19660003685/downloads/19660003685.pdf), 1965. Mars pressures by all authors.
2. E. Rabe, *Derivation of fundamental astronomical constants from the observations of Eros*, [Astronomical Journal 55, 112](https://articles.adsabs.harvard.edu/pdf/1950AJ.....55..112R), 1950. Errors are probable errors.
3. W. J. Klepczynski, P. K. Seidelmann and R. L. Duncombe, [*The Masses of the Principal Planets*](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/4017D0BB55BAB01FACFB22355FD7319C/S0252921100028372a.pdf/the-masses-of-the-principal-planets.pdf), Celestial Mechanics 4, 1971. Errors are mean errors.
4. I. I. Shapiro, [*Radar Determinations of Planetary Motions*](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/488A11FCA7450D113449FCEC97659591/S0251107X00019726a.pdf/proceedings-of-the-joint-discussion-radar-determinations-of-planetary-motions.pdf), IAU joint discussion on the system of astronomical constants, about 1964.
5. G. M. Clemence, [*Masses of the Principal Planets*](https://cambridge.org/core/services/aop-cambridge-core/content/view/3C097511583BD2662593D8F9341CEDC0/S0251107X00030169a.pdf/proceedings_of_the_joint_discussion_masses_of_the_principal_planets.pdf), IAU joint discussion, about 1965.
6. [*Mariner 2 and its Legacy: 50 Years on*](https://arxiv.org/pdf/1302.3675), arXiv:1302.3675.
7. American Institute of Physics, [*Venus and Mars*, The Discovery of Global Warming](https://history.aip.org/climate/Venus.htm).
8. P. M. Muller and W. L. Sjogren, [*Consistency of Lunar Orbiter Residuals With Trajectory and Local Gravity Effects*](https://ntrs.nasa.gov/api/citations/19680024573/downloads/19680024573.pdf), JPL TR 32-1307, 1968.
9. [*Bizarre Lunar Orbits*](https://phys.org/news/2006-11-bizarre-lunar-orbits.pdf), NASA article reprinted by Phys.org, 2006.
10. [*Surveyor: Program Results*, NASA SP-184](https://www.nasa.gov/wp-content/uploads/static/history/alsj/NASA-SP-184.pdf), 1969.
11. O. E. Smith and H. B. Chenoweth, [*Range of Density Variability from Surface to 120 km Altitude*, NASA TN D-612](https://ntrs.nasa.gov/api/citations/20040003838/downloads/20040003838.pdf), 1961.
12. NASA Goddard, [Explorers 1 and 3](https://pwg.gsfc.nasa.gov/Education/wexp13.html).
13. [Chapter on the Explorer 1 data](https://muse.jhu.edu/books/9781587297205/9781587297205-16.pdf), Project MUSE, book 9781587297205.
14. NASA Goddard, [The Solar Wind: History](https://pwg.gsfc.nasa.gov/Education/whsolwi.html).
15. W. I. Axford and S. T. Suess, [The Heliosphere](https://web.mit.edu/space/www/voyager/voyager_science/helio.review/axford.suess.html).
16. J. M. Alvarez, [*Statistical Analysis of Meteoroid Penetration Data Including Effects of Cutoff*, NASA TN D-5668](https://ntrs.nasa.gov/api/citations/19700009702/downloads/19700009702.pdf), 1970.
17. [*Mars Orbiter Laser Altimeter: Experiment summary after the first year of global mapping of Mars*](https://authors.library.caltech.edu/27881), 2001. Abstract read.
18. NASA Goddard, [Mars Gravity Field: GMM-3](https://pgda.gsfc.nasa.gov/products/57).
19. S. W. Asmar and others, [*The Scientific Measurement System of the GRAIL Mission*](https://dspace.mit.edu/bitstream/1721.1/107472/1/11214_2013_Article_9962.pdf), Space Science Reviews 178, 2013.
20. A. J. Kliore, [*Radio Occultation Exploration of Mars*](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/E0916E95BD6A99AD3F4A4C9C84481528/S0074180900025523a.pdf/radio-occultation-exploration-of-mars.pdf), 1974.
21. NASA NSSDC, [Luna 3 image](https://nssdc.gsfc.nasa.gov/imgcat/html/object_page/lu3_27.html).
22. JSTOR Daily, [*The First Lunar Lander and the Great Moon Dust Debate*](https://daily.jstor.org/the-first-lunar-lander-and-the-great-moon-dust-debate).
23. [*The multi-scale nature of the solar wind*](https://arxiv.org/pdf/1902.03448), arXiv:1902.03448. Historical introduction.
24. W. N. Hess, T. J. Birmingham and G. D. Mead, [*Jupiter's Radiation Belts: Can Pioneer 10 Survive?*](https://ntrs.nasa.gov/api/citations/19740002671/downloads/19740002671.pdf), NASA X-641-73-347, 1973.
25. LCROSS result as cited in [document 11](11-off-world-industry.md), source 3 there.
26. W. I. Axford, [*The Interaction of the Solar Wind with the Interstellar Medium*](https://ntrs.nasa.gov/api/citations/19730002084/downloads/19730002084.pdf), an invited review of 1971, NASA. Puts the shock "somewhere in the region 50 to 100 AU".
27. B. A. Randall and J. A. Van Allen, [*Heliocentric radius of the cosmic ray modulation boundary*](https://www.osti.gov/biblio/7259398), 1986. Abstract read.
28. D. A. Gurnett, W. S. Kurth and E. C. Stone, [*The return of the heliospheric 2–3 kHz radio emission during solar cycle 23*](https://space.physics.uiowa.edu/~dag/publications/2003_TheReturnOfTheHeliospheric23kHzRadioEmissionDuringSolarCycle23_GRL.pdf), Geophysical Research Letters 30, 2003. Heliopause at 153 to 158 au, and the shock at 0.66 to 0.75 of that.
29. A. L. Binebrink, M. S. Radomski and M. V. Samii, [*Atmospheric Drag Model Calibrations for Spacecraft Lifetime Prediction*](https://ntrs.nasa.gov/api/citations/19900004123/downloads/19900004123.pdf), NTRS 19900004123.
