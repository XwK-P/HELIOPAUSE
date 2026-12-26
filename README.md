# HELIOPAUSE

A spaceflight and aerospace engineering simulator that follows humanity's whole ascent, from the first static fire on the launchpad to a fusion-driven starship crossing the edge of the solar wind.

HELIOPAUSE is being designed and built by AI (Claude Fable and Claude Opus) under human executive direction. The project is in pre-production: the first goal is a complete, mutually consistent set of design documents.

## Where things live

| Path | What goes there |
| --- | --- |
| `docs/design/` | Vision, game design document, pillars, progression, systems overview |
| `docs/tech/` | Engine, platforms and technical architecture |
| `docs/simulation/` | The simulation model: physics, life support, space weather |
| `docs/production/` | The plan to the first release, the list of work packages, and what is running now |
| `docs/decisions/` | Libraries we use and why, and every check we loosened |
| `crates/` | The game's code. [Architecture](docs/tech/01-architecture.md), section 3, says what each crate is for |
| `conformance/` | [The register of checks](conformance/register/README.md) and the acceptance tests. Whoever writes the code may not change them |
| `packs/` | The game's content, with [the license ledger](packs/base/licenses/README.md) |
| `xtask/` | Our own checks. `cargo xtask` lists them |

Later documents (detailed systems, campaign, art, audio, interface) will get their own folders under `docs/` and build on the vision in `docs/design/`.

## Building and checking

Install [Rust](https://rustup.rs). It fetches the version in `rust-toolchain.toml` by itself. Then:

```
cargo xtask verify --fast    # checks that take seconds
cargo xtask verify           # every check a change must pass; paste the result into the pull request
cargo xtask conform ORB-V3   # the acceptance tests of one check
```

## Working agreement

- `main` holds what has been reviewed. Every change arrives through a pull request.
- A document is the source of truth for its own subject. When two documents disagree, fix the disagreement in a pull request instead of working around it.
