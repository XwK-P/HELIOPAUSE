# 8. The first flight

The Seat's flight: one person, up through the air to about 190 km and back into the sea, in a quarter of an hour (GDD 12.3). Four supplied Procedures fly it, one after another. This document has their texts, the times that come of them, and each gate with the ways out that are still open there.

The vehicle is `base.first-hop` ([campaign, 2.10](../campaign/02-era-1-fire.md#210-reference-vehicles-and-reference-procedures)). Its numbers here are those of the simulation's [Mercury-Redstone 3 reconstruction](../../simulation/missions/suborbital-mercury-redstone-3.md), because that is the only vehicle of this kind that has been calculated. When the vehicle of the Seat is designed, the numbers in the texts change with it, and nothing else does. All times come from [check_first_flight.py](checks/check_first_flight.py), which flies the pitch table of the ascent with the simulation's own program.

## 8.1 One flight, four texts

| Text | Id | Runs | Ends with |
|---|---|---|---|
| Count | `base.first-hop-count` | From the cold panel until the tanks are full and the tower is armed | The ascent |
| Suborbital ascent | `base.first-hop-ascent` | From the go to the separation of the capsule | The entry |
| Entry and splashdown | `base.first-hop-entry` | From the separation, or from an abort, until the capsule is down | The end of the flight |
| Drain the tanks | `base.first-hop-drain` | Only after a no go, a stopped count or a shutdown on the pad | The end of the flight |

- **Why four.** Each has its own ending, because "get me out" means something else in each. The entry is needed after a good ascent and after every abort alike. And each can later be changed, certified and reused by itself (GDD 5.11).
- **The Commit names the first text,** and the others come with it, because the texts name each other with `start`. The plan on the Bench has the `given` lines of all of them, in groups under the title of each. So have the limits.
- **One flight has one go gate:** the first `gate` that it reaches, in whichever of its runs. Here it is "Go for launch" in the ascent. Whoever aborts the count has never had a go.
- **One flight has one result:** that of the first of its runs that didn't end at its last statement, by the table of 3.8. If all did, the flight reached its end. A unit that was lost makes it 5 all the same.
- **A `start` ends the run that has it,** so nothing may stand behind it in its block. The new run begins at the next grid time and takes over what the old one had claimed. What the player's hand holds stays in the hand.
- **The predicted trace** goes through all four, as far as the plan would.

## 8.2 The controls and readings that the texts need

The engine, the tanks and their sensors are those of [Articles and the Bench](../articles/README.md). The pad has everything that the first stand has, under the same names with `pad` for `stand`, and two things more. The parts below are new, and so are their names: the document of their families may choose others, and then the texts follow.

"Always" means that the channel is on every Console and can't be put away (`critical`, technical design 06, 7.1). The axes are explained in [9.6](09-the-cockpit.md#96-who-flies). A control on board without one belongs to `systems`. What stands on the pad has none.

| Channel | Kind | In a sentence | On its face | Always | Axis |
|---|---|---|---|---|---|
| `nav.altitude_msl` | `measure.height` | the height above the sea | Height | yes | |
| `nav.inertial_speed` | `measure.speed` | the inertial speed | Speed | yes | |
| `nav.q` | `measure.pressure` | the dynamic pressure | Dyn. pressure | yes | |
| `nav.load` | `measure.load` | the load | Load | yes | |
| `nav.climb_rate` | `measure.speed` | the climb rate | Climb rate | | |
| `nav.ground_speed` | `measure.speed` | the speed over the ground | Ground speed | | |
| `nav.angle_of_attack` | `measure.angle` | the angle to the airflow | Airflow angle | | |
| `nav.turn_rate` | `measure.turn` | the turn rate | Turn rate | | |
| `nav.off_the_zone` | `measure.height` | the distance from the zone to the computed splashdown | Off the zone | | |
| `guidance.gyros` | `command.switch`: off, on | the gyros | Gyros | | |
| `guidance.level` | yes or no | the gyros are level | Level | | |
| `guidance.zero` | `command.switch`: level, path | the zero of the angles | Zero | | |
| `guidance.stick_law` | `command.switch`: fine, coarse, direct | the stick | Stick | | |
| `guidance.pitch` | `command.setting` | the pitch | Pitch | yes | pitch |
| `guidance.yaw` | `command.setting` | the yaw | Yaw | yes | yaw |
| `guidance.roll` | `command.setting` | the roll | Roll | yes | roll |
| `guidance.pitch_stick` | `command.stick` | the stick in pitch | Pitch stick | | pitch |
| `guidance.yaw_stick` | `command.stick` | the stick in yaw | Yaw stick | | yaw |
| `guidance.roll_stick` | `command.stick` | the stick in roll | Roll stick | | roll |
| `jets.supply` | `command.switch`: shut, open | the supply of the jets | Supply | | |
| `jets.gas_pressure` | `measure.pressure` | the gas pressure of the jets | Gas pressure | | |
| `jets.level` | `measure.level` | the level of the jets | Level | yes | |
| `tower.arming` | `command.switch`: safe, armed | the tower | Tower | yes | sequence |
| `tower.fire` | `command.guarded` | Fire the tower | Fire | yes | sequence |
| `tower.jettison` | `command.guarded` | Let the tower go | Let go | yes | sequence |
| `capsule.power` | `command.switch`: off, on | the battery | Battery | | |
| `capsule.battery_level` | `measure.level` | the charge of the battery | Charge | yes | |
| `capsule.bus_voltage` | `measure.voltage` | the voltage | Voltage | | |
| `capsule.lights` | `command.switch`: off, on | the cabin lights | Lights | | |
| `capsule.radio` | `command.switch`: off, on | the radio | Radio | | |
| `capsule.oxygen` | `command.switch`: shut, open | the oxygen of the cabin | Oxygen | | |
| `capsule.oxygen_level` | `measure.level` | the oxygen left for the cabin | Oxygen left | | |
| `capsule.oxygen_pressure` | `measure.pressure` | the oxygen pressure in the cabin | Oxygen part | | |
| `capsule.co2_pressure` | `measure.pressure` | the carbon dioxide in the cabin | CO₂ part | | |
| `capsule.fan` | `command.switch`: off, on | the cabin fan | Fan | | |
| `capsule.cabin_pressure` | `measure.pressure` | the cabin pressure | Cabin | yes | |
| `capsule.cabin_temp` | `measure.temperature` | the cabin temperature | Cabin temp. | | |
| `capsule.separate` | `command.guarded` | Part the capsule from the booster | Separate | yes | sequence |
| `capsule.shield_temp` | `measure.temperature` | the temperature of the heat shield | Heat shield | | |
| `capsule.outside_pressure` | `measure.pressure` | the outside air pressure | Air pressure | | |
| `capsule.vent` | `command.switch`: shut, open | the air inlet of the cabin | Air inlet | | |
| `capsule.bag` | `command.switch`: in, out | the landing bag | Bag | | sequence |
| `capsule.down` | yes or no | the capsule is down | Down | | |
| `chutes.drogue` | `command.guarded` | Open the drogue | Drogue | yes | sequence |
| `chutes.drogue_open` | `measure.position` | the drogue | Drogue open | | |
| `chutes.main` | `command.guarded` | Open the main parachute | Main | yes | sequence |
| `chutes.main_open` | `measure.position` | the main parachute | Main open | | |
| `chutes.release` | `command.guarded` | Let the parachute go | Release | yes | sequence |
| `pad.clamps.release` | `command.guarded` | Release the clamps | Clamps | yes | – |
| `pad.wind` | `measure.speed` | the wind at the pad | Wind | | |

- **`nav` is no part.** Its readings are what the agency's navigation makes of all sensors together (simulation document 05, GNC-M14), and they stand in the bank of `guidance`. Attitude has the readings `nav.pitch`, `nav.yaw` and `nav.roll` with their rates. They share one face ([9.4](09-the-cockpit.md#94-faces-that-a-flight-adds)).
- **`guidance` sits in the capsule** and steers with whatever can: the vanes of the engine while it burns, the jets after that. So a hand on the stick needn't know which it is.
- **`guidance.zero`** says from where the three angles count. `level`: pitch from the horizon under the vehicle, yaw from the planned heading, roll from the heads-up position. `path`: from the path through the air, and all three are zero when the heat shield points exactly ahead.
- **`guidance.stick_law`** is one of three laws of GNC-M7: `fine` turns by up to 4° per second and holds the attitude when the stick is let go, `coarse` does the same with up to 20° per second, and `direct` fires the jets as long as the stick is out and holds nothing.
- **Two settings of the engine,** `mixture_trim` and `igniter_delay`, stay at their defaults. No text of this flight moves them.
- **There are no braking rockets.** GDD 12.3 lists none, and without them the capsule comes down 24 km farther out, nothing worse.

## 8.3 The count

```
procedure "Count" id base.first-hop-count language 1
for vehicle base.first-hop
runs on board

given oxygen_load: mass = 13900 kg
given alcohol_load: mass = 10500 kg
given oxygen_pressure: pressure = 2.4 bar
given alcohol_pressure: pressure = 2.2 bar

on abort:
  start base.first-hop-drain

step "Wake the capsule":
  # The panel is cold: until this order no other one acts.
  set capsule.power to on
  wait 2 s
  set capsule.lights to on
  set capsule.radio to on
  set capsule.oxygen to open
  set capsule.fan to on
  wait until capsule.oxygen_pressure > 20 kPa, at most 5 min
      else abort "The cabin has too little oxygen"
step "Level the gyros":
  set guidance.gyros to on
  wait until guidance.level, at most 10 min else abort "The gyros are not level"
step "Open the jets":
  set jets.supply to open
  wait until jets.gas_pressure > 0.9 * jets.design.gas_pressure, at most 1 min
      else abort "The jets have no pressure"
step "Fill the tanks":
  note "Clear the pad."
  set pad.oxygen_load to oxygen_load
  set pad.alcohol_load to alcohol_load
  set oxygen.gas_setting to oxygen_pressure
  set alcohol.gas_setting to alcohol_pressure
  set oxygen.vent to open
  set alcohol.vent to open
  # Cold oxygen cools the pump through the open valve.
  set oxygen.feed_valve to open
  set pad.oxygen_fill to on
  set pad.alcohol_fill to on
  wait 120 s
  wait until abs(oxygen.level - oxygen_load / oxygen.design.capacity) < 0.01
      and abs(alcohol.level - alcohol_load / alcohol.design.capacity) < 0.01,
      at most 3 h else abort "The tanks don't fill"
step "Arm the tower":
  set tower.arming to armed
  start base.first-hop-ascent
```

- **It begins with a cold panel.** No reading works and no order acts before the first line has switched the battery on (4.8). The hand can throw that switch too, and every other one here before the text comes to it. An order for what stands there already does nothing.
- **It has no `limit`,** because at its start there is nothing to read.
- **The person is aboard while the tanks fill,** and can leave them by the tower once it is armed.

## 8.4 The ascent

```
procedure "Suborbital ascent" id base.first-hop-ascent language 1
for vehicle base.first-hop
runs on board

given throttle: number = 1.00
given cutoff: speed = 2.25 km/s

limit engine.chamber_pc < 1.2 * engine.design.chamber_pressure
    else abort "Chamber pressure too high"
limit nav.q < 45 kPa else abort "Too fast for this air"
limit nav.angle_of_attack < 10 deg or nav.q < 5 kPa else abort "Flying sideways in thick air"
limit nav.turn_rate < 10 deg/s else abort "Turning too fast"

# While the tower is there, it takes the capsule away. After that the capsule leaves alone.
on abort:
  do engine.shutdown
  if tower.arming is armed:
    note "The tower takes the capsule."
    do capsule.separate
    do tower.fire
    wait 3 s
    do tower.jettison
  else:
    note "The capsule leaves alone."
    do capsule.separate
  start base.first-hop-entry

step "Go or no go":
  set engine.throttle to throttle
  set guidance.zero to level
  set guidance.stick_law to fine
  set guidance.pitch to 90 deg
  set guidance.yaw to 0 deg
  set guidance.roll to 0 deg
  gate "Go for launch" calls highest-point or comes-down-at
      needs abs(oxygen.level - pad.oxygen_load / oxygen.design.capacity) < 0.01
      and abs(alcohol.level - pad.alcohol_load / alcohol.design.capacity) < 0.01
      and pad.nitrogen_pressure > 150 bar and guidance.level and jets.level > 0.95
      and capsule.cabin_pressure > 95 kPa and capsule.battery_level > 0.8
      and tower.arming is armed and pad.wind < 12 m/s within 2 h else:
    note "Draining both tanks."
    start base.first-hop-drain
step "Ignition":
  note "Recorders on."
  set pad.oxygen_fill to off
  set pad.alcohol_fill to off
  wait 5 s
  set pad.deluge to on
  wait 2 s
  set oxygen.vent to shut
  set alcohol.vent to shut
  set oxygen.gas_supply to on
  set alcohol.gas_supply to on
  wait 1 s
  set alcohol.feed_valve to open
  wait 2 s
  do engine.start
  gate auto "Liftoff" needs engine.chamber_pc > 0.9 * throttle * engine.design.chamber_pressure
      and engine.chamber_pc < 1.1 * throttle * engine.design.chamber_pressure within 4 s else:
    note "Shutting down on the pad."
    do engine.shutdown
    wait 4 s
    start base.first-hop-drain
  do pad.clamps.release
step "Climb":
  together:
    hold guidance.pitch at table(nav.ground_speed, 30 m/s: 90 deg, 140 m/s: 84.5 deg,
        280 m/s: 76 deg, 460 m/s: 66 deg, 780 m/s: 57 deg, 1290 m/s: 51 deg, 1700 m/s: 48.5 deg)
        until nav.inertial_speed > cutoff
        or engine.chamber_pc < 0.5 * throttle * engine.design.chamber_pressure,
        at most 160 s else abort "The engine runs too long"
    do engine.shutdown
    if nav.inertial_speed < cutoff - 50 m/s: abort "The engine stopped early"
  and:
    # Two conditions, because the air is thin for the first seconds too: the speed is.
    wait until nav.altitude_msl > 20 km and nav.q < 2 kPa, at most 160 s else continue
    gate "Let the tower go"
        needs engine.chamber_pc > 0.9 * throttle * engine.design.chamber_pressure
        and nav.turn_rate < 3 deg/s within 8 s else:
      abort "No go for the tower"
    do tower.jettison
step "Leave the booster":
  # The engine still pushes for some seconds after the order to stop.
  wait until engine.chamber_pc < 0.02 * engine.design.chamber_pressure, at most 10 s else continue
  wait 5 s
  do capsule.separate
  start base.first-hop-entry
```

- **The table of the climb** is the path of the reconstruction, against speed and not against time. So an engine that pushes a little less still turns at the right place. With it the flight peaks at 188.8 km, and the reconstruction has 187.5 km.
- **The cutoff** is at a measured speed and not after a time, which brings the splashdown from 28 km to 6.5 km of spread (reconstruction, section 4).
- **The tower goes before the engine stops,** as in GDD 5.15. From there on the air is too thin to press the capsule back onto a booster that breaks up, so it can leave alone.
- **An `if` in the ending always has its `else`,** and a tower that is gone can't be read, so the capsule then leaves alone. With every reading of `nav` gone it still gets away.

## 8.5 The entry

```
procedure "Entry and splashdown" id base.first-hop-entry language 1
for vehicle base.first-hop
runs on board

given drogue_height: length = 6.4 km
given main_height: length = 3 km

# If the text can't go on, the parachutes open by the pressure of the outside air alone.
on abort:
  note "Parachutes by air pressure."
  wait until capsule.outside_pressure > 45 kPa, at most 15 min else continue
  do chutes.drogue
  wait until capsule.outside_pressure > 70 kPa, at most 5 min else continue
  do chutes.main
  wait 10 s
  set capsule.bag to out
  set capsule.vent to open

step "Turn around":
  wait 3 s
  set guidance.stick_law to coarse
  # From here the angles count from the path, and zero is with the heat shield ahead.
  set guidance.zero to path
  set guidance.pitch to 0 deg
  set guidance.yaw to 0 deg
  set guidance.roll to 0 deg
step "Above the air":
  wait until nav.load > 0.05 g0, at most 15 min else continue
step "Through the air":
  wait until nav.climb_rate < 0 m/s and nav.altitude_msl < drogue_height,
      at most 15 min else continue
step "Parachutes":
  if nav.altitude_msl > main_height + 1 km:
    gate "Open the drogue" needs nav.q < 8 kPa and nav.turn_rate < 20 deg/s within 8 s else:
      note "The drogue waits, down to 4 km."
      wait until nav.q < 8 kPa or nav.altitude_msl < 4 km, at most 2 min else continue
    do chutes.drogue
    wait until nav.altitude_msl < main_height, at most 5 min else continue
  else: note "Too low for the drogue."
  do chutes.main
  set jets.supply to shut
  wait 10 s
  set capsule.bag to out
  set capsule.vent to open
step "Splashdown":
  wait until capsule.down, at most 30 min else continue
  do chutes.release
  note "Splashdown."
```

- **The heights are the reconstruction's:** 21,000 and 10,000 feet, rounded.
- **After an abort near the ground** the capsule never gets high enough for the drogue. Then the main parachute opens as soon as it no longer climbs.
- **Its ending needs no navigation.** The pressure of the outside air alone opens both parachutes, at what stands for 6.3 and 3.0 km. So a fault of the gyros can't kill anyone who has got this far.

## 8.6 After a no go

```
procedure "Drain the tanks" id base.first-hop-drain language 1
for vehicle base.first-hop
runs on board

on abort:
  note "Every control stays where it is."

step "Drain":
  set tower.arming to safe
  set pad.oxygen_fill to off
  set pad.alcohol_fill to off
  set oxygen.gas_supply to off
  set alcohol.gas_supply to off
  set oxygen.vent to open
  set alcohol.vent to open
  set oxygen.feed_valve to shut
  set alcohol.feed_valve to shut
  set pad.deluge to off
  set pad.oxygen_drain to open
  set pad.alcohol_drain to open
  wait until oxygen.level < 0.01 and alcohol.level < 0.01, at most 3 h else continue
  set pad.oxygen_drain to shut
  set pad.alcohol_drain to shut
  note "The tanks are empty. The crew can climb out."
```

The tower is disarmed first, because from here on somebody will climb out beneath it.

## 8.7 The flight in time

By the script, with the vehicle of the reconstruction, no wind, and a go for the tower as soon as its gate opens. Times count from the liftoff. The orders before it take 10 s from the go to the start of the engine, and the engine about 3 s more.

| Event | Time | Height | Dynamic pressure | Load |
|---|---|---|---|---|
| Liftoff | 0:00 | 0 km | 0 | 1.0 g |
| Highest dynamic pressure | 1:14 | 11.0 km | 29.5 kPa | 1.9 g |
| Gate "Let the tower go" opens | 2:04 | 45 km | 2.0 kPa | 4.4 g |
| Cutoff | 2:17 | 61.5 km | 0.5 kPa | 5.7 g just before |
| Separation | 2:26 | 75 km | 81 Pa | 0 |
| The gauge says "no air" | 2:29 | 79 km | 40 Pa | 0 |
| 100 km, upward | 2:45 | 100 km | 1 Pa | 0 |
| Highest point | 5:07 | 188.8 km | none | 0 |
| 100 km, downward | 7:28 | 100 km | 1 Pa | 0 |
| The air can be felt | 7:50 | 71 km | 150 Pa | 0.05 g |
| Highest load | 8:21 | 25 km | 32 kPa | 11.1 g |
| Gate "Open the drogue" opens | 9:33 | 6.4 km | 4.7 kPa | 1.1 g |
| Main parachute | 10:10 | 3.0 km | 3.0 kPa | 1.0 g |
| Splashdown, 511 km from the pad | 14:53 | 0 | | |

- **The load is 65% of what a person stands** for that long (CRW-M12).
- **From the separation to the first air there are more than five minutes** in which the text waits. They are the reason for the flight: the player looks out, flies by hand, or lets the clock run faster, and nothing hurries them.
- **The ground doesn't see the end.** At 480 km from the pad a capsule under about 18 km is below the horizon. So the parachutes are seen by the recovery ship, which has a radio of its own, or by nobody but the person aboard.

## 8.8 The gates and the ways out

GDD 12.3 asks for three or four gates with aborts that expire. There are four:

| Gate | Opens | What it asks | Time to answer |
|---|---|---|---|
| Go for launch | When the count is done | Is everything ready? It is the go gate, with the Call | 2 h |
| Liftoff, by itself | With the start command | Does the engine push as asked? | 4 s, by itself |
| Let the tower go | At about 2:04 | Is the engine well and the vehicle steady, so that the tower isn't needed any more? | 8 s |
| Open the drogue | At about 9:33 | Is it slow and steady enough? | 8 s |

**A way out** is what a no go or an abort would do now. Three may be known at a time, and the panel shows them in one row each, the first two under every gate and the second one always (9.7):

| Row | What it says | Until when |
|---|---|---|
| "No go: …" | The first `note` in the `else` block of the open gate. If that block begins with an `abort`, it is the way out of the ending | The end of the gate's `within` |
| "Abort: …" | The first `note` that the ending would come to if it ran now, with every `if` decided by what is read now | The moment at which the predicted trace makes it another one, or at which the run ends |
| "After that: …" | The same for what the ending would say then | – |

For this flight:

| When | No go | Abort | Until | After that |
|---|---|---|---|---|
| In the count | – | Draining both tanks | the tower is armed | The tower takes the capsule |
| Go for launch | Draining both tanks. 2 h | The tower takes the capsule | the tower is let go | The capsule leaves alone |
| Liftoff | Shutting down on the pad. 4 s | The tower takes the capsule | the same | the same |
| The climb | – | The tower takes the capsule | the same | the same |
| Let the tower go | The tower takes the capsule. 8 s | The tower takes the capsule. 8 s | a go, or 8 s if every row reads go | The capsule leaves alone |
| Up to the separation | – | The capsule leaves alone | the separation | Parachutes by air pressure |
| Above the air, and through it | – | Parachutes by air pressure | the main parachute is open | – |
| Open the drogue | The drogue waits, down to 4 km. 8 s | Parachutes by air pressure | the same | – |

- **Nobody writes a way out down.** It is read off the text, so it is right for every text a player writes as well. A text whose ending has no `note` shows the first order of it as a sentence: "Abort: Stop the engine."
- **If the ending begins with `start`,** the way out is the first `note` of the text that it starts.
- **When a way out ends, the row says how long it is there:** "The tower takes the capsule. Until 2:04". In the last 30 s it counts down. This is the moment of GDD 5.15.
- **When nobody answers,** the gates for the tower and the drogue do what 3.6 says of a plain gate: with every row at go they go by themselves at the end of their time, and otherwise they run their `else`. So a flight that is well goes on without a hand on it, and one that isn't brings the capsule back. The go gate never goes by itself.
- **A tower that wasn't let go** can be let go later by hand. No text flies with it into the entry: the ending lets it go too.
- **An abort on the pad:** the tower lifts the capsule to about 300 m, straight up. The main parachute opens as soon as it stops climbing. Before the engine runs a no go is the calm way out, and the row of the way out says what the handle would do instead.
- **An abort at any moment** leads to the entry. What the capsule does then depends on height alone: over 6.4 km it waits for the drogue, over 4 km it opens it, and under that it opens the main parachute at once.

## 8.9 How it reads

The ascent as the Seat shows it, printed by the script from the tables of 1.2 and of document 7:

```text
Suborbital ascent
  1  Throttle: 1.00
  2  Cutoff: 2.25 km/s
  3  At all times: if it is no longer true that the chamber pressure of the engine is under 1.2 times the engine's rated chamber pressure, stop the flight with "Chamber pressure too high".
  4  At all times: if it is no longer true that the dynamic pressure is under 45 kPa, stop the flight with "Too fast for this air".
  5  At all times: if it is no longer true that the angle to the airflow is under 10° or the dynamic pressure is under 5 kPa, stop the flight with "Flying sideways in thick air".
  6  At all times: if it is no longer true that the turn rate is under 10° per second, stop the flight with "Turning too fast".
  7  When the flight is stopped:
  8    Stop the engine.
  9    If the tower is armed:
 10      Say: "The tower takes the capsule."
 11      Part the capsule from the booster.
 12      Fire the tower.
 13      Wait 3 s.
 14      Let the tower go.
       Otherwise:
 15      Say: "The capsule leaves alone."
 16      Part the capsule from the booster.
 17    Go on with "Entry and splashdown".
 18  Go or no go
 19    Set the throttle of the engine to throttle.
 20    Set the zero of the angles to level.
 21    Set the stick to fine.
 22    Set the pitch to 90°.
 23    Set the yaw to 0°.
 24    Set the roll to 0°.
 25    Ask for a go: "Go for launch". The Call is highest point or comes down at. It needs: the level of the oxygen tank is within 0.01 of the load of oxygen over the oxygen tank's capacity; the level of the alcohol tank is within 0.01 of the load of alcohol over the alcohol tank's capacity; the nitrogen pressure is over 150 bar; the gyros are level; the level of the jets is over 0.95; the cabin pressure is over 95 kPa; the charge of the battery is over 0.8; the tower is armed; the wind at the pad is under 12 m/s. On a no go, or after 2 h:
 26      Say: "Draining both tanks."
 27      Go on with "Drain the tanks".
 28  Ignition
 29    Say: "Recorders on."
 30    Switch off the filling of oxygen.
 31    Switch off the filling of alcohol.
 32    Wait 5 s.
 33    Switch on the water.
 34    Wait 2 s.
 35    Shut the vent of the oxygen tank.
 36    Shut the vent of the alcohol tank.
 37    Switch on the gas supply of the oxygen tank.
 38    Switch on the gas supply of the alcohol tank.
 39    Wait 1 s.
 40    Open the feed valve of the alcohol tank.
 41    Wait 2 s.
 42    Start the engine.
 43    Go by itself as soon as it may: "Liftoff". It needs: the chamber pressure of the engine is over 0.9 times throttle times the engine's rated chamber pressure; the chamber pressure of the engine is under 1.1 times throttle times the engine's rated chamber pressure. On a no go, or after 4 s:
 44      Say: "Shutting down on the pad."
 45      Stop the engine.
 46      Wait 4 s.
 47      Go on with "Drain the tanks".
 48    Release the clamps.
 49  Climb
 50    At the same time:
 51      Keep the pitch at the value of the table for the speed over the ground until the inertial speed is over cutoff or the chamber pressure of the engine is under 0.5 times throttle times the engine's rated chamber pressure. After 160 s, stop the flight with "The engine runs too long".
           the speed over the ground: 30 m/s → 90°, 140 m/s → 84.5°, 280 m/s → 76°, 460 m/s → 66°, 780 m/s → 57°, 1290 m/s → 51°, 1700 m/s → 48.5°
 52      Stop the engine.
 53      If the inertial speed is under cutoff less 50 m/s:
 54        Stop the flight with "The engine stopped early".
       And at the same time:
 55      Wait until the height above the sea is over 20 km and the dynamic pressure is under 2 kPa. After 160 s, go on anyway.
 56      Ask for a go: "Let the tower go". It needs: the chamber pressure of the engine is over 0.9 times throttle times the engine's rated chamber pressure; the turn rate is under 3° per second. On a no go, or after 8 s:
 57        Stop the flight with "No go for the tower".
 58      Let the tower go.
 59  Leave the booster
 60    Wait until the chamber pressure of the engine is under 0.02 times the engine's rated chamber pressure. After 10 s, go on anyway.
 61    Wait 5 s.
 62    Part the capsule from the booster.
 63    Go on with "Entry and splashdown".
```

## 8.10 The plan as fields

| Text | Field | Default | Range |
|---|---|---|---|
| Count | Oxygen loaded, Alcohol loaded | 13,900 kg, 10,500 kg | Of the control that it sets |
| Count | Oxygen pressure, Alcohol pressure | 2.4 bar, 2.2 bar | Of the control that it sets |
| Suborbital ascent | Throttle | 1.00 | Of the control that it sets |
| Suborbital ascent | Cutoff speed | 2.25 km/s | None of its own. The Margin Sheet says what it costs |
| Entry and splashdown | Drogue at, Main at | 6.4 km, 3 km | None of their own |

- **The Bench predicts the whole chain** and shows with it the highest point, the place of the splashdown, the highest dynamic pressure and the highest load. With a cutoff of 2.28 km/s the flight peaks at 194 km and comes down 16 km farther out.
- **The pitch table isn't in the plan.** Whoever wants another path changes it in the text. The planner that offers one comes with later stages (GDD 5.10).
- **What a player who never opens the text can do** with these eight values, the limits, the gates and the six axes is enough to fly this flight in many ways, and to finish the era (GDD 8.2).

## 8.11 What goes on record

[3.8](03-commit-gates.md#38-what-goes-on-record) and [4.10](04-running-a-test.md#410-what-goes-on-record) hold for each run. What a flight adds:

- **The result of the flight** is that of the first of its runs that didn't come to its last statement, and 1 if all did (8.1). A `start` as the last statement of the body is a last statement. A `start` in the `else` of a gate ends the run there, with the result 2.
- **So the usual flights have these results:** all four gates passed: 1. A no go on the pad, or an engine that doesn't come up: 2. A no go for the tower, by the player or because a row still reads no go when the time is up: 2, though the capsule comes down well. The abort handle: 3. A rule: 4. The capsule lost: 5.
- **A no go for the drogue** isn't an end, because its `else` goes on with the text.
- **An axis handed over** is an order of the hand for each of its controls (event 32, `by-hand`), or gives them back. What the Copilot moves is `by-procedure`, with the id of the Copilot's text.
- **A dropped order** is an event 32 as in 4.10.
- **The Call** is the one of the go gate. It is `highest-point` or `comes-down-at`, and is scored when the reading is known: at the highest point, or at the splashdown.
