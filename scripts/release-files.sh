#!/usr/bin/env bash
# Prepares the files of a release, in the folder that holds the builds.
# Signs the Windows installer for the updater, checks that signature against the key inside
# the app, and writes latest.json, which installed copies ask for.
# Needs TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD, and minisign.
set -euo pipefail
source=$(cd "$(dirname "$0")/.." && pwd)
cd "$1"
version=$("$source/scripts/version.sh")
notes=$source/docs/releases/$version.md

# Fixed names, so that the download links in the README always work.
mv ./*-setup.exe Stickybase-Windows-Setup.exe
mv ./*.dmg Stickybase-macOS-beta.dmg

(cd "$source" && npx tauri signer sign --app-version "$version" "$OLDPWD/Stickybase-Windows-Setup.exe" >/dev/null)
signature=$(cat Stickybase-Windows-Setup.exe.sig)
rm Stickybase-Windows-Setup.exe.sig

# With the wrong key, every installed copy would refuse this release and all later ones.
check=$(mktemp -d)
jq -r .plugins.updater.pubkey "$source/src-tauri/tauri.conf.json" | base64 -d > "$check/key.pub"
base64 -d <<< "$signature" > "$check/signature"
minisign -Vm Stickybase-Windows-Setup.exe -x "$check/signature" -p "$check/key.pub"
rm -r "$check"

jq -n --arg version "$version" --rawfile notes "$notes" --argjson changes "$("$source/scripts/changes.sh")" --arg date "$(date -u +%FT%TZ)" --arg signature "$signature" '{
  version: $version, notes: $notes, changes: $changes, pub_date: $date,
  platforms: { "windows-x86_64": {
    url: "https://github.com/aymarri/stickybase/releases/download/v\($version)/Stickybase-Windows-Setup.exe",
    signature: $signature
  } }
}' > latest.json
sha256sum Stickybase-* > SHA256SUMS.txt
