#!/usr/bin/env python3
"""Checks the tables of docs/design/record against each other and against the documents they rest on,
and prints the traces of the fifteen ways to break the supplied engine (BEN 5.6).

    python3 check_traces.py            all checks, one line each
    python3 check_traces.py --traces   the traces and the table of missing sensors as they stand in REC 4.11
    python3 check_traces.py --write    writes both into 04-the-why-trace.md

It uses the standard library only and reads the tables from the Markdown files, so the text is the data."""
import itertools, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DOCS = HERE.parent.parent
LOG, WHY = (HERE / n for n in ('03-the-log.md', '04-the-why-trace.md'))
SIM10 = DOCS / 'simulation/10-failures-and-reliability.md'
SIM15 = DOCS / 'simulation/15-prediction-and-explanation.md'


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
for ev, during, wreck in table(WHY, 'Event', 'During the firing, any one of', 'After `inspect`'):
    for key in ticks(ev): SEEN[key] = (ticks(during), wreck == 'yes', any(w in during for w in ('seen', 'known when made', 'on record')))
PUBLIC = {ticks(a)[0]: ticks(b) for a, b in table(WHY, 'Event', 'Possible direct causes')}
SENTENCE = {}
for ev, text in table(WHY, 'Event', 'Sentence'):
    for key in ticks(ev): SENTENCE[(key, 'not known' in ev)] = text


def look(tab, key):
    """The row for an event key such as `engine-limit/pump-speed`, or for its type alone."""
    return tab.get(key, tab.get(key.split('/')[0]))


# --- the fifteen ways, as BEN 5.6 describes them -------------------------------------------------------------
# name, events {short: (key, part, sentence or None, seconds)}, links (child, parent), outcome. None as time: before the test.
def plan(what, now, default): return f'The plan said: {what} {now}. The default is {default}.'
def made(what, now, was, block=1): return f'The design says: {what} {now}. Block {block} says {was}.'


OX, AL = 'oxygen', 'alcohol'
WAYS = [
    ('Throttle 0.70', dict(a=('decision/plan', 'plan', plan('throttle', '0.70', '1.00')), b=('command/throttle', 'engine', 'The Procedure set the throttle to 0.70.'),
        c=('engine-limit/chug', 'chamber', None)), 'ab bc', 'c'),
    ('70 s with the supplied load', dict(a=('decision/plan', 'plan', plan('run for', '70 s', '30 s')), b=('ran-out/dry', OX, 'The oxygen tank ran dry 11 s before the planned end.'),
        c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'ab bc cd', 'd'),
    ('800 kg of alcohol, 45 s', dict(a=('decision/plan', 'plan', plan('alcohol loaded', '800 kg', '1,200 kg')), z=('decision/plan', 'plan', plan('run for', '45 s', '30 s')),
        b=('ran-out/dry', AL, 'The alcohol tank ran dry 6 s before the planned end.'), c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'ab zb bc cd', 'd'),
    ('Igniter 0.12 s late', dict(a=('decision/plan', 'plan', plan('igniter', '0.12 s', '−0.20 s')), b=('command/igniter_delay', 'engine', 'The Procedure set the igniter to 0.12 s.'),
        c=('engine-started/spiked', 'chamber', None), d=('engine-part-failed/F07', 'chamber', None), e=('leak-or-fire/exploded', 'engine', None)), 'ab bc cd de', 'e'),
    ('Oxygen tank at 1.05 bar, and the pump races', dict(a=('decision/plan', 'plan', plan('oxygen tank pressure', '1.05 bar', '2.4 bar')), b=('command/oxygen.gas_setting', OX, 'The Procedure set the oxygen tank pressure to 1.05 bar.'),
        c=('engine-limit/oxygen-suction', 'pumps', None), d=('engine-limit/pump-speed', 'pumps', None), e=('engine-part-failed/F03', 'pumps', None)), 'ab bc cd de', 'e'),
    ('Alcohol gas supply off at ignition', dict(a=('command/alcohol.gas_supply', AL, "The alcohol tank's gas supply was set to off by hand."), b=('tank-pressure/below', AL, None),
        c=('load-over-strength/outside-pressure', AL, None)), 'ab bc', 'c'),
    ('Oxygen feed valve shut after 10 s', dict(a=('command/oxygen.feed_valve', OX, "The oxygen tank's feed valve was set to shut by hand."), b=('ran-out/line-empty', OX, None),
        c=('engine-limit/pump-speed', 'pumps', None), d=('engine-part-failed/F03', 'pumps', None)), 'ab bc cd', 'd'),
    ('Oxygen vent open after 10 s', dict(a=('command/oxygen.vent', OX, "The oxygen tank's vent was set to open by hand."), b=('tank-pressure/below', OX, None),
        c=('engine-limit/oxygen-suction', 'pumps', None)), 'ab bc', 'c'),
    ('Alcohol drained with vent shut and gas off', dict(a=('command/alcohol_drain', AL, "The alcohol tank's drain was set to open by hand."), b=('tank-pressure/below', AL, None),
        c=('load-over-strength/outside-pressure', AL, None)), 'ab bc', 'c'),
    ('One engine fired until its bearing fails', dict(a=('engine-stopped/ordered', 'engine', 'Earlier use: 12 firings of 30 s each.'), z=('ground-work/built', 'pumps', "This unit's pumps were weaker than most."),
        c=('engine-limit/wear', 'pumps', None), d=('engine-part-failed/F01', 'pumps', None)), 'ac zc cd', 'd'),
    ('Holes of 2.5 mm', dict(a=('decision/design', 'chamber', made('injector holes', '2.5 mm', '5.0 mm')), b=('instability', 'chamber', None), c=('engine-part-failed/F05', 'chamber', None)), 'ab bc', 'c'),
    ('A wall of steel', dict(a=('decision/design', 'cooling', made('wall metal', 'steel', 'nickel')), b=('engine-limit/throat-wall', 'cooling', None), c=('engine-part-failed/F06', 'cooling', None)), 'ab bc', 'c'),
    ('A wall of 1.2 mm', dict(a=('decision/design', 'cooling', made('wall at the throat', '1.2 mm', '2.5 mm')), b=('load-over-strength/wall-strength', 'cooling', None), c=('engine-part-failed/F06', 'cooling', None)), 'ab bc', 'c'),
    ('A bell with area ratio 12', dict(a=('decision/design', 'nozzle', made('area ratio', '12', '4')), b=('engine-limit/separation', 'nozzle', None), c=('engine-part-failed/F09', 'nozzle', None)), 'ab bc', 'c'),
    ('An alcohol tank with a skin of 1.6 mm, a relief valve at 17 bar, set to 16.5 bar', dict(a=('decision/design', AL, made('relief valve opens at', '17 bar', '2.7 bar', 2)), z=('command/alcohol.gas_setting', AL, 'The Procedure set the alcohol tank pressure to 16.5 bar.'),
        b=('tank-pressure/above', AL, None), c=('load-over-strength/skin', AL, None), d=('leak-or-fire/exploded', AL, None)), 'zb ac bc cd', 'd'),
]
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


def walk(way, fitted=FITTED, inspected=True, start=None):
    """PRE-M11, with evidence as in 4.4. Returns the shown events, the gaps and the origins."""
    _, evs, links, out = way
    parents = {c: [l[0] for l in links.split() if l[1] == c] for c in evs}
    start = start or out
    if not observed(evs[start], fitted, inspected): return None
    shown, todo, gaps, origins = [start], [start], [], []
    while todo:
        e = todo.pop(0)
        if not parents[e]: origins.append(e)
        for p in parents[e]:
            if observed(evs[p], fitted, inspected):
                if p not in shown: shown.append(p); todo.append(p)
            elif e not in gaps: gaps.append(e)
    return shown, gaps, origins


def reach(key):
    """Every event key that the public table reaches from this one, in one step or several."""
    seen, todo = set(), [key]
    while todo:
        k = todo.pop()
        for c in look(PUBLIC, k) or []:
            if c not in seen: seen.add(c); todo.append(c)
    return seen


def fits(key, pattern): return key == pattern or key.split('/')[0] == pattern


def gap(way, e, fitted, inspected):
    """The two lists of 4.5 for a gap below event e."""
    evs = way[1]
    missing = []
    for cause in look(PUBLIC, evs[e][0]) or []:
        if look(SEEN, cause) is None: raise SystemExit(f'4.4 has no row for {cause}, a cause in 4.5')
        part = evs[e][1]
        for c in readings((cause, part))[0]:
            if c not in fitted and c not in missing and not c.endswith('shell_strain'): missing.append(c)
    could = [k for k, ev in evs.items() if k != e and any(fits(ev[0], c) for c in reach(evs[e][0])) and observed(ev, fitted, inspected)]
    return missing, could


def say(way, e, fitted, inspected):
    key, part, text = way[1][e]
    if text: return text
    if key.startswith('engine-part-failed'):
        parents = [l[0] for l in way[2].split() if l[1] == e]
        known = inspected or any(observed(way[1][p], fitted, inspected) for p in parents)
        if not known: return SENTENCE[('engine-part-failed', True)].format(part=part)
        return FAULTS[key.split('/')[1]]['sentence'].replace('{part}', part)
    s = look({k[0]: v for k, v in SENTENCE.items() if not k[1]}, key)
    if s is None: raise SystemExit(f'4.6 has no sentence for {key}')
    return s.replace('{tank}', f'{part} tank').replace('{part}', f'{part} tank' if part in (OX, AL) else part)


def who(way, e, fitted, inspected):
    ev = way[1][e]
    chans, wreck, always = readings(ev)
    if ev[0] == 'ground-work/built': return 'found at the inspection'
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
    empty = []
    for way in WAYS:
        rows = []
        for c in sorted(FITTED - ALWAYS):
            fitted = FITTED - {c}
            r = walk(way, fitted)
            if r is None or not r[1]: continue
            e = r[1][0]
            m, could = gap(way, e, fitted, True)
            assert c in m, (way[0], c, m)
            rows.append((c, e, m, could, fitted))
        if not rows: empty.append(way[0]); continue
        for c, e, m, could, fitted in rows:
            out.append(f"| {way[0]} | `{c}` | {say(way, e, fitted, True)} | {', '.join(SHOWN_AS[x.split('.')[-1]] for x in m)} | {' '.join(say(way, x, fitted, True) for x in could) or 'none'} |")
    return '\n'.join(out) + '\n\nNo single reading opens a gap in: ' + '; '.join(w[0].lower() + w[1:] if not w.startswith(('A ', 'One', 'An ')) else w[0].lower() + w[1:] for w in empty) + '.'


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
    fails += ok('types are 1 to 45, as in PRE-M10', [n for n in range(1, 46) if n not in TYPES] + [r[0] for r in sim if int(r[0]) not in TYPES], f'{len(TYPES)} types')
    ids = [t['id'] for t in TYPES.values()]
    fails += ok('no event id twice', [i for i in ids if ids.count(i) > 1])
    fails += ok('words of each type count up from 1', [t['id'] for t in TYPES.values() if t['words'] and sorted(t['words'].values()) != list(range(1, len(t['words']) + 1))])
    f10 = [r[0] for r in table(SIM10, 'ID', 'Fault')]
    fails += ok('every row of the failure table has a name', sorted(set(f10) ^ set(FAULTS)), f'{len(FAULTS)} failures')
    fid = [f['id'] for f in FAULTS.values()]
    fails += ok('no failure id twice, all lower case with hyphens', [i for i in fid if fid.count(i) > 1 or not re.fullmatch(r'[a-z0-9]+(-[a-z0-9]+)*', i)])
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
    part = [w[0] for w in WAYS if walk(w, inspected=False)[1]]
    print('note  before the inspection a gap is open in:', '; '.join(part) or 'none')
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
