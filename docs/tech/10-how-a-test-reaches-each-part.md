# 10 How a test reaches each part

The Stand's tests are written before its code and by other people. This document says where a test takes hold of each part, so that the authors never have to agree on it with a builder or with each other. The parts are in the repository as empty crates: every function below is there with its types and its description, and compiles.

## 1. The rules

1. **Each part has one door.** It is the function or the type in section 2, and a test uses nothing behind it. The doc comments in the code say what goes in and what comes out.
2. **What isn't built yet panics** with the name of the package that builds it, such as `unimplemented!("stand/console")`. `cargo xtask conform` counts a check on `target` whose test panics as "not met yet", and that breaks nothing.
3. **A builder keeps the door.** The builder may add to it. Whoever has to change or take away something in it asks the technical director first, because other people's tests stand on it. The change of the door, this document and the tests then go in together or one right after the other.
4. **A test that finds no door says so** instead of making one. A missing door is a mistake of this document.
5. **A test drives a part without the parts before it.** What the part needs comes from a recording (section 3) or from the test itself, so no author waits for a second builder.
6. **Names and ids are part of the door.** The ids of channels, figures, conditions, causes and sentences stand in the design documents, and a test may compare them as text.

## 2. The parts

Each row is a part, the package that builds it, and its door. "Whole" in the last column says that the part is judged better by a whole campaign (section 3).

### 2.1 Foundations and content

| Part | Built by | Door | A test gives it | And reads |
|---|---|---|---|---|
| Units and expressions | `stand/content` | `helio_units::{Expression, Written, Step, Dimension, Address}` | A text such as `0.10 m` or `engine.chamber_pc < 4.2 MPa` | The tree, the value, the dimension, the one way to write it, or where it is wrong |
| Content packs | `stand/content` | `helio_content_load::{load, family, block, draft, written, texts}` | Folders, or the text of one file | A `Content`, or every `Problem` with file, line and field |
| Families as data | `stand/content` | `helio_content::{Content, Family, Block, Site, …}` | An id | What the files say. `Family::{offers, value, channels_of, scale, shape_of, address}` answer what the Bench and the Console ask of it |
| Sentences | `stand/content` | `helio_content::Texts::say` | A `Phrase` (section 5) | The words, or `NoWords` with the key or the place that is missing |
| Facts, acts and brackets of the guided steps | `stand/content` | `helio_content::{Fact, Says}`, `helio_content::acts`, `helio_content::bracket` | The text of a step's `starts`, `ends` or `at` | Whether the closed lists have it |
| Shapes | `stand/shapes` | `helio_shape::article::{build_physical, build_mesh, is_real_mark}` | A `ShapeDef` | Mass, volumes, cuts and joints; triangles at each `Level`; or a `ShapeError` with its id |
| The layout of a Console | `stand/shapes` | `helio_shape::console::{layout_console, change}` | A `ConsoleOf`: banks, channels, the text's first moves and what the player has changed; the window and the size of the text | A `ConsoleDef`: every region, bank and face by its name, in whole cells; or why a change isn't allowed |

### 2.2 Physics and knowledge

| Part | Built by | Door | A test gives it | And reads |
|---|---|---|---|---|
| Every model of the simulation documents | `stand/engine`, `stand/structure`, `stand/air`, `stand/failures`, `stand/bands` | `ask` in `sim_propulsion`, `sim_structure`, `sim_atmosphere`, `sim_failure` and `helio_belief` | A `Question`: the id of the model and numbers by name (section 4) | An `Answer`: numbers, names and curves by name, or `NoAnswer` with its reason |
| A whole run of the engine on its stand | `stand/engine` | `sim_propulsion::ask` with the model `firing` | The designs, the plan and the site by name | Every channel over time, and what the run comes to |
| What the agency knows | `stand/bands` | `helio_belief::Known` | Tests that are kept, with each reading over what the drawing gives, and the blocks of their units. | Factors with their bands, offsets, and for each subsystem of a block or a draft what is proven: by which block, how near that is, how many tests and units, what broke |
| The calculation behind the Bench | `stand/design` | `helio_design::{settle, design, nearest, nearest_from, movers, differ, drawings, bill}` | A `Draft`, a `Firing`, a `Known` | `Values`; figures with bands, the Margin Sheet, hours; or every `Reason` why nothing closes. `bill` takes the hours of `design`, adds the Site's own and gives days. `nearest` seeks from the default of a number, and `nearest_from` from the last value that closed. `Design::closest` is the limit that the head of the sheet names, and `LineId::group` says where a line stands |
| The walk back to the cause | `stand/why` | `helio_belief_why::{walk, fly_again, time_to_act}` | A `Log` of events that the test has written, with what each unit did before, when the inspection will be done and what a sensor costs to fit. And its own `Again`, which says what flying again would show | A `Trace` for each outcome |
| Which event may lead to which | finished | `helio_record::{may_cause, refused, Kind, LinkKind}` | Two types | Whether the table of the Record has the link |
| What part each cause had | finished | `helio_record::shares` | How many inputs a comparison has, and load over limit for each choice of those that were as they were | The shares that the World writes into the links |
| The Site's calendar | `stand/calendar` | `helio_world_agency::{Calendar, toll}` | Orders with hours, times, amounts; the failures of a test and the units that stood there | When each job begins and ends, what a store holds; which units are lost, which job that adds and which falls away |

### 2.3 Running, saving and commanding

| Part | Built by | Door | A test gives it | And reads |
|---|---|---|---|---|
| The core | `stand/runtime`, `stand/wiring` | `helio_core::campaign::Runner` | A `World`, stamped commands, a time, an `Effort`, an `Executor` of its own | `Progress`, `Published`, the history, the hash |
| What the core may never do by itself | `stand/runtime` | `plant` with `Planted`, on a `World`, a `Runner` or a `Campaign` | A failure, a false reading, a hidden number, a crash, other rows of the log | What follows from it |
| The hidden truth | `stand/runtime` | `World::truth` | An object | Its numbers by the names of the simulation documents |
| A campaign with its clock, drafts, gates and background runs | `stand/runtime`, `stand/game` | `helio_driver::campaign::Campaign` | `Request`s, real seconds or a time to run to | `Given`, `Seen`, the `Log`, how much was worked out |
| The same, kept in a file | `stand/saves` | `Campaign::{create, open, saved, trouble}` | A path, after the program was closed or killed too | The campaign where it was, with its drafts and its gates; the names it was kept under; why it can't be written |
| What is left when the core breaks off | `stand/runtime` | `Campaign::report` and `helio_driver::campaign::Report::again` | A crash or a bad number that was planted | The last commit, and the same fault once more |
| Procedures | `stand/procedures` | `helio_procedure::{read, written, check, sentences, fields, limits, Run}` | A text, a `Channels` and a `Host` of its own; an answer at a gate; a value typed into a field | The tree, the module, problems by line, what the run asked of the host, what became of the answer, where the value went |
| Taking a control by hand, and giving it back | `stand/procedures` | `helio_procedure::Hands` | Orders of a hand and of a run | Which of them reach the control, where it goes when it is given back, whether the test was flown by hand |
| The campaign file | `stand/saves` | `helio_save::{File, encoded, decoded}` | A `World`, a `Second`, a path | The same again, also after the program was killed between two calls |
| The version of the core | finished | `helio_core::VERSION` | | 16 digits that change with the core's source, the locked libraries and the compiler |

### 2.4 What is shown and heard

| Part | Built by | Door | A test gives it | And reads |
|---|---|---|---|---|
| The Console | `stand/console` | `helio_ui_console::Console`, a `Screen`; its `layout`; `laid_out_from` for what an article's Console is laid out from | A `Given`, the content, a window, what the hand does | `Drawn`, the requests and acts that came of it, and where everything stands in cells |
| The Bench | `stand/bench` | `helio_ui_bench::Bench`, a `Screen` | The same | The same |
| The pages of the Record | `stand/why-view` | `helio_ui_record::Record`, a `Screen` | The same | The same |
| The frame around every place, with the guided steps | `stand/console` | `helio_ui::frame::Frame`, a `Screen`; `teach` says which step is due, what stands over it, whether the steps are hidden, and what the keys are called | The same, and what the screen below has drawn | The same |
| Which guided step is due | `stand/game` | `helio_session::steps::Steps` | The texts, moments with facts, an Ask | The step, the term or the answer over it, what is kept |
| The picture | `stand/picture` | `helio_render::Renderer`, or `helio-shot` for the finished image | A `Seen` for each picture, a camera, a quality; `night` and `fire`, which put out the sky and every flame | The image, the light in cd/m², the time of each pass, and with `ran` the passes themselves |
| The eye and the tone curve by themselves | `stand/picture` | `helio_render::stage::{Sight, film}` | Light by hand: in cd/m² for the eye, after exposure for the curve | What the screen sends out, not yet rounded to its steps |
| Parts by themselves, and where a point falls | `stand/picture` | `helio_render::stage::{Studio, on_screen}`; `Renderer::shapes` for the blocks that stand on the stand | Meshes, lamps and an eye turned any way; a point as far off as one likes | The light of each pixel; pixels with their fractions |
| The sound | `stand/sound` | `helio_audio::Synth` | A `Seen` for each picture, a listener | Samples, or pressure in pascals |
| One sitting with the whole game, without a window | `stand/game` | `helio_session::sitting::Sitting` | What the hand does, and real seconds | Everything drawn, the picture's input, the campaign, the log of the sitting |

**How a screen is read.** `Screen::show` takes in what there is to show, `Screen::input` what the hand does, and `Screen::drawn` gives every piece with its role, its thing, its place and its color, every control with its id and the reason why it can't act, and the place of every name that a bracket can stand around. So a test finds a needle by its channel, reads its angle, presses the switch by its id, and reads the `Request` that came of it. Places are in points from the upper left corner of the window. Where everything has to stand on the worked Consoles of the design, `docs/design/procedures/checks/check_procedures.py rects` prints in cells.

**The roles** are the enum `helio_ui::draw::Role`, and `helio_ui::draw::styles` says how each mark is drawn. The list is closed and the same for every screen. The color of a piece is its role in the palette, and `Color::{on_dark, on_light, in_high_contrast}` have the values.

**The ids of controls** follow these patterns, in small letters with the names of the design documents:

| Id | What it does |
|---|---|
| `<channel>` | Selects the instrument. Using it again while it is selected goes one step closer: first its bank alone, then itself alone ([the Console, 5.6](../design/procedures/05-the-console.md)) |
| `strip.<channel>` | Selects the strip of a channel. Using it again while it is selected goes straight to the instrument alone ([Teaching, 2.10](../design/teaching/02-guided-steps.md#210-going-in-and-out)) |
| `<channel>.<state>` | Puts a switch into this state, such as `oxygen.vent.open` |
| `<channel>.guard`, `<channel>.switch` | The guard and the switch of a verb, such as `engine.start.guard` |
| `<channel>.down`, `<channel>.up`, `<channel>.tape`, `<channel>.figure` | A setting: a step down, a step up, its tape to drag, its figure to type over |
| `<channel>.hand` | The mark of the hand, which gives the control back |
| `<channel>.wording`, `<channel>.why` | The next of the three wordings; "Why?" at the mark where a trace left its band |
| `annunciator.<channel>` | Acknowledges it |
| `bank.<part>.fold`, `bank.<part>.closer`, `bank.<part>.<gauge>` | The title row of a bank |
| `start.guard`, `start.switch` | The starting Commit |
| `closes.<n>` | The line beside a Commit about an Inquiry, counted from 1. Each press sets or unsets it |
| `gate.guard`, `gate.switch`, `gate.no-go`, `gate.more` | The answer at a gate; the rows that have no room |
| `gate.take-back` | Takes back the answer that was given while the clock stands. It is there only until the clock runs |
| `call.<quantity>`, `call.mark` | Which quantity is called; the mark of the Call, to drag or to move by steps |
| `stop-test.guard`, `stop-test.switch`, `give-all-back` | In the steps panel |
| `result.keep`, `result.go-back`, `result.gate.<n>`, `result.open-page`, `result.why`, `result.close` | The panel of the result. The gates count from 1, the last one first |
| `frame.place`, `frame.place.<spot>`, `frame.clock.slower`, `frame.clock.faster`, `frame.clock.pause`, `frame.run-ahead`, `frame.alert.<number>`, `frame.steps` | The frame. The spots are those of `helio_content::acts::Spot`, and `frame.steps` is "Hide steps" |
| `value.<part>.<name>`, `value.<part>.<name>.<choice>`, `value.<part>.<name>.auto`, `sensors.<part>.<channel>` | A value on the Bench, one of its choices, that the program sizes it, the number of sensors |
| `figure.<part>.<name>`, `figure.<part>.<name>.lock` | A result, to type; whether it is held |
| `plan.<name>`, `limit.<line>.<row>`, `text.<line>` | A field of the plan, a number in a limit, a line of the text |
| `line.<part>.<id>` | A line of the Margin Sheet. Picking it shows what moves it |
| `unit.<number>`, `mount.<part>.<number>`, `show.<channel>` | Whose bands the sheet shows, which unit goes onto the stand, a further Line |
| `build.guard`, `build.switch`, `build.count`, `build.level`, `fit.<number>.guard`, `fit.<number>.switch`, `bench.keep`, `bench.to-the-stand`, `bench.undo`, `bench.redo` | The Commit to build and the one that gives a finished unit its sensors, by its serial number, "Keep it" on the Bench, the way to the stand, and undoing |
| `trace.why.<n>`, `trace.whole`, `trace.go.<n>`, `trace.other`, `inquiry.open`, `inquiry.cause.<n>`, `inquiry.sign.guard`, `inquiry.sign.switch` | On the page of a test: "Why?" at the event of this place in the chain, "Show the whole chain", what an origin offers, the other outcomes, an Inquiry, what the player takes to be the cause, and the Commit that signs it. All count from 1 |
| `page.<id>`, `unit.<number>.name`, `test.<number>` | A page of the Record, the name of a unit, a test of the list |

A control that none of these patterns covers gets an id in the same manner, and the builder adds its row here.

## 3. Whole campaigns, recordings and planted trouble

**A whole campaign without a screen** is `helio_driver::campaign::Campaign`. `Campaign::new` takes the content, a seed and the Rules, and stands on the first day. No file keeps it. `Campaign::create` does the same with a file, and `Campaign::open` goes on with one, so a test of saving throws the campaign away between two calls and opens its file again. `request` sends what a screen would send. `advance` lets real seconds go by, and `run_to` goes to a time at once. `given` is what a screen would be given then. A `Count` and a `Go` name the prediction that was shown. Both panels have its hash in `prediction`, and nothing there while its bands are still being worked out. A screen sends a Commit as `Request::Commit`, with that hash and the Inquiries whose line was set, and the driver makes the whole `Commit` of it. The Call goes along where this Commit locks it: `TakeCall` and `MoveCall` tell the driver of it from the Bench on, and every picture has it in `moved`. If the draft has moved on since that picture, so that its hash is another one, nothing goes to the core. `Campaign::prediction` gives the prediction itself, which a test of the `Runner` hands to `supply_band` when the clock asks for it. A script or a test that has the whole of a `Commit` may send it itself, with `Request::Send`. It names the units, the text, the plan, and the design as `Values::written` gives it. If it names `BandHash::NONE` in place of a prediction, the clock waits for no band. So any plan and any design can be fired before the Bench and the bands are built. Three more things only a test does: it reads the whole `log`, not only what somebody has seen of it; it plants trouble with `plant`; and it asks a `World` for the `truth`.

**While the clock stands,** whether the player has paused it or something else has, nothing reaches the core. `Given.chosen` has what waits for the first step after it: the answer at a gate, which `Request::TakeBack` takes back, and an acknowledgment, for which the sounder is silent at once ([Procedures, 3.5 and 4.2](../design/procedures/03-commit-gates.md#35-go-no-go-and-going-past-a-limit)). Only after a loss, when the clock waits for the choice, `Keep` goes through at once and lets it go on ([the Record, 1.2](../design/record/01-the-record.md)).

**A recording** (`helio_driver::campaign::Recording`) is a campaign as its commands. `Campaign::replay` does it again, and the hashes are equal in the same version of the core. The campaign file keeps the same commands ([04](04-saves-and-replay.md)).

**What nobody saw may not show.** `Campaign::with_log` is a copy of a campaign in which another log is what has happened. The World of the copy takes the causes that it keeps from this log too (`Planted::Rows`), and nothing that was worked out from the old one comes along, such as a trace or the last picture. A test writes a log in which another possible cause stands in the place of the hidden one, and compares what `given` says with each (REC-07). The copy is made when the result stands and nothing is chosen yet, and goes on by itself from there. By then each limit that was passed in the test has its closing row, so the worst values stand in the log and nowhere else, and no Inquiry has listed anything. If the copy goes on through `inspect`, the other log may replace only what the inspection doesn't show, and may not put in what it would show ([the Why trace, 4.4](../design/record/04-the-why-trace.md)). For the moments at which the panel and each page come, a test makes one copy for each step and only compares it.

**Examples to build and test against** are two crates that hold no simulation. Their curves are drawn by hand: the shapes are right, the numbers are round, and nobody may measure anything against them.

| Crate | What it has |
|---|---|
| `helio-view-example` | `Recording::{FirstFiring, LostEngine}`: `at(seconds)` gives everything that the Console is given at that time of the firing, `before_the_count` the panel before it. `bench` is the Bench between two firings, `bench_past_a_limit` the same with a design that breaks a line of the sheet. `page_of_the_loss` and `trace_of_the_loss` are the page of the lost engine, with good and with bad sensors |
| `helio-seen-example` | `Recording::{FirstFiring, LostEngine, HardStart}`: `at(seconds)` gives what an eye at the stand sees, for the picture and the sound |

A test may change a recording before it shows it, and usually has to: a case that a document describes with numbers is made from an example with those numbers put in.

## 4. The models by name

A test asks a model by its id, such as `PRP-M5`, and by the names of what goes into it. So a figure from a book can be written down as a check before the crate that has to meet it is begun:

```rust
let asked = Question::of("PRP-M1").with("propellants", "lox-ethanol75").with("mixture_ratio", 1.35).with("chamber_pressure", 4.2e6);
let speed = sim_propulsion::ask(&asked).expect("the document has this case").number("characteristic_velocity");
```

A name that isn't in the table is refused with `UnknownName`, one that is missing with `Missing`. What the model does with its inputs, the [simulation documents](../simulation/README.md) say, and this table only gives them names.

- **The engine** stands for all values of the liquid engine by their ids ([liquid engine](../design/articles/03-liquid-engine.md), sections 3.2 and 3.3), **the tank** for those of the tank ([tank](../design/articles/04-tank.md), sections 4.2 and 4.3). What is left out is the first engine's or the supplied oxygen tank's. With `contents` `ethanol75` it is the supplied alcohol tank's.
- Values may go beyond what the Bench offers, up to the range of the model, so that a real engine can be asked by its values. `throat_diameter` may be replaced by `thrust_vacuum`, and the throat is then solved.
- Numbers are in SI: Pa, N, kg, kg/s, m, rad, rad/s, K, W, kg/mol. Specific impulse is in seconds, sound levels in decibels, light in candela, lux and cd/m². Shares run from 0 to 1. A yes or no is the name `yes` or `no`.
- **The site** is `outside_pressure` (left out: 101,325), `outside_temp` (288.15), `humidity` (0.6 for sound, 0.5 for fog) and `visibility` (20,000).
- **A draw** is `seed` and `count` (left out: 1). With a `count` above 1 an output is the mean, and the same name with `_spread` its standard deviation. A yes or no then comes back as a number, the share of yes.
- `hardware_surprises` is `on` or `off`, left out `off`. Hidden offsets are then all zero, and every start of an engine is like the last ([Prediction](../simulation/15-prediction-and-explanation.md), PRE-M2). `on` needs a draw, or `chance` in FLR-M14. While it is `off`, a model that takes it gives a part its average strength and every life or growth time its median, even with a draw.
- A number in brackets is what holds when the input is left out. Inputs in brackets after "or" stand in for the engine, the tank or the input before them, and what the model finds itself may always be left out.
- *Traces* run over seconds. A profile along the jet or a spectrum is asked one `distance` or one `frequency` at a time.
- A design that doesn't close answers `Impossible` with the id of its reason (sections 3.7, 4.6 and 5.1 of the same documents). In `sim-propulsion` only PRP-M4 and `firing` judge a whole design. Every other model there answers for whatever engine it is given, also one that the Bench would refuse, such as an F-1.
- **PRP-M6 with a `coolant_share` below 1** begins its traces where the wall has settled under full flow, and that share holds from the first moment. Without one they begin cold, at `coolant_inlet_temp`.
- **PRP-M7 lets the shaft pass the speed at which it bursts,** as the table on flame-out in [PRP-M7](../simulation/02-propulsion.md#prp-m7-start-throttle-and-shutdown) does. Only the Bench, and a run with breaking switched off, hold it there.
- **PRP-M8 takes `gas_pressure` and `liquid_depth` for both tanks at once,** each liquid with its own density. The depth counts from the outlet up, and the pump lies `line_length` below the outlet. `liquid_temp`, `liquid_mass`, `line_loss`, `burn_time`, `pull_through_depth` and `gas_share` are the oxygen's, and the fuel keeps the temperature at which the engine is rated. Its `oxygen_inlet` and `fuel_inlet` are those at rated flow, and `settled_pressure_share` is where a starved engine comes to rest.
- **PRP-M17, `tank`,** starts with all its gas at the temperature of the liquid: vapor at its saturation pressure, but no more than `gas_setting`, and pressurant for the rest up to that. `gas_temp` is that of the pressurant that comes in. `adiabatic` means that no heat passes between gas and liquid. `boil_off` is a flow in kg/s.
- **STR-M13 with a tank** loads it from zero to `gas_pressure` (left out: `relief_pressure`) and the weight of a full tank, less one atmosphere, as the tank's sheet does.
- **A draw of a tank** with a `count` is that many new designs with one unit each. So the `_spread` of `true_mass` or `strength_factor` holds the offset of the design and that of the unit together. That of `true_cycles_to_failure` is the unit's alone, because a design has none there.
- **More names than the Bench offers today.** `propellants`: `lox-rp1`, `lox-lh2`, `lox-lch4`, `nto-mmh`, `nto-udmh`, `nto-a50`. `cycle`: `pressure-fed`, `gas-generator`, `electric-pump`, `expander`, `oxygen-rich-staged`, `fuel-rich-staged`, `full-flow`.

### `sim-propulsion`

| Model | What it is | Takes | Gives |
|---|---|---|---|
| PRP-M1 | Hot gas in chamber and nozzle | `propellants`, `mixture_ratio`, `chamber_pressure`, `area_ratio` (left out: chamber only). For the turbine `propellants` is `peroxide`, with `peroxide_strength` | `characteristic_velocity`, `chamber_temperature`, `chamber_molar_mass`, `chamber_gamma_s`, `chamber_heat_capacity`, `chamber_heat_capacity_frozen`, `chamber_sound_speed`, `chamber_viscosity`, `thrust_coefficient_vacuum`, `ideal_impulse_vacuum`, `frozen_over_shifting`, `exit_pressure`, `exit_temperature`, `exit_mach`, `gamma_s_exit`, `exit_molar_mass`; shares by mole at the exit `share_h2o`, `share_co2`, `share_co`, `share_h2`, `share_n2`, `share_o2`, `share_oh`, `share_h`, `share_o`, `share_no`, `share_ch4`; `steam_share` (peroxide, by mass), `outside_table` |
| PRP-M2 | Delivered thrust and specific impulse | the engine, `outside_pressure`, `combustion_efficiency` (left out: by cycle and propellants), `damage_D` (0) | `thrust`, `thrust_vacuum`, `specific_impulse`, `specific_impulse_vacuum`, `total_flow`, `oxygen_flow`, `fuel_flow`, `nozzle_thrust` (without the turbine's exhaust), `throat_diameter`, `exit_diameter`, `exit_pressure`, `exit_mach`, `exit_temperature`, `combustion_efficiency`, `kinetic_efficiency`, `boundary_layer_efficiency`, `divergence_efficiency`, `mixture_ratio_core`, `mixture_ratio_wall`, `wall_layer_share` |
| PRP-M3 | Jet leaving the nozzle wall | the engine, `throttle` (1), `outside_pressure`, `seed` | `flows_full`, `separation_margin`, `separated_area_ratio`, `separated_diameter`, `nozzle_thrust`, `side_force`; *trace* `side_force_direction` |
| PRP-M4 | Size and mass from a drawing | the engine, `boost_pumps` (`none`, `fitted`; left out: `none`), `shafts` (`one`, `two`), or (`turbopump_torque`, in N m, alone) | every figure of the engine's section 3.5 but `sensor_count`; `mass_of_fit`, `turbopump_torque`, `turbopump_mass`, `turbopump_share`, `burst_pressure_ratio`, `burst_speed_ratio` |
| PRP-M5 | Pumps, turbine and power balance | the engine, or any of these in place of what it gives: `oxygen_flow`, `fuel_flow`, `oxygen_pump_pressure`, `fuel_pump_pressure`, `oxygen_inlet`, `fuel_inlet`, `oxygen_density`, `fuel_density`, `oxygen_pump_efficiency`, `fuel_pump_efficiency`, `turbine_flow`, `turbine_temp`, `turbine_efficiency`, `turbine_pressure_ratio`, `turbine_heat_capacity`, `turbine_gamma`; `gas_pressure` for `pressure-fed` | `pump_power`, `oxygen_pump_power`, `fuel_pump_power`, `turbine_power`, `turbine_flow`, `turbine_impulse`, `oxygen_pump_pressure`, `fuel_pump_pressure`, `gas_loss` (share of chamber pressure), `chamber_pressure_ceiling` |
| PRP-M6 | Heat into the wall, and cooling | the engine, `throttle` (1), `wall_temperature` (hot side; left out: solved), `coolant_inlet_temp` (293), `coolant_flow`, `coolant_density`, `coolant_viscosity`, `coolant_share` (share of the coolant still flowing, 1), `duration` for the traces | `heat_flux`, `burnout_flux`, `wall_temperature`, `cold_side_temperature`, `total_heat` (W), `heat_per_coolant` (J/kg), `coolant_temperature`, `coolant_boiling`, `coolant_gap`, `jacket_drop` (Pa), `jacket_friction` (Pa), `wall_needed`, `wall_load`, `wall_holds`; *traces* `throat_wall_temp`, `nozzle_wall_temp` |
| PRP-M7 | Start, throttle, shutdown and flame-out | the engine, `duration`, `throttle` (1), `igniter_delay`, `starter` (`yes`), `step` (0.01), `shutdown_schedule` (`short`, `long`; left out: short in the first 2 s of thrust, long after that, for the peroxide turbine), `turbine_valve` (held at this share; left out: as PRP-M7 says), `oxygen_inlet`, `fuel_inlet` (rated), `lost_pumps` (`none`, `oxygen`, `fuel`, `both`) and `lost_at`, `pump_temp` at the start, `outside_temp`; `hardware_surprises` and a draw, which holds only what differs from one start or shutdown to the next. What stays with one engine comes from PRP-M18 | from the start command `time_to_90`; from the stop command `time_to_half`, `time_to_10`, `time_to_gone` (below 1%); from `lost_at` `time_to_overspeed` (1.2 times rated); `pressure_impulse` and, after the stop command, `shutdown_impulse` (both of pressure, in seconds of full), `settled_pressure_share`, `highest_pressure_share`, `highest_speed_ratio`, `ignition_spike`, `unburned_mass`, `chilldown_time`, `chilldown_oxygen`, `start_no_ignition`, `start_pump`; *traces* `chamber_pc`, `pump_speed`, `oxygen_valve`, `fuel_valve`, `turbine_valve`, `turbine_temp`, `pump_temp` |
| PRP-M8 | Suction, pump speed and running dry | the engine, `outlet_diameter`, `line_length`, `gas_pressure`, `liquid_depth`, `liquid_temp`, `liquid_mass`, `pump_speed` (left out: solved) | `pump_speed`, `oxygen_inlet_needed`, `fuel_inlet_needed`, `oxygen_inlet`, `fuel_inlet`, `oxygen_suction_margin`, `fuel_suction_margin`, `line_loss`, `head_factor`, `settled_pressure_share`, `pull_through_depth`, `gas_share`, `burn_time` |
| PRP-M9 | Slow oscillation with the feed lines | the engine, or (`filling_time`, `combustion_delay`) | `injector_drop_needed` (share of chamber pressure), `chug_limit`, `chug_frequency`, `filling_time`, `combustion_delay` |
| PRP-M10 | Tones across the chamber | the engine, `fuel_jet_speed` (left out: from the injector's drop), `disturbance_tests` (0) | `tone_frequency`, `tone_index`, `instability_rate` (per second) |
| PRP-M11 | Wear, life and vibration | the engine, `starts`, `run_time`, `throttle` (1), `turbine_temp`, `hidden_life` (1) | `damage_D`, `combustion_loss`, `pump_loss`, `vibration` |
| PRP-M17 | Liquids, tanks and gas bottles | `part` says which. `liquid`: `liquid` (`oxygen`, `ethanol75`, `rp1`, `hydrogen`, `methane`, `nitrogen`, `peroxide76`, `peroxide90`, `peroxide98`, `tetroxide`, `hydrazine`, `mmh`, `udmh`, `aerozine50`), `temperature`. `tank`: the tank, or (`volume`, `liquid_surface` in m²), `liquid_mass`, `liquid_temp`, `gas_setting`, `gas_temp`, `pressurant` (`nitrogen`, `helium`), `outflow`, `state` (`under-thrust`, `at-rest`, `adiabatic`), `duration`, `step` (0.02). `bottle`: `volume`, `bottle_pressure`, `bottle_temp`, `gas_flow`, `end_pressure`, `pressurant`, `state` | `liquid`: `density`, `vapor_pressure`, `latent_heat`, `heat_capacity`, `conductivity`, `viscosity` (Pa s), `outside_table`. `tank`: `pressurant_used`, `mass_error`, `energy_error`, `boil_off`; *traces* `gas_pressure`, `level`, `liquid_temp`. `bottle`: `pressurant_used`, `end_temp` |
| PRP-M18 | Hidden offsets of a built engine | `offset` (`specific_impulse`, `combustion_efficiency`, `throat_area`, `heat_transfer`, `tone_index`, `injector_drop`, `pump_efficiency`, `mixture_trim`, `spool_time`, `shutdown_impulse`, `thrust_direction`, `thrust_offset`; and `thrust`, `flow`, `pressure`, `temperature` for the single sensors of a stand, which have only a `stand_bias`), a draw, `hardware_surprises` | `type_offset`, `unit_offset`, `stand_bias` (for `specific_impulse` that of thrust over flow) |
| PRP-M21 | The jet, the deflector and the steam | the engine, `throttle` (1), or one PLUME packet (`propellants`, `nozzle_thrust`, `total_flow`, `exit_pressure`, `exit_mach`, `exit_temperature`, `exit_diameter`, `separated_diameter` (left out: the exit's), `gamma_s_exit`, `exit_molar_mass`, `share_h2o`, `share_co2`, `share_co`, `share_h2`, `share_h`, `soot_share`, `tail_off` (0)); the site, `stream_speed` (0), `gap` (m; left out: 9 exit diameters), `deflector_angle` (0.785), `deluge_flow` (180), `water_share` (share that touches the jet, 0.75), `air_drawn_in` (kg per kg of exhaust; left out: from the jet), `distance` along the axis (m) | `expanded_mach`, `expanded_diameter`, `expanded_speed`, `expanded_temperature`, `cell_length`, `first_spot` (m), `spots`, `spots_in_gap`, `spot_1_brightness` and on (over the clear core), `mach_disk_distance`, `mach_disk_diameter`, `core_length`, `flame_end` (m, without a deflector), `hottest_gas` (K). At `distance`: `axis_pressure`, `axis_temperature`, `axis_speed`, `outline_radius`, `exhaust_share`, `heat_released` (share of the afterburning), `momentum_kept`, `exhaust_kept`. Behind the deflector: `plate_pressure`, `air_drawn_in`, `outflow_temperature`, `outflow_speed`, `outflow_volume` (m³/s), `steam_flow`, `water_heat_ratio` (heat taken up over heat given up) |
| PRP-M22 | Light of the jet and its strike | what PRP-M21 takes, with `throttle` or `total_flow` 0 for valves shut; `soot_share`, `sodium_share` (left out: by propellants), `jet_distance` (m from the exit, for the last four); the eye's `distance` and `angle` from the way the exhaust leaves | `light_jet`, `light_strike`, `light` (cd), `illuminance` (lux at the eye), `luminance` (cd/m²), `brightness_temperature`, `color_x`, `color_y` |
| PRP-M23 | Sound at a listener | the engine, `throttle` (1; chamber pressure over the rated one, 0 for valves shut), or one PLUME packet as for PRP-M21, or (`nozzle_thrust`, `expanded_speed`, `exit_diameter`), `nozzles` (1), `distance`, `angle` from the way the exhaust leaves (left out: the mean of all directions), `deflector_loss` (3.4 dB), `water_loss` (0 dB), the site, `frequency` (middle of a one-third-octave band, Hz), `bunker` (`none`, `glazed`, `open`) | `sound_power_level`, `sound_level`, `sound_pressure` (Pa, 0 when silent), `delay`, `skewness`; for an engine `start_pulse` (Pa), the highest push of PRP-M7's own start to rated pressure, whatever `throttle` is. At `frequency`: `band_power_level`, `direction_gain` (dB), `band_level`, `air_absorption` (dB per m) |
| `firing` | One whole run on the stand | `engine.` and every value of the engine, `oxygen.` and `alcohol.` and every value of that tank (left out: the supplied article); the plan of [a firing](../design/articles/05-a-firing.md), section 5.4: `duration`, `throttle`, `mixture_trim`, `igniter_delay`, `oxygen_load`, `alcohol_load`, `oxygen_pressure`, `alcohol_pressure`; `deluge_flow`, `gap`, `deflector_angle`, the site, `damage_D` before the run (0), `step` (0.01), `seed`, `hardware_surprises` | *Traces* `engine.`, `oxygen.`, `alcohol.` and `stand.` with every channel of these parts (sections 3.9, 4.8 and 5.3), `light`, `steam_flow`, `oxygen_suction_margin` and `fuel_suction_margin` (PRP-M8). They are the truth, without a sensor's bias or noise. Times as in PRP-M7: `time_to_90`, `time_to_half`, `time_to_10`. `pressure_impulse`, `thrust_impulse_after_cutoff` (seconds of full thrust), `highest_light_after_cutoff` (over steady), `highest_chamber_pc`, `highest_pump_speed`, `highest_wall_temp`, `lowest_oxygen_inlet`, `lowest_fuel_inlet`; steady `nozzle_thrust`, `oxygen_flow`, `fuel_flow`; `oxygen.left`, `alcohol.left`, `peroxide_left`, `nitrogen_used`, `damage_D` after the run; the conditions `lowest-thrust`, `highest-thrust`, `mixture`, `longest-run`, `oxygen-inlet`, `fuel-inlet`; `first_limit` (line of the Margin Sheet, or `none`), `first_limit_time` |

### `sim-structure`

| Model | What it is | Takes | Gives |
|---|---|---|---|
| STR-M1 | Properties of a material | `material`, `temperature` (295) | `density`, `stiffness`, `ultimate_strength`, `yield_strength`, `use_limit` (K), `fatigue_strength`, `fatigue_exponent` |
| STR-M2 | Size and skin of a tank | the tank, `liquid_density` (left out: by `contents`), `gas_pressure` (left out: `relief_pressure`), `load_factor` (acceleration over g, 1), `depth` of liquid above the place (left out: the whole `length` of the tank) | `skin_needed`, `barrel_skin`, `dome_skin`, `volume`, `capacity`, `surface_area`, `length`, `dry_mass`, `burst_pressure`, `crush_pressure` |
| STR-M3 | Mass as drawn and as built | the tank, `growth_allowance`, a draw, `hardware_surprises` | `basic_mass`, `predicted_mass`, `true_mass` |
| STR-M6 | Whether a tank bursts or buckles | the tank, `gas_pressure`, `outside_pressure`, `temperature` (that of the skin), `workmanship` (1), a draw, `hardware_surprises` | `rupture_margin`, `yield_margin`, `outside_pressure_margin`, `strength_factor`, `true_burst_pressure`, `true_crush_pressure` |
| STR-M13 | Fatigue from filling and emptying | the tank, `gas_pressure`, or (`material`, `stress`), `detail_factor` (2), `cycles`, a draw, `hardware_surprises` | `cycles_to_failure`, `rated_cycles`, `fatigue_D`, `true_cycles_to_failure` |

### `sim-atmosphere`

| Model | What it is | Takes | Gives |
|---|---|---|---|
| AER-M1 | Air of the Earth by height | `height` (0), `ground_temp` (288.15), `density_offset` of the day (share, 0) | `outside_pressure`, `outside_temp`, `air_density`, `sound_speed` |

### `sim-failure`

| Model | What it is | Takes | Gives |
|---|---|---|---|
| FLR-M1 | Condition of a part | `component`, `use`, `hidden_life`, `warning_share`, `condition_before_failure` (0.7) | `condition`, `failed` |
| FLR-M2 | Use against a hidden life | `shape`, `scale`, or (`share_at_rated_life`, and use then counts in rated lives), `rate` (use per second), for a rate that swings `rate_form` (`smooth`, `steps`), `rate_swing`, `rate_period`, `rate_power`: the rate is then `rate` · [1 + swing · cos(2πt/period)]^power, and for `steps` the bracket is 1 + swing in the first half of each period and 1 − swing in the second. Between two changes of such a rate use is exact, however long `step` is; `duration`, `step`, `hidden_life`, or a draw with `unit`, `mechanism`, `other_mechanism` (numbers from 1) | `scale`, `hidden_life`, `use`, `failed`, `failure_time`, `share_failed` (counted in the draw), `share_expected` (from the formula), `distance_from_weibull` (largest), `correlation` of the two mechanisms |
| FLR-M4 | Load against strength | `rated_strength`, `strength_scatter`, `workmanship` (1), `temperature_factor` (1), `load`, `load_scatter` (0), a draw, `hardware_surprises`; for a crack `toughness`, `stress`, `wall_thickness` | `strength`, `failed`, `share_failed`; `critical_crack`, `leaks` |
| FLR-M5 | Design flaws of a new type | the engine or the tank, `team_factor` (1), a draw, `hardware_surprises`, `distance` from a relative (correlation lengths) | `flaws`, `flaw_1_fault`, `flaw_1_chance`, `flaw_1_kind` (`life`, `trigger`), `flaw_1_shows` (`component-stand`, `static-fire`, `flight`) and on, `share_in_common` |
| FLR-M6 | Defects from work, and finding them | `quality_level` (`A` to `D`), `vehicles` (1; 200 components of a spacecraft or a base count as one), `method` (`visual`, `dye-penetrant`, `ultrasonic`, `x-ray`, `proof-load`, `acceptance-test`, `static-fire`), `flaw_size` (m), a draw, `hardware_surprises` | `defects`, `workmanship`, `share_found` |
| FLR-M8 | How a fault grows and spreads | `fault` (`F01` and on), `chain_time` (time to safe the engine, 0.35), `fragment_energy`, `fragment_width`, a draw, `hardware_surprises` | `growth_time`, `share_contained`, `pierced_steel` (m) |
| FLR-M9 | Explosion and fireball | `propellants`, `propellant_mass`, `meeting` (`in-flight`, `on-pad`, `launch-siting`, `stand-siting`), `distance`, `outside_pressure` | `tnt_mass`, `overpressure`, `arrival_time`, `fireball_diameter`, `fireball_time` |
| FLR-M12 | What the sensors of a channel read | `true_value`, `sensors` (1 to 3), `sensor_spread`, `sensor_fault` of sensor 1 (`reversed`, `wrong-unit`, `bias` and `drifting`, both 10 spreads off, `silent`; left out: none. One that is stuck would need a past), `limit`, a draw | `reading_1` and on, `channel_reads`, `valid`, `votes` over the limit |
| FLR-M13 | Which channels a fault moves | `fault`, `channel` (sections 3.9 and 4.8 of the articles) | `signature` (change at full size, in the channel's unit), `moves` |
| FLR-M14 | Hidden limits redrawn on a change | `shape`, `scale`, `exposure` (use so far), `chance` (the unit's own number, 0 to 1), `hardware_surprises` | `hidden_life`, `redrawn_limit` |

### `helio-belief`

| Model | What it is | Takes | Gives |
|---|---|---|---|
| PRE-M1 | What a relative tells about a type | `distance` (correlation lengths), or two engines by `first.` and `second.` before each value; `reading_error`, a draw. For a chain: `block_1_a`, `block_1_b` (place in two variables), `block_1_reading` and on, `next_a`, `next_b`, `type_spread` (1), `setup_spread`, `repeat_noise` | `distance`, `correlation`, `coverage`; `mean`, `spread` of the next block |
| PRE-M2 | Starting spreads by technology status | `parameter`, `status` (`flown`, `ground-tested`, `studied`, `speculative`). The parameters, in the order of the table there: `thrust`, `specific_impulse`, `altitude_part`, `dry_mass`, `drag_coefficient`, `shield_conductivity`, `strength`, `heat_transfer`, `tone_index`, `injector_drop`, `pump_efficiency`, `mixture_trim`, `spool_time`, `shutdown_impulse`, `burn_rate`, `thrust_direction`, `thrust_offset`, `buckling_load`, `wear_rate`. For `dry_mass` also `allowance` (0 for an engine, 0.05, 0.1, 0.15), for `buckling_load` `skin` (`plain`, `stiffened`) | `type_spread`, `unit_spread`. They are shares, but an angle for `thrust_direction` and a length for `thrust_offset` |
| PRE-M3 | Learning from readings, firings and looks | `type_spread`, `unit_spread`, `setup_spread`, `repeat_noise`, `repeats`, `units` (1). For wear: `look` (`in-place`, `taken-apart`), `looks`, `hidden_share_spread` (part no look in place sees), `look_error`, `firing_1_damage` and on, `condition_distance`, a draw | `spread_this_unit`, `spread_next_unit`. For wear: `believed_damage_D`, `share_with_finding`, `coverage_with_finding`, `coverage`, `coverage_next_unit` |
| PRE-M4 | The predicted band of a firing | what `firing` takes, `quantity` (a name that `firing` gives), `at` (for a channel: the second of its trace that is asked for), `method` (`chosen-points`, `even-spread`, `random`), `count`, `seed`. For several from the same runs `quantity_1`, `at_1` and on, in PRE-M4 alone | `center`, `half_width`, `spread`, `runs`; for a channel without `at` *traces* `center`, `half_width`. For several `center_1`, `half_width_1`, `spread_1` and on |
| PRE-M5 | A band by phase of the run | what PRE-M4 takes, `phase` (`start`, `steady`, `shutdown`), `fraction` of it | `center`, `half_width`, `event_time`, `event_window` |
| PRE-M6 | Whether runs stay inside the band | what PRE-M4 takes, `sister_unit` (`yes`, `no`), a draw of true firings | `band_factor`, `drawn_low`, `drawn_high`, `moment_low`, `moment_high`, `share_inside`, `certified` |
| PRE-M7 | Quick answer to an edit | what PRE-M4 takes, `change_of` (a value), `change` (share) | `linear_center`, `half_width`, `group_share` by `group` |
| PRE-M8 | The band during a run | what PRE-M4 takes, `reading_of` (a channel), `reading`, `reading_time`, `reading_noise` | `center`, `half_width`, `gap` (reading less center, in half widths), `gap_event` |
| PRE-M9 | How new the plan's conditions are | the conditions as `firing` gives them and `site`; those already met as `point_1.lowest-thrust` and on | `novelty`, `inside`, `newest_condition` |

### What has no door here

- **Cases of a rocket in flight** (PRE-V4, PRE-V5, PRE-V7, PRE-V9 and PRE-V16) wait for The Seat. PRE-V25, BEN-12, PRE-V19 and REC-15 ask the same of a firing, and PRE-M4, M6 and M7 are their doors here ([Prediction, section 7](../simulation/15-prediction-and-explanation.md)).
- **PRE-V13 to PRE-V15** ask about the log. The bytes of a row come from `helio_save::{event_row, link_row}`, and random logs, accidents and rules for a failure go through `helio_belief_why::{walk, fly_again}`.
- **PRE-V19, PRE-V20 and FIR-V15, row 2**, are whole campaigns (section 3).
- **FIR-V1, row 2**, needs a combustion file for 95% alcohol, **PRP-V28** in part a solid motor, and **THP-V26** a model of frost. None of them comes with the Stand.
- **The combustion files and the formulas of the jet** (PRP-V1, V2, V24, V32, V34 and FIR-V3) are judged against `oracles/stand` and the flow solution in `docs/simulation/checks/check_02_propulsion.py`. A test takes the solution's numbers from there and asks PRP-M21 for the formula's.
- **The table along the axis in FIR-V9** comes from the flow solution behind the jet that is drawn, before air mixes with it: `helio_render_plume::inviscid::march`, with a `Plume` of `helio-packets` and `Wear::NONE`. The `Plume` needs its `mass_flow`, because without one there is no jet. The drawn jet itself takes `Wear::JET`, which wears the pattern down. The first cell of each `Slice` is the one on the axis. A `Gas` has no temperature of its own: that is pressure over density and the `Plume`'s gas constant.

## 5. The sentences by key

The simulation and both views never hold a finished sentence. They hold a `Phrase`: the key of a sentence in the text pack and what goes into its places. `Texts::say` puts it into words, in the player's language and units. So a test of the core compares keys and numbers, and one of the texts compares words, and a better wording breaks only the second.

Keys are made of an id that a document has already, behind the name of a group:

| Key | Says | The words are in |
|---|---|---|
| `trace.<type>.<word or quantity>` | An event on a Why trace, by its type and its detail, such as `trace.ran-out.dry` | [the Why trace](../design/record/04-the-why-trace.md) |
| `failure.<mechanism>` | What broke and how | [the log](../design/record/03-the-log.md) |
| `moments.<id>`, `mark.<id>`, `action.<id>`, `order.<id>` | The first sign, the Last Good Moment and the time to act, the marks on a trace, what one could have done, the orders of a test | [the Why trace](../design/record/04-the-why-trace.md) |
| `worth.<id>` | What a cause was worth, after the test was flown again without it | [the Why trace](../design/record/04-the-why-trace.md) |
| `inquiry.<id>` | What isn't known and what would close it | [the Inquiry](../design/record/05-the-inquiry.md) |
| `heritage.<id>`, `reached.<id>`, `lesson.<id>` | What is proven, what a test has reached for the first time, what it taught | [Heritage](../design/record/06-heritage.md) |
| `call.<quantity>` | A Call beside what was measured | [the Call](../design/record/02-the-call.md) |
| `count.<id>`, `gate.<id>`, `limit.<id>` | The panel of the starting Commit, a gate and its rows | [Commit Gates](../design/procedures/03-commit-gates.md) |
| `channel.<address>`, `face.<address>` | The name of a channel in full, and as it stands on a face: `channel.oxygen.level` says "Oxygen level" and `face.oxygen.level` says "Level". The pack has both for every channel of the supplied assembly. A face, a line and the title row of a bank ([5.9](../design/procedures/05-the-console.md)) take the short one, since their bank says which part it is. A strip, a gate's row, a selected instrument and a `Said::Channel` take the full one. It names the tank, such as "Vent of the oxygen tank", and no two channels have the same | [the Console, 5.5](../design/procedures/05-the-console.md), [conditions and their rows](../design/procedures/06-checks-and-open-points.md#62-twelve-conditions-and-their-rows) |
| `steps.<id>`, `result.<id>`, `choice.<id>`, `alert.<id>`, `annunciator.<id>`, `clock.<id>` | A running test, its result, what may be chosen after it, what is lit, why the clock waits | [running a test](../design/procedures/04-running-a-test.md) |
| `refused.<id>` | Why an order had no effect, by the id of `helio_command::Refusal` | [every sentence](../design/procedures/07-every-sentence.md) |
| `loop.<id>` | A line said on the loop | [the static fire](../design/procedures/02-the-static-fire.md) |
| `given.<name>` | The name of a line of the plan, by the name in the text, such as `given.duration` | [a firing, 5.4](../design/articles/05-a-firing.md#54-the-plan) |
| `line.<id>`, `plan.<id>`, `test.head` | A line of the Margin Sheet, a value of the plan, the head of a test's page | [the Bench](../design/articles/02-the-bench.md), [the Record](../design/record/01-the-record.md) |
| `text.<id of a Procedure>` | Its name | The header of its text |
| `value.<family>.<value>`, `channel.<family>.<channel>` | The name of a value or a channel, such as `value.base.tank.barrel_length`. A work of a Site, such as `base.test-stand`, counts as a family here | The columns "Shown as" of [the engine](../design/articles/03-liquid-engine.md), [the tank](../design/articles/04-tank.md) and [the stand](../design/articles/05-a-firing.md) |
| `face.<family>.<channel>` | The same name, short enough for a face of the Console, such as `face.base.tank.vent` | [the Console, 5.5](../design/procedures/05-the-console.md) |
| `with.<family>.<value>` | A design with this value, such as "a wall of {value}" | [Articles, 1.8](../design/articles/01-articles.md#18-controls-readings-and-power) |
| `do.<family>.<channel>.<state>`, `done.<family>.<channel>.<state>` | The order to a control and what was done with it. A setting has no state, so its keys end with the channel and the sentence has the place `value`. The key of an act under a guard ends with the channel too | The same section |

**The sentence of a Call** has the places `called`, `measured` and `gap`, and a number in them is a `Said::Quantity`, also when it is a time. A pressure and a time have one decimal there ([the Call, 2.4](../design/record/02-the-call.md#24-what-is-shown-afterward)). In every sentence `{+gap}` puts a sign before the number and `{gap}` doesn't, the minus is "−", and a number that is shown as 0 has no sign.

Names inside a sentence, such as a part, a metal or a line of the sheet, are ids too (`Said::Name`), and their words stand beside the sentences. Only what the player typed stays as it is (`Said::Text`).

## 6. The program `helio` at the Stand

Tests call the functions above. The program is for what only a program can show, for people, and for agents that play. It talks as the [probe's page](../../conformance/ground/README.md#how-a-program-talks) says: lines of JSON, one answer for each request, and the exit codes of [07](07-testing-and-build.md), section 4.

| Command | Built by | What it does |
|---|---|---|
| `helio content check FOLDER…` | `stand/wiring` | Reads the packs. For each problem a line with `file`, `line`, `field` and `why`, and then exit code 1 |
| `helio procedure check FILE --on ID` | `stand/wiring` | Checks a text against a vehicle or a stand of the content by its id. For each problem a line with `line`, `id` and `about`, and then exit code 1 |
| `helio drive the-stand [--seed N]` | `stand/wiring` | A new campaign on its first day. The requests are below |
| `helio replay FILE` | `stand/game` | Does a recording again. A line with `clock`, `hash` and `same`, and exit code 1 if the hash isn't the one in the file |

| Request of `helio drive the-stand` | Answer | Meaning |
|---|---|---|
| `{"do":"commands"}` | `{"commands":{"order":["channel","to"],…}}` | Every kind of command and its keys, made from the program's own list and not written by hand (ARC-07) |
| `{"do":"send","command":"order","channel":"stand.deluge","to":"open"}` | `{"clock":T}` | One command for the next step. Its name is that of `helio_command::Command` in small letters with hyphens, and its keys are those of the type. A value is a number in SI units or a name, an object is its number, a hash is text |
| `{"do":"advance","until":T}` | `{"clock":T}` | As for the probe, but it stops where the core stops, and then the answer has `"stopped"` with the `object` and the time `at` of what lies ahead |
| `{"do":"read","channel":"engine.chamber_pc"}` | `{"center":x,"band":[a,b]}` | What the Console shows on it now. `null` for a channel that has no valid reading |
| `{"do":"events"}`, `{"do":"hash"}` | As for the probe | Every event with its type, object, quantity and value; the hash of the World |
