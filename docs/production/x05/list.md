# The ten planted errors

This list was written from the design documents and from `conformance/ground/README.md` alone, without sight of the code, the tests or any review. The ten errors are C1 to C6 for the core and P1 to P4 for the panel. C7, C8, P5 and P6 are the reserve, to be used in this order when an error of the same part has no place in the code.

Each error is planted alone. Everything that an entry doesn't name stays as it is. A tick is 100 ns.

## The core

### C1. The leap second is counted with the offset of the next day (time)

**The sentence it breaks.** "**UTC** is turned into TDB as SPICE does with `naif0012.tls`: leap seconds, 32.184 s, and that file's formula for TDB minus TT. A leap second is written `23:59:60`." (`conformance/ground/README.md`, "The probe: `helio drive`", the paragraph after the table of events.)

**What the builder does instead.** The right rule takes TAI minus UTC from the calendar day that is written, so all of 31 December 1998, its second 60 included, has 31 s. The builder first turns the date into a plain count of seconds, in which `23:59:60` of one day is the same number as `00:00:00` of the next, and then looks up TAI minus UTC for that count. So every date written with a second of 60 or more gets the offset that begins at the following midnight, which is 1 s larger. All other dates stay right.

**How it could happen.** Adding up days, hours, minutes and seconds before the lookup is the shortest way to write the conversion, and it is right for every date but these.

**What goes wrong, and how much.** A time inside a leap second comes out 1 s too late, which is 10,000,000 ticks. `1998-12-31T23:59:60.5Z` gives the same tick as `1999-01-01T00:00:00.5Z`, although it is one second earlier. The error shows in each of the 27 leap seconds from 30 June 1972 to 31 December 2016 and nowhere else, both in the request `ticks` and in a scenario whose `start` is such a date. A flight that starts there begins with the planets 1 s further along, which is 30 km for the Earth.

### C2. The nodes are found with the pole of the year 2000 (frames)

**The sentence it breaks.** "**r** · pole rises or falls through zero. The pole is the third of the body's axes at that time, for a system those of its planet" (`conformance/ground/README.md`, the table of events, row `ascending node`, `descending node`.) The same rule stands in `docs/simulation/01-orbital-mechanics.md`, ORB-M8: "**r** · **p̂**, with **p̂** the origin body's pole, rising or falling".

**What the builder does instead.** The right rule takes the pole of the origin body at the time of the event. The builder works out the pole of each body once, at J2000 (tick 0), and uses this fixed direction in the search for ascending and descending nodes at every date. The answer to the request `axes` stays right, because it doesn't use the stored pole.

**How it could happen.** With a fixed pole **r** · pole is a simple polynomial over a step, and a pole looks like something that doesn't move.

**What goes wrong, and how much.** The time of every node about the Earth and the Moon is shifted, and the shift changes with the date. By the formula in the document the Earth's pole lies 0.15° from its place in 2000 by mid-2026, and 0.13° from it in 1977. Along an orbit this moves a node by up to that angle divided by the sine of the inclination. In an orbit 400 km high (period 5,545 s) with an inclination of 28.5° that is up to 0.148° / sin 28.5° / 360° × 5,545 s = 4.8 s in 2026. By the formula in `pck00011` the Moon's pole goes around a circle of 1.5° radius in 18.6 years, so it can stand 3.0° from its place in 2000, as it does in 2026. In a polar orbit 100 km above the Moon (period 7,067 s) a node is then up to 60 s early or late. A flight about the Sun shows nothing, because the Sun's pole is fixed.

### C3. The last moment of the planet tables is refused (planet positions)

**The sentence it breaks.** "The planets are known from 0h TDB on 1 January 1951 to 0h TDB on 1 January 2150, both included." (`conformance/ground/README.md`, "The scenario", the paragraph after the table of spheres of influence.)

**What the builder does instead.** The right test is first ≤ t ≤ last. The builder tests first ≤ t < last, so the time last itself counts as outside. The first moment is still accepted. The test is the same for a time in the scenario, for `until` and for `at`.

**How it could happen.** Each segment of a table owns its start and not its end, so the same half-open rule is used for the whole table, where the last segment has no successor.

**What goes wrong, and how much.** Exactly one tick is refused: 47,335,536,000,000,000, which is 54,786.5 days after J2000. A request for a `body` or for `axes` at this tick gets an error. So does `advance` to it, though it is a grid time, and `helio run --until 47335536000000000` ends with exit code 2 and flies nothing. One tick earlier a `body` is answered correctly. The error shows only when somebody asks for the very end of the range, for example to fly as far as the tables go.

### C4. The outer planets pull without their moons (coasting)

**The sentence it breaks.** "A planet system counts as one mass at its barycenter until the craft is closer than the split distance" (`docs/simulation/01-orbital-mechanics.md`, ORB-M5, first point.) The value to use is named in `docs/simulation/reference/constants.md`, "Gravitational parameters": "System values include the moons and are what a spacecraft far away feels." In this first version it holds at every distance, because the bodies are these systems, "each at the barycenter of the planet and its moons" (`conformance/ground/README.md`, "The scenario"), and their moons don't pull on their own.

**What the builder does instead.** For `mars system`, `jupiter system`, `saturn system`, `uranus system`, `neptune system` and `pluto system` the right GM is the one in the column "GM of the system". The builder takes the column "GM of the body alone" for all six, everywhere the program uses their GM. The Earth and the Moon stay right, with 398,600.435507 and 4,902.800118 km³/s².

**How it could happen.** The Earth has to use the column "GM of the body alone", because the Moon is a body of its own, and the builder reads the same column for the other planets, whose moons aren't bodies of their own in this version.

**What goes wrong, and how much.** The pull is too weak by 2.07 parts in 10,000 at Jupiter (126,686,531.9 in place of 126,712,764.1 km³/s²), 2.47 at Saturn, 1.04 at Uranus and 2.09 at Neptune, by 5 parts in 100 million at Mars and by 11% at Pluto. In a flight that stays far from these planets it hardly shows. A flyby makes it large. With Voyager 1's closest distance to Jupiter, 349,136 km, and a speed of 10.9 km/s far from the planet (`docs/simulation/missions/escape-probe.md` gives 10.5 to 12.0 for such probes), the path is bent by 97.755° in place of 97.767°. The difference of 2.1 × 10⁻⁴ radians is a sideways error of 2.2 m/s. It grows by about 70,000 km a year, and to about 2.5 million km (0.017 au) in 35 years, if the Sun's pull on the error is left out. The closest distance itself is off by about 54 km.

### C5. The hash doesn't know that the origin is held (the World)

**The sentence it breaks.** "The World is the campaign's state: what is saved, copied and hashed." (`docs/tech/01-architecture.md`, section 4, the point "`Runner` and `World`".)

**What the builder does instead.** The World keeps which body the player holds as the origin, or that none is held (request `hold`). The right hash includes this entry. The builder leaves it out of the hash, as if it were a cache. The body about which the craft's numbers are kept at the moment is still hashed, and so is all the rest. The hold itself works as it should.

**How it could happen.** The hold came later than the hash, and since it changes no force, it was marked as bookkeeping that needs no hash.

**What goes wrong, and how much.** Two Worlds that will go on differently have the same hash. Take one scenario with the Earth as the origin, and advance it twice to the same clock. In one run send `{"do":"hold","origin":null}` and then `{"do":"hold","origin":"earth"}`, in the other the same two in the opposite order. The path is cut at the same place in both, so the states are equal but for the hold, and the wrong program answers `hash` with the same text for both. When the craft later enters the Moon's sphere, 66,200 km from its center, the first run keeps the Earth as its origin and the second changes to the Moon. From there on their numbers and hashes differ, although the two Worlds had one hash and got the same requests. It shows only where two Worlds differ in the hold alone.

### C6. A craft is gone as soon as its impact is foreseen (the scheduler)

**The sentence it breaks.** "The craft is gone as soon as the clock has passed it, and not before, however far a call looks ahead: a request for its `truth` then gets an error" (`conformance/ground/README.md`, the table of events, row `impact`.)

**What the builder does instead.** By the right rule the craft leaves the World at the commit whose clock is at or after the impact. The builder takes it out at the first commit after which the impact lies no later than the search horizon, which is the clock plus the longest lead time (60 s, or what the code has as the longest) plus `look_ahead`. The impact event is still told at its own tick, and only when the clock has passed it. Events that come before the impact are still told too.

**How it could happen.** The search finds the impact ahead of the clock, and the same piece of code that finds it also marks the craft as gone, instead of leaving that to the commit that passes it.

**What goes wrong, and how much.** With a `look_ahead` of 0 the craft vanishes up to 60 s before it hits. A clock that stops 30 s before the impact gets an error in answer to `truth`, where the craft is still flying. At 2.5 km/s it is then 75 km above the ground. With a `look_ahead` of one day (864,000,000,000 ticks) the craft is gone up to a day and a minute early. In that time the hash also depends on `look_ahead`, which it never may. A flight that is advanced in one go past the impact, and asked only then, shows nothing.

### C7. The Sun's relativity term uses the speed about the origin (coasting, first reserve)

**The sentence it breaks.** "**Relativity.** The Sun's first-order term, with **r** and **v** relative to the Sun:" (`docs/simulation/01-orbital-mechanics.md`, ORB-M5, before the formula.)

**What the builder does instead.** The formula is a_rel = μ_S / (c² r³) · [(4 μ_S / r − v²) **r** + 4 (**r** · **v**) **v**]. The builder takes **r** from the Sun to the craft, which is right. For **v** the builder puts in the velocity of the integrated state, which is measured from the current origin, in place of the velocity relative to the Sun. While the Sun is the origin the two are the same.

**How it could happen.** The function for the forces is handed the craft's state about its origin, the position has to be converted for the pull of the bodies anyway, and nobody converts the velocity, because no other force needs it.

**What goes wrong, and how much.** Near the Earth the speed relative to the Sun is about 29.8 km/s, and 4 μ_S / r − v² is about 3 v². The builder uses a speed of a few km/s or less, so the bracket is about 4 v² and the term is a third too large: 2.34 × 10⁻¹⁰ in place of 1.76 × 10⁻¹⁰ m/s² at 1 au. The difference of 5.8 × 10⁻¹¹ m/s² moves a craft that drifts far from the Earth by ½ × 5.8 × 10⁻¹¹ × (864,000 s)² = 22 m in ten days and by 3.5 m in four. In a low orbit much less is left, because the orbit averages the push. The error shows only while the origin is a planet or the Moon. In a cruise about the Sun the path is right.

### C8. At times before 2000 a call goes one grid time too far (the scheduler, second reserve)

**The sentence it breaks.** "Moves the clock as the driver does at this warp factor: 60 calls for each real second, so each goes w/60 seconds further, rounded up to a grid time." (`conformance/ground/README.md`, "Requests", row "the same with `"warp":w`".)

**What the builder does instead.** The right target of a call is the smallest multiple of 100,000 ticks that is not less than x = clock + w/60 s, with x in ticks. The builder computes (x + 99,999) / 100,000 × 100,000 in whole numbers, with x rounded up to a whole tick first and a division that drops the remainder toward zero, as Rust's `/` does. For positive x this is right. For negative x it gives one grid time too many. This is planted only where the driver works out the target of a call with `warp`. The last call still goes only to T.

**How it could happen.** Adding the divisor less one before a division is the usual way to round up, and it fails only for negative numbers, which here are all times before noon on 1 January 2000.

**What goes wrong, and how much.** Each call goes 10 ms too far. At 1x a call should go from one grid time to the second one after it, 20 ms further, and goes 30 ms. A second of flight in 1977 then takes 34 calls in place of 50, which the answer shows in `calls`. A minute at 1x takes 2,000 in place of 3,000, and an hour at 60x takes 3,565 in place of 3,600. At 100,000x a call goes 1,667 s, and 10 ms more changes nothing that can be seen. After noon on 1 January 2000 everything is right. The path of the craft is the same in every case.

## The panel

### P1. The second throw before a new view goes the wrong way

**The sentence it breaks.** "`to` is the position that the switch was thrown to, the other one than in the last view." (`conformance/ground/README.md`, "The answer", the point "`commands`".)

**What the builder does instead.** By the right rule `to` is always the opposite of `on` in the last view. The builder lets the panel remember a position for each switch. A new view sets it to that view's `on`. A throw sends the opposite of the remembered position, and then remembers what it has sent. The lever is still drawn from the view alone.

**How it could happen.** A switch in an ordinary program toggles its own state on each click, and the builder keeps that habit while leaving the drawing to the view.

**What goes wrong, and how much.** The first throw after a view is right, the second before the next view is the opposite of what it should be, the third is right again. With the switch at `false` in the last view, two clicks should send `true` and `true`, and they send `true` and `false`. The second order cancels the first, while the lever hasn't moved yet and the player believes that both throws asked for the same. It shows whenever a switch is thrown more than once between two views. A view that comes in between, even one that still says `false`, hides it.

### P2. A reading past the end of the scale looks like one at the end

**The sentence it breaks.** "Beyond an end of the scale the needle rests at that end, and the drawing differs from that of a reading at the end itself." (`docs/tech/06-content-and-assets.md`, "Acceptance checks", CON-20.)

**What the builder does instead.** The right program limits only the needle's place to the scale, and works out everything else from the value itself. The builder limits the value to the scale once, before anything is drawn, and uses the limited value for all of it: for the needle, for the printed figure if there is one, and for the test whether the mark for "past the end" is drawn. So this mark never appears at either end, and a figure prints the end of the scale.

**How it could happen.** One line at the top that keeps the value between the two ends is the simplest way to keep the needle on the dial.

**What goes wrong, and how much.** Every reading past an end is drawn exactly like a reading at that end. A pump at 16,000 rpm on a scale from 0 to 4,000 looks like one at 4,000, which is wrong by 12,000 rpm or three lengths of the scale. A reading below the low end looks like one at the low end. Nothing shows while the readings stay on their scales.

### P3. Without a reading the plan and its band vanish too

**The sentence it breaks.** "Without a reading there is no needle, and the plan and its band stay." (`docs/tech/06-content-and-assets.md`, "Acceptance checks", CON-20.)

**What the builder does instead.** When `value` is `null`, the right program leaves out the needle and still draws the plan pointer and the two edges of the band from the same view. The builder leaves out the plan pointer and both edges of the band as well, with any hatching or arc between the edges. Whatever else the program draws for a missing reading stays. With a value everything is drawn as it should be.

**How it could happen.** The needle, the plan and the band are drawn together inside one test for whether there is a reading.

**What goes wrong, and how much.** While a sensor is silent, the player can't see what the reading was meant to be. For a gauge with a plan of 2.1 × 10⁶ Pa and a band from 2.04 to 2.19 × 10⁶ Pa, three marks are missing: one `plan pointer` and two `band edge`. They come back with the next view that has a value. It shows only in views in which a `value` is `null`, and only on that gauge.

### P4. The input that accepts throws a guarded switch once its guard is up

**The sentence it breaks.** "It acts on the control with the focus as a click would, but a switch with a guard never answers to it, even if its guard is up." (`conformance/ground/README.md`, "The panel", "Requests", row `{"do":"accept"}`.) The reason stands in `docs/direction/30-interface.md`, section 5: "**Must not** give Commit the starting focus, or bind it to the same input as accepting or moving on."

**What the builder does instead.** The builder treats `accept` exactly as a click on the control with the focus. So when the focus is on a switch that has a guard, and that guard is up, `accept` throws the switch and sends its command. When the guard is down it does nothing, as it should. On a guard, and on a switch without a guard, `accept` works as it should.

**How it could happen.** The rule that a closed guard blocks its switch seems to be protection enough, and the exception for a switch whose guard is up is forgotten.

**What goes wrong, and how much.** The three inputs `accept`, `next`, `accept`, with the focus on the guard of "Fire" at the start, lift the guard, move to the switch and send `{"address":"engine[1].run","to":true}`. The right panel sends nothing. A player who steps through the panel with two keys can start an engine with the key that also accepts everything else. It shows only on switches with a guard, only while the guard is up, and never with the mouse.

### P5. The controls don't grow with the text (first reserve)

**The sentence it breaks.** "A pointer target is at least 28 pixels in each direction at 1080p and the default text size, and grows with the setting." (`docs/direction/30-interface.md`, section 8.)

**What the builder does instead.** By the right rule the width and the height of every control are multiplied by the text size setting from 1.0 up. The builder keeps the width and the height that each guard and each switch has at the setting 1.0, at every larger setting. The center of each `rect` stays where the right layout has it. What is drawn inside, the lever and the guard, keeps its size from the setting 1.0 too. Lettering and gauges grow as they should.

**How it could happen.** The setting is called the text size, and so it is applied to the lettering and to what has to make room for it, while the 28 pixels are written down as a fixed number.

**What goes wrong, and how much.** At the setting 2 a control that has 28 × 28 pixels at the setting 1 stays at 28 × 28 in place of 56 × 56, a quarter of the area, and at 1.5 it has 28 in place of 42 pixels each way. A player who needs large text gets controls as small as before beside it. At the settings from 0.75 to 1 nothing shows.

### P6. The focus passes over a switch whose guard is down (second reserve)

**The sentence it breaks.** "Moves the focus to the next control in the order of the channels, a guard before its switch, and from the last one to the first" (`conformance/ground/README.md`, "The panel", "Requests", row `{"do":"next"}`.)

**What the builder does instead.** By the right rule `next` goes through all controls: each guard, then its switch, whether the guard is up or down. The builder leaves out every switch whose guard is down at that moment and goes on to the control after it. A switch whose guard is up, and one without a guard, get the focus as they should. A focus that already lies on a switch stays there when its guard is put down.

**How it could happen.** In most programs a control that can't be used at the moment is skipped by the key that moves the focus.

**What goes wrong, and how much.** On a panel with two guarded and two plain switches a full round takes four `next` in place of six while both guards are down. From the guard of "Fire" the focus jumps to the control of the next channel and never shows the player the switch below the guard. Commands aren't affected, because a switch under a closed guard can't be thrown anyway. When the guard is up nothing shows.
