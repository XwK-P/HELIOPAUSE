# 05 Attitude, guidance, navigation and communication

This document covers how a vehicle turns, how it decides where to push, how well it knows where it is, and how it talks to home.

| Decision | Choice | Why |
|---|---|---|
| Rotation state | Quaternion plus angular momentum in inertial axes | Draining tanks, docking, wheels and warp changes conserve momentum without special cases |
| Energy loss in spinners | One dissipation term with a quality factor per vehicle | Explorer 1 style flat spin happens for the real reason. Its timing is good to a factor of about two. |
| Attitude hold in Coast | The real deadband cycle, followed pulse by pulse | Propellant used at warp is the same as in Live |
| Ascent | Pitch program, then powered explicit guidance | Reproduces the Apollo 11 S-IVB burn time to 0.3% and the lunar module ascent time to 0.1% |
| Landing | Apollo quartic guidance for the Moon, fuel-optimal convex guidance for boosters and Mars | The Apollo laws fly the Apollo 11 plan to touchdown within 0.6% in time |
| Knowledge | A 15-state error model that carries both the claimed uncertainty and the actual error | Displays can be wrong in a way that is statistically honest, for about 0.03 million operations per second per vehicle |
| Radio | A link budget in decibels, with geometry, light time and conjunction | Matches a Voyager 2 link table to 0.2 dB |
| Remote control | No one flies by hand across more than about 0.3 s of delay | The player scripts the vehicle or puts a crew nearby |

## 1. What it covers and what the player notices

The document owns attitude, control torques, guidance, navigation estimates and communication links. Thruster and engine performance come from [02](02-propulsion.md), mass properties and slosh and bending modes from [03](03-structures-and-mass.md), aerodynamic forces and the plasma blackout from [04](04-aerodynamics-atmospheres-entry.md).

Players notice it in six ways. A long thin upper stage left spinning goes end over end. A rocket with too much control gain shakes itself apart, and the stability panel said it would. Holding attitude costs propellant that a better-chosen attitude would save. The landing radar or a ground tracking pass shrinks the ellipse on the map. A lander behind the Moon is on its own. A probe at 120 au answers 33 hours after the question.

## 2. Fidelity decisions

| Effect | Level | Evidence | What the player gains, or the error left |
|---|---|---|---|
| Rigid-body rotation with changing mass | F2 | Established | Hand-flying, tumbling, staging and docking dynamics |
| Structural and fluid energy dissipation (outside modeled slosh) | F1 | Tuned | Flat spin of long spinners. Time to 60° was 55% short on Explorer 3 ([section 8](#8-validation)). |
| Thrusters, gimbals, wheels, control moment gyros, magnetic torquers | F2 | Established | Saturation, singularity, minimum impulse and rate limits all become design choices |
| Engine inertia reacting on the vehicle ("tail wags dog") | Left out | | Shifts phase near 5 to 10 Hz. Matters only if the engine is more than about 2% of vehicle mass. |
| Gravity-gradient, solar, magnetic, venting torques | F2 | Established | Station and probe design. Residual dipole is Tuned. |
| Crew motion | F1 | Tuned | Pointing noise only, since a crew member who pushes off also stops |
| Autopilot with bending and slosh | F2, one plane per axis | Established | Gain and phase margin that predict real instability. Coupling between axes is left out. |
| Handling-quality rating | F1 | Tuned | A Cooper–Harper style score after each hand-flown task |
| Ascent, landing and entry guidance | F2 | Established | Autopilots that miss, saturate and run out of propellant like real ones |
| Navigation | F1 for the filter, F2 for its inputs | Established | Honest uncertainty. The error follows linear dynamics about the true path, so it is optimistic when the error is over about 1% of the distance to the body. |
| Wheel jitter, gyro scale factor and misalignment | Left out | | Below 0.01 arcsecond for good wheels. Telescope image quality is not simulated. |
| Radio links | F1 | Established | 0.2 dB on the Voyager case. Weather is a margin, not a history. |
| Laser links | F1 | Tuned | Rate scaled from one flown link |

## 3. Models

### 3.1 Conventions

Vectors with subscript $B$ are in the vehicle frame, others in the body-centered inertial frame. $R(q)$ is the rotation matrix of the attitude quaternion $q$ (scalar first, vehicle to inertial). $\otimes$ is the quaternion product. All moments are about the current center of mass $\mathbf r_{cm}$. The step is $h$ = 10 ms in Live.

| Task | Rate |
|---|---|
| Rotation, actuators, autopilot inner loop | 100 Hz |
| Player script | 10 Hz |
| Guidance, navigation filter, link budget, stability panel | 1 Hz (Apollo landing guidance 0.5 Hz) |
| Slow navigation errors, near a body / in heliocentric cruise | once per 60 s / once per hour, on a fixed grid in simulation time |

Each result takes effect at a fixed tick after its inputs were read, whatever the processor did meanwhile. The autopilot's delay is two ticks (20 ms). A convex guidance solution's delay is 50 ticks.

### 3.2 GNC-M1 Rigid-body rotation

F2, Established. The state is $q$ and the total angular momentum $\mathbf H$ in inertial axes (N m s), 7 values. Angular velocity is computed, not stored:

$$\boldsymbol\omega_B = I^{-1}\left(R^T\mathbf H - \mathbf h_{int}\right),\qquad \dot q = \tfrac12\, q\otimes(0,\boldsymbol\omega_B),\qquad \dot{\mathbf H} = R\,\boldsymbol\tau_B$$

$$\boldsymbol\tau_B = \sum_i\left[\mathbf M_i + (\mathbf r_i-\mathbf r_{cm})\times\mathbf F_i\right]-\sum_j \dot m_j\,\mathbf l_j\times(\boldsymbol\omega_B\times\mathbf l_j)$$

$I$ is the inertia tensor from MASS (kg m²). $\mathbf h_{int}$ is the momentum stored in wheels and gyros relative to the vehicle. $\mathbf F_i,\mathbf M_i,\mathbf r_i$ are each FORCE packet's force, moment and point of application. The last sum is jet damping: $\dot m_j$ is the mass flow of engine $j$ (kg/s, positive out) and $\mathbf l_j$ runs from the center of mass to its exit. There is no $\dot I$ term, because $I$ is applied to a conserved momentum.

Integrate $q$ and $\mathbf H$ together with fourth-order Runge–Kutta, then divide $q$ by its length. Use $n=\lceil|\boldsymbol\omega_B|h/0.1\rceil$ equal substeps, at most 20. Above 200 rad/s an unmodeled rotor is outside the range and the vehicle fails structurally in any case.

Two events need rules:

- **Docking.** For parts 1 and 2 with masses $m_1,m_2$, relative position $\mathbf d$ and relative velocity $\mathbf u$ (2 with respect to 1), $\mathbf H=\mathbf H_1+\mathbf H_2+\frac{m_1m_2}{m_1+m_2}\,\mathbf d\times\mathbf u$. The new inertia then gives the new rate.
- **Separation.** Each part keeps $\boldsymbol\omega$, gets $\mathbf H_k=RI_k\boldsymbol\omega_B$ plus its share of wheel momentum, and velocity $\mathbf v_{cm}+\boldsymbol\omega\times(\mathbf r_k-\mathbf r_{cm})$. Springs and pushers add equal and opposite impulses.

Rotation about the intermediate axis is unstable with no extra modeling. A body with inertias 12,000, 25,000 and 31,000 kg m² spinning at 0.3 rad/s about the middle axis, with a 0.02 rad/s disturbance, flips every 56.5 s.

The motion of the center of mass inside the vehicle as tanks drain is taken as slow. The neglected Coriolis term is $2\dot m\,\boldsymbol\omega\times\mathbf v_{prop}$ inside the tanks, under 1% of jet damping for chemical stages.

### 3.3 GNC-M2 Energy dissipation and flat spin

F1, Tuned. Flexing antennas and structure turn rotation energy into heat without changing $\mathbf H$. Replace $\boldsymbol\omega_B$ in the quaternion equation only by

$$\boldsymbol\omega_k=\boldsymbol\omega_B+\gamma\,\mathbf H_B\times\boldsymbol\omega_B,\qquad \gamma=\frac{1}{2Q\,|\mathbf H|\,I_{max}\left(1/I_{min}-1/I_{max}\right)}$$

with $\mathbf H_B=R^T\mathbf H$, $I_{min},I_{max}$ the extreme principal inertias and $Q$ the quality factor. Kinetic energy falls at $\gamma|\mathbf H_B\times\boldsymbol\omega_B|^2$, which goes to HEAT. For a slender symmetric body the cone angle $\theta$ between the long axis and $\mathbf H$ grows as

$$\tan\theta=\tan\theta_0\;\exp\!\left(\frac{|\mathbf H|}{2Q\,I_{max}}\,t\right)$$

and settles at 90°, which is flat spin. For a flat body the same term damps the wobble.

| Vehicle | $Q$ | Basis |
|---|---|---|
| Flexible whip antennas | 540 | Fitted to Explorer 1: 60° cone after one 90-minute orbit, assuming the cone began at 1° |
| Bare rigid structure | 10,000 | Tuned |
| Partly filled tanks, Coast only | 100 | Tuned. In Live the slosh model of 03 supplies the loss, and this term uses the structure's $Q$. |
| Nutation damper fitted | 20 | Tuned |

Explorer 1 spun at 11 revolutions per second with an inertia ratio of about 75 [1]. Its precession rate was 0.92 rad/s, and conservation of momentum puts its final end-over-end period at 6.8 s with 1.3% of the original spin energy left. The assumed first cone matters: $Q$ is 361 if it began at 0.1° and 833 if it began at 5°.

### 3.4 GNC-M3 Actuators

F2, Established unless marked.

**Thrusters.** Document 02 supplies force, mass flow, valve delays and the lower specific impulse of short pulses ([PRP-M16](02-propulsion.md#prp-m16-small-thrusters)). The minimum on-time is a property of each jet (14 ms by default, unconfirmed). This document chooses which jets fire. At design time, and again when a jet fails or the center of mass moves more than 2% of the smallest jet arm, solve twelve small linear programs, one for each positive and negative unit force and torque:

$$\min_{u\ge0}\sum_j\dot m_ju_j\quad\text{subject to}\quad Bu=\mathbf e_k$$

Column $j$ of the $6\times n$ matrix $B$ is jet $j$'s force and moment. Use the simplex method with Bland's rule, which always ends and always picks the same answer. If a direction has no exact solution, drop the force rows and mark the axis as cross-coupled for the player. At run time a wanted impulse $\mathbf c$ (six components) needs on-times $t_j=\sum_kU_{jk}\max(0,\pm c_k)$ from the stored solutions $U$. Serve torque first. If any $t_j$ exceeds the step, scale all of them by the same factor. Carry forward any $t_j$ below half the minimum on-time, and round the rest up to it. A pulse shorter than a step is applied as its average force over the step, plus a position correction $(J/m)(h/2-t_c)$ for impulse $J$ centered at time $t_c$ in the step, and the same for angle.

**Engine gimbals.** This document commands the angle $\delta_c$. The actuator's response, rate limit and travel belong to 02 ([PRP-M12](02-propulsion.md#prp-m12-thrust-vector-control-actuators)). With several engines, the wanted pitch, yaw and roll moments are spread by least squares over the axes that are running, and the matrix is rebuilt at an engine failure.

**Reaction wheels.** One value each, momentum $h_w$ along the wheel axis. A control torque $\tau$ on the vehicle changes it by $\dot h_w=-\tau$. The limit $|\tau|\le\tau_{max}$ falls linearly to zero between 90% and 100% of $h_{max}$. POWER demand is $|\tau h_w/J_w|/0.8$ while speeding up plus 5% of rated power at full speed (Tuned), with $J_w$ the wheel inertia. Because $\mathbf h_{int}$ is part of $\mathbf H$, a saturated wheel simply stops controlling and the vehicle drifts.

**Control moment gyros.** A double-gimbal cluster such as the Station's is three values, the summed momentum $\mathbf h$, held inside a sphere of radius $n h_0$ with torque limit $n\tau_0$. Four units of 4,760 N m s and 258 N m [2] give 19,040 N m s. Single-gimbal pyramids are four gimbal angles $\delta_i$ with skew $\beta$:

$$\mathbf h=h_0\begin{bmatrix}-c_\beta s_1-c_2+c_\beta s_3+c_4\\ c_1-c_\beta s_2-c_3+c_\beta s_4\\ s_\beta(s_1+s_2+s_3+s_4)\end{bmatrix},\qquad \dot{\boldsymbol\delta}=-A^T\left(AA^T+\lambda E\right)^{-1}\boldsymbol\tau,\qquad A=\partial\mathbf h/\partial\boldsymbol\delta$$

where $s_i,c_i$ are the sine and cosine of $\delta_i$. $E$ has ones on the diagonal and $0.01\sin(\pi t/2+k\pi/2)$ off it, for $k$ = 0, 1, 2. $\lambda=0.01h_0^2\exp(-10m)$, with $m=\sqrt{\det(AA^T)}/h_0^3$ as the closeness to a singularity shown to the player. Solve the $3\times3$ system by cofactors and limit gimbal rate to 1 rad/s. The constants are Tuned. Near a singularity this delivers torque in a slightly wrong direction, which is what real steering laws do. At $\beta$ = 54.74° the envelope is 3.16 $h_0$ along $x$ and 3.27 $h_0$ along $z$.

**Magnetic torquers.** $\boldsymbol\tau=\mathbf m\times\mathbf B$, with $\mathbf B$ from ENV in tesla and dipole $\mathbf m$ in A m². To unload excess momentum $\Delta\mathbf h$, command $\mathbf m=k(\Delta\mathbf h\times\mathbf B)/|\mathbf B|^2$ with $k$ = 0.001 /s, clipped to the hardware limit. Nothing happens along $\mathbf B$, and nothing happens at the Moon or Mars.

**Aerodynamic surfaces.** First-order lag of 0.05 s with a rate limit of 25°/s (Tuned). Document 04 turns the angle into force. Below 100 Pa of dynamic pressure the autopilot stops using them.

### 3.5 GNC-M4 Disturbance torques

F2, Established. Aerodynamic torque arrives in 04's FORCE packet.

| Torque | Equation | Size |
|---|---|---|
| Gravity gradient | $\dfrac{3\mu}{r^3}\,\hat{\mathbf r}_B\times I\hat{\mathbf r}_B$ | 19 mN m for a 10,000 kg m² difference at 45° in a 400 km orbit |
| Solar pressure | $\mathbf F=-\dfrac{S}{c}C_rA_p\,\hat{\mathbf s}$ at the center of pressure | 0.59 mN m for 100 m², $C_r$ = 1.3 and a 1 m arm at 1 au, or 51 N m s per day |
| Magnetic | $\mathbf m_{res}\times\mathbf B$ | 0.03 mN m per A m² in low Earth orbit |
| Venting, boil-off | $\mathbf F=-\dot m\,\mathbf v_e$ at the vent | from 02 and 07 |
| Crew push-off | Angle jump $m_cL\,d/I$ when mass $m_c$ moves $d$ at arm $L$ | no net momentum |

$\mu$ is the body's GM, $\hat{\mathbf r}$ the unit vector from its center, $S$ the solar flux from ENV times the sunlit fraction, $A_p$ the area seen from the Sun, $C_r$ a reflectivity coefficient from 1 to 2, $\hat{\mathbf s}$ the direction to the Sun. The residual dipole defaults to 1 A m² per 1,000 kg (Tuned).

### 3.6 GNC-M5 Autopilot

F2, Established. With target attitude $q_c$ and rate $\boldsymbol\omega_c$, take the error $q_e=q_c^{-1}\otimes q$, flip its sign if the scalar is negative, and set $\boldsymbol\phi=2\mathbf q_{e,vec}$ (rad). Per axis $i$:

$$\omega_{ref,i}=\omega_{c,i}-\mathrm{sign}(\phi_i)\min\!\left(\frac{\omega_n}{2\zeta}|\phi_i|,\ \sqrt{\alpha_i|\phi_i|},\ \omega_{max}\right),\qquad \boldsymbol\tau_c=2\zeta\omega_n I(\boldsymbol\omega_{ref}-\boldsymbol\omega)+\boldsymbol\omega\times(I\boldsymbol\omega+\mathbf h_{int})$$

$\alpha_i$ is the available angular acceleration. The square root is the fastest approach that can still stop with half of it. $\zeta$ = 0.7. The default bandwidth $\omega_n$ is the smallest of 0.3 times the lowest slosh frequency, 0.2 times the lowest bending frequency (the limit 03 asks for), 0.1 times the actuator's natural frequency and 2 rad/s.

With on–off jets, no axis fires while $|\phi_i|<\theta_{db}$ and $|\omega_i-\omega_{c,i}|<\omega_{db}$. Outside that box the on-time is $I_i|\omega_{ref,i}-\omega_i|/\tau_i$, never below the minimum. Lunar module style defaults are a 0.3° deadband and an attitude hold that captures once the rate error falls below 0.3°/s [3].

Holding attitude with jets settles into a cycle. One pulse of force $F$ and duration $t_{on}$ at arm $L$ changes the rate by $\Delta\omega=FLt_{on}/I$. With no disturbance and an arrival rate $x\Delta\omega$, the propellant rate is

$$\dot m=\frac{F t_{on}\,\Delta\omega\,x(1-x)}{\theta_{db}I_{sp}g_0}$$

With a steady disturbance above $I\Delta\omega^2/4\theta_{db}$ it is $\tau_d/(LI_{sp}g_0)$, whatever the deadband. For 40,000 kg m², a pair of 445 N jets at 1.7 m, 14 ms pulses, a 0.5° deadband and 280 s, that is 5.9 kg per day with no disturbance and 9.3 kg per day against 0.5 N m. The first number falls with a wider deadband. The second doesn't.

### 3.7 GNC-M6 Stability margins

F2, Established. The panel answers "how close is this rocket to shaking apart?" from the same mode list that Live uses. The linear pitch-plane model, repeated for yaw, has states $\theta,\dot\theta$, bending $\eta,\dot\eta$ and slosh $z,\dot z$ per mode, and $\delta,\dot\delta$:

$$I\ddot\theta=M_\alpha\theta+\sum_s\left[(l_sk_s+m_sg_a)z_s+l_sc_s\dot z_s\right]+Tl_g\delta,\qquad a_y=\frac{\sum_s(k_sz_s+c_s\dot z_s)-T\delta}{M}$$

$$\ddot z_s+2\zeta_s\omega_s\dot z_s+\omega_s^2z_s=-(a_y+l_s\ddot\theta),\qquad \ddot\eta_b+2\zeta_b\omega_b\dot\eta_b+\omega_b^2\eta_b=-\frac{T\,\varphi_b(x_g)}{M_b}\delta$$

$M_\alpha$ is the aerodynamic moment slope (N m/rad, positive is unstable), $T$ the gimbaled thrust, $l_g$ the distance from gimbal to center of mass, $g_a$ the axial acceleration, $M$ the mass without slosh masses. A slosh mode has mass $m_s$, position $l_s$ forward of the center of mass, frequency $\omega_s$, $k_s=m_s\omega_s^2$ and $c_s=2\zeta_s\omega_sm_s$. The term $m_sg_az_s$ is the moment of the shifted slosh weight. A bending mode has frequency $\omega_b$, damping $\zeta_b$, generalized mass $M_b$ (1 in 03's scaling) and mode shape $\varphi_b$, positive toward $+a_y$. The rate gyro at $x_{gy}$ sees $\dot\theta+\varphi_b'(x_{gy})\dot\eta_b$, and likewise for angle.

The loop is $L(j\omega)=e^{-j\omega T_d}F(j\omega)\,[K_pC_\theta+K_dC_{\dot\theta}]\,(j\omega E-A)^{-1}\mathbf b$, with $F$ a second-order low-pass filter and $T_d$ = 30 ms: two ticks of delay plus half a tick for each of two sample-and-holds. Evaluate it at 400 logarithmically spaced frequencies from 0.02 to 12 Hz. Refine each crossing with 40 bisections. Report the gain margin where the phase passes 180°, the phase margin where $|L|=1$, and the frequency of each, labeled by the nearest mode.

Green is at least 6 dB and 30°, the traditional launch-vehicle requirement [9]. Yellow is at least half of both. In an invented medium launcher with 0.55 Hz slosh and a 2.6 Hz bending mode, the panel shows 7.4 dB at 0.86 Hz and 30° at 0.38 Hz. Raising the gain in the sampled simulation makes it diverge at 7.4 dB.

### 3.8 GNC-M7 Hand-flying

F2 for the response, Tuned for the rating.

| Mode | Stick does | Released |
|---|---|---|
| Direct | Fires jets or moves gimbals and surfaces | Keeps rotating |
| Pulse | One minimum pulse per click | Keeps rotating |
| Rate command, attitude hold | Sets rate, up to 20°/s coarse or 4°/s fine (unconfirmed lunar module values) | Holds the attitude reached |
| Local-vertical hold | As above, about axes that turn with the orbit | Holds relative to the ground |
| Translation | Sets acceleration, or velocity steps when docking | Keeps drifting, or holds position with an autopilot |
| Rate of descent | One click changes vertical speed by 0.3 m/s [4] | Holds vertical speed |

Stick deflection $s$ from −1 to 1 has a 10% dead zone and the shaping $\omega=\omega_{max}(s+s|s|)/2$. In piloted lunar landing simulations with 15% of the lunar module's control power and guidance cues, this response type had a median Cooper–Harper rating of 4 [3]. The game gives a rating after each task. It starts from task error: 2 if the desired limits were met, 5 if only the adequate limits, 8 if neither, 10 if control was lost. It adds 1 if the stick was moving more than 40% of the time and takes off 1 if less than 10%. The thresholds are Tuned. The scale's meaning is Cooper and Harper's [5]: 1 to 3 satisfactory, 4 to 6 needs improvement, 7 to 9 major deficiencies.

A tired crew doesn't make the autopilot fly worse. The performance factor of 07 acts where a crew member gives the autopilot something: choosing a mode, typing a target or accepting a landing site. That action takes longer, and its chance of a wrong entry is the one in 10.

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
| Tumbling | GNC-M1 and M2 with step $0.1/|\boldsymbol\omega|$ | None. No pointing, so no power tracking or high-gain link. |

For an early Space Station design, gravity-gradient and mean drag torque cancel at 7.7° of pitch, against a published 7.5° [21]. Held level instead, drag would add 31,000 N m s per orbit, more than its gyros could hold.

Wheels fill until 80% of capacity. An unload event then fires jets, costing $\Delta H/(LI_{sp}g_0)$, or runs magnetic torquers. Without wheels, the deadband cycle is followed pulse by pulse for up to 1,000 pulses per axis, and the mean rate is used until the disturbance changes by 5%. A tumbling body at 1°/s needs 16,000 steps per day and drifts 0.2° per day from the exact answer. In Campaign a tumbling body keeps $\mathbf H$ and energy, and its phase is drawn from the repeatable generator on return.

### 3.10 GNC-M9 Ascent guidance

F2, Established.

**Open loop.** Rise vertically until clear of the tower, then tilt by a kick angle over 10 s, then fly with thrust along the air-relative velocity:

$$\dot v=\frac{T-D}{m}-g\sin\gamma,\qquad \dot\gamma=-\left(\frac gv-\frac vr\right)\cos\gamma$$

with speed $v$, flight-path angle $\gamma$, drag $D$ and radius $r$. The design tool finds the kick angle by 30 bisections on the flight-path angle at the end of the atmosphere, and stores the pitch as 64 points against time. It can bias the table with the launch-day wind forecast from 04.

**Closed loop.** Above 40 km, or below 1 kPa of dynamic pressure, powered explicit guidance (PEG) takes over. It is the Shuttle's method [7], still used on the Space Launch System [8]. It steers with $\hat{\mathbf u}=\mathrm{unit}\left[\boldsymbol\lambda+\dot{\boldsymbol\lambda}(t-K)\right]$ and iterates on the velocity to be gained $\mathbf v_{go}$. Targets are cutoff radius $r_d$, speed $v_d$, flight-path angle $\gamma_d$ and orbit plane, given by $\mathbf i_y$, the unit vector opposite to the orbit normal. Downrange position is free.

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

Start with $\mathbf r_d$ rotated 0.18 rad ahead of the vehicle, $\mathbf v_{go}=\mathbf v_d-\mathbf v$ and $\mathbf r_{bias}=0$. Run 12 passes, or 20 if the start is more than 45° from the final direction, then one per second. Stop updating at $t_{go}$ = 10 s, and cut off when the part of $\mathbf v_{go}$ left along the thrust reaches zero, timed inside the step. If $t_{go}$ still changes by more than 1% between passes after the first set, show "no solution" and hold the last attitude.

Step 3 puts $\mathbf r_{bias}$ in before solving for the downrange part. With the bias added afterward, an error from the first pass never died out in our tests, and the S-IVB flew a lofted path and burned longer. The clip in step 4 is our addition for the same reason, similar to the turn-rate limit in [8].

### 3.11 GNC-M10 Lunar landing guidance

F2, Established [4]. Work in a frame at the landing site that turns with the Moon, $x$ up and $z$ downrange. $\mathbf r,\mathbf v$ are relative to the site, and $T<0$ is the time from the target point. Position, velocity and acceleration targets are $\mathbf r_T,\mathbf v_T,\mathbf a_T$, and $j_{Tz}$ is a downrange jerk target. $T$ is the root of

$$j_{Tz}T^3+6a_{Tz}T^2+(18v_{Tz}+6v_z)T+24(r_{Tz}-r_z)=0$$

found by eight Newton steps from the last value plus the elapsed time (−580 s at ignition, −150 s at the start of approach). With $p=(T+2.2\ \mathrm s)/T$ to allow for transport delay, the commanded acceleration is

$$\mathbf a=(3p^2-2p)\frac{12(\mathbf r_T-\mathbf r)}{T^2}+(4p^2-3p)\frac{6\mathbf v_T}{T}+(2p^2-p)\frac{6\mathbf v}{T}+(6p^2-6p+1)\mathbf a_T$$

and thrust is $m(\mathbf a-\mathbf g)$ in both size and direction. We derived this form from the quartic path and checked it by flying it.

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
| Approach target acceleration (Tuned), m/s² | 0.08 | −0.156 |
| Downrange jerk, braking and approach (Tuned), m/s³ | | −0.005 and 0.0036 |

### 3.12 GNC-M11 Fuel-optimal powered descent

F2, Established. For boosters, Mars landers and any lander with a wide throttle range, the best burn is found by convex optimization, following Açıkmeşe and Ploen [10]. The rocket's thrust can't go below a minimum while lit, which makes the raw problem hard. Their change of variables removes the difficulty without changing the answer. With mass $m$, thrust $\mathbf T$ and slack $\Gamma$, use $\mathbf u=\mathbf T/m$, $\sigma=\Gamma/m$, $z=\ln m$:

$$\max z(t_f)\ \text{ with }\ \dot{\mathbf r}=\mathbf v,\quad \dot{\mathbf v}=\mathbf g+\mathbf u+\mathbf a_{aero},\quad \dot z=-\alpha\sigma,\quad |\mathbf u|\le\sigma,\quad \hat{\mathbf x}\cdot\mathbf u\ge\sigma\cos\theta_{max}$$

$$\rho_1e^{-z_0}\left[1-(z-z_0)+\tfrac12(z-z_0)^2\right]\le\sigma\le\rho_2e^{-z_0}\left[1-(z-z_0)\right],\qquad z_0(t)=\ln(m_0-\alpha\rho_2t)$$

$$z_0\le z\le\ln(m_0-\alpha\rho_1t),\qquad r_x\ge\tan\gamma_{gs}\,|\mathbf r_{horizontal}|$$

$\alpha=1/(I_{sp}g_0\cos\phi_c)$ for engines canted by $\phi_c$. $\rho_1,\rho_2$ are the lowest and highest net thrust along the vehicle axis, $\theta_{max}$ the tilt limit and $\gamma_{gs}$ the glide slope. $\mathbf a_{aero}$ is drag along the previous solution, held fixed during a solve. Ends are fixed: the current state, then the gate of the final phase below, upright.

Use 30 time intervals with $\mathbf u,\sigma$ linear in each. Solve with a primal–dual interior-point method written for this block-banded structure, exactly 20 iterations, no early exit. Pick $t_f$ by 12 golden-section solves at ignition, then keep the clock running and try only $t_f$ and $t_f$ + 2 s once a second. Scale $\rho_1,\rho_2$ by the measured ratio of delivered to commanded thrust. Accept a solution whose residuals are below 10⁻⁴ of scale. If none is accepted, fly the last one. After three failures in a row, or with less than 3 s to go, use the backup law.

**Final phase.** The plan above ends at a gate, not at the pad, because real boosters ease off near the ground. The gate is $h_f$ = 50 m above the pad at speed $v_f$. From there thrust is $T/m=g+(v^2-v_t^2)/2h$ against the velocity, with height $h$ (not below 0.3 m) and touchdown speed $v_t$ = 1 m/s:

$$v_f=\sqrt{v_t^2+2h_fa_f},\qquad a_f=\max\left(1\ \mathrm{m/s^2},\ 1.3\left(\frac{\rho_1}{m_{land}}-g\right)\right)$$

$m_{land}$ is the planned landing mass, and 50 m, 1.3 and 1 m/s² are Tuned. An engine whose lowest thrust exceeds the weight can't hover, so it has to arrive near zero speed at zero height and shut down at contact.

**Backup law, and the law for background boosters (F1).** Once a second, integrate a burn against the velocity at 85% of full thrust, with drag, in 0.25 s midpoint steps (at most 120), until the speed is $v_f$. The height there, less $h_f$, is the spare height. Dropping toward zero, it gives the ignition time by a straight line through the last two values. Ignition is a time-tagged command, early by the engine's start delay from 02, because 10 ms of error matters. After ignition, two secant steps on the throttle twice a second keep the predicted height on $h_f$, and the final phase takes over at the gate. The P64 equations close the horizontal position.

Drag has to be in the prediction. An invented 28 t booster falling at 650 m/s from 15 km lights at 1.27 km with it and at 2.13 km without it, which costs 430 kg more propellant. With the engine 3% weak, the air 10% thin or ignition up to 1 s late, it still touches down at 1.2 to 1.6 m/s. Most drag vanishes when an engine fires into the wind, so the prediction uses the table in [AER-M11](04-aerodynamics-atmospheres-entry.md#aer-m11-engine-plumes-and-the-vehicles-own-flow).

In case 1 of the published Mars example, our solver finds a best flight time of 77.2 s where the paper has 78.4 s [23]. The planar case with canted engines takes 387.3 kg, or 398.8 kg with a 4° glide slope (387.9 and 399.5 kg in the paper, unconfirmed). Flown closed loop with engines 3% weak and a new plan every 5 s, it lands on the pad with 413 kg used.

**Dispersions at contact** come from the flight itself: the position error of GNC-M14, plus what the guidance leaves. Landings that nobody flies use these spreads, 1 σ (Tuned): vertical speed 0.2 m/s about 0.9 m/s for P66 and about 1.2 m/s for boosters, sideways 0.2 m/s, tilt 1°, rate 0.5°/s, and 2 m of position on top of the navigation error.

### 3.13 GNC-M12 Entry guidance

F2, Established in form [11]. A capsule or lifting body at fixed trim controls range with the size of its bank angle and heading with its sign. Energy per mass is $e=V^2/2-\mu/r$. Bank size runs linearly in $e$ from an unknown $\sigma_0$ now to $\sigma_f$ = 45° at the handover energy. Once a second:

1. Filter the ratio $k$ of sensed to modeled drag, $k\leftarrow k+0.1(k_{meas}-k)$, and scale the onboard density by it.
2. Integrate from the current estimate to the handover speed with a 5 s Runge–Kutta step, at most 80 steps: $\dot r=V\sin\gamma$, $\dot V=-D-g\sin\gamma$, $\dot\gamma=\frac{L\cos\sigma}{V}-\left(\frac gV-\frac Vr\right)\cos\gamma$, $\dot s=\frac{V\cos\gamma}{r}$. $D$ and $L$ are drag and lift per mass.
3. Do two Newton steps on $\sigma_0$ to bring the predicted range $s$ to the target. The slope comes from a second run at $\sigma_0$ + 0.02 rad. Limit a step to 0.3 rad and $\sigma_0$ to 5° to 95°.
4. Reverse the bank when the predicted cross-range on the current side exceeds $1\ \mathrm{km}+13.6\ \mathrm{km}\,(V/V_0)^2$, where $V_0$ is entry speed.
5. If the predicted load exceeds the limit from 03 or 07, use the smallest bank until it doesn't.

Below 900 m/s, freeze $\sigma_0$. The bank rate limit is 20°/s. A Mars Science Laboratory class capsule with 20% density error, 0.2° entry-angle error and 10% lift error lands within 1.2 km of the parachute point with perfect navigation. The same capsule with a fixed bank profile misses by up to 19 km.

A skip entry, such as a return from the Moon, uses the same law with up to 400 steps, so that the prediction runs through the skip to the second entry. Document 04 finds that one degree of bank moves such a landing by 1,680 km. The law hasn't been tested on that case yet ([GNC-V32](#8-validation)).

### 3.14 GNC-M13 Rendezvous and proximity operations

F2, Established. Truth is the difference of two orbits from 01. Guidance uses the linear Clohessy–Wiltshire solution about a circular orbit of rate $n$, with $x$ up, $y$ forward, $z$ cross-track, $c=\cos nt$ and $s=\sin nt$:

$$\begin{aligned}x&=(4-3c)x_0+\tfrac sn\dot x_0+\tfrac2n(1-c)\dot y_0\\ y&=6(s-nt)x_0+y_0-\tfrac2n(1-c)\dot x_0+\tfrac1n(4s-3nt)\dot y_0\\ z&=cz_0+\tfrac sn\dot z_0\end{aligned}$$

A transfer to a chosen point in time $t$ solves the $2\times2$ in-plane system for $\dot x_0,\dot y_0$. Times within 2% of a whole orbit are refused, since the system is singular there. The solution is off by 0.5 m after a quarter orbit at 1 km offset and 53 m at 10 km, so it is used inside 10 km. Beyond that, 01's two-point solver plans the transfer.

Closing at a constant speed along the velocity vector costs $2n$ per meter, 0.45 m/s for 200 m in low Earth orbit, on top of starting and stopping. Coming up the radius from 200 m at 0.1 m/s costs 0.77 m/s, but drifts away if thrust stops, which is why it is the safer side. The default speed limit is range divided by 1,000 s, not below 0.05 m/s (Tuned).

**Station-keeping (F1, Tuned timing).** Document 01 supplies the reference orbit and the box. On a closed orbit, act when 01 predicts that the vehicle will leave its box within a week. Correct a semi-major axis offset $\Delta a$ (m) with $-n\Delta a/2$ along the velocity, and a plane offset $\Delta i$ (rad) with $v\Delta i$ at the node. Holding a geostationary orbit against the 0.77 to 0.95° of drift per year in document 01 costs 41 to 51 m/s per year. On a halo orbit, plan one burn per period:

$$\Delta\mathbf v=-\left(\Phi_{rv}^T\Phi_{rv}+w^2E\right)^{-1}\Phi_{rv}^T\left(\Phi_{rr}\,\delta\mathbf r+\Phi_{rv}\,\delta\mathbf v\right)$$

where $\delta\mathbf r,\delta\mathbf v$ is the estimated offset from the reference orbit, $\Phi$ is 01's sensitivity of the state one period later to the state now, $\Phi_{rr}$ and $\Phi_{rv}$ are its blocks that give position, and $w$ is 1% of the largest element of $\Phi_{rv}$. Both rules use the estimate, so poor navigation costs propellant.

### 3.15 GNC-M14 Navigation error

F1, Established. Running a real filter on raw signals for every vehicle would cost far more and look the same. Instead the game carries the filter's covariance $P$ and one actual error $\mathbf e$ = truth minus estimate, driven by the same equations. The estimate shown to crew and scripts is truth minus $\mathbf e$, with $\sqrt{P}$ as its uncertainty. The 15 states, in inertial axes, are attitude $\boldsymbol\psi$, velocity, position, gyro bias $\mathbf b_g$ and accelerometer bias $\mathbf b_a$:

$$\dot{\boldsymbol\psi}=-R\mathbf b_g+\mathbf w_g,\qquad \delta\dot{\mathbf v}=-\mathbf f\times\boldsymbol\psi+G\,\delta\mathbf r+R\mathbf b_a+\mathbf w_a,\qquad \delta\dot{\mathbf r}=\delta\mathbf v$$

$\mathbf f$ is sensed acceleration, $G$ the gravity gradient from ENV, and $\mathbf w_g,\mathbf w_a$ white noise with densities $N_g$ (rad/√s) and $N_a$ (m/s per √s). With $F$ the matrix of these equations, $\Phi=E+F\Delta t+\frac12F^2\Delta t^2+\frac16F^3\Delta t^3$ and $Q$ is a three-point Simpson integral of $\Phi W\Phi^T$, where $W$ holds $N_g^2$ and $N_a^2$ on its diagonal. $\Delta t$ is 1 s in powered flight, entry, landing and proximity operations. Otherwise it is 60 s where the orbital rate $\sqrt{\mu/r^3}$ is above 2 × 10⁻⁵ rad/s, and 1 h elsewhere. Each step:

$$P\leftarrow\Phi P\Phi^T+Q,\qquad \mathbf e\leftarrow\Phi\mathbf e+Q^{1/2}\boldsymbol\xi$$

Then for each scalar measurement with row $\mathbf h$, noise $\sigma_m$ and fault error $b$:

$$\nu=\mathbf h\cdot\mathbf e+\sigma_m\xi+b,\qquad s=\mathbf h^TP\mathbf h+\sigma_m^2,\qquad \mathbf k=P\mathbf h/s,\qquad P\leftarrow P-\mathbf k(P\mathbf h)^T,\qquad \mathbf e\leftarrow\mathbf e-\mathbf k\nu$$

$b$ is the faulty reading less the healthy one, worked out from the scale, bias, drift and delay of [FLR-M12](10-failures-and-reliability.md#flr-m12-sensors-software-and-people). It is zero for a healthy sensor, whose own small bias is inside $\sigma_m$. Reject the measurement if $\nu^2>25s$. $\xi$ are unit normal draws from the repeatable generator. $Q^{1/2}$ is a Cholesky factor. After each step, average $P$ with its transpose. The filter doesn't know about $b$, so a failing sensor can pull the estimate away while the displayed uncertainty stays small. That is how the player can be confidently wrong. Over 3,000 runs with fixes and then an outage, the average of $\mathbf e^TP^{-1}\mathbf e$ is 14.95 against an ideal 15.

| Inertial unit | Gyro bias | Gyro noise | Accelerometer bias | Accelerometer noise | Drift after 600 s of 5 m/s², no fixes |
|---|---|---|---|---|---|
| Tactical (LN-200 class, unconfirmed) | 1°/h | 0.07°/√h | 300 µg | 35 µg/√Hz | 1.0 km, 0.20° |
| Navigation (unconfirmed) | 0.005°/h | 0.005°/√h | 30 µg | 8 µg/√Hz | 55 m, 0.003° |

### 3.16 GNC-M15 Sensors and tracking

The filter accepts these measurements. Every noise value belongs to a part the player buys or a ground service, so the table gives defaults. Those with no source are Tuned and rounded. Plume dust blinds optical and laser sensors when its optical depth along the line of sight, from [SRF-M7](09-surface-contact-and-landing.md#srf-m7-plume-effects-on-the-ground), is above 1. Radar sees through it. In a geomagnetic storm, multiply satellite navigation noise by $1+(K_p/4)^2$ (Tuned).

| Sensor | Row $\mathbf h$ picks out | Default noise, 1 σ | Works when |
|---|---|---|---|
| Star tracker, 1 Hz | Attitude, 3 axes | 5″ across the view, 30″ about it | Turning slower than 2°/s, no Sun or lit body within 25° |
| Sun or horizon sensor, 1 Hz | Attitude, 2 axes | 0.1° | Sunlit, or within 5 radii of the body |
| Satellite navigation, 1 Hz | Position and velocity | 1.5 m and 0.05 m/s up to 3,000 km altitude, then growing with distance squared from Earth's center | Earth, with a clear antenna. At lunar distance this gives about 2.5 km, once per 10 minutes. |
| Radar altimeter, 1 Hz | Height along the vertical | 1% of height, at least 0.1 m | Below 12 km, tilt under 45° |
| Landing radar, 1 Hz | Velocity, 3 axes | 0.5% of speed, at least 0.05 m/s | Below 7 km. Apollo 11's plan took its first altitude update at 11.9 km and velocity at 6.9 km [20]. |
| Docking lidar, 10 Hz | Relative position and angles | 0.5% of range, at least 5 mm, 0.1° | Within 5 km of a cooperative target |
| Optical navigation, one per 10 min | Two angles to a body's center or a landmark | 0.1 pixel, 10 µrad for a 100 µrad pixel | Target lit and more than 3 pixels wide |
| Ground range, one per pass | Position along the line of sight | 1 m. Thermal noise alone is 0.2 to 0.3 m [13]. | Two-way link |
| Ground Doppler, one per minute | Velocity along the line of sight | 0.1 mm/s (unconfirmed) | Two-way link |
| Delta-DOR, one per booking | Two angles in the plane of the sky | 1.9 nrad [12] | Two stations see the vehicle |
| X-ray pulsars, one per 5,000 s | Position along the line to one pulsar | 10 km, or 33 µs of arrival time [14] | Detector powered and pointed |

An angle measurement from distance $\rho$ has the row of the plane-of-sky unit vector divided by $\rho$. A tracking pass from a rotating Earth station is one batch at its end: range, plus two angles from the daily Doppler signature. A station at distance $r_s$ = 5,200 km from the spin axis moves at $\omega_Er_s\cos\delta$ along the line of sight to declination $\delta$. Eight hours of 0.1 mm/s Doppler points fix the angle to about 18 nrad before systematic errors, so the model never lets a single pass do better than 50 nrad (Tuned).

Deep-space error therefore grows with distance. Delta-DOR's 1.9 nrad is 281 m at 1 au [12] and 34 km at 120 au. Pulsars give about 10 km anywhere, so they win beyond roughly 35 au. SEXTANT held its error under 10 km on the Space Station [14].

A target has its own map error, drawn once per site and shared by every vehicle until surveyed: 100 m on an unvisited body, 10 m with orbital imaging, zero with a beacon (Tuned).

### 3.17 GNC-M16 Link budget

F1, Established. Received power in dBm:

$$P_r=P_t+G_t+G_r-20\log_{10}\frac{4\pi\rho f}{c}-L_{point}-L_{atm}-L_{plasma}-L_{misc}$$

$P_t$ is transmitter power after circuit losses, $\rho$ distance (m), $f$ frequency (Hz). An antenna of diameter $D$ and efficiency $\eta$ (default 0.6) has gain $10\log_{10}[\eta(\pi Df/c)^2]$ and beamwidth $\theta_3=70c/(fD)$ degrees. Pointing error $\epsilon$ costs $12(\epsilon/\theta_3)^2$ dB, capped at 40 dB. $\epsilon$ comes from the attitude error and the ephemeris error. $L_{misc}$ = 0.45 dB (Tuned). $L_{atm}$ is 0.1 dB at X band and 0.4 dB at Ka band, divided by the sine of elevation (unconfirmed). $L_{plasma}$, the loss in the hot gas around an entering vehicle, comes from [AER-M18](04-aerodynamics-atmospheres-entry.md#aer-m18-plasma-and-radio-blackout). On the sunlit side of Earth a solar flare blocks frequencies below the limit in [document 08](08-space-weather-and-radiation.md).

Noise density is $N_0=10\log_{10}(kT_{sys})+30$ dBm/Hz. The data rate is the largest step $R$ on the radio's ladder for which

$$P_r-N_0-10\log_{10}R-L_{sys}\ \ge\ (E_b/N_0)_{req}+M$$

$M$ is the margin held in reserve, 2 dB by default. It only sets the rate that the radio picks. The link itself drops at $M$ = 0, and the player may plan down to that, as the last contacts with an old probe need. $L_{sys}$ is 2 dB for receiver loss and carrier power together. $R$ also stays below the allocated bandwidth times the code rate.

| Coding | $(E_b/N_0)_{req}$, dB |
|---|---|
| None | 9.6 (unconfirmed) |
| Voyager telemetry at 160 bit/s | 2.34 [15] |
| Modern turbo or low-density parity-check code | 0.0 (unconfirmed) |
| Physical limit | −1.59 |

| Ground antenna, X band | Gain, dBi | System noise, K |
|---|---|---|
| 70 m | 74.0 [15] | 21 at 58° elevation [15] |
| 34 m | 67.7, scaled by diameter from the 70 m | 21 (assumed) |

**Laser links** (F1, Tuned). The peak rate is $R=8.3\ \mathrm{Mbit/s}\,(390\ \mathrm{Gm}/\rho)^2$, up to 267 Mbit/s, for the terminal flown on Psyche into a 5 m telescope [16]. It scales with transmitter power and with both aperture areas. The same law gives 24.7 Mbit/s at 226 Gm, where 25 was flown [17]. The sustained rate was 6.25 Mbit/s at 390 Gm, so plan on 75% of peak. Cloud blocks the link, drawn per station and hour from 04's weather. Pointing error above 5 µrad breaks it (Tuned).

Voyager 2's table for 1 January 1996, at 7.273 × 10⁹ km, lists −145.5 dBm received and 13.3 dB of margin at 160 bit/s [15]. This model gives −145.5 dBm, with $L_{misc}$ fitted to that figure, and 13.5 dB of margin, which is not fitted. Moved to the heliopause crossing at 121.6 au, the same radio has 5.5 dB of margin into a 70 m antenna and falls 0.8 dB short into a 34 m one. The [escape probe mission](missions/escape-probe.md) finds the model about 0.8 dB pessimistic for Pioneer 10 at S band.

### 3.18 GNC-M17 Visibility and light time

F1, Established. A link needs all of these: the station's elevation is at least 10°, no body's sphere (plus 50 km of atmosphere) cuts the line of sight, each antenna can point there in the current attitude, and the Sun is not in the way. The last test uses the angle at Earth between Sun and spacecraft when the spacecraft is beyond the Sun. At X band a command link closes below 1.5°. JPL stopped commanding its Mars missions for about 10 days at the 2019 conjunction [18], which works out to 1.4° for a central passage. Telemetry falls to a quarter of its rate between 1.5° and 3° and to zero below 1°. Laser and Ka-band limits, and the two telemetry figures, are Tuned: 3° for a laser receiver, which can't look near the Sun, and half the X-band angles at Ka band.

The three Deep Space Network sites are Goldstone, Canberra and Madrid, about 120° of longitude apart. A 400 km orbit passes over a station for at most 6.2 minutes. In a 100 km lunar orbit a vehicle is out of Earth's sight for up to 46 minutes of every 118. Relays are ordinary vehicles with two links. The path rate is the lowest on the chain, and a relay with storage can hold data between links.

**Stored data.** Each vehicle keeps four queues, sent in this order: events and alarms, housekeeping and navigation, the channels the player marked, and science. Samples join a queue at the end of a 1 s frame. A channel's delay is the wait in its queue plus light time. When a vehicle is lost, the current frame and everything still queued are lost with it unless the recorder is recovered. Everything already sent still arrives.

Light time solves $t_r-t_e=|\mathbf r_{rx}(t_r)-\mathbf r_{tx}(t_e)|/c$ by five fixed-point passes, or 12 above 0.01 $c$.

| From Earth to | One way |
|---|---|
| Moon | 1.28 s |
| Mars, nearest and farthest | 3.1 and 22 min |
| Jupiter, 5.2 au | 43 min |
| Neptune, 30 au | 4.2 h |
| Heliopause crossing, 121.6 au | 16.9 h |

| Round trip | What works (Tuned) |
|---|---|
| Under 0.3 s | Direct hand-flying |
| 0.3 to 3 s | Move and wait. Drive a rover slowly, or supervise an autopilot landing on the Moon. |
| 3 s to 2 min | Approve or abort at planned hold points |
| Longer | Scripts and time-tagged commands only |

The simulation doesn't forbid hand-flying across a delay. It delays the picture and the stick, and lets the player find out.

### 3.19 GNC-M18 Commands and player scripts

A script runs either on an onboard computer or at a ground station. It is loaded over the link at the uplink rate.

| | Onboard script | Ground script or remote pilot |
|---|---|---|
| Reads | Navigation estimate with its uncertainty, sensor values, tank gauges, power, diagnosed health, clock, link state | The same, as received: one light time old and limited by data rate |
| Commands | Attitude or rate, throttle, translation, gimbal mode, valves, switches, staging, autopilot targets, antenna pointing | The same, arriving one light time later |
| When no link | Keeps running | Keeps sending, unheard |

Scripts run at 10 Hz. Inputs are latched at a tick, and commands act 10 ms after the end of that 100 ms cycle. Each cycle has a fixed budget of operations. A script that overruns resumes next cycle, and the vehicle carries on with the last command. The effective rate is therefore 10 Hz with 110 ms of delay, enough for guidance but not for an unstable rocket's inner loop, which stays with GNC-M5. A time-tagged command runs at its exact time to 1 µs. Scripts can wait for a time or a condition. A waiting script doesn't hold the vehicle in Live, because the condition becomes an event.

Every value a script reads carries a unit, a valid range and the time it was measured. The simulation adds nothing to what then goes wrong:

| Case | What happens |
|---|---|
| Old value | The script gets it, with its age. Values older than the limit set for that input (2 s by default, Tuned) are flagged. Checking the flag is up to the script. |
| Division by zero, not a number, or a number outside the declared range | The script stops. The vehicle keeps the last commands, so an engine that is burning keeps burning, until the crew, the ground or different backup software takes over. Every computer running the same version stops together. |
| The two ends of an interface declare different units | The number crosses unchanged and is wrong by the real factor, such as 4.448. The interface list shows both units to a player who looks. |

Scripts can't read truth, another vehicle's state without a link or tracking, or a hidden fault. With the "perfect navigation" assist on, the estimate equals truth and the uncertainty is zero. The scripting language is the architecture team's choice.

## 4. Behavior under time warp

| Regime | Rotation and control | Navigation | Communication |
|---|---|---|---|
| Live, Fast | All models at the rates in [section 3.1](#31-conventions) | Filter at 1 Hz, slow states on the 60 s grid | Budget at 1 Hz |
| Coast | Declared modes, GNC-M8 | 60 s grid near a body, hourly in cruise | Contact windows and rate changes found as events. Data moved is rate times time. |
| Campaign | Momentum ledger per orbit | Steady-state $P$ per tracking plan, with $\mathbf e$ drawn from it | Average data per day per link |

**Entering Coast.** Allowed when the rate is within 0.01°/s of the declared mode's, all thruster commands are finished, and 03's slosh and bending have settled. The residual $\mathbf H-\mathbf H_{mode}$ goes into the wheels if they have room. Without wheels it becomes the starting state of the deadband cycle. Nothing is discarded.

**Leaving Coast.** $q$ comes from the mode, wheel momentum from the ledger, and $\mathbf H=R(I\boldsymbol\omega_{mode}+\mathbf h_{int})$ plus the deadband residual.

**Same chance at any speed.** Slow error states are updated on the same grid in every regime, with draws keyed by grid time. Live adds sensor noise to displayed readings but never feeds it back into the slow states while coasting. During powered flight the vehicle is in Live in any case. Changing warp can't change a navigation error.

**Events raised:** wheel momentum at 80%, attitude propellant at reserve, cone angle at 5° for a spinner, link lost or gained, conjunction start and end, time-tagged command, script condition met, position uncertainty above the corridor for the next maneuver.

## 5. Inputs and outputs

| Packet | Read | Written |
|---|---|---|
| ENV | Gravity gradient, Sun direction and flux, magnetic field, Kp and flare class, air data, blackout loss | |
| MASS | Everything | |
| FORCE | All sources, for torque | Solar pressure, thruster commands resolved into on-times (02 returns the force) |
| POWER | Bus state | Wheels, gyros, radios, computers |
| HEAT | | Actuator, transmitter and dissipation heat |
| HEALTH | Jet, wheel, sensor, antenna and computer faults | Use counters for [section 7](#7-limits-handed-to-the-failure-model) |
| COMMAND | Pilot, script, ground | Autopilot and guidance commands |
| **NAV** (proposed) | | Estimated state, its covariance diagonal, time of last fix, sensor status |
| **LINK** (proposed) | | Per link: up or down, rate, margin, light time, next window, data in each queue |

The last two are not in the foundations' packet list and are requested as additions.

## 6. Computing cost

| Model | State, 64-bit values | Operations per step | Longest step |
|---|---|---|---|
| M1, M2 rotation | 7 | 500 per substep | 10 ms |
| M3 actuators | 1 per wheel, 4 per gyro cluster, 2 per jet (gimbals are in 02) | 400 for 16 jets, 200 for a gyro cluster | 10 ms |
| M4 disturbances | 0 | 150 | 1 s (10 ms in aerodynamic flight, by 04) |
| M5 autopilot | 6 | 150 | 10 ms |
| M6 margins | 0 | 1,200,000 per update | 1 s, focused vehicle only |
| M8 declared modes | 10 | 5,000 per orbit, 20 per pulse | one orbit or 1,000 pulses |
| M9 PEG | 16 | 3,000 per pass | 2 s |
| M10 lunar landing | 8 | 300 | 2 s |
| M11 convex landing | 330 (last plan) | 4 million per solve, about 50 million at ignition | 1 s, spread over 50 ticks |
| M11 backup law | 3 | 20,000 per solve | 1 s, then 0.5 s when lit |
| M12 entry | 5 | 100,000 per cycle | 1 s |
| M14, M15 navigation | 135 | 20,000 plus 700 per measurement | 1 s |
| M16, M17 link | 10 per link | 300 per link | 1 s |

A focused vehicle in Live costs about 0.15 Mflop/s for rotation and control, 0.03 for navigation, 1.2 for the margin panel and 8 while running convex landing guidance. Four at once stay below 40 Mflop/s. A background vehicle in Coast carries about 160 values and costs under 1,000 operations per simulated minute. Its navigation drops to six states (position and velocity) with fixed attitude error.

Everything here uses fixed iteration counts. The functions needed from the shared math library are sine, cosine, arccosine, two-argument arctangent, exponential and logarithm.

## 7. Limits handed to the failure model

| Quantity | Limit | What 10 does with it |
|---|---|---|
| `thruster_pulses` per jet | Rated cycle count from 02 | Valve leak or stuck-closed risk |
| `gimbal_travel` (rad, summed) | Rated travel | Actuator wear |
| `gimbal_saturation_time` at $\delta_{max}$ | 0.5 s in atmosphere | Loss-of-control warning |
| `wheel_revolutions` and `wheel_zero_crossings` | Rated life | Bearing friction, then seizure |
| `cmg_bearing_load` = $h_0\dot\delta$ (N m) | Rated torque | Spin-bearing failure, as on the Station's CMG 1 (unconfirmed detail) |
| `momentum_fraction` | 1.0 | Loss of attitude control event |
| `body_rate` | Limit from 03 at the outermost part, 07 for crew | Structural or crew load |
| `gain_margin`, `phase_margin` | 0 dB, 0° | Divergence. Loads go to 03 through the real motion. |
| `nav_sigma_position` against corridor width | 1.0 | Mission-rule abort offer, not a failure |
| `link_silence` | 14 days, or player's value | Command-loss safe mode |
| `docking_contact_state` | Limits in [section 3.8](#38-gnc-m7-hand-flying) | Passed to 09 |

## 8. Validation

The script is [checks/check_05_gnc.py](checks/check_05_gnc.py). It also reproduces the worked examples in section 3 and holds the inputs of the vehicles we invented for them. It makes 35 comparisons in about 20 seconds. 33 meet their tolerance and 2 miss.

### Checked

| Case | What | Computed | Reference | Result |
|---|---|---|---|---|
| GNC-V1 | Tumbling body, 600 s at 10 ms | Worst rate error 1.7 × 10⁻⁸. Energy drift 4 × 10⁻¹². | Jacobi elliptic functions. 10⁻⁶ and 10⁻⁹. | Pass, pass |
| GNC-V2 | Jet damping over a 100 s burn | 0.0390155 rad/s | Closed form, 0.0001% | Pass |
| GNC-V3a | Cone angle after 300 s with energy loss | 46.8323° | Closed form, 0.01% | Pass |
| GNC-V3b | Explorer 3, cone from 10° to 60° | 3.2 days | About 7 days [1], 50% | **Miss**, 55% |
| GNC-V4 | Gravity-gradient swing period | 3,401.0 s | 3,400.8 s, small-angle formula, 0.1% | Pass |
| GNC-V5a | Attitude hold with jets, no disturbance | 5.948 kg/day | 5.948 kg/day, formula, 0.5% | Pass |
| GNC-V5b | The same against 0.5 N m | 9.256 kg/day | 9.255 kg/day, formula, 0.5% | Pass |
| GNC-V6 | Gain rise that makes the sampled loop unstable | 7.375 dB | 7.373 dB, the panel's margin, 0.3 dB | Pass |
| GNC-V7a | PEG thrust integrals, three phases | Worst error 1.7 × 10⁻¹⁰ | Numerical quadrature, 10⁻⁶ | Pass |
| GNC-V7b | Apollo 11 S-IVB first burn | 146.7 s | 147.13 s [22], 2% | Pass, 0.3% |
| GNC-V7c | Its miss at cutoff | 0.04 m, 0.002 m/s | Own limits, 10 m and 0.1 m/s | Pass, pass |
| GNC-V8a | Lunar module ascent, burn time | 435.05 s | 435 s [19], 2% | Pass, 0.01% |
| GNC-V8b | Its velocity change | 1,849.6 m/s | 1,845.9 m/s [19], 1% | Pass, 0.2% |
| GNC-V8c | Its mass at insertion | 2,660 kg | 2,689 kg [22], 2% | Pass, 1.1% |
| GNC-V9a | Apollo 11 descent plan, altitude at 4:18 | 12,474 m | 11,948 m [20], 5% | Pass, 4.4% |
| GNC-V9b | Speed at 4:18 | 945.2 m/s | 934.2 m/s [20], 1% | **Miss**, 1.2% |
| GNC-V9c | Time of high gate | 514 s | 506 s [20], 2% | Pass, 1.6% |
| GNC-V9d | Time of touchdown | 717.7 s | 714 s [20], 2% | Pass, 0.5% |
| GNC-V9e | Velocity change to touchdown | 2,064.9 m/s | 2,065.0 m/s [19], 1%. Read from a poorly scanned column. | Pass, 0.01% |
| GNC-V10a | Mars landing, best flight time | 77.2 s | 78.4 s [23], 5% | Pass, 1.6% |
| GNC-V10b | Closed loop, engines 3% weak | 2 mm, 0 m/s | Own limits, 1 m and 0.5 m/s | Pass, pass |
| GNC-V11 | Entry guidance, worst of seven cases | 1.13 km | Own limit, 2 km | Pass |
| GNC-V12 | Linear relative motion, 1 km, quarter orbit | 0.54 m | Two exact orbits, own limit 1 m | Pass |
| GNC-V13 | Honesty of the navigation error, 3,000 runs | 14.95 | 15, statistical ideal, 2% | Pass |
| GNC-V14 | Pulsar navigation after one day, 3 σ | 22.5 km | Under 30 km [14] | Pass |
| GNC-V15 | Delta-DOR error at 1 au | 269 m | 281 m [12], 5% | Pass, 4.2% |
| GNC-V16a | Voyager 2 link, path loss | 308.183 dB | 308.19 dB [15], 0.05 dB | Pass |
| GNC-V16b | Noise density | −185.352 dBm/Hz | −185.35 dBm/Hz [15], 0.05 dB | Pass |
| GNC-V16c | Margin at 160 bit/s | 13.5 dB | 13.3 dB [15], 0.5 dB | Pass, 0.2 dB |
| GNC-V17 | Laser link at 226 million km | 24.7 Mbit/s | 25 Mbit/s [17], 5% | Pass, 1.1% |
| GNC-V18 | Station pitch angle with no net torque | 7.71° | 7.5° [21], 5% | Pass, 2.8% |
| GNC-V19 | Backup landing law, worst of five cases | 1.6 m/s | Own limit, 2 m/s | Pass |

### Targets for the real implementation

| Case | What | Reference and tolerance |
|---|---|---|
| GNC-V20 | Explorer 1 with flexible antennas | 60° cone within one orbit [1], from a first cone of 0.1 to 5° |
| GNC-V21 | Apollo 11 landing as flown, with the crew's long hover | Mass at landing 16,153 lb [22], within 2% of the propellant load |
| GNC-V22 | Station attitude held for one day on gyros alone | Momentum stays under 19,040 N m s [2] |
| GNC-V23 | Mars Science Laboratory entry from its real state and winds | Miss at the parachute point about 2.4 km (unconfirmed), within a factor of 2 |
| GNC-V24 | [Booster recovery](missions/booster-recovery.md) flown with GNC-M11 | Last part of the landing burn, from 50 m/s, 6.6 to 7.4 s, within 10% |
| GNC-V25 | Automated docking, 1,000 runs with navigation errors | 99% inside the contact limits of the docking standard [6] |
| GNC-V26 | Attitude propellant over 10 days, Coast against Live | 0.1%, as in the foundations |
| GNC-V27 | Navigation error over 10 days at any mix of warp factors | Identical to the last bit |
| GNC-V28 | PEG and GNC-M11 on every supported processor | Identical to the last bit |
| GNC-V29 | Voyager 1 at 160 bit/s from beyond 120 au, as it still flies (unconfirmed) | Link holds to a 70 m antenna |
| GNC-V30 | Halo orbit and geostationary station-keeping for a year | Stays in the box. Geostationary cost 41 to 51 m/s. |
| GNC-V31 | Stability margins against full flight with slosh, bending and wind | Same first unstable mode, gain margin within 1 dB |
| GNC-V32 | Artemis I style skip entry with ±20% density | Miss at parachute opening under 5 km, own limit |

### What the misses mean

**Explorer 3 took twice as long as the model says.** The dissipation was fitted to the first doubling of its cone. The rest of its flight suggests that real whip antennas lose less energy at large cone angles than a constant quality factor predicts. The model gets the outcome right and the time good to about a factor of two. A better law needs measurements for each structure, which we didn't find.

**The lunar module is 1.2% too fast at 4:18.** By then the simulated velocity change is 1.8% below the plan, so the plan assumed a little more thrust than the 92.7% of rated that [4] gives and we used. Reference [19] quotes 92.5 to 95.5%. We didn't raise ours to fit. The error is gone by high gate, because the guidance solves for its target again.

### How strong the evidence is

V1 to V6, V7a, V12 and V13 compare with exact mathematics, and V10b, V11 and V19 with limits that we set ourselves, so they show that the methods work and not that they match history. In V8 the engine's specific impulse (310 s) is unconfirmed, and it largely sets the burn time. In V9 the approach targets in GNC-M10 are Tuned. Changing them by 30 to 40% moves touchdown by −4 to +8 s, inside the tolerance. The descent also reaches 512 ft at 632 s, where the plan has 606 s. In V14 the process noise is our choice. The strongest tests are V7b, V9c, V16c and V17.

## 9. Uncertain or speculative

Nothing here is speculative physics. These parts are uncertain:

- **Quality factors** for energy dissipation (GNC-M2) span a factor of 500 between vehicles, and only one row rests on flight data.
- **Handling ratings** (GNC-M7) turn task error into a score by thresholds of our own. A real rating is a pilot's opinion.
- **Laser links** (GNC-M16) are scaled from one flown terminal. The farthest result we read was at 390 million km.
- **Pulsar navigation** has been shown only in low Earth orbit. Its accuracy in deep space should be similar, but that is an extrapolation.
- **Skip-entry guidance** (GNC-M12) and **halo station-keeping** (GNC-M13) are standard methods that the check script doesn't run.
- **Values marked (unconfirmed)** couldn't be read in a source while this was written, because the allowance for opening pages ran out. The main ones are the inertial unit grades, the lunar module's specific impulses and rate limits, Doppler noise, coding thresholds, atmospheric losses and the Mars Science Laboratory miss.

## 10. Questions for other teams

- **GNC-Q1 (foundations).** Please add NAV and LINK to the packet list, as in [section 5](#5-inputs-and-outputs). Every guidance law, script and map display needs both.
- **GNC-Q2 (01).** Who owns the solar-pressure force and its center of pressure? We compute the torque and would rather take both from one place.
- **GNC-Q3 (02).** Can each jet carry a minimum on-time, and each engine a start delay with its spread? Ignition of a landing burn needs the second.
- **GNC-Q4 (04).** LOAD carries the slope of normal force by segment. Can it also carry the total moment slope $M_\alpha$ about the current center of mass, once a second, for the stability panel?
- **GNC-Q5 (08).** Can ENV carry the flare's X-ray flux, and a scatter term for radio passing near the Sun that grows with solar activity? We use fixed angles.
- **GNC-Q6 (07).** What rotation rate and stick workload limits apply to a pilot after months in weightlessness?
- **GNC-Q7 (12).** Above 0.01 $c$, do you supply light time, frequency shift and clock rate, or should we?
- **GNC-Q8 (14).** The error of a map before landing starts at 100 m. Does an orbital survey reduce it in steps or continuously?
- **GNC-Q9 (architecture).** How many operations may a script use per 100 ms cycle? Is an interior-point solver written in-house acceptable, so that it repeats to the last bit?

Answers to questions we were asked:

| Question | Answer |
|---|---|
| ORB-Q3 | Yes, station-keeping laws are in GNC-M13. |
| ORB-Q4 | 0.01 m/s² is acceptable. Low thrust in Coast uses the Thrust-pointing mode. |
| AER-Q1 | Yes, blackout loss belongs in ENV. |
| AER-Q4 | Yes, with a longer prediction (GNC-M12). It is untested so far. |
| STR-Q3 | Yes, the stability panel includes the moment of the shifted slosh weight. |
| CRW-Q8 | Only on what a crew member gives the autopilot ([GNC-M7](#38-gnc-m7-hand-flying)). |
| SWX-Q3 | Yes to both (GNC-M15 and M16). |
| SRF-Q7 | The spreads are at the end of GNC-M11, and dust blinds sensors as in GNC-M15. |
| FLR-Q8 | Yes, every script input carries unit, range and age (GNC-M18). |
| PRE-Q7 | The queues and their delays are in GNC-M17 and in the LINK packet. |

## 11. Sources

Read or seen in search results while this was written. "Search result" means that the page itself wasn't opened.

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
