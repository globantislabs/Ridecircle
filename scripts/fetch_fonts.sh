#!/bin/bash
# Download self-hosted fonts (Stitch set: Poppins / Lato / Red Hat Mono) from Google Fonts
# into ridecircle/assets/fonts so the app never depends on a CDN (offline-first).
# Only the "latin" subset blocks are kept (UI language is English).
set -euo pipefail

FONTS_DIR="/home/z/my-project/ridecircle/assets/fonts"
UA="Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36"

download_weights() {
  local family="$1"   # e.g. "Poppins"
  local weights="$1"  # unused placeholder
  local w="$2"        # e.g. "400;600"
  local css
  css=$(curl -s --max-time 30 -A "$UA" "https://fonts.googleapis.com/css2?family=${family// /+}:wght@${w}&display=swap")
  # Parse: for each latin @font-face block, get weight + url
  awk '
    /^\/\* [a-z-]+ \*\/$/ { subset=$2 }
    /font-weight:/ { gsub(/[^0-9]/,"",$2); weight=$2 }
    /url\(/ && /woff2/ {
      match($0, /https:[^)]+\.woff2/)
      url=substr($0, RSTART, RLENGTH)
      if (subset == "latin" && url != "") print weight, url
    }
  ' <<< "$css" | while read -r weight url; do
    local out="$FONTS_DIR/${family// /}-${weight}.woff2"
    curl -s --max-time 60 -o "$out" "$url"
    echo "saved $out ($(stat -c%s "$out") bytes)"
  done
}

download_weights "Poppins" "400;500;600;700;800"
download_weights "Lato" "400;700"
download_weights "Red Hat Mono" "400;600;700"

echo "--- final ---"
ls -la "$FONTS_DIR"
