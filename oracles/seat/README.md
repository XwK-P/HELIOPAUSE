# Tables for the Seat

Measured numbers that the physics of a crewed flight reads, or is checked against. Documents [03](../../docs/simulation/03-structures-and-mass.md), [04](../../docs/simulation/04-aerodynamics-atmospheres-entry.md), [06](../../docs/simulation/06-thermal-and-power.md) and [09](../../docs/simulation/09-surface-contact-and-landing.md) say what the game does with them.

| File | What | Read by the game | Used in |
|---|---|---|---|
| `winds/<site>.csv` | Wind by month and height over Cape Canaveral, Kourou and Kodiak | Yes, from 2 km up, and for the direction near the ground at 0.5 km. The last two columns not | AER-M5, AER-V47 |
| `winds/memory.csv` | How long and how far up a wind at those sites lasts | No, a comparison | AER-M5 |
| `winds/1961-05-05.csv` | The balloon sounding on the morning of the first American crewed flight | Only for a replay of that flight | [Mission page](../../docs/simulation/missions/suborbital-mercury-redstone-3.md) |
| `climate.csv` | Mean air temperature of each month at eight launch sites | Yes | THP-M8 |
| `nose_drag.csv` | Pressure drag of six nose shapes through the speed of sound | Yes, as the ratios of AER-M8 | AER-M8, AER-V48 |
| `clear_days.csv` | Air and ground on clear days at twelve places | No, a check | THP-V28 |
| `water_drops.csv` | 41 drops of a capsule onto water | No, a check | SRF-M9, SRF-V12 |
| `sonic_boom.csv` | Booms of two Apollo returns, heard on five ships | No, a check | AER-M20, AER-V50, AER-V51 |
| `cabin_noise.csv` | Rocket noise outside and inside a Mercury capsule | No, a check | STR-M11, STR-V30 |

"Read by the game" means through a table of its own. The game never opens this folder while it runs. Whoever builds a model makes its table from the file here, as `crates/sim-propulsion/tables` does for combustion, and a test compares the two.

`make_weather.py` makes the winds, the climate and the clear days. Don't edit those files by hand: change the script and run it again. The other four files are read by eye from the figures and tables of old reports.

## Reading a file

Lines that start with `#` are notes, and numbers in brackets there are the sources listed below. The next line names the columns. Units stand in the names or in the notes.

**Winds.** `east` and `north` are the parts of the wind that blow toward the east and toward the north. They are linear between two heights. A month's row belongs to the middle of the month, and values between two middles are linear in time, from December to January too. Above 30 km the last row holds. The two spreads are one standard deviation of a single sounding around the month's mean, so they hold the weather, the time of day and the change from year to year. A normal distribution with these means and spreads gives the speed that 95% of days stay below within 16% of the counted one, `most_95`, from 3 to 15 km, and within 23% above.

**Climate.** The same rule for the time of year. `fewest_years` is the number of years behind the worst month of the 30.

**Clear days.** `air_00` to `air_23` are means over the hour that ends then, in local standard time. The lowest and the highest ground temperature are the means of each day's extremes and not the extremes of the mean day.

## How the weather files were made

Put these downloads in one folder. The archives stay packed, except the monthly climate file.

| Files | From |
|---|---|
| `USM00074794.zip`, `FGM00081405.zip`, `USM00070350.zip` | [1], folder `access/data-por`, where `-data.txt` follows the station's name |
| `ghcnm*/…qcf.dat` | [2], `ghcnm.tavg.latest.qcf.tar.gz`, unpacked |
| `<station>-<year>.txt` for the stations of `clear_days.csv`: 2019 to 2024 for Titusville and Las Cruces, 2020 to 2023 for the others | [3], where the file is called `CRNH0203-<year>-<station>.txt` |

Then run `python -I make_weather.py <folder>`. It needs numpy and takes under a minute.

- A sounding counts if it has at least five winds. A height counts if a wind was measured within 3 km around it. Where a wind has a pressure but no height, the height comes from the levels around it.
- The sounding stations are 3 km from the launch site at Cape Canaveral, 65 km at Kourou and 35 km at Kodiak.
- Tyuratam has no station of its own in the list. Its climate is the mean of two stations at either side.
- A day counts as clear if its sunlight reached 93% (January) or 85% (July) of what THP-M8 gives for a clear sky. Stations with fewer than five such days in a month have no row for it.
- One sensor looks at the ground of each station. It sees grass or bare soil a few meters wide.

## The files read by eye

- **`nose_drag.csv`:** read to about 0.004 from curves that the report drew through flights of models. The ellipsoid's curve starts at Mach 1.2 and comes from a wind tunnel.
- **`water_drops.csv`:** tables I to III of the report. The full-size capsule fell 15 times and a model of 1/12 scale 26 times. We read the inertia of both from the page images, because the text recognition had 140 where the page says 540.
- **`sonic_boom.csv`:** heights, speeds, rises and durations are printed. The path angles are estimates from the heights and times of neighboring ships. They matter only for the last ship of each flight, where the path bends down fast: 10° more there makes the computed boom 25 to 32% stronger, and 10° less makes it 7 to 12% weaker. For the Okinawa the report prints both 617 m/s and Mach 1.7, which don't belong together, since 617 m/s is Mach 2.07 at that height. We use the Mach number. The other one would make that computed boom a fifth stronger.
- **`cabin_noise.csv`:** read to about 1 dB.

## Sources

1. NOAA National Centers for Environmental Information, [Integrated Global Radiosonde Archive, version 2](https://www.ncei.noaa.gov/products/weather-balloon/integrated-global-radiosonde-archive). Data at https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/. Read December 2026.
2. NOAA, [Global Historical Climatology Network, monthly, version 4](https://www.ncei.noaa.gov/pub/data/ghcn/v4/), quality-controlled and adjusted means. Read December 2026.
3. NOAA, [U.S. Climate Reference Network, hourly data](https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/). Read December 2026.
4. J. R. McGehee, M. E. Hathaway, V. L. Vaughan Jr., [Water-Landing Characteristics of a Reentry Capsule](https://ntrs.nasa.gov/citations/19980228040), NASA MEMO 5-23-59L, 1959.
5. W. E. Stoney Jr., [Collection of Zero-Lift Drag Data on Bodies of Revolution from Free-Flight Investigations](https://ntrs.nasa.gov/citations/19630004995), NASA TR R-100, 1961. Figure 12 and its neighbors.
6. D. A. Hilton, H. R. Henderson, R. McKinney, [Sonic-Boom Ground-Pressure Measurements From Apollo 15](https://ntrs.nasa.gov/citations/19720023246), NASA TN D-6950, 1972.
7. H. R. Henderson, D. A. Hilton, [Sonic-Boom Ground Pressure Measurements From the Launch and Reentry of Apollo 16](https://ntrs.nasa.gov/citations/19740023384), NASA TN D-7606, 1974. Table VII.
8. D. A. Hilton, W. H. Mayes, H. H. Hubbard, [Noise Considerations for Manned Reentry Vehicles](https://ntrs.nasa.gov/citations/19980227963), NASA TN D-450, 1960. Figure 4.

All of them are public archives of NOAA and reports of NASA. The files here hold statistics and readings made from them, not copies.
