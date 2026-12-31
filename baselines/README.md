# Recorded hashes

`flights.toml` has the hash at the end of each flight that [`conformance/same-bits`](../conformance/same-bits/README.md) flies, and the fingerprint of all answers of each flight and of each function of `helio-math`. Linux and ARM agreed on them in the merge job, or all four machines where somebody recorded them by hand. The fourth line of the file says which. `content` is the fingerprint of the flight's scenario and of what was asked. If that differs, the flight itself is another one, and its hash says nothing about the old one.

**A change that alters one is refused**, unless its pull request has the label "alters results". Then the merge job records the new ones by itself, from Linux and ARM ([document 07](../docs/tech/07-testing-and-build.md), section 3).

To record them by hand, get the sheets of all four machines and run:

```
cargo run --release --package conformance-same-bits -- record <folder>
```

It refuses if the machines don't agree. This folder is protected, so the new hashes go in by a change of their own. An edit by hand doesn't get around the label: the merge job judges by what `main` has, and if the edit isn't what Linux and ARM computed, it writes that instead.
