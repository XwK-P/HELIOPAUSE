#!/usr/bin/env python3
"""The numbers of the Crew document worked out once, and its tables against each other and against other documents.

Run it from anywhere: python3 docs/design/crew/checks/check_crew.py
A line that starts with FAIL is a mistake. Plain Python, no libraries.
"""
import math
import random
import re
import sys
from datetime import date, timedelta
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DOCS = HERE.parents[1]
TEXT = {p.name[:2]: p.read_text() for p in sorted(HERE.glob('0*.md'))}
ALL = '\n'.join(TEXT.values())
FAILS = 0


def check(name, good, note=''):
    global FAILS
    FAILS += not good
    print(('pass  ' if good else 'FAIL  ') + name + (f'  ({note})' if note else ''))


def rows(text, head):
    """The rows of the first table whose header line starts with `head`."""
    lines = text.splitlines()
    at = next(i for i, l in enumerate(lines) if l.startswith(head))
    out = []
    for line in lines[at + 2:]:
        if not line.startswith('|'):
            break
        out.append([c.strip() for c in line.strip().strip('|').split('|')])
    return out


def section(text, number):
    return re.search(rf'^## {re.escape(number)} .*?(?=^## |\Z)', text, re.S | re.M).group(0)


# ---- 1. people -----------------------------------------------------------------------------------------------------

traditions = [(row[i].strip('`'), row[i + 1]) for row in rows(TEXT['01'], '| Id | Order |') for i in (0, 2, 4)]
check('24 traditions, no two alike', len(traditions) == len({t for t, _ in traditions}) == 24)
check('four put the family name first', sum(o == 'family first' for _, o in traditions) == 4)

T, N, M = 24, 40, 40   # traditions, family names and given names in each, at the least


def name_of(order, controller, index):
    """The rule of 1.4. Returns tradition, number of the family name, number of the given name."""
    j = index // T
    f, g = j % N, (j + j // N) % M
    if controller:
        return order[(index + 12) % T], N - 1 - f, M - 1 - g
    return order[index % T], f, g


good = distinct = True
for seed in range(200):
    order = list(range(T))
    random.Random(seed).shuffle(order)
    pilots = [name_of(order, False, k) for k in range(480)]
    controllers = [name_of(order, True, p + 8 * h) for h in range(20) for p in range(7)]
    good &= all(len({t for t, _, _ in pilots[a:a + T]}) == T for a in range(480 - T))
    everyone = [(t, f) for t, f, _ in pilots + controllers]
    distinct &= len(everyone) == len(set(everyone))
check('24 pilots in a row come from 24 traditions', good)
check('480 pilots and 140 controllers share no family name', distinct)

signs = re.search(r'fixed list, because a voice has to say it:\n\n(.*?)\n', (DOCS / 'design/procedures/10-the-loop-and-the-checks.md').read_text()).group(1).strip('.').split(', ')
check('PAC has 20 call signs with 20 first letters', len(signs) == len({s[0] for s in signs}) == 20)


def pilots_by(year, seats=14, start=1959):
    """How many pilots have joined by a year, if 14 always fly. The mean of 200 draws."""
    total = 0
    for seed in range(200):
        r = random.Random(seed)
        for _ in range(seats):
            y = start
            while y <= year:
                total += 1
                y += 60 - r.randint(28, 38)
    return total / 200


first_two = next(y for y in range(1959, 2200) if pilots_by(y) > 20)
first_five = next(y for y in range(1959, 2300) if pilots_by(y) > 80)
check('the first "Two" comes after about 25 years, the first "Five" at the end of the next century',
      1981 <= first_two <= 1987 and 2080 < first_five < 2120, f'{first_two}, {first_five}')

marks = sum(2 ** n for n in range(1, 5)) * 6
check('180 marks', marks == 180, '30 patterns times 6 shapes')
steps = math.floor(12 * math.log2(255 / 85) / 3) + 1
paces = math.floor(math.log(190 / 110) / math.log(1.15)) + 1
check('28 voices, 22 of them for pilots', steps * paces == 28 and steps * paces - 6 == 22, f'{steps} pitches, {paces} paces')
positions = [r[1] for r in rows(TEXT['01'], '| No. | Position |')]
pac = (DOCS / 'design/procedures/10-the-loop-and-the-checks.md').read_text()
check('the positions are those of PAC 10.1, and HOME', all(f'| {p} |' in pac for p in positions[:6]) and positions[6] == 'HOME')

# ---- 2. training ---------------------------------------------------------------------------------------------------

kinds = {r[0].strip('`'): (int(r[3].split()[0]), int(r[4].replace(',', ''))) for r in rows(TEXT['02'], '| Training | For |')}
check('hours of a training are 6 people times 8 hours times its days', all(h == 48 * d for d, h in kinds.values()), str(kinds))
asked = date(1958, 12, 31)
basic = asked + timedelta(kinds['basic'][0])
hop = basic + timedelta(kinds['flight-short'][0])
orbit = hop + timedelta(kinds['flight-long'][0])
for day, what in ((basic, 'basic training ends'), (hop, 'qualified for the hop'), (orbit, 'qualified for the orbit')):
    words = f'| {day.day} {day:%B %Y} |'
    check(f'{what}: {words.strip("| ")}', words in TEXT['02'])
ladder = {r[0]: r for r in rows((DOCS / 'design/campaign/02-era-1-fire.md').read_text(), '| # | First |')}
check('the years of the reference campaign', [ladder[n][6] for n in ('10', '12', '13')] == ['1958', '1959', '1960'] and '1960' in ladder['14'][6])
check('ready before the year of the first crewed flight', orbit < date(1960, 1, 1), str(orbit))
check('basic and orbit training are 240 days', kinds['basic'][0] + kinds['flight-long'][0] == 240)
example = asked.replace(month=5, day=18)
check('the example of 1.2 adds up', example + timedelta(180) == date(1958, 11, 14), f'asked on {example}')
real = (date(1961, 1, 18) - date(1960, 3, 15)).days
check('the first cosmonauts: ten months from the first day to the choice of three', round(real / 30.4) == 10, f'{real} days')

calls = signs + [f'{s} Two' for s in signs]
months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']
short = [r[1] for r in rows(TEXT['02'], '| Reason | In the row |')]
worst, longest = 0, ''
for cell in short:
    for line in re.findall(r'"([^"]+)"', cell):
        if line in ('ill',):
            continue
        for sign in calls:
            for month in months:
                full = line.replace('Bishop', sign)
                full = re.sub(r'\b(?:' + '|'.join(months) + r')\b', month, full)
                if len(full) > worst:
                    worst, longest = len(full), full
check('every reason fits the row, with any call sign and any month', worst <= 37,
      f'{worst} characters at most, up to the 40th pilot: "{longest}"')
check('a month in the rows is written in three letters',
      not re.search(r'"[^"]*(?:January|February|March|April|June|July|August|September|October|November|December)[^"]*"',
                    '\n'.join(short)))

# ---- 3. dose and careers -------------------------------------------------------------------------------------------

check('600 mSv are 895 days, 30 days are 20 mSv, a thirtieth',
      math.floor(600 / 0.67) == 895 and round(30 * 0.67) == 20 and round(600 / (30 * 0.67)) == 30)
check('a pilot flies for 22 to 32 years', (60 - 38, 60 - 28) == (22, 32))
terms = [67 - a for a in range(28, 46)]
check('a position has a new name once in about thirty years', 28 <= sum(terms) / len(terms) <= 33, f'{sum(terms) / len(terms):.1f}')

# ---- 4. the way home -----------------------------------------------------------------------------------------------

check('15 knots for 24 hours are about 650 km', 640 <= 15 * 1.852 * 24 <= 670, f'{15 * 1.852 * 24:.0f} km')

# ---- 5. loss -------------------------------------------------------------------------------------------------------

check('a blow of 3.6 is 2.5 for somebody three spreads above the typical', round(2.5 * (1 + 3 * 0.15), 1) == 3.6)
check('the board: 10 people, 8 hours, 56 days', 10 * 8 * 56 == 4480 and '4,480' in TEXT['05'])
never = [w for w in re.split(r', ', rows(TEXT['05'], '| Never said in a text about people |')[0][0])]
never += re.split(r', ', rows(TEXT['05'], '| Never said in a text about people |')[1][0])
bad = []
for name, text in TEXT.items():
    body = text if name != '05' else text.replace(section(text, '5.1'), '')
    for quote in re.findall(r'"([^"\n]+)"', body):
        if ' ' not in quote:
            continue
        for word in never + ['he', 'she', 'his', 'her', 'success', 'mission accomplished', 'historic']:
            # A machine is lost, and a cabin loses its air. Nobody is.
            what = rf'(Bishop|Juniper|Name\}}|[Cc]all sign\}}|[Tt]hey|crew) (was|were|is|are) {word}\b' if word in ('lost', 'gone') else rf'\b{re.escape(word)}\b'
            if re.search(what, quote):
                bad.append((name, word, quote))
check('no sentence of ours has a word that 5.1 rules out', not bad, str(bad[:3]) if bad else '')

# ---- 7. checks, packages, events, links ------------------------------------------------------------------------------

defined = [r[0] for r in rows(TEXT['07'], '| Check | What is measured |')]
check('the checks are PPL-01 and up, without a gap', defined == [f'PPL-{n:02d}' for n in range(1, len(defined) + 1)], f'{len(defined)} checks')
given = []
for package, ids in rows(TEXT['07'], '| Package | Checks |'):
    given += [f'PPL-{n}' for n in re.findall(r'\b(\d\d)\b', ids)]
    known = f'id = {package}'.replace('`', '"') in (DOCS / 'production/packages.toml').read_text()
    check(f'{package} is a package of the plan', known)
check('every check has one package', sorted(given) == defined)
venues = {r[4] for r in rows(TEXT['07'], '| Check | What is measured |')}
check('every check has a venue of the register', venues <= {'Component test', 'Headless mission', 'Software graphics', 'Graphics card'}, str(venues))

record = (DOCS / 'design/record/03-the-log.md').read_text()
line = next((l for l in record.splitlines() if l.startswith('| 46 |')), '')
check('type 46 stands in REC 3.4 with the words of 7.2',
      all(w in line for w in ('`person`', '1 joined', '2 trained', '3 last-flight', '4 took-post', '5 left')))

exist = {m for text in TEXT.values() for m in re.findall(r'^## (\d\.\d+) ', text, re.M)}
wrong = set()
for name, text in TEXT.items():
    clean = re.sub(r'(PAC|REC|GDD|CAM|BEN|IFC|SIM|TECH|CRW|SWX|PRE|FLR|ART|AUD|TCH)[ -][^.;)|\n]*?\d+\.\d+(?:(?:,| to| and) \d+\.\d+)*', '', text)
    for ref in re.findall(r'\((\d\.\d+)\)|\((\d\.\d+),|see (\d\.\d+)', clean):
        ref = next(r for r in ref if r)
        if ref not in exist:
            wrong.add((name, ref))
check('every section that this folder points to in itself exists', not wrong, str(sorted(wrong)))
for name, text in TEXT.items():
    for target in re.findall(r'\]\((?!http)([^)#]+)', text):
        check(f'{name}: {target}', (HERE / target).exists())
check('no em-dash', '—' not in ALL + (HERE / 'README.md').read_text())
for name, text in list(TEXT.items()) + [('README', (HERE / 'README.md').read_text())]:
    fences = [i for i, l in enumerate(text.splitlines()) if l.lstrip().startswith('```')]
    shut = len(fences) % 2 == 0
    opens = [l for l in text.splitlines() if l.lstrip().startswith('```') and l.strip() not in ('```',)]
    check(f'{name}: every code block is opened and closed on a line of its own',
          shut and all(re.fullmatch(r'```[a-z]*', l.strip()) for l in opens),
          f'{len(fences)} lines with three backticks' if not shut else
          '; '.join(l.strip()[:40] for l in opens if not re.fullmatch(r'```[a-z]*', l.strip())))

print('all good' if not FAILS else f'{FAILS} wrong')
sys.exit(1 if FAILS else 0)
