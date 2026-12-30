# helio

The headless program. It runs the simulation without a picture and writes what happened.

**Governed by** [docs/tech/07](../../docs/tech/07-testing-and-build.md), section 4. What `run` and `drive` understand and answer is in [conformance/ground/README.md](../../conformance/ground/README.md).

**A craft among the planets**
- `cargo run -p helio -- run flight.toml --until 47000000000000` flies the craft of a scenario to a time and prints one JSON object for each of its checks.
- `cargo run -p helio -- drive flight.toml` answers requests about it, one JSON object per line. `truth` tells where the craft really is. Nothing but this program may ask for that.
- The planets are part of the program, so it needs no file beside it.
- It ends with 0 if all is well, 1 if a check fails, 2 if the file or the command can't be used, 3 after a crash, 4 over the work allowed and 5 over the time allowed.
- `--crash-at` panics in this program and not in the core.
- A result's `build` is the commit that the compiler was told in `HELIO_BUILD`, or `null`. The nightly run tells it, and a build by hand usually doesn't.
- `--work` and `--seconds` are looked at after every step of the clock. A craft whose steps are single ticks, such as one around a body as heavy as the Sun and a few meters wide, takes too long for that.
- Beside what the page asks for it refuses
  - a name that two bodies share or that is `barycenter`, a body without mass or size, and a sky in which not exactly one body lacks a sphere of influence;
  - a craft that starts at the center of a body, a target or an option given twice, and numbers above 10³⁰;
  - an `--until` that isn't a whole hundredth of a second, and times more than 14,600 years from J2000.

**The first engine on its stand**

`cargo run -p helio -- run first-static-firing --csv out/firing.csv`. A row holds what the simulation did in one hundredth of a second, and in the columns that start with `read_` what the instruments said.

To set it beside `docs/simulation/reference/first-static-firing.csv`:

| Here | There |
|---|---|
| `time_s`, from the start of the program | `t_s`, from the command to fire. It comes 16 s after the start: 1 s to arming, 5 s to Fire, 10 s of countdown |
| `test_clock_s`, which stops at cutoff | `t_s` until then |
| `chamber_bar`, `thrust_kn`, `throat_wall_k` | `pc_bar`, `thrust_kN`, `throat_wall_K` |
| `pump_share`, `mixture`, `exit_mach`, `exit_k` | `shaft_speed`, `mixture_ratio`, `exit_mach`, `exit_T_K` |
| `exit_bar` | `exit_pressure_atm`, times 1.01325 |
