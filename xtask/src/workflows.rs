//! What a workflow file may hold (docs/tech/07, section 7). YAML has many ways to write one thing, and GitHub reads it with
//! another program than we could. So this knows one plain form, line by line, and refuses every line in another: a word in
//! a form that it doesn't know is a word that it can't judge. GitHub takes a key only in the letters it is documented in
//! (`MappingDefinition` in github.com/actions/runner), so one in capitals does nothing.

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
const NEVER: [(&str, &str); 8] = [
    ("pull_request_target", "it runs with our rights for a stranger, and without anyone's approval"),
    ("workflow_run", "it runs with our rights after a stranger's run"),
    ("issue_comment", "anyone can comment, so anyone could start it"),
    ("secrets", "no job gets one, because it may run a stranger's code"),
    ("self-hosted", "no machine of ours is registered with GitHub"),
    ("workflow_call", "a job must show here what it runs on"),
    ("write-all", "a job names each thing that it may write"),
    ("bash_env", "it names a script that runs before every other"),
];
/// Lines that every file has, and why.
const NEEDED: [(&str, &str, &str); 2] =
    [("cache-mode", "none", "so that no job can leave something for a later one"), ("permissions", "{}", "so that a job may only do what it names itself")];
/// Keys that bring other people's programs along, or another reader for a script than bash.
const FOREIGN: [&str; 3] = ["container", "services", "shell"];
/// What builds code, or runs some that was built here. The scripts of the repository do both, but for the one that only
/// tells GitHub how a change did.
const BUILDS: [&str; 3] = ["cargo", "rustc", "xtask"];
const SPEAKS: &str = ".github/say.sh";
/// YAML takes these for the end of a line, and most readers don't. A carriage return belongs before a line feed.
const ODD_ENDS: [char; 4] = ['\r', '\u{85}', '\u{2028}', '\u{2029}'];
/// How a script begins that stands in the lines below. No other key may have such a value, or it could hold what a job may
/// write.
const BLOCKS: [&str; 4] = ["|", "|-", ">", ">-"];

type Problems = Vec<(usize, String)>;

/// One line that is no remark.
struct Line<'a> {
    number: usize,
    text: &'a str,
    what: What<'a>,
}

enum What<'a> {
    /// `key: value` or `- key: value`, with the place where the key begins.
    Key { column: usize, in_list: bool, key: &'a str, value: &'a str },
    /// `- value`
    Entry,
    /// Of a script or another text below a key.
    Text,
}

impl<'a> Line<'a> {
    fn top(&self) -> Option<(&'a str, &'a str)> {
        match self.what {
            What::Key { column: 0, key, value, .. } => Some((key, value)),
            _ => None,
        }
    }
}

/// What is wrong with one file, each with its line.
pub fn problems(path: &str, text: &str) -> Vec<String> {
    let odd = text.lines().enumerate().filter(|(_, line)| line.contains(ODD_ENDS));
    let mut found: Problems =
        odd.map(|(i, _)| (i + 1, "holds a sign that YAML takes for the end of a line. Begin a new line there, or take it out".into())).collect();
    let lines = lines(text, &mut found);
    found.extend(lines.iter().flat_map(|line| wrong(line).into_iter().map(|what| (line.number, what))));
    found.extend(starts(&lines));
    found.extend(jobs(&lines));
    for (needed, value, why) in NEEDED {
        let said: Vec<usize> = lines.iter().filter(|line| line.top().is_some_and(|(key, _)| key == needed)).map(|line| line.number).collect();
        if said.len() != 1 || !lines.iter().any(|line| line.top() == Some((needed, value))) {
            found.push((said.last().copied().unwrap_or(1), format!("needs one line `{needed}: {value}` that isn't indented, {why}")));
        }
    }
    found.sort();
    found.into_iter().map(|(number, what)| format!("{path}:{number}: {what}")).collect()
}

/// Every line but the empty ones and the remarks, and a problem for each in a form that isn't known.
fn lines<'a>(text: &'a str, found: &mut Problems) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    // Where the key of a text stands that goes on, and how far its first line is indented.
    let mut block: Option<(usize, Option<usize>)> = None;
    for (i, whole) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let (number, text) = (i + 1, whole.trim_start_matches(' '));
        let indent = whole.len() - text.len();
        // GitHub puts something in the place of `${{ }}` also in a script's remark.
        let is_remark = text.starts_with('#') && !text.contains("${{");
        if let Some((_, first)) = block.as_mut().filter(|(column, _)| indent > *column) {
            if indent < *first.get_or_insert(indent) {
                found.push((number, "stands further left than the first line of its text".into()));
            }
            lines.extend((!is_remark).then_some(Line { number, text, what: What::Text }));
            continue;
        }
        block = None;
        if text.starts_with('#') {
            lines.extend((!is_remark).then_some(Line { number, text, what: What::Text }));
            continue;
        }
        match form(text, indent) {
            Some(what) => {
                if let What::Key { column, value, .. } = what
                    && BLOCKS.contains(&value)
                {
                    block = Some((column, None));
                }
                lines.push(Line { number, text, what });
            }
            None => found.push((
                number,
                "write `key: value`, `- key: value`, `- value`, or a script below `run: |`. A value stands whole on its line, without a second colon before a space, `&`, `*` or `!` before it, or a backslash in its quotes".into(),
            )),
        }
    }
    lines
}

/// Takes a line apart that belongs to no script.
fn form(text: &str, indent: usize) -> Option<What<'_>> {
    let rest = text.strip_prefix("- ").map(|rest| rest.trim_start_matches(' '));
    let (in_list, rest) = (rest.is_some(), rest.unwrap_or(text));
    let is_key = |key: &str| !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    match rest.split_once(':').filter(|(key, after)| is_key(key) && (after.is_empty() || after.starts_with(' '))) {
        Some((key, after)) => {
            let value = value(after.trim()).filter(|value| key == "run" || !BLOCKS.contains(value))?;
            Some(What::Key { column: indent + text.len() - rest.len(), in_list, key, value })
        }
        None => value(rest.trim()).filter(|value| in_list && !value.is_empty() && !BLOCKS.contains(value)).map(|_| What::Entry),
    }
}

/// A value without the remark behind it, if it is one that ends on its line.
fn value(text: &str) -> Option<&str> {
    if let Some(quote) = text.chars().next().filter(|c| ['"', '\''].contains(c)) {
        let end = 2 + text[1..].find(quote)?;
        let (value, after) = text.split_at(end);
        let after = after.trim_start();
        return (!(quote == '"' && value.contains('\\')) && (after.is_empty() || after.starts_with('#') && text[end..].starts_with(' '))).then_some(value);
    }
    let text = if text.starts_with('#') { "" } else { text.split(" #").next()?.trim_end() };
    if ["", "{}"].contains(&text) || BLOCKS.contains(&text) {
        return Some(text);
    }
    if let Some(words) = text.strip_prefix('[').and_then(|text| text.strip_suffix(']')) {
        let is_word = |word: &str| word.chars().all(|c| c.is_ascii_alphanumeric() || " _-./".contains(c));
        let bare = |word: &str| ['"', '\''].iter().find_map(|quote| word.strip_prefix(*quote)?.strip_suffix(*quote)).unwrap_or(word).to_owned();
        return words.split(',').all(|word| is_word(&bare(word.trim()))).then_some(text);
    }
    let is_plain = !text.starts_with(|c| "&*!|>%@`{}[],?:".contains(c)) && !text.starts_with("- ") && text != "-";
    (is_plain && !text.contains(": ") && !text.ends_with(':')).then_some(text)
}

/// What is wrong with one line by itself.
fn wrong(line: &Line) -> Vec<String> {
    let small = line.text.to_lowercase();
    let never = NEVER.into_iter().filter(|(word, _)| holds(&small, word)).map(|(word, why)| format!("`{word}` may not stand here, because {why}"));
    let mut found: Vec<String> = never.collect();
    if ["\\x", "\\u", "\\U"].iter().any(|code| line.text.contains(code)) {
        found.push("write letters as themselves and not by their number, or no one sees what stands here".into());
    }
    let said = match line.what {
        What::Key { key, value, .. } => (key, value),
        _ => ("", ""),
    };
    if line.text.contains("${{") && (said.0 == "run" || matches!(line.what, What::Text)) {
        found.push("GitHub puts its text in here before bash reads the script, so a title could become a command. Hand it over in `env`".into());
    }
    if matches!(line.what, What::Text) {
        return found;
    }
    if FOREIGN.contains(&said.0) && said != ("shell", "bash") {
        found.push(format!("`{}` may not stand here. A job runs on one of GitHub's machines as it is, and its scripts are for bash", said.0));
    }
    if holds(line.text, "runs-on") && !(said.0 == "runs-on" && MACHINES.contains(&said.1)) {
        found.push(format!("write `runs-on: ` and one of GitHub's machines on a line of its own, with nothing computed: {}", MACHINES.join(", ")));
    }
    if holds(line.text, "uses") && !(said.0 == "uses" && is_ours(said.1)) {
        found.push(format!("write `uses: ` and one of {}, with @ and the 40 digits of its commit", ACTIONS.join(", ")));
    }
    if holds(line.text, "cache-mode") && said != ("cache-mode", "none") {
        found.push("write `cache-mode: none`. What a run leaves in the cache, a later one would run".into());
    }
    found
}

/// The lines below a key that isn't indented, up to the next such key.
fn below<'a, 'b>(lines: &'b [Line<'a>], at: usize) -> &'b [Line<'a>] {
    let under = &lines[at + 1..];
    &under[..under.iter().position(|line| line.top().is_some()).unwrap_or(under.len())]
}

/// Looks at what starts the file: the lines right under `on:`.
fn starts(lines: &[Line]) -> Problems {
    let form = format!("write one line `on:` and under it only {}, each on a line of its own", STARTS.join(", "));
    let all: Vec<usize> = (0..lines.len()).filter(|at| lines[*at].top().is_some_and(|(key, _)| key == "on")).collect();
    let [at] = all[..] else { return vec![(all.last().map_or(1, |at| lines[*at].number), form)] };
    let under = below(lines, at);
    let first = under.first().map_or(0, Line::column);
    let is_known = |line: &Line| matches!(line.what, What::Key { in_list: false, key, .. } if STARTS.contains(&key));
    let wrong = under.iter().filter(|line| line.column() <= first && !is_known(line)).map(|line| line.number);
    let none = (under.is_empty() || lines[at].top() != Some(("on", ""))).then_some(lines[at].number);
    wrong.chain(none).map(|number| (number, form.clone())).collect()
}

/// A job that may write must not run what the repository, or a library that it names, brings along.
fn jobs(lines: &[Line]) -> Problems {
    let all: Vec<usize> = (0..lines.len()).filter(|at| lines[*at].top().is_some_and(|(key, _)| key == "jobs")).collect();
    let form = || "write one line `jobs:` and under it each job, as its name and a colon on a line of their own".to_owned();
    let [at] = all[..] else { return vec![(all.last().map_or(1, |at| lines[*at].number), form())] };
    let under = below(lines, at);
    let first = under.first().map_or(0, Line::column);
    let mut found: Problems = (lines[at].top() != Some(("jobs", ""))).then(|| (lines[at].number, form())).into_iter().collect();
    let heads: Vec<usize> = (0..under.len()).filter(|at| under[*at].column() <= first).collect();
    for (i, head) in heads.iter().enumerate() {
        if !matches!(under[*head].what, What::Key { in_list: false, value: "", .. }) {
            found.push((under[*head].number, form()));
        }
        let job = &under[*head..heads.get(i + 1).copied().unwrap_or(under.len())];
        let may_write = job.iter().any(|line| !matches!(line.what, What::Text) && holds(&line.text.to_lowercase(), "write"));
        let is_script = |rest: &str| !rest.starts_with(char::is_alphanumeric);
        let runs = |text: &str| BUILDS.iter().any(|word| holds(text, word)) || text.replace(SPEAKS, "").split(".sh").skip(1).any(is_script);
        found.extend(job.iter().filter(|line| may_write && runs(line.text)).map(|line| {
            (line.number, format!("this job may write, so it runs no cargo and no script of ours but {SPEAKS}. Let another job do that and hand it the result"))
        }));
    }
    found
}

impl Line<'_> {
    /// Where its key begins. Another line belongs to the one above it.
    fn column(&self) -> usize {
        match self.what {
            What::Key { column, .. } => column,
            What::Entry | What::Text => usize::MAX,
        }
    }
}

/// Whether a word stands in a line by itself.
fn holds(line: &str, word: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    line.match_indices(word).any(|(at, _)| !line[..at].ends_with(part) && !line[at + word.len()..].starts_with(part))
}

fn is_ours(action: &str) -> bool {
    action.split_once('@').is_some_and(|(name, commit)| ACTIONS.contains(&name) && commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "on:\n  workflow_dispatch:\npermissions: {}\ncache-mode: none\njobs:\n  a:\n    # not self-hosted\n    runs-on: ubuntu-24.04 # free\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n      - run: cargo xtask verify\n    permissions:\n      statuses: read\n";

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
            ("statuses: read", "statuses: write"),
            ("cargo xtask verify\n    permissions:\n      statuses: read", ".github/test.sh\n    permissions:\n      statuses: write"),
            ("statuses: read", "statuses: *w"),
            ("cargo xtask verify", "echo ${{ github.ref }}"),
            ("cargo xtask verify", "|\n          echo ${{ github.ref }}"),
            ("    steps:", "    container: someone/image\n    steps:"),
            ("    steps:", "    services:\n      a:\n        image: someone/image\n    steps:"),
            ("- run: cargo", "- shell: python\n        run: cargo"),
            ("    steps:", "    env:\n      BASH_ENV: ./a\n    steps:"),
            ("    permissions:\n      statuses: read", "    permissions: write-all"),
            ("statuses: read", "statuses: >-\n        write"),
            ("statuses: read", "- |\n        write"),
            ("permissions: {}\n", ""),
            ("permissions: {}\n", "permissions: {contents: write}\n"),
            ("on:\n", "name: \"\non:\n  push:\n\"\non:\n"),
            ("on:\n", "on:\n  push:\non:\n"),
            ("jobs:\n  a:\n", "jobs: {\n  a:\n"),
            ("    steps:\n", "    permissions: {contents: write}\n    steps: [\n  b:\n"),
            ("- run: cargo xtask verify", "- run: |\n          echo\n        uses: a/b@v1"),
        ] {
            assert!(GOOD.contains(from), "{from}");
            assert!(!problems("a.yml", &GOOD.replace(from, to)).is_empty(), "{to}");
        }
    }

    #[test]
    fn a_script_may_hold_what_yaml_reads_in_another_way() {
        let script = "|\n          : \"${A:?}\"\n          case $a in\n            *) echo 'b: c\n          d' ;;\n          esac\n          { ls *.md; } # no\n          ? x: [";
        for (from, to) in [
            ("cargo xtask verify", script),
            ("cargo xtask verify", ">-\n          a: b"),
            ("statuses: read", "statuses: write\n  b:\n    runs-on: ubuntu-24.04"),
            (
                "statuses: read\n",
                "statuses: read\n  b:\n    needs: [a, \"b\"]\n    permissions:\n      contents: write\n    env: # why\n      A: \"b: c\" # d\n    steps:\n      - run: .github/say.sh .head.sha # b\n",
            ),
            ("  workflow_dispatch:\n", "  push:\n    branches: [main, \"a\"]\n"),
        ] {
            let text = GOOD.replace(from, to).replace("cargo xtask verify", "ls");
            let text = if to == script { GOOD.replace(from, to) } else { text };
            assert_eq!(problems("a.yml", &text), [""; 0], "{to}");
        }
    }
}
