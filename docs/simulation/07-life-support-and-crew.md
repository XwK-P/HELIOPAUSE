# 07. Life support and crew

This document defines the air, water, food and waste that keep a crew alive, the spacesuits they work in, and the state of the crew themselves. It ends in one output that the rest of the game uses: a performance factor that changes how long tasks take and how often they go wrong.

**Main decisions**

| Decision | Reason |
|---|---|
| Cabin air is one mixed volume per compartment, plus a small local air pocket around each crew member (F1) | Full flow simulation is not needed to show a rising carbon dioxide gauge. The pocket keeps the one hazard that mixing hides: stale air around a sleeping person in weightlessness. |
| Crew metabolism drives everything, computed from activity and the Weir equation (F1) | It reproduces the published daily oxygen and carbon dioxide totals within 3%, and Apollo 13's measured oxygen use within 4%. |
| Leaks, scrubbers and stocks use closed-form solutions within a step (F0 and F1) | Coast and Campaign then give the same answer as Live. A 10-day run flown as 2 days Live, 6 days Coast and 2 days Live differs from the same run entirely in Live by at most 0.08% on every stock. |
| Each crew member has a modeled body state of 74 values (F1) | Acceleration, fatigue, hypoxia, carbon dioxide, heat, decompression and long-term change all act through it. |
| Human limits come from the crew health standard, and the numbers we tuned are kept apart from them | Much of human performance in space has no good public data. The game's technical display shows which is which. |
| Nothing about a person is drawn during a flight | Tolerances and the exposure at which a medical event occurs are fixed when a crew member joins, so they can be screened for, and warping cannot change them. |

**Most important number:** a crew of four on a 900-day Mars mission needs about 34 t of supplies with no recycling and about 13 t with today's best recycling, two thirds of it food. After that the risk is no longer chemistry but repair: 300 kg of water lasts four people 20 days, or 16 if it is also feeding the oxygen machine.

Values marked "(unconfirmed)" are widely quoted but were not found in an opened source, and must be checked before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees cabin pressure, oxygen, carbon dioxide, temperature, humidity, stocks in days remaining, each crew member's condition, and the reason behind every warning. These support the decisions of how much to carry, how much to recycle, how many spares to bring, when to sleep, when to go outside, when to turn back, and which hatch to close.

Owned here: cabin air and its temperature, water, food, waste, crew health and performance, spacesuits, every crew limit including the career dose limit, and the response to dose and gravity. Dose comes from [document 08](08-space-weather-and-radiation.md), wall temperature and heat from [9](06-thermal-and-power.md), hull holes and component condition from [6](10-failures-and-reliability.md), seat and touchdown acceleration from [2](03-structures-and-mass.md) and [10](09-surface-contact-and-landing.md), dust carried in through an airlock from [10](09-surface-contact-and-landing.md), and settlement ledgers from [11](11-off-world-industry.md).

**Left out,** with the error each leaves: drug effects, genetics, microbial growth, lung mechanics and lighting color, none of which would change a decision enough to justify the invented data; any personality or psychiatric diagnosis; cooling of the cabin gas during a fast depressurization, which makes a very fast leak start up to 1.4 times faster than modeled; toxic releases such as ammonia coolant or propellant vapor carried in after a spacewalk, which would act like the trace-contaminant index at ten times the rate; food spoilage and vitamin loss, worth a few percent of the food mass on a 900-day mission; and decay of medical skill between uses. Noise is reduced to one term.

## 2. Fidelity decisions

| Effect | Level | Label | Error left behind |
|---|---|---|---|
| Metabolism by activity | F1 | Established | 3% on daily totals. Real people vary by about ±30% with body size (table in CRW-M1). |
| Body heat balance | F1 | Established form, Tuned bounds | Vasomotor range and maximum sweat rate within a factor of about 1.5 |
| Cabin air, and the local air pocket | F1 | Established, pocket flow Tuned | Local differences outside the pocket are lost; factor of 2 on the pocket flow |
| Leaks and depressurization | F1 | Established | Constant temperature (see "Left out") |
| Life-support machines | F1 | Established, sizes unconfirmed | Internal cycling of adsorption beds is averaged out |
| Fire | F1 | Tuned | Order of magnitude on growth rate; the energy balance is good |
| Hypoxia | F1 | Established table | About ±50% between individuals |
| Sustained acceleration | F2 for head-to-foot, F1 otherwise | Measured limits, Established physiology | Limits are for a restrained adult; body types vary |
| Landing impact | F1 | Established limits, Tuned injury classes | Valid for a person held in a stiff seat; injuries from a loose limb or the suit itself are left out |
| Fatigue and body clock | F1 | Established form, constants unconfirmed | About 5 percentage points |
| Decompression sickness, bone, muscle, vision | F1 | Tuned | Factor of 2 on the share of cases and between individuals |
| Partial gravity | F0 | **Speculative** | Unknown. No one has lived for months at Mars or Moon gravity. |
| Team dynamics | F0 | Tuned | Not a prediction |

## 3. Models

Gas properties, $R$ and $g_0$ are from [constants](reference/constants.md). Molar masses in g/mol: O₂ 31.998, N₂ 28.013, CO₂ 44.010, H₂O 18.015, H₂ 2.016, CO 28.010. Partial pressures of carbon dioxide are given in mmHg because every operational limit uses it: 1 mmHg = 133.322 Pa. The reference cabin is 297 K (24 °C), the condition the metabolic source used.

### CRW-M1 Metabolism

Each crew member has an activity with a metabolic power $P$ in W. The reference crew member is 82 kg, and the outer columns are the spread between individuals [1]:

| Activity | 5th percentile, W | Reference, W | 95th percentile, W |
|---|---|---|---|
| Sleep | 61 | 88 | 102 |
| Awake, ordinary work | 96 | 139 | 161 |
| Resistive exercise | 240 | 348 | 403 |
| Aerobic exercise | 590 | 969 | 1443 |

Exercise machines absorb part of this as work: 132 W aerobic and 39 W resistive for the reference case [1]. The rest is heat. The published long-mission day is 8 h sleep, 0.5 h aerobic exercise, 1 h resistive exercise, 3 h recovery at the ordinary-work rate and 11.5 h ordinary work, which is 8 h sleep, 1.5 h exercise and 14.5 h work [1]. The short day drops the resistive hour.

Gas exchange uses the Weir equation [12] with respiratory quotient $q$, the moles of CO₂ made per mole of O₂ used, 0.86 for a normal diet [2]:

$$\dot n = \frac{P}{(16490 + 4630\,q)\cdot 22.414}, \qquad \dot m_{O_2} = \dot n\,M_{O_2}, \qquad \dot m_{CO_2} = q\,\dot n\,M_{CO_2}$$

with $\dot n$ in mol/s, the coefficients in J per liter at 0 °C and 1 atm, 22.414 in L/mol and $M$ in kg/mol. At ordinary work the reference person uses 34.9 g/h of oxygen and makes 41.2 g/h of carbon dioxide.

**Heat.** Heat leaves the body as sensible heat from the skin, as evaporated water, and as work into an exercise machine. Skin is held at 307 K (34 °C), so sensible heat is $\dot Q_s = k_s\,(307 - T_{cab})$ with $T_{cab}$ the cabin air temperature in K. The conductance $k_s$ is the body's main control: it rests at $k_{ref} = 7.30$ W/K, fitted to the published sensible and latent split at 24 °C, and vasomotor control moves it between $k_{min} = 3.0$ W/K (constricted, clothed) and $k_{max} = 12$ W/K (dilated, light clothing), both Tuned. Evaporation has a floor and a ceiling:

$$\dot Q_{l,min} = 25\ \text{W}, \qquad \dot Q_{l,max} = c_e\,\left(p_{sat}(307) - \phi\,p_{sat}(T_{cab})\right)$$

The floor is the water the airway always loses (0.885 kg/day [2]). The ceiling is the most that can evaporate into air of relative humidity $\phi$, with $c_e = 0.194$ W/Pa (Tuned): 799 W at 24 °C and 40% humidity but only 513 W at 27 °C and 75%, which is why humidity, not temperature alone, decides heat stress. Saturation pressure is $p_{sat} = 611.2\,\exp\left(17.62\,t/(243.12+t)\right)$ Pa with $t$ in °C (standard Magnus form, unconfirmed).

Each step the body first tries $k_{ref}$; if more heat must go than evaporation can carry, $k_s$ rises toward $k_{max}$, and if less, it falls toward $k_{min}$. If the balance still does not close in the cold, shivering adds up to 350 W of metabolic heat (Tuned), which also raises oxygen and food use. Whatever remains changes stored heat (CRW-M13). So a sleeping crew member is in balance at 18 °C, shivers at 29 W and burns a third more oxygen at 3 °C, which is the Apollo 13 condition, and during resistive exercise at 35 °C and 75% humidity gains 4.8 kJ/kg an hour and crosses the hot limit within the hour.

**Food and metabolic water** follow from mass balance, so the loop closes exactly. The published reference day [2] is the single baseline used throughout this document:

| Interface | kg per person-day | Interface | kg per person-day |
|---|---|---|---|
| Oxygen used | 0.895 | Urine water | 1.420 |
| Carbon dioxide made | 1.085 | Fecal water | 0.101 |
| Food solids, no packaging | 0.800 | Respired and perspired water | 2.946 |
| Water drunk and used in food | 3.217 | Solids out (fecal, urine, skin) | 0.120 |
| Water in food | 0.760 | Food energy | 12.778 MJ |
| Metabolic water | 0.490 | Food as supplied, with packaging | 2.39 |

Of the food solids, 0.120 kg leaves as solid waste, so 0.680 kg is oxidized. Per kg of oxygen the body therefore oxidizes 0.760 kg of dry food and makes 0.547 kg of water, which reproduces the published 0.490 kg of metabolic water exactly, and water in equals water out at 4.467 kg/day. Of the 3.217 kg, 2.00 kg is drunk, 0.5 kg prepares food and 0.717 kg covers the extra sweat of the exercise day [2]; the standard's minimum is 2.5 L/day [3].

State: activity code and fraction of the day per activity. Longest step 10 s. Valid from 50 to 1600 W per person; outside that, clip and warn.

### CRW-M2 Cabin atmosphere

Each pressurized compartment is one volume $V$ (m³) at temperature $T$ (K) holding masses $m_i$ of O₂, N₂, CO₂, H₂O, CO and extinguisher gas, plus a trace-contaminant index and a wall-water store. For each species:

$$\frac{dm_i}{dt} = G_i - k_i m_i, \qquad m_i(t+\Delta t) = \frac{G_i}{k_i} + \left(m_i(t) - \frac{G_i}{k_i}\right)e^{-k_i\Delta t}$$

$G_i$ (kg/s) is the sum of crew output, machine output and inflow from neighbors. $k_i$ (1/s) is the sum of removal rates proportional to concentration: scrubber, leak and outflow to neighbors. Use $m_i + G_i\Delta t$ when $k_i\Delta t < 10^{-12}$. What the step removed, $m_i(t) + G_i\Delta t - m_i(t+\Delta t)$, is divided between sinks in proportion to their share of $k_i$, which keeps mass to rounding error at any step size. $G_i$ may be negative, as it is for oxygen, and the event solver stops the step before any $m_i$ reaches zero.

Pressure is $p = \sum_i m_i R T / (M_i V)$. Between open compartments, a fan or natural exchange moves $\dot V_{ex}$ (m³/s) each way: 0.07 m³/s with the hatch fan on, 0.005 m³/s with an open hatch and no fan (both Tuned). A pressure difference across an open hatch is equalized in one step.

**Linked compartments.** The closed form is exact for one volume with a constant source, but treating a neighbor's inflow as constant over a long step is not: with two 10 m³ compartments and the hatch fan running, a 600 s step makes the contents swap back and forth instead of mixing, because the lagged form only decays while $\Delta t < 0.69\,V/\dot V_{ex}$, which is 99 s here. Live and Fast steps are short enough that this cannot arise. In Coast and Campaign, compartments joined by an open hatch or a running fan are merged into one volume for the step, which is what mixing does anyway, and split again in proportion to volume on return to Live. Compartments with the hatch shut are solved separately and exchange nothing.

**Humidity.** Water vapor above saturation at the coldest wall condenses within the step onto the wall-water store, and standing water for more than a few days raises the electrical fault rate in document 10.

**Trace contaminants and carbon monoxide.** One index $I = \sum_j C_j/C_{limit,j}$ covers the trace contaminants. It rises by 0.01 per person-day per 100 m³ with no filter and falls at 0.3 of the filter's air flow times its single-pass efficiency, 0.9 when the bed is fresh and falling to zero at twice its rated load (all Tuned). $I > 1$ causes symptoms. Carbon monoxide is tracked separately because fire makes it and only a catalytic burner or venting removes it; it is monitored over 5 to 1000 ppm by volume [3], its impairment is $d_{CO} = \min(1,\ \text{ppm}/400)$ (Tuned), and 50 ppm for one hour is the action level (unconfirmed).

**Air temperature** receives $\dot Q_s$, equipment heat and the wall exchange that document 06 supplies in HEAT: the air is ours, the walls are 06's.

**Normal limits** [3], beyond those in section 7: cabin pressure above 34.5 kPa and at most 103 kPa, at least 30% diluent gas, 18 to 27 °C and 25 to 75% humidity for health and 20 to 25 °C and 30 to 60% for performance, dust below 3 mg/m³ total and 1 mg/m³ respirable, and lunar dust below 0.3 mg/m³.

State: 9 values per compartment. Step 1 s in Live.

### CRW-M3 Local air pocket

In weightlessness warm air does not rise, so exhaled carbon dioxide stays around a person unless a fan moves it. Each crew member breathes from a pocket of volume $V_z$ that exchanges air at $Q_z$ (m³/s) with the compartment. Crew output enters the pocket and reaches the compartment only through that flow, so nothing is lost. The pocket uses the CRW-M2 equation with $k = Q_z/V_z$, giving a plateau above the compartment of

$$\Delta p_{CO_2} = \frac{\dot m_{CO_2} R T}{M_{CO_2} Q_z}, \qquad \text{reached with time constant } V_z/Q_z$$

| Situation | $V_z$, m³ | $Q_z$, L/s | Plateau above the cabin | Time constant |
|---|---|---|---|---|
| Ventilated, ordinary work | 1 | 10 | 0.48 mmHg | 1.7 min |
| Ventilated sleep station | 2 | 10 | 0.31 mmHg | 3.3 min |
| Sleep station, fan failed, weightless | 2 | 0.3 | 10.2 mmHg | 1.9 h |
| Sleep station, fan failed, Moon | 2 | 1.5 | 2.0 mmHg | 22 min |
| Sleep station, fan failed, Mars | 2 | 2.1 | 1.4 mmHg | 16 min |

$Q_z$ values are Tuned. With the fan off, $Q_z = 0.3 + 3\sqrt{g/g_0}$ L/s, the first term body movement and the second natural convection in local gravity $g$. A failed fan in a weightless sleep station therefore raises the pocket 5.5 mmHg in the first hour and settles near 10 mmHg above the cabin: a headache and about 8% impairment, not an emergency, while the main cabin gauge still reads normal. A sensor in the station or an alarm on the fan current catches it. The standard requires 4.6 to 36.6 m/min of air movement in occupied space for this reason [3].

### CRW-M4 Leaks and depressurization

Air leaves through a hole at the speed of sound while the outside pressure is below 0.528 of the inside pressure (choked flow):

$$\dot m = C_d A\,p\,\Psi\sqrt{\frac{M}{R T}}, \qquad \Psi = \sqrt{\gamma}\left(\frac{2}{\gamma+1}\right)^{\frac{\gamma+1}{2(\gamma-1)}} = 0.6847$$

$C_d = 0.8$ for a ragged hole (Tuned), $A$ is hole area in m², $\gamma = 1.4$, and $M = 0.02897$ kg/mol. For a higher outside pressure $p_e$, with $r = p_e/p > 0.528$:

$$\dot m = C_d A\,p\sqrt{\frac{M}{RT}}\sqrt{\frac{2\gamma}{\gamma-1}\left(r^{2/\gamma} - r^{(\gamma+1)/\gamma}\right)}$$

In vacuum at constant temperature the pressure falls exponentially: $p = p_0 e^{-t/\tau}$ with $\tau = V/(199.9\,C_dA)$ at 297 K, and the time to any pressure is $\tau\ln(p_0/p)$, so displays and the warp logic get exact event times. All species leave in proportion to their mass. Time from sea-level pressure to 550 mmHg, the level at which Mir's crew would have had to leave, and to the point where the crew can no longer act, with no action taken and no mask:

| Volume | 5 mm hole | 10 mm hole | 20 mm hole | 50 mm hole |
|---|---|---|---|---|
| 10 m³ (capsule) | 17 min / 50 min | 4.3 min / 15 min | 1.1 min / 4.7 min | 10 s / 60 s |
| 100 m³ (module) | 2.9 h / 7.0 h | 43 min / 1.9 h | 11 min / 33 min | 1.7 min / 6.9 min |
| 400 m³ (station) | 11.4 h / 26 h | 2.9 h / 7.0 h | 43 min / 1.9 h | 6.9 min / 22 min |

The second figure uses CRW-M5. A design allowance of 0.09 kg/day per module [2] is a hole 0.08 mm across, and the ISS leak reported in 2024 at 3.7 lb/day (1.68 kg/day, unconfirmed) is 0.36 mm; the Inspector General's report confirms a rising leak in the Service Module transfer tunnel held at the highest level of risk [4]. Slow leaks are a stock problem, fast ones a hatch problem.

### CRW-M5 Hypoxia

Inspired oxygen pressure is $p_I = x_{O_2}(p - 47)$ in mmHg, where 47 mmHg is water vapor in the airway. Below 149 mmHg performance falls through the hypoxia term of CRW-M19, and below 127 mmHg the exposure breaks the health limit [3]. Below 69.7 mmHg a debt $H$ accumulates toward loss of consciousness:

$$\frac{dH}{dt} = \frac{f}{t_u(p_I)},\quad f = \min\left(1,\ \frac{69.7 - p_I}{10}\right)\ \text{for } p_I < 69.7\ \text{mmHg}, \qquad \frac{dH}{dt} = -\frac{H}{60\ \text{s}}\ \text{above that}$$

The ramp $f$ keeps the rate continuous at the top of the table, instead of jumping from no debt to unconsciousness in 25 minutes over a tenth of a mmHg. At $H = 1$ the crew member loses consciousness; because the table is time of useful consciousness, purposeful action stops a little earlier. Interpolate $\ln t_u$ linearly in $p_I$ and clamp at the last row.

| Equivalent altitude in air, ft | 18,000 | 22,000 | 25,000 | 28,000 | 30,000 | 35,000 | 40,000 | 43,000 and above |
|---|---|---|---|---|---|---|---|---|
| $p_I$, mmHg | 69.7 | 57.4 | 49.2 | 41.9 | 37.4 | 27.6 | 19.6 | 15.7 and below |
| $t_u$, s [19] | 1500 | 600 | 240 | 165 | 90 | 45 | 18 | 10.5 |

The values are the middles of the ranges in the FAA's table. If the pressure fell by more than 30 kPa in less than 10 s (Tuned), halve $t_u$, but not below 10.5 s: the FAA gives half the time after a rapid loss of pressure and no further cut at the greatest heights [19]. Breathing pure oxygen by mask uses $x_{O_2}=1$. Below 47 mmHg (6.3 kPa) body fluids can vaporize, and a crew member without a suit is lost if pressure is not restored within 90 s. A NASA compendium gives that as the longest survival time to plan with, drawn from tests on animals, and about 10 s of useful consciousness [21]. Pressure restored sooner gives recovery with an illness state (CRW-M18).

### CRW-M6 Airlocks

Air vented per cycle is $\Delta m = p_r V_{al} M/(RT)$, with $p_r$ the pressure at which the pump stops. Pumping the rest back against cabin pressure $p_0$ costs, isothermally and at pump efficiency $\eta$,

$$W = \frac{p_0 V_{al}}{\eta}\left[(1-r) - r\ln\frac{1}{r}\right], \qquad r = \frac{p_r}{p_0}$$

which tends to $p_0 V_{al}/\eta$ as $r$ goes to zero, not to infinity. Hatches will not open against a difference above 0.5 kPa (Tuned). For an airlock for two, of 4.25 m³ with 3.7 m³ of free air once both are inside [2], and with pump efficiency 30% (Tuned):

| Technology | Status | Air lost per cycle | Pump work |
|---|---|---|---|
| Vent and repressurize | Flown | 4.40 kg | none, and fastest |
| Pump to 13.8 kPa, then vent | Flown | 0.60 kg | 0.22 MJ ideal, 0.74 MJ real |
| Pump to 3.4 kPa, then vent | Ground-tested | 0.15 kg | 0.32 MJ ideal, 1.07 MJ real, slow |
| Suitport, suit docked outside the hull | Studied | 0.1 to 0.2 kg | small, and keeps most dust outside |

**Dust.** Every cycle on the Moon or Mars brings in a mass $m_{in}$ with a share $s_f$ finer than 10 µm, from SRF-M14 in [document 09](09-surface-contact-and-landing.md) through GROUND. The fine share becomes airborne and the rest is swept up. Cabin dust follows $V\,dC/dt=s_f m_{in}\,\dot n-\eta_f\dot V_f C$, with $\dot n$ cycles per second, fan flow $\dot V_f$ and filter efficiency $\eta_f=0.99$. At rest after each cycle all of the fine share ends in the filter. A filter's pressure drop doubles for each 50 g it holds, the fan's power rises with it, and it needs changing at 150 g (all Tuned). Two people making brushed cycles on the Moon bring 0.11 kg each time, of which 6.6 g is fine, so one filter lasts about 23 cycles. The limits on cabin dust are in CRW-M2.

### CRW-M7 Life-support machines

Every machine works at

$$\dot m = \min\left(\text{demand},\ c\,\dot m_{max},\ \text{limit of its inputs}\right)$$

with $c$ the condition from HEALTH. Scrubbers also scale with concentration: $\dot m_{CO_2} = c\,K\,p_{CO_2}$, up to $\dot m_{max}$. $K$ is set so that one four-person unit holds 2.0 mmHg when four people each make 1.085 kg/day: $K = 1.88\times10^{-7}$ kg/(s·Pa).

| Technology | Status | What it does, per person-day | Power | Failure behavior |
|---|---|---|---|---|
| Lithium hydroxide canister | Flown | Removes 1.085 kg CO₂ with 1.57 kg LiOH at 75% use, 1.83 kg with packaging; the theoretical limit is 0.919 kg CO₂ per kg | Fan only | Capacity ends quietly and CO₂ then rises. Shape matters: canisters must fit other vehicles. |
| Molecular sieve (zeolite beds) | Flown | Removes CO₂, returns water | 215 W per person (unconfirmed) | Dust and valve wear reduce $c$; loss of vacuum or heat stops it |
| Amine swing bed | Flown | Removes CO₂ and water vapor to vacuum | 100 W per person (unconfirmed) | Loses water even when healthy |
| Water electrolysis | Flown | 1.008 kg water → 0.895 kg O₂ + 0.113 kg H₂ | 231 W at 1.85 V per cell | Hydrogen in the cabin or fouled cells stop it; stored oxygen covers the gap |
| Oxygen candles | Flown | Emergency oxygen from solid chlorate | None | Runs hot; fire risk |
| Sabatier reactor | Flown | CO₂ + 4H₂ → CH₄ + 2H₂O; the hydrogen from electrolysis reduces 57% of the CO₂ and returns 0.50 kg water | Small, gives off heat | Stops when either gas stops |
| Methane pyrolysis or Bosch reactor | Ground-tested | Recovers more or all of the hydrogen | 400 W per person (unconfirmed) | Carbon clogs it |
| Water recovery (distillation, filtration, brine drying) | Flown | Recovers 93 to 94%, or 98% with the brine processor, shown on ISS in 2023 [9] | 100 W per person (unconfirmed) | Precipitates and pump wear cut recovery; brine accumulates |
| Plants for food and air | Ground-tested in chambers (unconfirmed), **Speculative** as a spacecraft's main supply | Food, O₂ and CO₂ together | 6.3 kW of lighting for a wheat diet, 8.2 kW for a mixed diet ([document 11](11-off-world-industry.md)) | Crop loss takes weeks to recover; never the only oxygen source |

Electrolysis power follows from $4FV_{cell}/M_{O_2}$ with $F = 96485$ C/mol: 17.9 MJ/kg of oxygen at the ideal 1.48 V, 22.3 at 1.85 V.

**Canisters.** Apollo 13's lunar module primary canister was rated for 41 person-hours at 520 Btu per person-hour [5], which is 1.86 kg of CO₂. The crew used it for 82 person-hours, and the reading was allowed to reach 14.9 mmHg [5]. The canister model removes CO₂ at $\dot V_f\,\eta$, with fan flow $\dot V_f$ = 0.01 m³/s and efficiency $\eta$ = 1 up to the rated load, falling linearly to zero at 1.28 times the rating. That 1.28 is fitted so that the reading reaches 14.9 mmHg after 27.3 h in 17 m³ of cabin (volume unconfirmed), assuming the peak came on the primary canister, which the report does not state. It is Tuned and is not a validation. The result does not depend on the fan flow. The same curve puts the secondary canister at 1.4 mmHg after its 8.5 h, and the adapter the crew and ground built to use the square command module canisters then kept the reading between 0.1 and 1.8 mmHg [5]. The game models canister shape, and lets the player build an adapter.

### CRW-M8 Water, food and waste ledger

Stocks are exact between events. Water use is 3.8 kg per person-day: 3.217 kg drunk and used in food [2] plus 0.6 kg for washing and flushing (Tuned; [2] plans 0.7 for a vehicle), close to the gallon a day NASA plans for [9]. For recovery fraction $\epsilon$:

$$w_{net} = w_{use} + w_{elec} - \epsilon\,(w_{use} + w_{food} + w_{met}) - w_{sab}$$

All terms are in kg per person-day: use 3.8, water electrolyzed for oxygen 1.008, water in food 0.760, metabolic water 0.490, and Sabatier water 0.504.

| System | Net water needed, kg per person-day |
|---|---|
| 93.5% recovery, no Sabatier | +0.09 |
| 98% recovery, no Sabatier | −0.14 |
| 98% recovery with Sabatier | −0.65 (a surplus) |

At 98% the water in ordinary food covers the losses and even the oxygen supply, and food becomes the main stock. Air make-up is a stock too: 0.09 kg/day per module of leakage [2] plus the airlock loss per cycle, carried as compressed air or as separate oxygen and nitrogen. Body-water deficit (as a fraction of body mass) impairs from 2%, incapacitates at 10% and is fatal at 15%; an energy deficit reduces strength after about two weeks and is fatal after about 60 days (both unconfirmed).

**900-day Mars example, crew of four**, with every factor stated: tanks and plumbing add 30% to stored oxygen and 5% to stored water (Tuned), food is carried as supplied at 2.39 kg per person-day with packaging [2], and air make-up assumes four modules and 60 airlock cycles pumped to 13.8 kPa.

| Item | Open loop, t | Closed loop, t |
|---|---|---|
| Oxygen with tanks | 4.19 | from water |
| Water with tanks | 14.36 | 0 (98% recovery with Sabatier) |
| Food as supplied | 8.60 | 8.60 |
| Lithium hydroxide with packaging | 6.58 | none |
| Air make-up, leak and airlocks | 0.36 | 0.36 |
| Equipment | | 2.50 |
| Spares, 8.4% of equipment mass a year | | 0.52 |
| Reserves, 300 kg each of water and oxygen | | 0.60 |
| **Total** | **34.1** | **12.6** |

Equipment mass is Tuned. Spares follow the yearly figures per class in [FLR-M6](10-failures-and-reliability.md) for an assumed mix (Tuned): 40% electrolysis and water-processing units at 12%, 20% fans and small pumps at 10%, and 40% valve sets and the rest at 4%. The 300 kg water reserve lasts 20 days at normal use, 16 if it is also feeding electrolysis and 30 at a 2.5 kg ration, so spares and repair time decide the mission; document 10 sets the failure rates and component lives.

### CRW-M9 Fire

A fire's heat release $\dot Q$ (W) grows as $\dot Q = \dot Q_0\,(1 + t/t_g)^2\,\phi$ with $\dot Q_0 = 1$ kW and $t_g = 60$ s (Tuned). It is limited by oxygen, because burning gives about 13.1 MJ per kg of oxygen for most materials (unconfirmed). The spread multiplier is

$$\phi = \left(\frac{x_{O_2}}{0.21}\right)^2\left(\frac{p}{101.3\ \text{kPa}}\right)^{2/3}$$

| Cabin | Oxygen | Pressure | $\phi$ |
|---|---|---|---|
| ISS | 21% | 101.3 kPa | 1.0 |
| Shuttle before spacewalks | 26.5% | 70.3 kPa | 1.25 |
| Exploration cabin | 34% | 56.5 kPa | 1.78 |
| Pure oxygen in flight, Apollo | 100% | 34.5 kPa | 11.1 |
| Pure oxygen above 1 atm, on the ground | 100% | 115 kPa | 24.7 |

Without airflow in weightlessness, $\phi$ falls to 0.1 (Tuned), so the first crew action is to cut ventilation and power to the area. A fire goes out below about 15% oxygen (Tuned), when the crew vents the compartment, or when extinguisher gas reaches 30% of the volume (Tuned), which is why extinguisher gas is a tracked species. Each MJ released in a sealed 10 m³ cabin raises pressure by 40 kPa and burns 0.076 kg of oxygen. The model adds 0.05 kg of carbon monoxide per kg of oxygen burned (Tuned).

On 27 January 1967, a fire during a ground test took the lives of Virgil Grissom, Edward White and Roger Chaffee, in a cabin of nearly pure oxygen above atmospheric pressure with a hatch that opened inward. Raising a 10 m³ cabin from 16.7 psia (115 kPa) to its reported burst pressure of 29 psia (200 kPa) (unconfirmed) needs 2.1 MJ, about 1% of the oxygen aboard, which is why cabin gas on the pad, material choice and hatch design matter. The game never re-creates the event as a mission.

### CRW-M10 Spacesuits and surface work

| Suit | Pressure | Status | Use |
|---|---|---|---|
| Apollo A7L | 3.75 psia (25.9 kPa) [24] | Flown | Lunar surface |
| Shuttle and ISS EMU | 4.3 psia (29.6 kPa) [24] | Flown | Orbit |
| Sokol launch and entry | 5.8 psia (40 kPa) [10] | Flown | Cabin backup |
| Orlan | 5.8 psia (40 kPa) [25] | Flown | Orbit |
| Variable-pressure exploration suit | up to 8.2 psia (56.5 kPa) (unconfirmed) | Studied | Surface |

CREW carries a mobility factor for each suit, which document 09 multiplies into walking speed (Tuned): 1.0 without a suit, 0.8 for the A7L, 0.9 for the variable-pressure suit, and 0.3 for the Sokol and for the two suits made for orbit, whose legs were not made for walking.

Suit stores fall at rates set by metabolic power, using CRW-M1. Water for cooling evaporates by sublimation: $\dot m_w = (P + P_{eq} + Q_{env})/2.50\times10^6$, with equipment heat $P_{eq} = 100$ W and environment heat $Q_{env}$ from document 06. Published loss rates at the 352 W design rate are 0.092 kg/h of oxygen including suit leakage, and 0.3375 kg/h of cooling water at the lunar poles against 0.625 kg/h at the equator [2]. Stores of 0.55 kg oxygen, 3.6 kg water and 0.65 kg CO₂ capacity (all unconfirmed) therefore last 6.0 h on oxygen, 10.7 h on water at the poles but 5.8 h at the equator, and 6.0 h on carbon dioxide capacity, so where the suit works decides which store runs out first.

Suit carbon dioxide has its own limit curve [3]: inspired CO₂ above 4 mmHg is allowed for 8 h, above 7 for 2.5 h, above 10 for 1 h, above 12.5 for half an hour, and 15 mmHg must not be exceeded, so loss of washout flow in the helmet ends a spacewalk within minutes.

**Walk-back rule.** A crew member on foot must be able to return on what is left, at 400 W and 1 m/s (Tuned), with 30 minutes in reserve: 7.6 km after 4 h at the design rate near a pole. The game shows the limit as a circle that shrinks as time passes and refuses a longer planned traverse unless the player overrides it, and a rover failure is tested against the same distance. Walking speed and slope limits come from document 09; the energy cost is ours.

**A suit puncture** loses 0.17, 0.66 and 2.6 kg/h of oxygen through holes of 1, 2 and 4 mm, which a 1.2 kg emergency supply (unconfirmed) covers for 7.3 h, 109 min and 27 min. This decides how far from an airlock work is allowed.

**Hands.** Fatigue $F$ rises as $dF/dt = (e - 0.15)/1200$ s⁻¹ when effort $e$ (fraction of maximum grip) exceeds 0.15, and falls with a time constant of 900 s otherwise. Gloves at 29.6 kPa multiply $e$ by 1.5, at 40 kPa by 1.8 and at 56.5 kPa by 2.2. All Tuned. $F > 0.5$ doubles manual task times.

### CRW-M11 Decompression sickness

Dissolved nitrogen leaves the body slowly while the crew breathe oxygen. For a tissue with a 360-minute half-time (unconfirmed):

$$P_t = P_{N_2,in} + (P_{t0} - P_{N_2,in})\,2^{-t/360}, \qquad TR = P_t/p_{suit}$$

$P$ in psia, $t$ in minutes. Nitrogen inspired is the ambient nitrogen partial pressure. The share of a fleet that would be affected is $1/(1+e^{-7(TR-1.90)})$, Tuned to give about 20% at $TR = 1.70$, with serious cases a quarter of that.

| Preparation, then suit pressure | $TR$ | Share affected |
|---|---|---|
| Sea-level air, no preparation, 4.3 psia | 2.70 | near certain |
| Sea-level air, 4 h of oxygen, 4.3 psia | 1.70 | 20% |
| 10.2 psia with 26.5% oxygen, 75 min of oxygen, 4.3 psia | 1.51 | 6% |
| 8.2 psia with 34% oxygen, 15 min of oxygen, 4.3 psia | 1.22 | 1% |
| Sea-level air, no preparation, 8.2 psia | 1.42 | 3% |

Whether one person is affected is not drawn in flight. Each crew member carries a hidden tolerance $TR_p$, fixed when they join from the distribution above, and a case follows whenever $TR$ exceeds it; a new tolerance is drawn afterward with the key of [FLR-M2](10-failures-and-reliability.md#flr-m2-use-against-hidden-life), so that a rewind changes nothing. For people that key is the campaign seed, the process, the person's number, which limit it is, and how many of that limit they have used up. This reproduces the fleet share over many exposures, and serious cases use a second, higher threshold. Exercise during preparation divides the half-time by 1.5, symptoms start 0.5 to 6 h after depressurization with impairment 0.2 or 0.8 for serious cases, and returning to cabin pressure clears 90% of cases within 2 h (all Tuned).

Two published limits bound this. A suit at 5.8 psia keeps serious cases below 15% after saturation at sea-level cabin pressure [3], where our curve gives 17%, a fit and not a check. A program must also show that its protocol keeps cases below 4% with 95% confidence in ground tests [3], which is what the player's planning tool reports.

### CRW-M12 Acceleration

**Head to foot (+Gz).** Blood pressure at the eye falls by the weight of the blood column above the heart:

$$p_{eye} = p_{heart} + B - c_b\, a/g_0$$

with $c_b$ = 22 mmHg per g, the weight of 0.28 m of blood, and $p_{heart}$ = 130 mmHg, the peak pressure of the resting pilot in the FAA's training text [20]. $a$ is acceleration in m/s², and the compensation $B$ in mmHg moves with a 10 s time constant toward 20 while $a$ is above 1.2 $g_0$ and toward 0 below that, plus 25 for a pressure suit or straining, minus 15 after months in weightlessness (all Tuned). Vision narrows below 50 mmHg, fails below 20 mmHg and consciousness goes after 5 s at zero (Tuned): 3.6, 5.0 and 5.9 g without compensation, 4.5, 5.9 and 6.8 g with it settled. Published figures are dimming after 3 to 4 s at 3 to 4 g, loss of vision after about 5 s at 4 to 6 g, and about 24 s to purposeful action after consciousness returns [6].

**Sustained limits, all axes.** Acceleration lasting more than 0.5 s is held below the crew health standard's limit curves [3]: acceleration against duration for a restrained crew member, in three conditions. The axes are those of the seated body, so the mapping from the vehicle frame depends on how each seat is installed: $A_x$ is chest to back, $A_y$ sideways, $A_z$ head to foot. They give the direction in which the body is pressed, which is opposite to the seat's acceleration in LOAD: a seat that pushes a person forward gives a positive $A_x$, and one that pushes up from below a positive $A_z$. Values are m/s², and 9.81 m/s² is 1 g.

| Axis | Emergency | Non-deconditioned | Deconditioned |
|---|---|---|---|
| $+A_x$ | 373 at 0.5 s, 86.3 at 120 s, 73.5 at 300 s, 49.0 at 1200 s | 186 at 0.5 s, 157 at 5 s, 73.5 at 300 s | 137 at 0.5 s, 98.1 at 10 s, 78.5 at 30 s, 61.8 at 50 s, 49.0 at 90 s, 42.2 at 120 s, 39.2 beyond 150 s |
| $-A_x$ | 284 at 0.5 s, 75.5 at 120 s, 60.8 at 300 s, 42.2 at 1200 s | 216 at 0.5 s, 147 at 5 s, 58.8 at 120 s, 39.2 at 400 s | 132 at 0.5 s, 78.5 at 10 s, 58.8 at 30 s, 46.1 at 50 s, 39.7 at 90 s, 39.2 beyond 100 s |
| $+A_z$ | 167 at 0.5 s, 58.8 at 120 s, 37.3 at 1200 s | 81.4 at 0.5 s, 62.8 at 5 s, 39.2 at 1200 s | 19.6 at 0.5 s, 12.3 at 15 s, 9.81 at 30 s, 8.53 at 50 s, 7.55 at 80 s, 6.28 at 120 s, 4.90 beyond 170 s |
| $-A_z$ | 63.7 at 0.5 s, 22.6 at 120 s, 15.7 at 1200 s | 58.8 at 0.5 s, 37.3 at 5 s, 21.6 at 60 s, 9.81 at 1200 s | 0 from entry until the total reaches 9.81 m/s², then 1.96 |
| $\pm A_y$ | 49.0 at 0.5 s, 19.6 at 1000 s | 29.4 at 0.5 s, 19.6 at 1000 s | 19.6 at 0.5 s, 9.81 beyond 100 s |

Interpolate the logarithm of the limit against the logarithm of duration. The test is on accumulated time: for each level, the time spent at or above it must not exceed the limit's duration at that level. A crew member past the emergency curve cannot act; between their own curve and that one, impairment rises linearly to 1. Standing crew use the standard's standing tables, where a deconditioned person is held to 9.81 m/s² for 30 s and 4.90 m/s² sustained [3], which is also how orthostatic intolerance enters landing tasks.

**Landing impact.** The Brinkley dynamic response model, which NASA's acceleration memorandum also names [11], treats the body on each axis as a mass on a damped spring, driven by $A(t)$, the acceleration defined above at the 1 ms contact step of LOAD, less the part that balances local gravity, so that a steady descent and a vehicle at rest give 0 (our reading of [22]):

$$\ddot\delta + 2\zeta\omega\dot\delta + \omega^2\delta = A(t), \qquad DR = \frac{\omega^2\delta}{g_0}, \qquad \beta = \sqrt{\sum_{x,y,z}\left(\frac{DR}{DR_{lim}}\right)^2}$$

| Axis of the seated body | $\omega$, rad/s | $\zeta$ | $DR_{lim}$ seated, fit and deconditioned | $DR_{lim}$ standing, fit and deconditioned |
|---|---|---|---|---|
| $+x$, pressed into the seat back | 62.8 | 0.20 | 35.0, 35.0 | 6.3, 6.3 |
| $-x$, thrown into the straps | 56.0 | 0.04 | 28.0, 28.0 | 5.0, 5.0 |
| $\pm y$, sideways | 58.0 | 0.07 | 15.0, 11.3 | 2.7, 2.0 |
| $+z$, pressed down along the spine | 52.9 | 0.224 | 15.2, 13.0 | 2.7, 2.0 |
| $-z$, lifted out of the seat | 47.1 | 0.24 | 13.4, 11.5 | 0 |

All values are from [22], where the standing limits are a proposal for lunar landers. The row follows the sign of $\delta$ (our reading). A limit of 0 means that nothing holds a standing person down. Leave that term out of $\beta$, since the spring's own rebound does no harm. A standing person loses their footing when the floor falls away, which is when it pushes with less than 5% of local gravity for more than 0.1 s, and then can't act for 5 s (both Tuned). Deconditioned means more than 30 days of flight. The largest $\beta$ of the landing must stay at or below the standard's 1.0 [3]. A seated person may thus take a half-sine pulse that peaks after 45 ms at 25 g on the back but only 11 g along the spine. In a very short hit the limits are speed changes of 7.2 and 3.8 m/s. At 7 m/s onto something rigid, $\beta$ is 0.97 lying down and 1.8 sitting upright. A steady crush over 20 cm makes that 0.54 and 1.2, and one over 10 cm only 0.84 and 1.7. The seated limits hold only for a rigid seat (above 15 Hz), side supports and a multipoint harness [22]. The seat acceleration is taken after any stroke of the couch, and a person without a harness gets the standing limits (Tuned).

Injury follows from the largest $\beta$ divided by the person's hidden g tolerance, drawn from a normal distribution with mean 1 and spread 0.15, with the events of CRW-M18 (Tuned): none up to 1.5, minor up to 1.7, moderate up to 2, serious up to 2.5, and beyond that the landing is not survived. NASA puts the risk at the limit of 1.0 at about 0.5% [26]. With that spread, about 1 in 80 is hurt there, 1 in 20 at 1.13 and half at 1.5.

**Vibration.** Reading and fine control degrade above 0.2 g RMS at 0.5 to 80 Hz (Tuned): $d_{vib} = \min(0.8,\ a_{rms} - 0.2)$ with $a_{rms}$ in g. Before launch, motion between 0.1 and 0.5 Hz stays below 0.05 g RMS [3]. Cross-coupled rotation above 2 rad/s² sustained is not allowed [3].

### CRW-M13 Fatigue, body clock, heat

**Fatigue** uses the form of the SAFTE model [13], which adds a sleep reservoir $S$ (0 to 2880 units), a body-clock term $c$ and a waking term. Awake, $dS/dt = -0.5$ units/min. Asleep, $dS/dt = \min(4.4,\ \max(0,\ -0.55c + 0.0026243(2880 - S)))$, so sleep never drains the reservoir. With $h$ the local clock hour:

$$c = \cos\frac{2\pi(h-18)}{24} + 0.5\cos\frac{4\pi(h-21)}{24}, \qquad E_f = \frac{100S}{2880} + \left(7 + 5\,\frac{2880-S}{2880}\right)c - 5e^{-0.04\,t_a/s}$$

$E_f$ is effectiveness in percent, clipped to 0 to 100, $t_a$ is minutes since waking (the last term applies for 120 min), and $s$ is the last sleep intensity. All constants are unconfirmed. Results: 93% after 8 h awake, 87% after 16 h, 73% after 19 h, 69% after 24 h, and a mean of 89% on six hours of sleep a night against 95% on eight. The body clock moves at most 1 h per day toward the schedule (Tuned), so launch times and shift changes matter.

**Heat storage** $q_s$ in kJ/kg is the balance from CRW-M1 divided by body mass, and it recovers in both directions as that balance allows. The standard limits it to between −4.1 and +4.7 kJ/kg, and to between −1.9 and +3.0 kJ/kg in a suit [3]. With the body's specific heat of 3.47 kJ/(kg·K) those are core temperature changes of −1.2 and +1.4 K. Impairment is $0.1(q_s/4.7)^2$ in either direction, reaching 40% at twice the limit. A crew member collapses at +15 kJ/kg (+4.3 K) or −11 kJ/kg (−3.2 K), both Tuned.

### CRW-M14 Carbon dioxide and noise

Carbon dioxide impairment uses the one-hour average $C$ in mmHg in the pocket (CRW-M3): $d_{CO_2} = C^2/(C^2 + 40^2)$ (Tuned), which gives 0.6% at 3 mmHg, 1.5% at 5, 12% at 15 and 50% at 40. Headaches follow a threshold, not a daily draw: each crew member carries a hidden 7-day-average level at which they get one, drawn when they join with a median of 5 mmHg and a factor-of-2 spread (Tuned, consistent with the ISS headache reports [14], unconfirmed). A headache is an impairment of 0.05 for 12 h and recurs while the average stays above the threshold. Above 76 mmHg for 5 minutes the person loses consciousness (unconfirmed). Continuous noise above 65 dBA at the sleep station cuts reservoir gain by 20% (Tuned), against the standard's own dose limit of 85 dBA for 8 hours [3].

### CRW-M15 Weightless adaptation

Space motion sickness affects about two in three first-time flyers (unconfirmed). Severity is a property of the person, fixed when they join: none for a third, mild for 30%, moderate for 24% and severe for 13%, with impairments 0, 0.05, 0.15 and 0.35. It appears on each flight into weightlessness, fades with a 24 h time constant, and is halved on later flights (Tuned). No spacewalk is scheduled in the first 72 h.

Long-term losses share one form. For hip bone density:

$$\frac{dB}{dt} = -r(1 - c_x x)\,\Lambda(g)\left(1 - \frac{B}{B_{max}}\right)$$

$B$ is the fraction lost, $r = 1.5\%$ per month (unconfirmed), $x$ is exercise compliance from 0 to 1, $c_x = 0.75$ and $B_{max} = 40\%$ (Tuned): 8.1, 14.5 and 27.0% lost after 6, 12 and 30 months without exercise, and 2.2, 4.3 and 9.8% with it. In normal gravity bone returns with a 3-year time constant (Tuned). Aerobic capacity uses $B_{max} = 25\%$ and $r = 25\%$ per month, losing 15.8% in the first month and 24.9% by six, and muscle strength $B_{max} = 25\%$ and $r = 5\%$ per month, giving 4.5% and 17.5% (all Tuned); both return with a 45-day time constant, and lost strength multiplies the grip effort in CRW-M10. Fluid loss of about 10% (Tuned) causes faintness on return to gravity, halved by drinking salted fluid before landing. Vision change at the back of the eye starts at a hidden number of weightless days, drawn when the person joins so that about a quarter of a fleet shows it within a year, and reduces near vision by up to 10% (Tuned).

**Partial gravity is Speculative.** $\Lambda(g) = (1 - g/g_0)^p$ for $g < g_0$, else 0. Nobody knows $p$. The default is 1, and the campaign may choose 0.5 (pessimistic) or 3 (optimistic). On Mars that is 79%, 62% or 24% of the weightless loss. On the Moon it is 91%, 83% or 58%.

### CRW-M16 Rotating habitats

Spin gravity is $a = \omega^2 r$, with $\omega$ in rad/s and $r$ in m.

| Spin | Radius for 1 g, for Mars gravity | Head-to-foot drop at 1 g | Sideways push walking at 1 m/s | Head turn reaching 2 rad/s² |
|---|---|---|---|---|
| 2 rpm | 224 m, 85 m | 0.8% | 4% | 9.5 rad/s |
| 3 rpm | 99 m, 38 m | 1.8% | 6% | 6.4 rad/s |
| 4 rpm | 56 m, 21 m | 3.2% | 9% | 4.8 rad/s |
| 6 rpm | 25 m, 9.4 m | 7.2% | 13% | 3.2 rad/s |

Turning the head at $\omega_h$ produces $\omega\,\omega_h$, and the standard allows 2 rad/s² sustained [3]. Discomfort is $d_{rot} = 0.3(1-A)\min(1, (\omega/0.42)^2)$, where adaptation $A$ grows to 1 with a 5-day time constant up to 4 rpm and to 0.5 at 6 rpm (Tuned). Large rotating habitats have status Studied, and the long-term human response to them is Speculative.

### CRW-M17 Response to radiation

Document 08 supplies dose per crew member in DOSE. This document owns every crew limit and turns dose into effects. Acute dose $D$ is the gray-equivalent to blood-forming organs accumulated over the preceding 24 h and then decaying as $dD/dt = -D/\tau$ with $\tau$ = 3 days (Tuned), which stands in for marrow recovery. The probability of an effect across a fleet is

$$P = \tfrac{1}{2}\left[1 + \operatorname{erf}\left(\frac{k\ln(D/D_{50})}{\sqrt 2}\right)\right]$$

where $k$ is a probit slope, so a larger $k$ is a steeper curve.

| Effect | $D_{50}$, Gy-Eq | $k$ | Timing |
|---|---|---|---|
| Vomiting | 2.0 | 2.0 | 2 to 24 h |
| Death without medical care | 3.5 | 5.5 | 20 to 60 days |
| Death with full care | 6.5 | 5.5 | 20 to 60 days |

All values in the table are unconfirmed. At 1 Gy-Eq, 8% vomit and nobody dies. Which crew member is affected follows a tolerance fixed when they join, as in CRW-M11. Planning limits are 250 mGy-Eq to the blood-forming organs in 30 days and a career limit of 600 mSv, the same for every age and sex [23]. The standard's 500 mGy-Eq in one year is checked by the planning tool from the flight record. Career dose adds 5% lifetime fatal cancer risk per sievert (unconfirmed), shown as a number with a band and never drawn as an in-game death.

### CRW-M18 Illness, injury and team

Medical events are not drawn in flight either. Each crew member is given three hidden exposure limits when they join, for minor, moderate and serious events, drawn from an exponential distribution with means of 1/3, 2.5 and 16.7 person-years (rates of 3, 0.4 and 0.06 per year, all unconfirmed). Exposure accumulates with time lived, weighted by hazard factors from the other models; an event happens when a limit is reached, and a new limit is drawn with the same key as in CRW-M11. Over a fleet this reproduces the published rates: a crew of four over 900 days expects 0.59 serious events and a 45% chance of at least one. Each event carries a treatment requirement in skill, equipment and days off that the player's medical kit either meets or does not. How long somebody then stays off flights is a rule of the crew's design and not of this model.

Team cohesion $X$ moves toward a target with a 60-day time constant. The target is 0.8, minus 0.2 if there is under 25 m³ of living space per person, minus 0.1 if the communication delay exceeds 5 minutes, minus 0.2 times the fraction of days with over 10 h of work, plus 0.1 after a completed mission objective, clipped to 0.2 to 1.0 (all Tuned). Its impairment is $0.1(1 - X)$. The game reports effects on the team, never a diagnosis of a person.

### CRW-M19 Performance factor

Each impairment $d_i$ is from 0 to 1, and each task type has a weight $w_i$:

$$PF = \prod_i (1 - w_i d_i), \qquad t_{task} = \frac{t_{nominal}}{\max(PF, 0.05)}$$

| Task type | Fatigue | CO₂, hypoxia | Heat | Hands | Motion sickness | Vibration | Spin | Team |
|---|---|---|---|---|---|---|---|---|
| Manual work, repairs | 1.0 | 1.0 | 1.0 | 1.0 | 0.5 | 0.8 | 0.5 | 0.3 |
| Flying by hand | 1.0 | 1.0 | 0.8 | 0.6 | 1.0 | 1.0 | 0.3 | 0 |
| Instruments, diagnosis, supervision | 1.0 | 1.0 | 0.6 | 0 | 0.5 | 1.0 | 0.3 | 0.4 |
| Science, logging, self-care | 0.8 | 0.9 | 0.7 | 0.3 | 0.6 | 0.4 | 0.3 | 0.4 |

Fatigue uses $d = 1 - E_f/100$, clipped at 0. Hypoxia uses $d = y^4/(y^4+90^4)$, where $y = \max(0,\ 149 - p_I)$ mmHg (Tuned): 8% at 10,000 ft and 37% at 18,000 ft. An unconscious person has $PF = 0$ and does no tasks.

The chance that an action is done wrong follows the SPAR-H method for human reliability [15], with its nominal error rates of 0.001 for actions and 0.01 for diagnosis:

$$f = \min\left(100,\ e^{6.44(1-PF)}\right), \qquad P_{err} = \frac{P_0 f}{P_0(f-1)+1}$$

6.44 is Tuned so that $PF = 0.75$ gives five times the nominal rate. A pilot awake 19 h with 5 mmHg CO₂ and moderate motion sickness has $PF = 0.61$, takes 1.6 times as long, and makes 12 errors per thousand actions instead of 1. Document 10 turns that rate into a hidden error limit per person, so a slip is a consequence of the state and not a dice roll. $PF$ applies to manual tasks and to supervision, never to a task an autopilot does on its own; in Live the player flies with their own hands, and $PF$ changes displays, crew tasks and the settings a crew member makes, never the player's own controls.

### CRW-M20 Record of loss

Injury and death are reported plainly: name, time, cause, and the chain of events behind it. For each crew member the simulation keeps the last 50 state-limit crossings, the active impairments, and the actions that would have changed the outcome with the time each was still available. The review screen shows this after any serious event. There are no body or injury depictions.

## 4. Behavior under time warp

| Regime | What changes |
|---|---|
| Live and Fast | Everything as above. Acceleration and hypoxia run every 0.1 s while acceleration exceeds 1.5 g or cabin pressure falls faster than 1 kPa/min. |
| Coast | Closed forms over steps up to 600 s. Open compartments are merged (CRW-M2). Crew follow a repeating daily schedule; averages come from the mean metabolic rate, and the daily CO₂ peak is computed once by solving the 24 h periodic cycle. |
| Campaign | Daily ledgers for stocks. Fatigue, CO₂ and heat are replaced by their steady daily values; the sleep reservoir and clock phase are restored on return to Live from the schedule and the time of day. Bone, dose and exposure toward every hidden limit advance in day steps. |

The daily peak matters in small cabins. With a mean of 1.9 mmHg, exercise raises the peak to 3.7 mmHg in 25 m³, 3.1 in 100 m³ and 2.3 in 400 m³, so a small cabin crosses the 3 mmHg limit that a large one clears.

Coast is not allowed while a fire is burning, a suit is in use, hypoxia debt is above zero, or cabin pressure is falling by more than 1% per hour, which are the crew conditions in the foundations. Hand-offs conserve each gas mass, water, food, accumulated exposure and the nitrogen in tissue. Events are solved in closed form: pressure limits from the exponential in CRW-M4, stock exhaustion by division, dose limits by document 08. Because every tolerance and exposure limit is fixed before the flight, warping cannot change who is affected or when.

Besides the stock and dose tolerances in the foundations, this document sets one of its own: the performance factor at any moment must agree within 3 percentage points between a warped run and the same run in Live, which is below the step size of anything the player reads from it.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Gravity, air state for a surface cabin | |
| GROUND | Dust carried in per airlock cycle | |
| FLUID | Tank contents, fuel-cell water | Gas, water, food and waste flows; cabin pressure and air temperature |
| HEAT | Wall and equipment heat | Crew sensible and latent heat, cabin moisture |
| POWER | Supply per bus | Machine demand and priority |
| DOSE | Dose per crew member at four depths | |
| LOAD | Seat acceleration, and the touchdown history at the 1 ms step | |
| HEALTH | Condition and hole area, from the true copy | Machine wear; condensed water, carbon monoxide and trace index as failure inputs |
| COMMAND | Schedule, valves, hatch and fan states | |
| **CREW** | | Performance factor per task type, incapacitation, suit state and mobility factor, alarms |

This document owns and publishes CREW. Settlement ledgers in document 11 call CRW-M1's daily totals and the CRW-M8 water ledger multiplied by head count, rather than keeping averages of their own.

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Compartment | 9, plus 2 while burning | 160 | 1 s |
| Air pocket | 2 per person | 30 | 1 s |
| Machine | 4 | 40 | 10 s |
| Crew member | 74 | 450 | 10 s, or 0.1 s for acceleration and hypoxia |
| Suit in use | 6 | 80 | 1 s |
| Seated or standing person during ground contact | 6 | 60 | 1 ms |

Four vehicles with 4 crew, 5 compartments and 10 machines each need about 1,800 values and, with every crew member on the 0.1 s step, about 80,000 operations per second, a thousandth of the vehicle budget. Models use exp, ln, sqrt, powers, sine, cosine and the error function from the shared math library, which must therefore provide erf. Nothing iterates. The background fleet uses the Campaign ledger: 12 values per crew and one update per day.

The 74 values for a crew member are: sleep reservoir, last sleep intensity, time awake and clock phase (4); accumulated time above six levels in each of three acceleration axes, reset at the start of a dynamic phase (18); hypoxia debt and blood-pressure compensation (2); heat storage, water deficit and energy deficit (3); tissue nitrogen, one-hour and 7-day CO₂ (3); hand fatigue (1); motion sickness severity and current amount (2); bone, aerobic capacity, strength, fluid loss and the vision flag (5); spin adaptation (1); acute, 30-day and career dose (3); illness type, severity and time left (3); headache and decompression-symptom timers (2); activity and compartment (2); exercise compliance and individual multiplier (2); team cohesion and latest performance factor (2); nine hidden thresholds, for g tolerance, radiation tolerance, motion-sickness severity, decompression tolerance in two severities, three medical-event limits and the CO₂ headache level (9); the exposure accumulated toward seven of them (7); and how many have been used up of each of the five that are drawn again, the two for decompression and the three for medical events (5). The record of the last 50 limit crossings in CRW-M20 holds three more values per entry, outside the step.

The individual multiplier scales, by one factor per person, the quantities with the widest spread between people: metabolic power, the reservoir drain rate and the compensation $B$. Its standard deviation is 15% (Tuned). The hidden tolerances and limits are drawn one by one and don't follow it, so that nothing the player sees gives them away.

## 7. Limits passed to the failure model

| Quantity | Limit |
|---|---|
| Cabin oxygen partial pressure | Inspired 145 mmHg warning, 127 mmHg health limit, 100 mmHg emergency, 356 mmHg upper limit |
| CO₂, one-hour average | 3 mmHg warning, 15 mmHg emergency |
| Suit inspired CO₂ | 4 mmHg for 8 h, 7 for 2.5 h, 10 for 1 h, 12.5 for 0.5 h, never above 15 |
| Carbon monoxide | 50 ppm for one hour (unconfirmed) |
| Hatch pressure difference to open | 0.5 kPa |
| Pressure change rate | 93 kPa/min |
| Trace index | 1.0 |
| Condensed water on a wall | 0.5 kg/m² (Tuned) |
| Heat storage | −4.1 to +4.7 kJ/kg in a cabin, −1.9 to +3.0 kJ/kg in a suit |
| Sustained acceleration | The CRW-M12 curve for the crew member's condition |
| Impact risk $\beta$ | 1.0 |
| Cross-coupled rotation | 2 rad/s² sustained |
| Unprotected exposure below 6.3 kPa | 90 s |
| Decompression sickness, planned protocol | Under 4% with 95% confidence |

## 8. Validation

Run [`checks/check_07_crew.py`](checks/check_07_crew.py). It takes about 5 seconds and gives 30 passes and 2 misses over all sub-cases. Every row also appears in the collected list that [document 13](13-validation-plan.md) keeps. Venue is where the case will finally run; all of them are reproduced today by the script.

| Case | Test | Computed | Published | Tolerance | Venue | Result |
|---|---|---|---|---|---|---|
| CRW-V1 | Daily energy from the activity table, long and short day (MJ) | 12.78, 12.03 | 12.778, 12.027 [1] | 1% | design script | PASS, consistency with the source's own schedule |
| CRW-V1c | Metabolic water, and water out against water in, from the day's mass balance (kg) | 0.490, 4.467 | 0.490, 4.467 [2] | 1% | design script | PASS, closes exactly |
| CRW-V2 | Daily O₂ and CO₂ from the Weir equation, long day (kg) | 0.891, 1.054 | 0.895, 1.085 [2] | 5% | component test | PASS |
| CRW-V2c | Same, short day (kg) | 0.839, 0.992 | 0.84, 1.01 [1] | 5% | component test | PASS |
| CRW-V3 | Sensible heat long and short day, evaporated water short day (MJ, MJ, kg) | 6.21, 6.21, 2.30 | 6.308, 6.283, 2.27 [1] | 5% | component test | PASS, $k_{ref}$ fitted to the first |
| CRW-V4a | Apollo 13 crew oxygen, three crew at rest (lb/h) | 0.202 | 0.21 [5] | 5% | headless mission | PASS, assumes 8 h sleep each |
| CRW-V4b | Apollo 13 oxygen in 82 h, with cabin leaks of 0.014 and 0.027 lb/h [5] (lb) | 19.96 | 20.3 [5] | 5% | headless mission | PASS |
| CRW-V5 | Mir 1997: minutes from impact to 550 mmHg | 36.8 | about 28 [7] | 10% | headless mission | **MISS** (+31%) |
| CRW-V6 | Blowdown closed form at 600 s steps against 0.1 s (Pa); airlock pump work against quadrature (kJ) | 56,970; 222.0 | 56,970; 222.0 | 10⁻⁶ | design script | PASS |
| CRW-V7 | +Gz dimming and loss of vision, uncompensated and compensated (g) | 3.6, 5.9 | 3 to 4, 4 to 6 [6] | published range | component test | PASS, a wide range bounds the model only loosely |
| CRW-V7c | [Mercury-Redstone 3](missions/suborbital-mercury-redstone-3.md) entry pulse against the seated $+A_x$ non-deconditioned limit, as the largest ratio of time above a level to the time allowed | 0.76 | at or below 1 [3] | — | headless mission | PASS |
| CRW-V8 | Mass balance over 10 days, relative | 4×10⁻¹² | 0 | 10⁻⁹ | design script | PASS |
| CRW-V9 | Ten days flown as 2 d Live, 6 d Coast, 2 d Live against all Live, two compartments with a schedule, scrubber and leak: CO₂ removed, air leaked, oxygen drawn, cabin CO₂ at the end (kg) | 41.57, 36.17, 44.97, 0.440 | 41.57, 36.17, 45.01, 0.440 | 1% | design script | PASS, worst 0.08% |
| CRW-V10 | O₂ and CO₂ at the 352 W design spacewalk rate (kg/h) | 0.0884, 0.105 | 0.086, 0.109 [2] | 5% | component test | PASS |
| CRW-V11 | Hidden-limit mechanism against the published rate: mean serious medical events for a crew of four over 900 days, and the chance of at least one | 0.593, 0.450 | 0.591, 0.446 | 5% | design script | PASS |
| CRW-V20a, c, d | Largest half-sine acceleration allowed for a standing person on the $+x$, $y$ and $+z$ axes, six rise times from 5 ms to 0.5 s, worst ratio to the published curves | 1.01, 1.03, 0.99 | 1 [22] | 5% | component test | PASS |
| CRW-V20b | The same for the $-x$ axis | 0.82 | 1 [22] | 5% | component test | **MISS** (−18%) |

**The impact miss.** The source's curve for $-x$ is its $+x$ curve scaled by the two limits, so it seems to be drawn with the $+x$ constants and not with those the source tabulates for $-x$. With the $+x$ constants the model agrees within 1%. We keep the tabulated constants, whose low damping allows up to 18% less, because they err on the side of safety. The curves were read from a small figure to about 1%.

**The Mir miss.** On 25 June 1997 a Progress cargo ship struck the Spektr module. The crew closed its hatch about 11 minutes later, and pressure settled near 690 mmHg from 760 in a station of about 380 m³ [7]. Fitting the hole to that drop gives an effective area of 2.8 cm², and the model then predicts 36.8 minutes from impact to 550 mmHg against a published estimate of about 28. The source does not say whether that was counted from impact or from hatch closure; from hatch closure the model gives 25.8 minutes. We do not take the convenient reading, so it stays a miss until the original pressure record is found.

**Two cases rest on an assumption.** CRW-V4a assumes 8 h of sleep per crew member per day in the powered-down lunar module; with the crew awake throughout the figure is 0.231 lb/h, 10% high, and the case would be a miss. CRW-V7c uses the entry pulse as the flight report describes it: sinusoidal, 0.05 g at 7 min 48 s, 11.0 g at 8 min 20 s, back to about 1 g at 8 min 40 s [8]. Its worst point is 10.1 g held for 13.5 s, a ratio of 0.76 (0.64 for the [reconstructed flight](missions/suborbital-mercury-redstone-3.md), 10.4 g held for 3.7 s) against the non-deconditioned limit but 1.07 against the deconditioned one, so the entry a fresh pilot tolerates is over the limit for a crew returning from months in weightlessness.

**Targets** (need the real implementation or a source not yet read): CRW-V12 Apollo 11 cabin pressure, suit stores used and time outside, with the Apollo spacewalk metabolic rates [18]; CRW-V13 ISS consumables per person-day over a year; CRW-V14 Skylab oxygen, water and body-mass changes; CRW-V15 fatigue against 17 to 19 h awake, reported as comparable to 0.05% blood alcohol [16] (the model gives 77%, not counted as a pass); CRW-V16 ISS headache reports against cabin CO₂ [14]; CRW-V17 the Twins Study over 340 days [17]; CRW-V18 Apollo 13 cabin cooling, which needs the cabin temperature history; CRW-V19 Soyuz 11.

**Soyuz 11.** On 30 June 1971, cosmonauts Georgy Dobrovolsky, Vladislav Volkov and Viktor Patsayev died when a valve opened and their cabin lost pressure before entry, at about 170 km altitude, within about two minutes [3]. Accounts often give the opening as 1 mm across, which in a 4 m³ cabin (volume unconfirmed) would take nearly 9 hours; a two-minute loss needs about 27 mm. The case will be built from the investigation record rather than the popular figure, and its lesson in the game is that crews wear pressure suits for launch, docking and entry.

## 9. What is uncertain or speculative

- **Speculative:** partial-gravity health, long-term life in rotating habitats, and plants as a spacecraft's main life support.
- **Tuned:** the injury classes above an impact risk of 1.5, the vasomotor and sweating bounds, fire growth, the decompression curve, every impairment curve in CRW-M12 to CRW-M19, team cohesion, and equipment and spares mass.
- **Unconfirmed:** the fatigue constants, the dose-response values, suit store sizes, medical rates, and the bone-loss rate. These have the largest effect on outcomes and should be checked first.
- Individuals differ by about as much as most of these effects, which is why every threshold is a per-person value rather than a fleet average.
- Eight of the 25 sources were read in full, ten in part, and the rest were seen only as search results; every number from those is marked unconfirmed where it appears.

## 10. Questions for other teams

None are open.

## 11. Sources

Opened and read:

1. M. K. Ewert, M. E. Downs and J. F. Keener, *Developing a Daily Metabolic Rate Profile for Human Exploration Missions*, ICES-2021-365, NASA JSC, 2021. https://ntrs.nasa.gov/api/citations/20205010692/downloads/ICES-2021_Metabolic_Paper-Final.pdf
2. NASA, *Life Support Baseline Values and Assumptions Document*, NASA/TP-2015-218570 Rev 2, February 2022. Tables 3-31, 4-1, 4-69 and 4-70. https://ntrs.nasa.gov/api/citations/20210024855/downloads/BVAD_2.15.22-final.pdf
3. NASA, *NASA-STD-3001, Space Flight Human-System Standard, Volume 2, Revision F*, approved 14 July 2026. Sections 6.2, 6.5 and 11, including Table 6.2-1, Tables 6.5-1 to 6.5-6, Table 6.5-9 and Table 11.3-1. https://standards.nasa.gov/system/files/tmp/NASA-STD-3001%20Vol%202%20Rev%20F.pdf
4. NASA Office of Inspector General, *NASA's Management of the International Space Station*, IG-24-020, 2024. https://oig.nasa.gov/wp-content/uploads/2024/09/ig-24-020.pdf
5. NASA, *Apollo 13 Mission Report*, 1970, section 6.7. https://www.nasa.gov/wp-content/uploads/static/history/alsj/a13/A13_MissionReport.pdf
6. NASA OCHMO, *Acceleration*, technical brief. https://www.nasa.gov/sites/default/files/atoms/files/acceleration_technical_brief_ochmo.pdf
7. S. Ellis, *Collision in space*, NASA Ames. https://hsi.arc.nasa.gov/publications/Ellis_collision_in_space.pdf
8. NASA, *Proceedings of a Conference on Results of the First U.S. Manned Suborbital Space Flight*, June 1961: flight and medical results. https://ntrs.nasa.gov/api/citations/19720065957/downloads/19720065957.pdf

Read in part, through an automated extraction rather than directly:

9. NASA, M. Gaskill, *NASA Achieves Water Recovery Milestone on International Space Station*, 2023. https://www.nasa.gov/missions/station/iss-research/nasa-achieves-water-recovery-milestone-on-international-space-station
10. NASA OCHMO, *Decompression mishaps and launch, entry and abort suits*, technical brief, 2021. https://www.nasa.gov/wp-content/uploads/2023/03/decompression-mishaps-and-lea-suit-technical-brief-ochmo.pdf
11. NASA/TM-20205008196, *Artemis Sustained Translational Acceleration Limits*, which also names NASA/TM-2013-217380 for the Brinkley response equations. https://www.nasa.gov/wp-content/uploads/2023/03/tm-20205008196.pdf

Seen in search results only, not read:

12. Weir formula. https://pmc.ncbi.nlm.nih.gov/articles/PMC1392602
13. US Patent 6579233, *System and method for evaluating task effectiveness based on sleep pattern*. https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6579233
14. *Relationship between carbon dioxide levels and reported headaches on the International Space Station*. https://ntrs.nasa.gov/api/citations/20140003857/downloads/20140003857.pdf
15. US NRC, *The SPAR-H Human Reliability Analysis Method*, NUREG/CR-6883, 2005. https://www.nrc.gov/reading-rm/doc-collections/nuregs/contract/cr6883. The nominal rates as quoted in Idaho National Laboratory, INL/CON-08-14386, https://inldigitallibrary.inl.gov/sites/sti/sti/4074955.pdf
16. Williamson and Feyer, sleep deprivation and alcohol, 2000. https://pmc.ncbi.nlm.nih.gov/articles/PMC1739867
17. *The NASA Twins Study*, Science, 2019. https://pubmed.ncbi.nlm.nih.gov/30975860/
18. NASA TN D-7883, metabolic rates on Apollo. https://www.nasa.gov/wp-content/uploads/static/history/alsj/tnD7883Metabolic.pdf

Opened later, and read only for the values cited from them:

19. FAA, *Aircraft Operations at Altitudes Above 25,000 Feet Mean Sea Level or Mach Numbers Greater Than .75*, AC 61-107B with change 1. Figure 2-3 and section 2-7. https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_61-107B_CHG_1.pdf
20. FAA, *Sustained Acceleration Exposure*, training text II.2.7, 2005. https://www.faa.gov/sites/faa.gov/files/about/office_org/headquarters_offices/avs/II.2.7_Sustained_Acceleration_Exposure.doc
21. E. M. Roth, Lovelace Foundation, *Pressure*, section 12 of a NASA compendium on human responses, NTRS 19690003264. Pages 12-30 to 12-32. https://ntrs.nasa.gov/api/citations/19690003264/downloads/19690003264.pdf
22. J. Somers, T. Reiber, J. Pattarini, N. Newby, P. Greenhalgh, *Lunar Transient Accelerations White Paper*, NASA JSC, May 2020. Tables 2 and 3, equations 1 to 3, figure 14. https://ntrs.nasa.gov/api/citations/20205003915/downloads/Lunar%20Transient%20Acceleration%20White%20Paper%20FINAL.pdf
23. NASA, *NASA-STD-3001, Space Flight Human-System Standard, Volume 1, Revision C*, approved 15 September 2023. Section 4.8 and Table 4.8-1. https://standards.nasa.gov/sites/default/files/standards/NASA/C//nasa-std-3001-vol-1-rev-c-signature.pdf
24. M. Gernhardt, J. Dervay, J. Waligora, D. Fitzpatrick, J. Conkin, chapter 5.4 on spacewalks and decompression sickness, NASA, 2013. https://nasa.gov/wp-content/uploads/2023/03/gernhardt-eva-ops-chp-5.4-2013.pdf
25. J. Norcross, *Variable Pressure Spacesuits and Human Performance Implications*, NASA, April 2024. https://ntrs.nasa.gov/api/citations/20240004074/downloads/SHOP%20-%20Variable%20Pressure%20Suit_v2.pdf
26. NASA Office of the Chief Health and Medical Officer, *Acceleration*, technical brief. Table of approximate risk per category of the Brinkley criterion: low 0.5%, medium 5%, high 50%. https://www.nasa.gov/sites/default/files/atoms/files/acceleration_technical_brief_ochmo.pdf
