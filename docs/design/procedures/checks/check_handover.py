"""Checks the texts and tables of documents 11 to 13 of docs/design/procedures. Evidence, not game code.

python3 docs/design/procedures/checks/check_handover.py          needs what check_first_flight.py needs, 5 s

1. Parses the standing orders of the Long Shot, the Watch Bill of 12.8 and the flyby of docs/tech/05, section 4, by the grammar of
   docs/tech/05, section 5, compares their names with the tables of BEN, and prints them as sentences from the tables of 01 and 07.
2. Adds up what the instruments say against the data rate at each distance.
3. Works out the reach of one clean flight (11.3) by PRE-M9.
4. Asks the questions of 11.2 and 11.6 of made flights.

With "text" it stops after 1.
"""
import contextlib
import io
import itertools
import math
import re
import sys
from pathlib import Path

CHECKS = Path(__file__).resolve().parent
HERE = CHECKS.parent
DOCS = HERE.parent.parent
bad = []


def check(ok, words):
    print(("pass  " if ok else "FAIL  ") + words)
    if not ok:
        bad.append(words)


# The parser and the sentences come from the second script. With "text" it ends before it flies.
seat = {"__name__": "seat", "__file__": str(CHECKS / "check_first_flight.py")}
argv, sys.argv = sys.argv, ["check_first_flight.py", "text"]
with contextlib.redirect_stdout(io.StringIO()):
    try:
        exec(compile((CHECKS / "check_first_flight.py").read_text(encoding="utf-8"), "check_first_flight.py", "exec"), seat)
    except SystemExit:
        pass
sys.argv = argv
Every, Whole, rows, section, names, say = (seat[k] for k in ("Every", "Whole", "rows", "section", "names", "say"))
D11, D12, D13 = (HERE / n for n in ("11-handing-it-over.md", "12-far-from-the-desk.md", "13-plans-and-the-list.md"))
BEN = HERE.parent / "articles"

# ------------------------------------------------------------- 1. the texts


class Far(Every):
    """A text for a vehicle or the agency, with aims."""

    def __init__(self, source):
        self.aims = []
        source = re.sub(r"(\d{4}-\d\d-\d\dT\d\d:\d\d)", lambda m: "date_" + re.sub(r"\D", "_", m.group(1)), source)
        lines = source.splitlines()
        if lines[1] == "for agency":
            lines[1] = "for vehicle agency"
        kept = []
        for line in lines:
            m = re.fullmatch(r"aim (\w+): (flyby|orbit|place|meeting) (\w+) with (.*)", line)
            if m:
                self.aims.append((m.group(1), m.group(2), m.group(3), [g.split(" = ") for g in m.group(4).split(", ")]))
                kept.append(f'limit 0 < 1 else abort "{m.group(1)}"')  # keeps the number of the line
            else:
                kept.append(line)
        super().__init__("\n".join(kept) + "\n")


def blocks(path, kind=""):
    """The fenced blocks of a document that have this word behind the fence."""
    return [b for k, b in re.findall(r"^```(\w*)\n(.*?)^```", path.read_text(encoding="utf-8"), re.S | re.M) if k == kind]


sources = [b for b in blocks(D12) if b.startswith("procedure")]
sources += [b for b in blocks(DOCS / "tech/05-procedures-and-mods.md") if "id base.moon-flyby" in b]
check(len(sources) == 3, "three texts: the standing orders, a Watch Bill, the flyby")
texts = {}
for source in sources:
    p = Far(source)
    texts[p.id] = p
    print(f"{p.id}: {p.count} numbered lines, {len(p.givens)} given")
    check(all(len(x) <= 100 for x in source.splitlines()), "no line is longer than 100 characters")
orders, bill, flyby = texts.values()

# Every name that a text uses, against BEN.
channels = {}
for part, where in {"power": "9.1", "radio": "9.2", "bus": "9.3"}.items():
    for r in rows(section(BEN / "09-spacecraft-families.md", where)):
        m = re.match(r"`([a-z_]+)`", r[0])
        if m and len(r) > 5 and re.match(r"`(command|measure)\.", r[2]):
            channels[f"{part}.{m.group(1)}"] = (r[1], [w.replace("-", "_") for w in re.findall(r"`([^`]+)`", r[3])])
instruments = {"plasma": "plasma-probe", "ions": "low-energy-ions", "cosmic_rays": "cosmic-ray-telescope", "waves": "plasma-wave-receiver", "glow": "ultraviolet-photometer", "field": "magnetometer"}
bits = {}
for r in rows(section(BEN / "09-spacecraft-families.md", "9.5")):
    for part, kind in instruments.items():
        if r[0] == f"`{kind}`":
            bits[part] = float(r[5].replace(",", ""))
            channels[f"{part}.on"] = (kind, ["off", "on"])
channels["radio.rate"] = (channels["radio.rate"][0], [f"step_{i}" for i in range(1, 9)])
NEW = {"radio.silent_for", "nav.sun_distance"}


def walk(block):
    for s in block:
        yield s
        for part in s[2:]:
            if isinstance(part, list) and part and isinstance(part[0], (tuple, list)):
                for inner in part if s[0] == "together" else [part]:
                    yield from walk(inner)


def used(e, out):
    if isinstance(e, tuple) and e and e[0] == "name":
        out.add(e[1])
    elif isinstance(e, (tuple, list)):
        for x in e:
            used(x, out)
    return out


every = list(walk(orders.body))
seen = set().union(*(used(s, set()) for s in every)) | {s[2] for s in every if s[0] in ("set", "do")}
addresses = {n for n in seen if "." in n}
check(addresses <= set(channels) | NEW, f"every channel of the standing orders is one of BEN, or named in 13.10: {len(addresses)} channels" + "".join("\n      " + n for n in addresses - set(channels) - NEW))
check(all(s[3][1] in channels[s[2]][1] for s in every if s[0] == "set"), "every state that they set is one that the channel has")
check(not any(s[0] in ("burn", "gate") for s in every) and not any(s[0] == "set" and s[2] == "radio.sender" and s[3][1] == "off" for s in every),
      "no burn, no gate, and the sender is never switched off")
check([sorted(n for n in used(s, set()) if "." in n) for s in every if s[0] == "until"] == [["radio.silent_for"]], "the only thing that they wait for is a word from Earth")


def listen(silent, dead):
    """The day on which the probe hears the Earth again. The ground says nothing for so many days, and these radio sets are dead."""
    day, heard, on = 0, 0, "first"
    body = next(s for s in orders.body if s[0] == "whenever")
    longest = float(orders.givens["longest_silence"][1][1].split()[0])

    def ears():
        nonlocal heard
        if day >= silent and on not in dead:
            heard = day

    def value(e):
        return {"radio.silent_for": day - heard, "longest_silence": longest}.get(e[1]) if e[0] == "name" else float(e[1].split()[0])

    def run(block):
        nonlocal day, on
        for s in block:
            if s[0] == "set" and s[2] == "radio.set":
                on = s[3][1]
            elif s[0] == "repeat":
                for _ in range(int(s[2][1])):
                    run(s[-1])
            elif s[0] == "if":
                run(s[3] if (on == s[2][2][1] if s[2][0] == "is" else value(s[2][1]) > value(s[2][2])) else s[4])
            elif s[0] in ("wait", "until"):
                end = day + (1 if s[0] == "wait" else longest)
                while day < end:
                    day += 1
                    ears()
                    if s[0] == "until" and day - heard < 1:
                        break
    while day - heard <= longest:
        day += 1
        ears()
    run(body[-1])
    return heard, on


for silent, dead, words in ((100, (), "the ground is silent for 100 days"), (100, ("second",), "the same with a dead second set"), (0, ("first",), "the first set breaks"), (400, ("second",), "400 silent days and a dead second set")):
    day, on = listen(silent, dead)
    check(day <= max(silent, 90) + 95, f"{words}: it hears the Earth on day {day}, on the {on} set")

PLAIN = {"power.made": "the power made", "power.used": "the power used", "radio.silent_for": "the time without a word from Earth", "nav.sun_distance": "the distance from the Sun", "radio.set": "the radio set",
         "past_moon.solved": "the way past the moon is solved", "engine[1]": "engine 1", "engine[2]": "engine 2",
         "long_shot.nav.sun_distance": "the distance of Long Shot from the Sun", "weather_satellite.power.battery_level": "the charge of the weather satellite"}
SHOWN = {k: k and v.replace("-", " ") for k, v in instruments.items()} | {"waves": "plasma-wave receiver", "ions": "low-energy ion telescope", "cosmic_rays": "cosmic-ray telescope", "plasma": "plasma probe", "glow": "ultraviolet photometer"}
names.update(PLAIN)
seat["own"].update({n: None for p in texts.values() for n in p.givens} if isinstance(seat["own"], dict) else {n for p in texts.values() for n in p.givens})
phrase, plain = seat["phrase"], seat["sentence"]


def date(text):
    m = re.fullmatch(r"date_(\d{4})_(\d\d)_(\d\d)_(\d\d)_(\d\d)", text)
    months = "January February March April May June July August September October November December".split()
    return f"{int(m.group(3))} {months[int(m.group(2)) - 1]} {m.group(1)}, {m.group(4)}:{m.group(5)} UTC" if m else None


def words(e):
    if e[0] == "name" and date(e[1]):
        return date(e[1])
    if e[0] == "+" and e[1] == ("name", "departure"):
        return f"{words(e[2])} after departure"
    return phrase(e)


def sentence(s):
    k = s[0]
    if k == "set":
        part, what = s[2].split(".")
        if what == "on":
            return f"Switch {s[3][1]} the {SHOWN[part]}."
        if s[2] == "bus.aim":
            return {"earth": "Point at the Earth.", "free": "Let it point freely."}[s[3][1]]
        if s[2] == "radio.rate":
            return f"Send at step {s[3][1][-1]}."
        if s[2] == "radio.sender":
            return f"Switch {s[3][1]} the sender."
        if s[2] == "radio.set":
            return f"Change to the {s[3][1]} radio."
    if k in ("when", "whenever"):
        return say[f"`{k} B:`"].replace("{B}", words(s[2]))
    if k == "repeat" and s[2][0] == "times":
        return say["`repeat N times:`"].replace("{N}", str(s[2][1]))
    if k == "repeat":
        return say["`repeat every T:`"].replace("{T}", words(s[2][1]))
    if k == "alert":
        return say['`alert flight "X"`'].replace('"X"', s[2])
    if k == "quiet":
        return say["`quiet K`"].replace("{K}", "a " + s[2].replace("_", " "))
    if k == "burn":
        how = s[5]
        limit = seat["bound"](s[6]).replace(",", " of burning,", 1)
        if how[0] == "by":
            row = say['`burn "X" with C at T by a, b, c, bound`']
            for slot, e in zip("abc", how[1:]):
                row = row.replace("{" + slot + "}", words(e))
        else:
            row = say['`burn "X" with C at T toward A using D, bound`'].replace("{A}", how[1].replace("_", " ")).replace("{D}", words(how[2]))
        return row.replace('"X"', s[2]).replace("{C}", names[s[3]]).replace("{T}", words(s[4])).replace("{bound}", limit)
    if k == "if" and s[2][0] == "not":
        return "If it is not true that " + names[s[2][1][1]] + ":"
    return plain(s)


def tell(block, depth, out):
    for s in block:
        out.append(f"{s[1]:3}  {'  ' * depth}{sentence(s)}")
        if s[0] in ("step", "when", "whenever", "repeat"):
            tell(s[-1], depth + 1, out)
        if s[0] == "if":
            tell(s[3], depth + 1, out)
            if s[4]:
                out.append("     " + "  " * depth + "Otherwise:")
                tell(s[4], depth + 1, out)
    return out


stated = {}
for p, source in zip(texts.values(), sources):
    out = [re.match(r'procedure "([^"]*)"', source).group(1)]
    for n, (kind, e, no) in p.givens.items():
        out.append(f"{no:3}  {n.replace('_', ' ').capitalize()}: {words(e)}")
    for (n, kind, body, goals), (no, _, _) in zip(p.aims, p.limits):
        g = dict(goals)
        g = {k: v if not v.startswith("date_") else date(v) for k, v in g.items()}
        out.append(f"{no:3}  Aim {n.replace('_', ' ')}: pass the {body}, {g['across']} across, {g['down']} down, arriving on {g['arrival']}.")
    stated[p.id] = tell(p.body, 0, out)
for lines in stated.values():
    print()
    print("\n".join(lines))
print()
quoted = blocks(D12, "text")
have = [x.rstrip() for x in quoted[0].splitlines()]
check(all(x in stated[orders.id] for x in have) and len(have) > 10, "the sentences printed in 12.6 are the ones that the tables give")
if "text" in sys.argv:
    sys.exit(1 if bad else 0)

# --------------------------------------------- 2. what fits into the data rate

heard = {int(r[0]): float(r[1]) for r in rows(section(BEN / "07-vehicles.md", "7.10")) if len(r) == 3 and re.fullmatch(r"\d+", r[0]) and re.fullmatch(r"\d+", r[1])}
on, rate = set(bits), 5
print(f"all six instruments make {sum(bits.values()):.0f} bit/s")
check(sum(bits[i] for i in on) <= 2 ** rate, f"up to the first distance all six fit into {2 ** rate} bit/s")


def distance(name):
    return float(orders.givens[name][1][1].split()[0])


def act(block, au):
    """The orders of a `when` about a distance, carried out so far from the Sun."""
    global rate
    for x in block:
        if x[0] == "if" and au < distance(x[2][2][1]):
            act(x[3], au)
        if x[0] == "set" and x[2].endswith(".on"):
            on.discard(x[2].split(".")[0])
        if x[0] == "set" and x[2] == "radio.rate":
            rate = int(x[3][1][-1])


steps = [(distance(s[2][2][1]), s[3]) for s in orders.body if s[0] == "when" and any(x[0] == "set" and x[2] == "radio.rate" for x in walk(s[3]))]
for far, block in steps:
    before = 2 ** rate
    act(block, far)
    check(sum(bits[i] for i in on) <= 2 ** rate and far <= 0.96 * heard[before],
          f"at {far:.0f} AU, before the {heard[before]:.0f} at which {before} bit/s are lost: {2 ** rate} bit/s for {', '.join(sorted(on))}, {sum(bits[i] for i in on):.0f} bit/s")
check(on == {"ions"}, "one instrument is left at the end")
rate = 5
for _, block in steps[:2] + steps[:1]:
    act(block, 60)
check(rate == 3 and steps[1][0] < 60 < steps[2][0] - 3, "at 60 AU the first distance is changed: its lines act once more, and it goes on sending at step 3")
watts = {part: float(r[4]) for r in rows(section(BEN / "09-spacecraft-families.md", "9.5")) for part, kind in instruments.items() if r[0] == f"`{kind}`"}
made = {int(r[0]): float(r[1]) for r in rows(section(BEN / "07-vehicles.md", "7.10")) if len(r) == 3 and r[0] in ("42", "83")}
left = (58.5 - sum(w for i, w in watts.items() if i not in on)) / 0.9 + 3  # BEN 7.10: 58.5 W for all, a tenth is lost
short = 42 + 41 * math.log(made[42] / left) / math.log(made[42] / made[83])
print(f"with one generator and one instrument on, power falls under what is used and 3 W {short:.0f} years after launch")
check(68 < short < 73, "that is some seventy years")
au = 149597870.7 / 299792.458
age = 118 * au
print(f"at 118 AU the signal is {int(age // 3600)} h {int(age % 3600 // 60)} min old. Moon and back: {2 * 384400 / 299792.458:.1f} s. 5.05 AU and back: {2 * 5.05 * au / 60:.0f} min")

# --------------------------------------------------- 3. how far one flight reaches


def novelty(z, flown):
    """PRE-M9 for points in units of the length scale."""
    k = [math.exp(-sum((a - b) ** 2 for a, b in zip(z, f)) / 2) for f in flown]
    if len(flown) == 1:
        return 1 - k[0] ** 2 / 1.05
    import numpy as np
    big = np.array([[math.exp(-sum((a - b) ** 2 for a, b in zip(f, g)) / 2) for g in flown] for f in flown])
    return 1 - np.array(k) @ np.linalg.solve(big + 0.05 * np.eye(len(flown)), np.array(k))


low, high = 0.0, 1.0
for _ in range(60):
    mid = (low + high) / 2
    low, high = (mid, high) if novelty([mid], [[0.0]]) <= 0.25 else (low, mid)
reach = low
print(f"one clean flight reaches {reach:.3f} lengths further")
LENGTH = {"Wind aloft": 15, "Payload over design payload": 0.3, "Highest acceleration over its limit": 0.15, "Longest burn over the design life": 0.25, "Oxygen's temperature": 5}
for r in rows(section(D11, "11.3")):
    if r[0] in LENGTH:
        a, b = float(r[1].split()[0]), re.findall(r"[\d.]+", r[2])
        want = [a + reach * LENGTH[r[0]]] if len(b) == 1 else [a - reach * LENGTH[r[0]], a + reach * LENGTH[r[0]]]
        # Rounded toward the flown value, so never more than what is really covered (REC 8.3).
        step = [10 ** -len(x.split(".")[1]) for x in b]
        check(all(-1e-9 <= abs(w - a) - abs(float(x) - a) < s for x, w, s in zip(b, want, step)), f"{r[0]}: {r[1]} covers {r[2]}")
check(novelty([0.25] * 5, [[0.0] * 5]) > 0.25, f"a quarter of a length in five conditions at once lies outside: {novelty([0.25] * 5, [[0.0] * 5]):.2f}")


# ------------------------------------------------------- 4. verdicts and words


def verdict(end, lost=False, override=False, worse=False, hand=False):
    for n, no in enumerate((end != "last", lost, override, worse, hand), 1):
        if no:
            return n
    return 0


FLIGHTS = {"As planned, all of it left to the texts": ({}, {}, {}, None), "An abort at 100 s, down safely": ({}, {"end": "abort"}, {}, None), "A no go at the liftoff": ({}, {"end": "else"}, None, {}),
           "Pitch by hand or by the Copilot in the climb, all else as planned": ({}, {"hand": True}, {}, None), "The tower's gate passed past its limit": ({}, {"override": True}, {}, None)}
found = [r for r in rows(section(D11, "11.2")) if r[0] in FLIGHTS]
check(len(found) == len(FLIGHTS), f"the {len(FLIGHTS)} made flights stand in 11.2")
for r in found:
    want = ["not run" if f is None else "certified" if not verdict(**{"end": "last", **f}) else f"no: {verdict(**{'end': 'last', **f})}" for f in FLIGHTS[r[0]]]
    check([re.split(r",", x)[0] for x in r[1:]] == want, f"{r[0]}: {', '.join(want)}")
table = [r for r in rows(section(D11, "11.6")) if r[0] in ("yes", "no")]


def word(covered, clears, inside):
    return "a first" if not covered or not clears else "delegated" if inside else "on a waiver"


for case in itertools.product((True, False), repeat=3):
    hit = [r for r in table if all(c == "not asked" or (c == "yes") == x for c, x in zip(r, case))]
    check(len(hit) == 1 and hit[0][3].startswith(word(*case)), f"certified, clears, inside = {case}: {word(*case)}")
listed = [r[0] for r in rows(section(D13, "13.6"))[1:]]
check(sum("base." in x for x in listed) == len(listed), f"{len(listed)} rows of supplied Procedures")
stops = re.findall(r"`([a-z_]+)`", " ".join(r[0] for r in rows(section(D12, "12.7"))[1:]))
check(len(stops) == len(set(stops)) and {s[2] for s in walk(bill.body) if s[0] == "quiet"} <= set(stops), f"{len(stops)} names of stops, each once, and the Watch Bill of 12.8 uses one of them")
print("\nall pass" if not bad else f"\n{len(bad)} failed")
sys.exit(1 if bad else 0)
