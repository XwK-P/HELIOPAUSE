//! What a workflow file may hold (docs/tech/07, section 7). It reads lines and not YAML, so it asks for one plain form and
//! refuses every other: a word in a form that it doesn't know is a word that it can't judge.

/// Where GitHub looks for them.
pub const FOLDER: &str = ".github/workflows/";
/// What may start one: a person or a thread with the right to write, the clock, or a commit in this repository.
const STARTS: [&str; 3] = ["workflow_dispatch", "schedule", "push"];
/// GitHub's own machines, all free for a public repository. A machine of ours must never be named: it would run code that
/// nobody has read yet.
const MACHINES: [&str; 4] = ["ubuntu-24.04", "ubuntu-24.04-arm", "windows-2025", "macos-15"];
/// Other people's steps that we use, all three from GitHub.
const ACTIONS: [&str; 3] = ["actions/checkout", "actions/upload-artifact", "actions/download-artifact"];
/// Words that open a way we don't want, and why. In small letters, though GitHub takes some of them in capitals too.
const NEVER: [(&str, &str); 6] = [
    ("pull_request_target", "it runs with our rights for a stranger, and without anyone's approval"),
    ("workflow_run", "it runs with our rights after a stranger's run"),
    ("issue_comment", "anyone can comment, so anyone could start it"),
    ("secrets", "no job gets one, because it may run a stranger's code"),
    ("self-hosted", "no machine of ours is registered with GitHub"),
    ("workflow_call", "a job must show here what it runs on"),
];
const CACHE: &str = "cache-mode: none";
/// YAML takes these for the end of a line, and most readers don't. A carriage return belongs before a line feed.
const ODD_ENDS: [char; 4] = ['\r', '\u{85}', '\u{2028}', '\u{2029}'];

/// One line that is no remark, joined with the next ones if it ends with a backslash.
struct Line {
    number: usize,
    text: String,
}

impl Line {
    fn indent(&self) -> usize {
        self.text.len() - self.text.trim_start().len()
    }
}

/// What is wrong with one file, each with its line.
pub fn problems(path: &str, text: &str) -> Vec<String> {
    let lines = lines(text);
    let mut found: Vec<(usize, String)> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(ODD_ENDS))
        .map(|(i, _)| (i + 1, "holds a sign that YAML takes for the end of a line. Begin a new line there, or take it out".into()))
        .collect();
    found.extend(lines.iter().flat_map(|line| wrong(line).into_iter().map(|what| (line.number, what))));
    found.extend(starts(&lines));
    let judged = |line: &Line| value(&line.text).filter(|(key, _)| ["runs-on", "uses", "cache-mode"].contains(key)).and_then(|(key, _)| line.text.find(key));
    let goes_on = lines.windows(2).filter(|pair| judged(&pair[0]).is_some_and(|at| pair[1].indent() > at)).map(|pair| pair[1].number);
    found.extend(goes_on.map(|number| (number, "this belongs to the line before, whose value must stand on one line".into())));
    found.sort();
    let mut found: Vec<String> = found.into_iter().map(|(number, what)| format!("{path}:{number}: {what}")).collect();
    if !lines.iter().any(|line| line.text.trim_end() == CACHE) {
        found.push(format!("{path}: needs a line `{CACHE}` that isn't indented, so that no job can leave something for a later one"));
    }
    found
}

/// Without the empty ones and the remarks. GitHub puts in what stands between `${{` and `}}` also in a script's remark.
fn lines(text: &str) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    let mut goes_on = false;
    for (i, line) in text.lines().enumerate() {
        let is_remark = line.trim_start().starts_with('#') && !line.contains("${{");
        let (part, more) = line.strip_suffix('\\').map_or((line, false), |part| (part, true));
        match found.last_mut().filter(|_| goes_on) {
            Some(last) => last.text.push_str(part.trim_start()),
            None if is_remark || line.trim().is_empty() => continue,
            None => found.push(Line { number: i + 1, text: part.to_owned() }),
        }
        goes_on = more;
    }
    found
}

/// What is wrong with one line by itself.
fn wrong(Line { text, .. }: &Line) -> Vec<String> {
    let plain = value(text);
    let small = text.to_lowercase();
    let never = NEVER.into_iter().filter(|(word, _)| holds(&small, word)).map(|(word, why)| format!("`{word}` may not stand here, because {why}"));
    let mut found: Vec<String> = never.collect();
    if holds(text, "runs-on") && !plain.is_some_and(|(key, value)| key == "runs-on" && MACHINES.contains(&value)) {
        found.push(format!("write `runs-on: ` and one of GitHub's machines on a line of its own, with nothing computed: {}", MACHINES.join(", ")));
    }
    if is_key(text, "uses") && !plain.is_some_and(|(key, value)| key == "uses" && is_ours(value)) {
        found.push(format!("write `uses: ` and one of {}, with @ and the 40 digits of its commit", ACTIONS.join(", ")));
    }
    if holds(text, "cache-mode") && plain != Some(("cache-mode", "none")) {
        found.push(format!("write `{CACHE}`. What a run leaves in the cache, a later one would run"));
    }
    if ["\\x", "\\u", "\\U"].iter().any(|code| text.contains(code)) || hides_a_key(text) {
        found.push("write letters as themselves and not by their number, and a key as itself right before its colon, or no one sees what stands here".into());
    }
    found
}

/// A key behind a question mark, a colon without its key, which stands on a line before, or an alias as a key.
fn hides_a_key(text: &str) -> bool {
    let mut rest = text.trim_start();
    while let Some(entry) = rest.strip_prefix('-').filter(|entry| entry.starts_with(char::is_whitespace)) {
        rest = entry.trim_start();
    }
    let asks = rest.strip_prefix('?').is_some_and(|key| key.is_empty() || key.starts_with(char::is_whitespace));
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || "{[,".contains(c)).filter(|word| !word.is_empty()).collect();
    let is_alias = |at: usize| words[at].len() > 1 && words[at].starts_with('*');
    let is_named = (0..words.len()).any(|at| is_alias(at) && (words[at].ends_with(':') || words.get(at + 1).is_some_and(|next| next.starts_with(':'))));
    asks || rest.starts_with(':') || is_named
}

/// Looks at what starts the file: the lines right under `on:`.
fn starts(lines: &[Line]) -> Vec<(usize, String)> {
    let form = format!("write a line `on:` and under it only {}, each on a line of its own", STARTS.join(", "));
    let is_on = |line: &Line| line.indent() == 0 && line.text.split(" #").next().is_some_and(|text| text.trim_end() == "on:");
    let other = lines.iter().filter(|line| line.indent() == 0 && is_key(&line.text, "on") && !is_on(line)).map(|line| line.number);
    let Some(at) = lines.iter().position(is_on) else { return vec![(1, form)] };
    let under: Vec<&Line> = lines[at + 1..].iter().take_while(|line| line.indent() > 0).collect();
    let first = under.first().map_or(0, |line| line.indent());
    let known = |line: &Line| line.text.trim_start().split_once(':').is_some_and(|(key, _)| STARTS.contains(&key));
    let wrong = under.iter().filter(|line| line.indent() <= first && !known(line)).map(|line| line.number);
    let none = under.is_empty().then_some(lines[at].number);
    other.chain(wrong).chain(none).map(|number| (number, form.clone())).collect()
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
            ("on:\n", "on: push\n\"by hand\":\n"),
            ("  workflow_dispatch:", "  workflow_dispatch:\n  discussion:"),
            ("cargo xtask verify", "|\n          # ${{ secrets.KEY }}"),
            ("runs-on: ubuntu-24.04 # free", "runs-on: ubuntu-24.04\n      ours"),
            ("# not self-hosted", "# not\u{2028}self-hosted"),
            ("cargo xtask verify", "\"echo pull_request_\\\n          target\""),
            ("cargo xtask verify", "\"echo pull_request\\x5ftarget\""),
            ("    steps:", "    cache-mode: write\n    steps:"),
            ("- run: cargo", "- ? uses\n        : a/b@v1\n      - run: cargo"),
            ("- run: cargo", "- {\"uses\"\n        : a/b@v1}\n      - run: cargo"),
            ("- run: cargo", "- name: &u uses\n        *u : a/b@v1\n      - run: cargo"),
        ] {
            assert!(GOOD.contains(from), "{from}");
            assert!(!problems("a.yml", &GOOD.replace(from, to)).is_empty(), "{to}");
        }
    }
}
