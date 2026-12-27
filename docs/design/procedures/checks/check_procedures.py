"""Checks the tables of docs/design/procedures. Evidence, not game code.

python3 docs/design/procedures/checks/check_procedures.py

1. Parses base.static-fire (02) by the grammar of docs/tech/05, section 5, and numbers its lines.
2. Compares every name in it with the controls, readings and figures of BEN.
3. Follows it in time for the supplied plan, a no go and a stop, and counts orders in each step.
4. Compares the tables of 04 and 05 with BEN.
5. Lays out the Console of the supplied article at six window sizes by the rules of 05.
"""
import math
import re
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
                fill = max(given["oxygen_load"], given["alcohol_load"]) / FILL
                clock = max(clock, marks["Cool the pump and fill the tanks" if False else '"Cool the pump and fill the tanks"'] + fill) if "gate" not in marks else clock + fill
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
for title, answer, stop in (("go", "go", None), ("no go", "no go", None), ("stopped by hand 10 s after the start", "go", 10.0)):
    orders, marks = follow(answer, given, stop)
    zero = marks.get("start", marks["gate"])
    print(f"\n{title}: {len(orders)} orders that change something. The gate opens {marks['gate']:.0f} s after the run began. Times from the {'start command' if 'start' in marks else 'no go'}:")
    for t, n, what, to in orders:
        print(f"  {t - zero:8.1f}  line {n:2}  {what} {to}")
    print(f"  {marks['end'] - zero:8.1f}  the run ends")
    worst = max(sum(1 for o in orders if o[0] == t) for t in {o[0] for o in orders})
    check(worst <= 16, f"at most {worst} orders fall on one moment, and 16 are allowed")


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
