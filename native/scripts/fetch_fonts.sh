#!/usr/bin/env bash
# Downloads the same fonts the website uses (Manrope, Sora, JetBrains Mono, Instrument Serif)
# into native/assets/fonts before compiling. Fonts are not stored in git.
set -euo pipefail
DIR="$(cd "$(dirname "$0")/.." && pwd)/assets/fonts"
mkdir -p "$DIR"
fetch() {
  local out="$DIR/$1" url="$2"
  if [ -s "$out" ]; then
    return 0
  fi
  curl -fsSL --retry 3 -o "$out" "$url"
}
fetch "Manrope.ttf" "https://github.com/google/fonts/raw/main/ofl/manrope/Manrope%5Bwght%5D.ttf"
fetch "Sora.ttf" "https://github.com/google/fonts/raw/main/ofl/sora/Sora%5Bwght%5D.ttf"
fetch "JetBrainsMono.ttf" "https://github.com/google/fonts/raw/main/ofl/jetbrainsmono/JetBrainsMono%5Bwght%5D.ttf"
fetch "InstrumentSerif-Regular.ttf" "https://github.com/google/fonts/raw/main/ofl/instrumentserif/InstrumentSerif-Regular.ttf"
fetch "InstrumentSerif-Italic.ttf" "https://github.com/google/fonts/raw/main/ofl/instrumentserif/InstrumentSerif-Italic.ttf"
ls -la "$DIR"
