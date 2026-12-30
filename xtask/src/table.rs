//! Who may depend on whom (docs/tech/01, section 3). This file is the rule; `deps` applies it.

/// Crates of the core, in order. A crate may depend only on those before it.
pub const FOUNDATIONS: &[&str] = &[
    "helio-math",
    "helio-units",
    "helio-time",
    "helio-frames",
    "helio-packets",
    "helio-record",
    "helio-ephemeris",
    "helio-terrain",
    "helio-shape",
    "helio-content",
    "helio-data",
];
/// Physics crates may depend on foundations and never on each other.
pub const PHYSICS: &[&str] = &[
    "sim-orbit",
    "sim-propulsion",
    "sim-structure",
    "sim-atmosphere",
    "sim-control",
    "sim-thermal",
    "sim-life",
    "sim-spaceweather",
    "sim-surface",
    "sim-failure",
    "sim-industry",
    "sim-deepspace",
];
pub const CAMPAIGN: &[&str] =
    &["helio-command", "helio-procedure", "helio-belief", "helio-world", "helio-view", "helio-seen", "helio-design", "helio-sched", "helio-core"];
/// Around the core, in order. They see the whole core, except as `ONLY` says.
pub const OUTSIDE: &[&str] = &["helio-content-load", "helio-save", "helio-tiles", "helio-driver"];
pub const SHELL: &[&str] = &["helio-render", "helio-audio", "helio-ui", "helio-session"];
/// Programs and tools connect the parts and hold no rules. Nothing may depend on them.
pub const PROGRAMS: &[&str] = &["helio", "helio-game", "helio-web", "helio-shot", "helio-content-tiles", "xtask"];

/// Acceptance tests may call everything. Nothing may depend on them but the tools that run them.
pub const TESTS: &[&str] = &["conformance"];
pub const MAY_RUN_TESTS: &[&str] = &["helio"];

/// The program that judges uses one crate of ours, so that no other code can get into it.
pub const CHECKER: (&str, &str) = ("xtask", "conformance-register");

/// These see the foundations and exactly the crates named here.
pub const ONLY: &[(&str, &[&str])] = &[
    ("helio-render", &["helio-view", "helio-seen", "helio-tiles", "sim-orbit", "sim-atmosphere"]),
    ("helio-audio", &["helio-view", "helio-seen", "helio-tiles", "sim-orbit", "sim-atmosphere"]),
    ("helio-ui", &["helio-view", "helio-command", "helio-procedure"]),
];
/// These see everything their group allows but the crates named here. What is drawn, heard or read off an instrument may send no
/// command and may not know the core (docs/tech/03, REN-02).
pub const NEVER: &[(&str, &[&str])] =
    &[("helio-tiles", &["helio-command", "helio-core"]), ("helio-view", &["helio-command", "helio-core"]), ("helio-seen", &["helio-command", "helio-core"])];

/// Other people's libraries the core may use. All of them give the same bits on every machine as we use them.
pub const CORE_LIBRARIES: &[&str] = &["libm"];
/// The only crate of the core with a build script. It works out the version of the core and no number that the core counts with.
pub const MAY_BUILD: &[&str] = &["helio-core"];
/// Crates of the core that may need the standard library (docs/tech/02, RUN-15).
pub const MAY_NEED_STD: &[&str] = &["sim-surface"];
