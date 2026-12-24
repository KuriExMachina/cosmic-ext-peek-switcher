#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$SCRIPT_DIR/shortcut-config.sh"

rm -f "$HOME/.config/autostart/dev.cosmicext.PeekSwitcher.desktop"

set +e
CONFIG=$(find_config)
rc=$?
set -e
if [ "$rc" -eq 0 ]; then
    shortcut_unregister "$CONFIG"
    echo "removed WindowSwitcher override from $CONFIG"
fi

pkill -f "$HOME/.local/bin/cosmic-ext-peek-switcher" || true
pkill -f "$HOME/.local/bin/cosmic-ext-peek-switcher-applet" || true
echo "Disabled. COSMIC's default switcher is back (re-login if a stale one lingers)."
