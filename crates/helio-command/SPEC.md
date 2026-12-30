# helio-command

What a player or a program can ask of the simulation, and why it says no. A foundation of the core: `no_std`, no logic.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 4, [docs/tech/02](../../docs/tech/02-simulation-runtime.md), and [a firing](../../docs/design/articles/05-a-firing.md).

**Rules**
- A `Command` changes the World and goes into the log. A `Request` is what a screen asks for. `helio-driver` answers it, with a command or without one.
- What changes nothing in the World is no command. A Call goes along with the `Commit` that it belongs to, and undoing on the Bench concerns the draft alone.
- A command carries its source and that source's own running number, so a replay gives the same run.
- Every `Refusal` gives a `Phrase` that the interface can show.
- A control has the address of its channel, `ChannelId`, and nothing else names it.
- Drawing, sound and both view crates may not depend on this crate (REN-02).
- `night` holds the commands of the night engine, until `stand/game` replaces it.
