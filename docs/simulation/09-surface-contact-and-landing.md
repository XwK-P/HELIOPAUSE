# 09. Surface contact and landing

This document defines the ground, everything that touches it, and everything that docks. It decides whether a landing holds, slides, sinks, bounces or tips over, what the engine does to the soil underneath, and whether two spacecraft latch or push each other away.

**Main decisions**

| Decision | Reason |
|---|---|
| Each footpad is a real lumped mass between two yielding elements: the strut above it and the soil below it (F2) | Every element then solves in closed form, with no iteration. The model is stable at 1 ms, comes to rest exactly, and carries only the mission-designer's numbers: crush load, stroke, pad size, soil strength. |
| Soil is described by the Bekker pressure and sinkage law plus Coulomb friction (F2) | It is the standard engineering model for wheels and pads, and the Apollo rover report gives lunar values for it. |
| Tip-over is not a special rule. It comes out of the contact model. A closed-form criterion is used only for planning displays and warnings. | The two agree within 3% for a rigid-legged lander on slopes from 0 to 25°. |
| Ground below the measured data is generated from a hash of position (F1) | The same rock is there on every visit, in any order, without storing it. Slope statistics follow the measured power law within 5%. |
| Plume erosion uses the 2024 energy-flux law with a depth profile that hardens (F1) | It gives 22 t of soil removed by one Apollo landing. The published estimate is 11 to 26 t. |
| Docking is one six-axis spring and damper with the international standard's capture limits (F2) | It gives the two things a pilot can fail at: arriving outside the limits, and arriving too hard. |

**Most important number:** a lander tips when its sideways speed is caught by the ground. For the Apollo lunar module with all pads caught at once, that speed is 2.6 m/s on level ground, 1.8 m/s on a 12° slope and zero at 39.6°. A 120 t lander that stands 50 m tall on legs reaching 7 m out has 1.8 m/s on level ground, 0.5 m/s at 10°, and none at 14°. Footprint and height decide this, not engine power.

**About the sources.** Page access was limited while this was written. Values from pages that were read are cited by number. Values marked "(unconfirmed)" are widely quoted but were not checked against an opened page, and must be checked before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees slope and roughness of a landing site before committing, dust blotting out the ground in the last 30 m, gear stroke and footpad sinkage after touchdown, a stability margin while cargo is unloaded, damage to hardware that stands too close to a landing, wheel slip on a climb, and a docking ring that either catches or does not.

Owned here: terrain, soil and surface properties, landing gear, contact forces, airbags, splashdown loads, deck motion as felt by the gear, tower catch, docking, berthing, arms, plume effects on the ground, wheels, and walking speed.

Not owned: guidance down to the surface and hand flying (05), engine thrust and its tail-off (02), structural margins of the vehicle above the leg attachments (03), wind, air and sea state (04), crew injury (07), whether a part breaks (10).

**Left out.** Individual soil grains and landslides, footpad shape and tilt, slack in a crushed strut when its load reverses, soil creep over months, freezing of pads into ice, wheel suspension dynamics, bridle dynamics below a skycrane, and flexible vehicle modes during the contact itself (03 receives the loads and rings its own modes). Each costs accuracy in the footpad's last few centimeters or needs data that does not exist.

## 2. Fidelity decisions

| Effect | Level | Label | Error left behind |
|---|---|---|---|
| Terrain at and above data spacing | F0, data | Measured | The data's own error, 1 to 100 m vertically by body |
| Terrain below data spacing | F1 | Established statistics, Tuned roughness per unit | Right on average, not the real rocks. rms slope within 5% of the target law |
| Soil bearing, friction | F2 | Established form | Factor of 2 on soil strength between spots a meter apart. The game draws this spread rather than hiding it. |
| Crushable, gas and hydraulic struts | F2 | Established | 1% on stroke for given loads. Elastic stiffness and damping are Tuned. |
| Tip-over | F2 from contact, F0 for display | Established | 3% against the rigid criterion. The display is conservative when legs crush, optimistic when the gear has already stroked unevenly. |
| Plume erosion in vacuum | F1 | Established law, fitted friction | About a factor of 2 on mass |
| Plume in an atmosphere, deep cratering | F1 | Tuned | Order of magnitude on crater depth |
| Wheels | F2 | Established | Climbs 3.6° steeper than test data. Energy per kilometer unconfirmed. |
| Splashdown | F1 | Established, unconfirmed against flight | ±30% between the two standard added-mass rules |
| Airbags | F1 | Established | ±30% on peak load |
| Small-body surfaces | F1 | Tuned to one landing | Factor of 5 between bodies |
| Docking capture and loads | F2 | Established limits, Tuned ring stiffness | 20% on peak load |
| Tower catch, deck motion | F2 | Tuned | No public load data |
| Walking | F0 | Established | ±20% between people |

**Why F2 for contact.** A closed-form touchdown rule would tell the player "landed" or "crashed". The time-stepped model shows which leg stroked, how far the pad slid, and that 5° more slope would have been fatal.

## 3. Models

Gravity is from [constants](reference/constants.md) through ENV. All contact runs in the local frame, with the ground plane's outward normal $\hat n$. $R$ is the matrix that turns vehicle axes into local axes.

### SRF-M1 Terrain

Height at a point is measured data plus generated detail plus discrete objects:

$$h(x,y)=h_{data}(x,y)+h_{detail}(x,y)+\sum h_{craters}+\sum h_{rocks}$$

**Data.** Bicubic interpolation of the best public elevation grid, tiled per body.

| Body | Base grid | Finer patches | Vertical error |
|---|---|---|---|
| Moon | LOLA and Kaguya merge, 59 m, latitudes to 60° [10] | LOLA polar grids, 5 to 20 m (unconfirmed) | 3 to 4 m (unconfirmed) |
| Mars | MOLA, 463 m (unconfirmed) | HRSC 50 m, HiRISE 1 m at landing sites (unconfirmed) | 3 m; 0.2 m in HiRISE (unconfirmed) |
| Earth | 30 m global radar grid (unconfirmed) | 1 m surveys at launch and landing sites | 4 m (unconfirmed) |
| Mercury | 665 m (unconfirmed) | None | tens of meters |
| Venus | Magellan radar, about 5 km (unconfirmed) | None | 100 m |
| Others | Shape model or best flyby image grid | None | Set per body in document 14 |

Known sites that players will revisit (Apollo, Starbase, Cape Canaveral, Jezero) need patches of 2 m or better.

**Detail.** Let $d_0$ be the local grid spacing, $s_0$ the rms slope measured at that spacing (a tangent) and $H$ the Hurst exponent, which sets how slope grows as the baseline shrinks: $s(d)=s_0(d/d_0)^{H-1}$. Detail is a sum of $N$ octaves of gradient noise $\nu$:

$$h_{detail}=\sum_{o=0}^{N-1} A_H\,s_0\,d_0\,2^{-Ho}\;\nu_o\!\left(\frac{2^o x}{d_0},\frac{2^o y}{d_0}\right),\qquad N=\left\lceil\log_2\frac{d_0}{0.1\text{ m}}\right\rceil$$

$\nu$ is standard two-dimensional gradient noise with unit gradients and the fade $6t^5-15t^4+10t^3$. The gradient direction at each lattice corner is $2\pi u$, where $u$ comes from the splitmix64 integer hash of (body seed, octave, corner indices). The octave-0 lattice is the data grid itself, so every octave is zero at the measured points and the data are never altered. $A_H$ is 1.25, 0.883 and 0.432 for $H$ = 0.6, 0.8 and 0.95, linear between; these are computed, not Tuned. For grids coarser than 100 m, statistics must be taken from the nearest unit that has fine data.

| Unit | rms slope at 20 m | $H$ | Label |
|---|---|---|---|
| Lunar mare | 4° | 0.8 | Tuned to published medians of about 2° at 17 m (unconfirmed) |
| Lunar highland | 10° | 0.95 | Tuned to published medians of about 7.5° at 17 m (unconfirmed) |
| Mars plains (chosen landing sites) | 3° | 0.8 | Tuned |
| Mars rough | 10° | 0.8 | Tuned |
| Earth, ice moons, other | From data at the nearest fine patch | 0.8 | Tuned |

**Craters** from 0.5 m across to twice the data spacing are drawn per 100 m tile from a Poisson count keyed by the tile's hash, with density $N(>D)=0.079\,D^{-2}$ per m² ($D$ in m), the equilibrium density of old lunar surfaces (unconfirmed): 79,000 over 1 m, 790 over 10 m and 7.9 over 100 m in each square kilometer. Diameters come from $D=D_{min}u^{-1/2}$ with $u$ uniform on 0 to 1. The depth is $\Delta=D(0.05+0.15u'^3)$ with a second draw $u'$. With $x$ the distance from the center in rim radii, height is $\Delta(x^2-0.8)$ inside the rim and $0.2\,\Delta\,x^{-3}$ outside (Tuned). Measured slopes already include craters, so the tile builder scales $A_H$ down until detail plus craters meets the slope law. On Mars multiply the density by 0.1, on Venus, Earth and Titan by 0.

**Rocks** follow the exponential model fitted to Mars landing sites [9]. The fraction of ground covered by rocks wider than $D$ is

$$F_k(D)=k\,e^{-q(k)D},\qquad q(k)=1.79+\frac{0.152}{k}\quad(D\text{ in m; constants unconfirmed}),\qquad N(>D)=\int_D^\infty\frac{4kq}{\pi D'^2}e^{-qD'}dD'$$

Rock height is $0.5D$ (Tuned). With $k$ = 5%, 10% and 20% there are 0.04, 0.31 and 1.21 rocks over 1 m per 100 m², so four pads covering 10 m² meet one in 0.4%, 3% and 11% of blind landings. Lunar mare uses $k$ = 2%, rays and fresh rims 10% (Tuned).

**Collision query.** Each pad stores a local plane (height and normal), sampled at first contact and again after every 0.1 m of slide. Rocks and craters are looked up in the pad's tile and its eight neighbors.

Validity: baselines from 0.1 m to the data spacing. Below 0.1 m the soil model takes over. State: none. About 1,500 floating-point operations per query.

### SRF-M2 Soil

The soil under a pad of half-width $b$ (m) and area $A$ (m²) carries at most

$$Q(z)=A\left[p_0+\left(\frac{k_c}{b}+k_\phi\right)z^n+C_d\,\rho_s v_n^2\right]$$

where $z$ is sinkage (m), $v_n$ the speed into the ground (m/s, zero when rising) and $C_d$ = 1 (Tuned). The last term is the inertia of the displaced soil. It is 0.4 kN on one lunar module pad at Apollo 11's descent speed and 10 kN at the 3.05 m/s design limit, and is left out of the checks. Sideways it carries at most

$$T(z,N)=\mu N+B\,z,\qquad B=2cD_p\sqrt{K_p}+\tfrac12\rho_s g K_p D_p z,\qquad K_p=\tan^2\!\left(45^\circ+\tfrac{\phi}{2}\right)$$

with $N$ the normal load (N), $c$ cohesion (Pa), $\phi$ friction angle, $\rho_s$ density (kg/m³) and $D_p$ the pad width (m). The $B$ term is soil piled against the side of a sunken pad.

| Surface | $k_c$, N/m² | $k_\phi$, N/m³ | $n$ | $c$, Pa | $\phi$ | $\mu$ on metal | $\rho_s$, kg/m³ | $K$, mm | Label |
|---|---|---|---|---|---|---|---|---|---|
| Lunar soil, nominal | 1,400 | 820,000 | 1 | 170 | 35° | 0.4 | 1,600 | 18 | Established [4], $\mu$ from [2] |
| Lunar, soft spot (10% of ground) | 0 | 300,000 | 1 | 50 | 31° | 0.4 | 1,350 | 25 | Tuned |
| Mars, sand or drift | 1,400 | 820,000 | 1 | 300 | 30° | 0.4 | 1,400 | 18 | Tuned |
| Mars, crusted soil | 1,400 | 2,000,000 | 1 | 1,000 | 35° | 0.5 | 1,600 | 18 | Tuned |
| Rock, ice below 150 K, concrete, steel deck | $Q$ = 10 MPa × $A$ | | | | | 0.6; ice 0.3 | | | Tuned |
| Loose asteroid surface | $p_0$ = 100 Pa | 0 | 1 | 1 | 40° | 0.6 | 500 | 18 | Fitted, SRF-M10 |
| Comet crust | $p_0$ = 1,000 Pa | 0 | 1 | 100 | 30° | 0.4 | 500 | 18 | Tuned |

The lunar row is the middle of the preliminary-design range for the Apollo rover: $k_c$ 0 to 0.4 lb/in² , $k_\phi$ 3.0 lb/in³, $c$ 0 to 0.05 lb/in², $\phi$ 35 ± 4°, $K$ 0.7 ± 0.3 in [4]. It agrees within a factor of 1.6 with an earlier NASA model of the lunar module pad, quoted in [1]: 350 kN per meter of sinkage, or 505 kPa/m over the pad area, against 823 kPa/m here. That model's side-plowing coefficient of 1,454 N/m corresponds to $c$ = 400 Pa, just above the 345 Pa top of the range.

Each site draws $k_\phi$ from a log-normal spread with a factor of 1.5 per standard deviation, correlated over 5 m (Tuned). Slopes steeper than $\phi$ don't hold loose soil and are given the rock row.

### SRF-M3 Ground contact

Used by footpads, wheels at rest, hull points and dropped hardware. A contact point at $X$ (m) with velocity $V$ (m/s) owns an **anchor** $A$, the place on the ground it is stuck to. The ground is a spring $k_u$ (N/m) and damper $c_u$ (N s/m) between $X$ and $A$. When the spring asks for more than the soil can give, the anchor moves. That is the whole model: downward anchor motion is sinkage, sideways motion is slip, and an unloaded anchor stays where it is as a footprint.

A hull point has no mass of its own. $X$ and $V$ are fixed to the hull, so in steps 6 and 7 below $V_2=V$ and $\beta=1$. It uses the skin's local crush load (from 03) as a further upper limit on $N$, and that load over 1 cm as $k_u$. Up to 16 hull points per vehicle: nozzle rims, tank corners, nose.

**Contact starts** when $X$ falls below the local surface, or below the footprint if it lands within one pad radius of it. **Contact ends** when $X$ rises above $A$ along $\hat n$. The ground never pulls.

### SRF-M4 Landing gear

A leg has one main strut from the hull to the pad and up to two side struts that join the main strut at distance $d$ (m) from the pad. The model covers the Apollo cantilever gear, the folding A-frame of a returning booster (main strut plus two side members at the pad, $d$ = 0) and a plain vertical leg (no side struts, with $|f-C_0\hat a|$ limited by the leg's bending strength). $d$ shortens as the main strut crushes, $d=d_0-s_0$, and never drops below 0.2 m on gear of the Apollo type.

Pad position $X$, pad velocity $V$ and lumped pad mass $m_p$ are states. So is $p$, the pad's position in vehicle axes when unloaded, which changes only when a strut crushes. With $r=X-x_{cg}$, one step of length $\Delta t$ (1 ms) is:

1. Deflection and hull velocity at the pad: $e=r-Rp$, $\;v_b=v+\omega\times r$.
2. Trial pad velocity with both springs and dampers active. $\chi$ is 1 in contact and 0 in the air:

$$V_1=\frac{\frac{m_p}{\Delta t}V+m_p g+\chi k_u(A-X)-k_s e+c_s v_b}{\frac{m_p}{\Delta t}+c_s+\chi c_u},\qquad f=k_s e+c_s(V_1-v_b)$$

3. Member loads. $\hat a$ points from the pad to the top of the main strut, $L$ is its length and $u_1',u_2'$ are the side-strut unit vectors with their part along $\hat a$ removed. Main strut compression is $C_0=f\cdot\hat a$. The side loads solve $C_1u_1'+C_2u_2'=\lambda\,(f-C_0\hat a)$ with $\lambda=L/(L-d)$, the lever of the main strut about its top joint (a 2 × 2 system).
4. Limits. $C_0\le F_0(s_0)$, with no limit in extension, where a stop takes the load, and each side load is kept between $-F_t(s_t)$ and $F_c(s_c)$. $F$ is the crush load of the current stage at stroke $s$. The limited loads give $f^*=C_0\hat a+(C_1u_1'+C_2u_2')/\lambda$.
5. Crushing. The pad's unloaded position moves by

$$\delta=\frac{f-f^*}{K_p},\qquad K_p=\left(k_s+\frac{c_s}{\Delta t}\right)\frac{m_p/\Delta t+\chi c_u}{m_p/\Delta t+c_s+\chi c_u},\qquad p\leftarrow p+R^T\delta$$

   Strokes grow by $\delta\cdot\hat a$ on the main strut, and by the part of $\delta$ along $u_j'$ divided by $\lambda$ on each side strut that reached its limit. The last factor in $K_p$ carries the reaction of the pad and ground damper. Without it, strokes come out short and depend on the step size.
6. Ground. $V_2=V+\Delta t\,(g-f^*/m_p)$, $\beta=1+c_u\Delta t/m_p$, $K_g=(k_u+c_u/\Delta t)/\beta$. Normal load $N=[k_u(A-X)-c_uV_2]_n/\beta$. If $N>Q(z)$, lower the anchor by $(N-Q)/(K_g+Q')$, where $Q'=dQ/dz$, and reduce $N$ to match. Never let $N$ go below zero.
7. Side load $T=[k_u(A-X)-c_uV_2]_t/\beta$. If $|T|>T(z,N)$, slide the anchor by the excess over $K_g$ and scale $T$ down to the limit.
8. The hull receives $f^*$ at $X$. The pad receives the ground force minus $f^*$ plus its weight. Advance velocities first, then positions, then the quaternion by the exact rotation $\omega\Delta t$, then normalize it.

Pad mass is subtracted from hull mass, and forces are equal and opposite, so linear momentum is conserved to rounding.

**Stiffness and damping rules (Tuned).** $k_s$ is the highest crush load divided by 1 cm, $k_u=2k_s$, and each damper is critical-ratio 0.5 on the vehicle mass per leg: $c=\sqrt{k\,M/n_{legs}}$. Stability at 1 ms needs $\Delta t\sqrt{(k_s+k_u)/m_p}\le0.8$, so a lighter pad is given the mass that meets it. The lunar module gear sits at 0.70 with its real pad mass.

**Strut types.**

| Type | Limit $F(s)$ | Use |
|---|---|---|
| Crushable honeycomb | Constant per stage, then a hard stop at full stroke. Not reusable. | Apollo, small landers, emergency cores in booster legs |
| Gas and hydraulic | $F=p_g A_p(1-s/s_g)^{-1.2}+C_h\dot s^2$. Step 5 becomes a quadratic: $\delta=2x/(K_p+\sqrt{K_p^2+4C_hx/\Delta t^2})$ with $x=f-F(s)$. If $x<0$ and $s>0$ the strut extends by the same formula with $|x|$, a minus sign and 5 times the $C_h$. | Reusable landers, tower catch arms |
| Rigid | No limit until the member breaks | Fixed legs |

$p_g$ is gas pressure (Pa), $A_p$ piston area (m²), $s_g$ gas column length (m), $C_h$ the orifice constant (N s²/m²).

**Reference gear: Apollo lunar module** [1], [2].

| Quantity | Value |
|---|---|
| Vehicle mass at design landing; center of mass above pads | 7,063.5 kg; 3.62 m |
| Inertia about vehicle X (up through the hatch), Y, Z | 16,492, 17,409, 20,800 kg m² |
| Pad radius from axis; pad diameter; height of main strut top joint | 4.242 m; 0.94 m (about 3 ft); 2.874 m at 3.061 m from the axis |
| Side strut hull joints | 1.19 m up, 2.996 m out, 2.239 m apart |
| Side strut joint on main strut | 1.157 m above the pad ball, which is 0.10 m up |
| Main strut crush | 20,017 N for 0.254 m, then 42,358 N to 0.812 m |
| Side strut, compression | 20,017 N to 0.305 m |
| Side strut, tension | 2,224 N for 0.102 m, then 22,241 N to 0.407 m |
| Pad plus sliding piston | 24.6 kg |
| Design touchdown | 7 ft/s (2.13 m/s) down with 4 ft/s (1.22 m/s) sideways, 10 ft/s (3.05 m/s) down with less; 6° tilt; 12° effective slope |

**Sizing a player's gear.** With strut force $n_g$ times the vehicle's local weight, stopping from $v$ needs a stroke $s=v^2/(2(n_g-1)g)$. For 3 m/s and $n_g$ = 3 that is 1.4 m on the Moon and 0.6 m on Mars. A booster stopping from 6 m/s on Earth at $n_g$ = 5 needs 0.46 m. Low gravity needs longer legs for the same load factor, which is why lunar gear is designed to a load instead.

State: 18 values per leg (pad position and velocity 6, anchor 3, unloaded position 3, strokes 5, contact flag 1). About 400 operations per leg per step. Longest step 1 ms.

### SRF-M5 Settling and freezing

A vehicle is **settled** when, for 0.5 s of simulation time, its speed is below 1 mm/s, its rotation below 0.1 mrad/s, no pad has slipped, and thrust is below 5% of weight. On small bodies the speed limit is the smaller of 1 mm/s and $0.01\sqrt{g\,D_p}$. It is then **frozen**: its pose is fixed in the body-fixed frame and the contact model stops. The remaining kinetic energy, at most 4 mJ for a lunar module, is booked as heat in the pads. All leg states are saved, so waking restarts from the same loads.

While frozen, three margins are recomputed whenever mass changes by 1%, the center of mass moves 2 cm, or wind or thrust changes by 5% of weight:

| Margin | Definition | Wakes at |
|---|---|---|
| Tip | Angle from the resultant of weight, wind and thrust to the nearest edge of the pad polygon, seen from the center of mass | Below 2° |
| Slip | $\mu N/T$ over all pads | Below 1.2 |
| Bearing | $Q(z_{max})/N$ at the worst pad, with $z_{max}$ half the pad width. A pad that sank slowly always has $Q(z)=N$, so the current sinkage says nothing. | Below 1.5 |

It also wakes on engine start, on a hit from another object, and when a player boards controls. A lunar module at rest on level ground presses on its pads with 4.1 kPa.

### SRF-M6 Tip-over criterion

This feeds landing-site maps, autopilot limits and warnings. The contact model decides the real outcome. For $n$ equal legs reaching $r_f$ from the axis, center of mass at height $h$ above the pads, mass $M$ and inertia $I$ about the tipping axis through the center of mass:

$$r_t=r_f\cos\frac{\pi}{n},\quad \ell=\sqrt{r_t^2+h^2},\quad \theta_s=\arctan\frac{r_t}{h},\quad v_{trip}(\alpha)=\frac{\sqrt{2(I+M\ell^2)Mg\ell\,[1-\cos(\theta_s-\alpha)]}}{Mh}$$

For a square gear tipping over two legs, $I$ is the mean of the two sideways inertias. $\alpha$ is the slope and $\theta_s$ the steepest slope on which it stands. $v_{trip}$ is the downhill speed that, if the pads are caught at once, carries the center of mass just over the downhill edge. It uses conservation of angular momentum at the catch and energy afterwards. In the table, inertia is a uniform rod's (41 m booster, 50 m crew lander) or $M$ × 1.2 m² for the 1.9 t lander.

| Vehicle (mass and shape assumed except the first) | $\theta_s$ | $v_{trip}$ at 0°, 5°, 10°, 15°, m/s |
|---|---|---|
| Apollo lunar module, 7.06 t | 39.6° | 2.58, 2.26, 1.94, 1.62 |
| Tall lander, 1.9 t, 6 legs at 2.3 m, mass 2.0 m up, Moon | 44.9° | 1.92, 1.68, 1.44, 1.20 |
| Crew lander, 120 t, 4 legs at 7 m, mass 20 m up, Moon | 13.9° | 1.76, 1.13, 0.49, 0 |
| Empty booster, 25 t, 4 legs at 9 m, mass 12 m up, Earth | 27.9° | 8.37, 6.89, 5.40, 3.91 |

What the contact model adds is that legs crush and pads slide. At 2.13 m/s descent the lunar module model tips at these downhill speeds:

| Slope | 0° | 6° | 12° | 20° |
|---|---|---|---|---|
| Rigid criterion | 2.58 | 2.20 | 1.81 | 1.30 |
| Pads caught (against rocks), two legs downhill | 3.4 | 2.9 | 2.1 | 0.9 |
| Pads caught, one leg downhill | over 4 | 3.9 | 2.9 | 1.6 |
| Friction 0.4, either way | over 4 | over 4 | over 4 | over 4, but it slides away |

Crushing helps on gentle slopes, because the struts absorb the sideways energy. On steep ones it hurts, because the downhill legs shorten and tilt the vehicle further. The planning display therefore uses $v_{trip}$ up to 15° and $0.7\,v_{trip}$ above, and assumes caught pads.

### SRF-M7 Plume effects on the ground

**Vacuum plume at the surface.** One engine, or a cluster closer together than its height, of total thrust $F$ (N), height $h$ (m) of the nozzle, exit Mach number $M_e$, ratio of specific heats $\gamma$, gas constant $R_s$ (J/(kg K)) and chamber temperature $T_0$ (K). At radius $r$, with $\cos\theta=h/\sqrt{h^2+r^2}$ and $\kappa=\gamma(\gamma-1)M_e^2$:

$$P_0=\frac{\kappa+2}{2\pi}\frac{F}{h^2},\quad P=P_0\cos^{\kappa+4}\theta,\quad T_g=T_0\left(\frac{P}{P_0}\right)^{\frac{\gamma-1}{\gamma}},\quad v_g=\sqrt{\frac{2\gamma R_s}{\gamma-1}(T_0-T_g)},\quad \rho_g=\frac{P}{R_sT_g}$$

This is a source flow followed by isentropic spreading from the stagnation point, in the manner of Roberts [8]. The checks use $\gamma$ = 1.3, $M_e$ = 5, $T_0$ = 3,000 K and 20.5 g/mol for the lunar module (Tuned; the flight values come from 02).

**Erosion.** The mass lifted per area and time is [3]

$$\dot m=\rho_s\,\varepsilon\,\frac{\Phi-\Phi_{th}}{\rho_s g D_l+\alpha_c}\ \text{ for }\Phi>\Phi_{th},\qquad \Phi=\frac{\rho_g u^2 v_{th}}{12}$$

with efficiency $\varepsilon$ = 0.0029, threshold $\Phi_{th}$ = 0.123 W/m² [7], lift height $D_l$ = 1.5 $D_{84}$ = 0.27 mm, and $\alpha_c$ the cohesive energy density (J/m³). $v_{th}=\sqrt{8R_sT_g/\pi}$ is the molecular speed. $u$ is the gas speed one grain above the soil, inside the boundary layer. The source gives it through the wall shear $\tau=\rho_g u v_{th}/6$; closing that with a friction coefficient, $\tau=\tfrac12C_f\rho_gv_g^2$, gives

$$\Phi=\frac{3C_f^2\rho_g v_g^4}{4v_{th}},\qquad C_f=0.00185$$

$C_f$ is **fitted** so that $\Phi$ reaches the threshold at 31.5 m under 13 kN, the height where dust first appeared in the Apollo 16 film [7]. Its value is typical of a turbulent boundary layer.

The soil hardens with depth: $\rho_s(z)=1800-700\,e^{-z/0.068}$ kg/m³ and $\alpha_c=0.35\,e^{(\rho_s-1100)/\Lambda}$ with $\Lambda$ = 160 kg/m³, **fitted** to the reported scour of about 6 cm at 1 to 2 m radius [7]. Without hardening the model digs a pit that no photograph shows.

State: scour depth in 48 rings from 0.3 to 200 m, stored with the site. Stepped at 0.1 s, about 3,000 operations. For the lunar module descending at 0.7 m/s (assumed) from 31.5 m to cutoff at 1.5 m it removes 22 t at up to 840 kg/s. Descending at 0.3 m/s removes 41 t, and at 1.5 m/s 12 t: hovering low is what moves soil.

**Dust and sight.** Dust leaves in a sheet 1 to 3° above the ground. Looking down through it at radius $r$, the optical depth is $\tau_d=\dot M\,S\,/\,(4\pi r v_p)$, with $\dot M$ the total rate (kg/s), $S$ = 500 m²/kg the soil's specific surface (unconfirmed) and $v_p$ the dust speed: 300 m/s at 5 m rising to 600 m/s at 20 m (Tuned). At the peak rate this is above 20 at 5 m and about 3 at 20 m, so the ground under the vehicle is invisible and the ground 20 m out is a blur. Document 05 receives $\tau_d$ along each sensor's line of sight. Above 1, optical and laser sensors see dust. Radar is unaffected.

**Hardware nearby.** Mass per area striking a vertical face at distance $D$, for a total $M_s$ of soil removed: $\Psi=M_s/(2\pi D^2\tan3^\circ)$. One Apollo landing puts 2.5 kg/m² on a face 163 m away, about the distance from Apollo 12 to Surveyor 3 (unconfirmed). There is no air to stop it, so doubling the distance only quarters it. A berm or crater rim that blocks the line of sight removes 95% (Tuned). $\Psi$ and $v_p$ go to 10 as abrasion, and the dust that sticks goes to 06 as coverage.

**In an atmosphere (Tuned).** Air keeps the plume narrow. The jet expands to ambient pressure $p_a$ at Mach number $M_j$, where $M_j^2=\frac{2}{\gamma-1}[(p_c/p_a)^{(\gamma-1)/\gamma}-1]$ and $p_c$ is chamber pressure. Its ground pressure is $P_0=\gamma p_aM_j^2$ out to 8 jet diameters, then falls as (height)⁻², with jet diameter $\sqrt{4F/(\pi P_0)}$. Use the larger of this and the vacuum formula. For erosion, put into the radial formulas the height at which the vacuum formula gives this $P_0$. On Mars this gives 37 to 44 kPa at the ground. It arrives undiminished from heights up to 2.6 m for a 3 kN rover engine, and up to **65 m** for a 2.3 MN engine.

**Deep cratering (Speculative).** If $P_0$ exceeds the soil's bearing pressure $46c_{10}$, with $c_{10}$ = 500 Pa the cohesion 10 cm down (so 23 kPa), the ground under the jet fails instead of eroding grain by grain. The pit deepens at $0.01\sqrt{(P_0-23\text{ kPa})/\rho_s}$ and widens to keep a 35° wall. Apollo at engine cutoff reached 11 kPa and stayed below the limit. Landers with a few hundred tonnes of thrust on Mars exceed it for the whole final descent. No one has landed anything near that size, and rocks thrown back at the engines are the main hazard.

**Launch and landing pads.** A concrete or steel pad does not erode by the law above. Heat into it goes to its ledger: bare concrete spalls 2 mm per second at 10 MW/m², in proportion (Tuned). Water-cooled steel is undamaged while water flow exceeds absorbed heat divided by 2.6 MJ/kg. A flame trench turns the exhaust away and leaves 10% of the heat (Tuned). Sound suppression belongs to 03.

### SRF-M8 Wheels

For a wheel of radius $r_w$, full width $b$ (not the half-width of SRF-M2), load $W$ and slip $s$ (0 to 1), with $k=k_c+bk_\phi$:

$$z=\left[\frac{3W}{(3-n)\,k\,\sqrt{2r_w}}\right]^{\frac{2}{2n+1}},\quad R_c=\frac{k\,z^{n+1}}{n+1},\quad \ell=\sqrt{2r_wz},\quad H=(b\ell c+W\tan\phi)\left[1-\frac{K}{s\ell}\left(1-e^{-s\ell/K}\right)\right]$$

$z$ is sinkage, $R_c$ the soil's rolling resistance (N), $\ell$ the contact length and $H$ the thrust (N). Slip is found by 40 bisections of $H(s)=R_c+W\tan\alpha$, with $W$ the load normal to slope $\alpha$. If full slip is not enough, the wheel digs in: it sinks $0.1\,s\,\omega r_w$ per second (Tuned) and the rover stops. Battery energy per meter is $\sum(R_c+W\tan\alpha)/[\eta(1-s)]$, with drive efficiency $\eta$ = 0.6 (Tuned).

| Slope, Apollo rover (707 kg, wheels 0.41 × 0.23 m) | 0° | 5° | 10° | 15° | 20° | 25° |
|---|---|---|---|---|---|---|
| Slip | 5% | 10% | 17% | 26% | 41% | 76% |
| Energy, W h/km | 63 | 118 | 181 | 263 | 403 | 1,135 |

**Speed.** Top speed is the smallest of motor power divided by resistance, the rollover speed in a turn $\sqrt{g\,r_{turn}\,t_w/2h}$ ($t_w$ track width, $h$ center-of-mass height), and the speed at which bumps lift a wheel, $v=1.3\sqrt{g\,r_w/s_{1m}}$ with $s_{1m}$ the rms slope (a tangent) at 1 m. The 1.3 is Tuned to the Apollo rover's 9 to 13 km/h [4] and gives 10.7 km/h on lunar mare. Rover state: 13 for the body plus 3 per wheel; about 150 operations per wheel per step at 10 ms.

Validity: loads that sink the wheel less than a third of its radius. Beyond that the wheel is stuck.

### SRF-M9 Splashdown and airbags

**Water.** Water density is $\rho_w$ (1,025 kg/m³ at sea). A blunt base of curvature radius $R_b$ (m) and edge radius $a_{max}$ entering at vertical speed $V$ picks up added water mass $m_a$. With wetted radius $a=\sqrt{2wR_bz}$ up to $a_{max}$:

$$m_a=\tfrac43\rho_w a^3,\qquad (M+m_a)\,\dot v=Mg-\frac{dm_a}{dz}v^2-[a=a_{max}]\,\tfrac12\rho_w\pi a^2v^2$$

Here $dm_a/dz=2\rho_w(2wR_b)^{3/2}\sqrt z$ until the edge is wet and zero after. $w$ = 1 is von Karman's rule and $w$ = 1.5 Wagner's, which counts the water piled up at the edge. A flat entry of a 5.3 t Apollo command module at 9.5 m/s peaks at 19 g by the first and 28 g by the second. The game uses their mean, solved offline into a table over speed, mass and tilt. Tilt $\beta$ multiplies the peak by $\cos^2(2\beta)$ down to 0.35 (Tuned). Wave slope adds to $\beta$ and wave heave to $V$, both from 04. After the impact the vehicle floats on a buoyancy spring; capsize belongs to its shape table.

**Airbags.** A sphere of radius $R_a$ pressed in by $s$ has contact area $A=\pi(2R_as-s^2)$ and volume $V_b=\tfrac43\pi R_a^3-\pi s^2(R_a-s/3)$. Gas pressure is $p=p_i(V_{b0}/V_b)^{1.4}$ and force is $(p-p_a)A$. Venting bags lose mass through an orifice above a set pressure; sealed ones bounce with 0.75 of the speed returned (Tuned). A 360 kg lander at 14 m/s in a single 2.6 m sphere at 6.9 kPa gauge peaks at 25 g over 0.83 m. Real clustered bags are softer. The bag tears when it touches rock taller than the remaining gap.

### SRF-M10 Small bodies

Where $g$ is below about 0.01 m/s², weight stops mattering and three things change.

1. **Rebound decides.** If the outward speed after contact exceeds local escape speed the vehicle is gone. The display compares the two before touchdown. For rebounds below escape speed, document 01 flies the hop.
2. **Soil resists with strength, not weight.** OSIRIS-REx met Bennu at 0.10 m/s with 1,391 kg behind a 0.08 m² head. Force stayed under 10 to 15 N and the speed fell 0.4 cm/s in the first 0.7 s [5]. That is a constant 99 Pa, the source of $p_0$ in SRF-M2. Carried on unchanged, the same pressure puts the head 0.50 m deep when the thrusters fired after 6 s, against 0.49 m reported (unconfirmed). At that pressure alone it would have needed 17.5 s to stop.
3. **Holding on needs a device.** Harpoons, screws, or a hold-down thruster. Anchors hold $2c_{10}$ times their buried side area (Tuned).

The Bennu pressure is one landing on one asteroid. Other bodies draw $p_0$ log-uniformly between 20 and 2,000 Pa. **Speculative** for any body not yet touched.

### SRF-M11 Docking, berthing and arms

**Capture conditions** from the International Docking System Standard, all at once [6]:

| Quantity | Limit |
|---|---|
| Closing speed | 0.05 to 0.10 m/s |
| Sideways speed | 0.04 m/s |
| Pitch and yaw rate together; roll rate | 0.20°/s; 0.20°/s |
| Sideways offset | 0.10 m |
| Pitch and yaw error together; roll error | 4°; 4° |

**Sequence.** Free → contact → soft capture → damped → retracted → hard capture. At ring contact, all limits met gives capture. Below 0.05 m/s the latches don't trip and the ring pushes back with half the speed (Tuned). Outside an angle or offset limit by less than 50%, capture probability falls linearly to zero (Tuned). Above 0.10 m/s the ring still catches and loads grow in proportion, so 25 t reaches the 6,500 N limit at 0.21 m/s. Farther out of line, petals and hull touch, and SRF-M3 hull points take over with 1,000 to 3,500 N allowed on a guide petal [6].

**Soft capture** connects the two vehicles by a six-axis spring and damper at the ring. Along each axis $F=k_rx+c_r\dot x$ with $k_r$ = 20 kN/m sideways and along, 7 kN m/rad in bending and 4 kN m/rad in roll, and $c_r=1.4\sqrt{k_r\mu_e}$ (Tuned), where $1/\mu_e=1/m_1+1/m_2+(r_1\times\hat u)^2/I_1+(r_2\times\hat u)^2/I_2$ is the effective mass at the ring along axis $\hat u$. The step is 1 ms and 13 state values per vehicle.

| Arriving at 0.10 m/s on a 350 t station | Energy | Peak load | Ring stroke |
|---|---|---|---|
| 5 t | 25 J | 1.4 kN | 2.3 cm |
| 15 t | 72 J | 2.4 kN | 3.9 cm |
| 25 t | 117 J | 3.0 kN | 4.9 cm |

**Load limits** [6]:

| Load | Soft capture | Hard capture, station | Hard capture, trans-lunar stack |
|---|---|---|---|
| Tension | 3,900 N | 17,700 N | 100,000 N |
| Compression | 3,500 N static, 6,500 N up to 0.1 s | 17,700 N | 300,000 N |
| Shear | 3,200 N | 16,700 N | 10,000 N |
| Torsion | 1,500 N m | 15,000 N m | 15,000 N m |
| Bending | 2,800 N m | 68,700 N m | 40,000 N m |

**Hard capture** takes 5 minutes after the motion has damped (Tuned). Hooks pull 31,300 to 44,340 N each and are good for 50,000 N [6]. With 24 hooks engaged, pressure, seal force and the station's worst tension and bending together use 61% of the preload. The two vehicles then become one body: mass, momentum and angular momentum about the joint center of mass are summed, the energy difference becomes heat, and 03 receives the joint as a beam element with stiffness $k_{ax}$ = 10⁸ N/m and $k_{bend}$ = 10⁷ N m/rad (Tuned). A healthy joint leaks 0.01 kg of air per day (Tuned), reported to 07. Lost hooks open the seal when applied load exceeds the remaining preload.

**Berthing and arms.** An arm is a chain limited by joint speed, tip force and tip torque (F1). The tip follows commands at a speed of $\min(0.37,\ \sqrt{2E_b/m})$ m/s with $E_b$ = 25 J the energy it can brake (Tuned), so 0.02 m/s with 100 t in hand. Capture needs the fixture inside a 0.1 m, 10° cone with relative tip speed below 0.05 m/s (Tuned).

**Spinning targets.** After rigid capture $\omega=(I_1+I_2+I_\mu)^{-1}(H_1+H_2+\mu\,r\times v)$, where $H$ is each body's spin angular momentum, $\mu$ the reduced mass, $r$ and $v$ the relative position and velocity, and $I_\mu$ the inertia of the two centers of mass about their joint one. The arm's wrist must carry the torque that brings them together. If it exceeds its limit the clutch slips and the time to stop grows; if tip force exceeds its limit the grapple lets go.

### SRF-M12 Moving decks, tower catch and skycrane

**Ship deck.** The deck is a moving ground plane. Heave, pitch and roll are each a sum of 8 sine waves with periods from 0.7 to 1.5 times the wave period, with phases from the campaign's keyed random draws. The rms heave is $0.7H_s/4$ and the rms tilt is half the wave slope (Tuned), with $H_s$ the significant wave height from 04. Waves of 2 m and 8 s give a heave speed of 0.27 m/s (1σ), and 4 m gives 0.55 m/s. SRF-M3 uses $V$ minus the deck velocity at the pad. A steel deck has $\mu$ = 0.6, or 0.2 if wet with ice. A landed booster slides when deck tilt plus sway exceed the slip margin of SRF-M5, unless a tie-down is attached.

**Tower catch.** Two arms carry rails on gas and hydraulic struts (SRF-M4). The vehicle hangs from two pins, which are contact points on steel. Mean load for mass $m$ at speed $v$ over stroke $s$ is $m(g+v^2/2s)$: a 250 t booster over 0.3 m needs 2.6 MN at 0.5 m/s, 2.9 MN at 1 m/s and 4.1 MN at 2 m/s. Capture requires each pin within the rail's length and width, arms closed at 0.2 to 1 m/s, and roll within the rail's reach. Default limits are ±1 m along the arm, ±3° in tilt, 1 m/s down and 0.5 m/s sideways (Tuned; the operator has not published them). Its status is Flown for boosters.

**Skycrane.** The rover hangs on three lines that only pull. Touchdown is sensed when descent-stage throttle settles at a lower value for 1 s (Tuned), the lines are cut and the stage flies away. Because the rover lands at a controlled 0.75 m/s (unconfirmed) with engines about 7.5 m higher, its wheels are its landing gear. The main failure is cutting the lines with one wheel still in the air.

### SRF-M13 Walking

People change from walking to running or loping at a Froude number $v^2/(g\,l)$ of about 0.5. With legs $l$ of 0.9 m that is 2.1 m/s on Earth, 1.3 m/s on Mars and 0.85 m/s on the Moon. Traverse planning uses that speed times the suit's mobility factor from 07 and $\cos^4\alpha$ for slope (Tuned), and stops at 25°. The energy cost belongs to 07.

## 4. Behavior under time warp

| Regime | What runs | Hand-off |
|---|---|---|
| Live, Fast | Everything above. Legs become active 1 s before predicted contact. During contact the whole rigid body runs at 1 ms, with slower forces held between their own updates. | Legs start at rest relative to the hull |
| Coast | Frozen vehicles, settled docked stacks, rovers on a planned route | Entered only when settled (SRF-M5) or hard captured |
| Campaign | The same, as ledgers. Landings by delegated jobs or certified tables. | Tables hold touchdown speed, tilt, stroke, soil removed and tip margin |

1. **Contact blocks warp.** Any unsettled contact holds the object in Live or Fast. Soft capture does too.
2. **Conservation.** Freezing moves the vehicle's leftover momentum into the body it stands on, and its leftover kinetic energy into pad heat. Hard capture sums momenta exactly. Soil removed by a plume is stored per site as ring depths and total mass, and is never reset.
3. **Rovers in Coast** take energy and time from a table of SRF-M8 against slope, integrated over the route's slope distribution. A route with any segment steeper than the traction limit is refused. The table must match a Live drive of the same route within 5% of energy.
4. **Events solved in time:** predicted contact, center of mass leaving the pad polygon as cargo moves, hook preload lost, sunrise on ice-bearing ground under a pad (margin recomputed by 06's temperature).
5. **Chance.** Soil strength, rocks and craters are keyed by place, not by visit or time. Deck phases are keyed by vessel and time interval.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Gravity, air density and pressure, wind, wave height and period | Terrain height and normal, slope, soil class, optical depth of raised dust |
| MASS | Mass, center of mass, inertia | Joined mass properties at hard capture; stroke changes pad positions |
| FORCE | | Contact force and moment per leg, hull point, wheel, ring and arm |
| COMMAND | Gear deploy, latch, undock, arm motion, wheel drive and steering | |
| LOAD | Hull crush loads and leg attachment limits from 03 | Strut loads, touchdown acceleration history for 03 and 07 |
| HEAT | | Friction and crush heat in pads, dust coverage fraction for 06 |
| FLUID | | Seal leak of docked joints to 07 |
| HEALTH | Strut friction, latch and hook faults, wheel motor faults from 10 | |
| POWER | Bus state | Wheel motor, arm and latch demand |

The plume model also needs exit Mach number, $\gamma$, gas constant, chamber temperature and pressure, nozzle position and thrust for each engine. No packet has these today.

## 6. Computing cost

| Model | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Rigid body during contact | 13 | 150 | 1 ms |
| Leg, each | 18 | 400 | 1 ms |
| Hull point, each | 4 | 60 | 1 ms, only within 2 m of the ground |
| Terrain query | 0 | 1,500 | On first contact and per 0.1 m of slide |
| Plume and soil | 48 per site | 3,000 | 100 ms |
| Raised dust along sight lines | 0 | 200 per sensor | 100 ms |
| Rover with four wheels | 25 | 750, plus 1,600 for slip at each update | 10 ms |
| Splashdown | 3 | 50 (table) | 1 ms |
| Airbag, each | 4 | 60 | 1 ms |
| Docking ring | 13 per vehicle | 400 | 1 ms |
| Arm | 14 | 300 | 10 ms |
| Frozen vehicle | 18 per leg stored | 0; 200 per margin check | Event |

A four-legged lander with 16 hull points costs about 2,700 operations per step, or 2.7 million per second. Four at once are 11 million per second, a small part of one processor core. Nothing iterates except wheel slip, which always takes 40 bisections.

## 7. Limits that feed the failure model

| Quantity | Limit | Result in 10 |
|---|---|---|
| `gear_stroke` | Design stroke of each strut (lunar module: 0.812 m main) | Strut bottoms. Load then rises until the member breaks. |
| `gear_member_load` | 1.5 times the highest crush load (Tuned) | Leg folds |
| `hull_contact_load` | Skin crush load from 03 | Tank or nozzle damage at that point |
| `hull_clearance` | 0 m between nozzle rim and ground | Nozzle crushed; engine unsafe to restart |
| `tip_margin` | 2° frozen; tipped when the center of mass passes the edge | Topples, then hull contacts decide the damage |
| `pad_sinkage` | One pad diameter | Vehicle needs digging out; ascent force up by $2c_{10}$ times pad side area |
| `ground_pressure` | 23 kPa on lunar and Martian soil (Speculative) | Deep crater, rocks thrown at engines and legs |
| `ejecta_fluence` | 0.1 kg/m² on optics, 1 kg/m² on solar cells and radiators, 10 kg/m² on structure (Tuned) | Abrasion |
| `splash_accel` | From 03 and 07 | Structure or crew injury |
| `airbag_pressure`, `rock_height_under_bag` | Bag rating; remaining gap | Bag bursts |
| `scs_load`, `hcs_load` | Table in SRF-M11 | Ring damage; hook failure |
| `hook_preload` | 31,300 N minimum per hook | Seal opens, leak to 07 |
| `docking_petal_load` | 1,000 to 3,500 N by position [6] | Petal bent, port unusable |
| `arm_tip_force`, `arm_tip_torque` | Arm rating | Clutch slip or lost grapple |
| `wheel_slip`, `wheel_sinkage` | 0.95; one third of radius | Stuck |
| `pad_heat` | Pad design | Spalled concrete, debris at engines |

## 8. Validation cases

"Checked" cases run in [`checks/check_09_surface.py`](checks/check_09_surface.py): 31 comparisons, 29 pass and 2 miss.

| ID | Case | Kind | Computed | Published or exact | Tolerance | Status |
|---|---|---|---|---|---|---|
| SRF-V1 | Two-stage honeycomb stroke at 3.05 m/s, 1 ms step | Analytic | 0.3546 m | 0.3526 m | 2% | Checked, pass |
| SRF-V1 | Pad loads at rest against weight | Analytic | Equal to 10⁻¹⁵ | 1 | 10⁻⁴ | Checked, pass |
| SRF-V1 | Energy one lunar module main strut absorbs | Component | 21,167 ft lbf | 21,200 [2] | 2% | Checked, pass |
| SRF-V2 | 1 ms against 0.25 ms: stroke; slide in 1.5 s | Analytic | 0.258 m; 1.310 m | 0.256 m; 1.301 m | 3%; 5% | Checked, pass |
| SRF-V3 | Speed that tips a rigid-legged lander, slopes 0 to 25° | Analytic | Within −3% to +3% | $v_{trip}$ | 6% | Checked, pass |
| SRF-V3 | Steepest slope it stands on | Analytic | 39.75° | 39.65° | 1° | Checked, pass |
| SRF-V4 | 48 landings at the corners of the Apollo design envelope, 12° slope, ±6° tilt | Component | 0 tip, stroke up to 0.55 m | 0.998 probability of stable landing, stroke below 0.812 m [2] | None may tip | Checked, pass |
| SRF-V5 | Apollo 11: deepest pad penetration | Mission | 6.1 cm | 2.0 to 7.6 cm in photographs [1] | In range | Checked, pass |
| SRF-V5 | Apollo 11: main strut stroke | Mission | 1.3 cm | 0 [1], [2] | 2.5 cm, the photographs' reading error | Checked, pass |
| SRF-V5 | Apollo 11: summed error over all side struts | Mission | 30.3 cm | 25 to 31 cm for five published simulations [1] | Not worse than the worst | Checked, pass |
| SRF-V5 | Apollo 11: side struts, against four published simulations | Mission | 12 to 18 cm summed over eight struts | Those codes miss the photographs by 25 to 31 cm [1] | 31 cm | Checked, pass |
| SRF-V5 | Apollo 11: slide, against the 1972 simulation | Mission | 55 cm | 46 to 56 cm [2] | 5 cm | Checked, pass |
| SRF-V5 | Apollo 11: slide, against the 2026 paper | Mission | 55 cm | Up to 7.6 cm [1] | 5 cm | Checked, **miss** |
| SRF-V6 | rms slope of generated ground, 0.6 to 10 m baselines | Analytic | Worst 4.3% | Power law | 5% | Checked, pass |
| SRF-V6 | Detail at data points; second visit in reverse order | Analytic | 0; 0 | 0; 0 | Exact | Checked, pass |
| SRF-V7 | Soil removed by one Apollo landing | Component | 22 t | 11 to 26 t [7] | In range | Checked, pass; two inputs fitted |
| SRF-V8 | Philae's first hop, 0.325 m/s outward | Mission | 124 min | 111 min (unconfirmed) | 20% | Checked, pass; target unconfirmed |
| SRF-V9 | OSIRIS-REx depth after 6 s | Mission | 0.50 m | 0.488 m (unconfirmed) | 10% | Checked, pass; pressure fitted to the first 0.7 s only, target unconfirmed |
| SRF-V10 | Soft capture of 25 t at 0.10 m/s | Component | 3.0 kN | Below 6.5 kN [6] | Limit | Checked, pass |
| SRF-V11 | Rover slip on level soil | Component | 5.2% | 2 to 5% [4] | 1 point | Checked, pass |
| SRF-V11 | Steepest slope the rover climbs | Component | 26.6° | 18 to 23° in soil tests [4] | 1° | Checked, **miss** |
| SRF-V12 | Command module water impact against model tests, by tilt | Component | | NASA drop tests | 20% | Target |
| SRF-V13 | Mars Pathfinder peak load and first bounce | Mission | | Flight accelerometers | 20% | Target |
| SRF-V14 | Surveyor touchdown strut loads and pad depth | Mission | | Surveyor reports | 20% | Target |
| SRF-V15 | Odysseus and SLIM from their reported touchdown states | Mission | | Both ended off their legs (unconfirmed) | Right outcome | Target |
| SRF-V16 | Rover energy over the Apollo 15 traverse, 27.9 km [4] | Mission | | Battery telemetry | 15% | Target |
| SRF-V17 | Frozen landing after one campaign year against Live | Analytic | | Same pose | 1 mm | Target |

**About the Apollo 11 case.** The gear, mass, speeds, tilt, 4.5° slope and soil set (350 kN/m, $\mu$ = 0.33) are the published ones [1], and no input was adjusted to improve the match. The acceptance limits are the sources' own ranges, but we chose which to use after a first exploratory run. Slide is the largest distance any pad ends from where it first touched. The sources don't say which way the slope faced or define the tilt signs, so all 32 combinations were run and the table gives medians. Across them the slide ranges from 38 to 93 cm. Nor does the paper define a leg's left and right strut. We read them as seen looking outward from the vehicle, because that agrees with all four published simulations within 12 to 18 cm and the opposite reading is off by 31 to 46 cm. With the opposite reading the photograph comparison would be 40 cm, a miss. The engine's fading thrust was left out because its curve is not tabulated.

**The slide miss.** The two sources disagree with each other. The 1972 report's simulation has the pads sliding 46 to 56 cm, and the 2026 paper gives 7.6 cm at most. A friction coefficient of 0.33 under lunar weight needs 39 cm to stop 0.65 m/s, which favors the first. If the photographs do show 7.6 cm, friction alone can't explain it, and $B$ in SRF-M2 must rise. It is an open question (SRF-Q1).

**The erosion case** tests our plume, not the erosion law. The efficiency and the 11 to 26 t come from the same paper, $C_f$ and $\Lambda$ are fitted to other numbers in it, and the answer moves from 12 to 41 t with assumed descent speeds of 1.5 to 0.3 m/s.

**Philae.** The hop uses a comet GM of 666.2 m³/s² and a site radius of 2,400 m, both unconfirmed. Time in flight is sensitive to the radius.

**The climbing miss.** The model gives the soil's full friction angle to the wheel. The tests reached a lower figure because a slipping wheel digs and pushes soil downhill. Route planning should cap slopes at 23° until the slip-sinkage term has been fitted.

## 9. What is uncertain or speculative

1. **Large landers on unprepared ground (Speculative).** Every number for a thrust above 50 kN on the Moon or Mars is an extrapolation. The erosion law's own author says bulk cratering under larger landers can't be predicted yet [7].
2. **Soil at the poles, in permanent shadow, on ice moons and on untouched asteroids (Speculative).** No strength has been measured there. The game draws wide ranges and lets probes narrow them (14).
3. **Tuned contact values:** strut and ground stiffness, damping ratio 0.5. Changing the damping from 0.1 to 0.5 moves the stroke by less than 0.1%.
4. **Dust speed and specific surface.** The optical depth could be wrong by a factor of 3. That doesn't change what the player sees at 5 m, but it does at 20 m.
5. **Tower catch and booster leg loads.** No public data. All limits are Tuned.
6. **Splashdown and airbag models** have not yet been compared with flight data.
7. **Unconfirmed values.** The elevation products, slope medians, crater and rock laws in SRF-M1, the published figures used for Philae (SRF-V8) and for Bennu's depth (SRF-V9), and the skycrane numbers were not checked against an opened source. Those two validation cases don't count as evidence until they are.

## 10. Questions for other teams

- **SRF-Q1 (13).** Which Apollo 11 footpad slide is right, 46 to 56 cm or under 8 cm? Someone needs to measure the photographs or find the original touchdown analysis.
- **SRF-Q2 (foundations, 02).** We need the PLUME packet asked for in PRP-Q1, with nozzle position and chamber temperature added, and engine thrust tail-off after shutdown.
- **SRF-Q3 (foundations).** A GROUND packet is needed: height, normal, slope, soil class and parameters, rock hazard, and the frozen flag with its three margins. ENV should not carry them.
- **SRF-Q4 (foundations, 04).** Who owns sea state? This document needs wave height, period and wave slope at recovery sites. We propose 04, with launch weather.
- **SRF-Q5 (foundations).** The step table gives rigid-body motion 10 ms. During contact and soft capture it must run at 1 ms.
- **SRF-Q6 (03).** Please confirm that leg attachment loads arrive as force histories at 1 ms, and give the stiffness of docked joints and the crush load of hull skin at each hull point.
- **SRF-Q7 (05).** Please confirm landing-guidance dispersions at contact, and that sensors use the dust optical depth in SRF-M7.
- **SRF-Q8 (14).** Starting soil and roughness uncertainty for each body, and which instrument narrows which parameter.
- **SRF-Q9 (11).** Prepared landing pads: which materials, and how much soil removal they prevent. Berms are in SRF-M7.
- **Answer to ORB-Q6 (01).** Terrain tiles will carry a table of the highest elevation in each 1° × 1° tile and for each whole body, computed when the tiles are built and including the largest possible added detail and rock height.

## 11. Sources

1. NASA, *Apollo 11 LM Touchdown Dynamics* verification paper for lunar lander simulation, NTRS 20260001760, 2026. https://ntrs.nasa.gov/api/citations/20260001760/downloads/Apollo%2011%20LM%20Touchdown%20Dynamics%20VnV%20HLS.pdf . Read. Gear geometry, crush loads, soil sets, touchdown state, strut strokes.
2. NASA, *Apollo Experience Report: Lunar Module Landing Gear Subsystem*, TN D-6850, 1972. https://www.nasa.gov/wp-content/uploads/static/history/alsj/tnD6850LMLandingGearSubsytem.pdf . Read in part. Design envelope, energy, friction, Apollo 11 slide.
3. P. Metzger, *Erosion rate of lunar soil under a landing rocket, part 1: identifying the rate-limiting physics*, arXiv 2403.18583, 2024. https://arxiv.org/pdf/2403.18583 . Read. Erosion law.
4. N. Costes, J. Farmer, E. George, *Mobility Performance of the Lunar Roving Vehicle: Terrestrial Studies, Apollo 15 Results*, NASA TR R-401, 1972. https://www.nasa.gov/wp-content/uploads/static/history/alsj/19730008090_1973008090.pdf . Read in part; its energy tables were cut off. Soil values, slip, slopes, speed.
5. K. Walsh and others, *Near-zero cohesion and loose packing of Bennu's near subsurface revealed by spacecraft contact*, 2022. https://pmc.ncbi.nlm.nih.gov/articles/pmid/35857450 . Read.
6. *International Docking System Standard Interface Definition Document*, Revision F, 2022. https://ntrs.nasa.gov/api/citations/20220011643/downloads/IDSS%20IDD%20Rev%20F%20Final_07262022.pdf . Read. Capture conditions and load tables.
7. P. Metzger, *Erosion rate of lunar soil under a landing rocket, part 2: benchmarking and predictions*, arXiv 2403.18584, 2024. https://arxiv.org/pdf/2403.18584 . Read. Efficiency, threshold, mass per landing, scour depth.
8. L. Roberts's plume theory, through P. Metzger and others, *Modification of Roberts' Theory for Rocket Exhaust Plumes Eroding Lunar Soil*. https://arxiv.org/pdf/2104.05198 . Seen in search results, not read.
9. M. Golombek and others, *Rock Size-Frequency Distributions at the InSight Landing Site, Mars*, Earth and Space Science, 2021. https://doaj.org/article/98ae1be227d846ee84e6d8001674918b . Seen in search results, not read.
10. USGS Astrogeology, *Moon LRO LOLA, SELENE Kaguya TC DEM Merge 60N60S 59m*. https://astrogeology.usgs.gov/search/map/moon_lro_lola_selene_kaguya_tc_dem_merge_60n60s_59m . Seen in search results, not read.
