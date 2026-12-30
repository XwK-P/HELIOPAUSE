//! A test that reports nothing and fails. No row of the register speaks for it, so `cargo xtask conform` has to
//! (conformance/register/README.md, "Reporting from a test").

use conformance_rules::{Cases, Folder, Planted};

use crate::conform::{SLOW, Values, say, write};

/// With these every row that has a test is met, those for a graphics card too.
const MET: [(&str, &str); 4] = [("load", "45"), ("heat", "49"), ("pixel", "0.04"), ("rats", "0")];
const TESTS: [&str; 8] = ["clock", "load", "leaks", "heat", "pixel", "gate", "hay", "rats"];

/// Every row that has a test is met but for these, and has this state. The tests in `failed` can't finish.
fn plant(f: &Folder, missed: &[(&str, &str)], state: &str, failed: &[&str]) -> Planted {
    let state = format!("state = \"{state}\"");
    write(f, &[missed, &MET].concat(), &TESTS.map(|name| (name, state.as_str())))?;
    f.add("values.txt", &failed.iter().map(|name| format!("{name}:stop\n")).collect::<String>())
}

pub fn add(cases: &mut Cases) {
    // Its test without a row, one of its targets missed and the end of that target's test, and a missed target of another package.
    let packages: [(&str, &str, Values, &str, Values); 3] = [
        ("lab", "lab_extra", &[("load", "30")], "load_end", &[("rats", "4")]),
        ("yard", "yard_extra", &[("gate", "9")], "gate_end", &[("load", "30")]),
        ("barn", "barn_extra", &[("rats", "4")], "rats_end", &[("gate", "9")]),
    ];
    for (package, extra, missed, end, elsewhere) in packages {
        let mut fault = |name: &str, missed: Values, state: &'static str| {
            cases.fault(&format!("a test of the {package} without a row fails, {name}"), &[extra], move |f| plant(f, missed, state, &[extra]));
        };
        fault("and all its rows hold", &[], "passing");
        fault("and all its rows pass for the first time", &[], "target");
        fault("and a target of another package is missed", elsewhere, "target");
        cases.honest(&format!("a target of the {package} is missed, and its test fails after its report"), move |f| plant(f, missed, "target", &[end]));
    }
    // Its rows count as not measured then, whatever it has reported.
    cases.fault("a test whose passing row holds fails after its report", &["LAB-01", "clock"], |f| plant(f, &[], "passing", &["clock_end"]));
    slow(cases);
    cases.use_command(&["conform"]);
}

/// Only the packages that the command runs count.
fn slow(cases: &mut Cases) {
    let with = |yard: &'static str, barn: &'static str, extra: &'static str| {
        move |f: &Folder| {
            plant(f, &[], "passing", &[extra])?;
            say(f, "", yard, barn)
        }
    };
    cases.use_command(&["conform", "--slow"]);
    cases.fault("a test without a row fails in the slow package", &["barn_extra"], with("", SLOW, "barn_extra"));
    cases.fault("a test without a row fails in the second slow package", &["yard_extra"], with(SLOW, SLOW, "yard_extra"));
    cases.use_command(&["conform", "--slow=1/3"]);
    cases.fault("a test without a row fails in the first part", &["barn_extra"], with(SLOW, SLOW, "barn_extra"));
    cases.honest("a test without a row fails in the second part, and this is the first", with(SLOW, SLOW, "yard_extra"));
    cases.use_command(&["conform", "--slow=2/3"]);
    cases.fault("a test without a row fails in the second part", &["yard_extra"], with(SLOW, SLOW, "yard_extra"));
    cases.use_command(&["conform", "--quick"]);
    cases.fault("a test without a row fails in a quick package, and only those run", &["yard_extra"], with("", SLOW, "yard_extra"));
    cases.honest("a test without a row fails in the slow package, and only the quick ones run", with("", SLOW, "barn_extra"));
}
