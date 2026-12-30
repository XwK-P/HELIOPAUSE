#!/usr/bin/env python3
"""Plays the agency of Era I by the rules of documents 5 to 8 of this folder, and prints its dates beside those of CAM 1.6 and 2.4.

    python3 docs/design/sites/checks/check_agency.py            exit code 0 if every check holds. Python 3.11, nothing to install, a few seconds.
    python3 docs/design/sites/checks/check_agency.py --table    the orders of work, and each row of 6.5 and 9.1 with its promises and the days of its rungs, as JSON: the source of SIT-23

A job is hours of a crew and a shortest time. The crews share the people of the agency by the numbers in the site files, and people come with promises kept.
It is coarser than check_schedule.py: a flight has one job before it and one behind it, and nobody waits for weather. It also looks into the documents:
the rows of their tables that come from here have to stand there as they are printed. If a rule of the text and the script disagree, the text is right.
"""
import datetime
import json
import math
import pathlib
import sys

import check_schedule as schedule

bad = schedule.bad; check = schedule.check
START = datetime.date(1951, 1, 1)


def when(day): return (START + datetime.timedelta(days=int(day))).strftime('%b %Y')
def on(day): return (START + datetime.timedelta(days=int(day))).strftime('%-d %B %Y')
def day_of(y, m=1, d=1): return (datetime.date(y, m, d) - START).days
def whole(x): return math.floor(x + .5)
def month(day): return (START + datetime.timedelta(days=int(day))).strftime('%B %Y')


DOC = {p.name[:2]: p.read_text(encoding='utf-8').splitlines() for p in pathlib.Path(__file__).resolve().parent.parent.glob('0[5-9]-*.md')}
missing = []; said = 0


def says(doc, *words):
    """One line of that document has all of these words."""
    global said; said += 1; words = [str(w) for w in words]
    if not any(all(w in line for w in words) for line in DOC.get(doc, ())): missing.append(f"{doc}: {' | '.join(words)}")


def row(doc, *cells): says(doc, '| ' + ' | '.join(str(c) for c in cells) + ' |')


# ---------------------------------------------------------------- 5.1: people. The shares are the `people` of the site files
SHARE = {'stand': 20, 'assembly': 40, 'fitters': 40, 'pad': 40, 'designers': 20, 'builders': 40}
FIRST = sum(SHARE.values())
PACE = {'lean': .9, 'standard': 1., 'generous': 2.5}                                      # 9.1

# 6.3: what a promise is worth, in shares of the first day's number: so much more if it is kept, and so much less if it is missed. never: nobody has reached it yet
WORTH = {'never': .10, 'new': .03, 'known': .01}
FLOOR, ROOM = .70, .10                                                                     # 6.4: never under this, and for each fact of the Record this much more room above 1

FIRSTS = {'above-100-km', 'second-stage', 'orbit', 'left-by-itself', 'back-from-orbit', 'passed', 'person-above-100-km', 'first-crewed-orbit', 'echo', 'long-shot'}      # 6.2: what can be promised as a first

# 7.2: Studies: hours of the designers, shortest days
STUDY = {'separation': (3200, 20), 'reaction control': (30000, 90), 'communications': (30000, 90), 'solid motor': (30000, 90), 'power': (24000, 90),
         'probe bus': (24000, 90), 'capsule': (80000, 270), 'crew cabin': (40000, 180), 'generators': (100000, 300)}


# 8.3: what founding costs: hours of the builders by the values of the new Site, and the shortest days. A change costs the difference, at least 90 days
def stand(kn): return 60000 + 10 * kn, 180
def pad(tonnes): return 125000 + 80 * tonnes, 300
def bay(metres): return 50000 + 500 * metres, 180
def dish(metres): return 100 * metres ** 2, 15 * metres                                    # built anew for a station that has a receiver and a loop already, which go over to it (8.1)
def station(metres): return dish(metres)[0] + 16000, dish(metres)[1]                       # with a receiver of 1,000 K and a loop of 6 Hz
def receiver(kelvin): return 8000 * (math.sqrt(1000 / kelvin) - 1), 90
def loop(hertz): return 8000 * (math.sqrt(6 / hertz) - 1), 90
def transmitter(kw): return 20000 + 1000 * kw, 90


# 8.4: the Sites of the reference agency, each with the crew that comes with it
SITE = {'large stand': (*stand(700), {}), 'ship': (8000, 60, {'ship': 20}), 'station 1': (*station(9), {'station 1': 10}), 'station 2': (*station(9), {'station 2': 10}), 'orbital pad': (*pad(45), {'pad 2': 40}),
        'stand of 4 MN': (*stand(4000), {'stand 2': 20}), 'capsule pad': (*pad(300), {'pad 3': 40}), 'second bay': (*bay(45), {'assembly 2': 40}), 'deep-space station': (*station(26), {'deep space': 20}),
        'crew access': (20000, 90, {}), 'training building': (20000, 120, {'trainers': 6}), 'transmitter': (*transmitter(10), {}), 'big antenna': (*dish(64), {}), 'cold receiver': (*receiver(20), {}), 'narrow loop': (*loop(.2), {})}

# hours to build one, from the tables of BEN: the first three printed by its scripts, the others by the same formulas on the masses of BEN 7.11
BUILD = {'engine': 5061, 'sounding': 9890, 'two-stage': 17900, 'large engine': 8885, 'upper engine': 4400, 'guided': 19500, 'upper stage': 8000, 'small launcher': 32300, 'satellite': 6300, 'main engine': 12400, 'second engine': 10000,
         'launcher stage': 18000, 'nose': 1500, 'main stage': 87000, 'upper part': 21000, 'capsule launcher': 108000, 'capsule': 8000, 'crew capsule': 12000, 'probe': 6300, 'upper stages': 20000}
NEW = .8                        # BEN 1.9: what is changed costs so much more in the first unit
UNIT = 15000                    # nothing that is built in one piece takes longer, so a vehicle is spread over the bays
# hours on a pad and shortest days, before and behind a flight (3.3 for the first; the capsule pad takes twice the hours, SIM 11: 55 to 77 days for the larger rockets)
PAD = {'pad': (5600, 7, 3200, 5.5), 'pad 2': (5900, 7, 3300, 5.5), 'pad 3': (18000, 14, 9000, 10)}


class Play:
    def __init__(self, pace='standard', promises=None):
        self.day = 0.; self.first = FIRST * PACE[pace]; self.people = self.first
        self.share = dict(SHARE); self.jobs = []; self.done = {}; self.facts = {}; self.promises = promises; self.track = [(0., self.people)]; self.judged = []; self.name = None

    def job(self, name, crew, hours, shortest=0., after=(), fact=None, frm=0, brings=None, promise=None, close=()):
        """crew None: time that passes and nobody's work, such as a flight."""
        self.jobs.append(dict(name=name, crew=crew, hours=hours, shortest=shortest, after=tuple(after), fact=fact, frm=frm, brings=brings or {}, left=1., on=False, promise=promise, close=close)); return name

    def rate(self, crew): return 8. * self.people * self.share[crew] / sum(self.share.values())

    def takes(self, j): return max(j['shortest'], j['hours'] / self.rate(j['crew']) if j['crew'] else 0., 1e-6)

    def room(self): return self.first * (1 + ROOM * len(self.facts))

    def change(self, kept, grade):
        """6.3 and 6.4. Whole people, and at least one."""
        n = max(1, math.floor(WORTH[grade] * self.first + .5)); self.judged.append(dict(job=self.name, grade=grade, kept=kept))
        self.people = max(self.people, min(self.room(), self.people + n)) if kept else min(self.people, max(FLOOR * self.first, self.people - n)); self.track.append((self.day, self.people))

    def play(self, until=60 * 365.):
        waiting = list(self.jobs); busy = {}
        while (waiting or busy) and self.day < until:
            for j in list(waiting):                                                 # 1.9 in short: in the order of the plan, and what can't begin yet is passed
                ready = all(a in self.done for a in j['after']) and self.day >= j['frm'] and (j['crew'] is None or j['crew'] in self.share)
                key = j['crew'] or id(j)
                if key == 'assembly': key = next((k for k in ('assembly', 'assembly 2') if k in self.share and k not in busy), key)
                if ready and key not in busy: busy[key] = j; waiting.remove(j); j['began'] = self.day
            ends = [j['left'] * self.takes(j) for j in busy.values()] + [j['frm'] - self.day for j in waiting if j['frm'] > self.day]
            if not ends: raise RuntimeError('stuck: ' + ', '.join(j['name'] for j in waiting))
            dt = min(ends)
            for j in busy.values(): j['left'] -= dt / self.takes(j)
            self.day += dt
            for k, j in list(busy.items()):
                if j['left'] <= 1e-9:
                    del busy[k]; self.done[j['name']] = self.day; self.share.update(j['brings'])
                    for c in j['close']: self.share.pop(c, None)
                    new = j['fact'] and j['fact'] not in self.facts
                    if new: self.facts[j['fact']] = self.day
                    if j['promise'] and self.promises: self.name = j['name']; self.promises(self, 'never' if new and j['fact'] in FIRSTS else j['promise'])
        return self


# ---------------------------------------------------------------- 8.5: the order of work of the reference agency. Flights and firings are those of CAM's flight_budget.toml, and two engines after each lost flight
def reference(p, again=1.):
    """again: how many times as many development firings and lost flights as the reference has."""
    J = p.job; seen = {'engine', 'sounding', 'capsule launcher', 'guided'}

    def build(name, what, after=()):
        hours = BUILD[what] * (1 + NEW * (what not in seen)); seen.add(what)              # BEN 1.9: the first unit of a new design
        k = math.ceil(hours / UNIT)
        for i in range(k): J(f'{name}, {i + 1} of {k}', 'assembly', hours / k, 0, after)
        return J(name, None, 0, 0, [f'{name}, {i + 1} of {k}' for i in range(k)])

    def firings(name, stand, engine, count, units, after, hours=900, days=5):
        """Development of an engine: units built one after another, each fired some times."""
        last = after; count = round(count * again); units = max(1, round(units * again))
        for u in range(units):
            b = build(f'{name} unit {u + 1}', engine, last if u == 0 else [f'{name} fired {u}']); J(f'{name} fired {u + 1}', stand, hours * count / units, days * count / units, [b], promise='new' if u == units - 1 else None)
        return f'{name} fired {units}'

    def flight(name, what, pad, after, fact=None, extra=(), promise='new', payload=None, more=(), air=1., crew=()):
        b = [build(f'{name} built', what, after)] if what else list(after)
        if payload: b.append(build(f'{name} payload', payload, after))
        up, up_least, down, down_least = PAD[pad]; J(f'{name} on its pad', pad, up, up_least, b + list(extra)); f = J(name, None, 0, air, [f'{name} on its pad', *crew], fact=fact, promise=promise)
        for i, x in enumerate(more): J(f'{name}: {x}', None, 0, .001 * (i + 1), [name], fact=x)
        J(f'{name} cleared', pad, down, down_least, [name]); return f

    def study(name, after): return J(f'Study {name}', 'designers', *STUDY[name], after)

    def site(name, after=(), close=()): h, s, crew = SITE[name]; return J(f'Site {name}', 'builders', h, s, after, brings=crew, close=close, promise='known')

    def mend(name, engine, stand, after):                                             # a loss: an engine with two changed parts, fired four times
        n = round(2 * again); x = after
        for i in range(n): x = J(f'{name}: mended {i + 1}', stand, 2200, 12, [build(f'{name}: engine {i + 1}', engine, x if isinstance(x, list) else [x])])
        return x

    # 1951: the supplied units, three stand firings, the first flights
    J('first firing', 'stand', 730, 5, fact='engine-fired'); J('explained failure', 'stand', 1100, 7, ['first firing'], fact='failure-explained'); J('first hand-over', 'stand', 850, 6, ['explained failure'], fact='handed-over')
    J('Sounding 1 built', 'assembly', BUILD['sounding'] - BUILD['engine'], 5, ['explained failure']); s1 = flight('Sounding 1', None, 'pad', ['Sounding 1 built', 'first hand-over'], 'above-100-km', more=['burnout-measured'])
    study('separation', [s1]); flight('Sounding 2', 'sounding', 'pad', [s1], promise='known'); flight('Sounding 3', 'sounding', 'pad', ['Sounding 2'], promise='known'); s4 = flight('Sounding 4', 'sounding', 'pad', ['Sounding 3'], promise='known'); site('large stand', [s1])
    # 1952: two stages
    e2 = firings('Upper engine', 'stand', 'upper engine', 5, 3, ['Study separation']); us = J('Upper stage fired', 'stand', 3000, 15, [build('Upper stage', 'upper stage', [e2])]); s2 = flight('Two-stage 1', 'two-stage', 'pad', [us, s4], 'second-stage', more=['turned-without-air']); study('reaction control', [s2]); site('ship', [s2])
    # 1953: over the horizon
    e1 = firings('Large engine', 'stand', 'large engine', 8, 5, [s2, 'Site large stand'], 1100, 6)
    st = J('Booster stage fired', 'stand', 3000, 15, [build('Booster stage', 'launcher stage', [e1])]); g1 = flight('Guided 1', 'nose', 'pad', [st, 'Study reaction control'], 'signal-ended'); study('communications', [g1]); site('station 1', [g1]); g2 = flight('Guided 2', 'guided', 'pad', [g1, 'Site ship'], 'entry-traced'); study('capsule', [g2])
    # 1956: orbit
    site('orbital pad', [g2]); site('second bay', ['Site orbital pad']); site('station 2', ['Site second bay']); site('stand of 4 MN', ['Site station 2'])
    o1 = flight('Launcher 1', 'small launcher', 'pad 2', [g2, 'Study communications', 'Site orbital pad', 'Site second bay', 'Site station 1'], promise=None)
    o2 = flight('Launcher 2', 'small launcher', 'pad 2', [mend('Launcher 1', 'large engine', 'stand', [o1])], promise=None); o3 = flight('Launcher 3', 'small launcher', 'pad 2', [mend('Launcher 2', 'upper engine', 'stand', [o2])], 'orbit', more=['battery-empty']); study('probe bus', [o3]); study('power', [o3])
    b1 = flight('Belts', 'small launcher', 'pad 2', [o3], 'belts-found', payload='satellite')
    w1 = flight('Weather 1', 'small launcher', 'pad 2', [b1, 'Study power', 'Study probe bus'], 'left-by-itself', payload='satellite', more=['cell-measured'])
    # 1958: up and back
    site('capsule pad', [o1], close=('pad',)); site('training building', ['Site capsule pad']); me = firings('Main engine', 'stand', 'main engine', 7, 4, ['Study capsule'], 1500, 8); se = firings('Second engine', 'stand', 'second engine', 3, 2, [me], 1200, 7)
    ms = J('Main stage fired', 'stand 2', 9000, 25, [build('Main stage', 'main stage', [se]), 'Site stand of 4 MN']); r1 = flight('Return 1', 'upper part', 'pad 3', [ms, 'Site capsule pad'], payload='capsule', promise=None); r2 = flight('Return 2', 'capsule launcher', 'pad 3', [mend('Return 1', 'main engine', 'stand 2', [r1])], 'back-from-orbit', payload='capsule')
    study('crew cabin', [r2]); study('generators', [w1, 'Study crew cabin']); site('deep-space station', [r1]); flight('Weather 2', 'small launcher', 'pad 2', [w1], payload='satellite', promise='known')
    # 1959 to 1960: past the Moon, and a crew
    m1 = flight('Moon 1', 'capsule launcher', 'pad 3', [r2, 'Site deep-space station'], 'passed', payload='probe'); site('crew access', [r2])
    J('Pilots', 'trainers', 48 * 180, 180, ['Site training building', 'Study capsule']); J('Training for the hop', 'trainers', 48 * 30, 30, ['Pilots', 'Study crew cabin']); J('Training for the orbit', 'trainers', 48 * 60, 60, ['Pilots', 'Study crew cabin'])      # 8.8
    c1 = flight('Capsule empty', 'capsule launcher', 'pad 3', [r2, 'Study crew cabin'], payload='crew capsule'); hop = flight('Hop', 'guided', 'pad 3', ['Study crew cabin', 'Site crew access'], 'person-above-100-km', payload='crew capsule', crew=['Training for the hop'])
    cap = flight('CAPSTONE', 'capsule launcher', 'pad 3', [c1, 'Site crew access'], 'first-crewed-orbit', payload='crew capsule', crew=['Training for the orbit'])
    # 1961 to 1964
    J('Echo', 'deep space', 400, 10, ['Site transmitter'], fact='echo', promise='new'); flight('Observatory', 'small launcher', 'pad 2', [cap], payload='satellite'); flight('Weather 3', 'small launcher', 'pad 2', ['Observatory'], payload='satellite', promise='known')
    ls = [build('Long Shot probe', 'probe', [cap, 'Study generators']), build('Long Shot stages', 'upper stages', [cap]), build('Long Shot launcher', 'capsule launcher', [cap])]
    J('Long Shot is ready', 'pad 3', *PAD['pad 3'][:2], ls)
    site('transmitter', [cap]); site('big antenna', ['Site transmitter']); site('cold receiver', ['Site big antenna']); site('narrow loop', ['Site cold receiver']); return p


def always(p, grade): p.change(True, grade)
def never(p, grade): p.change(False, grade)


def each(n):
    """Misses every n-th promise and keeps the others."""
    count = [0]

    def f(p, grade): count[0] += 1; p.change(count[0] % n != 0, grade)
    return f


def later(day):
    """Misses every promise until that day and keeps all from then on."""
    return lambda p, grade: p.change(p.day >= day, grade)


REFERENCE = (('first firing', 'First static fire', day_of(1951), day_of(1951, 2)), ('Sounding 1', 'First flight above 100 km', day_of(1951), day_of(1952)), ('Two-stage 1', 'First staged flight', day_of(1952), day_of(1953)), ('Guided 1', 'First guided flight', day_of(1953), day_of(1954)),
             ('Launcher 3', 'First orbit', day_of(1956), day_of(1957)), ('Belts', 'The belts', day_of(1956), day_of(1957)), ('Weather 1', 'First delegated launch to orbit', day_of(1957), day_of(1958)), ('Return 2', 'First return from orbit', day_of(1958), day_of(1959)), ('Moon 1', 'First flight past the Moon', day_of(1959), day_of(1960)),
             ('Capsule empty', 'The crew capsule flies empty', day_of(1959), day_of(1960)), ('Hop', 'First person above the air', day_of(1960), day_of(1961)), ('CAPSTONE', 'Capstone: crewed orbit and return', day_of(1960), day_of(1961)), ('Echo', 'First planetary echo', day_of(1961), day_of(1962)))
WINDOW = day_of(1964, 7); LAST = day_of(1969, 12)                                           # SIM escape-probe, 6: the reference window, and the last that points to the nose until 1976
NEAR = 90                                                                                  # days that a rung of CAM 2.4 may lie beside its year


def go(again=1., **kw): return reference(Play(**kw), again).play()


# 6.5 and 9.1: the same work with other promises and paces
RUNS = (('all kept', '06', 'keeps all', lambda: dict(promises=always)), ('every fourth missed', '06', 'misses every fourth', lambda: dict(promises=each(4))), ('every second missed', '06', 'misses every second', lambda: dict(promises=each(2))), ('nothing published', '06', 'publishes nothing', lambda: {}),
        ('missed until 1960, then kept', '06', 'misses all until 1960, then keeps all', lambda: dict(promises=later(day_of(1960)))), ('every promise missed', '06', 'misses all', lambda: dict(promises=never)),
        ('generous, all kept', '09', 'Generous | keeps all', lambda: dict(pace='generous', promises=always)), ('generous, half more work, every fourth missed', '09', 'Generous | is new to this: half more work, misses every fourth', lambda: dict(pace='generous', promises=each(4), again=1.5)),
        ('generous, nothing published', '09', 'Generous | publishes nothing', lambda: dict(pace='generous')), ('lean, all kept', '09', 'Lean | keeps all', lambda: dict(pace='lean', promises=always)), ('lean, every fourth missed', '09', 'Lean | misses every fourth', lambda: dict(pace='lean', promises=each(4))), ('lean, nothing published', '09', 'Lean | publishes nothing', lambda: dict(pace='lean')))


def table():
    """What SIT-23 holds the core to. Days are counted from 1 January 1951, 00:00. A promise that isn't named was never made."""
    order = lambda again: [{k: j[k] for k in ('name', 'crew', 'hours', 'shortest', 'after', 'fact', 'brings', 'close')} for j in reference(Play(), again).jobs]; runs = []
    for name, _, words, kw in RUNS:
        kw = kw(); p = go(**kw); rungs = {w: round(p.done[n], 3) for n, w, _, _ in REFERENCE}; rungs['The Long Shot can leave'] = round(p.done['Long Shot is ready'], 3); rungs['The big antenna with receiver and loop'] = round(p.done['Site narrow loop'], 3)
        runs.append(dict(name=name, pace=kw.get('pace', 'standard'), order='half more work' if 'again' in kw else 'the reference', first_day=p.first, promises=p.judged, rungs=rungs, end=whole(p.people)))
    return dict(orders={'the reference': order(1.), 'half more work': order(1.5)}, runs=runs)


# ---------------------------------------------------------------- 5.7: the first weeks, by the rules of check_schedule.py
SOUNDING = dict(schedule.SOUNDING, mount=382.41, load=34.55)                               # BEN 7.2 without rounding
UTC = 322                                                                                  # minutes from the mean Sun at 80.56 degrees west to UTC


def opening(second=False):
    """The player of CAM 2.5, who takes every offer and publishes nothing. Minute 0 is midnight before 31 December 1950, by the Sun at the Site.
    second: what the first suggestion looks at (6.6). Rocket 2 is ordered as soon as the Manifest appears."""
    S = schedule; count, S.COUNT = S.COUNT, 10; evening = 19 * S.HOUR; a = S.Agency(now=evening + S.FIRE, happens=lambda t: 'broken' if t.name == 'Firing 2' else None)      # 1.7: 5 minutes for the gyros and 3 for 1,723 kg of oxygen, rounded up
    one = a.add(S.firing('Firing 1', 'Engine 7')); one.state = 'ended'; one.done = 1; one.at = {'fires': evening, 'last start': evening, 'ends': a.now}; one.tests = [one.at]      # BEN 5.9: it stood ready
    stay = {'entry': one, 'at': one.at, 'todo': [], 'unit': 'Engine 7', 'leaves': 'done'}; a.on['stand'] = stay; a.book(stay, *a.behind(one))
    two = a.add(S.firing('Firing 2', 'Engine 7')); a.run(until=a.now)
    while not two.tests: a.run(until=a.next_time())
    parts = S.BUILD['base.sounding-rocket'] - BUILD['engine']; a.add(S.build('Rocket 1', parts))                          # all but its engine, which is there
    for n in (8, 9, 10): a.units[f'Engine {n}'] = 0; a.blocks[f'Engine {n}'] = 'engine'
    a.add(S.Entry('Each new engine', 'firing', 'stand', dict(S.FINCH, mount=120), block='engine', program=True))
    r1 = a.add(S.flight('Rocket 1 flies', 'Rocket 1', parts=SOUNDING)); a.run(until=a.now); more = lambda: (a.add(S.build('Rocket 2', parts)), a.add(S.flight('Rocket 2 flies', 'Rocket 2', parts=SOUNDING, program=True)))
    if second:
        while 'free' not in two.tests[0]: a.run(until=a.next_time())
        more(); a.run(); S.COUNT = count; return a
    while not r1.tests: a.run(until=a.next_time())
    study = a.now + S.minutes(STUDY['separation'][0] / (8 * SHARE['designers'])); more(); a.run(); S.COUNT = count; return a, study


def weeks():
    print('The first weeks, 5.7, in UTC'); S = schedule; a, study = opening(); start = datetime.datetime(1950, 12, 31); real = lambda m: start + datetime.timedelta(minutes=m + UTC)
    show = lambda m: real(m).strftime('%-d %B, %H:%M')
    for t in a.entries:
        for x in t.tests or [t.at]: print('    ' + t.name.ljust(17), '  '.join(f'{k} {show(v)}' for k, v in x.items() if k in ('begins', 'ready', 'fires', 'ends', 'free')))
    print('    The Study ends   ', show(study)); at = lambda n, k='fires', i=0: (a.named(n).tests or [a.named(n).at])[i][k]
    check('the engine of each rocket has been fired before its other parts are finished', a.named('Each new engine').tests[0]['free'] < at('build Rocket 1', 'ends') and a.named('Each new engine').tests[1]['free'] < at('build Rocket 2', 'ends'))
    check('the first flight comes in the sixth week, and the first Study ends 20 days behind it', 35 <= (at('Rocket 1 flies') - at('Firing 1')) / S.DAY < 42 and study < at('Rocket 2 flies'), f"{(at('Rocket 1 flies') - at('Firing 1')) / S.DAY:.1f} days after the campaign began")
    for m, w in ((at('Firing 1'), 'Firing 1'), (at('Firing 1', 'free'), 'stand is free'), (at('Firing 2'), 'Firing 2'), (at('Firing 2', 'ends'), 'Rocket 1 is ordered'), (at('Firing 2', 'free'), 'stand is repaired'), (at('Each new engine'), 'number 8'), (at('Each new engine', i=1), 'number 9'), (at('Each new engine', i=2), 'number 10'),
                 (at('build Rocket 1', 'ends'), 'Rocket 1 is built'), (at('Rocket 1 flies', 'ready'), 'stands ready'), (at('Rocket 1 flies'), 'It leaves'), (at('Rocket 1 flies', 'ends'), 'It is down'), (at('Rocket 1 flies', 'free'), 'pad is free'), (at('build Rocket 2', 'ends'), 'Rocket 2 is built'), (study, 'has ended'), (at('Rocket 2 flies'), 'Rocket 2 leaves')): says('05', show(m), w)
    now = at('Firing 2', 'free'); b = opening(second=True); then = b.named('Rocket 2 flies').tests[0]['ends']; last = real(then + (then - now) / 2); end = (last.replace(day=28) + datetime.timedelta(days=4)).replace(day=1) - datetime.timedelta(days=1)
    print(f"    The first suggestion, 6.6: made on {show(now)}. A second rocket ordered then would be down on {show(then)}, and half the time more is {show_day(last)}. So: by {show_day(end)}"); check('the first promise that is suggested can be kept by whoever takes every offer', at('Rocket 2 flies', 'ends') < (end - start).total_seconds() / 60)
    says('06', f'"Two flights of the sounding rocket by {show_day(end)}"'); says('05', f'"Two flights of the sounding rocket by {show_day(end)}"'); says('06', show(then).split(',')[0], 'half the time')


def show_day(t): return t.strftime('%-d %B %Y')


def costs():
    print('What founding costs, 8.3, and how long 40 of 200 people take for it')
    for name, (h, least) in (('Stand for 700 kN', stand(700)), ('Stand for 4,000 kN', stand(4000)), ('Pad for 45 t', pad(45)), ('Pad for 300 t', pad(300)), ('Bay of 45 m', bay(45)), ('Station with a dish of 9 m', station(9)), ('Station with a dish of 26 m', station(26)), ('Station with a dish of 64 m', station(64)), ('its receiver from 1,000 K to 20 K', receiver(20)), ('its loop from 6 Hz to 0.2 Hz', loop(.2)), ('a transmitter of 10 kW', transmitter(10))):
        print(f'    {name:34s} {h:8,.0f} h, at least {least:4.0f} days, {max(least, h / 320):8.1f} days'); says('08', name + ' | ' + f'{h:,.0f} | {whole(max(least, h / 320)):,}')
    print('What a promise is worth, 6.3')
    for n, f in PACE.items():
        w = [max(1, whole(x * FIRST * f)) for x in WORTH.values()]; print(f'    {n:9s} {FIRST * f:5.0f} people on the first day, least {FIRST * f * FLOOR:.0f}, worth {w}'); says('09', n.capitalize(), f'| {FIRST * f:.0f} | {FIRST * f * FLOOR:.0f} | {w[0]}, {w[1]}, {w[2]} |')
    for name, (h, least) in STUDY.items(): says('07', f'| {h:,} | {least} days | {whole(max(least, h / 160))} days |')


def rates():
    print('What people and pads do to the flight rate, 8.2: days between two liftoffs of base.first-hop, and flights in a year'); jobs = ['make_safe', 'read_data', 'restore', 'mount', 'check_out', 'load']; out = {}
    for people in (140, 200, 300, 400, 600):
        for pads in (1, 2, 3):
            crew = 8 * people * SHARE['pad'] / (FIRST + SHARE['pad'] * (pads - 1)); out[people, pads] = schedule.bill(schedule.HOP, schedule.PAD, crew, jobs)[2]
        print(f'    {people} people: ' + ', '.join(f'{pads} pads {out[people, pads]:.1f} days, {365 * pads / out[people, pads]:.0f} a year' for pads in (1, 2, 3))); row('08', people, *(f'{out[people, pads]:.1f}' for pads in (1, 2, 3)))
    built = {}
    for people in (200, 300, 400):
        for b in (1, 2, 3): built[people, b] = b * 8 * people * SHARE['assembly'] / (FIRST + SHARE['assembly'] * (b - 1)) * 365 / schedule.BUILD['base.first-hop']
        print(f'    {people} people build in a year ' + ', '.join(f'{built[people, b]:.1f} with {b} bays' for b in (1, 2, 3)) + ' of base.first-hop')
    year = lambda people, pads: f'{365 * pads / out[people, pads]:.0f}'; says('08', 'Add a pad', f'{year(200, 2)} flights a year in place of {year(200, 1)}. A third pad: {year(200, 3)}'); says('08', 'Add a bay', f'{built[200, 2]:.1f} built in a year in place of {built[200, 1]:.1f}. A third: {built[200, 3]:.1f}'); says('08', 'More people', f'300 people: {year(300, 1)} flights from one pad, {built[300, 1]:.1f} built in one bay')
    check('a second pad brings two thirds more flights on the first day, and no second half pad', 1.5 < 2 * out[200, 1] / out[200, 2] < 1.8, f'{2 * out[200, 1] / out[200, 2]:.2f} times as many')


def fifty(people=400, pads=3, gap=7, up=20):
    """SIT-25, by 1.4, 1.9, 1.10 and 5.4: one entry for any pad, 50 flights of `up` days each, all days inside. The next one goes into line when the first job of the one before it begins, and its gap counts from the planned start of that one."""
    S = schedule; crew = 8 * people * SHARE['pad'] / (FIRST + SHARE['pad'] * (pads - 1)); long = lambda *jobs: sum(S.minutes(S.days(j, S.HOP.get(j, 0), crew, S.PAD)) for j in jobs)
    before, behind = long('mount', 'check_out', 'load'), long('make_safe', 'read_data', 'restore'); free = [0] * pads; line = 0; last = None; left = []; ready_at = []
    for _ in range(50):
        early = 0 if last is None else last + gap * S.DAY - S.EARLY - before; begins, k = min((max(f, line, early), i) for i, f in enumerate(free)); ready = begins + before
        t = math.ceil((ready + S.COUNT) / 60) * 60; t = max(t, t // S.DAY * S.DAY + S.FROM); t = t if t % S.DAY <= S.TO else (t // S.DAY + 1) * S.DAY + S.FROM; t = max(t, 0 if last is None else last + gap * S.DAY)      # 1.7: the first full hour of the day's hours
        free[k] = t + behind; line = begins; last = t; left.append(t); ready_at.append(ready)
    gaps = {b - a for a, b in zip(left, left[1:])}; most = max(sum(b - before <= t < l for b, l in zip(ready_at, left)) for t in (b - before for b in ready_at))
    print(f'Fifty flights for one decision, SIT-25: {before / S.DAY:.2f} days until one is ready, {behind / S.DAY:.2f} behind it, {most} at most are got ready at once, and each stands ready {min(l - r for l, r in zip(left[1:], ready_at[1:])) / 60:.1f} hours before it leaves, or more')
    check('with 400 people and three pads one flight leaves every seven days', gaps == {gap * S.DAY}); says('09', f'{before / S.DAY:.2f} days until it is ready')


def coast():
    """8.9: which way a launch may leave Cape Canaveral, from the nearest land to the north-east and to the south-east."""
    def way(la, lo, a=28.47, o=-80.56):
        a, o, la, lo = map(math.radians, (a, o, la, lo)); return math.degrees(math.atan2(math.sin(lo - o) * math.cos(la), math.cos(a) * math.sin(la) - math.sin(a) * math.cos(la) * math.cos(lo - o)))
    low, high = way(35.22, -75.53) + 2, way(26.54, -76.96) - 2; check('which way a launch may leave, 8.9', abs(low - 37) < 8 and abs(high - 114) < 8, f'{low:.0f} to {high:.0f} degrees, the real range had 37 to 114'); says('08', f'{low:.0f}° to {high:.0f}°')


def ships():
    """8.7: the longest that a capsule 220 km up, at 32.5 degrees, waits until its path comes within 650 km of a ship. 120 days, in steps of 40 s."""
    a = 6378. + 220; n = math.sqrt(398600.4 / a ** 3); i = math.radians(32.5); turn = 7.2921159e-5 + 1.5 * 1.08263e-3 * (6378 / a) ** 2 * n * math.cos(i); near = math.cos(650 / 6371); path = []      # the Earth turns, and the orbit's node runs back
    for k in range(int(120 * 86400 / 40)):
        u = n * k * 40; path.append((math.asin(math.sin(i) * math.sin(u)), math.atan2(math.cos(i) * math.sin(u), math.cos(u)) - turn * k * 40))

    def longest(*where):
        P = [(math.radians(la), math.radians(lo)) for la, lo in where]; last = worst = 0
        for k, (la, lo) in enumerate(path):
            if any(math.sin(la) * math.sin(p) + math.cos(la) * math.cos(p) * math.cos(lo - q) >= near for p, q in P): worst = max(worst, k - last); last = k
        return worst * 40 / 3600
    one, north, two, three = longest((25, -65)), longest((30, -65)), longest((25, -65), (25, -155)), longest((25, -65), (25, -155), (25, 150))
    print(f'How long until a pass comes down in reach of a ship, 8.7: one ship at 25 degrees north {one:.1f} h, at 30 degrees {north:.1f} h, two {two:.1f} h, three {three:.1f} h'); says('08', f'{one:.0f} hours', f'{north:.0f}', f'{two:.0f} with two', f'{three:.0f} with three')


def agency(people, facts=2, pads=1):
    p = Play(); p.people = people; p.facts = dict.fromkeys(range(facts)); p.share.update({f'pad {n}': 40 for n in range(2, pads + 1)}); return p


def by_hand():
    """The rows of 9.4 that the class above can play."""
    p = agency(200, pads=2); check('9.4, row 1', abs(p.people * 40 / 240 - 33.3) < .05 and abs(2400 / p.rate('pad') - 9) < 1e-9 and abs(2400 / 320 - 7.5) < 1e-9)
    p = agency(200); left = 1 - 3 / 7.5; p.change(True, 'never'); check('9.4, row 2', p.people == 220 and abs(left * 2400 / p.rate('pad') - 4.0909) < 1e-4)
    p = agency(200); steps = [p.change(False, 'never') or p.people for _ in range(4)]; check('9.4, row 3', steps == [180, 160, 140, 140])
    p = agency(200); steps = [p.change(True, 'new') or p.people for _ in range(4)]; check('9.4, row 4', steps == [206, 212, 218, 224] and p.room() == 240)
    p = agency(236); p.change(True, 'new'); check('9.4, row 5', p.people == 240)
    p = agency(200); check('9.4, row 7', abs(30000 / p.rate('designers') - 187.5) < 1e-9 and abs(30000 / agency(220).rate('designers') - 170.45) < .01)
    p = agency(200, pads=2); check('9.4, row 8', pad(45)[0] == 128600 and abs(pad(45)[0] / 320 - 401.9) < .05 and pad(56)[0] - pad(45)[0] == 880 and abs(10000 / p.rate('builders') - 37.5) < 1e-9)


def main():
    weeks(); costs(); rates(); fifty(); coast(); ships(); by_hand()
    p = go(promises=always); at = p.done; began = {j['name']: j.get('began') for j in p.jobs}; people = lambda day: whole([n for d, n in p.track if d <= day][-1])
    print('The reference agency at the standard pace, 8.5. It publishes what it can and keeps it')
    for n, w, a, b in REFERENCE: print(f"    {w:34s} {when(at[n]):9s} CAM {when(a)[4:]}  {people(at[n])} people{'' if a <= at[n] < b else '  outside its year'}"); says('08', w.split(':')[0], f'| {month(at[n])} | {people(at[n])} |')
    outside = sum(not a <= at[n] < b for n, w, a, b in REFERENCE); print(f'    outside their year: {outside}'); says('08', f"{('No', 'One', 'Two', 'Three', 'Four', 'Five')[outside]} rungs lie outside their year")
    print('    its Sites:   ', '; '.join(f"{n} {when(began['Site ' + n])} to {when(at['Site ' + n])}" for n in SITE)); print('    its Studies: ', '; '.join(f"{n} {when(began['Study ' + n])} to {when(at['Study ' + n])}" for n in STUDY if 'Study ' + n in at))
    print('    people on 1 January:', '  '.join(f"{1951 + y}: {people(y * 365.25 + 1)}" for y in range(0, 15)), f'  facts {len(p.facts)}, room for {p.room():.0f}'); says('08', '**1 January:** ' + ', '.join(f'{y}: {people((y - 1951) * 365.25 + 1)}' + ' people' * (y == 1951) for y in (1951, 1953, 1955, 1957, 1959, 1961)))
    says('06', f'the {len(p.facts)} facts', f'it is {p.room():.0f}'); says('08', '**The Long Shot** can leave', f"ready in {month(at['Long Shot is ready'])}"); says('08', 'The big antenna with receiver and loop', month(at['Site narrow loop']), f"{people(at['Site narrow loop'])}")
    for n, words in (('separation', 'Separation and fairing'), ('reaction control', 'Reaction control'), ('communications', 'Communications'), ('capsule', 'Capsule and heat shield'), ('probe bus', 'Probe bus'), ('power', 'Power'), ('crew cabin', 'Crew cabin'), ('generators', 'Radioisotope generators')):
        a, b = month(began['Study ' + n]), month(at['Study ' + n]); says('07', words, f"| {a[:-5] if a[-4:] == b[-4:] else a} to {b} |")
    far = dish(64); all_shares = sum(p.share.values()); day = lambda pool: max(far[1], far[0] / (8 * 200 * SHARE['builders'] / pool)) / 365.25; print(f'    a dish of 64 m in place of the one that is there: {far[1] / 365.25:.1f} years at least, {day(FIRST):.1f} with the builders of the first day, {day(all_shares):.1f} with 200 people and {all_shares} shares'); says('08', f'{far[1] / 365.25:.1f} years at least, {day(FIRST):.1f} with the 40 builders', f'{day(all_shares):.1f} with 200 people')
    share59 = dict(SHARE)
    for j in p.jobs:
        if at[j['name']] <= at['Site training building']: share59.update(j['brings']); [share59.pop(c, None) for c in j['close']]
    W = sum(share59.values()); now = people(at['Site training building']); print(f"    trainers when they come, {when(at['Site training building'])}: {now} people, {W} shares, {now * 6 / W:.1f} trainers, a day of training takes {max(1, 48 / (8 * now * 6 / W)):.2f} days, with 200 people {48 / (8 * 200 * 6 / W):.2f}"); says('08', f'{now} people', f'{now * 6 / W:.1f} are trainers', f'{48 / (8 * 200 * 6 / W):.1f} days')
    check('each rung in the year of CAM 2.4, or at most 90 days beside it', all(a - NEAR <= at[n] < b + NEAR for n, w, a, b in REFERENCE))
    check('first orbit, first return and capstone in the years of CAM 1.6', all(a <= at[n] < b for n, w, a, b in REFERENCE if n in ('Launcher 3', 'Return 2', 'CAPSTONE')))
    check('the Long Shot can leave in July 1964', at['Long Shot is ready'] < WINDOW, f"it is ready in {when(at['Long Shot is ready'])}, and its crossing is then about 2006 (SIM escape-probe, 6)")
    check('and the antenna that hears it to the edge is there before it passes Jupiter', max(at[f'Site {n}'] for n in ('big antenna', 'cold receiver', 'narrow loop')) < day_of(1966), when(at['Site narrow loop']))
    print('The same work with other promises and paces, 6.5 and 9.1'); all_ = {}
    for name, doc, words, kw in RUNS:
        q = all_[name] = go(**kw()); cells = [month(q.done[x]) for x in ('Launcher 3', 'CAPSTONE', 'Long Shot is ready')] + [f'{whole(q.people):,}']; print(f"    {name:46s} orbit {cells[0]:15s} capstone {cells[1]:15s} Long Shot ready {cells[2]:15s} people at the end {cells[3]}, at least {min(n for _, n in q.track):.0f}"); row(doc, words, *cells)
        if name == 'all kept': row('09', 'Standard | keeps all', *cells)
    cap = lambda n: all_[n].done['CAPSTONE']; ready = lambda n: all_[n].done['Long Shot is ready']; q = all_['every promise missed']
    check('an agency that misses every promise goes on', q.people == FLOOR * FIRST and cap('every promise missed') < day_of(1975))
    e = agency(FLOOR * FIRST, 5); [e.change(True, 'never') for _ in range(3)]; f = agency(FLOOR * FIRST, 5); [f.change(True, 'new') for _ in range(10)]
    check('and it recovers: three never reached or ten new ones bring back the people of the first day', e.people == f.people == FIRST and cap('missed until 1960, then kept') < cap('every promise missed') - 2 * 365)
    check('whoever publishes nothing keeps the people of the first day', all_['nothing published'].people == FIRST and ready('nothing published') < LAST)
    e = agency(FIRST, 5); [e.change(True, 'known') for _ in range(200)]; check('easy promises alone end at the room that the Record gives', e.people == 1.5 * FIRST, f'{e.people:.0f} people after 200 of them, with five facts')
    e = agency(FIRST, 24); [e.change(True, 'never') for _ in range(200)]; check('and nobody has more than all facts of the era allow', e.people <= 3.5 * FIRST, f'{e.people:.0f} people')
    check('generous: a careful first-time player has the capstone before December 1957', cap('generous, half more work, every fourth missed') < day_of(1957, 12))
    check('lean: the capstone comes before the good windows of 1964 to 1969 close, and the Long Shot is ready for the last of them, whether anything is published or not', all(ready(n) < LAST for n in all_ if n.startswith('lean')))
    check(f'the documents have the {said} figures and rows that come from here', not missing); [print('        not in', m) for m in missing]


if __name__ == '__main__':
    if '--table' in sys.argv: print(json.dumps(table(), indent=1)); sys.exit()
    main(); print(f"\n{len(bad)} checks don't hold: {', '.join(bad)}" if bad else '\nEvery check holds.')
    sys.exit(bool(bad))
