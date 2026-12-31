# Structures and mass

This document decides how heavy a vehicle is, how strong it is, how it bends, and how it comes apart. The player's own choices set the mass: a wider tank, a higher pressure or a rougher flight through the air makes the walls thicker. The same walls then carry the loads of the real flight, and something breaks where a load passes the strength. Rules shared by every simulation document are in [00-foundations.md](00-foundations.md).

## 1. What this covers and what the player notices

| The player sees | Model |
|---|---|
| Dry mass of each stage, by part, with the load that sized it | STR-M1 to M3 |
| Center of mass moving as tanks drain, and the vehicle turning faster as it lightens | STR-M4 |
| A load bar along the vehicle with the weakest place marked, and the largest safe angle to the airflow | STR-M5, M6 |
| Breakup into pieces that keep flying, with a traceable cause | STR-M7 |
| Flexing, sloshing propellant and engine-driven shaking that the autopilot has to cope with | STR-M8 to M10 |
| Noise and vibration limits for payload and crew | STR-M11 |
| Clean or colliding stage separations | STR-M12 |
| Reused stages that wear out | STR-M13 |
| Cabins, trusses, spinning habitats and docked stacks sized by the same rules | STR-M14 to M16 |

### Decisions

| Decision | Reason |
|---|---|
| Size each wall for its loads, then multiply by one published allowance for welds, frames and fittings | A fixed percentage of propellant mass would hide the choices the player is making |
| State the error openly. Across 14 large real stages the computed dry mass is 6% light on average, with a typical (root-mean-square) error of 22%. The small Mercury-Redstone booster of 1961 comes out 40% light | A new design's mass is good to about one part in four, and worse for a small early rocket ([section 8](#8-validation)) |
| Give real vehicles in the catalog their published mass | A Saturn V weighs what it weighed |
| Find loads in flight by cutting the vehicle at about 24 places (stations) and balancing the forces forward of each cut | One method for every vehicle, at about 5,300 operations per step in total |
| Show the player the design strength, and give each part a real strength when it is built, usually a little higher | Passing a limit is a risk and not an instant break, as with real hardware |
| Carry three bending modes per direction and one slosh mode per tank and direction | These are the ones that interact with steering |
| Solve sloshing propellant and vehicle motion together in one step | Solved one step apart, slosh in a tank without baffles grows by itself |
| Conserve mass and momentum exactly in every breakup, staging and regime change | Debris goes where it should |

## 2. Fidelity decisions

| Effect | Level | Evidence | Error left |
|---|---|---|---|
| Shell and tank sizing | F2, at design time | Established | Pressure-sized walls within 4% of the S-IC's lower walls. Compression-sized walls 16% heavy to 28% light in NASA's worked examples [2] |
| Secondary masses | F1, at design time | Established | Up to a factor of 2.8 on one part, 22% on a large stage's total, 40% on a small one's |
| Center of mass and inertia | F2 | Established | Settled liquid turns with the tank in pitch, apart from the slosh mass: at most 5% too much pitch inertia on a full Saturn V |
| Loads along the vehicle | F2 | Established | Beam theory, within 6% of Apollo 11's axial loads. Local stress at fittings, tank ends and joints is covered only by the allowance |
| Strength and margins | F2 | Established limits, Tuned scatter | No stress peaks at openings and welds |
| Crush load where the hull touches something | F1 | Tuned | About a factor of 3 (estimate) |
| Breakup | F2 | Tuned | Causes and momentum are right, piece shapes and tumbling only plausible |
| Bending modes | F2 | Established | Change of the first mode with fill within 5%, second mode 13% high |
| Axial modes, for pogo only | F1 | Established | 16% low when full, 27% high at a third full |
| Slosh | F2 | Established | Linear waves, valid to a wave height of 0.1 tank radius |
| Engine-coupled oscillation (pogo) | F1 | Established method, Tuned pump data | A warning, not a prediction |
| Launch noise | F1 | Established | About 5 dB |
| Separation | F2 | Established | Rigid bodies |
| Fatigue | F1 | Measured constants for four alloys | Within a factor of 2 for welded 2219 above 10⁵ cycles, and up to 5.5 times too short below |
| Trusses and rotating habitats | F1 | Established mechanics, Studied technology | Joints and floors are covered by an allowance |

Loads are F2 because that gives each failure a location and a cause.

**Left out:** finite-element stress, plate vibration and panel flutter (a warning on thin external skins stands in for it), creep except as a temperature limit, crack growth (covered by the life factor), wind sway on the pad, thermal bending of trusses in sunlight, and separate effects of weld quality and corrosion (part of the as-built draw).

## 3. Models

Symbols used throughout: $R$ shell radius (m); $t$ skin thickness, the wall that holds pressure (m); $\bar t$ smeared thickness, the skin plus its stiffeners spread evenly (m); $E$ Young's modulus (Pa); $\nu$ = 0.3 Poisson's ratio; $F_{tu}$, $F_{ty}$ ultimate and yield strength (Pa); $\rho_m$ material density and $\rho$ liquid density (kg/m³); $p$ absolute pressure (Pa); $g_0$ standard gravity; $n$ axial load factor, the acceleration felt along the vehicle divided by $g_0$; $N$ line load in a wall (N/m, positive in compression). Stress always uses the thickness named in the formula. "(unconfirmed)" marks a value from general engineering knowledge that no source opened for this document confirms.

### STR-M1 Materials

**F2 tables, no state. Entries marked * are typical handbook values (unconfirmed).** The strengths of metals are allowables: values that nearly every batch exceeds. The default alloy of a new tank is 2219-T87, because its strengths from 20 to 600 K are confirmed. They are 8% below the 472 and 381 MPa that NIST measured on plate [14]. The Aluminum Association guarantees 441 and 352 MPa for sheet and plate up to 76 mm thick [24], and the ultimate strength used here is set 2% under that.

| Material | Density, kg/m³ | $E$, GPa | $F_{tu}$, MPa | $F_{ty}$, MPa | Use up to, K | Fatigue $\sigma'_f$, MPa | Fatigue $b_f$ | Good for |
|---|---|---|---|---|---|---|---|---|
| Aluminum 2219-T87 | 2,840 [24] | 72.4 [24] | 434 [24] | 352 [24] | 420 | 942 [23] | −0.125 [23] | Welded cryogenic tanks |
| Aluminum-lithium 2195-T8 | 2,700 [16] | 78* | 558* | 517* | 400 | 942, as 2219 (Tuned) | −0.125, as 2219 (Tuned) | Light cryogenic tanks |
| Aluminum 2014-T6 | 2,800* | 72.4* | 462* | 407* | 400 | 1,559 [23] | −0.163 [23] | Older welded tanks |
| Aluminum 7075-T6 | 2,810* | 71* | 530* | 460* | 390 | 3,345 [23] | −0.247 [23] | Dry structure, not welded |
| Stainless 301, full hard | 7,900* | 185* | 1,380* | 1,100* | 800 | 2,000* | −0.09* | Pressure-stabilized tanks |
| Stainless 304L, annealed | 7,900* | 193* | 515* | 205* | 1,150 | 671, from 321 [23] | −0.088, from 321 [23] | Hot and cold reusable tanks, easy welding |
| Titanium 6Al-4V | 4,430* | 110* | 896* | 827* | 670 | 2,030* | −0.10* | Fittings, gas bottles |
| Inconel 718 | 8,190* | 200* | 1,241* | 1,034* | 920 | 1,640* | −0.06* | Hot structure |
| Maraging steel 250 | 8,000* | 186* | 1,724* | 1,655* | 700 | 2,100* | −0.07* | Solid motor cases |
| Carbon-epoxy, quasi-isotropic | 1,600* | 55* | 600*, 220* in compression | none | 400 | see note | see note | Dry shells, fairings |
| Carbon-epoxy, wound hoop | 1,550* | 150* | 1,800* | none | 400 | see note | see note | Gas bottles, motor cases |

The fatigue constants from [23] are least-squares fits to its room-temperature axial tests at amplitudes of 172 MPa and more. The tests scatter about the fits by a factor of 1.3 to 2.2 in life. No test data for 2195 were found. Composites use $N_f=10^{(1-\sigma_{max}/F_{tu})/0.1}$ (Tuned) for fatigue and an ultimate factor of 2.0 instead of 1.4 at openings and joints [1].

Factors on $F_{tu}$, $F_{ty}$ and $E$ relative to room temperature, interpolated linearly and held constant beyond the ends. All are *, except the cold strengths of 2219, 2014 and 7075, read from the test curves in [23], the hot strengths of 2219 up to 600 K, read from the curves for half an hour at temperature in [24], and the 20 K strengths of 2195, which are NIST's 4 K measurements on a close relative, Weldalite 049-T851 [14]:

| Material | 20 K | 77 K | 295 K | 420 K | 600 K | 800 K | 1,000 K | 1,200 K |
|---|---|---|---|---|---|---|---|---|
| 2219 | 1.45 / 1.25 / 1.10 | 1.26 / 1.18 / 1.08 | 1 / 1 / 1 | 0.81 / 0.80 / 0.94 | 0.28 / 0.28 / 0.78 | 0.05 / 0.05 / 0.4 | 0 | 0 |
| 2014 | 1.38 / 1.24 / 1.10 | 1.20 / 1.14 / 1.08 | 1 / 1 / 1 | as 2219 | as 2219 | as 2219 | 0 | 0 |
| 2195 | 1.35 / 1.28 / 1.10 | 1.20 / 1.14 / 1.08 | 1 / 1 / 1 | 0.80 / 0.82 / 0.94 | 0.25 / 0.25 / 0.78 | 0.05 / 0.05 / 0.4 | 0 | 0 |
| 7075 | 1.28 / 1.20 / 1.10 | 1.26 / 1.18 / 1.08 | 1 / 1 / 1 | 0.72 / 0.75 / 0.93 | 0.15 / 0.15 / 0.70 | 0.03 / 0.03 / 0.4 | 0 | 0 |
| 301, 304L | 1.70 / 1.50 / 1.07 | 1.50 / 1.35 / 1.06 | 1 / 1 / 1 | 0.90 / 0.85 / 0.95 | 0.85 / 0.72 / 0.88 | 0.78 / 0.63 / 0.80 | 0.50 / 0.50 / 0.72 | 0.22 / 0.30 / 0.62 |
| Ti-6Al-4V | 1.95 / 2.0 / 1.13 | 1.65 / 1.70 / 1.10 | 1 / 1 / 1 | 0.83 / 0.78 / 0.93 | 0.72 / 0.64 / 0.82 | 0.55 / 0.48 / 0.68 | 0.10 / 0.08 / 0.4 | 0 |
| Inconel 718 | 1.40 / 1.30 / 1.08 | 1.28 / 1.17 / 1.06 | 1 / 1 / 1 | 0.95 / 0.95 / 0.96 | 0.92 / 0.92 / 0.90 | 0.88 / 0.89 / 0.84 | 0.65 / 0.68 / 0.75 | 0.15 / 0.15 / 0.6 |
| Maraging 250 | 0.5 / 0.5 / 1.05 | 0.5 / 0.5 / 1.05 | 1 / 1 / 1 | 0.93 / 0.92 / 0.96 | 0.85 / 0.84 / 0.90 | 0.65 / 0.62 / 0.8 | 0.1 / 0.1 / 0.6 | 0 |
| Carbon-epoxy | 1.0 / – / 1.0 | 1.0 / – / 1.0 | 1 / – / 1 | 0.75 / – / 0.95 | 0.1 / – / 0.5 | 0 | 0 | 0 |

Tanks are sized on room-temperature strength by default, because they are proof-tested and pressurized warm. A player may claim cold strength, which saves mass and removes the margin during warm pressurization. Maraging steel turns brittle in the cold: its factors are 1 down to 200 K and 0.5 below that, without interpolation (Tuned). It is refused for cryogenic tanks, and titanium for liquid oxygen, where it can ignite on impact (unconfirmed).

Above the use limit, time matters. Every second lowers the room-temperature strength of aluminum and titanium toward half, with a time constant of 600 s at the limit, halved for every 25 K above it (Tuned). Stainless loses only its cold-worked gain.

### STR-M2 Shell and tank sizing

**F2 at design time. Established. No run-time cost.** Every wall is sized four ways. The thickest answer wins, and the game shows which one it was.

**Geometry.** A tank holding mass $m$ of liquid with 3% gas space has volume $V=m/(0.97\rho)$. Domes are ellipsoids of height $kR$ with $k=1/\sqrt2$ by default, the flattest shape with no hoop compression at the rim.

$$V_d=\tfrac23\pi R^3k,\qquad A_d=\pi R^2\left[1+\frac{k^2}{e}\operatorname{artanh}e\right],\quad e=\sqrt{1-k^2},\qquad L=\frac{V-n_dV_d}{\pi R^2}$$

$L$ is barrel length. $n_d$ is 2 for a separate tank. With a common bulkhead it is 0 for the upper tank, which gains one dome and loses one, and 2 for the lower tank. If $L<0$ the tank is a closed ellipsoid with $R=(3V/4\pi k)^{1/3}$.

Dry sections make room for the domes (Tuned): forward skirt $0.707R+0.3$ m long, intertank $1.414R+0.5$ m (none with a common bulkhead), aft skirt $0.707R+0.5$ m.

**1. Pressure.** At depth $z$ below the surface, $p(z)=p_u+\rho g_0 n_{full}z$, where $p_u$ is the highest absolute gas pressure and $n_{full}$ the largest load factor while the tank is full (1.25 for a first stage, the lower stage's burnout value for an upper stage).

$$t_{barrel}=pR\,\max\!\left(\frac{1.4}{F_{tu}},\frac{1.05}{F_{ty}}\right),\qquad t_{dome}=\frac{t_{barrel}}{\sqrt2}$$

1.4 is the ultimate factor for metal structure and 1.05 the proof-test factor for propellant tanks in NASA-STD-5001B [1]. The barrel is sized in four equal bands.

**2. Compression.** Three load cases are checked at each cut, with $m_a$ the mass above the cut and $M$ the bending moment:

$$N=1.4\,N_{lim}-\frac{(p_{min}-p_a)R}{2},\qquad N_{lim}=\max_{cases}\left[\frac{n\,m_a g_0}{2\pi R}+\frac{M}{\pi R^2}\right]$$

The cases are full tanks at $n_{full}$ without bending, maximum dynamic pressure ($n$ = 1.25 with full tanks for a first stage, 1.8 for an upper stage) with bending, and the stage's own burnout with empty tanks. $p_{min}$ is the lowest gas pressure in flight and $p_a$ = 25 kPa the outside pressure near maximum dynamic pressure. The pressure term is left out for dry sections.

Until the player flies the design and replaces it with real loads from STR-M5, the design moment is that of a uniform free beam pushed sideways at the nose, at distance $s$ from the nose of a vehicle of length $\ell$ and largest cross-section $S$:

$$M_d(s)=2\,(q\alpha)_d\,S\,\ell\;\xi(1-\xi)^2,\qquad \xi=s/\ell$$

The 2 is the slender-body normal force slope per radian. $(q\alpha)_d$, dynamic pressure times angle of attack, is the player's structural design choice. Its default on the Bench is 3,000 Pa rad (Tuned, [Articles 7.3](../design/articles/07-vehicles.md)), with which the wind aloft lets the first crewed rocket fly on more than nine of ten winter days at Cape Canaveral. The stages in section 8 are checked with 2,000, a little over twice the 855 that the sizing course quotes for the Saturn V in flight [2]. That gives a Saturn V a design moment of 5.2 MN m. Apollo 11 met 3.75 MN m, less than 15% of the Saturn V's real design criterion [12], so a player who wants that much tolerance to wind has to raise it.

The wall that carries $N$ depends on how it is built:

| Construction | Thickness that carries $N$ | Smallest gauge |
|---|---|---|
| Plain skin | $t=\sqrt{NR/(0.605\,\gamma E)}$ with $\gamma=1-0.901(1-e^{-\phi})$, $\phi=\tfrac1{16}\sqrt{R/t}$ | 1.6 mm aluminum, 0.36 mm stainless |
| Stringers, isogrid or waffle | $\bar t=\sqrt{NR/(0.605E)}$ | 1.6 mm |
| Pressure-stabilized | As plain skin, with the pressure term. Must never lose pressure | 0.36 mm stainless |
| Composite sandwich | As stiffened, with laminate $E$ | 2 mm of laminate |

In every case $\bar t\ge N/F_{ty}$. $\gamma$ is the knockdown factor of NASA SP-8007, a lower bound to tests on thin cylinders valid for $R/t<1500$ [3]. It is 0.58 at $R/t$ = 100, 0.32 at 500 and 0.18 at 1500, and it is held at the 1500 value beyond that. The plain-skin equation is solved with 12 fixed-point passes, starting from $\gamma$ = 0.5. Using $\gamma=1$ for the smeared thickness of a stiffened shell is a shortcut from NASA's sizing course, whose Saturn V intertank wall of 0.465 inch it reproduces [2].

**3. Smallest gauge.** Handling, welding and machining set the floor in the last column above. It applies to the skin $t$.

**4. Combined stress at limit load.** Hoop stress $\sigma_\theta=p(z)R/t$ and axial compression $\sigma_x=N_x/\bar t$, with $N_x=N_{lim}-(p_{min}-p_a)R/2$, must keep $\sqrt{\sigma_\theta^2+\sigma_\theta\sigma_x+\sigma_x^2}$ below $Y=F_{ty}/1.05$. For a stiffened wall the skin is then $t\ge 2p(z)R/\left(\sqrt{4Y^2-3\sigma_x^2}-\sigma_x\right)$. A plain skin, or a stiffened one where this exceeds $\bar t$, needs $\sqrt{(pR)^2+pRN_x+N_x^2}/Y$. The 1.05 keeps the weakest part that STR-M6 can draw from yielding at its design load. In the 14 stages of section 8 this check changes no total mass.

**Skin and stiffeners.** The skin $t$ is the largest answer of steps 1, 3 and 4. The smeared thickness $\bar t$ is the larger of $t$ and the answer of step 2, and the stiffeners are $\bar t-t$. For the S-IC oxygen tank this gives 4.9 mm of skin and 10.0 mm smeared.

**Common bulkheads** are sandwich domes sized for 100 kPa of reverse pressure. With core depth $h=0.02R$, dome crown radius $R_c=R/k$ and $\gamma$ = 0.25 (Tuned), each face is $t_f=1.4\,\Delta p\,R_c^2\sqrt{1-\nu^2}/(4\gamma Eh)$, at least 0.5 mm. Mass per area is $2t_f\rho_m+80h+2$ in kg/m², where 80 kg/m³ is the core density and 2 kg/m² the adhesive (Tuned). For the S-II this gives 15.2 kg/m².

**Shell mass** is $1.80\sum\rho_m A\bar t$. The factor of 1.80 covers weld lands, frames, fittings, tunnels, access openings and tolerances. It is the sizing course's average, with 1.54 for plain acreage. On the Shuttle's super lightweight hydrogen barrel the true ratio was 1.60 [2].

**Where a part was made** decides which cases apply. Each part carries the origin flag set by [document 11](11-off-world-industry.md):

| Origin | Cases checked | Allowance |
|---|---|---|
| Launched assembled | All | 1.80 |
| Launched as parts or folded, joined in orbit | All, on each part alone as cargo at the launcher's load factors. On the joined structure: thrust, docking, pressure, spin and stiffness (STR-M14 to M16) | 1.80 |
| Made in orbit from stock | Thrust, docking, pressure, spin and stiffness, with a smallest gauge of 1 mm | 1.3, from the 1975 torus study in STR-M15 |

Joints made in orbit keep the share of strength and stiffness listed in document 11.

A 100 m³ tank of 1.85 m radius at 300 kPa weighs 1,030 kg in 2219, 761 kg in 2195, 954 kg in 2014 and 901 kg in full-hard 301. Empty and unpressurized these tanks hold axial loads of 194, 110, 165 and 40 kN, and pressure adds 3,226 kN. The stainless tank cannot stand up without pressure, which is why Atlas and Centaur had to be kept inflated, on the ground as well as in flight.

### STR-M3 Secondary masses, growth and the as-built factor

**F1 at design time. Established.** Engine mass comes from [document 02](02-propulsion.md), heat shields from [document 04](04-aerodynamics-atmospheres-entry.md), power and radiators from [document 06](06-thermal-and-power.md) and landing gear from [document 09](09-surface-contact-and-landing.md). The rest uses the relationships taught in the University of Maryland's vehicle design course, which cites NASA weight studies [4]:

| Item | Mass, kg | Inputs |
|---|---|---|
| Hydrogen tank insulation | $2.88\,A$ | $A$ tank surface, m² |
| Oxygen or methane tank insulation, when the player fits it | $1.123\,A$ | same |
| Thrust structure | $2.55\times10^{-4}\,T$ | $T$ vacuum thrust, N |
| Gimbals, per engine | $237.8\,(T_e/p_c)^{0.9375}$ | $T_e$ thrust of one engine, N, $p_c$ chamber pressure, Pa |
| Wiring | $1.058\,\sqrt{m_0}\;\ell^{0.25}$ | $m_0$ mass at the stage's ignition, kg, $\ell$ stage length, m |
| Avionics | $10\,m_0^{0.361}$ | same |
| Payload fairing | $4.95\,A^{1.15}$ | $A$ fairing surface, m² |
| Wound composite gas bottle | $115.3\,V+3$ | $V$ gas volume, m³ |
| Titanium gas bottle | $299.8\,V+2$ | same |
| Small bare liquid tank | $27.34\,V+2$ | $V$ liquid volume, m³ |
| Solid motor case | $0.135\,m_p$ | $m_p$ propellant, kg |

One weak spot is known: the S-IC thrust structure weighed about 24 tons [5] and the relationship gives 8.6 t. The published coefficient is kept, since changing it for one stage would be tuning. A real vehicle in the catalog corrects it through its as-built factor.

**Feed lines and gas plumbing** are sized like tank walls. Each line of diameter $D_l$ and length $\ell_l$ weighs $1.8\,\pi D_l\ell_lt\rho_m$, with $t$ from the pressure rule of STR-M2 and at least 1.6 mm, and valves, regulators and gas plumbing add 30% to the lines (Tuned). For the five 17-inch oxygen lines of the S-IC, taken as 13 m long, that is 0.9 t, or 0.7% of the stage. The stages in section 8 were computed without it.

**Growth.** Real programs grow. A new design therefore shows its basic mass and a predicted mass, which adds an allowance to everything but engines: 15% at concept, 10% when all parts are chosen, 5% after the first full-scale test and 0% after the first unit is weighed. These are the steps for structure in the guideline that a NASA center adapted from the industry standard AIAA S-120 [27]. Performance is planned on predicted mass.

True mass has two draws, both fixed before flight ([section 4](#4-behavior-under-time-warp)). The design's growth is $1+\max(0,g)$ on basic mass, where $g$ is normal with mean 60% and standard deviation 40% of the 15% concept allowance (Tuned), shared by every unit of the design. A third of it appears in the basic mass at each of the three milestones, so the spread left is always 40% of the allowance left. Each serial number then differs from its design by a normal draw of 0.5% of dry mass (Tuned).

**As-built factor.** For a vehicle in the catalog, $f_{ab}=m_{published}/m_{computed}$ scales the shell and secondary masses, not the engines. For the Mercury-Redstone booster (3,717 kg empty) it is 1.93. New designs use 1. A capsule in the catalog has its published mass and no factor.

### STR-M4 Mass properties

**F2. Established. No integrated state: everything follows from tank contents, which belong to document 02. About 40 operations per item, 30 items per vehicle, every 10 ms step.**

Each item $i$ has mass $m_i$, center $\mathbf r_i$ and inertia $\mathbf J_i$ about its own center:

$$M=\sum m_i,\quad \mathbf c=\frac1M\sum m_i\mathbf r_i,\quad \mathbf J=\sum\left[\mathbf J_i+m_i\left(d_i^2\mathbf 1-\mathbf d_i\mathbf d_i^T\right)\right],\quad \mathbf d_i=\mathbf r_i-\mathbf c$$

Sums run in fixed item order. A thin cylindrical shell has $J_x=mR^2$ and $J_y=J_z=m(R^2/2+L^2/12)$. A settled liquid column has $J_y=J_z=m(R^2/4+h^2/12)$ and $J_x=0$, because a liquid hardly follows the tank in roll. Frost counts as well. For each outer node on which it has formed, the frost mass that [document 06](06-thermal-and-power.md) publishes (THP-M7) is added to the item of that skin, at the same place. It leaves in equal parts over the first 2 s of thrust, with the vehicle's own velocity, so it gives no push. Two hours in still air put about 11 kg on 30 m² of bare oxygen tank. The sloshing part of the liquid (STR-M9) is taken out of the rigid item and carried as its own moving mass, which moves with the tank along the axis and freely across it.

Rates $\dot M$, $\dot{\mathbf c}$ and $\dot{\mathbf J}$ in MASS come from the tank mass flows by differentiating the same sums. Jet damping belongs to [document 05](05-attitude-guidance-navigation-communication.md).

**Draining.** The surface drops as $\dot h=-\dot m/(\rho\pi R^2)$ in the barrel. In domes, height comes from a table of volume against height with 33 points per tank, interpolated linearly. Without acceleration the liquid's position is undefined, so its center is placed at the tank center, with an uncertainty of half the gas-space length for document 05.

**Shield map.** MASS carries the material around each crew seat and electronics box, which [document 08](08-space-weather-and-radiation.md) needs for radiation dose. When the design, a stage or a tank level changes (steps of 5%), this model casts 48 fixed rays of equal solid angle from each dose point through the item list, treated as shells, solid cylinders, spheres and boxes. It sums $\rho\,\times$ path length per direction, in kg/m², separately for metal and for hydrogen-rich material (water, polymers, food, propellant). The cost is about 50,000 operations per dose point, run when needed.

### STR-M5 Loads along the vehicle

**F2. Established. No state. About 700 operations per step for 24 stations and both directions, every 10 ms.** This model turns forces into the axial force, shear and bending moment at each station.

The vehicle is a row of lumps with mass $m_j$ at position $x_j$ from the tail. External forces come from FORCE, and each acts at its own station $x_F$: thrust at the gimbal, contact at its fitting, slosh at its rest height, and aerodynamic normal force at the center of pressure of each of the 24 body segments. Moving a force to the nearest lump instead costs 10% of the peak moment with 24 lumps. Gravity is left out, because it acts on every lump equally and causes no internal load. With $M$ the total mass, $x_c$ the center of mass and $I=\sum m_j(x_j-x_c)^2$:

$$a_x=\frac{\sum F_x}{M},\qquad a_z=\frac{\sum F_z}{M},\qquad \dot\omega=\frac{\sum F_z(x_F-x_c)}{I},\qquad f_j=m_j\left[a_z+\dot\omega(x_j-x_c)\right]$$

$$P_k=\sum_{x_j>x_k}m_ja_x-\sum_{x_F>x_k}F_x,\qquad V_k=\sum_{x_j>x_k}f_j-\sum_{x_F>x_k}F_z$$

$$M_k=\sum_{x_j>x_k}f_j(x_j-x_k)-\sum_{x_F>x_k}F_z(x_F-x_k)$$

The sums run over everything forward of cut $k$. $P$ is positive in compression. $\dot\omega$ is the angular acceleration. The same is done in the y direction, and the two bending moments combine as $M_b=\sqrt{M_y^2+M_z^2}$. For fast spin, the term $m_j\omega_\perp^2(x_j-x_c)$ is subtracted from the axial sum, where $\omega_\perp$ is the turn rate across the axis.

Three details matter. Slosh masses are left out of the lumps for $V$ and $M_b$, because their force enters as an external one. Liquid pushes on the lower dome of its tank, so for $P$ its mass sits at that dome, while for $V$ and $M_b$ it is spread along the wetted barrel. Each strap-on booster is a separate row of lumps that loads the core through its attach points.

**Largest safe angle of attack.** Shear and moment are proportional to normal force, so the present loads give the largest $q\alpha$ that keeps the 1.4 factor and the yield check of STR-M2 at every station:

$$(q\alpha)_{safe}=q\alpha\;\min_k\frac{\min\left[\dfrac{N_{cr}+N_p}{1.4}-N_P,\;\dfrac{F_{tu}t}{1.4}-N_p+N_P,\;N_y+N_p-N_P\right]}{M_b/(\pi R^2)},\qquad N_P=\frac{P}{2\pi R},\quad N_p=\frac{(p-p_a)R}{2}$$

$N_{cr}=0.605\,\gamma E\bar t^2/R$ is the buckling line load, and $N_y=\tfrac12\bar t\left(\sqrt{4Y^2-3\sigma_\theta^2}-\sigma_\theta\right)$ the compression that reaches $Y=F_{ty}/1.05$ beside the hoop stress. $M_b$ here is the rigid moment. When $q\alpha$ is below 100 Pa rad, both $q\alpha$ and $M_b$ in the formula are taken at an angle of attack of 0.1 rad, using document 04's force slopes. If axial load alone passes a limit the bracket is negative: $(q\alpha)_{safe}$ is then held at zero and a warning event is logged. The player sees $(q\alpha)_{safe}$ and the autopilot limits to it.

Flexing adds to the rigid answer. With $\hat M_i(x)$ the moment per unit of modal displacement (STR-M8), $q_i$ the displacement and $f_i$ the modal force:

$$M_b(x,t)=M_{rigid}(x,t)+\sum_i\hat M_i(x)\left(q_i-\frac{f_i}{\omega_i^2}\right)$$

In a steady state the bracket is zero, so nothing is counted twice.

### STR-M6 Margins

**F2. Established limits with Tuned scatter. No state apart from permanent strain. About 80 operations per station, including the largest safe angle.** At each station the peak wall loads are

$$N_c=\frac{P}{2\pi R}+\frac{M_b}{\pi R^2}-\frac{(p-p_a)R}{2},\qquad N_t=-\frac{P}{2\pi R}+\frac{M_b}{\pi R^2}+\frac{(p-p_a)R}{2},\qquad N_\theta=(p-p_a)R$$

where $p$ is the pressure at that depth in the tank. In dry sections the pressure terms are zero. A margin of zero means failure. Flown exactly at its design loads, a station shows 0.4 or more on buckling and rupture and 0.05 or more on yield.

| Margin | Expression | What happens at zero |
|---|---|---|
| Buckling, when $N_c>0$ | $0.605\,\gamma E(T)\bar t^2/(RN_c)-1$, with $\gamma$ = 1 for stiffened walls | Collapse of the section |
| Rupture | $F_{tu}(T)\,t/\max(N_\theta,N_t)-1$ | Tank bursts |
| Yield | $F_{ty}(T)/\sigma_v-1$, with $\sigma_v^2=\sigma_x^2-\sigma_x\sigma_\theta+\sigma_\theta^2$ and $\sigma_\theta=N_\theta/t$. The worse of $\sigma_x=N_t/\bar t$ and $\sigma_x=-N_c/\bar t$ counts | Permanent strain, HEALTH falls |
| Outside pressure | $p_{cr}/(p_a-p)-1$ when $p_a>p$, with $p_{cr}$ the larger of $0.69\,E\,(\bar t/R)^{5/2}R/L$ and, for very long tubes, $0.247\,E\,(\bar t/R)^3$ ($L$ barrel length; 0.75 and 0.90 of the classical values [3]) | Tank crushed, for example when it is drained without letting gas in, or by vent failure on descent |
| Fitting | rated load over applied load, minus 1 | Joint, strut or adapter fails |

Strengths follow the wall temperature. [Document 06](06-thermal-and-power.md) gives four wall temperatures around every ring that holds a station, and the hottest sets the strength. Internal pressure also raises $\gamma$, by up to about 0.2 (unconfirmed). That bonus is ignored, which is conservative. Suction crushes thin tanks easily: the plain-skinned 100 m³ tank of STR-M2 in 2219 fails when its gas is only 0.4 kPa below the air outside.

**Hull points.** [Document 09](09-surface-contact-and-landing.md) lets up to 16 places on the hull touch the ground or another vehicle (SRF-M3), and needs the load that crushes the skin at each. It is taken at a dent of $\delta_c$ = 1 cm (Tuned):

| Place | Crush load |
|---|---|
| Tank corner, dome, nose or side, pressed across the wall | $\pi F_{ty}t^2+2\pi R\delta_c(p-p_a)$ |
| Skirt or nozzle rim, pressed along the wall | $2\sqrt{2R\delta_c}\;\min\left(0.605\,\gamma E\bar t^2/R,\;F_{ty}\bar t\right)$ |

The first term is the limit load of a clamped plate under a point load (unconfirmed). The second is the tank's pressure on the circle that is pressed flat, and tests and computations agree that pressure makes a tube much harder to dent [26]. The rim's load is the strength of the wall along the chord that touches. A nozzle rim counts as 1 mm of Inconel 718 (Tuned). The vehicle description carries each hull point's constant load and its rise with pressure, and document 09 adds the tank's present pressure. The 100 m³ tank of STR-M2 in 2219 dents at 3.5 kN without pressure and at 27 kN when filled to 300 kPa on the ground. The rim of the same wall takes 6.4 kN, and that of a nozzle of 0.46 m radius 17 kN.

**True strength.** Displays and scripts use the allowables above. The simulation multiplies each allowable by a true factor and breaks the part when the resulting true margin reaches zero. The factors are normal draws, fixed before flight and cut off at three standard deviations:

| Factor on | Mean | Standard deviation | Split |
|---|---|---|---|
| $F_{tu}$ and $F_{ty}$ | 1.09 | 3.5% of the mean | 2.0% shared by every unit of the design, 2.9% for the part alone |
| Buckling load, plain skin | 1.54 | 15% | same proportions |
| Buckling load, stiffened | 1.23 | 8% | same proportions |

The means follow from the spreads, because an allowable is by definition a 1% lower bound. The spreads are Tuned, and the one for metal agrees with NIST's measured 2219. Because of the shared part, breaking one article on purpose teaches something about the rest. Workmanship from [document 10](10-failures-and-reliability.md) multiplies the factors and is 1 for a sound part. A tank that passed its proof test cannot have a true burst pressure below 1.05 times its rated pressure.

### STR-M7 Breakup

**F2. Tuned within conservation laws. Runs only when a true margin reaches zero.**

A true yield margin below zero bends a part: it keeps a permanent strain and flies on, weaker, until repaired. A rupture, collapse or fitting margin below zero runs these steps, after which each piece is a vehicle with its own loads:

1. **Cut.** The vehicle splits at the failed station. A failed fitting frees what it held. The step continues with both parts, and their loads are computed again in the next step, so a second break has its own cause.
2. **Conserve.** Each piece keeps the spin $\boldsymbol\omega$ and the local velocity $\mathbf v_i=\mathbf v+\boldsymbol\omega\times(\mathbf r_i-\mathbf c)$. Because the partition is rigid, mass, linear and angular momentum are conserved exactly. The stored bending energy goes into the pieces as heat through HEAT, shared by mass, so energy balances as well.
3. **Rupture thrust.** A tank that loses an end is pushed by its own pressure. The force is $F=(p-p_a)A_{open}$ on the closed end, falling as $e^{-\tau/\tau_b}$ with $\tau_b=V_g/(0.58\,a_gA_{open})$, where $V_g$ is gas volume and $a_g$ the speed of sound in the gas. The released fluid carries the opposite momentum.
4. **Release.** Liquid leaves an opened tank as a cloud object with the tank's velocity. It vaporizes and slows by the rules in document 04. If fuel and oxidizer clouds overlap within 2 s of release, a fire or explosion event goes to [document 10](10-failures-and-reliability.md) with both masses.
5. **Limit.** One breakup keeps at most 12 pieces. Those that hold crew or a command unit are kept first, and then the heaviest. The rest are summed into up to 3 debris classes, each with one mass, a mean mass-to-drag ratio and a spread in velocity. The classes carry whatever momentum the kept pieces do not.

Step 3 is checked against published data on the loss of Challenger. The Presidential Commission's report describes the hydrogen tank's lower dome dropping away and a sudden forward thrust of about 2.8 million pounds [6]. With the tank's normal 32 to 34 psi [17] the rule gives 2.58 to 2.75 million. The game contains no recreation of the accident.

A skin can also tear off alone, as Skylab's meteoroid shield did in 1973 when pressure trapped in a tunnel under it lifted its forward end [13]. Every external panel, fairing and shield has a venting rating: $\Delta p=p_{under}-p_{local}$ from [document 04](04-aerodynamics-atmospheres-entry.md) against its rated value, 7 kPa by default (Tuned).

### STR-M8 Bending and axial modes

**F2. Established. State: 12 values per vehicle (three modes, two directions, displacement and rate). About 500 operations per 10 ms step. Shapes are computed at design time.**

**At design time** the vehicle is a free-free beam of 1 m elements. Each element of length $L$ has bending stiffness $EI=E\pi R^3\bar t$, shear stiffness $GA=\pi R\bar tE/2.6$ and mass per length $\mu$, including liquids. With $\Phi=12EI/(GA\,L^2)$, the stiffness matrix for the end displacements and slopes $(w_1,\theta_1,w_2,\theta_2)$ is

$$\mathbf K_e=\frac{EI}{L^3(1+\Phi)}\begin{bmatrix}12&6L&-12&6L\\6L&(4+\Phi)L^2&-6L&(2-\Phi)L^2\\-12&-6L&12&-6L\\6L&(2-\Phi)L^2&-6L&(4+\Phi)L^2\end{bmatrix}$$

and the mass matrix is the standard cubic one, $\frac{\mu L}{420}$ times $[156,22L,54,-13L;\;22L,4L^2,13L,-3L^2;\;54,13L,156,-22L;\;-13L,-3L^2,-22L,4L^2]$. Strap-on boosters are parallel beams tied to the core by stiff links at their attach points. With a full mass matrix this is a generalized eigenproblem, so it is first reduced to a symmetric one with the Cholesky factor of the mass matrix, and then solved with cyclic Jacobi rotations, always 12 sweeps, so that the result repeats exactly. The two rigid modes are discarded. Shapes are scaled to unit generalized mass, so $\mathbf w_i^T\mathbf M\mathbf w_i=1$ kg.

This is done for every stacking configuration at nine propellant levels. Liquid moves with the beam sideways except for its slosh mass, which is left out of $\mu$. Stored per mode: frequency, displacement and slope at the engine gimbal, at each sensor and at each station, and the moment shape $\hat M_i=EI\,w_i''$. In flight these are interpolated linearly in burned fraction, with signs matched so that neighboring shapes have a positive product.

**In flight** each mode obeys $\ddot q_i+2\zeta_i\omega_i\dot q_i+\omega_i^2q_i=f_i$ with $f_i=\sum_jF_{z,j}w_i(x_j)$. Holding $f_i$ over a step $h$, the update is exact for any frequency:

$$q_s=\frac{f}{\omega^2},\quad a=q-q_s,\quad b=\frac{\dot q+\zeta\omega a}{\omega_d},\quad \omega_d=\omega\sqrt{1-\zeta^2}$$
$$q'=q_s+e^{-\zeta\omega h}(a\cos\omega_dh+b\sin\omega_dh)$$
$$\dot q'=e^{-\zeta\omega h}\left[-\zeta\omega(a\cos\omega_dh+b\sin\omega_dh)+\omega_d(b\cos\omega_dh-a\sin\omega_dh)\right]$$

Damping ratios come from the free-free tests of NASA's 1/40-scale Saturn V model [7]. The report's damping factor $g=\ln(y_0/y_n)/(\pi n)$ is twice the damping ratio. Halved, its values are 0.0040, 0.0054 and 0.0058 for modes 1 to 3 with the first stage 85% full, and up to 0.0065, 0.0159 and 0.0124 at other levels. The game uses 0.004, 0.005 and 0.006 at every level, because low damping is the dangerous direction. Document 05 reads the slope at each gyro as an extra measured angle. Modes above 10 Hz are not carried.

**Axial modes** are needed only for pogo. The vehicle is a rod with stiffness $2\pi RE\bar t/L$ per section. The skin of a tank stretches like a balloon when the liquid column bounces, so pressure waves travel slowly, at $c=\sqrt{Et/(2\rho R)}$ with $t$ the average skin of the barrel. The column then acts as a mass $m_1=8m/\pi^2$ on a spring $m_1(\pi c/2h)^2$, with the other 19% fixed to the tank bottom. With the walls sized by STR-M2 this gives 3.16 and 4.62 Hz for a full Saturn V, where the full-scale vibration test found 3.75 and 4.46 Hz [11]. The computed frequency rises too fast as the first stage drains: 6.09 Hz at 107 s, when Apollo 11 shook at 4.8 Hz [12]. STR-M10 allows for that error.

### STR-M9 Slosh

**F2. Established. State: 4 values per tank (two directions, displacement and rate), at most 8 tanks. About 80 operations per tank and 40 per vehicle, in every rigid-body step.** For an upright cylinder with liquid depth $h$ under axial acceleration $a$, with $\xi=1.8412$ and $\tau=\tanh(\xi h/R)$ [8]:

$$\omega=\sqrt{\frac{\xi a}{R}\tau},\qquad \frac{m_1}{m}=\frac{2\tau R}{\xi(\xi^2-1)h}=0.4545\,\frac{R\tau}{h},\qquad \ell_p=\frac{R}{\xi\tau}$$

$m_1$ is the sloshing mass, a pendulum of length $\ell_p$. Its rest height above the tank bottom is $h-\frac{2R}{\xi}\tanh\frac{\xi h}{2R}$. (Frequency and roots are from [8]. STR-V12 checks the rest by integrating the wave's pressure.) The remaining $m_0=m-m_1$ is fixed at the height that keeps the liquid's center at $h/2$. In the domes, $R$ is the radius of the liquid surface and $h$ is the depth of a cylinder with that radius and the same volume. With more than 8 tanks, the smallest slosh masses are treated as rigid liquid.

With $y$ the slosh mass's sideways displacement from the tank axis, $\ddot y+2\zeta\omega\dot y+\omega^2y=-a_y$, where $a_y$ is the sideways acceleration an accelerometer in the tank would read at the rest height. The tank feels the opposite force, plus the moment $m_1ay$ of the shifted weight.

**Coupling to the vehicle.** The slosh masses and the rigid body are solved together. A slosh force applied one step late feeds energy into the wave: in an S-IC oxygen tank near burnout it would grow by 1.8% per second at 20 ms steps, against a smooth-wall damping of 0.02% per second. In each plane, the unknowns are the mean accelerations over the step $h_s$: $\bar a$ of the center of the rigid part, and $\dot\omega$. The rigid part has mass $M_0=M-\sum m_1$ and pitch inertia $J_0$ without the slosh masses, $F$ and $T$ are the external force and moment, and $s_i$ is the rest position of slosh mass $i$ forward of that center. The midpoint rule gives, for each tank:

$$d=1+\zeta\omega h_s+\left(\tfrac{\omega h_s}2\right)^2,\quad v^0=\frac{(2-d)v-\omega^2h_sy}{d},\quad y^0=y+\tfrac{h_s}2(v+v^0),\quad k=\frac{h_s}{d},\quad e=m_1\left(1-\tfrac1d\right),\quad \beta=\tfrac14m_1ah_sk$$

$$\begin{bmatrix}M_0+\sum e_i&\sum e_is_i\\ \sum(e_is_i+\beta_i)&J_0+\sum(e_is_i+\beta_i)s_i\end{bmatrix}\begin{bmatrix}\bar a\\ \dot\omega\end{bmatrix}=\begin{bmatrix}F-\sum m_1(v^0-v)/h_s\\ T+\sum\left[-m_1s_i(v^0-v)/h_s+\tfrac12m_1a(y+y^0)\right]\end{bmatrix}$$

Then $a_i=\bar a+\dot\omega s_i$, $v'=v^0-k\,a_i$ and $y'=y^0-\tfrac12h_sk\,a_i$. The force that tank $i$ feels, $-m_1[(v'-v)/h_s+a_i]$, goes into FORCE for the loads and bending modes. With no outside force this conserves momentum and energy exactly at any step size, and the coupled frequency is 0.01% low at 0.65 Hz and 10 ms. External forces are held constant over the step.

Wave height at the wall is $\eta=\frac{2\xi\tau}{\xi^2-1}\,y=1.54\,\tau y$, which document 02 also reads.

**Damping.** A smooth wall gives $\zeta=0.79\,Re^{-1/2}$ for deep liquid, with $Re=\sqrt{aR^3}/\nu_l$ and $\nu_l$ the kinematic viscosity (m²/s) [8]. For the S-IC oxygen tank this is 0.005%, a decay time of 2.6 hours. A ring baffle of width $w$ at depth $d$ below the surface adds, for wave height $\eta$ at the wall and liquid deeper than $2R$ (Miles' equation [8]):

$$\zeta_b=2.83\,e^{-4.60d/R}\left[\frac wR\left(2-\frac wR\right)\right]^{3/2}\sqrt{\frac{\eta}{R}}$$

A 0.5 m ring half a meter below the surface of the S-IC oxygen tank gives 4.7% at a wave of 0.1 $R$. Each ring weighs $2\pi Rw\,t\rho_m$ with $t$ = 1.6 mm. The player chooses number and spacing.

**Limits.** The formulas hold to $\eta=0.1R$ [8]. Above that, $\eta$ is capped at 0.25 $R$ by adding damping (Tuned), the event is logged as a breaking wave, and gas may reach the outlet, which document 02 decides. The model needs settled liquid. When $\rho aR^2/\sigma_s$ (the Bond number, with $\sigma_s$ the surface tension in N/m) falls below 10, or acceleration turns aft, slosh ends by the capture rule in section 4.

### STR-M10 Pogo

**F1 at design time. Established method, Tuned pump data. No state while stable, 1 value (oscillation amplitude) while unstable.** Pogo is a loop: the structure bounces, the bounce changes pressure in the feed line, thrust follows, and the bounce grows. The model couples one axial mode ($\omega_s$, $\zeta_s$, generalized mass $M_g$, with the mode shape scaled to 1 at the engines) with one feed line ($\omega_h$, $\zeta_h$):

$$\ddot q+2\zeta_s\omega_s\dot q+\omega_s^2q=\frac{\phi_eK_T}{M_g}p,\qquad \ddot p+2\zeta_h\omega_h\dot p+\omega_h^2p=\omega_h^2B\ddot q,\qquad B=\rho(h\phi_t+\ell_f\phi_e)$$

$p$ is inlet pressure oscillation (Pa), $K_T$ thrust change per pascal of inlet pressure (m²), $\phi_e$ = 1 and $\phi_t$ the mode shape at the engine and tank bottom, $h$ liquid depth and $\ell_f$ feed line length. The feed line frequency is $\omega_h=\sqrt{A_f/(\ell_fC)}$ with line area $A_f$ and compliance $C=\rho V_b/p_b$ (kg/Pa) from the gas volume $V_b$ at the pump inlet, plus any accumulator's, at pressure $p_b$. PRP-M8 in [document 02](02-propulsion.md) supplies $V_b$ from the line size and the suction margin (Tuned). With $c_s=2\zeta_s\omega_s$ and $c_h=2\zeta_h\omega_h$, the Routh test gives the largest stable loop gain in closed form:

$$g=\frac{\phi_eK_TB}{M_g},\qquad g_{crit}=\frac1{\omega_h^2}\left[\omega_s^2+\omega_h^2+c_sc_h-\frac{c_s\omega_h^2+c_h\omega_s^2}{c_s+c_h}-\frac{(c_s+c_h)\,\omega_s^2\omega_h^2}{c_s\omega_h^2+c_h\omega_s^2}\right]$$

When the two frequencies meet, $g_{crit}=4\zeta_s\zeta_h$, which is tiny. The indicator shown to the player is $20\log_{10}(g_{crit}/g)$, checked for the first four axial modes and every feed line at nine propellant levels. Because the axial frequencies can be wrong by up to 27% (STR-V11), $g_{crit}$ is the lowest value for any structure frequency within 30% of the computed one. Green is above 6 dB (Tuned).

$K_T$ is the inlet gain of PRP-M8: raising inlet pressure by 5% of chamber pressure raises flow by 2.2%, so $K_T=0.44\,T/p_c$ per engine. On Apollo 11 the F-1 showed only about half of this gain, so for an engine like it the margin reads about 6 dB too low. An example for the S-IC oxygen side uses $\phi_t$ = 0.9, $h$ = 4 m, $\ell_f$ = 13 m, $M_g$ = 400 t, $\zeta_s$ = 0.01 and $\zeta_h$ = 0.05, all unconfirmed. The loop gain is 0.10.

| Line frequency over structure frequency | $g_{crit}$ at that ratio | Lowest within 30% | Margin shown |
|---|---|---|---|
| 1.0, no accumulator | 0.0020 | 0.0020 | −34 dB, unstable |
| 0.4, gas added at the pump inlet | 1.37 | 0.33 | +10 dB, stable |

The first row is the natural case. An S-IC oxygen line is 17 inches wide [5]. With its suction margin just met and 400 kPa at the inlet (both assumed), PRP-M8 gives 8 liters of gas and a line frequency of 3.5 Hz, inside the 3.2 to 6.1 Hz through which the first axial mode climbs as the stage drains. A gas-filled accumulator cures pogo by moving the line well below the structure. The S-IC filled the prevalves of its outboard oxygen lines with helium [12].

If the margin is negative in flight, amplitude $A$ (m/s² at the engines) grows as $\dot A=\sigma_rA$ from a floor of 0.01 $g_0$, with $\sigma_r=\tfrac12\omega_s\left[\sqrt{g\,}-\sqrt{g_{crit}}\right]$ capped at 1/s and $A$ limited to 3 $g_0$ (Tuned). $A$ adds to axial load, crew vibration and fatigue. Because only the envelope is carried, no small step is needed even at 30 Hz.

### STR-M11 Launch acoustics and vibration

**F1. Established. No state. About 2,500 operations per zone, once per second.** The total sound power of the exhaust follows the approach of NASA SP-8072 [9]:

$$W=\tfrac12\,\eta\,F\,u_e,\qquad L_W=10\log_{10}\frac{W}{10^{-12}\ \mathrm W}$$

$L_W$ is sound power level, $F$ thrust (N) and $u_e$ exhaust speed (m/s). The acoustic efficiency $\eta$ is 0.005, the value SP-8072 finds most probable for undeflected exhausts of any size, with 0.01 as an upper bound [9]. [Document 02](02-propulsion.md) divides this power by frequency and direction and gives the level, the loss in a deflector and the delay for any listener (PRP-M23). Each zone of the vehicle uses the same equations without air absorption, with its distance and angle measured from the source of each frequency band along the deflected exhaust. Two terms are set here: 3 dB for ground reflection while the plume meets the pad, which ends once the nozzle is 40 exit diameters up, and the benefit $\Delta_w$ of a water deluge, 0 to 8 dB (Tuned).

The Saturn V makes 226 MW of sound, 203.5 dB, loudest near 16 Hz. A vehicle on its pad stands behind the deflected exhaust, on the quiet side. Without deflector loss or water, a zone 100 m up the Saturn V sees 146 dB and one 50 m up a Falcon 9 sees 150 dB. That is 9 and 5 dB less than the same power spread evenly in all directions.

In flight the noise comes from the air rushing past. [Document 04](04-aerodynamics-atmospheres-entry.md) gives its root-mean-square pressure per segment with FORCE: $0.03\,q$ behind steep shoulders between Mach 0.8 and 1.2, and $0.005\,q$ elsewhere. At $q$ = 35 kPa that is 154 and 139 dB, relative to 20 µPa. The larger of launch and flight noise applies in each zone.

Each zone has a qualified level. The default is 145 dB outside and 140 dB inside a fairing, whose wall and blankets take off 12 dB (Tuned). Random vibration of a mounted part follows Miles' equation, $g_{rms}=\sqrt{\tfrac{\pi}{2}f_nQ\,W_g(f_n)}$, with $f_n$ its natural frequency, $Q$ = 10 and $W_g$ the base acceleration spectrum in g²/Hz. The default spectrum is 0.04 g²/Hz at 145 dB, scaled by 10 for every 10 dB (Tuned). The peak load on the part is three times $g_{rms}$. [Document 10](10-failures-and-reliability.md) adds up the time spent above the qualified level (fault F26).

**Sound in a cabin.** *F1, fitted to Mercury capsules, Tuned for machinery.* A cabin hears four things: the engine's roar through the wall, the air over the skin, the engine through the structure, and its own machines. Their powers add in every band. All four grow weaker as the cabin's air gets thinner, by $\Delta_c=20\log_{10}(\rho c/410)$ dB, with $\rho$ and $c$ the density and sound speed of the cabin's gas. In a cabin without gas a suited crew member hears only what comes through the couch and the suit's own fan.

- **Through the wall.** The level inside is the level outside minus

$$TL(f)=20\log_{10}(m''f_r)-53+15\log_{10}\max\left(1,\frac{f}{f_r}\right)\ \text{dB},\qquad f_r=\frac{c_L}{\pi D}$$

  $m''$ is the wall's mass per area with everything on it (kg/m²), $D$ the cabin's diameter and $c_L$ the speed of sound along its skin (5,100 m/s in steel, titanium and aluminum alloys). Below the ring frequency $f_r$ a round shell is stiff and stops all bands alike. Above it, its mass counts. The formula is a fit to the noise outside and inside the Mercury capsule on an Atlas on the ground [28], with $D$ = 1.9 m and $m''$ = 9.4 kg/m². The report doesn't give the mass of the wall. That value is ours (Tuned), and the constant 53 goes with it. The wall takes off 25 dB up to 855 Hz and 34 dB at 3.4 kHz. The worst of the seven bands is the one from 75 to 150 Hz, where the cabin was 5 dB louder than this. The level includes the furniture and the crew's own absorption. For a cabin ahead of its engines this path ends at Mach 1. From there on the vehicle outruns the engine's roar in the air, and only the engine through the structure is left.

- **Air over the skin.** Three flights of Mercury capsules recorded the root-mean-square pressure inside [28]. For any cabin

$$p_{in}=N(Ma)\,q\,10^{(TL_M-TL)/20},$$

  with $TL_M$ = 25.1 dB and $TL$ this cabin's loss, both below the ring frequency. $N$ is linear between the Mach numbers of this table and holds beyond its ends:

| $N$ in 10⁻³, at Mach | 0.8 | 1 | 1.25 | 1.65 | 2 | 3.2 | 6 | 10 |
|---|---|---|---|---|---|---|---|---|
| Capsule nose first, no escape tower (Big Joe) | 0.80 | 0.92 | 0.95 | 0.71 | 0.63 | 0.40 | 0.26 | 0.18 |
| With an escape tower (Little Joe 2) | 0.80 | 0.88 | 1.27 | 1.56 | 1.40 | 0.75 | 0.95 | holds |
| With a tower and a ring that sticks out ahead of the cabin (Little Joe 1B) | 2.2 | 2.5 | 3.1 | 4.5 | 4.4 | holds | holds | holds |

  What stands ahead of the cabin matters more than speed. From Mach 1.6 the cabin behind a tower was two to four times as loud, and the one behind a ring six to seven times. For the ring the report suspects separated flow. In the first row the line from Mach 3.2 to 10 is dashed in the report, and its end belongs to the capsule on its way down, heat shield first. A cabin that falls that way takes 0.18 at every Mach number (Tuned below Mach 10). A cabin behind a smooth nose takes 0.3 of the first row, which matches the $0.005\,q$ outside that document 04 gives there (Tuned). The spectrum turns shriller with speed. It is linear in Mach number between the rows below, which are octave bands relative to the whole.

| Octave band, Hz | 20–75 | 75–150 | 150–300 | 300–600 | 600–1,200 | 1,200–2,400 | 2,400–4,800 | 4,800–9,600 |
|---|---|---|---|---|---|---|---|---|
| Mach 0.8 and below, dB | −26 | −12 | −5 | −3 | −10 | −19 | −28 | −36 |
| Mach 3.4 and above, dB | −26 | −21 | −9 | −5 | −6 | −8 | −12 | −22 |

- **The engine through the structure** is what remains in space. A share of 10⁻¹¹ of the jet's power $\tfrac12Fu_e$ becomes sound in the cabin, halved at each joint between stages and at each docking port, spread evenly over the third-octave bands from 20 to 500 Hz and falling 6 dB per octave above (Tuned). Doubling the thrust adds 3 dB.

- **Machines.** A fan, pump or valve turns 10⁻⁷ of its electric power into sound (Tuned).

For the last two, a sound power $W_c$ gives a level of $10\log_{10}(W_c/10^{-12}\,\mathrm W)+6-10\log_{10}A$ dB in the cabin, with $A$ in m² its absorption, 0.3 times its inside surface (Tuned).

| A capsule like Mercury's, cabin at sea-level pressure | Level inside, dB |
|---|---|
| Ignition of the 347 kN engine on the pad, cabin 20 m above the deflector | 114 |
| The greatest dynamic pressure of the climb behind an escape tower, $q$ = 36 kPa at Mach 1.3 | 127 |
| The same engine near cutoff, outside the air | 99 |
| A 100 W fan | 72 |

Above 120 dB outside a helmet, talk over the radio becomes doubtful [28], so a crew may miss calls around the greatest dynamic pressure. The noise dose of document 07 (CRW-M14) uses these levels, less 20 dB inside a closed helmet (Tuned).

### STR-M12 Staging and separation

**F2. Established. State: 2 rigid bodies until clear, each owned by document 01. About 100 operations per 10 ms step.** Bolts or a cutting charge free the joint at one instant. After that, springs, pushers, retro rockets or the upper engine act as ordinary forces on two bodies. Springs with stored energy $E_s$ give a relative speed of $\sqrt{2E_s/\mu_r}$, with reduced mass $\mu_r=m_1m_2/(m_1+m_2)$. If energy is uneven by a fraction $\epsilon$ across a ring of radius $R$, each body also picks up a turn rate $\epsilon JR/(2I)$, where $J$ is the total impulse (N s) and $I$ its pitch inertia. $\epsilon$ is a normal draw with a standard deviation of 5% (Tuned), fixed when the joint is built and keyed by its serial number.

While the engine nozzle is still inside the interstage, the code tests clearance every step: the sideways gap at the rim is the starting gap minus lateral drift minus relative tilt times the remaining overlap. A negative gap is a contact event, passed to the contact model of [document 09](09-surface-contact-and-landing.md) in the local frame.

Residual thrust from the spent stage can push it back into the upper one. The relative acceleration, positive when the stages part, is

$$a_{rel}=\frac{F_{upper}+F_{springs}}{m_2}-\frac{F_{tail}-F_{retro}-F_{springs}}{m_1}$$

plus the drag difference from document 04. Subscript 1 is the spent stage and 2 the departing one. The planner computes it before launch from document 02's tail-off curve and warns if it turns negative within 5 s of release. The Saturn V fired eight retro rockets of 88,600 lbf for 0.667 s on the spent first stage [5]. On the 164.4 t that Apollo 11's first stage weighed at separation [12], that is 12.8 m/s.

Hot staging applies the upper engine's plume to the lower stage's top as pressure $p_e(R_e/r)^2$, with $p_e$ and $R_e$ the nozzle exit pressure and radius and $r$ the distance, and heat from document 02's exhaust data. The lower dome must be sized for it as a load case.

### STR-M13 Fatigue and reuse

**F1. Established method. State: 2 values per station (damage and permanent strain). About 20 operations per station per step while stress is changing, 100 per vehicle in Coast.** Damage $D$ runs from 0 at manufacture to 1 at expected failure. Miner's rule adds the damage of each load cycle:

$$D=\sum\frac{1}{N_f},\qquad N_f=\tfrac12\left(\frac{\sigma_{ar}}{\sigma'_f}\right)^{1/b_f},\qquad \sigma_{ar}=\sqrt{\min(K_f\sigma_{max},\,F_{ty})\;K_f\sigma_a}$$

$\sigma_a$ is half the stress range, $\sigma_{max}$ the peak, both in the skin $t$, $\sigma'_f$ and $b_f$ the material's fatigue constants from STR-M1, and $K_f$ the detail factor: 1.0 smooth, 2.0 for machined skins with welds and fittings (Tuned), 3.0 for poor repairs. The peak at a detail is capped at yield, because the metal there yields once and then works elastically. Compression-only cycles do no damage. ($\sigma'_f$ applies to one reversal, hence the ½ for full cycles.)

Cycles come from two sources. Slow cycles are counted from the turning points of each station's stress with the four-point rainflow rule, using a fixed stack of 16 values. When the stack is full, its smallest range is counted as one cycle and removed. A proof test, a tanking test, a static fire and a flight each count as at least one full pressure cycle. Vibration at a known frequency $f_0$ (Hz) with standard deviation $\sigma_{rms}$ has a closed form for random narrow-band stress about zero mean:

$$\dot D=\frac{f_0}{C_f}\left(\sqrt2\,\sigma_{rms}\right)^{m}\Gamma\!\left(1+\frac m2\right),\qquad m=-\frac1{b_f},\qquad C_f=\tfrac12\left(\frac{\sigma'_f}{K_f}\right)^{m}$$

Cycles to expected failure for a wall pressurized from zero to its limit stress, the lower of $F_{tu}/1.4$ and $F_{ty}/1.05$, with $K_f$ = 2:

| Material | Limit stress, MPa | At 100% | At 70% |
|---|---|---|---|
| 2219-T87 | 310 | 2,180 | 9,090 |
| 2195-T8 | 399 | 172 | 715 |
| 2014-T6 | 330 | 3,580 | 10,700 |
| 7075-T6 | 379 | 2,320 | 4,780 |
| Stainless 301, full hard | 986 | 706 | 5,120 |
| Stainless 304L | 195 | 482,000 | over 10⁶ |
| Titanium 6Al-4V | 640 | 14,300 | 85,100 |
| Inconel 718 | 886 | 3,940 | 76,900 |
| Maraging steel 250 | 1,231 | 124 | 1,580 |

At 95% of the static strength of a 2219 weld (337 MPa [23]) the model gives 1,916 cycles to failure, and NASA's handbook reports that specimens survive 2,000 [24]. NASA requires a life factor of 4 for well-known materials [1], so the rated life shown to the player is one quarter of the calculated life: 545 pressure cycles for a 2219 tank at its limit stress and 43 for a 2195 one. Thicker walls buy reuse.

The true life is a log-normal draw, fixed when the part is built, around the calculated life with a spread of a factor of 1.6 (Tuned). Inspection reads $D$ with an error that document 10 owns. Strength does not fall with $D$ until 0.8, then falls linearly to 70% at 1 (Tuned), so a worn stage breaks at an ordinary load.

### STR-M14 Pressure cabins

**F2 at design time. Established.** Cabins use STR-M2 with the factors for crewed modules in NASA-STD-5001B: 2.0 on ultimate and 1.65 on yield for internal pressure, 1.5 on proof [1]. At one atmosphere a 2219 shell of 2.2 m radius needs only 1.04 mm for strength, set by yield. Launch loads, handling, welding and debris govern in real modules, so crewed pressure shells have a floor of 3.2 mm (Tuned). Each hatch, window and docking port adds its own mass plus a reinforcement of 1.5 times the mass of the wall it replaces (Tuned). The shell must also survive an inward pressure of 5 kPa with a factor of 1.5 (Tuned), checked with $p_{cr}$ in STR-M6. Meteoroid shields belong to documents 08 and 10.

Leak area after damage is passed to document 07 through HEALTH. A hole longer than $\ell_{cr}=\frac{2}{\pi}\left(K_{Ic}/\sigma_\theta\right)^2$, with $K_{Ic}$ the fracture toughness (28 MPa√m for 2219-T87 [14]), grows without stopping and the cabin bursts. At one atmosphere and 3.2 mm the hoop stress is 70 MPa and this length is 0.10 m, so ordinary punctures leak rather than burst. The length is an estimate: it uses the toughness of thick plate, which is low for a thin sheet, and leaves out the bulging of the shell around a hole, which works the other way.

### STR-M15 Trusses, large structures and rotating habitats

**F1. Established mechanics on Studied technology. State: 4 values per structure (two bending modes as amplitude and rate). About 100 operations per second in Live.** Large orbital structures are sized by stiffness more than strength.

**Trusses.** A square truss of bay $b$ with four longerons of area $A_l$ has $EI=EA_lb^2$. Its longerons buckle between joints at $\pi^2EI_l/b^2$, with $I_l$ the longeron's own second moment of area. Diagonals and joints add 60% to longeron mass (Tuned). The first free-free frequency is

$$f_1=\frac{22.37}{2\pi\ell^2}\sqrt{\frac{EI}{\mu}}$$

with $\ell$ the length (m) and $\mu$ the mass per length (kg/m).

A 100 m truss with 5 m bays, composite longerons of 1,000 mm² ($E$ = 100 GPa along the fibers, unconfirmed) and 200 kg/m of equipment comes to 1.23 Hz. At 400 m the same truss is at 0.08 Hz. Document 05 must keep its control bandwidth below a fifth of $f_1$. Thrust, docking and reboost are limited so that the bending moment stays below $M_{crit}/1.4$. Two longerons share the compression, so $M_{crit}=2\pi^2EI_l/b$. A uniform truss of mass $m$ pushed at its middle with acceleration $a$ sees $M=ma\ell/8$.

**Rotating habitats (Studied).** The floor of a wheel of radius $R_h$ turning at $\Omega$ feels $\Omega^2R_h$. A rim carrying $w$ kg per meter pulls on the hoop with a tension $w\Omega^2R_h^2$, and the rim must also carry its own weight. For a torus of tube radius $r$, internal pressure $p$, floor acceleration $a_f=\Omega^2R_h$ and working stress $\sigma_w$:

$$A_{hoop}=\frac{wa_fR_h+p\pi r^2}{\sigma_w-\rho_ma_fR_h},\qquad A_{tube}=\frac{2\pi r^2p}{\sigma_w},\qquad m_{shell}=f_o\cdot2\pi R_h\,\rho_m\max(A_{hoop},A_{tube})$$

The larger area governs because the same skin carries both directions. $f_o$ is the allowance for the part's origin from STR-M2. The denominator sets a hard limit: at 1 g a free ring cannot exceed $\sigma_w/(\rho_mg_0)$, which is 7.6 km for aluminum at 200 MPa and 51 km for carbon composite at 800 MPa.

NASA's 1975 torus study is the test case [20][25]: 830 m radius, 65 m tube, aluminum of 2,700 kg/m³ at 200 MPa, 530,000 t inside, 50 kPa, and floor loads taken at 1 g although its 1 rpm gives 0.93 g. Ring tension governs with 8.4 m² of skin, or 2.05 cm, against the study's 2.1 cm. The study's shell weighs 156,000 t with its ribs, 1.3 times its bare skin, and that ratio is the allowance used for structure made in orbit. With it the model gives 153,000 t. Spin imbalance moves the axis by the offset of the center of mass, and wobble belongs to document 05 through the inertia tensor.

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

Allowed contact is 0.05 to 0.10 m/s closing, 0.04 m/s sideways, 0.20°/s of turn, 0.10 m and 4° of misalignment [10]. The closed port takes the place of one 1 m element in STR-M8, with a stiffness of 10⁸ N/m along the axis and 10⁷ N m/rad in bending (SRF-M11, Tuned), and rigid in shear. A 15 t ship 8 m long then nods on a much heavier station at 0.87 Hz, slow enough to be carried as a mode, and the station rating of 68.7 kN m turns the joint by 0.4°. A docked stack is one row of lumps in STR-M5 with the port as a fitting, so an engine burn while docked is limited by the port's compression and bending rating. The 300 kN rating is what allows a mated crew ship and lander to thrust together.

## 4. Behavior under time warp

| Regime | What runs |
|---|---|
| Live, Fast | Everything, at the steps in section 6 |
| Coast | Mass properties when a tank's content changes by 0.1% of its load or an event moves mass. No modes, no slosh. Loads only from declared events: docking, spin, pressure, thruster pulses, and steady thrust up to 0.01 m/s². Liquid is rigid, at the aft end when the Bond number of STR-M9 is above 10 and otherwise at the tank center. Thermal and pressure cycles are counted at each eclipse edge and fill |
| Campaign | Same as Coast, once per ledger step. Damage from thermal and pressure cycles is added as cycles per orbit times damage per cycle. Rotating habitats and settled structures are checked when their mass, spin or pressure changes |

**Leaving Live.** Bending and slosh must have decayed. Without baffles that takes hours, so both end by a capture rule instead:

1. The rule is allowed when thrust is off, peak modal stress is below 1% of its allowable, and the slosh wave is below 0.1 $R$. Otherwise the vehicle stays in Live for up to 120 s while document 05 damps the motion, after which the capture happens anyway and is logged.
2. The slosh masses stop relative to the tank. The new common velocity is $\mathbf v'=(M_r\mathbf v_r+\sum m_1\mathbf v_1)/M$, where $M_r$ and $\mathbf v_r$ are the rigid part's mass and velocity, and the turn rate follows from total angular momentum about the new center of mass, solved with the new inertia tensor.
3. The kinetic energy lost and the remaining bending energy go to the propellant as heat through HEAT. Mass, linear momentum, angular momentum and energy all balance.

**Returning to Live.** Modes start at $q=f/\omega^2$ and zero rate, slosh starts at rest, and both take shape from the propellant level at that moment.

**Staging and docking** load the new configuration's lumps and mode table. Modes start at their static deflection under the loads of that instant, and slosh masses keep their position and velocity.

**Delegated flights.** A flight job runs every model here as in Live. For a certified table ([foundations, section 4.4](00-foundations.md#44-delegated-flights)) this document supplies, per station and fitting, the damage $D$ added and the peak load, given as the lowest margin. $D$ is added to that serial number's total. The table must match the $D$ of a single job within 5%, and because $D$ rises with the 4th to 17th power of stress, that takes stress within 0.3 to 1.2%. A flight that would bring $D$ within 10% of a limit, or a peak load within 10% of the part's true strength, runs as a full job, so a table flight never bends or breaks a part.

**Chance.** Nothing is drawn in flight.

| Fixed by | Key | Draws |
|---|---|---|
| Design | Campaign seed, process, and the design's own parameters, so copying a design can't redraw it | Mass growth; the shared 2% (or same proportion) of strength and buckling |
| Unit | Campaign seed, process, serial number | Dry mass 0.5%; the unit's share of strength and buckling; fatigue life; unevenness of a separation joint |

While the campaign rule "hardware surprises" is off ([foundations, section 1](00-foundations.md#1-principles), [FLR-M14](10-failures-and-reliability.md#flr-m14-the-hardware-surprises-rule)), growth is its mean of 60% of the allowance, unit spreads are zero, strength sits at its mean and fatigue life at its median, the calculated life. Wear still counts. The rule can change at any time and applies from that moment to every unit and flight. A vehicle whose mass changes with it keeps its velocity and turn rate.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Outside pressure and density, gravity for display only | |
| FORCE | Every source with its point of application. From document 04: normal force and its slope with angle for 24 body segments, buffet pressure, and pressure on each external panel | Slosh force and moment at each tank, separation forces |
| FLUID | Mass, temperature and gas pressure of each tank, cabin pressure | |
| HEAT | Four wall temperatures around each ring that holds a station, frost mass per outer node | Dissipated slosh and bending energy |
| HEALTH | Workmanship and repair factors | Damage $D$, permanent strain, leak area |
| COMMAND | Release commands | |
| MASS | | Mass, center, inertia and rates; propellant positions; slosh parameters and states; bending frequencies, damping, and shapes at gimbals, sensors and segments; shield map in kg/m² for 48 directions around each dose point, metal and hydrogen-rich separately |
| LOAD | From 02: chamber, manifold and tank pressures, and the size and frequency of thrust oscillation. From 10: blast overpressure on each object, added to the outside pressure of its panels and shells | Per station: acceleration, axial force (positive in compression), shear, bending moment, pressure, temperature and the margins of STR-M6. Per named fitting: identifier, load and margin. Per seat: acceleration along its three axes. Per vehicle: largest safe $q\alpha$ and turn rate, pogo margin, noise level per zone |

Landing and docking run at 1 ms and loads at 10 ms. Contact forces are averaged over 10 ms for the stations, and the peak of the 1 ms force is kept for fittings. For every seat, LOAD gives the acceleration along all three seat axes, every 1 ms while the vehicle is in contact and every 10 ms otherwise. It is what an accelerometer in the seat would read, so 0 in free fall and local gravity at rest, for the rigid body at the seat's own place, turning included and bending left out. It drives the landing-injury model of [document 07](07-life-support-and-crew.md).

The vehicle description lists the volume, vent area and vent position of every closed space behind an external panel or fairing, which document 04 needs for venting loads (AER-M8). The volume follows from the geometry. The vent area is a design choice, by default 1 m² for every 50 m³ (Tuned).

Order inside a step: MASS first, then forces with the coupled slosh solution, then loads and margins, then modes advance, then breakup.

## 6. Computing cost

| Object | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Mass properties, 30 items | 0 | 1,200 | 10 ms |
| Station loads and margins, 24 stations | 0 | 2,700, with 72 square roots | 10 ms |
| Bending, 3 modes, 2 directions | 12 | 500, no transcendental functions while the step and table cell stay the same | 10 ms |
| Slosh, per tank | 4 | 80, plus 40 per vehicle for the coupled solution | 10 ms, with the rigid body |
| Damage and permanent strain, 24 stations | 48, plus 384 for the rainflow stacks | 500, with 24 powers when a cycle closes | 10 ms |
| Pogo while unstable | 1 | 20 | 10 ms |
| As-built factors, 24 stations | 48, constant | 0 | |
| **Vehicle in Live, 4 tanks** | **77 changing in every step, 432 slow or constant** | **about 5,300**, a few microseconds on one core | |
| Vehicle in Coast | 0 | 100 per event | |
| Large structure or habitat | 4 | 100 | 1 s, 10 ms while docking or thrusting |
| Design-time sizing and mode table, per stacking configuration | about 1,700 stored | about 5 billion for a 110 m stack, once: nine propellant levels at 0.5 billion each | |

The mode table belongs on a background thread. Its cost grows with the cube of the length, and one stored table serves every copy of the same vehicle.

Sums over lumps run in fixed order. Fixed iteration counts are 12 for the knockdown pass, 12 Jacobi sweeps and 16 rainflow entries. Functions needed from the shared math library are sine, cosine, exponential, logarithm, power, hyperbolic tangent, inverse hyperbolic tangent and gamma.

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
| Venting difference on a panel or shield | rated $\Delta p$ in STR-M7 | Panel tears off and becomes debris |
| Slosh wave height | 0.25 $R$ | Breaking wave, possible gas at the outlet |
| Pogo margin | 0 dB | Growing oscillation, extra load, engine cutoff trip |
| Noise level in a zone | qualified level in STR-M11 | Vibration-driven part failures scale with exposure |
| Clearance at separation | 0 | Contact between stages |
| Port loads | table in STR-M16 | Latch or seal failure |
| Turn rate of a vehicle or habitat | lowest of the station margins with $\omega_\perp^2$ in STR-M5, or the hoop margin in STR-M15 | Tension failure at the worst station |
| Outside pressure above tank pressure | $p_{cr}$ in STR-M6 | Tank crushed |

The limits on strength and life are the true ones of each unit, hidden until a test or an inspection reveals them.

## 8. Validation

[checks/check_03_structures.py](checks/check_03_structures.py) makes 67 comparisons in under 30 seconds: 35 pass, 11 miss and 21 are fits. A fit had a coefficient, a rule or an input chosen with the answer in view, and is never counted as a pass. Analytic tolerances are looser than the foundations' 10⁻⁶ where the check itself is a coarse numerical sum. The venue of every case in the first two tables is the design script, and some rows hold several comparisons.

| Case | Kind | Quantity | Computed | Expected | Error | Tolerance | Source | Status |
|---|---|---|---|---|---|---|---|---|
| STR-V1 | Analytic | Uniform free-free beam, modes 1, 2 and 3, Hz | 3.561, 9.816, 19.24 | 3.561, 9.816, 19.24 | < 10⁻⁵ | 10⁻⁴ | Closed form | Checked, 3 pass |
| STR-V2 | Analytic | Modal update, 10 Hz, 1,000 steps of 10 ms, m | 0.0007585 | 0.0007585 | < 10⁻⁹ | 10⁻⁹ | Closed form | Checked, pass |
| STR-V3 | Analytic | Peak moment of a beam pushed at the nose, 24 stations, N m | 1,482 | 1,481 | +0.04% | 1% | Closed form, $4F\ell/27$ | Checked, pass |
| STR-V3 | Analytic | Its place, distance from the nose over length | 0.3333 | 0.3333 | < 10⁻⁹ | 2% | Closed form | Checked, pass |
| STR-V4 | Analytic | Ten slices of a cylinder, transverse inertia, kg m² | 1.717 × 10⁶ | 1.717 × 10⁶ | < 10⁻¹² | 10⁻¹² | Closed form | Checked, pass |
| STR-V4 | Analytic | Breakup, linear momentum, kg m/s, and angular momentum, N m s | 4.003 × 10⁷, 767,733 | 4.003 × 10⁷, 767,733 | < 10⁻¹² | 10⁻¹² | Conservation | Checked, 2 pass |
| STR-V5 | Analytic | Pogo, largest real part at critical gain, frequency ratios 1.0 and 0.4 | < 10⁻⁹ | 0 | < 10⁻⁹ | 10⁻⁹ | Root of the characteristic equation | Checked, 2 pass |
| STR-V6 | Analytic | Vibration damage in 40,000 s, exponent 4 | 640,000 | 635,170 | +0.8% | 10% | Rainflow count of a synthetic record | Checked, pass |
| STR-V6 | Analytic | Same, exponent 8 | 3.072 × 10⁷ | 3.004 × 10⁷ | +2.3% | 10% | Same | Checked, pass |
| STR-V8 | Component | S-IC oxygen tank skin, bottom of barrel, mm | 6.20 | 6.45 | −3.9% | 10% | [5] | Checked, pass |
| STR-V8 | Component | Same, top of barrel, mm | 3.39 | 4.83 | −29.8% | 10% | [5] | Checked, **miss** |
| STR-V8 | Component | S-IC kerosene tank skin, bottom of barrel, mm | 4.76 | 4.90 | −2.8% | 10% | [5] | Checked, pass |
| STR-V8 | Component | Same, top of barrel, mm | 3.82 | 4.32 | −11.6% | 10% | [5] | Checked, **miss** |
| STR-V10 | Analytic | Bending mode 3, 1 m against 0.5 m elements, Hz | 3.622 | 3.621 | +0.01% | 1% | Finer mesh | Checked, pass |
| STR-V10 | Component | First bending frequency, empty over 85% full | 1.162 | 1.112 | +4.5% | 10% | [7] | Checked, pass |
| STR-V10 | Component | First bending frequency, 50% over 85% full | 1.046 | 1.030 | +1.5% | 10% | [7] | Checked, pass |
| STR-V10 | Component | Second over first bending frequency, 85% full | 2.051 | 1.820 | +12.7% | 10% | [7] | Checked, **miss** |
| STR-V11 | Component | Full Saturn V, first axial mode, Hz | 3.16 | 3.75 | −15.9% | 10% | [11] | Checked, **miss** |
| STR-V11 | Component | Full Saturn V, second axial mode, Hz | 4.62 | 4.46 | +3.6% | 10% | [11] | Checked, pass |
| STR-V11 | Component | First axial mode of Apollo 11 at 107 s, 32% full, Hz | 6.09 | 4.8 | +26.9% | 10% | [12] | Checked, **miss** |
| STR-V12 | Analytic | Slosh mass height at $h/R$ = 1.5, m | 1.086 | 1.086 | < 10⁻⁶ | 10⁻⁴ | Integrated wave pressure | Checked, pass |
| STR-V12 | Analytic | Slosh masses of all modes in a shallow tank, over liquid mass | 0.99999 | 1 | −10⁻⁵ | 10⁻⁴ | Conservation | Checked, pass |
| STR-V12 | Analytic | 197 t of slosh on 700 t, coupled frequency at 20 and 10 ms, Hz | 0.6483, 0.6486 | 0.6486 | −0.05%, −0.01% | 0.1% | $\frac{\omega}{2\pi}\sqrt{1+m_1/M_0}$ | Checked, 2 pass |
| STR-V12 | Analytic | Energy after 1,000 s over energy at the start: same case at 20 and 10 ms, and two tanks with pitch at 10 ms | 1 | 1 | < 10⁻⁹ | 10⁻⁶ | Conservation | Checked, 3 pass |
| STR-V13 | Component | Mass saved by the External Tank's change of alloy, kg | 5,900 | 3,402 | +73.4% | 30% | [16] | Checked, **miss** |
| STR-V14 | Component | Thrust of the External Tank's hydrogen tank losing its aft dome, MN | 11.9 | 12.5 | −4.8% | 10% | [6], pressure from [17] | Checked, pass |
| STR-V16 | Component | Life of welded 2219 at ±30 ksi (±207 MPa), cycles | 689 | 3,780 | factor 0.18 | factor 3 | [23] | Checked, **miss** |
| STR-V16 | Component | Same at ±20 ksi (±138 MPa), cycles | 9,250 | 34,800 | factor 0.27 | factor 3 | [23] | Checked, **miss** |
| STR-V16 | Component | Same at ±15 ksi (±103 MPa), cycles | 92,400 | 147,000 | factor 0.63 | factor 3 | [23] | Checked, pass |
| STR-V16 | Component | Same at ±10 ksi (±69 MPa), cycles | 2.37 × 10⁶ | 1.58 × 10⁶ | factor 1.5 | factor 3 | [23] | Checked, pass |
| STR-V17 | Component | 1975 torus, skin thickness, cm | 2.05 | 2.1 | −2.4% | 10% | [20][25] | Checked, pass |
| STR-V17 | Component | 1975 torus, shell mass with allowance 1.3, t | 153,000 | 156,000 | −1.7% | 10% | [25] | Fit: allowance from the same study |
| STR-V20 | Component | Apollo 11 at 161.6 s, axial load between first and second stage, MN | 25.5 | 25.0 | +1.9% | 10% | [12], read from a graph | Checked, pass |
| STR-V20 | Component | Same, between second and third stage, MN | 6.74 | 7.16 | −5.9% | 10% | [12], read from a graph | Checked, pass |
| STR-V30 | Component | Cabin of a Mercury capsule while its Atlas fires on the ground, whole level, dB | 119.3 | 120.7 | −1.4 dB | 3 dB | [28] | Fit |
| STR-V31 | Component | Noise inside three Mercury capsules in flight, thousandths of $q$, between the Mach numbers of the table: Big Joe at Mach 1.5, 2.5 and 8; Little Joe 2 at 1.5, 2.5 and 4.5; Little Joe 1B at 1.4 and 1.8 | 0.80, 0.53, 0.22; 1.45, 1.13, 0.84; 3.6, 4.5 | 0.86, 0.52, 0.21; 1.54, 1.02, 0.84; 3.7, 4.7 | −7, +3, +5; −6, +11, 0; −1, −5% | 15% | [28], figure 8 | Fit, all |

STR-V20 takes the stage masses of [12] as input. STR-V8 uses the pressure rule alone, with ullage pressures of 200 kPa for kerosene, which Apollo 11 recorded just before liftoff, and 159 kPa for oxygen, which is inside that flight's predicted range [12].

### Stage dry masses (STR-V9, STR-V15 and STR-V29)

The kind is Component. The tolerance is ±30% per stage and ±10% on the average, because NASA's course quotes ±30% for its own top-down tank formula [2].

| Case | Stage | Computed, kg | Published, kg | Error | Tolerance | Source of the mass | Status |
|---|---|---|---|---|---|---|---|
| STR-V9 | S-IC | 125,508 | 130,422 | −4% | 30% | [15] | Fit |
| STR-V9 | S-II | 40,807 | 36,158 | +13% | 30% | [15] | Fit |
| STR-V9 | S-IVB | 11,194 | 11,273 | −1% | 30% | [15] | Fit |
| STR-V9 | External Tank, lightweight | 30,464 | 29,937 | +2% | 30% | [16][17] | Fit |
| STR-V9 | External Tank, super light | 24,564 | 26,535 | −7% | 30% | [16] | Fit |
| STR-V9 | SLS core | 80,758 | 85,275 | −5% | 30% | [18] | Fit |
| STR-V9 | Atlas V core | 14,517 | 20,743 | −30% | 30% | [19] | Fit, just outside the tolerance |
| STR-V9 | Delta IV core | 18,774 | 26,760 | −30% | 30% | [19] | Fit |
| STR-V9 | Centaur III | 2,833 | 1,914 | +48% | 30% | [19] | Fit, outside the tolerance |
| STR-V9 | Delta IV 5 m upper stage | 4,037 | 3,490 | +16% | 30% | [19] | Fit |
| STR-V9 | Mean of the ten, computed over published | 1.001 | 1 | +0.1% | 10% | | Fit |
| STR-V15 | Ariane 5 EPC | 12,314 | 14,700 | −16% | 30% | [22] | Checked, pass |
| STR-V15 | Ariane 5 ESC-A | 3,292 | 4,540 | −27% | 30% | [22] | Checked, pass |
| STR-V15 | H-IIA first stage | 8,669 | 13,600 | −36% | 30% | [21] | Checked, **miss** |
| STR-V15 | H-IIA second stage | 2,688 | 3,000 | −10% | 30% | [21] | Checked, pass |
| STR-V15 | Mean of the four, computed over published | 0.774 | 1 | −23% | 10% | | Checked, **miss** |
| STR-V29 | Mercury-Redstone booster | 2,239 | 3,717 | −40% | 30% | [Mission](missions/suborbital-mercury-redstone-3.md) | Checked, **miss** |

**How far to trust this.** The first ten stages were in view while the sizing rules were written. They decided the load cases and the allowance of 1.80 (1.54 leaves them 9% light), so they are a fit and their average error of +0.1% is flattering. The last four were used for no choice of rule, and they are 23% light on average. The figures to quote are those for all fourteen: average −6%, root-mean-square 22%, worst +48%. The Mercury-Redstone booster is far smaller and older, and was computed last, from assumed tank pressures and engine mass and with the default alloy. With it the average is −9% and the root-mean-square 24%.

The script lists each stage's tank pressures, load factors, engine masses and masses carried on top, most of them unconfirmed. These rules matter to the totals:

- **Design $q\alpha$.** All stages use 2,000 Pa rad except the External Tanks, which are given no bending. At 855 the average error of the fourteen is −9% and the root-mean-square 20%. At 4,000 they are +3% and 38%.
- **Skirts and intertanks** of STR-M2. Without skirts the average falls to −21.5%.
- **External Tank.** Half of the oxygen weight is assumed to reach the hydrogen tank, because the boosters lift the rest through the intertank beam. With none or all of it the lightweight tank comes out 13% light or 11% heavy.
- **Oxygen tank foam** is counted for both External Tanks, the SLS and Delta IV cores and the H-IIA first stage.

The scatter has a pattern:

- **Cores built to fly with side boosters** (Atlas V, Delta IV, H-IIA) come out 30 to 36% light. They carry attachment loads that the inputs do not show.
- **Centaur** comes out 48% heavy. Half of that is the bending allowance of 2,000 Pa rad: at 855 Pa rad it is 24% heavy. The rest is avionics and wiring relationships that are too heavy for a 2 t stage, and an allowance that assumes more frames than a balloon tank has.
- **The Mercury-Redstone booster** is 40% light. The rules were built on much larger stages. They have no entry for its instrument section, and the default alloy is probably stronger than the metal of its tanks (unconfirmed).
- The rest are within 28%. For the Saturn stages, both External Tanks and the SLS core, the allowance that would match lies between 1.45 and 1.96.

### Other misses and their reasons

- **STR-V8, top of the S-IC tanks.** The pressure rule predicts the thick lower wall within 4% but makes the upper wall too thin, because machining and compression set the upper rings. The game's sizing includes compression.
- **STR-V10, second bending mode.** Real joints and the engine-support structure are softer than a continuous shell, and higher modes feel this most.
- **STR-V11, first axial mode.** One spring per liquid column is a crude model of a tank bottom, and it stiffens too fast as the tank empties. The pogo margin therefore searches 30% to either side of the computed frequency.
- **STR-V13, the External Tank's change of alloy.** The model saves 5.9 t and the real redesign saved 3.4 t. The model scales the 1.80 allowance with every shell, while the real tank kept its fittings and parts of the older alloy (unconfirmed). Players will see about 1.7 times the real benefit from a better alloy. The model is not corrected on this one case, because that would cost the only test of an alloy change.
- **STR-V16, welded joints at high stress.** A detail factor of 2 fits welds at long life and is too severe near yield, where the metal spreads the load. The error makes stages retire early, not late.

### Targets, which need the real implementation

| Case | Quantity | Expected | Tolerance | Source | Venue |
|---|---|---|---|---|---|
| STR-V21 | Saturn V first bending frequency, full, Hz. The model gives 1.13 full and 1.33 with an empty first stage | About 1 | 10% | [11] | Component test |
| STR-V22 | Slosh frequency and damping with baffles, against the tank tests in the slosh monograph | Curves in the source | 5% and 20% | [8] | Component test |
| STR-V23 | Apollo 11, first and second stage separation: smallest clearance, m | Above 0 | No contact | [12] | Headless mission |
| STR-V24 | Falcon 9 first and second stage dry mass | No manufacturer's figure is public. Third-party estimates are not used | 30% | None yet | Component test |
| STR-V25 | Skylab's meteoroid shield: a tunnel that cannot vent lifts the shield off | About 63 s, 28,600 ft and Mach 1 | Same cause, time within 10 s | [13] | Headless mission |
| STR-V26 | Energy, mass and momentum through Live, Coast and back with a sloshing upper stage | Unchanged | 10⁻⁹ relative | Conservation | Component test |
| STR-V27 | Peak bending moment with 10 ms and 5 ms steps | Equal | 1% | Convergence | Component test |
| STR-V28 | Apollo 11 ascent, largest bending moment, on the S-IC oxygen tank at 91.5 s, MN m | 3.75 | 10% | [12] | Headless mission |

## 9. What is uncertain or speculative

- **Material data are the weakest input.** Tests and specifications support 2219, the cold strength of the aluminum alloys, and the fatigue constants of four alloys. The entries marked * need a licensed materials handbook before release, and 2195's fatigue life needs data of its own.
- **Fatigue lives** depend on the 4th to 17th power of stress, by material. A 10% error in stress changes life by a factor of 1.5 to 5, so rankings between designs are safer than numbers of flights.
- **Pogo** margins depend on gas volume at the pump inlet, which is rarely published, and on axial frequencies that miss by up to 27%. Treat the number as a design warning.
- **Stiffened shells** are sized with a shortcut that has no stiffener spacing. A bad stringer layout cannot be detected.
- **Rotating habitats** are Studied, never built. **Structures over 50 m at more than 300 MPa** and everything used for fusion starships are Speculative.

## 10. Questions for other teams

None are open.

## 11. Sources

Opened for this document unless noted.

1. NASA, [NASA-STD-5001B with Change 3, Structural Design and Test Factors of Safety for Spaceflight Hardware](https://standards.nasa.gov/sites/default/files/standards/NASA/B-w/CHANGE-3/3/2022-10-24-NASA-STD-5001B-w-Change-3-Approved.pdf), 2022.
2. NASA, [Launch Vehicle Loads and Sizing](https://ntrs.nasa.gov/api/citations/20240002646/downloads/05-LV_Loads_Sizing.pdf), course slides, NTRS 20240002646, 2024.
3. NASA, [Buckling of Thin-Walled Circular Cylinders, NASA/SP-8007 Rev 2](https://ntrs.nasa.gov/api/citations/20205011530/downloads/20205011530%20Rev%202FINALa%201-2023.pdf), NTRS 20205011530. The sections on axial compression and on external pressure were read, those on bending and combined loads were not.
4. University of Maryland, [ENAE 483 Mass Estimating Relationships](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L08.MERs/483F24L08.MERsx.pdf), lecture notes, 2024. Cites NASA CR-2420, TM-78661, TN D-6349 and JSC-26098.
5. Aircraft Engine Historical Society, [Rocket Propulsion Evolution 8.10: S-IC Stage](https://enginehistory.org/Rockets/RPE08.10/RPE08.10.shtml).
6. Presidential Commission on the Space Shuttle Challenger Accident, [Report, volume 1](https://ntrs.nasa.gov/api/citations/19860015255/downloads/19860015255.pdf), 1986, chapter 3.
7. E. C. Steeves and J. J. Catherines, [NASA TN D-4872](https://ntrs.nasa.gov/api/citations/19690001676/downloads/19690001676.pdf), lateral vibration of a 1/40-scale Apollo–Saturn V model, 1968.
8. F. T. Dodge, Southwest Research Institute, [The New "Dynamic Behavior of Liquids in Moving Containers"](https://www2.swri.org/www2/fluid-slosh/dodge-sp-106-update.pdf), update of NASA SP-106. Chapters 1 and 2 were read; the chapter on mechanical models was not.
9. NASA, [SP-8072, Acoustic Loads Generated by the Propulsion System](https://ntrs.nasa.gov/api/citations/19710023719/downloads/19710023719.pdf), 1971.
10. [International Docking System Standard, Interface Definition Document, Revision F](https://ntrs.nasa.gov/api/citations/20220011643/downloads/IDSS%20IDD%20Rev%20F%20Final_07262022.pdf), 2022.
11. Boeing for NASA, [CR-1539, Advancements in Structural Dynamic Technology Resulting from Saturn V Programs, volume I](https://ntrs.nasa.gov/api/citations/19700019695/downloads/19700019695.pdf), 1970.
12. NASA, [Saturn V Launch Vehicle Flight Evaluation Report, AS-506, Apollo 11](https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf), 1969. Tank pressures from section 5, loads and axial modes from section 9, masses from table 20-9.
13. NASA Investigation Board, [Skylab 1: The Initial Flight Anomalies of Skylab](https://ntrs.nasa.gov/api/citations/19930015503/downloads/19930015503.pdf), NTRS 19930015503. Report on the launch of May 14, 1973.
14. NIST, [NISTIR 3979](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir3979.pdf), tensile and fracture properties of aluminum alloys for cryogenic tanks, 1993.
15. NASA, [Apollo by the Numbers: Ground Ignition Weights](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-19_Ground_Ignition_Weights.htm), SP-4029.
16. NASA, [Space Shuttle Super Lightweight Tank fact sheet](https://www.nasa.gov/sites/default/files/113020main_shuttle_lightweight.pdf).
17. Wikipedia, [Space Shuttle external tank](https://en.wikipedia.org/wiki/Space_Shuttle_external_tank). Tank volumes, propellant loads and pressures.
18. NASA, [Space Launch System Core Stage](https://www.nasa.gov/reference/space-launch-system-core-stage).
19. AIAA, [Atlas vehicle design](https://aiaa.org/vehicle-guide/vehicles/atlas/vehicle-design) and [Delta vehicle design](https://aiaa.org/vehicle-guide/vehicles/delta/vehicle-design).
20. R. D. Johnson and C. Holbrow (editors), NASA SP-413, Space Settlements: A Design Study, [chapter 5, appendix A](https://settlement.nss.org/75SummerStudy/5appendA.html), 1975 study.
21. AIAA, [H-IIA and H-IIB vehicle design](https://www.aiaa.org/vehicle-guide/vehicles/h-iia-h-iib/vehicle-design).
22. Wikipedia, [Ariane 5](https://en.wikipedia.org/wiki/Ariane_5). Stage masses.
23. Martin Company for NASA, [Determination of Low-Temperature Fatigue Properties of Structural Metal Alloys, Martin-CR-65-70](https://ntrs.nasa.gov/api/citations/19660001322/downloads/19660001322.pdf), contract NAS8-11300, 1965.
24. R. F. Muraca and J. S. Whittick for NASA, [Materials Data Handbook: Aluminum Alloy 2219, second edition](https://ntrs.nasa.gov/api/citations/19720022811/downloads/19720022811.pdf), NTRS 19720022811.
25. NASA SP-413, Space Settlements: A Design Study, [chapter 5](https://settlement.nss.org/75SummerStudy/Chapt5.html), with table 5-2 of component masses.
26. S. A. Karamanos and K. P. Andreadakis, [Denting of internally pressurized tubes under lateral loads](https://ir.lib.uth.gr/xmlui/handle/11615/29002), 2006. Only the abstract was read.
27. G. Karpati, T. Hyde, H. Peabody and M. Garrison, [Resource Management and Contingencies in Aerospace Concurrent Engineering](https://ntrs.nasa.gov/api/citations/20120013284/downloads/20120013284.pdf), NTRS 20120013284. Table VI-1, growth allowances adapted from AIAA S-120.
28. D. A. Hilton, W. H. Mayes and H. H. Hubbard, [Noise Considerations for Manned Reentry Vehicles](https://ntrs.nasa.gov/citations/19980227963), NASA TN D-450, 1960. Figures 4 to 9.
