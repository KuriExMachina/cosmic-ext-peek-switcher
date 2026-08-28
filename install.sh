#!/usr/bin/env bash
# One-shot installer: fetch, build, install, bind the shortcut.
#   curl -fsSL https://raw.githubusercontent.com/kuriexmachina/cosmic-ext-peek-switcher/main/install.sh | bash
set -euo pipefail

REPO="https://github.com/kuriexmachina/cosmic-ext-peek-switcher"
SRC="${XDG_DATA_HOME:-$HOME/.local/share}/cosmic-ext-peek-switcher/src"

command -v git >/dev/null   || { echo "git is required" >&2; exit 1; }
command -v cargo >/dev/null || { echo "cargo is required — install from https://rustup.rs" >&2; exit 1; }
command -v cosmic-comp >/dev/null || echo "warning: cosmic-comp not found; is this a COSMIC session?" >&2

if [ -d "$SRC/.git" ]; then
    echo "Updating $SRC"
    git -C "$SRC" pull --ff-only
else
    mkdir -p "$(dirname "$SRC")"
    git clone --depth 1 "$REPO" "$SRC"
fi

make -C "$SRC" install
