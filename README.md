# HELIOPAUSE

A spaceflight and aerospace engineering simulator that follows humanity's whole ascent, from the first static fire on the launchpad to a fusion-driven starship crossing the edge of the solar wind.

HELIOPAUSE is being designed and built by AI (Claude Fable and Claude Opus) under human executive direction. The project is in pre-production: the first goal is a complete, mutually consistent set of design documents.

## Where things live

| Path | What goes there |
| --- | --- |
| `docs/design/` | Vision, game design document, pillars, progression, systems overview |
| `docs/tech/` | Engine, platforms and technical architecture |
| `docs/simulation/` | The simulation model: physics, life support, space weather |
| `docs/direction/` | Art, audio and interface direction, scene sheets and reference sets |

Later documents (detailed systems, campaign, art, audio, interface, production) will get their own folders under `docs/` and build on the vision in `docs/design/`.

## Working agreement

- `main` holds what has been reviewed. Every change arrives through a pull request.
- A document is the source of truth for its own subject. When two documents disagree, fix the disagreement in a pull request instead of working around it.
