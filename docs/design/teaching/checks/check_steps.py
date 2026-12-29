"""Checks the tables of docs/design/teaching. Evidence, not game code.

python3 docs/design/teaching/checks/check_steps.py          check only; exit code 1 if anything is wrong
python3 docs/design/teaching/checks/check_steps.py write    writes the table of times into 01, then checks

1. Reads the steps and the terms in 02 and looks up every fact, place and name in braces.
2. Measures every sentence against its place.
3. Looks for words that a step may not have (03).
4. Follows the rule of 2.2 and 2.6 through the sequences of sequences.toml.
5. Adds up the times of 1.2.
6. Compares the fifteen ways of 01 and 03 with the Record and with Procedures.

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
LONG = {"engine": "10", "step-in": "Page Down", "step-out": "Page Down", "pause": "Page Down", "fired": "Seven", "spare": "Three",
        "firing": "12", "opens": "26 September, 23:59"}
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

def follow(case):
    """The rule of 2.2 and of 2.6, step for step."""
    now, opened, ended, given, hidden = set(), set(), set(case.get("ended", [])), set(case.get("given", [])), False
    shown_term, asked, out = "", "", []
    is_open = lambda s: all((f[4:] not in now) if f.startswith("not ") else (f in now) for f in s["when"])
    for what, *_ in case["do"]:
        true, words, acted, newly = set(), what.split(), False, ""
        while words:
            w = words.pop(0)
            name = w.lstrip("+-~")
            if name not in holds | happens and not name.startswith("at-"):
                raise SystemExit(f"FAIL  '{name}' in the case '{case['name']}' is no fact of 2.3")
            if w[0] == "+":
                if name not in now:
                    true.add(name)
                now.add(name)
            elif w[0] == "-":
                now.discard(name)
            else:
                acted |= name in acts and w[0] != "~"
                if name == "went":
                    place = "at-" + words.pop(0)
                    now -= {f for f in now if f.startswith("at-")}
                    now.add(place)
                    true.add(place)
                elif name in ("selected", "close-up"):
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


cases = tomllib.loads((HERE / "checks/sequences.toml").read_text(encoding="utf-8"))["case"]
seen_steps, seen_terms = set(), set()
for case in cases:
    got = follow(case)
    off = [f"after '{d[0]}' it is {g}, not {tuple(d[1:])}" for d, g in zip(case["do"], got) if tuple(d[1:]) != g]
    check(not off, f"{case['name']}: {len(got)} moments", "\n      ".join([""] + off))
    seen_steps |= {g[0] for g in got}
    seen_terms |= {g[1] for g in got}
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

print(f"\n{len(bad)} of the checks failed" if bad else "\nall checks passed")
sys.exit(1 if bad else 0)
