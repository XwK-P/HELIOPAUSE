# helio-view

What the control room sees: instrument readings, events and refusals, never the hidden truth.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 4.

**Rules**
- A reading has its sensor's bias, noise and limits already in it.
- The interface and Procedures know the world only through this crate.
