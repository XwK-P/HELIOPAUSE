//! PAC-17 and PAC-20: where everything on the Console stands.

use std::collections::BTreeSet;

use conformance_register::{report, smallest};
use conformance_stand_console::console::{changes, listed, made, steps, supplied};
use conformance_stand_console::dice::Dice;
use helio_shape::console::{BankOf, Cells, Change, ChannelAnchor, Closer, ConsoleDef, ConsoleOf, ConsoleRules, Face, Spot, layout_console};
use helio_ui::draw;

/// The steps of 5.6, as this crate works them out, against the script that comes with the document. It says nothing about the
/// game, so it has no row in the register.
#[test]
fn the_steps_give_what_the_script_lists() {
    for listed in listed::all() {
        let stands = steps::stands(&supplied::article(listed.sensors), &supplied::rules(supplied::SIZES[listed.size], 3));
        for spot in stands.places.keys().chain(listed.places.keys()) {
            let [ours, theirs] = [&stands.places, &listed.places].map(|places| places.get(spot));
            if ours != theirs {
                panic!("{:?}, size {}: {spot:?} is at {ours:?} by the steps and at {theirs:?} by the script", listed.sensors, listed.size);
            }
        }
    }
    let of = supplied::without_rows(supplied::article(supplied::Sensors::Supplied), "engine");
    let rows = steps::rows(&of, of.banks.iter().find(|bank| bank.id == "engine").expect("there is an engine"));
    let shown = rows.iter().map(|row| row.iter().filter(|channel| steps::is_shown(&of, channel)).map(|channel| channel.address.as_str()).collect::<Vec<_>>());
    if !shown.eq(ROWS_OF_THE_ENGINE) {
        panic!("by the steps the engine without [console] has the rows {rows:?}");
    }
}

/// How many things stand in another place, are missing, stand there without a reason or stand there twice.
pub fn unlike(def: &ConsoleDef, wanted: impl Fn(&Spot) -> Option<Cells>, all: impl Iterator<Item = Spot>) -> usize {
    let spots: BTreeSet<Spot> = def.places.iter().map(|(spot, _)| spot.clone()).collect();
    let twice = def.places.len() - spots.len();
    twice + spots.into_iter().chain(all).collect::<BTreeSet<_>>().iter().filter(|spot| def.place(spot) != wanted(spot)).count()
}

pub fn unlike_the_steps(of: &ConsoleOf, rules: &ConsoleRules) -> usize {
    let stands = steps::stands(of, rules);
    unlike(&layout_console(of, rules), |spot| stands.places.get(spot).copied(), stands.places.keys().cloned())
}

fn cells(at: &Cells) -> BTreeSet<[u32; 2]> {
    (at.left..at.left + at.width).flat_map(|x| (at.top..at.top + at.height).map(move |y| [x, y])).collect()
}

/// The 72 layouts of PAC-17.
fn cases() -> impl Iterator<Item = (ConsoleOf, ConsoleRules)> {
    supplied::SENSORS.into_iter().flat_map(|sensors| {
        [1, 3, 12].into_iter().flat_map(move |limits| supplied::SIZES.map(|size| (supplied::article(sensors), supplied::rules(size, limits))))
    })
}

/// One row for each size of 5.1, over the three articles.
#[test]
fn the_places_of_the_script() {
    let mut differ = [0; 8];
    for listed in listed::all() {
        let def = layout_console(&supplied::article(listed.sensors), &supplied::rules(supplied::SIZES[listed.size], 3));
        differ[listed.size] += unlike(&def, |spot| listed.places.get(spot).copied(), listed.places.keys().cloned());
    }
    let [a, b, c, d, e, f, g, h] = differ.map(|n| n as f64);
    report("PAC-17", "1920 × 1080, text 0.75: places unlike the script's", a);
    report("PAC-17", "1920 × 1080, text 1: places unlike the script's", b);
    report("PAC-17", "1920 × 1080, text 1.5: places unlike the script's", c);
    report("PAC-17", "1920 × 1080, text 2: places unlike the script's", d);
    report("PAC-17", "1280 × 720, text 1: places unlike the script's", e);
    report("PAC-17", "1280 × 720, text 2: places unlike the script's", f);
    report("PAC-17", "1280 × 800, text 2: places unlike the script's", g);
    report("PAC-17", "1280 × 1080, text 2: places unlike the script's", h);
}

#[test]
fn gates_of_one_and_of_twelve_limits() {
    let places = |limits: u32| cases().filter(|(_, rules)| rules.gate_limits == limits).map(|(of, rules)| unlike_the_steps(&of, &rules)).sum::<usize>() as f64;
    report("PAC-17", "a gate of 1 limit: places unlike those of the steps", places(1));
    report("PAC-17", "a gate of 12 limits: places unlike those of the steps", places(12));
}

/// In the 72 layouts either no bank is folded or nearly all of them are. In these every step has something to do.
#[test]
fn articles_and_windows_by_chance() {
    let cases = made::cases(17, 200);
    let differ: usize = cases.iter().map(|(of, rules, _)| unlike_the_steps(of, rules)).sum();
    report("PAC-17", "200 articles and windows by chance: places unlike those of the steps", differ as f64);
}

/// What the layout says about itself: the cell, the cells of the window, what is folded, whether it is one list, and whether the
/// text could be no larger.
#[test]
fn what_it_says_of_itself() {
    let wrong = |(of, rules): (ConsoleOf, ConsoleRules)| {
        let (def, stands) = (layout_console(&of, &rules), steps::stands(&of, &rules));
        let folded: BTreeSet<String> = def.folded.iter().cloned().collect();
        [
            // The last digits of a sum in 64 bits don't count.
            def.cell as f32 != stands.cell as f32,
            def.cells != stands.cells,
            folded != stands.folded,
            def.one_list != stands.one_list,
            def.text_held_back != stands.text_held_back,
            !def.without_instrument.is_empty(),
        ]
        .into_iter()
        .filter(|wrong| *wrong)
        .count()
    };
    let by_chance = made::cases(18, 200).into_iter().map(|(of, rules, _)| (of, rules));
    report("PAC-17", "what it says of itself that isn't so", cases().chain(by_chance).map(wrong).sum::<usize>() as f64);
}

/// Without the steps of 5.6: only what the player would miss.
#[test]
fn everything_is_there_and_nothing_overlaps() {
    let (mut missing, mut outside, mut over, mut steps_have) = (0, 0, 0, Vec::new());
    for (of, rules) in cases() {
        let def = layout_console(&of, &rules);
        let [across, down] = def.cells;
        let always = of.channels.iter().filter(|channel| channel.critical || channel.face == Face::Guarded);
        missing += always.filter(|channel| def.place(&Spot::Face(channel.address.clone())).is_none()).count(); // not a limit: counts those without a place
        let window = cells(&Cells { left: 0, top: 0, width: across, height: down });
        outside += def.places.iter().filter(|(_, at)| cells(at).is_empty() || !cells(at).is_subset(&window)).count();
        // The controls of a title stand in its row.
        let in_a_title = |spot: &Spot| matches!(spot, Spot::Fold(..) | Spot::Gauge(..));
        let [titles, rest]: [Vec<&(Spot, Cells)>; 2] = [true, false].map(|which| def.places.iter().filter(|(spot, _)| in_a_title(spot) == which).collect());
        let covers = |all: &[&(Spot, Cells)]| {
            let mut taken = BTreeSet::new();
            all.iter().filter(|(_, at)| cells(at).into_iter().filter(|cell| !taken.insert(*cell)).count() != 0).count()
        };
        over += covers(&titles) + covers(&rest);
        // "Stop the test" stands in the last row of this panel.
        steps_have.push(def.place(&Spot::Steps).map_or(f64::NAN, |at| f64::from(at.height)));
    }
    report("PAC-17", "guarded controls and channels always there that have no place, in all 72", missing as f64);
    report("PAC-17", "things that aren't inside the window, in all 72", outside as f64);
    report("PAC-17", "things that stand over another, in all 72", over as f64);
    report("PAC-17", "fewest rows of the panel of the steps, in all 72", smallest(steps_have));
}

/// 5.5, at 28 pixels a cell and capitals 12 pixels high: 4 pixels before the name and 4 behind it, and 8 between name and figure.
#[test]
fn names_fit_their_faces() {
    let lettering = draw::Face::default();
    let wide = |words: &str| lettering.line(words, 12.0).place.width;
    let mut least = Vec::new();
    for (of, rules) in cases() {
        let def = layout_console(&of, &rules);
        for (spot, at) in &def.places {
            let (address, name) = match spot {
                Spot::Face(address) => (address, supplied::on_its_face(address).0),
                Spot::Annunciator(address) => (address, supplied::on_its_annunciator(address)),
                _ => continue,
            };
            let channel = of.channels.iter().find(|channel| channel.address == *address).expect("a face is of a channel");
            let figure = supplied::on_its_face(address).1;
            let beside = match (spot, at.height, channel.face) {
                (Spot::Annunciator(_), ..) => 0.0,
                // 5.5, a line: the figure of a reading may be "no reading", and what a hand needs is in whole cells.
                (_, 1, Face::Setting) => 8.0 + wide(figure) + 3.0 * 28.0,
                (_, 1, Face::Switch) => 8.0 + 5.0 * 28.0 - 4.0,
                (_, 1, Face::Guarded) => 8.0 + 4.0 * 28.0 - 4.0,
                (_, 1, _) => 8.0 + wide("no reading"),
                (_, _, Face::Setting) => 8.0 + wide(figure),
                _ => 0.0,
            };
            least.push(f64::from(at.width) * 28.0 - (4.0 + wide(name) + beside + 4.0));
        }
    }
    report("PAC-17", "least room left beside a name on its face or annunciator", smallest(least));
}

/// The rows of the supplied engine without its `[console]`, as `check_procedures.py` lists them.
const ROWS_OF_THE_ENGINE: [&[&str]; 5] = [
    &["engine.start", "engine.shutdown", "engine.throttle", "engine.mixture_trim", "engine.igniter_delay"],
    &["engine.chamber_pc", "engine.oxygen_flow", "engine.fuel_flow", "engine.pump_speed", "oxygen.feed_valve"],
    &["engine.oxygen_inlet", "alcohol.feed_valve", "engine.fuel_inlet", "engine.turbine_temp", "engine.throat_wall_temp"],
    &["engine.coolant_temp", "engine.pump_temp", "engine.vibration", "engine.peroxide_level", "engine.oxygen_valve"],
    &["engine.fuel_valve", "engine.turbine_valve"],
];

#[test]
fn the_engine_without_rows() {
    let of = supplied::without_rows(supplied::article(supplied::Sensors::Supplied), "engine");
    let rules = supplied::rules(supplied::SIZES[0], 3);
    let def = layout_console(&of, &rules);
    let title = def.place(&Spot::Title("engine".into(), 0)).expect("the engine has a title");
    let faces: Vec<Cells> = ROWS_OF_THE_ENGINE.concat().iter().filter_map(|address| def.place(&Spot::Face((*address).into()))).collect();
    let bottom = faces.iter().map(|at| at.top + at.height).max().map_or(f64::NAN, |bottom| f64::from(bottom - title.top)); // not a limit: the bank ends with its lowest face
    report("PAC-20", "the engine without [console]: width of its bank", f64::from(title.width));
    report("PAC-20", "the engine without [console]: height of its bank", bottom);
    report("PAC-20", "the engine without [console]: places unlike those of the steps", unlike_the_steps(&of, &rules) as f64);
}

#[test]
fn a_family_of_forty_channels() {
    let rules = supplied::rules(supplied::SIZES[0], 1);
    let mut dice = Dice::new(20);
    let made: Vec<ConsoleOf> = (0..20).map(|_| made::alone(&mut dice)).collect();
    let places = |all: &[ConsoleOf]| all.iter().map(|of| unlike_the_steps(of, &rules)).sum::<usize>() as f64;
    report("PAC-20", "20 families of 40 channels without [console]: places unlike those of the steps", places(&made));
    let named: Vec<ConsoleOf> = made.into_iter().map(|of| made::five_in_a_row(of, &mut dice)).collect();
    report("PAC-20", "20 families of 40 channels with 5 in a row: places unlike those of the steps", places(&named));
}

/// Either everything but what a player steps closer to, or how many cells the space for it has.
fn stays(spot: &Spot) -> bool {
    matches!(spot, Spot::Top | Spot::Captions | Spot::Gate | Spot::Steps | Spot::Annunciator(_))
}

/// What stands as always and the space beside it.
struct Whole(steps::Stands);

impl Whole {
    fn space(&self) -> Cells {
        let [steps, gate] = [Spot::Steps, Spot::Gate].map(|panel| self.0.places[&panel]);
        Cells { left: 0, top: steps.top, width: steps.left, height: gate.top + gate.height - steps.top }
    }

    fn moved(&self, def: &ConsoleDef) -> usize {
        self.0.places.iter().filter(|(spot, at)| stays(spot) && def.place(spot) != Some(**at)).count()
    }
}

/// What isn't as 5.6 has it, one step closer to a bank that has room for all of these channels.
fn wrong_in_a_bank(of: &ConsoleOf, rules: &ConsoleRules, whole: &Whole, bank: &BankOf, channels: &[&ChannelAnchor]) -> usize {
    let space = whole.space();
    let def = layout_console(of, &ConsoleRules { closer: Closer::Bank(bank.id.clone()), ..rules.clone() });
    let mut free = cells(&Cells { top: space.top + 1, height: space.height - 1, ..space });
    let mut is_wrong = |address: &String, size: [u32; 2]| {
        let Some(at) = def.place(&Spot::Face(address.clone())) else { return true };
        let taken_or_outside = cells(&at).iter().filter(|cell| !free.remove(*cell)).count() != 0;
        taken_or_outside || [at.width, at.height] != size
    };
    let mut wrong = whole.moved(&def) + channels.iter().filter(|channel| is_wrong(&channel.address, steps::size(channel))).count();
    // Its guarded controls stand under the title in a row of their own.
    let in_the_row = |channel: &ChannelAnchor| def.place(&Spot::Face(channel.address.clone())).is_some_and(|at| at.top == space.top + 1);
    let a_guard = channels.iter().any(|channel| channel.face == Face::Guarded);
    wrong += channels.iter().filter(|channel| a_guard && in_the_row(channel) != (channel.face == Face::Guarded)).count();
    // And nothing else has a place there.
    let is_of_another = |spot: &Spot| match spot {
        Spot::Face(address) => !channels.iter().any(|channel| channel.address == *address),
        Spot::Title(id, _) | Spot::Fold(id, _) | Spot::Gauge(id, _) => *id != bank.id,
        Spot::Strip(_) => true,
        _ => false,
    };
    wrong + def.places.iter().filter(|(spot, _)| is_of_another(spot)).count() + usize::from(def.place(&Spot::Title(bank.id.clone(), 0)).is_none())
}

/// The same two steps closer, to a reading.
fn wrong_beside_an_instrument(of: &ConsoleOf, rules: &ConsoleRules, whole: &Whole, channel: &ChannelAnchor) -> usize {
    let space = whole.space();
    let def = layout_console(of, &ConsoleRules { closer: Closer::Instrument(channel.address.clone()), ..rules.clone() });
    let [width, height] = steps::size(channel);
    let face = Cells { width, height, ..space };
    let strip = Cells { top: space.top + height, height: space.height - height - 3, ..space };
    let is_its_own = |spot: &Spot| matches!(spot, Spot::Face(address) | Spot::Strip(address) if *address == channel.address);
    let others = def.places.iter().filter(|(spot, _)| !stays(spot) && !is_its_own(spot)).count();
    let places = [def.place(&Spot::Face(channel.address.clone())) != Some(face), def.place(&Spot::Strip(channel.address.clone())) != Some(strip)];
    whole.moved(&def) + others + places.into_iter().filter(|wrong| *wrong).count()
}

/// The last paragraphs of 5.6. In these windows every bank has room for all of its readings: 68 cells across, where each row fits as
/// it is, then 45, where one is first put into columns, and 30, where one is broken too.
///
/// The article has all sensors, or those that come with it, or all of them after the player has put readings away and moved two
/// instruments to another bank. A bank alone shows every reading that has a sensor, put away or not, and what was moved to it.
#[test]
fn one_and_two_steps_closer() {
    let most = supplied::article(supplied::Sensors::Most);
    let mut changed = most.clone();
    let put = |channel: &str, bank: &str| Change::Move { what: Spot::Face(channel.into()), bank: bank.into(), row: 1, place: 1 };
    let away = |channel: &str| Change::Away(Spot::Face(channel.into()), true);
    let all = [away("engine.vibration"), put("oxygen.liquid_temp", "alcohol"), away("alcohol.vent_position"), put("engine.igniter_delay", "stand")];
    all.iter().for_each(|asked| changed.changes = changes::with(&changed, asked));
    let (mut banks, mut instruments) = (0, 0);
    for of in [most, supplied::article(supplied::Sensors::Supplied), changed] {
        for size in [supplied::SIZES[1], supplied::SIZES[2], ([1280.0, 1400.0], 2.0)] {
            let rules = supplied::rules(size, 3);
            let whole = Whole(steps::stands(&of, &rules));
            let is_there = |channel: &&&ChannelAnchor| steps::is_control(channel) || channel.fitted;
            for (bank, rows) in of.banks.iter().zip(steps::rearranged(&of)) {
                let channels: Vec<&ChannelAnchor> = rows.concat().iter().filter(is_there).copied().collect();
                banks += wrong_in_a_bank(&of, &rules, &whole, bank, &channels);
            }
            let readings = of.channels.iter().filter(|channel| !steps::is_control(channel) && channel.fitted);
            instruments += readings.map(|channel| wrong_beside_an_instrument(&of, &rules, &whole, channel)).sum::<usize>();
        }
    }
    report("PAC-17", "one step closer: things in a bank alone that aren't as 5.6 has them", banks as f64);
    report("PAC-17", "two steps closer: things beside an instrument alone that aren't as 5.6 has them", instruments as f64);
}
