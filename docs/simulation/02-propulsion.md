# Propulsion

## 1. What this covers

This document covers everything that produces thrust, except fusion and other speculative drives ([document 12](12-advanced-propulsion-and-deep-space.md)), and everything that stores and moves propellant. It owns engines and their exhaust plumes, tanks and what is in them, and the reactor core of a nuclear thermal rocket.

**The main result.** A player picks propellants, mixture ratio, chamber pressure, nozzle size, cycle and cooling. The model returns thrust and specific impulse (thrust per unit of propellant flow, in seconds) at any outside pressure, with settings chosen per class of engine, never per engine. For ten hydrogen engines that played no part in choosing them, vacuum specific impulse is within 2.0% of the published value, and typically within 1.1%. The alcohol-burning Redstone engine of the 1950s comes out 5.6% low, and its published figures contradict each other ([section 8](#8-validation)).

**What the player notices.** Engines take seconds to start and leave a shutdown impulse. A nozzle built for vacuum separates and shakes at sea level. Below a certain throttle an engine chugs. A pump cavitates when tank pressure is too low. An upper stage has to settle its propellant before a restart. Helium runs out, hydrogen boils away, and a reactor needs cooling long after shutdown. Every engine differs a little from its design, and only a test shows by how much.

| Decision | Choice | Why |
|---|---|---|
| Combustion | Tables built offline with NASA's CEA chemistry program | Error below 0.1%, and no iterative chemistry to keep identical across platforms |
| Losses | Four computed losses and two class settings | The player can trade each loss against mass and life |
| Engine dynamics | A small table made for each design, and one equivalent turbopump shaft, in 10 ms steps | Gives the start, throttle and shutdown a pilot feels, and stays cheap with 33 engines |
| Highest chamber pressure | Solved from turbine and pump power | It stops where the turbine can't drive the pumps, not at a preset cap |
| Tanks | Gas zone, warm surface layer and bulk liquid, with the same state in every regime | Covers helium use, boil-off and pump inlets, and warping can't change tank pressure |
| Combustion instability | A risk index tuned on the F-1's test history | No simple model predicts it, and real programs test for it |
| Differences between engines | Hidden offsets fixed at design and build | Gives static fires something to find |

Numbers come from [checks/check_02_propulsion.py](checks/check_02_propulsion.py). "(unconfirmed)" marks a value from general engineering knowledge, not found in a source.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Combustion products and ideal nozzle | F1 table from F3 | Established | 0.06% solver, 0.08% interpolation |
| Delivered specific impulse | F1 | Established losses, Tuned class settings | 1.1% rms, 2.0% worst for hydrogen; 5.6% on the Redstone engine |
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

**Left out.** Water hammer in feed lines. Pressure and mixture gradients inside the chamber, apart from the film layer. Erosive burning in solids. Altitude-compensating nozzles, rotating detonation engines and tripropellants.

## 3. Models

Symbols: $p_c$ chamber pressure, $p_a$ outside pressure, $A_t$ and $D_t$ throat area and diameter, $\varepsilon = A_e/A_t$ expansion ratio, $MR$ oxidizer to fuel mass ratio, $c^{\ast}$ characteristic velocity (m/s), $C_F$ thrust coefficient, $I$ specific impulse (s), $g_0 = 9.80665$ m/s², $\dot m$ mass flow (kg/s), $R_u$ the molar gas constant.

### PRP-M1 Combustion tables

**F1 from F3, Established.** One table set per propellant pair is built offline with NASA CEA [1] for an infinite-area combustor and a flow that stays in chemical equilibrium (shifting). Frozen flow, which keeps the chamber's composition, is stored as a ratio. Leave condensed carbon out of the products: soot needs longer to form than the gas spends in the nozzle.

| Table | Axes | Stored values |
|---|---|---|
| Chamber | $MR$ (37 points), $\ln p_c$ (9 points, 1 to 400 bar) | temperature $T_c$, molar mass $M_c$, isentropic exponent $\gamma_c$, $c^{\ast}$, frozen and equilibrium heat capacity, sound speed, viscosity |
| Nozzle | the same two and $\ln \varepsilon$ (16 points, 1.5 to 400) | ideal vacuum $C_{F,v}$, frozen-to-shifting ratio of $I$, $\ln(p_e/p_c)$, exit Mach number $M_e$, exit temperature over $T_c$ |

Axes are evenly spaced. Along each use the cubic through the nearest four points, where $t$ is measured from the second of them in units of the spacing. In the first and last cells $t$ runs from −1 to 0 and from 1 to 2:

$$w_0=-\tfrac16t(t-1)(t-2),\quad w_1=\tfrac12(t+1)(t-1)(t-2),\quad w_2=-\tfrac12(t+1)t(t-2),\quad w_3=\tfrac16(t+1)t(t-1)$$

One pair takes 29,304 values, 229 KiB. Outside the grid, clamp to the edge and raise a "table range" flag. Below 1 bar hold $c^{\ast}$.

Performance below is at 100 bar and $\varepsilon = 40$. HTPB with oxygen (PRP-M15) gets its own table.

| Pair | Range of $MR$ | Best $MR$ | Ideal vacuum $I$, s | $c^{\ast}$, m/s | $T_c$, K | Bulk density, kg/m³ |
|---|---|---|---|---|---|---|
| LOX/LH2 | 2 to 8 | 4.7 | 455.2 | 2390 | 3232 | 314 |
| LOX/LCH4 | 1.4 to 4.8 | 3.4 | 369.3 | 1848 | 3604 | 823 |
| LOX/RP-1 | 1.15 to 3.8 | 2.8 | 358.6 | 1788 | 3753 | 1029 |
| LOX/ethanol, 75% with water | 0.7 to 2.0 | 1.5 | 333.6 | 1657 | 3275 | 1009 |
| N2O4/MMH | 0.8 to 3.6 | 2.3 | 342.0 | 1734 | 3437 | 1206 |
| N2O4/UDMH | 0.8 to 3.6 | 2.8 | 340.0 | 1714 | 3477 | 1183 |
| N2O4/Aerozine-50 | 0.8 to 3.6 | 2.1 | 342.2 | 1739 | 3406 | 1208 |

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

**Divergence.** For a bell nozzle, $\eta_{div}=k_0-k_1/\varepsilon$ [3], where bell length is a percentage of the length of a 15° cone with the same area ratio. For a cone of half-angle $\alpha$, $\eta_{div}=(1+\cos\alpha)/2$.

| Bell length | 60% | 70% | 80% (default) | 90% | 100% |
|---|---|---|---|---|---|
| $k_0$ | 0.9795 − 0.021/√ε | 0.9881 | 0.9942 | 0.9971 | 0.9990 |
| $k_1$ | 0.0981 | 0.0903 | 0.0640 | 0.0382 | 0.0273 |

**Thrust.** With delivered $c^{\ast}_d=\eta_{c^{\ast}}\sum_k w_k c^{\ast}_k$ and a throat discharge coefficient $C_d$ = 0.975, from an RL10 modeling report quoted in [3], the throat fixes the chamber pressure. The turbine exhaust of an open cycle, a flow $\dot m_t$ at specific impulse $I_t$ (PRP-M5), adds its own thrust. For a full nozzle:

$$p_c=\frac{\dot m_{mc} c^{\ast}_d}{C_dA_t},\qquad F=g_0\left[\dot m_{mc} I_{v,mc}+\dot m_t I_t\right]-p_a A_e,\qquad I=\frac{F}{g_0(\dot m_{mc}+\dot m_t)}$$

Here $p_a$ is free-stream pressure, because document 04 measures its forces from there and adds the base-pressure force itself. The model is valid for $p_c$ of 3 to 400 bar and $D_t$ of 5 mm to 1.5 m. Smaller engines use PRP-M16.

### PRP-M3 Flow separation

**F1, Established criterion with a Tuned wall factor.** When the pressure at the wall falls far enough below the pressure around the nozzle, $p_b$, the jet leaves the wall. $p_b$ is document 04's base pressure when it is available and $p_a$ otherwise. Schmucker's criterion (unconfirmed) gives the wall pressure at which that happens, at local Mach number $M$:

$$\frac{p_{sep}}{p_b}=(1.88 M-1)^{-0.64}$$

Near the lip of a bell nozzle the wall pressure is higher than the average the table gives, so $p_{wall}(\varepsilon')=p(\varepsilon')\left[1+0.8 \varepsilon'/\varepsilon\right]$. The 0.8 makes the RS-25's lip pressure 1.8 times the average at 100% power, the middle of the published 4.6 to 5.7 psi [6]. That engine then flows full at sea level above 78% power.

If $p_{wall}\ge p_{sep}$ at the lip, the nozzle flows full. Otherwise find the smallest $\varepsilon'$ where $p_{wall}<p_{sep}$ by 24 bisections in $\ln\varepsilon'$ between 1.5 and $\varepsilon$. This $\varepsilon_s$ depends on $p_c/p_b$ and $MR$, so it is tabulated per engine at design time. The separated nozzle works like one cut off at $\varepsilon_s$, with area $A_s=\varepsilon_s A_t$. Use $C_{F,v}(\varepsilon_s)$ and replace $-p_aA_e$ by $-p_aA_s+(p_b-p_a)(A_e-A_s)$.

Separation is lopsided. The side force is $F_{side}=0.3 p_b(A_e-A_s)$ at the exit (Tuned), in the direction

$$\theta(t)=\theta_0+1.5\sum_{j=1}^{3}\sin(2\pi f_jt+\varphi_j)\ \text{rad}$$

with $t$ the time since ignition. $\theta_0$, $f_j$ (1 to 8 Hz) and $\varphi_j$ are fixed when the engine is built. Every start and shutdown passes through this state.

### PRP-M4 From choices to an engine

**F1, at design time.**

1. Take the player's choices and the vacuum thrust $F_v$. Start with $x_t=0$.
2. Compute PRP-M2 with a first guess $D_t=0.1$ m. Set $D_t=\sqrt{4F_{v,mc}c^{\ast}_d/(\pi C_d p_c I_{v,mc}g_0)}$ and repeat eight times.
3. Compute the cycle (PRP-M5): turbine flow, pump discharge pressures and the ceiling on $p_c$. In an open cycle the main chamber makes only $F_{v,mc}=F_v(1-x_t)I_{v,mc}/I$, so repeat steps 2 and 3 three times.
4. Set the chamber: contraction ratio $A_c/A_t$ (1.3 for boosters above 5 MN, 2 to 3 otherwise, 4 below 100 kN) and characteristic length $L^{\ast}=V_c/A_t$ (0.9 to 1.0 m, or 0.8 m with hydrogen gas) (unconfirmed).
5. Compute wall temperatures (PRP-M6), the lowest throttle (PRP-M9) and the instability index (PRP-M10).
6. Compute mass and store the engine map. Each built engine adds its offsets (PRP-M18).

**The engine map** holds, on 7 mixture ratios by 13 throttle points: main-chamber vacuum thrust, both flows, $p_e$, $M_e$, heat to the walls, and the two inlet gains used by PRP-M8. A second map gives $\varepsilon_s$ and the matching thrust change against $p_c/p_b$. Live flight reads only these, with the cubic of PRP-M1.

**Engine mass** (Tuned, fitted to 18 engines, with $F_v$ in MN and $p_c$ in bar; 15% rms when each engine is predicted from the other 17):

$$m_{eng}=1168 F_v^{0.998}\left(\frac{\varepsilon}{30}\right)^{0.311}\left(\frac{p_c}{100}\right)^{-0.337}k_{cycle}k_{tech}\quad\text{kg}$$

$k_{cycle}$ is 1.33 for staged combustion and full flow, and 1 for other cycles. $k_{tech}$ is 1.6 for first-generation engines (from the Redstone A-7 alone), 1.0 for conventional ones and 0.53 for the lightest, such as Merlin 1D, Raptor 2, NK-33 and RD-253. The lightest have less margin (Tuned, section 7). Higher $p_c$ makes an engine lighter, at the price of a hotter turbine and a shorter life (PRP-M11).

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
| Discharge pressure over $p_c$, gas generator or peroxide turbine | 1.45 | 1.65 (includes cooling jacket) |
| Same, expander | 1.35 | 2.2 (includes jacket and turbine) |
| Same, electric pump | 1.35 | 1.5 |
| Pump efficiency | 0.75 | 0.73 RP-1, ethanol and hydrogen, 0.72 methane |

| Turbine gas | $c_p$, J/(kg K) | $\gamma$ | $T_t$, K | Notes |
|---|---|---|---|---|
| LOX/RP-1, fuel-rich | 2734 | 1.124 | 1060 | (unconfirmed). Far from equilibrium, so not from CEA |
| LOX/CH4, fuel-rich | 3450 | 1.16 | 900 | Equilibrium estimate |
| LOX/LH2, fuel-rich | 8000 | 1.363 | 920 | $MR$ 0.94 |
| LOX/RP-1 or CH4, oxygen-rich | 1100 | 1.31 | 700 to 900 | |
| N2O4 with hydrazines, fuel-rich | 3000 | 1.23 | 1150 | Frozen; temperature unconfirmed |
| N2O4 with hydrazines, oxidizer-rich | 1150 | 1.31 | 800 to 950 | $MR$ 32 |
| Hydrogen peroxide, 76% / 90% | 1700 / 1800 | 1.297 / 1.265 | 686 / 1030 | |

Other values come from the check solver. Gas generators use turbine efficiency 0.60 and pressure ratio 18.

**Peroxide turbine.** Early engines such as the Redstone's drove the turbine with catalyst-decomposed peroxide from its own tank. The gas-generator equations apply, with turbine efficiency 0.45 (Tuned). The Redstone's 758 hp [9] takes 2.2 kg/s of 76% peroxide, 1.4% of the engine's flow.

**Staged cycles** send the turbine exhaust to the main chamber, so $\pi$ sets how high the pumps must push. Each pump $i$ on a shaft moves a fraction $y_i$ of the engine's flow and must reach $p_c(a_i\pi+b_i)$. The turbine passes a fraction $x_t$. The shaft balances only if some $\pi$ gives

$$x_t \eta_t c_p T_t\left[1-\pi^{-(\gamma-1)/\gamma}\right]\ge p_c\sum_i\frac{y_i(a_i\pi+b_i)}{\rho_i\eta_i}$$

The highest $p_c$ that satisfies this, found by scanning 500 even steps of $\pi$ from 1.01 to 6, is the ceiling. The lowest ceiling among the shafts limits the engine. Default flow splits use $X_o=MR/(1+MR)$, $X_f=1-X_o$, and burner mixture ratios $MR_b$ (oxygen-rich) and $MR_f$ (fuel-rich) set by turbine temperature.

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

At design time, integrate $q$ along the contour (75 points) to get total heat to the coolant. In flight, two wall nodes per engine, throat and nozzle, are stepped implicitly:

$$\rho_w c_w t_w\frac{dT_w}{dt}=h_g(T_{aw}-T_w)-\frac{T_w-T_{co}}{t_w/k_w+1/h_c},\qquad h_g=h_{g,r}\left(\frac{p_c}{p_{c,r}}\right)^{0.8},\qquad h_c=h_{c,r}\left(\frac{\dot m_c}{\dot m_{c,r}}\right)^{0.8}$$

$T_w$ is the hot-side temperature, $t_w$ and $k_w$ wall thickness and conductivity, and subscript $r$ the rated value. The rated coolant coefficient comes from $h_c=0.023 (k/D_h)Re^{0.8}Pr^{0.4}$ in channels of hydraulic diameter $D_h$. Coolant leaves at $T_{co}=T_{ci}+Q/(\dot m_c c_{p,c})$. Document 06 receives the heat averaged over its 1 s step.

| Cooling | Limit (unconfirmed) | Value |
|---|---|---|
| Regenerative, copper alloy | hot-side wall temperature | 800 K |
| Regenerative, nickel alloy or steel | hot-side wall temperature | 1100 K |
| RP-1 as coolant | coolant-side wall, above which coke builds up | 650 K |
| Methane as coolant | same | 950 K |
| Radiative, niobium / rhenium | wall temperature | 1640 / 2400 K. Balance $q=\epsilon\sigma_{SB} T_w^4$. |
| Ablative | throat grows as $\dot r=\dot r_{70}(p_c/7 \text{bar})^{0.8}$ | $\dot r_{70}$ = 0.01 mm/s, Tuned |

Film cooling multiplies the driving temperature $T_{aw}$ by $1-1.5f$ in the chamber and $1-0.7f$ at the throat (Tuned, for $f$ up to 0.2).

### PRP-M7 Start, throttle and shutdown

**F2, Tuned.** Pressures are divided by rated $p_c$, and flow, speed and power by their rated values. State $E=s^2$ is shaft speed squared, $m$ is flow and also $p_c/p_{c,r}$, and $u_m$, $u_t$ are the openings of the main and turbine valves. The pump raises pressure by $\Delta(1.25E-0.25m^2)$, where $\Delta=1.6$ is the rated rise. Setting this equal to what the chamber and lines absorb gives a quadratic with one positive root:

$$K=\Delta-1+p_{in,r},\qquad A=\frac{K}{u_m^2}+0.25 \Delta,\qquad m=\frac{-1+\sqrt{1+4A (1.25 \Delta E+p_{in})}}{2A}$$

$m=0$ when $u_m<0.001$. The shaft equation, with $z=m/\sqrt{\max(E,10^{-6})}$ and pump efficiency factor $e=\min(1,\max(0.3, 2z-z^2))$:

$$\frac{dE}{dt}=\frac2{\tau_s}\left[1.02 u_t mB+P_{start}-\frac{m(1.25E-0.25m^2)}{e}-0.02E\right],\qquad B=\begin{cases}1&m\ge0.05\\0&m<0.05\end{cases}$$

$B$ makes a starved gas generator or burner go out. Without a starter, an engine stays at 3% flow, unless its inlet stands above about 5.3% of rated $p_c$. It then starts on tank pressure alone.

Step with the explicit midpoint method at 10 ms. $E$ may not fall below 0. Rated conditions ($u_m=u_t=1$, $p_{in}=p_{in,r}=0.03$) are an exact steady state. Chamber filling is instant.

| Cycle | Main valve opens in | Turbine valve starts, then ramps | $P_{start}$, duration | Spool time $\tau_s$ | Time to 90% | Shutdown impulse, seconds of full thrust |
|---|---|---|---|---|---|---|
| Gas generator, peroxide turbine | 0.4 s | 0.3 s, 0.5 s | 0.25, 1.0 s | 0.35 s | 0.77 s | 0.38 |
| Expander | 0.5 s | 0.2 s, 2.0 s | 0.06, 3.0 s | 0.40 s | 2.05 s | 0.39 |
| Oxygen-rich staged | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.90 s | 2.52 s | 0.46 |
| Fuel-rich staged | 0.7 s | 0.7 s, 3.0 s | 0.20, 1.5 s | 0.90 s | 3.93 s | 0.46 |
| Full flow | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.60 s | 2.22 s | 0.42 |

For the expander and the fuel-rich hydrogen cycle, $P_{start}$ is heat stored in the cooling jacket. For the others it is a cartridge, spin bottle or peroxide charge, one per start.

Shutdown closes the turbine valve over 0.25 s, then the main valve between 0.3 and 0.7 s. The times are plausible, not fitted to test records. Pressure-fed engines have no shaft and follow $\dot p_c=(p_{c,cmd}-p_c)/\tau$ with $\tau$ = 0.05 s below 1 kN and 0.15 s above. Electric pumps use $\tau$ = 0.25 s.

**Throttle and mixture.** The controller drives $u_t$ toward $\epsilon_c+J$ at up to 100% per second, where $\epsilon_c$ is commanded minus actual $p_c/p_{c,r}$ and $\dot J=2\epsilon_c$ per second, starting from the current $u_t$. $u_t$ stays between 0.05 and 1.1, and $J$ stops integrating while $\epsilon_c$ pushes past either limit. Steps between 40% and 100% settle within 5% in 1.1 to 3.3 s, with at most 9% overshoot. A second valve trims mixture ratio within ±10%. Without trim, $MR$ follows $\sqrt{\rho_o\Delta p_o/(\rho_f\Delta p_f)}$.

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
    Mainstage --> Shutdown: command, limit or tank dry
    Shutdown --> Off: flow below 0.1%
```

**Ignition.** Storable propellants light on contact. Spark torches can relight without limit, cartridges of triethylaluminum–triethylborane or pyrotechnics once each. Unburned propellant $m_u$ gathered before ignition burns at once, with a pressure spike $\Delta p=m_uR_gT_c/V_c$.

**Failed starts** follow from exposure, in document 10's form for a hazard: each start adds to a running sum, and the fault comes when the sum reaches a hidden limit fixed at build. All values are Tuned.

| Fault | Added per start | Multiplied by |
|---|---|---|
| No ignition | 10⁻⁴; 5 × 10⁻⁵ for pressure-fed engines | 10 if an inlet is outside its limits; 10 if pump metal is over 30 K above the boiling point |
| Turbopump damaged at start | 10⁻⁴; none for pressure-fed engines | $\min(100,(Y_{req}/Y)^4)$ below the suction requirement of PRP-M8; 10 if gas at the inlet exceeds 2%; $1+10D$ for wear |

**Chilldown.** Pump and line metal of mass $m_w$ cools with bleed flow $\dot m_b$, using 70% of the vapor's warming (Tuned):

$$m_w c_w\frac{dT_w}{dt}=-\dot m_b\left[h_{fg}+0.7 c_{p,v}(T_w-T_{sat})\right]$$

### PRP-M8 Inlet conditions, settling and depletion

**F1, Established.** A pump needs its inlet pressure to exceed vapor pressure by a margin (net positive suction). Speed $\omega$ is in rad/s and volume flow $Q$ in m³/s. Suction specific speed $S$, in rpm, gallons per minute and feet, is 25,000 for oxygen, ethanol and RP-1 and 45,000 for hydrogen (both unconfirmed). Dividing by 2733 gives SI:

$$Y_{req}=\left(\frac{\omega\sqrt{Q}}{S/2733}\right)^{4/3}\ \text{J/kg},\qquad Y=\frac{p_{in}-p_v}{\rho}\ge Y_{req},\qquad p_{in}=p_{tank}+\rho a h-\Delta p_{line}$$

$a$ is acceleration along the tank, $h$ the liquid depth above the pump, and $\Delta p_{line}=5\dot m^2/(2\rho A_{line}^2)$ for a line of cross-section $A_{line}$ (Tuned). Below the requirement, pump head is multiplied by $1-1.7(1-Y/Y_{req})$, reaching zero near 40% of the requirement, and wear rises tenfold (Tuned). Swallowed gas above 2% by volume also stops the pump. Boost pumps cut the main pump's requirement by 75% for 3% more engine mass (Tuned).

**Inlet gain**, on by default for every booster engine. In PRP-M7, 5% of rated $p_c$ more at the inlet raises flow by 2.2%, which matters on a tall first stage ([Apollo 11](missions/apollo-11.md)). For its pogo margin, document 03 receives this gain and the gas volume at each pump inlet, $V_b=0.1D_{line}^3 Y_{req}/Y$ (Tuned), plus any accumulator's.

**Settling.** Moving floating liquid to the outlet takes $t_{settle}=5\sqrt{2L/a}$ for tank length $L$ (Tuned). Over 10 m, 0.001 m/s² takes 707 s and costs 0.7 m/s. A start at an earlier time $t$ draws in gas at a volume fraction of $1-t/t_{settle}$. Tanks with screens or diaphragms skip settling.

**Depletion.** A draining outlet pulls gas in once the liquid above it is shallower than

$$h_{pt}=0.69\left(\frac{Q^2}{a}\right)^{1/5}$$

(unconfirmed), halved by a sump or anti-vortex vanes (Tuned). Below that depth the gas share is $1-h/h_{pt}$, so a pump stops almost at once. The liquid below $h_{pt}$ and in the feed line is the unusable residual. One F-1 oxygen inlet at 3.5 $g_0$ gives 0.41 m.

### PRP-M9 Throttling and chug

**F1, Established.** Chug is a slow oscillation between chamber and feed system, which starts when the injector pressure drop is too small a share of chamber pressure. With chamber filling time $\Theta=L^{\ast}c^{\ast}M_c/(R_uT_c)$ and combustion delay $\tau_b$, solve $\omega\tau_b+\arctan(\omega\Theta)=\pi$ by 60 bisections, then

$$\left(\frac{\Delta p_{inj}}{p_c}\right)_{min}=\frac1{2\sqrt{1+(\omega\Theta)^2}}$$

| $\Theta/\tau_b$ | 0.5 | 1 | 2 | 4 |
|---|---|---|---|---|
| Needed $\Delta p/p_c$ | 0.329 | 0.221 | 0.131 | 0.072 |
| Frequency × $\tau_b$ | 0.364 | 0.323 | 0.292 | 0.273 |

Default $\tau_b$ is 0.6 ms for two liquids, 0.25 ms for gas and liquid, and 0.05 ms for two gases (Tuned), divided by $(p_c/70)^{0.5}$ with $p_c$ in bar.

With fixed orifices $\Delta p/p_c$ falls in proportion to throttle, while the need rises as combustion slows. The lowest throttle is where the two meet (40 bisections), or where the flow separates if that comes first. The worked example needs 0.105 at full thrust, and with a rated drop of 0.20 it can throttle to 64%. A pintle injector changes its orifice area and holds the drop nearly constant, which allows 10:1. Below the limit, thrust oscillates by ±10% at the frequency above and damage builds in document 10.

### PRP-M10 High-frequency instability index

**F1, Tuned.** Chambers ring at $f=\alpha a_c/D_c$ with sound speed $a_c$, chamber diameter $D_c$, and $\alpha$ = 0.586 (first tangential), 0.972 (second tangential) and 1.220 (first radial). An injector can drive frequencies up to about $St V/d$, where $V$ and $d$ are the fuel jet velocity and orifice diameter, and $St$ is 0.1 for elements that strike like on like and 0.2 for unlike [3]. The index compares the two:

$$S=\frac{St V/d}{k_d \alpha_{1T} a_c/D_c},\qquad \lambda_{HF}=\frac{0.05}{1+e^{-(S-0.6)/0.04}}\ \text{per second}$$

$k_d$ is 1.0 for a plain chamber, 2 with baffles, 1.5 with acoustic cavities and 3 with both. The hazard $\lambda_{HF}$ applies at mainstage, triples during starts, and is divided by 10 for each completed series of deliberate-disturbance tests, up to two. A plain chamber can't complete a series: no F-1 injector recovered from a test bomb without baffles [10]. Coaxial elements and pintles are given $S$ = 0.3 (Tuned). Document 10 adds the hazard up against a hidden limit fixed at build.

The constants were set on the F-1's test history [10]. Its early injectors score 1.87 plain and 0.85 with baffles, which gives a 45% chance of instability in a 12 s test (assumed length). In 44 early tests, 20 were unstable. The flight-rating injector scores 0.30, which predicts 0.3 cases in the 11,040 s it ran without one. One engine family set the scale, so the index is a rule for the game, not a prediction for a real engine. In 150 s, 0.4% of engines go unstable at $S$ = 0.3, 5% at 0.4, 43% at 0.5 and 98% at 0.6, before any test series.

Fine orifices mix better, adding $0.01\log_2(5/d)$ to $\eta_{c^{\ast}}$ ($d$ in mm, within ±0.01), but raise $S$. The worked example rings at 1937 Hz. Like-on-like 5 mm orifices give $S$ = 1.01 plain and 0.34 with baffles and cavities.

### PRP-M11 Wear and life

**F1, Tuned.** Each engine carries one damage number $D$, from 0 to 1, passed to HEALTH:

$$D=\sum_{starts}\frac1{N_r}+\int\frac{1}{L_r}\left(\frac{p_c}{p_{c,r}}\right)^{8}\exp\left(\frac{T_t-T_{t,r}}{25 \text{K}}\right)dt$$

$N_r$ and $L_r$ are the design life in starts and seconds: 5 and 2,000 for expendable engines, 50 and 25,000 for reusable ones, 1,000 and 25,000 for small storable engines. A turbine designed to run hotter than 750 K in oxygen-rich gas, or than the gas-generator or 900 K burner values of PRP-M5 in fuel-rich gas, halves $L_r$ for each 50 K. For engines without a turbine, drop the temperature term. Refurbishment lowers $D$ but never below 20% of what had built up. Wear also costs performance: $\eta_{c^{\ast}}$ drops by $0.01D$ and pump efficiency by $0.05D$.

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

Typical values (unconfirmed). Thrust acts along the deflected axis at the gimbal point. Actuator power is $1.5 |\tau_h\dot\delta|$ with hinge torque $\tau_h=0.01FR_t+\tfrac13m_{eng}L_e^2\ddot\delta+F_{side}L_e$, where $L_e$ is the distance from gimbal to nozzle exit (coefficients Tuned). Loss of power freezes or centers the nozzle, as designed.

**Jet vanes**, usually four at the nozzle exit, steer early missiles. For one vane of area $A_v$ at angle $\delta$ in radians:

$$q_e=0.6p_eM_e^2,\qquad F_{lift}=q_eA_v\frac{4\delta}{\sqrt{M_e^2-1}},\qquad F_{drag}=q_eA_v\left[0.05+\frac{4\delta^2}{\sqrt{M_e^2-1}}\right]$$

On the Redstone, whose jet leaves at 1.25 bar and Mach 2.45, four vanes of 0.03 m² (assumed) cost 0.7% of thrust, and a pair turned 10° gives a side force of 2.3%. Opposed vanes roll the vehicle. A carbon vane loses 10% of its area per minute (Tuned).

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

### PRP-M15 Hybrid motors

**F2, Established, flown on suborbital craft only.** Fuel regresses with oxidizer flux $G=\dot m_{ox}/A_{port}$ in kg/(m² s): $\dot r=a (G/10)^n$ in mm/s. HTPB with oxygen uses $a$ = 0.146, $n$ = 0.681, and paraffin with oxygen 0.488 and 0.62 (unconfirmed, to be checked in [18]). Port radius $r$ is the state. Fuel flow is $\rho_f2\pi rL\dot r$ per port, so mixture ratio drifts as the port opens. Paraffin uses the LOX/RP-1 table. The chamber follows PRP-M2 without film, with combustion efficiency 0.95 (Tuned). Oxidizer flow throttles it down to 20%. Limits are $G<700$ kg/(m² s), above which the flame can blow out, and $\Delta p_{inj}/p_c>0.2$.

### PRP-M16 Small thrusters

**F1, Established.** Vacuum specific impulse is an ideal value times a Tuned efficiency.

| Type | Ideal $I$, s | Efficiency | Notes |
|---|---|---|---|
| Cold nitrogen | 76.0 | 0.92 | 293 K, $\varepsilon$ = 50 |
| Cold helium | 176.0 | 0.92 | Leaks, needs heavy tanks |
| Hydrogen peroxide, 90% / 98% | 172 / 187 | 0.93 | $T_c$ 1030 / 1225 K, $\varepsilon$ = 50; Mercury's attitude jets |
| Hydrazine, 40 to 60% of ammonia broken down | 247 to 237 | 0.93 | $T_c$ 1341 to 1184 K |
| N2O4/MMH, 10 to 500 N | from table | 0.87 | Delivers 280 to 310 s |

Pulses shorter than a step act as an impulse at their true time: $J=F(t_{on}+t_{close}-t_{open})$, with valve delays of 5 to 15 ms. Short pulses are less efficient: $I_{pulse}=I(1-0.4e^{-t_{on}/0.05 \text{s}})$ (Tuned). Catalyst beds below 390 K lose life on each cold start, counted in HEALTH.

### PRP-M17 Tanks, pressurization, boil-off and transfer

**F2, Established equations, Tuned coefficients.** Each tank of volume $V$ has a gas zone (ullage) at one temperature $T_u$ holding pressurant $m_g$ and vapor $m_v$, a warm surface layer at $T_s$ with mass $m_s$, and bulk liquid at $T_l$ with mass $m_l$. With $c_{v,v}=c_{p,v}-Z_vR_v$ and gas energy $E_u=(m_gc_{v,g}+m_vc_{v,v})T_u$:

$$V_u=V-\frac{m_l+m_s}{\rho_l},\qquad p=\frac{(m_gR_g+Z_vm_vR_v)T_u}{V_u},\qquad T_i=T_{sat}\left(\frac{Z_vm_vR_vT_u}{V_u}\right)$$

$$\dot q_{u}=h_iA_i(T_u-T_i),\qquad \dot q_s=h_sA_i(T_i-T_s),\qquad \dot q_b=h_bA_i(T_s-T_l)$$

$$\dot m_{ev}=\frac{\dot q_u-\dot q_s}{h_{fg}+c_{p,v}(T_x-T_0)-c_l(T_s-T_0)-(p-p_0)/\rho_l},\qquad T_x=\begin{cases}T_i&\text{evaporating}\\T_u&\text{condensing}\end{cases}$$

$$\dot E_u=\dot m_gc_{p,g}T_{gas}+\dot Q_u-\dot q_u+\dot m_{ev}c_{p,v}T_x-\dot m_{vent}c_{p,u}T_u-p\dot V_u,\qquad \dot V_u=\frac{\dot m_{out}+\dot m_{ev}}{\rho_l}$$

$$m_sc_l\dot T_s=f_s\dot Q_l+\dot q_s-\dot q_b-\dot m_{ev}c_l(T_s-T_l),\qquad m_lc_l\dot T_l=(1-f_s)\dot Q_l+\dot q_b$$

$$\dot m_l=-\dot m_{out}-\dot m_{ev},\qquad \dot m_v=\dot m_{ev}-y_v\dot m_{vent}$$

The interface sits at the saturation temperature $T_i$ of the vapor's partial pressure. $T_0$ is the boiling point at $p_0$ = 1 atm, where $h_{fg}$ is taken. With this denominator, total energy balances to rounding. $Z_v$ is 0.968 for oxygen vapor and 0.905 for hydrogen. $A_i$ is the surface area, $y_v$ the vapor's mass share of the gas, and $\dot Q_u$, $\dot Q_l$ are heat to gas and liquid from document 06. During filling $\dot m_{out}$ is negative and the bulk also gains $\dot m_{in}c_l(T_{in}-T_l)$. The layer keeps the mass $m_s=\rho_lA_i\times0.05$ m, refilled from the bulk, and merges with the bulk when less than that remains.

| Tuned coefficient | Free fall | Under thrust | Mixer on |
|---|---|---|---|
| Gas to surface $h_i$, W/(m² K) | 5 | 30 | 30 |
| Surface to layer $h_s$ | 20 | 100 | 500 |
| Layer to bulk $h_b$ | 2 | 10 | 500 |
| Share of wall heat rising to the layer $f_s$ | 0.2 | 0.5 | 0 |

When the bulk is warmer than the layer it turns over, so $h_b$ is then at least 500. Slosh of amplitude $\zeta$ in a tank of radius $R$ (from document 03) multiplies $h_i$ and $h_s$ by $1+20\zeta/R$ (Tuned), which can collapse tank pressure. The warm layer is drawn last.

Step explicitly at 20 ms, carrying layer and bulk as energies. The regulator supplies $\dot m_g=(p_{set}-p)V_u/(R_gT_{gas}\cdot0.1 \text{s})$, between zero and the orifice limit. The vent opens at its set pressure and passes choked flow. In self-pressurized tanks the pressurant is propellant vapor and $m_g$ stays zero. Expelling oxygen at 3 bar takes 1.09 times the ideal helium mass $pV/(R_gT_{gas})$ at 300 K and 1.16 times at 500 K.

**Pressurant bottle.** Helium of mass $m$ in a bottle of volume $V_B$ at temperature $T$, with wall temperature $T_w$ and wall conductance $hA$:

$$p=\frac{mR_gT}{V_B-mb},\quad b=0.00295\ \text{m³/kg (unconfirmed)},\qquad \frac{d(mc_vT)}{dt}=hA(T_w-T)-\dot m_g\left(c_vT+\frac{pV_B}{m}\right)$$

The wall cools by the same heat. At 300 bar and 293 K the bottle holds 43 kg/m³. Emptied quickly to 20 bar, it delivers 78% of its helium and ends at 99 K. Once bottle pressure falls to 1.1 times the regulator setting (Tuned), the tank is in blowdown: its gas expands, tank pressure falls, and thrust follows PRP-M5.

**Boil-off.** At constant pressure $\dot m_{vent}=\dot Q/h_{fg}$. A 100 m³ hydrogen tank, 90% full and taking 200 W, loses 38.7 kg or 0.61% per day. Sealed in free fall, it climbs from 1.0 to 1.72 bar in 1.2 days, with a layer 1.6 K warmer than the bulk, or in 6.8 days with a mixer.

**Transfer in orbit** (Studied for large cryogenic tanks): settle or use screens, chill the receiver, fill, top off. Flow is $\dot m=0.8A\sqrt{2\rho \Delta p}$ or pump-limited. Chilling 1,000 kg of aluminum from 293 K takes 54 kg of hydrogen, 195 kg of methane or 473 kg of oxygen when 70% of the vapor's warming is used. The receiver can stay sealed below its relief pressure.

**Propellants.** Oxygen, hydrogen, methane, nitrous oxide, ammonia, xenon and krypton are from CoolProp 8.1.0 [4]. The rest are unconfirmed.

| Propellant | Density, kg/m³ | Boils at 1 atm, K | Freezes, K | Storage and hazard |
|---|---|---|---|---|
| Oxygen | 1141 (1253 at 66.5 K) | 90.2 | 54.4 | Cryogenic. Fire |
| Hydrogen | 70.8 | 20.3 | 13.8 | Cryogenic. Fire, leaks |
| Methane | 422 (446 at 95 K) | 111.7 | 90.7 | Cryogenic. Fire |
| RP-1 | 810 | about 490 | 225 | Low hazard |
| Ethanol, 75% with water | 856 | 353 | below 220 | Low hazard |
| N2O4 | 1440 | 294 | 262 | Very toxic |
| MMH | 875 | 361 | 221 | Very toxic, carcinogen |
| UDMH | 786 | 336 | 216 | Very toxic, carcinogen |
| Aerozine-50 | 900 | 343 | 267 | Very toxic, carcinogen |
| Hydrazine | 1004 | 387 | 275 | Must be heated. Very toxic, carcinogen |
| Hydrogen peroxide, 98% | 1431 | 423 | 271 | Slowly decomposes. Burns skin |
| Nitrous oxide | 743 at 298 K (57 bar) | 184.7 | 182.3 | Own pressure. Vapor can detonate |
| Ammonia | 603 at 298 K (10 bar) | 239.8 | 195.5 | Own pressure. Toxic |
| Xenon | 1809 at 313 K, 150 bar | 165.1 | 161.4 | High-pressure gas |
| Krypton | 2417 liquid | 119.7 | 115.8 | High-pressure gas |

### PRP-M18 Built engines and static fires

**F1, Tuned.** Hidden offsets never change once fixed:

| Fixed | Offset, one standard deviation |
|---|---|
| With the design, shared by every engine of the type | 1% in specific impulse for a new design |
| When the engine is built | combustion efficiency 0.5%, throat area 0.5%, injector drop 5%, pump efficiency 1%, mixture trim 1.5%, spool time 5%, thrust direction 0.1° per axis, thrust offset 3 mm |
| When a solid motor is built | burn rate 0.5%, specific impulse 0.3%, thrust direction 0.1° per axis |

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

**Decay heat** uses the ten groups of [document 06](06-thermal-and-power.md) (THP-M16), one state each, so any sequence of burns is covered. Thirty minutes at rated power leave 2.5% of it 10 s after shutdown, 0.08% after one hour and 0.003% after a day. Cooldown also removes the core's stored heat, so cooldown hydrogen is 1.5% of what the burn used if radiators take over at 0.1% of rated power, which happens after 49 minutes, and 3.1% if hydrogen carries a full day. For a 10-minute burn the shares are 2.9% and 6.0%. It leaves at about 1,500 K with $I$ near 640 s, a small, long thrust that the maneuver planner must include.

**Life.** Fuel erodes and cracks. Damage $D$ grows by $dt/L$ with $L=1 \text{h}\cdot e^{-(T_{ch}-2550 \text{K})/60 \text{K}}$, at most 10 h, and by 1/60 per start (Tuned). Document 08 owns the dose from the spent engine. It receives $P_f$, $P_d$, position and direction of the core, shield layers and cone, and the share of fission products lost with eroded fuel, $0.01D$ (Tuned).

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

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Every model above, with the same steps |
| Coast | Chemical and nuclear main engines are Off. Electric thrusters hold constant thrust between events, up to 0.01 m/s². Tanks run the equations of PRP-M17 with the free-fall or mixer coefficients. |
| Campaign | Electric propellant is a ledger. So is boil-off, once vents or refrigeration hold the pressure. Any other tank keeps the Coast equations. |

**Tanks in Coast** use the explicit midpoint method, with a step of at most 60 s and at most a quarter of the fastest time constant among gas, layer and vapor. After each step, gas above the vent setting is removed: $(p-p_{vent})V_u/(\gamma RT_u)$, taking $c_{p,u}T_u$ of energy per kilogram. Nothing is mixed or reset between regimes, so pressure doesn't jump. A tank that ends a burn at 3.00 bar with warm helium falls to 2.16 bar in an hour in either regime, and to 1.74 bar in a day, which takes about 1,900 steps.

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
| PLUME | | all fields, per engine |
| HEAT | heat into each tank zone | heat from engine walls, nuclear core and power processors |
| POWER | bus voltage and available power | demand of pumps, thrusters, valves, heaters |
| FLUID | | mass, temperature and pressure of every tank zone, and all flows |
| LOAD | acceleration along each tank | chamber, manifold and tank pressures, oscillation amplitude and frequency |
| HEALTH | the true copy: efficiency and valve faults | damage $D$, starts used, exposures, and the quantities in section 7 |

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

A 33-engine booster with two tanks takes about 15,000 operations per 10 ms step, a few microseconds. An engine map takes about 7 KiB. All loops have fixed counts.

## 7. Limits handed to document 10

| Quantity | Limit | What follows |
|---|---|---|
| Inlet suction margin $Y/Y_{req}$ | below 1; below 0.4 | cavitation wear and head loss; overspeed |
| Gas at the pump inlet | above 2% by volume | overspeed and shutdown |
| Turbine inlet temperature $T_t$ | 1.1 times rated | blade failure |
| Shaft speed | 1.15 times rated, 1.10 for the lightest engines | burst |
| Start exposures (PRP-M7) | hidden limits fixed at build | no ignition; bearing or seal distress |
| Chamber pressure | 1.2 times rated | burst at 1.5 times, 1.35 for the lightest |
| Wall temperature | table in PRP-M6 | coking, burn-through, hot-gas leak |
| Chug margin, actual over needed $\Delta p/p_c$ | below 1 | oscillation, valve and line fatigue |
| Instability exposure (PRP-M10) | hidden limit fixed at build | burn-through |
| Separation margin $p_{wall}/p_{sep}$ | below 1 | side load on actuators and nozzle |
| Unburned mass at ignition | spike above 1.5 times rated $p_c$ | hard start |
| Gas generator or burner flow | below 5% of rated | flame-out, shutdown |
| Damage $D$ | 0.8 warning, 1 end of design life | rising failure rate |
| Tank pressure | relief, burst, below outside pressure | vent, rupture, buckling (03) |
| Pressurant bottle | 1.1 times regulator setting | blowdown, falling thrust |
| Mixture ratio | ±10% of design | hot streaks, higher wall heat |
| Jet vane area | below 50% of new | weak control |
| Solid motor pressure | case rating | rupture |
| Reactor fuel temperature | 1.05 times rated | fuel loss |
| Cooldown flow | less than decay heat needs | core damage |
| Electric thruster propellant used | allowance in PRP-M20 | loss of thrust or efficiency |

**Time from first sign to burst** (median, Tuned): blade failure 0.02 s; overspeed 0.1 s; instability 0.5 s; side load 0.5 s; bearing or seal distress 5 s; wall burn-through 10 s; hot-gas leak 30 s. Hard starts, bursts and ruptures give no warning.

## 8. Validation

Of the script's 133 comparisons, 103 are checked and pass, 5 are checked and miss, and 25 are fits, where the case helped to choose a setting. Another 5 are targets for the real implementation: component tests (V16 to V18) and headless missions (V19, V20). A source marked "memory" was not found and is unconfirmed.

| Case | What | Tolerance | Result | Source | Status |
|---|---|---|---|---|---|
| PRP-V1 | Check solver against CEA 3.3.4: $c^{\ast}$ and vacuum $I$ at 14 conditions | 0.2% | worst 0.06% | [1], [5] | Pass |
| PRP-V2 | Table interpolation: 60 points for each of 6 pairs; 22 engines | 0.1% | worst 0.083%; 0.007% | Analytic | Pass |
| PRP-V3, V4 | Specific impulse, vacuum and sea level, 22 engines | 2.5% | next table | Next table | 13 pass, **2 miss**, 19 fit |
| PRP-V3 | Throat diameter, RL10A-3-3A and -3-3 | 3% | −0.5%, +1.8% | [3] | Pass |
| PRP-V5 | Eight nozzles, full or separated at sea level | all | 8 of 8, two trivial | Memory, J-2 [16] | Pass |
| PRP-V6 | Pump power: F-1; J-2 fuel, oxidizer; RD-180 balance. F-1 gas-generator flow | 10%; flow 15% | −4.6%; +2.4%, +1.2%; −9.1%; +10.6% | J-2 power [7], rest memory | Pass |
| PRP-V7 | RS-25 throat, 144 against 163 MW/m²; RL10A-3-3A jacket heat | 20%; 10% | −11.8%; +1.6% | Memory; [3] | Pass; fit |
| PRP-V8 | Engine transient, 10 ms against 1 ms, 5 cycles | 0.5% | 0.05% | Analytic | Pass |
| PRP-V9 | Shuttle motor: mean pressure, web burn time, vacuum $I$ | 10%, 5%, 2.5% | +5.0%, −4.2%, −1.7% | [11], throat and web memory | Pass |
| PRP-V10 | Grain mass balance | 0.5% | 0.008% | Analytic | Pass |
| PRP-V11 | Nitrogen and hydrazine thrusters | 5% | −4.3%, −1.6% | Memory | Pass |
| PRP-V12 | Adiabatic helium expulsion; 20 ms against 2 ms; mass and energy balance | 0.3%; 0.5%; 10⁻⁶ | −0.08%; below 0.001%; met | Analytic | Pass |
| PRP-V13 | NRX-A6 power; $I$. $I$ of NERVA flight design, Pewee | 5% | +3.8%; **−5.5%**; −1.5%, +0.7% | [14]; memory | Pass; **miss**; pass |
| PRP-V13 | XE′ power, with one of two published flows. Its $I$ lacks an area ratio and is not scored | 5% | +2.4% | [14] | Fit |
| PRP-V13 | Nuclear engine start, 10 ms against 1 ms | 0.5% | −0.01% | Analytic | Pass |
| PRP-V14 | Thrust, NEXT; NSTAR thrust, flow, $I$ | 3% | −0.3%; 0.0%, −0.5%, −0.9% | [12], [13] | Pass |
| PRP-V14 | SPT-100D thrust; $I$ | 5% | **−5.1%**; +0.5% | [15] | **Miss**; pass |
| PRP-V14 | NEXT flow, $I$; SPT-100B thrust, $I$ | 3%; 5% | +0.2%, −0.8%; −2.3%, −2.3% | [12], [15] | Fit |
| PRP-V15 | Chug limit against a separate curve fit, 4 points | 15% | +8%, +10%, +13%, **+18%** | [3] | 3 pass, **1 miss** |
| PRP-V21 | Tank in Coast: 1 h against Live, 24 h against a converged solution; gas vented in 5 days | 0.1%, 5 K | 0.002%, 0.002 K; 0.04% | Analytic | Pass |
| PRP-V22 | Helium bottle, adiabatic, final temperature | 0.1% | −0.03% | Analytic | Pass |
| PRP-V16 | RL10 start and shutdown trace | 10% in time and impulse | | [19] | Target |
| PRP-V17 | Shuttle motor thrust trace from grain drawings | 5% | | [11] | Target |
| PRP-V18 | Hydrogen tank self-pressurization test | 20% in pressure rate | | [20] | Target |
| PRP-V19 | S-IVB coast and restart, propellant and pressure | 2% of load | | | Target |
| PRP-V20 | Dawn propellant used over the mission | 2% | | | Target |

Jet vanes, alcohol engine and peroxide thrusters fly in the [Mercury-Redstone reconstruction](missions/suborbital-mercury-redstone-3.md).

**Specific impulse by engine**, model / published, in seconds. Published values come from [2], [3], [6], [7], [8] and [9]; "m" marks memory.

| Engine | $p_c$ bar, $\varepsilon$, $MR$ | Vacuum | Sea level |
|---|---|---|---|
| **Checked** | | | |
| RL10A-3-3A | 32.8, 61, 5.0 | 442.7 / 445.6 (−0.6%) | |
| RL10B-2 | 43.6m, 280m, 5.88 | 457.6 / 465.5 (−1.7%) | |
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
| F-1 | 67.7, 16, 2.27 | 309.2 / 304.1m (+1.7%) | 267.6 / 265 (+1.0%) |
| H-1 | 48.6m, 8m, 2.23m | 293.0 / 289m (+1.4%) | 263.9 / 263m (+0.3%) |
| Merlin 1D | 97, 16m, 2.34m | 307.8 / 311 (−1.0%) | 279.0 / 282 (−1.1%) |
| NK-33 | 145.7m, 27.7m, 2.60m | 333.6 / 331m (+0.8%) | 298.7 / 297m (+0.6%) |
| RD-180 | 267, 36.9, 2.72 | 340.6 / 338 (+0.8%) | 315.1 / 311 (+1.3%) |
| Raptor 2 | 300m, 34.3, 3.6 | 347.5 / 347 (+0.1%) | 326.0 / 327 (−0.3%) |
| RD-253 | 147, 26.2, 2.67 | 317.8 / 316 (+0.6%) | 286.1 / 285 (+0.4%) |
| Apollo descent engine | 7.6, 47.5, 1.6 | 310.6 / 311 (−0.1%) | |
| Apollo service engine | 6.7m, 62.5m, 1.6m | 313.5 / 314.5m (−0.3%) | |

The ten checked hydrogen engines average +0.25%, with 1.1% rms. For hydrocarbon and storable engines the only evidence is that one setting fits nine of them, because no modern one was held back as a check. Without film cooling they would read 0.8 to 3.5% high.

**Misses.**

- **Redstone A-7.** Its published thrust, area ratio, chamber pressure and flow together imply a $c^{\ast}$ of 1,753 m/s, above the 1,654 m/s that complete combustion could reach, so at least one of them is wrong.
- **NRX-A6.** The published 869 s exceeds even the ideal 855 s at the published 2,406 K with $\varepsilon$ = 100 (assumed), so it probably refers to other conditions.
- **SPT-100D.** The coefficients come from the older SPT-100B.
- **Chug.** The model asks for more pressure drop than the reference at every point, so it is conservative.

## 9. What is uncertain or speculative

- **Values from memory.** H-1, NK-33 and Apollo service engine data, F-1 and RD-180 turbopump data, RS-25 heat flux, the separation criterion, wall limits and the pull-through depth should be checked against sources first.
- **Tuned with no data behind it:** side-load size, wear exponents, start timings, start exposures, reactor feedback, tank surface coefficients and vane wear. The instability hazard rests on one engine family.
- **Fuel-rich hydrocarbon turbine gas** is not in chemical equilibrium. The methane values are the weakest.

## 10. Questions for other teams

- **PRP-Q8 (04).** AER-M11 says this document uses free-stream pressure at the nozzle. PRP-M3 takes base pressure for separation, and only the thrust equation keeps free-stream pressure. Can its text follow?
- **PRP-Q9 (06).** One hour after a 30-minute burn, the ten decay-heat groups give 15% less than the closed form they were fitted to. Can the fit cover short burns?
- **PRP-Q10 (10).** Can the start exposures of PRP-M7 replace the flat $2\times10^{-4}$ per start in FLR-M2? The fault table also needs entries for burner flame-out and pressurant below regulation.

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
16. Schmucker, *Flow processes in overexpanded chemical rocket nozzles, part 2*, NASA TM-77395, 1984, [NTRS 19840011403](https://ntrs.nasa.gov/api/citations/19840011403/downloads/19840011403.pdf). Used for the J-2 case of PRP-V5. The criterion's coefficients are illegible in this copy.
17. Space1, [Mercury thrusters](https://space1.com/Artifacts/Mercury_Artifacts/Mercury_Thrusters/mercury_thrusters.html).

Found by search but not opened:

18. Karabeyoglu, Cantwell and Zilliac, *Development of Scalable Space–Time Averaged Regression Rate Expressions for Hybrid Rockets*, Journal of Propulsion and Power 23, 2007, [copy](https://web.stanford.edu/~cantwell/AA284A_Course_Material/AA284A_Resources/Karabeyoglu,%20Cantwell%20and%20Zilliac,%20Development%20of%20Scalable%20Space%e2%80%93Time%20Averaged%20Regression%20Rate%20Expressions%20for%20Hybrid%20Rockets%20JPP%20Vol%2023%202007.pdf), for PRP-M15.
19. *RL10A-3-3A rocket engine modeling project*, [library record](https://libcat.library.tamu.edu/Record/in00003718730), with [NTRS 19970010379](https://ntrs.nasa.gov/citations/19970010379), for PRP-V16.
20. Hydrogen tank self-pressurization, [NTRS 19910011011](https://ntrs.nasa.gov/citations/19910011011) and [19920009200](https://ntrs.nasa.gov/citations/19920009200), for PRP-V18.
