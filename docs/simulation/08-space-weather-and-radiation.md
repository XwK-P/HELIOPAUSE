# 08 Space weather and radiation

The Sun decides when it is safe to leave a shelter, how long a parked satellite stays up, and where the Solar System ends. This document defines the Sun's activity, the solar wind, planetary magnetic fields, radiation from every source, shielding, the dose delivered to crew and electronics, and the outer boundary that gives the game its name.

The design rests on five decisions.

| Decision | Reason |
|---|---|
| One solar eruption drives everything that follows from it | An eruption has a place on the Sun, a speed, a direction and a spectrum. The particle storm, the shock, the magnetic storm at Earth, the extra satellite drag and the radio blackout all come from that one event, at every planet, in the right order. |
| The 11-year solar cycle follows the historical record, and individual storms never do | Players can plan around solar maximum as the real agencies did, but nobody can look up the date of a storm. |
| Radiation dose is computed from sources and shielding, never assigned per zone | Moving water around a shelter or turning a full tank toward the Sun then works as it does in reality. The heavy particle-transport calculations are done offline, and in play the work is table lookup. |
| Measured doses set the scale | Spacecraft disagree by about ±40% on cosmic-ray dose in similar places. We state that spread and aim for its middle. |
| The heliopause is a moving surface, and the game never announces it | The player finds it in their own instruments, at a different distance in every campaign. |

## 1. What it covers and what the player notices

Owned here: solar activity indices, flares, coronal mass ejections, solar wind, magnetic fields, trapped belts, cosmic rays, shielding, and dose and dose rate at each crew member and electronics group. Neighbors: [document 02](02-propulsion.md) supplies the power of nuclear engines, [03](03-structures-and-mass.md) the shield map around each dose point, [document 04](04-aerodynamics-atmospheres-entry.md) turns the indices into atmospheric density, [05](05-attitude-guidance-navigation-communication.md) owns radio links and sensor errors, [06](06-thermal-and-power.md) owns solar arrays, [07](07-life-support-and-crew.md) owns crew limits and the body's response, [10](10-failures-and-reliability.md) decides whether a part fails, [14](14-world-knowledge.md) holds what the agency believes about belts and the heliosphere, and [15](15-prediction-and-explanation.md) keeps the event log.

| The player notices | Because of |
|---|---|
| Low satellites decay faster near solar maximum and after storms | F10.7 and ap sent to 04 (SWX-M1, M6) |
| A lunar excursion must turn back within an hour or so of a warning | Particle events (M5) and forecasts (M15) |
| A water-lined shelter works against a solar storm and barely helps against cosmic rays | M9, M11 |
| Memory errors cluster over the South Atlantic | M8, M13 |
| An Io tour kills electronics in a few orbits, and Callisto is nearly safe | M10 |
| Buried habitats beat thick metal ones | M12 |
| Far out, the solar wind vanishes, cosmic rays jump and a new radio tone appears | M14 |

## 2. Fidelity decisions

| Effect | Level | Evidence | Error it leaves |
|---|---|---|---|
| Solar cycle and daily indices | F1 | Recorded sunspot number, then a Tuned generator | Yearly F10.7 from sunspots: 4.7% rms with the shipped coefficients, 5.0% on 1951–1957, which no fit used, and 6.9% when fitted on 1958–1990 and tested on later years |
| Flares, ejections, particle events | F1, generated from the campaign seed | Tuned to NOAA event counts | Counts per cycle within 40%; one event can't be compared with a real one |
| Ejection travel | F1, closed form | Established | About half a day in arrival time; extreme events come out too slow |
| Solar wind and field | F1, analytic with streams | Established plus Tuned | Hourly values are plausible, not predictive |
| Geomagnetic indices | F2, driven by the wind | Established formulas, Tuned drivers | Severe-storm days 37% too many |
| Earth's belts | F1 table from AP8/AE8 | Established | Factor 2 in the source models. The compact form adds up to 50% in low orbit, and a factor of 2 for thin shields under a quiet Sun. |
| Cosmic rays | F1 table | Measured scale | ±30% in dose equivalent, up to 42% in absorbed dose (SWX-V15) |
| Cutoff rigidity from one dipole | F1 | Established | Up to 25% at five stations (SWX-V8) |
| Solar-proton shielding | F1 table from F3 transport | Established | 6% against SHIELDOSE-2 |
| Jupiter's belts | F1 table | Tuned to Europa Clipper design points | Factor 2 |
| Saturn, Uranus and Neptune belts | F1 | Tuned placeholder | Factor 5 or worse |
| Heliosphere shape and breathing | F1 | Tuned to Voyager and one 2026 model | 3% at the Voyager crossings. The tail is **Speculative**: 310 au, between 170 and 516 |
| Radio flicker near the Sun | F1 | Tuned | Factor 2 (unconfirmed) |
| Magnetic radiation shield | F0 | **Speculative** | Unknown |

We leave out ring-current and substorm detail, neutron dose to aircraft, the ionosphere other than flare absorption, the east–west asymmetry of trapped protons, the short burst of slow protons at a shock's arrival, and single ejections beyond 10 au, where they have merged. None of these changes a player's decision.

## 3. Models

### Conventions

**Dose words.** *Absorbed dose* $D$ is energy per mass, in gray (Gy). *Dose equivalent* $H$ is $D$ weighted by the quality factor $Q$, in sieverts (Sv), and describes long-term risk. $Q(L)$ is that of ICRP Publication 60 (unconfirmed): 1 below 10 keV/µm, $0.32L-2.2$ from 10 to 100, and $300/\sqrt{L}$ above, with $L$ the energy lost per length in water. *Effective dose* is $H$ averaged over the body. Electronics use $D$ in silicon, where 1 krad = 10 Gy.

**Areal density** $x$ is shield thickness times density in g/cm² (1 g/cm² = 10 kg/m²). *Rigidity* $R$ is momentum per charge in volts. It decides how a magnetic field bends a particle. For a proton of kinetic energy $T$ in MeV, $R=\sqrt{T(T+1876.5)}$ MV.

**Solar coordinates.** The Sun's axis is tilted 7.25° to the ecliptic, with its ascending node at ecliptic longitude 75.77°, and it turns once in 25.38 days (unconfirmed). Heliographic latitude and longitude use that axis. Longitude is measured in inertial space, positive eastward.

**Chance.** Everything random in this document is environment in the sense of the foundations: it is fixed by the campaign seed as a function of place and time, and nothing is drawn during a flight. Events are generated in blocks of one solar rotation as seen from Earth (27.2753 days). Block $k$ uses keys (campaign seed, "SWX", process, $k$, index), so any object can generate any block in any order. A rehearsal copy has another seed and therefore other storms. Correlated noise $y_\tau$ with time constant $\tau$ is a moving average over keyed standard normal draws $e$, one per interval $\delta$:

$$y_\tau(i)=\sqrt{1-a^2}\sum_{j=0}^{5\tau/\delta}a^{j}\,e(i-j),\qquad a=e^{-\delta/\tau}$$

$i$ counts intervals from J2000, and a value holds for its whole interval. $\delta$ is one hour when $\tau$ is under two days and one day otherwise. This needs no stored state. $N(0,1)$ below means a standard normal draw from such a key.

Rare effects on hardware (upsets, latch-up, discharges) are never drawn per step. This document supplies a rate, and document 10 adds it up as an exposure against a hidden limit (FLR-M1 there), which gives the same answer at any warp.

### SWX-M1 Solar cycle and indices

F1. The smoothed sunspot number $S$ (version 2 scale) follows the real Sun from the campaign's start on 1 January 1951 until the record ends. The sunspot series itself goes back to 1749 but may be used only for non-commercial purposes [32]. The game therefore ships the daily F10.7 record, which began in February 1947 and is free to use with credit [33], and takes $S=\max(0,\,(F_{13}-62.5)/0.66)$ from its 13-month running mean $F_{13}$. By yearly means, this differs from the recorded sunspot number by 9.8 rms, and by 40 in the worst year, 2024. Tests may use the sunspot series.

After the record ends, $S$ is generated with Hathaway's cycle curve [13], $m$ months after a cycle starts:

$$S(m)=\frac{a\,m^3}{e^{(m/b)^2}-0.71},\qquad b=27.12+\frac{27.50}{(1000a)^{1/4}},\qquad a=\frac{A}{0.5038\,b^3}$$

$A$ is the peak. Solve for $a$ and $b$ with 12 fixed-point passes from $b=50$. $A$ is normal with mean 179 and spread 57, cut to 80–300 (constants of the curve and of $A$ unconfirmed). Starts are $10.9\pm1.2$ years apart [13]. Overlapping cycles add. A peak of 180 comes 4.3 years after the start and a peak of 110 after 4.7 years. The cycle in progress when the record ends keeps its recorded start, and its $A$ is fitted to its recorded months, or drawn if there are fewer than 24. An option chosen when a campaign is created generates the whole Sun from the seed. The first cycle then starts at a keyed time in the 10.9 years before the campaign (Tuned).

Two noise terms are added. Monthly activity is $S_m=S(1+0.13\,y_{40\,d})$. The 27-day rotation of active regions is $z(t)$. It is the real part of the same sum with complex draws (two independent normals), $a=e^{-1/25+2\pi i/27.2753}$ and $|a|$ in the square root, evaluated daily. Then

$$F_{81}=62.5+0.66\,S_m,\qquad F_{10.7}=F_{81}+0.26\,(F_{81}-62.5)\,z$$

in solar flux units (10⁻²² W m⁻² Hz⁻¹), adjusted to 1 au, with a floor of 64. The coefficients were fitted to the daily record [10]. A planet at longitude $\Delta\varphi$ ahead of Earth sees the same active regions later, so multiply the complex sum by $e^{-i\Delta\varphi}$ before taking the real part.

**Storms always come from the seed.** Daily indices and individual flares, ejections and particle events are generated from the campaign seed, at rates that follow $S$, so nobody can look up a storm. A table of recorded daily values and dated historic events may replace the generator in tests only: the cases of [section 8](#8-validation) and the reconstructed flights of [document 13](13-validation-plan.md). No campaign, and no other flight offered to a player, ever reads it.

**Tests set in 1951 to 1957** take daily F10.7, Kp and Ap from the file of [33], and later ones from [10]. F10.7 was not measured on 351 days of those seven years, never more than four in a row. Fill them with a straight line between the neighboring days. Kp and Ap have no gaps. A test includes a dated flare, ejection or particle event only if its case lists the event with a source.

### SWX-M2 Flares

F1. Tuned to two NOAA counts [6]. The number per cycle with peak X-ray flux of at least $F$ (W/m²) is

$$N(\ge F)=2000\left(\frac{F}{10^{-5}}\right)^{-1.02}e^{-(F-10^{-5})/10^{-3}}$$

M1 is 10⁻⁵ and X1 is 10⁻⁴. The rate of M1 and larger is $0.0063\,S$ per day, or 1.1 per day at $S=180$. Flares come from active regions. Regions appear as a Poisson process at one quarter of the flare rate, each yields a geometric number of flares (mean 4) over 14 days, and each has a fixed solar latitude $\pm(28-20\,m/132\pm6)$ degrees and a rotating longitude. X-rays rise in 10 minutes and decay with time constant $10(F/10^{-5})^{0.3}$ minutes (Tuned).

ENV carries the X-ray flux of the flare in progress at the vehicle: the 1 au value times $r^{-2}$, and zero where the region is behind the Sun's edge as seen from there. On the sunlit side of Earth, signals below $f=10\log_{10}F+65$ MHz are absorbed [23] (unconfirmed), which is 15, 25 and 35 MHz for M1, X1 and X10. Document 05 applies this.

### SWX-M3 Coronal mass ejections

F1. Established drag model, Tuned population. Ejections occur at $0.5+0.022\,S$ per day. Launch speed is log-normal with median 400 km/s and log-spread 0.55, capped at 3,500 km/s, which gives a mean of 466 km/s. Latitude is $\pm(18\pm8)$ degrees and longitude is uniform. Angular half-width is $0.75\,\mathrm{clip}(22+0.022(v_0-400),12,60)\,e^{0.25N(0,1)}$ degrees. In each block, flares that pass a draw with probability $\min(1,\,0.5+0.35\log_{10}(F/10^{-5}))$ are paired in rank order with the fastest ejections, which take the flare's position. The rank uses $\ln v_0+0.35\,N(0,1)$.

Travel follows the drag-based model [14]. With $w$ the wind speed (km/s), $\gamma$ the drag parameter (km⁻¹), $s=\mathrm{sign}(v_0-w)$ and $r_0=20$ solar radii:

$$r(t)=r_0+wt+\frac{s}{\gamma}\ln\!\left[1+s\gamma(v_0-w)t\right],\qquad v(t)=w+\frac{v_0-w}{1+s\gamma(v_0-w)t}$$

The time from launch to $r_0$ is 19 solar radii over $v_0$. Default $\gamma$ is $0.2\times10^{-7}e^{0.4N(0,1)}$. If another ejection crossed the same direction in the previous 72 hours, use $w=600$ km/s and half that $\gamma$. Arrival time takes 25 Newton steps, always all 25.

| Launch speed, km/s | Hours to Earth (wind 420 km/s) | Arrival speed, km/s | Days to 1.52 au | Days to 5.2 au |
|---|---|---|---|---|
| 500 | 84.9 | 475 | 5.5 | 19.6 |
| 800 | 62.8 | 567 | 4.3 | 17.8 |
| 1,200 | 50.1 | 634 | 3.6 | 16.8 |
| 1,800 | 40.1 | 709 | 3.1 | 16.1 |
| 2,500 | 33.3 | 781 | 2.7 | 15.6 |

An object is hit if its angle from the ejection axis is below the half-width. It first meets a compressed sheath for 9 to 12 hours. With $\Delta v$ the arrival speed minus the wind speed, the field is multiplied by $\min(1+\Delta v/200,\,3.5)$ and density by $\min(1+\Delta v/120,\,4)$. Then comes the ejected cloud for $24e^{0.3N(0,1)}$ hours (10 to 50), with field $(6.4+0.011\max(v-400,0))\,e^{0.3N(0,1)}(0.4+0.6c)$ nT, where $c$ is one minus the squared ratio of that angle to the half-width. Its north–south part is $\sin(\pi q+\psi)\sin i$ times this, with $q$ the fraction of the cloud passed, $\psi$ a random phase and $i$ a random tilt from 20° to 90°. Speed falls 12% through the cloud. Away from 1 au the cloud field scales as $r^{-1.6}$ and its duration as $r^{0.8}$ (unconfirmed). Valid from 20 solar radii to 10 au. Beyond that, ejections only raise the noise in M4.

### SWX-M4 Solar wind and its magnetic field

F1. The slow wind is 342 km/s. Long-lived fast streams each recur every rotation for a geometric number of rotations (mean 4), with new ones at $1.83\,(0.55+0.75g)$ per rotation. Here $g=e^{-((p-0.68)/0.17)^2}$ peaks in the declining phase and $p$ is the fraction of the cycle elapsed. A stream has a peak $a_s=218\,e^{0.35N(0,1)-0.06}(0.75+0.45g)$ km/s, a width $w_s$ of 48 to 120 hours and a start phase, both uniform. At $q$ hours after its start it adds

$$\Delta V=\frac{a_s\,e^{-\max(q-w_s/2,\,0)/(w_s/2)}}{1+e^{-q/5}},\qquad C=\frac{a_s}{250}\,e^{-((q+2)/9)^2}$$

$C$ is the compression ridge on its leading edge. Take the largest $\Delta V$ where streams overlap and the sum of $C$. The pattern above is Earth's. An observer at distance $r$ (au) and heliographic longitude $\varphi$ reads it at time $t-(\varphi-\varphi_{Earth})/\Omega-(r-1\,\mathrm{au})/430\,\mathrm{km/s}$. At solar minimum add 400 km/s above 35° heliographic latitude, fading to zero at 15° and as $S$ rises to 120 (Tuned).

Mean dynamic pressure at 1 au is almost independent of latitude and stream speed, so it is the driver, with the smooth $S$ of M1 taken 1.5 years earlier:

$$P_1(t)=1.3+0.009\,S(t-1.5\,\mathrm{yr})\ \mathrm{nPa},\qquad n=\frac{P_1}{1.16\,m_pV^2}\,r^{-2}\,(1+1.45C)\,e^{0.35y_{30h}-0.06}$$

$n$ is proton density, $m_p$ proton mass, $V$ wind speed and $r$ distance in au. The factor 1.16 is helium. $P_1$ was Tuned against yearly averages that were not rechecked (unconfirmed) and gives 3.1 nPa for 1991 and 1.4 nPa for 2009. At 2.0 nPa and 430 km/s, $n$ is 5.6 cm⁻³ at 1 au.

Close to the Sun, multiply $V$ by $\sqrt{1-e^{-(r-4.5)/15.2}}$ with $r$ in solar radii (unconfirmed), and divide $n$ by the same factor. Valid above 10 solar radii, and held at the 10-radius value below. Far out, picked-up interstellar gas slows the wind by the factor $1-0.16\min(r/80\,\mathrm{au},\,1.2)$, and $n$ is divided by it. Temperature is $10^5(V/400)^2r^{-0.7}$ K with a floor of 12,000 K (Tuned).

The field is Parker's spiral. With $\Omega=2.865\times10^{-6}$ rad/s, heliographic latitude $\lambda$ and $R_\odot$ the solar radius:

$$B_r=\frac{B_1}{r^2},\qquad B_\phi=B_r\,\frac{\Omega\,(r-10R_\odot)\cos\lambda}{V},\qquad B_1=\frac{3.8+0.012S}{1.38}(1+1.1C)\,e^{0.28y_{20h}}\ \mathrm{nT}$$

The spiral angle is 45.6° at 1 au, 57.7° at Mars and 79.7° at Jupiter for 400 km/s. The north–south component is $0.78\,y_{7h}$ times the total, clipped to ±1. The sign of $B_1$ flips across the current sheet, a plane tilted by $5°+65°S/A$ that rotates with the Sun.

**Radio passing near the Sun.** A signal whose straight path passes the Sun's center at $q$ solar radii flickers in strength. The scintillation index $m$, the rms change of received power over its mean, is

$$m=\min\left[1,\ \left(\frac{f}{8.4\ \mathrm{GHz}}\right)^{-1.4}\left(\frac{q}{3.7}\right)^{-1.55}\left(0.6+0.4\,\frac{S}{90}\right)\right]$$

for carrier frequency $f$ (Tuned to deep-space tracking experience that was not rechecked, unconfirmed). At $S=90$ and 8.4 GHz it is 0.89, 0.30, 0.16 and 0.07 at 4, 8, 12 and 20 radii. At 2.3 GHz it stays near 1 out to 12 radii, and at 32 GHz it is 0.14 at 4 radii. Use $m=1$ below 2 radii. ENV answers for the path and frequency that document 05 asks about, and 05 turns $m$ into link loss.

### SWX-M5 Solar particle events

F1. Tuned to NOAA counts. An ejection of speed $v_0$ makes an event with probability $1/(1+e^{-(v_0-1500)/150})$. An observer is best connected to the longitude where its spiral field line meets the Sun, $\Omega r/V$ west of the point below it (about 57° at Earth). With $\Delta$ the angle in degrees between that longitude and the source, the peak intensity near 18 MeV, in protons/(MeV s cm² sr), follows Richardson and others [15] (coefficients unconfirmed):

$$j_{18}=0.013\,e^{0.0036\,v_0}\,e^{-\Delta^2/(2\cdot43^2)}\times10^{N(0,1)}$$

The spectrum is exponential in rigidity: intensity above $R$ is proportional to $e^{-R/R_0}$. The hardness $R_0$ is log-normal with median 80 MV and log-spread 0.35, limited to 35–250 MV. Intensity above 10 MeV in pfu, protons/(cm² s sr), is

$$F_{10}=\frac{j_{18}R_0}{5.178}\,e^{(184.7-137.4)/R_0}$$

A 2,000 km/s ejection at perfect connection gives 486 pfu, and 54 pfu at 90° away. The random factor and $R_0$ belong to the event and $\Delta$ belongs to the observer, so two ships see the same storm differently.

**Timing.** The first protons of energy $T$ arrive after $15+1.2\,\ell/(\beta c)/60+180(\Delta/60)^2$ minutes. $\ell$ is the spiral length (1.17 au to Earth), $\beta c$ the proton speed, and the last term is Tuned. At good connection that is 42 minutes after launch for 100 MeV and 95 minutes for 10 MeV. Intensity then follows

$$h(t)=(1-e^{-(t/t_r)^2})\,e^{-t/t_d},\qquad t_r=3\,r\,[1+(\Delta/60)^2]\ \mathrm{h},\qquad t_d=10\,r\ \mathrm{h}$$

divided by its peak value $h_p$, with $r$ in au and $t$ counted from the first 30 MeV protons for dose or 10 MeV protons for displays. The peak time comes from 12 passes of $t=t_r\sqrt{\ln(1+2t\,t_d/t_r^2)}$, starting at $t_r$. It is 4.7 hours at perfect connection and 7.8 hours at 60° away. The integral of $h$ is closed, with $\kappa=t_r/2t_d$:

$$\int_0^{t}h\,dt'=t_d(1-e^{-t/t_d})-\frac{\sqrt\pi}{2}\,t_r\,e^{\kappa^2}\left[\mathrm{erf}\!\left(\frac{t}{t_r}+\kappa\right)-\mathrm{erf}(\kappa)\right]$$

Its value for the whole event divided by $h_p$ is the effective duration $t_{eff}$, 13.5 hours at perfect connection.

**Fluence** above 30 MeV at 1 au is $F=4\pi j_{18}\frac{R_0}{5.178}e^{(184.7-239.2)/R_0}\,t_{eff}$ protons/cm², with $t_{eff}$ in seconds and taken at $r=1$. Large events saturate, so multiply both intensity and fluence by $1/(1+F/8\times10^9)$ (Tuned). Away from 1 au, peak intensity scales as $r^{-3}$ (unconfirmed). Because $t_r$ and $t_d$ grow with $r$, fluence scales as $r^{-2}$. Used from 0.3 to 10 au.

### SWX-M6 Geomagnetic activity

F2 at one-hour steps. Drives document 04's density, belt changes and charging. With $V$ in km/s, transverse field $B_T=\sqrt{B_y^2+B_z^2}$ in nT and $n$ in cm⁻³, the solar-wind coupling $f$ and its Kp fit are those of Newell and others (no source opened, unconfirmed):

$$f=V^{4/3}B_T^{2/3}\left(\frac{1-B_z/B_T}{2}\right)^{4/3},\qquad f'=\frac{f}{1+f/88{,}000}$$

$$K=0.05+2.244\times10^{-4}f'+2.844\times10^{-6}\sqrt n\,V^2$$

$K$ is averaged over 3 hours. Above 5 it becomes $5+4(1-e^{-(K-5)/5.4})$. Add $0.5N(0,1)$, clip to 0–9 and round to thirds to get Kp. The standard table converts Kp to ap: 0, 2, 3, 4, 5, 6, 7, 9, 12, 15, 18, 22, 27, 32, 39, 48, 56, 67, 80, 94, 111, 132, 154, 179, 207, 236, 300, 400. Ap is the daily mean of eight ap values. $B_y$ is $0.8|\sin(\phi+\pi/4)|$ times the non-$B_z$ field, with $\phi$ the rotation phase. The saturations are Tuned.

Ring-current strength uses the O'Brien–McPherron equation [16] (coefficients unconfirmed), with $E=V\max(-B_z,0)\times10^{-3}$ mV/m and $\tau$ in hours:

$$\frac{dD^*}{dt}=-4.4\max(E-0.49,0)-\frac{D^*}{\tau},\qquad \tau=2.40\,e^{9.74/(4.69+E)},\qquad Dst=D^*+7.26\sqrt{P}-11$$

Solve it exactly over each hour. Twelve hours at 700 km/s and −30 nT give −290 nT.

Document 04 reads, at Earth only, the daily F10.7, its 81-day mean and the Kp of the 3-hour interval that ended 6 hours earlier. The record of the February 2022 satellite loss (3-hour ap up to 56, F10.7 near 127 [10]) is the input of SWX-V23, whose density response is 04's test.

### SWX-M7 Planetary magnetic fields

F1. Earth uses the IGRF-14 field [12] to degree and order 8 in the standard Schmidt form, at the campaign date. Interpolate each coefficient linearly between the published sets, which come every five years, and hold the last value after 2030. The dipole weakened by only 3.6% between 1970 and 2025. Magnetic coordinates use the eccentric dipole. From the degree 1 and 2 coefficients:

$$\begin{aligned}L_0&=2g_1^0g_2^0+\sqrt3(g_1^1g_2^1+h_1^1h_2^1)\\L_1&=-g_1^1g_2^0+\sqrt3(g_1^0g_2^1+g_1^1g_2^2+h_1^1h_2^2)\\L_2&=-h_1^1g_2^0+\sqrt3(g_1^0h_2^1-h_1^1g_2^2+g_1^1h_2^2)\\E&=(L_0g_1^0+L_1g_1^1+L_2h_1^1)/4B_0^2,\qquad B_0^2=(g_1^0)^2+(g_1^1)^2+(h_1^1)^2\end{aligned}$$

The center in units of 6,371.2 km is $(L_1-g_1^1E,\;L_2-h_1^1E,\;L_0-g_1^0E)/3B_0^2$ and the north axis is $-(g_1^1,h_1^1,g_1^0)/B_0$. With $\rho$ the distance from that center and $\lambda_m$ the latitude from that axis, the shell parameter is $L=\rho/\cos^2\lambda_m$. In 2025 the center lies 605 km from Earth's, toward 23° N, 135° E. The belts therefore dip lowest over the South Atlantic without any special case.

| Body | Equatorial field, µT | Tilt | Offset in radii |
|---|---|---|---|
| Mercury | 0.195 | 0° | 0.20 north |
| Jupiter | 417 | 10.3° | 0 used |
| Saturn | 21 | 0° | 0.04 north |
| Uranus | 23 | 59° | 0.33 |
| Neptune | 14 | 47° | 0.55 |

All unconfirmed. These planets use a dipole of strength $B_{eq}\sqrt{1+3\sin^2\lambda_m}\,(R/\rho)^3$, fixed to the rotating planet. Jupiter's north magnetic axis leans toward 200° west (System III, unconfirmed). The longitudes of the other tilts are free. Venus, Mars, the Moon and Titan have no global field.

Earth's boundary toward the Sun lies at $[10.22+1.29\tanh(0.184(B_z+8.14))]\,P^{-1/6.6}$ Earth radii [18] (coefficients unconfirmed). That is 10.3 in quiet wind and 5.7 for −20 nT and 20 nPa, when geostationary satellites are left outside. At angle $\theta$ from the Sun direction multiply by $(2/(1+\cos\theta))^{(0.58-0.007B_z)(1+0.024\ln P)}$, with $P$ in nPa. Beyond the boundary, ENV reports the solar-wind field.

### SWX-M8 Earth's trapped belts

F1 from an F3 table. NASA's AP8 and AE8 fluxes were run offline through the SHIELDOSE-2 electron and proton kernels [11]. The table gives tissue dose at the center of an aluminum sphere in Gy/day. For silicon, multiply protons by 0.76 and electrons by 0.78, except the electron columns at 5 and 10 g/cm², which are X-rays and need 2 (within 40%).

| Data | Terms as we read them | Plan |
|---|---|---|
| AP8 and AE8 flux models, NASA | Works of the United States government, distributed with an open library [11] (terms unconfirmed) | Ship dose tables derived from them |
| SHIELDOSE-2, NIST | The same (unconfirmed) | Offline only. Ship its results |
| IGRF-14 coefficients | Published for open use (unconfirmed) | Ship |
| AE9/AP9 (IRENE), U.S. Air Force | The Windows release is approved for public release with unlimited distribution. The source must be requested and may not be redistributed [31] | Do not ship. It may check our tables offline if legal review allows derived numbers |

If legal review rejects the first row, the fallback is the compact form below with its coefficients refitted to dose-against-depth curves printed in open literature, which would be good to a factor of 2 to 3.

$$\dot D(L,b,x)=\dot D_0(L,x)\;b^{-m}\left(\frac{b_c-b}{b_c-1}\right)^{\!n},\qquad b=\frac{B\,L^3}{31{,}170\ \mathrm{nT}}$$

$b$ is local field strength over its value at the shell's equator, at least 1. Dose is zero for $b\ge b_c$ and for $L$ outside the rows. Interpolate $\ln\dot D_0$ and $\ln b_c$ linearly in $L$, and $\ln\dot D_0$ linearly in $\ln x$. Below 0.2 g/cm² hold the 0.2 value. Above 10 g/cm² continue the slope between 5 and 10. Use the 1970 field here because the source models were built on it, and shift longitude by the drift since then (0.3° west per year, unconfirmed).

**Protons, active Sun.**

| $L$ | $b_c$ | $m$ | $n$ | 0.2 g/cm² | 0.5 | 1 | 2 | 5 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| 1.15 | 1.05 | 0 | 1.75 | 0.00939 | 0.00807 | 0.00725 | 0.00519 | 0.00286 | 0.00142 |
| 1.2 | 1.20 | 3.99 | 1.60 | 0.468 | 0.397 | 0.334 | 0.269 | 0.204 | 0.151 |
| 1.3 | 1.58 | 0 | 2.19 | 9.96 | 4.80 | 3.23 | 2.27 | 1.50 | 0.952 |
| 1.4 | 2.05 | 0 | 2.05 | 39.2 | 15.3 | 8.06 | 4.97 | 2.87 | 1.76 |
| 1.5 | 2.61 | 0.38 | 1.65 | 133 | 35.1 | 12.5 | 5.84 | 2.76 | 1.69 |
| 1.7 | 4.03 | 0.65 | 1.59 | 287 | 40.0 | 9.71 | 3.43 | 1.21 | 0.574 |
| 2.0 | 6.70 | 0.67 | 1.36 | 201 | 20.9 | 3.86 | 0.952 | 0.196 | 0.0665 |
| 2.25 | 9.63 | 1.01 | 0.67 | 95.8 | 9.39 | 1.48 | 0.268 | 0.0348 | 0.00877 |
| 2.5 | 12.81 | 0 | 5.20 | 36.4 | 3.11 | 0.431 | 0.0606 | 0.0054 | 0.00105 |

**Electrons and their X-rays, active Sun.**

| $L$ | $b_c$ | $m$ | $n$ | 0.2 g/cm² | 0.5 | 1 | 2 | 5 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| 1.3 | 1.60 | 1.30 | 2.92 | 28.3 | 2.23 | 0.387 | 0.00762 | 0.00322 | 0.00184 |
| 1.4 | 2.09 | 0 | 2.42 | 99.6 | 14.1 | 2.67 | 0.0238 | 0.00982 | 0.00594 |
| 1.5 | 2.65 | 1.56 | 1.53 | 157 | 21.1 | 4.77 | 0.0372 | 0.0159 | 0.00959 |
| 1.7 | 4.12 | 1.61 | 1.59 | 216 | 11.0 | 1.65 | 0.0411 | 0.0208 | 0.0118 |
| 2.0 | 7.17 | 1.83 | 1.29 | 160 | 1.61 | 0.125 | 0.0282 | 0.0152 | 0.00824 |
| 2.5 | 16.29 | 1.40 | 3.14 | 84.3 | 2.77 | 0.277 | 0.0121 | 0.00638 | 0.00353 |
| 3.0 | 42.07 | 1.06 | 1.60 | 95.3 | 28.5 | 5.78 | 0.239 | 0.00889 | 0.00615 |
| 3.5 | 67.13 | 0.62 | 1.20 | 192 | 57.5 | 14.0 | 0.601 | 0.0186 | 0.0130 |
| 4.0 | 100.5 | 0.59 | 1.13 | 291 | 86.9 | 18.4 | 0.437 | 0.0260 | 0.0181 |
| 4.5 | 143.9 | 0.59 | 1.11 | 364 | 92.7 | 13.4 | 0.297 | 0.0266 | 0.0182 |
| 5.0 | 197.7 | 0.59 | 1.10 | 322 | 65.3 | 8.09 | 0.150 | 0.0207 | 0.0139 |
| 5.5 | 264.3 | 0.59 | 1.09 | 236 | 40.4 | 4.58 | 0.0908 | 0.0142 | 0.00938 |
| 6.0 | 343.9 | 0.58 | 1.10 | 157 | 22.5 | 2.36 | 0.0486 | 0.00911 | 0.00591 |
| 6.6 | 461.9 | 0.59 | 1.09 | 90.7 | 10.5 | 0.921 | 0.0226 | 0.00501 | 0.00318 |
| 7.5 | 676.2 | 0.59 | 1.20 | 23.5 | 2.01 | 0.115 | 0.00568 | 0.00148 | 0.000884 |
| 9.0 | 900 | 0.75 | 0.62 | 0.403 | 0.0133 | 0.00106 | 0.00024 | 0.000079 | 0.000038 |

**Protons, quiet Sun.** Above $L=1.5$ use the active-Sun rows.

| $L$ | $b_c$ | $m$ | $n$ | 0.2 g/cm² | 0.5 | 1 | 2 | 5 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| 1.15 | 1.07 | 47.2 | 0 | 0.118 | 0.0737 | 0.0472 | 0.0266 | 0.0113 | 0.00496 |
| 1.2 | 1.24 | 0 | 2.03 | 0.566 | 0.509 | 0.460 | 0.394 | 0.313 | 0.237 |
| 1.3 | 1.65 | 0 | 2.18 | 10.5 | 4.98 | 3.39 | 2.38 | 1.58 | 1.02 |
| 1.4 | 2.14 | 0 | 2.26 | 40.1 | 15.4 | 8.15 | 5.15 | 3.01 | 1.85 |
| 1.5 | 2.70 | 0 | 2.09 | 133 | 35.0 | 12.5 | 5.85 | 2.75 | 1.70 |

**Electrons, quiet Sun.** Multiply by 1.0 up to $L=1.7$, then 0.76, 0.27, 0.25, 0.31, 0.47, 0.84 and 1.0 at $L$ = 2, 2.5, 3, 3.5, 4, 4.5 and 5 up. Between quiet and active, mix the two doses with active weight $\mathrm{clip}((S-20)/80,\,0,\,1)$. In a 400 km station orbit the full models give 1.6 times more proton dose behind 10 g/cm² under a quiet Sun, because the thinner upper atmosphere removes fewer protons.

**Storms.** For $L>2.5$, multiply electrons by $e^{X}$. $X$ is the mean of $(V-450)/100$, clipped to ±2.3, over the previous 10 days with weights $e^{-\Delta t/2\,\mathrm{d}}$, minus $e^{-\Delta t/2\,\mathrm{d}}$ for each time in that window that Dst first passed −80 nT (Tuned). It is a function of the wind history and needs no stored state.

**Use.** The compact tables serve above 1 g/cm². Behind less than that in low orbit they read up to ten times too high, because the fall-off differs with energy. The shipped data is therefore the full grid of 24 values of $L$, 12 of $b$, 10 depths, 2 species, 2 solar phases and 2 materials (23,040 numbers), made by the same offline tool. The compact form is for this document, for tests of the full one, and for the fallback above.

### SWX-M9 Galactic cosmic rays

F1. The spectrum outside the heliosphere is that of Vos and Potgieter, slowed by the force-field formula, both as used by Usoskin and others [1]. For a nucleus with charge number $Z$, mass number $A$ and kinetic energy $T$ in GeV per nucleon:

$$J_0(T)=\frac{2700\,T^{1.12}}{\beta^2}\left(\frac{T+0.67}{1.67}\right)^{-3.93},\qquad J(T)=J_0(T+\Phi)\,\frac{T(T+2m)}{(T+\Phi)(T+\Phi+2m)}$$

in particles/(m² s sr GeV/nucleon), with $\Phi=\phi Z/A$ and $m=0.938$ GeV. The modulation potential $\phi$ (MV) ran from 389 in May 2009 to 1,360 in June 1991 [1]. We use $\phi_E=390+3.0\,S$ with $S$ taken 8 months earlier (Tuned), plus $8(v-450)/100$ MV when an ejection of arrival speed $v>450$ km/s passes, decaying over 5 days. Numbers of nuclei relative to 550 protons at the same energy per nucleon are: helium 34, lithium to boron 0.40, carbon to oxygen 2.20, fluorine and neon 0.30, sodium and magnesium 0.22, aluminum and silicon 0.19, phosphorus and sulfur 0.03, chlorine and argon 0.01, potassium and calcium 0.02, scandium to manganese 0.05, iron group 0.12 [22] (unconfirmed).

Integrating this offline with ionization losses gives the unshielded rates in water.

| $\phi$, MV | 0 (interstellar) | 18 | 50 | 100 | 250 | 400 | 550 | 650 | 800 | 1,000 | 1,300 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $D_0$, mGy/day | 2.72 | 2.04 | 1.57 | 1.19 | 0.689 | 0.468 | 0.344 | 0.288 | 0.227 | 0.173 | 0.123 |
| $H_0$, mSv/day | 14.7 | 11.7 | 9.3 | 7.2 | 4.40 | 3.08 | 2.30 | 1.95 | 1.55 | 1.20 | 0.86 |

Interpolate the logarithm linearly in $\phi$ and hold the last column above 1,300 MV. The integral starts at 3 MeV per nucleon, which matters only below 100 MV.

Protons give 37% of the dose at 400 MV but 6% of the dose equivalent. The iron group gives 11% and 33%.

**Behind shielding**, rates at a point in a cabin are

$$\dot D=1.55\,D_0(\phi)\,r_D(x)\,k,\qquad \dot H=1.15\,H_0(\phi)\,r_H(x)\,k$$

$k$ collects the visible part of the sky (0.5 on a surface, $\tfrac12[1+\sqrt{1-(R_p/(R_p+h))^2}]$ at height $h$ over a planet of radius $R_p$, 0.669 at 400 km), the cutoff factor below, and 1.08 to 1.10 for particles scattered up from the ground. The constants 1.55 and 1.15 are the geometric means of measured over calculated values for two flights: the 2011–12 cruise of Curiosity [2] and the Chang'E-4 lander in 2019 [21]. After this calibration the model still reads 27% low in dose equivalent for the first (1.35 against 1.84 mSv/day) and 41% high for the second (1.93 against 1.37, unconfirmed). No single constant fits both.

| $x$, g/cm² | 0 | 5 | 10 | 15 | 20 | 30 | 50 | 100 | 200 | 500 | 1,000 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $r_D$, aluminum, soil, air | 1 | 0.91 | 0.87 | 0.83 | 0.79 | 0.74 | 0.66 | 0.52 | 0.30 | 0.035 | 0.0012 |
| $r_D$, polyethylene, water | 1 | 0.90 | 0.85 | 0.79 | 0.75 | 0.68 | 0.57 | 0.37 | 0.17 | 0.014 | 0.0005 |
| $r_H$, aluminum, soil, air | 1 | 0.81 | 0.70 | 0.62 | 0.55 | 0.54 | 0.54 | 0.49 | 0.29 | 0.030 | 0.0009 |
| $r_H$, polyethylene, water | 1 | 0.75 | 0.61 | 0.51 | 0.45 | 0.44 | 0.42 | 0.32 | 0.14 | 0.010 | 0.0003 |

Values to 20 g/cm² are those of a published transport study, which gives them for absorbed dose and for effective dose equivalent [3]. We use them for point values as well. Beyond that they are Tuned to two facts: transport codes find that aluminum stops helping somewhere between 20 and 40 g/cm² and polyethylene flattens after about 20 [9], and Earth's atmosphere of 1,034 g/cm² leaves about 0.38 mSv/year of cosmic rays at sea level (0.3 to 0.4, unconfirmed). Interpolate $\ln r$ linearly in $x$ and continue the last slope beyond 1,000.

**Thick aluminum disappoints.** A hull can only break fast nuclei up, and aluminum adds fragments of its own. Going from 20 to 50 g/cm² of aluminum, 300 kg more per square meter, lowers point dose equivalent at solar minimum only from 727 to 714 mSv/year. Hydrogen-rich material gives 595 and 555. After the first 20 g/cm², only meters of soil help.

**Geomagnetic cutoff.** Particles below $R_c=14.5/L^2$ GV can't arrive vertically [19] (constant unconfirmed). During storms use $R_c=14.5\cos^4(\Lambda+0.9°\,Kp)$ with $\cos^2\Lambda=1/L$ (Tuned). The fraction of cosmic-ray dose left is

| $R_c$, GV | 0 | 0.5 | 1 | 2 | 3 | 4 | 6 | 8 | 11 | 15 |
|---|---|---|---|---|---|---|---|---|---|---|
| Fraction of $D$ | 1 | 0.93 | 0.77 | 0.48 | 0.32 | 0.22 | 0.13 | 0.083 | 0.051 | 0.031 |

For $H$ it is 1 to 2 points higher. For solar protons, a cutoff acts like extra depth. With $T_c=\sqrt{R_c^2+938.3^2}-938.3$ MeV ($R_c$ in MV), use at least $0.0029\,T_c^{1.77}$ g/cm² of aluminum for the total depth in M11, tissue included. This reads up to 55% high against direct integration at cutoffs of 0.5 to 0.7 GV. Below 11 radii Jupiter, Saturn, Uranus and Neptune use $R_c=14.5\,(B/31\,\mu T)(R/6371\,km)/L^2$ GV.

**Below 400 MV**, which means beyond about 10 au, most of the extra particles are slow and stop in the first few g/cm², so the depth factors above overstate what gets through. Multiply $\dot H$ by $1+(c-1)\min(x/10,\,1)$:

| $\phi$, MV | 0 | 18 | 50 | 100 | 200 | 300 | 400 and above |
|---|---|---|---|---|---|---|---|
| $c$ | 0.48 | 0.58 | 0.67 | 0.76 | 0.87 | 0.94 | 1 |

$c$ is the share of dose equivalent carried by nuclei above 150 MeV per nucleon, relative to that share at 400 MV. It is Tuned and stands in for transport tables at low modulation.

### SWX-M10 Jupiter and the other giants

F1. Tuned to the Europa Clipper design curve, which predicts 505, 170 and 65 krad in silicon behind 2.74, 5.14 and 8.23 g/cm² of aluminum for the mission, and 35 krad behind 11 g/cm² [7]. Dose rate behind 2.74 g/cm² at the magnetic equator:

| Distance, Jupiter radii | 1.5 | 3 | 5.9 (Io) | 9.4 (Europa) | 15 (Ganymede) | 26.3 (Callisto) | 45 |
|---|---|---|---|---|---|---|---|
| Gy(Si)/day | 920 | 1,400 | 720 | 180 | 2.7 | 0.0034 | 0.0000056 |

Interpolate log-log and hold the end values. Multiply by a depth factor of 6.0, 1.0, 0.337, 0.129, 0.069 and 0.015 at 0.686, 2.74, 5.14, 8.23, 11 and 20 g/cm², interpolated logarithmically (first and last unconfirmed). Multiply by $[\sqrt{4-3\cos^2\lambda_m}/\cos^6\lambda_m]^{-0.8}$ for magnetic latitude $\lambda_m$, and use $r/\cos^2\lambda_m$ as the distance. The fall from Io to Callisto follows widely repeated surface-dose figures whose origin we could not trace (unconfirmed). Day-to-day variation is log-normal with log-spread 0.7 and $\tau=5$ days. The Clipper team notes changes of more than a factor of ten between Galileo orbits [7].

One pass at 9.3 radii on a 21-day orbit costs 10 krad behind 2.74 g/cm². One Io pass costs 57 krad behind 2.2 g/cm².

For the other giants, use a peak at a given distance, falling by $e$ per radius on both sides: Saturn 5 Gy/day at 3.5 radii and zero inside the main rings (1.2 to 2.27 radii), Uranus 10 at 4.5, Neptune 1 at 7, all behind 2.74 g/cm² with Jupiter's depth factors. **These three are placeholders** and the game labels them "poorly known".

### SWX-M11 Shielding and delivered dose

F1 from F3 tables. Each dose point (a seat, a bunk, the shelter, each electronics box) has a *shield map*: areal density in 48 directions of equal solid angle, split into metal and hydrogen-rich mass. Document 03 traces it from the vehicle geometry when the design, stage or tank contents change. For each source,

$$\dot D=\tfrac1{48}\sum_{i=1}^{48}w_i\,\dot D_{sphere}(x_i)$$

$w_i$ is 1, except that directions blocked by a planet get 0 and belt protons get $w_i\propto\sin^4\alpha_i$ normalized to mean 1, with $\alpha_i$ the angle to the field line (Tuned). Artemis I halved its belt dose rate by turning 90° [4], which this term lets players do. Where the weights already block a planet, leave the sky fraction out of M9's $k$.

**Protons.** For stopping protons, dose at depth $x$ follows from range. With $S$ the mass stopping power (Bethe formula), incident energy $E_0$, residual energy $E$ and fluence per energy $f$:

$$D(x)=1.602\times10^{-10}\,e^{-x/106}\int f(E_0)\,\frac{S_{Al}(E_0)}{S_{Al}(E)}\,S_{tissue}(E)\,dE\ \ \mathrm{Gy}$$

$S$ is in MeV cm²/g, $f$ in cm⁻² MeV⁻¹, and the exponential is nuclear loss. The game uses the resulting table, in Gy per 10⁹ protons/cm² above 30 MeV:

| $R_0$, MV | 0.3 g/cm² | 1 | 2 | 5 | 10 | 20 | 40 |
|---|---|---|---|---|---|---|---|
| 50 (soft) | 33.8 | 6.42 | 1.92 | 0.268 | 0.0408 | 0.0038 | 0.0002 |
| 80 (typical) | 15.1 | 4.71 | 2.06 | 0.542 | 0.153 | 0.0317 | 0.0041 |
| 120 | 8.80 | 3.66 | 1.98 | 0.744 | 0.298 | 0.0956 | 0.0218 |
| 200 (hard) | 5.08 | 2.67 | 1.72 | 0.868 | 0.462 | 0.212 | 0.0767 |

Interpolate the logarithm of dose linearly in $\ln x$ and in $R_0$, extending the end slopes. Stopping power decides here, so 10 g/cm² of polyethylene or water equals 12.7 of aluminum. Storm protons have a mean quality factor near 1.1 behind shielding and belt protons 1.5 (unconfirmed).

**The body shields itself.** Add tissue to $x$: 0.01 g/cm² for skin, 0.3 for eyes, 5 for blood-forming organs, 7 for effective dose from protons and electrons. Count 1 g/cm² of tissue as 1.3 of aluminum. Skin and eyes see half the sky. For cosmic rays, effective dose is 0.51 of the point value ($r_H$ of 15 g/cm² of water). Crew thus receive about 235 mSv/year behind 20 g/cm² of aluminum at average solar activity.

**August 1972** is the standard worst case, with $7.9\times10^9e^{(30-E)/26.5}$ protons/cm² above $E$ MeV (King's fit, unconfirmed).

| Location | Skin, Gy | Blood-forming organs, Gy |
|---|---|---|
| Suit, 0.5 g/cm² | 25 | 2.8 |
| Lunar module, 1 g/cm² | 16 | 2.4 |
| Command module, 7.5 g/cm² | 1.2 | 0.53 |
| Shelter, 20 g/cm² | 0.08 | 0.055 |
| Shelter, 30 g/cm² | 0.016 | 0.012 |

These are for open space. A surface halves them. In the generator, 3.3 events per cycle exceed the 30-day planning limit that document 07 sets (250 mGy-Eq, or 0.17 Gy of protons) for a walker on the Moon, 2.9 behind 5 g/cm² and 0.2 in a 30 g/cm² shelter.

**Reactors and spent nuclear stages.** PRP-M19 in document 02 for engines, and THP-M16 in document 06 for power reactors, supply fission power $P_f$ and decay power $P_d$ in watts (the ten groups of THP-M16), the position and axis of the core, the shield layers and cone, and the share of fission products lost with eroded fuel, which reduces the source by the same share. Half of $P_d$ is gamma rays and a quarter of those escape the core (Tuned). Tissue absorbs 0.0031 m²/kg (unconfirmed), so the dose rate at $r$ meters is $0.0031\times0.125P_d/4\pi r^2$ Gy/s. An 1,100 MW engine after a one-hour burn gives 32 Gy/h at 100 m one hour later, 0.64 after a day and 0.012 after 30 days. While running, use $0.065P_f$ in place of $0.5P_d$ and double the result for neutrons (Tuned). Inside the shadow cone, dose falls tenfold for each 40 g/cm² of tungsten (gammas) and each 10 g/cm² of lithium hydride (fission neutrons, unconfirmed). For the fusion neutrons of document 12, which passes their power, energy and the layers, use 10 g/cm² per factor of ten at 2.5 MeV rising to 15 at 14 MeV (unconfirmed).

**Active magnetic shielding (Speculative).** No such shield has flown, though engineering studies exist [30]. It is modeled as a cutoff rigidity $R_a$ over a covered fraction of the sky, using M9's cutoff table. A cutoff of 1 GV stops almost every solar proton but only 23% of cosmic-ray dose, and 78% needs 4 GV. Coil mass, field and power are ADV-M14 in document 12. A quench removes the protection at once.

**Technology status.** Flown: aluminum hulls, polyethylene and water walls, shelters built from cargo, lithium hydride shadow shields (unconfirmed). Studied: soil-covered habitats. Speculative: magnetic shields.

### SWX-M12 Planet surfaces and buried habitats

F1. Areal density overhead is $x=p/(10g)$ g/cm², with surface pressure $p$ in Pa and gravity $g$ in m/s². Add regolith and structure, then use M9 with $k=0.5\times1.08$ on airless bodies and $0.5\times1.10$ on Mars. On Mars use 1.8 times the vertical column to stand for slanted paths. At 17 g/cm² vertical that is 30.

| Overhead soil, g/cm² (m at 1.6 g/cm³) | Mars, mSv/year | Moon, mSv/year |
|---|---|---|
| 0 | 248 | 452 |
| 100 (0.6) | 193 | 221 |
| 200 (1.3) | 106 | 131 |
| 300 (1.9) | 50 | 62 |
| 500 (3.1) | 11 | 14 |

These are point values at average activity. Beyond 100 g/cm² they rest on the Tuned part of $r_H$ and need offline transport runs. Ice counts as water. Titan's air is 10,800 g/cm² and Venus's 104,000 g/cm² (575 at the 0.5 bar level), so neither surface has a radiation problem. On Jupiter's moons M10 applies with half the sky, and one meter of ice (92 g/cm²) cuts even Io's belt dose below 0.1 mGy/day (Tuned slope).

### SWX-M13 Effects on hardware

F1. This model supplies rates and doses. Document 10 owns the counters (`dose`, `upset`, `latchup`) and the hidden limits.

**Single events.** One ion can flip a bit or trigger a destructive short circuit called latch-up. *Linear energy transfer* (LET) is energy lost per areal density, in MeV cm²/mg. A part has a saturation cross-section $\sigma$ (cm² per bit or per device) and $L_{25}$, the LET at a quarter of $\sigma$. Petersen's figure of merit [20] (constant unconfirmed) gives events per day:

$$\dot N=\left[500\,\frac{\sigma}{L_{25}^2}\,g(\phi)\,k\right]_{\text{cosmic}}+\sigma_p\,\dot F_{30}\times86400$$

$g=1$ at 400 MV and 0.44 at 1,000 MV (log-linear between). $\sigma_p$ is the proton cross-section and $\dot F_{30}$ the omnidirectional proton flux above 30 MeV per cm² per second. From M5 it is $4\pi$ times the intensity. From the belts it is the dose rate behind 5 g/cm² divided by $10^{-9}$ Gy cm². Behind more than 5 g/cm², scale it as M11's proton dose. In a solar event, multiply the cosmic term by $1+0.03F_{10}$ for heavy ions (Tuned). For $L_{25}$ above 26, the limit for iron, divide the cosmic term by 1,000.

| Part grade | $\sigma$ per bit, cm² | $L_{25}$ upset | $\sigma_p$ per bit, cm² | $\sigma$ and $L_{25}$ for latch-up | Total dose rating |
|---|---|---|---|---|---|
| Commercial | 10⁻⁸ | 3 | 10⁻¹⁴ | 10⁻⁴ cm², 15 | 10 krad |
| Tolerant | 10⁻⁸ | 8 | 10⁻¹⁵ | 10⁻⁵ cm², 40 | 50 krad |
| Hardened | 10⁻⁹ | 20 | 10⁻¹⁷ | immune | 300 krad |

All Tuned to typical practice. A commercial gigabyte in deep space at solar minimum sees about 4,800 upsets a day, so upsets are counted and only those with consequences become events. Memory that corrects one error per word of $w$ bits and is rewritten every $T$ has an uncorrectable rate of $N_w(w\lambda)^2T/2$ for $N_w$ words and a rate $\lambda$ per bit: 0.11 per day for that gigabyte in 72-bit words rewritten daily, and 0.0045 rewritten hourly. In memory without correction, one upset in 1,000 changes behavior (Tuned). The consequential rate is what document 10 sums, so the number of events stays small at any warp, and error correction is a design choice with a visible payoff.

**Charging inside.** Fast electrons bury charge in insulators. The handbook threshold is 2×10¹⁰ electrons/cm² in 10 hours [24] (unconfirmed), which equals 6.1 Gy of electron dose. The rule is therefore: more than 6 Gy of electron dose in 10 hours behind a cable's or board's own shielding allows discharges, at 0.1 per hour times the excess ratio (Tuned). Average geostationary flux gives 4.4 Gy behind 0.5 g/cm² and 0.38 behind 1 g/cm², so half a gram fails in storms and one gram usually holds.

**Charging outside.** Between $L=5$ and 8, from 22:00 to 08:00 magnetic local time, with Kp of 4 or more, potential is $-1.5(Kp-3)$ kV, doubled in eclipse (Tuned). Unbonded surfaces arc above 500 V of difference.

**Solar cells.** Document 06 owns the power loss and reads $\Phi$, the equivalent fluence of 1 MeV electrons per cm² under the cover glass. Displacement damage roughly follows dose, so $\Phi$ grows by $1.36\times10^{11}$ per Gy of proton dose and $3.4\times10^{9}$ per Gy of electron dose, in tissue units just under the glass. Electrons are taken 0.07 g/cm² deeper, because slow ones ionize without displacing atoms (Tuned). Behind 100 µm of glass, at the magnetic equator, one side exposed:

| $L$ | 1.2 | 1.3 | 1.5 | 1.7 | 2 | 2.5 | 3 | 3.5 | 4 | 5 | 6.6 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $\Phi$, 10¹⁰ per day | 3.6 | 92 | 2,090 | 8,910 | 17,900 | 11,700 | 2,670 | 237 | 53 | 57 | 18 |

Use M8's latitude factor, and make the same table offline for other glass. Geostationary orbit gives $6.6\times10^{13}$ a year, a typical design figure (unconfirmed). A slow electric spiral through $L=2$ costs that much in under a day, which is why such transfers wear out arrays. For a solar event, $\Phi=\tfrac12\int f(E)\,(10^4/E)\,dE$ above 4 MeV, or $3.5\times10^{12}$ for 10⁹ protons/cm² above 30 MeV with $R_0=80$ MV.

### SWX-M14 The heliosphere

F1. Tuned to Voyager and one 2026 model. The supersonic solar wind stops at the *termination shock*, continues as slow hot plasma through the *heliosheath*, and ends at the *heliopause*, where interstellar plasma begins. Each surface is a smooth function of direction and time plus ripples:

$$R(\hat u,t)=R_0\left(\frac{2}{1+\max(\hat u\cdot\hat n,-0.9)}\right)^{\alpha}\left[1+a\,u_z+b\,\min(u_z^2,0.45)\right]\left(\frac{\bar P(t)}{2.0\ \mathrm{nPa}}\right)^{0.20}+\varepsilon(\hat u,t)$$

$\hat u$ is the unit vector from the Sun in ecliptic axes and $u_z$ its northward part. $\hat n$ points to the nose, where interstellar gas arrives, at ecliptic longitude 255.7° and latitude 5.1° (unconfirmed). $\bar P$ is M4's $P_1$, delayed by $d$ and averaged with an exponential memory $\tau_h$. The surfaces therefore breathe with the solar cycle, a few years late. For the heliopause more than 120° from the nose, the first factor $G$ becomes $4^{\alpha}+T\,(G-4^{\alpha})$ with a tail factor $T=e^{0.4N(0,1)}$ drawn once per campaign.

| Surface | $R_0$, au | $\alpha$ | $a$ | $b$ | $d$, years | $\tau_h$, years | Ripple $\sigma$, au |
|---|---|---|---|---|---|---|---|
| Termination shock | 79.8 | 0.15 | 0.035 | 0.20 | 1.0 | 0.5 | 1.0 |
| Heliopause | 109.3 | 0.35 | 0.075 | 0.23 | 1.6 | 2.0 | 0.8 |

$\varepsilon=\sigma\sqrt{2/12}\sum_{j=1}^{12}\cos(q_j\,\hat e_j\cdot\hat u+\omega_jt+\psi_j)$ (Tuned). Each $\hat e_j$ is a random direction and $\psi_j$ a random phase. The angular wavelength $2\pi/q_j$ is log-uniform from 0.15 to 1.2 rad, and the period $2\pi/\omega_j$ from 1 to 8 years. All are keyed by campaign seed and surface.

| Angle from the nose | 0° | 30° | 60° | 90° | 120° | 180° | North pole |
|---|---|---|---|---|---|---|---|
| Shock, au | 80 | 81 | 84 | 89 | 98 | 125 | 98 |
| Heliopause, au | 110 | 113 | 121 | 139 | 177 | 310 | 159 |

The shape was fitted to ratios in a 2026 model that reproduces both Voyagers [5]. The scale is the mean fit to the two spacecraft and misses their four crossings by −0.4%, +0.4%, −2.9% and +3.0%. Toward Voyager 1, the surfaces moved by 8.8 and 8.7 au between 2011 and 2023, against 7.7 and 9.3 in that model.

**The tail is Speculative.** Nobody has measured it, and published models range from a short split tail to one thousands of au long. Our value rests on one argument. Down the tail no ram pressure holds the boundary. Solar plasma stops being solar when its protons have traded their charge with interstellar hydrogen atoms. With 0.10 atoms/cm³, a cross-section of 2.8 × 10⁻¹⁵ cm² (unconfirmed), a relative speed of 150 km/s and a flow of 100 km/s, that takes 7.5 years and 159 au. Added to the tailward shock at 125 au this gives 284 au, and plausible inputs move it between 170 and 516 au. The mean shape gives 310 au. The tail factor moves that to between 266 and 376 au for one standard deviation and between 237 and 474 for two, so a probe at 3 au a year cannot know its crossing date down the tail to better than about 20 years either way.

On New Horizons' path, six test campaigns put the heliopause between 106.5 and 116.2 au and the shock between 75 and 89 au. One crossed the shock three times, because the shock overtook the ship.

**Fields and plasma.** $x_h$ is the fraction of the way from shock to heliopause, and $V_s$, $n_s$ and $B_s$ are M4's values just inside the shock. The heliosheath profiles are Tuned. Beyond the heliopause, $x$ is distance past it in au.

| Quantity | Heliosheath | Beyond the heliopause |
|---|---|---|
| Outward speed | $(V_s/2.4)(1-x_h^3)$, starting near 149 km/s | 26 km/s from the nose (unconfirmed) |
| Density, cm⁻³ | $2.4\,n_s$, about 0.0022 | $0.055+0.075(1-e^{-x/8})$, Tuned to Voyager (unconfirmed) |
| Field, nT | $2.4B_s(1+2.5x_h^2)$, from 0.10 to 0.34 | 0.5, turning by under 10° in 20 au (unconfirmed) |
| Temperature, K | 150,000 | 30,000 (unconfirmed) |

**Cosmic rays outward.** With shock distance $R_t$, heliopause distance $R_h$, and M9's $\phi_E$ delayed by travel time $r/V$:

$$\phi(r)=0.65\,\phi_E\,\frac{\ln(R_t/r)^+}{\ln R_t}+(0.35\,\phi_E-18)\,\min\!\left(1,\frac{R_h-r}{R_h-R_t}\right)+18\ \mathrm{MV}$$

for $r<R_h$, never below 18 MV, and zero beyond. $\ln(\cdot)^+$ is zero past the shock. Distances are in au, and $r$ is held at 0.3 closer to the Sun. Protons above 70 MeV reach 0.19 of the interstellar level at Earth, 0.24 at Jupiter, 0.40 at 60 au and 0.91 just inside the heliopause. The last step of 9.9% was fitted to Voyager 1's jump of 9.3% (unconfirmed). Unshielded dose equivalent outside is 7.5 times Earth's at 650 MV. Behind a wall the factor $c$ of M9 applies: behind 20 g/cm² of aluminum, interstellar space gives 3.6 times Earth's rate, or 833 against 229 mSv/year of effective dose. At the heliopause itself, dose equivalent rises by 26% with no shield and by 5% behind 10 g/cm² or more.

**How the player knows.** The game never displays the crossing. It shows up in the instruments the ship carries:

| Instrument | At the termination shock | At the heliopause |
|---|---|---|
| Plasma probe | Speed drops from 357 to 149 km/s | Speed vanishes, density rises about 25 times |
| Magnetometer | Field jumps 2.4 times | Field rises from about 0.3 to 0.5 nT and hardly turns, which proves nothing alone |
| Low-energy ion telescope | Rate rises for months before, then stays high | Rate falls about 1,000 times in days [27] (unconfirmed) |
| Cosmic-ray telescope | No step | Rate rises about 10% |
| Plasma-wave receiver | Brief noise | Silent until a solar shock passes, then a tone at $8{,}980\sqrt{n}$ Hz ($n$ in cm⁻³) |

The tone gives density directly: 2.1 kHz at the edge, 2.9 kHz 8 au on, 3.2 kHz at 60 au. Tones come at a mean rate of $S/100$ per year and last 2 to 60 days (Tuned). In the last 0.5 au inside the heliopause there are two or three *flux tubes*, 0.02 to 0.1 au thick, where interstellar conditions leak in: ions drop and cosmic rays rise as if the ship were outside, but the density does not change [27]. A crew that trusts one instrument will announce the crossing too early. The event log holds the true crossing and shows it only once an instrument has detected it (foundations, section 10).

### SWX-M15 Forecasts and warnings

F1. The agency never reads the truth. It gets estimates, whose errors come from keyed draws made once per event.

| Warning | Source it needs | Lead time | Error |
|---|---|---|---|
| Size of the coming cycle | None | Years | 30% before the cycle starts, falling to 10% three years in (Tuned) |
| Chance of a large flare or particle event | Solar imaging | 1 to 3 days | The region's true rate times $e^{0.6N(0,1)}$ (Tuned) |
| Flare | X-ray monitor | None, after light time | None |
| Particle storm at 10 MeV | Detector for fast protons | About 60 minutes from the first 500 MeV protons | Size within a factor of 3 (Tuned) |
| Shock arrival | Coronagraph, 1.5 hours after launch | 1 to 4 days | Direction 10°. Speed 15%, wind 12% and drag 0.4 in the logarithm: together 7 to 10 hours |
| Storm strength | Monitor 1.5 million km sunward | 62 minutes at 400 km/s, 12.5 at 2,000 | 10% |

A direct hit's north–south field, which decides how bad the storm is, stays unknown until the last row. Real forecasts miss arrival by about 10 to 13 hours [17] (unconfirmed), so our 7 to 10 is somewhat kind. All of these sources sit near Earth. A crew at Mars or Jupiter gets them after light time and for the wrong longitude, unless the player places monitors of their own.

**Index forecasts** go to documents 04 and 15. The forecast of F10.7 is the generator's expected value given today's state, so its error is the noise still to come. At $t$ days ahead its spread is

$$\sigma_F=(F_{81}-62.5)\sqrt{0.26^2\left(1-e^{-2t/25}\right)+0.13^2\left(1-e^{-2t/40}\right)}$$

which for $F_{81}=150$ is 6.8, 11.3, 16.1 and 23.5 flux units at 1, 3, 7 and 27 days (4.5% to 16%). Beyond 81 days add the cycle-size error of the first row. For Kp the spread is 0.5 inside the lead time of the upstream monitor, 1.0 for the next 3-hour interval, and 1.3 from half a day ahead, which is the generator's own spread about its mean. A forecast shock arrival replaces these with the rows above.

## 4. Behavior under time warp

Radiation has no fast state, so every regime reads the same event list and differs only in how it sums dose. Nothing here depends on frame rate, because every input is a function of simulation time.

| Regime | Inside a magnetosphere: belts, cutoff, solar events | Elsewhere: cosmic rays and solar events | Indices and wind |
|---|---|---|---|
| Live, Fast | 60 s steps | 60 s steps, onset solved exactly | 1 h values, Kp each 3 h |
| Coast | 60 s steps or less inside Earth's boundary of M7, or within 50 radii of a giant planet | 10-minute steps, onset solved exactly | Same |
| Campaign, closed orbits with periods under 6 hours | Mean rate per source over a grid of 96 points along the orbit and 72 node longitudes, stored for quiet and active Sun and rebuilt when altitude or inclination changes by 1%. A solar event uses the grid's mean transmission times the closed integral of $h(t)$ | Daily $\phi$. Closed integral of $h(t)$ between step edges | Daily means |
| Campaign, other orbits and cruise | The Coast rule along the Coast integrator's path | As above | Daily means |

**Tolerance.** The foundations allow 1% in dose.

- The closed event integral matches 60-second steps to better than one part in a million (SWX-V21a).
- Ten-minute steps are safe only outside magnetospheres. In a 400 km station orbit they misjudge the dose of a solar event by −51% to +41%, depending on where in the orbit the event starts, because the protons get in only during the minutes spent at high magnetic latitude.
- The orbit grid matches 180 days of 60-second steps within 0.2% (SWX-V21b, c). It ignores which orbits crossed the anomaly, so against shorter stays it is off by 1.1% over 30 days and 12% over one day. A crewed vehicle in low orbit for less than 60 days therefore takes its dose from Coast. An uncrewed craft that has kept its orbit for 60 days or more may use the grid.
- For a solar event the grid is cruder, because Campaign does not keep the position along a low orbit. Against 60-second steps the event dose differs by −45% to +157% (63% rms) in a 400 km orbit at 51.6°, where only 1.3% of the free-space dose gets in, and by −5% to +6.5% in an 800 km polar orbit, where 28% gets in (SWX-V21d, e). Uncrewed craft accept this error. A crewed vehicle is brought to Coast at onset, which is a warp stop in any case.

**Hand-off.** Accumulated doses and fluences pass unchanged, and so do the exposure counters, which document 10 holds. The dose of a step is split by source before rounding, so no source is lost. Nothing restarts, because noise and events are functions of time.

**Warp stops.** Onset for a crewed vehicle is the arrival of the first protons at 100 MeV, if the event will exceed 10 pfu at that vehicle. It cannot be turned off. At good connection that leaves 20 minutes before the first 30 MeV protons and more than four hours before the peak. The scheduler knows the onset time from the moment the block is generated, but the player must not: warp stops at the arrival itself, and any earlier warning comes only from M15.

## 5. Inputs and outputs

Packets are in SI units. The tables in this document use g/cm² (10 kg/m²) and krad (10 Gy) because the sources do.

| Packet | Read | Written |
|---|---|---|
| ENV | Position, Sun direction, eclipse fraction, air pressure | Magnetic field vector; solar wind velocity, density and temperature; $\phi$, $R_c$, $L$, $b$; proton intensity above 10 and 30 MeV; flare X-ray flux; scintillation index for a given path and frequency; and at Earth F10.7, its 81-day mean, 3-hour Kp and ap, and Dst |
| MASS | Shield map: kg/m² in 48 directions around each dose point, metal and hydrogen-rich material separately | None |
| DOSE | None | Per crew member: absorbed dose and dose equivalent at four depths (skin, eye, blood-forming organs, effective), from cosmic rays, belt protons, belt electrons, solar events and reactors, as rates and totals. Per electronics group: silicon dose, proton fluence above 30 MeV, $\Phi$, and the rates of consequential upsets, latch-up and discharges |
| HEALTH, true copy | Shield damage, quench of an active shield | None |

For acute effects DOSE also carries gray-equivalent for blood-forming organs, which is absorbed dose times 1.5 for protons (unconfirmed) and 1 for electrons and gamma rays. Document 07 sums it and owns every crew limit. Reactor inputs come from PRP-M19 (document 02) for engines and THP-M16 (document 06) for power reactors, fusion neutron inputs from document 12. The forecasts of M15 are estimates with a spread and go to documents 14 and 15. Events written to the log are true, and document 15 shows each one only after an instrument has detected it.

## 6. Computing cost

| Item | State, 64-bit values | Operations | Longest step |
|---|---|---|---|
| Event blocks, whole campaign | About 1,500 per 27-day block, last 4 cached | 10⁵ per block | 27 days |
| Wind, indices and noise at one observer | 0, or 30 as a cache | 3,000 per hour of simulation time | 1 h |
| ENV at one vehicle: IGRF, $L$, belts, $\phi$ | 0 | 3,000 per 60 s step | 60 s |
| One dose point, 48 directions | 96 for the map | 3,000 per 60 s step | 60 s |
| One crew member | 40 doses | 100 per step | 60 s |
| One electronics group | 8: dose, fluences, rates | 50 per step | 60 s |
| Heliosphere surfaces, beyond 60 au | 48 mode constants per surface | 1,000 per step | 1 h, crossing solved exactly |
| Campaign orbit grid | 2 rates per source | 2 × 10⁷ per rebuild | 1 day |
| One solar event at a vehicle in a magnetosphere, Coast | 0 | 2,900 steps of 60 s | 60 s |

Ten vehicles with four dose points each need under 5,000 operations per simulated second, about 50 per 10 ms vehicle step, so the work runs beside the vehicle step and does not load it. Shared tables take about 25,000 numbers.

## 7. Limits for the failure model

Document 10 owns the exposure counters and the hidden limits. This document supplies the quantity and, where it knows it, how the limit is spread.

| Quantity | Limit |
|---|---|
| Silicon dose of an electronics group | Rating in M13's table. Leakage and drift grow from half the rating. The unit's own limit, fixed when it is built, is log-normal around twice the rating with spread 0.3 (Tuned) |
| Consequential upsets (M13) | Summed as an exposure. Each one passes a wrong value to 05 or resets the computer (F54 in document 10) |
| Latch-up | Summed as an exposure. Destroys the part unless current is limited within 0.1 s, and then costs a power cycle (F55) |
| Electron dose behind local shielding | 6 Gy in 10 hours, then discharges at the rate in M13 |
| Surface voltage difference | 500 V (F57) |
| Protons above 30 MeV at a star tracker or camera | Star tracking fails above 1,000 per cm² per second (Tuned, F34) |
| Fluoropolymer seals and wire insulation | 1 kGy (unconfirmed) |
| Other polymers and optical coatings | 1 MGy for polyimide, 10 kGy for common adhesives (unconfirmed) |
| Active shield | A quench ends protection at once and dumps its stored energy as heat (Speculative) |

## 8. Validation

Run [`checks/check_08_space_weather.py`](checks/check_08_space_weather.py). It takes about 7 seconds and gives 33 passes, 15 misses and 8 fits. A fit is not counted as a pass. Three tolerances are wider than the defaults, each for a reason. Dose measurements disagree with each other by up to 40%, so cosmic-ray dose gets 30%. The belt source models are good to a factor of 2, so the compact belt tables get 50% against the full ones, and Jupiter gets 50%. Counts of storms and events vary from cycle to cycle, so they get 20%, or 30% for those rarer than three a year. Cutoffs use the default 10%, and the ejection travel time gets 20%, the size of real forecast errors. Expected values marked † could not be confirmed. Every checked case runs in the design script.

| Case | Quantity | Computed | Expected | Tolerance | Unit | Source | Status |
|---|---|---|---|---|---|---|---|
| SWX-V1 | Yearly F10.7 from sunspot number, 1991–2024, rms error | 4.7 | 5 or less | | % | [10] | Fit |
| SWX-V1b | The same on 1951–1957 | 5.04 | 5 or less | | % | [33] | **Miss** |
| SWX-V2a | Flares per cycle, M5 or larger | 372 | 350 | 20% | count | [6] | Pass |
| SWX-V2b | Flares per cycle, X10 or larger | 6.8 | 8 | 20% | count | [6] | Fit |
| SWX-V2c | Flares per cycle, X20 or larger | 1.23 | under 1 | | count | [6] | **Miss** |
| SWX-V3 | Spiral angle of the field at 1 au, 400 km/s | 45.6 | 45† | 5% | degree | Textbook value | Pass |
| SWX-V4 | Proton density at 80 au | 0.78 | 0.6 to 1.5† | range | 10⁻³ cm⁻³ | Voyager 2, not opened | Pass |
| SWX-V5 | Ejection of 28 October 2003, launch to Earth | 23.0 | 19† | 20% | h | Not opened | **Miss** (+21%) |
| SWX-V6a | Particle events per cycle above 100 pfu | 26.8 | 25 | 30% | count | [6] | Pass |
| SWX-V6b | Above 1,000 pfu | 9.3 | 10 | 30% | count | [6] | Pass |
| SWX-V6c | Above 10,000 pfu | 1.9 | 3 | 30% | count | [6] | **Miss** (−36%) |
| SWX-V6d | Above 100,000 pfu | 0.003 | under 1 | | count | [6] | Fit |
| SWX-V6e | Events per cycle above 10⁹ protons/cm² over 30 MeV | 3.4 | 1.5 to 3† | range | count | Event lists, not opened | **Miss** |
| SWX-V7a | Median daily Ap | 8.9 | 8 | 20% | index | [10] | Fit |
| SWX-V7b | Days per year with Ap of 30 or more | 29.5 | 29.1 | 20% | day | [10] | Fit |
| SWX-V7c | Days per year with Ap of 100 or more | 1.96 | 1.61 | 30% | day | [10] | Pass |
| SWX-V7d | Days per 11 years reaching Kp 5 | 609 | 602 | 20% | day | [10] | Fit |
| SWX-V7e | Days per 11 years reaching Kp 8− | 51 | 37 | 30% | day | [10] | **Miss** (+37%) |
| SWX-V8a | Vertical cutoff at Tsumeb | 10.65 | 9.15† | 10% | GV | [19] | **Miss** (+16%) |
| SWX-V8b | Vertical cutoff at Rome | 4.72 | 6.27† | 10% | GV | [19] | **Miss** (−25%) |
| SWX-V8c | Vertical cutoff at Climax | 3.14 | 2.99† | 10% | GV | [19] | Pass |
| SWX-V8d | Vertical cutoff at Kiel | 1.96 | 2.36† | 10% | GV | [19] | **Miss** (−17%) |
| SWX-V8e | Vertical cutoff at Oulu | 0.86 | 0.81† | 10% | GV | [19] | Pass |
| SWX-V9a–d | Compact against full proton table, 400 km at 51.6°, active Sun, behind 1, 2, 5, 10 g/cm² | 1.41, 0.75, 0.41, 0.25 | 0.99, 0.79, 0.58, 0.39 | 50% | mGy/day | [11] | Pass (4) |
| SWX-V9e | The same, quiet Sun, 1 g/cm² | 4.01 | 2.01 | 50% | mGy/day | [11] | **Miss** (+100%) |
| SWX-V9f–h | The same, quiet Sun, 2, 5, 10 g/cm² | 2.06, 1.12, 0.70 | 1.51, 1.00, 0.61 | 50% | mGy/day | [11] | Pass (3) |
| SWX-V9i | Compact against full electron table, active Sun, 1 g/cm² | 2.29 | 4.72 | 50% | mGy/day | [11] | **Miss** (−51%) |
| SWX-V10 | Stopping power of water for 100 MeV protons | 7.290 | 7.289† | 1% | MeV cm²/g | NIST tables, not opened | Pass |
| SWX-V11 | Unshielded cosmic-ray dose at 400 MV, before the factor 1.55 | 171 | 162 | 10% | mGy/year | [3] | Pass |
| SWX-V12a | Mars surface at Curiosity's site, absorbed dose | 0.174 | 0.21† | 30% | mGy/day | [28] | Pass |
| SWX-V12b | The same, dose equivalent | 0.68 | 0.64† | 30% | mSv/day | [28] | Pass |
| SWX-V12c | Artemis I, cosmic rays behind 25 g/cm² | 1.16 | 1.24 | 30% | mSv/day | [4] | Pass |
| SWX-V12d | Artemis I, cosmic rays behind 45 g/cm² | 1.15 | 0.96 | 30% | mSv/day | [4] | Pass |
| SWX-V13 | Station crew, effective dose, quiet Sun | 0.67 | 0.4 to 0.8† | range | mSv/day | Not opened | Fit |
| SWX-V14a–f | Proton dose behind 0.5 to 20 g/cm², August 1972 spectrum, six depths | −2.5% to −5.7% | SHIELDOSE-2 | 10% | Gy | [11] | Pass (6) |
| SWX-V15 | Apollo 11 mission skin dose | 2.56 | 1.8† | 30% | mGy | [25] | **Miss** (+42%) |
| SWX-V16 | Galileo, 32 orbits, behind 2.2 g/cm² | 923 | 650† | 50% | krad | [8] | Pass |
| SWX-V17 | Voyager 2 at the shock, scale from Voyager 1 alone | 84.4 | 83.7† | 5% | au | [26] | Pass |
| SWX-V18 | Voyager 2 at the heliopause, scale from Voyager 1 alone | 126.2 | 119.0† | 5% | au | [26] | **Miss** (+6.1%) |
| SWX-V19 | Plasma tone at 0.08 electrons/cm³ | 2.54 | 2.6† | 5% | kHz | Voyager 1, not opened | Pass |
| SWX-V20 | Cosmic-ray step at the heliopause | 9.9 | 9.3† | | % | [27] | Fit |
| SWX-V21a | Closed event integral against 60 s steps | under 10⁻⁶ | 0 | 10⁻⁶ | relative | Analytic | Pass |
| SWX-V21b | Orbit grid against 180 days of 60 s steps, 400 km at 51.6° | +0.2 | 0 | 1% | % | Analytic | Pass |
| SWX-V21c | The same, 800 km at 98.6° | +0.2 | 0 | 1% | % | Analytic | Pass |
| SWX-V21d | Solar event, orbit-mean rate against 60 s steps, 400 km at 51.6°, worst start time | +157 | 0 | 1% | % | Analytic | **Miss** |
| SWX-V21e | The same, 800 km at 98.6° | +6.5 | 0 | 1% | % | Analytic | **Miss** |
| SWX-V22 | A reconstructed Voyager 1 record, 1977–2020: wind speed, field, cosmic rays, both crossings | | | 5% on distances | | [27] | Target, headless mission |
| SWX-V23 | Starlink loss, February 2022: recorded indices to 04's density, shared with AER-V41 | | | 30% | | [29] | Target, component test |

**Why the fits are fits.** V1: the coefficients were set on the whole daily record, and a fit on 1958–1990 alone leaves 6.9% on later years. V2b and V6d: the flare cutoff and the particle saturation were chosen against these counts. V7a, b and d: the wind drivers were tuned to mean Ap and to the days above 15 and 50, and these three lie on the same curve. V13: the depth of the dose point and the body factor were settled with the answer in view. V20: the 18 MV step was set to it.

**Why the misses stand.**

- **V1b.** V1's limit was applied unchanged to years outside the fit. The formula reads 3.3% high there on average.
- **V2c.** One power law with a cutoff cannot fit both ends, which no player can notice.
- **V5.** The drag model slows the fastest ejections too much. A 17.6-hour Carrington-type transit needs a launch at 3,480 km/s along a swept path. Extreme storms therefore give a few hours too much warning.
- **V6c and V6e.** The generator makes too few very intense events and slightly too many with high total fluence, probably because its durations vary too little.
- **V7e.** The generator makes too many severe storms by the record. NOAA's scale quotes about 60 days per cycle at Kp 8 or more [6], against which it would be 15% low, so the two references disagree by more than our error.
- **V8.** One dipole cannot fit cutoffs over Europe and southern Africa. The shipped game should use a 5° table from trajectory tracing done offline.
- **V9.** The compact form fails for thin shields in low orbit, for electrons as well. The game ships the full grid.
- **V15.** Cosmic rays give 2.4 of the 2.56 mGy. Without the factor 1.55 the model gives 1.70 mGy, so this flight sits at the low end of the measurements that the factor averages. Decision 4 accepts that spread.
- **V18.** The heliopause lay closer toward Voyager 2 than this smooth shape allows. The shipped scale is the mean fit to both spacecraft (M14).
- **V21d and e.** These are the stated error of the Campaign rule for uncrewed craft in section 4.

The cosmic-ray constants were set with the Mars cruise and the lunar lander, so those two are not listed as tests. V17 is weaker than it looks, because the shape was fitted to a model that itself reproduces both Voyagers.

## 9. What is uncertain or speculative

- Not exercised by the script: active regions and the pairing of flares with ejections, high-latitude wind, the electron storm multiplier, solar-event upsets, discharges, the radio flicker, Campaign dose on orbits longer than 6 hours, and forecasts other than arrival time. Their numbers are first guesses.
- Cosmic-ray shielding beyond 20 g/cm² is Tuned, and so is the factor $c$ below 400 MV. The first decides how deep habitats are buried and the second the dose on the way to the heliopause, so both are the first jobs for offline transport runs.
- Absorbed dose from cosmic rays carries one factor, 1.55, for measurements that ask for 1.0 to 1.9.
- Long-term cancer risk per sievert is uncertain by a factor of 2 to 3 (unconfirmed). Displays show dose, and 07 shows risk with a band.
- Jupiter's shape between Io and Callisto rests on figures of unknown origin, and the other giants' belts are placeholders.
- The terms under which the belt data may be shipped are unconfirmed (M8).
- **Speculative:** active magnetic shields, the heliosphere's tail, and everything beyond about 30 au past the heliopause, where no instrument has worked. We assume uniform interstellar plasma there.

## 10. Questions for other teams

- **SWX-Q4 (producer).** Legal review of the terms in M8's table, before any belt table is shipped, and of the credit that the F10.7, Kp and Ap record of M1 asks for.

## 11. Sources

Opened and checked:

1. Usoskin and others, *Heliospheric modulation of cosmic rays during the neutron monitor era: Calibration using PAMELA data for 2006–2010*, 2017. <https://ar5iv.labs.arxiv.org/html/1705.07197>
2. Guo and others, *Variations of dose rate observed by MSL/RAD in transit to Mars*, 2015. <https://arxiv.org/pdf/1503.06631>
3. *Considerations for practical dose equivalent assessment of space radiation and exposure risk reduction in deep space*, Scientific Reports, 2022. <https://pmc.ncbi.nlm.nih.gov/articles/PMC9365775/>
4. George and others, *Space radiation measurements during the Artemis I lunar mission*, Nature, 2024. <https://pmc.ncbi.nlm.nih.gov/articles/PMC11446838/>
5. Chika, Opher, Powell and others, a time-dependent, data-driven model of a split-tail heliosphere, arXiv 2603.14714, 2026. <https://arxiv.org/pdf/2603.14714>
6. NOAA, *Space Weather Scales explanation*. <https://www.spaceweather.gov/noaa-scales-explanation>
7. Europa Clipper radiation environment paper, Space Science Reviews, 2023. <https://link.springer.com/article/10.1007/s11214-023-01003-8>
8. JPL, *Galileo End of Mission* press kit, 2003. It says the craft took more than four times its design dose. <https://www.jpl.nasa.gov/news/press_kits/galileo-end.pdf>
9. Slaba and others, shielding study for cosmic rays, NASA, 2017. <https://ntrs.nasa.gov/api/citations/20170005580/downloads/20170005580.pdf>

Data and code used offline:

10. CelesTrak, *Space Weather Data*, file of 21 July 2025. <https://celestrak.org/SpaceData/>
11. NASA AP8 and AE8 models and SHIELDOSE-2 (S. M. Seltzer, NIST, 1994), in the IRBEM library shipped with SpacePy 0.8.0. <https://pypi.org/project/spacepy/>
12. International Geomagnetic Reference Field, 14th generation, coefficients shipped with SpacePy 0.8.0 (same address).

Not opened, so values taken from them are marked unconfirmed:

13. Hathaway, *The Solar Cycle*, 2015. Opened for the form of the cycle curve and the cycle length of 131 ± 14 months. The constants of $b$ were not found in it. <https://arxiv.org/pdf/1502.07020>
14. Vršnak and others, drag-based model of ejection travel, Solar Physics. <https://link.springer.com/doi/10.1007/s11207-012-0035-4>
15. Richardson and others, 25 MeV proton events, 2014. <https://authors.library.caltech.edu/46437>
16. O'Brien and McPherron, ring-current dynamics, 2000. <https://zendy.io/title/10.1029/1998ja000437>
17. Riley and others, *Forecasting the Arrival Time of Coronal Mass Ejections*, 2018. <https://arxiv.org/pdf/1810.07289>
18. Shue and others, *Magnetopause location under extreme solar wind conditions*, 1998. <https://ui.adsabs.harvard.edu/abs/1998JGR...10317691S>
19. Smart and Shea, *Fifty years of progress in geomagnetic cutoff rigidity determinations*, 2009. <https://ui.adsabs.harvard.edu/abs/2009AdSpR..44.1107S/abstract>
20. Petersen, *On the figure of merit model for SEU rate calculations*. <https://www.osti.gov/biblio/20014704>
21. DLR, *How intense and dangerous is cosmic radiation on the Moon?*, 2020. <https://www.dlr.de/en/latest/news/2020/03/20200925_how-intense-and-dangerous-is-cosmic-radiation-on-the-moon>
22. Particle Data Group, *Cosmic Rays* review, 2021. <https://pdg.lbl.gov/2021/reviews/rpp2021-rev-cosmic-rays.pdf>
23. NOAA, *Global D-Region Absorption Prediction Documentation*. <https://swpc-drupal.woc.noaa.gov/content/global-d-region-absorption-prediction-documentation>
24. NASA-HDBK-4002B, spacecraft charging, 2022. <https://standards.nasa.gov/sites/default/files/standards/NASA/B/0/2022-06-07-NASA-HDBK-4002B-Approved.pdf>
25. NASA, Apollo radiation protection, NTRS 19760005583. <https://ntrs.nasa.gov/citations/19760005583>
26. Voyager 2 heliopause crossing papers, Nature Astronomy, 2019. <https://www.nature.com/articles/s41550-019-0929-2>, <https://www.nature.com/articles/s41550-019-0928-3>. Its shock crossing: <https://link.springer.com/article/10.1038/nature07022>
27. Stone and others, *Voyager 1 Observes Low-Energy Galactic Cosmic Rays in a Region Depleted of Heliospheric Ions*, 2013. <https://ui.adsabs.harvard.edu/abs/2013Sci...341..150S>
28. Mars surface dose from Curiosity, NTRS 20180007641. <https://ntrs.nasa.gov/citations/20180007641>
29. *Space Weather Environment During the SpaceX Starlink Satellite Loss in February 2022*. <https://repository.library.noaa.gov/view/noaa/53091>
30. *Active Radiation Shield for Space Exploration Missions (ARSSEM)*, 2012. <https://arxiv.org/pdf/1209.1907>
31. Air Force Research Laboratory, *IRENE-AE9/AP9/SPM downloads*, page dated 31 March 2025 (opened). <https://www.vdl.afrl.af.mil/programs/ae9ap9/downloads.php>
32. WDC-SILSO, Royal Observatory of Belgium, *Monthly smoothed total sunspot number*, version 2.0 (opened). From January 1749, 13-month running mean, license CC BY-NC 4.0. <https://www.sidc.be/SILSO/infosnmstot>
33. GFZ Helmholtz Centre for Geosciences, *Kp, ap, Ap, SN and F10.7 since 1932* (opened and used by the script). License CC BY 4.0, except for the sunspot numbers. <https://kp.gfz.de/en/data>
