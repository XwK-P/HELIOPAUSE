# 11. Off-world industry

This document defines how the game accounts for building and living off Earth: making propellant, digging and refining, assembling ships in orbit, and running settlements for decades. Everything in it reduces to one ledger that conserves mass to the milligram, so a base can run for a century in the background and then open up into rooms, tanks and people with nothing lost.

**Main decisions**

| Decision | Reason |
|---|---|
| Every process is a recipe with whole-number coefficients that sum to zero, and every stock is a whole number of milligrams (F0) | Mass then balances exactly on every platform and at every warp factor. Nothing drifts over a century. |
| Rates come from one small optimization, solved only when something changes (F0) | Handing out power and feed down a fixed priority list deadlocks when two machines wait for each other. In our test the list shipped at most 2% of what the same lunar plant could make. The optimizer always returns a workable answer in a bounded number of steps. |
| Energy per kilogram is computed from chemistry and heat, then divided by an efficiency (F1) | The least possible energy is a hard floor. The player can improve a plant toward it and never past it. |
| Equipment wears out, and the share of parts that can't be made locally sets how large a colony can grow (F0) | This one ratio decides whether a settlement is a home or a dependency, and it is easy to show. |
| A base has two forms, detailed and ledger, with a defined conversion each way | Documents 06 and 07 run the detailed form. The conversion loses no mass. |
| Speculative and Studied technology is allowed but labeled at the point of use | Mass drivers, shipyards, helium-3 mining and self-sufficient colonies have never been done. |

**Most important number:** making one kilogram of methane and oxygen on Mars takes about 9.2 kWh, 3.4 times the energy it gives back when burned. Refilling a 1,200 t ship within one 500-day stay therefore needs about 1 MW running day and night and 590 t of mined ice. Power, not chemistry, decides how fast anyone comes home.

**About the sources.** The shared limit on opening web pages ran out early, so only a handful of sources could be read. Values that were read are cited by number. Widely quoted values that were not confirmed are marked "(unconfirmed)" and must be checked before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees stocks with days remaining, what limits output right now (power, ore, labor, tank space or a worn machine), energy and equipment per kilogram of product, how much of each part is imported, and how many hours the population has left after keeping itself alive. The decisions these support are where to settle, which process to bring, how much power to install, when to make instead of ship, and when a crew is too small for its machines.

Owned here: extraction, refining, manufacturing, launch-site propellant supply, depots as businesses, orbital construction, and settlement ledgers. Tank physics and transfer belong to [document 02](02-propulsion.md), structures to [03](03-structures-and-mass.md), power, heat and coolers to [06](06-thermal-and-power.md), the needs of people to [07](07-life-support-and-crew.md), dose to [08](08-space-weather-and-radiation.md), digging forces and pads to [09](09-surface-contact-and-landing.md), wear to [10](10-failures-and-reliability.md), and fusion engines to [12](12-advanced-propulsion-and-deep-space.md).

**Left out:** prices and markets (a game-design matter), chemical plant dynamics faster than an hour, ore-body geometry below 100 m, crop species and soil biology, individual lives above 200 people, terraforming, and self-replicating factories. The last two have no design that would let us give honest numbers.

## 2. Fidelity decisions

| Effect | Level | Label | Technology status | Error left behind |
|---|---|---|---|---|
| Mass in recipes and stocks | F0 | Established | | None: exact to 1 mg |
| Rates and shortages | F0 | Established | | Machine cycling faster than a day is averaged. Under 0.01% on a two-year plant. |
| Chemistry and liquefaction energy | F1 | Established floor, Tuned efficiency | | Floor within 1%. Real plants vary by about 30%. |
| Heat to extract from soil | F1 | Established method, Tuned yields | See the tables | Factor of 1.5, mostly from yield and ice content |
| Equipment mass | F0 | Tuned | | Factor of 2 |
| Closure and growth | F0 | Tuned | **Speculative** above tier 3 | Factor of 2 on imports |
| Orbital assembly hours | F0 | Fitted to two flights | Flown at 420 t; shipyards Studied | Factor of 2 |
| Mass drivers, spinning tethers | F1 | Established mechanics | Studied | 20% on energy. Handling and losses are Tuned. |
| Food area and lamp power | F1 | Established method, Tuned yields | Ground-tested | 15% at steady state. Crop failures come from document 10. |
| Population | F0 | Established | **Speculative** off Earth | No data on birth or childhood in low gravity |
| Fusion fuel | F1 | Measured abundances for the Moon and Jupiter | **Speculative** | Factor of 3 in lunar soil, unknown at Uranus |

An F2 plant model, with reactor temperatures and pressures in time, would let the player tune a furnace by hand. It would not change any decision in the list above, so machines have only four live states: off, warming, running and faulted.

## 3. Models

Energies are electric unless called heat, in kWh per kg (1 kWh = 3.6 MJ). A year is 365.25 days. Constants are from [constants](reference/constants.md). Atomic masses in g/mol: H 1.008, C 12.011, N 14.007, O 15.999, Mg 24.305, Al 26.982, Si 28.085, Ca 40.078, Ti 47.867, Fe 55.845.

### IND-M1 Recipes

**F0, Established. No state.** A recipe $p$ turns feed into products. Its coefficients $a_{kp}$ are integers: milligrams of commodity $k$ per 1,000,000 mg of total feed, negative for feeds and positive for products. They are computed once from atomic masses, rounded, and then the largest feed and the largest product each take the rounding, so that the feeds sum to −1,000,000 and the products to +1,000,000 exactly. The worst error in any one element is 0.5 mg per kg.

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
| Crops (the reverse of CRW-M1) | 0.733 CO₂ + 0.267 H₂O → 0.613 O₂ + 0.387 dry biomass |

Commodities in a settlement ledger, 26 in all: O₂, N₂, H₂, CO₂, CO, CH₄ and water as gas or room-temperature stock; liquid O₂, H₂, CH₄ and N₂; dry food, inedible biomass, organic waste; soil on the stockpile, tailings, sintered and cast regolith, glass, iron, aluminum, silicon, other metals, polymers; local parts, imported parts; and fusion fuel. Energy in batteries and labor hours are not stocks here. Batteries belong to document 06, and hours that aren't used are lost. Dry food and biomass count as 51.7% carbon, 7.7% hydrogen and 40.6% oxygen by mass, which closes the crop recipe. Nitrogen and minerals in food are ignored.

### IND-M2 Rates, events and stocks

**F0, Established. State: 2 values per commodity and 2 per process. About 100,000 operations per event for 30 processes. No longest step.**

**Stocks.** Stock $S_k$ is a 64-bit integer in milligrams, which covers 9 billion tonnes. Between events every rate is constant, so stocks change linearly and the result does not depend on how the interval is cut. Over an interval $\Delta t$ (s), process $p$ running at $r_p$ (kg of feed per s) handles

$$x=10^6\,r_p\Delta t+c_p,\qquad n_p=\lfloor x\rfloor,\qquad c_p\leftarrow x-n_p$$

milligrams of feed, where $c_p$ is the fraction carried to the next interval. Each commodity changes by $n_pa_{kp}/10^6$ rounded toward zero, except the largest product, which takes whatever makes the sum zero.

**Finding the rates.** Let $x_p=r_p/R_p$ be the running fraction, where $R_p$ is capacity in kg/s: rated capacity times condition from HEALTH times the scheduled share of the day. The rates solve

$$\max\sum_pw_px_p\quad\text{with}\quad 0\le x_p\le1,\quad\sum_pe_pR_px_p\le P,\quad\sum_ph_pR_px_p\le H$$

$$\sum_pa_{kp}R_px_p\ge0\ \text{ for each empty stock},\qquad\sum_pa_{kp}R_px_p\le0\ \text{ for each full stock that can't be vented}$$

$e_p$ is electric energy (J per kg of feed), $h_p$ labor (hours per kg of feed), $P$ the power from document 06 (W) and $H$ the labor supply (hours per s). Weights $w_p$ come from the player's priorities: 1,000 for people, 1 for goods the player asked for, 0.01 for the last step before storage, and 0.001 for steps upstream.

Solve with the primal simplex method on a dense table. Rows go in this order: the upper bound of each process, empty stocks by commodity number, full stocks by commodity number, power, labor. Columns are the processes, then one slack per row. Divide each row by its largest coefficient. Choose the lowest-numbered column whose reduced cost is below −10⁻¹⁰. Choose the row with the smallest ratio among pivots above 10⁻⁹, and break ties by the lowest basis number (Bland's rule). Stop after 200 pivots at most. Everything switched off is always a feasible start, and every pivot stays feasible, so even a solution cut short obeys every limit. Twelve-process networks needed at most 31 pivots. Only the four basic operations and comparisons in a fixed order are used, so results repeat bit for bit. The script tests every row type except labor, which has the same form as power.

If the row for people comes back below 1, that is a shortage event and document 07 takes over.

**Events.** The next event is the earliest of: a stock reaching empty or full (from the rates, by division), a change in power (sunrise, sunset, dust, eclipse season), an arrival or departure, a machine reaching its wear limit or repaired, or a change of orders. A stock within 1 g of a limit is flagged, and it stays flagged until it is 0.5% of its capacity away, which stops chattering. The point where a flag is lifted is itself an event. Power is read just after each event, never at the instant of it. Events closer together than 60 s are merged. If rounding or merging would push a stock below zero or above full, the least valuable process that causes it gives way by that amount, for at most 32 rounds, and after that nothing runs in that step. In 40 random networks run for 30 days the last resort was never used.

**Small buffers.** A vessel that holds less than two days of throughput is not a ledger stock. Its two neighbors are joined into one recipe, and its contents are held as a constant "in process" mass.

**Worked example.** A plant on a lunar polar ridge has 300 kW for 80% of each lunar day and 15 kW for the rest, soil with 5.6% ice, and 12 people. In two years it digs 6,590 t of soil and ships 251 t of hydrogen and oxygen. That takes 70 events, against 70,128 steps of 15 minutes, and the two answers differ by less than 0.01%. (Its small gas buffers were kept as stocks on purpose, to test the solver.)

### IND-M3 Least energies and real ones

**F1, Established. No state. 20 operations per process, at design time.** Every electrochemical route to oxygen needs

$$e_{O_2}=\frac{4F}{M_{O_2}}\,\frac{V}{\eta_F}=3.350\,\frac{V}{\eta_F}\ \text{kWh/kg}$$

where $V$ is the voltage per cell, $\eta_F$ the fraction of current that makes oxygen, $F$ the Faraday constant and $M_{O_2}$ the molar mass. MOXIE on Mars had ten cells in series and made 6.0, 4.8 and 3.6 g/h at 2.0, 1.6 and 1.2 A [1]. The formula gives 5.97, 4.78 and 3.58.

| Source of 1 kg of oxygen | Least energy at 298 K, kWh | Cell voltage in the game | Status |
|---|---|---|---|
| Water | 4.96 (1.48 V) | 1.85, or 6.20 kWh | Flown |
| Carbon dioxide, solid oxide at 800 °C | 4.91 | 1.35, plus 1.0 kWh of heat | Flown at 6 to 12 g/h |
| Iron oxide (FeO) | 4.72 | | |
| Silica | 7.91 | 3.7, melt heated by the current | Ground-tested |
| Titanium dioxide | 8.20 | | |
| Alumina | 9.70 | | |
| Magnesia, lime | 10.45, 11.02 | | |

These come from standard heats of formation (unconfirmed, tabulated in the script). In kJ/mol: water −285.83, CO₂ −393.51, CO −110.53, CH₄ −74.87, FeO −272.0, SiO₂ −910.7, TiO₂ −944.7, Al₂O₃ −1,675.7, MgO −601.6, CaO −634.9.

**Liquefaction** needs at least $w_{min}=T_0\,\Delta s-\Delta h$, with $\Delta s$ and $\Delta h$ the entropy and enthalpy given up between a gas at heat-rejection temperature $T_0$ and 1 atm and the boiling liquid. Divide by the plant's efficiency $\eta_L$.

| Gas | $\Delta h$, kJ/kg, from 300, 250, 200 K | $\Delta s$, kJ/(kg K) | $w_{min}$, kWh/kg | $\eta_L$ (Tuned) | Used at 250 K, kWh/kg |
|---|---|---|---|---|---|
| Oxygen | 406.1, 360.2, 314.5 | 3.4710, 3.3038, 3.0998 | 0.176, 0.129, 0.085 | 0.25 | 0.52 |
| Methane | 914.1, 804.8, 698.7 | 6.6883, 6.2899, 5.8167 | 0.303, 0.213, 0.129 | 0.25 | 0.85 |
| Hydrogen (para) | 4,455.8, 3,702.9, 2,918.4 | 56.792, 54.046, 50.541 | 3.49, 2.72, 2.00 | 0.20 | 13.6 |
| Nitrogen | 433.2, 381.1, 329.0 | 4.0076, 3.8177, 3.5850 | 0.214, 0.159, 0.108 | 0.25 | 0.64 |

Properties are from CoolProp 8.1.0 [2]. Interpolate linearly in $T_0$ between 200 and 300 K and hold the end values outside. $\eta_L$ is for 1 to 100 kg/h. Terrestrial plants making tonnes per hour reach 0.35 to 0.5 for oxygen (unconfirmed). The game sets $T_0$ from the radiators of document 06, so a plant in a cold place gains a real advantage. Keeping a tank cold afterwards is THP-M7, not this.

### IND-M4 Extraction chains

**F1. Method Established, yields and efficiencies Tuned. State: 4 per machine (rate, mode, warm-up left, hours). 40 operations per machine per 10 s step in Live.** Every chain is heat to reach the working temperature, plus the energy of splitting, plus liquefaction. The electric total is then multiplied by $A_{sys}=1.40$ for pumps, controls, heaters and margin. That factor is fitted to one published plant (IND-V14) and applied everywhere. Heat is counted as electricity at one to one unless the player connects a reactor loop or solar concentrator that reaches the temperature.

**Lunar polar ice.** Heat per kg of water baked out of soil with ice mass fraction $w$:

$$q=\frac1{\eta_q}\left[\frac{1-w}{w}\int_{T_a}^{T_s}\!c_r\,dT+\int_{T_a}^{T_s}\!c_i\,dT+L_s\right]$$

with $T_a$ = 50 K in a shadowed crater, $T_s$ = 230 K, $c_r(T)$ from THP-M8, ice $c_i=90+7.5T$ J/(kg K), $L_s$ = 2.84 MJ/kg and $\eta_q$ = 0.6 (Tuned). Recovery is 90% (Tuned). This energy is heat, and can come from sunlight on a rim or a reactor's waste heat if the pipework reaches.

| Ice in the soil | Heat, kWh per kg of water | Finished H₂/O₂ at 6:1, kWh/kg | Soil dug per kg of propellant |
|---|---|---|---|
| 1% | 4.64 | 21.7 | 142 kg |
| 2.7% | 2.59 | 18.0 | 53 |
| 5.6% | 1.96 | 16.9 | 25 |
| 8.5% | 1.76 | 16.5 | 17 |

LCROSS measured 5.6 ± 2.9% by mass in Cabeus crater [3], so the 2.7% and 8.5% rows are one standard error either side. Splitting and liquefying dominate, so a poor deposit costs digging and wear more than power. A kilogram of water gives 0.783 kg of propellant at 6:1, with 0.217 kg of oxygen left over. The true grade at each site belongs to document 14, varies by a factor of three over 100 m (Tuned), and is only known by drilling. Status: Studied.

**Oxygen from dry lunar soil.** With $y$ the mass of oxygen won per mass of soil fed, $\bar c$ = 1.05 kJ/(kg K) and heat of melting $L_m$ = 0.45 MJ/kg (both unconfirmed):

| Route | Heat and electricity before the 1.40 | Limits |
|---|---|---|
| Hydrogen reduction, 1,300 K | $\dfrac{\bar c(T_p-250)(1-0.5)}{0.8\,y}$ + electrolysis at 1.85 V | Only iron oxide reacts: $y\le0.223\,x_{FeO}$, which is 1.1% for 5% FeO highlands and 4.0% for 18% FeO mare |
| Carbothermal, 1,900 K | $\dfrac{\bar c(T_p-250)+L_m}{0.7\,y}$ + 2.94/0.7 kWh/kg + electrolysis at 1.85 V | Loses carbon: 0.1% of the methane cycled must be imported (Tuned) |
| Molten electrolysis, 1,900 K | $\dfrac1{0.75}\left[\dfrac{\bar c(T_p-250)+L_m}{y}+6.79\ \text{kWh/kg}\right]$ | Electrode life 2,000 h (Tuned). Also yields iron and silicon. |

The 0.5, 0.7, 0.75 and 0.8 are heat recovery and efficiencies (Tuned). The 6.79 is a melt giving 35% of its oxygen from FeO and 65% from silica.

| Route | Yield | kWh per kg of liquid oxygen | 10 t a year at 70% running: soil, equipment, power | Status |
|---|---|---|---|---|
| Hydrogen reduction | 1%, **2%**, 3.5% | 36, **23**, 17 | 500 t, 1.5 t, 37 kW | Ground-tested |
| Carbothermal | 8%, **12%**, 20% | 30, **25**, 21 | 83 t, 1.1 t, 41 kW | Ground-tested |
| Molten electrolysis | 15%, **25%**, 35% | 21, **18**, 17 | 40 t, 0.95 t, 29 kW | Ground-tested, small |

Hydrogen reduction is the simplest machine and moves the most dirt. NASA field-tested two such plants in Hawaii in 2008 [4] and has run carbothermal reduction on simulated soil in a vacuum chamber [5].

**Mars.** Carbon dioxide is frozen out of the air at 150 K. Cooling and depositing it takes 635 kJ/kg (unconfirmed), and with the cooler law of THP-M7 at $f_C$ = 0.15 this costs 0.78 kWh per kg.

| Product | Chain | kWh per kg |
|---|---|---|
| Liquid oxygen from air | 5.5 kg CO₂ per kg (half is used), 1.35 V, 1.0 kWh of heat, liquefaction, × 1.40 | 14.5 |
| Water from ice melted in place | Warm 63 K, melt, 50% efficient | 0.28 (heat) |
| Water from soil with 8%, 2%, 1.26% | Dig and bake at 600 K, 60% efficient | 3.4, 9.4, 14.1 (heat) |
| Methane and oxygen at 3.6:1 from ice | Below | 9.2 |

**Worked plant for a Mars return.** Methane $m_{CH_4}=m/(1+OF)$, carbon dioxide $2.743\,m_{CH_4}$, water $2.246\,m_{CH_4}$, of which twice that amount passes through the electrolyzer because the Sabatier reactor returns half. Oxygen comes out at 3.99 to 1, so an engine running at 3.6 leaves a surplus for the crew.

| | Ascent vehicle, 30 t at 3.3:1, 480 days | Large ship, 1,200 t at 3.6:1, 500 days |
|---|---|---|
| Methane, oxygen used, oxygen spare | 7.0, 23.0, 4.8 t | 261, 939, 101 t |
| Ice, carbon dioxide | 15.7, 19.1 t | 586, 716 t |
| Energy | 294 MWh | 11.0 GWh |
| Mean power, running 90% of the time | 28 kW | **1,020 kW** |
| Plant without power supply | 1.1 t | 23 t |
| Power plant from THP-M16 | 1.4 t at 20 W/kg | 20 t at 50 W/kg |

Electrolysis takes 82% of the energy before the allowance. With 8% soil in place of ice the large plant needs 1,260 kW.

**Asteroids (Studied).** Water is locked in clay minerals. Baking from 200 to 900 K costs $[c\,\Delta T/w+3.5\ \text{MJ/kg}]/0.6$ of heat, with $c$ = 1.0 kJ/(kg K): 5.7 kWh per kg at 8% water (CM type) and 3.8 at 15% (CI type), both contents unconfirmed. Metal-rich bodies are treated as iron with 8% nickel, cut and melted at 0.5 kWh/kg. Anchoring and bagging loose rock in microgravity belong to document 09, and add 1 hour of robot time per tonne (Tuned).

**Titan and the outer moons (Studied).** On Titan methane is drawn from air at 94 K, where oxygen boils at 146 kPa and the air presses at 147 kPa, so liquid oxygen stays liquid in an uncooled tank. The oxygen itself must come from water ice: 0.24 kWh of heat per kg to melt it, then electrolysis. Every joule there comes from a reactor. Ice moons use the melting row above with $T_a$ from document 06. On Europa and Io the dose from SWX-M10 limits electronics and crews before energy does.

**Machine behavior in Live.** A machine warms up for 6 h (furnaces) or 1 h (others) at full power with no output, and cools over 12 h, all Tuned. A cold start wears it like 20 h of running. Purity: water above 10 ppm of sulfur or chlorine poisons the electrolyzer, which loses 1% of its condition per kg of contaminant per m² of cell (Tuned).

### IND-M5 Launch sites and depots

**F0. Established arithmetic, Tuned losses. State: 6 per site or depot. 30 operations per event.** Propellant supply is what limits how often a pad can fly. With production plus delivery $\dot M$ (kg/day), tank capacity $S_m$, propellant per launch $m$, loss fraction $\ell$ = 0.10 for chilling, venting and boil-off, a scrub that wastes $\ell_s$ = 0.05 of the load, scrub probability $p_s$ observed so far, and pad turnaround $t_{pad}$ (days):

$$N_{day}=\min\left[\frac{\dot M-\dot M_{boil}}{m(1+\ell)+m\ell_sp_s/(1-p_s)},\ \frac1{t_{pad}}\right],\qquad n_{burst}=\left\lfloor\frac{S_m-\dot M\Delta t}{m(1+\ell)-\dot M\Delta t}\right\rfloor$$

$n_{burst}$ is how many launches full tanks support at a spacing of $\Delta t$ days. Each propellant is checked and the worst one rules. A site making 1,200 t of oxygen a day with 10,000 t stored, serving a rocket that takes 3,600 t, sustains one launch every 3.3 days, or three in a row on consecutive days.

**Loading.** Time to load is $t_{chill}+m/\dot m_{fill}+t_{top}$, with flow owned by PRP-M17. In the May 2026 countdown of the third Starship version, ship loading ran from T−38:53 to T−2:10 and booster loading from T−34:43 to T−2:50 [6]. A total of 5,000 t is reported for a fueling test of the same vehicle [7]. That is a mean of 2.3 t/s, or 1.6 m³ of liquid oxygen a second. We use $\dot m_{fill}$ = 2.6 t/s for that class, 5 minutes to chill and 2 to top off (Tuned).

**Energy on Earth.** Separating oxygen from air needs at least 0.053 kWh/kg. Making and liquefying it takes 0.45, liquefying methane 0.35, and hydrogen by electrolysis and liquefaction 65 (all Tuned). One 5,000 t launch a day needs 4,300 t of oxygen, 1,200 t of methane and a steady 98 MW, or 215 road tankers of oxygen at 20 t each.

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

**Equipment mass** is $m=k\,G^{0.85}$ kg, where $G$ is output in kg/h. The values of $k$ for Mars machines are fitted as a group to two published plant masses (IND-V14); the others are Tuned from them. Use it from 0.1 to 500 kg/h. Below that, hold the mass at the 0.1 kg/h value. Above it, install several units.

| Machine | $k$ | Machine | $k$ |
|---|---|---|---|
| Digging and hauling, per kg/h of soil | 8 | Hydrogen reduction, O₂ | 600 |
| Baking soil, water | 385 | Carbothermal, O₂ | 500 |
| Melting ice in place, water | 60 | Molten electrolysis, O₂ | 450 |
| Water electrolysis, water | 180 | Air electrolysis, O₂ | 265 |
| CO₂ intake, CO₂ | 25 | Liquefy O₂, CH₄, H₂ | 150, 180, 900 |
| Sabatier, CH₄ | 100 | Refining and casting metal | 700 |

**Closure.** The closure ratio $C$ is the share of equipment mass that can be made from local material. Each part of the list below has a tier. Under that tier all of it is imported. From that tier up, 95% of its mass is local and 5% is still imported.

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

Tier 1 makes water, oxygen and bricks and has $C$ = 0. Tiers 2 to 5 have $C$ = 0.49, 0.79, 0.89 and 0.95. Tier 4 needs carbon, which Mars and Titan have and the Moon almost lacks. The shares are Tuned. They match the common finding that the last few percent by mass are the hardest and are mostly electronics.

**Growth.** Equipment $M$ (t) that makes $u$ of its own mass in new equipment per year, wears out over a life $\Lambda$ (years) and gets imports $I$ (t/yr):

$$\frac{dM}{dt}=\min\left(uM,\ \frac{I}{1-C}\right)-\frac M\Lambda$$

Below $M_s=I/[u(1-C)]$ growth is exponential, $M=M_0e^{(u-1/\Lambda)t}$. After that $M=M_\infty+(M_s-M_\infty)e^{-(t-t_s)/\Lambda}$ with a ceiling

$$M_\infty=\frac{\Lambda I}{1-C}$$

With 10 t of imports a year and a 10-year life the ceiling is 198 t at tier 2, 473 t at tier 3, 935 t at tier 4 and 2,000 t at tier 5. This is the most useful equation in the document for a player: a colony doesn't become independent by working harder, only by raising $C$ or $\Lambda$. An example that starts at 100 t with $u$ = 0.5 per year at tier 4 becomes import-limited after 1.6 years and reaches 816 t in year 20.

**Landing pads (answer to SRF-Q9).** Offer three. Sintered soil 0.1 m thick and 30 m in radius is 650 t and takes 417 MWh. It behaves as the bare-concrete row of document 09. Cast tiles over compacted soil cost 1.6 times that energy and spall half as fast (Tuned). A gravel blanket stops 80% of the erosion under small landers and none under large ones (Tuned). A pad removes all soil erosion inside its radius.

### IND-M7 Orbital assembly and shipyards

**F0. Hours fitted to two flights, the rest Tuned. Assembly by crew and arm: Flown. Shipyards, welding of primary structure and robot crews: Studied. State: 6 per job, 4 per joint group. 50 operations per event.** Every build is a list of jobs, each with a count of joints. The time for a job is

$$t_{job}=\frac{f_{PF}}{n_{team}}\,t_1\sum_{k=k_0}^{k_0+n-1}k^{\log_2 0.85}$$

Here $t_1$ is the time for the first joint, $n$ the number of joints, $k_0$ − 1 how many of that type this crew has already made, $n_{team}$ the number of teams that can work without crowding, and $f_{PF}$ the slow-down from tiredness and suits in CRW-M19. Each doubling of experience cuts the time by 15% (Tuned). For the sum use $[(k_0+n-\tfrac12)^{\beta}-(k_0-\tfrac12)^{\beta}]/\beta$ with $\beta=1+\log_2 0.85$, which is within 1.4% for one joint and 0.05% for a hundred.

| Joint | First-joint time $t_1$ | Team | Strength and stiffness kept (for 03) |
|---|---|---|---|
| Truss strut, snapped in by hand | 16 s for every strut, learning off (fitted, see below) | 2 suited | 0.9, 0.8 |
| Truss strut, by robot | 10 min | 1 arm | 0.9, 0.8 |
| Berthed module, bolts and utilities | 48 h of spacewalk per 20 t (fitted) | 2 suited, 1 inside | 1.0, 0.9 |
| Bolted flange, per m | 0.5 h | 2 suited or 1 arm | 0.8, 0.8 |
| Weld, per m and mm of thickness | 0.1 h | 1 arm | 0.7 of parent in aluminum, 0.95 |
| Weld inspection, per m | 0.2 h | 1 arm | See below |

**Where the hours come from.** In 1985 two suited astronauts built a ten-bay triangular truss from the Shuttle's payload bay in about 25 minutes [8] (time unconfirmed). Ten such bays have 93 struts and 33 nodes, which gives 16 s per strut. Station assembly took about 161 spacewalks and 1,015 hours for 420 t (all unconfirmed), or 2.4 hours of spacewalk per tonne. These two numbers differ by orders of magnitude because the first is a rehearsed snap-together truss and the second is cables, hoses, bolts and repairs. A player's shipyard lives between them, and gets closer to the first only by designing for it.

**What a suited hour costs.** Two people outside for 6.5 h need about 5 h each of preparation and cleanup and one helper inside, so each crew-hour of work outside costs 2.3 crew-hours (Tuned). A 5,000 t ship made of 250 identical 20 t modules needs 12,100 h of spacewalks at the station's rate and 4,300 h with learning. At three spacewalks a week that is still over 4 years, so shipyards need robots.

**Quality.** Each joint group has a hidden strength factor fixed at build by document 10 from the maker's $PF$, with a 2% chance per 100 joints of a weak one (Tuned). Inspection finds 90% of weak welds and 98% of bad bolts. A proof load finds all below its level. Failure F64 of document 10 uses `joint_load / (joint_strength × factor)` with a limit of 1.

**What orbital assembly does to a design.** Each part carries an origin flag that tells document 03 which load cases to apply.

| Origin | Load cases kept | Case dropped |
|---|---|---|
| Launched assembled | All | None |
| Launched as parts or folded, joined in orbit | Launch loads on each part alone, then thrust, docking, pressure, spin and stiffness on the whole | Bending and axial launch load on the whole ship |
| Made in orbit from stock | Thrust, docking, pressure, spin and stiffness; handling gauge of 1 mm | Launch altogether |

The difference is large. Take a spine 200 m long carrying 400 t spread evenly, made of three aluminum members (70 GPa, 100 MPa allowed) at the corners of a triangle with 5 m sides. Pushed at 0.01 g, strength asks for a cross-section $A_m$ of 1.3 cm² in each. Holding its first free bending mode at 0.1 Hz, so that the autopilot can steer it, asks for 29 cm² and 4.7 t in all, with $I=A_mb^2/2$ for spacing $b$. Carrying the same mass at the 4 g of a launch would ask for 520 cm². Ships built in orbit are sized by stiffness and by joints, look like trusses, and can never land.

### IND-M8 Mass drivers and tethers

**F1. Mechanics Established. Status Studied: only short laboratory tracks and unloaded tethers have been demonstrated. State: 4 each. 30 operations per event.** Both are shown to the player as unproven at scale.

**Mass driver.** For launch speed $v$ and acceleration $a$, length is $v^2/2a$ and electric energy $v^2/2\eta_m$ per kg, with $\eta_m$ = 0.7 (Tuned). From the Moon at 2.4 km/s and 1,000 m/s² the track is 2.9 km long and uses 1.14 kWh per kg. Moving 600,000 t a year takes 78 MW. At the 30 m/s² that people can take lying down, the track is 96 km. Only raw material, metal and tanks ride the short one. Speed scatter of 1 mm/s (Tuned) spreads the stream, and document 01 flies one representative payload per batch to the catcher. The track feels a recoil force equal to mean mass flow times speed.

**Spinning tether.** A tapered arm whose tip moves at $v$ relative to its center has mass

$$\frac{m_{tether}}{m_{tip}}=\sqrt\pi\,x\,e^{x^2}\operatorname{erf}(x),\qquad x=\frac v{v_c},\qquad v_c=\sqrt{\frac{2\sigma}{\rho\,SF}}$$

For Zylon fiber (5.8 GPa, 1,560 kg/m³, unconfirmed) at a safety factor $SF$ of 2, $v_c$ = 1.93 km/s.

| Tip speed | 1.0 km/s | 1.7 | 2.4 | 3.5 |
|---|---|---|---|---|
| One arm's mass per payload mass | 0.65 | 2.7 | 9.6 | 86 |

Double it for a balanced pair. The tether pays for what it throws: its orbit loses exactly the momentum and energy the payload gains, and electric thrusters or incoming cargo must return it. Meteoroid cuts come from FLR-M10 over an area of length times width. A lunar elevator hanging from the Moon toward Earth is Studied. An elevator from Earth's surface needs material that does not exist, so it is Speculative and not offered.

### IND-M9 Habitats and shielding

**F1, Established for pressure and dose, Tuned for layer masses. State: 6 per habitat. 60 operations at design time.** The game offers five kinds. Pressure shell mass comes from document 03, dose behind the cover from SWX-M9 and SWX-M12, and heat loss from document 06.

| Kind | Status | Shell mass | What sets it |
|---|---|---|---|
| Rigid module | Flown | Document 03, STR-M14 | Handling gauge and debris, not pressure |
| Inflatable | Flown as a small test module | $2pV\rho\,SF/\sigma$ for the woven layer with $\sigma$ = 1.0 GPa, $\rho$ = 1,400 kg/m³, $SF$ = 4, plus 12 kg/m² of bladder, debris and insulation layers (Tuned) | The surface layers. An 8 m by 20 m cylinder needs 1.1 t of cloth and 7.2 t of layers. |
| Buried module | Studied | As above, plus a frame for cover before inflation: 25 kg/m² (Tuned) | Soil moving: 3 t/m² of roof |
| Printed or arched soil shell | Ground-tested on Earth | 0.5 m of cast soil, 1.0 kWh/kg, plus a gas-tight liner of 3 kg/m² (Tuned) | Air pressure, see below |
| Rotating | Studied | STR-M15 | Radius and shielding |

**Soil cover does not hold the air in.** At 55 kPa, balancing cabin pressure takes 19 m of soil on the Moon and 8 m on Mars. Under the 3 t/m² that radiation asks for, the net force is still outward, at 50 and 44 kPa. A printed shell is brittle in tension, so it only works as a shield around a separate pressure vessel, or when tied down.

**Cover.** 3 t/m² of soil, about 1.9 m, brings the dose to 50 mSv a year on Mars and 62 on the Moon in the table of SWX-M12. With 40 m² of roof per person that is 120 t per person, dug and placed at 0.05 machine-hours per tonne (Tuned).

**Rotating habitats** need $R_h=a_f/\Omega^2$: 224 m for 1 g at 2 rpm, 21 m for Mars gravity at 4 rpm. Document 07 owns how much spin people tolerate. Shield mass is $m_{sh}=\sigma_{sh}A$, with $\sigma_{sh}$ in kg/m² and $A$ the surface shielded. NASA's 1975 torus study chose 4.5 t/m² for 5 mSv a year, over a tube of 830 m by 65 m radius [9]. The formula gives 9.6 million tonnes against the study's 9.9, or nearly 1,000 t for each of its 10,000 people. Structure and air are 2% of that. Shielding is why big wheels wait for mass drivers, and why the shield should stand still while the wheel turns inside it: spun at 1 g, it would load the hoop with 21 times the pressure force.

### IND-M10 Food, people, labor and spares

**F1 for crops, F0 for the rest. Area and power Established in form, Tuned in numbers. State: 8 per crop area, 6 per labor pool. 60 operations a day.** This answers CRW-Q7: settlements use the daily totals of CRW-M1 and the water ledger of CRW-M8 multiplied by head count, and do not keep averages of their own.

**Crops.** Light $L$ (mol of photosynthetic photons per m² per day) becomes dry growth $Y L$ and edible energy:

$$G=Y\,L,\qquad E_{food}=Y\,L\,h_i\,E_b,\qquad A_{person}=\frac{12.78\ \text{MJ/day}}{E_{food}},\qquad P_{lamp}=\frac{L}{86400\,\eta_{lamp}}$$

$G$ is in g/m²/day and $E_{food}$ in kJ/m²/day. $Y$ = 0.76 g/mol for a mixed diet, fitted to Lunar Palace 1 (section 8), and 1.0 for wheat alone. The edible share $h_i$ is 0.45 and $E_b$ = 17.5 kJ/g (unconfirmed). Lamps give $\eta_{lamp}$ = 3.0 μmol/J (Tuned), and $P_{lamp}$ is W/m² when $L$ is in μmol. Valid for $L$ from 10 to 100 mol/m²/day for the mixed diet and to 150 for wheat. Above that, growth is held. Below 10, crops die in proportion to days in the dark, all of them after 20 (Tuned).

| Light | Area per person | Lamp power per person |
|---|---|---|
| 300 μmol/m²/s for 16 h | 124 m² | 8.2 kW |
| 600 for 16 h | 62 m² | 8.2 kW |
| 1,000 for 20 h | 30 m² | 8.2 kW |
| Direct sunlight in Earth orbit through a window, held at 100 mol/m²/day | 21 m² | None |
| Direct sunlight on Mars through a roof, clear skies | 134 m² | None |

Area trades against light, but power per person does not change. Only a better lamp or crop changes it. Wheat yields throughout would need 6.3 kW, near the 5.6 of CRW-M7, and the mixed diet costs a third more than wheat. Crops breathe the reverse of CRW-M1, so a farm that grows all food also makes all oxygen, with about as much inedible biomass again to compost or burn. They move 6.1 kg of water per m² per day [10], which returns through the air coolers. A new farm yields nothing for 80 days and reaches full output at 160 (Tuned).

**Closed systems so far.**

| Test | Result | Status of the figures |
|---|---|---|
| Lunar Palace 1, 370 days, four people at a time | 98.2% closure, all air and water, 73% of dry food from 120 m² [10] | Read |
| BIOS-3, Siberia, three people for up to 180 days | Nearly all air, about 95% of water, about half the food | (unconfirmed) |
| Biosphere 2, Arizona, eight people for two years | About 80% of food from 0.2 hectares, but oxygen fell from 21% to about 14% as soil and concrete took up gas | (unconfirmed) |

Closure is defined as $1-m_{in}/m_{used}$ per day, with $m_{used}$ all oxygen, food and water consumed. It flatters systems that use much water, so the game shows kg imported per person-day beside it.

**Labor.** Available hours are 1,900 per working adult per year times $PF$ from document 07, with 60% of a settlement working. Needs, all Tuned: 0.02 h per m² of crop per day, 15 h per tonne of equipment per year, and 500 h per resident per year for health, teaching, kitchens and administration. Robots supply hours at 0.3 of a person's rate for listed tasks and need maintenance like any machine. If labor falls short, maintenance is cut last by default. Work left undone adds to the use of FLR-M2 at $1+2\times$ the share of maintenance missed (Tuned).

**Spares** default to 5% of equipment mass a year from the lives in document 10's class table (Tuned). A share $1-C$ is imported.

**Worked settlement: 100 people on Mars at 600 μmol/m²/s, lamps for all light.**

| | All food grown | A quarter grown |
|---|---|---|
| Crop area | 6,180 m² | 1,540 m² |
| Electric power: lamps, life support, other, pumps and coolers | 824 + 45 + 150 + 153 = 1,170 kW | 206 + 45 + 150 + 60 = 461 kW |
| Radiator at 300 K if all of it is rejected | 1,670 m² | 660 m² |
| Equipment: habitat, life support, crops, power, shops and vehicles | 400 + 80 + 494 + 23 + 300 = 1,300 t | 400 + 80 + 124 + 9 + 300 = 913 t |
| Spares, and share imported at tier 3 | 65 t, 13.7 t a year | 46 t, 9.7 t a year |
| Dry food imported | 0 | 17 t a year |
| Labor needed over labor available | 101% | 66% |

Counting food and spares, the full farm needs 13.7 t of cargo a year and the partial one 26.7. The 13 t saved cost 700 kW, 385 t of equipment and every spare hour the population has. A settlement of 100 can feed itself or build something, and struggles to do both.

### IND-M11 Population

**F0. Arithmetic Established; every rate off Earth Speculative. State: 40 values (20 five-year age bins of two sexes). 200 operations a year.** Up to 200 people are individuals in document 07. Above that, extra residents are kept in age bins that advance by survival, births and arrivals each year. The player sets housing, health care and immigration. The game never asks the player to manage who has children. Births follow household preference, a number in the settlement's charter between 0 and 3 children per woman.

- A thousand settlers aged 20 to 45 with no arrivals become 560 people in 50 years, none of working age, if there are no births, and 1,510 with 36% of working age at 2.1 children per woman.
- Diversity kept after $g$ generations is $(1-1/2N_e)^g$. With a third of the people as parents of the next generation, 100 founders keep 86% after ten generations, 500 keep 97% and 5,000 keep 99.7%. Published estimates of a viable isolated group run from about 100 people with managed parentage [11] to tens of thousands [12] (both unconfirmed). The game shows the diversity figure and no pass mark.
- No mammal's full life cycle has been completed in Mars or Moon gravity. Births in such settlements carry the Speculative label on screen.

### IND-M12 From rooms to ledger and back

**Exact in mass. State: the ledger of M2 plus a template of 8 values per compartment, 4 per tank and 3 per machine. About 5,000 operations per conversion.** The detailed base is the compartments, tanks, machines and people of documents 06, 07 and 10. The ledger is what remains in Campaign.

```mermaid
flowchart LR
    A[Detailed base] -->|settled, no fire, leak, suit or transfer| B[Sum stocks to whole mg, keep remainders]
    B --> C[Save template: fill shares, set points, machine modes]
    C --> D[Daily mean recipes]
    D --> E[Ledger with events]
    E -->|event or player arrives| F[Fill cabins to set points]
    F --> G[Fill tanks by saved shares, remainder in last tank]
    G --> A
```

**Reducing.** Allowed when the Coast conditions of CRW and THP hold.

1. For each commodity, add up every place that holds it in a fixed order and round to whole milligrams. Keep the remainder, below 0.5 mg, as a double.
2. Save the template: cabin gas masses at their set points, each tank's share of its commodity, and each machine's mode and schedule.
3. Turn machines and people into recipes at their mean rate over one local day. A machine that only runs in daylight gets its daylight share. Battery round-trip losses from document 06 are added to its energy.
4. Chains with small buffers are joined as M2 says.
5. Wear rates become use per day in FLR-M2, and thermal extremes come from THP's repeating day.

**Expanding.**

1. Fill cabins to the saved gas masses. If the ledger holds too little of a gas, every cabin gets the same fraction, and that fraction is an alarm.
2. Fill tanks by saved share up to capacity, then pour what is left into tanks in order of their number. The last tank takes the exact remainder.
3. Set schedules by the local time of day, people by their timetable, batteries by the repeating day at that hour, and temperatures by THP's hand-off.
4. Compare the sum of all holders with the ledger. Any difference above 10⁻⁹ of the total is logged as an error.

In the check, a 12-person base went to the ledger and back with no change in any commodity. Thirty days of 60 s steps and thirty days of ledger then agreed to 2 parts in a million of the amount used. That test base has linear machines, so it shows that the bookkeeping is right and says little about real nonlinear ones (target IND-V20).

**Energy** crosses the same way. Heat stored in structure stays with THP's slow nodes, and all electric power used in the ledger is reported to document 06 as heat, less what recipes store in chemical bonds.

### IND-M13 Fusion fuel

**F1. Abundances Measured for the Moon and Jupiter, assumed for Uranus. Extraction Speculative. State: 2 per site.** Helium-3 burned with deuterium releases 18.35 MeV per pair, or 5.87 × 10¹⁴ J per kg of helium-3. Whether that can be turned into thrust belongs to document 12.

**Lunar soil** holds about 4 to 20 parts per billion by mass, 10 in good mare (unconfirmed). Heating it to 700 °C drives the gas off. With heat capacity 0.95 kJ/(kg K), 85% of the heat recovered from hot tailings and 85% of the gas caught (Tuned):

| Soil grade | Soil per kg of helium-3 | Heat per kg | Fusion energy over that heat |
|---|---|---|---|
| 4 ppb | 294,000 t | 29 TJ | 20 |
| 10 ppb | 118,000 t | 12 TJ | 50 |
| 20 ppb | 59,000 t | 5.9 TJ | 100 |

The energy balance is good. The scale is not: one tonne at 10 ppb means stripping 23 km² to a depth of 3 m. Without heat recovery the ratio falls to 7.5. The same soil gives hydrogen, carbon and nitrogen in amounts thousands of times larger (unconfirmed), which may be worth more to a Moon base than the helium.

**Giant planets.**

| Planet | Helium per H₂, by number | Helium-3 by mass | Gas per kg of helium-3 | Speed to orbit after the planet's spin |
|---|---|---|---|---|
| Jupiter | 0.157, with ³He/⁴He 1.66 × 10⁻⁴ [13] (unconfirmed) | 30 ppm | 34 t | See 01 |
| Saturn | 0.034 from [constants](reference/constants.md), poorly known | 8 ppm | 127 t | See 01 |
| Uranus | 0.18 (unconfirmed), isotope ratio **assumed** equal to Jupiter's | 33 ppm | 30 t | 12.5 km/s |

Cooling all that gas to 20 K at Uranus takes 1.8 TJ per kg of helium-3 at 20% of ideal with nothing recovered, 1/320 of the fuel's worth. The hard part is a vehicle that hovers in hydrogen and climbs 12.5 km/s with its cargo, which needs a nuclear thermal or fusion engine. All of it is Speculative.

**Deuterium** is easy by comparison. Earth's water holds 1 kg in 29 t. Martian water is richer by about 5.5 times (unconfirmed), so 1 kg is in 5.2 t, and a propellant plant that already splits water can collect it as a side stream. The game charges 160 MWh per kg if water is split only for this and 5 MWh per kg as a side stream (Tuned). Against 5.87 × 10¹⁴ J per kg of partner fuel, neither matters.

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Detailed base. Machines step at 10 s with four states, tanks and air with documents 02, 06 and 07. M2 is solved at events to set orders, not to move mass. Assembly, digging and loading are jobs with progress. |
| Coast | The same, with machines at mean rates and closed-form stocks over steps up to 600 s. Construction jobs that need contact stay in Live only if the player is watching. Otherwise they are F0 jobs. |
| Campaign | Ledger only, by M2, M5 to M11. Crops, spares, wear and population advance at least once every 10 days. |

The ledger has no error from step size, because stocks are linear between events. At one simulated year in 3 s, a settlement with an event a day needs about 120 events a second. A background settlement may be advanced to the next event of its own while others wait, because M2 needs nothing from the rest of the world between arrivals.

What each hand-off conserves: every commodity to the milligram (M12), wear and labor backlogs exactly, chemical and thermal energy through THP, and people one for one. Random draws belong to document 10 and use the machine's serial number, so a base that spends ten years in Campaign has the failures it would have had in Live.

Events added to the warp-down list: a crew stock below its reserve, crew demand not met, labor for maintenance below 80% of need for 30 days, a crop failure, and a finished construction milestone if the player asks.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Sun, ground temperature, air pressure, dust | |
| FLUID | Tank and cabin contents | Production and consumption per tank |
| POWER | Supply until the next event | Demand and priority of every machine |
| HEAT | Rejection temperature | All electric input less energy stored in products |
| MASS | | Mass and place of cargo, stockpiles, soil cover and modules added to a structure |
| DOSE | Dose behind cover, for sizing | Cover in g/cm², split into soil and hydrogen-rich |
| HEALTH | Condition of every machine | Use per machine in its own units, joint strength factors |
| COMMAND | Priorities, orders, schedules | |
| **STOCK** (proposed) | | For each site: kg of each commodity, net rate, limiting resource, and time to the next event |

No existing packet carries solids, spare parts or labor. STOCK would. From document 07 we need head count and $PF$. From document 14 we need the true and the estimated ore grade at a digging site: water, iron oxide and helium-3 mass fractions per 100 m cell.

## 6. Computing cost

| Object | State, 64-bit values | Operations | Longest step |
|---|---|---|---|
| Machine in Live | 4 | 40 per step | 10 s |
| Settlement ledger, 26 commodities and 30 processes | 112 plus 40 for population and 60 for crops, labor and jobs | 100,000 per event, at most 1.1 million | None |
| Template for expanding a base | 8 per compartment, 4 per tank, 3 per machine | 5,000 per conversion | |
| Launch site or depot | 6 | 30 per event | None |
| Construction job and its joint groups | 6, and 4 per group | 50 per event | None |
| Mass driver, tether, habitat | 4, 4, 6 | 30 to 60 per event | None |

One settlement in Campaign at full speed, with one event a day, costs about 13 million operations a second. Twenty cost a quarter of a gigaflop, and each can run on its own thread since they share nothing between arrivals. A detailed base of 60 machines costs 240 operations a second here, which is nothing beside documents 06 and 07. Powers, exponentials, logarithms and the error function come from the shared math library and are used at design time or once per event.

## 7. Limits passed to the failure model

These fill rows F62 to F65 (FLR-Q10) and add the industrial ones.

| Quantity | Limit | Row |
|---|---|---|
| `dig_use`, running hours × abrasion: 1.0 lunar mare, 1.5 highlands, 3.0 icy soil below 100 K, 0.7 Mars soil | Rated 2,000 h (Tuned) | F62 |
| `feed_impurity`, sulfur plus chlorine in electrolyzer water | 10 ppm by mass (Tuned) | F63 |
| `joint_load / (joint_strength × factor)` | 1 | F64 |
| `spin_offset`, center of mass from the spin axis after trim ballast | 0.5 m (Tuned) | F65 |
| `electrode_hours`, molten electrolysis | 2,000 h (Tuned) | F63 |
| `furnace_cycles`, cold starts | 200 (Tuned) | F62 |
| `h2_in_o2`, hydrogen in oxygen product | 2% by volume warns, 4% can burn (unconfirmed) | F63 |
| `carbon_margin`, voltage below the point where carbon deposits in a CO₂ cell | 0.1 V, the margin MOXIE kept [1] | F63 |
| `tether_stress / allowable` | 1 | New |
| `coil_temperature`, mass driver | 400 K (Tuned) | New |
| `crop_dark_days` | 10 starts losses, 20 total loss (Tuned) | New |
| `cover_pressure`, cabin pressure less soil weight on an untied printed shell | 0 | F48 |

## 8. Validation

Run [`checks/check_11_industry.py`](checks/check_11_industry.py). It takes about 5 seconds and prints every worked number above. "Read" means that the published value was read on a page for this document. "Memory" means that it is widely quoted and unconfirmed, so a pass there is weak evidence.

| Case | Test | Computed | Published | Error | Tolerance | Result |
|---|---|---|---|---|---|---|
| IND-V1 | Whole-number recipes: worst mass residue; worst element residue | 0 mg; 0.45 mg/kg | 0 | | 0; 2 mg/kg | PASS |
| IND-V2 | MOXIE oxygen at 2.0, 1.6, 1.2 A, g/h | 5.97, 4.78, 3.58 | 6.0, 4.8, 3.6 [1], read | −0.5% | 2% | PASS |
| IND-V3 | Least work to liquefy O₂, CH₄, N₂, H₂ from 300 K, kJ/kg | 635, 1,092, 769, 12,081 | 635.6, 1,091, 768.1, 12,019, memory | 0.5% at most | 1% | PASS |
| IND-V4 | Growth of industry, closed form against small steps, t | 816.27 | 816.27 | <10⁻⁶ | 10⁻⁴ | PASS |
| IND-V5 | Two-year plant, events against 15-minute steps: propellant, soil | 251.06, 6,593.7 t | 251.06, 6,593.4 t | 0.005% at most | 1% | PASS |
| IND-V5 | Same, change in total mass | 0 mg | 0 | | 0 | PASS |
| IND-V6 | Rate solver against an independent one, 200 random networks | 3 × 10⁻¹⁴ | 0 | | 10⁻⁷ | PASS |
| IND-V6 | 40 random networks for 30 days: mass change, worst stock outside its limits | 0, 0 mg | 0 | | 0 | PASS |
| IND-V7 | Base to ledger and back: largest change in a commodity | 0 kg | 0 | | 10⁻⁹ kg | PASS |
| IND-V8 | 30 days in ledger against 60 s steps, share of turnover | 1.6 × 10⁻⁶ | 0 | | 1% | PASS |
| IND-V9 | Launch burst and depot formulas against loops, 401 cases | 0 difference | 0 | | 0 | PASS |
| IND-V10 | Tether mass ratio at 2.4 km/s, closed form against integration | 9.5724 | 9.5724 | <10⁻⁹ | 10⁻⁶ | PASS |
| IND-V11 | 1975 torus: shield mass, Mt | 9.58 | 9.9 [9], read | −3.2% | 10% | PASS |
| IND-V11 | Same: surface area, km² | 2.13 | 2.1 [9], read | +1.4% | 5% | PASS |
| IND-V11 | Same: air, kt | 42.9 | 44 [9], read | −2.6% | 10% | PASS |
| IND-V11 | Same: structure, adding skin for pressure and skin for spin, kt | 166 | 150 [9], read | +11% | 10% | **MISS** |
| IND-V12 | Lunar Palace 1: share of dry food grown inside, with wheat yields | 0.96 | 0.73 [10], read | +32% | 15% | **MISS** |
| IND-V12 | Same, with $Y$ = 0.76 | 0.73 | 0.73 | | | fit |
| IND-V12 | Wheat at 150 mol/m²/day: total and edible growth, g/m²/day | 150, 67.5 | 138, 60, memory | +9%, +12% | 15% | PASS |
| IND-V13 | Heat for a 556 t/h lunar helium-3 miner, MW | 14.7 | 12.3, memory | +20% | 30% | PASS |
| IND-V14 | NASA's 2017 ascent-vehicle plant: water, spare-inclusive oxygen, CO₂ rate, soil | 15,671 kg, 27,835 kg, 1.66 kg/h, 784 t | 15,701, 27,912, 1.67, 785 [14], read | 0.5% at most | 1% | PASS |
| IND-V14 | Its power with ordinary soil, kW | 51.9 | 52 [14] | | | fit ($A_{sys}$) |
| IND-V14 | Its power with water-rich soil, kW | 31.3 | 35 [14], read | −10.5% | 10% | **MISS** |
| IND-V14 | Power of its oxygen-only version, kW | 28.6 | 35 [14], read | −18% | 10% | **MISS** |
| IND-V14 | Plant mass, both propellants and oxygen only, t | 1.70, 0.93 | 1.7, 0.93 [14] | | | fit ($k$) |

**The misses.** Our first version of the Mars chain compressed the thin air with a pump at 50% of ideal and allowed 10% for everything else. It read 24%, 33% and 58% below the three published powers. We replaced the compressor with a freezer, whose cost comes from document 06's cooler law, and then set one allowance from the first of the three. The other two are still 10% and 18% low. The study's oxygen-only plant probably recycles less heat or uses less of its CO₂ than ours, but its breakdown could not be read. The game's electricity for air electrolysis should be treated as optimistic by about a fifth until it is.

The torus structure uses the study's own inputs: 530,000 t of internal mass, aluminum at 200 MPa and 2,700 kg/m³ [17]. We add the skin that pressure needs to the skin that spin needs, which is too much, because one skin can carry both directions at once. Letting it do so gives 113,000 t, 25% too little. The study's equations are pictures that could not be read, so the truth between the two is not settled. Counting the structure inside the 530,000 t would give 149,000 t, but the page calls it internal mass, so we don't claim that.

The Lunar Palace miss is real information. Wheat yields do not apply to a mixed diet with vegetables and beans, and the light levels are published only as ranges, of which we took the middle. The mixed yield is therefore a fit, and nothing yet validates it.

The tolerance for crops (15%) follows the spread between good and average harvests in chambers. The helium-3 tolerance is wide because the heat capacity and temperature range are assumed.

**Not tested by anything:** equipment mass on the Moon, assembly hours, labor, closure and spares are Tuned and untested.

**Targets.** IND-V15: hours of Station assembly replayed flight by flight from the assembly record, after fitting on the first half only. IND-V16: BIOS-3 and Biosphere 2 gas balance, including oxygen lost to soil and concrete. IND-V17: oxygen yields and rates of the 2008 hydrogen-reduction field tests [4] and the carbothermal chamber tests [5]. IND-V18: mass and power of a molten-electrolysis plant against the published sizing model [15]. IND-V19: a polar propellant plant against the 2018–19 industry study [16]. IND-V20: a base with nonlinear machines, faults and a dust storm, 90 days detailed against ledger, stocks within 1%.

## 9. What is uncertain or speculative

- **Speculative:** closure above tier 3, self-feeding settlements, births and childhood away from Earth, helium-3 from any source, and lunar or Martian solar-cell factories at scale.
- **Studied, never done:** polar ice mining, asteroid water, propellant plants on Mars, large cryogenic depots, shipyards, mass drivers, spinning tethers with cargo, buried and rotating habitats.
- **Largest error in play:** equipment mass and labor. Both could be wrong by a factor of two, and together they decide how fast a colony grows.
- **Ice.** One impact at one crater gives the only direct sample, with an error half as large as the value. The form of the ice (frost, grains, blocks) changes digging more than grade does.
- **The allowance of 1.40** comes from one Mars study and is applied to the Moon and asteroids without evidence.
- **Unconfirmed constants** that matter most: soil heat capacity and melting heat, yields of all three dry oxygen routes, the helium-3 grade, and the Station's assembly hours.
- **Left out and possibly missed:** abrasion of seals by lunar dust beyond F60, plant disease beyond a single crop-failure event, and buildup of trace contaminants in recycled water over years.

## 10. Questions for other teams

- **IND-Q1 (foundations).** Please add a STOCK packet for solids, parts, labor and rates.
- **IND-Q2 (03).** The 1975 study's structural mass, which STR-M15 could not find, is 150,000 t for the single torus [9]. STR-M15 gives 215,000 t, 43% more. Without your allowance of 1.8 it would be 119,000 t, so an allowance near 1.3 would reproduce the study. Please also accept the origin flag in IND-M7.
- **IND-Q3 (07).** For a mixed diet we get 8.2 kW of lamps per person against CRW-M7's 5.6. Will you use ours, or list 5.6 as wheat only?
- **IND-Q4 (06).** We take a power supply that is constant between events, with batteries folded into a daily mean. Can you also report heat rejection temperature $T_0$ per site?
- **IND-Q5 (10).** Do rows F62 to F65 and the joint-strength draw suit FLR-M1? Your class table gives surface machines a mean life of half a year of running. With 5% spares a year we assume most of that is worn teeth and bearings, not whole machines.
- **IND-Q6 (14).** Please supply true and estimated ore grades per 100 m cell. How many drill cores narrow the estimate?
- **IND-Q7 (12).** Will you own the atmosphere-skimming vehicle at giant planets? We supply gas composition and separation energy only.
- **IND-Q8 (09).** Does the landing-pad offer in IND-M6 answer SRF-Q9?
- **IND-Q9 (game design).** Are settlers above 200 people anonymous, and does the charter setting for family size meet the content rules?

## 11. Sources

Opened and read, December 2026:

- [1] J. Hoffman and others, *Mars Oxygen ISRU Experiment (MOXIE): Preparing for human Mars exploration*, Science Advances, 2022. https://pmc.ncbi.nlm.nih.gov/articles/PMC9432831
- [2] CoolProp 8.1.0, Python package. Run for fluid properties.
- [6] Space.com, *What time is SpaceX's Starship V3 launch today? (Starship Flight 12 timeline)*, 2026. https://www.space.com/space-exploration/launches-spacecraft/what-time-is-spacex-starship-v3-launch-starship-flight-12-timeline
- [9] NASA SP-413, *Space Settlements: A Design Study*, chapter 4, 1975 study. https://settlement.nss.org/75SummerStudy/Chapt4.html
- [10] *Establishment of a closed artificial ecosystem to ensure human long-term survival on the moon*, bioRxiv, 2021. https://www.biorxiv.org/content/10.1101/2021.01.12.426282v1.full-text
- [14] J. Kleinhenz and A. Paz, *An ISRU Propellant Production System to Fully Fuel a Mars Ascent Vehicle*, NASA, 2017. https://ntrs.nasa.gov/citations/20170001421, with figures from the related presentation https://ntrs.nasa.gov/api/citations/20170005179/downloads/20170005179.pdf
- [17] NASA SP-413, chapter 5, appendix A. https://settlement.nss.org/75SummerStudy/5appendA.html

Seen in search results only. No value in this document has been checked against them:

- [3] *Detection of Water in the LCROSS Ejecta Plume*, 2010. https://www.pubmed.gov/20966242/. The 5.6 ± 2.9% came with the project's brief and was not checked against the paper.
- [4] NASA field tests of lunar oxygen plants, 2008. https://phys.org/news145808234.html and https://ntrs.nasa.gov/api/citations/20110011479/downloads/20110011479.pdf
- [5] NASA, *NASA Successfully Extracts Oxygen from Lunar Soil Simulant*. https://www.nasa.gov/centers-and-facilities/johnson/nasa-successfully-extracts-oxygen-from-lunar-soil-simulant/
- [7] Headline *SpaceX loaded 5,000 tons of fuel into Starship and Super Heavy V3 rockets*. https://zamin.uz/en/technology/200440-spacex-loaded-5000-tons-of-fuel-into-starship-and-super-heavy-v3-rockets.html
- [8] EASE/ACCESS truss experiment, Shuttle mission STS-61-B, 1985. https://en.wikipedia.org/wiki/EASE/ACCESS and https://ntrs.nasa.gov/citations/19870028543
- [11] arXiv 1806.03856, minimum crew for a multi-generation voyage. https://www.arxiv.org/abs/1806.03856
- [12] *Optimal Worldship Populations*, 2014. https://www.centauri-dreams.org/2014/04/08/optimal-worldship-populations/
- [13] *Galileo probe measurements of D/H and 3He/4He in Jupiter's atmosphere*. https://data.zhenzhi.com/details/1/884266318
- [15] Molten regolith electrolysis sizing model, MIT. https://dspace.mit.edu/handle/1721.1/98589
- [16] *Commercial Lunar Propellant Architecture: A Collaborative Study of Lunar Propellant Production*. https://research-hub.nrel.gov/en/publications/commercial-lunar-propellant-architecture-a-collaborative-study-of-2/fingerprints/
