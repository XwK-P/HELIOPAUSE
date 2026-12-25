# Saves and replay

One campaign is one file. The game saves by itself, in any situation, without pausing. After a crash the player should lose about a second of input and wait up to half a minute (targets, untested). Old campaigns open in every later version: the past stays as recorded, and the new version computes the future. Flights are shared as recordings; vehicles, Procedures and Scenarios as plain text. We estimate 86 MB for a century-long campaign against a target of 100 MB, but that rests on a vehicle size nobody has measured. A rewind returns the whole campaign to a Commit Gate, as the [game design](../design/game-design-document.md) asks (its section 5.9). One consequence is ours: a curious player can read hidden flaws in the file.

Status: draft for review, 2026-12-25

[02](02-simulation-runtime.md) defines the World, anchors, scenes and flight jobs. "Measured here" means a throwaway test on a shared 4-core 2.8 GHz cloud machine (timings ±50%). Nothing here depends on the engine choice.

## 1. Decisions and order of work

| Topic | Decision and reason | Rejected |
|---|---|---|
| Campaign file | SQLite: atomic writes that survive crashes and power loss, readable with [standard tools](https://sqlite.org/appfileformat.html) | Our own format: crash safety is hard |
| Encoding | Protobuf compressed with zstd: mature rules for changing a format | `rkyv`, which needs an unchanged layout |
| Saving | Automatic. With Permanence off the player can also keep named saves, which are copies of the file | Named saves as the only way to save: a crash would cost whatever came after |
| Hidden flaws | Stored, because a later version may draw differently | Recomputing them from the seed |

| Milestone | What is built |
|---|---|
| The Stand | File, hashes, autosave, recovery, history hand-off |
| The Seat | Rewind, Inquiries, contact rebuilds, recordings, internal bug reports |
| The Handover | Flight jobs and running Procedures in saves |
| Orbit and return | Saves under warp, backups, bookmarks |
| First public build | Old-save corpus, checksums, ground patches, shared files, cloud copy |
| First update | Conversion, playback across versions |

## 2. The campaign file

```
saves/first-light.campaign     the open file, plus SQLite's -wal and -shm files while playing
saves/first-light.backups/     closed copies          saves/first-light.era1.campaign   a bookmark
cloud/first-light.campaign     a closed copy, the only one synced
recordings/*.rec               shared/*.share.toml    reports/*.bundle
```

These sit in the per-user application data folder, not in Documents, where a sync tool can [make a corrupt copy](https://sqlite.org/howtocorrupt.html). Only `helio-save`, which is outside the core, opens them.

| Table | Holds |
|---|---|
| `campaign` | One row: name, seed, campaign rules, file version, list of closings (section 11) |
| `snapshot` | One row per saved World: kind, time, last command and history row included, core version, hashes of static data, World and blob list, verified or not |
| `snapshot_part`, `blob` | Encoded parts of each object. Equal parts are stored once |
| `command` | One row per real second: the clock reached, and commands from outside the World. A Procedure's own commands are events, because a replay issues them again |
| `checkpoint` | World hash and a hash per object, every 60 simulated seconds in Live and at each snapshot |
| `event`, `event_cause`, `flight`, `trace` | History: events and their causes, a row per flight, thinned telemetry and past trajectories |
| `flight_job` | Record, timeline and one kept state per delegated flight in progress; results waiting for launch |
| `recording` | Recordings (section 10) and the evidence of Inquiries |
| `definition`, `pack` | By hash: text of everything built or run, compiled Procedures, certified tables. Content packs in use |

Anything a rule reads is in the World. Of the game's Record, that is Heritage (with Envelopes and certifications), the Atlas, and which Inquiries are open. The Chronicle is history, which leaves the World through one call:

```rust
impl Runner { fn take_history(&mut self) -> HistoryBatch; }      // see 01, section 4
struct HistoryBatch { first_row: u64, events: Vec<Event>, flights: Vec<FlightRow>, samples: Vec<SampleBlock> }
struct Second { reached: SimTime, commands: Vec<Stamped>, definitions: Vec<Definition>, history: HistoryBatch }
```

`helio-save` writes one `Second` per real second in one transaction, even when nothing happened. The World keeps only the event ids of open faults, the next row number and a running hash of all rows, so equal World hashes mean equal histories. Re-simulating gives the same row numbers, and rows already in the file are skipped. A copy starts with an empty batch. A job's rows join the campaign as its clock passes them; a rehearsal's are discarded.

## 3. What a snapshot holds

| Part of a vehicle | Contents | Changes | Estimate |
|---|---|---|---|
| `truth` | Serial number, hidden flaws and limits | Never | 8 kB |
| `wear` | Accumulated wear, plus counters: cycles, firing seconds, thermal cycles, dose, peak loads | With use | 13 kB |
| `state` | Motion, tanks, temperatures, bending, estimates, running Procedures, timers, values passed between fast and slow models | Constantly | 5 kB |

Sites, crew, belief, messages and the clock are objects too. A field marked neither saved nor cache doesn't compile.

| Also present at run time | Treatment |
|---|---|
| Scene | Saved, with its local origin and contact timers. Members are stored relative to the origin, so nothing is rounded at 120 AU |
| Coasting craft | Saved at its anchor with its step size, then stepped again to the clock. The integrator may remember nothing else |
| Contact library's memory | Rebuilt, as below |
| Look-ahead, found events, mode shapes, predictions, views, terrain | Caches. Emptying them changes no result |

**Contact is rebuilt at fixed moments (provisional).** Rapier remembers its last solution between steps. Copies in memory clone that; files don't hold it. Instead, the contact world is rebuilt from our own state at a whole simulated second, whether or not anyone is saving: the first one when no contact in that scene has begun or ended for one second, or after 10 s in any case. A snapshot during contact waits for a rebuild. The World hash never covers Rapier's memory.

| Measured here: landers on legs, 1 ms steps | Result |
|---|---|
| Copied in memory at 98 moments of a 120 t touchdown | All bit-identical 1.5 s later; 26 µs per copy |
| Saved at a rebuild and resumed (four of 27.6 t) | Bit-identical |
| One rebuild within a second of touchdown (27.6 t and 120 t) | Changes the landing's peak leg load by up to 5.7%, peak contact force by up to 7.5% |
| One rebuild later than that | Leg load moves briefly by about 0.2% of the peak |

The third row is why we rejected a rebuild at every whole second: saving could cause or prevent a broken leg. Slow creep on slopes stops when a craft settles and is frozen to its support. Docking latches and rough ground are untested. If the rule fails there, we would save the solver's impulses in our own format, which needs a small patch to Rapier. Its own snapshot is ruled out because [later versions may not read it](https://raw.githubusercontent.com/dimforge/rapier/master/CHANGELOG.md).

**Encoding rules.** A released message only gains fields, and removed field numbers are [never reused](https://protobuf.dev/best-practices/dos-donts/). New fields are `optional`, and the code states what "missing" means. Names carry units. Real numbers are stored bit for bit, and NaN is refused. An incompatible change makes a new message version and one function that converts from the previous one.

**There are two hashes.** The World hash walks named fields in memory, because [Protobuf output is not canonical](https://protobuf.dev/programming-guides/serialization-not-canonical/). The blob hash (BLAKE3) finds damage and duplicates in stored bytes. Display names and notes are saved but not hashed; text inside definitions and Procedures is.

## 4. Autosave and crash recovery

An autosave happens every 60 s of real time at 1x, every 30 s at higher warp, after each flight and on quitting (our choices). The newest two are kept.

| Step | Thread | Cost, measured here |
|---|---|---|
| 1. Copy the World | Simulation | 0.03 ms for 128 MiB, then 2.5 ms when 5% of it changes. We expect up to 5 ms for a 12 MB World, spread over the steps that change it |
| 2. Encode, hash and compress changes | Save | 45 ms for 8.9 MB, encoding not included |
| 3. Write in one transaction | Save | 34 to 47 ms on the cloud disk |
| 4. Read back, compare the World hash, mark verified, drop the oldest and blobs nothing else uses | Save | 40 ms |

**Recovery** loads the newest verified snapshot, re-applies later commands and advances to the last clock reached. Saved flight-job results are reused, so the autosave interval bounds the wait. Our target is 30 s.

| What went wrong | What happens |
|---|---|
| Crash or power loss | Recovery |
| Recovery crashes too, or the game was updated since | Offer the snapshot alone and say how much play is lost. No core version re-simulates another's commands |
| A blob or World hash doesn't match | Use the next older snapshot |
| SQLite's `quick_check` fails | Open the newest backup and keep the damaged file for a report |
| The disk is full | Keep playing, warn, and delete nothing until a new save is verified |

SQLite runs with `synchronous=FULL`, and `fullfsync` on macOS, because faster settings [can lose recent transactions](https://sqlite.org/wal.html) in a power cut. Every page carries a [checksum](https://sqlite.org/cksumvfs.html) (cost unmeasured), so `quick_check` also catches damaged history. Backups are compact copies made with [`VACUUM INTO`](https://sqlite.org/lang_vacuum.html): one from each of the last three sessions and one from before each of the last two updates, about 500 MB at most. They hold only the newest three gates.

## 5. Rewinds, Inquiries and bookmarks

While the player watches or flies a flight, the game keeps a copy of the World in memory every 10 s for the last five minutes (our choices).

| Kind | Made when | Kept |
|---|---|---|
| Gate | Any test or flight passes a Commit Gate, watched or delegated | Until the player accepts that flight's result. The starting gate of a flight under way is always kept; of all others, 24 at most (our choice) |
| Named save | The player asks, or loads another save | Until the player deletes it, as a separate file |
| Bookmark | An era's capstone | Forever, as a separate file that opens as its own campaign |

**The limit matters once dozens of flights are under way for years.** Beyond it the oldest later gates of delegated flights go first, and never a gate of the flight the player is on. The flight's page shows which gates remain. A gate takes up to 9.6 MB (section 6), so 24 take 230 MB and fifty starting gates 480 MB, on this computer only. The cloud copy and the backups hold the newest three, so on a second computer older gates are missing, and the page says so.

If contact delays a gate's snapshot, the last savable copy in memory is written with the commands up to the gate.

**A rewind restores the whole campaign, because there is one clock.** The confirmation lists what else will be undone. One transaction restores the snapshot and deletes every later command, history row and recording. The clock holds after a loss until the player accepts it or rewinds. Designs and Procedures written since survive as Bench drafts without evidence. Loading a named save does the same, after keeping the present state as a named save.

**Inquiries never re-fly the campaign from the gate.** Simulation document 15 will define the Last Good Moment. The last copy before it starts a recording that holds that flight, not the whole World. A failed flight job uses its kept states the same way. If the moment is older than every copy, the nearest older snapshot is used.

With Permanence on, neither gates nor named saves are offered, and a bookmark opens only as a new campaign. The game offers a backup only after damage or a bad update. A determined player can still misuse backups, which we accept in a single-player game.

## 6. Size over a century

Our estimates, for 5,000 flights, 50 sites and 300 vehicles of 250 components. A snapshot is 300 × 26 kB, 50 × 64 kB and 1 MB for crew and belief: 12 MB. Its 2.4 MB of `truth` is shared; we assume nothing else is.

| Closed file | Arithmetic | MB |
|---|---|---|
| One autosave and the newest three gates | 4 × 9.6 + 2.4 | 41 |
| Flight table and key events | 5,000 × 1.2 kB | 6 |
| Traces of notable flights | Cap, about 400 × 20 kB | 8 |
| Service histories | 350 active × 12 kB + 3,000 retired × 0.5 kB | 6 |
| Definitions and compiled Procedures | 500 × 6 kB | 3 |
| Recordings | Cap, oldest unpinned dropped first | 10 |
| Delegated flights in progress | 4 × 0.7 MB | 3 |
| Certified tables; ground patches (section 9) | 100 × 20 kB; 100 × 10 kB | 3 |
| Long Shot science | 6 channels, one 4-byte value a day | 1 |
| SQLite overhead | 6%, measured here | 5 |
| **Total** | | **86** |

The file passes 100 MB if a vehicle needs more than about 40 kB. The first remedy is to leave gates out of the cloud copy, which saves about 30 MB. The open file is larger: two more autosaves and results for coming flights bring it to about 112 MB, and all gates, with fifty flights under way, to about 790 MB. Bookmarks and named saves are up to about 40 MB each. Commands need little room, because they are kept only back to the older autosave.

We count nothing for compression. It removed 17% from random test values, a worst case that says nothing about real state.

## 7. Telemetry and the event log

Full-rate telemetry is never stored: 500 channels at 10 Hz and 4 bytes would be 72 MB an hour. The limits below are our choices.

- **Traces keep shape, not samples.** A point is stored only when a straight line between its neighbors would miss by more than 0.25% of the instrument's range. Extremes are exact.
- **Allowances are fixed:** 20 kB for a notable flight (a first, a failure, flown by hand, or pinned) and 12 kB for the service life of a vehicle or site. When one is full, the tolerance of its older half doubles. At the 8 MB cap, the oldest flights are thinned. Other flights keep only their row and key events.
- **Repeated events are counted** on one row. One KSP2 save held about 1.7 million log entries, [33 of them unique](https://forum.kerbalspaceprogram.com/topic/213186-save-files-becoming-extremely-huge).
- **A failure's chain of causes is never dropped,** and each event carries the numbers that explain it.

## 8. Loading

1. Check the file's version and run `quick_check` (10 ms on 24 MB, measured here without checksums).
2. Decode the newest verified snapshot, build the World and compare its hash. After a conversion that hash can't match, so blob hashes prove the bytes and section 9's checks guard the conversion.
3. Load terrain for every scene in contact, wait for it, and rebuild contact.
4. After a crash, recover, comparing each checkpoint.

Our target for steps 1 to 3 is 2 s on the reference machine ([08](08-platforms-and-performance.md)).

## 9. Carrying saves across versions

**A campaign from any public release opens in every later one.** The old file is first copied to backups. An older game refuses a newer file with a clear message.

Snapshots are converted one version at a time, by steps never edited after release, and a new snapshot is taken at once. A physics crate whose model changes supplies the step for its own fields. The game checks that mass, momentum, energy and stocks are kept. New hidden properties come from the usual seeded generator. A new kind of wear starts from the counters in `wear`, never from history.

| Situation at the update | Result |
|---|---|
| Coasting, docked or parked | Same position, speed and stocks. The future path may differ slightly |
| Mid-ascent or mid-entry | Continues from the same state. If its model changed, bending and slosh restart at rest and their energy becomes heat |
| Procedure running or waiting | Finishes on the compiled code it started with |
| Craft or Site on ground whose height data changed | Nothing moves, because the save holds the ground beneath it |
| Delegated flight in progress | Its past stays. The rest is recomputed from the kept state |
| Certified Procedure | Stays certified. Its bands, and its table if it has one, are computed again if a model it uses changed. The player is told if a margin has gone negative, and it does not launch unattended until that is resolved |
| Open Inquiry, or a gate | Same evidence and hidden flaws, but a borderline outcome may differ. The game says so |

**Compiled Procedures are saved, and the Procedure machine never changes or drops a released instruction.** The Long Shot's orders run for a century, and a newer compiler lays out code differently, so a saved position would point to the wrong place. An uncertified or edited Procedure meets the newest compiler; a certified one keeps launching the code it was certified with ([05](05-procedures-and-mods.md)). Rejected: saving positions as places in the source, which every later compiler would have to respect.

**Ground patches.** When a craft settles or a Site is built, the save keeps the heights beneath it as physics read them. The height function uses the patch until the object leaves, blended into the installed data at its edge, so physics and drawing agree. Rejected: moving objects onto the new surface, which leaves a leg hanging when the slope changes and pulls joined objects apart.

**Content.** Every definition used is in the file; [06](06-content-and-assets.md) has the rules for adopting new packs. A vehicle works without its mod, with default textures and sounds. A missing world opens the campaign read-only.

**The corpus** gains campaigns made by `helio` at each public release: one per era reached, and every situation in the table.

## 10. Recordings and sharing

`*.share.toml` files hold Articles, Procedures (as source) and Scenarios as text, with everything they need that is not in the base game. A Scenario's starting state is written in units, not taken from a snapshot, so it survives versions.

**A recording (`*.rec`) is a flight-job record plus the player's commands, and it replays as a job.** It also holds motion, traces, events, definitions, ground patches and per-object hashes, so it needs no campaign. A craft that shared a scene with the flight is included whole, with its own commands. If that breaks the size limit, the recording is playback only. We estimate 1 MB for 45 minutes flown by hand.

| | Re-simulation | Playback |
|---|---|---|
| Works with | The same core version and static data, on any platform | Any later version |
| Shows | Everything, at full rate | Recorded motion (within 1 cm and 0.05°), traces and events |
| Can branch | Anywhere | Only from the starting state, converted like a save |
| Proof | Every object's hash at each checkpoint | None |

The game re-simulates when it can, and otherwise plays back and says so. Rejected: shipping old cores, because each would need support forever.

**A stranger's file** only shows its contents until the player imports it.

| Threat | Defense |
|---|---|
| Hidden code | A Procedure runs only in its own machine, with counted instructions and no file or network commands ([05](05-procedures-and-mods.md)), on the vehicle the player assigns |
| Files that unpack or build to an enormous size | Limits checked before memory is reserved (our starting values). Text: 4 MB, 32 nested levels, 10,000 definitions. Recordings: 64 MB packed, 256 MB unpacked, 16 MB per chunk. `helio-shape` caps parts, triangles and build time |
| Bad values, paths, links | Out-of-range numbers and dangling references are refused. The formats have no paths or links |
| Parser flaws | Readers are in Rust, including the [zstd decoder](https://docs.rs/ruzstd), and are fuzzed (fed damaged input) nightly |

Campaigns are not a sharing format. Players may still copy them, so each is opened with SQLite's [settings for untrusted files](https://sqlite.org/security.html).

## 11. Cloud saves and bug reports

**Depends on the store.** Steam, the reference case, limits one write call to 100 MB and warns above [256 MB](https://partner.steamgames.com/doc/features/cloud), so our 100 MB is a target, not a wall. Only the closed copy made on quitting is synced. Each closing adds a random id to a list in the file. If one copy's latest id is in the other's list, the other is newer and is used. Otherwise both are kept and the player is told.

**A bug report (`*.bundle`, same layout as `.rec`) replays exactly.** It holds the older autosave and everything since, the current flight's recording, definitions, data hashes, hardware and system versions, and any error and call stack. It holds no memory dump, account, computer name or file path. The player sees the contents before sending and can blank display names and notes, but not text inside designs and Procedures. `helio replay` finds the first checkpoint, object and tick that differ. For every public build we keep `helio` on all three platforms and its planet data, stored by content so that a release adds only changed tiles.

## Acceptance checks

| Id | First due | Check |
|---|---|---|
| SAV-01 | Stand | Random Worlds with every field varied keep their hash through save and load |
| SAV-02 | Stand, then each milestone | Saved, loaded and run for a simulated day, a World matches one never saved: static fire, ascent, legs in contact, Coast, Campaign, a delegated flight whose seat is taken after loading, a Procedure mid-wait and mid-loop, docking at 120 AU |
| SAV-03 | Stand | Autosaves and emptied caches at 200 random moments leave the final hash unchanged |
| SAV-04 | Stand; warp at Orbit | Killed at 1,000 random moments, at 1x, 100,000x and 10,000,000x, with and without input, the game recovers in 30 s to a clock within 1 real second of the kill. The hash equals the uninterrupted run's there, and no history row is missing or doubled. The same holds if unflushed writes are lost |
| SAV-05 | Orbit | On the reference machine with a 12 MB World, each of 200 autosaves adds at most 5 ms to the simulation thread and puts no frame over budget. Loading steps 1 to 3 take at most 2 s |
| SAV-06 | Public build | In 10,000 copies with one random byte changed, the game loads the right World and history or reports damage |
| SAV-07 | Orbit, with generated vehicles | A scripted century of 5,000 flights and 300 vehicles closes under 100 MB |
| SAV-08 | Seat | Rewinding to any kept gate, during the flight or after it, gives that gate's hash, and no command or history row is later. With 30 flights under way and four gates passed by each, all 30 starting gates and 24 others remain, and the flight being flown has all of its own |
| SAV-09 | First update | Every corpus campaign opens with mass, momentum, energy (heat included) and stocks equal to one part in 10¹², and its original file unchanged |
| SAV-10 | Seat | A disk that fills at any step of saving or upgrading leaves the last good save loadable |
| SAV-11 | Public build | After the ground is raised 5 m, tilted 10° or roughened, a parked lander, two craft joined by a hose and a Site have not moved |
| SAV-12 | Public build | Each fault in section 4, caused on purpose, gives the stated result. An older game refuses a newer file. The stated backups exist and open |
| SAV-13 | Seat | Deleting all history rows does not change the hash a simulated year later, even across a format upgrade |
| SAV-14 | Seat | A recording made on any platform matches every object hash on the other two |
| SAV-15 | First update | Recordings from past releases play within the stated tolerances of full-rate motion kept in the corpus |
| SAV-16 | Public build | Each file reader survives 24 processor-hours of fuzzing with no crash, no run over 10 s and no use above 512 MB. A file one step over a limit in section 10 is refused by name |
| SAV-17 | Public build | A shared Article, Procedure or Scenario keeps its hash through export and import. Importing opens no network connection and writes only inside the game's folders |
| SAV-18 | Public build | Two diverged cloud copies leave two playable campaigns |
| SAV-19 | Seat | A bundle contains no user name, computer name or path, and blanking display names changes no hash |
| SAV-20 | Seat | The first complete vehicle encodes to at most 26 kB, and a routine flight adds at most 1.2 kB of history |
| SAV-21 | Seat; docking in II | For touchdown, bounce and latch from 5 to 500 t, a rebuild at any moment the rule allows moves no load by more than 1% of its peak |
| SAV-22 | First update | A Procedure saved mid-wait and mid-loop in one release issues the same commands in the next |
| SAV-23 | Seat | Each reference failure leaves an Inquiry recording that starts at or before its Last Good Moment and, re-simulated unchanged, fails the same way |

## Open questions

| Question | Who decides |
|---|---|
| May hidden flaws be readable in the file? We assume yes: hiding them would only slow a determined player | Game design |
| How large is a real vehicle? | First complete vehicle (SAV-20) |
| Does the contact rule hold for latches, rough ground and over 120 t? | `sim-surface` owner, by experiment (SAV-21) |

## Sources

Links are inline. Also used: SQLite [settings](https://sqlite.org/pragma.html); [rkyv](https://raw.githubusercontent.com/rkyv/rkyv/main/rkyv/src/lib.rs); [Factorio](https://cf-www.factorio.com/blog/post/fff-270), which also tests that saving and loading change nothing. Contact tests: Rapier 0.36.1 (`f64`, `enhanced-determinism`), landers with four sprung legs on flat and 5° slabs at Earth and Moon gravity, leg load taken from the hull's acceleration.
