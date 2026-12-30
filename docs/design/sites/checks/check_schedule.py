#!/usr/bin/env python3
"""Plays the schedule of the Manifest by the rules of documents 1 and 3 of this folder, and prints every number they call "ours".

    python3 docs/design/sites/checks/check_schedule.py        exit code 0 if every check holds. Python 3.11, nothing to install, a few seconds.

The class Agency is the whole rule book: a builder may read it beside the text. If the two disagree, the text is right and this file is mended.
Times are whole minutes since the start of the campaign.
"""
import copy
import math
import random
import sys

DAY, HOUR = 1440, 60
bad = []


def check(name, ok, says=''):
    if not ok: bad.append(name)
    print(f"  {'ok ' if ok else 'BAD'} {name}{'  ' + says if says else ''}")


# ---------------------------------------------------------------- the site files, 3.2 and BEN 5.7
CREWS = {'pad': 40 * 8., 'stand': 20 * 8., 'assembly': 40 * 8., 'fitters': 40 * 8.}          # hours in a day

# job: hours of the Site itself, shortest time in days
PAD = {'mount': (1851, 3), 'check_out': (2568, 3), 'load': (98, 1), 'make_safe': (320, 1), 'read_data': (52, .5), 'inspect': (160, 1), 'refit': (2720, 4), 'rebuild': (12800, 30), 'clear': (1200, 1)}
STAND = {'mount': (0, 1), 'check_out': (60, 1), 'load': (20, .5), 'count': (160, .5), 'make_safe': (20, .5), 'read_data': (20, .5), 'inspect': (60, 1), 'refit': (0, .5), 'repair': (320, 2), 'rebuild': (3000, 14)}

# hours of the parts, printed by the scripts of BEN from the tables of BEN 3.10, 4.9 and 7
HOP = {'mount': 549, 'check_out': 312, 'load': 222, 'read_data': 108}
SOUNDING = {'mount': 382, 'check_out': 200, 'load': 35, 'read_data': 72}
BUILD = {'base.first-hop': 24050 + 29 * 8, 'base.sounding-rocket': 9658 + 29 * 8}        # with the 21 sensors of the engine and the 4 of each tank
FINCH = {'mount': 120, 'check_out': 116, 'load': 28, 'count': 0, 'make_safe': 28, 'read_data': 58, 'inspect': 98, 'refit': 60}

COUNT = 40                      # minutes from the starting Commit to the liftoff, PAC 8.3 with full tanks
FLIGHT = 17                     # minutes from the liftoff to the splashdown and 10 s after it
FIRE = 12                       # minutes of a run on the stand: filling, chilling, the fire and 10 s after it
DAYLIGHT = (8 * HOUR, 16 * HOUR)  # a liftoff between 8 and 16 hours, by the Sun at the Site
INSIDE = .7                     # share of the days that lie inside, if no climate is known


def days(job, hours, crew, table):
    own, shortest = table[job]
    return max(shortest, (own + hours) / crew)


def minutes(d): return math.ceil(d * DAY - 1e-6)


class Test:
    """One carrying-out of an entry: a flight or a firing. A build has its unit instead of a place."""
    def __init__(self, name, kind, place, parts=None, units=(), handed=False, first=0, last=None, gap=0, hours=0):
        self.name, self.kind, self.place, self.parts, self.units = name, kind, place, parts or {}, list(units)
        self.handed, self.first, self.last, self.gap, self.hours = handed, first, last, gap, hours
        self.state, self.held = 'waiting', ''
        self.at = {}                        # begins, ready, starts, fires, ends, free
        self.todo = []; self.scrubs = 0; self.go_first = False
        self.after = []                     # tests that have to be over first, such as the acceptance firing of its engine


class Agency:
    def __init__(self, tests=(), now=0, crews=None, weather=None, waits=None, happens=None, asked=0):
        self.now = now; self.crews = dict(crews or CREWS)
        self.queue = {c: [] for c in self.crews}                                   # booked jobs: [test, job, minutes, end or None]
        self.line = {'pad': [], 'stand': [], 'assembly': []}                       # tests in their order
        self.tests = []; self.units = {}                                           # unit -> minute from which it is there
        self.weather = weather or (lambda t, minute: True)                         # is the forecast for a liftoff at this minute inside?
        self.waits = waits or (lambda t: 0)                                        # how long the player waits with a first
        self.happens = happens or (lambda t: None)                                 # 'broken', 'exploded', 'no go', or nothing
        self.log = []
        for t in tests: self.add(t)

    def add(self, t, front=False):
        self.tests.append(t); line = self.line[t.place]
        if front:                                                                  # what the player starts goes before all that hasn't begun
            i = next((i for i, x in enumerate(line) if x.state == 'waiting'), len(line)); line.insert(i, t)
        else: line.append(t)
        return t

    # ------------------------------------------------------------ jobs and crews
    def book(self, t, *jobs):
        table = PAD if t.place == 'pad' else STAND; crew = 'pad' if t.place == 'pad' else 'stand'
        for j in jobs:
            if j == 'inspect' and t.place == 'pad': continue
            hours = t.parts.get(j, 0); t.todo.append(j)
            self.queue[crew].append([t, j, minutes(days(j, hours, self.crews[crew], table)), None])

    def before(self, t): return ['mount', 'check_out', 'load'] + (['count'] if t.kind == 'firing' else [])

    def lead(self, t):
        table = PAD if t.place == 'pad' else STAND; crew = self.crews['pad' if t.place == 'pad' else 'stand']
        return sum(minutes(days(j, t.parts.get(j, 0), crew, table)) for j in self.before(t))

    def tail(self, t):
        table = PAD if t.place == 'pad' else STAND; crew = self.crews['pad' if t.place == 'pad' else 'stand']
        return sum(minutes(days(j, t.parts.get(j, 0), crew, table)) for j in (['make_safe', 'read_data', 'refit'] if t.place == 'pad' else ['make_safe', 'read_data', 'inspect', 'refit']))

    # ------------------------------------------------------------ 1.9: who may begin
    def here(self, t): return all(self.units.get(u, 0) is not None and self.units.get(u, 0) <= self.now for u in t.units)

    def can(self, t):
        """The minute from which this test could begin, or None if nobody knows one."""
        if t.held: return None
        best = 0
        for u in t.units:
            w = self.units.get(u, 0)
            if w is None: w = self.expected(u)
            if w is None: return None
            best = max(best, w)
        for x in t.after:
            if x.state != 'gone':
                e = self.can(x)                                                    # the earliest that can be, so nobody ahead is ever held up
                if e is None: return None
                best = max(best, max(e, self.now if x.state == 'waiting' else 0) + self.lead(x) + FIRE + self.tail(x) if x.state == 'waiting' else self.now + 1)
        if t.first: best = max(best, t.first - self.lead(t) - DAY)
        return best

    def expected(self, unit):
        """When the assembly building will have it, from the jobs in its own line."""
        at = self.now
        for j in self.queue['assembly']:
            at = j[3] if j[3] is not None else at + j[2]
            if unit in j[0].units: return at
        for b in self.line['assembly']:
            if b.state == 'waiting':
                at += minutes(b.hours / self.crews['assembly'])
                if unit in b.units: return at
        return None

    def takes(self, t):
        """How long the place is taken, at most, if this test begins now."""
        wait = 0
        if t.kind == 'flight': wait = nth() * DAY + DAY
        return self.lead(t) + wait + COUNT + FLIGHT + self.tail(t)

    def turn(self, place):
        """The next test that may begin at a place, by 1.9, or None."""
        line = [t for t in self.line[place] if t.state == 'waiting']
        for i, t in enumerate(line):
            c = self.can(t)
            if c is None or c > self.now: continue
            ahead = [self.can(a) for a in line[:i]]
            if t.go_first or all(a is None or a >= self.now + self.takes(t) for a in ahead): return t
        return None

    # ------------------------------------------------------------ the rules, one after another, until nothing changes
    def step(self):
        moved = False
        for crew, q in self.queue.items():                                         # crews
            if q and q[0][3] is not None and q[0][3] <= self.now:
                t, j, _, _ = q.pop(0); t.todo.remove(j); moved = True; self.done(t, j)
            if q and q[0][3] is None: q[0][3] = self.now + q[0][2]; moved = True
        for t in list(self.tests): moved |= bool(self.drive(t))
        for place in ('pad', 'stand'):                                             # places
            busy = [t for t in self.line[place] if t.state not in ('waiting', 'gone')]
            if not busy:
                t = self.turn(place)
                if t and (t.kind == 'flight' or t.handed or self.asked(t)): self.begin(t); moved = True
        b = [t for t in self.line['assembly'] if t.state == 'waiting']
        if b and not self.queue['assembly']:
            t = b[0]; t.state = 'getting ready'; t.at['begins'] = self.now; t.todo.append('build')
            self.queue['assembly'].append([t, 'build', minutes(t.hours / self.crews['assembly']), None]); moved = True
        return moved

    def asked(self, t):
        """A firing that isn't handed over begins at the player's starting Commit. The forecast takes it that this comes at once."""
        r = t.at.setdefault('could', self.now); return self.now >= r + self.waits(t)

    def begin(self, t):
        t.state = 'getting ready'; t.at['begins'] = self.now; self.book(t, *self.before(t))

    def done(self, t, job):
        if t.kind == 'build':
            t.state = 'gone'; t.at['ends'] = t.at['free'] = self.now
            for u in t.units: self.units[u] = self.now
        elif t.state == 'getting ready' and not t.todo:
            t.state = 'ready'; t.at.setdefault('ready', self.now); t.at['ready again'] = self.now
        elif t.state == 'ended' and not t.todo: t.state = 'gone'; t.at['free'] = self.now

    def next_start(self, t, frm):
        """The first minute from frm on at which a count may begin, so that the liftoff lies in the hours of the day and not before the window."""
        s = max(frm, t.first - COUNT); lift = (s + COUNT) % DAY
        if lift < DAYLIGHT[0]: s += DAYLIGHT[0] - lift
        elif lift > DAYLIGHT[1]: s += DAY - lift + DAYLIGHT[0]
        return s

    def drive(self, t):
        if t.state == 'ready' and t.kind == 'firing':
            t.state = 'under way'; t.at['starts'] = t.at['fires'] = self.now; t.at['until'] = self.now + FIRE; return True
        if t.state == 'ready' and t.held: return False
        if t.state == 'ready':
            s = t.at.get('try')
            if s is None: t.at['try'] = self.next_start(t, self.now + (0 if t.handed else self.waits(t))); return True
            if s > self.now: return False
            if t.handed and not self.weather(t, self.now + COUNT):
                n = self.next_start(t, self.now + HOUR)
                if t.last is not None and n + COUNT > t.last: t.held = 'its window ended'; t.at.pop('try'); return True
                t.at['try'] = n; return True
            t.state = 'under way'; t.at['starts'] = self.now; t.at['fires'] = self.now + COUNT; t.at['until'] = t.at['fires'] + FLIGHT
            if self.happens(t) == 'no go': t.at['until'] = self.now + COUNT; t.at['scrub'] = True
            return True
        if t.state == 'under way' and t.at['until'] <= self.now:
            if t.at.pop('scrub', None):
                t.scrubs += 1; t.state = 'getting ready'; del t.at['fires'], t.at['try']; self.book(t, 'make_safe', 'load')
                if t.scrubs == 3 and t.handed: t.held = 'three no goes'
                return True
            t.state = 'ended'; t.at['ends'] = self.now; what = self.happens(t)
            if t.place == 'pad':
                self.book(t, 'make_safe', 'read_data', *(['rebuild'] if what == 'exploded on the pad' else ['refit']))
            else:
                self.book(t, 'make_safe', 'read_data', 'inspect', *(['repair'] if what == 'broken' else ['rebuild'] if what == 'exploded' else ['refit']))
            for u in t.units: self.units[u] = 10 ** 12 if (what or t.kind == 'flight') else self.units.get(u, 0)
            return True
        return False

    def next_time(self):
        at = [q[0][3] for q in self.queue.values() if q and q[0][3] is not None]
        at += [t.at['until'] for t in self.tests if t.state == 'under way'] + [t.at['try'] for t in self.tests if t.state == 'ready' and 'try' in t.at]
        at += [t.at['could'] + self.waits(t) for t in self.tests if t.state == 'waiting' and 'could' in t.at]
        for p in ('pad', 'stand'):
            at += [c for c in (self.can(t) for t in self.line[p] if t.state == 'waiting') if c is not None]
        at = [a for a in at if a > self.now]; return min(at) if at else None

    def run(self, until=10 ** 9):
        while True:
            n = 0
            while self.step():
                n += 1
                if n > 1000: raise RuntimeError('the rules turn in a circle')
            t = self.next_time()
            if t is None or t > until: self.now = max(self.now, until if until < 10 ** 9 else self.now); return self
            self.now = t

    # ------------------------------------------------------------ 1.7: the forecast is these same rules, played ahead on a copy
    def forecast(self, late=False):
        a = copy.copy(self); a.tests = []; m = {}
        for t in self.tests: c = copy.copy(t); c.at = dict(t.at); c.todo = list(t.todo); m[id(t)] = c; a.tests.append(c)
        for c in a.tests: c.after = [m[id(x)] for x in c.after]
        a.line = {p: [m[id(t)] for t in l] for p, l in self.line.items()}
        a.queue = {c: [[m[id(q[0])]] + q[1:] for q in l] for c, l in self.queue.items()}
        a.units = dict(self.units); a.crews = dict(self.crews); a.waits = lambda t: 0; a.happens = lambda t: None
        seen = {}

        def day(t, minute):                                                       # the first day, or the n-th
            if not late: return True
            d = seen.setdefault(t.name, []);
            if minute // DAY not in d: d.append(minute // DAY)
            return len(d) >= nth()
        a.weather = day; a.run(); return {t.name: dict(t.at) for t in a.tests}


def nth(share=INSIDE):
    """How many days are needed so that nine flights in ten have left."""
    return max(1, math.ceil(math.log(.1) / math.log(1 - share)))


def d(minute): return minute / DAY


# ---------------------------------------------------------------- 3.3: what a flight costs
def bill(parts, table, crew, jobs):
    rows = [(j, table[j][0], parts.get(j, 0), days(j, parts.get(j, 0), crew, table)) for j in jobs]
    return rows, sum(r[1] + r[2] for r in rows), sum(r[3] for r in rows)


def pad_numbers():
    print('The pad, 3.2 and 3.3')
    jobs = ['make_safe', 'read_data', 'refit', 'mount', 'check_out', 'load']
    for name, parts in (('base.first-hop', HOP), ('base.sounding-rocket', SOUNDING)):
        rows, hours, dd = bill(parts, PAD, CREWS['pad'], jobs); print(f'  {name}')
        for r in rows: print(f'    {r[0]:10s} Site {r[1]:5d} h  parts {r[2]:4d} h  {r[3]:5.2f} days')
        print(f'    together {hours} h, {dd:.2f} days')
    rows, h, dd = bill(HOP, PAD, CREWS['pad'], jobs); least = bill(HOP, PAD, 1e9, jobs)[2]
    a = Agency([Test('1', 'flight', 'pad', HOP, handed=True), Test('2', 'flight', 'pad', HOP, handed=True)]).run(); between = d(a.tests[1].at['fires'] - a.tests[0].at['fires'])
    check('from one liftoff to the next', 27.5 <= between <= 28.5, f'{between:.2f} days, SIM 11 has 28')
    check('with any number of people', 12 <= least <= 13.5, f'{least:.1f} days, the shortest on record is 13')
    s = days('make_safe', 0, 320, PAD) + days('load', HOP['load'], 320, PAD); check('a no go after filling closes the pad', abs(s - 2) < .01, f'{s:.2f} days, SIM 11 has 2')
    e = days('make_safe', 0, 320, PAD) + days('read_data', 108, 320, PAD) + days('rebuild', 0, 320, PAD) + sum(days(j, HOP[j], 320, PAD) for j in ('mount', 'check_out', 'load'))
    check('after an explosion on the pad', 55 <= e <= 65, f'{e:.1f} days to the next liftoff, 61 at a pad of 1957')
    e = sum(days(j, HOP.get(j, 0), 320, PAD) for j in ('make_safe', 'read_data', 'inspect', 'check_out', 'load')); print(f'  after a shutdown on the pad: {e:.1f} days until it is ready again.  Taking it down (clear): {days("clear", 0, 320, PAD):.2f} days')
    print('  people on the pad, days from liftoff to ready'); print('   ', '  '.join(f'{n}: {bill(HOP, PAD, n * 8., jobs)[2]:.1f}' for n in (30, 40, 60, 80, 120, 200)))
    print('  to build, 320 h in a day:', ', '.join(f'{n} {h} h, {h / 320:.1f} days' for n, h in BUILD.items()))
    rate = 30 / (28 + 2 * .3 / .7); print(f'  one pad, three counts in ten without a liftoff: {rate:.2f} flights in 30 days (SIM 11 has 1.04)')
    rows, h, dd = bill(FINCH, STAND, CREWS['stand'], ['check_out', 'load', 'count', 'make_safe', 'read_data', 'inspect', 'refit']); check('a firing costs what BEN 5.7 says', 724 <= h <= 730 and 5 <= dd <= 5.2, f'{h} h, {dd:.2f} days')


# ---------------------------------------------------------------- 4.1: the session of the Handover
EAST = -80.6                    # degrees of the Site, for the hours of its day
MONTHS = (('March', 31), ('April', 30), ('May', 31), ('June', 30), ('July', 31), ('August', 31))


def date(m):
    """Day 0 begins on 1 March 1960 by the Sun at the Site. Shown in UTC, as everywhere in the game."""
    m = round(m - EAST / 15 * HOUR); day, rest = divmod(m, DAY)
    for name, n in MONTHS:
        if day < n: return f'{day + 1} {name}, {rest // 60:02d}:{rest % 60:02d}'
        day -= n
    return f'day {m / DAY:.1f}'


def session(**kw):
    """First hop 1 is down. Two more stand in the assembly building, and nobody has handed anything over."""
    a = Agency(now=8 * HOUR + FLIGHT, **kw); one = a.add(Test('First hop 1', 'flight', 'pad', HOP, ['hop 1'])); one.state = 'ended'; one.at = {'fires': 8 * HOUR, 'ends': a.now}
    a.book(one, 'make_safe', 'read_data', 'refit')
    for n in (2, 3): a.add(Test(f'First hop {n}', 'flight', 'pad', HOP, [f'hop {n}']))
    return a


def show(a, names=None):
    for n, t in a.items():
        if not names or n in names: print('    ' + n.ljust(13) + '  '.join(f'{k} {date(v)}' for k, v in t.items() if k in ('begins', 'ready', 'fires', 'ends', 'free')))


def order_engine(a, name, hours, firing):
    """An engine of a new block. Its first firing is the player's, who starts it when the engine is there."""
    a.units[name] = None; a.add(Test(name, 'build', 'assembly', units=[name], hours=hours)); return a.add(Test(firing, 'firing', 'stand', FINCH, [name]))


def stops(f, a):
    """2.4 and 2.5: what the forecast knows of the stops ahead. f: a forecast of a."""
    out = []; kind = {t.name: t for t in a.tests}; units = {u: t for t in a.tests if t.kind != 'build' for u in t.units}
    for n, at in f.items():
        t = kind[n]
        if t.kind == 'build':
            u = units.get(t.units[0])
            if at.get('ends', 0) > a.now and not (u and u.handed): out.append((at['ends'], f'{n} is finished'))
            continue
        if not t.handed and t.kind == 'flight' and at.get('ready', 0) > a.now: out.append((at['ready'], f'{n} is ready on its pad'))
        if not t.handed and at.get('fires', 0) > a.now: out.append((at['fires'] - (0 if t.kind == 'firing' else COUNT), f"{n}: the {'go of the firing' if t.kind == 'firing' else 'count'}"))
        if at.get('free', 0) > a.now and not any(x is not t and x.place == t.place and f[x.name].get('begins') == at['free'] for x in a.tests): out.append((at['free'], f"the {t.place} is free after {n}"))
    return sorted(out)


def the_session():
    print('The session of the Handover, 4.1')
    a = session(); f = a.forecast(); print('  as it begins'); show(f)
    first = f['First hop 2']; check('28 days from liftoff to liftoff', first['fires'] - f['First hop 1']['fires'] == 28 * DAY)
    a.run(until=first['ends'] + 1); a.tests[2].handed = True; order_engine(a, 'Engine 9', 6455, 'Firing 12')
    f = a.forecast(); late = a.forecast(late=True); print('  First hop 2 is down, First hop 3 is handed over, Engine 9 is ordered'); show(f, ['First hop 3', 'Engine 9', 'Firing 12']); print('    its last day   ' + date(late['First hop 3']['fires']))
    print('  the next stops of Run Ahead'); ahead = stops(f, a)
    for m, w in ahead: print(f'    {date(m):18s} {w}')
    check('the flight that was handed over is no stop', not any('First hop 3' in w and 'free' not in w for _, w in ahead))
    check('it leaves while the player has work of their own', f['Firing 12']['free'] < f['First hop 3']['fires'] and f['Engine 9']['ends'] < f['First hop 3']['fires'])
    b = copy.deepcopy(a).run(); real = {t.name: t.at for t in b.tests}; check('the deed follows the forecast', all(real[n].get(k) == f[n].get(k) for n in f for k in ('begins', 'fires', 'ends', 'free')))


# ---------------------------------------------------------------- the rules on many schedules
def some(r, now=0):
    a = Agency(now=now); n = 0
    for i in range(r.randint(2, 7)):
        u = f'u{i}'; built = r.random() < .5
        if built: a.units[u] = 0
        else: a.units[u] = None; a.add(Test(f'build {u}', 'build', 'assembly', units=[u], hours=r.choice((1500, 5000, 9000, 24000))))
        place = r.choice(('pad', 'stand')); a.add(Test(f'test {u}', 'flight' if place == 'pad' else 'firing', place, r.choice((HOP, SOUNDING)) if place == 'pad' else FINCH, [u], handed=r.random() < .6, first=r.choice((0, 0, 0, r.randint(5, 120) * DAY))))
    return a


def many():
    print('Two hundred schedules drawn by chance')
    same = passed = 0; worst = 0; overtakes = 0
    for seed in range(200):
        r = random.Random(seed); a = some(r); f = a.forecast(); b = copy.deepcopy(a).run()
        same += all(f[t.name] == t.at for t in b.tests)
        for place in ('pad', 'stand'):                                             # the rule of the line: take the ones behind away, and nobody ahead is earlier
            line = a.line[place]
            for i, t in enumerate(line):
                if t.held or 'begins' not in f[t.name]: continue
                c = Agency(); c.units = dict(a.units)
                keep = [x for x in a.tests if x.place == 'assembly' or (x.place == place and x in line[:i + 1])]
                for x in keep: c.add(copy.deepcopy(x))
                g = c.forecast()[t.name]; passed += 1; worst = max(worst, f[t.name]['begins'] - g['begins'])
            order = [f[t.name].get('begins', 0) for t in line]; overtakes += any(y < x for x, y in zip(order, order[1:]))
    check('the forecast is what then happens, to the minute', same == 200, f'{same} of 200')
    check('nobody is made later by somebody behind them', worst == 0, f'{passed} places in line, {overtakes} lines in which somebody went first')
    late = 0; n = 0
    for seed in range(200):                                                        # with real weather, nine in ten inside the band
        r = random.Random(1000 + seed); w = {}
        a = Agency([Test('x', 'flight', 'pad', HOP, handed=True)]); f, l = a.forecast()['x'], a.forecast(late=True)['x']
        a.weather = lambda t, m: w.setdefault(m // DAY, r.random() < INSIDE); a.run(); n += a.tests[0].at['fires'] <= l['fires']
    check('nine flights in ten leave inside the span', .86 <= n / 200 <= .97, f'{n / 2:.1f}%, the span is {nth()} days wide')


def causes():
    print('What moves a date, 1.8: how much later First hop 3 leaves')

    def after(change=lambda a, f: None, **kw):
        a = session(**kw); a.tests[2].handed = True; f = a.forecast(); change(a, f); a.run(); return d(a.tests[2].at['fires'] - f['First hop 3']['fires']) if 'fires' in a.tests[2].at else None, a

    two = lambda what: (lambda t: what if t.name == 'First hop 2' and t.scrubs == 0 else None)
    m, _ = after(); check('nothing', m == 0)
    m, _ = after(waits=lambda t: 5 * DAY if t.name == 'First hop 2' else 0); check('the player starts First hop 2 five days later', m == 5, f'{m:.2f} days')
    m, _ = after(happens=two('no go')); check('First hop 2 had a no go with full tanks', m == 2, f'{m:.2f} days')
    m, _ = after(happens=two('exploded on the pad')); check('First hop 2 exploded on the pad', 28 < m < 35, f'{m:.2f} days')
    f3 = session().forecast()['First hop 3']['fires']; m, _ = after(weather=lambda t, x: x // DAY != f3 // DAY); check('one day outside', m == 1, f'{m:.2f} days')
    m, _ = after(lambda a, f: a.units.__setitem__('hop 3', 70 * DAY)); print(f'      its unit comes on day 70: {m:.2f} days')
    m, _ = after(lambda a, f: a.crews.__setitem__('pad', 640.)); print(f'      twice as many people on the pad: {m:.2f} days')
    m, a = after(lambda a, f: setattr(a.tests[2], 'last', f['First hop 3']['fires'] + 2 * DAY), weather=lambda t, x: False); check('a window that ends without a day inside holds the entry', a.tests[2].held == 'its window ended')
    m, a = after(happens=lambda t: 'no go' if t.name == 'First hop 3' else None); check('three no goes in a row hold it', a.tests[2].held == 'three no goes' and a.tests[2].scrubs == 3)


if __name__ == '__main__':
    pad_numbers(); the_session(); causes(); many()
    print(f"\n{len(bad)} checks don't hold: {', '.join(bad)}" if bad else '\nEvery check holds.')
    sys.exit(bool(bad))
