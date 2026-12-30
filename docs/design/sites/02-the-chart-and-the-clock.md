# 2. The chart, and the clock that runs along it

How the schedule of document 1 looks, and what stops the clock on its way. The marks and the clock's controls are those of the interface direction (4.4, 6.2). The names of the stops are those of PAC 12.7.

## 2.1 The three parts of the place

| Part | Where | Size | What it has |
|---|---|---|---|
| **The chart** | Over the whole width, under the top row of the frame | One row of cells for the question of the era, one for the scale, then 3 for each entry line, at most half the height. More scroll by whole rows | 2.2 |
| **The entry** | Under it on the left | Two thirds of the width | The one that is selected: 2.3 |
| **What comes next** | Under it on the right | One third | The next stops of the clock, five at most, and Run Ahead itself: 2.4 |

From the campaign on the part under the chart on the right has two leaves, "What comes next" and "Studies" (7.3), and the head of the Manifest has the open promises, the suggestions and "Make a promise" (6.6), "Found a Site" (8.1) and the line of 5.6. In the Handover none of these is there.

Cells are those of the interface direction, 28 pixels at 1080p. When the Manifest opens, one entry is selected: one that waits for the player, and if there is none, the one that begins next.

## 2.2 The chart

**Rows.** One for each Site with something to do, with its name at the left, in the order in which the work passes through them: the assembly building, the stands, the pads. A Site with two places, such as two pads, has a row for each. Entries that wait in line stand behind each other on the row at the dates of the forecast. That is the queue, and each has its place's number before its name: "2  First hop 3".

- **A vehicle gets a row of its own** when it has been under way for a day (F), and keeps it until it is down or lost. A flight of 17 minutes is a mark on the row of its pad.
- **Promises** have one row over all others, as long as one is open (IFC 4.4). Each is a mark on its last day with its name, and beside it how far the plan is from it: "35 days to spare", "42 days late" or "Not in the plan".
- **Crew rows** come with the Crew (release 1).

**Marks,** the same for all rows:

| Mark | Stands for |
|---|---|
| Hollow tick | The liftoff or the fire, as planned, on its first day |
| Hatched span behind it | Up to its last day (1.7). Drawn if that is a day later or more |
| Solid tick | The liftoff or the fire, as it was |
| Outlined bar before the tick | The jobs that lead to it. It fills as they are done |
| Outlined bar behind the tick | The jobs behind it, until the Site is free |
| Thin bar under the row | A window, `from` to `until`. Its edges are hatched as wide as they are uncertain. An end that is open runs to the edge of the chart |
| Small hollow tick over the row, with a line to the new one | Where it stood when the player last looked, if it has moved (1.8) |
| The sign of its word | Beside the name: outlined, hatched, filled or none, as in 1.5 |
| "Both are firsts. You can be in one." | Where two firsts overlap (PAC 11.10) |

- **One vertical line is now.** It stands a fifth of the width from the left (F), and everything moves under it. So most of the chart shows what comes.
- **The scale** has these steps for the whole width: 1, 3, 10, 30 and 100 days, 1, 3, 10, 30 and 100 years. It opens with the smallest that shows the next start and the one after it. In the Handover that is 100 days. The wheel, two keys or the triggers change it, and now stays where it is.
- **On a scale of 10 days or less a night is shaded** on the rows of pads, because no flight leaves then.
- **Nothing on the chart is known by its color alone** (IFC 2.4, 9). Each mark has a shape, and the name of an entry stands in full beside its tick. If two names would overlap, the later one moves down a row of cells, and if there are more than three in one place, they become "4 flights", which opens on one action.
- **"As a list"** shows the same entries as rows of text, by date: date, Site, name, word, line. It is what a screen reader reads, and what a test reads.

## 2.3 The entry

From top to bottom. A part that has nothing to say is left out.

| Part | Example |
|---|---|
| Name and word | "First hop 3 · Delegated" |
| Line | "Leaves on 26 April, 13:22 UTC, when the weather allows." |
| What has moved | "2 days later: First hop 2 didn't go. Wind on the pad." |
| What | "Count, version 3. Certified. Payload as last time" |
| For which units | "First hop, unit 3" |
| Who is aboard | "Nobody", or each seat with its name |
| When | "As soon as it can be. Between 08:00 and 16:00 at the Site" |
| Its jobs | One row for each: name, hours, from, to. "Set on the pad  2,400 h  8 April to 16 April" |
| Gates kept | For a flight that is under way or has ended: the gates to which the campaign can go back, "Go for launch, 26 April", and "2 of 4 kept" if there were more (GDD 5.9) |
| Tell me | "Stop the clock when it begins", a switch |
| Controls | Those of its line first (1.6). Then "Hand it over" or "Take it back", "Another", "Strike it" |
| Start | Only after "Start it": the panel of the starting Commit |

- **What, units, who is aboard and when** can be changed here (1.2). Each opens its choice in its own place, and the chart shows what would come of it before it is let go.
- **"Start it"** opens the panel of the starting Commit at the lower right of this part. It is the panel of PAC 3.2 with the row of PAC 11.10, the same as at the stand and on the Console: the Call, the lines of the Margin Sheet that it spends, what it costs, how the player wants to be there, for a flight the hour (1.4), and the guarded Commit (IFC 5). It never has the first focus.
- **After the Commit** the player stays at the Manifest. If they have said that they want to be there, the clock stops when the count begins (2.4), and "Go there" leads to the Seat, the Console or the stand.
- **"Look"** opens the Console of a flight that is under way, with nobody in the seat. **"Take over"** is a second control beside it (PAC 11.9).

## 2.4 What comes next

The next stops of the clock that are known, with date and reason, the nearest first. They come from the forecast of 1.7, so they are as good as it is, and the list says above them "Known today".

| Stop | Is on the list when | Words |
|---|---|---|
| `job_done`, a unit | A `build` ends, and no open entry has its unit | "Engine 9 is finished" |
| `job_done`, a Site | A Site is let go, and no entry waits for it | "The stand is free" |
| `first_ready` | Only the player's Commit is missing: a flight is ready on its pad, or a firing has its unit and a free stand | "First hop 2 is ready on its pad", "Firing 12 can be started" |
| `begins` | A count begins that the player wants to attend, or one of an entry for which "Tell me" is on. For a firing that is the first statement of its run | "First hop 2 begins its count", "Firing 12 begins" |
| `gate` | A test that the player attends reaches a gate that asks, or a first reaches its go gate, which waits though nobody attends it (2.6) | "Firing 12 asks for its go" |
| `ended` | A first ends that was left to run | "First hop 2 is down" |
| `to_sign`, from release 1 | The last moment for the signature is near (PAC 11.6) | "Sign for First hop 4 before 3 March" |
| `entry`, `maneuver`, `closest_approach`, `sphere_change`, `out_of_reach` | From the plan of a vehicle, as PAC 12.7 has it | as there |

- **What somebody else will use by itself is no stop.** A flight that is delegated, a firing that was handed over, a part that goes into a vehicle, and a pad on which the next one is set, all pass. That is what the hand-over is for.
- **A stop behind another** counts on the player doing at once what the first one asks for. So the list is right as long as they do.
- **With nothing on the list** the control of Run Ahead can't act, and its reason is "Nothing is booked. The clock can be set by hand." Run Ahead goes to a moment that needs the player (GDD 5.14), and here there is none.

**In the Handover** the list has the first six kinds. Their names are fixed now, so that the Watch Bill finds them when it comes (PAC 12.8).

**Why a unit counts only if no open entry has it** (PAC 12.7): a rocket has six parts, and five of six stops would be for nothing. And `first_ready` holds for a firing too, because a firing of the player's behind another would otherwise never say that its turn has come.

## 2.5 Run Ahead along it

One control, in the frame at every place and here a second time (IFC 4.4). Whoever uses it at the Bench stays at the Bench: the clock runs, and the place doesn't change.

**How fast.** From where the clock stands to the next known stop the time runs evenly, and takes

```
T = 2 s + 1.5 s · log₁₀(days)          at least 2 s and at most 8 s of the player's time (F)
```

So a day takes 2 s, four weeks 4.2 s, a year 5.8 s and ten years 7.3 s. The chart runs under the line for now, and the date can be read all the time. If the core needs longer, it takes longer, and the clock says what holds it. The slowest 0.3 s at each end are for the eye and not for the rule.

**A stop that wasn't known** ends it at that moment, wherever that is.

**The first time that a text flies without the player** the clock passes it slowly: the flight, from the start of its count to its end, takes at least 4 s (F). The tick on the chart fills, the line of the entry says "On plan", and "Look" can be reached there. From the second time on it passes like any other. This is the moment that Gate 3 is about: the player sees it leave, and nothing asks them to do anything. "The first time" is read from the Record: no flight yet has a run of this text with `by` 2 or 3 (REC 1.3). The text is the first of the flight's texts, and a new version counts as another one. A firing doesn't count.

**What the clock says** while a flight that was handed over passes. The clock's part of the frame shows the date and "Run Ahead" anyway (IFC 4.1), at every place. In these moments it has a second row:

| When | Row | Stays |
|---|---|---|
| The liftoff | "First hop 3 has left." | Until it ends, at least 3 s |
| It has ended as planned | "First hop 3 is down. On plan." | 6 s |

- **It is no alert.** It has no sound and no control, it stops nothing, it isn't on the list of alerts, and it takes no focus. A setting turns it off.
- **It says what happened, as the date does,** and no more: not that nobody flies it, nor that the player may look or may leave it alone (TCH 7.3). Gate 3 measures whether players leave the flight alone, so nothing here may lead them to it or away from it. Without the row, though, they wouldn't know that it had left at all, and there would be nothing to measure.
- **If several pass** in one run, the last row has them all: "4 flights are down. All on plan."
- **The count and the liftoff can be watched.** "Tell me" on the entry stops the clock when the count begins, and the player can go there. It is a line of the player's own, and always stops (PAC 12.7).

**Before it goes** it says once what would be lost on the way (PAC 12.9), such as "The window of First hop 4 ends on 2 May, and it waits for you."

## 2.6 What stops the clock in the Handover

The Watch Bill comes two milestones later. Until then this list is fixed. The names, and what each means, are those of PAC 12.7.

| Stop | A test that the player attends | One that was handed over, or left to run |
|---|---|---|
| `impact`, `failure`, `alert`, `gave_up`, `no_go`, `attitude`, `reserve`, `hold_point` | stops | stops |
| `warning`, `caution` | as PAC 4.7 | stops |
| `trace` | marks it | stops |
| `gate` | stops | goes by itself. Only the go gate of a first waits and stops the clock: always with a crew aboard, and without one if the player began it with "Fly it" or "Watch it" and isn't there (PAC 11.10) |
| `ended` | no | stops if it was a first |
| `held` | – | stops |
| `begins` | stops | stops if "Tell me" is on |
| `first_ready`, `job_done` | – | stops Run Ahead alone, by the rules of 2.4 |

- **`first_ready` stops only Run Ahead** until the Watch Bill comes, by the fixed list of PAC 4.7. PAC 12.7 then lets it stop the clock at every speed.
- **`job_done` has an inspection too** that has found something. If it concerns a test that is being got ready, it brings the clock back to 1x, whatever ran (PAC 4.7).
- **The rest has nothing to stop for yet:** `storm`, `new_world`, `contact`, `silence`, `out_of_reach`, `entry` and the planned events of a path. Both flights of the gate are uncrewed and last 16 minutes. The ground loses sight of them only for the last minutes under the parachute (PAC 8.7), and `silence` counts from a day on.

**A stop that comes while the player works at the Bench** changes nothing there. The clock stands, the line of the alert is in the frame, the draft stays as it is, and "Go there" waits.

## 2.7 With every hand

- **By keys and by gamepad alone** everything here can be done (IFC 8). The focus goes from the chart to the entry to what comes next. In the chart, left and right go to the entry before and after on the same row, up and down to the row above and below at the nearest date. One key selects "now".
- **Moving a mark** with the pointer and typing a date are the same act. The date can be typed wherever it is shown.
- **What a screen reader says** of a mark is the row of "As a list".

## 2.8 What goes on record

| What | Event (REC 3.4) |
|---|---|
| An entry is made, changed, handed over, taken back, moved or struck | Its Command, with its time. No event: nothing has happened to a vehicle yet |
| The program's starting Commit | 33 `gate` with flag "automatic", and the run in the row of the test has `by` 2, or 3 with a waiver (REC 1.3) |
| A job is done | 43 `ground-work` where REC 3.4 has a word for it |
| An entry is held | None. It is worked out (1.6), and its reason is an event already |

In the Chronicle a flight that was a first has a line of its own. What left by itself is counted at the end of the year, in one line for each kind of flight (REC 10.2).
