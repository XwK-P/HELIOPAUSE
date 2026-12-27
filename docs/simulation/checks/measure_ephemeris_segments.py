"""How long a Chebyshev segment may be so that 14 coefficients stay close to JPL's DE440 (ORB-M1).

This is evidence for the design, not game code. It needs numpy, spiceypy and one file from JPL:
https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/de440s.bsp

    python measure_ephemeris_segments.py path/to/de440s.bsp

For each body it starts from a segment on the long side and halves it until every segment between 1951 and 2149 keeps
to 0.5 m, measured at 43 times that include both ends, and until no two neighbors differ by more than 1 cm or 1e-5 m/s
where they join. Largest errors are distances in meters, then the largest jumps in place and in speed at a joint.
SPICE takes a time as seconds from J2000 in a double, which rounds it by up to 0.5 microseconds. A planet moves 2 cm in
that, so each place is corrected by the speed times the rounding.
"""
import sys

import numpy as np
import spiceypy as spice
from numpy.polynomial import chebyshev as Ch

DAY, LIMIT, STEP, KICK = 86400., .5, .01, 1e-5
L = np.longdouble
T0, T1 = -17897.5*DAY, 54786.5*DAY                    # 1 January 1951 to 31 December 2149, TDB from J2000
# name, body, center, first segment in days (the length for a Kepler orbit of the same size, where document 01 gave one)
BODIES = [("Sun", 10, 0, 200.), ("Mercury", 1, 0, 12.567), ("Venus", 2, 0, 74.9), ("Earth-Moon barycenter", 3, 0, 121.75),
          ("Mars system", 4, 0, 137.4), ("Jupiter system", 5, 0, 450.), ("Saturn system", 6, 0, 450.), ("Uranus system", 7, 0, 750.),
          ("Neptune system", 8, 0, 1000.), ("Pluto system", 9, 0, 1000.), ("Moon, from that barycenter", 301, 3, 9.107)]
XN = np.cos(np.pi*(np.arange(14)+.5)/14)
XT = np.concatenate([[-1.], np.linspace(-.999, .999, 41), [1.]])
INV = np.linalg.inv(Ch.chebvander(XN, 13))
FIT = Ch.chebvander(XT, 13) @ INV
ENDS = np.array([-1., 1.])
SPEED = np.array([Ch.chebval(ENDS, Ch.chebder(row)) for row in np.eye(14)]).T @ INV


def worst(body, center, days):
    h = L(days)*L(DAY)/2
    mid = L(T0)+h*(2*np.arange(int((T1-T0)/(2*h)))+1)

    def at(x):
        exact = (mid[:, None]+h*x).ravel()
        given = exact.astype(float)
        state = np.array([spice.spkgeo(body, t, "J2000", center)[0] for t in given])*1e3
        return (state[:, :3]+state[:, 3:]*(exact-given).astype(float)[:, None]).reshape(len(mid), len(x), 3)

    nodes = at(XN)
    place, speed = np.einsum("ij,kjc->kic", FIT, nodes), np.einsum("ij,kjc->kic", SPEED, nodes)/float(h)
    jump = lambda ends: np.linalg.norm(ends[1:, 0]-ends[:-1, -1], axis=1).max()
    return np.sqrt(((place-at(XT))**2).sum(2)).max(), jump(place), jump(speed), len(mid)


spice.furnsh(sys.argv[1])
total = 0.
for name, body, center, days in BODIES:
    tried = []
    while True:
        e, step, kick, n = worst(body, center, days)
        tried.append(f"{days:.4g} d {e:.2g} m, joint {step:.2g} m and {kick:.2g} m/s")
        if e <= LIMIT and step <= STEP and kick <= KICK:
            break
        days /= 2
        if days < .1:
            sys.exit(f"{name}: no segment keeps the limits; {tried}")
    mb = 36525/days*3*14*8/1e6
    total += mb
    print(f"{name:27s} {days:7.4g} d, {mb:5.2f} MB per century, {n} segments; {'; '.join(tried)}", flush=True)
print(f"together {total:.1f} MB per century")
