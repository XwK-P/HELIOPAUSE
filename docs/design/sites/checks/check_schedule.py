#!/usr/bin/env python3
"""Plays the schedule of the Manifest by the rules of documents 1 and 3 of this folder, and prints every number they call "ours".

    python3 docs/design/sites/checks/check_schedule.py        exit code 0 if every check holds. Python 3.11, nothing to install, a few seconds.

The class Agency is the whole rule book: a builder may read it beside the text. If the two disagree, the text is right and this file is mended.
What it leaves out is said in 4.2. Times are whole minutes since midnight of day 0, by the Sun at the Site.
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
CREWS = {'pad': 40 * 8., 'stand': 20 * 8., 'assembly': 40 * 8.}                            # hours in a day

# job: hours of the Site itself, shortest time in days
PAD = {'mount': (1851, 3), 'check_out': (2568, 3), 'load': (98, 1), 'make_safe': (98, 1), 'read_data': (52, .5), 'inspect': (160, 1), 'refit': (0, .5), 'restore': (2720, 4), 'rebuild': (12800, 30), 'clear': (1200, 1)}
STAND = {'mount': (0, 1), 'check_out': (60, 1), 'load': (20, .5), 'count': (160, .5), 'make_safe': (20, .5), 'read_data': (20, .5), 'inspect': (60, 1), 'refit': (0, .5), 'repair': (320, 2), 'rebuild': (3000, 14)}
TABLE = {'pad': PAD, 'stand': STAND}

# hours of the parts, printed by the scripts of BEN from the tables of BEN 3.10, 4.9 and 7
HOP = {'mount': 549, 'check_out': 312, 'load': 222, 'read_data': 108}
SOUNDING = {'mount': 382, 'check_out': 200, 'load': 35, 'read_data': 72}
STAYS = {'no go': ('make_safe', 'load'), 'stopped': ('make_safe', 'load'), 'shutdown': ('make_safe', 'read_data', 'inspect', 'refit', 'check_out', 'load'), 'burned': ('make_safe', 'read_data', 'inspect')}     # 3.4: a vehicle that didn't leave, and the jobs behind it
FULL = {'make_safe': 222, 'inspect': 628, 'refit': 60}                                     # the same of base.first-hop, when it stays on its pad: its tanks are full
BUILD = {'base.first-hop': 24037 + 29 * 8, 'base.sounding-rocket': 9658 + 29 * 8}        # with the 21 sensors of the engine and the 4 of each tank
FINCH = {'check_out': 116, 'load': 28, 'count': 0, 'make_safe': 28, 'read_data': 58, 'inspect': 98, 'refit': 60}

COUNT = 30                      # minutes from the start of the count to the liftoff, PAC 8.3: 5 for the gyros, 21 for 12,550 kg at 10 kg/s, the rest rounded up
FLIGHT = 17                     # minutes from the liftoff to the splashdown and 10 s after it
FIRE = 4                        # minutes of a run on the stand with the supplied plan, from its first statement to 10 s after it: 209 s, PAC 2.2
GATE = 3                        # minutes from its first statement to its gate: 155 s
FROM, TO = 8 * HOUR, 16 * HOUR  # `hours`: a liftoff between 08:00 and 16:00, by the Sun at the Site
EARLY = DAY                     # how long before `from` a flight stands ready
MOST = 3 * DAY                  # what one that goes first may cost those ahead of it, 1.9
PAUSE = 1                       # the program begins a firing a minute after the stand was let go, so that the player can come first
INSIDE = .7                     # share of the days that lie inside, if no climate is known
GONE = 10 ** 9


def days(job, hours, crew, table):
    own, shortest = table[job]
    return max(shortest, (own + hours) / crew)


def minutes(d): return math.ceil(d * DAY - 1e-6)


def nth(share=INSIDE):
    """How many days are needed so that nine flights in ten have left."""
    return max(1, math.ceil(math.log(.1) / math.log(1 - share)))


class Entry:
    """1.2. `units` are names, one for each test, or None with a `block` for each new unit of it."""
    def __init__(self, name, kind, place, parts=None, units=None, block=None, program=False, first=0, last=None, times=1, gap=0, hours=0):
        self.name, self.kind, self.place, self.parts, self.block = name, kind, place, parts or {}, block
        self.each = units is None; self.units = list(units or []); self.program, self.first, self.last, self.gap, self.hours = program, first, last, gap, hours
        self.times = GONE if self.each and kind != 'build' else times
        self.state, self.held = 'waiting', ''; self.called = False                 # called: the player's starting Commit stands in the line of the stand
        self.done = self.scrubs = 0; self.unit = None; self.at = {}; self.tests = []; self.had = set()


class Agency:
    def __init__(self, entries=(), now=0, crews=None, weather=None, waits=None, happens=None):
        self.now = now; self.crews = dict(crews or CREWS)
        self.queue = {c: [] for c in self.crews}                                   # booked jobs: [stay, job, minutes, end or None]
        self.line = {'pad': [], 'stand': [], 'assembly': []}                       # entries in their order
        self.on = {'pad': None, 'stand': None}                                     # who has the place: {'entry', 'at', 'todo'}
        self.free = {'pad': now, 'stand': now}
        self.entries = []; self.units = {}; self.blocks = {}                       # unit -> minute from which it is there, None while nobody has built it, GONE if lost
        self.weather = weather or (lambda t, minute: True)                         # is the forecast for a liftoff at this minute inside?
        self.waits = waits or (lambda t: 0); self.slow = waits is not None         # how long the player waits with what is theirs
        self.happens = happens or (lambda t: None)                                 # 'no go', 'stopped' by hand, 'shutdown', 'burned', 'exploded', 'broken', or nothing
        self.guess = False; self.sit = 0; self.limit = None                        # guess: this is a forecast. sit: the player does nothing before this minute. limit: when a window is out of reach because they do nothing, 1.10
        for t in entries: self.add(t)

    def add(self, t):
        self.entries.append(t); self.line[t.place].append(t)
        for u in t.units:
            self.units.setdefault(u, None if t.kind == 'build' else 0)
            if t.kind == 'build': self.blocks.setdefault(u, t.block)
        return t

    # ------------------------------------------------------------ jobs
    def length(self, t, job, full=False): return minutes(days(job, (dict(t.parts, **FULL) if full else t.parts).get(job, 0), self.crews[t.place], TABLE[t.place]))
    def before(self, t): return ['mount'] * (t.kind == 'flight' or 'mount' in t.parts) + ['check_out', 'load'] + ['count'] * (t.kind == 'firing')
    def behind(self, t, what=None):
        """The jobs after a test, 3.4 and BEN 5.7."""
        if t.kind == 'flight': return ['make_safe', 'read_data', 'rebuild' if what == 'exploded' else 'restore']
        return ['make_safe', 'read_data', 'inspect'] + {'broken': ['repair'], 'exploded': ['rebuild']}.get(what, ['refit'])
    def lead(self, t): return sum(self.length(t, j) for j in self.before(t))
    def tail(self, t): return sum(self.length(t, j) for j in self.behind(t))

    def book(self, stay, *jobs, full=False):
        t = stay['entry']
        for j in jobs: stay['todo'].append(j); self.queue[t.place].append([stay, j, self.length(t, j, full), None])

    # ------------------------------------------------------------ 1.9 and 1.10: from when could it begin?
    def next_unit(self, t):
        if not t.each: return t.units[0] if t.units else None
        taken = {u for x in self.entries if x is not t and x.kind == t.kind and x.state != 'struck' for u in list(x.units) + list(x.had)}
        return next((u for u, b in self.blocks.items() if b == t.block and u not in t.had and u not in taken and self.units[u] != GONE), None)

    def built(self, u):
        """When the assembly building has it: from its own line, or None if nobody builds it."""
        if self.units.get(u, 0) is not None: return self.units.get(u, 0)
        at = self.now
        for stay, _, long, end in self.queue['assembly']:
            at = end if end is not None else at + long
            if u in stay['entry'].units: return at
        for b in self.line['assembly']:
            if b.state == 'waiting':
                at += minutes(b.hours / self.crews['assembly'])
                if u in b.units: return at
        return None

    def comes(self, t):
        """When its unit is there for it. A flight's also has to come back from a firing that is still booked for it."""
        u = self.next_unit(t)
        if u is None: return None
        at = self.built(u)
        if at is None or at == GONE or t.kind != 'flight': return None if at == GONE else at
        stay = self.on['stand']
        if stay and stay['unit'] == u:
            left = 0
            if stay['entry'].held and stay['entry'].at is stay['at']: return None          # nobody knows when it goes on
            if stay['entry'].state in ('getting ready', 'ready') and stay['entry'].at is stay['at']: left = FIRE + self.tail(stay['entry'])
            if stay['entry'].state == 'under way' and 'ends' not in stay['at']: left = stay['until'] - self.now + self.tail(stay['entry'])
            for s, _, long, end in self.queue['stand']:
                if s is stay: left += (end - self.now) if end is not None else long
            return max(at, self.now + left)
        for f in self.line['stand']:
            if f.state == 'waiting' and self.next_unit(f) == u:
                c = self.date(f)
                return None if c is None else max(c, self.now) + self.lead(f) + FIRE + self.tail(f)
        return at

    def earliest(self, t): return max(t.first, t.at.get('last start', -GONE) + t.gap)

    def after_window(self, t): return self.earliest(t) - self.lead(t) - (EARLY if t.kind == 'flight' else 0)

    def date(self, t):
        """From when could it begin, if its turn came at once? None if nobody knows: then it holds nobody up."""
        if t.held or (t.kind == 'firing' and not t.program and not t.called): return None
        c = self.comes(t); return None if c is None else max(c, self.after_window(t))

    def able(self, t):
        """May it begin now, but for the others in line? In a forecast the player starts a firing as soon as they can."""
        if t.held or t.state != 'waiting': return False
        c = self.comes(t)
        if c is None or max(c, self.after_window(t)) > self.now: return False
        if t.kind == 'flight': return True
        if t.program: return self.now >= self.free['stand'] + PAUSE
        if t.called: return True
        could = t.at.setdefault('could', self.now); return self.now >= max(could + self.waits(t), self.sit)

    def takes(self, t):
        """Until when the place is taken if this one begins now: for a flight, until its late date."""
        ready = self.now + self.lead(t)
        if t.kind == 'firing': return ready + FIRE + self.tail(t)
        return self.liftoff(t, ready) + (nth() - 1) * DAY * t.program + self.tail(t)

    def turn(self, place):
        """The next that may begin at a place, or None."""
        line = [t for t in self.line[place] if t.state == 'waiting']
        for i, t in enumerate(line):
            if not self.able(t): continue
            if t.last is not None and self.starts(t, self.now) > t.last: t.held = 'window'; continue
            ahead = [(a, self.date(a)) for a in line[:i]]; ahead = [(a, c) for a, c in ahead if c is not None]
            if not ahead: return t
            if (t.kind == 'firing' or t.program) and all(self.takes(t) <= c + (MOST if a.last is None else 0) for a, c in ahead): return t
        return None

    # ------------------------------------------------------------ the rules, one after another, until nothing changes
    def step(self):
        moved = False
        for crew, q in self.queue.items():                                         # a crew does one job at a time
            if q and q[0][3] is not None and q[0][3] <= self.now: stay, j, _, _ = q.pop(0); stay['todo'].remove(j); self.over(stay, j); moved = True
            if q and q[0][3] is None: q[0][3] = self.now + q[0][2]; moved = True
        for place in ('pad', 'stand'):
            if self.on[place]: moved |= bool(self.drive(self.on[place]))
            else:
                t = self.turn(place)
                if t: self.begin(t); moved = True
        b = [t for t in self.line['assembly'] if t.state == 'waiting']
        if b and not self.queue['assembly']:
            t = b[0]; t.state = 'under way'; t.at['begins'] = self.now
            self.queue['assembly'].append([{'entry': t, 'at': t.at, 'todo': ['build'], 'unit': t.units[0]}, 'build', minutes(t.hours / self.crews['assembly']), None]); moved = True
        return moved

    def begin(self, t):
        u = self.next_unit(t); at = {'begins': self.now, 'last start': t.at.get('last start', -GONE)}; t.at = at; t.state = 'getting ready'; t.called = False; t.unit = u
        stay = {'entry': t, 'at': at, 'todo': [], 'unit': u}; self.on[t.place] = stay; self.book(stay, *self.before(t))

    def over(self, stay, job):
        t, at = stay['entry'], stay['at']
        if t.kind == 'build': t.state = 'ended'; at['ends'] = self.now; self.units[t.units[0]] = self.now; return
        if stay['todo'] or t.at is at and t.state == 'under way': return
        if t.state == 'getting ready' and t.at is at and not stay.get('leaves'): t.state = 'ready'; at.setdefault('ready', self.now); return
        self.on[t.place] = None; self.free[t.place] = self.now; at['free'] = self.now   # the last job behind a test: the place is let go
        if stay.get('leaves') == 'struck': self.units[stay['unit']] = self.now

    def liftoff(self, t, ready):
        """The first liftoff that `hours` and the window allow: a full hour from 08:00 to 16:00, or the first moment of the window."""
        s = ready + COUNT; first = self.earliest(t)
        if s <= first and FROM <= first % DAY <= TO: return first
        s = math.ceil(max(s, first) / HOUR) * HOUR
        return s - s % DAY + FROM + (DAY if s % DAY > TO else 0) if not FROM <= s % DAY <= TO else s

    def starts(self, t, begin):
        """When it fires or lifts off if its first job begins at this minute."""
        ready = begin + self.lead(t); return ready if t.kind == 'firing' else self.liftoff(t, ready)

    def drive(self, stay):
        t, at = stay['entry'], stay['at']
        if t.at is not at or stay.get('leaves'): return False
        if t.state == 'ready' and t.kind == 'firing' and not t.held: t.state = 'under way'; at['fires'] = at['last start'] = self.now; stay['until'] = self.now + FIRE; return True
        if t.state == 'ready' and not t.held:
            if 'look' not in stay:
                if not t.program and not t.called:                                 # it needs the player's Commit, which fixes the hour
                    if 'commit' not in stay: stay['commit'] = max(self.now + self.waits(t), self.sit)
                    if stay['commit'] > self.now: return False
                stay['look'] = self.liftoff(t, self.now); return True
            if stay['look'] - COUNT > self.now: return False
            if t.last is not None and stay['look'] > t.last: t.held = 'window'; del stay['look']; return True
            if t.program and not self.weather(t, stay['look']): stay['look'] = self.liftoff(t, stay['look'] + 1 - COUNT); return True
            t.state = 'under way'; at['count'] = self.now; stay['until'] = stay['look']; return True
        if t.state == 'under way' and 'ends' not in at and stay['until'] <= self.now:
            what = self.happens(t)
            if t.kind == 'flight' and 'fires' not in at and what not in STAYS:   # it has left, and the pad's own jobs begin
                at['fires'] = at['last start'] = self.now; self.book(stay, *self.behind(t, what)); stay['until'] = self.now + FLIGHT; stay['tail'] = True; return True
            self.ended(stay, what); return True
        return False

    def ended(self, stay, what):
        t, at = stay['entry'], stay['at']
        if what in STAYS and t.kind == 'flight':                                   # it stays on its pad, 1.12 and 3.4
            t.state = 'getting ready'; t.called = False; del stay['look'], at['count'], at['ready']; stay.pop('commit', 0); self.book(stay, *STAYS[what], full=True)
            t.scrubs = t.scrubs + 1 if what == 'no go' else 0
            if what == 'burned': self.lose(stay['unit']); t.held = 'unit lost'     # its engine burned through as it started: somebody has to name another
            elif t.program and (what != 'no go' or t.scrubs >= 3): t.held = {'no go': 'three no goes'}.get(what, what)
            return
        if what in ('no go', 'stopped'):                                           # on a stand: made safe, and the stand is let go
            t.state = 'waiting'; t.held = what if t.program else ''; t.at = {}; stay['leaves'] = what; self.book(stay, 'make_safe'); return
        at['ends'] = self.now; stay['leaves'] = 'done'
        if t.kind == 'firing': self.book(stay, *self.behind(t, what))
        t.done += 1; t.scrubs = 0; t.tests.append(at)
        if t.kind == 'flight' or what: self.lose(stay['unit'])
        if not t.each: t.units.pop(0)
        else: t.had.add(stay['unit'])
        if t.done < t.times: t.state = 'waiting'; t.at = {'last start': at['last start']}
        else: t.state = 'ended'

    def lose(self, u):
        self.units[u] = GONE
        for x in self.entries:
            if x.state == 'waiting' and x.units and x.units[0] == u and x.kind != 'build' and (self.on[x.place] is None or self.on[x.place]['unit'] != u or self.on[x.place]['entry'] is not x): x.held = 'unit lost'

    # ------------------------------------------------------------ what the player does
    def call(self, t):
        """The starting Commit on a stand goes in front of everything that hasn't begun."""
        t.called = True; self.line['stand'].remove(t); i = next((i for i, x in enumerate(self.line['stand']) if x.state == 'waiting'), len(self.line['stand'])); self.line['stand'].insert(i, t)

    def go_first(self, t, before): line = self.line[t.place]; line.remove(t); line.insert(line.index(before), t)

    def go_on(self, t, unit=None):
        """The counting of no goes begins anew. With another unit the lost one is taken down first."""
        t.held = ''; t.scrubs = 0
        if unit:
            t.units[0] = unit; self.units.setdefault(unit, 0); stay = self.on[t.place]
            if stay and stay['entry'] is t and stay['at'] is t.at: stay['unit'] = t.unit = unit; t.state = 'getting ready'; t.at.pop('ready', 0); self.book(stay, 'clear', *self.before(t))

    def strike(self, t):
        stay = self.on.get(t.place)
        if t.kind == 'build' and t.state == 'under way': self.queue['assembly'].pop(0); self.lose(t.units[0])
        elif stay and stay['entry'] is t and t.state in ('getting ready', 'ready'):
            q = self.queue[t.place]; q[:] = [j for j in q if j[0] is not stay or j[3] is not None]; stay['todo'] = [j[1] for j in q if j[0] is stay]; stay['leaves'] = 'struck'
            if t.kind == 'flight': self.book(stay, 'clear')
            elif not stay['todo']: self.on[t.place] = None; self.free[t.place] = self.now
        t.state = 'struck'

    # ------------------------------------------------------------ the clock
    def next_time(self):
        at = [q[0][3] for q in self.queue.values() if q and q[0][3] is not None]
        for p, stay in self.on.items():
            if stay and 'until' in stay and 'ends' not in stay['at']: at.append(stay['until'])
            if stay and stay['entry'].state == 'ready' and not stay['entry'].held: at += [stay['look'] - COUNT] if 'look' in stay else [stay['commit']] if 'commit' in stay else []
            for t in self.line[p]:
                if t.state != 'waiting' or t.held: continue
                c = self.comes(t)
                if c is not None: at.append(max(c, self.after_window(t)))
                if 'could' in t.at: at.append(max(t.at['could'] + self.waits(t), self.sit))
        at.append(self.free['stand'] + PAUSE); at.append(self.limit or 0)
        at = [a for a in at if a > self.now]; return min(at) if at else None

    def run(self, until=10 ** 8):
        """Plays on. A World looks at its windows when something has ended (1.10), a forecast doesn't."""
        while True:
            n = 0; ended = sum(len(t.tests) + t.scrubs + (t.state == 'struck') for t in self.entries)
            while self.step():
                n += 1
                if n > 1000: raise RuntimeError('the rules turn in a circle')
            if not self.guess and (self.now == self.limit or ended != sum(len(t.tests) + t.scrubs + (t.state == 'struck') for t in self.entries)): self.look()
            t = self.next_time()
            if t is None or t > until: self.now = max(self.now, until if until < 10 ** 8 else self.now); return self
            self.now = t

    # ------------------------------------------------------------ 1.7: the forecast is these same rules, played ahead on a copy
    def ahead(self, late=False, held=(), sit=0):
        w, s, h = self.weather, self.waits, self.happens; self.weather = self.waits = self.happens = None; a = copy.deepcopy(self); self.weather, self.waits, self.happens = w, s, h
        a.guess = True; a.sit = max(self.now, sit); a.limit = None; a.waits = lambda t: 0; a.happens = lambda t: None; seen = {}
        for stay in a.on.values():
            if stay and 'commit' in stay and 'look' not in stay: stay['commit'] = a.sit
        for t in a.entries:
            if t.held == 'window': t.held = ''
            if t.name in held: t.held = 'window'
            if t.each: t.times = t.done + 12

        def day(t, minute):                                                        # the first day, or the n-th
            if not late: return True
            d = seen.setdefault((t.name, t.done), [])
            if minute // DAY not in d: d.append(minute // DAY)
            return len(d) >= nth()
        a.weather = day; a.run()
        for p, stay in self.on.items():                                            # behind a test that is held on its place nobody has a date: only a window that is out of reach whatever happens holds them
            if stay and a.named(stay['entry'].name).held and stay['entry'].at is stay['at'] and not stay.get('leaves'):
                for t in a.line[p]:
                    if t.state == 'waiting' and not t.held and t.last is not None and self.starts(self.named(t.name), a.sit) > t.last: t.held = 'window'
        return a

    def windows(self, sit=0):
        """1.10, rule 4: the entries that can't leave inside their window, found one after another."""
        held = []
        while True:
            a = self.ahead(held=held, sit=sit); late = [t for t in a.entries if t.name not in held and t.held == 'window']
            if not late: return held
            held.append(min(late, key=lambda t: t.last).name)

    def look(self):
        """Holds and frees by the window. Only a World does this, at the moments of 1.7."""
        self.limit = None
        if not any(t.last is not None for t in self.entries): return
        held = self.windows()
        for t in self.entries:
            if t.name in held: t.held = t.held or 'window'
            elif t.held == 'window': t.held = ''
        if self.slow or any(x and x['entry'].held for x in self.on.values()): self.limit = self.last_call(set(held))

    def last_call(self, held):
        """1.10: the first minute at which one more window is out of reach if the player does nothing before it, found by halving."""
        ends = [t.last for t in self.entries if t.last is not None and t.name not in held and t.state in ('waiting', 'getting ready', 'ready')]
        low, high = self.now, max(ends, default=self.now) + 1
        if not ends or set(self.windows(high)) <= held: return None
        while high - low > 1:
            mid = (low + high) // 2
            if set(self.windows(mid)) <= held: low = mid
            else: high = mid
        return high

    def forecast(self, late=False):
        """The dates of each entry's next test, and of those behind it."""
        a = self.ahead(late, self.windows()); return {t.name: (t.tests + [t.at])[len(self.named(t.name).tests)] for t in a.entries}

    def named(self, name): return next(t for t in self.entries if t.name == name)


def d(minute): return minute / DAY


# ---------------------------------------------------------------- 3.3: what a flight costs
def bill(parts, table, crew, jobs):
    rows = [(j, table[j][0], parts.get(j, 0), days(j, parts.get(j, 0), crew, table)) for j in jobs]
    return rows, sum(r[1] + r[2] for r in rows), sum(r[3] for r in rows)


def flight(name, unit=None, parts=HOP, **kw): return Entry(name, 'flight', 'pad', parts, [unit or name], **kw)
def firing(name, unit=None, **kw): return Entry(name, 'firing', 'stand', FINCH, [unit or name], **kw)
def build(unit, hours, block=None): return Entry(f'build {unit}', 'build', 'assembly', units=[unit], hours=hours, block=block)


def pad_numbers():
    print('The pad, 3.2 and 3.3')
    jobs = ['make_safe', 'read_data', 'restore', 'mount', 'check_out', 'load']
    for name, parts in (('base.first-hop', HOP), ('base.sounding-rocket', SOUNDING)):
        rows, hours, dd = bill(parts, PAD, CREWS['pad'], jobs); print(f'  {name}')
        for r in rows: print(f'    {r[0]:10s} Site {r[1]:5d} h  parts {r[2]:4d} h  {r[3]:5.2f} days')
        print(f'    together {hours} h, {dd:.2f} days')
    least = bill(HOP, PAD, 1e9, jobs)[2]
    a = Agency([flight('1', program=True, first=20 * DAY + FROM), flight('2', program=True)]).run(); between = d(a.entries[1].at['fires'] - a.entries[0].at['fires'])
    check('from one liftoff at 08:00 to the next', between == 28, f'{between:.2f} days, SIM 11 has 28')
    check('with any number of people', 12 <= least <= 13.5, f'{least:.1f} days, the shortest on record is 13')
    s = days('make_safe', FULL['make_safe'], 320, PAD) + days('load', HOP['load'], 320, PAD); check('a no go after filling closes the pad', abs(s - 2) < .01, f'{s:.2f} days, SIM 11 has 2')
    e = days('make_safe', 0, 320, PAD) + days('read_data', 108, 320, PAD) + days('rebuild', 0, 320, PAD) + sum(days(j, HOP[j], 320, PAD) for j in ('mount', 'check_out', 'load'))
    check('after an explosion on the pad', 55 <= e <= 65, f'{e:.1f} days to the next liftoff, 61 at a pad of 1957')
    e = sum(days(j, dict(HOP, **FULL).get(j, 0), 320, PAD) for j in ('make_safe', 'read_data', 'inspect', 'refit', 'check_out', 'load')); print(f'  after a shutdown on the pad: {e:.1f} days until it is ready again.  Taking it down (clear): {days("clear", 0, 320, PAD):.2f} days')
    print('  people on the pad, days from liftoff to ready'); print('   ', '  '.join(f'{n}: {bill(HOP, PAD, n * 8., jobs)[2]:.1f}' for n in (30, 40, 60, 80, 120, 200)))
    print('  to build, 320 h in a day:', ', '.join(f'{n} {h} h, {h / 320:.1f} days' for n, h in BUILD.items()))
    rate = 30 / (28 + 2 * .3 / .7); print(f'  one pad, three counts in ten without a liftoff: {rate:.2f} flights in 30 days (SIM 11 has 1.04)')
    print('  how long Run Ahead takes, 2.5: ', ', '.join(f'{n} days {min(8., max(2., 2 + 1.5 * math.log10(n))):.1f} s' for n in (1, 28, 365, 3650)))
    rows, h, dd = bill(FINCH, STAND, CREWS['stand'], ['check_out', 'load', 'count', 'make_safe', 'read_data', 'inspect', 'refit']); check('a firing costs what BEN 5.7 says', 724 <= h <= 730 and 5 <= dd <= 5.2, f'{h} h, {dd:.2f} days')


# ---------------------------------------------------------------- 4.2: schedules worked out by hand
def at(day, hour=0, minute=0): return day * DAY + hour * HOUR + minute


def by_hand():
    """Nothing here was printed by this file first. A flight of base.first-hop takes 17.5 days to be ready and 10 behind it, a firing 2.6 and 2.5."""
    print('Schedules worked out by hand, 4.2')

    def case(name, entries, want, prepare=None, **kw):
        a = Agency(entries, **kw)
        if prepare: prepare(a)
        a.look(); f = a.forecast() if not kw else None; a.run()
        got = {(n, i, k): (a.named(n).tests + [a.named(n).at])[i].get(k) for n, i, k in want}
        ok = got == want and (f is None or all(f[n].get(k) == v for (n, i, k), v in want.items() if i == 0 and k in f[n]))
        check(name, ok, '' if ok else str({k: (d(v) if v else v, d(want[k]) if want[k] else None) for k, v in got.items() if v != want[k]})); return a
    P = dict(program=True)
    case('1  one flight', [flight('A', **P)], {('A', 0, 'ready'): at(17, 12), ('A', 0, 'fires'): at(17, 13), ('A', 0, 'ends'): at(17, 13, 17), ('A', 0, 'free'): at(27, 13)})
    case('2  two flights', [flight('A', **P), flight('B', **P)], {('B', 0, 'begins'): at(27, 13), ('B', 0, 'fires'): at(45, 8)})
    first = lambda t: 'no go' if t.scrubs == 0 and t.done == 0 else None
    case('3  the first count ends in a no go', [flight('A', **P)], {('A', 0, 'ready'): at(19, 13), ('A', 0, 'fires'): at(19, 14)}, happens=first)
    case('4  day 17 is outside', [flight('A', **P)], {('A', 0, 'fires'): at(18, 8)}, weather=lambda t, m: m // DAY != 17)
    a = case('5  a window that ends on day 10', [flight('A', last=at(10), **P), flight('B', **P)], {('A', 0, 'begins'): None, ('B', 0, 'fires'): at(17, 13)}); check('   and A is held', a.named('A').held == 'window')
    case('6  not before day 30, 12:00', [flight('A', first=at(30, 12), **P)], {('A', 0, 'begins'): at(12), ('A', 0, 'ready'): at(29, 12), ('A', 0, 'fires'): at(30, 12)})
    late = lambda day: (lambda a: a.units.__setitem__('A', at(day)))
    case("7  A's unit comes on day 20: B would cost it 8 days", [flight('A', **P), flight('B', **P)], {('A', 0, 'begins'): at(20), ('A', 0, 'fires'): at(37, 13), ('B', 0, 'fires'): at(65, 8)}, late(20))
    case("8  A's unit comes on day 26: B may go first", [flight('A', **P), flight('B', **P)], {('B', 0, 'fires'): at(17, 13), ('A', 0, 'begins'): at(27, 13), ('A', 0, 'fires'): at(45, 8)}, late(26))
    case('9  the player lets B go first in 7', [flight('A', **P), flight('B', **P)], {('B', 0, 'fires'): at(17, 13), ('A', 0, 'fires'): at(45, 8)}, lambda a: (late(20)(a), a.go_first(a.named('B'), a.named('A'))))
    case('10 two units of one entry, 40 days apart', [Entry('A', 'flight', 'pad', HOP, ['1', '2'], times=2, gap=40 * DAY, **P)], {('A', 0, 'fires'): at(17, 13), ('A', 1, 'begins'): at(39, 1), ('A', 1, 'fires'): at(57, 13)})
    case('11 the player starts firing 1 three days late, and firing 2 is handed over', [firing('1'), firing('2', **P)], {('2', 0, 'begins'): 1, ('2', 0, 'fires'): at(2, 14, 25), ('2', 0, 'free'): at(5, 2, 29), ('1', 0, 'begins'): at(5, 2, 29)}, waits=lambda t: 3 * DAY)
    case('12 the same, and the player starts it at once', [firing('1'), firing('2', **P)], {('1', 0, 'begins'): 0, ('1', 0, 'fires'): at(2, 14, 24), ('1', 0, 'free'): at(5, 2, 28), ('2', 0, 'begins'): at(5, 2, 29)})
    case('13 a flight waits until its engine has been fired', [flight('A', 'u', **P), Entry('F', 'firing', 'stand', dict(FINCH, mount=120), ['u'], **P)], {('F', 0, 'begins'): 1, ('F', 0, 'free'): at(6, 2, 29), ('A', 0, 'begins'): at(6, 2, 29), ('A', 0, 'fires'): at(23, 15)})
    case('14 80 people on the pad', [flight('A', **P), flight('B', **P)], {('A', 0, 'fires'): at(9, 8), ('A', 0, 'free'): at(15, 2), ('B', 0, 'fires'): at(24, 9)}, lambda a: a.crews.__setitem__('pad', 640.))
    a = Agency([flight('A', **P), flight('B', **P)]).run(until=at(5)); a.strike(a.named('A')); a.run(); check('15 A is struck on day 5, while it is set on the pad', a.named('B').at['begins'] == at(11, 6), f"B begins on day {d(a.named('B').at['begins']):.2f}")

    def last_call(name, a, before, day):                                           # held at this minute and not one sooner
        a.look(); a.run(until=before); ok = a.named('A').held != ''; a.run(until=day - 1); free = a.named('B').held == ''; a.run(until=day); check(name, ok == (before > at(20)) and free and a.named('B').held == 'window')
    last_call('16 the player never starts A, and B behind it has a window to day 60', Agency([flight('A'), flight('B', last=at(60), **P)], waits=lambda t: GONE), at(20), at(31, 15, 31))
    last_call('17 A has been held on the pad after three no goes, and B behind it has the same window', Agency([flight('A', **P), flight('B', last=at(60), **P)], happens=lambda t: 'no go' if t.name == 'A' else None), at(21, 15), at(42, 3, 31))


# ---------------------------------------------------------------- 4.1: the session of the Handover
EAST = -80.56                   # degrees of the Site, for the hours of its day
MONTHS = (('March', 31), ('April', 30), ('May', 31), ('June', 30), ('July', 31), ('August', 31))


def date(m):
    """Day 0 begins on 1 March 1960 by the Sun at the Site. Shown in UTC, as everywhere in the game, on the nearest minute."""
    m = round(m - EAST / 15 * HOUR); day, rest = divmod(m, DAY)
    for name, n in MONTHS:
        if day < n: return f'{day + 1} {name}, {rest // 60:02d}:{rest % 60:02d}'
        day -= n
    return f'day {m / DAY:.1f}'


def session(three=False, **kw):
    """First hop 1 has just come down. Two more stand in the assembly building, and nobody has handed anything over. three: First hop 3 is handed over already."""
    now = 8 * HOUR + FLIGHT; a = Agency(now=now, **kw); one = a.add(flight('First hop 1')); one.state = 'ended'; one.done = 1; at = {'fires': 8 * HOUR, 'ends': now, 'last start': 8 * HOUR}; one.at = at; one.tests = [at]; one.units = []
    stay = {'entry': one, 'at': at, 'todo': [], 'unit': 'First hop 1', 'leaves': 'done'}; a.on['pad'] = stay; a.book(stay, *a.behind(one)); a.queue['pad'][0][3] = 8 * HOUR + a.queue['pad'][0][2]
    for n in (2, 3): a.add(flight(f'First hop {n}', program=three and n == 3))
    return a


def show(f, names=None):
    for n, t in f.items():
        if not names or n in names: print('    ' + n.ljust(13) + '  '.join(f'{k} {date(v)}' for k, v in t.items() if k in ('begins', 'ready', 'fires', 'ends', 'free')))


def stops(a):
    """2.4: what the forecast knows of the stops ahead."""
    out = []; f = a.ahead(held=a.windows()); taken = {u for e in a.entries + f.entries if e.kind != 'build' for u in list(e.units) + list(e.had) + [e.unit]}
    for t in f.entries:
        tests = {id(x): x for x in t.tests + [t.at] if 'begins' in x or 'fires' in x}.values()
        for x in tests:
            if t.kind == 'build':
                if t.units[0] not in taken: out.append((x['ends'], f'{t.units[0]} is finished'))
                continue
            if not t.program and t.kind == 'flight' and 'ready' in x: out += [(x['ready'], f'{t.name} is ready on its pad'), (x['fires'] - COUNT, f'{t.name} begins its count'), (x['fires'], f'{t.name} asks for its go')]
            if not t.program and t.kind == 'firing' and 'ready' in x: out += [(x['begins'], f'{t.name} can be started')] * (not a.named(t.name).called and a.named(t.name).state == 'waiting') + [(x['ready'], f'{t.name} begins'), (x['ready'] + GATE, f'{t.name} asks for its go')]
            if 'free' in x and not any(y.get('begins', -1) >= x['free'] for e in f.entries if e.place == t.place for y in e.tests + [e.at]): out.append((x['free'], f'the {t.place} is free'))
    return sorted(set(o for o in out if o[0] > a.now))


def the_session():
    print('The session of the Handover, 4.1')
    a = session(); a.run(until=a.now); f = a.forecast(); print('  as it begins'); show(f); two = f['First hop 2']
    print('  the next stops of Run Ahead'); [print(f'    {date(m):18s} {w}') for m, w in stops(a)]
    check('28 days from liftoff to liftoff', two['fires'] - f['First hop 1']['fires'] == 28 * DAY)
    a.run(until=two['ends'] + 1); a.named('First hop 3').program = True; a.add(build('Engine 9', 6447)); a.run(until=a.now)
    f = a.forecast(); late = a.forecast(late=True); print('  First hop 2 is down, First hop 3 is handed over, Engine 9 is ordered'); show(f, ['First hop 3', 'build Engine 9']); print('    its last day   ' + date(late['First hop 3']['fires']))
    s = stops(a); print('  the next stops of Run Ahead'); [print(f'    {date(m):18s} {w}') for m, w in s]
    check('the flight that was handed over is no stop', not any('First hop 3' in w for _, w in s)); check('the engine is', s[0][1] == 'Engine 9 is finished')
    a.run(until=s[0][0] + 1); b = a.add(Entry('Firing 12', 'firing', 'stand', dict(FINCH, mount=120), ['Engine 9'])); a.call(b); a.run(until=a.now); f = a.forecast(); print('  Engine 9 is finished, and the player starts its firing'); show(f, ['Firing 12', 'First hop 3'])
    s = stops(a); [print(f'    {date(m):18s} {w}') for m, w in s]
    check('the fire comes before First hop 3 leaves', f['Firing 12']['fires'] < f['First hop 3']['fires'], f"{d(f['First hop 3']['fires'] - f['Firing 12']['fires']):.1f} days between")
    g = copy.deepcopy(f); a.run(); check('the deed follows the forecast', all(a.named(n).at.get(k) == g[n].get(k) for n in g for k in ('begins', 'fires', 'ends', 'free')))


# ---------------------------------------------------------------- the rules on many schedules
def some(r):
    """Two to seven tests, with everything that an entry may hold."""
    a = Agency(); n = r.randint(2, 7)
    for i in range(n):
        u = f'u{i}'; new = r.random() < .5; place = r.choice(('pad', 'stand', 'both')); first = r.choice((0, 0, 0, r.randint(5, 120) * DAY + r.randint(8, 16) * HOUR)); last = first + r.randint(20, 90) * DAY if r.random() < .2 else None
        if new: a.add(build(u, r.choice((1500, 5000, 9000, 24000))))
        if place != 'pad': a.add(firing(f'fire {u}', u, program=r.random() < .6, first=first if place == 'stand' else 0))
        if place != 'stand':
            k = r.choice((1, 1, 1, 2)); us = [u] + [f'{u}b'] * (k - 1)
            a.add(Entry(f'fly {u}', 'flight', 'pad', r.choice((HOP, SOUNDING)), us, program=r.random() < .6, first=first, last=last, times=k, gap=r.choice((0, 50 * DAY))))
    return a


def many():
    print('Two hundred schedules drawn by chance')
    same = passed = overtakes = held = twice = 0; worst = 0; wrong = []
    for seed in range(200):
        r = random.Random(seed); a = some(r); a.look(); f = a.forecast(); b = copy.deepcopy(a); b.run(); held += any(t.held for t in a.entries); twice += any(t.times > 1 for t in a.entries)
        ok = all(f[t.name].get(k) == (t.tests + [t.at])[0].get(k) for t in b.entries for k in ('begins', 'ready', 'fires', 'ends', 'free')); same += ok; wrong += [seed] * (not ok)
        first_here = 0
        for place in ('pad', 'stand'):                                             # the rule of the line: take the ones behind away, and nobody ahead is more than three days earlier
            line = a.line[place]
            for i, t in enumerate(line):
                if t.held or 'begins' not in f[t.name] or t.kind == 'firing' and not t.program: continue
                if any(x.kind == 'firing' and not x.program and x.units == t.units[:1] for x in a.entries): continue        # it waits for the player's firing, and has no date
                c = some(random.Random(seed)); c.look()
                for p in ('pad', 'stand'):
                    if p == place: gone = [x for x in c.line[p] if x.name not in [y.name for y in line[:i + 1]]]
                    else: gone = [x for x in c.line[p] if p == 'pad']
                    for x in gone: c.line[p].remove(x); c.entries.remove(x)
                g = c.forecast()[t.name]
                if 'begins' in g and place == 'pad' or place == 'stand': passed += 1; worst = max(worst, f[t.name]['begins'] - g['begins'])
            order = [f[t.name].get('begins', 0) for t in line]; first_here |= any(y < x for x, y in zip(order, order[1:]))
        overtakes += first_here
    check('the forecast is what then happens, to the minute', same == 200, f'{same} of 200, {held} with a window that can not be met, {twice} with two units in one entry {wrong[:5] or ""}')
    check('nobody is made later by more than 3 days by those behind them', worst <= MOST, f'{passed} places in line, somebody goes first in {overtakes} of the 200, at most {d(worst):.2f} days')
    n = 0
    for seed in range(200):                                                        # with real weather, nine in ten inside the band
        r = random.Random(1000 + seed); w = {}; a = Agency([flight('x', program=True)]); l = a.forecast(late=True)['x']
        a.weather = lambda t, m: w.setdefault(m // DAY, r.random() < INSIDE); a.run(); n += a.entries[0].at['fires'] <= l['fires']
    check('nine flights in ten leave inside the span', .86 <= n / 200 <= .97, f'{n / 2:.1f}%, the span is {nth()} days wide')


def causes():
    print('What moves a date, 1.8: how much later First hop 3 leaves')
    f = session(True).forecast()['First hop 3']['fires']

    def after(name, low, high, change=lambda a: None, **kw):
        a = session(True, **kw); change(a); a.look(); a.run(); t = a.named('First hop 3'); m = d(t.at['fires'] - f) if 'fires' in t.at else None
        check(name, m is not None and low <= m <= high, f'{m:.2f} days' if m is not None else t.held); return a
    two = lambda what: (lambda t: what if t.name == 'First hop 2' and t.scrubs == 0 and not t.held else None)
    after('nothing happens', 0, 0)
    after('player: First hop 2 is started five days later', 5, 5, waits=lambda t: 5 * DAY if t.name == 'First hop 2' else 0)
    after('no_go: First hop 2, with full tanks', 2, 2.2, happens=two('no go'))
    after('loss: First hop 2 exploded on the pad', 28, 35, happens=two('exploded'))
    after('weather: the first day is outside', 1, 1, weather=lambda t, x: x // DAY != f // DAY)
    after('unit: its own comes on day 70', 30, 32, lambda a: a.units.__setitem__('First hop 3', 70 * DAY))
    after('crew: twice as many people on the pad', -25, -20, lambda a: a.crews.__setitem__('pad', 640.))
    after('order: it goes ahead of First hop 2', -28, -28, lambda a: a.go_first(a.named('First hop 3'), a.named('First hop 2')))
    after('question: First hop 2 is held before it begins', -28, -28, lambda a: setattr(a.named('First hop 2'), 'held', 'question'))
    after('order: First hop 2 is struck before it begins', -28, -28, lambda a: a.strike(a.named('First hop 2')))
    a = session(True, weather=lambda t, x: False); a.named('First hop 3').last = f + 2 * DAY; a.look(); a.run(); check('a window that ends without a day inside holds it', a.named('First hop 3').held == 'window' and a.named('First hop 3').state == 'ready')
    a = session(True, happens=lambda t: 'no go' if t.name == 'First hop 3' else None).run(); t = a.named('First hop 3'); check('three no goes in a row hold it', t.held == 'three no goes' and t.scrubs == 3 and t.state == 'ready')
    a.go_on(t); a.run(); check('after Go on it takes three more', t.held == 'three no goes' and t.scrubs == 3)
    a = session(True, happens=lambda t: 'stopped' if t.name == 'First hop 3' else None).run(); t = a.named('First hop 3'); check('a count that somebody stops holds it at once', t.held == 'stopped' and t.scrubs == 0 and t.state == 'ready')
    a = session(True, happens=lambda t: 'burned' if t.name == 'First hop 3' and t.units == ['First hop 3'] else None).run(); t = a.named('First hop 3'); held = t.held == 'unit lost' and t.state == 'ready'; now = a.now
    a.go_on(t, 'Another'); a.run(); check('an engine that burns through as it starts holds it, and with another unit it leaves', held and t.state == 'ended', f"{d(now - f):.2f} days until the inspection is done, then {d(t.at['ready'] - now):.2f} until the next stands ready")
    a = session(True, happens=lambda t: 'shutdown' if t.name == 'First hop 3' and not t.done and not t.called else None).run(); t = a.named('First hop 3'); r = d(t.at['ready'] - f); check('a shutdown on the pad holds it', t.held == 'shutdown' and t.state == 'ready' and 14 <= r <= 15, f'it is ready again after {r:.1f} days')
    a.go_on(t); a.happens = lambda t: None; a.run(); check('and Go on lets it leave', t.state == 'ended', f"{d(t.at['fires'] - f):.2f} days later")
    a = Agency([firing('F', program=True), firing('G', program=True)], happens=lambda t: 'no go' if t.name == 'F' else None).run(); check('a no go on a stand holds the entry and lets the stand go', a.named('F').held == 'no go' and a.named('G').state == 'ended')
    a = Agency([firing('F', 'u', program=True), flight('A', 'u', program=True), firing('G', program=True)]); a.run(until=DAY); t = a.named('F'); t.held = 'question'; a.run(); check('a firing that is held while the crew gets it ready goes no further, and what needs its unit or its stand waits', t.state == 'ready' and 'fires' not in t.at and a.named('A').state == a.named('G').state == 'waiting')
    t.held = ''; a.run(); check('and it goes on when nothing holds it any more', all(x.state == 'ended' for x in a.entries))
    a = Agency([Entry('E', 'firing', 'stand', FINCH, block='b', program=True), build('e1', 5000, 'b'), build('e2', 5000, 'b'), flight('A', 'e1', program=True), flight('B', 'e2', program=True)], happens=lambda t: 'exploded' if t.kind == 'firing' and not t.done else None).run()
    check('the first unit of a series is lost: its flight is held, and the series goes on with the next', a.named('E').done == 2 and a.named('A').held == 'unit lost' and a.named('B').state == 'ended')


if __name__ == '__main__':
    pad_numbers(); by_hand(); the_session(); causes(); many()
    print(f"\n{len(bad)} checks don't hold: {', '.join(bad)}" if bad else '\nEvery check holds.')
    sys.exit(bool(bad))
