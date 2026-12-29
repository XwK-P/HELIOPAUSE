# HELIOPAUSE

A spaceflight and aerospace engineering simulator that follows humanity's whole ascent, from the first static fire on the launchpad to a fusion-driven starship crossing the edge of the solar wind.

HELIOPAUSE is being designed and built by AI (Claude Fable and Claude Opus) under human executive direction. It is open source.

**There is one scene to play so far:** a rocket engine on a test stand at night, which you arm, fire and watch from seven places. Around it are the design documents, a model of the physics with scripts that check it against real flights, and the first parts of the game's code. Everything else the documents say about the game is a plan.

## Where things live

| Path | What goes there |
| --- | --- |
| `docs/design/` | Vision, game design document, pillars, progression, systems overview |
| `docs/tech/` | Engine, platforms and technical architecture |
| `docs/simulation/` | The simulation model: physics, life support, space weather |
| `docs/direction/` | Art, audio and interface direction, scene sheets and reference sets |
| `docs/production/` | The plan to the first release, the list of work packages, and what is running now |
| `docs/decisions/` | Libraries we use and why, and every check we loosened |
| `crates/` | The game's code. [Architecture](docs/tech/01-architecture.md), section 3, says what each crate is for |
| `conformance/` | [The register of checks](conformance/register/README.md) and the acceptance tests. Whoever writes the code may not change them |
| `packs/` | The game's content, with [the license ledger](packs/base/licenses/README.md) |
| `xtask/` | Our own checks. `cargo xtask` lists them |

Later documents (detailed systems, campaign, art, audio, interface) will get their own folders under `docs/` and build on the vision in `docs/design/`.

## Playing the scene

Install [Rust](https://rustup.rs). It fetches the version in `rust-toolchain.toml` by itself. On a Mac it also needs Apple's command line tools (`xcode-select --install`), on Linux the headers for sound (`libasound2-dev pkg-config` on Debian and Ubuntu, `alsa-lib-devel pkgconf` on Fedora). Then:

```
cargo run --profile play -p helio-game              # the scene; the first build takes some minutes
cargo run --profile play -p helio-game -- --help    # what else it can do
tools/mac-app.sh --run                              # on a Mac, the same as an app with an icon
```

## Building and checking

This takes the same tools.

```
cargo xtask verify --fast    # all but the lints, the known vulnerabilities and the acceptance tests
cargo xtask verify           # every check a change must pass; paste the result into the pull request
cargo xtask conform TST-01   # the acceptance tests of one check
```

## Working agreement

- `main` holds what has been reviewed and tested. Every change arrives through a pull request, and the merge job takes it in. [CLAUDE.md](CLAUDE.md) says how.
- A document is the source of truth for its own subject. When two documents disagree, fix the disagreement in a pull request instead of working around it.

## License

The code is under the [GNU General Public License](LICENSE), version 3 or later, with an added permission for Steam's library. Art, sound and documents are under [Creative Commons Attribution-ShareAlike 4.0](LICENSES/CC-BY-SA-4.0.txt). [LICENSES](LICENSES/README.md) says what falls under which, and names the material that belongs to others.

You can help by opening an issue. We don't take pull requests from outside yet, and [CONTRIBUTING.md](CONTRIBUTING.md) says why.
