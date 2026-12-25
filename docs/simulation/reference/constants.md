# Shared constants

Every simulation document uses these values. If you need a different one, change it here and say why.

## Defined and derived physical constants

The speed of light, Planck constant, Boltzmann constant, elementary charge and Avogadro constant are exact by definition of the SI ([1]). The gas and Stefan–Boltzmann constants follow from them.

| Constant | Symbol | Value |
|---|---|---|
| Speed of light | c | 299 792 458 m/s (exact) |
| Planck constant | h | 6.626 070 15 × 10⁻³⁴ J s (exact) |
| Boltzmann constant | k | 1.380 649 × 10⁻²³ J/K (exact) |
| Elementary charge | e | 1.602 176 634 × 10⁻¹⁹ C (exact) |
| Avogadro constant | N_A | 6.022 140 76 × 10²³ /mol (exact) |
| Molar gas constant | R | 8.314 462 618 J/(mol K) (= k N_A) |
| Stefan–Boltzmann constant | σ | 5.670 374 419 × 10⁻⁸ W/(m² K⁴) (= 2π⁵k⁴ / 15h³c²) |
| Gravitational constant | G | 6.674 30 × 10⁻¹¹ m³/(kg s²), ± 0.000 15 [2] |
| Standard gravity, for specific impulse only | g₀ | 9.806 65 m/s² (exact) |
| Astronomical unit | au | 149 597 870 700 m (exact) [2] |
| Light time for 1 au | | 499.004 784 s [2] |
| Julian year | | 365.25 days = 31 557 600 s |
| Mean solar flux at 1 au | S₀ | 1361 W/m² [3] |
| Obliquity of the ecliptic at J2000 | ε | 84 381.412″ = 23.439 28° [2] |

G is never used for orbits. Orbits use GM, which is known far better than G or mass alone.

## Gravitational parameters

System values include the moons and are what a spacecraft far away feels. Body values are for flight near that body. They come from the JPL DE440 ephemeris [2] and the JPL satellite ephemerides [4].

| Body | GM of the system, km³/s² | GM of the body alone, km³/s² |
|---|---|---|
| Sun | | 132 712 440 041.279 |
| Mercury | 22 031.868 551 | same |
| Venus | 324 858.592 | same |
| Earth | 403 503.235 625 (Earth + Moon) | 398 600.435 507 |
| Mars | 42 828.375 816 | 42 828.373 62 |
| Jupiter | 126 712 764.1 | 126 686 531.9 |
| Saturn | 37 940 584.841 8 | 37 931 206.23 |
| Uranus | 5 794 556.4 | 5 793 951.3 |
| Neptune | 6 836 527.100 58 | 6 835 099.97 |
| Pluto | 975.5 | 869.3 |

| Moon | GM, km³/s² | Mean radius, km |
|---|---|---|
| Moon | 4 902.800 118 | 1 737.4 |
| Phobos | 0.000 708 7 | 11.08 |
| Deimos | 0.000 096 2 | 6.2 |
| Io | 5 959.915 47 | 1 821.49 |
| Europa | 3 202.712 10 | 1 560.80 |
| Ganymede | 9 887.832 75 | 2 631.20 |
| Callisto | 7 179.283 40 | 2 410.30 |
| Enceladus | 7.210 37 | 252.10 |
| Titan | 8 978.137 10 | 2 574.76 |
| Triton | 1 428.495 46 | 1 352.60 |
| Charon | 106.1 | 606.0 |

## Planet size, rotation and surface

Radii, rotation, gravity and escape velocity are from JPL [5]. Oblateness J₂, solar flux and atmosphere values are from the NSSDC fact sheets [6]. Negative rotation is retrograde. JPL's gravity column is GM/r² at the equatorial radius and leaves out rotation. On Jupiter, for example, a body turning with the planet at the equator feels 22.6 m/s², not 24.79. The escape velocity column uses the mean radius. The game computes both from GM, radius and rotation, so these two columns are for reference only.

| Body | Equatorial radius, km | Mean radius, km | Sidereal rotation, days | Gravity, m/s² | Escape velocity, km/s | J₂ × 10⁶ | Solar flux, W/m² |
|---|---|---|---|---|---|---|---|
| Mercury | 2 440.53 | 2 439.4 | 58.6462 | 3.70 | 4.25 | see 01 | 9083 |
| Venus | 6 051.8 | 6 051.8 | −243.018 | 8.87 | 10.36 | 4.458 | 2601.3 |
| Earth | 6 378.1366 | 6 371.0084 | 0.997 269 68 | 9.80 | 11.19 | 1082.63 | 1361.0 |
| Moon | 1 737.4 (mean) | 1 737.4 | 27.3217 | 1.62 | 2.38 | 202.7 | 1361.0 |
| Mars | 3 396.19 | 3 389.50 | 1.025 956 76 | 3.71 | 5.03 | 1960.45 | 586.2 |
| Jupiter | 71 492 | 69 911 | 0.413 54 | 24.79 | 60.20 | 14 736 | 50.26 |
| Saturn | 60 268 | 58 232 | 0.444 01 | 10.44 | 36.09 | 16 298 | 14.82 |
| Uranus | 25 559 | 25 362 | −0.718 33 | 8.87 | 21.38 | see 01 | 3.70 |
| Neptune | 24 764 | 24 622 | 0.671 25 | 11.15 | 23.56 | see 01 | 1.51 |

## Atmosphere summary

Only the headline numbers. The working models are in [document 04](../04-aerodynamics-atmospheres-entry.md).

| Body | Pressure at the surface | Density at the surface, kg/m³ | Scale height, km | Mean molar mass, g/mol | Main gases by volume |
|---|---|---|---|---|---|
| Venus | 92 bar | 65 | 15.9 | 43.45 | CO₂ 96.5%, N₂ 3.5% |
| Earth | 1.014 bar | 1.217 | 8.5 | 28.97 | N₂ 78.08%, O₂ 20.95%, Ar 0.93% |
| Mars | 6.36 mbar at mean radius, 4.0 to 8.7 mbar with season | about 0.016 | 11.0 | 43.49 | CO₂ 95.1%, N₂ 2.59%, Ar 1.94% |
| Jupiter | no surface; 1 bar level used | 0.16 at 1 bar | 27 | 2.22 | H₂ 89.8%, He 10.2% |
| Saturn | no surface; 1 bar level used | 0.19 at 1 bar | 59.5 | 2.07 | H₂ 96.3%, He 3.25% |

Values from [6]. Document 04 uses its own composition for each atmosphere. For Jupiter it follows the Galileo probe, which measured a slightly higher molar mass than the one here.

## Sources

1. BIPM, *The International System of Units (SI Brochure)*, 9th edition, 2019. The defining constants are exact.
2. JPL Solar System Dynamics, [Astrodynamic Parameters](https://ssd.jpl.nasa.gov/astro_par.html), citing CODATA 2018, IAU 2012 Resolution B1, and Park et al. 2021 for DE440. Read December 2026.
3. NASA NSSDC, [Earth Fact Sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html). Same value as the IAU 2015 nominal total solar irradiance.
4. JPL Solar System Dynamics, [Planetary Satellite Physical Parameters](https://ssd.jpl.nasa.gov/sats/phys_par/), satellite ephemerides MAR097, JUP365, SAT441, URA111, NEP097, PLU060.
5. JPL Solar System Dynamics, [Planetary Physical Parameters](https://ssd.jpl.nasa.gov/planets/phys_par.html).
6. NASA NSSDC [Planetary Fact Sheets](https://nssdc.gsfc.nasa.gov/planetary/factsheet/) for Venus, Earth, Moon, Mars, Jupiter and Saturn.
