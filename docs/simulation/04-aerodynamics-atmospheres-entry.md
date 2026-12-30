# 04. Aerodynamics, atmospheres and entry

This document defines the air on every body that has any, the force and heat it puts on a vehicle, how a heat shield responds, and what makes a vehicle come apart. It follows [the foundations](00-foundations.md) and uses the shared [constants](reference/constants.md). Every worked number comes from [`checks/check_04_aero.py`](checks/check_04_aero.py).

One set of engineering equations covers everything from the launch pad to lunar-return entry. The expensive part, finding coefficients for a shape the player has just drawn, happens in the vehicle editor and not in flight. In flight the game looks up tables, integrates the trajectory at 10 ms, and solves heat conduction through the shield at 50 ms. One vehicle on entry costs about 33,000 arithmetic operations per 10 ms step.

We flew the published entry state of seven real vehicles through these models. Peak deceleration came out within 5% on all five that have a figure to compare with, peak heating on Apollo 11 within 9%, and the time to parachute speed within 2% on three. The models do worse elsewhere. The Artemis I skip entry ends 7% too early, the Mars Science Laboratory parachute opens 0.9 km too low, the total heat on Apollo 11 is 24% below the published figure, and a launch rocket drawn as a plain cone and cylinder has up to 23% less drag than the real one showed in flight. Of 104 results, 72 pass, 6 more agree with reference values we could not confirm, 10 are fits that prove nothing, and 16 miss. [Section 8](#8-validation) explains each miss.

## 1. What this covers and what the player notices

| The player sees | Models behind it |
|---|---|
| Throttle-down near maximum dynamic pressure, wind shear, clouds, scrubs for lightning and wind | AER-M1, M5, M6, M8 |
| Whether a rocket they drew is stable, and how it handles with an engine out or a fin lost | AER-M7, M8, M10 |
| Boosters steering with grid fins, engines firing into the oncoming air | AER-M10, M11 |
| The entry corridor: too steep breaks the crew, too shallow skips out | AER-M13 |
| Glow, char, recession, and a bondline that is hottest minutes after peak heating | AER-M14, M15, M17 |
| A bright shield, a pink glow at the window and a tail across the night sky | AER-M21 |
| A radio blackout that starts and ends for a reason | AER-M18 |
| A small hole in a heat shield that turns into a lost vehicle | AER-M16, M19 |
| Parachutes that tear when opened too fast | AER-M12 |
| A station that sinks faster at solar maximum | AER-M2 |
| Mars being harder to land on at high sites and in dusty years | AER-M3 |

Not covered here: dust carried in on suits (document 09), temperature inside the vehicle (document 06), loads on structure (03), guidance (05), plume effects on the ground (09), and how a part fails once its limit is passed (10).

## 2. Fidelity decisions

| Effect | Level | Evidence | Why this level | Error it leaves |
|---|---|---|---|---|
| Earth air, 0 to 120 km | F1 table | Established | The standard atmosphere is a table by definition | Real days differ by 2 to 3% in density low down and 10 to 20% at 60 to 100 km. A random departure stands in for this. |
| Earth thermosphere above 120 km | F1 closed form | Established | Five gases in closed form replace an empirical model with thousands of coefficients | Within 16% at low and 13% at high solar activity, 18 to 31% too thin at moderate activity |
| Mars, Venus, Titan, giant planets | F1 table | Established for Mars, Venus and Titan, Tuned for the giants | A temperature profile plus the hydrostatic equation gives pressure and density that agree with each other | Titan 3%, Venus 3% up to 90 km, Mars about 20% (estimate), Jupiter 13% at 100 to 200 km above the 1 bar level, other giants unknown |
| Wind | F1 tables at the launch sites, F1 formula elsewhere | Measured at three sites, Tuned elsewhere | Balloon soundings of 30 years are public | The speed that 95% of days stay below is right within 16% near the sites up to 15 km |
| Weather and clouds | F1 fields fixed by the campaign seed | Tuned | The launch rules, the optical sensors and the picture must agree about the sky | Right in statistics, never the weather of a real date |
| Aerodynamic coefficients | F1 table, filled by F2 and F3 tools offline | Established | A lookup costs 250 operations, a flow solution billions | Drag within 9% of wind-tunnel data on one capsule, and up to 23% off on one rocket drawn without its engine housings. 10% in lift slope (estimate). |
| Rarefied flow | F1 bridging | Established | The layer is crossed in seconds on entry | 10 to 15% in drag for Knudsen numbers of 0.01 to 1 (estimate) |
| Entry trajectory | F2 | Established | The player flies it | Peak load within 5% on five flights, 7% in the duration of a skip |
| Stagnation heating | F2 | Established | A correlation costs one square root | 10% at the peak and up to 25% in total heat, each from one flight |
| Heating over the body | F1 ratios per zone | Established and Tuned | 16 zones are enough to place tiles and find the hot spot | About 30% away from the stagnation region (estimate) |
| Heat shield, in depth | F2, 24 cells per zone | Established | The bondline peaks minutes after the heating ends, which a steady model can't show | 20% in recession |
| Parachutes | F2 with an opening-load factor | Established | The opening load decides survival | 5% on one independent flight. For reefed ringsails 5 to 12% on average, and −29 to +44% on single drops |
| Blackout | F1 table | Established peak, Tuned at the antenna | The player needs to know when it starts and ends | A factor of 2 or more in electron density, or 5 to 15 s in time (estimate) |
| Breakup and demise | F2 per fragment | Tuned | Debris footprints matter, fragment shapes don't | Breakup altitude within 5 km (estimate) |
| Light at entry | F1 | Fitted to one computed flight, Tuned behind the body and on other worlds | The picture has to follow the heating | A factor of 2 to 3 in brightness at the Earth |
| Sonic boom | F1 | Established, one number fitted | A crew that waits for a capsule hears it before it lands | A factor of 1.4 for a capsule, 2 to 3 for a climbing rocket |

Left out: unsteady buffet as a computed flow (document 03 gets a buffet pressure table), ice accretion, flow between separating bodies beyond a drag factor, and distortion of light by the shock layer. As a result, two vehicles closer than one diameter disturb each other only through the neighbor table in AER-M10.

## 3. Models: atmospheres and weather

Every atmosphere model returns density $\rho$ (kg/m³), temperature $T$ (K), pressure $p$ (Pa), sound speed $a=\sqrt{\gamma RT/M}$ (m/s), mean molar mass $M$ (kg/mol) and wind $\mathbf w$ (m/s, body-fixed). $R$ is the molar gas constant, $\gamma$ the ratio of specific heats, and $z$ the height in meters above a reference surface: the ellipsoid of document 01 on Earth, the areoid (Mars's sea level) on Mars, the mean radius on Venus and Titan, and the 1 bar level on the giant planets.

**Seeded fields.** All weather, wind and random departures in density come from one function. It takes a process name, a place and a time and returns a number with mean 0 and spread 1, normally distributed. It reads nothing else and changes nothing, so any part of the game may call it, and warp, replays and repeated visits always get the same answer. Points of a regular lattice each hold a unit normal draw $n_k$ from the counter-based generator of foundations section 8, keyed by campaign seed, process, body and lattice point. The lattice has spacing $L$ along the three body-fixed axes (for the place on the reference sphere), $\tau$ in time and, where a model names it, $D$ in height. Between lattice points

$$N=\frac{\sum_kw_kn_k}{\sqrt{\sum_kw_k^2}},\qquad w_k=\prod_js_{k,j},\qquad s=u^2(3-2u)\ \text{or}\ 1-u^2(3-2u)$$

with $u$ the fractional position between the two lattice points in each dimension $j$. The square root keeps the spread at exactly 1 everywhere. Values half a spacing apart correlate at 0.68, one spacing apart at 0.21, and 1.5 apart at 0.01. A call uses 16 draws, or 32 with height, which is about 450 or 900 operations.

### AER-M1. Earth from the ground to 120 km

**F1, Established.** The model is the US Standard Atmosphere 1976 [1]. Below 86 km it uses geopotential height $h=r_0z/(r_0+z)$ with $r_0=6\,356\,766$ m. In the layer with base $h_b$, base temperature $T_b$, base pressure $p_b$ and gradient $L_b$ (K/m):

$$T=T_b+L_b(h-h_b),\qquad p=p_b\left(\frac{T_b}{T}\right)^{g_0M_0/(R^*L_b)}\ \text{or}\ \ p=p_b\,e^{-g_0M_0(h-h_b)/(R^*T_b)}\ \text{when}\ L_b=0 .$$

The standard fixes $M_0=28.9644$ kg/kmol and $R^*=8314.32$ J/(kmol K). Use those here instead of the shared gas constant, or the tabulated pressures won't come out. The ground values are 288.15 K and 101,325 Pa.

| Layer base $h_b$, km | 0 | 11 | 20 | 32 | 47 | 51 | 71 |
|---|---|---|---|---|---|---|---|
| Gradient, K/km | −6.5 | 0 | 1.0 | 2.8 | 0 | −2.8 | −2.0 |

From 86 to 120 km, interpolate $\ln\rho$ and $T$ linearly in the table below and use $\gamma=1.4$ and $R/M=287.05$ J/(kg K) for the sound speed.

| $z$, km | 86 | 90 | 95 | 100 | 105 | 110 | 115 | 120 |
|---|---|---|---|---|---|---|---|---|
| $\rho$, kg/m³ | 6.958e−6 | 3.416e−6 | 1.393e−6 | 5.604e−7 | 2.325e−7 | 9.708e−8 | 4.289e−8 | 2.222e−8 |
| $T$, K | 186.87 | 186.87 | 188.42 | 195.08 | 208.84 | 240.0 | 300.0 | 360.0 |

The densities at 90, 100, 110 and 120 km agree with one copy of the standard's table [41], and those at 95, 105 and 115 km and every temperature from 90 km up with another, within 0.5% [47]. The 86 km entry joins the layers above. The sound speed is up to 5% low near 120 km, where nothing depends on it.

**Water vapor** is published with the composition in ENV up to 11 km, because frost, fog and steam clouds need it. The vapor pressure at the ground is a site's usual relative humidity times the saturation pressure at the day's mean temperature: 0.75 for sea and coast, 0.30 for desert and 0.65 for other land and ice (Tuned). It is held through the day, so relative humidity rises at night, and it is capped at saturation, where fog or dew forms. Above the ground, vapor density falls as $e^{-z/2\,\mathrm{km}}$, the usual scale for a mean atmosphere (unconfirmed). Its effect on air density, below 1.5% on a hot coast, is left out.

**Real days differ.** Density is multiplied by $\exp(\sigma_\rho\xi-\tfrac12\sigma_\rho^2)$, with $\xi$ a seeded field of $L$ = 1,000 km, $D$ = 20 km and $\tau$ = 24 h. Above 100 km $\xi$ keeps its value at 100 km. $\sigma_\rho$ is linear between the heights below (all Tuned).

| Height, km | 0 | 30 | 60 | 80 | 90 | 100 and above |
|---|---|---|---|---|---|---|
| Earth | 1% | 3% | 8% | 12% | 15% | 15% |
| Mars | 3% | 10% | 20% | 27.5% | 31% | 35% |
| Other bodies | 5% | 5% | 5% | 5% | 5% | 5% |

For scale, the air Artemis I flew through was roughly 10% thinner than the standard [2]. A ground day hotter by $\Delta T_0$ adds $\Delta T_0(1-h/11\,\mathrm{km})$ below 11 km with pressure held, so a day 10 K hotter thins the air at the pad by 3.4%. $\Delta T_0$ is the day's mean air temperature at the site, from *Air at the site* in [THP-M8](06-thermal-and-power.md) or the site's own file, less the standard's value at that height. The daily swing given there is added at the ground and fades to nothing 1 km up (Tuned), so air, ground and frost agree.

### AER-M2. Earth thermosphere, 120 to 2,500 km

**F1, Established form.** Inputs are the daily solar radio flux $F$, its 81-day mean $\bar F$ (both in 10⁻²² W/(m² Hz)) and the geomagnetic index $K_p$, all from document 08.

Above 120 km the gases separate by weight. With the temperature profile of Bates, which the 1976 standard also uses, each gas has an exact solution (Walker's integral). For species $i$ with molar mass $M_i$, number density $n_{i,0}$ at $z_0=120$ km and thermal diffusion factor $\alpha_i$:

$$\zeta=\frac{(z-z_0)(r_0+z_0)}{r_0+z},\quad T=T_\infty-(T_\infty-T_0)e^{-s\zeta},\quad \gamma_i=\frac{M_ig_{120}}{sRT_\infty},\quad n_i=n_{i,0}\left(\frac{T_0}{T}\right)^{1+\alpha_i+\gamma_i}e^{-s\gamma_i\zeta}$$

$$\rho=\frac{1}{N_A}\sum_i n_iM_i,\qquad T_0=360\ \text{K},\quad s=1.875\times10^{-5}\ \text{m}^{-1},\quad g_{120}=g_0\left(\frac{r_0}{r_0+z_0}\right)^2 .$$

$N_A$ is Avogadro's number, $\zeta$ (m) a reduced height, $\gamma_i$ here a pure number, and $T_\infty$ the temperature the profile approaches at great height, called the exospheric temperature.

| Species | N₂ | O | O₂ | Ar | He |
|---|---|---|---|---|---|
| $n_{i,0}$, 1/m³ | 3.726e17 | 9.275e16 | 4.395e16 | 1.366e15 | 3.888e13 |
| $M_i$, g/mol | 28.0134 | 15.9994 | 31.9988 | 39.948 | 4.0026 |
| $\alpha_i$ | 0 | 0 | 0 | 0 | −0.40 |

Above 300 km add hydrogen at constant temperature: $n_H(z)=n_{H,500}\exp[-M_Hg_0(h(z)-h(500\,\mathrm{km}))/(RT_\infty)]$ with $M_H=1.008$ g/mol, $h$ the geopotential height, and $\log_{10}n_{H,500}=79.13-39.40\,\ell+5.5\,\ell^2$ in 1/m³, where $\ell=\log_{10}T_\infty$ (Jacchia's fit, equation A-26 of [62]). It matters only above 600 km in quiet years.

Solar activity sets $T_\infty$ (K) through the static models of Jacchia [3]:

$$T_c=379+3.24\,\bar F+1.3\,(F-\bar F),\qquad T_\infty=T_c\left[1+0.3\left(A+(B-A)\left|\cos\tfrac{\tau}{2}\right|^{3}\right)\right]+28K_p+0.03\,e^{K_p}$$

$$A=\sin^{2.2}\tfrac{|\phi+\delta|}{2},\quad B=\cos^{2.2}\tfrac{|\phi-\delta|}{2},\quad \tau=H-37^\circ+6^\circ\sin(H+43^\circ)$$

$\phi$ is latitude, $\delta$ the Sun's declination, $H$ the Sun's hour angle, and $\tau$ is wrapped to ±180°. $K_p$ is that of the 3-hour interval that ended 6 hours earlier, because the upper air lags the magnetic storm. Jacchia found a lag of 6.7 hours. All coefficients agree with equations 14 and 16 to 18 of his report [3]. A seasonal factor multiplies density: $1+w_s\big[0.12\cos\!\big(4\pi\frac{d-105}{365.25}\big)+0.08\cos\!\big(2\pi\frac{d-20}{365.25}\big)\big]$, with $d$ the day of the year (Tuned to maxima in April and October and a July minimum). The weight $w_s$ rises linearly from 0 at 120 km to 1 at 200 km, so that density joins the table of AER-M1 without a jump.

At $T_\infty=1000$ K the closed form matches the 1976 table to 1.6% or better from 150 to 1,000 km (AER-V2). AER-V3 compares it, with Jacchia's temperature, against tables of an independent model, JB-2006, in the European space environment standard [4]. Typical densities at 400 km are 5.5e−13 kg/m³ when quiet ($F$ = 70, $K_p$ = 1), 3.0e−12 at moderate activity (140, 3) and 9.2e−12 when active (230, 4).

Compared with NRLMSISE-00, the usual empirical model with thousands of coefficients, this form gives up local features such as the winter helium bulge.

**Validity.** 120 to 2,500 km and $T_\infty$ from 500 to 2,000 K, clamped outside. Above 2,500 km drag is zero. Solar sails need it that high: at 1,500 km a sail of 10 m²/kg still loses about 30 m of altitude a day, against 6 cm for a satellite of 0.02 m²/kg.

### AER-M3. Mars, Venus, Titan and the giant planets

**F1, evidence by body below.** Each atmosphere is a list of temperature and molar mass against height. At load time the game integrates the hydrostatic equation once on a 250 m grid with the trapezoid rule and stores $\ln\rho$, $\ln p$ and $T$:

$$\frac{d\ln p}{dz}=-\frac{M\,g_e}{Z\,R\,T},\qquad \rho=\frac{pM}{ZRT},\qquad g_e=\frac{\mu}{r^2}\left[1-\tfrac32J_2\frac{a_e^2}{r^2}(3\sin^2\phi-1)\right]-\omega_b^2\,r\cos^2\phi$$

$g_e$ is the gravity that air turning with the planet feels at latitude $\phi$, with $r=r_b+z$, $r_b$ the radius of the reference surface at that latitude (m), $\mu$ the body's gravitational parameter (m³/s²), $a_e$ its equatorial radius (m), $J_2$ its oblateness and $\omega_b$ its spin (rad/s). Tables are built per latitude band. Spin and oblateness take 7% off gravity at Jupiter's equator and 13% off at Saturn's, but less than 1% on Mars. $Z$ is the compressibility, which is 1 except on Titan, where $Z=1-0.034\,e^{-z/15\,\mathrm{km}}$ (Tuned to the surface density). Interpolate $\ln\rho$ and $T$ linearly. Above the table top, density continues with the last scale height and $T$ stays constant. On Mars that top is 150 km, so long-term decay of low Mars orbits is only good to about a factor of 3 (estimate).

| Mars, km | −8 | 0 | 5 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100, 110 | 120 | 150 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| $T$, K | 234 | 214 | 210 | 205 | 188.3 | 175 | 162.4 | 152.2 | 144.2 | 139.5 | 139 | 139 | 139 | 136 | 190 |
| Added in a full global dust storm, K (Tuned) | 0 | 0 | 8 | 14 | 24 | 30 | 30 | 26 | 20 | 14 | 8 | 4 | 0 | 0 | 0 |

| Venus, km | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 120, 150 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| $T$, K | 735.3 | 658.2 | 580.7 | 496.9 | 417.6 | 350.5 | 262.8 | 229.8 | 197.1 | 169.4 | 175.4 | 170 |

| Titan, km | 0 | 5 | 10 | 20 | 30 | 44 | 55 | 60 | 70 | 80 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $T$, K | 93.65 | 88.5 | 84 | 76.5 | 72.2 | 70.43 | 72 | 76 | 100 | 122 | 146 |

| Titan, km (continued) | 120 | 150 | 200 | 250 | 300 | 400 | 490 | 600 | 800, 1,300 |
|---|---|---|---|---|---|---|---|---|---|
| $T$, K | 158 | 170 | 178 | 186 | 182 | 165 | 152 | 165 | 170 |

| Body | Pressure at $z=0$ | $M$, g/mol | $\gamma$ | Where the profile comes from |
|---|---|---|---|---|
| Mars | $p_0(L_s)$ below | 43.49 | 1.33 | The international reference mean for northern summer, from memory (unconfirmed) |
| Venus | 92.1 bar | 43.45 | 1.20 | Surface pressure and density from the summary of the Venus International Reference Atmosphere [5]. Upper values from memory (unconfirmed). |
| Titan | 1,467 hPa | 27.25 at the ground, 27.35 at 5 km, 27.5 at 10 km, 27.75 at 20 km, 27.84 from 30 km | 1.40 | Surface values and the 170 K upper mean from the Huygens probe [6]. The rest unconfirmed. |

The shipped Mars tables are extracted offline from a published climate model, either the Mars Climate Database [7] or Mars-GRAM [8], by season, latitude band and dust load. The single profile above is the fallback and the one used in the checks.

**Mars seasons and terrain.** A quarter to a third of the air freezes onto the winter pole each year. Pressure at the areoid follows the record of Viking Lander 1, which stood at −3.63 km, moved up by one factor: $p_0(L_s)=0.720\,p_{VL1}(L_s)$. $L_s$ is solar longitude, 0° at the northern spring equinox. The result runs from 497 to 648 Pa. The 6.36 mbar in the shared constants is a headline value and is not used here.

| $L_s$, degrees | 0 | 30 | 60 | 90 | 120 | 150 | 180 | 210 | 240 | 270 | 300 | 330 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| $p_{VL1}$, Pa (from memory of the published curve [9], unconfirmed) | 765 | 795 | 790 | 740 | 690 | 690 | 755 | 850 | 900 | 880 | 830 | 785 |

A site at +2 km has 17% less pressure than the areoid, and one at −4.5 km has 49% more.

**Mars dust.** Optical depth $\tau_d$ follows four states. The whole list of storms, with start, region and peak, is drawn once from the campaign seed, so a query is a lookup by place and time. One day here is one Martian day, or sol.

| State | $\tau_d$ | Leaves when |
|---|---|---|
| Clear | 0.3 for $L_s$ 0–180°, 0.6 otherwise | A regional storm starts with probability 0.01 per sol for $L_s$ 180–330° |
| Regional storm | Rises to 1.5 over 5 sols within one region of 60° × 40° | After 15 sols it decays, or with probability 0.25 per storm it goes global |
| Global storm | Rises over 10 sols to a peak drawn from 3 to 9, mean 5 | After 20 sols it decays |
| Decay | Falls by a factor $e$ every 40 sols | $\tau_d$ is within 0.1 of clear |

The rates are Tuned. They give 1.2 regional storms a Mars year and one global storm in 3.2 Mars years. The dust row of the temperature table is added in proportion to $\min(\tau_d/5,1)$. The warmed air swells: at $L_s$ 260°, density at 60 km goes from 3.3e−5 to 6.4e−5 kg/m³ while density at the surface stays the same. Entry starts higher, and an aerobraking pass can lose twice the planned speed. ENV carries $\tau_d$ and a dust fall rate of 0.0056 $\tau_d$ of a level surface covered per sol, the figure used in document 06.

**Giant planets.** There is no surface. The table runs from 100 bar to the exobase, and $z$ is height above the 1 bar level, an ellipsoid with the radii below. Because temperature is given against pressure, integrate $dz=-\frac{RT}{Mg_e}\,d\ln p$ from 1 bar up and down with the midpoint rule in steps of 0.05 in $\ln p$. $T$ is linear in $\ln p$ between the points above 1 bar and $T=T_1(p/1\,\mathrm{bar})^{0.30}$ below it. Use the hydrogen constants of AER-M9 for viscosity.

| Planet | Equatorial and polar radius at 1 bar, km | $T_1$ at 1 bar, K | Tropopause | 1 mbar, K | Exosphere | $M$, g/mol | $\gamma$ |
|---|---|---|---|---|---|---|---|
| Jupiter | 71,492 and 66,854 | 166 | 110 K at 140 mbar | table below | 900 K above 1 nbar | 2.35 | 1.5 |
| Saturn | 60,268 and 54,364 | 134 | 84 K at 80 mbar | 140 | 400 K above 1 nbar | 2.07 | 1.5 |
| Uranus | 25,559 and 24,973 | 76 | 53 K at 100 mbar | 110 | 800 K above 0.1 nbar | 2.64 | 1.6 |
| Neptune | 24,764 and 24,341 | 72 | 52 K at 100 mbar | 130 | 750 K above 0.1 nbar | 2.6 | 1.6 |

| Jupiter, bar | 7.5e−2 | 2.6e−2 | 1.1e−2 | 3.0e−3 | 8.9e−4 | 1.2e−4 | 1.6e−5 | 2.1e−6 | 4.4e−7 | 1.5e−7 | 7.2e−8 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $T$, K | 112.4 | 136.9 | 160.1 | 153.6 | 168.9 | 160.4 | 163.2 | 195.9 | 210.8 | 381.9 | 527.8 |

Jupiter's second table and its molar mass, which includes methane and ammonia, were measured by the Galileo probe [36]. The shared constants list 2.22 g/mol as a headline value. All other points and the polar radii are from memory (unconfirmed), the straight lines between them are Tuned, and $\gamma$ is computed for hydrogen with rotation included.

### AER-M4. Bodies with almost no air

**F0, Established.** The Moon, Mercury, Ceres and most moons have gas so thin that molecules don't collide. Drag is zero. Pluto and Triton hold about 1 Pa and Io about 1 mPa on its day side (unconfirmed). They use AER-M3 with $M=28$, 28 and 64 g/mol and these temperature nodes: Triton 1.4 Pa, 38 K at 0 km and 50 K from 25 km up; Pluto 1.1 Pa, 40 K at 0, 100 K at 25 km, 70 K at 1,200 km; Io 1 mPa, 110 K at 0 and 250 K from 50 km (Tuned). A circular orbit meets the 0.01 Pa limit of Coast at 177 km at Triton and 422 km at Pluto.

### AER-M5. Wind, gusts and turbulence

**F1 mean wind, Measured near three launch sites and Tuned elsewhere. F2 turbulence, Tuned.** State: 6 turbulence values and 1 seed per vehicle. The mean wind of the table below is zonal (eastward positive). The random part has an eastward and a northward component, each a seeded field with $L$ = 1,000 km, $D$ = 10 km and $\tau$ = 24 h, on Earth 48 h.

| Body | Mean zonal wind, m/s | Random part of each component, 1σ |
|---|---|---|
| Earth, far from the sites below | $10+U_j\exp[-((z-12\,\mathrm{km})/5\,\mathrm{km})^2]\exp[-((\lvert\phi\rvert-40^\circ)/15^\circ)^2]$ above 2 km, $U_j=45$ in local winter and 20 in summer | 40% of the mean, at least 5 m/s |
| Mars | 10 near the ground, rising linearly to 60 at 40 km and constant above. Half as strong and westward in local summer. | 40% |
| Venus | Westward: 1 at the ground, 20 at 20 km, 60 at 50 km, 100 at 65 km, 0 at 100 km | 10% |
| Titan | Eastward: 1 at the ground, 30 at 60 km, 5 at 75 km, 120 at 120 km | 20% |
| Jupiter, Saturn, Uranus, Neptune | 100, 400, −100 and −350 at the equator, constant with depth | 10% |

These profiles are simplified and unconfirmed.

**Winds at the launch sites.** Cape Canaveral, Kourou and Kodiak have tables in `oracles/seat/winds`, made from about 20,000 balloon soundings each from 1991 to 2020 [55]. A table gives the mean and the spread (1σ) of the eastward and of the northward wind for each month, from the ground to 30 km. Values are linear between the middles of the months and between heights, and the highest row holds above 30 km. The game uses the rows from 2 km up, with their spread. Below 2 km the rule for the wind near the ground holds here too, because the launch rules look at that wind, and the table gives it only a direction. The lower rows also serve for replays of real flights. A site's table counts in full within 500 km and fades linearly to nothing at 2,500 km (Tuned). With $w_i$ these weights, the wind is $\sum w_iX_i+(1-\sum w_i)X_0$, with $X_0$ the formula. Where the weights add up to more than 1, it is $\sum w_iX_i/\sum w_i$. The spreads mix the same way.

| At 12 km, m/s | January: mean east, north | 95% of days stay below | July: mean east, north | 95% of days stay below |
|---|---|---|---|---|
| Cape Canaveral | 41, 5 | 70 | −3, −3 | 22 |
| Kourou | 10, 6 | 30 | −4, −1 | 18 |
| Kodiak | 11, 7 | 33 | 8, −1 | 35 |

The formula knows none of the sites' summers. For Cape Canaveral in July it gives 21 m/s eastward at 12 km, where the air on average drifts slowly westward. The timing of the random part is measured too. The wind that a field gives keeps correlations of 0.90, 0.68 and 0.21 after 12, 24 and 48 hours. Between 5 and 12 km the soundings give 0.77, 0.60 and 0.34 at Cape Canaveral, 0.68, 0.53 and 0.27 at Kourou, and 0.74, 0.52 and 0.33 at Kodiak ([table](../../oracles/seat/winds/memory.csv)). Between heights 5 km apart the field gives 0.68, and the soundings 0.55 to 0.79 at Cape Canaveral and Kodiak. Over Kourou the trade wind says little about the wind above it: 0 to 0.12 between 5 and 10 km, and 0.27 to 0.45 between 10 and 15 km. The field makes the wind there change too gently with height.

**Near the ground** on Earth and Mars, wind falls with height above ground $z_g$ as $u=u_{18}(z_g/18.3\,\mathrm m)^{0.14}$, where $u_{18}$ is the wind at 18.3 m from AER-M6. At a launch site it blows in the direction that the table's row for 0.5 km gives with its random part, and elsewhere in the direction of the wind at 2 km. This law holds up to 0.5 km, and from there to 2 km the wind changes linearly into the value that the table or the formula has at 2 km, random part included. Surface gusts reach 1.4 times the mean. On Mars a dust devil crosses a site about once in 100 sols with a 25 m/s gust (Tuned), which cleans solar panels in document 06.

**Two launch days.** On July 16, 1969, when Apollo 11 left, the strongest wind near maximum dynamic pressure was 9.6 m/s from 297° at 11.4 km [43]. In the table for July, 47% of days have less wind there, so it was an ordinary day. Apollo 9, on March 3 of that year, met 76.2 m/s from 264° at 11.7 km [43]. About one March day in 100 is windier.

**Ascent gust.** One gust with a $\tfrac12(1-\cos)$ shape, 300 m from edge to edge, occurs at a height drawn between 4 and 16 km for each site and hour. Its peak is the specification's value for severe turbulence at that height and a half-width of 150 m [10], linear between: 8.1, 9.2, 9.8, 9.3, 8.0, 5.7 and 3.7 m/s at 4, 6, 8, 10, 12, 14 and 16 km.

**Turbulence** is filtered noise of the Dryden form [11]. For each axis, with airspeed $V$, step $\Delta t$, scale $L$ and unit normal draws $n_k$ keyed by serial number and step time:

$$u_{k+1}=e^{-V\Delta t/L}\,u_k+\sigma\sqrt{1-e^{-2V\Delta t/L}}\;n_k$$

$L=533$ m (1,750 ft) and $\sigma=1.5$, 3 and 6.4 m/s for light, moderate and severe turbulence above 600 m. Below that the vertical axis uses $L=z_g$ and $\sigma=0.1\,u_{18}$.

### AER-M6. Launch weather, lightning and sea state

**F1. Rules Established, weather Tuned.** No state: every quantity is a function of place and time. The same cloud field serves the launch rules, the optical sensors and the renderer.

**What the sky is doing.** Two ranks decide it, each made of a broad seeded field ($L$ = 1,000 km, $\tau$ = 48 h) and a fine one. The convection rank is $C=(N_1+N_2)/\sqrt2$, with $N_2$ at 20 km and 2 h. The layer rank $S$ is built the same way from its own two fields, the fine one at 200 km and 6 h. With $\Phi^{-1}$ the inverse of the normal distribution, the first line that holds gives the state:

1. Thunderstorm overhead if $C>\Phi^{-1}(1-p_T)$.
2. Layered cloud if $S>\Phi^{-1}(1-p_L)$.
3. Cumulus if $C>\Phi^{-1}(1-p_T-p_C)$.
4. Fair.

| Region and time | $p_T$ | $p_C$ | $p_L$ |
|---|---|---|---|
| Tropical and subtropical coast such as Florida, summer, 12 to 20 h local time | 0.07 | 0.35 | 0.15 |
| The same coast at other times, tropical ocean | 0.01 | 0.20 | 0.15 |
| Desert | 0.002 | 0.09 | 0.08 |
| Middle latitudes, land and sea | 0.01 | 0.20 | 0.45 |
| Polar, beyond 65° | 0 | 0.05 | 0.55 |

The row follows from latitude and from the surface class in the terrain tiles of [SRF-M1](09-surface-contact-and-landing.md#srf-m1-terrain): sea, coast, desert, ice or other land. Shares blend linearly over 3 hours of local time and 5° of latitude, and a site file may replace them. "Thunderstorm within 18.5 km" is found by asking the field at 27 points on rings of 6, 12 and 18.5 km. In a Florida summer afternoon that gives a storm overhead 7% of the time and one within 18.5 km 29% of the time, against 1% and 6% at other times.

| State | Cloud cover | Base, km | Top, km | Field at the ground, V/m | Field in cloud, kV/m | Wind factor |
|---|---|---|---|---|---|---|
| Fair | 0.05 | none | none | 130 | 0 | 1 |
| Cumulus | 0.2 to 0.6 | 1 | 3 to 7 | 500 | 5 | 1 |
| Layered cloud | 0.7 to 1 | 5 | 6 to 8, so 1 to 3 km thick | 1,000 | 10 | 1.3 |
| Thunderstorm within 18.5 km | as found overhead | as found | as found | 2,500 | 30 | 1.5 |
| Thunderstorm overhead | 1 | 1 | 12 to 15 | 6,000 | 80 | 3 |

Inside a range, the value rises linearly with the rank within the state's share. All values are Tuned. Detail finer than 5 km is the renderer's, provided its mean cover over 20 km equals this one. Cells grow and fade in place and don't drift with the wind, which is a simplification. Venus has unbroken cloud from 48 to 70 km, Titan is covered in haze, and the giant planets have unbroken cloud with tops near 0.5 bar (unconfirmed). Mars has dust instead.

Wind $u_{18}$ is $4e^{0.5N}$ m/s times the wind factor, with $N$ a seeded field of 300 km and 6 h. The freezing level is at 4.5 km in local summer and 3 km in winter up to 35° latitude, falling linearly to 1.5 and 0 km at 70° (Tuned).

The default rules are the ones NASA published for Falcon 9 with Crew Dragon [12]. NASA's general lightning standard is NASA-STD-4010 [13].

| Rule | No launch if |
|---|---|
| Ground wind | Sustained wind at 49 m (162 ft) is above 13.4 m/s (30 mph) |
| Upper wind | Predicted load exceeds the vehicle's limit, found by flying the day's wind through AER-M8 |
| Lightning | Any within 18.5 km (10 nautical miles) in the last 30 min |
| Thunderstorm or attached anvil cloud | Within 18.5 km |
| Debris cloud from a storm | Within 5.6 km (3 nautical miles) |
| Electric field | Above 1,500 V/m in size within 9.3 km (5 nautical miles) in the last 15 min |
| Thick cloud layer | The path crosses a layer over 1,370 m (4,500 ft) thick that reaches freezing temperatures |
| Cumulus | Within 18.5 km with tops above the freezing level. The real rule grades distance by top temperature. |
| Downrange | Wind, waves, lightning or rain beyond the abort limits in the splashdown zones |

**If the player launches anyway,** the rocket and its exhaust act as a long conductor and can start a strike in a field that would not make lightning by itself, as happened to Apollo 12. Exposure adds up as $X=\int(E/E_0)^3\,dt/t_0$, with $E$ the field in cloud on the flight path, $E_0=50$ kV/m and $t_0=5$ s. The strike comes when $X$ passes a threshold that the campaign seed fixes for that site and hour, from a unit exponential distribution (Tuned). It goes to document 10 as event F31 with a peak current from a log-normal distribution with median 30 kA (Tuned).

**Sea state** at splashdown and recovery sites follows the wind $U$ (m/s), the mean of $u_{18}$ at five times over the last 12 hours: significant wave height $H_s=0.21\,U^2/g_0$ plus a 1 m swell added in quadrature, peak period $7.2\,U/g_0$ seconds, and root-mean-square wave slope $\sqrt{0.003+0.005\,U}$. Height and period are those of a fully developed sea by Pierson and Moskowitz, whose wind is measured at 19.5 m [14]. The swell is Tuned and the slope law is from memory (unconfirmed).

## 4. Models: aerodynamic forces

Shared definitions. The air-relative velocity is $\mathbf V=\mathbf v-\boldsymbol\omega_b\times\mathbf r-\mathbf w$, with $\mathbf v$ and $\mathbf r$ inertial, $\boldsymbol\omega_b$ the spin of the body and $\mathbf w$ the wind. Dynamic pressure is $q=\tfrac12\rho V^2$ and Mach number $Ma=V/a$. The reference length $d$ is the largest body diameter and the reference area is $S=\pi d^2/4$. The angle between $\mathbf V$ and the vehicle axis is $\alpha_T$, and a roll angle $\varphi$ says which side faces the wind. $C_A$ is the axial coefficient (positive aft) and $C_N$ the normal one. The model writes one FORCE entry, force $qSC$ and moment $qSd\,C_m$ about the vehicle reference point.

### AER-M7. How any player-built shape gets its coefficients

**F1 in flight, filled by F2 and F3 tools. Established.** A vehicle is a list of axisymmetric segments (cones, ogives, cylinders, flares, boat-tails, spherical caps), lifting surfaces (trapezoids), parallel bodies, protuberances and nozzles. Three sources fill its table, each replacing the last when it is ready.

1. **Build-up (AER-M8, M10, M11), at once.** Closed-form sums, under 50 ms on one core for a full table.
2. **Panel run (AER-M9), in the background.** Up to 4,000 surface panels, for Mach 5 and above and for free-molecular flow. A few seconds.
3. **Correction ratios.** For library shapes (blunt capsules, a winged orbiter, a booster with legs, grid fins) we ship the ratio of better data to the build-up. Published wind-tunnel data comes first, and our own offline flow solutions fill the gaps. Every entry is labeled with its origin. The first entry, for blunt capsules, is in AER-M8 with the rule for using it. A library shape without an entry yet uses 1, which leaves the errors of section 2. A player's shape uses the ratio of the nearest library shape, limited to 0.8 to 1.25.

| Table | Axes | Size, 32-bit values |
|---|---|---|
| Body, one per configuration, up to 12 configurations | 24 Mach × 19 $\alpha_T$ × 8 $\varphi$ × 6 coefficients | 88 kB |
| Each control effector | 24 Mach × 9 $\alpha_T$ × 7 deflections × 3 coefficients | 18 kB |
| Free-molecular | 3 speed ratios × 19 $\alpha_T$ × 8 $\varphi$ × 6 coefficients × 2 wall terms | 22 kB |
| Per segment, for loads in document 03 | 24 Mach × 24 segments × 3: slope of normal force, surface pressure coefficient at zero angle, its slope with angle | 7 kB |

Mach points: 0, 0.4, 0.6, 0.8, 0.9, 0.95, 1.0, 1.05, 1.1, 1.2, 1.4, 1.6, 2, 2.5, 3, 4, 5, 6, 8, 10, 15, 20, 25, 30. Angle points: 0, 2, 4, 6, 8, 10, 15, 20, 25, 30, 40, 50, 60, 75, 90, 110, 130, 155, 180°. Interpolate linearly on each axis and hold the last value beyond Mach 30. Tables are computed once and stored with the save.

### AER-M8. Component build-up, Mach 0 to 5

**F2, Established.** The axial coefficient is the sum of friction, forebody pressure, base, fins and protuberances. Corrections taken from offline solutions multiply the sum.

**Friction.** With $Re=\rho VL/\mu_a$ on body length $L$, viscosity in air $\mu_a=1.458\times10^{-6}\,T^{1.5}/(T+110.4)$ Pa s, and fineness $f=L/d$:

$$C_f=\frac{0.455}{(\log_{10}Re)^{2.58}(1+0.144\,Ma^2)^{0.65}},\qquad C_{A,f}=C_f\frac{S_{wet}}{S}\left(1+\frac{60}{f^3}+0.0025f\right)$$

Below $Re=5\times10^5$ use $C_f=1.328/\sqrt{Re}$. The bracket applies only below Mach 1.

**Nose, shoulder and flare pressure.** Each forward-facing segment is replaced by the cone with the same end radii, of half angle $\theta$. From Mach 1.5 up its pressure coefficient is the exact cone solution: the editor integrates the Taylor–Maccoll equations in 200 steps for each trial shock angle, scans 80 angles for a sign change and bisects 40 times. A fit serves the live preview up to Mach 3, where it stays within 7.4% of the exact value for half angles of 5 to 30° (AER-V11):

$$C_{p,c}=\left(0.083+\frac{0.096}{Ma^2}\right)\left(\frac{\theta}{10^\circ}\right)^{1.69}$$

If no attached shock exists, use $C_{p,max}\sin^2\theta$ from AER-M9. The segment adds $C_{p,c}\,\Delta A/S$, with $\Delta A$ its change of cross-section. Below Mach 0.7 forebody pressure drag is zero for slender bodies. Between Mach 0.7 and 1.5 it is the value at Mach 1.5 times a measured ratio, linear between the entries (AER-V48). Rear-facing segments use base pressure scaled by $\min(\theta/15^\circ,1)$.

| Mach | 0.7 | 0.8 | 0.9 | 0.95 | 1.0 | 1.05 | 1.1 | 1.2 | 1.4 | 1.5 |
|---|---|---|---|---|---|---|---|---|---|---|
| Ratio to Mach 1.5 | 0 | 0.18 | 0.35 | 0.66 | 0.97 | 1.41 | 1.37 | 1.22 | 1.06 | 1 |

The ratios come from free flights of a cone three diameters long [56]. The same report compares noses of that length by shape, and the editor multiplies the cone's drag by the row that fits the drawn nose. Other lengths use the same factors (Tuned). Near the speed of sound the von Kármán and the half-power nose have the least drag.

| Drag of the nose over that of a cone, Mach | 0.8 | 0.9 | 0.95 | 1.0 | 1.05 | 1.1 | 1.2 | 1.4 | 1.6 | 2 and above |
|---|---|---|---|---|---|---|---|---|---|---|
| Parabola or tangent ogive | 0 | 0 | 0 | 0.41 | 0.56 | 0.71 | 0.86 | 0.92 | 0.99 | 1.07 |
| Radius as length to the power ¾ | 0 | 0.30 | 0.67 | 0.91 | 0.75 | 0.70 | 0.78 | 0.81 | 0.83 | 0.80 |
| Radius as length to the power ½ | 0 | 0 | 0.13 | 0.50 | 0.39 | 0.39 | 0.59 | 0.72 | 0.81 | 0.90 |
| Von Kármán | 0 | 0 | 0.07 | 0.20 | 0.36 | 0.45 | 0.56 | 0.72 | 0.83 | 0.81 |
| Half ellipsoid | 0 | 0 | 0 | 0.20 | 0.40 | 0.60 | 0.80 | 1.23 | 1.41 | 1.58 |

The tables are in `oracles/seat/nose_drag.csv`. The report starts the ellipsoid at Mach 1.2, and its values below that are Tuned.

**Base.** With base area $A_b$ and no engine firing,

$$C_{A,b}=\frac{A_b}{S}\times\begin{cases}0.12+0.13\,Ma^2 & Ma<1\\ 0.25/Ma & Ma\ge1\end{cases}\qquad\text{and never more than }\frac{A_b}{S}\,\frac{2}{\gamma Ma^2}.$$

This is a common missile-design correlation, taken from a university's course slides [48]. With engines firing, AER-M11 replaces it.

**Blunt bodies.** Where the forebody is a shallow cap or a cone steeper than 45°, forebody and base combine into one law. $C_{D,N}$ is the drag coefficient from the panel run at $C_{p,max}=1.90$:

$$C_D(Ma)=C_{D,N}\,\frac{C_{p,max}(Ma)}{1.90}+\frac{0.25}{Ma}\quad(Ma\ge1.2),\qquad 1.05\ \text{below Mach 0.9 (Tuned)},\ \text{linear between.}$$

Scale the panel table's other coefficients by the same pressure ratio.

The correction ratio for capsules comes from the wind-tunnel drag of the Mercury capsule at zero angle, Mach 0.5 to 14 [49]. It multiplies $C_D$ and the table's other coefficients. Below Mach 1.2, where the law above is Tuned, it applies to every blunt capsule. From Mach 1.2 up it applies only to a cap and afterbody close to Mercury's, and other capsules use 1.

| Mach | up to 0.5 | 0.7 | 0.8 | 0.9 | 1.0 | 1.1 | 1.2 to 1.6 | 2 and above |
|---|---|---|---|---|---|---|---|---|
| Ratio | 0.97 | 1.05 | 1.10 | 1.17 | 1.09 | 1.01 | 0.93 | 0.94 |

The entries in section 8 use the law without this ratio. The panel values of $C_{D,N}$ are 1.52 for Mars Science Laboratory at 16°, 1.41 for Apollo at 20°, 1.68 for Pathfinder, 1.43 for Stardust, 1.48 for Huygens and 1.69 for the Mercury capsule at zero angle.

**Drag of fins.** Friction acts on both sides of a fin, with $C_f$ on its mean chord. Its shape adds, above Mach 1.2, the pressure drag of thin-wing theory for a double wedge, $\frac{4(t/c)^2}{\sqrt{Ma^2-1}}\,\frac{nA_f}{S}$, with $t/c$ its thickness over its chord. A fin with a blunt rear edge adds the base coefficient above on the area of that edge. Between Mach 0.9 and 1.2 the pressure drag rises linearly from zero (Tuned). Sweep lowers it and is left out. AER-V52 will check the fins.

**Normal force on bodies.** Slender-body theory plus the drag of the flow across the body:

$$C_N=\sum_{\text{segments}}\frac{A_2-A_1}{S}\,\sin2\alpha\cos\tfrac{\alpha}{2}+\eta\,C_{dc}\frac{A_p}{S}\sin^2\alpha$$

$A_1$ and $A_2$ are the areas at the front and back of a segment. Each term acts at $x_{cp}=x_1+(L_sA_2-V_s)/(A_2-A_1)$, with $x_1$ the front of the segment, $L_s$ its length and $V_s$ its volume. The second term acts at the centroid of the side-projected area $A_p$. $\eta$ is 0.7 for bodies shorter than 10 diameters and 0.8 otherwise. $C_{dc}$ is 1.2 where $Ma\sin\alpha$ is below 0.4, 1.8 at 1.0, and 1.3 above 3, linear between.

**Lifting surfaces.** For $n$ fins of exposed semispan $s_f$, mid-chord line length $l_m$, root and tip chords $c_r$ and $c_t$, and area $A_f$ each, on a body of radius $r_t$ (Barrowman's form, with $B=\sqrt{|1-Ma^2|}$):

$$C_{N\alpha}=\left(1+\frac{r_t}{s_f+r_t}\right)\frac{4n\,(s_f/d)^2}{1+\sqrt{1+\left(\dfrac{2B\,l_m}{c_r+c_t}\right)^2}}\ (Ma<0.8),\qquad C_{N\alpha}=\left(1+\frac{r_t}{s_f+r_t}\right)\frac{4}{B}\,\frac{nA_f}{2S}\ (Ma>1.4)$$

Between Mach 0.8 and 1.4, blend linearly and add a 15% peak at Mach 1.0 (Tuned). The center of pressure is at 25% of the mean chord below Mach 0.8 and 50% above 1.4. Wings swept more than 50° add leading-edge vortex lift of $\pi\sin^2\alpha\cos\alpha$ on their own area. Wings swept less than 30° stall at 15° and keep 0.7 of their peak lift beyond it (Tuned).

**Surface pressure for loads.** Document 03 needs the pressure on each segment and under each external panel. Both go into FORCE.

| Segment | $C_p$ at zero angle | Change with angle |
|---|---|---|
| Forward-facing cone or ogive | $C_{p,c}(Ma,\theta)$, with the transonic rise used for the nose | $\pm\,dC_{p,c}/d\theta$ per rad on the windward and leeward lines |
| Blunt face | $C_{p,max}\sin^2\theta$ | From the panel run |
| Cylinder, distance $x$ behind a shoulder of angle $\theta$ | $-C_s\min(\theta/15^\circ,1)\,e^{-x/d}$ | $+1.2\sin^2\alpha_T$ on the windward line |
| Rear-facing | $C_{pb}\min(\theta/15^\circ,1)$, with $C_{pb}$ from AER-M11 | 0 |

$C_s$ is 0.4 below Mach 0.6, 0.7 from Mach 0.8 to 1.0 and 0.2 at Mach 2, linear between, then falls as $1/Ma$. No value goes below vacuum, $-2/(\gamma Ma^2)$. $C_s$ and the angle term on the cylinder are Tuned.

The air under a panel or fairing leaks out through its vents and lags the outside. The vehicle description of document 03 lists the volume and vent area of every such space. For a cavity of volume $V_c$, vent area $A_v$ and temperature $T_c$, with $p_{hi}$ and $p_{lo}$ the larger and smaller of the cavity pressure $p_c$ and the pressure at the vent:

$$\frac{dp_c}{dt}=\mp0.6\,\frac{A_v}{V_c}\sqrt{\frac{RT_c}{M}}\;p_{hi}\,\psi\!\left(\frac{p_{lo}}{p_{hi}}\right),\qquad \psi(x)=\sqrt{\frac{2\gamma}{\gamma-1}\left(x^{2/\gamma}-x^{(\gamma+1)/\gamma}\right)}$$

$\psi$ stays at 0.685 for $x$ below 0.528. State: one value per cavity. When the outside pressure falls through 40 kPa at 1.5 kPa/s, the cavity lags by 2 Pa with 50 m of volume per vent area and by 0.94 kPa with 1,000 m.

**Regime blend.** Use the build-up below Mach 3, the panel result above Mach 5, and a linear blend between. **Validity:** $\alpha_T$ up to 30° for stability. Beyond that only the crossflow term matters and the error in $C_N$ grows to about 25% (estimate).

**A real launcher for comparison.** The maker of Atlas derived this axial coefficient of the Atlas–Centaur, on its cross-section of 7.29 m², from the measured acceleration of three flights [44]. The values are read from the report's figures.

| Mach | 0.3 | 0.6 | 0.8 | 0.9 | 1.0 | 1.1 | 1.3 | 1.5 | 2 | 2.5 | 3 | 4 | 5 | 6 | 8 to 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| $C_A$, engines running | 0.30 | 0.32 | 0.39 | 0.63 | 0.79 | 0.81 | 0.75 | 0.65 | 0.47 | 0.375 | 0.325 | 0.28 | 0.25 | 0.235 | 0.22 |
| Part of it from the base | 0.08 | 0.095 | 0.14 | 0.20 | 0.185 | 0.145 | 0.07 | 0.015 | −0.06 | −0.08 | −0.08 | −0.08 | −0.08 | −0.08 | −0.08 |

A push on the base that grows from zero at the pad to a probable 15 kN in vacuum comes on top. AER-V43 compares the build-up with this curve.

### AER-M9. Hypersonic, free-molecular and the flow in between

**F1 in flight, Established.** For each panel with outward normal $\hat{\mathbf n}$, the flow strikes at angle $\theta$, $\sin\theta=-\hat{\mathbf V}\cdot\hat{\mathbf n}$.

**Continuum (modified Newtonian).** $C_p=C_{p,max}\sin^2\theta$ where the panel faces the flow and 0 where it doesn't. $C_{p,max}$ is the stagnation value behind a normal shock:

$$C_{p,max}=\frac{2}{\gamma Ma^2}\left\{\left[\frac{(\gamma+1)^2Ma^2}{4\gamma Ma^2-2(\gamma-1)}\right]^{\frac{\gamma}{\gamma-1}}\frac{1-\gamma+2\gamma Ma^2}{\gamma+1}-1\right\}\qquad(\gamma=1.4)$$

That tends to 1.84. Hot, dissociated gas compresses more, so blend linearly from this value at Mach 8 to 1.90 at Mach 15 and above. For slender shapes (surface angle below 45°) use 2.0. On slender cones that reads up to 34% low (AER-V11). For every axisymmetric forward-facing segment with an attached shock, therefore add $(C_{p,c}-2\sin^2\theta)\,\Delta A/S$ to $C_A$, with $C_{p,c}$ the exact cone value of AER-M8 at every Mach number up to 30. The axial force of a slender nose is then exact at zero angle. Slender shapes that are not axisymmetric keep the panel error.

**Free-molecular.** With speed ratio $s=V/\sqrt{2RT/M}$, wall temperature $T_w$, accommodation coefficients $\sigma_n=\sigma_t=1$, and $x=s\sin\theta$:

$$C_p=\frac{1}{s^2}\left\{\left[\frac{2-\sigma_n}{\sqrt\pi}x+\frac{\sigma_n}{2}\sqrt{\frac{T_w}{T}}\right]e^{-x^2}+\left[(2-\sigma_n)\left(x^2+\tfrac12\right)+\frac{\sigma_n}{2}\sqrt{\frac{\pi T_w}{T}}\,x\right](1+\operatorname{erf}x)\right\}$$

$$C_\tau=\frac{\sigma_t\cos\theta}{\sqrt\pi\,s}\left[e^{-x^2}+\sqrt\pi\,x(1+\operatorname{erf}x)\right]$$

All panels count, including those facing away. Table rows are at $s=4$, 8 and 16. Every coefficient is exactly linear in $\sqrt{T_w/T}$, so the table stores its value for a cold wall and its slope. $T_w$ is the mean skin temperature from document 06 in Live and Fast, and 300 K in Coast and Campaign. A sphere at $s=8$ has a drag coefficient of $2.031+0.148\sqrt{T_w/T}$. Debris and satellites with no declared shape use 2.2.

**In between.** With mean free path $\lambda=\dfrac{\mu_a}{\rho}\sqrt{\dfrac{\pi M}{2RT}}$ and Knudsen number $Kn=\lambda/d$, with $C_c$ and $C_{fm}$ the continuum and free-molecular coefficients:

$$C=C_c+(C_{fm}-C_c)\sin^2\!\left[\pi\left(\tfrac38+\tfrac18\log_{10}Kn\right)\right],\qquad 10^{-3}<Kn<10$$

The form is in common use for capsules (from memory, unconfirmed), and NASA's particle simulations of Orion from Knudsen number 111 down to 0.0003 [15] are the data to tune it against. For a 4 m capsule on Earth the flow is continuum at 80 km, 30% of the way across at 100 km, and 99% free-molecular at 140 km. In other gases use $\mu_a=\mu_0(T/273)^{1.5}(273+T_s)/(T+T_s)$ with $\mu_0$ (Pa s) and $T_s$ (K) of 1.37e−5 and 222 for CO₂, 1.66e−5 and 107 for nitrogen (Titan), and 8.4e−6 and 97 for hydrogen (unconfirmed).

### AER-M10. Control surfaces, grid fins, damping and neighbors

**F1. Established for flaps, Tuned for grid fins, damping and neighbors.**

**Flaps and all-moving fins.** Below Mach 3 a flap with chord ratio $c_f/c$ and deflection $\delta_f$ (rad) adds $\Delta C_N=C_{N\alpha}\sqrt{c_f/c}\;\delta_f$ on its surface, acting at the flap's mid-chord above Mach 1.4 and at 40% of the surface chord below. Above Mach 5 the deflected panels go through AER-M9. Hinge moment is the flap's normal force times 0.25 of the flap chord, or 0.5 of it above Mach 1.4, and goes to LOAD.

**Grid fins.** A lattice fin works as a stack of small wings, so its lift slope hardly changes up to 25°. Near Mach 1 its cells choke and drag jumps. The table is Tuned to that behavior, until published wind-tunnel data such as [18] replaces it (AER-V38). Multiply both rows by frontal area over $S$.

| Mach | 0.6 | 0.8 | 0.95 | 1.1 | 1.3 | 1.6 | 2 | 3 | 5 |
|---|---|---|---|---|---|---|---|---|---|
| $C_{N\alpha}$ per rad, on frontal area | 4.0 | 3.9 | 3.0 | 2.6 | 3.2 | 3.8 | 3.6 | 2.8 | 2.0 |
| $C_A$, on frontal area | 0.25 | 0.35 | 0.70 | 0.80 | 0.65 | 0.50 | 0.42 | 0.36 | 0.33 |

**Damping.** For slender bodies, sum over the lift-producing parts at distance $x_i-x_{cg}$ from the center of mass:

$$C_{mq}+C_{m\dot\alpha}=-2\sum_i C_{N\alpha,i}\left(\frac{x_i-x_{cg}}{d}\right)^2,\qquad \text{moment}=qSd\,(C_{mq}+C_{m\dot\alpha})\,\frac{\omega d}{2V}$$

with $\omega$ the pitch rate (rad/s). Blunt capsules differ: below about Mach 3 the flow behind them pushes small oscillations instead of damping them. Use +0.10 at $\alpha_T<8^\circ$ and −0.20 beyond 15° for Mach 0.9 to 2.5, linear between, and −0.10 above Mach 4 and below Mach 0.7 (Tuned to give the 10 to 20° swing that capsules show before the drogue opens). Roll damping for fins is $C_{lp}=-4C_{N\alpha}(y_f/d)^2$, with $y_f$ the distance of the fin's mid-span from the axis and $C_{N\alpha}$ the slope for all $n$ fins from AER-M8. That slope counts the $n$ fins as $n/2$, because pitch uses only part of each. Roll uses all of them, so the factor is 4 where pitch has 2. The moment is $qSd\,C_{lp}\,\omega_xd/2V$ with $\omega_x$ the roll rate.

**Neighbors.** For parallel bodies within 0.5 diameters, multiply the summed drag by 1.1 below Mach 0.8, 1.25 at Mach 1.1 and 1.1 above Mach 2, linear between. A body in the wake of another within 5 diameters sees half the free dynamic pressure (both Tuned).

### AER-M11. Engine plumes and the vehicle's own flow

**F1. Established trends, Tuned values between test points.** Inputs come from PLUME: per engine the position, thrust $\mathcal T$, exit pressure $p_e$, exit radius (area $A_e$) and propellant class.

**Base force in ascent.** Base pressure is $p_b=\max(p+C_{pb}\,q,\;k_p\,p_e)$ with $C_{pb}=-(0.12+0.13Ma^2)$ below Mach 1 and $-0.25/Ma$ above it, and $k_p=0.03$ for four or more nozzles, 0.01 otherwise (Tuned). The axial force on the base is $-(p_b-p)(A_b-\sum A_e)$, positive aft, so it turns from drag into a small push once the plume is wide. $p_b$ goes into FORCE as the pressure on the base panel at the nozzle exits. When the engines face the wind it is $p+0.9\,k\,C_{p,max}\,q$, with $k$ from the table below and $C_{p,max}=1+Ma^2/4$ below Mach 1 (Tuned). [PRP-M3](02-propulsion.md#prp-m3-flow-separation) uses the previous step's value to find where the flow separates inside a nozzle, while thrust itself is measured from free-stream pressure. The exit areas are left out of the base force here, so no force is counted twice. When $p_e/p$ is above 100, fins lose lift by the factor $\max(0.4,\,1-0.15\log_{10}(p_e/100p))$ (Tuned).

**Base heating.** The base is one skin zone. It receives plume radiation of $E_p\,(p/101{,}325)^{0.3}$ with $E_p=200$ kW/m² for kerosene and solid propellant, 60 for methane, 45 for alcohol and for nitrogen tetroxide with hydrazines, and 30 for hydrogen. The value for alcohol and hydrazines is the kerosene value times the ratio of their emissivities, 0.22 to 1 ([PRP-M22](02-propulsion.md)). Clusters of four or more add 30 kW/m² of recirculating gas once $p_e/p>10$. All these numbers are Tuned guesses, to be replaced from the Saturn V flight evaluation (AER-V39). While engines fire into the wind, as in a booster's entry burn, multiply the convective heat to the base by 0.4 (Tuned).

**Flying engines first.** Take the normal force from AER-M8 with the body reversed. The axial coefficient with engines off, $C_{A,0}$, is that of a flat face: $0.9\,C_{p,max}(Ma)+0.25/Ma$ above Mach 1.2 and 0.9 below Mach 0.8, linear between (Tuned), plus friction, grid fins (AER-M10) and legs. For a booster of the Falcon 9 class with fins out and legs folded, on its own cross-section, use this table instead:

| Mach | 0 | 0.6 | 0.95 | 1.02 | 1.15 | 1.35 | 1.65 | 2.0 | 2.3 | 3.0 | 4.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $C_{A,0}$ | 0.95 | 1.07 | 1.52 | 1.62 | 1.92 | 2.22 | 2.44 | 2.52 | 2.58 | 2.38 | 2.32 |

Its shape from Mach 1 to 2.7 follows the webcasts of six flights. Its scale was set on one of them and contains the booster's unpublished mass ([booster recovery](missions/booster-recovery.md)).

**Firing into the wind.** The controlling number is the thrust coefficient $C_T=\mathcal T/(qS)$. The jet pushes the bow shock away and shields the face behind it, so drag nearly vanishes just when the engine lights. The total axial coefficient is $C_T+k\,C_{A,0}$. Above Mach 1.5:

| $C_T$ | 0 | 0.25 | 0.5 | 1 | 1.5 | 2 | 3 and above |
|---|---|---|---|---|---|---|---|
| $k$, nozzles near the center | 1 | 0.5 | 0.3 | 0.15 | 0.10 | 0.10 | 0.10 |
| $k$, nozzles near the edge | 1 | 1.0 | 0.9 | 0.7 | 0.35 | 0.10 | 0 |

A cluster is placed between the rows by $\lambda_n=\sum\mathcal T_ir_i/(\tfrac d2\sum\mathcal T_i)$, with $r_i$ the distance of firing nozzle $i$ from the axis: the center row up to 0.3, the edge row from 0.8, linear between (Tuned). One center and two outer engines at 0.72 of the radius give 0.48. Below Mach 1 use $k=\max(0,\,1-C_T/6)$, whose limit of 6 was set on one booster landing (a fit), and blend linearly from Mach 1 to 1.5.

A survey of wind-tunnel tests [19] anchors three points of the table: a central jet cuts drag to about a tenth, thrust dominates above $C_T\approx1.5$, and nozzles near the edge keep more drag up to $C_T\approx2$. Values between are Tuned. With $C_{A,0}=1.5$ and a central jet, the total falls from 1.50 with the engine off to 0.95 at $C_T=0.5$, so a weak burn slows a booster less than no burn at all. The booster reconstruction uses the subsonic rule at every speed, which changes its ignition altitude and peak loads by 0.2% or less against the full law.

### AER-M12. Parachutes

**F2, Established.** State per parachute: phase, stage, damage, and the time, speed and open share at the start of the stage.

The sequence is mortar or extraction, line stretch after $t_{ls}=\sqrt{2l/a_x}$ ($l$ is line length, $a_x$ the relative acceleration of canopy and vehicle), inflation, steady drag, then release or landing.

$$D_p=q\,S_0C_{D0}\,x,\qquad x=x_0+(x_1-x_0)\,C_x\,g(t),\qquad g=\min\!\left[1,\left(\frac{t}{t_{inf}}\right)^{n}\right],\qquad t_{inf}=\frac{K_{inf}D_0}{V_0}$$

$S_0=\pi D_0^2/4$ is the nominal area, $D_0$ the nominal diameter and $x$ the open share of the full drag. $t$ counts from the start of a stage, and $V_0$ is the speed then. The opening-load factor $C_x$ applies until 0.1 s after the stage is fully open, then relaxes to 1 over 0.5 s.

A parachute that opens at once has one stage. It begins at line stretch and goes from $x_0=0$ to $x_1=1$. A reefed parachute has a line around its skirt that holds the mouth small, and a cutter that cuts the line after a set time. Its first stage goes from 0 to the reefed share. The second begins when the line is cut. It goes from the share that is open at that moment to 1. A parachute has one such line at most. Any type may be reefed. All but the ringsail use the numbers of their one row for both stages.

| Type | $C_{D0}$ | $C_x$ | $K_{inf}$ | $n$ | Mach limit | Highest rated pressure |
|---|---|---|---|---|---|---|
| Disk-gap-band, Mars | 0.59 | 1.40 | 12.8 | 2 | 2.2 | 1,100 Pa |
| Ribbon or conical ribbon drogue | 0.55 | 1.05 | 10 | 1 | 2.0 | 15 kPa |
| Ringsail main, opened at once | 0.73 up to 20 m across, 0.80 at 26 m, 0.88 at 39 m and above, linear between | 1.10 | 8 | 1 | 0.6 | 1 kPa up to 20 m across, 0.5 kPa at 39 m and above, linear between |
| Ringsail main, reefed stage | The same | 1.00 | 30 | 0.75 | 0.6 | 12 kPa up to 9 m across, 5.8 kPa at 26 m, 3.8 kPa at 56 m and above, linear between |
| Ringsail main, from reefed to full | The same | 1.32 | 2.8 | 1 | 0.6 | As opened at once |
| Parafoil | 0.15, lift-to-drag 3 | 1.3 | 4 | 1 | 0.3 | 0.5 kPa |

Only the product $C_{D0}C_x$ of the disk-gap-band is measured. Three ASPIRE sounding-rocket tests of a 21.35 m canopy recorded peak loads of 144, 225 and 300 kN at 495, 747 and 1,020 Pa [20], which gives 0.813, 0.840 and 0.821. The mean, 0.825, predicts 146 kN for Mars Science Laboratory, which measured 154 kN [16]. The inflation times of 0.41 to 0.51 s correspond to 11 to 13.5 diameters of travel. Its split into two factors is Tuned. The ringsail's drag comes from drop tests of canopies of 64.7, 85.6 and 128.8 ft [50][51]. Alan Shepard's 63 ft canopy fits: his mean speed under it gives 0.73 ([mission](missions/suborbital-mercury-redstone-3.md)). The remaining values are typical design figures (unconfirmed).

**Reefed ringsails.** The drag of a canopy for Gemini and of two for the Century tests was recorded while they opened [52][51]. The reefed stage took about 8 s, which is 36 and 24 diameters of travel at the speed of line stretch, if the Gemini record comes from a drop at the design pressure. We use 30. With $n$ at 0.75 the growth follows two of the three records. On the third the canopy grew faster at first, as with 0.5. Once the line was cut, Gemini's canopy opened fully in 2.2 s and passed its final drag by 28%. As 13% was open already, that needs a $C_x$ of 1.32.

With these numbers the peak loads of 18 Gemini drops come out 12% too high on average while reefed, and 5% too low after the cut. For three Century drops they are 5% and 7% too high (AER-V45). A single drop can differ by much more, by −29 to +44%, because real drops at the same pressure differ by up to 38%. The same report has drops of two earlier Century canopies. We don't use them, because their reefed area isn't given or grew poorly.

**What is set, and by whom.** The player sets these for a parachute that they draw, and the part's data for a supplied one:

| Setting | Range | Unless set |
|---|---|---|
| Reefed share of the full drag | 5 to 80% | 15% for a ringsail, as on the canopies above, which had 13 to 15%. Other types aren't reefed |
| Time from line stretch to the cut | 2 to 30 s | 8 s, as on the canopies above, or $t_{inf}$ of the reefed stage at the planned line stretch, if that is longer |
| Rated pressure, one for each stage | Up to the limit in the table | 1.5 times the pressure at which the plan begins the stage, or the limit if that is lower |

Left alone, these settings keep a planned opening clear of tearing. On four craft from 1,000 kg under 19 m to 20,000 kg under 56 m, opened from 2 to 5 kPa, no load passes 1.15 times the rated one. A line cut after 8 s on the largest canopy would tear it, because it needs 16 to 25 s to fill its reefed share.

The rated pressure says how strong the canopy is made. Real ringsails were made for these pressures at line stretch, among others:

| Canopy | Across | Design pressure at line stretch |
|---|---|---|
| ASSET, a small test vehicle | 9 m | 12.0 kPa [53] |
| Mercury | 19 m | 3.6 kPa [53] |
| Gemini | 26 m | 5.7 kPa [52] |
| Apollo | 26 m | 5.8 kPa [53] |
| Century | 39 m | 3.1 kPa [51] |
| A test canopy for 20,000 lb | 56 m | 3.8 kPa [53] |

The limit for full opening is Tuned. The margin there was thin on the largest canopies. Of those about 39 m across, one of heavy cloth opened whole from 0.43 kPa, and one of lighter cloth tore from 0.34 kPa. An earlier design tore in every drop in which it opened, among them from 0.54 and 1.1 kPa [51].

**Rated load.** The rated load of a stage is the peak load that the rule above gives when the stage begins at its rated pressure. It is computed once, when the parachute is drawn. The craft falls straight down with the mass and the drag that the plan gives it, from the height where the plan opens the parachute, in the air that the agency expects there. The second stage begins from the whole reefed share. In a cluster each canopy carries an equal part of the mass and of the craft's drag, and the load is multiplied by 1.2 as below.

**Failure.** Each canopy has one true strength, fixed when it is built: a mean of 1.5 times the rated load of each stage, with a spread of 8% (Tuned). One draw holds for both stages. The canopy tears when the load in a stage passes that strength (F30 in document 10). The 1.5 is the safety factor that the Century canopies were designed with, for cloth and lines [51]. Too high a pressure is no failure of its own. It raises the load, and the load decides. The load grows more slowly than the pressure, because the craft slows down while the canopy opens. Three Gemini drops at 1.5 times the design pressure damaged sails, and the canopies still landed the load at the usual speed [52]. The limit in event 16 of [document 15](15-prediction-and-explanation.md) is the speed that gives the rated pressure in the air around the parachute.

**Example.** The capsule of Mercury-Redstone 3 comes to line stretch at 2.5 kPa. With a reefed share of 15% and the line cut after 4 s, the second stage begins at 0.75 kPa. The peak loads are 1.7 and 4.1 g. The flight had two spikes of at most 4 g [54] (AER-V46). Share and time are ours, because we found no source for either. A share of 22% cut after 3 s gives the same 4.1 g, and 15% cut after 3 s gives 5.5 g. The rated pressures are then 3.75 kPa and, at the limit, 1 kPa. The canopy tears at about 3.4 g while reefed, which takes 6.2 kPa at line stretch, and at 7.9 g after the cut. The planned flight is far from both. With the line cut after 2 s the second load is 7.7 g, and the canopy tears about four times in ten. After 1 s it is 10.8 g, and it tears nearly always.

Above its Mach limit, drag swings by ±30% at a frequency of $0.2V/D_0$ and the canopy gains damage at 10% per second, which lowers its strength in proportion. In a cluster, multiply the average load per canopy by 1.2 and lose 10% of total drag.

### AER-M13. Entries, skips, aerobraking and aerocapture

**F2, Established.** Entry has no model of its own: the same forces act on the same rigid body all the way to the ground. This section adds what the planner needs. It works from the agency's estimate of the atmosphere (document 14), and document 15 turns the spread into bands. Only the flight itself meets the true air.

**Quick estimate.** For a straight ballistic entry at speed $V_E$ and angle $\gamma_E$ below horizontal, in air with scale height $H$ [21], the peak deceleration doesn't depend on the vehicle:

$$a_{max}=\frac{V_E^2\sin\gamma_E}{2eH},\quad V\text{ at peak}=0.61V_E,\qquad V(z)=V_E\exp\!\left[-\frac{\rho(z)H}{2B_c\sin\gamma_E}\right],\quad B_c=\frac{m}{C_DS}$$

Use it only above about 5° of entry angle. Below that, lift and the curve of the planet decide. The planner then runs the three-degree-of-freedom trajectory (point mass, trimmed coefficients, fourth-order Runge–Kutta, 0.5 s steps) on a background worker, for the nominal case, ±20% density and ±10% lift. It draws the corridor between the load limit and the skip-out limit.

**Commands are events.** Bank changes, bank reversals and releases take effect at their exact time, by ending an integration step there. With that rule, 0.5 s steps reproduce the landing point of the Artemis I skip to better than 0.1 km.

**Skip entries** magnify every error. On the Artemis I skip, one degree of constant bank moves the landing point by 1,370 km, and one second of delay in the first bank command by 1,690 km. A skip can therefore only be flown with its range predicted and corrected on the way. GNC-M12 does that for direct entries only, and the planner offers no skip until that law has passed its own skip test (GNC-V32).

**Aerobraking.** For one pass with periapsis speed $V_p$, density $\rho_p$, radius $r_p$ and an orbit of semi-major axis $a_o$ and eccentricity $e_o$:

$$\Delta V=\frac{\rho_pV_p}{2B_c}\sqrt{2\pi Hr_p\frac{1+e_o}{e_o}}\qquad\text{for}\ \ a_oe_o/H\ge10$$

This agrees with integration to 0.01% for a 110 km Mars pass from a 28,000 km apoapsis (AER-V10). The error grows as the orbit becomes round, to 0.5% at $a_oe_o/H=21$, 2% at 6 and 5% at 3. Campaign uses the formula down to 10 and the averaged drag of section 6 below that. The scatter in density from pass to pass is the seeded field of AER-M1. Live and Fast integrate.

**Aerocapture** (technology status: Studied, never flown as an orbit insertion) uses the same corridor tool. The planner shows the corridor's width in degrees. It closes for a ballistic vehicle, and for a lift-to-drag ratio of 0.25 at Mars it is about 1 to 2° wide (unconfirmed).

## 5. Models: heating, heat shields, plasma, breakup and sonic boom

### AER-M14. Stagnation-point heating

**F2, Established.** Convective heating of a cold wall follows Sutton and Graves [23]:

$$\dot q_c=K\sqrt{\frac{\rho}{R_e}}\;V^3\ \ [\text{W/m}^2]$$

| Atmosphere | Earth | Mars | Venus | Titan | Jupiter | Saturn | Uranus, Neptune |
|---|---|---|---|---|---|---|---|
| $K$, kg$^{1/2}$/m | 1.7415e−4 | 1.9027e−4 | 1.896e−4 | 1.7415e−4 | 6.56e−5 | 6.36e−5 | 6.7e−5 |

The constants are the values in common use. They agree within 4.4% with the report's own table of gases, mixed by its rule for the first five atmospheres (AER-V49). For hydrogen–helium atmospheres recent NASA work [24] fits new relations at higher speeds, and our giant-planet heat loads should be replaced with them.

**Effective nose radius $R_e$ (m).** For a sphere, or a cap that reaches at least 45° from its axis, use the nose radius $R_n$. A shallow cap such as Apollo's behaves more like a flat disk. With base radius $R_b$ and $R_b/R_n<0.71$, use $R_e=R_b/(0.30+0.577\,R_b/R_n)$. That is a straight line between a flat disk, whose velocity gradient is 0.30 of a hemisphere's, and the spherical limit (Tuned from those two limits, before looking at flight data). Apollo's 4.69 m cap then acts like a 3.62 m sphere and Orion's 6.04 m cap like a 4.65 m one. For a sphere-cone of 60 to 70° use $R_n$. $R_e$ serves for radiation too, and doesn't change with angle of attack.

**Hot wall and rarefied flow.** $\dot q_c$ is the flux into a wall at 300 K. For any other wall multiply it by

$$\frac{h_r-h_w}{h_r-3\times10^5},\qquad h_r=\tfrac12V^2+3\times10^5\ \text{J/kg},\qquad h_w=1005\,T_w+0.05\,(T_w-298)^2\ \text{J/kg}$$

with $h_r$ the recovery enthalpy, $h_w$ the wall enthalpy, and the square only above 298 K. The same factor is inside $C_{H,0}$ in AER-M17, where it must not be applied again. A wall hotter than the recovery temperature is cooled by the flow. In thin air the flux can't exceed the energy that arrives, so multiply by $[1+(\dot q_c/\tfrac12\rho V^3)^2]^{-1/2}$. The checked entries omit both factors. The second is worth about 0.1% at their peaks.

**Radiative heating at Earth.** Above 9 km/s the glowing shock layer itself heats the vehicle. We interpolate the equilibrium tables of Sutton and Hartung [25] for 9 to 18 km/s, nose radii of 0.23 to 5 m and densities near 1e−5 to 2e−2 kg/m³, copied in the [appendix](#appendix-radiative-heating-table-for-earth). Interpolate $\ln\dot q_r$ linearly in $\ln\rho$, $\ln R_e$ and $V$. Beyond the table extend the end slopes in speed and toward low density, hold density at its top value, and set $\dot q_r=0$ below 7.5 km/s.

The usual shortcut, the Tauber–Sutton formula [26], serves only as a cross-check (AER-V13). With the constants in common use (in the script, unconfirmed) it reads 15% above the table on average from 10 to 16 km/s and is off by a factor of 2.2 at worst. Close to the range it was made for, densities of 6.7e−5 to 6.3e−4 kg/m³ and radii up to 2.3 m, those figures are 5% and 24%. Apollo and Orion lie outside that range.

**Radiative heating elsewhere.** At Mars, $\dot q_r=2.35\times10^8R_e^{0.526}\rho^{1.19}f_M(V)$ W/m² (constants attributed to the same paper, from memory, unconfirmed). It is negligible below 6 km/s. Venus uses the Mars formula and Titan adds 50% to the convective value, because its nitrogen and methane make cyanogen, a strong radiator (both Tuned). For the giant planets multiply the convective value by 2 above 25 km/s, and by 5 at Jupiter (Tuned, very uncertain).

| $V$, m/s | 6,000 | 6,300 | 6,500 | 7,000 | 7,400 | 8,000 | 8,400 | 9,000 |
|---|---|---|---|---|---|---|---|---|
| $f_M$ | 0.2 | 1.95 | 3.42 | 8.1 | 12.5 | 19.2 | 24.1 | 32.8 |

### AER-M15. Heating over the rest of the body

**F1 ratios. Established for attached flow, Tuned for interactions.** The editor splits the skin into up to 16 zones, each with an area, an angle $\phi_w$ between surface and flow, and a running length $x$ (m) from the stagnation point.

| Zone | Laminar convective flux, W/m² |
|---|---|
| Spherical nose, angle $\theta_s$ from the stagnation point | $\dot q_c\,(0.55+0.45\cos2\theta_s)$ up to 70° |
| Windward plate | $2.42\times10^{-5}\,\sqrt{\rho\cos\phi_w/x}\;V^{3.2}\sin\phi_w\,(1-h_w/h_{aw})$ |
| Cone, or a windward belly above 25° where the flow spreads sideways | The same with $4.03\times10^{-5}$ |
| Corner of a blunt capsule | $1.4\,\dot q_c$ on the windward side, $0.6\,\dot q_c$ on the other |
| Leading edge of radius $R_l$ swept by $\Lambda$ | $0.75\,\dot q_c(R_l)\cos^{1.5}\Lambda$ |
| Leeward or separated | $0.03\,\dot q_c$, plus $0.05\,\dot q_r$ above 9 km/s |

The plate and cone formulas are Tauber's [40], with $h_{aw}=3\times10^5+0.40V^2$ J/kg. They and the turbulent ones below carry their own wall factor. Rows given as a share of $\dot q_c$ take the factor of AER-M14. A zone solved with AER-M17 receives its flux for a 300 K wall.

**Turbulence.** A zone turns turbulent when $Re_x=\rho_eV_ex/\mu_e$ passes $10^6\max(1,Ma_e/2)$. The values at the edge of the boundary layer are $V_e=V\cos\phi_w$, pressure from AER-M9, and $T_e$ from $h_r-\tfrac12V_e^2$ by inverting the $h_w$ formula of AER-M14, at most 6,000 K. Density and viscosity follow from those (a Tuned simplification). A step of 5 mm or more upstream (gap filler, damaged tile) lowers the trigger to a tenth. The zone stays turbulent until $Re_x$ drops to half the trigger. The flux is then the larger of the laminar value and

$$\dot q_t=2.45\times10^{-5}\,(\rho\sin^2\!\phi_w\cos^{2.62}\!\phi_w)^{0.8}\,V^{3.7}x^{-0.2}\left(0.9-\frac{h_w}{h_r}\right)\quad(V>3{,}960\ \text{m/s})$$

$$\dot q_t=3.72\times10^{-4}\,(\rho\sin^2\!\phi_w\cos^{2.22}\!\phi_w)^{0.8}\,V^{3.37}x^{-0.2}\left(\frac{T_w}{555}\right)^{-0.25}\left(0.9-\frac{h_w}{h_r}\right)\quad(\text{below})$$

Tauber gives ±15% for the second formula from 1,500 to 3,960 m/s [40]. The two agree within 1% where they meet, for a wall at 555 K. He measures $x$ from the start of transition. We use the whole running length, which reads low close behind the transition line.

**Wall chemistry.** A glassy tile doesn't help atoms recombine. Multiply the convective flux by 0.6 on coated tile above 5 km/s, and by 1 on carbon, metal and damaged surfaces (Tuned). For a Shuttle-like belly at 72 km, 6.9 km/s and 40°, 10 m aft, the chain gives 6.5 W/cm² on tile and 10.9 W/cm² on bare metal for a cold wall, and 7% less for one at 1,300 K. AER-V30 will test this against flight.

**Shock interaction.** Where one shock strikes a surface, multiply the local flux on a strip one shock-layer thickness wide ($\delta=0.78\,R_e\,\rho/\rho_2$, with $\rho_2$ the density behind the shock). All factors are Tuned.

| Situation | Factor |
|---|---|
| Fin or wing leading edge crossed by the bow shock | 2.5 below Mach 8, rising to 4 at Mach 15 |
| Strut or landing leg ahead of a blunt body | 3 |
| Gap between tiles, forward-facing step | 1.7 |
| Junction of flap and body, separated flow reattaching | 2 |

### AER-M16. Hot gas through a breach

**F2, Tuned.** State per breach: hole area $A_h$, interior gas temperature, heat delivered. A hole appears when recession, impact (F28) or a lost tile opens a path. With $p_e$ the pressure on the skin outside, the inflow is choked in nearly every entry:

$$\dot m=0.6\,A_h\,\frac{p_e}{\sqrt{0.12\,h_r}}\,\Gamma,\qquad \Gamma=0.65,\qquad \dot Q=\dot m\,(h_r-h_i)$$

$\dot m$ is in kg/s, 0.6 is the discharge coefficient, and $h_i$ is the enthalpy of the gas inside. The term $0.12\,h_r$ stands for gas constant times temperature in hot dissociated air. The equilibrium tool gives 0.144 at 5 km/s, 0.123 at 6, and 0.10 to 0.11 from 7.4 to 9 km/s.

Structure within five hole diameters takes 70% of $\dot Q$ over an area of $20A_h$, and the rest warms the bay. Both go out as HEAT. When the skin node at the edge reaches its melting point, the hole grows at the rate of the heat it can't radiate divided by $\rho_s\delta_s[c_p(T_m-T)+h_f]$, with $\delta_s$ the skin thickness and the rest from the material tables.

For scale, a 25 cm hole in a wing leading edge at 72 km and 7.4 km/s sees 3.2 kPa outside. The model lets in 0.034 kg/s carrying 0.94 MW, and the structure behind it receives 0.67 MW/m². The investigation of the loss of Columbia and her crew supplies the test case (AER-V31, FLR-V18).

### AER-M17. How a heat shield responds

**F2, Established equations, open-literature materials.** State per zone: 25 temperatures and 25 char fractions at the edges of 24 cells, recession, recession rate and pyrolysis gas flow, 53 values. The last temperature is the zone's bondline node, so a vehicle has one per zone, up to 16. The same solver runs ablators, tiles and hot metal.

**In depth.** One dimension, $x$ measured inward from the receding surface, thickness $\ell(t)=\ell_0-s(t)$ with $s$ the recession:

$$\rho_sc_p\frac{\partial T}{\partial t}=\frac{\partial}{\partial x}\!\left(k\frac{\partial T}{\partial x}\right)+\left(\rho_sc_p\,\dot s\,(1-\eta)+\dot m_gc_{pg}\right)\frac{\partial T}{\partial x},\qquad \eta=\frac{x}{\ell(t)}$$

$\rho_s$, $k$ and $c_p$ are the local density, conductivity and specific heat, $\dot m_g$ (kg/(m² s)) the gas flowing out of the charring layer, and $c_{pg}=2500$ J/(kg K) its specific heat. The nodes sit at fixed $\eta_j=(e^{3j/24}-1)/(e^3-1)$, $j=0$ to 24, so the cell at the back is 18 times as wide as the one at the surface. Time stepping is implicit (backward Euler, tridiagonal solve), with the moving terms differenced toward the interior. The back face is insulated, or passes heat to document 06. The heat that pyrolysis itself absorbs is left out, which makes the interior slightly too hot.

Properties blend from virgin to char with the char fraction $\beta$, which rises linearly from 0 at temperature $T_1$ to 1 at $T_2$ and never falls for a given piece of material. Because the grid slides through the material, $\beta$ is first carried along with the grid. Then $\dot m_g=\int(\rho_v-\rho_c)\,\dot\beta\,dx$, with $\rho_v$ and $\rho_c$ the virgin and char densities.

**At the surface.**

$$C_H(h_r-h_w)+\varepsilon\dot q_r+C_HB'_{ox}\,\Delta h_{ox}-C_HB'_{sub}\,\Delta h_{sub}-\varepsilon\sigma(T_w^4-T_{amb}^4)=-k\frac{\partial T}{\partial x}\Big|_0$$

$$C_H=C_{H,0}\,\frac{\ln(1+B')}{B'},\quad C_{H,0}=\frac{\dot q_c}{h_r-3\times10^5},\quad B'=B'_{ox}+B'_{sub}+\frac{\dot m_g}{C_{H,0}}\le20,\quad \dot s=\frac{C_H(B'_{ox}+B'_{sub})}{\rho_c}$$

$C_H$ (kg/(m² s)) is the heat-transfer coefficient. The logarithm accounts for gas blowing outward and thickening the boundary layer. $B'$ is mass leaving the wall as a fraction of $C_{H,0}$. For carbon char in air, oxidation is limited by how fast oxygen arrives, and above about 3,200 K the carbon also evaporates as C₃:

$$B'_{ox}=\frac{0.175}{1+e^{-(T_w-1200)/70}},\qquad B'_{sub}=1.244\,\frac{p_v}{p_e-p_v},\qquad p_v=101{,}325\,\exp\!\left[9.4\times10^4\left(\frac1{4130}-\frac1{T_w}\right)\right]$$

with $\Delta h_{ox}=9.2$ MJ/kg, $\Delta h_{sub}=22.8$ MJ/kg and $p_v\le0.9p_e$. The plateau of 0.175 is the carbon that turns the oxygen in air into carbon monoxide. In CO₂ it is 0.27. The evaporation constants are our approximation. The surface equation is linearized around the last wall temperature, and the whole system is solved four times per step.

| Material (technology status) | Density, kg/m³ (char) | $k$, W/(m K) | $c_p$, J/(kg K) | Emissivity | Char range, K | Limits handed to 10 |
|---|---|---|---|---|---|---|
| PICA class (Flown) | 280 (220) | table below | table below | 0.80 virgin, 0.90 char | 500–1,000 | Bondline 523 K, surface pressure 130 kPa |
| Avcoat class (Flown) | 513 (260) | 0.24 virgin, 0.4 to 1.2 char | 1,500 | 0.85 | 600–1,000 | Bondline 533 K, gas pressure against char strength |
| Silica tile, LI-900 class (Flown) | 144 | 0.05 at 300 K, 0.13 at 1,300 K, at entry pressure | 630 to 1,260 | 0.85 | none | Surface 1,533 K for reuse, 1,750 K once. Bondline 450 K |
| Reinforced carbon–carbon (Flown) | 1,580 | 5 to 8 | 770 to 1,600 | 0.80 | none | 1,900 K for reuse, 2,030 K once. Oxidizes if its coating is broken |
| Beryllium heat sink (Flown, on suborbital capsules) | 1,850 | table below | table below | 0.6 | none | 1,100 K for reuse, melts at 1,560 K |
| Stainless steel skin (Ground-tested as an orbital heat shield) | 7,900 | 16 to 28 | 500 to 640 | 0.6 to 0.8 | none | 1,150 K short term |

Where a range is given, interpolate linearly from 300 to 1,300 K. The PICA-class densities, emissivities and the large table below are those of TACOT, an open material model of the same family, and agree to about 5% with its published polynomials [28]. The flown Stardust shield was 58.2 mm of PICA at 266 kg/m³ [27]. LI-900 values can be checked in NASA's TPSX database [29]. Beryllium's conductivity is the mean of 12 measured samples [57], and its heat capacity is from the NIST-JANAF tables [58]. Its emissivity and the other rows are from memory (unconfirmed).

| Beryllium, $T$ in K | 300 | 400 | 500 | 600 | 800 | 1,000 | 1,200 | 1,500 |
|---|---|---|---|---|---|---|---|---|
| $k$, W/(m K) | 190 | 167 | 148 | 134 | 112 | 97 | 87 | 80 |
| $c_p$, J/(kg K) | 1,828 | 2,215 | 2,435 | 2,589 | 2,825 | 3,026 | 3,220 | 3,512 |

The samples were measured from 373 to 1,273 K, and the values at 300 and 1,500 K extend their curve. The PICA class:

| $T$, K | 256 | 298 | 444 | 556 | 644 | 833 | 1,111 | 1,389 | 1,667 | 1,944 | 2,222 | 2,778 | 3,333 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| $k$ virgin | 0.398 | 0.403 | 0.416 | 0.453 | 0.470 | 0.486 | 0.523 | 0.560 | 0.698 | 0.872 | 1.109 | 1.751 | 2.779 |
| $c_p$ virgin | 879 | 984 | 1,298 | 1,465 | 1,570 | 1,717 | 1,863 | 1,934 | 1,980 | 1,989 | 2,001 | 2,010 | 2,010 |
| $k$ char | 0.398 | 0.403 | 0.416 | 0.453 | 0.470 | 0.486 | 0.523 | 0.560 | 0.605 | 0.729 | 0.922 | 1.458 | 2.200 |
| $c_p$ char | 733 | 783 | 1,093 | 1,310 | 1,431 | 1,674 | 1,842 | 1,968 | 2,052 | 2,093 | 2,110 | 2,152 | 2,169 |

**Worked example.** Flying Stardust's entry through the whole chain gives a stagnation-point peak of 824 W/cm² (707 convective, 119 radiative, whose peaks don't coincide), a wall peak of 3,340 K, 4.6 mm of recession, 15.5 mm of char and a back face at 342 K after 230 s. Post-flight work on the recovered shield [30] measured about 5.7 mm of recession near the stagnation point (from memory, unconfirmed). Doubling the cells and halving the step changes recession by less than 1%. No property was fitted to that flight.

**Reusable and cooled systems.** For tiles and carbon–carbon, $B'=0$ and $\beta=0$ unless damaged. Actively cooled metal adds a coolant term at the back face, $\dot m_{cool}\,c_{p,cool}(T_{out}-T_{in})$, limited by the coolant's boiling or cracking temperature, with coolant taken from FLUID. Transpiration cooling adds its flow to $B'$. Both have technology status **Studied** for orbital entry.

### AER-M18. Plasma and radio blackout

**F1. The peak is Established, the value at the antenna Tuned.** A signal at frequency $f$ (Hz) is cut off where the electron density $n_e$ exceeds $n_{crit}=0.0124\,f^2$ per m³: 6.0e16 at 2.2 GHz, 8.7e17 at 8.4 GHz and 1.3e19 at 32 GHz. The table holds $\log_{10}n_e$ (per m³) behind a normal shock in air at chemical equilibrium, from a nine-species solver in the check script. Interpolate linearly in $\log_{10}\rho$ and $V$. Below 4 km/s, $n_e=0$.

| $\rho$, kg/m³ | 4 km/s | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1e−6 | 15.25 | 16.31 | 16.74 | 17.06 | 17.44 | 18.89 | 19.78 | 20.12 | 20.35 | 20.51 |
| 1e−5 | 16.17 | 17.40 | 17.85 | 18.18 | 18.57 | 19.65 | 20.66 | 21.03 | 21.27 | 21.44 |
| 1e−4 | 17.08 | 18.47 | 18.95 | 19.30 | 19.68 | 20.47 | 21.51 | 21.92 | 22.17 | 22.35 |
| 1e−3 | 18.07 | 19.53 | 20.04 | 20.40 | 20.78 | 21.38 | 22.32 | 22.79 | 23.06 | 23.25 |
| 1e−2 | 19.15 | 20.57 | 21.12 | 21.49 | 21.86 | 22.35 | 23.09 | 23.62 | 23.92 | 24.12 |

An antenna sees the table value times a location factor: 1 on the nose, 0.1 on the windward side, 0.02 on the lee side or in the wake (Tuned to the usual S-band blackout of orbital entries, about 80 km down to 55 km). Loss is 0 dB below $0.3\,n_{crit}$, rises linearly in $\log n_e$ to 30 dB at $n_{crit}$, and is total above. It goes into ENV per antenna, and document 05 reads it as $L_{plasma}$. Mars and Venus use 0.3 of the air value at the same speed and density, and Titan 0.1 (both Tuned).

For the RAM C-II flight at 71 km and 7.65 km/s the solver gives 2.3e19 per m³ at the nose. The flight [31] measured about 1e19 (from memory, unconfirmed). The gas is not in equilibrium at that height, so our value should read high. This is AER-V14, which is not scored.

### AER-M19. Breakup and demise

**F2, Tuned.** State per fragment: 12 values. Document 03 supplies the load margin at each station and document 10 decides when a part has failed. This model supplies the trigger quantities and flies the pieces.

Parts leave as their joints pass their limits: solar panels and antennas usually near 95 km, the main structure when its aluminum passes about 750 K, usually at 75 to 80 km, then internal parts. One reconstructed breakup of a Delta II stage was at 78.85 km, and NASA's survival code assumes 78 km [32].

Every fragment above 1 kg is a point mass with a tumbling drag coefficient (sphere 0.92, box 1.3, cylinder 1.1 on projected area) and one temperature. Averaged over tumbling, its whole surface receives $0.25\,\dot q_c$ for a sphere and $0.2\,\dot q_c$ for other shapes, with $R_e$ half its smallest dimension and the hot-wall factor of AER-M14, and radiates to 250 K. At its melting point, surplus heat removes mass at $\dot Q_{net}/h_f$. Its size stays fixed as it melts, which is a simplification. Fewer than 2% of the starting mass left counts as gone.

| Material | $c_p$, J/(kg K) | Melt $T_m$, K | Fusion $h_f$, kJ/kg | Emissivity |
|---|---|---|---|---|
| Aluminum alloy | 1,000 | 850 | 385 | 0.3 |
| Stainless steel | 600 | 1,700 | 270 | 0.6 |
| Titanium alloy | 700 | 1,900 | 390 | 0.5 |
| Carbon–epoxy | 1,100 | 700 (decomposes) | 2,000 | 0.9 |
| Tungsten | 160 | 3,680 | 190 | 0.3 |

Material values are textbook figures (unconfirmed). Two titanium pressure spheres that fell from that Delta II (0.59 m and 30.4 kg, 0.41 m and 10.0 kg) land whole in the model, as they did in fact. A 5 kg aluminum sphere of 0.25 m is gone by 63 km, and a 50 kg one of 1 m lands with 28% of its mass. Each breakup follows the piece limit of [STR-M7](03-structures-and-mass.md#str-m7-breakup): at most 12 pieces are kept, first those that carry people or a command unit and then the heaviest. The rest are summed into up to three debris classes, and each class flies as one fragment with its mean mass-to-drag ratio. The bending energy lost in the break becomes heat in the pieces. A fragment that lands with more than 15 J counts as a casualty risk (the usual threshold, unconfirmed).

**Released propellant.** Liquid that leaves an opened tank (STR-M7) flies as one more fragment, a sphere with drag coefficient 1 and radius $r_0+0.1\,\ell_c$, where $r_0$ holds its liquid volume and $\ell_c$ is the distance it has moved through the air. In air above 1 kPa its mass evaporates with a time constant of 2 s for cryogenic liquids and 20 s for kerosene and hydrazines. In thinner air the share $c_p\Delta T/h_{fg}$ boils off as the liquid cools to its freezing point, and the rest becomes ice that is no longer tracked (all Tuned).

### AER-M20. Sonic boom

**F1. Established method, one number fitted.** No state. Any body faster than sound drags a cone of pressure along, and a listener hears its passing as one or two bangs. The game computes the boom for the camera and for each crewed vehicle or station on the ground, from every body faster than Mach 1.05 below 80 km and within 150 km.

**When it arrives.** Sound that leaves the body at time $t$ needs $\tau(t)$ along its ray. The boom arrives where $t+\tau(t)$ stops changing with $t$. Those are the rays that leave at the angle $\arccos(1/Ma)$ to the flight path. A ray bends, because sound is faster in the warm air near the ground. With $\epsilon$ its angle below the horizontal at the body and $a_v$ the speed of sound there, $s_h=\cos\epsilon/a_v$ stays constant along it. Wind is left out. A ray turns back up where $a\,s_h=1$. So under a body in level flight no boom reaches the ground below about Mach 1.15, and at higher speed there is an edge beyond which nobody hears it.

**How strong and how long.** The peak rise $\Delta p$ (Pa) and the time $\Delta t$ (s) between the first and the last bang follow Carlson's method [59]:

$$\Delta p=2K_p\sqrt{p_vp_g}\,(Ma^2-1)^{1/8}h_e^{-3/4}\,G,\qquad \Delta t=K_t\,\frac{3.42}{a_v}\,\frac{Ma}{(Ma^2-1)^{3/8}}\,h_e^{1/4}\,G,\qquad h_e=D_s\frac{\sqrt{Ma^2-1}}{Ma}$$

$p_v$ and $p_g$ are the pressures at the body and at the ground, and $D_s$ is the straight distance to the listener (m). The factor 2 is the reflection from the ground. It is 1 for a listener more than 50 m up. Strength and time hold for a listener at rest in the air. A camera that keeps its place beside the body flies along with it, so the cone never crosses it and it hears no boom. The body enters through $G=k\sqrt A/l_e^{1/4}$, with $A$ its largest cross-section (m²) and $l_e$ the length over which that area builds up (m).

| Body | $A$ | $l_e$ | $k$ |
|---|---|---|---|
| Blunt capsule, heat shield first | Frontal area | Depth of the cap | 0.46 (Fit) |
| Rocket or aircraft, engine off | Largest cross-section | Length to it, fins and wings included | 0.65 [59] |
| Rocket under power | $2.2\,\mathcal T/q$, the plume's, where larger | $1.3\sqrt A$ | 0.65 (2.2 and 1.3 Tuned) |

$K_p$ and $K_t$ correct for real air. They come from one integral along the ray, in 30 steps that shrink toward the body as the square of the step number. With $s_z=\sqrt{1/a^2-s_h^2}$, the index $v$ for values at the body, and heights $z$ counted down from it:

$$P(z)=p_v\sqrt{\frac{\rho\,s_{z,v}}{\rho_v\,s_z}}\,J^{-1/2},\qquad J(z)=\int_0^z\frac{dz'}{s_z},\qquad I(z)=\int_0^z\frac{P}{\rho\,a^4s_z}\,dz'$$

$K_p$ is $P/\sqrt I$ at the ground, divided by the same quantity for uniform air at $T_v$ and $\sqrt{p_vp_g}$. $K_t$ is the square root of the ratio of the two $I$.

**What it means for the player.** An Apollo capsule laid down 9 to 38 Pa on ships under its path, two bangs 0.14 to 0.5 s apart [60, 61]. The model gives the rise of those five booms within a factor of 1.4. Its times are 23% long on average and twice too long at one ship (AER-V50, V51). A capsule of Mercury's size makes about 25 Pa from 25 km at Mach 4 and 77 Pa from 15 km at Mach 1.3. That is a double thump, heard minutes before the splash. None of these breaks anything, since even a weak window stands 280 Pa ([document 10](10-failures-and-reliability.md)). A climbing rocket is louder, because its plume is far wider than the rocket. Under the climb of Apollo 16, ships 69 and 92 km from the pad felt 134 and 111 Pa [61]. On Apollo 15 one felt 50 Pa, 79 km out by its printed position and 87 km by the report's text [60]. The front of a boom takes 4 to 43 ms to rise in those records. The game draws it in that range for each boom (Tuned), and a short front sounds sharper.

**What it gets wrong.** For those three ships the model gives 189, 120 and 149 Pa, too loud by factors of 1.4, 1.1 and 3. The 2.2 and 1.3 come from one worked example of the method's report, which has 184 Pa for the first ship [59], so 189 Pa is that example again and no test. The other two use our own estimate of the climb after that point. The focus of a turning or accelerating body is left out. It can double the rise in a narrow strip, and the first ship lay very close to one, where the second lay well past it [61]. The boom of lift is left out too. A third ship of Apollo 16, 130 km out, felt 42 Pa from about the moment when the first stage was dropped, and we didn't work it out. Away from a focus, take the boom of a climbing rocket as an upper bound.

### AER-M21. Light from hot gas and hot shield

**F1. Fitted to one flight computed by NASA, Tuned in the wake.** No state. Three things shine during an entry: the shield, the gas in front of it, and what trails behind. The simulation passes their light to the picture, so that the glow follows the heating.

**The shield** is a hot body. Each zone sends out $\varepsilon B_\lambda(T_w)$, with $B_\lambda$ Planck's law and $\varepsilon$ and $T_w$ from AER-M17 (Established). A black surface has these luminances, which give the light per area as the eye weighs it. The colors are shares of red, green and blue light, in the linear values that screens use.

| Surface | 1,500 K | 1,800 K | 2,000 K | 2,500 K | 3,000 K | 3,400 K |
|---|---|---|---|---|---|---|
| Luminance, cd/m² | 7.8e3 | 1.2e5 | 4.7e5 | 5.6e6 | 3.0e7 | 8.2e7 |
| Color | 1 : 0.15 : 0 | 1 : 0.22 : 0 | 1 : 0.27 : 0.01 | 1 : 0.38 : 0.07 | 1 : 0.49 : 0.15 | 1 : 0.56 : 0.24 |

**The gas** between the shock and the shield is transparent in visible light, so it shines through its whole depth. Seen from the front its mean luminance is

$$L_g=6.0\times10^5\,\frac{\text{cd}}{\text{m}^2}\left(\frac{\rho}{4\times10^{-4}}\right)^{0.64}\left(\frac{V}{10{,}700}\right)^{8.8}\frac{R_e}{0.2}$$

with $\rho$ and $V$ of the air ahead in SI units and $R_e$ the effective nose radius of AER-M14. Its color is a pale pink, 1 : 0.4 : 0.55, above 9 km/s and a strong pink that leans to violet, 1 : 0.26 : 0.74, below 7 km/s. In between it changes in proportion to the speed. The red comes from nitrogen molecules and the violet from their ions. A transparent gas shines equally in every direction. So its strength in candela is $L_g$ times the frontal area from wherever it is seen, unless the body stands in the way.

The formula is fitted to spectra that NASA computed for the return of the Hayabusa capsule [64], which is 0.4 m across and was seen from 21° to 43° off its nose. It meets their light at five heights from 74 to 45 km, from 11.7 to 7.2 km/s, within 14%. That is against our own reading of their figure, which follows the foot of the bands and leaves out most lines of single atoms, so the true sum may be a quarter higher. The proportion to $R_e$ is our own step from there to other sizes: the depth of a transparent layer grows with the nose radius.

**Outside the fit** (all Tuned). It covers $\rho$ from 4.6e−5 to 2.0e−3 kg/m³. For other densities and below 7.2 km/s the formula goes on as it is. Above 11.7 km/s take $L_g$ at that speed and raise it as the radiative heating of AER-M14 rises from there, in the same air and with the same nose. For other worlds we have no source. There the gas has 1 cd/m² for each W/m² of the radiative heating of AER-M14. For a nose of 1 m at 60 km above the Earth this ratio is about 11 at 9 km/s and 0.8 at 14 km/s. The color is the violet of cyanogen, 0.5 : 0.35 : 1, at Mars, Venus and Titan, and the pink of hydrogen, 1 : 0.3 : 0.5, at the giant planets.

**Behind the body** the gas is cooler and thin. Moving the edge of NASA's calculation back by one capsule length changed nothing worth noting. So the wake starts with $0.05\,L_g$ at the shoulder and fades with a length of three body diameters. A crew sees it through a window that looks aft. It has the color of the gas ahead down to 7 km/s and turns to an orange pink, 1 : 0.4 : 0.3, at 5 km/s. A crew member of the Shuttle described that change [65].

**The trail** is air that has been through the shock and glows on, behind every body and whatever its shield is made of. A watcher in Texas saw the Shuttle come home before dawn in February 1984. Its head was as bright as Jupiter. The trail was orange at first and then yellow, about 185 km long, and still there after 30 to 40 s [65]. Each second of flight lays down 1/150 of the strength that the gas has at that moment, in candela and in the color 1 : 0.4 : 0.1. It fades with a time constant of 15 s, so a steady trail holds a tenth in all. It is as wide as the body at first and widens by 10 m/s. A shield that loses char also sheds grains. They add a shorter and brighter tail: a tenth of the shield's own light, in its color, spread over the last 0.2 s of the path (all Tuned).

**What it means for the player.** On a small capsule at 58 km and 10.7 km/s the shield, near 3,000 K, is about 45 times as bright as the gas. On one of Apollo's size it is only 2.5 times as bright, so the gas shows. In a return from low orbit a capsule like Mercury has a shield near 1,900 K, which is a hundred times dimmer than one at 3,000 K and a deeper orange, and the pink gas has a little under half its light.

**What it gets wrong.** NASA's spectra leave out cyanogen, which forms where the shield burns away and adds violet light near 388 and 420 nm. An aircraft measured the same flight. Between 550 and 700 nm the sum of gas and shield computed by NASA is 1.3 to 1.8 times what was measured at 58 km, and up to 1.3 times at 51 km. Our own chain, with a shield of the PICA class in place of Hayabusa's denser one, gives 3.2 and 1.8 times at 600 nm, after the air between the two has taken a quarter of the light. The wall temperature decides that, since 100 K change this light by about 30%. AER-V53 asks for the comparison with the right shield. The gas was never tested alone. The nearest thing is the Shuttle over Texas, seen by eye [65]. It flew at 4.9 km/s, about 60 km up and 190 km from the watcher. With a frontal area of 240 m² and an $R_e$ of 1 m, both our estimates, the formula gives magnitude −2.1 before the air has taken its share, and Jupiter had −2. The hot nose and wing edges add light of the same order, so this shows only the order of magnitude.

## 6. Behavior under time warp

| Regime | Atmosphere and weather | Forces | Heating and heat shield | Plasma, breakup |
|---|---|---|---|---|
| Live, Fast | Every model, looked up at each integrator stage. Turbulence at 10 ms. | Tables at each of four Runge–Kutta stages, 10 ms | Flux at 50 ms, averaged over the stages, then the implicit solve | On |
| Coast | AER-M2 and M3 with the seeded departure. No gust or turbulence. | Free-molecular drag and lift for the declared attitude mode | $\tfrac12\rho V^3$ on the projected area, sent as HEAT averaged over the step | Off |
| Campaign | AER-M2 or M3 sampled around the orbit | Drag area per mass and density to document 01's averaged model. AER-M13's closed form for aerobraking passes. | One number per pass | Off |

**The Coast limit.** Coast is allowed below 0.01 Pa of dynamic pressure. On Earth at moderate activity a circular orbit reaches that at 192 km. A capsule returning from the Moon at 11 km/s crosses it at 214 km, about 2 minutes and 10 seconds before peak heating.

**Drag in Coast and Campaign.** Density is a deterministic function of altitude, latitude, solar hour angle, day and activity, at about 400 operations a call, so document 01 can call it at 48 points per orbit. For each attitude mode of GNC-M8 we supply the drag area and center of pressure averaged over the directions that the mode presents to the flow, at 32 points per orbit or spin. For a tumbling craft the average runs over all directions. The averaged decay rate is

$$\dot a=-\frac{a^2}{\mu}\,\frac{C_DS}{m}\,\big\langle\rho\,|\mathbf V|^2\,v\big\rangle$$

with $a$ here the semi-major axis, $v$ the inertial speed and the average taken over 48 equal time steps of one orbit. The samples must include the change in height from the planet's flattening and from the short-period effect of $J_2$. A circle of constant radius gives 8.5% too little decay at 420 km. Sampling one drag-free orbit with $J_2$, then lowering it by the accumulated decay and turning it by the nodal rate, agrees with full integration to 0.2% after three days in 6-hour steps (AER-V9). Document 01's ORB-M9 applies the same correction.

**Delegated flights.** A flight job ([foundations 4.4](00-foundations.md#44-delegated-flights)) reads the same seeded fields as Live, so it meets the same wind, clouds and density. The jobs behind a certified table spread their weather with the six forecast patterns of section 7, and the table is read at the forecast for the flight's own site and time. This document's entries in the table are the peaks of $q\,\alpha_T$, deceleration and canopy load, and as wear the recession and char depth of each zone. When the player opens such a flight, only these carry the table's scale factors. Speeds, temperatures and the air come from the job unchanged. A launch rule of AER-M6 broken on the day is a no-go at a commit gate, so it stops the clock.

**Hand-offs.**

- **Live to Coast,** on leaving an atmosphere: dynamic pressure below 0.01 Pa and no parachute out. The heat-shield nodes keep conducting with the same solver at a 1 s step until the largest temperature difference through the thickness is below 20 K. They then become one node with the same heat content, which document 06 owns from there.
- **Coast to Live:** that node becomes 25 nodes at its temperature. Char fraction and recession are stored and never change in Coast.
- Parachutes, turbulence and capsule oscillation can't be warped past. Fast runs them at full rate.

## 7. Interfaces, cost and limits

### Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Position, velocity, gravity, solar hour angle (01); daily and 81-day F10.7 and 3-hour Kp (08), used at Earth only | Density, temperature, pressure, sound speed, wind and gust, composition, dust optical depth and fall rate, cloud state, surface electric field, sea state, $L_{plasma}$ in dB per antenna. Each sonic boom as an event: listener, time, rise, duration and time of the front (AER-M20). Luminance and color of the gas ahead, the wake and the tail (AER-M21) |
| MASS | Mass, center of mass, inertia | Mass lost to ablation |
| PLUME | Position, thrust, exit pressure, exit radius and propellant class per engine (02) | |
| FORCE | | Aerodynamic force and moment, and parachute force at its attachment, one entry each. Normal force and its slope for 24 segments. Outside pressure and cavity pressure for each external panel, and base pressure. In Campaign, drag area over mass per attitude mode and density as a function to call. |
| HEAT | Skin temperatures (06) | Flux into skin zones, heat out of each shield's back face, breach heat, base heating |
| GROUND | Terrain height, slope and surface class (09) | |
| HEALTH | Missing tiles, holes, jammed fins, torn canopy, canopy strength | |
| FLUID | Coolant available | Coolant used |
| COMMAND | Flap, fin and parachute commands | |
| PREDICT | | To document 15: forecast errors, as below |

Document 05 gets the moment slope about the current center of mass from the 24 segment slopes and their positions: $M_\alpha=\sum N_{\alpha,i}(x_i-x_{cg})$. Document 03 also reads hinge moments, dynamic pressure and buffet pressure with FORCE. Buffet pressure is $0.03\,q$ root-mean-square on segments behind a shoulder steeper than 15° between Mach 0.8 and 1.2, and $0.005\,q$ elsewhere (Tuned).

### Forecast errors for document 15

A forecast is the truth plus an error with the same shapes as the seeded fields, so six patterns per flight phase carry all of it. Pattern $k$ has the shape $\sigma(z)\,w_k(z)/\sqrt{\sum_jw_j^2}$, the share of lattice height $k$. Its coefficient is a unit normal draw, keyed by site and time of issue, times $\varepsilon=\min(1,\,0.1+0.1\,t_d)$, with $t_d$ the lead time in days (Tuned).

| Phase | The six patterns | $\sigma(z)$ |
|---|---|---|
| Ascent, booster return, descent under parachute | Eastward and northward wind at 0, 10 and 20 km | Random part of the wind, AER-M5 |
| Entry | Density at 0, 20, 40, 60, 80 and 100 km | $\sigma_\rho$, AER-M1 |

Above 120 km the error comes from the forecast of the Sun instead. AER-M2 then runs with the spreads of F10.7 and Kp from [SWX-M15](08-space-weather-and-radiation.md#swx-m15-forecasts-and-warnings), which are two coefficients in place of the six. Three days ahead at F10.7 = 150 they are 11 flux units and 1.3, and together move the density at 400 km by 16%.

On a body without weather stations or an orbiter watching its weather, $\varepsilon=1$. The error in the agency's idea of a planet's mean atmosphere is separate and belongs to document 14.

### Computing cost

| Model | Level | State, 64-bit values | Operations per evaluation | Longest step |
|---|---|---|---|---|
| Atmosphere below 120 km, or any table planet (M1, M3, M4) | F1 | 2 | 60 | 10 ms Live |
| Thermosphere (M2) | F1 | 0 | 400 | set by document 01's integrator |
| Seeded field, per call | F1 | 0 | 450, or 900 with height | on demand |
| Random part of wind and density (M1, M5) | F1 | 0 | 2,700, or 150 while the lattice draws are cached | 10 ms |
| Gust and turbulence (M5) | F2 | 6 | 80 | 10 ms |
| Cloud and wind at one point (M6) | F1 | 0 | 2,400 | 60 s |
| Storms within 18.5 km of a site (M6) | F1 | 0 | 25,000 | 60 s |
| Coefficients: body plus 4 effectors, with bridging (M7 to M11) | F1 | 0 | 700 | 10 ms |
| Coefficient build-up in the editor (M8) | F2 | 0 | 60 million per table | not in flight |
| Panel cavity, each (M8) | F2 | 1 | 40 | 20 ms |
| Parachute, each (M12) | F2 | 6 | 50 | 10 ms |
| Planner trajectory (M13) | F2 | 7 | 2.5 million per run | 0.5 s |
| Heating, 16 zones (M14, M15) | F2, F1 | 16 | 1,200 | 50 ms |
| Breach, each (M16) | F2 | 3 | 60 | 50 ms |
| Heat shield, per zone (M17) | F2 | 53 | 9,000 | 50 ms |
| Plasma (M18) | F1 | 0 | 20 per antenna | 50 ms |
| Fragment (M19) | F2 | 12 | 300 | 100 ms |
| Sonic boom, per body and listener (M20) | F1 | 0 | 5,000 | 100 ms, only above Mach 1.05 |

A vehicle on entry with 16 zones needs about 880 values and 3.3 million operations per second: 0.34 million for forces (four stages, 100 steps per second) and 2.9 million for the heat shield. That is 33,000 per 10 ms step on average, roughly 15 to 30 microseconds on one core, where the whole vehicle step may take 2.25 ms and aims at 0.25 ms. Coefficient tables take 0.1 to 1.2 MB per vehicle type.

Every loop has a fixed count: 4 passes in the heat-shield solve, 120 trial angles for the cone shock, and 25 outer by 26 inner steps in the equilibrium-air tool, which runs offline only. The shared math library must supply exponential, logarithm, power, sine, cosine, the error function and the inverse normal distribution.

### Limits handed to document 10

This document supplies the peak or accumulated value. Document 10 holds the true limit per serial number, and those marked "at build" are fixed when the unit is made.

| Quantity | Limit | What fails |
|---|---|---|
| $q\,\alpha_T$, Pa rad | $(q\alpha)_{safe}$ from document 03, designed for 3,000 by default | Structure in ascent |
| Pressure under a panel less pressure outside | Venting rating of the panel, from document 03 | Panel or fairing tears off |
| Fin or flap hinge moment | Actuator rating | Control surface stalls or jams |
| Zone surface temperature $T_w$ | Material table in AER-M17, at build | Reusable shield degrades or melts (F27) |
| Bondline temperature | 450 K tile, 523 K PICA, 533 K Avcoat, at build | Bond lets go, tile or block is lost (F27) |
| Virgin thickness left in any zone | 0 | Burn-through, opens a breach (F27) |
| Stagnation pressure on ablator | 130 kPa for PICA class | Spallation: recession rate ×3 (Tuned) |
| Pyrolysis gas flow under low surface flux | Char strength, at build | Char loss |
| Breach area, and temperature of the node behind it | 750 K aluminum, 1,700 K steel | Structure behind the hole |
| Parachute peak load over the rated load of its stage | About 1.5, at build | Canopy tears (F30) |
| Parachute Mach number while open | Table in AER-M12 | Oscillation and damage, then tear (F30) |
| Lightning exposure $X$ | Threshold fixed per site and hour | Strike (F31) |
| Deceleration | To 03 for structure, 07 for crew | |

The Artemis I heat shield lost char because gas could not escape a low-permeability Avcoat between the two heating pulses of its skip entry [33]. The model reproduces the condition, since pyrolysis goes on while the surface flux is low and gas flow rises relative to recession. For a low-permeability char, document 10 compares $\dot m_g\delta_c/\kappa$ with char strength, where $\delta_c$ is char depth and $\kappa$ a permeability constant per material batch (Tuned).

## 8. Validation

"Checked" cases run today in the script. The entries use this document's atmospheres, panel coefficients and heating, with the vehicle, the entry state and, where stated, the measured air of the flight as input. Mass and area of the Mars Science Laboratory (MSL) are from [22], and Pathfinder's entry state is from [38]. For Apollo 11, Artemis I and MSL the bank history was not available in a form we could use, so a constant bank was solved to match the flown range. The range is then an input, and the other results are the test. For Artemis I the density is also set 10% below standard, as the flight's own reconstruction reports [2]. The Galileo entry uses the temperature profile, the mass loss and the change in diameter that the probe measured [36].

"Provisional" is a pass against a reference value we could not confirm from an opened source. "Fit" is a case whose input, range or tolerance was chosen with the answer known. Neither counts as a pass.

| ID | Case | Computed | Published | Error | Tolerance | Result |
|---|---|---|---|---|---|---|
| AER-V1 | US1976 density at 30, 36, 42, 48 km | 1.8410e−2 … 1.3167e−3 | same digits [25] | <0.01% | 0.1% | PASS |
| AER-V2 | Closed form against the US1976 table, 150 to 1,000 km, 8 heights | | [41] | −0.04 to −1.6% | 5% | PASS |
| AER-V3 | Density at 200, 400, 600, 800 km, low activity | 4.12e−13 at 400 km | 4.63e−13 [4] | +4, −11, −1, +16% | 30% | PASS |
| AER-V3 | The same, moderate activity | 1.42e−13 at 600 km | 2.06e−13 [4] | −18, −26, **−31**, −24% | 30% | **MISS** at 600 km |
| AER-V3 | The same, high activity | 1.17e−11 at 400 km | 1.09e−11 [4] | −10, +8, +12, +13% | 30% | PASS |
| AER-V4 | Titan pressure at 44 and 250 km | 11,514 and 29.2 Pa | 11,500 and 30 (unconfirmed) | +0.1, −2.8% | 5% | Provisional |
| AER-V5 | Venus density at 50, 70, 90 km | 1.584, 0.0857, 1.18e−3 | 1.594, 0.0839, 1.15e−3 (unconfirmed) | −0.6, +2.1, +2.8% | 5% | Provisional |
| AER-V6 | Straight ballistic entry against closed form, 10 and 100 ms steps | 419.45 m/s | 419.45 m/s | <1e−6 | 1e−6 | PASS |
| AER-V7 | Panel sphere against closed form: free-molecular with $T_w/T$ of 1 and 0.3, Newtonian | 2.1786, 2.1118, 1.000 | 2.1788, 2.1120, 1 | −0.01, −0.01, 0% | 0.1% | PASS |
| AER-V8 | Slab under constant flux, 24 cells | 2,043.9 K rise | 2,048.8 K | −0.24% | 2% | PASS |
| AER-V9 | Three-day orbit decay at 420 km, averaged against integrated | −245.8 m | −245.3 m | +0.2% | 3% | PASS |
| AER-V10 | Speed lost in one Mars aerobraking pass, closed form against integrated | 2.7622 m/s | 2.7620 m/s | +0.01% | 3% | PASS |
| AER-V11 | Cone fit against exact cones, worst case to Mach 3 | | 1 | +7.4% | 10% | Fit |
| AER-V11 | The same at Mach 5 | | 1 | +16.8% | 10% | **MISS** |
| AER-V11 | Panel rule on slender cones, 5 to 30°, Mach 5 to 10, worst | | 1 | −34% | 10% | **MISS** |
| AER-V12 | Lift-to-drag ratio: MSL at 16°, Apollo at 20° | 0.247, 0.304 | 0.24, the design value at Mach 24 [16], 0.300 [17] | +2.9, +1.3% | 5% | PASS |
| AER-V13 | Tauber–Sutton against the whole Sutton–Hartung table, 10 to 16 km/s, mean | | 1 | +15% | 30% | PASS |
| | the same, worst point | | 1 | a factor of 2.2 | 30% | **MISS** |
| AER-V15 | Opening load of the MSL parachute | 145.8 kN | 153.8 kN [16] | −5.2% | 10% | PASS |
| AER-V16 | Stardust recession near the stagnation point | 4.63 mm | 5.7 mm (unconfirmed) | −18.7% | 20% | Fit |
| AER-V17 | Two Delta II titanium spheres survive entry | 100% of mass | 100% [32] | 0 | 5% | PASS |
| AER-V20 | Stardust: peak load | 32.72 g | 32.89 g [34] | −0.5% | 10% | PASS |
| | time from entry to Mach 1.23 | 136.7 s | 137.9 s | −0.9% | 2% | PASS |
| | altitude at Mach 1.23 | 31.2 km | 31.0 km | +0.6% | 5% | PASS |
| AER-V21 | Apollo 11: peak load | 6.66 g | 6.56 g [17] | +1.6% | 10% | PASS |
| | peak heating | 353 W/cm² | 325 W/cm² | +8.6% | 20% | PASS |
| | total heat | 23.0 kJ/cm² | 30.1 kJ/cm² | −23.6% | 10% | **MISS** |
| AER-V22 | Artemis I: skip apogee | 90.3 km | 87.6 km [2] | +3.0% | 5% | Fit |
| | entry interface to 7.3 km | 885.8 s | 950.1 s | −6.8% | 2% | **MISS** |
| AER-V23 | Pathfinder: peak load | 16.1 g | 15.9 g (unconfirmed) | +1.5% | 10% | Provisional |
| AER-V24 | MSL: peak load | 12.00 g | 12.61 g [16] | −4.8% | 10% | PASS |
| | time to Mach 1.757 | 256.0 s | 259.1 s | −1.2% | 2% | PASS |
| | altitude at Mach 1.757 | 6.66 km | 7.54 km | −11.7% | 10% | **MISS** |
| | dynamic pressure at Mach 1.757 | 555 Pa | 494 Pa | +12.4% | 10% | **MISS** |
| AER-V25 | Huygens: entry to Mach 1.5 | 271.7 s | 268 s [35] | +1.4% | 2% | PASS |
| | descent time under parachutes | 8,684 s | 8,870 s | −2.1% | 2% | **MISS** |
| | landing speed | 4.7 m/s | about 5 m/s | −5.2% | 10% | PASS |
| AER-V36 | Jupiter density 100 and 200 km above 1 bar | 1.39e−3, 2.44e−5 | 1.23e−3, 2.16e−5 [36] | +13.3, +12.9% | 10% | **MISS**, both |
| | Galileo probe: mean deceleration from 110 to 100 km | 220 g | 224 g [36] | −1.4% | 10% | PASS |
| | time from 450 km to 6.352 km/s | 74.7 s | 74.55 s | +0.2% | 2% | PASS |
| AER-V40 | Share of storms overhead from the cloud field against its input | 0.068 | 0.070 | −2.5% | 10% | PASS |
| AER-V42 | Mercury capsule: drag coefficient at Mach 2, 3 and 4.5 | 1.60, 1.65, 1.66 | 1.55, the average above Mach 1 in flight [45] | +3.4, +6.4, +7.2% | 10% | PASS |
| AER-V44 | The same capsule at Mach 0.5, 0.8, 1, 1.2, 2, 4 and 10 | 1.05, 1.05, 1.18, 1.45, 1.60, 1.66, 1.68 | 1.02, 1.15, 1.29, 1.35, 1.50, 1.58, 1.58 in wind tunnels [49] | +3, −9, −8, +8, +7, +5, +6% | 10% | PASS |
| AER-V43 | Atlas–Centaur drawn as a plain cone and cylinder: axial coefficient at Mach 2 | 0.443 | 0.47 [44] | −5.7% | 10% | PASS |
| | the same at Mach 0.6, 1.1, 3 and 5 | 0.246, 0.714, 0.360, 0.296 | 0.32, 0.81, 0.325, 0.25 [44] | −23, −12, +11, +18% | 10% | **MISS**, all four |
| AER-V45 | Peak loads of reefed ringsails, computed over measured, mean of 18 Gemini drops: reefed; from reefed to full | 1.12; 0.95 | 1; 1 [52] | +12; −5% | 15% | Fit, both |
| | the same for three drops of the Century canopy | 1.05; 1.07 | 1; 1 [51] | +5; +7% | 15% | Fit, both |
| AER-V46 | Mercury-Redstone 3: larger of the two loads as the main parachute opens, with a reefed share of 15% cut after 4 s | 4.08 g | 4 g [54] | +2.1% | 10% | Fit |
| AER-V47 | Wind at 12 km that 95% of days stay below, from the means and spreads of the tables: Canaveral in January and July, Kourou in January and July, Kodiak in January | 69.1, 22.2, 28.9, 17.9, 32.6 m/s | 70.1, 22.3, 29.7, 18.2, 33.3 m/s, counted from the soundings [55] | −1.4, −0.4, −2.7, −1.7, −2.2% | 10% | PASS |
| | the same for Kodiak in July | 31.1 m/s | 35.1 m/s [55] | −11% | 10% | **MISS** |
| AER-V48 | Pressure drag of a cone nose three diameters long at Mach 1.6 and 2 | 0.108, 0.096 | 0.108, 0.100 [56] | +0.4, −4.5% | 10% | PASS |
| AER-V49 | Sutton–Graves constant of Earth, Mars, Venus, Titan and Jupiter, 10⁻⁴ kg$^{1/2}$/m | 1.742, 1.903, 1.896, 1.742, 0.656 | 1.748, 1.895, 1.894, 1.747, 0.686, from the report's table II [23] | −0.4, +0.4, +0.1, −0.3, −4.3% | 5% | PASS |
| AER-V50 | Sonic boom of two Apollo returns at five ships: peak rise, computed over measured, mean | 1.00 | 1 [60, 61] | −0.2% | 30% | Fit |
| AER-V51 | The same: duration | 1.23 | 1 [60, 61] | +23% | 50% | Fit |

The rows hold 104 results, because several list more than one height or Mach number. Of these, 9 passes test the mathematics against exact or converged answers and 63 test the models against opened sources, five of these (AER-V47) only the shape of a distribution. A further 6 are provisional, 10 are fits and 16 miss.

Tolerances that differ from the foundations: 30% for the radiative cross-check, because the authors of the formula claim no better than 20 to 30%, and 2 to 3% for V8 to V10, which is the error we accept from an approximation. The foundations have no default for altitudes, for which we used 5 or 10% as shown.

### What missed, and why

- **Moderate solar activity at 600 km.** Jacchia's formula gives a mean exospheric temperature of 1,023 K, and the reference table wants about 1,110 K. Low and high activity show no such gap. Correcting the formula would be a fit to the table we test against.
- **Cone methods at Mach 5.** The quick fit is only used up to Mach 3, and the panel rule reads low on slender noses. The exact cone solution replaces both (AER-M8, M9).
- **The Tauber–Sutton formula** fails outside the range it was made for (AER-M14). The game never uses it.
- **Total heat on Apollo 11.** Our bank is constant from the moment the sink rate eases to 213 m/s, 8 s before the load peak, and flies a lower path than the real guided entry. How the published total was derived isn't known. Banking just after the peak instead gives 6.52 g and 23.2 kJ/cm², so the choice hardly matters. The agreement in peak heating doesn't prove the effective-radius rule either: 53% of the computed peak is radiative, and the cap's true radius of 4.69 m would give 356 W/cm² against 353, because less convection and more radiation cancel. Apollo 4 carried a radiometer (unconfirmed), which can tell them apart (AER-V33).
- **Drag of a launch rocket.** Two errors partly cancel, so the pass at Mach 2 proves little. Without the base, the plain body has 25 to 65% too little drag, because the Atlas engine housings and fairings aren't drawn. The base goes the other way: in flight the exhaust pushes on it from about Mach 1.6, where our law still pulls. The report gives no nozzle areas, so the whole base is counted. Length and nose come from a sister vehicle [46], and halving the assumed Reynolds number moves the total by 3% or less.
- **Artemis I skip.** The real vehicle steered through its second entry, and a constant bank can't follow it. Ours reaches a second peak of 7.9 g. Other reversal times, 5% less lift or 5% less density move the time by less than 6 s. The skip apogee is no test, because matching the range nearly fixes it.
- **Mars Science Laboratory at parachute opening,** 0.9 km too low at the right Mach number. Part of this is the bank history. A bank that eases from 66° to 20° over the same range, in place of a constant 45°, raises the altitude by 0.4 km and lowers dynamic pressure to 534 Pa. Air 15 K warmer raises it by 0.6 km but lowers peak load to 11.4 g and leaves dynamic pressure at 550 Pa. Neither closes the gap alone. The source doesn't state the frame of its entry angle or the datum of its altitude. We take the angle as inertial, since reading it as relative makes every result worse, and the altitude as above the ellipsoid.
- **Huygens descent time,** just outside the tolerance. We used general parachute drag coefficients (0.55 for the canopies, 0.9 for the bare probe), not the flight's.
- **Kodiak's summer wind.** Its strongest July days are rarer and stronger than a normal distribution allows. Over all three sites, all months and the 13 heights from 3 to 15 km the same comparison is 3% low on average and 16% low at worst, over Kodiak in April at 11 km. Above 15 km it runs up to 23% high over Kourou. The means and spreads come from the same soundings as the counted speeds, so AER-V47 tests only whether a normal distribution is a fair shape.
- **Jupiter's density.** Our straight line in temperature between 1 bar and the tropopause is too warm, so the air above stands about an eighth of a scale height too high. For the same reason the probe is 4% slower than in flight when it passes 100 km.

### Targets for the real implementation

| Case | Kind | What to compare | Tolerance |
|---|---|---|---|
| AER-V30 | Component | Shuttle lower centerline heating at 10, 25, 50 and 90% of length on the first flights, including transition near 1,250 s at 25% and 1,300 s at 50% of length [37] | 20% laminar, 30% turbulent |
| AER-V31 | Component | Columbia: a 25 cm hole near wing leading-edge panel 8, time to spar failure | 50% in time |
| AER-V32 | Mission | Space Station decay over 25 to 30 days without reboost, near solar minimum and near maximum, with measured F10.7 and Kp (shared with ORB-V29): the three spans of [oracles/orbit](../../oracles/orbit/README.md#the-space-stations-height), 0.316, 3.740 and 2.600 km | 30% |
| AER-V33 | Mission | Apollo 4: peak load, convective and radiative heating separately, char depth in Avcoat | 10%, 20%, 25% |
| AER-V34 | Mission | Falcon 9 booster return, speed and height against the public webcast from entry burn to landing burn | 3% in speed |
| AER-V35 | Component | Start and end of blackout for an Apollo entry, a Shuttle entry and Mars Science Laboratory | 10 s |
| AER-V36 | Mission | Galileo probe: shield mass lost to ablation, 79 ± 4 kg of 337 kg at entry [36] | 40% |
| AER-V37 | Component | Mars density from 0 to 100 km against the Mars Climate Database at 12 seasons, 4 local times and 3 dust loads | 15% below 50 km, 30% above |
| AER-V38 | Component | Grid-fin and panel tables against published wind-tunnel data | 15% |
| AER-V39 | Component | Base heating of the Saturn V first stage against its flight evaluation reports [39] | A factor of 2 |
| AER-V52 | Component | Drag of the finned RM-10 research body from Mach 0.8 to 2, against NACA Report 1160 | 15% |
| AER-V53 | Component | Light of the Hayabusa capsule at the aircraft that watched it, at 600 nm: 5.4 × 10⁻¹⁰ W/(m² nm) from 240 km when the capsule was at 58 km, and 1.03 × 10⁻⁹ from 199 km when it was at 51 km [64]. It was seen 28.6° and 34.7° off its nose, and the air between took a quarter of the light. The material table first needs a dense carbon–phenolic shield | A factor of 2 |
| AER-V41 | Component | Density at 210 km in the small magnetic storm of February 3 and 4, 2022, which cost most of a batch of Starlink satellites, shared with SWX-V23. The model gives 13% more density at Kp 5 than at Kp 2. | 30% |

## 9. What is uncertain or speculative

- **Inputs that need a second look.** We could not confirm Stardust's 0.827 m diameter and 0.2286 m nose radius, Apollo 11's entry mass (5,486 kg), heading and cap geometry, Orion's mass (9,300 kg) and cap radius, Pathfinder's heading, or Huygens's entry speed and angle (6,040 m/s, 65.4°). Pathfinder's nose radius and diameter are confirmed [42].
- **Untested models:** the bridging form, Tauber's plate formulas, and the pressures on segments and in cavities.
- **Winds away from the three launch sites** come from a formula that is far too windy in summer over Florida. A new site needs its own table.
- **Sonic booms** rest on five measured booms of one capsule. The number that sets their strength was fitted to them, and the shape of a climbing rocket's plume is a guess.
- **Upper air** brings the Space Station down by 0.422, 2.892 and 2.629 km in the three spans of AER-V32, where it really sank by 0.316, 3.740 and 2.600 km: +33% near a quiet Sun, −23% in a month with a magnetic storm, and +1% near an active Sun. So the mission will probably miss its 30% by a little in the quiet span. This is an estimate by the design script with a drag coefficient of 2.2 and the measured F10.7 and Kp [63]. That record isn't in the repository, so the script needs the file as an argument. The formula is weakest at moderate solar activity. Even full models are off by 10 to 20% on a given day (unconfirmed).
- **Radiative heating** beyond Earth and Mars rests on multipliers we chose. At Jupiter it could be wrong by more than a factor of 2.
- **Numbers labeled Tuned** in sections 3 to 5, above all weather, dust storms, grid fins, base heating and antenna factors, give believable behavior and no more.
- **Engines-first drag** rests on one type of booster, and its scale on one flight.
- **Not demonstrated in flight:** aerocapture into orbit and transpiration-cooled orbital shields (Studied), and bare stainless steel as a reusable orbital heat shield (Ground-tested). The game shows a wide band for each. An entry faster than 18 km/s anywhere but Jupiter lies outside every table here, and its heating is a **Speculative** extrapolation.

## 10. Questions for other teams

- **AER-Q12 (executive producer).** Tables extracted from the Mars Climate Database need a legal review of its terms before any is shipped, together with the belt data of SWX-Q4. Until then the game ships only the fallback profile of AER-M3, which is our own fit to published values.

## Appendix: radiative heating table for Earth

Stagnation-point radiative flux in MW/m² for an adiabatic, inviscid shock layer in equilibrium air, copied from Sutton and Hartung [25]. Multiply by 100 for W/cm².

| Density, kg/m³ | Speed, km/s | $R_e$ = 0.23 m | 0.5 m | 1 m | 2.3 m | 5 m |
|---|---|---|---|---|---|---|
| 1.8410e−2 | 9 | 12.83 | 23.89 | 40.93 | 73.86 | 118.4 |
| 1.8410e−2 | 9.5 | 25.78 | 45.17 | 73.76 | 125.9 | 191.1 |
| 1.8410e−2 | 10 | 63.05 | 101.1 | 150.8 | 232.5 | 320.1 |
| 1.8410e−2 | 11 | 246.8 | 346 | 455 | 596.2 | 701.3 |
| 1.8410e−2 | 12 | 542.1 | 717.1 | 892.3 | 1,077 | 1,215 |
| 7.2579e−3 | 9 | 2.711 | 5.032 | 8.889 | 17.49 | 31.51 |
| 7.2579e−3 | 9.5 | 6.64 | 11.15 | 18.24 | 33.12 | 55.72 |
| 7.2579e−3 | 10 | 19.63 | 30.1 | 44.92 | 72.13 | 108.2 |
| 7.2579e−3 | 11 | 84.8 | 118.8 | 160.4 | 223.2 | 288.7 |
| 7.2579e−3 | 12 | 195.1 | 261.1 | 336.1 | 436.8 | 526.4 |
| 7.2579e−3 | 14 | 524.2 | 666.6 | 820.9 | 1,001 | 1,189 |
| 2.9948e−3 | 9 | 0.6467 | 1.153 | 2.008 | 4.008 | 7.657 |
| 2.9948e−3 | 9.5 | 2.002 | 3.212 | 5.012 | 8.851 | 15.28 |
| 2.9948e−3 | 10 | 7.026 | 10.18 | 14.46 | 22.66 | 34.71 |
| 2.9948e−3 | 11 | 31.35 | 42.01 | 55.57 | 78.49 | 105.6 |
| 2.9948e−3 | 12 | 72.86 | 94.29 | 120.8 | 161.8 | 204.7 |
| 2.9948e−3 | 14 | 204.4 | 251.8 | 309 | 410.5 | 494.5 |
| 1.3167e−3 | 9 | 0.1741 | 0.3077 | 0.5193 | 1.012 | 1.936 |
| 1.3167e−3 | 9.5 | 0.6803 | 1.084 | 1.644 | 2.758 | 4.588 |
| 1.3167e−3 | 10 | 2.674 | 3.882 | 5.377 | 8.017 | 11.85 |
| 1.3167e−3 | 11 | 12.39 | 16.5 | 21.19 | 28.97 | 39.05 |
| 1.3167e−3 | 12 | 29.58 | 37.45 | 46.39 | 60.98 | 78.56 |
| 1.3167e−3 | 14 | 86.03 | 102.5 | 127.8 | 161.7 | 199.2 |
| 1.3167e−3 | 16 | 172.6 | 196 | 240 | 295.3 | 352.2 |
| 6.3137e−4 | 9 | 0.05316 | 0.09716 | 0.1632 | 0.3062 | 0.5744 |
| 6.3137e−4 | 9.5 | 0.2582 | 0.4147 | 0.6268 | 1.029 | 1.651 |
| 6.3137e−4 | 10 | 1.064 | 1.598 | 2.239 | 3.293 | 4.707 |
| 6.3137e−4 | 11 | 5.09 | 7.006 | 9.059 | 12.15 | 15.98 |
| 6.3137e−4 | 12 | 12.5 | 16.35 | 20.24 | 25.92 | 32.7 |
| 6.3137e−4 | 14 | 38.39 | 46.69 | 54.47 | 69.61 | 85.32 |
| 6.3137e−4 | 16 | 80.04 | 92.17 | 108.3 | 129.1 | 154.1 |
| 6.3137e−4 | 18 | 137 | 150.9 | 164.6 | 200 | 234.4 |
| 3.0592e−4 | 9 | 0.01518 | 0.02926 | 0.05156 | 0.09884 | 0.1822 |
| 3.0592e−4 | 9.5 | 0.09802 | 0.1618 | 0.247 | 0.4021 | 0.6324 |
| 3.0592e−4 | 10 | 0.402 | 0.6277 | 0.9077 | 1.36 | 1.94 |
| 3.0592e−4 | 11 | 1.974 | 2.86 | 3.822 | 5.196 | 6.784 |
| 3.0592e−4 | 12 | 4.996 | 6.872 | 8.765 | 11.3 | 14.11 |
| 3.0592e−4 | 14 | 16.07 | 20.65 | 24.72 | 29.69 | 37.2 |
| 3.0592e−4 | 16 | 34.78 | 42.58 | 48.54 | 55.1 | 68.1 |
| 3.0592e−4 | 18 | 60.87 | 72.03 | 79.27 | 91.7 | 100.5 |
| 1.4713e−4 | 9 | 4.083e−3 | 8.107e−3 | 0.01484 | 0.0301 | 0.05611 |
| 1.4713e−4 | 9.5 | 0.03567 | 0.0607 | 0.09651 | 0.1612 | 0.2503 |
| 1.4713e−4 | 10 | 0.1442 | 0.2347 | 0.3497 | 0.5428 | 0.7805 |
| 1.4713e−4 | 11 | 0.6968 | 1.074 | 1.511 | 2.148 | 2.845 |
| 1.4713e−4 | 12 | 1.8 | 2.672 | 3.585 | 4.81 | 6.056 |
| 1.4713e−4 | 14 | 6.02 | 8.454 | 10.65 | 13.23 | 15.6 |
| 1.4713e−4 | 16 | 13.35 | 18.14 | 21.81 | 25.59 | 30.5 |
| 1.4713e−4 | 18 | 23.43 | 31.45 | 36.67 | 41.25 | 47.6 |
| 6.6593e−5 | 9 | 1.004e−3 | 2.016e−3 | 3.759e−3 | 7.889e−3 | 0.0155 |
| 6.6593e−5 | 9.5 | 0.01076 | 0.01891 | 0.03176 | 0.05744 | 0.09484 |
| 6.6593e−5 | 10 | 0.04497 | 0.07685 | 0.1207 | 0.1965 | 0.2939 |
| 6.6593e−5 | 11 | 0.2109 | 0.3463 | 0.5131 | 0.7794 | 1.082 |
| 6.6593e−5 | 12 | 0.5414 | 0.8674 | 1.252 | 1.804 | 2.382 |
| 6.6593e−5 | 14 | 1.847 | 2.867 | 3.947 | 5.27 | 6.465 |
| 6.6593e−5 | 16 | 4.146 | 6.342 | 8.453 | 10.66 | 12.39 |
| 6.6593e−5 | 18 | 7.169 | 11.07 | 14.59 | 17.73 | 20.48 |
| 2.5239e−5 | 9 | 1.833e−4 | 3.698e−4 | 6.922e−4 | 1.476e−3 | 2.983e−3 |
| 2.5239e−5 | 9.5 | 2.193e−3 | 4.055e−3 | 6.975e−3 | 0.01317 | 0.02356 |
| 2.5239e−5 | 10 | 9.373e−3 | 0.01667 | 0.02793 | 0.05058 | 0.0835 |
| 2.5239e−5 | 11 | 0.04585 | 0.07863 | 0.125 | 0.2068 | 0.3096 |
| 2.5239e−5 | 12 | 0.1168 | 0.1951 | 0.3027 | 0.4817 | 0.6938 |
| 2.5239e−5 | 14 | 0.3873 | 0.6393 | 0.9707 | 1.478 | 2.009 |
| 2.5239e−5 | 16 | 0.8626 | 1.419 | 2.12 | 3.245 | 4.141 |
| 2.5239e−5 | 18 | 1.529 | 2.558 | 3.773 | 5.593 | 6.986 |
| 9.6940e−6 | 9 | 3.748e−5 | 7.665e−5 | 1.455e−4 | 3.138e−4 | 6.390e−4 |
| 9.6940e−6 | 9.5 | 4.653e−4 | 8.583e−4 | 1.497e−3 | 2.927e−3 | 5.296e−3 |
| 9.6940e−6 | 10 | 1.929e−3 | 3.406e−3 | 5.746e−3 | 0.0109 | 0.01945 |
| 9.6940e−6 | 11 | 9.155e−3 | 0.01611 | 0.02704 | 0.04958 | 0.08296 |
| 9.6940e−6 | 12 | 0.02462 | 0.04281 | 0.07001 | 0.123 | 0.1943 |
| 9.6940e−6 | 14 | 0.08757 | 0.1464 | 0.231 | 0.3682 | 0.581 |
| 9.6940e−6 | 16 | 0.2049 | 0.3306 | 0.5035 | 0.8223 | 1.214 |
| 9.6940e−6 | 18 | 0.3536 | 0.585 | 0.8757 | 1.434 | 2.096 |

## Sources

"Read" means the page or report was opened for this document. "Abstract only" and "Listed" (found in a search, not opened) say how far each of the others was checked.

1. NOAA, NASA and US Air Force, [*U.S. Standard Atmosphere, 1976*](https://apps.dtic.mil/sti/html/tr/ADA035728/index.html). Listed. The layer constants reproduce the densities printed in [25] to five digits.
2. J. Rea, L. McNamara, M. Kane, [*Orion Artemis I Entry Performance*](https://ntrs.nasa.gov/api/citations/20240000024/downloads/AAS_24_174_Orion_Artemis_I_Entry_Performance.pdf), AAS 24-174, 2024. Read.
3. L. G. Jacchia, [static models of the thermosphere and exosphere](https://ntrs.nasa.gov/citations/19710024820), Smithsonian Astrophysical Observatory Special Report 332, 1971. Read in part: sections on solar activity, day and night, and magnetic activity.
4. ECSS-E-ST-10-04C, *Space environment*, 2008, [Table G-4](https://spenvis.oma.be/ecss/e_st_10_04c/ecss_18_09_04.htm), its [continuation](https://spenvis.oma.be/ecss/e_st_10_04c/ecss_18_09_05.htm) and [activity levels](https://spenvis.oma.be/ecss/e_st_10_04c/ecss_18_10_01.htm). Read.
5. ECSS-E-ST-10-04C, [Venus reference atmosphere summary](https://spenvis.oma.be/ecss/e_st_10_04c/ecss_18_07_02.htm). Read. It prints 753.3 K at the surface where other sources give about 735 K.
6. European Space Agency, [release on the Huygens atmospheric structure results](https://www.eurekalert.org/pub_releases/2005-11/esa-tts113005.php), 2005. Read.
7. Laboratoire de Météorologie Dynamique, [Mars Climate Database v6.1 design document](https://www-mars.lmd.jussieu.fr/mars/info_web/ddd_MCD_v6.1.pdf). Listed.
8. NASA, [Mars-GRAM 2010 users guide](https://ntrs.nasa.gov/api/citations/20140003184/downloads/20140003184.pdf). Listed.
9. Planetary Data System, [Viking lander sol-averaged surface pressure](https://atmos.nmsu.edu/data_and_services/atmospheres_data/MARS/viking/sol_avg_sur_press_data.html). Listed.
10. NASA, [SLS-SPEC-159, *Cross-Program Design Specification for Natural Environments*, revision H](https://ntrs.nasa.gov/api/citations/20205007447/downloads/SLS-SPEC-159%20Cross-Program%20Design%20Specification%20for%20Natural%20Environments%20(DSNE)%20REVISION%20H.pdf), 2020. Read in part: section 3.2.5, winds aloft and discrete gusts.
11. MathWorks, [Dryden Wind Turbulence Model (Continuous)](https://www.mathworks.com/help/aeroblks/drydenwindturbulencemodelcontinuous.html). Listed.
12. NASA, [Falcon 9 Crew Dragon launch weather criteria fact sheet](https://www.nasa.gov/wp-content/uploads/2021/07/falcon9_crewdragon_launch_weather_criteria_fact_sheet.pdf). Read.
13. NASA, [NASA-STD-4010A](https://standards.nasa.gov/sites/default/files/standards/NASA/A/0/NASA-STD-4010A-Approved.pdf), lightning launch commit criteria. Listed.
14. R. Stewart, *Introduction to Physical Oceanography*, [section 16.4, Ocean-Wave Spectra](https://geo.libretexts.org/Bookshelves/Oceanography/Introduction_to_Physical_Oceanography_(Stewart)/16:_Ocean_Waves/16.4:_Ocean-Wave_Spectra). Read.
15. J. N. Moss, F. A. Greene, K. A. Boyles, [*Orion Aerodynamics for Hypersonic Free Molecular to Continuum Conditions*](https://ntrs.nasa.gov/citations/20060056443), AIAA 2006-8081, 2006. Abstract only.
16. D. W. Way, J. L. Davis, J. D. Shidner, [*Assessment of the Mars Science Laboratory Entry, Descent, and Landing Simulation*](https://ntrs.nasa.gov/api/citations/20130010129/downloads/20130010129.pdf), AAS 13-420, 2013. Read.
17. NASA, *Apollo by the Numbers*, SP-4029, [Entry, Splashdown and Recovery](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-40_Entry_Splashdown_and_Recovery.htm). Read.
18. Defense Technical Information Center, [ADA422334](https://apps.dtic.mil/sti/pdfs/ADA422334.pdf), grid-fin aerodynamics. Listed.
19. A. M. Korzun, J. R. Cruz, R. D. Braun, [*A Survey of Supersonic Retropropulsion Technology for Mars Entry, Descent, and Landing*](https://ssdl1.gatech.edu/sites/default/files/ssdl-files/papers/conferencePapers/IEEE-2008-1246.pdf), 2008. Read.
20. S. Dutta and others, [*Advanced Supersonic Parachute Inflation Research Experiments: Pre-flight Trajectory Modeling and Post-flight Reconstruction*](https://ntrs.nasa.gov/api/citations/20205001100/downloads/aspire_jsr_v6.pdf). Read.
21. H. J. Allen, A. J. Eggers, [study of ballistic missiles entering the atmosphere](https://ntrs.nasa.gov/citations/19930091020), NACA Report 1381, 1958. Listed.
22. M. Schoenenberger and others, [*Assessment of the Reconstructed Aerodynamics of the Mars Science Laboratory Entry Vehicle*](https://ntrs.nasa.gov/api/citations/20130010088/downloads/20130010088.pdf), AAS 13-306, 2013. Read. Entry mass, reference area and trim angle.
23. K. Sutton, R. A. Graves, [*A general stagnation-point convective heating equation for arbitrary gas mixtures*](https://ntrs.nasa.gov/citations/19720003329), NASA TR R-376, 1971. Read in part. Table II and equation 44.
24. A. T. Carroll, A. M. Brandis, [*Stagnation Point Convective Heating Correlations for Entry Into H2/He Atmospheres*](https://ntrs.nasa.gov/citations/20230001036), 2023. Abstract only.
25. K. Sutton, L. C. Hartung, [*Equilibrium Radiative Heating Tables for Earth Entry*](https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf), NASA TM 102652, 1990. Read.
26. M. E. Tauber, K. Sutton, [*Stagnation-point radiative heating relations for earth and Mars entries*](https://ntrs.nasa.gov/citations/19910048758), 1991. Abstract only.
27. M. A. Covington, [*Performance of a Light-Weight Ablative Thermal Protection Material for the Stardust Mission Sample Return Capsule*](https://ntrs.nasa.gov/api/citations/20070014634/downloads/20070014634.pdf). Read.
28. MIRGE-Com project, [TACOT material model source code](https://mirgecom.readthedocs.io/en/latest/_modules/mirgecom/materials/tacot.html). Read.
29. NASA Ames, [TPSX material database](https://tpsx.arc.nasa.gov/Material?id=1). Listed.
30. [*Post-Flight Evaluation of Stardust PICA Forebody Heatshield Material*](https://repository.gatech.edu/entities/publication/91e3b578-1955-4723-921a-23b4fa94d631). Listed.
31. NASA, [RAM C flight experiment report](https://ntrs.nasa.gov/api/citations/19700008892/downloads/19700008892.pdf). Listed.
32. W. Ailor and others, [*Analysis of Reentered Debris and Implications for Survivability Modeling*](https://conference.sdo.esoc.esa.int/proceedings/sdc4/paper/44/SDC4-paper44.pdf), 2005. Read.
33. NASA, [*NASA Identifies Cause of Artemis I Orion Heat Shield Char Loss*](https://www.nasa.gov/missions/artemis/nasa-identifies-cause-of-artemis-i-orion-heat-shield-char-loss), 2024. Read.
34. P. N. Desai, G. D. Qualls, [*Stardust Entry Reconstruction*](https://ntrs.nasa.gov/api/citations/20080008567/downloads/20080008567.pdf), AIAA 2008-1198, 2008. Read.
35. Planetary Data System, [Huygens instrument host description](https://pds.nasa.gov/data/pds3/releases/latest/2020/202010-ppi/zzold/hostHP.CAT). Read. Entry and event times, masses, diameters.
36. F. S. Milos, [*Galileo Probe Heat Shield Ablation Experiment*](https://zenodo.org/records/1235941/files/article.pdf), Journal of Spacecraft and Rockets 34(6), 1997. Read. Entry state, mass loss, and the reconstructed trajectory and atmosphere.
37. C. L. W. Edwards, S. R. Cole, [*Predictions of Entry Heating for Lower Surface of Shuttle Orbiter*](https://ntrs.nasa.gov/api/citations/19830021360/downloads/19830021360.pdf), NASA TM 84624, 1983. Read.
38. J. A. Christian, A. M. Verges, R. D. Braun, [*Statistical Reconstruction of Mars Entry, Descent, and Landing Trajectories and Atmospheric Profiles*](https://ssdl1.gatech.edu/sites/default/files/ssdl-files/papers/conferencePapers/AIAA-2007-6192.pdf), AIAA 2007-6192, 2007. Read. Pathfinder entry state and mass.
39. NASA, [Saturn V launch vehicle flight evaluation report, Apollo 12](https://www.nasa.gov/wp-content/uploads/static/history/afj/ap12fj/pdf/a12-saturn-v-fer.pdf). Listed.
40. M. E. Tauber, [*A Review of High-Speed, Convective, Heat-Transfer Computation Methods*](https://ntrs.nasa.gov/api/citations/19890017745/downloads/19890017745.pdf), NASA TP-2914, 1989. Read. Equations 46, 48 and 56.
41. J. Penn, [atmosphere.m](https://www.github.com/jeremy-penn/Orbital_Mechanics/blob/master/atmosphere.m). Read. A secondary copy of the standard's density table, 0 to 1,000 km.
42. J. N. Moss and others, [*Mars Pathfinder Rarefied Aerodynamics: Computations and Measurements*](https://ntrs.nasa.gov/api/citations/19980030782/downloads/19980030782.pdf), AIAA 98-0298, 1998. Read.
43. NASA Marshall Space Flight Center, [*Saturn V Launch Vehicle Flight Evaluation Report AS-506, Apollo 11 Mission*](https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf), MPR-SAT-FE-69-9, 1969. Read. Table A-4.
44. General Dynamics/Convair, [*Atlas Base Drag Study*](https://ntrs.nasa.gov/api/citations/19660009183/downloads/19660009183.pdf), GD/C-BTD65-089, 1965. Read. Figures 2-5 and 2-6.
45. H. T. Baber, H. S. Carter, R. D. English, [*Flight Test of a Little Joe Boosted Full-Scale Spacecraft Model and Escape System for Project Mercury*](https://ntrs.nasa.gov/api/citations/19670022650/downloads/19670022650.pdf), NASA TM X-629, 1962. Read. Capsule dimensions and drag.
46. NASA Lewis Research Center, [performance evaluation of Atlas-Centaur AC-9](https://ntrs.nasa.gov/api/citations/19680025885/downloads/19680025885.pdf), NASA TM X-1647. Read. Vehicle length and nose fairing.
47. R. Carmichael, Public Domain Aeronautical Software, [tables of the US Standard Atmosphere, 1976](https://www.pdas.com/bigtables.html). Read. Rows from 80 to 125 km.
48. Trantoo project, [missile performance](https://trantoo.sourceforge.net/missilePage.html). Read. Reproduces the base-drag formulas from a Georgia Tech presentation.
49. S. W. Brown, W. C. Moseley Jr., [*Summary of Wind-Tunnel Investigations of the Static Longitudinal Stability Characteristics of the Production Mercury Configurations*](https://ntrs.nasa.gov/api/citations/19710069960/downloads/19710069960.pdf), NASA TM X-491, 1960. Read. Drag from the faired curve of figure 22.
50. Defense Technical Information Center, [AD0745335](https://apps.dtic.mil/sti/pdfs/AD0745335.pdf), report on the design of ringsail parachutes. Read in part, from a poor scan.
51. L. C. Norman, K. L. Suit, [*An Investigation of the Initial Century Series Ringsail Parachute*](https://ntrs.nasa.gov/api/citations/19700026594/downloads/19700026594.pdf), NASA TN D-5968, 1970. Read in part. Drag, drop tests, force histories and tears of the 127 and 128.8 ft canopies, and the safety factors in table A-I.
52. J. Vincze, [*Gemini Spacecraft Parachute Landing System*](https://ntrs.nasa.gov/api/citations/19660020968/downloads/19660020968.pdf), NASA TN D-3496, 1966. Read in part. Drop tests in tables II and III, drag while opening in figure 12.
53. P. R. Delurgio, [*Evolution of the Ringsail Parachute*](https://airborne-sys.com/wp-content/uploads/2016/10/aiaa-1999-1700_evolution_of_the_ringsail.pdf), AIAA 99-1700, 1999. Read in part. Table 1.
54. NASA, [*Proceedings of a Conference on Results of the First U.S. Manned Suborbital Space Flight*](https://ntrs.nasa.gov/api/citations/19720065957/downloads/19720065957.pdf), June 1961. Read in part. Two spikes at main parachute deployment and unreefing.
55. NOAA National Centers for Environmental Information, [*Integrated Global Radiosonde Archive, version 2*](https://www.ncei.noaa.gov/products/weather-balloon/integrated-global-radiosonde-archive). Read. Soundings of Cape Kennedy, Kourou and Kodiak, 1991 to 2020. How the tables were made is in `oracles/seat/README.md`.
56. W. E. Stoney Jr., [*Collection of Zero-Lift Drag Data on Bodies of Revolution from Free-Flight Investigations*](https://ntrs.nasa.gov/citations/19630004995), NASA TR R-100, 1961. Read in part. Figures 11 to 14.
57. R. P. Tye, Dynatech Corporation, [*Thermophysical Properties of Hot Pressed Beryllium*](https://ntrs.nasa.gov/citations/19690028037), 1968. Read in part.
58. NIST-JANAF Thermochemical Tables, [beryllium](https://janaf.nist.gov/tables/Be-001.html). Read.
59. H. W. Carlson, [*Simplified Sonic-Boom Prediction*](https://ntrs.nasa.gov/citations/19780012135), NASA TP-1122, 1978. Read.
60. D. A. Hilton, H. R. Henderson, R. McKinney, [*Sonic-Boom Ground-Pressure Measurements From Apollo 15*](https://ntrs.nasa.gov/citations/19720023246), NASA TN D-6950, 1972. Read.
61. H. R. Henderson, D. A. Hilton, [*Sonic-Boom Ground Pressure Measurements From the Launch and Reentry of Apollo 16*](https://ntrs.nasa.gov/citations/19740023384), NASA TN D-7606, 1974. Read.
62. NASA SP-8021, [*Models of Earth's Atmosphere (90 to 2500 km)*](https://ntrs.nasa.gov/citations/19730018598), 1973. Read in part.
63. GFZ Helmholtz Centre for Geosciences, [*Kp, ap, Ap, SN and F10.7 since 1932*](https://kp.gfz.de/en/data), source 33 of [document 08](08-space-weather-and-radiation.md). License CC BY 4.0, except for the sunspot numbers, which we don't use. Kp from J. Matzka and others, *The geomagnetic Kp index and derived indices of geomagnetic activity*, 2021. F10.7 from the Dominion Radio Astrophysical Observatory and Natural Resources Canada. Read December 2026.
64. M. W. Winter and others, *Radiation modeling for the reentry of the Hayabusa sample return capsule*, 2012, [NTRS 20120011648](https://ntrs.nasa.gov/citations/20120011648). Figures 2, 9, 11, 19 and 23 and table 1, read by eye.
65. P. D. Maley, [*Observing U.S. Manned Orbiters*](https://pauldmaley.com/shuttle/), on the return of STS-11 on 11 February 1984. Read December 2026.
