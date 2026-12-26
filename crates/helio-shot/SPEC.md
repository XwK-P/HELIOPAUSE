# helio-shot

Draws pictures of the firing without a window, for looking at and for tests. It works on software graphics, slowly.

**Use:** `cargo run --release -p helio-shot -- --out out/a.png --camera A --firing 14 --from -1 --at 8`

- Times count from the ignition command. `--every N` saves every Nth picture, with the eye adapting over time. Without it only the last picture is saved, with the eye settled.
- `--exposure X` fixes the camera's exposure, `--bias STOPS` shifts the eye's.
- `--camera A,C` and `--exposure 0.05,0.1` draw the same moment from several places and at several exposures, for one simulated run.
- Each line gives the time one picture took and its exposure.
