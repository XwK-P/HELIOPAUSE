# 01 Orbital mechanics

**Every craft moves under the summed gravity of the Sun, planets and major moons, integrated step by step. The Sun, planets and moons themselves follow a precomputed ephemeris (a table of positions over time).** Craft do not attract anything. This is called a restricted N-body model. Patched conics, Lambert solutions and delta-v estimates are planning tools: they give the player a first answer, and the player then corrects it against the real dynamics.

The choice matters because the simpler model is wrong by amounts the player would crash on. A lunar transfer planned with patched conics to pass 100 km above the far side, flown in the full model from the same starting state, arrives 58 to 103 minutes early and passes at 9 km, or hits the Moon with a periapsis 183 or 262 km below the surface, depending on how fast the transfer is (ORB-V12). Lagrange points, halo orbits, distant retrograde orbits, ballistic capture and the decay of low lunar orbits do not exist in patched conics at all. Here they need no special code.

The model has been tested against flight. From one Artemis I state vector, rounded to 1 km, it predicts the spacecraft's position in its distant retrograde orbit four days later to 8 km. It reproduces the Apollo 11 coast to its first midcourse correction within 0.7% in altitude. With the measured lunar gravity field it brings the Apollo 16 subsatellite down in 16 to 50 days for each of 24 tested orientations of its orbit (it lasted about 35), while the Apollo 15 subsatellite, at a different inclination, stays up.

## Decisions

| Topic | Decision | Main number |
|---|---|---|
| Truth model | Restricted N-body in every regime except Campaign close orbits | Patched conics miss lunar periapsis by 91 to 362 km |
| Bodies | JPL DE440 for the Sun, planets and Moon, JPL satellite ephemerides for other moons, refitted to one Chebyshev format | 0.5 m fit error, 139 MB per century, more than half of it Phobos |
| Frames | Dominant body sets the origin. The frame's own acceleration is the second derivative of the same ephemeris polynomial. | Results do not depend on the frame: 1.4 × 10⁻⁶ m over 4 days |
| Gravity detail | Harmonics to degree 8 for Earth, 50 for the Moon, 20 for Mars, zonals only for the giant planets, ellipsoids for small bodies | LRO after one revolution: 6.9 km error without, 0.34 km with degree 26 |
| Live integrator | Velocity Verlet at 10 ms, on an offset from a free-falling anchor | 0.03 m per day in low Earth orbit |
| Coast integrator | Dormand–Prince 8(5,3), adaptive, 1 mm per step | 0.013 m per day in low Earth orbit with 390 steps |
| Campaign, close orbits | Averaged angular momentum and eccentricity vectors, one-day step | Decay within 0.3% and node within 0.003° of Coast after 30 days, for 1/18 of the force evaluations |
| Relativity | One term, from the Sun, always on | Leaving it out costs 28 km per year at 1 au |
| Low-thrust limit | Thrust acceleration up to 0.01 m/s² may run in Coast and Campaign | |

Except where noted, worked numbers come from [`checks/check_01_orbits.py`](checks/check_01_orbits.py), which runs in 40 to 50 s.

## 1. What this document covers and what the player notices

This document owns position, velocity, gravity, Sun direction, eclipse and encounter prediction. It reads thrust from [02](02-propulsion.md), mass from [03](03-structures-and-mass.md), atmospheric density and aerodynamic force from [04](04-aerodynamics-atmospheres-entry.md), and attitude from [05](05-attitude-guidance-navigation-communication.md).

The player notices it in these ways:

- Plans need correcting. A Lambert solution gets close, and a midcourse correction finishes the job, as on real missions.
- Orbits drift for reasons that can be learned and used. Sun-synchronous orbits keep their lighting, geostationary satellites wander north and south, and most low lunar orbits decay.
- Halo, near-rectilinear halo and distant retrograde orbits work, and need station-keeping where they are unstable. The 9:2 near-rectilinear halo orbit comes out with a period of 6.56 days, passing 3,257 km from the Moon's center at its lowest and 71,200 km at its highest.
- Slow routes save propellant. Ballistic lunar transfers use the Sun's pull, which the model includes.
- A burn takes time, and a weak engine pays for it.

## 2. Fidelity decisions

Sizes are from the script. "Sunlight" is for 0.01 m²/kg.

| Acceleration, m/s² | LEO 400 km | GPS altitude | GEO | Moon, 100 km |
|---|---|---|---|---|
| Central body | 8.7 | 0.56 | 0.22 | 1.45 |
| J₂ | 2.5 × 10⁻² | 1.1 × 10⁻⁴ | 1.7 × 10⁻⁵ | 7.9 × 10⁻⁴ |
| Other harmonics | 1.3 × 10⁻⁴ (C₂₂) | 5.3 × 10⁻⁷ | 8.4 × 10⁻⁸ | 3.5 × 10⁻⁴ (degree 3 to 26) |
| Tide of the Moon (at the Moon: of the Earth) | 1.2 × 10⁻⁶ | 4.6 × 10⁻⁶ | 7.3 × 10⁻⁶ | 2.6 × 10⁻⁵ |
| Tide of the Sun | 5.4 × 10⁻⁷ | 2.1 × 10⁻⁶ | 3.3 × 10⁻⁶ | small |
| Sunlight | 5.9 × 10⁻⁸ | 5.9 × 10⁻⁸ | 5.9 × 10⁻⁸ | 5.9 × 10⁻⁸ |
| Relativity, Earth's term | 1.7 × 10⁻⁸ | 2.8 × 10⁻¹⁰ | 7 × 10⁻¹¹ | |

| Effect | Level and label | Error it leaves |
|---|---|---|
| Point-mass gravity of the Sun, eight planets, Pluto and the moons in the constants file | F2, Established | Asteroid and small-moon pulls, below 10⁻¹² m/s² away from the body itself |
| Harmonics | F2, Measured coefficients | Table in [ORB-M2](#orb-m2-gravity-fields) |
| Sunlight pressure | F2, Established | Planet-reflected light, up to about a third of direct sunlight in low orbit (unconfirmed) |
| Relativity | F2, Established | Earth's term, 1.7 × 10⁻⁸ m/s² in LEO. It shifts the phase of a low orbit by about a meter a day and nobody can notice it. |
| Orbit decay of parked craft | F1, Established | ORB-V16 |
| Solid-Earth and ocean tides, polar motion, precession of the ephemeris pole beyond the IAU models | Left out | A few 10⁻⁷ m/s² in LEO (unconfirmed), which changes no decision |
| Gravity of craft and stations | Left out by the foundations | A station of 10⁹ kg pulls at 6.7 × 10⁻⁶ m/s² at 100 m, which is 43 m of drift in an hour. See ORB-Q5. |

## 3. Models

Vectors are bold. μ is a gravitational parameter (GM) from [constants.md](reference/constants.md), in m³/s². **r** and **v** are position and velocity relative to the current origin body, in m and m/s.

The numbers are fixed identifiers. The text takes the models in the order in which they build on each other. State is counted in 64-bit values per craft, and operations are additions, multiplications, divisions and square roots, estimated from the equations to within a factor of two.

| Model | Level, label | State | Operations | Longest step |
|---|---|---|---|---|
| ORB-M1 Ephemeris, rotation | F2, Measured | 0 (shared tables) | 130 per body position, 330 with velocity and acceleration | any time |
| ORB-M2 Gravity fields | F2, Measured | 0 | 14 (N+1)(N+2) at degree N; about 700 for an ellipsoid | that of the integrator |
| ORB-M5 Other forces | F2, Established | 0 | 500, plus 1,600 for all bodies | that of the integrator |
| ORB-M6 Frames | F2, Established | 1 (origin body) | 20 per switch | none |
| ORB-M3 Live | F2, Established | 20: offset and its rate 6, anchor position and velocity 6, anchor derivative 6, anchor step and time 2 | 5,000 a step near Earth, 76,000 near the Moon | 10 ms, 1 ms in contact |
| ORB-M4 Coast | F2, Established | 16: position, velocity and mass 7, their derivatives 7, step and time 2; plus 50 per stored step | 12 force evaluations a step: 42,000 near Earth, 470,000 near the Moon | set by error control |
| ORB-M7 Shadow | F2, Established | 0 | 150 per shadowing body | that of the integrator |
| ORB-M8 Events | F2, Established | 0 | 5 polynomial evaluations per function and step, 44 per event found | one Coast step |
| ORB-M9 Campaign | F1, Established | 12: **h**, **e**, position angle, mass, time, step, drag area and sunlight area over mass; plus 7 for the entry state | 100,000 a step near Earth, 2.8 million near the Moon | 1 day, ½ day at the Moon |
| ORB-M10 Thrust | F2, Established | 1 (mass, counted above) | 20 | that of the integrator |
| ORB-M11 Planning tools | F1 or F2, Established | not saved with the craft | about 1,000 per Lambert solution | none |
| ORB-M12 Predicted path | F2, Established | not saved | as ORB-M4 | as ORB-M4 |
| ORB-M13 Fleet ledger | F0, Established | 12: six elements, three rates, epoch, mean density, drag area over mass | 400 a step | 10 days |

### ORB-M1 Ephemeris and body rotation

The source for the Sun, planets and Moon is DE440, which spans 1550 to 2650 [1]. DE440 fits lunar laser ranging to about 1.3 cm in recent data and Mars orbiter ranging to about 0.7 m [2]. Past 2650 the game switches to DE441, which runs to the year 17191 and is less accurate for the present century [1]. Other moons use the JPL satellite ephemerides named in the constants file. These cover a shorter span, so an offline job continues each moon system to the end of the campaign by numerical integration with the harmonics in ORB-M2 and refits the result.

All bodies are stored in one format: for each body a fixed segment length, and per segment 14 Chebyshev coefficients for each of x, y and z.

$$\mathbf X(t)=\sum_{k=0}^{13}\mathbf c_k T_k(\tau),\qquad \tau = 2\,\frac{t-t_0}{\Delta}-1$$

Here $t_0$ is the segment start, Δ its length in seconds, and $T_k$ the Chebyshev polynomial of degree k. Velocity and acceleration are the first and second analytic derivatives, with factors 2/Δ and 4/Δ². Planet systems and the Sun are stored relative to the Solar System barycenter, moons relative to their planet system's barycenter, and the planet itself as another member of that system. Evaluate with the Clenshaw recurrence, computing τ from the integer tick count so that no precision is lost.

| Body | Segment, days | MB per century | Body | Segment, days | MB per century |
|---|---|---|---|---|---|
| Mercury | 12.6 | 1.0 | Io | 0.88 | 13.9 |
| Venus | 74.9 | 0.2 | Europa | 1.78 | 6.9 |
| Earth–Moon barycenter | 122 | 0.1 | Ganymede | 3.58 | 3.4 |
| Mars | 137 | 0.1 | Callisto | 8.34 | 1.5 |
| Moon | 9.1 | 1.4 | Enceladus | 0.69 | 17.9 |
| Phobos | 0.16 | 77 | Titan | 5.3 | 2.3 |
| Deimos | 1.26 | 9.7 | Triton | 2.9 | 4.2 |

Segment lengths keep the fit within 0.5 m of a Kepler orbit of the same size. Real orbits carry short-period terms, so the fitting job must measure the error against the source and halve the segment if it exceeds 0.5 m. Phobos and Deimos are streamed in ten-year blocks.

Pole direction and prime meridian come from the IAU working group's 2015 report [3]. For the Moon the script uses its main libration terms, and the sub-Earth point then averages 0.01° from zero longitude with swings of 7.9° and 6.8°, as it should. The 13 lunar terms are pre-tabulated as Chebyshev series of the three angles.

**Asteroids and comets** follow their own Chebyshev tables, made offline from JPL small-body elements. They attract a craft only within 1,000 body radii.

**Out of range.** Beyond the ephemeris span the campaign cannot run. Beyond 1,000 au, or above 0.01 c, [document 12](12-advanced-propulsion-and-deep-space.md) adds relativistic momentum.

### ORB-M2 Gravity fields

**Harmonics.** The potential uses geodesy-normalized coefficients $\bar C_{nm},\bar S_{nm}$ of degree n and order m, with $\bar C_{n0}=-J_n/\sqrt{2n+1}$. The evaluation follows Pines' form, which has no singularity at the poles [4]. Rotate **r** into body-fixed axes, then with $s=x/r,\ t=y/r,\ u=z/r$ and reference radius R:

$$\bar H_{00}=1,\quad \bar H_{11}=\sqrt3,\quad \bar H_{nn}=\sqrt{\tfrac{2n+1}{2n}}\,\bar H_{n-1,n-1},\quad \bar H_{nm}=a_{nm}\,u\,\bar H_{n-1,m}-b_{nm}\bar H_{n-2,m}\ (m<n)$$

$$a_{nm}=\sqrt{\frac{(2n+1)(2n-1)}{(n-m)(n+m)}},\quad b_{nm}=\sqrt{\frac{(2n+1)(n+m-1)(n-m-1)}{(n-m)(n+m)(2n-3)}},\quad k_{nm}=\sqrt{\frac{(n-m)(n+m+1)}{1+\delta_{m0}}}$$

$$c_m+iq_m=(s+it)^m,\quad D=\bar C c_m+\bar S q_m,\quad E=\bar C c_{m-1}+\bar S q_{m-1},\quad F=\bar S c_{m-1}-\bar C q_{m-1}$$

$$\begin{aligned}
A_1&=\sum\rho_n m\bar H E, & A_2&=\sum\rho_n m\bar H F, & A_3&=\sum\rho_n k_{nm}\bar H_{n,m+1}D,\\
A_4&=-\sum\rho_n\left[(n+m+1)\bar H+u\,k_{nm}\bar H_{n,m+1}\right]D, & \rho_n&=(R/r)^n
\end{aligned}$$

$$\mathbf g=\frac{\mu}{r^2}\left[(A_1,A_2,A_3)+A_4\,(s,t,u)\right]$$

$\delta_{m0}$ is 1 for m = 0 and otherwise 0. E and F are zero for m = 0, and $\bar H_{n,n+1}=0$. Sums run from n = 2 to N and m = 0 to n, in that order, always. This excludes the central term, which is added separately. The coefficients $a,b,k$ are computed once.

**How many terms.** The error of stopping at degree N follows from Kaula's rule, in which a coefficient of degree n has a typical size K/n². The real lunar field used here gives K = 2.4 × 10⁻⁴ for degrees 10 to 26. For Earth and Mars K is 1.0 × 10⁻⁵ and 1.3 × 10⁻⁴ (both unconfirmed). Dividing the neglected acceleration by the square of the orbital rate gives a length that is close to the position error after one revolution. For the Lunar Reconnaissance Orbiter (LRO), 31 to 46 km above the surface at periapsis on 10 January 2012, that length is 200 to 480 m at degree 26. The measured error against tracking is 340 m:

| Highest degree used | Point mass | 2 | 8 | 14 | 26 |
|---|---|---|---|---|---|
| LRO position error after one revolution, km | 6.86 | 2.52 | 1.31 | 0.73 | 0.34 |
| After 12 hours, km | 42.6 | 12.9 | 5.8 | 3.8 | 2.4 |

| Body | Altitude, km | Error scale per revolution at N = 8 | N = 20 (Moon 26) | N = 50 |
|---|---|---|---|---|
| Earth | 200 | 74 m | 37 m | |
| Earth | 400 | 48 m | 16 m | |
| Moon | 15 | | 480 m | 317 m |
| Moon | 50 | | 198 m | 77 m |
| Moon | 100 | 335 m | 76 m | 15 m |
| Mars | 200 | 348 m | 121 m | 15 m |

These errors are differences from the real planet. The player never sees them, because the truncated field is the truth of the game and is the same in all regimes. Degree is therefore set by behavior: enough for real orbits to drift, decay and stay frozen the way they do. The degree drops with distance r where the terms left out fall below 10⁻⁹ m/s². The switch is made on |**r**| alone, at the same radii in every regime.

| Body | Highest N | Use N = 20 beyond | N = 8 beyond | N = 4 beyond | N = 2 beyond | Coefficients |
|---|---|---|---|---|---|---|
| Earth | 8 | | always | 5.0 R | 10.3 R | EGM2008 |
| Moon | 50 | 1.7 R | 3.1 R | 6.1 R | 13.6 R | GRAIL GL0660B [5] |
| Mars | 20 | always | 3.1 R | 6.3 R | 14.2 R | GMM-3 [6] |
| Jupiter | 6, zonal | | | | | [7] |
| Saturn | 10, zonal | | | | | [8] |
| Mercury, Venus | 4 | | | | | [9], constants file |
| Uranus, Neptune | 4, zonal | | | | | see note |
| Large moons | 2 | | | | | J₂ and C₂₂ from JPL, where measured |

The game ships the coefficient files, not this table. Unnormalized low-degree values are given for checking a loader:

| Body | R, km | J₂ × 10⁶ | J₃ × 10⁶ | J₄ × 10⁶ | Other × 10⁶ | Status |
|---|---|---|---|---|---|---|
| Earth | 6,378.1366 | 1,082.627 | −2.533 | −1.620 | C₂₂ 1.574, S₂₂ −0.904 | Unconfirmed beyond J₂ = 1,082.63 |
| Moon | 1,738.0 | 203.22 | 8.460 | −9.704 | C₂₂ 22.38, C₃₁ 28.48 | From the GL0660B file [5] |
| Mars | 3,396.0 | 1,956.6 | 31.5 | −15.4 | C₂₂ −54.6, S₂₂ 31.6 | Unconfirmed |
| Jupiter | 71,492 | 14,696.5 | −0.04 | −586.6 | J₆ 34.2 | Unconfirmed |
| Saturn | 60,330 | 16,290.6 | 0.06 | −935.3 | J₆ 86.3, J₈ −14.6, J₁₀ 4.7 | Unconfirmed |
| Uranus | 25,559 | 3,509.3 | | −35.5 | | From [14] |
| Neptune | 25,225 | 3,401.7 | | −33.3 | | From [14] |
| Mercury | 2,439.4 | 50.3 | | | C₂₂ 8.1 | Unconfirmed |
| Venus | 6,051.8 | 4.458 | | | | constants.md |

Always use the reference radius that belongs to the coefficients. Saturn's is not its equatorial radius. The series is used down to the ground, including below the reference sphere: at the lowest point of the Moon the degree-50 terms are 1.33 times their size on the sphere, which is harmless.

**Small bodies.** Harmonics diverge close to an irregular body. Phobos, Deimos, Bennu and other bodies under 100 km across use the exact field of a uniform triaxial ellipsoid with semi-axes a > b > c, which holds from far away down to the surface:

$$g_x=-\mu\,x\,R_D(b^2+\lambda,\,c^2+\lambda,\,a^2+\lambda)$$

and likewise for y and z with the axis's own term last. $R_D$ is Carlson's symmetric elliptic integral, computed with 7 duplication steps using only arithmetic and square roots. λ is the largest root of $x^2/(a^2+\lambda)+y^2/(b^2+\lambda)+z^2/(c^2+\lambda)=1$, found with 60 bisections between 0 and r², or zero for a point inside the ellipsoid. Contact binaries use two ellipsoids. Phobos, at 13.03 × 11.40 × 9.14 km, gets J₂ = 0.108, C₂₂ = 0.016 and a surface gravity of 5.5 to 5.9 mm/s². At the point facing Mars the tide and the spin cut that to 3.5 mm/s². Its Hill radius is 16.6 km, only 3.6 km above that point, so low orbits around Phobos don't exist. Craft use distant retrograde orbits instead, and the model provides those with no extra work. The error is the real body's uneven shape and density, which we expect to be some percent of gravity near the surface (unconfirmed).

### ORB-M5 Forces other than the origin body's gravity

The inertial acceleration of a craft is

$$\mathbf a=\sum_j \mu_j\frac{\mathbf X_j-\mathbf x}{|\mathbf X_j-\mathbf x|^3}+\mathbf g_{harm}+\mathbf a_{sun}+\mathbf a_{rel}+\frac{\mathbf F}{m}$$

- **x** is the craft and **X**_j body j, both relative to the barycenter. The sum always covers the Sun, eight planet systems, Pluto and the Moon. A planet system counts as one mass at its barycenter until the craft is closer than the split distance, where that approximation would err by 10⁻¹¹ m/s²: Earth 0.144 au, Jupiter 0.39, Saturn 0.30, Uranus 0.09, Neptune 0.10, Pluto 0.013. Mars uses its sphere of influence. Inside it, the planet and its moons act separately.
- **g**_harm is the sum of ORB-M2 over every body whose degree-2 acceleration at the craft can exceed 10⁻¹¹ m/s², which is the case out to $r=(3J_2\mu R^2/10^{-11})^{1/4}$: 1.5 million km from Earth, 0.17 from the Moon, 0.73 from Mars, 41 from Jupiter, 29 from Saturn and 8 from Uranus and Neptune. A craft beside Phobos therefore still feels the J₂ of Mars, which is 1.9 × 10⁻⁴ m/s² there.
- **F** is the sum of all FORCE packets, in N, and m the mass in kg.

**Sunlight.** Radiation pressure is $P=\frac{S_0}{c}\left(\frac{au}{d}\right)^2$, which is 4.54 × 10⁻⁶ N/m² at 1 au, with d the distance from the Sun. For a craft described by up to 12 flat plates with area A_i (m²), outward normal **n**_i, specular reflectivity ρ_s and diffuse reflectivity ρ_d, and **ŝ** the direction to the Sun:

$$\mathbf F_{sun}=-P\,f\sum_{i:\ \cos\theta_i>0}A_i\cos\theta_i\left[(1-\rho_{s,i})\,\hat{\mathbf s}+2\left(\rho_{s,i}\cos\theta_i+\frac{\rho_{d,i}}{3}\right)\hat{\mathbf n}_i\right],\qquad \cos\theta_i=\hat{\mathbf n}_i\cdot\hat{\mathbf s}$$

f is the sunlit fraction from ORB-M7. Default reflectivities are ρ_s = 0.2 and ρ_d = 0.1 (Tuned; the vehicle editor replaces them with surface data from [06](06-thermal-and-power.md)). Coast evaluates the plates at the attitude that the declared mode gives at that point of the orbit, averaged over spin and dead band. Campaign and Ledger use a sphere: $F=P f C_r A$ with C_r = 1.3. Solar sails belong to document 12.

**Relativity.** The Sun's first-order term, with **r** and **v** relative to the Sun:

$$\mathbf a_{rel}=\frac{\mu_S}{c^2r^3}\left[\left(\frac{4\mu_S}{r}-v^2\right)\mathbf r+4(\mathbf r\cdot\mathbf v)\mathbf v\right]$$

It is only 1.8 × 10⁻¹⁰ m/s² at 1 au. It still cannot be dropped near a planet. DE440's planets move under relativity, so a craft without the term would drift away from Earth or Moon at that rate, 66 m in ten days.

**Drag** comes from document 04 in the forms listed in section 5.

### ORB-M6 Frames and dominant body

The origin is the dominant body: the smallest sphere of influence that contains the craft. The radius is $r_{SOI}=a\,(\mu/\mu_{parent})^{2/5}$, with a the body's mean orbital radius: 66,200 km for the Moon. A craft enters at 1.0 r_SOI and leaves at 1.1, so it cannot flicker. A body whose r_SOI is smaller than five times its radius, such as Phobos, uses five radii. The switch is

$$\mathbf r_{new}=\mathbf r_{old}+\mathbf X_{old}-\mathbf X_{new},\qquad \mathbf v_{new}=\mathbf v_{old}+\dot{\mathbf X}_{old}-\dot{\mathbf X}_{new}$$

In Live only the anchor is converted; the offset from it stays the same, because all inertial axes are parallel.

In a body-centered frame the integrated equation is

$$\ddot{\mathbf r}=\mathbf a-\ddot{\mathbf X}_{origin}$$

where $\ddot{\mathbf X}_{origin}$ **must be the second derivative of the ephemeris polynomial**, not a sum of point masses. Then every frame describes the same motion and the choice of origin only affects rounding. In the Artemis I test, the Earth-centered and Moon-centered runs, integrated at a tolerance of 10⁻⁵ m to expose the difference, agree to 1.4 × 10⁻⁶ m after four days. With a point-mass sum in its place they differ by 72 m, part of which comes from the rounding of that test ephemeris. Every body in the sum of ORB-M5 must therefore be included at any distance. Dropping Jupiter for a craft in low Earth orbit removes its full pull on the craft but not on Earth.

Subtract **a** and $\ddot{\mathbf X}$ last. Compute **X**_j − **x** as (**X**_j − **X**_origin) − **r**.

### ORB-M3 Live integrator and local anchor

A double-precision number at 150 au has a spacing of 3.9 mm. A craft closing at 1 cm/s moves 0.1 mm per step, so its position would never change: the script shows it moving 0 m in 10 s. Live therefore integrates an offset from an anchor.

- **Free-fall anchor.** A point (**R**, **V**) in the origin body's frame that moves under gravity alone and is advanced by the Coast integrator, ORB-M4, whose dense output gives it at any time. The craft's state is the offset **ρ** = **r** − **R** and its rate **u**.
- **Surface anchor.** A point fixed to the ground at **R**_s, in axes that turn with the body at **ω** (rad/s).

With step h in seconds, each Live step is

$$\mathbf u'=\mathbf u_n+\tfrac h2\mathbf a_n,\qquad \boldsymbol\rho_{n+1}=\boldsymbol\rho_n+h\,\mathbf u',\qquad \mathbf u_{n+1}=\mathbf u'+\tfrac h2\mathbf a_{n+1}$$

$$\text{free fall: }\ \mathbf a=\mathbf g(\mathbf R+\boldsymbol\rho)-\mathbf g(\mathbf R)+\frac{\mathbf F}{m}\qquad \text{surface: }\ \mathbf a=\mathbf g(\mathbf R_s+\boldsymbol\rho)-\boldsymbol\omega\times(\boldsymbol\omega\times(\mathbf R_s+\boldsymbol\rho))-2\boldsymbol\omega\times\mathbf u+\frac{\mathbf F}{m}$$

Here **g** stands for all gravity terms of ORB-M5. In the surface frame it also contains $-\ddot{\mathbf X}_{origin}$. Forces and the Coriolis term at step n+1 use the predicted rate $\mathbf u'+\frac h2\mathbf a_n$, once, with no iteration. For thrust, replace h**F**/m by the exact velocity gain $v_e\ln(m_n/m_{n+1})$ along the thrust direction, where v_e is the effective exhaust velocity in m/s and m the mass before and after the step; half goes to each half-kick. A thruster pulse of impulse J (N s) at time δ after the start of the step adds **J**/m to **u** and **J**(h − δ)/m to **ρ** at the end of the step.

Rules:

1. A craft that feels gravity alone has **ρ** = 0 forever, and its Live path is its Coast path, bit for bit. Sunlight, drag, thrust and contact all enter through **F** and move the craft off its anchor.
2. When |**ρ**| exceeds 10 km, move the anchor to the craft: **R**′ = **R** + **ρ**, **ρ**′ = (**R** − **R**′) + **ρ**, and the same for velocity. This loses nothing, because the rounding error of **R**′ is kept in **ρ**′. A 200 s burn at 5 m/s² with three such moves ends 0.01 mm from a high-order solution. During ascent or a long burn this happens every few seconds to minutes and restarts one Coast step.
3. Craft within 5 km of each other share the anchor of the one with the lowest identifier, and separate at 10 km.
4. Below 1 km above ground, use a surface anchor. Return to free fall above 2 km. Convert with **v** = **V**_body + **ω** × **r** and the rotation matrix.
5. Resolution at 10 km offset is 2 × 10⁻¹² m, far below the 0.1 mm required.

The method is second order and time-reversible, so energy error does not grow with time in free motion. With gravity integrated directly at h = 1 s it is off by 284 m after a day in low Earth orbit, and the error scales as h²: 0.028 m at 10 ms.

### ORB-M4 Coast integrator

The method is Dormand and Prince's order-8 Runge–Kutta pair with 12 stages and 7th-order dense output, known as DOP853. The coefficients are in the published code [10]; do not retype them. State is y = (**r**, **v**), plus mass under low thrust.

Step control, with h the step in seconds and y the six components:

1. Tolerances are $\epsilon_r=\max(10^{-3}\,\mathrm m,\ 10^{-14}|\mathbf r|)$ and $\epsilon_v=\epsilon_r\Gamma$, where $\Gamma=\sqrt{\sum\mu_j/d_j^3}$ (1/s) sums over the Sun, the nearest planet and its moons, and d_j is the distance to body j.
2. Form the two embedded error estimates E₅ and E₃, divided by the tolerances. The error is $err=h\,|E_5|^2/\sqrt{6\,(|E_5|^2+0.01|E_3|^2)}$.
3. Accept if err ≤ 1. The next step is h times 0.9 err^(−1/8), limited to between ¼ and 4. The eighth root is three square roots, so no library function is needed.
4. Round h down to a whole number of 100 ns ticks. Forces at a stage are evaluated at the start tick plus the stage fraction of h, held as a separate double.
5. Never step further than ¼ of the distance to any body other than the origin, divided by the relative speed. This stops a long cruise step from jumping over a small moon. In a test pass 30 km from Phobos error control alone was already enough, so this is cheap insurance: 13% more evaluations on that arc.
6. Start with h = 0.01/Γ.

| Integrator, low Earth orbit, 1 day | Force evaluations | Error, m |
|---|---|---|
| Verlet, 1 s | 86,400 | 284 |
| Runge–Kutta 4, 30 s | 11,520 | 81 |
| Runge–Kutta 4, 10 s | 34,560 | 0.5 |
| DOP853 fixed, 300 s | 3,456 | 0.38 |
| DOP853 fixed, 120 s | 8,640 | 0.0001 |
| DOP853 adaptive, 0.1 m tolerance | 2,641 | 6.3 |
| **DOP853 adaptive, 1 mm tolerance** | **4,681** | **0.013** |

On a geostationary transfer orbit the same tolerance gives 1.8 m after three days. A one-year interplanetary cruise takes 69 steps and 829 evaluations and ends 1.5 m from a converged run, against the 1 km allowed.

**Alternatives.** Gauss–Jackson multistep methods need fewer evaluations per day on near-circular orbits, but their fixed step and long start-up suit neither eccentric orbits nor frequent regime changes. Symplectic methods keep energy bounded over millions of orbits, which nothing here needs.

**The step sequence must depend only on the state.** Real breakpoints, such as a burn starting, cut a step short. The display, the frame rate, the warp factor and other craft read the dense output and never cut a step. Otherwise a different warp history would give different rounding. A save stores h and the last stage derivative.

**Light craft.** For ordinary craft the integrator steps across shadow edges without harm: 0.5 m error per day at 0.02 m²/kg. At 1 m²/kg, a small sail, the error is 165 m per day. If the sunlight acceleration exceeds 10⁻⁶ m/s², the four shadow contacts of each revolution are breakpoints, which cuts that error to 0.05 m.

### ORB-M7 Sun direction, eclipse and solar flux

This model applies to craft outside the atmosphere. With **s** and **b** the vectors from the craft to the Sun and to the eclipsing body, R_S = 695,700 km and R_b the body's mean radius, the apparent radii and separation in radians are $\alpha=\arcsin(R_S/|\mathbf s|)$, $\beta=\arcsin(R_b/|\mathbf b|)$, $\gamma=\arccos(\hat{\mathbf s}\cdot\hat{\mathbf b})$.

| Case | Sunlit fraction f |
|---|---|
| γ ≥ α + β | 1 |
| γ ≤ β − α (umbra, total shadow) | 0 |
| γ ≤ α − β (annular) | 1 − (β/α)² |
| otherwise (penumbra) | $1-\dfrac{\alpha^2\arccos(x/\alpha)+\beta^2\arccos((\gamma-x)/\beta)-\gamma\sqrt{\alpha^2-x^2}}{\pi\alpha^2}$ with $x=\dfrac{\gamma^2+\alpha^2-\beta^2}{2\gamma}$ |

Solar flux is $f S_0 (au/|\mathbf s|)^2$ in W/m². Test the origin body, its parent and its moons, and multiply the fractions. In low Earth orbit with the Sun in the orbit plane, full shadow lasts 36.0 minutes and each penumbra crossing 8 s. In geostationary orbit the longest eclipse is 71.6 minutes, 67.4 of them full shadow. Atmospheric refraction, the planet's flattening and the darker rim of the Sun are left out, which shifts shadow edges by a few seconds (unconfirmed).

### ORB-M8 Events

| Event | Function whose zero is sought |
|---|---|
| Periapsis, apoapsis | **r** · **v**, rising or falling |
| Ascending or descending node | component of **r** along the reference pole |
| Shadow edges | γ − (α + β) and γ − (β − α) |
| Atmosphere entry | dynamic pressure − 0.01 Pa, with density from 04 |
| Sphere-of-influence change | distance to body − r_SOI, or 1.1 r_SOI leaving |
| Closest approach to a body or target | relative position · relative velocity, rising |
| Impact | altitude − terrain height (from 09), evaluated below the highest terrain of the body |
| Launch window | site position · target orbit normal |

Events are found on the dense output of ORB-M4 to one tick. After each accepted step, evaluate the function at 0, ¼, ½, ¾ and 1 of the step. On a sign change, bisect 44 times, which reaches one tick for any step up to 20 days. If there is no sign change but the middle value is closest to zero, run 40 steps of golden-section search for the extremum and test its sign. This catches grazing eclipses and shallow entries. Order simultaneous events by time, then by object identifier. Apsis times on a transfer orbit are right to 0.3 ms, and the interpolant is within 5 mm inside a step.

### ORB-M9 Campaign: averaged orbits

**Where it applies.** Closed orbits with a period under 6 hours and eccentricity under 0.9, whose periapsis stays above the atmosphere-entry event. All other orbits, including geostationary, Molniya, halo and interplanetary ones, use ORB-M4 in Campaign too. Their steps are long, and averaging would lose the resonance with the planet's rotation that moves a geostationary satellite along the equator.

The state is the averaged specific angular momentum **h** (m²/s) and eccentricity vector **e**, which points at periapsis. They have no singularity at zero eccentricity or any inclination, unlike the classical elements [11]. Semi-major axis is $a=h^2/(\mu(1-e^2))$. For a perturbing acceleration **p** (everything except the central term):

$$\dot{\mathbf h}=\overline{\mathbf r\times\mathbf p}+\boldsymbol\Omega_2\times\mathbf h,\qquad \dot{\mathbf e}=\overline{\frac{\mathbf p\times\mathbf h+\mathbf v\times(\mathbf r\times\mathbf p)}{\mu}}+\boldsymbol\Omega_2\times\mathbf e$$

The bar is an average over one revolution at K = 48 equally spaced true anomalies ν, with weight $w=(r/a)^2/(K\sqrt{1-e^2})$. On the orbit, with $\hat{\mathbf P}=\mathbf e/e$, $\hat{\mathbf Q}=\hat{\mathbf h}\times\hat{\mathbf P}$ and $p_\ell=h^2/\mu$:

$$r=\frac{p_\ell}{1+e\cos\nu},\quad \mathbf r=r(\hat{\mathbf P}\cos\nu+\hat{\mathbf Q}\sin\nu),\quad \mathbf v=\frac{\mu}{h}\left(-\hat{\mathbf P}\sin\nu+\hat{\mathbf Q}(e+\cos\nu)\right)$$

If e < 10⁻⁸, take $\hat{\mathbf P}$ along the node line. The 48 terms are summed in order.

**Second-order J₂.** Averaging over an undisturbed ellipse misses terms of order J₂², which would put the node 0.12° wrong after 30 days, more than the 0.1° allowed. Brouwer's theory supplies them [12]. With $\eta=\sqrt{1-e^2}$, $\theta=\cos i$, $n=\sqrt{\mu/a^3}$ and $\gamma_2=\frac{J_2}{2}\frac{R^2}{a^2\eta^4}$:

$$\dot\Omega_2=\tfrac38 n\gamma_2^2\left[(-5+12\eta+9\eta^2)\theta-(35+36\eta+5\eta^2)\theta^3\right]$$

$$\dot\omega_2=\tfrac3{32}n\gamma_2^2\left[-35+24\eta+25\eta^2+(90-192\eta-126\eta^2)\theta^2+(385+360\eta+45\eta^2)\theta^4\right]$$

and $\boldsymbol\Omega_2=\dot\Omega_2\hat{\mathbf z}+\dot\omega_2\hat{\mathbf h}$, with **ẑ** the planet's pole. The script checks the full rates against integration.

**Density must see the real altitude.** J₂ moves the true radius by kilometers from the averaged ellipse, which changes density by several percent. For drag only, add to r

$$\delta r=\frac{J_2R^2}{4p_\ell}\left[\sin^2\! i\cos2u-(3\theta^2-1)\left(1+\frac{e\cos\nu}{1+\eta}+\frac{2\eta}{1+e\cos\nu}\right)\right]$$

where u is the angle from the ascending node, so that $\sin^2 i\cos 2u=\sin^2 i-2(z/r)^2$.

**What goes into p.** Earth and Mars: zonal harmonics (m = 0) up to degree 8, Sun and Moon as third bodies, drag, sunlight with eclipses, low thrust. The Moon and other slow rotators: the same, with Earth (or the parent planet) and the Sun as third bodies, and the full field to degree 30, with the body's orientation at the middle of the revolution, because lunar mascons turn under the orbit once in 27 days and drive the decay. In a two-day test at degree 14 the averaged periapsis followed Coast to 1 m while it changed by 4.7 km.

**Stepping.** Classical fourth-order Runge–Kutta. The step is 1 day (½ day at the Moon) or the time in which the semi-major axis falls by 1 km, whichever is shorter. After each step remove any component of **e** along **h**. In the test, which used an exponential atmosphere with a 60 km scale height, the error in decay with a one-day step is 0.3% while density rises 5%. With two days it is 1.2%.

**Position along the orbit** is carried as a mean argument of latitude λ with $\dot\lambda=n\left[1+\frac32\gamma_2\left(\eta(3\theta^2-1)+5\theta^2-1\right)\right]$. It is an estimate for display, as the foundations allow.

**Entering and leaving.** To enter, propagate the osculating state (the instantaneous one) one revolution forward and one back with ORB-M4 and average **h**, **e** and a at 64 samples per revolution, with weight ½(1 + cos(π t/P)), P being the orbital period and t the time from the middle. Then rescale |**h**| so that a is the averaged one. To leave, build a state from the averaged vectors at the wanted position angle, average it again, add the difference to the input, and repeat twice. This recovers position to 2 mm. Use the same forces as Coast in both directions.

### ORB-M10 Thrust

- Above 0.01 m/s² of thrust acceleration the craft runs in Live or Fast with ORB-M3. Below it, thrust is a term in **p** or **F**/m in Coast and Campaign, with mass as a seventh state, $\dot m=-F/v_e$. Thrust direction is a declared mode: along or against velocity, along ±**h**, toward or away from the Sun, or inertially fixed. Each switch-on or switch-off is a breakpoint.
- An impulse in the planner becomes a real burn that starts early by the time needed for half its Δv: $t_{half}=\frac{m_0v_e}{F}\left(1-e^{-\Delta v/2v_e}\right)$, with F the thrust in N.

The price of a long burn, from a 200 km orbit to a trans-lunar energy of −1.8 km²/s² with a specific impulse of 450 s and thrust along velocity:

| Starting acceleration, m/s² | 10 | 5 | 3 | 2 | 1 | 0.5 |
|---|---|---|---|---|---|---|
| Burn time, s | 225 | 451 | 758 | 1,152 | 2,426 | 5,357 |
| Loss against 3,142 m/s | 5 | 20 | 53 | 114 | 380 | 979 |

The planner shows this loss and offers to split the burn over several periapsis passes when it exceeds 2%.

### ORB-M11 Planning tools

Estimates are F1 and refined solutions F2. All of them read the navigation estimate from 05, not the truth.

| Tool | Method | What it gives |
|---|---|---|
| Lambert solver | Izzo's formulation [13], 8 Householder iterations, zero to three revolutions. Arrival error below 10⁻¹³ au in 200 trials. | Velocity needed between two positions in a given time |
| Porkchop plot | Lambert on a 100 × 100 grid of departure and arrival dates, both branches | Launch energy C3, arrival speed, departure direction |
| Launch window | Site · target normal = 0 (ORB-M8). Inertial azimuth from sin β = cos i / cos φ, with φ the site latitude. | Times, azimuth, and the price of being late: 26 m/s for one minute and 132 m/s for five on a 51.6° orbit |
| B-plane targeting | $\hat{\mathbf S}=\mathbf v_\infty/v_\infty$, $\mathbf B=\hat{\mathbf S}\times\mathbf h/v_\infty$, $\hat{\mathbf T}=\hat{\mathbf S}\times\hat{\mathbf k}/\lvert\cdot\rvert$, $\hat{\mathbf R}=\hat{\mathbf S}\times\hat{\mathbf T}$, with **k̂** the ecliptic pole | Aim point (B·T, B·R) and arrival time, which respond almost linearly to a correction |
| Differential correction | Newton iterations in the full model. Sensitivities from the variational equations $\dot\Phi=\begin{bmatrix}0&I\\\partial\mathbf a/\partial\mathbf r&0\end{bmatrix}\Phi$, minimum-norm step, each step limited to 100 m/s, at most 10 iterations. | The burn that hits the target in the real dynamics |
| Gravity assist | Turn angle $2\arcsin\left(1+r_pv_\infty^2/\mu\right)^{-1}$, r_p periapsis radius; chain of Lambert legs matched in v∞, then differential correction | Tour candidates |
| Free return | Differential correction from a patched-conic guess to a return periapsis at entry altitude | Crewed lunar abort route |
| Rendezvous | Clohessy–Wiltshire equations within 10 km, Lambert beyond | Two-burn transfers, approach corridors |
| Low thrust | Edelbaum [22]: $\Delta v=\sqrt{V_0^2-2V_0V_f\cos(\frac\pi2\Delta i)+V_f^2}$ with V₀, V_f the circular speeds and Δi the plane change in radians. Interplanetary: 40 impulses along a Kepler arc (Sims–Flanagan). | 5,784 m/s from 7,000 km and 28.5° to geostationary; planar 4,471 m/s |
| Libration-point orbits | Families computed offline in the circular three-body problem for 12 body pairs, checked against [21], stored as initial states; then multiple shooting in the real ephemeris, 4 points per revolution over 10 revolutions | Halo, near-rectilinear halo, Lyapunov and distant retrograde orbits, transfers onto them |

The Clohessy–Wiltshire equations describe small relative motion about a circular orbit with rate n (x outward, y along the track, z across):

$$\ddot x-2n\dot y-3n^2x=0,\qquad \ddot y+2n\dot x=0,\qquad \ddot z+n^2z=0$$

After one revolution their error is 3 m at 1 km separation, 283 m at 10 km and 28 km at 100 km, which is why the tool stops at 10 km.

**Delta-v map.** Impulsive, coplanar unless stated. Ascent, landing and gravity losses belong to documents 02, 04 and 09.

| Leg | m/s | Leg | m/s |
|---|---|---|---|
| 200 km orbit to geostationary transfer | 2,455 | 200 km orbit to escape | 3,224 |
| Transfer to geostationary, from 0° / 28.5° | 1,477 / 1,836 | Lunar capture to 100 km, v∞ 0.8 / 1.0 km/s | 811 / 884 |
| 200 km orbit to the Moon | 3,142 | 100 km lunar orbit to a 15 km periapsis, then stop | 19 + 1,692 |

| Hohmann from a 200 km orbit | C3, km²/s² | Departure, m/s | Flight, days | Arrival v∞, m/s | Capture to low orbit, m/s | Window, days |
|---|---|---|---|---|---|---|
| Mercury | 56.7 | 5,555 | 105 | 9,611 | 7,555 | 116 |
| Venus | 6.2 | 3,504 | 146 | 2,707 | 3,318 | 584 |
| Mars | 8.7 | 3,611 | 259 | 2,649 | 2,091 | 780 |
| Jupiter | 77 | 6,305 | 998 | 5,643 | 17,135 | 399 |
| Saturn | 106 | 7,284 | 2,208 | 5,443 | 10,418 | 378 |
| Uranus | 127 | 7,978 | 5,857 | 4,659 | 6,253 | 370 |
| Neptune | 136 | 8,247 | 11,182 | 4,054 | 6,658 | 367 |

Capture is into a circular orbit, at 200 km (Mercury), 300 km (Venus, Mars) or 5,000 km (the giant planets) with no moons and no atmosphere used.

### ORB-M12 Predicted path

The path on the map is ORB-M4 run ahead of the craft, so it is the same path the craft will fly if nothing changes. It is stored as dense-output segments, extended in the background and drawn from the polynomials. A new thrust, drag or attitude mode discards the segments after that time. While an engine runs, the coast after cutoff is recomputed 5 times a second at 1 m tolerance. The display adds the navigation uncertainty from 05, carried along with Φ.

### ORB-M13 Fleet ledger

Background satellites that nobody is watching use Brouwer's closed-form rates for node, periapsis and mean anomaly (first order in J₂ and J₄, second in J₂), and lose altitude at $\dot a=-\bar\rho\,\frac{C_dA}{m}\sqrt{\mu a}$. Here $\bar\rho$ is density averaged over the orbit in kg/m³ and C_dA/m the drag coefficient times area over mass, in m²/kg. In geostationary orbit the ledger charges 41 to 51 m/s a year for north–south station-keeping. An object moves up to ORB-M9 when the player selects it or when anything comes within 1,000 km of its orbit.

## 4. Behavior under time warp

| Regime | What runs | Hand-off |
|---|---|---|
| Live, Fast | ORB-M3 with full forces. The anchor runs ORB-M4. | To Coast: **r** = **R** + **ρ**, rounded once (below 1 nm in Earth orbit). Same gravity model, so energy and angular momentum carry over to rounding. |
| Coast | ORB-M4 with all forces. Drag and sunlight follow the declared attitude mode. | To Live: the craft becomes its own anchor with **ρ** = 0. Nothing changes. |
| Campaign | ORB-M9 for close orbits, ORB-M4 for everything else, ORB-M13 for the background fleet | Through the averaging in ORB-M9. The averaged semi-major axis, plane and eccentricity vector are conserved to better than 1 m and 10⁻⁶. Position along the orbit is conserved on a direct round trip and only estimated after an elapsed interval. |

A craft returned from Campaign before one full revolution has passed is restored from its saved entry state and propagated in Coast. This stops repeated switching from adding small errors.

In the tested cases the tolerances of foundations 4.3 are met: 0.01 m a day against 10 m on a closed orbit, 2 m a year against 1 km in cruise, and 0.3% and 0.003° against 1% and 0.1° in Campaign.

Events come from ORB-M8 in Coast and in ORB-M4 orbits under Campaign. ORB-M9 predicts periapsis altitude, eclipse seasons and re-entry from the averaged state, then hands over to Coast 3 revolutions before the event.

## 5. Inputs and outputs

| Direction | Packet | Contents used or supplied |
|---|---|---|
| In | COMMAND | Declared attitude mode, low-thrust direction mode, planned burns |
| In | MASS | mass, for **F**/m |
| In | FORCE | All sources, in the vehicle frame with the attitude quaternion. In Campaign, 04 supplies instead $\frac{C_dA}{m}$ per attitude mode and density as a function of altitude, latitude, local solar time and solar activity, callable at 48 points. |
| Out | ENV | Position and velocity; latitude, longitude, altitude over the ellipsoid; gravity vector and 3 × 3 gradient; Sun direction, solar flux, sunlit fraction |
| Out | FORCE | Sunlight pressure per plate, with point of application |
| Out | events | Time, type and state for each event in ORB-M8 |

The gravity gradient sent to 05 for torques is the central term, $\frac{\mu}{r^3}(3\hat{\mathbf r}\hat{\mathbf r}^T-I)$, plus J₂. Harmonics of degree 3 to 26, which this leaves out, change it by at most 0.75% in a 100 km lunar orbit and 1.3% at 30 km.

## 6. Computing cost

Section 3 lists state and operations per step. Trigonometric functions count as 40 operations.

| Item | Operations |
|---|---|
| One body from the ephemeris, position only | 130 |
| All 10 bodies, with attraction | 1,600 |
| Harmonics | 1,260 at N = 8; 6,500 at N = 20; 37,000 at N = 50 |
| Rotation, relativity, eclipse, sunlight | 500 |
| **One force evaluation near Earth / near the Moon** | **about 3,400 / 39,000** |

| Use | Rate | Load per craft |
|---|---|---|
| Live, near Earth or Moon | 100 steps a second, each with gravity at the craft and at the anchor | 0.5 or 8 million operations a second |
| Coast at 100,000×, low Earth orbit | 4,700 evaluations a day, 1.16 days a second | 18 million a second |
| Coast at 100,000×, low lunar orbit | about 5,000 a day | 230 million a second |
| Campaign at 10,000,000×, low Earth orbit | 4 rate evaluations a day × 48 points | about 12 million a second |
| Campaign at 10,000,000×, low lunar orbit | 8 a day × 48 points at degree 30 | about 650 million a second |
| Ledger at 10,000,000× | 400 per 10-day step | under 0.01 million a second |
| Cruise, one year | 829 evaluations | 2 million in all |
| Lunar transfer prediction | about 1,000 evaluations | 4 million per prediction |
| Porkchop plot | 20,000 Lambert solutions | about 20 million |

The expensive case is a low lunar orbit under high warp: more than a few such craft will hold the warp factor down. The background fleet must use the ledger, where ten thousand satellites cost about as much as three craft in Coast.

A stored Coast step takes 400 bytes, so a day in low Earth orbit is 156 kB.

**Determinism.** Iteration counts are fixed everywhere: 44 bisections, 60 bisections, 7 duplications, 8 Householder steps, 2 exit-map passes. Only ORB-M4 adapts, and its control uses arithmetic and square roots alone. Sine, cosine, arcsine and arccosine come from the shared math library. Bodies are summed in a fixed order: Sun, Mercury to Pluto, then moons by identifier. Fused multiply-add must be either required or forbidden for all platforms.

## 7. Limits that feed the failure model

| Quantity | Limit | Consequence |
|---|---|---|
| Altitude over terrain | 0 m, with impact speed and angle | Impact, passed to 09 for a landing or to 10 |
| Dynamic pressure in Coast | 0.01 Pa | Leaves Coast; entry handled by 04 |
| Eclipse duration, s | The vehicle's design eclipse | Battery depth of discharge (06) |
| Predicted time to entry or impact, days | 30 days for a crewed craft without a planned burn | Warning, warp stop |
| Station-keeping offset | The control box: default ±0.1° in geostationary, 50 km for halo orbits (Tuned) | Orbit lost, with the cost to return shown |
| Station-keeping propellant, m/s left | 0 | Drift begins; the orbit decays or departs |

## 8. Validation cases

"Checked" means that the script reproduces it now.

| ID | Case | Kind | Computed | Reference | Tolerance | Status |
|---|---|---|---|---|---|---|
| ORB-V1a | Coast, LEO, 1 day | Analytic | 0.013 m | closed form | 1 m | Checked, pass |
| ORB-V1b | Coast, transfer orbit, 3 days | Analytic | 1.8 m | closed form | 10 m | Checked, pass |
| ORB-V1c | Live, LEO, 1 day at 10 ms (scaled from 1 s) | Analytic | 0.028 m | closed form | 1 m | Checked, pass |
| ORB-V2a, b | Energy and polar angular momentum with J₂ to J₄, 1 day | Analytic | 1.3 × 10⁻¹⁰, 0.7 × 10⁻¹⁰ | 0 | 10⁻⁹ | Checked, pass |
| ORB-V3 | Apsis times | Analytic | 0.28 ms | closed form | 1 ms | Checked, pass |
| ORB-V4 | Sun-synchronous inclination at 705 km | Component | 98.23° | 98.2° Landsat 8 (unconfirmed) | 0.1° | Checked, pass |
| ORB-V5 | Molniya critical inclination, with second-order terms | Analytic | 63.42° | 63.435° | 0.1° | Checked, pass |
| ORB-V6a, b | Geostationary inclination drift, 1997 and 2006 | Component | 0.765, 0.952° a year | 0.75 to 0.95 (unconfirmed) | 0.05 | Checked, pass |
| ORB-V7 | LRO after one revolution, degree 26 | Component | 0.34 km error | JPL Horizons [15] | 0.5 km | Checked, pass |
| ORB-V8a | Apollo 16 subsatellite lifetime, 24 orientations | Mission | 16 to 50 days | 35 days [16], 34 days [17] | inside range | Checked, pass |
| ORB-V8b | Apollo 15 subsatellite, 6 orientations | Mission | no impact in 60 days | over a year [16] | none impact | Checked, pass |
| ORB-V8c | Averaged lunar periapsis change, 2 days | Analytic | 4.678 km | 4.679 km in Coast | 2% | Checked, pass |
| ORB-V9a, b | Apollo 11 altitude 23.9 h after injection, with published altitudes read from the mean or the equatorial radius | Mission | −0.28% to +0.67% | 109,475.3 n mi [18] | 1% | Checked, pass |
| ORB-V9c | Apollo 11 velocity at the same time | Mission | −0.64% | 5,025 ft/s [18] | 1% | Checked, pass; +1.3% if altitude is measured from the equatorial radius |
| ORB-V10 | Artemis I after 4 days in its distant retrograde orbit | Mission | 7.8 km error | JPL Horizons [15] | 20 km | Checked, pass |
| ORB-V11 | Same motion in Earth and Moon frames | Analytic | 1.4 × 10⁻⁶ m | 0 | 0.1 m | Checked, pass |
| ORB-V12 | Patched conics against N-body | Comparison | see opening | | | Checked, no pass criterion |
| ORB-V13a | Sun–Earth L2 distance | Component | 1.508 million km | 1.5 (unconfirmed) | 1% | Checked, pass |
| ORB-V14 | 9:2 near-rectilinear halo, lowest radius | Component | 3,257 km | 3,250 km (unconfirmed) | 5% | Checked, pass |
| ORB-V16a, b | Campaign decay over 30 days, two orbits | Analytic | +0.29%, −0.05% | Coast | 1% | Checked, pass |
| ORB-V16an, bn | Campaign node over 30 days, two orbits | Analytic | 0.0022°, 0.0028° | Coast | 0.1° | Checked, pass |
| ORB-V17 | Coast to Campaign and back | Analytic | under 1 mm after 3 passes | 0 | 10 m | Checked, pass |
| ORB-V18 | Mercury's relativistic perihelion advance | Analytic | 42.980″ a century | 42.980″ | 0.1% | Checked, pass |
| ORB-V19 | Longest geostationary eclipse | Component | 71.6 min | 72 min (unconfirmed) | 5% | Checked, pass |
| ORB-V20 | Clohessy–Wiltshire at 1 km | Analytic | 2.8 m | exact motion | 10 m | Checked, pass |
| ORB-V21 | Low-thrust spiral to geostationary radius | Analytic | 42,166 km | 42,164 km, Edelbaum | 1% | Checked, pass |
| ORB-V22 | Earth to Mars Hohmann time | Analytic | 258.9 days | 259 days (unconfirmed) | 1% | Checked, pass |
| ORB-V23a | Lambert arrival error | Analytic | 5 × 10⁻¹⁴ au | 0 | 10⁻¹⁰ au | Checked, pass |
| ORB-V23b, c | Launch energy from the real dates of Mars 2020 and InSight, with planet positions from [20] | Component | 14.50, 8.13 km²/s² | 14.49, 8.19 (unconfirmed) | 2% | Checked, pass |
| ORB-V24 | Cruise, 1 year | Analytic | 1.5 m | converged run | 1 km | Checked, pass |
| ORB-V25 | Ellipsoid gravity near Phobos | Analytic | 0.03% | 905,000 mass elements | 1% | Checked, pass |
| ORB-V26 | Light craft with shadow breakpoints, 1 day | Analytic | 0.05 m | 10 s steps | 10 m | Checked, pass |
| ORB-V27 | Live burn on a moving anchor | Analytic | 0.01 mm | high-order run | 0.1 m | Checked, pass |
| ORB-V28 | Pass 30 km from Phobos | Analytic | 3 mm | 5 s steps | 1 m | Checked, pass |
| ORB-V29 | Space Station decay with density from 04 | Mission | | about 100 m a day [19] | 20% | Target. That rate needs a mean density of 3.5 × 10⁻¹² kg/m³ for a C_dA/m of 0.0063 m²/kg. |
| ORB-V30 | New Horizons and Voyager 2 at Jupiter: heliocentric speed before and after | Mission | | JPL Horizons | 1% | Target, flight vectors not yet retrieved |
| ORB-V31 | Apollo 11 lunar orbit insertion | Mission | | Apollo by the Numbers | 1% | Target, same reason |
| ORB-V32 | LRO for 24 h at degree 50 | Component | | JPL Horizons | 1 km | Target |
| ORB-V33 | Craft under gravity alone: Live path equals Coast path, bit for bit, on every platform | Analytic | | identical | exact | Target |

**How the flight tolerances were set.** The limits for ORB-V7 (0.5 km) and ORB-V10 (20 km) were chosen after a first run had shown errors of 0.34 and 7.8 km, so these two passes are weaker evidence than a limit fixed in advance. ORB-V7 is limited by the neglected gravity terms, ORB-V10 by the 0.1 m/s rounding of the starting velocity, which can grow to about 20 km in four days. No model input was tuned.

To save time, some long Coast reference runs used a looser tolerance than 1 mm: 0.1 m for ORB-V7, V8c and V21, and 1 cm for V12 and V16.

ORB-V8a began as a comparison of the median with the flown lifetime and became a range test, because the orientation of the real orbit was not available. That the median equals the flown lifetime is partly luck. The shortest lifetime also depends on the step: a separate run with half the step, 36 orientations and impact counted at 2 km altitude, not kept in the script, gave 13 days instead of 16.

**What the checks do not cover.** There is no test yet of thruster pulses, surface anchors, merging of anchors, frame switches with hysteresis, plate-model sunlight pressure, or cross-platform repeatability. The lunar field was tested at degree 26, not at the shipped degree 50. ORB-M9 was compared with Coast using J₂ to J₄, drag, Sun and Moon near Earth and degree 14 at the Moon, but not with sunlight, low thrust or its full harmonic degree. The ledger's altitude loss was not compared with ORB-M9. The Lambert solver was tested for zero revolutions only. The multiple-shooting, Sims–Flanagan and free-return tools are specified here but have not been run.

## 9. Uncertain or speculative

Nothing in this document is speculative physics. The uncertain parts are these:

- **Decay forecasts** are limited by the density from 04, not by the 0.3% that the method adds.
- **Moon ephemerides beyond the JPL span.** The offline continuation has not been built, and its error is unknown.
- **Values marked (unconfirmed)** are standard figures that could not be checked against a source while this was written.
- **Fusion and other very fast ships** are speculative vehicles. They follow the same equations up to 0.01 c, then document 12.

## 10. Questions for other teams

- **ORB-Q1, to 04.** Can density be supplied as a deterministic function callable at 48 points per rate evaluation, in under 1,000 operations a call? Campaign costs depend on it.
- **ORB-Q2, to 04 and 05.** Who supplies the averaged drag area for a tumbling craft? This document assumes 04, for a set of attitude modes defined by 05.
- **ORB-Q3, to 05.** Station-keeping control laws are assumed to be yours. This document supplies the target orbit and the sensitivities.
- **ORB-Q4, to the simulation lead.** The foundations leave the low-thrust limit open. This document sets 0.01 m/s². Is that acceptable to 02 and 05?
- **ORB-Q5, to 11.** Should structures above 10⁹ kg attract nearby craft? One point mass per structure would be enough, and only inside Live scenes.
- **ORB-Q6, to 09.** The impact test needs the highest terrain elevation per body and per 1° tile.
- **ORB-Q7, to architecture.** Will fused multiply-add be required or forbidden?

## 11. Sources

"Opened" means the page or file was read for this document. "Listed" means that only its title and address were seen in a search, so check it before relying on it.

1. JPL, [DE440 and DE441](https://ssd.jpl.nasa.gov/doc/de440_de441.html). Opened.
2. Park et al., 2021, "The JPL Planetary and Lunar Ephemerides DE440 and DE441", *Astronomical Journal* 161:105, [PDF](https://ssd.jpl.nasa.gov/doc/Park.2021.AJ.DE440.pdf). Opened.
3. Archinal et al., [Report of the IAU Working Group on Cartographic Coordinates and Rotational Elements: 2015](https://www.usgs.gov/publications/report-iau-working-group-cartographic-coordinates-and-rotational-elements-2015). Listed. The lunar terms in the script were written from memory and checked only through the libration test in ORB-M1.
4. [Non-singular representations of the gravitational potential](https://tdl-ir.tdl.org/items/d8e85783-122a-4584-bfd4-71cbdd576496), Texas Digital Library. Listed. The equations here were checked against a numerical gradient of the potential.
5. NASA PDS Geosciences Node, GRAIL gravity model GL0660B, [label](https://pds-geosciences.wustl.edu/grail/grail-l-lgrs-5-rdr-v1/grail_1001/shadr/jggrx_0660b_sha.xml) and [coefficients](https://pds-geosciences.wustl.edu/grail/grail-l-lgrs-5-rdr-v1/grail_1001/shadr/jggrx_0660b_sha.tab). Opened, degrees 2 to 26 used.
6. NASA Goddard, [Mars Gravity Field: GMM-3](https://pgda.gsfc.nasa.gov/products/57). Listed.
7. Durante et al., 2020, Jupiter gravity from Juno: [PDS description](https://pdsatmospheres.nmsu.edu/data_and_services/atmospheres_data/JUNO/logs/The%20Durante2020%20Gravity%20Field%20Model.pdf). Opened, but it does not list the harmonics.
8. Iess et al., 2019, ["Measurement and implications of Saturn's gravity field and ring mass"](https://pubmed.ncbi.nlm.nih.gov/30655447/), *Science* 364. Listed.
9. NASA Goddard, [Mercury Gravity Field: HgM008](https://pgda.gsfc.nasa.gov/products/71). Listed.
10. Williams, [dop853](https://github.com/jacobwilliams/dop853), modern Fortran version of the Hairer and Wanner code. Listed. The script uses the same coefficients from SciPy.
11. Rosengren, [doctoral dissertation](https://ccar.colorado.edu/scheeres/scheeres/assets/ThesesAbstracts/rosengren_dissertation.pdf), University of Colorado, on averaged dynamics in vector elements. Listed.
12. Brouwer, 1959, ["Solution of the problem of artificial satellite theory without drag"](https://articles.adsabs.harvard.edu/pdf/1959AJ.....64..378B), *Astronomical Journal* 64, 378. Listed. The rates used here were checked against integration.
13. Izzo, 2014, ["Revisiting Lambert's Problem"](https://arxiv.org/abs/1403.2705v2). Listed.
14. *Astronomy & Astrophysics*, 2026, [table of Uranus and Neptune gravity](https://www.aanda.org/articles/aa/full_html/2026/02/aa57605-25/T1.html), citing French et al. 2024 and Wang et al. 2023. Opened.
15. JPL, [Horizons API](https://ssd-api.jpl.nasa.gov/doc/horizons.html). Opened. State vectors for Artemis I (−1023), the Moon, the Sun and LRO (−85) were read from it in December 2026 and are embedded in the script. The Artemis I vectors are rounded to 1 km and 0.1 m/s.
16. NASA Science News, 2006, ["Bizarre Lunar Orbits"](https://phys.org/news/2006-11-bizarre-lunar-orbits.pdf), copy at phys.org. Opened. Gives 35 days and 425 orbits, inclinations of 11° and 28°, and frozen orbits at 27°, 50°, 76° and 86°.
17. NASA, [Apollo 16 Subsatellite](https://science.nasa.gov/mission/apollo-16-subsatellite/). Opened. Gives 34 days and 10°.
18. NASA SP-4029, *Apollo by the Numbers*, [Apollo 11 Translunar Phase](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11f_Translunar_Phase.htm). Opened.
19. ScienceBlog, [article on Space Station altitude loss](https://scienceblog.com/sb-v-the-international-space-station-loses-about-100-meters-of-altitude-a-day-and-must-be-shoved-back-up-by-a-docked-russian-thruster-roughly-once-a-month-to-keep-from-falling/). Listed; the figure is in its title.
20. JPL, [Approximate Positions of the Planets](https://ssd.jpl.nasa.gov/planets/approx_pos.html). Listed. Used for ORB-V23 only, with element values from memory; the Earth position agrees with Horizons to 11,400 km or better.
21. JPL, [Three-Body Periodic Orbits API](https://ssd-api.jpl.nasa.gov/doc/periodic_orbits.html). Listed. A source for checking the libration-point orbit families.
22. Di Carlo and Vasile, 2021, [Analytical solutions for low-thrust orbit transfers](https://strathprints.strath.ac.uk/77117/1/Di_Carlo_Vasile_CMDA_2021_Analytical_solutions_for_low_thrust_orbit_transfers.pdf). Listed.
