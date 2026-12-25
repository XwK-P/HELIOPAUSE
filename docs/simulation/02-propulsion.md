# Propulsion

## 1. What this covers

This document covers everything that produces thrust except fusion and other speculative drives, which are in [document 12](12-advanced-propulsion-and-deep-space.md), and everything that stores and moves propellant. It owns thrust, mass flow, engine state, tank state, and propellant loading and transfer.

**The main result.** A player picks propellants, mixture ratio, chamber pressure, nozzle size, cycle and cooling, and the model returns thrust and specific impulse at any outside pressure, with settings chosen per class of engine and none per engine. Across 12 engines the vacuum specific impulse differs from published values by 1.1% root mean square and 1.7% at worst. Two cautions apply. Most of those published values are from memory and still have to be confirmed; only the RS-25, F-1 and RL10A-3-3A figures were read in a source for this work. And one class setting, film cooling in hydrocarbon and storable engines, was chosen with seven of the twelve results in view ([section 8](#8-validation)).

**What the player notices.** Engines take seconds to start and leave a shutdown impulse. A nozzle built for vacuum separates and shakes at sea level. An injector has a throttle below which it chugs. A pump cavitates when the tank pressure is too low, and an upper stage has to settle its propellant before a restart. Hydrogen boils away. A reactor keeps needing hydrogen after shutdown. Every engine built differs a little from its design, and only a static fire shows by how much.

| Decision | Choice | Why |
|---|---|---|
| Combustion | Tables built offline with NASA CEA, never solved in flight | Interpolation error below 0.01%, and no iterative chemistry to keep identical across platforms |
| Losses | Four computed losses and two class settings (combustion efficiency and film cooling) | The player can trade each loss, and none hides a per-engine fudge |
| Engine map | Each finished design is reduced to a small table of its own | About 400 operations per step, so a 33-engine booster is cheap |
| Engine dynamics | One equivalent turbopump shaft per engine, 10 ms steps | Start, throttle and shutdown shapes matter to the pilot. Separate shafts do not. |
| Cycle limits | Solved from turbine and pump power | Chamber pressure stops where the turbine can no longer drive the pumps, not at a preset cap |
| Tanks | Gas zone, liquid zone and a warm surface layer | Enough for pressurant use, boil-off, stratification and pump inlet conditions |
| Combustion instability | A risk index passed to document 10, not a wave model | No reduced model predicts it reliably. The real industry tests for it. |
| Electric thrusters | Algebraic, with wear integrated over propellant used | They run for months, so they must work in Coast and Campaign |
| Built engines vary | Hidden offsets drawn once per engine | Gives static-fire tests something to find |

All numbers come from [checks/check_02_propulsion.py](checks/check_02_propulsion.py). "(unconfirmed)" marks a value from general engineering knowledge that was not found in a source for this document.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Combustion products and ideal nozzle | F1 table from F3 | Established | 0.06% between the check solver and CEA, below 0.01% from interpolation |
| Delivered specific impulse | F1 | Established losses, Tuned film cooling | 1.1% rms, 1.7% worst |
| Flow separation | F1 | Established criterion, Tuned wall factor | Onset within about 12% in chamber pressure |
| Side load from separation | F1 | Tuned | A factor of 2 |
| Turbopump power balance | F1, at design time | Established | 10% in power, up to 15% in turbine flow, which is 0.3% in specific impulse |
| Start, throttle, shutdown | F2 | Tuned | Shape and duration right, details of a particular engine not |
| Heat flux | F1 | Established (Bartz) with a Tuned factor | 20% at the throat |
| Engine mass | F1 | Tuned (regression) | 15% rms, 32% worst |
| Chug limit | F1 | Established | Conservative by 8 to 18% |
| High-frequency instability | F1 index | Tuned | Ranks designs, does not predict |
| Solid motors | F2, zero-dimensional | Established | 5% in burn time and pressure, no pressure gradient along the grain |
| Tanks | F2, zones | Established | 10% in pressurant, a factor of 2 in stratification |
| Nuclear thermal | F2 | Established, ground-tested hardware | 5% in specific impulse |
| Electric thrusters | F1 | Established | 3% ion, 5% Hall |

**Left out.** Injector element design below the level of orifice size and velocity. Pressure waves in feed lines (water hammer), which peak within milliseconds. Pressure and mixture gradients inside the chamber, apart from the film layer. Erosive burning in solids. Altitude-compensating nozzles and rotating detonation engines, which can be added later as a different nozzle or a different combustion table. Tripropellants. None of these changes a decision the player can make in the first releases.

## 3. Models

Symbols used throughout: $p_c$ chamber pressure, $p_a$ ambient pressure, $A_t$ and $D_t$ throat area and diameter, $\varepsilon = A_e/A_t$ expansion ratio, $MR$ oxidizer to fuel mass ratio, $c^{\ast}$ characteristic velocity (m/s), $C_F$ thrust coefficient, $I$ specific impulse (s), $g_0 = 9.80665$ m/s², $\dot m$ mass flow (kg/s), $R_u$ the molar gas constant.

### PRP-M1 Combustion tables

**F1 from F3, Established.** One table set per propellant pair, built offline with NASA CEA [1] for an infinite-area combustor and a flow that stays in chemical equilibrium (shifting). Frozen flow, where the composition stays fixed from the chamber, is stored as a ratio.

| Table | Axes | Stored values |
|---|---|---|
| Chamber | $MR$ (13 points), $\ln p_c$ (9 points, 1 to 400 bar) | temperature $T_c$, molar mass $M_c$, isentropic exponent $\gamma_c$, $c^{\ast}$, frozen and equilibrium heat capacity, sound speed, viscosity |
| Nozzle | the same two and $\ln \varepsilon$ (16 points, 1.5 to 400) | ideal vacuum $C_{F,v}$, frozen-to-shifting ratio of $I$, exit pressure ratio $p_e/p_c$, exit Mach number $M_e$ |

Axes are evenly spaced in the variable shown, so finding a cell is one multiplication. Interpolate along each axis with the four-point cubic below, where $t$ is the fraction of the way from point 1 to point 2:

$$w_0=-\tfrac12t+t^2-\tfrac12t^3,\quad w_1=1-\tfrac52t^2+\tfrac32t^3,\quad w_2=\tfrac12t+2t^2-\tfrac32t^3,\quad w_3=-\tfrac12t^2+\tfrac12t^3$$

In the first and last cells, use the nearest four points with $t$ measured from the second of them. One pair takes 8,424 values, 66 KiB. Outside the grid, clamp to the edge and raise a "table range" flag. Tables stop at 1 bar, so below that $c^{\ast}$ is held and the engine is treated as starting or stopping.

Mixture ranges are 2 to 8 for LOX/LH2, 1.4 to 3.8 for LOX/RP-1, 1.8 to 4.8 for LOX/CH4 and 1.0 to 3.6 for N2O4 pairs, whose interpolation error has not been measured yet. The wall stream of PRP-M2 must stay inside the range too, which it does for the defaults. At 100 bar and $\varepsilon = 40$ the pairs compare as follows.

| Pair | Best $MR$ | Ideal vacuum $I$, s | $c^{\ast}$, m/s | $T_c$, K | Bulk density, kg/m³ |
|---|---|---|---|---|---|
| LOX/LH2 | 4.7 | 455.2 | 2390 | 3232 | 314 |
| LOX/LCH4 | 3.4 | 369.3 | 1848 | 3604 | 823 |
| LOX/RP-1 | 2.8 | 358.6 | 1788 | 3753 | 1029 |
| N2O4/MMH | 2.3 | 342.0 | 1734 | 3437 | 1206 |
| N2O4/UDMH | 2.8 | 340.0 | 1714 | 3477 | 1183 |
| N2O4/Aerozine-50 | 2.1 | 342.2 | 1739 | 3406 | 1208 |

### PRP-M2 Delivered thrust and specific impulse

**F1, Established losses with one Tuned class setting.** The ideal value is multiplied by four efficiencies:

$$I_{v,mc} = \eta_{c^{\ast}} \eta_{kin} \eta_{bl} \eta_{div}\sum_k w_k \frac{c^{\ast}_k C_{F,v,k}}{g_0}$$

**Streams.** The sum has two streams, the core and a cooler layer along the wall. A fraction $f$ of the fuel is injected as film, and each kilogram of film mixes with $e = 3$ kg of core gas. With $x = f/(1+MR)$:

$$MR_{core}=\frac{MR}{1-f},\qquad o=\frac{MR_{core}}{1+MR_{core}},\qquad w_{wall}=x(1+e),\qquad MR_{wall}=\frac{e o}{1+e(1-o)},\qquad w_{core}=1-w_{wall}$$

| Class | Combustion efficiency $\eta_{c^{\ast}}$ | Film fraction $f$ | Basis |
|---|---|---|---|
| Two liquids injected (pressure-fed, gas generator) | 0.975 | 0.10 | 0.975 from a textbook LOX/RP-1 design [3] |
| Storable propellants, pressure-fed | 0.98 | 0.10 | 0.98 from a textbook storable design [3] |
| Same, with ablative chamber | 0.98 | 0.15 | 15% is the RocketIsp author's guess for the Apollo service engine [3] |
| Hydrogen gas with liquid oxygen, coaxial injector | 0.986 | 0 | RL10A-3-3 design report, quoted in [3] |
| Staged combustion or full flow, hydrocarbon or storable | 0.99 | 0.10 | Tuned |
| Staged combustion, hydrogen | 0.99 | 0 | Tuned |

A poor injector or a short chamber lowers $\eta_{c^{\ast}}$, to 0.92 at the worst. The player buys it back with development tests.

**Kinetic loss.** Some of the energy of recombination is lost because the gas leaves too fast. The frozen share $\phi$ was fitted here to the finite-rate results distributed with RocketIsp [3], with $p_c$ in bar and throat radius $R_t$ in meters:

$$\eta_{kin}=1-\phi\left(1-\frac{I_{frozen}}{I_{shifting}}\right),\qquad \phi=\left[1+A p_c^{ a}\left(\frac{R_t}{0.1}\right)^{b}\left(\frac{\varepsilon}{40}\right)^{c}\right]^{-1}$$

| Class | $A$ | $a$ | $b$ | $c$ | Fit error in $\phi$ |
|---|---|---|---|---|---|
| LOX/LH2 | 0.366 | 0.963 | 0.534 | −0.180 | 0.011 rms |
| LOX with RP-1 or CH4 | 0.330 | 0.862 | 0.508 | −0.265 | 0.011 to 0.014 rms before averaging the two fuels |
| N2O4 with hydrazines | 0.390 | 0.646 | 0.443 | −0.120 | 0.018 rms for UDMH; the MMH data scatter by 0.05 |

**Boundary layer.** The loss is the NASA SP-8120 correlation as digitized and fitted in RocketIsp [3], with $X = 571 p_c D_t$ ($p_c$ in bar, $D_t$ in meters):

$$1-\eta_{bl}=0.01\left[\frac{0.0887 \varepsilon}{X}+\frac{-1.529+1.887\ln(1.228+1.1165 \varepsilon)}{0.1396+0.4840\ln X}\right]$$

**Divergence.** For a bell nozzle, $\eta_{div}=k_0-k_1/\varepsilon$ [3], where bell length is a percentage of the length of a 15° cone with the same area ratio. For a cone of half-angle $\alpha$, $\eta_{div}=(1+\cos\alpha)/2$.

| Bell length | 60% | 70% | 80% (default) | 90% | 100% |
|---|---|---|---|---|---|
| $k_0$ | 0.9795 − 0.021/√ε | 0.9881 | 0.9942 | 0.9971 | 0.9990 |
| $k_1$ | 0.0981 | 0.0903 | 0.0640 | 0.0382 | 0.0273 |

**Thrust.** With delivered $c^{\ast}_d=\eta_{c^{\ast}}\sum_k w_k c^{\ast}_k$, the throat fixes the chamber pressure. The turbine exhaust of an open cycle, a flow fraction $x_t$ at specific impulse $I_t$ (PRP-M5), adds its own thrust. For a nozzle that flows full:

$$p_c=\frac{\dot m_{mc} c^{\ast}_d}{A_t},\qquad F=g_0\left[\dot m_{mc} I_{v,mc}+\dot m_t I_t\right]-p_a A_e,\qquad I=\frac{F}{g_0(\dot m_{mc}+\dot m_t)}$$

The ambient-pressure term applies to the main nozzle only. The model is valid for $p_c$ of 3 to 400 bar and $D_t$ of 5 mm to 1.5 m. Smaller engines use PRP-M16.

### PRP-M3 Flow separation

**F1, Established criterion with a Tuned wall factor.** When the pressure at the wall falls far enough below ambient, the jet leaves the wall. The Schmucker criterion [9] gives the wall pressure at which that happens, at local Mach number $M$:

$$\frac{p_{sep}}{p_a}=(1.88 M-1)^{-0.64}$$

The table gives the average pressure across the flow. Near the lip of a bell nozzle the wall pressure is higher, so $p_{wall}(\varepsilon')=p(\varepsilon')\left[1+0.8 \varepsilon'/\varepsilon\right]$. The 0.8 makes the RS-25's lip pressure 1.8 times the average at 100% power, the middle of a remembered range of 4.6 to 5.7 psi (unconfirmed). That engine then flows full at sea level above 78% power. The ends of the range move this to 70% and 87%. The simpler Summerfield rule, separation below $0.4 p_a$, is not used: it wrongly calls the RS-25, and the RD-180 and Merlin 1D at low throttle, separated.

If $p_{wall}\ge p_{sep}$ at the lip, the nozzle flows full. Otherwise find the smallest $\varepsilon'$ where $p_{wall}<p_{sep}$ by 24 bisections in $\ln\varepsilon'$ between 1.5 and $\varepsilon$. This $\varepsilon_s$ depends on $p_c/p_a$ and $MR$, so it is tabulated per engine at design time. The separated nozzle then works like one cut off at $\varepsilon_s$: use $C_{F,v}(\varepsilon_s)$ and $A_s=\varepsilon_s A_t$ in place of $A_e$. This raises thrust compared with full flow, which is correct.

Separation is lopsided and changes with time. The side force is $F_{side}=0.3 p_a(A_e-A_s)$, Tuned, applied at the exit in a direction that changes every 0.1 s and is smoothed by a 0.05 s first-order filter. The directions come from the repeatable generator, keyed by engine serial number, start number and interval, so a flight replays exactly. Starts and shutdowns pass through this state even in nozzles that flow full at rated power.

### PRP-M4 From choices to an engine

**F1, at design time.** The design tool runs these steps once. The two loops use a fixed number of passes so the result is repeatable.

1. Take the propellant pair, $MR$, $p_c$, $\varepsilon$, vacuum thrust $F_v$, cycle, cooling, injector and materials. Start with $x_t=0$.
2. Look up the ideal values and compute PRP-M2 with a first guess $D_t=0.1$ m. Set $D_t=\sqrt{4F_{v,mc}c^{\ast}_d/(\pi p_c I_{v,mc}g_0)}$ and repeat eight times.
3. Compute the cycle (PRP-M5): turbine flow, pump discharge pressures and the ceiling on $p_c$. In an open cycle the main chamber makes only $F_{v,mc}=F_v(1-x_t)I_{v,mc}/I$, so repeat steps 2 and 3 three times.
4. Set the chamber: contraction ratio $A_c/A_t$ (defaults 1.3 for boosters above 5 MN, 2 to 3 otherwise, 4 below 100 kN) and characteristic length $L^{\ast}=V_c/A_t$ (0.9 to 1.0 m, or 0.8 m with hydrogen gas) (unconfirmed).
5. Compute wall temperatures (PRP-M6), the lowest throttle (PRP-M9) and the instability index (PRP-M10).
6. Compute mass, add the offsets of the built engine (PRP-M18), and store the engine map.

**The engine map** holds, on 7 mixture ratios by 13 throttle points: main-chamber vacuum thrust, both flows, $p_e$, $M_e$, heat to the walls, and the two inlet gains used by PRP-M8. A second map gives $\varepsilon_s$ and the matching thrust loss against $p_c/p_a$. Live flight reads only these.

**Mass** (Tuned, fitted to 15 engines, with $F_v$ in MN, 15% rms when each engine is predicted from the other 14):

$$m_{eng}=1405 F_v^{0.932}\left(\frac{\varepsilon}{30}\right)^{0.257}k_{light}\quad\text{kg}$$

$k_{light}$ is 1.0 for conventional designs and 0.485 for the lightest pump-fed ones, such as Merlin 1D, Raptor 2, NK-33 and RD-253. The player reaches the lower value through material and development choices. Pressure-fed engines need no pumps, so use 0.6 (Tuned). Document 03 owns tank and structure mass. Other propulsion hardware uses these Tuned values, all unconfirmed:

| Hardware | Mass |
|---|---|
| Solid motor, propellant share of loaded mass | 0.88 with a segmented steel case, 0.92 with a wound composite case |
| Small thruster and valves, thrust $F$ in N | $0.3+0.0085F$ kg |
| Nuclear thermal engine without external shield | 1200 kg + 3.7 kg per MW of reactor power |
| Electric thruster, power processor and feed | 10 kg/kW at 2 kW, 7 kg/kW at 7 kW, 4 kg/kW at 100 kW (Studied) |

**Worked example.** A LOX/CH4 gas-generator engine with 1 MN vacuum thrust, 100 bar, $MR$ 3.3 and $\varepsilon$ 20. The ideal specific impulse, both streams included, is 346.4 s. The efficiencies are 0.975 combustion, 0.9974 kinetic, 0.9907 boundary layer and 0.9910 divergence, giving 330.7 s for the chamber. The turbine takes 4.08% of the flow and its exhaust delivers 136 s, so the engine gives 322.8 s in vacuum and 288.1 s at sea level. The throat is 0.260 m across, the exit 1.162 m, the flow 315.9 kg/s, and sea-level thrust 892 kN.

### PRP-M5 Engine cycles and power balance

**F1, Established equations, Tuned default losses.** Pump and turbine power, with inlet pressure $p_{in}$, density $\rho$, efficiency $\eta$, turbine inlet temperature $T_t$ and pressure ratio $\pi$:

$$P_p=\sum_i\frac{\dot m_i(p_{d,i}-p_{in,i})}{\rho_i \eta_{p,i}},\qquad w_t=\eta_t c_p T_t\left[1-\pi^{-(\gamma-1)/\gamma}\right],\qquad P_t=\dot m_{tg} w_t$$

For a gas generator the turbine takes the fraction $x_t=P_p/(\dot m w_t)$ of the engine's flow. Its exhaust leaves a small nozzle at Mach 2, with $T_o=T_t-w_t/c_p$ and $R_g=c_p(\gamma-1)/\gamma$:

$$I_t=\frac1{g_0}\sqrt{\frac{\gamma R_g T_o}{1+2(\gamma-1)}}\left(2+\frac1{2\gamma}\right)$$

| Default | Oxidizer side | Fuel side |
|---|---|---|
| Discharge pressure over $p_c$, gas generator | 1.45 | 1.65 (includes cooling jacket) |
| Same, expander | 1.35 | 2.2 (includes jacket and turbine) |
| Same, electric pump | 1.35 | 1.5 |
| Pump efficiency | 0.75 | 0.73 RP-1 and hydrogen, 0.72 methane |

| Turbine gas | $c_p$, J/(kg K) | $\gamma$ | $T_t$, K | Notes |
|---|---|---|---|---|
| LOX/RP-1, fuel-rich | 2734 | 1.124 | 1060 | (unconfirmed). Do not use CEA here: the real gas is far from equilibrium. |
| LOX/CH4, fuel-rich | 3450 | 1.16 | 900 | Equilibrium estimate |
| LOX/LH2, fuel-rich | 8000 | 1.363 | 920 | From the check solver at $MR$ 0.94 |
| LOX/RP-1 or CH4, oxygen-rich | 1100 | 1.31 | 700 to 900 | From the check solver |
| N2O4 with hydrazines, fuel-rich | 3000 | 1.23 | 1150 | Frozen heat capacity from the check solver; temperature unconfirmed |
| N2O4 with hydrazines, oxidizer-rich | 1150 | 1.31 | 800 to 950 | From the check solver at $MR$ 32 |

Gas generators use turbine efficiency 0.60 and pressure ratio 18. Staged cycles use 0.76 to 0.79.

**Staged cycles** send the turbine exhaust to the main chamber, so $\pi$ sets how high the pumps must push. Each pump $i$ on a shaft moves a fraction $y_i$ of the engine's flow and must reach $p_c(a_i\pi+b_i)$. The turbine passes a fraction $x_t$. The shaft balances only if some $\pi$ gives

$$x_t \eta_t c_p T_t\left[1-\pi^{-(\gamma-1)/\gamma}\right]\ge p_c\sum_i\frac{y_i(a_i\pi+b_i)}{\rho_i\eta_i}$$

The highest $p_c$ that satisfies this for any $\pi$ is the ceiling, found by scanning 500 even steps from 1.01 to 6. The lowest ceiling among the shafts limits the engine. With $X_o=MR/(1+MR)$ and $X_f=1-X_o$ the default flow splits are below. Burner mixture ratios $MR_b$ (oxygen-rich) and $MR_f$ (fuel-rich) follow from the turbine temperature in the second table.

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

Better pumps raise the ceiling in proportion to efficiency. Raptor 2's stated 300 bar needs the hottest pair of turbines in the table.

**Gas generators** have no ceiling but gain less and less. At a fixed exit pressure of 0.6 bar, a LOX/RP-1 engine gives 301.2 s in vacuum at 50 bar, 310.2 s at 100 bar, 312.4 s at 150 bar and 312.2 s at 200 bar, where the turbine takes 8.4% of the flow.

**Expander** engines are limited by the heat that the walls can deliver. Flow grows with the square of size but wall area grows more slowly. At 60 bar, with a turbine pressure ratio of 1.6, the turbine can supply 1.08 times the pump work at 50 kN, 0.88 at 100 kN, 0.74 at 200 kN and 0.57 at 800 kN. The player must therefore lower $p_c$, lengthen the chamber or dump the turbine exhaust overboard as the engine grows.

**Electric pumps** draw $P_p/(\eta_{motor}\eta_{inverter})$, default 0.90 overall, from the POWER bus. Their pumps are smaller, with efficiency 0.70 for oxidizer and 0.65 for fuel. Pumping LOX/RP-1 takes 9.7 kJ per kilogram of propellant at 50 bar and 19.9 at 100 bar. A 200 Wh/kg battery used to 80% and emptied in the burn then weighs 1.9% and 3.8% of the propellant.

**Pressure-fed** engines need tank pressure above $p_c+\Delta p_{inj}+\Delta p_{lines}$, about $1.4 p_c$.

### PRP-M6 Heat flux and cooling

**F1, Established with a Tuned factor.** Bartz's equation for the gas side, in SI, using frozen heat capacity:

$$h_g=k_q \frac{0.026}{D_t^{0.2}} \frac{\mu^{0.2}c_p}{Pr^{0.6}}\left(\frac{p_c}{c^{\ast}}\right)^{0.8}\left(\frac{D_t}{r_c}\right)^{0.1}\left(\frac{A_t}{A}\right)^{0.9}\sigma$$

$$\sigma=\left[\tfrac12\tfrac{T_w}{T_c}f+\tfrac12\right]^{-0.68}f^{-0.12},\quad f=1+\tfrac{\gamma-1}{2}M^2,\quad T_{aw}=T_c \frac{1+Pr^{1/3}(\gamma-1)M^2/2}{f},\quad q=h_g(T_{aw}-T_w)$$

Here $\gamma$ is the frozen value $c_p/(c_p-R_u/M_c)$, $M$ follows from $A/A_t$ by the isentropic area relation, $\mu=1.184\times10^{-7}M_c^{0.5}T_c^{0.6}$ Pa s with $M_c$ in g/mol, $Pr=4\gamma/(9\gamma-5)$, and the throat wall radius $r_c$ is 0.95 $D_t$. The factor $k_q$ is 1.30 for hydrogen engines, 1.0 for methane and storables, and 0.6 for RP-1, whose soot insulates the wall. The 1.0 and 0.6 are Tuned. The 1.30 was fitted to the RL10A-3-3A cooling jacket and is needed because recombination near the wall adds heat that frozen properties miss.

At design time, integrate $q$ along the contour (75 points) to get total heat to the coolant. In flight, two wall nodes per engine, throat and nozzle, are stepped implicitly:

$$\rho_w c_w t_w\frac{dT_w}{dt}=h_g(T_{aw}-T_w)-\frac{T_w-T_{co}}{t_w/k_w+1/h_c},\qquad h_g=h_{g,r}\left(\frac{p_c}{p_{c,r}}\right)^{0.8},\qquad h_c=h_{c,r}\left(\frac{\dot m_c}{\dot m_{c,r}}\right)^{0.8}$$

$T_w$ is the hot-side temperature, $t_w$ and $k_w$ wall thickness and conductivity, and subscript $r$ the rated value. The rated coolant coefficient comes from $h_c=0.023 (k/D_h)Re^{0.8}Pr^{0.4}$ in channels of hydraulic diameter $D_h$. Coolant leaves at $T_{co}=T_{ci}+Q/(\dot m_c c_{p,c})$.

| Cooling | Limit | Value |
|---|---|---|
| Regenerative, copper alloy | hot-side wall temperature | 800 K (unconfirmed) |
| Regenerative, nickel alloy | hot-side wall temperature | 1100 K (unconfirmed) |
| RP-1 as coolant | coolant-side wall, above which coke builds up | 650 K (unconfirmed) |
| Methane as coolant | same | 950 K (unconfirmed) |
| Radiative, niobium / rhenium | wall temperature | 1640 / 2400 K (unconfirmed). Balance $q=\epsilon\sigma T_w^4$. |
| Ablative | throat grows as $\dot r=\dot r_{70}(p_c/7 \text{bar})^{0.8}$ | $\dot r_{70}$ = 0.01 mm/s, Tuned |

Film cooling multiplies the near-wall driving temperature. With $f=0.1$, use 0.85 $T_{aw}$ in the chamber and 0.93 at the throat (Tuned).

### PRP-M7 Start, throttle and shutdown

**F2, Tuned.** Pressures are divided by rated $p_c$, and flow, speed and power by their rated values. State $E=s^2$ is shaft speed squared, $m$ is flow and also $p_c/p_{c,r}$, and $u_m$, $u_t$ are the openings of the main and turbine valves. The pump raises pressure by $\Delta(1.25E-0.25m^2)$, where $\Delta=1.6$ is the rated rise. Setting this equal to what the chamber and lines absorb gives a quadratic with one positive root:

$$K=\Delta-1+p_{in,r},\qquad A=\frac{K}{u_m^2}+0.25 \Delta,\qquad m=\frac{-1+\sqrt{1+4A (1.25 \Delta E+p_{in})}}{2A}$$

$m=0$ when $u_m<0.001$. The shaft equation, with $z=m/\sqrt{\max(E,10^{-6})}$ and pump efficiency factor $e=\min(1,\max(0.3, 2z-z^2))$:

$$\frac{dE}{dt}=\frac2{\tau_s}\left[1.02 u_t m+P_{start}-\frac{m(1.25E-0.25m^2)}{e}-0.02E\right]$$

Step it with the explicit midpoint method at 10 ms. $E$ may not fall below 0. Rated conditions ($u_m=u_t=1$, $p_{in}=p_{in,r}=0.03$) are an exact steady state. Chamber filling takes 1 to 3 ms and is treated as instant.

| Cycle | Main valve opens in | Turbine valve starts, then ramps | Starter power, duration | Spool time $\tau_s$ | Result: time to 90% | Result: shutdown impulse, seconds of full thrust |
|---|---|---|---|---|---|---|
| Gas generator | 0.4 s | 0.3 s, 0.5 s | 0.25, 1.0 s | 0.35 s | 0.77 s | 0.38 |
| Expander | 0.5 s | 0.2 s, 2.0 s | 0.06, 3.0 s | 0.40 s | 2.05 s | 0.39 |
| Oxygen-rich staged | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.90 s | 2.52 s | 0.46 |
| Fuel-rich staged | 0.7 s | 0.7 s, 3.0 s | 0.20, 1.5 s | 0.90 s | 3.93 s | 0.46 |
| Full flow | 0.5 s | 0.5 s, 1.5 s | 0.25, 1.0 s | 0.60 s | 2.22 s | 0.42 |

Shutdown closes the turbine valve over 0.25 s, then the main valve between 0.3 and 0.7 s. The start table gives plausible times and is not fitted to test records. Pressure-fed engines have no shaft and follow $\dot p_c=(p_{c,cmd}-p_c)/\tau$ with $\tau$ = 0.05 s below 1 kN and 0.15 s above. Electric pumps follow the same form with $\tau$ = 0.25 s.

**Throttle and mixture.** The controller drives $u_t$ toward $e+J$ at up to 100% per second, where $e$ is commanded minus actual $p_c/p_{c,r}$ and $\dot J=2e$ per second, starting from the current $u_t$. $u_t$ stays between 0.05 and 1.1, and $J$ stops integrating while $e$ pushes past either limit. Steps from 100% to 60% and to 40%, and back up from 60%, settle within 5% of the step in 1.1 to 3.3 s, with at most 9% overshoot. A second valve trims mixture ratio within ±10%. Without trim, $MR$ follows $\sqrt{\rho_o\Delta p_o/(\rho_f\Delta p_f)}$, so warm or cold propellant shifts it.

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

**Ignition.** Storable propellants light on contact. Spark torches can relight without limit, cartridges of triethylaluminum–triethylborane or pyrotechnics once each. Failed starts belong to document 10: each start adds to an exposure measured against a limit fixed when the engine was built, and adds more when the inlets or chilldown are out of limits. Propellant that gathers unburned before ignition, mass $m_u$, burns at once and gives a pressure spike $\Delta p=m_uR_gT_c/V_c$.

**Chilldown.** Pump and line metal of mass $m_w$ cools with bleed flow $\dot m_b$, using 70% of the vapor's warming (Tuned):

$$m_w c_w\frac{dT_w}{dt}=-\dot m_b\left[h_{fg}+0.7 c_{p,v}(T_w-T_{sat})\right]$$

### PRP-M8 Inlet conditions, settling and ullage

**F1, Established.** A pump needs its inlet pressure to exceed vapor pressure by a margin (net positive suction). Speed $\omega$ is in rad/s and volume flow $Q$ in m³/s. Suction specific speed $S$ is in the usual US units of rpm, gallons per minute and feet, 25,000 for oxygen and RP-1 and 45,000 for hydrogen (both unconfirmed). Dividing it by 2733 converts it to SI:

$$Y_{req}=\left(\frac{\omega\sqrt{Q}}{S/2733}\right)^{4/3}\quad\text{J/kg},\qquad p_{in}-p_v\ge \rho Y_{req},\qquad p_{in}=p_{tank}+\rho a h-\Delta p_{line}$$

$a$ is acceleration along the tank, $h$ the liquid depth above the pump, and $\Delta p_{line}=5\dot m^2/(2\rho A_{line}^2)$ for a line of cross-section $A_{line}$ (the 5 is Tuned). The J-2 oxygen pump works out at 1.72 bar and its hydrogen pump at 0.45 bar above vapor pressure. Below the requirement, pump head is multiplied by $1-1.7(1-Y/Y_{req})$, reaching zero near 40% of the requirement (Tuned), and wear rises tenfold. Swallowed gas above 2% by volume also stops the pump. Boost pumps cut the main pump's requirement by 75% for 3% more engine mass (Tuned).

The flow gain for document 03's pogo work comes from the same model: raising inlet pressure by 5% of rated $p_c$ raises flow by 2.2%.

**Settling.** In free fall, liquid must be pushed to the outlet. The time needed is $t_{settle}=5\sqrt{2L/a}$ for tank length $L$ (the factor 5 allows for rebound and is Tuned). Over 10 m, 0.001 m/s² takes 707 s and costs 0.7 m/s, while 0.01 m/s² takes 224 s and costs 2.2 m/s. A start at an earlier time $t$ draws in gas at a volume fraction of $1-t/t_{settle}$, which nearly always exceeds the 2% limit. Small tanks can use screens or diaphragms and skip settling.

### PRP-M9 Throttling and chug

**F1, Established.** Chug is a low-frequency oscillation between the chamber and the feed system. It starts when the injector pressure drop is too small a share of chamber pressure. With chamber filling time $\theta=L^{\ast}c^{\ast}M_c/(R_uT_c)$ and combustion delay $\tau_b$, solve $\omega\tau_b+\arctan(\omega\theta)=\pi$ by 60 bisections, then

$$\left(\frac{\Delta p_{inj}}{p_c}\right)_{min}=\frac1{2\sqrt{1+(\omega\theta)^2}}$$

| $\theta/\tau_b$ | 0.5 | 1 | 2 | 4 |
|---|---|---|---|---|
| Needed $\Delta p/p_c$ | 0.329 | 0.221 | 0.131 | 0.072 |
| Frequency × $\tau_b$ | 0.364 | 0.323 | 0.292 | 0.273 |

Default $\tau_b$ is 0.6 ms for two liquids, 0.25 ms for gas and liquid, and 0.05 ms for two gases (Tuned), divided by $(p_c/70)^{0.5}$ with $p_c$ in bar.

With fixed orifices, pressure drop falls with the square of flow while $p_c$ falls in proportion, so $\Delta p/p_c$ falls in proportion to throttle. The need also rises as $p_c$ falls and combustion slows. The lowest throttle is where the two meet, found by 40 bisections, or the point of flow separation if that comes first. The worked example, with $\theta$ = 1.31 ms, needs 0.105 at full thrust. With a rated drop of 0.20 it can throttle to 64%. A pintle injector changes its orifice area and holds the drop nearly constant, which allows 10:1. Below the limit, thrust oscillates by ±10% at the frequency above and damage builds in document 10.

### PRP-M10 High-frequency instability index

**F1, Tuned.** Chambers ring like organ pipes. The frequencies are $f=\alpha a_c/D_c$ with sound speed $a_c$, chamber diameter $D_c$, and $\alpha$ = 0.586 (first tangential), 0.972 (second tangential) and 1.220 (first radial). An injector can drive frequencies up to about $St V/d$, where $V$ and $d$ are the fuel jet velocity and orifice diameter, and $St$ is 0.1 for like-on-like and 0.2 for unlike impinging elements [3]. The index compares the two:

$$S=\frac{St V/d}{k_d \alpha_{1T} a_c/D_c}$$

$k_d$ is 1.0 for a plain chamber, 2 with baffles, 1.5 with acoustic cavities and 3 with both. The index sets a hazard per second at mainstage, tripled during starts and divided by 10 for each completed series of deliberate-disturbance tests, up to two:

$$\lambda_{HF}=\frac{0.01}{1+e^{-(S-2.5)/0.25}}$$

Document 10 adds the hazard up as an exposure, and instability begins when it reaches the hidden limit drawn when that engine was built. Across a fleet, 0.4% of engines fail in their first 150 s at $S$ = 1, 16% at 2 and 76% at 3.3. Fine orifices mix better, adding $0.01\log_2(3/d)$ to $\eta_{c^{\ast}}$ ($d$ in mm, within ±0.01), but raise $S$. The worked example has its first tangential mode at 1961 Hz. With 3 mm orifices it has $S$ = 3.3 plain and 1.1 with baffles and cavities.

This index is a game rule built on a design correlation, and the game says so. It rates the F-1's coarse injector, with sizes from memory, at 0.84 without baffles, yet the real engine needed them.

### PRP-M11 Wear and life

**F1, Tuned.** Each engine carries one damage number $D$, from 0 to 1, passed to HEALTH:

$$D=\sum_{starts}\frac1{N_r}+\int\frac{1}{L_r}\left(\frac{p_c}{p_{c,r}}\right)^{8}\exp\left(\frac{T_t-T_{t,r}}{25 \text{K}}\right)dt$$

Running 5% above rated pressure wears an engine 1.5 times as fast. $N_r$ and $L_r$ are the design life in starts and seconds: 5 and 2,000 for expendable engines, 50 and 25,000 for reusable ones, 1,000 and 25,000 for small storable engines. For engines without a turbine, drop the temperature term. Refurbishment lowers $D$ but never below 20% of what had built up. Wear also costs performance: $\eta_{c^{\ast}}$ drops by $0.01D$ and pump efficiency by $0.05D$.

### PRP-M12 Thrust vector control actuators

**F2, Established.** Document 05 commands an angle $\delta_c$. Each axis follows a second-order response with natural frequency $\omega_a$ and damping 0.7, clamped in rate and travel:

$$\ddot\delta=\omega_a^2(\delta_c-\delta)-1.4 \omega_a\dot\delta,\qquad |\dot\delta|\le\dot\delta_{max},\qquad|\delta|\le\delta_{max}$$

| Type | $\delta_{max}$ | $\dot\delta_{max}$ | $\omega_a$ |
|---|---|---|---|
| Large booster engine | 6° | 5°/s | 20 rad/s |
| Reusable or landing engine | 10° to 15° | 15°/s | 30 rad/s |
| Upper-stage engine | 4° | 5°/s | 25 rad/s |
| Slow trim gimbal (Moon lander type) | 6° | 0.2°/s | 2 rad/s |
| Solid motor flexible joint | 8° | 5°/s | 20 rad/s |

All are typical values (unconfirmed). Force is $F$ along the deflected axis at the gimbal point. Actuator power is $1.5 |\tau_h\dot\delta|$ with hinge torque $\tau_h=0.01FR_t+\tfrac13m_{eng}L_e^2\ddot\delta+F_{side}L_e$, where $L_e$ is the distance from gimbal to nozzle exit (coefficients Tuned). A loss of hydraulic or electric power freezes or centers the nozzle, as designed.

### PRP-M13 Clusters

Every engine in a cluster has its own state. Forces are added in fixed engine order, so sums do not depend on threads. Engines sharing a feed line share its pressure drop, computed from the previous step's total flow. Plume effects on neighbors are left out: they change thrust by under 1% at sea level (unconfirmed). Base heating belongs to document 04. Start commands should be staggered by 20 to 100 ms to limit the load step, which document 03 checks. If an engine fails, its gimbal axis and flow stop, and its share of propellant remains usable by the others only if the design includes cross-feed.

### PRP-M14 Solid motors

**F2, Established.** The grain burns normal to its surface at a rate set by pressure and temperature. The states are burned distance $w$, pressure $p$, grain temperature $T_g$ (from document 06) and throat area:

$$\dot w=a_0 e^{\sigma_p(T_g-T_0)} p^{ n},\qquad p_{eq}=\left(\frac{\rho_p a A_b(w) c^{\ast}}{A_t}\right)^{1/(1-n)},\qquad \dot p=\frac{p_{eq}-p}{\tau_c},\quad \tau_c=\frac{V(w) c^{\ast}}{(1-n)A_tR_gT_c}$$

$a=a_0e^{\sigma_p(T_g-T_0)}$ is the rate coefficient at the grain's temperature, with $T_0$ = 289 K and $a_0$ found from the tabulated rate at 4.31 MPa, all in SI units. For $\gamma$ = 1.14, $R_gT_c=0.405 c^{\ast2}$. Step with 20 ms, taking the exact exponential for $p$. At ignition, ramp $A_b$ from zero over 0.3 s for flame spread (Tuned). The burning area $A_b(w)$ and free volume $V(w)$ are tables of 128 points made when the grain is designed. For $N$ cylindrical segments of outer diameter $D$, bore $d$ and length $L$ with both ends burning:

$$A_b=N\left[\pi(d+2w)(L-2w)+\tfrac{\pi}{2}\left(D^2-(d+2w)^2\right)\right]$$

Star, finned and slotted grains use a two-dimensional distance map of the cross-section on a 1 mm grid, computed offline and multiplied by the segment length. Require $n<0.7$; above it pressure runs away. Segments should end their burn within 2% of each other in web, which gives a natural tail-off as $A_b$ falls to zero.

| Property | PBAN with aluminum | HTPB with aluminum |
|---|---|---|
| Density $\rho_p$, kg/m³ | 1757 | 1800 |
| Rate at 4.31 MPa (625 psi), mm/s | 9.35 | 9.0 |
| Exponent $n$ | 0.35 | 0.32 |
| $c^{\ast}$, m/s | 1541 | 1560 |
| $\gamma$ for $C_F$ | 1.14 | 1.14 |
| Pressure sensitivity $\sigma_p/(1-n)$, per K | 0.0020 | 0.0018 |

All unconfirmed. Thrust is $F=0.96 C_{F,v}(\varepsilon) pA_t-p_aA_e$, with the vacuum coefficient $C_{F,v}$ from ideal-gas relations at $\gamma=1.14$. The 0.96 covers particle, boundary-layer and divergence losses. A grain 20 K warmer burns with 4.1% more pressure and 3.9% less time. Throat erosion is 0.1 to 0.3 mm/s (Tuned to motor size). A solid motor cannot be throttled or stopped, except by opening ports that end thrust.

### PRP-M15 Hybrid motors

**F2, Established, flown on suborbital craft only.** Fuel regresses with oxidizer flux $G=\dot m_{ox}/A_{port}$ in kg/(m² s): $\dot r=a (G/10)^n$ in mm/s. HTPB with oxygen uses $a$ = 0.146, $n$ = 0.681, and paraffin with oxygen 0.488 and 0.62 (unconfirmed; candidate source in [11]). At $G$ = 300 they give 1.5 and 4.0 mm/s. Port radius is the state. Fuel flow is $\rho_f2\pi rL\dot r$ per port, so mixture ratio drifts as the port opens. Paraffin uses the LOX/RP-1 combustion table and HTPB gets its own. Combustion efficiency is 0.95. The chamber then follows PRP-M2 without film, with thrust controlled through oxidizer flow down to 20%. Limits are $G<700$ kg/(m² s), above which the flame can blow out, and $\Delta p_{inj}/p_c>0.2$.

### PRP-M16 Small thrusters

**F1, Established.** Vacuum specific impulse is an ideal value times an efficiency.

| Type | Ideal $I$, s | Efficiency | Delivered, s | Notes |
|---|---|---|---|---|
| Cold nitrogen | 76.0 | 0.92 | 70 | 293 K, $\varepsilon$ = 50 |
| Cold helium | 176.0 | 0.92 | 162 | Leaks, needs heavy tanks |
| Hydrazine, 40 to 60% of ammonia broken down | 247 to 237 | 0.93 | 230 to 221 | $T_c$ 1341 to 1184 K |
| N2O4/MMH, 10 to 500 N | from table | 0.87 | 280 to 310 | Tuned |

Pulses shorter than a step are applied as an impulse at their true time: $J=F(t_{on}+t_{close}-t_{open})$, with valve delays of 5 to 15 ms. Short pulses waste propellant: $I_{pulse}=I(1-0.4e^{-t_{on}/0.05 \text{s}})$ (Tuned). Catalyst beds below 390 K lose life on each cold start, counted in HEALTH.

### PRP-M17 Tanks, pressurization, boil-off and transfer

**F2, Established.** Each tank has a gas zone (ullage) at one temperature $T_u$ holding vapor $m_v$ and pressurant $m_g$, a surface layer at $T_s$ with mass $m_s$, and bulk liquid at $T_l$ with mass $m_l$. Tank volume $V$ is fixed.

$$V_u=V-\frac{m_l+m_s}{\rho_l},\qquad p=\frac{(m_gR_g+m_vR_v)T_u}{V_u},\qquad T_i=T_{sat}\left(\frac{m_vR_vT_u}{V_u}\right)$$

$$\dot q_{u}=h_iA_i(T_u-T_i),\qquad \dot q_s=h_sA_i(T_i-T_s),\qquad \dot q_b=h_bA_i(T_s-T_l),\qquad \dot m_{ev}=\frac{\dot q_u-\dot q_s}{h_{fg}+c_{p,v}\max(0,T_u-T_i)}$$

$$\frac{d}{dt}\left[(m_gc_{v,g}+m_vc_{v,v})T_u\right]=\dot m_gc_{p,g}T_{gas}+\dot Q_u-\dot q_u+\dot m_{ev}c_{p,v}T_i-\dot m_{vent}c_{p,u}T_u-p\dot V_u$$

$$m_sc_l\frac{dT_s}{dt}=f_s\dot Q_l+\dot q_s-\dot q_b-\dot m_{ev}c_l(T_s-T_l),\qquad m_lc_l\frac{dT_l}{dt}=(1-f_s)\dot Q_l+\dot q_b$$

$$\dot m_l=-\dot m_{out}-\dot m_{ev},\qquad \dot m_v=\dot m_{ev}-y_v\dot m_{vent},\qquad \dot V_u=\frac{\dot m_{out}+\dot m_{ev}}{\rho_l}$$

The gas–liquid interface sits at the saturation temperature $T_i$ of the vapor's partial pressure. Negative $\dot m_{ev}$ is condensation. When a tank is being filled, $\dot m_{out}$ is negative and the bulk also gains $\dot m_{in}c_l(T_{in}-T_l)$. The surface layer keeps a constant mass $m_s=\rho_lA_i\times0.05$ m, refilled from the bulk, and merges with the bulk when less than that remains. $y_v$ is the vapor mass fraction of the gas. $\dot Q_u$ and $\dot Q_l$ are heat to gas and liquid from document 06, and $A_i$ is the surface area. $c_{p,u}$ and $c_l$ are the heat capacities of the gas mixture and the liquid.

| Tuned coefficient | Free fall | Under thrust | Mixer on |
|---|---|---|---|
| Gas to surface $h_i$, W/(m² K) | 5 | 30 | 30 |
| Surface to layer $h_s$ | 20 | 100 | 500 |
| Layer to bulk $h_b$ | 2 | 10 | 500 |
| Share of wall heat rising to the layer $f_s$ | 0.2 | 0.5 | 0 |

Slosh of amplitude $\zeta$ in a tank of radius $R$ (from document 03) multiplies $h_i$ and $h_s$ by $1+20\zeta/R$ (Tuned), which is how slosh collapses tank pressure. The last liquid drawn in a burn is the warm layer, so the pump inlet margin shrinks as the tank empties.

Step explicitly at 20 ms. The regulator supplies $\dot m_g=(p_{set}-p)V_u/(R_gT_{gas}\cdot0.1 \text{s})$ between zero and the orifice limit. The vent opens at its set pressure and passes choked flow. Helium can be warmed by an engine heat exchanger. In self-pressurized tanks the pressurant is propellant vapor, and $m_g$ stays zero.

The version checked by script holds the liquid at its boiling point and has no surface layer. In it, expelling 92 m³ of liquid oxygen at 3 bar with 300 K helium takes 48.3 kg, 1.09 times the ideal $pV/(R_gT_{gas})$. With 500 K helium it takes 30.8 kg, 1.16 times ideal.

**Boil-off.** At constant pressure, $\dot m_{vent}=\dot Q/h_{fg}$. A 100 m³ hydrogen tank taking 200 W loses 38.7 kg per day, 0.61% per day when 90% full. Sealed and well mixed, it rises from 1.05 to 1.72 bar in 6.8 days when 90% full and 3.1 days when 25% full. A warm surface layer makes real tanks rise faster, and a mixer brings them back to this rate.

**Transfer in orbit** (Studied for large cryogenic tanks). Steps are settle or use screens, chill the receiver, fill, and top off. Flow is $\dot m=C_dA\sqrt{2\rho \Delta p}$ with $C_d$ = 0.8, or pump-limited. Chilling 1,000 kg of aluminum from 293 K takes 54 kg of hydrogen, 195 kg of methane or 473 kg of oxygen when 70% of the vapor's warming is used, and 396, 296 and 760 kg when only latent heat is. Filling without venting works while the receiver stays below its relief pressure, and otherwise it must vent. A settling thrust of 0.001 m/s² on 200 t needs 200 N for the whole transfer.

**Propellants.** Values for oxygen, hydrogen, methane, nitrous oxide, ammonia, xenon and krypton are from CoolProp 8.1.0 [4]. The rest are unconfirmed.

| Propellant | Density, kg/m³ | Boils at 1 atm, K | Freezes, K | Storage | Hazard |
|---|---|---|---|---|---|
| Oxygen | 1141 (1253 at 66.5 K) | 90.2 | 54.4 | Cryogenic | Fire |
| Hydrogen | 70.8 | 20.3 | 13.8 | Deep cryogenic | Fire, leaks |
| Methane | 422 (446 at 95 K) | 111.7 | 90.7 | Cryogenic | Fire |
| RP-1 | 810 | about 490 | 225 | Room temperature | Low |
| N2O4 | 1440 | 294 | 262 | Storable | Very toxic |
| MMH | 875 | 361 | 221 | Storable | Very toxic, carcinogen |
| UDMH | 786 | 336 | 216 | Storable | Very toxic, carcinogen |
| Aerozine-50 | 900 | 343 | 267 | Storable | Very toxic, carcinogen |
| Hydrazine | 1004 | 387 | 275 | Storable, must be heated | Very toxic, carcinogen |
| Hydrogen peroxide, 98% | 1431 | 423 | 271 | Slowly decomposes | Burns skin |
| Nitrous oxide | 743 at 298 K (57 bar) | 184.7 | 182.3 | Under its own pressure | Can detonate as vapor |
| Ammonia | 603 at 298 K (10 bar) | 239.8 | 195.5 | Under its own pressure | Toxic |
| Xenon | 1809 at 313 K, 150 bar | 165.1 | 161.4 | High-pressure gas | None |
| Krypton | 2417 liquid | 119.7 | 115.8 | High-pressure gas | None |

### PRP-M18 Static fires and what the player learns

Each engine built draws hidden offsets once from the repeatable generator: combustion efficiency ±0.5%, throat area ±0.5%, injector drop ±5%, pump efficiency ±1%, mixture trim ±1.5%, spool time ±5% (one standard deviation, Tuned). New designs also draw one offset shared by every engine of the type, ±1% in specific impulse for a new design, shrinking with test experience.

A test stand records thrust, chamber and manifold pressures, both flows, shaft speed, turbine and wall temperatures, and vibration at 100 Hz. Sensors have 0.25% bias on thrust and flow, 0.5% on pressure and 1% on temperature, plus noise. The player sees these traces beside the simulation's prediction. Estimates improve by combining variances, $1/\sigma^2=\sum 1/\sigma_i^2$: one test cuts a 1% uncertainty in specific impulse to 0.24%, and four independent tests to 0.12%. A sea-level stand measures sea-level performance, so a vacuum engine needs either an altitude facility or a short test nozzle. Testing also uses up life in PRP-M11 and exposes manufacturing defects held by document 10.

### PRP-M19 Nuclear thermal rockets

**F2, Established physics. Ground-tested up to about 2,550 K; anything hotter is Studied, not demonstrated.** A reactor heats hydrogen, which expands through a nozzle. Ideal performance is a hydrogen-only table in $T_{ch}$ (1,000 to 3,200 K), $p_c$ and $\varepsilon$, including dissociation. It also stores $c^{\ast}$, which sets $p_c$ as in PRP-M2. Efficiency is 0.96 (Tuned).

$$P_{th}=\dot m \left[h(T_{ch},p_c)-h_{tank}\right],\qquad F=0.96 I_{ideal} g_0 \dot m-p_aA_e$$

| $T_{ch}$, K (60 bar, $\varepsilon$ = 200) | 2200 | 2500 | 2700 | 2900 |
|---|---|---|---|---|
| Delivered $I$, s | 786 | 848 | 889 | 933 |
| Heat added, MJ/kg | 34.3 | 39.8 | 43.8 | 48.3 |
| Thrust per GW, kN | 225 | 209 | 199 | 189 |

**Power.** Fission power $P_f$, as a fraction of rated power $P_0$, follows one delayed-neutron group $C$, with prompt changes taken as instant ($\beta$ = 0.007, $\lambda$ = 0.08 /s):

$$P_f=\frac{\beta C}{\beta-\rho_r},\qquad C\leftarrow C \exp\left(\frac{\lambda \rho_r \Delta t}{\beta-\rho_r}\right),\qquad \rho_r=\rho_{drums}+\alpha_T(T_{fuel}-T_{fuel,r})+\alpha_H\left(\frac{\dot m}{\dot m_r}-1\right)$$

$\alpha_T=-10^{-5}$ per K and $\alpha_H=0.01$ (Tuned), so a hot core slows itself and hydrogen flow raises power. Fuel and gas temperatures follow

$$\kappa P_0\frac{dT_{fuel}}{dt}=P_0(P_f+P_d)-\dot m\left[h(T_{ch})-h_{tank}\right],\qquad T_{ch}=T_{fuel}-200 \text{K}\cdot P_f$$

with heat capacity $\kappa$ = 3.6 kJ/K per MW of rated power (Tuned). At power $P_d$ counts earlier burns only, since rated power already includes the current burn's decay heat. After shutdown it counts them all. The rated fuel temperature $T_{fuel,r}$ is 200 K above the rated $T_{ch}$.

**Control.** The commanded gas temperature $T_{cmd}$ rises from 300 K at up to 80 K/s (unconfirmed), and flow follows it in a straight line from 10% to 100%. The demanded power, held between $10^{-4}$ and 1.1, is what heats that flow to $T_{cmd}$, plus $\kappa\dot T_{cmd}$, plus $\kappa(T_{cmd}+200P_f-T_{fuel})$ divided by 1 s, all as fractions of $P_0$ and with $P_f$ capped at 1. Inverting the first equation gives the reactivity wanted, $\beta(1-C/P_{dem})$, held between $-5\beta$ and $0.8\beta$. The drums supply that minus the two feedback terms, within ±0.05 and at 0.02 per second. Shutdown asks for $-5\beta$. If a stuck drum lets $\rho_r$ pass $0.9\beta$, hold it there and report it to document 10, because the prompt approximation ends. A start from 0.1% power reaches 90% thrust in 28 s. Pump response follows PRP-M7 with the expander values.

**Decay heat.** After a burn of length $t_b$, the core still makes

$$\frac{P_d}{P_0}=0.0622\left[t^{-0.2}-(t+t_b)^{-0.2}\right]$$

at $t$ seconds after shutdown, valid from 1 s (Way–Wigner form, unconfirmed). Restarts add their own terms, kept as a list of up to 16 burns. After 30 minutes at power it gives 2.5% at 10 s, 0.09% at one hour, and a day's total of 19.7 full-power seconds. Removing that heat takes hydrogen equal to 1.8% of the burn's, 2.5% after a 10-minute burn. The hydrogen leaves at about 1,500 K with $I$ near 640 s, a small, long thrust that the maneuver planner must include. Radiators can take over once decay power falls below their capacity.

**Life.** Fuel erodes and cracks. Damage grows by $dt/L$ with $L=1 \text{h}\cdot e^{-(T_{ch}-2550 \text{K})/60 \text{K}}$, at most 10 h, and by 1/60 per start (Tuned). The spent engine is radioactive. Document 08 owns dose, from the $P_0$, burn time and time since shutdown supplied here.

### PRP-M20 Electric thrusters

**F1, Established, flown.** Thrust follows from beam current and voltage. $M_i/q$ is ion mass over charge, 1.361 × 10⁻⁶ kg/C for xenon and 0.869 × 10⁻⁶ for krypton.

$$T=\gamma_T I_b\sqrt{2\frac{M_i}{q}V_b},\qquad \dot m=\frac{I_bM_i/q}{\eta_m},\qquad I=\frac{T}{g_0\dot m},\qquad P=\frac{V_bI_b+P_{loss}}{\eta_{PPU}}$$

| Type | $\gamma_T$ | Beam voltage | Beam current | Utilization $\eta_m$ | $P_{loss}$ |
|---|---|---|---|---|---|
| Gridded ion | 0.955 | grid voltage | up to 30 A per m² of grid at 1,100 V, 35 at 1,800 V (Tuned) | 0.79 to 0.83, including cathode flow | 220 W per A of beam at 28 cm, 150 at 36 cm |
| Hall | 0.95 | 0.90 of discharge voltage | 0.70 of discharge current $I_d$ | 0.81 | included: input is $V_dI_d$ |

The power processor efficiency $\eta_{PPU}$ is 0.93 (Tuned). Below rated power, reduce $I_b$ first, down to 25%, then voltage. Electric thrusters need a cathode heating time of 5 to 10 minutes before a start.

**Life** is limited by erosion, counted as propellant used against an allowance: 140 kg for a 1.35 kW Hall thruster of the SPT-100 class, 235 kg for a 28 cm ion thruster and 900 kg for a 36 cm one (unconfirmed). These are test amounts, not proven wear-out points. Scale with channel or grid area. A magnetically shielded Hall thruster gets 10 times the allowance (Studied).

| Other type | $I$, s | Efficiency | Power | Status |
|---|---|---|---|---|
| Resistojet | 300 | 0.80 | 0.5 to 1 kW | Flown |
| Ammonia or hydrazine arcjet | 500 to 800 | 0.30 to 0.35 | 1 to 30 kW | Flown |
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
| Coast | Chemical and nuclear main engines must be Off. Electric thrusters run at constant thrust between events. Tanks use one temperature for gas and liquid, stepped at 60 s, with the pressure-rise rate multiplied by a stratification factor $1+2\min(1,(T_s-T_l)/1 \text{K})$ taken from the last Live state (Tuned). It decays to 1 over 10 minutes when a mixer runs. Decay heat is integrated in closed form. |
| Campaign | Boil-off and electric propellant are ledgers at rates from the last Coast step. Tank pressure is held at the vent setting or by refrigeration. |

**Leaving Live** requires every engine Off, valves shut and no transfer in progress. The gas and liquid zones are then mixed to one temperature: solve $\sum m_iu_i(T)=U$ for $T$ with total mass and internal energy held, using 40 bisections between the triple point and 400 K. The pressure step this causes is reported to document 03. **Returning to Live** starts all three tank zones at that temperature, and slosh at rest. Wall nodes take their temperature from document 06.

**Events solved exactly:** tank empty, tank at vent or relief pressure, inlet margin reached, thruster at its life limit, decay heat within radiator capacity. Coast finds tank events by inverting the uniform model, whose pressure rises steadily with heat added.

**Residuals.** Shutdown impulse is delivered before the engine reaches Off, so none is lost at a hand-off. Damage $D$ grows only in use, and warp cannot change it. Cooldown hydrogen of a nuclear engine runs in Live for the first 10 minutes. After that it is released in pulses, each an impulse at its true time.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| COMMAND | throttle, start and stop, mixture trim, gimbal angles, valves, heaters, vents | |
| ENV | ambient pressure and composition, gravity | |
| MASS | acceleration along tanks, slosh amplitude | mass and position of each propellant and its rate of change |
| FORCE | | thrust vector and application point per engine, side load, vent and pulse impulses |
| HEAT | heat into each tank zone | heat from engine walls, nuclear core and power processors into named nodes |
| POWER | bus voltage and available power | demand of pumps, thrusters, valves, heaters |
| FLUID | | mass, temperature and pressure of every tank zone, and all flows |
| LOAD | | chamber, manifold and tank pressures, thrust oscillation amplitude and frequency |
| HEALTH | efficiency and valve faults | damage $D$, starts used, and the quantities in section 7 |

Documents 03, 04, 06 and 09 also need the exhaust: exit pressure, Mach number, temperature, $\gamma$, exit radius, flow and thrust per engine. No packet carries these today ([PRP-Q1](#10-questions-for-other-teams)).

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Liquid engine, from its map | 18 (shaft, valves 4, two walls, chill metal, controller 2, pressure, damage, starts, igniters, phase, timer, throat growth, filtered side load 2) | 400, with about 10 powers, roots or exponentials | 10 ms |
| Gimbal, two axes | 4 | 30 | 10 ms |
| Solid motor | 5 (burned distance, pressure, grain temperature, throat radius, damage) | 80 | 20 ms, 10 ms for thrust output |
| Hybrid motor | 6 (port radius, pressure, oxidizer valve, throat radius, damage, phase) | 300 | 10 ms |
| Small thruster | 3 (on-time, pulses, bed temperature) | 20 | pulse, exact |
| Tank | 8 (pressurant, vapor, layer and bulk mass; three temperatures; regulator) | 200 | 20 ms |
| Transfer line | 3 (flow, line temperature, valve) | 60 | 20 ms |
| Nuclear engine, added to the liquid engine | 6 (delayed group, power, fuel temperature, drums, damage, starts), plus 2 per earlier burn | 150 | 10 ms |
| Electric thruster | 5 (beam current, voltage, heater timer, propellant used, starts) | 40 | 1 s in Live, event to event in Coast |

A 33-engine booster with two tanks takes about 1.5 million operations per second of flight, and a cluster of nine with an upper stage under 0.5 million. Four such vehicles stay far below 1% of one processor core. Background vehicles in Coast cost only their tanks, about 200 operations a minute each. Combustion tables take 66 KiB per pair and an engine map about 7 KiB. All loops have fixed counts.

## 7. Limits handed to document 10

| Quantity | Limit | What follows |
|---|---|---|
| Inlet suction margin $Y/Y_{req}$ | below 1 | cavitation wear; head loss; overspeed if below 0.4 |
| Gas at the pump inlet | above 2% by volume | overspeed and shutdown |
| Turbine inlet temperature $T_t$ | 1.1 times rated | blade failure |
| Shaft speed | 1.15 times rated | burst |
| Chamber pressure | 1.2 times rated | chamber burst at 1.5 times |
| Throat wall temperature | section PRP-M6 table | burn-through, coking |
| Chug margin, actual over needed $\Delta p/p_c$ | below 1 | oscillation, valve and line fatigue |
| Instability index $S$ | hazard in PRP-M10 | burn-through within 0.5 s |
| Separation margin $p_{wall}/p_{sep}$ | below 1 | side load on actuators and nozzle |
| Unburned mass at ignition | spike above 1.5 times rated $p_c$ | hard start |
| Damage $D$ | above 0.8 warning, 1 end of design life | rising failure rate |
| Tank pressure | relief setting, burst, and below outside pressure | vent, rupture, buckling (03) |
| Mixture ratio | ±10% of design | hot streaks, higher wall heat |
| Solid motor pressure | case rating | rupture |
| Fuel temperature of a reactor | 1.05 times rated | fuel loss |
| Cooldown flow | less than needed for decay heat | core damage |
| Thruster propellant used | allowance in PRP-M20 | loss of thrust or efficiency |

## 8. Validation

The script runs 83 comparisons and 81 meet their tolerance. Six more rows compare the model with data used to set it and are not counted.

**How to read the source column.** "Read" means the published value was seen in a source for this document. "Memory" means it was not and is unconfirmed. "Analytic" means a closed-form or converged answer.

| Case | What | Tolerance | Result | Source | Status |
|---|---|---|---|---|---|
| PRP-V1 | Equilibrium solver against NASA CEA 3.3.4: $c^{\ast}$ and vacuum $I$ for 8 engines' conditions, 5 propellant pairs | 0.2% | worst 0.06% | Read [1] | Checked, pass |
| PRP-V2 | Table interpolation at 5 points for each of 3 pairs | 0.1% | worst 0.006% | Analytic | Checked, pass |
| PRP-V3 | Vacuum specific impulse of 12 engines | 2.5% | 1.1% rms, worst 1.72% | 2 read, 10 memory | Checked, pass |
| PRP-V3 | Throat diameter, RL10A-3-3 and -3A | 3% | +0.5%, −1.8% | Read [3] | Checked, pass |
| PRP-V4 | Sea-level specific impulse of 6 engines | 2.5% | 0.9% rms, worst +1.37% | 2 read, 4 memory | Checked, pass |
| PRP-V5 | Six nozzles, full or separated at sea level | all | 6 of 6 | Memory | Checked, pass |
| PRP-V6 | Pump power: F-1, J-2 fuel and oxidizer; RD-180 power balance | 10% | −4.6%, +1.2%, −2.5%, −9.1% | Memory | Checked, pass |
| PRP-V6 | F-1 gas-generator flow | 15% | +10.6% | Memory | Checked, pass |
| PRP-V7 | RS-25 throat heat flux | 20% | −11.6% (144 against 163 MW/m²) | Memory | Checked, pass |
| PRP-V8 | Engine transient, 10 ms against 1 ms, 5 cycles | 0.5% | 0.04 to 0.05% | Analytic | Checked, pass |
| PRP-V9 | Shuttle solid motor: total impulse, burn time from web and burn rate, vacuum $I$ | 2%, 5%, 2.5% | +0.1%, −0.1%, −2.1% | Memory | Checked, pass |
| PRP-V10 | Grain mass balance | 0.5% | 0.008% | Analytic | Checked, pass |
| PRP-V11 | Nitrogen and hydrazine thrusters | 5% | −4.3%, −1.6% | Memory | Checked, pass |
| PRP-V12 | Adiabatic helium expulsion; tank step size; mass balance | 0.3%, 0.5%, 10⁻⁶ | all met | Analytic | Checked, pass |
| PRP-V12 | Moon lander descent-stage helium, 1.1 times ideal | 10% | −3.1% | Memory | Checked, pass |
| PRP-V13 | Nuclear engines: XE′, NERVA flight design, Pewee specific impulse | 5% | +4.8%, −1.5%, +0.7% | Memory | Checked, pass |
| PRP-V13 | XE′ power from flow and temperature | 5% | **+12.0%** | Memory | **Checked, miss** |
| PRP-V13 | Nuclear engine start, 10 ms against 1 ms | 0.5% | −0.01% | Analytic | Checked, pass |
| PRP-V14 | NSTAR and NEXT thrust and $I$ | 3% | worst −0.8% | Memory | Checked, pass |
| PRP-V14 | SPT-100 thrust and $I$ | 5% | −2.3%, −2.5% | Memory | Checked, pass |
| PRP-V15 | Chug limit against an independent curve fit, 4 points | 15% | +8%, +10%, +13%, **+18%** | Read [3] | Checked, **one miss** |
| PRP-V16 | RL10 start and shutdown trace, NTRS record in [7] | 10% in time and impulse | | | Target |
| PRP-V17 | Shuttle solid motor thrust trace from grain drawings | 5% | | | Target |
| PRP-V18 | Hydrogen tank self-pressurization test, NTRS records in [8] | 20% in pressure rate | | | Target |
| PRP-V19 | S-IVB coast and restart, propellant and pressure | 2% of load | | | Target |
| PRP-V20 | Dawn propellant used over the mission | 2% | | | Target |

**Specific impulse by engine**, vacuum then sea level, in seconds. The same class settings apply to every row.

| Engine | $p_c$ bar, $\varepsilon$, $MR$ | Model | Published | Error | Model, sea level | Published | Error |
|---|---|---|---|---|---|---|---|
| F-1 | 67.7, 16, 2.27 (read [2]) | 309.2 | 304.1 | +1.7% | 268.6 | 265 (read [2]) | +1.4% |
| Merlin 1D | 97.2, 16, 2.34 | 307.8 | 311 | −1.0% | 279.8 | 282 | −0.8% |
| RD-180 | 257, 36.4, 2.72 | 340.2 | 337.8 | +0.7% | 314.8 | 311.3 | +1.1% |
| Raptor 2 (company figures) | 300, 34.3, 3.6 | 347.5 | 347 | +0.1% | 326.5 | 327 | −0.2% |
| RD-253 | 147, 26.2, 2.67 | 317.8 | 316 | +0.6% | 286.9 | 285 | +0.7% |
| Apollo lunar descent engine | 7.1, 47.5, 1.6 | 310.2 | 305 | +1.7% | | | |
| Apollo service engine | 6.7, 62.5, 1.6 | 313.5 | 314.5 | −0.3% | | | |
| J-2 | 52.6, 27.5, 5.5 | 428.2 | 421 | +1.7% | | | |
| RS-25 | 206.4, 69, 6.03 (read [6]) | 448.9 | 452.3 (read [6]) | −0.7% | 369.5 | 366 (read [6]) | +1.0% |
| RL10A-3-3A | 32.8, 61, 5.0 (read [3]) | 442.7 | 445.6 (read [3]) | −0.7% | | | |
| RL10B-2 | 43.6, 280, 5.88 | 457.6 | 465.5 | −1.7% | | | |
| Vinci | 60.8, 240, 5.8 | 458.2 | 457 | +0.3% | | | |

**Which rows are blind predictions.** The five hydrogen rows use only values fixed beforehand. The 10% film fraction for hydrocarbon and storable engines was chosen after seeing that they came out 0.8 to 3.4% too high without it. H-1 and NK-33 are its labeled fit cases and are left out of the statistics, but the other results were in view when the round number was picked. Those seven rows show that one setting fits seven different engines. They do not show that the model predicted them. The RS-25's nozzle at full power sets the wall factor in PRP-M3 and the RL10A-3-3A jacket sets the hydrogen cooling factor, so neither is counted.

**Misses.** XE′: heating the remembered 35.9 kg/s to the remembered 2,272 K takes 1,277 MW, but the published power is 1,140 MW. That power heats the flow to about 2,060 K and would give 704 s, close to the published 710 s. Either the published temperature is not the average of all the flow, or the remembered flow is wrong. Chug: the model asks for a larger pressure drop than the reference curve at every point, so it is conservative, by 18% where the combustion delay is a quarter of the filling time.

## 9. What is uncertain or speculative

- **Most published engine data were not confirmed.** Few source pages could be opened while this was written: the RS-25 and F-1 pages, NASA's CEA page, and data inside published software packages. Check every value marked "Memory" or "(unconfirmed)" against its source before relying on the validation table. The searches found the records to open, listed under [7] to [11].
- **Tuned with no data behind it:** side-load size, instability hazard, wear exponents, start timings, reactor feedback, tank surface coefficients and stratification shares.
- **Fuel-rich hydrocarbon turbine gas** is not in chemical equilibrium. The methane values are the weakest.
- **Studied, not demonstrated:** nuclear thermal above 2,550 K, large-scale orbital transfer of cryogens, megawatt-class electric stages, tenfold life from magnetic shielding.
- Nothing here is Speculative in the sense of the foundations.

## 10. Questions for other teams

- **PRP-Q1 (foundations, 03, 04, 06, 09).** The packet table has nothing for the exhaust. A PLUME packet is needed with exit pressure, Mach number, temperature, $\gamma$, radius, flow and thrust per engine.
- **PRP-Q2 (01).** Coast allows thrust below "the low-thrust limit", which has no value. Proposed: 0.005 m/s², which covers electric thrust and boil-off venting.
- **PRP-Q3 (06).** Engine walls settle in tens of milliseconds, and component temperatures run at 1 s. Proposed: 02 keeps the hot-gas wall nodes and passes average heat. Fission electric power is owned by 06, and this document assumes it owns the core of a nuclear thermal rocket. Both should use the same decay-heat equation.
- **PRP-Q4 (03).** Pogo couples feed lines and structure at 5 to 30 Hz, but bending modes stop at 10 Hz. This document supplies the inlet pressure-to-flow gain. Who owns the loop?
- **PRP-Q5 (10).** PRP-M10 supplies a hazard per second to be summed against a limit fixed at build. Is a per-start exposure for ignition and turbopump faults wanted in the same form?
- **PRP-Q6 (04).** Is ambient pressure at the nozzle exit in fast flight equal to free-stream pressure? This document assumes so. Base pressure is often lower.
- **PRP-Q7 (08).** Dose near a spent nuclear engine needs more than power, burn time and age. Which further quantities?

## 11. Sources

1. NASA Glenn Research Center, [Chemical Equilibrium with Applications](https://www.nasa.gov/glenn/research/chemical-equilibrium-with-applications), citing Gordon and McBride, NASA RP-1311, 1994 and 1996. Page read. The published `cea` package, version 3.3.4, was run for PRP-V1 and for reactant enthalpies.
2. Purdue University, [Apollo F-1 (Rocketdyne)](https://engineering.purdue.edu/AAE/research/propulsion/Info/rockets/liquids/f1). Read.
3. RocketIsp 0.1.13, Python package; [documentation page on combustion stability](https://rocketisp.readthedocs.io/en/latest/comb_stability.html) seen in search. The package source was read. It holds the digitized NASA SP-8120 boundary-layer chart, bell-nozzle divergence fits, finite-rate kinetics fits, the chug curve, and example files quoting the Pratt & Whitney RL10A-3-3 design report (contract NAS 8-15494), an RL10 modeling report, and the Huzel and Huang design examples.
4. CoolProp 8.1.0, Python package. Run for fluid properties.
5. McBride, Gordon and Reno, NASA TM-4513, 1993, [NTRS 19940013151](https://ntrs.nasa.gov/citations/19940013151), cited in the header of the species data file distributed with Cantera 3.2.0. That file was read for the check solver; the report itself was not opened.
6. Wikipedia, [RS-25](https://en.wikipedia.org/wiki/RS-25), stored copy of 14 December 2026. Read. Its infobox gives an expansion ratio of 78 and its text 69; this document uses 69.

Found by search but not opened. Search results showed no title for the NTRS records, so confirm each before citing it.

7. *RL10A-3-3A rocket engine modeling project*, [library record](https://libcat.library.tamu.edu/Record/in00003718730), and the NTRS records returned with it, [19970010379](https://ntrs.nasa.gov/citations/19970010379) and [19950017370](https://ntrs.nasa.gov/citations/19950017370); *JPP Rocket Engine Throttling Comprehensive Review*, [copy](https://www.sierrafoot.org/x-15/JPP_Rocket_Engine_Throttling_Comprehensive_Review.pdf); returned for the lunar descent engine, [NTRS 20100027320](https://ntrs.nasa.gov/citations/20100027320); [RS-25 data sheet, L3Harris](https://www.L3Harris.com/sites/default/files/2023-07/AJRD-LHX_RS-25_SpecSheet_CMYK_061423_APPROVED.pdf); Wikipedia pages on [J-2](https://en.wikipedia.org/wiki/Rocketdyne_J-2), [RD-180](https://en.wikipedia.org/wiki/RD-180), [RD-253](https://en.wikipedia.org/wiki/RD-253), [Merlin](https://en.wikipedia.org/wiki/SpaceX_Merlin) and [Raptor](https://en.wikipedia.org/wiki/SpaceX_Raptor).
8. Returned for hydrogen tank self-pressurization, NTRS records [19910011011](https://ntrs.nasa.gov/citations/19910011011) and [19920009200](https://ntrs.nasa.gov/citations/19920009200); for the Shuttle solid motor, [19900016748](https://ntrs.nasa.gov/citations/19900016748).
9. *Flow processes in overexpanded chemical rocket nozzles*, [copy](https://typeset.io/pdf/flow-processes-in-overexpanded-chemical-rocket-nozzles-part-5cakywyxoa.pdf); NTRS records returned with it, [19840011402](https://ntrs.nasa.gov/citations/19840011402) and [19750003989](https://ntrs.nasa.gov/citations/19750003989). The Schmucker criterion above is from memory (unconfirmed).
10. *An historical perspective of the NERVA nuclear rocket engine technology program*, final report, [OSTI 5300038](https://www.osti.gov/biblio/5300038); returned for the NEXT ion thruster life test, [NTRS 20140016766](https://ntrs.nasa.gov/citations/20140016766); SPT-100, [Wikipedia](https://en.wikipedia.org/wiki/SPT-100).
11. Karabeyoglu, Cantwell and Zilliac, *Development of Scalable Space–Time Averaged Regression Rate Expressions for Hybrid Rockets*, Journal of Propulsion and Power, vol. 23, 2007, [copy](https://web.stanford.edu/~cantwell/AA284A_Course_Material/AA284A_Resources/Karabeyoglu,%20Cantwell%20and%20Zilliac,%20Development%20of%20Scalable%20Space%e2%80%93Time%20Averaged%20Regression%20Rate%20Expressions%20for%20Hybrid%20Rockets%20JPP%20Vol%2023%202007.pdf).
