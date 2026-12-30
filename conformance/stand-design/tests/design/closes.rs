//! BEN-07: designs that don't close.

use conformance_register::report;
use conformance_stand_design::article::{self, Change, ENGINE, OXYGEN, Set, TANK, Worked, content, family, part, range, set, work_out};
use conformance_stand_design::result::{figure, value};
use conformance_stand_design::{BAR, KN, MM};
use helio_content::{Chosen, Draft, DraftPart, OpenPart};
use helio_design::{Place, Reason};

/// What is typed, in this order, and the reason that then has to be among those given.
struct Example {
    name: &'static str,
    family: &'static str,
    typed: &'static [Change],
    reason: &'static str,
    /// Whether a nearest value has to be offered: the last thing typed is a number and not a result, and before it the design closed.
    nearest: bool,
}

/// docs/design/articles/03, section 3.7, and 04, section 4.6. Two more say that what is held or left to `auto` stays so while a value is
/// sought.
const EXAMPLES: [Example; 14] = [
    Example { name: "throat of 50 mm", family: ENGINE, typed: &[("throat_diameter", Set::To(0.050))], reason: "passage-too-narrow", nearest: true },
    Example { name: "coolant at 60 m/s", family: ENGINE, typed: &[("coolant_speed", Set::To(60.0))], reason: "passage-too-narrow", nearest: true },
    Example { name: "throat of 30 mm", family: ENGINE, typed: &[("throat_diameter", Set::To(0.030))], reason: "coolant-boils-away", nearest: true },
    Example {
        name: "throat of 600 mm, contraction ratio 5, characteristic length 0.6 m",
        family: ENGINE,
        typed: &[("throat_diameter", Set::To(0.600)), ("contraction_ratio", Set::To(5.0)), ("characteristic_length", Set::To(0.6))],
        reason: "chamber-too-short",
        nearest: false,
    },
    Example {
        name: "holes of 8 mm, then a throat of 80 mm",
        family: ENGINE,
        typed: &[("orifice_diameter", Set::To(8.0 * MM)), ("throat_diameter", Set::To(0.080))],
        reason: "too-few-holes",
        nearest: true,
    },
    Example {
        name: "chamber pressure of 10 bar, then a lowest inlet of 6 bar",
        family: ENGINE,
        typed: &[("chamber_pressure", Set::To(10.0 * BAR)), ("pump_inlet_pressure", Set::To(6.0 * BAR))],
        reason: "inlet-too-high",
        nearest: true,
    },
    Example {
        name: "wall auto, then a chamber pressure of 25 bar",
        family: ENGINE,
        typed: &[("wall_thickness", Set::Auto), ("chamber_pressure", Set::To(25.0 * BAR))],
        reason: "no-wall-holds",
        nearest: true,
    },
    Example {
        name: "thrust of 4,000 kN",
        family: ENGINE,
        typed: &[("throat_diameter", Set::Holds("thrust", 4000.0 * KN))],
        reason: "out-of-range",
        nearest: false,
    },
    Example {
        name: "chamber of 0.8 m, then a thrust of 230 kN",
        family: ENGINE,
        typed: &[("characteristic_length", Set::Holds("chamber_length", 0.8)), ("throat_diameter", Set::Holds("thrust", 230.0 * KN))],
        reason: "out-of-range",
        nearest: false,
    },
    Example {
        name: "tank 10 m across, then a relief pressure of 30 bar",
        family: TANK,
        typed: &[("diameter", Set::To(10.0)), ("relief_pressure", Set::To(30.0 * BAR))],
        reason: "no-skin-holds",
        nearest: true,
    },
    Example {
        name: "tank for 200,000 kg",
        family: TANK,
        typed: &[("barrel_length", Set::Holds("capacity", 200_000.0))],
        reason: "out-of-range",
        nearest: false,
    },
    Example { name: "outlet of 600 mm", family: TANK, typed: &[("outlet_diameter", Set::To(0.600))], reason: "outlet-too-wide", nearest: true },
    Example {
        name: "thrust of 30 kN, then holes of 12 mm",
        family: ENGINE,
        typed: &[("throat_diameter", Set::Holds("thrust", 30.0 * KN)), ("orifice_diameter", Set::To(12.0 * MM))],
        reason: "too-few-holes",
        nearest: true,
    },
    Example {
        name: "wall auto and holes of 8 mm, then a throat of 80 mm",
        family: ENGINE,
        typed: &[("wall_thickness", Set::Auto), ("orifice_diameter", Set::To(8.0 * MM)), ("throat_diameter", Set::To(0.080))],
        reason: "too-few-holes",
        nearest: true,
    },
];

fn supplied(id: &str) -> OpenPart {
    part(id, if id == TANK { &OXYGEN } else { &[] })
}

fn closes(part: &OpenPart) -> bool {
    work_out(&article::alone(part.clone()), None).is_ok()
}

/// The reasons that `settle` or `design` gives, and whether there is a design all the same.
fn reasons(draft: &Draft) -> (Vec<Reason>, bool) {
    match helio_design::settle(content(), draft) {
        Err(reasons) => (reasons, false),
        Ok(values) => {
            let design = helio_design::design(content(), &values, None, &helio_belief::Known::default());
            (design.reasons, !design.parts.is_empty())
        }
    }
}

fn ids(reasons: &[Reason]) -> Vec<&str> {
    reasons.iter().map(|reason| reason.id.as_str()).collect()
}

fn typed_into(id: &str, typed: &[Change]) -> OpenPart {
    let mut part = supplied(id);
    typed.iter().for_each(|change| set(&mut part, *change));
    part
}

/// The number of steps that is offered for a value of a part that is alone on the Bench.
fn offer(part: &OpenPart, name: &str) -> Option<i64> {
    let place = Place { part: String::new(), name: name.into() };
    match helio_design::nearest(content(), &article::alone(part.clone()), &place) {
        Some(Chosen::Steps(steps)) => Some(steps),
        other => {
            println!("  offers {other:?}");
            None
        }
    }
}

/// How far the value offered is from what BEN-07 asks for: it closes, and one step nearer to what was typed doesn't.
fn offered(part: &OpenPart, name: &'static str, typed: i64) -> f64 {
    let Some(offer) = offer(part, name) else { return f64::NAN };
    let with = |steps: i64| {
        let mut other = part.clone();
        set(&mut other, (name, Set::Steps(steps)));
        closes(&other)
    };
    let toward = offer + (typed - offer).signum(); // not a limit: which way the typed value lies
    println!("  offers {offer} steps, typed were {typed}");
    f64::from(u8::from(!with(offer)) + u8::from(toward == offer || with(toward)))
}

#[test]
fn a_design_that_cannot_be_made_says_why() {
    for example in &EXAMPLES {
        let (mut part, mut closed) = (supplied(example.family), false);
        for change in example.typed {
            closed = closes(&part);
            set(&mut part, *change);
        }
        let (given, design) = reasons(&article::alone(part.clone()));
        println!("{}: {:?}", example.name, ids(&given));
        let missing = !ids(&given).contains(&example.reason);
        report(
            "BEN-07",
            &format!("{}: 1 if its reason is missing, and 1 more if there is a design", example.name),
            f64::from(u8::from(missing) + u8::from(design)),
        );
        let (last, _) = example.typed[example.typed.len() - 1];
        if example.nearest {
            let Some(Chosen::Steps(typed)) = part.values.get(last) else { panic!("{last} was typed as a number") };
            let measured = if closed { offered(&part, last, *typed) } else { f64::NAN };
            report("BEN-07", &format!("{}: 1 if the value offered doesn't close, and 1 more if one step nearer does", example.name), measured);
        }
    }
}

/// What is typed, its last value, and what the engine or the tank with the offered value then says of itself.
type Edge = (&'static str, &'static str, &'static [Change], fn(&Worked) -> f64);

fn its(worked: &Worked, name: &str) -> f64 {
    worked.values.part("").map_or(f64::NAN, |block| value(block, name))
}

fn passage(worked: &Worked) -> f64 {
    figure(&worked.design, "", "coolant_gap") / MM
}

/// The limits that the tables of 3.7 and 4.6 print.
#[test]
fn the_nearest_value_is_where_the_document_puts_the_limit() {
    let edges: [Edge; 6] = [
        ("nearest throat for holes of 8 mm", ENGINE, &[("orifice_diameter", Set::To(8.0 * MM)), ("throat_diameter", Set::To(0.080))], |worked| {
            its(worked, "throat_diameter") / MM
        }),
        ("nearest outlet for a tank of 1.10 m", TANK, &[("outlet_diameter", Set::To(0.600))], |worked| its(worked, "outlet_diameter") / MM),
        (
            "nearest inlet for a chamber pressure of 10 bar",
            ENGINE,
            &[("chamber_pressure", Set::To(10.0 * BAR)), ("pump_inlet_pressure", Set::To(6.0 * BAR))],
            |worked| its(worked, "pump_inlet_pressure") / BAR,
        ),
        ("nearest chamber pressure for a wall on auto", ENGINE, &[("wall_thickness", Set::Auto), ("chamber_pressure", Set::To(25.0 * BAR))], |worked| {
            its(worked, "chamber_pressure") / BAR
        }),
        // With holes of 5 mm the twelfth hole would be what decides.
        ("passage of the engine with the nearest throat", ENGINE, &[("orifice_diameter", Set::To(3.0 * MM)), ("throat_diameter", Set::To(0.050))], passage),
        ("passage of the engine with the nearest coolant speed", ENGINE, &[("coolant_speed", Set::To(60.0))], passage),
    ];
    for (what, id, typed, read) in edges {
        let (mut part, (last, _)) = (typed_into(id, typed), typed[typed.len() - 1]);
        let measured = offer(&part, last).map_or(f64::NAN, |steps| {
            set(&mut part, (last, Set::Steps(steps)));
            work_out(&article::alone(part.clone()), None).as_ref().map_or(f64::NAN, read)
        });
        report("BEN-07", what, measured);
    }
}

/// Every reason that holds, in the order of 3.7, and no other.
#[test]
fn the_reasons_are_those_that_hold() {
    let examples: [(&str, &[Change], &[&str]); 3] = [
        (ENGINE, &[("throat_diameter", Set::To(0.030))], &["passage-too-narrow", "coolant-boils-away", "too-few-holes"]),
        (ENGINE, &[("chamber_pressure", Set::To(10.0 * BAR)), ("pump_inlet_pressure", Set::To(6.0 * BAR))], &["inlet-too-high"]),
        (TANK, &[("outlet_diameter", Set::To(0.600))], &["outlet-too-wide"]),
    ];
    let odd = examples.iter().filter(|(id, typed, wanted)| {
        let (given, _) = reasons(&article::alone(typed_into(id, typed)));
        println!("{typed:?}: {:?}", ids(&given));
        ids(&given) != *wanted
    });
    report("BEN-07", "examples whose reasons aren't exactly those that hold, in the order of 3.7", odd.count() as f64);
}

/// The alcohol tank has an outlet of 600 mm and the engine a throat of 50 mm. Then the engine is as supplied again.
#[test]
fn an_article_says_which_of_its_parts_cannot_be_made() {
    let wide = [("outlet_diameter", Set::To(0.600))];
    let (given, design) = reasons(&article::article(&[("throat_diameter", Set::To(0.050))], &[], &wide));
    println!("{given:?}");
    let has = |id: &str, part: &str| given.iter().any(|reason| (reason.id.as_str(), reason.part.as_str()) == (id, part));
    let elsewhere = given.iter().filter(|reason| reason.part == "oxygen").count();
    let missing = [("passage-too-narrow", "engine"), ("outlet-too-wide", "alcohol")].iter().filter(|(id, part)| !has(id, part)).count();
    report(
        "BEN-07",
        "article with two parts that don't close: reasons missing or with another part, and 1 more if there is a design",
        (missing + elsewhere + usize::from(design)) as f64,
    );
    let draft = article::article(&[], &[], &wide);
    let place = Place { part: "alcohol".into(), name: "outlet_diameter".into() };
    let offer = helio_design::nearest(content(), &draft, &place);
    let Some((_, DraftPart::Open(tank))) = draft.parts.iter().find(|(name, _)| name == "alcohol") else { panic!("the article has an open alcohol tank") };
    let step = &range(family(TANK), &tank.values, "outlet_diameter").step;
    let measured = if let Some(Chosen::Steps(steps)) = offer { step.si(steps) / MM } else { f64::NAN };
    report("BEN-07", "nearest outlet for the alcohol tank of the supplied article", measured);
}

/// A choice and a typed result have no nearest value, and neither has a number whose last good value doesn't close either.
#[test]
fn nothing_is_offered_where_nothing_can_be() {
    let cases: [(&[Change], &str); 3] = [
        (&[("throat_diameter", Set::Holds("thrust", 4000.0 * KN))], "throat_diameter"),
        (&[("throat_diameter", Set::To(0.050)), ("wall_material", Set::Name("copper-chromium"))], "wall_material"),
        (&[("throat_diameter", Set::To(0.050)), ("film_cooling", Set::To(0.12))], "film_cooling"),
    ];
    let offers = cases.iter().map(|(typed, last)| {
        let place = Place { part: String::new(), name: (*last).into() };
        helio_design::nearest(content(), &article::alone(part(ENGINE, typed)), &place)
    });
    let odd: Vec<Chosen> = offers.flat_map(Vec::from_iter).collect();
    println!("offered: {odd:?}");
    report("BEN-07", "values offered for a choice, for a typed result, or where the last good value doesn't close either", odd.len() as f64);
}
