# Migrating to gtk4/webkit6

This guide covers updating `wry` from `gtk`/`webkit2gtk` to `gtk4`/`webkit6` on
Linux and BSD.

## 1. System dependencies

Replace the webkit2gtk development packages with their GTK 4 / WebKitGTK 6
equivalents before building.

| Distro | Remove | Install |
|---|---|---|
| Debian / Ubuntu | `libwebkit2gtk-4.1-dev` | `libwebkitgtk-6.0-dev libgtk-4-dev` |
| Arch / Manjaro | `webkit2gtk-4.1` | `webkitgtk-6.0` |
| Fedora | `gtk3-devel webkit2gtk4.1-devel` | `gtk4-devel webkitgtk6.0-devel` |
| Nix / NixOS | `webkitgtk_4_1` | `webkitgtk_6_0` |

## 2. `Cargo.toml` dependencies

```toml
# Before
webkit2gtk = { version = "3", features = ["v2_38"] }
gtk = "0.19"

# After
webkit6 = { version = "0.6", features = ["v2_42"] }
gtk4 = "0.11"       # only if you import gtk types directly
```

`wry` enables `webkit6`'s `v2_42` feature. Match it if you depend on `webkit6`
directly.

## 3. GTK initialisation and event loop

### Init call

```rust
// Before
gtk::init().unwrap();

// After
gtk4::init().unwrap();
```

### Draining the GLib event loop

When integrating wry with a non-GTK windowing library, GLib/GTK events must be
drained once per outer-loop iteration. Use the `wry::pump_platform_events()`
helper instead of the old manual pattern:

```rust
// Before
while gtk::main_iteration_do(false) {}

// After — inside your event loop's about_to_wait / idle callback
wry::pump_platform_events();
```

`wry::pump_platform_events()` is exported only on Linux/BSD. If your host loop
is already a GTK4 main loop (`gtk4::Application`, `gtk4::main()`), don't call it.

## 4. `build_gtk` takes a `gtk4::Widget`

`WebViewBuilderExtUnix::build_gtk` and `WebViewExtUnix::new_gtk` now accept any
`gtk4::Widget` instead of a `gtk::Container` (GTK4 removed the `Container` base
class):

- `gtk4::Box`: the webview is appended and marked hexpand/vexpand.
- `gtk4::Fixed`: the bounds set the size request and position via `Fixed::put`.
- `gtk4::Window`: the webview is set as the window's child.
- Subclasses of these widgets are handled the same way.

If your application implements a custom GTK container or calls
`gtk::prelude::ContainerExt` methods (`add`, `remove`, …), port those call sites
to GTK4 (`append`/`prepend` on `gtk4::Box`, `set_child` on single-child widgets,
etc.). See the [upstream GTK4 migration guide](https://docs.gtk.org/gtk4/migrating-3to4.html).

## 5. `reparent` → `reparent_gtk`

`WebViewExtUnix::reparent` is renamed to `reparent_gtk`:

```rust
// Before
webview.reparent(&vbox2)?;

// After
webview.reparent_gtk(&vbox2)?;
```

## 6. `WebViewHandle` API changes

`NewWindowOpener::webview`, `NewWindowResponse::Create { webview }` and
`WebViewBuilderExtUnix::with_related_view` now use the opaque `WebViewHandle`
instead of a raw `webkit2gtk::WebView`.

```rust
// Before — raw webkit2gtk type
let view: webkit2gtk::WebView = opener.webview;

// After — opaque handle, see WebViewHandleExtUnix
use wry::WebViewHandleExtUnix;
let view: &webkit6::WebView = opener.webview.as_webkit_webview();
let view: webkit6::WebView = opener.webview.into_webkit_webview();
```

Wrap an externally created `webkit6::WebView` with
`WebViewHandle::from_webkit_webview(webview)` before passing it to
`NewWindowResponse::Create` or `with_related_view`.

## 7. Type and import changes

| Old | New |
|---|---|
| `webkit2gtk::WebView` | `webkit6::WebView` |
| `webkit2gtk::WebContext` | `webkit6::WebContext` |
| `webkit2gtk::UserContentManager` | `webkit6::UserContentManager` |
| `gtk::prelude::*` | `webkit6::prelude::*` or `gtk4::prelude::*` |
| `gtk::glib::MainContext` | `webkit6::glib::MainContext` |
| `gtk::Box` / `gtk::Window` | `gtk4::Box` / `gtk4::Window` |
| `gtk::Orientation` | `gtk4::Orientation` |

`use webkit6::prelude::*` re-exports `gtk4::prelude::*`, `glib::prelude::*`,
`Cast`, `IsA` and the Ext traits.

## 8. X11 and Wayland

- `build_gtk` is the recommended path: it embeds a webview into any GTK4 widget
  and works on both X11 and Wayland without a feature flag.
- X11 raw-handle `WebViewBuilder::build` / `build_as_child` (enabled by default
  with the `x11` feature) keep working: the GTK4 window is reparented under the
  given X11 window. Webviews do not auto-resize; call `WebView::set_bounds`.
- Native Wayland raw-handle support is available with `--features wayland`.
  `build` and `build_as_child` accept a `RawWindowHandle::Wayland`; the parent
  window must be a realized GTK4 window owning that `wl_surface`, otherwise
  `Error::WaylandWindowNotFound` is returned. Foreign-toolkit surfaces (such as
  a bare winit window) cannot be matched.

## 9. Behavioral differences

- `WebViewBuilderExtUnix::with_hardware_acceleration_policy` can force software
  rendering with `HardwareAccelerationPolicy::Never`.
- IME/CJK input composition works inline: the GTK3 `set_enable_preedit(false)`
  workaround was removed, as WebKitGTK fixed the underlying cursor-anchor bug
  in 2.44.
- Drag and drop uses `GtkDropTarget`, including preloading on Wayland so file
  paths are available when the pointer enters.
- `WebView::bounds`/`set_bounds` for a webview inside a `gtk4::Fixed` use the
  fixed child position and size request, and survive layout passes and
  `reparent_gtk`.

## 10. Known issues

- **GLIBC_PRIVATE symbol error** when mixing a distro `libwebkitgtk-6.0` with a
  different GTK4/glibc combination: install matching `gtk4` and `webkitgtk-6.0`
  packages.
- **DMA-BUF rendering issues** (blank/composited window on some drivers or
  headless setups): set `WEBKIT_DISABLE_DMABUF_RENDERER=1` or use
  `with_hardware_acceleration_policy(HardwareAccelerationPolicy::Never)`.
