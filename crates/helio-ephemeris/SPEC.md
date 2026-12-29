# helio-ephemeris

Where the Sun, the planets and the Moon are at any time from 1951 to 2149, how they move and how they turn.

**Governed by** [ORB-M1](../../docs/simulation/01-orbital-mechanics.md#orb-m1-ephemeris-and-body-rotation), the spheres of influence of ORB-M6, and [constants.md](../../docs/simulation/reference/constants.md). The data and their format are described in [tables/README.md](tables/README.md).

**Use**
- `Ephemeris::from_file(bytes)` is the real sky, `Ephemeris::at_rest(bodies)` one of fixed bodies for tests, known for 14,600 years either way. The program hands in the bytes, because the core reads no files.
- `state` answers for one body and one time. `around` answers for all bodies at once, as an integrator needs it. `path` and `pole_path` give polynomials for the search for events.

**Rules**
- Places from one body to another are summed from the tables that they don't share. So the Moon's place from the Earth is as exact as its own table.
- Two segments don't join exactly. `state` uses the one that begins at a joint. `around` keeps the origin's segments of a given time, and `jump` says how far the two are apart, so that a craft doesn't jump along (ORB-M6).
- The origin's acceleration is the second derivative of the polynomials.

**Left out**
- Moons other than ours, asteroids and comets. A system of a planet and its moons is one mass.
- ORB-M1 wants the Moon's 13 libration terms in a table of their own, for speed. They are summed here each time, which gives the same numbers. A place doesn't need them, only a pole does.
- The bodies stand in `src/bodies.rs`. docs/tech/01, section 1, wants worlds in text files. Those come with `helio-content` (docs/tech/06, section 7), and until then a test compares the numbers with constants.md.
