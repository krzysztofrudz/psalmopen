#!/usr/bin/env bash
set -euo pipefail

repo="repos/$GITHUB_REPOSITORY"
head=$(git rev-parse "$GITHUB_SHA^2")
tree=$(git rev-parse "$GITHUB_SHA^{tree}")

# A merged PR may no longer be listed in the workflow run's pull_requests.
pr=$(gh api "$repo/commits/$GITHUB_SHA/pulls" |
  jq -er --arg repo "$GITHUB_REPOSITORY" --arg head "$head" --arg sha "$GITHUB_SHA" '
    map(select(.merged_at and .merge_commit_sha == $sha and .base.ref == "main"
      and .head.repo.full_name == $repo and .head.ref == "develop" and .head.sha == $head))
    | if length == 1 then .[0].number else error("Expected a merged develop to main PR") end')

artifact="release-$pr-$tree"
runs=$(gh api "$repo/actions/workflows/ci.yml/runs?event=pull_request&head_sha=$head&status=success" |
  jq -r --arg repo "$GITHUB_REPOSITORY" '.workflow_runs[]
    | select(.head_repository.full_name == $repo and .head_branch == "develop") | .id')
for run in $runs; do
  if gh api "$repo/actions/runs/$run/artifacts" |
    jq -e --arg name "$artifact" 'any(.artifacts[]; .name == $name and .expired == false)' >/dev/null; then
    echo "run=$run" >> "$GITHUB_OUTPUT"
    echo "artifact=$artifact" >> "$GITHUB_OUTPUT"
    exit 0
  fi
done
echo "::error::No successful PR build with an unexpired $artifact for $head" >&2
exit 1
