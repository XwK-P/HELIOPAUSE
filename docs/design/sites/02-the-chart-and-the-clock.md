# 2. The chart, and the clock that runs along it

How the schedule of document 1 looks, and what stops the clock on its way. The marks and the clock's controls are those of the interface direction (4.4, 6.2). The names of the stops are those of PAC 12.7.

## 2.1 The three parts of the place

| Part | Where | Size | What it has |
|---|---|---|---|
| **The chart** | Over the whole width, under the top row of the frame | One row of cells for the question of the era, one for the scale, then 3 for each entry line, at most half the height. More scroll by whole rows | 2.2 |
| **The entry** | Under it on the left | Two thirds of the width | The one that is selected: 2.3 |
| **What comes next** | Under it on the right | One third | The next stops of the clock, five at most, and Run Ahead itself: 2.4 |

Cells are those of the interface direction, 28 pixels at 1080p. On first opening the entry is selected that says something about the player: one that waits for them, else the one that begins next.

## 2.2 The chart

**Rows.** One for each Site with something to do, with its name at the left, in the order in which the work passes through them: the assembly building, the stands, the pads. A Site with two places, such as two pads, has a row for each. Entries that wait in line stand behind each other on the row at the dates of the forecast. That is the queue, and each has its place's number before its name: "2  First hop 3".

- **A vehicle gets a row of its own** when it has been under way for a day (F), and keeps it until it is down or lost. A flight of 17 minutes is a mark on the row of its pad.
- **Crew rows** come with the Crew (release 1).

**Marks,** the same for all rows:

| Mark | Stands for |
|---|---|
| Hollow tick | The liftoff or the fire, as planned, on its first day |
| Hatched span behind it | Up to its last day (1.7). Not drawn if it is under a day |
| Solid tick | The liftoff or the fire, as it was |
| Outlined bar before the tick | The jobs that lead to it. It fills as they are done |
| Outlined bar behind the tick | The jobs behind it, until the Site is free |
| Bracket under the row | A window, `from` to `until`. Its edges are hatched as wide as they are uncertain |
| Small hollow tick over the row, with a line to the new one | Where it stood when the player last looked, if it has moved (1.8) |
| The sign of its word | Beside the name: outlined, hatched or filled, as in 1.5 |
| "Both are firsts. You can be in one." | Where two firsts overlap (PAC 11.10) |

- **One vertical line is now.** It stands a fifth of the width from the left (F), and everything moves under it. So most of the chart shows what comes.
- **The scale** has these steps for the whole width: 1, 3, 10, 30 and 100 days, 1, 3, 10, 30 and 100 years. It opens with the smallest that shows the next start and the one after it. In the Handover that is 100 days. The wheel, two keys or the triggers change it, and now stays where it is.
- **Under 10 days a night is shaded** on the rows of pads, because no flight leaves then.
- **Nothing on the chart is known by its color alone** (IFC 7). Each mark has a shape, and the name of an entry stands in full beside its tick. If two names would overlap, the later one moves down a row of cells, and if there are more than three in one place, they become "4 flights", which opens on one action.
- **"As a list"** shows the same entries as rows of text, by date: date, Site, name, word, line. It is what a screen reader reads, and what a test reads.

## 2.3 The entry

From top to bottom. A part that has nothing to say is left out.

| Part | Example |
|---|---|
| Name and word | "First hop 3 · Delegated" |
| Line | "Leaves on 26 April, 13:22 UTC, when the weather allows." |
| What has moved | "2 days later: First hop 2 didn't go. Wind on the pad." |
| What | "Count, version 3. Payload as last time" |
| For which units | "First hop, unit 3" |
| When | "As soon as it can be. Between 08:00 and 16:00 at the Site" |
| Its jobs | One row for each: name, hours, from, to. "Set on the pad  2,400 h  8 April to 16 April" |
| Tell me | "Stop the clock when it begins", a switch |
| Controls | Those of its line first (1.6). Then "Hand it over" or "Take it back", "Another", "Strike it" |

- **What, units and when** are the three that PAC 11.5 lets the player change here. Each opens its choice in its own place, and the chart shows what would come of it before it is let go.
- **A starting Commit** stands here only for a flight or a firing that is to run without the player: "Let it run" (PAC 11.10). It is guarded, stands at the lower right of this part, and never has the first focus (IFC 5). "Fly it" and "Watch it" lead to the Seat, the Console or the stand, and are Commited there, where the instruments are.
- **"Look"** opens the Console of a flight that is under way, with nobody in the seat. **"Take over"** is a second control beside it (PAC 11.9).

## 2.4 What comes next

The next stops of the clock that are known, with date and reason, the nearest first. They come from the forecast of 1.7, so they are as good as it is, and the list says above them "Known today".

| Stop | Is on the list when | Words |
|---|---|---|
| `job_done`, a unit | A `build` ends whose unit no entry of the program's takes | "Engine 9 is finished" |
| `job_done`, a Site | A Site is let go and nothing begins there by itself | "The stand is free" |
| `first_ready` | A flight is ready that the player has to start | "First hop 2 is ready on its pad" |
| `gate` | A test that the player started or attends reaches a gate that asks | "Firing 12 asks for its go" |
| `ended` | A first ends that was left to run | "First hop 2 is down" |
| `to_sign`, from release 1 | The last moment for the signature is near (PAC 11.6) | "Sign for First hop 4 before 3 March" |
| `begins` | An entry begins for which "Tell me" is on | "First hop 3 begins its count" |
| `entry`, `maneuver`, `closest_approach`, `sphere_change`, `out_of_reach` | From the plan of a vehicle, as PAC 12.7 has it | as there |

- **What the program does by itself is no stop.** A flight that is delegated, a firing that was handed over, and a unit that goes into one, all pass. That is what the hand-over is for.
- **A stop behind another** counts on the player doing at once what the first one asks for. So the list is right as long as they do.
- **With nothing on the list** the control of Run Ahead can't act, and its reason is "Nothing is booked. The clock can be set by hand." An empty calendar gives no reason to run anywhere, and running to nothing would be a menu (GDD 5.14).

**In the Handover** the list has the first five kinds, and `begins`. Their names are fixed now, so that the Watch Bill finds them when it comes (PAC 12.8).

**One word for the Procedures document:** PAC 4.7 stops Run Ahead for each unit that is finished. With fifty flights in line that would be fifty stops for nothing. So a unit counts only if nothing of the program's takes it. The rule that it has for the stand, "and no test waits for it", is the same rule.

## 2.5 Run Ahead along it

One control, in the frame at every place and here a second time (IFC 4.4). Whoever uses it at the Bench stays at the Bench: the clock runs, and the place doesn't change.

**How fast.** From where the clock stands to the next known stop the time runs evenly, and takes

```
T = 2 s + 1.5 s · log₁₀(days)          at least 2 s and at most 8 s of the player's time (F)
```

So a day takes 2 s, four weeks 4.2 s, a year 5.8 s and ten years 7.3 s. The chart runs under the line for now, and the date can be read all the time. If the core needs longer, it takes longer, and the clock says what holds it. The slowest 0.3 s at each end are for the eye and not for the rule.

**A stop that wasn't known** ends it at that moment, wherever that is.

**The first time that a text flies without the player** the clock passes it slowly: the flight, from the start of its count to its end, takes at least 4 s (F). The tick on the chart fills, the line of the entry says "On plan", and "Look" can be reached. From the second time on it passes like any other. This is the moment that Gate 3 is about: the player sees it leave, and nothing asks them to do anything.

**What the frame says** while a flight or firing that was handed over passes, at whatever place the player is:

| When | Line | Stays |
|---|---|---|
| It begins | "First hop 3 has left. It flies without you." with "Look" | Until it ends, at least 3 s |
| It has ended as planned | "First hop 3 is down. On plan." with "Its page" | 6 s |

- **It is no alert.** It has no sound, it stops nothing, it isn't on the list of alerts, and it takes no focus. A setting turns it off.
- **If several pass** in one run, the last line has them all: "4 flights are down. All on plan."
- **It never says** that the player may leave it alone, nor thanks them for having done so (TCH 7.3).
- **The moment of the count and the liftoff can be watched.** "Tell me" on the entry stops the clock when the count begins, and the player can go there. It is a line of the player's own, and always stops (PAC 12.7).

**Before it goes** it says once what would be lost on the way (PAC 12.9), such as "The window of First hop 4 ends on 2 May, and it waits for you."

## 2.6 What stops the clock in the Handover

The Watch Bill comes two milestones later. Until then this list is fixed. The names, and what each means, are those of PAC 12.7.

| Stop | A test that the player attends | One that was handed over, or left to run |
|---|---|---|
| `failure`, `warning`, `caution` | as PAC 4.7 | stops |
| `alert`, `gave_up`, `no_go`, `attitude`, `hold_point` | stops | stops |
| `trace` | marks it | stops |
| `gate` | stops | goes by itself |
| `ended` | no | stops if it was a first |
| `held`, `first_ready`, `begins` | – | stops |
| `job_done` | – | stops Run Ahead alone, by the rule of 2.4 |

`storm`, `impact` for a crew, `reserve`, `new_world`, `contact`, `silence`, `out_of_reach`, `entry` and the rest have nothing to stop for yet: both flights of the gate are uncrewed, last 16 minutes and stay in sight of the ground.

**A stop that comes while the player works at the Bench** changes nothing there. The clock stands, the line of the alert is in the frame, the draft stays as it is, and "Go there" waits.

## 2.7 With every hand

- **By keys and by gamepad alone** everything here can be done (IFC 7). The focus goes from the chart to the entry to what comes next. In the chart, left and right go to the entry before and after on the same row, up and down to the row above and below at the nearest date. One key selects "now".
- **Moving a mark** with the pointer and typing a date are the same act. The date can be typed wherever it is shown.
- **What a screen reader says** of a mark is the row of "As a list".

## 2.8 What goes on record

| What | Event (REC 3.4) |
|---|---|
| An entry is made, changed, handed over, taken back, moved or struck | Its Command, with its time. No event: nothing has happened to a vehicle yet |
| The program's starting Commit | 33 `gate` with flag "automatic", and the row of the test has `by` 2, or 3 with a waiver (REC 1.3) |
| A job is done | 43 `ground-work` where REC 3.4 has a word for it |
| An entry is held | None. It is worked out (1.6), and its reason is an event already |

In the Chronicle a flight has the line it always has (REC 10). Whether the player attended it stands in its row and not in the line.
