#!/usr/bin/env python3
"""Adds up what the weekly automated campaign costs to compute, and checks it against the budget.

    python3 docs/design/campaign/checks/check_flight_budget.py            the table for every era and the checks
    python3 docs/design/campaign/checks/check_flight_budget.py lines      the same, with every ledger line
    python3 docs/design/campaign/checks/check_flight_budget.py markdown   the tables of campaign document 05, as Markdown

The ledger is flight_budget.toml, next to this file. It lists what the full playthrough does in each
era, and how much of that is on the shortest path to the capstone. This script only multiplies and adds.
Every unit cost in the ledger names the document it comes from. The exit code is 1 if a check fails.

Needs Python 3.11 or later and nothing else.
"""
import pathlib
import sys
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
KINDS = ["flight", "band", "loss", "rehearsal", "coast"]
KIND_NAMES = {
    "flight": "Flights and firings",
    "band": "Predicted bands",
    "loss": "Explaining losses",
    "rehearsal": "Rehearsals",
    "coast": "Coasting craft and Sites",
}


def fail(message):
    sys.exit(f"flight_budget.toml: {message}")


class Ledger:
    def __init__(self, data):
        b = data["budget"]
        self.budget = b["minutes"] * 60 * b["cores"]            # core-seconds in one weekly run
        self.step = b["step_ms"] / 1000.0                         # seconds of flight per vehicle step
        self.goal = b["goal_us"] * 1e-6 / self.step               # core-seconds per vehicle-second
        self.counted = b["counted_us"] * 1e-6 / self.step
        self.limit = b["limit_us"] * 1e-6 / self.step
        self.flight_equivalent = b["flight_seconds"]              # vehicle-seconds in one "powered flight"
        self.costs = data["costs"]
        self.parts = data["parts"]
        self.coast = data["coast"]
        self.caps = data["caps"]
        self.eras = data["era"]
        for era in self.eras:
            for line in era["line"]:
                self.validate(era, line)

    def validate(self, era, line):
        where = f'{era["name"]}: "{line.get("what", "?")}"'
        if line.get("kind") not in KINDS:
            fail(f"{where} has no kind from {KINDS}")
        for key in ("count", "minimum"):
            if not isinstance(line.get(key), (int, float)) or line[key] < 0:
                fail(f"{where} needs a {key} of zero or more")
        if line["minimum"] > line["count"]:
            fail(f"{where} has a minimum above its count")
        if line["kind"] == "coast":
            if line.get("regime") not in self.coast:
                fail(f"{where} names no coasting regime from the [coast] table")
            if "years" not in line:
                fail(f"{where} needs years")
        else:
            for part in line.get("parts", []):
                if part not in self.parts:
                    fail(f"{where} names the part {part!r}, which the [parts] table lacks")
            if not line.get("parts"):
                fail(f"{where} needs parts")

    def seconds(self, line):
        """Vehicle-seconds of full simulation in one run of this line."""
        return sum(self.parts[p] for p in line["parts"]) * line.get("vehicles", 1)

    def cost(self, line, count, flight_price, run_price):
        """Core-seconds for `count` of this line. Returns (core-seconds, vehicle-seconds)."""
        kind = line["kind"]
        if kind == "coast":
            return count * line["years"] * self.coast[line["regime"]], 0.0
        s = self.seconds(line)
        if kind in ("flight", "rehearsal"):
            vs = count * s
            return vs * flight_price, vs
        if kind == "band":
            vs = count * self.costs["band_runs"] * s
            return vs * run_price + count * self.costs["band_fixed"], vs
        if kind == "loss":
            share = line.get("share", self.costs["loss_share"])
            vs = count * (self.costs["cause_runs"] + self.costs["last_good_moment_runs"]) * s * share
            return vs * run_price, vs
        raise AssertionError(kind)

    def totals(self, which, flight_price, run_price):
        """{era name: {kind: core-seconds}} for the full playthrough ("count") or the shortest one ("minimum")."""
        out = {}
        for era in self.eras:
            row = dict.fromkeys(KINDS, 0.0)
            for line in era["line"]:
                row[line["kind"]] += self.cost(line, line[which], flight_price, run_price)[0]
            out[era["name"]] = row
        return out

    def flights(self, which):
        return {era["name"]: sum(line[which] for line in era["line"] if line["kind"] == "flight")
                for era in self.eras}

    def plans(self, which):
        return {era["name"]: sum(line[which] for line in era["line"] if line["kind"] == "band")
                for era in self.eras}

    def craft(self, regime):
        """The most craft of one regime that any era of the full playthrough keeps at once."""
        return max(sum(line["count"] for line in era["line"]
                       if line["kind"] == "coast" and line["regime"] == regime) for era in self.eras)


def grand(table):
    return sum(sum(row.values()) for row in table.values())


def pct(x, budget):
    return f"{100.0 * x / budget:.1f}%"


def era_table(ledger, table, markdown):
    names = [KIND_NAMES[k] for k in KINDS]
    rows = []
    for era, row in table.items():
        rows.append([era] + [f"{row[k]:,.0f}" for k in KINDS]
                    + [f"{sum(row.values()):,.0f}", pct(sum(row.values()), ledger.budget)])
    sums = [sum(row[k] for row in table.values()) for k in KINDS]
    rows.append(["All five eras"] + [f"{s:,.0f}" for s in sums]
                + [f"{sum(sums):,.0f}", pct(sum(sums), ledger.budget)])
    head = ["Era"] + names + ["Total", "Share of the run"]
    return render(head, rows, markdown)


def render(head, rows, markdown):
    if markdown:
        lines = ["| " + " | ".join(head) + " |", "|" + "|".join(["---"] + ["---:"] * (len(head) - 1)) + "|"]
        lines += ["| " + " | ".join(r) + " |" for r in rows]
        return "\n".join(lines)
    widths = [max(len(str(r[i])) for r in [head] + rows) for i in range(len(head))]
    def fmt(r):
        return "  ".join(str(c).ljust(widths[i]) if i == 0 else str(c).rjust(widths[i]) for i, c in enumerate(r))
    return "\n".join([fmt(head), "  ".join("-" * w for w in widths)] + [fmt(r) for r in rows])


def main(argv):
    mode = argv[1] if len(argv) > 1 else ""
    if mode not in ("", "lines", "markdown"):
        sys.exit(__doc__)
    markdown = mode == "markdown"
    ledger = Ledger(tomllib.loads((HERE / "flight_budget.toml").read_text(encoding="utf-8")))
    B = ledger.budget
    out = []
    say = out.append

    say(f"Budget: {B:,.0f} core-seconds in one weekly run "
        f"({B / (ledger.flight_equivalent * ledger.goal):,.0f} flights of {ledger.flight_equivalent:,} "
        f"vehicle-seconds at the goal price).")
    say(f"Prices, in core-seconds per vehicle-second: goal {ledger.goal:.3f}, "
        f"the simulation team's count {ledger.counted:.3f}, limit {ledger.limit:.3f}.")
    say("")

    # Three ways to price the same ledger.
    cases = [
        ("documents", "The documents' own prices: flights at the goal, band and cause runs at the simulation team's count",
         ledger.goal, ledger.counted),
        ("goal", "Every run at the goal price", ledger.goal, ledger.goal),
        ("counted", "Every run at the simulation team's count", ledger.counted, ledger.counted),
    ]
    results = {}
    for key, title, fp, rp in cases:
        ref = ledger.totals("count", fp, rp)
        low = ledger.totals("minimum", fp, rp)
        results[key] = (ref, low)
        if key == "documents" or mode:
            say(("### " if markdown else "") + f"Full playthrough. {title}. Core-seconds.")
            say("")
            say(era_table(ledger, ref, markdown))
            say("")
            say(("### " if markdown else "") + f"Shortest path to every capstone. {title}. Core-seconds.")
            say("")
            say(era_table(ledger, low, markdown))
            say("")

    say(("### " if markdown else "") + "The same ledger at each price. Share of one weekly run.")
    say("")
    rows = []
    for key, title, fp, rp in cases:
        ref, low = results[key]
        rows.append([title, pct(grand(ref), B), pct(grand(low), B)])
    say(render(["Prices", "Full playthrough", "Shortest path"], rows, markdown))
    say("")

    # By release: a release's weekly run plays every era installed so far.
    say(("### " if markdown else "") + "By release. Share of one weekly run.")
    say("")
    ref, low = results["documents"]
    ref_goal, low_goal = results["goal"]
    rows, run_ref, run_low, run_low_goal, fits_goal = [], 0.0, 0.0, 0.0, 0
    for i, era in enumerate(ledger.eras, start=1):
        run_ref += sum(ref[era["name"]].values())
        run_low += sum(low[era["name"]].values())
        run_low_goal += sum(low_goal[era["name"]].values())
        if run_low_goal <= B:
            fits_goal = i
        rows.append([f"Release {i}", pct(run_ref, B), pct(run_low, B), pct(run_low_goal, B)])
    say(render(["With this release installed", "Full playthrough, the documents' prices",
                "Shortest path, the documents' prices", "Shortest path, every run at the goal price"], rows, markdown))
    say("")

    # Counts.
    fl_ref, fl_low = ledger.flights("count"), ledger.flights("minimum")
    pl_ref, pl_low = ledger.plans("count"), ledger.plans("minimum")
    say(("### " if markdown else "") + "Counts.")
    say("")
    rows = [[n, f"{fl_ref[n]:,.0f}", f"{fl_low[n]:,.0f}", f"{pl_ref[n]:,.0f}", f"{pl_low[n]:,.0f}"] for n in fl_ref]
    rows.append(["All five eras", f"{sum(fl_ref.values()):,.0f}", f"{sum(fl_low.values()):,.0f}",
                 f"{sum(pl_ref.values()):,.0f}", f"{sum(pl_low.values()):,.0f}"])
    say(render(["Era", "Flights and firings, full playthrough", "Shortest path", "New flight plans, full playthrough", "Shortest path"],
               rows, markdown))
    say("")
    first = ledger.eras[0]
    launches = sum(line["count"] for line in first["line"]
                   if line["kind"] == "flight" and not set(line["parts"]) <= {"stand_firing", "long_firing"})
    say(f'Of {first["name"]}\'s flights and firings on the full playthrough, {launches} leave a pad. From 1951 to the middle of '
        f'1964 that is {launches / 13.5:.1f} a year. A pad that needs 28 days between launches allows {365.25 / 28:.0f} a year '
        f'(SIM 11).')
    say("")

    if mode == "lines":
        for era in ledger.eras:
            say(f'{era["name"]}')
            rows = []
            for line in era["line"]:
                c_ref, _ = ledger.cost(line, line["count"], ledger.goal, ledger.counted)
                c_low, _ = ledger.cost(line, line["minimum"], ledger.goal, ledger.counted)
                each = "" if line["kind"] == "coast" else f"{ledger.seconds(line):,.0f}"
                rows.append([line["what"], line["kind"], each, f'{line["count"]:g}', f'{line["minimum"]:g}',
                             f"{c_ref:,.0f}", f"{c_low:,.0f}"])
            say(render(["Line", "Kind", "Vehicle-seconds each", "Full", "Shortest", "Core-s", "Core-s shortest"],
                       rows, False))
            say("")

    # Checks.
    caps = ledger.caps
    ref_doc, low_doc = results["documents"]
    flights_cost = sum(row["flight"] for row in ref_goal.values())
    checks = [
        (f'The full playthrough flies at most {caps["flights"]:,} flights and firings',
         sum(fl_ref.values()) <= caps["flights"], f"{sum(fl_ref.values()):,.0f}"),
        (f'Its flights and firings alone cost at most {caps["flights_share"]:.0%} of the run at the goal price',
         flights_cost <= caps["flights_share"] * B, pct(flights_cost, B)),
        (f'The full playthrough fits in {caps["full_share"]:.0%} of the run at the documents\' own prices',
         grand(ref_doc) <= caps["full_share"] * B, pct(grand(ref_doc), B)),
        (f'The shortest path fits in {caps["minimum_share"]:.0%} of the run at the documents\' own prices',
         grand(low_doc) <= caps["minimum_share"] * B, pct(grand(low_doc), B)),
        (f'With every run at the goal price, the shortest path still fits through release {caps["goal_price_release"]}',
         fits_goal >= caps["goal_price_release"], f"it fits through release {fits_goal}"),
    ]
    for era in ledger.eras:
        total = sum(ref_doc[era["name"]].values())
        checks.append((f'{era["name"]} stays inside its share of {era["share"]:.1%}',
                       total <= era["share"] * B, pct(total, B)))
    checks.append((f'The shares of the five eras add up to at most {caps["full_share"]:.0%}',
                   sum(e["share"] for e in ledger.eras) <= caps["full_share"] + 1e-9,
                   f'{sum(e["share"] for e in ledger.eras):.0%}'))
    for regime, cap in caps["craft"].items():
        checks.append((f"No era keeps more than {cap} craft in the regime {regime!r}",
                       ledger.craft(regime) <= cap, f"{ledger.craft(regime):g}"))

    say(("### " if markdown else "") + "Checks.")
    say("")
    ok = True
    for text, passed, value in checks:
        ok &= passed
        say(("- " if markdown else "") + f'{"PASS" if passed else "FAIL"}  {text}: {value}')
    say("")

    # How expensive a vehicle step may become before each path stops fitting, all runs at one price.
    def break_even(which):
        fixed = grand(ledger.totals(which, 0.0, 0.0))
        per_price = grand(ledger.totals(which, 1.0, 1.0)) - fixed
        return (B - fixed) / per_price * ledger.step * 1e6
    say(f"With every run at one price, the full playthrough fills the whole run when a vehicle step costs "
        f"{break_even('count'):,.0f} microseconds, and the shortest path when it costs {break_even('minimum'):,.0f}. "
        f"The goal is {ledger.goal * ledger.step * 1e6:,.0f} and the limit {ledger.limit * ledger.step * 1e6:,.0f}.")

    # What the price and the size of a band are worth. A band of 13 inputs takes 26 runs (SIM 15 section 6).
    say("")
    full_runs = ledger.costs["band_runs"]
    ledger.costs["band_runs"] = 26
    small_doc = grand(ledger.totals("minimum", ledger.goal, ledger.counted))
    small_goal = grand(ledger.totals("minimum", ledger.goal, ledger.goal))
    small_full = grand(ledger.totals("count", ledger.goal, ledger.counted))
    ledger.costs["band_runs"] = full_runs
    say(f"With bands of 26 runs instead of {full_runs}, the shortest path takes {pct(small_doc, B)} of the run at the "
        f"documents' own prices and {pct(small_goal, B)} with every run at the goal price, and the full playthrough "
        f"takes {pct(small_full, B)} at the documents' own prices.")
    band_full = sum(row["band"] for row in ref_doc.values())
    band_low = sum(row["band"] for row in low_doc.values())
    say(f"Predicted bands are {100 * band_full / grand(ref_doc):.0f}% of the full playthrough's cost and "
        f"{100 * band_low / grand(low_doc):.0f}% of the shortest path's.")

    print("\n".join(out))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
