"""Collect every validation case of docs/simulation into reference/validation-cases.csv,
and write the counts into 13-validation-plan.md and README.md.

The tables in the documents are the source. Run this after changing one:
    python docs/simulation/checks/build_validation_cases.py
It reports rows it can't read, cases without a milestone, a tolerance or a word on what they are
compared with, rows of a mission page without a flight, entries below whose row has moved, and
identifiers used twice in different documents, and exits with 1 if there are any. It also counts the
rows with a result and without a value or a source of their own. Standard library only.
"""
import collections
import csv
import glob
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OUT = os.path.join(ROOT, "reference", "validation-cases.csv")
COLUMNS = ["id", "row", "quantity", "expected", "tolerance", "unit", "source", "venue",
           "status", "computed", "result", "kind", "against", "flight", "milestone", "document"]

# When a build must first pass each case. "x to y" is a range of numbers or letters. A case with a
# letter goes with its number unless the letter is listed itself.
MILESTONES = {
    "probe": "ORB-V1, ORB-V3, ORB-V11, ORB-V18, ORB-V24, ORB-V38, ORB-V45 to V48, ESC-T3",
    "stand": "FIR-V1 to V20, PRP-V1 to V8, PRP-V12, PRP-V15, PRP-V22 to V35, STR-V8, FLR-V1, FLR-V2, FLR-V4, "
             "FLR-V8, PRE-V1, PRE-V2, PRE-V6, PRE-V13 to V15, PRE-V19, PRE-V20, PRE-V24, PRE-V25, THP-V26",
    "seat": "SUB-V1 to V9, ORB-V1c, ORB-V2, ORB-V27, ORB-V33, ORB-V37, ORB-V39 to V41, PRP-V10, PRP-V11, STR-V3, STR-V4, "
            "STR-V14, STR-V20, STR-V27, STR-V29 to V31, AER-V1, AER-V6 to V8, AER-V11, AER-V12, AER-V15, AER-V42 to V52, "
            "SRF-V12, SRF-V19, SRF-V20, GNC-V1, GNC-V2, GNC-V13, THP-V1, THP-V2, THP-V17a, THP-V25, THP-V27, THP-V28, CRW-V5 to V8, CRW-V10, "
            "CRW-V20, FLR-V5, FLR-V10, FLR-F1, PRE-V4, PRE-V5, PRE-V7 to V11, PRE-V16, PRE-V17, PRE-V21, PRE-V23, WLD-T2",
    "handover": "PRE-V12, MBR-V11",
    "orbit": "ORB-V4, ORB-V5, ORB-V16, ORB-V17, ORB-V19, ORB-V29, ORB-V34, ORB-V35, ORB-V43, ORB-V44, PRP-V16, PRP-V18, PRP-V19, "
             "PRP-V21, PRP-V36, STR-V1, STR-V2, STR-V9, STR-V10, STR-V12, STR-V13, STR-V15, STR-V21 to V23, STR-V26, "
             "STR-V28, AER-V2, AER-V3, AER-V9, AER-V17, AER-V20, AER-V31, AER-V32, AER-V35, AER-V39, AER-V53, "
             "SRF-V17, GNC-V4 to V8, GNC-V11, GNC-V16a, GNC-V18, GNC-V26 to V28, GNC-V31, THP-V3, THP-V4, "
             "THP-V8, THP-V15, THP-V17b, THP-V18, THP-V19, THP-V23, CRW-V1 to V4, CRW-V9, CRW-V15, CRW-V16, "
             "CRW-V19, SWX-V1, FLR-V9, FLR-V20, FLR-V21, FLR-V23, FLR-V24, PRE-V18, PRE-V22, WLD-V1 to V3, WLD-V17, "
             "MBR-V1 to V3, APO-V1",
    "release 1": "ORB-V6 to V10, ORB-V12, ORB-V22, ORB-V23, ORB-V30 to V32, ORB-V36, ORB-V42, PRP-V9, PRP-V17, STR-V5, "
                 "STR-V11, STR-V25, AER-V4, AER-V5, AER-V13, AER-V16, AER-V21, AER-V33, AER-V36, AER-V40, "
                 "AER-V41, GNC-V3, GNC-V15, GNC-V16, GNC-V20, GNC-V29, GNC-V30, THP-V9, THP-V12, SWX-V2 to V14, "
                 "SWX-V16 to V23, SRF-V6, SRF-V21, SRF-V22, SRF-V23, FLR-V3, FLR-V6, FLR-V7, FLR-V11, FLR-V14, FLR-V17, FLR-V22, FLR-V25 to V27, "
                 "FLR-F2, FLR-F3, FLR-F5, FLR-F6, PRE-V3, WLD-V4, WLD-V7, WLD-V9, WLD-V10, WLD-V12, WLD-V14, WLD-V16, WLD-V18, WLD-V19, "
                 "WLD-T1, WLD-T3, IND-V9, ESC-V1 to V9, ESC-T1, ESC-T2, ESC-T4, APO-V2, APO-V3",
    "later": "ORB-V13, ORB-V14, ORB-V20, ORB-V21, ORB-V25, ORB-V26, ORB-V28, ADV-V1 to V20, PRP-V13, PRP-V14, "
             "PRP-V20, STR-V6, STR-V7, STR-V16 to V19, STR-V24, AER-V10, AER-V18, AER-V19, AER-V22 to V30, "
             "AER-V34, AER-V37, AER-V38, SRF-V1 to V5, SRF-V7 to V11, SRF-V13 to V16, SRF-V18, SRF-V23b, GNC-V9, GNC-V10, GNC-V12, "
             "GNC-V14, GNC-V17, GNC-V19, GNC-V21 to V25, GNC-V32, GNC-V33, THP-V5 to V7, THP-V10, THP-V11, "
             "THP-V12b, THP-V13, THP-V14, THP-V16, THP-V20 to V22, THP-V24, CRW-V11 to V14, CRW-V17, CRW-V18, "
             "SWX-V15, FLR-V12, FLR-V13, FLR-V15, FLR-V16, FLR-V18, FLR-V19, FLR-V28, FLR-F4, WLD-V5, WLD-V6, "
             "WLD-V8, WLD-V11, WLD-V13, WLD-V15, WLD-T4, WLD-T5, IND-V1 to V8, IND-V10 to V26, MBR-V4 to V10, "
             "APO-V4 to V8",
}
# What the expected value is. A case with a letter goes with its number unless the letter is listed
# itself. "PRP-V13.4" is the fourth row of PRP-V13. ROW_WORDS below holds the first words of each such
# row, so that a new row above it can't shift the entry without notice. Rows that a document calls
# analytic are "exact" unless they are listed.
AGAINST = {
    # An exact solution, a law of conservation, or our own equations solved another way or more finely.
    # It tests the arithmetic and not the world.
    "exact": "ORB-V8c, ORB-V12, ORB-V48, PRP-V2, PRP-V8, PRP-V10, PRP-V12, PRP-V13.4, PRP-V21, PRP-V22, PRP-V24, PRP-V26, PRP-V35, "
             "STR-V10.1, STR-V26, STR-V27, AER-V6 to V11, AER-V40, GNC-V1, GNC-V2, GNC-V3a, GNC-V4 to V6, GNC-V7a, GNC-V12, GNC-V13, "
             "GNC-V26 to V28, GNC-V31, GNC-V33, THP-V1 to V5, THP-V15, THP-V17 to V19, THP-V23, THP-V25, CRW-V6, CRW-V8, "
             "CRW-V9, CRW-V11, SWX-V21, FLR-V1 to V5, FLR-V8, FLR-V9, FLR-V11a, FLR-V13a, IND-V1, IND-V4 to V10, IND-V20, IND-V26, "
             "WLD-V1 to V6, WLD-V9, WLD-V10, WLD-V12, WLD-V13, WLD-V15, WLD-V17 to V19, WLD-T2 to T5, PRE-V1 to V5, PRE-V7 to V16, "
             "PRE-V19 to V25, FIR-V2, FIR-V3, FIR-V5 to V15, SUB-V7, MBR-V6, MBR-V8, MBR-V11, ESC-T3",
    # Measured on a real machine, place or person.
    "measured": "ORB-V7 to V10, ORB-V29 to V32, PRP-V5, PRP-V9, PRP-V13, PRP-V14, PRP-V16 to V20, "
                "PRP-V24.3, PRP-V24.5, PRP-V24.6, PRP-V24.7, PRP-V25, PRP-V27, PRP-V28, PRP-V30, PRP-V31, PRP-V33, STR-V10, STR-V11, "
                "STR-V16, STR-V20 to V22, STR-V25, STR-V28, STR-V30, STR-V31, AER-V4, AER-V15 to V17, "
                "AER-V20 to V25, AER-V30 to V36, AER-V38, AER-V39, AER-V41 to V48, AER-V50 to V53, GNC-V3b, GNC-V7b, "
                "GNC-V8c, GNC-V14, GNC-V16, GNC-V17, GNC-V19b, GNC-V20, GNC-V21, GNC-V23, GNC-V24, GNC-V29, THP-V6, "
                "THP-V10 to V13, THP-V16, THP-V22, THP-V24, THP-V26 to V28, CRW-V4, CRW-V5, CRW-V7, CRW-V12 to V19, "
                "SWX-V1, SWX-V2, SWX-V4 to V7, SWX-V12, SWX-V13, SWX-V15, SWX-V17 to V20, SWX-V22, SWX-V23, SRF-V5, SRF-V8, SRF-V9, "
                "SRF-V11 to V16, SRF-V19, SRF-V20b, SRF-V20c, FLR-V6, FLR-V7, FLR-V12, FLR-V13c, FLR-V14b, "
                "FLR-V17 to V25, FLR-V27, FLR-V28, FLR-F1 to F3, FLR-F5, FLR-F6, IND-V2, IND-V12, IND-V15, IND-V16, "
                "IND-V21, ADV-V3f, ADV-V6, WLD-V7, WLD-V8, WLD-V11, WLD-V14, WLD-V16, PRE-V18, SUB-V2, SUB-V3, SUB-V5, "
                "MBR-V2, MBR-V4, MBR-V5, MBR-V10, ESC-V2, ESC-V3, ESC-V5, ESC-V7, ESC-V8, ESC-T1, ESC-T2, ESC-T4, APO-V1 to V8",
    # Published for a machine that exists, by its maker, its operator or a handbook: a rating, a capacity,
    # a mass, a size or a design value. Nobody says how it was measured, or on which one.
    "rating": "ORB-V4, PRP-V3, PRP-V6, PRP-V11, PRP-V35.4, PRP-V35.6, STR-V8, STR-V9, STR-V13, STR-V15, STR-V24, STR-V29, AER-V12, "
              "GNC-V22, THP-V8, THP-V20, THP-V21, MBR-V9, FIR-V1, SUB-V1, SUB-V6",
    # Worked out or estimated by somebody else: another program, a standard, a reference table, a textbook.
    # Or by us, with one of our own models.
    "model": "ORB-V6, ORB-V13, ORB-V19, ORB-V45 to V47, PRP-V1, PRP-V7, PRP-V15, PRP-V25.2, PRP-V25.3, PRP-V30.6, PRP-V32, "
             "PRP-V33.2, PRP-V33.3, PRP-V33.5, PRP-V33.7, PRP-V33.8, PRP-V34, PRP-V36, STR-V14, AER-V1 to V3, AER-V5, AER-V13, AER-V20.1, AER-V21.2, "
             "AER-V21.3, AER-V37, AER-V49, GNC-V10a, GNC-V25, GNC-V30, THP-V14, CRW-V1 to V3, CRW-V7c, CRW-V10, CRW-V20, SWX-V3, "
             "SWX-V8 to V11, SWX-V14, SWX-V16, SRF-V5d, SRF-V5e, SRF-V7, SRF-V10a, FLR-V10, FLR-V11b, FLR-V13b, FLR-V14, FLR-V26, "
             "FLR-F4, IND-V3, IND-V17, ADV-V3i, ADV-V14, MBR-V1, MBR-V3, MBR-V4.7, MBR-V5.7, MBR-V7, APO-V3e, FIR-V4",
    # A plan, a design or a study of something that hasn't been built or flown, or of a flight before it was flown.
    "plan": "ORB-V14, ORB-V23b, PRP-V13.2, PRP-V35.5, STR-V17, GNC-V8, GNC-V9, GNC-V15, GNC-V16a, GNC-V16d, GNC-V18, "
            "THP-V7, THP-V9, THP-V12d, SRF-V4, IND-V11, IND-V13, IND-V14, IND-V18, IND-V19, "
            "IND-V22, ADV-V3g, ADV-V3h, ADV-V4, ADV-V5, APO-V5b",
    # A limit that we set for our own machines, crews or program.
    "limit": "ORB-V36, ORB-V42, STR-V23, GNC-V7c, GNC-V10b, GNC-V11, GNC-V19a, GNC-V32, SRF-V23, WLD-T1",
}
# The real flight that a row of a mission page belongs to, by the title that the page gives it in
# its paragraph "What we put in". None: the row is about a type of machine and not about one flight.
FLIGHTS = {
    "Apollo 11": "APO-V1 to V8",
    "Mercury-Redstone 3": "SUB-V2, SUB-V3",
    "Mercury-Redstone 4": "SUB-V5",
    "Mercury-Redstone 2": "SUB-V5.5, SUB-V5.6",
    "V-2 at its longest range": "SUB-V6",
    "Pioneer 10": "ESC-V2, ESC-V7, ESC-V8, ESC-T2",
    "Voyager 1": "ESC-V3, ESC-T1, ESC-T4",
    "New Horizons": "ESC-V5",
    "SAOCOM 1A": "MBR-V1, MBR-V4, MBR-V7",
    "CRS-11": "MBR-V2",
    "CRS-12": "MBR-V2.2, MBR-V5",
    "CRS-11; CRS-12": "MBR-V2.3, MBR-V3",
    "SAOCOM 1A; CRS-12": "MBR-V10",
    None: "SUB-V1",
}
# How the rows begin that AGAINST and FLIGHTS name by their place in a table.
ROW_WORDS = {
    "PRP-V13.2": "Nuclear engine, NERVA flight design", "PRP-V13.4": "Nuclear engine start", "PRP-V24.3": "Mach disk position",
    "PRP-V24.5": "Where the first shocks cross", "PRP-V24.6": "End of the first cell", "PRP-V24.7": "Length of that cell",
    "PRP-V25.2": "Core length", "PRP-V25.3": "Axis temperature", "PRP-V30.6": "Air absorption", "PRP-V33.2": "RP-1 file against reference models", "PRP-V33.3": "90% peroxide file",
    "PRP-V33.5": "Peroxide files", "PRP-V33.7": "Latent heat", "PRP-V33.8": "Files of oxygen",
    "PRP-V35.4": "Turbopump mass", "PRP-V35.5": "The same rule", "PRP-V35.6": "Share of the turbopumps", "STR-V10.1": "Bending mode 3",
    "AER-V20.1": "Stardust: peak load", "AER-V21.2": "Apollo 11: peak heating", "AER-V21.3": "Apollo 11: total heat",
    "SUB-V5.5": "Mercury-Redstone 2", "SUB-V5.6": "Mercury-Redstone 2", "MBR-V2.2": "CRS-12 speed", "MBR-V2.3": "CRS-11, CRS-12 altitude",
    "MBR-V4.7": "SAOCOM 1A: Peak dynamic pressure", "MBR-V5.7": "CRS-12: Peak dynamic pressure",
}
PREFIX = {"01": "ORB", "02": "PRP", "03": "STR", "04": "AER", "05": "GNC", "06": "THP", "07": "CRW",
          "08": "SWX", "09": "SRF", "10": "FLR", "11": "IND", "12": "ADV", "14": "WLD", "15": "PRE"}
# Printed results without anything to compare with. They are not cases.
NOT_SCORED = {"AER-V14", "ESC-V4", "ESC-V6", "PRE-V6", "PRP-V23", "SUB-V4"}
PLAN = "13-validation-plan.md"
UNITS = (r"m/s²|m/s2|m/s|km/s|km|cm|mm|m|ft/s|ft|n mi|lb|kg/h|kg/s|kg/m³|kg|t/h|g/h|g/s|t|g|kN m|MN m|N m|kN|MN|mN|N|"
         r"MPa|kPa|Pa|bar|atm|Hz|kHz|MJ|kJ/kg|kJ|TJ|GW|MW|kW|W h|Wh|W|K|°C|days|day|h|min|s|years|au|dB|bit/s|lux|cd|"
         r"mGy|mSv|krad|%|°|points|point|r/min|rpm|count|kWh per kg of oxygen")


def split(line):
    return [c.strip() for c in re.split(r"(?<!\\)\|", line.strip())[1:-1]]


def pick(row, *names):
    for name in names:
        if row.get(name):
            return row[name]
    return ""


def plain(text):
    text = text.replace("**", "").replace("\\|", "|")
    return re.sub(r"\[([^\]]+)\]\((?!http)[^)]*\)", r"\1", text).strip()


def expand(spec):
    out = {}
    for stage, text in spec.items():
        for item in text.split(", "):
            m = re.fullmatch(r"([A-Z]{3})-([VTF])(\d+)([a-z]?)(?:\.(\d+))?(?: to [VTF](\d+))?", item)
            if not m:
                sys.exit("cannot read the entry " + item)
            for n in range(int(m[3]), int(m[6] or m[3]) + 1):
                key = f"{m[1]}-{m[2]}{n}{m[4]}" + (f".{m[5]}" if m[5] else "")
                if key in out:
                    sys.exit(f"{key} is listed twice")
                out[key] = stage
    return out


def look_up(table, row, used):
    """The entry for a row: its own, that of its letter, or that of its number."""
    base = re.match(r"([A-Z]{3}-[VTF]\d+)([a-z]?)", row["id"])
    for key in (f"{base[0]}.{row['row']}", base[0], f"{base[1]}.{row['row']}", base[1]):
        if key in table:
            used.add(key)
            return table[key], True
    return "", False


def allowed(row):
    """The tolerance in words of its own where the document leaves it open."""
    low = row["expected"].lower()
    if re.match(r"(at least|at most|at or|above|below|under|over)\b", low) or re.search(r"\bor (less|more)$", low):
        return "in expected"
    if row["against"] == "exact" and row["status"] != "fit" and re.match(r"(identical\b|no difference|\d+(, \d+)*$)", low):
        return "exact"
    return "none" if row["status"] == "fit" or row["tolerance"].lower() == "none" else "see document"


def status_of(text):
    low = plain(text).lower()
    found = {word for word in ("pass", "miss", "fit", "target", "provisional") if re.search(rf"\b{word}", low)}
    if re.search(r"not (a )?pass|no pass", low):
        found.discard("pass")
    if not found and low.startswith("checked"):
        found = {"pass"}
    if len(found) == 1:
        return found.pop()
    return "mixed" if found else ""


def venue_of(row, status):
    text = plain(pick(row, "venue") or pick(row, "status")).lower()
    for name in ("design script", "component test", "headless mission", "software graphics", "graphics card", "several machines"):
        if name in text:
            return name
    return "component test" if status == "target" else "design script"


def table_rows(path):
    lines = open(path, encoding="utf-8").read().split("\n")
    i = 0
    while i < len(lines):
        if lines[i].startswith("|") and i + 1 < len(lines) and re.match(r"^\|[\s:|-]+\|$", lines[i + 1]):
            header = split(lines[i])
            j = i + 2
            while j < len(lines) and lines[j].startswith("|"):
                yield j + 1, header, split(lines[j])
                j += 1
            i = j
        else:
            i += 1


def name_reference(rows):
    """Fill in what each row is compared with, its kind and its flight. Returns the problems."""
    against, flights, used, problems = expand(AGAINST), expand(FLIGHTS), set(), []
    titles, flown = {}, collections.defaultdict(set)
    for r in rows:
        ident, page = f"{r['id']} row {r['row']}", r["document"]
        r["against"] = look_up(against, r, used)[0] or ("exact" if r["kind"] == "analytic" else "")
        if not r["against"]:
            problems.append(f"{ident}: nothing says what its expected value is")
        if page not in titles:
            text = open(os.path.join(ROOT, page), encoding="utf-8").read() if page.startswith("missions") else ""
            titles[page] = set(re.findall(r"^\*\*What we put in\.\*\* \*([^*,]+), [^*]+\*", text, re.M))
        if r["tolerance"].lower() in ("", "none"):
            r["tolerance"] = allowed(r)
        title, listed = look_up(flights, r, used)
        r["flight"] = title or ""
        for one in filter(None, r["flight"].split("; ")):
            flown[page].add(one)
            if one not in titles[page]:
                problems.append(f"{ident}: {page} has no paragraph on {one}")
        if titles[page] and r["against"] == "measured" and not listed:
            problems.append(f"{ident}: nothing says which flight it belongs to")
        r["kind"] = r["kind"] or ("analytic" if r["against"] == "exact" else "mission" if r["flight"] else "component")
        if r["tolerance"] == "see document":
            problems.append(f"{ident} has no tolerance")
    for page, names in titles.items():
        problems += [f"{page}: no row belongs to {n}" for n in sorted(names - flown[page])]
    words = {f"{r['id']}.{r['row']}": r["quantity"] for r in rows}
    for key in sorted({k for k in used if "." in k} | ROW_WORDS.keys()):
        if key not in ROW_WORDS or not words.get(key, "").startswith(ROW_WORDS[key]):
            problems.append(f"{key}: the row now begins '{words.get(key, '')[:40]}'. Check the entries of AGAINST, FLIGHTS and ROW_WORDS")
    return problems + [f"{key} is listed and has no row" for key in sorted((against.keys() | flights.keys()) - used)]


def main():
    stage = expand(MILESTONES)
    problems, rows, home = [], [], {}
    files = sorted(glob.glob(os.path.join(ROOT, "[0-9]*.md"))) + sorted(glob.glob(os.path.join(ROOT, "missions", "*.md")))
    files.sort(key=lambda p: os.path.basename(p) == PLAN)
    for path in files:
        name = os.path.relpath(path, ROOT)
        prefix = PREFIX.get(os.path.basename(path)[:2], "")
        last, count = "", collections.Counter()
        header_before, subject, source_before = None, "", ""
        lines = open(path, encoding="utf-8").read().split("\n")
        for line, header, cells in table_rows(path):
            wide = [(k, m[0]) for k, h in enumerate(header) if (m := re.search(r"[A-Z]{3}-V\d+[a-z]?", h))]
            if wide and header[0].lower() == "quantity":
                # One column per flight, holding "computed / published", with its error in the next column.
                # The paragraph above the table names the source.
                if header != header_before:
                    header_before = header
                    text = next(t for t in reversed(lines[:line - 3]) if t.strip())
                    source_before = " ".join(dict.fromkeys(re.findall(r"\[\d+\]", text)))
                for k, ident in wide:
                    computed, _, expected = plain(cells[k]).partition(" / ")
                    unit = re.search(rf", ({UNITS})$", plain(cells[0]))
                    count[ident] += 1
                    raw = plain(cells[k + 1])
                    status = status_of(raw) or "pass"
                    rows.append(dict(zip(COLUMNS, [
                        ident, count[ident], plain(header[k]).split(",")[0] + ": " + plain(cells[0]), expected,
                        plain(cells[1]), unit[1] if unit else "", source_before or "see document", "design script", status, computed, raw, "",
                        "", "", stage.get(ident) or "", name])))
                    home.setdefault(ident, name)
                    if ident not in stage:
                        problems.append(f"{name}:{line} {ident}: no milestone")
                continue
            if not re.fullmatch(r"case|id|test|target", header[0].strip(), re.I) or len(header) < 3:
                continue
            if header != header_before:
                last, header_before, subject, source_before = "", header, "", ""
            ident = plain(cells[0]) or last
            if re.match(r"[VT]\d", ident) and prefix:
                ident = f"{prefix}-{ident}"
            if not re.match(r"[A-Z]{3}-[VTF]\d", ident):
                continue
            last = ident
            if len(cells) != len(header):
                problems.append(f"{name}:{line} has {len(cells)} cells under {len(header)} headings")
                continue
            row = {h.lower(): c for h, c in zip(header, cells)}
            if name == PLAN and "status" not in row:
                continue
            quantity = plain(pick(row, "quantity", "test", "what", "what to compare", "stage", "event") or
                             (row.get("case", "") if header[0].lower() == "id" else "") or
                             next((c for h, c in row.items() if h.startswith("quantity")), ""))
            expected = plain(pick(row, "expected", "published", "reference", "reference and tolerance",
                                  "expected and source", "expected, and source", "expected (tolerance)",
                                  "published, kg", "must reproduce", "passes when"))
            tolerance = plain(pick(row, "tolerance", "allowed", "limit"))
            if "passes when" in row:
                tolerance = "in expected"
            if not tolerance and "error (limit)" in row:
                m = re.search(r"\(([^()]*)\)\s*$", row["error (limit)"])
                tolerance = m[1] if m else ""
            if not tolerance and "expected (tolerance)" in row:
                m = re.search(r"\(([^()]*)\)\s*$", expected)
                if m:
                    tolerance, expected = m[1], expected[:m.start()].strip()
            if not tolerance and "reference and tolerance" in row:
                tolerance = "in expected"
            if not tolerance and "must reproduce" in row:
                tolerance = "same chain and order"
            raw = plain(pick(row, "status", "result"))
            status = status_of(raw) or ("target" if not pick(row, "computed", "result", "status") else "")
            if not status:
                problems.append(f"{name}:{line} {ident}: no status in '{raw}'")
            source = plain(pick(row, "source", "source of the mass"))
            if not source:
                source = " ".join(dict.fromkeys(re.findall(r"\[\d+(?:, \d+)*\]", expected)))
            if not source:
                source = " ".join(dict.fromkeys(re.findall(r"\[\d+(?:, \d+)*\]", quantity)))
            if not plain(cells[0]):
                # A row that follows on has the subject and the source of the row above: "Stardust: peak load".
                source = source or source_before
                if subject and ": " not in quantity:
                    quantity = subject + quantity
            m = re.match(r"([^:]{3,60}: )", quantity)
            subject, source_before = m[1] if m else "", source
            source = source or "see document"
            if "reference and tolerance" in row:
                # "147.13 s [22], 2%". Where the reference is a limit or a sentence, it holds the tolerance itself.
                m = re.fullmatch(rf"(.*\d.*), (10⁻\d+|\d[\d.]*(?:%| (?:{UNITS})))", expected)
                if m and not re.match(r"own limit", expected, re.I):
                    expected, tolerance = m[1], m[2]
            unit = plain(row.get("unit", ""))
            if "published, kg" in row:
                unit = "kg"
            if not unit:
                m = re.search(rf"(?:, |\()({UNITS})\)?$", quantity) or re.search(rf"[\d)] ({UNITS})\b", expected) or \
                    re.search(r"\d(°C|°|%)", expected)
                unit = m[1] if m else ""
            base = re.match(r"([A-Z]{3}-[VTF]\d+)([a-z]?)", ident)
            when = stage.get(base[1] + base[2]) or stage.get(base[1])
            if not when:
                problems.append(f"{name}:{line} {ident}: no milestone")
            owner = name
            if name == PLAN:
                owner = next((os.path.relpath(p, ROOT) for p in files
                              if os.path.relpath(p, ROOT).startswith(plain(row.get("document", "")) or "?")), name)
            if home.setdefault(base[1], owner) != owner or (name == PLAN and any(r["id"] == ident for r in rows)):
                problems.append(f"{ident} is used in {home[base[1]]} and {name}")
            count[ident] += 1
            rows.append(dict(zip(COLUMNS, [
                ident, count[ident], quantity, expected, tolerance, unit, source, venue_of(row, status), status,
                plain(pick(row, "computed", "computed, kg") or (row.get("result", "") if "status" in row else "")),
                raw, plain(row.get("kind", "")).lower(), "", "", when or "", owner])))
    problems += name_reference(rows)
    with open(OUT, "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, COLUMNS, lineterminator="\n")
        w.writeheader()
        w.writerows(rows)

    kinds = ["pass", "provisional", "miss", "fit", "mixed", "target"]
    plan_path = os.path.join(ROOT, PLAN)
    plan = open(plan_path, encoding="utf-8").read()
    for key, title, names in (("milestone", "Milestone", list(MILESTONES)),
                              ("document", "Document", sorted({r["document"] for r in rows}))):
        table = [f"| {title} | " + " | ".join(k.capitalize() for k in kinds) + " | All rows |", "|---" * (len(kinds) + 2) + "|"]
        total = collections.Counter()
        for n in names:
            c = collections.Counter(r["status"] for r in rows if r[key] == n)
            total += c
            label = f"[{n[:-3]}]({n})" if n.endswith(".md") else n.capitalize()
            table.append(f"| {label} | " + " | ".join(str(c[k]) for k in kinds) + f" | {sum(c.values())} |")
        table.append("| **All** | " + " | ".join(str(total[k]) for k in kinds) + f" | {sum(total.values())} |")
        mark = f"<!-- counts by {key}: written by checks/build_validation_cases.py -->"
        head, found, rest = plan.partition(mark)
        if not found or "<!-- end -->" not in rest:
            problems.append(f"{PLAN} has no place for the counts by {key}")
            continue
        plan = head + mark + "\n" + "\n".join(table) + "\n" + rest[rest.index("<!-- end -->"):]
    with open(plan_path, "w", encoding="utf-8") as f:
        f.write(plan)
    c = collections.Counter(r["status"] for r in rows)
    text = (f"Of {len(rows)} rows, {c['pass']} pass, {c['miss']} miss and {c['fit']} are fits, which prove nothing by "
            f"themselves. {c['target']} are targets that wait for the game's own code, and the other "
            f"{c['provisional'] + c['mixed']} are provisional or hold mixed results.")
    readme_path = os.path.join(ROOT, "README.md")
    readme = open(readme_path, encoding="utf-8").read()
    mark = "<!-- counts: written by checks/build_validation_cases.py -->"
    head, found, rest = readme.partition(mark)
    if found and "<!-- end -->" in rest:
        with open(readme_path, "w", encoding="utf-8") as f:
            f.write(head + mark + "\n" + text + "\n" + rest[rest.index("<!-- end -->"):])
    else:
        problems.append("README.md has no place for the counts")
    print(len(rows), "rows,", len({r['id'] for r in rows}), "identifiers;", sum(not r["unit"] for r in rows), "rows without a unit")
    known = {re.match(r"[A-Z]{3}-[VTF]\d+", r["id"])[0] for r in rows}
    cited = {}
    for path in files:
        for ident in re.findall(r"\b[A-Z]{3}-[VTF]\d+", open(path, encoding="utf-8").read()):
            cited.setdefault(ident, os.path.relpath(path, ROOT))
    for ident in sorted(set(cited) - known - NOT_SCORED):
        problems.append(f"{ident} is cited in {cited[ident]} and is in no table")
    judged = [r for r in rows if r["against"] in ("measured", "rating") and r["computed"]]
    print(len(judged), "rows with a result against a machine or a measurement;", sum(not r["expected"] for r in judged),
          "of them have no expected value of their own,", sum(r["source"] == "see document" for r in judged), "no source")
    for p in problems:
        print("PROBLEM", p)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
