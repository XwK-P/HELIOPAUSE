# 8. The first flight

The Seat's flight: one person, up through the air to about 190 km and back into the sea, in a quarter of an hour (GDD 12.3). Four supplied Procedures fly it, one after another. This document has their texts, the times that come of them, and each gate with the ways out that are still open there.

The vehicle is `base.first-hop` ([Articles and the Bench, 7.9](../articles/07-vehicles.md#79-the-suborbital-booster-and-capsule-basefirst-hop)). All times come from [check_first_flight.py](checks/check_first_flight.py), which takes that vehicle from the Bench's own script and flies the pitch table of the ascent with the simulation's program.

## 8.1 One flight, four texts

| Text | Id | Runs | Ends with |
|---|---|---|---|
| Count | `base.first-hop-count` | From the cold panel to the go | The ascent |
| Suborbital ascent | `base.first-hop-ascent` | From the last seconds on the pad to the separation of the capsule | The entry |
| Entry and splashdown | `base.first-hop-entry` | From the separation, or from an abort, until the capsule is down | The end of the flight |
| Drain the tanks | `base.first-hop-drain` | Only after a no go, a stopped count or a shutdown on the pad | The end of the flight |

- **Why four.** Each has its own ending, because "get me out" means something else in each. The entry is needed after a good ascent and after every abort alike. And each can later be changed, certified and reused by itself (GDD 5.11).
- **The Commit names the first text,** and the others come with it, because the texts name each other with `start`. The plan on the Bench has the `given` lines of all of them, in groups under the title of each. So have the limits.
- **The go gate is the last thing in the count.** It is the first `gate` that the run of the Commit reaches (technical design 05, section 7), so it never goes by itself. And until the go the ending is that of the count, which drains the tanks. From the go on it is that of the ascent, which fires the tower.
- **One flight has one result:** that of the first of its runs that didn't end at its last statement, by the table of 3.8. If all did, the flight reached its end. A unit that was lost makes it 5 all the same.
- **A `start` ends the run that has it,** so nothing may stand behind it in its block. The new run begins at the next grid time and takes over what the old one had claimed. What the player's hand holds stays in the hand, except after an abort (9.7).
- **The predicted trace** goes through all four, as far as the plan would.
- **They run in the cabin.** A cockpit is a Console aboard, wired to every part (BEN 7.5). So what runs there reaches them all without the radio, and needs no program in a guidance unit. What the program of a unit can wait for (BEN 8.2) counts for a vehicle without a seat.
- **From the highest point on, the entry waits only for what is measured aboard.** Height, climb rate and place come from the radars on the ground, and the last part of the way down is below their horizon (8.7).

## 8.2 The controls and readings that the texts need

The parts, their channels and their words are those of [Articles and the Bench](../articles/README.md): the engine and the tanks of its documents 03 and 04, all others of 07 to 09. The pad has everything that the first stand has, under the same names with `pad` for `stand`, and two things more. This table has what this flight's texts and its cockpit use. The script compares it with BEN.

"Always" means that the channel is on every Console and can't be put away (`critical`, technical design 06, 7.1). The axes are explained in [9.6](09-the-cockpit.md#96-who-flies). A control on board without one belongs to `systems`. What stands on the pad has none.

| Channel | Kind | In a sentence | On its face | Always | Axis |
|---|---|---|---|---|---|
| `nav.altitude_msl` | `measure.height` | the height above the sea | Height | yes | |
| `nav.inertial_speed` | `measure.speed` | the inertial speed | Speed | yes | |
| `nav.q` | `measure.pressure` | the dynamic pressure | Dyn. pressure | yes | |
| `nav.load` | `measure.load` | the load | Load | yes | |
| `nav.climb_rate` | `measure.speed` | the climb rate | Climb rate | | |
| `nav.ground_speed` | `measure.speed` | the speed seen from the ground | Ground speed | | |
| `nav.angle_of_attack` | `measure.angle` | the angle to the airflow | Airflow angle | | |
| `nav.turn_rate` | `measure.turn` | the turn rate | Turn rate | | |
| `nav.off_the_zone` | `measure.height` | the distance from the zone to the computed splashdown | Off the zone | | |
| `guidance.pitch` | `command.setting` | the pitch | Pitch | yes | pitch |
| `guidance.yaw` | `command.setting` | the yaw | Yaw | yes | yaw |
| `guidance.roll` | `command.setting` | the roll | Roll | yes | roll |
| `guidance.gyros` | `command.switch`: off, on | the gyros | Gyros | | |
| `guidance.level` | `measure.state` | the gyros are level | Level | | |
| `guidance.zero` | `command.switch`: level, path | the zero of the angles | Zero | | |
| `guidance.stick_law` | `command.switch`: fine, coarse, direct | the stick | Stick | | |
| `guidance.pitch_stick` | `command.stick` | the stick in pitch | Pitch stick | | pitch |
| `guidance.yaw_stick` | `command.stick` | the stick in yaw | Yaw stick | | yaw |
| `guidance.roll_stick` | `command.stick` | the stick in roll | Roll stick | | roll |
| `guidance.ram_pressure` | `measure.pressure` | the ram pressure | Ram pressure | | |
| `guidance.power` | `command.switch`: off, on | the battery | Battery | yes | |
| `guidance.bus_voltage` | `measure.voltage` | the voltage | Voltage | | |
| `guidance.radio` | `command.switch`: off, on | the radio | Radio | | |
| `guidance.link` | `measure.state` | the radio has a link | Link | | |
| `guidance.battery_level` | `measure.level` | the charge of the battery | Charge | yes | |
| `booster_guidance.power` | `command.switch`: off, on | the battery of the booster guidance | Battery | yes | |
| `booster_guidance.gyros` | `command.switch`: off, on | the gyros of the booster guidance | Gyros | | |
| `booster_guidance.level` | `measure.state` | the gyros of the booster guidance are level | Level | | |
| `booster_guidance.battery_level` | `measure.level` | the charge of the battery of the booster guidance | Charge | yes | |
| `jets.supply` | `command.switch`: shut, open | the supply of the jets | Supply | yes | |
| `jets.gas_pressure` | `measure.pressure` | the gas pressure of the jets | Gas pressure | yes | |
| `jets.level` | `measure.level` | the level of the jets | Level | yes | |
| `capsule.oxygen` | `command.switch`: shut, open | the oxygen of the cabin | Oxygen | | |
| `capsule.oxygen_pressure` | `measure.pressure` | the oxygen pressure in the cabin | Oxygen part | yes | |
| `capsule.fan` | `command.switch`: off, on | the fan | Fan | | |
| `capsule.fan_set` | `command.switch`: first, second | the fan in use | Fan in use | | |
| `capsule.fan_turns` | `measure.state` | the fan turns | Fan turns | | |
| `capsule.co2_pressure` | `measure.pressure` | the carbon dioxide in the cabin | CO₂ part | yes | |
| `capsule.oxygen_level` | `measure.level` | the oxygen left for the cabin | Oxygen left | yes | |
| `capsule.water_level` | `measure.level` | the water left for the cabin | Water left | yes | |
| `capsule.cabin_temp` | `measure.temperature` | the cabin temperature | Cabin temp. | | |
| `capsule.lights` | `command.switch`: off, on | the lights | Lights | | |
| `capsule.vent` | `command.switch`: shut, open | the air inlet | Air inlet | | |
| `capsule.outside_pressure` | `measure.pressure` | the air pressure outside the cabin | Air pressure | | |
| `capsule.cabin_pressure` | `measure.pressure` | the cabin pressure | Cabin | yes | |
| `capsule.shield_temp` | `measure.temperature` | the temperature of the heat shield | Heat shield | | |
| `capsule.down` | `measure.state` | the capsule is down | Down | | |
| `capsule.tower_arming` | `command.switch`: safe, armed | the tower | Tower | yes | sequence |
| `capsule.tower_fire` | `command.guarded` | Fire the tower | Fire tower | yes | sequence |
| `capsule.tower_jettison` | `command.guarded` | Let the tower go | Let tower go | yes | sequence |
| `capsule.tower_on` | `measure.state` | the tower is on the capsule | Tower on | | |
| `capsule.bag` | `command.switch`: in, out | the landing bag | Bag | | sequence |
| `chutes.drogue` | `command.guarded` | Open the drogue | Drogue | yes | sequence |
| `chutes.drogue_open` | `measure.position` | the drogue | Drogue open | | |
| `chutes.main` | `command.guarded` | Open the main parachute | Main | yes | sequence |
| `chutes.main_open` | `measure.position` | the main parachute | Main open | | |
| `chutes.release` | `command.guarded` | Let the parachute go | Release | yes | sequence |
| `chutes.beacon` | `command.switch`: off, on | the beacon | Beacon | | |
| `chutes.outside_pressure` | `measure.pressure` | the air pressure | Air pressure | yes | |
| `joint.part` | `command.guarded` | Separate the stages | Separate | yes | sequence |
| `joint.parted` | `measure.position` | the gap between the stages | Parted | | |
| `horizon.on` | `command.switch`: off, on | the horizon scanner | Horizon scanner | yes | |
| `horizon.angle` | `measure.angle` | the angle of the horizon scanner | Horizon scanner | | |
| `pressure.on` | `command.switch`: off, on | the pressure gauge | Pressure gauge | yes | |
| `pressure.pressure` | `measure.pressure` | the pressure at the pressure gauge | Pressure gauge | | |
| `skin.on` | `command.switch`: off, on | the temperature panel | Temperature panel | yes | |
| `skin.temperature` | `measure.temperature` | the temperature at the temperature panel | Temperature panel | | |
| `pad.clamps.release` | `command.guarded` | Release the clamps | Clamps | yes | – |
| `pad.wind` | `measure.speed` | the wind at the pad | Wind | | |

**Words of their own** (1.2). Every other switch follows the general rule: "Set the stick to fine."

| Order | Sentence |
|---|---|
| `set guidance.pitch to X`, the same for yaw and roll | Pitch to X. |
| `set guidance.zero to level` | Count the angles from the horizon. |
| `set guidance.zero to path` | Count the angles from the path. |
| `set capsule.tower_arming to armed` | Arm the tower. |
| `set capsule.tower_arming to safe` | Make the tower safe. |
| `set capsule.bag to out` | Let the landing bag out. |

- **`nav` is no part.** Its readings are what the agency's navigation makes of all sensors together (simulation document 05, GNC-M14), and they stand in the bank of `guidance`. Attitude has the readings `nav.pitch`, `nav.yaw` and `nav.roll` with their rates. They share one face ([9.4](09-the-cockpit.md#94-faces-that-a-flight-adds)) with the two parts of the airflow angle.
- **The airflow angle has two parts,** `nav.airflow_pitch` and `nav.airflow_yaw`. The first is over 0 when the air comes from below the nose, the second when it comes from its right. `nav.angle_of_attack` is the whole angle, and never under 0.
- **`nav.ground_speed`** is the whole speed relative to the turning Earth, the climb in it. So it grows from the first second of a climb straight up, and it isn't only the part along the ground.
- **`nav.q` stays valid** on the pad and above the air. It reads about 0 there, with its uncertainty (GNC-M15).
- **`guidance.ram_pressure`** is what the same probe measures, before any calculation. It is there when the gyros or the whole of `nav` are gone.
- **`capsule.tower_on`** is a contact in the capsule. The three controls of the tower are gone when it has left, and a text that reads one of them then has a fault (technical design 05, section 7).
- **There are two guidance units.** `guidance` sits in the capsule and leads as long as its gyros run (BEN 7.5). It steers with whatever can: the vanes of the engine and the rudders on the fins while the booster is there, the jets after that. So a hand on the stick needn't know which it is. `booster_guidance` lends it the battery of the booster and a better sense of speed and turn. Its settings do nothing meanwhile, and no Console shows them (9.2).
- **`chutes.outside_pressure`** is where the parachutes read the height from. `capsule.outside_pressure` is another sensor, for the air inlet.
- **`capsule.oxygen_pressure` and `capsule.co2_pressure`** are measured where the person breathes: in the suit as long as it is closed, and otherwise in the cabin.
- **`guidance.zero`** says from where the three angles count. `level`: pitch from the horizon under the vehicle, yaw from the planned heading, roll from the heads-up position. `path`: from the path through the air, and all three are zero when the heat shield points exactly ahead. When the zero changes, `guidance` writes the present attitude into the three settings, so a change of the zero alone never turns the vehicle. The wish of the run for the three angles is then gone until the text orders them again.
- **`guidance.stick_law`** is one of three laws of GNC-M7: `fine` turns by up to 4° per second and holds the attitude when the stick is let go, `coarse` does the same with up to 20° per second, and `direct` fires the jets as long as the stick is out and holds nothing. While the hand or the Copilot has an axis its setting follows the attitude, and the wish of the run is the hollow mark. So when the stick is let go the vehicle stays as it is. When the axis goes back to the text, the setting goes to what the text ordered last, and the vehicle turns there.
- **Two settings of the engine,** `mixture_trim` and `igniter_delay`, stay at their defaults. No text of this flight moves them.
- **There are no braking rockets.** GDD 12.3 lists none, and a hop comes down without them.

## 8.3 The count

```
procedure "Count" id base.first-hop-count language 1
for vehicle base.first-hop
runs on board

given oxygen_load: mass = 12550 kg
given alcohol_load: mass = 9660 kg
given oxygen_pressure: pressure = 2.5 bar
given alcohol_pressure: pressure = 2.3 bar

on abort:
  start base.first-hop-drain

step "Wake the capsule":
  # The panel is cold: until this order no other one acts.
  set guidance.power to on
  set booster_guidance.power to on
  wait 2 s
  set capsule.lights to on
  set guidance.radio to on
  set capsule.oxygen to open
  set capsule.fan to on
  set horizon.on to on
  set pressure.on to on
  set skin.on to on
  wait until capsule.oxygen_pressure > 20 kPa,
      at most 5 min else abort "The cabin has too little oxygen"

step "Level the gyros":
  set guidance.gyros to on
  set booster_guidance.gyros to on
  wait until guidance.level and booster_guidance.level,
      at most 10 min else abort "The gyros are not level"

step "Open the jets":
  set jets.supply to open
  wait until jets.gas_pressure > 0.9 * jets.design.gas_pressure,
      at most 1 min else abort "The jets have no pressure"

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

step "Go or no go":
  set capsule.tower_arming to armed
  gate "Go for launch" calls highest-point or comes-down-at
      needs abs(oxygen.level - oxygen_load / oxygen.design.capacity) < 0.01
      and abs(alcohol.level - alcohol_load / alcohol.design.capacity) < 0.01
      and pad.nitrogen_pressure > 150 bar
      and guidance.level
      and jets.level > 0.9
      and capsule.cabin_pressure > 95 kPa
      and guidance.battery_level > 0.8
      and capsule.tower_arming is armed
      and pad.wind < 12 m/s
      within 2 h else:
    start base.first-hop-drain
  start base.first-hop-ascent
```

- **It begins with a cold panel.** No reading works and no order acts before the first line has switched the battery on (4.8). Whoever sits in the seat has done that already, because without power the panel can't show the starting Commit (9.1). An order for what stands there already does nothing. The hand can also throw every other switch here before the text comes to it.
- **It has no `limit`,** because at its start there is nothing to read.
- **The person is aboard while the tanks fill.** Until the go every way out drains the tanks: the no go, the time running out, and the abort. Whoever wants off the pad faster has the controls for it once the tower is armed: part the capsule, then fire the tower.

## 8.4 The ascent

```
procedure "Suborbital ascent" id base.first-hop-ascent language 1
for vehicle base.first-hop
runs on board

given throttle: number = 1.00
given cutoff: speed = 2.25 km/s

limit engine.chamber_pc < 1.2 * engine.design.chamber_pressure
    else abort "Chamber pressure too high"
limit nav.q * nav.angle_of_attack < 3750 Pa*rad or nav.q < 5 kPa
    else abort "Flying sideways in thick air"
limit nav.turn_rate < 10 deg/s else abort "Turning too fast"

# While the tower is there, it takes the capsule away. After that the capsule leaves alone.
on abort:
  do engine.shutdown
  if capsule.tower_arming is armed:
    note "The tower takes the capsule."
    do joint.part
    do capsule.tower_fire
    wait 3 s
    do capsule.tower_jettison
  else:
    note "The capsule leaves alone."
    # An engine that still pushes would drive the booster into it, and thick air presses it back.
    wait until engine.chamber_pc < 0.02 * engine.design.chamber_pressure and nav.q < 0.2 kPa,
        at most 25 s else continue
    do joint.part
    do capsule.tower_jettison
  start base.first-hop-entry

step "Hand over":
  set engine.throttle to throttle
  set guidance.zero to level
  set guidance.stick_law to fine
  set guidance.pitch to 90 deg
  set guidance.yaw to 0 deg
  set guidance.roll to 0 deg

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
  gate auto "Liftoff"
      needs engine.chamber_pc > 0.9 * throttle * engine.design.chamber_pressure
      and engine.chamber_pc < 1.1 * throttle * engine.design.chamber_pressure
      within 4 s else:
    note "Shutting down on the pad."
    do engine.shutdown
    wait 4 s
    start base.first-hop-drain
  do pad.clamps.release

step "Climb":
  together:
    hold guidance.pitch at table(nav.ground_speed, 50 m/s: 90 deg, 200 m/s: 80 deg,
        300 m/s: 74.5 deg, 460 m/s: 66.5 deg, 780 m/s: 58.5 deg, 1290 m/s: 52.5 deg,
        1700 m/s: 50.5 deg)
        until nav.inertial_speed > cutoff
        or engine.chamber_pc < 0.5 * throttle * engine.design.chamber_pressure,
        at most 135 s else abort "The engine runs too long"
    do engine.shutdown
    if nav.inertial_speed < cutoff - 50 m/s: abort "The engine stopped early"
  and:
    # Two conditions, because the air is thin for the first seconds too: the speed is.
    wait until nav.altitude_msl > 20 km and nav.q < 3 kPa, at most 135 s else continue
    gate "Let the tower go"
        needs engine.chamber_pc > 0.9 * throttle * engine.design.chamber_pressure
        and nav.turn_rate < 3 deg/s
        within 8 s else:
      abort "No go for the tower"
    do capsule.tower_jettison

step "Leave the booster":
  # The engine still pushes for some seconds after the order to stop.
  wait until engine.chamber_pc < 0.02 * engine.design.chamber_pressure, at most 10 s else continue
  wait 5 s
  if capsule.tower_on: abort "The tower is still on"
  do joint.part
  start base.first-hop-entry
```

- **The table of the climb** is against speed and not against time. So an engine that pushes a little less still turns at the right place. With it and no wind the nose is never more than 0.6° off the way the air comes from while the air is thick.
- **The cutoff** is at a measured speed and not after a time, which brings the splashdown from 28 km to 7 km of spread (reconstruction, section 4).
- **Flying sideways** is measured as the hull feels it: the dynamic pressure times the airflow angle. The hull of `base.first-hop` is built for 3,000 Pa rad and breaks at 1.4 times that (BEN 7.4). The rule stands between the two, so a gust alone doesn't fire the tower and a turn that goes on does. At the highest dynamic pressure it means 6.0°, and at a third of it 18°. Under 5 kPa it says nothing. That is what keeps it still on the pad, where no air tells an angle. How much of this the wind of the day takes is known before the liftoff: the plan shows it against what the hull is built for, as the line `wind` of the Margin Sheet.
- **The tower goes before the engine stops,** as in GDD 5.15, but not before the dynamic pressure is under 3 kPa.
- **Without the tower the capsule waits for thin air.** Its springs push it off at 5.5 m/s. Over about 0.2 kPa the air presses it back against the booster, which flies on behind it. So the ending waits until the engine is empty and the pressure is under that, which takes 7 to 19 s, by the script. Those seconds are the price of a tower that is gone, and they are the dangerous part of the climb: a booster that breaks up in them takes the capsule with it.
- **A tower that is still on at the end** goes to the ending. That happens when the player's hand has kept its verb (9.6), or when it was fired and didn't leave.
- **Its limits begin 13 s before the liftoff** and not at the gate. A reading that fails while the count waits can't fire the tower.
- **An `if` in the ending always has its `else`,** and a tower that is gone can't be read, so the capsule then leaves alone. With every reading of `nav` gone it still gets away.

## 8.5 The entry

```
procedure "Entry and splashdown" id base.first-hop-entry language 1
for vehicle base.first-hop
runs on board

given drogue_pressure: pressure = 45 kPa
given main_pressure: pressure = 70 kPa

# If the text can't go on, the parachutes open by two pressures and need no gyros.
on abort:
  note "Parachutes by air pressure."
  # An abort may come before the capsule has turned. What fails here is left out.
  set guidance.stick_law to coarse
  set guidance.zero to path
  set guidance.pitch to 0 deg
  set guidance.yaw to 0 deg
  set guidance.roll to 0 deg
  wait until chutes.outside_pressure > drogue_pressure and guidance.ram_pressure < 8 kPa,
      at most 15 min else continue
  do chutes.drogue
  wait until chutes.outside_pressure > main_pressure and guidance.ram_pressure < 4 kPa,
      at most 5 min else continue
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
  # The ground sees the climb end. After that nothing here waits for it.
  wait until nav.climb_rate < 0 m/s, at most 15 min else continue
  wait until nav.load > 0.05 g0, at most 15 min else continue

step "Through the air":
  # The air tells the height: 45 kPa is 6.3 km, 61 kPa is 4 km, 70 kPa is 3 km.
  wait until chutes.outside_pressure > drogue_pressure, at most 15 min else continue

step "Parachutes":
  if chutes.outside_pressure < 61 kPa:
    gate "Open the drogue" needs nav.q < 8 kPa and nav.turn_rate < 20 deg/s within 8 s else:
      note "The drogue waits, down to 4 km."
      wait until chutes.outside_pressure > 61 kPa, at most 2 min else continue
    do chutes.drogue
    wait until chutes.outside_pressure > main_pressure, at most 5 min else continue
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

- **The parachutes go by the pressure of the outside air,** as BEN 8.3 has it: a sensor aboard tells the height, and nobody on the ground has to see the capsule. 45 kPa is 6.3 km on an ordinary day and 70 kPa is 3.0 km. On a warm day or in a low the same pressure lies a few hundred meters higher or lower. That does no harm.
- **It waits for the highest point first.** On the way up the same pressures pass by, and there the ground still sees the climb rate. If that reading is missing for 2 s, the ending takes over, with the same two pressures.
- **After an abort near the ground** the capsule never gets high enough for the drogue. Then the main parachute opens as soon as it no longer climbs.
- **Its ending needs neither the ground nor the gyros.** The same two pressures open both parachutes, and the ram pressure holds them back while the capsule is too fast. That matters after an abort low in the climb. So a fault of the gyros can't kill anyone who has got this far.
- **It turns the heat shield ahead first.** Whoever pulls the handle again right after an abort ends the entry before it has done so. Without the gyros these five orders do nothing. Then the player turns the capsule by hand, with the horizon in the window, or the air does it.
- **A no go for the drogue** saves it for 4 km. There it opens whatever the gate would say, because the main parachute alone can't stop a capsule that is still fast.

## 8.6 After a no go

```
procedure "Drain the tanks" id base.first-hop-drain language 1
for vehicle base.first-hop
runs on board

on abort:
  note "Every control stays where it is."

step "Drain":
  note "Draining both tanks."
  set capsule.tower_arming to safe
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

By the script, with `base.first-hop` and no wind. As in every predicted trace, a gate that asks is answered with go at the moment it opens. When the answer comes later, what follows it moves along. Times count from the liftoff. The orders before it take 10 s from the go to the start of the engine, and the engine about 3 s more.

| Event | Time | Height | Dynamic pressure | Load |
|---|---|---|---|---|
| Liftoff | 0:00 | 0 km | 0 | 1.4 g |
| Highest dynamic pressure | 1:03 | 11.0 km | 35.6 kPa | 2.1 g |
| Gate "Let the tower go" opens | 1:46 | 42 km | 3.0 kPa | 4.7 g |
| Cutoff | 1:58 | 58 km | 0.8 kPa | 6.0 g just before |
| Separation | 2:07 | 72 km | 121 Pa | 0 |
| The gauge says "no air" | 2:12 | 79 km | 40 Pa | 0 |
| 100 km, upward | 2:28 | 100 km | 1 Pa | 0 |
| Highest point | 4:50 | 188.9 km | none | 0 |
| 100 km, downward | 7:11 | 100 km | 1 Pa | 0 |
| The air can be felt | 7:31 | 73 km | 105 Pa | 0.05 g |
| Highest load | 8:03 | 27 km | 21.9 kPa | 10.7 g |
| Gate "Open the drogue" opens | 9:36 | 6.3 km | 3.2 kPa | 1.1 g |
| Main parachute | 10:42 | 3.0 km | 0.9 kPa | 1.0 g |
| Splashdown, 482 km from the pad | 16:13 | 0 | | |

- **The flight of BEN 7.9** has the same vehicle on a path that the Bench worked out by itself. It comes to 187.5 km and down after 975 s, so the two agree.
- **The load is 63% of what a person stands** for that long (CRW-M12).
- **From the separation to the first air there are more than five minutes** in which the text waits. They are the reason for the flight: the player looks out, flies by hand, or lets the clock run faster, and nothing hurries them.
- **The ground doesn't see the end.** At 480 km from the pad a capsule under about 18 km is below the horizon. From there on only the recovery ship hears it, and hands on what it hears, if it lies within about 40 km of the splashdown. Otherwise there is no link, and nobody but the person aboard sees the parachutes.

## 8.8 The gates and the ways out

GDD 12.3 asks for three or four gates with aborts that expire. There are four:

| Gate | Opens | What it asks | Time to answer |
|---|---|---|---|
| Go for launch | When the count is done | Is everything ready? It is the go gate, with the Call | 2 h |
| Liftoff, by itself | With the start command | Does the engine push as asked? | 4 s, by itself |
| Let the tower go | At about 1:46 | Is the engine well and the vehicle steady, so that the tower isn't needed any more? | 8 s |
| Open the drogue | At about 9:36 | Is it slow and steady enough? | 8 s |

**A way out** is what a no go or an abort would do now. The player sees up to two of them:

| Row | Where | What it says | Until when |
|---|---|---|---|
| "No go: …" | On the panel of the gate, in the row "The way out" of 3.4, while the gate is open | What the `else` block says first | The end of the gate's `within` |
| "Abort: …" | In the steps panel, over "Abort the flight", always (9.7) | What the ending of the running text would say first if it ran now, with every `if` decided by what is read now | The moment at which the predicted trace makes it say something else, or at which the last text ends |

**What a block says first** is found by going through it from the top:

- A `note` gives its words, and a `stop` its own.
- An `if` leads into the branch that would be taken, a `step`, `together` or `gate` into its first block.
- A `start` leads into the text that it starts, and an `abort` into the ending of its own text.
- If nothing is found, it is the first order as a sentence: "Stop the engine."

For this flight, as the script finds it:

| When | No go | Abort | Until |
|---|---|---|---|
| In the count | – | Draining both tanks | the go |
| Go for launch | Draining both tanks. 2 h | Draining both tanks | the go |
| The last seconds on the pad | – | The tower takes the capsule | 1:46 |
| Liftoff | Shutting down on the pad. 4 s | The tower takes the capsule | 1:46 |
| The climb | – | The tower takes the capsule | 1:46 |
| Let the tower go | The tower takes the capsule. 8 s | The tower takes the capsule | the go |
| Up to the separation | – | The capsule leaves alone | the separation |
| Above the air, and through it | – | Parachutes by air pressure | the splashdown |
| Open the drogue | The drogue waits, down to 4 km. 8 s | Parachutes by air pressure | the splashdown |

- **Nobody writes a way out down.** It is read off the text, so it is right for every text a player writes as well.
- **The row of the abort says until when it is there:** "Abort: The tower takes the capsule. Until 1:46". In the last 30 s it counts down. This is the moment of GDD 5.15. One action on the row shows what comes after it: "After that: The capsule leaves alone."
- **The time comes from the predicted trace,** which takes each gate as answered when it opens (8.7). While the gate for the tower waits, the row counts to the end of its 8 s.
- **When nobody answers,** the gates for the tower and the drogue do what 3.6 says of a plain gate: with every row at go they go by themselves at the end of their time, and otherwise they run their `else`. So a flight that is well goes on without a hand on it, and one that isn't brings the capsule back. The go gate never goes by itself.
- **An abort in the last seconds on the pad:** the tower lifts the capsule to about 480 m, straight up. The main parachute opens as soon as it stops climbing, and it has slowed the capsule within 125 m (BEN 7.9).
- **"The capsule leaves alone"** is said at once and done up to 19 s later (8.4). The steps panel shows the wait with its two conditions, as every wait.
- **An abort at any moment after the go** leads to the entry. What the capsule does then depends on the outside air alone. Over 6.3 km it waits for the drogue. Between that and 4 km it opens it, and under 4 km it opens the main parachute at once.

## 8.9 How it reads

The ascent as the Seat shows it, printed by the script from the tables of 1.2 and of document 7:

```text
Suborbital ascent
  1  Throttle: 1.00
  2  Cutoff: 2.25 km/s
  3  At all times: if it is no longer true that the chamber pressure of the engine is under 1.2 times the engine's rated chamber pressure, stop the flight with "Chamber pressure too high".
  4  At all times: if it is no longer true that the dynamic pressure times the angle to the airflow is under 3750 Pa rad or the dynamic pressure is under 5 kPa, stop the flight with "Flying sideways in thick air".
  5  At all times: if it is no longer true that the turn rate is under 10° per second, stop the flight with "Turning too fast".
  6  When the flight is stopped:
  7    Stop the engine.
  8    If the tower is armed:
  9      Say: "The tower takes the capsule."
 10      Separate the stages.
 11      Fire the tower.
 12      Wait 3 s.
 13      Let the tower go.
       Otherwise:
 14      Say: "The capsule leaves alone."
 15      Wait until the chamber pressure of the engine is under 0.02 times the engine's rated chamber pressure and the dynamic pressure is under 0.2 kPa. After 25 s, go on anyway.
 16      Separate the stages.
 17      Let the tower go.
 18    Go on with "Entry and splashdown".
 19  Hand over
 20    Set the throttle of the engine to throttle.
 21    Count the angles from the horizon.
 22    Set the stick to fine.
 23    Pitch to 90°.
 24    Yaw to 0°.
 25    Roll to 0°.
 26  Ignition
 27    Say: "Recorders on."
 28    Switch off the filling of oxygen.
 29    Switch off the filling of alcohol.
 30    Wait 5 s.
 31    Switch on the water.
 32    Wait 2 s.
 33    Shut the vent of the oxygen tank.
 34    Shut the vent of the alcohol tank.
 35    Switch on the gas supply of the oxygen tank.
 36    Switch on the gas supply of the alcohol tank.
 37    Wait 1 s.
 38    Open the feed valve of the alcohol tank.
 39    Wait 2 s.
 40    Start the engine.
 41    Go by itself as soon as it may: "Liftoff". It needs: the chamber pressure of the engine is over 0.9 times throttle times the engine's rated chamber pressure; the chamber pressure of the engine is under 1.1 times throttle times the engine's rated chamber pressure. On a no go, or after 4 s:
 42      Say: "Shutting down on the pad."
 43      Stop the engine.
 44      Wait 4 s.
 45      Go on with "Drain the tanks".
 46    Release the clamps.
 47  Climb
 48    At the same time:
 49      Keep the pitch at the value of the table for the speed seen from the ground until the inertial speed is over cutoff or the chamber pressure of the engine is under 0.5 times throttle times the engine's rated chamber pressure. After 135 s, stop the flight with "The engine runs too long".
           the speed seen from the ground: 50 m/s → 90°, 200 m/s → 80°, 300 m/s → 74.5°, 460 m/s → 66.5°, 780 m/s → 58.5°, 1290 m/s → 52.5°, 1700 m/s → 50.5°
 50      Stop the engine.
 51      If the inertial speed is under cutoff less 50 m/s:
 52        Stop the flight with "The engine stopped early".
       And at the same time:
 53      Wait until the height above the sea is over 20 km and the dynamic pressure is under 3 kPa. After 135 s, go on anyway.
 54      Ask for a go: "Let the tower go". It needs: the chamber pressure of the engine is over 0.9 times throttle times the engine's rated chamber pressure; the turn rate is under 3° per second. On a no go, or after 8 s:
 55        Stop the flight with "No go for the tower".
 56      Let the tower go.
 57  Leave the booster
 58    Wait until the chamber pressure of the engine is under 0.02 times the engine's rated chamber pressure. After 10 s, go on anyway.
 59    Wait 5 s.
 60    If the tower is on the capsule:
 61      Stop the flight with "The tower is still on".
 62    Separate the stages.
 63    Go on with "Entry and splashdown".
```

## 8.10 The plan as fields

| Text | Field | Default | Range |
|---|---|---|---|
| Count | Oxygen loaded, Alcohol loaded | 12,550 kg, 9,660 kg | Of the control that it sets |
| Count | Oxygen pressure, Alcohol pressure | 2.5 bar, 2.3 bar | Of the control that it sets |
| Suborbital ascent | Throttle | 1.00 | Of the control that it sets |
| Suborbital ascent | Cutoff speed | 2.25 km/s | None of its own. The Margin Sheet says what it costs |
| Entry and splashdown | Drogue at | 45 kPa, about 6.3 km | 31 to 50 kPa in steps of 1 kPa |
| Entry and splashdown | Main at | 70 kPa, about 3.0 km | 66 to 84 kPa in steps of 1 kPa |

- **The two pressures set no control,** so the schema of the vehicle has their ranges (1.3). They are 5.5 to 9 km and 1.5 to 3.5 km. The ranges lie 2 km apart, so the drogue always has time to slow the capsule for the main parachute.
- **A height stands beside a pressure of the outside air** wherever the Seat shows one in a plan: "45 kPa, about 6.3 km", by the air of an ordinary day. A player thinks in heights, and the sensor doesn't.
- **The Bench predicts the whole chain** and shows with it the highest point, the place of the splashdown, the highest dynamic pressure and the highest load. With a cutoff of 2.28 km/s the flight peaks at 194 km and comes down 15 km farther out.
- **The pitch table isn't in the plan.** Whoever wants another path changes it in the text. The planner that offers one comes with later stages (GDD 5.10).
- **What a player who never opens the text can do** with these eight values, the limits, the gates and the six axes is enough to fly this flight in many ways, and to finish the era (GDD 8.2).

## 8.11 What goes on record

[3.8](03-commit-gates.md#38-what-goes-on-record) and [4.10](04-running-a-test.md#410-what-goes-on-record) hold for each run. What a flight adds:

- **The result of the flight** is that of the first of its runs that didn't come to its last statement, and 1 if all did (8.1). A `start` as the last statement of the body is a last statement. A `start` in the `else` of a gate ends the run there, with the result 2.
- **So the usual flights have these results:** all four gates passed: 1. A no go on the pad, or an engine that doesn't come up: 2. A no go for the tower, by the player or because a row still reads no go when the time is up: 2, though the capsule comes down well. The abort handle: 3. A rule: 4. The capsule lost: 5.
- **A no go for the drogue** isn't an end, because its `else` goes on with the text.
- **An axis handed over** is an order of the hand for each of its controls (event 32, `by-hand`), or gives them back. What the Copilot moves is `by-procedure`: with the id of its text for pitch, yaw and roll, and with `base.copilot` for the other three.
- **A dropped order** is an event 32 as in 4.10.
- **The Call that the player is asked for** is that of the go gate. It is `highest-point`, a height, or `comes-down-at`, a place on the map. The panel says the place as "12 km west of the middle of the zone". The gap is measured when the reading is known: at the highest point, or at the splashdown. The other three gates name none, so each keeps `next-gate-after` at its default and asks nothing (3.7).
