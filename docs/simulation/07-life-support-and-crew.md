# 07. Life support and crew

This document defines the air, water, food and waste that keep a crew alive, the spacesuits they work in, and the state of the crew themselves. It ends in one output that the rest of the game uses: a performance factor that changes how long tasks take and how often they go wrong.

**Main decisions**

| Decision | Reason |
|---|---|
| Cabin air is one mixed volume per compartment, plus a small local air pocket around each crew member (F1) | Full flow simulation is not needed to show a rising carbon dioxide gauge. The pocket keeps the one hazard that mixing hides: stale air around a sleeping person in weightlessness. |
| Crew metabolism drives everything, computed from activity and the Weir equation (F1) | It reproduces NASA's published daily oxygen and carbon dioxide totals within 1.5%, and Apollo 13's measured oxygen use within 4%. |
| Leaks, scrubbers and stocks use closed-form solutions within a step (F0 and F1) | Coast and Campaign then give the same answer as Live. The checked difference over 10 days is 0.05%. |
| Each crew member has a modeled body state of 34 values (F1) | Acceleration, fatigue, hypoxia, carbon dioxide, heat, decompression and long-term change all act through it. |
| Human limits taken from standards are kept apart from numbers we tuned | Much of human performance in space has no good public data. The game's technical display shows which is which. |

**Most important number:** a crew of four on a 900-day Mars mission needs about 31 t of supplies with no recycling and about 10 t with today's best recycling, and most of the 10 t is food. After that, the risk is no longer chemistry. It is whether the machines can be repaired before the reserve runs out: 300 kg of water lasts four people 20 days.

**About the sources.** Page access was limited while this was written. Values from pages that were read are cited by number. Values marked "(unconfirmed)" are widely quoted, but were not checked against an opened source, and must be checked before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees cabin pressure, oxygen, carbon dioxide, temperature, humidity, stocks in days remaining, each crew member's condition, and the reason behind every warning. The decisions these support are how much to carry, how much to recycle, how many spares to bring, when to sleep, when to go outside, when to turn back, and which hatch to close.

Owned here: cabin air, water, food, waste, crew health and performance, spacesuits, and the response to dose and gravity. The dose itself comes from document 08, component temperatures and power from document 06, hull holes and component failures from document 10, and settlement ledgers from document 11.

**Left out:** drug effects, individual genetics, microbial growth, lung mechanics, lighting color, and any personality or psychiatric diagnosis. None of them would change a decision enough to justify the invented data. Noise is reduced to one term.

## 2. Fidelity decisions

| Effect | Level | Label | Error left behind |
|---|---|---|---|
| Metabolism by activity | F1 | Established | 5% on daily totals. Real people vary by about ±30% with body size (table in CRW-M1). |
| Cabin air | F1 | Established | Local differences outside the pocket model are lost |
| Local air pocket | F1 | Tuned | Factor of 2 on the exchange flow |
| Leaks and depressurization | F1 | Established | Constant temperature. A very fast depressurization starts up to 1.4 times faster than modeled. |
| Life-support machines | F1 | Established, sizes unconfirmed | Internal cycling of adsorption beds is averaged out |
| Fire | F1 | Tuned | Order of magnitude on growth rate; the energy balance is good |
| Hypoxia | F1 | Established table, unconfirmed | About ±50% between individuals |
| Acceleration | F2 for head-to-foot, F1 otherwise | Established and Tuned | About ±1 g |
| Fatigue and body clock | F1 | Established form, constants unconfirmed | About 5 percentage points |
| Decompression sickness | F1 | Tuned | Factor of 2 on risk |
| Bone, muscle, vision | F1 | Tuned | Factor of 2 between individuals |
| Partial gravity | F0 | **Speculative** | Unknown. No one has lived for months at Mars or Moon gravity. |
| Team dynamics | F0 | Tuned | Not a prediction |

## 3. Models

Gas properties, $R$ and $g_0$ are from [constants](reference/constants.md). Molar masses in g/mol: O₂ 31.998, N₂ 28.013, CO₂ 44.010, H₂O 18.015, H₂ 2.016. Partial pressures of carbon dioxide are given in mmHg because every operational limit uses it: 1 mmHg = 133.322 Pa.

### CRW-M1 Metabolism

Each crew member has an activity, and each activity has a metabolic power $P$ in W. NASA's reference crew member (82 kg) and the 5th and 95th percentile crew members [1]:

| Activity | 5th percentile, W | Reference, W | 95th percentile, W |
|---|---|---|---|
| Sleep | 61 | 88 | 102 |
| Awake, ordinary work | 96 | 139 | 161 |
| Resistive exercise | 240 | 347 | 403 |
| Aerobic exercise | 590 | 968 | 1442 |

Exercise machines absorb part of this as work: 132 W aerobic and 39 W resistive for the reference case [1]. The rest is heat. The default long-mission day is 8 h sleep, 0.5 h aerobic, 1 h resistive and 14.5 h ordinary work. This schedule is inferred, because it is the one that reproduces the source's daily total.

Gas exchange uses the Weir equation [2] with respiratory quotient $q$ (moles of CO₂ made per mole of O₂ used, 0.87 for a normal diet):

$$\dot n = \frac{P}{(16490 + 4630\,q)\cdot 22.414}, \qquad \dot m_{O_2} = \dot n\,M_{O_2}, \qquad \dot m_{CO_2} = q\,\dot n\,M_{CO_2}$$

with $\dot n$ in mol/s, the two coefficients in J per liter at 0 °C and 1 atm, 22.414 in L/mol, and $M$ in kg/mol. The reference person at ordinary work uses 34.8 g/h of oxygen and makes 41.7 g/h of carbon dioxide.

**Heat and evaporated water.** Heat leaves the body as sensible heat (convection and radiation) up to a limit, and the remainder evaporates water:

$$\dot Q_s = k_s\,(307 - T_{cab}), \qquad \dot Q_l = P - P_{device} - \dot Q_s, \qquad \dot m_{evap} = \dot Q_l / 2.43\times10^6$$

$T_{cab}$ is cabin temperature in K. $k_s = 6.08$ W/K was fitted to the long-mission total at 22 °C (295 K). If $\dot Q_l$ would exceed 800 W (Tuned) or would be negative, the difference goes into body heat storage (CRW-M13).

**Food and metabolic water** follow from mass balance, so that the loop closes exactly. Per kg of oxygen used, the body oxidizes 0.632 kg of dry food and makes 0.435 kg of water. Dry food carried is 0.62 kg per person-day, of which about 0.1 kg is not digested (unconfirmed). Urine is 1.5 kg/day and fecal water 0.1 kg/day (unconfirmed). With 0.7 kg/day of water in food (unconfirmed), the reference crew member must drink 2.47 kg/day, which agrees with NASA's minimum of 2.5 L/day [3].

State: activity code and fraction of the day per activity. Longest step 10 s. Valid from 50 to 1600 W per person; outside that, clip the power and raise a warning.

### CRW-M2 Cabin atmosphere

Each pressurized compartment is one volume $V$ (m³) at temperature $T$ (K), holding masses $m_i$ of O₂, N₂, CO₂, H₂O and CO, plus one trace-contaminant index. For each species:

$$\frac{dm_i}{dt} = G_i - k_i m_i, \qquad m_i(t+\Delta t) = \frac{G_i}{k_i} + \left(m_i(t) - \frac{G_i}{k_i}\right)e^{-k_i\Delta t}$$

$G_i$ (kg/s) is the sum of crew output, machine output and inflow from neighbors. $k_i$ (1/s) is the sum of removal rates proportional to concentration: scrubber, leak and outflow to neighbors. Use $m_i + G_i\Delta t$ when $k_i\Delta t < 10^{-12}$. The amount removed in the step is $m_i(t) + G_i\Delta t - m_i(t+\Delta t)$, divided between sinks in proportion to their share of $k_i$. This keeps mass to rounding error at any step size. $G_i$ may be negative, as it is for oxygen; the event solver stops the step before any $m_i$ reaches zero.

Pressure is $p = \sum_i m_i R T / (M_i V)$. Between open compartments, a fan or natural exchange moves $\dot V_{ex}$ (m³/s) each way: 0.07 m³/s with the hatch fan on, 0.005 m³/s with an open hatch and no fan (both Tuned). A pressure difference across an open hatch is equalized in one step.

**Humidity.** Saturation pressure is $p_{sat} = 611.2\,\exp\left(17.62\,t/(243.12+t)\right)$ Pa with $t$ in °C (standard Magnus form, unconfirmed). Water vapor above saturation at the coldest wall condenses within the step onto a wall-water store. Standing water for more than a few days raises the electrical fault rate in document 10.

**Trace contaminants.** One index $I = \sum_j C_j/C_{limit,j}$ covers all of them. It rises by 0.01 per person-day per 100 m³ with no filter (Tuned) and falls through the filter bed. $I > 1$ causes symptoms. Carbon monoxide is separate because fire makes it.

**Air temperature** receives $\dot Q_s$, equipment heat and the wall exchange that document 06 supplies in HEAT.

**Normal limits:** cabin pressure 34.5 to 103 kPa [3] (an earlier NASA brief gives 26.2 kPa as the lower bound [4]); pressure change no faster than 13.5 psi/min (93 kPa/min) [3]; oxygen partial pressure 145 to 155 mmHg [3]; at least 30% diluent gas [3]; carbon dioxide averaged over one hour no more than 3 mmHg [3]; 18 to 27 °C and 25 to 75% humidity [3].

State: 8 values per compartment. Step 1 s in Live.

### CRW-M3 Local air pocket

In weightlessness warm air doesn't rise, so exhaled carbon dioxide stays around a person unless a fan moves it. Each crew member breathes from a pocket of volume $V_z$ that exchanges air at $Q_z$ (m³/s) with the compartment. The pocket uses the CRW-M2 equation with $k = Q_z/V_z$. Its steady excess is

$$\Delta p_{CO_2} = \frac{\dot m_{CO_2} R T}{M_{CO_2} Q_z}$$

| Situation | $V_z$, m³ | $Q_z$, L/s | Result |
|---|---|---|---|
| Ventilated, ordinary work | 1 | 10 | 0.48 mmHg above the cabin |
| Ventilated sleep station | 2 | 10 | 0.31 mmHg above the cabin |
| Sleep station, fan failed, weightless | 2 | near 0 | rises 5.5 mmHg every hour |

$Q_z$ values are Tuned. When the fan is off, use $Q_z = 0.3 + 3\sqrt{g/g_0}$ L/s, where $g$ is local gravity in m/s². The first term is body movement and the second is natural convection. A failed fan in a sleep station therefore becomes a headache within an hour and a danger overnight, while the main cabin gauge still reads normal. A carbon dioxide sensor in the station or an alarm on the fan current catches it.

### CRW-M4 Leaks and depressurization

Air leaves through a hole at the speed of sound while the outside pressure is below 0.528 of the inside pressure (choked flow):

$$\dot m = C_d A\,p\,\Psi\sqrt{\frac{M}{R T}}, \qquad \Psi = \sqrt{\gamma}\left(\frac{2}{\gamma+1}\right)^{\frac{\gamma+1}{2(\gamma-1)}} = 0.6847$$

$C_d = 0.8$ for a ragged hole (Tuned), $A$ is hole area in m², $\gamma = 1.4$, and $M = 0.02897$ kg/mol. For a higher outside pressure $p_e$, with $r = p_e/p > 0.528$:

$$\dot m = C_d A\,p\sqrt{\frac{M}{RT}}\sqrt{\frac{2\gamma}{\gamma-1}\left(r^{2/\gamma} - r^{(\gamma+1)/\gamma}\right)}$$

In vacuum at constant temperature the pressure falls exponentially: $p = p_0 e^{-t/\tau}$ with $\tau = V/(199.2\,C_dA)$ at 295 K. The time to any pressure is $\tau\ln(p_0/p)$, so displays and the warp logic get exact event times. All species leave in proportion to their mass.

Time from sea-level pressure to 550 mmHg (the level at which Mir's crew would have had to leave) and to loss of consciousness, with no action taken and no oxygen mask:

| Volume | 5 mm hole | 10 mm hole | 20 mm hole | 50 mm hole |
|---|---|---|---|---|
| 10 m³ (capsule) | 17 min / 49 min | 4.3 min / 15 min | 1.1 min / 4.7 min | 10 s / 60 s |
| 100 m³ (module) | 2.9 h / 6.5 h | 43 min / 1.8 h | 11 min / 33 min | 1.7 min / 6.9 min |
| 400 m³ (station) | 11.5 h / 25 h | 2.9 h / 6.5 h | 43 min / 1.8 h | 6.9 min / 22 min |

The second figure uses CRW-M5. The ISS leak of 3.7 lb/day (1.68 kg/day) reported in 2024 [5] corresponds to a hole only 0.36 mm across at 1 atm. Real slow leaks are therefore a stock problem. Fast ones are a hatch problem.

### CRW-M5 Hypoxia

Inspired oxygen pressure is $p_I = x_{O_2}(p - 47)$ in mmHg, where 47 mmHg is water vapor in the airway. A debt $H$ accumulates as

$$\frac{dH}{dt} = \frac{1}{t_u(p_I)} \quad\text{for } p_I < 69.7 \text{ mmHg}, \qquad \frac{dH}{dt} = -\frac{H}{60\ \text{s}} \text{ above that}$$

At $H = 1$ the crew member loses consciousness and can no longer act. $t_u$ is the time of useful consciousness. Interpolate $\ln t_u$ linearly in $p_I$; clamp at the last row.

| Equivalent altitude in air, ft | 18,000 | 22,000 | 25,000 | 28,000 | 30,000 | 35,000 | 40,000 | 43,000 and above |
|---|---|---|---|---|---|---|---|---|
| $p_I$, mmHg | 69.7 | 57.4 | 49.2 | 41.9 | 37.4 | 27.6 | 19.6 | 15.7 and below |
| $t_u$, s (unconfirmed) | 1500 | 600 | 240 | 165 | 90 | 45 | 18 | 10.5 |

If the pressure fell by more than 30 kPa in less than 10 s, halve $t_u$ (unconfirmed). Breathing pure oxygen by mask uses $x_{O_2}=1$. Below 47 mmHg (6.3 kPa) body fluids can vaporize, and a crew member without a suit is lost if pressure is not restored within 90 s (unconfirmed). Pressure restored sooner gives recovery with an illness state (CRW-M18).

### CRW-M6 Airlocks

Air lost per cycle is $\Delta m = p_r V_{al} M/(RT)$, where $p_r$ is the pressure at which the pump stops and the rest is vented. A 4.5 m³ airlock (unconfirmed) loses 5.4 kg if simply vented, 0.73 kg if pumped down to 13.8 kPa, and 0.18 kg if pumped to 3.4 kPa. Pumping to 13.8 kPa takes about 1.7 MJ at 30% efficiency (Tuned). Hatches will not open against a difference above 0.5 kPa (Tuned). On the Moon and Mars every cycle also brings in dust, which document 04 supplies and which loads filters and seals. A suitport (a suit docked to the outside of the hull) removes most of that loss. Its status is Studied.

### CRW-M7 Life-support machines

Every machine works at

$$\dot m = \min\left(\text{demand},\ c\,\dot m_{max},\ \text{limit of its inputs}\right)$$

with $c$ the condition from HEALTH. Scrubbers also scale with concentration: $\dot m_{CO_2} = c\,K\,p_{CO_2}$, up to $\dot m_{max}$. $K$ is set so that one four-person unit holds 2.0 mmHg when four people each make 1.04 kg/day: 1.8×10⁻⁷ kg/(s·Pa).

| Technology | Status | What it does, per person-day | Power | Consumed | Failure behavior |
|---|---|---|---|---|---|
| Lithium hydroxide canister | Flown | Removes 1.04 kg CO₂ with 1.51 kg LiOH at 75% use (1.75 kg with packaging, unconfirmed). Theoretical limit is 0.919 kg CO₂ per kg. | Fan only | Canisters | Capacity ends quietly; CO₂ then rises. Shape matters: canisters must fit other vehicles. |
| Molecular sieve (zeolite beds) | Flown | Removes CO₂, returns water | About 215 W per person (unconfirmed) | None; valves wear | Dust and valve faults reduce $c$; loss of vacuum or heat stops it |
| Amine swing bed | Flown | Removes CO₂ and water vapor to vacuum | Low | Loses water | Loses water even when healthy |
| Water electrolysis | Flown | 0.92 kg water → 0.82 kg O₂ + 0.10 kg H₂ | 212 W at 1.85 V per cell | Water | Hydrogen in the cabin or fouled cells stop it. Stored oxygen covers the gap. |
| Oxygen candles | Flown | Emergency oxygen from solid chlorate | None | Candles | Runs hot; fire risk |
| Sabatier reactor | Flown | CO₂ + 4H₂ → CH₄ + 2H₂O. Hydrogen from electrolysis reduces 54% of the CO₂ and returns 0.46 kg water | Small, gives off heat | Hydrogen | Stops when either gas stops |
| Methane pyrolysis or Bosch reactor | Ground-tested | Recovers more or all of the hydrogen | High | Carbon removal | Carbon clogs it |
| Water recovery (distillation, filtration, brine drying) | Flown | Total recovery 93 to 94%, then 98% with the brine processor, shown on ISS in 2023 [6] | About 100 W per person (unconfirmed) | Filters | Precipitates and pump wear; recovery drops, brine accumulates |
| Plants for food and air | Ground-tested in closed chambers [7]; **Speculative** as a full spacecraft system | Food, O₂ and CO₂ together | About 5.6 kW of lighting for all food (Tuned: 2.5% electricity to food energy) | Nutrients, spares, labor | Crop loss takes weeks to recover. Never the only oxygen source. |

Electrolysis power follows from $4FV_{cell}/M_{O_2}$ with $F = 96485$ C/mol: 17.9 MJ/kg of oxygen at the ideal 1.48 V, 22.3 at 1.85 V.

**Canisters.** Apollo 13's lunar module primary canister was rated for 41 person-hours at 520 Btu per person-hour [8], which is 1.87 kg of CO₂. The crew used it for 82 person-hours [8] and made about 3.0 kg of CO₂ in that time at their low resting rate, and the CO₂ reading was allowed to reach 14.9 mmHg [8]. The canister model removes CO₂ at $\dot V_f\,\eta$, with fan flow $\dot V_f$ = 0.01 m³/s and efficiency $\eta$ = 1 up to the rated load, falling linearly to zero at 1.28 times the rating. The 1.28 is fitted so that the reading reaches 14.9 mmHg after 27.3 h in 17 m³ of cabin (volume unconfirmed), assuming that the peak came on the primary canister, which the report does not state. It is Tuned and is not a validation. The result does not depend on the fan flow. The same curve puts the secondary canister at 1.4 mmHg after its 8.5 h. The adapter the crew and ground built to use the square command module canisters then kept the reading between 0.1 and 1.8 mmHg [8]. The game models canister shape, and lets the player build an adapter.

### CRW-M8 Water, food and waste ledger

Stocks are exact between events. NASA's planning figure is about one gallon (3.8 kg) of water per person-day for drinking, food preparation and hygiene [6]. For recovery fraction $\epsilon$:

$$w_{net} = w_{use} + w_{elec} - \epsilon\,(w_{use} + w_{food} + w_{met}) - w_{sab}$$

All terms are in kg per person-day: use 3.8, water electrolyzed for oxygen 0.92, water in food 0.70, metabolic water 0.36, and Sabatier water 0.46.

| System | Net water needed, kg per person-day |
|---|---|
| 93.5% recovery, no Sabatier | +0.18 |
| 98% recovery, no Sabatier | −0.04 |
| 98% recovery with Sabatier | −0.50 (a surplus) |

At 98% the water in ordinary food covers the losses and even the oxygen supply. Food then becomes the main stock.

Lack of water: body-water deficit $D_w$ (fraction of body mass) impairs from 2%, incapacitates at 10% and is fatal at 15% (unconfirmed). Lack of food: energy deficit reduces strength after about two weeks and is fatal after about 60 days (unconfirmed).

**900-day Mars example, crew of four.** Without recycling: oxygen in tanks 3.8 t, water 14.4 t, food 6.5 t, lithium hydroxide 6.3 t, total 31.0 t. With 98% water recovery and Sabatier: food 6.5 t, equipment 2.5 t, spares 0.6 t (10% of equipment mass per year), and reserves of 300 kg each of water and oxygen, total 10.2 t. Equipment and spares masses are Tuned. The 300 kg water reserve lasts 20 days at normal use and 30 days at a 2.5 kg ration, so spares and repair time decide the mission, and document 10 sets the failure rates.

### CRW-M9 Fire

A fire's heat release $\dot Q$ (W) grows as $\dot Q = \dot Q_0\,(1 + t/t_g)^2\,\phi$ with $\dot Q_0 = 1$ kW and $t_g = 60$ s (Tuned). It is limited by oxygen, because burning gives about 13.1 MJ per kg of oxygen for most materials [9] (unconfirmed). The spread multiplier is

$$\phi = \left(\frac{x_{O_2}}{0.21}\right)^2\left(\frac{p}{101.3\ \text{kPa}}\right)^{2/3}$$

| Cabin | Oxygen | Pressure | $\phi$ |
|---|---|---|---|
| ISS | 21% | 101.3 kPa | 1.0 |
| Shuttle before spacewalks (unconfirmed) | 26.5% | 70.3 kPa | 1.2 |
| Proposed exploration cabin (unconfirmed) | 34% | 56.5 kPa | 1.8 |
| Pure oxygen in flight, Apollo (unconfirmed) | 100% | 34.5 kPa | 11 |
| Pure oxygen above 1 atm, on the ground (unconfirmed) | 100% | 115 kPa | 25 |

Without airflow in weightlessness, $\phi$ falls to 0.1 (Tuned), so the first crew action is to cut ventilation and power to the area. A fire goes out below about 15% oxygen (Tuned), when the crew vents the compartment, or when extinguisher gas reaches 30% of the volume (Tuned). Each MJ released in a sealed 10 m³ cabin raises pressure by 40 kPa and burns 0.076 kg of oxygen. The model adds 0.05 kg of carbon monoxide per kg of oxygen burned (Tuned).

On January 27, 1967, a fire during a ground test took the lives of Virgil Grissom, Edward White and Roger Chaffee. The cabin held nearly pure oxygen above atmospheric pressure, and the hatch opened inward. Raising a 10 m³ cabin from 16.7 psia (115 kPa) to its reported burst pressure of 29 psia (200 kPa) (unconfirmed) needs only 2.1 MJ, about 1% of the oxygen aboard. The game uses this to show the player why cabin gas on the pad, material choice and hatch design matter. It never re-creates the event as a mission.

### CRW-M10 Spacesuits and surface work

| Suit | Pressure | Use |
|---|---|---|
| Apollo A7L | 3.75 psia (25.9 kPa) (unconfirmed) | Lunar surface |
| Shuttle and ISS EMU | 4.3 psia (29.6 kPa) (unconfirmed) | Orbit |
| Sokol launch and entry | 5.8 psi [4] | Cabin backup |
| Orlan | 5.8 psia (40 kPa) (unconfirmed) | Orbit |
| Variable-pressure exploration suit | Up to 8.2 psia (56.5 kPa) (unconfirmed) | Studied |

Suit stores fall at rates set by metabolic power, using CRW-M1. Water for cooling evaporates by sublimation: $\dot m_w = (P + P_{eq} + Q_{env})/2.50\times10^6$, with equipment heat $P_{eq} = 100$ W and environment heat $Q_{env}$ from document 06. At a 270 W average (unconfirmed for Apollo and ISS), stores of 0.55 kg oxygen, 3.6 kg water and 0.65 kg CO₂ capacity (unconfirmed) last 7.1, 6.8 and 8.0 h, so cooling water runs out first.

**Walk-back rule.** A crew member on foot must be able to return on what is left, at 400 W and 1 m/s (Tuned), with 30 minutes in reserve. After 4 h at 270 W this allows 5.5 km. The game shows the limit as a circle that shrinks as time passes, and refuses a planned traverse that exceeds it unless the player overrides the rule. A rover failure is tested against this distance.

**A suit puncture** loses 0.66 kg/h of oxygen through a 2 mm hole and 2.7 kg/h through 4 mm. A 1.2 kg emergency supply (unconfirmed) covers them for 108 and 27 minutes. This decides how far from an airlock work is allowed.

**Hands.** Fatigue $F$ rises as $dF/dt = (e - 0.15)/1200$ s⁻¹ when effort $e$ (fraction of maximum grip) exceeds 0.15, and falls with a time constant of 900 s otherwise. Gloves at 29.6 kPa multiply $e$ by 1.5, at 40 kPa by 1.8 and at 56.5 kPa by 2.2. All Tuned. $F > 0.5$ doubles manual task times.

### CRW-M11 Decompression sickness

Dissolved nitrogen leaves the body slowly while the crew breathe oxygen. For a tissue with a 360-minute half-time (unconfirmed):

$$P_t = P_{N_2,in} + (P_{t0} - P_{N_2,in})\,2^{-t/360}, \qquad TR = P_t/p_{suit}$$

$P$ in psia, $t$ in minutes. Nitrogen inspired is ambient nitrogen partial pressure. Risk is $1/(1+e^{-7(TR-1.90)})$, Tuned to give about 20% at $TR = 1.70$. Serious cases are 25% of that, which matches NASA's figure of under 20% for a 5.8 psi suit after sea-level air [4]: the model gives 17% (fitted, not a check).

| Preparation, then suit pressure | $TR$ | Risk |
|---|---|---|
| Sea-level air, no preparation, 4.3 psia | 2.70 | near certain |
| Sea-level air, 4 h of oxygen, 4.3 psia | 1.70 | 20% |
| 10.2 psia with 26.5% oxygen, 75 min of oxygen, 4.3 psia | 1.51 | 6% |
| 8.2 psia with 34% oxygen, 15 min of oxygen, 4.3 psia | 1.22 | 1% |
| Sea-level air, no preparation, 8.2 psia | 1.42 | 3% |

Exercise during preparation divides the half-time by 1.5 (Tuned). Symptoms start 0.5 to 6 h after depressurization (Tuned), with impairment 0.2, or 0.8 for serious cases. Returning to cabin pressure clears 90% of cases within 2 h (Tuned).

### CRW-M12 Acceleration

**Head to foot (+Gz).** Blood pressure at the eye falls by the weight of the blood column above the heart:

$$p_{eye} = p_{heart} + B - \rho_b\, a\, h$$

with $\rho_b = 1060$ kg/m³, $h = 0.30$ m and $p_{heart} = 120$ mmHg (unconfirmed), so each g costs 23.4 mmHg. $a$ is acceleration in m/s², and $B$ is compensation in mmHg: it builds to 20 with a 10 s time constant, plus 25 for a pressure suit or straining (Tuned), minus 15 after months in weightlessness (Tuned). Vision narrows below 50 mmHg (3.0 g without compensation), fails below 20 mmHg (4.3 g), and consciousness is lost after 5 s below zero (5.1 g). NASA reports blackout at 4 to 6 g after about 5 s [10].

**Other axes.** An exposure $E$ grows as $dE/dt = 1/t_e$ and decays with a 120 s time constant below 1.5 g. At $E = 1$ the person cannot act.

$$t_e = 1800\ \text{s}\cdot (n_{ref}/n)^4$$

$n$ is load in g. For +Gz, whichever of the two models acts first applies. $n_{ref}$ is 3.0 for chest to back (+Gx, lying in a couch), 2.5 for −Gx, 2.0 for +Gz, 1.2 for −Gz and 1.5 for ±Gy, and is multiplied by 0.8 after more than 30 days in weightlessness. All Tuned. A couch gives 112 s at 6 g and 36 s at 8 g. NASA's own limit tables could not be read and should replace this curve (CRW-Q1).

**Landing impact.** Use the Brinkley dynamic response model, one damped spring per axis ($\omega$ = 62.8, 58.0, 52.9 rad/s; damping 0.20, 0.09, 0.224 for x, y, z, unconfirmed), and require NASA's combined risk $\beta \le 1.0$ for low risk [10]. Document 03 supplies seat acceleration in LOAD.

**Vibration.** Reading and fine control degrade above 0.2 g RMS at 0.5 to 80 Hz (Tuned): $d_{vib} = \min(0.8,\ a_{rms} - 0.2)$ with $a_{rms}$ in g. Before launch, motion between 0.1 and 0.5 Hz stays below 0.05 g RMS [10].

### CRW-M13 Fatigue, body clock, heat

**Fatigue** uses the form of the SAFTE model [11], which adds a sleep reservoir $S$ (0 to 2880 units), a body-clock term $c$ and a waking term. Awake, $dS/dt = -0.5$ units/min. Asleep, $dS/dt = \min(4.4,\ -0.55c + 0.0026243(2880 - S))$. With $h$ the local clock hour:

$$c = \cos\frac{2\pi(h-18)}{24} + 0.5\cos\frac{4\pi(h-21)}{24}, \qquad E_f = \frac{100S}{2880} + \left(7 + 5\,\frac{2880-S}{2880}\right)c - 5e^{-0.04\,t_a/s}$$

$E_f$ is effectiveness in percent, $t_a$ is minutes since waking (the last term applies for 120 min), and $s$ is the last sleep intensity. All constants are unconfirmed. Results: 87% after 16 h awake, 77% averaged over 17 to 19 h, 69% after 24 h, and a mean of 89% on six hours of sleep a night compared with 95% on eight. Body clock moves at most 1 h per day toward the schedule (Tuned), so launch times and shift changes matter.

**Heat storage** $q_s$ in kJ/kg is heat produced minus heat lost, divided by body mass. NASA limits it to between −4.1 and +4.7 kJ/kg [3]. Impairment is $0.1(q_s/4.7)^2$, reaching 40% at twice the limit. The crew member collapses at 15 kJ/kg (Tuned).

### CRW-M14 Carbon dioxide and noise

Carbon dioxide impairment uses the one-hour average $C$ in mmHg in the pocket (CRW-M3): $d_{CO_2} = C^2/(C^2 + 40^2)$ (Tuned). This gives 0.6% at 3 mmHg, 1.5% at 5, 12% at 15 and 50% at 40. Headache probability rises with exposure, as crews reported on ISS [12], and is $\min(0.5,\ 0.02\,(C_7 - 2.5))$ per day, where $C_7$ is the 7-day average in mmHg (Tuned). A headache is an impairment of 0.05 for 12 h. Above 76 mmHg for 5 minutes the person loses consciousness (unconfirmed). Continuous noise above 65 dBA at the sleep station reduces reservoir gain by 20% (Tuned).

### CRW-M15 Weightless adaptation

Space motion sickness affects about two in three first-time flyers (unconfirmed). Draw severity once per flight: none 33%, mild 30%, moderate 24%, severe 13%, with impairments 0, 0.05, 0.15 and 0.35. It fades exponentially with a 24 h time constant. No spacewalk is scheduled in the first 72 h.

Long-term losses all have one form. For hip bone density:

$$\frac{dB}{dt} = -r(1 - c_x x)\,\Lambda(g)\left(1 - \frac{B}{B_{max}}\right)$$

$B$ is fraction lost, $r = 1.5\%$ per month (unconfirmed), $x$ is exercise compliance from 0 to 1, $c_x = 0.75$ and $B_{max} = 40\%$ (Tuned). Losses after 6, 12 and 30 months are 8, 14 and 27% without exercise, and 2.2, 4.3 and 9.8% with it. In normal gravity bone returns with a time constant of 3 years (Tuned). Aerobic capacity and muscle strength use the same form with $B_{max} = 25\%$ and $r = 25\%$ per month, and return with a 45-day time constant (Tuned). Lost strength multiplies the grip effort in CRW-M10. Fluid loss of about 10% (Tuned) causes faintness on return to gravity. Drinking salted fluid before landing halves it.

Vision change (SANS, swelling at the back of the eye) appears in some long-duration crew. The model starts it with probability 25% per year after the first 60 days, and it reduces near vision by up to 10% (Tuned).

**Partial gravity is Speculative.** $\Lambda(g) = (1 - g/g_0)^p$ for $g < g_0$, else 0. Nobody knows $p$. The default is 1, and the campaign may choose 0.5 (pessimistic) or 3 (optimistic). On Mars that is 79%, 62% or 24% of the weightless loss. On the Moon it is 91%, 84% or 58%.

### CRW-M16 Rotating habitats

Spin gravity is $a = \omega^2 r$, with $\omega$ in rad/s and $r$ in m.

| Spin | Radius for 1 g | Radius for Mars gravity | Head-to-foot drop at 1 g | Sideways push walking at 1 m/s | Head turn that reaches 2 rad/s² |
|---|---|---|---|---|---|
| 2 rpm | 224 m | 85 m | 0.8% | 4% | 9.5 rad/s |
| 3 rpm | 99 m | 38 m | 1.8% | 6% | 6.4 rad/s |
| 4 rpm | 56 m | 21 m | 3.2% | 9% | 4.8 rad/s |
| 6 rpm | 25 m | 9.4 m | 7.3% | 13% | 3.2 rad/s |

NASA limits sustained cross-coupled rotation to 2 rad/s² [10], and turning the head at $\omega_h$ in a spinning habitat produces $\omega\,\omega_h$. Discomfort is $d_{rot} = 0.3(1-A)\min(1, (\omega/0.42)^2)$, where adaptation $A$ grows to 1 with a 5-day time constant up to 4 rpm and to 0.5 at 6 rpm (Tuned). Large rotating habitats have status Studied, and long-term human response to them is Speculative.

### CRW-M17 Response to radiation

Document 08 supplies dose per crew member in DOSE. This document turns it into effects. For acute whole-body dose $D$ (Gy-equivalent to blood-forming organs, summed over 24 h and decaying with a 3-day time constant, Tuned), the probability of an effect is a log-normal curve:

$$P = \tfrac{1}{2}\left[1 + \operatorname{erf}\left(\frac{\sigma\ln(D/D_{50})}{\sqrt 2}\right)\right]$$

| Effect | $D_{50}$, Gy-Eq | $\sigma$ | Timing |
|---|---|---|---|
| Vomiting | 2.0 | 2.0 | 2 to 24 h |
| Death without medical care | 3.5 | 5.5 | 20 to 60 days |
| Death with full care | 6.5 | 5.5 | 20 to 60 days |

All unconfirmed. At 1 Gy-Eq, 8% vomit and nobody dies. Limits used for planning are 250 mGy-Eq in 30 days and a career limit of 600 mSv (both unconfirmed, CRW-Q2). Career dose adds 5% lifetime fatal cancer risk per sievert (unconfirmed), shown as a number and never drawn as an in-game death.

### CRW-M18 Illness, injury and team

Medical events are Poisson draws per person: minor 3 per year, moderate 0.4, serious 0.06 (all unconfirmed), multiplied by hazard factors from the other models. A crew of four over 900 days expects 0.59 serious events, a 45% chance of at least one. Each event has a treatment requirement (skill, equipment, days off) that the player's medical kit either meets or does not.

Team cohesion $X$ moves toward a target with a 60-day time constant. The target is 0.8, minus 0.2 if there is under 25 m³ of living space per person, minus 0.1 if the communication delay exceeds 5 minutes, minus 0.2 times the fraction of days with over 10 h of work, plus 0.1 after a completed mission objective, clipped to 0.2 to 1.0 (all Tuned). Its impairment is $0.1(1 - X)$. A 520-day isolation study reported lower activity and disturbed sleep in some crew members [13] (unconfirmed). The game reports effects on the team, never a diagnosis of a person.

### CRW-M19 Performance factor

Each impairment $d_i$ is from 0 to 1, and each task type has a weight $w_i$ (0 for a factor that doesn't matter to it):

$$PF = \prod_i (1 - w_i d_i), \qquad t_{task} = \frac{t_{nominal}}{\max(PF, 0.05)}$$

Fatigue uses $d = 1 - E_f/100$. Hypoxia uses $d = y^4/(y^4+90^4)$, where $y = 149 - p_I$ mmHg (Tuned): 8% at 10,000 ft and 37% at 18,000 ft. An unconscious person has $PF = 0$ and does no tasks.

The chance that an action is done wrong follows the SPAR-H method for human reliability [14], with nominal error rates of 0.001 for actions and 0.01 for diagnosis (unconfirmed):

$$f = \min\left(100,\ e^{6.44(1-PF)}\right), \qquad P_{err} = \frac{P_0 f}{P_0(f-1)+1}$$

6.44 is Tuned so that $PF = 0.75$ gives five times the nominal rate. Example: a pilot awake 19 h with 5 mmHg CO₂ and moderate motion sickness has $PF = 0.61$, takes 1.6 times as long, and makes 12 errors per thousand actions instead of 1. In Live the player flies with their own hands, and $PF$ affects displays, crew tasks and autopilot settings that a crew member makes. It never adds noise to the player's controls.

### CRW-M20 Record of loss

Injury and death are reported plainly: name, time, cause, and the chain of events behind it. For each crew member the simulation keeps the last 50 state-limit crossings, the active impairments, and the actions that would have changed the outcome with the time each was still available. The review screen shows this after any serious event. There are no body or injury depictions.

## 4. Behavior under time warp

| Regime | What changes |
|---|---|
| Live and Fast | Everything as above. Acceleration and hypoxia run every 0.1 s while acceleration exceeds 1.5 g or cabin pressure falls faster than 1 kPa/min. |
| Coast | Closed forms over steps up to 600 s. Crew follow a repeating daily schedule. Averages come from the mean metabolic rate; the daily CO₂ peak is computed once by solving the 24 h periodic cycle. |
| Campaign | Daily ledgers for stocks. Fatigue, CO₂ and heat are replaced by their steady daily values. Bone, dose and medical draws use day steps. |

The peak matters in small cabins. With a mean of 2.05 mmHg, exercise raises the peak to 3.9 mmHg in 25 m³, 3.2 in 100 m³ and 2.4 in 400 m³, which can cross the 3 mmHg limit.

Hand-offs conserve each gas mass, water, food and the nitrogen in tissue. Coast is not allowed while pressure is falling at more than 1% per hour, a fire is burning, a suit is in use, or $H > 0$. Events are solved in closed form: pressure limits from the exponential in CRW-M4, stock exhaustion by division, dose limits by document 08. Random draws use one key per crew member, hazard and day, so warping can't change them.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Gravity, dust | |
| FLUID | Tank contents | Gas, water, food, waste flows; cabin pressure |
| HEAT | Wall and equipment heat | Crew sensible and latent heat |
| POWER | Supply | Machine demand and priority |
| DOSE | Dose per crew member | |
| LOAD | Seat acceleration | |
| HEALTH | Condition, holes | Machine wear |
| COMMAND | Schedule, valves, hatch states | |
| **CREW** (proposed) | | $PF$ per task type, incapacitation, suit state, alarms |

No existing packet carries crew performance. Until one is agreed, it travels as crew entries in HEALTH.

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Compartment | 8, plus 2 while burning | 150 | 1 s |
| Air pocket | 2 per person | 30 | 1 s |
| Machine | 4 | 40 | 10 s |
| Crew member | 34 | 400 | 10 s, or 0.1 s for acceleration and hypoxia |
| Suit in use | 6 | 80 | 1 s |

Four vehicles with 4 crew, 5 compartments and 10 machines each need about 1,000 values. With every crew member on the 0.1 s step they need about 70,000 operations per second. Models use exp, ln, sqrt, powers, sine and cosine from the shared math library. Nothing iterates. The background fleet uses the Campaign ledger: 12 values per crew and one update per day.

The 34 values for a crew member are: sleep reservoir, last sleep intensity, time awake and clock phase (4); hypoxia debt, blood-pressure compensation and acceleration exposure (3); heat storage, water deficit and energy deficit (3); tissue nitrogen, one-hour CO₂ and 7-day CO₂ (3); hand fatigue (1); motion sickness severity and amount (2); bone, aerobic capacity, strength, fluid loss and vision (5); spin adaptation (1); acute, 30-day and career dose (3); illness type, severity and time left (3); activity and compartment (2); exercise compliance and individual multiplier (2); team cohesion and latest performance factor (2).

## 7. Limits passed to the failure model

| Quantity | Limit |
|---|---|
| Cabin oxygen partial pressure | Below 145 mmHg warning, below 100 mmHg inspired emergency |
| CO₂, one-hour average | 3 mmHg warning, 15 mmHg emergency |
| Hatch pressure difference to open | 0.5 kPa |
| Pressure change rate | 93 kPa/min |
| Trace index | 1.0 |
| Condensed water on a wall | 0.5 kg/m² (Tuned) |
| Heat storage | −4.1 to +4.7 kJ/kg |
| Impact risk $\beta$ | 1.0 |
| Unprotected exposure below 6.3 kPa | 90 s (unconfirmed) |

## 8. Validation

Run [`checks/check_07_crew.py`](checks/check_07_crew.py). It takes about 4 seconds.

| Case | Test | Computed | Published | Result |
|---|---|---|---|---|
| CRW-V1 | Daily energy from the activity table, long and short missions (MJ) | 12.78, 12.03 | 12.778, 12.027 [1] | PASS (1%). Same source as the inputs, so a consistency check. |
| CRW-V2 | Daily O₂ and CO₂ from the Weir equation, long mission (kg) | 0.889, 1.064 | 0.90, 1.08 [1] | PASS (5%) |
| CRW-V2 | Same, short mission (kg) | 0.837, 1.002 | 0.84, 1.01 [1] | PASS (5%) |
| CRW-V3 | Evaporated water, short mission (kg) | 2.26 | 2.27 [1] | PASS (5%). $k_s$ was fitted to the long mission only. |
| CRW-V4a | Apollo 13 crew oxygen use, no exercise (lb/h) | 0.202 | 0.21 [8] | PASS (5%) |
| CRW-V4b | Apollo 13 oxygen used in 82 h, including reported cabin leaks (lb) | 19.9 | 20.3 [8] | PASS (5%) |
| CRW-V5 | Mir, 1997: minutes to 550 mmHg | 36.8 | about 28 [15] | **MISS** (+31%, limit 10%) |
| CRW-V6 | Stepped leak against closed form (Pa) | 49,460 | 49,460 | PASS (0.01%) |
| CRW-V7 | Blackout threshold in +Gz (g) | 4.3 | 4 to 6 [10] | PASS. The tolerance is the published range. |
| CRW-V8 | Mass balance over 10 days | 3×10⁻¹² | 0 | PASS (10⁻⁹) |
| CRW-V9 | CO₂ removed and O₂ used in 10 days, Coast against Live (kg) | 42.08, 35.57 | 42.09, 35.57 | PASS (0.1%) |

**The Mir miss.** On June 25, 1997, a Progress cargo ship struck the Spektr module. The crew closed its hatch about 11 minutes later, and pressure settled near 690 mmHg from 760 in a station of about 380 m³ [15]. Fitting the hole to that drop gives an effective area of 2.8 cm², and the model then predicts 36.8 minutes from impact to 550 mmHg. The published estimate is about 28 minutes. The source does not say whether that was counted from impact or from hatch closure. From hatch closure, the model gives 25.8 minutes. We do not choose the convenient reading. The case stays a miss until the original pressure record is found.

**Targets** (need the real implementation or a source not yet read): CRW-V10 Apollo and ISS spacewalk metabolic rates [16]; CRW-V11 Apollo 11 cabin pressure, suit stores used and time outside; CRW-V12 ISS consumables per person-day over one year; CRW-V13 Skylab crew oxygen, water and body-mass changes; CRW-V14 fatigue against 17 to 19 h awake, which is reported as comparable to 0.05% blood alcohol [17] (unconfirmed; the model gives 77% effectiveness, which is not counted as a pass); CRW-V15 ISS headache reports against cabin CO₂ [12]; CRW-V16 NASA Twins Study changes over 340 days [18]; CRW-V17 Soyuz 11.

**Soyuz 11.** On June 30, 1971, cosmonauts Georgy Dobrovolsky, Vladislav Volkov and Viktor Patsayev died when their cabin lost pressure before entry. Accounts often give the opening as 1 mm across. In a 4 m³ cabin that would take about 7 hours to lose most of its air. The reported loss in about two minutes (unconfirmed) needs an effective opening of about 25 mm. The case will be built from the investigation record, not from the popular figure. Its lesson in the game is that crews wear pressure suits for launch, docking and entry.

## 9. What is uncertain or speculative

- **Speculative:** partial-gravity health, long-term life in rotating habitats, and plants as a spacecraft's main life support.
- **Tuned:** every impairment curve in CRW-M12 to CRW-M19, fire growth, decompression risk, team cohesion, and equipment and spares mass.
- **Unconfirmed:** the consciousness table, fatigue constants, dose-response values, suit pressures and stores, medical rates, and bone-loss rate. These have the largest effect on outcomes and should be checked first.
- Individuals differ by about as much as most of these effects. Each crew member gets fixed multipliers from the campaign seed (standard deviation 15%, Tuned), shown to the player.

## 10. Questions for other teams

- **CRW-Q1 (own action):** replace the acceleration endurance curve with the NASA-STD-3001 limits and the Artemis limit tables [19].
- **CRW-Q2 (08):** is the career dose limit owned by 08 or 07? We assume 08 defines it and we apply it.
- **CRW-Q3 (03):** can LOAD include seat acceleration at the 1 ms contact step? Landing-impact response needs it.
- **CRW-Q4 (06):** do you own cabin air temperature, or only the walls? We assume we own the air and you give us wall temperature and heat.
- **CRW-Q5 (10):** do you accept condensed water, carbon monoxide and trace index as failure inputs?
- **CRW-Q6 (04):** what mass of dust per airlock cycle should we use for the Moon and Mars?
- **CRW-Q7 (11):** should settlement ledgers call CRW-M1 and M8 directly, or keep their own per-person averages?
- **CRW-Q8 (05):** where is $PF$ applied to tasks that an autopilot would otherwise do?

## 11. Sources

Opened and read:

1. NASA, *ICES 2021 metabolic paper*, NTRS 20205010692, 2021. https://ntrs.nasa.gov/api/citations/20205010692/downloads/ICES-2021_Metabolic_Paper-Final.pdf. Read through an extraction that labeled daily totals "g/min". Energy content shows they are kg/day.
3. NASA Office of the Chief Health and Medical Officer, *OCHMO-TB-002, Environmental Control and Life Support Systems*, 2023. https://www.nasa.gov/wp-content/uploads/2023/12/ochmo-tb-002-eclss.pdf
4. NASA OCHMO, *Decompression mishaps and launch, entry and abort suits*, technical brief, 2021. https://www.nasa.gov/wp-content/uploads/2023/03/decompression-mishaps-and-lea-suit-technical-brief-ochmo.pdf
6. NASA, M. Gaskill, *NASA Achieves Water Recovery Milestone on International Space Station*, 2023. https://www.nasa.gov/missions/station/iss-research/nasa-achieves-water-recovery-milestone-on-international-space-station
8. NASA, *Apollo 13 Mission Report*, 1970, section 6.7. https://www.nasa.gov/wp-content/uploads/static/history/alsj/a13/A13_MissionReport.pdf
10. NASA OCHMO, *Acceleration*, technical brief. https://www.nasa.gov/sites/default/files/atoms/files/acceleration_technical_brief_ochmo.pdf
15. S. Ellis, *Collision in space*, NASA Ames. https://hsi.arc.nasa.gov/publications/Ellis_collision_in_space.pdf

Seen in search results only, not read:

2. Weir formula. https://pmc.ncbi.nlm.nih.gov/articles/PMC1392602
5. ISS leak at 3.7 pounds per day, Business Today, 2024. https://businesstoday.in/visualstories/news/leak-now-at-3-7-pounds-per-day-nasa-warns-of-worsening-5-year-issue-on-iss-is-astronaut-safety-at-risk-176151-04-10-2024. NASA's Inspector General report is IG-24-020: https://oig.nasa.gov/wp-content/uploads/2024/09/ig-24-020.pdf
7. *Establishment of a closed artificial ecosystem to ensure human long-term survival on the moon*, bioRxiv, 2021. https://www.biorxiv.org/content/10.1101/2021.01.12.426282.full.pdf
9. NIST, *Estimation of Rate of Heat Release by Means of Oxygen Consumption Measurements*. https://nvlpubs.nist.gov/nistpubs/sp958-lide/html/280-282.html
11. US Patent 6579233, *System and method for evaluating task effectiveness based on sleep pattern*. https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6579233
12. *Relationship between carbon dioxide levels and reported headaches on the International Space Station*. https://ntrs.nasa.gov/api/citations/20140003857/downloads/20140003857.pdf
13. Mars 520-day simulation, crew sleep and activity, PNAS, 2013. https://pmc.ncbi.nlm.nih.gov/articles/PMC3574912
14. US NRC, *The SPAR-H Human Reliability Analysis Method*, NUREG/CR-6883, 2005. https://www.nrc.gov/reading-rm/doc-collections/nuregs/contract/cr6883
16. NASA TN D-7883, metabolic rates on Apollo. https://www.nasa.gov/wp-content/uploads/static/history/alsj/tnD7883Metabolic.pdf
17. Williamson and Feyer, sleep deprivation and alcohol, 2000. https://pmc.ncbi.nlm.nih.gov/articles/PMC1739867
18. *The NASA Twins Study*, Science, 2019. https://pubmed.ncbi.nlm.nih.gov/30975860/
19. NASA TM-20205008196, Artemis sustained acceleration limits. https://www.nasa.gov/wp-content/uploads/2023/03/tm-20205008196.pdf

The NASA Life Support Baseline Values and Assumptions Document (NTRS 20210024855, 2022) could be opened only as far as its table of contents, so none of its values are used. https://ntrs.nasa.gov/citations/20210024855
