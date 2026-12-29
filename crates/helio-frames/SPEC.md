# helio-frames

Reference frames and the changes between them.

**Governed by** [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 3, and [docs/tech/02](../../docs/tech/02-simulation-runtime.md), section 4.

**Rules**
- All inertial axes are parallel to the ICRF. Two such frames differ by the place and speed of their starting points only, so a change is one subtraction of a `State`.
- `BodyId` is the number of a body in the ephemeris that the World was made with.
- A `State` doesn't say which frame it is in. What holds one names the frame beside it: a function by an argument `from`, a craft by its origin. It changes its frame by a `Shift` alone, which names both frames, and a debug build compares them with the holder's (docs/tech/02, section 14).
- `Axes` are the axes that turn with a body. Frames fixed to the ground and to a vehicle come with the first craft that needs them.
