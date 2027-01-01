#!/usr/bin/env bash
# Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
# Needs GH_TOKEN and GITHUB_REPOSITORY.
set -euo pipefail
store=Natzxdev/OrityRust-Mod-Builds

# Whether the store has tried every mod for commit $1.
ready() {
  local builds state status active
  builds=$(curl -fsSL "https://github.com/$store/releases/download/store/builds.json") || return 1
  jq -e --arg b "$1" 'any(.builds[]; .build == $b)' <<< "$builds" > /dev/null || { echo "  not in the store yet"; return 1; }
  # prebuild.yml starts a build for every mod; the newest run for this commit counts.
  state=$(gh api "repos/$store/actions/workflows/prebuild.yml/runs?per_page=100" \
    --jq "[.workflow_runs[] | select(.display_title == \"prebuild for $1\")][0] | .conclusion // \"running\"") || return 1
  [ "$state" = success ] || { echo "  prebuild: ${state:-not started}"; return 1; }
  # And those builds are over.
  for status in queued in_progress waiting pending requested; do
    active=$(gh api --paginate "repos/$store/actions/workflows/build.yml/runs?status=$status&per_page=100" \
      --jq ".workflow_runs[] | select(.display_title | endswith(\" for $1\")) | .id") || return 1
    [ -z "$active" ] || { echo "  mods still compiling"; return 1; }
  done
}

gh api "repos/$GITHUB_REPOSITORY/releases?per_page=20" \
  --jq '.[] | select(.draft) | [.id, .tag_name, ((.body // "") | capture("<!-- waits-for-mods:(?<c>[0-9a-f]{40}) -->").c)] | @tsv' |
while IFS=$'\t' read -r id tag commit; do
  echo "$tag ($commit)"
  ready "$commit" || continue
  body=$(gh api "repos/$GITHUB_REPOSITORY/releases/$id" --jq .body | sed '/^<!-- waits-for-mods:/d')
  # GitHub refuses (422) to make a pre-release the latest one.
  pre=$(gh api "repos/$GITHUB_REPOSITORY/releases/$id" --jq .prerelease)
  latest=true
  [ "$pre" = true ] && latest=false
  gh api -X PATCH "repos/$GITHUB_REPOSITORY/releases/$id" -F draft=false -f make_latest=$latest -f body="$body" > /dev/null
  echo "  published"
done
