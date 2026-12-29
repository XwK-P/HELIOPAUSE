#!/usr/bin/env python3
"""Envelopes (document 08) and the ledger test (document 10), worked out once in plain Python.

It prints the figures that the two documents quote and tests them, and the tables of names of documents 06, 08
and 10 against each other. Run it from anywhere: python3 docs/design/record/checks/check_envelopes.py
A line that starts with FAIL is a mistake. The mathematics of the Envelope is PRE-M9's.
"""
import math
import random
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
REPO = HERE.parents[2]
FAILS = 0


def check(name, good, note=""):
    global FAILS
    FAILS += not good
    print(("pass  " if good else "FAIL  ") + name + (f"  ({note})" if note else ""))


def rows(path, head):
    """The rows of every table whose header line starts with `head`."""
    out, on = [], False
    for line in path.read_text().splitlines():
        if line.startswith(head):
            on = True
        elif not line.startswith("|"):
            on = False
        elif on and not re.match(r"^\|[\s:|-]+\|$", line):
            out.append([c.strip() for c in line.strip().strip("|").split("|")])
    return out


# ---- the Envelope --------------------------------------------------------------------------------------------------

EDGE = 0.25   # novelty at which the inside ends
RIDGE = 0.05  # flights are never quite alike


def solve(a, b):
    n = len(b)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for i in range(n):
        p = max(range(i, n), key=lambda r: abs(m[r][i]))
        m[i], m[p] = m[p], m[i]
        for r in range(i + 1, n):
            f = m[r][i] / m[i][i]
            for c in range(i, n + 1):
                m[r][c] -= f * m[i][c]
    x = [0.0] * n
    for i in reversed(range(n)):
        x[i] = (m[i][n] - sum(m[i][c] * x[c] for c in range(i + 1, n))) / m[i][i]
    return x


class Envelope:
    """`scales` maps a condition to (length scale, harsher side: +1, -1 or 0). A point maps conditions to values.
    A value of None is a condition without a mild side that nothing touched: it is left out."""

    def __init__(self, scales, points):
        self.scales, self.points = scales, points
        k = [[self.like(a, b) + (RIDGE if i == j else 0) for j, b in enumerate(points)] for i, a in enumerate(points)]
        self.matrix = k

    def like(self, a, b):
        d2 = 0.0
        for c, (scale, _) in self.scales.items():
            if a.get(c) is not None and b.get(c) is not None:
                d2 += ((a[c] - b[c]) / scale) ** 2
        return math.exp(-d2 / 2)

    def raw(self, z):
        k = [self.like(z, p) for p in self.points]
        return 1 - sum(a * b for a, b in zip(k, solve(self.matrix, k)))

    def covered(self, z, p):
        """z, with every value that is milder than the flight's raised to the flight's."""
        out = dict(z)
        for c, (_, side) in self.scales.items():
            if side and z.get(c) is not None and p.get(c) is not None:
                out[c] = max(z[c], p[c]) if side > 0 else min(z[c], p[c])
        return out

    def novelty(self, z):
        """The smallest novelty, and the number of the nearest flight, which is the one that gives it."""
        return min((self.raw(self.covered(z, p)), i) for i, p in enumerate(self.points))

    def inside(self, z):
        return self.novelty(z)[0] <= EDGE

    def reach(self, c, i, up=True):
        """How far condition c is shown from flight i on, with all others as in that flight."""
        scale, p = self.scales[c][0], self.points[i]
        step = 0.01 * scale * (1 if up else -1)
        n = 0
        while self.inside({**p, c: p[c] + (n + 1) * step}) and n < 100000:
            n += 1
        low, high = n * step, (n + 1) * step
        for _ in range(40):
            mid = (low + high) / 2
            low, high = (mid, high) if self.inside({**p, c: p[c] + mid}) else (low, mid)
        return p[c] + low

    def furthest(self, c, up=True):
        """The furthest that condition c is shown from any flight on."""
        values = [self.reach(c, i, up) for i in range(len(self.points))]
        return max(values) if up else min(values)

    def put_back(self, z, p):
        """The conditions of z that have to go back to those of flight p, the one that helps most first."""
        z, named = dict(z), []
        while not self.inside(z):
            best = None
            for c in self.scales:
                if c in named or z.get(c) is None or self.covered(z, p)[c] == p.get(c):
                    continue
                value = self.novelty({**z, c: p[c]})[0]
                if best is None or value < best[0] - 1e-12:
                    best = (value, c)
            named.append(best[1])
            z[best[1]] = p[best[1]]
        return named

    def outside(self, z):
        """The flight to compare with, and the conditions to name: the shortest list that any flight gives, of
        equal ones that of the flight with the smaller novelty, then of the older one."""
        lists = [(self.put_back(z, p), self.raw(self.covered(z, p)), i) for i, p in enumerate(self.points)]
        named, _, i = min(lists, key=lambda t: (len(t[0]), t[1], t[2]))
        return i, named


print("Envelopes, against PRE-M9")
one = {"x": (1.0, +1)}
check("reach beyond one flight", abs(Envelope(one, [{"x": 0}]).reach("x", 0) - 0.49) < 0.005)
check("reach beyond ten alike", abs(Envelope(one, [{"x": 0}] * 10).reach("x", 0) - 0.53) < 0.005)
check("reach beyond three, a length apart", abs(Envelope(one, [{"x": x} for x in (0, 1, 2)]).reach("x", 2) - 2.58) < 0.005)
two = {"x": (1.0, 0)}
check("two flights 1.71 lengths apart join", all(Envelope(two, [{"x": 0}, {"x": 1.71}]).inside({"x": 1.71 * i / 200}) for i in range(201)))
check("two flights 1.73 lengths apart don't", not all(Envelope(two, [{"x": 0}, {"x": 1.73}]).inside({"x": 1.73 * i / 200}) for i in range(201)))
five = {c: (1.0, +1) for c in "abcde"}
v = Envelope(five, [{c: 0 for c in "abcde"}]).novelty({c: 0.25 for c in "abcde"})[0]
check("a quarter of a length in five conditions is outside", abs(v - 0.30) < 0.005, f"{v:.3f}")

print()
print("The example of 8.3: the ascent of the first hop, nobody aboard")
ASCENT = {
    "payload-mass": (0.3, +1), "peak-air-pressure": (0.15, +1), "peak-acceleration": (0.15, +1),
    "wind-aloft": (15.0, +1), "surface-wind": (4.0, +1), "air-temperature": (12.0, 0), "burn-time": (0.25, +1),
}
FLOWN = [
    dict(zip(ASCENT, v)) for v in (
        (0.60, 0.70, 0.72, 8.0, 3.0, 293.0, 0.07),
        (0.60, 0.74, 0.72, 21.0, 4.5, 296.0, 0.07),
        (0.80, 0.69, 0.75, 12.0, 2.0, 288.0, 0.07),
    )
]
env = Envelope(ASCENT, FLOWN)
for name, (_, side) in ASCENT.items():
    print(f"  {name}: shown up to {env.furthest(name):.3f}" + ("" if side else f", down to {env.furthest(name, False):.3f}"))
PLANS = {
    "calm day, light": dict(zip(ASCENT, (0.50, 0.68, 0.70, 5.0, 2.0, 292.0, 0.07))),
    "wind aloft 34": dict(zip(ASCENT, (0.60, 0.72, 0.72, 34.0, 4.0, 295.0, 0.07))),
    "heavy, windy": dict(zip(ASCENT, (0.98, 0.72, 0.78, 27.0, 4.5, 292.0, 0.07))),
    "a little of all": dict(zip(ASCENT, (0.68, 0.78, 0.76, 25.0, 5.5, 299.0, 0.07))),
}
for name, z in PLANS.items():
    n, i = env.novelty(z)
    i, out = (i, []) if n <= EDGE else env.outside(z)
    words = [f"{c} {z[c]:g} ({'beyond' if z[c] > env.furthest(c) else 'within'} {env.furthest(c):.3f})" for c in out]
    print(f"  {name}: novelty {n:.3f}, compared with flight {i + 1}, outside: {', '.join(words) or 'nothing'}")

# Whatever is named, setting it back brings the plan inside, and none of the named ones is too many.
rng = random.Random(8)
bad = spare = 0
for _ in range(400):
    pts = [{c: p + rng.gauss(0, 0.6) * ASCENT[c][0] for c, p in FLOWN[0].items()} for _ in range(rng.randint(1, 6))]
    e = Envelope(ASCENT, pts)
    z = {c: p + rng.gauss(0, 1.0) * ASCENT[c][0] for c, p in FLOWN[0].items()}
    if e.inside(z):
        continue
    i, named = e.outside(z)
    bad += not e.inside({**z, **{c: pts[i][c] for c in named}})
    spare += len(named) > 1 and e.inside({**z, **{c: pts[i][c] for c in named[:-1]}})
check("what is named brings 400 random plans inside, and the last name is always needed", bad == spare == 0)


# ---- the ledger test -----------------------------------------------------------------------------------------------

def earliest_start(low, uncounted, reserve, last_reserve=None):
    """The first day from which on the stock would have stayed at or above its reserve without the uncounted
    deliveries of that same period. `low` is each day's lowest amount, less what came uncounted on that very day.
    `uncounted` is what came that day. With `last_reserve` the last day has to hold that as well (a colony)."""
    before, total = [], 0.0                      # c(d) of 10.6: all uncounted deliveries before day d
    for u in uncounted:
        before.append(total)
        total += u
    start, least = len(low), math.inf
    for d in reversed(range(len(low))):
        least = min(least, low[d] - before[d])
        if least + before[d] >= reserve:
            start = d
    if last_reserve is None:
        return start
    fits = [d for d in range(len(low)) if low[-1] - before[-1] + before[d] >= last_reserve]
    return max(start, fits[0] if fits else len(low))


def by_hand(moments, reserve, last_reserve=None):
    """The same from every moment of every day: a day is a list of (change, whether it counts)."""
    for first in range(len(moments) + 1):
        good, stock, least = True, None, math.inf
        amount = START
        for d, day in enumerate(moments):
            if d == first:
                gone = 0.0
            least = math.inf
            for change, counts in day:
                amount += change
                if d >= first:
                    gone += 0.0 if counts else change
                    least = min(least, amount - gone)
            if d >= first:
                good = good and least >= reserve
        if first < len(moments) and last_reserve is not None:
            good = good and least >= last_reserve
        if good:
            return first


print()
print("The ledger test of 10.6")
START, same, colony = 60.0, 0, 0
for _ in range(300):
    amount, low, came, moments = START, [], [], []
    for d in range(rng.randint(20, 60)):
        # A day: some use, then perhaps a delivery at any hour, then the rest of the use. Whole numbers, so that
        # no rounding decides.
        day, gift = [(-rng.randint(1, 3), True)], 0
        if rng.random() < 0.12:
            day.append((30, True))
        if rng.random() < 0.12:
            gift = 25
            day.append((gift, False))
        day.append((-rng.randint(1, 3), True))
        moments.append(day)
        least, here = math.inf, 0
        for change, counts in day:
            amount += change
            here += 0 if counts else change
            least = min(least, amount - here)
        low.append(least)
        came.append(gift)
    same += earliest_start(low, came, 10.0) == by_hand(moments, 10.0)
    colony += earliest_start(low, came, 0.0, 20.0) == by_hand(moments, 0.0, 20.0)
check("one pass finds the same first day as trying every day, for 300 made-up stations", same == 300, f"{same}")
check("the same for 300 colonies, with a reserve on the last day alone", colony == 300, f"{colony}")


# ---- the names -----------------------------------------------------------------------------------------------------

print()
print("The names")
heritage, envelopes, chronicle = HERE / "06-heritage.md", HERE / "08-envelopes.md", HERE / "10-the-chronicle.md"
conditions = [r for r in rows(heritage, "| No. | Id |") if r[0].isdigit()]
numbers = [int(r[0]) for r in conditions]
check("conditions are numbered from 1 on without a gap", numbers == list(range(1, len(numbers) + 1)), f"{len(numbers)}")
ids = [r[1].strip("`") for r in conditions]
check("no condition has the name of another", len(set(ids)) == len(ids))
if envelopes.exists():
    used = set(re.findall(r"`([a-z]+(?:-[a-z]+)+)`", envelopes.read_text().split("## 8.2")[1].split("## 8.3")[0]))
    check("8.2 names no condition that isn't in 6.6", used <= set(ids), ", ".join(sorted(used - set(ids))))
if chronicle.exists():
    facts = [r for r in rows(chronicle, "| No. | Fact |") if r[0].isdigit()]
    numbers = [int(r[0]) for r in facts]
    names = [r[1].strip("`") for r in facts]
    check("facts are numbered from 1 on without a gap", numbers == list(range(1, len(numbers) + 1)), f"{len(numbers)}")
    check("no fact has the name of another", len(set(names)) == len(names))
    studies = rows(chronicle, "| Study |")
    asked = {n for r in studies for n in re.findall(r"`([a-z-]+)`", r[1])}
    check("every Study asks for facts that there are", asked <= set(names), ", ".join(sorted(asked - set(names))))
    known = re.findall(r"^\| ([A-Z][^|]+?) \|", (REPO / "docs/design/campaign/02-era-1-fire.md").read_text().split("## 2.3")[1].split("## 2.4")[0], re.M)
    known = {k for k in known if k not in ("Study", "Family", "Power", "Communications", "Instruments", "Probe bus")} | {"Power", "Communications", "Probe bus"}
    check("the Studies are those of CAM 2.3", {r[0] for r in studies if r[0] != "Study"} == known, ", ".join(sorted(known ^ {r[0] for r in studies if r[0] != "Study"})))

print()
print("All good." if not FAILS else f"{FAILS} mistakes.")
sys.exit(1 if FAILS else 0)
