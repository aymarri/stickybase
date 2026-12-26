#!/usr/bin/env bash
# The version of the app. It is written down in one place, src-tauri/Cargo.toml.
set -euo pipefail
sed -n 's/^version = "\(.*\)"$/\1/p' "$(dirname "$0")/../src-tauri/Cargo.toml" | head -1
