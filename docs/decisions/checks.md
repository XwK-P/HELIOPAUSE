# Checks we loosened

One line for each check that was removed, or whose limit, expected value, unit or state moved backward. Without a new line here, `cargo xtask register` refuses the change ([the register](../../conformance/register/README.md)). A line counts for the checks in its second column, and leaves no column empty. A tolerance that is one number and gets smaller needs no line. Any other number that changes does, also when the check gets stricter, because a program can't tell the two apart. The line then says that it is stricter.

| Date | Check | What changed | Why | Agreed by |
|---|---|---|---|---|
| 2026-12-26 | TST-01 | A change to a protected path may carry `docs/` and `Cargo.lock`. Before, it could carry nothing. No library already in the lock file may change beside it, but one that nothing uses any more may go | A limit in the register and the words it comes from have to change together, and a test can need a library. `verify` compares the register with the documents, and the guard compares the lock files | Technical director |
