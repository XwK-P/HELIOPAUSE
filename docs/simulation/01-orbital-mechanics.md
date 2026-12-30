# 01 Orbital mechanics

**Every craft moves under the summed gravity of the Sun, the planets and the major moons, computed step by step. The Sun, planets and moons themselves follow a precomputed ephemeris, which is a table of their positions over time.** Craft attract nothing. This is called a restricted N-body model. The simpler textbook methods (patched conics, Lambert solutions and delta-v estimates) are kept as planning tools: they give the player a first answer, which is then corrected against the real dynamics, as flight controllers do.

The choice matters because the simpler model is wrong by amounts the player would crash on. A lunar transfer planned with patched conics to pass 100 km above the far side, flown in the full model from the same start, arrives 58 to 103 minutes early and either passes at 9 km or strikes the Moon, depending on how fast the transfer is (ORB-V12). Lagrange points, halo orbits, distant retrograde orbits, slow low-energy routes and the decay of low lunar orbits don't exist in patched conics at all. Here they need no special code.

The model has been compared with flight. From the published Apollo 11 injection state it reaches the first midcourse correction, 24 hours and 200,000 km later, 0.23% high in altitude, a miss that 1.4 m/s at injection would remove. From one Artemis I state it predicts the spacecraft's position in its distant retrograde orbit four days later to 8 km. With the measured lunar gravity field, an orbit like that of the Apollo 16 subsatellite decays to impact in 16 to 50 days depending on its starting orientation (the real one lasted 34 to 35 days), while one like the Apollo 15 subsatellite's stays up.

## Decisions

| Topic | Decision | Main number |
|---|---|---|
| Truth model | Summed gravity of all major bodies, in every regime. Close orbits in Campaign use an averaged form of the same forces. | Patched conics miss the lunar periapsis by 91 to 362 km |
| Where the bodies are | JPL's DE440 ephemeris for the Sun, planets and Moon, JPL satellite ephemerides for other moons, all refitted to one compact format | 0.5 m fit error, 180 MB per century, more if the real paths of the moons need shorter segments |
| Reference frame | The body that dominates sets the origin. Results must not depend on that choice. | Earth-centered and Moon-centered runs agree to 1.4 × 10⁻⁶ m after 4 days |
| Gravity detail | Uneven gravity (harmonics) to degree 8 for Earth, 50 for the Moon, 20 for Mars; flattening terms for the giant planets; ellipsoids for small bodies | A low lunar orbiter after one revolution: 6.9 km off with a point-mass Moon, 0.34 km with degree 26 |
| Live integrator | Velocity Verlet at 10 ms, on an offset from a free-falling anchor point | 0.03 m per day in low Earth orbit |
| Coast integrator | Dormand–Prince 8(5,3) with an adaptive step and 1 mm tolerance per step | 0.013 m per day in low Earth orbit in 390 steps |
| Campaign, close orbits | Averaged angular momentum and eccentricity vectors, one-day step | Decay within 0.3% and orbit plane within 0.003° of Coast after 30 days, for 1/18 of the work |
| Background fleet | Closed-form ledger. A satellite returns to full simulation only on a command or a simulated event such as a predicted close approach, never because the player looks at it. | Close approach: 30 km predicted separation, looking one day ahead |
| Relativity | One term, from the Sun, always on | Leaving it out costs 28 km per year at 1 au |
| Weak engines | Thrust acceleration up to 0.01 m/s² runs in Coast and Campaign; anything stronger runs in Live or Fast | |
| Edge of Earth's neighborhood on the map | Earth's sphere of influence | 925,000 km |

Worked numbers come from [`checks/check_01_orbits.py`](checks/check_01_orbits.py), which runs in about 40 s, unless a source is given. Nothing in this document draws a random number.

## 1. What this document covers and what the player notices

This document owns position, velocity, gravity including the Sun's relativistic term, Sun direction, eclipse and encounter prediction. It reads thrust from [02](02-propulsion.md), mass and slosh from [03](03-structures-and-mass.md), atmospheric density and aerodynamic force from [04](04-aerodynamics-atmospheres-entry.md), and attitude from [05](05-attitude-guidance-navigation-communication.md).

The player notices it in these ways:

- Plans need correcting. A Lambert solution gets close, and a midcourse correction finishes the job, as on real missions.
- Orbits drift for reasons that can be learned and used. Sun-synchronous orbits keep their lighting, geostationary satellites wander north and south, and most low lunar orbits decay.
- Halo, near-rectilinear halo and distant retrograde orbits work, and need station-keeping where they are unstable.
- Slow routes that use the Sun's pull save propellant.
- A burn takes time, and a weak engine pays for it.

## 2. Fidelity decisions

Sizes are from the script. "Sunlight" is for 0.01 m²/kg.

| Acceleration, m/s² | LEO 400 km | GPS altitude | GEO | Moon, 100 km |
|---|---|---|---|---|
| Central body | 8.7 | 0.56 | 0.22 | 1.45 |
| J₂ | 2.5 × 10⁻² | 1.1 × 10⁻⁴ | 1.7 × 10⁻⁵ | 7.9 × 10⁻⁴ |
| Other harmonics | 1.3 × 10⁻⁴ (C₂₂) | 5.3 × 10⁻⁷ | 8.4 × 10⁻⁸ | 3.5 × 10⁻⁴ (degree 3 to 26) |
| Tide of the Moon (at the Moon: of the Earth) | 1.2 × 10⁻⁶ | 4.6 × 10⁻⁶ | 7.3 × 10⁻⁶ | 2.6 × 10⁻⁵ |
| Tide of the Sun | 5.4 × 10⁻⁷ | 2.1 × 10⁻⁶ | 3.3 × 10⁻⁶ | about 10⁻⁷ |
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
| Gravity of craft and stations | Left out | Structures above 10⁹ kg are out of scope. One of 10⁹ kg would pull at 6.7 × 10⁻⁶ m/s² at 100 m, which is 43 m of drift in an hour; the error scales with mass. |

## 3. Models

Vectors are bold. μ is a gravitational parameter (GM) from [constants.md](reference/constants.md), in m³/s². **r** and **v** are position and velocity relative to the current origin body, in m and m/s.

The text takes the models in the order in which they build on each other. State is counted in 64-bit values per craft. Operations are additions, multiplications, divisions and square roots per step, estimated from the equations to within a factor of two.

| Model | Level, label | State | Operations | Longest step |
|---|---|---|---|---|
| ORB-M1 Ephemeris, rotation | F2, Measured | 0 (shared tables) | 130 per body position, 330 with velocity and acceleration | any time |
| ORB-M2 Gravity fields | F2, Measured | 0 | 14 (N+1)(N+2) at degree N; about 700 for an ellipsoid | that of the integrator |
| ORB-M5 Other forces | F2, Established | 0 | 500, plus 1,600 for all bodies | that of the integrator |
| ORB-M6 Frames | F2, Established | 1 (origin body) | 20 per switch | none |
| ORB-M3 Live | F2, Established | 20: offset and its rate 6, anchor position and velocity 6, anchor derivative 6, anchor step and time 2 | 5,000 near Earth, 76,000 near the Moon | 10 ms, 1 ms in contact |
| ORB-M4 Coast | F2, Established | 16: position, velocity and mass 7, their derivatives 7, step and time 2; plus 50 per stored step | 12 force evaluations a step: 42,000 near Earth, 470,000 near the Moon | set by error control |
| ORB-M7 Shadow | F2, Established | 0 | 150 per shadowing body | that of the integrator |
| ORB-M8 Events | F2, Established | 0 | about 250 per function and step, 2,000 per event found | one Coast step |
| ORB-M9 Campaign | F1, Established | 12: **h**, **e**, position angle, mass, time, step, drag area and sunlight area over mass; plus 7 for the entry state | 100,000 a step near Earth, 2.8 million near the Moon | 1 day, ½ day at the Moon |
| ORB-M10 Thrust | F2, Established | 1 (mass, counted above) | 20 | that of the integrator |
| ORB-M11 Planning tools | F1 or F2, Established | not saved with the craft | 1,000 per Lambert solution; 120 million per differential correction of a lunar transfer | none |
| ORB-M12 Predicted path | F2, Established | not saved | 4 million for a lunar transfer | as ORB-M4 |
| ORB-M13 Fleet ledger | F0, Established | 12: six elements, three rates, epoch, mean density, drag area over mass | 400 a step, 2,000 per screening pair | 10 days; screening daily |

### ORB-M1 Ephemeris and body rotation

The source for the Sun, planets and Moon is DE440, which spans 1550 to 2650 [1] and so covers a campaign that starts on 1 January 1951. DE440 fits lunar laser ranging to about 1.3 cm in recent data and Mars orbiter ranging to about 0.7 m [2]. Past 2650 the game switches to DE441, which runs to the year 17191 and is less accurate for the present century [1]. Other moons use the JPL satellite ephemerides named in the constants file. Two newer files are used where they exist: MAR099 for Mars and URA184 for Uranus. The files begin in 1800 or earlier and end in 2199 (Pluto), 2200 (Jupiter, with a continuation to 2600), 2250 (Saturn), 2399 (Uranus, Neptune) and 2600 (Mars) [24], so they cover the first 248 years of a campaign. For later years an offline job continues each moon system by numerical integration with the harmonics in ORB-M2 and refits the result.

All bodies are stored in one format: for each body a fixed segment length, and per segment 14 Chebyshev coefficients for each of x, y and z.

$$\mathbf X(t)=\sum_{k=0}^{13}\mathbf c_k T_k(\tau),\qquad \tau = 2\,\frac{t-t_0}{\Delta}-1$$

Here $t_0$ is the segment start, Δ its length in seconds, and $T_k$ the Chebyshev polynomial of degree k. Velocity and acceleration are the first and second analytic derivatives, with factors 2/Δ and 4/Δ². Planet systems and the Sun are stored relative to the Solar System barycenter, moons relative to their planet system's barycenter, and the planet itself as another member of that system. Evaluate with the Clenshaw recurrence, computing τ from the integer tick count so that no precision is lost.

| Measured against DE440 | Segment, days | Largest error, m | MB per century | Sized on a Kepler orbit | Segment, days | MB per century |
|---|---|---|---|---|---|---|
| Sun | 25 | below 0.001 | 0.49 | Phobos | 0.128 | 96 |
| Mercury | 6.3 | 0.002 | 2.0 | Deimos | 0.80 | 15.4 |
| Venus | 18.7 | 0.007 | 0.66 | Io | 0.72 | 17.1 |
| Earth–Moon barycenter | 15.2 | 0.001 | 0.81 | Europa | 1.31 | 9.4 |
| Mars system | 34.4 | 0.004 | 0.36 | Ganymede | 3.37 | 3.6 |
| Jupiter, Saturn systems | 112.5 | 0.010, 0.002 | 0.11 each | Callisto | 6.7 | 1.8 |
| Uranus system | 187.5 | 0.003 | 0.07 | Enceladus | 0.56 | 21.9 |
| Neptune, Pluto systems | 250 | 0.005, 0.006 | 0.05 each | Titan | 5.2 | 2.4 |
| Moon | 4.55 | below 0.001 | 2.7 | Triton | 3.6 | 3.4 |

The left half was measured on every segment from 1951 to 2149 with [measure_ephemeris_segments.py](checks/measure_ephemeris_segments.py). It halves a segment until three limits hold: the worst error is below 0.5 m, and no two neighbors differ by more than 1 cm or by more than 10⁻⁵ m/s where they join.

The two limits at the joints are for a craft in a low orbit. Its numbers are kept about the body, and at a joint they are converted from one segment to the next (ORB-M6), so they take on both jumps. After a time *t*, a jump of Δx in place and Δv in speed has moved a nearly round orbit by up to 3 Δv *t* + 3 *n* Δx *t* along its path, with *n* the mean motion. In a low orbit the limits keep that below 6 m in a day for each joint. The most that the table leaves is 1.4 m, for Jupiter at a height of 1,000 km. With segments of 9.1 days the Moon would jump by up to 0.37 m and 1.8 × 10⁻⁴ m/s, which moves a low lunar orbit by about 90 m in a day. With 4.55 days it is 0.1 mm and 1.5 × 10⁻⁷ m/s.

Sizes worked out from a Kepler orbit are too long, because a Kepler orbit is smoother than the real motion. For the Earth–Moon barycenter they would allow 50 days, while even 30 days leave a jump of 5 cm, because the Moon adds monthly ripples. The moons on the right have only been sized that way, as the longest segment that keeps the three limits. So the fitting job measures them against their own source and shortens the segment if it breaks one. That job takes its samples at whole ticks. Seconds from J2000 in a 64-bit number are rounded by up to 0.5 µs, in which a planet moves 1 to 3 cm. Phobos, which takes more than half the storage, and Deimos are streamed in ten-year blocks.

Pole direction and prime meridian come from the IAU working group's 2015 report [3], read from JPL's constants file pck00011 [25]. That report no longer covers Earth and the Moon, so the file keeps the 2009 values for them, and so do we. For Earth, with $T$ in Julian centuries and $d$ in days from J2000, the pole is at right ascension −0.641° $T$ and declination 90° − 0.557° $T$, and the prime meridian at 190.147° + 360.9856235° $d$. The 13 lunar libration terms are pre-tabulated as Chebyshev series of the three angles. With them the sub-Earth point averages 0.01° from zero longitude with swings of 7.9° and 6.8°, as it should.

**Asteroids and comets** follow their own Chebyshev tables, made offline from JPL small-body elements. They attract a craft only within 1,000 body radii.

**Out of range.** Beyond the ephemeris span the campaign cannot run. The model is valid to 1,000 au. Above 0.01 c, [document 12](12-advanced-propulsion-and-deep-space.md) adds the corrections to momentum and clocks.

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

$\delta_{m0}$ is 1 for m = 0 and otherwise 0. E and F are zero for m = 0, $\bar H_{n,n+1}=0$, and the $b_{nm}$ term is absent when n − m = 1. The recurrence starts at n = 1 and runs to N + 1. Sums run from n = 2 to N and m = 0 to n, in that order, always. This excludes the central term, which is added separately. The coefficients $a,b,k$ are computed once.

**How many terms.** The error of stopping at degree N follows from Kaula's rule, in which a coefficient of degree n has a typical size K/n². The real lunar field used here gives K = 2.4 × 10⁻⁴ for degrees 10 to 26. For Earth and Mars K is taken as 1.0 × 10⁻⁵, Kaula's round figure, and 1.3 × 10⁻⁴. Their coefficient files give 0.87 × 10⁻⁵ for degrees 3 to 10 and 0.62 × 10⁻⁵ for 10 to 26 for Earth, and 1.4 × 10⁻⁴ for Mars, so Earth's errors here are overstated by up to 1.6 times. Dividing the neglected acceleration by the square of the orbital rate gives a length that is close to the position error after one revolution: 48 m for Earth at 400 km and degree 8, 15 m for the Moon at 100 km and degree 50, 121 m for Mars at 200 km and degree 20. For the Lunar Reconnaissance Orbiter (LRO), 31 to 46 km above the surface at periapsis on 10 January 2012, it is 200 to 480 m at degree 26, and the measured error against tracking is 340 m:

| Highest degree used | Point mass | 2 | 8 | 14 | 26 |
|---|---|---|---|---|---|
| LRO position error after one revolution, km | 6.86 | 2.52 | 1.31 | 0.73 | 0.34 |
| After 12 hours, km | 42.6 | 12.9 | 5.8 | 3.8 | 2.4 |

These are differences from the real planet. The player never sees them, because the truncated field is the truth of the game in every regime. Degree is therefore set by behavior: enough for real orbits to drift, decay and stay frozen the way they do. The degree drops with distance r where the terms left out fall below 10⁻⁹ m/s². The switch is made on |**r**| alone, at the same radii in every regime.

| Body | Highest N | Use N = 20 beyond | N = 8 beyond | N = 4 beyond | N = 2 beyond | Coefficients |
|---|---|---|---|---|---|---|
| Earth | 8 | | always | 5.0 R | 10.3 R | EGM2008 |
| Moon | 50 | 1.7 R | 3.1 R | 6.1 R | 13.6 R | GRAIL GL0660B [5] |
| Mars | 20 | always | 3.1 R | 6.3 R | 14.2 R | GMM-3 [6] |
| Jupiter | 8, zonal | | | | | [7] |
| Saturn | 10, zonal | | | | | [8] |
| Mercury, Venus | 4 | | | | | [9], [27] |
| Uranus, Neptune | 4, zonal | | | | | see note |
| Large moons | 2 | | | | | J₂ and C₂₂ from JPL, where measured |

The game ships the coefficient files. The unnormalized low-degree values below are for checking a loader. The [constants file](reference/constants.md#oblateness) gives the same J₂ values for Venus, Earth, the Moon, Mars, Jupiter and Saturn, rounded, with the same reference radii.

| Body | R, km | J₂ × 10⁶ | J₃ × 10⁶ | J₄ × 10⁶ | Other × 10⁶ | Status |
|---|---|---|---|---|---|---|
| Earth | 6,378.1363 | 1,082.626 | −2.532 | −1.620 | C₂₂ 1.575, S₂₂ −0.904 | Converted from the EGM2008 file, tide-free [26]. The script uses 6,378.1366 km, which changes the J₂ term by 10⁻⁷ of itself. |
| Moon | 1,738.0 | 203.22 | 8.460 | −9.704 | C₂₂ 22.38, C₃₁ 28.48 | Converted from the GL0660B file [5] |
| Mars | 3,396.0 | 1,956.61 | 31.47 | −15.39 | C₂₂ −54.63, S₂₂ 31.59 | Converted from the GMM-3 file [6] |
| Jupiter | 71,492 | 14,696.572 | −0.042 | −586.609 | J₆ 34.198, J₈ −2.426 | Juno [7]. J₃ and the radius are from memory (unconfirmed). |
| Saturn | 60,330 | 16,290.573 | 0.059 | −935.314 | J₆ 86.340, J₈ −14.624, J₁₀ 4.672 | Cassini [8]. J₂ includes the constant tide raised by the moons. |
| Uranus | 25,559 | 3,509.3 | | −35.5 | | From [14] |
| Neptune | 25,225 | 3,401.7 | | −33.3 | | From [14] |
| Mercury | 2,440 | 50.291 | 12.632 | 17.445 | C₂₂ 8.042 | Converted from the HgM008 file [9] |
| Venus | 6,051.0 | 4.405 | −2.109 | −2.148 | C₂₂ 0.555, S₂₂ −0.061 | Converted from the Magellan file to degree 120 [27]. |

Always use the reference radius that belongs to the coefficients. For the Moon, Mars, Saturn and Neptune it is not the body's own radius. The series is used down to the ground, including below the reference sphere: at the lowest point of the Moon the degree-50 terms are 1.33 times their size on the sphere, which is harmless.

**Small bodies.** Harmonics diverge close to an irregular body. Phobos, Deimos, Bennu and other bodies under 100 km across use the exact field of a uniform triaxial ellipsoid with semi-axes a > b > c, which holds from far away down to the surface:

$$g_x=-\mu\,x\,R_D(b^2+\lambda,\,c^2+\lambda,\,a^2+\lambda)$$

and likewise for y and z with the axis's own term last. $R_D$ is Carlson's symmetric elliptic integral, computed with 7 duplication steps using only arithmetic and square roots. λ is the largest root of $x^2/(a^2+\lambda)+y^2/(b^2+\lambda)+z^2/(c^2+\lambda)=1$, found with 60 bisections between 0 and r², or zero for a point inside the ellipsoid. Contact binaries use two ellipsoids. Phobos, at 13.03 × 11.40 × 9.14 km, gets a surface gravity of 5.5 to 5.9 mm/s², which the tide and the spin cut to 3.5 mm/s² at the point facing Mars. Its Hill radius is 16.6 km, only 3.6 km above that point, so low orbits around Phobos don't exist and craft use distant retrograde orbits. The error is the real body's uneven shape and density, expected to be some percent of gravity near the surface (unconfirmed).

### ORB-M5 Forces other than the origin body's gravity

The inertial acceleration of a craft is

$$\mathbf a=\sum_j \mu_j\frac{\mathbf X_j-\mathbf x}{|\mathbf X_j-\mathbf x|^3}+\mathbf g_{harm}+\mathbf a_{sun}+\mathbf a_{rel}+\frac{\mathbf F}{m}$$

- **x** is the craft and **X**_j body j, both relative to the barycenter. The sum always covers the Sun, eight planet systems, Pluto and the Moon. A planet system counts as one mass at its barycenter until the craft is closer than the split distance, where that approximation would err by 10⁻¹¹ m/s²: Earth 0.144 au, Jupiter 0.39, Saturn 0.30, Uranus 0.09, Neptune 0.10, Pluto 0.013. Mars uses its sphere of influence. Inside it, the planet and its moons act separately.
- **g**_harm is the sum of ORB-M2 over every body whose degree-2 acceleration at the craft can exceed 10⁻¹¹ m/s², which is the case out to $r=(3J_2\mu R^2/10^{-11})^{1/4}$: 1.5 million km from Earth, 0.17 from the Moon, 0.73 from Mars, 41 from Jupiter, 29 from Saturn and 8 from Uranus and Neptune. A craft beside Phobos therefore still feels the J₂ of Mars, which is 1.9 × 10⁻⁴ m/s² there.
- **F** is the sum of all FORCE sets except slosh, which ORB-M3 treats separately, in N, and m the mass in kg, from MASS.

**Sunlight.** Radiation pressure is $P=\frac{S_0}{c}\left(\frac{au}{d}\right)^2$, which is 4.54 × 10⁻⁶ N/m² at 1 au, with d the distance from the Sun. For a craft described by up to 12 flat plates with area A_i (m²), outward normal **n**_i, specular reflectivity ρ_s and diffuse reflectivity ρ_d, and **ŝ** the direction to the Sun:

$$\mathbf F_{sun}=-P\,f\sum_{i:\ \cos\theta_i>0}A_i\cos\theta_i\left[(1-\rho_{s,i})\,\hat{\mathbf s}+2\left(\rho_{s,i}\cos\theta_i+\frac{\rho_{d,i}}{3}\right)\hat{\mathbf n}_i\right],\qquad \cos\theta_i=\hat{\mathbf n}_i\cdot\hat{\mathbf s}$$

f is the sunlit fraction from ORB-M7. Each plate's term is published as its own FORCE set, applied at the plate's center, so that [05](05-attitude-guidance-navigation-communication.md) gets the torque. Default reflectivities are ρ_s = 0.2 and ρ_d = 0.1 (Tuned; the vehicle editor replaces them with surface data from [06](06-thermal-and-power.md)). Coast evaluates the plates at the attitude that the declared mode gives at that point of the orbit, averaged over spin and dead band. Campaign and the fleet ledger use a sphere: $F=P f C_r A$ with C_r = 1.3. Solar sails belong to document 12.

**Relativity.** The Sun's first-order term, with **r** and **v** relative to the Sun:

$$\mathbf a_{rel}=\frac{\mu_S}{c^2r^3}\left[\left(\frac{4\mu_S}{r}-v^2\right)\mathbf r+4(\mathbf r\cdot\mathbf v)\mathbf v\right]$$

It is only 1.8 × 10⁻¹⁰ m/s² at 1 au, but it can't be dropped near a planet. DE440's planets move under relativity, so a craft without the term would drift away from Earth or Moon at that rate, 66 m in ten days.

**Drag** comes from [04](04-aerodynamics-atmospheres-entry.md) in the forms listed in section 5.

### ORB-M6 Frames and dominant body

The origin is the dominant body: the smallest sphere of influence that contains the craft. The radius is $r_{SOI}=a\,(\mu/\mu_{parent})^{2/5}$, with a the body's mean orbital radius: 66,200 km for the Moon and 925,000 km for Earth. The map draws this sphere as the edge of a body's neighborhood. It is a bookkeeping boundary: the forces are the same on both sides. A craft enters at 1.0 r_SOI and leaves at 1.1, so it cannot flicker. A body whose r_SOI is smaller than five times its radius, such as Phobos, uses five radii. The switch is

$$\mathbf r_{new}=\mathbf r_{old}+\mathbf X_{old}-\mathbf X_{new},\qquad \mathbf v_{new}=\mathbf v_{old}+\dot{\mathbf X}_{old}-\dot{\mathbf X}_{new}$$

In Live only the anchor is converted; the offset from it stays the same, because all inertial axes are parallel. The same switch is made where two segments of one body's ephemeris join (ORB-M1), with $\mathbf X_{old}$ from the segment that ends and $\mathbf X_{new}$ from the one that begins.

In a body-centered frame the integrated equation is

$$\ddot{\mathbf r}=\mathbf a-\ddot{\mathbf X}_{origin}$$

where $\ddot{\mathbf X}_{origin}$ **must be the second derivative of the ephemeris polynomial**, not a sum of point masses. Then every frame describes the same motion and the choice of origin only affects rounding. In the Artemis I test, Earth-centered and Moon-centered runs agree to 1.4 × 10⁻⁶ m after four days; with a point-mass sum in its place they differ by 72 m. For the same reason every body in the sum of ORB-M5 is included at any distance: dropping Jupiter for a craft in low Earth orbit would remove its pull on the craft but not on Earth.

Fitted polynomials don't join exactly: where two segments meet, the body jumps a little against the sky. So a step of a coasting craft ends at every such joint of its origin, and there its numbers are converted from the old segment to the new, as in a change of origin. The craft itself doesn't jump. The joints of an origin are those of every table its place is summed from: for the Moon its own and those of the Earth-Moon barycenter, which fall at different times. In Live this happens to a free-fall anchor, and the offset stays. What belongs to the body itself is not converted: a surface anchor, a craft frozen to the ground, the averaged orbits of ORB-M9 and the ledger of ORB-M13.

Subtract **a** and $\ddot{\mathbf X}$ last. Compute **X**_j − **x** as (**X**_j − **X**_origin) − **r**.

### ORB-M3 Live integrator and local anchor

A double-precision position at 150 au has a spacing of 3.9 mm, and a craft closing at 1 cm/s moves 0.1 mm per step, so its position would never change. Live therefore integrates an offset from an anchor.

- **Free-fall anchor.** A point (**R**, **V**) in the origin body's frame that moves under gravity alone and is advanced by the Coast integrator, ORB-M4, whose dense output gives it at any time. The craft's state is the offset **ρ** = **r** − **R** and its rate **u**.
- **Surface anchor.** A point fixed to the ground at **R**_s, in axes that turn with the body at **ω** (rad/s).

With step h in seconds, each Live step is

$$\mathbf u'=\mathbf u_n+\tfrac h2\mathbf a_n,\qquad \boldsymbol\rho_{n+1}=\boldsymbol\rho_n+h\,\mathbf u',\qquad \mathbf u_{n+1}=\mathbf u'+\tfrac h2\mathbf a_{n+1}$$

$$\text{free fall: }\ \mathbf a=\mathbf g(\mathbf R+\boldsymbol\rho)-\mathbf g(\mathbf R)+\frac{\mathbf F}{m}\qquad \text{surface: }\ \mathbf a=\mathbf g(\mathbf R_s+\boldsymbol\rho)-\boldsymbol\omega\times(\boldsymbol\omega\times(\mathbf R_s+\boldsymbol\rho))-2\boldsymbol\omega\times\mathbf u+\frac{\mathbf F}{m}$$

Here **g** stands for all gravity terms of ORB-M5. In the surface frame it also contains $-\ddot{\mathbf X}_{origin}$. Forces and the Coriolis term at step n+1 use the predicted rate $\mathbf u'+\frac h2\mathbf a_n$, once, with no iteration. For thrust, replace h**F**/m by the exact velocity gain $v_e\ln(m_n/m_{n+1})$ along the thrust direction, where v_e is the effective exhaust velocity in m/s and m the mass before and after the step; half goes to each half-kick. A thruster pulse of impulse J (N s) at time δ after the start of the step adds **J**/m to **u** and **J**(h − δ)/m to **ρ** at the end of the step.

**Sloshing propellant.** **ρ** normally follows the craft's center of mass. While propellant sloshes, it follows the center of the rigid part, which is the craft without its slosh masses. The rigid part and the slosh masses are solved together by the coupled equations of [STR-M9](03-structures-and-mass.md#str-m9-slosh), which use a sideways mass and a pitch inertia without the slosh masses, and outside forces held over the step at their values from its start. The mean sideways acceleration that STR-M9 returns replaces the sideways part of **F**/m in both half-kicks. The first half-kick turns it to inertial axes with the attitude at the start of the step, the second with the attitude at the end. Force along the vehicle's long axis acts on the whole mass, and gravity acts as before. The slosh force that 03 publishes in FORCE is for loads and bending and is left out of **F**, because the solution already contains it. A slosh force from the previous step is never used, because it would feed energy into the wave. Holding the outside forces costs half a step of their net change, which is 5 mm/s for a sideways acceleration that rises by 1 m/s².

With $\mathbf d_i$ the position of slosh mass $m_i$ from the center of the rigid part, in inertial axes, and $M$ the whole mass, the craft's center of mass is at $\boldsymbol\rho+\sum m_i\mathbf d_i/M$ and moves at $\mathbf u+\sum m_i\dot{\mathbf d}_i/M$. The state is converted this way when slosh starts or ends, which conserves momentum. In a 60 s burn with 150 t sloshing on a rigid part of 700 t, the result is 0.08 mm from a high-order solution (ORB-V37).

Rules:

1. A craft on its own anchor that feels gravity alone has **ρ** = 0 forever, and its Live path is its Coast path, bit for bit. Sunlight, drag, thrust and contact all enter through **F** and move the craft off its anchor.
2. When the offset of the craft that owns the anchor exceeds 10 km, move the anchor to it: **R**′ = **R** + **ρ**, **ρ**′ = (**R** − **R**′) + **ρ**, and the same for velocity, and shift every craft that shares the anchor by the same amount. This loses nothing, because the rounding error of **R**′ is kept in **ρ**′. A 200 s burn at 5 m/s² with three such moves ends 0.01 mm from a high-order solution. During ascent or a long burn this happens every few seconds to minutes and restarts one Coast step.
3. Craft join a shared local scene when they come within 10 km of each other and leave it at 12 km. A scene uses the anchor of its craft with the lowest identifier.
4. Below 1 km above ground, use a surface anchor. Return to free fall above 2 km. Convert with **v** = **V**_body + **ω** × **r** and the rotation matrix.
5. Offsets stay below 22 km, where the resolution is 4 × 10⁻¹² m, far below the 0.1 mm required.

The method is second order and time-reversible, so energy error doesn't grow with time in free motion. With gravity integrated directly at h = 1 s it is off by 284 m after a day in low Earth orbit, and the error scales as h²: 0.028 m at 10 ms.

### ORB-M4 Coast integrator

The method is Dormand and Prince's order-8 Runge–Kutta pair with 12 stages and 7th-order dense output, known as DOP853. The coefficients are in the published code [10]; do not retype them. State is y = (**r**, **v**), plus mass under low thrust.

Step control, with h the step in seconds and y the six components:

1. Tolerances are $\epsilon_r=\max(10^{-3}\,\mathrm m,\ 10^{-14}|\mathbf r|)$ and $\epsilon_v=\epsilon_r\Gamma$, where $\Gamma=\sqrt{\sum\mu_j/d_j^3}$ (1/s) sums over the Sun, the nearest planet and its moons, and d_j is the distance to body j.
2. Form the two embedded error estimates E₅ and E₃, divided by the tolerances. The error is $err=h\,|E_5|^2/\sqrt{6\,(|E_5|^2+0.01|E_3|^2)}$.
3. Accept if err ≤ 1. The next step is h times 0.9 err^(−1/8), limited to between ¼ and 4. The eighth root is three square roots, so no library function is needed.
4. Round h down to a whole number of 100 ns ticks. Forces at a stage are evaluated at the start tick plus the stage fraction of h, held as a separate double.
5. Never step further than ¼ of the distance to any body other than the origin, divided by the relative speed, so that a long cruise step can't jump over a small moon. On a pass 30 km from Phobos this costs 13% more evaluations.
6. Start with h = 0.01/Γ.

| Integrator, low Earth orbit, 1 day | Force evaluations | Error, m |
|---|---|---|
| Verlet, 1 s | 86,400 | 284 |
| Runge–Kutta 4, 10 s | 34,560 | 0.5 |
| DOP853 fixed, 120 s | 8,640 | 0.0001 |
| DOP853 adaptive, 0.1 m tolerance | 2,641 | 6.3 |
| **DOP853 adaptive, 1 mm tolerance** | **4,681** | **0.013** |

On a geostationary transfer orbit the same tolerance gives 1.8 m after three days. A one-year interplanetary cruise takes 69 steps and 829 evaluations and ends within about 2 m of a reference run that is itself converged only to 2 m, against the 1 km allowed.

Gauss–Jackson multistep methods need fewer evaluations on near-circular orbits, but their fixed step and long start-up suit neither eccentric orbits nor frequent regime changes.

**The step sequence must depend only on the state.** The integrator doesn't know about commands that are waiting. When a burn, a mode change or a low-thrust switch falls due, the runtime discards nothing that was accepted: it takes one shorter step from the last accepted step to that time, applies the change, and restarts step control from there. A path therefore never depends on when a burn was queued. The display, the frame rate, the warp factor and other craft read the dense output and never cut a step. A save stores h and the last stage derivative.

**Light craft.** For ordinary craft the integrator steps across shadow edges without harm: 0.5 m error per day at 0.02 m²/kg. At 1 m²/kg, a small sail, the error is 165 m per day. If the sunlight acceleration exceeds 10⁻⁶ m/s², each shadow contact found by ORB-M8 ends the step in the same way as a burn, which cuts that error to 0.05 m.

### ORB-M7 Sun direction, eclipse and solar flux

This model applies to craft outside the atmosphere. With **s** and **b** the vectors from the craft to the Sun and to the eclipsing body, R_S = 695,700 km and R_b the body's mean radius, the apparent radii and separation in radians are $\alpha=\arcsin(R_S/|\mathbf s|)$, $\beta=\arcsin(R_b/|\mathbf b|)$, $\gamma=\arccos(\hat{\mathbf s}\cdot\hat{\mathbf b})$.

| Case | Sunlit fraction f |
|---|---|
| γ ≥ α + β | 1 |
| γ ≤ β − α (umbra, total shadow) | 0 |
| γ ≤ α − β (annular) | 1 − (β/α)² |
| otherwise (penumbra) | $1-\dfrac{\alpha^2\arccos(x/\alpha)+\beta^2\arccos((\gamma-x)/\beta)-\gamma\sqrt{\alpha^2-x^2}}{\pi\alpha^2}$ with $x=\dfrac{\gamma^2+\alpha^2-\beta^2}{2\gamma}$ |

Solar flux is $f S_0 (au/|\mathbf s|)^2$ in W/m². Test the origin body, its parent and its moons, and multiply the fractions.

Sun direction, sunlit fraction and flux are a query: given a position and a time they return a value and change nothing, so the renderer, the power planner in [06](06-thermal-and-power.md) and the simulation all read the same shadow. A second query returns the eclipse intervals of a stored path between two times, from the shadow-edge events of ORB-M8. The eclipse fraction in ENV is the mean of f over the reader's step, taken by Simpson's rule on each piece between shadow-edge events.

In low Earth orbit with the Sun in the orbit plane, full shadow lasts 36.0 minutes and each penumbra crossing 8 s. In geostationary orbit the longest eclipse is 71.6 minutes, 67.4 of them full shadow. Atmospheric refraction, the planet's flattening and the darker rim of the Sun are left out, which shifts shadow edges by a few seconds (unconfirmed).

### ORB-M8 Events

An event is a zero of a function g of the craft's state and the time, evaluated on the dense output of ORB-M4.

| Event | g, and the direction that counts | Accuracy required |
|---|---|---|
| Periapsis, apoapsis | **r** · **v**, rising for periapsis and falling for apoapsis | 1 ms |
| Ascending, descending node | **r** · **p̂**, with **p̂** the origin body's pole, rising or falling | 1 ms |
| Shadow edges, per shadowing body | γ − (α + β) for the penumbra and γ − (β − α) for the umbra, either direction | 10 ms |
| Atmosphere entry | ½ ρ_air v_rel² − 0.01 Pa, rising, with density ρ_air from 04 and v_rel the speed relative to the rotating atmosphere | 0.1 s |
| Entering a sphere of influence | distance to the body − r_SOI, falling | 1 s |
| Leaving one | \|**r**\| − 1.1 r_SOI, rising | 1 s |
| Closest approach to a body or craft | relative position · relative velocity, rising | 1 ms |
| Impact | altitude − terrain height from GROUND, falling. It is evaluated only below the highest elevation of the 1° terrain tile under the craft. | 1 ms |
| Launch window | site position · target orbit normal, either direction | 0.1 s |

Requirements on the runtime, which owns the search:

1. A zero is located to one 100 ns tick of the step's polynomial. The accuracy column is against the true motion and is met because the interpolant stays within 5 mm of it: apsis times on a transfer orbit come out right to 0.3 ms.
2. No pair of crossings inside one step may be missed. Grazing eclipses and shallow entries produce such pairs. The runtime guarantees this by bounding g on the step polynomial. Sampling is not enough: the check script samples each step at five points and would miss two crossings less than a quarter step apart.
3. Simultaneous events are ordered by time, then by object identifier.
4. The result depends only on the stored step, never on the frame rate or warp factor.

### ORB-M9 Campaign: averaged orbits

**Where it applies.** Closed orbits with a period under 6 hours and eccentricity under 0.9, whose periapsis stays above the atmosphere-entry event. All other orbits, including Molniya, halo and interplanetary ones, use ORB-M4 in Campaign too, with the same tolerance. Their steps are long, and averaging would lose the resonance with the planet's rotation that moves a geostationary satellite along the equator. A geostationary craft is therefore never averaged: it is integrated, or belongs to the ledger while it is kept in its box (ORB-M13).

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

**What goes into p.** Earth and Mars: zonal harmonics (m = 0) up to degree 8, Sun and moons as third bodies, drag with density called from 04 at each of the 48 points, sunlight with eclipses, low thrust. The Moon and other slow rotators: the same, with Earth (or the parent planet) and the Sun as third bodies, and the full field to degree 30, with the body's orientation at the middle of the revolution, because lunar mascons turn under the orbit once in 27 days and drive the decay. In a two-day test at degree 14 the averaged periapsis followed Coast to 1 m while it changed by 4.7 km.

**Stepping.** Classical fourth-order Runge–Kutta. The step is 1 day (½ day at the Moon) or the time in which the semi-major axis falls by 1 km, whichever is shorter. After each step remove any component of **e** along **h**. In the test, which used an exponential atmosphere with a 60 km scale height, the error in decay with a one-day step is 0.3% while density rises 5%. With two days it is 1.2%.

**Position along the orbit** is carried as a mean argument of latitude λ with $\dot\lambda=n\left[1+\frac32\gamma_2\left(\eta(3\theta^2-1)+5\theta^2-1\right)\right]$. It is an estimate for display, as [foundations 4.3](00-foundations.md#43-warp-tolerances) allows.

**Entering and leaving.** To enter, propagate the osculating state (the instantaneous one) one revolution forward and one back with ORB-M4 and average **h**, **e** and a at 64 samples per revolution, with weight ½(1 + cos(π t/P)), P being the orbital period and t the time from the middle. Then rescale |**h**| so that a is the averaged one. To leave, build a state from the averaged vectors at the wanted position angle, average it again, add the difference to the input, and repeat twice. This recovers position to 2 mm on a direct round trip. Use the same forces as Coast in both directions.

### ORB-M10 Thrust

- Above 0.01 m/s² of thrust acceleration the craft runs in Live or Fast with ORB-M3. Below it, thrust is a term in **p** or **F**/m in Coast and Campaign, with mass as a seventh state, $\dot m=-F/v_e$. Thrust direction is a declared mode: along or against velocity, along ±**h**, toward or away from the Sun, or inertially fixed. Each switch-on or switch-off ends a step as described in ORB-M4.
- An impulse in the planner becomes a real burn that starts early by the time needed for half its Δv: $t_{half}=\frac{m_0v_e}{F}\left(1-e^{-\Delta v/2v_e}\right)$, with F the thrust in N.

The price of a long burn, from a 200 km orbit to a trans-lunar energy of −1.8 km²/s² with a specific impulse of 450 s and thrust along velocity:

| Starting acceleration, m/s² | 10 | 5 | 3 | 2 | 1 | 0.5 |
|---|---|---|---|---|---|---|
| Burn time, s | 225 | 451 | 758 | 1,152 | 2,426 | 5,357 |
| Loss against 3,142 m/s | 5 | 20 | 53 | 114 | 380 | 979 |

The planner shows this loss and offers to split the burn over several periapsis passes when it exceeds 2%.

### ORB-M11 Planning tools

The planner offers solutions to pick from: transfer windows, free returns, flyby targets. Each is found with a simple method (F1) and then refined in the full model (F2) by differential correction. Every transfer plan carries its planned correction points and a propellant allowance for them. All tools start from the agency's estimate: the craft's state from NAV and the worlds as [document 14](14-world-knowledge.md) describes them, not the truth. While the campaign rule "navigation errors" is off, the state estimate equals the truth.

| Tool | Method | What it gives |
|---|---|---|
| Lambert solver | Izzo's formulation [13], 8 Householder iterations, zero to three revolutions. Arrival error below 10⁻¹³ au in 200 trials. | Velocity needed between two positions in a given time |
| Porkchop plot | Lambert on a 100 × 100 grid of departure and arrival dates, both branches | Launch energy C3, arrival speed, departure direction |
| Launch window | Site · target normal = 0 (ORB-M8). Inertial azimuth from sin β = cos i / cos φ, with φ the site latitude. | Times, azimuth, and the price of being late: 26 m/s for one minute and 132 m/s for five on a 51.6° orbit |
| B-plane targeting | $\hat{\mathbf S}=\mathbf v_\infty/v_\infty$, $\mathbf B=\hat{\mathbf S}\times\mathbf h/v_\infty$, $\hat{\mathbf T}=\hat{\mathbf S}\times\hat{\mathbf k}/\lvert\cdot\rvert$, $\hat{\mathbf R}=\hat{\mathbf S}\times\hat{\mathbf T}$, with **k̂** the ecliptic pole | Aim point (B·T, B·R) and arrival time, which respond almost linearly to a correction |
| Differential correction | See below | The burn that meets a goal in the full model |
| Gravity assist | Turn angle $2\arcsin\left(1+r_pv_\infty^2/\mu\right)^{-1}$, r_p periapsis radius; chain of Lambert legs matched in v∞, then differential correction | Tour candidates |
| Free return | Differential correction from a patched-conic guess to a return periapsis at entry altitude | Crewed lunar abort route |
| Rendezvous | Clohessy–Wiltshire equations within 10 km, Lambert beyond | Two-burn transfers, approach corridors |
| Low thrust | Edelbaum [22]: $\Delta v=\sqrt{V_0^2-2V_0V_f\cos(\frac\pi2\Delta i)+V_f^2}$ with V₀, V_f the circular speeds and Δi the plane change in radians. Interplanetary: 40 impulses along a Kepler arc (Sims–Flanagan). | 5,784 m/s from 7,000 km and 28.5° to geostationary; planar 4,471 m/s |
| Libration-point orbits | Families computed offline in the circular three-body problem for 12 body pairs, checked against [21], stored as initial states; then multiple shooting in the real ephemeris, 4 points per revolution over 10 revolutions | Halo, near-rectilinear halo, Lyapunov and distant retrograde orbits, transfers onto them |

**Differential correction** is one repeatable function used by every tool above and by guidance in 05.

| Part | Content |
|---|---|
| Controls | A chosen set from: the three components of one burn, its time, and the same for a second burn |
| Event | The ORB-M8 event at which the path is judged, such as a periapsis, an entry or a given time |
| Goal `flyby` | B-plane point (B·T, B·R) and arrival time; met within 1 km and 1 s |
| Goal `orbit` | Up to three of periapsis radius, apoapsis radius or period, inclination and node; met within 100 m, 0.1 s and 0.001° |
| Goal `place` | Latitude, longitude and flight-path angle at the entry altitude or at the surface; met within 0.001° and 0.01° |
| Goal `meeting` | Position of another craft at a given time; met within 10 m |
| Limit | The most speed change the caller allows |
| Result | Burn or burns, the speed change they need, the remaining miss, and a not-converged flag |

Each iteration integrates the path with ORB-M4 together with its transition matrix Φ, from the variational equations $\dot\Phi=\begin{bmatrix}0&I\\\partial\mathbf a/\partial\mathbf r&0\end{bmatrix}\Phi$, maps Φ onto the one to three goal conditions, and takes the minimum-norm Newton step, limited to 100 m/s per iteration. There are at most 10 iterations, and the best iterate is returned. If it has not converged, or needs more than the limit, the caller commands no burn. The goal tolerances are Tuned. An iteration costs three times the path alone, so a lunar transfer takes about 120 million operations for 10 iterations.

The Clohessy–Wiltshire equations describe small relative motion about a circular orbit with rate n (x outward, y along the track, z across):

$$\ddot x-2n\dot y-3n^2x=0,\qquad \ddot y+2n\dot x=0,\qquad \ddot z+n^2z=0$$

After one revolution their error is 3 m at 1 km separation, 283 m at 10 km and 28 km at 100 km, which is why the tool stops at 10 km.

The 9:2 near-rectilinear halo orbit, computed in the circular three-body problem, has a period of 6.56 days and passes between 3,257 and 71,200 km from the Moon's center. NASA quotes about 3,500 and 71,000 km for the flight orbit in the real ephemeris [23], so the low point of the stored family member is 7% under the published figure (ORB-V14a) and multiple shooting has to close that gap.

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

The path on the map is ORB-M4 run ahead from the navigation estimate in NAV, in the agency's model of the worlds. It is what the agency expects, and it equals what the craft will do only as far as the estimate is right. It is stored as dense-output segments, extended in the background and drawn from the polynomials. A new thrust, drag or attitude mode discards the segments after that time. While an engine runs, the coast after cutoff is recomputed at 1 m tolerance for display. Predicted paths never feed back into the simulation.

While the player drags a burn, the path and its uncertainty band are redrawn continuously. The targets on one core are 50 ms for the path and 250 ms for the band.

| Item | Operations for a lunar transfer |
|---|---|
| Path, about 1,000 force evaluations | 4 million |
| Band from 26 chosen runs ([document 15](15-prediction-and-explanation.md) chooses them) | 104 million |
| Linear band while dragging, from Φ and the NAV covariance | 12 million |

Where a path is too slow to meet the target while dragging, the planner lowers the gravity degree for the drag and recomputes at full degree on release.

### ORB-M13 Fleet ledger

**Membership.** A craft is in the ledger when it is uncrewed, has been put in routine operation, is either in an orbit that ORB-M9 may average or geostationary and kept in its control box, and has no command waiting other than station-keeping. Membership never depends on whether the player has selected it or is looking at it. Selecting a ledger craft shows its estimated position and nothing else changes. Two things move it to ORB-M9 or ORB-M4: a logged command, such as taking its controls or scheduling a burn, and a simulated event, such as a predicted close approach, a fault or a consumable limit.

**Motion.** Brouwer's closed-form rates for node, periapsis and mean anomaly (first order in J₂ and J₄, second in J₂), and altitude loss at $\dot a=-\bar\rho\,\frac{C_dA}{m}\sqrt{\mu a}$. Here $\bar\rho$ is density averaged over the orbit in kg/m³ and C_dA/m the drag coefficient times area over mass, in m²/kg.

**Geostationary craft** need neither averaging nor integration while they are kept in their box, because station-keeping holds them there. The ledger carries the assigned longitude, known to the half-width of the box (0.1° is 74 km), and charges 41 to 51 m/s a year for north–south and up to 1.8 m/s for east–west station-keeping, the most that Earth's oval equator can ask. The craft moves to ORB-M4 when that propellant runs out, when station-keeping stops, or on a command, starting in the middle of its box with no drift and no inclination, and drifts from there. For the screening below, its position error is the box in place of the 10 km. A craft in any other orbit longer than 6 hours is not a ledger member and is integrated.

**Close approaches.** Once per simulated day, and whenever a craft in Live, Fast or Coast changes its orbit, each ledger craft is screened against every craft in those regimes. Craft in ORB-M9 are not screened, because their position along the orbit is not tracked. Pairs whose altitude ranges, padded by 30 km, don't overlap are skipped. For the rest, the separation over the next 24 hours is computed from the closed-form positions, and the ledger craft is promoted if it falls below 30 km: 20 km of margin, twice the distance at which craft join a local scene, plus 10 km for the error of the closed-form position. That allowance covers the short-period J₂ motion that mean elements leave out, about 2 km radially and 3 km along the track in low Earth orbit, and less than 1 km of along-track drift in a day from a 10% error in mean density (Tuned). Ledger craft are not screened against each other; collisions among background objects and with craft in ORB-M9 belong to the debris model of document 10, [FLR-M11](10-failures-and-reliability.md#flr-m11-breakup-collisions-and-debris-growth).

## 4. Behavior under time warp

| Regime | What runs | Hand-off |
|---|---|---|
| Live, Fast | ORB-M3 with full forces. The anchor runs ORB-M4. | To Coast: slosh has settled or been ended by the capture rule in [03](03-structures-and-mass.md#4-behavior-under-time-warp). Then **r** = **R** + **ρ**, rounded once (below 1 nm in Earth orbit). Same gravity model, so energy and angular momentum carry over to rounding. |
| Coast | ORB-M4 with all forces. Drag and sunlight follow the declared attitude mode. | To Live: the craft becomes its own anchor with **ρ** = 0. Nothing changes. |
| Campaign | ORB-M9 for close orbits, ORB-M4 for everything else, ORB-M13 for the background fleet | Through the averaging in ORB-M9. The averaged semi-major axis, plane and eccentricity vector are conserved to better than 1 m and 10⁻⁶. Position along the orbit is conserved on a direct round trip and only estimated after an elapsed interval. |

A craft returned from Campaign before one full revolution has passed is restored from its saved entry state and propagated in Coast. This stops repeated switching from adding small errors.

**Delegated flights** ([foundations 4.4](00-foundations.md#44-delegated-flights)). A flight job runs ORB-M3 and ORB-M4 as Live does, so its path is the one the player would have seen by watching. A certified table holds propellant, wear and loads but no path, so a craft advanced from one enters the campaign in the orbit of its flight plan, at the planned time. If the player opens that flight, the position and speed shown are those of its full job, without a scale factor, and the recorded orbit doesn't change. Taking over makes the job's path the craft's own from that moment.

**Cruise uses the tolerance of ORB-M4 in every regime**, including Campaign at the fastest warp. A looser one would save little and would give two paths for one flight: a year of cruise takes only 829 force evaluations at 1 mm, against 517 at 10 cm.

In the tested cases the tolerances of foundations 4.3 are met: 0.01 m a day against 10 m on a closed orbit, 2 m a year against 1 km in cruise, and 0.3% and 0.003° against 1% and 0.1° in Campaign.

A regime follows from what happens to the craft and what it has been told to do, never from the view. Events come from ORB-M8 in Coast and in ORB-M4 orbits under Campaign. ORB-M9 predicts periapsis altitude, eclipse seasons and re-entry from the averaged state, then hands over to Coast 3 revolutions before the event.

## 5. Inputs and outputs

| Direction | Packet | Contents used or supplied |
|---|---|---|
| In | COMMAND | Declared attitude mode, low-thrust direction mode, burns when they fall due |
| In | MASS | Mass, for **F**/m. While propellant sloshes, the rigid part's mean sideways acceleration comes from the solution in STR-M9. |
| In | FORCE | Every source except slosh, in the vehicle frame, turned with the attitude quaternion from 05. In Coast and Campaign, 04 supplies $\frac{C_dA}{m}$ for each attitude mode, including tumbling, and density as a function of position and time that returns a value and changes nothing. |
| In | GROUND | Terrain height, and the highest elevation per 1° tile, for the impact event |
| In | NAV, BELIEF | Estimated state and covariance, and the agency's model of each world, for ORB-M11 and ORB-M12 |
| Out | ENV | Position and velocity; latitude, longitude and altitude over the ellipsoid; gravity vector and 3 × 3 gradient; Sun direction, solar flux, eclipse fraction; solar zenith angle and local solar hour angle at the point below the craft |
| Out | FORCE | Sunlight pressure, one set per plate with its point of application |
| Out | events | Time, type and state for each event in ORB-M8, written to the event log |

Station-keeping control laws belong to 05. This document supplies the target orbit and the sensitivities Φ.

The gravity gradient sent to 05 for torques is the central term, $\frac{\mu}{r^3}(3\hat{\mathbf r}\hat{\mathbf r}^T-I)$, plus J₂. Harmonics of degree 3 to 26, which this leaves out, change it by at most 0.75% in a 100 km lunar orbit and 1.3% at 30 km.

## 6. Computing cost

Section 3 lists state and operations per step. Trigonometric functions count as 40 operations. No compiled code has been timed. At roughly one operation per nanosecond, a Live step costs 5 µs near Earth and 76 µs in low lunar orbit, against the vehicle-step limit of 2.25 ms and goal of 250 µs.

One force evaluation costs about 3,400 operations near Earth and 39,000 near the Moon: 1,600 for the ten bodies, 500 for rotation, relativity, eclipse and sunlight, and 1,260, 6,500 or 37,000 for harmonics at degree 8, 20 or 50.

| Use | Rate | Load per craft |
|---|---|---|
| Live, near Earth or Moon | 100 steps a second, each with gravity at the craft and at the anchor | 0.5 or 8 million operations a second |
| Coast at 100,000×, low Earth orbit | 4,700 evaluations a day, 1.16 days a second | 18 million a second |
| Coast at 100,000×, low lunar orbit | about 5,000 a day | 230 million a second |
| Campaign at 10,000,000×, low Earth orbit | 4 rate evaluations a day × 48 points | about 12 million a second |
| Campaign at 10,000,000×, low lunar orbit | 8 a day × 48 points at degree 30 | about 650 million a second |
| Ledger at 10,000,000× | 400 per 10-day step | under 0.01 million a second |
| Cruise, one year | 829 evaluations | 2 million in all |
| Lunar transfer prediction | about 1,000 evaluations | 4 million per path; 120 million per differential correction |
| Ledger screening | 2,000 per pair that passes the altitude filter, daily | At most 20 million a day for 10,000 satellites against one craft: 23 million a second at 100,000× |
| Porkchop plot | 20,000 Lambert solutions | about 20 million |

The expensive case is a low lunar orbit under high warp: more than a few such craft will hold the warp factor down.

A stored Coast step takes 400 bytes, so a day in low Earth orbit is 156 kB.

**Determinism.** Iteration counts are fixed everywhere: 60 bisections for the ellipsoid, 7 duplications, 8 Householder steps, 2 exit-map repeats, 10 correction iterations. Only ORB-M4 adapts, and its control uses arithmetic and square roots alone. Sine, cosine, arcsine and arccosine come from the shared math library. Bodies are summed in a fixed order: Sun, Mercury to Pluto, then moons by identifier. Fused multiply-add is forbidden in all simulation math, because a compiler that contracts a product and a sum on one platform and not another changes the last bit and with it every later step.

## 7. Limits that feed the failure model

| Quantity | Limit | Consequence |
|---|---|---|
| Altitude over terrain | 0 m, with impact speed and angle | Impact, passed to [09](09-surface-contact-and-landing.md) for a landing or to [10](10-failures-and-reliability.md) |
| Dynamic pressure in Coast | 0.01 Pa | Leaves Coast; entry handled by 04 |
| Eclipse duration, s | The vehicle's design eclipse | Battery depth of discharge (06) |
| Predicted time to entry or impact, days | 30 days for a crewed craft without a planned burn | Warning, warp stop |
| Station-keeping offset | The control box: default ±0.1° in geostationary, 50 km for halo orbits (Tuned) | Orbit lost, with the cost to return shown |
| Station-keeping propellant, m/s left | 0 | Drift begins; the orbit decays or departs |

## 8. Validation cases

Checked cases are reproduced by the script today. A fit is a case whose input or tolerance was settled after its answer was known, and it doesn't count as a pass. Of 48 scripted cases, 43 pass, 1 misses its tolerance and 4 are fits; 15 more are targets for the real implementation. The venue for every checked case and fit is the design script.

| ID | Quantity | Kind | Computed | Expected | Tolerance | Source | Status |
|---|---|---|---|---|---|---|---|
| ORB-V1a | Coast position error, LEO, 1 day | Analytic | 0.013 m | 0 | 1 m | closed form | Checked, pass |
| ORB-V1b | Coast position error, transfer orbit, 3 days | Analytic | 1.8 m | 0 | 10 m | closed form | Checked, pass |
| ORB-V1c | Live position error, LEO, 1 day at 10 ms, scaled by h² from a 1 s run | Analytic | 0.028 m | 0 | 1 m | closed form | Checked, pass |
| ORB-V2a, b | Relative change of energy and polar angular momentum with J₂ to J₄, 1 day | Analytic | 1.3 × 10⁻¹⁰, 0.7 × 10⁻¹⁰ | 0 | 10⁻⁹ | conservation | Checked, pass |
| ORB-V3 | Apsis time error on a transfer orbit | Analytic | 0.28 ms | 0 | 1 ms | closed form | Checked, pass |
| ORB-V4 | Sun-synchronous inclination at 705 km | Component | 98.23° | 98.2° | 0.1° | Landsat 8 [28] | Checked, pass |
| ORB-V5 | Critical inclination with second-order terms, 12 h orbit | Analytic | 63.42° | 63.435° | 0.1° | arccos(1/√5) | Checked, pass |
| ORB-V6a, b | Geostationary inclination drift from the equator, 1997 and 2006 | Component | 0.765, 0.952° a year | 0.75, 0.95 | 0.05 | textbook range (unconfirmed) | Checked, pass |
| ORB-V7 | LRO position error after one revolution, degree 26 | Component | 0.34 km | 0 | 0.5 km | JPL Horizons [15] | Fit: the tolerance was set after the first run |
| ORB-V8a | Lifetime of an orbit like the Apollo 16 subsatellite's, 24 orientations, ORB-M9 at degree 26 | Mission | 16 to 50 days, median 35 | 34 to 35 days | flown value inside the range | [16], [17] | Fit: the criterion was changed from the median to the range after the first run |
| ORB-V8b | Impacts within 60 days for an orbit like the Apollo 15 subsatellite's, 6 orientations | Mission | 0 | 0 (it flew over a year) | 0 | [16] | Checked, pass |
| ORB-V8c | Averaged lunar periapsis change, 2 days, degree 14 | Analytic | 4.678 km | 4.679 km | 2% | Coast | Checked, pass |
| ORB-V9a | Apollo 11 injection energy C3, with altitude over the ellipsoid | Mission | −1.3911 km²/s² | −1.3916 | 0.005 | [18] | Fit: this comparison is what shows the published altitude is measured from the ellipsoid |
| ORB-V9b | Apollo 11, 23.9 h after injection: speed change at injection that removes the altitude miss | Mission | 1.4 m/s (altitude +0.23%) | 0 | 5 m/s | [18] | Checked, pass |
| ORB-V9c | Apollo 11 velocity at the same time | Mission | 5,048 ft/s, +0.47% | 5,025 ft/s | 1% | [18] | Checked, pass |
| ORB-V10 | Artemis I position error after 4 days in its distant retrograde orbit | Mission | 7.8 km | 0 | 20 km | JPL Horizons [15] | Fit: the tolerance was set after the first run |
| ORB-V11 | Same motion computed in Earth and Moon frames, 4 days | Analytic | 1.4 × 10⁻⁶ m | 0 | 0.1 m | | Checked, pass |
| ORB-V12 | Patched conics against N-body on a lunar transfer | Comparison | see opening | | none | | Checked, no pass criterion, not counted |
| ORB-V13a | Sun–Earth L2 distance | Component | 1.508 million km | 1.5 | 1% | NASA, rounded [29] | Checked, pass |
| ORB-V14a | 9:2 near-rectilinear halo orbit, lowest radius | Component | 3,257 km | about 3,500 km | 5% | [23] | **Checked, miss: −6.9%** |
| ORB-V14b | Same orbit, highest radius | Component | 71,222 km | about 71,000 km | 5% | [23] | Checked, pass |
| ORB-V16a, b | Campaign decay over 30 days, two orbits | Analytic | +0.29%, −0.05% | Coast | 1% | Coast | Checked, pass |
| ORB-V16an, bn | Campaign node over 30 days, two orbits | Analytic | 0.0022°, 0.0028° | 0 | 0.1° | Coast | Checked, pass |
| ORB-V17 | Coast to Campaign and back, position | Analytic | 1.7 mm | 0 | 10 m | | Checked, pass |
| ORB-V18 | Mercury's relativistic perihelion advance | Analytic | 42.980″ a century | 42.980″ | 0.1% | closed form | Checked, pass |
| ORB-V19 | Longest geostationary eclipse | Component | 71.6 min | 72 min | 5% | textbook (unconfirmed) | Checked, pass |
| ORB-V20 | Clohessy–Wiltshire error at 1 km after one revolution | Analytic | 2.8 m | 0 | 10 m | exact motion | Checked, pass |
| ORB-V21 | Low-thrust spiral with Edelbaum's Δv: final semi-major axis | Analytic | 42,166 km | 42,164 km | 1% | Edelbaum | Checked, pass |
| ORB-V22 | Earth to Mars Hohmann time | Analytic | 258.9 days | 259 days | 1% | textbook (unconfirmed) | Checked, pass |
| ORB-V23a | Lambert arrival error, 200 transfers | Analytic | 5 × 10⁻¹⁴ au | 0 | 10⁻¹⁰ au | Kepler propagation | Checked, pass |
| ORB-V23b, c | Launch energy from the real dates of Mars 2020 and InSight, planet positions from [20] | Component | 14.50, 8.13 km²/s² | 14.49, 8.19 | 2% | from memory (unconfirmed) | Checked, pass |
| ORB-V24 | Coast position error in cruise, 1 year | Analytic | about 2 m | 0 | 1 km | fixed-step run, converged to 2 m | Checked, pass |
| ORB-V25 | Ellipsoid gravity near Phobos | Analytic | 0.03% | 0 | 1% | sum of 905,000 mass elements | Checked, pass |
| ORB-V26 | Light craft with shadow-edge steps, 1 day | Analytic | 0.05 m | 0 | 10 m | 10 s fixed steps | Checked, pass |
| ORB-V27 | Live burn on a moving anchor, position | Analytic | 0.01 mm | 0 | 0.1 m | high-order run | Checked, pass |
| ORB-V28 | Pass 30 km from Phobos, position | Analytic | 3 mm | 0 | 1 m | 5 s fixed steps | Checked, pass |
| ORB-V29 | Space Station altitude loss with density from 04, over 30, 30 and 25 days without an engine: quiet Sun in 2021, active Sun with a magnetic storm and without one in 2024 | Mission | | 0.316, 3.740 and 2.600 km | 30%, the default for upper-atmosphere density | [19] | Target, headless mission, the same as AER-V32. That is 10.5, 125 and 105 m a day. With a drag coefficient of 2.2 it needs a mean density of 3.5, 39 and 39 × 10⁻¹³ kg/m³. |
| ORB-V30 | New Horizons, Voyager 1 and Voyager 2 at Jupiter: flyby time and distance | Mission | | JPL Horizons | 1 hour, 0.1% | [15] | Target, headless mission (Voyager 1 is also ESC-T1 of the [escape probe](missions/escape-probe.md)) |
| ORB-V31 | Apollo 11 from injection to lunar orbit insertion, with the evasive burn and midcourse correction | Mission | | [18] | 5 m/s of correction | [18] | Target, headless mission ([Apollo 11](missions/apollo-11.md)) |
| ORB-V32 | LRO position after 24 h at degree 50 | Component | | 0 | 1 km | JPL Horizons [15] | Target, component test |
| ORB-V33 | Craft under gravity alone: Live path equals Coast path on every platform | Analytic | | identical bits | exact | | Target, component test |
| ORB-V34 | Two crossings inside one Coast step, 1,000 grazing eclipses and shallow entries | Analytic | | all found | none missed | fine fixed-step run | Target, component test |
| ORB-V35 | Same burn queued at different times before it falls due | Analytic | | identical bits | exact | | Target, component test |
| ORB-V36 | Planner redraw of a lunar transfer on one core | Component | | path 50 ms, band 250 ms | not exceeded | section 3, ORB-M12 | Target, component test |
| ORB-V37 | Live burn of 60 s with two sloshing tanks, 150 t on 700 t, and a 1° gimbal swing each way: position | Analytic | 0.08 mm | 0 | 0.1 m | high-order run | Checked, pass |
| ORB-V38 | Coast over 4 days with 8 changes of origin body between Earth and Moon: position | Analytic | 5 × 10⁻⁷ m | 0 | 0.1 m | one frame throughout | Checked, pass |
| ORB-V39 | 60 thruster pulses in 60 s at random times inside the 10 ms steps: position | Analytic | 0.0005 mm | 0 | 1 mm | exact restarts | Checked, pass |
| ORB-V40 | 60 s of thrust on a surface anchor, from 900 m: position over the ground | Analytic | 0.0002 mm | 0 | 10 mm | high-order run in inertial axes | Checked, pass |
| ORB-V41 | Two craft 5 km apart in a shared scene for 600 s: separation | Analytic | 0.0001 mm | 0 | 1 mm | two separate high-order runs | Checked, pass |
| ORB-V42 | Lunar transfer corrected from the patched-conic guess to a 100 km periapsis and a set arrival time: periapsis miss, after 2 iterations and 22 m/s | Component | 20 m | 0 | 100 m, within 10 iterations | goal tolerance of ORB-M11 | Checked, pass |
| ORB-V43 | Sunlit share of one low orbit from its shadow edges | Analytic | 0.60989 | 0.60988 | 0.1% | 40,000 samples | Checked, pass |
| ORB-V44 | Sunlight force on a sphere of 200,000 flat plates, as a share of pressure × area | Analytic | 1.0444 | 1.0444 | 0.1% | closed form | Checked, pass |
| ORB-V45a | Sun, Mercury, Venus, Earth, Moon and the barycenters of the systems of Mars to Pluto, each from the Solar System barycenter and from each other, 1951 to 2149, also at the ends of segments: largest distance | Component | | 0 | 1 m | DE440 [1], read with SPICE [30] | Target, component test |
| ORB-V45b | The same bodies at the same times: largest error of a velocity | Component | | 0 | 1 mm/s | DE440 [1], read with SPICE [30] | Target, component test |
| ORB-V46 | UTC dates turned into TDB, 1951 to 2149, around and inside every leap second, and given as the start of a flight: largest error | Analytic | | 0 | 1 µs | SPICE's formula with the leap seconds of naif0012 [31], worked out in more digits than a double holds | Target, component test |
| ORB-V47 | Body-fixed axes of the Sun, the planets and the Moon, 1951 to 2149: largest angle | Component | | 0 | 10⁻⁸ rad | pck00011 [25], read with SPICE [30] | Target, component test |
| ORB-V48a | Six flights among the real planets: past the Moon 4,500 km from its center, past Earth 40,000 km from its center, past Jupiter 2 million km from its center, into the Moon, into Earth, and 200 days around the Sun. Largest error of an apsis, a node, a closest approach or an impact | Component | | 0 | 1 ms | flights with DE440 [1] in fixed steps, by two methods | Target, component test |
| ORB-V48b | The same flights: largest error of entering or leaving a sphere of influence | Component | | 0 | 1 s | the same | Target, component test |
| ORB-V48c | The same flights: events missed, invented, or told too early or too late, and times at which the origin is not the dominant body of ORB-M6 | Component | | 0 | none | the same | Target, component test |

Notes on the evidence:

- **ORB-V7 and ORB-V10.** The first is limited by the gravity terms above degree 26. The second is limited by the 0.1 m/s rounding of the starting velocity, which can grow to about 20 km in four days. By day 5 the Artemis error is 102 km, because the spacecraft made a 13.3 m/s burn that the test doesn't include.
- **ORB-V8a.** The orientation of the real orbit was not available, so the test spans 24 of them, and the median matching the flown lifetime is partly luck. The shortest lifetime also depends on the step: a run with half the step, 36 orientations and impact counted at 2 km altitude gave 13 days.
- **ORB-V9.** The table in [18] doesn't say what its altitude is measured from. Read from the mean radius or the equatorial radius, the injection energy comes out −1.507 or −1.380 km²/s²; read from an ellipsoid (the Fischer 1960 figure is assumed) at the published latitude, it matches the published energy, and the published geocentric latitude and inclination are recovered as well. The coast uses Earth with J₂, the Moon and the Sun. It leaves out the separation, the docking and the crew's 6.0 m/s evasive burn 1 h 50 min after injection, whose direction the table doesn't give. Two-body motion alone would end 0.59% high.
- **ORB-V14a.** The reference is a rounded figure for the flight orbit in the real ephemeris; the computed value is the member of the circular three-body family with the same period. The miss stands until multiple shooting in the ephemeris has been run.
- **Reference runs.** To save time, some long Coast reference runs used a looser tolerance than 1 mm: 0.1 m for ORB-V7, V8c and V21, and 1 cm for V9, V12 and V16.
- **Not covered.** The hysteresis of frame switches where a craft turns back near an edge (ORB-V38 forces its switches, and ORB-V48 crosses each edge once), the averaging of plates over spin and dead band, differential correction for the goals `flyby`, `place` and `meeting`, ledger screening, geostationary craft in the ledger and cross-platform repeatability have no test yet. The lunar field was tested at degree 26, not the shipped 50. ORB-M9 was compared with Coast using J₂ to J₄, drag in an exponential atmosphere, Sun and Moon near Earth, and degree 14 at the Moon, but not with sunlight, low thrust or its full degree. The slosh case has constant mass and turns in one plane only. The ledger's altitude loss was not compared with ORB-M9. The Lambert solver was tested for zero revolutions only. Multiple shooting, Sims–Flanagan and free return are specified but have not been run.

## 9. Uncertain or speculative

Nothing here is speculative physics. The uncertain parts are these:

- **Decay forecasts** are limited by the density from 04, not by the 0.3% that the method adds.
- **Moon ephemerides beyond the JPL span**, which ends between 2199 and 2600. The offline continuation has not been built, and its error is unknown.
- **Values marked (unconfirmed)** are standard figures that were not checked against a source.
- **Tuned values**: default reflectivities, event accuracies, goal tolerances of the differential correction, the ledger's 30 km screening distance, and the station-keeping boxes in section 7.
- **Operation counts** are estimates from the equations; the timing targets in ORB-M12 are untested.

## 10. Questions for other teams

None are open.

## 11. Sources

"Opened" means the page or file was read for this document. "Listed" means that only its title and address were seen in a search, so check it before relying on it.

1. JPL, [DE440 and DE441](https://ssd.jpl.nasa.gov/doc/de440_de441.html). Opened.
2. Park et al., 2021, "The JPL Planetary and Lunar Ephemerides DE440 and DE441", *Astronomical Journal* 161:105, [PDF](https://ssd.jpl.nasa.gov/doc/Park.2021.AJ.DE440.pdf). Opened.
3. Archinal et al., [Report of the IAU Working Group on Cartographic Coordinates and Rotational Elements: 2015](https://www.usgs.gov/publications/report-iau-working-group-cartographic-coordinates-and-rotational-elements-2015). Listed; its values are read from [25]. The lunar terms in the script agree with that file.
4. [Non-singular representations of the gravitational potential](https://tdl-ir.tdl.org/items/d8e85783-122a-4584-bfd4-71cbdd576496), Texas Digital Library. Listed. The equations here agree with a numerical gradient of the potential to 2 × 10⁻¹⁰.
5. NASA PDS Geosciences Node, GRAIL gravity model GL0660B, [label](https://pds-geosciences.wustl.edu/grail/grail-l-lgrs-5-rdr-v1/grail_1001/shadr/jggrx_0660b_sha.xml) and [coefficients](https://pds-geosciences.wustl.edu/grail/grail-l-lgrs-5-rdr-v1/grail_1001/shadr/jggrx_0660b_sha.tab). Opened. Reference radius 1,738.0 km; degrees 2 to 26 are used in the script.
6. NASA Goddard, [Mars Gravity Field: GMM-3](https://pgda.gsfc.nasa.gov/products/57), with the [coefficients](https://pds-geosciences.wustl.edu/mro/mro-m-rss-5-sdp-v1/mrors_1xxx/data/shadr/gmm3_120_sha.tab) at the PDS. Opened. Reference radius 3,396.0 km.
7. Iess et al., 2018, Jupiter's gravity from Juno, as tabulated in *Astronomy & Astrophysics* 2019, [Table 1](https://www.aanda.org/articles/aa/full_html/2019/12/aa35938-19/T1.html). Opened. The later [Durante et al. 2020 model](https://pdsatmospheres.nmsu.edu/data_and_services/atmospheres_data/JUNO/logs/The%20Durante2020%20Gravity%20Field%20Model.pdf) was opened but its description doesn't list the harmonics.
8. Iess et al., 2019, "Measurement and implications of Saturn's gravity field and ring mass", *Science* 364, [Table 1 at the PDS Atmospheres Node](https://atmos.nmsu.edu/data_and_services/atmospheres_data/Cassini/logs/Table%201Measured%20gravity%20harmonic%20coefficients.pdf). Opened. Reference radius 60,330 km.
9. NASA Goddard, [Mercury Gravity Field: HgM008](https://pgda.gsfc.nasa.gov/products/71), with the [coefficients](https://pds-geosciences.wustl.edu/messenger/mess-h-rss_mla-5-sdp-v1/messrs_1001/data/shadr/ggmes_100v08_sha.tab) at the PDS. File opened. Reference radius 2,440 km.
10. Williams, [dop853](https://github.com/jacobwilliams/dop853), modern Fortran version of the Hairer and Wanner code. Listed. The script uses the same coefficients from SciPy.
11. Rosengren, [doctoral dissertation](https://ccar.colorado.edu/scheeres/scheeres/assets/ThesesAbstracts/rosengren_dissertation.pdf), University of Colorado, on averaged dynamics in vector elements. Listed.
12. Brouwer, 1959, ["Solution of the problem of artificial satellite theory without drag"](https://articles.adsabs.harvard.edu/pdf/1959AJ.....64..378B), *Astronomical Journal* 64, 378. Listed. The node rate used here agrees with integration to 5 × 10⁻⁶ degrees a day.
13. Izzo, 2014, ["Revisiting Lambert's Problem"](https://arxiv.org/abs/1403.2705v2). Listed.
14. *Astronomy & Astrophysics*, 2026, [table of Uranus and Neptune gravity](https://www.aanda.org/articles/aa/full_html/2026/02/aa57605-25/T1.html), citing French et al. 2024 and Wang et al. 2023. Opened.
15. JPL, [Horizons API](https://ssd-api.jpl.nasa.gov/doc/horizons.html). Opened. State vectors for Artemis I (−1023), the Moon, the Sun and LRO (−85) were read from it in December 2026 and are embedded in the script. The Artemis I vectors are rounded to 1 km and 0.1 m/s.
16. NASA Science News, 2006, ["Bizarre Lunar Orbits"](https://phys.org/news/2006-11-bizarre-lunar-orbits.pdf), copy at phys.org. Opened. Gives 35 days and 425 orbits, inclinations of 11° and 28°, and frozen orbits at 27°, 50°, 76° and 86°.
17. NASA, [Apollo 16 Subsatellite](https://science.nasa.gov/mission/apollo-16-subsatellite/). Opened. Gives 34 days and 10°.
18. NASA SP-4029, *Apollo by the Numbers*: [Apollo 11 Translunar Phase](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11f_Translunar_Phase.htm) and [Translunar Injection](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-24_Translunar_Injection.htm). Opened.
19. NASA Johnson Space Center, International Space Station trajectory data, files by date in its [public archive](https://nasa-public-data.s3.amazonaws.com/). Read. Three spans of them are in [oracles/orbit](../../oracles/orbit/README.md#the-space-stations-height).
20. JPL, [Approximate Positions of the Planets](https://ssd.jpl.nasa.gov/planets/approx_pos.html). Listed. Used for ORB-V23 only, with element values from memory; the Earth position agrees with Horizons to 11,400 km or better.
21. JPL, [Three-Body Periodic Orbits API](https://ssd-api.jpl.nasa.gov/doc/periodic_orbits.html). Listed.
22. Di Carlo and Vasile, 2021, [Analytical solutions for low-thrust orbit transfers](https://strathprints.strath.ac.uk/77117/1/Di_Carlo_Vasile_CMDA_2021_Analytical_solutions_for_low_thrust_orbit_transfers.pdf). Listed.
23. NASA, [paper on the near-rectilinear halo orbit planned for the Gateway](https://ntrs.nasa.gov/api/citations/20190029093/downloads/20190029093.pdf), NTRS 20190029093. Opened. Gives a perilune radius of about 3,500 km, an apolune radius of about 71,000 km and a period of about 6.5 days.
24. JPL NAIF, [summaries of the satellite ephemeris files](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/satellites/aa_summaries.txt). Opened. Bodies and time spans.
25. JPL NAIF, [planetary constants file pck00011](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/pck/pck00011.tpc). Opened. Poles, prime meridians and libration terms from the IAU reports.
26. GFZ, International Centre for Global Earth Models, [EGM2008 coefficients](https://icgem.gfz.de/tom_longtime), and the description by Pavlis and others, [table 13](https://topex.ucsd.edu/pub/sandwell/NGA_proposal/EGM2008-pip.pdf). Opened to degree 32. Reference radius 6,378.1363 km.
27. NASA PDS Geosciences Node, Magellan gravity model to degree 120, [SHGJ120P.A01](https://pds-geosciences.wustl.edu/mgn/mgn-v-rss-5-gravity-l2-v1/mg_5201/gravity/shgj120p.a01). Opened to degree 32. Reference radius 6,051.0 km.
28. NASA, [Landsat 8](https://landsat.gsfc.nasa.gov/satellites/landsat-8/). Opened. 705 km, 98.2°.
29. NASA, [Webb's orbit](https://science.nasa.gov/mission/webb/orbit/). Opened. L2 at 1.5 million km.
30. JPL NAIF, [SPICE toolkit](https://naif.jpl.nasa.gov/naif/toolkit.html), version N0067. Used for ORB-V45 to V48. Older versions can't read the terms for Mars in [25].
31. JPL NAIF, [leap seconds file naif0012](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/lsk/naif0012.tls). Opened. Leap seconds to 1 January 2017 and the formula for TDB minus TT.
