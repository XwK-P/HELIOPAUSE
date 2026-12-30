# helio-world-agency

What the agency's people do and by when: the jobs of a Site, one after another, and what its stores hold. A part of the World.

**Governed by** [a firing](../../docs/design/articles/05-a-firing.md), section 5.7.

**Rules**
- Every hour is one of the Site file or of a design. This crate makes none up.
- `toll` alone decides what a failure costs: which units are lost, and whether `repair` or `rebuild` follows the inspection.
- `next_change` is the next time at which something begins or ends, so the clock can go there at once.

**Built by** `stand/calendar`. Until then its functions are there with their types and panic when they are called.
