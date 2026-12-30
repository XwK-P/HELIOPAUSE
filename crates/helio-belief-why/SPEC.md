# helio-belief-why

The walk back from what happened to what led to it.

**Governed by** [the Why trace](../../docs/design/record/04-the-why-trace.md), [docs/simulation/15](../../docs/simulation/15-prediction-and-explanation.md), PRE-M10 to PRE-M13.

**Rules**
- It reads the log and shows of it only what somebody or something has seen by the time that is asked.
- Flying the test again is asked of the caller through `Again`. It never runs a simulation itself.

**Built by** `stand/why`. Until then its functions are there with their types and panic when they are called.
