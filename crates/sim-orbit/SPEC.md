# sim-orbit

Where a coasting craft goes, and what happens to it on the way.

**Governed by** [docs/simulation/01](../../docs/simulation/01-orbital-mechanics.md): ORB-M4 (the integrator), M5 (what pulls), M6 (the origin) and M8 (events). Rules of the clock are in [docs/tech/02](../../docs/tech/02-simulation-runtime.md), sections 3 to 7.

**Use**
- `Flight` is all that a path depends on besides the craft's own motion. `Flight::begin` makes a `Coast`, the craft at the start of a step.
- `Flight::leg` computes the next step from it: a `Leg` with the path, the events on it and the `Coast` after it. Or it says why there is none: the sky isn't known any further, or the craft's numbers aren't finite, as at the center of a body. The same `Coast` always gives the same `Leg`, so legs are a cache and the `Coast` is the state.
- `Flight::cut` gives the craft in the middle of a leg, for a command that changes it there. `Flight::settle` comes after the change and starts step control anew.

**A leg ends** where the error control says, and before that
- at every joint of the tables that its origin's place is summed from. The craft's numbers are converted there to the segments that begin, and the craft doesn't move;
- at the first grid time after the craft has entered or left a sphere of influence that changes the origin. The step before stays as it was found, one shorter step from its start gives the state there, and step control starts anew;
- at an impact, which ends the flight, and at the last time that the sky is known.

**Events** are changes of side: outbound or inbound, above or below the equator, in or out of a sphere, above or below ground. The sides are part of the state, so none is told twice at a joint, where the curves jump by up to a centimeter. One exception is harmless and left: a closest approach within a few microseconds of a joint of the target or the origin can be told again some ticks later. Each condition is a polynomial in Bernstein form along the leg. Its coefficients prove that a stretch holds no crossing, so a pair of crossings is never missed. An event has the first tick at which it has happened.

**Ours, where the documents leave it open**
- A step is at most 1,000 days long.
- Step control starts anew after a joint as it does after a change of origin.
- Things that happen in one tick are told in this order: apsis, node, spheres and grounds by the numbers of their bodies, closest approaches in the order in which the targets are given.
- Where nothing pulls, the tolerance for the speed would be zero. Only the place counts there.

**Left out**
- Gravity fields, thrust, drag, shadows and Campaign's averages.
- A craft that starts below the ground of a body flies on as if the body were a point, until it comes up and falls back.

`src/dop853.rs` is printed by `tables/make_dop853.py` from SciPy's copy of the coefficients. Its license is at the head of the file.
