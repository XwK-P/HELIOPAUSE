# 09. Surface contact and landing

This document defines the ground, everything that touches it, and everything that docks. It decides whether a landing holds, slides, sinks, bounces or tips over, what the engine does to the soil underneath, how much dust comes back in through the airlock, and whether two spacecraft latch or push each other away.

**Main decisions**

| Decision | Reason |
|---|---|
| Each footpad is a small mass between two yielding elements: the strut above it and the soil below it (F2) | Every element then solves in closed form, with no iteration. The model is stable at 1 ms, comes to rest exactly, and uses only the numbers a gear designer works with: crush load, stroke, pad size, soil strength. |
| Soil is described by the Bekker pressure and sinkage law plus Coulomb friction (F2) | It is the standard engineering model for wheels and pads, and the Apollo rover report gives lunar values for it. |
| Tip-over is not a special rule. It comes out of the contact model. A closed-form criterion serves planning displays and warnings. | The two agree within 3% for a rigid-legged lander on slopes from 0 to 25°. |
| Ground below the measured data is generated from a hash of position (F1) | The same rock is there on every visit, in any order, without storing it. |
| Nothing is rolled at contact | Soil strength, rocks and deck motion are fixed by place and time. How far out of line a docking latch still catches is fixed when the unit is built. |
| Plume erosion uses the 2024 energy-flux law with soil that hardens with depth (F1) | With two inputs fitted to the Apollo record it removes 22 t of soil in one Apollo landing. The published estimate is 11 to 26 t. |
| Whether a floating hull stays upright or turns over is computed from its shape and the place of its center of mass (F2) | Players will splash down in shapes nobody has flown. Model tests of the Apollo capsule check the method. |
| Docking is one six-axis spring and damper with the international standard's capture limits (F2) | It gives the two things a pilot can fail at: arriving outside the limits, and arriving too hard. |

**Most important number:** a lander tips when its sideways speed is caught by the ground. For the Apollo lunar module with all pads caught at once, that speed is 2.6 m/s on level ground, 1.8 m/s on a 12° slope and zero at 39.6°. A 120 t lander that stands 50 m tall on legs reaching 7 m out has 1.8 m/s on level ground, 0.5 m/s at 10°, and none at 14°. Footprint and height decide this, not engine power.

**How well it is tested.** Of 49 comparisons in the check script, 28 pass, 14 are fits (an input or a limit was chosen after seeing the answer, so they prove nothing) and 7 miss. Three of the misses are the Apollo 11 touchdown, where the model's pads slide 55 cm and the mission report gives 2.5 to 7.6 cm. Two more are a rover that climbs 3.6° steeper than soil tests allow and a sampling arm that sinks 0.59 m into an asteroid where about 0.49 m was reported. In the last two, a floating capsule with an off-center load turns over with its center of mass 15 to 24 cm lower than in NASA's model tests ([section 8](#8-validation-cases)).

Values marked "(unconfirmed)" were not checked against an opened page and must be checked before implementation. Values marked Tuned are ours.

## 1. What it covers and what the player notices

The player sees slope and roughness of a landing site before committing, dust blotting out the ground in the last 30 m, gear stroke and footpad sinkage after touchdown, a stability margin while cargo is unloaded, damage to hardware that stands too close to a landing, wheel slip on a climb, and a docking ring that either catches or does not.

Owned here: terrain, soil and surface properties, the GROUND packet, landing gear, contact forces, airbags, splashdown loads, deck motion as felt by the gear, tower catch, docking, berthing, arms, plume effects on the ground, dust carried in on suits and tools, wheels, and walking speed.

Not owned: guidance down to the surface and hand flying (05), engine thrust, its tail-off and the PLUME packet (02), structural margins above the leg attachments (03), wind, airborne dust and sea state (04), crew injury (07), whether a part breaks (10), the agency's estimate of a site before it lands there (14).

**Left out.** Individual soil grains and landslides, footpad shape and tilt (the picture turns each pad to the ground under it, SRF-M1), slack in a crushed strut when its load reverses, soil creep over months, freezing of pads into ice, wheel suspension dynamics, bridle dynamics below a skycrane, and flexible vehicle modes during contact (03 receives the loads). Each costs a few centimeters at the footpad or needs data that doesn't exist.

## 2. Fidelity decisions

| Effect | Level | Label | Error left behind |
|---|---|---|---|
| Terrain at and above data spacing | F0, data | Measured | The data's own error, 1 to 100 m vertically by body |
| Terrain below data spacing | F1 | Established statistics, Tuned roughness per unit | Right on average, not the real rocks. rms slope within 5% of the target law, and on lunar mare up to a sixth above it at baselines of 1 to 10 m |
| Soil bearing, friction | F2 | Established form | Factor of 2 on soil strength between spots a meter apart, which the game draws by place. Side grip of a sunk pad is too low: see the Apollo 11 miss. |
| Crushable, gas and hydraulic struts | F2 | Established | 1% on stroke for given loads. Elastic stiffness and damping are Tuned. |
| Tip-over | F2 from contact, F0 for display | Established | 3% against the rigid criterion. The display is conservative when legs crush, optimistic when the gear has already stroked unevenly. |
| Plume erosion in vacuum | F1 | Established law, two fitted inputs | About a factor of 2 on mass |
| Plume in an atmosphere, deep cratering | F1 | Tuned | Order of magnitude on crater depth |
| Wheels | F2 | Established | Climbs 3.6° steeper than test data. Energy per kilometer unconfirmed. |
| Splashdown | F1 | Established, unconfirmed against flight | ±20% between the mean and the two standard added-mass rules |
| Floating and capsize | F2 | Established | 2 to 24 cm on the height of the center of mass at which a capsule turns over |
| Airbags | F1 | Established | ±30% on peak load |
| Plain surface of a world that is not yet landable | F2 on a stand-in ground | Tuned | No soil, no rocks, one friction value for every world. It keeps a vehicle on the drawn ground and says nothing about the real one |
| Small-body surfaces | F1 | Fitted to one contact | Sinks 22% too deep in that contact. Factor of 5 between bodies |
| Docking capture and loads | F2 | Established limits, Tuned ring stiffness | 20% on peak load |
| Tower catch, deck motion | F2 | Tuned | No public load data |
| Walking | F0 | Established | ±20% between people |
| Dust carried in | F0 | Tuned | Factor of 3 |

**Why F2 for contact.** A closed-form rule would say only "landed" or "crashed". The time-stepped model shows which leg stroked, how far the pad slid, and how close the vehicle came to tipping.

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

Sites that players will revisit (the Apollo sites, Cape Canaveral, Starbase, Jezero) need patches of 2 m or better.

**Detail.** Let $d_0$ be the local grid spacing, $s_0$ the rms slope measured at that spacing (a tangent) and $H$ the Hurst exponent, which sets how slope grows as the baseline shrinks: $s(d)=s_0(d/d_0)^{H-1}$. Detail is a sum of $N$ octaves of gradient noise $\nu$:

$$h_{detail}=\sum_{o=0}^{N-1} A_H\,s_0\,d_0\,2^{-Ho}\;\nu_o\!\left(\frac{2^o x}{d_0},\frac{2^o y}{d_0}\right),\qquad N=\left\lceil\log_2\frac{d_0}{0.1\text{ m}}\right\rceil+1$$

$\nu$ is standard two-dimensional gradient noise with unit gradients and the fade $6t^5-15t^4+10t^3$. The gradient direction at each lattice corner is $2\pi u$, where $u$ comes from the splitmix64 integer hash of (body seed, octave, corner indices). The octave-0 lattice is the data grid itself, so every octave is zero at the measured points and the data are never altered. $A_H$ is 1.25, 0.883 and 0.432 for $H$ = 0.6, 0.8 and 0.95, linear between; these were set numerically so that the slope law is met and are not free choices. $N$ puts the finest lattice at or below 0.1 m (9 octaves for a 20 m grid). For grids coarser than 100 m, statistics must be taken from the nearest unit that has fine data.

| Unit | rms slope at 20 m | $H$ | Label |
|---|---|---|---|
| Lunar mare | 4° | 0.8 | Tuned to published medians of about 2° at 17 m (unconfirmed) |
| Lunar highland | 10° | 0.95 | Tuned to published medians of about 7.5° at 17 m (unconfirmed) |
| Mars plains (chosen landing sites) | 3° | 0.8 | Tuned |
| Mars rough | 10° | 0.8 | Tuned |
| Earth, ice moons, other | From data at the nearest fine patch | 0.8 | Tuned |

**Craters** run from 0.5 m across to twice the data spacing, with density $N(>D)=0.079\,D^{-2}$ per m² ($D$ in m), the equilibrium density of old lunar surfaces (unconfirmed): 79,000 over 1 m, 790 over 10 m and 7.9 over 100 m in each square kilometer. They are drawn in classes. Class $k$ holds those from $D_k=0.5\cdot2^k$ m to $2D_k$, and it has square tiles of its own, $3D_k$ wide. A hash of (body seed, class, tile) keys the draws: a Poisson count with a mean of 0.533 per tile, a place in the tile, a diameter $D=D_k/\sqrt{1-0.75u}$ with $u$ uniform on 0 to 1, and a second draw $u'$ for the depth $\Delta=D(0.05+0.15u'^3)$. What comes out wider than twice the data spacing is dropped. With $x$ the distance from the center in rim radii, height is $\Delta(x^2-0.8)$ inside the rim, $0.2\,\Delta\,(27x^{-3}-1)/26$ from there to three rim radii, and zero beyond (Tuned). So no crater reaches further than one tile of its class, and the ground has no steps. Measured slopes already include craters, so the tile builder scales $A_H$ down until detail plus craters has the rms slope of the table at 20 m, and never below zero. On lunar mare the craters alone are steeper than the slope law at short baselines, 5.6° against 5.3° at 5 m, so the ground there is up to a sixth rougher than the law. On Mars multiply the density by 0.1, on Venus, Earth and Titan by 0.

**Rocks** follow the exponential model fitted to Mars landing sites [9]. The fraction of ground covered by rocks wider than $D$ is

$$F_k(D)=k\,e^{-q(k)D},\qquad q(k)=1.79+\frac{0.152}{k}\quad(D\text{ in m; constants unconfirmed}),\qquad N(>D)=\int_D^\infty\frac{4kq}{\pi D'^2}e^{-qD'}dD'$$

Rock height is $0.5D$ (Tuned). With $k$ = 5%, 10% and 20% there are 0.04, 0.31 and 1.21 rocks over 1 m per 100 m², so four pads covering 10 m² meet one in 0.4%, 3% and 11% of blind landings. Lunar mare uses $k$ = 2%, rays and fresh rims 10% (Tuned).

**Collision query.** Each pad and hull point stores a local plane (height and normal). In the air, within 2 m of the ground, it asks for the plane below it every 10 ms. On the ground it asks again after every 0.1 m of slide, and its anchor then keeps its depth below the surface on the new plane. The normal is that of the plane through four heights, half a pad width from the center to the east, west, north and south. A hull point takes 0.1 m for the half width. The model treats a pad as a point, so the picture turns each pad about its ball until it lies on the stored plane. Without that, a pad of 0.94 m on a 10° slope would show one edge 8 cm above the ground and the other 8 cm below. Rocks are looked up in the 100 m tile of the place and its eight neighbors, and craters in the same nine tiles of each class. That is 8 classes with 38 craters on average for a grid of 59 m, and 9 with 42 for one of 100 m. A query takes a place, returns a value and changes nothing.

**Tile summaries.** When tiles are built, each 1° × 1° tile and each whole body gets its highest elevation, including the largest possible added detail and rock height. Document 01 tests for impact only below that height. Each tile on Earth also carries a surface class for document 04's clouds and wind: sea, coast, desert, ice or other land. Whether a single point on Earth is sea takes the height grid as well, because one class for each degree is too coarse for a coast. All of a tile of the class sea is sea. In one of the class coast a point is sea where the grid has 0 m or less. Everything else is land, also below the level of the sea ([design of Sites, 8.9](../design/sites/08-the-sites-of-era-1.md#89-the-file-of-a-launch-site)).

Validity: baselines from 0.1 m to the data spacing. Below 0.1 m the soil model takes over.

### SRF-M2 Soil

The soil under a pad of half-width $b$ (m) and area $A$ (m²) carries at most

$$Q(z)=A\left[p_0+\left(\frac{k_c}{b}+k_\phi\right)z^n+C_d\,\rho_s v_n^2\right]$$

where $z$ is sinkage (m), $v_n$ the speed into the ground (m/s, zero when rising) and $C_d$ = 1 (Tuned). The last term is the inertia of the displaced soil. It is 0.4 kN on one lunar module pad at Apollo 11's descent speed and 10 kN at the 3.05 m/s design limit. The check script leaves it out. Sideways it carries at most

$$T(z,N)=\mu N+B\,z,\qquad B=2cD_p\sqrt{K_p}+\tfrac12\rho_s g K_p D_p z,\qquad K_p=\tan^2\!\left(45^\circ+\tfrac{\phi}{2}\right)$$

with $N$ the normal load (N), $c$ cohesion (Pa), $\phi$ friction angle, $\rho_s$ density (kg/m³) and $D_p$ the pad width (m). The $B$ term is soil piled against the side of a sunken pad.

| Surface | $k_c$, N/m$^{n+1}$ | $k_\phi$, N/m$^{n+2}$ | $n$ | $c$, Pa | $\phi$ | $\mu$ on metal | $\rho_s$, kg/m³ | $K$, mm | Label |
|---|---|---|---|---|---|---|---|---|---|
| Lunar soil, nominal | 1,400 | 820,000 | 1 | 170 | 35° | 0.4 | 1,600 | 18 | Established [4], $\mu$ from [2]; side grip too low (section 8) |
| Lunar, soft spot (10% of ground) | 0 | 300,000 | 1 | 50 | 31° | 0.4 | 1,350 | 25 | Tuned |
| Mars, sand or drift | 1,400 | 820,000 | 1 | 300 | 30° | 0.4 | 1,400 | 18 | Tuned |
| Mars, crusted soil | 1,400 | 2,000,000 | 1 | 1,000 | 35° | 0.5 | 1,600 | 18 | Tuned |
| Earth, dry sand | 990 | 1,528,000 | 1.1 | 1,000 | 28° | 0.5 | 1,600 | 25 | $k_c$, $k_\phi$, $n$ from [15]; $c$, $\phi$ unconfirmed; rest Tuned |
| Earth, bare soil (sandy loam) | 5,270 | 1,515,000 | 0.7 | 1,700 | 29° | 0.5 | 1,500 | 25 | As dry sand |
| Earth, grass | 5,270 | 1,515,000 | 0.7 | 5,000 | 29° | 0.5 | 1,500 | 25 | Bare soil held by roots, Tuned |
| Earth, wet clay | 13,190 | 692,200 | 0.5 | 4,100 | 13° | 0.3 | 1,700 | 25 | As dry sand |
| Rock, ice below 150 K, concrete, steel deck | $Q$ = 10 MPa × $A$ | | | | | 0.6; ice 0.3 | | | Tuned |
| Loose asteroid surface | $p_0$ = 100 Pa | 0 | 1 | 1 | 40° | 0.6 | 500 | 18 | Fitted, SRF-M10 |
| Comet crust | $p_0$ = 1,000 Pa | 0 | 1 | 100 | 30° | 0.4 | 500 | 18 | Tuned |

The lunar row is the middle of the Apollo rover's preliminary-design range: $k_c$ 0 to 0.4 lb/in², $k_\phi$ 3.0 lb/in³, $c$ 0 to 0.05 lb/in², $\phi$ 35 ± 4°, $K$ 0.7 ± 0.3 in [4]. The soil set used for the lunar module pad in [1], 350 kN per meter of sinkage, is 505 kPa/m over the pad area against 823 kPa/m here.

$k_\phi$ varies from place to place by a log-normal factor of 1.5 per standard deviation, correlated over 5 m and keyed by position like the terrain detail (Tuned). On Earth the surface class of SRF-M1 picks the row (Tuned): dry sand for coast and desert, rock with ice friction for ice, and for other land grass, with wet clay as soft spots on 10% of the ground. A site file may name another row, such as bare soil. Slopes steeper than $\phi$ don't hold loose soil and are given the rock row. Where $n<1$, the slope $dQ/dz$ is evaluated at a sinkage of at least 1 mm.

### SRF-M3 Ground contact

Used by footpads, wheels at rest, hull points and dropped hardware. A contact point at $X$ (m) with velocity $V$ (m/s) owns an **anchor** $A$, the place on the ground it is stuck to. The ground is a spring $k_u$ (N/m) and damper $c_u$ (N s/m) between $X$ and $A$. When the spring asks for more than the soil can give, the anchor moves. Downward anchor motion is sinkage, sideways motion is slip, and the unloaded anchor of a pad stays where it is as a footprint.

A hull point has no mass of its own. $X$ and $V$ are fixed to the hull, so in steps 6 and 7 below $V_2=V$ and $\beta=1$. Up to 16 hull points per vehicle: nozzle rims, tank corners, nose.

- **Stiffness.** $k_u$ is the crush load of the hull at that point (document 03, "Hull points") over 1 cm.
- **Damping.** With $n$ places on the ground, $c_u=\sqrt{k_uM/n}$, which is 0.5 of critical on each one's part of the mass $M$ (Tuned).
- **Light vehicles.** $k_u$ is at most $0.04\,M/[n\,\Delta t^2\,(1+q)]$, so that a step of 1 ms stays stable. $q$ is the largest value of $d^2/r_g^2$ over the three principal axes, with $d$ the distance of the farthest hull point from that axis and $r_g$ the radius of gyration about it.
- **Crushing.** $N$ never exceeds the crush load. What goes past it is a dent in the hull: the place moves along $\hat n$ into the hull by $(N-N')/K_g$, where $N'$ is the load that is left, and it stays there. A dent ends at half the radius that the crush load was worked out with (Tuned). From there on the place bears without limit, like a strut at the end of its stroke, and document 03 decides what breaks. The soil's limit $Q(z)$ holds as well, and the lower of the two gives way.

**A round rim is one of the 16 and stands for 72 places spread evenly around it.** A step looks at four kinds: the lowest place and one on either side, any that already touch, any with a rock under it, and every ninth, which carry a tank or a nozzle that stands upright. The lowest place is the one furthest along $-\hat n$ on the round rim without its dents, with $\hat n$ the normal of the ground under the middle of the rim. It follows from the angle alone.

Each place has an anchor and a plane of its own. A place that is looked at asks for its plane every 10 ms from the moment it is less than $0.2\ \text{m}+R^2/10\ \text{m}$ above the plane under the middle of the rim (Tuned), to which the height of the tallest rock under the rim is added. Where that is more than the 2 m of other contact points, the longer range counts. The place asks so early because the ground at the edge can stand higher than that plane. On the plain surface of SRF-M15 it does so by 5 cm in the middle case and 29 cm at most for a rim of 1.83 m radius, and by 32 cm and 1.6 m for one of 4.5 m. Halfway between two of the ninths that ground can still reach into the rim unseen, for 1.83 m by 0.3 cm in the middle case and 4 cm at most.

A place may already be below the ground when it is first looked at. Its anchor then starts where the place is, because an anchor at the surface would start with a loaded spring and push the vehicle over. That holds for every new contact of a place, so a rim keeps no footprint.

The crush load of document 03 belongs to one chord of length $\ell=2\sqrt{2R\,\delta_c}$, with $\delta_c$ = 1 cm. So a run of neighbors that touch bears $\max(1,L/\ell)$ crush loads, with $L$ the length of rim from its first to its last place. A rim that touches all around bears $2\pi R/\ell$ of them, about 16 for a nozzle 1 m across. When the places of a run ask for more, all are cut in the same proportion.

Take a tank of 5 t and 1.83 m radius that lies on its side on the Moon, on two rims that take 6.4 kN each. With only 8 places it would have flat sides, sink up to 14 cm into rigid ground, and roll down a 5° slope at 40% of the speed of a smooth cylinder. With 72 it dips by 0.7 cm and reaches 84% of that speed in 20 s, and 89% on 12°. It rolls off even on 0.2°, as a smooth one would, and on level ground it loses a third of its speed in 20 s. So a tank that rolls in a hollow takes its time: in four trial runs on the Moon, which aren't part of the script, it came to rest after 6 to 10 minutes. On a small world that grows with $1/\sqrt g$.

**Contact starts** when $X$ falls below the local surface. The anchor of a pad then starts on that surface, and that of a hull point where $X$ is. A pad that lands within one pad radius of its footprint starts at the footprint instead, once it falls below it. **Contact ends** when $X$ rises above $A$ along $\hat n$. The ground never pulls.

### SRF-M4 Landing gear

A leg has one main strut from the hull to the pad and up to two side struts that join the main strut at distance $d$ (m) from the pad. The model covers the Apollo cantilever gear, the folding A-frame of a returning booster (main strut plus two side members at the pad, $d$ = 0) and a plain vertical leg (no side struts, with $|f-C_0\hat a|$ limited by the leg's bending strength). $d$ shortens as the main strut crushes by its stroke $s_m$, $d=d_j-s_m$ with $d_j$ the built distance, and never drops below 0.2 m on gear of the Apollo type.

Pad position $X$, pad velocity $V$ and lumped pad mass $m_p$ are states. So is $p$, the pad's position in vehicle axes when unloaded, which changes only when a strut crushes. With $r=X-x_{cg}$, one step of length $\Delta t$ (1 ms) is:

1. Deflection and hull velocity at the pad: $e=r-Rp$, $\;v_b=v+\omega\times r$.
2. Trial pad velocity with both springs and dampers active. $\chi$ is 1 in contact and 0 in the air:

$$V_1=\frac{\frac{m_p}{\Delta t}V+m_p g+\chi k_u(A-X)-k_s e+c_s v_b}{\frac{m_p}{\Delta t}+c_s+\chi c_u},\qquad f=k_s e+c_s(V_1-v_b)$$

3. Member loads. $\hat a$ points from the pad to the top of the main strut, $L$ is its length and $u_1',u_2'$ are the side-strut unit vectors with their part along $\hat a$ removed. Main strut compression is $C_0=f\cdot\hat a$. The side loads solve $C_1u_1'+C_2u_2'=\lambda\,(f-C_0\hat a)$ with $\lambda=L/(L-d)$, the lever of the main strut about its top joint (a 2 × 2 system).
4. Limits. $C_0\le F_0(s_m)$, with no limit in extension, where a stop takes the load, and each side load is kept between $-F_t(s_t)$ and $F_c(s_c)$. $F$ is the crush load of the current stage at stroke $s$. The limited loads give $f^*=C_0\hat a+(C_1u_1'+C_2u_2')/\lambda$.
5. Crushing. The pad's unloaded position moves by

$$\delta=\frac{f-f^*}{K_e},\qquad K_e=\left(k_s+\frac{c_s}{\Delta t}\right)\frac{m_p/\Delta t+\chi c_u}{m_p/\Delta t+c_s+\chi c_u},\qquad p\leftarrow p+R^T\delta$$

   Strokes grow by $\delta\cdot\hat a$ on the main strut, and by the part of $\delta$ along $u_j'$ divided by $\lambda$ on each side strut that reached its limit. The last factor in $K_e$ carries the reaction of the pad and ground damper. Without it, strokes come out short and depend on the step size.
6. Ground. $V_2=V+\Delta t\,(g-f^*/m_p)$, $\beta=1+c_u\Delta t/m_p$, $K_g=(k_u+c_u/\Delta t)/\beta$. Normal load $N=[k_u(A-X)-c_uV_2]_n/\beta$. If $N>Q(z)$, lower the anchor by $(N-Q)/(K_g+Q')$, where $Q'=dQ/dz$, and reduce $N$ to match. Never let $N$ go below zero.
7. Side load $T=[k_u(A-X)-c_uV_2]_t/\beta$. If $|T|>T(z,N)$, slide the anchor by the excess over $K_g$ and scale $T$ down to the limit.
8. The hull receives $f^*$ at $X$. The pad receives the ground force minus $f^*$ plus its weight. Advance velocities first, then positions, then the quaternion by the exact rotation $\omega\Delta t$, then normalize it.

Pad mass is subtracted from hull mass, and forces are equal and opposite, so linear momentum is conserved to rounding.

**Stiffness and damping rules (Tuned).** $k_s$ is the highest crush load divided by 1 cm (rounded to 4.0 MN/m for the lunar module), $k_u=2k_s$, and each damper is critical-ratio 0.5 on the vehicle mass per leg: $c=\sqrt{k\,M/n_{legs}}$. Stability at 1 ms needs $\Delta t\sqrt{(k_s+k_u)/m_p}\le0.8$, so a lighter pad is given the mass that meets it. The lunar module gear sits at 0.70 with its real pad mass.

**Strut types.**

| Type | Limit $F(s)$ | Use |
|---|---|---|
| Crushable honeycomb | Constant per stage, then a hard stop at full stroke. Not reusable. | Apollo, small landers, emergency cores in booster legs |
| Gas and hydraulic | $F=p_g A_p(1-s/s_g)^{-1.2}+C_h\dot s^2$. Step 5 becomes a quadratic: $\delta=2x/(K_e+\sqrt{K_e^2+4C_hx/\Delta t^2})$ with $x=f-F(s)$. If $x<0$ and $s>0$ the strut extends by the same formula with $\lvert x\rvert$, a minus sign and 5 times the $C_h$. | Reusable landers, tower catch arms |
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
| Main strut crush | 20,017 N for 0.254 m, then 42,358 N to 0.812 m. This absorbs 21,167 ft lbf; the gear report gives 21,200 [2]. |
| Side strut, compression | 20,017 N to 0.305 m |
| Side strut, tension | 2,224 N for 0.102 m, then 22,241 N to 0.407 m |
| Pad (11 kg [1]) plus sliding piston | 24.6 kg |
| Design touchdown | 7 ft/s (2.13 m/s) down with 4 ft/s (1.22 m/s) sideways, 10 ft/s (3.05 m/s) down with less; 6° tilt; 12° effective slope |

**Sizing a player's gear.** With strut force $n_g$ times the vehicle's local weight, stopping from $v$ needs a stroke $s=v^2/(2(n_g-1)g)$. For 3 m/s and $n_g$ = 3 that is 1.4 m on the Moon and 0.6 m on Mars. A booster stopping from 6 m/s on Earth at $n_g$ = 5 needs 0.46 m. Low gravity needs longer legs for the same load factor.

State per leg: pad position and velocity (6 values), anchor (3), unloaded position (3), strokes (5) and the contact flag.

### SRF-M5 Settling and freezing

A vehicle is **settled** when, for 0.5 s of simulation time, its speed is below 1 mm/s and its rotation below 0.1 mrad/s, both against what it rests on, no pad or hull point has slipped, thrust is below 5% of weight, and it is **held**:

| It rests on | It is held when |
|---|---|
| Pads, wheels and hull points | Its tip margin (below) is above zero for those that bear at that moment |
| A blunt base in soil, or airbags (SRF-M9) | The same. Each counts with the circle on which it presses, of radius $\sqrt{A/\pi}$ |
| The only contact point that it has, as dropped hardware does | The point bears |
| Pins that it hangs from (SRF-M12) | All of them bear, and its center of mass is below them. In wind it is also settled when its swing has stayed within 0.5° of its mean for 60 s (Tuned) |

Without this condition a vehicle on a small body would count as settled at the top of a hop, or while it slowly falls over. On small bodies the speed limit is the smaller of 1 mm/s and $0.01\sqrt{g\,D_p}$, with $D_p$ the width of a pad, or 0.5 m for a vehicle without pads (Tuned).

**Whatever it rests on,** a vehicle is also settled when it has moved less than 1 cm and turned less than 0.1° in the last 60 s, or in the last $3\sqrt{h/g}$ if that is longer, something bore it all that time, and thrust was as low as above (Tuned). $h$ is the height of its center of mass above the ground. The second time is there for small bodies: on Bennu a vehicle with its center of mass 3 m up can take 19 minutes to topple, and there the wait is 10 minutes. So an odd way of resting doesn't hold up the clock for long.

**A floating hull** never lies still in waves. It is settled when, over 60 s, its mean tilt from the local water plane differs by less than 1° from that of the 60 s before, and thrust was as low as above (Tuned). A trial with the outline of the Apollo capsule in waves of 1 to 4 m, not part of the script, kept those means within 0.1° of each other. It then keeps that tilt and its height on a water plane that goes on moving with the waves, and the water it takes on is added as a rate.

A settled vehicle is **frozen**: its pose is fixed to what it rests on, which is the body-fixed frame on land, and the contact model stops. The remaining kinetic energy, at most 4 mJ for a lunar module, is booked as heat in the pads. All leg states are saved, so waking restarts from the same loads.

While frozen, three margins are recomputed whenever mass changes by 1%, the center of mass moves 2 cm, or wind or thrust changes by 5% of weight. On a ship's deck they are worked out for three times the rms tilt of the sea state, and again when the waves grow by a fifth (Tuned). There a vehicle also needs a slip margin above 1 and a tip margin above zero at that tilt to settle after 0.5 s, or it would freeze in the quiet between two waves and never slide:

| Margin | Definition | Wakes at |
|---|---|---|
| Tip | Angle from the resultant of weight, wind and thrust to the nearest edge of the outline around everything that bears, seen from the center of mass. What hangs or floats has none | Below 2° |
| Slip | $\mu N/T$ over everything that bears | Below 1.2 |
| Bearing | $Q(z_{max})/N$ at the worst pad, with $z_{max}$ half the pad width, or for a blunt base the depth at which its edge is in. A pad that sank slowly always has $Q(z)=N$, so the current sinkage says nothing. | Below 1.5 |

A vehicle that has settled with a margin under its limit is frozen all the same, and that margin then wakes it when it has fallen by another 5% (Tuned). So one that rests on a steep slope doesn't keep the contact model running. It also wakes on engine start, on a hit from another object, and when a logged command takes its controls. A floating hull wakes when its mass changes by 1% or the waves of document 04 grow by a fifth (Tuned). Looking at a vehicle never wakes it. A lunar module at rest on level ground presses on its pads with 4.1 kPa.

### SRF-M6 Tip-over criterion

This feeds landing-site maps, autopilot limits and warnings, which use the agency's estimate of the site from BELIEF. The contact model, on the true ground, decides the outcome. For $n$ equal legs reaching $r_f$ from the axis, center of mass at height $h$ above the pads, mass $M$ and inertia $I$ about the tipping axis through the center of mass:

$$r_t=r_f\cos\frac{\pi}{n},\quad \ell=\sqrt{r_t^2+h^2},\quad \theta_s=\arctan\frac{r_t}{h},\quad v_{trip}(\alpha)=\frac{\sqrt{2(I+M\ell^2)Mg\ell\,[1-\cos(\theta_s-\alpha)]}}{Mh}$$

For a square gear tipping over two legs, $I$ is the mean of the two sideways inertias. $\alpha$ is the slope and $\theta_s$ the steepest slope on which it stands. $v_{trip}$ is the downhill speed that, if the pads are caught at once, carries the center of mass just over the downhill edge. It uses conservation of angular momentum at the catch and energy afterwards. In the table, inertia is a uniform rod's (41 m booster, 50 m crew lander) or $M$ × 1.2 m² for the 1.9 t lander.

| Vehicle (mass and shape assumed except the first) | $\theta_s$ | $v_{trip}$ at 0°, 5°, 10°, 15°, m/s |
|---|---|---|
| Apollo lunar module, 7.06 t | 39.6° | 2.58, 2.26, 1.94, 1.62 |
| Tall lander, 1.9 t, 6 legs at 2.3 m, mass 2.0 m up, Moon | 44.9° | 2.47, 2.21, 1.94, 1.67 |
| Crew lander, 120 t, 4 legs at 7 m, mass 20 m up, Moon | 13.9° | 1.76, 1.13, 0.49, 0 |
| Empty booster, 25 t, 4 legs at 9 m, mass 12 m up, Earth | 27.9° | 8.37, 6.89, 5.40, 3.91 |

What the contact model adds is that legs crush and pads slide. At 2.13 m/s descent the lunar module model tips at these downhill speeds:

| Slope | 0° | 6° | 12° | 20° |
|---|---|---|---|---|
| Rigid criterion | 2.58 | 2.20 | 1.81 | 1.30 |
| Pads caught (against rocks), two legs downhill | 3.4 | 2.9 | 2.1 | 0.9 |
| Pads caught, one leg downhill | over 4 | 3.9 | 2.9 | 1.6 |
| Friction 0.4, either way | over 4 | over 4 | over 4 | over 4, but it slides away |

Crushing helps on gentle slopes, where the struts absorb sideways energy, and hurts on steep ones, where shortened downhill legs tilt the vehicle further. The planning display therefore uses $v_{trip}$ up to 15° and $0.65\,v_{trip}$ above, and assumes caught pads. The speeds in the table were found on a 0.25 m/s grid.

### SRF-M7 Plume effects on the ground

**Inputs.** PLUME gives, for each engine, nozzle position, thrust $F$ (N), exit Mach number $M_e$, exit temperature $T_e$ and pressure $p_e$, ratio of specific heats $\gamma$ and gas constant $R_s$ (J/(kg K)). Chamber values follow from them: $T_0=T_e\,[1+\tfrac{\gamma-1}{2}M_e^2]$ and $p_c=p_e\,[1+\tfrac{\gamma-1}{2}M_e^2]^{\gamma/(\gamma-1)}$. Thrust follows PLUME's tail-off after shutdown.

**Vacuum plume at the surface.** One engine, or a cluster closer together than its height, is treated as one source of total thrust $F$ at nozzle height $h$ (m). At radius $r$, with $\cos\theta=h/\sqrt{h^2+r^2}$ and $\kappa=\gamma(\gamma-1)M_e^2$:

$$P_0=\frac{\kappa+2}{2\pi}\frac{F}{h^2},\quad P=P_0\cos^{\kappa+4}\theta,\quad T_g=T_0\left(\frac{P}{P_0}\right)^{\frac{\gamma-1}{\gamma}},\quad v_g=\sqrt{\frac{2\gamma R_s}{\gamma-1}(T_0-T_g)},\quad \rho_g=\frac{P}{R_sT_g}$$

This is a source flow followed by isentropic spreading from the stagnation point, in the manner of Roberts [8]. $P_0$ is never taken above the jet's own momentum flux at the nozzle exit, $p_e(1+\gamma M_e^2)$, which the formula would pass as $h$ goes to zero. The checks use $\gamma$ = 1.3, $M_e$ = 5, $T_0$ = 3,000 K (so $T_e$ = 632 K) and 20.5 g/mol for the lunar module (Tuned; the game takes them from PLUME).

**Erosion.** The mass lifted per area and time is [3]

$$\dot m=\rho_s\,\varepsilon\,\frac{\Phi-\Phi_{th}}{\rho_s g D_l+\alpha_c}\ \text{ for }\Phi>\Phi_{th},\qquad \Phi=\frac{\rho_g u^2 v_{th}}{12}$$

with efficiency $\varepsilon$ = 0.0029, threshold $\Phi_{th}$ = 0.123 W/m² [7], lift height $D_l$ = 1.5 $D_{84}$ = 0.27 mm, and $\alpha_c$ the cohesive energy density (J/m³). $v_{th}=\sqrt{8R_sT_g/\pi}$ is the molecular speed. $u$ is the gas speed one grain above the soil, inside the boundary layer. The source gives it through the wall shear $\tau=\rho_g u v_{th}/6$; closing that with a friction coefficient, $\tau=\tfrac12C_f\rho_gv_g^2$, gives

$$\Phi=\frac{3C_f^2\rho_g v_g^4}{4v_{th}},\qquad C_f=0.00185$$

$C_f$ is **fitted** so that $\Phi$ reaches the threshold at 31.5 m, the height where dust first appeared in the Apollo 16 film [7], with a thrust of 13 kN (the source's 7.5 t lander hovering needs 12.2 kN). Only the product $C_f^2F$ matters, so the eroded mass doesn't depend on that choice.

The soil hardens with depth: $\rho_s(z)=1800-700\,e^{-z/0.068}$ kg/m³ and $\alpha_c=0.35\,e^{(\rho_s-1100)/\Lambda}$ with $\Lambda$ = 160 kg/m³, **fitted** to the reported scour of about 6 cm at 1 to 2 m radius [7]. Without hardening the law removes 196 t in one landing, which the source rejects [7].

State: scour depth in 48 rings from 0.3 to 200 m, stored with the site and stepped at 0.1 s. For the lunar module descending at 0.7 m/s (assumed) from 31.5 m to cutoff at 1.5 m it removes 22 t at up to 840 kg/s. At 0.3 m/s it removes 41 t and at 1.5 m/s 12 t: hovering low is what moves soil.

**Dust and sight.** Dust leaves in a sheet 1 to 3° above the ground. Looking down through it at radius $r$, the optical depth is $\tau_d=\dot M\,S\,/\,(4\pi r v_p)$, with $\dot M$ the total rate (kg/s), $S$ = 500 m²/kg the soil's specific surface (unconfirmed) and $v_p$ the dust speed: 300 m/s at 5 m rising to 600 m/s at 20 m (Tuned). At the peak rate this is above 20 at 5 m and about 3 at 20 m: the ground under the vehicle can't be seen and the ground 20 m out is blurred. Document 05 queries $\tau_d$ along each sensor's line of sight through GROUND. Above 1, optical and laser sensors see dust. Radar is unaffected.

**Hardware nearby.** Mass per area striking a vertical face at distance $D$, for a total $M_s$ of soil removed: $\Psi=M_s/(2\pi D^2\tan3^\circ)$. One Apollo landing puts 2.5 kg/m² on a face 163 m away, about the distance from Apollo 12 to Surveyor 3 (unconfirmed). A berm or crater rim that blocks the line of sight removes 95% (Tuned). $\Psi$ and $v_p$ go to 10 as abrasion, and the dust that sticks goes to 06 as a coverage fraction in HEAT.

**In an atmosphere (Tuned).** Air keeps the plume narrow. The jet expands to ambient pressure $p_a$ at Mach number $M_j$, where $M_j^2=\frac{2}{\gamma-1}[(p_c/p_a)^{(\gamma-1)/\gamma}-1]$ and $p_c$ is chamber pressure. Its ground pressure is $P_0=\gamma p_aM_j^2$ out to 8 jet diameters, then falls as (height)⁻², with jet diameter $\sqrt{4F/(\pi P_0)}$. Use the larger of this and the vacuum formula. For erosion, put into the radial formulas the height at which the vacuum formula gives this $P_0$. On Mars this gives 37 to 44 kPa at the ground. It arrives undiminished from heights up to 2.6 m for a 3 kN rover engine, and up to **65 m** for a 2.3 MN engine.

**Deep cratering (Speculative).** If $P_0$ exceeds the soil's bearing pressure $46c_{10}$, with $c_{10}$ = 500 Pa the cohesion 10 cm down (so 23 kPa), the ground under the jet fails instead of eroding grain by grain. The pit deepens at $0.01\sqrt{(P_0-23\text{ kPa})/\rho_s}$ and widens to keep a 35° wall. Apollo at engine cutoff reached 11 kPa and stayed below the limit. Landers with a few hundred tonnes of thrust on Mars exceed it for the whole final descent, and rocks thrown at the engines are then the main hazard.

**Launch and landing pads.** A concrete or steel pad does not erode by the law above, and removes all soil erosion inside its radius. The pads that can be built off Earth are in [IND-M6](11-off-world-industry.md): sintered soil behaves as bare concrete here. The pressure, gas temperature and speed at the pad or deflector come from [PRP-M21](02-propulsion.md). Heat into it goes to its ledger: bare concrete spalls 2 mm per second at 10 MW/m², in proportion (Tuned). Water-cooled steel is undamaged while water flow exceeds absorbed heat divided by 2.6 MJ/kg. A flame trench turns the exhaust away and leaves 10% of the heat (Tuned). Sound suppression belongs to 03.

### SRF-M8 Wheels

For a wheel of radius $r_w$, full width $b$ (not the half-width of SRF-M2), load $W$ and slip $s$ (0 to 1), with $k=k_c+bk_\phi$:

$$z=\left[\frac{3W}{(3-n)\,k\,\sqrt{2r_w}}\right]^{\frac{2}{2n+1}},\quad R_c=\frac{k\,z^{n+1}}{n+1},\quad \ell=\sqrt{2r_wz},\quad H=(b\ell c+W\tan\phi)\left[1-\frac{K}{s\ell}\left(1-e^{-s\ell/K}\right)\right]$$

$z$ is sinkage, $R_c$ the soil's rolling resistance (N), $\ell$ the contact length and $H$ the thrust (N). Slip is found by 40 bisections of $H(s)=R_c+W\tan\alpha$, with $W$ the load normal to slope $\alpha$. If full slip is not enough, the wheel digs in: it sinks $0.1\,s\,\omega r_w$ per second (Tuned) and the rover stops. Battery energy per meter is $\sum(R_c+W\tan\alpha)/[\eta(1-s)]$, with drive efficiency $\eta$ = 0.6 (Tuned).

| Slope, Apollo rover (707 kg, wheel radius 0.41 m, width 0.23 m) | 0° | 5° | 10° | 15° | 20° | 25° |
|---|---|---|---|---|---|---|
| Slip | 5% | 10% | 17% | 26% | 41% | 76% |
| Energy, W h/km | 63 | 118 | 181 | 263 | 403 | 1,135 |

**Speed.** Top speed is the smallest of motor power divided by resistance, the rollover speed in a turn $\sqrt{g\,r_{turn}\,t_w/2h}$ ($t_w$ track width, $h$ center-of-mass height), and the speed at which bumps lift a wheel, $v=1.3\sqrt{g\,r_w/s_{1m}}$ with $s_{1m}$ the rms slope (a tangent) at 1 m. The 1.3 is Tuned to the Apollo rover's 9 to 13 km/h [4] and gives 10.7 km/h on lunar mare.

Validity: loads that sink the wheel less than a third of its radius. Beyond that the wheel is stuck.

### SRF-M9 Splashdown and airbags

**Water.** *F2, Established form, two choices fitted.* Water density is $\rho_w$ (1,025 kg/m³ at sea). A hull that dives into water drags water along. How much depends on the area $A_p$ that the water plane cuts out of the hull at the actual tilt, so the same slices serve as for floating (below). For 60 depths $z$ of the hull's lowest point, down to 0.5 m, and for tilts 5° apart, the designer stores $A_p$ and the distance $x_p$ of its middle from the center of mass, toward the low side. No tilt counts as less than 1°. The added mass is that of a disk of the same area, and it never shrinks:

$$m_a(z)=\tfrac43\rho_w\left(\frac{A_p(z)}{\pi}\right)^{3/2},\qquad F=\frac{w\,m_a'(wz)\,(v_n^2+v_t^2)+m_a(wz)\,g+[m_a'=0]\,\tfrac12\rho_wA_pv_n^2}{1+m_a(wz)\left(\dfrac1M+\dfrac{x_p^2}{I}\right)}$$

$m_a'$ is the change of $m_a$ per meter of depth, $v_n$ the speed at which the middle of the wet area goes down (the turning of the hull included), $v_t$ its speed along the water but at most 0.55 times the speed at which hull and water meet, the wave's rise included, $M$ the mass and $I$ the moment of inertia across the tilt. $F$ acts upward, normal to the local water, at $x_p$. The rigid body does the rest: a tilted capsule meets the water off its center of mass, turns away and so feels less. Once the base is wet to its edge the added mass stops growing and the drag term takes over.

$w$ counts the water that piles up at the edge: 1 is von Karman's rule and 1.5 Wagner's. The game uses 1.15, fitted to 41 drops of a full-size and a 1/12-scale capsule by NASA [17] (SRF-V12, [data](../../oracles/seat/water_drops.csv)). The second choice is the term in $v_t^2$, which the two rules don't have. With both, the model follows the peaks at every tilt from 0 to 38°, within 12% for the mean of each group. The typical error of a single drop is 16%. Without the sideways term three of the six groups come out 15 to 25% low. No drop went sideways faster than 0.55 times its fall, and nothing says that the term keeps growing past that, so it stops there (Tuned). It can add 30% at most. Flat, that capsule peaked at 42 g; at 18° at 21 g; at 26° at 9 to 10 g. Moving sideways at half the speed of its fall added a quarter.

| Flat, no bag | Rules of von Karman, Wagner | $w$ = 1.15 |
|---|---|---|
| Apollo command module, 5.3 t at 9.5 m/s | 18.8 and 28.1 g | 21.6 g |
| Mercury size, 1.05 t at 8.9 m/s | 21.0 and 31.3 g | 24.1 g |
| The first crew's capsule, 0.92 t at 8.3 m/s | 20.0 and 29.9 g | 23.0 g |

The wave's slope is part of the tilt and its heave part of $v_n$, both from 04. A capsule that lowers a landing bag before impact, as Mercury did ([mission](missions/suborbital-mercury-redstone-3.md)), meets the water through a venting airbag in series with this model. Mercury's bag was built to keep the load below 20 g along the axis and 10 g across it, and tests confirmed both [18]. Without the bag, water "under certain surface conditions" gave that capsule up to 40 g for a few milliseconds, with strong wind as the worst case [18]. The model gives a capsule of its size 24 g flat on calm water and 31 g with the full sideways term. A wave that rises at 1.3 m/s to meet the capsule brings that to 41 g.

**A blunt base on land** uses $Q(z)$ of SRF-M2 in place of hull points, with $A=\pi(2R_bz-z^2)$ up to the edge and $b=\sqrt{A/\pi}$. Without its bag, the Mercury-size capsule at 8.9 m/s peaks at 49 g on dry sand, 65 g on bare soil or grass and 51 g on wet clay, and sinks 14 to 18 cm. A landing bag acts in series here too. In soil the base resists tilting with a torque of up to $0.1\,N\sqrt{A/\pi}$ (Tuned).

**Floating and capsize.** After the impact the hull floats, and its shape decides which way up. The hull is the profile of axisymmetric segments from [AER-M7](04-aerodynamics-atmospheres-entry.md#aer-m7-how-any-player-built-shape-gets-its-coefficients), cut into 240 slices of thickness $ds$ at station $s$ above the base with radius $r$. Let $\theta$ be the tilt of the axis from the vertical (0° base down, 180° upside down) and $h$ the height of the water plane above the point where the axis meets the base. A slice is wet on its low side, beyond the distance $d$ from the axis:

$$d=\frac{s\cos\theta-h}{\sin\theta}\ \text{limited to}\ \pm r,\qquad A_w=r^2\arccos(d/r)-d\sqrt{r^2-d^2},\qquad S_w=\tfrac23(r^2-d^2)^{3/2}$$

1. For each tilt, 48 bisections find the $h$ at which the wet volume $V_w=\sum A_w\,ds$ equals $M/\rho_w$. $\sin\theta$ is kept at or above $10^{-4}$.
2. The lift acts at the horizontal distance $X_B=\left(\sin\theta\sum A_ws\,ds+\cos\theta\sum S_w\,ds\right)/V_w$ from the base point, toward the side the top leans to.
3. $h$ and $X_B$ are stored every 5° from 0 to 180°, with the water-plane area $A_p$ (the change of $V_w$ per meter of $h$). The table is built when the vehicle is designed and again when its mass changes by 1%, spread over 100 steps while the old one stays in use. It doesn't depend on the center of mass.

In flight the hull feels a lift $\rho_wg\,[M/\rho_w+A_p(h'-h)]$ upward, never below zero, at $X_B$. Here $h'$ is the actual height of the local water plane above the base point, and $\theta$ is measured from that plane's normal, so waves from 04 rock the hull. Damping is 0.3 of critical in heave and 0.2 in tilt (Tuned). An uprighting bag is a sphere fixed to the hull whose wet volume adds its own lift.

For the designer's display, with the center of mass at height $s_g$ and $e_g$ off the axis, the righting lever is $X_B-(s_g\sin\theta+e_g\cos\theta)$, and a negative $\theta$ leans the top away from the heavy side ($X_B$ changes sign with $\theta$). The hull can rest wherever the lever passes from negative to positive as $\theta$ grows. If that happens beyond 90° too, the display says it can float upside down and a rough sea can put it there. The vehicle has capsized when it settles beyond 90°.

**Taking on water.** An opening of area $A_o$ whose center is a depth $h_o$ below the water lets in $0.6A_o\sqrt{2gh_o}$ m³/s. The water adds to the vehicle's mass at the lowest compartment that is open, and the vehicle sinks when its mass exceeds $\rho_w$ times the hull's volume.

**Seat loads.** During water impact, airbag stroke and gear contact, the acceleration that an accelerometer would read at every seat, for a rigid hull, is computed at the 1 ms step along all three seat axes and published in LOAD. Document 07's landing-injury model is driven by it.

**Airbags.** A sphere of radius $R_a$ pressed in by $s$ has contact area $A=\pi(2R_as-s^2)$ and volume $V_b=\tfrac43\pi R_a^3-\pi s^2(R_a-s/3)$. Gas pressure is $p=p_i(V_{b0}/V_b)^{1.4}$ and force is $(p-p_a)A$. Venting bags lose mass through an orifice above a set pressure; sealed ones bounce with 0.75 of the speed returned (Tuned). A bag resists rolling with a torque of up to $0.1\,N\sqrt{A/\pi}$ (Tuned), or a single round one would never stop. A 360 kg lander at 14 m/s in a single 2.6 m sphere at 6.9 kPa gauge peaks at 25 g over 0.83 m. The bag tears when it touches rock taller than the remaining gap.

### SRF-M10 Small bodies

Where $g$ is below about 0.01 m/s², weight stops mattering and three things change.

1. **Rebound decides.** If the outward speed after contact exceeds local escape speed the vehicle is gone. The display compares the two before touchdown. For rebounds below escape speed, document 01 flies the hop.
2. **Soil resists with strength, not weight.** OSIRIS-REx met Bennu at 0.10 m/s with 1,391 kg behind a 0.08 m² head. Force stayed under 10 to 15 N and the speed fell 0.4 cm/s in the first 0.7 s [5]. That is a constant 99 Pa, the source of $p_0$ in SRF-M2. The spacecraft began backing away 6 s after contact [5], with a burn of 0.40 m/s [14] lasting 24 s [13]. The model then reverses at 8.9 s and 0.59 m deep, against a reported nine seconds and nearly half a meter [13]: 22% too deep, so the real surface stiffens with depth or the gas fired into it at 1 s pushed back. With no resistance the reversal would come at 12 s and 0.90 m.
3. **Holding on needs a device.** Harpoons, screws, or a hold-down thruster. Anchors hold $2c_{10}$ times their buried side area (Tuned).

Every other small body has a $p_0$ fixed by the campaign seed, log-uniform between 20 and 2,000 Pa. **Speculative** for any body not yet touched.

### SRF-M11 Docking, berthing and arms

**Capture conditions** from the International Docking System Standard, all at once [6]:

| Quantity | Limit |
|---|---|
| Closing speed | 0.05 to 0.10 m/s |
| Sideways speed | 0.04 m/s |
| Pitch and yaw rate together; roll rate | 0.20°/s; 0.20°/s |
| Sideways offset | 0.10 m |
| Pitch and yaw error together; roll error | 4°; 4° |

**Sequence.** Free, contact, soft capture, damped, retracted, hard capture. At ring contact, all limits met gives capture. Below 0.05 m/s the latches don't trip and the ring pushes back with half the speed (Tuned). Each capture mechanism has a hidden capture margin between 1.0 and 1.5, fixed when the unit is built and held by document 10 with its other hidden limits (1.25 when the campaign rule for hardware surprises is off). A contact with every angle and offset inside that margin times the limits above still captures (Tuned). Above 0.10 m/s the ring still catches and loads grow in proportion, so 25 t reaches the 6,500 N limit at 0.21 m/s. Farther out of line, petals and hull touch, and SRF-M3 hull points take over with 1,000 to 3,500 N allowed on a guide petal [6].

**Soft capture** connects the two vehicles by a six-axis spring and damper at the ring. Along each axis $F=k_rx+c_r\dot x$ with $k_r$ = 20 kN/m sideways and along, 7 kN m/rad in bending and 4 kN m/rad in roll, and $c_r=1.4\sqrt{k_r\mu_e}$ (Tuned), where $1/\mu_e=1/m_1+1/m_2+(r_1\times\hat u)^2/I_1+(r_2\times\hat u)^2/I_2$ is the effective mass at the ring along axis $\hat u$.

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

**Hard capture** takes 5 minutes after the motion has damped (Tuned). Hooks pull 31,300 to 44,340 N each and are good for 50,000 N [6]. With 24 hooks engaged, pressure, seal force and the station's worst tension and bending together use 61% of the preload. The two vehicles then become one body: mass, momentum and angular momentum about the joint center of mass are summed, the energy difference becomes heat, and 03 receives the joint as a beam element with stiffness $k_{ax}$ = 10⁸ N/m and $k_{bend}$ = 10⁷ N m/rad (Tuned). A healthy joint leaks 0.01 kg of air per day (Tuned), reported to 07 through FLUID. Lost hooks open the seal when applied load exceeds the remaining preload.

**Berthing and arms.** An arm is a chain limited by joint speed, tip force and tip torque (F1). The tip follows commands at a speed of $\min(0.37,\ \sqrt{2E_b/m})$ m/s with $E_b$ = 25 J the energy it can brake (Tuned), so 0.02 m/s with 100 t in hand. Capture needs the fixture inside a 0.1 m, 10° cone with relative tip speed below 0.05 m/s (Tuned).

**Spinning targets.** After rigid capture $\omega=(I_1+I_2+I_\mu)^{-1}(H_1+H_2+\mu\,r\times v)$, where $H$ is each body's spin angular momentum, $\mu$ the reduced mass, $r$ and $v$ the relative position and velocity, and $I_\mu$ the inertia of the two centers of mass about their joint one. The arm's wrist must carry the torque that brings them together. If it exceeds its limit the clutch slips and the time to stop grows; if tip force exceeds its limit the grapple lets go.

### SRF-M12 Moving decks, tower catch and skycrane

**Ship deck.** The deck is a moving ground plane. Heave, pitch and roll are each a sum of 8 sine waves with periods from 0.7 to 1.5 times the wave period and phases fixed by the campaign seed, the vessel and the time interval. The rms heave is $0.7H_s/4$ and the rms tilt is half the rms wave slope (Tuned). Significant wave height $H_s$, period and wave slope come from document 04 through ENV. Waves of 2 m and 8 s give a heave speed of 0.27 m/s (1σ), and 4 m gives 0.55 m/s. SRF-M3 uses $V$ minus the deck velocity at the pad. A steel deck has $\mu$ = 0.6, or 0.2 if wet with ice. A landed booster slides when the deck's tilt takes its slip margin (SRF-M5) below 1, unless a tie-down is attached.

**Tower catch.** Two arms carry rails on gas and hydraulic struts (SRF-M4). The vehicle hangs from two pins, which are contact points on steel. Friction in the pins damps its swing with 0.1 of critical (Tuned). Mean load for mass $m$ at speed $v$ over stroke $s$ is $m(g+v^2/2s)$: a 250 t booster over 0.3 m needs 2.6 MN at 0.5 m/s, 2.9 MN at 1 m/s and 4.1 MN at 2 m/s. Capture requires each pin within the rail's length and width, arms closed at 0.2 to 1 m/s, and roll within the rail's reach. Default limits are ±1 m along the arm, ±3° in tilt, 1 m/s down and 0.5 m/s sideways (Tuned; the operator has not published them). Its technology status is Flown for boosters, on Earth.

**Skycrane.** The rover hangs on three lines that only pull. Touchdown is sensed when descent-stage throttle settles at a lower value for 1 s (Tuned), the lines are cut and the stage flies away. The rover lands at a controlled 0.75 m/s with the engines about 7.5 m higher (both unconfirmed), so its wheels are its landing gear. The main failure is cutting the lines with one wheel still in the air.

### SRF-M13 Walking

People change from walking to running or loping at a Froude number $v^2/(g\,l)$ of about 0.5. With legs $l$ of 0.9 m that is 2.1 m/s on Earth, 1.3 m/s on Mars and 0.85 m/s on the Moon. Traverse planning uses that speed times the suit's mobility factor from CREW and $\cos^4\alpha$ for slope (Tuned), and stops at 25°. The energy cost belongs to 07.

### SRF-M14 Dust carried in

Suits, tools and sample boxes bring soil back through the airlock. Per airlock cycle, with $n_s$ suits and $A_t$ (m²) of exposed tool and container surface:

$$m_{in}=(n_s\,a_s+A_t\,a_t)(1-\eta_c)$$

| Surface | $a_s$, kg per suit | $a_t$, kg/m² | Share finer than 10 µm | Label |
|---|---|---|---|---|
| Moon and other airless soil | 0.10 | 0.02 | 6% [7] | Tuned |
| Mars and other soil under air | 0.02 | 0.005 | 6% | Tuned |
| Rock, ice, decks, prepared pads | 0 | 0 | | |

Cleaning removes a share $\eta_c$: none 0, brushing 0.5, suits left outside on a suit port 0.95 (Tuned). Two people with 1 m² of tools bring in 0.22 kg per cycle on the Moon and 0.045 kg on Mars, or half that after brushing: 6.6 kg and 1.3 kg over 60 brushed cycles. The mass and its fine share go to document 07 through GROUND, where they load the cabin air and filters. One percent of $m_{in}$ stays on the hatch seal each cycle and is counted by document 10. Every value except the fine share is Tuned, within a factor of 3.

### SRF-M15 A world that is not yet landable

Before a release makes a world landable, a vehicle can still reach its ground ([campaign design 4.5](../design/campaign/04-bodies.md#45-air-and-contact-on-a-world-that-is-not-yet-landable)). It then meets a **plain surface**: SRF-M3 and SRF-M5 as they stand, and SRF-M4 for a vehicle with legs, on the ground that the installed release holds and draws, with rigid ground in place of soil. **F2 for the contact. The surface itself is a stand-in, not a claim about that world.**

| What | On the plain surface |
|---|---|
| Height | The one height that physics and the picture share ([technical design 03](../tech/03-rendering-and-planets.md), section 5.2). So the surface takes the slope of the ground, and each pad and hull point asks for its own height |
| Bearing | The ground has no limit and nothing sinks into it. The hull still crushes, and a strut still strokes |
| Friction | 0.4 for every contact on every such world, the measured value of a metal pad on lunar soil [2] |
| Rocks | None, neither in the height nor in the picture |
| Generated detail | None finer than 7 m. The octaves of SRF-M1, with their $A_H$, stop at the last lattice of 7 m or more. The crater classes under 16 m are left out, and the lip of the others is rounded: from 0.75 to 1.25 rim radii the height follows the cubic that meets bowl and outer slope in height and steepness. A world with distant detail gets no generated detail at all |
| Plume on the ground, dust, wheels, water, anchors | Not computed: SRF-M7, M8, M14 and the water of SRF-M9 don't run, and no device holds on to the ground |
| Airbags, landing bags, loads on the seats | As on land (SRF-M9). There is no soil for a blunt base to sink into, so its rim and its other hull points take the touch |
| Air, gravity, heat, radiation | As everywhere |

**Why no finer detail.** The generated ground of SRF-M1 is rough at the size of a footpad or a nozzle. On lunar mare the edge of a pad would stand up to 13 cm off the ground or inside it, 6 cm in the middle case. On a landable world soil gives way under the pad and closes the gap. Here nothing gives way. On the coarser ground the middle case is 0.5 cm. One pixel is 2.1 cm from 20 m away, in a view 60° tall at 1080p, and of 100,000 random places 27 were worse than that, at most by 1 cm. The soft ground also says honestly that nobody has modeled it.

**Who gets it.** Every vehicle, with a crew or without, from its first touch until it is frozen (SRF-M5). The first touch is **soft** up to 3 m/s against the ground, the most that the lunar module's legs were built for [2], and **hard** above (Tuned). That is the word in the log and the rule for a vehicle with nobody aboard. With a crew aboard, physics alone decides what becomes of them, and those who live through a hard touch have the same rights as after a soft one. A vehicle that stopped where it first touched would stand on one foot: on a 5° slope the far foot of a lunar module hangs 0.74 m above the ground, on 10° 1.50 m. What is left of a vehicle after a hard touch settles on the same surface. With nobody aboard, the vehicle is inert from the first touch: its engines stop, its valves close and it takes no command ([technical design 02](../tech/02-simulation-runtime.md), section 8). It still settles, slides or topples as this model says. What a crew may do with a vehicle at rest is a rule of the campaign and not of this model. When a later release brings the world's own ground, a vehicle at rest keeps the ground under it as it was, until it leaves ([technical design 04](../tech/04-saves-and-replay.md), section 9).

**What to expect.**

- **It holds on slopes up to 21.8°,** where the slope's tangent is the friction value, if the vehicle doesn't topple first. On more it slides, until the ground is flatter or something catches a foot. A lander that comes down on such ground can topple. Section 7 then decides what breaks, as on any ground. With a crew aboard, the cause is in the flight, as for any loss. With nobody aboard, whatever breaks after a soft first touch belongs to that touch, whose reason is the limit of the release.
- **Without legs it stands badly.** Release 1 has no landing legs. They come with the Moon's own ground. A vehicle there stands on the rim of its nozzle or lies on its hull. Take 5 t with the center of mass 3 m above a nozzle 1 m across. At rest it could stand on a slope of up to 9.5°. Put down gently and parallel to the ground it topples from 8.5°, and from 6.5° if it leans only 0.3° uphill. If it comes down gently and upright, so that one edge touches first, it topples already from 2.5°. A faster touch crushes the rim, which takes up the swing: with a nozzle that takes 17 kN for each chord, 1 m/s dents it by 2 to 5 cm and lets it stand on 4°, and 2 m/s dents it by 7 to 14 cm and lets it stand on 7°. Section 7 counts an engine that touched the ground with its nozzle as unsafe to restart. So a descent without legs has no way home, and the planner and the gate have to say so ([campaign design 1.9](../design/campaign/01-how-the-campaign-works.md#19-the-way-home)).
- **One foot in the air is normal.** The feet of a four-legged vehicle on uneven ground rarely all touch. In the script, 24 of 44 landings that come to rest do so on three feet. The fourth is 8 to 12 cm up in the middle case and 40 cm at most. The same would happen to a real lander on hard ground, so it isn't a fault of the picture.
- **On a very small world it hops.** On Phobos a lunar module that arrives at 0.3 m/s leaves the ground again at 0.10 m/s and is back after 34 s. That is far below escape speed. Loose ground would swallow most of that speed (SRF-M10).

**A world with no solid surface,** such as Jupiter, has no plain surface either. Documents 04 and 03 end the vehicle long before.

## 4. Behavior under time warp

| Regime | What runs | Hand-off |
|---|---|---|
| Live, Fast | Everything above. Legs become active 1 s before predicted contact. During contact and soft capture the whole rigid body runs at 1 ms, with slower forces held between their own updates. | Legs start at rest relative to the hull |
| Coast | Frozen vehicles, hard-captured stacks, rovers driving a planned route from a table | Entered only when settled (SRF-M5), hard captured, or on a route that passed the test in rule 4 |
| Campaign | The same, as ledgers | Dust carried in is a rate times the number of airlock cycles |

1. **Contact blocks warp.** Any unsettled contact holds the object in Live or Fast. Soft capture does too.
2. **Conservation.** Freezing moves the vehicle's leftover momentum into the body it stands on, and its leftover kinetic energy into pad heat. Hard capture sums momenta exactly. Soil removed by a plume is stored per site as ring depths and total mass, and is never reset.
3. **Delegated landings and dockings** ([foundations, section 4.4](00-foundations.md#44-delegated-flights)) run these models unchanged in a flight job. A certified table holds touchdown speed, tilt, strokes, peak strut loads, soil removed and tip margin for the flight's own mass and site. It adds strokes and loads to the unit's running totals and never decides a tip-over or a broken leg. The foundations' rules for when a full job runs apply, with mass, slope and soil class as the ranges and section 7 as the limits.
4. **Rovers in Coast.** A driving wheel is a contact not at rest. The foundations name a planned drive as an exception to the Coast conditions. The rover takes energy and time from a table of SRF-M8 against slope, integrated over the route's slope distribution, as a delegated flight is advanced from a certified table. A route with any segment steeper than the traction limit is refused. The table must match a Live drive of the same route within 5% of energy (SRF-V18).
5. **Events solved in time:** predicted contact, center of mass leaving the pad polygon as cargo moves, hook preload lost, sunrise on ice-bearing ground under a pad (margin recomputed from document 06's ground temperature).
6. **Chance.** Nothing is drawn during a flight. Soil strength, rocks, craters and each small body's surface strength are functions of the campaign seed and place, deck phases of seed, vessel and time interval, and a docking mechanism's capture margin is fixed at build.

Results don't depend on frame rate or warp factor: the contact step is fixed at 1 ms, and a 0.25 ms step moves the stroke by 0.8% and the slide by 0.7% (SRF-V2).

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| GROUND | | Terrain height and normal, slope, soil class and parameters, rock hazard, contact state, floating tilt, frozen flag with its three margins, highest elevation per 1° tile and per body, surface class, optical depth of raised dust along a line of sight, dust carried in per airlock cycle |
| ENV | Gravity, air density and pressure, wind, sea state, ground temperature | |
| PLUME | Per engine: nozzle position and direction, thrust, exit Mach number, temperature and pressure, $\gamma$, gas constant, tail-off | |
| MASS | Mass, center of mass, inertia | Joined mass properties at hard capture; stroke changes pad positions; water taken in |
| FORCE | | Contact force and moment per leg, hull point, wheel, ring and arm |
| COMMAND | Gear deploy, latch, undock, arm motion, wheel drive and steering | |
| LOAD | Hull crush loads and leg attachment limits | Supplied to document 03, which publishes them: force at each leg and ring fitting at 1 ms, and rigid-body acceleration at every seat on three axes at 1 ms |
| HEAT | | Friction and crush heat in pads, heat into launch and landing pads, dust coverage fraction |
| FLUID | | Seal leak of docked joints |
| HEALTH (true copy) | Strut friction, latch and hook faults, wheel motor faults, capture margin | |
| CREW | Suit mobility factor | |
| POWER | Bus state | Wheel motor, arm and latch demand |
| BELIEF | The agency's estimate of terrain and soil, for site maps, warnings and rehearsals | |

Touchdown dispersions for sizing gear and for certified tables are in [document 05](05-attitude-guidance-navigation-communication.md) ("Dispersions at contact"). A flown landing takes its contact state from its own guidance, so nothing is drawn.

## 6. Computing cost

| Model | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| Rigid body during contact | 13 | 150 | 1 ms |
| Leg, each | 18 | 400 | 1 ms |
| Hull point, each | 4 | 60 | 1 ms, only within 2 m of the ground |
| Round rim, each | 5 for each place that touches or is dented | 60 for each place looked at: 11 to 20 of them on its side, up to 72 upright | 1 ms, only within 2 m of the ground |
| Terrain query, each pad, hull point or rim, and each place of a rim that is looked at close to the ground | 0 | 1,500 | 10 ms in the air within 2 m of the ground, then at first contact and per 0.1 m of slide |
| Plume and soil | 48 per site | 3,000 | 100 ms |
| Raised dust along sight lines | 0 | 200 per sensor | 100 ms |
| Rover with four wheels | 25 | 750, plus 1,600 for slip at each update | 10 ms |
| Splashdown | 3 | 60 | 1 ms |
| Floating hull | 1 (water taken in) | 60; 4 million for each new table, spread over 100 steps | 10 ms |
| Airbag, each | 4 | 60 | 1 ms |
| Docking ring | 13 per vehicle | 400 | 1 ms |
| Arm | 14 | 300 | 10 ms |
| Frozen vehicle | 18 per leg stored | 0; 200 per margin check | Event |
| Dust carried in | 1 per airlock | 10 | Per airlock cycle |

A four-legged lander with 16 plain hull points costs about 2,700 operations per 1 ms step, so 27,000 per 10 ms vehicle step. Each round rim in place of a plain point adds 600 to 1,140 per 1 ms step, and one that stands upright up to 4,260. In the air within 2 m of the ground, the 20 queries add 30,000 per vehicle step, and a rim that is about to touch upright up to 16,500 more. At a nanosecond per operation that is 57 µs just before the touch and 27 µs after it, 3% and 1% of the 2.25 ms allowance for a vehicle step and 23% and 11% of the 250 µs goal. Nothing iterates except wheel slip, which always takes 40 bisections.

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
| `seal_dust` | Dust mass on each hatch seal, from SRF-M14 | Slow leak |
| `splash_accel` | From 03 and 07 | Structure or crew injury |
| `float_tilt` | 90° when settled | Hatch and antennas under water until uprighted |
| `flood_mass` | $\rho_w$ times hull volume, less vehicle mass | Vehicle sinks |
| `airbag_pressure`, `rock_height_under_bag` | Bag rating; remaining gap | Bag bursts |
| `capture_margin` | 1.0 to 1.5 times the capture limits, hidden, fixed at build | No capture; ring pushes back |
| `scs_load`, `hcs_load` | Table in SRF-M11 | Ring damage; hook failure |
| `hook_preload` | 31,300 N minimum per hook | Seal opens, leak to 07 |
| `docking_petal_load` | 1,000 to 3,500 N by position [6] | Petal bent, port unusable |
| `arm_tip_force`, `arm_tip_torque` | Arm rating | Clutch slip or lost grapple |
| `wheel_slip`, `wheel_sinkage` | 0.95; one third of radius | Stuck |
| `pad_heat` | Pad design | Spalled concrete, debris at engines |

Crushable struts are not reusable, so their stroke is a running total per unit.

## 8. Validation cases

[`checks/check_09_surface.py`](checks/check_09_surface.py) makes 49 comparisons: 28 pass, 14 are fits and 7 miss. A fit is never counted as a pass. Nine more cases are targets that need the real implementation. [Document 13](13-validation-plan.md) collects them all.

| ID | Quantity | Kind | Computed | Expected | Tolerance | Unit | Source | Venue | Status |
|---|---|---|---|---|---|---|---|---|---|
| SRF-V1a | Two-stage honeycomb stroke plus elastic give at 3.05 m/s, 1 ms step | Analytic | 0.3546 | 0.3526 | 2% | m | Energy balance | Design script | Checked, pass |
| SRF-V1b | Sum of pad loads at rest over weight | Analytic | 1 to 10⁻¹⁵ | 1 | 10⁻⁴ | | Statics | Design script | Checked, pass |
| SRF-V2a | Main stroke at 1 ms against 0.25 ms, design corner on 12° | Analytic | 0.2577 | 0.2556 | 3% | m | Smaller step | Design script | Checked, pass |
| SRF-V2b | Slide in 1.5 s at 1 ms against 0.25 ms | Analytic | 1.310 | 1.301 | 5% | m | Smaller step | Design script | Checked, pass |
| SRF-V3a | Speed that tips a rigid-legged lander, six slopes from 0 to 25° | Analytic | −3% to +3% | $v_{trip}$ of SRF-M6 | 6% | m/s | Momentum and energy | Design script | Checked, pass (6 comparisons) |
| SRF-V3b | Steepest slope it stands on | Analytic | 39.75 | 39.65 | 1 | ° | Statics | Design script | Checked, pass |
| SRF-V4a | Tip-overs in 48 landings at the corners of the Apollo design envelope, 12° slope, ±6° tilt | Component | 0 | 0 (0.998 chance of a stable landing) | 0 | | [2] | Design script | Checked, pass |
| SRF-V4b | Largest main stroke in those landings | Component | 0.552 | Below 0.812 | 0 | m | [2] | Design script | Checked, pass |
| SRF-V5a | Apollo 11: largest pad slide | Mission | 55 | 2.5 to 7.6 | 0 | cm | [11], [1] | Design script | Checked, **miss** |
| SRF-V5b | Apollo 11: deepest pad penetration | Mission | 6.2 | 2.0 to 7.6 in photographs | 0 | cm | [1] | Design script | Fit |
| SRF-V5c | Apollo 11: largest main strut stroke | Mission | 3.6 | Below 2.5 | 0 | cm | [11] | Design script | Checked, **miss** |
| SRF-V5d | Apollo 11: summed stroke error over all struts, against photographs | Mission | 37.1 | No worse than five published simulations, 25 to 31 | 0 | cm | [1] | Design script | Checked, **miss** |
| SRF-V5e | Apollo 11: side struts, largest summed difference from four published simulations | Mission | 26.9 | Below 31 | 0 | cm | [1] | Design script | Fit |
| SRF-V6a | rms slope of generated ground, 0.6 to 10 m baselines, $H$ 0.6 to 0.95 | Analytic | Worst 4.3% off | Power law | 5% | | SRF-M1 | Design script | Fit ($A_H$ was set on this statistic) |
| SRF-V6b | Detail added at the measured grid points | Analytic | 0 | 0 | 10⁻¹² | m | SRF-M1 | Design script | Checked, pass |
| SRF-V6c | Same ground on a second visit in reverse order | Analytic | 0 | 0 | 0 | m | SRF-M1 | Design script | Checked, pass |
| SRF-V7a | Scour depth at 1 to 2 m radius, one Apollo landing | Component | 6.5 | 6 | 1 | cm | [7] | Design script | Fit ($\Lambda$ fitted to it) |
| SRF-V7b | Soil removed by one Apollo landing | Component | 22 | 11 to 26 | 0 | t | [7] | Design script | Fit ($C_f$, $\Lambda$ and descent speed) |
| SRF-V8 | Philae's first hop, 0.325 m/s outward | Mission | 124 | 111 | 20% | min | [12]; inputs unconfirmed | Design script | Fit |
| SRF-V9a | OSIRIS-REx: time from contact to reversal, soil pressure from the first 0.7 s | Mission | 8.9 | 9 | 2% | s | [5], [13], [14] | Design script | Fit |
| SRF-V9b | OSIRIS-REx: deepest point | Mission | 0.59 | 0.49 (unconfirmed; "nearly half a meter" in [13]) | 10% | m | [5], [13], [14] | Design script | Checked, **miss** |
| SRF-V10a | Soft capture of 25 t at 0.10 m/s, peak load | Component | 3.0 | Below 6.5 | 0 | kN | [6] | Design script | Fit (ring values Tuned) |
| SRF-V10b | Soft capture stroke with no damping | Analytic | 0.10801 | 0.10801 | 10⁻⁶ | m | $v\sqrt{\mu_e/k_r}$ | Design script | Checked, pass |
| SRF-V11a | Rover slip on level soil | Component | 5.2 | 2 to 5 | 5% of the upper end | % | [4] | Design script | Checked, pass |
| SRF-V11b | Steepest slope the rover climbs | Component | 26.6 | 18 to 23 in soil tests | 0 | ° | [4] | Design script | Checked, **miss** |
| SRF-V12 | 41 capsule drops onto water, computed over measured peak, mean of each group: flat; flat with sideways speed; tilted 5 to 8°, 17 to 21°, 23 to 27°, 33 to 38° | Component | 1.02; 1.01; 0.96; 0.88; 1.11; 1.06 | 1 | 20% | ratio | [17] | `check_09` | Fit, one number and one term for all |
| SRF-V13 | Mars Pathfinder peak load and first bounce | Mission | | Flight accelerometers | 20% | g, m | To be opened | Headless mission | Target |
| SRF-V14 | Surveyor touchdown strut loads and pad depth | Mission | | Surveyor reports | 20% | N, m | To be opened | Headless mission | Target |
| SRF-V15 | Odysseus and SLIM from their reported touchdown states | Mission | | Both ended off their legs (unconfirmed) | Right outcome | | To be opened | Headless mission | Target |
| SRF-V16 | Rover energy over the Apollo 15 traverse, 27.9 km | Mission | | Battery telemetry | 15% | W h | [4] | Headless mission | Target |
| SRF-V17 | Frozen landing after one campaign year against Live | Analytic | | Same pose | 1 mm | m | Section 4 | Headless mission | Target |
| SRF-V18 | Rover route in Coast against the same route in Live | Analytic | | Same energy | 5% | W h | Section 4 | Headless mission | Target |
| SRF-V19 | Mercury-Redstone 3 water impact with landing bag | Mission | | Flight report | 20% | g | [Mission](missions/suborbital-mercury-redstone-3.md) | Headless mission | Target |
| SRF-V23a | Longest time from the touch until each of these is frozen: a capsule on soil and one in waves of 2 m, a lander on airbags, and on the plain surface of the Moon a tank on its side, a cone and a vehicle that toppled | Analytic | | Below 15 | 0 | min | SRF-M5 | Headless mission | Target |
| SRF-V23b | The same for a booster on a ship's deck and one in the arms of a tower | Analytic | | Below 15 | 0 | min | SRF-M5 | Headless mission | Target |
| SRF-V20a | Floating cylinder: righting lever at 1° | Analytic | 5.497 | 5.527 | 1% | mm | Closed form | Design script | Checked, pass |
| SRF-V20b | Apollo capsule models of 9,000 lb: lowest center of mass at which each can also float upside down. Outer shape, then pressure vessel, each centered and 40 in off center | Component | 0.70, 0.92, 0.89, 1.07 | 0.66, 0.90, 0.93, 1.04 | 0.10 | m | [16] | Design script | Checked, pass (4 comparisons) |
| SRF-V20c | The same outer shape: highest center of mass at which it can still float upright, 10 and 20 in off center | Component | 1.49, 0.99 | 1.73, 1.13 | 0.10 | m | [16] | Design script | Checked, **miss** (2 comparisons) |
| SRF-V21a | Plain surface: a 10° slope given as heights against the same slope as one plane, longest slide of a vehicle on four rigid points | Analytic | 0.3730 | 0.3733 | 2% | m | SRF-M1, SRF-M3 | Design script | Checked, pass |
| SRF-V21b | Plain surface: steepest slope on which that vehicle stays where it was put | Analytic | 21.75 | 21.80 | 0.5 | ° | Friction 0.4 | Design script | Checked, pass |
| SRF-V21c | Plain surface on mare: gap under a ring of 0.47 m radius laid on the stored plane, all but 1 of 1,000 random places under 18° | Analytic | 1.83 | Below 2.14 | 0 | cm | One pixel from 20 m, view 60° tall at 1080p | Design script | Checked, pass |
| SRF-V21d | The same on highland | Analytic | 1.85 | Below 2.14 | 0 | cm | As SRF-V21c | Design script | Checked, pass |
| SRF-V22a | Tank of 5 t and 1.83 m radius on its side, on two rims that crush at 6.4 kN each, inertia $0.9MR^2$: speed after rolling from rest for 20 s down 12° | Analytic | 3.16 | 3.55 | 15% | m/s | Smooth cylinder | Design script | Checked, pass |
| SRF-V22b | The same tank on 5°: deepest dip into the ground | Analytic | 0.72 | Below 2.14 | 0 | cm | As SRF-V21c | Design script | Checked, pass |

Tolerances that differ from the foundations' defaults: 2% for SRF-V1a because the energy balance ignores half of the elastic give, 6% for SRF-V3a because the test lander's legs are stiff springs and the search grid has 2% steps, 20% for the contact targets because soil varies by a factor of 2, 0.10 m for SRF-V20b and c, set before the run, because the values were read from a small printed figure, and 15% for SRF-V22a because a rim of 72 places rolls over its corners and loses some speed at each.

**The Apollo 11 case.** The 2026 paper [1] gives two input sets. The rows use the first as published: the reconstructed speeds and tilt, a 4.5° slope, the nominal 7,063.5 kg, and soil of 350 kN/m with $\mu$ = 0.33. The second (4,932 kg, which the paper calls Apollo 11's mass, 4.2° and $\mu$ = 0.36) has a soil damper that the paper doesn't define, so it is only a cross-check: slide 38 cm, main stroke 0.2 cm, stroke error 30 cm. The sources don't define the slope direction or the tilt signs, so all 32 combinations were run. The table gives medians; the slide ranges from 36 to 104 cm. Slide is the largest distance any pad ends from its first touch. A leg's left and right struts are read as seen looking outward, which is closer to all four published simulations (14 to 27 cm against 39 to 52 cm). The engine's fading thrust was left out. The limits were settled after an exploratory run, so rows that land inside them are fits.

**The slide miss.** The mission report's own simulation gives a slide of 1 to 3 inches, struts stroking less than 1 inch and a penetration of 2.5 to 3.5 inches [11], and the paper reads at most 7.6 cm of slide from the photographs [1]. The 1972 gear report quotes 18 to 22 inches (46 to 56 cm) from a later simulation [2], which this model reproduces. Friction of 0.33 under lunar weight alone needs 39 cm to stop the touchdown's 0.65 m/s, so a slide of a few centimeters means the real pads gripped far better than sliding friction. The photographs agree: their 44 cm of side-strut stroke is 990 J at the 2,224 N tension load, against 1,040 to 1,500 J of sideways kinetic energy for the two masses. Holding the model's pads fixed is not the answer: the slide falls to 5.5 cm, but the side struts then stroke 7 cm in total and the main struts 12 cm. So the side grip of a sunk pad in SRF-M2 is too weak, and the sharing of load between main and side struts when a pad holds needs checking against the original analysis (SRF-Q1).

**The erosion case** tests the plume model, not the erosion law. The efficiency and the 11 to 26 t come from the same paper, $C_f$ and $\Lambda$ are fitted to other numbers in it, and the answer moves from 12 to 41 t with the assumed descent speed.

**Philae.** The 38 cm/s rebound and the hop of 1 hour 50 minutes are published [12]. The comet GM of 666.2 m³/s², the site radius of 2,400 m and the outward share of 0.325 m/s are unconfirmed. With the whole 0.38 m/s outward the hop lasts 164 min, so the result rests on that split.

**OSIRIS-REx.** The burn is assumed even over its 24 s. The comparison was set up after the numbers were known, so the time that agrees is a fit. The depth misses either way.

**The floating miss.** The model turns the capsule over too early when its load is off center, so it errs toward warning the player. The outline was read from the same small figure, and the slope of the righting lever near upright depends strongly on the radius at the waterline, but the cause isn't settled.

**The climbing miss.** The model gives the soil's full friction angle to the wheel. The tests reached a lower figure because a slipping wheel digs and pushes soil downhill. Route planning caps slopes at 23° until the slip-sinkage term has been fitted.

## 9. What is uncertain or speculative

1. **Large landers on unprepared ground (Speculative).** Every number for a thrust above 50 kN on the Moon or Mars is an extrapolation. The erosion law's author says no theory yet predicts when bulk cratering starts under larger landers [7].
2. **Soil at the poles, in permanent shadow, on ice moons and on untouched asteroids (Speculative).** No strength has been measured there. The game draws wide ranges and lets probes narrow them ([document 14](14-world-knowledge.md), WLD-M1 and WLD-M6).
3. **Two soil laws miss their tests:** side grip of a sunk pad on lunar soil (SRF-V5a) and resistance with depth on a loose asteroid (SRF-V9b).
4. **Tuned contact values.** Changing the damping ratio from 0.5 to 0.1 moves the stroke by less than 0.1%. Stiffness matters more, through the elastic give: with strut and ground four times softer, the permanent stroke is 9% shorter.
5. **Dust speed and specific surface.** The optical depth could be wrong by a factor of 3, which changes what the player sees at 20 m but not at 5 m.
6. **No public data was compared** for tower catch, booster legs, deck response, dust carried in and airbags. The first four are Tuned throughout. No test of a landing on Earth soil was compared either.
7. **Unconfirmed values** are marked where they appear: in SRF-M1, SRF-M2, SRF-M7, SRF-M10 and SRF-M12, and in rows SRF-V8 and SRF-V9b.

## 10. Questions for other teams

- **SRF-Q1 (13, [Apollo 11 mission](missions/apollo-11.md)).** The touchdown reconstruction needs the original analysis behind the mission report's 1 to 3 inch slide: the slope direction, the sign conventions for tilt, the soil grip it assumed, and the landed mass, for which the 2026 paper gives both 7,063.5 and 4,932 kg.

## 11. Sources

1. NASA, *Apollo 11 LM Touchdown Dynamics* verification paper for lunar lander simulation, NTRS 20260001760, 2026. https://ntrs.nasa.gov/api/citations/20260001760/downloads/Apollo%2011%20LM%20Touchdown%20Dynamics%20VnV%20HLS.pdf . Read. Gear geometry, crush loads, soil sets, touchdown state, strut strokes, slide and penetration.
2. NASA, *Apollo Experience Report: Lunar Module Landing Gear Subsystem*, TN D-6850, 1972. https://www.nasa.gov/wp-content/uploads/static/history/alsj/tnD6850LMLandingGearSubsytem.pdf . Read in part. Design envelope, energy, friction, stable-landing probability, the 18 to 22 inch slide.
3. P. Metzger, *Erosion rate of lunar soil under a landing rocket, part 1: identifying the rate-limiting physics*, arXiv 2403.18583, 2024. https://arxiv.org/pdf/2403.18583 . Read. Erosion law.
4. N. Costes, J. Farmer, E. George, *Mobility Performance of the Lunar Roving Vehicle: Terrestrial Studies, Apollo 15 Results*, NASA TR R-401, 1972. https://www.nasa.gov/wp-content/uploads/static/history/alsj/19730008090_1973008090.pdf . Read in part; the energy tables were not reached. Soil values, slip, slopes, speed.
5. K. Walsh and others, *Near-zero cohesion and loose packing of Bennu's near subsurface revealed by spacecraft contact*, 2022. https://pmc.ncbi.nlm.nih.gov/articles/pmid/35857450 . Read. Contact speed, mass, head area, force, speed change, back-away after about 6 s.
6. *International Docking System Standard Interface Definition Document*, Revision F, 2022. https://ntrs.nasa.gov/api/citations/20220011643/downloads/IDSS%20IDD%20Rev%20F%20Final_07262022.pdf . Read. Capture conditions and load tables.
7. P. Metzger, *Erosion rate of lunar soil under a landing rocket, part 2: benchmarking and predictions*, arXiv 2403.18584, 2024. https://arxiv.org/pdf/2403.18584 . Read. Efficiency, threshold, first dust at 31.5 m, mass per landing, scour depth, share of fines.
8. L. Roberts's plume theory, through P. Metzger and others, *Modification of Roberts' Theory for Rocket Exhaust Plumes Eroding Lunar Soil*. https://arxiv.org/pdf/2104.05198 . Seen in search results, not read.
9. M. Golombek and others, *Rock Size-Frequency Distributions at the InSight Landing Site, Mars*, Earth and Space Science, 2021. https://doaj.org/article/98ae1be227d846ee84e6d8001674918b . Seen in search results, not read.
10. USGS Astrogeology, *Moon LRO LOLA, SELENE Kaguya TC DEM Merge 60N60S 59m*. https://astrogeology.usgs.gov/search/map/moon_lro_lola_selene_kaguya_tc_dem_merge_60n60s_59m . Seen in search results, not read.
11. NASA Manned Spacecraft Center, *Apollo 11 Mission Report*, MSC-00171, 1969, section 5.4, Landing dynamics. https://www.nasa.gov/wp-content/uploads/static/apollo50th/pdf/A11_MissionReport.pdf . Read in part. Touchdown speeds, slide, penetration, strut stroke.
12. ESA, *Three touchdowns for Rosetta's lander*, 2014. https://www.esa.int/Science_Exploration/Space_Science/Rosetta/Three_touchdowns_for_Rosetta_s_lander . Read. Touchdown times, rebound speed, hop duration.
13. NASA Scientific Visualization Studio, *OSIRIS-REx Sample Collection Science Results*, transcript. https://svs.gsfc.nasa.gov/vis/a010000/a014100/a014179/TAG_Science_Transcript.html . Read. Thrusters fired 6 s after contact for 24 s; reversal at nine seconds, nearly half a meter down.
14. NASA, *OSIRIS-REx TAGs Surface of Asteroid Bennu*, 2020. https://www.nasa.gov/solar-system/osiris-rex-tags-surface-of-asteroid-bennu . Read. Contact at 10 cm/s, back-away at 40 cm/s.
15. University of Maryland, ENAE 788X, *Terramechanics 1: Passive Rolling Resistance*, 2024. https://spacecraft.ssl.umd.edu/academics/788XF24/788XF24L07.terramechanics1.pdf . Read. Sinkage constants of dry sand, sandy loam, clay and lunar soil.
16. R. D. White, *Apollo Experience Report: Command Module Uprighting System*, NASA TN D-7081. https://ntrs.nasa.gov/api/citations/19730010171/downloads/19730010171.pdf . Read. The two floating attitudes and, in figure 3, model tests of which one each center of mass gives.
17. J. R. McGehee, M. E. Hathaway, V. L. Vaughan Jr., *Water-Landing Characteristics of a Reentry Capsule*, NASA MEMO 5-23-59L, 1959. https://ntrs.nasa.gov/api/citations/19980228040/downloads/19980228040.pdf . Read. Tables I to III: the capsule and the peaks of 41 drops.
18. NASA, *Proceedings of a Conference on Results of the First U.S. Manned Suborbital Space Flight*, June 1961. https://ntrs.nasa.gov/api/citations/19720065957/downloads/19720065957.pdf . Read in part. What Mercury's landing bag was built for, and the experiments on landing loads.
