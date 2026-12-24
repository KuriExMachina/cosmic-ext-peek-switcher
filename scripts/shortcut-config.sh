#!/usr/bin/env bash
# Safe edits to COSMIC's system_actions RON map (shared by enable/disable).
#
# A malformed system_actions doesn't fail loudly: cosmic-settings-daemon logs a
# parse error and falls back to the packaged defaults, so every *other* override
# in the file silently stops working. Both helpers rebuild the map from scratch
# and refuse to write anything that isn't brace-delimited.

SHORTCUTS_DIR="$HOME/.config/cosmic/com.system76.CosmicSettings.Shortcuts"

find_config() {
    local cfg
    cfg=$(find "$SHORTCUTS_DIR" -name system_actions 2>/dev/null | sort -V | tail -1)
    if [ -n "$cfg" ]; then
        echo "$cfg"
        return 0
    fi
    local vdir
    vdir=$(find "$SHORTCUTS_DIR" -maxdepth 1 -type d -name 'v[0-9]*' 2>/dev/null | sort -V | tail -1)
    echo "${vdir:-$SHORTCUTS_DIR/v1}/system_actions"
    return 2
}

# _entries <file> — every line except our two keys and the enclosing braces.
_entries() {
    [ -s "$1" ] || return 0
    awk '
        /^[[:space:]]*\{?[[:space:]]*\}?[[:space:]]*$/                { next }
        /^[[:space:]]*(WindowSwitcher|WindowSwitcherPrevious):/       { next }
        { print }
    ' "$1"
}

_write_map() {
    local config="$1"; shift
    local body tmp
    body=$(_entries "$config")
    tmp=$(mktemp)
    {
        printf '{\n'
        [ -n "$body" ] && printf '%s\n' "$body"
        [ "$#" -gt 0 ] && printf '%s\n' "$@"
        printf '}\n'
    } > "$tmp"
    if ! head -n1 "$tmp" | grep -q '^{' || ! tail -n1 "$tmp" | grep -q '^}'; then
        rm -f "$tmp"
        echo "refusing to write malformed shortcut config to $config" >&2
        return 1
    fi
    mkdir -p "$(dirname "$config")"
    mv "$tmp" "$config"
    chmod 600 "$config"
}

shortcut_register() {
    _write_map "$1" \
        "    WindowSwitcher: \"busctl --user call dev.cosmicext.PeekSwitcher /dev/cosmicext/PeekSwitcher org.freedesktop.DbusActivation Activate a{sv} 0 2>/dev/null || $2\"," \
        "    WindowSwitcherPrevious: \"busctl --user call dev.cosmicext.PeekSwitcher /dev/cosmicext/PeekSwitcher org.freedesktop.DbusActivation ActivateAction sasa{sv} prev 0 0 2>/dev/null || $2 --reverse\","
}

shortcut_unregister() {
    _write_map "$1"
}
