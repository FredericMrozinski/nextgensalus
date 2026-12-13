#!/usr/bin/env bash
# Creates the two study template plugins inside the repo (study/plugins/),
# as copies of the Components Demo. Run once, on your own machine, from the repo root.
# Each template: backend needs numpy, no install method, no setup.sh/run.sh/requirements.
set -euo pipefail

SOURCE="$HOME/.local/share/salus/plugins/org.salus.componentsdemo"
TARGET_DIR="study/plugins"
mkdir -p "$TARGET_DIR"

make_template() {
  local id="$1" name="$2"
  local dest="$TARGET_DIR/$id"
  rm -rf "$dest"
  cp -r "$SOURCE" "$dest"

  # leftovers from earlier runs, if any
  rm -rf "$dest/.venv" "$dest/backend/.venv" "$dest/.salus" "$dest/.tmp" "$dest/tmp" \
         "$dest/install-info.txt" "$dest/backend/__pycache__" "$dest/.git"
  rm -f "$dest/backend/setup.sh" "$dest/backend/run.sh" \
        "$dest/backend/install.py" "$dest/backend/requirements.txt"

  # manifest: own name, fresh version, no install method
  sed -i "s/^name = .*/name = \"$name\"/" "$dest/manifest.toml"
  sed -i "s/^version = .*/version = \"0.1.0\"/" "$dest/manifest.toml"
  sed -i '/^install-script-file-path/d; /^python-version/d; /^requirements/d' "$dest/manifest.toml"

  # backend needs numpy (crashes without it, so success is easy to see)
  sed -i '1a import numpy  # the study task: make this import work' "$dest/backend/plugin.py"

  echo "Created $dest"
}

make_template org.study.task-a "Study Task A"
make_template org.study.task-b "Study Task B"