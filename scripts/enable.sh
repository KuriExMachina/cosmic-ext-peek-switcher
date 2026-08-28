#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$SCRIPT_DIR/shortcut-config.sh"

BIN="$HOME/.local/bin/cosmic-ext-peek-switcher"
AUTOSTART="$HOME/.config/autostart/dev.cosmicext.PeekSwitcher.desktop"

if [ ! -x "$BIN" ]; then
    echo "error: $BIN missing — run 'make install' first" >&2
    exit 1
fi

# 1. Autostart the invisible single-instance primary at login (this is how
#    cosmic-workspaces itself works — the transient copy each keypress spawns
#    just forwards an activation to it).
mkdir -p "$(dirname "$AUTOSTART")"
if [ -f "$SCRIPT_DIR/../data/dev.cosmicext.PeekSwitcher.desktop" ]; then
    sed "s|^Exec=.*|Exec=$BIN|" \
        "$SCRIPT_DIR/../data/dev.cosmicext.PeekSwitcher.desktop" > "$AUTOSTART"
else
    printf '[Desktop Entry]\nType=Application\nName=COSMIC Peek Switcher\nExec=%s\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n' "$BIN" > "$AUTOSTART"
fi

# 2. Point the WindowSwitcher shortcut at it.
set +e
CONFIG=$(find_config)
set -e
shortcut_register "$CONFIG" "$BIN"
echo "shortcut written to $CONFIG"

# 3. Start it now so no re-login is needed.
if ! pgrep -f "$BIN" >/dev/null; then
    setsid "$BIN" >/dev/null 2>&1 &
    echo "started primary instance"
fi

echo "Enabled. Press Super+Tab. (cosmic-comp reloads shortcuts automatically.)"
