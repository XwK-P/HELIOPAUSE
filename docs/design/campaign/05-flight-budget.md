# 05 The flight budget

Every release must be completed by an agent without rendering, from the first static fire to the crossing, before it ships. That playthrough flies a modest fleet, and this document must keep every capstone reachable inside its budget (GDD 6.9, 10.1, 11.7). The production plan asks for a budget that counts bands, coasting craft and rehearsals as well as flights.

The answer in one paragraph: **every capstone is reachable.** The shortest path through all five eras takes 58 percent of one weekly run at the prices the simulation and architecture documents give, and Era I alone takes 8 percent. Flying is the small part of the cost. Predicting the band of each new flight plan is two thirds of it, and that is where the budget can fail.

## Contents

- [5.1 The budget](#51-the-budget)
- [5.2 How the cost is counted](#52-how-the-cost-is-counted)
- [5.3 The result](#53-the-result)
- [5.4 What the numbers say](#54-what-the-numbers-say)
- [5.5 Rules for the weekly run](#55-rules-for-the-weekly-run)
- [5.6 If it does not fit](#56-if-it-does-not-fit)
- [5.7 Keeping the ledger true](#57-keeping-the-ledger-true)

## 5.1 The budget

| Quantity | Value | Source |
|---|---|---|
| The weekly campaign run | 300 minutes on four cores, which is 72,000 core-seconds | TECH 07, section 7 |
| One vehicle step | 10 ms of flight | TECH 02 |
| Goal cost of one vehicle step | 250 microseconds | TECH 02, section 15 |
| Limit | 2,250 microseconds | TECH 02, section 15 |
| The simulation team's own count | About 100 microseconds: 10 million operations for each simulated second of one vehicle | SIM 15, section 6 |
| "About 1,200 powered flights" | The whole run spent on flights of 2,400 vehicle-seconds at the goal cost | TECH 07, section 7; GDD 11.7 |

The phrase "1,200 powered flights" is the budget expressed in one unit. A campaign spends that budget on five kinds of work, and only one of them is flying.

## 5.2 How the cost is counted

The ledger is [`checks/flight_budget.toml`](checks/flight_budget.toml). It lists, era by era, everything the playthrough does. [`checks/check_flight_budget.py`](checks/check_flight_budget.py) multiplies, adds and checks. Every unit cost in the ledger names the document it comes from, or is marked "ours" where no document gives one yet.

### Five kinds of work

| Kind | What it is | How it is priced |
|---|---|---|
| Flights and firings | Every powered stretch the playthrough flies in full: a firing on the stand, an ascent, a descent, a docking, an hour in a suit | Vehicle-seconds of each part of the flight. An ascent is 600, an entry with splashdown 900, a lunar descent 720, from the simulation team's reconstructions. |
| Predicted bands | The band of each new flight plan, computed before its Commit | 48 complete runs of the flight plan, and a fixed 77 billion operations for the drawn band (SIM 15, section 6) |
| Explaining losses | The Why trace and the Last Good Moment of each loss | Up to 31 runs for the cause and about 15 for the Last Good Moment, of about half the flight (SIM 15, section 6; the half is ours) |
| Rehearsals | Simulator runs before a first | One run of the parts rehearsed |
| Coasting craft and Sites | Everything that exists between flights: satellites, probes in cruise, stations, bases, a ship under way | Core-seconds for each craft and year, by regime (TECH 02, section 15) |

### Two paths

- **The full playthrough** flies every rung of every ladder in documents 02 and 03, with rehearsals, development firings, losses and a working fleet. It is what a thorough agent would do.
- **The shortest path** flies only what each capstone needs, and the Long Shot. It is what the weekly run must complete.

### Three sets of prices

The documents do not yet agree on what a run inside a band costs, so the ledger is added up three ways.

| Prices | Flights | Runs inside bands and cause tests |
|---|---|---|
| The documents' own | The architecture team's goal | The simulation team's count |
| Every run at the goal | The goal | The goal |
| Every run at the count | The count | The count |

The first is the reading the two documents give when each is taken at its word. The second is what happens if a run inside a band costs as much as a flight that is shown.

## 5.3 The result

These tables are printed by `python3 docs/design/campaign/checks/check_flight_budget.py markdown`. Costs are in core-seconds.

### The shortest path to every capstone, at the documents' own prices

| Era | Flights and firings | Predicted bands | Explaining losses | Rehearsals | Coasting craft and Sites | Total | Share of the run |
|---|---:|---:|---:|---:|---:|---:|---:|
| Era I: Fire | 245 | 4,913 | 310 | 0 | 32 | 5,501 | 7.6% |
| Era II: Moon | 715 | 6,950 | 391 | 0 | 79 | 8,134 | 11.3% |
| Era III: Cadence | 1,090 | 7,439 | 503 | 0 | 32 | 9,064 | 12.6% |
| Era IV: Worlds | 2,748 | 9,664 | 920 | 0 | 94 | 13,427 | 18.6% |
| Era V: Heliopause | 1,571 | 3,356 | 552 | 0 | 113 | 5,592 | 7.8% |
| All five eras | 6,369 | 32,322 | 2,677 | 0 | 350 | 41,718 | 57.9% |

### The full playthrough, at the documents' own prices

| Era | Flights and firings | Predicted bands | Explaining losses | Rehearsals | Coasting craft and Sites | Total | Share of the run |
|---|---:|---:|---:|---:|---:|---:|---:|
| Era I: Fire | 609 | 5,888 | 517 | 150 | 199 | 7,364 | 10.2% |
| Era II: Moon | 1,137 | 9,960 | 621 | 623 | 774 | 13,115 | 18.2% |
| Era III: Cadence | 2,565 | 7,588 | 1,006 | 592 | 1,596 | 13,348 | 18.5% |
| Era IV: Worlds | 5,568 | 11,244 | 1,932 | 720 | 204 | 19,667 | 27.3% |
| Era V: Heliopause | 3,788 | 11,757 | 1,242 | 588 | 199 | 17,573 | 24.4% |
| All five eras | 13,667 | 46,437 | 5,319 | 2,673 | 2,972 | 71,068 | 98.7% |

### The same ledger at each set of prices

| Prices | Full playthrough | Shortest path |
|---|---:|---:|
| The documents' own | 98.7% | 57.9% |
| Every run at the goal | 197.7% | 124.4% |
| Every run at the count | 85.1% | 52.6% |

### By release

A release's weekly run plays every era installed, so the cost grows with each release.

| With this release installed | Full playthrough, the documents' prices | Shortest path, the documents' prices | Shortest path, every run at the goal |
|---|---:|---:|---:|
| Release 1 | 10.2% | 7.6% | 16.6% |
| Release 2 | 28.4% | 18.9% | 41.7% |
| Release 3 | 47.0% | 31.5% | 69.8% |
| Release 4 | 74.3% | 50.2% | 109.0% |
| Release 5 | 98.7% | 57.9% | 124.4% |

### Counts

| Era | Flights and firings, full playthrough | Shortest path | New flight plans, full playthrough | Shortest path |
|---|---:|---:|---:|---:|
| Era I: Fire | 54 | 18 | 16 | 12 |
| Era II: Moon | 42 | 17 | 12 | 9 |
| Era III: Cadence | 66 | 25 | 8 | 7 |
| Era IV: Worlds | 81 | 34 | 12 | 9 |
| Era V: Heliopause | 73 | 31 | 7 | 3 |
| All five eras | 316 | 125 | 55 | 40 |

## 5.4 What the numbers say

1. **Every capstone is reachable.** With any release installed, the shortest path to its capstones fits in the weekly run at the documents' own prices, with at least 42 percent of the run to spare.
2. **Release 1 is cheap.** Era I's shortest path is 8 percent of the run, and it stays under 17 percent even if every run costs the goal price. The slice and release 1 are in no danger from this budget.
3. **Flights are not the cost.** The full playthrough's 316 flights and firings cost 19 percent of the run at the goal price. Nobody needs to ration flights, and no ladder in this document was shortened to save one.
4. **Bands are the cost.** Predicted bands are 65 percent of the full playthrough and 77 percent of the shortest path. A campaign has few new flight plans, 40 on the shortest path, and each costs 48 complete runs.
5. **The budget fails if a run inside a band costs what a flight costs.** With every run at the goal price the shortest path fits through release 3 and takes 109 percent of the run at release 4. With one price for every run, the shortest path fills the whole run at 199 microseconds a step and the full playthrough at 120. The goal is 250.
6. **The full playthrough only just fits,** at 98.7 percent. It should not be the weekly run.
7. **Coasting is cheap in the right regime and dear in the wrong one.** A craft in low lunar orbit costs 79 core-seconds a year in the Coast regime, and one in low Earth orbit 10.7 (TECH 02, section 15). The Long Shot's 42 years of cruise cost about a tenth of a core-second.
8. **The Long Shot's three copies are nearly free.** The agent check of CAM 2.9 flies the reference probe three ways. They share one launch and one band, and differ only in cruise.
9. **Era IV is the most expensive era** on either path, because it has the most launches and the longest flights. Era V's shortest path is cheap because its capstone needs few new flight plans, and its full playthrough is dear because the coda and the flight home each add one.

## 5.5 Rules for the weekly run

The budget holds if the automated playthrough follows these rules. They are requirements on the agent that plays, for the production plan and the testing documents to carry.

1. **It flies the shortest path to every installed capstone,** with the first delegated launch to orbit, then launches the Long Shot on the reference window and runs ahead to its crossing. The rungs marked "no" in the ladders of document 03 are outside it. So are rungs 12 and 13 of CAM 2.4. Rungs 5 and 6 are flown as one flight, and the counter of rung 8 rides on the first satellite.
2. **It adds the three copies of the Long Shot** (CAM 2.9), and compares their crossing reports.
3. **It predicts a band once for each new flight plan** and flies later flights of the same plan inside that plan's Envelope without a new one. The ledger assumes this.
4. **It flies every delegated flight in full.** The architecture documents plan certified tables for release 3, which compute a delegated flight from totals (TECH 02, section 11). The ledger does not count on them. They can only make the run cheaper.
5. **It keeps a modest fleet.** At most 20 craft in low Earth orbit and 2 in low lunar orbit are in the Coast regime at once. Everything else that is settled runs in the Campaign regime, and a satellite at the end of its life is disposed of. The script checks both caps.
6. **It rehearses nothing.** Rehearsals are for people. An agent that needs a rehearsal to pass is reporting a teaching problem, and that is for the teaching document.
7. **It explains losses in every era.** The playthrough must meet failure to check the Why trace, so the ledger includes two to four losses in each era, on the stand and in flight.
8. **It makes the reference bookmarks** at each capstone (GDD 6.9), and each bookmark is tested by loading it.
9. **A wider playthrough runs less often.** The full playthrough, with every rung and a working fleet, is worth flying before each release and not each week.

## 5.6 If it does not fit

The first measurement of a real band will show which set of prices is true. If it is the dear one, these are the remedies, in the order they should be tried. Document 06 puts the first three to the architecture and simulation teams as questions now.

| Order | Remedy | What it gives | What it costs |
|---|---|---|---|
| 1 | Bands from 26 runs that share their steps, as the planner's quick band already does (TECH 02, section 13) | The shortest path falls from 57.9 to 39.3 percent at the documents' prices, and from 124.4 to 77.9 percent with every run at the goal | A band less sure of its edges. Whether 26 runs can certify is the simulation team's call. |
| 2 | A band reused across flight plans that differ only in payload or date, inside one Envelope | Fewer than 40 bands | A rule for when a plan is new, which the Record document needs anyway (GDD 14.4) |
| 3 | One run for each era, each started from the reference bookmark before it, on different nights | No single run holds more than Era IV's 19 percent | A fault in an early era is found a day later in the eras that follow |
| 4 | A longer or wider weekly run | Whatever is bought | Money, at the rates in TECH 07 |

What must never be done to make it fit:

- shorten a capstone flight, or fly it at a coarser step than a player's;
- replace a first by a table or a closed formula;
- skip the Long Shot's decades, or its three copies;
- leave out the losses.

Each of these would make the playthrough pass by testing less, which is the trap the game design document names (GDD 10.2).

## 5.7 Keeping the ledger true

- **The ledger changes with the ladders.** A change to a ladder in document 02 or 03 changes `flight_budget.toml` in the same pull request, and the script must still exit with 0.
- **Each era has a share.** The shares are 10.5, 18.5, 19, 27.5 and 24.5 percent of the run for the full playthrough. An era that outgrows its share fails the script, so growth in one era is noticed before it is taken from another.
- **Unit costs marked "ours" are estimates.** There are seventeen, such as the vehicle-seconds of a docking or of a fusion start. Each is to be replaced by a measurement when the simulation first flies that part.
- **The ledger is a model of the playthrough and not the playthrough.** When the reference playthrough exists, its own log replaces the ledger's counts, and the ledger remains as the plan it is checked against.
