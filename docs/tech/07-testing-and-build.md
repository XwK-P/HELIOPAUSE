# Testing, build and release

HELIOPAUSE's code is written by AI, which often reports work as finished when it isn't. So a change is accepted only when a check its author could not edit says it works. Automated checks can show that the physics is right, that runs repeat exactly and that a picture has changed. Judging looks, smoothness and fun needs real hardware and people. Real Mac and Windows machines give identical results so far (X-08). Puyang is asked for about two hours of play per milestone (our guess, not yet budgeted), a spending limit (one budget until The Stand, then one for each milestone), an Apple developer membership ($99 a year), and a Windows gaming PC, bought or rented, regularly from the second gate.

Status: approved by Puyang, 2026-12-25. Changed on 2026-12-26, with the technical director's agreement, because separate GitHub identities turned out to be impossible (X-11): sections 1, 7 and 10, TST-01 and TST-11. Changed again that day because Puyang made the repository public: sections 6, 7, 8 and 10, TST-11. And again when the test rules were built: what may travel with a protected path, what is protected, and the form of the register (sections 1 and 8, TST-01). On 2026-12-29: how machines are compared, when Windows joins, and what recorded hashes block (sections 1, 2, 3 and 7), and who signs the first test builds (section 6).

## 1. Checks come from outside the code

An **oracle** is whatever decides that a result is right.

**Decision.** Whoever writes a piece of code never writes, edits or approves the test that accepts it. **Reason.** In a November 2026 benchmark, AI models' own tests "confirm a misreading instead of exposing it" ([study](https://arxiv.org/pdf/2611.07166)). **Rejected.** Counting the author's own tests; requiring a different model per role, which a build cannot verify. Each role is a separate run of an AI model, possibly the same one.

| Role | Sees | May write |
|---|---|---|
| Test author | The simulation or design document | `conformance/`, `oracles/`, `packs/base/scenarios/` |
| Implementer | Also the code and the failing test | What no other role owns |
| Reviewer | The document, the change and a running build, not the author's reasons | Nothing |
| Merge job (a program) | Everything | `baselines/`, `goldens/`, check states, `main` |

We wanted a GitHub identity for each role, with GitHub refusing pushes to other paths. That failed (X-11): all our threads push as one user, and path rules need an organization on a paid plan. So these things replace it.

- **A guard.** `cargo xtask guard` reads the list of files changed since the branch left `main`, with both versions of `Cargo.lock`, `Cargo.toml` and `xtask/Cargo.toml`, and refuses a change that touches a protected path and anything else but `docs/` and `Cargo.lock`. Documents may travel because a limit and the words it comes from change together, and `verify` compares the two. The lock file may because a test can need a library, but beside a protected path no library already in it may change, only go when nothing uses it any more: the guard compares both versions as data. The merge job (section 7) runs it from `main` on the commit that would become the next `main`, which it has as data and doesn't check out there. So a change can't edit its own guard, and what counts is what would change on `main`. `cargo xtask guard <commit>` does the same for any commit that was fetched. Protected: `conformance/`, `oracles/`, `packs/base/scenarios/`, `baselines/`, `goldens/`, `.github/`, `.config/`, `clippy.toml` and `xtask/`, and in any folder outside `third_party/` `.cargo/` and `rust-toolchain`, with `.toml` or not, which decide what `cargo` runs, and `.gitattributes`, which decides how Git merges a file and writes it to disk. All in capitals or not, and a link in the place of one of them, or of a folder above it, counts as a change to it. (`cargo xtask lints` refuses Clippy settings anywhere else, and what could give `cargo xtask` another meaning in some folder: a second package called `xtask`, and `.cargo/config.toml` or `rust-toolchain` in a copy in `third_party/`, which doesn't need them.) Only the tables of libraries in `xtask/Cargo.toml` are open, except the line of `conformance-register`, because a new library changes them together with the root manifest. So a change to them alone goes with code and not with a protected path. In the root `Cargo.toml` the opposite holds: what decides which code `cargo xtask` runs is protected, that is `members`, `exclude`, `[patch]`, `[replace]` and the line of `conformance-register`, and the rest is open. A change to both parts of one manifest has to become two. A new `[patch]` may change the library it replaces in `Cargo.lock`. Each of the three has to be a plain file for Git, as does every workflow file.
- **What judges is ours or from crates.io.** The guard refuses a `Cargo.lock` with a library from anywhere else, or in a form that Cargo no longer writes. Of our own code the program that judges uses `conformance-register` only, and that uses none. An update of a library that it is built from is open for the guard, so that it can travel with the code that needs it. But that library judges too, so the merge job asks for the technical director's word, as for a protected path: for a change to the open tables of `xtask/Cargo.toml`, and for a package that `xtask` is built from by `Cargo.lock` and that is new there or has another version, source or checksum.
- **What stays open.** The rest of the root `Cargo.toml` changes with ordinary code, so `verify` compares its lint rules with a copy in `xtask/`. They may be stricter, never weaker. A new crate's line in the table of who may depend on whom (`xtask/src/table.rs`) is a change of its own and lands first.
- **One pair of hands.** Only the technical director merges a change to a protected path.
- **A list.** A nightly job names every commit on `main` that touched one, for the report to Puyang (`cargo xtask touched`): the newest first, each with its day, the start of its id, its title and, indented below it, every protected path, or one of the three files if something other than a plain file stands there. What a branch did in several commits counts as the one that brought it to `main`.

This stops mistakes and shortcuts, not deceit: one thread could still imitate another.

Changing a tolerance in `docs/simulation/` needs the technical director, and loosening one a line in the [list of loosened checks](../decisions/checks.md). A number labeled Tuned names the case it was fitted to, which can't also be evidence for that model.

| System | Oracle | Accepted when |
|---|---|---|
| Planets, orbits | JPL's DE440 planet positions, read offline with NASA's SPICE toolkit; closed-form orbits; a second integrator | Planets within 1 m; closed forms within 10⁻⁶ ([foundations](../simulation/00-foundations.md) 5, 9) |
| Time, frames | SPICE; round trips | 1 µs; 0.1 mm in a local scene |
| Other physics | Test and flight data named in each simulation document | 5% performance, 10% loads and temperatures, 20% peak heating |
| Contact | Closed-form drops and slides | 5% on distance and peak load (ours) |
| Whole flights | Published timelines | Event times 2%, velocities 1%, propellant left 2% of load |
| Failures | Published failure rates | 75 to 125 failures in a fleet sized to expect 100 |
| Predicted bands | 1,000 flights with new seeds | At each instant checked, a 90% band holds the truth in 87% to 93% |

**One register.** The folder `conformance/register/` lists every simulation case (`ORB-V3`) and design check (`REN-10`). `ids.toml`, which `cargo xtask register --write` makes from the documents, holds each id with its tolerance as written and a fingerprint of its words. So a change to a table of checks touches a protected path and goes through the technical director. A check with a test also has a row for each quantity, in a file of the package that wrote the test: expected value, tolerance, unit, source, venue and state. Every number in a tolerance must stand in the words of its check, or a note says how it follows from them. The venue says where it runs: design script (evidence made before there was code), component test, headless mission, software graphics, graphics card or several machines (a comparison of what each of them found, which one machine alone leaves out). Simulation rows are generated from validation tables with those columns. Tests hold no limits of their own: they report what they measured, and `cargo xtask conform` judges it. Where a rule holds for every field or every case, such as what goes into a hash, a row covers all of them, because a builder's own test leaves out exactly what the builder forgot (learned from the [planted errors](../production/x05/README.md)). The [register's page](../../conformance/register/README.md) gives the form.

| State | Meaning | Blocks a merge |
|---|---|---|
| Target | The test may fail. If the simulation document already states an error, the row holds it, and the first measurement tells that known miss from a new mistake | No |
| Passing | Set by the merge job when a machine saw it pass and none that measured it saw it fail. Until that job runs, `verify` names first passes, and a change of its own, merged by the technical director, sets them | If it ever fails, or nothing measures it any more |
| Documented miss | The simulation document states the true error. The merge job sets it for a target that is no farther off than that | If the error grows |

So a failing test can land first. Any backward move needs a line in the list of loosened checks.

## 2. The test ladder

A **hash** is a short fingerprint of the whole World. A **seed** fixes a run's random inputs. A **crate** is a separately compiled unit of code.

| Rung | What it shows | When |
|---|---|---|
| 1. Unit | Functions do what their author meant | Every change |
| 2. Property: random inputs against a law | Saves return the same bits. Frame round trips return within 0.1 mm in a local scene, else one part in 10¹⁴ (ours). Mass, momentum and energy, with heat and work, balance within [02](02-simulation-runtime.md)'s limits or the integrator's tolerance | Every change; new seeds nightly |
| 3. Conformance | Passing ids still pass | Every change, affected crates; all before merge |
| 4. Repeatability | One hash on every machine in section 3 | Before merge; macOS nightly, and Windows too until The Seat |
| 5. Saves | Saving changes nothing (SAV-02); old saves run on ([04](04-saves-and-replay.md)) | Before merge |
| 6. Scenarios | Procedures fly whole missions | Short before merge; all nightly |
| 7. Shell | Golden images, checks such as REN-10, and runs of the drawn interface by raw input (TST-19) | 12 views before merge; about 120, and all ids, nightly |
| 8. Speed | Step cost, frame time, memory | Nightly |
| 9. Soak | No drift, leaks or save growth | 120 AU probe nightly; 100-year campaign weekly |
| 10. Feel | It is tense, clear and beautiful | Every milestone |

Rungs 1 to 7 block a merge, images only once calibrated. Every rung blocks a release.

- **No retries.** Two answers from one version are a bug. Each night a random 5% of passing jobs run again; a different hash closes that crate until the technical director reopens it.
- **Merge limits count work, not seconds**: steps, Procedure instructions, model evaluations. A clock limit at ten times the expected duration only catches hangs and may be retried once.

| Gate | What must exist |
|---|---|
| The Stand | Rungs 1 to 4 on Linux, SAV-02, 12 advisory views, nightly Mac and Windows builds; the 120 AU probe from the first week |
| The Seat | Windows in rung 4, rung 6, blocking images, a real graphics card nightly, a Windows gaming PC bought or rented |
| The Handover | RUN-11 and RUN-14 (delegated flights) |
| Orbit and return | All views; weekly campaign and mutation testing, where planted errors must fail a test |
| First public build | Old-save corpus, crash reports, Steam and release branches, a Windows PC that is always the same one |

Each gate also ends with a headless run of its own content.

## 3. Repeatability

**Fused multiply-add**, a processor instruction, computes a×b+c with one rounding instead of two, which can change the last bit.

| Machine | Build | Threads | Flights | Catches |
|---|---|---|---|---|
| Linux x86-64 | Release | 1, 4, 16 | All | Thread order |
| Same | Release, newer instructions allowed | 4 | All | Fusing by the compiler or by us |
| Same, emulating a 2008 processor (QEMU `-cpu Nehalem`) | Release | 4 | Short | Libraries that choose a method by processor |
| Same | Debug | 4 | Short | Optimization |
| Linux ARM64; Windows x86-64 with Microsoft's toolchain; macOS on Apple silicon (when: section 2) | Release | 4 | All | Processor, compiler and system |

"All" is a static fire, `mr3-suborbital`, the 120 AU probe and a scenario per existing physics crate; "short" is their first 60 s. Every row also runs each `helio-math` function on 2 million fixed inputs plus edge cases, since flights reach only some.

**Measured here.** Between a real processor and the emulated one, the platform's `sin` differed for 1,422 of 2 million inputs, and two portable libraries, over five functions, for none. Emulated contact physics was about 45 times slower, hence the short flights. `core-math` 1.4.0 compiled for the build machine's own processor and crashed on the older one until `TARGET_CPU` was set, so our builds set it. On 2026-12-29 real machines of all four kinds agreed on 101,613 answers to the last bit, while the systems' own functions differed on the same inputs.

A macOS mismatch closes the core to merges until halving the day's changes finds the cause and it is removed. The same goes for Windows until it joins the merge job, from The Seat on.

**How machines are compared.** [`conformance/same-bits`](../../conformance/same-bits/README.md) has two parts. One flies the flights on a machine and writes the values and hashes to a sheet. The other reads the sheets of several machines as data and names what differs. The merge job compares Linux and ARM before every merge that changes more than documents, and the nightly job all four. The merge job compares with the program and the register of `main`, so that no change judges itself. A change of how a sheet is written therefore needs one before it that can read both. The `repeat` commands of section 4 join when they exist.

**Baselines** are the recorded hashes of these flights and of loaded old saves, keyed by content hash. The merge job refuses a change that alters one, unless its pull request has the label "alters results". Then, if every passing id still passes, it records the new hashes in a commit of its own on top of the change, because the guard keeps `baselines/` and code out of one change. Altered means that a recorded flight gives another hash or other answers, or isn't flown any more. A new flight is recorded without a label, and so is one of the probe's whose own file or questions changed. Both can come only with a change to `conformance/same-bits`, and from any other they are refused.

It is `main`'s record that counts. A change that edits `baselines/flights.toml` itself, beside a new version of a library for example, needs the label all the same if its flights alter what `main` has, and whatever else it writes there the job replaces with what the machines computed.

Refused or not, the run shows which flights moved and by how much: `main` flies them again there, and both answers stand side by side. Nobody should set the label before a reviewer has read that. So ask once without it, let the reviewer read what the refusal shows, set it, and ask again:

```
gh api -X POST repos/XwK-P/HELIOPAUSE/issues/<number>/labels -f 'labels[]=alters results'
```

The label covers every flight, and it stays when the branch gets a new commit. The job reads it when it starts, and if it is gone when `main` should move, nothing goes in. These hashes come from Linux and ARM. A Mac or Windows that computes something else shows in the night.

**Core version.** The build computes it from the core's source, locked libraries and compiler version. A replay re-simulates only with the same core version and planet data; its content travels with it (04). **Rejected.** A number raised by hand, which misses code that no flight reaches.

## 4. The `helio` command line

**Decision.** Every test from rung 3 up runs through `helio`, the headless program in [01](01-architecture.md), so one line repeats any failure. **Rejected.** Tests that run only inside the engine.

```
helio run mr3-suborbital --procedure reference --until splashdown --json
helio conform ORB-V3 --json            helio conform --all --changed-since main
helio drive the-stand [--shell]        # commands in, views out, one JSON object per line
helio dump flight.rec --channels altitude,q --every 0.1s
helio hash flight.rec --every 60s      helio replay report.bundle --bisect
helio shot earth-limb-400km            helio compare out/ goldens/ --report sheet.html
helio content check packs/base         helio soak long-shot --years 100
```

Standard output carries one JSON object per quantity; standard error carries at most 20 lines per failure, for people. Exit codes: 0 pass or a target's expected failure, 1 failed check, 2 bad input, 3 crash, 4 over the work limit, 5 clock limit. An invented example:

```json
{"schema":"helio.result.1","check":"ORB-V3","status":"fail","quantity":"position_error",
 "value":14.2,"limit":10.0,"unit":"m","build":"a41f09c","hash":"9be2…",
 "repeat":"helio conform ORB-V3 --seed 7"}
```

Hash results add the first differing tick and object; image results add the worst window's position and both file paths. Document 04 defines `.rec` and `.bundle`. What the acceptance tests of the probe and of the first panel send to `helio drive`, `helio run` and the panel's example program, and what they expect back, is in [conformance/ground/README.md](../../conformance/ground/README.md). The same for The Stand is in [10](10-how-a-test-reaches-each-part.md), section 6.

**Depends on the engine choice.** `helio shot` and `--shell` use the control port (01) of a windowless `helio-game` (Bevy 0.20.1), so `helio` never links the renderer. Under Unreal they would call a rented graphics machine.

## 5. Golden images

A **golden image** is an approved picture of a fixed view, redrawn and compared. Mesa's software Vulkan driver draws it without a graphics card, as in [Bevy's tests](https://raw.githubusercontent.com/bevyengine/bevy/main/.github/workflows/example-run.yml).

**The measure, for every document here.** NVIDIA's FLIP gives an error per pixel. We average it over every 32 × 32 pixel window, stepping 16 pixels, and take the worst. The starting limit is 0.01; a view may set its own. Views are 1280 × 720, or 640 × 360 for the heavy scenes in [03](03-rendering-and-planets.md).

| Change to one picture (true-size Earth, 40 m craft), measured here | Average | Worst window |
|---|---|---|
| Newer processor instructions off | 0.00003 | 0.0006 |
| 3 × 3 pixels of the lit craft blacked out | 0.00001 | 0.009 to 0.012 |
| 4 × 4 pixels blacked out | 0.00002 | 0.016 to 0.017 |
| 42 × 115 pixel black rectangle over the engine | 0.0005 | 0.21 |
| Everything 1/255 brighter | 0.026 | 0.039 |
| Whole picture moved one pixel | 0.004 to 0.015 | 0.09 to 0.20 |

The measure detects change and does not judge it: a harmless one-pixel shift scores like a missing part. Missing features under about 4 × 4 pixels, or dark on dark, pass, so geometry checks in [06](06-content-and-assets.md) prove small parts. **Rejected.** The picture average; separate 64-pixel tiles, which missed some 8 × 8 patches; a vision model as judge (06).

- **The views** are listed in `conformance/views/views.toml`, with what a person should see in each. `cargo run --release -p conformance-views -- compare <folder>` draws them and compares them with [`goldens/`](../../goldens/README.md). The first eight show the night engine. Each is drawn eight times, because the renderer averages the last few, and only the last is kept. One drawing takes 0.2 to about 1 s, and the very first about 8 s.
- **Status.** Advisory until the seeded-defect calibration in 06 passes on our full renderer. Then a change over the limit waits until the reviewer or technical director, never its author, approves a before-and-after sheet.
- **Pinned drawing.** Rented machines have different processors, so we pin Mesa, fonts and the lowest instruction level (`GALLIUM_OVERRIDE_CPU_CAPS=sse4.1`). Mesa's store of compiled shaders is off (`MESA_SHADER_CACHE_DISABLE=true`), because it holds machine code and doesn't note for which processor: on 2026-12-26 a machine moved to another one and the tests died on an illegal instruction. `.cargo/config.toml` sets both for what `cargo run` and `cargo test` start inside the repository. A picture that a check compares is also drawn into a format that doesn't encode for the screen, because the driver does that with an instruction whose rounding may differ from one processor to the next. With this format and the lowest instruction level, six Intel and AMD processor models drew identical pictures (X-04, [evidence](evidence/x04-software-pictures.md)). Repeat runs on one machine were identical even unpinned. The price, under heavy load at 1920 × 1080: 9.6 s a frame instead of 3.3 to 3.9, and 148 s to a saved picture instead of 55 to 70. `LP_NATIVE_VECTOR_WIDTH=128` crashed the renderer.
- **Capture.** With exposure and simulation time frozen, the shell waits until no shader, tile or mesh work is pending, then draws four frames and saves the last.
- **Time.** We budget 50 s a view, about 12 s a frame. This simple scene should take 2.4 s at 1280 × 720 (0.9 s measured unpinned).

Frame time, stutter, Metal, driver faults and beauty need section 6. **Depends on the engine choice.** We found no working report of Unreal 5 on software Vulkan; it would need rented graphics machines.

## 6. Real hardware and people

| Machine | Good for | Not for |
|---|---|---|
| Rented Linux, Tesla T4 | A real driver | Frame rates: an old data-center card |
| Rented Mac | Apple silicon hashes, Metal errors | Frame rates: its virtual graphics device lacks [mesh shaders](https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/wgpu-hal/src/metal/adapter.rs) |
| Windows gaming PC (none yet) | Players' frame rates | Metal |
| Windows 10 machine (none yet; GitHub's price list has none) | Showing that the nightly build still starts there, until Puyang decides on Windows 10 (PLT-01) | Frame rates |
| Puyang's Mac mini (M6, 16 GB) | Metal frame rates, feel, the 10 GB memory limit | Unattended work; battery and laptop heat |

**Frame-time gate.** A benchmark mode in `helio-game` replays recorded flights. From Orbit and return, a gate or release is blocked if it misses a budget in [08](08-platforms-and-performance.md) on a rented or bought gaming PC (PLT-05). Until then we gate on counts: draw calls, tiles, bytes uploaded, pipelines created, core work. The first public build needs a PC that is always the same one. From then on a release is also blocked if its median of three runs is slower than the last release by over three times that PC's measured spread.

**Puyang's Mac.** By default Puyang opens the nightly build (macOS asks first as long as it isn't signed), runs the benchmark with one button and sends back the result. The Mac is connected so that a thread can build and measure merged code or our own branches there, never a stranger's. We don't register it with GitHub as a build machine: the repository is public, and untrusted code can take over such machines ([GitHub](https://raw.githubusercontent.com/github/docs/main/content/actions/reference/security/secure-use.md)).

**Signing.** macOS blocks downloaded apps that Apple has not scanned, or notarized, [until the user overrides it](https://support.apple.com/en-us/102445). So what goes to players with a Mac is signed and notarized. Until the Stand is judged, that is the frozen build and perhaps a repair or two, and Puyang's Mac mini signs them: the key of a certificate for test builds ([Apple allows five](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/)) stays in that Mac's keychain, and Puyang allows each use of it. It signs only what was built from a commit on `main`, with a script from the repository. TST-17 asks that nightly builds are signed as well. Whether their key then lives on GitHub, usable only by the job on `main`, is decided when they are set up. Until then the guard refuses the word `secrets` everywhere (section 7).

Every signed copy shows the name of the account's holder, also to players. So none leaves the Mac before Puyang has agreed to that. And none goes on GitHub without a second yes, because there anybody with an account can download what a run hands back. The release certificate stays with Puyang and never goes on GitHub, because all our threads work through Puyang's account and could create a release tag themselves.

**People.** At each milestone Puyang plays a fixed list of moments and newcomers test the teaching. A session is never waived. Nobody has yet been asked to find those newcomers, which the game design calls its largest gap (13.2).

## 7. Build servers and cost

**Decision.** GitHub Actions on a public repository, on Puyang's personal account with the free plan. Puyang decided on 2026-12-26 that the game is open source. On a public repository GitHub's standard machines are [free and unlimited](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), and the free plan can [make checks required](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) before a merge. **Rejected.** A paid plan: its larger machines cost money on public repositories too, and its path rules give nothing while we are one user. GitHub's merge queue: it needs an organization, so Puyang would have to move the repository. It runs the workflow file of the change and not that of `main`, so a change could edit its own guard, and it sets no states. It would save about thirty lines of ours.

**The machines** have 4 cores and 16 GB of memory (Linux, Windows and ARM), or 3 cores and 7 GB (Mac). The whole `verify` with Bevy fits on each of them. It takes 2.6 GB of disk, and about 85 GB are free.

| `cargo xtask verify`, measured on 2026-12-26 | From nothing | With everything built |
|---|---|---|
| Linux | 11 min | 1 min |
| Linux on ARM | 10 min | 1 min |
| Mac | 15 min | 2.5 min |
| Windows | 25 min | 8 min |

On Linux it also checks the plan of our work, with `python3 docs/production/checks/plan.py` and Python 3.11 or newer. Two changes that are each right can together leave a check with no owner, or with two, and the merge job sees that before it merges the second.

Another step runs the scripts of the design documents, `check_*.py` in the folders `checks` below `docs/design/` and `docs/direction/` (`cargo xtask scripts`). They hold the documents against each other. On 2026-12-30 a table of one document had changed, a rule of another stood on it, and nobody had run the script that says so. Four of the scripts need `numpy` or `scipy`. GitHub's machines have both, in the versions of `.github/python.txt`, and a script that misses one there fails. Any other machine leaves it out, and `verify` names it.

The night also runs the scripts of `docs/simulation/`, and `check_engine_and_tank.py` and `check_families.py` (`cargo xtask scripts --all`, about 5 minutes). They print numbers and count misses, which somebody has to compare with the text, and none of them fails for a number. So the night sees only whether they still run. On 2026-12-30 one didn't, `check_mission_static_firing.py`, because another script had changed whose text it borrows.

So a change is tested on the two Linux machines, side by side, with the prebuilt libraries of section 8. Mac and Windows are for the night. Only the Linux machine that isn't ARM gets Mesa's driver, which draws without a graphics card.

**Each night** all four test `main` from nothing, Mac and Windows without the slow tests, whose pictures need Mesa's driver. On 2026-12-29 that took 9 to 13 minutes on ARM, 22 on the Mac, 31 to 46 on Linux with the slow tests, and 31 to 48 on Windows. There about 30 of the 48 went into building everything for the lints and the tests, and 9 into TST-01 and TST-02, which plant thousands of small files. Each machine keeps for a week what it found about every row, as `results-linux`, `results-arm`, `results-mac` and `results-windows` on the page of the run. `quick.json` in it is the `results.json` of `verify`, `slow.json` that of the slow tests, and `same-bits.txt` its sheet of our flights, which a last job compares (section 3). GitHub hasn't always got a Mac free, as on that same evening. The Mac's job then ends after 15 minutes without having begun, and the comparison names the missing sheet. Starting the failed jobs of that run once more is enough.

**Strangers' code.** It runs only on GitHub's machines, only after one of us has read that very commit and started the merge job on it, without secrets and with a token that can only read. No workflow of ours starts by itself for a pull request. A stranger's pull request can bring a workflow of its own, so a repository setting asks for our approval of every run for an outside contributor (Puyang switched it on, 26 December 2026). Nobody approves one, because our merge job is what tests a stranger's change. A run of its own would prove nothing: any job in it can be called `merge job`, and the rule on `main` can't tell it from ours. A machine of ours is never registered with GitHub (section 6).

**Workflow files.** The guard reads each file in `.github/workflows/` and refuses what would open one of these doors:

- a start that isn't `workflow_dispatch`, `schedule` or `push`, each on a line of its own under the one line `on:`
- a machine that isn't named as `runs-on: ` and one of GitHub's own (`ubuntu-24.04`, `ubuntu-24.04-arm`, `windows-2025` or `macos-15`), on a line of its own with nothing computed
- the words `pull_request_target`, `workflow_run`, `issue_comment`, `workflow_call`, `self-hosted`, `secrets`, `write-all` and `BASH_ENV`, small or in capitals, anywhere but in a line that is a remark. A remark that holds `${{` is searched for them too, because GitHub puts something in its place also in a script
- the keys `container` and `services` anywhere, and `shell` with anything but the plain word `bash`, because they bring other people's programs along
- `${{` in a script, because GitHub puts its text there before the shell reads the script, so the title of a pull request could become a command. It comes in through `env`
- a step of other people that isn't `actions/checkout`, `actions/upload-artifact` or `actions/download-artifact` with the 40 digits of its commit
- a file without the lines `cache-mode: none` and `permissions: {}` at its top level, or with a second one or another `cache-mode`: what one run leaves in the cache, a later one would run, and a job may only do what it names itself
- a job with the word `write` outside its scripts that names `cargo`, `rustc`, `xtask` or a script of ours other than `.github/say.sh`. A job is a name and a colon on a line of their own under the one line `jobs:`. What else such a job runs, such as a program in the repository by its path, only its reviewer can see
- a letter written by its number, such as `\x2D`, also in a script, and the signs that end a line in YAML and in few other programs (a carriage return without a line feed, U+0085, U+2028 and U+2029), because they hide the rest
- a line in any form that it doesn't know, because YAML has many. Outside a script it knows a remark, `key: value`, `- key: value` and `- value`. A key holds letters, digits, `_` and `-`. A value is nothing, a text that ends on its line, with or without quotes, a list of plain words such as `[make, linux]`, `{}`, or behind `run:` one of `|`, `|-`, `>` and `>-` with a script below it, further right than the key. So there are no anchors, aliases or tags (`&name`, `*name`, `!name`), no key behind a question mark or in quotes, and nothing in brackets or quotes that goes on in the next line. What stands in a script may look like anything

**Our merge job** takes one change at a time. A thread starts it on `main` with the number of its pull request and the full commit that was reviewed. Naming the commit is the approval, so what is pushed later isn't covered. GitHub's waiting line for runs is the queue. It holds 100, and GitHub cancels a run beyond that without a word.

1. **Make and judge.** `cargo xtask candidate <commit> <file>` runs from `main` and makes the merge of the two, with the text of that file as its message, without checking anything out. Its parents are `main` and the change. It refuses a change that conflicts with `main`, that changes nothing there, or that the guard refuses. Two conflicts it settles by itself, because nobody has to decide anything there. In the list of loosened checks both sides often add lines at the end. If the change does nothing else to it, its lines go below those of `main`. And `Cargo.lock` stands in the order of the names, so two new crates of ours often meet at one place. If the change has the same libraries as the commit it grew from, the job takes `main`'s file and puts in what the change did to our own crates. Whatever doesn't fit there, it refuses, such as a crate that uses a library which `main` no longer has. It refuses one that touches a protected path unless `--technical-director` follows: whoever starts the job says so that the technical director agreed, and names a link to where. The same goes for an update of a library that `xtask` is built from (section 1). It refuses one if a workflow file would come out of the merge neither as `main` has it nor as the branch does, because both changed it or one gave it another name: GitHub takes such a file from the job [only if a branch has the very same one](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps). Its author merges `main` into the branch then. And because every commit of a branch stays readable on `main` for good, it refuses a branch with a commit that isn't on `main` yet and carries somebody's own address, as author or committer, in a name or in its text (only those that end in `@users.noreply.github.com` or `@anthropic.com`, `noreply@github.com` and `git@github.com` pass, and the message doesn't repeat the address) unless `--owner-agreed` follows: whoever starts the job says so that the owner of that address agreed to show it, and names a link to where. An agreement of the technical director doesn't cover that. It also refuses a commit that has no parent and so begins a history of its own. The text of that file, which has the title of the pull request, may never hold such an address. Otherwise it prints three lines: `main=` and `commit=` with the full ids, and `checks=fast` or `checks=full`. The checks are fast only if every file that would change is in `docs/`, ends in `.md`, `.png`, `.jpg`, `.jpeg`, `.svg` or `.webp`, is a plain file for Git, and has a name that no file outside `docs/` holds at the end of a text in quotes, whatever stands before it, as in `"docs/tech/01-architecture.md"`. Only the tables of the register, the `.toml` files in `conformance/register/` but for its manifest, don't count, because they name the document of every check. And only if the commit holds no link and no submodule, which could lead there under another name. That is enough for them, because the programs that read such a file, which are the check of the register, the plan and the scripts of the design documents, are among the fast ones, and a table of checks can't change without the register, which is not in `docs/`. A test that puts such a name together from parts would slip through, and shows in the nightly run of everything.
2. **Test** that commit on several machines at once. Their jobs may run a stranger's code. Each hands back a small folder of results. What a test says there can't be proven afterwards, because the code of the change ran beside it. Whoever reviews a change reads its tests for that. Three machines share the tests that `verify` leaves out: a package of tests that takes minutes says in its `Cargo.toml` that it is slow, the whole package or nothing, so no single row can hide ([register](../../conformance/register/README.md#running)).
3. **Settle.** A job that can only read takes what the machines hand back as data. `cargo xtask settle <file> ...`, run from `main`, reads the results that `cargo xtask conform` wrote on each machine, and sets each target to passing that one of them saw pass for the first time and none saw fail, and to a documented miss if it is as far off as its document says. It refuses the change if a check that is no target was measured on none of them. Only one that needs a graphics card may wait, because GitHub has no free machine with one. Before that, `same-bits settle`, also of `main`, holds the flights against the recorded results of `main` (section 3).
4. **Move.** This job alone may write, so it runs Git and GitHub's own program and nothing that was built from the repository or from a library. It asks GitHub which commit is `main`, and not the other jobs. It makes sure that what was tested is the merge of the two and nothing else, also that a `Cargo.lock` which the job put together differs from `main`'s in nothing but our own crates, and that such a list has the new lines of the change and no other below `main`'s, and puts the new states and the new recorded results on top as a commit of their own, if they change nothing but states in the register and hashes in `baselines/flights.toml`. If the pull request was closed or changed during the test, it stops here. Then `main` moves in one step, or not at all if it has moved since. So a job that is cut off leaves `main` as it was. The rule on `main` sometimes sees a moment late that the job has passed a commit, as twice on 2026-12-30, so the job tries four times within about a minute before it gives up.

A change that fails goes back to its author, with the step that failed. If a machine was lost, the job itself broke, libraries couldn't be fetched, nobody answered whether a library has a known vulnerability, or one that `main` already has got a new advisory, the job says so and doesn't blame the change, unless another check failed too. A change to a workflow file goes in the same way as any other to a protected path. If it changes the merge job itself, whoever was already in line asks again, because their runs still have the old one.

A rule on `main` lets nothing in that the merge job hasn't passed. Nobody is exempt, because all our threads are one user, and only Puyang can change the rule. If the job itself is broken, the technical director puts its status on the repair with a workflow on a branch of its own, where everyone sees that run, and merges by hand. When changes regularly wait longer than an hour, batches of up to four come back into this design.

Minutes are our estimates, builds included. A **lane** is a set of jobs started together.

| Lane | Machine minutes |
|---|---|
| Merge: tests | Linux 20: build 4, rungs 1, 2, 3, 5, 6: 1 + 3 + 6 + 2 + 4 |
| Merge: repeatability | Linux 12, ARM 8, and Windows 15 from The Seat on |
| Merge: shell | Linux 18: build 4, views 10, other checks 4 |
| **One merge run** | Longest job 20 |
| Nightly, The Stand | Linux 60, macOS 20, Windows 50 |
| Nightly, full | Linux 370, macOS 40, Windows 40, and 20 on a rented machine with a graphics card |
| Weekly | Campaign 300, mutation testing 600 in several jobs |
| Release candidate | macOS, Windows, Linux, 60 each |

The weekly campaign is the reference playthrough of section 10 once that exists. In 300 minutes on four cores we expect about 1,200 powered flights at our goal cost per vehicle ([02](02-simulation-runtime.md), section 15), or a century of 100 coasting craft in about 200 minutes, so the playthrough must keep a modest fleet.

**Cost.** Nothing, except the graphics machine (about $31 a month at GitHub's price of $0.052 a minute on 2026-12-25) and perhaps a few dollars of storage. GitHub's page doesn't say whether storage is free for public repositories, so we plan with the free plan's 500 MB of build results and 10 GB of cache. On a private repository the same work would cost about $260 a month at The Stand and $960 with the full pipeline. Rented gaming PCs are not included. The limits are in the [production plan](../production/production-plan.md#9-money).

## 8. Repository, storage and build times

```
crates/        helio-*, sim-*, shell crates, and the programs helio and helio-game
packs/base/    the game's content as text, with the license ledger: a licenses.toml beside the files it covers
.gitattributes keeps Git from changing line ends, so that every machine has the same bytes
conformance/   register/, a crate of acceptance tests in every other folder, and the view list
oracles/       scripts, addresses and checksums (fetch.toml) of reference data
baselines/     recorded hashes            goldens/   approved images
corpus/        old saves and bug reports kept as tests, by checksum
docs/          simulation/, design/, tech/, decisions/
third_party/   pinned patches to other people's code
xtask/         "verify", "verify --fast", "conform", "register --write" and "fetch"; "cargo xtask" lists every check
.cargo/        settings of Cargo, such as the 14 days before a library is adopted (section 9)
```

- **Large files.** GitHub refuses files over 100 MiB in ordinary Git, and [DE440](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/) is 114 MB. `xtask fetch` downloads oracles and corpus files by checksum, from where they were published or from attachments to our releases, whose total size is unlimited. Those attachments are public like the rest. It keeps every file it fetched also outside the repository, in `~/.cache/heliopause/fetched/` under its checksum, and takes it from there the next time. So a clean clone on a machine that was online once needs no connection for them, and an outage where a file was published blocks no merge. The checksum is judged on every read: a spoiled copy is fetched again and never passes. `HELIO_STORE` names another folder. Each night a job runs `cargo xtask fetch` with an empty one in a clean clone, which shows that every file can still be fetched and names each address that failed. Approved images are ordinary Git files of our small test size. We don't use Git's large-file storage: the free plan includes 10 GiB of downloads a month, everyone's copies count, and at the limit [it is switched off until the next month](https://docs.github.com/en/billing/concepts/product-billing/git-lfs). Corpus saves are at most 5 MB (our limit), except one century-long campaign.
- **Compiled libraries.** A first build of Bevy 0.20.1 took 46 processor-minutes and 1.9 GB here; a one-file change took 6 s. So a nightly job tests `main` from nothing and packs what Cargo built of other people's libraries, with their licenses, for Linux, Linux on ARM and a Mac (about 500 MB each) and for Windows (650 MB). The archives are attached to the [release `libraries`](https://github.com/XwK-P/HELIOPAUSE/releases/tag/libraries), which holds nothing to play. Only a run on `main` attaches them, because everybody's later tests link them. The merge job unpacks one before it tests. Cargo builds again what doesn't fit, such as a library that changed that day. An archive fits only where Cargo's own folder has the path that it had when they were built. For the two of Linux that is `/root/.cargo`, as on our threads' machines. There a thread takes it in the folder of its clone, and its first `verify` then took 4 minutes instead of 10:

  ```
  apt-get install -y zstd
  curl -fL https://github.com/XwK-P/HELIOPAUSE/releases/download/libraries/linux.tar.zst | tar --zstd -xf -
  ```

  The other two are for a trial on GitHub's own Mac and Windows, where Cargo's folder is the usual one. With them all tests were built there in 1.5 and 3 minutes: `zstd -dc mac.tar.zst | tar -xf -`.
- **Targets.** `verify --fast` (rung 1, samples of 2 and 3) in 2 minutes, a physics edit to a result in 20 s, a shell edit to a running program in 30 s. Development builds link Bevy dynamically; untried on Windows.

## 9. Known weaknesses of AI authors

| Evidence | Rule |
|---|---|
| Best model finished 18.5% of 69 long tasks ([study](https://arxiv.org/pdf/2611.07166)) | One task is one mergeable step, never started on a failing base |
| In 52% of failed steps the model claimed completion and named no problem (same study) | Only the merge job closes a task. Milestones are lists of ids, compared by script |
| Best score 37% on art in a game-building test ([study](https://arxiv.org/pdf/2606.17861)) | Measured data and physical light over invented art |
| Best model resolved 14% of changes to very large systems ([study](https://arxiv.org/abs/2609.37143)) | Small crates, each with a one-page `SPEC.md` naming its governing document |
| Structure worsened in 77% of runs ([study](https://arxiv.org/abs/2603.24755)); feeding complexity numbers back helped ([study](https://arxiv.org/abs/2611.23817)) | Size limits and cleanup |

- **Size** (our starting values). At most 60 lines and a complexity score of 15 per function, 800 lines per file, 10,000 per crate. A crate over that, or over 30 s for a clean debug build on the 4-core machine, is split into `<crate>-<part>`.
- **Cleanup.** A weekly task simplifies code; the total over the limits may not rise from week to week.
- **Libraries.** Exact versions, adopted once 14 days old unless they fix a security hole. A new one, or a new version, needs a line in `docs/decisions/`.
- **Depends on the engine choice.** Bevy's last three releases came three to five months apart with 70 to 120 migration items each (our count). We upgrade at most once between our releases. Bevy accepts [no AI-authored commits](https://bevy.org/learn/contribute/policies/ai/), so our fixes live in `third_party/`, each with a test. The copy goes in first, and the `[patch]` that switches it on is a change of its own, because the guard protects it. Under Unreal we would stay on 5.9.

## 10. Releases

- **One main line.** Changes live at most two days. One that fails nightly is removed first and studied after.
- **Who ships.** Puyang signs a release, after rungs 8 to 10 pass and the release's scenario list completes headlessly. The test author writes its Procedures, judged by published flight figures. For the first slice the list is the three gates and the 120 AU probe; from the first public build it is the whole game, static fire to the heliopause crossing, through the commands a player uses ([game design](../design/game-design-document.md) 10.1).
- **Reference bookmarks.** That playthrough also writes the starting points for later eras that each release ships (game design 6.9), about 55 MB each. It is made again for every release, so a shipped bookmark never needs converting. A physics change that breaks its Procedures must repair them.
- **From the first public build.** Release branches take fixes only. Steam's `nightly` and `candidate` branches need passwords; `previous` keeps the last release.
- **After release.** A crash report (04) joins the corpus with its fix only if the player agreed to publish it, because the corpus is public. Otherwise we rebuild the fault as a test of our own. If campaigns are lost, our target is the previous build back in 24 hours and a fix in 3 days. Usage data is opt-in and holds no names, account ids, paths or typed text.

## Acceptance checks

| Id | Check |
|---|---|
| TST-01 | A change that touches a protected path and any other path but `docs/` and `Cargo.lock` can't be merged, nor one that touches a protected path and changes a library already in the lock file, nor one that relies on its own edit of the guard. The nightly list names every commit on `main` that touched a protected path. |
| TST-02 | Every check id in the documents is in the register. An unknown id, or a limit written inside a conformance test, fails the build. |
| TST-03 | Every row of section 3 gives the same hashes and `helio-math` bits. |
| TST-04 | An unlabeled change that alters a baseline is refused. Changing core source, the lock file or the compiler changes the core version; changing only `packs/base` doesn't. |
| TST-05 | Every corpus save meets SAV-09 and runs a simulated day without a fault; reloading halfway gives the same final hash. |
| TST-06 | `helio` returns the documented exit code for each outcome in section 4. A wrong request to `helio drive` gets an error and changes nothing. |
| TST-07 | For rungs 2 to 6, the `repeat` command gives the same value and hash on a second machine. |
| TST-08 | Drawing the view list twice with the same machine image and instruction level gives identical pixels. |
| TST-09 | Blacking out 4 × 4 lit pixels of a craft exceeds the image limit; redrawing the unchanged scene doesn't. |
| TST-10 | A case that a number was tuned to, listed as evidence for that model, fails the build. |
| TST-11 | With libraries ready, `verify --fast` takes at most 2 minutes on a thread's own 4-core cloud machine, and 95 of the last 100 batches that passed first time took under 30 minutes on GitHub's free machines. |
| TST-12 | A library with a disallowed license, a known vulnerability or no decision record fails the build. |
| TST-13 | No job from an unmerged change can run on a machine we registered ourselves. |
| TST-14 | A failing "passing" id blocks a merge, a failing "target" doesn't, and a target that passes becomes "passing". |
| TST-15 | In a two-hour scripted session without Steam or consent, the game opens no socket. |
| TST-16 | A release tag can't be built until its scenario list completes headlessly. From the first public build that includes one campaign from static fire to crossing, and every shipped bookmark opens and runs a simulated year. |
| TST-17 | macOS's own assessment tool accepts the nightly build on a fresh Mac. |
| TST-18 | A clean clone and one `xtask fetch` reproduce every oracle and corpus file by checksum. |
| TST-19 | Every night from The Seat, and before each release, automated runs with mouse and keyboard alone, and with a gamepad alone, reach every control that PLT-08 ([08](08-platforms-and-performance.md)) covers by then, at each text size. No text is cut off or covered. |

## Open questions

| Question | Who decides |
|---|---|
| Is a bought or rented Windows PC acceptable from The Seat on? | Puyang |
| Are pinned pictures identical on two processor models, and how long does a real view take? | First experiments |
| Does the data collection meet privacy law where we sell? | Puyang, with a lawyer |

## Sources

- GitHub [machine prices](https://raw.githubusercontent.com/github/docs/main/content/billing/reference/actions-runner-pricing.md), [storage prices and included use](https://raw.githubusercontent.com/github/docs/main/content/billing/concepts/product-billing/github-actions.md), [merge queue plans](https://raw.githubusercontent.com/github/docs/main/data/reusables/gated-features/merge-queue.md), [path rule plans](https://raw.githubusercontent.com/github/docs/main/data/reusables/gated-features/repo-rules.md), [file limits](https://raw.githubusercontent.com/github/docs/main/data/variables/large_files.yml), [release attachments](https://raw.githubusercontent.com/github/docs/main/content/repositories/releasing-projects-on-github/about-releases.md). The $4 seat is from [a third-party listing](https://costbench.com/software/developer-tools/github/).
- [Apple membership](https://developer.apple.com/support/enrollment/), [FLIP](https://raw.githubusercontent.com/NVlabs/flip/main/README.md), [core-math](https://raw.githubusercontent.com/jdh8/core-math/main/README.md), [Bevy migration guides](https://bevy.org/learn/migration-guides/0-19-to-0-20/), [Steam branches](https://partner.steamgames.com/doc/store/application/builds).
- Measured here: 4 virtual cores, Intel Xeon 2.8 GHz, no graphics card, shared with other work; Bevy 0.20.1, Mesa 25.2.8. Treat times as ±50%. Pixel and hash comparisons do not depend on load.
