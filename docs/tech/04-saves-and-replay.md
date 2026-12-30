# Saves and replay

One campaign is one file. The game saves by itself, in any situation, without pausing. After a crash the player should lose about a second of input and wait up to half a minute (targets, untested). Old campaigns open in every later version: the past stays as recorded, and the new version computes the future. Flights are shared as recordings; vehicles, Procedures and Scenarios as plain text. We estimate 96 MB for a century-long campaign against a target of 100 MB, but that rests on a vehicle size nobody has measured. A rewind returns the whole campaign to a Commit Gate, as the [game design](../design/game-design-document.md) asks (its section 5.9). One consequence is ours: a curious player can read hidden flaws in the file.

Status: approved by Puyang, 2026-12-25

[02](02-simulation-runtime.md) defines the World, anchors, scenes and flight jobs. "Measured here" means a throwaway test on a shared 4-core 2.8 GHz cloud machine (timings ±50%). Nothing here depends on the engine choice.

## 1. Decisions and order of work

| Topic | Decision and reason | Rejected |
|---|---|---|
| Campaign file | SQLite: atomic writes that survive crashes and power loss, readable with [standard tools](https://sqlite.org/appfileformat.html) | Our own format: crash safety is hard |
| Encoding | Protobuf compressed with zstd: mature rules for changing a format | `rkyv`, which needs an unchanged layout |
| Saving | Automatic. With Permanence off the player can also keep named saves, which are copies of the file with every gate that section 5 always keeps and the newest three others | Named saves as the only way to save: a crash would cost whatever came after |
| Hidden flaws | Stored, because a later version may draw differently | Recomputing them from the seed |

| Milestone | What is built |
|---|---|
| The Stand | File, hashes, autosave, recovery, history hand-off, rewind, Inquiries, recordings |
| The Seat | Saves during contact, internal bug reports |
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
| `campaign` | One row: name, seed, file version, list of closings (section 11) |
| `snapshot` | One row per saved World: kind, time, last command and history row included, core version, hashes of static data, World and blob list, verified or not |
| `snapshot_part`, `blob` | Encoded parts of each object. Equal parts are stored once |
| `command` | One row per real second: the clock reached, and commands from outside the World. A Procedure's own commands are events, because a replay issues them again |
| `checkpoint` | World hash and a hash per object, every 60 simulated seconds in Live and at each snapshot |
| `event`, `event_cause`, `test`, `call`, `inquiry`, `trace` | History: events and their causes, a row for each test or flight, each Call and each Inquiry once it is closed, the predicted trace and band shown at each gate, thinned telemetry and past trajectories |
| `flight_job` | Record, timeline and one kept state per delegated flight in progress; results waiting for launch |
| `recording` | Recordings (section 10) and the evidence of Inquiries |
| `definition`, `pack` | By hash: text of everything built or run, compiled Procedures, certified tables. Content packs in use |
| `draft` | The Bench's drafts of designs and Procedures, as text, with their names. No World hash covers them, and a rewind keeps them. An edit is written with the next second, though it is not a command |

Anything a rule reads is in the World. That includes the four campaign Rules (Permanence, hardware surprises, navigation errors, pace). Changing one is a logged command, so a rewind or a replay brings back the Rules in force at that moment. Of the game's Record, that is:

- the Atlas, certifications with their points and with the bands of the last flight of each, and of Heritage what a rule needs: for each block and subsystem how many tests and units were kept, and the conditions they reached;
- the facts, each something that has been done for the first time, with the test that showed it ([design of the Record, 10.3 to 10.5](../design/record/10-the-chronicle.md#103-facts-and-why-the-world-keeps-them)), and what counts toward a capstone while it is under way;
- what the grade of a promise is read from ([design of Sites, 5.8](../design/sites/05-people-and-work.md#58-for-whoever-builds-it)): for each block the Procedures that one of its tests has brought to its end, the days of the last 100 liftoffs, and for each number from 1 to 100 the shortest time in which so many flights left;
- the open rows of tests, Calls and Inquiries, and the list of names that events use;
- the causes of what may still fail, as below.

The rest is history, such as the pages of the Chronicle and every closed row. It leaves the World through one call:

```rust
impl Runner { fn take_history(&mut self) -> HistoryBatch; }      // see 01, section 4
struct HistoryBatch { first_row: u64, events: Vec<Event>, tests: Vec<TestRow>, calls: Vec<CallRow>, inquiries: Vec<InquiryRow>, samples: Vec<SampleBlock> }
struct Second { reached: SimTime, commands: Vec<Stamped>, definitions: Vec<Definition>, drafts: Vec<Draft>, history: HistoryBatch }
```

`helio-save` writes one `Second` per real second in one transaction, even when nothing happened. For every quantity an event can change, the World keeps the id of the last event that changed it, because that is how causes are linked (simulation document 15, PRE-M10). It also keeps the next row number and a running hash of all rows, so equal World hashes mean equal histories.

**No rule reads history,** because only `helio-save` opens the file. Two things in the World make that possible:

- **The row of an open test** collects, while the test runs, all that is needed when its result is accepted: its outcome, the conditions reached, what was used, the readings that belief will take in, and for each limit the worst value and the bad edge shown at the last gate before it.
- **The causes.** These rows are one table of the World, by row number, and belong to no vehicle: a chain runs through commands, Sites and other vehicles, and an Inquiry outlives the vehicle. The row of an event stays as long as the World names it: as the last cause of something, as a contributor to a counter (simulation document 15, PRE-M10), or as an outcome of an open test or Inquiry, or of a flight that was accepted as "contact lost" (section 5). An Inquiry that a second test has joined names the outcomes of both. With each row stay the events that led to it, by links of a tenth or more. With each of all these stay the observations whose report is still to come and, of those whose report has arrived, the first of each kind, with the row of that report. When nothing names them any more, they leave. A vehicle that is scrapped or lost takes only its own names with it. So the walk back from a failure (PRE-M11) needs no file, and a rewind or a bug report brings along what it needs. The same rows are in the history, for the pages of the Record. The list of what could have caused a gap is a rule's business too, because a Commit that changes one of its entries can close an Inquiry ([Record, 5.4](../design/record/05-the-inquiry.md)). So while a test is open, the World also keeps each event of it that the player can see, that the table of possible causes names ([Record, 4.5](../design/record/04-the-why-trace.md)), and that doesn't stand at its reference: at most the latest 1,000 of each test (first figure), so that a flight of months can't fill the World. **The list takes only what the World holds for guilty and innocent alike** (Record, 4.5): of this test those 1,000, and from before it what still stood when the test began. Earlier use is one entry for each unit, never the uses that a counter names. An older row that only a link has kept would give itself away, because the innocent ones of its age are gone. When the result is accepted, those on the list of an Inquiry stay as long as it is open, and those of a flight accepted as "contact lost" stay with it.

The words and times that the player was shown when an Inquiry closed come with the command that closes it, as a Commit names the band that was shown. So a later version replays the same row.

**An empty number** of an event is a missing field in the file and an `Option` in memory. The hash takes a flag for it, and the number only if there is one. No NaN ever stands for it.

**A changed Rule applies from that moment** to every unit and flight, those in progress included (game design 8.1). Design truth and hidden flaws are drawn and saved whichever way hardware surprises is set. While it is off, the models read calculated values and typical limits instead, and tests and flights teach the agency nothing about hidden truth. When hardware surprises is turned back on, each hidden limit that a unit passed meanwhile moves once, above what the unit survived, by the formula of simulation document 10, FLR-M14, and is saved. Nothing is drawn again and nothing fails at that moment. When either that Rule or navigation errors is turned on, certifications stand and their bands are computed again, as after an update (section 9). Whether the whole Sun comes from the seed is not a Rule: it is fixed when the campaign is created, and no command changes it.

**A row is never rewritten.** When an instrument or a person detects an event later, that is a row of its own, linked to the first. The `View`, alerts and the Record show an event only once such a row exists. With no crew aboard they wait for a further row, written when the report reaches the Console that commands the craft: one light-time later, and only over an open link ([05](05-procedures-and-mods.md), section 7). If none can arrive, they show that contact was lost and when the last report came. They name the failed part only once a later report, an inspection or a recovery has added that row. For when events, alerts, a loss and the end of a flight count on the ground, a vehicle is like one with no crew aboard from the moment at which nobody there can act until somebody can again ([design of the Crew, 5.3](../design/crew/05-when-someone-is-hurt-or-dies.md#53-when-the-seat-ends)). In every other rule its crew is still aboard. The outside view near the seat or Console is the exception: it shows what a camera there would see ([01](01-architecture.md), section 4). Only the cause analysis reads the others. Re-simulating gives the same row numbers, and rows already in the file are skipped. A copy starts with an empty batch. A job's rows join the campaign as its clock passes them; a rehearsal's are discarded.

## 3. What a snapshot holds

| Part of a vehicle | Contents | Changes | Estimate |
|---|---|---|---|
| `truth` | Serial number, hidden flaws and limits | Never, but for one case in simulation document 10, FLR-M14 | 8 kB |
| `wear` | Accumulated wear, plus counters: cycles, firing seconds, thermal cycles, dose, peak loads | With use | 13 kB |
| `links` | The last event that changed each quantity | With events | 5 kB |
| `state` | Motion, tanks, temperatures, bending, estimates, running Procedures, timers, values passed between fast and slow models | Constantly | 5 kB |

The estimates are for a whole vehicle. An assembled vehicle holds `truth`, `wear` and `links` once for itself and once for each Article in it, keyed by serial number and naming that Article's block. Joining, swapping or separating Articles moves these records whole.

Sites, crew, belief, messages and the clock are objects too. So is each block's design truth, which all its units and copies share: its design flaws (simulation document 10, FLR-M5), and the seed from which the gap between its calculated and real performance is remade (15, PRE-M1). Neither may depend on the design's name or id, and no later version may change how the gap is remade. Which of a part's possible flaws it has also depends on what the agency had learned when it first froze that part with exactly these numbers. So the agency's own object holds the good flights of each all-new design and how many designs have reached ten, that number on the day on which each part was first frozen with exactly these numbers, each attempt to fix a flaw, and the flaws it has fixed, which none of its later blocks has (FLR-M5, FLR-M13). A field marked neither saved nor cache doesn't compile.

| Also present at run time | Treatment |
|---|---|
| Scene | Saved, with its local origin and contact timers. Members are stored relative to the origin, so nothing is rounded at 120 AU |
| Coasting craft | Saved at its anchor with its step size, then stepped again to the clock. The integrator may remember nothing else |
| Contact | The model's own state (about 18 numbers a leg), saved with the vehicle |
| The band a flight is judged against | Input. The player's Commit at a gate names, by hash, the band shown there (game design 5.11). At a gate that commits itself, the core uses its own band as updated by then ([02](02-simulation-runtime.md), section 15). The band is saved with the flight: about 8 MB while the player flies it. For a delegated flight we save what the band was computed from, and rebuild it if the player takes over |
| Look-ahead, found events, mode shapes, drawn predictions, views, terrain | Caches. Emptying them changes no result |

**Contact needs no special rule.** All of it is our own model's state ([02](02-simulation-runtime.md), section 8), so a save in the middle of a touchdown is like any other. That was a reason to drop the ready-made library we tried first. It remembers its last solution, which a file can't carry, and rebuilding that memory within a second of touchdown changed a 120 t landing's peak leg load by up to 5.7%. Saving could have caused or prevented a broken leg.

**Encoding rules.** A released message only gains fields, and removed field numbers are [never reused](https://protobuf.dev/best-practices/dos-donts/). New fields are `optional`, and the code states what "missing" means. Names carry units. Real numbers are stored bit for bit, and NaN is refused. An incompatible change makes a new message version and one function that converts from the previous one.

**There are two hashes.** The World hash walks named fields in memory, because [Protobuf output is not canonical](https://protobuf.dev/programming-guides/serialization-not-canonical/). The blob hash (BLAKE3) finds damage and duplicates in stored bytes. Display names and notes are saved but not hashed; text inside definitions and Procedures is.

## 4. Autosave and crash recovery

An autosave happens every 60 s of real time at 1x, every 30 s at higher warp, after each flight and on quitting (our choices). The newest two are kept.

| Step | Thread | Cost, measured here |
|---|---|---|
| 1. Copy the World | Simulation | 0.03 ms for 128 MiB, then 2.5 ms when 5% of it changes. We expect up to 5 ms for a 20 MB World, spread over the steps that change it |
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

While the player watches or flies a flight, the game keeps a copy of the World in memory every 10 s for the last five minutes, and one at every gate, staging and change of abort mode in the flight (our choices).

| Kind | Made when | Kept |
|---|---|---|
| Gate | Any test or flight passes a Commit Gate, watched or delegated | Until that flight's result is accepted: the player chooses to keep it, or lets the clock run on after the flight ends (below). The starting gate of a flight under way is always kept; of all others, 24 at most (our choice) |
| Named save | The player asks, or loads another save | Until the player deletes it, as a separate file |
| Bookmark | An era's capstone | Forever, as a separate file that opens as its own campaign |

**When a result is accepted.** The World accepts it by itself one minute of campaign time after the flight is seen to have ended (first figure), unless a loss has been observed. A command can do it earlier: the player's, or the driver's, which sends one for each open result without an observed loss at the moment the player asks for more than 1x. For a flight that ends while the clock already runs faster, the driver sends nothing. So the moment never depends on the speed of a computer. The end of the flight and the loss are what was *observed*. Otherwise the moment at which the choice appears, or closes, would tell of a leak that nobody saw.

**A flight goes on, and what it has taught is taken in part by part.** A minute of campaign time after one text has ended and the next has begun, or at a Commit Gate of the next text before that, the World takes in what the first one showed, unless a loss has been observed: its verdict and its point (05, section 11), what the agency believes, and what has been done for the first time ([Record](../design/record/01-the-record.md), 1.2). Nothing is accepted by that. The row of the flight stays open, all its gates are kept as before, and a rewind takes everything back with the World. The flight itself goes on with the belief and the bands that it was launched with, sharpened only by its own readings. Otherwise the readings of the climb would count twice, and a flight job (02, section 12) would have to run again.

**A flight that has fallen silent** counts as ended once its planned end and the time that light needs have passed without a report. Its result is then accepted like any other, as "contact lost", which is not an observed loss. When a later report, an inspection or a recovery shows a failure, that opens an Inquiry of its own. **With somebody aboard it hasn't ended** while any of them doesn't answer (design of the Crew, [5.2](../design/crew/05-when-someone-is-hurt-or-dies.md#52-what-the-agency-knows) and 5.6), and a crew that nobody has heard since the silence began doesn't. Until then the clock runs, no result comes and its gates stay. When a death is known at the end, the result waits for the player's choice as after an observed loss (5.5 there).

**The limit matters once dozens of flights are under way for years.** Beyond it the oldest later gates of delegated flights go first, and never a gate of the flight the player is on. The flight's entry on the Manifest shows which gates remain. A gate takes up to about 10 MB (section 6), so 24 take 250 MB and fifty starting gates 520 MB, on this computer only. The cloud copy and the backups hold the newest three, so on a second computer older gates are missing, and the entry says so.

**A rewind restores the whole campaign, because there is one clock.** The confirmation lists what else will be undone. One transaction restores the snapshot and deletes every later command, history row and recording. The clock holds after a loss until the player accepts it or rewinds. With no crew aboard, a loss or the end of a flight counts, here and in the table above, from when section 2 lets it be shown, not from when it happened. Drafts at the Bench stay as they are. A block or a Procedure first committed since then becomes a draft again, without evidence, and a vehicle's draft that named the block now names that draft. Loading a named save does the same, after keeping the present state as a named save. The present drafts go along and replace those in the save.

**Inquiries never re-fly the campaign from the gate.** Simulation document 15 (PRE-M12) defines the Last Good Moment. The last copy before it starts a recording that holds that flight, not the whole World. The recording runs on the truth and is used only to find causes and that moment. The player's own replay from it is a rehearsal, which runs on what the agency believes ([01](01-architecture.md), section 4). A failed flight job uses its kept states the same way. If the moment is older than every copy, the nearest older snapshot is used.

With Permanence on, neither gates nor named saves are offered, and a bookmark opens only as a new campaign. The World keeps the moment the Rule was last turned off, and no gate or named save from before it is offered or opened again. A bookmark from before it opens only as a new campaign. The game offers a backup only after damage or a bad update. A determined player can still misuse backups, which we accept in a single-player game.

**A bookmark opened as a new campaign takes a new seed,** or players could look up its storms (game design 6.9). That covers a shipped reference bookmark, and a campaign's own whenever Permanence lets it open only as a new campaign. The seed arrives in that campaign's first logged command, and the World keeps both. Units, people and designs already drawn keep the old seed, and so does a later change to one of those designs, because its gap must stay close to the old one (game design 5.6). The environment changes seed at the bookmark's date, and whatever else is drawn later uses the new one. Otherwise, returning to a campaign's own bookmark is loading an earlier save, and the seed stays. A new campaign's Chronicle begins with where it started.

## 6. Size over a century

Our estimates, for 5,000 flights, 50 sites and 300 vehicles of 250 components. A snapshot is 300 × 31 kB, 50 × 64 kB, about 8 MB of belief and a little for crew: about 20 MB. The belief is four mapped worlds at 1.3 MB, sixty vehicle designs at 37 kB and 0.4 MB for the rest (simulation documents 14 and 15; the counts are ours). `truth` and belief change rarely and are cut into parts of at most 64 kB, so their 10 MB is stored once. So are the rows of the causes, about 1.4 MB: some 70 rows of 70 bytes for each vehicle. That holds because one job on the ground is one row. The parts it built share it, and a part gets a row of its own only when something about it was found or replaced. We assume nothing else is shared, which leaves 10.3 MB a snapshot.

| Closed file | Arithmetic | MB |
|---|---|---|
| One autosave and the newest three gates | 4 × 10.3 + 10.2 + 1.4 | 53 |
| Flight table and the events kept (section 7) | 5,000 × 1.2 kB | 6 |
| Traces of notable flights | Cap, about 400 × 20 kB | 8 |
| Service histories | 350 active × 12 kB + 3,000 retired × 0.5 kB | 6 |
| Definitions and compiled Procedures | 500 × 6 kB | 3 |
| Recordings | Cap, oldest unpinned dropped first | 10 |
| Delegated flights in progress | 4 × 0.7 MB | 3 |
| Certified tables; ground patches (section 9) | 100 × 20 kB; 100 × 10 kB | 3 |
| Long Shot science | 6 channels, one 4-byte value a day | 1 |
| Points of certifications, facts, history of the Atlas, Chronicle | Cap (REC-55) | 1 |
| SQLite overhead | 6%, measured here | 5.6 |
| **Total** | | **99** |

That is at the target, with no room to spare: the file passes 100 MB if the parts of a vehicle that change need about 0.5 kB more. A file closed in the middle of a flight also holds that flight's band (section 3), which takes it to about 107 MB until the flight ends. The first remedy is to leave gates out of the cloud copy, which saves about 30 MB.

The open file is larger. Two more autosaves and results for coming flights bring it to about 125 MB. Full recordings of 400 notable flights add about 220 MB, and all gates, with fifty flights under way, about 810 MB, so it can pass 1 GB. A named save is about the size of the closed file, plus up to 10 MB for each gate it must always keep. A bookmark leaves out gates and recordings and is about 55 MB. Commands need little room, because they are kept only back to the older autosave.

We count nothing for compression. It removed 17% from random test values, a worst case that says nothing about real state.

## 7. Telemetry and the event log

Full-rate telemetry is never stored: 500 channels at 10 Hz and 4 bytes would be 72 MB an hour. The limits below are our choices.

- **Traces keep shape, not samples.** A point is stored only when a straight line between its neighbors would miss by more than 0.25% of the instrument's range, or 0.1% in a recording. Extremes are exact.
- **Allowances are fixed:** 20 kB for a notable flight (a first, a failure, flown by hand, or pinned), the predicted trace and band at each gate included, and 12 kB for the service life of a vehicle or site. When one is full, the tolerance of its older half doubles. At the 8 MB cap, the oldest flights are thinned.
- **What a routine flight keeps:** its row, each Call and its gap, each lifted guard, its peaks, the conditions it demonstrated, and every row of the causes that the World still holds (section 2). The rest is dropped once the result is accepted.
- **What a notable flight keeps:** also every observation, and its full record as a recording (section 10). The 10 MB cap on recordings applies to the closed copy. On this computer all are kept.
- **Repeated events are counted** on one row. One KSP2 save held about 1.7 million log entries, [33 of them unique](https://forum.kerbalspaceprogram.com/topic/213186-save-files-becoming-extremely-huge).
- **A failure's chain of causes is never dropped,** and each event carries the numbers that explain it.

## 8. Loading

1. Check the file's version and run `quick_check` (10 ms on 24 MB, measured here without checksums).
2. Decode the newest verified snapshot, build the World and compare its hash. After a conversion that hash can't match, so blob hashes prove the bytes and section 9's checks guard the conversion.
3. Load terrain for every scene in contact and wait for it.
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

**Ground patches.** When a craft settles or a Site is built, the save keeps the ground beneath it as physics read it: its heights, and whether it had soil. So a vehicle at rest never stops a campaign from adopting a release with new ground, also when its world becomes landable with it. One that was inert stays inert ([02](02-simulation-runtime.md), section 8). The height function uses the patch until the object leaves, blended into the installed data at its edge, so physics and drawing agree. Rejected: moving objects onto the new surface, which leaves a leg hanging when the slope changes and pulls joined objects apart.

**Content.** Every definition used is in the file; [06](06-content-and-assets.md) has the rules for adopting new packs. A vehicle works without its mod, with default textures and sounds. A missing world opens the campaign read-only.

**The corpus** gains campaigns made by `helio` at each public release: one per era reached, and every situation in the table.

## 10. Recordings and sharing

`*.share.toml` files hold Articles, Procedures (as source) and Scenarios as text, with everything they need that is not in the base game. A Scenario's starting state is written in units, not taken from a snapshot, so it survives versions.

**A recording (`*.rec`) is a flight-job record plus the player's commands, and it replays as a job.** It also holds motion, traces, events, definitions, ground patches and per-object hashes, so it needs no campaign. A craft that shared a scene with the flight is included whole, with its own commands. If that breaks the size limit, the recording is playback only. We estimate 1 MB for 45 minutes flown by hand.

| | Re-simulation | Playback |
|---|---|---|
| Works with | The same core version and static data, on any platform | Any later version |
| Shows | Everything, at full rate | Recorded motion (within 1 cm and 0.05°), traces and events |
| Can branch | Anywhere, but a flight of the open campaign only as a rehearsal | Only from the starting state, converted like a save |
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
| SAV-05 | Orbit | On the reference machine with a 20 MB World, each of 200 autosaves adds at most 5 ms to the simulation thread and puts no frame over budget. Loading steps 1 to 3 take at most 2 s |
| SAV-06 | Public build | In 10,000 copies with one random byte changed, the game loads the right World and history or reports damage |
| SAV-07 | Orbit, with generated vehicles | A scripted century of 5,000 flights and 300 vehicles closes under 100 MB |
| SAV-08 | Stand for a firing; thirty flights at Handover | Rewinding to any kept gate, during the flight or after it, gives that gate's hash, no command or history row is later, and a campaign Rule changed since is back at its old value. With 30 flights under way and four gates passed by each, all 30 starting gates and 24 others remain, and the flight being flown has all of its own. A named save keeps those 30 and the flown flight's own |
| SAV-09 | First update | Every corpus campaign opens with mass, momentum, energy (heat included) and stocks equal to one part in 10¹², and its original file unchanged |
| SAV-10 | Seat | A disk that fills at any step of saving or upgrading leaves the last good save loadable |
| SAV-11 | Public build | After the ground is raised 5 m, tilted 10° or roughened, a parked lander, two craft joined by a hose and a Site have not moved |
| SAV-12 | Public build | Each fault in section 4, caused on purpose, gives the stated result. An older game refuses a newer file. The stated backups exist and open |
| SAV-13 | Seat | Deleting all history rows does not change the hash a simulated year later, even across a format upgrade. Nor does it change what the walk back from a failure shows, also for a unit that fails in its fourth flight because of its second, and for a vehicle that was lost |
| SAV-14 | Seat | A recording made on any platform matches every object hash on the other two |
| SAV-15 | First update | Recordings from past releases play within the stated tolerances of full-rate motion kept in the corpus |
| SAV-16 | Public build | Each file reader survives 24 processor-hours of fuzzing with no crash, no run over 10 s and no use above 512 MB. A file one step over a limit in section 10 is refused by name |
| SAV-17 | Public build | A shared Article, Procedure or Scenario keeps its hash through export and import. Importing opens no network connection and writes only inside the game's folders |
| SAV-18 | Public build | Two diverged cloud copies leave two playable campaigns |
| SAV-19 | Seat | A bundle contains no user name, computer name or path, and blanking display names changes no hash |
| SAV-20 | Seat | The first complete vehicle encodes to at most 31 kB, one mapped world's belief to at most 1.5 MB, and a routine flight adds at most 1.2 kB of history once its result is accepted |
| SAV-21 | Seat; latch at Docking prototype | A touchdown, bounce or latch saved at 100 random moments and resumed ends with the hash of one never saved |
| SAV-22 | First update | A Procedure saved mid-wait and mid-loop in one release issues the same commands in the next |
| SAV-23 | Stand for a firing, then Seat | Each reference failure leaves an Inquiry recording that starts at or before its Last Good Moment and, re-simulated unchanged, fails the same way |
| SAV-24 | Stand; light time at Orbit | The row of an undetected fault appears in no view, alert or Record query until its detection has a row. A fault detected on an uncrewed craft 20 light-minutes away appears 20 minutes later, and with the link cut only the loss of contact appears |
| SAV-25 | Seat; certification at Handover | A flight gives the same events and the same certification whether the bands drawn on screen are ready early, late or never |
| SAV-26 | Handover | Turning hardware surprises off and on again changes no hidden value except a limit passed meanwhile, and nothing fails at that moment. A delegated flight in progress follows each change from its moment, as a watched one does. After Permanence is turned on and off, no earlier gate or named save is offered |
| SAV-27 | Stand; hiring and reference bookmarks at Public build | After a rewind, a unit built or a person hired a day later than before has the same hidden truth, also if hardware surprises was off at the time. Two new campaigns started from one bookmark share every design and unit already drawn and no later storm |
| SAV-28 | Stand; design flaws at the Seat | After a rewind, and after loading a named save, each block first committed since is a draft again. Every other draft is as it was just before, except that a part whose block is undone names the draft it became. Such a block, committed once more, has the same hash and the same gap, and with the same experience and the same fixes behind it the same design flaws. Otherwise each flaw that only one of the two has is one that the agency had fixed before the other's commit, or one that its experience leaves out there (simulation document 10, FLR-M5), in a part first frozen after the moment that was returned to. An edit made more than 1 real second before the game is killed is there afterward |

## Open questions

| Question | Who decides |
|---|---|
| May hidden flaws be readable in the file? We assume yes: hiding them would only slow a determined player | Game design |
| How large is a real vehicle? The estimate of `wear` has no room for what contributed to each counter. That is 10 bytes for each contributor, at most eight for a counter and mostly one or two (simulation document 10, FLR-M2). The list of episodes that they point to is stored once for the whole unit. They change only when a flight or a logged episode closes, a firing at the Stand included, so each is stored once | First complete vehicle (SAV-20) |

## Sources

Links are inline. Also used: SQLite [settings](https://sqlite.org/pragma.html); [rkyv](https://raw.githubusercontent.com/rkyv/rkyv/main/rkyv/src/lib.rs); [Factorio](https://cf-www.factorio.com/blog/post/fff-270), which also tests that saving and loading change nothing. The contact test: Rapier 0.36.1 (`f64`, `enhanced-determinism`), landers with four sprung legs on flat and 5° slabs at Earth and Moon gravity, leg load taken from the hull's acceleration.
