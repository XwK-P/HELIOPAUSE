//! What a workflow file may hold (docs/tech/07, section 7). It reads lines and not YAML, so it asks for one plain form and
//! refuses every other: a word in a form that it doesn't know is a word that it can't judge.

/// Where GitHub looks for them.
pub const FOLDER: &str = ".github/workflows/";
/// GitHub's own machines, all free for a public repository. A machine of ours must never be named: it would run code that
/// nobody has read yet.
const MACHINES: [&str; 4] = ["ubuntu-24.04", "ubuntu-24.04-arm", "windows-2025", "macos-15"];
/// Other people's steps that we use, all three from GitHub.
const ACTIONS: [&str; 3] = ["actions/checkout", "actions/upload-artifact", "actions/download-artifact"];
/// Words that open a way we don't want, and why.
const NEVER: [(&str, &str); 6] = [
    ("pull_request_target", "it runs with our rights for a stranger, and without anyone's approval"),
    ("workflow_run", "it runs with our rights after a stranger's run"),
    ("issue_comment", "anyone can comment, so anyone could start it"),
    ("secrets", "no job gets one, because it may run a stranger's code"),
    ("self-hosted", "no machine of ours is registered with GitHub"),
    ("workflow_call", "a job must show here what it runs on"),
];
const CACHE: &str = "cache-mode: none";

/// What is wrong with one file, each with its line.
pub fn problems(path: &str, text: &str) -> Vec<String> {
    let lines = || text.lines().enumerate().filter(|(_, line)| !line.trim_start().starts_with('#'));
    let mut found = Vec::new();
    for (i, line) in lines() {
        let mut say = |what: String| found.push(format!("{path}:{}: {what}", i + 1));
        let plain = value(line);
        for (word, why) in NEVER.into_iter().filter(|(word, _)| holds(line, word)) {
            say(format!("`{word}` may not stand here, because {why}"));
        }
        if holds(line, "runs-on") && !plain.is_some_and(|(key, value)| key == "runs-on" && MACHINES.contains(&value)) {
            say(format!("write `runs-on: ` and one of GitHub's machines on a line of its own, with nothing computed: {}", MACHINES.join(", ")));
        }
        if is_key(line, "uses") && !plain.is_some_and(|(key, value)| key == "uses" && is_ours(value)) {
            say(format!("write `uses: ` and one of {}, with @ and the 40 digits of its commit", ACTIONS.join(", ")));
        }
        if holds(line, "cache-mode") && plain != Some(("cache-mode", "none")) {
            say(format!("write `{CACHE}`. What a run leaves in the cache, a later one would run"));
        }
    }
    if !lines().any(|(_, line)| line.trim_end() == CACHE) {
        found.push(format!("{path}: needs a line `{CACHE}` that isn't indented, so that no job can leave something for a later one"));
    }
    found
}

/// What follows a word in a line, for each place where it stands by itself.
fn after<'a>(line: &'a str, word: &'a str) -> impl Iterator<Item = &'a str> {
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    line.match_indices(word).map(|(at, _)| line.split_at(at)).filter_map(move |(before, rest)| {
        let rest = &rest[word.len()..];
        (!before.ends_with(part) && !rest.starts_with(part)).then_some(rest)
    })
}

fn holds(line: &str, word: &str) -> bool {
    after(line, word).next().is_some()
}

/// A word that is a key in any form, also in quotes or before a space.
fn is_key(line: &str, word: &str) -> bool {
    after(line, word).any(|rest| rest.trim_start_matches(['"', '\'', ' ']).starts_with(':'))
}

/// The key and the value of a line in the plain form, without a remark behind it.
fn value(line: &str) -> Option<(&str, &str)> {
    let line = line.split(" #").next()?.trim();
    line.strip_prefix("- ").unwrap_or(line).split_once(": ").map(|(key, value)| (key, value.trim()))
}

fn is_ours(action: &str) -> bool {
    action.split_once('@').is_some_and(|(name, commit)| ACTIONS.contains(&name) && commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "on:\n  workflow_dispatch:\ncache-mode: none\njobs:\n  a:\n    # not self-hosted\n    runs-on: ubuntu-24.04 # free\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n      - run: cargo xtask verify\n    permissions:\n      statuses: read\n";

    #[test]
    fn a_plain_file_passes_and_every_other_form_is_refused() {
        assert_eq!(problems("a.yml", GOOD), [""; 0]);
        for (from, to) in [
            ("runs-on: ubuntu-24.04 # free", "runs-on: [self-hosted, linux]"),
            ("runs-on: ubuntu-24.04", "runs-on: our-mac"),
            ("runs-on: ubuntu-24.04", "runs-on:\n      group: ours"),
            ("runs-on: ubuntu-24.04", "runs-on: ${{ matrix.machine }}"),
            ("runs-on: ubuntu-24.04", "\"runs-on\": ubuntu-24.04"),
            ("    runs-on: ubuntu-24.04", "    {runs-on: ubuntu-24.04}"),
            ("workflow_dispatch:", "pull_request_target:"),
            ("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7"),
            ("actions/checkout", "someone/checkout"),
            ("uses: actions", "\"uses\" : actions"),
            ("cargo xtask verify", "echo ${{ secrets.KEY }}"),
            ("cache-mode: none\n", ""),
            ("    steps:", "    cache-mode: write\n    steps:"),
        ] {
            assert!(GOOD.contains(from), "{from}");
            assert!(!problems("a.yml", &GOOD.replace(from, to)).is_empty(), "{to}");
        }
    }
}
