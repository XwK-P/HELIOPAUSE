"""Checks the tables of docs/design/procedures. Evidence, not game code.

python3 docs/design/procedures/checks/check_procedures.py

1. Parses base.static-fire (02) by the grammar of docs/tech/05, section 5, and numbers its lines.
2. Compares every name in it with the controls, readings and figures of BEN.
3. Follows it in time for the supplied plan, a no go and a stop, and counts orders in each step.
4. Compares the tables of 04 and 05 with BEN.
5. Lays out the Console of the supplied article by the rules of 05, with the sizes that 05 gives, in many windows.
6. Measures every name against its face.

With "text" it stops after 3, with "draw" it draws one Console, with "rects" it lists the rectangles of all of them.
"""
import math
import re
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
BEN = HERE.parent / "articles"
bad = []


def check(ok, words):
    print(("pass  " if ok else "FAIL  ") + words)
    if not ok:
        bad.append(words)


def section(path, number):
    text = path.read_text(encoding="utf-8")
    m = re.search(rf"^## {re.escape(number)} .*?(?=^## |\Z)", text, re.S | re.M)
    return m.group(0)


def rows(text):
    """All table rows of a text as lists of cells, without the ruling lines."""
    out = []
    for line in text.splitlines():
        if line.startswith("|") and not re.match(r"^\|[-| ]+\|$", line):
            out.append([c.strip() for c in line.strip().strip("|").split("|")])
    return out


# ---------------------------------------------------------------- 1. the text

SOURCE = re.search(r"```\n(procedure .*?)```", (HERE / "02-the-static-fire.md").read_text(encoding="utf-8"), re.S).group(1)

UNIT = r"(?:(?:kg|min|bar|deg|[numckMGµ]?(?:mol|rad|Pa|Hz|ohm|Gy|Sv|[mgsAKNJWVL])|h|d|yr|t|AU|g0|%)(?:\^-?\d)?)"
UNITS = rf"{UNIT}(?:[*/]{UNIT})*"
TOKEN = re.compile(rf"""
    (?P<string>"[^"]*") | (?P<quantity>\d+(?:\.\d+)?\ ?(?:{UNITS})(?![A-Za-z0-9_]))
  | (?P<number>\d+(?:\.\d+)?) | (?P<address>[a-z][a-z0-9_]*(?:\[(?:\d+|\*)\])?(?:\.[a-z][a-z0-9_]*(?:\[(?:\d+|\*)\])?)*)
  | (?P<op><=|>=|[-+*/^()<>,=:?]) | (?P<space>\ +)""", re.X)

RESERVED = set("""procedure id language for vehicle site route runs board ground agency given limit else abort aim flyby
orbit place meeting with step set to var let do wait until hold at gate auto needs within burn by toward using if when
whenever together and quiet repeat times every start stop alert flight note forever most continue or not is table calls
design""".split())


class Text:
    """Lines of the text: indent, number of the line, tokens. Continuations are joined."""

    def __init__(self, source):
        self.lines = []
        for raw in source.splitlines():
            line = raw.split("#")[0].rstrip() if '"' not in raw else raw.rstrip()
            if not line.strip():
                continue
            indent = len(line) - len(line.lstrip())
            if self.lines and indent >= self.lines[-1][0] + 4:
                self.lines[-1][1] += " " + line.strip()
            else:
                self.lines.append([indent, line.strip()])


def tokens(line):
    out, i = [], 0
    while i < len(line):
        m = TOKEN.match(line, i)
        if not m:
            raise SyntaxError(f"at: {line[i:]}")
        if m.lastgroup != "space":
            out.append((m.lastgroup, m.group(0).strip()))
        i = m.end()
    return out


class Line:
    """One statement being parsed."""

    def __init__(self, text):
        self.t, self.i, self.text = tokens(text), 0, text

    def peek(self, *words):
        return [v for _, v in self.t[self.i:self.i + len(words)]] == list(words)

    def take(self, *words):
        if not self.peek(*words):
            return False
        self.i += len(words)
        return True

    def need(self, *words):
        if not self.take(*words):
            raise SyntaxError(f"'{' '.join(words)}' expected in: {self.text}")

    def kind(self, kind):
        k, v = self.t[self.i]
        if k != kind:
            raise SyntaxError(f"{kind} expected, found '{v}' in: {self.text}")
        self.i += 1
        return v

    def ident(self):
        out = self.kind("address")
        while self.peek("-"):
            self.i += 1
            out += "-" + self.kind("address")
        return out

    def end(self):
        if self.i != len(self.t):
            raise SyntaxError(f"too much in: {self.text}")

    # expressions
    def expr(self):
        return self.chain("or", lambda: self.chain("and", self.compare))

    def chain(self, word, part):
        items = [part()]
        while self.take(word):
            items.append(part())
        return items[0] if len(items) == 1 else (word, *items)

    def compare(self):
        if self.take("not"):
            return ("not", self.compare())
        left = self.sum()
        for op in ("<", "<=", ">", ">="):
            if self.take(op):
                return (op, left, self.sum())
        if self.take("is"):
            return ("is not" if self.take("not") else "is", left, self.sum())
        return left

    def sum(self):
        left = self.term()
        while self.peek("+") or self.peek("-"):
            op = self.kind("op")
            left = (op, left, self.term())
        return left

    def term(self):
        left = self.unary()
        while self.peek("*") or self.peek("/"):
            op = self.kind("op")
            left = (op, left, self.unary())
        return left

    def unary(self):
        if self.take("-"):
            return ("neg", self.unary())
        kind, value = self.t[self.i]
        self.i += 1
        if kind == "quantity" or kind == "number":
            return (kind, value)
        if kind == "address":
            if value in RESERVED:
                raise SyntaxError(f"'{value}' is reserved: {self.text}")
            if self.take("("):
                args = [self.expr()]
                while self.take(","):
                    args.append(self.expr())
                self.need(")")
                return ("call", value, *args)
            return ("name", value)
        if value == "(":
            inner = self.expr()
            self.need(")")
            return inner
        raise SyntaxError(f"'{value}' in: {self.text}")

    def bound(self):
        if self.take("forever"):
            return None
        self.need("at", "most")
        time = self.expr()
        self.need("else")
        return (time, "continue") if self.take("continue") else (time, ("abort", (self.need("abort"), self.kind("string"))[1]))


class Program:
    def __init__(self, source):
        self.lines, self.i, self.count, self.numbered = Text(source).lines, 0, 0, []
        head = [Line(self.next(0)) for _ in range(3)]
        head[0].need("procedure"), head[0].kind("string"), head[0].need("id")
        self.id = head[0].ident()
        head[0].need("language"), head[0].kind("number"), head[0].end()
        head[1].need("for", "vehicle")
        self.vehicle = head[1].ident()
        head[2].need("runs", "on")
        self.host = head[2].kind("address")
        self.givens, self.limits, self.abort, self.body = {}, [], [], []
        while self.i < len(self.lines):
            line = Line(self.lines[self.i][1])
            if line.take("given"):
                number = self.number()
                name = line.kind("address")
                line.need(":")
                kind = line.kind("address")
                line.need("=")
                self.givens[name] = (kind, line.expr(), number)
                line.end()
            elif line.take("limit"):
                number, test = self.number(), line.expr()
                line.need("else", "abort")
                self.limits.append((number, test, line.kind("string")))
                line.end()
            elif line.take("on", "abort", ":"):
                self.number()
                self.abort = self.block(2)
            else:
                break
        while self.i < len(self.lines):
            self.body.append(self.statement(0))

    def number(self):
        self.count += 1
        self.numbered.append((self.count, self.lines[self.i][1]))
        self.i += 1
        return self.count

    def next(self, indent):
        at, text = self.lines[self.i]
        if at != indent:
            raise SyntaxError(f"indent of: {text}")
        self.i += 1
        return text

    def block(self, indent):
        out = []
        while self.i < len(self.lines) and self.lines[self.i][0] == indent:
            out.append(self.statement(indent))
        if not out:
            raise SyntaxError("empty block")
        return out

    def statement(self, indent):
        if self.lines[self.i][0] != indent:
            raise SyntaxError(f"indent of: {self.lines[self.i][1]}")
        line = Line(self.lines[self.i][1])
        n = self.number()
        if line.take("step"):
            name = line.kind("string")
            line.need(":"), line.end()
            return ("step", n, name, self.block(indent + 2))
        if line.take("set"):
            what = line.kind("address")
            line.need("to")
            out = ("set", n, what, line.expr())
        elif line.take("do"):
            out = ("do", n, line.kind("address"))
        elif line.take("wait", "until"):
            test = line.expr()
            line.need(",")
            out = ("until", n, test, line.bound())
        elif line.take("wait"):
            out = ("wait", n, line.expr())
        elif line.take("note"):
            out = ("note", n, line.kind("string"))
        elif line.take("stop"):
            out = ("stop", n, line.kind("string"))
        elif line.take("gate"):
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
            line.need("else", ":"), line.end()
            return ("gate", n, how, name, calls, needs, within, self.block(indent + 2))
        else:
            raise SyntaxError(f"unknown statement: {line.text}")
        line.end()
        return out


program = Program(SOURCE)
print(f"\n{program.id}: {program.count} numbered lines, {len(program.givens)} given, {len(program.limits)} limit")
for n, words in program.numbered:
    print(f"  {n:3} {words[:110]}")
every = [w for _, w in program.numbered]
check(all(len(l) <= 100 for l in SOURCE.splitlines()), "no line of the text is longer than 100 characters")

blocks = re.findall(r"```\n(.*?)```", (HERE / "02-the-static-fire.md").read_text(encoding="utf-8"), re.S)[1:]
for b in blocks:
    changed = SOURCE.replace("  wait duration\n", b) if b.startswith("  ") else SOURCE.replace("# The ending,", b + "\n# The ending,")
    try:
        ok = changed != SOURCE and Program(changed).count > 0
    except SyntaxError as e:
        ok = print(e)
    check(ok, "this change parses in its place: " + " ".join(b.split())[:70])

# ------------------------------------------------------- 2. the names against BEN


def names(node, out):
    if isinstance(node, (tuple, list)):
        if node and node[0] == "name":
            out.append(node[1])
        for n in node:
            names(n, out)
    return out


def channel_rows(doc, number):
    """id -> the row, for each table of the section that begins with ids in code marks."""
    out = {}
    for r in rows(section(BEN / doc, number)):
        for name in re.findall(r"`([a-z_]+)`", r[0]):
            out[name] = r
    return out


engine_c = channel_rows("03-liquid-engine.md", "3.8")
engine_r = channel_rows("03-liquid-engine.md", "3.9")
tank_c = channel_rows("04-tank.md", "4.7")
tank_r = channel_rows("04-tank.md", "4.8")
stand_all = channel_rows("05-a-firing.md", "5.3")
STAND_C = ["power", "oxygen_fill", "alcohol_fill", "oxygen_load", "alcohol_load", "oxygen_drain", "alcohol_drain", "deluge"]
STAND_R = ["thrust", "outside_pressure", "outside_temp", "nitrogen_pressure", "deluge_flow", "nitrogen_gauge", "air_thermometer"]
missing = [n for n in STAND_C + STAND_R if n not in stand_all]
print("\nchannels of the stand that BEN 5.3 doesn't list yet:", ", ".join(missing) or "none")
check(set(missing) <= {"oxygen_load", "alcohol_load"}, "every other channel of the stand is in BEN 5.3")
controls = {f"engine.{c}" for c in engine_c} | {f"{t}.{c}" for t in ("oxygen", "alcohol") for c in tank_c} | {f"stand.{c}" for c in STAND_C}
readings = {f"engine.{c}" for c in engine_r} | {f"{t}.{c}" for t in ("oxygen", "alcohol") for c in tank_r} | {f"stand.{c}" for c in STAND_R}
no_power = {"oxygen.gas_gauge", "alcohol.gas_gauge", "stand.nitrogen_gauge", "stand.air_thermometer"}
fewest = {f"engine.{c}": int(r[4].split(",")[0]) for c, r in engine_r.items()}
fewest |= {f"{t}.{c}": int(r[4].split(",")[0]) for t in ("oxygen", "alcohol") for c, r in tank_r.items()}
figures = {f"engine.design.{f}" for f in channel_rows("03-liquid-engine.md", "3.5")} | {f"engine.design.{f}" for f in channel_rows("03-liquid-engine.md", "3.3")}
figures |= {f"{t}.design.{f}" for t in ("oxygen", "alcohol") for f in channel_rows("04-tank.md", "4.5")}
STATES = {"open", "shut", "on", "off"}


def flat(block):
    for s in block:
        yield s
        for part in s:
            if isinstance(part, list) and part and isinstance(part[0], tuple):
                yield from flat(part)


everything = list(flat(program.abort)) + list(flat(program.body))
written = {s[2] for s in everything if s[0] in ("set", "do")}
read = set()
for _, test, _ in program.limits:
    read |= set(names(test, []))
for s in everything:
    if s[0] in ("set", "wait", "until", "gate"):
        read |= set(names(s[2:], [])) if s[0] != "gate" else set(names(s[5], []) + names(s[6], []))
read -= STATES | set(program.givens)
check(written <= controls, f"each of the {len(written)} controls it moves exists")
check(read <= readings | figures, "each reading and each figure of the design it names exists: " + ", ".join(sorted(read)))
used = read & readings
check(all(fewest.get(c, 1) >= 1 for c in used) and not used & no_power, "it reads only what no engine, tank or stand can be without: " + ", ".join(sorted(used)))
check(not (set(program.givens) & RESERVED), "no value of the plan has a reserved name")

plan = {r[0].strip("`"): (r[2], r[4].strip("`")) for r in rows(section(BEN / "05-a-firing.md", "5.4")) if r[0].startswith("`") and len(r) == 5}
norm = lambda s: float(re.match(r"[-−]?[\d,.]+", s).group(0).replace("−", "-").replace(",", ""))


def value(node):
    if node[0] == "neg":
        return -value(node[1])
    return float(re.match(r"[\d.]+", node[1]).group(0))


check({k: norm(v[0]) for k, v in plan.items()} == {k: value(v[1]) for k, v in program.givens.items()}, f"the {len(plan)} values of the plan have the names, the order and the defaults of BEN 5.4")

ending = [(s[0], *s[2:]) for s in program.abort]
last = [(s[0], *s[2:]) for s in program.body[-1][3]]
check(ending[-len(last):] == last, "the ending finishes with the same orders in the same order as the last step")

# ------------------------------------------------------------- 3. the text in time

SECONDS = {"s": 1.0, "min": 60.0, "h": 3600.0}
CAPACITY = {"oxygen": 1723.0, "alcohol": 1332.0}  # BEN 4.5
FILL = 10.0  # kg/s, BEN 5.3


def seconds(node, given):
    if node[0] == "name":
        return given[node[1]]
    number, unit = re.match(r"([\d.]+) ?(\w+)", node[1]).groups()
    return float(number) * SECONDS[unit]


def follow(answer, given, stop_after=None):
    """The orders in time, for tanks that fill and drain at one rate. Returns the orders and the moments."""
    state = {"stand.power": "on", "oxygen.vent": "open", "alcohol.vent": "open"}
    state |= {c: "shut" for c in ("oxygen.feed_valve", "alcohol.feed_valve", "stand.oxygen_drain", "stand.alcohol_drain")}
    state |= {c: "off" for c in ("oxygen.gas_supply", "alcohol.gas_supply", "stand.oxygen_fill", "stand.alcohol_fill", "stand.deluge")}
    state |= {"engine.throttle": 1.0, "engine.mixture_trim": 0.0, "engine.igniter_delay": -0.2, "oxygen.gas_setting": 2.4, "alcohol.gas_setting": 2.2,
              "stand.oxygen_load": CAPACITY["oxygen"], "stand.alcohol_load": CAPACITY["alcohol"]}
    clock, orders, marks = 0.0, [], {}

    class End(Exception):
        pass

    def order(n, what, to):
        if what in ("engine.start", "engine.shutdown"):
            orders.append((round(clock, 2), n, what, ""))
            return
        if state.get(what) != to:
            state[what] = to
            orders.append((round(clock, 2), n, what, to))

    def run(block):
        nonlocal clock
        for s in block:
            if s[0] == "step":
                marks[s[2]] = clock
                run(s[3])
            elif s[0] == "set":
                to = s[3][1] if s[3][0] == "name" and s[3][1] in STATES else given.get(s[3][1], s[3]) if s[3][0] == "name" else s[3]
                order(s[1], s[2], to)
            elif s[0] == "do":
                if s[2] == "engine.start":
                    marks["start"] = clock
                if s[2] == "engine.shutdown":
                    marks.setdefault("stop", clock)
                order(s[1], s[2], "")
            elif s[0] == "wait":
                clock += seconds(s[2], given)
                if stop_after is not None and "start" in marks and clock - marks["start"] > stop_after and "aborted" not in marks:
                    clock = marks["start"] + stop_after
                    marks["aborted"] = clock
                    run(program.abort)
                    raise End
            elif s[0] == "until":
                # both waits of the text end 0.01 of full before the load, or before empty
                moved = max(given[f"{t}_load"] - 0.01 * CAPACITY[t] for t in CAPACITY) / FILL
                clock = clock + moved if "gate" in marks else max(clock, marks['"Cool the pump and fill the tanks"'] + moved)
            elif s[0] == "gate":
                marks["gate"] = clock
                if answer == "no go":
                    run(s[7])
            elif s[0] == "stop":
                raise End

    try:
        run(program.body)
    except End:
        pass
    marks["end"] = clock
    return orders, marks


given = {k: value(v[1]) for k, v in program.givens.items()}
counts = [(int(r[1]), int(r[2])) for r in rows(section(HERE / "02-the-static-fire.md", "2.3"))[1:]]
for title, answer, stop in (("go", "go", None), ("no go", "no go", None), ("stopped by hand 10 s after the start", "go", 10.0)):
    orders, marks = follow(answer, given, stop)
    zero = marks.get("start", marks["gate"])
    print(f"\n{title}: {len(orders)} orders that change something. The gate opens {marks['gate']:.0f} s after the run began. Times from the {'start command' if 'start' in marks else 'no go'}:")
    for t, n, what, to in orders:
        print(f"  {t - zero:8.1f}  line {n:2}  {what} {to}")
    print(f"  {marks['end'] - zero:8.1f}  the run ends")
    worst = max(sum(1 for o in orders if o[0] == t) for t in {o[0] for o in orders})
    check(worst <= 16, f"at most {worst} orders fall on one moment, and 16 are allowed")
    check((len(orders), worst) == counts.pop(0), "the row of 2.3 says the same")
    if answer == "go" and not stop:
        printed = {}
        for r in rows(section(HERE / "02-the-static-fire.md", "2.2"))[1:]:
            if re.fullmatch(r"\**[−0-9]+( s)?\**", r[1]) and r[3]:
                first, *rest = [int(x) for x in re.findall(r"\d+", r[3])]
                printed[float(re.sub(r"[^−0-9]", "", r[1]).replace("−", "-"))] = set(range(first, (rest or [first])[0] + 1))
        real = {}
        for t, n, *_ in orders:
            real.setdefault(round(t - marks["start"], 2), set()).add(n)
        real = {t: v for t, v in real.items() if t > -20}
        check(all(real[t] <= printed.get(t, set()) for t in real) and set(real) == set(printed), "the times and lines of 2.2 are those of the text")
        words = dict(program.numbered)
        check(words[75] == "wait duration" and words[76] == "do engine.shutdown" and words[48].startswith("gate"), "the lines that the documents name are those lines")
        check(f"text of {program.count} numbered lines" in (HERE / "README.md").read_text(encoding="utf-8"), "the README counts the lines right")


def most_at_once(block, best=0, now=0):
    """Orders between two waits if every control stood elsewhere."""
    for s in block:
        if s[0] in ("set", "do"):
            now += 1
        elif s[0] in ("wait", "until", "gate"):
            best, now = max(best, now), 0
            if s[0] == "gate":
                b, _ = most_at_once(s[7])
                best = max(best, b)
        elif s[0] == "step":
            best, now = most_at_once(s[3], best, now)
        best = max(best, now)
    return best, now


m = max(most_at_once(program.body)[0], most_at_once(program.abort)[0])
check(m <= 16, f"also if every control stood elsewhere: at most {m} orders at once")

print("\nthe rows of the gate and of the rule, for the supplied plan")
for tank, load in (("oxygen", given["oxygen_load"]), ("alcohol", given["alcohol_load"])):
    print(f"  {tank} level: {load / CAPACITY[tank]:.3f}")
print(f"  chamber pressure: {1.2 * 16:.1f} bar")
stay = {"oxygen": 50.0, "alcohol": 38.0}  # BEN 5.2
flow = {"oxygen": 25.4, "alcohol": 19.5}  # BEN 3.5
for t in stay:
    print(f"  {t}: what can't be drawn is {stay[t] / CAPACITY[t]:.3f} of full, and a shutdown takes {1.05 * flow[t] / CAPACITY[t]:.3f} more")

if len(sys.argv) > 1 and sys.argv[1] == "text":
    sys.exit(bool(bad))

# ------------------------------------------------ 4. the tables of 04 and 05

LAMPS_TEXT = section(HERE / "04-running-a-test.md", "4.6")
lamps = {}  # channel -> (caution, warning)
for r in rows(LAMPS_TEXT)[1:]:
    for name in re.findall(r"`([a-z_{}]+\.[a-z_]+)`", r[0]):
        for real in ([name.replace("{tank}", t) for t in ("oxygen", "alcohol")] if "{tank}" in name else [name]):
            lamps[real] = (r[2] not in "–", r[3] not in "–")
check(set(lamps) <= readings, f"each of the {len(lamps)} readings with a caution or warning exists")
FITTED = {f"engine.{c}": int(r[5]) for c, r in engine_r.items()} | {f"{t}.{c}": int(r[5]) for t in ("oxygen", "alcohol") for c, r in tank_r.items()}
ALWAYS = {f"engine.{c}" for c, r in engine_c.items() if r[6] == "yes"} | {f"{t}.{c}" for t in ("oxygen", "alcohol") for c, r in tank_c.items() if r[6] == "yes"}
ALWAYS |= {f"stand.{c}" for c in STAND_C if stand_all.get(c, [""] * 6)[5] == "yes"} | {"engine.chamber_pc", "stand.thrust"}
ALWAYS |= {f"{t}.{c}" for t in ("oxygen", "alcohol") for c in ("gas_pressure", "level")}
GUARDED = {"engine.start", "engine.shutdown"}
check(ALWAYS - controls <= set(lamps), "every reading that is always on the Console has a caution for its loss")

BANKS_TEXT = section(HERE / "05-the-console.md", "5.4")
banks = {}  # bank -> rows of channels, for the supplied article
for r in rows(BANKS_TEXT)[1:]:
    names_in_row = re.findall(r"`([a-z_{}]+\.[a-z_{}]+)`", r[2])
    for bank in (("oxygen", "alcohol") if r[0] == "each tank" else (r[0],) if r[0] else ()):
        banks.setdefault(bank, [])
        banks[bank].append([n.replace("{tank}", bank).replace("{liquid}", bank) for n in names_in_row])
placed = [n for b in banks.values() for row in b for n in row]
check(len(placed) == len(set(placed)), f"none of the {len(placed)} channels of 5.4 stands twice")
offered = (controls | readings) - no_power
check(set(placed) == offered, "every channel that belongs on a Console stands in one bank" + ("" if set(placed) == offered else f": {sorted(set(placed) ^ offered)}"))

ANSWERS = {}
for r in rows(section(HERE / "05-the-console.md", "5.3"))[1:]:
    for c in re.findall(r"`([a-z_{}]+\.[a-z_]+)`", r[0]):
        for t in ("oxygen", "alcohol"):
            side = {"oxygen": "oxygen", "alcohol": "fuel"}[t]
            swap = lambda n: n.replace("{tank}", t).replace("{side}", side)
            ANSWERS[swap(c)] = [swap(a) for a in re.findall(r"`([a-z_{}]+\.[a-z_]+)`", r[1])]
check(set(ANSWERS) == controls, "every control has a line in the table of answers" + ("" if set(ANSWERS) == controls else f": {sorted(set(ANSWERS) ^ controls)}"))
where = {n: b for b, rs in banks.items() for row in rs for n in row}


def by_rule(bank):
    """5.4: the rows of the file, then each control of another file directly before its first answer, in the order of 5.3."""
    own = [[n for n in row if n.split(".")[0] == bank] for row in banks[bank]]
    for c in (c for c in ANSWERS if ANSWERS[c] and where[c] == bank and c.split(".")[0] != bank):
        for row in own:
            if ANSWERS[c][0] in row:
                row.insert(row.index(ANSWERS[c][0]), c)
    return own


other = [b for b in banks if by_rule(b) != banks[b]]
check(not other, "the rows of 5.4 follow from the rows of the files by its rule" + (f": {other}, {[by_rule(b) for b in other]}" if other else ""))
apart = [c for c, a in ANSWERS.items() if a and where[c] != where[a[0]]]
check(not apart, "every control stands in the bank of its first answer" + ("" if not apart else f": {apart}"))

# ------------------------------------------------ 5. the Console at eight sizes

D3, D5 = HERE / "03-commit-gates.md", HERE / "05-the-console.md"
numbers = lambda s: [float(x) for x in re.findall(r"\d+(?:\.\d+)?", s)]
words_of = lambda p, no: section(p, no).split("\n", 1)[1]
found = re.search(r"smaller of (\d+) pixels × \(the larger of ([\d.]+) and height of the window / (\d+) × text size\) and width of the window / (\d+)", section(D5, "5.1"))
PIXELS, TEXT_LEAST, LINES, ACROSS = (float(x) for x in found.groups())
region = {r[0].lstrip("— "): r[2] for r in rows(section(D5, "5.2"))[1:]}
TOP, CAPTIONS = (int(x) for x in numbers(region["The frame"]))
LAMP = int(numbers(region["Annunciators"])[1])
RIGHT_LEAST = int(numbers(region["The right column"])[-1])
STEPS_LEAST = int(numbers(region["the gate panel"])[-1])
STRIP_LEAST, STRIP_MOST = (int(x) for x in numbers(region["strips of time"]))
FACES = {r[0]: r[2] for r in rows(section(D5, "5.5"))[1:] if len(r) == 4}
SIZE = {k: tuple(int(x) for x in v.split(" × ")) for k, v in FACES.items() if re.fullmatch(r"\d+ × \d+", v)}
LINE_LEAST, LINE = (int(x) for x in numbers(FACES["Line"])[:2])
together = " ".join(words_of(D5, "5.6").split())
check(f"at least {LINE_LEAST} cells" in together and f"It is {LINE} cells wide" in together and f"with {LINE_LEAST} cells each" in together, f"5.6 and 5.5 give a line the same width, {LINE_LEAST} to {LINE} cells")
check(RIGHT_LEAST + 2 * LINE_LEAST <= ACROSS, f"{ACROSS:.0f} cells across hold the right column and two columns of lines")
GAUGE, BOTTLES = (int(numbers(f)[0]) for f in re.search(r'"Gauge" and "Air" are (\d) cells wide, "Bottles" is (\d)', words_of(D5, "5.9")).groups())
GAUGES = {"oxygen": [("Gauge", GAUGE)], "alcohol": [("Gauge", GAUGE)], "engine": [], "stand": [("Bottles", BOTTLES), ("Air", GAUGE)]}
STRIPS = ["engine.chamber_pc", "stand.thrust", "engine.throat_wall_temp", "oxygen.level", "alcohol.level"]
SUPPLIED = dict(FITTED)
kind_of = {f"engine.{c}": r[2] for c, r in engine_c.items()} | {f"{t}.{c}": r[2] for t in ("oxygen", "alcohol") for c, r in tank_c.items()}
kind_of |= {f"stand.{c}": stand_all[c][2] for c in STAND_C if c in stand_all} | {"stand.oxygen_load": "`command.setting`", "stand.alcohol_load": "`command.setting`"}


def face_name(name):
    if name in controls:
        return {"`command.guarded`": "Guarded switch", "`command.switch`": "Switch", "`command.setting`": "Setting"}[kind_of[name]]
    if name in ALWAYS:
        return "Level" if name.endswith(".level") else "Gauge"
    return "Figure"


check({c for c in controls if face_name(c) == "Guarded switch"} == GUARDED, "the guarded controls are the start and the stop of the engine")


def shown(name):
    """Step 1: controls, readings always there, answers, and readings with a caution."""
    return FITTED.get(name, 1) > 0 and (name in controls or name in ALWAYS or name in lamps or any(name in a for a in ANSWERS.values()))


def open_bank(bank):
    """Steps 2 to 4. The places of the faces of an open bank: name -> x, y, w, h. Returns places, width, height."""
    places, y, width = {}, 1, LINE_LEAST
    for row in banks[bank]:
        faces = [(n, *SIZE[face_name(n)]) for n in row if shown(n)]
        if not faces:
            continue
        tall, x, half = max(h for *_, h in faces), 0, None
        for n, w, h in faces:
            if h < tall and half:
                x0, w0 = half
                places[n] = (x0, y + 2, w, h)
                x, half = x0 + max(w0, w), None
            else:
                places[n] = (x, y, w, h)
                half = (x, w) if h < tall else None
                x += w
            width = max(width, x)
        y += tall
    return places, width, y


def lines_of(bank):
    return [n for row in banks[bank] for n in row if n in ALWAYS or n in GUARDED]


def unnamed(own, most):
    """5.4 for channels that no row names: the controls of other files in their places, then rows whose faces add up to at most so many cells."""
    order = list(own)
    for c in (c for c in ANSWERS if ANSWERS[c] and ANSWERS[c][0] in own and c not in own):
        order.insert(order.index(ANSWERS[c][0]), c)
    out, wide = [[]], 0
    for n in order:
        w = SIZE[face_name(n)][0] if shown(n) else 0
        if wide + w > most:
            out.append([])
            wide = 0
        out[-1].append(n)
        wide += w
    return out


MOST = int(numbers(re.search(r"add up to more than (\d+) cells", section(D5, "5.4")).group(1))[0])
bare = unnamed([f"engine.{c}" for c in engine_c] + [f"engine.{c}" for c in engine_r], MOST)
kept, banks["engine"] = banks["engine"], bare
_, bare_w, bare_h = open_bank("engine")
banks["engine"] = kept
print("\nthe supplied engine without [console] (PAC-20):")
for row in bare:
    print("  " + ", ".join(n for n in row if shown(n)))
check(bare_w <= MOST and f"The first is {bare_w} × {bare_h} cells" in section(HERE / "06-checks-and-open-points.md", "6.1"), f"its bank is {bare_w} × {bare_h} cells, as PAC-20 says")


# step 5: the groups, in the order in which the text first moves a control of theirs
GROUPS = [["oxygen", "alcohol"], ["engine"], ["stand"]]
moved = [where[s[2]] for s in flat(program.body) if s[0] in ("set", "do")]
first = lambda b: moved.index(b) if b in moved else len(moved)
FAMILIES = sorted((sorted(g, key=first) for g in GROUPS), key=lambda g: min(first(b) for b in g))
print("\nthe order of the banks:", "; ".join(" and ".join(g) for g in FAMILIES))


def shrink(parts, room, order):
    """Gives up one row at a time, always from the first part of the order that has more than its least."""
    now = {k: most for k, (most, least) in parts.items()}
    for k in order:
        while sum(now.values()) > room and now[k] > parts[k][1]:
            now[k] -= 1
    return now


def gate_rows(limits, room):
    parts = {r[0]: (limits if r[3].startswith("one for each") else int(r[3]), int(r[4])) for r in rows(section(D3, "3.4"))[1:]}
    return shrink(parts, room, ["What it spends", "The Call", "The answer", "The rows (3.3)"])


def commit_rows(changed, past, room, busy=False):
    each = {"The plan": changed, "Lines past their limit": past}
    parts = {r[0]: (max(1, each[r[0]]) if r[0] in each else int(numbers(r[2])[-1 if busy else 0]), 1 if r[0] == "An open Inquiry that this answers" else int(r[3])) for r in rows(section(D3, "3.2"))[1:] if len(r) == 4}
    return shrink(parts, room, ["What it costs", "The plan", "Lines past their limit", "Article and units", "The Call", "The answer"])


def lines_list(left):
    """Step 9: the items in columns. Returns the columns and the width of one."""
    across = left // LINE_LEAST
    height = 0
    while True:
        height += 1
        cols = [[]]
        for b in [b for g in FAMILIES for b in g]:
            for item in [("title", b)] + lines_of(b):
                if len(cols[-1]) == height:
                    cols.append([] if isinstance(item, tuple) else [("title", b, len(cols))])
                cols[-1].append(item)
        if len(cols) <= across and max(map(len, cols)) <= height:
            return cols, min(LINE, left // across), height


def layout(px_w, px_h, text, limits=3):
    cell = min(PIXELS * max(TEXT_LEAST, px_h / LINES * text), px_w / ACROSS)
    W, H = int(px_w / cell + 1e-6), int(px_h / cell + 1e-6)
    n_lamps = [n for b in ("oxygen", "alcohol", "engine", "stand") for row in banks[b] for n in row if n in lamps and FITTED.get(n, 1) > 0]
    times = [n for n in STRIPS if FITTED.get(n, 1) > 0]
    per_line = W // LAMP
    lamp_lines = math.ceil(len(n_lamps) / per_line)
    right = max(RIGHT_LEAST, W // 4)
    left, top, room = W - right, TOP + lamp_lines, H - TOP - lamp_lines - CAPTIONS
    folded = set()

    def size(group):
        """Width and height of a group in a column of its own."""
        opened = [(LINE, 1 + len(lines_of(b))) if b in folded else open_bank(b)[1:] for b in group]
        return max(w for w, _ in opened), sum(h for _, h in opened)

    def fits(cols):
        return sum(c[1] for c in cols) <= left and max(c[2] for c in cols) <= room - STRIP_LEAST

    while True:
        cols = [[list(g), *size(g)] for g in FAMILIES]  # step 5
        while len(cols) > 1 and sum(c[1] for c in cols) > left:  # step 6
            last = cols.pop()
            to = min(cols, key=lambda c: c[2])
            to[0] += last[0]
            to[1], to[2] = max(to[1], last[1]), to[2] + last[2]
        still = [g for g in FAMILIES if not set(g) <= folded]
        if fits(cols) or not still:
            break
        alone = [g for g in still if not fits([[g, *size(g)]])]  # step 7
        free = [g for g in still if not GUARDED & {n for b in g for row in banks[b] for n in row}]
        folded |= set((alone or free or still)[0])
    running = not fits(cols)
    rects = {}
    if running:  # step 9
        cols, wide, height = lines_list(left)
        for i, col in enumerate(cols):
            for j, item in enumerate(col):
                rects[item] = (i * wide, top + j, wide, 1)
    else:
        x, height = 0, max(c[2] for c in cols)
        for names_, w, h in cols:
            y = top
            for b in names_:
                if b in folded:
                    for i, item in enumerate([("title", b)] + lines_of(b)):
                        rects[item] = (x, y + i, LINE, 1)
                    y += 1 + len(lines_of(b))
                else:
                    places, bw, bh = open_bank(b)
                    rects[("title", b)] = (x, y, bw, 1)
                    for n, (px, py, pw, ph) in places.items():
                        rects[n] = (x + px, y + py, pw, ph)
                    y += bh
            x += w
    strips = max(0, min(len(times), (room - height) // STRIP_LEAST))
    strip_h = min(STRIP_MOST, (room - height) // strips) if strips else 0
    for i in range(strips):
        rects[("strip", times[i])] = (0, top + height + i * strip_h, left, strip_h)
    parts = gate_rows(limits, room - STEPS_LEAST)
    gate = sum(parts.values())
    rects[("panel", "gate")] = (left, H - CAPTIONS - gate, right, gate)
    rects[("panel", "steps")] = (left, top, right, room - gate)
    for i, n in enumerate(n_lamps):
        rects[("annunciator", n)] = (i % per_line * LAMP, TOP + i // per_line, LAMP, 1)
    rects[("frame", "top")], rects[("frame", "captions")] = (0, 0, W, TOP), (0, H - CAPTIONS, W, CAPTIONS)
    for (kind, b, *again), (x, y, w, _) in [(k, v) for k, v in rects.items() if k[0] == "title"]:  # 5.4 and 5.9: the controls of a title row
        x += w - 1
        rects[("control", "fold " + b, *again)] = (x, y, 1, 1)
        for name, wide in reversed(GAUGES[b]) if not again else ():
            x -= wide
            rects[("control", name + " " + b)] = (x, y, wide, 1)
    return dict(W=W, H=H, cell=cell, right=right, room=room, folded=[b for b in banks if b in folded], running=running, height=height, strips=strips,
                strip_h=strip_h, lamp_lines=lamp_lines, lamps=len(n_lamps), rects=rects, gate=gate, limits=parts["The rows (3.3)"], steps=room - gate)


def whole(r):
    """What is wrong with a layout: what is missing, whether something sticks out, whether something overlaps, whether a panel is too low."""
    rects = r["rects"]
    need = (ALWAYS | GUARDED) & set(placed)
    inside = all(x >= 0 and y >= 0 and x + w <= r["W"] and y + h <= r["H"] - (0 if k == ("frame", "captions") else CAPTIONS) and w > 0 and h > 0 for k, (x, y, w, h) in rects.items())
    seen, clash = set(), False
    for x, y, w, h in (v for k, v in rects.items() if k[0] != "control"):  # these stand in their title rows
        cells = {(cx, cy) for cx in range(x, x + w) for cy in range(y, y + h)}
        clash |= bool(cells & seen)
        seen |= cells
    return sorted(need - {k for k in rects if isinstance(k, str)}), not inside, clash, r["steps"] < STEPS_LEAST


print("\nthe Console of the supplied article")
print("  window       text  cells   rows of annunciators  folded banks               strips     steps, gate")
written_sizes = [(*(int(x) for x in numbers(r[0])[:2]), float(r[1]), r[2]) for r in rows(section(D5, "5.1"))[1:]]
SIZES = [s[:3] for s in written_sizes]
for size in SIZES:
    r = layout(*size)
    print(f"  {size[0]}x{size[1]:<5} {size[2]:>4}  {r['W']}x{r['H']}   {r['lamp_lines']} for {r['lamps']:<15} {(', '.join(r['folded']) or 'none') + (', one list' if r['running'] else ''):<26} {r['strips']} of {r['strip_h']}       {r['steps']}, {r['gate']}")
check(all((r := layout(*s[:3])) and s[3] == f"{r['W']} × {r['H']}" for s in written_sizes), f"the {len(SIZES)} rows of 5.1 follow from its rule")
least = {c: n for c, n in fewest.items()}
most = {c: max(n, 1) for c, n in SUPPLIED.items()}
windows = sorted(set(SIZES) | {(w, h, t / 4) for w in (1280, 1440, 1920, 2560, 3440, 3840) for h in (720, 800, 1080, 1440, 2160) for t in range(3, 9)})
wrong, crowded = [], []
for sensors, change in (("supplied", {}), ("fewest", least), ("most", most)):
    FITTED = SUPPLIED | change
    for limits in (1, 3, 12):
        for size in windows:
            r = layout(*size, limits)
            if any(w := whole(r)):
                wrong.append((sensors, limits, size, w))
            if r["limits"] < min(limits, 3):
                crowded.append((sensors, limits, size))
FITTED = SUPPLIED
check(not wrong, f"with the supplied, the fewest and the most sensors, with gates of 1, 3 and 12 limits, in {len(windows)} windows: the {len((ALWAYS | GUARDED) & set(placed))} controls and readings that must always be there are in view without scrolling, nothing overlaps, and the steps panel has its {STEPS_LEAST} rows" + (f": {wrong[:4]}" if wrong else ""))
check(not crowded, "in all of them the gate panel shows at least three limits" + (f": {crowded[:4]}" if crowded else ""))
room = min(layout(*size)["room"] for size in windows) - STEPS_LEAST
check(all(sum(commit_rows(c, p, room, busy).values()) <= room for c in (0, 1, 8) for p in (0, 1, 14) for busy in (False, True)), f"the panel of the starting Commit fits into the {room} rows that the lowest window leaves it")
written_down = {(r[0], r[1]): r for r in ([c.strip() for c in x] for x in ([r[0].split(",")[0], r[0].split(",")[1], *r[1:]] for r in rows(section(D5, "5.6"))[1:]))}
for size in SIZES:
    r = layout(*size)
    row = written_down.get((f"{size[0]} × {size[1]}", f"{size[2]:g}"), [])
    folded = "all, one list" if r["running"] else "all" if len(r["folded"]) == len(banks) else "none" if not r["folded"] else ", ".join(r["folded"])
    now = [f"{r['W']} × {r['H']}", folded, f"{r['strips']} of {r['strip_h']} rows" if r["strips"] else "none", str(r["steps"])]
    check(row[2:] == now, f"the row of 5.6 for {size[0]} × {size[1]} at {size[2]:g}" + ("" if row[2:] == now else f": {row[2:]} and not {now}"))

# ------------------------------------------------------ 6. the names on the faces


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
    unknown = lambda c: not letters.get(ord(c))

    def width(words, height):
        assert not any(unknown(c) for c in words), f"a letter of '{words}' isn't in the face"
        return sum(u16(table["hmtx"] + 4 * min(letters[ord(c)], wide - 1)) for c in words) * height / capital

    return width


width = lettering(HERE.parents[2] / "crates/helio-ui/fonts/B612-Regular.ttf")
CAPITAL = numbers(re.search(r"A capital is (\d+) of", section(D5, "5.1")).group(1))[0]
px = lambda s: width(s, CAPITAL)
short = {}
for r in rows(section(D5, "5.5"))[1:]:
    if len(r) == 2:
        for c in re.findall(r"`([a-z_{}]+\.[a-z_]+)`", r[0]):
            for t in ("oxygen", "alcohol"):
                short[c.replace("{tank}", t)] = r[1]
check(set(short) == offered, f"each of the {len(offered)} channels has a short name" + ("" if set(short) == offered else f": {sorted(set(short) ^ offered)}"))
twice = [(b, n) for b, rs in banks.items() for n in {short[c] for row in rs for c in row} if [short[c] for row in rs for c in row].count(n) > 1]
check(not twice, "no two instruments of one bank have the same name" + (f": {twice}" if twice else ""))
LONGEST = {"bar": "16.5 bar", "kg": "1,723 kg", "s": "−0.20 s", "1": "−0.10"}  # the longest figure of each setting's unit
unit_of = lambda c: "bar" if c.endswith("gas_setting") else "kg" if c.endswith("_load") else "s" if c.endswith("igniter_delay") else "1"
tight = []
for c, name in short.items():
    kind = face_name(c)
    need = 4 + px(name) + 4 + (4 + px(LONGEST[unit_of(c)]) if kind == "Setting" else 0)
    if need > SIZE[kind][0] * PIXELS:
        tight.append((c, kind, round(need)))
    if c in ALWAYS or c in GUARDED:  # the line of a folded bank, at its narrowest
        more = {"Setting": px(LONGEST[unit_of(c)]) + 4 + 3 * PIXELS, "Switch": 5 * PIXELS, "Guarded switch": 4 * PIXELS}.get(kind, px("no reading") + 4)
        if 4 + px(name) + 8 + more > LINE_LEAST * PIXELS:
            tight.append((c, "line", round(4 + px(name) + 8 + more)))
check(not tight, "every short name fits its face, and the line of a folded bank at its narrowest" + (f": {tight}" if tight else ""))
on_lamp = {}
for r in rows(LAMPS_TEXT)[1:]:
    ids = [c.replace("{tank}", t) for c in re.findall(r"`([a-z_{}]+\.[a-z_]+)`", r[0]) for t in (("oxygen", "alcohol") if "{tank}" in c else ("",))]
    if ids:
        on_lamp |= dict(zip(ids, (n.strip() for n in r[1].split(","))))
wide = [n for n in on_lamp.values() if 8 + px(n) > LAMP * PIXELS]
check(set(on_lamp) == set(lamps) and len(set(on_lamp.values())) == len(on_lamp) and not wide, f"each of the {len(on_lamp)} annunciators has a name of its own that fits" + (f": {wide}" if wide else ""))
titles = [4 + px(name) + 8 + (1 + sum(w for _, w in GAUGES[b])) * PIXELS for b, name in (("alcohol", "Alcohol tank 100"), ("engine", "Engine number 100"), ("stand", "Stand"))]
check(max(titles) <= LINE_LEAST * PIXELS and all(4 + px(n) + 4 <= w * PIXELS for g in GAUGES.values() for n, w in g), "a title fits with its controls for the gauges of 5.9 and for folding")

PANEL = RIGHT_LEAST * PIXELS
quoted = [q.rstrip(".") for no in ("3.2", "3.4") for r in rows(section(D3, no)) if len(r) > 2 or no == "3.2" for q in re.findall(r'"([^"]+)"', " ".join(r[1:3] if no == "3.4" else r[1:2]))]
quoted += re.findall(r'"(On record: [^"]+)"', section(D3, "3.5")) + ["Stop the test", "By hand: alcohol valve. Give it back", "By hand: 3 controls. Give all back"]
quoted += re.findall(r'"(Stop the run\.[^"]+?)\.?"', section(HERE / "04-running-a-test.md", "4.4"))
over = [(q, round(8 + px(q))) for q in quoted if 8 + px(q) > PANEL]
check(len(quoted) > 25 and not over, f"the {len(quoted)} sentences that 3.2, 3.4, 3.5 and 4.4 print for the right column fit its least width" + (f": {over}" if over else ""))
SMALL, FLOOR = (float(x) for x in re.search(r"in small letters (\d+) parts of 28 high, and never under (\d+) pixels", section(D3, "3.4")).groups())
gate_row = lambda name, live, limit, small: 4 + px(name) + 8 + px(live) + 8 + width(limit, small) + 4 + PIXELS  # at 28 pixels a cell
supplied = (("Oxygen level", "0.904", "within 0.01 of 0.905"), ("Alcohol level", "0.904", "within 0.01 of 0.901"), ("Nitrogen bottles", "200", "over 150 bar"))
narrow = []
for size in windows:
    r = layout(*size)
    small = max(SMALL, FLOOR * PIXELS / r["cell"])
    if max(gate_row(*row, small) for row in supplied) > r["right"] * PIXELS:
        narrow.append(size)
check(not narrow, f"and so do the three rows of the supplied gate, in all {len(windows)} windows" + (f": {narrow[:5]}" if narrow else ""))
check(min(layout(*s)["cell"] for s in windows) * CAPITAL / PIXELS >= FLOOR - 1e-9, f"no name is ever lower than {FLOOR:.0f} pixels")

if len(sys.argv) > 1 and sys.argv[1] in ("draw", "rects"):
    for article, change in (("supplied", {}), ("fewest", least), ("most", most)):
        FITTED = SUPPLIED | change
        for size in SIZES if sys.argv[1] == "rects" else SIZES[1:2] if article == "supplied" else ():
            r = layout(*size)
            print(f"\n{article} sensors, {size[0]} × {size[1]}, text {size[2]:g}: name, x, y, width, height")
            if sys.argv[1] == "rects":
                for name, rect in r["rects"].items():
                    print(" ", name if isinstance(name, str) else " ".join(str(x) for x in name[:2]), *rect)
                continue
            grid = [["."] * r["W"] for _ in range(r["H"])]
            for name, (x, y, w, h) in ((k, v) for k, v in r["rects"].items() if k[0] != "control"):
                label = short[name] if isinstance(name, str) else on_lamp.get(name[1], name[1])
                for cy in range(y, y + h):
                    for cx in range(x, x + w):
                        grid[cy][cx] = "-" if cy == y else " "
                for i, ch in enumerate(("|" + label)[:w]):
                    grid[y][x + i] = ch
            print("\n".join("".join(g) for g in grid))
print("\n" + (f"{len(bad)} FAILED" if bad else "all pass"))
sys.exit(bool(bad))
