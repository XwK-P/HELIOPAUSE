//! BEN-09: results that the player types.

use conformance_register::{largest, report};
use conformance_stand_design::article::{self, OXYGEN, Set, Worked, work_out};
use conformance_stand_design::result::{figure, value};
use conformance_stand_design::{BAR, KN, MM};
use helio_content::Draft;

fn settled(draft: &Draft) -> Worked {
    work_out(draft, None).unwrap_or_else(|reasons| panic!("it doesn't close: {reasons:?}"))
}

/// A settled value of a part in the printed unit.
fn solved(worked: &Worked, part: &str, name: &str, unit: f64) -> f64 {
    worked.values.part(part).map_or(f64::NAN, |block| value(block, name)) / unit
}

#[test]
fn a_typed_result_is_solved() {
    let thrust = settled(&article::engine(&[("throat_diameter", Set::Holds("thrust", 120.0 * KN))]));
    report("BEN-09", "throat for 120 kN", solved(&thrust, "", "throat_diameter", MM));
    report("BEN-09", "thrust that comes out where 120 kN was typed", figure(&thrust.design, "", "thrust") / KN);
    let wide = settled(&article::engine(&[("throat_diameter", Set::Holds("thrust", 338.0 * KN)), ("area_ratio", Set::Holds("exit_diameter", 1.358))]));
    report("BEN-09", "throat for 338 kN with an exit of 1.358 m", solved(&wide, "", "throat_diameter", MM));
    report("BEN-09", "area ratio for 338 kN with an exit of 1.358 m", solved(&wide, "", "area_ratio", 1.0));
    let three = [
        ("throat_diameter", Set::Holds("thrust", 230.0 * KN)),
        ("area_ratio", Set::Holds("exit_diameter", 1.1)),
        ("characteristic_length", Set::Holds("chamber_length", 0.7)),
    ];
    let all = settled(&article::engine(&three));
    report("BEN-09", "throat for 230 kN, an exit of 1.1 m and a chamber of 0.7 m", solved(&all, "", "throat_diameter", MM));
    report("BEN-09", "area ratio for 230 kN, an exit of 1.1 m and a chamber of 0.7 m", solved(&all, "", "area_ratio", 1.0));
    report("BEN-09", "characteristic length for 230 kN, an exit of 1.1 m and a chamber of 0.7 m", solved(&all, "", "characteristic_length", 1.0));
    let exit = settled(&article::engine(&[("area_ratio", Set::Holds("exit_diameter", 0.6))]));
    report("BEN-09", "area ratio for an exit of 0.6 m", solved(&exit, "", "area_ratio", 1.0));
    let chamber = settled(&article::engine(&[("characteristic_length", Set::Holds("chamber_length", 0.5))]));
    report("BEN-09", "characteristic length for a chamber of 0.5 m", solved(&chamber, "", "characteristic_length", 1.0));
    let holds = settled(&article::tank(&OXYGEN, &[("barrel_length", Set::Holds("capacity", 2000.0))]));
    report("BEN-09", "barrel for 2000 kg of oxygen", solved(&holds, "", "barrel_length", 1.0));
}

#[test]
fn a_typed_burn_time_is_solved_with_the_engine() {
    let lasts = |tank: &str| {
        let mut draft = article::article(&[], &[], &[]);
        draft.solve.insert(format!("{tank}.barrel_length"), helio_content::Solve::Holds { figure: format!("{tank}.burn_time"), value: 90.0 });
        solved(&settled(&draft), tank, "barrel_length", 1.0)
    };
    report("BEN-09", "barrel for 90 s of oxygen", lasts("oxygen"));
    report("BEN-09", "barrel for 90 s of alcohol", lasts("alcohol"));
}

/// From 16.1 to 20 bar.
#[test]
fn a_held_thrust_stays() {
    let held = |tenths: i64| settled(&article::engine(&[("chamber_pressure", Set::Steps(tenths)), ("throat_diameter", Set::Holds("thrust", 120.0 * KN))]));
    let all: Vec<Worked> = (161..=200).map(held).collect();
    let off = all.iter().zip(161_i32..).map(|(worked, tenths)| {
        // It is the pressure that was asked for, and not another that gives the same thrust.
        let pressure = solved(worked, "", "chamber_pressure", BAR / 10.0);
        let thrust = figure(&worked.design, "", "thrust") / (120.0 * KN);
        100.0 * largest([(thrust - 1.0).abs(), (pressure / f64::from(tenths) - 1.0).abs()])
    });
    report("BEN-09", "largest difference from a held thrust of 120 kN over 40 steps of chamber pressure", largest(off));
    report("BEN-09", "throat for 120 kN at 20 bar", all.last().map_or(f64::NAN, |worked| solved(worked, "", "throat_diameter", MM)));
}
