# 2. The static fire

`base.static-fire` is the Procedure supplied for a firing on a test stand. BEN 5.4 says what it has to do. This is its text, whole. It becomes the file `packs/base/procedures/stand/static-fire.procedure`, unchanged to the letter.

## 2.1 The text

```
procedure "Static fire" id base.static-fire language 1
for vehicle base.stand-article
runs on board

# The plan. The Bench shows these eight lines as fields.
given duration: time = 30 s
given throttle: number = 1.00
given mixture_trim: number = 0.00
given igniter_delay: time = -0.20 s
given oxygen_load: mass = 1560 kg
given alcohol_load: mass = 1200 kg
given oxygen_pressure: pressure = 2.4 bar
given alcohol_pressure: pressure = 2.2 bar

# The one rule. Nothing else stops the engine early.
limit engine.chamber_pc < 1.2 * engine.design.chamber_pressure
    else abort "Chamber pressure too high"

# The ending, whenever the test is stopped by a rule or by hand.
on abort:
  do engine.shutdown
  set stand.oxygen_fill to off
  set stand.alcohol_fill to off
  set stand.oxygen_drain to shut
  set stand.alcohol_drain to shut
  wait 4 s
  set oxygen.feed_valve to shut
  set alcohol.feed_valve to shut
  set oxygen.gas_supply to off
  set alcohol.gas_supply to off
  set oxygen.vent to open
  set alcohol.vent to open
  set stand.deluge to off

step "Set the controls":
  set stand.oxygen_load to oxygen_load
  set oxygen.gas_setting to oxygen_pressure
  set stand.alcohol_load to alcohol_load
  set alcohol.gas_setting to alcohol_pressure
  set engine.throttle to throttle
  set engine.mixture_trim to mixture_trim
  set engine.igniter_delay to igniter_delay
  wait 1 s

step "Cool the pump and fill the tanks":
  note "All personnel stand clear."
  set oxygen.gas_supply to off
  set alcohol.gas_supply to off
  set oxygen.vent to open
  set alcohol.vent to open
  set stand.oxygen_drain to shut
  set stand.alcohol_drain to shut
  set alcohol.feed_valve to shut
  # Cold oxygen cools the pump through the open valve. That takes about 70 s.
  set oxygen.feed_valve to open
  set stand.oxygen_fill to on
  set stand.alcohol_fill to on
  wait 120 s
  wait until abs(oxygen.level - oxygen_load / oxygen.design.capacity) < 0.01
      and abs(alcohol.level - alcohol_load / alcohol.design.capacity) < 0.01,
      at most 3 h else continue

step "Go or no go":
  gate "Go for firing" calls runs-at or stops-after
      needs abs(oxygen.level - oxygen_load / oxygen.design.capacity) < 0.01
      and abs(alcohol.level - alcohol_load / alcohol.design.capacity) < 0.01
      and stand.nitrogen_pressure > 150 bar
      within 2 h else:
    note "Draining both tanks."
    set stand.oxygen_fill to off
    set stand.alcohol_fill to off
    set oxygen.feed_valve to shut
    set stand.oxygen_drain to open
    set stand.alcohol_drain to open
    wait until oxygen.level < 0.01 and alcohol.level < 0.01, at most 3 h else continue
    set stand.oxygen_drain to shut
    set stand.alcohol_drain to shut
    stop "No go"

step "Count down":
  note "Recorders on."
  set stand.oxygen_fill to off
  set stand.alcohol_fill to off
  wait 5 s
  set stand.deluge to on
  wait 2 s
  set oxygen.vent to shut
  set alcohol.vent to shut
  set oxygen.gas_supply to on
  set alcohol.gas_supply to on
  wait 1 s
  set alcohol.feed_valve to open
  wait 2 s

step "Run the engine":
  do engine.start
  wait duration
  do engine.shutdown

step "Shut everything off":
  # The last flow ends 3.2 s after the order to stop.
  wait 4 s
  set oxygen.feed_valve to shut
  set alcohol.feed_valve to shut
  set oxygen.gas_supply to off
  set alcohol.gas_supply to off
  set oxygen.vent to open
  set alcohol.vent to open
  set stand.deluge to off
```

## 2.2 The same firing in time

With the supplied article and plan. The run's own time counts from its first statement. The count, and everything after it, is shown from the start command.

| Run | From the start command | What happens | Line |
|---|---|---|---|
| 0 s | | The controls go to the values of the plan | 25 to 31 |
| 1 s | | "All personnel stand clear." The feed valve of the oxygen tank opens and both fills go on | 34 to 44 |
| 155 s | | Both tanks are within 0.01 of their load. **The gate opens.** The run waits here, up to 2 hours. The oxygen tank is at its load 2 s later, and both are kept there | 48 |
| at the go | −10 s | "Recorders on." The fills go off, and boil-off is topped up no longer | 60 to 62 |
| | −5 s | Water on the deflector | 64 |
| | −3 s | Vents shut, gas on. The pressure in both tanks rises | 66 to 69 |
| | −2 s | The feed valve of the alcohol tank opens | 71 |
| | **0** | **Start** | 74 |
| | 30 s | Stop | 76 |
| | 34 s | Feed valves shut, gas off, vents open, water off. The run ends | 79 to 85 |
| | 44 s | The test has ended (REC 1.2), and its panel appears | |

- **When the run begins.** The starting Commit creates the run and books the jobs (BEN 5.7). The run starts with its first statement when the last of them, `count`, is done (3.2). So filling is the end of the count. On the first day those jobs lie behind the player, and the run begins when the campaign opens. The first gate therefore opens in minute 3, which fits the guided minutes of CAM 2.5.
- **Nobody has to watch the tanks fill.** The clock may run faster meanwhile, and it stops at the gate (3.6).
- **Why the oxygen valve opens so early.** Cold oxygen that bleeds through the pump cools its metal, which takes about 66 s at the bleed of the first engine. A warm pump fails ten times as often at the start (PRP-M7). The 120 s of line 45 leave room for a larger pump and matter only when little is loaded, because filling takes longer.
- **The gate doesn't ask for the temperature of the pump.** An engine may have no sensor for it, and the text has to work with every engine a player can design. `pump_temp` stands on the Console of an engine that has one.

## 2.3 What it orders, and what that leaves on record

An order to a control that already stands where it should sends no command (technical design 05, section 4). So the lines that make sure a vent is open cost nothing when it is open.

| Path | Orders that change something | Of them at one moment, at most |
|---|---|---|
| Go, to the end | 22 | 7 |
| No go | 12 | 5 |
| Stopped by hand while the engine runs | 22 | 7 |

- **A plan that differs from the controls** adds one order for each setting that has to move: at most 5 more.
- **If every control stood elsewhere,** 10 orders would fall on one moment. 16 are allowed (technical design 05, section 7).
- **On record** a firing leaves one `command` row for each order (REC 3.4) and one `phase` row for each of the 6 steps, with one more for the end of the test. That is 29 rows where REC 3.7 counted 27.

## 2.4 What it reads

`engine.chamber_pc`, `oxygen.level`, `alcohol.level` and `stand.nitrogen_pressure`, and nothing else. Every engine has at least one sensor for the first, every tank for its level, and every stand for its bottles. From the design it reads `chamber_pressure` and both `capacity`. So the text needs no change for any engine and any pair of tanks that go on this stand.

The supplied text pays for its safety in propellant, as GDD 8.3 asks: its loads leave 747 kg of oxygen and 576 kg of alcohol, about half of what can be drawn. The Margin Sheet shows it before the Commit. A player who loads less owns that decision.

## 2.5 When it goes otherwise

| What happens | What the text does | What the player can do |
|---|---|---|
| The engine doesn't light | The engine shuts itself down after 1 s (PRP-M7). The text knows nothing of it and waits out `duration`. The chamber pressure warns (4.6) | Stop the test, or wait |
| The pumps burst, a wall burns through or the nozzle breaks | The same. The sensors are still there and read what is left (4.8) | Stop the test, or wait |
| The player stops the engine by its own control | The same: the step goes on to its end, and the steps panel says "The engine was stopped by hand. This step ends in 14 s." | The same |
| A tank runs dry before the stop | Nothing. The one rule watches for too much pressure, and it falls | A rule of their own (2.6) |
| The chamber pressure passes 1.2 times rated | Line 9 trips at the next grid time, and the ending runs from line 11 on | |
| Both sensors of the chamber pressure are gone, burst with the chamber or off by themselves | After 2 s without a valid reading the rule gives up, and the ending runs (technical design 05, section 6) | |
| The player answers no go | The tanks drain, which takes as long as filling, and the run ends with "No go" | |
| Nobody answers for 2 hours | The same | |
| The player stops the test | The ending runs. Liquid that is in the tanks stays there, vented, and leaves with `make_safe` | |

**The ending doesn't drain the tanks,** because after a fire a drain valve is one more thing to open. The no-go branch does, because nothing has happened yet.

## 2.6 What a change looks like

Three examples. Each is a few lines, and each passes the checker with the supplied article.

**Stop while there is still enough for the shutdown.** This is the rule that saves the pumps (BEN 5.6). Line 75, `wait duration`, becomes:

```
  wait until oxygen.level < 0.06 or alcohol.level < 0.06, at most duration else continue
```

About 0.029 of each tank can't be drawn, and a shutdown takes another 0.015. The rest is room for the error of the sensor.

It can't be a plain `limit` on the level, because that would trip while the tanks are still empty. As a rule for the whole run it reads:

```
limit oxygen.level > 0.06 or engine.chamber_pc < 2 bar
    else abort "Oxygen is low"
```

**Throttle down during the run.** Line 75 becomes three lines, and the field "Throttle" on the Bench then says "changes during the run":

```
  wait 10 s
  set engine.throttle to 0.85
  wait duration - 10 s
```

A wait of less than nothing ends at once. With `duration` at 5 s this engine would still run for 10 s, and the predicted trace shows that before the Commit.

**Watch one sensor alone:**

```
limit engine.chamber_pc[2] < 1.2 * engine.design.chamber_pressure
    else abort "Chamber pressure too high at sensor 2"
```
