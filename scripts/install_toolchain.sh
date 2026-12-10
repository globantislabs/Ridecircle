#!/usr/bin/env bash
# Reinstalls the RideCircle build toolchain after a sandbox recycle.
# Installs: rustup (minimal profile, stable toolchain) + dx precompiled binary.
set -euo pipefail

LOG_PREFIX="[toolchain]"

echo "$LOG_PREFIX downloading rustup-init.sh"
curl -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
chmod +x /tmp/rustup-init.sh

echo "$LOG_PREFIX installing rust stable (minimal profile)"
sh /tmp/rustup-init.sh -y --default-toolchain stable --profile minimal

export PATH="$HOME/.cargo/bin:$PATH"

echo "$LOG_PREFIX rustc: $(rustc --version)"
echo "$LOG_PREFIX cargo: $(cargo --version)"

echo "$LOG_PREFIX downloading dx 0.7.11 precompiled binary"
curl -sSfL https://github.com/dioxuslabs/dioxus/releases/download/v0.7.11/dx-x86_64-unknown-linux-gnu.tar.gz -o /tmp/dx.tar.gz
tar -xzf /tmp/dx.tar.gz -C /tmp
find /tmp -maxdepth 2 -name dx -type f -exec install -m 755 {} "$HOME/.cargo/bin/dx" \;

echo "$LOG_PREFIX dx: $(dx --version 2>&1 | head -1)"
echo "$LOG_PREFIX done"
