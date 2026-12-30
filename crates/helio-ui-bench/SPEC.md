# helio-ui-bench

The Bench, where the player designs.

**Governed by** [the Bench](../../docs/design/articles/02-the-bench.md), [docs/tech/10](../../docs/tech/10-how-a-test-reaches-each-part.md), section 2.4.

**Rules**
- It draws what `helio-design` has worked out and calculates nothing itself.
- Every edit leaves it as a `Request`.
- It is a `Screen`: the same `Given` gives the same picture.

**Built by** `stand/bench`. Until then its functions are there with their types and panic when they are called.
