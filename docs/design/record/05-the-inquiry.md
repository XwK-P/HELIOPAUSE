# 5. The Inquiry

An Inquiry is the agency's open question about one failure. It asks three things: what failed, what caused it, and what will be different next time. It closes when the player answers the third with a Commit.

It isn't a task list, and it isn't a penalty. At the Stand, where nobody can be hurt, it holds nothing up.

## 5.1 When one opens

At the moment the result of a test is kept (1.2), if its outcome (4.2) is one of these:

| Outcome | Opens one? |
|---|---|
| Severity 3 or more: a unit, several, the vehicle, or a person | Yes |
| Severity 2, and the test ended early because of it | Yes |
| Severity 2 otherwise, or severity 1, such as chugging or a wall that ran hot | No. The trace can be asked for all the same, and the player may open an Inquiry with one control beside it |
| A soft contact with a world that isn't landable in the installed release | No (technical design 02, RUN-24) |

- **One for each test,** whatever broke in it. An engine that takes two tanks with it is one Inquiry.
- **The same failure joins the open Inquiry.** "The same" means the same block, the same part, the same mechanism, and origins that share at least one of the same type and value name, or a gap in both. The Inquiry then lists both tests. Its two traces stand side by side, and what one shows and the other doesn't is the most useful thing on the page.
- **During a long flight** an Inquiry can be opened before the flight has ended (4.1). If the player goes back later, it is gone with the rest.
- **Failures outside a test,** such as a machine at a Site that wears out, open one by the same rule at the moment they are observed. The document on Sites may raise the bar for small machines.
- **In Free Flight** Inquiries open and ground nothing (CAM 2.13).

## 5.2 What stands in it

An Inquiry reads like an engineering finding (interface direction, 3.4):

1. **What happened,** in two to four sentences (5.7).
2. **The trace** (document 4), as far as it goes on that day. It grows when the inspection is done, when a report comes in or when a replica has been fired.
3. **The finding.** The game writes it from the trace: the origins with their wording of 4.8, or "Unknown beyond this point" with the reading that would have gone further. If there is a gap, the player may choose one entry of the second list as what the agency *takes* to be the cause. It is then written as "Taken to be the cause, not shown: the oxygen tank ran dry at 59.0 s." Nothing is computed from it.
4. **What it covers** (5.3).
5. **What closes it** (5.4).

An Inquiry holds no field in which the player must type. A note can be added to it, as to every page.

## 5.3 What it covers

**The blocks involved** are the block of the unit that failed first (the free part), and every other block that has the same subsystem with the same values (6.2). If the pumps of block 1 failed and block 3 has the same pumps, both are covered. If block 3 has other pumps, it isn't. The rest of the vehicle isn't involved, however much of it was lost.

**What that means:**

| | |
|---|---|
| Nobody aboard, nobody hurt | **Nothing is held up** (GDD 7.6). A Commit that uses a covered block carries one more line beside it: "Inquiry 1 is open on the pumps of block 1." |
| A test or flight of a covered block that runs on the program's authority | It goes on. A loss that proves a band wrong has widened it, and the worst case then decides as always (GDD 5.11) |
| A crew aboard, after an Inquiry in which nobody was hurt | The same line, and no grounding |
| After the loss of a Crew member | The covered blocks are grounded for crewed flight until the Inquiry closes (GDD 7.6) |

**What we leave to the Crew document:** whether a person who was hurt but lives also grounds, what happens to a crew already flying a covered block beyond the alert of GDD 7.6, how long an Inquiry into a death takes at least, and its words. That document must keep the definition of "blocks involved" given here or change it for both.

## 5.4 How it closes

By a Commit, in one of three ways (GDD 7.6). At the Stand the first two happen by themselves when the player goes on in a sensible way.

| Way | Which Commit | Finding |
|---|---|---|
| **The design changed** | The Commit that builds a unit of a new block, if at least one origin is a `decision/design` or `decision/block-frozen` and its value, or any value of the failed subsystem, is another one now | "Closed by a change: wall metal copper-chromium, was steel" |
| **The Procedure or the plan changed** | The Commit that starts a count or a flight, if at least one origin is a value of the plan, a line of the Procedure or an order, and it is another one now | "Closed by a change: run for 45 s, was 70 s" |
| **Signed** | A Commit on the page of the Inquiry | "The cause is understood and accepted." If the trace has a gap: "The cause isn't known. We go on without it." |

- **The first two aren't a second Commit.** Beside the Commit that builds or fires stands one more line: "Closes Inquiry 1: run for 45 s, was 70 s". It is set, and the player can unset it. If a gap is open, the line says so: "Closes Inquiry 1 with its cause unknown".
- **An order by hand** that was the origin counts as changed when the next firing starts a Procedure that doesn't contain it. So a player who shut a valve to see what happens closes the Inquiry with the next ordinary firing.
- **What doesn't close it:** fitting a sensor, building another unit of the same block, firing the same plan again. These are ways to learn more. Beside such a Commit stands "Inquiry 1 stays open".
- **An Inquiry can stay open for years.** Nothing presses for it.
- **Closing writes an event** `decision/inquiry-closed`, whose parents are the observations on the shown chain.
- **The game never says whether the right cause was fixed.** If the cause was another one, the failure can come back (document 10, FLR-M13), and 5.5 says what the player reads then.

**What it does to the hardware** is the simulation's affair: a new block has the flaws of its values, a flaw of the design that was found and worked on is struck for this agency unless it is hard to fix, and a limit in a Procedure keeps a flaw from being set off (FLR-M5, M13). At the Stand no flaw can be worked on by itself. That takes the corrective work of FLR-M13, which comes with the whole Record. Until then the player can change the part or accept the cause.

## 5.5 When it happens again

If the same failure (5.1) comes back after its Inquiry was closed, a new one opens. Its first sentence names the old one, as a fact: "Inquiry 1 closed on 14 January with a change: run for 45 s, was 70 s. The pumps failed again." Both traces stand side by side.

## 5.6 The row of an Inquiry

While it is open it stands in the World. When it closes, it is written once to the history.

| Field | Holds |
|---|---|
| `id` | Its number, counted up in the campaign |
| `opened`, `closed` | Two times. The second is empty while it is open |
| `tests` | The tests it covers, the first one first |
| `outcomes` | For each, the event of 4.2 and that of the free part |
| `covers` | The blocks involved, and the subsystem. Worked out when it opens, and again for each block made while it is open |
| `grounds` | Whether it grounds crewed flight |
| `taken` | The candidate that the player takes to be the cause, or none |
| `finding` | Written at the close: the origins or gaps by event, the wording of 4.8 and the three times of 4.7, **as they were shown.** A later version of the game may compute them a little differently, and what the player signed stays |
| `close` | The event that closed it, the way (1 design, 2 procedure, 3 signed), and for a change the value's name, its old and its new value |

Which Inquiries are open comes back with a rewind. The evidence, a recording that starts before the Last Good Moment, is stored by the technical design (04, section 5).

## 5.7 The words of the summary

Two to four sentences, always in this order. The same sentences stand on the panel after a loss (1.2) as far as the free part allows, and on the first page of an Inquiry.

| Sentence | Template | When |
|---|---|---|
| 1. Unit, moment, run | "{Family} {serial number} failed {time} into its {nth} static fire." | always |
| 2. What happened to the part | The sentence of the free part's mechanism (3.8), or "The {part} failed." | after the result is kept |
| 3a. Why | "It began with {origin, as 4.6 says it}." For several: "It began with {n} causes." | the trace is whole |
| 3b. | "Unknown beyond this point: {what carried} carried no {reading} sensor." or "the {reading} sensor had stopped at {time}." | it has a gap |
| 4. What was recorded | "Every channel it carried was recorded." or "{n} of {m} channels were recorded to the end." | always |

For the plan of 70 s: "Engine number 7 failed 59.1 s into its first static fire. The pumps raced and burst. It began with the plan: run for 70 s, where the default is 30 s. Every channel it carried was recorded."

With a wall of steel and no sensor on it: "Engine number 11 failed 11 seconds into its first static fire. The chamber wall burned through at the throat. Unknown beyond this point: the engine carried no throat wall sensor. Every channel it carried was recorded."

- **Time** is given to a tenth of a second in a firing, and in whole seconds in a sentence that a voice reads.
- **When a person was hurt or lost** these sentences aren't used. The Crew document writes its own, plain and without any understatement (GDD 9.2).
- **No sentence starts with a judgment.** "Good test" is the flight controller's to say, on the loop.
