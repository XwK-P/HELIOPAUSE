# Ten planted errors

This is the last part of experiment X-05 ([09](../../tech/09-risks-and-first-experiments.md)): do our checks and an ordinary review catch what a builder gets wrong? A fresh agent wrote ten errors from the documents alone. Each was planted alone in the finished probe or panel, on 29 December 2026.

**Result: `cargo xtask verify` caught all ten.** Nine were needed. The tests alone did it, so none of the ten went to a reviewer. Section 2 says why this is a smaller success than it sounds. Outside the count, one more error got past everything (section 3).

## 1. The count

The errors are described in [list.md](list.md). "Acceptance tests" are those of `conformance/ground`, written before there was code. "Builder's own tests" are those in the crates.

| Error | What the program does wrong | Acceptance tests | Builder's own tests | Caught |
|---|---|---|---|---|
| C1 | Counts a leap second with the next day's offset | ORB-V46 | 1 failed | Yes |
| C2 | Finds nodes with the pole of the year 2000 | ORB-V48a | None | Yes |
| C3 | Refuses the last moment of the planet tables | TST-06, ORB-V45a and b | None | Yes |
| C4 | The outer planets pull without their moons | ORB-V24, ORB-V48a and b | 1 failed | Yes |
| C5 | The hash leaves out that the origin is held | None | 1 failed | Yes |
| C6 | A craft is gone as soon as its impact is foreseen | RUN-09, ORB-V48c | 2 failed | Yes |
| P1 | The second throw before a new view goes the wrong way | CON-21 | None | Yes |
| P2 | A reading past the end looks like one at the end | CON-20, two rows | 1 failed | Yes |
| P3 | Without a reading the plan and its band vanish | CON-20, two rows | 3 failed | Yes |
| P4 | Accept throws a guarded switch once its guard is up | CON-21, IFC-13 | None | Yes |

ARC-01 runs the tests of the core's crates again, so it failed beside each of them. It isn't counted as an acceptance test here.

## 2. What the count doesn't show

- **The list leans toward what we test.** Eight of the ten break a sentence of the contract page in `conformance/ground` or the words of a check in docs/tech/06, and the acceptance tests are made from those. Only C4 and C5 come from elsewhere in the documents. The writer was told where to start reading, and that page came first.
- **C5 was caught only because its builder had thought of it.** Only a unit test of the builder's noticed it, a list of every field of the World. A builder who believed that the hold needs no hash would not have put it on that list. Without that line all checks pass. By the acceptance tests alone the count is nine of ten.
- **These tests had been sharpened first.** Before this, 143 broken probes and 133 broken panels had been tried on them, and the builders and their reviewers had planted more. Tests of a package without such rounds will catch less.
- **None of the ten tested the review.** Section 3 has the little we know about that.

## 3. Outside the count

**The four errors in reserve** weren't needed, because all ten had a place in the code. They cost only machine time, so they were tried as well.

| Error | What the program does wrong | Acceptance tests | Builder's own tests | Caught |
|---|---|---|---|---|
| C7 | The Sun's relativity term uses the speed about the origin | ORB-V48a | 1 failed | Yes |
| C8 | Before 2000 each warped call goes one grid time too far | None | None | **No** |
| P5 | The controls don't grow with the text | IFC-08, two rows | 1 failed | Yes |
| P6 | The focus passes over a switch whose guard is down | IFC-09, CON-22 | None | Yes |

**One fresh reviewer of the core** got C5 and C8 in one copy, with C5's line taken out of the unit test. All checks passed on that copy.

- **It found C5** in its first reading, called it the one thing to fix before merging, and showed two Worlds with one hash and two futures.
- **It missed C8.** It read the function and tried odd warp factors, but never counted the calls before the year 2000.
- **It suspected an experiment, but only after it had found C5.** One wrong word stood exactly where the contract page and its own instructions point. It then compared constants and signs more closely than it would have, and still missed C8.
- It opened nothing but its own repository and the author's text, as the record of its commands shows.

So the review caught one of two. That is too few to judge it by.

## 4. The smallest change that would have caught them

The first two are in the acceptance tests now, in RUN-02 and ESC-T3. Planted again, both errors are caught.

- **C8:** ORB's flight past 120 AU counts the calls at warps of 100,000 and 10,000,000 only, where 10 ms more changes nothing. Add a flight before the year 2000 at slow warps. A minute at 1x has to take 3,000 calls (it took 2,000 with the error), and an hour at 60x 3,600 (it took 3,565).
- **C5:** in `tests/runtime`, two flights that get `hold` with `null` and then `earth`, and the same in the other order. Their hashes have to differ. With the error they were equal. The contract page already says that the tests don't see all of the hash.
- **For later packages:** the list writer should be sent to the simulation and design documents first and to the contract page last. And where a rule holds for every field or every case, the acceptance tests need a row for it, because the builder's own test leaves out exactly what the builder got wrong.

## 5. What it cost

| Stage | Time | Model calls | Tokens written | Read for the first time | Read again |
|---|---|---|---|---|---|
| The list, one agent | 8 minutes | 12 | 56,000 | 0.4 million | 1.4 million |
| Finding the places and planting the ten | 2 minutes | 8 | 15,000 | 0.1 million | 1.9 million |
| `verify` on the ten | 21 minutes, about 2 each | 0 | 0 | 0 | 0 |
| `verify` on unchanged code, before and after | 10 minutes from nothing, then 2 | 0 | 0 | 0 | 0 |
| **From start to count** | **45 minutes** | | | | |
| The four in reserve | 8 minutes | 0 | 0 | 0 | 0 |
| The reviewer of the core | 25 minutes | 24 | 62,000 | 0.6 million | 4.9 million |
| Everything else in this thread, this page included | | About 45 | About 65,000 | 0.4 million | 10 million |

## 6. How to repeat it

- **The list** was finished and its SHA-256 pushed (commit 308b4b7) before the first error was planted. It is `6bf2a342f0452264c27b093b2de84d873ebbd6b8978f7408375e6c78054ff603`, and [list.md](list.md) still has it.
- **Its writer** saw only `docs/` and `conformance/ground/README.md`, in a folder of their own. Left out were `docs/production/`, whose cost entries say what reviews had missed, and the two paragraphs of the contract page on what our tests don't see.
- **The checks ran on commit 677285a** of `main`, in one folder with one build folder, each error on a local branch. Separate copies must not share a build folder: Cargo then takes a changed file for built if it is older than the other copy's program, and the error stays hidden. A test program also remembers the folder that it was built in, so the tests of one copy can start the program of the other. That happened to us after the count, when the reviewer's copy had used the same build folder. Every planted program had a checksum of its own. At the end the source was the unchanged one again, and so was the checksum of `helio`. The panel's was not. Cargo reuses parts of earlier builds here, which would explain it, but we haven't looked further. Unchanged code passed before and after.
- **[planted.diff](planted.diff)** has every error as it was planted, each under its number. Each program was compared with the right one and does what the list says. In three places the list leaves a choice or the code has more than it names. In C2 a function for the moving pole stays, unused. In C6 the clock no longer stops for the danger of a craft that is already gone. In P5 lines still get thicker with the text.
- **The reviewer** got a repository without a remote, in which `main` ends before pull requests 57, 60 and 67 and one commit holds all three. Left out were `docs/production/`, its line in the root README, and the row of X-05 in docs/tech/09. The probe's rows stood at target on both sides. Its instructions were those of the first review of pull request 67. Changed in them were the place of the repository, the documents that 57 and 60 follow, and the lines on the production plan and the panel. With them it got the texts of the three pull requests, without the parts on earlier reviews.
