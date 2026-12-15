#!/usr/bin/env bash
# Prepares the user-study Codespace: everything needed to build and run Salus,
# plus the two study plugins. Runs once when the Codespace (or its prebuild) is created.
set -euo pipefail

echo "== System packages (venv support for Python, build dependencies)"
sudo apt-get update
sudo apt-get install -y python3-venv pkg-config libssl-dev

echo "== Rust target for the browser frontend"
rustup target add wasm32-unknown-unknown

echo "== uv (needed for python-version + requirements)"
curl -LsSf https://astral.sh/uv/install.sh | sh

echo "== Dioxus CLI, matching the Dioxus version Salus uses (0.7.10)"
curl -L --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
cargo binstall -y dioxus-cli@0.7.10 || cargo install dioxus-cli@0.7.10 --locked

echo "== Study plugins"
PLUGINS="$HOME/.local/share/salus/plugins"
mkdir -p "$PLUGINS"
cp -r study/plugins/. "$PLUGINS/"
chmod -R u+w "$PLUGINS"

echo "== Pre-compiling Salus, so the first start is fast"
(cd packages/web && dx build) || echo "Warning: pre-build failed; the first 'dx serve' will compile instead."

echo "== Done. Start Salus with:  cd packages/web && dx serve"r