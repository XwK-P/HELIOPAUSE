# Sites, logistics and the Manifest

Status: the first half, 30 December 2026: the schedule of the Handover. The second half, the agency of Era I, follows.

This folder says when things happen and who does the work: what stands on the Manifest, where its dates come from, what moves them, how the clock runs along them, and what a flight costs the people at the pad. It is the document on Sites, logistics and the Manifest that the game design asks for in its section 7.12.

## Reading order

| Document | What it is | Read it when |
|---|---|---|
| [01 The schedule](01-the-schedule.md) | What an entry holds, how it comes about, its word and its line, where its dates come from and what moves them, who comes first, and what happens when a unit is late | You are building the schedule, or anything that waits for a date |
| [02 The chart and the clock](02-the-chart-and-the-clock.md) | How it is drawn, what the list of next stops holds, how Run Ahead runs along it, and what stops the clock in the Handover | You are building the Manifest or the clock's controls |
| [03 The pad](03-the-pad.md) | The file of the first pad, the hours of a flight, a no go, an explosion, and what comes back | You are defining the pad, or charging work to a Site |
| [04 The session, checks and open points](04-the-session-and-the-checks.md) | One session day by day with its dates, what is stored and sent, the checks, what is easy to change, and what others have to do | You are testing any of it, or you own a document that this one asks something of |
| [checks/](checks/) | A script that plays the rules, and prints every number that these documents call ours | You want to change a number |

## Authority

The game design document wins wherever this one disagrees with it. Of its neighbors: which text may run without the player, and every word for that, is in the Procedures document. The hours of a part are in Articles and the Bench. What a test leaves behind is in the Record. When each first is expected, and what a Site grows by, is in the campaign design. How a site file is written is in the technical design, 06.

This document owns the entry and its fields, the line, the forecast and its causes, the site files and their hours, and in its second half the workforce, Commitments and the time that a Study takes.

## How to cite

"SIT 1.9" is section 1.9, in document 01. Section numbers are stable: new material gets a new number, and old ones aren't used again. A check is `SIT-05`. Others are cited as they ask to be: GDD, CAM, BEN, PAC, REC, TCH, IFC for the interface direction, SIM and TECH.

## How to read the numbers

| Mark | Meaning |
|---|---|
| A source | Taken from there |
| "Our script" | [checks/check_schedule.py](checks/check_schedule.py) prints it or checks it |
| (F) | A first figure of ours. A session or a playthrough may change it |
