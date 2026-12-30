# Sites, logistics and the Manifest

Status: 30 December 2026. The first half, documents 01 to 04, is the schedule of the Handover. The second, documents 05 to 09, is the agency of Era I up to release 1.

This folder says when things happen and who does the work: what stands on the Manifest, where its dates come from, what moves them, how the clock runs along them, and what a flight costs the people at the pad. It is the document on Sites, logistics and the Manifest that the game design asks for in its section 7.12.

## Reading order

| Document | What it is | Read it when |
|---|---|---|
| [01 The schedule](01-the-schedule.md) | What an entry holds, how it comes about, its word and its line, where its dates come from and what moves them, who comes first, and what happens when a unit is late | You are building the schedule, or anything that waits for a date |
| [02 The chart and the clock](02-the-chart-and-the-clock.md) | How it is drawn, what the list of next stops holds, how Run Ahead runs along it, and what stops the clock in the Handover | You are building the Manifest or the clock's controls |
| [03 The pad](03-the-pad.md) | The file of the first pad, the hours of a flight, a no go, an explosion, and what comes back | You are defining the pad, or charging work to a Site |
| [04 The session, checks and open points](04-the-session-and-the-checks.md) | One session day by day with its dates, what is stored and sent, the checks, what is easy to change, and what others have to do | You are testing any of it, or you own a document that this one asks something of |
| [05 People and work](05-people-and-work.md) | How many people the agency has, how the Sites share them, what work costs, what is given back, and the first weeks of a campaign | You are building the workforce, or anything that takes time |
| [06 Commitments](06-commitments.md) | What can be promised, what a promise is worth, the floor and the room, the panel, and what keeps it from becoming a mission | You are building promises, or their lines in the Chronicle |
| [07 Studies](07-studies.md) | How long each takes, who does it, how the Manifest offers it | You are building Studies |
| [08 The Sites of Era I](08-the-sites-of-era-1.md) | Founding and changing a Site, the launch complex as a machine, what each Site costs, the calendar of the reference agency, stations, ships, and the file of a launch site | You are building a Site, a launch site or an antenna |
| [09 Pace, later eras and checks](09-pace-later-eras-and-checks.md) | The Rule Pace, what must stay possible later, people off the Earth, cases by hand, checks, asks and open points of the second half | You are testing any of it, or designing a later era |
| [checks/](checks/) | Two scripts that play the rules, and print every number that these documents call ours: one the schedule by minutes, one the agency by days | You want to change a number |

## Authority

The game design document wins wherever this one disagrees with it. Of its neighbors: which text may run without the player, and every word for that, is in the Procedures document. The hours of a part are in Articles and the Bench. What a test leaves behind is in the Record. When each first is expected, and what a Site grows by, is in the campaign design. How a site file is written is in the technical design, 06.

This document owns the entry and its fields, the line, the forecast and its causes, the site files and their hours, the workforce, Commitments, Pace, the time that a Study takes and what a Site costs.

## How to cite

"SIT 1.9" is section 1.9, in document 01, and "SIT 6.4" is in document 06. Section numbers are stable: new material gets a new number, and old ones aren't used again. A check is `SIT-05`. Others are cited as they ask to be: GDD, CAM, BEN, PAC, REC, TCH, IFC for the interface direction, SIM and TECH.

## How to read the numbers

| Mark | Meaning |
|---|---|
| A source | Taken from there |
| "Our script" | In documents 01 to 04 [checks/check_schedule.py](checks/check_schedule.py) prints it or checks it, in 05 to 09 [checks/check_agency.py](checks/check_agency.py) |
| (F) | A first figure of ours. A session or a playthrough may change it |
