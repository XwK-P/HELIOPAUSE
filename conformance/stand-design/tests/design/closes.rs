//! BEN-07: designs that don't close.

use conformance_register::report;
use conformance_stand_design::article::{self, Change, ENGINE, OXYGEN, Set, TANK, content, family, part, range, set, work_out};
use conformance_stand_design::{BAR, KN, MM};
use helio_content::{Chosen, OpenPart};
use helio_design::Place;

/// What is typed, in this order, and the reason that then has to be among those given.
struct Example {
    name: &'static str,
    family: &'static str,
    typed: &'static [Change],
    reason: &'static str,
    /// Whether a nearest value has to be offered: the last thing typed is a number and not a result, and before it the design closed.
    nearest: bool,
}

/// docs/design/articles/03, section 3.7, and 04, section 4.6.
const EXAMPLES: [Example; 12] = [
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
];

fn supplied(id: &str) -> OpenPart {
    part(id, if id == TANK { &OXYGEN } else { &[] })
}

fn closes(part: &OpenPart) -> bool {
    work_out(&article::alone(part.clone()), None).is_ok()
}

/// The reasons that `settle` or `design` gives, and whether there is a design all the same.
fn reasons(part: &OpenPart) -> (Vec<String>, bool) {
    let draft = article::alone(part.clone());
    let ids = |reasons: &[helio_design::Reason]| reasons.iter().map(|reason| reason.id.clone()).collect();
    match helio_design::settle(content(), &draft) {
        Err(reasons) => (ids(&reasons), false),
        Ok(values) => {
            let design = helio_design::design(content(), &values, None, &helio_belief::Known::default());
            (ids(&design.reasons), !design.parts.is_empty())
        }
    }
}

/// The value offered, and how far it is from what BEN-07 asks for: it closes, and one step nearer to what was typed doesn't.
fn offered(part: &OpenPart, name: &'static str, typed: i64) -> f64 {
    let place = Place { part: String::new(), name: name.into() };
    let offer = helio_design::nearest(content(), &article::alone(part.clone()), &place);
    let Some(Chosen::Steps(offer)) = offer else {
        println!("  offers {offer:?}");
        return f64::NAN;
    };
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
        let (given, design) = reasons(&part);
        println!("{}: {given:?}", example.name);
        let missing = !given.iter().any(|reason| reason == example.reason);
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

/// Section 3.7 prints it.
#[test]
fn the_nearest_throat_is_the_printed_one() {
    let part = part(ENGINE, &[("orifice_diameter", Set::To(8.0 * MM)), ("throat_diameter", Set::To(0.080))]);
    let place = Place { part: String::new(), name: "throat_diameter".into() };
    let step = &range(family(ENGINE), &part.values, "throat_diameter").step;
    let offer = helio_design::nearest(content(), &article::alone(part.clone()), &place);
    let measured = if let Some(Chosen::Steps(steps)) = offer { step.si(steps) / MM } else { f64::NAN };
    report("BEN-07", "nearest throat for holes of 8 mm", measured);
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
