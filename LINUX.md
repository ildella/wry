# Linux Development Notes

## Examples

WRY has three families of examples on Linux:

| Family | Backend | X11 | Wayland |
|--------|---------|-----|---------|
| `gtk_*` | GTK4 / webkit6 | ✓ | ✓ |
| Other winit/tao examples | `build` / `build_as_child` + `--features x11` | ✓ | ✗ |
| Raw handle | `--features wayland` | ✗ | ✓ (GTK-owned surface required) |

### GTK4 / wayland-native (`gtk_*`)

| Example | Description |
|---|---|
| `gtk_simple` | Minimal webview in a GTK4 window |
| `gtk_multiwebview` | 2×2 grid of webviews using nested boxes |
| `gtk_multiwindow` | Multiple windows opened/closed/renamed via IPC |
| `gtk_cookies` | Cookie set, list and delete |
| `gtk_custom_protocol` | Custom `wry://` protocol handler |
| `gtk_async_custom_protocol` | Asynchronous custom protocol handler |
| `gtk_streaming` | HTTP Range / video streaming via `stream://` protocol |
| `gtk_transparent` | Transparent webview |
| `gtk_custom_titlebar` | Custom titlebar |
| `gtk_window_border` | Undecorated window with border |
| `gtk_permission_handler` | Permission handler API |
| `gtk_opengl` | GTK4 `GLArea` + transparent webview overlay |
| `reparent` | Move a webview between containers/windows |

```bash
cargo run --example gtk_simple
cargo run --example gtk_multiwebview
```

### X11

```bash
cargo run --example simple
cargo run --example multiwebview
cargo run --example reparent
```

## System dependencies

Build with GTK4 and WebKitGTK 6 development packages:

```bash
# Debian / Ubuntu
sudo apt install libwebkitgtk-6.0-dev libgtk-4-dev
# Arch / Manjaro
sudo pacman -S webkitgtk-6.0
# Fedora
sudo dnf install gtk4-devel webkitgtk6.0-devel
```

## Features

### Event loop

GTK4/GLib must be pumped alongside a non-GTK event loop:

```rust
gtk4::init().unwrap();
// in the event loop's idle/about_to_wait hook:
wry::pump_platform_events();
```

When running a GTK4 application (`gtk4::Application`), its main loop already
pumps GLib; no extra call is needed.

### Wayland native embedding (`--features wayland`)

`WebViewBuilder::build` / `build_as_child` accept a `RawWindowHandle::Wayland` and
locate the `GtkWindow` owning that `wl_surface` by comparing raw surface
pointers. The window must be a realized GTK4 window; foreign-toolkit surfaces
(e.g. winit windows) return `Error::WaylandWindowNotFound`. Use
`WebViewBuilderExtUnix::build_gtk` for a feature-flag-free GTK4 embedding path.

`build_as_child` places the webview in a `GtkFixed` at `bounds.position` and
`set_bounds` updates its position and size request. `build` replaces the root
window's child with a `GtkBox` and expands the webview.

### Reparenting

- Webviews built via `build_gtk` / `new_gtk`: `WebViewExtUnix::reparent_gtk`
  moves them to another GTK4 widget, preserving position when moving between
  `gtk4::Fixed` containers.
- X11 raw-handle webviews (`build`): the webview window is reparented under the
  given X11 window.

### New window requests

`NewWindowOpener::webview` and `NewWindowResponse::Create { webview }` carry an
opaque `WebViewHandle`. On Linux, pass it to
`WebViewBuilderExtUnix::with_related_view` or wrap an existing
`webkit6::WebView` with `WebViewHandle::from_webkit_webview`.

### Streaming

`examples/gtk_streaming.rs` and `examples/streaming.rs` serve a video through a
custom protocol with HTTP Range support. Both compile without extra features
in this branch; the custom protocol handler reads `Range` headers.

## Known Issues

- **GLIBC_PRIVATE symbol error**: install matching `gtk4` and `webkitgtk-6.0`
  packages for your distribution.
- **DMA-BUF rendering issues**: on some drivers or under `xvfb` set
  `WEBKIT_DISABLE_DMABUF_RENDERER=1` or use
  `with_hardware_acceleration_policy(HardwareAccelerationPolicy::Never)`.
