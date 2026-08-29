# AGENT.md — cosmic-ext-peek-switcher

## What this is

A fork of `pop-os/cosmic-workspaces-epoch` (the Super+W workspace/window
overview) turned into an Alt-Tab-style **window switcher** for COSMIC, with the
live GPU thumbnails the overview already renders.

Upstream base: branch `switcher-mode` forked from tag/commit `9c5f5a2`
(`master`). `git remote add upstream https://github.com/pop-os/cosmic-workspaces-epoch`
to rebase later.

## Why a fork and not from scratch

Live window thumbnails need per-toplevel `zcosmic-screencopy` capture into
dmabuf/Vulkan buffers rendered as wl_subsurfaces. `cosmic-workspaces` already
does all of that, correctly. We only added an interaction mode on top.

## The switcher changes (all in `src/`)

- `main.rs`
  - `APP_ID` = `dev.cosmicext.PeekSwitcher` (must differ from
    `com.system76.CosmicWorkspaces` or the real overview's single-instance owner
    swallows our activations).
  - `Args { reverse: bool }`; `CosmicFlags::action()` returns a unit action whose
    `to_string()` is `"prev"` when `--reverse`, so the single-instance forwarder
    calls `activate_action("prev")` instead of `activate()`.
  - `dbus_activation()` routes `Activate` -> `switcher_activate(false)` and
    `ActivateAction{"prev"}` -> `switcher_activate(true)`.
  - `switcher_activate()`: first press resolves the target output (COSMIC's
    primary, via `cosmic-randr list --kdl` -> `detect_primary_output()`, cached
    in `primary_output`, invalidated on output hotplug), builds `switcher_order`
    (every window on any monitor's active workspace, focused window first), and
    `show()`s one surface on that output with selection on the next window;
    later presses while visible just advance `switcher_selected`.
  - Monitor model: the strip is drawn on ONE output (the primary) but lists
    windows from ALL monitors. `show()` creates a single surface; the capture
    filter still spans every output.
  - subscription: Tab / Shift+Tab / arrows -> `SwitcherCycle`; Enter and
    "logo & alt both released" -> `SwitcherConfirm`; Escape -> `Close` (unchanged).
  - `SwitcherConfirm` sends `backend::Cmd::ActivateToplevel` then `hide()`.
- `view/mod.rs`
  - `switcher_surface()` / `switcher_tile()` — centered horizontal strip of
    `capture_image()` thumbnails in fixed 288x162 boxes, selected one gets
    `.selected(true)`, selected window's title shown beneath.
  - `view_window()` in main.rs calls `switcher_surface` instead of `layer_surface`.

The workspace-overview code (sidebar, DnD, scroll-to-switch-workspace) is left
in place but unreachable; strip it if the fork diverges further.

## Lifecycle model (same as cosmic-workspaces)

The binary is a single-instance daemon. `scripts/enable.sh` installs an
autostart `.desktop` so the invisible primary is up at login; every Super+Tab
runs the binary again, which forwards an activation over D-Bus and exits.
`WindowSwitcher` / `WindowSwitcherPrevious` in
`~/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions` point
at it. This collides with j0rdiun's `cosmic-ext-app-switcher` if that is also
enabled — only one can own `WindowSwitcher`.

## Build

Rust is via rustup in `~/.cargo` (not pacman). Always
`export PATH="$HOME/.cargo/bin:$PATH"` first, or use `$(HOME)/.cargo/bin/cargo`
as the Makefile does. First build pulls Vulkan/gbm/libcosmic — minutes.

`make install` = build + copy to `~/.local/bin` + `enable.sh`.
`make run` = foreground with `RUST_LOG=debug`, no shortcut changes.
`make disable` / `make uninstall` = revert.

## Known-unverified (needs on-device testing)

- Whether cosmic-comp delivers the held-Super `ModifiersChanged` to our freshly
  focused layer surface (the confirm-on-release path). j0rdiun's app-switcher
  relies on the same thing and works, so it probably does.
- Thumbnail sizing: `Subsurface` defaults to Shrink/Contain; we bound it with a
  fixed-size container. If tiles come out huge or 1px, that's the place to look.
- `rebuild_switcher_order` uses active-workspace membership; on a fresh cold
  start the first press may race the backend populating `toplevels`.
