# 1. The first fifteen minutes

What a newcomer reads, does and sees from the first picture to the first failure they understand. Fifteen minutes is the target of Gate 1 for the first explained failure and five that for the first firing ([production plan, section 6](../../production/production-plan.md#gate-1-the-stand)).

## 1.1 The shape of it

| | Until the engine has burned once | From then on |
|---|---|---|
| **Who leads** | The steps. They name each act that lights the engine, and why | The player. One line on the screen asks a question, and nothing says how to answer it |
| **What the player learns** | Where to look and what to touch. That the game says beforehand what will happen | That they can change what will happen, and that a failure has a cause they can find |
| **What can go wrong** | Nothing that the steps ask for can break anything | Anything. It costs an engine and some days, and never the campaign (BEN 5.6) |

The first firing is safe because the supplied engine and plan are. The failure isn't a scene: no step causes it, no unit is prepared for it, and an engine that is run inside its limits comes back whole. It happens because the player went to find the edge.

## 1.2 Minute by minute

One player who does what the steps say and nothing else until the invitation comes. From there on they act unasked: they set 70 s and fire again. Each act takes them 20 s with the reading of its sentence, the Bench three minutes, and a "Why?" ten seconds. Run Ahead passes five days in ten. These four are our guesses. All other times come from the Procedure of the firing and from BEN 5.6.

<!-- times: written by checks/check_steps.py -->

| At | What happens | The step that then stands there |
|---|---|---|
| 0:00 | The campaign opens at the observation point. The tanks begin to fill | `step-in` |
| 0:20 | Steps in to the Console | `line` |
| 0:40 | Selects the chamber pressure, and reads its sentence and the Line | `call` |
| 1:00 | Selects the Call, and leaves it | `fill` |
| 1:20 | Picks a gauge | `fill` |
| 2:35 | The gate opens | `arm` |
| 2:55 | Lifts the guard | `commit` |
| 3:15 | Throws the switch | `look` |
| 3:25 | **The engine lights** | `look` |
| 3:35 | Stands at the observation point again | `closer`, from 8 s after the light |
| 4:09 | The test has ended, the engine is whole | `result` |
| 4:29 | Stands before the result at the Console | `invitation` |
| 4:49 | Keeps it | `invitation` |
| 5:09 | Is at the Bench | `invitation` |
| 8:09 | Has set the plan to 70 s | `invitation` |
| 8:29 | Is at the Console again, by "To the stand" | `invitation` |
| 9:09 | Has started the count, with guard and switch, while the crew still works on the first firing | `run-ahead` |
| 9:39 | Has used Run Ahead. Five days are over, the gate is open, and the clock stands | `clock` |
| 9:59 | Starts the clock |  |
| 10:39 | Has lifted the guard and thrown the switch |  |
| 10:49 | The engine lights |  |
| 11:48 | **The engine is lost.** This is the alert |  |
| 12:13 | The test has ended. The panel says what is lost |  |
| 12:33 | Keeps the loss | `why` |
| 12:53 | Opens the page |  |
| 13:23 | **The trace is whole** |  |

The engine lights at 3:25, and the target is 5:00. The trace is whole at 13:23, and the target is 15:00. With the throttle at 0.70 in place of the 70 s it is whole at 12:33. The first target holds as long as an act takes 48 s or less, the second up to 26 s, or with 4:36 at the Bench.

<!-- end -->

**The second target is the tighter one.** Between the Bench and the second go, two acts serve the clock and not the player's question: Run Ahead, and starting the clock again. There would be four if the count had to wait until the crew is done with the first firing. It doesn't (BEN 5.7). What else could go is in 4.6.

**What they see and hear on the way:**

- **0:00, the observation point.** Night, 1,000 m from the stand, through the long lens. The engine hangs in its frame under the lamps, and frost grows on the oxygen tank while it fills. The scale bar says how large all this is. The step stands at the bottom of the frame, its bracket around the stand. "All personnel stand clear." has just been said on the loop.
- **0:20, the Console.** The gauges of engine and tanks are there, all alive. Two bars climb toward their marks. The strips show the whole firing as a dashed Line with its band, though nothing has burned yet. This is the picture that says what the game is: the future stands there before it happens.
- **1:20, the wait.** The tanks need their two and a half minutes. The gate's panel counts down to its opening. Whoever has read enough can use Run Ahead, which stops at the gate.
- **2:35, the gate.** TEST CONDUCTOR reads the rows: "Oxygen level is go. Alcohol level is go. Nitrogen bottles are go. Waiting for your go." Then it is quiet until the player acts. The gate waits two hours.
- **3:15, the count.** "We are go." Water falls over the deflector. There are ten seconds to step outside, and the step says so.
- **3:25, the light.** The flame lights the stand, the cloud and the ground, in silence. Three seconds later the sound arrives. A player who steps in to the flame stands beside it, and there light and sound come together.
- **4:29, the result.** "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar." The trace lies on its Line. Many players will have left the Call at the plan. It was still theirs.
- **From here on nobody is led.** The invitation stands at the bottom of the frame (2.8), and the panel says what keeping does.
- **5:09, the Bench.** It has opened with the end of the first test (GDD 3.3). The engine, its plan in eight values, and the Margin Sheet with the limit it is closest to: "The closest limit is chugging. Under 83% of its rated pressure this engine shakes." With the first value that is moved, Lines and sheet move along.
- **8:29, the way back.** "To the stand" takes the new plan along (BEN 2.1), and the panel of the old result is gone (4.3). The count can start although the crew is still busy with the first firing, and its panel says so: "First the crew finishes firing 7". Then five days lie before the next go. The steps show Run Ahead once. That the clock has to be started after it they say each time.
- **12:28, the failure.** The oxygen level has gone to nothing, and its warning lights. The flame goes out, just where the Line said the pressure would fall. What it didn't say is what comes with it: the pumps race and burst. "Engine number 7, pumps. 59.1 s after the start." Until the player has kept this, that is all the game says about it (REC 4.1).
- **13:33, the trace.** What went wrong stands at the top. Each "Why?" adds one line below, until it says: "The plan said: run for 70 s. The default is 30 s."

## 1.3 When it goes otherwise

The rule of 2.2 covers each of these. None needs a program of its own.

| The player | What the steps do | What the game does |
|---|---|---|
| Does nothing on the first picture | `step-in` stays until the gate's time runs out. Then the line is empty until the player is at the Console, and goes on as in the next row | The tanks fill, and the gate opens and waits two hours. Then the run drains the tanks. That is a no go on record |
| Answers no go | `close`, then `start-again`, and after the start `run-ahead` | The run drains the tanks, the panel of the result comes, and the crew works |
| Stops the test in the count | The same | The same, and the panel says what happened |
| Has an engine that doesn't light | `close`, and once the result is kept `why`, for what kept it from lighting. Then `start-again` and `run-ahead` | The same |
| Goes straight for the guard | `line` stands there until the go. With the go it ends, and so do `call`, `arm` and `commit`, unseen | The gate opens at 2:35 and not before. With Run Ahead it is there in seconds, and `clock` says that the clock has to be started |
| Sets the clock faster and leaves Run Ahead alone | The step stays. If the gate's opening stops the clock, `clock` | At more than 10x the clock stops when the gate opens. Below that it goes back to 1x (PAC 3.6) |
| Pauses to read | The step stays | Nothing goes on, and everything can be looked at |
| Plays with a valve while the tanks fill | If the gate doesn't read go a minute after its time, `give-back` | The valve does what the hand says |
| Crushes a tank that way before any engine has lit | `stop`, because the run would go on. Then `why`, once the loss is kept. No step leads to a new tank. When one stands there, `start-again`, and after a firing that goes well the invitation | The starting Commit says which part has no unit (PAC 3.2). The Bench has opened by then, and a new pair of tanks takes six days (BEN 5.7) |
| Stays at the Console for the firing | `look` ends with the shutdown. `result` never comes, because the panel is in front of them | The strips show the firing, and the sound arrives as it does at the Console |
| Stops the first firing early | The invitation, as after a whole one | The firing counts: the engine was lit |
| Hides the steps | Nothing is shown. The rows go on ending (2.2) | The same as ever |
| Looks for the Bench before the first test has ended | The steps wait at the Console | The name of the place says what opens it (GDD 3.3) |
| Breaks the engine in the first firing | `why`, once the loss is kept. The invitation never comes, because its question has been answered | A loss like any other |
| Takes 70% throttle and gets a shaking engine | `why`, for the cause of the shaking, until the page is opened or the next count starts. The invitation stays, because nothing broke | The panel offers "Why?" (REC 1.2) |
| Changes something harmless, such as 40 s | The invitation stays | A good firing. The sheet shows what is left |
| Doesn't want to break anything | The invitation stays until an engine is lost and the loss kept, or the steps are hidden | Nothing presses. All of the Stand is open without it |
| Has started the next count when the inspection of the last firing finds something | `clock`, because the finding stops a clock that runs fast | An alert, and the finding stands on the panel of the go until it's answered (PAC 3.4). Until the crew begins with the new count, stopping it costs nothing |
| Takes the loss back ("Go back") | The invitation is there again when no test runs | The Record loses this firing (REC 1.2) |
| Goes back to the Console by the name of the place and not by "To the stand" | None. That a changed plan was left on the Bench is no matter for a step (3.1) | The panel of the starting Commit says "All eight values at their default" |
| Leaves the game and comes back | The rows that have ended stay ended. The next open one shows | The campaign is where it was saved |

**An expert** has a burning engine after five acts and ten seconds: in, Run Ahead, start the clock, guard, switch. Then everything is open to them. One act hides the steps for good. They never wait for a sentence, and there is nothing they have to close.

**Our script has tried** the rule on twenty-two such sequences, which stand in [checks/sequences.toml](checks/sequences.toml). They cover each row above but five: the look for the Bench, the harmless change, the player who breaks nothing, the way back by the name of the place, and the return to a saved game.

## 1.4 The fifteen ways to break it

These are the ways of BEN 5.6. What a player sees is the outside of it. The annunciators are those of PAC 6.3 ("C" is a caution, "W" a warning), and the last column has the lines of the trace that name the cause, as REC 4.11 prints them. In the first fifteen minutes a newcomer can get to the first nine. The others need many firings or a new engine.

| Way | What the player sees | What lights | The trace names the cause with |
|---|---|---|---|
| Throttle 0.70 | The flame burns to the end, but the roar becomes a rough buzz. The trace of chamber pressure broadens into a ribbon. **The engine lives** | Chamber C | The plan said: throttle 0.70. The default is 1.00. |
| 70 s with the supplied load | A good firing for 59 s. Then the flame is gone, and a fifth of a second later the pumps burst | Oxygen level W, alcohol level W or both, then chamber W, pump speed W | The plan said: run for 70 s. The default is 30 s. |
| 800 kg of alcohol, 45 s | The same after 39 s | Alcohol level W, chamber W, pump speed W | The plan said: run for 45 s. The default is 30 s. The plan said: alcohol loaded 800 kg. The default is 1,200 kg. |
| Igniter 0.12 s late | One flash at the start, and the engine and both tanks are gone | Chamber W | The plan said: igniter 0.12 s. The default is −0.20 s. |
| Oxygen tank at 1.05 bar | A weak flame from the start, which gets weaker. In about every second engine the roar becomes rough in the end. **The engine lives** | Oxygen inlet C | The plan said: oxygen tank pressure 1.05 bar. The default is 2.4 bar. |
| Alcohol gas supply off at ignition | A good firing for some ten seconds. Then the alcohol tank folds in | Alcohol gas C, alcohol inlet C, alcohol gas W | By hand, the alcohol tank's gas supply was turned off. |
| Oxygen feed valve shut after 10 s | A second after the valve has shut, the flame is gone and the pumps burst | That liquid's inlet C, chamber W, pump speed W | By hand, the oxygen tank's feed valve was shut. |
| Oxygen vent open after 10 s | Vapor from the oxygen vent, and a flame that gets weaker. **The engine lives** | Oxygen inlet C, oxygen gas C | By hand, the oxygen tank's vent was opened. |
| Alcohol drained with vent shut and gas off | No flame at all. The alcohol tank folds in after about three seconds | Alcohol gas W | By hand, the alcohol tank's vent was shut. By hand, the alcohol tank's drain was opened. |
| One engine fired until its bearing fails | Firing after firing the vibration is a little higher. In one of them the pumps fail | Vibration C, before the pumps fail | Earlier use: 12 firings, 360 s in all. The pumps of this unit held less than most. |
| Holes of 2.5 mm | A scream, and half a second later the wall is open. Four engines in ten get through 30 s | Vibration W | The design has injector holes of 2.5 mm. Block 1 has injector holes of 5.0 mm. |
| A wall of steel | A good flame at first, then a bright streak down one side. Some ten seconds after the first sign the wall burns through | Throat wall W, chamber W | The design has a wall of steel. Block 1 has a wall of nickel. |
| A wall of 1.2 mm | The wall gives way while the engine starts | Chamber W | The design has a throat wall of 1.2 mm. Block 1 has a throat wall of 2.5 mm. |
| A bell with area ratio 12 | The nozzle shakes itself to pieces within half a second | Vibration C, if the nozzle holds until the start has ended. Then chamber W | The design has a nozzle with area ratio 12. Block 1 has a nozzle with area ratio 4. |
| An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar | The alcohol tank bursts around the start, before there is a steady flame | Alcohol gas W | The design has a barrel skin of 0.4 mm. Block 2 has a barrel skin of 1.6 mm. The design has a relief valve that opens at 8 bar. Block 2 has a relief valve that opens at 2.7 bar. The plan said: alcohol tank pressure 7.5 bar. The default is 2.2 bar. |

- **The likely first ones** are 70 s and the throttle. Duration and throttle are the two values whose names everybody understands, and the Bench names chugging as the closest limit by itself.
- **In eleven of the fifteen a line of the Margin Sheet says so beforehand** (BEN 5.6). By hand nothing warns. That is no spoiler. The sheet says that the oxygen is short by 269 kg. That a pump bursts for it is what the player finds out.
- **Three of the ways leave the engine whole.** They have a trace all the same, and count as an explained failure in the measures (3.5). The invitation stays, because its question is about what breaks one.
- **What a player sees of a wreck** is the work of `stand/picture`. The words here follow from BEN 5.6, the art direction (sections 4 and 8) and the audio direction (its table of engines). They ask for no effect of their own.
