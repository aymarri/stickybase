#!/usr/bin/env bash
# What changed in every version, newest first, as JSON for latest.json. The app shows the part
# that is newer than itself. A file can repeat an older version below "New in", for apps from
# before 1.4.5, which only get to see that one file. That part is left out here.
set -euo pipefail
cd "$(dirname "$0")/../docs/releases"
for file in $(printf '%s\n' [0-9]*.md | sort -Vr); do
  sed '/^New in /,$d' "$file" | jq -Rs --arg version "${file%.md}" '{ version: $version, notes: sub("\\s+$"; "") }'
done | jq -s .
