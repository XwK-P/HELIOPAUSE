# helio

The headless program. It runs the simulation without a picture and writes what happened as a table.

**Governed by** [docs/tech/07](../../docs/tech/07-testing-and-build.md), section 4.

**Use:** `cargo run -p helio -- run first-static-firing --csv out/firing.csv`. A row holds what the simulation did in one hundredth of a second, and in the columns that start with `read_` what the instruments said.

To set it beside `docs/simulation/reference/first-static-firing.csv`:

| Here | There |
|---|---|
| `time_s`, from the start of the program | `t_s`, from the command to fire. It comes 16 s after the start: 1 s to arming, 5 s to Fire, 10 s of countdown |
| `test_clock_s`, which stops at cutoff | `t_s` until then |
| `chamber_bar`, `thrust_kn`, `throat_wall_k` | `pc_bar`, `thrust_kN`, `throat_wall_K` |
| `pump_share`, `mixture`, `exit_mach`, `exit_k` | `shaft_speed`, `mixture_ratio`, `exit_mach`, `exit_T_K` |
| `exit_bar` | `exit_pressure_atm`, times 1.01325 |
