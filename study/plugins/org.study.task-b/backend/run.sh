#!/bin/sh
# Starts the backend with the plugin's own virtual environment (backend/.venv).
cd "$(dirname "$0")" || exit 1
exec .venv/bin/python plugin.py "$@"
