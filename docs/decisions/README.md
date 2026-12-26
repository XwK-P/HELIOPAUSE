# Libraries we use

One short page or row for each library written by someone else: what it is for, why this one, and what we would do without it. Versions are exact and in `Cargo.toml`. A version is adopted once it is 14 days old, unless it fixes a security hole ([docs/tech/07](../tech/07-testing-and-build.md), section 9). Cargo refuses a younger one by itself (`.cargo/config.toml`). `cargo xtask libraries` refuses one without a line here, and any library, also one that another brings along, whose license is not on the list in `xtask/src/spdx.rs`. `cargo xtask advisories` refuses one with a known security hole. What we accept in spite of a warning is listed there with the reason. A library we patched lies in `third_party/` and needs its line and a good license like any other.

`cargo xtask` stops when `Cargo.lock` doesn't fit the manifests, so that nobody forgets it. After a change to them run `cargo check` first, and commit the file.

The [list of checks we loosened](checks.md) is beside this page.

| Library | License | Used by | Why this one | Without it |
|---|---|---|---|---|
| `libm` 0.2.16 | MIT | The core, through `helio-math` only | Gives the same bits on every computer, because it is ordinary Rust and calls nothing of the machine's own. Kept by the Rust project | Copy the dozen functions we call |
| `serde_json` 1.0.157 | MIT or Apache-2.0 | `xtask`, the register of checks and the tests in `conformance/` | Reads what Cargo says about our manifests, and what tests report. Never part of the game | Parse the manifests ourselves |
| `proc-macro2` 1.0.107 | MIT or Apache-2.0 | `xtask` only | Tells `syn` which line a piece of code stands on. Part of `syn` in all but name | Report the file and not the line |
| `serde` 1.0.230 | MIT or Apache-2.0 | The register of checks and `xtask` | Turns text files into our own types and refuses a key we don't know, so a misspelled limit can't be overlooked. The standard way in Rust | Read and check every key by hand |
| `sha2` 0.11.3 | MIT or Apache-2.0 | `xtask`, and the test that fetches the reference data anew | Checksums of downloaded data and of files in the license ledger, the same as every other tool computes. Kept by the RustCrypto project | Call a different program on each system |
| `syn` 3.0.10 | MIT or Apache-2.0 | `xtask` only | Reads Rust code as the compiler does, so a limit hidden in an acceptance test is found however it is written. Nearly every macro in Rust is built on it | Search the text, which is easy to get around by accident |
| `toml` 1.2.3 | MIT or Apache-2.0 | The register of checks, `xtask`, and the test that fetches the reference data anew | Reads the format of our own data files, and says where a mistake is. The one Cargo's own team keeps | Write the data files in JSON, which can't hold comments |
