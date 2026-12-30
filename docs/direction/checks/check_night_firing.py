#!/usr/bin/env python3
"""Arithmetic behind docs/direction/scenes/night-engine-firing.md.

This is evidence for the direction, not game code. It takes the simulation's
worked values for the first static firing (docs/simulation/missions/
first-static-firing.md, PRP-M21 to PRP-M23) as inputs and derives the numbers
that only the direction uses: sizes on screen, how many stops each surface sits
under the flame, what the eye has to span, when things happen in the take.

Run:  python3 docs/direction/checks/check_night_firing.py
It prints its results and exits 1 if one of its own cross-checks fails.
"""
import math
import sys

FAILED = []


def check(name, ok, detail=""):
    print(f"  [{'ok' if ok else 'FAIL'}] {name} {detail}")
    if not ok:
        FAILED.append(name)


def stops(a, b):
    """How many stops a is above b."""
    return math.log2(a / b)


# --------------------------------------------------------------------------
# Inputs read from the simulation's worked page. Do not edit here: change the
# simulation and copy the new values.
# --------------------------------------------------------------------------
D_E = 0.480                 # exit diameter, m
GAP = 9 * D_E               # free jet above the deflector, m
CELL = 1.22                 # shock-cell length at steady burn, m
SPOTS = [0.48, 1.70, 2.85, 3.94]    # bright spots below the nozzle, m
I_JET, I_STRIKE = 6900.0, 4400.0    # cd, free jet and impact zone
I_TOTAL = 11300.0           # cd
L_CORE = 3300.0             # cd/m2, average along the free jet's core
L_MANTLE = 1600.0           # cd/m2, added by the burning layer, at most
L_STRIKE = 14000.0          # cd/m2, impact on the deflector
SPOT_OVER_CORE = [2.1, 1.5]  # first and second spot over a jet without cells
GAP_OVER_CORE = 0.5
CLOUD = {3: 320.0, 5: 115.0, 10: 29.0, 20: 7.0}   # cd/m2 at metres from the light
LUX_SIM = {"A": 3.11, "B": 0.489, "C": 0.0093}
I_START_PEAK, I_STOP_PEAK = 38600.0, 92300.0      # cd
I_LEFTOVER = (9700.0, 1300.0)                     # cd at last flow and 3 s later
VISIBILITY = 20000.0        # m
T_AIR = 288.15              # K
DB = {"A": 134.7, "B": 116.7, "C": 106.5, "bunker": 67.6, "bunker open": 97.6}
SKEW = {"A": 9.6, "B": 0.1, "C": 8.5}
SHIMMER = (1e-4, 5e-4)      # rad
# Engine clock, seconds after the ignition command
T_FIRST_FLAME, T_START_PEAK, T_FULL_NOZZLE, T_90 = 0.31, 0.37, 0.60, 1.07
T_OVERSHOOT, T_STEADY = 1.30, 2.0
CUT_TO_STUTTER, CUT_TO_HALF, CUT_TO_SEPARATED = 0.4, 0.9, 1.1
CUT_TO_FLASH, CUT_TO_LAST_FLOW = 2.3, 3.2

# The direction's own choices
POS = {"A": (60.0, 60.0), "B": (150.0, 120.0), "C": (1000.0, 75.0)}   # m, degrees
STAND_HEIGHT = 12.0         # m, the build thread's layout
LAMP_LUX = (20.0, 50.0)     # on the working levels
STARLIGHT_LUX = 0.002
SKY_NIGHT = 2e-4            # cd/m2, a dark site
RHO_STEEL, RHO_GROUND = 0.25, 0.20
PLUME_HEIGHT = 2.5          # m, mean height of the light above the ground
LENS = {"S1 jet, A": ("A", 10.0), "S2 key light, A": ("A", 26.0), "S3 lantern, C": ("C", 10.0)}
ROWS = 1080

print("1. Delays")
c = 20.05 * math.sqrt(T_AIR)
delay = {k: d / c for k, (d, _) in POS.items()}
print(f"  speed of sound {c:.1f} m/s")
for k in POS:
    print(f"  {k}: {delay[k]:.3f} s")
check("delays match the worked page", abs(delay["A"] - 0.176) < 0.002 and abs(delay["C"] - 2.938) < 0.005)

print("\n2. The jet")
print(f"  free jet {GAP:.2f} m, cell {CELL / D_E:.2f} exit diameters")
clear = [s for s in SPOTS if GAP - s > 0.5]
print(f"  spots in the gap: {len(SPOTS)}; standing clear of the impact glare: {len(clear)}")
print(f"  last spot sits {GAP - SPOTS[-1]:.2f} m above the deflector")
for i, s in enumerate(SPOT_OVER_CORE):
    shown = (L_CORE * s + L_MANTLE) / (L_CORE * GAP_OVER_CORE + L_MANTLE)
    print(f"  spot {i + 1} over the gap after it, as seen with the burning layer: {shown:.1f} times, {math.log2(shown):.1f} stops")
check("four spots, three clear", len(SPOTS) == 4 and len(clear) == 3)

print("\n3. Light on a card facing the engine")
for k, (d, _) in POS.items():
    e = I_TOTAL / d ** 2 * math.exp(-3.9 * d / VISIBILITY)
    print(f"  {k}: {e:.4g} lux here, {LUX_SIM[k]} on the worked page, {e / STARLIGHT_LUX:.0f} times starlight")
    check(f"lux at {k} within 10% of the worked page", abs(e / LUX_SIM[k] - 1) < 0.10)

print("\n4. How bright each thing is, and how far under the jet")
gap_seen = L_CORE * GAP_OVER_CORE + L_MANTLE
spot_seen = L_CORE * SPOT_OVER_CORE[0] + L_MANTLE
ladder = [
    ("impact on the deflector", L_STRIKE),
    ("first bright spot, with its burning layer", spot_seen),
    ("jet core, average", L_CORE),
    ("jet between spots, with its burning layer", gap_seen),
]
for dist, lum in CLOUD.items():
    ladder.append((f"white cloud {dist} m from the light", lum))
for dist in (3, 5, 10):
    ladder.append((f"steel facing the fire at {dist} m", RHO_STEEL * I_TOTAL / dist ** 2 / math.pi))
for lux in LAMP_LUX:
    ladder.append((f"steel under a work lamp, {lux:.0f} lux", RHO_STEEL * lux / math.pi))
for dist in (10, 30, 100):
    cosine = PLUME_HEIGHT / math.hypot(PLUME_HEIGHT, dist)
    ladder.append((f"flat ground {dist} m from the fire", RHO_GROUND * I_TOTAL * cosine / (dist ** 2 + PLUME_HEIGHT ** 2) / math.pi))
ladder.append(("night sky", SKY_NIGHT))
ladder.append(("starlit ground", RHO_GROUND * STARLIGHT_LUX / math.pi))
for name, lum in ladder:
    print(f"  {name:44s} {lum:10.3g} cd/m2  {stops(L_CORE, lum):+6.1f} stops under the core")
span = stops(spot_seen, RHO_STEEL * I_TOTAL / 100 / math.pi)
print(f"  first spot down to steel at 10 m: {span:.1f} stops must show in one frame at A")

print("\n5. The fire against the lamps")
for lux in LAMP_LUX:
    print(f"  the fire gives {lux:.0f} lux on a facing surface at {math.sqrt(I_TOTAL / lux):.0f} m")
print(f"  a bare 150 W bulb (about 220 cd over a 6.5 cm globe) is {220 / (math.pi * 0.0325 ** 2):.3g} cd/m2,")
print(f"  {220 / (math.pi * 0.0325 ** 2) / L_CORE:.0f} times the jet's core: lamps stay the brightest points")

print("\n6. Sizes on a 1080-row frame")
for name, (where, fov) in LENS.items():
    d = POS[where][0]
    per_px = 2 * d * math.tan(math.radians(fov / 2)) / ROWS
    rad_px = math.radians(fov) / ROWS
    print(f"  {name} ({fov:.0f} degrees tall): {per_px * 100:.1f} cm per pixel")
    print(f"    jet {D_E / per_px:.0f} px wide, cell {CELL / per_px:.0f} px, free jet {GAP / per_px:.0f} px, stand {STAND_HEIGHT / per_px / ROWS * 100:.0f}% of frame height")
    print(f"    cloud lit above 8 cd/m2 reaches {20 / per_px:.0f} px from the fire")
    print(f"    shimmer {SHIMMER[0] / rad_px:.1f} to {SHIMMER[1] / rad_px:.1f} px")
    for mag in (0, 3, 5):
        e_star = 2.0e-6 * 10 ** (-0.4 * mag)
        print(f"    star of magnitude {mag} in one pixel: {e_star / rad_px ** 2:.3g} cd/m2")

print("\n7. What the eye has to do")
lamp_scene = RHO_STEEL * 30 / math.pi
fire_scene = 230.0      # mid-grey in mainstage at A, see the sheet, 4.8
print(f"  lamp-lit steel {lamp_scene:.2g} cd/m2 before, mid-grey about {fire_scene:.0f} cd/m2 in mainstage")
down = stops(fire_scene, lamp_scene)
fast, slow_rate = 3.0, 1 / 4.0
print(f"  {down:.1f} stops to come back: {1.5 + (down - fast) / slow_rate:.0f} s with 3 stops in 1.5 s, then 1 stop per 4 s")
print(f"  start peak over steady {stops(I_START_PEAK, I_TOTAL):.1f} stops, shutdown flash {stops(I_STOP_PEAK, I_TOTAL):.1f} stops")
print(f"  leftover flame {stops(I_TOTAL, I_LEFTOVER[0]):.1f} then {stops(I_TOTAL, I_LEFTOVER[1]):.1f} stops under steady")
print(f"  at C the fire adds {LUX_SIM['C']:.3f} lux at the eye, {LUX_SIM['C'] / STARLIGHT_LUX:.0f} times starlight, 1/{0.25 / LUX_SIM['C']:.0f} of full moonlight")

print("\n8. Sound")
for k in ("A", "B", "C", "bunker", "bunker open"):
    print(f"  {k:12s} {DB[k]:6.1f} dB  {20e-6 * 10 ** (DB[k] / 20):8.3g} Pa rms")
print(f"  A to C: {DB['A'] - DB['C']:.1f} dB, of which spreading {20 * math.log10(POS['C'][0] / POS['A'][0]):.1f} dB")
print(f"  crackle (skewness of the pressure's rate of change): {SKEW}")
NIGHT_DB = 30.0
print(f"  night at about {NIGHT_DB:.0f} dB: the roar stands {DB['A'] - NIGHT_DB:.0f} dB over it at A and {DB['C'] - NIGHT_DB:.0f} dB at C")

print("\n9. The take, in clip seconds (command at 3.0, cutoff at 17.0)")
T0, CUT = 3.0, 17.0
events = [
    ("igniter", T0),
    ("first flame, 'Ignition.'", T0 + T_FIRST_FLAME),
    ("start peak of light", T0 + T_START_PEAK),
    ("nozzle full, orange clears", T0 + T_FULL_NOZZLE),
    ("90% pressure, 'Mainstage.'", T0 + T_90),
    ("overshoot", T0 + T_OVERSHOOT),
    ("steady", T0 + T_STEADY),
    ("first sound at C", T0 + T_FIRST_FLAME + delay["C"]),
    ("cutoff, 'Shutdown.'", CUT),
    ("stutter returns", CUT + CUT_TO_STUTTER),
    ("half pressure", CUT + CUT_TO_HALF),
    ("flow leaves the nozzle wall, jet turns orange", CUT + CUT_TO_SEPARATED),
    ("orange flash", CUT + CUT_TO_FLASH),
    ("last flow", CUT + CUT_TO_LAST_FLOW),
    ("silence at A", CUT + CUT_TO_LAST_FLOW + delay["A"]),
    ("silence at C, if the camera had stayed", CUT + CUT_TO_LAST_FLOW + delay["C"]),
]
for name, t in sorted(events, key=lambda e: e[1]):
    print(f"  {t:6.2f} s  {name}")
push = POS["C"][0] - POS["A"][0]
print(f"  the push covers {push:.0f} m in 3 s, {push / 3:.0f} m/s on average, and the delay falls by {delay['C'] - delay['A']:.2f} s")
check("the roar reaches C before the push starts", T0 + T_FIRST_FLAME + delay["C"] < 8.0)
check("the push happens in steady burn at both ends", T0 + T_STEADY + delay["C"] < 8.0 and CUT > 11.0)

print()
if FAILED:
    print("FAILED:", ", ".join(FAILED))
    sys.exit(1)
print("All cross-checks pass.")
