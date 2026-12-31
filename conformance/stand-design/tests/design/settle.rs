//! CON-24: what `settle` promises, at the defaults and at 1,000 seeded random drafts of an engine, of a tank and of the three together.

use std::cmp::Ordering;

use conformance_register::{largest, report, smallest};
use conformance_stand_design::MM;
use conformance_stand_design::article::{self, ALCOHOL, Change, ENGINE, OXYGEN, PARTS, Set, TANK, Worked, content, family, range, set, supplied, work_out};
use conformance_stand_design::draw::{Random, draft, each, misplaced};
use conformance_stand_design::result::{figure, value};
use helio_content::{Block, Chosen, Draft, DraftPart, OpenPart, Solve, Values};
use helio_design::Reason;

const DRAFTS: u64 = 1000;
/// Where a design doesn't close, another one is drawn. Most do close near the supplied values.
const DRAWS: usize = 40;

/// Which part a draft is of, and what it starts from.
type Kind = (&'static str, &'static [Change]);

const ENGINES: Kind = (ENGINE, &[]);

/// Every other tank is one for alcohol. The names are drawn, so this only sets what the numbers are near to.
fn tank_kind(n: u64) -> Kind {
    (TANK, if n.is_multiple_of(2) { &OXYGEN } else { &ALCOHOL })
}

fn settle(draft: &Draft) -> Result<Values, Vec<Reason>> {
    helio_design::settle(content(), draft)
}

fn ids(reasons: &[Reason]) -> Vec<&str> {
    reasons.iter().map(|reason| reason.id.as_str()).collect()
}

/// A settled part as if a person had typed all of it.
fn typed(block: &Block) -> OpenPart {
    OpenPart { family: block.family.clone(), values: block.values.clone(), sensors: block.sensors.clone(), ..OpenPart::default() }
}

fn only(values: &Values) -> &Block {
    values.part("").expect("a part alone has the empty name")
}

/// What went wrong with one draft.
#[derive(Default)]
struct Odd {
    /// A second `settle` changes it, or refuses it, also when the part has become a block.
    moved: usize,
    misplaced: usize,
    /// A value or a number of sensors that was typed comes back as another one.
    retyped: usize,
    /// As text it comes back with other bits or another hash.
    rewritten: usize,
    /// `settle` refuses it, with these reasons, though it isn't its place to: only a wall that it has to size can keep these from settling.
    refused: Vec<String>,
}

/// The numbers that a family sizes by itself, each with the reason where none is enough.
const WALLS: [(&str, &str); 3] = [("wall_thickness", "no-wall-holds"), ("barrel_skin", "no-skin-holds"), ("dome_skin", "no-skin-holds")];

fn look_at(part: &OpenPart) -> Odd {
    // A skin that nobody typed is sized too.
    let known = |reason: &&str| {
        WALLS
            .iter()
            .any(|(wall, its)| its == reason && !part.values.contains_key(*wall) && family(&part.family).parameters.iter().any(|value| value.name == *wall))
    };
    let values = match settle(&article::alone(part.clone())) {
        Ok(values) => values,
        Err(reasons) => return Odd { refused: ids(&reasons).into_iter().filter(|reason| !known(reason)).map(str::to_owned).collect(), ..Odd::default() },
    };
    let block = only(&values);
    let family = family(&block.family);
    let again = settle(&article::alone(typed(block)));
    let built = settle(&Draft { parts: vec![(String::new(), DraftPart::Built(block.clone()))], ..Draft::default() });
    let text = block.written(family);
    let read = helio_content_load::block(&text, "a draft of CON-24", content());
    let same = read.is_ok_and(|read| read == *block && read.hash(family) == block.hash(family) && read.written(family) == text);
    Odd {
        moved: [again, built].iter().filter(|again| again.as_ref().ok() != Some(&values)).count(), // not a limit: a second settle that refuses counts as a change
        misplaced: misplaced(&block.family, &block.values).len(),
        retyped: part.values.iter().filter(|(name, typed)| block.values.get(*name) != Some(typed)).count()
            + part.sensors.iter().filter(|(channel, typed)| block.sensors.get(*channel) != Some(typed)).count(),
        rewritten: usize::from(!same),
        refused: vec![],
    }
}

/// The supplied part first, then drafts of which every other one may have any value that is offered.
fn drawn(kind: Kind, n: u64) -> OpenPart {
    if n == 0 { article::part(kind.0, kind.1) } else { draft(&mut Random::new(n), kind.0, kind.1, n % 2 == 1) }
}

fn sum(all: &[Odd], of: fn(&Odd) -> usize) -> f64 {
    all.iter().map(of).sum::<usize>() as f64
}

/// The reasons that `settle` gives drafts in which nothing is held, without those for a wall that it couldn't size.
fn unknown(all: &[Odd]) -> f64 {
    let odd: Vec<&String> = all.iter().flat_map(|odd| &odd.refused).collect();
    println!("refused for {odd:?}");
    odd.len() as f64
}

#[test]
fn a_settled_engine_stays_as_it_is() {
    let all = each(DRAFTS + 1, |n| look_at(&drawn(ENGINES, n)));
    report("CON-24", "engine: drafts that a second settle changes", sum(&all, |odd| odd.moved));
    report("CON-24", "engine: settled values that are missing or off their range", sum(&all, |odd| odd.misplaced));
    report("CON-24", "engine: typed values that settle changes", sum(&all, |odd| odd.retyped));
    report("CON-24", "engine: blocks that come back from text with other bits or another hash", sum(&all, |odd| odd.rewritten));
    report("CON-24", "engine: drafts without held results that settle refuses for another reason than their wall", unknown(&all));
}

#[test]
fn a_settled_tank_stays_as_it_is() {
    let all = each(DRAFTS + 1, |n| look_at(&drawn(tank_kind(n), n)));
    report("CON-24", "tank: drafts that a second settle changes", sum(&all, |odd| odd.moved));
    report("CON-24", "tank: settled values that are missing or off their range", sum(&all, |odd| odd.misplaced));
    report("CON-24", "tank: typed values that settle changes", sum(&all, |odd| odd.retyped));
    report("CON-24", "tank: blocks that come back from text with other bits or another hash", sum(&all, |odd| odd.rewritten));
    report("CON-24", "tank: drafts without held results that settle refuses for another reason than their skin", unknown(&all));
}

/// The first draft of a seed that closes, and what it comes to. An engine is near the supplied one, because few others close. Every other
/// tank may be anywhere.
fn closing(random: &mut Random, kind: Kind) -> (OpenPart, Worked) {
    let near = kind.0 == ENGINE || random.coin();
    for _ in 0..DRAWS {
        let part = draft(random, kind.0, kind.1, near);
        if let Ok(worked) = work_out(&article::alone(part.clone()), None) {
            return (part, worked);
        }
    }
    panic!("none of {DRAWS} drafts of {} closes", kind.0)
}

fn figure_of(part: &OpenPart, id: &str) -> f64 {
    work_out(&article::alone(part.clone()), None).map_or(f64::NAN, |worked| figure(&worked.design, "", id))
}

fn steps_of(block: &Block, name: &str) -> i64 {
    match block.values.get(name) {
        Some(Chosen::Steps(steps)) => *steps,
        other => panic!("{name} is {other:?} and no number"),
    }
}

// ---------------------------------------------------------------- walls

/// What one draft says about a wall that `settle` sizes, all in m.
enum Sized {
    /// How much thicker it is than its rule asks at that thickness. And how much a wall of one step less would lack by the same rule,
    /// unless this is the thinnest there is.
    Wall { room: f64, thinner_lacks: Option<f64> },
    /// `settle` says that no wall holds. The least that any wall there is lacks.
    None { lacks: f64 },
    /// The wall of an engine is sized, and through one so thin the coolant takes in so much heat that it boils away. Then no figure tells
    /// what the rule asks for.
    Unknown,
}

fn sized(kind: Kind, part: &OpenPart, name: &'static str, needed: impl Fn(&Worked) -> f64) -> Sized {
    let draft = |change: Set| {
        let mut other = part.clone();
        set(&mut other, (name, change));
        article::alone(other)
    };
    let with = |change: Set| work_out(&draft(change), None);
    // The wall itself may keep an engine from closing: with a thinner one the coolant gets hotter. Then that wall doesn't hold either, and lacks as much as a meter.
    // A tank closes with any skin that is offered.
    let refused = if kind.0 == ENGINE { 1.0 } else { f64::NAN };
    // not a limit: the largest lack there is, where the least of all is asked for
    let lacks = |steps: i64| with(Set::Steps(steps)).map_or(refused, |worked| needed(&worked) - value(only(&worked.values), name));
    let range = range(family(kind.0), &part.values, name);
    let worked = match (settle(&draft(Set::Auto)), with(Set::Auto)) {
        (Err(_), _) => return Sized::None { lacks: smallest((range.min..=range.max).map(lacks)) },
        (Ok(_), Err(reasons)) if kind.0 == ENGINE && reasons == ["coolant-boils-away"] => return Sized::Unknown,
        // Nothing else that keeps a design from closing hangs on a wall.
        (Ok(_), Err(reasons)) => {
            println!("{name}: sized, and still refused for {}", reasons.join(", "));
            return Sized::Wall { room: f64::NAN, thinner_lacks: None };
        }
        (Ok(_), Ok(worked)) => worked,
    };
    let steps = steps_of(only(&worked.values), name);
    Sized::Wall { room: value(only(&worked.values), name) - needed(&worked), thinner_lacks: (steps != range.min).then(|| lacks(steps - 1)) }
}

/// The least room, the least that one step less lacks, and the least that any wall lacks where none is found, in mm.
fn walls(kind: impl Fn(u64) -> Kind + Sync, name: &'static str, needed: impl Fn(&Worked) -> f64 + Sync) -> [f64; 3] {
    let all = each(DRAFTS, |n| {
        let mut random = Random::new(n);
        // The part closes with some wall, so the rule for this one is what decides.
        let (part, _) = closing(&mut random, kind(n));
        sized(kind(n), &part, name, &needed)
    });
    let (mut room, mut thinner, mut none, mut unknown) = (Vec::new(), Vec::new(), Vec::new(), 0);
    for wall in all {
        match wall {
            Sized::Wall { room: its, thinner_lacks } => {
                room.push(its);
                thinner.extend(thinner_lacks);
            }
            Sized::None { lacks } => none.push(lacks),
            Sized::Unknown => unknown += 1,
        }
    }
    println!("{name}: {} walls sized, {} of them thicker than the least, none found {} times, {unknown} not judged", room.len(), thinner.len(), none.len());
    [room, thinner, none].map(|all| smallest(all) / MM)
}

#[test]
fn a_sized_wall_is_the_thinnest_that_holds() {
    let [room, thinner, none] = walls(|_| ENGINES, "wall_thickness", |worked| figure(&worked.design, "", "wall_needed"));
    report("CON-24", "engine: least room of a sized wall over what its rule asks for", room);
    report("CON-24", "engine: least that a wall one step thinner lacks", thinner);
    report("CON-24", "engine: least that any wall lacks where settle finds none", none);
}

/// The skins of STR-M2 (docs/simulation/03): what the pressure over a vacuum and the weight of a full tank ask of a barrel, with 1.4 on
/// what the metal breaks at and 1.05 on what it yields at, warm. A dome 1/√2 radii deep needs 1/√2 of that.
fn skin(worked: &Worked, dome: bool) -> f64 {
    let block = only(&worked.values);
    let its = |name: &str| value(block, name);
    let is = |name: &str, wanted: &str| block.values.get(name) == Some(&Chosen::Name(wanted.into()));
    let (breaks, yields, gauge) = if is("material", "al-2219") { (434e6, 352e6, 1.6e-3) } else { (515e6, 205e6, 0.36e-3) };
    // The tank holds its liquid in 97% of its volume (docs/design/articles/04, section 4.5).
    let density = figure(&worked.design, "", "capacity") / (0.97 * figure(&worked.design, "", "volume"));
    let radius = its("diameter") / 2.0;
    let pressure = its("relief_pressure") + density * 9.806_65 * (its("barrel_length") + core::f64::consts::SQRT_2 * radius);
    let barrel = pressure * radius * largest([1.4 / breaks, 1.05 / yields]);
    largest([if dome { barrel / core::f64::consts::SQRT_2 } else { barrel }, gauge])
}

#[test]
fn a_sized_skin_is_the_thinnest_that_holds() {
    let [room, thinner, none] = walls(tank_kind, "barrel_skin", |worked| skin(worked, false));
    report("CON-24", "tank: least room of a sized barrel over what its rule asks for", room);
    report("CON-24", "tank: least that a barrel one step thinner lacks", thinner);
    report("CON-24", "tank: least that any barrel lacks where settle finds none", none);
    let [room, thinner, none] = walls(tank_kind, "dome_skin", |worked| skin(worked, true));
    report("CON-24", "tank: least room of a sized dome over what its rule asks for", room);
    report("CON-24", "tank: least that a dome one step thinner lacks", thinner);
    report("CON-24", "tank: least that any dome lacks where settle finds none", none);
}

// ---------------------------------------------------------------- held results

/// The results of a part that can be held, each with the value that is solved for it.
const ENGINE_PAIRS: [Pair; 3] = [("throat_diameter", "thrust"), ("area_ratio", "exit_diameter"), ("characteristic_length", "chamber_length")];
const TANK_PAIRS: [Pair; 1] = [("barrel_length", "capacity")];

type Pair = (&'static str, &'static str);

/// The step beside this one, on either side. At an end of the range there is only one.
fn neighbor(random: &mut Random, block: &Block, name: &str) -> i64 {
    let range = range(family(&block.family), &block.values, name);
    let steps = steps_of(block, name);
    let up = steps == range.min || steps != range.max && random.coin();
    steps + if up { 1 } else { -1 }
}

/// What to hold so that `settle` finds this design again: the results that it gives. A single one is moved by up to four tenths of a step
/// toward a neighbor, so the nearest step stays the same.
fn targets(random: &mut Random, block: &Block, auto: bool, solved: &[Pair]) -> Vec<f64> {
    let mut known = typed(block);
    if auto {
        // A wall that is sized counts as the default while results are solved.
        set(&mut known, ("wall_thickness", Set::To(2.5 * MM)));
    }
    let moved = |(name, id): &Pair| {
        let gives = figure_of(&known, id);
        let [_] = solved else { return gives };
        let mut next = known.clone();
        set(&mut next, (name, Set::Steps(neighbor(random, block, name))));
        // Beside it there may be no design that closes.
        let beside = figure_of(&next, id);
        if beside.is_nan() { gives } else { gives + 0.4 * random.share() * (beside - gives) }
    };
    solved.iter().map(moved).collect()
}

/// Types the results of this block into the part, in place of the values that gave them. Nothing where nothing says what it gives, because
/// with the default wall it doesn't close.
fn hold(random: &mut Random, part: &mut OpenPart, block: &Block, solved: &[Pair]) -> Option<()> {
    let targets = targets(random, block, part.solve.contains_key("wall_thickness"), solved);
    if targets.iter().any(|target| target.is_nan()) {
        return None;
    }
    for ((name, id), value) in solved.iter().zip(targets) {
        part.values.remove(*name);
        part.solve.insert((*name).into(), Solve::Holds { figure: (*id).into(), value });
    }
    Some(())
}

/// Whether `settle` finds a design again when its results are typed in place of the values that gave them, or the reasons why it refuses.
fn finds_again(n: u64, kind: Kind, pairs: &[Pair]) -> Result<bool, Vec<String>> {
    let mut random = Random::new(n);
    let chosen = 1 + random.below((1 << pairs.len()) - 1);
    let solved: Vec<Pair> = pairs.iter().enumerate().filter(|(bit, _)| chosen >> bit & 1 == 1).map(|(_, pair)| *pair).collect();
    for _ in 0..DRAWS {
        let (mut held, worked) = closing(&mut random, kind);
        let block = only(&worked.values);
        let Some(()) = hold(&mut random, &mut held, block, &solved) else { continue };
        let steps = |block: &Block| solved.iter().map(|(name, _)| steps_of(block, name)).collect::<Vec<_>>();
        return match settle(&article::alone(held)) {
            Ok(found) if found == worked.values => Ok(true),
            Ok(found) => {
                println!("{n}: {solved:?} are {:?} and were {:?}", steps(only(&found)), steps(block));
                Ok(false)
            }
            Err(reasons) => {
                println!("{n}: {solved:?} refused for {:?}, and {:?} has them", ids(&reasons), steps(block));
                Err(ids(&reasons).into_iter().map(str::to_owned).collect())
            }
        };
    }
    panic!("none of {DRAWS} designs of {} gives a result to hold", kind.0)
}

fn found_again(part: &str, all: &[Result<bool, Vec<String>>]) -> [f64; 2] {
    let refused = all.iter().filter(|found| found.is_err()).count(); // not a limit: counts those that settle refuses
    let others = all.iter().filter(|found| matches!(found, Ok(false))).count();
    println!("{part}: {} drafts with held results, {refused} refused, {others} with other steps", all.len());
    [refused as f64, others as f64]
}

#[test]
fn an_engine_with_held_results_is_found_again() {
    let [refused, others] = found_again("engine", &each(DRAFTS, |n| finds_again(n, ENGINES, &ENGINE_PAIRS)));
    report("CON-24", "engine: held results that settle refuses though a design has them", refused);
    report("CON-24", "engine: held results for which settle finds another step than the nearest", others);
}

#[test]
fn a_tank_with_a_held_capacity_is_found_again() {
    let [refused, others] = found_again("tank", &each(DRAFTS, |n| finds_again(n, tank_kind(n), &TANK_PAIRS)));
    report("CON-24", "tank: held results that settle refuses though a design has them", refused);
    report("CON-24", "tank: held results for which settle finds another step than the nearest", others);
}

/// Results that no value inside the ranges gives. At most, a nozzle pushes with a few times its chamber pressure on its throat.
#[test]
fn a_result_out_of_reach_is_refused() {
    let odd = each(DRAFTS / 5, |n| {
        let mut random = Random::new(n);
        let (part, worked) = closing(&mut random, ENGINES);
        let block = only(&worked.values);
        let its = |name: &str| value(block, name);
        let (throat, contraction) = (its("throat_diameter"), its("contraction_ratio"));
        let cone = 0.75_f64.sqrt() * throat * (contraction.sqrt() - 1.0);
        // The formula of docs/design/articles/03, section 3.11, for the longest and the shortest chamber.
        let chamber = |length: f64| cone + length / contraction - cone * (contraction + contraction.sqrt() + 1.0) / (3.0 * contraction);
        let cases: [Change; 7] = [
            ("throat_diameter", Set::Holds("thrust", 10.0 * its("chamber_pressure") * 1.5 * 1.5)),
            ("throat_diameter", Set::Holds("thrust", 1.0)),
            ("area_ratio", Set::Holds("exit_diameter", throat * 1.45_f64.sqrt())),
            ("area_ratio", Set::Holds("exit_diameter", throat * 410_f64.sqrt())),
            ("characteristic_length", Set::Holds("chamber_length", chamber(2.05))),
            ("characteristic_length", Set::Holds("chamber_length", chamber(0.45))),
            ("barrel_length", Set::Holds("capacity", 1e8)),
        ];
        let refused = |case: &Change| {
            let mut part = if case.0 == "barrel_length" { article::part(TANK, &OXYGEN) } else { part.clone() };
            set(&mut part, *case);
            let settled = settle(&article::alone(part));
            let right = settled.as_ref().is_err_and(|reasons| ids(reasons).contains(&"out-of-range"));
            if !right {
                println!("{n}: {case:?} gives {:?}", settled.map_err(|reasons| reasons.len()));
            }
            right
        };
        cases.iter().filter(|case| !refused(case)).count()
    });
    report("CON-24", "held results out of reach that aren't refused as out-of-range", odd.iter().sum::<usize>() as f64);
    // The longest tank there is lasts 35 minutes behind the supplied engine.
    let mut draft = article::article(&[], &[], &[]);
    draft.solve.insert("oxygen.barrel_length".into(), Solve::Holds { figure: "oxygen.burn_time".into(), value: 5000.0 });
    let settled = settle(&draft);
    let refused = settled.as_ref().is_err_and(|reasons| ids(reasons).contains(&"out-of-range"));
    report("CON-24", "1 if oxygen for 5,000 s isn't refused as out-of-range", f64::from(u8::from(!refused)));
}

// ---------------------------------------------------------------- the article of three parts

/// The article of a seed: three parts that close, some of them finished blocks, in any order. Some open engines hold their thrust. And
/// what each part has to settle to.
fn whole(n: u64) -> (Draft, Vec<(String, Block)>) {
    let mut random = Random::new(n);
    let kinds: [Kind; 3] = [ENGINES, (TANK, &OXYGEN), (TANK, &ALCOHOL)];
    let mut draft = Draft { parts: vec![], joints: supplied().joints, ..Draft::default() };
    let mut wanted = Vec::new();
    for (name, kind) in PARTS.into_iter().zip(kinds) {
        let (mut open, mut worked) = closing(&mut random, kind);
        if kind.0 == TANK {
            // The right liquid for its inlet. The rest of the drawn tank stays.
            set(&mut open, kind.1[0]);
            open.values.insert("insulation".into(), Chosen::Name("none".into()));
            worked = work_out(&article::alone(open.clone()), None).unwrap_or_else(|_| closing_supplied(kind));
            if worked.values == closing_supplied(kind).values {
                open = article::part(kind.0, kind.1);
            }
        }
        let block = only(&worked.values).clone();
        let built = random.coin();
        if kind.0 == ENGINE && !built && random.coin() {
            // Where nothing says what it gives, it stays as it is.
            hold(&mut random, &mut open, &block, &ENGINE_PAIRS[..1]);
        }
        draft.parts.push((name.into(), if built { DraftPart::Built(block.clone()) } else { DraftPart::Open(open) }));
        wanted.push((name.into(), block));
    }
    // One of the six orders.
    draft.parts.rotate_left(random.below(PARTS.len()));
    if random.coin() {
        draft.parts.reverse();
    }
    (draft, wanted)
}

fn closing_supplied(kind: Kind) -> Worked {
    work_out(&article::alone(article::part(kind.0, kind.1)), None).expect("the supplied tank closes")
}

#[test]
fn an_article_settles_like_its_parts() {
    let all = each(DRAFTS + 1, |n| {
        let (draft, wanted) = if n == 0 {
            let draft = supplied();
            let blocks = draft.parts.iter().map(|(name, part)| match part {
                DraftPart::Built(block) => (name.clone(), block.clone()),
                other => panic!("{name} of the supplied article is {other:?} and no block"),
            });
            let blocks = blocks.collect();
            (draft, blocks)
        } else {
            whole(n)
        };
        let Ok(values) = settle(&draft) else { return [1, 0, 0] };
        let names_and_joints =
            usize::from(values.parts.iter().map(|(name, _)| name).ne(draft.parts.iter().map(|(name, _)| name)) || values.joints != draft.joints);
        let changed = wanted.iter().filter(|(name, block)| values.part(name) != Some(block)).count();
        let again = Draft {
            parts: values.parts.iter().map(|(name, block)| (name.clone(), DraftPart::Open(typed(block)))).collect(),
            joints: draft.joints.clone(),
            ..Draft::default()
        };
        // The supplied blocks have an id, and what a person typed has none.
        let nameless = |mut values: Values| {
            values.parts.iter_mut().for_each(|(_, block)| block.id = None);
            values
        };
        [names_and_joints, changed, usize::from(settle(&again).ok().map(nameless) != Some(nameless(values)))]
    });
    let sum = |at: usize| all.iter().map(|odd| odd[at]).sum::<usize>() as f64;
    report("CON-24", "article: drafts that are refused, or that lose a part or a joint", sum(0));
    report("CON-24", "article: parts, finished blocks among them, that settle to other values than alone", sum(1));
    report("CON-24", "article: drafts that a second settle changes", sum(2));
}

/// Whether a person could ask for the time that a tank lasts.
enum Lasts {
    /// The tank without its barrel, and a time that this barrel is the nearest to.
    For(OpenPart, f64),
    /// Less fits than stays behind, so it lasts for no time at all.
    NoTime,
    /// The design gives no burn time, though it knows the engine.
    Unknown,
}

/// How long a tank of a settled article lasts, moved by up to four tenths of a step of its barrel toward a neighbor.
fn lasts(random: &mut Random, worked: &Worked, name: &str, drawn: &DraftPart) -> Lasts {
    let block = worked.values.part(name).expect("the article has its tank");
    let mut open = typed(block);
    set(&mut open, ("barrel_length", Set::Steps(neighbor(random, block, "barrel_length"))));
    let beside = |(other, block): &(String, Block)| (other.clone(), DraftPart::Open(if other == name { open.clone() } else { typed(block) }));
    let next = Draft { parts: worked.values.parts.iter().map(beside).collect(), joints: worked.values.joints.clone(), ..Draft::default() };
    let gives = figure(&worked.design, name, "burn_time");
    let step = work_out(&next, None).map_or(f64::NAN, |worked| figure(&worked.design, name, "burn_time")) - gives;
    open.values.remove("barrel_length");
    // A skin that was sized is sized again, for the length that comes out.
    if let DraftPart::Open(drawn) = drawn {
        let sized = WALLS.iter().filter(|(wall, _)| block.values.contains_key(*wall) && !drawn.values.contains_key(*wall));
        sized.for_each(|(wall, _)| set(&mut open, (wall, Set::Auto)));
    }
    match step.abs().total_cmp(&gives) {
        _ if step.is_nan() => Lasts::Unknown,
        Ordering::Less => Lasts::For(open, gives + 0.4 * random.share() * step),
        _ => Lasts::NoTime,
    }
}

#[test]
fn an_article_with_held_burn_times_is_found_again() {
    let all = each(DRAFTS, |n| {
        let (mut draft, _) = whole(n);
        let mut random = Random::new(n + DRAFTS);
        let worked = work_out(&draft, None).expect("an article of parts that close, closes");
        let tanks: &[&str] = [&["oxygen"][..], &["alcohol"], &["oxygen", "alcohol"]][random.below(3)];
        for (name, part) in draft.parts.iter_mut().filter(|(name, _)| tanks.contains(&name.as_str())) {
            match lasts(&mut random, &worked, name, part) {
                Lasts::For(open, value) => {
                    *part = DraftPart::Open(open);
                    draft.solve.insert(format!("{name}.barrel_length"), Solve::Holds { figure: format!("{name}.burn_time"), value });
                }
                Lasts::NoTime => {}
                Lasts::Unknown => {
                    println!("{n}: {name} has no burn time");
                    return [f64::NAN; 3];
                }
            }
        }
        let found = settle(&draft);
        if found.as_ref().ok() != Some(&worked.values) {
            println!("{n}: {:?} held, {:?}", draft.solve, found.as_ref().map_err(|reasons| ids(reasons).join(", ")));
        }
        [found.is_err(), found.is_ok_and(|found| found != worked.values), draft.solve.is_empty()].map(|odd| f64::from(u8::from(odd)))
    });
    let sum = |at: usize| all.iter().map(|odd| odd[at]).sum::<f64>();
    println!("{} of {} drafts hold nothing", sum(2), DRAFTS);
    report("CON-24", "article: held burn times that settle refuses though a tank has them", sum(0));
    report("CON-24", "article: held burn times for which settle finds another step than the nearest", sum(1));
}
