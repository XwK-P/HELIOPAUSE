# Structures and mass

This document decides how heavy a vehicle is, how strong it is, how it bends, and how it comes apart. It follows the rules in [00-foundations.md](00-foundations.md).

## 1. What this covers and what the player notices

Mass comes out of the player's design. A larger diameter, a higher tank pressure or a harsher flight through maximum dynamic pressure makes the walls thicker, and the game shows by how much and which load set the thickness. The same walls then carry the loads of the real flight, and something breaks where a load passes the strength.

| The player sees | Model |
|---|---|
| Dry mass of each stage, by part, with the load that sized it | STR-M1 to M3 |
| Center of mass moving as tanks drain, and the vehicle turning faster as it lightens | STR-M4 |
| A load bar along the vehicle with the weakest station marked, and the largest safe angle of attack | STR-M5, M6 |
| Breakup into pieces that keep flying, with a traceable cause | STR-M7 |
| Flexing, slosh and engine-driven shaking that the autopilot has to cope with | STR-M8 to M10 |
| Noise and vibration limits for payload and crew | STR-M11 |
| Clean or colliding stage separations | STR-M12 |
| Reused stages that wear out | STR-M13 |
| Cabins, trusses, spinning habitats and docked stacks sized by the same rules | STR-M14 to M16 |

### Decisions

| Decision | Reason |
|---|---|
| Size each shell for its loads, then multiply by one published allowance for everything a simple shell leaves out | A percentage-of-propellant rule would hide the choices the player is making |
| Do not tune coefficients to real stages. Across 14 real stages the computed dry mass is 6% light on average, with a root-mean-square error of 22% | A new design's mass is good to about one part in four, and the game says so. [Section 8](#8-validation) has every stage, including four blind tests that came out 10 to 36% light |
| Real vehicles in the catalog use their published mass. The ratio to the computed mass is kept as an as-built factor and shown | A Saturn V weighs what it weighed |
| Get loads in flight by cutting the vehicle at about 24 stations and balancing the forces forward of each cut | One method for every vehicle, at about 5,000 operations per step in total |
| Display the design allowable, but draw each part's real strength once, when it is built. It is usually higher | Passing a limit is a risk, not an instant break, as with real hardware |
| Carry three bending modes per direction and one slosh mode per tank and direction | These are the modes that interact with steering |
| Conserve mass and both momenta exactly in every breakup, staging and regime change | Required by the foundations, and debris goes where it should |

## 2. Fidelity decisions

| Effect | Level | Evidence | Error left |
|---|---|---|---|
| Shell and tank sizing | F2, at design time | Established | Pressure-sized walls within 4% of the S-IC's lower walls. Compression-sized walls 16% heavy to 28% light in NASA's own worked examples [2] |
| Secondary masses | F1, at design time | Established | Up to a factor of 2.8 on one part, 22% on a stage total |
| Center of mass and inertia | F2 | Established | Settled liquid turns with the tank in pitch, apart from the slosh mass. At most 5% too much pitch inertia on a full Saturn V |
| Loads along the vehicle | F2 | Established | Beam theory. Local stress at fittings, tank ends and joints is covered only by the allowance |
| Strength and margins | F2 | Established limits, Tuned scatter | No stress peaks at openings and welds |
| Breakup | F2 | Tuned | Causes and momentum are right, piece shapes and tumbling only plausible |
| Bending and axial modes | F2 | Established | First modes about 5 to 11%, second bending mode 13% |
| Slosh | F2 | Established | Linear waves, valid to a wave height of 0.1 tank radius |
| Engine-coupled oscillation (pogo) | F1 | Established method, Tuned pump data | An indicator, good to several decibels |
| Launch and flight noise | F1 | Established | About 5 dB |
| Separation | F2 | Established | Rigid bodies |
| Fatigue | F1 | Established | A factor of 3 in life |
| Trusses and rotating habitats | F1 | Established mechanics, Studied technology | Joints and floors are covered by an allowance |

F2 is chosen over F1 for loads because it gives each failure a location and a cause.

**Left out:** finite-element stress, plate vibration and panel flutter (a warning on thin external skins stands in for it), creep except as a temperature limit, crack growth (covered by the life factor), wind sway on the pad, and separate effects of weld quality and corrosion (part of the as-built draw).

## 3. Models

Symbols used throughout: $R$ shell radius (m); $t$ wall thickness (m); $\bar t$ smeared thickness, the wall plus its stiffeners spread evenly (m); $E$ Young's modulus (Pa); $\nu$ = 0.3 Poisson's ratio; $F_{tu}$, $F_{ty}$ ultimate and yield strength (Pa); $\rho_m$ material density and $\rho$ liquid density (kg/m³); $p$ absolute pressure (Pa); $g_0$ standard gravity; $n$ axial load factor, the acceleration felt along the vehicle divided by $g_0$; $N$ line load in a wall (N/m, positive in compression). "(unconfirmed)" marks a value from general engineering knowledge that no source opened for this document confirms.

### STR-M1 Materials

**F2 tables, no state. Entries marked * are typical handbook values (unconfirmed).** The strengths of metals are allowables: values that nearly every batch exceeds. For 2219-T87 the allowables are 8% below the 472 and 381 MPa that NIST measured on plate [14].

| Material | Density, kg/m³ | $E$, GPa | $F_{tu}$, MPa | $F_{ty}$, MPa | Use up to, K | Fatigue $\sigma'_f$, MPa | Fatigue $b_f$ | Good for |
|---|---|---|---|---|---|---|---|---|
| Aluminum 2219-T87 | 2,840* | 72.4* | 434* | 352* | 420 | 613* | −0.076* | Welded cryogenic tanks |
| Aluminum-lithium 2195-T8 | 2,700 [16] | 78* | 558* | 517* | 400 | 700* | −0.08* | Light cryogenic tanks |
| Aluminum 2014-T6 | 2,800* | 72.4* | 462* | 407* | 400 | 850* | −0.10* | Older welded tanks |
| Aluminum 7075-T6 | 2,810* | 71* | 530* | 460* | 390 | 1,315* | −0.126* | Dry structure, not welded |
| Stainless 301, full hard | 7,900* | 185* | 1,380* | 1,100* | 800 | 2,000* | −0.09* | Pressure-stabilized tanks |
| Stainless 304L, annealed | 7,900* | 193* | 515* | 205* | 1,150 | 1,270* | −0.14* | Hot and cold reusable tanks, easy welding |
| Titanium 6Al-4V | 4,430* | 110* | 896* | 827* | 670 | 2,030* | −0.10* | Fittings, gas bottles |
| Inconel 718 | 8,190* | 200* | 1,241* | 1,034* | 920 | 1,640* | −0.06* | Hot structure |
| Maraging steel 250 | 8,000* | 186* | 1,724* | 1,655* | 700 | 2,100* | −0.07* | Solid motor cases |
| Carbon-epoxy, quasi-isotropic | 1,600* | 55* | 600*, 220* in compression | none | 400 | see note | see note | Dry shells, fairings |
| Carbon-epoxy, wound hoop | 1,550* | 150* | 1,800* | none | 400 | see note | see note | Gas bottles, motor cases |

Composites use $N_f=10^{(1-\sigma_{max}/F_{tu})/0.1}$ (Tuned) for fatigue and an ultimate factor of 2.0 instead of 1.4 at openings and joints [1].

Factors on $F_{tu}$, $F_{ty}$ and $E$ relative to room temperature, interpolated linearly and held constant beyond the ends (all *, except that the 20 K strengths of 2195 are NIST's 4 K measurements on a close relative, Weldalite 049-T851 [14]):

| Material | 20 K | 77 K | 295 K | 420 K | 600 K | 800 K | 1,000 K | 1,200 K |
|---|---|---|---|---|---|---|---|---|
| 2219, 2014 | 1.45 / 1.30 / 1.10 | 1.25 / 1.18 / 1.08 | 1 / 1 / 1 | 0.82 / 0.85 / 0.94 | 0.33 / 0.35 / 0.78 | 0.05 / 0.05 / 0.4 | 0 | 0 |
| 2195 | 1.35 / 1.28 / 1.10 | 1.20 / 1.14 / 1.08 | 1 / 1 / 1 | 0.80 / 0.82 / 0.94 | 0.25 / 0.25 / 0.78 | 0.05 / 0.05 / 0.4 | 0 | 0 |
| 7075 | 1.40 / 1.35 / 1.10 | 1.22 / 1.20 / 1.08 | 1 / 1 / 1 | 0.72 / 0.75 / 0.93 | 0.15 / 0.15 / 0.70 | 0.03 / 0.03 / 0.4 | 0 | 0 |
| 301, 304L | 1.70 / 1.50 / 1.07 | 1.50 / 1.35 / 1.06 | 1 / 1 / 1 | 0.90 / 0.85 / 0.95 | 0.85 / 0.72 / 0.88 | 0.78 / 0.63 / 0.80 | 0.50 / 0.50 / 0.72 | 0.22 / 0.30 / 0.62 |
| Ti-6Al-4V | 1.95 / 2.0 / 1.13 | 1.65 / 1.70 / 1.10 | 1 / 1 / 1 | 0.83 / 0.78 / 0.93 | 0.72 / 0.64 / 0.82 | 0.55 / 0.48 / 0.68 | 0.10 / 0.08 / 0.4 | 0 |
| Inconel 718 | 1.40 / 1.30 / 1.08 | 1.28 / 1.17 / 1.06 | 1 / 1 / 1 | 0.95 / 0.95 / 0.96 | 0.92 / 0.92 / 0.90 | 0.88 / 0.89 / 0.84 | 0.65 / 0.68 / 0.75 | 0.15 / 0.15 / 0.6 |
| Maraging 250 | brittle | brittle | 1 / 1 / 1 | 0.93 / 0.92 / 0.96 | 0.85 / 0.84 / 0.90 | 0.65 / 0.62 / 0.8 | 0.1 / 0.1 / 0.6 | 0 |
| Carbon-epoxy | 1.0 / – / 1.0 | 1.0 / – / 1.0 | 1 / – / 1 | 0.75 / – / 0.95 | 0.1 / – / 0.5 | 0 | 0 | 0 |

Tanks are sized on room-temperature strength by default, because they are proof-tested and pressurized warm. A player may claim cold strength for a tank that is only ever loaded full, which saves mass and removes the margin during warm pressurization. Maraging steel is refused for cryogenic tanks, and titanium for liquid oxygen, where it can ignite on impact (unconfirmed).

Above the use limit, time matters. Every second lowers the room-temperature strength of aluminum and titanium toward half, with a time constant of 600 s at the limit, halved for every 25 K above it (Tuned). Stainless loses only its cold-worked gain.

### STR-M2 Shell and tank sizing

**F2 at design time. Established. No run-time cost.** Every wall is sized three ways and the thickest answer wins. The game shows which one won, because that tells the player what to change.

**Geometry.** A tank holding mass $m$ of liquid with 3% gas space has volume $V=m/(0.97\rho)$. Domes are ellipsoids of height $kR$ with $k=1/\sqrt2$ by default, the flattest shape with no hoop compression at the rim.

$$V_d=\tfrac23\pi R^3k,\qquad A_d=\pi R^2\left[1+\frac{k^2}{e}\operatorname{artanh}e\right],\quad e=\sqrt{1-k^2},\qquad L=\frac{V-n_dV_d}{\pi R^2}$$

$L$ is barrel length. $n_d$ is 2 for a separate tank. With a common bulkhead it is 0 for the upper tank, which gains one dome and loses one, and 2 for the lower tank. If $L<0$ the tank is a closed ellipsoid with $R=(3V/4\pi k)^{1/3}$.

**1. Pressure.** At depth $z$ below the surface, $p(z)=p_u+\rho g_0 n_{full}z$, where $p_u$ is the highest absolute gas pressure and $n_{full}$ the largest load factor while the tank is full (1.25 for a first stage, the lower stage's burnout value for an upper stage).

$$t_{barrel}=pR\,\max\!\left(\frac{1.4}{F_{tu}},\frac{1.05}{F_{ty}}\right),\qquad t_{dome}=\frac{t_{barrel}}{\sqrt2}$$

1.4 is the ultimate factor for metal structure and 1.05 the proof-test factor for propellant tanks in NASA-STD-5001B [1]. The barrel is sized in four equal bands.

**2. Compression.** Three load cases are checked at each cut, with $m_a$ the mass above the cut and $M$ the bending moment:

$$N=1.4\,\max_{cases}\left[\frac{n\,m_a g_0}{2\pi R}+\frac{M}{\pi R^2}\right]-\frac{(p_{min}-p_a)R}{2}$$

The cases are full tanks at $n_{full}$ without bending, maximum dynamic pressure ($n$ = 1.25 with full tanks for a first stage, 1.8 for an upper stage) with bending, and the stage's own burnout with empty tanks. $p_{min}$ is the lowest gas pressure in flight and $p_a$ = 25 kPa the outside pressure near maximum dynamic pressure. The pressure term is left out for dry sections.

Until the player flies the design and replaces it with real loads from STR-M5, the design moment is that of a uniform free beam pushed sideways at the nose, at distance $s$ from the nose of a vehicle of length $\ell$ and largest cross-section $S$:

$$M_d(s)=2\,(q\alpha)_d\,S\,\ell\;\xi(1-\xi)^2,\qquad \xi=s/\ell$$

The 2 is the slender-body normal force slope per radian. $(q\alpha)_d$ is dynamic pressure times angle of attack, the player's structural design choice, with a default of 2,000 Pa rad (Tuned). The Saturn V saw about 4.9° × 10 kPa, or 855 Pa rad, in flight [2].

The wall that carries $N$ depends on how it is built:

| Construction | Thickness that carries $N$ | Smallest gauge |
|---|---|---|
| Plain skin | $t=\sqrt{NR/(0.605\,\gamma E)}$ with $\gamma=1-0.901(1-e^{-\phi})$, $\phi=\tfrac1{16}\sqrt{R/t}$ | 1.6 mm aluminum, 0.36 mm stainless |
| Stringers, isogrid or waffle | $\bar t=\sqrt{NR/(0.605E)}$ | 1.6 mm |
| Pressure-stabilized | As plain skin, with the pressure term. Must never lose pressure | 0.36 mm stainless |
| Composite sandwich | As stiffened, with laminate $E$ | 2 mm of laminate |

In every case $t\ge N/F_{ty}$. $\gamma$ is the knockdown factor of NASA SP-8007, a lower bound to tests on thin cylinders valid for $R/t<1500$ [3]. It is 0.58 at $R/t$ = 100, 0.32 at 500 and 0.18 at 1500, and it is held at the 1500 value beyond that. The plain-skin equation is solved with 12 fixed-point passes, starting from $\gamma$ = 0.5. Using the same formula with $\gamma=1$ for the smeared thickness of a stiffened shell is a shortcut from NASA's launch vehicle sizing course [2]. It reproduces the course's Saturn V intertank within 2%.

**3. Smallest gauge.** Handling, welding and machining set the floor in the last column above.

**Common bulkheads** are sandwich domes sized for 100 kPa of reverse pressure. With core depth $h=0.02R$, dome crown radius $R_c=R/k$ and $\gamma$ = 0.25 (Tuned), each face is $t_f=1.4\,\Delta p\,R_c^2\sqrt{1-\nu^2}/(4\gamma Eh)$, at least 0.5 mm. Mass per area is $2t_f\rho_m+80h+2$ in kg/m², where 80 kg/m³ is the core density and 2 kg/m² the adhesive (Tuned). For the S-II this gives 15.2 kg/m².

**Shell mass** is $1.80\sum\rho_m A\bar t$. The factor of 1.80 covers weld lands, frames, fittings, tunnels, access openings and tolerances. The sizing course lists it as the average non-optimum factor and 1.54 for plain acreage [2]. On the Shuttle's super lightweight hydrogen barrel the true ratio was 13,477 lb over 8,417 lb, or 1.60 [2].

For a 100 m³ tank of 1.85 m radius at 300 kPa the alloys compare as follows:

| Alloy | Wall, mm | Mass with 1.80, kg | Axial load it holds empty and unpressurized, kN | Extra load carried by pressure, kN |
|---|---|---|---|---|
| 2219-T87 | 1.79 | 1,030 | 194 | 3,226 |
| 2195-T8 | 1.39 | 761 | 110 | 3,226 |
| 2014-T6 | 1.68 | 954 | 165 | 3,226 |
| 301 full hard | 0.56 | 901 | 40 | 3,226 |

The stainless tank weighs about the same as the aluminum ones but cannot stand up without pressure. That is why Atlas and Centaur had to be kept inflated, and the game applies the same rule on the ground, in transport and in flight.

### STR-M3 Secondary masses, growth and the as-built factor

**F1 at design time. Established.** Engine mass comes from [document 02](02-propulsion.md), heat shields from [document 04](04-aerodynamics-atmospheres-entry.md), power and radiators from [document 06](06-thermal-and-power.md) and landing gear from document 09. The rest uses the relationships taught in the University of Maryland's vehicle design course, which cites NASA weight studies [4]:

| Item | Mass, kg | Inputs |
|---|---|---|
| Hydrogen tank insulation | $2.88\,A$ | $A$ tank surface, m² |
| Oxygen or methane tank insulation, when fitted | $1.123\,A$ | same |
| Thrust structure | $2.55\times10^{-4}\,T$ | $T$ vacuum thrust, N |
| Gimbals, per engine | $237.8\,(T_e/p_c)^{0.9375}$ | $T_e$ thrust of one engine, N, $p_c$ chamber pressure, Pa |
| Wiring | $1.058\,\sqrt{m_0}\;\ell^{0.25}$ | $m_0$ mass at the stage's ignition, kg, $\ell$ stage length, m (length term unconfirmed) |
| Avionics | $10\,m_0^{0.361}$ | same |
| Payload fairing | $4.95\,A^{1.15}$ | $A$ fairing surface, m² |
| Wound composite gas bottle | $115.3\,V+3$ | $V$ gas volume, m³ |
| Titanium gas bottle | $299.8\,V+2$ | same |
| Small bare liquid tank | $27.34\,V+2$ | $V$ liquid volume, m³ |
| Solid motor case | $0.135\,m_p$ | $m_p$ propellant, kg |

One weak spot is known: the S-IC thrust structure weighed about 24 tons [5] and the relationship gives 8.6 t. The published coefficient is kept, since changing it to match one stage would be tuning (STR-Q5). Feed lines and pressurization hardware outside document 02 have no relationship here, which helps explain why the blind tests come out light.

**Growth.** The relationships give the mass of a simple finished design, and real programs grow. A new design therefore shows its basic mass and a predicted mass, which adds a growth allowance to everything but engines: 15% at concept, 10% when all parts are chosen, 5% after the first full-scale test and 0% after the first unit is weighed (Tuned, unconfirmed against the industry standard AIAA S-120). Performance is planned on predicted mass. The vehicle is built at basic mass times $1+\max(0,g)$, where $g$ is a normal draw with mean 60% and standard deviation 40% of the 15% concept allowance (Tuned), made once per design. A third of that growth appears in the basic mass at each of the three milestones, so the spread left is always 40% of the allowance left.

**As-built factor.** For a vehicle in the catalog, $f_{ab}=m_{published}/m_{computed}$ scales the shell and secondary masses, not the engines. New designs use 1.

### STR-M4 Mass properties

**F2. Established. No integrated state: everything follows from tank contents, which belong to document 02. About 40 operations per item, 30 items per vehicle, every 10 ms step.**

Each item $i$ has mass $m_i$, center $\mathbf r_i$ and inertia $\mathbf J_i$ about its own center:

$$M=\sum m_i,\quad \mathbf c=\frac1M\sum m_i\mathbf r_i,\quad \mathbf J=\sum\left[\mathbf J_i+m_i\left(d_i^2\mathbf 1-\mathbf d_i\mathbf d_i^T\right)\right],\quad \mathbf d_i=\mathbf r_i-\mathbf c$$

Sums run in fixed item order. A thin cylindrical shell has $J_x=mR^2$ and $J_y=J_z=m(R^2/2+L^2/12)$. A settled liquid column has $J_y=J_z=m(R^2/4+h^2/12)$ and $J_x=0$, because a liquid hardly follows the tank in roll. The sloshing part of the liquid (STR-M9) is taken out of the rigid item and carried as its own moving mass.

Rates $\dot M$, $\dot{\mathbf c}$ and $\dot{\mathbf J}$ in MASS come from the tank mass flows by differentiating the same sums. Rigid-body motion uses $\dot{\mathbf J}$ only for the change in stored geometry. Jet damping belongs to [document 05](05-attitude-guidance-navigation-communication.md).

**Draining.** The surface drops as $\dot h=-\dot m/(\rho\pi R^2)$ in the barrel. In domes, height comes from a table of volume against height with 33 points per tank, interpolated linearly. Without acceleration the liquid's position is undefined, so its center is placed at the tank center, with an uncertainty of half the gas-space length for document 05.

**Shield map.** Radiation dose in [document 08](08-space-weather-and-radiation.md) needs the mass around each crew seat and electronics box. When the design, a stage or a tank level changes (steps of 5%), this model casts 48 fixed rays of equal solid angle from each dose point through the item list, treated as shells, solid cylinders, spheres and boxes. It sums $\rho\,\times$ path length into metal and hydrogen-rich mass (water, polymers, food, propellant). The cost is about 50,000 operations per dose point, run when needed.

### STR-M5 Loads along the vehicle

**F2. Established. No state. About 700 operations per step for 24 stations, every 10 ms.** This model turns forces into the axial force, shear and bending moment at each station.

The vehicle is a row of lumps with mass $m_j$ at position $x_j$ from the tail. External force on each lump, $F_{x,j}$ along the vehicle and $F_{z,j}$ across it, comes from FORCE: thrust at the gimbal station, contact at its fitting, and aerodynamic normal force spread over the segments. Gravity is left out, because it acts on every lump equally and causes no internal load. With $M$ the total mass, $x_c$ the center of mass and $I=\sum m_j(x_j-x_c)^2$:

$$a_x=\frac{\sum F_x}{M},\qquad a_z=\frac{\sum F_z}{M},\qquad \dot\omega=\frac{\sum F_z(x_j-x_c)}{I}$$

$$P_k=\sum_{j\ge k}(m_ja_x-F_{x,j}),\qquad V_k=\sum_{j\ge k}\left[m_j(a_z+\dot\omega(x_j-x_c))-F_{z,j}\right]$$

$$M_k=\sum_{j\ge k}\left[m_j(a_z+\dot\omega(x_j-x_c))-F_{z,j}\right](x_j-x_k)$$

The sums run over everything forward of cut $k$. $P$ is positive in compression. $\dot\omega$ is the angular acceleration. The same is done in the y direction, and the two bending moments combine as $M_b=\sqrt{M_y^2+M_z^2}$. For fast spin, the term $m_j\omega_\perp^2(x_j-x_c)$ is subtracted from the axial sum, where $\omega_\perp$ is the turn rate across the axis.

Two details matter. Liquid pushes on the lower dome of its tank, so for $P$ its mass sits at that dome, while for $V$ and $M_b$ it is spread along the wetted barrel. Each strap-on booster is a separate row of lumps that loads the core through its attach points.

**Largest safe angle of attack.** Shear and moment are proportional to normal force, so the present loads give the largest $q\alpha$ that keeps the 1.4 factor at every station:

$$(q\alpha)_{safe}=q\alpha\;\min_k\frac{\min\left[\dfrac{N_{cr}+N_p}{1.4}-N_P,\;\dfrac{F_{tu}t}{1.4}-N_p+N_P\right]}{M_b/(\pi R^2)},\qquad N_P=\frac{P}{2\pi R},\quad N_p=\frac{(p-p_a)R}{2}$$

$N_{cr}=0.605\,\gamma E\bar t^2/R$ is the buckling line load. $M_b$ here is the rigid moment. When $q\alpha$ is below 100 Pa rad, both $q\alpha$ and $M_b$ in the formula are taken at an angle of attack of 0.1 rad, using document 04's force slopes. The player sees $(q\alpha)_{safe}$ and the autopilot limits to it.

Flexing adds to the rigid answer. With $\hat M_i(x)$ the moment per unit of modal displacement (STR-M8), $q_i$ the displacement and $f_i$ the modal force:

$$M_b(x,t)=M_{rigid}(x,t)+\sum_i\hat M_i(x)\left(q_i-\frac{f_i}{\omega_i^2}\right)$$

In a steady state the bracket is zero, so nothing is counted twice.

### STR-M6 Margins

**F2. Established limits with Tuned scatter. No state apart from permanent strain. About 60 operations per station.** At each station the peak wall loads are

$$N_c=\frac{P}{2\pi R}+\frac{M_b}{\pi R^2}-\frac{(p-p_a)R}{2},\qquad N_t=-\frac{P}{2\pi R}+\frac{M_b}{\pi R^2}+\frac{(p-p_a)R}{2},\qquad N_\theta=(p-p_a)R$$

where $p$ is the pressure at that depth in the tank. In dry sections the pressure terms are zero. A margin of zero means failure, and a station flown exactly at its design loads shows 0.4 or more.

| Margin | Expression | What happens at zero |
|---|---|---|
| Buckling, when $N_c>0$ | $0.605\,\gamma E(T)\bar t^2/(RN_c)-1$, with $\gamma$ = 1 for stiffened walls | Collapse of the section |
| Rupture | $F_{tu}(T)\,t/\max(N_\theta,N_t)-1$ | Tank bursts |
| Yield | $F_{ty}(T)/\sigma_v-1$, with $\sigma_v^2=\sigma_x^2-\sigma_x\sigma_\theta+\sigma_\theta^2$ and $\sigma_\theta=N_\theta/t$. The worse of $\sigma_x=N_t/\bar t$ and $\sigma_x=-N_c/\bar t$ counts | Permanent strain, HEALTH falls |
| Outside pressure | $p_{cr}/(p_a-p)-1$ when $p_a>p$, with $p_{cr}=0.69\,E\,(\bar t/R)^{5/2}R/L$ ($L$ barrel length; 0.75 of the classical value, unconfirmed) | Tank crushed, for example by vent failure on descent |
| Fitting | rated load over applied load, minus 1 | Joint, strut or adapter fails |

Strengths follow the wall temperature from HEAT, so a hot stage is weaker until it cools. Internal pressure also raises $\gamma$, by up to about 0.2 (unconfirmed). That bonus is ignored, which is conservative.

**True strength.** Displays and scripts use the allowables above. The simulation multiplies each allowable by a true factor and breaks the part when the resulting true margin reaches zero. The factors are normal draws, fixed when the part is built and cut off at three standard deviations:

| Factor on | Mean | Standard deviation | Split |
|---|---|---|---|
| $F_{tu}$ and $F_{ty}$ | 1.09 | 3.5% of the mean | 2.0% shared by every unit of the design, 2.9% for the part alone |
| Buckling load, plain skin | 1.54 | 15% | same proportions |
| Buckling load, stiffened | 1.23 | 8% | same proportions |

The means follow from the spreads, because an allowable is by definition a 1% lower bound. The spreads are Tuned, and the one for metal agrees with the 8% gap to NIST's measured 2219. The shared part means that breaking one article on purpose teaches something about the rest. Workmanship from [document 10](10-failures-and-reliability.md) multiplies the factors. A tank that passed its proof test cannot have a true burst pressure below 1.05 times its rated pressure.

### STR-M7 Breakup

**F2. Tuned within conservation laws. Runs only when a true margin reaches zero.**

```mermaid
stateDiagram-v2
    [*] --> Intact
    Intact --> Bent: true yield margin below 0
    Bent --> Intact: repaired
    Intact --> Cut: rupture, collapse or fitting margin below 0
    Bent --> Cut: rupture, collapse or fitting margin below 0
    Cut --> Released: a tank wall was opened
    Cut --> Pieces: dry section or fitting
    Released --> Pieces: liquid leaves as a cloud
    Pieces --> Intact: each piece becomes a vehicle with its own loads
```

1. **Cut.** The vehicle splits at the failed station. A failed fitting frees what it held. The step continues with both parts, and their loads are computed again in the next step, so a second break has its own cause.
2. **Conserve.** Each piece keeps the spin $\boldsymbol\omega$ and the local velocity $\mathbf v_i=\mathbf v+\boldsymbol\omega\times(\mathbf r_i-\mathbf c)$. Because the partition is rigid, mass, linear and angular momentum are conserved exactly. Stored bending energy is dropped and logged.
3. **Rupture thrust.** A tank that loses an end is pushed by its own pressure. The force is $F=(p-p_a)A_{open}$ on the closed end, falling as $e^{-\tau/\tau_b}$ with $\tau_b=V_g/(0.58\,a_gA_{open})$, where $V_g$ is gas volume and $a_g$ the speed of sound in the gas. The released fluid carries the opposite momentum.
4. **Release.** Liquid leaves an opened tank as a cloud object with the tank's velocity. It vaporizes and spreads under document 04. If fuel and oxidizer clouds overlap within 2 s of release, a fire or explosion event goes to [document 10](10-failures-and-reliability.md) with both masses.
5. **Limit.** One breakup keeps at most 12 pieces, chosen by mass. The rest are summed into up to 3 debris classes, each with one mass, a mean mass-to-drag ratio and a spread in velocity. The classes carry whatever momentum the kept pieces do not.

Step 3 is checked against published data on the loss of Challenger. The Presidential Commission's report describes the hydrogen tank's lower dome failing, a sudden forward thrust from the released pressure, and the orbiter then breaking up under severe aerodynamic loads [6]. It puts the thrust at about 2.8 million lbf (the digit is hard to read in the scan, so unconfirmed). The rule gives 2.67 million lbf. The game contains no recreation of the accident.

A skin can also tear off alone. Skylab's meteoroid shield did so in 1973, about 63 s after launch near Mach 1, because pressure trapped in a tunnel under it lifted its forward end [13]. Every external panel, fairing and shield therefore has a venting rating: $\Delta p=p_{under}-p_{local}$ from [document 04](04-aerodynamics-atmospheres-entry.md) against its rated value, 7 kPa by default (Tuned).

### STR-M8 Bending and axial modes

**F2. Established. State: 12 values per vehicle (three modes, two directions, displacement and rate). About 500 operations per 10 ms step. Shapes are computed at design time.**

**At design time** the vehicle is a free-free beam of 1 m elements. Each element of length $L$ has bending stiffness $EI=E\pi R^3\bar t$, shear stiffness $GA=\pi R\bar tE/2.6$ and mass per length $\mu$, including liquids. With $\Phi=12EI/(GA\,L^2)$, the stiffness matrix for the end displacements and slopes $(w_1,\theta_1,w_2,\theta_2)$ is

$$\mathbf K_e=\frac{EI}{L^3(1+\Phi)}\begin{bmatrix}12&6L&-12&6L\\6L&(4+\Phi)L^2&-6L&(2-\Phi)L^2\\-12&-6L&12&-6L\\6L&(2-\Phi)L^2&-6L&(4+\Phi)L^2\end{bmatrix}$$

and the mass matrix is the standard cubic one, $\frac{\mu L}{420}$ times $[156,22L,54,-13L;\;22L,4L^2,13L,-3L^2;\;54,13L,156,-22L;\;-13L,-3L^2,-22L,4L^2]$. Strap-on boosters are parallel beams tied to the core by stiff links at their attach points. The symmetric eigenproblem is solved with cyclic Jacobi rotations, always 12 sweeps, so the result repeats exactly. The two rigid modes are discarded. Shapes are scaled to unit generalized mass, so $\mathbf w_i^T\mathbf M\mathbf w_i=1$ kg.

This is done for every stacking configuration at nine propellant levels. Liquid moves with the beam sideways except for its slosh mass, which is left out of $\mu$. Stored per mode: frequency, displacement and slope at the engine gimbal, at each sensor and at each station, and the moment shape $\hat M_i=EI\,w_i''$. In flight these are interpolated linearly in burned fraction, with signs matched so that neighboring shapes have a positive product.

**In flight** each mode obeys $\ddot q_i+2\zeta_i\omega_i\dot q_i+\omega_i^2q_i=f_i$ with $f_i=\sum_jF_{z,j}w_i(x_j)$. Holding $f_i$ over a step $h$, the update is exact for any frequency:

$$q_s=\frac{f}{\omega^2},\quad a=q-q_s,\quad b=\frac{\dot q+\zeta\omega a}{\omega_d},\quad \omega_d=\omega\sqrt{1-\zeta^2}$$
$$q'=q_s+e^{-\zeta\omega h}(a\cos\omega_dh+b\sin\omega_dh)$$
$$\dot q'=e^{-\zeta\omega h}\left[-\zeta\omega(a\cos\omega_dh+b\sin\omega_dh)+\omega_d(b\cos\omega_dh-a\sin\omega_dh)\right]$$

Damping ratios are 0.008, 0.011 and 0.012 for modes 1 to 3, measured on NASA's 1/40-scale Saturn V model [7]. Document 05 reads the slope at each gyro as an extra measured angle, so a badly placed sensor can make an autopilot shake the vehicle. Modes above 10 Hz are not carried.

**Axial modes** are needed only for pogo. The vehicle is a rod with stiffness $2\pi RE\bar t/L$ per section. The wall of a tank stretches like a balloon when the liquid column bounces, so pressure waves travel slowly, at $c=\sqrt{Et/(2\rho R)}$. The column then acts as a mass $m_1=8m/\pi^2$ on a spring $m_1(\pi c/2h)^2$, with the other 19% fixed to the tank bottom. With the published S-IC wall gauges this gives 3.35 and 4.67 Hz for a full Saturn V. The full-scale vibration test found 3.75 and 4.46 Hz [11].

### STR-M9 Slosh

**F2. Established. State: 4 values per tank (two directions, displacement and rate), at most 6 tanks. About 40 operations per tank, every 20 ms.** For an upright cylinder with liquid depth $h$ under axial acceleration $a$, with $\xi=1.8412$ and $\tau=\tanh(\xi h/R)$ [8]:

$$\omega=\sqrt{\frac{\xi a}{R}\tau},\qquad \frac{m_1}{m}=\frac{2\tau R}{\xi(\xi^2-1)h}=0.4545\,\frac{R\tau}{h},\qquad \ell_p=\frac{R}{\xi\tau}$$

$m_1$ is the sloshing mass, a pendulum of length $\ell_p$. Its rest height above the tank bottom is $h-\frac{2R}{\xi}\tanh\frac{\xi h}{2R}$. (Frequency and roots are from [8]; mass, length and height follow from the pressure of the first wave on wall and bottom, and STR-V12 checks them by integration.) The remaining $m_0=m-m_1$ is fixed at the height that keeps the liquid's center at $h/2$. In the domes, $R$ is the radius of the liquid surface and $h$ is the depth of a cylinder with that radius and the same volume.

Accelerations here are what an accelerometer in the tank would read, so gravity is left out: $a$ along the axis and $a_y$ sideways at the rest height, including the vehicle's turning. With $y$ the slosh mass's sideways displacement from the tank axis, $\ddot y+2\zeta\omega\dot y+\omega^2y=-a_y$, and the tank feels the force $F=m_1(\omega^2y+2\zeta\omega\dot y)$ at the rest height plus the moment $m_1ay$ of the shifted weight. The update is that of STR-M8. The force depends on position and rate, not on acceleration, so using it one step late in the rigid-body equations is stable for $\omega h_{step}<0.1$. Wave height at the wall is $\eta=\frac{2\xi\tau}{\xi^2-1}\,y=1.54\,\tau y$, which document 02 also reads.

**Damping.** A smooth wall gives $\zeta=0.79\,Re^{-1/2}$ for deep liquid, with $Re=\sqrt{aR^3}/\nu_l$ and $\nu_l$ the kinematic viscosity (m²/s) [8]. For the S-IC oxygen tank this is 0.005%, a decay time of 2.6 hours. A ring baffle of width $w$ at depth $d$ below the surface adds, for wave height $\eta$ at the wall (Miles' equation as given in NASA slosh reports, coefficients unconfirmed):

$$\zeta_b=2.83\,e^{-4.60d/R}\left[\frac wR\left(2-\frac wR\right)\right]^{3/2}\sqrt{\frac{\eta}{R}}$$

A 0.5 m ring half a meter below the surface of the S-IC oxygen tank gives 4.7% at a wave of 0.1 $R$. Each ring weighs $2\pi Rw\,t\rho_m$ with $t$ = 1.6 mm, and the player chooses the number and spacing.

**Limits.** The formulas hold to $\eta=0.1R$ [8]. Above that, $\eta$ is capped at 0.25 $R$ by adding damping (Tuned), the event is logged as a breaking wave, and gas may reach the outlet, which document 02 decides. The model needs settled liquid. When $\rho aR^2/\sigma_s$ (the Bond number, with $\sigma_s$ the surface tension in N/m) falls below 10, or acceleration turns aft, slosh ends by the capture rule in section 4.

### STR-M10 Pogo

**F1 at design time. Established method, Tuned pump data. No state while stable, 1 value (oscillation amplitude) while unstable.** Pogo is a loop: the structure bounces, the bounce changes pressure in the feed line, thrust follows, and the bounce grows. The model couples one axial mode ($\omega_s$, $\zeta_s$, generalized mass $M_g$) with one feed line ($\omega_h$, $\zeta_h$):

$$\ddot q+2\zeta_s\omega_s\dot q+\omega_s^2q=\frac{\phi_eK_T}{M_g}p,\qquad \ddot p+2\zeta_h\omega_h\dot p+\omega_h^2p=\omega_h^2B\ddot q,\qquad B=\rho(h\phi_t+\ell_f\phi_e)$$

$p$ is inlet pressure oscillation (Pa), $K_T$ thrust change per pascal of inlet pressure (m²), $\phi_e$ and $\phi_t$ the mode shape at the engine and tank bottom, $h$ liquid depth and $\ell_f$ feed line length. The feed line frequency is $\omega_h=\sqrt{A_f/(\ell_fC)}$ with line area $A_f$ and compliance $C=\rho V_b/p_b$ (kg/Pa) from the gas volume $V_b$ at the pump inlet or in an accumulator at pressure $p_b$. With $c_s=2\zeta_s\omega_s$ and $c_h=2\zeta_h\omega_h$, the Routh test gives the largest stable loop gain in closed form:

$$g=\frac{\phi_eK_TB}{M_g},\qquad g_{crit}=\frac1{\omega_h^2}\left[\omega_s^2+\omega_h^2+c_sc_h-\frac{c_s\omega_h^2+c_h\omega_s^2}{c_s+c_h}-\frac{(c_s+c_h)\,\omega_s^2\omega_h^2}{c_s\omega_h^2+c_h\omega_s^2}\right]$$

When the two frequencies meet, $g_{crit}=4\zeta_s\zeta_h$, which is tiny. The indicator shown to the player is $20\log_{10}(g_{crit}/g)$, checked for the first four axial modes and every feed line at nine propellant levels. Green is above 6 dB (customary, unconfirmed).

Document 02 gives $K_T$: raising inlet pressure by 5% of chamber pressure raises flow by 2.2%, so $K_T=0.44\,T/p_c$ per engine. An example for the S-IC oxygen side uses $\phi_e$ = 1, $\phi_t$ = 0.9, $h$ = 4 m, $\ell_f$ = 13 m, $M_g$ = 400 t, $\zeta_s$ = 0.01 and $\zeta_h$ = 0.05, all unconfirmed. The loop gain is 0.10.

| Line frequency over structure frequency | $g_{crit}$ | Margin |
|---|---|---|
| 1.0, no accumulator | 0.0020 | −34 dB, unstable |
| 0.4, gas added at the pump inlet | 1.37 | +22 dB, stable |

This is why gas-filled accumulators cure pogo.

If the margin is negative in flight, amplitude $A$ (m/s² at the engines) grows as $\dot A=\sigma_rA$ from a floor of 0.01 $g_0$, with $\sigma_r=\tfrac12\omega_s\left[\sqrt{g\,}-\sqrt{g_{crit}}\right]$ capped at 1/s and $A$ limited to 3 $g_0$ (Tuned). $A$ adds to axial load, crew vibration and fatigue. Because only the envelope is carried, no small step is needed even at 30 Hz.

### STR-M11 Launch acoustics and vibration

**F1. Established. No state. About 20 operations per zone, once per second.** The total sound power of the exhaust follows the approach of NASA SP-8072 [9]:

$$W=\tfrac12\,\eta\,F\,u_e,\qquad L_W=10\log_{10}\frac{W}{10^{-12}\ \mathrm W},\qquad L_p=L_W-10\log_{10}(4\pi r^2)+3-\Delta_w$$

$L_W$ is sound power level and $L_p$ sound pressure level. $F$ is thrust (N), $u_e$ exhaust speed (m/s), $\eta$ = 0.005 the acoustic efficiency (unconfirmed) and $r$ the distance (m) from the source to the vehicle zone or bystander. The 3 dB is ground reflection while the plume meets the pad, and is zero once the nozzle is 40 exit diameters up. $\Delta_w$ is the benefit of a water deluge, 0 to 8 dB (Tuned). The source is placed 10 nozzle diameters down the deflected plume (Tuned). For the Saturn V, $L_W$ is 203.4 dB, or 217 MW of sound. At 60 m in the open that is 157 dB.

In flight the noise comes from the air rushing past. Its pressure is $p_{rms}=0.006\,q$ under smooth flow and $0.03\,q$ (both Tuned) behind steps and flares and near shocks between Mach 0.7 and 1.4. At $q$ = 35 kPa that is 140 and 154 dB, relative to 20 µPa. The larger of launch and flight noise applies in each zone.

Each zone has a qualified level. The default is 145 dB outside and 140 dB inside a fairing, whose wall and blankets take off 12 dB (Tuned). Random vibration of a mounted part follows Miles' equation, $g_{rms}=\sqrt{\tfrac{\pi}{2}f_nQ\,W_g(f_n)}$, with $f_n$ its natural frequency, $Q$ = 10 and $W_g$ the base acceleration spectrum in g²/Hz. The default spectrum is 0.04 g²/Hz at 145 dB, scaled by 10 for every 10 dB (Tuned). Document 10 takes three times $g_{rms}$ as the peak load on the part and the time spent as fatigue exposure.

### STR-M12 Staging and separation

**F2. Established. State: 2 rigid bodies until clear, each owned by document 01. About 100 operations per 10 ms step.** Bolts or a cutting charge free the joint at one instant. After that, springs, pushers, retro rockets or the upper engine act as ordinary forces on two bodies. Springs with stored energy $E_s$ give a relative speed of $\sqrt{2E_s/\mu_r}$, with reduced mass $\mu_r=m_1m_2/(m_1+m_2)$. If energy is uneven by a fraction $\epsilon$ across a ring of radius $R$, each body also picks up a turn rate $\epsilon JR/(2I)$, where $J$ is the total impulse (N s) and $I$ its pitch inertia. Default $\epsilon$ is a random draw with a standard deviation of 5% (Tuned).

While the engine nozzle is still inside the interstage, the code tests clearance every step: the sideways gap at the rim is the starting gap minus lateral drift minus relative tilt times the remaining overlap. A negative gap is a contact event, passed to the contact model of document 09 in the local frame.

Residual thrust from the spent stage can push it back into the upper one. The relative acceleration, positive when the stages part, is

$$a_{rel}=\frac{F_{upper}+F_{springs}}{m_2}-\frac{F_{tail}-F_{retro}-F_{springs}}{m_1}$$

plus the drag difference from document 04. Subscript 1 is the spent stage and 2 the departing one. The planner predicts it before launch with the engine tail-off curve of document 02 and warns if it turns negative within 5 s of release. The Saturn V fired eight retro rockets of 88,600 lbf for 0.667 s on the spent first stage [5]. On about 167 t (unconfirmed) that is 12.6 m/s.

Hot staging applies the upper engine's plume to the lower stage's top as pressure $p_e(R_e/r)^2$, with $p_e$ and $R_e$ the nozzle exit pressure and radius and $r$ the distance, and heat from document 02's exhaust data. The lower dome must be sized for it as a load case.

### STR-M13 Fatigue and reuse

**F1. Established method. State: 2 values per station (damage and permanent strain). About 20 operations per station per step while stress is changing, 100 per vehicle in Coast.** Damage $D$ runs from 0 at manufacture to 1 at expected failure. Miner's rule adds the damage of each load cycle:

$$D=\sum\frac{1}{N_f},\qquad N_f=\tfrac12\left(\frac{K_f\,\sigma_{ar}}{\sigma'_f}\right)^{1/b_f},\qquad \sigma_{ar}=\sqrt{\sigma_{max}\sigma_a}$$

$\sigma_a$ is half the stress range, $\sigma_{max}$ the peak, $\sigma'_f$ and $b_f$ the material's fatigue constants from STR-M1, and $K_f$ the detail factor: 1.0 smooth, 2.0 for machined skins with welds and fittings (Tuned), 3.0 for poor repairs. Compression-only cycles do no damage. ($\sigma'_f$ applies to one reversal, hence the ½ for full cycles.)

Cycles come from two sources. Slow cycles, such as filling, pressurizing, burning and landing, are counted from the turning points of each station's stress with the four-point rainflow rule, using a fixed stack of 16 values. Vibration at a known frequency $f_0$ (Hz) with standard deviation $\sigma_{rms}$ has a closed form for random narrow-band stress about zero mean:

$$\dot D=\frac{f_0}{C_f}\left(\sqrt2\,\sigma_{rms}\right)^{m}\Gamma\!\left(1+\frac m2\right),\qquad m=-\frac1{b_f},\qquad C_f=\tfrac12\left(\frac{\sigma'_f}{K_f}\right)^{m}$$

With the constants above, a 2219 tank cycled from empty to its limit stress of 310 MPa ($F_{tu}/1.4$) with $K_f$ = 2 fails after about 42 cycles, a rated life of 11 flights. At 70% of that stress it lasts 4,700 cycles, a rated life of nearly 1,200 flights. The player therefore buys reuse with wall thickness.

NASA requires a life factor of 4 for well-known materials [1], so the rated life shown to the player is one quarter of the calculated life. The true life is a log-normal draw, fixed when the part is built, around the calculated life with a spread of a factor of 1.6 (Tuned). Inspection reads $D$ with an error that document 10 owns. Strength does not fall with $D$ until 0.8, then falls linearly to 70% at 1 (Tuned), so a worn stage breaks at an ordinary load.

### STR-M14 Pressure cabins

**F2 at design time. Established.** Cabins use STR-M2 with the factors for crewed modules in NASA-STD-5001B: 2.0 on ultimate and 1.65 on yield for internal pressure, 1.5 on proof [1]. At one atmosphere a 2219 shell of 2.2 m radius needs only 1.03 mm for strength. Real modules use several times that, because launch loads, handling, welding and debris protection govern. The game therefore sets a floor of 3.2 mm (Tuned) on crewed pressure shells. Each hatch, window and docking port adds its own mass plus a reinforcement of 1.5 times the mass of the wall it replaces (Tuned). The shell must also survive an inward pressure of 5 kPa with a factor of 1.5 (Tuned), checked with $p_{cr}$ in STR-M6. Meteoroid shields belong to documents 08 and 10.

Leak area after damage is passed to document 07 through HEALTH. A hole longer than $\ell_{cr}=\frac{2}{\pi}\left(K_{Ic}/\sigma_\theta\right)^2$, with $K_{Ic}$ the fracture toughness (28 MPa√m for 2219-T87 [14]), grows without stopping and the cabin bursts. At one atmosphere and 3.2 mm the hoop stress is 70 MPa and this length is 0.10 m, so ordinary punctures leak rather than burst.

### STR-M15 Trusses, large structures and rotating habitats

**F1. Established mechanics on Studied technology. State: 4 values per structure (two bending modes as amplitude and rate). About 100 operations per second in Live.** Large orbital structures are sized by stiffness more than strength.

**Trusses.** A square truss of bay $b$ with four longerons of area $A_l$ has $EI=EA_lb^2$. Its longerons buckle between joints at $\pi^2EI_l/b^2$, with $I_l$ the longeron's own second moment of area. Diagonals and joints add 60% to longeron mass (Tuned). The first free-free frequency is

$$f_1=\frac{22.37}{2\pi\ell^2}\sqrt{\frac{EI}{\mu}}$$

with $\ell$ the length (m) and $\mu$ the mass per length (kg/m).

A 100 m truss with 5 m bays, composite longerons of 1,000 mm² ($E$ = 100 GPa along the fibers, unconfirmed) and 200 kg/m of equipment comes to 1.23 Hz. At 400 m the same truss is at 0.08 Hz. Document 05 must keep its control bandwidth below a fifth of $f_1$. Thrust, docking and reboost are limited so that the bending moment stays below $M_{crit}/1.4$. Two longerons share the compression, so $M_{crit}=2\pi^2EI_l/b$. A uniform truss of mass $m$ pushed at its middle with acceleration $a$ sees $M=ma\ell/8$.

**Rotating habitats (Studied).** The floor of a wheel of radius $R_h$ turning at $\Omega$ feels $\Omega^2R_h$. A rim carrying $w$ kg per meter pulls on the hoop with a tension $w\Omega^2R_h^2$, and the rim must also carry its own weight. For a torus of tube radius $r$, internal pressure $p$, floor acceleration $a_f=\Omega^2R_h$ and working stress $\sigma_w$:

$$A_{hoop}=\frac{wa_fR_h+p\pi r^2}{\sigma_w-\rho_ma_fR_h},\qquad A_{tube}=\frac{2\pi r^2p}{\sigma_w},\qquad m_{shell}=1.8\cdot2\pi R_h\,\rho_m\max(A_{hoop},A_{tube})$$

The larger area governs because the same skin carries both directions. The denominator sets a hard limit: at 1 g a free ring cannot exceed $\sigma_w/(\rho_mg_0)$, which is 7.6 km for aluminum at 200 MPa and 51 km for carbon composite at 800 MPa. With the inputs of NASA's 1975 torus study [20] (830 m radius, 65 m tube, aluminum at 200 MPa, 530,000 t inside) and half an atmosphere of pressure (unconfirmed), ring tension governs with 8.5 m² of skin and the shell weighs 215,000 t. The study's own structural mass could not be read, so this is a worked number and not a check. Spin imbalance moves the axis by the offset of the center of mass, and wobble belongs to document 05 through the inertia tensor.

**Starships (Speculative).** Ships in [document 12](12-advanced-propulsion-and-deep-space.md) use the same truss, tank and ring rules. No composite larger than a launch vehicle tank has been flown, so working stresses above 300 MPa in structures over 50 m carry the Speculative status.

### STR-M16 Docking and berthing limits

**Established limits; contact forces come from document 09.** Ports are rated by the International Docking System Standard [10]:

| Quantity | Soft capture | Hard mate, station | Hard mate, beyond low Earth orbit |
|---|---|---|---|
| Compression | 3.5 kN steady, 6.5 kN for up to 0.1 s | 17.7 kN | 300 kN |
| Tension | 3.9 kN | 17.7 kN | 100 kN |
| Shear | 3.2 kN | 16.7 kN | 10 kN |
| Torsion | 1.5 kN m | 15 kN m | 15 kN m |
| Bending | 2.8 kN m | 68.7 kN m | 40 kN m |

Allowed contact is 0.05 to 0.10 m/s closing, 0.04 m/s sideways, 0.20°/s of turn, 0.10 m and 4° of misalignment [10]. A docked stack is one row of lumps in STR-M5 with the port as a fitting, so an engine burn while docked is limited by the port's compression and bending rating. The 300 kN rating is what allows a mated crew ship and lander to thrust together.

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Everything, at the steps in section 6 |
| Coast | Mass properties when a tank's content changes by 0.1% of its load or an event moves mass. No modes, no slosh. Loads only from declared events: docking, spin, pressure, thruster pulses. Thermal and pressure cycles are counted at each eclipse edge and fill |
| Campaign | Same as Coast, once per ledger step. Damage from thermal and pressure cycles is added as cycles per orbit times damage per cycle. Rotating habitats and settled structures are checked when their mass, spin or pressure changes |

**Leaving Live.** The foundations require bending and slosh to have decayed. In a tank without baffles that takes hours, so both end by a capture rule instead:

1. The rule is allowed when thrust is off, peak modal stress is below 1% of its allowable, and the slosh wave is below 0.1 $R$. Otherwise the vehicle stays in Live for up to 120 s of simulation time while document 05 damps the motion. After that the capture happens anyway and is logged.
2. The slosh masses stop relative to the tank. The new common velocity is $\mathbf v'=(M_r\mathbf v_r+\sum m_1\mathbf v_1)/M$, where $M_r$ and $\mathbf v_r$ are the rigid part's mass and velocity, and the turn rate follows from total angular momentum about the new center of mass, solved with the new inertia tensor.
3. The kinetic energy lost and the remaining bending energy go to the propellant as heat through HEAT. Mass, linear momentum, angular momentum and energy all balance.

**Returning to Live.** Modes start at $q=f/\omega^2$ and zero rate, slosh starts at rest, and both take shape from the propellant level at that moment.

**Staging and docking** change the lump table. The new configuration's mode table is loaded, modes start at their static deflection under the loads of that instant, and slosh masses keep their position and velocity.

**Random draws.** As-built strength and life are keyed by campaign seed, process and serial number, and growth and the shared strength offset by campaign seed, process and design number. No draw is made in flight.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | outside pressure and density, gravity for display only | |
| FORCE | every source with its point of application. From document 04, normal force and its slope per radian for each body segment, and local pressure under and over each panel | slosh force and moment at each hinge, separation forces |
| FLUID | mass, temperature and gas pressure of each tank, cabin pressure | |
| HEAT | wall temperature at each station | dissipated slosh and bending energy |
| HEALTH | workmanship and repair factors | damage $D$, permanent strain, leak area |
| COMMAND | release commands | |
| MASS | | mass, center, inertia and rates, slosh parameters and states, bending frequencies, shapes at gimbals, sensors and segments |
| LOAD | | at each station: axial force, shear, moment, pressure, temperature and the margins of STR-M6. Per fitting: identifier, load and margin. Per vehicle: largest safe $q\alpha$ and turn rate, pogo margin, noise level per zone, seat acceleration (rigid body, at the 1 ms contact step during landing and docking) |
| Shield map | | areal density in 48 directions per dose point, for document 08. No packet carries it today |

Order inside a step: MASS first, then forces, then loads and margins, then modes and slosh advance, then breakup.

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Mass properties, 30 items | 0 | 1,200 | 10 ms |
| Station loads and margins, 24 stations | 0 | 2,700, with 24 square roots | 10 ms |
| Bending, 3 modes, 2 directions | 12 | 500, no transcendental functions while the step and table cell stay the same | 10 ms |
| Slosh, per tank | 4 | 40 | 20 ms |
| Damage and permanent strain, 24 stations | 48, plus 384 for the rainflow stacks | 500, with 24 powers when a cycle closes | 10 ms |
| Pogo while unstable | 1 | 20 | 10 ms |
| As-built factors, 24 stations | 48, constant | 0 | |
| **Vehicle in Live, 4 tanks** | **77 changing in every step, 432 slow or constant** | **about 5,000** | |
| Vehicle in Coast | 0 | 100 per event | |
| Large structure or habitat | 4 | 100 | 1 s, 10 ms while docking or thrusting |
| Design-time sizing and mode table, per stacking configuration | about 1,700 stored | 0.2 billion, once | |

Four vehicles in Live need about 2 million operations per second, which is negligible. The design-time eigenproblem takes a fraction of a second and belongs on a background thread. For a background fleet, one stored mode table serves every copy of the same vehicle.

Sums over lumps run in fixed order. Fixed iteration counts are 12 for the knockdown pass, 12 Jacobi sweeps and 16 rainflow entries. Functions needed from the shared math library are sine, cosine, exponential, logarithm, power, hyperbolic tangent, inverse hyperbolic tangent and gamma. The gamma function is evaluated once per material at design time.

## 7. Limits handed to document 10

| Quantity | Limit | Effect past the limit |
|---|---|---|
| True rupture margin per station | 0 | Tank opens, vehicle cut there |
| True buckling margin per station | 0 | Section collapses, vehicle cut there. With tank pressure restored within 0.1 s a pressure-stabilized tank survives with permanent strain (Tuned) |
| True yield margin per station | 0 | Permanent strain, condition falls by 0.1 per 0.1% strain (Tuned) |
| Fitting margin (engine mount, strut, adapter, port) | 0 | The attached part is released |
| Damage $D$ | 0.8, 1 | Strength starts to fall, expected failure |
| Pressure in a pressure-stabilized tank | $p_{min}$ from its sizing, STR-M2 | Buckling margin drops at once |
| Wall temperature | use limit in STR-M1 | Strength permanently reduced to the overheated fraction |
| Venting difference on a panel or shield | rated $\Delta p$, default 7 kPa (Tuned) | Panel tears off and becomes debris |
| Slosh wave height | 0.25 $R$ | Breaking wave, possible gas at the outlet |
| Pogo margin | 0 dB | Growing oscillation, extra load, engine cutoff trip |
| Noise level in a zone | qualified level, default 145 dB outside and 140 dB in the fairing | Vibration-driven part failures scale with exposure |
| Clearance at separation | 0 | Contact between stages |
| Port loads | table in STR-M16 | Latch or seal failure |
| Turn rate of a vehicle or habitat | lowest of the station margins with $\omega_\perp^2$ in STR-M5, or the hoop margin in STR-M15 | Tension failure at the worst station |
| Outside pressure above tank pressure | $p_{cr}$ in STR-M6 | Tank crushed |

## 8. Validation

[checks/check_03_structures.py](checks/check_03_structures.py) makes 44 comparisons in under 10 seconds. 35 pass and 9 miss. No tolerance was widened after a result was seen. The analytic cases use tolerances looser than the foundations' 10⁻⁶ where the check itself is a coarse numerical sum.

| Case | Kind | What is compared | Computed | Published or exact | Error | Tolerance | Result |
|---|---|---|---|---|---|---|---|
| STR-V1 | Analytic | uniform free-free beam, mode 1 | 3.561 Hz | 3.561 Hz | +0.0000% | 10⁻⁴ | PASS |
| STR-V1 | Analytic | uniform free-free beam, mode 2 | 9.816 Hz | 9.816 Hz | +0.0001% | 10⁻⁴ | PASS |
| STR-V1 | Analytic | uniform free-free beam, mode 3 | 19.24 Hz | 19.24 Hz | +0.0004% | 10⁻⁴ | PASS |
| STR-V2 | Analytic | modal update, 10 Hz, 1000 steps of 10 ms | 0.0007585 m | 0.0007585 m | < 10⁻⁹ | 10⁻⁹ | PASS |
| STR-V3 | Analytic | peak moment of a beam pushed at the nose | 1,472 N m | 1,481 N m | −0.6% | 1% | PASS |
| STR-V3 | Analytic | its place, distance from the nose over length | 0.335 | 0.3333 | +0.5% | 2% | PASS |
| STR-V4 | Analytic | ten slices of a cylinder, transverse inertia | 1.717 × 10⁶ kg m² | 1.717 × 10⁶ kg m² | < 10⁻⁹ | 10⁻¹² | PASS |
| STR-V4 | Analytic | breakup, linear momentum | 4.003 × 10⁷ kg m/s | 4.003 × 10⁷ kg m/s | < 10⁻⁹ | 10⁻¹² | PASS |
| STR-V4 | Analytic | breakup, angular momentum | 767,733 N m s | 767,733 N m s | < 10⁻⁹ | 10⁻¹² | PASS |
| STR-V5 | Analytic | pogo, largest real part at critical gain, ratio 1.0 | < 10⁻⁹ | 0 | < 10⁻⁹ | 10⁻⁹ | PASS |
| STR-V5 | Analytic | pogo, largest real part at critical gain, ratio 0.4 | < 10⁻⁹ | 0 | < 10⁻⁹ | 10⁻⁹ | PASS |
| STR-V6 | Analytic | fatigue rate, narrow band against rainflow, b = 4 | 640,000 | 635,169 | +0.8% | 10% | PASS |
| STR-V6 | Analytic | fatigue rate, narrow band against rainflow, b = 8 | 3.072 × 10⁷ | 3.003 × 10⁷ | +2.3% | 10% | PASS |
| STR-V7 | Analytic | S-IC intertank smeared wall, course example | 0.459 inch | 0.465 inch | −1.3% | 5% | PASS |
| STR-V8 | Component | S-IC LOX wall gauge, bottom of barrel | 0.2441 inch | 0.254 inch | −3.9% | 10% | PASS |
| STR-V8 | Component | S-IC LOX wall gauge, top of barrel | 0.1334 inch | 0.19 inch | −29.8% | 10% | **MISS** |
| STR-V8 | Component | S-IC RP-1 wall gauge, bottom of barrel | 0.1875 inch | 0.193 inch | −2.8% | 10% | PASS |
| STR-V8 | Component | S-IC RP-1 wall gauge, top of barrel | 0.1502 inch | 0.17 inch | −11.6% | 10% | **MISS** |
| STR-V9 | Component | fleet mean ratio, model over actual | 1.001 | 1 | +0.1% | 10% | PASS |
| STR-V10 | Analytic | bending mode 3, 1 m against 0.5 m elements | 3.622 Hz | 3.621 Hz | +0.0% | 1% | PASS |
| STR-V10 | Component | bending f(empty)/f(85% full), 1/40 model test | 1.162 | 1.112 | +4.5% | 10% | PASS |
| STR-V10 | Component | bending f(50%)/f(85% full), 1/40 model test | 1.046 | 1.03 | +1.5% | 10% | PASS |
| STR-V10 | Component | bending f2/f1 at 85% full, 1/40 model test | 2.051 | 1.82 | +12.7% | 10% | **MISS** |
| STR-V11 | Component | first axial mode, full-scale test | 3.345 Hz | 3.75 Hz | −10.8% | 10% | **MISS** |
| STR-V11 | Component | second axial mode, full-scale test | 4.672 Hz | 4.46 Hz | +4.7% | 10% | PASS |
| STR-V12 | Analytic | slosh mass height, h/R = 1.5 | 1.086 m | 1.086 m | +0.0000% | 10⁻⁴ | PASS |
| STR-V12 | Analytic | slosh masses of all modes, shallow tank, over liquid mass | 1 | 1 | −0.0010% | 10⁻⁴ | PASS |
| STR-V13 | Component | External Tank, mass saved by the 2195 redesign | 5,900 kg | 3,402 kg | +73.4% | 30% | **MISS** |
| STR-V14 | Component | ET hydrogen tank losing its aft dome | 2.667 Mlbf | 2.8 Mlbf | −4.8% | 10% | PASS |
| STR-V15 | Component | blind mean ratio, model over actual | 0.7741 | 1 | −22.6% | 10% | **MISS** |

### Stage dry masses (STR-V9 and STR-V15)

The tolerance is ±30% per stage and ±10% on the average, because NASA's course quotes ±30% for its own top-down tank formula [2].

| Stage | Computed, kg | Published, kg | Error | Source of the mass |
|---|---|---|---|---|
| S-IC | 125,508 | 130,422 | −4% | [15] |
| S-II | 40,807 | 36,158 | +13% | [15] |
| S-IVB | 11,194 | 11,273 | −1% | [15] |
| ET lightweight | 30,464 | 29,937 | +2% | [16][17] |
| ET super light | 24,564 | 26,535 | −7% | [16] |
| SLS core | 80,758 | 85,275 | −5% | [18] |
| Atlas V CCB | 14,517 | 20,743 | −30% **MISS** | [19] |
| Delta IV CBC | 18,774 | 26,760 | −30% | [19] |
| Centaur III | 2,833 | 1,914 | +48% **MISS** | [19] |
| Delta IV 5 m upper | 4,037 | 3,490 | +16% | [19] |
| Ariane 5 EPC (blind) | 12,314 | 14,700 | −16% | [22] |
| Ariane 5 ESC-A (blind) | 3,292 | 4,540 | −27% | [22] |
| H-IIA first (blind) | 8,669 | 13,600 | −36% **MISS** | [21] |
| H-IIA second (blind) | 2,688 | 3,000 | −10% | [21] |

**How far to trust this.** The first ten stages were in view while the model was built. They showed which load cases were missing, and they are why the course's average allowance of 1.80 is used and not its acreage value of 1.54, which would leave them 9% light. Their average error of +0.1% is therefore flattering, although no coefficient was fitted. The last four were first computed after every coefficient was frozen, and came out 23% light on average. Two corrections came later: sourced H-IIA masses replaced provisional ones, which took its first stage from −32% to −36%, and the knockdown was held constant beyond $R/t$ = 1500, which took Centaur from +50% to +48%. Over all fourteen the average is −6%, the root-mean-square error 22% and the worst +48%. Those are the figures to quote.

The scatter has a pattern:

- **Cores built to fly with side boosters** (Atlas V, Delta IV, H-IIA) come out 30 to 36% light. They carry attachment loads that the inputs do not show.
- **Centaur** comes out 48% heavy. The avionics and wiring relationships are too heavy for a 2 t stage, and a balloon tank has fewer frames than the 1.80 allowance assumes.
- The rest are within 28%, and six of the ten development stages are within 13%.

The allowance that would match each stage runs from 0.7 (Centaur) to 3.8 (Atlas V core). For the Saturn stages, both External Tanks and the SLS core it lies between 1.45 and 1.96. Tank pressures, load factors, engine masses and masses carried on top are the usual figures for each vehicle, mostly unconfirmed, and are listed in the script. For the External Tank, half of the oxygen weight is assumed to reach the hydrogen tank, because the boosters lift the rest through the intertank beam.

### Other misses and their reasons

- **STR-V8, top of the S-IC tanks.** The pressure rule predicts the thick lower wall within 4% but makes the upper wall too thin. Compression and the machined stringers set the upper rings. The game's sizing includes compression, but this comparison shows pressure alone.
- **STR-V10, ratio of the second to the first bending frequency.** The computed second mode is 13% high. Real joints and the engine-support structure are softer than a continuous shell, and higher modes feel this most.
- **STR-V11, first axial mode.** 11% low. One spring per liquid column is a crude model of a tank bottom.
- **STR-V13, the External Tank's change of alloy.** The model saves 5.9 t and the real redesign saved 3.4 t. The model scales the 1.80 allowance with every shell, while the real tank kept its fittings and parts of the older alloy (unconfirmed). Players will therefore see about 1.7 times the real benefit from a better alloy. The proposed fix is to compute the 0.80 part of the allowance from the wall that 2219 would have needed. It has not been adopted, because it would be tuned on this one case (STR-Q6).

### Targets, which need the real implementation

| Case | Test | Tolerance |
|---|---|---|
| STR-V20 | Apollo 11 ascent: largest axial load and bending moment, by station and time, against the flight evaluation report [12] | 10% |
| STR-V21 | Saturn V first bending frequency through first-stage flight, in Hz, against full-scale test. No full-scale number was found in a source for this document; the model gives 1.13 Hz full and 1.33 Hz empty | 10% |
| STR-V22 | Slosh frequency and damping with baffles against tank tests in the slosh monograph [8] | 5% and 20% |
| STR-V23 | S-IC and S-II separation: relative speed and clearance against the flight evaluation report [12] | 10% |
| STR-V24 | Falcon 9 first and second stage dry mass, once a figure from the manufacturer is available. Public numbers are third-party estimates, so they are not used here | 30% |
| STR-V25 | Skylab meteoroid shield: a tunnel that cannot vent lifts the shield off at about 63 s, 28,600 ft and Mach 1 [13] | Same cause, time within 10 s |
| STR-V26 | Energy, mass and momentum through Live, Coast and back with a sloshing upper stage | 10⁻⁹ relative |
| STR-V27 | Same run with 10 ms and 5 ms steps: peak bending moment | 1% |

## 9. What is uncertain or speculative

- **Material data are the weakest input.** NIST's measurements support the strength of 2219 and the cold strength of the 2195 family. The other entries marked * need a licensed materials handbook before release.
- **Fatigue lives** depend on the eighth to thirteenth power of stress. A 10% error in stress changes life by a factor of 2 to 4. Rankings between designs are safer than numbers of flights.
- **Pogo** margins depend on gas volume at the pump inlet, which is rarely published. Treat the number as a design warning.
- **Stiffened shells** are sized with a shortcut that has no stiffener spacing. A bad stringer layout cannot be detected.
- **Rotating habitats** are Studied, never built. **Structures over 50 m at more than 300 MPa** and everything used for fusion starships are Speculative.
- **Left out and possibly missed:** panel flutter, wind-induced sway on the pad, thermal bending in sunlight for trusses over about 100 m, and creep during long hot entries.

## 10. Questions for other teams

- **STR-Q1 (04).** Loads need normal force per body segment, about 24 values, and local pressure on each external panel. The FORCE packet has one force per source. Can the aerodynamic source carry both arrays, and the slope of each normal force with angle of attack?
- **STR-Q2 (02).** Propulsion asked who owns the pogo loop. This document does, as an amplitude envelope with no small step. Document 02 supplies thrust gain, pump gas volume and feed line size, and reads back the amplitude. Is a gas volume per pump available?
- **STR-Q3 (05).** Mode data are given with unit generalized mass, and slosh as a mass at a rest height plus the moment of its shifted weight. Does the stability panel include that moment?
- **STR-Q4 (09, 07).** Landing and docking run at 1 ms, loads at 10 ms. Contact forces are averaged over 10 ms for the stations, and the peak of the 1 ms force is kept for fittings. Seat acceleration at 1 ms is rigid-body only, without bending. Is that enough for landing injury?
- **STR-Q5 (validation team).** The published thrust-structure relationship is low by a factor of 2.8 for the S-IC. Is there a second published one to compare?
- **STR-Q6 (executive producer).** Should alloy upgrades be corrected with the External Tank case, giving up that case as a test?
- **STR-Q7 (10).** Answered by document 10: workmanship multiplies the as-built draw and is 1 for a sound part. In return, LOAD now carries an identifier for each fitting, so that a fault can name the part.
- **STR-Q8 (foundations).** Section 4.1 allows Coast only when no fluid transient is settling. Can it also allow the capture rule in section 4 of this document, which conserves momentum and energy?
- **STR-Q9 (06).** Thermal nodes come four around per ring. Loads use the hottest of the four for strength. Are wall temperatures available for every ring that holds a load station?

## 11. Sources

Opened for this document unless noted.

1. NASA, [NASA-STD-5001B with Change 3, Structural Design and Test Factors of Safety for Spaceflight Hardware](https://standards.nasa.gov/sites/default/files/standards/NASA/B-w/CHANGE-3/3/2022-10-24-NASA-STD-5001B-w-Change-3-Approved.pdf), 2022.
2. NASA, [Launch Vehicle Loads and Sizing](https://ntrs.nasa.gov/api/citations/20240002646/downloads/05-LV_Loads_Sizing.pdf), course slides, NTRS 20240002646, 2024.
3. NASA, [Buckling of Thin-Walled Circular Cylinders, NASA/SP-8007 Rev 2](https://ntrs.nasa.gov/api/citations/20205011530/downloads/20205011530%20Rev%202FINALa%201-2023.pdf), NTRS 20205011530. The sections on bending, pressure and combined loads could not be read.
4. University of Maryland, [ENAE 483 Mass Estimating Relationships](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L08.MERs/483F24L08.MERsx.pdf), lecture notes, 2024. Cites NASA CR-2420, TM-78661, TN D-6349 and JSC-26098.
5. Aircraft Engine Historical Society, [Rocket Propulsion Evolution 8.10: S-IC Stage](https://enginehistory.org/Rockets/RPE08.10/RPE08.10.shtml).
6. Presidential Commission on the Space Shuttle Challenger Accident, [Report, volume 1, chapter 3](https://www.nasa.gov/history/rogersrep/v1ch3.htm), 1986.
7. E. C. Steeves and J. J. Catherines, [NASA TN D-4872](https://ntrs.nasa.gov/api/citations/19690001676/downloads/19690001676.pdf), lateral vibration of a 1/40-scale Apollo–Saturn V model, 1968.
8. F. T. Dodge, Southwest Research Institute, [The New "Dynamic Behavior of Liquids in Moving Containers"](https://www2.swri.org/www2/fluid-slosh/dodge-sp-106-update.pdf), update of NASA SP-106. Chapters 1 and 2 were read; the chapter on mechanical models was not.
9. NASA, [SP-8072, Acoustic Loads Generated by the Propulsion System](https://ntrs.nasa.gov/api/citations/19710023719/downloads/19710023719.pdf), 1971. Found in search, not opened.
10. [International Docking System Standard, Interface Definition Document, Revision F](https://ntrs.nasa.gov/api/citations/20220011643/downloads/IDSS%20IDD%20Rev%20F%20Final_07262022.pdf), 2022.
11. Boeing for NASA, [CR-1539, Advancements in Structural Dynamic Technology Resulting from Saturn V Programs, volume I](https://ntrs.nasa.gov/api/citations/19700019695/downloads/19700019695.pdf), 1970.
12. NASA, [Saturn V Launch Vehicle Flight Evaluation Report, AS-506, Apollo 11](https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf), 1969. Found in search; the structures section could not be read.
13. NASA Investigation Board, [Skylab 1: The Initial Flight Anomalies of Skylab](https://ntrs.nasa.gov/api/citations/19930015503/downloads/19930015503.pdf), NTRS 19930015503. Report on the launch of May 14, 1973.
14. NIST, [NISTIR 3979](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir3979.pdf), tensile and fracture properties of aluminum alloys for cryogenic tanks, 1993.
15. NASA, [Apollo by the Numbers: Ground Ignition Weights](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-19_Ground_Ignition_Weights.htm), SP-4029.
16. NASA, [Space Shuttle Super Lightweight Tank fact sheet](https://www.nasa.gov/sites/default/files/113020main_shuttle_lightweight.pdf).
17. Wikipedia, [Space Shuttle external tank](https://en.wikipedia.org/wiki/Space_Shuttle_external_tank). Tank volumes, loads and pressures.
18. NASA, [Space Launch System Core Stage](https://www.nasa.gov/reference/space-launch-system-core-stage).
19. AIAA, [Atlas vehicle design](https://aiaa.org/vehicle-guide/vehicles/atlas/vehicle-design) and [Delta vehicle design](https://aiaa.org/vehicle-guide/vehicles/delta/vehicle-design).
20. R. D. Johnson and C. Holbrow (editors), NASA SP-413, Space Settlements: A Design Study, [chapter 5, appendix A](https://settlement.nss.org/75SummerStudy/5appendA.html), 1975 study.
21. AIAA, [H-IIA and H-IIB vehicle design](https://www.aiaa.org/vehicle-guide/vehicles/h-iia-h-iib/vehicle-design).
22. Wikipedia, [Ariane 5](https://en.wikipedia.org/wiki/Ariane_5). Stage masses.

