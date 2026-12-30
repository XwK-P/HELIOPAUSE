# Working in this repository

For everyone who changes something here, person or AI. [README.md](README.md) says what lives where.

- **Everything here is public,** commit messages and the talk on a pull request too. No personal details, no keys, nothing we have no right to publish.
- **A document is the source of truth for its own subject.** When two disagree, mend that instead of working around it.
- **Whoever writes the code doesn't change the tests that judge it.** `conformance/`, `oracles/`, `goldens/`, `xtask/`, `.github/` and the rest of the list in [docs/tech/07](docs/tech/07-testing-and-build.md), section 1, are protected paths. A change to one is a pull request of its own, which may carry `docs/` and `Cargo.lock` and nothing else.
- **Before you ask for a review:** `cargo xtask verify --fast`, and `cargo xtask verify` when code changed.
- **Nobody reviews their own change.** Someone who didn't write it reads the final commit.

## How a change gets into main

You never merge by hand. The merge job puts your change together with the newest `main`, tests exactly that on GitHub's machines, and moves `main` itself. A rule on GitHub lets nothing in that the job hasn't passed, whoever asks.

**Ask for it.** When the change has been reviewed, start the job with the number of your pull request and the full id of the commit that was read:

```
gh api -X POST repos/XwK-P/HELIOPAUSE/actions/workflows/merge.yml/dispatches -f ref=main \
  -f 'inputs[change]=<number>' -f 'inputs[commit]=<full id>'
```

This says that this very commit was read and may go in. If you push while the job runs, it stops.

**A protected path** also needs the technical director's word on that exact commit, and so does a library that `xtask` is built from, when it is new or has another version. Add the link to that word. A new commit needs a new word.

```
  -f 'inputs[technical-director]=https://github.com/XwK-P/HELIOPAUSE/pull/<number>#issuecomment-<number>'
```

**A workflow file** is a protected path like any other. If `main` and your branch have both changed the same one, merge `main` into your branch first. When a change to the merge job itself goes in while you stand in line, ask again.

**Wait.** One change is tested at a time, and the others stand in line. A full run takes about 20 minutes, one that changes only text and pictures under `docs/` usually about 4. Otherwise you don't have to merge `main` into your branch unless the two conflict. The answer is the status "merge job" on your commit, with a link to the run:

```
gh api repos/XwK-P/HELIOPAUSE/commits/<full id>/status --jq '.statuses[] | [.context, .state, .description, .target_url] | @tsv'
```

Nothing tells you when it changes, so look again after 20 minutes. If the pull request shows as merged, you're done.

**If it says no,** the state tells whose turn it is:

- `failure`: something in your change. The words name the first problem, and the run shows the rest. Mend it, have the mend read, and ask again with the new commit. If only the link to the technical director's word is missing, ask again with it. If a commit of your branch shows somebody's own address, that commit has to be written anew, and one on top doesn't help.
- `error`: no verdict on your change. If the words say that the pull request or the commit isn't what you asked for, because you pushed or it is closed, ask with the right one, read again if it is new. Otherwise `main` moved or a machine was lost, and the same command does it. If it happens twice, tell whoever looks after the merge job.

**Four more things:**

- A change that is meant to alter a recorded result needs the label "alters results". Ask once without it: the refusal names the flights and shows by how much each one moved. When the reviewer has read that, set the label and ask again ([docs/tech/07](docs/tech/07-testing-and-build.md), section 3).
- Leave a row of the register that passes for the first time on `target`. The job sets it to passing.
- The job also runs the slow tests. `cargo xtask verify` leaves them out and names them, and `cargo xtask conform --slow` runs them.
- It refuses a commit that shows somebody's own email address. Use one that ends in `@users.noreply.github.com`, or `noreply@anthropic.com`.

How the job works, and why it is built like this, is in [docs/tech/07](docs/tech/07-testing-and-build.md), section 7.
