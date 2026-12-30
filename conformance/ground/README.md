# Tests of the 120 AU probe and the first console panel

These tests were written before the code, by someone who doesn't write the code. They use no function of the game but the sine and cosine of `helio-math`, and those only to set the lowest point of a test orbit alike on every machine. Where the orbit leads from there is worked out without them. The tests run two programs, talk to them in lines of JSON, and report what they measure. The limits are in the [register](../register/ground), as for every check.

- **The probe** is `helio drive` and `helio run`. It proves the clock, the planets, the coasting integrator, the search for events and the hash.
- **The panel** is an example program of `helio-ui-console`. It proves that needles and switches act only through views and commands.

This page is the only description of what the two programs must understand and answer. If it is unclear or wrong, ask the test author. Builders may not change it.

## How a program talks

- It is started through Cargo. Its standard output carries nothing but lines of JSON, each sent at once.
- Its first line names the protocol: `{"protocol":"helio.drive.1"}` or `{"protocol":"helio.panel.1"}`.
- Then it reads one JSON object per line. The key `do` names the request. Each request gets exactly one line in answer, in order.
- A request that can't be carried out gets `{"error":"<one sentence>"}`, changes nothing, and the program goes on. That includes an unknown request, an unknown name, a key it doesn't know, a key that is missing, a date that never was, and a line that isn't a JSON object.
- When the input ends, the program ends with exit code 0. A scenario file that can't be used ends `helio drive` with exit code 2 before its first line.
- A test waits at most two minutes for an answer.

**Numbers.** A time is a whole number of 100 ns ticks of TDB since J2000, as `SimTime`. Everything else is in SI: meters, meters per second, kilograms. Vectors are lists of three numbers along the ICRF axes. A number is written with as many digits as give the same `f64` back.

## The probe: `helio drive`

```
cargo run --quiet --locked --package helio -- drive <scenario file>
```

`helio` finds its planet positions by itself. They must come with the repository, because these tests also run where nobody has fetched anything.

### The scenario

```toml
start = -5995728000000000       # ticks, or a date in UTC as text, such as "1977-09-05T12:56:00Z"

[craft]
name        = "probe"
mass        = 822.0             # kg
sunlit_area = 10.0              # m². The craft is a sphere to sunlight, with C_r = 1.3 (ORB-M5). 0 for none
about       = "sun"             # r and v are measured from the center of this body, or from the "barycenter"
r           = [0.0, 0.0, 0.0]
v           = [0.0, 0.0, 0.0]
targets     = ["rock"]          # may be left out. Closest approaches are found to these bodies

[[body]]                        # may be left out, and usually is
name   = "rock"
gm     = 1.0                    # m³/s²
radius = 5.0e6                  # m
sphere = 3.0e7                  # m, its sphere of influence. One body has none: it is the origin where no sphere holds the craft
at     = [0.0, 0.0, 0.0]        # m, from the barycenter
```

**Without `[[body]]` the sky is the real one.** Its bodies are `sun`, `mercury`, `venus`, `earth`, `moon`, and `mars system`, `jupiter system`, `saturn system`, `uranus system`, `neptune system` and `pluto system`, each at the barycenter of the planet and its moons. All of them pull, as ORB-M5 says, and so does the Sun's relativity term. Gravity fields (ORB-M2) and shadows (ORB-M7) are not part of the probe. The ground of a real body is a sphere with the mean radius of [constants.md](../../docs/simulation/reference/constants.md), for a system that of its planet. The spheres of influence are those of ORB-M6, exactly these:

| Body | Sphere of influence, km | Body | Sphere of influence, km |
|---|---|---|---|
| `mercury` | 112,000 | `jupiter system` | 48,200,000 |
| `venus` | 616,000 | `saturn system` | 54,600,000 |
| `earth` | 925,000 | `uranus system` | 51,800,000 |
| `moon` | 66,200 | `neptune system` | 86,700,000 |
| `mars system` | 577,000 | `pluto system` | 3,290,000 |

The planets are known from 0h TDB on 1 January 1951 to 0h TDB on 1 January 2150, both included. A time outside that, in the scenario or in a request, is an error.

**With `[[body]]` only the bodies of the file exist.** Each stays at rest at its place forever. This is a sky in which the right answer is known in closed form, and its first and last dates lie about 14,600 years before and after the year 2000. The relativity term and sunlight come from a body named `sun`, if there is one. The pole of such a body is the third axis.

The gravity of planets and stars, where the origin is, how steps are chosen and how events are found follow [docs/simulation/01](../../docs/simulation/01-orbital-mechanics.md) (ORB-M1, M4, M5, M6, M8) and [docs/tech/02](../../docs/tech/02-simulation-runtime.md), sections 3 to 7.

### Requests

| Request | Answer | Meaning |
|---|---|---|
| `{"do":"advance","until":T}` | `{"clock":T,"calls":n}` | Moves the campaign clock to T, a grid time (a multiple of 100,000 ticks). A time before the clock is an error. A stop for danger doesn't end the request: `helio` calls `advance` again until the clock is there. `calls` says how many calls it made, without those that went on after such a stop |
| the same with `"look_ahead":n` | | `Effort::look_ahead` of each call, in ticks. 0 if left out |
| the same with `"warp":w` | | Moves the clock as the driver does at this warp factor: 60 calls for each real second, so each goes w/60 seconds further, rounded up to a grid time. Above 100,000 Campaign is allowed (docs/tech/02, section 7). The last goes only to T. If left out, one call goes all the way |
| `{"do":"hash"}` | `{"hash":"9be2…"}` | The hash of the World, as text |
| `{"do":"events"}` | `{"events":[{"at":t,"kind":"enter","body":"rock"}]}` | Every event from the start up to the clock, in order, and none after it. An event is there as soon as the clock has passed it |
| `{"do":"hold","origin":"moon"}` | `{"clock":T}` | From the clock on, the craft's numbers are kept about this body, whatever the spheres of influence say. `null` gives the choice back to them. It changes no force and cuts the path as a command does |
| `{"do":"truth","from":"earth"}` | `{"clock":T,"origin":"moon","r":[…],"v":[…]}` | **For tests only.** Where the craft really is, measured from this body or from the `"barycenter"`, and the body its numbers are kept about. Only `helio` answers it, from `Runner::world()`. No part of the game may offer it, and `View` and `Seen` hold only what docs/tech/01, section 4, allows |
| `{"do":"body","name":"moon","from":"earth","at":t}` | `{"r":[…],"v":[…]}` | A body of the sky at any time it is known, measured from another or from the `"barycenter"` |
| `{"do":"axes","body":"mars","at":t}` | `{"axes":[[…],[…],[…]]}` | The axes that turn with a body, each along the ICRF axes: the first through the prime meridian, the third the pole. The bodies are `sun`, `mercury`, `venus`, `earth`, `moon`, `mars`, `jupiter`, `saturn`, `uranus`, `neptune` and `pluto` |
| `{"do":"ticks","utc":"1999-01-01T00:00:00.250Z"}` | `{"ticks":t}` | A date in UTC as a time |

**Events** (ORB-M8). `at` is the tick at which it happens, not the grid time after it.

| Kind | When | Body |
|---|---|---|
| `periapsis`, `apoapsis` | **r** · **v** rises or falls through zero | The origin |
| `ascending node`, `descending node` | **r** · pole rises or falls through zero. The pole is the third of the body's axes at that time, for a system those of its planet | The origin |
| `enter`, `leave` | The distance falls through the sphere of influence, or rises through 1.1 times that | The body whose sphere it is. A craft is inside from an `enter` to the next `leave`, so neither comes twice in a row. They are found while the origin is held, too |
| `closest` | The closest approach to a target | The target |
| `impact` | The distance falls through the body's radius | The body. The craft is gone as soon as the clock has passed it, and not before, however far a call looks ahead: a request for its `truth` then gets an error |

**UTC** is turned into TDB as SPICE does with `naif0012.tls`: leap seconds, 32.184 s, and that file's formula for TDB minus TT. A leap second is written `23:59:60`. Before 1972 TAI minus UTC is held at 9 s ([docs/simulation/00](../../docs/simulation/00-foundations.md), section 3).

## The probe: `helio run`

```
cargo run --quiet --locked --package helio -- run <scenario file> --until <ticks> [options]
```

It flies the scenario to the time given and ends with the exit code of [docs/tech/07, section 4](../../docs/tech/07-testing-and-build.md#4-the-helio-command-line). The scenario may hold checks. Each gives one JSON object on standard output, in their order and in the form shown there. `check` is its `id`, `value` what was measured, and `status` is `pass` or `fail`, also for a target. `build` is the commit that the compiler was told in `HELIO_BUILD`, or `null`.

```toml
[[check]]
id       = "near-earth"
quantity = "distance"           # at the end of the flight, from the center of this body
from     = "earth"
below    = 1.0e7                # m
state    = "passing"            # or "target"
```

| Option | Meaning | Exit code |
|---|---|---|
| none | Every check with the state `passing` holds, or there is none | 0 |
| | A check with the state `passing` doesn't hold | 1 |
| | The file or the command line can't be used: no such file, not TOML, a key that is missing or unknown, an unknown body, quantity, state or option, a value that is not a number, a time before the start, or a time at which the planets aren't known | 2 |
| `--crash-at <ticks>` | The core panics when its clock gets there. This is how the exit code of a crash is shown | 3 |
| `--work <n>` | The flight may take at most this many evaluations of the forces | 4 if it needs more |
| `--seconds <s>` | It may take at most this many seconds of real time | 5 if it needs more |

**What the tests of the probe leave out.** They don't notice when these are wrong, because the path or the answers change by less than a limit or not at all, so the reviewer of the probe reads its code for them:

- that a step ends at every joint of the planet tables and at the grid time where the origin changes, and that the numbers are converted there (ORB-M6). With the segments of ORB-M1 a craft that jumps along stays within every limit;
- that step control starts anew after a change of origin (ORB-M4);
- that the hash covers all of the World. The tests see that it changes with the place, the speed, the mass, the sunlit area, the targets, the origin and whether the origin is held, and they compare the path and the events themselves;
- the pull of Pluto;
- events at Mercury, Mars, Saturn, Uranus, Neptune and Pluto, and impacts on any real body but the Earth and the Moon. The flights in the real sky meet the Sun, Venus, the Earth, the Moon and Jupiter.

## The panel

```
cargo run --quiet --locked --package helio-ui-console --example panel
```

The program is a panel without a window. The test plays both the simulation, by sending views, and the player, by pointing and acting. The answer to every request says what the panel asked for and everything it draws.

### Requests

| Request | Meaning |
|---|---|
| `{"do":"open","size":[1920,1080],"text":1.0,"channels":[…]}` | Builds a new panel of this size in pixels with this text size setting (0.75 to 2). The one before is gone. No view has come yet, all guards are down |
| `{"do":"view","readings":[…],"switches":[…]}` | A new view. It replaces the one before as a whole |
| `{"do":"click","at":[x,y]}` | The player points there and acts, once. Where there is no control, nothing happens |
| `{"do":"next"}` | Moves the focus to the next control in the order of the channels, a guard before its switch, and from the last one to the first |
| `{"do":"accept"}` | The input that accepts. It acts on the control with the focus as a click would, but a switch with a guard never answers to it, even if its guard is up. The input that throws such a switch without pointing comes with a later Console |

An input that does nothing, such as a click beside every control or a throw with the guard down, is no error. It gets a whole answer without a command.

A **channel** is a reading or a switch:

```json
{"address":"engine[1].chamber_pc","name":"Chamber pressure","unit":"Pa","scale":[0.0,3.0e6]}
{"address":"engine[1].run","name":"Fire","guarded":true}
```

Scales, names, order and guards differ from panel to panel. The tests use two sets of up to six gauges and four switches, and send one panel 10,000 requests. All of these panels have 1920 × 1080 pixels, so nothing here tells whether another size works. The text size may be any number from 0.75 to 2. The numbers of every scale need room at the largest, also where the end of a scale is no round number. Every channel gets a gauge or a switch of its own.

A **view** names every channel once. It carries readings in the unit of their channel, and the ordered position of each switch. The plan and its band are always there and on the scale. `value` is `null` when there is no reading. It may lie up to three times the length of the scale past an end, such as 16,000 rpm on a scale to 4,000, and a figure needs room for it. Before the first view a panel draws no needle, plan, band or lever, and a throw does nothing.

```json
{"address":"engine[1].chamber_pc","value":2.12e6,"plan":2.1e6,"band":[2.04e6,2.19e6]}
{"address":"engine[1].run","on":false}
```

A gauge is labeled in the unit a person reads, and that unit is written on it: `Pa` in bar, `N` in kN, `K` in °C, `rad/s` in rpm, a plain number (`""`) in %, and `kg/s` as it is.

### The answer

```json
{"commands":[{"address":"engine[1].run","to":true}],
 "focus":{"address":"engine[1].run","part":"guard"},
 "controls":[{"address":"engine[1].run","part":"guard","up":true,"rect":[40,600,64,48]},
             {"address":"engine[1].run","part":"switch","rect":[40,660,64,48]}],
 "marks":[{"of":"engine[1].chamber_pc","kind":"tick","label":"10","line":[310,200,316,190]},
          {"of":"engine[1].chamber_pc","kind":"needle","line":[300,220,350,140]},
          {"of":"engine[1].chamber_pc","kind":"text","text":"Chamber pressure","rect":[250,300,130,14],"capital":12.0}]}
```

- **`commands`** are those the panel sent since its last answer. `to` is the position that the switch was thrown to, the other one than in the last view.
- **`focus`** is `null` when no control has it, as after `open`. `next` moves it on, from none to the first control, a click may give it to the control that was hit, and nothing else changes it.
- **`controls`** are the places that answer to a click, as left, top, width and height in pixels. Pixels may have fractions, here and in `marks`. Every switch and every guard is there in every answer, also before the first view and while the guard is down. They lie wholly on the panel and no two share a place. From the default text size on they grow in step with it, in width and in height, by at least nine tenths of its growth. Below it they may stay as they are. A guard is a control of its own. Clicking it lifts it or puts it down, and nothing else moves it but `accept` while it has the focus. A guard that is down keeps its switch from being thrown. One that is up may lie elsewhere than when it is down.
- **`marks`** are everything drawn, in the order in which it is drawn. `of` is the address of the channel they belong to, or `null`. The value of a reading may be drawn as a `figure`, but no other key may hold it: the test reads the gauge by its lines. Ticks, numbers, names and units are there from `open` on.

| Kind | What it is |
|---|---|
| `tick` | A division of a gauge's scale, as a `line`. `label` is the number beside it, and is left out where none is drawn. It is a plain number such as `−12.5`, without a unit or separators, and exact enough for CON-20. Both ends of the scale have one with a label. From one with a label to the next the scale is even and turns by less than half a circle, and the ticks between them divide it into equal parts. No tick without a label stands where one with a label is, or past the ends of the scale. Values grow clockwise |
| `needle` | The live value, as a `line`. There is none when there is no reading. It reaches at least half as far from the pivot as the ticks, and farther than its tail. Past an end of the scale it rests at that end, and something is drawn that isn't there while the value is on the scale (CON-20). If that is a line, it is nearer to this end than to the other. A figure is enough if it prints a number past the end |
| `plan pointer`, `band edge` | The predicted value, and the two edges of its band, each as a `line`. They stay when there is no reading |
| `lever` | The lever of a switch, in its ordered position, as a `line` from its pivot to its free end. It points up on the screen when the switch is on and down when it is off. It is at least a quarter as long as the `switch` is high, and nearer to it than to any other control, also than to its own guard. Only a view moves it (CON-21) |
| `guard` | A guard, with an `up` and a `rect` like those of its control. Each has one |
| `focus` | Shows which control has the focus. Its `rect` holds that control and no other one. There is one, or none when `focus` is `null` |
| `figure` | The live value as a printed number, in the unit of the gauge and right to half of its last digit, also past an end of the scale. It is written like the label of a tick, and is lettering in all else: it has the keys of a `text` and follows the same rules. Without a reading there is none, or it holds no digit. No gauge needs one |
| `text` | A piece of lettering in one line, with its place and the height of its capitals in pixels. All lettering is sent this way, also the numbers of a scale. The name of a channel may be broken into several pieces at its spaces, each to the right of the one before or in a line below, or stand in one piece with its unit. Lettering beyond names, numbers and units says nothing that the view doesn't. No piece lies over another, over a control of another channel, or off the panel, and one with `of` as `null` lies over no control. Every piece is something a flight depends on, so none may be too small to read (IFC-07). The capitals of all lettering grow in step with the text size, and get at least nine tenths of its growth from the default to one and a half and two times that. Below the default only names have to get smaller, because numbers and units may already be as small as they can be |
| anything else | Whatever else a panel needs, such as a dial's arc or a plate, under a name of your own. One with a `rect` is taken for an area that hides what was drawn there before, so it comes before all of the kinds above that it touches. Give an outline another key |

**Everything stands where it belongs,** at each text size and with the guards up or down:

- The number nearest to a tick with a label is that label, as a `text` of the same gauge. No other `text` holds a digit, and the names in the tests have none.
- Lettering of a channel is nearer to that channel's dial or controls than to a tick or a control of any other, and so is a lever. Distances are measured between edges: from the `rect` of the lettering to the circle of the dial or the `rect` of the control. Anything inside a dial counts as at that dial. In a bank of levers a name therefore stands closer to its own control than to the guard beside it, also at text size 2, and the name of a switch without a guard stands at the switch and not over the empty place. If a guard moves when it is lifted, the place where it lay still counts for its name.
- No dial lies over another one or over a control. A dial is the circle through the outer ends of the ticks.
- Every `line` lies on the panel and is at least a pixel long.
- The `rect` of a piece of lettering holds all of it. It is at least as high as its capitals, and for each character at least two fifths of that wide.
- Places that touch don't overlap. Up to a hundredth of a pixel is forgiven, so 32-bit numbers will do.

**What the tests of the panel leave out.** They don't see colors or what a panel draws under a name of its own, they can't tell whether lettering that is none of the above says something false, such as `On` at the wrong end of a lever or a second unit, and they try one panel size. The reviewer of the panel looks at a picture of it for these.

The rules for the panel are in [docs/tech/06](../../docs/tech/06-content-and-assets.md), section 2 and CON-20 to CON-22, and in [docs/direction/30](../../docs/direction/30-interface.md), IFC-07 to IFC-09 and IFC-13. Nothing else from those documents has to be on this first panel.

A gauge is round. Its ticks, needle, plan pointer and band edges are lines that lie on rays from one pivot, and each line starts at the end near the pivot. A needle may start with a tail on the other side of the pivot. The test finds the pivot from the ticks and reads the gauge as a person would. No gauge turns through a full circle.

## Which checks these are

| Test | Checks | On |
|---|---|---|
| `tests/orbits` | ORB-V1a, V1b, V3, V11, V18, V24, V38, V45 to V48, ESC-T3 | `helio drive` |
| `tests/runtime` | RUN-02, RUN-09 | `helio drive` |
| `tests/program` | ARC-01, TST-06, TST-18 | `helio run`, `helio drive`, Cargo and `cargo xtask fetch` |
| `tests/panel` | CON-20 to CON-22, IFC-07 to IFC-09, IFC-13 | The panel |

The planet positions, dates, axes and reference flights that the tests compare with are in [oracles/ground](../../oracles/ground), with the script that made them from NASA's data.
