"""Builds planets.bin: where the Sun, the planets and the Moon are from 1951 to 2150, and how they turn.

It fits ORB-M1's Chebyshev series to NASA's DE440 and copies the rotation of the bodies from pck00011. README.md beside
this file describes the format, and how close two runs must come. `cargo xtask fetch oracles/ground` gets NASA's files.

Run: python make_planets.py <repository>/oracles/ground/data <output file> [the committed file, to compare with]
It needs numpy and spiceypy, and takes about ten seconds.
"""
import struct
import sys
from multiprocessing import Pool

import numpy as np
import spiceypy as spice
from numpy.polynomial import chebyshev

DAY = 864_000_000_000  # ticks of 100 ns
FIRST, LAST = -15_463_440_000_000_000, 47_335_536_000_000_000  # 0h TDB on 1 January 1951 and 2150
TERMS = 14
STEP = 2.0**-13  # m, the unit of a coefficient
# Name, number in DE440, what it is measured from, and the days of a segment (ORB-M1).
TABLES = [("sun", 10, 0, 25), ("mercury", 1, 0, 6.3), ("venus", 2, 0, 18.7), ("earth and moon", 3, 0, 15.2), ("mars system", 4, 0, 34.4),
          ("jupiter system", 5, 0, 112.5), ("saturn system", 6, 0, 112.5), ("uranus system", 7, 0, 187.5), ("neptune system", 8, 0, 250),
          ("pluto system", 9, 0, 250), ("moon", 301, 3, 4.55)]
TURNING = [10, 199, 299, 399, 499, 599, 699, 799, 899, 999, 301]


def states(body, center, ticks):
    """m and m/s at whole ticks. SPICE takes seconds in 64 bits, which are up to 0.5 µs off, so the rest is added."""
    given = ticks / 1e7
    rest = (ticks.astype(np.longdouble) / 10**7 - given.astype(np.longdouble)).astype(float)
    s = np.array([spice.spkgeo(body, t, "J2000", center)[0] for t in given]) * 1e3
    s[:, :3] += s[:, 3:] * rest[:, None]
    return s


def value(c, tau, ticks):
    """Place and velocity of segments c[segment, term, axis] at tau[segment, point]."""
    t = chebyshev.chebvander(tau, TERMS - 1)
    slope = np.stack([chebyshev.chebval(tau, chebyshev.chebder(np.eye(TERMS)[k])) if k else 0 * tau for k in range(TERMS)], -1)
    return np.einsum("spk,skx->spx", t, c), np.einsum("spk,skx->spx", slope, c) * 2e7 / ticks


def table(entry):
    """The whole-number coefficients of one body, and how far they are from DE440 and from their neighbors."""
    name, body, center, days = entry
    spice.furnsh(sys.argv[1] + "/de440.bsp")
    ticks = round(days * DAY)
    count = -(-(LAST - FIRST) // ticks)
    starts = FIRST + ticks * np.arange(count, dtype=np.int64)
    # Through the zeros of the first polynomial left out, each moved to the nearest tick.
    zeros = np.cos(np.pi * (np.arange(TERMS)[::-1] + 0.5) / TERMS)
    at = np.round((zeros + 1) / 2 * ticks).astype(np.int64)
    fit = np.linalg.inv(chebyshev.chebvander(2 * at / ticks - 1, TERMS - 1))
    places = states(body, center, (starts[:, None] + at).ravel())[:, :3].reshape(count, TERMS, 3)
    whole = np.rint(np.einsum("kp,spx->skx", fit, places) / STEP).astype(np.int64)
    # Measured on what is written, at places between the zeros and at both ends.
    probe = np.round(np.array([0, 0.004, 0.03, 0.11, 0.21, 0.35, 0.5, 0.63, 0.78, 0.9, 0.97, 0.996, 1]) * ticks).astype(np.int64)
    r, v = value(whole * STEP, np.tile(2 * probe / ticks - 1, (count, 1)), ticks)
    known = states(body, center, (starts[:, None] + probe).ravel()).reshape(count, len(probe), 6)
    worst = lambda x: float(np.sqrt((x**2).sum(-1)).max())
    errors = [worst(r - known[..., :3]), worst(v - known[..., 3:]), worst(r[1:, 0] - r[:-1, -1]), worst(v[1:, 0] - v[:-1, -1])]
    return name, ticks, whole, errors


def pool(name):
    return list(spice.gdpool(name, 0, 500)) if spice.expool(name) else []


def rotation(body):
    """Pole and prime meridian, each as three numbers, and every periodic term that isn't zero."""
    lines = [(pool(f"BODY{body}_{key}") + [0.0] * 3)[:3] for key in ("POLE_RA", "POLE_DEC", "PM")]
    system = body // 100
    size = 1 + int((pool(f"BODY{system}_MAX_PHASE_DEGREE") or [1])[0])
    angles = pool(f"BODY{system}_NUT_PREC_ANGLES")
    sizes = [pool(f"BODY{body}_NUT_PREC_{key}") for key in ("RA", "DEC", "PM")]
    terms = []
    for n in range(max(map(len, sizes))):
        amounts = [s[n] if n < len(s) else 0.0 for s in sizes]
        if any(amounts):
            terms.append((angles[n * size:(n + 1) * size] + [0.0] * 3)[:3] + amounts)
    return sum(lines, []) + sum(terms, []), len(terms)


def main():
    with Pool(4) as workers:
        tables = workers.map(table, TABLES, chunksize=1)
    spice.furnsh(sys.argv[1] + "/pck00011.tpc")
    out = [b"HELIOEPH", struct.pack("<Iqq", 1, FIRST, LAST)]
    body = []
    for name, ticks, whole, errors in tables:
        widths = [int(np.abs(whole[:, k]).max()).bit_length() // 8 + 1 for k in range(TERMS)]
        out.append(struct.pack("<qI14B", ticks, len(whole), *widths))
        numbers = whole.transpose(0, 2, 1).astype("<i8")[..., None].view(np.uint8)  # segment, axis, term, byte
        body.append(np.concatenate([numbers[:, :, k, :w] for k, w in enumerate(widths)], axis=2).tobytes())
        print(f"{name:15} {len(whole):6} segments, from DE440 {errors[0]:.4f} m {errors[1]:.1e} m/s, at joints {errors[2]:.4f} m {errors[3]:.1e} m/s")
    for number in TURNING:
        numbers, terms = rotation(number)
        out.append(struct.pack(f"<I{len(numbers)}d", terms, *numbers))
    data = b"".join(out + body)
    open(sys.argv[2], "wb").write(data)
    print(len(data), "bytes")
    if len(sys.argv) > 3:
        compare(tables, open(sys.argv[3], "rb").read(), len(b"".join(out)), data)


def compare(tables, old, start, new):
    """The largest difference of a coefficient from another file, in steps. The headers must be the same."""
    if len(old) != len(new) or old[:start] != new[:start]:
        sys.exit("The two files have other headers.")
    largest = 0
    for _, _, whole, _ in tables:
        widths = [int(np.abs(whole[:, k]).max()).bit_length() // 8 + 1 for k in range(TERMS)]
        rows = np.frombuffer(old, np.uint8, 3 * len(whole) * sum(widths), start).reshape(len(whole), 3, sum(widths))
        start += rows.size
        for k, w in enumerate(widths):
            low = sum(widths[:k])
            padded = np.repeat(np.where(rows[:, :, low + w - 1 : low + w] > 127, 255, 0).astype(np.uint8), 8, axis=2)
            padded[:, :, :w] = rows[:, :, low : low + w]
            largest = max(largest, int(np.abs(padded.copy().view("<i8")[..., 0] - whole[:, k]).max()))
    print("The largest difference of a coefficient is", largest, "steps")


if __name__ == "__main__":
    main()
