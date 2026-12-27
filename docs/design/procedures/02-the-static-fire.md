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
