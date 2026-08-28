# cosmic-ext-peek-switcher

An **Alt-Tab window switcher with live thumbnails** for the
[COSMIC desktop](https://system76.com/cosmic).

COSMIC's built-in switcher is a plain list of names. This gives you a centered
strip of live window previews for the current workspace that you cycle through
while holding the shortcut modifier — closer to the GNOME / Windows Alt-Tab.

It is a fork of System76's
[`cosmic-workspaces-epoch`](https://github.com/pop-os/cosmic-workspaces-epoch)
(the Super+W overview). That project already captures every window as a live
GPU thumbnail and renders it as a Wayland subsurface; this fork reuses that
pipeline unchanged and adds the Alt-Tab interaction on top. See `AGENT.md` for
the design and the exact delta from upstream.

> **Status: alpha.** Builds and installs cleanly. The on-screen interaction is
> still being shaken out on real hardware — expect rough edges and please file
> issues.

## Install

Requires the [Rust toolchain](https://rustup.rs) (`rustup` — the pinned
toolchain in `rust-toolchain.toml` is fetched automatically) and the COSMIC
desktop.

```sh
git clone https://github.com/kuriexmachina/cosmic-ext-peek-switcher
cd cosmic-ext-peek-switcher
make install
```

`make install` builds the binary into `~/.local/bin`, adds a login autostart
entry, and points the COSMIC `WindowSwitcher` shortcut at it. The first build
pulls a large dependency tree (libcosmic, Vulkan, gbm) and takes several
minutes.

Then use **Super+Tab**:

| Key | Action |
| --- | --- |
| Super+Tab | open, and step forward |
| hold Super, tap Tab | keep stepping forward |
| Super+Shift+Tab / arrows | step backward / around |
| release Super, or Enter | activate the selected window |
| Escape | cancel, leave focus where it was |

## Uninstall / revert

```sh
make disable     # unbind the shortcut, stop the autostart + daemon
make uninstall   # the above, plus remove the binary
```

COSMIC falls back to its built-in switcher once the override is gone.

## Notes

- Only one program can own the COSMIC `WindowSwitcher` action. Installing this
  overrides whatever held it before (e.g.
  [`cosmic-ext-app-switcher`](https://github.com/j0rdiun/cosmic-ext-app-switcher));
  `make disable` restores the default, not the previous override.
- The binary runs as an invisible single-instance daemon (same model as
  `cosmic-workspaces`). Each Super+Tab launches it again; the second copy
  forwards a D-Bus activation to the daemon and exits.
- Debugging: `make run` runs it in the foreground with `RUST_LOG=debug` and does
  not touch your shortcut config.

## License

GPL-3.0-only, inherited from `cosmic-workspaces-epoch`. Copyright retained by
System76 for the upstream code; switcher-mode changes by this project's
contributors under the same license.
