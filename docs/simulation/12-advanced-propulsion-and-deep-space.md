# Advanced propulsion and deep space

This document covers the late game: engines better than anything flown, sails, burns close to the Sun, flight to the heliopause and beyond, and what speed and time do to a ship. Its first duty is to be honest about what exists. **No fusion rocket exists. No reactor of any kind has yet produced more electricity from fusion than it consumed.** Everything built on that is marked **Speculative** here and in the game.

Five results shape the design. The numbers come from the check script.

1. **Watts of jet power per kilogram of power plant is what matters, and it matters less than people expect.** Trip time falls only with its cube root. A plant ten times better shortens a trip by a factor of 2.15.
2. **Waste heat sets the size of a starship, and making its own electricity sets the mass.** The default fusion drive turns 2.5 GW of fusion into 1.4 GW of thrust power. It needs 14,900 m² of radiator panels, and half of its 725 t is equipment that makes and handles electricity.
3. **The heliopause doesn't need fusion.** To 120 au takes Voyager-class speed 34 years, a sail 6 to 18, a nuclear-electric ship about 14, and the default fusion ship 3.3.
4. **No drive we can justify reaches 1% of light speed inside the simulated 1,000 au.** The optimistic setting ends at 0.3%. Relativity then shows up as clock drift and signal shift, not as a flight problem.
5. **Dust decides the shape of the bow.** At 0.003 c a grain of one microgram carries 400 J, as much as a pistol bullet. A solid front plate would have to be up to a decimeter or two thick. A thin sheet flown 10 m ahead of a thin wall does the same job with a tenth of the mass.

## 1. What the player notices, and what we decided

- Burns last for years. The interesting decisions are design, trajectory, spares and when to brake.
- The build menu shows a status label on every part, and for a fusion drive the ratio between the plasma it needs and the best any laboratory has made.
- A bigger share of the ship is radiator with every step up in power.
- A drive that has run is lethal from behind, even when switched off.
- Far out, the ship is alone. A question to Earth from 550 au is answered in more than six days.

| Decision | Choice | Why |
|---|---|---|
| Fusion settings | Three presets. **The game uses Nominal by default.** | Conservative hardware (82 W/kg) is only twice as good as fission-electric, so it would repay nothing. Optimistic (9.7 kW/kg) needs several breakthroughs at once. Because of the cube root, a tenfold error in our guess would change trip times only by about two. |
| How a drive is designed | The player picks fuel, power, field, temperatures and technology. Size, mass, waste heat and neutrons follow. What the plasma can do (gain, confinement) is assumed, and the screen shows it against the best experiment. | The trade-offs are real physics even though the plasma performance is assumed |
| Smallest fusion drive | About 2 GW of fusion power at Nominal, 600 t | Smaller plasmas would have to hold heat better than any experiment has |
| p-B11 fuel | Not offered | It radiates more than twice what it makes, unless ions stay far hotter than electrons |
| Antimatter | Excluded | The world makes nanograms a year at best (M7) |
| Fission-fragment rocket | Offered as one fixed design at 111 MW of jet power | It rests on fission alone and could outrun a Conservative fusion ship, but it exists only on paper |
| Radiators above 1,500 K | Offered, up to 2,000 K, for fusion drives only | They save 2% of the default drive's mass, so they are a refinement and not a breakthrough (M16) |
| Helium-3 from giant planets | Flying plants and nuclear shuttles by default. Scooping gas from orbit is offered, with its poor energy balance shown. | At Uranus a scooping ship with the default drive collects less helium-3 than it is fed (M15) |
| Highest thrust acceleration | The planner holds long burns to 0.01 m/s² | That is the limit for warp above 10× in the [foundations](00-foundations.md#4-time-warp). It costs the default ship nothing beyond Jupiter ([ADV-Q2](#10-questions-for-other-teams)). |
| Pulsed Orion | Modeled, off in the default campaign | The physics is known, but it needs hundreds to thousands of nuclear charges, which treaties forbid in space. A producer decision ([ADV-Q1](#10-questions-for-other-teams)). |
| Daedalus-class ships at 0.05 to 0.12 c | Scenario vehicles with fixed published numbers, never buildable | Our parts list needs about 1,000 times its published mass |
| Braking with a magnetic sail | Left out | It takes thousands of au to work |

### Status of each technology

| Technology | Status | Evidence |
|---|---|---|
| Ion and Hall thrusters, solar sails | **Flown** | Dawn, IKAROS, LightSail 2, ACS3 |
| Fission-electric, tens of kilowatts | **Ground-tested** in part | A 1 kW class space reactor (KRUSTY) and large Hall thrusters have run separately. Space Reactor-1 Freedom, 20 kW electric, passed a major design review in October 2026 and is planned to launch in late 2028 [12] |
| Fission-electric, megawatts | **Studied** | Parts tested separately |
| Rocket burn a few radii from the Sun | **Studied** | Parker Solar Probe has flown at 9.86 solar radii without a burn [24] |
| Sail unfurled at 0.1 au | **Studied** | Films tested in part |
| Gas-core reactor rockets | **Studied** | Critical experiments and flow tests in the 1960s and 1970s, no engine (unconfirmed) |
| Pulsed Orion | **Studied** | A one-meter model flew on chemical explosives in 1959 (unconfirmed) |
| Fission-fragment rocket | **Studied**, on paper only | NASA concept study [11] |
| Laser-pushed sail | **Studied** | Laboratory-scale physics only |
| Fusion rocket with net thrust power | **Speculative** | Nobody has shown net power on the ground |
| Magnetic sail braking | **Speculative** | Never tested |
| Antimatter propulsion | **Speculative**, excluded | A few particles have been trapped and, in 2026, 92 of them were trucked across a site [21] |
| Radiators from 1,500 to 2,000 K | **Speculative** | A carbon heat-pipe panel of 1.45 kg/m² has run near 700 K [19] |
| Scooping gas from orbit at a giant planet | **Speculative** | Paper studies of flying plants [20] |
| Magnetic shield for a crew | **Speculative** | See [document 08](08-space-weather-and-radiation.md) |

### Where fusion stands in December 2026

| Result | Value | Meaning |
|---|---|---|
| National Ignition Facility, 7 April 2025 | 8.6 MJ out of a target for 2.08 MJ of laser light, gain 4.13 [1] | The highest gain ever. The laser drew far more than 100 MJ from the wall (unconfirmed), so the plant's gain was a few percent. |
| JET, D-T pulse of late 2023 | 69 MJ [3] from about 0.2 mg of fuel (unconfirmed) | The most fusion energy from one magnetic pulse. Power out was about a third of the heating (unconfirmed). |
| JET, 1997 | 16 MW, 0.7 of the heating power (unconfirmed) | Still the highest gain of any tokamak [2] |
| JT-60U, 1996 | $n\tau T$ of 1.5 × 10²¹ keV s/m³, and separately an ion temperature of 45 keV [4] | The best product of density, holding time and temperature |
| Wendelstein 7-X, 2025 | Record triple product for long pulses, held 43 s [5] | Best long pulse |
| WEST, 2025 | Over 1,000 s of plasma [3] | Among the longest hot tokamak plasmas |
| Helion Polaris, February 2026 | 150 million °C, first privately built machine with measurable D-T fusion [6] | No net electricity claimed |
| SPARC | About 75% complete in April 2026, aiming at gain above 1 [8] | Not yet run |
| ITER | First plasma about 2034, D-T about 2039 (unconfirmed) | Not yet run |
| Fusion rocket prototypes | "First plasma" in an exhaust test, March 2026 [7] | A plasma source, with no fusion reported |

A fusion ship burning D-He3 needs an $n\tau T$ of 4.8 × 10²² at Nominal, 32 times the record, and must hold it for years.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error left |
|---|---|---|---|
| Power-limited flight, design tool | F0 | Established | Ignores the Sun: −5 to +9% on trip time beyond 100 au |
| Real trajectories | Document 01 integrates them | Established | None added |
| Fusion reaction rates, X-ray and neutron shares | F1 | Established | About 5%; Discovery II's X-ray power within 4% |
| Fusion drive size, mass and heat | F1, solved once per design | **Speculative** | Unknown. Presets span a factor of 120 in specific power. |
| Pulsed fusion drive | F1, solved once per design | **Speculative** | The one published design we compared is 1.8 times lighter than Optimistic for its power, and 10 times lighter than Nominal |
| Drive start, run and stop | F1 | **Speculative** | Plasma instabilities appear only as faults |
| Plasma, neutron and field transport | F3 | | Tables could replace the shield and nozzle numbers later |
| Sails | F2 | Established | Thrust 26% high against IKAROS with a plain-film sail |
| Laser push | F1 | Studied | Beam jitter in one factor |
| Dust and gas at speed | F1 | Extrapolated beyond 20 km/s, **Speculative** | A factor of 2 in crater depth |
| Relativistic motion and clocks | F2 | Established | Below 10⁻⁹ of the speed |
| Skimming, hot radiators, magnetic shield | F1 | **Speculative** | Energy balances good to 20%, masses unknown |

F2 plasma dynamics was rejected because it would give the player nothing to decide: a real controller hides it, and the numbers would be invented.

## 3. Models

Symbols used throughout: $P_j$ jet power (W), $w$ exhaust speed (m/s), $F$ thrust (N), $\dot m$ mass flow (kg/s), $\alpha$ jet specific power (W/kg, jet power over the mass of the whole propulsion plant without propellant), $c$, $e$, $\sigma$ and $g_0$ from the [shared constants](reference/constants.md). Proton mass $m_p$ is 1.6726 × 10⁻²⁷ kg and $\mu_0$ is 1.2566 × 10⁻⁶ H/m.

### ADV-M1 Power-limited flight

*F0, Established. A design aid and planner; no state.*

$$P_j=\tfrac12\dot m w^2=\tfrac12Fw,\qquad F=\frac{2P_j}{w},\qquad v_c=\sqrt{2\alpha\tau}$$

At fixed power, doubling the exhaust speed halves the thrust. $v_c$ is the characteristic speed for a burn lasting $\tau$ seconds. The fraction of the starting mass left for payload, structure and tanks after a velocity change $\Delta v$ is

$$\lambda=e^{-\Delta v/w}-\left(1-e^{-\Delta v/w}\right)\left(k_t+\frac{w^2}{v_c^2}\right)$$

with $k_t$ the tank mass per propellant mass. Too slow an exhaust wastes propellant, too fast an exhaust needs too much power plant. The planner finds the best $w$ with 80 golden-section steps between $0.05v_c$ and $3v_c$.

| $\Delta v/v_c$ | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 |
|---|---|---|---|---|---|---|---|---|
| Best $w/v_c$, no tanks | 0.950 | 0.898 | 0.845 | 0.790 | 0.731 | 0.668 | 0.597 | 0.510 |
| Payload fraction $\lambda$ | 0.81 | 0.64 | 0.49 | 0.36 | 0.24 | 0.14 | 0.06 | 0.00 |

Nothing is left above $\Delta v=0.805v_c$. **Worked example:** 1,900 W/kg burning for 2 years has $v_c$ = 490 km/s. For 196 km/s the best exhaust speed is 387 km/s (39,000 s of specific impulse), a tenth of what fusion products leave with. Fusion ships therefore dilute their exhaust with hydrogen.

**Trip time.** If the exhaust speed can vary freely during the burn, a trip of distance $D$ (m) through empty space takes at best

$$T=\left[\frac{k\,D^2}{2\alpha\,(1-\sqrt\lambda)^2}\right]^{1/3},\qquad k=3\ \text{for a flyby},\ 12\ \text{to stop at the far end}$$

with thrust falling linearly to zero at arrival for the flyby. This is where the cube root comes from. A single fixed exhaust speed with the best burn and coast takes 9% longer at $\lambda$ = 0.25, and then the split doesn't depend on distance or power: 47% propellant, 28% power plant, power on for 60% of the trip.

The planner's trip solver uses one exhaust speed. For a mass ratio $R$ let $m_p=1-1/R$ be the propellant share and $m_s=1-\lambda-m_p(1+k_t)$ the power plant's. Then the burn lasts $t_b$, covers $D_b$, and the trip takes $T$:

$$t_b=\frac{m_p(w^2+w_i^2)}{2\alpha m_s},\qquad D_b=wt_b\left[1-\frac{\ln R}{R-1}\right],\qquad T=t_b+\frac{D-D_b}{w\ln R}$$

$w_i$ is the ionization loss of M5 for fusion and fission-fragment drives, and zero for electric thrusters, whose efficiency already contains it. Try 160 values of $R$ from 1.05 to $1/(\lambda+0.02)$, and for each find the best $w$ by golden section between 5% and 100% of the speed at which $D_b=D$. The loss lengthens a Conservative ship's trip to 120 au by 8% and hardly touches the others. The chosen burn is then flown by document 01's integrator.

### Why radiators set the size

Panels follow THP-M6 in [document 06](06-thermal-and-power.md), radiating from both faces with emissivity 0.85 and fin efficiency 0.9.

| Panel | Heat per panel area | Panels for 1 GW of waste heat | Status |
|---|---|---|---|
| 500 K, 7 kg/m² | 5.4 kW/m² | 184,000 m², 1,290 t | Ground-tested |
| 800 K, 5 kg/m² | 35.5 | 28,100 m², 141 t | Studied |
| 1,000 K, 5 kg/m² | 86.8 | 11,500 m², 58 t | Studied |
| 1,300 K, 12 kg/m² | 248 | 4,040 m², 48 t | Studied |
| 1,800 K, 6 kg/m² | 911 | 1,100 m², 7 t | **Speculative** |

Heat at reactor temperature is cheap to reject. Heat from turbines, power electronics and coolers is not, because it leaves cold. A Daedalus-class engine with 40 TW of jet power that wasted only 1% of it would need 4.6 km² of panels at 1,000 K. That is why such ships look plausible only if almost nothing touches the structure.

### Megawatt fission-electric ships

*Studied.* These need no new model. The reactor, converters and radiators are THP-M16 and M6, and the thrusters are PRP-M20. Document 06's 1 MW plant comes to 79 W/kg. With thrusters at 65% efficiency, and 20% of the mass going to thrusters and power processing (Tuned), $\alpha$ is 41 W/kg of jet power. Life is the hard part: the best trip to 120 au runs the thrusters for 7.5 years, or 66,000 hours, longer than any thruster test to date (unconfirmed). NASA's Space Reactor-1 Freedom, with a 20 kW gas-turbine plant and a 12 kW Hall thruster [12], would be the first flight of the idea, at one fiftieth of this power. It uses the same models.

### ADV-M2 Fusion reactions

*F1, Established. No state; 60 operations for each call.*

| Reaction | Energy, MeV | In charged particles | In neutrons | J per kg burned |
|---|---|---|---|---|
| D + T → He4 + n | 17.59 | 3.54 | 14.05 | 3.37 × 10¹⁴ |
| D + D → T + p (half) | 4.03 | 4.03 | 0 | 9.66 × 10¹³ |
| D + D → He3 + n (half) | 3.27 | 0.82 | 2.45 | 7.83 × 10¹³ |
| D + He3 → He4 + p | 18.35 | 18.35 | 0, but D-D side reactions make some | 3.52 × 10¹⁴ |
| p + B11 → 3 He4 | 8.68 | 8.68 | 0 | 6.97 × 10¹³ |

**Reactivity** $\langle\sigma v\rangle$ in cm³/s at ion temperature $T$ in keV, in the form of Bosch and Hale [9] (Nevins and Swain for p-B11):

$$\theta=\frac{T}{1-\dfrac{T(C_2+T(C_4+TC_6))}{1+T(C_3+T(C_5+TC_7))}},\qquad \xi=\left(\frac{B_G^2}{4\theta}\right)^{1/3},\qquad \langle\sigma v\rangle=C_1\,\theta\,\sqrt{\frac{\xi}{m_rc^2T^3}}\;e^{-3\xi}$$

| | D-T | D-He3 | D-D → T + p | D-D → He3 + n | p-B11 |
|---|---|---|---|---|---|
| $B_G$, √keV | 34.3827 | 68.7508 | 31.3970 | 31.3970 | 150.296 |
| $m_rc^2$, keV | 1,124,656 | 1,124,572 | 937,814 | 937,814 | 859,526 |
| $C_1$ | 1.17302 × 10⁻⁹ | 5.51036 × 10⁻¹⁰ | 5.65718 × 10⁻¹² | 5.43360 × 10⁻¹² | 4.4467 × 10⁻⁸ |
| $C_2$ | 1.51361 × 10⁻² | 6.41918 × 10⁻³ | 3.41267 × 10⁻³ | 5.85778 × 10⁻³ | −5.9357 × 10⁻² |
| $C_3$ | 7.51886 × 10⁻² | −2.02896 × 10⁻³ | 1.99167 × 10⁻³ | 7.68222 × 10⁻³ | 2.0165 × 10⁻¹ |
| $C_4$ | 4.60643 × 10⁻³ | −1.91080 × 10⁻⁵ | 0 | 0 | 1.0404 × 10⁻³ |
| $C_5$ | 1.35000 × 10⁻² | 1.35776 × 10⁻⁴ | 1.05060 × 10⁻⁵ | −2.96400 × 10⁻⁶ | 2.7621 × 10⁻³ |
| $C_6$ | −1.06750 × 10⁻⁴ | 0 | 0 | 0 | −9.1653 × 10⁻⁶ |
| $C_7$ | 1.36600 × 10⁻⁵ | 0 | 0 | 0 | 9.8305 × 10⁻⁷ |
| Valid, keV | 0.2 to 100 | 0.5 to 190 | 0.2 to 100 | 0.2 to 100 | 50 to 500 |

The first four columns agree with a reprint of the published table to its three digits [9]. The p-B11 column could not be checked (unconfirmed). For p-B11 add $5.41\times10^{-15}T^{-1.5}e^{-148/T}$. The design screen clamps temperature to the valid range.

| T, keV | D-T | D-He3 | D-D both branches | p-B11 |
|---|---|---|---|---|
| 10 | 1.14 × 10⁻¹⁶ | 2.13 × 10⁻¹⁹ | 1.18 × 10⁻¹⁸ | 2.6 × 10⁻²² |
| 20 | 4.33 × 10⁻¹⁶ | 3.48 × 10⁻¹⁸ | 5.00 × 10⁻¹⁸ | 6.6 × 10⁻²⁰ |
| 50 | 8.65 × 10⁻¹⁶ | 5.55 × 10⁻¹⁷ | 2.12 × 10⁻¹⁷ | 5.5 × 10⁻¹⁸ |
| 100 | 8.45 × 10⁻¹⁶ | 1.72 × 10⁻¹⁶ | 4.93 × 10⁻¹⁷ | 6.3 × 10⁻¹⁷ |

**Power density.** With $n_i$ fuel ions per m³ and $r$ ions of the second fuel for each of the first ($x_1=1/(1+r)$, $x_2=r/(1+r)$), D-He3 fuses at $x_1x_2n_i^2\langle\sigma v\rangle$, and D-D side reactions add $\tfrac12x_1^2n_i^2\langle\sigma v\rangle$ in each branch. A fraction $b_T$ = 0.5 (Tuned) of the tritium bred by D-D burns at once with 3.54 MeV charged and 14.05 MeV in a neutron. In a D-D plasma the same fraction of the bred He3 burns too, and $x_1$ = 1. Call the charged and neutron power per $n_i^2$, converted to J m³/s, $E_c$ and $E_n$, their sum $E$, and $f_n=E_n/E$.

**X-ray loss** (bremsstrahlung) per $n_i^2$, with $\nu=n_e/n_i$ electrons per ion, $Z=\sum n_kZ_k^2/n_e$ and $x=T/511$:

$$b=5.34\times10^{-37}\,\nu^2\sqrt T\left[Z\,(1+0.7936x+1.874x^2)+\tfrac{3}{\sqrt2}x\right]\ \text{W m}^3$$

| Fuel, equal ion and electron temperature | Lowest $n_e\tau T$ to ignite, keV s/m³ | At, keV | Neutron share | X-ray share |
|---|---|---|---|---|
| D-T, 1:1 | 2.9 × 10²¹ | 14 | 0.80 | 0.01 at 20 keV |
| D-He3, 1:1 | 7.5 × 10²² | 69 | 0.035 | 0.26 at 70 keV |
| D-He3, two D per He3 | 6.3 × 10²² | 66 | 0.066 | 0.20 at 70 keV |
| D-D, all daughters burned | 5.8 × 10²² | 31 | 0.36 | 0.23 at 50 keV |
| p-B11 | impossible | | 0 | 2.3 at best |

This is the honest catch in "aneutronic" fuel. D-T puts four fifths of its energy into neutrons that no nozzle can steer. D-He3 makes few neutrons but loses a quarter of its power as X-rays, which end up as heat in the wall. The p-B11 result uses an older reaction rate. A 2026 reassessment [10] finds that fusion power passes X-ray loss for ions between about 170 and 380 keV if the electrons stay cooler. It claims a possible positive balance, not ignition, and that isn't enough to fly.

### ADV-M3 Steady fusion drive

*F1, **Speculative**. No state in the design step; run states are in M6. The design is solved once when the player changes it, about 3,000 operations.* A long, straight plasma sits inside a superconducting coil. One end opens into a magnetic nozzle. Around the plasma come a first wall, a neutron shield and the coil. This is the drive the player designs with.

**Player inputs:** fuel, fusion power $P_f$ (W), ion temperature $T$ (default 70 keV for D-He3, 20 for D-T, 50 for D-D), exhaust speed (M5), design life (default 5 years at full power) and a preset. Any preset value can be overridden in a sandbox campaign.

| Preset value (all Tuned) | Symbol | Conservative | **Nominal, default** | Optimistic |
|---|---|---|---|---|
| Plasma gain: fusion power over heating power absorbed | $Q$ | 20 | 40 | 75 |
| Peak-profile factor on fusion power | $k_p$ | 1.0 | 1.5 | 3.2 |
| Plasma pressure over magnetic pressure, limit | $\beta_m$ | 0.3 | 0.5 | 0.8 |
| Highest field, T | $B_m$ | 8 | 12 | 15 |
| Wall heat limit, MW/m² | $q_w$ | 1 | 5 | 5 |
| Neutron wall load limit, MW/m² | $q_n$ | 2.5 | 5 | 10 |
| Wall damage limit, displacements per atom | $D_w$ | 20 | 50 | 100 |
| Share of plasma power that hits structure | $\kappa$ | 0.05 | 0.03 | 0.02 |
| Fuel burned over fuel fed | $f_b$ | 0.05 | 0.10 | 0.20 |
| Heating system efficiency | $\eta_d$ | 0.4 | 0.5 | 0.6 |
| Plasma-to-electricity efficiency | $\eta_{dc}$ | 0.5 | 0.7 | 0.8 |
| Nozzle efficiency | $\eta_N$ | 0.7 | 0.8 | 0.8 |
| Turbine inlet, K, and share of ideal efficiency | $T_{hot}$, $f_C$ | 1,150, 0.55 | 1,500, 0.55 | 2,000, 0.60 |
| Cold radiator, K and kg/m² | $T_l$, $\sigma_l$ | 500, 7 | 800, 5 | 1,000, 5 |
| Hot radiator, K and kg/m² | $T_h$, $\sigma_h$ | 1,000, 5 | 1,300, 12 | 1,800, 6 |
| Power conversion, kg/kW | $k_c$ | 8 | 2 | 1 |
| Heating system, kg/kW | $k_d$ | 2 | 0.5 | 0.25 |
| Coil energy per mass, kJ/kg | $e_B$ | 12 | 50 | 100 |
| Structure as a share of the rest | $k_s$ | 0.20 | 0.15 | 0.15 |

Fixed values: length over plasma radius $\Lambda$ = 16, stray-field factor $K_F$ = 1.3, 1% of the radio waves from circling electrons escape, coil at 20 K with 1 W/m² of heat leak, and a coil that survives 3 × 10²² neutrons per m² (all Tuned). $\varepsilon$ is the fusion energy per kilogram burned, from M2 (3.34 × 10¹⁴ J/kg for D-He3 at 70 keV).

**Step 1, size.** Start with plasma radius $a$ = 0.1 m and $B=B_m$. Repeat 12 times, with $T$ in joules in the pressure and in keV elsewhere:

$$p_f=\frac{P_f}{\pi\Lambda a^3},\quad n_i=\sqrt{\frac{p_f}{k_pE}},\quad p=n_i(1+\nu)T,\quad f_x=\frac{b}{k_pE}+\frac{0.04\,\sigma_Tc}{p_f}\frac{B^2}{2\mu_0}\frac{T}{511}\left(1+\frac{T}{204}\right)\nu n_i$$

$$P_d=P_f/Q,\qquad P_p=P_f(1-f_n-f_x)+P_d$$

$$a=\max\left[\sqrt{\frac{f_xP_f+\kappa P_p}{2\pi\Lambda q_w}},\ \sqrt{\frac{f_nP_f}{2\pi\Lambda q_n}},\ a\left(\frac{2\mu_0p}{\beta_mB_m^2}\right)^{2/3}\right]$$

Then recompute $p$ for the new $a$ and set $B=\min(B_m,\sqrt{2\mu_0p/\beta_m})$. $\sigma_T$ = 6.652 × 10⁻²⁹ m² is the Thomson cross-section. $f_x$ is the share of fusion power lost as X-rays and radio waves, $P_d$ the heating power and $P_p$ the power in charged plasma. The length is $L=\Lambda a$ and the wall area $A=2\pi aL$.

**Step 2, shield.** Neutron power is $P_n=f_nP_f$ and the mean neutron energy $E_n$ comes from M2. The shield must cut neutrons by $d$ factors of ten:

$$d=\max\left[0,\ \log_{10}\frac{P_nt_{life}}{A\,E_n\,3\times10^{22}},\ \log_{10}\frac{P_nC}{0.005P_f}\right],\qquad C=\frac{T_l/20-1}{0.10}$$

$C$ is the power a cooler needs per watt taken out at 20 K. Each factor of ten costs $X=100+50(E_n-2.45)/11.6$ kg/m², with $E_n$ in MeV and at least 2.45. The gap between plasma and coil is $g=dX/1500+0.15$ m and the shield mass $m_s=1.2\,dX\,2\pi(a+g/2)L$. Fuels without neutrons need $d$ = 0.

**Step 3, power and heat.** The drive makes its own electricity, first from wall heat with turbines and then from the plasma itself:

$$P_{cry}=C\left[P_n10^{-d}+2\pi(a+g)L\right],\quad P_e=\frac{1.05P_d}{\eta_d}+P_{cry},\quad \eta_t=f_C\left(1-\frac{T_l}{T_{hot}}\right)$$

$$H=1.1P_n+f_xP_f+\kappa P_p,\quad H_t=\min(H,P_e/\eta_t),\quad P_g=(P_e-\eta_tH_t)/\eta_{dc}$$

$$P_j=\eta_N\left[P_p(1-\kappa)-P_g\right],\quad H_h=H-H_t,\quad H_c=H_t(1-\eta_t)+(P_e-P_d)+P_g(1-\eta_{dc})$$

$H_h$ leaves through the hot radiator and $H_c$ through the cold one. The factor 1.1 is extra heat made when neutrons are captured.

**Step 4, mass.** Coil energy is $E_B=K_F\frac{B^2}{2\mu_0}\pi(a+g)^2L$. The masses are $E_B/e_B$ for the coil, $m_s$, radiators at $\sigma/q(T)$ with $q=1.53\,\sigma T^4$ from both faces, $k_cP_e$ and $k_dP_e$. Their sum times $1+k_s$ is the drive mass $m$, and $\alpha=P_j/m$. The fastest exhaust is $w_{max}=\sqrt{2P_jf_b\varepsilon/P_f}$, with no hydrogen added.

**Step 5, what it asks of the plasma.** The heat in the plasma must last $\tau_E=1.5p\,\pi a^2L/[P_f(1-f_n-f_x)+P_d]$ seconds. The design screen shows $n_e\tau_ET$ beside the JT-60U record, and $\tau_E$ in *Bohm times*, $16Ba^2/T$ with $T$ in eV, which is how fast a badly confined plasma leaks. A design above 400 Bohm times (1,000 at Optimistic) is refused with the reason (Tuned; JT-60U's best shot was near 390, from remembered values, unconfirmed). This rule sets the smallest drive.

| 2.5 GW of D-He3 fusion | Conservative | **Nominal** | Optimistic |
|---|---|---|---|
| Jet power, MW | 850 | 1,395 | 1,702 |
| Plasma radius and length, m | 3.6 × 58 | 1.2 × 19 | 0.8 × 13 |
| Field, T | 5.1 | 8.2 | 7.3 |
| Electric power, MW | 341 | 142 | 64 |
| Waste heat, MW, and panels, m² | 1,294, 183,000 | 765, 14,900 | 381, 2,300 |
| Coil, shield, radiators, t | 3,316, 621, 1,273 | 110, 83, 82 | 17, 44, 12 |
| Conversion and heating system, t | 3,410 | 354 | 80 |
| Total with structure, t | 10,300 | 725 | 175 |
| **Jet specific power, W/kg** | **82** | **1,925** | **9,711** |
| Fastest exhaust, km/s | 3,370 | 6,100 | 9,540 |
| $n_e\tau_ET$, keV s/m³ | 1.0 × 10²³ | 4.8 × 10²² | 1.9 × 10²² |
| First-wall life, years at full power | 13 | 3.6 | 3.1 |
| Smallest drive: fusion power, mass | 4.4 GW, 18,900 t | 2.1 GW, 611 t | 0.33 GW, 27 t |
| Same power with D-T, W/kg | 57 | 395 | 1,081 |
| Same power with D-D, W/kg | 32 | 908 | 4,673 |

D-He3 is the default fuel. D-T is the easiest to burn, but its neutrons carry off the power and set the size of the wall. D-D needs no rare isotope and pays with a wall that lasts under six months at Nominal.

**What is worth improving.** For the Nominal drive, halving the mass of electrical equipment gives 2,680 W/kg. Doubling the plasma gain gives 2,670, and halving it 1,210. A cold loop at 1,000 K gives 2,030, and hotter main radiators almost nothing (M16).

**Throttle.** At a fraction $x$ of rated fusion power, driver, coolers and $P_e$ stay constant and the plasma power is $xP_f(1-f_n-f_x)+P_d$. The Nominal drive gives 1,126 MW of jet at $x$ = 0.8 and 682 at 0.5. Below 0.5 it goes out.

**Out of range.** $P_f$ is limited to 0.1 to 20 GW. A design with $P_j\le0$ is refused as "needs more electricity than it can make". p-B11 always ends there.

### ADV-M4 Pulsed fusion drive

*F1, **Speculative**. No state in the design step, about 200 operations.* Lasers, beams or currents crush a small target many times a second, and a magnetic nozzle catches the expanding plasma. Preset values not listed here are those of M3.

| Preset value (Tuned unless noted) | Symbol | Conservative | Nominal | Optimistic |
|---|---|---|---|---|
| Target gain with D-T | $G$ | 50 | 100 | 200 |
| Share of the sphere filled by structure | $\Omega$ | 0.15 | 0.05 | 0.02 |
| Share of energy in X-rays | $f_x$ | 0.20 | 0.15 | 0.10 |
| Neutron energy kept by the target | $r_n$ | 0.10 | 0.20 | 0.30 |
| Nozzle efficiency | $\eta_N$ | 0.32, VISTA's figure [14] | 0.42, an earlier design quoted there [14] | 0.65 |
| Energy store, kJ/kg | $e_c$ | 1 | 5 | 30 |

Gain falls to a quarter for D-D and D-He3. With driver energy $E_d$ per pulse at $N$ pulses a second, $P_d=NE_d$ and $P_f=GP_d$. M2's neutron share, taken with $b_T$ = 1, is multiplied by $1-r_n$. Structure takes $H=\Omega(P_n+f_xP_f)+\kappa P_p$ and $P_e=1.05P_d/\eta_d$. The other power equations are those of M3. The coil stores five times the plasma energy of one pulse, $E_B=5P_p/N$, at radius $R_c=[3E_B\mu_0/(2\pi B_m^2)]^{1/3}$. Its shield covers $4\pi\Omega R_c^2$, with $d$ set by the neutron limit alone. The energy store weighs $E_d/(\eta_de_c)$.

With a 10 MJ driver and 2.5 GW of fusion, Nominal gives 1,044 W/kg with D-T and 1,106 with D-He3, Conservative 29 and 43, and Optimistic 7,190 and 8,480. The steady drive is better at Nominal, so it is the default and the pulsed one an alternative that asks for less confinement and more pulses: a 550 au trip needs over a billion targets at 10 per second. A drive that can't power its own driver is refused.

### ADV-M5 Trading thrust for exhaust speed

*F1. The energy balance is Established, the nozzle **Speculative**. No state; 10 operations per step.* Fusion ash leaves far too fast for the best trip (M1), so the player mixes hydrogen into the exhaust. Each hydrogen atom costs about 30 eV to split, ionize and lose as light (Tuned), equal to a speed $w_i$ = 76.1 km/s. With $P_j$ from M3 or M4 and a chosen $w$:

$$\dot m=\frac{2P_j}{w^2+w_i^2},\qquad F=\dot m\,w,\qquad P_{jet}=P_j\frac{w^2}{w^2+w_i^2}$$

| Exhaust speed, km/s | 50 | 76 | 100 | 200 | 350 | 1,000 | 3,000 |
|---|---|---|---|---|---|---|---|
| Specific impulse, s | 5,100 | 7,760 | 10,200 | 20,400 | 35,700 | 102,000 | 306,000 |
| Thrust per GW, kN | 12.1 | 13.1 | 12.7 | 8.7 | 5.5 | 2.0 | 0.7 |

Thrust peaks at 76 km/s. Diluting further loses both thrust and economy, so the setting runs from 50 km/s to $w_{max}$. A change takes 10 s (Tuned). The fuel feed $P_f/(\varepsilon f_b)$ is part of $\dot m$. **The best fusion drive in this document therefore gives about 13 kN per gigawatt and can never lift off a planet.**

**Worked ship.** One Nominal 2.5 GW drive of 725 t, sent past 120 au with a quarter of the starting mass as payload, tanks and structure: 2,455 t at the start, of which 1,117 t is hydrogen. It exhausts at 406 km/s with 6.6 kN of thrust, burns for 2.2 years, coasts, and arrives after 3.5. It is fed 3.1 t of helium-3, about three times what [document 11](11-off-world-industry.md) gets from stripping 23 km² of the Moon to a depth of 3 m.

### ADV-M6 Starting, running, stopping, and what the drive does to its surroundings

*F1, **Speculative**. State: 10 values (mode, sequence clock, plasma energy, coil energy, coil temperature, wall damage, driver store, three activation groups). 60 operations per step. Longest step 1 s; mode changes are events.*

1. **Charge** the coil with $E_B$ (5.5 GJ at Nominal) from an auxiliary reactor. One megawatt takes 1.5 hours.
2. **Heat** the plasma with $6W$, where $W=1.5p\,\pi a^2L$ is its heat content (1.75 GJ at Nominal). That is 10.5 GJ, or a tenth with a tritium starter charge, delivered from a store of 20 kJ/kg in 10 s. The store weighs 525 t without tritium and 53 t with it. Tritium halves every 12.3 years, so 57% is left after 10 years and 18% after 30.
3. **Run.** Heat flows go to THP nodes, thrust to FORCE. Wall damage grows by $7\times10^{-25}$ displacements per atom for each neutron per m² (Tuned, about 10 per MW-year/m² for D-T).
4. **Stop** on command, or on loss of fuel, coolant, field or electricity. Thrust falls as $e^{-t/\tau_E}$, within about 3 s. The plasma's heat reaches the wall.

**Neutrons.** The bare source emits $P_n/E_n$ neutrons per second, with a dose of 4.5 × 10⁻¹⁴ Sv for each per m² (unconfirmed). One gigawatt of D-He3 fusion gives 13 Sv/s at 100 m, a fatal dose in under a second. Bringing that to 1 mSv a day takes 9.1 factors of ten, at $X$ kg/m² each over the shadow cone of THP-M16. For the crew side we pass $P_n$, $E_n$ and layers to [document 08](08-space-weather-and-radiation.md).

**After shutdown** the structure stays radioactive. With $S$ neutrons a second for a time $t_r$, gamma power after a wait $t_w$ is $\sum_kS\,y_k(1-2^{-t_r/h_k})2^{-t_w/h_k}g_k$, with half-life $h$, yield $y$ and energy $g$ of (2.58 h, 0.03, 1.7 MeV), (100 d, 0.05, 0.9) and (5.27 y, 0.002, 2.5). These yields for steel are Tuned. One gigawatt of D-He3 for a year leaves 5.5 Gy/h at 100 m after a day, 0.5 after a year and 0.02 after ten. D-T leaves ten times as much.

**Exhaust.** Within a cone of 20° half-angle the stream carries more than one solar constant out to $\sqrt{P_{jet}/\pi S_0}/\tan20^\circ$: 1.3 km for 1 GW. Nothing may be parked there. PLUME gets the thrust, speed, cone and gas class.

### ADV-M7 Advanced fission and antimatter

*F0, by status. Fixed performance, using document 02's rocket model.*

| Engine | Status | Exhaust speed, s of specific impulse | Thrust or specific power | In the game |
|---|---|---|---|---|
| Solid-core nuclear thermal | Ground-tested | see [document 02](02-propulsion.md), PRP-M19 | | Yes |
| Closed gas core, fuel held in quartz | Studied | 1,870 (unconfirmed) | thrust like a solid core | Yes, late |
| Open gas core, uranium leaks with the exhaust | Studied | 1,800 or 2,500 in mining studies [20], up to 4,400 (unconfirmed) | 100 kN class (unconfirmed) | Yes, space only |
| Pulsed Orion | Studied | 2,500 (unconfirmed) | 3.5 MN mean, a 128 kg charge every 0.9 s; 0.7 g mean on a 500 t ship, 1.1 g peak after the shock absorbers | Off by default |
| Fission fragments | Studied, on paper | 527,000 | 43 N from a 1 GW reactor, 113 t [11]: 111 MW of jet, 980 W/kg | Yes, late |

A mass ratio of 4 gives 25 km/s with the closed gas core, 34 with Orion and 60 with a 4,400 s open core. The fission-fragment engine takes hydrogen dilution by M5 (**Speculative**; a later study added gas and quoted 32,000 s [25]). Its reactor needs a fuel dust that nobody has run critical, and 6,000 m² of radiator [11]. No scaling is offered, because we have one design point.

**Antimatter is excluded.** CERN is the only place that makes and stores antiprotons, and 92 of them in a truck was news [21]. One gram annihilating with one gram of matter releases 1.8 × 10¹⁴ J, as much as 540 g of D-He3, and accelerators return about a billionth of the energy put in (unconfirmed). At one nanogram a year the gram takes a billion years. No campaign decision can change that, so the game has nothing to offer the player.

### ADV-M8 Sails

*Solar sails: F2, Established, Flown at 32 to 196 m². Laser sails: F1, Studied. Magnetic sails: F1, Speculative. State: 2 steering angles, deployed area, reflectance. 80 operations per step. Longest step 10 ms in Live, the orbit step in Coast.*

**Solar sail.** For a flat sail of area $A$ at $d$ au, tilted by $\theta$ from facing the Sun, with $P=S_0/(cd^2)$, the force normal to the sail and along it is

$$F_n=PA\cos\theta\left[(1+\rho_s)\cos\theta+0.79\rho_d+(1-\rho_s-\rho_d)\frac{0.79\,\epsilon_f-0.55\,\epsilon_b}{\epsilon_f+\epsilon_b}\right],\quad F_t=PA\cos\theta\,(1-\rho_s)\sin\theta$$

Aluminized film uses mirror-like reflectance $\rho_s$ = 0.827, scattered reflectance $\rho_d$ = 0.053, and emissivity 0.05 in front and 0.55 behind (unconfirmed). Facing the Sun at 1 au it feels 8.25 µN/m². A loading of 1.39 g/m² would balance the Sun's gravity, so the *lightness* of a craft with loading $s$ in g/m² is $1.39/s$. Film temperature is $[(1-\rho_s-\rho_d)S_0/(d^2(\epsilon_f+\epsilon_b)\sigma)]^{1/4}$. Reflectance falls by 1% for each ten years at 1 au, faster as $1/d^2$ (Tuned). With $\theta$ above 75° the model is off by more than 20%, and the sail is treated as slack.

A sail dropped toward the Sun and opened at perihelion $r_p$ leaves at $\sqrt{2\mu_S\times\text{lightness}/r_p}$:

| Loading, whole craft | Opened at 0.25 au, film 526 K | 0.1 au, 832 K | 0.05 au, 1,177 K |
|---|---|---|---|
| 10 g/m² | 6.6 au a year | 10.5 | 14.8 |
| 3 g/m² | 12.1 | 19.1 | 27.1 |
| 1.5 g/m² | 17.1 | 27.1 | 38.3 |

Polymer film is limited to 550 K, coated film to 850 K (Studied) and ceramic film to 1,200 K (**Speculative**), all Tuned. The lightest sail pulls 0.55 m/s² at 0.1 au, so opening is a Live event. At 0.05 au it would pull 2.2, beyond the opening limit in [section 7](#7-limits-that-feed-the-failure-model). Our plain film gives 26% more force than JAXA measured on IKAROS [17]. The real sail carried solar cells and steering panels and was not flat, so a sail's effective area is a design input, 0.8 of the film area by default (Tuned after seeing that result).

**Laser sail.** Force is $1.8P_b/c$ for beam power $P_b$ on a sail that loses 10%, or 167 MW per newton. The beam fits the sail out to $R_0=D_tD_s/(2.44\lambda)$ for a transmitter $D_t$ and sail $D_s$ wide. Beyond that, force falls as $(R_0/R)^2$. Speed at $R_0$ is $\sqrt{2FR_0/m}$, and 1.41 times that far away. Above 0.01 c multiply the force by $(1-v/c)/(1+v/c)$.

| Beam | Craft | Transmitter and sail | Speed at the end of the beam |
|---|---|---|---|
| 1 GW | 10 kg | 100 m, 100 m | 14 au a year |
| 10 GW | 100 kg | 1 km, 300 m | 79 |
| 100 GW | 1 t | 1 km, 1 km | 144, or 0.0023 c |

**Magnetic sail.** A current $I$ (A) in a loop of radius $R$ turns aside ionized gas of density $\rho$ with $F=2\rho v^2A_{eff}$ and $A_{eff}=0.081\pi R^2\ln^3[Ic/(1.55\times10^6v)]$ [18], zero when the logarithm is negative. A 50 km loop with 100 kA slows a 10 t craft from 0.003 c by a factor of 2.7 in 3,900 au. It is therefore not buildable, and serves scenarios only.

### ADV-M9 Burning close to the Sun

*F0 for planning, Established. Flown to the distance, never burned there.* A burn $\Delta v$ at perihelion on a barely bound path, where escape speed is $v_e$, leaves the Solar System with $\sqrt{(v_e+\Delta v)^2-v_e^2}$.

| Perihelion, solar radii | Escape speed, km/s | Sunlight, MW/m² | Black carbon shield, K | After 1 km/s | 3 km/s | 5 km/s | 10 km/s |
|---|---|---|---|---|---|---|---|
| 3 | 357 | 7.0 | 3,330 | 5.6 au a year | 9.8 | 12.6 | 17.9 |
| 5 | 276 | 2.5 | 2,580 | 5.0 | 8.6 | 11.1 | 15.8 |
| 10 | 195 | 0.63 | 1,830 | 4.2 | 7.2 | 9.4 | 13.4 |
| 20 | 138 | 0.16 | 1,290 | 3.5 | 6.1 | 7.9 | 11.3 |

The shield is THP's hot surface with M16's evaporation limit. At 5 radii it loses 0.03 kg/m² an hour over a pass of about 19 hours. At 3 it loses 50. The planner refuses a pass that would cost more than 5 kg/m², which happens inside 4.3 radii (Tuned). A real study found that the mass of the shield assembly eats the gain and that a Jupiter flyby does as well for less risk [22]. The model should let the player find the same.

### ADV-M10 Trip times

*F0. No state.* Trips start from Earth's orbit. Payload, tanks and structure are 25% of the starting mass, and the exhaust speed is constant. Powered rows include the Sun.

| Ship | Status | Jet W/kg | 120 au, years | 550 au, years | Speed at the end, au a year |
|---|---|---|---|---|---|
| Voyager 1's present speed | Flown | | 34 | 154 | 3.6 |
| Chemical with Jupiter flyby, 7 au a year (assumed) | Studied | | 17 | 79 | 7 |
| Solar burn, 3 km/s at 5 radii | Studied | | 14 | 64 | 8.6 |
| Sail, 3 g/m² opened at 0.1 au | Studied | | 6.3 | 29 | 19 |
| Fission-electric, megawatts | Studied | 41 | 13.6 | 37 | 14 to 24 |
| Fusion, Conservative | **Speculative** | 82 | 11.3 | 30 | 18 to 30 |
| Fission fragments with hydrogen | Studied on paper; adding hydrogen is **Speculative** | 980 | 4.2 | 11.9 | 41 to 68 |
| **Fusion, Nominal** | **Speculative** | 1,925 | **3.3** | **9.4** | 52 to 86 |
| Fusion, Optimistic | **Speculative** | 9,711 | 2.0 | 5.5 | 89 to 148, 0.0023 c |

To stop at 550 au instead of flying past takes 14 years at Nominal. The Sun bends light to a focus from 548 au outward, which is why 550 au is a destination. The heliopause itself is at different distances in different directions, and [document 08](08-space-weather-and-radiation.md) (SWX-M14) decides where.

| Ship that stops at the target, days in empty space | Jupiter, 4.8 au | Saturn, 9.4 au | Uranus, 19 au | Neptune, 30 au |
|---|---|---|---|---|
| Fusion, Nominal | 215 | 337 | 539 | 730 |
| Fusion, Optimistic | 125 | 196 | 314 | 426 |
| Optimistic, held to 0.01 m/s² | 196 | 275 | 390 | 490 |

These use $T$ from M1 and leave out the Sun, so they are for planning only. Held to a highest acceleration $a_m$, the fastest trip solves $J=a_m^2T(1-\tfrac23x_s)$ with $x_s^2=3-12D/(a_mT^2)$ and $J=2\alpha(1-\sqrt\lambda)^2$, by bisection from $T=2\sqrt{D/a_m}$. If $6D/T^2$ from M1 is already below $a_m$, the limit doesn't matter.

### ADV-M11 Gas and dust at high speed

*F1. Grain counts Established near 1 au, impact effects **Speculative** above 20 km/s. State: sheet and wall thickness left. 60 operations per step, longest step one day; single hits are events.*

**Gas** outside the heliosphere has about 0.2 hydrogen nuclei per cm³ ($\rho$ = 4.7 × 10⁻²² kg/m³ with helium). It heats the bow by $\tfrac12\rho v^3$ and drags with at most $2\rho v^2$ per area. Inside the heliosphere use document 08's solar wind.

| Speed | Heating, W/m² | Drag, N/m² | Energy of 1 µg, J | Crater from 1 µg and 1 mg | Wear over 1,000 au |
|---|---|---|---|---|---|
| 0.0003 c | 1.7 × 10⁻⁷ | 8 × 10⁻¹² | 4 | 0.6 mm, 0.7 cm | 0.0001 µm |
| 0.001 c | 6 × 10⁻⁶ | 8 × 10⁻¹¹ | 45 | 1.2 mm, 1.3 cm | 0.001 µm |
| 0.003 c | 2 × 10⁻⁴ | 8 × 10⁻¹⁰ | 404 | 2.1 mm, 2.4 cm | 0.01 µm |
| 0.01 c | 0.006 | 8 × 10⁻⁹ | 4,500 | 4.1 mm, 4.7 cm | 0.14 µm |
| 0.1 c | 6.4 | 8 × 10⁻⁷ | 453,000 | 15 mm, 17 cm | 14 µm |

Gas never matters to motion, and dust wear is tiny. **Single grains are the danger.** Grains above mass $m$ (g) number $4F(m)/17{,}000$ per m³ at 1 au, with $F$ the flux in FLR-M10, times $\min(r,3.5)^{-1.3}$ with $r$ in au. Interstellar dust of 2.1 × 10⁻²⁴ kg/m³, with equal mass in each decade from 10⁻¹⁸ to 10⁻¹² kg, adds $1.52\times10^{-25}(1/m-10^{12})$ per m³ above mass $m$ in kg, plus $1.52\times10^{-14}(m/10^{-12})^{-1.1}$ with $m$ at least 10⁻¹² (Tuned). Hits come at $n(m)\,vA_{front}$ through FLR-M3. Leaving through the ecliptic, all but 0.2% of the grains above a nanogram are met before 50 au.

**Wear** is the energy of the interstellar dust met per m² divided by 10¹⁰ J/m³ (Tuned). **Solid plate.** A grain $d$ cm wide (2.5 g/cm³) digs $5.24\,d^{19/18}B^{-1/4}(\rho_p/\rho_t)^{1/2}(V/C)^{2/3}$ cm, with FLR-M10's symbols. This is its single-wall equation before the safety factor of 1.8. Above 20 km/s hold $V$ at 20 and multiply by $(V/20)^{0.55}$ (Tuned). A plate must be 1.8 craters thick. **Sheet and wall.** The sheet turns the grain to plasma, which spreads before it reaches the wall. FLR-M10's two-sheet equation is carried up to these speeds without a test, with the gap $S$ capped at 10 m. The sheet is a quarter of the grain's width. The table sizes both for the grain that one ship in a hundred meets between 1 and 50 au.

| Frontal area | Grain | Solid aluminum at 0.001 c, 0.003 c | Sheet and wall, 10 m apart, at 0.001 c | At 0.003 c |
|---|---|---|---|---|
| 10 m² | 4.4 mg | 40 mm, 73 mm | 0.4 + 1.5 mm, 5 kg/m² | 0.4 + 4.4 mm, 14 kg/m² |
| 100 m² | 26 mg | 75 mm, 137 mm | 0.7 + 3.6 mm, 12 kg/m² | 0.7 + 11 mm, 32 kg/m² |
| 1,000 m² | 150 mg | 138 mm, 253 mm | 1.2 + 8.6 mm, 27 kg/m² | 1.2 + 26 mm, 75 kg/m² |

A long thin ship is therefore the right shape, and radiators fly edge-on. A trajectory that leaves the ecliptic early meets fewer grains, in proportion to the dust column of the density model above.

### ADV-M12 Motion and clocks near light speed

*F2, Established. State: 1 value, ship time minus campaign time. 40 operations per step, with the integrator's step.* For a ship at velocity $\mathbf v$ whose engine would push at $a_p$ along unit vector $\hat u$ as felt on board, the acceleration in the simulation's frame is

$$\mathbf a=\left(1-\tfrac{v^2}{c^2}\right)a_p\left[\hat u-\left(1-\sqrt{1-\tfrac{v^2}{c^2}}\right)(\hat u\cdot\hat v)\,\hat v\right],\qquad \frac{d\tau}{dt}=\sqrt{1-\frac{v^2+2U}{c^2}}$$

$U=\sum\mu_j/r_j$ over the Sun and planets. Gravity stays as document 01 has it. Mass flows by the ship's clock, so $\dot m$ is multiplied by $d\tau/dt$. Integrate the difference $\tau-t$, not $\tau$, and add 1.5505 × 10⁻⁸ per second because TDB keeps the average rate of clocks on Earth. The corrections are required above 0.01 c. By then a Newtonian ship is already 100 m/s too fast, so ships with an engine from M3, M4 or M7 use the formula at every speed.

| Speed | Momentum above Newton's | Ship clock behind, per year | Stars abeam shift by | Signal from home arrives at |
|---|---|---|---|---|
| 0.001 c | 0.00005% | 16 s | 0.06° | 0.9990 of its frequency |
| 0.003 c | 0.0005% | 142 s | 0.17° | 0.9970 |
| 0.01 c | 0.005% | 26 min | 0.57° | 0.9900 |
| 0.1 c | 0.5% | 44 h | 5.7° | 0.9045 |

Star trackers and radio links use these factors: received frequency is $\sqrt{1-\beta^2}/(1+\beta_r)$ of the sent one, with $\beta_r$ the speed of separation over $c$. Above 0.1 c the simulation stops the engine. No buildable ship gets there.

### ADV-M13 Decades alone

*No new model.* What keeps a ship alive is owned elsewhere, and these numbers say what it adds up to.

- **Parts.** Lives and spares follow FLR-M2 and FLR-M6 in [document 10](10-failures-and-reliability.md). A ship with 2,000 replaceable units of 60-year mean life loses one every 11 days for as long as it flies. For a type with 10 installed, holding 20 such types at 99% together takes 7 spares for 10 years, 14 for 30 and 19 for 50. For a type with one installed it takes 3, 4 and 5. A workshop that makes parts (IND, [document 11](11-off-world-industry.md)) beats spares once a trip passes about 20 years (Tuned).
- **People.** Air, water, food, dose and health are [document 07](07-life-support-and-crew.md)'s. Outside the heliopause the radiation follows SWX-M14, and M14 below is the only active defense.
- **Fuel and heat.** Hydrogen for the return trip must be kept cold for years by THP-M7's coolers. Far from the Sun the tanks need heat only from the ship.
- **Talking.** GNC-M16 and M17 in [document 05](05-attitude-guidance-navigation-communication.md) apply without change. Into one 70 m antenna at X band:

| Distance | One way | 23 W, 3.7 m dish | 1 kW, 10 m | 100 kW, 20 m |
|---|---|---|---|---|
| 120 au | 16.6 h | 1.1 kbit/s | 350 kbit/s | 140 Mbit/s |
| 550 au | 76 h | 53 bit/s | 17 kbit/s | 6.7 Mbit/s |
| 1,000 au | 139 h | 16 bit/s | 5 kbit/s | 2.0 Mbit/s |

A ship with a megawatt to spare is never out of touch. It is only late.

### ADV-M14 Magnetic shield for a crew

*F1, **Speculative**. State: coil energy and temperature.* [Document 08](08-space-weather-and-radiation.md) asks for a cutoff rigidity $R_a$ in volts. A field $B$ around a cabin of radius $a$ and length $L$ must be $t=R_a/(cB)$ thick, and stores $\tfrac{B^2}{2\mu_0}\pi[(a+t)^2-a^2]L$. Mass is that energy over $e_B$ from M3, and cooling 1 W/m² of coil surface at 20 K times $C$ from M3 with a 300 K radiator (140 W per W).

| 4 T around a cabin 6 m wide and 10 m long | Thickness | Energy | Mass, Conservative and Nominal | Cooler power |
|---|---|---|---|---|
| 1 GV, stops nearly all solar protons | 0.8 m | 1.1 GJ | 95 t, 23 t | 60 kW |
| 4 GV, stops most cosmic rays | 3.3 m | 6.2 GJ | 519 t, 125 t | 82 kW |

It covers the sides, which is 0.86 of the sky at the cabin's center. The ends rely on tanks and stores.

### ADV-M15 Collecting fuel at a giant planet

*F1. Flight, heating and air are document 04's (**Studied**). Scooping from orbit is **Speculative**. State: gas held, products held. 30 operations per step, with document 04's step.*

**Default: a plant that flies in the air.** It cruises where pressure is near 1 bar, draws in gas, freezes out helium, separates helium-3 (IND-M13: 1.8 TJ per kilogram at Uranus) and sends it up by shuttle. A flying plant of mass $m$ at speed $V$ needs $mgV/(L/D)$ of thrust power, 111 MW for 1,000 t at 150 m/s and a lift-to-drag ratio of 12, from a reactor heating the air. The shuttle burns hydrogen taken from the same air, so only its engine and tanks have to be brought.

| Planet | Circular speed less spin, km/s | Mass ratio to orbit at 900 s, 1,870 s, 2,500 s, with 10% losses | Gas per kg of helium-3 |
|---|---|---|---|
| Jupiter | 29.4 | 39, 5.8, 3.7 | 33 t |
| Saturn | 15.1 | 6.6, 2.5, 2.0 | 125 t |
| Uranus | 12.4 | **4.7**, 2.1, 1.7 | 30 t |
| Neptune | 13.8 | 5.6, 2.3, 1.9 | 30 t, assumed as Uranus |

A solid-core nuclear engine is enough at Uranus and Neptune, marginal at Saturn and useless at Jupiter. The abundances are document 11's. NASA's mining studies use 20 parts per million by mass at Uranus where we have 33 [20], so the yield is uncertain by 40%.

**Alternative: scoop from orbit.** A scoop of area $A_s$ in air of density $\rho$, moving at $v_r$ relative to it, catches $\dot m=0.6\rho v_rA_s$ and feels drag $F=1.3\,\dot mv_r$ (Tuned, streamlined scoop). The ship throws back a share $f$ of the gas at speed $w=1.3v_r/f$ to stay up. It must also radiate $\tfrac12\dot mv_r^2$. With M5's ionization loss the least plasma power comes at $f=1.3v_r/w_i$ and is $1.3v_rw_i$ per kilogram of gas. That is 37 TJ per kilogram of helium-3 at Uranus, a sixteenth of its fusion energy. **A Nominal 1.4 GW drive collects 1.2 t of helium-3 a year this way, while it is fed 1.4 t and burns 0.14.** It runs at a loss unless a fifth of the unburned fuel is recovered from the exhaust, and with full recovery it gains 1.05 t. The planner shows this balance.

One tonne a year needs 1 kg/s of gas and 73 MW of heat rejection, which is 2,060 m² of 800 K panels. A 1,000 m² scoop does it where the density is 1.3 × 10⁻⁷ kg/m³, with 10 Pa of stream pressure, and its face glows at 1,060 K. A 100 m² scoop would reach 1,890 K. The craft is above the limits for Coast and Campaign, so repeated passes are flown as delegated flights ([foundations, 4.4](00-foundations.md#44-delegated-flights)).

### ADV-M16 Radiators above 1,500 K

*F1, **Speculative**. State: panel mass left per area. Longest step 1 s in Live, one day elsewhere.* THP-M6 holds unchanged. Two new limits appear. The panel evaporates, and its coolant boils.

$$\dot m_{loss}=10^5e^{-(716{,}700-152.4T)/8.314T}\sqrt{\frac{0.0120}{2\pi\,8.314\,T}}\ \ \mathrm{kg/(m^2\,s)}\ \text{per face},\qquad p_{Li}=e^{17{,}681(1/1615-1/T)}\ \text{bar}$$

The first is for carbon (standard thermochemical values, good to a factor of 3, unconfirmed), the second for lithium, the usual coolant at these temperatures.

| Panel, K | Rejected, both faces, kW/m² | Carbon lost in 5 years, kg/m² per face | Lithium pressure, bar |
|---|---|---|---|
| 1,500 | 439 | 6 × 10⁻⁸ | 0.4 |
| 1,800 | 911 | 8 × 10⁻⁴ | 3.1 |
| **2,000, limit** | 1,390 | 0.09 | 8 |
| 2,200 | 2,030 | 4.5 | 18 |
| 2,400 | 2,880 | 110 | 36 |

The limit is 2,000 K for years of service. A panel may run hotter for a short time and pays by the formula. Panel mass is 6 kg/m² at 1,500 K or more (Tuned; the lightest tested carbon heat pipe is 1.45 kg/m² near 700 K [19]). A surface that sees 1% of its sky filled by a 2,000 K panel receives 7 kW/m², five times sunlight at Earth, so hot panels need distance from tanks, cabins and coils.

**The gain is small.** Going from 1,300 to 2,000 K cuts the Nominal drive's hot panels from 13.4 t to 1.2 and raises it from 1,925 to 1,963 W/kg. Most of its panels serve the electrical equipment at 800 K, and raising *that* temperature is worth more.

## 4. Behavior under time warp

| Regime | What runs here |
|---|---|
| Live, Fast | Drive states at 1 s, mode changes and coil faults as events, sails at 10 ms, everything else as listed per model |
| Coast | Allowed while a drive or sail pushes at 0.01 m/s² or less in a declared attitude mode. Thrust, mass flow and heat are constant between events. Wall damage, evaporation, wear and activation grow linearly in closed form. |
| Campaign | The same as Coast for ships in cruise or on a long burn. The clock difference of M12 is integrated with the orbit. |

**Events solved for in advance:** end of burn, fuel or hydrogen used up, wall at its damage limit, panel at half its thickness, speed crossing 0.01 c, sail film at its temperature limit, grains that pierce the bow (FLR-M3, daily cells), and the 548 au focus. The heliopause is logged as hidden until instruments show it. Starting, stopping and relighting a drive happen in Live, with a warning 10 minutes ahead.

**Long burns and the 0.01 m/s² limit.** At its best settings the Nominal ship starts a trip past 120 au at 0.0027 m/s² and ends the burn at 0.0050, inside the limit. A Nominal ship to Jupiter starts at 0.0125 and an Optimistic one at 0.037. The planner therefore throttles, or raises the exhaust speed, to stay at 0.01. This adds one day to the Nominal ship's 215-day Jupiter trip and 57% to the Optimistic one's. The limit isn't needed for accuracy here: a 118-day burn at 0.016 to 0.032 m/s² stays within 0.1 m with 1-hour steps of a fourth-order integrator and 24 m with 4-hour steps. We ask whether steady burns can be exempted ([ADV-Q2](#10-questions-for-other-teams)).

**Dormant systems still age.** A drive switched off keeps its activation, its hidden lives age at a tenth of the rate (FLR-M2), and tritium decays.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Position, velocity, Sun direction and flux, solar wind, air density at giant planets | |
| MASS | Mass, center of mass, inertia, frontal area, shield map | Dry mass and coil positions of a drive to document 03 |
| FORCE | | Thrust of fusion, fission-fragment and pulsed drives; sail force; scoop drag; dust and gas drag (always below 10⁻⁶ N/m²) |
| PLUME | | Thrust, speed, 20° cone, gas class, radioactive flag |
| HEAT | Radiator and cooler state from 06 | $H_h$, $H_c$, wall heat, glow of hot panels on neighbors, gas heating at the bow |
| POWER | Bus state, auxiliary reactor | Demand of coils, store and coolers. A running drive carries its own $P_e$ and can export up to 5% of $P_j$ (Tuned). |
| FLUID | Hydrogen, deuterium, helium-3, tritium from 02 | Flow of each |
| DOSE | | To 08: $P_n$, $E_n$, shield layers and cone, activation gamma power, $R_a$ and covered sky of a magnetic shield |
| HEALTH | Faults and their parameter changes | Exposures of section 7 |
| STOCK | Helium-3 and deuterium production | Gas and products from M15 |
| BELIEF, PREDICT | | Trip, $\alpha$, wall life and dose predictions. The uncertainty of $\alpha$ before the first firing is a factor of 2 (Tuned). |
| COMMAND | Mode, throttle 0.5 to 1, exhaust speed, sail angles | |

A new design draws its true $Q$, $\kappa$ and nozzle efficiency once from the campaign seed and its parameters ([foundations, section 8](00-foundations.md#8-chance)): log-normal spreads of 30%, 30% and 10% (Tuned). Test firings reveal them.

## 6. Computing cost

| Object | State, 8-byte values | Operations |
|---|---|---|
| Fusion design | 60 results | 3,000 once per change, 200 for M4 |
| Running drive | 10 | 60 per step |
| Exhaust setting | 1 | 10 per step |
| Sail | 4 | 80 per step |
| Bow dust | 2 | 60 per day, 200 per hit |
| Relativity | 1 | 40 per step |
| Hot panels | 1 each | 20 per step |
| Scoop or flying plant | 2 | 30 per step |
| Trip planner | 0 | 30,000 per trip, 10⁶ for a design sweep |

A fusion ship costs less than its own thermal model. The check script runs everything in about 3 seconds.

## 7. Limits that feed the failure model

| Row in document 10 | Exposure or load we supply | Limit | What follows |
|---|---|---|---|
| F66 magnet quench | Coil temperature from heat leak, $P_n10^{-d}$ and cooler state; neutrons per m² at the coil | Above 30 K, or above 3 × 10²² neutrons per m² (hidden limit, $\beta$ = 4) | Field falls in 5 s. The dump circuit takes 90% of $E_B$ outside. The rest warms the coil by $0.1e_B/300$ K, with $e_B$ in J/kg: 4, 17 and 33 K. If the dump fails, 40, 167 and 333 K. Above 250 K the coil is scrap. A crew shield loses its protection at once. |
| F67 first wall embrittled | Displacements per atom from M6 | $D_w$ of the preset is the 1% point of a hidden life with $\beta$ = 4 | Leak into the plasma, drive stops. Replacing the wall takes a stop, robots and 5% of the drive mass in spares. |
| F67a first wall overheated (new) | Coolant flow lost while running | A 5 mm steel wall warms 210 K per second at 5 MW/m² | Drive must stop within 3 s, or the wall melts |
| F68 dust at the bow | Largest grain against what the sheet and wall stop, per hit | Grain wider than FLR-M10's $d_c$ | Hole of FLR-M10's size. **Slow erosion is not the mechanism**: wear is below 15 µm even at 0.1 c. |
| New: sail tears | Hits above 1 mm grain width; film temperature; opening at more than 1 m/s² | Film limit of M8; hidden limit on deployment load | Area lost, force off center |
| New: hot panel worn through | Carbon lost, grain hits | Half the wall thickness, 0.5 kg/m² per face by default | Loop leak, F41 |
| New: heating system fails | Pulses or hours | Hidden life, 5 years at full power, $\beta$ = 2 | Drive goes out. With two of three modules it runs at $x$ = 0.67. |
| New: driver store fails | Charge cycles | 10⁹ pulses for M4, 10⁴ starts for M3, $\beta$ = 2 | No restart |
| New: scoop overheats | Face temperature | 1,900 K for carbon, 1,200 K for metal | Scoop lost |

All limits are Tuned and **Speculative** for drives. Rows F62 to F65 belong to document 11.

## 8. Validation

There is no flight data for most of this document. The cases show that the arithmetic is right and how the assumptions compare with published studies, and a study is not a measurement. The script [check_12_advanced.py](checks/check_12_advanced.py) runs 36 checks today. Thirty pass, six miss, and four more are fits that don't count. "(m)" marks a published figure remembered and not reopened.

| Case | Kind | Test | Computed | Published | Tolerance | Result |
|---|---|---|---|---|---|---|
| V1a, b | Analytic | Largest $\Delta v/v_c$ and its $w/v_c$ | 0.8047, 0.5050 | 0.805, 0.505 (m) | 0.1%, 0.2% | Checked |
| V2a, b | Analytic | Distance and mass left with the best thrust law, integrated | 120 au, 0.5 | same | 10⁻⁶ | Checked |
| V3a–e | Analytic | Energies of five reactions from atomic masses | 17.59, 4.03, 3.27, 18.35, 8.68 MeV | 17.6, 4.03, 3.27, 18.3, 8.7 (m) | 0.5% | Checked |
| V3f | Component | Fuel burned for JET's 69 MJ | 0.205 mg | 0.2 mg (m) | 5% | Checked |
| V3g | Component | Discovery II X-ray power from its plasma | 975 MW | 1,016 MW [13] | 10% | Checked |
| V3h | Component | Discovery II neutron share | 0.044 | 0.039 [13] | 20% | Checked |
| V4a | Analytic | Discovery II thrust from jet power and exhaust speed | 27.8 kN | 27.8 [13] | 2% | Checked |
| V4b, c | Component | Discovery II jet power and W/kg from its fusion power, Optimistic | 5.08 GW, 8.46 kW/kg | 4.83, 8.62 [13] | 15%, 30% | **Fit**: $k_p$ was taken from this design |
| V4d | Mission | Discovery II, Earth to Jupiter | 120.1 days | 118 [13] | 5% | Checked |
| V4e | Component | VISTA jet power at 30 pulses a second | 5.6, 19.4, 47.9 GW for the three presets | 20.3 [14] | 15% | **Fit** at Nominal (−4%); **miss** at Optimistic (+137%) |
| V4f | Component | VISTA jet power per kilogram | 0.12, 2.1, 11 kW/kg | 20 [14] | 30% | **Miss** at all three presets |
| V4g | Analytic | Direct Fusion Drive thrust, 35% of 1 MW at 10,000 s | 7.1 N | 5 to 10 [15] | range | Checked |
| V4h | Component | Discovery II radiator, 1,119 MW at 1,325 K | 4,185 m² | 4,070 [13] | 10% | Checked |
| V4i | Mission | Discovery II, Earth to Saturn | 199.6 days | 212 [13] | 5% | **Miss** (−5.9%) |
| V5a, b | Analytic | Daedalus final speed and first-stage thrust | 0.1224 c, 7.53 MN | 0.122 (m), 7.54 [16] | 2%, 1% | Checked |
| V6a | Mission | Voyager 1's speed between the heliopause and one light-day | 3.568 au a year | 3.583 [23] | 1% | Checked |
| V6b | Component | Parker Solar Probe's speed at 9.86 solar radii | 687,000 km/h | 692,000 (m) | 1% | Checked |
| V6c | Component | IKAROS thrust, plain film of 196 m² at 1.07 au (m) | 1.41 mN | 1.12 [17] | 10% | **Miss** (+26%) |
| V7 | Analytic | Speed of a sun-diving sail, integrated to 200 au | 19.135 au a year | same, closed form | 10⁻⁶ | Checked |
| V8 | Analytic | Where the Sun's focus begins | 547.8 au | 548 (m) | 0.5% | Checked |
| V9a–d | Analytic | Burn to 0.1 c, constant acceleration, ship clock, sideways push | exact | closed form | 10⁻⁶ to 10⁻¹² | Checked |
| V10 | Analytic | Energy closure of the steady drive, three presets | 2.5088 GW | same | 10⁻⁹ | Checked |
| V11 | Consistency | Speed to orbit at Uranus after spin | 12.47 km/s | 12.5, document 11 | 2% | Checked |
| V12 | Target | One 120 au trip in Coast and in Live segments | | same final state | foundations, 4.3 | |
| V13 | Target | Bow hits over 10,000 ships | | the counts of M11 | sampling error | |
| V14 | Target | Hydrogen dilution against a plasma nozzle code | | | 20% | |

**What the comparisons say about the fusion presets.**

- **Discovery II** (NASA, 2005) is a doughnut-shaped D-He3 reactor: 7,895 MW of fusion, gain 73, 8.62 kW/kg, 1,690 t at departure [13]. Optimistic reproduces it, because it was built around it. Its fuel is spin-polarized to react faster and its coils reach 32 T. Nominal gives the same fusion power 2.0 kW/kg. The Saturn miss is unexplained. The published trip may include a coast or a different planet position.
- **VISTA** (Livermore) crushes D-T targets with a 5 MJ laser, assumes a gain of 1,500, and turns 9% of its fusion energy into thrust [14]. Our electrical equipment alone weighs more than its whole ship. We don't believe a gigawatt laser plant at a few hundred watts per gram, and we keep the miss.
- **Direct Fusion Drive** (Princeton) proposes about 1 MW of fusion, 5 to 10 N and about 1 kW/kg [15]. Optimistic also gives 1.0 kW/kg at that power. The catch is confinement: a plasma 0.24 m in radius would have to hold its heat for some 65,000 Bohm times, over a hundred times the best experiment. Our rule therefore refuses it.
- **Daedalus** (1978) fires 250 pellets a second for 40 TW of jet power at 24 MW per kilogram of dry stage [16]. Optimistic needs 1,064 times its mass, and 1% of its power as heat would need 4.6 km² of radiator. It appears only as a scenario ship with the published masses, thrusts and burn times.

## 9. What is uncertain or speculative

- **Everything in M3 and M4 that depends on plasma.** Gain, peak factor, confinement and wall load are guesses with published ceilings. No experiment has burned D-He3 at useful power. The presets are the honest way to show the range.
- **Electrical mass** at 2 kg/kW is the assumption that matters most at Nominal, and it can be researched on the ground today.
- **Dust above 20 km/s.** No laboratory has shot milligram grains at 300 km/s. The two-sheet result could be wrong by several times in mass. The size of the largest grains between 5 and 50 au is also poorly known.
- **M15 and M16** rest on energy balances. Scoop drag, helium abundance at Uranus and hot-panel mass are open.
- **Fission fragments** have one paper design and no critical test.
- **(unconfirmed)** marks numbers from memory. Check first the p-B11 coefficients, the gas-core and Orion performance, the neutron dose factor and the ITER dates.

## 10. Questions for other teams

- **ADV-Q1 (executive producer).** Should pulsed Orion be available at all? It works on known physics and would be the strongest engine for a Mars-class crewed ship, but it runs on nuclear charges. We have it off by default.
- **ADV-Q2 (foundations, 05).** Can a steady engine burn in a declared attitude mode count as Coast up to 0.05 m/s²? The orbit error is centimeters with 1-hour steps. What needs checking is bending and slosh in document 03.
- **ADV-Q3 (10).** Please adopt the section 7 limits for F66 to F68, change F68 from erosion to single hits, and add rows for coolant loss at the wall, sail tears, hot panels, heating system, driver store and scoop.
- **ADV-Q4 (11).** NASA's mining studies use a helium-3 to helium-4 ratio of 1.0 × 10⁻⁴ at Uranus against Jupiter's 1.66 × 10⁻⁴ [20]. Should Uranus drop from 33 to 20 parts per million?
- **ADV-Q5 (08).** Can the shadow shield accept neutrons of 2.5 to 14 MeV at 100 to 150 kg/m² per factor of ten?
- **ADV-Q6 (09, 10).** FLR-M10's shield equations are used here far above their tested speeds. Is a cap on the gap at 10 m acceptable?

## 11. Sources

Read in December 2026 unless marked "listed", which means that only the title and link were seen.

1. Lawrence Livermore National Laboratory, [Annual report 2025: National Ignition Facility](https://annual.llnl.gov/sites/annual/files/2026-02/llnlannual25-3-national-ignition-facility.pdf). The 7 April 2025 shot.
2. S. E. Wurzel and S. C. Hsu, [Continuing progress toward fusion energy breakeven and gain as measured against the Lawson criteria](https://arxiv.org/html/2505.03834v6), 2025. Text read, data tables not.
3. EUROfusion, [European labs lead the way](https://euro-fusion.org/eurofusion-news/european-labs-lead-the-way-europes-fusion-energy-research-in-full-swing/). JET and WEST.
4. QST, [JT-60U results of August 1996](https://www.qst.go.jp/site/jt60-english/5583.html).
5. Max Planck Institute for Plasma Physics, [Wendelstein 7-X sets new performance records](https://www.ipp.mpg.de/5532945/w7x), 2025.
6. Helion, [New industry-first fusion energy milestones](https://helionenergy.com/newsroom/helion-achieves-new-fusion-energy-milestones), 13 February 2026. A company statement.
7. The Debrief, [Direct fusion drive: first plasma achieved](https://thedebrief.org/direct-fusion-drive-first-plasma-achieved-in-the-race-for-a-propulsion-system-that-could-cut-the-travel-time-to-mars-in-half/), 2026. On Pulsar Fusion's exhaust test.
8. Commonwealth Fusion Systems, [Our SPARC fusion facility is now about 75% done](https://blog.cfs.energy/?p=567), 9 April 2026.
9. H.-S. Bosch and G. M. Hale, [Improved formulas for fusion cross-sections and thermal reactivities](https://inis.iaea.org/records/4crxt-2ed10), Nuclear Fusion 32, 1992 (listed). Coefficients as reprinted in [University of Wisconsin report UWFDM-1268](https://fti.neep.wisc.edu/fti.neep.wisc.edu/pdf/fdm1268.pdf), Table 5.
10. [Revisiting p-¹¹B Fusion: Updated Cross-sections, Reactivity, and Energy Balance](https://arxiv.org/pdf/2601.00241), 2026.
11. R. Werka and others, [Fission fragment rocket engine, NIAC Phase I final report](https://www.nasa.gov/wp-content/uploads/2019/04/niac_2011_phasei_werka_ffre_tagged.pdf), NASA.
12. NASA, [Space Reactor-1 Freedom](https://www.nasa.gov/mission/space-reactor-1-freedom/), and [NASA locks in SR-1 Freedom mission architecture](https://www.nasa.gov/general/nasa-locks-in-sr1-freedom-mission-architecture/), 24 November 2026.
13. C. H. Williams and others, [Realizing "2001: A Space Odyssey": Piloted Spherical Torus Nuclear Fusion Propulsion](https://ntrs.nasa.gov/api/citations/20050160960/downloads/20050160960.pdf), NASA TM-2005-213559. Discovery II.
14. C. D. Orth and others, [VISTA, a vehicle for interplanetary space transport](https://digital.library.unt.edu/ark:/67531/metadc1413261/m2/1/high_res_d/15015945.pdf), Lawrence Livermore National Laboratory.
15. NASA, [Fusion-Enabled Pluto Orbiter and Lander](https://www.nasa.gov/directorates/stmd/niac/niac-studies/fusion-enabled-pluto-orbiter-and-lander/), and its [Phase II report](https://ntrs.nasa.gov/api/citations/20190031807/downloads/20190031807.pdf). Direct Fusion Drive.
16. Wikipedia, [Project Daedalus](https://en.wikipedia.org/wiki/Project_Daedalus). A secondary source for the 1978 study's figures.
17. JAXA, [IKAROS photon acceleration confirmed](https://global.jaxa.jp/press/2010/07/20100709_ikaros_e.html), 9 July 2010.
18. C. Gros, [Universal scaling relation for magnetic sails](https://ar5iv.arxiv.org/html/1707.02801), 2017.
19. NASA, [Carbon-carbon heat pipe radiator test](https://ntrs.nasa.gov/api/citations/19980236936/downloads/19980236936.pdf), 1998.
20. B. Palaszewski, atmospheric mining in the outer Solar System, NASA: [2015](https://ntrs.nasa.gov/api/citations/20150009496/downloads/20150009496.pdf) and [2020](https://ntrs.nasa.gov/api/citations/20205004479/downloads/PALASZEWSKI_AIAA_AMOSS_JPC_2020_3.0.pdf).
21. CERN, [BASE experiment at CERN succeeds in transporting antimatter](https://home.cern/base-experiment-cern-succeeds-transporting-antimatter/), 24 March 2026.
22. P. Gilster, [Assessing the Oberth Maneuver for Interstellar Probe](https://www.centauri-dreams.org/2021/10/06/assessing-the-oberth-maneuver-for-interstellar-probe/), 2021, quoting R. McNutt of the study team.
23. JPL, [Voyager 1 makes history, reaching one light-day from Earth](https://www.jpl.nasa.gov/news/nasas-voyager-1-makes-history-reaching-one-light-day-from-earth/), 19 November 2026.
24. NASA, [Parker Solar Probe makes history with closest pass to Sun](https://science.nasa.gov/missions/parker-solar-probe/nasas-parker-solar-probe-makes-history-with-closest-pass-to-sun/) (listed).
25. NASA, [Fission fragment rocket engine with added gas](https://ntrs.nasa.gov/api/citations/20150002578/downloads/20150002578.pdf), 2013 study.
