# Recorded hashes

`flights.toml` has the hash at the end of each flight that [`conformance/same-bits`](../conformance/same-bits/README.md) flies, and the fingerprint of all answers of each flight and of each function of `helio-math`. All machines had agreed on them. `content` is the fingerprint of the flight's scenario and of what was asked. If that differs, the flight itself is another one, and its hash says nothing about the old one.

**They stop nothing yet.** A hash that isn't as recorded is only shown. Once a change can say that it alters results on purpose, one that does so without saying it will be refused ([document 07](../docs/tech/07-testing-and-build.md), section 3).

To record them again, get the sheets of all machines and run:

```
cargo run --release --package conformance-same-bits -- record <folder>
```

It refuses if the machines don't agree. This folder is protected, so the new hashes go in by a change of their own.
