#!/bin/sh
set -eu

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
  echo "usage: $0 <current-upstream-base> <next-upstream-base> [custom-tip]" >&2
  exit 2
fi

current_base=$1
next_base=$2
custom_tip=${3:-HEAD}
upstream_files=$(mktemp -t codex-chat-tree-upstream.XXXXXX)
custom_files=$(mktemp -t codex-chat-tree-custom.XXXXXX)
overlap_files=$(mktemp -t codex-chat-tree-overlap.XXXXXX)
trap 'rm -f "$upstream_files" "$custom_files" "$overlap_files"' EXIT HUP INT TERM

git diff --name-only "$current_base..$next_base" | LC_ALL=C sort -u > "$upstream_files"
git diff --name-only "$current_base..$custom_tip" | LC_ALL=C sort -u > "$custom_files"
comm -12 "$upstream_files" "$custom_files" > "$overlap_files"

echo "Current upstream base: $current_base"
echo "Next upstream base:    $next_base"
echo "Custom tip:            $custom_tip"
echo "Upstream changed files: $(wc -l < "$upstream_files" | tr -d ' ')"
echo "Custom touched files:   $(wc -l < "$custom_files" | tr -d ' ')"
echo "Files requiring review: $(wc -l < "$overlap_files" | tr -d ' ')"

if [ -s "$overlap_files" ]; then
  echo
  echo "Review these overlapping files:"
  cat "$overlap_files"
else
  echo
  echo "No file-level overlap. Apply the patch stack and run the contract tests."
fi
