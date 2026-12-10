#!/usr/bin/env bash
# Downloads self-hosted woff2 fonts for RideCircle via curl (sandbox proxy-safe):
# Poppins 600/700, Lato 400/700, Red Hat Mono 500 (latin subset).
set -euo pipefail

DEST="/home/z/my-project/ridecircle/assets/fonts"
mkdir -p "$DEST"
UA="Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36"

download_latin() {
  local family="$1" weight="$2" slug="$3"
  local css url
  css=$(curl -sSf -m 20 -A "$UA" "https://fonts.googleapis.com/css2?family=${family// /+}:wght@${weight}&display=swap")
  # take the url from the block whose preceding comment is "/* latin */"
  url=$(echo "$css" | awk '/\/\* latin \*\//{f=1} f && /src: url\(/{ line=$0; sub(/.*src: url\(/,"",line); sub(/\).*/,"",line); print line; exit }')
  if [ -z "$url" ]; then
    echo "FAIL: no latin url for $family $weight" >&2
    return 1
  fi
  curl -sSf -m 30 -A "$UA" "$url" -o "$DEST/$slug-$weight.woff2"
  echo "saved $slug-$weight.woff2 ($(stat -c%s "$DEST/$slug-$weight.woff2") bytes)"
}

download_latin "Poppins" 600 "poppins"
download_latin "Poppins" 700 "poppins"
download_latin "Lato" 400 "lato"
download_latin "Lato" 700 "lato"
download_latin "Red Hat Mono" 500 "red-hat-mono"

ls -la "$DEST"
