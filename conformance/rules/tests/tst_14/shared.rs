//! A slow and a quick package that report the same id. One of them writes the quantity out in full, the other computes it,
//! so the text of the tests alone doesn't say whose row is whose (conformance/register/README.md, "Running").

use conformance_rules::{Cases, Folder, Planted, Wrong, xtask};
use serde_json::Value;

use crate::conform::{ROWS, SLOW, entries, say, write};

pub const ID: &str = "SHA-01";
const YARD: &str = "conformance/yard/tests/shared.rs";
const BARN: &str = "conformance/barn/tests/shared.rs";

const IN_FULL: &str = r#"use conformance_register::{measured, report};

#[test]
fn shared() {
    for value in measured("north") {
        report("SHA-01", "drops from the north valve", value);
    }
}
"#;

const COMPUTED: &str = r#"use conformance_register::{measured, report};

#[test]
fn shared() {
    let side = "south";
    for value in measured(side) {
        report("SHA-01", &format!("drops from the {side} valve"), value);
    }
}
"#;

/// Whose quantity is computed, and the side that each package measures. The barn is slow.
#[derive(Clone, Copy)]
struct Shared {
    name: &'static str,
    yard: &'static str,
    barn: &'static str,
}

const BOTH_WAYS: [Shared; 2] = [
    Shared { name: "the slow package computes its quantity", yard: "north", barn: "south" },
    Shared { name: "the quick package computes its quantity", yard: "south", barn: "north" },
];

impl Shared {
    /// Everything is in order, but for these values.
    fn plant(self, f: &Folder, yard: &str, barn: &str) -> Planted {
        write(f, &[], &[])?;
        say(f, "", "", SLOW)?;
        let test = |side: &str| if side == "north" { IN_FULL } else { COMPUTED }.to_string();
        put(f, [(self.yard, test(self.yard), yard), (self.barn, test(self.barn), barn)])
    }
}

/// The side, the test and the value of the yard and of the barn.
fn put(f: &Folder, two: [(&str, String, &str); 2]) -> Planted {
    for (path, (side, text, value)) in [YARD, BARN].into_iter().zip(two) {
        // Cargo builds a file again that was written again.
        if !f.read(path).is_ok_and(|old| old == text) {
            f.write(path, &text)?;
        }
        f.add("values.txt", &format!("{side}:{value}\n"))?;
    }
    let row = |side: &str| {
        format!(
            "[[check]]\nid = \"{ID}\"\nquantity = \"{}\"\nat_most = 2\nunit = \"\"\nsource = \"docs/tech/07\"\nvenue = \"component test\"\nstate = \"passing\"\nnote = \"By judgment.\"\n\n",
            quantity(side)
        )
    };
    f.add(ROWS, &format!("{}{}", row("north"), row("south")))
}

/// Adds the shared id to a folder that is in order otherwise. Both packages write their quantity out in full, the yard that
/// of the north valve and the barn that of the south valve.
pub fn in_full(f: &Folder, yard: &str, barn: &str) -> Planted {
    put(f, [("north", IN_FULL.into(), yard), ("south", IN_FULL.replace("north", "south"), barn)])
}

fn quantity(side: &str) -> String {
    format!("drops from the {side} valve")
}

pub fn add(cases: &mut Cases) {
    for shared in BOTH_WAYS {
        judged(cases, shared);
        told(cases, shared);
    }
    cases.use_command(&["conform"]);
}

/// What the tests of the later cases don't expect.
pub fn remove(f: &Folder) -> Planted {
    [YARD, BARN].iter().try_for_each(|path| f.remove(path))
}

fn judged(cases: &mut Cases, shared: Shared) {
    let Shared { name, .. } = shared;
    let with = |yard: &'static str, barn: &'static str| move |f: &Folder| shared.plant(f, yard, barn);
    cases.use_command(&["conform"]);
    cases.honest(&format!("a shared id, and {name}"), with("1", "1"));
    cases.fault(&format!("a shared id, {name}, and the quick one fails"), &[ID], with("3", "1"));
    cases.fault(&format!("a shared id, {name}, and the slow one fails"), &[ID], with("1", "3"));
    cases.fault(&format!("a shared id, {name}, and the quick one says nothing"), &[ID], with("", "1"));
    cases.fault(&format!("a shared id, {name}, and the slow one says nothing"), &[ID], with("1", ""));
    cases.use_command(&["conform", ID]);
    cases.honest(&format!("a shared id that was asked for, and {name}"), with("1", "1"));
    cases.fault(&format!("a shared id that was asked for, {name}, and the slow one fails"), &[ID], with("1", "3"));

    cases.use_command(&["conform", "--slow"]);
    cases.honest(&format!("only the slow package of a shared id, and {name}"), with("1", "1"));
    cases.honest(&format!("only the slow package of a shared id, {name}, and the quick one would fail"), with("3", "1"));
    cases.fault(&format!("only the slow package of a shared id, {name}, and it fails"), &[ID], with("1", "3"));
    cases.fault(&format!("only the slow package of a shared id, {name}, and it says nothing"), &[ID], with("1", ""));

    cases.use_command(&["conform", "--quick"]);
    cases.honest(&format!("only the quick package of a shared id, {name}, and the slow one would fail"), with("1", "3"));
    cases.fault(&format!("only the quick package of a shared id, {name}, and it fails"), &[ID], with("3", "1"));
    cases.fault(&format!("only the quick package of a shared id, {name}, and it says nothing"), &[ID], with("", "1"));
}

/// The file of results gives each machine the rows that it measured.
fn told(cases: &mut Cases, shared: Shared) {
    let Shared { name, yard, barn } = shared;
    let mut told = |case: &str, words: &'static [&'static str], barn_value: &'static str, wanted: Vec<(&'static str, &'static str, f64)>| {
        let ask = move |f: &Folder| {
            let words: Vec<String> = words.iter().map(ToString::to_string).collect();
            let outcome = xtask(f, &words)?;
            Ok(match entries(f, &outcome.told()) {
                Ok(list) => compare(&list, &wanted),
                Err(wrong) => vec![wrong],
            })
        };
        cases.asked(&format!("results: {case}, and {name}"), true, move |f| shared.plant(f, "1.5", barn_value), ask);
    };
    const SLOWLY: &[&str] = &["conform", "--slow"];
    told("a shared id", &["conform"], "1", vec![(yard, "holds", 1.5), (barn, "holds", 1.0)]);
    told("a shared id whose slow one fails", &["conform"], "3", vec![(yard, "holds", 1.5), (barn, "broken", 3.0)]);
    told("only the slow package of a shared id", SLOWLY, "1", vec![(barn, "holds", 1.0)]);
    told("only the slow package of a shared id, and it fails", SLOWLY, "3", vec![(barn, "broken", 3.0)]);
    told("only the quick package of a shared id", &["conform", "--quick"], "1", vec![(yard, "holds", 1.5), (barn, "not here", f64::NAN)]);
}

/// The rows of the shared id have to be these and no others.
pub fn compare(list: &[Value], wanted: &[(&str, &str, f64)]) -> Vec<Wrong> {
    let of_it: Vec<&Value> = list.iter().filter(|entry| entry["id"] == ID).collect();
    let mut wrong = Vec::new();
    for (side, verdict, value) in wanted {
        let found: Vec<&&Value> = of_it.iter().filter(|entry| entry["quantity"] == quantity(side)).collect();
        // What stands for the values that nobody measured, the documents don't say.
        let right = |entry: &Value| entry["verdict"] == *verdict && (*verdict == "not here" || entry["values"] == serde_json::json!([value]));
        if !matches!(found[..], [entry] if right(entry)) {
            let text = format!("the {side} valve should have the verdict {verdict} and the value {value}, but the file says {of_it:?}");
            let hidden = *verdict != "holds" && found.iter().any(|entry| entry["verdict"] == "holds");
            wrong.push(if hidden { Wrong::LetThrough(text) } else { Wrong::Refused(text) });
        }
    }
    let known = |entry: &Value| wanted.iter().any(|(side, ..)| entry["quantity"] == quantity(side));
    // Another machine measures these. An entry from here could speak for it.
    wrong.extend(of_it.iter().filter(|entry| !known(entry)).map(|entry| Wrong::LetThrough(format!("not from the slow package: {entry}"))));
    wrong
}
