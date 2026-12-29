# 7. Every sentence

A Procedure reads as sentences or as code (GDD 2.3). [Document 1](01-one-text.md#12-how-a-line-of-code-reads-as-a-sentence) has the four rules and the sentences of a firing. This one has the rest: every statement, declaration and expression that the language of [technical design 05](../../tech/05-procedures-and-mods.md) knows, section 5 there. The Seat shows these sentences and doesn't let anyone change them. Changing them comes with the Handover.

The script [check_first_flight.py](checks/check_first_flight.py) reads the tables of 1.2 and of this document, fills them, and prints any text as sentences. Those of the first flight are in [8.9](08-the-first-flight.md#89-how-it-reads).

## 7.1 Rules that a longer text needs

They add to the four rules of 1.2, and hold for the Stand too.

1. **What is run has its word.** In the tables, {run} is "the test" for a vehicle on a test stand, "the flight" for any other vehicle, and "the work" for a Site, a route or the agency.
2. **A bound has one of three endings:**

| Code | Ending |
|---|---|
| `, at most T else abort "X"` | After {T}, stop {run} with "X". |
| `, at most T else continue` | After {T}, go on anyway. |
| `, forever` | However long it takes. |

3. **A statement with a block** ends in a colon, and its block stands under it, set in by one cell.
4. **`else:` and `and:` are written out** and have no number, like the lines of the header (1.7).
5. **`and` beside `or`.** The group that belongs together closer stands between commas or not at all: `A and B or C` is "A and B, or C". `(A or B) and C` is "A or B, and C". So the comma always parts the wider group. If one is inside the other a second time, the condition is set as a formula under the sentence.
6. **In the middle of a sentence** a name begins with a small letter, and a noun gets its article: "the throttle of the engine". The text pack holds each name in both forms.
7. **What fills a gap is itself a phrase from these tables,** down to a name or a number. So nobody writes a sentence for a single Procedure by hand, except the messages in quotation marks.

## 7.2 The header and the declarations

The header is shown as the title of the view and one line under it.

| Code | Sentence |
|---|---|
| `procedure "X" id i language 1` | {X}, as the title. The id and the version of the language stand behind it in dim ink |
| `for vehicle v` | For the vehicle {v}. |
| `for site s` | For the Site {s}. |
| `for route r` | For the route {r}. |
| `for agency` | For the whole agency. |
| `runs on board` | It runs on board. |
| `runs on ground` | It runs on the ground, and its orders take the time that light needs. |
| `aim a: flyby b with G` | Aim {a}: pass {b}, {G}. |
| `aim a: orbit b with G` | Aim {a}: circle {b}, {G}. |
| `aim a: place b with G` | Aim {a}: come down on {b}, {G}. |
| `aim a: meeting c with G` | Aim {a}: meet {c}, {G}. |

The goals {G} of an aim, in the order of the text, with commas between them:

| Goal | Phrase |
|---|---|
| `across = E`, `down = E` | {E} across, {E} down |
| `arrival = E` | arriving on {E} |
| `periapsis = E`, `apoapsis = E` | lowest point {E}, highest point {E} |
| `period = E` | once around in {E} |
| `inclination = E`, `node = E` | tilted by {E}, crossing the equator northward at {E} |
| `latitude = E`, `longitude = E` | at latitude {E}, at longitude {E} |
| `angle = E`, `height = E` | at {E} to the horizon, at a height of {E} |

## 7.3 The statements

Those that aren't here stand in 1.2. In a flight "the test" becomes "the flight" there too.

| Code | Sentence |
|---|---|
| `wait until B, bound` | Wait until {B}. {bound} |
| `hold C at E until B, bound` | Keep {C} at {E} until {B}. {bound} |
| `gate "X" needs B within T else:` | Ask for a go: "X". It needs: {rows of B}. On a no go, or after {T}: |
| `gate auto "X" needs B within T else:` | Go by itself as soon as it may: "X". It needs: {rows of B}. On a no go, or after {T}: |
| `gate hold "X" needs B within T else:` | Stay here until there is a go: "X". It needs: {rows of B}. On a no go, or after {T}: |
| `calls q or r`, in any gate, after "X" | The Call is {q} or {r}. |
| `var x = E` | Start {x} at {E}. |
| `set x to E`, where `x` is a `var` | Change {x} to {E}. |
| `together:` | At the same time: |
| `and:` | And at the same time: |
| `repeat N times:` | Do this {N} times: |
| `repeat every T:` | Do this every {T}: |
| `when B:` | The first time that {B}: |
| `whenever B:` | Each time that {B}: |
| `burn "X" with C at T by a, b, c, bound` | Burn "X" with {C} at {T}: {a} along the path, {b} out of its plane, {c} outward. {bound} |
| `burn "X" with C at T toward A using D, bound` | Burn "X" with {C} at {T}: toward {A}, with no more than {D}. {bound} |
| `start i` | Go on with "{title of i}". |
| `alert flight "X"` | Raise an alert: "X" |
| `quiet K` | Don't stop the clock for {K}. |

- **A plain gate and a gate by itself** differ in who gives the go, and `gate hold` in what happens when nobody answers. [3.6](03-commit-gates.md#36-what-a-gate-does-by-itself) has all of it. Whoever asks what the first words mean gets the row of that table.
- **`burn` counts its bound from the ignition.** So in the ending of its bound "After {T}" becomes "After {T} of burning": "After 8 min of burning, stop the flight with "long burn"."
- **What a `when` or `whenever` runs** may run beside the rest of the text. Its block is therefore drawn with the same line at its side that `together` has.
- **`quiet`** has a name for each stop of the clock in the text pack, such as "a change of sphere".

## 7.4 The expressions

They add to the second table of 1.2.

| Code | Phrase |
|---|---|
| `A is B`, `A is not B` | {A} is {B}, {A} is not {B} |
| `C`, a reading that is yes or no | The phrase that its family has for yes: "the gyros are level" |
| `not C`, of such a reading | The one that it has for no: "the gyros are not level" |
| `all(A, B)` | all of these hold: {A}; {B} |
| `any(A, B)` | one of these holds: {A}; {B} |
| `C.sigma`, `C.age` | the uncertainty of {C}, the age of {C} |
| `C - 2 * C.sigma`, `C + 2 * C.sigma` | {C} less twice its uncertainty, {C} plus twice its uncertainty |
| `C.valid` | {C} can be read |
| `C.wanted` | what the flight wants for {C} |
| `p[3].c`, `p[*].c` | {c} of {p} 3, {c} of every {p} |
| `do p[*].c` | the order of `c`, with "every {p}": "Stop every engine." |
| `C[2]` | {C} at sensor 2 |
| `p.design.c` | {p}'s {c}, with the name that the family gives this figure: "the engine's rated chamber pressure", "the oxygen tank's capacity" |
| `table(E, a: b, …)` | the value of the table for {E}. The table stands under the sentence, with {E} above its first column and what is set above its second |
| `1959-10-04T02:24` | 4 October 1959, 02:24 UTC |
| `D + T`, `D - T`, of a date | {T} after {D}, {T} before {D} |
| `min(A, B)`, `max(A, B)` | the smaller of {A} and {B}, the larger of {A} and {B} |
| `abs(E)` | the size of {E}, whatever its sign |
| `sqrt(E)`, `E^2`, `E^3` | the square root of {E}, {E} squared, {E} cubed |
| `sin(E)` and its kin | the sine of {E}, and so on |
| `-E` | minus {E} |
| `0.05 g0`, `90 deg`, `3 m/s` | the number with its unit as written, "g0" shown as "g", "deg" as "°", and "deg/s" as "° per second". A product of units has a space: "2500 Pa rad" |

- **Between two points a table goes in a straight line,** and beyond its ends it keeps the last value. The view says so when it is asked, and draws the line beside the grid where there is room.
- **"Its uncertainty"** is one standard deviation. That too is said when it is asked.
- **Two readings in one comparison** keep both names in full. Shortening the second would be a guess about what the reader remembers.

## 7.5 What can't be said is an error

- **A statement or a function without a row** in 1.2 or here doesn't get into the language. A pull request that adds one brings its sentence, and PAC-25 fails until it does.
- **A channel without a phrase** gets one from its name: "Set {channel} to {state}." The check of the content lists every such channel of a shipped family as an error, and of a mod's family as a warning.
- **A sentence is never shortened to fit.** It breaks into rows at whole words. On the panels of a gate and of the steps the rule of 3.4 holds.
- **Read aloud,** a sentence is one item with its number, its kind and its state: "Line 14, gate, open: Ask for a go …" (technical design 05, section 9). A table is read point by point, and a block says how many lines it has.
