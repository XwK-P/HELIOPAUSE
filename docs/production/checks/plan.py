#!/usr/bin/env python3
"""Checks packages.toml and writes work-packages.md from it.

    python3 docs/production/checks/plan.py            check only; exit code 1 if anything is wrong
    python3 docs/production/checks/plan.py write      check, then rewrite work-packages.md
    python3 docs/production/checks/plan.py next       what can start now, most urgent first
    python3 docs/production/checks/plan.py schedule   how long the rest might take, under stated guesses

next and schedule read status.toml, which says what is finished and what is running.

Needs Python 3.11 or later and nothing else.
"""
import collections
import pathlib
import re
import sys
import tomllib

HERE = pathlib.Path(__file__).resolve().parent.parent
REPO = HERE.parent.parent
STAGES = ["ground", "stand", "seat", "handover", "orbit", "docking", "release"]
STAGE_NAMES = {
    "ask": "Asks for Puyang", "judge": "Milestones people judge",
    "ground": "Groundwork", "stand": "The Stand", "seat": "The Seat", "handover": "The Handover",
    "orbit": "Orbit and return", "docking": "Docking prototype", "release": "Release 1",
}
# The judgment that must be passed before the players' part of a stage is built.
GATE_BEFORE = {"seat": "judge/stand", "handover": "judge/seat", "orbit": "judge/handover",
               "docking": "judge/orbit", "release": "judge/orbit"}
JUDGE_OF = {"stand": "judge/stand", "seat": "judge/seat", "handover": "judge/handover",
            "orbit": "judge/orbit", "docking": "judge/docking", "release": "judge/release"}
# When the technical documents want a check to pass first, in our stage names.
DUE = {"probe": "ground", "stand": "stand", "seat": "seat", "handover": "handover", "orbit": "orbit",
       "docking prototype": "docking", "public build": "release"}
# In this order people judge, so this is also the order of what is urgent.
JUDGE_ORDER = ["judge/night-engine", "judge/stand", "judge/earth", "judge/seat", "judge/handover", "judge/orbit",
               "judge/docking", "judge/campaign", "judge/era-players", "judge/release"]
# What players see and hear. Nothing early may touch it, except a numbered experiment.
PLAYER_PATHS = ("crates/helio-ui", "crates/helio-render", "crates/helio-audio", "crates/helio-game")
# The program's core. In each stage the package that joins everything must be able to change it.
CORE = ("crates/helio-world", "crates/helio-sched", "crates/helio-driver", "crates/helio")
JOINS = {"stand": "stand/game", "seat": "seat/game", "handover": "handover/game", "orbit": "orbit/game",
         "release": "release/campaign"}
# Lanes whose code waits for a test author, and the packages that don't: a mock-up, and code older than the rule.
TESTED_LANES = {"core", "physics", "picture", "interface", "content"}
UNTESTED = {"handover/sentence-test", "ground/night-engine"}
# Guesses for the schedule, not measurements: what one failed judgment costs.
REPAIR_SHARE = 0.15  # of the work of its stage
NEW_PLAYERS_DAYS = 7  # to call in people who have not seen it
RUNNING_LEFT = 0.5  # of a package that has a thread
WEEK = 7.4  # five-hour allowances in a week, read from the two meters on 29 December 2026
FIRST_WEEK = 9.9  # what the week before it gave
AI_SHARE_LANES = {"interface", "picture"}
LANES = {"design", "data", "core", "physics", "content", "picture", "interface", "integration", "tests",
         "puyang", "judge"}
KEYS = {"id", "title", "lane", "who", "size", "days", "early", "cut", "what", "needs", "tests",
        "owns", "checks", "models", "extends", "covers", "tries", "follows", "if_fails"}


def load():
    data = tomllib.loads((HERE / "packages.toml").read_text())
    return data, {p["id"]: p for p in data["package"]}


def stage(p):
    return p["id"].split("/")[0]


def ancestors(pk):
    """Everything each package needs, directly or not. Raises on a cycle."""
    done, active = {}, set()

    def walk(i):
        if i in done:
            return done[i]
        if i in active:
            raise SystemExit(f"cycle through {i}")
        active.add(i)
        out = set()
        for n in pk[i].get("needs", []):
            out.add(n)
            out |= walk(n)
        active.discard(i)
        done[i] = out
        return out

    for i in pk:
        walk(i)
    return done


def overlap(a, b):
    return a == b or a.startswith(b + "/") or b.startswith(a + "/")


def document_checks():
    """Every acceptance check in docs/tech, docs/direction and docs/design, with the stage it is first due, where a document says so."""
    found = {}
    for f in sorted((REPO / "docs/direction").rglob("*.md")):
        found.update(dict.fromkeys(re.findall(r"^\| ((?:ART|AUD|IFC)-\d+) \| ", f.read_text(), re.M)))
    for f in sorted((REPO / "docs/design").rglob("*.md")):
        found.update(dict.fromkeys(re.findall(r"^\| ([A-Z]{3}-\d{2}) \| ", f.read_text(), re.M)))
    for f in sorted((REPO / "docs/tech").glob("0*.md")):
        for line in f.read_text().splitlines():
            m = re.match(r"\| ((?:ARC|RUN|REN|SAV|PRC|CON|TST|PLT)-\d+) \| ([^|]*)", line)
            if not m:
                continue
            first = re.split(r"[;,]", m[2])[0].strip().lower()
            first = re.sub(r" (for|then|with|before).*", "", first)
            found[m[1]] = DUE.get(first)
    build = (REPO / "docs/tech/03-rendering-and-planets.md").read_text()
    for name, st in (("The Stand", "stand"), ("The Seat", "seat"), ("Orbit and return", "orbit"),
                     ("First public build", "release")):
        row = re.search(rf"^\| {name} \|.*\| REN-(.*) \|$", build, re.M)
        for a, b in re.findall(r"(\d+)(?: to (\d+))?", row[1]):
            for n in range(int(a), int(b or a) + 1):
                found[f"REN-{n:02d}"] = st
    return found


def sim_ids(kind):
    """Model or case ids that the simulation documents define."""
    folder = REPO / "docs/simulation"
    ids = set()
    if folder.exists():
        for f in folder.glob("*.md"):
            ids |= set(re.findall(rf"^#+ .*?\b([A-Z]{{3}}-{kind}\d+)\b", f.read_text(), re.M))
    return ids


def verify(data, pk):
    bad = []
    if len(pk) != len(data["package"]):
        bad.append("a package id is used twice")
    anc = {}
    for i, p in pk.items():
        extra = set(p) - KEYS
        if extra:
            bad.append(f"{i}: unknown field {sorted(extra)}")
        if stage(p) not in STAGE_NAMES:
            bad.append(f"{i}: unknown stage")
        if p["lane"] not in LANES:
            bad.append(f"{i}: unknown lane {p['lane']}")
        early = p.get("early")
        if early and early not in ("documents", "allowed") and not re.fullmatch(r"X-\d\d", early):
            bad.append(f"{i}: early must say why")
        for n in p.get("needs", []):
            if n not in pk:
                bad.append(f"{i} needs {n}, which does not exist")
        people = p["lane"] in ("puyang", "judge")
        if people != ("days" in p) or people == ("size" in p):
            bad.append(f"{i}: people wait in days, threads work in sizes")
        if not people and not p.get("owns"):
            bad.append(f"{i}: owns nothing")
    if bad:
        return bad, anc
    anc = ancestors(pk)

    # Two packages may own one path only if one of them waits for the other.
    ids = list(pk)
    for x, a in enumerate(ids):
        for b in ids[x + 1:]:
            if a in anc[b] or b in anc[a]:
                continue
            for pa in pk[a].get("owns", []):
                for pb in pk[b].get("owns", []):
                    if overlap(pa, pb):
                        bad.append(f"{a} and {b} could run together and both own {pa if len(pa) > len(pb) else pb}")

    # Nothing a player sees is built before the milestone in front of it is judged.
    for i, p in pk.items():
        st = stage(p)
        gate = GATE_BEFORE.get(st)
        if gate and gate not in anc[i] and not p.get("early"):
            bad.append(f"{i} could start before {gate} and is not marked early")
        if gate and p.get("early") and gate in anc[i]:
            bad.append(f"{i} is marked early but waits for {gate}")
        if p.get("early") in ("documents", "allowed"):
            bad += [f"{i} is early and owns {x}, which players see" for x in p["owns"] if x.startswith(PLAYER_PATHS)]
        if st in JUDGE_OF and i not in anc[JUDGE_OF[st]]:
            bad.append(f"{i} belongs to {st} but {JUDGE_OF[st]} does not wait for it")
        if p["lane"] in TESTED_LANES and not i.endswith("/interfaces") and i not in UNTESTED and not any(
                pk[n]["who"] == "test author" and stage(pk[n]) == st for n in anc[i]):
            bad.append(f"{i} could be written before its tests")
        if p.get("follows") and p["follows"] not in anc[i]:
            bad.append(f"{i} follows {p['follows']} but does not wait for it")
        if p.get("cut"):
            for j, q in pk.items():
                if i in q.get("needs", []) and q["lane"] != "integration":
                    bad.append(f"{j} needs {i}, which may be cut")

    # Where a stage has several authors of tests, each package waits for the ones who write what judges it.
    authors = collections.defaultdict(list)
    for i, p in pk.items():
        for n in p.get("tests", []):
            authors[n].append(i)
            if n not in pk or stage(pk[n]) != stage(p):
                bad.append(f"{i} writes the tests of {n}, which is no package of its stage")
    for i, p in pk.items():
        bad += [f"{i} does not wait for {a}, which writes its tests" for a in authors.get(i, []) if a not in anc[i]]
        judged = p["lane"] in TESTED_LANES and not i.endswith("/interfaces") or i in JOINS.values()
        if judged and i not in authors and any(stage(pk[n]) == stage(p) for n in authors if n in pk):
            bad.append(f"nobody writes the tests of {i}")

    for st, i in JOINS.items():
        bad += [f"{i} joins the {STAGE_NAMES[st]} but does not own {c}" for c in CORE if c not in pk[i]["owns"]]
        core = [j for j, q in pk.items() if stage(q) == st and q["lane"] in ("core", "physics") and j not in anc[i]]
        bad += [f"{i} joins the {STAGE_NAMES[st]} but does not wait for {j}" for j in core
                if j not in ("release/saves",)]

    # Every acceptance check has one owner, at the milestone its document names.
    due = document_checks()
    owner = collections.defaultdict(list)
    for i, p in pk.items():
        for c in p.get("checks", []):
            owner[c].append(i)
    for c in data["later_checks"]:
        owner[c].append("later")
    for c, st in sorted(due.items()):
        if len(owner[c]) != 1:
            bad.append(f"{c} has {len(owner[c])} owners: {owner[c]}")
        elif st and owner[c][0] != "later" and owner[c][0].split("/")[0] != st:
            bad.append(f"{c} is due at {st} but {owner[c][0]} owns it")
    bad += [f"{c} is not in docs/tech, docs/direction or docs/design" for c in owner if c not in due]

    # Every simulation model is built once, or left for a later release.
    where = collections.defaultdict(list)
    for i, p in pk.items():
        for m in p.get("models", []):
            where[m].append(i)
    for m in data["later_models"]:
        where[m].append("later")
    bad += [f"{m} is built in {w}" for m, w in where.items() if len(w) != 1]
    for i, p in pk.items():
        for m in p.get("extends", []):
            if m not in where:
                bad.append(f"{i} extends {m}, which nobody builds")
            elif where[m][0] == "later" or where[m][0] not in anc[i]:
                bad.append(f"{i} extends {m} but does not wait for {where[m][0]}")
    models = sim_ids("M")
    if models:
        bad += [f"{m} is in docs/simulation but in no package" for m in sorted(models - set(where))]
        gone = set(where) - models - set(data["pending_models"])
        bad += [f"{m} is not in docs/simulation" for m in sorted(gone)]
    else:
        print("note: docs/simulation is not on this branch, so models were not compared with it")

    # Everything release 1 must contain is somebody's job.
    covered = collections.defaultdict(list)
    for i, p in pk.items():
        for s in p.get("covers", []):
            covered[s].append(i)
    names = {s["id"] for s in data["scope"]}
    bad += [f"nobody delivers {s}" for s in sorted(names - set(covered))]
    bad += [f"{s} is not in the scope list" for s in sorted(set(covered) - names)]
    # Risk 15: by orbit and return, each part of release 1 has at least been tried.
    tried = {s for i in anc["judge/orbit"] for k in ("covers", "tries") for s in pk[i].get(k, [])}
    bad += [f"no working version of {s} exists when orbit and return is judged" for s in sorted(names - tried)]
    bad += [f"{s} is tried but is not in the scope list" for p in pk.values() for s in p.get("tries", []) if s not in names]
    bad += check_status(pk)
    return bad, anc


def shorten(ids):
    """PRP-M1, PRP-M2, PRP-M3 becomes PRP-M1 to M3."""
    out, run = [], []

    def flush():
        if len(run) > 2:
            out.append(f"{run[0][0]}{run[0][1]} to {run[0][0].split('-')[-1]}{run[-1][1]}")
        else:
            out.extend(f"{a}{b}" for a, b in run)
        run.clear()

    for i in ids:
        m = re.match(r"^(.*?)(\d+)$", i)
        if not m:
            flush()
            out.append(i)
            continue
        key = (m[1], m[2])
        if run and (run[-1][0] != key[0] or int(run[-1][1]) + 1 != int(key[1])):
            flush()
        run.append(key)
    flush()
    return ", ".join(out)


def waves(pk, anc):
    """Longest chain of packages of the same stage in front of each package."""
    depth = {}

    def d(i):
        if i not in depth:
            same = [n for n in anc[i] if stage(pk[n]) == stage(pk[i])]
            depth[i] = 1 + max((d(n) for n in same), default=0)
        return depth[i]

    for i in pk:
        d(i)
    return depth


def render(data, pk, anc):
    depth = waves(pk, anc)
    link = lambda i: f"[{i}](#{i.replace('/', '')})"
    o = ["# Work packages", "",
         "Every piece of work up to the first release. One package is one thread, and its title is the thread's title. "
         "A package can start when everything in **Starts after** is merged, answered or judged. While it runs it is the "
         "only one that may change the paths it **owns**. The [production plan](production-plan.md) explains the order.", "",
         "Do not edit this page. It is written from [packages.toml](packages.toml) by "
         "[checks/plan.py](checks/plan.py), which also proves that there is no circle, that no two packages which could run "
         "together own the same path, and that every acceptance check, simulation model and part of release 1 has an owner.", "",
         "Which size a package has is a guess. What each size takes was measured on the first finished packages, in five-hour "
         "allowances of Puyang's Claude plan: "
         + ", ".join(f"{k} is {v:g}" for k, v in data["sizes"].items()) + ".", ""]
    ai = [p for p in pk.values() if "size" in p]
    o += ["| Stage | Packages | Allowances | Drawing and interface |", "|---|---|---|---|"]
    for st in STAGES:
        ps = [p for p in ai if stage(p) == st]
        tot = sum(data["sizes"][p["size"]] for p in ps)
        pic = sum(data["sizes"][p["size"]] for p in ps if p["lane"] in AI_SHARE_LANES)
        o.append(f"| [{STAGE_NAMES[st]}](#{STAGE_NAMES[st].lower().replace(' ', '-')}) | {len(ps)} | {tot:g} | {pic / tot:.0%} |")
    tot = sum(data["sizes"][p["size"]] for p in ai)
    o += [f"| All | {len(ai)} | {tot:g} | "
          f"{sum(data['sizes'][p['size']] for p in ai if p['lane'] in AI_SHARE_LANES) / tot:.0%} |", ""]
    for st in ["ask", "judge"]:
        o += [f"## {STAGE_NAMES[st]}", ""]
        waiting = "Waits for it" if st == "ask" else "Opens"
        o += [f"| Id | What | Starts after | {waiting} | Days, a guess |", "|---|---|---|---|---|"]
        for i, p in pk.items():
            if stage(p) != st:
                continue
            users = [j for j, q in pk.items() if i in q.get("needs", []) and not (st == "judge" and stage(q) == "ask")]
            shown = ", ".join(link(u) for u in users[:4]) + (f" and {len(users) - 4} more" if len(users) > 4 else "")
            o.append(f"| <a id=\"{i.replace('/', '')}\"></a>`{i}` | **{p['title']}.** {p['what']} | "
                     f"{', '.join(link(n) for n in p.get('needs', [])) or 'Now'} | {shown or 'The release'} | {p['days']} |")
        o.append("")
    for st in STAGES:
        o += [f"## {STAGE_NAMES[st]}", ""]
        ps = sorted((p for p in ai if stage(p) == st), key=lambda p: (depth[p["id"]], list(pk).index(p["id"])))
        o += ["Packages in one row can run at the same time. A row can start before the row above it is finished, "
              "as soon as each package's own needs are met.", "", "| Step | Packages |", "|---|---|"]
        for d in sorted({depth[p["id"]] for p in ps}):
            o.append(f"| {d} | {', '.join(link(p['id']) for p in ps if depth[p['id']] == d)} |")
        o.append("")
        for p in ps:
            i = p["id"]
            tags = [p["who"], p["lane"], f"size {p['size']}"]
            if p.get("early"):
                why = {"documents": ", documents only", "allowed": " if Puyang allows working ahead"}
                tags.append(f"may start before {link(GATE_BEFORE[st])}{why.get(p['early'], ' as experiment ' + p['early'])}")
            if p.get("follows"):
                tags.append(f"goes on in the thread of {link(p['follows'])}")
            if p.get("cut"):
                tags.append(f"number {p['cut']} to be cut")
            o += [f"<a id=\"{i.replace('/', '')}\"></a>**{p['title']}** (`{i}`)", "", p["what"], "",
                  f"- {', '.join(tags)}",
                  f"- Starts after: {', '.join(link(n) for n in p.get('needs', [])) or 'nothing'}",
                  f"- Owns: {', '.join(f'`{x}`' for x in p['owns'])}"]
            if p.get("tests"):
                o.append(f"- Writes what judges: {', '.join(link(n) for n in p['tests'])}")
            if p.get("checks"):
                o.append(f"- Must turn to passing: {shorten(p['checks'])}")
            if p.get("models"):
                o.append(f"- Builds models: {shorten(p['models'])}")
            if p.get("extends"):
                o.append(f"- Makes bigger: {shorten(p['extends'])}")
            names = {s["id"]: s["text"] for s in data["scope"]}
            if p.get("covers"):
                o.append(f"- Delivers: {', '.join(names[s] for s in p['covers'])}")
            if p.get("tries"):
                o.append(f"- Tries out: {', '.join(names[s] for s in p['tries'])}")
            if p.get("if_fails"):
                o.append(f"- If it misses its pass mark: {p['if_fails']}")
            o.append("")
    o += ["## Release 1, part by part", "",
          "What [game design](../design/game-design-document.md) 11.2 and 11.7 ask of release 1, and which package delivers it. "
          "A part with several packages grows in that order.", "", "| Part | Section | Delivered by |", "|---|---|---|"]
    order = {i: n for n, i in enumerate(pk)}
    for s in data["scope"]:
        who = sorted((i for i, p in pk.items() if s["id"] in p.get("covers", [])), key=order.get)
        o.append(f"| {s['text']} | {s['section']} | {', '.join(link(i) for i in who)} |")
    o += ["", "## Left for later releases", "",
          f"- Acceptance checks: {shorten(data['later_checks'])}",
          f"- Simulation models: {shorten(data['later_models'])}", ""]
    return "\n".join(o)


def urgency(data, pk):
    """Work left on the longest chain that starts with each package. A week holds about seven allowances, so one counts as a day."""
    users = collections.defaultdict(list)
    for i, p in pk.items():
        for n in p.get("needs", []):
            users[n].append(i)
    memo = {}

    def u(i):
        if i not in memo:
            p = pk[i]
            memo[i] = p.get("days", 0) + data["sizes"].get(p.get("size"), 0) + max((u(j) for j in users[i]), default=0)
        return memo[i]

    for i in pk:
        u(i)
    return memo


def load_status():
    f = HERE / "status.toml"
    s = tomllib.loads(f.read_text()) if f.exists() else {}
    return {"done": set(s.get("done", [])), "failed": set(s.get("failed", [])),
            "running": {r["id"]: r for r in s.get("running", [])}, "repair": {r["id"]: r for r in s.get("repair", [])},
            "loan": s.get("loan", []), "tests_ready": set(s.get("tests_ready", [])), "work_ahead": s.get("work_ahead", False), "slots": s.get("slots", 3)}


def unmet(pk, i, done, tests_ready):
    """What package i still waits for. An author of tests may merge them part by part, so a package whose own tests are in
    doesn't wait for the rest of that author's work."""
    return [n for n in pk[i].get("needs", []) if n not in done and not (i in tests_ready and i in pk[n].get("tests", []))]


def check_status(pk):
    """status.toml may only say things that can be true."""
    st = load_status()
    named = st["done"] | st["failed"] | set(st["running"]) | set(st["repair"]) | st["tests_ready"] | {x["to"] for x in st["loan"]}
    bad = [f"status.toml names {i}, which does not exist" for i in sorted(named - set(pk))]
    if bad:
        return bad
    for i in sorted(st["done"] | set(st["running"])):
        open_needs = unmet(pk, i, st["done"], st["tests_ready"])
        if open_needs:
            bad.append(f"status.toml: {i} is {'done' if i in st['done'] else 'running'} but {open_needs} is not done")
    judged = {n for p in pk.values() for n in p.get("tests", [])}
    bad += [f"status.toml: the tests of {i} are ready, but nobody writes any for it" for i in sorted(st["tests_ready"] - judged)]
    bad += [f"status.toml: {i} is done and also running or failed" for i in st["done"] & (set(st["running"]) | st["failed"])]
    bad += [f"status.toml: {i} failed but has no pass mark" for i in sorted(st["failed"])
            if pk[i]["lane"] != "judge" and not pk[i].get("if_fails")]
    bad += [f"status.toml: a repair of {i}, which did not fail" for i in sorted(set(st["repair"]) - st["failed"])]
    anc = ancestors(pk)
    for i, x in st["repair"].items():
        extra = [y for y in x.get("paths", []) if not any(y == z or y.startswith(z + "/") for z in repair_paths(pk, anc, i))]
        bad += [f"status.toml: the repair of {i} may not change {y}" for y in extra]
    return bad


def repair_paths(pk, anc, i):
    """What the repair of a failed package may change: what builders made for it, never its tests or documents.

    A judgment covers everything since the judgment before it. An experiment reaches one judgment further back,
    because it measures what that judgment looked at.
    """
    before = []
    for j in JUDGE_ORDER:
        if j == i or i in anc[j]:
            break
        before.append(j)
    if pk[i]["lane"] != "judge":
        before = before[:-1]
    known = set().union(*(anc[j] for j in before))
    return {x for n in (anc[i] | {i}) - known if pk[n]["who"] == "builder" for x in pk[n].get("owns", [])
            if not x.startswith(("Cargo", "xtask", "docs/", "conformance"))}


def targets(pk, anc, done):
    """For each package, the place of the first judgment still ahead that needs it."""
    ahead = [j for j in JUDGE_ORDER if j not in done]
    return {i: next((n for n, j in enumerate(ahead) if i == j or i in anc[j]), len(ahead)) for i in pk}, ahead


def held(p, done, work_ahead, failed):
    """Why a package whose needs are met must still wait, or an empty text."""
    gate = GATE_BEFORE.get(stage(p))
    if not p.get("early") or p["early"] == "documents" or gate in done:
        return ""
    lost = failed & set(GATE_BEFORE.values())
    if lost:
        return f"later work stops until {', '.join(sorted(lost))} passes"
    if p["early"] == "allowed" and not work_ahead:
        return f"no working ahead of {gate} unless Puyang allows it"
    return ""


def order(pk, target, first, done):
    """What comes first: a thread's own next package, then the next judgment, then the longest chain behind it."""
    return lambda i: (pk[i].get("follows") not in done, target[i], -first[i])


def show_next(data, pk, anc):
    st = load_status()
    done, running, failed = st["done"], st["running"], st["failed"]
    target, ahead = targets(pk, anc, done)
    rank = order(pk, target, urgency(data, pk), done)
    goal = lambda i: ahead[target[i]] if target[i] < len(ahead) else "later"
    ready = sorted((i for i, p in pk.items() if i not in done and i not in running and i not in failed
                    and not unmet(pk, i, done, st["tests_ready"])), key=rank)
    print(f"Next judgment: {ahead[0] if ahead else 'none, the game is out'}")
    for j in sorted(failed):
        print(f"FAILED {j}: {pk[j].get('if_fails', 'Redesign the idea that failed.')}")
        print("  " + (f"Being repaired on {st['repair'][j].get('branch', '?')}." if j in st["repair"] else
                      "Start one repair thread and note it as [[repair]]."))
        if "players" in pk[j]["who"]:
            print("  Ask Puyang for new players now. They take the longest.")
        print(f"  The repair may change: {', '.join(sorted(repair_paths(pk, anc, j)))}")
    busy = [(x, j, f"the repair of {j} may change its paths") for j, r in st["repair"].items()
            for x in r.get("paths", repair_paths(pk, anc, j))]
    busy += [(x["path"], x["to"], f"{x['path']} is lent to {x['to']}") for x in st["loan"]]

    def clash(i):
        """Why package i must leave its paths alone for now, or an empty text."""
        return next((why for x, holder, why in busy if holder != i for o in pk[i].get("owns", []) if overlap(x, o)), "")

    used = sum("waits_until" not in x for x in running.values()) + len(st["repair"])
    print(f"Running ({used} of {st['slots']} threads):")
    for i, x in list(running.items()) + [(f"repair of {i}", x) for i, x in st["repair"].items()]:
        stop = (held(pk[i], done, st["work_ahead"], failed) or clash(i)) if i in pk else ""
        print(f"  {i:26} since {x.get('since', '?')} on {x.get('branch', '?')}"
              + (f"  waits until {x['waits_until']}, takes no place" if "waits_until" in x else "")
              + (f"  STOP IT: {stop}" if stop else ""))
    print("Waiting for people, most urgent first:")
    for i in ready:
        if "days" in pk[i]:
            print(f"  {i:26} for {goal(i):20} {pk[i]['title']}")
    waits = {i: held(pk[i], done, st["work_ahead"], failed) or clash(i) for i in ready}
    print(f"Threads that can start, most urgent first ({max(0, st['slots'] - used)} free now):")
    for i in ready:
        if "size" in pk[i] and not waits[i]:
            tail = f"  (goes on in the thread of {pk[i]['follows']})" if pk[i].get("follows") else ""
            print(f"  {i:26} for {goal(i):20} size {pk[i]['size']}  {pk[i]['lane']:11} {pk[i]['title']}{tail}")
    for why in sorted({w for w in waits.values() if w}):
        print(f"Held back, {why}: {', '.join(i for i in ready if waits[i] == why)}")


def simulate(data, pk, anc, st, per_day, rework, threads, fail_once, work_ahead):
    """Days from now until each package is done. Threads share the AI use of a day equally."""
    first = urgency(data, pk)
    done, day, when, failed = set(st["done"]), 0.0, {i: 0.0 for i in st["done"]}, set()
    left = {i: data["sizes"][p["size"]] * rework * (RUNNING_LEFT if i in st["running"] else 1)
            for i, p in pk.items() if "size" in p}
    wait = {i: float(p["days"]) for i, p in pk.items() if "days" in p}
    will_fail = {j for j in JUDGE_ORDER if j not in done} if fail_once else set()
    stage_work = collections.Counter()
    for p in pk.values():
        if "size" in p:
            stage_work[stage(p)] += data["sizes"][p["size"]] * rework
    step = 0.25
    built = {"judge/night-engine": "ground", "judge/earth": "seat", "judge/campaign": "release", "judge/era-players": "release"}
    share_of = {"judge/night-engine": 0.05, "judge/earth": 0.05, "judge/campaign": 0.05, "judge/era-players": 0.1,
                "judge/release": 0.05}
    mend = lambda i: share_of.get(i, REPAIR_SHARE) * stage_work[built.get(i, i.split("/")[1])]
    repair = {i: mend(i) for i in st["failed"] if pk[i]["lane"] == "judge"}
    failed |= set(repair)
    will_fail -= failed
    while len(done) < len(pk) and day < 3000:
        target, _ = targets(pk, anc, done)
        ready = [i for i, p in pk.items() if i not in done and i not in repair and not unmet(pk, i, done, st["tests_ready"])
                 and not held(p, done, work_ahead, failed)]
        ai = sorted((i for i in ready if i in left), key=order(pk, target, first, done))
        ai = (list(repair) + ai)[:threads]
        for i in ai:
            pot = repair if i in repair else left
            pot[i] -= per_day * step / len(ai)
        for i in ready:
            if i in wait:
                wait[i] -= step
        day += step
        for i in [i for i, v in repair.items() if v <= 1e-9]:
            del repair[i]
            wait[i] = pk[i]["days"] + (NEW_PLAYERS_DAYS if "players" in pk[i]["who"] else 0)
        for i in ready:
            if left.get(i, 1) <= 1e-9 or wait.get(i, 1) <= 1e-9:
                if i in will_fail:
                    will_fail.discard(i)
                    failed.add(i)
                    repair[i] = mend(i)
                    continue
                failed.discard(i)
                done.add(i)
                when[i] = day
    return when


def schedule(data, pk, anc):
    st = load_status()
    print("Weeks from now to each judgment. Measured sizes and AI use. People's days and the cost of a failure are guesses.")
    #        name        allowances a day, sizes times, threads, every judgment fails once, work ahead allowed
    # Middle adds half to the measured sizes, for directing and for harder work than the groundwork.
    # Slow takes them three times, which is about what we guessed before we measured.
    a = WEEK / 7
    cases = [("fast", FIRST_WEEK / 7, 1.0, 5, False, False), ("middle", a, 1.5, 5, False, False),
             ("ahead", a, 1.5, 5, False, True), ("one fail", a, 1.5, 5, True, False),
             ("slow", a, 3.0, 5, True, False)]
    res = {n: simulate(data, pk, anc, st, *c) for n, *c in cases}
    print("  " + " " * 24 + "".join(f"{n:>9}" for n, *_ in cases))
    for i in JUDGE_ORDER:
        print(f"  {i:24}" + "".join(f"{res[n][i] / 7:9.1f}" for n, *_ in cases))
    size = lambda i: 0 if i in st["done"] else data["sizes"].get(pk[i].get("size"), 0) + pk[i].get("days", 0)
    for goal in ("judge/stand", "judge/release"):
        chain, i = [goal], goal
        first = {}

        def reach(i):
            if i not in first:
                first[i] = size(i) + max((reach(n) for n in pk[i].get("needs", [])), default=0)
            return first[i]

        while pk[i].get("needs"):
            i = max(pk[i]["needs"], key=reach)
            chain.append(i)
        print(f"  Longest chain to {goal}: {' < '.join(reversed(chain))}")
    for n, a, r, t, f, w in cases:
        print(f"  {n}: {a:.2f} allowances a day, every size times {r:g} for review and repair, {t} threads at once, "
              + ("every judgment fails once, " if f else "nothing fails, ") + ("working ahead" if w else "nobody works ahead"))


def main():
    data, pk = load()
    cmd = sys.argv[1] if len(sys.argv) > 1 else "check"
    bad, anc = verify(data, pk)
    page = HERE / "work-packages.md"
    if not bad and cmd != "write" and (not page.exists() or page.read_text() != render(data, pk, anc)):
        bad.append("work-packages.md is older than packages.toml. Run: plan.py write")
    for b in bad:
        print("WRONG:", b)
    if bad:
        raise SystemExit(1)
    if cmd == "write":
        page.write_text(render(data, pk, anc))
        print(f"wrote work-packages.md: {len(pk)} packages")
    elif cmd == "next":
        show_next(data, pk, anc)
    elif cmd == "schedule":
        schedule(data, pk, anc)
    else:
        print(f"ok: {len(pk)} packages. No circle and no shared path. Every check, model and part of release 1 has an owner, "
              "and tests come before code")


if __name__ == "__main__":
    main()
