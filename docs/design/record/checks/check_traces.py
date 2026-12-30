#!/usr/bin/env python3
"""Checks the tables of docs/design/record against each other and against the documents they rest on,
and prints the traces of the fifteen ways to break the supplied engine (BEN 5.6).

    python3 check_traces.py            all checks, one line each
    python3 check_traces.py --notes    the same, with two notes for whoever changes a table, which judge nothing
    python3 check_traces.py --traces   the traces and the table of missing sensors as they stand in REC 4.11
    python3 check_traces.py --write    writes both into 04-the-why-trace.md

It uses the standard library only and reads the tables from the Markdown files, so the text is the data."""
import itertools, math, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DOCS = HERE.parent.parent
LOG, WHY = (HERE / n for n in ('03-the-log.md', '04-the-why-trace.md'))
SIM10 = DOCS / 'simulation/10-failures-and-reliability.md'
SIM15 = DOCS / 'simulation/15-prediction-and-explanation.md'
BEN5 = DOCS / 'design/articles/05-a-firing.md'


def table(path, *head):
    """The first table in a file whose header starts with these cells, as lists of cells."""
    rows, on = [], False
    for line in path.read_text().splitlines():
        cells = [c.strip() for c in line.strip().strip('|').split('|')]
        if not on and line.startswith('|') and tuple(cells[:len(head)]) == head: on = True; continue
        if on and not line.startswith('|'): return rows
        if on and not set(line) <= set('|-: '): rows.append(cells)
    raise SystemExit(f'no table {head} in {path.name}')


def ticks(cell): return re.findall(r'`([^`]+)`', cell)


def tables(path, *head):
    """All tables in a file whose header starts with these cells."""
    out, on = [], False
    for line in path.read_text().splitlines():
        cells = [c.strip() for c in line.strip().strip('|').split('|')]
        if line.startswith('|') and tuple(cells[:len(head)]) == head: on = True; continue
        if on and not line.startswith('|'): on = False
        if on and not set(line) <= set('|-: '): out.append(cells)
    return out


TYPES = {int(r[0]): dict(id=ticks(r[1])[0], words=dict((w, int(n)) for n, w in re.findall(r'(\d+) ([a-z][a-z-]+)', r[5]))) for r in table(LOG, 'No.', 'Id', 'Said of')}
NO = {t['id']: n for n, t in TYPES.items()}
FAULTS = {r[0]: dict(id=ticks(r[1])[0], name=r[2], sentence=r[3]) for r in table(LOG, 'No.', 'Id', 'Name')}


def numbers(cell, groups):
    out = set()
    for part in re.split(r',\s*', cell.split(':')[0].split(' because')[0]):
        m = re.match(r'^(\d+)(?: to (\d+))?\b', part)
        if m: out |= set(range(int(m[1]), int(m[2] or m[1]) + 1))
        elif part.strip() in groups: out |= groups[part.strip()]
    return out


GROUPS = {}
for g, c in table(LOG, 'Group', 'Types'): GROUPS[g] = set().union(*(set(range(int(a), int(b or a) + 1)) for a, b in re.findall(r'(\d+)(?: to (\d+))?', c)))
MAY = {}
for child, parents in table(LOG, 'Child', 'May be caused by'):
    p = set(TYPES) - {42, 45} if parents.startswith('every type but 42 and 45') else numbers(parents, GROUPS)
    for c in numbers(child, {}): MAY[c] = p if c != 45 else set(TYPES)

SEEN = {}                                          # event key: (readings, after inspect, always)
for ev, during, when, wreck in table(WHY, 'Event', 'During the firing, any one of', 'It shows it when it reads', 'After `inspect`'):
    for key in ticks(ev): SEEN[key] = (ticks(during), wreck.startswith('yes'), any(w in during for w in ('seen', 'known when made', 'on record')))
ROWS = {r[0]: set(re.findall(r'F\d+', r[1])) for r in table(SIM10, 'Part', 'Rows it can have')}      # the failures that each part can have (FLR-M5)
PART_ROWS = {'pumps': ROWS['Pumps and turbine'], 'chamber': ROWS['Engine: chamber with injector and igniter'], 'cooling': ROWS['Cooling'], 'nozzle': ROWS['Nozzle']}
PUBLIC = {k: ticks(b) for a, b in table(WHY, 'Event', 'Possible direct causes') for k in ticks(a)}
SECOND = {ticks(a)[0] if ticks(a) else a: b for a, b in table(WHY, 'Origin', 'Second form')}
STANDS_FOR = {ticks(a)[0]: b for a, b in table(LOG, 'Event', 'Failure')}
SEVERITY = {k: int(r[0]) for r in table(LOG, 'Severity', 'Meaning', 'These events have it') for k in ticks(r[2])}
QUANTITIES = {}
for step, rows in ((3, tables(LOG, 'No.', 'Id', 'Unit')), (2, tables(LOG, 'No.', 'Id', 'No.', 'Id', 'No.', 'Id'))):
    for r in rows:
        for i in range(0, len(r) - 1, step):
            if r[i].isdigit(): QUANTITIES.setdefault(int(r[i]), []).append(ticks(r[i + 1])[0])
SENTENCE = {}
for ev, text in table(WHY, 'Event', 'Sentence'):
    for key in ticks(ev): SENTENCE[(key, 'not known' in ev)] = text


def look(tab, key):
    """The row for an event key such as `engine-limit/pump-speed`, or for its type alone."""
    return tab.get(key, tab.get(key.split('/')[0]))


# --- the fifteen ways, as BEN 5.6 describes them -------------------------------------------------------------
# name, events {short: (key, part, sentence or None, seconds)}, links (child, parent), outcome. None as time: before the test.
def plan(what, now, default): return f'The plan said: {what} {now}. The default is {default}.'
def made(phrase, now, was, block=1): return f'The design has {phrase.format(now)}. Block {block} has {phrase.format(was)}.'
def hand(done): return f'By hand, {done}.'
def proc(done): return f'By Procedure, {done}.'


OX, AL = 'oxygen', 'alcohol'
PLAN, DESIGN = 'decision/plan', 'decision/design'
WAYS = [
    ('Throttle 0.70', dict(a=(PLAN, 'plan', plan('throttle', '0.70', '1.00')), b=('command/throttle', 'engine', proc('the throttle was set to 0.70')),
        c=('engine-limit/chug', 'chamber', None)), 'ab bc', 'c'),
    ('70 s with the supplied load', dict(a=(PLAN, 'plan', plan('run for', '70 s', '30 s')), b=('ran-out/dry', OX, 'The oxygen tank ran dry 11 s before the planned end.'),
        c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'ab bc cd', 'd'),
    ('800 kg of alcohol, 45 s', dict(a=(PLAN, 'plan', plan('alcohol loaded', '800 kg', '1,200 kg')), z=(PLAN, 'plan', plan('run for', '45 s', '30 s')), l=('ground-work/loaded', AL, '800 kg of alcohol was loaded.'),
        b=('ran-out/dry', AL, 'The alcohol tank ran dry 6 s before the planned end.'), c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'al lb zb bc cd', 'd'),
    ('Igniter 0.12 s late', dict(a=(PLAN, 'plan', plan('igniter', '0.12 s', '−0.20 s')), b=('command/igniter_delay', 'engine', proc('the igniter was set to 0.12 s after the propellant')),
        c=('engine-started/spiked', 'chamber', None), d=('engine-part-failed/F07', 'chamber', None), e=('leak-or-fire/exploded', 'engine', None)), 'ab bc cd de', 'e'),
    ('Oxygen tank at 1.05 bar', dict(a=(PLAN, 'plan', plan('oxygen tank pressure', '1.05 bar', '2.4 bar')), b=('command/oxygen.gas_setting', OX, proc('the oxygen tank was set to 1.05 bar')),
        c=('engine-limit/oxygen-suction', 'pumps', None)), 'ab bc', 'c'),
    ('Alcohol gas supply off at ignition', dict(a=('command/alcohol.gas_supply', AL, hand("the alcohol tank's gas supply was turned off")), b=('tank-pressure/below', AL, None),
        c=('load-over-strength/outside-pressure', AL, None)), 'ab bc', 'c'),
    ('Oxygen feed valve shut after 10 s', dict(a=('command/oxygen.feed_valve', OX, hand("the oxygen tank's feed valve was shut")), b=('ran-out/line-empty', OX, None),
        c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'ab bc cd', 'd'),
    ('Oxygen vent open after 10 s', dict(a=('command/oxygen.vent', OX, hand("the oxygen tank's vent was opened")), b=('tank-pressure/below', OX, None),
        c=('engine-limit/oxygen-suction', 'pumps', None)), 'ab bc', 'c'),
    ('Alcohol drained with vent shut and gas off', dict(a=('command/alcohol.vent', AL, hand("the alcohol tank's vent was shut")), z=('command/alcohol_drain', AL, hand("the alcohol tank's drain was opened")),
        b=('tank-pressure/below', AL, None), c=('load-over-strength/outside-pressure', AL, None)), 'ab zb bc', 'c'),
    ('One engine fired until its bearing fails', dict(a=('engine-stopped/ordered', 'engine', 'Earlier use: 12 firings, 360 s in all.'), z=('ground-work/built', 'pumps', 'The pumps of this unit held less than most.'),
        c=('engine-limit/wear', 'pumps', None), d=('engine-part-failed/F01', 'pumps', None)), 'ac zc cd', 'd'),
    ('Holes of 2.5 mm', dict(a=(DESIGN, 'chamber', made('injector holes of {}', '2.5 mm', '5.0 mm')), b=('instability', 'chamber', None), c=('engine-part-failed/F05', 'chamber', None)), 'ab bc', 'c'),
    ('A wall of steel', dict(a=(DESIGN, 'cooling', made('a wall of {}', 'steel', 'nickel')), b=('engine-limit/throat-wall', 'cooling', None), c=('engine-part-failed/F06', 'cooling', None)), 'ab bc', 'c'),
    ('A wall of 1.2 mm', dict(a=(DESIGN, 'cooling', made('a throat wall of {}', '1.2 mm', '2.5 mm')), b=('load-over-strength/wall-strength', 'cooling', None), c=('engine-part-failed/F06', 'cooling', None)), 'ab bc', 'c'),
    ('A bell with area ratio 12', dict(a=(DESIGN, 'nozzle', made('a nozzle with area ratio {}', '12', '4')), b=('engine-limit/separation', 'nozzle', None), c=('engine-part-failed/F09', 'nozzle', None)), 'ab bc', 'c'),
    ('An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar', dict(y=(PLAN, 'plan', plan('alcohol tank pressure', '7.5 bar', '2.2 bar')),   # its control starts at 7.5 bar, so no order is logged (3.4)
        s=(DESIGN, AL, made('a barrel skin of {}', '0.4 mm', '1.6 mm', 2)), v=(DESIGN, AL, made('a relief valve that opens at {}', '8 bar', '2.7 bar', 2)),   # the steel is stronger, so it has no share
        b=('tank-pressure/above', AL, None), c=('load-over-strength/skin', AL, None), d=('leak-or-fire/exploded', AL, None)), 'yb sb sc bc vc cd', 'd'),
]
# what the supplied Procedure does in every firing: innocent, visible, and at its reference (4.8)
ALWAYS_DONE = [(f'command/{t}.{c}', t) for t in (OX, AL) for c in ('vent', 'gas_supply', 'gas_setting', 'feed_valve')] + [('command/throttle', 'engine'), ('command/igniter_delay', 'engine'),
    ('ground-work/loaded', OX), ('ground-work/loaded', AL), ('engine-started/lit', 'engine')]
ENGINE = 'chamber_pc oxygen_flow fuel_flow pump_speed oxygen_inlet fuel_inlet oxygen_pump_outlet fuel_pump_outlet oxygen_manifold fuel_manifold turbine_temp throat_wall_temp nozzle_wall_temp coolant_temp pump_temp vibration peroxide_level oxygen_valve fuel_valve turbine_valve'.split()
TANK = 'gas_pressure level liquid_temp vent_position gas_gauge'.split()
FITTED = set(ENGINE) | {f'{t}.{c}' for t in (OX, AL) for c in TANK}
ALWAYS = {'chamber_pc'} | {f'{t}.{c}' for t in (OX, AL) for c in ('gas_pressure', 'level')}   # at least one sensor, BEN 3.9 and 4.8
SHOWN_AS = dict(pump_speed='Pump speed', throat_wall_temp='Throat wall', vibration='Vibration', chamber_pc='Chamber pressure', oxygen_manifold='Oxygen at the injector', fuel_manifold='Alcohol at the injector',
    oxygen_inlet='Oxygen pump inlet', fuel_inlet='Alcohol pump inlet', oxygen_flow='Oxygen flow', fuel_flow='Alcohol flow', fuel_pump_outlet='Alcohol pump outlet', peroxide_level='Peroxide',
    gas_pressure='Gas pressure', gas_gauge='Gauge on the tank', level='Level', shell_strain='Strain of the barrel', turbine_temp='Turbine inlet')


def readings(ev):
    """The channels that show an event (4.4), with {tank} and {side} filled in."""
    key, part = ev[0], ev[1]
    row = SEEN.get(key) or SEEN.get(key.split('/')[0])
    if row is None: raise SystemExit(f'4.4 has no row for {key}')
    side = 'fuel' if part == AL else 'oxygen'
    return [c.format(tank=part if part in (OX, AL) else OX, side=side) for c in row[0]], row[1], row[2]


def observed(ev, fitted, inspected):
    chans, wreck, always = readings(ev)
    if always: return True
    return any(c in fitted for c in chans) or (wreck and inspected)


def severity(key):
    """By 3.3. A key such as `engine-limit/chug` or `engine-part-failed/F03` names a quantity or a mechanism and stands for the word that begins the state."""
    kind = key.split('/')[0]
    first = {'engine-limit': 'passed', 'engine-part-failed': 'failed', 'instability': 'began'}.get(kind)
    return SEVERITY.get(f'{kind}/{first}' if first else key, SEVERITY.get(kind, 0))


def parents_of(way): return {c: [l[0] for l in way[2].split() if l[1] == c] for c in way[1]}


def ancestors(way, e):
    par, out, todo = parents_of(way), set(), [e]
    while todo:
        for p in par[todo.pop()]:
            if p not in out: out.add(p); todo.append(p)
    return out


def outcomes(way, fitted, inspected):
    """4.2: the observed events of severity 3 or more, or else those of the highest, less the ancestors of any of them."""
    seen = [e for e, ev in way[1].items() if severity(ev[0]) and observed(ev, fitted, inspected)]
    top = max((severity(way[1][e][0]) for e in seen), default=0)
    seen = [e for e in seen if severity(way[1][e][0]) >= min(3, top)]
    left = [e for e in seen if not any(e in ancestors(way, o) for o in seen)]
    return sorted(left, key=lambda e: (-severity(way[1][e][0]), list(way[1]).index(e)))


def free_part(way, fitted):
    """4.2: the earliest loss that leads to the outcome over observed events, as things stood when the test ended."""
    outs = outcomes(way, fitted, False)
    if not outs: return None
    par, best, todo = parents_of(way), outs[0], [outs[0]]
    while todo:
        for p in par[todo.pop()]:
            if observed(way[1][p], fitted, False):
                todo.append(p)
                if severity(way[1][p][0]) >= 3 and list(way[1]).index(p) < list(way[1]).index(best): best = p
    return best


def walk(way, fitted=FITTED, inspected=True, start=None):
    """PRE-M11, with evidence as in 4.4. Returns the shown events, the gaps and the origins, or None if nothing was seen to go wrong."""
    evs, parents = way[1], parents_of(way)
    if start is None:
        start = (outcomes(way, fitted, inspected) or [None])[0]
        if start is None: return None
    shown, todo, gaps, origins = [start], [start], [], []
    while todo:
        e = todo.pop(0)
        if not parents[e]: origins.append(e)
        for p in parents[e]:
            if observed(evs[p], fitted, inspected):
                if p not in shown: shown.append(p); todo.append(p)
            elif e not in gaps: gaps.append(e)
    return shown, gaps, origins


def causes(key, part=None):
    """The possible direct causes of 4.5. A failure without a mechanism takes those of every mechanism that its part can have."""
    if key != 'engine-part-failed': return look(PUBLIC, key) or []
    can = PART_ROWS[part] if part else set().union(*PART_ROWS.values())
    return list(dict.fromkeys(c for k, cs in PUBLIC.items() if k.startswith(key + '/') and k.split('/')[1] in can for c in cs))


def known(way, e, fitted, inspected):
    """4.4: a mechanism is known after the inspection, or when the crossing that caused it is itself shown."""
    parents = [way[1][p] for p in parents_of(way)[e]]
    return inspected or any(observed(p, fitted, inspected) for p in parents if p[0].split('/')[0] not in ('decision', 'command', 'gate', 'ground-work'))


def as_known(way, e, fitted, inspected):
    """The key of an event as far as the player can tell."""
    key = way[1][e][0]
    return key if not key.startswith('engine-part-failed') or known(way, e, fitted, inspected) else 'engine-part-failed'


def reach(key, part=None):
    """Every event key that the public table reaches from this one, in one step or several."""
    seen, todo = set(), [key]
    while todo:
        k = todo.pop()
        for c in causes(k, part if k == key else None):
            if c not in seen: seen.add(c); todo.append(c)
    return seen


def fits(key, pattern): return key == pattern or key.split('/')[0] == pattern


def gap(way, e, fitted, inspected):
    """The two lists of 4.5 for a gap below event e."""
    evs = way[1]
    missing, key, part = [], as_known(way, e, fitted, inspected), evs[e][1]
    for cause in causes(key, part):
        if look(SEEN, cause) is None: raise SystemExit(f'4.4 has no row for {cause}, a cause in 4.5')
        for c in readings((cause, part))[0]:
            if c not in fitted and c not in missing: missing.append(c)
    can = reach(key, part)
    could = [k for k, ev in evs.items() if k != e and k not in ancestors_down(way, e) and any(fits(ev[0], c) for c in can) and observed(ev, fitted, inspected)]
    return missing, could


def ancestors_down(way, e): return {k for k in way[1] if e in ancestors(way, k)}


def say(way, e, fitted, inspected):
    key, part, text = way[1][e]
    if text: return text
    if key.startswith('engine-part-failed'):
        if not known(way, e, fitted, inspected): return SENTENCE[('engine-part-failed', True)].format(part=part)
        return FAULTS[key.split('/')[1]]['sentence'].replace('{part}', part)
    s = look({k[0]: v for k, v in SENTENCE.items() if not k[1]}, key)
    if s is None: raise SystemExit(f'4.6 has no sentence for {key}')
    return s.replace('{tank}', f'{part} tank').replace('{part}', f'{part} tank' if part in (OX, AL) else part)


def who(way, e, fitted, inspected):
    ev = way[1][e]
    chans, wreck, always = readings(ev)
    if ev[0] == 'ground-work/built': return 'found at the inspection'
    if ev[0].startswith('ground-work'): return "the stand's record"
    if ev[0].split('/')[0] in ('decision', 'command'):
        return {'decision': 'the plan' if ev[0].endswith('plan') else 'the design', 'command': 'the log of orders'}[ev[0].split('/')[0]]
    have = [c for c in chans if c in fitted]
    if have: return SHOWN_AS[have[0].split('.')[-1]]
    return 'seen from the stand' if always else 'found at the inspection'


def traces():
    out = ['| Way | The trace, from the outcome back | Ends at |', '|---|---|---|']
    kind = {'decision/design': 'design', 'decision/plan': 'procedure', 'command': 'command', 'ground-work/built': 'build', 'engine-stopped': 'earlier damage'}
    for way in WAYS:
        shown, gaps, origins = walk(way)
        assert not gaps, way[0]
        order = sorted(shown, key=lambda k: -list(way[1]).index(k)) if len(origins) == 1 else shown
        text = '<br>'.join(f'{say(way, e, FITTED, True)} *({who(way, e, FITTED, True)})*' for e in order)
        out.append(f"| {way[0]} | {text} | {', '.join(dict.fromkeys('procedure' if (way[1][o][2] or '').startswith('The Procedure') else look(kind, way[1][o][0]) for o in origins))} |")
    return '\n'.join(out)


def missing():
    out = ['| Way | Taken off | What stays above the gap | The first list of the box | The second list |', '|---|---|---|---|---|']
    empty, blind, other = [], [], []
    for way in WAYS:
        rows = []
        for c in sorted(FITTED - ALWAYS):
            fitted = FITTED - {c}
            r = walk(way, fitted)
            if r is None: blind.append((c, way[0])); continue
            if r[0][0] != way[3]: other.append((c, way[0], say(way, r[0][0], fitted, True)))
            if not r[1]: continue
            e = r[1][0]
            m, could = gap(way, e, fitted, True)
            assert c in m, (way[0], c, m)
            rows.append((c, e, m, could, fitted))
        if not rows: empty.append(way[0]); continue
        for c, e, m, could, fitted in rows:
            out.append(f"| {way[0]} | `{c}` | {say(way, e, fitted, True)} | {', '.join(SHOWN_AS[x.split('.')[-1]] for x in m)} | {' '.join(say(way, x, fitted, True) for x in could) or 'none'} |")
    low = lambda w: w[0].lower() + w[1:]
    text = '\n\nNo single reading opens a gap in: ' + '; '.join(map(low, empty)) + '.'
    text += '\n\nWhat else a missing reading can do:\n'
    for c, w in blind: text += f'\n- **{w}, without `{c}`:** nothing shows that anything passed a limit. The test has no outcome. The page says that the plan was past this limit and that no sensor read it (1.4).'
    for c, w, said in other: text += f'\n- **{w}, without `{c}`:** the trace starts lower, at "{said}"'
    return '\n'.join(out) + text


# --- three accidents of document 15, section 8, to see whether the tables hold for more than a stand ---------
ACCIDENTS = {
    'Apollo 13': dict(ev=dict(volt=44, drop=43, stuck=43, heat=43, weld=28, hot=24, wire=28, fans=32, short=22, fire=9, burst=10),
        links='drop>stuck stuck>heat volt>weld heat>weld weld>hot heat>hot hot>wire wire>short fans>short short>fire fire>burst'),
    'CRS-7': dict(ev=dict(design=44, weak=43, accel=35, strut=10, bottle=9, dome=10, tank=10), links='design>strut weak>strut accel>strut strut>bottle bottle>dome dome>tank'),
    'Ariane 501': dict(ev=dict(kept=44, unprot=44, notest=44, speed=35, backup=20, active=20, wrong=20, nozzles=32, angle=14, broke=13),
        links='kept>backup unprot>backup notest>backup speed>backup kept>active unprot>active notest>active speed>active backup>wrong active>wrong nozzles>angle angle>broke'),
}


def checks():
    ok = lambda name, bad, note='': print(f"{'pass' if not bad else 'FAIL'}  {name}{'  ' + note if note else ''}{'  ' + str(bad)[:300] if bad else ''}") or bool(bad)
    fails = 0
    sim = table(SIM15, 'Type', 'Event', 'Owner')
    fails += ok('types are 1 to 46, as in PRE-M10', [n for n in range(1, 47) if n not in TYPES] + [r[0] for r in sim if int(r[0]) not in TYPES], f'{len(TYPES)} types')
    ids = [t['id'] for t in TYPES.values()]
    fails += ok('no event id twice', [i for i in ids if ids.count(i) > 1])
    bad = [k for k in SEVERITY if k.split('/')[0] not in NO or ('/' in k and k.split('/')[1] not in TYPES[NO[k.split('/')[0]]]['words'])]
    fails += ok('every event of 3.3 is a type or a word of 3.4', bad, f'{len(SEVERITY)} with a severity above 0')
    names = [n for v in QUANTITIES.values() for n in v]
    fails += ok('no quantity and no number of 3.9 twice', [n for n in names if names.count(n) > 1] + [k for k, v in QUANTITIES.items() if len(v) > 1], f'{len(names)} quantities')
    used = {q for r in table(LOG, 'No.', 'Id', 'Said of') for q in ticks(r[3])}
    fails += ok('every quantity that 3.4 names is in 3.9', sorted(used - set(names)))
    lines = {ticks(r[0])[0] for r in tables(BEN5, 'Line', 'Part')}
    fails += ok('101 to 199 are the lines of BEN 5.5', sorted(lines ^ {v[0] for k, v in QUANTITIES.items() if 100 < k < 200}), f'{len(lines)} lines')
    fails += ok('words of each type count up from 1', [t['id'] for t in TYPES.values() if t['words'] and sorted(t['words'].values()) != list(range(1, len(t['words']) + 1))])
    f10 = [r[0] for r in table(SIM10, 'ID', 'Fault')]
    fails += ok('every row of the failure table has a name', sorted(set(f10) ^ set(FAULTS)), f'{len(FAULTS)} failures')
    fid = [f['id'] for f in FAULTS.values()]
    fails += ok('no failure id twice, all lower case with hyphens', [i for i in fid if fid.count(i) > 1 or not re.fullmatch(r'[a-z0-9]+(-[a-z0-9]+)*', i)])
    fails += ok('every failure of the second table of 3.8 exists', [b for b in STANDS_FOR.values() if b not in FAULTS] + [a for a in STANDS_FOR if a.split('/')[0] not in NO])
    fails += ok('every type has a list of causes', [n for n in TYPES if n not in MAY])
    fails += ok('a reading causes only decisions and ground work', [n for n in TYPES if n not in (32, 33, 34, 43, 44, 45) and MAY[n] & {42, 45}])
    size = 8 + 3 * 4 + 2 * 2 + 2 * 8 + 4 + 4 + 4 * 1 + 1 + 3
    fails += ok('an event is 56 bytes with the two new fields', [] if size == 56 else [size])
    bad = [(w[0], l) for w in WAYS for l in w[2].split() if NO[w[1][l[0]][0].split('/')[0]] not in MAY[NO[w[1][l[1]][0].split('/')[0]]]]
    fails += ok('every link of the fifteen ways is allowed by 3.5', bad, f'{sum(len(w[2].split()) for w in WAYS)} links')
    bad = [(a, l) for a, d in ACCIDENTS.items() for l in d['links'].split() if d['ev'][l.split('>')[0]] not in MAY[d['ev'][l.split('>')[1]]]]
    fails += ok('every link of the three accidents of document 15 is allowed', bad, f"{sum(len(d['links'].split()) for d in ACCIDENTS.values())} links")
    bad = []
    for w in WAYS:
        for l in w[2].split():
            c, p = w[1][l[1]][0], w[1][l[0]][0]
            if not any(fits(p, x) for x in (look(PUBLIC, c) or [])): bad.append((c, p))
    fails += ok('every true cause of the fifteen ways is a possible cause in 4.5', bad)
    fails += ok('every possible cause in 4.5 has its readings in 4.4', [c for cs in PUBLIC.values() for c in cs if look(SEEN, c) is None])
    has = lambda key: key.startswith('command') or any(k[0] == key or k[0].split('/')[0] == key or k[0] == key.split('/')[0] for k in SENTENCE)
    fails += ok('every event of 4.4 and every cause in 4.5 has a sentence in 4.6', sorted({k for k in list(SEEN) + [c for cs in PUBLIC.values() for c in cs] if not has(k)} - {'phase'}))
    fails += ok('every event of 4.4 with a severity has its causes in 4.5', [k for k in SEEN if severity(k) and look(PUBLIC, k) is None and not any(p.split('/')[0] == k for p in PUBLIC)])
    want = ['decision/plan', 'decision/design', 'decision/procedure', 'decision/block-frozen', 'command/by-hand', 'command/by-procedure', 'gate/go-past-limit', 'ground-work/built', 'ground-work/loaded']
    fails += ok('every origin of the Stand has a second form', [k for k in want if k not in SECOND])
    bad = [(w[0], outcomes(w, FITTED, True)) for w in WAYS if outcomes(w, FITTED, True) != [w[3]]]
    fails += ok('4.2 finds the outcome of each way, and one only', bad)
    first = {3: 'd', 12: 'b', 14: 'd'}
    bad = [(w[0], free_part(w, FITTED)) for i, w in enumerate(WAYS) if free_part(w, FITTED) != first.get(i, w[3])]
    fails += ok('4.2 finds the free part of each way', bad)
    use, weak = math.log(1.72 / 0.8), math.log(2.9 / 1.72)
    fails += ok('the example of 4.8: 59% and 41%', [] if (round(100 * use / (use + weak)), round(100 * weak / (use + weak))) == (59, 41) else [use, weak])
    n = sum(any(fits(k, c) for c in reach(w[1][e][0])) for w in WAYS for off in FITTED - ALWAYS for r in [walk(w, FITTED - {off})] if r for e in r[1] for k, _ in ALWAYS_DONE)
    if '--notes' in sys.argv: print(f'note  {n} orders and loads at their reference would stand in the second lists of 4.11 without the rule of 4.5')
    bad = [w[0] for w in WAYS if walk(w)[1] or len(walk(w)[0]) != len(w[1])]
    fails += ok('with the sensors as supplied and the inspection done, every trace is whole (BEN-18)', bad)
    want = {1: 'pump_speed', 11: 'throat_wall_temp', 13: 'vibration', 9: 'vibration'}
    bad = []
    for i, c in want.items():
        r = walk(WAYS[i], FITTED - {c}); e = r[1][0] if r and r[1] else None
        if e is None or c not in gap(WAYS[i], e, FITTED - {c}, True)[0]: bad.append((WAYS[i][0], c))
    fails += ok('the four missing sensors of BEN-19 are named', bad)
    n = bad = 0
    for w in WAYS:                                 # every pair of readings taken off, before and after the inspection
        for off in itertools.combinations(sorted(FITTED - ALWAYS), 2):
            for insp in (False, True):
                fitted = FITTED - set(off); r = walk(w, fitted, insp)
                if r is None: continue
                n += 1
                for e in r[1]:
                    hidden = [l[0] for l in w[2].split() if l[1] == e and l[0] not in r[0]]
                    m, could = gap(w, e, fitted, insp)
                    if set(hidden) & set(could): bad += 1
                    if insp and not m: bad += 1
    fails += ok('with any two readings off, a gap names at least one of them and never the hidden cause', [bad] if bad else [], f'{n} walks')
    bad, n = [], 0                                  # what the box says before the inspection may not depend on a mechanism that nobody knows
    for part, rows in PART_ROWS.items():
        keys = [k for k in PUBLIC if k.startswith('engine-part-failed/') and k.split('/')[1] in rows]
        crossings = {c for k in keys for c in PUBLIC[k] if c.split('/')[0] not in ('decision', 'command', 'ground-work')}
        off = {c for x in crossings for c in readings((x, part))[0]} - ALWAYS
        said = set()
        for k in keys:
            cause = next(c for c in PUBLIC[k] if c in crossings)
            way = ('', dict(x=(PLAN, 'plan', 'x'), y=(cause, part, None), z=(k, part, None)), 'xy yz', 'z')
            if observed(way[1]['y'], FITTED - off, False): continue
            n += 1; said.add((say(way, 'z', FITTED - off, False), str(gap(way, 'z', FITTED - off, False))))
        if len(said) > 1: bad.append((part, said))
    fails += ok('before the inspection, a gap says the same for every mechanism that the part can have', bad, f'{n} mechanisms')
    part = [w[0] for w in WAYS if walk(w, inspected=False)[1]]
    if '--notes' in sys.argv: print('note  before the inspection a gap is open in:', '; '.join(part) or 'none')
    return fails


def main():
    if '--traces' in sys.argv: print(traces()); print(); print(missing()); return
    if '--write' in sys.argv:
        t = WHY.read_text()
        for mark, body in (('traces', traces()), ('missing', missing())):
            t, n = re.subn(rf'<!-- {mark}: .*?<!-- end -->', lambda m: f'<!-- {mark}: written by checks/check_traces.py -->\n\n{body}\n\n<!-- end -->', t, flags=re.S)
            assert n == 1, mark
        WHY.write_text(t); return
    sys.exit(1 if checks() else 0)


if __name__ == '__main__': main()
