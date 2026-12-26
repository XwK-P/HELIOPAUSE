# Libraries we use

One short page or row for each library written by someone else: what it is for, why this one, and what we would do without it. Versions are exact and in `Cargo.toml`. A version is adopted once it is 14 days old, unless it fixes a security hole ([docs/tech/07](../tech/07-testing-and-build.md), section 9).

| Library | License | Used by | Why this one | Without it |
|---|---|---|---|---|
| `libm` 0.2.16 | MIT | The core, through `helio-math` only | Gives the same bits on every computer, because it is ordinary Rust and calls nothing of the machine's own. Kept by the Rust project | Copy the dozen functions we call |
| `serde_json` 1.0.154 | MIT or Apache-2.0 | `xtask` only | Reads what Cargo says about our manifests. Never part of the game | Parse the manifests ourselves |
