# cosmic-ext-peek-switcher

An **Alt-Tab window switcher with live thumbnails** for the
[COSMIC desktop](https://system76.com/cosmic).

COSMIC's built-in switcher is a plain list of names. This gives you a centered,
blurred multi-row grid of live window previews (or macOS-style app icons)
ordered by most recently used (MRU), closer to GNOME / Windows Alt-Tab while
following COSMIC's native theme and blur settings.

It is a fork of System76's
[`cosmic-workspaces-epoch`](https://github.com/pop-os/cosmic-workspaces-epoch)
reusing its `zcosmic-screencopy` / DMA-BUF / `wl_subsurface` pipeline, updated
to upstream `1.12.0` (`2d64914`). See [CHANGELOG.md](CHANGELOG.md) for the full
list of changes from `kuriexmachina/cosmic-ext-peek-switcher` (`dc99464`).

## Features

- **MRU ordering:** Tracks `State::Activated` focus history so pressing
  `Alt+Tab` / `Super+Tab` jumps straight to your previously used window.
- **Multi-row Windows-style grid:** Wraps windows into centered rows based on
  monitor width and scales cleanly when many windows are open instead of
  overflowing off-screen.
- **Live thumbnails with instant reopen:** Keeps the last captured thumbnail
  cached while hidden (stopping active screencopy in the background), with a
  centered app-icon placeholder before a window's first frame arrives.
- **Close windows from the switcher:** Hover a tile to reveal a COSMIC close
  (`×`) button in the top-right corner, or middle-click anywhere on a tile.
- **Dynamic layout when titles are hidden:** Turning off tile titles shrinks
  the panel and centers thumbnails cleanly; hovering still dynamically reveals
  the window title and close button inside the tile's existing height.
- **COSMIC theming & compositor blur:** Compact, exact-sized centered layer
  surface (`Anchor::empty()`) using COSMIC's native popup tokens and
  `Auto::System` blur support (`frosted_system_interface` / `frosted_applets`).
- **Separate settings panel applet:** `cosmic-ext-peek-switcher-applet` lets
  you toggle settings live from COSMIC's panel or dock with zero clutter in the
  switcher popup itself:
  - Icon-only mode (macOS style — zero screencopy / GPU capture)
  - Show title above each window
  - Show selected window title
  - Show close button on hover
  - Current monitor windows only

## Install

Requires the Rust toolchain (`rustup` or system `cargo` >= 1.93), COSMIC
desktop, and development headers (`libinput-dev`, `libdrm-dev`, `libgbm-dev`,
`libwayland-dev`, `libxkbcommon-dev`, `pkg-config`).

```sh
git clone https://github.com/Abhishumat/cosmic-ext-peek-switcher
cd cosmic-ext-peek-switcher
make install
```

If using system `/usr/bin/cargo` instead of `rustup`:

```sh
make CARGO=/usr/bin/cargo install
```

`make install` builds and installs both `cosmic-ext-peek-switcher` and
`cosmic-ext-peek-switcher-applet` into `~/.local/bin`, installs the applet
desktop entry into `~/.local/share/applications`, adds a login autostart entry,
and binds COSMIC's `WindowSwitcher` / `WindowSwitcherPrevious` shortcuts using
`busctl` (falling back to cold-starting the binary if the daemon isn't running).

To configure options, add **Peek Switcher Settings** via
**COSMIC Settings → Desktop → Panel (or Dock) → Configure Applets**.

## Controls

| Key / Mouse | Action |
| --- | --- |
| `Alt+Tab` / `Super+Tab` | open, and step forward |
| hold modifier, tap `Tab` | keep stepping forward |
| `Shift+Tab` / arrows | step backward / forward |
| release modifier, or `Enter` | activate the selected window |
| `Escape` | cancel, leave focus where it was |
| hover `×` or middle-click | close the window |

## Uninstall / revert

```sh
make disable     # unbind shortcuts, stop autostart + daemon/applet
make uninstall   # the above, plus remove both binaries and applet .desktop
```

## Notes

- Only one program can own COSMIC's `WindowSwitcher` action. `make disable`
  restores COSMIC's default switcher, not a previous override.
- Debugging: `make run` runs the switcher in the foreground with
  `RUST_LOG=debug` and does not touch your shortcut config.

## License

GPL-3.0-only, inherited from `cosmic-workspaces-epoch`. Copyright retained by
System76 for the upstream code; switcher-mode changes by
`kuriexmachina/cosmic-ext-peek-switcher` and this fork's contributors under the
same license.
