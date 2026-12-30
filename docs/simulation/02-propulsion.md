# Propulsion

## 1. What this covers

This document covers everything that produces thrust, except fusion and other speculative drives ([document 12](12-advanced-propulsion-and-deep-space.md)), and everything that stores and moves propellant. It owns engines and their exhaust plumes, tanks and what is in them, and the reactor core of a nuclear thermal rocket.

**The main result.** A player picks propellants, mixture ratio, chamber pressure, nozzle size, cycle and cooling. The model returns thrust and specific impulse (thrust per unit of propellant flow, in seconds) at any outside pressure, with settings chosen per class of engine, never per engine. For ten hydrogen engines that played no part in choosing them, vacuum specific impulse is within 2.0% of the published value, and typically within 1.1%. The alcohol-burning Redstone engine of the 1950s comes out 3.0% above the mean of four flights. The published figure that it misses by 5.2% disagrees with that engine's own measured flows ([section 8](#8-validation)).

**The exhaust is something to see and hear.** The same engine state gives the jet's shape, light, steam and sound. An alcohol engine of 93 kN (9.5 tonnes of thrust), such as the Viking rocket's of 1949, shows four bright diamonds above its deflector and burns out about 16 nozzle diameters down. At 60 m it gives about 3 lux, more than ten times moonlight, and 135 dB. At 1,000 m its sound arrives 2.9 s after its light, at 109 dB. Sound agrees with measured launches within 4 dB out to 12 km. The light could be wrong by a factor of 3, because no published measurement was found.

**What the player notices.** Engines take seconds to start and leave a shutdown impulse. A nozzle built for vacuum separates and shakes at sea level. Below a certain throttle an engine chugs. A pump cavitates when tank pressure is too low. An upper stage has to settle its propellant before a restart. Helium runs out, hydrogen boils away, and a reactor needs cooling long after shutdown. Every engine differs a little from its design, and only a test shows by how much. An alcohol flame is pale and clear, a kerosene flame blinding, and either flares orange as the engine stops.

| Decision | Choice | Why |
|---|---|---|
| Combustion | Tables built offline with NASA's CEA chemistry program | Thrust and impulse within 0.2%, and no iterative chemistry to keep identical across platforms |
| Losses | Four computed losses and two class settings | The player can trade each loss against mass and life |
| Engine dynamics | A small table made for each design, and one equivalent turbopump shaft, in 10 ms steps | Gives the start, throttle and shutdown a pilot feels, and stays cheap with 33 engines |
| Highest chamber pressure | Solved from turbine and pump power | It stops where the turbine can't drive the pumps, not at a preset cap |
| Tanks | Gas zone, warm surface layer and bulk liquid, with the same state in every regime | Covers helium use, boil-off and pump inlets, and warping can't change tank pressure |
| Combustion instability | A risk index tuned on the F-1's test history | No simple model predicts it, and real programs test for it |
| Differences between engines | Hidden offsets fixed at design and build | Gives static fires something to find |
| Exhaust jet, light and sound | One mean jet per engine from tables, with light and sound computed from its local state | Picture, sound, deflector and other documents all use the same flame |

Numbers come from [checks/check_02_propulsion.py](checks/check_02_propulsion.py). "(unconfirmed)" marks a value from general engineering knowledge, not found in a source.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Combustion products and ideal nozzle | F1 table from F3 | Established | 0.06% solver; interpolation 0.1% for 99% of states, 0.2% at worst |
| Delivered specific impulse | F1 | Established losses, Tuned class settings | 1.1% rms, 2.0% worst for hydrogen; 3.0% on the Redstone engine's flights |
| Flow separation | F1 | Established criterion, Tuned wall factor and side load | Onset within about 12% in chamber pressure, side load a factor of 2 |
| Turbopump power balance | F1, at design time | Established | 10% in power, 15% in turbine flow |
| Start, throttle, shutdown | F2 | Tuned | Right shape and duration, not the details of one engine |
| Heat flux | F1 | Established (Bartz) with a Tuned factor | 20% at the throat |
| Engine mass | F1 | Tuned (regression) | 15% rms, 26% worst |
| Chug limit | F1 | Established | Conservative by 8 to 18% |
| High-frequency instability | F1 index | Tuned on one engine family | Not a prediction for other engines |
| Solid motors | F2, zero-dimensional | Established | 5% in burn time and pressure |
| Tanks | F2, three zones | Established equations, Tuned coefficients | 10% in pressurant, a factor of 2 in stratification |
| Nuclear thermal | F2 | Established, ground-tested hardware | 5.5% in specific impulse, 4% in power |
| Electric thrusters | F1 | Established equations, Tuned Hall coefficients | 1% ion, 5% Hall |
| Exhaust jet | F1 tables from F2 profiles | Established laws, Tuned constants | 10% in cell length, 20% in core length, 150 K in the flame. The V-2 showed twice as many cells |
| Light of the exhaust | F1 | Established spectra, Tuned soot and sodium | A factor of 3 |
| Sound at a listener | F1 | Established, Tuned transients | 4 dB out to 12 km |

**Left out.** Water hammer in feed lines. Pressure and mixture gradients inside the chamber, apart from the film layer. Erosive burning in solids. Altitude-compensating nozzles, rotating detonation engines and tripropellants. Single eddies in the jet, sodium chemistry, and the bending of sound by wind and temperature layers.

## 3. Models

Symbols: $p_c$ chamber pressure, $p_a$ outside pressure, $A_t$ and $D_t$ throat area and diameter, $\varepsilon = A_e/A_t$ expansion ratio, $MR$ oxidizer to fuel mass ratio, $c^{\ast}$ characteristic velocity (m/s), $C_F$ thrust coefficient, $I$ specific impulse (s), $g_0 = 9.80665$ m/s², $\dot m$ mass flow (kg/s), $R_u$ the molar gas constant.

### PRP-M1 Combustion tables

**F1 from F3, Established.** One table set per propellant pair is built offline with NASA CEA [1] for an infinite-area combustor and a flow that stays in chemical equilibrium (shifting). Frozen flow, which keeps the chamber's composition, is stored as a ratio. Leave soot, water drops and ice out of the products: they need longer to form than the gas spends in the nozzle.

The tables for seven pairs are made. They are in [oracles/stand](../../oracles/stand/README.md), with the script that makes them and the format of the files.

| Table | Axes | Stored values |
|---|---|---|
| Chamber | $MR$ (37 points), $\ln p_c$ (9 points, 1 to 400 bar) | temperature $T_c$, molar mass $M_c$, isentropic exponent $\gamma_c$, $c^{\ast}$, frozen and equilibrium heat capacity, sound speed, viscosity |
| Nozzle | the same two and $\ln \varepsilon$ (16 points, 1.5 to 400) | ideal vacuum $C_{F,v}$, frozen-to-shifting ratio of $I$, $\ln(p_e/p_c)$, exit Mach number $M_e$, exit temperature over $T_c$ |
| Exhaust | as the nozzle | isentropic exponent and molar mass at the exit, mole fraction of each gas there: H₂O, CO₂, CO, H₂, N₂, O₂, OH, H, O, NO and CH₄, as far as the pair makes them |

Axes are evenly spaced. Along each use the cubic through the nearest four points, where $t$ is measured from the second of them in units of the spacing. In the first and last cells $t$ runs from −1 to 0 and from 1 to 2:

$$w_0=-\tfrac16t(t-1)(t-2),\quad w_1=\tfrac12(t+1)(t-1)(t-2),\quad w_2=-\tfrac12(t+1)t(t-2),\quad w_3=\tfrac16(t+1)t(t-1)$$

One pair takes up to 98,568 values, 770 KiB, of which the exhaust is 69,264. Between the points, characteristic velocity, chamber temperature and impulse are within 0.5% everywhere, and exit pressure and temperature within 2.5%. The worst places are next to the edge of soot in kerosene, near $MR$ = 1.18, and at exactly enough oxygen. Outside the grid, clamp to the edge and raise a "table range" flag. Below 1 bar hold $c^{\ast}$.

Performance below is at 100 bar and $\varepsilon = 40$. Rubber (HTPB) with oxygen, for hybrid motors (PRP-M15), gets its own table, which isn't made yet.

| Pair | Range of $MR$ | Best $MR$ | Ideal vacuum $I$, s | $c^{\ast}$, m/s | $T_c$, K | Bulk density, kg/m³ |
|---|---|---|---|---|---|---|
| LOX/LH2 | 2 to 8 | 4.76 | 455.2 | 2388 | 3238 | 315 |
| LOX/LCH4 | 1.4 to 4.8 | 3.44 | 369.2 | 1844 | 3602 | 825 |
| LOX/RP-1 | 1.15 to 3.8 | 2.78 | 358.5 | 1786 | 3749 | 1030 |
| LOX/ethanol, 75% with water | 0.7 to 2.0 | 1.52 | 333.5 | 1658 | 3270 | 1008 |
| N2O4/MMH | 0.8 to 3.6 | 2.37 | 342.0 | 1729 | 3432 | 1205 |
| N2O4/UDMH | 0.8 to 3.6 | 2.83 | 339.9 | 1713 | 3473 | 1179 |
| N2O4/Aerozine-50 | 0.8 to 3.6 | 2.16 | 342.2 | 1734 | 3401 | 1206 |

### PRP-M2 Delivered thrust and specific impulse

**F1, Established losses with two Tuned class settings, combustion efficiency and film fraction.** The ideal value is multiplied by four efficiencies:

$$I_{v,mc} = \eta_{c^{\ast}} \eta_{kin} \eta_{bl} \eta_{div}\sum_k w_k \frac{c^{\ast}_k C_{F,v,k}}{g_0}$$

**Streams.** The sum has two streams, the core and a cooler layer along the wall. A fraction $f$ of the fuel is injected as film, and each kilogram of film mixes with $e = 3$ kg of core gas. With $x = f/(1+MR)$:

$$MR_{core}=\frac{MR}{1-f},\qquad o=\frac{MR_{core}}{1+MR_{core}},\qquad w_{wall}=x(1+e),\qquad MR_{wall}=\frac{e o}{1+e(1-o)},\qquad w_{core}=1-w_{wall}$$

| Class | Combustion efficiency $\eta_{c^{\ast}}$ | Film fraction $f$ | Basis |
|---|---|---|---|
| Two liquids injected (pressure-fed, gas generator) | 0.975 | 0.10 | LOX/RP-1 design example [3] |
| Storable propellants, pressure-fed | 0.98 | 0.10 | Storable design example [3] |
| Same, with ablative chamber | 0.98 | 0.15 | Apollo service engine example [3] |
| Hydrogen gas with liquid oxygen, coaxial injector | 0.986 | 0 | RL10A-3-3 design report [3] |
| Staged combustion or full flow, hydrocarbon or storable | 0.99 | 0.10 | Tuned |
| Staged combustion, hydrogen | 0.99 | 0 | Tuned |

The engines marked "fit" in section 8 set the 0.99 and the film fractions. A poor injector or a short chamber lowers $\eta_{c^{\ast}}$ to as little as 0.92, and development tests buy it back.

**Chamber length.** Drops need time to burn. With $x$ the drawn characteristic length over the default of PRP-M4, add to $\eta_{c^{\ast}}$ (Tuned):

$$\Delta\eta_{c^{\ast}}=0.01\left[1-e^{3(1-x)}\right]$$

That is −0.035 at half the default length, −0.008 at 0.8, +0.005 at 1.25 and +0.008 at 1.5. A longer chamber pays with mass and with more wall to cool. The type of injector moves $\eta_{c^{\ast}}$ too (PRP-M10). With all additions $\eta_{c^{\ast}}$ stops at 0.995 (Tuned).

**Kinetic loss.** The gas leaves too fast to recombine fully. Its frozen share $\phi$ was fitted to finite-rate results in RocketIsp [3], with $p_c$ in bar and throat radius $R_t$ in meters:

$$\eta_{kin}=1-\phi\left(1-\frac{I_{frozen}}{I_{shifting}}\right),\qquad \phi=\left[1+A p_c^{ a}\left(\frac{R_t}{0.1}\right)^{b}\left(\frac{\varepsilon}{40}\right)^{c}\right]^{-1}$$

| Class | $A$ | $a$ | $b$ | $c$ |
|---|---|---|---|---|
| LOX/LH2 | 0.366 | 0.963 | 0.534 | −0.180 |
| LOX with RP-1, CH4 or ethanol | 0.330 | 0.862 | 0.508 | −0.265 |
| N2O4 with hydrazines | 0.390 | 0.646 | 0.443 | −0.120 |

The fit error in $\phi$ is 0.018 rms or less, but 0.05 for MMH, and no ethanol data were available.

**Boundary layer.** NASA SP-8120 as fitted in RocketIsp [3], with $X = 571 p_c D_t$ ($p_c$ in bar, $D_t$ in meters):

$$1-\eta_{bl}=0.01\left[\frac{0.0887 \varepsilon}{X}+\frac{-1.529+1.887\ln(1.228+1.1165 \varepsilon)}{0.1396+0.4840\ln X}\right]$$

**Divergence.** For a bell nozzle, $\eta_{div}=k_0-k_1/\varepsilon$ [3], where bell length is a percentage of the length of a 15° cone with the same area ratio. Between the columns, read $k_0$ and $k_1$ in a straight line. For a cone of half-angle $\alpha$, $\eta_{div}=(1+\cos\alpha)/2$.

| Bell length | 60% | 70% | 80% (default) | 90% | 100% |
|---|---|---|---|---|---|
| $k_0$ | 0.9795 − 0.021/√ε | 0.9881 | 0.9942 | 0.9971 | 0.9990 |
| $k_1$ | 0.0981 | 0.0903 | 0.0640 | 0.0382 | 0.0273 |

**Thrust.** With delivered $c^{\ast}_d=\eta_{c^{\ast}}\sum_k w_k c^{\ast}_k$ and a throat discharge coefficient $C_d$ = 0.975, from an RL10 modeling report quoted in [3], the throat fixes the chamber pressure. The turbine exhaust of an open cycle, a flow $\dot m_t$ at specific impulse $I_t$ (PRP-M5), adds its own thrust. For a full nozzle:

$$p_c=\frac{\dot m_{mc} c^{\ast}_d}{C_dA_t},\qquad F=g_0\left[\dot m_{mc} I_{v,mc}+\dot m_t I_t\right]-p_a A_e,\qquad I=\frac{F}{g_0(\dot m_{mc}+\dot m_t)}$$

Here $p_a$ is free-stream pressure, because document 04 measures its forces from there and adds the base-pressure force itself. The model is valid for $p_c$ of 3 to 400 bar and $D_t$ of 5 mm to 1.5 m. Smaller engines use PRP-M16.

**Which gas the later models take.** PRP-M6 takes $T_c$, $M_c$ and $\gamma$ of the core stream, with the ideal $T_c$. PRP-M3, M7, M9 and M10 take one stream at the overall mixture ratio, also where the sum above has two. All use the delivered $c^{\ast}_d$. PRP-M7 and M9 count $T_c$ at 0.95 of its ideal value, because combustion isn't complete (Tuned). The sound speed $a_c$ in PRP-M10 is the ideal one.

### PRP-M3 Flow separation

**F1, Established criterion with a Tuned wall factor.** When the pressure at the wall falls far enough below the pressure around the nozzle, $p_b$, the jet leaves the wall. $p_b$ is the pressure on the base panel at the nozzle exits, which document 04 writes to FORCE (AER-M11). Use the previous step's value, and $p_a$ on the first step or on a test stand. Schmucker's criterion [43] gives the wall pressure at which that happens, at local Mach number $M$:

$$\frac{p_{sep}}{p_b}=(1.88 M-1)^{-0.64}$$

Near the lip of a bell nozzle the wall pressure is higher than the average the table gives, so $p_{wall}(\varepsilon')=p(\varepsilon')\left[1+0.8 \varepsilon'/\varepsilon\right]$. The 0.8 makes the RS-25's lip pressure 1.8 times the average at 100% power, the middle of the published 4.6 to 5.7 psi [6]. That engine then flows full at sea level above 78% power.

Here $p$ and $M$ are those of one stream at the overall mixture ratio, also where PRP-M2 has two. If $p_{wall}\ge p_{sep}$ at the lip, the nozzle flows full. Otherwise find the smallest $\varepsilon'$ where $p_{wall}<p_{sep}$ by 24 bisections in $\ln\varepsilon'$ between 1.5 and $\varepsilon$. This $\varepsilon_s$ depends on $p_c/p_b$ and $MR$, so it is tabulated per engine at design time. The separated nozzle works like one cut off at $\varepsilon_s$, with area $A_s=\varepsilon_s A_t$. Use $C_{F,v}(\varepsilon_s)$ and replace $-p_aA_e$ by $-p_aA_s+(p_b-p_a)(A_e-A_s)$.

Separation is lopsided. The side force is $F_{side}=0.3 p_b(A_e-A_s)$ at the exit (Tuned), in the direction

$$\theta(t)=\theta_0+1.5\sum_{j=1}^{3}\sin(2\pi f_jt+\varphi_j)\ \text{rad}$$

with $t$ the time since ignition. $\theta_0$, $f_j$ (1 to 8 Hz) and $\varphi_j$ are fixed when the engine is built. Every start and shutdown passes through this state.

### PRP-M4 From choices to an engine

**F1, at design time.**

1. Take the player's choices and the vacuum thrust $F_v$. Start with $x_t=0$.
2. Compute PRP-M2 with a first guess $D_t=0.1$ m. Set $D_t=\sqrt{4F_{v,mc}c^{\ast}_d/(\pi C_d p_c I_{v,mc}g_0)}$ and repeat eight times.
3. Compute the cycle (PRP-M5): turbine flow, pump discharge pressures and the ceiling on $p_c$. In an open cycle the main chamber makes only $F_{v,mc}=F_v(1-x_t)I_{v,mc}/I$, so repeat steps 2 and 3 three times.
4. Set the chamber: contraction ratio $A_c/A_t$ and characteristic length $L^{\ast}=V_c/A_t$. The default contraction ratio is 4 up to a vacuum thrust $F_v$ of 50 kN, 2 from 100 kN to 5 MN, and 1.3 from 7 MN, with straight lines in $\ln F_v$ between. Usual values are 1.3 to 2.5 for pump-fed engines and 2 to 5 for small ones [44]. The default $L^{\ast}$ is 1.15 m for RP-1 (1.0 to 1.27 in use), 0.85 m for storables (0.76 to 0.89) and 0.65 m for hydrogen injected as gas (0.56 to 0.71) [44], and 1.0 m for alcohol and methane (Tuned).
5. Compute wall temperatures (PRP-M6), the lowest throttle (PRP-M9) and the instability index (PRP-M10).
6. Compute mass and store the engine map. Each built engine adds its offsets (PRP-M18).

**The contour** (Tuned). The chamber is a cylinder of radius $R_c=R_t\sqrt{A_c/A_t}$, and a cone of 30° half-angle leads from it straight to the throat. The cylinder takes the volume that the cone leaves of $L^{\ast}A_t$. No chamber can be drawn with less than the cone alone holds, which is $L^{\ast}=0.577R_t[(A_c/A_t)^{1.5}-1]$, or 0.29 m for the first engine. Behind the throat the wall follows an arc of radius $0.382R_t$ until it opens at the angle $\theta_n$. From that point $N$ a tilted parabola goes on to the exit point $E$, at the radius $R_e$ and a distance $b(R_e-R_t)/\tan15°$ behind the throat, where its angle is $\theta_e$. With $Q$ the point where the tangents at $N$ and $E$ cross, it is $(1-t)^2N+2t(1-t)Q+t^2E$ for $t$ from 0 to 1. If the tangents don't cross between $N$ and $E$, as in a short bell of small area ratio, a straight line joins the two points. The bell length $b$ is 0.8 by default. The angles go with $\ln\varepsilon$, with straight lines between these points and the end values beyond them, for every $b$:

| $\varepsilon$ | 4 | 10 | 20 | 40 | 80 | 200 |
|---|---|---|---|---|---|---|
| $\theta_n$; $\theta_e$, degrees | 25; 14 | 29; 11 | 31; 9 | 33; 8 | 34; 7 | 35; 6 |

**The engine map** holds, on 7 mixture ratios by 13 throttle points: main-chamber vacuum thrust, both flows, $p_e$, $M_e$, heat to the walls, and the two inlet gains used by PRP-M8. The mixture ratio may follow a schedule within a burn, as on the Saturn V's upper stages. A second map gives $\varepsilon_s$ and the matching thrust change against $p_c/p_b$. Live flight reads only these, with the cubic of PRP-M1.

**Engine mass** (Tuned, fitted to 18 engines, with $F_v$ in MN and $p_c$ in bar; 15% rms when each engine is predicted from the other 17):

$$m_{eng}=1168 F_v^{0.998}\left(\frac{\varepsilon}{30}\right)^{0.311}\left(\frac{p_c}{100}\right)^{-0.337}k_{cycle}k_{tech}\quad\text{kg}$$

$k_{cycle}$ is 1.33 for staged combustion and full flow, and 1 for other cycles. $k_{tech}$ follows from the build in the table below. Higher $p_c$ makes an engine lighter, at the price of a hotter turbine and a shorter life (PRP-M11). Outside the engines of the fit the formula says nothing, so there it holds its last value. $p_c$ counts as at most 300 bar for staged combustion and full flow, and 120 bar for every other cycle. $\varepsilon$ counts as at least 8, or 3.6 for a sturdy engine, whose $k_{tech}$ comes from an engine with that ratio.

**Three builds.** The build is one choice, and it sets all of these. Values without a source are Tuned.

| | Sturdy | Conventional | Light |
|---|---|---|---|
| Taken from | The first generation, the Redstone A-7 alone [42] | The engines of the fit | Merlin 1D, Raptor 2, NK-33 and RD-253 |
| $k_{tech}$ | 1.6 | 1.0 | 0.53 |
| Lines and valve, $k_l$ in PRP-M5 | 0.03 | 0.20 | 0.20 |
| Default discharge pressure over $p_c$ with a gas generator or peroxide turbine: oxidizer, fuel | 1.12, 1.46 [42] | $1.40+h_0$, $1.60+h_0$ | same |
| Pump efficiency: oxidizer, fuel | 0.72, 0.70 [42] | 0.75, 0.73, with methane 0.72 | same |
| Lowest inlet pressure of the reference pump | 2 bar, without inducers | 3 bar, with inducers | same |
| Default injector drop over $p_c$ | 0.20 | 0.20 | 0.20 |
| Hot wall allowed (PRP-M6) | Two plain walls | Two plain walls, tubes or milled channels | same |
| Default hot wall | $t_{min}$ of PRP-M6 | Tubes or channels, 1 mm | same |
| Chamber bursts at, times rated pressure | 1.8 | 1.5 | 1.35 |
| Shaft bursts at, times rated speed | 1.20 | 1.15 | 1.10 |

$h_0$ is $0.21/(A_c/A_t)^2$ at the default contraction ratio, the pressure lost by heated gas (PRP-M5). Inducers and the gas that drives the turbine are free choices with every build.

**What the drawing changes.** The fit holds for engines of default proportions. A drawn engine weighs

$$m_{eng}\left[1+0.35\left(\frac{W}{W_0}-1\right)+0.20\left(T-1\right)\right],\qquad T=\left(\frac{\tau}{\tau_0}\right)^{0.6}+0.45\,n_b$$

where $W$ is the weight of the walls, $\tau$ the load on the pumps, and $n_b$ is 1 with boost pumps (PRP-M8) and 0 without. A zero marks the default engine of the same build, throat, chamber pressure, area ratio, propellants and metal, which has nearly the same thrust. An engine with every default therefore weighs exactly what the fit says. Only a sturdy one comes out 1 to 2% heavier, because its defaults are the Redstone's measured values. No drawing weighs less than 0.45 of the fit.

- **Walls.** $W$ is the sum of both walls over the contour. The inner wall is as thick as drawn. The outer wall is of 304L steel, $1.4\,p_dr/F_{tu}$ thick with $F_{tu}$ = 515 MPa, $p_d$ the fuel pump's discharge pressure and $r$ the radius, and at least 1 mm. This holds from the injector to an area ratio of 4 behind the throat. Beyond, where real engines have tubes or thin sheet, the outer wall is 1 mm. $W_0$ has the default contraction ratio, $L^{\ast}$, bell length, wall and discharge pressure. $t_{min}$ in it takes the drawing's coolant speed, and counts neither side of the wall as hotter than the metal's limit. In a pressure-fed engine $p_d$ is $\Pi p_c$. A nozzle extension without a jacket has only its own wall in both sums. Nickel and copper alloy weigh 8,900 kg/m³, 304L 7,900. By default the walls weigh 13 to 20% of the fit for a conventional engine from 100 kN to 8 MN, and about twice that for a light one. A sturdy engine of 1 MN and 50 bar would reach 42%. Their share counts 0.35, because injector, manifolds and flanges grow with them (Tuned, unconfirmed).
- **Pumps.** $\tau$ is the sum over all pumps of power over shaft speed. $\tau_0$ is that of a reference pump, with the default discharge pressures, the efficiency and the lowest inlet pressure of the build, the last never more than half of $p_c$. It turns as fast as PRP-M8 allows there. Its rated inlets, too, stand 1 bar above the lowest, and it has its pumps on the same shafts as the drawing. In a staged cycle its $\pi$ is that of the drawing. The 0.20 is the share of the turbopumps in the mass of six engines, 0.17 to 0.24 [42]. A pressure-fed engine has no such term.

The exponent comes from 13 turbopumps, from the Agena's 27 kg to the F-1's 1,430 kg. They weigh $1.7\,\tau^{0.6}$ kg with $\tau$ in N m, with an error of 17% rms [42]. The Atlas booster's is left out. The table gives it 397 kg, 1.8 times the rule's 221, for an assembly that may serve both of its engines. With it the error is 23% rms. Two high-pressure pumps of the RS-25 weigh 22% and 41% less than this, but the engine's mass uses only the exponent. With the real pumps of the F-1, H-1, J-2, LR87-AJ-7 and A-7 in place of the reference, their mass moves by −3% to +5%.

Slow pumps, fast coolant, a high injector drop, a long bell and a long chamber are all paid for here. The check draws 600 engines at random: 5 kN to 8 MN, 10 to 300 bar, area ratio 3 to 80, contraction ratio 1.3 to 6, bell 0.6 to 1, chamber length 0.5 to 1.5 times the default, injector drop 0.1 to 0.4, jacket 0.03 to 0.6, lowest inlet 1.3 to 20 bar, and a hot wall of 1 to 1.5 times $t_{min}$, or 1 mm in tubes. The lightest weighs 0.78 of its fit. The heaviest sturdy engine or engine with tubes weighs 1.62 times its fit. A small conventional engine with two thick plain walls can weigh 2.2 times as much.

An engine for many starts weighs 1.25 times as much (Tuned, PRP-M11). A light one pays for it in work alone, because the engines behind the 0.53 include some that fly many times. Injector parts add the shares in PRP-M10.

At 111 kN, 16 bar and an area ratio of 4 the fit gives 161 kg for a conventional engine and 207 kg for a sturdy one. The engine of the [first static firing](missions/first-static-firing.md) is sturdy. Its walls weigh 30.6 kg against 25.4 kg by default. Its pumps at 10,000 rpm carry more load than the reference at 12,200 rpm, and $T$ is 1.25. So it comes to 232 kg here, for 93.0 kN at 10,000 rpm. **The engine that the game builds weighs 234.1 kg and turns at 9,944 rpm.** The Bench starts from the drawing, with a throat of 240 mm and a lowest inlet pressure of 1.57 bar ([Articles, 3.4](../design/articles/03-liquid-engine.md#34-what-single-changes-do)).

Other hardware (Tuned, unconfirmed unless sourced; document 03 owns tanks and structure):

| Hardware | Mass |
|---|---|
| Solid motor, propellant share of loaded mass | 0.88 with a segmented steel case, 0.92 with a wound composite case |
| Monopropellant thruster, thrust $F$ in N | $0.10+0.003F$ kg, fitted to Mercury's 1 lb and 24 lb thrusters [17] |
| Bipropellant thruster and valves | $0.3+0.0085F$ kg |
| Nuclear thermal engine without external shield | 1200 kg + 3.7 kg per MW of reactor power |
| Electric thruster, power processor and feed | 10 kg/kW at 2 kW, 7 kg/kW at 7 kW, 4 kg/kW at 100 kW (Studied) |

Payload against departure energy comes from flying the player's own design. The table in the [escape probe mission](missions/escape-probe.md) is only a check on it.

**Worked example.** A LOX/CH4 gas-generator engine with 1 MN vacuum thrust, 100 bar, $MR$ 3.3 and $\varepsilon$ 20 has a core at $MR$ 3.67, a wall layer at 1.43 and an ideal 346.4 s. Efficiencies of 0.975, 0.9975 (kinetic), 0.9908 (boundary layer) and 0.9910 (divergence) give 330.8 s. The turbine takes 4.10% of the flow at 136 s, so the engine gives 322.8 s in vacuum and 287.2 s at sea level, where thrust is 890 kN. The throat is 0.263 m across, the exit 1.177 m, and the flow 315.9 kg/s.

### PRP-M5 Engine cycles and power balance

**F1, Established equations, Tuned default losses.** Pump and turbine power, with inlet pressure $p_{in}$, discharge pressure $p_d$, density $\rho$, efficiency $\eta$, turbine inlet temperature $T_t$ and pressure ratio $\pi$:

$$P_p=\sum_i\frac{\dot m_i(p_{d,i}-p_{in,i})}{\rho_i \eta_{p,i}},\qquad w_t=\eta_t c_p T_t\left[1-\pi^{-(\gamma-1)/\gamma}\right],\qquad P_t=\dot m_{tg} w_t$$

For a gas generator the turbine takes the fraction $x_t=P_p/(\dot m w_t)$ of the engine's flow. Its exhaust leaves a small nozzle at Mach 2, with $T_o=T_t-w_t/c_p$ and $R_g=c_p(\gamma-1)/\gamma$:

$$I_t=\frac1{g_0}\sqrt{\frac{\gamma R_g T_o}{1+2(\gamma-1)}}\left(2+\frac1{2\gamma}\right)$$

| Default | Oxidizer side | Fuel side |
|---|---|---|
| Discharge pressure over $p_c$, gas generator or peroxide turbine | By the build (PRP-M4) | By the build, includes the cooling jacket |
| Same, expander | 1.35 | 2.2 (includes jacket and turbine) |
| Same, electric pump | 1.35 | 1.5 |
| Pump efficiency | By the build (PRP-M4) | By the build |

**From the drawing.** The defaults serve an engine that is only a list of numbers. For a drawn engine in an open cycle, add up what the pump must overcome. All terms are shares of $p_c$:

$$\frac{p_d}{p_c}=1+\frac{\Delta p_{inj}}{p_c}+k_l+\frac{0.21}{(A_c/A_t)^2}+\frac{\Delta p_{jacket}}{p_c}$$

- $k_l$ is lines and valve, by the build (PRP-M4). The 0.20 of conventional and light engines gives back their defaults at the default contraction ratio, with an injector drop of 0.20 and a jacket of 0.20.
- The fourth term is gas that loses pressure because it is heated while it already moves. A narrow chamber costs 5% at a contraction ratio of 2, a wide one 1.3% at 4. The form holds within 0.7% of $p_c$ from 1.5 to 5, and within 1.2% at 1.3.
- The jacket counts only for the pump that feeds it, as a rule the fuel's (PRP-M6).

**Other cycles** keep the defaults of the table and add what the drawing changes: the injector drop less 0.20, $0.21/(A_c/A_t)^2$ less its value at the default contraction ratio, and the jacket less 0.20 for the pump that feeds it. In a staged cycle, drop and gas loss are added to whichever of $a_i$ and $b_i$ below isn't 0, and the jacket to the $b_i$ of the pump that feeds it. A pressure-fed engine adds it to its $\Pi$, with the whole jacket if it has one, since its default has none (Tuned).

The engine of the [first static firing](missions/first-static-firing.md) has a drop of 0.25, a contraction ratio of 3 and a jacket of 0.32. Its pumps deliver 1.30 and 1.63 times 16 bar, which is 20.9 and 26.0 bar. Rated power counts inlets 1 bar above the lowest pressure that the player chose (Tuned, PRP-M8), here 2.6 bar. The pumps then take 133 kW, and the turbine 0.66 kg/s of peroxide. The Redstone's 1.12 and 1.46 are measured values of an engine with a smaller drop, and the oxygen side would be too low for this one.

| Turbine gas | $c_p$, J/(kg K) | $\gamma$ | $T_t$, K | Notes |
|---|---|---|---|---|
| LOX/RP-1, fuel-rich | 2734 | 1.124 | 1060 | Gas values from [44], and the F-1's temperature [42]. Far from equilibrium, so not from CEA |
| LOX/CH4, fuel-rich | 3450 | 1.16 | 900 | Equilibrium estimate |
| LOX/LH2, fuel-rich | 8000 | 1.363 | 920 | $MR$ 0.94 |
| LOX/RP-1 or CH4, oxygen-rich | 1100 | 1.31 | 700 to 900 | |
| N2O4 with hydrazines, fuel-rich | 3000 | 1.23 | 1150 | Frozen. The Titan's turbines ran at 1,172 and 1,181 K [42] |
| N2O4 with hydrazines, oxidizer-rich | 1150 | 1.31 | 800 to 950 | $MR$ 32 |
| Hydrogen peroxide, 76% / 90% | 1690 / 1790 | 1.300 / 1.265 | 666 / 1020 | With the heat of mixing [52], and any strength from 70% in [a table](../../oracles/stand/README.md). The Redstone's turbine ran at 667 K [42] |

Other values come from the check solver. Gas generators use turbine efficiency 0.60 and pressure ratio 18.

**Peroxide turbine.** Early engines such as the Redstone's drove the turbine with catalyst-decomposed peroxide from its own tank. The gas-generator equations apply, with turbine efficiency 0.37, as measured on the Redstone's A-7 engine [42]. Its 758 hp takes 2.8 kg/s of 76% peroxide by this model, 1.7% of the engine's flow. The real engine used 3.0 kg/s.

**Staged cycles** send the turbine exhaust to the main chamber, so $\pi$ sets how high the pumps must push. Each pump $i$ on a shaft moves a fraction $y_i$ of the engine's flow and must reach $p_c(a_i\pi+b_i)$. The turbine passes a fraction $x_t$. The shaft balances only if some $\pi$ gives

$$x_t \eta_t c_p T_t\left[1-\pi^{-(\gamma-1)/\gamma}\right]\ge p_c\sum_i\frac{y_i(a_i\pi+b_i)}{\rho_i\eta_i}$$

The highest $p_c$ that satisfies this, found by scanning 500 even steps of $\pi$ from 1.01 to 6, is the ceiling. The lowest ceiling among the shafts limits the engine. Below its ceiling an engine runs at the smallest $\pi$ that balances the shaft. Default flow splits use $X_o=MR/(1+MR)$, $X_f=1-X_o$, and burner mixture ratios $MR_b$ (oxygen-rich) and $MR_f$ (fuel-rich) set by turbine temperature.

| Shaft | Turbine flow $x_t$, $\eta_t$ | Pumps: flow $y$, $(a, b)$, $\eta$ |
|---|---|---|
| Oxygen-rich | $X_o(1+1/MR_b)$, 0.79 | oxygen $X_o$, (1.25, 0), 0.72; fuel $X_f-X_o/MR_b$, (0, 1.55), 0.74; burner fuel $X_o/MR_b$, (1.35, 0), 0.70 |
| Fuel-rich hydrogen | $X_f(1+MR_f)$, 0.79 | hydrogen $X_f$, (1.45, 0), 0.76, density 75; oxygen $X_o$, (0, 1.45), 0.72; burner oxygen $X_fMR_f$, (1.45, 0), 0.75 |
| Full flow, oxygen side | $y_o+X_f-y_f$, 0.78 | oxygen $y_o=X_o-MR_fy_f$, (1.25, 0), 0.74; oxygen to the other burner $MR_fy_f$, (1.30, 0), 0.74 |
| Full flow, fuel side | $(1+MR_f)y_f$, 0.76 | methane $y_f=(X_f-X_o/MR_b)/(1-MR_f/MR_b)$, (1.45, 0), 0.72, density 430; methane to the other burner $X_f-y_f$, (1.45, 0), 0.72 |

| Cycle | Turbine temperature, K | $MR_b$ or $MR_f$ | Ceiling on $p_c$, bar |
|---|---|---|---|
| Oxygen-rich staged, LOX/RP-1, $MR$ 2.72 | 700 / 800 / 900 | 53 / 47 / 42 | 254 / 290 / 326 |
| Fuel-rich staged, LOX/LH2, $MR$ 6 | 800 / 900 / 1000 | 0.81 / 0.92 / 1.03 | 256 / 304 / 355 |
| Full flow, LOX/CH4, $MR$ 3.6, oxygen side and fuel side | 700, 700 / 750, 850 / 800, 950 | 60, 0.165 / 56, 0.245 / 53, 0.30 | 204 / 264 / 308 |

**Gas generators** have no ceiling but gain less and less. At a fixed exit pressure of 0.6 bar, a LOX/RP-1 engine gives 301.3 s in vacuum at 50 bar, 310.2 s at 100 bar and at best 312.5 s near 150 bar.

**Expander** engines are limited by the heat from the walls, whose area grows more slowly than flow. At 60 bar and a turbine pressure ratio of 1.6, the turbine supplies 1.10 times the pump work at 50 kN, 0.89 at 100 kN and 0.57 at 800 kN. A larger engine needs a lower $p_c$ or a longer chamber.

**Electric pumps** draw $P_p/(\eta_{motor}\eta_{inverter})$, 0.90 overall, from the POWER bus. Pump efficiency is 0.70 for oxidizer and 0.65 for fuel. LOX/RP-1 takes 9.7 kJ/kg at 50 bar and 19.9 at 100 bar. Batteries for that weigh 1.9% and 3.8% of the propellant (200 Wh/kg, used to 80%).

**Pressure-fed** engines need tank pressure $p_t=\Pi p_c$, with $\Pi$ about 1.4 for injector and line drops. When $p_t$ falls, in blowdown or after the helium runs out, chamber pressure as a fraction of rated is

$$m=\frac{-1+\sqrt{1+4(\Pi-1)p_t/p_{c,r}}}{2(\Pi-1)}$$

With $\Pi$ = 1.4, half the starting tank pressure leaves 57% of rated thrust and a quarter leaves 31%.

### PRP-M6 Heat flux and cooling

**F1, Established with a Tuned factor.** Bartz's equation for the gas side, in SI:

$$h_g=k_q \frac{0.026}{D_t^{0.2}} \frac{\mu^{0.2}c_p}{Pr^{0.6}}\left(\frac{p_c}{c^{\ast}}\right)^{0.8}\left(\frac{D_t}{r_c}\right)^{0.1}\left(\frac{A_t}{A}\right)^{0.9}\sigma$$

$$\sigma=\left[\tfrac12\tfrac{T_w}{T_c}\psi+\tfrac12\right]^{-0.68}\psi^{-0.12},\quad \psi=1+\tfrac{\gamma-1}{2}M^2,\quad T_{aw}=T_c \frac{1+Pr^{1/3}(\gamma-1)M^2/2}{\psi},\quad q=h_g(T_{aw}-T_w)$$

Here $\gamma$ is the frozen value $c_p/(c_p-R_u/M_c)$, $M$ follows from $A/A_t$ by the isentropic area relation, $\mu=1.184\times10^{-7}M_c^{0.5}T_c^{0.6}$ Pa s with $M_c$ in g/mol, $Pr=4\gamma/(9\gamma-5)$, and the throat wall radius $r_c$ is 0.95 $D_t$. The factor $k_q$ (Tuned) is 1.30 for hydrogen, fitted to the RL10A-3-3A cooling jacket, 1.0 for methane, ethanol and storables, and 0.6 for RP-1, whose soot insulates the wall.

The gas is the core stream of PRP-M2. At design time, integrate $q$ along the contour (75 points) to get total heat to the coolant. The hot side counts as being at the throat's temperature everywhere, and film cooling takes the share $1.1f$ off the total (Tuned). In flight, two wall nodes per engine, throat and nozzle, are stepped implicitly:

$$\rho_w c_w t_w\frac{dT_w}{dt}=h_g(T_{aw}-T_w)-\frac{T_w-T_{co}}{t_w/k_w+1/h_c},\qquad h_g=h_{g,r}\left(\frac{p_c}{p_{c,r}}\right)^{0.8},\qquad h_c=h_{c,r}\left(\frac{\dot m_c}{\dot m_{c,r}}\right)^{0.8}$$

$T_w$ is the hot-side temperature, $t_w$ and $k_w$ wall thickness and conductivity, and subscript $r$ the rated value. The rated coolant coefficient comes from $h_c=0.023 (k/D_h)Re^{0.8}Pr^{0.4}$ in channels of hydraulic diameter $D_h$, with the coolant's properties at the mean of its inlet and outlet temperatures. Coolant leaves at $T_{co}=T_{ci}+Q/(\dot m_c c_{p,c})$. Document 06 receives the heat averaged over its 1 s step.

**75% alcohol is the exception.** In the cooling passage it counts at every temperature with 856 kg/m³, 9 × 10⁻⁴ Pa s, 0.25 W/(m K) and 3,200 J/(kg K) (Tuned), on the Bench and in the running engine. That saves a loop. It changes little, because the boiling point of the alcohol holds the wall in nearly every design. The [figures of the Bench](../design/articles/03-liquid-engine.md#35-calculated-figures) say how much.

| Cooling | Limit | Value |
|---|---|---|
| Regenerative, copper alloy | hot-side wall temperature | 800 K. A design study allows 811 K [58]. |
| Regenerative, nickel alloy or steel | same | 1100 K. Steel takes up carbon above 1,144 K, so nickel alloys are advised there. Steel may go to 1,200 K where a thin carbon-rich layer does no harm [45]. |
| RP-1 as coolant | coolant-side wall, above which coke builds up | 730 K. Coking starts between 700 and 756 K [45]. |
| Aerozine-50 as coolant | coolant-side wall | 589 K [45] |
| Methane as coolant | same | 950 K (Tuned). Copper channels at 863 K still cooled fully, with a little carbon and some sulfur corrosion [59], and methane breaks down from about 1,033 K [60]. A copper wall reaches its own limit first. |
| Alcohol as coolant | burnout, when a vapor film cuts the wall off from the liquid | heat flux above $15\sqrt{v/20}$ MW/m² at coolant speed $v$ in m/s (Tuned) |
| Radiative, niobium / rhenium | wall temperature | 1640 / 2400 K. They run at about 1,700 and 2,500 K [61]. Balance $q=\epsilon\sigma_{SB} T_w^4$. |
| Ablative | throat grows as $\dot r=\dot r_{70}(p_c/7 \text{bar})^{0.8}$ | $\dot r_{70}$ = 0.01 mm/s, Tuned |

Below burnout, a coolant that boils at the wall holds the cold side 5 K above the boiling point at its pressure. That point is 469 K for 75% alcohol at 26 bar (PRP-M17). Its file ends at 480 K and 32 bar. Beyond, continue $\ln p$ as a straight line in $1/T$ through the last two points, which gives 492 K at 40 bar. The pressure to use is that at the pump. At the throat part of it is already lost and the alcohol boils about 6 K lower, which the model leaves out. Designs keep the flux at least 15% below burnout [45].

**Jacket pressure drop.** Fast coolant raises the burnout limit and costs pump power. For one gap of height $h$ all along the wall, with $v$ the speed at the throat, $t_w$ the wall and $D$ the diameter along the contour:

$$\Delta p_{jacket}=\tfrac12\rho v^2\left(3+f\,\frac{\ell_e}{2h}\right),\quad f=0.11\left(\frac{100}{Re}+\frac{k_s}{2h}\right)^{1/4},\quad h=\frac{\dot m_c}{\rho v\pi(D_t+2t_w)},\quad Re=\frac{2\rho vh}{\mu},\quad \ell_e=\int\left(\frac{D_t}{D}\right)^2ds$$

Density is that of the tank. Viscosity is taken at 330 K for liquids stored warm, and at the tank's temperature for cryogens. For 75% alcohol both are the fixed values above. The second term is pipe friction with a roughness $k_s$ of 5 µm. It keeps within 16% of a sum along the wall for alcohol, RP-1, storables, methane and hydrogen, in engines of 30 kN to 2 MN. The 3 stands for inlet, turn and outlet (Tuned). The first engine has $\ell_e$ = 0.36 m:

| Coolant speed at the throat, m/s | 8 | 10 | 12 | 15 | 18 | 20 |
|---|---|---|---|---|---|---|
| Gap, mm | 3.7 | 3.0 | 2.5 | 2.0 | 1.6 | 1.5 |
| $\Delta p_{jacket}/p_c$ | 0.07 | 0.12 | 0.19 | 0.32 | 0.51 | 0.67 |
| Burnout limit, MW/m², against 8.7 at the throat | 9.5 | 10.6 | 11.6 | 13.0 | 14.2 | 15.0 |

**Thickness of the hot wall, two plain walls.** A thin wall runs cooler. How thin it may be follows from the coolant's pressure, which tries to crush the throat inward. For a chamber of two walls with one gap between them:

$$t_{min}=\max\left[1\text{ mm},\ 1.4\,\frac{(p_d-0.57p_c)D_t}{2F_{ty}(\overline T)}\right]$$

with $\overline T$ the mean of the wall's two sides and $p_d$ the pressure at the fuel pump. The 1.4 and the 1 mm are Tuned. This is hoop stress alone, since the ribs in the gap hold the wall round.

| Hot wall | $k_w$, W/(m K) | Yield $F_{ty}$ in MPa at 300, 500, 600, 700, 800, 900, 1,000 K | Basis |
|---|---|---|---|
| Nickel, annealed | 60 | 148, 148, 131, 112, 92, 62, 40 | The maker's curve [78]. For long service above 589 K the maker advises a nickel with less carbon. A few minutes of firing are short against that. |
| Steel 304L | 25 | 205, 162, 148, 138, 129, 116, 103 | STR-M1, typical values |
| Copper with chromium | 330 | 250, 200, 170, 130, 80, not above 800 K | Tuned |

Past its last value the yield falls to nothing in a straight line (Tuned): nickel at 1,300 K and copper at 1,000 K. Steel holds 62 MPa at 1,200 K and nothing at 1,400 K. This departs from STR-M1, which keeps its last value. It matters only for a wall that is already failing. A wall without yield has failed and needs no $t_{min}$.

The first engine has 2.5 mm of nickel, and $t_{min}$ is 2.36 mm on the Bench. **A thicker wall is hotter**, by about 110 K per millimeter here, and reaches 1,100 K near 5 mm.

Two things can go wrong at a throat, and their cures differ:

| Fault | Cures | What doesn't help |
|---|---|---|
| Hot side over the metal's limit | More film, a thinner wall, a metal that conducts better, lower $p_c$ | Faster coolant, if it boils at the wall as alcohol does: the cold side stays at the boiling point. The jacket then needs more pressure and so a thicker wall. |
| Heat flux over the burnout limit | More film, faster coolant, lower $p_c$ | A thinner wall, which lets a little more heat through |

A coolant that doesn't boil cools better when it is faster, so there speed helps against both.

Since a hot wall is also a weak one, each metal has a highest chamber pressure. For the throat of the first engine, with two plain walls and the thinnest that $t_{min}$ allows:

| Wall | Coolant at 15 m/s | Coolant at 20 m/s |
|---|---|---|
| Nickel | 1,100 K near 23 bar | 1,100 K between 19 and 20 bar |
| Steel 304L | 1,100 K at 16 bar | lower still |
| Copper with chromium | burnout at 21 bar, with the wall at 550 K | burnout near 26 bar |

**Two plain walls also set a largest size**, because a wider throat needs a thicker wall, and a thicker wall is hotter. With 75% alcohol at 15 m/s, a contraction ratio of 3 and 10% film, the largest engine that stays below both limits has this thrust in vacuum:

| Chamber pressure, bar | 10 | 14 | 18 | 22 | 26 |
|---|---|---|---|---|---|
| Nickel | 1.7 MN | 730 kN | 350 kN | 180 kN | 100 kN |
| Steel 304L | 370 kN | 160 kN | 80 kN | 40 kN | none |
| Copper with chromium | over 20 MN | over 20 MN | 11 MN | 5.4 MN | 3.0 MN |

For a larger one no thickness is sound. It needs more film, or a build that allows tubes. There is a smallest one too, because heat flux rises as the throat shrinks. With copper it is about 200 kN at 22 bar and 560 kN at 26 bar, and with nickel 40 and 60 kN.

A wall drawn thinner than $t_{min}$ is allowed. It fails when the coolant's pressure over the gas exceeds what the wall holds without the factor 1.4, times the unit's own strength factor of STR-M6 (F06 in document 10).

**Tubes or milled channels** (Tuned). Conventional and light engines may have them, and need them when they are large: at 1 MN and 100 bar $t_{min}$ would be about 20 mm. The hot wall is then always 1 mm, and $t_{min}$ doesn't apply. Between ribs 2 mm apart, 1 mm holds a pressure of 1/2.8 of the yield, which is 28 MPa for the copper alloy even at 800 K. Three things pay for it: the friction term of the jacket counts twice, because small channels have more wall to rub on; the chamber takes more work to build, which the Bench sets; and the build must allow it. The limits on hot side and burnout stay as they are. On the throat of the first engine, nickel tubes would reach burnout at 24 bar with the coolant at 15 m/s and at 30 bar with 20 m/s.

Film cooling multiplies the driving temperature $T_{aw}$ by $1-1.5f$ in the chamber and $1-0.7f$ at the throat (Tuned, for $f$ up to 0.2).

### PRP-M7 Start, throttle and shutdown

**F2, Tuned.** Pressures are divided by rated $p_c$, and flow, speed and power by their rated values. State $E=s^2$ is shaft speed squared, $m$ is flow and also $p_c/p_{c,r}$, and $u_m$, $u_t$ are the openings of the main and turbine valves. The pump raises pressure by $\Delta(1.25E-0.25m^2)$, where $\Delta=1.6$ is the rated rise. Setting this equal to what the chamber and lines absorb gives a quadratic with one positive root:

$$K=\Delta-1+p_{in,r},\qquad A=\frac{K}{u_m^2}+0.25 \Delta,\qquad m=\frac{-1+\sqrt{1+4A (1.25 \Delta E+p_{in})}}{2A}$$

$p_{in}$ is 0.03, plus the mean over the oxygen and the fuel pump of its inlet pressure less the rated one, divided by rated $p_c$. The rated inlets are those of PRP-M5, 1 bar above the lowest. $1.25\Delta E+p_{in}$ never counts below 0, and $m=0$ when $u_m<0.001$. The shaft equation, with $z=m/\sqrt{\max(E,10^{-6})}$ and pump efficiency factor $e=\min(1,\max(0.3, 2z-z^2))$:

$$\frac{dE}{dt}=\frac2{\tau_s}\left[1.02 u_t mB+P_{start}-\frac{m(1.25E-0.25m^2)}{e}-0.02E\right],\qquad B=\begin{cases}1&m\ge0.05\\0&m<0.05\end{cases}$$

$B$ makes a starved gas generator or burner go out. Without a starter, an engine stays at 3% flow, unless its inlets stand more than about 2.3% of rated $p_c$ above their rated pressures. It then starts on tank pressure alone.

**Flame-out.** When a tank is dry, or when $m$ falls below 0.05 in mainstage because a pump has lost its suction, the flame is out. From then until the engine is Off, also in Shutdown, these rules replace the quadratic:

- $m$ is 0, and there is no chamber pressure and no thrust.
- Settle once, at the flame-out, which pumps are lost, and keep that until Off: every pump whose tank is dry, that is below its own $Y_{req}$, or that draws more than 2% gas. A lost pump passes nothing and takes no work.
- A pump that still has liquid throws it out unburned, at its rated flow times $q=u_m\min(s,1)$. It goes on loading the shaft. Its term in the shaft equation is $-a\,q(1.25E-0.25q^2)/e$, with $z=q/s$ in $e$ and $a$ its share of the rated pump power. In the first engine $a$ is 0.43 for the oxygen and 0.57 for the alcohol.
- In most cycles the turbine has lost its gas too, and the shaft runs down. A peroxide turbine makes its gas without the engine's propellants. Its term is $1.02u_t\sqrt E$ for as long as peroxide flows and its valve is open, and the shaft races.
- Where breaking is switched off, as on the Bench ([PRE-M4](15-prediction-and-explanation.md)), the shaft's speed stops rising at the speed at which it would burst (PRP-M4).

**A free peroxide turbine leaves little time.** For the first engine at full power, whose shaft bursts at 1.20:

| Lost | 1.2 times rated speed is passed after | Highest speed if the turbine valve starts to close at the flame-out and takes 0.25 s | Same, 1.2 s |
|---|---|---|---|
| Oxygen | 0.22 s | 1.05 | 1.17 |
| Alcohol | 0.14 s | 1.10 | 1.30 |
| Both | 0.07 s | 1.35 | 2.6 |

A tenth of a second of delay adds 0.04 to 0.3. So a cutoff at once can save the shaft while one pump still has liquid, and hardly ever with the slow valve of a 1950s engine. The sure way is a rule that stops the engine while both tanks still hold enough liquid for the shutdown, and enough tank pressure.

**Peroxide** leaves its tank at the turbine's rated flow (PRP-M5) times $u_t$, and the starter's charge adds $P_{start}$ to that for as long as it burns (Tuned). So the exhaust of the turbine begins 0.3 s after the start command and ends when its valve has shut, 1.2 s after the cutoff command, and 30 s of the first engine take 19.7 kg.

Step with the explicit midpoint method at 10 ms. $E$ may not fall below 0. Rated conditions ($u_m=u_t=1$, $p_{in}=p_{in,r}=0.03$) are an exact steady state. Chamber filling is instant.

| Cycle | Main valve opens in | Turbine valve starts, then ramps | $P_{start}$, duration | Spool time $\tau_s$ | Time to 90% | Shutdown impulse, s |
|---|---|---|---|---|---|---|
| Gas generator, peroxide turbine | 0.4 s | 0.3 s, 0.5 s | 0.25, 1.0 s | 0.35 s | 0.77 s | 0.37, with a peroxide turbine 1.05 |
| Expander | 0.5 s | 1.4 s, 0.2 s | 0.02, 3.0 s | 0.25 s | 1.89 s | 0.085 |
| Oxygen-rich staged | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.90 s | 2.52 s | 0.45 |
| Fuel-rich staged | 0.7 s | 0.7 s, 3.0 s | 0.20, 1.5 s | 0.90 s | 3.93 s | 0.45 |
| Full flow | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.60 s | 2.22 s | 0.42 |

**The shutdown impulse** is $m$ summed over time from the cutoff command on. In vacuum it equals seconds of full thrust. At sea level the thrust gives less: 0.86 s where the first engine has a shutdown impulse of 1.04 s.

For the expander and the fuel-rich hydrogen cycle, $P_{start}$ is heat stored in the cooling jacket. For the others it is a cartridge, spin bottle or peroxide charge, one per start.

Shutdown closes the turbine valve over 0.25 s, then the main valve between 0.3 and 0.7 s. The times are plausible, not fitted, except for the expander's. No start record of a 1950s engine was found.

**The expander is fitted to a real engine,** the RL10A-3-3A [19]. Its chamber lights at a tenth of rated pressure or less and stays there while the cooling jacket warms the turbine's gas. Full thrust then comes within about 0.3 s. Its main valve closes between 0.05 and 0.11 s, so hardly any impulse follows a cutoff. The model has one start, and the real engine never starts twice alike. Nine starts took 1.43 to 2.56 s to reach 42% of the pressure [19]. The model takes 1.92 s, which is their mean. Single starts came up to 0.5 s earlier and 0.6 s later. A second start in space took 0.8 s longer than the first one of another flight, and the model doesn't have that (PRP-V16). NASA's own model of the engine gets it from a colder jacket, which the report calls a guess.

**Peroxide-turbine engines of the 1950s stop slowly.** Close their turbine valve over 1.2 s and the main valve between 0.3 and 3.2 s. Thrust falls to half after 0.9 s, to 10% after 2.1 s and to nothing after 3.2 s, which decides how a night firing ends. This is a fit to one flight. A Redstone gained 43 m/s after cutoff, which takes about 1.0 s of full thrust, and its report expected zero thrust 3.2 s after cutoff ([reconstruction](missions/suborbital-mercury-redstone-3.md)). The 43 m/s are weak evidence: they are the difference between the speeds in two reports, which agree to the foot for the other four flights. The shorter schedule gives 13 m/s.

**Two main valves.** The table and these times count one. Where the oxygen valve and the fuel valve move at different times, $u_m$ is the smaller opening at a start and the mean of the two at a shutdown. In the first engine the alcohol leads by 0.03 s at the start, because it has to fill the cooling jacket. After the cutoff command the oxygen valve closes from 0.2 to 3.1 s and the alcohol valve from 0.3 to 3.2 s, so $u_m$ falls from 0.25 to 3.15 s and the shutdown impulse is 1.04 s ([first static firing](missions/first-static-firing.md)).

One record disagrees. When the first Mercury-Redstone was cut off just as it lifted from its pad, its chamber pressure was gone 0.7 to 0.8 s later [41], as the shorter schedule gives (0.70 s). The reason for the difference isn't known. Use the shorter schedule for a cutoff in the first 2 s of thrust and the longer one after that (Tuned).

**Delays and spreads** (Tuned). First thrust comes 0.3 s after the command for a pump-fed engine and 0.05 s for a pressure-fed one. The time to 90% varies by 5% from engine to engine (PRP-M18) and by another 0.03 s, one standard deviation, from start to start. Take 0.3 s from start to start for an expander: four first starts on a stand took 1.43 to 2.26 s to reach 42% of their pressure [19]. Part of that comes from different conditions at the inlet. The shutdown impulse varies by 5% between engines and 2% between shutdowns, and each engine carries its own value.

Pressure-fed engines have no shaft and follow $\dot p_c=(p_{c,cmd}-p_c)/\tau$ with $\tau$ = 0.05 s below 1 kN and 0.15 s above. Electric pumps use $\tau$ = 0.25 s.

**Readings between tank and chamber.** An injector manifold shows $p_c$ plus the rated drop times $m^2$. A pump's outlet shows its inlet pressure plus $1.25E-0.25m^2$ times its own rated rise, so each side has its own. The turbine inlet goes to the $T_t$ of PRP-M5 with a lag of 0.3 s (Tuned), 666 K on 76% peroxide.

**Throttle and mixture.** The controller drives $u_t$ toward $\epsilon_c+J$ at up to 100% per second, where $\epsilon_c$ is commanded minus actual $p_c/p_{c,r}$ and $\dot J=2\epsilon_c$ per second, starting from the current $u_t$. $u_t$ stays between 0.05 and 1.1, and $J$ stops integrating while $\epsilon_c$ pushes past either limit. Until Mainstage the valve follows the table of start sequences, and there the controller takes over once the engine is asked for another pressure than the rated one. An engine that is never asked for one keeps its valve at 1, and its pressure follows its inlets. From a flame-out or a stop command on, the controller moves nothing: the valve stays where it is until something closes it. At a stop it closes from where it stands, at the rate that takes a full one from 1 to 0 in its time (Tuned). At $u_t$ = 1.1 the pressure settles at 1.07 of rated, the highest an engine can be asked for. Steps between 40% and 100% settle within 5% in 1.1 to 3.3 s, with at most 9% overshoot. A second valve trims mixture ratio within ±10%. Without trim, $MR$ follows $\sqrt{\rho_o\Delta p_o/(\rho_f\Delta p_f)}$.

```mermaid
stateDiagram-v2
    [*] --> Off
    Off --> Chilldown: cryogenic engine, command
    Off --> Ready: storable engine
    Chilldown --> Ready: pump metal within 30 K of boiling point
    Ready --> Ignition: start command, inlets within limits, igniter left
    Ignition --> Spool: chamber lit
    Ignition --> Shutdown: not lit in 1 s
    Spool --> Mainstage: thrust above 90%
    Spool --> Shutdown: limit exceeded or 8 s
    Mainstage --> Shutdown: command or limit
    Spool --> FlameOut: a tank dry
    Mainstage --> FlameOut: a tank dry, or m below 0.05
    FlameOut --> Shutdown: command, limit, or peroxide used up
    Shutdown --> Off: valves shut, both flows below 0.1%
```

**Ignition.** Storable propellants light on contact. Spark torches can relight without limit, cartridges of triethylaluminum–triethylborane or pyrotechnics once each. The Redstone lit in two steps: oxygen under gravity and alcohol under tank pressure burned at the igniter, and when that flame burned through a link, the main alcohol and peroxide valves opened [9]. Give such an ignition stage 5% of rated flow for 1 s (Tuned). Unburned propellant $m_u$ gathered before ignition burns at once, with a pressure spike $\Delta p=m_uR_gT_c/V_c$, with the gas of PRP-M2. It falls out of the nozzle with a time constant of 0.12 s (Tuned), so at 5% of rated flow the first engine gathers at most 0.27 kg. An igniter that comes 0.06 s after the propellant makes a spike of 1.5 times rated pressure, enough to burst a conventional chamber. A sturdy one holds until about 0.075 s.

**A limit stops the engine only if the running procedure watches it.** In the diagram "limit" means that. An engine without such a rule runs on until something breaks or a tank is dry. A dry tank puts out the flame, but the valves stay open until a command or a rule closes them, and a peroxide turbine is likely to burst first.

**Failed starts** follow from exposure, in document 10's form for a hazard: each start adds to a running sum, and the fault comes when the sum reaches a hidden limit fixed at build. All values are Tuned.

| Fault | Added per start | Multiplied by |
|---|---|---|
| No ignition | 10⁻⁴; 5 × 10⁻⁵ for pressure-fed engines | 10 if an inlet is outside its limits; 10 if pump metal is over 30 K above the boiling point |
| Turbopump damaged at start | 10⁻⁴; none for pressure-fed engines | $\min(100,(Y_{req}/Y)^4)$ below the suction requirement of PRP-M8; 10 if gas at the inlet exceeds 2%; $1+10D$ for wear |

**Chilldown.** Pump and line metal of mass $m_w$ cools with bleed flow $\dot m_b$, using 70% of the vapor's warming (Tuned), and takes up heat from the air at $h_a$ watts per kelvin:

$$m_w c_w\frac{dT_w}{dt}=h_a(T_{air}-T_w)-\dot m_b\min\left(1,\frac{T_w-T_{sat}}{5\text{ K}}\right)\left[h_{fg}+0.7 c_{p,v}(T_w-T_{sat})\right]$$

The middle factor stands for metal so close to the boiling point that part of the flow stays liquid. The first engine has $m_w$ = 40 kg, $c_w$ = 420 J/(kg K) and $h_a$ = 6 W/K. It bleeds 0.15 kg/s of oxygen until the metal is within 30 K of the boiling point, and then 0.04 kg/s to keep it cold. These five are Tuned, and no source for a pump of this size was found. At 285 K the pump then needs 66 s and 10 kg of oxygen. With 72 kg of metal it would need 120 s. For another engine scale the metal, both bleeds and $h_a$ with the rated oxygen flow, which is 25.4 kg/s here, so that the time stays the same.

### PRP-M8 Inlet conditions, settling and depletion

**F1, Established.** A pump needs its inlet pressure to exceed vapor pressure by a margin (net positive suction). Here $Y_{req}$ is the margin at which cavitation has taken about 2% of the pump's head. Speed $\omega$ is in rad/s and volume flow $Q$ in m³/s. The suction specific speed $S$ is in rpm, gallons per minute and feet, and dividing it by 2733 gives SI:

$$Y_{req}=\left(\frac{\omega\sqrt{Q}}{S/2733}\right)^{4/3}\ \text{J/kg},\qquad Y=\frac{p_{in}-p_v}{\rho}\ge Y_{req},\qquad p_{in}=p_{tank}+\rho a h-\Delta p_{line}$$

| Pumps | $S$, oxygen | $S$, fuel |
|---|---|---|
| 1950s, without an inducer (Redstone A-7) [42] | 28,000 | alcohol 11,000 |
| Later, with an inducer (H-1; F-1; J-2) [42] | 35,000; 40,000; 54,000 | RP-1 25,000; 34,000; hydrogen 98,000 |
| Default for a new design with an inducer | 35,000 | RP-1, alcohol and storables 25,000, hydrogen 98,000, methane 35,000 (Tuned) |
| Same, without an inducer | 28,000 | 11,000, hydrogen 40,000 (Tuned) |

Real engines were given 1.1 to 1.7 times this margin at the inlet. The F-1's oxygen pump, at 5,490 rpm and 1,800 kg/s, needs 181 J/kg. That is 206 kPa above vapor pressure, or 309 kPa at the inlet, and the engine's rated inlet pressure was 448 kPa [42]. An engine of 93 kN with an A-7 class turbopump at 10,000 rpm needs 43 kPa above vapor pressure for its oxygen and 114 kPa for its alcohol. That is 144 and 120 kPa at the inlets, so both tanks need some pressure.

**Speed of a new design.** The player names the lowest inlet pressure, up to half of $p_c$. The pump then runs as fast as three limits allow (Tuned):

$$\omega=\min\left[\left(\frac{p_{in}-p_v}{1.3\,\rho}\right)^{3/4}\frac{S/2733}{\sqrt{Q}},\quad n_s\frac{(\Delta p_p/\rho)^{3/4}}{\sqrt Q},\quad 100{,}000\ \text{rpm}\right]$$

- The first keeps 1.3 times the needed suction margin at the lowest inlet pressure. An inlet at or below the vapor pressure allows no pump at all.
- The second is the shape of the wheel. $\Delta p_p$ is what the pump adds at rated inlets, and the specific speed $n_s$ is at most 1.0, or 0.35 for hydrogen. The highest in the tables of [42], at 70% efficiency, are 0.94 for the oxygen pump of the RS-25 and 0.35 for the hydrogen pump of the J-2. Without this limit hydrogen, which hardly cavitates, would allow speeds no pump can reach.
- The third is from memory: the fastest hydrogen pump that we know of, the Vinci's, turns at about 90,000 rpm.

Pumps on one shaft take the lowest of their speeds. On separate shafts, or with a gear between them, each takes its own. By these limits the J-2's pumps may turn at 11,300 and 29,400 rpm. The real hydrogen pump turned at 27,130 [42]. For a small hydrogen engine or one of high pressure the limits are too generous. They allow 70,000 to 90,000 rpm where the RL10 has 30,250, and twice the speed of the RS-25, because real pumps there have several wheels, each held back by the speed of its rim. The model leaves this out. The mass hardly notices, since the reference pump turns just as fast. An inducer costs work and no mass, since its few percent are inside the error of PRP-M4's rule. At 10,000 rpm the first engine needs 1.57 bar of oxygen and 1.54 bar of alcohol. With 1.5, 2, 2.5 and 3 bar at both inlets it may turn at 9,000, 12,200, 14,500 and 15,300 rpm. Low pressure makes a light tank and a heavy, slow turbopump (PRP-M4).

$a$ is acceleration along the tank, $h$ the liquid depth above the pump, and $\Delta p_{line}=5\dot m^2/(2\rho A_{line}^2)$ for a line of cross-section $A_{line}$ (Tuned). Below the requirement, pump head is multiplied by $1-1.7(1-Y/Y_{req})$, reaching zero near 40% of the requirement, and wear rises tenfold (Tuned). $Y_{req}$ takes the present speed and flow. More flow means a higher requirement and less head, so exactly one flow fits. Find it with 30 halvings between 0 and the flow at full head. If both pumps are short, the lower of the two head factors counts. A slower pump needs less, so the first engine loses its pressure gently: at 80, 60, 40 and 20% of the rated need it settles at 88, 73, 55 and 33% of rated pressure, if only the vapor pressure has risen. Where the tanks have lost their pressure, $p_{in}$ in PRP-M7 is lower too, and it settles at 86, 71, 53 and 31%. The flame goes out only when almost nothing is left. Swallowed gas above 2% by volume also stops the pump.

**Boost pumps** cut the main pump's requirement by 75%, so in the first limit above $S$ counts 2.83 times. They weigh 45% of the reference pump (Tuned), which is the 0.45 in PRP-M4. They pay where the lowest inlet pressure is low. For an engine of 1 MN at 100 bar they save 11% of its mass at 1.3 bar, 7% at 1.5 and 3% at 2, break even near 3 bar and cost 4% at 4. Pumps as small as the first engine's reach the second limit sooner. There they save 13 kg at 1.3 bar, cost 2 kg at 1.5 and 12 kg at 2.

**Inlet gain**, on by default for every booster engine. In PRP-M7, 5% of rated $p_c$ more at the inlet raises flow by 2.2%, which matters on a tall first stage. It is too strong for the F-1. On [Apollo 11](missions/apollo-11.md) it raises first-stage flow by 3.3% between release and center cutoff, where the flight showed 1.6%, so cutoff comes 1.2% early. Without the gain cutoff comes 0.4% late. For its pogo margin, document 03 receives this gain and the gas volume at each pump inlet, $V_b=0.1D_{line}^3 Y_{req}/Y$ (Tuned), plus any accumulator's.

**Launch-day conditions** are named uncertain inputs of every flight. At fixed turbine power a pump's flow follows density to the power 2/3, so 1 K more in the oxygen cuts its flow by 0.28%, and 5 K more in RP-1 cuts fuel flow by 0.31% (thrust −0.19% and −0.09%). Specific impulse barely moves. Use a spread, one standard deviation, of 0.7 K in oxygen, 5 K in fuel and 2% in tank pressure (Tuned). Together they move thrust by about 0.2%, so they explain less than half of the 0.5% by which thrust and flow moved together on eight Saturn V flights ([15](15-prediction-and-explanation.md)).

**Settling.** Moving floating liquid to the outlet takes $t_{settle}=5\sqrt{2L/a}$ for tank length $L$ (Tuned). Over 10 m, 0.001 m/s² takes 707 s and costs 0.7 m/s. A start at an earlier time $t$ draws in gas at a volume fraction of $1-t/t_{settle}$. Tanks with screens or diaphragms skip settling.

**Depletion.** A draining outlet pulls gas in once the liquid above it is shallower than

$$h_{pt}=0.69\left(\frac{Q^2}{a}\right)^{1/5}$$

(Lubin and Springer [51], as quoted in [62], for a flat bottom, a wide tank and a small outlet), halved by a sump or anti-vortex vanes (Tuned). Below that depth the gas share is $1-h/h_{pt}$, so a pump stops almost at once. The flame goes out with it. What the shaft does then is in PRP-M7: with a peroxide turbine it races (F03), held back only by the pump that still has liquid, and with any other it runs down. The liquid below $h_{pt}$ and in the feed line is the unusable residual. One F-1 oxygen inlet at 3.5 $g_0$ gives 0.41 m.

### PRP-M9 Throttling and chug

**F1, Established.** Chug is a slow oscillation between chamber and feed system, which starts when the injector pressure drop is too small a share of chamber pressure. With chamber filling time $\Theta=L^{\ast}c^{\ast}M_c/(R_uT_c)$ and combustion delay $\tau_b$, with the gas of PRP-M2, solve $\omega\tau_b+\arctan(\omega\Theta)=\pi$ by 60 bisections, then

$$\left(\frac{\Delta p_{inj}}{p_c}\right)_{min}=\frac1{2\sqrt{1+(\omega\Theta)^2}}$$

| $\Theta/\tau_b$ | 0.5 | 1 | 2 | 4 |
|---|---|---|---|---|
| Needed $\Delta p/p_c$ | 0.329 | 0.221 | 0.131 | 0.072 |
| Frequency × $\tau_b$ | 0.364 | 0.323 | 0.292 | 0.273 |

Default $\tau_b$ is 0.6 ms for two liquids, 0.25 ms for gas and liquid, and 0.05 ms for two gases (Tuned), divided by $(p_c/70)^{0.5}$ with $p_c$ in bar.

With fixed orifices $\Delta p/p_c$ falls in proportion to throttle, while the need rises as combustion slows. The lowest throttle is where the two meet (40 bisections), or where the flow separates if that comes first. The worked example needs 0.104 at full thrust, and with a rated drop of 0.20 it can throttle to 63%. A pintle injector changes its orifice area and holds the drop nearly constant, which allows 10:1. Below the limit, thrust oscillates by ±10% at the frequency above and damage builds in document 10. The frequency is mostly faster than a record of 100 readings a second can follow, so the swing isn't stepped. Every sample of a reading holds the lowest and the highest value since the sample before.

### PRP-M10 High-frequency instability index

**F1, Tuned.** Chambers ring at $f=\alpha a_c/D_c$ with sound speed $a_c$, chamber diameter $D_c$, and $\alpha$ = 0.586 (first tangential), 0.972 (second tangential) and 1.220 (first radial). An injector can drive frequencies up to about $St V/d$, where $d$ is the diameter of the fuel holes and $V$ the fuel flow over their area, which is $0.8\sqrt{2\Delta p/\rho_f}$ for drilled holes (Tuned), and $St$ is 0.1 for elements that strike like on like and 0.2 for unlike [3]. The index compares the two:

$$S=\frac{St V/d}{k_d \alpha_{1T} a_c/D_c},\qquad \lambda_{HF}=\frac{0.05}{1+e^{-(S-0.6)/0.04}}\ \text{per second}$$

$k_d$ is 1.0 for a plain chamber, 2 with baffles, 1.5 with acoustic cavities and 3 with both. The hazard $\lambda_{HF}$ applies at mainstage, triples during starts, and is divided by 10 for each completed series of deliberate-disturbance tests, up to two. A plain chamber can't complete a series: no F-1 injector recovered from a test bomb without baffles [10]. Coaxial elements and pintles are given $S$ = 0.3 (Tuned), whatever their size, and $k_d$ doesn't lower it. Document 10 adds the hazard up against a hidden limit fixed at build.

The constants were set on the F-1's test history [10]. Its early injectors score 1.87 plain and 0.85 with baffles, which gives a 45% chance of instability in a 12 s test (assumed length). In 44 early tests, 20 were unstable. The flight-rating injector scores 0.30, which predicts 0.3 cases in the 11,040 s it ran without one. These scores use the published velocities of the fuel, 23.2 m/s for the flight-rating injector at a drop of 1,975 kPa and 17.1 m/s for the flight injector at 655 kPa. That is only 0.33 and 0.43 of $\sqrt{2\Delta p/\rho_f}$, not the 0.8 that a drawn engine gets. By the 0.8 these two would score 0.72 and 0.33 in place of 0.30 and 0.18. A drawn engine is thus judged about twice as strictly as the F-1. We keep the 0.8 (Tuned), because for a player's drilled holes it is the usual value. One engine family set the scale, so the index is a rule for the game, not a prediction for a real engine. In 150 s, 0.4% of engines go unstable at $S$ = 0.3, 5% at 0.4, 43% at 0.5 and 98% at 0.6, before any test series.

Fine orifices mix better but raise $S$. For like-on-like and unlike elements they add $0.01\log_2(5/d)$ to $\eta_{c^{\ast}}$ ($d$ in mm, within ±0.01). For coaxial elements and pintles, whose $S$ is fixed, the size of the holes changes nothing. Other choices are priced as follows (Tuned). The first engine has like-on-like elements and nothing else.

| Choice | Gain | Cost |
|---|---|---|
| Unlike elements instead of like-on-like | $\eta_{c^{\ast}}$ +0.01 | $St$ doubles; $h_g$ is 1.1 times as high from the injector to the throat (PRP-M6) |
| Coaxial elements | $S$ = 0.3 without baffles | Only if one of the propellants enters as a gas |
| Pintle | $S$ = 0.3 without baffles; throttles deeply (PRP-M9) | $\eta_{c^{\ast}}$ −0.015 |
| Baffles | $k_d$ 2 | $\eta_{c^{\ast}}$ −0.005; 3% of engine mass |
| Acoustic cavities | $k_d$ 1.5 | 1% of engine mass; film fraction $f$ +0.02 |

The worked example rings at 1,976 Hz. Like-on-like 5 mm orifices give $S$ = 0.79 plain and 0.26 with baffles and cavities.

### PRP-M11 Wear and life

**F1, Tuned.** Each engine carries one damage number $D$, passed to HEALTH. It starts at 0 and reaches 1 at the end of the design life:

$$D=\sum_{starts}\frac1{N_r}+\int\frac{1}{L_r}\left(\frac{p_c}{p_{c,r}}\right)^{8}\exp\left(\frac{T_t-T_{t,r}}{25 \text{K}}\right)dt$$

$N_r$ and $L_r$ are the design life in starts and seconds: 5 and 2,000 for expendable engines, 50 and 25,000 for reusable ones, 1,000 and 25,000 for small storable engines. A turbine designed to run hotter than 750 K in oxygen-rich gas, or than the gas-generator or 900 K burner values of PRP-M5 in fuel-rich gas, halves $L_r$ for each 50 K. For engines without a turbine, drop the temperature term. Refurbishment lowers $D$ but never below 20% of what had built up. Wear also costs performance: $\eta_{c^{\ast}}$ drops by $0.01D$ and pump efficiency by $0.05D$.

**Vibration reading** (Tuned). A sensor on the turbopump shows $10\,m$ in $g_0$ rms, with $m$ the flow over rated. It rises evenly to five times that over the last tenth of the bearing's hidden life, while $D$ goes from $0.9X^{\ast}$ to $X^{\ast}$ (FLR-M2 in document 10). That is how a worn bearing shows itself (F01). The median engine gets there at $D$ = 2.9, one in a hundred before 1. The turbine's inlet temperature shows nothing, because its gas is made before it reaches the turbine. Chug adds a tone at its own frequency, whose amplitude $a_{ch}$ is 10% of thrust over engine mass, in $g_0$. A jet that separates inside the nozzle doubles the reading. High-frequency instability raises it ten times. The gauge and the record show rms values over 0.1 s, so the tone adds as $\sqrt{r^2+a_{ch}^2/2}$ to the rest $r$. Bearing temperature is not modeled.

### PRP-M12 Thrust vector control actuators

**F2, Established response, Tuned vane drag and wear.** Document 05 commands an angle $\delta_c$. Each axis follows a second-order response with natural frequency $\omega_a$ and damping 0.7, clamped in rate and travel:

$$\ddot\delta=\omega_a^2(\delta_c-\delta)-1.4 \omega_a\dot\delta,\qquad |\dot\delta|\le\dot\delta_{max},\qquad|\delta|\le\delta_{max}$$

| Type | $\delta_{max}$ | $\dot\delta_{max}$ | $\omega_a$ |
|---|---|---|---|
| Large booster engine | 6° | 5°/s | 20 rad/s |
| Reusable or landing engine | 10° to 15° | 15°/s | 30 rad/s |
| Upper-stage engine | 4° | 5°/s | 25 rad/s |
| Slow trim gimbal (Moon lander type) | 6° | 0.2°/s | 2 rad/s |
| Solid motor flexible joint | 8° | 5°/s | 20 rad/s |
| Vernier engine, one hinge | 45° | 30°/s | 20 rad/s |
| Jet vane | 15° | 60°/s | 30 rad/s |

Tuned to typical hardware (unconfirmed). Thrust acts along the deflected axis at the gimbal point. Actuator power is $1.5 |\tau_h\dot\delta|$ with hinge torque $\tau_h=0.01FR_t+\tfrac13m_{eng}L_e^2\ddot\delta+F_{side}L_e$, where $L_e$ is the distance from gimbal to nozzle exit (coefficients Tuned). Loss of power freezes or centers the nozzle, as designed.

**Jet vanes**, usually four at the nozzle exit, steer early missiles. For one vane of area $A_v$ at angle $\delta$ in radians:

$$q_e=0.6p_eM_e^2,\qquad F_{lift}=q_eA_v\frac{4\delta}{\sqrt{M_e^2-1}},\qquad F_{drag}=q_eA_v\left[0.05+\frac{4\delta^2}{\sqrt{M_e^2-1}}\right]$$

On the Redstone, whose jet leaves at 1.25 bar and Mach 2.45, four vanes of 0.03 m² (assumed) cost 0.7% of thrust, and a pair turned 10° gives a side force of 2.3%. The real Redstone climbed as if about 5% of its thrust were lost ([reconstruction](missions/suborbital-mercury-redstone-3.md)). The vanes explain little of that, and the rest is unexplained. Opposed vanes roll the vehicle. A carbon vane loses 10% of its area per minute (Tuned).

### PRP-M13 Clusters

**F2, Established.** Every engine has its own state, and forces are added in fixed engine order. Engines sharing a feed line share its pressure drop, computed from the previous step's total flow. Plume interaction, under 1% of thrust at sea level (unconfirmed), is left out. Staggering starts by 20 to 100 ms limits the load step. A failed engine's flow and gimbal stop, and the others can use its propellant only if the design includes cross-feed.

### PRP-M14 Solid motors

**F2, Established.** The grain burns normal to its surface at a rate set by pressure and temperature. The states are burned distance $w$, pressure $p$, grain temperature $T_g$ (from document 06), throat area and damage:

$$\dot w=a p^{ n},\quad a=a_0 e^{\sigma_p(T_g-T_0)},\qquad p_{eq}=\left(\frac{\rho_p a A_b(w) c^{\ast}}{A_t}\right)^{1/(1-n)},\qquad \dot p=\frac{p_{eq}-p}{\tau_c},\quad \tau_c=\frac{V(w) c^{\ast}}{(1-n)A_tR_gT_c}$$

$T_0$ = 289 K, and $a_0$ is found from the tabulated rate at 4.31 MPa, all in SI units. For $\gamma$ = 1.14, $R_gT_c=0.405 c^{\ast2}$. Step with 20 ms, taking the exact exponential for $p$. At ignition, ramp $A_b$ from zero over 0.3 s for flame spread (Tuned). The burning area $A_b(w)$ and free volume $V(w)$ are tables of 128 points made when the grain is designed. For $N$ cylindrical segments of outer diameter $D$, bore $d$ and length $L$ with both ends burning:

$$A_b=N\left[\pi(d+2w)(L-2w)+\tfrac{\pi}{2}\left(D^2-(d+2w)^2\right)\right]$$

Star, finned and slotted grains use a two-dimensional distance map of the cross-section on a 1 mm grid, computed offline and multiplied by the segment length. Require $n<0.7$; above it pressure runs away. Segments should have webs within 2% of each other.

| Property | PBAN with aluminum | HTPB with aluminum |
|---|---|---|
| Density $\rho_p$, kg/m³ | 1757 | 1800 |
| Rate at 4.31 MPa (625 psi), mm/s | 9.35 [11] | 9.0 |
| Exponent $n$ | 0.35 | 0.32 |
| $c^{\ast}$, m/s | 1541 | 1560 |
| Pressure sensitivity $\sigma_p/(1-n)$, per K | 0.0020 | 0.0018 |

Values without a source are unconfirmed. Thrust is $F=0.96 C_{F,v}(\varepsilon) pA_t-p_aA_e$, with the vacuum coefficient $C_{F,v}$ from ideal-gas relations at $\gamma=1.14$. The 0.96 covers all nozzle losses (Tuned). Throat erosion is 0.1 to 0.3 mm/s (Tuned to motor size). Only thrust-termination ports can stop the motor.

**Fixed small motors**, for escape, retrofire and separation, need no grain model. Give each a thrust curve: a rise to full thrust in 0.10 s, constant thrust, and a fall over 10% of the burn (Tuned). The Apollo tower jettison motor reached 90% of its thrust 0.09 to 0.13 s after the command [50]. Propellant mass is impulse over $Ig_0$ with $I$ = 230 s (Tuned). Spreads follow PRP-M18.

| Mercury motor | Thrust, sea level or vacuum | Burn | Source |
|---|---|---|---|
| Escape, one motor with three nozzles | 231 kN | 0.78 s | [48] |
| Escape tower jettison | 3.5 kN | 1.3 s | [48] |
| Retrofire, three, fired 5 s apart | 4.45 kN each | 10 s each | [49] |
| Separation from the booster, three | 1.78 kN each | 1 s | [49] |

### PRP-M15 Hybrid motors

**F2, Established, flown on suborbital craft only.** Fuel regresses with oxidizer flux $G=\dot m_{ox}/A_{port}$ in kg/(m² s): $\dot r=a (G/10)^n$ in mm/s. HTPB with oxygen uses $a$ = 0.146, $n$ = 0.681, and paraffin with oxygen 0.488 and 0.62 (unconfirmed, to be checked in [18]). Port radius $r$ is the state. Fuel flow is $\rho_f2\pi rL\dot r$ per port, so mixture ratio drifts as the port opens. Paraffin uses the LOX/RP-1 table. The chamber follows PRP-M2 without film, with combustion efficiency 0.95 (Tuned). Oxidizer flow throttles it down to 20%. Limits are $G<700$ kg/(m² s), above which the flame can blow out, and $\Delta p_{inj}/p_c>0.2$.

### PRP-M16 Small thrusters

**F1, Established.** Vacuum specific impulse is an ideal value times a Tuned efficiency.

| Type | Ideal $I$, s | Efficiency | Notes |
|---|---|---|---|
| Cold nitrogen | 76.0 | 0.92 | 293 K, $\varepsilon$ = 50 |
| Cold helium | 176.0 | 0.92 | Leaks, needs heavy tanks |
| Hydrogen peroxide, 90% / 98% | 171 / 187 | 0.93 | $T_c$ 1020 / 1223 K, $\varepsilon$ = 50; Mercury's attitude jets |
| Hydrazine, 40 to 60% of ammonia broken down | 247 to 237 | 0.93 | $T_c$ 1341 to 1184 K |
| N2O4/MMH, 10 to 500 N | from table | 0.87 | Delivers 280 to 310 s |

Pulses shorter than a step act as an impulse at their true time: $J=F(t_{on}+t_{close}-t_{open})$, with valve delays of 5 to 15 ms. Each jet carries a minimum on-time: 10 ms up to 25 N, 20 ms up to 500 N and 40 ms for peroxide jets, with a 5% spread in impulse at the minimum (Tuned). Short pulses are less efficient: $I_{pulse}=I(1-0.4e^{-t_{on}/0.05 \text{s}})$ (Tuned). Catalyst beds below 390 K lose life on each cold start, counted in HEALTH.

### PRP-M17 Tanks, pressurization, boil-off and transfer

**F2, Established equations, Tuned coefficients.** Each tank of volume $V$ has a gas zone (ullage) at one temperature $T_u$ holding pressurant $m_g$ and vapor $m_v$, a warm surface layer at $T_s$ with mass $m_s$, and bulk liquid at $T_l$ with mass $m_l$. With $c_{v,v}=c_{p,v}-Z_vR_v$ and gas energy $E_u=(m_gc_{v,g}+m_vc_{v,v})T_u$:

$$V_u=V-\frac{m_l+m_s}{\rho_l},\qquad p=\frac{(m_gR_g+Z_vm_vR_v)T_u}{V_u},\qquad T_i=T_{sat}\left(\frac{Z_vm_vR_vT_u}{V_u}\right)$$

$$\dot q_{u}=h_iA_i(T_u-T_i),\qquad \dot q_s=h_sA_i(T_i-T_s),\qquad \dot q_b=h_bA_i(T_s-T_l)$$

$$\dot m_{ev}=\frac{\dot q_u-\dot q_s}{h_{fg}+c_{p,v}(T_x-T_0)-c_l(T_s-T_0)-(p-p_0)/\rho_l},\qquad T_x=\begin{cases}T_i&\text{evaporating}\\T_u&\text{condensing}\end{cases}$$

$$\dot E_u=\dot m_gc_{p,g}T_{gas}+\dot Q_u-\dot q_u+\dot m_{ev}c_{p,v}T_x-\dot m_{vent}c_{p,u}T_u-p\dot V_u,\qquad \dot V_u=\frac{\dot m_{out}+\dot m_{ev}}{\rho_l}$$

$$m_sc_l\dot T_s=f_s\dot Q_l+\dot q_s-\dot q_b-\dot m_{ev}c_l(T_s-T_l),\qquad m_lc_l\dot T_l=(1-f_s)\dot Q_l+\dot q_b$$

$$\dot m_l=-\dot m_{out}-\dot m_{ev},\qquad \dot m_v=\dot m_{ev}-y_v\dot m_{vent}$$

The interface sits at the saturation temperature $T_i$ of the vapor's partial pressure. $T_0$ is the boiling point at $p_0$ = 1 atm, where $h_{fg}$ is taken. With this denominator, total energy balances to rounding. $Z_v$ is 0.968 for oxygen vapor and 0.905 for hydrogen. $A_i$ is the surface area, $y_v$ the vapor's mass share of the gas, and $\dot Q_u$, $\dot Q_l$ are heat to gas and liquid from document 06. During filling $\dot m_{out}$ is negative and the bulk also gains $\dot m_{in}c_l(T_{in}-T_l)$. The layer keeps the mass $m_s=\rho_lA_i\times0.05$ m, refilled from the bulk, and merges with the bulk when less than that remains.

| Tuned coefficient | Free fall | At rest under weight | Under thrust | Mixer on |
|---|---|---|---|---|
| Gas to surface $h_i$, W/(m² K) | 5 | 30 | 30 | 30 |
| Surface to layer $h_s$ | 20 | 100 | 100 | 500 |
| Layer to bulk $h_b$ | 2 | $k_l/0.05$ m: 2 for hydrogen, 3 for oxygen | 10 | 500 |
| Share of the liquid's wall heat rising to the layer $f_s$ | 0.2 | 0.3 | 0.5 | 0 |

"At rest under weight" is a tank on a pad, a stand or a surface from which no pump draws. Nothing stirs it, so heat gets through the layer only by conduction, with $k_l$ the liquid's conductivity. The 0.3 is fitted to a closed hydrogen tank of NASA that was 83% full [20]. For the same tank 49% full the pressure then rises at the measured rate within 8%, and 29% full it rises 20 to 28% too slowly (PRP-V18). These count as fits too, because we saw them when we chose the 0.3. The authors say that the runs at 29% may not have been quite steady. Over whole tests of 13 to 98 hours the rise ends between 20% too small and 24% too large. The coefficients under thrust are for an engine that draws from the tank. For a tank at rest they would be 5 to 65% too slow. Neither they nor those of free fall have been compared with a flight yet.

When the bulk is warmer than the layer it turns over, so $h_b$ is then at least 500. Slosh of amplitude $\zeta$ in a tank of radius $R$ (from document 03) multiplies $h_i$ and $h_s$ by $1+20\zeta/R$ (Tuned), which can collapse tank pressure. The warm layer is drawn last.

Step explicitly at 20 ms, carrying layer and bulk as energies. The regulator supplies $\dot m_g=(p_{set}-p)V_u/(R_gT_{gas}\cdot0.1 \text{s})$, between zero and the orifice limit. The vent opens at its set pressure and passes choked flow. In self-pressurized tanks the pressurant is propellant vapor and $m_g$ stays zero. Expelling oxygen at 3 bar takes 1.09 times the ideal helium mass $pV/(R_gT_{gas})$ at 300 K and 1.16 times at 500 K.

**Pressurant bottle.** Helium of mass $m$ in a bottle of volume $V_B$ at temperature $T$, with wall temperature $T_w$ and wall conductance $hA$:

$$p=\frac{mR_gT}{V_B-mb},\quad b=0.00295\ \text{m³/kg [4]},\qquad \frac{d(mc_vT)}{dt}=hA(T_w-T)-\dot m_g\left(c_vT+\frac{pV_B}{m}\right)$$

The wall cools by the same heat. At 300 bar and 293 K the bottle holds 43 kg/m³. Emptied quickly to 20 bar, it delivers 78% of its helium and ends at 99 K. Once bottle pressure falls to 1.1 times the regulator setting (Tuned), the tank is in blowdown: its gas expands, tank pressure falls, and thrust follows PRP-M5.

**Boil-off.** At constant pressure $\dot m_{vent}=\dot Q/h_{fg}$. A vent pushes with $\dot m_{vent}u^{\ast}(1+1/\gamma)$, where $u^{\ast}=\sqrt{2\gamma R_gT/(\gamma+1)}$ is the speed of sound in its throat: 59 s of specific impulse for hydrogen at 25 K. Opposed vents cancel, and others change the orbit during a coast. Pressurant and vapor left aboard count as mass. A 100 m³ hydrogen tank, 90% full and taking 200 W, loses 38.7 kg or 0.61% per day. Sealed in free fall, it climbs from 1.0 to 1.72 bar in 1.2 days, with a layer 1.6 K warmer than the bulk, or in 6.8 days with a mixer.

**Transfer in orbit** (Studied for large cryogenic tanks): settle or use screens, chill the receiver, fill, top off. Flow is $\dot m=0.8A\sqrt{2\rho \Delta p}$ or pump-limited. Chilling 1,000 kg of aluminum from 293 K takes 54 kg of hydrogen, 195 kg of methane or 473 kg of oxygen when 70% of the vapor's warming is used. The receiver can stay sealed below its relief pressure.

**Liquid properties.** The game reads nine liquids from [oracles/stand](../../oracles/stand/README.md): oxygen, hydrogen, methane, nitrogen, 75% ethanol, RP-1, and peroxide of 98%, 90% and 76%. Five more are in [oracles/orbit](../../oracles/orbit/README.md): nitrogen tetroxide, hydrazine, MMH, UDMH and Aerozine-50. Each file gives density, vapor pressure, latent heat, heat capacity, conductivity and viscosity on an even grid of temperature, with its sources and how far to trust it.

Vapor pressure and latent heat of the pure fluids also follow short formulas, with $X=1-T_1/T$:

$$\ln\frac{p_v}{1\,\mathrm{atm}}=c_1X+c_2X^2+c_3X^3,\qquad h_{fg}=h_1\left(\frac{T_c-T}{T_c-T_1}\right)^n$$

| Fluid (fitted to [4]) | $T_1$, K | $c_1$, $c_2$, $c_3$ | $T_c$, K | $h_1$, kJ/kg | $n$ |
|---|---|---|---|---|---|
| Oxygen | 90.188 | 9.445, −0.637, 0.226 | 154.60 | 213.1 | 0.316 |
| Hydrogen, all para | 20.271 | 6.006, 1.054, 0.929 | 32.938 | 446.1 | 0.230 |
| Methane | 111.667 | 9.178, −0.502, 1.036 | 190.564 | 510.8 | 0.332 |
| Nitrogen | 77.355 | 9.100, −0.681, 1.206 | 126.192 | 199.2 | 0.354 |
| Pure ethanol | 351.57 | 13.872, −2.393, −1.425 | 514.71 | 849.6 | 0.357 |

From 0.15 to 8 bar they hold within 0.5% in pressure and 1.5% in latent heat, or 9% for hydrogen. Where they differ from a file, the file counts.

Liquid oxygen at 70, 90, 100 and 120 K has a viscosity of 372, 196, 153 and 97 µPa s and conducts 0.180, 0.151, 0.137 and 0.107 W/(m K). Its heat capacity is 1,699 J/(kg K) at 90 K and 2,021 at 125 K, and its density falls by 5.0 kg/m³ per kelvin near 90 K [4].

**75% ethanol with water** by mass is the first engine's fuel and coolant. Near room temperature its density and viscosity are measured, and its heat capacity and conductivity come from a published correlation. Beyond, they follow mixing rules on the pure liquids, corrected by what the measurements showed (italics). Vapor pressure is calculated from the pure liquids with van Laar's correction. It agrees with measurements within 3.2% from 309 to 424 K and within 1.5% above 320 K [57]. The mixture boils at 353, 426, 446, 456, 469 and 476 K at 1, 10, 16, 20, 26 and 30 bar. Latent heat is 1.21 MJ/kg at 353 K.

| $T$, K | 273 | 293 | 313 | 333 | 353 | 393 | 433 |
|---|---|---|---|---|---|---|---|
| Vapor pressure, kPa | 1.6 | 5.6 | 17.1 | 44 | 102 | 401 | 1,180 |
| Density, kg/m³ [46] | *870* | 856 | 838 | 820 | *802* | *761* | *708* |
| Heat capacity, J/(kg K) [46] | *3,140* | 3,250 | 3,390 | 3,520 | *3,690* | *4,090* | *4,540* |
| Conductivity, W/(m K) [46] | *0.221* | 0.221 | 0.220 | 0.219 | *0.218* | *0.214* | *0.208* |
| Viscosity, mPa s [47] | 4.2 | 2.2 | 1.3 | 0.82 | *0.55* | *0.29* | *0.17* |

**RP-1 and peroxide**, from the same files ([52] to [56], [66]):

| | RP-1, 293 K | RP-1, 400 K | RP-1, 500 K | Peroxide 98%, 293 K | Peroxide 90%, 293 K | Peroxide 76%, 293 K |
|---|---|---|---|---|---|---|
| Vapor pressure | 64 Pa | 12.5 kPa | 170 kPa | 0.21 kPa | 0.31 kPa | 0.53 kPa |
| Density, kg/m³ | 805 | 725 | 641 | 1,438 | 1,392 | 1,318 |
| Heat capacity, J/(kg K) | 2,010 | 2,390 | 2,810 | 2,650 | 2,770 | 3,000 |
| Conductivity, W/(m K) | 0.113 | 0.093 | 0.078 | 0.58 | 0.58 | 0.58 |
| Viscosity, mPa s | 1.75 | 0.45 | 0.21 | 1.26 | 1.25 | 1.24 |
| Latent heat, MJ/kg | 0.35 | 0.31 | 0.26 | 1.55 | 1.64 | 1.78 |

Hot RP-1 breaks down: half of it in 167 min at 648 K, 30 min at 698 K and 11 min at 773 K [54]. Its curves end at 600 K, where that would take about 19 hours, by extrapolation. Its file also says how density rises with pressure, within 0.8% up to 690 bar.

**Nitrogen tetroxide and the hydrazines,** from their files:

| | N2O4, 293 K | N2O4, 343 K | Hydrazine, 293 K | MMH, 293 K | UDMH, 293 K | Aerozine-50, 293 K |
|---|---|---|---|---|---|---|
| Vapor pressure, kPa | 95 | 743 | 1.39 | 4.98 | 16.8 | 15.0 |
| Density, kg/m³ | 1,447 | 1,318 | 1,008 | 876 | 791 | 903 |
| Heat capacity, J/(kg K) | 1,570 | 1,810 | 3,070 | 2,920 | 2,790 | 3,050 |
| Conductivity, W/(m K) | 0.134 | 0.098 | 0.32 | 0.249 | 0.159 | 0.287 |
| Viscosity, mPa s | 0.42 | 0.23 | 0.98 | 0.85 | 0.53 | 0.88 |
| Latent heat, MJ/kg | 0.413 | 0.459 | 1.40 | 0.88 | 0.59 | 0.98 |

The vapor of nitrogen tetroxide is partly NO2, so it is lighter than N2O4 and its latent heat rises with temperature. A share $\alpha=\sqrt{K_p/(K_p+4p)}$ of it has split, with $K_p=0.1486\,e^{-6869(1/T-1/298.15)}$ bar and $p$ its own pressure in bar (Established, from the JANAF tables). That is 16% at 293 K and 31% at 343 K. In a tank its gas constant $R_v$ is $90.4(1+\alpha)$ J/(kg K).

**Propellants.** Oxygen, hydrogen, methane, nitrous oxide, ammonia, xenon and krypton are from CoolProp 8.1.0 [4], and 75% ethanol, RP-1 and peroxide from the curves above. Nitrogen tetroxide is from [63], and hydrazine and its relatives from [64]. Published densities of these differ by up to 0.6%.

| Propellant | Density, kg/m³ | Boils at 1 atm, K | Freezes, K | Storage and hazard |
|---|---|---|---|---|
| Oxygen | 1141 (1253 at 66.5 K) | 90.2 | 54.4 | Cryogenic. Fire |
| Hydrogen | 70.8 | 20.3 | 13.8 | Cryogenic. Fire, leaks |
| Methane | 422 (446 at 95 K) | 111.7 | 90.7 | Cryogenic. Fire |
| RP-1 | 810 at 286 K | 476 to 490 [56] | 200 to 228 [56] | Low hazard |
| Ethanol, 75% with water | 856 | 353 | below 220 | Low hazard |
| N2O4 | 1433 at 298 K | 294 | 262 | Very toxic |
| MMH | 875 at 298 K | 361 | 221 | Very toxic, carcinogen |
| UDMH | 786 at 298 K | 335 | 216 | Very toxic, carcinogen |
| Aerozine-50 | 899 at 298 K | 343 | 268 | Very toxic, carcinogen |
| Hydrazine | 1006 at 298 K | 387 | 275 | Must be heated. Very toxic, carcinogen |
| Hydrogen peroxide, 98% / 76% | 1433 / 1313 at 298 K | 422 / 403 | 271 / 242 | Slowly decomposes. Burns skin |
| Nitrous oxide | 743 at 298 K (57 bar) | 184.7 | 182.3 | Own pressure. Vapor can detonate |
| Ammonia | 603 at 298 K (10 bar) | 239.8 | 195.5 | Own pressure. Toxic |
| Xenon | 1809 at 313 K, 150 bar | 165.1 | 161.4 | High-pressure gas |
| Krypton | 2417 liquid | 119.7 | 115.8 | High-pressure gas |

### PRP-M18 Built engines and static fires

**F1, Tuned.** Hidden offsets never change once fixed:

| Fixed | Offset, one standard deviation |
|---|---|
| With the design, shared by every engine of the type | 1% in specific impulse, 5% in $h_g$ of PRP-M6 and 8% in $S$ of PRP-M10 for a type that has flown. [PRE-M2](15-prediction-and-explanation.md#pre-m2-starting-widths) has the wider ones for newer types. |
| When the engine is built | shutdown impulse 5%, combustion efficiency 0.5%, throat area 0.5%, $h_g$ 3%, $S$ 3%, injector drop 5%, pump efficiency 1%, mixture trim 1.5%, spool time 5%, thrust direction 0.1° per axis, thrust offset 3 mm |
| When a solid motor is built | burn rate 0.5%, specific impulse 0.3%, thrust direction 0.1° per axis |

While the campaign rule "hardware surprises" is off, all offsets are zero.

The burn-rate spread gives a pair of boosters about the thrust difference seen on the Shuttle, 1.06% [11].

A test stand records thrust, chamber and manifold pressures, both flows, shaft speed, turbine and wall temperatures, and vibration at 100 Hz. Sensor bias is 0.25% in thrust and flow, 0.5% in pressure and 1% in temperature, plus noise. Tests shrink the agency's uncertainty about an offset, which [document 15](15-prediction-and-explanation.md) owns. On one stand, sensor bias keeps that uncertainty above about 0.34% in specific impulse, however many tests are run. A vacuum engine needs an altitude facility or a short test nozzle. Testing uses up life and exposes defects held by document 10.

### PRP-M19 Nuclear thermal rockets

**F2, Established physics. Ground-tested up to about 2,550 K; anything hotter is Studied, not demonstrated.** A reactor heats hydrogen, which expands through a nozzle. A hydrogen-only table in $T_{ch}$ (1,000 to 3,200 K), $p_c$ and $\varepsilon$ gives ideal performance and $c^{\ast}$, including dissociation. Efficiency is 0.96 (Tuned).

$$P_{th}=\dot m \left[h(T_{ch},p_c)-h_{tank}\right],\qquad F=0.96 I_{ideal} g_0 \dot m-p_aA_e$$

| $T_{ch}$, K (60 bar, $\varepsilon$ = 200) | 2200 | 2500 | 2700 | 2900 |
|---|---|---|---|---|
| Delivered $I$, s | 786 | 848 | 889 | 933 |
| Thrust per GW, kN | 225 | 209 | 199 | 189 |

**Power.** Fission power $P_f$, as a fraction of rated power $P_0$, follows one delayed-neutron group $C$, with prompt changes taken as instant ($\beta$ = 0.007, $\lambda$ = 0.08 /s):

$$P_f=\frac{\beta C}{\beta-\rho_r},\qquad C\leftarrow C \exp\left(\frac{\lambda \rho_r \Delta t}{\beta-\rho_r}\right),\qquad \rho_r=\rho_{drums}+\alpha_T(T_{fuel}-T_{fuel,r})+\alpha_H\left(\frac{\dot m}{\dot m_r}-1\right)$$

$\alpha_T=-10^{-5}$ per K and $\alpha_H=0.01$ (Tuned), so a hot core slows itself and hydrogen flow raises power. Fuel and gas temperatures follow

$$\kappa P_0\frac{dT_{fuel}}{dt}=P_0(P_f+P_d)-\dot m\left[h(T_{ch})-h_{tank}\right],\qquad T_{ch}=T_{fuel}-200 \text{K}\cdot P_f$$

with heat capacity $\kappa$ = 3.6 kJ/K per MW of rated power (Tuned). At power $P_d$ counts earlier burns only, since rated power already includes the current burn's decay heat. The rated fuel temperature $T_{fuel,r}$ is 200 K above the rated $T_{ch}$.

**Control.** The commanded gas temperature $T_{cmd}$ rises from 300 K at up to 80 K/s (unconfirmed), and flow follows it in a straight line from 10% to 100%. The demanded power, held between $10^{-4}$ and 1.1, is what heats that flow to $T_{cmd}$, plus $\kappa\dot T_{cmd}$, plus $\kappa(T_{cmd}+200P_f-T_{fuel})$ divided by 1 s, all as fractions of $P_0$ and with $P_f$ capped at 1. Inverting the first equation gives the reactivity wanted, $\beta(1-C/P_{dem})$, held between $-5\beta$ and $0.8\beta$. The drums supply that minus the two feedback terms, within ±0.05 and at 0.02 per second. Shutdown asks for $-5\beta$. If a stuck drum lets $\rho_r$ pass $0.9\beta$, hold it there and report it to document 10. A start from 0.1% power reaches 90% thrust in 28 s. Pump response follows PRP-M7 with the expander values.

**Decay heat** uses the ten groups of [document 06](06-thermal-and-power.md) (THP-M16), one state each, so any sequence of burns is covered. The groups follow the standard curve within 6% for runs from 1 minute to 30 years. Thirty minutes at rated power leave 3.2% of it 10 s after shutdown, 0.16% after one hour and 0.003% after a day. Cooldown also removes the core's stored heat, so cooldown hydrogen is 2.4% of what the burn used if radiators take over at 0.1% of rated power, which happens after 92 minutes, and 4.1% if hydrogen carries a full day. For a 10-minute burn the shares are 3.8% and 7.3%. It leaves at about 1,500 K with $I$ near 640 s, a small, long thrust that the maneuver planner must include.

**Life.** Fuel erodes and cracks. Damage $D$ grows by $dt/L$ with $L=1 \text{h}\cdot e^{-(T_{ch}-2550 \text{K})/60 \text{K}}$, at most 10 h, and by 1/60 per start (Tuned). Document 08 owns the dose from the spent engine. It receives the powers $P_0P_f$ and $P_0P_d$ in watts, position and direction of the core, shield layers and cone, and the share of fission products lost with eroded fuel, $0.01D$ (Tuned).

### PRP-M20 Electric thrusters

**F1, Established, flown.** Thrust follows from beam current $I_b$ and voltage $V_b$. $M_i/q$ is ion mass over charge, 1.361 × 10⁻⁶ kg/C for xenon and 0.869 × 10⁻⁶ for krypton.

$$T=\gamma_T I_b\sqrt{2\frac{M_i}{q}V_b},\qquad \dot m=\frac{I_bM_i/q}{\eta_m},\qquad I=\frac{T}{g_0\dot m},\qquad P=\frac{V_bI_b+P_{loss}}{\eta_{PPU}}$$

| Type | $\gamma_T$ | Beam voltage | Beam current | Utilization $\eta_m$ | $P_{loss}$ |
|---|---|---|---|---|---|
| Gridded ion | 0.955 | grid voltage | up to 30 A per m² of grid at 1,100 V, 35 at 1,800 V (Tuned) | 0.83, including cathode flow, fitted to NEXT | 212 W per A of beam at 28 cm, 160 at 36 cm |
| Hall (all Tuned on the SPT-100B) | 0.95 | 0.90 of discharge voltage $V_d$ | 0.70 of discharge current $I_d$ | 0.81 | included: input is $V_dI_d$ |

The power processor efficiency $\eta_{PPU}$ is 0.93, between NSTAR's 0.92 [13] and NEXT's 0.95 [12]. Below rated power, reduce $I_b$ first, down to 25%, then voltage. A start needs 5 to 10 minutes of cathode heating.

**Life** is limited by erosion, counted as propellant used against an allowance: 140 kg for a 1.35 kW Hall thruster of the SPT-100 class, 235 kg for a 28 cm ion thruster and 900 kg for a 36 cm one (unconfirmed). Scale with channel or grid area. A magnetically shielded Hall thruster gets 10 times the allowance (Studied).

| Other type | $I$, s | Efficiency | Power | Status |
|---|---|---|---|---|
| Resistojet | 300 | 0.80 | 0.5 to 1 kW | Flown |
| Arcjet, ammonia or hydrazine | 500 to 800 | 0.30 to 0.35 | 1 to 30 kW | Flown |
| Pulsed plasma | 800 to 1500 | 0.05 to 0.10 | 1 to 200 W | Flown |
| Electrospray | 1000 to 4000 | 0.6 | below 100 W | Flown |
| Magnetoplasmadynamic, lithium or argon | 2000 to 5000 | 0.3 to 0.5 | 100 kW to 1 MW | Ground-tested |
| VASIMR, argon | 3000 to 5000 | 0.6 to 0.7 | 100 to 200 kW | Ground-tested |
| Megawatt electric stages | 5000 to 8000 | 0.65 | 1 to 10 MW | Studied |

All values in this table are unconfirmed and use $T=2\eta P/(g_0I)$.

### PRP-M21 The exhaust jet

**F1 tables from F2 profiles. Established shock and mixing laws, with constants marked Tuned.** This model gives the mean jet: its outline, bright diamonds, core, mixing, afterburning and end. Inputs are the exit state and composition from PRP-M2, the outside pressure and temperature, and for a test stand the nozzle height, deflector angle and water flow. Outputs are the PLUME fields of section 5 and the profiles that PRP-M22 and PRP-M23 read. $x$ is distance from the nozzle exit, $r$ distance from the axis, $D_e$ exit diameter and $q=p_e/p_a$.

**Fully expanded jet.** Past the nozzle, the jet settles to outside pressure at Mach number $M_j$, diameter $D_j$, temperature $T_j$, speed $u_j$ and density $\rho_j$ ($\gamma$ and gas constant $R_g$ are the exit's):

$$M_j^2=\frac{2}{\gamma-1}\left[\left(1+\tfrac{\gamma-1}2M_e^2\right)q^{\frac{\gamma-1}\gamma}-1\right],\qquad \frac{D_j}{D_e}=\left[\frac{M_e}{M_j}\left(\frac{1+\frac{\gamma-1}2M_j^2}{1+\frac{\gamma-1}2M_e^2}\right)^{\frac{\gamma+1}{2(\gamma-1)}}\right]^{1/2}$$

$$T_j=T_eq^{-(\gamma-1)/\gamma},\qquad u_j=M_j\sqrt{\gamma R_gT_j},\qquad \rho_j=\frac{p_a}{R_gT_j}$$

**Shape and shock cells.** The edge leaves the lip at the wall angle plus $\nu(M_j)-\nu(M_e)$, with $\nu$ the Prandtl–Meyer function, outward if positive. The jet then swells and necks in cells of length $L$ (Prandtl and Pack's formula):

$$L=1.306\sqrt{M_j^2-1}\,D_j,\qquad r_b(x)=\begin{cases}\tfrac12D_j-\tfrac12(D_j-D_e)\cos(2\pi x/L)&q>1\\ \tfrac12D_j+\tfrac14(D_e-D_j)\left[1+\cos(2\pi x/L)\right]&q<1\end{cases}$$

| $q$ | What it looks like |
|---|---|
| Below about 0.25 | The flow has separated inside the nozzle, at start or low throttle. PRP-M3 gives $\varepsilon_s$. Use its Mach number and $D_e\sqrt{\varepsilon_s/\varepsilon}$ in place of $M_e$ and $D_e$. |
| 0.25 to 0.95 | Over-expanded. The jet necks first, and the first bright spot is at $0.4L$. |
| 0.95 to 1.05 | Matched. Diamonds are faint. |
| 1.05 to 2 | Under-expanded. The jet swells first, and the first bright spot is at $0.9L$. |
| Above 2 | A flat shock, the Mach disk, replaces the first crossing at $x_M=0.69M_eD_e\sqrt{\gamma q}$, with diameter $aD_e(q/4)^{0.9}$ and $a$ = 1.0, 0.92, 0.66, 0.42 at $M_e$ = 1.5, 2, 2.5, 3. Both follow wind-tunnel data [22]; the first is Lewis and Carlson's formula (unconfirmed). Gas behind it is slow, and as hot as a normal shock makes it. |
| Outside pressure below about 1 Pa | No cells. Density falls as $r^{-2}\cos^{2/(\gamma-1)}(\pi\theta/2\theta_\infty)$ at angle $\theta$ from the axis, out to $\theta_\infty=90°\left(\sqrt{(\gamma+1)/(\gamma-1)}-1\right)-\nu(M_e)$ plus the wall angle, scaled so that all the flow passes. SRF-M7 ([09](09-surface-contact-and-landing.md)) owns what it does to the ground. |

The second spot follows the first by $L$, and each later interval is 6% shorter than the one before (Tuned), until the axis turns subsonic. In an outside stream of speed $U$, multiply $L$ by $1+0.42U/u_j$, or by $1+0.20U/u_j$ with a Mach disk [23]. An inviscid flow solution at $M_e$ = 2.45 and $\gamma$ = 1.18 gives these values on the axis, as pressure over $p_a$ and temperature over $T_e$. A solver of the full jet should reproduce them before mixing weakens the later cells.

| $q$ | $M_j$, $D_j/D_e$, $L/D_e$ | Bright spots: $x/D_e$ (pressure, temperature) | First dark stretch | Outline radius over $D_e$ |
|---|---|---|---|---|
| 0.60 | 2.17, 0.84, 2.11 | 0.83 (2.42, 1.25); 2.83 (1.63, 1.18); 4.62 (1.24, 1.16) | 2.23 (0.50, 0.98) | neck 0.41 |
| 0.74 | 2.29, 0.90, 2.42 | 0.98 (1.78, 1.15); 3.43 (1.29, 1.09); 5.4 (1.33, 1.12) | 2.53 (0.68, 0.99) | neck 0.45 |
| 1.25 | 2.57, 1.08, 3.35 | 3.03 (1.47, 1.05); 6.03 (1.69, 1.08) | 1.48 (0.68, 0.91) | belly 0.59 |
| 2.5 | 2.93, 1.40, 5.02 | 5.22 (1.59, 1.14) | 2.59 (0.17, 0.67) | belly 0.93 |

**Core and mixing.** Air eats into the jet from the edge. The core keeps its speed to $x_c$ [21], and its radius shrinks evenly:

$$x_c=3.45D_e(1+0.38M_e)^2,\qquad r_c=\tfrac12D_j(1-x/x_c)$$

Beyond $x_c$, the axis speed $u_c$ and the exhaust's share of the mass, $Y_c$, fall as

$$\frac{u_j}{u_c}=1+\frac{z}{6.2d_f}+\frac{w}{6.2d_a},\qquad \frac1{Y_c}=1+\frac{z}{5d_f}+\frac{w}{5d_a},\qquad d_f=D_j\sqrt{\rho_j/\rho_f},\quad d_a=D_j\sqrt{\rho_j/\rho_a}$$

where $z$ is the distance past $x_c$ up to the flame tip $x_f=x_c+5d_f(1/Y_{st}-1)$, $w$ the distance past $x_f$, $\rho_f$ the density of the mixture that burns completely and $\rho_a$ that of air (constants of ordinary jets, unconfirmed). Across the jet,

$$u=u_c2^{-(r-r_c)^2/b^2},\qquad Y=Y_c2^{-(r-r_c)^2/(sb)^2}\qquad(r>r_c)$$

At each station, 30 fixed passes find $b$ and $s$ so that $\int\rho u^2dA=\dot m u_j$ and $\int\rho uY\,dA=\dot m$. For a jet in flight, stretch all lengths by $1/(1-U/u_j)$ (Tuned). Past the first two cells, treat $n$ close nozzles as one of diameter $D_e\sqrt n$ (Tuned).

**Afterburning.** The exhaust still holds CO and hydrogen. One kilogram needs $s_{O_2}$ kg of oxygen and releases $Q_{ab}$. It burns out where the exhaust's share is $Y_{st}=1/(1+s_{O_2}/0.232)$. The mixture's temperature follows from its enthalpy,

$$h(T,Y)=Yh_0+(1-Y)h_a-\tfrac12(Yu_j)^2-Q_{ab}\left[\overline{\phi}(Y)-\phi(Y)\right],\qquad\phi=\max\left(0,\frac{Y-Y_{st}}{1-Y_{st}}\right)$$

with $h_0$ the propellants' enthalpy, $h_a$ that of air, complete combustion below 1,500 K and chemical equilibrium above. $\phi$ is the exhaust left unburned in a kilogram of perfectly mixed gas, for lack of oxygen. Real mixtures fluctuate, so some fuel meets no air yet, and the mean $\overline\phi$ is larger. With $Y$ normally distributed and a standard deviation $\sigma_Y=\min[0.40\sqrt{Y(1-Y)},\,Y/2]$ (Tuned),

$$\overline\phi=\frac{\sigma_Y}{1-Y_{st}}\left[z\,\Phi(z)+\frac{e^{-z^2/2}}{\sqrt{2\pi}}\right],\qquad z=\frac{Y-Y_{st}}{\sigma_Y}$$

but at most $Y$, where $\Phi$ is the cumulative normal distribution. Heat released per kilogram of mixture is $Q_{ab}(Y-\overline\phi)$, and the share released up to $x$ is $1-\int\rho u\overline\phi\,dA/\dot m$. A solver with its own turbulence should use this state table and release heat at the rate its own mixing allows.

Burning stops when chemistry is slower than mixing. The slow step is hydrogen atoms reacting with oxygen, with $k_1=3.52\times10^{16}T^{-0.7}e^{-8590/T}$ cm³/(mol s) (unconfirmed). With $Da=2k_1[O_2]D_j/u_j$ at its highest over the unburned mixtures, the share that burns is $Da/(Da+10)$ (Tuned):

| Height, km | 0 | 9 | 17 | 26 | 34 | 42 | 50 |
|---|---|---|---|---|---|---|---|
| 93 kN alcohol engine | 98% | 94% | 87% | 71% | 51% | 30% | 16% |
| F-1 class, kerosene | 100% | 99% | 98% | 94% | 88% | 77% | 61% |
| RS-68 class, hydrogen | 99% | 98% | 97% | 93% | 86% | 73% | 58% |

**Values per class** at sea level, for a typical booster engine of each. Heated hydrogen assumes gas at 2,500 K. The solid's gas composition is unconfirmed.

| Class ($p_c$ bar, $\varepsilon$, $MR$) | $M_e$, $p_e$ atm, $T_e$ K | $\gamma$, g/mol | $M_j$, $D_j/D_e$, $T_j$ K, $u_j$ m/s | $L/D_e$, $x_c/D_e$ | $s_{O_2}$, $Y_{st}$, $Q_{ab}$ MJ/kg | Hottest, K | Flame tip, $x/D_e$ |
|---|---|---|---|---|---|---|---|
| LOX/75% alcohol (16, 4, 1.3) | 2.51, 0.77, 2196 | 1.171, 24.1 | 2.37, 0.91, 2283, 2275 | 2.55, 13.2 | 0.11, 0.67, 1.95 | 2435 | 15 |
| LOX/kerosene (40, 8, 2.27) | 3.03, 0.70, 2039 | 1.212, 23.1 | 2.84, 0.88, 2169, 2765 | 3.06, 16.0 | 0.35, 0.40, 5.87 | 2680 | 22 |
| LOX/hydrogen (100, 21.5, 6) | 3.69, 0.48, 1670 | 1.225, 14.1 | 3.29, 0.76, 1910, 3860 | 3.11, 19.9 | 0.28, 0.46, 4.18 | 2587 | 24 |
| LOX/methane (300, 34.3, 3.6) | 3.79, 0.94, 2027 | 1.182, 24.6 | 3.75, 0.98, 2047, 3395 | 4.61, 20.5 | 0.08, 0.73, 1.43 | 2457 | 22 |
| N2O4/hydrazines (54, 8, 1.93) | 3.03, 0.94, 1931 | 1.222, 23.2 | 3.00, 0.98, 1951, 2770 | 3.62, 16.0 | 0.08, 0.75, 1.23 | 2315 | 18 |
| Solid with aluminum (45, 7.7) | 2.95, 0.91, 2111 | 1.14, – | 2.91, 0.97, 2135, 2418 | 3.45, 15.5 | 0.30, 0.43, 4.9 | 2600 (unconfirmed) | about 22 |
| Hydrogen peroxide, 90% (30, 5) | 2.97, 0.75, 437 | 1.332, 22.1 | 2.79, 0.91, 469, 1351 | 3.09, 15.6 | none | 469 | none |
| Heated hydrogen (40, 5) | 3.04, 0.92, 972 | 1.381, 2.0 | 2.98, 0.97, 995, 7102 | 3.57, 16.0 | 7.94, 0.028, 120 | 2629 | 92 |

**The wall layer.** Film cooling leaves a sheath with the share $w_{wall}$ of the flow (PRP-M2), at the exit temperature of its own mixture: 1,150 K for alcohol, 950 K for kerosene. Air consumes it by $x\approx x_cw_{wall}/2$, about one exit diameter. A sooty kerosene jet therefore starts dark and lights up below the nozzle.

**Worked engine: 93 kN at sea level, LOX with 75% alcohol, turbopump-fed.** The closest real engine is the Viking's. Its published thrust, 92.5 kN at sea level and 110.3 kN in vacuum [24], fixes the exit area at 0.176 m², which is a diameter of 0.473 m. Its chamber pressure was not found. For any value from 12 to 22 bar the same figures give an exit pressure between 0.9 and 0.6 atm, so **the jet leaves somewhat below outside pressure**. At 16 bar, near the V-2's 15 to 16.5 bar [9], $\varepsilon$ is 4.1 and the exit is at 0.74 atm. The rounded design here has 16 bar, $\varepsilon$ = 4 and $MR$ = 1.3. PRP-M2 gives 44.9 kg/s, $D_e$ = 0.480 m and an exit at 0.77 atm and 2,196 K. The real engine burned about 50 kg/s, because its combustion was poorer.

| $x/D_e$ | Axis speed, m/s | Exhaust share | Axis, K | Hottest, K | Half-speed radius over $D_e$ | Flow over $\dot m$ | Heat released |
|---|---|---|---|---|---|---|---|
| 3 | 2275 | 1.00 | 2280 | 2434 | 0.48 | 1.34 | 16% |
| 5 | 2275 | 1.00 | 2280 | 2434 | 0.49 | 1.60 | 27% |
| 9 | 2275 | 1.00 | 2280 | 2434 | 0.50 | 2.17 | 46% |
| 13 | 2275 | 1.00 | 2280 | 2434 | 0.50 | 2.78 | 62% |
| 16 | 1297 | 0.52 | 2343 | 2343 | 0.80 | 4.88 | 96% |
| 20 | 580 | 0.22 | 1610 | 1610 | 1.42 | 10.2 | 100% |
| 30 | 244 | 0.088 | 926 | 926 | 2.62 | 22.4 | 100% |
| 60 | 89 | 0.032 | 538 | 538 | 5.68 | 56 | 100% |

The free jet releases 88 MW on top of the engine's own heat, half of it by 10 diameters and nearly all by 17. Temperature and composition depend on the exhaust share alone. The equilibrium column is for perfect mixing, and PRP-M22 gives the lower mean temperature of a fluctuating jet. The unburned column is what the same mixture would have without afterburning:

| Exhaust share $Y$ | Equilibrium, K | Unburned, K | Density, kg/m³ | CO | CO₂ | H₂ | H₂O | O₂ | O, ppm |
|---|---|---|---|---|---|---|---|---|---|
| 1.0 | 2278 | 2291 | 0.129 | 11.7% | 22.4% | 5.6% | 59.7% | 0.04% | 84 |
| 0.8 | 2460 | 2263 | 0.126 | 6.9% | 21.8% | 2.7% | 51.9% | 0.9% | 1098 |
| 0.6 | 2449 | 2115 | 0.132 | 3.0% | 19.6% | 1.1% | 41.6% | 3.3% | 2032 |
| 0.4 | 2216 | 1801 | 0.152 | 0.4% | 15.3% | 0.1% | 29.7% | 7.8% | 829 |
| 0.2 | 1536 | 1246 | 0.225 | 0 | 8.0% | 0 | 15.4% | 14.4% | 2 |
| 0.1 | 999 | 836 | 0.349 | 0 | 4.1% | 0 | 7.8% | 17.6% | 0 |

**Deflector and water.** A stand of the period did leave a free jet. The pit at White Sands Launch Complex 33, built for 89 kN static tests and first used by the Viking in 1949, is 9.1 m deep [25], 19 exit diameters of this engine. The Atlas stand of 1962 left about 4.6 m, 4 diameters [26]. The worked layout uses 9. Bright spots then sit at 1.0, 3.6, 6.0 and 8.2 diameters, so **four diamonds show**. A gap of 4 diameters shows two and moves three quarters of the afterburning onto the deflector.

Within $x_c$ the plate meets the undiminished core. Pressure at the stagnation point is $p_a$ times

$$\left(\tfrac{\gamma+1}2M_j^2\right)^{\frac{\gamma}{\gamma-1}}\left(\frac{2\gamma M_j^2-\gamma+1}{\gamma+1}\right)^{-\frac1{\gamma-1}}$$

6.8 atm for the worked engine, and the gas there reaches 2,970 K. Beyond $x_c$, scale the excess pressure by $(u_c/u_j)^2$. On a surface at angle $\delta$ to the jet, the pressure excess is $\sin^2\delta$ of this, its mean over the struck area starts from 0.73 of the value at rest (Tuned), and the force normal to it is the thrust times $\sin\delta$. A flat plate splits the flow into shares $(1\pm\cos\delta)/2$ along and against the slope. A curved bucket turns nearly all of it.

The flow leaves a bucket at $u=(1-\Lambda)u_j/(1+a+w)$. Here $a$ is the air drawn in, per kilogram of exhaust, which is the flow ratio in the table above minus one at the nozzle's height. $w$ is the water that actually touches the jet, and $\Lambda$ the share of momentum lost, 0.2 by default and 0.1 to 0.3 (Tuned). Its temperature follows from the enthalpy of exhaust, air and water, with steam limited to saturation. All contacted water boils up to

$$w_{max}=\frac{Q_c-1200(1+a)(366-T_a)-\tfrac12(1+a+w)u^2}{2.59\times10^6}$$

where $Q_c$ in J/kg is all the heat in the exhaust, 8.2 MJ/kg here, or roughly the fuel's heating value over $1+MR$. For the worked engine with $\Lambda$ = 0.2 and a gap of 9 diameters ($a$ = 1.17):

| Water touching the jet, kg/s (kg per kg of exhaust) | Leaves at, K | Speed, m/s | Turned to steam, kg/s | Still liquid, kg/s | Volume, m³/s |
|---|---|---|---|---|---|
| 0 | 2550 | 838 | 0 | 0 | 741 |
| 45 (1) | 1312 | 574 | 45 | 0 | 650 |
| 90 (2) | 724 | 436 | 90 | 0 | 507 |
| 135 (3) | 366 | 352 | 132 | 3 | 327 |
| 180 (4) | 366 | 295 | 127 | 53 | 318 |
| 269 (6) | 366 | 223 | 115 | 154 | 299 |
| 449 (10) | 365 | 150 | 92 | 357 | 259 |

The steam rate peaks at about 130 kg/s, near 2.9 kg of water per kilogram of exhaust. Below 2 kg the outflow is so hot that it mixes with air at 15 °C and 50% humidity without turning white. From 3 kg on it leaves as dense white cloud, and stays white until each kilogram of exhaust has met about 400 to 500 kg of air. Fully mixed, that is a cloud growing by 15,000 to 19,000 m³/s. At 0 °C and 80% humidity the outflow turns white from 2 kg on.

**Rise and drift.** While the engine runs, the cloud's center stands at $z=1.6F_b^{1/3}x^{2/3}/u_w$ downwind of the stand in wind $u_w$ (Briggs, unconfirmed), with $F_b=g\dot Q/(\pi\rho_ac_pT_a)$. That is 107 m high 50 m downwind in 3 m/s for the worked engine's 368 MW. The last seconds of firing leave a puff of heat $Q$ with buoyancy $B=gQ/(\rho_ac_pT_a)$ that rises and drifts with the wind:

$$z=\left[\frac{3Bt^2}{2\pi\gamma_e^3}\right]^{1/4},\qquad z_{max}=\left[\frac{6B}{\pi\gamma_e^3s}\right]^{1/4}$$

with entrainment $\gamma_e$ = 0.64 [27] and air stability $s$ in s⁻². Three seconds of the worked engine's heat rise 34 m in 5 s, 84 m in 30 s, and stop at about 210 m on a stable evening.

**Limits and cost.** The profiles hold for $q$ from 0.25 to 10 and $M_e$ from 1.5 to 4. Beyond them clamp the constants and mark the jet approximate. The tables take 41 outside pressures by 24 stations by 12 values per engine, 92 KiB, made at design time. Live use is an interpolation of about 150 operations per engine per 10 ms step.

### PRP-M22 Light from the exhaust

**F1. Established spectra. The amounts of soot and sodium are Tuned.** The model turns the local gas state of PRP-M21 into emission and absorption per meter, which a volume renderer integrates, and gives totals to check the picture against. It needs $Y$, $T$, pressure and class. $\lambda$ is wavelength, and $B_\lambda(T)$ is Planck's black-body radiance.

**What makes the light.** The gas itself is almost dark. In spectra of the V-2's flame nearly all light came from impurities, above all sodium, and the bands of CH, C₂ and OH were not detected [28]. An alcohol jet is "transparent, and is in fact nearly invisible", while kerosene jets are "optically dense and brilliantly bright" [29].

| Emitter | Absorption, 1/m | Emission per meter | Color (CIE $x$, $y$) |
|---|---|---|---|
| Soot, $\rho_s$ kg per m³ of gas | $2.58\times10^{-3}\rho_s/\lambda$ ($\lambda$ in m): 4,230, 4,690 and 5,550 times $\rho_s$ at 610, 550 and 465 nm. Grains are about 40 nm across [30], so scattering is negligible. | absorption times $B_\lambda(T)$ | 0.52, 0.42 at 2,000 K; 0.48, 0.42 at 2,400 K |
| Sodium atoms, $n$ per m³, at 589.0 and 589.6 nm | only within the lines | radiance along a path $l$: $B_{589}(T)\sum W$, with $W=\frac{\lambda^2}{c}\frac{S}{\sqrt{1+S/(4\gamma_L)}}$, $S=2.654\times10^{-6}f\,n\,l$, $f$ = 0.641 and 0.320, half width $\gamma_L$ = 4 GHz per atm of pressure (Tuned) | 0.57, 0.43 |
| CO meeting O atoms, blue-white glow | none | $\frac{hc}{4\pi\lambda}k_\lambda e^{-E/T}[\mathrm{CO}][\mathrm O]$, with $k_\lambda$ in 10⁻²⁷ photons m³/(s nm) and $E$ in K: 1.57 and 1,102 at 458 nm, 0.73 and 1,085 at 554 nm, 0.49 and 1,119 at 606 nm [31] | 0.22, 0.21 |
| Alumina particles, $\rho_p$ kg/m³ | about 200 $\rho_p$ in all, mostly scattering (unconfirmed). The jet as a whole emits like a gray body of emissivity 0.25 at 2,450 K. | that emissivity times $B_\lambda$ | 0.48, 0.42 |
| Hot steam and CO₂ | invisible, but the jet's infrared emissivity is about $0.22(D_j/0.45\,\mathrm m)^{0.4}$ (Tuned) | heat only | none |
| Fog and white cloud, $\rho_w$ kg/m³ of droplets of radius $a_d$ | scattering $3\rho_w/(2\rho_{water}a_d)$: 0.75 per meter for 5 g/m³ of 10 µm droplets | none: it is lit by the jet | that of the light on it |

CH and C₂ bands are left out, because no source shows them in a mainstage jet. OH shines in the ultraviolet only.

**State table at 1 atm.** Densities scale with pressure at fixed $Y$, and the CO glow with its square. Between rows interpolate the logarithm of emission.

| $Y$ | Mean $T$, K | Soot absorption at 550 nm, 1/m | $B$ at 610, 550, 465 nm, W/(m² sr nm) | Soot light, cd/m² per m | CO glow, cd/m² per m | Sodium, atoms/m³ | Sodium luminance of 0.1 m, 0.5 m, cd/m² |
|---|---|---|---|---|---|---|---|
| **Alcohol** | | | | | | | |
| 1.0 | 2278 | 0.00121 | 45, 24, 6.9 | 2,450 | 99 | 3.2×10¹⁷ | 970, 2,460 |
| 0.9 | 2396 | 0.00106 | 75, 43, 14 | 3,720 | 360 | 2.8×10¹⁷ | 1,510, 3,900 |
| 0.8 | 2435 | 0.00096 | 88, 51, 17 | 3,950 | 540 | 2.6×10¹⁷ | 1,650, 4,320 |
| 0.7 | 2396 | 0.00088 | 75, 43, 14 | 3,070 | 360 | 2.3×10¹⁷ | 1,330, 3,510 |
| 0.5 | 2330 | 0.00067 | 57, 32, 9.4 | 1,740 | 150 | 1.8×10¹⁷ | 830, 2,260 |
| 0.4 | 2195 | 0.00058 | 30, 16, 4.1 | 770 | 25 | 1.5×10¹⁷ | 390, 1,090 |
| 0.3 | 1938 | 0.00050 | 7.3, 3.2, 0.6 | 150 | 0.5 | 1.3×10¹⁷ | 80, 230 |
| 0.2 | 1536 | 0.00042 | 0.30, 0.09, 0.01 | 4 | 0 | 1.1×10¹⁷ | 3, 8 |
| **Kerosene** | | | | | | | |
| 1.0 | 2166 | 2.44 | 4.6, 1.9, 0.35 | 441,000 | 17 | 1.7×10¹⁸ | 1,450, 3,350 |
| 0.8 | 2559 | 1.77 | 41, 22, 6.2 | 3,260,000 | 1,290 | 1.2×10¹⁸ | 6,880, 16,000 |
| 0.6 | 2679 | 1.35 | 70, 40, 12 | 4,380,000 | 3,950 | 9.4×10¹⁷ | 9,100, 21,400 |
| 0.5 | 2637 | 1.19 | 58, 33, 9.8 | 3,190,000 | 2,970 | 8.2×10¹⁷ | 7,320, 17,400 |
| 0.4 | 2492 | 1.05 | 30, 16, 4.1 | 1,380,000 | 870 | 7.3×10¹⁷ | 3,980, 9,500 |
| 0.3 | 2459 | 0.81 | 25, 13, 3.3 | 894,000 | 520 | 5.6×10¹⁷ | 2,990, 7,270 |
| 0.2 | 2140 | 0.62 | 3.8, 1.6, 0.27 | 94,000 | 10 | 4.3×10¹⁷ | 580, 1,440 |

To turn a color and a luminance $L_v$ into linear red, green and blue, form $X=xL_v/y$ and $Z=(1-x-y)L_v/y$ and apply the display's matrix. Sodium light lies outside the range of ordinary displays: 1 cd/m² of it is (2.73, 0.60, −0.13) in Rec. 709. Add all the light along a ray before clipping the negative part.

Soot in a kerosene jet is taken 300 K colder than the gas, which sets the jet's brightness temperature at 1,980 K, near the 2,000 K measured on Atlas jets [29] (a fit). $B$ and the soot light above include that. Soot burns away on the lean side: multiply it by $\max[0.05,\min(1,2Y/Y_{st}-1)]$, and past $x_c$ also by $e^{-t/8\,\mathrm{ms}}$ for time $t$ in the flow (Tuned).

A black body of 800, 1,000, 1,200, 1,400, 1,640, 2,000 and 2,400 K has a luminance of 0.008, 2.7, 140, 2,450, 31,000, 465,000 and 3.7 million cd/m². Multiply by an emissivity of 0.8 for a radiation-cooled nozzle, whose temperature PRP-M6 gives. It is dull red at 1,000 K, and at the 1,640 K limit of niobium it glows orange-white, brighter than any jet without soot. The chamber wall seen through the nozzle stays below its cooling limit (800 to 1,100 K) and is dark against the gas.

**Values per class** at mainstage, all Tuned. Totals are for a jet of $D_e$ = 0.475 m alone. For other sizes multiply candelas by $(D_e/0.475)^2$ for sooty and solid jets and by $(D_e/0.475)^{2.5}$ for sodium light.

| Class | Soot, share of exhaust mass | Free sodium atoms per molecule | Light, cd | Luminance at $5D_e$; highest, cd/m² | Lux at 60, 150, 1,000 m | Color |
|---|---|---|---|---|---|---|
| LOX/75% alcohol | 2×10⁻⁶ (0 to 3×10⁻⁵) | 10⁻⁷ (10⁻⁸ to 10⁻⁶) | 12,700 | 3,900; 4,900 | 3.5, 0.57, 0.013 | 0.52, 0.42, pale yellow |
| LOX/kerosene | 0.004 | 5×10⁻⁷ | 4.7 million | 420,000; 1.6 million | 1,300, 210, 4.7 | 0.48, 0.42, yellow-white |
| LOX/hydrogen | 0 | 3×10⁻⁸ | 10,700 | 640; 3,300 | 3.0, 0.48, 0.011 | 0.57, 0.43 |
| LOX/methane | 3×10⁻⁶ | 10⁻⁷ | 24,500 | 2,400; 6,500 | 6.8, 1.1, 0.025 | 0.51, 0.41 |
| N2O4/hydrazines | 0 | 10⁻⁷ | 6,100 | 840; 2,000 | 1.7, 0.27, 0.006 | 0.56, 0.43 |
| Solid with aluminum | alumina, 0.30 | – | about 4 million | 1.2 million | about 1,000, 170, 4 | 0.48, 0.42, white |
| Hydrogen peroxide | 0 | 0 | 0 | 0 | 0 | white only as fog |
| Heated hydrogen, burning in air | 0 | 10⁻⁹ | 82,000 | 44; 1,100 | 23, 3.7, 0.08 | 0.57, 0.43 |

The alcohol values were chosen so that the jet stays fainter than a 5,000 cd/m² daytime sky, as the quotation above requires. That leaves a factor of 3 either way: with ten times the sodium the jet gives 33,000 cd, and with a tenth 6,000 cd. The solid's emissivity of 0.25 and 2,450 K give 51 W/cm², against 40 to 52 measured on Polaris motors with a mean emissivity of 0.25 [32]. The burning V-2 jet comes out at 2,380 K at its hottest, against 2,200 to 2,500 K measured [28]. **No published illuminance or luminance of a night launch or static firing was found**, so the lux values have no direct check.

**At a distance.** Illuminance is $E=\sum_i I_i\cos\psi_i/d_i^2\cdot e^{-3.9d_i/V}$, summed over sources of intensity $I_i$ (cd) at distance $d_i$, with $\psi_i$ the angle to the lit surface's normal and $V$ the visibility. Transparent jets shine evenly in all directions. Opaque ones follow the area seen. Full moonlight is about 0.25 lux (unconfirmed).

Light carries little of the energy. The worked engine turns 368 MW of chemical power into about 3.5 MW of infrared, 1.0%, and 0.6 kW of visible light. A kerosene jet radiates a few percent (unconfirmed).

**The worked stand by zone**, with a gap of 9 diameters:

| Zone | Gas | Luminance, cd/m² | Light, cd | Look |
|---|---|---|---|---|
| Free jet, core | 2,280 K, clear | 3,300 | with the next row, 6,900 | Pale yellow, see-through |
| Its first bright spot; the later ones | 2,530 K; 2,390 K | 4.7 times and 2.1 times the core's | included | Yellow-white, 0.4 $D_e$ long |
| Mixing and burning layer | 2,330 to 2,440 K, thickening from 0.05 to 0.3 $D_e$ | adds up to 1,600 | included | Yellow edge, flickering |
| Flame where the jet strikes, on a face at 45° | 2,770 K at a mean 3.0 atm, 6 cm thick, 0.31 m² | 14,000 | 4,400 | Brightest place on the stand, yellow-white |
| Flame leaving the bucket dry | 2,300 to 2,500 K | as the mixing layer | 5,800 | Hidden by pit walls in most views. Water above 2 kg/kg puts it out. |
| White cloud lit from inside and by the jet | steam at 366 K | $0.8E/\pi$: about 35 where the jet gives 140 lux | reflects | Warm white, brightest near the jet |

A viewer who sees the free jet and the strike, but not the pit, gets 3.1 lux at 60 m, 0.49 lux at 150 m and 0.009 lux at 1,000 m, with a visibility of 20 km. The gas on the struck face has come to rest behind a normal shock and then expanded, without loss, to the mean pressure there. Up close that is more than ten times moonlight. At 1,000 m it is far less than moonlight, though the flame itself is still brighter than anything around it.

**Start and shutdown.** Soot depends on chamber pressure as

$$Y_s=Y_{s,0}\left(\frac{Y_{s,1}}{Y_{s,0}}\right)^k,\qquad k=\min\left[1,\max\left(0,\frac{0.5-p_c/p_{c,r}}{0.4}\right)\right]$$

with $Y_{s,1}$ = 10⁻⁴ for alcohol and 0.03 for kerosene and methane (Tuned), because fuel leads or lags and the film no longer mixes. Follow PRP-M7's pressure, and shrink the jet to the separated diameter.

| Phase of the worked engine | Light |
|---|---|
| Oxygen flows before ignition | None. White fog rolls out and sinks. |
| Igniter, first flame, below 10% pressure | Small, sooty, yellow-orange flame (0.47 to 0.52, 0.42), up to 16 times brighter per square meter than mainstage |
| Rise to 90% in about 0.4 s | The orange clears to pale yellow from the nozzle down. Diamonds form at the lip and move out to their places as pressure rises. |
| Mainstage | The table above |
| Shutdown, 1 to 3 s | At equal size the sooty jet would give 180,000 cd, 14 times mainstage, so a bright orange flash comes as the jet shrinks. Leftover fuel burns with a lazy flame in the pit for some seconds. |

**Flicker.** Light follows temperature steeply: $dI/I=\frac{c_2}{\lambda T}\,dT/T$ with $c_2$ = 0.01439 m K, so 1% in temperature is 11% in sodium light and 13% in the light of soot at 2,000 K. Temperature swings of 8% (Tuned) change a single eddy by 85% rms and the whole jet, some 50 eddies, by 12%. The spectrum is flat up to $f_0=0.2u/D_{local}$ and falls as $f^{-5/3}$ above it. $f_0$ is about 800 Hz in the core and 300 Hz at the flame tip, so only 1 to 2% rms remains below 25 Hz, where an eye or camera sees it, until the slower flame in the pit adds more. Pressure waves faster than the gas crosses the flame, above about 300 Hz, change the light where they pass by $2.5p'/p$. Slower changes, such as chug, hardly alter the total, because a higher chamber pressure makes the jet wider but cooler. A 10% rise lowers luminance by 7% and moves the diamonds 6% farther apart, so a chugging engine shows as diamonds that pump in and out, not as a flashing light. Light from Polaris motors was modulated at 190 to 500 Hz [32].

**Small things.**

| What | When | Values |
|---|---|---|
| Oxygen vent plume | From loading until the vent closes for pressurization | Flow is the boil-off, $\dot Q/h_{fg}$, with the heat that THP-M7 gives ([06](06-thermal-and-power.md)): 10 g/s per m² of bare tank in still air, falling to 8.5 after two hours as frost builds, and 19 falling to 11 in 5 m/s of wind. Gas at 92 K sinks. It is white until mixed with about 15 kg of air per kilogram, 13 m³ of cloud per kilogram (15 °C, 50% humidity). |
| Frost on bare oxygen tanks, lines and valves | From first cooldown | THP-M7 owns its growth: at first 1.3 mm per hour in still air and 2.4 in 5 m/s of wind, and 2.5 and 4.4 mm after two hours. It all falls in the first 2 s of thrust, and in patches where a line is struck. None forms where insulation keeps the surface above 0 °C. |
| Turbine exhaust, peroxide drive | From spin-up until about 1 s after cutoff | 0.66 kg/s for the worked engine (133 kW of pumps): 64% steam and 36% oxygen at about 550 K. Clear at the pipe, white within a few pipe diameters, no light of its own. A V-2 passed about 1.8 kg/s [28]. |
| Heat shimmer | While hot gas or a hot plate remains | Air's refractive index exceeds 1 by $2.9\times10^{-4}(273/T)(p/1\,\mathrm{atm})$. A ray crossing a hot edge bends by 1 to 5 × 10⁻⁴ rad (Tuned), so a background 100 m behind the jet shakes by 1 to 5 cm, at the flicker rates above. |

**Cost.** Two lookup tables per class, 101 mixture shares by 8 values. The totals above take about 300 operations per engine per frame. The renderer's own cost is its owner's.

### PRP-M23 Sound at a listener

**F1. Established levels and spectra, Tuned transients.** Sound travels only through gas. In vacuum a crew hears its engine only through the structure (STR-M11, [03](03-structures-and-mass.md)). Inputs are thrust, jet speed, diameter and chamber pressure over time, the listener's distance $r$ and angle $\theta$ from the direction the exhaust finally flows, and the air. The output is the level in 41 one-third-octave bands from 1 Hz to 10 kHz, the delay, and single pressure pulses.

$$W=\tfrac12\eta Fu_e,\qquad L_b=10\log_{10}\frac{W}{10^{-12}\,\mathrm W}+10\log_{10}\left[0.231\,St\,S(St)\right],\qquad St=\frac{fD}{u_e}$$

$$L_p=L_b+G(St,\theta)-10\log_{10}(4\pi r^2)+3-\Delta_d-\Delta_w-\alpha r$$

$W$ and $\eta$ = 0.005 are STR-M11's, as are the water benefit $\Delta_w$ (0 to 8 dB) and the 3 dB for reflection from the ground, which ends once the nozzle is 40 exit diameters up. $D=D_e\sqrt n$ for $n$ nozzles.

| $St$ | 0.002 | 0.005 | 0.01 | 0.02 | 0.05 | 0.1 | 0.2 | 0.5 | 1 | 2 | 5 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Share of power $S$, per unit $St$ [21] | 0.95 | 3.8 | 9.5 | 13.4 | 7.5 | 3.0 | 0.85 | 0.11 | 0.034 | 0.0095 | 0.0019 |

| Direction $G$, dB [33] | 0° | 30° | 45° | 60° | 75° | 90° | 120° | 150° | 180° |
|---|---|---|---|---|---|---|---|---|---|
| $St$ up to 0.015 | −6 | 0 | +4 | +6 | +1 | −5 | −9 | −13 | −13 |
| 0.15 | −12 | −6 | −1 | +4 | +4 | 0 | −3 | −10 | −11 |
| 1.5 and above | −12 | −6 | −1 | +4 | +2 | +1 | −2 | −5 | −6 |

Interpolate $\log S$ and $G$ in $\log St$. Below 0.002 let $S$ fall as $St^2$ and above 5 as $St^{-2}$, and hold $G$ at its end values. The older curves of [21] peak at 50°, where launch measurements find 65° to 70°. Values at 0° and 180° are extrapolated.

| Deflector [21] | 150° bucket, 4 $D_e$ below | 90° bucket, 4 $D_e$ | 90° flat plate, 22 $D_e$ | 45° flat, 6 $D_e$ | 45° curved, 4 $D_e$; cone, 7 $D_e$ | 90° flat, 6 $D_e$ |
|---|---|---|---|---|---|---|
| Loss $\Delta_d$, dB | 1.1 | 1.7 | 2.0 | 3.4 | 5.6 | 8.7 |

**Source position.** High bands come from about 7 $D_e$ along the exhaust's path and the lowest from about 50 $D_e$, spaced evenly in $\log St$ (Tuned). It matters within 100 diameters.

**Air absorption** $\alpha$ follows ISO 9613-1, with $p_r$ pressure in atmospheres, $T_r=T/293.15$ $h=100\,RH\,p_{sat}/p$ the water vapor in percent of molecules at relative humidity $RH$ (0 to 1), and $p_{sat}=101{,}325\times10^{-6.8346(273.16/T)^{1.261}+4.6151}$ Pa:

$$\alpha=8.686f^2\left[\frac{1.84\times10^{-11}\sqrt{T_r}}{p_r}+T_r^{-5/2}\left(\frac{0.01275e^{-2239.1/T}}{f_O+f^2/f_O}+\frac{0.1068e^{-3352/T}}{f_N+f^2/f_N}\right)\right]\ \text{dB/m}$$

$$f_O=p_r\left(24+40400h\frac{0.02+h}{0.391+h}\right),\qquad f_N=\frac{p_r}{\sqrt{T_r}}\left(9+280he^{-4.17(T_r^{-1/3}-1)}\right)$$

Loud waves steepen and refill the high bands that absorption removes. Above the loudest band, at frequency $f_{peak}$ and level $L_{peak}$, no level falls below $L_{peak}-10\log_{10}(f/f_{peak})-6$ dB, unless it would be lower even without absorption (Tuned; the 10 dB per decade is measured [34]).

**Delay.** Sound arrives $r/c$ after the light, with $c=20.05\sqrt T$: 0.18 s at 60 m, 0.44 s at 150 m, 2.9 s at 1,000 m, 29 s at 10 km. Play each instant's spectrum with the engine state of $r/c$ earlier.

**The last of the roar.** Once the chamber pressure of PRP-M7 falls below 1.75 times the outside pressure, the throat is no longer sonic. The jet slows down, and the roar fades faster than $Fu_e$ says. Keep the spectrum of that moment and lower every band by $30\log_{10}(1.75\,p_a/p_c)$ dB. PRP-M7's pressure falls to zero with the flow, and the sound fades out with it. The start is the same in reverse: until the pressure reaches 1.75 times the outside pressure, use the spectrum that the jet will have there. The 30 is Tuned by judgment. A cold jet alone would fade faster. But some fuel still burns in the open air, and its sound fades more slowly.

**Crackle** is a train of sudden pressure jumps with slow falls. Its measure is the skewness $S_d$ of the pressure's time derivative: about 3 gives continuous crackle, 9 intense crackle [35]. Falcon 9 launches reached 6 to 33 at 8.45 km [36]. Use

$$S_d=10\,e^{-[(\theta-65°)/25°]^2}\min\left[1,\max\left(0,\frac{0.7u_j/c-1}{2}\right)\right]$$

(Tuned). It is close to 10 for all chemical boosters at the loudest angle, 8.5 at 75°, about 4 at 90° and 0.1 at 120°, where the roar is smooth. It vanishes for jets slower than 1.4 times the speed of sound in air. To make it, advance each sample of the synthesized noise by a time proportional to its own pressure, and raise the factor until $S_d$ is reached.

**Start, shutdown and rough running** come from PRP-M7's pressure trace. The new gas pushes the air away, and the jet pushes along its final direction:

$$p(t+r/c)=2\left[\frac{\rho_a}{4\pi r}\frac{d\dot V}{dt}+\frac{\cos\theta}{4\pi rc}\frac{dF}{dt}\right]$$

where $\dot V$ is the volume flow of burned exhaust and $\theta$ the listener's angle defined above. A 0.4 s start of the worked engine is a push of 6.6 Pa at 60 m (110 dB, below 5 Hz), felt more than heard, under a roar whose level follows $F u_e$. Shutdown gives a slower suction. At low throttle and during the start, use the separated diameter for $D$, which raises the pitch, and add 5 dB below $St$ = 0.02 for the unsteady separation (Tuned). A hard start is a bang. With $m_u$ kg of unburned propellant and $Z=r/(0.26m_u)^{1/3}$ in m/kg^(1/3), the peak is $84/Z+270/Z^2+700/Z^3$ kPa (Sadovsky's formula, unconfirmed; one fifth of the energy goes into the blast, Tuned). One kilogram gives 930 Pa at 60 m, 153 dB. Chug is a tone at PRP-M9's frequency, 250 Hz for the worked engine. At ±10% it can reach 136 dB at 60 m, as loud as the roar.

**The worked stand**, dB, with $\Delta_d$ = 3.4 and no water benefit, 15 °C, 60% humidity:

| Place and angle | Overall | 16 | 31.5 | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k Hz |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 60 m, 60° | 135 | 113 | 121 | 126 | 129 | 129 | 127 | 124 | 120 | 116 | 110 |
| 60 m, 90° | 128 | 103 | 110 | 116 | 120 | 122 | 123 | 121 | 117 | 113 | 107 |
| 60 m, 120° | 125 | 98 | 106 | 111 | 116 | 118 | 119 | 117 | 114 | 111 | 105 |
| 150 m, 60° | 127 | 105 | 113 | 118 | 121 | 121 | 119 | 116 | 111 | 106 | 99 |
| 150 m, 120° | 116 | 90 | 98 | 104 | 108 | 110 | 111 | 109 | 105 | 100 | 93 |
| 1,000 m, 60° | 109 | 89 | 96 | 102 | 104 | 103 | 101 | 96 | 88 | 83 | 80 |
| 1,000 m, 75° | 107 | 84 | 92 | 97 | 101 | 101 | 100 | 96 | 88 | 84 | 81 |
| 1,000 m, 90° | 102 | 78 | 86 | 91 | 95 | 97 | 96 | 93 | 85 | 79 | 76 |
| Inside a bunker at 150 m and 120°, glazed slits | 68 | 60 | 61 | 61 | 60 | 56 | 51 | 44 | 34 | 23 | 10 |
| Same, open slits | 97 | 71 | 79 | 84 | 89 | 91 | 92 | 90 | 86 | 81 | 74 |

In one-third octaves from 16 Hz to 10 kHz, in dB:

- 60 m, 60°: 108, 111, 113, 115, 118, 120, 121, 123, 124, 124, 124, 124, 124, 124, 123, 122, 121, 120, 119, 118, 117, 115, 114, 113, 111, 110, 107, 104, 101
- 150 m, 120°: 85, 88, 90, 92, 95, 97, 98, 100, 102, 103, 104, 105, 106, 106, 106, 106, 106, 105, 104, 103, 102, 100, 99, 97, 95, 92, 89, 88, 87
- 1,000 m, 75°: 79, 82, 84, 86, 89, 91, 92, 94, 95, 96, 96, 97, 97, 96, 96, 95, 94, 93, 91, 88, 85, 82, 81, 80, 79, 78, 77, 76, 75

A person without hearing protection at 60 m would be hurt.

**The bunker** has concrete walls 0.46 m thick, 20 m² of them facing the stand (assumed), with two viewing slits of 0.10 by 0.61 m, as at White Sands [25]. A wall of mass $m''$ per square meter lowers sound by $20\log_{10}(m''f)-47$ dB (mass law, unconfirmed). Sound through an opening of area $S_o$ arrives inside at the outside level plus $10\log_{10}(S_o/A)$, with $A$ = 10 m² of absorption in the room (Tuned). With 25 mm glass in the slits the wall and the slits matter about equally, and what remains is a deep rumble. Open slits let in 29 dB more.

**Levels of real engines** at the loudest angle / at 90°, dB, without deflector or water:

| Engine (sound power, dB) | 100 m | 1 km | 10 km |
|---|---|---|---|
| Worked engine (177) | 134 / 127 | 112 / 105 | 88 / 79 |
| Redstone A-7 (183) | 139 / 133 | 118 / 112 | 95 / 87 |
| Atlas (190) | 147 / 141 | 126 / 120 | 105 / 97 |
| Falcon 9 (197) | 154 / 148 | 134 / 127 | 112 / 105 |
| Saturn V (203) | 160 / 154 | 140 / 134 | 119 / 113 |
| Space Launch System (204) | 161 / 154 | 140 / 134 | 120 / 113 |

Measured levels agree within 4 dB out to 12 km (section 8). Farther out, wind and temperature layers bend sound up or down. At 30 km the model is 9 dB too loud and at 50 km 25 dB, so **stop at 15 km** and report only "faint rumble possible" beyond. The octave of peak power agrees for the Saturn V but is about twice too high for the Falcon 9 and the Space Launch System.

**Cost.** 41 bands by 60 operations per source and listener, updated every 100 ms, 0.03 million operations per second. Waveform synthesis takes about 60 operations per audio sample.

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Every model above, with the same steps |
| Coast | Chemical and nuclear main engines are Off. Electric thrusters hold constant thrust between events, up to 0.01 m/s². Tanks run the equations of PRP-M17 with the free-fall or mixer coefficients. |
| Campaign | Electric propellant is a ledger. So is boil-off, once vents or refrigeration hold the pressure. Any other tank keeps the Coast equations. |

**Tanks in Coast** use the explicit midpoint method, with a step of at most 60 s and at most a quarter of the fastest time constant among gas, layer and vapor. After each step, gas above the vent setting is removed: $(p-p_{vent})V_u/(\gamma RT_u)$, taking $c_{p,u}T_u$ of energy per kilogram. Nothing is mixed or reset between regimes, so pressure doesn't jump. A tank that ends a burn at 3.00 bar with warm helium falls to 2.16 bar in an hour in either regime, and to 1.74 bar in a day, which takes about 1,900 steps.

**The exhaust** has no state of its own. PRP-M21 to M23 are functions of the PLUME packet, so warp changes nothing but how fast it changes. They never affect the engine, and nothing in them depends on where the player looks. A cloud left behind keeps its heat, start time and position. Fast plays sound without raising its pitch, and Coast has none.

**Leaving Live** requires every engine Off with its shutdown impulse delivered, valves shut, no transfer in progress and slosh settled. Cooldown hydrogen of a nuclear engine runs in Live for the first 10 minutes and is then released in pulses, each at its true time.

**Events solved exactly:** tank empty, tank at vent or relief pressure, inlet margin reached, thruster at its life limit, decay heat within radiator capacity.

**Delegated flights** ([foundations, section 4.4](00-foundations.md#44-delegated-flights)) run these models unchanged in a background job. For the certified table this document supplies damage $D$, starts, the exposures of PRP-M7 and PRP-M10, propellant left, and peak pressures.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| COMMAND | throttle, start, stop, mixture trim, steering angles, valves, heaters | |
| ENV | outside pressure and composition, gravity | |
| MASS | slosh amplitude | mass, position and flow of each propellant |
| FORCE | base pressure (04) | thrust vector and application point per engine, side load, vane forces, vent and pulse impulses |
| PLUME | exhaust of the drives of document 12 | per engine, below |
| HEAT | heat into each tank zone | heat from engine walls, nuclear core and power processors |
| POWER | bus voltage and available power | demand of pumps, thrusters, valves, heaters |
| FLUID | | mass, temperature and pressure of every tank zone, and all flows |
| LOAD | acceleration along each tank | chamber, manifold and tank pressures, oscillation amplitude and frequency |
| DOSE | | of a nuclear engine: fission and decay power in watts, position and axis of the core, shield layers and cone, share of fission products lost |
| HEALTH | the true copy: efficiency and valve faults | damage $D$, starts used, exposures, and the quantities in section 7 |

**The PLUME packet** carries, per engine, with values for the worked engine of PRP-M21 at mainstage:

| Field | Source | Example |
|---|---|---|
| Nozzle position and direction, thrust $F$, mass flow $\dot m$ | PRP-M2, M7, M12 | 93 kN, 44.9 kg/s |
| Exit pressure, Mach number, temperature, radius | PRP-M2 | 0.77 atm, 2.51, 2,196 K, 0.240 m |
| Isentropic exponent `gamma_s_exit`, gas constant | PRP-M1 | 1.171, 345 J/(kg K) |
| Propellant class | design | LOX/alcohol |
| Exhaust composition in moles, and soot share of mass | PRP-M1, M22 | H₂O 0.60, CO₂ 0.22, CO 0.12, H₂ 0.06; 2 × 10⁻⁶ |
| Radius at which the flow has separated, equal to the exit radius when full | PRP-M3 | 0.240 m |
| Tail-off: the thrust still to come if the engine were cut off now, or what is left of it once it has been, in seconds of full thrust. Both thrusts count at the outside pressure of the moment | PRP-M2, M7 | 0.86 s |

A reader gets everything else ($M_j$, $D_j$, $L$, $x_c$, $Y_{st}$, light, sound power) from these fields through the functions of PRP-M21 to M23, and the free-stream state from ENV. The wall layer, sodium and alumina come from the class. A test stand supplies nozzle height, deflector angle and water flow as part of its own design.

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Liquid engine, from its map | 20: shaft, valves 4, walls 2, chill metal, controller 2, pressure, damage, exposures 3, starts, igniters, phase, timer, throat | 400, with 10 powers, roots or exponentials | 10 ms |
| Gimbal, two axes, or one vane | 4 | 30 | 10 ms |
| Solid motor | 5 | 80 | 20 ms, 10 ms for thrust |
| Hybrid motor | 6 | 300 | 10 ms |
| Small thruster | 3 | 20 | pulse, exact |
| Tank | 7: pressurant, vapor, gas energy, layer energy, bulk mass and energy, regulator | 200 | 20 ms Live, 60 s Coast |
| Bottle or transfer line | 3 | 40 to 60 | 20 ms |
| Nuclear engine, added to the liquid engine | 16: delayed group, power, fuel temperature, drums, damage, starts, decay groups 10 | 180 | 10 ms |
| Electric thruster | 5 | 40 | 1 s Live, by event in Coast |
| Exhaust jet, per engine | none, table 92 KiB | 150 | 10 ms |
| Light totals, per engine | none | 300 | each frame |
| Sound, per source and listener | none | 2,500 | 100 ms |
| Cloud after shutdown | 4: heat, start time, position 2 | 20 | 100 ms |

A 33-engine booster with two tanks takes about 15,000 operations per 10 ms step, a few microseconds. An engine map takes about 7 KiB. All loops have fixed counts.

## 7. Limits handed to document 10

| Quantity | Limit | What follows |
|---|---|---|
| Inlet suction margin $Y/Y_{req}$ | below 1; so low that flow falls below 5% of rated | cavitation wear and head loss; flame-out, and with a peroxide turbine overspeed |
| Gas at the pump inlet | above 2% by volume | flame-out, and with a peroxide turbine overspeed |
| Turbine inlet temperature $T_t$ | 1.1 times rated | blade failure |
| Shaft speed | 1.15 times rated, 1.10 for light engines, 1.20 for sturdy ones | burst |
| Start exposures (PRP-M7) | hidden limits fixed at build | no ignition; bearing or seal distress |
| Chamber pressure | 1.2 times rated | burst at 1.5 times, 1.35 for light engines, 1.8 for sturdy ones |
| Wall temperature | table in PRP-M6 | coking, burn-through, hot-gas leak |
| Coolant's pressure on the throat wall | what $t_{min}$ of PRP-M6 allows without its 1.4 | wall crushed inward, hot-gas leak |
| Chug margin, actual over needed $\Delta p/p_c$ | below 1 | oscillation, valve and line fatigue |
| Instability exposure (PRP-M10) | hidden limit fixed at build | burn-through |
| Separation margin $p_{wall}/p_{sep}$ | below 1 | side load on actuators and nozzle |
| Unburned mass at ignition | spike above the burst value of chamber pressure in this table | hard start |
| Gas generator or burner flow | below 5% of rated | flame-out, shutdown |
| Damage $D$ | 0.8 warning, 1 end of design life | rising failure rate |
| Tank pressure | relief, burst, below outside pressure | vent, rupture, buckling (03) |
| Pressurant bottle | 1.1 times regulator setting | blowdown, falling thrust |
| Mixture ratio | ±10% of design | hot streaks, higher wall heat |
| Jet vane area | below 50% of new | weak control |
| Solid motor pressure | case rating | rupture |
| Reactor fuel temperature | 1.05 times rated | fuel loss |
| Cooldown flow | less than decay heat needs | core damage |
| Water touching the jet on a wet deflector | below 1 kg per kg of exhaust | outflow above 1,300 K, plate and concrete torn away (09) |
| Electric thruster propellant used | allowance in PRP-M20 | loss of thrust or efficiency |

**Time from first sign to burst** (median, Tuned): blade failure 0.02 s; overspeed 0.1 s; instability 0.5 s; side load 0.5 s; bearing or seal distress 5 s; wall burn-through 10 s; hot-gas leak 30 s. Hard starts, bursts and ruptures give no warning.

## 8. Validation

Of the script's 502 comparisons, 372 are checked and pass, 17 are checked and miss, and 113 are fits, where a setting or a tolerance was chosen with the case in view. Three of the fits lie outside their tolerance, and the table calls them misses (PRP-V16, V18 and V35). The script runs in one to two minutes. The rest are targets for the real implementation: V37 to V49, most of them component tests, whose results come from the scripts, another component test (V17) and headless missions (V19, V20). A source marked "memory" was not found and is unconfirmed.

| Case | What | Tolerance | Result | Source | Status |
|---|---|---|---|---|---|
| PRP-V1 | Check solver against CEA 3.3.4: $c^{\ast}$ and vacuum $I$ at 14 conditions | 0.2% | worst 0.06% | [1], [5] | Pass |
| PRP-V2 | Table interpolation: 60 points for each of 6 pairs; 22 engines; the two worst places found by a dense scan | 0.1%; 0.1%; 0.25% | worst 0.083%; 0.007%; 0.20% | Analytic | Pass |
| PRP-V3, V4 | Specific impulse, vacuum and sea level, 22 engines | 2.5% | next table | Next table | 13 pass, **2 miss**, 19 fit |
| PRP-V3 | Throat diameter, RL10A-3-3A and -3-3 | 3% | −0.5%, +1.8% | [3] | Pass |
| PRP-V5 | Eight nozzles, full or separated at sea level | all | 8 of 8, two trivial | Memory, J-2 [16] | Pass |
| PRP-V6 | Pump power: F-1; J-2 fuel, oxidizer; Redstone A-7; RD-180 balance. Turbine flow: F-1, A-7 | 10%; flow 15% | +0.3%; +3.2%, −2.9%; 0.0%; −9.1%. +7.7%, −12% | [42], RD-180 memory | Pass |
| PRP-V7 | RS-25 throat, 144 against 163 MW/m²; RL10A-3-3A jacket heat | 20%; 10% | −11.8%; +1.6% | Memory; [3] | Pass; fit |
| PRP-V8 | Engine transient, 10 ms against 1 ms, 5 cycles | 0.5% | 0.05% | Analytic | Pass |
| PRP-V9 | Shuttle motor: mean pressure, web burn time, vacuum $I$ | 10%, 5%, 2.5% | +5.0%, −4.2%, −1.7% | [11], throat and web memory | Pass |
| PRP-V10 | Grain mass balance | 0.5% | 0.008% | Analytic | Pass |
| PRP-V11 | Nitrogen and hydrazine thrusters | 5% | −4.3%, −1.6% | Memory | Pass |
| PRP-V12 | Adiabatic helium expulsion; 20 ms against 2 ms; mass and energy balance | 0.3%; 0.5%; 10⁻⁶ | −0.08%; below 0.001%; met | Analytic | Pass |
| PRP-V13 | Nuclear engines on their stand: NRX-A6 power; its $I$; $I$ of Pewee | 5% | +3.8%; **−5.5%**; +0.7% | [14]; memory | Pass; **miss**; pass |
| PRP-V13 | Nuclear engine, NERVA flight design: $I$ | 5% | −1.5% | [14]; memory | Pass |
| PRP-V13 | XE′ power, with one of two published flows. Its $I$ lacks an area ratio and is not scored | 5% | +2.4% | [14] | Fit |
| PRP-V13 | Nuclear engine start, 10 ms against 1 ms | 0.5% | −0.01% | Analytic | Pass |
| PRP-V14 | Thrust, NEXT; NSTAR thrust, flow, $I$ | 3% | −0.3%; 0.0%, −0.5%, −0.9% | [12], [13] | Pass |
| PRP-V14 | SPT-100D thrust; $I$ | 5% | **−5.1%**; +0.5% | [15] | **Miss**; pass |
| PRP-V14 | NEXT flow, $I$; SPT-100B thrust, $I$ | 3%; 5% | +0.2%, −0.8%; −2.3%, −2.3% | [12], [15] | Fit |
| PRP-V15 | Chug limit against a separate curve fit, 4 points | 15% | +8%, +10%, +13%, **+18%** | [3] | 3 pass, **1 miss** |
| PRP-V21 | Tank in Coast: 1 h against Live, 24 h against a converged solution; gas vented in 5 days | 0.1%, 5 K | 0.002%, 0.002 K; 0.04% | Analytic | Pass |
| PRP-V22 | Helium bottle, adiabatic, final temperature | 0.1% | −0.03% | Analytic | Pass |
| PRP-V24 | Shock-cell length at $q$ 0.74 and 1.25, flow solution against the formula | 10% | +1.2%, **−10.3%** | Analytic | Pass; **miss** |
| PRP-V24 | Outline formula against the flow solution, 4 values of $q$ | 10% | worst −3.7% | Analytic | Fit |
| PRP-V24 | Mach disk position: flow solution; formula, worst of 11 points | 10% | −8.5%; −6.1% | [22] | Pass |
| PRP-V25 | Core length: Mach 2.22 cold jet; engines of 150,000 and 80,000 lbf | 20% | −2.6%; +12%, **+67%** | [37]; [38] | 2 pass, **1 miss** |
| PRP-V25 | Axis temperature 95, 137 and 180 ft below an engine | 20% | **+46%**, +1.3%, +1.1% | [38] | 2 pass, **1 miss** |
| PRP-V26 | Momentum and exhaust conserved along the jet | 2% | −0.7%, −1.3% | Analytic | Pass |
| PRP-V27 | V-2 flame: hottest gas against 2,200 to 2,500 K | 150 K | +32 K from the middle | [28] | Pass |
| PRP-V27 | V-2 shock cells: spacing at 700 and 1,400 ft/s; number | 20% | −13%, **+21%**; **3.4 against 8 or 9** | [28] | 1 pass, **2 miss** |
| PRP-V28 | Kerosene brightness temperature; alcohol jet against the sky; solid motor emittance | 100 K; –; 13% | −16 K; 0.8 of the sky; +11% | [29], [32] | Fit |
| PRP-V30 | Sound power: Space Launch System; Saturn V | 3 dB | +1.6; −0.2 | [40]; [39] | Pass; fit |
| PRP-V30 | Loudest level: Space Launch System at 1.48, 12.1, 30.4, 49.5 km | 5 dB | +0.9, +1.7, **+9.4, +24.8** | [34] | 2 pass, **2 miss** |
| PRP-V30 | Loudest level: Falcon 9 at 8.45 km, Saturn V at 5.6 km. Atlas on its stand at 1,067 m | 5 dB | −1.0, +0.1; +3.7 | [36], [39]; [26] | Pass |
| PRP-V30 | Air absorption at 1 kHz | 5% | −1.1% | Memory | Pass |
| PRP-V32 | Combustion files against the check solver, 7 pairs at 60 points each: $c^{\ast}$ and vacuum $I$; mole fractions in the exhaust | 0.2%; 0.01 | worst 0.15%; 0.005 | [1] | Pass |
| PRP-V32 | The same at 300 more points each, 200 of them where the gas changes fastest. Temperature, molar mass, $\gamma_s$, sound speed and frozen heat capacity in the chamber; equilibrium heat capacity | 0.5%; 5% | worst 0.44%; 3.0% | [1] | Pass |
| PRP-V32 | The same points. $c^{\ast}$, vacuum $I$, frozen over shifting $I$, molar mass at the exit; pressure, temperature, Mach number and $\gamma_s$ at the exit; mole fractions there | 0.3%; 3%; 0.01 | worst 0.21%; 1.5%; 0.005 | [1] | Pass |
| PRP-V32 | Viscosity in the chamber against simple kinetic theory, the same points | 25% | worst +20% | [67] | Pass |
| PRP-V33 | RP-1 file against NIST's measurements: density at 296 K; viscosity at 313 K of the same sample and of three others | 1%; 5% | +0.4%; +4.9%, −1.8%, −3.1%, −3.4% | [54] | Pass |
| PRP-V33 | RP-1 file against reference models: conductivity at 289 K; heat capacity at 293 K | 5% | +1.5%; +3.7% | [65]; [56] | Pass |
| PRP-V33 | 90% peroxide file: vapor pressure at 448 K, against the handbook's calculated table | 10% | +4.1% | [52] | Pass |
| PRP-V33 | 75% alcohol file: viscosity at 343 K; vapor pressure at 316, 381 and 424 K | 5% | −0.3%; +1.9%, −1.4%, −0.4% | [47]; [57] | Pass; fit |
| PRP-V33 | Peroxide files of 98%, 90% and 76% against a maker's table: density; viscosity and heat capacity | 0.5%; 2% | worst −0.05%; +0.8% | [75] | Pass |
| PRP-V33 | 75% alcohol file: density at 283, 293, 303 and 313 K; conductivity at 299 and 338 K | 0.5%; 5% | worst −0.08%; −2.6% | [74]; [77] | Pass |
| PRP-V33 | Latent heat at 298 K: three peroxide files, from heats of formation; 75% alcohol file, from the pure liquids | 2% | worst +0.4%; +0.1% | [5], memory; [76] | Pass |
| PRP-V33 | Files of oxygen at 70, 90 and 110 K, hydrogen at 16, 20 and 26 K, methane at 100, 120 and 150 K and nitrogen at 80 and 100 K, against surveys by NASA and the National Bureau of Standards: density and latent heat; vapor pressure; heat capacity; viscosity; conductivity | 0.5%; 2%; 5%; 7%; 9% | worst −0.3%; +1.3%; +4.1%; +4.5%; +6.3%. Nothing judges colder liquid, where the sources differ by up to 21% ([README of the tables](../../oracles/stand/README.md#liquids)) | [68] to [73] | Pass |
| PRP-V34 | Turbine inlet of the Redstone A-7 from 76% peroxide; files of 76%, 90% and 98% against the check solver; $c^{\ast}$ of 13 strengths against a gas that keeps its composition | 2%; 0.5%; 0.5% | −0.1%; 0.01%; 0.18% | [42]; [1]; Analytic | Pass |
| PRP-V34 | The same file at 13 strengths against the check solver: molar mass, $\gamma$, heat capacity, sound speed, share of steam; viscosity against simple kinetic theory | 0.5%; 25% | worst 0.07%; +9% | [1]; [67] | Pass |
| PRP-V35 | Pressure lost by gas heated in a narrow chamber, as a share of $p_c$: $0.21/(A_c/A_t)^2$ against heated flow, 60 cases | 0.01 | worst 0.007 | Analytic | Fit |
| PRP-V35 | Chamber pressure with the turbine valve at 1.1: engine transient against the root of its equations | 0.1% | 1.070, below 0.001% | Analytic | Pass |
| PRP-V35 | Friction in the cooling jacket: rule against a sum along the wall, 60 cases with five liquids | 20% | worst −16% | Analytic | Fit |
| PRP-V35 | Turbopump mass from torque: 13 turbopumps | 25% rms | 17% rms | [42] | Fit |
| PRP-V35 | The same rule for the oxygen and the hydrogen pump of the RS-25, as designed in 1973 | 30% | +28%, **+68%** | [42] | Pass; **miss** |
| PRP-V35 | Share of the turbopumps in the mass of six engines, against 0.20 | 0.06 | worst **+0.064** | [42]; [6], [7], [9], [79], [81] | **Miss** |
| PRP-V35 | Mass over the fit of 600 engines drawn at random, 5 kN to 8 MN: lightest; heaviest sturdy one or one with tubes; heaviest conventional one with two plain walls | 55%; 80%; 200% | 0.78; 1.62; 2.22 | Analytic | Pass |
| PRP-V35 | Mass over the fit of 300 default engines; most that one of 3,600 steps toward a price takes off an engine | exact; 0.1% | exact; 0.03% | Analytic | Pass |
| PRP-V35 | Time for a peroxide turbine without load to pass 1.2 times rated speed: shaft equation against its closed form | 2% | 0.071 s, +1.2% | Analytic | Pass |
| PRP-V36 | Files of nitrogen tetroxide, hydrazine, MMH, UDMH and Aerozine-50 at 280 and 340 K against RocketProps, which comes in part from the same handbooks: density; vapor pressure; latent heat and heat capacity; conductivity; viscosity. Three columns that differ for a known reason are left out | 0.5%; 10%; 5%; 2%; 7% | worst −0.48%; −7.2%; +3.6%; +0.8%; −6.5% | [64] | Fit |
| PRP-V36 | Latent heat of nitrogen tetroxide at 300 and 350 K against heats of formation | 5% | −0.01%, −2.3% | JANAF tables | Fit |
| PRP-V37 | First engine: thrust of the nozzle at sea level, at half an atmosphere and at a tenth, over its thrust in vacuum less outside pressure times exit area; flow at sea level over flow in vacuum: 1 | 0.01% | 1 | Analytic | Target |
| PRP-V37 | Thrust of the first engine's nozzle in vacuum: 111.4 kN | 1% | 111.45 | [Script of the articles](../design/articles/checks/check_engine_and_tank.py) | Target |
| PRP-V37 | The same nozzle at half the outside pressure: pressure at its edge over that at which the jet leaves the wall, over the same at sea level, 2 | 0.1% | 2 | Analytic | Target |
| PRP-V37 | The same nozzle at 17% of its pressure: 1 if the answer says that the jet leaves the wall at sea level and that the nozzle flows full in vacuum | exact | 1 | Analytic | Target |
| PRP-V37 | A pump of each liquid with its flow, inlet, outlet, density and efficiency given: power over $\dot m(p_{out}-p_{in})/(\rho\eta)$, 1 | 0.1% | 1 | Analytic | Target |
| PRP-V38 | Gas of the first engine: $c^{\ast}C_F/g_0$ over ideal $I$ in vacuum: 1. The edge of a table holds beyond it: $c^{\ast}$ at a mixture ratio of 2.4 over that at 2, and density of 75% alcohol at 520 K over that at the end of its file, 480 K: 1 | 0.01% | 1 | Analytic | Target |
| PRP-V38 | The answer says whether a mixture ratio, 1.3 or 2.4, and a temperature, 400 or 520 K, lie outside the table: 1 if it says so rightly | exact | 1 | Analytic | Target |
| PRP-V39 | Mass over the fit of 300 alcohol engines that close, drawn at random from what the Bench offers: throat 0.1 to 0.9 m, 10 to 40 bar, area ratio 3 to 40. Lightest: at least 0.55. Heaviest sturdy one: at most 2.0. Heaviest of another build: at most 3.0 | at least 0.55; at most 2.0; at most 3.0 | 0.64; 1.84; 2.33 | Analytic | Target |
| PRP-V39 | Most that one step of 5% toward a price takes off such an engine: at most 0.1% | at most 0.1% | 0.02% | Analytic | Target |
| PRP-V39 | Mass by the fit at 111 kN, 16 bar and an area ratio of 4, sturdy, conventional and light: 207, 161 and 85 kg | 1% | 206.5; 160.1; 84.8 | PRP-M4 | Target |
| PRP-V40 | Throat of the first engine at full thrust: heat into the wall, 8.68 MW/m²; heat flux at which the film breaks, 12.99 MW/m² | 2% | 8.681; 12.990 | [Script of the articles](../design/articles/checks/check_engine_and_tank.py) | Target |
| PRP-V40 | Its cold side over the boiling point of the alcohol: 5 K | 0.5 K | 5.0 | PRP-M6 | Target |
| PRP-V40 | The whole run on the stand: mixture ratio 1.30 | 1% | 1.300 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V40 | The same: the hot side of the wall has made 90% of its way 1.65 s after the start command | 0.1 s | 1.65 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V41 | Peroxide through the first engine's turbine at full thrust, by the balance of its pumps and in the whole run: 0.656 kg/s. The whole run takes 19.7 kg | 2% | 0.6564; 19.69 | [Script of the articles](../design/articles/checks/check_engine_and_tank.py) | Target |
| PRP-V41 | It begins 0.3 s after the start command, and all but a thousandth of a second's flow has gone 1.15 s after the cutoff command | 0.05 s | 0.30; 1.15 | PRP-M7 | Target |
| PRP-V42 | Time from the first thrust to 90% of the pressure: peroxide turbine 0.77, expander 1.89, oxygen-rich staged 2.52, fuel-rich staged 3.93, full flow 2.22, gas generator 0.77 s | 0.05 s | as wanted | PRP-M7 | Target |
| PRP-V42 | Impulse of the pressure after cutoff in the same order: 1.05, 0.085, 0.45, 0.45, 0.42, 0.37 s | 10% | 1.042; 0.090; 0.456; 0.456; 0.425; 0.376 | PRP-M7 | Target |
| PRP-V42 | First engine, 30 s: first pressure 0.31 s after the start command; highest pressure at 1.3 s; last flow 3.2 s after the cutoff command. Pressure gone after a cutoff 1.2 and 1.9 s into the thrust: 0.70 s; after one 2.1 s into it: 3.07 s | 0.05 s | 0.30; 1.30; 3.19; 0.70, 0.70; 3.07 | [First static firing](missions/first-static-firing.md); PRP-M7 | Target |
| PRP-V42 | The same: highest pressure over the rated one, 1.09 | 1% | 1.0898 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V42 | The same: farthest from the rated pressure between 2 s and the cutoff, in percent of it: 0 | 0.5% | 0.21 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V42 | The same, on the stand: flow of oxygen and of alcohol, chamber pressure and thrust at the start command and 4 s after the cutoff command: 0 | exact | 0 | Analytic | Target |
| PRP-V42 | First engine asked for 0.7 and for 1.07 of its rated pressure from the start: settles at 0.70 and 1.07 | 0.5% | as wanted | PRP-M7 | Target |
| PRP-V42 | An RS-25 11 s after its start command: 206.4 bar. First engine, highest speed over the highest of its trace: 1 | 0.5% | as wanted | Analytic | Target |
| PRP-V42 | First engine on the stand for 20 s: time from the cutoff command to half the pressure and to 10%, and the impulse of the thrust after it, over those of a run of 30 s: 1 | 2% | 1 | Analytic | Target |
| PRP-V43 | First engine against its [file of 412 moments](reference/first-static-firing.csv), each met within 0.02 s: chamber pressure and speed of the shaft, in percent of the rated ones, and the openings of the three valves | 0.5% | worst 0.04% | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V43 | The whole run on the stand against the same file, each moment met within 0.05 s: chamber pressure; flow of oxygen, flow of alcohol; thrust; hot side of the throat wall | 1%; 0.3 kg/s; 1.5 kN; 10 K | | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V43 | Radius of the jet at the nozzle at 5, 28, 40 and 100% of the pressure of a start and at 31, 17 and 10% of a shutdown: 0.147, 0.216, 0.240, 0.240; 0.234, 0.163, 0.147 m | 3% | worst +1.1% | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V44 | Worked example of PRP-M2, methane with a gas generator: specific impulse in vacuum 322.8 s and at sea level 287.2 s; thrust there 890 kN; flow 315.9 kg/s; throat 0.263 m; exit 1.177 m | 0.5% | 322.8; 287.2; 889.7; 315.9; 0.2632; 1.1772 | PRP-M2 | Target |
| PRP-V44 | The same: mixture ratio in the core 3.67 and at the wall 1.43; share of the flow in the wall layer 0.093; share through the turbine, with pumps to 145.25 and 165.25 bar, 0.041; impulse of its exhaust 136 s | 1% | 3.667; 1.435; 0.0930; 0.0410; 136.3 | PRP-M2, M5 | Target |
| PRP-V44 | The same: combustion efficiency 0.975, kinetics 0.9975, boundary layer 0.9908, divergence 0.991 | 0.0005 | as wanted | PRP-M2 | Target |
| PRP-V44 | First engine at full thrust: exit Mach number 2.51 and temperature 2,196 K; specific impulse with the turbine's exhaust 209.6 s at sea level and 250.6 s in vacuum; thrust with it 93.8 and 112.1 kN; pumps to 20.9 and 26.0 bar with 133 kW; 49.2 kg of peroxide aboard; 0.747 m long | 0.5% | 2.509; 2,194.5; 209.59; 250.58; 93.76; 112.10; 20.85; 26.02; 133.1; 49.23; 0.7469 | [First static firing](missions/first-static-firing.md); [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V44 | From the injector to its throat 0.389 m; outer wall 1.0 mm; 101 holes in the injector; hot wall above and below the throat 0.490 and 0.438 m²; peroxide aboard for 30 s at full thrust, 19.7 kg | 1% | 0.3891; 1.0; 101; 0.4897; 0.4384; 19.69 | [Table of the Bench](../design/articles/03-liquid-engine.md#35-calculated-figures) | Target |
| PRP-V44 | Its mass, 234.1 kg, and that with one value changed: wall of 4 mm 269.8, characteristic length of 1.4 m 251.8, lowest inlet of 1.3 bar 252.8, alcohol at 20 m/s 244.4 kg | 0.5% | 234.13; 269.80; 251.78; 252.83; 244.42 | [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V44 | Push of its turbine's exhaust, 0.65 kN; pressure at the edge of its nozzle over that at which the jet leaves the wall, 3.2 | 1% | 0.651; 3.199 | [First static firing](missions/first-static-firing.md); PRP-M3 | Target |
| PRP-V44 | Its flow over the sum of its three parts; torque of the pumps over power by speed; side force of a jet off the wall over 0.3 times the outside pressure on the bare ring, and its area ratio over that of its diameter: 1. Diameters of exit and chamber against the throat times the root of their area ratios: 0 | 0.1% | 1; 0 | Analytic | Target |
| PRP-V44 | Bursting pressure of the chamber over the rated one, sturdy, conventional and light: 1.8, 1.5, 1.35. Bursting speed of the shaft over the rated one: 1.2, 1.15, 1.1 | 0.001 | as wanted | PRP-M4 | Target |
| PRP-V45 | Pressure that the first engine's pumps need at 10,000 rpm, oxygen and alcohol: 144 and 120 kPa. Speed that a lowest inlet pressure of 1.5, 2, 2.5 and 3 bar allows: 9,000, 12,200, 14,500 and 15,300 rpm | 1% | 144.5; 120.0; 8,991; 12,221; 14,510; 15,245 | PRP-M8 | Target |
| PRP-V45 | Chamber pressure over the rated one with so little gas pressure in both tanks that the oxygen pump has 90, 80, 70, 60, 50, 40 and 20% of what it needs over the vapor pressure: 0.925, 0.86, 0.79, 0.71, 0.63, 0.53, 0.31; with 3 bar and 1.5 m of liquid over both pumps: 1.016 | 0.01 | 0.925; 0.860; 0.790; 0.712; 0.627; 0.534; 0.310; 1.016 | PRP-M8; [First static firing](missions/first-static-firing.md) | Target |
| PRP-V45 | Suction margin that the model gives, over the one from its own inlet pressure and need: 1 | 0.5% | 1 | Analytic | Target |
| PRP-V46 | Cooling jacket of the first engine at 8, 10, 12, 15, 18 and 20 m/s: gap 3.71, 2.97, 2.47, 1.98, 1.65, 1.48 mm; pressure drop over $p_c$ 0.072, 0.121, 0.187, 0.323, 0.511, 0.67 | 1% | as wanted | PRP-M6 | Target |
| PRP-V46 | The same speeds: heat flux at which the film breaks 9.49, 10.61, 11.62, 12.99, 14.23, 15 MW/m² | 0.5% | as wanted | PRP-M6 | Target |
| PRP-V46 | Alcohol leaving the jacket: 350 K | 2 K | 350.2 | [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V46 | Total heat into the walls over what the alcohol takes up: 1. Wall that the throat needs 2.36 mm; load on the wall 16.9 bar; what it holds 25.1 bar | 1% | 1; 2.356; 16.90; 25.11 | PRP-M6; [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V46 | Highest chamber pressure of the throat with two plain walls and the thinnest that holds: nickel with alcohol at 15 and 20 m/s 23 and 19.5 bar; steel at 15 m/s 16 bar; copper alloy at 15 and 20 m/s 21 and 26 bar | 3% | 22.65; 19.43; 15.97; 20.65; 25.63 | PRP-M6 | Target |
| PRP-V46 | Hot side of the throat wall in steel of the same thickness 1,161 K; in nickel with 46% of the alcohol 835 K | 10 K | 1,161.4; 835.9 | [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do); [First static firing](missions/first-static-firing.md) | Target |
| PRP-V46 | With 40% of the alcohol the film breaks: 1,100 K after 0.4 s | 0.1 s | 0.38 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V46 | The same: 1,728 K, where nickel melts, after 1.6 s | 0.3 s | 1.60 | [First static firing](missions/first-static-firing.md) | Target |
| PRP-V47 | A flame 0.05, 0.07, 0.08, 0.10 and 0.12 s behind the propellant: highest pressure over the rated one 1.32, 1.71, 1.88, 2.19, 2.45, and 2.45 for the last over the whole run, where a flame that is there first gives 1.09 | 1% | 1.318; 1.710; 1.882; 2.187; 2.445; 1.090 | [Liquid engine](../design/articles/03-liquid-engine.md#38-controls) | Target |
| PRP-V47 | Propellant gathered in 0.08 s, 0.13 kg, and in 0.9 s, 0.27 kg | 2% | 0.1313; 0.2696 | PRP-M7 | Target |
| PRP-V47 | Propellant gathered with the flame there first; pressure of a chamber not lit within 1 s, and its three valves 3 s after the start command; pressure in the chamber 0.01 s after a pump has lost its liquid; time to cool a pump that is cold: 0 | exact | 0 | PRP-M7 | Target |
| PRP-V47 | Without a starter the engine settles at 3% flow, a share of 0.03 | 0.003 | 0.0294 | PRP-M7 | Target |
| PRP-V47 | The same with inlets 1.5% of $p_c$ above the rated ones: at most 0.05. With 3% it starts, to a share of 1.01 | 1% | 0.044; 1.013 | PRP-M7 | Target |
| PRP-V47 | Time to 1.2 times rated speed after the oxygen, the alcohol or both are lost: 0.22, 0.14 and 0.07 s | 0.01 s | 0.214; 0.142; 0.071 | PRP-M7 | Target |
| PRP-V47 | Highest speed over the rated one after the loss of oxygen, alcohol and both, the turbine valve starting to close at once: 1.05, 1.10, 1.35 in 0.25 s and 1.17, 1.30, 2.6 in 1.2 s | 1% | 1.055; 1.096; 1.347; 1.170; 1.294; 2.609 | PRP-M7 | Target |
| PRP-V47 | Chilldown of the first engine's pump from 285 K: 66 s and 10 kg of oxygen | 2% | 66.3; 9.95 | PRP-M7 | Target |
| PRP-V48 | Chug at $\Theta/\tau_b$ of 0.5, 1, 2 and 4: needed $\Delta p/p_c$ 0.329, 0.221, 0.131, 0.0721; frequency by $\tau_b$ 0.364, 0.323, 0.292, 0.273 | 0.5% | as wanted | PRP-M9 | Target |
| PRP-V48 | Worked example: needed $\Delta p/p_c$ 0.104; lowest throttle 0.63; first tone 1,976 Hz; index 0.788 plain, 0.263 with baffles and cavities. First engine: no chug above 0.83 of rated pressure, there 231 Hz; first tone 1,562 Hz; index 0.313 | 1% | 0.1039; 0.6308; 1,975.9; 0.7884; 0.2628; 0.8297; 230.9; 1,562.1; 0.3131 | PRP-M9, M10; [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V48 | Engines that become unstable in 150 s at an index of 0.3, 0.4, 0.5 and 0.6: 0.414, 4.9, 43.4 and 97.6%. At 0.6 after one series of tests 31.3%, after two and after three 3.68% | 1% | 0.4137; 4.896; 43.39; 97.65; 31.27; 3.681 | PRP-M10 | Target |
| PRP-V48 | Damage of the first engine after 1 start and 30 s, 3 starts and 300 s at 107% pressure, 1 start and 60 s with the turbine 25 K hotter: 0.215, 0.858, 0.2815. Losses at $D$ = 1: 0.01 in combustion, 0.05 in the pumps | 0.5% | 0.2150; 0.8577; 0.2815; 0.01; 0.05 | PRP-M11 | Target |
| PRP-V48 | Vibration at full and half flow 10 and 5 $g_0$ rms, and at full flow in the middle and at the end of the last tenth of the bearing's life 30 and 50 $g_0$ rms | 0.5% | as wanted | PRP-M11 | Target |
| PRP-V49 | First engine with one value changed at a time, each of the 41 lines of the table: thrust, specific impulse at sea level and in vacuum, dry mass, throat wall, pump speed. Largest difference: 0 | 0.5% | 0.07% | [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V49 | The same: peroxide flow, wall needed, flux over burnout, lowest pressure without chug, tone index. Largest difference: 0 | 1.5% | 0.8% | [Table of the Bench](../design/articles/03-liquid-engine.md#34-what-single-changes-do) | Target |
| PRP-V31 | Redstone A-7 sea-level $I$ against the mean of four flights, 216.4 s | 2.5% | **+3.0%** | [41] | **Miss** |
| PRP-V31 | A-7 shutdown impulse against 1.0 s, longer schedule | 10% | +5.3% | [41] | Fit |
| PRP-V31 | A-7 cut off on its pad, time until chamber pressure is gone, 0.73 s: shorter schedule; longer | 10% | −4.5%; **+326%** | [41] | Pass; **miss** |
| PRP-V16 | RL10A-3-3A, first start on a stand and in space: time from the command to 90% of its pressure; impulse to the end of the record, 4 and 3 s | 10% | +6.3%, +1.9%; +5.9%, **+14.0%** | [19] | Fit; fit, **miss** |
| PRP-V16 | The same engine started again on the stand: time; impulse in 4 s | 10% | +6.3%; +4.1% | [19] | Fit |
| PRP-V16 | Started again in space: time; impulse in 4 s | 10% | **−25.3%**; **+64%** | [19] | **Miss** |
| PRP-V16 | Nine starts, first and second, on the stand and in space: mean time to 42% of the pressure, 1.93 s | 10% | −0.3% | [19] | Fit |
| PRP-V16 | Impulse after cutoff on the stand and in space, 0.080 and 0.089 s of full thrust | 10% | +6.2%, −4.0% | [19] | Fit |
| PRP-V17 | Shuttle motor thrust trace from grain drawings | 5% | | [11] | Target |
| PRP-V18 | Closed hydrogen tank at rest, 83% full: steady rate of pressure at 0.35, 2.0 and 3.5 W/m² | 20% | −2.2%, −1.8%, −1.0% | [20] | Fit |
| PRP-V18 | The same tank 49% full, at 2.0 and 3.5 W/m² | 20% | +7.2%, −7.7% | [20] | Fit |
| PRP-V18 | The same tank 29% full, at 2.0 and 3.5 W/m² | 20% | −19.9%, **−28.5%** | [20] | Fit; **miss** |
| PRP-V19 | S-IVB coast and restart, propellant and pressure | 2% of load | | | Target |
| PRP-V20 | Dawn propellant used over the mission | 2% | | | Target |

PRP-V23 (exit pressure from published thrust) and V29 (deflector water) are calculations without a published value to compare with.

Jet vanes, alcohol engine and peroxide thrusters fly in the [Mercury-Redstone reconstruction](missions/suborbital-mercury-redstone-3.md).

**Specific impulse by engine**, model / published, in seconds. Published values come from [2], [3], [6], [7], [8], [9] and [79] to [84]; "m" marks memory.

| Engine | $p_c$ bar, $\varepsilon$, $MR$ | Vacuum | Sea level |
|---|---|---|---|
| **Checked** | | | |
| RL10A-3-3A | 32.8, 61, 5.0 | 442.7 / 444.4 (−0.4%) | |
| RL10B-2 | 43.6, 280, 5.88 | 457.6 / 465.5 (−1.7%) | |
| Vinci | 60, 240, 6.1 | 457.6 / 457.2 (+0.1%) | |
| HM7B | 37, 83.1, 5.0 | 444.7 / 444.6 (0.0%) | |
| J-2 | 52.6, 27.5, 5.5 | 428.2 / 421 (+1.7%) | |
| Vulcain 1 | 100, 45.1, 5.3 | 436.1 / 431 (+1.2%) | |
| Vulcain 2 | 117.3, 58.2, 6.1 | 437.5 / 429 (+2.0%) | |
| RD-0120 | 219, 85.7, 6.0 | 452.2 / 455 (−0.6%) | 356.8 / 354 (+0.8%) |
| LE-7 | 127, 52, 5.9 | 444.0 / 446 (−0.5%) | 344.2 / 349 (−1.4%) |
| LE-7A | 120, 51.9, 5.9 | 443.9 / 440 (+0.9%) | 338.5 / 338 (+0.1%) |
| Redstone A-7 | 21.9, 3.61, 1.32 | 250.3 / 265 (**−5.6%**) | 222.8 / 235 (**−5.2%**) |
| **Fit** | | | |
| RL10A-3-3 | 26.6, 57.1, 5.0 | 441.2 / 444 (−0.6%) | |
| RS-25 | 206.4, 69, 6.03 | 448.9 / 452.3 (−0.7%) | 367.5 / 366 (+0.4%) |
| F-1 | 67.7, 16, 2.27 | 309.2 / 304.1 (+1.7%) | 267.6 / 265 (+1.0%) |
| H-1 | 48.6, 8, 2.23 | 293.0 / 289 (+1.4%) | 263.9 / 263 (+0.3%) |
| Merlin 1D | 97, 16, 2.34m | 307.8 / 311 (−1.0%) | 279.0 / 282 (−1.1%) |
| NK-33 | 145.7, 27.7, 2.60 | 333.6 / 331 (+0.8%) | 298.7 / 297 (+0.6%) |
| RD-180 | 267, 36.9, 2.72 | 340.6 / 338 (+0.8%) | 315.1 / 311 (+1.3%) |
| Raptor 2 | 300, 34.3, 3.6 | 347.5 / 347 (+0.1%) | 326.0 / 327 (−0.3%) |
| RD-253 | 147, 26.2, 2.67 | 317.8 / 316 (+0.6%) | 286.1 / 285 (+0.4%) |
| Apollo descent engine | 7.6, 47.5, 1.6 | 310.6 / 305 (+1.8%) | |
| Apollo service engine | 6.7, 62.5, 1.6 | 313.5 / 314.5 (−0.3%) | |

The Apollo service engine is rated at 20,500 lbf, and the flight of Apollo 7 gave 314 s. On Apollo 11 it ran at about 21,130 lbf. The H-1's 289 s belongs to its earlier version, which gave 255 s at sea level. For this one, the thrust at sea level and the exit give about 294 s. The descent engine is rated at 305 s, and one that was fired gave 303.8 s [80]. The often quoted 311 s has no report behind it that we found. The RL10A-3-3A's 444.4 s is its rating [81]. The 445.6 s in [3] is what another program calculated.

The ten checked hydrogen engines average +0.27%, with 1.1% rms. For hydrocarbon and storable engines the only evidence is that one setting fits nine of them, because no modern one was held back as a check. Without film cooling they would read 0.8 to 3.5% high.

**Misses.**

- **Redstone A-7.** Its published thrust, area ratio, chamber pressure and flow together imply a $c^{\ast}$ of 1,753 m/s, above the 1,654 m/s that complete combustion could reach. The pump and peroxide flows in [42] give 215.7 s at sea level, and four flights measured 214.8 to 217.4 s, mean 216.4 [41]. The published 235 s is therefore wrong, and alcohol engines of this class are judged against 216 s. The model's 222.8 s is 3.0% high.
- **A-7 cutoff on its pad.** The longer schedule was fitted to a cutoff in flight, and the one on the pad was four times quicker (PRP-M7).
- **NRX-A6.** The published 869 s exceeds even the ideal 855 s at the published 2,406 K with $\varepsilon$ = 100 (assumed), so it probably refers to other conditions.
- **SPT-100D.** The coefficients come from the older SPT-100B.
- **Chug.** The model asks for more pressure drop than the reference at every point, so it is conservative.
- **Turbopumps of the RS-25.** The rule comes from pumps for chamber pressures up to 77 bar. The RS-25's run at far higher power for their weight. PRP-M4 uses only the exponent, so a miss in the size of the rule doesn't reach the mass of an engine.
- **Share of the turbopumps.** The H-1 weighed 881 kg as an inboard engine and 909 as an outboard one [79], not 990, and the RL10A-3-3 135 kg, not 141. The six shares now run from 0.17 to 0.26 with a mean of 0.21, and the H-1's is 0.064 above 0.20.
- **Shock cells.** At $q$ = 1.25 the flow solution's second cell is 10% shorter than the formula, which is why PRP-M21 shortens later cells. The V-2's report counted eight or nine cells 10 feet apart, and the model's core holds 3.4. Counting on to where the axis turns subsonic gives 5. Real cells outlast the core, so draw at least five in flight.
- **Core length.** The 80,000 lbf engine exits at a fifth of an atmosphere, below the range of $q$ in PRP-M21, where the formula shouldn't be used.
- **Axis temperature at 95 ft.** The published curve is itself an estimate that seems to leave out afterburning. Without afterburning the model gives 998 K, with it 1,995 K, and the source 1,366 K.
- **Sound beyond 15 km.** The model has no wind or temperature layers. At similar distances the same launch varied by 35 dB.

## 9. What is uncertain or speculative

- **Values from memory.** RD-180 pump data, for which no source was found, RS-25 heat flux (a NASA paper names the same value as an order of magnitude), the wall limits of copper, methane and radiating nozzles, and the coefficient of the pull-through depth should be checked against sources first.
- **Tuned with no data behind it:** side-load size, wear exponents, start timings, alcohol burnout flux, start exposures, reactor feedback, tank surface coefficients, vane wear, the efficiency lost in a short chamber, the prices of injector parts, tubes and boost pumps, the share of the walls in an engine's mass, the margins of sturdy engines and the vibration reading. The instability hazard rests on one engine family.
- **Fuel-rich hydrocarbon turbine gas** is not in chemical equilibrium. The methane values are the weakest.
- **Light.** The soot and sodium in each class of exhaust are chosen to look right against descriptions, not measured. A photograph with a known exposure, or one lux reading, would settle more than any calculation.
- **The jet's end.** Mixing constants come from cold jets. Afterburning, buoyancy in the slow part of the flame, and a deflector close to the nozzle all change them.
- **Water that touches the jet** is an input. How much of a deluge does so depends on the stand, and no figure from about 1950 was found.

## 10. Questions for other teams

None are open.

## 11. Sources

Read or run for this document:

1. NASA Glenn Research Center, [Chemical Equilibrium with Applications](https://www.nasa.gov/glenn/research/chemical-equilibrium-with-applications), citing Gordon and McBride, NASA RP-1311, 1994 and 1996. The published `cea` package, version 3.3.4, was run for PRP-V1 and for reactant enthalpies.
2. Purdue University, [Apollo F-1 (Rocketdyne)](https://engineering.purdue.edu/AAE/research/propulsion/Info/rockets/liquids/f1).
3. RocketIsp 0.1.13, Python package, source read; [documentation](https://rocketisp.readthedocs.io/en/latest/comb_stability.html). It holds the NASA SP-8120 boundary-layer chart, divergence fits, finite-rate results and the chug curve, and quotes the Pratt & Whitney RL10A-3-3 design report (contract NAS 8-15494), an RL10 modeling report, and Huzel and Huang's design examples.
4. CoolProp 8.1.0, Python package, run for fluid properties.
5. McBride, Gordon and Reno, NASA TM-4513, 1993, [NTRS 19940013151](https://ntrs.nasa.gov/citations/19940013151), cited in the species data file of Cantera 3.2.0. The check solver uses that file; the report was not opened.
6. Wikipedia, [RS-25](https://en.wikipedia.org/wiki/RS-25). The infobox gives an expansion ratio of 78 and the text 69; this document uses 69.
7. Wikipedia, [J-2](https://en.wikipedia.org/wiki/Rocketdyne_J-2), [RD-180](https://en.wikipedia.org/wiki/RD-180), [Merlin](https://en.wikipedia.org/wiki/SpaceX_Merlin), [Raptor](https://en.wikipedia.org/wiki/SpaceX_Raptor), [RD-253](https://en.wikipedia.org/wiki/RD-253), [descent propulsion system](https://en.wikipedia.org/wiki/Descent_propulsion_system), [Vinci](https://en.wikipedia.org/wiki/Vinci_(rocket_engine)), [HM7B](https://en.wikipedia.org/wiki/HM7B), [Vulcain](https://en.wikipedia.org/wiki/Vulcain_(rocket_engine)), [RD-0120](https://en.wikipedia.org/wiki/RD-0120), [LE-7](https://en.wikipedia.org/wiki/LE-7).
8. L3Harris, [RL10 data sheet](https://l3harris.com/sites/default/files/2024-07/l3harris-ar-rl10-spec-sheet.pdf).
9. Aircraft Engine Historical Society, [Redstone A-7 data](https://enginehistory.org/Rockets/RPE04/RPE04-2.shtml).
10. Oefelein and Yang, *Comprehensive review of liquid-propellant combustion instabilities in F-1 engines*, Journal of Propulsion and Power 9(5), 1993, [copy](https://www.yang.gatech.edu/publications/Journal/JPP%20(1993,%20Oefelein).pdf).
11. *RSRM-9 final report, ballistics mass properties*, TWR-17548-10, [NTRS 19900016748](https://ntrs.nasa.gov/citations/19900016748).
12. NEXT ion thruster performance, [NTRS 20080010688](https://ntrs.nasa.gov/api/citations/20080010688/downloads/20080010688.pdf).
13. NSTAR ion thruster performance, [NTRS 19980017550](https://ntrs.nasa.gov/api/citations/19980017550/downloads/19980017550.pdf).
14. Wikipedia, [NERVA](https://en.wikipedia.org/wiki/NERVA).
15. Wikipedia, [SPT-100](https://en.wikipedia.org/wiki/SPT-100).
16. Schmucker, *Flow processes in overexpanded chemical rocket nozzles, part 2*, NASA TM-77395, 1984, [NTRS 19840011403](https://ntrs.nasa.gov/api/citations/19840011403/downloads/19840011403.pdf). Used for the J-2 case of PRP-V5. The criterion's coefficients are illegible in this copy and come from [43].
17. Space1, [Mercury thrusters](https://space1.com/Artifacts/Mercury_Artifacts/Mercury_Thrusters/mercury_thrusters.html).

Read for the exhaust, its light and its sound:

21. NASA SP-8072, *Acoustic loads generated by the propulsion system*, 1971, [NTRS 19710023719](https://ntrs.nasa.gov/api/citations/19710023719/downloads/19710023719.pdf). Figures 4, 5 and 11.
22. Chang, *Mach reflection, Mach disc, and the associated nozzle free jet flows*, thesis, NASA CR-136841, [NTRS 19740003928](https://ntrs.nasa.gov/api/citations/19740003928/downloads/19740003928.pdf). Figure 50 holds Love and Grigsby's measurements.
23. Dhungana, Satyal and Sharan, *Mach-disk formation and shock-structure transitions in underexpanded coflowing jets*, [arXiv 2608.18923](https://arxiv.org/abs/2608.18923), 2026.
24. Wikipedia, [Viking](https://en.wikipedia.org/wiki/Viking_(rocket)), and This Day in Aviation, [3 May 1949](https://www.thisdayinaviation.com/3-may-1949/).
25. Historic American Engineering Record NM-1B, [White Sands V-2 launching site](https://www.loc.gov/pictures/item/nm0140/), data pages.
26. Mayes and Edge, *Noise measurements during captive and launch firings of a large rocket-powered vehicle*, NASA TN D-1502, 1962, [NTRS 19630000776](https://ntrs.nasa.gov/api/citations/19630000776/downloads/19630000776.pdf).
27. Hwang and Gould, *Rocket exhaust ground cloud/atmospheric interactions*, NASA CR-2978, [NTRS 19780022772](https://ntrs.nasa.gov/api/citations/19780022772/downloads/19780022772.pdf). It reports that 0.64 is in use but not validated, and that one study found about 1.
28. Edson, Ballistic Research Laboratories Report 708 on the V-2 flame, 1949, [DTIC AD0801723](https://apps.dtic.mil/sti/pdfs/AD0801723.pdf).
29. *Molecular radiation and its application to diagnostic techniques*, conference at Marshall Space Flight Center, 1967, [NTRS 19680008613](https://ntrs.nasa.gov/api/citations/19680008613/downloads/19680008613.pdf).
30. Huffaker, *Inhomogeneous radiant heat transfer from Saturn rocket exhaust plumes*, NASA TM X-53630, 1967, [NTRS 19670026897](https://ntrs.nasa.gov/api/citations/19670026897/downloads/19670026897.pdf).
31. Raposo and others, *Flame bands: CO + O chemiluminescence as a measure of gas temperature*, 2021, [copy](https://www.differ.nl/sites/default/files/attachments/biblio/2021_4843.pdf).
32. Naval Research Laboratory Report 6117 on light from Polaris motors, [DTIC AD0352827](https://apps.dtic.mil/sti/pdfs/AD0352827.pdf).
33. Hart, Gee and Cook, *Corrected frequency-dependent directivity indices for large solid rocket motors*, 2023, [copy](https://physics.byu.edu/docs/publication/11920). Read from figure 8 and shifted so that each curve averages 0 dB in power.
34. Kellison and others, *Community-based noise measurements of the Artemis-I mission*, 2023, [copy](https://physics.byu.edu/docs/publication/11899).
35. Russavage, Neilsen, Gee and Swift, *Rating the perception of jet noise crackle*, 2018, [copy](https://physics.byu.edu/docs/publication/3149).
36. Pulsipher, Gee and Hart, *Far-field acoustic variability across twelve Falcon 9 launches near Vandenberg Space Force Base*, 2024, [copy](https://physics.byu.edu/docs/publication/12188).
37. Eggers, NASA TN D-3601 on a Mach 2.22 jet, [copy](https://www.grc.nasa.gov/www/wind/valid/axinoz/NASA-TN-D-3601.pdf).
38. Evans and Sparks, *Launch deflector design criteria and their application to the Saturn C-1 deflector*, NASA TN D-1275, 1963, [NTRS 19630004149](https://ntrs.nasa.gov/api/citations/19630004149/downloads/19630004149.pdf).
39. Gee and others, *Saturn-V sound levels: A letter to the Redditor*, 2022, [copy](https://physics.byu.edu/docs/publication/8748).
40. Kellison and Gee, *Sound power of NASA's lunar rockets: Space Launch System versus Saturn V*, 2023, [copy](https://par.nsf.gov/servlets/purl/10500729).
41. Cassidy, Johnson, Leveye and Miller, *The Mercury-Redstone Project*, NASA TM X-53107, 1964, [NTRS 19670028606](https://ntrs.nasa.gov/citations/19670028606), tables 8-1 and 8-2.

Read for engines, tanks and small motors:

42. NASA SP-8107, *Turbopump systems for liquid rocket engines*, 1974, [NTRS 19750012398](https://ntrs.nasa.gov/api/citations/19750012398/downloads/19750012398.pdf). Tables I to III.
43. Östlund, *Supersonic flow separation with application to rocket engine nozzles*, doctoral thesis, KTH Stockholm, 2004, [copy](https://www.mech.kth.se/thesis/2004/phd/phd_2004_jan_ostlund.pdf). Equation 21 gives the criterion, with a note that NASA advises a 20% margin in design.
44. Huzel and Huang, *Design of liquid propellant rocket engines*, NASA SP-125, [NTRS 19710019929](https://ntrs.nasa.gov/api/citations/19710019929/downloads/19710019929.pdf). Table 4-1 and page 88.
45. NASA SP-8087, *Liquid rocket engine fluid-cooled combustion chambers*, 1972, [NTRS 19730022965](https://ntrs.nasa.gov/api/citations/19730022965/downloads/19730022965.pdf).
46. Keller, Wlokas, Kohns and Hasse, *Thermophysical properties of solutions of iron(III) nitrate-nonahydrate in mixtures of ethanol and water*, [engrXiv 1759](https://engrxiv.org/preprint/download/1759/3586). Its correlations for the solvent alone hold from 293 to 333 K.
47. *Alcohol properties*, [viscosity of ethyl alcohol and its aqueous mixtures](https://chestofbooks.com/food/beverages/Alcohol-Properties/Viscosity-Of-Ethyl-Alcohol-And-Its-Aqueous-Mixtures.html). The value for 75% is interpolated between 70% and 80%.
48. Baber, Carter and English, *Flight test of a Little Joe boosted full-scale spacecraft model and escape system for Project Mercury*, NASA technical memorandum, [NTRS 19670022650](https://ntrs.nasa.gov/citations/19670022650).
49. Weebau, [Mercury](https://weebau.com/flights/mercury.htm). The 5 s between the retrorockets are from the flight report of Mercury-Redstone 3, source 1 of the [mission page](missions/suborbital-mercury-redstone-3.md).
50. Lee, *Qualification evaluation of the tower jettison motor for the Apollo spacecraft program launch escape system*, NASA technical note, [NTRS 19710015557](https://ntrs.nasa.gov/citations/19710015557).

Read for the liquids and for limits of walls and tanks:

52. Rocketdyne, *Hydrogen Peroxide Handbook*, AFRPL-TR-67-144, 1967, [copy](https://archive.org/details/DTIC_AD0819081). Properties of the liquid, and the heat given off when peroxide and water mix.
53. Outcalt, Laesecke and Brumback, *Thermophysical properties measurements of rocket propellants RP-1 and RP-2*, Journal of Propulsion and Power 25(5), 2009, [copy](https://typeset.io/pdf/thermophysical-properties-measurements-of-rocket-propellants-3vq015ydib.pdf).
54. Magee and others, *Thermophysical properties measurements and models for rocket propellant RP-1: phase I*, NISTIR 6646, 2007, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6646.pdf).
55. Abdulagatov and Azizov, *Heat capacity of rocket propellant (RP-1 fuel) at high temperatures and high pressures*, Fuel 90, 2011, [copy](https://www.academia.edu/19547413/Heat_capacity_of_rocket_propellant_RP_1_fuel_at_high_temperatures_and_high_pressures).
56. RocketProps, [page on RP-1](https://rocketprops.readthedocs.io/en/latest/rp1_prop.html), with points from NIST's REFPROP program (boiling at 476 K); and Aerojet, [*Properties and performance of liquid rocket propellants*](https://rocketprops.readthedocs.io/en/stable/_static/Aerojet_Propellant_Properties.pdf) (boiling at 490 K, freezing at 200 to 228 K). The points of the first were used.
57. Measured vapor pressure of ethanol and water, in NIST's ThermoML archive: [Voutsas and others, 2011](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2011.06.009.html), 13 to 33 kPa; [Journal of Chemical Thermodynamics 68, 13](https://trc.nist.gov/ThermoML/10.1016/j.jct.2013.08.020.html), 1 atm; and [Cristino and others, 2013](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2012.12.014.html), 363 to 424 K. Values for 75% are interpolated between their mixtures.
58. Shoji, *Low-thrust chemical rocket engine study*, Rocketdyne, NASA CR-165275, [NTRS 19810012596](https://ntrs.nasa.gov/citations/19810012596). Page 29. Newer copper alloys go higher.
59. *Hydrocarbon-fuel/combustion-chamber-liner materials compatibility*, Aerojet, NASA CR-187104, 1991, [NTRS 19910011994](https://ntrs.nasa.gov/citations/19910011994). Traces of sulfur in the fuel do more harm than heat.
60. Schoenman, *Low-thrust Isp sensitivity study*, Aerojet, NASA CR-165621, [NTRS 19820014435](https://ntrs.nasa.gov/citations/19820014435). Page 172.
61. Schneider, *Advanced liquid rockets*, NASA TM-105633, 1992, [NTRS 19920015317](https://ntrs.nasa.gov/citations/19920015317).
62. Wollen and Ostoich, *Design of a low gravity vane liquid acquisition device for cryogenic liquids*, Thermal and Fluids Analysis Workshop, 2024, [slides](https://tfaws.nasa.gov/wp-content/uploads/TFAWS2024-CR-1.pdf).
63. *USAF propellant handbooks: nitric acid/nitrogen tetroxide oxidizers, volume II*, AFRPL-TR-76-76, 1977, [copy](https://rocketprops.readthedocs.io/en/stable/_static/AFRPL-TR_76-76_MON_propellants.pdf). Sheet 2.3.1.
64. RocketProps 0.1.10, Python package, its data for MMH, UDMH, Aerozine-50 and hydrazine; [documentation](https://rocketprops.readthedocs.io/en/latest/).
65. Huber, Lemmon, Ott and Bruno, *Preliminary surrogate mixture models for the thermophysical properties of rocket propellants RP-1 and RP-2*, Energy & Fuels 23, 2009, [doi 10.1021/ef900216z](https://doi.org/10.1021/ef900216z). Table 3.
66. Xu, Wang and Billingsley, *Thermochemical properties of rocket fuels*, 2015, [copy](https://web.stanford.edu/group/haiwanglab/HyChem/approach/Report_RP2_Fuel_Thermochemical_Properties_v2.pdf). Its equation 1, fitted to measurements that include RP-1, gives a latent heat of 0.35 MJ/kg at 298 K.
67. Svehla, *Estimated viscosities and thermal conductivities of gases at high temperatures*, NASA TR R-132, 1962, [NTRS 19630012982](https://ntrs.nasa.gov/citations/19630012982). Table I.
68. Roder and Weber (editors), *ASRDI oxygen technology survey, volume I: thermophysical properties*, NASA SP-3071, 1972, [NTRS 19730005225](https://ntrs.nasa.gov/citations/19730005225). Table C-5.
69. McCarty, *Hydrogen technological survey: thermophysical properties*, NASA SP-3089, 1975, [NTRS 19760004209](https://ntrs.nasa.gov/citations/19760004209). Table C-5, parahydrogen.
70. Goodwin, *The thermophysical properties of methane, from 90 to 500 K at pressures to 700 bar*, National Bureau of Standards Technical Note 653, 1974, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote653.pdf). Table 13.
71. Jacobsen, Stewart, McCarty and Hanley, *Thermophysical properties of nitrogen from the fusion line to 3500 R (1944 K) for pressures to 150,000 psia*, National Bureau of Standards Technical Note 648, 1973, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote648.pdf). Appendix D.
72. Hanley, McCarty and Haynes, *The viscosity and thermal conductivity coefficients for dense gaseous and liquid argon, krypton, xenon, nitrogen, and oxygen*, Journal of Physical and Chemical Reference Data 3, 979, 1974, [copy](https://srd.nist.gov/jpcrdreprint/1.3253152.pdf). Table 14, for nitrogen: 2% in viscosity and 4% in conductivity by its own estimate.
73. Hanley, Haynes and McCarty, *The viscosity and thermal conductivity coefficients for dense gaseous and liquid methane*, Journal of Physical and Chemical Reference Data 6, 597, 1977, [copy](https://srd.nist.gov/jpcrdreprint/1.555553.pdf). Table 7: 3% in viscosity and 5% in conductivity by its own estimate.
74. National Bureau of Standards Circular 19, *Standard density and volumetric tables*, 6th edition, 1924, [copy](https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular19e6.pdf). Table 1, 75% alcohol by weight.
75. Evonik, [physico-chemical properties of hydrogen peroxide](https://www.evonik.com/en/company/businesslines/ao/products-and-services/hydrogen-peroxide/general-information/physico-chemical-properties.html). It lists 70% and 100%. The values between are interpolated by mass.
76. NIST Chemistry WebBook, [ethanol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64175&Mask=4): latent heat of 42.3 kJ/mol at 298 K, the average of 12 values.
77. Zhou, Che, Wu, Shen and He, *Thermal conductivity of DMSO + C2H5OH, DMSO + H2O, and DMSO + C2H5OH + H2O mixtures*, Journal of Chemical and Engineering Data 58, 663, 2013, in [NIST's ThermoML archive](https://trc.nist.gov/ThermoML/10.1021/je301171y.html). Values for 75% are interpolated between 70% and 80%.
78. Special Metals, [Nickel 200 and 201](https://www.specialmetals.com/documents/technical-bulletins/nickel-200.pdf). Yield strength of annealed Nickel 200 read from figure 3.

Read for the figures of real engines:

79. *Skylab Saturn IB Flight Manual*, 1972, [NTRS 19740021163](https://ntrs.nasa.gov/citations/19740021163). Section 4: the H-1's mass, impulse, mixture and pressure.
80. Boeing, *LM descent engine performance* and that of the service engine, D2-117060-1 for NASA, 1968, [NTRS 19700026467](https://ntrs.nasa.gov/citations/19700026467). Pages 6, 12 and 15. For the service engine in flight: [Apollo 7 evaluation](https://ntrs.nasa.gov/citations/19700025288).
81. NASA, tables of Centaur engines, [NTRS 20140011176](https://ntrs.nasa.gov/citations/20140011176), and Purdue University, [RL10](https://engineering.purdue.edu/AAE/research/propulsion/Info/rockets/liquids/rl10).
82. Aerojet, *NK-33 features and performance*, slides for the National Research Council, 2012, [copy](https://sites.nationalacademies.org/cs/groups/depssite/documents/webpage/deps_068011.pdf).
83. Aircraft Engine Historical Society, [F-1 engine](https://enginehistory.org/Rockets/RPE08.11/RPE08.11.shtml) and [RL10 engine](https://enginehistory.org/Rockets/RPE08.21/RPE08.21.shtml).
84. Everyday Astronaut, [Raptor 1 against Raptor 2](https://everydayastronaut.com/spacex-raptor-engine-comparison/).

Opened later, so their numbers are out of order:

19. Binder, Tomsik and Veres, *RL10A-3-3A rocket engine modeling project*, NASA TM 107318, 1997, [NTRS 19970010379](https://ntrs.nasa.gov/citations/19970010379). Table 6.2.1 and six curves, read into [oracles/orbit](../../oracles/orbit/README.md).
20. Hasan, Lin and Van Dresar, *Self-pressurization of a flightweight liquid hydrogen storage tank subjected to low heat flux*, NASA TM 103804, 1991, [NTRS 19910011011](https://ntrs.nasa.gov/citations/19910011011), and Van Dresar, Lin and Hasan, *Self-pressurization of a flightweight liquid hydrogen tank: effects of fill level at low wall heat flux*, 1992, [NTRS 19920009200](https://ntrs.nasa.gov/citations/19920009200). Read into the same folder.

Found by search but not opened:

18. Karabeyoglu, Cantwell and Zilliac, *Development of Scalable Space–Time Averaged Regression Rate Expressions for Hybrid Rockets*, Journal of Propulsion and Power 23, 2007, [copy](https://web.stanford.edu/~cantwell/AA284A_Course_Material/AA284A_Resources/Karabeyoglu,%20Cantwell%20and%20Zilliac,%20Development%20of%20Scalable%20Space%e2%80%93Time%20Averaged%20Regression%20Rate%20Expressions%20for%20Hybrid%20Rockets%20JPP%20Vol%2023%202007.pdf), for PRP-M15.
51. Lubin and Springer, *The formation of a dip on the surface of a liquid draining from a tank*, Journal of Fluid Mechanics, 1967. Only the abstract was read, for PRP-M8.
