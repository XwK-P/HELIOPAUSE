//! REN-02: what is drawn or read off an instrument can't send a command (docs/tech/03, section 2).

use conformance_core_rules::{copy, depend, put_back};
use conformance_register::report;
use conformance_rules_planting::{Cases, Folder, Planted, ready};

/// The manifests that a case may change.
const MANIFESTS: [&str; 8] = [
    "crates/helio-render/Cargo.toml",
    "crates/helio-render-plume/Cargo.toml",
    "crates/helio-render-sky/Cargo.toml",
    "crates/helio-tiles/Cargo.toml",
    "crates/helio-view/Cargo.toml",
    "crates/helio-seen/Cargo.toml",
    "crates/helio-shot/Cargo.toml",
    "crates/helio-belief/Cargo.toml",
];
const DRAWN: [&str; 4] = ["helio-render", "helio-tiles", "helio-view", "helio-seen"];
const FORBIDDEN: [&str; 2] = ["helio-command", "helio-core"];

#[test]
fn nothing_that_is_drawn_knows_a_command() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["deps"]);
    for name in DRAWN {
        for other in FORBIDDEN {
            needs(&mut cases, false, name, &format!("{other}.workspace = true"));
        }
    }
    other_words(&mut cases);
    other_kinds(&mut cases);
    by_way_of_another(&mut cases);
    honest(&mut cases);
    let tally = cases.run_in_turn(&copy());
    report("REN-02", "forbidden dependencies let through", f64::from(tally.let_through));
    report("REN-02", "honest manifests refused", f64::from(tally.refused));
}

fn needs(cases: &mut Cases, honest: bool, name: &'static str, line: &str) {
    let (title, line) = (format!("{name} with {line:?}"), line.to_owned());
    changed(cases, honest, &title, name, move |f| depend(f, name, &line));
}

/// The complaint has to name the crate.
fn changed(cases: &mut Cases, honest: bool, title: &str, name: &'static str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
    let change = move |f: &Folder| {
        put_back(f, &MANIFESTS)?;
        change(f)
    };
    if honest { cases.honest(title, change) } else { cases.fault(title, &[name], change) }
}

/// Cargo knows several ways to say the same, and a part of a crate follows its rules (docs/tech/01, section 3).
fn other_words(cases: &mut Cases) {
    needs(cases, false, "helio-view", "helio-command = { path = \"../helio-command\" }");
    needs(cases, false, "helio-seen", "orders = { package = \"helio-command\", path = \"../helio-command\" }");
    needs(cases, false, "helio-render", "helio-core = { workspace = true, optional = true }");
    for (name, table) in [
        ("helio-tiles", "[dependencies.helio-core]\nworkspace = true"),
        ("helio-render", "[target.'cfg(windows)'.dependencies]\nhelio-command.workspace = true"),
    ] {
        let title = format!("{name} with a table of its own, {table:?}");
        changed(cases, false, &title, name, move |f| f.add(&format!("crates/{name}/Cargo.toml"), &format!("\n{table}\n")));
    }
    needs(cases, false, "helio-render-plume", "helio-command.workspace = true");
    needs(cases, false, "helio-render-sky", "helio-core.workspace = true");
}

/// Adds a table that these manifests don't have.
fn table(folder: &Folder, name: &str, table: &str, need: &str) -> Planted {
    folder.add(&format!("crates/{name}/Cargo.toml"), &format!("\n[{table}]\n{need}.workspace = true\n"))
}

/// A crate depends on what its own tests and its build script need too, and `cargo xtask deps` compares every manifest with one table
/// (docs/tech/01, section 3).
fn other_kinds(cases: &mut Cases) {
    for (name, kind, need) in [
        ("helio-view", "dev-dependencies", "helio-command"),
        ("helio-tiles", "dev-dependencies", "helio-core"),
        ("helio-seen", "build-dependencies", "helio-command"),
        ("helio-render", "build-dependencies", "helio-core"),
        // By way of another.
        ("helio-view", "dev-dependencies", "helio-procedure"),
        ("helio-seen", "build-dependencies", "helio-world"),
    ] {
        changed(cases, false, &format!("{name} with {need} in its {kind}"), name, move |f| table(f, name, kind, need));
    }
}

/// "None depends on `helio-command` or `helio-core`, and none on a crate that brings one of them along" (docs/tech/03, section 2).
fn by_way_of_another(cases: &mut Cases) {
    needs(cases, false, "helio-view", "helio-procedure.workspace = true");
    needs(cases, false, "helio-seen", "helio-world.workspace = true");
    needs(cases, false, "helio-tiles", "helio-save.workspace = true");
    changed(cases, false, "helio-view with helio-belief, which needs helio-procedure", "helio-view", |f| {
        depend(f, "helio-belief", "helio-procedure.workspace = true")?;
        depend(f, "helio-view", "helio-belief.workspace = true")
    });
}

fn honest(cases: &mut Cases) {
    changed(cases, true, "nothing planted", "", |_| Ok(()));
    needs(cases, true, "helio-render", "helio-view.workspace = true");
    needs(cases, true, "helio-tiles", "helio-terrain.workspace = true");
    needs(cases, true, "helio-view", "helio-belief.workspace = true");
    needs(cases, true, "helio-seen", "helio-ephemeris.workspace = true");
    changed(cases, true, "helio-seen with helio-ephemeris in its dev-dependencies", "", |f| table(f, "helio-seen", "dev-dependencies", "helio-ephemeris"));
    // What another crate's own tests need doesn't come along with it.
    changed(cases, true, "helio-view with helio-belief, whose own tests need helio-command", "", |f| {
        table(f, "helio-belief", "dev-dependencies", "helio-command")?;
        depend(f, "helio-view", "helio-belief.workspace = true")
    });
    needs(cases, true, "helio-view", "# Never helio-command.workspace = true");
    // It takes pictures, so it stands beside a crate that is drawn, and may see everything.
    needs(cases, true, "helio-shot", "helio-command.workspace = true");
}
