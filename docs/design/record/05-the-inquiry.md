# 5. The Inquiry

An Inquiry is the agency's open question about one failure. It asks three things: what failed, what caused it, and what will be different next time. It closes when the player answers the third with a Commit.

It isn't a task list, and it isn't a penalty. At the Stand, where nobody can be hurt, it holds nothing up.

**Every rule of this document reads what is shown and never what is hidden.** Two campaigns in which the player sees the same open, join and close their Inquiries alike, whatever lies behind it.

## 5.1 When one opens

At the moment the result of a test is kept (1.2), if one of its outcomes (4.2) is one of these:

| Outcome | Opens one? |
|---|---|
| Severity 3 or more: a unit, several, the vehicle, or a person | Yes |
| Severity 2, and the test ended early because of it | Yes |
| Severity 2 otherwise, or severity 1, such as chugging or a wall that ran hot | No. The trace can be asked for all the same, and the player may open an Inquiry with one control beside it |
| A soft contact with a world that isn't landable in the installed release | No (technical design 02, RUN-24) |

- **One for each test,** whatever broke in it. An engine that takes two tanks with it is one Inquiry. If two things failed that have nothing to do with each other, both stand in it with a trace each.
- **The same failure joins the open Inquiry.** The Inquiry then lists both tests. Their traces stand side by side, and what one shows and the other doesn't is the most useful thing on the page.
- **During a long flight** an Inquiry can be opened before the flight has ended, by keeping the loss (1.2, 4.1).
- **A failure that shows only after the result was kept** opens one at that moment, if the table above names it: an inspection finds the pumps broken after a firing that looked good, or a report or a recovery tells of a flight that was kept as "contact lost" (1.2). It names the old test, also when the next one has begun, and the row of that test stays as it was written. If that test has an open Inquiry already, the failure is added to it. If that one is closed, a new one opens and names it.
- **Failures outside a test,** such as a machine at a Site that wears out, open one by the same rule at the moment they are observed. The document on Sites may raise the bar for small machines.
- **In Free Flight** Inquiries open and ground nothing (CAM 2.12).

**Two failures are the same** if all of these hold for their free parts:

1. The subsystem has the same values in both units (6.2). It can be another block.
2. It is the same part.
3. The failure (3.8) is the same, or it isn't known yet in one of the two.
4. The shown traces share an origin of the same type and value name, or one of them has a gap.

This is asked when the result is kept, and again when an inspection or a replica makes one of the traces grow. If a later Inquiry turns out to be about the same failure as an older open one, it closes with "Joined to Inquiry 1", and its tests move there. The other way round nothing is taken apart: an Inquiry into two tests that turn out to differ shows both traces, and is closed by a change that answers both.

## 5.2 What stands in it

An Inquiry reads like an engineering finding (interface direction, 3.2):

1. **What happened,** in two to four sentences (5.7).
2. **The trace** (document 4), as far as it goes on that day. It grows when the inspection is done, when a report comes in or when a replica has been fired.
3. **The finding.** The game writes it from the trace: the origins with their wording of 4.8, or "Unknown beyond this point" with the reading that would have gone further. If there is a gap, the player may choose one entry of the second list as what the agency *takes* to be the cause. It is then written as "Taken to be the cause, not shown: the oxygen tank ran dry at 59.0 s." Nothing is computed from it. It only says which change will answer the question (5.4).
4. **What it covers** (5.3).
5. **What closes it** (5.4).

An Inquiry holds no field in which the player must type. A note can be added to it, as to every page.

## 5.3 What it covers

**The blocks involved** are the block of the unit that failed first (the free part), and every other block that has the same subsystem with the same values (6.2). If the pumps of block 1 failed and block 3 has the same pumps, both are covered. If block 3 has other pumps, it isn't. The rest of the vehicle isn't involved, however much of it was lost. With two outcomes, each has its own blocks.

**What that means:**

| | |
|---|---|
| Nobody aboard, nobody hurt | **Nothing is held up** (GDD 7.6). A Commit that uses a covered block carries one more line beside it: "Inquiry 1 is open on the pumps of block 1." |
| A test or flight of a covered block that runs on the program's authority | It goes on. A loss that proves a band wrong has widened it, and the worst case then decides as always (GDD 5.11) |
| A crew aboard, after an Inquiry in which nobody was hurt | The same line, and no grounding |
| After a person died, or was hurt with severity 5 (3.3) | The covered blocks are grounded for crewed flight until the Inquiry closes (GDD 7.6) |

**For a death or an injury of severity 5 the Crew's own rule says which block is involved,** and takes the place of the free part here, because the free part follows the worst loss and not the cause. It is the earliest seen event on a part of the vehicle that led to it and has severity 2 or more, or is a leak or a crack ([Crew, 5.9](../crew/05-when-someone-is-hurt-or-dies.md#59-what-is-grounded)). Every other block with the same subsystem and the same values is covered as above.

**The document on the Crew has the rest:** what is grounded in each case and what a crew does that is already flying a covered block ([5.9 and 5.10](../crew/05-when-someone-is-hurt-or-dies.md#59-what-is-grounded)), and that an Inquiry into a death takes at least 56 days and has words of its own (5.8 there). It keeps the definition of "blocks involved" given here.

## 5.4 How it closes

By a Commit, in one of three ways (GDD 7.6). At the Stand the first two happen by themselves when the player goes on in a sensible way.

**What has to change** is one of the *named causes*: the shown origins, and with them the entry that the player has taken to be the cause. If the trace has a gap and nothing was taken, every entry of its second list that isn't struck off counts as named. The rule reads that list from the row of the Inquiry (5.6, `listed`).

| Way | Which Commit | It closes the Inquiry when |
|---|---|---|
| **1. The design changed** | One that builds a unit, or starts the count or the flight of an article of the same family | A named value of the design is another one than in the unit that failed, or any value of the subsystem that failed is. It doesn't matter whether the block is new: going back from a steel wall to block 1 with its nickel is a change |
| **2. The plan, the Procedure or the hardware's history changed** | One that starts a count or a flight | A named value of the plan or line of the Procedure is another one now. Or a named order isn't in the Procedure that starts. Or earlier use was named and this unit has less of it than the failed one had. Or the build was named and this unit has a better quality level |
| **3. Signed** | One on the page of the Inquiry | Always: "The cause is understood and accepted." If the trace has a gap: "The cause isn't known. We go on without it." |

- **The first two aren't a second Commit.** Beside the Commit that builds or fires stands one more line: "Closes Inquiry 1: run for 45 s, was 70 s". It is set, and the player can unset it. If a gap is open and nothing was taken, the line says so: "Closes Inquiry 1 with its cause unknown: run for 45 s, was 70 s".
- **While an inspection that may close the gap is still to come,** the line stands there unset, and says why: "Closes Inquiry 1 with its cause unknown: run for 45 s, was 70 s. The inspection may show more, on 8 January." Where it has one row, as on the Console, it says "Inquiry 1 waits for 8 January.", and one action shows the rest. The next count can start before that day (BEN 5.7), and a question shouldn't close by itself two days before its answer comes. If the player leaves it unset, the Inquiry stays open, and the next Commit that answers it closes it.
- **What an inspection adds to the same failure after the close** stands on the page of the test and, with its date, below the finding. The finding itself stays as the player saw it (5.6). Another failure opens an Inquiry of its own (5.1).
- **After a person was hurt or died** the line stands there unset. Closing that Inquiry is always an act of its own.
- **An order by hand** that was named is answered by the next ordinary firing. So a player who shut a valve to see what happens closes the Inquiry by firing the supplied Procedure again.
- **With two failures in it,** a change closes the Inquiry when it answers both. If it answers one, the page says which, and the other stays open.
- **What doesn't close it:** fitting a sensor, building another unit of the same block, firing the same plan again. These are ways to learn more. Beside such a Commit stands "Inquiry 1 stays open".
- **Weather, a hit or a storm** as the only cause leaves the signature.
- **An Inquiry can stay open for years.** Nothing presses for it.
- **Closing writes an event** `decision/inquiry-closed`, whose parents are what the shown chain rests on: its observations and orders.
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
| `outcomes` | For each test, the events of 4.2 and of their free parts. The World keeps these events and what led to them as long as the Inquiry is open (3.1) |
| `listed` | For each outcome, the events of the second list at its gaps (4.5): 200 at most, the latest (first figure). Worked out when the Inquiry opens, by the rule of 4.5 that keeps it from telling who is guilty. When a trace grows, it changes only in the ways that 4.5 allows. It is never made from the history, nor from whatever else the World still holds |
| `covers` | The blocks involved, and the subsystem. Worked out when it opens, and again for each block made while it is open |
| `grounds` | Whether it grounds crewed flight |
| `taken` | The candidate that the player takes to be the cause, or none |
| `struck` | The candidates that a replica has struck off |
| `finding` | Written at the close: the origins or gaps by event, the wording of 4.8 and the three times of 4.7, **as they were shown** |
| `close` | The event that closed it, the way (1 design, 2 plan or history, 3 signed, 4 joined), and for a change the value's name, its old and its new value |

**Why `listed` is stored:** a Commit that changes one of these entries can close the Inquiry (5.4). That is a rule, and an innocent event on the list has no other reason to stay in the World. The World holds these events as long as the Inquiry is open (3.1), and the box on the page shows them from here.

**What was shown goes into the command** that closes the Inquiry, just as a Commit names the prediction that was shown. So a campaign that is played again from its commands gets the same row, also in a later version of the game that would compute a time a little differently. What the player signed stays.

Which Inquiries are open comes back with a rewind. The evidence, a recording that starts before the Last Good Moment, is stored by the technical design (04, section 5).

## 5.7 The words of the summary

Two to four sentences, always in this order. The same sentences stand on the panel after a loss (1.2) as far as the free part allows, and on the first page of an Inquiry.

| Sentence | Template | When |
|---|---|---|
| 1. Unit, moment, run | "{Family} {serial number} failed {time} into its {nth} static fire." If nothing was started: "{Family} {serial number} failed at {time of day}, {the phase, as the Procedure names it}." | always |
| 2. What happened to the part | The sentence of the free part's mechanism (3.8), or "The {part} failed." | after the result is kept |
| 3a. Why | "It began with {origin, in its second form (4.6)}." For several: "It began with {n} causes: {origins}." | the trace is whole |
| 3b. | "Unknown beyond this point: {what carried} carried no {reading} sensor." or "the {reading} sensor had stopped at {time}." or, if every reading was there, "no reading showed more." | it has a gap |
| 3c. | "The inspection may show more, on {date}." | it has a gap that the inspection may close, and that isn't done |
| 4. What was recorded | "Every channel it carried was recorded." or "{n} of {m} channels were recorded to the end." | always |

For the plan of 70 s: "Engine number 7 failed 59.1 s into its second static fire. The pumps raced and burst. It began with the plan: run for 70 s, where the default is 30 s. Every channel it carried was recorded."

With a wall of steel and no sensor on it: "Engine number 11 failed 11 seconds into its first static fire. The chamber wall burned through at the throat. Unknown beyond this point: the engine carried no throat wall sensor. Every channel it carried was recorded."

For a tank drained with its vent shut: "Alcohol tank number 2 failed at 22:14, while it was drained. The alcohol tank buckled. It began with 2 causes: an order by hand: the alcohol tank's vent was shut; an order by hand: the alcohol tank's drain was opened. Every channel it carried was recorded."

- **Time** is given to a tenth of a second in a firing, and in whole seconds in a sentence that a voice reads.
- **When a person died or was hurt with severity 5** the page begins with the sentences of the [document on the Crew, 5.8](../crew/05-when-someone-is-hurt-or-dies.md#58-the-inquiry), plain and without any understatement (GDD 9.2). They take over 3a to 3c from here.
- **No sentence starts with a judgment.** "Good test" is the flight controller's to say, on the loop.
