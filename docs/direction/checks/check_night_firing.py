#!/usr/bin/env python3
"""Arithmetic behind docs/direction/scenes/night-engine-firing.md.

Evidence for the direction, not game code. Physical values here are
provisional: docs/simulation/02-propulsion.md (PRP-M21 to M23) and
docs/simulation/missions/first-static-firing.md own them once they land.
Run: python3 docs/direction/checks/check_night_firing.py
"""
import math

G = 1.2            # ratio of specific heats of the exhaust (assumed)
PC = 20e5          # chamber pressure, Pa (about 20 bar)
PA = 101325.0      # sea-level pressure, Pa
THRUST = 93e3      # N
UE = 2000.0        # exhaust speed, m/s (about 205 s sea-level specific impulse)
ETA = 0.005        # acoustic efficiency, simulation STR-M11
T_AIR = 288.15     # K, 15 C
POS = {"A close": 60.0, "B bunker": 150.0, "C observation": 1000.0}


def area_ratio(m, g=G):
    return (1 / m) * ((2 / (g + 1)) * (1 + (g - 1) / 2 * m * m)) ** ((g + 1) / (2 * (g - 1)))


def mach_for_area(eps, g=G):
    lo, hi = 1.0001, 8.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if area_ratio(mid, g) < eps:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def p_ratio(m, g=G):
    return (1 + (g - 1) / 2 * m * m) ** (-g / (g - 1))


print("Nozzle exit, gamma %.2f, chamber %.0f bar" % (G, PC / 1e5))
for eps in (3.6, 4.0):
    me = mach_for_area(eps)
    pe = PC * p_ratio(me)
    # fully expanded jet Mach number and Prandtl-Pack first cell length
    mj = math.sqrt(2 / (G - 1) * ((PC / PA) ** ((G - 1) / G) - 1))
    dj_over_de = math.sqrt(area_ratio(mj) / eps)
    cell = 1.306 * math.sqrt(mj * mj - 1) * dj_over_de
    print("  area ratio %.1f: exit Mach %.2f, exit pressure %.2f bar (%.2f of ambient), "
          "shock cell about %.1f exit diameters, so about %.0f cells in a 9-diameter free jet"
          % (eps, me, pe / 1e5, pe / PA, cell, 9 / cell))

c = math.sqrt(1.4 * 287.05 * T_AIR)
print("\nSound speed at 15 C: %.1f m/s" % c)
w = 0.5 * ETA * THRUST * UE
lw = 10 * math.log10(w / 1e-12)
print("Sound power %.0f kW, level %.1f dB re 1 pW" % (w / 1e3, lw))
for name, r in POS.items():
    lp = lw - 10 * math.log10(4 * math.pi * r * r) + 3.0
    print("  %-14s %5.0f m: sound arrives %.2f s after the light, about %.0f dB before air absorption"
          % (name, r, r / c, lp))

print("\nAir absorption over 1,000 m, 15 C, 60 percent humidity (ISO 9613-1, rounded):")
for f, a in ((63, 0.1), (125, 0.4), (250, 1.1), (500, 2.2), (1000, 4.1), (2000, 9.0), (4000, 27), (8000, 85)):
    print("  %5d Hz: %5.1f dB" % (f, a))

print("\nFraming, 16:9, vertical field of view given")
for name, r, fov in (("A close", 60.0, 40.0), ("B bunker", 150.0, 20.0), ("C observation", 1000.0, 10.0)):
    h = 2 * r * math.tan(math.radians(fov / 2))
    print("  %-14s %5.0f m, %4.1f degrees: frame is %.0f m tall, a 12 m stand fills %.0f percent of it"
          % (name, r, fov, h, 100 * 12 / h))

print("\nExposure: a flame patch of luminance L and projected area S gives E = L*S/r^2 lux")
for label, lum in (("alcohol flame, low", 3e3), ("alcohol flame, high", 3e4), ("kerosene flame", 5e5)):
    area = 12.0  # m^2 of flame and lit steam seen from the side (assumed)
    print("  %-20s %8.0f cd/m2:" % (label, lum), end="")
    for r in (10.0, 60.0, 1000.0):
        print("  %7.2f lux at %4.0f m" % (lum * area / r ** 2, r), end="")
    print()
print("  For scale: full Moon about 0.25 lux, starlight about 0.001 lux, a lit work deck 20 to 50 lux.")
