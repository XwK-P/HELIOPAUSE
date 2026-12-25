# Advanced propulsion and deep space

This document covers the late game: engines better than anything flown, sails, burns close to the Sun, flight to the heliopause and beyond, and what speed and time do to a ship. Its first duty is to be honest about what exists. **No fusion rocket exists. No reactor of any kind has yet produced more electricity from fusion than it consumed.** Everything built on that is marked **Speculative** here and in the game.

Five results shape the design. The numbers come from the check script.

1. **Watts of jet power per kilogram of power plant is what matters, and it matters less than people expect.** Trip time falls only with its cube root. A plant ten times better shortens a trip by a factor of 2.15.
2. **Waste heat sets the size of a starship, and making its own electricity sets the mass.** The default fusion drive turns 2.5 GW of fusion into 1.4 GW of thrust power. It needs 14,900 m² of radiator panels, and half of its 725 t is equipment that makes and handles electricity.
3. **The heliopause doesn't need fusion.** To 120 au takes Voyager-class speed 34 years, a sail 6 to 18, a nuclear-electric ship about 13, and the default fusion ship 3.5.
4. **No drive we can justify reaches 1% of light speed inside the simulated 1,000 au.** The optimistic setting ends at 0.3%. Relativity then shows up as clock drift and signal shift, not as a flight problem.
5. **Dust between the planets is the speed limit players will feel.** At 0.003 c a grain of one microgram hits like a rifle bullet, and a large ship leaving through the ecliptic needs a decimeter of armor in front.

## 1. What the player notices, and what we decided

- Burns last for years. The interesting decisions are design, trajectory, spares and when to brake.
- The build menu shows a status label on every part, and for a fusion drive the ratio between the plasma it needs and the best any laboratory has made.
- A bigger share of the ship is radiator with every step up in power.
- A drive that has run is lethal from behind, even when switched off.
- Far out, the ship is alone. A question to Earth from 550 au is answered in more than six days.

| Decision | Choice | Why |
|---|---|---|
| Fusion settings | Three presets. **The game uses Nominal by default.** | Conservative hardware (82 W/kg) is only twice as good as fission-electric, so it would repay nothing. Optimistic (9.7 kW/kg) needs several breakthroughs at once. Because of the cube root, a tenfold error in our guess would change trip times only by about two. |
| How a drive is designed | The player picks fuel, power, field, temperatures and technology. Size, mass, waste heat and neutrons follow. Plasma gain is the one unproven number, and it is shown as such. | The trade-offs are real physics even though the plasma performance is assumed |
| Smallest fusion drive | About 2 GW of fusion power at Nominal, 600 t | Smaller plasmas would have to hold heat better than any experiment has |
| p-B11 fuel | Not offered | It radiates more than twice what it makes, unless ions stay far hotter than electrons |
| Antimatter | Excluded | The world makes nanograms a year at best (M7) |
| Pulsed Orion | Modeled, off in the default campaign | The physics is known, but it needs hundreds to thousands of nuclear charges, which treaties forbid in space. A producer decision ([ADV-Q1](#10-questions-for-other-teams)). |
| Daedalus-class ships at 0.05 to 0.12 c | Scenario vehicles with fixed published numbers, never buildable | Our parts list needs about 1,000 times its published mass |
| Braking with a magnetic sail | Left out | It takes thousands of au to work |

### Status of each technology

| Technology | Status | Evidence |
|---|---|---|
| Ion and Hall thrusters, solar sails | **Flown** | Dawn, IKAROS, LightSail 2, ACS3 |
| Fission-electric, tens of kilowatts | **Ground-tested** in part | {{SR1}} |
| Fission-electric, megawatts | **Studied** | Parts tested separately |
| Rocket burn a few radii from the Sun | **Studied** | Parker Solar Probe has flown at 9.86 solar radii without a burn |
| Sail unfurled at 0.1 au | **Studied** | Films tested in part |
| Gas-core reactor rockets | **Studied** | Critical experiments and flow tests in the 1960s and 1970s, no engine (unconfirmed) |
| Pulsed Orion | **Studied** | A one-meter model flew on chemical explosives in 1959 (unconfirmed) |
| Fission-fragment rocket | **Studied**, on paper only | NASA concept study [11] |
| Laser-pushed sail | **Studied** | Laboratory-scale physics only |
| Fusion rocket with net thrust power | **Speculative** | Nobody has shown net power on the ground |
| Magnetic sail braking | **Speculative** | Never tested |
| Antimatter propulsion | **Speculative**, excluded | A few particles have been trapped and, in 2026, trucked across a site [21] |

### Where fusion stands in December 2026

| Result | Value | Meaning |
|---|---|---|
| National Ignition Facility, 2025 | 8.6 MJ out of a target for about 2.1 MJ of laser light, gain 4.13 [2][3] | The highest gain ever. The laser drew far more than 100 MJ from the wall (unconfirmed), so the plant's gain was a few percent. |
| JET, D-T pulse of 3 October 2023 | 69.26 MJ from about 0.2 mg of fuel [4] | The most fusion energy from one magnetic pulse. Power out was about a third of the heating (unconfirmed). |
| JET, 1997 | 16 MW, 0.7 of the heating power [2] | Still the magnetic record for gain |
| JT-60U, 1996 | $n\tau T$ of 1.5 × 10²¹ keV s/m³ at 45 keV [2] | The best product of density, holding time and temperature |
| Wendelstein 7-X, 2025 | Record triple product for pulses beyond 30 s, held 43 s [5] | Best long pulse |
| WEST, 2025 | 1,337 s of plasma [2] | Longest hot tokamak plasma |
| Helion Polaris, February 2026 | 150 million °C, first privately built D-T fusion [2][6] | No net electricity |
| SPARC | About three quarters built, aiming at gain above 1 in 2027 [2] | Not yet run |
| ITER | First plasma now planned for 2034, D-T about 2039 [2] | Not yet run |
| Fusion rocket prototypes | "First plasma" in a test exhaust, 2026 [7] | A plasma source, not a fusion engine |

A fusion ship burning D-He3 needs an $n\tau T$ of 4.8 × 10²² at Nominal, 32 times the record, and must hold it for years.

## 2. Fidelity decisions

| Effect | Level | Evidence | Error left |
|---|---|---|---|
| Power-limited flight, design tool | F0 | Established | Ignores the Sun: −5 to +9% on trip time |
| Real trajectories | Document 01 integrates them | Established | None added |
| Fusion reaction rates, X-ray and neutron shares | F1 | Established | About 5%; Discovery II's X-ray power within 4% |
| Fusion drive size, mass and heat | F1, solved once per design | **Speculative** | Unknown. Presets span a factor of 120 in specific power. |
| Drive start, run and stop | F1 | **Speculative** | Plasma instabilities appear only as faults |
| Plasma, neutron and field transport | F3 | | Tables could replace the shield and nozzle numbers later |
| Sails | F2 | Established | 10%, wrinkles in one factor |
| Laser push | F1 | Studied | Beam jitter in one factor |
| Dust and gas at speed | F1 | Extrapolated beyond 20 km/s, **Speculative** | A factor of 2 in crater depth |
| Relativistic motion and clocks | F2 | Established | Below 10⁻⁹ of the speed |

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

*Studied.* These need no new model. The reactor, converters and radiators are THP-M16 and M6, and the thrusters are PRP-M20. Document 06's 1 MW plant comes to 79 W/kg. With thrusters at 65% efficiency, and 20% of the mass going to thrusters and power processing (Tuned), $\alpha$ is 41 W/kg of jet power. Life is the hard part: the best trip to 120 au runs the thrusters for 7.5 years, or 66,000 hours, longer than any thruster test to date (unconfirmed). {{SR1B}}

### ADV-M2 Fusion reactions

*F1, Established. No state; 60 operations for each call.*

| Reaction | Energy, MeV | In charged particles | In neutrons | J per kg burned |
|---|---|---|---|---|
| D + T → He4 + n | 17.59 | 3.54 | 14.05 | 3.37 × 10¹⁴ |
| D + D → T + p (half) | 4.03 | 4.03 | 0 | 9.66 × 10¹³ |
| D + D → He3 + n (half) | 3.27 | 0.82 | 2.45 | 7.83 × 10¹³ |
| D + He3 → He4 + p | 18.35 | 18.35 | 0, but D-D side reactions make some | 3.52 × 10¹⁴ |
| p + B11 → 3 He4 | 8.68 | 8.68 | 0 | 6.97 × 10¹³ |

**Reactivity** $\langle\sigma v\rangle$ in cm³/s at ion temperature $T$ in keV, in the form of Bosch and Hale [8] (Nevins and Swain for p-B11):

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

{{COEF}} For p-B11 add $5.41\times10^{-15}T^{-1.5}e^{-148/T}$. The design screen clamps temperature to the valid range.

| T, keV | D-T | D-He3 | D-D both branches | p-B11 |
|---|---|---|---|---|
| 10 | 1.14 × 10⁻¹⁶ | 2.13 × 10⁻¹⁹ | 1.18 × 10⁻¹⁸ | 2.6 × 10⁻²² |
| 20 | 4.33 × 10⁻¹⁶ | 3.48 × 10⁻¹⁸ | 5.00 × 10⁻¹⁸ | 6.6 × 10⁻²⁰ |
| 50 | 8.65 × 10⁻¹⁶ | 5.55 × 10⁻¹⁷ | 2.12 × 10⁻¹⁷ | 5.5 × 10⁻¹⁸ |
| 100 | 8.45 × 10⁻¹⁶ | 1.72 × 10⁻¹⁶ | 4.93 × 10⁻¹⁷ | 6.3 × 10⁻¹⁷ |

**Power density.** With $n_i$ fuel ions per m³ and $r$ ions of the second fuel for each of the first ($x_1=1/(1+r)$, $x_2=r/(1+r)$), D-He3 fuses at $x_1x_2n_i^2\langle\sigma v\rangle$, and D-D side reactions add $\tfrac12x_1^2n_i^2\langle\sigma v\rangle$ in each branch. A fraction $b_T$ = 0.5 (Tuned) of the tritium bred by D-D burns at once with 3.54 MeV charged and 14.05 MeV in a neutron. In a D-D plasma the same fraction of the bred He3 burns too. Call the charged and neutron power per $n_i^2$, converted to J m³/s, $E_c$ and $E_n$, their sum $E$, and $f_n=E_n/E$.

**X-ray loss** (bremsstrahlung) per $n_i^2$, with $\nu=n_e/n_i$ electrons per ion, $Z=\sum n_kZ_k^2/n_e$ and $x=T/511$:

$$b=5.34\times10^{-37}\,\nu^2\sqrt T\left[Z\,(1+0.7936x+1.874x^2)+\tfrac{3}{\sqrt2}x\right]\ \text{W m}^3$$

| Fuel, equal ion and electron temperature | Lowest $n_e\tau T$ to ignite, keV s/m³ | At, keV | Neutron share | X-ray share |
|---|---|---|---|---|
| D-T, 1:1 | 2.9 × 10²¹ | 14 | 0.80 | 0.01 at 20 keV |
| D-He3, 1:1 | 7.5 × 10²² | 69 | 0.035 | 0.26 at 70 keV |
| D-He3, two D per He3 | 6.3 × 10²² | 66 | 0.066 | 0.20 at 70 keV |
| D-D, all daughters burned | 5.8 × 10²² | 31 | 0.36 | 0.23 at 50 keV |
| p-B11 | impossible | | 0 | 2.3 at best |

This is the honest catch in "aneutronic" fuel. D-T puts four fifths of its energy into neutrons that no nozzle can steer. D-He3 makes few neutrons but loses a quarter of its power as X-rays, which end up as heat in the wall. The p-B11 result uses an older reaction rate. A 2026 reassessment [9] raises it, and a plasma with ions much hotter than electrons might come out ahead, but that isn't enough to fly.
