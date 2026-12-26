# 11. Off-world industry

This document defines how the game accounts for building and living off Earth: making propellant, digging and refining, assembling ships in orbit, and running settlements for decades. Everything reduces to one ledger that conserves mass to the milligram, so a base can run for a century in the background and then open up into rooms, tanks and people with nothing lost.

**Main decisions**

| Decision | Reason |
|---|---|
| Every process is a recipe with whole-number coefficients that sum to zero, and every stock is a whole number of milligrams (F0) | Mass then balances exactly on every platform and at every warp factor. Nothing drifts over a century. |
| Rates come from one small optimization, solved only when something changes (F0) | A fixed priority list deadlocks when two machines wait for each other. In our test it shipped at most 2% of what the same lunar plant could make. The optimizer always returns a workable answer in a bounded number of steps. |
| Energy per kilogram is computed from chemistry and heat, then divided by an efficiency (F1) | The least possible energy is a floor that the player can approach and never pass. |
| Equipment wears out, and the share of parts that can't be made locally sets how large a colony can grow (F0) | This one ratio decides whether a settlement can stand alone. |
| A base has two forms, detailed and ledger, with a defined conversion each way | Documents 06 and 07 run the detailed form, and the conversion loses no mass. |
| Speculative and Studied technology is allowed but labeled at the point of use | Mass drivers, shipyards, helium-3 mining and self-sufficient colonies have never been done. |

**Most important number:** making one kilogram of methane and oxygen on Mars takes about 9.3 kWh, 3.4 times the energy it gives back when burned. Refilling a 1,200 t ship within one 500-day stay needs about 1 MW running day and night and 590 t of mined ice. The power plant therefore decides how soon a crew can come home.

Values marked "(unconfirmed)" are widely quoted but were not checked in a source, and must be before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees how many days each stock will last, what limits output now (power, ore, labor, tank space or a worn machine), energy and equipment per kilogram of product, the imported share of each part, and the hours the population has left after keeping itself alive. These support decisions on where to settle, which process to bring, how much power to install, when to make instead of ship, and when a crew is too small for its machines.

Owned here: extraction, refining, manufacturing, launch-site propellant supply, depots as businesses, orbital construction, and settlement ledgers. Tank physics belongs to [document 02](02-propulsion.md), structures to [03](03-structures-and-mass.md), power, heat and coolers to [06](06-thermal-and-power.md), people's needs to [07](07-life-support-and-crew.md), dose to [08](08-space-weather-and-radiation.md), digging forces and pads to [09](09-surface-contact-and-landing.md), wear and failure to [10](10-failures-and-reliability.md), fusion engines and craft that skim giant planets to [12](12-advanced-propulsion-and-deep-space.md), and ore grades to [14](14-world-knowledge.md).

**Left out:** prices and markets (there is no money, and work costs labor time), chemical plant dynamics faster than an hour, ore-body geometry below 100 m, crop species and soil biology, individual lives above 200 people, terraforming, and self-replicating factories.

## 2. Fidelity decisions

| Effect | Level | Label and technology status | Error left behind |
|---|---|---|---|
| Mass in recipes and stocks | F0 | Established | None: exact to 1 mg |
| Rates and shortages | F0 | Established | Machine cycles shorter than a day are averaged |
| Chemistry and liquefaction energy | F1 | Established floor, Tuned efficiency | Floor within 1%. Whole plants within about 15% of a NASA study on Mars. Lunar plants within a factor of 2. |
| Heat to extract from soil | F1 | Established method, Tuned yields | Factor of 2, mostly from yield, ice content and heat lost by molten soil |
| Equipment mass | F0 | Tuned | Factor of 2 |
| Closure and growth | F0 | Tuned; **Speculative** above tier 3 | Factor of 2 on imports |
| Orbital assembly hours | F0 | Fitted to two flights; Flown at 420 t; shipyards Studied | Factor of 2 |
| Mass drivers, spinning tethers | F1 | Established mechanics; Studied | 20% on energy. Handling and losses are Tuned. |
| Food area and lamp power | F1 | Established method, Tuned yields; Ground-tested | 15% at steady state. Crop failures come from document 10. |
| Population | F0 | Established; **Speculative** off Earth | No data on birth or childhood in low gravity |
| Fusion fuel | F1 | Measured abundances for the Moon and Jupiter; **Speculative** | Factor of 3 in lunar soil. Isotope ratio unknown at Saturn and Uranus. |

An F2 plant model, with reactor temperatures and pressures in time, would change no decision listed above. Machines therefore have four live states: off, warming, running and faulted.

## 3. Models

Energies are electric unless called heat, in kWh per kg (1 kWh = 3.6 MJ). A year is 365.25 days. Constants are from [constants](reference/constants.md). Atomic masses in g/mol: H 1.008, C 12.011, N 14.007, O 15.999, Mg 24.305, Al 26.982, Si 28.085, Ca 40.078, Ti 47.867, Fe 55.845.

### IND-M1 Recipes

**F0, Established. No state.** A recipe $p$ turns feed into products. Its coefficients $a_{kp}$ are integers: milligrams of commodity $k$ per 1,000,000 mg of total feed, negative for feeds and positive for products. They are computed once from atomic masses and rounded, and the largest feed and largest product take the rounding, so that feeds sum to −1,000,000 and products to +1,000,000 exactly. The worst error in any one element is 0.5 mg per kg.

| Recipe | Per kg of feed |
|---|---|
| Water electrolysis | 1 H₂O → 0.111907 H₂ + 0.888093 O₂ |
| CO₂ electrolysis | 1 CO₂ → 0.636461 CO + 0.363539 O₂ |
| Sabatier | 0.845140 CO₂ + 0.154860 H₂ → 0.308087 CH₄ + 0.691913 H₂O |
| Methane plant, net | 0.549844 CO₂ + 0.450156 H₂O → 0.200440 CH₄ + 0.799560 O₂ |
| Hydrogen reduction, net | 1 FeTiO₃ → 0.368106 Fe + 0.526436 TiO₂ + 0.105458 O₂ |
| Carbothermal, net | 1 MgSiO₃ → 0.279767 Si + 0.401487 MgO + 0.318746 O₂ |
| Silica electrolysis | 1 SiO₂ → 0.467437 Si + 0.532563 O₂ |
| Alumina electrolysis | 1 Al₂O₃ → 0.529261 Al + 0.470739 O₂ |
| Digging and baking ice, grade $w$, recovery $r_w$ | 1 soil → $w r_w$ H₂O + $(1-wr_w)$ tailings |
| Crops (the reverse of the daily totals in CRW-M1) | 0.688889 CO₂ + 0.311111 H₂O → 0.568254 O₂ + 0.431746 dry biomass |

Commodities in a settlement ledger, 26 in all: O₂, N₂, H₂, CO₂, CO, CH₄ and water as gas or room-temperature stock; liquid O₂, H₂, CH₄ and N₂; dry food, inedible biomass, organic waste; soil on the stockpile, tailings, sintered and cast regolith, glass, iron, aluminum, silicon, other metals, polymers; local parts, imported parts; and fusion fuel. Battery energy belongs to document 06, and labor hours that aren't used are lost. Dry food and biomass count as 43.5% carbon, 8.1% hydrogen and 48.4% oxygen by mass, which closes the crop recipe. Nitrogen and minerals in food are ignored.

### IND-M2 Rates, events and stocks

**F0, Established. State: 2 values per commodity, 2 per process, and a remainder for each commodity of each process except its largest product. About 100,000 operations per event for 30 processes. No longest step.**

**Stocks.** Stock $S_k$ is a 64-bit integer in milligrams, which covers 9 billion tonnes. Between events every rate is constant, so stocks change linearly and the result does not depend on how the interval is cut. Over an interval $\Delta t$ (s), process $p$ running at $r_p$ (kg of feed per s) handles

$$x=10^6\,r_p\Delta t+c_p,\qquad n_p=\lfloor x\rfloor,\qquad c_p\leftarrow x-n_p$$

milligrams of feed, where $c_p$ is the fraction carried to the next interval. For every commodity $k$ except the process's largest product, a whole-number remainder $\rho_{kp}$, in millionths of a milligram, is carried as well:

$$y=\rho_{kp}+n_p|a_{kp}|,\qquad q_{kp}=\lfloor y/10^6\rfloor,\qquad \rho_{kp}\leftarrow y-10^6q_{kp}$$

The stock changes by $q_{kp}$ with the sign of $a_{kp}$, and the largest product takes whatever makes the sum zero. It never goes down that way, because it may have been shipped already: when the smaller products of an interval would weigh more than its feed, some of their milligrams stay in their remainders for the next interval, in order of commodity number. In 300 random recipes no remainder passed 2.2 mg, and 3,000 intervals came within 2 mg of a single one. To stay inside 64 bits, multiply the part of $n_p$ above $10^6$ and the part below it apart. Without the remainders a slow process cut into short intervals would lose its smaller products altogether, while the total mass still balanced (IND-V26).

**Finding the rates.** Let $x_p=r_p/R_p$ be the running fraction, where $R_p$ is capacity in kg/s: rated capacity times condition from HEALTH times the scheduled share of the day. The rates solve

$$\max\sum_pw_px_p\quad\text{with}\quad 0\le x_p\le1,\quad\sum_pe_pR_px_p\le P,\quad\sum_ph_pR_px_p\le H$$

$$\sum_pa_{kp}R_px_p\ge0\ \text{ for each empty stock},\qquad\sum_pa_{kp}R_px_p\le0\ \text{ for each full stock that can't be vented}$$

$e_p$ is electric energy (J per kg of feed), $h_p$ labor (hours per kg of feed), $P$ the power from document 06 (W) and $H$ the labor supply (hours per s). Weights $w_p$ come from the player's priorities: 1,000 for people, 1 for goods the player asked for, 0.01 for the last step before storage, and 0.001 for steps upstream.

Solve with the primal simplex method on a dense table. Rows go in this order: the upper bound of each process, empty stocks by commodity number, full stocks by commodity number, power, labor. Columns are the processes, then one slack per row. Divide each row by its largest coefficient. Choose the lowest-numbered column whose reduced cost is below −10⁻¹⁰. Choose the row with the smallest ratio among pivots above 10⁻⁹, and break ties by the lowest basis number (Bland's rule). Stop after 200 pivots at most. Everything switched off is a feasible start and every pivot stays feasible, so even a solution cut short obeys every limit. Only the four basic operations and comparisons in a fixed order are used, so results repeat bit for bit. The script tests every row type except labor, which has the same form as power.

A running fraction below 1 for the people's process is a shortage event, and document 07 takes over.

**Empty and full.** The shortest step is $\Delta t_{min}$ = 60 s. A stock counts as empty when it holds less than all its users at full capacity could draw in $\Delta t_{min}$, or less than 1 g if that is more, and as full by the same rule applied to its makers. The flag stays until the stock is twice that distance or 0.5% of its capacity away, whichever is more. The distance must cover the shortest step, or a few grams that every step asks for can stop a whole plant for good.

**Events.** The next event is the earliest of: a stock reaching a flag distance or leaving one (from the rates, by division), a change in power (sunrise, sunset, dust, eclipse season), an arrival or departure, a machine reaching its wear limit or repaired, or a change of orders. Power is read just after each event, never at the instant of it. Events closer together than $\Delta t_{min}$ are merged. If rounding or merging would still push a stock below zero or above full, the least valuable process that causes it gives way by that amount, for at most 32 rounds, and after that nothing runs in that step. Neither was needed in the lunar plants of section 8.

**Small buffers.** A vessel that holds less than two days of throughput is not a ledger stock. Its two neighbors are joined into one recipe, and its contents are held as a constant "in process" mass.

**Worked example.** A plant on a lunar polar ridge has 300 kW for 80% of each lunar day and 15 kW for the rest, soil with 5.6% ice, and 12 people. In two years it digs 6,000 t of soil and ships 239 t of hydrogen and oxygen. That takes 149 events, against 70,128 steps of 15 minutes.

### IND-M3 Least energies and real ones

**F1, Established. No state. 20 operations per process, at design time.** Every electrochemical route to oxygen needs

$$e_{O_2}=\frac{4F}{M_{O_2}}\,\frac{V}{\eta_F}=3.350\,\frac{V}{\eta_F}\ \text{kWh/kg}$$

where $V$ is the voltage per cell, $\eta_F$ the fraction of current that makes oxygen (1 unless stated), $F$ the Faraday constant and $M_{O_2}$ the molar mass. It matches the ten cells in series of MOXIE on Mars within 0.5% [1].

| Source of 1 kg of oxygen | Least energy at 298 K, kWh | Cell voltage in the game | Status |
|---|---|---|---|
| Water | 4.96 (1.48 V) | 1.85, or 6.20 kWh | Flown |
| Carbon dioxide, solid oxide at 800 °C | 4.91 | 1.35, plus 1.0 kWh of heat | Flown at 6 to 12 g/h |
| Iron oxide (FeO) | 4.72 | | |
| Silica | 7.91 | 3.9 in molten soil, which the current also heats | Ground-tested |
| Titanium dioxide | 8.20 | | |
| Alumina | 9.70 | | |
| Magnesia, lime | 10.45, 11.02 | | |

These come from standard heats of formation (unconfirmed). In kJ/mol: water −285.83, CO₂ −393.51, CO −110.53, CH₄ −74.87, FeO −272.0, SiO₂ −910.7, TiO₂ −944.7, Al₂O₃ −1,675.7, MgO −601.6, CaO −634.9.

**Liquefaction** needs at least $w_{min}=T_0\,\Delta s-\Delta h$, with $\Delta s$ and $\Delta h$ the entropy and enthalpy given up between a gas at heat-rejection temperature $T_0$ and 1 atm and the boiling liquid. The plant uses

$$e_L=\frac{w_{min}}{\eta_L},\qquad \eta_L=\eta_0\,\min\!\left[1,\left(\frac{G}{20\ \text{kg/h}}\right)^{0.33}\right]$$

with $G$ the rated output. A machine for 1 kg/h therefore needs 2.7 times the energy per kg of a large one. The exponent is fitted to two small liquefiers in a NASA study (IND-V14).

| Gas | $\Delta h$, kJ/kg, from 300, 250, 200 K | $\Delta s$, kJ/(kg K) | $w_{min}$, kWh/kg | $\eta_0$ (Tuned) | $e_L$ at 250 K and 20 kg/h or more |
|---|---|---|---|---|---|
| Oxygen | 406.1, 360.2, 314.5 | 3.4710, 3.3038, 3.0998 | 0.176, 0.129, 0.085 | 0.25 | 0.52 |
| Methane | 914.1, 804.8, 698.7 | 6.6883, 6.2899, 5.8167 | 0.303, 0.213, 0.129 | 0.25 | 0.85 |
| Hydrogen (para) | 4,455.8, 3,702.9, 2,918.4 | 56.792, 54.046, 50.541 | 3.49, 2.72, 2.00 | 0.20 | 13.6 |
| Nitrogen | 433.2, 381.1, 329.0 | 4.0076, 3.8177, 3.5850 | 0.214, 0.159, 0.108 | 0.25 | 0.64 |

Properties are from CoolProp 8.1.0 [2]. Interpolate linearly in $T_0$ and hold the end values outside 200 to 300 K. Large plants on Earth reach 0.35 to 0.5 for oxygen (unconfirmed). $T_0$ is the panel temperature of the site's radiators (THP-M6), as a daily mean in Campaign. Keeping a tank cold afterwards is THP-M7.

### IND-M4 Extraction chains

**F1. Method Established, yields and efficiencies Tuned. State: 4 per machine (rate, mode, warm-up left, hours). 40 operations per machine per 10 s step in Live.** Every chain is heat to reach the working temperature, plus the electricity for splitting and liquefying:

$$e_{total}=q+A_{sys}\,(e_{split}+e_L+e_{CO_2}),\qquad A_{sys}=1.40$$

The allowance $A_{sys}$ covers pumps, controls, dryers and growth between a design and the built plant. It is fitted to one NASA study (IND-V14), which itself carries 20% for growth, and is applied to the Moon and asteroids without evidence. It does not apply to the heat $q$, whose losses are in its own efficiency. Heat costs electricity one to one unless the player connects a reactor loop or solar concentrator that reaches the temperature.

**Lunar polar ice.** Heat per kg of water caught, from soil with ice mass fraction $w$:

$$q=\frac1{\eta_qr_w}\left[\frac{1-w}{w}\int_{T_a}^{T_s}\!c_r\,dT+\int_{T_a}^{T_s}\!c_i\,dT+L_s\right]$$

with $T_a$ = 50 K in a shadowed crater, $T_s$ = 230 K, $c_r(T)$ from THP-M8, ice $c_i=90+7.5T$ J/(kg K), $L_s$ = 2.84 MJ/kg, $\eta_q$ = 0.6 and recovery $r_w$ = 0.9 (both Tuned).

| Ice in the soil | Heat, kWh per kg of water | Finished H₂/O₂ at 6:1, kWh/kg | Soil dug per kg of propellant |
|---|---|---|---|
| 1% | 5.16 | 20.0 | 142 kg |
| 2.7% | 2.87 | 17.1 | 53 |
| 5.6% | 2.18 | 16.2 | 25 |
| 8.5% | 1.96 | 15.9 | 17 |

The table is for liquefiers of 20 kg/h or more. LCROSS measured 5.6 ± 2.9% by mass in Cabeus crater [3], which sets the last three rows. A poor deposit costs digging and wear more than power. A kilogram of water gives 0.783 kg of propellant at 6:1, with 0.217 kg of oxygen left over. The true grade of each 100 m cell and the agency's estimate of it come from WLD-M7. Status: Studied.

**Oxygen from dry lunar soil.** With $y$ the mass of oxygen won per mass of soil fed, $\bar c$ = 1.05 kJ/(kg K) (unconfirmed) and heat of melting $L_m$ = 0.48 MJ/kg [17]:

| Route | Heat $q$ | Electricity $e_{split}$ | Limits |
|---|---|---|---|
| Hydrogen reduction, $T_p$ = 1,300 K | $\dfrac{\bar c(T_p-250)}{0.8\,y}$ | 6.20 | Only iron oxide reacts: $y\le0.223\,x_{FeO}$, which is 1.1% for 5% FeO highlands and 4.0% for 18% FeO mare |
| Carbothermal, 1,900 K | $\dfrac{\bar c(T_p-250)+L_m}{0.7\,y}+\dfrac{2.94}{0.7}$ kWh/kg | 6.20 | Loses carbon: 0.1% of the methane cycled must be imported (Tuned) |
| Molten electrolysis, 1,900 K | None | $\dfrac1{0.75}\left[\dfrac{\bar c(T_p-250)+L_m}{y}+e_m(y)\right]$ | Electrode life 2,000 h (Tuned). Also yields iron and silicon. |

The 0.7, 0.75 and 0.8 are efficiencies (Tuned). $e_m$ is the least energy of the oxides in the order in which they split: the first $0.223\,x_{FeO}$ of yield from iron oxide at 4.72 kWh/kg, the next $0.533\,x_{SiO_2}$ from silica at 7.91, the rest from alumina at 9.70. For mare soil with 45% silica it is 7.06, 7.40 and 7.90 at yields of 15, 25 and 35%.

| Route | Yield | kWh per kg of liquid oxygen | 10 t a year at 70% running: soil, equipment, power | Status |
|---|---|---|---|---|
| Hydrogen reduction | 1%, **2%**, 3.5% | 49, **29**, 21 | 500 t, 1.1 t, 48 kW | Ground-tested |
| Carbothermal | 8%, **12%**, 20% | 26, **22**, 19 | 83 t, 0.83 t, 36 kW | Ground-tested |
| Molten electrolysis | 15%, **25%**, 35% | 22, **20**, 20 | 40 t, 0.40 t, 33 kW | Ground-tested, small |

The carbothermal figures are the least certain: a published design with a 30% margin needs twice ours (section 8). Sorting out the ilmenite first raises $y$: soil with 10% ilmenite, enriched six times and 47% converted, gives 3.0% [22]. NASA field-tested two such plants in 2008 [4] and has run carbothermal reduction on simulated soil in a vacuum chamber [5].

**Mars.** Carbon dioxide is frozen out of the air on a plate at 140 K. The air holds it at about 580 Pa, so it only freezes below 147 K, or 144 K in the season of lowest pressure. Cooling it from 210 K and depositing it takes 643 kJ/kg (unconfirmed), and with the cooler law of THP-M7 at $f_C$ = 0.15 this costs $e_{CO_2}$ = 0.93 kWh per kg.

| Product | Chain | kWh per kg |
|---|---|---|
| Liquid oxygen from air | 5.5 kg CO₂ per kg (half is used), 1.35 V, 1.0 kWh of cell heating, liquefaction, × 1.40 | 15.7 |
| Water from ice melted in place | Warm 63 K, melt, 50% efficient | 0.28 (heat) |
| Water from soil: sulfate, clay, typical | Yields 8.6% at 423 K, 2.7% and 1.3% at 573 K [14]; $[0.89\ \text{kJ/(kg K)}\,(T-210)/w+2.9\ \text{MJ/kg}]/0.6$ | 2.4, 6.9, 12.9 (heat) |
| Methane and oxygen at 3.6:1 from ice | Below | 9.3 |

**Worked plant for a Mars return.** For propellant mass $m$ at oxygen-to-methane ratio $OF$: methane $m_{CH_4}=m/(1+OF)$, carbon dioxide $2.743\,m_{CH_4}$, water $2.246\,m_{CH_4}$. Twice that amount of water passes through the electrolyzer, because the Sabatier reactor returns half. Oxygen comes out at 3.99 to 1, so an engine running at 3.6 leaves a surplus for the crew.

| | Ascent vehicle, 30 t at 3.3:1, 480 days | Large ship, 1,200 t at 3.6:1, 500 days |
|---|---|---|
| Methane, oxygen used, oxygen spare | 7.0, 23.0, 4.8 t | 261, 939, 101 t |
| Ice, carbon dioxide | 15.7, 19.1 t | 586, 716 t |
| Energy | 331 MWh | 11.1 GWh |
| Mean power, running 90% of the time | 32 kW | **1,030 kW** |
| Plant without power supply | 0.8 t | 17 t |
| Power plant | 1.3 t | 13.5 t |

Electrolysis takes 81% of the large plant's energy before the allowance. With sulfate soil in place of ice that plant needs 1,140 kW. Power-plant mass here is $0.96\ \text{t}+12.2\ \text{kg/kW}$, the straight line through the 28 kW and 1,020 kW plants of THP-M16. Its narrow shadow shield does not protect people walking around it, so on a surface it is buried as in M9, which costs digging and no cargo.

**Asteroids (Studied).** Water is locked in clay minerals. Baking from 200 to 900 K costs $[c\,\Delta T/w+3.5\ \text{MJ/kg}]/0.6$ of heat, with $c$ = 1.0 kJ/(kg K): 5.7 kWh per kg at 8% water (CM type) and 3.8 at 15% (CI type), both contents unconfirmed. Metal-rich bodies are iron with 8% nickel, cut and melted at 0.5 kWh/kg. Anchoring and bagging loose rock add 1 hour of robot time per tonne (Tuned).

**Titan and the outer moons (Studied).** On Titan methane is drawn from air at 94 K and 147 kPa. Oxygen boils there at 146 kPa, so it stays liquid in an uncooled tank. It must come from water ice: 0.24 kWh of heat per kg to melt, then electrolysis, all on reactor power. Ice moons use the melting row above with $T_a$ from document 06. On Europa and Io the dose from SWX-M10 limits electronics and crews before energy does.

**Machine behavior in Live.** A machine warms up for 6 h (furnaces) or 1 h (others) at full power with no output, and cools over 12 h, all Tuned. A cold start wears it like 20 h of running. Water with over 10 ppm of sulfur or chlorine poisons the electrolyzer, which loses 1% of its life per kg of contaminant per m² of cell (Tuned).

### IND-M5 Launch sites and depots

**F0. Established arithmetic, Tuned losses. State: 6 per site or depot. 30 operations per event.** With production plus delivery $\dot M$ (kg/day), boil-off $\dot M_{boil}$ (kg/day), tank capacity $S_m$, propellant per launch $m$, loss fraction $\ell$ = 0.10 for chilling, venting and boil-off during loading (0.33 for oxygen in the bare tanks of early rockets, below), a scrub that wastes $\ell_s$ = 0.05 of the load (0.33 for that oxygen), $p_s$ the share of past countdowns that were scrubbed, pad turnaround $t_{pad}$ (days), and $t_s$ the days a scrub closes the pad (2 for early rockets, 0 for a site built for fast reuse, Tuned):

$$N_{day}=\min\left[\frac{\dot M-\dot M_{boil}}{m(1+\ell)+m\ell_sp_s/(1-p_s)},\ \frac1{t_{pad}+t_sp_s/(1-p_s)}\right],\qquad n_{burst}=\left\lfloor\frac{S_m-\dot M\Delta t}{m(1+\ell)-\dot M\Delta t}\right\rfloor$$

$n_{burst}$ is how many launches full tanks support at a spacing of $\Delta t$ days. If $\dot M\Delta t\ge m(1+\ell)$, supply never limits the burst. Each propellant is checked and the worst one rules. These are planning figures. Actual launches, scrubs and delegated flights ([foundations 4.4](00-foundations.md#44-delegated-flights)) draw on the stocks. A site that makes 1,200 t of oxygen a day and stores 10,000 t, for a rocket that takes 3,600 t and scrubs one countdown in five, sustains a launch every 3.3 days, or three on consecutive days.

**Loading.** Time to load is $t_{chill}+m/\dot m_{fill}+t_{top}$, with flow owned by PRP-M17. The third Starship version loaded for 37 minutes in its May 2026 countdown [6], and 5,000 t is reported for one of its fueling tests [7] (unconfirmed), a mean of 2.3 t/s. We use $\dot m_{fill}$ = 2.6 t/s for that class, 5 minutes to chill and 2 to top off (Tuned).

Rockets of the 1950s and 1960s load far more slowly. The rates below are Tuned to the published times beside them. Small trucks and pumps fill the first two classes with fuel and then oxygen, so their two filling times add. Fixed ground equipment fills the other two with both at once, so the longer one counts.

| Class | Propellant | Fill rate, each propellant | Chill, top-off | Time to load | Published |
|---|---|---|---|---|---|
| V-2 | 8.7 t | 6 kg/s | 10, 5 min | 39 min | Alcohol in about 10 minutes, oxygen no more than an hour before firing [26] |
| Redstone | 25 t | 6 kg/s | 10, 5 min | 84 min | None found |
| Thor | 45 t | 100 kg/s | 5, 2 min | 12 min | About 15 minutes for the whole sequence, with raising the missile [27] |
| Atlas | 120 t | 100 kg/s | 5, 2 min | 21 min | None found |

Their oxygen tanks are bare metal. A 1965 study of Atlas-Centaur launches [28] gives flows from which the full Atlas tank boils off 13% of its oxygen an hour, and a whole countdown loses a third of the load to chilling, boil-off and bleeds. That is the 0.33 above. Topping off therefore runs until launch, and a loaded rocket of this kind may be held for 2 hours at most, the limit reported for Thor [29].

**Pad turnaround**, from one launch to the next on the same pad, is 28 days for these rockets (Tuned). The middle interval was 27 to 40 days on three Thor pads in 1957 to 1959, with a shortest of 13 [30], and 55 to 77 days on three Atlas pads in the 1960s [31]. A site built for fast reuse gets 1 day (Tuned, not yet shown by any). A scrub after loading closes the pad for 2 days, as the 1965 study assumed. The pad, not the propellant, then limits an early site: a 25 t rocket needs 14 t of oxygen, and a plant that makes 5 t a day with 20 t of storage could supply one every four days, but one pad allows 1.04 launches in a 30-day month when three countdowns in ten are scrubbed.

**Energy on Earth.** Separating oxygen from air needs at least 0.053 kWh/kg. Making and liquefying it takes 0.45, liquefying methane 0.35, and hydrogen by electrolysis and liquefaction 65 (all Tuned). One 5,000 t launch a day needs 4,300 t of oxygen, 1,200 t of methane and a steady 98 MW.

**Depots (Studied for large cryogenic transfers).** With need $m_r$, delivered load $d$, fixed boil-off $b$ (kg/day, from 02 and 06) and spacing $\Delta t$:

$$n=\left\lceil\frac{m_r-b\Delta t}{d-b\Delta t}\right\rceil$$

To put 1,200 t aboard with weekly deliveries of 100 t takes 13 flights if 0.5 t a day boils off, and 18 if 5 t a day does. If $d\le b\Delta t$ the depot can never fill, and the game says so.

### IND-M6 Materials, equipment and closure

**F0. Least energies Established, the rest Tuned.**

| Product | Least energy, kWh/kg | Used in the game | Oxygen made alongside, kg/kg | Status |
|---|---|---|---|---|
| Iron from FeO | 1.35 | 3.0 | 0.29 | Ground-tested |
| Titanium from TiO₂ | 5.48 | 12 | 0.67 | Studied off Earth |
| Magnesium from MgO | 6.88 | 15 | 0.66 | Studied off Earth |
| Aluminum from Al₂O₃ | 8.63 | 19 | 0.89 | Studied off Earth |
| Silicon from SiO₂ | 9.01 | 20 | 1.14 | Ground-tested; solar cells from it Studied |
| Cast or fused soil, glass | | 1.0 | | Ground-tested |
| Sintered soil at 1,350 K | | 0.64 | | Ground-tested |

The third column is the least energy over an efficiency of 0.45. It includes the oxygen, so a base that already makes oxygen by molten electrolysis gets iron and silicon for the cost of separating them (0.5 kWh/kg, Tuned).

**Equipment mass** is $m=k\,G^{0.85}$ kg, where $G$ is rated output in kg/h. The values of $k$ for Mars machines are fitted to the mass charts of the NASA study [14], which include 15% for structure and 20% for growth. Molten electrolysis is fitted to a published design [21] with the same margins added. The other lunar values are Tuned. Use the formula from 0.1 to 500 kg/h. Below that, hold the mass at the 0.1 kg/h value. Above it, install several units.

| Machine | $k$ | Machine | $k$ |
|---|---|---|---|
| Digging and hauling, per kg/h of soil | 4.3 | Hydrogen reduction, O₂ | 600 |
| Baking soil, water | 415 | Carbothermal, O₂ | 500 |
| Melting ice in place, water | 60 | Molten electrolysis, O₂ | 230 |
| Water electrolysis with dryers, water | 85 | Air electrolysis, O₂ | 170 |
| CO₂ freezer, CO₂ | 60 | Liquefy O₂, CH₄, H₂ | 22, 59, 550 |
| Sabatier with separators, CH₄ | 450 | Refining and casting metal | 700 |

**Closure.** The closure ratio $C$ is the share of equipment mass that can be made from local material. Each part below has a tier. Under it the part is imported. From it up, 95% of the mass is local and 5% still imported.

| Part of the equipment | Share of mass | Local from tier |
|---|---|---|
| Plates, beams, housings | 44% | 2, casting and rolling |
| Glass, ceramic, insulation | 8% | 2 |
| Tanks and pipes | 14% | 3, welding and wire |
| Motors and wiring | 12% | 3 |
| Solar cells and mirrors | 5% | 3 |
| Polymers, seals, lubricants | 6% | 4, carbon chemistry and precision work |
| Bearings, gears, precision parts | 5% | 4 |
| Catalysts, electrodes, membranes | 3% | 5, **Speculative** |
| Electronics and sensors | 3% | 5, **Speculative** |

Tier 1 makes water, oxygen and bricks and has $C$ = 0. Tiers 2 to 5 have $C$ = 0.49, 0.79, 0.89 and 0.95. Tier 4 needs carbon, which Mars and Titan have and the Moon almost lacks. The shares are Tuned.

**Growth.** Equipment $M$ (t) that makes $u$ of its own mass in new equipment per year, wears out over a life $\Lambda$ (years) and gets imports $I$ (t/yr):

$$\frac{dM}{dt}=\min\left(uM,\ \frac{I}{1-C}\right)-\frac M\Lambda$$

$1/\Lambda$ is the yearly share of spares (M10) plus 5% of whole machines retired (Tuned), which gives 13 years for the settlement in M10 and less for hard-worked plants. Below $M_s=I/[u(1-C)]$ equipment follows $M=M_0e^{(u-1/\Lambda)t}$ and shrinks if $u<1/\Lambda$. After that $M=M_\infty+(M_s-M_\infty)e^{-(t-t_s)/\Lambda}$ with a ceiling

$$M_\infty=\frac{\Lambda I}{1-C}$$

With 10 t of imports a year and a 10-year life the ceiling is 198 t at tier 2, 473 t at tier 3, 935 t at tier 4 and 2,000 t at tier 5. Working harder therefore doesn't make a colony independent. Only raising $C$ or $\Lambda$ does. An example that starts at 100 t with $u$ = 0.5 per year at tier 4 becomes import-limited after 1.6 years and reaches 816 t in year 20.

**Landing pads.** SRF-M7 uses three. Sintered soil 0.1 m thick and 30 m in radius is 650 t and takes 417 MWh. It behaves as the bare-concrete row of document 09. Cast tiles over compacted soil cost 1.6 times that energy and spall half as fast (Tuned). A gravel blanket stops 80% of the erosion under small landers and none under large ones (Tuned). A pad removes all soil erosion inside its radius.

### IND-M7 Orbital assembly and shipyards

**F0. Hours fitted to two flights, the rest Tuned. Assembly by crew and arm: Flown. Shipyards, welding of primary structure and robot crews: Studied. State: 6 per job, 4 per joint group. 50 operations per event.** Every build is a list of jobs, each with a count of joints. The time for a job is

$$t_{job}=\frac{t_1}{n_{team}\,\max(PF,0.05)}\sum_{k=k_0}^{k_0+n-1}k^{\log_2 0.85}$$

Here $t_1$ is the time for the first joint, $n$ the number of joints, $k_0$ − 1 how many of that type this crew has already made, $n_{team}$ the number of teams that can work without crowding, and $PF$ the performance factor for manual work from CREW (CRW-M19), or 1 for robots. Each doubling of experience cuts the time by 15% (Tuned). For the sum use $[(k_0+n-\tfrac12)^{\beta}-(k_0-\tfrac12)^{\beta}]/\beta$ with $\beta=1+\log_2 0.85$, which is within 1.4% for one joint and 0.05% for a hundred.

| Joint | First-joint time $t_1$ | Team | Strength and stiffness kept (for 03) |
|---|---|---|---|
| Truss strut, snapped in by hand | 16 s for every strut, learning off (fitted) | 2 suited | 0.9, 0.8 |
| Truss strut, by robot | 10 min | 1 arm | 0.9, 0.8 |
| Berthed 20 t module, bolts and utilities | 78 h of spacewalk (fitted), in proportion to mass | 2 suited, 1 inside | 1.0, 0.9 |
| Bolted flange, per m | 0.5 h | 2 suited or 1 arm | 0.8, 0.8 |
| Weld, per m and mm of thickness | 0.1 h | 1 arm | 0.7 of parent in aluminum, 0.95 |
| Weld inspection, per m | 0.2 h | 1 arm | See below |

**Where the hours come from.** In 1985 two suited astronauts built a truss of ten bays, 93 struts and 33 nodes in the Shuttle's payload bay in 25.5 minutes, with an assembly fixture and the parts beside them [8]. That is 16 s per strut. Station assembly and maintenance had taken 159 spacewalks and 1,003 hours by May 2011 [19] for 420 t [20]. Spread over 21 units of 20 t with the learning above, the first takes 78 hours. A shipyard nears the first rate only if its ships are designed for it.

**What a suited hour costs.** With preparation, cleanup and a helper inside, each crew-hour outside costs 2.3 crew-hours (Tuned). A 5,000 t ship made of 250 identical 20 t modules needs 6,900 h of spacewalks. At three spacewalks a week that is 7 years, so shipyards need robots.

**Quality.** Each joint group has a hidden strength factor fixed at build by document 10 from the maker's $PF$, with a 2% chance per 100 joints of a weak one (Tuned). Each flaw also has the fixed visibility number of FLR-M6: inspection finds a weak weld if the number is below 0.90 and a bad bolt if it is below 0.98 (Tuned). A proof load finds every joint weaker than its level.

**What orbital assembly does to a design.** Each part carries an origin flag: launched assembled, launched in pieces and joined in orbit, or made in orbit from stock. STR-M2 uses it to choose the load cases, so parts that never see a launch as one structure are not sized for it. Take a spine 200 m long carrying 400 t spread evenly, made of three aluminum members (70 GPa, 100 MPa allowed) at the corners of a triangle with 5 m sides. At 0.01 g, strength asks for a cross-section $A_m$ of 1.3 cm² in each. A first free bending mode of 0.1 Hz, which the autopilot needs, asks for 29 cm² and 4.7 t for the three, with $I=A_mb^2/2$ for spacing $b$. A 4 g launch would ask for 520 cm². Ships built in orbit are sized by stiffness and joints, look like trusses, and can never land.

### IND-M8 Mass drivers and tethers

**F1. Mechanics Established. Status Studied: only short laboratory tracks and unloaded tethers have been demonstrated. State: 4 each. 30 operations per event.**

**Mass driver.** For launch speed $v$ and acceleration $a$, length is $v^2/2a$ and electric energy $v^2/2\eta_m$ per kg, with $\eta_m$ = 0.7 (Tuned). From the Moon at 2.4 km/s and 1,000 m/s² the track is 2.9 km long and uses 1.14 kWh per kg. Moving 600,000 t a year takes 78 MW. At the 30 m/s² that people can take lying down, the track is 96 km. Only raw material, metal and tanks ride the short one. Speed scatter of 1 mm/s (Tuned) spreads the stream, and document 01 flies one representative payload per batch to the catcher. The track feels a recoil force equal to mean mass flow times speed.

**Spinning tether.** A tapered arm whose tip moves at $v$ relative to its center has mass

$$\frac{m_{tether}}{m_{tip}}=\sqrt\pi\,x\,e^{x^2}\operatorname{erf}(x),\qquad x=\frac v{v_c},\qquad v_c=\sqrt{\frac{2\sigma}{\rho\,SF}}$$

For Zylon fiber (5.8 GPa, 1,560 kg/m³, unconfirmed) at a safety factor $SF$ of 2, $v_c$ = 1.93 km/s.

| Tip speed | 1.0 km/s | 1.7 | 2.4 | 3.5 |
|---|---|---|---|---|
| One arm's mass per payload mass | 0.65 | 2.7 | 9.6 | 86 |

Double it for a balanced pair. The tether's orbit loses exactly the momentum and energy the payload gains, and electric thrusters or incoming cargo must return them. Meteoroid cuts come from FLR-M10 over an area of length times width. A lunar elevator hanging toward Earth is Studied. One from Earth's surface needs material that does not exist, so it is Speculative and not offered.

### IND-M9 Habitats and shielding

**F1, Established for pressure and dose, Tuned for layer masses. State: 6 per habitat. 60 operations at design time.** Dose behind cover comes from SWX-M9 and SWX-M12, and heat loss from document 06.

| Kind | Status | Shell mass | What sets it |
|---|---|---|---|
| Rigid module | Flown | STR-M14 | Handling gauge and debris, not pressure |
| Inflatable | Flown as a small test module | $2pV\rho\,SF/\sigma$ for the woven layer, with $\sigma$ = 1.0 GPa in each direction of the cloth, $\rho$ = 1,400 kg/m³, $SF$ = 4, plus 12 kg/m² of bladder, debris and insulation layers (Tuned) | The surface layers. An 8 m by 20 m cylinder at 101 kPa needs 1.1 t of cloth and 7.2 t of layers. |
| Buried module | Studied | As above, plus a frame for cover before inflation: 25 kg/m² (Tuned) | Soil moving: 3 t/m² of roof |
| Printed or arched soil shell | Ground-tested on Earth | 0.5 m of cast soil, 1.0 kWh/kg, plus a gas-tight liner of 3 kg/m² (Tuned) | Air pressure, see below |
| Rotating | Studied | STR-M15, with its allowance of 1.3 for structure made in orbit | Radius and shielding |

**Soil cover does not hold the air in.** At 55 kPa, balancing cabin pressure takes 19 m of packed soil (1,800 kg/m³) on the Moon and 8 m on Mars. Under the 3 t/m² that radiation asks for, the net force is still outward, at 50 and 44 kPa. A printed shell is brittle in tension, so it only works around a separate pressure vessel or when tied down.

**Cover.** 3 t/m² of soil, about 1.9 m as loosely placed, brings the dose to 50 mSv a year on Mars and 62 on the Moon (SWX-M12). With 40 m² of roof per person that is 120 t per person, dug and placed at 0.05 machine-hours per tonne (Tuned).

**Rotating habitats** need $R_h=a_f/\Omega^2$: 224 m for 1 g at 2 rpm, 21 m for Mars gravity at 4 rpm. Shield mass is $m_{sh}=\sigma_{sh}A$, with $\sigma_{sh}$ in kg/m² and $A$ the surface shielded. NASA's 1975 torus study chose 4.5 t/m² for 5 mSv a year, over a tube of 830 m by 65 m radius [9]. That is 9.6 million tonnes, nearly 1,000 t for each of its 10,000 people, and structure and air add 2%. Such wheels must wait for mass drivers. The shield should stand still around the wheel: turning with it at 1 rpm, it would load the hoop with 21 times the pressure force.

### IND-M10 Food, people, labor and spares

**F1 for crops, F0 for the rest. Area and power Established in form, Tuned in numbers. State: 8 per crop area, 6 per labor pool. 60 operations a day.** Needs are the daily totals of CRW-M1 and the water ledger of CRW-M8 times head count.

**Crops.** Light $L$ (mol of photosynthetic photons per m² per day) becomes dry growth and edible energy:

$$G=Y\,L,\qquad E_{food}=Y\,L\,h_i\,E_b,\qquad A_{person}=\frac{12.78\ \text{MJ/day}}{E_{food}},\qquad P_{lamp}=\frac{10^6L}{86400\,\eta_{lamp}}$$

$G$ is in g/m²/day, $E_{food}$ in kJ/m²/day and $P_{lamp}$ in W/m². $Y$ = 0.76 g/mol for a mixed diet, fitted to Lunar Palace 1 (section 8), and 1.0 for wheat alone. The edible share $h_i$ is 0.45 and $E_b$ = 17.5 kJ/g (unconfirmed). Lamps give $\eta_{lamp}$ = 3.0 μmol/J (Tuned). Valid for $L$ from 10 to 100 mol/m²/day for the mixed diet and to 150 for wheat. Above that, growth is held. A day with $L$ below 10 adds one to `crop_dark_days`, and the share of the standing crop lost is $\mathrm{clamp}((d-10)/10,0,1)$ for $d$ dark days in a row (Tuned).

| Light | Area per person | Lamp power per person |
|---|---|---|
| 300 μmol/m²/s for 16 h | 124 m² | 8.2 kW |
| 600 for 16 h | 62 m² | 8.2 kW |
| 1,000 for 20 h | 30 m² | 8.2 kW |
| Direct sunlight in Earth orbit through a window, held at 100 mol/m²/day | 21 m² | None |
| Direct sunlight on Mars through a roof, clear skies | 134 m² | None |

Area trades against light, but only a better lamp or crop changes the power per person. A wheat diet would need 6.3 kW. A farm that grows all food also makes all oxygen, with about as much inedible biomass again to compost or burn. Crops move 6.1 kg of water per m² per day [10], which returns through the air coolers. A new farm yields nothing for 80 days and all of it from 160 (Tuned).

**Closed systems so far.** Lunar Palace 1 kept four people at a time for 370 days with 98.2% closure and grew 73% of their dry food on 120 m² [10]. In Siberia, BIOS-3 kept three people for up to 180 days with nearly all air, about 95% of water and about half the food recycled. In Arizona, Biosphere 2 fed eight people for two years with about 80% of their food from 0.2 hectares, but its oxygen fell from 21% to about 14% as soil and concrete took up gas. (The last two are unconfirmed.)

Closure is defined as $1-m_{in}/m_{used}$ per day, with $m_{used}$ all oxygen, food and water consumed. Heavy water use flatters it, so the game shows kg imported per person-day beside it.

**Labor.** Available hours are 1,900 per working adult per year times $PF$ from CREW, with 60% of a settlement working. Needs, all Tuned: 0.02 h per m² of crop per day, 15 h per tonne of equipment per year, and 500 h per resident per year for health, teaching, kitchens and administration. Robots supply hours at 0.3 of a person's rate for listed tasks. If labor falls short, maintenance is cut last by default. Work left undone multiplies the rate of use in FLR-M2 by $1+2\times$ the share of maintenance missed (Tuned).

**Spares.** FLR-M6 gives the yearly spares of a class as 0.3 of its mass over its mean life. With Tuned mixes of its classes, the yearly shares of mass are:

| Group | Spares a year |
|---|---|
| Habitat shells, tanks | 0.4% |
| Crop racks, lamps, pumps; power and heat rejection | 2% |
| Shops and vehicles | 5% |
| Life support (document 07's mix) | 8.4% |
| Water and gas plants | 12% |
| Diggers and furnaces | 60% per year of running |

A share $1-C$ is imported.

**Worked settlement: 100 people on Mars at 600 μmol/m²/s, lamps for all light.**

| | All food grown | A quarter grown |
|---|---|---|
| Crop area | 6,180 m² | 1,540 m² |
| Electric power: lamps, life support, other, pumps and coolers | 824 + 45 + 150 + 153 = 1,170 kW | 206 + 45 + 150 + 60 = 461 kW |
| Radiator at 300 K if all of it is rejected, with the sink ignored; at 210 K | 1,670; 2,200 m² | 660; 870 m² |
| Equipment: habitat, life support, crops, power, shops and vehicles | 400 + 80 + 494 + 15 + 300 = 1,290 t | 400 + 80 + 124 + 7 + 300 = 910 t |
| Spares, and whole machines retired at 5% a year | 34 + 64 t a year | 26 + 46 t a year |
| Share of those imported at tier 3 | 20.7 t a year | 15.1 t a year |
| Dry food imported (0.80 kg per person-day, CRW-M1) | 0 | 21.9 t a year |
| Labor needed over labor available | 100% | 66% |

The full farm needs 20.7 t of cargo a year and the partial one 37.0. That saving costs 710 kW, 380 t of equipment and every spare hour the population has, so a settlement of 100 struggles to feed itself and build anything.

### IND-M11 Population

**F0. Arithmetic Established; every rate off Earth Speculative. State: 200 values (100 one-year ages of two sexes). 1,000 operations a year.** Up to 200 people are individuals in document 07. Above that, residents beyond the first 200 are whole numbers in age bins. Once a year each bin moves up by one after survival, and births and arrivals are added. Fractions are carried to the next year.

The defaults are Tuned: yearly survival 0.9985 below age 80 and 0.89 from 80 on, 0.995 for a newborn's first year, half of births girls, and births spread evenly over a woman's ages from 20 to 39. The player sets housing, health care and immigration, never who has children. Births follow household preference, a number in the settlement's charter between 0 and 3 children per woman.

- A thousand settlers aged 20 to 44 with no arrivals become 650 people in 50 years, none of working age, if there are no births, and 1,480 with 33% of working age at 2.1 children per woman.
- Diversity kept after $g$ generations is $(1-1/2N_e)^g$, with $N_e$ the number of parents of the next generation. If that is a third of the people, 100 founders keep 86% after ten generations, 500 keep 97% and 5,000 keep 99.7%. Published estimates of a viable isolated group run from about 100 people with managed parentage [11] to tens of thousands [12] (both unconfirmed). The game shows the figure without a pass mark.
- No mammal's full life cycle has been completed in Mars or Moon gravity. Births in such settlements carry the Speculative label on screen.

### IND-M12 From rooms to ledger and back

**Exact in mass. State: the ledger of M2 plus a template of 8 values per compartment, 4 per tank and 3 per machine. About 5,000 operations per conversion.** The detailed base is the compartments, tanks, machines and people of documents 06, 07 and 10.

**Reducing.** Allowed when the Coast conditions of foundations 4.1 hold for the base, apart from the routine work outside described in section 4.

1. For each commodity, add up every place that holds it in a fixed order and round to whole milligrams. Keep the remainder, below 0.5 mg, as a double.
2. Save the template: cabin gas masses at their set points, each tank's share of its commodity, and each machine's mode and schedule.
3. Turn machines and people into recipes at their mean rate over one local day. A machine that only runs in daylight gets its daylight share. Battery round-trip losses from document 06 are added to its energy.
4. Wear rates become use per day in FLR-M2, and thermal extremes come from THP's repeating day.

**Expanding.**

1. Fill cabins to the saved gas masses. If the ledger holds too little of a gas, every cabin gets the same fraction, and that fraction is an alarm.
2. Fill tanks by saved share up to capacity, then pour what is left into tanks in order of their number. The last tank takes the exact remainder.
3. Set schedules by the local time of day, people by their timetable, batteries by the repeating day at that hour, and temperatures by THP's hand-off.
4. Compare the sum of all holders with the ledger. Any difference above 10⁻⁹ of the total is logged as an error.

The 12-person test base of section 8 has linear machines, so it proves the bookkeeping and not the behavior of real ones (target IND-V20).

**Energy** crosses the same way. Heat stored in structure stays with THP's slow nodes, and all electric power used in the ledger is reported to document 06 as heat, less what recipes store in chemical bonds.

### IND-M13 Fusion fuel

**F1. Abundances Measured for the Moon and Jupiter, partly assumed for Saturn and Uranus. Extraction Speculative. State: 2 per site.** Helium-3 burned with deuterium releases 18.35 MeV per pair, or 5.87 × 10¹⁴ J per kg of helium-3.

**Lunar soil** holds 9 to 18 parts per billion in Apollo 11 samples, 11.8 on average [23], and less in the highlands. WLD-M7 uses 10 for the plains. Heating it from 30 to 700 °C drives the gas off. With heat capacity 0.95 kJ/(kg K), 85% of the heat recovered and 85% of the gas caught (Tuned):

| Soil grade | Soil per kg of helium-3 | Heat per kg | Fusion energy over that heat |
|---|---|---|---|
| 4 ppb | 294,000 t | 29 TJ | 20 |
| 10 ppb | 118,000 t | 12 TJ | 50 |
| 20 ppb | 59,000 t | 5.9 TJ | 100 |

One tonne at 10 ppb means stripping 23 km² to a depth of 3 m. Without heat recovery the ratio there is 7.5. The same soil gives hydrogen, carbon and nitrogen in amounts thousands of times larger (unconfirmed).

**Giant planets.** Collecting the gas and climbing to orbit are ADV-M15.

| Planet | Helium per H₂, by number | Helium-3 by mass | Gas per kg of helium-3 |
|---|---|---|---|
| Jupiter | 0.157, with ³He/⁴He 1.66 × 10⁻⁴ [13] | 30 ppm | 34 t |
| Saturn | 0.034 from [constants](reference/constants.md), poorly known; isotope ratio **assumed** equal to Jupiter's | 8 ppm | 127 t |
| Uranus | 0.18, from a helium share of 0.152 ± 0.033 [24]; isotope ratio **assumed** equal to Jupiter's, the only one measured at a giant planet. NASA's mining studies assume 1.0 × 10⁻⁴, which gives 20 ppm and 50 t | 33 ppm | 30 t |

Separation costs no more than liquefying all the gas. At Uranus, at 20% of ideal with heat rejected at 300 K and nothing recovered, that is 1.8 TJ per kg of helium-3, 1/320 of the fuel's worth.

**Deuterium** is easy by comparison. Earth's water holds 1 kg in 29 t. Martian air has 5.5 ± 2 to 6 ± 1 times Earth's ratio [25]. At 5.5 times, 1 kg is in 5.2 t of water. Splitting water only for this costs 160 MWh per kg on Earth and 29 on Mars. A propellant plant that already splits water collects it for 5 MWh per kg (Tuned).

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Detailed base. Machines step at 10 s with four states, tanks and air with documents 02, 06 and 07. M2 is solved at events to set orders, not to move mass. Assembly, digging and loading are jobs with progress. |
| Coast | The same, with machines at mean rates and closed-form stocks over steps up to 600 s. |
| Campaign | Ledger only, by M2 and M5 to M11. Crops, spares and wear advance at least once every 10 days. |

**Construction and work outside.** A spacewalk or a berthing keeps the vehicles involved out of Coast, and a site that works outside every week would hold the campaign at 10× for years. Outside work on a site's standing schedule is therefore charged to the ledger in Campaign: hours from M7, use of suits and tools through FLR-M2, and dose for the time outside. When a suit, tool or joint reaches its hidden limit, or a consumable falls short, that is an event, and the site opens in Live with the crew at work. A job that the player commands step by step runs in Live.

At one simulated year in 3 s, a settlement with an event a day needs about 120 events a second.

Hand-offs conserve every commodity to the milligram, wear and labor backlogs exactly, energy through THP, and people one for one. Document 10 keys hidden limits to a machine's serial number, so a base in Campaign has the failures it would have had in Live.

Events added to the warp-down list: a crew stock below its reserve, crew demand not met, labor for maintenance below 80% of need for 30 days, a crop failure once someone has seen it, and a finished construction milestone if the player asks.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Sun, ground temperature, air pressure, dust | |
| GROUND | Soil class and parameters at a dig or pad | |
| FLUID | Tank and cabin contents | Production and consumption per tank |
| POWER | Supply until the next event | Demand and priority of every machine |
| HEAT | | All electric input less energy stored in products |
| MASS | | Mass and place of cargo, stockpiles, soil cover and modules added to a structure, with their origin flag. Soil cover in kg/m² for the shield map, soil and hydrogen-rich material apart |
| DOSE | Dose behind cover, for sizing | |
| CREW | Head count, $PF$ by task type, incapacitation | |
| HEALTH | Condition of every machine | Use per machine in its own units, joint strength factors |
| BELIEF | The estimated grade at a digging site, for planning. The dig itself takes the true grade from WLD-M7. | Grades met while digging |
| COMMAND | Priorities, orders, schedules | |
| **STOCK** (owned here) | | Per site: kg of each commodity, spare parts, labor hours, production rates, limiting resource, time to the next event |

## 6. Computing cost

| Object | State, 64-bit values | Operations | Longest step |
|---|---|---|---|
| Machine in Live | 4 | 40 per step | 10 s |
| Settlement ledger, 26 commodities and 30 processes | 112, plus about 90 remainders, 200 for population and 60 for crops, labor and jobs | 100,000 per event, at most 1.1 million | None |
| Template for expanding a base | 8 per compartment, 4 per tank, 3 per machine | 5,000 per conversion | |
| Launch site or depot | 6 | 30 per event | None |
| Construction job and its joint groups | 6, and 4 per group | 50 per event | None |
| Mass driver, tether, habitat | 4, 4, 6 | 30 to 60 per event | None |

One settlement in Campaign at full speed, with one event a day, costs about 13 million operations a second, and twenty a quarter of a billion. Each can run on its own thread, since they share nothing between arrivals. A detailed base of 60 machines costs 240 operations a second here. Powers, logarithms and the error function come from the shared math library.

## 7. Limits passed to the failure model

| Quantity | Limit | Row in document 10 |
|---|---|---|
| `dig_use`, running hours × abrasion: 1.0 lunar mare, 1.5 highlands, 3.0 icy soil below 100 K, 0.7 Mars soil | Rated 2,000 h (Tuned) | F62 |
| `furnace_cycles`, cold starts | 200 (Tuned) | F62 |
| `feed_impurity`, sulfur plus chlorine in electrolyzer water | 10 ppm by mass (Tuned) | F63 |
| `electrode_hours`, molten electrolysis | 2,000 h (Tuned) | F63 |
| `h2_in_o2`, hydrogen in oxygen product | 2% by volume warns, 4% can burn (unconfirmed) | F63 |
| `carbon_margin`, voltage below the point where carbon deposits in a CO₂ cell | 0.1 V, the margin MOXIE kept [1] | F63 |
| `joint_load / (joint_strength × factor)` | 1 | F64 |
| `spin_offset`, center of mass from the spin axis after trim ballast | 0.5 m (Tuned) | F65 |
| `tether_stress / allowable` | 1 | F75 |
| `coil_temperature`, mass driver | 400 K (Tuned) | F76 |
| `crop_dark_days` | 10 starts losses, 20 is total (Tuned) | F77 |
| `cover_pressure`, cabin pressure less soil weight on an untied printed shell | 0 | F48 |

## 8. Validation

[`checks/check_11_industry.py`](checks/check_11_industry.py) prints every worked number above in about 10 seconds. Its 57 comparisons give 38 passes, 7 misses and 12 fits. A fit had an input or a tolerance chosen with the answer in view and is never counted as a pass. The venue of every scripted case is the design script. Plant energies and masses are allowed 10%, because the published charts can be read no better than about 0.5 kW. "Memory" marks a widely quoted value that is unconfirmed, so a pass there is weak evidence.

| ID | Quantity | Computed | Expected, and source | Tolerance | Status |
|---|---|---|---|---|---|
| IND-V1 | Whole-number recipes: worst residue in mass, mg; in one element, mg/kg | 0; 0.45 | 0, analytic | 0; 2 | Checked, pass |
| IND-V2 | MOXIE oxygen at 2.0, 1.6, 1.2 A, g/h | 5.97, 4.78, 3.58 | 6.0, 4.8, 3.6 [1] | 2% | Checked, pass |
| IND-V3 | Least work to liquefy O₂, CH₄, N₂, H₂ from 300 K, kJ/kg | 635, 1,092, 769, 12,081 | 635.6, 1,091, 768.1, 12,019, memory | 1% | Checked, pass |
| IND-V4 | Growth over 20 years, closed form against small steps, t | 816.27 | 816.27, numerical | 10⁻⁶ | Checked, pass |
| IND-V5 | Two-year plant, events against 15-minute steps: shipped, soil, t; crew supply over need; mass change in both runs, mg | 238.5, 6,000.5; 1; 0, 0 | 238.5, 6,000.6; 1; 0, 0, numerical | 1%; 10⁻⁶; 0 | Checked, pass |
| IND-V6 | Rate solver against an independent one, 200 random networks | 3 × 10⁻¹⁴ | 0, numerical | 10⁻⁷ | Checked, pass |
| IND-V6 | 40 random networks for 30 days: mass change, worst stock outside its limits, mg; 20 random lunar plants for half a year: least crew supply over need | 0, 0; 1 | 0, 0; 1, analytic | 0; 10⁻⁶ | Checked, pass |
| IND-V7 | Base to ledger and back: largest change, kg | 0 | 0, analytic | 10⁻⁹ | Checked, pass |
| IND-V8 | 30 days in ledger against 60 s steps, share of turnover; sum of rates, kg/day | 1.6 × 10⁻⁶; 2 × 10⁻¹⁵ | 0, numerical | 1%; 10⁻⁹ | Checked, pass |
| IND-V9 | Launch burst, and tanker flights in 400 cases, against loops | 0 difference | 0, numerical | 0 | Checked, pass |
| IND-V10 | Tether mass ratio at 2.4 km/s, closed form against integration | 9.5724 | 9.5724, numerical | 10⁻⁶ | Checked, pass |
| IND-V11 | 1975 torus: shield, Mt; air, kt; surface area, km² | 9.58; 42.9; 2.13 | 9.9; 44; 2.1 [9] | 10%; 10%; 5% | Checked, pass |
| IND-V12 | Lunar Palace 1: share of dry food grown inside, wheat yield | 0.96 | 0.73 [10] | 15% | Checked, **miss** |
| IND-V12 | Same, $Y$ = 0.76 | 0.73 | 0.73 [10] | 15% | Fit |
| IND-V12 | Wheat at 150 mol/m²/day: total, edible growth, g/m²/day | 150, 67.5 | 138, 60 [18] | 15% | Checked, pass |
| IND-V13 | Heat for a 556 t/h lunar helium-3 miner, MW | 14.7 | 12.3 [23] | 10% | Checked, **miss** |
| IND-V14 | NASA's ascent-vehicle plant: water, kg; oxygen, kg; CO₂, kg/h; soil, t | 15,671; 27,835; 1.66; 784 | 15,701; 27,912; 1.67; 785 [14] | 1% | Checked, pass |
| IND-V14 | Its soil heat, water-rich soil, kW | 3.9 | 4 [14] | 10% | Checked, pass |
| IND-V14 | Its soil heat, typical soil, kW | 21.0 | 18 [14] | 10% | Checked, **miss** |
| IND-V14 | Its CO₂ freezer and Sabatier reactor, kW | 2.6 | 3.3 [14] | 10% | Checked, **miss** |
| IND-V14 | Its electrolysis, oxygen and methane liquefiers, kW | 25.2, 3.5, 2.6 | 23.5, 3.1, 3.2 [14] | 10% | Fit; the liquefiers are +12% and −19% |
| IND-V14 | Its total power with water-rich soil, typical soil, oxygen only, kW | 37.7, 54.9, 38.8 | 38, 52, 34 [14] | 10% | Fit; the last is +14% |
| IND-V14 | Its mass, both propellants and oxygen only, t | 1.67, 0.93 | 1.7, 0.93 [14] | 5% | Fit |
| IND-V17 | Hydrogen reduction of enriched ilmenite, kWh/kg | 20.8 | 24.3 ± 5.8 [22] | 24% | Fit |
| IND-V18 | Molten electrolysis, 10 t a year: power, kW; mass, t | 32.7; 0.370 | 32.7; 0.373 [21] | 10% | Fit |
| IND-V18 | Same plant in a thesis of the same year, kW | 32.7 | 56.5 [15] | 10% | Checked, **miss** |
| IND-V19 | Polar plant, 2,178 t of oxygen a year, kWh per kg of oxygen | 14.3 | 11.3 [16], through [22] | 10% | Checked, **miss** |
| IND-V22 | Carbothermal plant, 10 t a year, 12% yield, kW | 25.2 | 55.7 [17] | 10% | Checked, **miss** |
| IND-V26 | 60,000 s of work at 1 mg of feed a minute, in one interval against 1,000 and 60,000, for two recipes: largest difference in any stock, mg | 0, 0 | 0, analytic | 1 | Checked, pass |
| IND-V26 | 1 mg of feed in each of 4,000 intervals, with the largest product shipped after each: the two smaller products made, mg | 1,999 | 2,000, analytic | 2 | Checked, pass |

**The NASA plant.** The study's power covers 1.2 times the production needed, and the comparison does the same. Our allowance of 1.40 came from its totals, so every part that uses the allowance is at best a fit. Soil heat does not use it. Heat for typical soil is 17% too high and the freezer and Sabatier reactor 21% too low, which partly cancel in the total.

**Lunar oxygen.** Two published designs of a molten-electrolysis plant with equal output need 32.7 and 56.5 kW. Ours follows the first, and nothing yet shows which is right. A published carbothermal plant needs 2.2 times our power, although both carry margins of 30 to 40%, and we did not find its yield stated. Our polar plant needs 26% more than an industry study whose assumptions we have not read. Lunar power figures are good to a factor of about 2, which is too coarse to rank the three dry routes.

**Helium-3.** The published heat implies soil at 0.78 kJ/(kg K). We keep 0.95, because document 06's law already gives 0.85 at 350 K and rises with temperature.

**Crops.** Wheat yields do not apply to a mixed diet, and Lunar Palace 1 published its light only as ranges, of which we took the middle. Nothing validates the mixed yield. The 15% allows for one yield standing in for an efficiency that falls from over 10% to 7% between 22 and 150 mol/m²/day [18].

**Not tested by anything:** labor, closure, spares and the masses of most lunar machines.

| Target | Test | Passes when |
|---|---|---|
| IND-V15 | Station assembly replayed flight by flight, with $t_1$ fitted on the first half | Hours of the second half within 25% |
| IND-V16 | BIOS-3 and Biosphere 2 gas balance, with oxygen lost to soil and concrete | Final oxygen within 10% |
| IND-V20 | Base with nonlinear machines, faults and a dust storm, 90 days detailed against ledger | Stocks within 1% |
| IND-V21 | Yields and rates of the hydrogen-reduction [4] and carbothermal [5] tests | Within 15% |

## 9. What is uncertain or speculative

- **Speculative:** closure above tier 3, self-feeding settlements, births and childhood away from Earth, and helium-3 from any source. Everything labeled Studied in section 3 has never been done.
- **Largest error in play:** equipment mass and labor. Together they decide how fast a colony grows.
- **Ice.** One impact at one crater gives the only direct sample. The form of the ice (frost, grains, blocks) changes digging more than grade does.
- **Unconfirmed constants that matter most:** soil heat capacity above 350 K, and the yields of all three dry oxygen routes.
- **Left out and possibly missed:** abrasion of seals by lunar dust beyond F60, plant disease beyond a single crop failure, and trace contaminants building up in recycled water over years.

## 10. Questions for other teams

- **IND-Q9 (game design).** Are settlers above 200 people anonymous, and does the charter setting for family size meet the content rules?

## 11. Sources

Opened and read, December 2026:

- [1] J. Hoffman and others, *Mars Oxygen ISRU Experiment (MOXIE): Preparing for human Mars exploration*, Science Advances, 2022. https://pmc.ncbi.nlm.nih.gov/articles/PMC9432831
- [2] CoolProp 8.1.0, Python package. Run for fluid properties.
- [3] *Detection of Water in the LCROSS Ejecta Plume*, Science, 2010. https://www.chem.uci.edu/~unicorn/old/H2A/handouts/PDFs/LCROSSPaper.pdf
- [6] Space.com, *What time is SpaceX's Starship V3 launch today? (Starship Flight 12 timeline)*, 2026. https://www.space.com/space-exploration/launches-spacecraft/what-time-is-spacex-starship-v3-launch-starship-flight-12-timeline
- [8] NASA report on the EASE/ACCESS truss flight experiment of 1985. https://ntrs.nasa.gov/citations/19880001498
- [9] NASA SP-413, *Space Settlements: A Design Study*, chapter 4, 1975 study. https://settlement.nss.org/75SummerStudy/Chapt4.html
- [10] *Establishment of a closed artificial ecosystem to ensure human long-term survival on the moon*, bioRxiv, 2021. https://www.biorxiv.org/content/10.1101/2021.01.12.426282v1.full-text
- [13] Galileo probe results on hydrogen and helium isotopes at Jupiter, 1998. https://public.websites.umich.edu/~atreya/Articles/1998_Galileo_Probe_Measurements.pdf
- [14] J. Kleinhenz and A. Paz, *An ISRU Propellant Production System to Fully Fuel a Mars Ascent Vehicle*, NASA, 2017. https://ntrs.nasa.gov/citations/20170001421, with charts from the presentation https://ntrs.nasa.gov/api/citations/20170005179/downloads/20170005179.pdf
- [15] Molten regolith electrolysis sizing model, MIT thesis, 2015 (abstract). https://dspace.mit.edu/handle/1721.1/98589
- [17] K. Ikeya and others, *Hybrid lunar ISRU plant: a comparative analysis with carbothermal reduction and water extraction*, 2025 (read in part). https://arxiv.org/html/2408.04936v2
- [18] B. Bugbee and F. Salisbury, on the limits of wheat productivity, Plant Physiology, 1988. https://pmc.ncbi.nlm.nih.gov/articles/PMC1055676
- [19] CBS News, report on the last spacewalk of STS-134, 2011. https://cbsnews.com/network/news/space/home/spacenews/files/024fefea3c4c1fb019577ba6d923d696-265.html
- [20] *International Space Station: Fast facts*. https://www.wral.com/international-space-station-fast-facts/21490360/
- [21] S. Schreiner and others, *Integrated modeling and optimization of lunar In-Situ Resource Utilization systems*, IEEE, 2015. https://sciences.ucf.edu/class/wp-content/uploads/sites/23/2017/01/Muscatello-Integrated-modeling-and-optimization-of-lunar-In-Situ-Resource-Utilization-systems-MRE.pdf
- [22] D. Leger and others, *Modeling energy requirements for oxygen production on the Moon*, PNAS, 2025. https://publikationen.bibliothek.kit.edu/1000180152
- [23] A. Olson, *Lunar Helium-3: Mining Concepts, Extraction Research, and Potential ISRU Synergies*, 2021. https://ntrs.nasa.gov/citations/20210012628
- [24] Voyager 2 measurement of helium at Uranus. https://ntrs.nasa.gov/citations/19880039587
- [25] P. Mahaffy and others, on deuterium in Martian water, Science, 2015. https://ntrs.nasa.gov/citations/20150007120

- [26] v2rocket.com, *German Mobile Firing Procedure for A-4/V-2*. https://www.v2rocket.com/start/deployment/procedure.html
- [27] BCAR.org.uk, *Thor Missile*. https://www.bcar.org.uk/thor-missile
- [28] General Dynamics, *Atlas/Centaur Launch-on-Time Study*, 1965. https://ntrs.nasa.gov/api/citations/19660001951/downloads/19660001951.pdf
- [29] Wikipedia, *Project Emily*. https://en.wikipedia.org/wiki/Project_Emily
- [30] Wikipedia, *List of Thor and Delta launches (1957–1959)*, launch dates by pad. https://en.wikipedia.org/wiki/List_of_Thor_and_Delta_launches_(1957–1959)
- [31] Wikipedia, *List of Atlas launches (1960–1969)*, launch dates by pad. https://en.wikipedia.org/wiki/List_of_Atlas_launches_(1960–1969)

Seen in search results only, so nothing here has been checked against them ([16] is quoted through [22]):

- [4] NASA field tests of lunar oxygen plants, 2008. https://phys.org/news145808234.html and https://ntrs.nasa.gov/api/citations/20110011479/downloads/20110011479.pdf
- [5] NASA, *NASA Successfully Extracts Oxygen from Lunar Soil Simulant*. https://www.nasa.gov/centers-and-facilities/johnson/nasa-successfully-extracts-oxygen-from-lunar-soil-simulant/
- [7] *SpaceX loaded 5,000 tons of fuel into Starship and Super Heavy V3 rockets*. https://zamin.uz/en/technology/200440-spacex-loaded-5000-tons-of-fuel-into-starship-and-super-heavy-v3-rockets.html
- [11] arXiv 1806.03856, minimum crew for a multi-generation voyage. https://www.arxiv.org/abs/1806.03856
- [12] *Optimal Worldship Populations*, 2014. https://www.centauri-dreams.org/2014/04/08/optimal-worldship-populations/
- [16] *Commercial Lunar Propellant Architecture: A Collaborative Study of Lunar Propellant Production*. https://research-hub.nrel.gov/en/publications/commercial-lunar-propellant-architecture-a-collaborative-study-of-2/fingerprints/
