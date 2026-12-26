"""Make the reference data of the 120 AU probe from NASA's files, with NASA's own SPICE toolkit.

    cargo xtask fetch oracles/ground
    pip install numpy==2.5.5 scipy==1.18.1 spiceypy==8.4.0
    python3 -I oracles/ground/make.py

It writes the tables beside it, which the tests in conformance/ground read. README.md says what is in them.
Nothing here is game code, and it shares no code with the game or with docs/simulation/checks.
"""
import pathlib
import random

import numpy as np
import spiceypy as spice
from scipy.integrate._ivp import dop853_coefficients as dop

HERE = pathlib.Path(__file__).resolve().parent
TICKS = 10_000_000  # in a second
DAY = 86_400
C = 299_792_458.0
AU = 149_597_870_700.0
FLUX = 1361.0  # W/m² at 1 au

# Name in the tests, number in DE440, GM in m³/s² from docs/simulation/reference/constants.md, its axes in pck00011.
BODIES = [
    ("sun", 10, 132_712_440_041.279e9, "SUN"),
    ("mercury", 199, 22_031.868551e9, "MERCURY"),
    ("venus", 299, 324_858.592e9, "VENUS"),
    ("earth", 399, 398_600.435507e9, "EARTH"),
    ("moon", 301, 4_902.800118e9, "MOON"),
    ("mars system", 4, 42_828.375816e9, "MARS"),
    ("jupiter system", 5, 126_712_764.1e9, "JUPITER"),
    ("saturn system", 6, 37_940_584.8418e9, "SATURN"),
    ("uranus system", 7, 5_794_556.4e9, "URANUS"),
    ("neptune system", 8, 6_836_527.10058e9, "NEPTUNE"),
    ("pluto system", 9, 975.5e9, "PLUTO"),
]


def midnight(date):
    """TDB seconds since J2000 of 0h TDB on a date such as 1981-01-01."""
    return round(spice.str2et(f"{date} 00:00:00 TDB"))


def where(number, t, center=0):
    """Position in meters along the ICRF axes."""
    return spice.spkgps(number, t, "J2000", center)[0] * 1e3


def write(name, about, columns, rows):
    lines = [f"# {line}" for line in about] + [",".join(columns)] + [",".join(str(cell) for cell in row) for row in rows]
    (HERE / name).write_text("\n".join(lines) + "\n")
    print(f"{name}: {len(rows)} rows")


# ---------------------------------------------------------------- the sky

def planets(rng):
    """Every body at one random instant in each of 150 equal parts of the campaign, so no part of it is left out, and at its ends.

    A fitted curve is worst at the ends of its segments, and we don't know where the game's begin. So add 400 instants
    close together over one stretch as long as ORB-M1's segment for the body, in whole days. The Earth has that of the
    Earth-Moon barycenter.
    """
    first, last, rows = midnight("1951-01-01"), midnight("2150-01-01"), []
    parts = np.linspace(first, last, 151)
    stretches = {"sun": 50, "mercury": 13, "venus": 38, "earth": 31, "moon": 10, "mars system": 69, "jupiter system": 225,
                 "saturn system": 225, "uranus system": 375, "neptune system": 500, "pluto system": 500}
    for name, number, _, _ in BODIES:
        times = {rng.randrange(int(a), int(b)) for a, b in zip(parts, parts[1:])} | {first, 0, last}
        long = stretches[name] * DAY
        start = rng.randrange(first, last - long)
        times |= {start + n * long // 399 for n in range(400)}
        for t in sorted(times):
            rows.append((name, t * TICKS, *(repr(round(float(x), 3)) for x in where(number, t))))
    write("planets.csv", ["Positions in DE440 from the Solar System's barycenter, read with SPICE. Meters along the ICRF axes."],
          ["body", "ticks", "x", "y", "z"], rows)


def axes(rng):
    first, last, rows = midnight("1951-01-01"), midnight("2150-01-01"), []
    for name, _, _, fixed in BODIES:
        for a in range(25):
            t = rng.randrange(first + a * (last - first) // 25, first + (a + 1) * (last - first) // 25)
            turned = spice.pxform("J2000", f"IAU_{fixed}", t)  # its rows are the body's axes along the ICRF axes
            rows.append((name.removesuffix(" system"), t * TICKS, *(repr(float(v)) for v in turned.flat)))
    write("axes.csv", ["Axes that turn with each body, from pck00011 with SPICE. The first goes through the prime meridian, the third is the pole.",
                       "ax, ay, az are the first axis along the ICRF axes, then come the second and the third."],
          ["body", "ticks", "ax", "ay", "az", "bx", "by", "bz", "cx", "cy", "cz"], rows)


# ---------------------------------------------------------------- dates

def in_utc(year, month, day, hour, minute, second, thousandths):
    """A date as text, and the same instant in ticks.

    SPICE gives seconds since J2000 as a double, which holds them only to about 1 µs in 2149. So count whole ticks
    ourselves and take from SPICE only the difference between TDB and UTC, about a minute.
    """
    text = f"{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{thousandths:03}Z"
    et = spice.str2et(text.removesuffix("Z"))
    days = (np.datetime64(f"{year:04}-{month:02}-{day:02}") - np.datetime64("2000-01-01")).astype(int)
    count = (int(days) * DAY - DAY // 2 + hour * 3600 + minute * 60 + second) * TICKS + thousandths * TICKS // 1000
    # Within a leap second this count is one more than SPICE's, whose offset has not changed yet.
    ticks = count + round(spice.deltet(et, "ET") * TICKS)
    if second == 60:
        ticks = count + round(spice.deltet(et - 1, "ET") * TICKS)
    assert abs(ticks / TICKS - et) < 2e-6, (text, ticks, et)
    return text, ticks


def dates(rng):
    steps = spice.gdpool("DELTET/DELTA_AT", 0, 100)[1::2]  # the first instant after each leap second
    rows = []
    for step in steps:
        after = np.datetime64("2000-01-01T12") + np.timedelta64(round(step), "s")
        y, m, d = map(int, str(after)[:10].split("-"))
        ly, lm, ld = map(int, str(after - np.timedelta64(1, "s"))[:10].split("-"))
        rows.append(in_utc(y, m, d, 0, 0, 0, 0))
        if step != steps[0]:  # there was no leap second before 1972
            rows += [in_utc(ly, lm, ld, 23, 59, 59, 999), in_utc(ly, lm, ld, 23, 59, 60, rng.randrange(1000))]
    for _ in range(100):
        rows.append(in_utc(rng.randrange(1972, 2150), rng.randrange(1, 13), rng.randrange(1, 29), rng.randrange(24), rng.randrange(60),
                           rng.randrange(60), rng.randrange(1000)))
    write("dates.csv", ["Dates in UTC and the same instants in 100 ns ticks of TDB since J2000, by SPICE with naif0012.tls."],
          ["utc", "ticks"], sorted(rows, key=lambda row: row[1]))


# ---------------------------------------------------------------- flights

def pull(t, y, push):
    """ORB-M5 for a sphere far from every planet, about the barycenter: point masses, the Sun's relativity term, sunlight.

    push is sunlit area times 1.3 over mass. Earth and Moon always pull apart from each other. Where ORB-M5 lets them count
    as one mass, that changes the path by far less than the tests can see.
    """
    r, v = y[:3], y[3:]
    a = np.zeros(3)
    for _, number, gm, _ in BODIES:
        d = where(number, t) - r
        a += gm * d / (d @ d) ** 1.5
    state = spice.spkgeo(10, t, "J2000", 0)[0] * 1e3
    r, v, gm = r - state[:3], v - state[3:], BODIES[0][2]
    d = np.sqrt(r @ r)
    a += gm / (C**2 * d**3) * ((4 * gm / d - v @ v) * r + 4 * (r @ v) * v)
    a += FLUX / C * (AU / d) ** 2 * push * r / d
    return np.concatenate([y[3:], a])


def runge_kutta(y, t, end, steps, push):
    """The order-8 method of Dormand and Prince in equal steps, with no error control to go wrong."""
    h = (end - t) / steps
    for n in range(steps):
        k = np.empty((12, 6))
        for s in range(12):
            k[s] = pull(t + (n + dop.C[s]) * h, y + h * (dop.A[s, :s] @ k[:s]), push)
        y = y + h * (dop.B @ k)
    return y


def extrapolated(y, t, end, steps, push):
    """A second method that shares nothing with the first: the midpoint rule, extrapolated to steps of no length."""
    big, counts = (end - t) / steps, [2, 4, 6, 8, 10, 12, 14]
    for n in range(steps):
        start, table = t + n * big, []
        for j, count in enumerate(counts):
            h, a = big / count, y
            b = y + h * pull(start, y, push)
            for m in range(1, count):
                a, b = b, a + 2 * h * pull(start + m * h, b, push)
            row = [(a + b + h * pull(start + big, b, push)) / 2]
            for i in range(j):
                row.append(row[i] + (row[i] - table[j - 1][i]) / ((counts[j] / counts[j - 1 - i]) ** 2 - 1))
            table.append(row)
        y = table[-1][-1]
    return y


def flights():
    """One year of cruise near the Earth's orbit and one beyond Saturn (ORB-V24)."""
    # 3 million km farther out than the Earth and faster than it, as in the design script, but a million km beside the line
    # from the Sun through the Earth. On that line the Earth would cover part of the Sun for two hours.
    first = midnight("2020-08-10")
    earth = spice.spkgeo(3, first, "J2000", 10)[0] * 1e3
    inner = np.round(np.concatenate([earth[:3] * 1.02 + [0, 0, 1e9], earth[3:] * 1.09]), 3)
    # Voyager 1 seven weeks after Saturn, about the Sun, from JPL Horizons on 2026-12-26. A day earlier its table still
    # holds a rough path from before the flight.
    second = midnight("1981-01-02")
    outer = 1e3 * np.array([-1.448809499432769e09, -1.601473892761098e08, 5.046886491320078e07,
                            -6.097174443688577, -20.07333797313526, 4.457870684835476])
    rows = []
    for name, y, start, mass, area in (("inner", inner, first, 1000.0, 20.0), ("outer", outer, second, 822.0, 10.0)):
        push = 1.3 * area / mass
        sun = spice.spkgeo(10, start, "J2000", 0)[0] * 1e3
        end = start + 365 * DAY
        there = [runge_kutta(y + sun, start, end, n, push) for n in (365, 730)] + [extrapolated(y + sun, start, end, 365, push)]
        apart = [float(np.linalg.norm((other - there[1])[:3])) for other in there]
        print(f"{name}: {apart[0]:.2g} m from half as many steps, {apart[2]:.2g} m from the second method")
        r = there[1][:3] - spice.spkgeo(10, end, "J2000", 0)[0][:3] * 1e3
        rows.append((name, mass, area, start * TICKS, end * TICKS, *(repr(float(v)) for v in y), *(repr(round(float(v), 3)) for v in r)))
    write("flights.csv", ["A year of cruise under ORB-M5 on DE440 in full sunlight, about the Sun. Meters and m/s along the ICRF axes, kg and m²."],
          ["flight", "mass", "area", "start", "end", "x0", "y0", "z0", "vx0", "vy0", "vz0", "x", "y", "z"], rows)


def main():
    for kernel in ("de440.bsp", "naif0012.tls", "pck00011.tpc"):
        spice.furnsh(str(HERE / "data" / kernel))
    planets(random.Random(1))
    axes(random.Random(2))
    dates(random.Random(3))
    flights()


if __name__ == "__main__":
    main()
