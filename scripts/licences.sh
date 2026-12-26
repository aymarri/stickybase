#!/usr/bin/env bash
# Writes src/licences.txt, which the app shows under Help, Licences.
# Run it after changing a library or font. Needs: cargo install cargo-about --features cli
set -euo pipefail
cd "$(dirname "$0")/.."
out=src/licences.txt
{
  echo "FONTS"
  for font in nunito lora patrick-hand jetbrains-mono; do
    printf '\n------------------------------------------------------------\n%s\n\n' "$font"
    cat "node_modules/@fontsource/$font/LICENSE"
  done
  printf '\n\nLIBRARIES\n\n------------------------------------------------------------\n@tauri-apps/api\n\n'
  cat node_modules/@tauri-apps/api/LICENSE-MIT
  (cd src-tauri && cargo about generate --locked about.hbs)
} | sed 's/[[:space:]]*$//' | cat -s > "$out.new"
mv "$out.new" "$out"
wc -c "$out"
