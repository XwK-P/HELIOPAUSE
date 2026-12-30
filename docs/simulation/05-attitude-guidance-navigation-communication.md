# 05 Attitude, guidance, navigation and communication

This document covers how a vehicle turns, how it decides where to push, how well it knows where it is, and how it talks to home.

| Decision | Choice | Why |
|---|---|---|
| How a vehicle turns | Track its spin momentum directly | Draining tanks, docking, spinning wheels and time warp keep the right motion without special cases |
| Long thin craft left spinning | Flexing parts slowly turn the spin into a tumble, at a rate set for each vehicle | The first American satellite did this. The outcome is right and its timing is good to a factor of about two. |
| Holding attitude under time warp | Follow every thruster pulse | A warped flight uses the same propellant as a watched one, to 0.01% in most cases and 0.2% in the worst found |
| Warning that a rocket will shake itself apart | A panel that shows how far control strength may rise, and how far it may fall | The limits match a full simulation of an invented rocket in both directions |
| Ascent | A fixed pitch program, then the Shuttle's guidance method | Reproduces the burn time of Apollo 11's third stage to 0.3% and of the lunar module's ascent to 0.1% |
| Landing | Apollo's guidance equations for the Moon, a least-propellant plan for boosters and Mars | The start of Apollo 11's final approach comes within 1.6% of the flight plan. The descent from there is fitted to the plan. |
| What the crew knows | Every vehicle carries an estimate, a claimed uncertainty and the real error | Instruments can be wrong in a statistically honest way at almost no cost |
| Radio | Signal strength from power, antennas and distance, plus light time and the Sun in the way | Pioneer 10's last telemetry, sent from 80 times Earth's distance from the Sun, just gets through, as it did |
| Remote control | Nobody flies by hand across more than about 0.3 seconds of delay | The player writes a script or puts a crew nearby |

## 1. What it covers and what the player notices

This document owns attitude, control torques, guidance, navigation estimates and communication links. Thruster and engine performance come from [02](02-propulsion.md), mass properties and slosh and bending modes from [03](03-structures-and-mass.md), aerodynamic forces and the entry blackout from [04](04-aerodynamics-atmospheres-entry.md).

Players notice it in six ways. A long thin upper stage left spinning goes end over end. A rocket with too much control gain shakes itself apart, and the stability panel said it would. Holding attitude costs propellant that a better attitude would save. A radar reading or a ground tracking pass shrinks the ellipse on the map. A lander behind the Moon is on its own. A probe at 120 au answers 33 hours after the question.

## 2. Fidelity decisions

| Effect | Level | Evidence | What the player gains, or the error left |
|---|---|---|---|
| Rigid-body rotation with changing mass | F2 | Established | Hand-flying, tumbling, staging and docking dynamics |
| Structural and fluid energy dissipation (outside modeled slosh) | F1 | Tuned | Flat spin of long spinners. Time to a 60° cone was 55% short on Explorer 3. |
| Thrusters, gimbals, wheels, control moment gyros, magnetic torquers | F2 | Established | Saturation, singularity, minimum impulse and rate limits all become design choices |
| Engine inertia reacting on the vehicle ("tail wags dog") | Left out | | Shifts phase near 5 to 10 Hz. Matters only if the engine is more than about 2% of vehicle mass. |
| Gravity-gradient, solar, magnetic, venting torques | F2 | Established | Station and probe design. Residual dipole is Tuned. |
| Crew motion | F1 | Tuned | Pointing noise only, since a crew member who pushes off also stops |
| Autopilot with bending and slosh | F2, one plane per axis | Established | Margins on both sides that predict real instability. Coupling between axes is left out. |
| Handling-quality rating | F1 | Tuned | A Cooper–Harper style score after each hand-flown task |
| Ascent, landing and entry guidance | F2 | Established | Autopilots that miss, saturate and run out of propellant like real ones. Skip entries are not covered (GNC-M12). |
| Navigation | F1 for the filter, F2 for its inputs | Established | Honest uncertainty. The error follows linear dynamics about the true path, so it is optimistic when the error is over about 1% of the distance to the body. |
| Wheel jitter, gyro scale factor and misalignment | Left out | | Below 0.01 arcsecond for good wheels. Telescope image quality is not simulated. |
| Radio links | F1 | Established | About 1 dB, from the uncertainty in noise and coding thresholds. Weather is a margin, not a history. |
| Laser links | F1 | Tuned | Rate scaled from one flown link |

## 3. Models

### 3.1 Conventions

Vectors with subscript $B$ are in the vehicle frame, others in the body-centered inertial frame. $R(q)$ is the rotation matrix of the attitude quaternion $q$ (scalar first, vehicle to inertial). $\otimes$ is the quaternion product. All moments are about the current center of mass $\mathbf r_{cm}$. The step is $h$ = 10 ms in Live.

| Task | Rate |
|---|---|
| Rotation, actuators, autopilot inner loop | 100 Hz |
| Player script | 100 Hz for waits, limits and gates, 10 Hz for a control held from an expression |
| Guidance, navigation filter, link budget, stability panel | 1 Hz (ascent and Apollo landing guidance 0.5 Hz) |
| Slow navigation errors, near a body / in heliocentric cruise | once per 60 s / once per hour, on a fixed grid in simulation time |

Each result takes effect at a fixed tick after its inputs were read, whatever the processor did meanwhile. The autopilot's delay is two ticks (20 ms). A convex guidance solution's delay is 50 ticks.

### 3.2 GNC-M1 Rigid-body rotation

F2, Established. The state is $q$ and the total angular momentum $\mathbf H$ in inertial axes (N m s), 7 values. Angular velocity is computed, not stored:

$$\boldsymbol\omega_B = I^{-1}\left(R^T\mathbf H - \mathbf h_{int}\right),\qquad \dot q = \tfrac12\, q\otimes(0,\boldsymbol\omega_B),\qquad \dot{\mathbf H} = R\,\boldsymbol\tau_B$$

$$\boldsymbol\tau_B = \sum_i\left[\mathbf M_i + (\mathbf r_i-\mathbf r_{cm})\times\mathbf F_i\right]-\sum_j \dot m_j\,\mathbf l_j\times(\boldsymbol\omega_B\times\mathbf l_j)$$

$I$ is the inertia tensor from MASS (kg m²). $\mathbf h_{int}$ is the momentum stored in wheels and gyros relative to the vehicle. $\mathbf F_i,\mathbf M_i,\mathbf r_i$ are each FORCE packet's force, moment and point of application. The last sum is jet damping: $\dot m_j$ is the mass flow of engine $j$ (kg/s, positive out) and $\mathbf l_j$ runs from the center of mass to its exit. There is no $\dot I$ term, because $I$ is applied to a conserved momentum.

Integrate $q$ and $\mathbf H$ together with fourth-order Runge–Kutta, then divide $q$ by its length. Use $n=\lceil|\boldsymbol\omega_B|h/0.1\rceil$ equal substeps, at most 20. That covers 200 rad/s, where any vehicle has already come apart.

**Slosh.** While propellant sloshes, the pitch and yaw motion and the slosh masses are solved together by the coupled equations of [STR-M9](03-structures-and-mass.md#str-m9-slosh), with outside forces held constant over the step. $I$ and $\mathbf H$ then leave the slosh masses out, and the pitch and yaw parts of $\boldsymbol\tau_B$ are $I$ times the mean angular acceleration that STR-M9 returns. A slosh force from the previous step is never applied as a torque, because that would feed energy into the wave.

Two events need rules:

- **Docking.** For parts 1 and 2 with masses $m_1,m_2$, relative position $\mathbf d$ and relative velocity $\mathbf u$ (2 with respect to 1), $\mathbf H=\mathbf H_1+\mathbf H_2+\frac{m_1m_2}{m_1+m_2}\,\mathbf d\times\mathbf u$. The new inertia then gives the new rate.
- **Separation.** Each part keeps $\boldsymbol\omega$, gets $\mathbf H_k=RI_k\boldsymbol\omega_B$ plus its share of wheel momentum, and velocity $\mathbf v_{cm}+\boldsymbol\omega\times(\mathbf r_k-\mathbf r_{cm})$. Springs and pushers add equal and opposite impulses.

Rotation about the intermediate axis is unstable with no extra modeling. A body with inertias 12,000, 25,000 and 31,000 kg m² spinning at 0.3 rad/s about the middle axis, with a 0.02 rad/s disturbance, flips every 56.5 s.

The Coriolis force of propellant moving inside the tanks, $2\dot m\,\boldsymbol\omega\times\mathbf v_{prop}$, is left out. It is under 1% of jet damping for chemical stages.

### 3.3 GNC-M2 Energy dissipation and flat spin

F1, Tuned. Flexing antennas and structure turn rotation energy into heat without changing $\mathbf H$. Replace $\boldsymbol\omega_B$ in the quaternion equation only by

$$\boldsymbol\omega_k=\boldsymbol\omega_B+\gamma\,\mathbf H_B\times\boldsymbol\omega_B,\qquad \gamma=\frac{1}{2Q\,|\mathbf H|\,I_{max}\left(1/I_{min}-1/I_{max}\right)}$$

with $\mathbf H_B=R^T\mathbf H$, $I_{min},I_{max}$ the extreme principal inertias and $Q$ the quality factor. When $I_{max}/I_{min}$ is below 1.001, set $\gamma$ = 0. Kinetic energy falls at $\gamma|\mathbf H_B\times\boldsymbol\omega_B|^2$, which goes to HEAT. For a slender symmetric body the cone angle $\theta$ between the long axis and $\mathbf H$ grows as

$$\tan\theta=\tan\theta_0\;\exp\!\left(\frac{|\mathbf H|}{2Q\,I_{max}}\,t\right)$$

and settles at 90°, which is flat spin. For a flat body the same term damps the wobble.

| Vehicle | $Q$ | Basis |
|---|---|---|
| Flexible whip antennas | 540 | Fitted to Explorer 1: 60° cone after one 90-minute orbit, assuming the cone began at 1° |
| Slender rigid structure without whips | 55,000 | Fitted to Explorer 3: cone doubled in about a day [1] from an assumed 10°, with Explorer 1's spin and inertia ratio. Its whips had been removed [31]. |
| Partly filled tanks, Coast only | 100 | Tuned. In Live the slosh model of 03 supplies the loss, and this term uses the structure's $Q$. |
| Nutation damper fitted | 20 | Tuned |

Explorer 1 spun at 11 revolutions per second with an inertia ratio of about 75 [1]. Its precession rate was 0.92 rad/s, and conservation of momentum puts its final end-over-end period at 6.8 s with 1.3% of the original spin energy left. Its $Q$ is 361 if the cone began at 0.1° and 833 if it began at 5°.

### 3.4 GNC-M3 Actuators

F2, Established unless marked.

**Thrusters.** Document 02 supplies force, mass flow, valve delays, the minimum on-time $t_{min}$ of each jet (10 to 40 ms, 14 ms on the lunar module [44]) and the lower specific impulse of short pulses ([PRP-M16](02-propulsion.md#prp-m16-small-thrusters)). This document chooses which jets fire. At design time, and again when a jet fails or the center of mass moves more than 2% of the smallest jet arm, solve twelve small linear programs, one for each positive and negative unit force and torque:

$$\min_{u\ge0}\sum_j\dot m_ju_j\quad\text{subject to}\quad Bu=\mathbf e_k$$

Column $j$ of the $6\times n$ matrix $B$ is jet $j$'s force and moment. Use the simplex method with Bland's rule, which always ends with the same answer. If a direction has no exact solution, drop the force rows and mark the axis as cross-coupled for the player. At run time a wanted impulse $\mathbf c$ (six components) needs on-times $t_j=\sum_kU_{jk}\max(0,\pm c_k)$ from the stored solutions $U$. Serve torque first. If any $t_j$ exceeds the step, scale all of them by the same factor. Carry forward any $t_j$ below half of $t_{min}$, and round the rest up to it. A pulse acts as 02 specifies, as an impulse $J$ at its true time $t_c$ in the step. With a fixed step that means adding $J/m$ to the velocity and $(J/m)(h-t_c)$ to the position, and the same for angle.

**Engine gimbals.** This document commands the angle $\delta_c$. The actuator's response, rate limit and travel belong to 02 ([PRP-M12](02-propulsion.md#prp-m12-thrust-vector-control-actuators)). With several engines, the wanted pitch, yaw and roll moments are spread by least squares over the axes that are running, and the matrix is rebuilt at an engine failure.

**Reaction wheels.** One value each, momentum $h_w$ along the wheel axis. A control torque $\tau$ on the vehicle changes it by $\dot h_w=-\tau$. The limit $|\tau|\le\tau_{max}$ falls linearly to zero between 90% and 100% of $h_{max}$. POWER demand is $|\tau h_w/J_w|/0.8$ while speeding up plus 5% of rated power at full speed (Tuned), with $J_w$ the wheel inertia. A saturated wheel stops controlling and the vehicle drifts.

**Control moment gyros.** A double-gimbal cluster such as the Station's is three values, the summed momentum $\mathbf h$, held inside a sphere of radius $n h_0$ with torque limit $n\tau_0$. Four units of 4,760 N m s and 258 N m [2] give 19,040 N m s. Single-gimbal pyramids are four gimbal angles $\delta_i$ with skew $\beta$:

$$\mathbf h=h_0\begin{bmatrix}-c_\beta s_1-c_2+c_\beta s_3+c_4\\ c_1-c_\beta s_2-c_3+c_\beta s_4\\ s_\beta(s_1+s_2+s_3+s_4)\end{bmatrix},\qquad \dot{\boldsymbol\delta}=-A^T\left(AA^T+\lambda E\right)^{-1}\boldsymbol\tau,\qquad A=\partial\mathbf h/\partial\boldsymbol\delta$$

where $s_i,c_i$ are the sine and cosine of $\delta_i$. $E$ is symmetric with ones on the diagonal, and its elements 12, 13 and 23 are $0.01\sin(\pi t/2+k\pi/2)$ for $k$ = 0, 1 and 2. $\lambda=0.01h_0^2\exp(-10m)$, with $m=\sqrt{\det(AA^T)}/h_0^3$ as the closeness to a singularity shown to the player. Solve the $3\times3$ system by cofactors and limit gimbal rate to 1 rad/s. The constants are Tuned. Near a singularity the torque points slightly wrong, as with real steering laws. At $\beta$ = 54.74° the envelope is 3.16 $h_0$ along $x$ and 3.27 $h_0$ along $z$.

**Magnetic torquers.** $\boldsymbol\tau=\mathbf m\times\mathbf B$, with $\mathbf B$ from ENV in tesla and dipole $\mathbf m$ in A m². To unload excess momentum $\Delta\mathbf h$, command $\mathbf m=k(\Delta\mathbf h\times\mathbf B)/|\mathbf B|^2$ with $k$ = 0.001 /s, clipped to the hardware limit. Nothing happens along $\mathbf B$, and nothing happens at the Moon or Mars.

**Aerodynamic surfaces.** First-order lag of 0.05 s with a rate limit of 25°/s (Tuned). Document 04 turns the angle into force. Below 100 Pa of dynamic pressure the autopilot stops using them.

### 3.5 GNC-M4 Disturbance torques

F2, Established. Aerodynamic torque arrives in 04's FORCE packet and sunlight's in 01's, which has a force for each flat plate ([ORB-M5](01-orbital-mechanics.md#orb-m5-forces-other-than-the-origin-bodys-gravity)). GNC-M1 turns both into torque from the point where each force acts, so force and torque always agree.

| Torque | Equation | Size |
|---|---|---|
| Gravity gradient | $\dfrac{3\mu}{r^3}\,\hat{\mathbf r}_B\times I\hat{\mathbf r}_B$ | 19 mN m for a 10,000 kg m² difference at 45° in a 400 km orbit |
| Sunlight | $\sum_i(\mathbf r_i-\mathbf r_{cm})\times\mathbf F_i$ over 01's plates | 0.59 mN m for 100 m² with a reflection factor of 1.3 and a 1 m arm at 1 au, or 51 N m s per day |
| Magnetic | $\mathbf m_{res}\times\mathbf B$ | 0.03 mN m per A m² in low Earth orbit |
| Venting, boil-off | $\mathbf F=-\dot m\,\mathbf v_e$ at the vent | from 02 and 07 |
| Crew push-off | Angle jump $m_cL\,d/I$ when mass $m_c$ moves $d$ at arm $L$ | no net momentum |

$\mu$ is the body's GM and $\hat{\mathbf r}$ the unit vector from its center. The residual dipole defaults to 1 A m² per 1,000 kg (Tuned).

### 3.6 GNC-M5 Autopilot

F2, Established. With target attitude $q_c$ and rate $\boldsymbol\omega_c$, take the error $q_e=q_c^{-1}\otimes q$, flip its sign if the scalar is negative, and set $\boldsymbol\phi=2\mathbf q_{e,vec}$ (rad). Per axis $i$:

$$\omega_{ref,i}=\omega_{c,i}-\mathrm{sign}(\phi_i)\min\!\left(\frac{\omega_n}{2\zeta}|\phi_i|,\ \sqrt{\alpha_i|\phi_i|},\ \omega_{max}\right),\qquad \boldsymbol\tau_c=2\zeta\omega_n I(\boldsymbol\omega_{ref}-\boldsymbol\omega)+\boldsymbol\omega\times(I\boldsymbol\omega+\mathbf h_{int})$$

$\alpha_i$ is the available angular acceleration. The square root is the fastest approach that can still stop with half of it. $\zeta$ = 0.7. The default bandwidth $\omega_n$ is the smallest of 0.3 times the lowest slosh frequency, 0.2 times the lowest bending frequency (the limit 03 asks for), 0.1 times the actuator's natural frequency and 2 rad/s.

**On–off jets** work inside a band of half-width $\theta_{db}$, the deadband. Per axis, let $s$ be the sign of $\phi$, $e=|\phi|-\theta_{db}$ the distance outside the band, $\omega$ the rate error including pulses already commanded but not yet felt, and $\alpha$ the jets' angular acceleration. The wanted return speed is

$$v_r=\min\!\left(\frac{\omega_n}{2\zeta}e',\ \sqrt{\alpha e'},\ \omega_{max}\right),\qquad e'=\max(0,\ e-0.1\,\theta_{db})$$

At each tick, take the first rule that applies:

1. Outside the band ($e>0$) with $s\omega>-v_r/2$, fire toward the band for $(s\omega+v_r)/\alpha$.
2. With $|\omega|>\max(\omega_{db},v_r)$, fire against the rate for $(|\omega|-\max(\omega_{db},v_r))/\alpha$.
3. Otherwise don't fire.

No firing is shorter than $t_{min}$.

| Parameter | Default | Basis |
|---|---|---|
| $\theta_{db}$ | 0.3°. The player can also set 1° or 5°. | The three settings of the lunar module [44] |
| $\omega_{db}$ | 0.3°/s, or the rate change of two minimum pulses if larger | The study's threshold for capturing a new attitude [3] |
| $\omega_{max}$ | 20°/s | GNC-M7 |
| $\omega_n$ with jets | 2 rad/s | Tuned |
| 0.1 and ½ in the rules | | Tuned, to stop double firing at the edge and chatter on the way in |

The jets then settle into a cycle of single minimum pulses. One pulse of total force $F$ at arm $L$ changes the rate by $\Delta\omega=FLt_{min}/I$. With no disturbance and an arrival rate $x\Delta\omega$, where $0<x<1$ is left over from how the hold began, the propellant rate is

$$\dot m=\frac{F t_{min}\,\Delta\omega\,x(1-x)}{\theta_{db}I_{pulse}g_0}$$

$I_{pulse}$ is the short-pulse specific impulse of PRP-M16. With a steady disturbance above $I\Delta\omega^2/4\theta_{db}$ the pulses all come from one side, and the rate is $\tau_d/(LI_{pulse}g_0)$ whatever the deadband.

Take 40,000 kg m², a pair of 445 N jets at 1.7 m, the lunar module's 14 ms pulses (document 02's default is 20 ms), a 0.5° deadband and 280 s, of which a 14 ms pulse delivers 195 s. The hold costs at most 8.5 kg per day with no disturbance (at $x$ = ½) and 13.3 kg per day against 0.5 N m. The first number falls with a wider deadband and the second doesn't. Just below the changeover at 0.32 N m the two sides fight each other: 0.3 N m costs 21 kg per day and 0.35 N m only 9.3.

### 3.7 GNC-M6 Stability margins

F2, Established. The panel answers "how close is this rocket to shaking apart?" from the same mode list that Live uses. The linear pitch-plane model, repeated for yaw, has states $\theta,\dot\theta$, bending $\eta,\dot\eta$ and slosh $z,\dot z$ per mode, and $\delta,\dot\delta$:

$$I\ddot\theta=M_\alpha\theta+\sum_s\left[(l_sk_s+m_sg_a)z_s+l_sc_s\dot z_s\right]+Tl_g\delta,\qquad a_y=\frac{\sum_s(k_sz_s+c_s\dot z_s)-T\delta}{M}$$

$$\ddot z_s+2\zeta_s\omega_s\dot z_s+\omega_s^2z_s=-(a_y+l_s\ddot\theta),\qquad \ddot\eta_b+2\zeta_b\omega_b\dot\eta_b+\omega_b^2\eta_b=-\frac{T\,\varphi_b(x_g)}{M_b}\delta$$

$M_\alpha$ is the aerodynamic moment slope (N m/rad, positive is unstable), summed from the normal-force slopes of the 24 body segments in 04's FORCE packet times their distances from the center of mass. $T$ is the gimbaled thrust, $l_g$ the distance from gimbal to center of mass, $g_a$ the axial acceleration, $M$ the mass. As in STR-M9, $I$ and $M$ leave out the slosh masses and the slosh is solved together with the vehicle. A slosh mode has mass $m_s$, position $l_s$ forward of the center of mass, frequency $\omega_s$, $k_s=m_s\omega_s^2$ and $c_s=2\zeta_s\omega_sm_s$. The term $m_sg_az_s$ is the moment of the shifted slosh weight. A bending mode has frequency $\omega_b$, damping $\zeta_b$ (0.004, 0.005 and 0.006 for the first three modes, from [STR-M8](03-structures-and-mass.md#str-m8-bending-and-axial-modes)), generalized mass $M_b$ (1 in 03's scaling) and mode shape $\varphi_b$, positive toward $+a_y$. The rate gyro at $x_{gy}$ sees $\dot\theta+\varphi_b'(x_{gy})\dot\eta_b$, and likewise for angle.

The loop is $L(j\omega)=e^{-j\omega T_d}F(j\omega)\,[K_pC_\theta+K_dC_{\dot\theta}]\,(j\omega E-A)^{-1}\mathbf b$, with these parts:

| Part | Value |
|---|---|
| Gains, from GNC-M5 | $K_p=\omega_n^2I/(Tl_g)$, $K_d=2\zeta\omega_nI/(Tl_g)$ |
| $T_d$ | 30 ms: two ticks of delay plus half a tick for each of two sample-and-holds |
| Filter $F$ | Second-order low-pass, damping 0.7, at 0.6 times the lowest bending frequency (Tuned; the player can change it) |

Evaluate $L$ at zero frequency, at 400 logarithmically spaced frequencies from 0.02 to 12 Hz, and at $\omega_k(1+p\,\zeta_k)$ for $p$ from −4 to 4 around each bending and slosh mode $k$. Without the extra points the grid reads the example's bending peak as 5.9 dB when it is 11.5. Refine each crossing with 40 bisections, then report four things:

- **Whether the loop is stable.** By Nyquist's criterion it is when the phase of $1+L$, followed from zero frequency upward, turns by $+180°$ for each unstable root of $A$. A rocket with positive $M_\alpha$ has one.
- **Room to raise the gain**: the smallest $-20\log_{10}|L|$ among points of 180° phase with $|L|<1$.
- **Room to cut the gain**: the smallest $20\log_{10}|L|$ among points of 180° phase with $|L|>1$, including zero frequency. An aerodynamically unstable rocket diverges if its autopilot is too weak.
- **Phase margin** at every frequency where $|L|=1$, showing the smallest.

Each is labeled with its frequency and the nearest mode. Green is at least 6 dB both ways and 30°, the traditional launch-vehicle requirement [9]. Yellow is at least half of that.

An invented medium launcher near its highest dynamic pressure, with 0.55 Hz slosh, a 2.6 Hz bending mode and a bandwidth of 1.64 rad/s (above the default), shows 7.4 dB of room to raise the gain (at 0.86 Hz), 17.9 dB to cut it, and 30° of phase at 0.38 Hz. The sampled simulation diverges at the same two gains.

### 3.8 GNC-M7 Hand-flying

F2 for the response, Tuned for the rating.

| Mode | Stick does | Released |
|---|---|---|
| Direct | Fires jets or moves gimbals and surfaces | Keeps rotating |
| Pulse | One minimum pulse per click | Keeps rotating |
| Rate command, attitude hold | Sets rate, up to 20°/s coarse or 4°/s fine, as on the lunar module [44], and a tenth of these with another vehicle docked | Holds the attitude reached |
| Local-vertical hold | As above, about axes that turn with the orbit | Holds relative to the ground |
| Translation | Sets acceleration, or velocity steps when docking | Keeps drifting, or holds position with an autopilot |
| Rate of descent | One click changes vertical speed by 0.3 m/s [4] | Holds vertical speed |

Stick deflection $s$ from −1 to 1 has a 10% dead zone and the shaping $\omega=\omega_{max}(s+s|s|)/2$. The game rates each hand-flown task. The rating starts from task error: 2 if the desired limits were met, 5 if only the adequate limits, 8 if neither, 10 if control was lost. It adds 1 if the stick was moving more than 40% of the time and takes off 1 if less than 10%. The thresholds are Tuned. The scale is Cooper and Harper's [5]: 1 to 3 satisfactory, 4 to 6 needs improvement, 7 to 9 major deficiencies.

**Crew.** Tremor, reaction time and the performance factor in the CREW packet apply only when a crew member acts alone, flying a task that the player has handed over or supervising an autopilot. Choosing a mode, typing a target or accepting a landing site then takes longer. Wrong entries follow from the error count of [FLR-M12](10-failures-and-reliability.md#flr-m12-sensors-software-and-people), not from a draw in flight. An autopilot doesn't fly worse because the crew is tired. None of this filters the player's own input, even when the player flies from a crew member's seat.

Docking uses the international standard's contact limits [6]: 0.05 to 0.10 m/s closing, 0.04 m/s sideways, 0.10 m offset, 4° of misalignment and 0.20°/s. Document 09 owns what happens outside them.

### 3.9 GNC-M8 Declared attitude modes

F1, Established. Coast replaces rotation with one of these. The momentum ledger is $\Delta\mathbf H=\int\boldsymbol\tau_d\,dt$ with the torques of GNC-M4 evaluated at the declared attitude, 32 points per orbit or per spin.

| Mode | Attitude | Cost |
|---|---|---|
| Inertial hold | Fixed $q$ | Secular gravity-gradient, solar and drag momentum, taken by wheels or jets |
| Spin | $q_0$ then angle $\omega t$ about $\hat{\mathbf H}$ | None. Allowed only about the axis of largest inertia, or while the cone from GNC-M2 is below 5°. |
| Local vertical | Turns with the orbit, with chosen offset angles | Offsets can be trimmed so that gravity-gradient and drag torque cancel over an orbit |
| Sun-pointing | One axis to the Sun, spin about it free or fixed | As inertial hold |
| Thrust-pointing | The thrust axis follows the direction stored in 01's low-thrust plan | As inertial hold. The gimbal trims thrust through the center of mass. |
| Tumbling | GNC-M1 and M2 with step $0.1/\lvert\boldsymbol\omega\rvert$ | None. No pointing, so no power tracking or high-gain link. |

An early Space Station design balances at 7.7° of pitch. Held level, drag would add 31,000 N m s per orbit, more than its gyros could hold.

Wheels fill until 80% of capacity. An unload event then fires jets, costing $\Delta H/(LI_{pulse}g_0)$, or runs magnetic torquers.

**Without wheels, every pulse is followed.** Between pulses the disturbance is held constant, so the time at which the angle crosses the band edge is the root of a quadratic. The pulse acts 32 ms later (half a tick to notice, two ticks of delay, half a pulse), with the size given by the rules of GNC-M5. If the disturbance pushes the vehicle out again before it is back inside the band, the next pulse comes at the moment its rate changes sign. The example needs up to 3,000 pulses per axis per day. Over 10 days its propellant agrees with the 100 Hz law to 0.01%, or 0.18% at the changeover disturbance. Campaign uses the mean rate over one orbit.

A tumbling body at 1°/s needs 16,000 steps per day and drifts 0.2° per day from the exact answer. In Campaign it keeps $\mathbf H$ and energy, and its phase on return is drawn from the repeatable generator, keyed by serial number and simulation hour.

### 3.10 GNC-M9 Ascent guidance

F2, Established.

**Open loop.** Rise vertically until clear of the tower, then tilt by a kick angle over 10 s, then fly with thrust along the air-relative velocity:

$$\dot v=\frac{T-D}{m}-g\sin\gamma,\qquad \dot\gamma=-\left(\frac gv-\frac vr\right)\cos\gamma$$

with speed $v$, flight-path angle $\gamma$, drag $D$ and radius $r$. The design tool finds the kick angle by 30 bisections on the flight-path angle at the end of the atmosphere, and stores the pitch as 64 points against time. It can bias the table with the launch-day wind forecast from 04.

**Closed loop.** Above 40 km, or below 1 kPa of dynamic pressure, powered explicit guidance (PEG) takes over. It is the method of the Shuttle [7] and the Space Launch System [8]. It steers with $\hat{\mathbf u}=\mathrm{unit}\left[\boldsymbol\lambda+\dot{\boldsymbol\lambda}(t-K)\right]$ and iterates on the velocity to be gained $\mathbf v_{go}$. Targets are cutoff radius $r_d$, speed $v_d$, flight-path angle $\gamma_d$ and orbit plane, given by $\mathbf i_y$, the unit vector opposite to the orbit normal. Downrange position is free.

For each phase with burn time $t_b$, exhaust speed $v_e$ and $\tau=v_em/T$, the integrals of thrust acceleration from the phase start are

$$L_0=-v_e\ln(1-t_b/\tau),\quad J_0=\tau L_0-v_et_b,\quad S_0=t_bL_0-J_0,\quad Q_0=\tau S_0-\tfrac12v_et_b^2,\quad P_0=\tau Q_0-\tfrac16v_et_b^3,\quad H_0=t_bJ_0-Q_0$$

A phase at constant acceleration $a$ has $L_0=at_b$, $J_0=S_0=\frac12at_b^2$, $H_0=\frac13at_b^3$, $Q_0=\frac16at_b^3$, $P_0=\frac1{12}at_b^4$. Add phases in this order, where $t_p$ is the time before this phase and totals on the right are from before it:

$$P\mathrel{+}=Ht_b+P_0+2t_pQ_0+t_p^2S_0,\quad Q\mathrel{+}=Jt_b+Q_0+t_pS_0,\quad S\mathrel{+}=Lt_b+S_0,\quad H\mathrel{+}=H_0+2t_pJ_0+t_p^2L_0,\quad J\mathrel{+}=J_0+t_pL_0,\quad L\mathrel{+}=L_0$$

One pass, with position $\mathbf r$ and velocity $\mathbf v$ from navigation:

1. Subtract the sensed velocity change since the last pass from $\mathbf v_{go}$. Set $L=|\mathbf v_{go}|$. The last phase's time follows from $L$ less the earlier phases. $t_{go}$ is the total.
2. $\boldsymbol\lambda=\mathbf v_{go}/L$. Scale the stored gravity displacement: $\mathbf r_{grav}\leftarrow\mathbf r_{grav}(t_{go}/t_{go,old})^2$. On the first pass use $\frac12\mathbf g\,t_{go}^2$.
3. $\mathbf r_{go}=\mathbf r_d-(\mathbf r+\mathbf vt_{go}+\mathbf r_{grav})+\mathbf r_{bias}$. Let $\mathbf i_z=\mathrm{unit}(\mathbf r_d\times\mathbf i_y)$ (downrange). Replace the $\mathbf i_z$ part of $\mathbf r_{go}$ by the value that makes $\boldsymbol\lambda\cdot\mathbf r_{go}=S$.
4. $K=J/L$, $\dot{\boldsymbol\lambda}=(\mathbf r_{go}-S\boldsymbol\lambda)/(Q-SK)$. If $|\dot{\boldsymbol\lambda}|K>1$, shrink it to 1 and remember that it was clipped.
5. $\phi=\arccos\left(\mathrm{unit}(\boldsymbol\lambda-\dot{\boldsymbol\lambda}K)\cdot\boldsymbol\lambda\right)$, $\dot\phi=-\phi/K$, $\mathbf n=\mathrm{unit}(\dot{\boldsymbol\lambda})$. Then
   $\mathbf v_{thr}=(L-\frac12L\phi^2-J\phi\dot\phi-\frac12H\dot\phi^2)\boldsymbol\lambda-(L\phi+J\dot\phi)\mathbf n$ and
   $\mathbf r_{thr}=(S-\frac12S\phi^2-Q\phi\dot\phi-\frac12P\dot\phi^2)\boldsymbol\lambda-(S\phi+Q\dot\phi)\mathbf n$.
   $\mathbf v_{bias}=\mathbf v_{go}-\mathbf v_{thr}$, $\mathbf r_{bias}=\mathbf r_{go}-\mathbf r_{thr}$, or zero if step 4 clipped.
6. Coast a virtual point from $\mathbf r_c=\mathbf r-\frac1{10}\mathbf r_{thr}-\frac1{30}\mathbf v_{thr}t_{go}$, $\mathbf v_c=\mathbf v+\frac65\mathbf r_{thr}/t_{go}-\frac1{10}\mathbf v_{thr}$ for $t_{go}$, with eight Runge–Kutta steps of the point-mass plus $J_2$ field, to $\mathbf r_e,\mathbf v_e$. Then $\mathbf v_{grav}=\mathbf v_e-\mathbf v_c$ and $\mathbf r_{grav}=\mathbf r_e-\mathbf r_c-\mathbf v_ct_{go}$.
7. $\mathbf r_p=\mathbf r+\mathbf vt_{go}+\mathbf r_{grav}+\mathbf r_{thr}$, with its $\mathbf i_y$ part removed. $\mathbf r_d=r_d\,\mathrm{unit}(\mathbf r_p)$, $\mathbf i_x=\mathrm{unit}(\mathbf r_d)$, $\mathbf v_d=v_d(\mathbf i_x\sin\gamma_d+\mathbf i_x\times\mathbf i_y\cos\gamma_d)$. $\mathbf v_{go}=\mathbf v_d-\mathbf v-\mathbf v_{grav}+\mathbf v_{bias}$.

Start with $\mathbf r_d$ rotated 0.18 rad ahead of the vehicle, $\mathbf v_{go}=\mathbf v_d-\mathbf v$ and $\mathbf r_{bias}=0$. Run 12 passes, or 20 if the start is more than 45° from the final direction, then one every 2 s. Stop updating at $t_{go}$ = 10 s, and cut off when the part of $\mathbf v_{go}$ left along the thrust reaches zero, timed inside the step. If $t_{go}$ still changes by more than 1% between passes after the first set, show "no solution" and hold the last attitude.

Add $\mathbf r_{bias}$ before solving for the downrange part, as step 3 does. Added afterward, an error from the first pass never dies out and the burn runs long. The clip in step 4 is our addition for the same reason, similar to the turn-rate limit in [8].

### 3.11 GNC-M10 Lunar landing guidance

F2, Established [4]. Work in a frame at the landing site that turns with the Moon, $x$ up and $z$ downrange. $\mathbf r,\mathbf v$ are relative to the site, and $T<0$ is the time from the target point. Position, velocity and acceleration targets are $\mathbf r_T,\mathbf v_T,\mathbf a_T$, and $j_{Tz}$ is a downrange jerk target. $T$ is the root of

$$j_{Tz}T^3+6a_{Tz}T^2+(18v_{Tz}+6v_z)T+24(r_{Tz}-r_z)=0$$

found by eight Newton steps from the last value plus the elapsed time (−580 s at ignition, −150 s at the start of approach). With $p=(T+2.2\ \mathrm s)/T$ to allow for transport delay, the commanded acceleration is

$$\mathbf a=(3p^2-2p)\frac{12(\mathbf r_T-\mathbf r)}{T^2}+(4p^2-3p)\frac{6\mathbf v_T}{T}+(2p^2-p)\frac{6\mathbf v}{T}+(6p^2-6p+1)\mathbf a_T$$

and thrust is $m(\mathbf a-\mathbf g)$ in both size and direction, which we derived from the quartic path. The check turns the thrust at up to 10°/s and changes it at up to 40 kN/s.

| Phase | Law | Ends |
|---|---|---|
| P63 braking | 26 s at 10% thrust, then full thrust until the commanded thrust falls below 57% of the rated 46,706 N, then throttled up to 65% | $T$ = −60 s |
| P64 approach | Same equations with approach targets, 11% to 65% thrust. The player can move the site with a landing point designator. | 46 m altitude, or by choice |
| P66 landing | $a_x=(\dot h_c-\dot h)/1.5\,\mathrm s+g$, $a_z=-v_z/5\,\mathrm s$ with tilt limited to 20°, once a second | Contact |

The descent engine can't run between 65% and 93% [4], so P63's full-thrust phase is effectively open loop. The planner makes up for that by solving for the ignition point, by bisection on range, so that throttle-down comes a chosen time before the approach. Two minutes is the Apollo value [19]. The planner also builds the braking target from the wanted handover state $(\mathbf r_1,\mathbf v_1,\mathbf a_1)$: extrapolate it 60 s ahead with constant jerk $(0,j_{Tz})$. For Apollo 11's lander this puts ignition 486 km up-range of the site.

| Reference target (ours unless cited) | $x$ (up) | $z$ (downrange) |
|---|---|---|
| Handover position [4], m | 2,200 | −7,500 |
| Handover velocity [4], m/s | −44 | 129 |
| Handover acceleration, from 57% thrust at 60° from vertical [4], m/s² | −0.094 | −2.65 |
| Approach target position and velocity [4] | 30 m, −1 m/s | −11 m, 0 |
| Approach target acceleration (fitted), m/s² | −0.02 | −0.25 |
| Downrange jerk, braking (Tuned) and approach (fitted), m/s³ | | −0.005 and 0 |

Full thrust is 92.7% of rated [4] and specific impulse is 303 s. In flight, Apollo 10's engine gave 93.7% and 304.0 s [41] and Apollo 16's 93.7% and 306.9 s [42], and Apollo 14's gave 301.1 s [43].

The approach values are fitted to Apollo 11's plan, which takes 100 s from high gate to 512 ft, arrives there at 55 ft/s forward and 16 ft/s down, and touches down 108 s later [20]. The model takes 99 s, arrives at 54 and 16 ft/s, and touches down 101 s later. At 512 ft it is 750 ft short of the site, where the plan has about 2,000 ft [19]. The braking jerk moves altitude at 4:18 by about 1,900 ft per 0.005 m/s³ but changes speed there and the time of high gate by less than 0.2%.

### 3.12 GNC-M11 Fuel-optimal powered descent

F2, Established. For boosters, Mars landers and any lander with a wide throttle range, the best burn is found by convex optimization, following Açıkmeşe and Ploen [10]. A lit engine has a lowest thrust, which makes the raw problem hard. Their change of variables removes the difficulty without changing the answer. With mass $m$, thrust $\mathbf T$ and slack $\Gamma$, use $\mathbf u=\mathbf T/m$, $\sigma=\Gamma/m$, $z=\ln m$:

$$\max z(t_f)\ \text{ with }\ \dot{\mathbf r}=\mathbf v,\quad \dot{\mathbf v}=\mathbf g+\mathbf u+\mathbf a_{aero},\quad \dot z=-\alpha\sigma,\quad |\mathbf u|\le\sigma,\quad \hat{\mathbf x}\cdot\mathbf u\ge\sigma\cos\theta_{max}$$

$$\rho_1e^{-z_0}\left[1-(z-z_0)+\tfrac12(z-z_0)^2\right]\le\sigma\le\rho_2e^{-z_0}\left[1-(z-z_0)\right],\qquad z_0(t)=\ln(m_0-\alpha\rho_2t)$$

$$z_0\le z\le\ln(m_0-\alpha\rho_1t),\qquad r_x\ge\tan\gamma_{gs}\,|\mathbf r_{horizontal}|$$

$\alpha=1/(I_{sp}g_0\cos\phi_c)$ for engines canted by $\phi_c$. $\rho_1,\rho_2$ are the lowest and highest net thrust along the vehicle axis, $\theta_{max}$ the tilt limit and $\gamma_{gs}$ the glide slope. $\mathbf a_{aero}$ is drag along the previous solution, held fixed during a solve. Ends are fixed: the current state, then the gate of the final phase below, upright.

Use 30 time intervals with $\mathbf u,\sigma$ linear in each. Solve with a primal–dual interior-point method written for this block-banded structure, exactly 20 iterations, no early exit. We write this solver ourselves, because it has to give the same bits on every computer. For that it has no time limit and never reads a clock, takes its functions from the shared deterministic math library, and keeps to the other [determinism rules](../tech/02-simulation-runtime.md#14-determinism-rules) of the runtime, such as no fused multiply-add. The iteration count and its cost are estimates until [GNC-V33](#8-validation) is run. The check script solves the same problem with a general linear-program solver. Pick $t_f$ by 12 golden-section solves at ignition, then keep the clock running and try only $t_f$ and $t_f$ + 2 s once a second. Scale $\rho_1,\rho_2$ by the measured ratio of delivered to commanded thrust. Accept a solution whose residuals are below 10⁻⁴ of scale. If none is accepted, fly the last one. After three failures in a row, or with less than 3 s to go, use the backup law.

**Final phase.** The plan above ends at a gate, not at the pad, because real boosters ease off near the ground. The gate is $h_f$ above the pad at speed $v_f$. From there thrust is $T/m=g+(v^2-v_t^2)/2h$ against the velocity, with height $h$ (not below 0.3 m) and touchdown speed $v_t$ = 1 m/s:

$$v_f=\sqrt{v_t^2+2h_fa_f},\qquad a_f=\max\left(1\ \mathrm{m/s^2},\ 1.3\left(\frac{\rho_1}{m_{land}}-g\right)\right)$$

$m_{land}$ is the planned landing mass, and 1.3 and 1 m/s² are Tuned. An engine whose lowest thrust exceeds the weight can't hover, so it has to arrive near zero speed at zero height and shut down at contact.

The gate height is a setting of the vehicle's landing program. The default is 60 m, fitted to the webcasts of three [booster recoveries](missions/booster-recovery.md), which show 6.6, 7.3 and 7.4 s from 50 m/s to touchdown. How long the model takes also depends on the thrust above the gate:

| Gate | Constant deceleration to the gate, as on that page | Backup law below | Full thrust to the gate, close to the plan above |
|---|---|---|---|
| 50 m | 0%, −6%, −6% | +6%, +2%, +2% | −5%, −9%, −10% |
| 60 m | +3%, −2%, −3% | +10%, +5%, +5% | −1%, −6%, −6% |
| 100 m | +14%, +10%, +9% | +21%, +16%, +16% | +12%, +7%, +7% |

The entries are errors against the three webcast times. No other height we tried has a smaller error over all nine, about 5% (root mean square). On the first of these flights the 60 m gate costs 0.3 t more propellant than no gate and 0.1 t less than 100 m. It tolerates ignition up to 2.4 s late, against 2.0 s without a gate and 2.6 s with 100 m.

**Backup law (F1).** A simpler landing program can use this as its only law. Which law a vehicle carries is part of its design and never depends on whether anyone is watching. Once a second, integrate a burn against the velocity at 85% of full thrust, with drag, in 0.25 s midpoint steps (at most 120), until the speed is $v_f$. The height there, less $h_f$, is the spare height. Dropping toward zero, it gives the ignition time by a straight line through the last two values. Ignition is a time-tagged command, early by the engine's own start time from [PRP-M7](02-propulsion.md#prp-m7-start-throttle-and-shutdown), because 10 ms of error matters. After ignition, two secant steps on the throttle twice a second keep the predicted height on $h_f$, and the final phase takes over at the gate. The P64 equations close the horizontal position.

Drag has to be in the prediction. An invented 28 t booster falling at 650 m/s from 15 km lights at 1.28 km with it and at 2.14 km without it, which costs 430 kg more propellant. With the engine 3% weak, the air 10% thin or ignition up to 1 s late, it still touches down at 1.2 to 1.6 m/s. Most drag vanishes when an engine fires into the wind, so the prediction uses the table in [AER-M11](04-aerodynamics-atmospheres-entry.md#aer-m11-engine-plumes-and-the-vehicles-own-flow).

In the published Mars example with canted engines, the ideal landing takes 387.3 kg, or 398.8 kg with a 4° glide slope (387.9 and 399.5 kg in the paper, unconfirmed). Flown closed loop with a new plan every second, engines 3% weak, 10 m² of drag area and a 50 m gate, it takes 422 kg. The best flight time is a flat optimum: fuel changes by only 0.5% over 8 s.

**Dispersions at contact.** A flown landing, including one flown as a delegated job, gets its contact state from its own guidance and navigation, so nothing is drawn. For sizing legs and for certified landing tables use these spreads, 1 σ (Tuned): vertical speed 0.2 m/s about 0.9 m/s for P66 and about 1.2 m/s for boosters, sideways 0.2 m/s, tilt 1°, rate 0.5°/s, and 2 m of position on top of the navigation error.

### 3.13 GNC-M12 Entry guidance

F2, Established in form [11]. A capsule or lifting body at fixed trim controls range with the size of its bank angle and heading with its sign. Speed $V$, flight-path angle $\gamma$ and heading $\psi$ are relative to the turning atmosphere. $\psi$ and the cross-range position $y$ are measured from the great-circle plane through the entry point and the target. The onboard prediction leaves out the Coriolis force, and feedback removes the error. Energy per mass is $e=V^2/2-\mu/r$. Bank size runs linearly in $e$ from an unknown $\sigma_0$ now to $\sigma_f$ = 45° at the handover energy. Guidance starts when drag exceeds 0.5 m/s². Once a second:

1. Filter the ratio $k$ of sensed to modeled drag, $k\leftarrow k+0.1(k_{meas}-k)$, and scale the onboard density by it.
2. Integrate from the current estimate to the handover speed with a 5 s Runge–Kutta step, at most 80 steps: $\dot r=V\sin\gamma$, $\dot V=-D-g\sin\gamma$, $\dot\gamma=\frac{L\cos\sigma}{V}-\left(\frac gV-\frac Vr\right)\cos\gamma$, $\dot s=\frac{V\cos\gamma}{r}$. $D$ and $L$ are drag and lift per mass.
3. Do two Newton steps on $\sigma_0$ to bring the predicted range $s$ to the target. The slope comes from a second run at $\sigma_0$ + 0.02 rad. Limit a step to 0.3 rad and $\sigma_0$ to 5° to 95°.
4. With $s_{go}$ the range to go, predict the cross-range as $y+s_{go}\sin\psi$. Reverse the bank when it exceeds $1\ \mathrm{km}+13.6\ \mathrm{km}\,(V/V_0)^2$ on the side the vehicle is banked toward, where $V_0$ is entry speed.
5. If the predicted load exceeds the limit from 03 or 07, use the smallest bank until it doesn't.

Below 900 m/s, freeze $\sigma_0$. The bank rate limit is 20°/s. With perfect navigation, errors of 20% in density, 0.2° in entry angle and 10% in lift leave a Mars Science Laboratory class capsule within 1.2 km of its parachute point. A fixed bank profile misses by up to 19 km.

**Limit: direct entries only.** The law covers any entry in which the vehicle stays in air dense enough to steer, meaning that after the first dip drag stays above 0.5 m/s². Apollo 11's return from the Moon, 1,497 nautical miles from entry to splashdown, was of that kind. In a skip the vehicle leaves the atmosphere and enters again, and [document 04](04-aerodynamics-atmospheres-entry.md) finds on the Artemis I skip that one degree of constant bank then moves the landing by 1,370 km, and one second of delay in the first bank command by 1,690 km. The law hasn't been tested there. Until it passes [GNC-V32](#8-validation), the entry planner refuses a target that needs a skip. It shows the landing zone that a direct entry can reach, and the return dates that bring the wanted site inside it.

### 3.14 GNC-M13 Rendezvous and proximity operations

F2, Established. Truth is the difference of two orbits from 01. Guidance uses the linear Clohessy–Wiltshire solution about a circular orbit of rate $n$, with $x$ up, $y$ forward, $z$ cross-track, $c=\cos nt$ and $s=\sin nt$:

$$\begin{aligned}x&=(4-3c)x_0+\tfrac sn\dot x_0+\tfrac2n(1-c)\dot y_0\\ y&=6(s-nt)x_0+y_0-\tfrac2n(1-c)\dot x_0+\tfrac1n(4s-3nt)\dot y_0\\ z&=cz_0+\tfrac sn\dot z_0\end{aligned}$$

A transfer to a chosen point in time $t$ solves the $2\times2$ in-plane system for $\dot x_0,\dot y_0$. Times within 2% of a whole orbit are refused, since the system is singular there. The solution is off by 0.5 m after a quarter orbit at 1 km offset and 53 m at 10 km, so it is used inside 10 km. Beyond that, 01's two-point solver plans the transfer.

Closing at a constant speed along the velocity vector costs $2nd$ over a distance $d$, 0.45 m/s for 200 m in low Earth orbit, on top of starting and stopping. Coming up the radius at speed $v$ costs $3n^2d^2/2v$ against the radial pull and another $2nd$ along the track. That is 0.77 plus 0.45, or 1.22 m/s, for 200 m at 0.1 m/s. The vehicle drifts away if thrust stops, which is why this side is safer. The default speed limit is range divided by 1,000 s, not below 0.05 m/s (Tuned).

**Station-keeping (F1, Tuned timing).** Document 01 supplies the reference orbit and the box. On a closed orbit, act when 01 predicts that the vehicle will leave its box within a week. Correct a semi-major axis offset $\Delta a$ (m) with $-n\Delta a/2$ along the velocity, and a plane offset $\Delta i$ (rad) with $v\Delta i$ at the node. Holding a geostationary orbit against the 0.77 to 0.95° of drift per year in document 01 costs 41 to 51 m/s per year. On a halo orbit, plan one burn per period:

$$\Delta\mathbf v=-\left(\Phi_{rv}^T\Phi_{rv}+w^2E\right)^{-1}\Phi_{rv}^T\left(\Phi_{rr}\,\delta\mathbf r+\Phi_{rv}\,\delta\mathbf v\right)$$

where $\delta\mathbf r,\delta\mathbf v$ is the estimated offset from the reference orbit, $\Phi$ is 01's sensitivity of the state one period later to the state now, $\Phi_{rr}$ and $\Phi_{rv}$ are its blocks that give position, and $w$ is 1% of the largest element of $\Phi_{rv}$. Both rules use the estimate, so poor navigation costs propellant.

### 3.15 GNC-M14 Navigation error

F1, Established. The game carries a navigation filter's covariance $P$ and one actual error $\mathbf e$ = truth minus estimate, driven by the same equations. A real filter on raw signals would cost far more and look the same. The estimate shown to crew and scripts is truth minus $\mathbf e$, with $\sqrt{P}$ as its uncertainty. The 15 states, in inertial axes, are attitude $\boldsymbol\psi$, velocity, position, gyro bias $\mathbf b_g$ and accelerometer bias $\mathbf b_a$:

$$\dot{\boldsymbol\psi}=-R\mathbf b_g+\mathbf w_g,\qquad \delta\dot{\mathbf v}=-\mathbf f\times\boldsymbol\psi+G\,\delta\mathbf r+R\mathbf b_a+\mathbf w_a,\qquad \delta\dot{\mathbf r}=\delta\mathbf v$$

$\mathbf f$ is sensed acceleration, $G$ the gravity gradient from ENV, and $\mathbf w_g,\mathbf w_a$ white noise with densities $N_g$ (rad/√s) and $N_a$ (m/s per √s). With $F$ the matrix of these equations, $\Phi=E+F\Delta t+\frac12F^2\Delta t^2+\frac16F^3\Delta t^3$ and $Q$ is a three-point Simpson integral of $\Phi W\Phi^T$, where $W$ holds $N_g^2$ and $N_a^2$ on its diagonal. While coasting the accelerometers aren't integrated, so $\mathbf f$, $\mathbf b_a$ and $\mathbf w_a$ drop out of the velocity equation. Each step:

$$P\leftarrow\Phi P\Phi^T+Q,\qquad \mathbf e\leftarrow\Phi\mathbf e+Q^{1/2}\boldsymbol\xi$$

Then for each scalar measurement with row $\mathbf h$, noise $\sigma_m$ and fault error $b$:

$$\nu=\mathbf h\cdot\mathbf e+\sigma_m\xi+b,\qquad s=\mathbf h^TP\mathbf h+\sigma_m^2,\qquad \mathbf k=P\mathbf h/s,\qquad P\leftarrow P-\mathbf k(P\mathbf h)^T,\qquad \mathbf e\leftarrow\mathbf e-\mathbf k\nu$$

$b$ is the faulty reading less the healthy one, worked out from the scale, bias, drift and delay of [FLR-M12](10-failures-and-reliability.md#flr-m12-sensors-software-and-people). It is zero for a healthy sensor, whose own small bias is inside $\sigma_m$. Reject the measurement if $\nu^2>25s$. $\xi$ are unit normal draws. $Q^{1/2}$ is a Cholesky factor. After each step, average $P$ with its transpose. The filter doesn't know about $b$, so a failing sensor can pull the estimate away while the displayed uncertainty stays small. The average of $\mathbf e^TP^{-1}\mathbf e$ over many runs must be 15, the number of states.

**Steps and keys.** These rules make the error the same at any warp factor:

- $\Delta t$ is 1 s in powered flight, entry, landing and proximity operations. Otherwise steps end on a fixed grid in simulation time: 60 s where the orbital rate $\sqrt{\mu/r^3}$ is above 2 × 10⁻⁵ rad/s, and 1 h elsewhere. A burn that starts or ends between grid points adds one shorter step on each side.
- $R$ in $\Phi$ is the average over the step, taken at eight points of the declared mode, so a gyro bias across the spin axis averages out.
- A sensor that reads $N$ times in one step counts as one measurement at the end of the step, with noise $\sigma_m/\sqrt{\min(N,10)}$. The 10 is Tuned and stands for errors that repeat from one reading to the next.
- Every draw is keyed by vehicle serial number, sensor serial number, state or measurement number, and the start time of the step.

| Inertial unit | Gyro bias | Gyro noise | Accelerometer bias | Accelerometer noise | Attitude error at release (Tuned) | Drift after 600 s of 5 m/s² from a perfect start, no fixes |
|---|---|---|---|---|---|---|
| Two free gyros and one accelerometer, as in the V-2 and Mercury-Redstone | 10°/h [53] | 0.5°/√h | 5,000 µg | 500 µg/√Hz | 0.5° | 12.5 km, 1.7° |
| Stabilized platform of the mid-1950s | 1°/h | 0.1°/√h | 500 µg | 50 µg/√Hz | 0.03° | 1.3 km, 0.17° |
| Tactical, LN-200 class [32] | 1°/h | 0.07°/√h | 300 µg | 35 µg/√Hz (unconfirmed) | 0.02° | 1.0 km, 0.17° |
| Navigation, HG9900 class [52] | 0.003°/h | 0.002°/√h | 25 µg | 8 µg/√Hz (Tuned) | 0.01° | 45 m, 0.001° |

The two oldest rows are Tuned except for the 10°/h, which F. K. Mueller gives for early aircraft gyros. He says only that missile gyros of about 1959 drifted at a fraction of it. With the first row, half of all V-2 shots to 200 km land within 3.3 km because of the instruments alone, where 5 km was reported for all causes together [53]. A faulty unit can do much worse: a stiff accelerometer pivot gave Mercury-Redstone 1A 80 m/s too much speed [54]. At release, position is known to 10 m and velocity to 0.01 m/s (Tuned).

### 3.16 GNC-M15 Sensors and tracking

The filter accepts these measurements. The defaults are replaced by the values of the part that is fitted. Those with no source are Tuned. Raised dust blinds optical and laser sensors when its optical depth along the line of sight, from [SRF-M7](09-surface-contact-and-landing.md#srf-m7-plume-effects-on-the-ground), is above 1. Radar sees through it. In a geomagnetic storm, multiply satellite navigation noise by $1+(K_p/4)^2$ (Tuned), with $K_p$ from 08.

| Sensor | Row $\mathbf h$ picks out | Default noise, 1 σ | Works when |
|---|---|---|---|
| Star tracker, 1 Hz | Attitude, 3 axes | 5″ across the view, 30″ about it | Turning slower than 2°/s, no Sun or lit body within 25°, fewer than 1,000 protons above 30 MeV per cm² per second (F34) |
| Sun or horizon sensor, 1 Hz | Attitude, 2 axes | 0.1° | Sunlit, or within 5 radii of the body |
| Satellite navigation, 1 Hz | Position and velocity | 1.5 m and 0.05 m/s up to 3,000 km altitude, then growing with distance squared from Earth's center | Earth, with a clear antenna. At lunar distance this gives about 2.5 km, once per 10 minutes. |
| Air-data probe, 10 Hz | Dynamic pressure; airspeed, once air density is known; angle of attack | 1% of dynamic pressure, at least 20 Pa, and 0.25° | In air, below 60 km. Higher up, dynamic pressure is worked out from the accelerometers, the mass and the drag coefficient. |
| Radar altimeter, 1 Hz | Height along the vertical | 1% of height, at least 0.1 m | Below 12 km, tilt under 45° |
| Landing radar, 1 Hz | Velocity, 3 axes | 0.5% of speed, at least 0.05 m/s | Below 7 km. Apollo 11's plan took its first altitude update at 11.9 km and velocity at 6.9 km [20]. |
| Docking lidar, 10 Hz | Relative position and angles | 0.5% of range, at least 5 mm, 0.1° | Within 5 km of a cooperative target |
| Optical navigation, one per 10 min | Two angles to a body's center or a landmark | 0.1 pixel, 10 µrad for a 100 µrad pixel | Target lit and more than 3 pixels wide |
| Tracking radar of about 1950, SCR-584, 1 Hz | Range and two angles from the station | 23 m and 2.9 mrad [46] | Within 46 km [46], or 740 km with a transponder on the vehicle, as for the first Redstones [55] |
| Tracking radar of about 1960, AN/FPS-16, 1 Hz | The same | 4.6 m and 0.1 mrad [45] | Within 366 km [45], or 1,500 km with a transponder (Tuned) |
| Minitrack, from 1957, one per pass | Two angles from the station | 0.1 mrad [47] | The vehicle sends at least 10 mW at 108 MHz, crosses a beam 10° wide east to west and 100° north to south [56], and is within 2,400 km [48] |
| Ground range, one per pass | Position along the line of sight | 1 m. Thermal noise alone is 0.2 to 0.3 m [13]. | Two-way link |
| Ground Doppler, one per minute | Velocity along the line of sight | 0.1 mm/s at X band [26] | Two-way link |
| Delta-DOR, one per booking | Two angles in the plane of the sky | 1.9 nrad [12] | Two stations see the vehicle |
| X-ray pulsars, one per 5,000 s | Position along the line to one pulsar | 10 km, or 33 µs of arrival time [14] | Detector powered and pointed |

An angle measurement from distance $\rho$ has the row of the plane-of-sky unit vector divided by $\rho$. At 1,000 km an AN/FPS-16 therefore fixes a vehicle to about 5 m along the line of sight and 100 m across it, and an SCR-584 to 23 m and 2.9 km. A tracking pass from a rotating Earth station is one batch at its end: range, plus two angles from the daily Doppler signature. A station at distance $r_s$ = 5,200 km from the spin axis moves at $\omega_Er_s\cos\delta$ along the line of sight to declination $\delta$. Eight hours of 0.1 mm/s Doppler points fix the angle to about 18 nrad before systematic errors, so the model never lets a single pass do better than 50 nrad (Tuned).

Deep-space error therefore grows with distance. Delta-DOR's 1.9 nrad [12] is 284 m at 1 au and 34 km at 120 au. Pulsars give about 10 km anywhere, so they win beyond roughly 35 au. SEXTANT held its error under 10 km on the Space Station [14].

A target has its own map error, shared by every vehicle. The estimate in the BELIEF packet gives its size, which depends on what has surveyed the site ([WLD-M7](14-world-knowledge.md#wld-m7-maps-soil-and-ore)).

### 3.17 GNC-M16 Link budget

F1, Established. Received power in dBm:

$$P_r=P_t+G_t+G_r-20\log_{10}\frac{4\pi\rho f}{c}-L_{point}-L_{atm}-L_{plasma}-L_{Sun}-L_{misc}$$

$P_t$ is transmitter power after circuit losses, $\rho$ distance (m), $f$ frequency (Hz). An antenna of diameter $D$ and efficiency $\eta$ (default 0.6) has gain $10\log_{10}[\eta(\pi Df/c)^2]$ and beamwidth $\theta_3=70c/(fD)$ degrees. Pointing error $\epsilon$, from the attitude and ephemeris errors, costs the spacecraft's antenna $L_{point}=12(\epsilon/\theta_3)^2$ dB, capped at 40 dB. $L_{misc}$ = 0.3 dB covers polarization and the ground station's pointing [15]. $L_{atm}$ is 0.05 dB at S and X band [27] and 0.27 dB at Ka band, a value not exceeded 90% of the time at Goldstone [27], divided by the sine of elevation. $L_{plasma}$ comes from [AER-M18](04-aerodynamics-atmospheres-entry.md#aer-m18-plasma-and-radio-blackout).

**Solar flares** block low frequencies on the sunlit side of Earth. A signal that crosses the lower ionosphere there is lost when its frequency is below $10\log_{10}F+65$ MHz, with $F$ the flare's X-ray flux in W/m² from [08](08-space-weather-and-radiation.md). That is 15 to 35 MHz for strong flares, so it cuts short-wave radio and leaves S band alone.

**Passing near the Sun**, a signal flickers. ENV gives the scintillation index $m$ for the path and frequency ([SWX-M4](08-space-weather-and-radiation.md#swx-m4-solar-wind-and-its-magnetic-field)), and the loss is $L_{Sun}=7.1m+5.8m^2$ dB. That is how far below its mean the signal falls for 5% of the time (Tuned) if its power follows a gamma distribution. With the Sun at average activity, X band loses 3 dB at 2° from the Sun and 12.5 dB at 1°. S band loses 12.9 dB, the most this rule gives, out to about 3°. Ka band loses 1.2 dB at 1°.

Noise density is $N_0=10\log_{10}(kT_{sys})+30$ dBm/Hz. The data rate is the largest step $R$ on the radio's ladder of rates for which

$$P_r-N_0-10\log_{10}R-L_{sys}\ \ge\ (E_b/N_0)_{req}+M$$

$L_{sys}=1.54-10\log_{10}(1-\kappa)$ dB covers receiver loss and the share $\kappa$ of the power that stays in the carrier, 2 dB in all for the default $\kappa$ = 0.1. $R$ also stays below the allocated bandwidth times the code rate. $M$ is the margin held in reserve: 2 dB by default, and 0 for telemetry at 40 bit/s or less (Tuned). It only sets the rate that the radio picks. The link itself drops at $M$ = 0 on the lowest step.

The ladder is a design input and can't change after launch. Pioneer 10's doubles from 16 to 2,048 bit/s [39]. Voyager's runs from 10 to 2,560 bit/s for cruise and from 7,200 to 115,200 for pictures [15]. A new radio starts with Pioneer's.

**Carrier lock.** A receiver must also hold the carrier, or there is no data, Doppler or range at any rate:

$$P_r+10\log_{10}\kappa-N_0-10\log_{10}B_L\ \ge\ 10\ \mathrm{dB}$$

$B_L$ is the width of the receiver's tracking loop, one-sided. A receiver can use the narrowest one that its table row allows, and any wider one. Most reports give the two-sided width, which is twice as large. Source [57] doesn't say which it gives. We take its numbers as two-sided, because [58] writes the same loops that way.

| Receiver | In service from | $B_L$, Hz | Evidence |
|---|---|---|---|
| Ground, 0.96 GHz | 1958 | 10 | 20 Hz, two-sided [57] |
| Ground, S band | 1964 | 6 | 12 Hz, two-sided [57] [58] |
| Ground, S band, narrow | 1967 | 1.5 | 3 Hz, two-sided, at the 64 m antenna and by 1969 at seven stations of 26 m [57] [58]. The plans for Pioneer 10 still counted on 12 Hz [28]. |
| Ground, Block IV | 1973, at Goldstone [50] | 0.5 | Its settings began at 1 and 3 Hz, two-sided [59]. The first was seldom used, because the receiver's own oscillator is too noisy for it [60]. So 0.5 Hz is up to 5 dB kinder than everyday practice. |
| Ground, digital | May 1995 [50] | 0.2 | [40] |
| Vehicle | Any year | 10 | 18 Hz two-sided in a deep-space radio of 1991 [61]. It held on down to −158 dBm, so the rule keeps a reserve. |

**A steady carrier.** A loop can be that narrow only if the carrier holds still. A crystal oscillator on the vehicle wanders. For Pioneer 10's, at S band in 1987, the best loop was 0.8 to 1.0 Hz [60]. So a carrier made on board uses at least 0.8 Hz at S band. By the same report's model that is 1.9 Hz at X band (both Tuned). Two things remove this limit:

- **A two-way link.** The vehicle locks to a station's signal and sends it back at a fixed ratio. The station must have been sending one round trip before, for as long as the link is to last. The vehicle's receiver must hold that signal by the same rule. A station that only holds the link sends a bare carrier, so $\kappa$ = 1. While it sends commands, $\kappa$ is the share that they leave in the carrier. Close to the Sun nothing gets through to the vehicle, within 2° at S and X band and 1° at Ka band ([GNC-M17](#318-gnc-m17-visibility-and-light-time)). There the link is one-way.
- **An ultra-stable oscillator on board,** in the game from 1977 (Tuned). Voyager was launched with one that year (from memory).

In April 2001 Pioneer 10 was silent until a signal from Earth reached it, which told its team that its own oscillator had failed. So its last telemetry, a year later, must have come over a two-way link [28].

The solar wind disturbs a two-way carrier too. The best loop was 0.3 Hz at 24° from the Sun and 0.6 to 0.8 Hz at 12° [60]. The model leaves that out. So near the Sun it is too kind to a link at the end of its reach.

The 10 dB is the Deep Space Network's own design value [27]. The default $\kappa$ is fitted to Pioneer 10, whose published −178 dBm of 2002 [38] is 10 dB below the total power in this model. The same carrier measured in 1987 fits the same tenth if the station had the 14.5 K of one that only listens, and 13% if it had 20 K (GNC-V16f). The link budget for the Jupiter flyby has 19% [28]. With a 3 dB coding threshold, lock is what limits a link below 6 bit/s with the 0.2 Hz loop, 16 bit/s with 0.5 Hz, 25 bit/s with 0.8 Hz and 190 bit/s with 6 Hz. $\kappa$ is also a design input: a radio meant for 2 bit/s does best with a quarter of its power in the carrier.

| Coding | $(E_b/N_0)_{req}$, dB |
|---|---|
| None | 9.6, for one wrong bit in 100,000 (exact for phase-shift keying) |
| Long convolutional code with sequential decoding, Pioneer 10 class | 3 (Tuned). At least 2.65 with a perfect carrier reference, and several dB more at 16 bit/s with a loop of 3 to 24 Hz [49]. |
| Voyager telemetry at 160 bit/s | 2.34 [15] |
| Modern turbo code at rate 1/6 | 0.0. The standard's guide gives −0.1, and 1.1 at rate 1/2, for one wrong bit in a million [62]. |
| Physical limit | −1.59 |

| Ground antenna | In service from | S band (2.3 GHz): gain, dBi; noise, K | X band (8.4 GHz): gain, dBi; noise, K |
|---|---|---|---|
| Minitrack array | 1957 | 16 at 108 MHz [48]; 1,500 (Tuned) | None |
| 26 m, at 0.96 GHz | 1958 | 46 (scaled); 1,500, from the end of 1961 150 and from the middle of 1962 60 [57] | None |
| 26 m | 1964 [57] | 53.7; 55 [57]. The best-equipped station had 16 in 1972 [25]. | None |
| 64 m | 1966 | 61.4; 25 in 1971 [30], 20 in 1987 [24] | 72.1; 22 [24] |
| 70 m | 1988 | 63.3; 20 [24] [26] | 74.2; 20 [24] [26] |
| 34 m, high efficiency | 1984 | 56.0; 38 [26] [27] | 68.3; 20 [26] [27] |
| 11.3 m, near-Earth network | 1997, when the Svalbard station opened [63] | 45.1; 200 [51] | 57.5; 117 [51] |

Service dates are those of the first antenna, at Goldstone, from [50] unless marked. Noise is for a station pointing high in a clear sky, except for the 11.3 m antenna, whose values are for 5° (S band) and 10° of elevation (X band). A large antenna that only listens has less noise at S band, 14.5 K from about 1984 and 12.9 K at best later [28]. The table leaves out that gain of 1.4 to 1.9 dB.

**Sending.** The 26 m stations sent with 50 W and then 200 W in 1961, and with 10 kW from 1962. The 64 m antenna had 20 kW from 1967, and 400 kW was planned for the years after 1970 [57]. The noise of a vehicle's receiver is 1,500 K in the 1960s [57] and 900 K from Pioneer 10 on (Tuned). We chose the 900 K because 10 dB over it in a 10 Hz loop are the −149 dBm that Pioneer 10's receiver needed [28]. That receiver could hold a bare carrier from a 64 m antenna with 20 kW out to about 390 au, and one with a tenth of its power in the carrier to 123 au. A 26 m antenna with 10 kW holds it to 113 au at most.

**Laser links** (F1, Tuned). The peak rate is $R=8.3\ \mathrm{Mbit/s}\,(390\ \mathrm{Gm}/\rho)^2$, up to 267 Mbit/s, for the terminal flown on Psyche into a 5 m telescope [16]. It scales with transmitter power and with both aperture areas. The same law gives 24.7 Mbit/s at 226 Gm, where 25 was flown [17]. The sustained rate was 6.25 Mbit/s at 390 Gm, so plan on 75% of peak. Cloud over the station, from 04's cloud field, blocks the link. Pointing error above 5 µrad breaks it (Tuned).

**What the model gives.** Pioneer 10 radiated 70 dBm toward Earth, and its last telemetry came from 80 au on 27 April 2002 [28]. At 16 bit/s into a 70 m antenna the model leaves 0.2 dB there and runs out at 82 au. With 2 dB held back it would lose the probe at 65 au, so slow links hold back nothing. However low its data rate, over a two-way link the same radio loses a 0.2 Hz loop's lock beyond 130 au into a 70 m antenna, 104 au into a 64 m one at 20 K and 48 au into a 26 m one. On its own oscillator it is lost beyond 65, 52 and 24 au. Voyager 2's radio at the heliopause crossing, 121.6 au out, has 5.9 dB in hand at 160 bit/s into a 70 m antenna and exactly 0.0 into a 34 m one.

### 3.18 GNC-M17 Visibility and light time

F1, Established. A link needs all of these: the station's elevation is at least 10°, no body's sphere (plus 50 km of atmosphere) cuts the line of sight, each antenna can point there in the current attitude, and the Sun is not in the way. The last test uses the angle at Earth between Sun and spacecraft when the spacecraft is beyond the Sun:

| Band | Commands stop within | Telemetry |
|---|---|---|
| S and X | 2° | Goes on, less $L_{Sun}$ |
| Ka | 1° | Goes on, less $L_{Sun}$ |
| Laser, any direction | 3° | None within 3°, since the receiver can't look near the Sun |

The 2° for commands is JPL's figure from 2013 [33], and it gives the right number of days without commands in 2013, 2017 and 2019. The other values are Tuned. Radio telemetry has no such limit, because Odyssey kept transmitting in 2013 with Mars 0.4° from the Sun [33].

The three Deep Space Network sites are Goldstone, Canberra and Madrid, about 120° of longitude apart. A 400 km orbit passes over a station for at most 6.2 minutes. In a 100 km lunar orbit a vehicle is out of Earth's sight for up to 46 minutes of every 118. Relays are ordinary vehicles with two links. The path rate is the lowest on the chain, and a relay with storage can hold data between links.

**Stored data.** Each vehicle keeps four queues, sent in this order: events and alarms, housekeeping and navigation, the channels the player marked, and science. Samples join a queue at the end of a 1 s frame. A channel's delay is the wait in its queue plus light time. When a vehicle is lost, the current frame and everything still queued are lost with it unless the recorder is recovered. Everything already sent still arrives. The LINK packet reports each channel's delay to document 15. An alert about an uncrewed vehicle comes when the signal reaches the console that commands it.

Light time solves $t_r-t_e=|\mathbf r_{rx}(t_r)-\mathbf r_{tx}(t_e)|/c$ by five fixed-point passes, or 12 above 0.01 $c$. Above that speed [12](12-advanced-propulsion-and-deep-space.md) supplies the clock rate, and the frequency shift follows from it.

| From Earth to | One way |
|---|---|
| Moon | 1.28 s |
| Mars, nearest and farthest | 3.1 and 22 min |
| Jupiter, nearest and farthest | 35 and 52 min |
| Neptune, 30 au | 4.2 h |
| Heliopause crossing, 121.6 au | 16.9 h |

| Round trip between vehicle and console | What works (Tuned) |
|---|---|
| Under 0.3 s | Direct hand-flying |
| 0.3 to about 3 s | Move and wait. Drive a rover slowly, or supervise an autopilot landing on the Moon. |
| About 3 s to 2 min | Approve or abort at planned hold points |
| Longer | Scripts and time-tagged commands only |

The delay is always the one between the vehicle and the console in use, which may be a crew's console in a ship or base nearby. Remote control of any kind needs a working link. The game doesn't forbid hand-flying across a delay. It delays the picture and the stick.

### 3.19 GNC-M18 Commands and player scripts

A script runs on an onboard computer, loaded over the link at the uplink rate, or at a ground station.

| | Onboard script | Ground script or remote pilot |
|---|---|---|
| Reads | Navigation estimate with its uncertainty, sensor values, tank gauges, power, diagnosed health, clock, link state | The same, as received: one light time old and limited by data rate |
| Commands | Attitude or rate, throttle, translation, gimbal mode, valves, switches, staging, autopilot targets, antenna pointing | The same, arriving one light time later |
| When no link | Keeps running | Keeps sending, unheard |

Waits, limits and gates are checked on the 10 ms grid, so an engine limit written in a script acts within 10 ms. A control held from an expression is updated at 10 Hz. That is enough for guidance but not for an unstable rocket's inner loop, which stays with GNC-M5. Each script may use 2,000 units per 10 ms step, where a unit is one simple instruction. A script that needs more resumes in the next step, and the vehicle carries on with the last command. A time-tagged command runs at its exact time to 1 µs. A waiting script doesn't hold the vehicle in Live, because the condition becomes an event. How a script executes beyond these rules belongs to the technical document on Procedures, the game's name for player scripts.

Every value a script reads carries a unit, a valid range and the time it was measured. The simulation adds nothing to what then goes wrong:

| Case | What happens |
|---|---|
| Old value | The script gets it with its age, flagged if older than the limit set for that input (2 s by default, Tuned). Checking the flag is up to the script. |
| Division by zero, not a number, a number outside the declared range, or a missing channel | The run ends, on every computer running the same version, and the player is alerted. The script's abort block runs if it has one. Otherwise the vehicle keeps the last commands, so a burning engine keeps burning, until the crew, the ground or different backup software takes over. |
| Two machines that meet at an interface declare different units. Inside a script this can't happen, because units are checked as it is typed. | The number crosses unchanged and is wrong by the real factor, such as 4.448. The interface list shows both units to a player who looks. |

Scripts can't read truth, another vehicle's state without a link or tracking, or a hidden fault. While the campaign rule "navigation errors" is off, the estimate equals truth and the uncertainty is zero. While the rule "hardware surprises" is off, jets, wheels and gyros of one type are all alike and have no hidden flaws. Either rule can change at any time and applies from that moment.

## 4. Behavior under time warp

| Regime | Rotation and control | Navigation | Communication |
|---|---|---|---|
| Live, Fast | All models at the rates in [section 3.1](#31-conventions) | Filter at 1 Hz, slow states on the 60 s grid | Budget at 1 Hz |
| Coast | Declared modes, GNC-M8 | 60 s grid near a body, hourly in cruise | Contact windows and rate changes found as events. Data moved is rate times time. |
| Campaign | Momentum ledger per orbit | Hourly grid in cruise and on orbits longer than 6 hours. On averaged orbits, the steady-state $P$ of the tracking plan. | Average data per day per link |

Delegated flight jobs run every model here as Live does. A flight advanced from a certified table runs none of them, and its jet and wheel use comes from the table. If the player opens it, its full job is run ([foundations, section 4.4](00-foundations.md#44-delegated-flights)). Taking over an uncrewed flight needs a working link and is limited by the round trip, as in [section 3.18](#318-gnc-m17-visibility-and-light-time).

**Entering Coast** is allowed when the rate is within 0.01°/s of the declared mode's, all thruster commands are finished, and slosh and bending have settled or been captured by 03's rule. The residual $\mathbf H-\mathbf H_{mode}$ goes into the wheels if they have room. Without wheels it becomes the starting state of the deadband cycle.

**Leaving Coast.** $q$ comes from the mode, wheel momentum from the ledger, and $\mathbf H=R(I\boldsymbol\omega_{mode}+\mathbf h_{int})$ plus the deadband residual.

**Same error at any speed.** The slow error states move on the same grid with the same keyed draws in Live, Fast and Coast, and in Campaign wherever the orbit itself is integrated. Live adds sensor noise to displayed readings but never feeds it back while coasting. A satellite on an averaged orbit is the exception. Its position along the orbit is redefined when it returns to Coast (foundations, section 4.3), and its error is then drawn from the steady-state $P$, keyed by serial number and simulation day.

**Events raised:** wheel momentum at 80%, attitude propellant at reserve, cone angle at 5° for a spinner, link lost or gained, conjunction start and end, time-tagged command, script condition met, position uncertainty above the corridor for the next maneuver.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Gravity gradient, Sun direction, magnetic field, activity indices, flare X-ray flux, proton intensity above 30 MeV, scintillation index, air data, dust optical depth, blackout loss | |
| MASS | Everything | |
| FORCE | All sources, for torque; normal-force slope by segment, for the stability panel | Thruster on-times (02 returns the force) |
| LOAD | Limits on body rate and on dynamic pressure times angle of attack | |
| GROUND | Terrain height for radar and laser sensors, contact state, optical depth of raised dust along a line of sight | |
| CREW | Performance factor for manual tasks and supervision | |
| POWER | Bus state | Wheels, gyros, radios, computers |
| HEAT | | Actuator, transmitter and dissipation heat |
| HEALTH | True copy: jet, wheel, sensor, antenna and computer faults. Diagnosed copy: what autopilots and scripts are told. | Use counters for [section 7](#7-limits-handed-to-the-failure-model) |
| BELIEF | Engine thrust and specific impulse assumed by guidance, map error of a site | |
| COMMAND | Pilot, script, ground | Autopilot and guidance commands |
| **NAV** | | Estimated position, velocity and attitude, their covariance, time of the last fix, status of each sensor |
| **LINK** | | Per link: data rate (zero when down), margin, light time, next contact window, data waiting in each queue |

## 6. Computing cost

| Model | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| M1, M2 rotation | 7 | 500 per substep | 10 ms |
| M3 actuators | 1 per wheel, 4 per gyro cluster, 2 per jet (gimbals are in 02) | 400 for 16 jets, 200 for a gyro cluster | 10 ms |
| M4 disturbances | 0 | 150 | 1 s (10 ms in aerodynamic flight, by 04) |
| M5 autopilot | 6 | 150 | 10 ms |
| M6 margins | 0 | 1,400,000 per update | 1 s, only while its panel is open |
| M8 declared modes | 10 | 5,000 per orbit, 20 per pulse | one orbit |
| M9 PEG | 16 | 3,000 per pass | 2 s |
| M10 lunar landing | 8 | 300 | 2 s |
| M11 convex landing | 330 (last plan) | 4 million per solve, about 50 million before ignition (estimates) | 1 s, spread over 50 ticks |
| M11 backup law | 3 | 20,000 per solve | 1 s, then 0.5 s when lit |
| M12 entry | 5 | 100,000 per cycle | 1 s |
| M14, M15 navigation | 135 | 20,000 plus 700 per measurement | 1 s |
| M16, M17 link | 10 per link | 300 per link | 1 s |
| M18 scripts | The script's own variables | Up to 2,000 units per script | 10 ms |

A vehicle in Live costs about 0.15 million operations per second for rotation and control, 0.03 for navigation, 1.4 for the stability panel if it is open and an estimated 8 while it runs convex landing guidance. Spread over 50 ticks, one convex solve adds 80,000 operations to a 10 ms step. A vehicle in Coast carries about 160 values and costs under 1,000 operations per simulated minute plus its thruster pulses. Its navigation drops to six states (position and velocity) with fixed attitude error.

Everything here uses fixed iteration counts. The functions needed from the shared math library are sine, cosine, arccosine, two-argument arctangent, exponential and logarithm.

## 7. Limits handed to the failure model

| Quantity | Limit | What 10 does with it |
|---|---|---|
| `pulses` per jet | Rated cycle count from 02 | Valve leak or stuck-closed risk |
| `gimbal_travel` (rad, summed) | Rated travel | Actuator wear |
| `gimbal_saturation_time` at $\delta_{max}$ | 0.5 s in atmosphere | Loss-of-control warning |
| `wheel_revolutions` | Rated life | Bearing friction, then seizure |
| `cmg_bearing_load` = $h_0\dot\delta$ (N m) | Rated torque | Spin-bearing failure, as on the Station's CMG 1 (unconfirmed detail) |
| `momentum_fraction` | 1.0 | Loss of attitude control event |
| `body_rate` | Limit from 03 at the outermost part, 07 for crew | Structural or crew load |
| `gain_rise_margin`, `gain_cut_margin`, `phase_margin` | 0 dB, 0 dB, 0° | Divergence, in either direction. Loads go to 03 through the real motion. |
| `nav_sigma_position` against corridor width | 1.0 | Mission-rule abort offer, not a failure |
| `link_silence` | 14 days, or player's value | Command-loss safe mode |
| `docking_contact_state` | Limits in [section 3.8](#38-gnc-m7-hand-flying) | Passed to 09 |

## 8. Validation

The script is [checks/check_05_gnc.py](checks/check_05_gnc.py). It also reproduces the worked examples in section 3 and holds the inputs of the vehicles we invented for them. It makes 49 comparisons in about 30 seconds: 35 pass, 5 miss and 9 are fits, meaning that an input or a limit was chosen after seeing the answer.

### Checked and fitted

| Case | What | Computed | Reference and tolerance | Result |
|---|---|---|---|---|
| GNC-V1 | Tumbling body, 600 s at 10 ms | Worst rate error 1.7 × 10⁻⁸. Energy drift 4 × 10⁻¹². | Jacobi elliptic functions. 10⁻⁶ and 10⁻⁹. | Pass, pass |
| GNC-V2 | Jet damping over a 100 s burn | 0.0390155 rad/s | Closed form, 0.0001% | Pass |
| GNC-V3a | Cone angle after 300 s with energy loss | 46.8323° | Closed form, 0.01% | Pass |
| GNC-V3b | Explorer 3, cone from 10° to 60° | 3.2 days | About 7 days [1], 50% | **Miss**, 55% |
| GNC-V4 | Gravity-gradient swing period | 3,401.0 s | 3,400.8 s, small-angle formula, 0.1% | Pass |
| GNC-V5a | Coast pulse map, no disturbance | 8.525 kg/day | 8.525 kg/day, formula, 0.5% | Pass |
| GNC-V5b | The same against 0.5 N m | 13.265 kg/day | 13.265 kg/day, formula, 0.5% | Pass |
| GNC-V5c | 100 Hz jet law over 10 days, no disturbance | 8.5169 kg/day | 8.5167 kg/day, Coast pulse map, 0.1% | Pass |
| GNC-V5d | The same against 0.5 N m | 13.265 kg/day | 13.265 kg/day, Coast pulse map, 0.1% | Pass |
| GNC-V5e | Worst difference over eight disturbances from 0.02 to 3 N m | 0.18% | 0.1% | **Miss** |
| GNC-V6a | Gain rise that makes the sampled loop diverge | 7.376 dB | 7.373 dB, the panel's margin, 0.3 dB | Pass |
| GNC-V6b | Gain cut that makes it diverge | 17.89 dB | 17.89 dB, the panel's margin, 0.3 dB | Pass |
| GNC-V6c | Panel's stable or unstable verdict at 40 gains | 0 wrong | 0 wrong | Pass |
| GNC-V7a | PEG thrust integrals, three phases | Worst error 1.7 × 10⁻¹⁰ | Numerical quadrature, 10⁻⁶ | Pass |
| GNC-V7b | Apollo 11 S-IVB first burn | 146.7 s | 147.13 s [22], 2% | Pass, 0.3% |
| GNC-V7c | Its miss at cutoff | 0.04 m, 0.002 m/s | Own limits, 10 m and 0.1 m/s | Pass, pass |
| GNC-V8a | Lunar module ascent, burn time | 435.05 s | 435 s [19], 2% | Pass, 0.01% |
| GNC-V8b | Its velocity change | 1,849.6 m/s | 1,845.9 m/s [19], 1% | Pass, 0.2% |
| GNC-V8c | Its mass at insertion | 2,660 kg | 2,689 kg [22], 2% | Pass, 1.1% |
| GNC-V9a | Apollo 11 descent plan, time of throttle recovery | 396 s | 384 s [20], 2% | **Miss**, 3.1% |
| GNC-V9b | Speed then | 422.5 m/s | 443.8 m/s [20], 1% | **Miss**, 4.8% |
| GNC-V9c | Speed at 4:18 | 945.2 m/s | 934.2 m/s [20], 1% | **Miss**, 1.2% |
| GNC-V9d | Time of high gate | 514 s | 506 s [20], 2% | Pass, 1.6% |
| GNC-V9e | Time of low gate, 512 ft | 613.1 s | 606 s [20], 2% | Fit, 1.2% |
| GNC-V9f | Worst altitude at five plan marks | 16% high | Plan [20], 5% | Fit, outside |
| GNC-V9g | Time of touchdown | 714.2 s | 714 s [20], 2% | Fit, 0.03% |
| GNC-V9h | Velocity change to touchdown | 2,059.5 m/s | 2,080.9 m/s [20], 1% | Fit, outside, 1.03% |
| GNC-V10a | Mars landing, best flight time | 77.2 s | 78.4 s [23], 5% | Pass, 1.6% |
| GNC-V10b | Closed loop, engines 3% weak | 4 mm, 1.1 m/s | Own limits, 1 m and 1.5 m/s | Pass, pass |
| GNC-V11 | Entry guidance, worst of seven cases | 1.13 km | Own limit, 2 km | Pass |
| GNC-V12 | Linear relative motion, 1 km, quarter orbit | 0.54 m | Two exact orbits, own limit 1 m | Pass |
| GNC-V13 | Honesty of the navigation error, 3,000 runs | 14.95 | 15, statistical ideal, 2% | Pass |
| GNC-V14 | Pulsar navigation after one day, 3 σ | 22.5 km | Under 30 km [14] | Fit |
| GNC-V15a | Days with Mars within 2° of the Sun, 2017 | 10.7 | 10 days without commands [29], 2 days | Pass |
| GNC-V15b | The same, 2019 | 10.1 | 10 [18], 2 days | Pass |
| GNC-V15c | The same, 2013 | 17.4 | 17 [33], 2 days | Pass |
| GNC-V16a | Voyager 2 link table re-added, margin at 160 bit/s | 13.5 dB | 13.3 dB [15], 0.5 dB | Fit |
| GNC-V16b | Pioneer 10's last telemetry, margin | 0.2 dB | At least 0 [28] | Pass |
| GNC-V16c | Voyager at Jupiter, 115.2 kbit/s to a 64 m antenna, margin | 3.9 dB | At least 0 [34] | Pass |
| GNC-V16d | New Horizons rate at 50 au, 2 dB reserve | 930 bit/s | Above 700 bit/s [35] | Pass |
| GNC-V16e | Pioneer 10's carrier then, above the lock floor | 4.2 dB | At least 0. "Only a few dB" [38]. | Fit |
| GNC-V16f | Pioneer 10's carrier over the noise density into a 64 m antenna, April and May 1987 | 10.9 dB-Hz | 12.2 dB-Hz, the mean of 15 readings from 9.8 to 13.5 [60], 2 dB | Fit, −1.2 dB |
| GNC-V17 | Laser link at 226 million km | 24.7 Mbit/s | 25 Mbit/s [17], 5% | Pass, 1.1% |
| GNC-V18 | Station pitch angle with no net torque | 7.71° | 7.5° [21], 5% | Pass, 2.8% |
| GNC-V19a | Backup landing law, worst of five cases | 1.6 m/s | Own limit, 2 m/s | Pass |
| GNC-V19b | Time from 50 m/s to touchdown on SAOCOM 1A, CRS-11 and CRS-12, backup law, 60 m gate | 7.2, 7.7 and 7.8 s | 6.6, 7.3 and 7.4 s on webcasts, 10% | Fit, worst +9.5% |

### Targets for the real implementation

| Case | What | Reference and tolerance | Venue |
|---|---|---|---|
| GNC-V20 | Explorer 1 with flexible antennas | 60° cone within one orbit [1], from a first cone of 0.1 to 5° | Component test |
| GNC-V21 | Apollo 11 landing as flown, with the crew's long hover | Mass at landing 16,153 lb [22], within 2% of the 18,184 lb of propellant [loaded](missions/apollo-11.md) | Headless mission |
| GNC-V22 | Station attitude held for one day on gyros alone | Momentum stays under 19,040 N m s [2] | Headless mission |
| GNC-V23 | Mars Science Laboratory entry from its real state and winds | Miss at parachute opening 2.4 km [36], within a factor of 2 | Headless mission |
| GNC-V24 | [Booster recovery](missions/booster-recovery.md) flown with GNC-M11's convex plan, 60 m gate | From 50 m/s to touchdown 6.6 s on SAOCOM 1A, 7.3 s on CRS-11 and 7.4 s on CRS-12, each within 10%. A fit, because the gate was chosen on these flights. | Headless mission |
| GNC-V25 | Automated docking, 1,000 runs with navigation errors | 99% inside the contact limits of the docking standard [6] | Headless mission |
| GNC-V26 | Attitude propellant over 10 days on three coupled axes with a disturbance that varies around the orbit, Coast against Live | 0.1% | Component test |
| GNC-V27 | Navigation error over 10 days at any mix of Live, Fast, Coast and, in cruise, Campaign | Identical to the last bit | Component test |
| GNC-V28 | PEG and GNC-M11 on every supported processor | Identical to the last bit | Component test |
| GNC-V29 | Voyager 1 at 160 bit/s from beyond 120 au, as it still flies (unconfirmed) | Link holds to a 70 m antenna | Component test |
| GNC-V30 | Halo orbit and geostationary station-keeping for a year | Stays in the box. Geostationary cost 41 to 51 m/s. | Headless mission |
| GNC-V31 | Stability margins against full flight with slosh, bending and wind | Same first unstable mode, both gain margins within 1 dB | Component test |
| GNC-V32 | Artemis I style skip entry with ±20% density | Miss at parachute opening under 5 km, own limit | Headless mission |
| GNC-V33 | GNC-M11's own solver at 20 fixed iterations | Fuel within 0.1% of the linear-program solution, residuals below 10⁻⁴, under 5 million operations | Component test |

### What the misses mean

**Explorer 3 took twice as long as the model says (V3b).** The dissipation was fitted to the first doubling of its cone. Later the cone grew more slowly than a constant quality factor predicts. The starting angle is also only known to be under 10°: from 5° the model gives 4.3 days. A better law needs measurements for each structure, which we didn't find.

**Live and Coast differ by 0.18% at the changeover disturbance (V5e).** At 0.32 N m the vehicle turns back just at the far edge of its band, and whether the far jet fires depends on fractions of a tick. The other seven disturbances agree to 0.01%. A real disturbance doesn't stay at that value.

**The lunar module is too high, too fast and too late in braking (V9a to V9c).** By 4:18 the simulated velocity change is 1.8% below the plan, so the plan assumed a little more thrust than our 92.7% of rated. Reference [19] quotes 92.5 to 95.5%. With the thrust and specific impulse measured on Apollo 10, the speed at 4:18 comes within 0.2% of the plan but the throttle still recovers 2.1% late, at 392 s, and 4.8% too slow. We keep 92.7%, because a change made after seeing the misses would only turn them into fits. Altitude is 6.1% high at 2:56, 4.4% at 4:18, 1.5% at 6:24 and 16% at 8:26, when the plan has reached high gate and the model has not. From high gate on, the times (V9e and V9g) are fitted and prove nothing. The velocity change (V9h) lies just outside its tolerance, because the model comes down from 512 ft faster than the plan. The [Apollo 11 reconstruction](missions/apollo-11.md) counts touchdown at the footpads, not at the 12 ft where the landing probes touch.

### How strong the evidence is

- **Mathematics:** V1 to V6 (without V3b and V5e), V7a and V12 show that the equations are solved correctly. V13 uses one model for both the filter and the truth, so it shows only that the two agree.
- **Limits we set ourselves:** V7c, V10b, V11 and V19a show that the methods work, not that they match history.
- **Flight and published data:** V7b, V8, V9d, V15 and V17 are the strongest. In V8 a change of 1 s in specific impulse moves the burn by 0.4 s and the final mass by 5 kg. We use 310 s. Apollo 9's ascent engine averaged 309.7 s [37].
- **One-sided:** V16b to V16d show that links known to have worked also close here. They can't show that the model is too generous, and V16b rests on a 3 dB coding threshold that is only 0.35 dB above the least possible. The published −178 dBm [38] is 10 dB below this model. No code could carry 16 bit/s at that level, so we read it as the carrier alone. V16f compares a measured level and finds the model 1.2 dB too weak at 20 K, and 0.2 dB too strong at the 14.5 K of a station that only listens. The report doesn't say which it was. Nothing in it is fitted to that level, but its limit was set after the first run, so we count it as a fit. V16c assumes the 18 W transmitter setting and a 64 m antenna, and V16d a 12 W transmitter (unconfirmed).

## 9. Uncertain or speculative

Nothing here is speculative physics. These parts are uncertain:

- **Quality factors** for energy dissipation (GNC-M2) span a factor of 2,700 between vehicles, and only the two Explorers rest on flight data.
- **Handling ratings** (GNC-M7) turn task error into a score by thresholds of our own. A real rating is a pilot's opinion.
- **The convex solver's** iteration count and cost (GNC-M11) are estimates.
- **Carrier lock** (GNC-M16) rests on the signals of one probe, Pioneer 10, in 1987 and 2002. How much steadier an ultra-stable oscillator makes a carrier is our guess.
- **Instruments of the 1950s** (GNC-M14) are Tuned. We found no measured drift for a missile platform of that time.
- **Laser links** (GNC-M16) are scaled from one flown terminal, read out to 390 million km.
- **Pulsar navigation** has been shown only in low Earth orbit. Its deep-space accuracy is an extrapolation.
- **Halo station-keeping** (GNC-M13) is a standard method that the check script doesn't run.
- **Values marked (unconfirmed)** couldn't be read in a source. The main one is the LN-200's accelerometer noise.

## 10. Questions for other teams

No questions are open.

## 11. Sources

"Search result" means that the page itself wasn't opened.

1. P. W. Likins, [Effects of Energy Dissipation on the Free Body Motions of Spacecraft](https://ntrs.nasa.gov/api/citations/19660020833/downloads/19660020833.pdf), JPL TR 32-860, 1966.
2. C. Gurrisi and others, [Space Station Control Moment Gyroscope Lessons Learned](https://ntrs.nasa.gov/archive/nasa/casi.ntrs.nasa.gov/20100021932.pdf), 40th Aerospace Mechanisms Symposium, 2010.
3. E. Mueller, K. Bilimoria and C. Frost, [Improved Lunar Lander Handling Qualities through Control Response Type and Display Enhancements](https://ntrs.nasa.gov/api/citations/20100039179/downloads/20100039179.pdf), NASA Ames. Simulated in 2009. The page gives no year of publication.
4. A. R. Klumpp, [Apollo Lunar-Descent Guidance](https://www.nasa.gov/wp-content/uploads/static/history/alsj/ApolloDescentGuidnce.pdf), MIT report R-695, 1971 (number and year from memory).
5. G. E. Cooper and R. P. Harper, [The Use of Pilot Rating in the Evaluation of Aircraft Handling Qualities](https://ntrs.nasa.gov/citations/19690013177), NASA TN D-5153, 1969. Search result.
6. [International Docking System Standard, Interface Definition Document, Revision F](https://ntrs.nasa.gov/api/citations/20220011643/downloads/IDSS%20IDD%20Rev%20F%20Final_07262022.pdf), 2022.
7. R. L. McHenry and others, [Space Shuttle Ascent Guidance, Navigation, and Control](https://ntrs.nasa.gov/citations/19790048206), 1979. Search result, and cited by [8].
8. NASA, [Powered Explicit Guidance Modifications and Enhancements for Space Launch System Block-1 and Block-1B Vehicles](https://ntrs.nasa.gov/api/citations/20180002035/downloads/20180002035.pdf), 2018.
9. J. Ottander, R. Hall and J. Powers, [Practical Methodology for the Inclusion of Nonlinear Slosh Damping in the Stability Analysis of Liquid-Propelled Space Vehicles](https://ntrs.nasa.gov/api/citations/20180001141/downloads/20180001141.pdf), NASA. The page gives no year. Its NTRS number dates from 2018.
10. B. Açıkmeşe and S. R. Ploen, [Convex Programming Approach to Powered Descent Guidance for Mars Landing](https://bvbvf1.bib-bvb.de/vufind/PrimoRecord/cdi_aiaa_journals_1_27553_pdf_fulltext), Journal of Guidance, Control, and Dynamics, 2007. Search result.
11. NASA, [Post-Flight EDL Entry Guidance Performance of the 2011 Mars Science Laboratory Mission](https://ntrs.nasa.gov/citations/20120015817), 2012. Search result.
12. JPL, [DSN Telecommunications Link Design Handbook, Module 210 Rev. E, Delta-DOR](https://deepspace.jpl.nasa.gov/dsndocs/810-005/210/210E.pdf), 2024.
13. JPL, [DSN Telecommunications Link Design Handbook, Module 214 Rev. C, Pseudo-Noise and Regenerative Ranging](https://deepspace.jpl.nasa.gov/dsndocs/810-005/214/214C.pdf), 2023.
14. J. W. Mitchell and others, [SEXTANT X-ray Pulsar Navigation Demonstration: Initial On-Orbit Results](https://ntrs.nasa.gov/api/citations/20180001252/downloads/20180001252.pdf), 2018.
15. JPL, Voyager Telecommunications, DESCANSO Design and Performance Summary Series, Article 4, read in [this copy](https://csclub.uwaterloo.ca/~pbarfuss/Descanso4--Voyager.pdf), 2002 (year from memory).
16. JPL, [NASA's Laser Comms Demo Makes Deep Space Record, Completes First Phase](https://www.jpl.nasa.gov/news/nasas-laser-comms-demo-makes-deep-space-record-completes-first-phase/), 2024.
17. JPL, [NASA's Optical Comms Demo Transmits Data Over 140 Million Miles](https://jpl.nasa.gov/news/nasas-optical-comms-demo-transmits-data-over-140-million-miles), 2024.
18. JPL, [What's Mars Solar Conjunction, and Why Does It Matter?](https://www.jpl.nasa.gov/news/whats-mars-solar-conjunction-and-why-does-it-matter/), 2019.
19. F. V. Bennett, [Apollo Lunar Descent and Ascent Trajectories](https://ntrs.nasa.gov/api/citations/19700024568/downloads/19700024568.pdf), NASA TM X-58040, 1970.
20. F. V. Bennett, [Apollo Experience Report: Mission Planning for Lunar Module Descent and Ascent](https://www.nasa.gov/wp-content/uploads/static/history/alsj/nasa-tnd-6846pt.1.pdf), NASA TN D-6846, 1972.
21. B. Wie and others, [A New Momentum Management Controller for the Space Station](https://ntrs.nasa.gov/api/citations/19900020109/downloads/19900020109.pdf), 1988.
22. R. W. Orloff, Apollo by the Numbers, NASA SP-4029: [propellant use](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-23b_Launch_Vehicle_Propellant_Use.htm), [key facts](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-12_Launch_Vehicle-Spacecraft_Key_Facts.htm), [mission weights](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_18-37_Selected_Mission_Weights.htm) and [ascent phase](https://www.nasa.gov/wp-content/uploads/static/history/SP-4029/Apollo_11d_Ascent_Phase.htm).
23. University of Waterloo, ECE 602 project, [replication of the example in [10]](https://ece.uwaterloo.ca/~ece602/Projects/2016/Project9/main.html), 2016.
24. JPL, [calibration report on the 64 m and 70 m antennas](https://ntrs.nasa.gov/api/citations/19900003484/downloads/19900003484.pdf), 15 August 1989. Gains and noise for S and X band.
25. JPL Technical Memorandum 33-806, [S-band calibration of the 26 m station at Goldstone](https://ntrs.nasa.gov/api/citations/19780012447/downloads/19780012447.pdf), 1977.
26. Washington University, [Mars Exploration Rover Radio Science Subsystem](https://an.rsl.wustl.edu/help/Content/About%20the%20mission/MER/Instruments/MER%20RSS.htm). Station gains, noise and Doppler accuracy.
27. JPL, [DSN Telecommunications Link Design Handbook, 810-005 Rev. E](https://pds-smallbodies.astro.umd.edu/holdings/ro-c-rsi-1_2_3-prl-0230-v1.0/document/dsn_doc/dsn_design_hb.asc), archived copy.
28. S. G. Turyshev and V. T. Toth, [The Pioneer Anomaly](https://arxiv.org/pdf/1001.3686), 2010. Sections 2.2, 3.1 and 3.2 and table 3.2 for the radio and the stations.
29. JPL, [For Moratorium on Sending Commands to Mars, Blame the Sun](https://www.jpl.nasa.gov/news/for-moratorium-on-sending-commands-to-mars-blame-the-sun), 2017.
30. JPL, [Deep Space Network progress report](https://ntrs.nasa.gov/api/citations/19710013725/downloads/19710013725.pdf), 1971. Cold-sky noise of the Goldstone 64 m antenna.
31. Wikipedia, [Explorer 3](https://en.wikipedia.org/wiki/Explorer_3). A secondary source.
32. NovAtel, [IMU-LN200 sensor specifications](https://docs.novatel.com/OEM7/Content/Technical_Specs_IMU/IMU_LN200_Sensor_Specifications.htm).
33. JPL, [Sun in the Way Will Affect Mars Missions in April](https://www.jpl.nasa.gov/news/sun-in-the-way-will-affect-mars-missions-in-april/), 2013.
34. JPL, [Voyager telecommunications chapter](https://voyager.gsfc.nasa.gov/Library/DeepCommo_Chapter3--141029.pdf). Transmitter power, antenna gain and bit rates by planet.
35. G. H. Fountain and others, [The New Horizons Spacecraft](https://www.arxiv.org/pdf/0709.4288), 2007.
36. NASA, [Mars Science Laboratory entry guidance results](https://ntrs.nasa.gov/api/citations/20130009144/downloads/20130009144.pdf), 2013.
37. NASA, [Apollo 9 ascent propulsion system final flight evaluation](https://ntrs.nasa.gov/api/citations/19700025214/downloads/19700025214.pdf), 1969.
38. J. D. Anderson and others, [Study of the Anomalous Acceleration of Pioneer 10 and 11](https://arxiv.org/pdf/gr-qc/0104064), 2001.
39. [Pioneer 10/11 Telemetry Explanatory Almanac](https://arxiv.org/pdf/2606.23755), 2026. Telemetry rates.
40. JPL, [DSN Telecommunications Link Design Handbook, Module 206 Rev. B](https://csclub.uwaterloo.ca/~pbarfuss/206B.pdf). Range of carrier tracking loops, 0.2 to 200 Hz.
41. TRW, [Apollo 10 LM-4 descent propulsion system final flight evaluation](https://www.nasa.gov/wp-content/uploads/static/history/afj/ap10fj/pdf/19690026326_a10-lm4-dps-final-flight-eval-trw-19690808.pdf), 1969. Thrust 9,841 lbf.
42. NASA, [Apollo 16 descent propulsion system final flight evaluation](https://ntrs.nasa.gov/api/citations/19740024177/downloads/19740024177.pdf). Thrust 9,839 lbf.
43. NASA, [Apollo 14 descent propulsion system performance](https://www.nasa.gov/wp-content/uploads/static/history/alsj/a14/a14DPSPerformance.pdf).
44. MIT Charles Stark Draper Laboratory, [Guidance System Operations Plan for Manned LM Missions, Section 3, Digital Autopilot](https://www.ibiblio.org/apollo/Documents/j2-80-R-567-SEC3-REV8_text.pdf), R-567 Revision 8, 1972. Stick rates, deadbands and minimum pulse.
45. US Army, [TM 11-487C-1, page on the AN/FPS-16](https://radar.tpub.com/TM-11-487C-1/TM-11-487C-10105.htm). Accuracy at 20 dB of signal over noise, and range.
46. US Navy, [US Radar: Operational Characteristics, section 6](https://ibiblio.org/hyperwar/USN/ref/Radar/Radar-6.html). Average errors and reliable range of the SCR-584.
47. P. E. Schmid, [NASA Minitrack Interferometer Refraction Corrections](https://ntrs.nasa.gov/api/citations/19710009090/downloads/19710009090.pdf), NASA TN D-5966, 1971. System resolution of 0.1 mrad.
48. Naval Research Laboratory, [Project Vanguard Report No. 23, Minitrack Report No. 3, Receiver System](https://apps.dtic.mil/sti/pdfs/AD0419878.pdf), NRL Report 5055, 1957. Antenna gain, satellite power and range.
49. J. A. Heller, [Performance of Pioneer-Type Sequential Decoding Communications Systems With Noisy Oscillators](https://ntrs.nasa.gov/api/citations/19690007159/downloads/19690007159.pdf), JPL Space Programs Summary 37-53, volume III, 1968.
50. D. J. Mudgway, [Uplink-Downlink: A History of the Deep Space Network](https://www.nasa.gov/wp-content/uploads/2023/04/sp-4227.pdf), NASA SP-4227, 2001 (year from memory).
51. NASA, [Near Earth Network Users' Guide, Revision 4](https://explorers.larc.nasa.gov/2021APMIDEX/pdf_files/453-UG-002905.pdf), 2019. The SG1 antenna. Noise follows from its gain and its ratio of gain to noise.
52. Honeywell, [HG9900 inertial measurement unit data sheet](https://manuals.plus/m/84d9d360fa2c7f8553b9beff81fbb3fed5695229cab3a9e5ef4d109d8cac6bd3), copy on a manuals site. The values are upper limits.
53. F. K. Mueller, [A History of Inertial Guidance](https://apps.dtic.mil/sti/pdfs/AD0419538.pdf), Army Ballistic Missile Agency, about 1960.
54. NASA, [The Mercury-Redstone Project](https://ntrs.nasa.gov/api/citations/19670028606/downloads/19670028606.pdf), TM X-53107, 1964 (year from memory).
55. Wikipedia, [SCR-584 radar](https://en.wikipedia.org/wiki/SCR-584_radar). A secondary source.
56. NASA, [Vanguard: A History, chapter 9](https://www.nasa.gov/wp-content/uploads/static/history/sputnik/chapter9.html). Beam and stations of Minitrack.
57. N. Renzetti (editor), JPL, [A History of the Deep Space Network From Inception to January 1, 1969](https://ntrs.nasa.gov/api/citations/19710025828/downloads/19710025828.pdf), Technical Report 32-1533, volume I, 1971. Figures V-3 and V-4: antennas, noise, loops and transmitters by year. The text on Ranger gives 200 K for the first amplifiers, where the figure has 150.
58. JPL, [Tracking and Data System support for the Pioneer project, Pioneer VII extended mission](https://ntrs.nasa.gov/api/citations/19710016338/downloads/19710016338.pdf), 15 April 1971. The loops of 12, 5 and 3 Hz tried in 1967, and a link budget for the 12 Hz one.
59. C. J. Ruggier, JPL, [The Effects of Sinusoidal Interference on the Second-Order Carrier Tracking Loop in the Block IV Receiver](https://ntrs.nasa.gov/api/citations/19900010133/downloads/19900010133.pdf), TDA Progress Report 42-99, 1989. Table 1.
60. V. Vilnrotter, W. Hurd, D. Brown, JPL, [Optimized Tracking of RF Carriers With Phase Noise, Including Pioneer 10 Results](https://ntrs.nasa.gov/api/citations/19880003312/downloads/19880003312.pdf), TDA Progress Report 42-91, 1987. Table 1.
61. N. Mysoor, J. Perret, A. Kermode, JPL, [Design Concepts and Performance of NASA X-Band Transponder for Deep-Space Spacecraft Applications](https://ntrs.nasa.gov/api/citations/19910009015/downloads/19910009015.pdf), TDA Progress Report 42-104, 1991.
62. CCSDS, [TM Synchronization and Channel Coding, Summary of Concept and Rationale](https://public.ccsds.org/Pubs/130x1g3e1.pdf), 130.1-G-3, 2020. Section 7.4.
63. Wikipedia, [Svalbard Satellite Station](https://en.wikipedia.org/wiki/Svalbard_Satellite_Station). Read December 2026.
