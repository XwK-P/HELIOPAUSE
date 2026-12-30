#!/usr/bin/env python3
"""Envelopes (document 08) and the ledger test (document 10), worked out once in plain Python.

It prints the figures that the two documents quote and tests them, and the tables of names of documents 06, 08
and 10 against each other. Run it from anywhere: python3 docs/design/record/checks/check_envelopes.py
A line that starts with FAIL is a mistake. The mathematics of the Envelope is PRE-M9's.
Importing it runs nothing: a test can take the class Envelope and earliest_start() from here.
"""
import math
import random
import re
import sys
from pathlib import Path

import numpy as np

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

EDGE = 0.25    # novelty at which the inside ends
RIDGE = 0.05   # flights are never quite alike
MOST = 32      # runs that one text keeps on one block
STEP = 0.01    # of a length scale, for "shown up to"
MUST = ("site", "crew-aboard", "landing-site")


class Envelope:
    """The clean runs of one text on one block, oldest first. A run and a plan are maps from a condition to its
    value. One that isn't in the map has no value. `flight` is the number of a run in the campaign. `limits` is a map from a limit to its number, where more is
    looser. `scales` has the conditions in the order of 6.6, each with its length scale and its harsher side:
    +1 higher, -1 lower, 0 neither."""

    def __init__(self, scales, runs):
        self.scales, self.runs = scales, []
        for run in runs:
            self.add(run)

    def add(self, run):
        """A new clean run. If the list is full, the run that the others cover best gives way, be it the new one. Two
        that are alike differ by rounding, so the oldest goes of those within 1e-9 of the smallest novelty."""
        self.runs.append(run)
        if len(self.runs) > MOST:
            covered = [Envelope.of(self, self.runs[:i] + self.runs[i + 1:]).novelty(r) for i, r in enumerate(self.runs)]
            del self.runs[next(i for i, v in enumerate(covered) if v <= min(covered) + 1e-9)]

    @staticmethod
    def of(env, runs):
        new = Envelope(env.scales, [])
        new.runs = runs
        return new

    # -- which runs a plan is compared with

    def differs(self, plan, run):
        """What must match and doesn't: Site, crew, landing Site, and a temperature that the run never read."""
        return [c for c in MUST if plan.get(c) != run.get(c)] + [c for c, (_, side) in self.scales.items() if side == 0 and c in plan and c not in run]

    def compared(self, plan):
        """The runs to compare with, what doesn't match in them, and the conditions that are left."""
        counting = [r for r in self.runs if all(plan["limits"][n] <= r["limits"][n] for n in plan.get("limits", {}))]
        if not counting:
            return [], [], []
        like = min(reversed(counting), key=lambda r: len(self.differs(plan, r)))
        off = self.differs(plan, like)
        axes = [c for c in self.scales if c in plan and c not in off]
        return [r for r in counting if self.differs(plan, r) == off and all(r.get(c) == like.get(c) for c in MUST)], off, axes

    # -- the rule of PRE-M9 over those runs

    def novelty(self, plan):
        """The novelty alone. It is 1 without a run that the plan can be compared with."""
        runs, off, axes = self.compared(plan)
        if not runs or off:
            return 1.0
        return Cloud([self.scales[c] for c in axes], [[r[c] for c in axes] for r in runs]).novelty(np.array([plan[c] for c in axes], float))[0]

    def asked(self, plan):
        """Everything that a page says of a plan."""
        runs, off, axes = self.compared(plan)
        if not runs:
            return {"certified": False, "inside": False, "novelty": 1.0, "off": [], "named": [], "run": None}
        cloud = Cloud([self.scales[c] for c in axes], [[r[c] for c in axes] for r in runs])
        z = np.array([plan[c] for c in axes], float)
        novelty = 1.0 if off else cloud.novelty(z)[0]
        run, named = (None, []) if cloud.novelty(z)[0] <= EDGE else cloud.outside(z)
        return {"certified": True, "inside": novelty <= EDGE, "novelty": novelty, "off": off,
                "shown": lambda c: cloud.shown(axes.index(c)),
                "named": [axes[i] for i in named], "run": None if run is None else next(i for i, r in enumerate(self.runs) if r is runs[run])}


class Cloud:
    """Points in the conditions that are left, and the arithmetic over them."""

    def __init__(self, scales, points):
        self.scale = np.array([s for s, _ in scales])
        self.side = np.array([d for _, d in scales])
        self.points = np.array(points, float)
        self.solved = np.linalg.inv(self.like(self.points) + RIDGE * np.eye(len(points)))
        self.shown_before = {}

    def like(self, z):
        d = (z[:, None, :] - self.points[None, :, :]) / self.scale
        return np.exp(-(d * d).sum(-1) / 2)

    def novelty(self, z):
        """The smallest novelty of the plan as it is, and raised to the harsher values of each run, and the nearest
        run, which is the one that gives the smallest when the plan is raised to it."""
        up, down = np.maximum(z, self.points), np.minimum(z, self.points)
        k = self.like(np.vstack([np.where(self.side > 0, up, np.where(self.side < 0, down, z)), z]))
        nu = 1 - np.einsum("ij,jk,ik->i", k, self.solved, k)
        self.each = nu[:-1]
        return nu.min(), int(nu[:-1].round(12).argmin())

    def inside(self, z):
        return self.novelty(z)[0] <= EDGE

    def reach(self, c, run, way):
        """The last step from a run's own value on that is still inside, with all else as in that run."""
        n, z = 0, self.points[run].copy()
        while True:
            z[c] = self.points[run][c] + way * (n + 1) * STEP * self.scale[c]
            if not self.inside(z):
                return self.points[run][c] + way * n * STEP * self.scale[c]
            n += 1

    def shown(self, c):
        """The furthest value on the harsher side, or without one the stretches that have been shown."""
        if c in self.shown_before:
            return self.shown_before[c]
        side, runs = self.side[c], range(len(self.points))
        if side:
            out = side * max(side * self.reach(c, r, side) for r in runs)
        else:
            out = []
            for low, high in sorted((self.reach(c, r, -1), self.reach(c, r, +1)) for r in runs):
                if out and low <= out[-1][1] + 1.5 * STEP * self.scale[c]:
                    out[-1][1] = max(out[-1][1], high)
                else:
                    out.append([low, high])
        self.shown_before[c] = out
        return out

    def put_back(self, z, run):
        """The conditions of z that have to go back to those of a run, the one that helps most first."""
        z, named = z.copy(), []
        while not self.inside(z):
            best = None
            for c in range(len(z)):
                milder = self.side[c] * (self.points[run][c] - z[c]) >= 0 if self.side[c] else z[c] == self.points[run][c]
                if c in named or milder:
                    continue
                trial = z.copy()
                trial[c] = self.points[run][c]
                value = self.novelty(trial)[0]
                if best is None or value < best[0] - 1e-12:
                    best = (value, c)
            named.append(best[1])
            z[best[1]] = self.points[run][best[1]]
        return named

    def outside(self, z):
        """The run to compare with and what to name: the shortest list that any run gives, of equal ones that of
        the run with the smaller novelty, then of the older one."""
        self.novelty(z)
        each = self.each.round(12)
        lists = [(self.put_back(z, r), each[r], r) for r in range(len(self.points))]
        named, _, run = min(lists, key=lambda t: (len(t[0]), t[1], t[2]))
        return run, named


def beyond(value, shown, side):
    """Whether a value lies outside what has been shown of its condition alone."""
    if side:
        return side * (value - shown) > 1e-9
    return not any(low - 1e-9 <= value <= high + 1e-9 for low, high in shown)


# How a condition is written in a sentence, and the digits it has.
WORDS = {
    "payload-mass": ("payload", "{} of the design", 2), "peak-air-pressure": ("highest air pressure", "{} of its limit", 2),
    "peak-acceleration": ("highest acceleration", "{} of its limit", 2), "wind-aloft": ("wind aloft", "{} m/s", 0),
    "surface-wind": ("wind at the pad", "{} m/s", 1), "air-temperature": ("air temperature", "{} K", 0),
    "burn-time": ("burn", "{} of the design life", 2),
}


def safe(value, digits, side):
    """A value rounded toward the safe side at its last digit."""
    f = 10 ** digits
    v = math.floor(value * f + 1e-6) / f if side > 0 else math.ceil(value * f - 1e-6) / f
    return f"{v:.{digits}f}"


def first(sentence):
    return sentence[0].upper() + sentence[1:]


def sentences(env, plan):
    """What the page says of a plan that lies outside (8.3)."""
    a = env.asked(plan)
    like, _, _ = env.compared(plan)
    out = []
    if "site" in a["off"]:
        out.append(f"From {plan['site']}, flown from {like[0]['site']}.")
    if "crew-aboard" in a["off"]:
        out.append("With a crew, flown without one." if plan["crew-aboard"] else "Without a crew, flown with one.")
    if "landing-site" in a["off"]:
        out.append(f"Down at {plan.get('landing-site', 'no Site')}, flown to {like[0].get('landing-site', 'no Site')}.")

    def said(c, end="", away=0):
        name, unit, digits = WORDS[c]
        value = safe(plan[c], digits, -away) if away else f"{plan[c]:.{digits}f}"
        return f"{name} {unit.format(value)}{end}"

    out += [first(said(c, ", never read.")) for c in a["off"] if c not in MUST]
    far = [c for c in a["named"] if beyond(plan[c], a["shown"](c), env.scales[c][1])]
    near = [c for c in a["named"] if c not in far]
    for c in far:
        side, digits, shown = env.scales[c][1], WORDS[c][2], a["shown"](c)
        if side:
            end, away = f", shown {'up' if side > 0 else 'down'} to {safe(shown, digits, side)}.", side
        else:
            end = ", shown " + " and ".join(f"from {safe(l, digits, -1)} to {WORDS[c][1].format(safe(h, digits, +1))}" for l, h in shown) + "."
            edge = min((e for stretch in shown for e in stretch), key=lambda e: abs(e - plan[c]))
            away = 1 if plan[c] > edge else -1
        out.append(first(said(c, end, away)))
    if near:
        names = [said(c) for c in near]
        names = ", ".join(names[:-1]) + (" and " if len(names) > 1 else "") + names[-1]
        s, es = ("", "are") if len(near) > 1 else ("s", "is")
        if far:
            out.append(first(f"{names} {es} inside alone, and not together with {'it' if len(far) == 1 else 'them'}."))
        else:
            out.append(f"Small steps add up: each value alone is inside, all together aren't. Compared with flight {env.runs[a['run']]['flight']}, {names} add{s} the most.")
    return " ".join(out)


ASCENT = {
    "payload-mass": (0.3, +1), "peak-air-pressure": (0.15, +1), "peak-acceleration": (0.15, +1),
    "wind-aloft": (15.0, +1), "surface-wind": (4.0, +1), "air-temperature": (12.0, 0), "burn-time": (0.25, +1),
}


def envelopes():
    print("Envelopes, against PRE-M9")
    one = [(1.0, +1)]
    check("reach beyond one flight", abs(Cloud(one, [[0]]).reach(0, 0, 1) - 0.49) < 0.015)
    check("reach beyond ten alike", abs(Cloud(one, [[0]] * 10).reach(0, 0, 1) - 0.53) < 0.01)
    check("reach beyond three, a length apart", abs(Cloud(one, [[x] for x in (0, 1, 2)]).reach(0, 2, 1) - 2.58) < 0.01)
    two = [(1.0, 0)]
    check("two flights 1.71 lengths apart join", len(Cloud(two, [[0], [1.71]]).shown(0)) == 1)
    check("two flights 1.74 lengths apart don't", len(Cloud(two, [[0], [1.74]]).shown(0)) == 2)
    v = Cloud([(1.0, +1)] * 5, [[0] * 5]).novelty(np.full(5, 0.25))[0]
    check("a quarter of a length in five conditions is outside", abs(v - 0.30) < 0.005, f"{v:.3f}")

    print()
    print("The example of 8.3, as the document has it")
    text = HERE / "08-envelopes.md"
    label = {"Payload over design payload": "payload-mass", "Highest air pressure over its limit": "peak-air-pressure",
             "Highest acceleration over its limit": "peak-acceleration", "Wind aloft": "wind-aloft", "Wind at the pad": "surface-wind",
             "Air temperature": "air-temperature", "Burn over design life": "burn-time"}
    table = [r for r in rows(text, "| Condition | Flight 1 |") if r[0] in label]
    number = lambda cell: float(re.match(r"-?[\d.]+", cell).group())
    same = {"site": "Cape Canaveral", "crew-aboard": 0}
    env = Envelope(ASCENT, [{"flight": i, **same, **{label[r[0]]: number(r[i]) for r in table}} for i in (1, 2, 3)])
    shown = env.asked(env.runs[0])["shown"]
    for r in table:
        c = label[r[0]]
        side, digits, unit = ASCENT[c][1], WORDS[c][2], " " + r[1].split(" ", 1)[1] if " " in r[1] else ""
        if side:
            words = f"up to {safe(shown(c), digits, side)}{unit}"
        else:
            words = " and ".join(f"{safe(l, digits, -1)} to {safe(h, digits, +1)}{unit}" for l, h in shown(c))
        check(f"{r[0]}: {words}", r[4] == words, "" if r[4] == words else f"the document has {r[4]}")
    order = ("payload-mass", "peak-air-pressure", "peak-acceleration", "wind-aloft", "surface-wind", "air-temperature")
    for r in rows(text, "| Plan | Payload,"):
        if r[0] == "Plan":
            continue
        plan = {**same, "burn-time": 0.07, **dict(zip(order, (float(x) for x in r[1].split(", "))))}
        if r[2].startswith('"From '):
            plan["site"] = "Kourou"
        a = env.asked(plan)
        words = "Inside" if a["inside"] else f'"{sentences(env, plan)}"'
        check(f"{r[0]}: {words}", r[2] == words, f"novelty {a['novelty']:.2f}" + ("" if r[2] == words else f". The document has {r[2]}"))

    print()
    print("Random runs and plans")
    rng = random.Random(8)
    asked = bad = spare = negative = forms = 0
    for turn in range(300):
        def near(spread, number=0):
            out = {"flight": number}
            out.update({c: v + rng.gauss(0, spread) * ASCENT[c][0] for c, v in env.runs[0].items() if c in ASCENT})
            out.update({"site": rng.choice(("Cape Canaveral", "Cape Canaveral", "Kourou")), "crew-aboard": rng.choice((0, 0, 1)), "limits": {"wind": rng.choice((40, 45))}})
            if rng.random() < 0.2:
                del out["air-temperature"]
            return out
        e = Envelope(ASCENT, [near(0.6, i + 1) for i in range(rng.randint(1, 40 if turn % 10 == 0 else 10))])
        plan = near(1.0)
        a = e.asked(plan)
        negative += a["novelty"] < 0
        if a["inside"] or not a["certified"]:
            continue
        asked += 1
        forms += sentences(e, plan) == ""
        if a["run"] is None:
            continue
        back = e.runs[a["run"]]
        # Put back what must match as well, and then the named ones.
        must = {c: back[c] for c in a["off"] if c in back}
        bare = {k: v for k, v in {**plan, **must}.items() if k in back or k not in a["off"]}
        bad += not e.asked({**bare, **{c: back[c] for c in a["named"]}})["inside"]
        spare += len(a["named"]) > 1 and e.asked({**bare, **{c: back[c] for c in a["named"][:-1]}})["inside"]
    check("what is named brings each plan inside, and the last name is always needed", bad == spare == 0, f"{asked} plans outside, {bad} and {spare} wrong")
    check("no novelty is negative, and each plan outside has a sentence", negative == forms == 0, f"{negative} and {forms} wrong")
    lost = 0
    for _ in range(40):
        # Runs that are spread wider can still lose one that no other covers.
        full = [{c: v + rng.gauss(0, 0.5) * ASCENT[c][0] for c, v in env.runs[0].items() if c in ASCENT} for _ in range(33)]
        e = Envelope(ASCENT, full)
        gone = next(r for r in full if not any(r is x for x in e.runs))
        lost += not e.asked(gone)["inside"]
    check("a run that gave way in a list of 32 still lies inside", lost == 0, f"{lost} of 40 don't")
    base = {c: v for c, v in env.runs[0].items() if c in ASCENT}
    apart = [{**base, "flight": i + 1, "limits": {"wind": 45}, "air-temperature": 100.0 * i} for i in range(33)]
    wrong = 0
    for twin in (0, 9, 18, 31):
        # Runs that cover nothing of each other, but for the last one and one before it.
        same_as = Envelope(ASCENT, apart[:32] + [{**apart[twin], "flight": 33}])
        wrong += [r["flight"] for r in same_as.runs] != [n for n in range(1, 34) if n != twin + 1]
        strict = Envelope(ASCENT, apart[:32] + [{**apart[twin], "flight": 33, "limits": {"wind": 40}}])
        wrong += [r["flight"] for r in strict.runs] != list(range(1, 33))
    check("of two that are alike the older gives way, and a stricter one to a looser one", wrong == 0, f"{wrong} of 8 don't")
    wrong = 0
    for _ in range(20):
        # Among runs at random the novelty of two twins differs by rounding, and that must not decide.
        wide = [{**{c: v + rng.gauss(0, 1.5) * ASCENT[c][0] for c, v in base.items()}, "flight": i + 1} for i in range(32)]
        e = Envelope(ASCENT, wide + [{**rng.choice(wide), "flight": 33}])
        wrong += 33 not in [r["flight"] for r in e.runs]
    check("the older of two that are alike also gives way among runs at random", wrong == 0, f"{wrong} of 20 don't")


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


def by_hand(moments, start, reserve, last_reserve=None):
    """The same from every moment of every day: a day is a list of (change, whether it counts)."""
    for first in range(len(moments) + 1):
        good, stock, least = True, None, math.inf
        amount = start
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


def ledger():
    rng = random.Random(9)
    print()
    print("The ledger test of 10.6")
    start, same, colony = 60.0, 0, 0
    for _ in range(300):
        amount, low, came, moments = start, [], [], []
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
        same += earliest_start(low, came, 10.0) == by_hand(moments, start, 10.0)
        colony += earliest_start(low, came, 0.0, 20.0) == by_hand(moments, start, 0.0, 20.0)
    check("one pass finds the same first day as trying every day, for 300 made-up stations", same == 300, f"{same}")
    check("the same for 300 colonies, with a reserve on the last day alone", colony == 300, f"{colony}")


# ---- the names -----------------------------------------------------------------------------------------------------

def names_and_numbers():
    print()
    print("The names")
    heritage, shape, chronicle = HERE / "06-heritage.md", HERE / "08-envelopes.md", HERE / "10-the-chronicle.md"
    conditions = [r for r in rows(heritage, "| No. | Id |") if r[0].isdigit()]
    numbers = [int(r[0]) for r in conditions]
    check("conditions are numbered from 1 on without a gap", numbers == list(range(1, len(numbers) + 1)), f"{len(numbers)}")
    ids = [r[1].strip("`") for r in conditions]
    check("no condition has the name of another", len(set(ids)) == len(ids))
    if shape.exists():
        used = set(re.findall(r"`([a-z]+(?:-[a-z]+)+)`", shape.read_text().split("## 8.2")[1].split("## 8.3")[0]))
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


if __name__ == "__main__":
    envelopes()
    ledger()
    names_and_numbers()
    print()
    print("All good." if not FAILS else f"{FAILS} mistakes.")
    sys.exit(1 if FAILS else 0)