# Thermal and power

Every watt a ship uses ends as heat, and in vacuum the only way to lose heat for good is to radiate it or to throw mass overboard. This document says how the game computes temperatures, heat flows and electric power for anything the player builds, from a battery-powered lander to a megawatt nuclear ship, and what it leaves out. The game builds its thermal model from the player's design, so nobody has to do that by hand.

## 1. What the player notices, and what we decided

- A ship in low Earth orbit crosses from sunlight to shadow about 16 times a day. Thin arrays swing by more than 100 K, heaters come on, and batteries carry the load.
- Going outward, sunlight falls with the square of distance. A 14 kW array at Earth gives about 500 W at Jupiter. Going inward, the same law turns a sunshield into the most important part of the ship.
- Radiators shape big ships. A panel at 300 K rejects 0.7 kW per square meter and one at 800 K rejects 36 kW, so a nuclear ship's designer trades engine efficiency against radiator size on every ship.
- Things freeze. Propellant lines, water and coolant loops need heat, and running out of power often kills a vehicle by cold before anything else.
- Nothing recovers for free: dust stays on panels until something removes it, batteries wear with each cycle, and plutonium decays.

| Decision | Choice | Why |
|---|---|---|
| Temperature model | Each vehicle is a network of 12 to 96 points with one temperature each (192 for stations), built from the design | Shows every limit the player can break. A finite-element model would cost far more and change no decision. |
| Time stepping | An implicit method at 1 s, repeated until the temperatures settle to 0.01 K | Stays stable when a thin part is suddenly heated, accounts for every joule, and repeats exactly |
| Sunlight and planet heating | Closed formulas, one small table for reflected light, and shadow maps computed once per design | A few thousand operations per vehicle per step |
| Surfaces | Table of how much sunlight each finish absorbs and how well it radiates, with aging | Decides hot or cold more than anything else on a spacecraft |
| Long coasts | One representative orbit is solved until it repeats, then reused | In a small test network its 120 s steps stay within about 3 K of 5 s steps |
| Power bus | Supply and demand are balanced each second, with load priorities | Players see brownouts and loads being switched off. Short circuits and breaker trips are events. |
| Solar arrays | Output depends on temperature, weak light, angle, dust and radiation wear | Each of these has decided a real mission |
| Fission reactors | Delayed neutrons, temperature feedback, heat after shutdown, conversion cycle | A reactor follows its load by itself, as NASA's KRUSTY test reactor did, and shutting it down becomes a cooling problem |

## 2. Fidelity decisions

| Effect | Level | Evidence | Error left |
|---|---|---|---|
| Node temperatures | F2 | Established | Lumping: 5 to 10 K between a node's average and its hottest spot, tuned guess |
| Planet reflected light and infrared | F2 | Established | Up to 16 W/m² of reflected light on tilted plates near Earth |
| Self-shadowing | F1 map | Established | Edges blurred over about 11° |
| Multilayer insulation | F1 | Established | Factor of 2 without a test, because seams dominate |
| Bolted joints | F1 | Tuned | Factor of 2 |
| Coolant loops | F2 | Established | Transport delay ignored, seconds |
| Two-phase flow, pump cavitation, loop pressure waves | left out | | Shown only as faults from document 10 |
| Lunar and Martian ground temperature | F2 | Measured parameters | Under 2 K at the lunar equator |
| Ground and sea temperature on Earth | F2, F1 for the sea | Tuned | Sea: 3 K on average and 8 K at worst at ten places on the US coast. Ground: not yet compared with measurements. |
| Convection in atmospheres | F2 | Established | 25% |
| Sky heat inside an atmosphere | F1 | Tuned | About 40 W/m² on Earth |
| Solar array output | F2 | Established | 5% near Earth, 15% at 5.7 au |
| Cell-by-cell electrical behavior | left out | | Partial shadow uses one factor |
| Battery voltage and wear | F2 | Tuned shape, measured anchor | 2% in charge, factor of 1.5 in cycle life |
| Fuel cells | F2 | Established | 1% on water and reactants |
| Frost on bare cold surfaces | F1 | Tuned | Factor of 2 in thickness |
| Radioisotope generators | F0 | Measured fit | 1% on Voyager, 4% on Pioneer 10, 7% on Curiosity's rate of decline |
| Reactor transients | F2 | Established, KRUSTY constants | 16% on start-up peak, 10% on lowest power, 20% on oscillation period, up to 47% on small overshoots |
| Reactor decay heat | F2 | Established | 6% to 7% high against a day-long measurement |
| Neutron transport in shields | F3 tables | | Owned by document 08 |

Temperatures use F2 because the player acts on how long things take: how long a lander survives after its loop fails, or when a propellant line freezes. An averaged F1 model has no answer to that.

## 3. Models

### THP-M1 Thermal node network

A vehicle is a set of nodes. Each has one temperature, a heat capacity, and links to other nodes. *F2, Established.*

$$C_i\frac{dT_i}{dt}=Q_i+\sum_j G_{ij}(T_j-T_i)+\sigma\sum_j R_{ij}(T_j^4-T_i^4)+\sigma R_{i,s}(T_s^4-T_i^4)$$

| Symbol | Meaning | Unit |
|---|---|---|
| $T_i$ | node temperature | K |
| $C_i$ | heat capacity, mass times specific heat, summed over the parts in the node | J/K |
| $Q_i$ | heat from outside (M2), equipment, engines, aerodynamics, crew | W |
| $G_{ij}$ | conductance between nodes | W/K |
| $R_{ij}$ | radiative exchange area, $R_{ij}=R_{ji}$ | m² |
| $R_{i,s}$ | radiative area to space, emissivity times open area | m² |
| $T_s$ | background: 2.725 K in vacuum, the sky of M2 inside an atmosphere | K |
| $\sigma$ | Stefan–Boltzmann constant from [constants](reference/constants.md) | W/(m² K⁴) |

**Generating the network.** This runs when the design is frozen and again after any change in configuration.

1. Each part contributes nodes from its template.

| Part | Nodes |
|---|---|
| Propellant tank | 4 around the barrel, 2 domes; liquid and gas temperatures belong to 02 |
| Pressurized cabin | 6 shell nodes by direction; the air belongs to 07 |
| Structure ring, truss segment | 4 around, or 1 per 10 m of truss. Every ring that holds a load station reports four wall temperatures; where rings were merged they are interpolated along the axis. |
| Electronics group, battery, fuel cell, generator, pump | 1 each |
| Solar wing | 1 per wing |
| Radiator panel group | 4 along the flow |
| Engine | 2, chamber and nozzle; 02 keeps the fast hot-gas wall and passes average heat |
| Heat shield | 1 at the bondline per heat-shield zone, up to 16, driven by 04 |
| Propellant line, valve and thruster group | 1 per group that shares a heater |
| Coolant loop | up to 8 fluid nodes |
| Solid-motor grain | 1, joined to the case by $kA/(w/3)$ with web thickness $w$, $k$ = 0.4 W/(m K) and $c_p$ = 1,250 J/(kg K) (unconfirmed). Its temperature is the grain temperature 02 reads. |
| Spacesuit | 1 outer-layer node of 3 m² with six facets, joined to a 300 K interior by 1 W/K (Tuned). The flow through that link is the environment heat 07 reads. |

2. $C_i$ is the sum of $m\,c_p$. Values at 300 K in J/(kg K): aluminum alloy 954, stainless steel 470 and copper 384, computed from NIST's fits [37]; titanium 530, nickel alloys 435, carbon composite 900, electronics 900 and water 4,180 (unconfirmed handbook values). For metals below 300 K multiply by 0.88 at 200 K, 0.52 at 100 K, 0.16 at 50 K and 0.01 at 20 K, interpolated linearly. This is the curve of 6061 aluminum [37]. Steel and copper lie up to 0.14 above it.
3. $G_{ij}=kA/L$ along structure, with $A$ the cross-section and $L$ the distance between node centers. Conductivity $k$ in W/(m K), from NIST's fits [37] at 300, 100 and 20 K, interpolated linearly at the link's old mean temperature: aluminum alloy 155, 98 and 28; titanium alloy 7.6, 3.8 and 0.8; stainless steel 15.3, 9.2 and 2.2; nickel alloy 9.8, 7.1 and 3.0. Constant and unconfirmed: aluminum-lithium 90, copper 390, carbon composite 30 along the fibers and 0.8 through them. A joint of area $A_j$ adds a conductance $h_jA_j$ in series. Joint conductance per area: bonded or greased 2,000 W/(m² K), bolted metal in vacuum 300, bolted with little pressure 50, and 0.02 W/K for each thermal standoff. These are Tuned within the wide published ranges.
4. $R_{ij}$ between surfaces that see each other comes from 1,024 rays per surface with a fixed seed, traced with reflections. $R_{ij}$ is $\varepsilon_iA_i$ times the fraction of rays from $i$ absorbed at $j$, averaged with the same quantity for $j$ to $i$ so that the two are exactly equal. If the $R_{ij}$ of a node add up to more than $\varepsilon_iA_i$, let $s_i\le1$ be the factor that would correct it and multiply each $R_{ij}$ by the smaller of $s_i$ and $s_j$. What is left is $R_{i,s}$, never negative. The fraction of a facet's rays that escape is its open fraction $o$ in M2. Heat that a failure in document 10 radiates reaches its neighbors in the same shares, $R_{ij}/\varepsilon_iA_i$. Flames and jets that touch a part come through HEAT instead.
5. While there are more nodes than the budget, merge the adjacent pair whose temperatures differ least in two reference cases (full sun at 1 au, and no sun), lowest index first on ties. Never merge nodes with different limits from section 7, or a loop node with a solid node. Merged nodes add their capacities and links and start at the capacity-weighted mean temperature.

Budgets: 192 nodes for a station or large ship; 96 for any vehicle that is crewed, thrusting, in an atmosphere or under direct command; 12 for an uncrewed vehicle on standing orders, a spent stage or debris. A typical upper stage or lander needs about 40. The budget follows from what the vehicle is and what it has been told to do, never from what the player is looking at.

**Changing between a fine and a coarse network.** Going down, each coarse node takes the mean temperature of its fine nodes, weighted by heat capacity, and the offset of each fine node from that mean is stored. Going up, each fine node gets the coarse temperature plus its stored offset. If heat capacities have changed meanwhile, the offsets of one group are first shifted by one common amount so that their capacity-weighted sum is zero again. Stored heat is therefore the same in both directions (THP-V25). An offset that no longer fits the surroundings fades within the fine node's own response time. Melted fractions use the mean weighted by latent heat, and every fine node gets that mean back.

**When the network changes in flight.** Networks and shadow maps for planned configurations (each stage, arrays stowed and open) are computed when the design is frozen. Docking and damage can't be planned. Ray tracing and shadow maps for 96 nodes then take roughly 2 billion operations (estimate) in the background. Until exactly 2 s of simulation time after the event, the old links stay in use, lost parts are removed and their radiative links go to space. If the new network isn't ready by then the clock waits, so the result doesn't depend on the machine.

**Solving.** Backward Euler with step $\Delta t$ and Newton's method. With $T^\ast$ the previous iterate, each row is

$$\Big[\tfrac{C_i}{\Delta t}+\sum_jG_{ij}+4\sigma T_i^{\ast3}\big(\sum_jR_{ij}+R_{i,s}\big)\Big]T_i-\sum_j\big(G_{ij}+4\sigma R_{ij}T_j^{\ast3}\big)T_j=\tfrac{C_i}{\Delta t}T_i^{old}+Q_i+3\sigma T_i^{\ast4}\big(\sum_jR_{ij}+R_{i,s}\big)-3\sigma\sum_jR_{ij}T_j^{\ast4}+\sigma R_{i,s}T_s^4$$

In every column the diagonal is larger than the sum of the other entries, so plain Gaussian elimination in fixed order is stable without pivoting. Nodes with $C_i$ below 5 J/K get $C_i=0$ and are solved as steady.

1. **Starting guess.** With its neighbors at their old temperatures, each node obeys $a_iT+b_iT^4=c_i$, where $a_i=C_i/\Delta t+\sum_jG_{ij}$ and $b_i=\sigma(\sum_jR_{ij}+R_{i,s})$. Start from the smaller of $c_i/a_i$ and $(c_i/b_i)^{1/4}$, which is never below the root, and apply three scalar Newton steps. Without this, Newton's method overshoots by thousands of kelvin when a light node is suddenly heated, and false limit alarms follow.
2. **Iterate** the matrix equation until no temperature moves by more than 0.01 K, letting none rise by more than half per iteration. If 12 iterations are not enough, halve the step. One or two are normal. Five thin sheets suddenly lit take nine.
3. **Book the heat.** Flows sent to other owners and to the energy ledger come from the last linear form, so energy closes to round-off. A temperature below 2.725 K is logged as an error.

**Step length.** Live and Fast use 1 s. If a node with heat capacity changes by more than 2% of its temperature, the step is redone as four equal substeps, which follows a thin 1,300 K panel that is suddenly shut off within 2.5 K. Coast on a closed orbit uses 120 s steps (section 4). In cruise or on the ground, the step goes back to 5 s after every event and doubles whenever no node changed by more than 5 K in the last step, up to 1 hour or 1/50 of the local day. A wing leaving shadow then stays within 2.6 K of a 1 s solution. A single 1 h step would leave it 19 K cold.

**Phase change.** A node that can freeze or melt carries a melted fraction $x$ and a latent heat $E$ in J. If a solve carries it past the melting point $T_m$, set $T=T_m$ and put the excess $C(T-T_m)$ into $x$ as $C(T-T_m)/E$. While $0<x<1$ its row is replaced by $T=T_m$, and the net heat into the node, taken from its original row, changes $x$. If $x$ passes 0 or 1 inside the step, the leftover heat divided by $C$ goes back into temperature and the node is released. The same rule covers wax heat stores, propellant lines and coolant.

State: 1 value per node, plus 1 per node with phase change, and 1 stored offset per fine node while a coarse network runs.

### THP-M2 Sunlight, reflected light and planet infrared

*F2, Established.* Sunlight at distance $r$ is $S=S_0(1\,\mathrm{au}/r)^2$. Values at each planet's mean distance are in the [constants](reference/constants.md). Mercury swings between 14,394 W/m² at its closest and 6,249 at its farthest, and 0.060 W/m² is left at 150 au.

Each outer node has up to six flat facets with area $A$ and a normal. The heat it absorbs is

$$Q=\sum_{facets}A\Big\{\alpha\big[S\,(1-e)\,v(\hat s)\cos\theta+a\,S\,F\,g\,o\big]+\varepsilon\,q_{IR}\,F\,o\Big\}$$

where $\alpha$ is solar absorptivity, $\varepsilon$ infrared emissivity, $e$ the eclipse fraction averaged over the step (from 01), $\theta$ the angle between normal and Sun (zero light beyond 90°), $a$ the planet's Bond albedo, $F$ the view factor to the planet, $g$ the sunlit weighting, $o$ the open fraction of the facet's sky, and $q_{IR}$ the planet's infrared emission.

$v(\hat s)$ is the fraction of the facet not shaded by the rest of the vehicle in Sun direction $\hat s$. It is traced once per design for 256 directions (a 16 × 16 octahedral map, 8 bits each, one map per facet) and interpolated linearly. Moving arrays and radiators use a separate projected-rectangle test each step.

**View factor to a sphere.** With $H$ = distance from planet center divided by planet radius, and $\lambda$ the angle between the normal and the direction to the planet's center:

- $\lambda\le\arccos(1/H)$: $F=\cos\lambda/H^2$
- $\lambda\ge\pi-\arccos(1/H)$: $F=0$
- in between: $F=\tfrac12-\tfrac1\pi\arcsin\dfrac{\sqrt{H^2-1}}{H\sin\lambda}+\dfrac{1}{\pi H^2}\Big[\cos\lambda\arccos\big(-\sqrt{H^2-1}\cot\lambda\big)-\sqrt{H^2-1}\sqrt{1-H^2\cos^2\lambda}\Big]$

**Reflected light.** $g(H,\xi)$ is the cosine of the solar zenith angle averaged over the part of the planet in view, where $\xi$ is the solar zenith angle below the vehicle. Interpolate linearly in $\xi$ and in $1/H$; beyond $H=60$ use the last row.

| H | 0° | 30° | 60° | 75° | 90° | 105° | 120° | 150° |
|---|---|---|---|---|---|---|---|---|
| 1.02 | 0.999 | 0.865 | 0.500 | 0.259 | 0.008 | 0 | 0 | 0 |
| 1.06 | 0.996 | 0.863 | 0.498 | 0.258 | 0.022 | 0 | 0 | 0 |
| 1.2 | 0.978 | 0.847 | 0.489 | 0.256 | 0.056 | 0.003 | 0 | 0 |
| 1.5 | 0.936 | 0.811 | 0.470 | 0.263 | 0.098 | 0.021 | 0.002 | 0 |
| 2 | 0.882 | 0.764 | 0.452 | 0.276 | 0.133 | 0.047 | 0.011 | 0 |
| 3 | 0.818 | 0.709 | 0.436 | 0.288 | 0.163 | 0.076 | 0.027 | 0 |
| 6.6 | 0.739 | 0.643 | 0.420 | 0.299 | 0.192 | 0.108 | 0.050 | 0.003 |
| 60 | 0.675 | 0.593 | 0.408 | 0.305 | 0.210 | 0.130 | 0.070 | 0.009 |

The table is for a plate facing the planet. Using it for tilted plates changes the reflected light by at most 16 W/m² around Earth, or 4 W/m² absorbed on aged white paint. Ring shine at Saturn and light reflected between moons are left out.

**Planet infrared.** Energy absorbed must equal energy emitted, spread between day and night by one number $w$:

$$q_{IR}=(1-a)\,S\Big[\frac{1-w}{4}+w\,g(H,\xi)\Big]+q_{int}$$

| Body | Bond albedo $a$ | Day weighting $w$ | Internal heat $q_{int}$, W/m² |
|---|---|---|---|
| Mercury | 0.07 | 0.98 | 0 |
| Venus | 0.77 | 0 | 0 |
| Earth | 0.30 | 0 | 0 |
| Moon and airless moons | 0.11 | 0.98 | 0 |
| Mars | 0.25 | 0.5 | 0 |
| Jupiter | 0.34 | 0 | 5.4 |
| Saturn | 0.34 | 0 | 2.0 |
| Uranus | 0.30 | 0 | 0 |
| Neptune | 0.29 | 0 | 0.4 |

Albedos are common reference values (unconfirmed here); $w$ is Tuned, except that airless bodies emit almost all their heat from the sunlit side. Over the lunar noon point, $q_{IR}$ reaches about 1,190 W/m², which is why low lunar orbit is hot for radiators.

**Inside an atmosphere**, above 1 Pa, the open sky sends back heat, so $T_s^4$ in M1 becomes $\varepsilon_{sky}T_{air}^4$ and the planet side becomes $q_{IR}=\varepsilon_{sky}\sigma T_{air}^4+(1-\varepsilon_{sky})\,q_0$. Here $T_{air}$, pressure $p$, cloud cover $c$ (0 to 1) and dust $\tau$ come from 04, and $q_0$ is $\varepsilon_g\sigma T_g^4$ from M8 below 2 km above ground, the planet infrared above 10 km, and a linear blend in between.

| Body | Sky emissivity $\varepsilon_{sky}$ (Tuned) |
|---|---|
| Earth | $(0.74+0.23c)\,p/101{,}325\ \mathrm{Pa}$ |
| Mars | $0.2+0.12\tau$, at most 0.9 |
| Venus, Titan, giant planets | $\min(1,\ p/20\ \mathrm{kPa})$ |

On an Earth pad at 288 K under a clear sky, a 300 K plate with $\varepsilon$ = 0.9 then loses 154 W/m² by radiation, not the 413 W/m² it would lose to space. On the ground the surface fills the lower half of the view: $F=(1+\cos\lambda)/2$ with $\lambda$ from straight down, $g=\cos\xi$, and $a$ is the site albedo of M8. On Earth, sunlight near the ground is the weakened beam of M8.

### THP-M3 Surfaces and aging

*F1, Established values, Tuned aging.* The equilibrium temperature of a flat sunlit plate insulated behind is $(\alpha S/\varepsilon\sigma)^{1/4}$, so the ratio $\alpha/\varepsilon$ decides whether a surface runs hot or cold.

| Surface | α new | α aged | ε | Use |
|---|---|---|---|---|
| Quartz mirror tile, silver behind | 0.07 | 0.20 | 0.80 | Best radiator |
| Silvered Teflon | 0.08 | 0.25 | 0.78 | Radiator |
| Zinc-oxide white paint | 0.17 | 0.25 | 0.92 | Radiator, station |
| Titanium-dioxide white paint | 0.20 | 0.35 | 0.90 | Rockets, capsules |
| Aluminum paint | 0.29 | 0.35 | 0.30 | Rockets |
| Aluminized Kapton, 25 µm of film outside | 0.38 | 0.55 | 0.67 | Outer blanket layer |
| Beta cloth | 0.40 | 0.45 | 0.86 | Impact blankets |
| Black paint | 0.96 | 0.92 | 0.91 | Internal walls, star trackers |
| Polished aluminum | 0.16 | 0.20 | 0.03 | Low-loss surfaces; hot in sun |
| Gold plating | 0.23 | 0.23 | 0.03 | Local shields |
| Bare stainless steel, as rolled | 0.39 | 0.50 | 0.11 | Uninsulated stages |
| Bare nickel alloy, clean | 0.52 | 0.52 | 0.10 | Hot skins before their first heating |
| Bare carbon composite | 0.92 | 0.92 | 0.85 | Interstages |
| Orange tank foam | 0.70 | 0.85 | 0.80 | Cryogenic tanks |
| Solar cell under glass | 0.92 | 0.92 | 0.85 | Subtract electric output |

The new values of the mirror tile, the paints, Kapton, aluminum, gold, steel and nickel alloy are measurements that NASA collected, good to 0.02 [46]. Silvered Teflon lies within the 0.07 to 0.09 of NASA's survey [25]. Beta cloth, carbon composite, tank foam and the glassed cell are typical handbook values (unconfirmed), and so are all aged values. The finish of the metal matters as much as its kind: the same report gives stainless steel 0.42 and 0.11 polished, 0.47 and 0.14 machined, and 0.58 and 0.38 sandblasted. Aging follows $\alpha(h)=\alpha_{new}+(\alpha_{aged}-\alpha_{new})(1-e^{-h/h_0})$ with $h$ in hours of full sun at 1 au equivalent and $h_0$ = 15,000 h (Tuned). Dust or soot covering a fraction $d$ of the surface gives $\alpha=(1-d)\alpha+0.9\,d$ and $\varepsilon=(1-d)\varepsilon+0.93\,d$. Rocket plume deposits from 09 use the same rule.

### THP-M4 Insulation

*F1, Established.* **How a part describes its insulation.** Each covered face carries one record:

| Field | Meaning |
|---|---|
| Kind | spacecraft blanket, cryogenic blanket, foam, or none |
| Area, outer finish | m², and a row of the M3 table |
| $\varepsilon^\ast$ | effective emittance, spacecraft blankets only |
| $N$, $\bar N$, $s$ | layers, layers per centimeter, seam penalty, cryogenic blankets only |
| $d$, $k$ | thickness and conductivity, for foam and for any blanket in gas |
| Attachments | number of standoffs at 0.02 W/K each, plus pipes and supports as $kA/L$ |
| Unit factor | hidden multiplier on the heat leak (section 9) |

The network reads the record as one extra outer node without heat capacity, which carries the facets and finish. It is linked to the covered node by $R=\varepsilon^\ast A$ for a spacecraft blanket, or by $G=qA/(T_h-T_c)$ evaluated at the old temperatures for the other kinds. Attachments add their own $G$ in parallel.

**Spacecraft blankets** use $\varepsilon^\ast$ = 0.03 for a normal blanket with cutouts, 0.015 for a large clean one and 0.005 for the best (Tuned, ordinary design practice).

**Cryogenic tank blankets** use the Lockheed flat-plate equation for aluminized film with silk net [26], in W/m²:

$$q=s\left[\frac{8.95\times10^{-8}\,\bar N^{2.56}\,T_m(T_h-T_c)}{N+1}+\frac{5.39\times10^{-10}\,\varepsilon_f}{N}\big(T_h^{4.67}-T_c^{4.67}\big)\right]$$

$T_h$, $T_c$ and $T_m$ are the hot, cold and mean temperatures in K, $\varepsilon_f$ = 0.03 is the film emissivity, $\bar N$ is 15 by default (valid 10 to 30, unconfirmed) and $s$ = 2 (Tuned). It holds below 0.001 Pa. With 60 layers between 290 K and liquid hydrogen it gives 0.15 W/m² before the penalty.

**In gas** above 1 Pa, layers stop working and the blanket becomes a gas gap (between 0.001 and 1 Pa, interpolate the logarithm of $q$ against the logarithm of pressure): $q=k_{gas}(T_h-T_c)/d$ with thickness $d$ and conductivity from M9. On Mars a 5 cm gap leaks 0.2 W/(m² K). Foam uses $k$ = 0.02 W/(m K) (unconfirmed).

**Sunshields** made of $n$ separate sheets are $n$ zero-mass nodes, each pair linked by $R=A\,\varepsilon/(2-\varepsilon)$ and the open edges linked to space. A stack of five low-emissivity sheets between a 383 K front and cold space puts the last sheet at 222 K for any small emissivity. NASA quotes 221 K as the maximum on the last layer of Webb's sunshield [21]. Elsewhere on that layer it is 36 K, because heat leaves sideways through the widening gaps, so the edge openings of game sunshields must be modeled.

### THP-M5 Loops, heat pipes, evaporators and heaters

*F2, Established.* A pumped loop is a chain of up to 8 fluid nodes in the M1 matrix. Flow from node $k-1$ to node $k$ adds the one-way term $\dot m c_p(T_{k-1}-T_k)$, which keeps the matrix column-dominant. Fluid node $k$ holds the temperature at the outlet of segment $k$. A cold plate or radiator segment links its wall to that node by

$$G=\dot m c_p\left(e^{\,UA/\dot m c_p}-1\right),\qquad UA/\dot mc_p\le10$$

with $\dot m$ mass flow in kg/s, $c_p$ specific heat and $UA$ the wall conductance in W/K. This is exact when the wall has one temperature. Four segments put a radiator's outlet about 2 K from the continuous solution when the fluid cools by 75 K.

**Stopped flow.** The formula goes to zero with the flow, which would cut the fluid off from its wall. The link is therefore never less than the static value $G_0=5.8\,\pi k_fL$, with $k_f$ the fluid's conductivity and $L$ the tube length in the segment, and each fluid node carries the heat capacity and latent heat of the fluid it holds. A loop has no flow while any fluid node is below $x=0.5$. A stopped loop can thus freeze, and heaters on its walls can thaw it. Five kilograms of glycol and water behind 0.5 m² of surface facing space freeze solid 4.9 hours after the pump stops at 280 K, and a 300 W heater thaws them in 1.4 hours.

A bypass valve holds the supply temperature: the fraction of flow sent around the radiator moves toward $(T_{set}-T_{out})/(T_{ret}-T_{out})$, clamped to 0 to 1, with a 10 s lag. Pump power is $\Delta p\,\dot m/(\rho\eta)$ with $\Delta p$ = 300 kPa and $\eta$ = 0.35 by default (Tuned).

| Fluid | Usable range, K | $c_p$, J/(kg K) | Density $\rho$, kg/m³ | $k_f$, W/(m K) | Freezes, K | Latent heat, kJ/kg | Use |
|---|---|---|---|---|---|---|---|
| Water | 275 to 370 | 4,180 | 1,000 | 0.60 | 273 | 334 | Inside cabins |
| Water and propylene glycol, half each | 245 to 380 | 3,500 | 1,040 | 0.37 | 240 | 200 | Crew vehicles |
| Ammonia | 200 to 330 | 4,600 | 640 | 0.50 | 195 | 332 | Outside loops |
| Sodium-potassium alloy | 270 to 1,000 | 900 | 800 | 25 | 261 | 100 | Reactor loops |
| Lithium | 460 to 1,500 | 4,200 | 490 | 48 | 454 | 432 | Hot reactors |

Single values for the whole range. Ammonia and water agree with NIST's tables [54], the glycol mixture with a published fit [55], sodium-potassium with a survey by Argonne National Laboratory [56] and lithium with one by NASA [57]: heat capacity within 12% anywhere in the range, density within 20% and conductivity within 26%. The worst places are the hot and cold ends of ammonia and lithium. Most latent heats are not from those tables. Water, ammonia and lithium have handbook values, and lithium's is where [57] puts two measurements, about 6% below its own fit. The 200 of the glycol mixture and the 100 of sodium-potassium are Tuned. Each outside loop of the space station carries 35 kW with 1.03 kg/s of ammonia, a supply held at 2.8 °C, three radiators of eight panels, and a radiator outlet no colder than −40 °C [3].

**Heat pipes** are a conductance with a ceiling. Default limits as heat times distance: ammonia-aluminum 150 W m per pipe at 200 to 340 K; water-copper 100 at 300 to 500 K; sodium 3,000 at 800 to 1,200 K; lithium 10,000 at 1,200 to 1,700 K (all Tuned). Ammonia pipes with a better wick than plain grooves reached 254 W m in a radiator panel that NASA tested in the 1970s [58]. Above the ceiling the pipe dries out, its conductance falls to 1% and it recovers only after the load drops below half. Under gravity or thrust, a pipe with its hot end up loses its capacity in proportion to height, reaching zero at 0.02 m of rise for axial grooves and 0.3 m for sintered wicks per g₀ (Tuned).

**Evaporators** cool when radiators are stowed, during ascent, entry and landing. Heat removed is $\dot m L$, with $L$ = 2.45 MJ/kg for water below 600 Pa ambient and 1.26 MJ/kg for ammonia at any altitude, their latent heats near 293 K and 273 K [54]. One kilowatt costs 1.5 kg of water an hour.

**Heaters** switch on below the lower setpoint and off above the upper one (defaults 5 K apart). In Coast they supply whatever power holds the lower setpoint, up to their rating.

### THP-M6 Radiators

*F2, Established. Flown to about 330 K at tens of kilowatts, Studied at high temperature and megawatts.* Heat rejected per side is

$$q=\eta_f\,\varepsilon\,\sigma\,(T^4-T_{sink}^4),\qquad T_{sink}^4=\frac{\alpha S_{abs}+\varepsilon\,q_{IR}F}{\varepsilon\sigma}$$

where $S_{abs}$ is direct plus reflected sunlight falling on that side. Fins of thickness $t$, half-width $L_f$ and conductivity $k$ that radiate from both sides have efficiency

$$\eta_f=(1+2.6\,N_f)^{-0.49},\qquad N_f=\frac{2\varepsilon\sigma T^3L_f^2}{k\,t}$$

which fits the exact solution within 0.3% for $N_f$ from 0.1 to 4 with no incoming light. A radiator kept edge-on to the Sun sees no direct light. The pointing model in 05 supplies the leftover angle.

| Panel temperature | Rejected by both sides, sink ignored, ε 0.85, fin 0.9 |
|---|---|
| 300 K | 0.70 kW/m² |
| 400 K | 2.2 |
| 550 K | 7.9 |
| 800 K | 35.5 |
| 1,000 K | 86.8 |
| 1,300 K | 248 |

In low Earth orbit the sink is far from zero, and a 280 K panel against a 220 K sink rejects 0.33 kW/m².

**The constraint.** For a power plant with hot side $T_h$, cold side $T_c$ and efficiency $\eta$, the area per watt of electricity goes as $(1/\eta-1)/T_c^4$. For an ideal cycle the smallest radiator comes at $T_c=\tfrac34T_h$, and for a cycle at 55% of ideal at 0.78. A lower cold side buys efficiency and pays for it in area.

| 1 MW electric plant, cycle at 55% of ideal | Efficiency | Heat to reject | Panel area, one side |
|---|---|---|---|
| 1,150 K to 500 K | 31% | 2.2 MW | 409 m² |
| 1,500 K to 800 K | 26% | 2.9 MW | 81 m² |
| 1,500 K to 1,100 K | 15% | 5.8 MW | 46 m² |

| Radiator type | Temperature, K | Mass, kg per m² of panel | Status |
|---|---|---|---|
| Body-mounted, honeycomb with heat pipes | 200 to 330 | 6 | Flown |
| Deployed, pumped ammonia | 220 to 320 | 14 | Flown |
| Titanium-water heat pipes | 370 to 550 | 7 | Ground-tested |
| Carbon composite with liquid-metal heat pipes | 700 to 1,100 | 5 | Studied |
| Refractory metal, lithium heat pipes | 1,100 to 1,500 | 12 | Studied |
| Liquid droplet sheet | 300 to 1,000 | 1.5 | **Studied** |

The 14 is the space station's radiator with everything that unfolds it: 1,123 kg for 23.3 by 3.4 m [3]. The smaller ones beside its solar wings have 17 kg/m². NASA puts panels of current spacecraft at 6 to 10 kg/m² [59], and the first row is the light end of that. Graphite panels with titanium-water heat pipes had about 3.5 kg/m² in a test at 400 K, and mature systems have about 12 [60], so our 7 lies between. For carbon panels 5 kg/m² was the goal of a NASA program [61]. The other two are Tuned guesses, and nothing like them has been built. Panels above 1,500 K belong to [document 12](12-advanced-propulsion-and-deep-space.md), which uses the same equation.

**Liquid droplet radiator (Studied).** Droplets fly from a generator to a collector and radiate on the way. We treat the sheet as a panel with $\varepsilon$ = 0.6 and the low mass above. It loses fluid by evaporation at a rate set by the fluid's vapor pressure at the hot end, and it stops working when sideways acceleration exceeds $2w/t_f^2$, where $w$ is the collector's half-width margin and $t_f$ the flight time.

### THP-M7 Cryogenic tanks and coolers

*F2, Established.* This document computes the heat that reaches each tank wall. Document 02 decides what the propellant does with it. Wall heat is exchanged once a second and held constant while 02 steps tank pressure at 20 ms.

A cooler moves heat $Q_c$ from $T_c$ to a rejection temperature $T_{rej}$ and needs

$$P=\frac{Q_c}{f_C}\left(\frac{T_{rej}}{T_c}-1\right)$$

with $f_C$ the fraction of the ideal (Carnot) limit: 0.10 at 20 K and 0.15 at 90 K for coolers above 10 W, and half of that below 1 W (Tuned; the small coolers in NASA's survey reach 7% to 18% at 77 to 150 K [25]). $Q_c+P$ goes to a loop. A 5 m hydrogen sphere with 60 layers takes in 23 W, boils off 4.5 kg a day, and needs 3.2 kW of electricity at 20 K to boil off nothing. Coolers of a few watts at 80 to 100 K are Flown, and 20 K coolers of 20 W are Ground-tested (unconfirmed).

**Frost on bare surfaces.** *F1, Tuned.* A surface below 273 K in moist air collects frost. The network treats it as foam in the record of M4, so the extra outer node is the frost's face, with $\alpha$ = 0.2 and $\varepsilon$ = 0.95 (Tuned). The mass per area $m_f$ grows as

$$\dot m_f=\frac{h}{\rho c_p}\big(\rho_v-\rho_{ice}(T_s)\big),\qquad \rho_{ice}=\frac{611.2\,e^{22.46\,t/(272.62+t)}}{461.5\,T_s}$$

with $h$ from M9, $\rho c_p$ of the air in J/(m³ K), $\rho_v$ the water vapor in the air in kg/m³ from ENV, $T_s$ the temperature of the frost's face and $t$ the same in °C (vapor formula unconfirmed). Each kilogram releases 2.83 MJ at that face, and a negative value removes frost. Thickness is $m_f/\rho_f$ with $\rho_f$ = 150 kg/m³ (Tuned; light natural frost has 10 to 50 and dense frost in wind 300 to 500 [36]). Conductivity is $0.0242+7.31\times10^{-4}\rho_f+1.18\times10^{-6}\rho_f^2$ [36], here 0.16 W/(m K). At 273 K the frost melts and the water runs off. HEAT publishes the frost mass of each outer node, $m_f$ times its area, in kg, and the thickness in m. Document 03 adds the mass to the vehicle.

| Bare tank at 90 K, air at 15 °C and 50% humidity | Growth at first | After 2 hours | Heat into the tank, at first and after 2 hours |
|---|---|---|---|
| Still air | 1.3 mm/h | 2.5 mm | 2.2 and 1.8 kW/m² |
| 5 m/s wind | 2.4 mm/h | 4.4 mm | 4.1 and 2.4 kW/m² |

All frost falls in the first 2 s of engine thrust, and a patch falls where a line is struck (Tuned). Below about 80 K air itself turns liquid on the surface (unconfirmed). This rule doesn't cover that, so it gives too little heat for bare hydrogen tanks and lines.

### THP-M8 Ground temperature

*F2, Measured parameters (Hayne et al. [7]).* One column per site, 10 layers, the first 4 mm thick and each 1.45 times the last, to 0.36 m. For the Moon:

| Property | Formula |
|---|---|
| Density | $\rho=1800-700\,e^{-z/0.06}$ kg/m³, $z$ in m |
| Solid conductivity | $k_c=3.4\times10^{-3}-(2.66\times10^{-3})\dfrac{1800-\rho}{700}$ W/(m K) |
| Conductivity | $k=k_c\,[1+2.7(T/350)^3]$ |
| Specific heat | $-3.6125+2.7431T+2.3616{\times}10^{-3}T^2-1.234{\times}10^{-5}T^3+8.9093{\times}10^{-9}T^4$ J/(kg K), not below 20 |
| Albedo | $0.12+0.06(\theta/45°)^3+0.25(\theta/90°)^8$, $\theta$ the angle of the Sun from vertical |
| Emissivity, heat from below | 0.95, 0.018 W/m² |

The surface has no thickness: $(1-A)S\cos\theta+k\,\partial T/\partial z=\varepsilon\sigma T^4$, solved with the layers by three fixed Newton iterations. Steps can be as long as 6 hours. The equator runs from 385 K at noon to 93 K before dawn.

**Permanent shadow.** The Sun term is replaced by light and heat from crater walls, a site constant from 0 to 5 W/m². With no such input, the ground at 0.018 W/m² from below settles at 24 K.

**Mars** uses constant properties (density times specific heat 1.2 MJ/(m³ K), conductivity 0.05 W/(m K), albedo 0.25, emissivity 0.95; Tuned to a thermal inertia near 245), plus the sky infrared of M2 and M9 convection with the air. Other worlds use the lunar form with their own albedo.

**Earth: sea.** *F1, Tuned.* The sea surface has no column of its own. With latitude $\varphi$, day of the year $d$, and $d_0$ = 50 in the north and 232.6 in the south,

$$T_{sea}=\max\Big(271.35,\ 301-33|\sin\varphi|^{2.5}-\big(0.5\min(1,|\varphi|/5°)+4.5\sin^2 2\varphi\big)\cos\tfrac{2\pi(d-d_0)}{365.25}\Big)\ \text{K}$$

It is the same by day and night, because the real sea changes by less than 1 K over most days (unconfirmed). It ignores ocean currents, so it reads 8 K warm off San Francisco in summer and 7 K warm off Boston in winter (THP-V27). A floating vehicle exchanges heat with the sea through $G=500\,A$ W/K for every outer node below the waterline (Tuned), about 50 times what it loses to still air. A capsule wall therefore reaches the water's temperature within minutes.

**Earth: ground.** *F2, Tuned.* One column of the same ten layers with constant properties, steps of 15 minutes and no heat from below. It starts at the day's mean air temperature ten days before it is needed and runs through the weather of those days, so it never depends on when somebody looked. Its surface balance, solved with the layers, is

$$(1-a)S_g+\varepsilon_g\varepsilon_{sky}\sigma T_{air}^4+h(T_{air}-T_g)+w\,L_v\frac{h}{\rho c_p}\big(\rho_v-\rho_{sat}(T_g)\big)+k\frac{\partial T}{\partial z}=\varepsilon_g\sigma T_g^4$$

with $h$ from M9 for $L_c$ = 1 m, $L_v$ = 2.5 MJ/kg, $\rho_v$ from ENV and $\rho_{sat}=611.2\,e^{17.62t/(243.12+t)}/(461.5\,T)$ the saturation density of water vapor over water in kg/m³, with $t$ in °C and $T$ in K. The wetness $w$ is the share of evaporation that open water would have; when $\rho_v$ is the larger, dew forms and $w$ = 1. $S_g=0.807\,S\cos\xi\,e^{-0.057/\cos\xi}(1-0.75c^{3.4})$ is the sunlight on level ground under cloud cover $c$ (standard clear-sky and cloud forms, unconfirmed). Facets of a vehicle near the ground get a beam of $0.85(1-c)S_g/\cos\xi$ at their own angle to the Sun, and the rest of $S_g$ evenly from the sky (Tuned; $\cos\xi$ not below 0.05).

| Surface | Albedo $a$ | $\varepsilon_g$ | $k$, W/(m K) | Density × specific heat, MJ/(m³ K) | $w$ |
|---|---|---|---|---|---|
| Concrete pad or runway | 0.30 | 0.92 | 1.4 | 2.1 | 0 |
| Desert | 0.35 | 0.92 | 0.30 | 1.3 | 0 |
| Coast | 0.25 | 0.95 | 1.0 | 2.0 | 0.7 |
| Other land | 0.20 | 0.96 | 1.0 | 2.2 | 0.7 |
| Ice and snow, never above 273.15 K | 0.75 | 0.97 | 0.30 | 0.7 | 1 |

The surface class comes from the terrain tiles of [SRF-M1](09-surface-contact-and-landing.md), and a site file marks its concrete. The wetness of 0.7 is a fit to clear days at stations of the US climate network [47]: driven by the air measured there, the model's hottest hour in July is 3 K too warm on average at nine green places. All nine ran as "other land", and the coast takes the same 0.7. The older value of 0.3 to 0.4 read up to 13 K too warm. The other values are Tuned within ordinary handbook ranges, and those of the desert were not touched (THP-V28). Ground that has dried out runs hotter than the table: a Texas pasture in July reached 329 K where the model gives 316.

**Air at the site.** Document 04 publishes it in ENV from the values here (AER-M1). The eight launch sites on Earth have measured monthly means from 1991 to 2020 [48], in `oracles/seat/climate.csv`. The day's mean there is linear between the middles of the months. Everywhere else the day's mean at height $z$ in m is $300-45|\sin\varphi|^3-0.0065z-A_y|\varphi|\cos\big(2\pi(d-d_0)/365.25\big)$ K, with $\varphi$ in degrees in the last term, and the air swings around it by $\pm A_d(1-0.6c)$, warmest at 15:00 local solar time (Tuned). $A_y$ is 0.21 on a coast, 0.35 inland and 0.18 on ice, $A_d$ is 4 K on a coast, 6 on other land, 9 in a desert and 4 on ice, and $d_0$ is 25 on a coast and 20 inland, 182.6 days later in the south. Over the sea the mean is $T_{sea}$ and $A_d$ = 1 K. A launch site keeps the swing of its class. The formula is good to 5 K at six of the eight sites. At Kodiak and Andøya, which the sea keeps mild, it reads 11 and 23 K too cold in January.

| Clear day, 3 m/s of wind | Air, K | Ground before dawn and highest, mid-January | Air, K | The same, mid-July |
|---|---|---|---|---|
| Concrete pad on a coast at 28.5° N | 285 to 293 | 284 and 305 K | 297 to 305 | 298 and 330 K |
| Scrub around it | 285 to 293 | 282 and 300 K | 297 to 305 | 294 and 315 K |
| Concrete pad inland at 46° N | 261 to 273 | 261 and 275 K | 293 to 305 | 296 and 327 K |
| Desert at 33° N and 1,200 m | 264 to 282 | 260 and 294 K | 287 to 305 | 282 and 331 K |

Under full cloud the concrete pad on the coast swings by only 6 K in January and 9 K in July. A night launch from it in January finds the concrete at 288 K at 21:00 and 284 K before dawn, and a splashdown at the same latitude finds the sea at 292 K in February and 300 K in August.

### THP-M9 Convection in atmospheres

*F2, Established.* For a surface of length $L_c$ with temperature difference $\Delta T$ and wind $V$ from ENV, the forced and natural parts combine as $Nu=(Nu_f^3+Nu_n^3)^{1/3}$ and $h=Nu\,k/L_c$:

$$Nu_f=\begin{cases}0.664\,Re^{1/2}Pr^{1/3}&Re<5\times10^5\\(0.037\,Re^{4/5}-871)Pr^{1/3}&\text{above}\end{cases}\qquad Nu_n=\left[0.825+\frac{0.387\,Ra^{1/6}}{(1+(0.492/Pr)^{9/16})^{8/27}}\right]^2$$

$Re=\rho VL_c/\mu$, $Pr=c_p\mu/k$, $Ra=g\,\Delta T L_c^3\rho^2Pr/(T\mu^2)$. Gas properties are $\mu=\mu_{300}(T/300)^n$ and $k=k_{300}(T/300)^m$.

| Gas | $\mu_{300}$, Pa s | $n$ | $k_{300}$, W/(m K) | $m$ | $c_p$, J/(kg K) |
|---|---|---|---|---|---|
| CO₂ (Mars, Venus) | 1.50 × 10⁻⁵ | 0.87 | 0.0166 | 1.35 | 850 |
| N₂ (Earth, Titan) | 1.79 × 10⁻⁵ | 0.75 | 0.0260 | 0.85 | 1,040 |

(Property fits unconfirmed.) On a 1 m plate this gives 0.2 W/(m² K) on Mars in still air and 0.8 in a 10 m/s wind, against about 2.9 for radiation, so Mars hardware still cools mostly by radiation. At the surface of Venus it gives 72, and a probe is soon at 737 K unless it is insulated and has melting heat stores inside. The model applies below Mach 0.3 and above 1 Pa. Faster flight is aerodynamic heating from 04; thinner gas counts as vacuum.

### THP-M10 Close to the Sun

*F2, Established. Flown to 9.86 solar radii (Parker Solar Probe).* At 9.86 solar radii sunlight is 647 kW/m², 476 times that at Earth. The front of a shield insulated behind runs at $(\alpha S/\varepsilon\sigma)^{1/4}$: 1,838 K with $\alpha/\varepsilon$ = 1, 1,681 K with 0.7 and 1,618 K with 0.6. Parker's quoted 1,400 °C (1,673 K) [22] corresponds to 0.69.

The Sun is not a point there. Its disk has half-angle $\beta=\arcsin(R_\odot/r)$, 5.8° at 9.86 solar radii, so full shadow behind a shield of radius $R_s$ is a cone of length $R_s/\tan\beta$: 11 m for Parker's 2.3 m disk. Any facet outside the cone gets $S$ times the visible fraction of the disk, taken as linear across the penumbra. An attitude error tilts the cone. Solar arrays are tilted and pulled back so that $\cos\theta$ and the penumbra limit their heat, and they need a pumped water loop from M5.

### THP-M11 Power bus

*F2, Established; load shedding rules Tuned.* A vehicle has up to 8 buses. Each second, for each bus:

1. Add the power available from solar, radioisotope and reactor sources, after their converters (efficiency 0.95 by default, or 0.92 where a voltage step is large).
2. Add the demand of all loads that are switched on. Electronics draw constant power. Resistive heaters scale with voltage squared.
3. Fuel cells, then batteries, cover a shortfall within their limits (M13, M14). A surplus charges batteries within their limits. What is left is not generated by solar arrays (they shift off their best point and run hotter), and goes to a shunt radiator for generators and reactors.
4. Buses joined by a tie share what is left, up to the tie's rating.
5. If demand still exceeds supply, switch off loads from the lowest priority upward until it fits, the lower load number first on equal priority. A shed load returns when the margin has exceeded 110% of its demand for 30 s, highest priority first.
6. Set the bus voltage. If priority 0 loads cannot be met, the voltage falls below the threshold, the undervoltage is reported to 10 at once and the unpowered equipment stops.

**Bus voltage.** Choices are 28, 120, 270 and 1,000 V. The three higher ones are regulated: they stay at nominal while demand is met. A 28 V bus is tied to its battery and has the battery's terminal voltage $n_s(V_{oc}-IR_b)$, with $n_s$ cells in series from the voltage table in M13. A 28 V bus without a battery is held at nominal by its shunt. On any bus, when demand that cannot be shed exceeds supply, the voltage is multiplied by supply over demand. The undervoltage threshold is 80% of nominal: 22, 96, 216 and 800 V (Tuned).

| Priority | Loads |
|---|---|
| 0 | Flight computer, crew air, bus control |
| 1 | Attitude control, survival heaters, command receiver |
| 2 | Coolant pumps, main transmitter |
| 3 | Crew systems, propellant heaters |
| 4 | Cryogenic coolers, electric propulsion |
| 5 | Science, factories |
| 6 | Comfort, optional |

Players and scripts can change priorities.

Wiring loss is $P_{loss}=(P/V)^2R$. The copper needed for a given loss falls as voltage squared: carrying 1 MW over 100 m at 2% loss takes 21 t at 120 V, 4.2 t at 270 V and 0.31 t at 1,000 V. High voltage in low Earth orbit brings arcing to the surrounding plasma, a hazard from 08.

Short circuits, tripped breakers and lost buses are events from 10 that change which sources and loads are connected. Fault currents are left out.

### THP-M12 Solar arrays

*F2, Established. Flown.*

$$P=A_c\,\eta_{298}\,G\,f_T\,f_I\,f_L\,f_{rad}\,f_{sys},\qquad G=S(1-e)\,\tau_d\cos^{+}\theta\,(1-d)\,(1-\min(1,2s))$$

| Factor | Formula | Notes |
|---|---|---|
| $\tau_d$ | atmospheric transmission | 1 in space; table below for Mars |
| $d$ | power lost to dust, 0 to 1 | state, below |
| $s$ | shaded fraction of the wing | counts double because shaded cells block their string (Tuned) |
| $f_T$ | $1+\beta_T(T-298)$, $T$ not below 120 K | $T$ from the wing node |
| $f_I$ | $1+\dfrac{m\,k_BT/e}{V_{oc}+V'(T-298)}\ln(G/S_0)$ | voltage falls with light; output is zero below $G$ = 0.1 W/m² |
| $f_L$ | $1-k_L\ln(0.25S_0/G)$ for $G<0.25S_0$, else 1; not below 0 | loss in weak light and cold |
| $f_{rad}$ | $1-k_r\log_{10}(1+\Phi/\Phi_r)$, not below 0 | $\Phi$ from 08: 1 MeV electrons per cm² under the cover glass; $k_r$ and $\Phi_r$ below |
| $f_{sys}$ | 0.92 | wiring and mismatch (Tuned) |

$A_c$ is cell area in m², $\eta_{298}$ efficiency at 298 K and full sunlight, and $G$ the light reaching the cells in W/m². $\beta_T$ is the temperature coefficient of power, $m$ the summed diode factor of the junctions, $V_{oc}$ the cell's open-circuit voltage at 298 K and $V'$ its change per kelvin. $\cos^+\theta$ is the cosine of incidence, zero beyond 85°. The wing temperature follows from M1 with electric output subtracted from absorbed light; open space at 1 au gives about 310 K.

| Cell | $\eta_{298}$ | $\beta_T$, 1/K | $m$ | $V_{oc}$, V | $V'$, V/K | $k_L$ (fit) | Status |
|---|---|---|---|---|---|---|---|
| Silicon p-on-n, 1958 | 0.10 | −0.0045 | 1 | 0.61 | −0.0021 | 0.11 | Flown |
| Silicon, 1990s | 0.142 | −0.0045 | 1 | 0.61 | −0.0021 | 0.11 | Flown |
| Silicon, modern | 0.168 | −0.0045 | 1 | 0.61 | −0.0021 | 0.11 | Flown |
| Triple junction | 0.295 | −0.0022 | 3 | 2.70 | −0.0062 | 0.11 | Flown |
| Four junction or low-light design | 0.32 | −0.0022 | 3 | 3.4 | −0.0075 | 0.05 | Flown in small use |
| Advanced thin multijunction | 0.36 | −0.0022 | 3 | 4.0 | −0.009 | 0.05 | Studied |

Efficiencies in rows 3 to 5 are from NASA's small-spacecraft survey [23]. The first satellite with solar cells, Vanguard 1 of March 1958, carried 48 p-on-n silicon cells [39] of about 10% efficiency [38]. The other values in that row are copied from the row below it (Tuned). A square meter of these cells facing the Sun at 1 au gives 119 W.

| Radiation wear | $k_r$ | $\Phi_r$, per cm² | Left at 10¹⁴ and 10¹⁵ | Fitted to |
|---|---|---|---|---|
| Silicon p-on-n, 1958 | 0.188 | 2.0 × 10¹¹ | 49% and 30% | 48% and 28% measured [40] |
| Other silicon (n-on-p) | 0.245 | 3.9 × 10¹³ | 87% and 65% | 87% and 66%, mean of three groups [40] |
| All others | 0.205 | 2.6 × 10¹⁴ | 97% and 86% | triple junction: 84% left at 1.3 × 10¹⁵, 76% at 3.6 × 10¹⁵, 67% at 9 × 10¹⁵ [16] |

The fits match their points within 3, 1 and 1.2 percentage points. The silicon tests measured power under a tungsten lamp, which overstates the damage: at 10¹⁶ the current of the p-on-n cells fell by 78% under the lamp and 66% in sunlight [40]. Losing a quarter of the power takes 4 × 10¹² electrons per cm² for the p-on-n cells and 4 × 10¹⁴ for the n-on-p cells, which decides how long an early satellite lives in the Van Allen belts.

**Weak light.** $k_L$ = 0.11 is a fit to Juno: 14 kW near Earth and 500 W on arrival at Jupiter [15], which was 5.44 au from the Sun on 4 July 2016. It becomes 0.12 if the arrival power was 486 W, as Wikipedia states [30]. Without the term the formula gives 640 W, because the linear temperature coefficient, extended to the panel's 132 K, raises output by 37%. A measured table of cell efficiency below 200 K would replace both (THP-Q7). With $k_L$ = 0.11 the model gives 580 W for Lucy at 5.7 au, where 504 W is planned, so trust outer-planet arrays to about 15%. $k_L$ = 0.05 is a fit to a JPL design for a low-light array (138 kW at 1 au, 6.7 kW at 5 au [17]).

Cover glass is 100 µm by default and 500 µm as an option for Jupiter. The back of the wing is shielded by 0.15 g/cm² on a rigid panel and 0.02 g/cm² on a membrane (Tuned). These two glasses and two backs are the only cases the fluence tables of 08 need. Temperature and voltage coefficients are typical data-sheet values (unconfirmed).

**Mars dust.** Transmission $\tau_d$ to a horizontal panel, direct plus scattered light, uses the delta-Eddington two-stream solution with the Sun's elevation from 01 and optical depth $\tau$ from 04. Dust scatters 92% of the light it intercepts, with asymmetry 0.70, over ground that reflects 20% (all unconfirmed). The result is this table. Interpolate linearly in the cosine of the zenith angle and in $\tau$; $\tau$ = 0 gives 1. Below a cosine of 0.1 use the first column. Above $\tau$ = 12 extend the logarithm of the last two rows in a straight line.

| τ | 0.1 | 0.2 | 0.4 | 0.6 | 0.8 | 1.0 |
|---|---|---|---|---|---|---|
| 0.1 | 0.770 | 0.877 | 0.943 | 0.967 | 0.979 | 0.986 |
| 0.3 | 0.548 | 0.705 | 0.844 | 0.904 | 0.937 | 0.958 |
| 0.5 | 0.457 | 0.595 | 0.762 | 0.846 | 0.896 | 0.928 |
| 1 | 0.368 | 0.447 | 0.609 | 0.721 | 0.797 | 0.850 |
| 2 | 0.272 | 0.314 | 0.421 | 0.529 | 0.620 | 0.693 |
| 3 | 0.202 | 0.233 | 0.306 | 0.392 | 0.476 | 0.551 |
| 5 | 0.112 | 0.129 | 0.168 | 0.217 | 0.273 | 0.333 |
| 8 | 0.047 | 0.054 | 0.070 | 0.090 | 0.116 | 0.147 |
| 12 | 0.014 | 0.017 | 0.022 | 0.028 | 0.036 | 0.047 |

For a tilted panel, split the light: the direct part is $e^{-\tau/\cos\xi}$ and follows the panel's own angle to the Sun; the rest is spread evenly over the sky.

Dust also settles: $\dot d=0.0028\,(1-d/0.7)$ per sol at $\tau$ = 0.5, in proportion to $\tau$ (0.28% a day was measured by Mars Pathfinder's rover [31]; tying it to $\tau$ is Tuned). Wind gusts from 04 above 20 m/s remove half of it (Tuned), as cleaning events did for the rovers. On the Moon only landings and wheels move dust (09).

### THP-M13 Batteries

*F2; shape Tuned, capacity and life anchored to flight designs. Flown.* A pack has an open-circuit voltage $V_{oc}$ and a resistance $R_b$. For power $P$ (positive out):

$$I=\frac{V_{oc}-\sqrt{V_{oc}^2-4R_bP}}{2R_b},\qquad \frac{dq}{dt}=-\frac{I}{Q_{cap}}\;(\times0.99\text{ when charging}),\qquad P_{max}=\frac{V_{oc}^2}{4R_b}$$

$q$ is state of charge from 0 to 1, $Q_{cap}$ capacity in A s, and $I^2R_b$ goes to the battery's node. Open-circuit voltage per cell is linear in $q$ between these points, and $n_s$ is the number of cells in series on a 28 V bus:

| $V_{oc}$, V, at $q$ = | 0 | 0.1 | 0.25 | 0.5 | 0.75 | 0.9 | 1 | Loss at 1 C | $n_s$ | 28 V bus: full without load, half and 10% charged at 1 C |
|---|---|---|---|---|---|---|---|---|---|---|
| Lithium-ion, all kinds | 3.00 | 3.45 | 3.58 | 3.72 | 3.92 | 4.06 | 4.18 | 4% | 8 | 33.4, 28.6, 26.4 V |
| Silver-zinc | 1.50 | 1.60 | 1.60 | 1.60 | 1.60 | 1.86 | 1.86 | 6% | 20 | 37.2, 30.0, 30.0 V |
| Nickel-cadmium | 1.15 | 1.25 | 1.27 | 1.277 | 1.284 | 1.287 | 1.290 | 6% | 20 | 25.8, 24.0, 23.5 V |
| Nickel-hydrogen | 1.15 | 1.25 | 1.28 | 1.30 | 1.33 | 1.37 | 1.42 | 4% | 22 | 31.2, 27.5, 26.4 V |

Resistance is $R_{298}\exp[3000(1/T-1/298)]$, with $R_{298}Q_{cap}$ such that a one-hour discharge loses the stated share of the mean voltage (Tuned). Solid-state lithium uses the lithium-ion row (Tuned).

Silver-zinc has two plateaus, at 1.86 and 1.60 V [41]. Discharging the first 15% to 20% of a cell removes the upper one [42], so a fresh battery gives several volts more than one in use, and its voltage hardly tells the crew how much is left. Its loss is set to the usual 1.5 V under load [42], and 20 cells in series is a size NASA's handbook describes [42]. The nickel-cadmium points at half and full charge are published, as are 1.2 V average under load, 1.1 V at the end of discharge and 20 cells for a 28 V bus that may fall to 22 V [41]. For nickel-hydrogen, 22 cells for a 28 V battery and 1.25 V in use are published [43], and the shape is Tuned to that average.

| Battery | Energy per kg of pack, Wh | Discharge limit | Charge limit | Allowed temperature, K | Status |
|---|---|---|---|---|---|
| Nickel-cadmium | 25 | 1 C | 0.5 C | 263 to 303 | Flown |
| Nickel-hydrogen | 45 | 1 C | 0.5 C | 263 to 303 | Flown |
| Lithium-ion, long life (station) | 77 | 1 C | 0.4 C | 273 to 308, charging above 273 | Flown |
| Lithium-ion, high energy | 160 | 1 C | 0.5 C | 263 to 318 | Flown |
| Lithium-ion, high power | 110 | 10 C | 2 C | 263 to 323 | Flown |
| Silver-zinc, one use | 130 | 2 C | none | 283 to 318 | Flown |
| Solid-state lithium | 350 | 2 C | 1 C | 253 to 353 | Studied |

(1 C empties the pack in an hour. The station value is its 15 kWh unit at no more than 430 lb (195 kg) [4]; the other lithium rows are Tuned from cell figures of 140 to 260 Wh/kg [4][23]. Flight batteries of nickel-hydrogen reached 24 to 53 Wh/kg [44], and silver-zinc ranges from 65 to 215, with 165 for vehicle batteries of 18 kWh [42]. Nickel-cadmium is Tuned.)

**Wear.** Each cycle of depth $D$ removes $0.2/N(D)$ of capacity, where $N=1000\,D^{-2.54}$ cycles take the pack to 80%. The curve passes through 60,000 cycles at 20% depth, the station's ten-year design target [2][4] at the top of the depth range computed below, and 1,000 at full depth (unconfirmed). For nickel-hydrogen use 2,640 in place of 1,000, which gives the 38,000 cycles at 35% depth quoted for the station's first batteries [2]. For nickel-cadmium use 500 (Tuned), which gives 10,600 cycles at 30% depth, where one pack on test had passed 6,500 [41]. Calendar loss is 2% a year at 293 K and full charge, doubling every 12 K, halved at half charge (Tuned). Each swing of $q$ between two turning points counts as half a cycle with $D$ equal to that swing, and swings under 1% are ignored.

Worked example: 24 station units of 30 cells hold 357 kWh. Carrying 84 to 120 kW through a 35-minute eclipse uses 14 to 21%.

### THP-M14 Fuel cells

*F2, Established. Flown.* Reactants and water follow from the current by Faraday's law. For a stack of $n_c$ cells at cell voltage $V_c$ delivering power $P$:

$$\dot n_{H_2O}=\dot n_{H_2}=2\,\dot n_{O_2}=\frac{P}{2FV_c}\ \text{mol/s},\qquad \dot Q=P\left(\frac{V_{th}}{V_c}-1\right)$$

$F$ = 96,485 C/mol. $V_{th}$ is 1.253 V if water leaves as vapor and 1.481 V if the stack condenses it. Cell voltage falls with load as $V_c=V_0-r\,(P/P_{rated})$.

| Type | $V_0$, V | $r$, V | Temperature, K | W per kg | Start time | Status |
|---|---|---|---|---|---|---|
| Alkaline, Apollo | 1.02 | 0.09 | 475 | 13 | hours; not restarted in flight | Flown |
| Alkaline, Shuttle class | 0.98 | 0.08 | 360 | 60 | 15 min | Flown |
| Polymer membrane | 0.90 | 0.15 | 345 | 150 | 2 min | Flown (early type), modern Ground-tested |
| Regenerative (runs backward to split water) | 0.90 | 0.15 | 345 | 50 | 5 min | Ground-tested |

The Apollo unit's 1.42 kW, 31 cells and 245 lb are from [20]; voltage lines and the other rows are Tuned. At 29 V the Apollo stack makes 0.36 kg of water per kilowatt-hour. Water goes to 07 and reactant draw to 02. An Apollo unit loaded below 563 W cools under its 469 K minimum and needs its heater [20]. Run backward, a regenerative stack makes hydrogen at the rate $P/(2F\cdot1.6\,\mathrm V)$, with the voltage Tuned.

### THP-M15 Radioisotope generators

*F0, Measured fit. Flown.* Heat and electric power are

$$Q=Q_0e^{-t/126.5\,\mathrm{yr}},\qquad P=P_0\,e^{-t/126.5\,\mathrm{yr}-b\,t^{n}}\cdot f_{cold}$$

The first exponent is plutonium-238 with its 87.7-year half-life; the second is aging of the thermocouples, with $t$ in years. $f_{cold}=1-0.0008\,(T_{cold}-T_{ref})$ (Tuned), where $T_{cold}$ is the generator node's temperature and $T_{ref}=[(Q-P)/\sigma R_{i,s}]^{1/4}$ is what that node would have in open space without sunlight. A hot neighbor or an enclosed bay therefore costs power. Set $f_{cold}$ = 1 for the row measured on Mars.

| Generator | $P_0$, W | $Q_0$, W | Mass, kg | $b$ | $n$ | Status |
|---|---|---|---|---|---|---|
| SNAP-9A (telluride, 1963) | 25 | 525 | 12.3 | 0.0597 (Tuned) | 0.719 | Flown |
| SNAP-19 class (Pioneer, telluride, 1972) | 40 | 650 | 13.6 | 0.0597 | 0.719 | Flown |
| Voyager type (silicon-germanium, 1977) | 157 | 2,400 | 37.7 | 0.0317 | 0.63 | Flown |
| Galileo type (silicon-germanium, 1989) | 300 | 4,500 | 55.9 | 0.0317 | 0.63 | Flown |
| Curiosity type (telluride), on Mars | 114 at landing | 1,880 when new | 45 | 0.0401 | 1 | Flown |
| Curiosity type, in deep space | 110 | 1,880 | 45 | 0.0301 (Tuned) | 1 | Flown |
| Curiosity type with better couples | 135 | 2,000 | 45 | 0.0174 | 1 | Studied |
| Stirling converter | 140 | 500 | 32 | 0 | 1 | Ground-tested |
| Americium-241 (433-year half-life) | 50 | 1,000 | 54 | 0.009 | 1 | Ground-tested |

The Voyager constants are fitted to two points for Voyager 1, 470 W at launch [9] with 439.87 W in 1979 [8], and 267.9 W on 7 October 2011 [9]. After 47 years they give 226 W, against "about 230" quoted in October 2024 [34]. The Curiosity-type value on Mars is the 4.8% average yearly loss used in NASA planning, minus fuel decay [13]. The split assumes the 4.8% includes decay, which the source doesn't say. It has no data for deep space; the 3.8% behind that row is only a label in one of its charts. NASA's fact sheet is more hopeful, with 72 W after 17 years [14] where these give 50 to 58 W. The SNAP-19 row is fitted to two points for Pioneer 10's four units: 94 W at the start of 1987, read from the plotted telemetry [33], and about 65 W after 29 years [32]. It then loses 2.6 W a year in 1987, as published [32]. Against the same plot it reads up to 5 W high in 1974 and at most 2 W high after 1984. At the last signal it gives 62 W, where the source says less than 60 [33]. The aging law is a fit per generator type and doesn't carry over to a new type. Curiosity's heat and mass are from [13] and [14], Voyager's from [10] and [11]. SNAP-19's heat is from [33] and its mass from [32]. For americium replace 126.5 years by 625.

The other rows rest on these. SNAP-9A and the Galileo type are from a history of the American generators [49], where the second gives up to 300 W and is heated by 18 blocks of up to 250 W each. For SNAP-9A we use the aging of SNAP-19. The Galileo type has couples of Voyager's alloy. NASA's estimate for the next generator of that kind is 245 W at the start and 177 W after 17 years [50], and Voyager's aging law gives 177 W (THP-V12d). The better couples for the Curiosity type were expected to give 21 to 24% more at the start and to lose 2.5% a year, fuel decay included [51]. The Stirling converter was specified at 140 W in deep space from 488 W of heat, with at least 85% of that left after 14 years, and up to 32 kg with its controller and cables [52]. Fuel decay alone leaves 90%. The European design with americium gives 10 W from 200 W of heat at 10.8 kg. A model of it with electric heaters in place of the fuel gave 9.1 to 9.3 W. The design should lose less than 1% a year, which leaves at least 9 W after ten years [53]. The row is five of them. The heat never stops, including on the pad and inside a fairing.

**Least power for a working transmitter.** The transmitter stops when M11 can no longer feed it, so the limit comes from the design's own loads. A design of either class below should have loads of priority 0 to 2 that add up to about the bus figure, which is 95% of the generators' output.

| Class | Generators | Bus | Evidence |
|---|---|---|---|
| Pioneer | 60 W | 57 W | At about 65 W Pioneer 10 still ran its transmitter, receiver, command and data handling and one instrument [32]. It had less than 60 W at the end, and most likely fell silent because the bus voltage dropped [33]. |
| Voyager | 200 W | 190 W | The project manager's round figure for running the transmitter [34], taken here as generator output. The X-band amplifier itself draws 48 W in its low mode [35], so most of the 200 W must be equipment that has to run with it. |

### THP-M16 Fission reactors

*F2, Established, with constants from KRUSTY (Measured).* Reactor power $P_f$ comes from delayed neutrons in six groups with the prompt response treated as instant. Reactivity $\rho$ is in dollars, where one dollar is the point at which a reactor no longer needs delayed neutrons:

$$P_f=\frac{\sum_i\lambda_ic_i}{1-\rho},\quad \frac{dc_i}{dt}=a_iP_f-\lambda_ic_i,\quad \rho=\rho_{drum}-\alpha_T(T_f-T_{ref})$$

$$C_f\frac{dT_f}{dt}=P_f+P_d-U(T_f-T_2),\qquad C_2\frac{dT_2}{dt}=U(T_f-T_2)-Q_{load}$$

| Group | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| $\lambda_i$, 1/s | 0.0127 | 0.0317 | 0.115 | 0.311 | 1.40 | 3.87 |
| $a_i$ | 0.038 | 0.213 | 0.188 | 0.407 | 0.128 | 0.026 |

(Standard uranium-235 fast-fission values, unconfirmed.) $T_f$ is fuel temperature, $T_2$ the heat pipes and hot end, $C_f$ and $C_2$ their heat capacities, $U$ the conductance between them. $Q_{load}$ is the heat the converters and any bypass take, equal to electric demand divided by the cycle efficiency below, limited to 120% of rating and to zero while $T_2$ is below 60% of its rated value. For the KRUSTY class $\alpha_T$ = 0.0018 dollars/K averaged from cold (from the 1.42 dollars the source gives for warming to 800 °C) and 0.0020 near 1,073 K, $C_f$ = 6.0 kJ/K, $C_2$ = 9 kJ/K [6], and $U$ = 32 W/K, fitted to one transient. $U$ is zero until the fuel first reaches 773 K, because KRUSTY's sodium heat pipes started at about 500 °C, after the first power peak. Scale $C$ and $U$ with rated power for other designs. Solve implicitly with three fixed passes per 1 s step.

At steady state $\rho$ must be zero, so the fuel returns to $T_{ref}$ at any power, and **the reactor makes whatever the load removes.** The control drums set temperature, not power: moving them by $\rho_{drum}$ shifts the settled temperature to $T_{ref}+\rho_{drum}/\alpha_T$. The model is valid for $\rho$ below 0.8; reaching 0.9 is reported to 10 as a prompt excursion.

**Decay heat.** Ten groups, each a state $D_k$ with $dD_k/dt=\gamma_kP_f-\mu_kD_k$ and $P_d=\sum\mu_kD_k$, where the fission power above excludes $P_d$:

| $\mu_k$, 1/s | 0.13 | 0.0146 | 1.76×10⁻³ | 3.17×10⁻⁴ | 5.35×10⁻⁵ | 1.05×10⁻⁵ | 1.14×10⁻⁶ | 1.99×10⁻⁷ | 4.82×10⁻⁸ | 2.62×10⁻⁹ |
|---|---|---|---|---|---|---|---|---|---|---|
| $\gamma_k$, % | 1.96 | 1.54 | 0.945 | 0.850 | 0.461 | 0.247 | 0.171 | 0.116 | 0.0649 | 0.0429 |

These ten groups follow the 23-group curve for uranium-235 fission products in the ANSI/ANS-5.1-1979 standard within 6% for runs from 1 minute to 30 years. The standard itself was not opened, so the curve's constants are unconfirmed. Up to 10,000 s the curve agrees within 3.2% with the 1994 edition as tabulated by the NRC, less heavy-element decay [27], and within 9% with measurements after a 24-hour run [28]. Don't use the common short formula $0.0622\,t^{-0.2}$: it reads 17% to 20% low between 10 and 1,000 s, when a core without cooling is lost.

| Percent of fission power left after | 10 s | 1 h | 1 day |
|---|---|---|---|
| a 30-minute run | 3.2 | 0.16 | 0.003 |
| a one-year run | 4.7 | 1.2 | 0.43 |

A megawatt-thermal reactor that loses its cooling still has 12 kW to lose an hour later. Document 02 uses the same groups for nuclear rockets.

**Conversion.** Electric power is $\eta Q_{load}$ with $\eta=f_C(1-T_{cold}/T_{hot})$, falling linearly to zero below 30% of rated heat.

| Cycle | $f_C$ | Hot side, K | Moving parts wear | Status |
|---|---|---|---|---|
| Thermoelectric | 0.12 | up to 1,300 | none | Flown (unconfirmed) |
| Thermionic | 0.15 | 1,600 to 1,900 | none | Flown (unconfirmed) |
| Stirling | 0.50 | up to 1,100 | piston | Ground-tested |
| Brayton (gas turbine) | 0.55 | up to 1,150, or 1,500 with refractory metal | turbine | Ground-tested, Studied when hot |
| Rankine (potassium vapor) | 0.60 | up to 1,450 | turbine | Studied |

KRUSTY's Stirling engines ran at 30 to 34% thermal efficiency, about half of the ideal limit [5]; the rest are Tuned.

**Start and stop.** KRUSTY took 1.5 hours from cold to 800 °C [5]. A game reactor starts by inserting at most 0.15 dollars and holding, which gives an e-folding time near 55 s. Liquid-metal loops must be thawed first. Before first criticality a reactor is only mildly radioactive; after that it is a permanent hazard to anyone outside the shield cone.

**Shadow shield.** Only a cone behind the shield is protected. With reactor radius $r_c$ and payload radius $R_p$ at distance $L_p$, the limiting ray runs from the core's edge to the payload's edge, so the shield's radius at distance $x$ is $r(x)=r_c+x\,(R_p-r_c)/L_p$. A shield starting $x_0$ from the core with thickness $t_s$ has $r_1=r(x_0)$, $r_2=r(x_0+t_s)$ and volume $\tfrac{\pi t_s}{3}(r_1^2+r_1r_2+r_2^2)$. For $r_c$ = 0.35 m, $x_0$ = 0.8 m, $t_s$ = 0.6 m, $R_p$ = 8 m and $L_p$ = 60 m, the half-angle is 7.3° and the volume 0.45 m³. Doubling the angle makes it 0.76 m³. Long booms save shield mass, and radiators must stay inside the cone, so they taper toward the reactor. For dose we give 08 the fission and decay power in watts, position and axis of the core, layer thicknesses, and the cone. One watt is 3.12 × 10¹⁰ fissions per second.

### THP-M17 Beamed power

*F1. Optics Established; use in space at scale Studied.* Best-case collected fraction between a transmitter of diameter $D_t$ and a receiver $D_r$ at range $R$ and wavelength $\lambda_w$ is $1-\exp[-(\pi D_tD_r/4\lambda_wR)^2]$. Multiply by transmitter efficiency (laser 0.4, microwave 0.75), pointing loss from 05 and receiver efficiency (laser cells 0.45, microwave rectifier 0.80), all Tuned. A 1 μm laser from 4 m optics on Earth collects 19% on a 60 m array at the Moon. A 5.8 GHz link from geostationary orbit needs a kilometer-wide transmitter and a 3 km receiver to collect 80%. Rejected heat at both ends is counted like any other.

### Power sources by mass

| Source | W per kg at 1 au, or as stated | Status |
|---|---|---|
| Station silicon wings | 28 (31 kW, 1,088 kg) [1][2] | Flown |
| Roll-out arrays | 100 [23] | Flown |
| Large round membrane arrays with low-light cells | 228 at 1 au, 11 at 5 au [17] | Studied |
| Fuel cells, without reactants | 13 (Apollo) [20] to 60 | Flown |
| Voyager and Curiosity type generators | 4.2 and 2.4 [10][14] | Flown |
| Small heat-pipe reactor with Stirling, 1 to 10 kW | 2 to 7 (unconfirmed) | Ground-tested at 1 kW class |
| 100 kW reactor, 1980s designs | about 20 (unconfirmed) | Studied |
| 1 to 10 MW reactor with Brayton | 50 to 150 (unconfirmed) | Studied |
| Beyond 1 kW per kg from fission | assumed only | **Speculative** |

Fusion power belongs to [document 12](12-advanced-propulsion-and-deep-space.md), and its waste heat still leaves through M6.

A reactor plant's mass is built from parts, not from this table: core and drums 300 kg + 0.25 kg/kW thermal; shield volume times 1,500 kg/m³ for lithium hydride plus a tungsten layer, with $r_c$ = 0.35 m up to 1 MW thermal and growing as the cube root above; conversion 5 kg/kW electric; power electronics 3 kg/kW electric; radiator area times the M6 mass (Tuned, Studied technology). A 1 MW electric plant with a 1,150 K to 500 K cycle comes to 13.2 t, or 76 W/kg, and a 28 kW plant to 1.3 t, or 21 W/kg. These are lower limits, because structure, spares and a second converter are not included. Conversion and electronics are 61% of the large plant.

## 4. Time warp

| Regime | Heat | Power |
|---|---|---|
| Live, Fast | M1 at 1 s | M11 at 1 s |
| Coast, closed orbit | Repeating orbit solution, steps of 120 s with heating averaged inside each step | Charge integrated exactly between eclipse edges |
| Coast, cruise or landed | M1 with steps from 5 s to 1 hour (step rule in M1) | Same |
| Campaign | Stored hot and cold extremes; slow nodes integrated on mean heat flow | Energy ledger; deepest discharge of each orbit checked against the limit |

**Closed orbits.** For the current attitude mode, power mode and Sun angle, run M1 around one orbit until start and end agree within 0.1 K (at most 30 orbits, always counted the same way). Store each node's hottest, coldest and mean temperature, heater energy, and radiator and tank heat. Recompute when the Sun's angle to the orbit plane moves 2°, on any change of mode or load, and at least every 10 days. In a 10-node test vehicle in low orbit, 120 s steps reproduced the 5 s extremes within 3.1 K and the means within 0.8 K, although the array itself swings 126 K, and the state of charge within 0.1 point after 15 orbits. Steps of 300 s are too long (up to 11 K). This tests the step length only; THP-V23 is the test of the whole procedure.

**For the industry ledger** of [document 11](11-off-world-industry.md), Campaign supplies two numbers per site. The electric power is constant between events; for solar arrays it is the mean over the local day, provided the batteries can carry the night. The radiator panel temperature is the daily mean from M6 and the repeating day of the site's network. Both are recomputed at every event and at least every 10 days.

**Slow nodes.** Any node whose heat capacity divided by its total conductance exceeds one orbit (tanks, soil, shielding) keeps its own history. It is stepped with the orbit-mean heat flow, so a slow warm-up over weeks is not lost.

**Hand-offs.** Entering Coast, stored heat $\sum C_iT_i$ is recorded. Fast nodes jump to the repeating solution; the difference in stored heat is added to the slowest connected node, so total energy is conserved. Leaving Coast, fast nodes start from the repeating solution at the actual orbit phase. State of charge, reactants, dust, wear and melted fractions carry over unchanged. Reactor delayed-neutron groups restart at equilibrium for the current power; decay-heat groups are integrated exactly in every regime.

**Delegated flights** ([foundations, section 4.4](00-foundations.md#44-delegated-flights)) run the Live models unchanged as a separate job. A certified table carries reactants used, battery wear, heater energy and peak node temperatures from this document, read at the flight's own conditions. When the player opens a flight that came from a table, temperatures are those of the full job, and reactants and wear are scaled to end at the table's totals.

**Events solved for, not sampled:** eclipse edges, sunrise and sunset, battery empty or below reserve, load shed, a node reaching a limit or a freezing point, reactants at reserve, generator power dropping below demand, start of a dust storm.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Position (which gives $H$ and the nadir direction), Sun direction, solar flux and zenith angle, eclipse fraction averaged over the step, air state with water vapor, wind, cloud, dust optical depth | Ground temperature |
| HEAT | From 02: engine and nozzle heating of nodes, soak-back after shutdown. From 04: aerodynamic heating of outer nodes, and heat reaching the heat-shield bondline. From 05: actuator and transmitter heat. From 07: cabin heat and moisture. From 09: friction and pad heat, and dust coverage. From 10: fire. | Node temperatures, including four walls per structure ring (03, 04, 10); heat to each tank wall (02), cabin wall (07) and suit (07); loop heat rejected; frost mass in kg and thickness in m per outer node (02, 03) |
| FLUID | Tank and cabin temperatures; reactant pressures | Reactant and evaporant use (02), fuel-cell water (07) |
| POWER | Demand per load from every owner | Supply, state of charge, shed list, bus voltage |
| DOSE | $\Phi$ for solar cells, dose to electronics | Fission and decay power of each power reactor in watts, position and axis of its core, shield layers and cone (08) |
| LOAD | Acceleration at droplet radiators | |
| HEALTH | Faults: pump, valve, heater stuck, cell string, loop leak, stuck joint | |
| COMMAND | Switch states, setpoints, radiator and array angles, drum position | |

Limit crossings go to the event log. Battery cycles, pump and turbine hours and time above working temperature go to document 10, which adds them up for each serial number.

Heat-shield soak-back: after entry, 04 keeps solving the in-depth profile and passes the bondline flux until the largest temperature difference through the thickness is below 20 K. Then each zone becomes one node holding the same energy.

These packets carry the truth. Crew, scripts and controllers read temperatures, voltages and state of charge through sensors, with the errors defined in 05 and 10. [Document 15](15-prediction-and-explanation.md) supplies predicted values and bands.

## 6. Cost

| Object | Values of state | Operations per step | Longest step |
|---|---|---|---|
| Vehicle with 96 nodes | 96 + 8 melted fractions + 20 loop and bus | 1.3 million (M1, two iterations), 30,000 (M2), 5,000 (power) | 1 s |
| Typical vehicle, 40 nodes | about 60 | 0.11 million + 15,000 | 1 s |
| Station or large ship, 192 nodes | about 260 | 9.9 million | 1 s |
| Vehicle with 12 nodes | about 20, plus up to 96 stored offsets | 5,500 + 2,000 in Live; one orbit solution of at most 11 million operations every few days in Coast | 1 s, 120 s |
| Reactor | 6 + 10 + 2 + 1 | 500 | 1 s |
| Ground site | 11 | 1,500 | 6 h (Moon), 15 min (Mars, Earth) |
| New network after docking or damage | none | about 2 billion, once (estimate) | background, 2 s of simulation time |

Four 96-node vehicles cost about 6 million operations per second of simulation. The 1 s solve would take a large share of the 2.25 ms allowed for a 10 ms vehicle step, so it runs beside those steps: it starts from the state at one whole second and its result is applied at the next. A shadow map is 256 bytes per facet, at most 150 KB for a 96-node vehicle, and identical vehicles share it. The Coast figure is 47 steps of 120 s around an orbit, repeated 30 times. Transcendental functions used: exp, ln, arcsine, arccosine, cosine and powers with fixed fractional exponents; all come from the shared portable library.

## 7. Limits handed to failures (document 10)

| Quantity | Limit | What follows |
|---|---|---|
| Node temperature, electronics | 253 to 323 K working, 233 to 343 K survival | Wear above working range, failure outside survival |
| Battery temperature | M13 table; 343 K | Loss of life; thermal runaway at 403 K and above (Tuned) |
| Battery charge below 273 K | Any | Permanent capacity loss |
| Battery state of charge | 0 | Bus undervoltage |
| Bus voltage | 80% of nominal (M11) | Bus loss |
| Propellant line or thruster temperature | 275 K hydrazine, 262 K nitrogen tetroxide, 221 K monomethylhydrazine (unconfirmed) | Frozen, blocked; may burst on thaw |
| Loop fluid temperature | Freezing points in M5 | Flow stops, tubes may burst |
| Loop flow | Below 30% of design | Cold-plate nodes heat up |
| Heat pipe load | Ceiling in M5 | Dry-out |
| Solar wing temperature | 413 K flexible, 523 K near-Sun design | Bond and cell damage |
| Solar cell radiation $\Phi$ | none, continuous | Permanent power loss |
| Reactor fuel temperature | 1,150 K uranium-molybdenum, 1,900 K ceramic (Tuned) | Swelling, then core damage |
| Reactor reactivity | 0.9 dollars | Prompt excursion |
| Heat-shield bondline | From 04 | From 04 |
| Shield attitude near the Sun | Facet outside full shadow receiving above 5 kW/m² | Fast overheating |
| Radiator micrometeoroid hits | Exposed tube area, reported | Leak rate from 10 |

## 8. Validation

[check_06_thermal_power.py](checks/check_06_thermal_power.py) runs every case in this table. Counting sub-cases, 27 pass, 13 miss and 8 are fits, which don't count as passes. Tolerances are the foundations' defaults: 10⁻⁶ for analytic cases, 5% for performance, 10% for temperature differences, 10 K for absolute temperatures, and 5 K and 2 points of charge for time warp. Four differ: V1 allows 0.1 K because the method is first order in time, V2 and V25 are held to 10⁻⁹, and V4 to 5 K, half the default.

| Case | Test | Computed | Expected | Error (limit) | Result |
|---|---|---|---|---|---|
| THP-V1 | Radiating plate cooling for 1 h, exact solution | 236.74 K | 236.73 K | 0.01 K (0.1) | PASS |
| THP-V2 | Energy ledger of a random 24-node network over 1 h, share of the heat input | 4 × 10⁻¹² | 0 | (10⁻⁹) | PASS |
| THP-V3 | View factor against numerical integration, worst of 18 | under 10⁻¹⁵ | 0 | (10⁻⁶) | PASS |
| THP-V4a, b | Radiator outlet with 4 segments against the continuous solution | 327.1; 331.7 K | 325.1; 331.1 K | +2.0; +0.6 K (5) | PASS |
| THP-V5 | Best $T_c/T_h$ for an ideal cycle | 0.750 | 0.750 | (10⁻⁶) | PASS |
| THP-V6a, b, c | Lunar equator at noon, midnight, dawn [7] | 385, 100, 93 K | 385, 101, 95 K | under 2 K (10) | PASS |
| THP-V7 | Webb sunshield, warmest part of layer 5 [21] | 222 K | 221 K | +1 K (10) | FIT |
| THP-V8 | New station solar wing [1] | 32.3 kW | 31 kW | +4.2% (5%) | FIT |
| THP-V9 | Lucy's arrays at 5.7 au, from 18 kW near Earth [24][29] | 580 W | 504 W | +15% (5%) | **MISS** |
| THP-V10 | Opportunity in the 2018 storm [18] | 39 Wh | 22 Wh | +79% (5%) | **MISS** |
| THP-V11a, b | Apollo 14 fuel cells, 435 kWh: water; hydrogen [19] | 344.5; 38.6 lb | 342.3; 38.26 lb | +0.7; +0.8% (5%) | PASS |
| THP-V12a | Voyager 2 power in October 2011 [9] | 267.8 W | 269.2 W | −0.5% (5%) | FIT |
| THP-V12b | Curiosity power lost in 80 sols, 2018 [12] | 0.93 W | about 1 W | −7% (5%) | **MISS** |
| THP-V12c | Pioneer 10 power in 1984, 1992 and 1996, worst of three [32] | 101 W | 105 W | −3.8% (5%) | FIT |
| THP-V12d | Next silicon-germanium generator after 17 years, by Voyager's aging law [50] | 177.3 W | 177 W, NASA's estimate | +0.2% (5%) | PASS |
| THP-V13a | KRUSTY period after 0.15 dollars [6] | 55 s | about 50 s | +10% (5%) | **MISS** |
| THP-V13b | KRUSTY first power peak [6] | 3.1 kW | 3.7 kW | −16% (5%) | **MISS** |
| THP-V13c | KRUSTY fuel overshoot, cooling lost at 27 h [6] | 10.0 K | 16 K | −38% (10%) | **MISS** |
| THP-V13d | KRUSTY lowest power, cooling lost at 20 h [6] | 1.37 kW | 1.25 kW | +10% (5%) | **MISS** |
| THP-V13e | KRUSTY oscillation period after 20 h [6] | 25 min | 21 min | +19% (5%) | **MISS** |
| THP-V13f | KRUSTY fuel overshoot after 20 h [6] | 8.0 K | 15 K | −47% (10%) | **MISS** |
| THP-V14 | KRUSTY decay heat at shutdown [6] | 91 W | 80 W | +14% (5%) | **MISS** |
| THP-V15a, b | Coast steps of 120 s against 5 s, hot and cold extremes, two Sun angles | 3.1; 3.0 K | 0 | (5 K) | PASS |
| THP-V16a | Decay heat after a 24-hour run, worst of 25 times from 1 to 10,414 s [28] | 1.064 of measured | 1 | +6.4% (5%) | **MISS** |
| THP-V16b | The same after 89,320 s [28] | 0.156 MeV per fission | 0.146 | +7% (5%) | **MISS** |
| THP-V17a | Node without heat capacity, suddenly heated from 10 to 1,100 W, one step | 394.61 K | 394.61 K | (10⁻⁶) | PASS |
| THP-V17b | Wing leaving shadow with the M1 step rule against 1 s steps, worst at any time | 2.5 K | 0 | (5 K) | PASS |
| THP-V18a | Temperature after freezing under a constant heat loss | 230.00 K | 230 K | (10⁻⁶) | PASS |
| THP-V18b | Energy ledger over a freeze and thaw of a stopped loop | 2 × 10⁻¹² | 0 | (10⁻⁶) | PASS |
| THP-V19 | State of charge over 15 orbits, 120 s steps against 5 s | 0.06 points | 0 | (2 points) | PASS |
| THP-V25 | Stored heat through a change from 40 nodes to 12 and back, with capacities changed meanwhile | 2 × 10⁻¹⁶ | 0 | (10⁻⁹) | PASS |
| THP-V27a, b | Sea temperature of M8 at ten places on the US coast, coldest and warmest month, worst error [45] | +6.6; +8.3 K | 0 | (10 K) | PASS |
| THP-V28a | Clear days in January at 11 green stations: ground before dawn; hottest hour, worst error [47] | +2.1; −3.6 K | 0 | (10 K) | FIT, both |
| THP-V28b | The same in July at 9 green stations [47] | −1.9; +6.9 K | 0 | (10 K) | FIT, both |
| THP-V28c | The same in July on dry soil at Palestine, Texas: before dawn [47] | 293.0 K | 295.6 K | −2.6 K (10 K) | PASS |
| | hottest hour | 315.9 K | 328.9 K | −13 K (10 K) | **MISS** |
| THP-V28d | Clear days in January in the desert at Las Cruces: before dawn; hottest hour [47] | 262.5; 297.1 K | 265.8; 295.3 K | −3.3; +1.8 K (10 K) | PASS, both |
| THP-V28e | The same in July [47] | 286.0; 334.6 K | 290.9; 328.6 K | −4.9; +6.0 K (10 K) | PASS, both |

**What the passes prove.** Fourteen of the 27 test the solver, not nature. V12d compares our aging law with NASA's estimate for a generator that hasn't flown, so it tests neither. V28d and V28e test the ground model with values set before we saw the measurements. The air and its humidity come from the station, so they don't test the climate. V27 compares a formula of latitude and season, set before the comparison, with monthly means between 21° and 58° N; the mean error is 2.9 K. V6 uses soil properties measured by the same satellite whose temperatures it is compared with, so it mainly tests our coarse grid. V11 tests Faraday's law with a published cell voltage.

**Why eight results are fits.** V28a and V28b, four of them, use a wetness chosen on those stations. V7 takes the published front temperature as input and compares a stack without edge openings with the one spot where that is reasonable. The cell efficiency, cell temperature and wiring factor in V8 were chosen with the 31 kW figure in view. V12a uses constants fitted to Voyager 1, a sister ship with the same generators, partly on the same day. V12c uses constants fitted to the same spacecraft in other years.

**Why the others miss.**

- V28c: the model's soil never dries out. We read the hot ground at Palestine as dry soil, without having checked the station's soil moisture. The game keeps no history of rain, so it can't tell when ground has dried.
- V9: see weak light in M12. Lucy's figures are plans, not measurements.
- V10: the source gives 645 Wh on 1 June without an optical depth, and 22 Wh about a week later. We paired them with 0.6 (assumed) and the 10.8 estimated for 10 June. Dust settling during the storm is ignored, and the answer depends strongly on how much light dust absorbs (27 Wh at 90% scattering, 58 Wh at 94%). All are far below what the rover needs to survive.
- V12b: the published loss is a one-digit figure, and 4.8% a year is a planning average.
- V13: the published period is rounded, and we use generic delayed-neutron constants. The transients use one feedback coefficient at a time and two core nodes. $U$ was fitted to the lowest power after 27 h, which is therefore not listed; the 20 h cases are independent of it. The behavior is right, with overshoots too small and oscillations too slow.
- V14: the 80 W is the source's own estimate, not a measurement, and we approximate the power history by two constant levels. The source's later estimates, about 10 W after 3 h and 2 W after a day, compare with 11 W and 2.3 W.
- V16: the ten groups inherit most of this from the standard, which reads 3% to 9% above this experiment. The error is on the safe side.

**Targets** for the real implementation:

| Case | Test | Expected | Tolerance | Venue |
|---|---|---|---|---|
| THP-V20 | Station outside loop over one orbit [3] | 35 kW rejected, supply at 2.8 °C | 5%, 10 K | component test. An ideal panel model gives a ceiling of 82 kW, so panel efficiency and the hot case need data first. |
| THP-V21 | Station load carried over an orbit [2] | 84 to 120 kW | 5% | headless mission. A simple balance gives 142 kW with new wings and 114 kW with 20% wear. |
| THP-V22 | Curiosity rover temperatures over a sol | flight data, not opened yet | 10 K | headless mission |
| THP-V23 | Whole Coast procedure against Live for 7 days | same extremes and charge | 5 K, 2 points | headless mission |
| THP-V24 | Lander through a lunar night, with and without heaters | flight data, not opened yet | 10 K | headless mission |
| THP-V26 | Frost thickness on a bare oxygen tank after a hold of known length and weather | measurement, not found yet | factor of 2 | component test |

## 9. What is uncertain, speculative or left out

- **Speculative:** fission above 1 kW/kg. **Studied, never flown:** liquid droplet radiators, megawatt reactors, hot Brayton and Rankine cycles, kilometer-scale beamed power.
- Insulation and joint conductance are the weakest numbers in ordinary spacecraft. The heat leak of each carries a hidden spread of ±40%: 35% shared by the design and 20% per unit (Tuned). A thermal vacuum test on the ground measures it. Battery capacity (±3%), cell output (±2%) and cooler efficiency (±10%) vary per unit. All are fixed at design or build, and all are zero while the campaign rule "hardware surprises" is off.
- The unconfirmed values that matter most are surface properties, dust optical properties, solar-cell temperature coefficients and reactor plant masses.
- Ground and air temperatures at sites on Earth are Tuned averages. They have no cold waves or heat waves, which move real launch sites by 10 K or more. Away from the eight launch sites, which have measured monthly means, they read 10 to 23 K too cold in winter on coasts that the sea keeps mild, such as Norway's and southern Alaska's.
- Solar array output beyond 3 au rests on two fits and one comparison that misses by 15%.
- Reactor constants come from one small reactor. Larger cores will differ, and moderated cores also have xenon poisoning, which we leave out. Restarts of moderated reactors are therefore too easy. Decay heat covers fission products of uranium-235 only.
- Left out because no decision depends on it: thermal bending of structure, two-phase loop instabilities, electrical switching transients, partial-shadow hot spots, Saturn ring shine, and temperature-dependent emissivity.

## 10. Questions for other teams

| ID | To | Request |
|---|---|---|
| THP-Q7 | Reference data | Before tuning starts we need sourced values for the masses of lithium and droplet radiators, solar-cell efficiency below 200 K, and how surfaces age. |

## 11. Sources

1. F. Davies, NASA Johnson Space Center, [Overview of International Space Station Electrical Power System](https://ntrs.nasa.gov/api/citations/20160014034/downloads/20160014034.pdf), 2016.
2. Wikipedia, [Electrical system of the International Space Station](https://en.wikipedia.org/wiki/Electrical_system_of_the_International_Space_Station). Read December 2026.
3. Boeing and NASA, [Active Thermal Control System (ATCS) Overview](https://www.nasa.gov/wp-content/uploads/2021/02/473486main_iss_atcs_overview.pdf).
4. P. Dalton, E. Schwanbeck, T. North, S. Balcer, [International Space Station Lithium-Ion Battery](https://ntrs.nasa.gov/api/citations/20170004112/downloads/20170004112.pdf), NASA Aerospace Battery Workshop, 2016.
5. M. Gibson, D. Poston, P. McClure, T. Godfroy, M. Briggs, J. Sanzi, [Kilopower Reactor Using Stirling TechnologY (KRUSTY) Nuclear Ground Test Results and Lessons Learned](https://ntrs.nasa.gov/api/citations/20180007389/downloads/20180007389.pdf), NASA/TM-2018-219941, 2018.
6. D. Poston, M. Gibson, R. Sanchez, P. McClure, [Results of the KRUSTY Nuclear System Test](https://www.osti.gov/pages/servlets/purl/1648091), *Nuclear Technology* 206, 2020.
7. P. Hayne et al., [Global regolith thermophysical properties of the Moon from the Diviner Lunar Radiometer Experiment](https://arxiv.org/pdf/1711.00977), 2017. Equatorial temperatures quoted there from Vasavada et al. 2012.
8. A. Lockwood, G. Stapfer, JPL, [Progress Report No. 33, Thermoelectric Generator Testing and RTG Degradation Mechanisms Evaluation](https://www.osti.gov/servlets/purl/5531078), 1979.
9. Wikipedia, [Voyager program](https://en.wikipedia.org/wiki/Voyager_program). Read December 2026.
10. Wikipedia, [MHW-RTG](https://en.wikipedia.org/wiki/MHW-RTG). Read December 2026.
11. D. Woerner et al., JPL, [The Mars Science Laboratory (MSL) MMRTG In-Flight: A Power Update](https://ntrs.nasa.gov/citations/20150005503), 2013 (abstract).
12. E. Lakdawalla, The Planetary Society, [Book excerpt on Curiosity's MMRTG](https://www.planetary.org/articles/0514-book-excerpt-curiosity-mmrtg), 2018.
13. J. Zakrajsek, D. Cairns-Gallimore, [Usage of Multi-Mission Radioisotope Thermoelectric Generators for Future Potential Missions](https://ntrs.nasa.gov/api/citations/20170000017/downloads/20170000017.pdf), 2016.
14. NASA, [Multi-Mission Radioisotope Thermoelectric Generator fact sheet](https://science.nasa.gov/wp-content/uploads/2024/02/mmrtg-factsheet-updated-5-18-20-1.pdf), 2020.
15. JPL, [NASA's Juno Spacecraft Breaks Solar Power Distance Record](https://www.jpl.nasa.gov/news/nasas-juno-spacecraft-breaks-solar-power-distance-record), 2016.
16. G. Landis, J. Fincannon, [Study of Power Options for Jupiter and Outer Planet Missions](https://ntrs.nasa.gov/api/citations/20160004679/downloads/20160004679.pdf), 2015.
17. A. Boca et al., [Solar Arrays for Low-Irradiance Low-Temperature and High-Radiation Environments](https://ntrs.nasa.gov/api/citations/20170010685/downloads/20170010685.pdf), JPL, 2017.
18. The Planetary Society, [Mars Exploration Rovers Update: Opportunity Pummeled by Massive Dust Storm](https://www.planetary.org/articles/06-mer-update-opportunity-dust-storm-sleep), 2018.
19. NASA, [Apollo 14 Mission Report, section 7](https://nasa.gov/wp-content/uploads/static/history/alsj/a14/a14mr07.htm), 1971.
20. North American, [CSM Electrical Power Subsystem, pages 99 to 116](https://www.nasa.gov/wp-content/uploads/static/history/alsj/CSM13_Electrical_Power_Subsystem_pp99-116.pdf), Apollo news reference.
21. NASA, [Webb's Sunshield](https://science.nasa.gov/mission/webb/webbs-sunshield). Read December 2026.
22. NASA, [Parker Solar Probe Press Kit](https://www.nasa.gov/wp-content/uploads/2018/02/parkersolarprobe_presskit_august2018_final.pdf), 2018.
23. NASA Small Spacecraft Systems Virtual Institute, [State-of-the-Art of Small Spacecraft Technology: Power](https://www.nasa.gov/smallsat-institute/sst-soa/power-subsystems). Read December 2026.
24. NASA, [Lucy fact sheet](https://www.mdscc.nasa.gov/wp-content/uploads/2021/10/lucy_fact_sheet_final_1.pdf), 2021.
25. NASA Small Spacecraft Systems Virtual Institute, [State-of-the-Art of Small Spacecraft Technology: Thermal Control](https://nasa.gov/smallsat-institute/sst-soa/thermal-control). Read December 2026.
26. [Improvement in the performance of multilayer insulation technique and impact in the rare physics search experiments](https://arxiv.org/pdf/2107.09053), arXiv 2107.09053, 2021. Equation 6 and Table 1.
27. U.S. Nuclear Regulatory Commission, [Decay Heat Changes to 50.46 and Appendix K](https://www.nrc.gov/docs/ML0217/ML021720702.pdf), Attachment 1, about 2002. Table 2.
28. I. Gauld, [Data Compilation and Analysis of Fission Product Decay Heat Experiments](https://nds.iaea.org/media/docs/fission/Gauld_SummaryReport_2019.pdf), INDC(NDS)-0606. Table 1, from Friesenhahn et al. 1976.
29. NASA, [Lucy Spacecraft Chapter](https://ntrs.nasa.gov/api/citations/20250001468/downloads/Lucy_Spacecraft_Chapter.pdf), NTRS 20250001468.
30. Wikipedia, [Juno (spacecraft)](https://en.wikipedia.org/wiki/Juno_(spacecraft)). Read December 2026.
31. P. Jenkins, G. Landis et al., NASA Glenn, [A Dust Characterization Experiment for Solar Cells Operating on Mars](https://ntrs.nasa.gov/citations/20020031145), 2000.
32. J. Anderson, P. Laing, E. Lau, A. Liu, M. Nieto, S. Turyshev, [Study of the anomalous acceleration of Pioneer 10 and 11](https://arxiv.org/pdf/gr-qc/0104064), 2002.
33. S. Turyshev, V. Toth, [The Pioneer Anomaly](https://arxiv.org/pdf/1001.3686), 2010. Sections 2.2.3, 2.2.4 and 2.3.3, figure 2.14.
34. Space.com, [How long can the Voyager probes keep exploring interstellar space?](https://www.space.com/space-exploration/how-long-can-the-voyager-probes-keep-exploring-interstellar-space-nasa-gearing-up-for-big-bang-maneuver-to-boost-dwindling-power-levels), 2026. Quotes S. Dodd (2022) and A. Cummings (2024).
35. JPL, [Voyager Telecommunications](https://csclub.uwaterloo.ca/~pbarfuss/Descanso4--Voyager.pdf), DESCANSO Design and Performance Summary Series, Article 4, March 2002. Table 3-3.
36. M. Kandula, NASA Kennedy Space Center, [On the Effective Thermal Conductivity of Frost Considering Mass Diffusion and Eddy Convection](https://ntrs.nasa.gov/api/citations/20110001592/downloads/20110001592.pdf), NTRS 20110001592. Equation 1b, from Yonko and Sepsy 1967.
37. E. Marquardt, J. Le, R. Radebaugh, NIST, [Cryogenic Material Properties Database](https://trc.nist.gov/cryogenics/Papers/Material_Properties/2000-Cryogenic_Material_Properties_Database.pdf), 2000. Tables 1A and 2.
38. Wikipedia, [Solar panels on spacecraft](https://en.wikipedia.org/wiki/Solar_panels_on_spacecraft). Read December 2026.
39. S. Bailey, R. Raffaelle, K. Emery, [Space and Terrestrial Photovoltaics: Synergy and Diversity](https://ntrs.nasa.gov/api/citations/20030000611/downloads/20030000611.pdf), NASA Glenn, NTRS 20030000611.
40. W. Cherry, L. Slifer, NASA Goddard, [Solar Cell Radiation Damage Studies with 1 MeV Electrons and 4.6 MeV Protons](https://ntrs.nasa.gov/api/citations/19640005931/downloads/19640005931.pdf), NASA Technical Note, February 1964. Tables 2 and B8.
41. P. Bauer, [Batteries for Space Power Systems](https://ntrs.nasa.gov/api/citations/19690008710/downloads/19690008710.pdf), NASA SP-172. Chapters 4, 6 and 13.
42. B. Bragg, J. Casey, J. Trout, [Primary Battery Design and Safety Guidelines Handbook](https://ntrs.nasa.gov/api/citations/19950010146/downloads/19950010146.pdf), NASA RP-1353, 1994. Section 5.1.
43. L. Thaller, A. Zimmerman, [Overview of the Design, Development, and Application of Nickel-Hydrogen Batteries](https://ntrs.nasa.gov/api/citations/20030062140/downloads/20030062140.pdf), NASA/TP-2003-211905, 2003.
44. J. Dunlop, G. Rao, T. Yi, [NASA Handbook for Nickel-Hydrogen Batteries](https://ntrs.nasa.gov/api/citations/19940008792/downloads/19940008792.pdf), NASA RP-1314, 1993.
45. NOAA, [Coastal Water Temperature Guide, all regions](https://www.ncei.noaa.gov/access/coastal-water-temperature-guide/all_table.html). Monthly means, read December 2026.
46. J. Henninger, [Solar Absorptance and Thermal Emittance of Some Common Spacecraft Thermal-Control Coatings](https://ntrs.nasa.gov/citations/19840015630), NASA RP-1121, 1984.
47. NOAA, [U.S. Climate Reference Network, hourly data](https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/). Twelve stations. Which days count and how they were averaged is in `oracles/seat/README.md`.
48. NOAA, [Global Historical Climatology Network, monthly, version 4](https://www.ncei.noaa.gov/pub/data/ghcn/v4/). Mean temperatures of the stations in `oracles/seat/climate.csv`.
49. G. Schmidt, T. Sutliff, L. Dudzinski, NASA, [Radioisotope Power: A Key Technology for Deep Space Exploration](https://ntrs.nasa.gov/api/citations/20120016365/downloads/20120016365.pdf), IAC-09-C4.7-C3.5.4, 2009.
50. NASA, [Next Generation Radioisotope Thermoelectric Generators](https://science.nasa.gov/wp-content/uploads/2024/02/nf%E2%80%932022%E2%80%9311%E2%80%93628%E2%80%93hq-next-gen-factsheet-508.pdf), fact sheet NF-2022-11-628. The 17 years include three in store.
51. J. Zakrajsek, D. Cairns-Gallimore, [Radioisotope Power Systems](https://newfrontiers.larc.nasa.gov/NF4/PDF_FILES/02-Zakrajsek.pdf), New Frontiers 4 Technology Workshop, 2016. The chart "eMMRTG Power Predictions".
52. [ASRG User Interface Control Document](https://discovery.larc.nasa.gov/PDF_FILES/16ASRG_User_ICD.pdf), 912IC002085, revision 3, May 2010. Sections 4.2 and 5.1.2.
53. R. Ambrosi et al., [European Radioisotope Thermoelectric Generators and Radioisotope Heater Units for Space Science and Exploration](https://link.springer.com/content/pdf/10.1007/s11214-019-0623-9.pdf), *Space Science Reviews* 215:55, 2019. Table 6 and section 4.
54. NIST, [Thermophysical Properties of Fluid Systems](https://webbook.nist.gov/chemistry/fluid/). Ammonia and water along the saturation line, read December 2026.
55. Å. Melinder, *Properties of Secondary Working Fluids for Indirect Systems*, 2010, as given by the program [CoolProp](https://www.coolprop.org/fluid_properties/Incompressibles.html). Not opened itself. Propylene glycol, half by mass.
56. W. O'Donnell, P. Papanikolaou, C. Reed, [The Thermophysical and Transport Properties of Eutectic NaK near Room Temperature](https://www.osti.gov/servlets/purl/5935241), ANL/FPP/TM-237, 1989.
57. H. Davison, [Compilation of Thermophysical Properties of Liquid Lithium](https://ntrs.nasa.gov/citations/19680018893), NASA TN D-4650, 1968.
58. W. Ellis, NASA Johnson Space Center, [Spacecraft Active Thermal Control Technology Status](https://ntrs.nasa.gov/citations/19790001965), 1978.
59. A. Juhasz, [High Conductivity Carbon-Carbon Heat Pipes for Light Weight Space Power System Radiators](https://ntrs.nasa.gov/citations/20080045532), NASA TM-2008-215420, 2008.
60. T. El Dannaoui et al., [Production and Characterization of Additively Manufactured Radiator Panels](https://ntrs.nasa.gov/citations/20240009793), Thermal and Fluids Analysis Workshop, 2024. Its introduction, which quotes Mason 2007 and Mason et al. 2008.
61. A. Juhasz, G. Peterson, [Review of Advanced Radiator Technologies for Spacecraft Power Systems and Space Thermal Control](https://ntrs.nasa.gov/citations/19940032314), NASA TM-4555, 1994.
