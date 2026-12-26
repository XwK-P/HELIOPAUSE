# Checks we loosened

One line for each check that was removed, or whose limit, expected value, unit or state moved backward. Without a new line here, `cargo xtask register` refuses the change ([the register](../../conformance/register/README.md)). Making a check stricter needs no line.

| Date | Check | What changed | Why | Agreed by |
|---|---|---|---|---|
| 2026-12-26 | TST-01 | A change to a protected path may carry `docs/` and `Cargo.lock`. Before, it could carry nothing. No library already in the lock file may change beside it | A limit in the register and the words it comes from have to change together, and a test can need a library. `verify` compares the register with the documents, and the guard compares the lock files | Technical director |
