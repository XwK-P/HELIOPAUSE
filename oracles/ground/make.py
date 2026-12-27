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


def state(number, t, center=0):
    """Position and velocity in meters and m/s along the ICRF axes."""
    return spice.spkgeo(number, t, "J2000", center)[0] * 1e3


def write(name, about, columns, rows):
    lines = [f"# {line}" for line in about] + [",".join(columns)] + [",".join(str(cell) for cell in row) for row in rows]
    (HERE / name).write_text("\n".join(lines) + "\n")
    print(f"{name}: {len(rows)} rows")


# ---------------------------------------------------------------- the sky

def planets(rng):
    """Every body at one random instant in each of 150 equal parts of the campaign, so no part of it is left out, and at its ends.

    A fitted curve is worst at the ends of its segments, and we don't know where the game's begin. So add 400 instants
    close together over one stretch at least as long as ORB-M1's segment for the body, in whole days. The Earth has that
    of the Earth-Moon barycenter.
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
            there = state(number, t)
            rows.append((name, t * TICKS, *(repr(round(float(x), 3)) for x in there[:3]), *(repr(round(float(v), 6)) for v in there[3:])))
    write("planets.csv", ["Places and velocities in DE440 from the Solar System's barycenter, read with SPICE. Meters and m/s along the ICRF axes."],
          ["body", "ticks", "x", "y", "z", "vx", "vy", "vz"], rows)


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
    text = f"{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}" + (f".{thousandths:03}Z" if thousandths else "Z")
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
    # Before 1972 there were no leap seconds, and SPICE keeps TAI minus UTC at 9 s.
    rows += [in_utc(1951, 1, 1, 0, 0, 0, 0), in_utc(1971, 12, 31, 23, 59, 59, 999)]
    for n in range(150):
        years = (1951, 1972) if n < 50 else (1972, 2150)
        thousandths = rng.randrange(1, 1000) if n % 5 else 0  # every fifth is written without a fraction
        rows.append(in_utc(rng.randrange(*years), rng.randrange(1, 13), rng.randrange(1, 29), rng.randrange(24), rng.randrange(60),
                           rng.randrange(60), thousandths))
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
    sun = state(10, t)
    r, v, gm = r - sun[:3], v - sun[3:], BODIES[0][2]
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
    earth = state(3, first, 10)
    inner = np.round(np.concatenate([earth[:3] * 1.02 + [0, 0, 1e9], earth[3:] * 1.09]), 3)
    # Voyager 1 seven weeks after Saturn, about the Sun, from JPL Horizons on 2026-12-26. A day earlier its table still
    # holds a rough path from before the flight.
    second = midnight("1981-01-02")
    outer = 1e3 * np.array([-1.448809499432769e09, -1.601473892761098e08, 5.046886491320078e07,
                            -6.097174443688577, -20.07333797313526, 4.457870684835476])
    rows = []
    for name, y, start, mass, area in (("inner", inner, first, 1000.0, 20.0), ("outer", outer, second, 822.0, 10.0)):
        push = 1.3 * area / mass
        sun = state(10, start)
        end = start + 365 * DAY
        there = [runge_kutta(y + sun, start, end, n, push) for n in (365, 730)] + [extrapolated(y + sun, start, end, 365, push)]
        apart = [float(np.linalg.norm((other - there[1])[:3])) for other in there]
        print(f"{name}: {apart[0]:.2g} m from half as many steps, {apart[2]:.2g} m from the second method")
        r = there[1][:3] - state(10, end)[:3]
        rows.append((name, mass, area, start * TICKS, end * TICKS, *(repr(float(v)) for v in y), *(repr(round(float(v), 3)) for v in r)))
    write("flights.csv", ["A year of cruise under ORB-M5 on DE440 in full sunlight, about the Sun. Meters and m/s along the ICRF axes, kg and m²."],
          ["flight", "mass", "area", "start", "end", "x0", "y0", "z0", "vx0", "vy0", "vz0", "x", "y", "z"], rows)


# ---------------------------------------------------------------- passes

# The spheres of influence of ORB-M6 in m, a (mu / mu of the Sun)^0.4 in three digits, as conformance/ground/README.md lists them.
SPHERES = {"mercury": 112_000e3, "venus": 616_000e3, "earth": 925_000e3, "moon": 66_200e3, "mars system": 577_000e3, "jupiter system": 48_200_000e3,
           "saturn system": 54_600_000e3, "uranus system": 51_800_000e3, "neptune system": 86_700_000e3, "pluto system": 3_290_000e3}
RADII = {"earth": 6371.0084e3, "moon": 1737.4e3}  # m, mean, from constants.md, where a flight ends on the ground
HOUR = 3600
EARTH_AND_MOON = ("earth", "moon")
# Start, days, step in seconds, targets of closest approaches, and where the craft is from which body.
PASSES = {
    # Past the Moon 4,500 km from its center, and out of its sphere again.
    "past the moon": ("1968-12-22", 4, 240, EARTH_AND_MOON, "earth", [-37_682e3, -45_514e3, -10_419e3, 2137.0, -2724.3, -1073.5]),
    # The same way, but into the Moon.
    "into the moon": ("1968-12-22", 3, 240, EARTH_AND_MOON, "earth", [-37_682e3, -45_514e3, -10_419e3, 2111.0, -2747.5, -1048.1]),
    # From an orbit around the Sun past the Earth, 40,000 km from its center, and away again. The Moon is far off.
    "past the earth": ("2100-06-06", 16, 240, EARTH_AND_MOON, "earth", [-1_163_434e3, -716_292e3, 729_101e3, 1242.13, 929.4, -822.34]),
    # Up from 60,000 km, back, and into the Earth.
    "into the earth": ("2031-03-06", 2, 240, EARTH_AND_MOON, "earth", [60_000e3, 0.0, 10_000e3, 2250.0, 700.0, 100.0]),
    # Into the sphere of Jupiter, past it 2 million km from its center, and out again.
    "past jupiter": ("1991-12-28", 90, HOUR, ("jupiter system",), "sun",
                     [-700_655_166e3, 350_017_730e3, 139_541_673e3, -14_123.4, -21_498.1, -1891.0]),
    # Most of the way around the Sun, between 0.44 and 0.93 au.
    "around the sun": ("2010-05-05", 200, 6 * HOUR, ("venus",), "barycenter", [100_000_000e3, 90_000_000e3, 20_000_000e3, -14_000.0, 20_000.0, 8_000.0]),
}


def crossings(targets):
    """What can happen: kind, body, whether it counts when the function rises, and the function of the time and of place and velocity from the body."""
    for name, _, _, axes in BODIES:
        def along(t, y):
            return y[:3] @ y[3:]

        def above(t, y, axes=f"IAU_{axes}"):
            return y[:3] @ spice.pxform("J2000", axes, t)[2]

        def outside(t, y, size):
            return np.sqrt(y[:3] @ y[:3]) - size

        yield from (("periapsis", name, True, along), ("apoapsis", name, False, along))
        yield from (("ascending node", name, True, above), ("descending node", name, False, above))
        if name in SPHERES:
            yield "enter", name, False, lambda t, y, size=SPHERES[name]: outside(t, y, size)
            yield "leave", name, True, lambda t, y, size=1.1 * SPHERES[name]: outside(t, y, size)
        if name in targets:
            yield "closest", name, True, along
        if name in RADII:
            yield "impact", name, False, lambda t, y, size=RADII[name]: outside(t, y, size)


def everything(y, start, end, step, fly, targets):
    """Every crossing on a flight from the barycenter: ticks, kind and body, in order. Steps are far shorter than any of them needs."""
    kinds, found = list(crossings(targets)), []

    def seen(t, y):
        around = {name: y - state(number, t) for name, number, _, _ in BODIES}
        return [g(t, around[name]) for _, name, _, g in kinds]

    before = seen(start, y)
    for t in range(start, end, step):
        after = fly(y, t, t + step, 1, 0.0)
        now = seen(t + step, after)
        for n, (kind, name, rises, _) in enumerate(kinds):
            if (before[n] < 0) == rises and (now[n] < 0) != rises:
                low, high = 0.0, float(step)
                while high - low > 1e-8:
                    middle = (low + high) / 2
                    value = seen(t + middle, fly(y, t, t + middle, 1, 0.0))[n]
                    low, high = (middle, high) if (value < 0) == rises else (low, middle)
                found.append((t * TICKS + round(high * TICKS), kind, name))
        y, before = after, now
    return sorted(found)


def origin_of(inside):
    """The body that the numbers are kept about: the smallest sphere of influence that holds the craft (ORB-M6)."""
    return min(inside, key=SPHERES.get) if inside else "sun"


def happens(found, inside):
    """The crossings that are events, each with the body that the numbers are kept about after it."""
    origin, since, rows = origin_of(inside), 0, []
    for at, kind, name in found:
        if kind in ("enter", "leave"):
            if (kind == "enter") == (name in inside):
                continue
            inside = inside ^ {name}
            new = origin_of(inside)
            if new != origin:
                origin, since = new, -(-at // 100_000) * 100_000  # the change waits for the next 10 ms
        elif kind not in ("closest", "impact"):
            if name != origin or at < since:
                continue
        rows.append((at, kind, name, origin))
        if kind == "impact":
            break
    return rows


def passes():
    """Six flights in the real sky, and what happens on them (ORB-V48)."""
    starts, rows, numbers = [], [], {name: number for name, number, _, _ in BODIES}
    for flight, (date, days, step, targets, about, y) in PASSES.items():
        start, y = midnight(date), np.array(y)
        end = start + days * DAY
        first = y if about == "barycenter" else y + state(numbers[about], start)
        inside = frozenset(name for name, size in SPHERES.items() if np.linalg.norm(first[:3] - where(numbers[name], start)) < size)
        runs = [happens(everything(first, start, end, times * step, fly, targets), inside)
                for times, fly in ((1, runge_kutta), (2, runge_kutta), (4, extrapolated))]
        assert all([row[1:] for row in run] == [row[1:] for row in runs[0]] for run in runs), runs
        apart = [max(abs(a[0] - b[0]) for a, b in zip(run, runs[0])) / 10 for run in runs]
        print(f"{flight}: {apart[1]} µs from half as many steps, {apart[2]} µs from the second method")
        starts.append((flight, start * TICKS, end * TICKS, "+".join(targets), origin_of(inside), about, *map(float, y)))
        rows += [(flight, *row) for row in runs[0]]
    write("passes.csv", ["Flights without sunlight past planets and the Moon: the targets of their closest approaches, the body that the craft's numbers",
                         "are kept about at the start, and the one that the first place and velocity are measured from. Meters and m/s along the ICRF axes."],
          ["flight", "start", "end", "targets", "origin", "about", "x", "y", "z", "vx", "vy", "vz"], starts)
    write("events.csv", ["What happens on them under ORB-M5 on DE440, and the body that the craft's numbers are kept about after it."],
          ["flight", "ticks", "kind", "body", "origin"], rows)


def main():
    for kernel in ("de440.bsp", "naif0012.tls", "pck00011.tpc"):
        spice.furnsh(str(HERE / "data" / kernel))
    planets(random.Random(1))
    axes(random.Random(2))
    dates(random.Random(3))
    flights()
    passes()


if __name__ == "__main__":
    main()
