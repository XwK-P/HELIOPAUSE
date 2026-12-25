# Thermal and power

Every watt a ship uses ends as heat, and in vacuum the only way to lose heat for good is to radiate it or to throw mass overboard. This document says how the game computes temperatures, heat flows and electric power for anything the player builds, from a battery-powered lander to a megawatt nuclear ship, and what it leaves out.

The models here are a lumped network of temperatures (the kind a thermal engineer uses for a first design), external heating from the Sun and planets, radiators and coolant loops, and a power bus fed by solar arrays, batteries, fuel cells, radioisotope generators and fission reactors. All of them run in Live on the frozen design the player builds, with no manual thermal modeling needed.

## 1. What the player notices, and what we decided

- A ship in low Earth orbit crosses from sunlight to shadow about 16 times a day. Thin arrays swing by more than 100 K, heaters come on, and batteries carry the load.
- Going outward, sunlight falls with the square of distance. A 14 kW array at Earth gives about 500 W at Jupiter. Going inward, the same law turns a sunshield into the most important part of the ship.
- Radiators shape big ships. A panel at 300 K rejects 0.7 kW per square meter and one at 800 K rejects 36 kW, so a nuclear ship's designer trades engine efficiency against radiator size on every ship.
- Things freeze. Propellant lines, water and coolant loops need heat, and running out of power often kills a vehicle by cold before anything else.
- Nothing recovers for free: dust stays on panels until something removes it, batteries wear with each cycle, and plutonium decays.

| Decision | Choice | Why |
|---|---|---|
| Temperature model | Lumped network of 12 to 96 nodes per vehicle, 192 for stations, generated from the design | Resolves every limit the player can break. A finite-element model would cost far more and change no decision. |
| Time stepping | Implicit, 1 s, two fixed iterations, no pivoting | Never goes unstable, closes the energy ledger to round-off, and repeats bit for bit |
| Sunlight and planet heating | Closed-form view factor, one small table for reflected light, shadow maps computed once per design | A few thousand operations per vehicle per step |
| Surfaces | Table of solar absorptivity and infrared emissivity with aging | Decides hot or cold more than anything else on a spacecraft |
| Coast and Campaign | One representative orbit, solved to a repeating state, then reused | Gives the hot and cold extremes within about 3 K |
| Power bus | Balance of supply and demand each second, with load priorities | Players see brownouts and load shedding. Electrical transients become events. |
| Solar arrays | Efficiency with temperature, low light, angle, dust and radiation wear | Each of these has decided a real mission |
| Fission | Delayed neutrons, temperature feedback, decay heat, conversion cycle | Lets a reactor follow its load by itself, as KRUSTY did, and makes shutdown a cooling problem |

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
| Convection in atmospheres | F2 | Established | 25% |
| Solar array output | F2 | Established | 5% near Earth, up to 20% near Jupiter |
| Cell-by-cell electrical behavior | left out | | Partial shadow uses one factor |
| Battery voltage and wear | F2 | Tuned shape, measured anchor | 2% in charge, factor of 1.5 in cycle life |
| Fuel cells | F2 | Established | 1% on water and reactants |
| Radioisotope generators | F0 | Measured fit | 1% on Voyager, 7% on Curiosity's rate of decline |
| Reactor transients | F2 | Established, KRUSTY constants | 16% on start-up peak, 40% on small overshoots, 27% on their period |
| Reactor decay heat | F2 | Established | 11% on KRUSTY |
| Neutron transport in shields | F3 tables | | Owned by document 08 |

We picked F2 over an averaged F1 model for temperatures because the player acts on transients: how long a lander survives after its loop fails, or when a tank line freezes. A steady-state F1 model has no answer to "how long".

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
| $T_s$ | background, 2.725 K | K |
| $\sigma$ | Stefan–Boltzmann constant from [constants](reference/constants.md) | W/(m² K⁴) |

**Generating the network.** This runs once when the design is frozen and again after any change in configuration (staging, docking, deployment, damage).

1. Each part contributes nodes from its template.

| Part | Nodes |
|---|---|
| Propellant tank | 4 around the barrel, 2 domes; liquid and gas temperatures belong to 02 |
| Pressurized cabin | 6 shell nodes by direction; the air belongs to 07 |
| Structure ring, truss segment | 4 around, or 1 per 10 m of truss |
| Electronics group, battery, fuel cell, generator, pump | 1 each |
| Solar wing | 1 per wing |
| Radiator panel group | 4 along the flow |
| Engine | 2, chamber and nozzle; 02 keeps the fast hot-gas wall and passes average heat |
| Heat shield | 1 at the bondline per heat-shield zone, up to 16, driven by 04 |
| Propellant line, valve and thruster group | 1 per group that shares a heater |
| Coolant loop | up to 8 fluid nodes |

2. $C_i$ is the sum of $m\,c_p$. Values at 300 K in J/(kg K): aluminum 896, titanium 530, stainless steel 500, nickel alloys 435, copper 385, carbon composite 900, electronics 900, water 4180 (all unconfirmed handbook values). For metals below 300 K multiply by 0.88 at 200 K, 0.55 at 100 K, 0.16 at 50 K and 0.01 at 20 K, interpolated linearly (unconfirmed, shaped on aluminum).
3. $G_{ij}=kA/L$ along structure, with $A$ the cross-section and $L$ the distance between node centers. Conductivity $k$ in W/(m K): aluminum alloy 160, aluminum-lithium 90, titanium 7, stainless steel 15, nickel alloy 11, copper 390, carbon composite 30 along the fibers and 0.8 through them (unconfirmed handbook values). A joint of area $A_j$ adds a conductance $h_jA_j$ in series. Joint conductance per area: bonded or greased 2,000 W/(m² K), bolted metal in vacuum 300, bolted with little pressure 50, and 0.02 W/K for each thermal standoff. These are Tuned within the wide published ranges.
4. $R_{ij}$ between surfaces that see each other comes from 1,024 rays per surface with a fixed seed, traced with reflections. $R_{ij}$ is $\varepsilon_iA_i$ times the fraction of rays from $i$ absorbed at $j$, averaged with the same quantity for $j$ to $i$ so that the two are exactly equal. What is left of $\varepsilon_iA_i$ is $R_{i,s}$, and the fraction of a facet's rays that escape is its open fraction $o$ in M2.
5. While there are more nodes than the budget, merge the adjacent pair whose temperatures differ least in two reference cases (full sun at 1 au, and no sun), lowest index first on ties. Never merge nodes with different limits from section 7, or a loop node with a solid node. Merged nodes add their capacities and links and start at the capacity-weighted mean temperature.

Budgets: 96 nodes for a vehicle in Live with the player's attention, 192 for a station or large ship, 12 for a background vehicle. A typical upper stage or lander needs about 40.

**Solving.** Backward Euler with step $\Delta t$ = 1 s and exactly two Newton iterations. With $T^\ast$ the previous iterate, each row is

$$\Big[\tfrac{C_i}{\Delta t}+\sum_jG_{ij}+4\sigma T_i^{\ast3}\big(\sum_jR_{ij}+R_{i,s}\big)\Big]T_i-\sum_j\big(G_{ij}+4\sigma R_{ij}T_j^{\ast3}\big)T_j=\tfrac{C_i}{\Delta t}T_i^{old}+Q_i+3\sigma T_i^{\ast4}\big(\sum_jR_{ij}+R_{i,s}\big)-3\sigma\sum_jR_{ij}T_j^{\ast4}+\sigma R_{i,s}T_s^4$$

In every column the diagonal is larger than the sum of the other entries. Plain Gaussian elimination in fixed order is therefore stable without pivoting. Temperatures are clamped at 2.725 K, and a clamp is logged as an error. Heat flows sent to other owners and to the ledger are computed from this same linear form, so energy closes to round-off. If any node changes by more than 2% of its temperature in the step, the step is redone as four equal substeps. A thin 1,300 K panel shut off suddenly is then followed within 2.5 K.

Nodes too light to matter ($C_i$ below 5 J/K) get $C_i=0$ and are solved as steady.

**Phase change.** A node holding something that can freeze or melt carries a melted fraction $x$. After the solve, if the temperature crossed the melting point $T_m$, set $T_i=T_m$ and move the excess $C_i(T_i-T_m)$ into $x$ through the latent heat. The same rule covers wax heat stores and frozen coolant. A loop with any fluid node below $x=0.5$ has no flow.

State: 1 value per node, plus 1 per node with phase change. Longest step 1 s.

### THP-M2 Sunlight, reflected light and planet infrared

*F2, Established.* Sunlight at distance $r$ is $S=S_0(1\,\mathrm{au}/r)^2$. This holds all the way in to the Sun for a surface facing it.

| Place | Distance, au | Sunlight, W/m² |
|---|---|---|
| Mercury, closest / mean / farthest | 0.3075 / 0.3871 / 0.4667 | 14,394 / 9,083 / 6,249 |
| Venus | 0.7233 | 2,601 |
| Mars, mean | 1.5237 | 586 |
| Jupiter | 5.204 | 50.2 |
| Saturn | 9.583 | 14.8 |
| Uranus | 19.19 | 3.70 |
| Neptune | 30.07 | 1.51 |
| 150 au | 150 | 0.060 |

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

**On the ground.** The surface fills the lower half of the view: $F=(1+\cos\lambda)/2$ with $\lambda$ from straight down, $g=\cos\xi$, and $q_{IR}=\varepsilon_g\sigma T_g^4$ from M8.

### THP-M3 Surfaces and aging

*F1, Established values, Tuned aging.* The equilibrium temperature of a flat sunlit plate insulated behind is $(\alpha S/\varepsilon\sigma)^{1/4}$, so the ratio $\alpha/\varepsilon$ decides whether a surface runs hot or cold.

| Surface | α new | α aged | ε | Use |
|---|---|---|---|---|
| Quartz mirror tile | 0.08 | 0.20 | 0.80 | Best radiator |
| Silvered Teflon | 0.08 | 0.25 | 0.78 | Radiator |
| Zinc-oxide white paint | 0.17 | 0.25 | 0.91 | Radiator, station |
| Aluminized Kapton, film outside | 0.39 | 0.55 | 0.63 | Outer blanket layer |
| Beta cloth | 0.40 | 0.45 | 0.86 | Impact blankets |
| Black paint | 0.95 | 0.92 | 0.87 | Internal walls, star trackers |
| Polished aluminum | 0.15 | 0.20 | 0.05 | Low-loss surfaces; hot in sun |
| Gold film | 0.25 | 0.25 | 0.04 | Local shields |
| Bare stainless steel | 0.45 | 0.50 | 0.15 | Uninsulated stages |
| Bare carbon composite | 0.92 | 0.92 | 0.85 | Interstages |
| Orange tank foam | 0.70 | 0.85 | 0.80 | Cryogenic tanks |
| Solar cell under glass | 0.92 | 0.92 | 0.85 | Subtract electric output |

These are typical handbook values and all are unconfirmed in this pass; THP-Q7 is the check that is still owed. Aging follows $\alpha(h)=\alpha_{new}+(\alpha_{aged}-\alpha_{new})(1-e^{-h/h_0})$ with $h$ in hours of full sun at 1 au equivalent and $h_0$ = 15,000 h (Tuned). Dust or soot covering a fraction $d$ of the surface gives $\alpha=(1-d)\alpha+0.9\,d$ and $\varepsilon=(1-d)\varepsilon+0.93\,d$. Rocket plume deposits from 09 use the same rule.

### THP-M4 Insulation

*F1, Established.* Three cases, chosen by the design.

**Spacecraft blankets** enter as $R=\varepsilon^\ast A$ between skin and structure, with effective emittance $\varepsilon^\ast$ = 0.03 for a normal blanket with cutouts, 0.015 for a large clean one and 0.005 for the best (Tuned, ordinary design practice).

**Cryogenic tank blankets** use the modified Lockheed equation, in W/m²:

$$q=s\left[\frac{8.95\times10^{-8}\,\bar N^{2.56}\,T_m(T_h-T_c)}{N+1}+\frac{5.39\times10^{-10}\,\varepsilon_f}{N}\big(T_h^{4.67}-T_c^{4.67}\big)\right]$$

$N$ is the number of layers, $\bar N$ layers per centimeter (15 by default, valid 10 to 30), $T_h$, $T_c$ and $T_m$ the hot, cold and mean temperatures in K, $\varepsilon_f$ = 0.031 the film emissivity, and $s$ = 2 a penalty for seams, supports and pipes (Tuned). The coefficients are the commonly quoted ones (unconfirmed). It is valid from 4 to 330 K and below 0.01 Pa. With 60 layers between 290 K and liquid hydrogen it gives 0.15 W/m² before the penalty. Tank supports and lines are added separately as conductances.

**In gas** above 1 Pa, layers stop working and the blanket becomes a gas gap (between 0.01 and 1 Pa, interpolate the logarithm of $q$ against the logarithm of pressure): $q=k_{gas}(T_h-T_c)/d$ with thickness $d$ and conductivity from M9. On Mars a 5 cm gap leaks 0.2 W/(m² K). Foam uses $k$ = 0.02 W/(m K) (unconfirmed).

**Sunshields** made of $n$ separate sheets are $n$ zero-mass nodes, each pair linked by $R=A\,\varepsilon/(2-\varepsilon)$ and the open edges linked to space. A stack of five low-emissivity sheets between a 383 K front and cold space puts the last sheet at 222 K for any small emissivity. NASA quotes 221 K as the maximum on the last layer of Webb's sunshield [21]. The 36 K elsewhere on that layer comes from the widening gaps at the edges, so game sunshields need their edge openings modeled.

### THP-M5 Loops, heat pipes, evaporators and heaters

*F2, Established.* A pumped loop is a chain of up to 8 fluid nodes in the M1 matrix. Flow from node $k-1$ to node $k$ adds the one-way term $\dot m c_p(T_{k-1}-T_k)$, which keeps the matrix column-dominant. Fluid node $k$ holds the temperature at the outlet of segment $k$. A cold plate or radiator segment links its wall to that node by

$$G=\dot m c_p\left(e^{\,UA/\dot m c_p}-1\right),\qquad UA/\dot mc_p\le10$$

with $\dot m$ mass flow in kg/s, $c_p$ specific heat and $UA$ the wall conductance in W/K. This is exact when the wall has one temperature. Four segments put a radiator's outlet within 2 K of the continuous solution even when the fluid cools by 75 K. A bypass valve holds the supply temperature: the fraction of flow sent around the radiator moves toward $(T_{set}-T_{out})/(T_{ret}-T_{out})$, clamped to 0 to 1, with a 10 s lag. Pump power is $\Delta p\,\dot m/(\rho\eta)$ with $\Delta p$ = 300 kPa and $\eta$ = 0.35 by default (Tuned).

| Fluid | Usable range, K | $c_p$, J/(kg K) | Density $\rho$, kg/m³ | Freezes, K | Use |
|---|---|---|---|---|---|
| Water | 275 to 370 | 4,180 | 1,000 | 273 | Inside cabins |
| Water and propylene glycol, half each | 245 to 380 | 3,500 | 1,040 | 240 | Crew vehicles |
| Ammonia | 200 to 330 | 4,600 | 640 | 195 | Outside loops |
| Sodium-potassium alloy | 270 to 1,000 | 900 | 800 | 261 | Reactor loops |
| Lithium | 460 to 1,500 | 4,200 | 490 | 454 | Hot reactors |

(Fluid values unconfirmed.) The space station's outside loops are the reference design: 35 kW each, 1.03 kg/s of ammonia, a supply held at 2.8 °C, three radiators of eight panels per loop, and a radiator outlet no colder than −40 °C [3]. At 35 kW that flow warms by only 7.4 K.

**Heat pipes** are a conductance with a ceiling. Default limits as heat times distance: ammonia-aluminum 150 W m per pipe at 200 to 340 K; water-copper 100 at 300 to 500 K; sodium 3,000 at 800 to 1,200 K; lithium 10,000 at 1,200 to 1,700 K (all Tuned). Above the ceiling the pipe dries out, its conductance falls to 1% and it recovers only after the load drops below half. Under gravity or thrust, a pipe with its hot end up loses its capacity in proportion to height, reaching zero at 0.02 m of rise for axial grooves and 0.3 m for sintered wicks per g₀ (Tuned).

**Evaporators** cool when radiators are stowed, during ascent, entry and landing. Heat removed is $\dot m L$, with $L$ = 2.45 MJ/kg for water below 600 Pa ambient and 1.26 MJ/kg for ammonia at any altitude (unconfirmed). One kilowatt costs 1.5 kg of water an hour.

**Heaters** switch on below the lower setpoint and off above the upper one (defaults 5 K apart). In Coast they supply whatever power holds the lower setpoint, up to their rating.

### THP-M6 Radiators, and why big ships look the way they do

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

**The constraint.** For a power plant with hot side $T_h$, cold side $T_c$ and efficiency $\eta$, the area per watt of electricity goes as $(1/\eta-1)/T_c^4$. For an ideal cycle the smallest radiator comes at $T_c=\tfrac34T_h$. With real cycles the best point is a little higher. A lower cold side buys efficiency and pays for it in area.

| 1 MW electric plant, cycle at 55% of ideal | Efficiency | Heat to reject | Panel area, one side |
|---|---|---|---|
| 1,150 K to 500 K | 31% | 2.2 MW | 409 m² |
| 1,500 K to 800 K | 26% | 2.9 MW | 81 m² |
| 1,500 K to 1,100 K | 15% | 5.8 MW | 46 m² |

| Radiator type | Temperature, K | Mass, kg per m² of panel | Status |
|---|---|---|---|
| Body-mounted, honeycomb with heat pipes | 200 to 330 | 6 | Flown |
| Deployed, pumped ammonia | 220 to 320 | 10 | Flown |
| Titanium-water heat pipes | 370 to 550 | 7 | Ground-tested |
| Carbon composite with liquid-metal heat pipes | 700 to 1,100 | 5 | Studied |
| Refractory metal, lithium heat pipes | 1,100 to 1,500 | 12 | Studied |
| Liquid droplet sheet | 300 to 1,000 | 1.5 | **Studied** |

The masses are Tuned to keep relative sizes sensible, and the type table needs a sourced pass (THP-Q7).

**Liquid droplet radiator (Studied).** Droplets fly from a generator to a collector and radiate on the way. We treat the sheet as a panel with $\varepsilon$ = 0.6 and the low mass above. It loses fluid by evaporation at a rate set by the fluid's vapor pressure at the hot end, and it stops working when sideways acceleration exceeds $2w/t_f^2$, where $w$ is the collector's half-width margin and $t_f$ the flight time. It has never flown at useful size, and the game shows that.

### THP-M7 Cryogenic tanks and coolers

*F2, Established.* This document computes the heat that reaches each tank wall. Document 02 decides what the propellant does with it. A cooler moves heat $Q_c$ from $T_c$ to a rejection temperature $T_{rej}$ and needs

$$P=\frac{Q_c}{f_C}\left(\frac{T_{rej}}{T_c}-1\right)$$

with $f_C$ the fraction of the ideal (Carnot) limit: 0.10 at 20 K and 0.15 at 90 K for coolers above 10 W, and a third of that below 1 W (Tuned). $Q_c+P$ goes to a loop. A 5 m hydrogen sphere with 60 layers takes in 24 W, boils off 4.6 kg a day, and needs 3.3 kW of electricity at 20 K to boil off nothing. Coolers at 80 to 100 K of a few watts have flown; 20 K coolers of 20 W are Ground-tested (unconfirmed).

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

The surface has no thickness: $(1-A)S\cos\theta+k\,\partial T/\partial z=\varepsilon\sigma T^4$, solved with the layers by three fixed Newton iterations. Steps can be as long as 6 hours, so one column costs almost nothing. The equator runs from 385 K at noon to 93 K before dawn.

**Permanent shadow.** The Sun term is replaced by light and heat from crater walls, a site constant from 0 to 5 W/m². With no such input, the ground at 0.018 W/m² from below settles at 24 K.

**Mars** uses constant properties (density times specific heat 1.2 MJ/(m³ K), conductivity 0.05 W/(m K), albedo 0.25, emissivity 0.95; Tuned to a thermal inertia near 245), plus sky infrared of $0.2+0.12\tau$ times $\sigma T_{air}^4$, capped at 0.9, and M9 convection with the air. Other worlds use the lunar form with their own albedo.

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

The Sun is not a point there. Its disk has half-angle $\beta=\arcsin(R_\odot/r)$, 5.8° at 9.86 solar radii, so full shadow behind a shield of radius $R_s$ is a cone of length $R_s/\tan\beta$: 11 m for Parker's 2.3 m disk. Any facet outside the cone gets $S$ times the visible fraction of the disk, taken as linear across the penumbra. An attitude error tilts the cone, which is what makes pointing a survival matter. Solar arrays are tilted and pulled back so that $\cos\theta$ and the penumbra limit their heat, and they need a pumped water loop from M5.

### THP-M11 Power bus

*F2, Established; load shedding rules Tuned.* A vehicle has up to 8 buses. Each second, for each bus:

1. Add the power available from solar, radioisotope and reactor sources, after their converters (efficiency 0.95 by default, or 0.92 where a voltage step is large).
2. Add the demand of all loads that are switched on. Electronics draw constant power. Resistive heaters scale with voltage squared.
3. Fuel cells, then batteries, cover a shortfall within their limits (M13, M14). A surplus charges batteries within their limits; what is left is not generated by solar arrays (they shift off their best point and run hotter), and is dumped to a shunt radiator for generators and reactors.
4. If demand still exceeds supply, switch off loads from the lowest priority upward until it fits. A shed load returns when the margin has exceeded 110% of its demand for 30 s, highest priority first.
5. Buses joined by a tie share what is left after step 3, up to the tie's rating, before anything is shed.
6. If priority 0 loads cannot be met, the bus is in undervoltage. It is reported to 10 at once, and the unpowered equipment stops.

| Priority | Loads |
|---|---|
| 0 | Flight computer, crew air, bus control |
| 1 | Attitude control, survival heaters, command receiver |
| 2 | Coolant pumps, main transmitter |
| 3 | Crew systems, propellant heaters |
| 4 | Cryogenic coolers, electric propulsion |
| 5 | Science, factories |
| 6 | Comfort, optional |

Players and scripts can change priorities. Ties go to the lower load number.

Wiring loss is $P_{loss}=(P/V)^2R$. The copper needed for a given loss falls as voltage squared: carrying 1 MW over 100 m at 2% loss takes 21 t at 120 V, 4.2 t at 270 V and 0.31 t at 1,000 V. High voltage in low Earth orbit brings arcing to the surrounding plasma, a hazard from 08. Bus voltage choices are 28, 120, 270 and 1,000 V.

Short circuits, tripped breakers and lost buses are events from 10 that change which sources and loads are connected. We leave out fault currents.

### THP-M12 Solar arrays

*F2, Established. Flown.*

$$P=A_c\,\eta_{298}\,G\,f_T\,f_I\,f_L\,f_{rad}\,f_{sys},\qquad G=S(1-e)\,\tau_d\cos^{+}\theta\,(1-d)\,(1-\min(1,2s))$$

| Factor | Formula | Notes |
|---|---|---|
| $\tau_d$ | atmospheric transmission | 1 in space; M12 dust below for Mars |
| $d$ | power lost to dust, 0 to 1 | state, below |
| $s$ | shaded fraction of the wing | counts double because shaded cells block their string (Tuned) |
| $f_T$ | $1+\beta_T(T-298)$, $T$ not below 120 K | $T$ from the wing node |
| $f_I$ | $1+\dfrac{m\,k_BT/e}{V_{oc}+V'(T-298)}\ln(G/S_0)$ | voltage falls with light |
| $f_L$ | $1-k_L\ln(0.25S_0/G)$ for $G<0.25S_0$, else 1 | low-intensity, low-temperature loss |
| $f_{rad}$ | $1-0.205\log_{10}(1+\Phi/2.6\times10^{14})$ | $\Phi$ from 08: 1 MeV electrons per cm² under the cover glass |
| $f_{sys}$ | 0.92 | wiring and mismatch (Tuned) |

$A_c$ is cell area in m², $\eta_{298}$ efficiency at 298 K and full sunlight, and $G$ the light reaching the cells in W/m². $\beta_T$ is the temperature coefficient of power, $m$ the summed diode factor of the junctions, $V_{oc}$ the cell's open-circuit voltage at 298 K and $V'$ its change per kelvin. $\cos^+\theta$ is the cosine of incidence, zero beyond 85°. The wing temperature follows from M1 with electric output subtracted from absorbed light; open space at 1 au gives about 310 K.

| Cell | $\eta_{298}$ | $\beta_T$, 1/K | $m$ | $V_{oc}$, V | $V'$, V/K | $k_L$ | Status |
|---|---|---|---|---|---|---|---|
| Silicon, 1990s | 0.142 | −0.0045 | 1 | 0.61 | −0.0021 | 0.09 | Flown |
| Silicon, modern | 0.168 | −0.0045 | 1 | 0.61 | −0.0021 | 0.09 | Flown |
| Triple junction | 0.295 | −0.0022 | 3 | 2.70 | −0.0062 | 0.09 | Flown |
| Four junction or low-light design | 0.32 | −0.0022 | 3 | 3.4 | −0.0075 | 0.05 | Flown in small use |
| Advanced thin multijunction | 0.36 | −0.0022 | 3 | 4.0 | −0.009 | 0.05 | Studied |

Efficiencies in rows 2 to 4 are from NASA's small-spacecraft survey [23]. The radiation formula is a fit to three points for triple-junction cells (84% left at 1.3 × 10¹⁵, 76% at 3.6 × 10¹⁵, 67% at 9 × 10¹⁵) [16], and matches them within 1.2 percentage points. $k_L$ = 0.09 is a fit to Juno (14 kW at Earth, 500 W near Jupiter [15]) and so includes that mission's radiation wear; $k_L$ = 0.05 is a fit to a JPL design for a low-light array (138 kW at 1 au, 6.7 kW at 5 au [17]). Cover glass is 100 µm by default and 500 µm as an option for Jupiter. The back of the wing is shielded by 0.15 g/cm² on a rigid panel and 0.02 g/cm² on a membrane (Tuned). Without the low-light term the formula gives 614 W for Juno, 23% too high. Temperature and voltage coefficients are typical data-sheet values (unconfirmed).

**Mars dust.** Transmission $\tau_d$ to a horizontal panel, direct plus scattered light, uses the delta-Eddington two-stream solution with the Sun's elevation from 01 and optical depth $\tau$ from 04. Dust scatters 92% of the light it intercepts, with asymmetry 0.70, over ground that reflects 20% (all unconfirmed). The result is this table. Interpolate linearly in the cosine of the zenith angle and in $\tau$; $\tau$ = 0 gives 1.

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

Dust also settles: $\dot d=0.0028\,(1-d/0.7)$ per sol at $\tau$ = 0.5, in proportion to $\tau$ (the 0.28% per sol Mars Pathfinder rate, unconfirmed). Wind gusts from 04 above 20 m/s remove half of it (Tuned), as cleaning events did for the rovers. On the Moon only landings and wheels move dust (09).

### THP-M13 Batteries

*F2; shape Tuned, capacity and life anchored to flight designs. Flown.* A pack has an open-circuit voltage $V_{oc}$ and a resistance $R_b$. For power $P$ (positive out):

$$I=\frac{V_{oc}-\sqrt{V_{oc}^2-4R_bP}}{2R_b},\qquad \frac{dq}{dt}=-\frac{I}{Q_{cap}}\;(\times0.99\text{ when charging}),\qquad P_{max}=\frac{V_{oc}^2}{4R_b}$$

$q$ is state of charge from 0 to 1, $Q_{cap}$ capacity in A s, and $I^2R_b$ goes to the battery's node. Lithium-ion cell voltage at $q$ = 0, 0.1, 0.25, 0.5, 0.75, 0.9, 1 is 3.00, 3.45, 3.58, 3.72, 3.92, 4.06, 4.18 V (Tuned). Resistance is $R_{298}\exp[3000(1/T-1/298)]$ with $R_{298}Q_{cap}$ such that a one-hour discharge loses 4% (Tuned).

| Battery | Energy per kg of pack, Wh | Discharge limit | Charge limit | Allowed temperature, K | Status |
|---|---|---|---|---|---|
| Nickel-hydrogen | 45 | 1 C | 0.5 C | 263 to 303 | Flown |
| Lithium-ion, long life (station) | 77 | 1 C | 0.4 C | 273 to 308, charging above 273 | Flown |
| Lithium-ion, high energy | 160 | 1 C | 0.5 C | 263 to 318 | Flown |
| Lithium-ion, high power | 110 | 10 C | 2 C | 263 to 323 | Flown |
| Silver-zinc, one use | 130 | 2 C | none | 283 to 318 | Flown |
| Solid-state lithium | 350 | 2 C | 1 C | 253 to 353 | Studied |

(1 C empties the pack in an hour. The station value is its 15 kWh unit at no more than 430 lb (195 kg) [4]; the others are Tuned from cell figures of 140 to 260 Wh/kg [4][23].)

**Wear.** Each cycle of depth $D$ removes $0.2/N(D)$ of capacity, where $N=1000\,D^{-2.54}$ cycles take the pack to 80%. The curve passes through 60,000 cycles at 20% depth, the station's ten-year design target [2][4] at the top of the depth range computed below, and 1,000 at full depth (unconfirmed). For nickel-hydrogen use 2,640 in place of 1,000, which gives the 38,000 cycles at 35% depth quoted for the station's first batteries [2]. Calendar loss is 2% a year at 293 K and full charge, doubling every 12 K, halved at half charge (Tuned). Cycles are counted at each turning point of $q$.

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

The first exponent is plutonium-238 with its 87.7-year half-life; the second is aging of the thermocouples, with $t$ in years. $f_{cold}=1-0.0008\,(T_{cold}-T_{ref})$ (Tuned).

| Generator | $P_0$, W | $Q_0$, W | Mass, kg | $b$ | $n$ | Status |
|---|---|---|---|---|---|---|
| Voyager type (silicon-germanium) | 157 | 2,400 | 37.7 | 0.0317 | 0.63 | Flown |
| Pioneer type (telluride, 1972) | 40 | 650 | 14 | 0.0805 | 0.63 | Flown |
| Curiosity type (telluride), on Mars | 114 at landing | 2,000 when new | 45 | 0.0401 | 1 | Flown |
| Curiosity type, in deep space | 110 | 2,000 | 45 | 0.0301 | 1 | Flown |
| Improved telluride | 135 | 2,000 | 45 | 0.022 | 1 | Studied |
| Stirling converter | 140 | 500 | 32 | 0 | 1 | Ground-tested |
| Americium-241 (433-year half-life) | 50 | 1,000 | 60 | 0.02 | 1 | Ground-tested |

The Voyager constants are fitted to two points for Voyager 1, 470 W at launch [9] with 439.87 W in 1979 [8], and 267.9 W on 7 October 2011 [9]. The telluride values are the 4.8% and 3.8% total yearly losses used in NASA planning [13], minus decay. NASA's fact sheet is more hopeful, with 72 W after 17 years [14] where these give 49 to 58 W. The Pioneer row comes from the [escape probe mission](missions/escape-probe.md), which kept Voyager's exponent, fitted $b$ to one late point, and still found the loss in 1987 7% too slow. The aging law is therefore a fit per generator type and should not be trusted for a new type. Masses and powers of the Voyager and Curiosity rows are from [10], [11] and [14]; Pioneer's heat and mass and the last three rows are unconfirmed. For americium replace 126.5 years by 625. Heat is produced whether or not anyone wants it, including on the pad and inside a fairing.

### THP-M16 Fission reactors

*F2, Established, with constants from KRUSTY (Measured).* Reactor power $P_f$ comes from delayed neutrons in six groups with the prompt response treated as instant. Reactivity $\rho$ is in dollars, where one dollar is the point at which a reactor no longer needs delayed neutrons:

$$P_f=\frac{\sum_i\lambda_ic_i}{1-\rho},\quad \frac{dc_i}{dt}=a_iP_f-\lambda_ic_i,\quad \rho=\rho_{drum}-\alpha_T(T_f-T_{ref})$$

$$C_f\frac{dT_f}{dt}=P_f+P_d-U(T_f-T_2),\qquad C_2\frac{dT_2}{dt}=U(T_f-T_2)-Q_{load}$$

| Group | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| $\lambda_i$, 1/s | 0.0127 | 0.0317 | 0.115 | 0.311 | 1.40 | 3.87 |
| $a_i$ | 0.038 | 0.213 | 0.188 | 0.407 | 0.128 | 0.026 |

(Standard uranium-235 fast-fission values, unconfirmed.) $T_f$ is fuel temperature, $T_2$ the heat pipes and hot end, $C_f$ and $C_2$ their heat capacities, $U$ the conductance between them. $Q_{load}$ is the heat the converters and any bypass take, equal to electric demand divided by the cycle efficiency below, limited to 120% of rating and to zero while $T_2$ is below 60% of its rated value. For the KRUSTY class $\alpha_T$ = 0.0018 dollars/K averaged from cold and 0.0020 near 1,073 K, $C_f$ = 6.0 kJ/K, $C_2$ = 9 kJ/K [6], and $U$ = 32 W/K, fitted to one transient. Scale $C$ and $U$ with rated power for other designs. Solve implicitly with three fixed passes per 1 s step.

A useful result follows. At steady state $\rho$ must be zero, so the fuel returns to $T_{ref}$ at any power, and **the reactor makes whatever the load removes.** The control drums set temperature, not power: moving them by $\rho_{drum}$ shifts the settled temperature to $T_{ref}+\rho_{drum}/\alpha_T$. The model is valid for $\rho$ below 0.8; reaching 0.9 is reported to 10 as a prompt excursion.

**Decay heat.** Ten groups, each a state $D_k$ with $dD_k/dt=\gamma_kP_f-\mu_kD_k$ and $P_d=\sum\mu_kD_k$, where the fission power above excludes $P_d$:

| $\mu_k$, 1/s | 1 | 10⁻¹ | 10⁻² | 10⁻³ | 10⁻⁴ | 10⁻⁵ | 10⁻⁶ | 10⁻⁷ | 10⁻⁸ | 10⁻⁹ |
|---|---|---|---|---|---|---|---|---|---|---|
| $\gamma_k$, % | 1.39 | 1.87 | 1.22 | 0.79 | 0.49 | 0.32 | 0.19 | 0.14 | 0.05 | 0.16 |

These fit the Way–Wigner form within 5.5% from 0.1 s to 10 years: for a run of length $t_r$ followed by a wait $t_w$, both in seconds, decay heat is $0.0622\,[(t_w+0.74)^{-0.2}-(t_w+t_r+0.74)^{-0.2}]$ of fission power (coefficient unconfirmed; the 0.74 s offset is ours and sets the total to 6.6%). Document 02 uses the same form for nuclear rockets, without the offset, from 1 s on. After a year at power, a reactor still makes 3.7% of full power 10 s after shutdown, 1.0% after an hour and 0.45% after a day. A megawatt-thermal reactor that loses its cooling therefore still has 10 kW to lose an hour later.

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

**Shadow shield.** Only a cone behind the shield is protected. With reactor radius $r_c$, payload radius $R_p$ at distance $L_p$, the half-angle is $\arctan[(R_p+r_c)/L_p]$. A shield starting $x_0$ from the core with thickness $t_s$ has radii $r_1=r_c+x_0\tan\psi$ and $r_2=r_c+(x_0+t_s)\tan\psi$, volume $\tfrac{\pi t_s}{3}(r_1^2+r_1r_2+r_2^2)$. Widening an 8° cone to 16° grows a 0.48 m³ shield to 0.83 m³. Long booms save shield mass, and radiators must stay inside the cone, so they taper toward the reactor. For dose we give 08 the fission rate (3.12 × 10¹⁰ per second per watt), layer thicknesses, and the cone.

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

A reactor plant's mass is built from parts, not from this table: core and drums 300 kg + 0.25 kg/kW thermal; shield volume times 1,500 kg/m³ for lithium hydride plus a tungsten layer; conversion 5 kg/kW electric; power electronics 3 kg/kW electric; radiator area times the M6 mass (Tuned, Studied technology). A 1 MW electric plant with a 1,150 K to 500 K cycle comes to 12.7 t, or 79 W/kg. Conversion and electronics are 63% of that, so better radiators alone do not fix it.

## 4. Time warp

| Regime | Heat | Power |
|---|---|---|
| Live, Fast | M1 at 1 s | M11 at 1 s |
| Coast, closed orbit | Repeating orbit solution, steps of 120 s with heating averaged inside each step | Charge integrated exactly between eclipse edges |
| Coast, cruise or landed | M1 with steps of up to 1 hour, or 1/50 of the local day if shorter | Same |
| Campaign | Stored hot and cold extremes; slow nodes integrated on mean heat flow | Energy ledger; deepest discharge checked per orbit |

**Closed orbits.** For the current attitude mode, power mode and Sun angle, run M1 around one orbit until start and end agree within 0.1 K (at most 30 orbits, always counted the same way). Store each node's hottest, coldest and mean temperature, heater energy, and radiator and tank heat. Recompute when the Sun's angle to the orbit plane moves 2°, on any change of mode or load, and at least every 10 days. In a 10-node test vehicle in low orbit, 120 s steps reproduced the 5 s extremes within 3.1 K and the means within 0.8 K, although the array itself swings 126 K. That is inside the 5 K tolerance of the foundations; 300 s steps are not (up to 11 K).

**Slow nodes.** Any node whose heat capacity divided by its total conductance exceeds one orbit (tanks, soil, shielding) keeps its own history. It is stepped with the orbit-mean heat flow, so a slow warm-up over weeks is not lost.

**Hand-offs.** Entering Coast, stored heat $\sum C_iT_i$ is recorded. Fast nodes jump to the repeating solution; the difference in stored heat is added to the slowest connected node, so total energy is conserved. Leaving Coast, fast nodes start from the repeating solution at the actual orbit phase. State of charge, reactants, dust, wear and melted fractions carry over unchanged. Reactor delayed-neutron groups restart at equilibrium for the current power; decay-heat groups are integrated exactly in every regime.

**Delegated flights** run the Live models unchanged as a separate job.

**Events solved for, not sampled:** eclipse edges, sunrise and sunset, battery empty or below reserve, load shed, a node reaching a limit or a freezing point, reactants at reserve, generator power dropping below demand, start of a dust storm.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Sun direction, flux, eclipse fraction, $H$ and nadir direction, air state, wind, dust optical depth, site ground temperature | Ground temperature to ENV for 04, 07, 09 |
| HEAT | From 02: engine and nozzle heating of nodes, soak-back after shutdown. From 04: aerodynamic heating of outer nodes, and heat reaching the heat-shield bondline. From 07: cabin heat and moisture. From 09: plume and dust. | Wall heat to each tank (02), cabin shell heat (07), loop heat rejected |
| FLUID | Tank and cabin temperatures; reactant pressures | Reactant and evaporant use (02), fuel-cell water (07) |
| POWER | Demand per load from every owner | Supply, state of charge, shed list, bus voltage |
| DOSE | $\Phi$ for solar cells, dose to electronics | Reactor fission rate, shield geometry (08) |
| LOAD | Panel accelerations for the droplet radiator | Structural temperatures (03) |
| HEALTH | Faults: pump, valve, heater stuck, cell string, loop leak, stuck joint | Limit exceedance and use counters (10) |
| COMMAND | Switch states, setpoints, radiator and array angles, drum position | |

Heat-shield soak-back: after entry, 04 keeps solving the in-depth profile and passes the bondline flux until the largest temperature difference through the thickness is below 20 K. Then each zone becomes one node holding the same energy.

These packets carry the truth. Crew, scripts and controllers read temperatures, voltages and state of charge through sensors, with the errors defined in 05 and 10, and predicted values and bands come from [document 15](15-prediction-and-explanation.md).

## 6. Cost

| Object | Values of state | Operations per step | Longest step |
|---|---|---|---|
| Focused vehicle, 96 nodes | 96 + 8 melted fractions + 20 loop and bus | 1.3 million (M1), 30,000 (M2), 5,000 (power) | 1 s |
| Typical vehicle, 40 nodes | about 60 | 0.11 million + 15,000 | 1 s |
| Station or large ship, 192 nodes | about 260 | 9.9 million | 1 s |
| Background vehicle, 12 nodes | about 20 | 5,500 + 2,000 in Live; one orbit solution of at most 11 million operations every few days in Coast | 1 s, 120 s |
| Reactor | 6 + 10 + 2 + 1 | 500 | 1 s |
| Ground site | 11 | 1,500 | 6 h (Moon), 15 min (Mars) |

Four focused vehicles cost about 6 million operations per second of simulation, so temperature is not a budget problem. A shadow map is 256 bytes per facet, about 50 KB for a 96-node vehicle, and identical vehicles share it. The Coast figure is 47 steps of 120 s around an orbit, repeated 30 times. Transcendental functions used: exp, ln, arcsine, arccosine, cosine and powers with fixed fractional exponents; all come from the shared portable library.

## 7. Limits handed to failures (document 10)

| Quantity | Limit | What follows |
|---|---|---|
| Node temperature, electronics | 253 to 323 K working, 233 to 343 K survival | Wear above working range, failure outside survival |
| Battery temperature | M13 table; 343 K | Loss of life; thermal runaway at 403 K and above (Tuned) |
| Battery charge below 273 K | Any | Permanent capacity loss |
| Battery state of charge | 0 | Bus undervoltage |
| Bus supply minus priority 0 demand | Below 0 | Bus loss |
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

All cases in this table are checked by [check_06_thermal_power.py](checks/check_06_thermal_power.py). Counting sub-cases, 17 of 24 pass. Limits are the foundations' defaults: 5% for performance, 10% for temperatures (10 K or tighter here), and 5 K for time warp and for lumping a radiator into segments. The misses are the reactor's transients, the Martian dust storm, and Curiosity's rate of decline.

| Case | Test | Computed | Published | Error | Result |
|---|---|---|---|---|---|
| THP-V1 | Radiating plate cooling for 1 h, exact solution | 236.74 K | 236.73 K | 0.01 K (limit 0.1) | PASS |
| THP-V2 | Energy ledger of a random 24-node network over 1 h | 4 × 10⁻¹² | 0 | limit 10⁻⁹ | PASS |
| THP-V3 | View factor against numerical integration, 18 cases | 5 × 10⁻⁴ worst | 0 | limit 10⁻³ | PASS |
| THP-V4 | Radiator outlet with 4 segments against the continuous solution, two cases | 327.1; 331.7 K | 325.1; 331.1 K | +2.0; +0.6 K (limit 5) | PASS |
| THP-V5 | Best $T_c/T_h$ for an ideal cycle | 0.750 | 0.750 | | PASS |
| THP-V6 | Lunar equator at noon, midnight, dawn [7] | 385, 100, 93 K | 385, 101, 95 K | under 2 K (limit 10) | PASS |
| THP-V7 | Webb sunshield, warmest part of layer 5 [21] | 222 K | 221 K | +1 K (limit 10) | PASS |
| THP-V8 | New station solar wing [1] | 32.3 kW | 31 kW | +4.2% (limit 5) | PASS |
| THP-V10 | Opportunity in the 2018 storm, optical depth 10.8 [18] | 39 Wh | 22 Wh | +79% (limit 5) | **MISS** |
| THP-V11 | Apollo 14 fuel cells, 435 kWh: water; hydrogen [19] | 344.5; 38.6 lb | 342.3; 38.26 lb | +0.7; +0.8% (limit 5) | PASS |
| THP-V12a | Voyager 2 power in October 2011 [9] | 267.8 W | 269.2 W | −0.5% (limit 5) | PASS |
| THP-V12b | Curiosity power lost in 80 sols, 2018 [12] | 0.93 W | about 1 W | −7% (limit 5) | **MISS** |
| THP-V13a | KRUSTY period after 0.15 dollars [6] | 55 s | about 50 s | +10% (limit 5) | **MISS** |
| THP-V13b | KRUSTY first power peak [6] | 3.1 kW | 3.7 kW | −16% (limit 5) | **MISS** |
| THP-V13c | KRUSTY fuel overshoot after cooling loss [6] | 9.4 K | 16 K | −41% (limit 10%) | **MISS** |
| THP-V13d | KRUSTY settled power | 1.35 kW | 1.35 kW | 0 | PASS |
| THP-V13e | KRUSTY oscillation period [6] | 26.6 min | 21 min | +27% (limit 5) | **MISS** |
| THP-V14 | KRUSTY decay heat at shutdown [6] | 88 W | 80 W | +11% (limit 5) | **MISS** |
| THP-V15 | Coast steps of 120 s against 5 s, hot and cold extremes, two Sun angles | 3.1; 3.0 K off | 0 | (limit 5) | PASS |

**What the passes prove.** Not all of them are independent.

- V6 uses soil properties that were fitted to the same satellite's night data. It tests our solver and coarse grid, not the soil model.
- V7 takes the published front temperature as input.
- V8 is a consistency check. Cell efficiency, cell temperature and the 0.92 wiring factor are unconfirmed and were chosen with the 31 kW figure in view.
- V12a uses constants fitted to Voyager 1, a sister ship with the same generators.
- In V13, $U$ was fitted to the lowest power in the same transient, which is therefore not listed. V13d follows from the equations for any constants.
- V4 passes at 5 K but would fail a 0.5 K limit. One wall temperature per segment cannot do better when the fluid cools this much.

**Why the others miss.**

- V10: the 645 Wh before the storm is paired with an assumed optical depth of 0.6, dust settling during the storm is ignored, and the answer depends strongly on how much light dust absorbs (27 Wh at 90% scattering, 58 Wh at 94%). Either way the rover gets far less than the 100 Wh or more it needs to survive.
- V12b: the published loss is a one-digit figure, and 4.8% a year is a planning average.
- V13a: the published period is rounded, and we use generic delayed-neutron constants instead of this core's own.
- V13b, V13c and V13e: one feedback coefficient at all temperatures, and two core nodes. Players see the right behavior with overshoots too small and oscillations too slow.
- V14: the power history before shutdown is approximated by two constant levels.

**Targets** for the real implementation: THP-V9 Lucy's 504 W at its farthest encounter [24], which would test the low-light loss fitted to Juno. Using 18 kW near Earth and 5.7 au, both unconfirmed, the model gives 610 W, 21% high, so treat outer-planet arrays as good to about 20% until this is settled. THP-V20 station loops over an orbit against telemetry (35 kW per loop; an ideal panel model gives a ceiling of 82 kW, so the panel efficiency and hot-case assumptions need data); THP-V21 station energy balance at low and high Sun angles (84 to 120 kW average [2]; the simple balance gives 142 kW new and 114 kW with 20% wear); THP-V22 Curiosity rover temperatures over a sol; THP-V23 Coast against Live for 7 days, all extremes within 5 K; THP-V24 lunar night survival of a lander with and without heaters.

## 9. What is uncertain, speculative or left out

- **Speculative:** fission above 1 kW/kg. **Studied, never flown:** liquid droplet radiators, megawatt reactors, hot Brayton and Rankine cycles, kilometer-scale beamed power. The build menu shows these labels.
- Insulation and joint conductance are the weakest numbers in ordinary spacecraft. Real programs fix them with a test. The game offers one: a thermal vacuum test on the ground measures the hidden ±40% scatter on $\varepsilon^\ast$ and joint conductance (Tuned), which is drawn for each unit when it is built. Battery capacity (±3%), cell output (±2%) and cooler efficiency (±10%) are drawn the same way. Nothing in this document is drawn during a flight.
- Values marked unconfirmed were entered from memory, because web access ran out before their sources could be opened. The ones that matter most are surface properties, insulation coefficients, dust optical properties and reactor plant masses.
- Solar array output beyond 3 au rests on two fits and has no independent check yet.
- Reactor constants come from one small reactor. Larger cores will differ, and moderated cores also have xenon poisoning, which we leave out. Restarts of moderated reactors are therefore too easy.
- Left out because no decision depends on it: thermal bending of structure (03 may ask for gradients), two-phase loop instabilities, electrical switching transients, partial-shadow hot spots, light reflected between parts of the ship, Saturn ring shine, and temperature-dependent emissivity.

## 10. Questions for other teams

| ID | To | Question | State |
|---|---|---|---|
| THP-Q1 | 01, foundations | ENV lists planet infrared and reflected flux. M2 needs the inputs instead: distance ratio $H$, nadir direction, solar zenith angle below the vehicle, and the eclipse fraction averaged over the step. | Open |
| THP-Q2 | 02 | Can tank wall heat be exchanged at 1 s while tank pressure runs at 20 ms, holding the heat flow constant in between? | Open |
| THP-Q3 | 04 | Keep the heat-shield profile until the spread is below 20 K, then hand us its energy. | Accepted by 04 |
| THP-Q4 | 04 | Supply dust optical depth, gusts and dust fall rate; we compute light at the ground. | Accepted by 04 |
| THP-Q5 | 07 | Who owns the cabin air temperature? | Settled: 07 owns the air, we supply wall temperature and heat |
| THP-Q6 | 08 | Supply $\Phi$ for a given cover glass and own shield attenuation. | Accepted by 08; glass and back shielding are in M12 |
| THP-Q7 | Reference | A sourced pass on surface properties, insulation and radiator masses is owed before tuning starts. | Open |
| THP-Q8 | 12 | Fusion ships reject heat through M6. Do you need panel temperatures above 1,500 K? | Open |

Answers to questions put to this document:

- **PRP-Q3:** agreed. 02 keeps the hot-gas wall and the core of a nuclear thermal rocket, and passes average heat. Both documents use the decay-heat form in M16.
- **STR-Q9:** yes. Every ring gets four wall temperatures. Where rings were merged to fit the node budget, the values are interpolated along the axis.
- **AER-Q5:** one bondline node per heat-shield zone, up to 16. The template in M1 says so.
- **CRW-Q4:** you own the air.
- **FLR-Q9:** yes. Use $R_{ij}$ divided by $\varepsilon_iA_i$ as the share of heat from $i$ that reaches $j$.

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
