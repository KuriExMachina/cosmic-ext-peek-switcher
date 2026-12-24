# Changelog

All changes made on top of `kuriexmachina/cosmic-ext-peek-switcher` (`dc99464`).

## Upstream Sync & Stability Fixes
- Merged upstream `pop-os/cosmic-workspaces-epoch` `1.12.0` (`2d64914`) onto the
  fork's older `9c5f5a2` base, pulling in:
  - `a077634` (*Update dependencies (#341)*, including `cosmic-protocols#92`,
    updated `libcosmic`, `wgpu`, and `zbus 6.0.0`) — fixes the
    `ext_image_copy_capture_session_v1: create_frame sent before the previous frame was destroyed`
    protocol error and `wgpu` surface validation `SIGSEGV` crash that forced
    cold restarts on `Alt+Tab`.
  - `a3549f5` (*fix: redraw the workspace on toplevel info update*).
  - `0c37d9d` / `2d64914` (*wayland/buffer: Fix protocol error when GPU uses implicit modifier (#344)*).
- Increased backend-to-UI `mpsc::channel` capacity from `20` to `128` in
  `src/backend/wayland/mod.rs` to prevent backpressure when many windows capture
  simultaneously.
- Fixed `CloseToplevel` while the switcher is visible to rebuild `switcher_order`,
  clamp `switcher_selected`, and hide the switcher if the last window closes.

## Window Ordering & Layout
- Implemented true **MRU (Most Recently Used)** window ordering (`mru_order` and
  `record_mru()` in `src/main.rs`), replacing static Wayland announcement order.
- Replaced the single unbounded horizontal row with a **centered, multi-row
  Windows-style grid** (`compute_geometry()` in `src/view/mod.rs`) that wraps
  based on monitor width and scales down when many rows would exceed screen
  height.
- Added **cached thumbnails across `hide()`/`show()`** (`update_capture_filter()`
  in `src/main.rs`): background screencopy still stops when hidden, while
  previously captured thumbnails appear immediately on reopen and refresh live.
- Replaced the invisible 1x1 black fallback image before first capture with a
  rounded COSMIC card showing a centered app icon.
- Tile labels now display window titles (falling back to `app_id`).
- When **Show title above each window** is turned off, the panel no longer
  reserves an empty `26px` header strip above every tile — thumbnails stay
  centered and hovering dynamically reveals `[icon + title, ×]` inside the
  tile's existing height without shifting neighbors.

## Close Button & Separate Settings Applet
- Added a COSMIC `Button::Destructive` **close (`×`) button on hover** in the
  top-right header of each tile (using `visibility_wrapper` so it stays above
  the Wayland `wl_subsurface` and avoids layout jitter), plus **middle-click to
  close**.
- Added shared `cosmic-config` configuration (`src/config.rs`,
  `dev.cosmicext.PeekSwitcher` v1) with live reload for:
  - `icon_only_mode` (macOS-style app icons; skips all screencopy)
  - `show_tile_label`
  - `show_selected_title`
  - `show_close_on_hover`
  - `current_workspace_only` (current monitor windows only)
- Added a dedicated COSMIC panel applet binary
  **`cosmic-ext-peek-switcher-applet`** (`src/bin/applet.rs` and
  `data/dev.cosmicext.PeekSwitcherApplet.desktop`) instead of cluttering the
  `Alt+Tab` switcher popup with settings controls.
- Updated `Makefile` and `scripts/disable.sh` to install, remove, and stop both
  binaries and the applet desktop entry.

## COSMIC Theming & Blur Fixes
- Switched the switcher from a full-screen `1920x1080` (`Anchor::all()`) layer
  surface with `LiveSettings { blur: Some(false) }` to a **compact, exact-sized
  centered layer surface** (`Anchor::empty()`, `size: Some((Some(w), Some(h)))`)
  with `LiveSettings { padding: None, corners: Some(radius_m), blur: None }`.
- Enabled **`Auto::System`** in `core.set_auto_blur(Auto::System | Auto::Popup | Auto::Window)`
  in `src/main.rs` so `libcosmic` applies compositor blur to the `LayerSurface`
  according to COSMIC's `frosted_system_interface` theme setting.
- Fixed the applet popup in `src/bin/applet.rs` to use
  `cosmic::surface::action::simple_popup` chained with explicit `blur::blur`
  gated on `frosted_applets` (working around `iced-winit`'s `get_popup` not
  draining `pending_blur`).
- Styled both switcher and applet popups using COSMIC's native popup tokens
  (`background(theme.transparent).base`, `.on`, `.divider`, `corner_radii.radius_m`).

## Performance & Cleanup
- Added a direct `zbus` D-Bus fast-path (`try_fast_activate()` in `src/main.rs`)
  before `libcosmic` / `image_extras` initialization.
- Updated `scripts/shortcut-config.sh` to dispatch `WindowSwitcher` and
  `WindowSwitcherPrevious` via `busctl --user call` directly (falling back to
  cold-starting the binary if the daemon isn't running).
- Stopped capturing unused full-workspace previews (`CaptureSource::Workspace`
  removed from `src/backend/wayland/workspace.rs`).
- Added an `app_id -> icon` cache (`icon_cache` in `src/main.rs`) and simplified
  `src/desktop_info.rs` to a direct single-`app_id` lookup without `itertools`.
- Removed unused `cosmic-workspaces` remnants (`src/dbus.rs`, `src/dnd.rs`,
  `src/localize.rs`, unused `src/widgets/*`, `RectangleTracker`, unused config
  subscriptions, and unused backend `Cmd`/`Event` variants).
- Removed 7 unused dependencies from `Cargo.toml` (`cosmic-bg-config`,
  `cosmic-comp-config`, `cosmic-panel-config`, `itertools`, `i18n-embed`,
  `i18n-embed-fl`, `rust-embed`).
- Enabled `[profile.release]` tuning (`lto = "thin"`, `codegen-units = 1`,
  `strip = "symbols"`), shrinking the release binaries from `38M`/`33M` to
  `25M`/`23M`.
