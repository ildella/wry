---
"wry": minor
---

On Linux, migrate from gtk3/webkit2gtk to gtk4/webkit6.

This resolves unsoundness advisory GHSA-wrw7-89jp-8q8g (glib < 0.2). The Linux
backend now requires gtk4 and webkit6 (WebKitGTK 6.x). Public API on Linux has
changed: `WebViewBuilder`/`WebViewExtUnix::new_gtk` now accept a `gtk4::Widget`
container, `reparent` is renamed to `reparent_gtk`, and `webkit2gtk` types are
replaced with their `webkit6` equivalents. `NewWindowOpener`, `NewWindowResponse`
and `with_related_view` now use the opaque `WebViewHandle`.

**Breaking changes:**

- Linux dependency packages updated: `libwebkit2gtk-4.1-dev` → `libwebkitgtk-6.0-dev` + `libgtk-4-dev`
  - Arch/Manjaro: `webkit2gtk-4.1` → `webkitgtk-6.0`
  - Debian/Ubuntu: `libwebkit2gtk-4.1-dev` → `libwebkitgtk-6.0-dev`
  - Fedora: `gtk3-devel webkit2gtk4.1-devel` → `gtk4-devel webkitgtk6.0-devel`
  - Nix/NixOS: `webkitgtk_4_1` → `webkitgtk_6_0`
- GTK integration changed from gtk3 (`gtk::init`, `gtk::main_iteration_do`) to gtk4
  (`gtk4::init`, `wry::pump_platform_events`)
- `WebViewExtUnix::reparent` renamed to `WebViewExtUnix::reparent_gtk`
- X11 embedding via `WebViewBuilder::build` is supported and `--features wayland`
  adds native Wayland raw-handle support (parent must be a GTK4 window)
- New `gtk_*` examples and `MIGRATION.md`/`LINUX.md` documentation

**Bug fixes:**

- Fixed webview not rendering when built into a `gtk4::Box` container via `build_gtk`.
  The `WebView` widget was not marked as expanding (`hexpand`/`vexpand`), so it collapsed
  to zero size. This affected all `build_gtk` usage with `gtk4::Box` and the Wayland
  child embedding path.
