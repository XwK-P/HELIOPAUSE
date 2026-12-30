"""Checks the tables and texts of documents 07 to 10 of docs/design/procedures. Evidence, not game code.

python3 docs/design/procedures/checks/check_first_flight.py          needs numpy and scipy, 20 s

1. Parses the four texts of the first flight (08) by the whole grammar of docs/tech/05, section 5.
2. Compares the channels of 08 with the tables of BEN, and prints the texts as sentences, filled from the tables of 01 and 07.
3. Takes base.first-hop from the Bench's script (docs/design/articles/checks/check_families.py) and flies the pitch table of the
   ascent with the simulation's own program (docs/simulation/checks/check_mission_suborbital.py).
4. Follows the texts along that flight and prints when each gate opens and what is still open there.
5. Lays out the cockpit's panel by the rules of 09, and counts its controls.

With "text" it stops after 2.
"""
import contextlib
import io
import math
import re
import sys
import types
from pathlib import Path

CHECKS = Path(__file__).resolve().parent
HERE = CHECKS.parent
bad = []


def check(ok, words):
    print(("pass  " if ok else "FAIL  ") + words)
    if not ok:
        bad.append(words)


# The parser, the tables of the Stand and its layout come from the first script. It ends with sys.exit.
stand = {"__name__": "stand", "__file__": str(CHECKS / "check_procedures.py")}
argv, sys.argv = sys.argv, ["check_procedures.py"]
with contextlib.redirect_stdout(io.StringIO()):
    try:
        exec(compile((CHECKS / "check_procedures.py").read_text(encoding="utf-8"), "check_procedures.py", "exec"), stand)
    except SystemExit:
        pass
sys.argv = argv
rows, section, Line, Program = (stand[k] for k in ("rows", "section", "Line", "Program"))
BEN = HERE.parent / "articles"
D1, D7, D8, D9 = (HERE / n for n in ("01-one-text.md", "07-every-sentence.md", "08-the-first-flight.md", "09-the-cockpit.md"))

# ------------------------------------------------------------- 1. the texts


class Whole(Line):
    """A line of the whole grammar: the Stand's, and tables, dates and texts of more kinds."""

    def unary(self):
        if self.take("table", "("):
            what, points = self.expr(), []
            while self.take(","):
                a = self.expr()
                self.need(":")
                points.append((a, self.expr()))
            self.need(")")
            return ("table", what, points)
        return super().unary()


class Every(Program):
    """The statements of the Seat too. A block may stand on the line of its statement."""

    def inline(self, line, indent):
        """The block after a colon: on the same line, or under it."""
        if line.i == len(line.t):
            return self.block(indent + 2)
        out = self.simple(line, self.count + 1)
        self.count += 1
        self.numbered.append((self.count, line.text[line.text.index(": ") + 2:]))
        return [out]

    def statement(self, indent):
        if self.lines[self.i][0] != indent:
            raise SyntaxError(f"indent of: {self.lines[self.i][1]}")
        line = Whole(self.lines[self.i][1])
        first = line.t[0][1]
        if first in ("step", "if", "together", "repeat", "when", "whenever", "gate"):
            n = self.number()
            line.i = 1
            if first == "step":
                name = line.kind("string")
                line.need(":")
                return ("step", n, name, self.inline(line, indent))
            if first == "if":
                test = line.expr()
                line.need(":")
                then, other = self.inline(line, indent), []
                if self.i < len(self.lines) and self.lines[self.i][0] == indent and self.lines[self.i][1].startswith("else:"):
                    line = Whole(self.lines[self.i][1])
                    self.i += 1
                    line.need("else", ":")
                    other = self.inline(line, indent)
                return ("if", n, test, then, other)
            if first == "together":
                line.need(":")
                parts = [self.block(indent + 2)]
                while self.i < len(self.lines) and self.lines[self.i] == [indent, "and:"]:
                    self.i += 1
                    parts.append(self.block(indent + 2))
                return ("together", n, parts)
            if first == "repeat":
                how = ("every", line.expr()) if line.take("every") else ("times", line.kind("number"), line.need("times"))
                line.need(":")
                return ("repeat", n, how, self.inline(line, indent))
            if first == "gate":
                how = "auto" if line.take("auto") else "hold" if line.take("hold") else ""
                name, calls = line.kind("string"), []
                if line.take("calls"):
                    calls.append(line.ident())
                    if line.take("or"):
                        calls.append(line.ident())
                line.need("needs")
                needs = line.expr()
                line.need("within")
                within = line.expr()
                line.need("else", ":")
                return ("gate", n, how, name, calls, needs, within, self.inline(line, indent))
            test = line.expr()
            line.need(":")
            return (first, n, test, self.inline(line, indent))
        n = self.number()
        return self.simple(line, n)

    def simple(self, line, n):
        word = line.t[line.i][1]
        line.i += 1
        if word == "set":
            what = line.kind("address")
            line.need("to")
            out = ("set", n, what, line.expr())
        elif word in ("let", "var"):
            what = line.kind("address")
            line.need("=")
            out = (word, n, what, line.expr())
        elif word == "do":
            out = ("do", n, line.kind("address"))
        elif word == "wait" and line.take("until"):
            test = line.expr()
            line.need(",")
            out = ("until", n, test, line.bound())
        elif word == "wait":
            out = ("wait", n, line.expr())
        elif word == "hold":
            what = line.kind("address")
            line.need("at")
            aim = line.expr()
            line.need("until")
            test = line.expr()
            line.need(",")
            out = ("hold", n, what, aim, test, line.bound())
        elif word == "burn":
            name = line.kind("string")
            line.need("with")
            with_ = line.kind("address")
            line.need("at")
            at = line.expr()
            if line.take("by"):
                how = ["by", line.expr()]
                for _ in range(2):
                    line.need(",")
                    how.append(line.expr())
            else:
                line.need("toward")
                how = ["toward", line.kind("address")]
                line.need("using")
                how.append(line.expr())
            line.need(",")
            out = ("burn", n, name, with_, at, how, line.bound())
        elif word == "alert" and line.take("flight"):
            out = ("alert", n, line.kind("string"))
        elif word == "quiet":
            out = ("quiet", n, line.kind("address"))
        elif word == "start":
            out = ("start", n, line.ident())
        elif word in ("stop", "abort", "note"):
            out = (word, n, line.kind("string"))
        else:
            raise SyntaxError(f"unknown statement: {line.text}")
        line.end()
        return out


FLIGHT = [b for b in re.findall(r"```\n(.*?)```", D8.read_text(encoding="utf-8"), re.S) if b.startswith("procedure")]
texts = {}
for source in FLIGHT:
    p = Every(source)
    texts[p.id] = p
    print(f"{p.id}: {p.count} numbered lines, {len(p.givens)} given, {len(p.limits)} limits")
    check(all(len(x) <= 100 for x in source.splitlines()), "no line is longer than 100 characters")
count, ascent, entry, drain = texts.values()


def walk(node):
    """Every statement of a block, blocks inside it included."""
    for s in node:
        yield s
        for part in s[2:]:
            if isinstance(part, list) and part and isinstance(part[0], (tuple, list)):
                for inner in part if s[0] == "together" else [part]:
                    yield from walk(inner)


def every(p):
    return list(walk(p.abort)) + list(walk(p.body))


gates = [s for p in texts.values() for s in every(p) if s[0] == "gate"]
check(3 <= len(gates) <= 4, f"{len(gates)} gates, and GDD 12.3 asks for three or four: " + ", ".join(g[3] for g in gates))
started = {s[2] for p in texts.values() for s in every(p) if s[0] == "start"}
check(started <= set(texts) and set(texts) - started == {count.id}, "every text but the first is started by another one")


def ends(block):
    """A start may only be the last statement of its block."""
    return all(s[0] != "start" or s is block[-1] for s in block)


check(all(ends(b) for p in texts.values() for b in [p.abort, p.body] + [x for s in every(p) for x in s[2:] if isinstance(x, list) and x and isinstance(x[0], tuple)]),
      "nothing stands behind a start in its block")
check(all(s[4] for p in texts.values() for s in walk(p.abort) if s[0] == "if"), "every if in an ending has its else")

# ----------------------------------------------------------- 2. the names

names, short, kind, always, axis, states = {}, {}, {"engine.chamber_pc": "measure.pressure", "oxygen.level": "measure.level", "alcohol.level": "measure.level", "pad.nitrogen_pressure": "measure.pressure"}, set(), {}, {}
OWN = {}
for r in rows(section(D8, "8.2"))[1:]:
    if len(r) == 2:
        m = re.match(r"`set (\S+) to (\S+)`", r[0])
        if m:
            OWN[m.groups()] = r[1]
        continue
    c = r[0].strip("`")
    names[c], short[c] = r[2], r[3]
    kind[c] = re.sub(r"`|:.*", "", r[1])
    if ":" in r[1]:
        states[c] = [w.strip() for w in r[1].split(":")[1].split(",")]
    if r[4] == "yes":
        always.add(c)
    if r[5]:
        axis[c] = r[5]
for what in ("yaw", "roll"):
    OWN[f"guidance.{what}", "X"] = OWN["guidance.pitch", "X"].replace("Pitch", what.capitalize())

# The same channels in BEN: kind, short name, states, and whether they are always there.
FAMILY = {"guidance": ("08-rocket-families.md", "8.2"), "booster_guidance": ("08-rocket-families.md", "8.2"), "chutes": ("08-rocket-families.md", "8.3"),
          "jets": ("08-rocket-families.md", "8.6"), "capsule": ("09-spacecraft-families.md", "9.4")}
theirs = {}
for part, (doc, where) in FAMILY.items():
    for r in rows(section(BEN / doc, where)):
        ids = re.findall(r"`([^`]+)`", re.split(r", (?:with|over|the same)", r[0])[0])
        found = re.search(r"`(command|measure)\.[a-z-]+`", r[2]) if len(r) > 5 else None
        if found:
            faces = r[1].split(", ") if len(ids) > 1 else [r[1]]
            for i, what in enumerate(ids):
                theirs[f"{part}.{what}"] = (found.group(0).strip("`"), faces[i], re.findall(r"`([^`]+)`", r[3]), any(x == "yes" for x in r[4:]))
JOINT = section(BEN / "08-rocket-families.md", "8.4")
check('Channel: `part`, shown as "Separate", `command.guarded`' in JOINT and 'Reading: `parted`, `measure.position`' in JOINT, "BEN 8.4 has the two channels of the joint")
off = []
for c in [c for c in names if c.split(".")[0] in FAMILY]:
    if c not in theirs:
        off.append(f"{c} isn't in BEN")
        continue
    k, face, their_states, there = theirs[c]
    mine = (kind[c], short[c], c in always)
    if (k, face, there) != mine:
        off.append(f"{c}: BEN has {(k, face, there)}, 8.2 has {mine}")
    if k == "command.switch" and [x for x in their_states if x in states[c]] != states[c]:
        off.append(f"{c}: BEN has the states {their_states}")
check(not off, "the channels of 8.2 are those of BEN" + "".join("\n      " + x for x in off))
WITHOUT = {"capsule.retro_fire", "capsule.retro_drop", "jets.push_x", "jets.push_y", "jets.push_z", "jets.string", "chutes.line_pull"}   # base.first-hop has no retro motors, one set of jets that only turn it, and no such sensor
left = sorted(c for c in theirs if c not in names and c not in WITHOUT and not c.startswith("booster_guidance."))
check(not left, "8.2 has every channel that base.first-hop has aboard" + (f": not {left}" if left else ""))
PARTS = {"oxygen": "the oxygen tank", "alcohol": "the alcohol tank", "engine": "the engine", "pad": "the pad"}
for c, k in stand["kind_of"].items():
    c = c.replace("stand.", "pad.")
    kind[c] = k.strip("`").split("`")[0]
    if c.replace("pad.", "stand.") in stand["ALWAYS"]:
        always.add(c)
always |= {"engine.chamber_pc", "oxygen.level", "alcohol.level", "oxygen.gas_pressure", "alcohol.gas_pressure"}
for r in rows(section(HERE / "05-the-console.md", "5.5")):
    for c in re.findall(r"`([^`]+)`", r[0]):
        for tank in ("oxygen", "alcohol"):
            short.setdefault(c.replace("{tank}", tank).replace("stand.", "pad."), r[1])
LIQUID = {"oxygen_load": "the load of oxygen", "alcohol_load": "the load of alcohol", "oxygen_fill": "the filling of oxygen", "alcohol_fill": "the filling of alcohol",
          "oxygen_drain": "the oxygen drain", "alcohol_drain": "the alcohol drain", "nitrogen_pressure": "the nitrogen pressure", "deluge": "the water"}
NAME = {"gas_setting": "the gas setting", "gas_supply": "the gas supply", "vent": "the vent", "feed_valve": "the feed valve", "level": "the level",
        "throttle": "the throttle", "chamber_pc": "the chamber pressure"}
VERBS = {"engine.start": "Start the engine", "engine.shutdown": "Stop the engine"}
DESIGN = {"capacity": "capacity", "chamber_pressure": "rated chamber pressure", "gas_pressure": "rated gas pressure"}
for c in kind:
    part, _, what = c.partition(".")
    if c not in names:
        names[c] = LIQUID.get(what, "the " + what.replace("_", " ")) if part == "pad" else NAME.get(what, "the " + what.replace("_", " ")) + " of " + PARTS[part]
used = {n for p in texts.values() for s in every(p) for n in stand["names"](s, []) + ([s[2]] if s[0] in ("set", "do", "hold") else [])}
used |= {n for p in texts.values() for _, test, _ in p.limits for n in stand["names"](test, [])}
own = {g for p in texts.values() for g in p.givens}
unknown = sorted(n for n in used if n not in kind and n not in own and ".design." not in n)
words_of_states = {w for s in states.values() for w in s} | {"on", "off", "open", "shut"}
unknown = [n for n in unknown if n not in words_of_states]
check(not unknown, "every name in the texts is a channel of 8.2 or of BEN" + (f": {unknown}" if unknown else ""))
wrong = [(s[2], s[3][1]) for p in texts.values() for s in every(p) if s[0] == "set" and s[2] in states and s[3][1] not in states[s[2]]]
check(not wrong, f"every switch of 8.2 is set to a state that it has{wrong or ''}")
check({s[2] for p in texts.values() for s in every(p) if s[0] == "do"} <= {c for c, k in kind.items() if k == "command.guarded"}, "what the texts do is always a guarded control")

# ------------------------------------------------------- 3. the sentences

say = {}
for doc, part in ((D1, "1.2"), (D7, "7.1"), (D7, "7.2"), (D7, "7.3"), (D7, "7.4")):
    for r in rows(section(doc, part))[1:]:
        say[r[0]] = r[1]
CAP = lambda s: s[:1].upper() + s[1:]
UNITS = {"deg": "°", "deg/s": "° per second", "g0": "g", "Pa*rad": "Pa rad"}
JETS = PARTS | {"jets": "the jets"}


def number(text):
    m = re.fullmatch(r"([\d.]+) ?(\D.*)?", text)
    unit = m.group(2) or ""
    return m.group(1) + ("" if unit.startswith("deg") or not unit else " ") + UNITS.get(unit, unit)


def name(n):
    if n in own:
        return n.replace("_", " ")
    if ".design." in n:
        part, _, what = n.split(".")
        return JETS[part] + ("' " if JETS[part].endswith("s") else "'s ") + DESIGN[what]
    return names.get(n, n.replace("_", " "))


tables = []


def phrase(e, inside=""):
    """An expression in words. `inside` is the operator around it."""
    k = e[0]
    if k in ("quantity", "number"):
        return number(e[1])
    if k == "name":
        return name(e[1])
    if k in ("and", "or"):
        parts = [phrase(x, k) for x in e[1:]]
        mixed = any(x[0] in ("and", "or") for x in e[1:])
        return (f", {k} " if mixed else f" {k} ").join(parts)
    if k == "not":
        return "it is not true that " + phrase(e[1])
    if k in ("<", "<=", ">", ">="):
        left, right = e[1], e[2]
        if left[0] == "call" and left[1] == "abs" and left[2][0] == "-":
            return f"{phrase(left[2][1])} is within {phrase(right)} of {phrase(left[2][2])}"
        return f"{phrase(left)} is {dict(zip(('<', '<=', '>', '>='), ('under', 'at most', 'over', 'at least')))[k]} {phrase(right)}"
    if k in ("is", "is not"):
        return f"{phrase(e[1])} {k} {phrase(e[2])}"
    if k in "+-*/":
        word = {"+": "plus", "-": "less", "*": "times", "/": "over"}[k]
        wrap = lambda x: f"({phrase(x)})" if k in "*/" and x[0] in ("+", "-") else phrase(x)
        return f"{wrap(e[1])} {word} {wrap(e[2])}"
    if k == "neg":
        return "minus " + phrase(e[1])
    if k == "table":
        tables.append(e)
        return f"the value of the table for {phrase(e[1])}"
    raise ValueError(k)


def bound(b, run="the flight"):
    if b is None:
        return say["`, forever`"]
    row = say['`, at most T else abort "X"`'] if b[1] != "continue" else say["`, at most T else continue`"]
    return row.replace("{T}", phrase(b[0])).replace("{run}", run).replace("X", "" if b[1] == "continue" else b[1][1].strip('"'))


def row_of(test):
    return "; ".join(phrase(x) for x in (test[1:] if test[0] == "and" else [test]))


def sentence(s):
    k = s[0]
    if k == "step":
        return s[2].strip('"')
    if k == "set":
        if (s[2], s[3][1]) in OWN:
            return OWN[s[2], s[3][1]]
        if (s[2], "X") in OWN:
            return OWN[s[2], "X"].replace("X", phrase(s[3]))
        verb = {"open": "Open", "shut": "Shut", "on": "Switch on", "off": "Switch off"}.get(s[3][1])
        return f"{verb} {name(s[2])}." if verb else f"Set {name(s[2])} to {phrase(s[3])}."
    if k == "do":
        return (names[s[2]] if s[2] not in VERBS else VERBS[s[2]]) + "."
    if k == "until":
        return say["`wait until B, bound`"].replace("{B}", phrase(s[2])).replace("{bound}", bound(s[3]))
    if k == "wait":
        return f"Wait {phrase(s[2])}."
    if k == "hold":
        return say["`hold C at E until B, bound`"].replace("{C}", name(s[2])).replace("{E}", phrase(s[3])).replace("{B}", phrase(s[4])).replace("{bound}", bound(s[5]))
    if k == "gate":
        row = say[f'`gate {s[2] + " " if s[2] else ""}"X" needs B within T else:`']
        if s[4]:
            row = row.replace('"X".', '"X". The Call is ' + " or ".join(c.replace("-", " ") for c in s[4]) + ".")
        return row.replace("{rows of B}", row_of(s[5])).replace("{T}", phrase(s[6])).replace('"X"', s[3])
    if k == "if":
        return f"If {phrase(s[2])}:"
    if k == "together":
        return say["`together:`"]
    if k == "start":
        return say["`start i`"].replace("{title of i}", title[s[2]])
    if k in ("note", "stop", "abort"):
        return {"note": "Say: ", "stop": "End here: ", "abort": "Stop the flight with "}[k] + s[2] + ("." if k == "abort" else "")
    raise ValueError(k)


title = {p.id: re.match(r'procedure "([^"]*)"', src).group(1) for p, src in zip(texts.values(), FLIGHT)}


def tell(block, depth, out):
    for s in block:
        tables.clear()
        words = sentence(s)
        out.append(f"{s[1]:3}  {'  ' * depth}{words}")
        for t in tables:
            out.append("     " + "  " * (depth + 1) + phrase(t[1]) + ": " + ", ".join(f"{phrase(a)} → {phrase(b)}" for a, b in t[2]))
        if s[0] in ("step", "gate"):
            tell(s[-1], depth + 1, out)
        if s[0] == "if":
            tell(s[3], depth + 1, out)
            if s[4]:
                out.append("     " + "  " * depth + "Otherwise:")
                tell(s[4], depth + 1, out)
        if s[0] == "together":
            for i, part in enumerate(s[2]):
                if i:
                    out.append("     " + "  " * depth + say["`and:`"])
                tell(part, depth + 1, out)
    return out


def told(p):
    out = [title[p.id]]
    for n, (t, e, no) in p.givens.items():
        out.append(f"{no:3}  {CAP(name(n))}: {phrase(e)}")
    for no, test, words in p.limits:
        out.append(f"{no:3}  At all times: if it is no longer true that {phrase(test)}, stop the flight with {words}.")
    if p.abort:
        first = min(s[1] for s in p.abort)
        out.append(f"{first - 1:3}  When the flight is stopped:")
        tell(p.abort, 1, out)
    return tell(p.body, 0, out)


stated = {p.id: told(p) for p in texts.values()}
for lines in stated.values():
    print()
    print("\n".join(lines))
GRAMMAR = ["wait until", "hold", "gate \"X\"", "gate auto", "gate hold", "calls", "var", "together:", "and:", "repeat N", "repeat every", "when B", "whenever", "burn", "start", "alert flight", "quiet",
           "set x", "aim", "for vehicle", "for site", "for route", "for agency", "runs on board", "runs on ground", "given", "limit", "on abort:", "step", "set oxygen", "do ", "wait 5 s", "note", "stop", "abort", "if A", "let", "?", "table(", "all(",
           "any(", ".sigma", ".age", ".valid", "[*]", "C[2]", ".design.", "min(", "abs(", "sqrt(", "sin(", "1959", "A is B", "not C"]
missing = [g for g in GRAMMAR if not any(g in row for row in say)]
check(not missing, f"each of the {len(GRAMMAR)} forms of the grammar has a row in 01 or 07" + (f": {missing}" if missing else ""))
shown = section(D8, "8.9") if "## 8.9" in D8.read_text(encoding="utf-8") else ""
quoted = re.findall(r"```text\n(.*?)```", shown, re.S)
if quoted:
    have = [x.rstrip() for x in quoted[0].splitlines()]
    check(all(x in stated[ascent.id] for x in have), "the sentences printed in 8.9 are the ones that the tables give")
if "text" in sys.argv:
    sys.exit(1 if bad else 0)

# ------------------------------------------------------------ 3. the flight

sys.path.insert(0, str(HERE.parents[1] / "simulation" / "checks"))
import check_mission_suborbital as mission  # noqa: E402

bench = types.ModuleType("check_families")
bench.__file__ = str(BEN / "checks" / "check_families.py")
exec(compile(Path(bench.__file__).read_text(encoding="utf-8"), bench.__file__, "exec"), bench.__dict__)
hop = bench.hop(fly=True)
SHIP = dict(hop.fit)
CAPSULE, TOWER = SHIP["mcap"], hop.cap.tower
print(f"\nbase.first-hop: {hop.st.M0:.0f} kg at liftoff, capsule {CAPSULE:.0f} kg and tower {TOWER:.0f} kg, thrust {hop.e.F / 1e3:.0f} kN, burns {hop.burn:.0f} s at most")

SI = {"m/s": 1, "km/s": 1e3, "m": 1, "km": 1e3, "Pa": 1, "kPa": 1e3, "bar": 1e5, "s": 1, "min": 60, "h": 3600, "deg": 1, "deg/s": 1, "g0": 1, "kg": 1, "Pa*rad": 1}


def si(e):
    m = re.fullmatch(r"([\d.]+) ?(\D.*)?", e[1])
    return float(m.group(1)) * SI.get(m.group(2), 1)


points = [(si(a), si(b)) for a, b in next(s[3] for s in every(ascent) if s[0] == "hold")[2]]
cut_at = si(ascent.givens["cutoff"][1])
waits = [si(s[2]) for s in every(ascent) if s[0] == "wait"]
leave = waits[-1] + 4.1  # the wait before the separation, and the time until the chamber is empty (the tail of the reconstruction)


def height_of(p):
    """The height where the outside air has this pressure."""
    lo, hi = 0.0, 30e3
    for _ in range(50):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if mission.atm(mid)[1] > p else (lo, mid)
    return lo


drogue_at, main_at = (height_of(si(entry.givens[g][1])) for g in ("drogue_pressure", "main_pressure"))
latest = height_of(61e3)
print(f"  the drogue opens at {drogue_at / 1e3:.2f} km, after a no go at {latest / 1e3:.2f} km, the main parachute at {main_at / 1e3:.2f} km")


def fly(h_drogue=drogue_at, cut=cut_at):
    """The flight of the texts: pitch against speed as in the ascent's table, with the simulation's own program."""
    v = dict(SHIP, h_drogue=h_drogue, h_main=main_at, tsep=leave)
    e = mission.fly(v, rec=0.2, dt=0.1)
    for _ in range(6):
        climb = [r for r in e["rec"] if r[0] < 170]
        prog = ([r[0] for r in climb], [math.radians(90 - mission.tab([a for a, _ in points], [b for _, b in points], r[2])) for r in climb])
        for _ in range(8):
            got = mission.fly(dict(v, prog=prog), stop="cut", dt=0.1)["cut"]["Vi"]
            if abs(got - cut) < 0.3:
                break
            v["vcut"] += (cut - got) * 1.05
        e = mission.fly(dict(v, prog=prog), rec=0.2, dt=0.1)
    e["prog"] = prog
    return e


flight = fly()
rec = flight["rec"]
T, HT, VR, VI, G, Q, FAR, KG = 0, 1, 2, 3, 4, 5, 7, 8


def first(test, after=0.0):
    """The first record after a time for which test is true."""
    return next((r for r in rec if r[T] >= after and test(r)), None)


def at(t):
    return min(rec, key=lambda r: abs(r[T] - t))


apex = max(rec, key=lambda r: r[HT])
cut_t, land_t = flight["cut"]["t"], flight["land"]["t"]
thin = si(next(s for s in every(ascent) if s[0] == "until" and s[2][1][1] == ("name", "nav.altitude_msl"))[2][2][2])
tower_t = first(lambda r: r[HT] > 20e3 and r[Q] < thin, 20)[T]
thick = max((r for r in rec if r[T] < cut_t), key=lambda r: r[Q])
heavy = max((r for r in rec if r[T] > apex[T]), key=lambda r: r[G])
EVENTS = [("Liftoff", 0.0), ("Highest dynamic pressure", thick[T]), ("Gate: Let the tower go", tower_t), ("Cutoff", cut_t), ("Separation", cut_t + leave),
          ("No air: under twice the uncertainty of the reading", first(lambda r: r[Q] < 40, cut_t)[T]), ("100 km, upward", first(lambda r: r[HT] > 100e3, cut_t)[T]), ("Highest point", apex[T]),
          ("100 km, downward", first(lambda r: r[HT] < 100e3, apex[T])[T]), ("Through the air: 0.05 g", first(lambda r: r[G] > 0.05, apex[T])[T]), ("Highest load", heavy[T]),
          ("Gate: Open the drogue", flight["drogue"][0] if isinstance(flight["drogue"], tuple) else flight["drogue"]["t"]),
          ("Main parachute", flight["main"][0] if isinstance(flight["main"], tuple) else flight["main"]["t"]), ("Splashdown", land_t)]
print("\nThe flight, with the pitch table and the cutoff of the texts:")
for words, when in EVENTS:
    r = at(when)
    print(f"  {words:52} {int(when // 60):3}:{when % 60:04.1f}  {when:6.1f} s  {r[HT] / 1e3:6.1f} km  {r[Q]:9.0f} Pa  {r[G]:5.2f} g  {r[VR]:6.0f} m/s")
print(f"  highest point {apex[HT] / 1e3:.1f} km, down after {flight['land']['rng'] / 1e3:.0f} km")
print(f"  share of what a person stands: {mission.crew_ratio(flight['trace'])}")
asks = si(next(g for g in gates if g[3] == '"Let the tower go"')[6])
check(tower_t + asks < cut_t - 2, f"the tower's gate opens {cut_t - tower_t:.0f} s before the cutoff, and its bound of {asks:.0f} s ends before it")
check(heavy[G] < 15, "the load on the way down stays under 15 g")
sides = []
for a, b in zip(rec, rec[1:]):
    if a[VR] > 40 and b[T] < cut_t:
        slope = math.degrees(math.asin(max(-1, min(1, (b[HT] - a[HT]) / (b[T] - a[T]) / ((a[VR] + b[VR]) / 2)))))
        pitch = 90 - math.degrees(mission.tab(*flight["prog"], a[T]) - a[FAR] / 6371e3)
        sides.append((a[Q] * math.radians(abs(pitch - slope)), a[T], pitch - slope))
side = max(sides)
rule = next(si(test[1][2]) for _, test, words in ascent.limits if "sideways" in words)
text = (HERE.parent / "articles/07-vehicles.md").read_text()
built = float(re.search(r'"base\.first-hop"[\s\S]*?wind_allowance = "(\d+) Pa\*rad"', text)[1])
print(f"  highest pressure times angle: {side[0]:.0f} Pa rad at {side[1]:.0f} s, {side[2]:+.2f}°. Built for {built:.0f}, the rule stops at {rule:.0f}, which is {math.degrees(rule / thick[Q]):.1f}° at the highest pressure")
check(side[0] < built / 2, "in still air the table asks for less than half of what the hull is built for")
check(rule == 1.25 * built, "the rule for flying sideways stands at 1.25 times what the hull is built for, and it breaks at 1.4")
late = fly(h_drogue=latest)
wait = [r[T] for r in late["rec"] if r[T] > apex[T] and latest <= r[HT] <= drogue_at]
print(f"  from {drogue_at / 1e3:.1f} km to {latest / 1e3:.1f} km without the drogue: {wait[-1] - wait[0]:.1f} s")
more = fly(cut=cut_at + 30)
print(f"  with a cutoff of {(cut_at + 30) / 1e3:.2f} km/s: highest point {more['apo'][1] / 1e3:.0f} km, down {(more['land']['rng'] - flight['land']['rng']) / 1e3:.0f} km farther out")


def alone(when, calm):
    """The engine stops at `when` and the tower is gone. The capsule parts when thrust and air are gone. Returns the wait and the gap that is left."""
    i = next(i for i, r in enumerate(rec) if r[T] >= when)
    r, n = rec[i], rec[i + 1]
    up = (n[HT] - r[HT]) / (n[T] - r[T])
    along, high, booster, t, parted = math.sqrt(r[VR] ** 2 - up ** 2), r[HT], r[KG] - CAPSULE, 0.0, None
    while parted is None or t < parted + 30:
        q = 0.5 * mission.atm(high)[0] * (up * up + along * along)
        if parted is None and t >= 4.1 and q < calm:
            parted, gap = t, 0.0
            apart = hop.jn.d["push_impulse"] * (1 / CAPSULE + 1 / booster)
        if parted is not None:                       # the capsule takes the whole wind, the booster behind it none
            apart -= q * math.pi / 4 * SHIP["Dc"] ** 2 * 1.55 / CAPSULE * 0.02
            gap += apart * 0.02
            if gap < 0:
                return parted, None
        up -= 9.6 * 0.02
        high += up * 0.02
        t += 0.02
    return parted, gap


calm = next(si(s[2][2][2]) for s in walk(ascent.abort) if s[0] == "until")
longest = 0
for when in (tower_t, tower_t + 4, tower_t + asks, cut_t - 0.4):
    waited, gap = alone(when, calm)
    longest = max(longest, waited)
    print(f"  the engine fails at {when:.0f} s without the tower: the capsule parts {waited:.0f} s later" + (f" and is {gap:.0f} m ahead after 30 s" if gap else " and is pressed back"))
    check(gap, "and it gets clear")
check(alone(tower_t + asks, 1000)[1] is None, "at 1 kPa it would be pressed back")
check(longest < si(next(s for s in walk(ascent.abort) if s[0] == "until")[3][0]), f"the ending waits long enough for that: {longest:.0f} s")
check(at(cut_t + leave)[Q] < calm, "at the planned separation the air is thinner than that")
for s in walk(entry.abort):
    if s[0] == "until":
        outside, ram = s[2][1:]
        there = height_of(si(entry.givens[outside[2][1]][1]))
        now = min((r for r in rec if r[T] > apex[T]), key=lambda r: abs(r[HT] - there))
        print(f"  {phrase(outside)}: under {there / 1e3:.1f} km, with a ram pressure of {now[Q] / 1e3:.1f} kPa in this flight")
        check(now[Q] < si(ram[2]), f"there the ram pressure doesn't hold the parachute back: {phrase(ram)}")

# An abort on the pad: the escape motor (PRP-M14) lifts the capsule and the tower straight up.
mass, speed, high, t = CAPSULE + TOWER, 0.0, 0.0, 0.0
area = math.pi / 4 * SHIP["Dc"] ** 2
top = None
while high >= 0:
    push = 231e3 if t < 0.78 else 0.0
    if t > 3.0:
        mass = CAPSULE  # the ending lets the tower go 3 s after it fired
    if t < 60:
        drag = 0.5 * 1.2 * speed * abs(speed) * area * 1.05
    speed += ((push - drag) / mass - 9.81) * 0.01
    high += speed * 0.01
    t += 0.01
    if speed < 0 and top is None:
        top = (t, high)
print(f"  an abort on the pad, straight up: highest point {top[1]:.0f} m after {top[0]:.1f} s")
check(top[1] > 150, "that is high enough for the main parachute, whose pull has settled 125 m lower (BEN 7.9)")

# ------------------------------------------------------- 4. the ways out


def first_note(block, p, armed=True):
    """What a way out says (8.8): the first note, also of the text that is started or of the ending that an abort calls."""
    for s in block:
        if s[0] == "note":
            return s[2]
        if s[0] == "stop":
            return s[2]
        if s[0] == "abort":
            return first_note(p.abort, p, armed)
        if s[0] == "start":
            return first_note(texts[s[2]].body, texts[s[2]], armed)
        inner = {"step": lambda: s[3], "if": lambda: s[3] if armed else s[4], "together": lambda: s[2][0]}.get(s[0])
        found = inner and first_note(inner(), p, armed)
        if found:
            return found
    return None


print("\nThe ways out:")
for p in texts.values():
    for g in (s for s in every(p) if s[0] == "gate"):
        print(f"  {g[3]}: no go: {first_note(g[-1], p)}, within {phrase(g[6])}")
    says = [first_note(p.abort, p, armed) for armed in (True, False)]
    print(f"  ending of {title[p.id]}: {says[0]}" + (f" while the tower is armed, then {says[1]}" if says[0] != says[1] else ""))
table = " ".join(" ".join(r) for r in rows(section(D8, "8.8")))
for p in texts.values():
    for words in {first_note(g[-1], p) for g in every(p) if g[0] == "gate"} | {first_note(p.abort, p, armed) for armed in (True, False)}:
        if p is not drain:
            check(words.strip('".') in table, f"the table of 8.8 has {words}")
check(moment := next(s for s in walk(count.body) if s[0] == "gate"), "the go gate stands in the text that the Commit starts")

# -------------------------------------------------------- 5. the cockpit

WIDE, HIGH = (int(x) for x in re.search(r"It has (\d+) × (\d+) cells", D9.read_text(encoding="utf-8")).groups())
SEAT, INSTRUMENTS, LEAVES = ("guidance", "capsule", "jets", "chutes"), ("horizon", "pressure", "skin"), ("engine", "oxygen", "alcohol", "booster_guidance", "joint")
SIZE = {"command.guarded": (5, 2), "command.switch": (5, 2), "command.setting": (6, 2), "command.stick": (6, 2), "measure.level": (3, 4)}
tables9 = rows(section(D9, "9.3"))
bank_rows = {}
for r in tables9:
    if len(r) == 3 and re.match(r"\d", r[1]):
        bank_rows.setdefault(r[0], []).append(re.findall(r"`([^`]+)`", r[2]))
listed = {c for b in bank_rows.values() for r in b for c in r} | {"guidance.pitch_stick", "guidance.yaw_stick", "guidance.roll_stick"}
new = {r[0].strip("`") for r in rows(section(D8, "8.2"))[1:] if len(r) == 6}
lost = {c for c in new if not c.startswith(("pad.", "booster_guidance.", "joint."))} ^ {c for c in listed if not c.startswith(("booster_guidance.", "joint.")) and c != "attitude"}
check(not lost, "the banks of 9.3 hold every channel of 8.2 that is on board" + (f": {sorted(lost)}" if lost else ""))


def needs(c):
    """The width of a channel's name on its face, with the figure that a setting of an angle has beside it."""
    return 8 + stand["px"](short[c]) + (4 + stand["px"]("−180.0°") if kind[c] == "command.setting" and c.startswith("guidance") else 0)


def size(c):
    if c == "attitude":
        return (8, 8)
    k = kind[c]
    w, h = SIZE.get(k, (6, 4) if c in always else (5, 2))
    if k == "measure.level" and c not in always:
        w, h = 5, 2
    if len(states.get(c, [])) == 3:
        w = 7
    return (w + (c in new and needs(c) > w * stand["PIXELS"]), h)      # one cell more where the name needs it (5.5)


def bank(lines, limit=0):
    """Steps 2 to 4 of 5.6: rows of faces, lower faces stacked. And that of 9.5: a row stands beside the one above it if it is as high and both
    are together no wider than the limit. Returns the size of the bank."""
    sizes = []
    for r in lines:
        tall = max(size(c)[1] for c in r)
        x = col = down = 0
        for c in r:
            w, h = size(c)
            if down and down + h > tall:
                x, col, down = x + col, 0, 0
            col, down = max(col, w), down + h
        sizes.append([x + col, tall])
    out = []
    for w, h in sizes:
        if out and out[-1][1] == h and out[-1][0] + w <= limit:
            out[-1][0] += w
        else:
            out.append([w, h])
    return max(9, *(w for w, _ in out)), 1 + sum(h for _, h in out)


def carried(part):
    """What the cockpit has of a part that leaves (9.2)."""
    cs = [c for c in kind if c.startswith(part + ".")]
    return [c for c in cs if c in always or kind[c] == "command.guarded" or axis.get(c, "") not in ("", "–", "systems")]


for c in ("engine.start", "engine.shutdown", "engine.throttle"):
    axis[c] = "engine"
column = WIDE // 4
space = WIDE - column
widest = max(bank(bank_rows[p])[0] for p in SEAT)
banks = {p: bank(bank_rows[p], widest) for p in SEAT}
folded = {p: carried(p) for p in LEAVES}
banks |= {p: (11, 1 + len(c)) for p, c in folded.items()}
moved = [re.sub(r"\..*", "", s[2]) for p in texts.values() for s in walk(p.body) if s[0] in ("set", "do", "hold")]
order = sorted(banks, key=lambda p: (-banks[p][0], moved.index(p) if p in moved else 99))
notes = rows(section(D9, "9.9"))[1:]
lamps = [name for r in notes for name in r[1].split(", ")] + ["Oxygen gas", "Alcohol gas", "Oxygen level", "Alcohol level", "Chamber"]
told = {c for r in notes for c in re.findall(r"`([^`]+)`", r[0])}
silent = [c for c in kind if c in new and c in always and kind[c].startswith("measure.") and not c.startswith(("pad.", *INSTRUMENTS)) and c not in told]
check(not silent, "every reading that is always on the Console has its annunciator in 9.9" + (f": not {silent}" if silent else ""))
check(all(len(re.findall(r"`([^`]+)`", r[0])) in (0, len(r[1].split(", "))) for r in notes), "and each reading there has one name")
bars = math.ceil(len(lamps) / (WIDE // 5))
taken = [[False] * space for _ in range(HIGH - bars)]
places = {}
for p in order:
    w, h = banks[p]
    x, y = next((x, y) for y in range(HIGH) for x in range(space - w + 1) if y + h <= len(taken) and not any(taken[j][i] for j in range(y, y + h) for i in range(x, x + w)))
    places[p] = (x, y + bars, w, h)
    for j in range(y, y + h):
        taken[j][x:x + w] = [True] * w
low = max(y + h for x, y, w, h in places.values())
strips = (HIGH - low) // 3
gate_high = max(len(list(phrase(x) for x in (g[5][1:] if g[5][0] == "and" else [g[5]]))) for g in gates)
print(f"\nThe cockpit's panel: {WIDE} × {HIGH} cells, {WIDE * 16 / 1000:.2f} × {HIGH * 16 / 1000:.2f} m, a capital of {12 / 28 * 16 / 700 / 2 / math.tan(math.radians(30)) * 1080:.1f} pixels at 0.7 m")
LAYOUT = [f"{'annunciators':16} at {0:2},{0:2}   {WIDE:2} × {bars}    {len(lamps)} of them"]
for p in order:
    x, y, w, h = places[p]
    LAYOUT.append(f"{p:16} at {x:2},{y:2}   {w:2} × {h}" + ("" if p in SEAT else "    folded"))
each = min(6, (HIGH - low) // strips)
LAYOUT.append(f"{'strips':16} at {0:2},{low:2}   {space:2} × {strips * each}    {strips} of {each} rows")
LAYOUT.append(f"{'who flies':16} at {space:2},{bars:2}   {column:2} × 8")
gate_rows_all = 1 + gate_high + 1 + 1 + 2 + 2 + 2
LAYOUT.append(f"{'steps':16} at {space:2},{bars + 8:2}   {column:2} × {HIGH - bars - 8 - gate_rows_all}")
LAYOUT.append(f"{'gate':16} at {space:2},{HIGH - gate_rows_all:2}   {column:2} × {gate_rows_all}    {gate_high} limits at most")
print("\n".join("  " + x for x in LAYOUT))
check(strips >= 2 and HIGH - bars - 8 - gate_rows_all >= 6, "the panel has room for at least two strips and six rows of steps")
aboard = [c for p in SEAT for c in kind if c.startswith(p + ".")] + [c for p in folded for c in folded[p]]
hands = [c for c in aboard if kind[c].startswith("command.") and kind[c] != "command.stick"]
print(f"  {len(hands)} controls of the vehicle, the stick, the abort handle, go, no go, acknowledge, the table of who flies, the length of the strips: {len(hands) + 7}")
check(24 <= len(hands) + 7 <= 48, "that is a few dozen")
reach = math.hypot(WIDE * 0.016 / 2 + 0.2, HIGH * 0.016 / 2)
print(f"  the far corner is {math.hypot(reach, 0.75):.2f} m from the other shoulder")
px, cell = stand["px"], stand["PIXELS"]
tight = []
for c in aboard + [c for p in INSTRUMENTS for r in bank_rows[p] for c in r] + ["pad.clamps.release", "pad.wind"]:
    if c in names and c in new and needs(c) > size(c)[0] * cell:
        tight.append((short[c], round(needs(c)), size(c)[0] * cell))
    for state in states.get(c, []):
        if px(state) > 2 * cell:
            tight.append((c, state, round(px(state))))
tight += [n for n in lamps if 8 + px(n) > stand["LAMP"] * cell]
check(not tight, "every short name, state and annunciator fits its face" + (f": {tight}" if tight else ""))
check(len(set(lamps)) == len(lamps), "no two annunciators have the same name")

print("\nThe ground's Console, all banks folded (step 9 of 5.6):")
must = [c for c in kind if c in always or kind[c] == "command.guarded"]
parts = sorted({c.split(".")[0] for c in must} | {"guidance"} - {"nav"})
lines_ = len(must) + len({("guidance" if c.startswith("nav") else c.split(".")[0]) for c in must})
windows = {r[0]: tuple(int(x) for x in r[1].split(" × ")) for r in rows(section(HERE / "05-the-console.md", "5.6")) if re.match(r"\d+ × \d+, ", r[0])}
for w, h, text in ((1920, 1080, 0.75), (1920, 1080, 1), (1920, 1080, 1.5), (1920, 1080, 2), (1280, 720, 1), (1280, 720, 2), (1280, 800, 2), (1280, 1080, 2)):
    cw, ch = windows[f"{w} × {h}, {text:g}"]
    side = max(12, cw // 4)
    bars_ = math.ceil((len(lamps) + 15) / (cw // 5))
    cols = (cw - side) // 9
    room = cols * (ch - 3 - bars_)
    print(f"| {w} × {h}, {text:g} | {cw} × {ch} | {lines_} | {'yes' if room >= lines_ + cols else 'no, it scrolls'} |")

print(f"\n{len(bad)} failed" if bad else "\nall passed")
sys.exit(1 if bad else 0)
