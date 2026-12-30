# 11. Handing it over

A Procedure that has once done what was predicted may do it again without the player. This document has the rule that decides it, what the player reads and answers on the way there, and what a change costs. It is GDD 5.11, 5.12 and 7.3 down to the questions a program asks. The statistics are PRE-M6 and PRE-M9, the conditions and points are [REC 6.6](../record/06-heritage.md#66-the-conditions-a-band-is-learned-from), and the texts and their hashes are [technical design 05](../../tech/05-procedures-and-mods.md), section 11.

## 11.1 Four words

They are the GDD's, and no screen uses another word for them.

| Word | On a Procedure or an entry of the Manifest it means | The player |
|---|---|---|
| **Certified** | It has been flown clean on a block of this Article. The word stands beside the text, with the Envelope it was shown in | May hand it over |
| **Delegated** | The program starts it and the player needn't Commit | Can look, take over, or take it back |
| **Waiver** | It would leave what has been shown, and its worst case still clears every line of the Margin Sheet | Signs with a Commit, or refuses |
| **First** | No certified Procedure covers it, or its worst case doesn't clear | Commits it, and flies it, watches it, or lets it run |

**Certified belongs to a text. The other three belong to one flight** and say who has to start it. A text can be certified and its next flight a first all the same.

## 11.2 The rule that certifies

It is asked for every text of a flight or test by itself, at the moment its run ends, and the verdict counts from the moment the result is kept (REC 1.2). A result that a rewind takes back certifies nothing. A flight that goes on for years is taken in part by part, by the rule of REC 1.2. So an ascent is certified while its satellite flies on. Five questions, in this order:

| | Question | If not, the first reason is |
|---|---|---|
| 1 | Did the run end at its last statement? A `start` there counts. And if new orders came (12.5), does every line that had run by then go on in them? | "It didn't reach its end: {how it ended}.", or "New orders changed what it had already done: {line}." |
| 2 | Was no unit lost while it ran? A stage that a text of this flight drops on purpose isn't lost, whenever it comes down | "A unit was lost: {unit}." |
| 3 | Was no gate of it passed past a limit? | "{Gate} was passed past a limit: {row}." |
| 4 | Was the worst value read, for every line of the Margin Sheet, every `needs` and every `limit`, no worse than the bad edge of its band? | "It was worse than its worst case: {quantity} reached {value}, and the band ended at {edge}." |
| 5 | Did neither the player's hand nor the Copilot take a control in it? | "{Controls} were flown by you", or "by the Copilot". "The draft made from it can have this flight." (11.4) |

If all five are yes, the page says: "{Title} may fly without you now, inside what this flight has shown."

- **The band is the one that the last gate showed,** at the edge that is drawn (PRE-M6). A text that passes a gate on its way has one stretch before it and one after, each with its own worst value and its own band, and question 4 is asked for each stretch. The Record keeps the numbers from the gate on (REC 1.3, `extremes`), so nothing is worked out anew with what is known later.
- **It is one-sided.** Only the side on which the limit lies counts.
- **Each text has its own part of the flight,** and the worst values are kept for each part. So a flight that came down too hard has still certified its ascent. What a later text does changes no earlier verdict. A line that a part gives no value for, such as the touchdown speed in a climb, isn't asked there.
- **What was set before the starting Commit,** such as the battery (9.1), isn't in the hand when the run begins and doesn't count for question 5.
- **What no instrument read is no reason against.** The truth isn't one either, because then the page would tell the player what no instrument showed. The page names it: "Nobody saw the oxygen inlet." The point then claims the mild edge only (REC 6.6, rule 1), so an instrument left out is paid for with a narrower Envelope.
- **What an inspection finds afterward changes nothing.** A certification is never withdrawn (GDD 5.11). The finding moves the band, and the worst case then decides (11.6).
- **A failure on the way is no reason by itself,** result 6 of REC 1.3 included. If the spare took over and nothing went past its bad edge, the plan held.
- **A line of the sheet that the plan itself had past its limit** is no override (3.8), so such a flight can certify. It will hardly ever leave by itself, because its worst case doesn't clear.
- **Nothing asks for a second flight.** One clean run is enough, and its Envelope is narrow.
- **A rehearsal certifies nothing.** The Simulator says so where the verdict would stand: "Rehearsed. It counts when it is flown."

**Text by text.** The first flight has four texts (8.1), and each gets its own verdict and its own point.

| The flight | Count | Ascent | Entry | Drain |
|---|---|---|---|---|
| As planned, all of it left to the texts | certified | certified | certified | not run |
| An abort at 100 s, down safely | certified | no: 1 | certified | not run |
| A no go at the liftoff | certified | no: 1 | not run | certified |
| Pitch by hand or by the Copilot in the climb, all else as planned | certified | no: 5, the draft has it | certified | not run |
| The tower's gate passed past its limit | certified | no: 3 | certified | not run |

- **The way through** is the first text and every one that the last statement of the one before starts. All of them have to be certified before a flight can leave by itself.
- **What only an `else` or an ending starts** belongs to the branch. A branch that no clean flight took is certified with the text as written (GDD 5.11), so the drain needn't have run.
- **A text without an end,** such as standing orders, ends for this rule when the first turn of its last `repeat every` is over, or 30 days after it began if that is later (first figure). It takes its point then, and runs on.
- **A text that new orders replace** (12.5) gets no verdict. The new one is judged by its own part, from the change of places on.

## 11.3 What a certification holds

The core keeps for each: the logic hash and the module that flew, the limits that flew, the block, whether a crew was aboard, and the points. Two rules say which conditions a point has:

- **One list for everything that flies.** Nobody says what kind a text is. Each condition of REC 6.6 is taken over the text's own part of the flight. One that this part doesn't touch (no air, no burn, no landing) stands at its mild edge, where it covers nothing and asks nothing. REC 8.2 says for each when a part touches it. A temperature has no mild side: while the plan has none it is left out, and when it has one, only a flight that has one too counts. A test stand has its own list, and there the mixture is like that: a firing whose mixture has no value doesn't count for a plan that has one.
- **Three things must be the same** and are no matter of degree: the Site it starts from, whether a crew is aboard, and the Site it comes down at. A splashdown or a landing away from any Site has none to match. **Two Sites are never one,** also on the same coast. Each has its own pad, water and weather.

How far one clean flight reaches, by PRE-M9, if everything else is the same:

| Condition | Flown | Covered up to |
|---|---|---|
| Wind aloft | 8 m/s | 15.3 m/s |
| Payload over design payload | 0.60 | 0.74 |
| Highest acceleration over its limit | 0.70 | 0.77 |
| Longest burn over the design life | 0.10 | 0.22 |
| Oxygen's temperature | 90.0 K | 87.6 to 92.4 K |

Milder is always covered. Small steps add up: a quarter of a length in five conditions at once lies outside.

**Saying what lies outside.** "Outside" alone helps nobody, so the game names the conditions that make it so, with what is planned and what has been shown: "Outside what has been shown: wind aloft 22 m/s, shown up to 15." Which ones those are, how far each has been shown and the sentences are the Record's (REC 8.3). A Site, a crew or a landing Site that no point has comes before all others, with both names: "from Kourou, flown from Cape Canaveral".

## 11.4 Flown by hand or by the Copilot

The hand certifies as well as any text (GDD 5.11), but what it certifies is the draft.

1. After the flight the page has one control: "Make a draft of this flight". The rules are technical design 05, section 10.
2. It makes a draft of each text in which a control was taken. Every text before it on the way through is copied with it, because its last line has to start the draft. The other texts stay as they are.
3. The whole flight is flown once more without the player, from the same start and with the drafts in their places, as a job in the background. It says so: "Checking whether the draft flies as you did."
4. Drafts and copies are judged one by one. Where the recorded part passes questions 1 to 4 and the part that the job flew does too, the text is certified as it stands, with the recorded flight as its evidence.
5. Where only the job fails, the page names the reason and the step, and the draft waits for changes.

- **Whoever changes the draft afterward** has changed a certified text, and 11.8 holds.
- **The text the flight was begun with** gets no evidence from a part in which a hand took a control. The bands learn from it all the same.
- **One verb that the Copilot does once** at the player's word (9.6) counts as taken.

## 11.5 The first hand-over

In a campaign it is the acceptance firing of the second engine, within the first half hour (CAM 2.4). That is `base.static-fire` with 5 s in the plan and no text of its own. The player's own firings have certified it, and 5 s is milder than what they have shown.

- **It is offered once for each certified text,** when something is waiting that needs the same text: a unit in the queue, a next flight. One line under the verdict: "Unit 2 needs the same firing. Let it run without you?" with one control, "Hand it over". Nothing opens, and whoever goes on has declined.
- **After that the control stays** where the text is listed on the Bench and on its entries of the Manifest.
- **Handing over is the Commit that the later flights run on** (GDD 2.4). It is made once for all of them. It can be taken back, with "Take it back" in the same place, until the program has started the count, so it has no guard. It costs nothing and earns nothing.
- **The entry it makes** says what, for which units, and when: "Acceptance firing, each new unit of this block, as soon as the stand is free." Those three can be changed there. What else an entry has is for the document on the Manifest.
- **A new block** isn't covered by "this block". The entry then asks for its waiver (11.7) or waits as a first.

## 11.6 Who starts it: the three questions

They are asked for each flight that the program is to start.

| Every text on the way through certified, and with a crew if one is aboard? | Worst case clears every line of the Margin Sheet? | Same block, and inside the Envelope? | The flight is |
|---|---|---|---|
| no | not asked | not asked | a first |
| yes | no | not asked | a first, and the entry is held |
| yes | yes | no | on a waiver |
| yes | yes | yes | delegated |

- **"Certified" in the first question** means this logic hash, or one that differs only by stricter limits (11.8), on any block of the Article.
- **They are asked** when the entry is made, whenever something is learned about the block, and at the moment the program would start the count. The last answer counts.
- **The weather is asked on the day.** Until then wind stands at its mild edge, the temperatures are left out, and the entry says "when the weather allows". When the count begins, the forecast for the liftoff decides. Before the go the balloon's wind and the gauges take its place.
- **At the go it is asked once more.** Each condition has to be covered, by the Envelope or by a signature (11.7), and the worst case has to clear. While that isn't so, the go gate reads no go, also if its `needs` hold. When its time is up it runs its `else`, and the entry waits for another day.
- **A day outside the Envelope is waited out** as long as the entry's window allows. The program asks for a waiver when the forecast has no day inside for the rest of the window, and at the latest 24 hours before it ends (first figure). So nobody signs for wind who could have waited.
- **A held entry says why:** "Held: propellant left would be 40 kg short in the worst case." It raises one alert. It leaves by itself again when the worst case clears, for example after a test has narrowed the band.
- **A flight that went wrong** needs no rule of its own. The band is wider now, and the second question decides about the next. An open Inquiry holds up nothing by itself. Only after a death does it ground the blocks involved for flights with a crew (REC 5.3).

## 11.7 The waiver

It is one panel, and it stands on the entry in the Manifest. The alert's "Go there" leads to it.

| Part | Shows |
|---|---|
| What | The flight, its date, and until when an answer helps: "Leaves on 4 March. Answer before 3 March, 18:00 UTC." |
| Outside what has been shown | One row for each condition that REC 8.3 names: planned, and shown up to. If small steps have added up, its sentence for that. A Site, a crew or a landing Site that doesn't match has the two names. For a new block one row more: "Block 3 has not flown. Block 2 has, 4 times clean" |
| What could still go wrong | The three lines of the Margin Sheet that are closest in the worst case, with that worst case and the limit |
| The answer | "Sign", the guarded Commit control, and "Not this one" |

- **It is for one flight, and reaches as far as the values that it shows.** One that was signed for a planned wind of 22 m/s covers 22 at the go and not 23. Every condition that it doesn't name needs the Envelope as always. If the flight is clean, the Envelope has grown, and the next like it needs none.
- **Until waivers are built,** a flight that would need one waits for the player as a first.
- **No answer in time** is "not yet": the flight stays where it is, and the entry says so.
- **After "Not this one"** the entry waits for the player: they Commit it themselves, change the plan, or strike it.
- **It is never offered** when a line isn't cleared, nor for the first flight of a Procedure with a crew aboard. Then the entry says "first", and which of the two is the reason.
- **On record** is one row for each condition outside, with planned and how far it was shown, one row for the closest line with its worst case and its limit, and for a refusal the same rows with the word "refused". They belong to the signing Commit, and the Why trace can end there.

## 11.8 What a change costs

While a certified text is edited, one line under the changed one says what the change does. It is there before the draft is saved, so nobody finds out on the Manifest.

| The change | The line says |
|---|---|
| A name, a note, a comment, which quantity the Call is about | nothing |
| A value of the plan with which the text gives orders, inside the Envelope | nothing |
| The same, outside it | "Outside what has been shown. The next flight needs your signature, or your own Commit." |
| The number of a limit, stricter | "Stricter. It stays certified." |
| The number of a limit, looser, also by a value of the plan that stands only in limits | "Looser. It has to be flown before it can leave without you." |
| Anything else that it does, also in a text that it starts | "This does something new. It has to be flown before it can leave without you." |

- **Which way is stricter.** The side of a comparison that has no reading in it is worked out with the old numbers and with the new ones, and the two results are compared. Where the reading has to stay under it, less is stricter, and where it has to be over it, more. A shorter `within` of a gate is stricter too. Under a `not`, in an `or` or an `any`, or with readings on both sides, a change is "anything else", and so is another comparison, another reading, or another number on the side of the reading, such as the 0.9 in `abs(oxygen.level - 0.9) < 0.01`.
- **Several limits may change at once.** If all of them are stricter it stays certified, and if one is looser it has to be flown.
- **A setting is no limit.** A value of the plan with which the text gives orders, such as the throttle, the loads or the cutoff speed, is judged by the Envelope alone, also where a gate compares something with it.
- **Each point keeps the limits that it flew with,** and counts for a plan only if none of the plan's limits is looser (REC 8.2).
- **Taking a change back** gives the old hash, and with it the old certification.
- **Entries that use the old version keep it** until the player says "Use the new one" on the entry. A new version never slips into a flight that has been handed over.
- **After a game update** the stored module flies on. Its bands are worked out again, and a line that no longer clears makes the entry held.

## 11.9 While it flies without the player

- **The entry says "on plan"** until the flight ends or shows trouble, and for a far vehicle without a crew also how old the last report is (GDD 7.3, item 12). It never says whether the flight was worked out in full or from a table.
- **Its gates** go by themselves while their `needs` hold, the go gate too, and run their `else` when the time is up. A `gate hold` still waits, stops the clock and alerts. So a text that is meant to leave without the player has none, and the reference texts that 13.6 marks for it have none.
- **Looking changes nothing.** "Look" opens the Console or the cockpit with everything on it, and nobody is in the seat. No control answers. "Take over" is a second control: it takes the Seat, or the Console with its delay. The flight is then the player's, and the entry says "taken over by you". All six rows of "Who flies" then stand at "Procedure", until the hand takes something. Leaving gives the flight back to its text, and to no program: it goes on like a first that is left to run.
- **A go that was given stays given,** by the program, or by "Let it run" for a first without a crew (11.10). Whoever took the Seat before the go and left it again hasn't taken it back, and the go gate goes by itself. Whoever still sits there when it opens answers it. For a flight that was handed over that go is still the program's, so what 11.6 asks at the go is asked all the same. **With a crew aboard it is otherwise:** once somebody has taken such a flight over before its go, the go gate waits for the player, as in every first with a crew.
- **A flight that was taken over certifies like any other.** If no control was touched, question 5 is yes.
- **Trouble** is what an instrument on the vehicle shows: a caution, a gate that says no go, a trace that leaves its band. The clock is out of warp by then, and one line says what: "Weather satellite 2: chamber pressure is past its limit." It has "Go there". Nothing waits for the player: the text goes on, and its rules and endings do what they say.
- **About one healthy flight in a hundred** stops the clock for a trace that leaves its band and comes back (GDD 7.3). The line then says "left its band, no limit reached", so the player can tell it from a caution.

## 11.10 Starting a first

A first has the starting Commit of 3.2 with one row more: how the player wants to be there. That of a flight has a second one, the hour of its count: "Count from 12:52 UTC, liftoff at 13:22", or "Now". Which hours it offers is said by the document on Sites and the Manifest.

| Choice | What it means |
|---|---|
| Fly it | The player takes the Seat or the Console. "Who flies" is filled as 9.6 has it, with the Copilot at first |
| Watch it | The same place, and all six rows stand at "Procedure" until the hand takes something, whatever the setting of 9.6 says. Only so does an attended flight certify its texts and not drafts, and the row says that |
| Let it run | Nobody is there. Without a crew this one Commit is the go as well, and the panel says so. With a crew aboard the go gate waits for the player as always. All other gates but a `gate hold` go by themselves while their `needs` hold |

- **The default** without a crew aboard is "Watch it", as long as a text on the way through isn't certified. So whoever goes on with every default has a certified text at the end. In all other cases it is what was chosen last for this vehicle, and "Fly it" the first time. On a test stand, which has no Copilot, "Fly it" and "Watch it" are the same. Beyond light-time reach only "Let it run" is there, and the row says why.
- **It can be changed at any moment** by taking the Seat or leaving it. Only the go stays with the choice: a first that began with "Fly it" or "Watch it", and every first with a crew aboard, has a go gate that waits for the player. If nobody is there when it opens, it stops the clock, and it runs its `else` when its time is up.
- **Two firsts at once** are allowed. The Manifest draws a mark where they overlap: "Both are firsts. You can be in one."
- **The Manifest never puts a first on its schedule by itself.** An entry that turns out to be one is held.
