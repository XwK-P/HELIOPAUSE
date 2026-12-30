# First static firing at night

This page works through the first engine test of the campaign: one small rocket engine, bolted to a stand in the dark in 1951, burning liquid oxygen and alcohol for 30 seconds. It gives the picture, light, sound and heat that the game's models produce, so that the team building the scene can work from numbers. The flame appears 0.3 s after the command, thrust is full after about a second, and an observer 1 km away hears nothing for almost three seconds more. The flame is pale yellow and you can see through it. At 60 m it gives 3.1 lux, more than ten times full moonlight. At the end the engine takes three seconds to die, and the fading flame turns orange and flares to about eight times its normal light.

Kerosene in the same engine would give nearly the same thrust and sound but some 310 times the light. The page carries both sets of values, so the fuel can be switched.

| Decision | Reason |
|---|---|
| Burn 75% alcohol at 16 bar, and keep the exit pressure at 0.77 atm, below the outside pressure | It follows from the published thrust of the nearest real engine. Diamonds form because the pressures differ, so nothing has to be added for the picture. |
| Leave 9 nozzle diameters, 4.3 m, between nozzle and deflector | Four bright spots fit. The fourth sits 0.4 m above the plate, in the glare of the impact, so three stand clear. |
| Give the deflector 180 kg/s of water | A white cloud needs more than 2 kg of water per kilogram of exhaust. The 57 kg/s of a real stand of 1946 gives clear, hot steam and puts the steel plates at risk. |
| Let the shutdown take 3.2 s | A Redstone, whose turbine also ran on hydrogen peroxide, stopped this slowly in flight |
| Compute light from temperature, soot and sodium in each piece of gas, and check it against one total | The total is 11,300 cd (candela) for alcohol and 3.5 million cd for kerosene |
| Treat the brightness as good to a factor of 3 | No measured light level of such a firing was found |

The numbers come from [check_mission_static_firing.py](../checks/check_mission_static_firing.py), which is evidence for the design and not game code. It writes the whole firing, 412 moments by 79 quantities with units in the header, to [first-static-firing.csv](../reference/first-static-firing.csv). There a blank means that no such spot exists, and 0 dB that no sound has arrived.

## 1. What the player sees and hears

Time 0 is the ignition command. Position A is 60 m from the nozzle, B is the bunker at 150 m, and C is the observation point at 1,000 m. They stand 60°, 120° and 75° from the direction in which the deflector sends the exhaust.

| Time, s | What happens | Seen | Heard at A |
|---|---|---|---|
| Hours before | Oxygen tank filled | Frost grows on the bare oxygen tank and lines, at first 1.3 mm per hour in still air and 2.4 in a wind of 5 m/s. The vent passes 70 g/s of cold oxygen, which makes 0.9 m³/s of sinking white vapor. | Hiss of the vent |
| −5 | Deflector water on | Spray | Rush of water |
| −3 | Oxygen vent closes, tanks pressurized | The vapor stops | Hiss ends |
| 0 | Igniter | A spark inside the nozzle, 50 cd from 0.05 s | Faint fizz |
| 0.31 | First flame | A soft, sooty, yellow-orange flame, 0.29 m wide in a 0.48 m nozzle. Steam jets from the turbine exhaust. All frost falls in the next 2 s. | Arrives at 0.48 s: a soft thump |
| 0.37 | Light peaks at 38,600 cd | Over three times the steady brightness | |
| 0.60 | Nozzle runs full, at 40% pressure | The orange clears to pale yellow. Eight close, faint spots spread out along the jet. | Roar rising, 123 dB, with crackle |
| 1.07 | 90% of rated pressure | Five spots, then four | 132 dB. A stutter at 100 to 230 Hz stops. |
| 1.30 | 109%, then steady by 2 s | White cloud pours from the deflector at 350 m/s and slows to a tenth of that by about 50 m | 135 dB |
| 3.2 | Sound reaches C | | At C: silence, then 106 dB |
| 30.0 | Cutoff command | Spots draw closer together | Roar falls |
| 30.4 | Below the limit for smooth burning | | Stutter returns, falling in pitch |
| 30.9; 31.1 | Half pressure; flow leaves the nozzle wall | Jet narrows and turns orange | Pitch drops |
| 32.3 | Orange flash, 92,300 cd | Eight times steady | 117 dB |
| 33.2 | Last flow | Leftover alcohol burns below the lip in a lazy flame 1.5 m wide and 2.9 m tall, 9,700 cd. After 3 s it is half that size and gives 1,300 cd. | Silence from 33.4 s |
| 36.1 | | Steam drifts off in the dark | At C: the roar ends |

## 2. Inputs, and how far to trust them

The nearest real engine is Reaction Motors' XLR10, which flew on the Viking rocket from 1949. It burned 95% alcohol, not 75%. The game's engine uses the V-2's 75% mixture, which burns cooler and is gentler on the walls.

Grades: **B** is a published measurement or period record, **C** a secondary source, **D** chosen, Tuned or unconfirmed.

| Input | Value | Source | Grade |
|---|---|---|---|
| Thrust at sea level; in vacuum | 93 kN; 111 kN. Viking: 92.5; 110.3 to 110.5 kN | [1], [2] | C |
| Flow; sea-level specific impulse of the Viking engine | 50 kg/s from its pumps, so 189 s [2]. 179.6 s [1] would need 52.5 kg/s. The pump figure fits better: 7,000 lb of propellant [5] over the planned 65 s [2] is 49 kg/s. | [1], [2], [5] | C |
| Pump speed | 9,944 rpm, which is what the Bench gives this engine ([Articles, 3.5](../../design/articles/03-liquid-engine.md#35-calculated-figures)). Viking: 10,000 rpm | Chosen; [2] | D; C |
| Chamber pressure | 16 bar. The V-2 had 15.0 bar [3]. No figure was found for the Viking. | Chosen | D |
| Area ratio; mixture ratio; exit diameter | 4; 1.3; 0.480 m | Chosen | D |
| Chamber | 0.42 m across, 0.045 m³. Injector pressure drop 0.25 of chamber pressure. A sturdy build ([PRP-M4](../02-propulsion.md#prp-m4-from-choices-to-an-engine)), which bursts at 1.8 times rated pressure. | Chosen | D |
| Throat wall | Nickel, 2.5 mm, 60 W/(m K), 8,900 kg/m³, 520 J/(kg K). All the alcohol cools it at 15 m/s, through a gap of 1.98 mm, and at 26 bar, the pressure its pump delivers ([PRP-M5](../02-propulsion.md#prp-m5-engine-cycles-and-power-balance)). It counts at every temperature with the fixed values of [PRP-M6](../02-propulsion.md#prp-m6-heat-flux-and-cooling): 856 kg/m³, 0.25 W/(m K), 9 × 10⁻⁴ Pa s, 3,200 J/(kg K), Prandtl number 12. | Chosen | D |
| Burn | 30 s, the nominal static firing of a Viking, which an alcohol level sensor ended | [5] | B |
| Combustion and film losses | [PRP-M2](../02-propulsion.md#prp-m2-delivered-thrust-and-specific-impulse) | Tuned | D |
| Valves, start | Alcohol opens from 0.27 to 0.67 s, oxygen from 0.30 to 0.70 s, turbine from 0.6 to 1.1 s. The starter adds 0.25 of rated power from 0.3 to 1.3 s. $u_m$ in [PRP-M7](../02-propulsion.md#prp-m7-start-throttle-and-shutdown) is the smaller of the two main valves. | Tuned, chosen | D |
| Valves, shutdown | Turbine closes from 30.0 to 31.2 s, oxygen from 30.2 to 33.1 s, alcohol from 30.3 to 33.2 s. $u_m$ is their mean. The mixture is 1.3 times oxygen over alcohol opening, held between 0.75 and 2. | Tuned, chosen | D |
| Turbine exhaust | 0.66 kg/s, 64% steam and 36% oxygen, at about 550 K, from 0.3 to 31 s. White within a few pipe diameters. | [PRP-M22](../02-propulsion.md#prp-m22-light-from-the-exhaust) | D |
| Tanks | Oxygen 1.56 m³ with 7 m² of bare wall, alcohol 1.60 m³, both 1.1 m across. They hold enough for 60 s. Oxygen boils off at 10 g/s per m² in still air, falling to 8.5 after two hours. | Chosen; PRP-M22 | D |
| Leftover alcohol | 0.3 kg/s at 33.2 s, falling with a time constant of 1.5 s. It burns at 1.2 MW/m³ and 1,700 K, with 6.3 × 10⁻³ g/m³ of soot. | Tuned | D |
| Soot and sodium in the exhaust | PRP-M22 | Tuned | D |
| Deflector | Face at 45°, curved foot, a fifth of the momentum lost, 3.4 dB of sound lost | Chosen | D |
| Water | 180 kg/s, of which 75% touches the jet | Chosen | D |
| Bunker | Concrete 0.46 m thick, two slits of 0.10 by 0.61 m, as at White Sands. 25 mm glass is chosen. | [4] | B, D |
| Air | 15 °C, 1 atm, 60% humidity for sound and 50% for fog, visibility 20 km | Chosen | D |

**Is the exit pressure really below 1 atm?** Yes. The two published thrusts fix the exit area at 0.176 m². For any chamber pressure between 12 and 22 bar the exit pressure is then 0.89 to 0.62 atm. On a stand at 1,200 m altitude, as at White Sands, 0.77 atm would be 0.89 of the outside pressure, and the diamonds weaker.

**Stands of about 1950.** Vikings were tested on their launch platform above a pit 9.1 m deep, 19 diameters of this engine. The nearby V-2 stand sent exhaust through a hole in a platform onto a curved, steel-lined wall, with up to 900 gallons of water per minute (57 kg/s). In its first firing, 57 s in 1946, the plates turned red hot, tore loose and set brush alight 230 m away [4].

## 3. Method

| Part | Model |
|---|---|
| Pressure, flow, thrust, wall temperature | PRP-M1 tables, PRP-M2, M6, M7, in 10 ms steps |
| Flow leaving the nozzle wall | PRP-M3 |
| Jet, diamonds, afterburning, deflector, steam | [PRP-M21](../02-propulsion.md#prp-m21-the-exhaust-jet). An axisymmetric flow solution checks the first two cells. |
| Light | PRP-M22, over the free jet and the impact zone |
| Sound | [PRP-M23](../02-propulsion.md#prp-m23-sound-at-a-listener) |
| Failures | PRP-M7 to M11, and [document 10](../10-failures-and-reliability.md) |

The firing runs in Live or Fast. The engine reads COMMAND and ENV and writes PLUME, HEAT, FLUID and HEALTH. The agency receives it already tested, so its offsets (PRP-M18) are small and known. They are zero here. Outside states are computed at 15 pressures and 5 mixture ratios and interpolated in time.

## 4. Results

### Steady burn

| Quantity | 75% alcohol | Kerosene, same engine |
|---|---|---|
| Thrust; flow; specific impulse at sea level | 93.0 kN; 44.9 kg/s; 211 s | 92.8 kN; 41.9 kg/s; 226 s |
| Mixture ratio; chamber temperature | 1.30; 3,044 K | 2.27; 3,389 K |
| Exit Mach number, pressure, temperature | 2.51, 0.77 atm, 2,196 K | 2.53, 0.75 atm, 2,398 K |
| Jet at outside pressure: Mach, speed, temperature | 2.37, 2,275 m/s, 2,283 K | 2.37, 2,455 m/s, 2,507 K |
| Shock-cell length | 1.22 m, 2.55 $D_e$ | 1.22 m, 2.54 $D_e$ |
| Bright spots below the nozzle | 0.48, 1.70, 2.85, 3.94 m | The same, half veiled by soot |
| Undisturbed core; end of flame without a deflector | 13.2; 15.3 $D_e$ | 13.3; 19.4 $D_e$ |
| Hottest burning gas | 2,435 K | 2,745 K |
| Gas on the plate: at rest; mean over the 45° face, at 3.0 atm | 2,970 K; 2,770 K | 3,290 K; 3,050 K |
| Light of the free jet; of the impact zone | 6,900; 4,400 cd | 2.39; 1.11 million cd |
| Luminance of the jet at 5 $D_e$; of the impact zone | 4,000; 14,000 cd/m² | 1.2; 3.7 million cd/m² |
| Color (CIE $x$, $y$) of jet; impact | 0.52, 0.42; 0.54, 0.43 | 0.47, 0.41 for both together |
| **Lux on a card facing the engine at A, B, C** | **3.1, 0.49, 0.009** | **960, 150, 2.9** |
| Sound at A | 135 dB | 135 dB |

$D_e$ is the exit diameter. The impact zone is a layer 6 cm thick over 0.31 m² of the plate. It faces away from B. If the plate hides it there, B gets 0.30 lux from the free jet alone. Thrust and flow are those of the nozzle alone. With the turbine's 0.66 kg/s of peroxide in the flow, specific impulse is 208.1 s. Its exhaust also pushes, with 0.65 kN. With both counted it is 209.6 s, the figure that the Bench shows.

The throat wall settles at 835 K on its hot side, against a limit of 1,100 K, and gets 90% of the way in 1.6 s. The throat takes 8.7 MW/m². Alcohol boiling at the wall holds the cold side at 474 K, 5 K above its boiling point, as long as the flux stays under the burnout limit of 12.99 MW/m² (PRP-M6). A steel wall of the same thickness would run at 1,190 K, above its limit.

### Start and shutdown

| Time, s | Pressure, % | Mixture | Thrust, kN | Jet radius at nozzle, m | Cell, m | Spots in gap | Light, cd | Lux at A | Steam, kg/s |
|---|---|---|---|---|---|---|---|---|---|
| 0.35 | 5 | 0.81 | 1.5 | 0.147 | none | 0 | 18,900 | 5.2 | 1 |
| 0.50 | 28 | 1.13 | 15 | 0.216 | 0.49 | 12 | 13,900 | 3.8 | 25 |
| 0.60 | 40 | 1.18 | 26 | 0.240 | 0.66 | 8 | 8,100 | 2.2 | 43 |
| 0.80 | 59 | 1.30 | 48 | 0.240 | 0.88 | 6 | 10,300 | 2.8 | 72 |
| 1.00 | 82 | 1.30 | 73 | 0.240 | 1.08 | 5 | 10,800 | 3.0 | 105 |
| 1.30 | 109 | 1.30 | 103 | 0.240 | 1.29 | 4 | 11,600 | 3.2 | 135 |
| 20 | 100 | 1.30 | 93 | 0.240 | 1.22 | 4 | 11,300 | 3.1 | 132 |
| 30.6 | 70 | 1.25 | 60 | 0.240 | 0.98 | 5 | 8,400 | 2.3 | 89 |
| 30.9 | 50 | 1.24 | 37 | 0.240 | 0.78 | 6 | 7,800 | 2.1 | 58 |
| 31.2 | 31 | 1.23 | 17 | 0.234 | 0.54 | 10 | 16,700 | 4.6 | 30 |
| 31.6 | 17 | 1.22 | 8 | 0.163 | 0.29 | 18, blurred | 40,000 | 11 | 10 |
| 32.0 | 10 | 1.19 | 5 | 0.147 | none | 0 | 63,400 | 17 | 4 |
| 32.4 | 7 | 1.14 | 2 | 0.147 | none | 0 | 80,500 | 22 | 1 |
| 33.2 | 0 | | 0 | | none | 0 | 9,700 | 2.7 | 0 |

The flow separates from the nozzle wall below about a third of rated pressure. Its radius at the nozzle is then smaller than the exit's 0.240 m. Two sums say how slowly the engine stops, both from the cutoff command on. **The shutdown impulse** of [PRP-M7](../02-propulsion.md#prp-m7-start-throttle-and-shutdown) is chamber pressure over rated pressure, summed over time: 1.04 s. **The impulse of the thrust** is thrust over full thrust at sea level, summed the same way: 0.86 s. It is less because the outside air takes nearly the same force off a weak jet as off a strong one.

### The jet along its axis

These are test values for a flow solver, from a steady solution at the worked exit state, without friction and before air mixes in. The gas leaves parallel to the axis. Pressure, temperature and speed are means over the circle of radius $D_e/8$, 6 cm, around the axis. On the axis itself the shocks meet in a point, and how high the pressure peaks there depends on how finely a solver divides the jet. Beyond 5 $D_e$ use the spot positions above: 1.0, 3.6, 6.0 and 8.2 $D_e$. Mixing weakens each later spot.

| $x/D_e$ | 0 | 0.5 | 1.0 | 1.5 | 2.0 | 2.5 | 3.0 | 3.5 | 4.0 | 4.5 | 5.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Pressure, atm | 0.77 | 0.77 | 1.65 | 1.18 | 0.96 | 0.72 | 0.78 | 1.30 | 1.24 | 1.13 | 0.53 |
| Temperature, K | 2196 | 2196 | 2454 | 2347 | 2277 | 2186 | 2211 | 2384 | 2368 | 2336 | 2094 |
| Speed, m/s | 2363 | 2363 | 2083 | 2207 | 2280 | 2371 | 2325 | 2166 | 2184 | 2218 | 2460 |
| Outline radius over $D_e$ | 0.500 | 0.463 | 0.438 | 0.431 | 0.471 | 0.481 | 0.467 | 0.443 | 0.432 | 0.463 | 0.478 |
| Core brightness from the side, over a jet without cells | 0.5 | 0.7 | 2.6 | 1.7 | 0.9 | 0.5 | 0.8 | 1.7 | 1.7 | 1.1 | 0.5 |

The first spot is therefore about six times as bright as the gap after it, before the burning layer around the jet adds its even glow. The totals here leave the cells out, which changes them by about 5%.

### Light from the local gas

With exhaust share $Y$ by mass, gas density $\rho$ in kg/m³ and pressure $p$ in atm:

$$\rho_s=1000\,Y_s\,Y\rho\,\beta\ \ [\mathrm{g/m^3}],\qquad n=c_{Na}\,Y\rho\ \ [\mathrm{m^{-3}}],\qquad \beta=\max\left[0.05,\min\left(1,\frac{2Y}{Y_{st}}-1\right)\right]$$

| | Alcohol | Kerosene |
|---|---|---|
| Soot share $Y_s$ at 50% pressure and above; at 10% and below (logarithmic in between) | 2 × 10⁻⁶; 10⁻⁴ | 0.004; 0.03 |
| $c_{Na}$, free sodium atoms per kg of exhaust | 2.5 × 10¹⁸ | 1.34 × 10¹⁹ |
| Burn-out mixture $Y_{st}$ | 0.670 | 0.400 |
| Temperature of soot below that of gas | 0 K | 300 K |

Past the end of the core, multiply $\rho_s$ also by $e^{-t/8\,\mathrm{ms}}$, with $t$ the time in the flow since then.

**Soot** absorbs $4.23\rho_s$, $4.69\rho_s$ and $5.55\rho_s$ per meter in red (610 nm), green (550 nm) and blue (465 nm). It emits $\rho_s$ times the values below. Interpolate their logarithm in $1/T$.

**Sodium** light grows more slowly than the path, because its narrow lines fill up. Carry the column $N=\int n\,dl$ from the eye. Each step adds $G(T)\,[W(N+n\,dl)-W(N)]$ in cd/m², dimmed only by soot in front, with

$$W(N)=10^9\sum_{f,\lambda}\frac{\lambda^2}{c}\,\frac{S}{\sqrt{1+S/(4\gamma)}}\ \ [\mathrm{nm}],\qquad S=2.654\times10^{-6}fN,\qquad\gamma=4\times10^9\,p$$

for $f$ = 0.641 at 589.0 nm and 0.320 at 589.6 nm. $W$ is 0.0028, 0.022, 0.097 and 0.32 nm at $N$ = 10¹⁵, 10¹⁶, 10¹⁷ and 10¹⁸ per m² at 1 atm. One cd/m² of sodium light is (2.73, 0.60, −0.13) in linear Rec. 709.

| Gas temperature, K | Black body at 610, 550, 465 nm, W/(m² sr nm) | Soot light per meter for 1 g/m³, linear Rec. 709 (R, G, B), cd/m² | Same, luminance | Sodium $G$, cd/m² per nm |
|---|---|---|---|---|
| 1,400 | 0.068, 0.018, 0.0014 | (3.4, 0.48, −0.07) × 10⁴ | 1.06 × 10⁴ | 24 |
| 1,600 | 0.56, 0.19, 0.022 | (2.7, 0.53, −0.04) × 10⁵ | 9.4 × 10⁴ | 208 |
| 1,800 | 2.9, 1.15, 0.19 | (1.32, 0.33, 0.002) × 10⁶ | 5.2 × 10⁵ | 1,140 |
| 2,000 | 10.7, 4.9, 1.05 | (4.8, 1.46, 0.11) × 10⁶ | 2.1 × 10⁶ | 4,410 |
| 2,200 | 31, 16, 4.3 | (13.6, 4.9, 0.71) × 10⁶ | 6.4 × 10⁶ | 13,400 |
| 2,400 | 76, 44, 13.8 | (32, 13.4, 2.8) × 10⁶ | 16.7 × 10⁶ | 33,700 |
| 2,600 | 162, 101, 37 | (68, 31, 8.8) × 10⁶ | 37 × 10⁶ | 73,700 |
| 2,800 | 310, 207, 87 | (126, 65, 22) × 10⁶ | 75 × 10⁶ | 144,000 |
| 3,000 | 543, 387, 182 | (218, 122, 50) × 10⁶ | 137 × 10⁶ | 258,000 |

In the alcohol jet sodium gives about 70% of the light and soot most of the rest. PRP-M22 adds a faint blue-white glow where carbon monoxide burns, 5%. CH and C₂ bands are left out, because they were not detected in the V-2's flame. Hot steam gives no visible light.

| Zone (alcohol) | What shines | Luminance, cd/m² | Start and shutdown |
|---|---|---|---|
| Core of the free jet | Sodium, some soot | 3,300 on average, half that between spots, twice that in the first | Sooty and orange below half pressure |
| Mixing and burning layer | The same, hotter by up to 150 K | Adds up to 1,600 | Fills the whole jet below 10% pressure |
| Impact on the deflector | The same at 2,770 K and 3.0 atm | 14,000 | Fades below about 20% pressure, as the jet no longer reaches the plate at speed |
| White cloud | Nothing. It scatters the light of the others. | 320 at 3 m from the light, 115 at 5 m, 29 at 10 m, 7 at 20 m | Grows with steam, darkens when the flame ends |
| Leftover flame at the lip | Soot at 1,700 K | About 2,200 | After 33.2 s only |

At distance $d$, $E=\sum_iI_i\cos\psi_i\,e^{-3.9d/V}/d^2$ over the parts in view, with $\psi_i$ the angle to the lit surface's normal and $V$ the visibility. All of the jet's light flickers by 12% rms, mostly at 300 to 800 Hz. Only 2% is slower than 25 Hz.

### Afterburning

Each kilogram of mixture has released the heat below. A solver with its own turbulence should take temperature from its enthalpy with the equation in PRP-M21. The means below include the fluctuations of a real mixture. The free jet of alcohol releases 88 MW in all.

| Exhaust share $Y$ | 1.0 | 0.9 | 0.8 | 0.7 | 0.6 | 0.5 | 0.4 | 0.3 | 0.2 | 0.1 |
|---|---|---|---|---|---|---|---|---|---|---|
| Alcohol, released, MJ/kg | 0 | 0.39 | 0.68 | 0.84 | 0.89 | 0.84 | 0.74 | 0.58 | 0.39 | 0.19 |
| Alcohol, mean temperature, K | 2278 | 2396 | 2435 | 2396 | 2377 | 2330 | 2195 | 1938 | 1536 | 999 |
| Alcohol, without afterburning, K | 2291 | 2290 | 2263 | 2206 | 2115 | 1982 | 1801 | 1560 | 1246 | 836 |
| Kerosene, released, MJ/kg | 0 | 0.40 | 0.79 | 1.15 | 1.43 | 1.59 | 1.60 | 1.55 | 1.18 | 0.59 |
| Kerosene, mean temperature, K | 2499 | 2620 | 2701 | 2742 | 2737 | 2677 | 2523 | 2482 | 2159 | 1373 |

| Distance, $x/D_e$ | 3 | 5 | 9 | 13 | 16 | 20 | 25 |
|---|---|---|---|---|---|---|---|
| Alcohol, heat released so far | 16% | 27% | 46% | 62% | 96% | 100% | 100% |
| Kerosene | 9% | 16% | 28% | 39% | 71% | 95% | 100% |

One kilogram of alcohol exhaust can release 1.95 MJ, one of kerosene exhaust 5.92 MJ. At the plate, 9 diameters down, more than half of the alcohol jet's afterburning is still to come. It burns in the bucket unless water puts it out.

### Deflector, water and steam

On a face at angle $\delta$ to the jet, the excess pressure is $\sin^2\delta$ of the value at rest (6.8 atm here) and the normal force is the jet's thrust times $\sin\delta$: 3.9 atm and 72 kN at 45°.

| Water delivered, kg/s | Touching, kg per kg of exhaust | Outflow, K | Speed, m/s | Steam made, kg/s | Volume, m³/s | White until each kg of exhaust has met |
|---|---|---|---|---|---|---|
| 0 | 0 | 2,550 | 838 | 0 | 741 | Never white |
| 57 (White Sands, 1946) | 0.95 | 1,350 | 583 | 43 | 655 | Never white |
| 90 | 1.5 | 978 | 495 | 68 | 585 | Never white |
| 120 | 2.0 | 723 | 436 | 90 | 506 | Never white |
| 150 | 2.5 | 518 | 389 | 113 | 416 | 200 kg of air |
| **180** | **3.0** | **366** | **352** | **132** | **327** | **500 kg of air** |
| 240 | 4.0 | 366 | 295 | 127 | 318 | 400 kg of air |
| 360 | 6.0 | 366 | 222 | 115 | 299 | 400 kg of air |

Water that never touches the jet, 45 kg/s here, leaves as spray and runs off. PRP-M21 gives the cloud's growth, rise and drift.

| Gap, $D_e$ | Spots clear of the plate | Afterburning done | Air drawn in, kg/kg | Free jet, cd | Impact, cd | Plate, atm at 45° |
|---|---|---|---|---|---|---|
| 4 | 2 | 22% | 0.46 | 2,700 | 4,400 | 3.9 |
| 6 | 2 | 32% | 0.73 | 4,300 | 4,400 | 3.9 |
| **9** | **4** | **46%** | **1.17** | **6,900** | **4,400** | **3.9** |
| 12 | 5 | 58% | 1.63 | 9,600 | 4,400 | 3.9 |
| 15 | 6 | 87% | 2.72 | 12,300 | 1,600 | 2.6 |
| 19 | 6 | 100% | 8.0 | 13,200 | 0 | 1.3 |

### Sound

Level at steady burn in each one-third-octave band, dB:

| Band, Hz | A, 60 m, 60° | B, 150 m, 120°, outside | C, 1,000 m, 75° | Bunker, glazed slits | Bunker, open slits |
|---|---|---|---|---|---|
| **Overall** | **135** | **117** | **106** | **68** | **98** |
| 16 | 108 | 85 | 79 | 55 | 66 |
| 20 | 110 | 88 | 82 | 56 | 69 |
| 25 | 113 | 90 | 84 | 56 | 71 |
| 31.5 | 115 | 92 | 86 | 56 | 73 |
| 40 | 117 | 94 | 88 | 56 | 75 |
| 50 | 119 | 96 | 90 | 56 | 77 |
| 63 | 121 | 98 | 92 | 56 | 79 |
| 80 | 122 | 99 | 93 | 55 | 80 |
| 100 | 123 | 101 | 94 | 55 | 82 |
| 125 | 123 | 102 | 95 | 54 | 83 |
| 160 | 124 | 103 | 96 | 53 | 84 |
| 200 | 124 | 104 | 96 | 52 | 85 |
| 250 | 124 | 105 | 96 | 51 | 86 |
| 315 | 124 | 106 | 96 | 50 | 87 |
| 400 | 123 | 106 | 96 | 48 | 87 |
| 500 | 123 | 106 | 95 | 46 | 87 |
| 630 | 122 | 106 | 95 | 44 | 87 |
| 800 | 121 | 106 | 93 | 42 | 87 |
| 1,000 | 120 | 105 | 92 | 39 | 86 |
| 1,250 | 119 | 104 | 90 | 36 | 85 |
| 1,600 | 118 | 103 | 87 | 33 | 84 |
| 2,000 | 117 | 102 | 83 | 30 | 83 |
| 2,500 | 116 | 101 | 80 | 27 | 82 |
| 3,150 | 114 | 99 | 79 | 23 | 80 |
| 4,000 | 113 | 96 | 78 | 19 | 77 |
| 5,000 | 111 | 93 | 77 | 13 | 74 |
| 6,300 | 108 | 89 | 76 | 7 | 70 |
| 8,000 | 105 | 88 | 75 | 4 | 69 |
| 10,000 | 102 | 87 | 74 | 1 | 68 |

A concrete bunker leaves a deep rumble with glazed slits. Open slits let in 30 dB more. Position B lies behind the exhaust, where the roar is 10 dB weaker than in front and higher in pitch.

| Pressure, % of rated | Overall at A, dB | 31.5 Hz | 63 | 125 | 250 | 500 | 1k | 2k | 4k | 8k | Skewness at A |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 | 119 | 111 | 114 | 111 | 111 | 109 | 106 | 103 | 99 | 91 | 4.7 |
| 17 | 124 | 114 | 119 | 116 | 116 | 115 | 112 | 109 | 105 | 97 | 9.1 |
| 27 | 127 | 118 | 121 | 119 | 119 | 117 | 115 | 112 | 107 | 100 | 9.6 |
| 40 | 128 | 116 | 120 | 122 | 122 | 121 | 118 | 115 | 110 | 103 | 9.6 |
| 60 | 131 | 118 | 123 | 125 | 125 | 124 | 121 | 118 | 114 | 107 | 9.6 |
| 80 | 133 | 119 | 124 | 127 | 127 | 126 | 124 | 120 | 116 | 109 | 9.6 |
| 100 | 135 | 120 | 126 | 128 | 129 | 127 | 125 | 122 | 118 | 110 | 9.6 |

These are octave bands. The other places follow the same differences. Skewness is that of the pressure's rate of change: about 3 is continuous crackle. At full thrust it is 9.6 at A, 0.1 at B and 8.5 at C.

Delay is distance over 340.4 m/s: 0.18, 0.44 and 2.94 s. Each moment's sound follows the engine state that long before, so the start and shutdown tables apply shifted by the delay. Below 11% of rated pressure, which is 1.75 times the outside pressure, the throat is no longer sonic and the roar fades by PRP-M23's rule: at A it is 109 dB at 32.8 s, 104 dB at 33.0 s and 100 dB at 33.1 s. The rising flow also pushes the air by 3.8 Pa at A (103 dB, below 5 Hz), and the shutdown pulls by 1.9 Pa.

## 5. What would look different

| Condition | Exit over outside pressure | Cell, $D_e$ | Spots in the gap | Core, K | Light, cd | Thrust, kN | dB at A |
|---|---|---|---|---|---|---|---|
| As worked | 0.77 | 2.55 | 4 | 2,283 | 11,300 | 93.0 | 135 |
| Stand at 1,200 m, 0.865 atm | 0.89 | 2.79 | 3 | 2,235 | 10,000 | 95.5 | 135 |
| 0.5 atm outside: jet bulges, first spot 1.7 m down | 1.53 | 3.88 | 2 | 2,063 | 6,800 | 102 | 135 |
| 80% pressure | 0.62 | 2.22 | 4 | 2,357 | 10,800 | 70.8 | 133 |
| 60% | 0.47 | 1.84 | 5 | 2,452 | 10,300 | 48.6 | 131 |
| 40% | 0.31 | 1.38 | 8 | 2,585 | 13,800 | 26.3 | 128 |
| Mixture 1.1: cooler, dimmer | 0.70 | 2.51 | 4 | 1,884 | 4,900 | 91.8 | 135 |
| Mixture 1.5: hotter, brighter | 0.82 | 2.63 | 4 | 2,471 | 15,600 | 93.6 | 135 |

## 6. Ways this engine can fail on the stand

No failure is drawn by chance during the firing. Each follows from how the unit was built, its history and what the player does. Limits are in [PRP section 7](../02-propulsion.md#7-limits-handed-to-document-10).

| Failure | Cause | Before | At failure |
|---|---|---|---|
| Hard start | Propellant gathers unlit. After 0.08 s at the ignition flow of 5% ([PRP-M7](../02-propulsion.md#prp-m7-start-throttle-and-shutdown)) the chamber holds 0.13 kg, which burns to more than 1.8 times rated pressure. | Late light after the valves open. No other warning. | A bang and a white flash. 0.1 kg gives 146 dB peak at A and 122 dB at C, 1 kg gives 153 and 129 dB. The chamber may split. |
| Chug, a slow pulsing between chamber and feed lines | Injector pressure drop below what the chamber needs: under 83% of rated pressure with a rated drop of 0.25 | Every start and stop passes through it. In mainstage: low manifold pressure. | ±10% in pressure at 230 Hz, falling to 100 Hz near 10% pressure. A tone of up to 134 dB at A. The spots swing in and out by about 6%, too fast to see, and the total light hardly changes. Lines crack over time. |
| Burn-through at the throat | Blocked or lost cooling | None. Boiling holds the wall at 835 K until less than 44% of the coolant is left. Below that a film of vapor cuts the wall off, and it passes 1,100 K in 0.4 s. | Nickel melts after 1.6 s. An orange streak runs down one side of the jet, then a second flame leaves the side of the nozzle and thrust falls. |
| Combustion instability | An injector that feeds the chamber's own tone. With 5 mm orifices 0.1% of engines do so in 30 s, with 3 mm 17%. | Vibration jumps for half a second | A scream near 1,560 Hz. The injector face burns through, the jet turns ragged and bright, then breakup. |
| Pump cavitation, vapor forming at the inlet | Oxygen inlet under 1.44 bar or alcohol inlet under 1.19 bar, from low tank pressure or warm propellant | Inlet pressure falls, pressure and thrust wander | A slower pump needs less margin, so the loss is gentle at first: at 90% of the rated need chamber pressure drops to 94%, at 80% to 88%, at 70% to 81%, at 50% to 65% and at 20% to 33%. The jet shortens and the spots crowd. If the margin is lost altogether, the flame goes out, and the peroxide turbine, with little or no load, passes 1.2 times rated speed within 0.1 to 0.4 s (F03). |
| Propellants run out unevenly | Mixture trim. An error of 1.5% empties one tank 0.45 s before the other in 30 s. | Tank levels drift apart | Oxygen first: the flame cools to about 1,150 K inside and turns into a smoky orange fireball of unburned alcohol. Alcohol first: the flame goes out with its fuel, too soon for the wall to burn through. In both cases the peroxide turbine keeps its gas and loses much of its load. The shaft passes 1.2 times rated speed after 0.22 s without oxygen and after 0.14 s without alcohol (F03), unless a cutoff comes at once. |

The alcohol level sensor stops the engine before the alcohol runs out, as it did on the Viking. Against oxygen that runs out first, load a little more of it than the alcohol can burn, or give its tank a sensor too.

## 7. What a build must reproduce

The design script runs these. A *fit* used the answer to choose an input and is not counted.

| Case | Quantity | Computed | Reference | Error | Allowed | Source | Status |
|---|---|---|---|---|---|---|---|
| FIR-V1 | V-2 engine, sea-level specific impulse, s | 209.4 | 203 | +3.2% | 5% | [3] | Pass |
| FIR-V1 | Viking engine, same, 95% alcohol, s | 218.1 | 189 | +15.4% | 5% | [1], [2] | **Miss** |
| FIR-V1 | Exit diameter from published thrusts, m | 0.480 | 0.473 | +1.4% | 5% | [2] | Fit |
| FIR-V2 | Pressure impulse, 10 ms against 1 ms steps, s | 30.35 | 30.35 | below 0.001% | 0.5% | Analytic | Pass |
| FIR-V2 | Time to 90%, same, s | 1.070 | 1.069 | +0.001 | 0.02 | Analytic | Pass |
| FIR-V3 | Cell length, flow solution against formula, neck to neck; belly to belly, $D_e$ | 2.50; 2.75 | 2.55 | −2.3%; +7.7% | 10% | Analytic | Pass |
| FIR-V3 | First bright spot, same, $D_e$ | 1.10 | 1.00 | **+10.1%** | 10% | Analytic | **Miss** |
| FIR-V3 | From the first bright spot to the second, same, $D_e$ | 2.17 | 2.55 | **−15.0%** | 10% | Analytic | **Miss** |
| FIR-V4 | V-2 stand of 1946, 57 kg/s of water on 130 kg/s of exhaust: outflow against the 1,300 K above which document 02 expects plates to fail, K | 1,910 | above 1,300 | | | [4] | Pass |
| FIR-V5 | Sound power summed over bands and directions, dB | 177.0 | 177.2 | −0.3 | 0.5 | Analytic | Pass |
| FIR-V6 | Heat taken up by water over heat given up | 0.9999 | 1 | −0.01% | 1% | Analytic | Pass |

**The bright spots.** The first lies a tenth of a diameter farther out in the flow solution than in the formula, and the second follows it more closely. That solution has no mixing. In seven runs of a solution in time, with eddies at the edge, the two were 2.4 to 3.0 $D_e$ apart, and five of them came within 7% of the formula. No measured spot was found, so the page keeps the formula's places. One thing is left out. The nozzle's wall still opens by 14° at its end, and gas that fans out with it would have its first two spots farther down, at about 1.5 and 4.3 $D_e$ (rough). [PRP-M21](../02-propulsion.md#prp-m21-the-exhaust-jet) says more.

**The Viking.** The real Viking engine used 15% more propellant for its thrust than this model says. The pump flow of 50 kg/s fits its propellant load (section 2). Its combustion was therefore poorer, about 85% efficient if the rest of the design matches, and not the 97.5% assumed. Build the game's engine with 44.9 kg/s, and don't tune the model to the Viking. For a Viking replica, set the combustion efficiency to 0.85. The V-2 comes within 5% of its quoted 203 s, but the thrust and flow in the same source give only 192 s, which the model would miss by 9%. The game's engine is therefore better than its relatives of the time.

These are targets for the real implementation, and the expected values come from this page. They run in two ways:

- **A headless mission** flies this whole firing: the stand, both tanks, the engine and its valves, with the inputs of section 2 and the loads and tank pressures of the [supplied plan](../../design/articles/05-a-firing.md#54-the-plan). For the light after cutoff, the PLUME packet of each moment goes through the functions of PRP-M22. The rows of FIR-V7 and V8 also hold for the engine alone with rated pressure at its inlets, so whoever builds the engine can try them before the stand is there.
- **A component test** needs no firing. It gives the functions of PRP-M21 to M23 one PLUME packet, with the plate 4.3 m below the nozzle, the deflector, water, bunker and air of section 2 and the positions of section 1, and judges what comes back.

The packets of the component tests:

- **Alcohol:** the worked engine at steady burn, as printed in [PRP, section 5](../02-propulsion.md#5-inputs-and-outputs).
- **Kerosene:** the same engine at the same pressure. Section 4 has its thrust, flow, and exit Mach number, pressure and temperature. The isentropic exponent is 1.181, the gas constant 361 J/(kg K), the soot share 0.004, and the exhaust in moles H₂O 0.34, CO 0.36, CO₂ 0.15, H₂ 0.14 and H 0.01.
- **All valves shut:** no flow and no tail-off.

The row of FIR-V9 for the table along the axis has no formula in PRP-M21. It asks the flow solution from which the drawn jet is made, before mixing, with gas that leaves parallel to the axis.

| Case | Quantity at steady burn unless stated | Expected | Allowed | Venue |
|---|---|---|---|---|
| FIR-V7 | Thrust of the nozzle; flow of oxygen and alcohol, both without the turbine's exhaust | 93.0 kN; 44.9 kg/s | 1% | Headless mission |
| FIR-V7 | Exit pressure; expanded jet speed | 0.767 atm; 2,275 m/s | 5%; 3% | Headless mission |
| FIR-V7 | Throat wall, hot side | 835 K | 10 K | Headless mission |
| FIR-V8 | Command to 90% pressure | 1.07 s | 0.05 s | Headless mission |
| FIR-V8 | Cutoff to half pressure; to 10% | 0.91; 2.04 s | 0.1 s | Headless mission |
| FIR-V8 | Impulse of the thrust after the cutoff command, in seconds of full thrust at sea level | 0.86 s | 10% | Headless mission |
| FIR-V9 | Cell length; first bright spot | 1.22 m; 0.48 m | 10% | Component test |
| FIR-V9 | Bright spots in the gap, each dimmer than the last | 4 | exact | Component test |
| FIR-V9 | Pressure and temperature, as means within $D_e/8$ of the axis, and outline of the jet, to 5 $D_e$ | Table in section 4 | 10% | Component test |
| FIR-V10 | Afterburning heat released at the plate | 46% | 5 points | Component test |
| FIR-V10 | End of afterburning without a deflector | 15.3 $D_e$ | 15% | Component test |
| FIR-V11 | Light of jet and impact: alcohol; kerosene | 11,300 cd; 3.50 million cd | 20% | Component test |
| FIR-V11 | Lux at A; B; C, alcohol | 3.11; 0.489; 0.0093 | 20% | Component test |
| FIR-V11 | Highest light after cutoff, over steady | 8.1 | 20% | Headless mission |
| FIR-V12 | Outflow temperature; speed; steam made | 366 K; 352 m/s; 132 kg/s | 10 K; 10%; 5% | Component test |
| FIR-V13 | Overall level at A; B; C; inside the bunker, glazed | 134.7; 116.7; 106.5; 67.6 dB | 2 dB | Component test |
| FIR-V13 | Each one-third-octave band, 31.5 Hz to 8 kHz, at A, B and C | Table in section 4 | 3 dB | Component test |
| FIR-V14 | Delay at A; at C | 0.176; 2.938 s | 0.02 s | Component test |
| FIR-V14 | Skewness of the pressure rate at A | 9.6 | 30% | Component test |
| FIR-V15 | Light and sound with all valves shut | 0 | exact | Component test |
| FIR-V15 | The same firing at 1× and 10×, every quantity | No difference | exact | Headless mission |

## 8. What is uncertain

- **Brightness.** Soot and sodium are Tuned. Ten times less or more sodium moves the total from about half to 2.6 times. The orange flash rests on one guess, 10⁻⁴ of soot at low pressure. With no extra soot there would be no flash. One lux reading of a real alcohol engine at night would settle both.
- **The slow shutdown** is fitted to one flight of a larger engine, the Redstone's. Another Redstone, cut off on its pad, lost its pressure in 0.7 to 0.8 s. PRP-M7 therefore uses a fast schedule for a cutoff in the first 2 s of thrust, and the flash is then much shorter.
- **The start**, including the 9% overshoot while the starter still pushes, is Tuned. So are the ±10% of chug and the size of the leftover flame.
- **Water contact.** No figure was found for how much of a deluge touches the jet.
- **Sound near the stand.** Directions come from free jets. A deflector and stand change them by several decibels. The levels themselves may be too high: the Atlas, the smallest rocket with measured sound in document 02, was 6 to 10 dB quieter in flight than the model (PRP-V30).
- **Diamonds after the second.** Photographs of the V-2 in flight show eight or nine cells, where the model's core holds 3.5 (PRP-V27). In this layout the deflector ends the jet after four, but a jet with no deflector should show at least five.
- **Inputs from memory** (unconfirmed): the V-2's area ratio of 3.42 in FIR-V1 and FIR-V4, though the 2.83 of PRP-V27 gives the same 209 s, and full moonlight at 0.25 lux. FIR-V4 also assumes that the V-2's exhaust drew in as much air as this engine's.

## 9. Sources

Sources of the models are in [document 02](../02-propulsion.md#11-sources).

1. Wikipedia, [*Viking (rocket)*](https://en.wikipedia.org/wiki/Viking_(rocket)), read 2026.
2. This Day in Aviation, [*3 May 1949*](https://www.thisdayinaviation.com/3-may-1949/). Alcohol and water at 95:5, 20,800 and 24,800 lbf, one turbopump at 10,000 rpm delivering 110 lb/s, a planned run of 65 s.
3. Aircraft Engine Historical Society, [*German V-2*](https://enginehistory.org/Museums/USSRC/USSRC_V-2.shtml). 218 psi, 128 and 158 lb/s, 75% alcohol, 203 s at sea level, about 55,000 lbf.
4. Historic American Engineering Record NM-1B, [*White Sands V-2 launching site*](https://www.loc.gov/pictures/item/nm0140/), data pages, chapters on Launch Complex 33 and the 100,000 pound static test facility.
5. M. W. Rosen, paper on the Viking rockets read at the Sixth History of Astronautics Symposium, Vienna, 1972, [NTRS 19770026125](https://ntrs.nasa.gov/api/citations/19770026125/downloads/19770026125.pdf). It quotes the Naval Research Laboratory report on the first Viking: 7,000 lb of propellant, 30 s static firings ended by an alcohol level sensor, vent valves that froze open, steam from the turbine exhaust at ignition.
