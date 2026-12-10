#!/usr/bin/env bash
# Builds the RideCircle web bundle and deploys it next to the release server
# binary. Run from anywhere:
#   scripts/deploy.sh
set -euo pipefail

cd "$(dirname "$0")/.."

DX="${DX:-$HOME/.cargo/bin/dx}"

# No debuginfo: the dev-profile bundles are for running, not debugging.
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_SERVER_DEV_DEBUG=0
export CARGO_PROFILE_WASM_DEV_DEBUG=0

echo "==> building web bundle (dx build --web)"
"$DX" build --web

OUT="target/dx/ridecircle/debug/web/public"
echo "==> deploying bundle to target/release/public"
rm -rf target/release/public
mkdir -p target/release/public
cp -r "$OUT"/. target/release/public/

# Keep the stylesheet at its stable literal path (/assets/tailwind.css).
HASHED_CSS=$(ls target/release/public/assets/tailwind-*.css 2>/dev/null | head -1 || true)
if [ -n "$HASHED_CSS" ]; then
  cp "$HASHED_CSS" target/release/public/assets/tailwind.css
fi

echo "==> done. Start the server with: ./target/release/ridecircle"
