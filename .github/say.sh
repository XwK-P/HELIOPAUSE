#!/usr/bin/env bash
# Puts an answer of the merge job on a commit, where GitHub shows it: say.sh <commit> <state> <words>
set -euo pipefail
echo "$3"
words=$(head -n 1 <<< "$3" | tr -cd '[:print:]' | cut -c 1-130)
gh api "repos/$GITHUB_REPOSITORY/statuses/$1" -f context="merge job" -f state="$2" -f description="$words" -f target_url="$RUN" --silent
