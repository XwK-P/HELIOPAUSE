"""Checks the tables of docs/design/teaching. Evidence, not game code.

python3 docs/design/teaching/checks/check_steps.py          check only; exit code 1 if anything is wrong
python3 docs/design/teaching/checks/check_steps.py write    writes the tables of times into 01 and 05, then checks

1. Reads the steps and the terms in 02 and looks up every fact, place and name in braces.
2. Measures every sentence against its place.
3. Looks for words that a step may not have (03).
4. Follows the rule of 2.2 and 2.6 through the sequences of sequences.toml.
5. Adds up the times of 1.2.
6. Compares the fifteen ways of 01 and 03 with the Record and with Procedures.
7. Joins the rows of 05, 07 and 08 to one list and does 1 to 4 with it, by flight-sequences.toml.
8. Follows the rule of 6.3 through hint-sequences.toml, and looks through the Checkrides of 8.6.
9. Adds up the times of 5.2 from those of PAC 8.7.

Needs Python 3.11 or later and nothing else.
"""
import re
import struct
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DESIGN = HERE.parent
REPO = HERE.parents[2]
D1, D2, D3 = (HERE / n for n in ("01-the-first-fifteen-minutes.md", "02-guided-steps.md", "03-what-counts.md"))
bad = []


def check(ok, words, more=""):
    print(("pass  " if ok else "FAIL  ") + words + (f": {more}" if more and not ok else ""))
    if not ok:
        bad.append(words)


def section(path, number):
    m = re.search(rf"^## {re.escape(number)} .*?(?=^## |\Z)", path.read_text(encoding="utf-8"), re.S | re.M)
    return m.group(0)


def rows(text):
    """All table rows of a text as lists of cells, without heads and ruling lines."""
    out, lines = [], text.splitlines()
    for i, line in enumerate(lines):
        ruled = lambda s: re.match(r"^\|[-| ]+\|$", s)
        if line.startswith("|") and not ruled(line) and not (i + 1 < len(lines) and ruled(lines[i + 1])):
            out.append([c.strip() for c in line.strip().strip("|").split("|")])
    return out


# ---------------------------------------------------------------- 1. the two lists

blocks = [tomllib.loads(b) for b in re.findall(r"```toml\n(.*?)```", D2.read_text(encoding="utf-8"), re.S)]
steps, terms = blocks[0]["step"], blocks[1]["term"]
ids = [s["id"] for s in steps]
hold_part, happen_part = section(D2, "2.3").split("**What happens.**")
holds = {re.match(r"`([a-z-]+)`", r[0]).group(1) for r in rows(hold_part)}
happens, acts = set(), set()
for r in rows(happen_part):
    for name in re.findall(r"`([a-z-]+)", r[0]):
        happens.add(name)
        if r[2] == "act":
            acts.add(name)
bare = lambda f: f.removeprefix("not ").split()[0]

check(len(set(ids)) == len(ids) == 17, "there are 17 steps, each with its own id", str(len(ids)))
unknown = [(s["id"], f) for s in steps for f in s["when"] if bare(f) not in holds]
unknown += [(s["id"], f) for s in steps for f in s["until"] if bare(f) not in holds | happens or f.startswith("not ")]
unknown += [(t["name"], f) for t in terms for f in t.get("when", []) if bare(f) not in holds]
check(not unknown, f"every fact in a row stands in 2.3 ({len(holds)} that hold, {len(happens)} that happen)", str(unknown))
check(not holds & happens, "no name is used for both kinds of fact", str(holds & happens))
check(all("words-without-strips" in s or "at-without-strips" not in s for s in steps), "no bracket for windows without strips lacks its sentence")
check(all(("at" in s) != ("leads" in s) for s in steps), "every step names one thing for its bracket")
check(all(sum(k in t for k in ("when", "with", "given-by")) == 1 for t in terms), "every term has one condition")
check(all(set(t.get("with", [t.get("given-by", ids[0])])) <= set(ids) for t in terms), "every step that a term goes with exists")
check([r[0].strip("`") for r in rows(section(D2, "2.5"))][:len(ids)] == ids, "2.5 has a row for every step, in the order of the table")
fills = {n for r in rows(section(D2, "2.5"))[len(ids):] for n in re.findall(r"\{([a-z-]+)\}", r[0])}
used = {n for s in steps for k in ("words", "words-without-strips", "asked") for n in re.findall(r"\{([a-z-]+)\}", s.get(k, ""))}
check(used == fills, "every name in braces is explained, and none is left over", str(used ^ fills))
gdd = (DESIGN / "game-design-document.md").read_text(encoding="utf-8")
glossary = {re.sub("^the ", "", n) for n in re.findall(r"^\| \*\*([^*]+)\*\* \|", gdd[gdd.index("## Appendix A. Glossary"):], re.M)}
check(all(t["name"] in glossary for t in terms), f"each of the {len(terms)} terms is one of the GDD's glossary", str([t["name"] for t in terms if t["name"] not in glossary]))
check(all(t["name"].lower() in t["words"].split(":")[0].lower() for t in terms), "every sentence of a term opens with the term")


# ---------------------------------------------------------------- 2. widths

def lettering(path):
    """Width of words in pixels, for capitals of some height. Reads the tables of a TrueType file."""
    d = path.read_bytes()
    u16, i16, u32 = (lambda at, f=f, n=n: struct.unpack(f, d[at:at + n])[0] for f, n in ((">H", 2), (">h", 2), (">I", 4)))
    table = {d[12 + 16 * i:16 + 16 * i].decode(): u32(20 + 16 * i) for i in range(u16(4))}
    wide, capital, cmap, letters = u16(table["hhea"] + 34), i16(table["OS/2"] + 88), table["cmap"], {}
    for i in range(u16(cmap + 2)):
        sub = cmap + u32(cmap + 8 + 8 * i)
        if u16(sub) != 4:
            continue
        n = u16(sub + 6) // 2
        for k in range(n):
            end, start = u16(sub + 14 + 2 * k), u16(sub + 16 + 2 * n + 2 * k)
            delta, at = u16(sub + 16 + 4 * n + 2 * k), sub + 16 + 6 * n + 2 * k
            for c in range(start, min(end, 0x2300) + 1):
                g = c if not u16(at) else u16(at + u16(at) + 2 * (c - start))
                letters[c] = (g + delta) & 0xFFFF if g else 0

    def width(words, height):
        assert all(letters.get(ord(c)) for c in words), f"a letter of '{words}' isn't in the face"
        return sum(u16(table["hmtx"] + 4 * min(letters[ord(c)], wide - 1)) for c in words) * height / capital

    return width


CELL, CAPITAL, PLACE = 28, 12, 25  # PAC 5.1, and 2.1 here
LONG = {"ready": "26 September, 23:59", "gate": "Let the tower go", "seconds": "8", "peak": "189 km", "name": "Alexandra",
        "study": "Separation and fairing", "accept": "Page Down", "side": "the right", "high": "189 km", "low": "100 km",
        "row": "Alcohol level", "due": "The next flight of the sounding rocket", "position": "PROPULSION",
        "engine": "10", "step-in": "Page Down", "step-out": "Page Down", "pause": "Page Down", "fired": "Seven", "spare": "Three",
        "test": "flight 12", "opens": "26 September, 23:59"}
HAND = [f"\"{name}\" of the {part}" for path, part in (("03-liquid-engine", "engine"), ("04-tank", "alcohol tank"), ("05-a-firing", "stand"))
        for names in re.findall(r"^\| `[^|]*\| ([^|]+) \| `command\.(?:setting|switch)`", (DESIGN / f"articles/{path}.md").read_text(encoding="utf-8"), re.M)
        for name in names.split(", ")]  # every control that a hand can hold (BEN 3.8, 4.7, 5.3)
face = lettering(REPO / "crates/helio-ui/fonts/B612-Regular.ttf")
cells = lambda s: face(re.sub(r"\{([a-z-]+)\}", lambda m: LONG[m.group(1)], s), CAPITAL) / CELL
LONG["control"] = max(HAND, key=lambda w: face(w, CAPITAL))
sentences = [(s["id"], s[k]) for s in steps for k in ("words", "words-without-strips", "asked") if k in s] + [(t["name"], t["words"]) for t in terms]
wide = [(n, round(cells(w), 1)) for n, w in sentences if cells(w) > PLACE]
check(len(HAND) == 15, "a hand can hold 15 controls", str(HAND))
check(not wide, f"each of the {len(sentences)} sentences fits into {PLACE} cells, the widest with {max(cells(w) for _, w in sentences):.1f}", str(wide))

# ---------------------------------------------------------------- 3. words that a step may not have

NEVER = ("chance", "probability", "reliability", "score", "grade", "rating", "rank", "streak", "success rate", "correct", "wrong", "mistake",
         "well done", "blame", "fault of", "must", "should", "easy", "try again", "congratulations", "!")
ACTS = ("move the call", "move it", "change", "again and", "fire again", "throttle", "igniter", "duration", "70 s", "steel", "holes",
        "tank pressure", "guess", "predict")
said = [(s["id"], w) for s in steps for k in ("words", "words-without-strips", "asked") if k in s for w in NEVER + ACTS if w in s[k].lower()]
said += [(t["name"], w) for t in terms for w in NEVER if w in t["words"].lower()]
check(not said, "no step has a word of the two lists of 3.1", str(said))
listed = section(D3, "3.1").lower()
missing = [w for w in NEVER[:-1] + ACTS if f"\"{w}\"" not in listed]
check(not missing, "and those lists are the ones printed there", str(missing))


# ---------------------------------------------------------------- 4. the rule

PLACES = {"seat": "in-seat at-flight seated attends", "flight-desk": "at-flight-desk at-flight attends", "outside": "outside",
          "path": "outside path-in-view path-seen"}  # 5.3
VIEWS = {"in-seat", "at-flight", "at-flight-desk", "outside", "path-in-view"}  # and "seated" and "attends" last while the player only looks


def follow(case, steps, terms, names, acts):
    """The rule of 2.2 and of 2.6, step for step."""
    now, opened, ended, given, hidden = set(), set(), set(case.get("ended", [])), set(case.get("given", [])), False
    shown_term, asked, out = "", "", []
    is_open = lambda s: all((f[4:] not in now) if f.startswith("not ") else (f in now) for f in s["when"])
    for what, *_ in case["do"]:
        true, words, acted, newly = set(), what.split(), False, ""
        while words:
            w = words.pop(0)
            name = w.lstrip("+-~")
            if name not in names and not name.startswith("at-"):
                raise SystemExit(f"FAIL  '{name}' in the case '{case['name']}' is no fact of 2.3 or of a later table")
            if w[0] == "+":
                if name not in now:
                    true.add(name)
                now.add(name)
            elif w[0] == "-":
                now.discard(name)
            else:
                acted |= name in acts and w[0] != "~"
                if name == "went":
                    place = words.pop(0)
                    place = set(PLACES.get(place, "at-" + place).split())
                    now -= {f for f in now if f.startswith("at-") or f in VIEWS or f in ("seated", "attends") and "outside" not in place}
                    now |= place
                    true |= place
                elif name in ("selected", "close-up", "axis-given", "answered"):
                    true.add(name)
                    true.add(f"{name} {words.pop(0)}")
                elif name == "asked":
                    newly = words.pop(0).replace("_", " ")
                else:
                    true.add(name)
                hidden = {"steps-hidden": True, "steps-shown": False}.get(name, hidden)
        if acted:
            given.add(shown_term)
            asked = newly
        opened |= {s["id"] for s in steps if is_open(s)}
        ended |= {s["id"] for s in steps if s["id"] in opened and set(s["until"]) & true}
        step = next((s["id"] for s in steps if is_open(s) and s["id"] not in ended), "")
        for t in terms:
            if step and t.get("given-by") == step and not hidden:
                given.add(t["name"])
        left = [t for t in terms if t["name"] not in given]
        found = [t for t in left if step and step in t.get("with", [])] + [t for t in left if "when" in t and all(f in now for f in t["when"])]
        shown_term = asked or ("" if hidden or not found else found[0]["name"])
        out.append(("" if hidden else step, shown_term))
    return out


def play(file, *lists):
    """Every case of a file by the rule. Gives the steps and the terms that came up."""
    seen_steps, seen_terms = set(), set()
    for case in tomllib.loads((HERE / "checks" / file).read_text(encoding="utf-8"))["case"]:
        got = follow(case, *lists)
        off = [f"after '{d[0]}' it is {g}, not {tuple(d[1:])}" for d, g in zip(case["do"], got) if tuple(d[1:]) != g]
        check(not off, f"{case['name']}: {len(got)} moments", "\n      ".join([""] + off))
        seen_steps |= {g[0] for g in got}
        seen_terms |= {g[1] for g in got}
    return seen_steps, seen_terms


seen_steps, seen_terms = play("sequences.toml", steps, terms, holds | happens, acts)
check(set(ids) <= seen_steps, "every step comes up in at least one of them", str(set(ids) - seen_steps))
rest = {t["name"] for t in terms if "given-by" not in t} - seen_terms
check(rest <= {"block", "Heritage"}, "and every term but two that need a page or a draft of their own", str(rest))

# ---------------------------------------------------------------- 5. the times

ACT, BENCH, WHY, AHEAD = 20, 180, 10, 10  # guesses, printed in 1.2
GATE, COUNT, END = 155.3, 10, 14  # the go gate opens; from go to start; from the planned stop to the end of the test (PAC 2.2, REC 1.2)


def walk(act=ACT, bench=BENCH, duration=70, ends=59.1, links=3):
    """The player of 1.2, as [second, what happens, the step on the screen]."""
    t, out = 0, []

    def add(more, what, step=""):
        nonlocal t
        t += more
        out.append([t, what, step])

    add(0, "The campaign opens at the observation point. The tanks begin to fill", "step-in")
    add(act, "Steps in to the Console", "line")
    add(act, "Selects the chamber pressure, and reads its sentence and the Line", "call")
    add(act, "Selects the Call, and leaves it", "fill")
    add(act, "Picks a gauge", "fill")
    add(max(0, GATE - t), "The gate opens", "arm")
    add(act, "Lifts the guard", "commit")
    add(act, "Throws the switch", "look")
    add(COUNT, "**The engine lights**", "look")
    lit = t
    add(max(0, act - COUNT), "Stands at the observation point again", "closer, from 8 s after the light")
    add(lit + 30 + END - t, "The test has ended, the engine is whole", "result")
    add(act, "Stands before the result at the Console", "invitation")
    add(act, "Keeps it", "invitation")
    add(act, "Is at the Bench", "invitation")
    add(bench, "Has set the plan to 70 s" if duration == 70 else "Has set the throttle to 0.70", "invitation")
    add(act, "Is at the Console again, by \"To the stand\"", "invitation")
    add(2 * act, "Has started the count, with guard and switch, while the crew still works on the first firing", "run-ahead")
    add(act + AHEAD, "Has used Run Ahead. Five days are over, the gate is open, and the clock stands", "clock")
    add(act, "Starts the clock")
    add(2 * act, "Has lifted the guard and thrown the switch")
    add(COUNT, "The engine lights")
    second = t
    if ends is not None:
        add(ends, "**The engine is lost.** This is the alert")
    alert = t
    add(second + duration + END - t, "The test has ended. The panel says what is lost")
    add(act, "Keeps the loss" if ends is not None else "Keeps the result", "why")
    add(act, "Opens the page")
    add(links * WHY, "**The trace is whole**")
    return out, lit, alert, t


clock = lambda s: f"{int(s) // 60}:{int(s) % 60:02d}"
out, lit, alert, whole = walk()
table = "\n".join(["| At | What happens | The step that then stands there |", "|---|---|---|"] +
                  [f"| {clock(t)} | {what} | " + (f"`{step.split(',')[0]}`" + (", " + step.split(", ", 1)[1] if ", " in step else "") if step else "") + " |" for t, what, step in out])
_, _, chug_start, chug = walk(duration=30, ends=None, links=2)


def most(fits):
    return max(a for a in range(1, 400) if fits(a))


slow = most(lambda a: walk(act=a)[1] <= 300), most(lambda a: walk(act=a)[3] <= 900), most(lambda b: walk(bench=b)[3] <= 900)
said = (f"The engine lights at {clock(lit)}, and the target is 5:00. The trace is whole at {clock(whole)}, and the target is 15:00. With the throttle at 0.70 "
        f"in place of the 70 s it is whole at {clock(chug)}. The first target holds as long as an act takes {slow[0]} s or less, the second up to {slow[1]} s, or "
        f"with {clock(slow[2])} at the Bench.")
block = f"<!-- times: written by checks/check_steps.py -->\n\n{table}\n\n{said}\n\n<!-- end -->"
text = D1.read_text(encoding="utf-8")
if "write" in sys.argv[1:]:
    text = re.sub(r"<!-- times: written.*?<!-- end -->", lambda _: block, text, count=1, flags=re.S)
    D1.write_text(text, encoding="utf-8")
check(block in text, "the table of times in 1.2 is the one computed here")
check(lit <= 300 and whole <= 900 and chug <= 900, f"it stays within the targets: lit {clock(lit)}, trace {clock(whole)} and {clock(chug)}")
told = re.findall(r"^- \*\*(\d+:\d\d), ", section(D1, "1.2"), re.M)
check(len(told) > 5 and set(told) <= {clock(t) for t, *_ in out}, "each time in the list under the table is one of the table", str(set(told) - {clock(t) for t, *_ in out}))
check(all(not s or s.split(",")[0] in ids for _, _, s in out), "it names steps that exist")

# ---------------------------------------------------------------- 6. the fifteen ways

record = section(DESIGN / "record/04-the-why-trace.md", "4.11").split("<!-- end -->")[0]
traces = {r[0]: [re.sub(r"\s*\*\(.*?\)\*", "", s) for s in r[1].split("<br>")] for r in rows(record) if len(r) == 3}
lights = [r[1] for r in rows(section(DESIGN / "procedures/06-checks-and-open-points.md", "6.3"))]
mine = [r for r in rows(section(D1, "1.4")) if len(r) == 4]
check([r[0] for r in mine] == list(traces), "1.4 has the fifteen ways of REC 4.11, by the same names", str(set(traces) ^ {r[0] for r in mine}))
check([r[2] for r in mine] == lights, "what lights is the table of PAC 6.3", str([(a[2], b) for a, b in zip(mine, lights) if a[2] != b]))
off = []
for way, _, _, cause in mine:
    left = cause
    for link in sorted(traces.get(way, []), key=len, reverse=True):
        left = left.replace(link, "")
    if left.strip() or traces[way][-1] not in cause:
        off.append((way, left.strip()))
check(not off, "every sentence that names a cause is one of the trace, and the last one is among them", str(off))
named = [r for r in rows(section(D3, "3.4")) if len(r) == 3]
check([r[0] for r in named] == list(traces), "3.4 has the same fifteen ways", str(set(traces) ^ {r[0] for r in named}))

# ---------------------------------------------------------------- 7. the rest of the list

print()
LATER = {n: next(HERE.glob(f"{n}-*.md")) for n in ("05", "06", "07", "08")}
packs = {n: [tomllib.loads(b) for b in re.findall(r"```toml\n(.*?)```", path.read_text(encoding="utf-8"), re.S)] for n, path in LATER.items()}
more_holds, more_happens, told_of, twice = {}, {}, holds | happens, []
for n, path in LATER.items():  # every table whose head begins with "Fact"
    for head, body in re.findall(r"^(\| Fact \|.*)\n\|[-| ]+\|\n((?:\|.*\n)+)", path.read_text(encoding="utf-8"), re.M):
        for r in rows(body):
            kind = r[1] if "| Kind |" in head else "happens" if "| When |" in head else "holds"
            for name in re.findall(r"`([a-z-]+)[^`]*`", r[0]):
                if not re.search(r"(?:^| )as in \d", r[1]):
                    twice += [name] if name in told_of else []
                    told_of.add(name)
                (more_holds if kind == "holds" else more_happens)[name] = n
                if kind == "act" or "act" in (r[2:3] if "| Act |" in head else [r[1].split(".")[0]]):
                    acts.add(name)
for name in re.findall(r"`([a-z-]+)`", re.search(r"^(.*) happen when the radio link", LATER["08"].read_text(encoding="utf-8"), re.M).group(1)):
    more_happens[name] = "08"
check(not twice, "no later fact has a name twice, but where a table says that it is the same one", str(twice))
names = holds | happens | set(more_holds) | set(more_happens)
all_holds = holds | set(more_holds)

whole, whole_terms = list(steps), [dict(t) for t in terms]
for n in ("05", "07", "08"):
    before = None
    for s in (s for pack in packs[n] for s in pack.get("step", [])):
        if set(s) == {"id", "when"}:  # it adds facts to a row that is there
            i = next(i for i, o in enumerate(whole) if o["id"] == s["id"])
            whole[i] = whole[i] | {"when": whole[i]["when"] + s["when"]}
            continue
        before = s.get("before", before)
        whole.insert(next(i for i, o in enumerate(whole) if o["id"] == before) if before else len(whole), s)
    for t in (t for pack in packs[n] for t in pack.get("term", [])):
        known = next((o for o in whole_terms if o["name"] == t["name"]), None)
        check(("words" in t) == (known is None), f"the term '{t['name']}' has its sentence once") if ("words" in t) != (known is None) else None
        if known:
            known["with"] = known.get("with", []) + t["with"]
        else:
            whole_terms.append(dict(t))
new, new_terms = [s for s in whole if s["id"] not in ids], whole_terms[len(terms):]
hints = [h for pack in packs["06"] for h in pack["hint"]]
rides = packs["08"][-1]["checkride"]
every = [s["id"] for s in whole]
print("      the list: " + " ".join(every))
check(len(set(every)) == len(every), f"{len(every)} steps, {len(hints)} hints and {len(rides)} Checkrides, each with its own id")
unknown = [(s["id"], f) for s in new + hints for f in s["when"] if bare(f) not in all_holds]
unknown += [(s["id"], f) for s in new for f in s["until"] if bare(f) not in names or f.startswith("not ")]
unknown += [(t["name"], f) for t in new_terms for f in t.get("when", []) if bare(f) not in all_holds]
unknown += [(c["id"], f) for c in rides for f in c["pass"] + [c.get("from", "go")] if bare(f) not in names]
unknown += [(s["id"], f) for s in whole for f in s["when"] if bare(f) not in all_holds]
check(not unknown, f"every fact in a later row stands in a table ({len(more_holds)} more that hold, {len(more_happens)} more that happen)", str(unknown))
read = {bare(f) for s in new + hints for f in s["when"] + s.get("until", [])} | {bare(f) for t in new_terms for f in t.get("when", [])}
read |= {bare(f) for c in rides for f in c["pass"]}
spare = [f for f in more_holds if f not in read and not any(re.search(rf"`{f}`", re.sub(rf"^\| `{f}`.*$", "", p.read_text(encoding="utf-8"), flags=re.M)) for p in LATER.values())]
check(not spare, "every later fact that holds is read by something", str(spare))
check(all(("at" in s) != ("leads" in s) for s in new), "every later step names one thing for its bracket")
check(all({"at-without-strips", "words-without-strips"} <= set(s) or not s.get("at", "").startswith("strip.") for s in new), "every bracket around a strip has another for windows without")
check(all(t["name"] in glossary for t in new_terms), f"each of the {len(new_terms)} later terms is one of the GDD's glossary", str([t["name"] for t in new_terms if t["name"] not in glossary]))
check(all(t["name"].lower() in t["words"].split(":")[0].lower() for t in new_terms), "every sentence of a later term opens with the term")
check(all(set(t.get("with", [])) <= set(every) for t in whole_terms), "every step that a later term goes with exists")
walked = [n for r in rows(section(LATER["05"], "5.5")) for n in re.findall(r"`([a-z-]+)`", r[0]) if n in every]
check(walked == [s["id"] for pack in packs["05"] for s in pack.get("step", []) if "words" in s], "5.5 has every step of the flight, in the order of the table", str(walked))
explained = set(used) | {n for p in LATER.values() for n in re.findall(r"`\{([a-z-]+)\}`", p.read_text(encoding="utf-8"))}
lines = [(s["id"], s[k]) for s in new for k in ("words", "words-without-strips", "asked") if k in s] + [(t["name"], t["words"]) for t in new_terms]
calls = [(h["id"], h["who"] + ": " + h["asks"]) for h in hints] + [(h["id"], "Copilot: " + h["offers"]) for h in hints if "offers" in h]
unnamed = {n for _, w in lines + calls for n in re.findall(r"\{([a-z-]+)\}", w)} - explained
check(not unnamed, "every later name in braces is explained", str(unnamed))
wide = [(n, round(cells(w), 1)) for n, w in lines if cells(w) > PLACE]
check(not wide, f"each of the {len(lines)} later sentences fits into {PLACE} cells, the widest with {max(cells(w) for _, w in lines):.1f}", str(wide))


def ruled(words):
    """How many rows of PLACE cells the words need, broken between words."""
    count, line = 1, ""
    for word in re.sub(r"\{([a-z-]+)\}", lambda m: LONG[m.group(1)], words).split():
        line, last = f"{line} {word}".strip(), line
        if cells(line) > PLACE:
            count, line = count + 1, word
    return count


check(all(ruled(w) <= 2 for _, w in calls), f"each of the {len(calls)} questions and offers fits into two rows of {PLACE} cells", str([n for n, w in calls if ruled(w) > 2]))
said = [(n, w) for n, words in lines for w in NEVER if w in words.lower()] + [(s["id"], w) for s in new for k in ("words", "words-without-strips", "asked") if k in s for w in ACTS if w in s[k].lower()]
said += [(n, w) for n, words in calls for w in NEVER if w in words.lower()] + [(h["id"], w) for h in hints for w in ("now", "quick", "careful", r"press\b") if re.search(rf"\b{w}", h["asks"].lower())]
check(not said, "no later step, term or hint has a word that 3.1 or 6.7 rules out", str(said))
check(all(h["asks"].endswith("?") and len(re.findall(r"[.?]", h["asks"])) <= 2 for h in hints), "every hint asks, in two sentences at most")
check(all(len(h["after"]) == 1 + ("offers" in h) and ("offers" in h) == (("gives" in h) != ("does" in h)) for h in hints), "every offer has what it gives or does, and its seconds")

flight = DESIGN / "procedures/08-the-first-flight.md"
channels = {c for r in rows(section(flight, "8.2")) for c in re.findall(r"^`([a-z0-9_.]+)`", r[0])} | {"nav.low_point", "engine.shutdown"}
meant = {m for s in new + hints for k in ("at", "at-without-strips", "cue", "until") for v in ([s.get(k, "")] if isinstance(s.get(k, ""), str) else s[k])
         for m in re.findall(r"^(?:strip|gauge|control|selected|close-up)[. ]((?:[a-z]+\.)+[a-z0-9_]+)$", v)} | {h["does"] for h in hints if "does" in h}
check(meant <= channels, f"the {len(meant)} channels in later rows are those of PAC 8.2, or the two that the script names", str(meant - channels))
written = {n for path, number in ((HERE / "04-checks-and-open-points.md", "4.3"), (HERE / "04-checks-and-open-points.md", "4.7"), (D2, "2.3"), (LATER["05"], "5.3"),
                                  (LATER["05"], "5.5"), (LATER["06"], "6.4"), (LATER["06"], "6.6"), (LATER["07"], "7.4"))
           for n in re.findall(r"`([a-z.-]+)`", re.sub(r"```.*?```", "", section(path, number), flags=re.S))}
other = {s[k] for s in new + hints for k in ("at", "at-without-strips", "cue", "leads") if k in s and not any(s[k].endswith(c) for c in meant)}
check(other <= written, f"the {len(other)} other names for a bracket or a place are written down where 4.3, 4.7, 5.5, 6.4 and 7.4 list them", str(other - written))
check(all(("yours" in c) == ("from" in c) and set(c.get("yours", [])) <= {"pitch", "yaw", "roll", "engine", "sequence", "systems"} for c in rides), "every Checkride that asks for axes names them, and from when")

seen_steps, seen_terms = play("flight-sequences.toml", whole, whole_terms, names, acts)
early = [s for s in whole if s["id"] in ids + [o["id"] for pack in packs["05"] for o in pack.get("step", [])]]
early_terms = [t for t in whole_terms if t["name"] in {o["name"] for o in terms} | {o["name"] for pack in packs["05"] for o in pack.get("term", [])}]
for case in tomllib.loads((HERE / "checks/flight-sequences.toml").read_text(encoding="utf-8"))["case"]:
    if not case.get("later") and follow(case, early, early_terms, names, acts) != follow(case, whole, whole_terms, names, acts):
        check(False, f"'{case['name']}' goes the same way without the rows of 07 and 08")
check({s["id"] for s in new} <= seen_steps, "every later step comes up in at least one of them", str({s["id"] for s in new} - seen_steps))
rest = {t["name"] for t in new_terms} - seen_terms
check(not rest, "and every later term", str(rest))
for case in tomllib.loads((HERE / "checks/sequences.toml").read_text(encoding="utf-8"))["case"]:
    off = [(d[0], a, b) for d, a, b in zip(case["do"], follow(case, steps, terms, names, acts), follow(case, whole, whole_terms, names, acts)) if a != b]
    if off:
        check(False, f"the later rows leave '{case['name']}' as it is", str(off))

# ---------------------------------------------------------------- 8. hints and Checkrides


def ask(case):
    """The rule of 6.3, second for second. Gives [second, id, level] for each level that is reached."""
    now, since, out, running, begun, over, last_end, marks = set(), {}, [], None, {}, set(), -99, {}
    for at, what in case["do"]:
        marks.setdefault(at, []).append(what)
    for second in range(case["until"] + 1):
        acted, spoke = False, "loop-speaks" in now
        for what in " ".join(marks.get(second, [])).split():
            if what[0] == "+":
                now.add(what[1:])
            elif what[0] == "-":
                now.discard(what[1:])
            elif what == "act":
                acted = True
            elif what == "accept" and running and running["level"] == 3:
                over.add(running["id"])
                running, last_end = None, second
            else:
                raise SystemExit(f"FAIL  '{what}' in the case '{case['name']}' means nothing here")
        for h in hints:
            since[h["id"]] = since.get(h["id"], second) if set(h["when"]) <= now else None
            if since[h["id"]] is None:
                del since[h["id"]]
        quiet = {"hints-off", "no-link", "ending-runs", "warning-lit", "gate-waits", "clock-fast"} & now
        if running and (running["id"] not in since or quiet):
            running, last_end = None, second
        unread = "captions-off" in now  # an offer is only text (6.2)
        if running and running["level"] == 3 and unread:
            running["level"], running["next"] = 2, second
        if running and acted and not running["acted"]:
            running["next"], running["acted"] = second + 15, True
        if running and second >= running["next"]:
            h = next(h for h in hints if h["id"] == running["id"])
            if running["level"] <= len(h["after"]) and not (running["level"] == 2 and unread):
                running["level"], running["acted"] = running["level"] + 1, False
                running["next"] = second + h["after"][running["level"] - 1] if running["level"] <= len(h["after"]) else 10 ** 9
                out.append([second, h["id"], ("asks", "cue", "offers")[running["level"] - 1]])
        if not running and not quiet and second - last_end >= 20:
            for h in hints:
                i = h["id"]
                if i in since and second - since[i] >= h["held"] and begun.get(i, 0) < 2 and i not in over and "loop-speaks" not in now and not spoke:
                    begun[i] = begun.get(i, 0) + 1
                    running = {"id": i, "level": 1, "next": second + h["after"][0], "acted": False}
                    out.append([second, i, "asks"])
                    break
    return out


for case in tomllib.loads((HERE / "checks/hint-sequences.toml").read_text(encoding="utf-8"))["case"]:
    got = ask(case)
    check(got == case["then"], f"hints, {case['name']}", str(got))
check([(s in every) for c in rides for s in c["steps"]].count(False) == 0 and all(i in {h["id"] for h in hints} for c in rides for i in c["hints"]), "every row that a Checkride ends exists")
ended = [(k, s) for c in rides for k in ("steps", "hints") for s in c[k]]
check(len(ended) == len(set(ended)) and {("hints", h["id"]) for h in hints} <= set(ended), "no row belongs to two of them, and every hint to one", str([e for e in ended if ended.count(e) > 1] + [h["id"] for h in hints if ("hints", h["id"]) not in ended]))
free = re.search(r"\*\*Seven rows have no Checkride.*", LATER["08"].read_text(encoding="utf-8")).group(0)
without = {s for s in every if ("steps", s) not in ended}
check(without == set(re.findall(r"`([a-z-]+)`", free)), "the steps without one are those that 8.6 names", str(without))

# ---------------------------------------------------------------- 9. the times of the flight

seconds = lambda s: int(s.split(":")[0]) * 60 + int(s.split(":")[1])
table = {r[0].split(",")[0] if "km" not in r[0][:7] else r[0]: seconds(r[1]) for r in rows(section(flight, "8.7")) if len(r) == 5}
ANSWER, LIGHT = 4, 13  # a guess, printed in 5.2; from the go to the liftoff (PAC 8.7)


def fly():
    """The player of 5.2, as [second, what happens]. The steps come from the first case of flight-sequences.toml."""
    t, out = 0, []

    def add(second, what):
        out.append([second, what])

    add(0, "Takes the Seat. The panel is dead")
    add(ACT, "Switches the battery on")
    add(3 * ACT, "Has started the count, with guard and switch. The Copilot begins, and the tanks fill")
    add(4 * ACT, "Selects the height, and reads its sentence and the Line")
    add(5 * ACT, "Selects the Call, and leaves it")
    add(6 * ACT, "Selects \"Who flies\"")
    add(7 * ACT, "Selects the way out")
    add(8 * ACT + AHEAD, "Has used Run Ahead. The tanks are full, the gyros level, the gate is open, and the clock stands")
    add(9 * ACT + AHEAD, "Starts the clock")
    add(10 * ACT + AHEAD, "Lifts the guard")
    add(11 * ACT + AHEAD, "Throws the switch")
    up = 11 * ACT + AHEAD + LIGHT
    add(up, "**Liftoff**")
    add(up + ACT, "Selects the dynamic pressure")
    tower = up + table["Gate \"Let the tower go\" opens"]
    add(tower - 40, "The gate for the tower is 40 s away")
    add(tower, "The gate opens")
    add(tower + ANSWER, "Answers go. The tower leaves")
    add(up + table["Cutoff"], "Cutoff")
    add(up + table["Separation"], "The capsule is alone")
    free = up + table["The gauge says \"no air\""]
    add(free, "The gauge says \"no air\"")
    add(free + ACT, "Is outside and sees the whole path")
    add(free + 2 * ACT, "Is in the seat again")
    add(free + 3 * ACT, "Pushes the stick, and has pitch")
    add(up + table["Highest point"], "**The highest point**")
    air = up + table["The air can be felt"]
    add(air - 60, "The air is a minute away")
    add(air, "The air can be felt")
    add(up + table["Highest load"], "The highest load")
    drogue = up + table["Gate \"Open the drogue\" opens"]
    add(drogue, "The gate for the drogue opens")
    add(drogue + ANSWER, "Answers go without being told. The drogue opens")
    add(up + table["Main parachute"], "The main parachute opens")
    add(up + table["Splashdown"], "**Splashdown**")
    return out


flown = fly()
first = tomllib.loads((HERE / "checks/flight-sequences.toml").read_text(encoding="utf-8"))["case"][0]
shown = follow(first, whole, whole_terms, names, acts)
check(len(shown) == len(flown), "the first of the flight's sequences has the moments of 5.2", f"{len(shown)} and {len(flown)}")
drawn = "\n".join(["| At | What happens | The step that then stands there |", "|---|---|---|"] +
                  [f"| {clock(t)} | {what} | " + (f"`{s[0]}`" if s[0] else "") + " |" for (t, what), s in zip(flown, shown)])
end = flown[-1][0]
left = 60 * 60 - end
told = (f"The vehicle leaves the ground at {clock(flown[11][0])}, and the capsule is down at {clock(end)}. That leaves {left // 60} minutes of the hour, "
        f"and {(45 * 60 - end) // 60} of the 45, for looking around, for a second flight, and for talking about it.")
block = f"<!-- flight times: written by checks/check_steps.py -->\n\n{drawn}\n\n{told}\n\n<!-- end -->"
text = LATER["05"].read_text(encoding="utf-8")
if "write" in sys.argv[1:]:
    text = re.sub(r"<!-- flight times: written.*?<!-- end -->", lambda _: block, text, count=1, flags=re.S)
    LATER["05"].write_text(text, encoding="utf-8")
check(block in text, "the table of times in 5.2 is the one computed here")
check(all(a[0] <= b[0] for a, b in zip(flown, flown[1:])), "no act of it comes before the one that precedes it")

print(f"\n{len(bad)} of the checks failed" if bad else "\nall checks passed")
sys.exit(1 if bad else 0)
