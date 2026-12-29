#!/usr/bin/env bash
# Puts an answer of the merge job on a commit, where GitHub shows it: say.sh <commit> <state> <words>
# One on the change itself is the last word of the run, and the last step of the job looks whether there is one.
set -euo pipefail
echo "Said: $3"
words=$(head -n 1 <<< "$3" | tr -cd '[:print:]' | cut -c 1-130)
gh api "repos/$GITHUB_REPOSITORY/statuses/$1" -f context="merge job" -f state="$2" -f description="$words" -f target_url="$RUN" --silent
[[ $1 != "$HEAD" ]] || echo SAID=true >> "$GITHUB_ENV"
