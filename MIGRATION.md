# Migrating to `gtk4` / `webkit6`

Guide for updating `wry` from `gtk` / `webkit2gtk` to `gtk4` / `webkit6` on Linux/BSD.

## 1. System Dependencies

| Distro | Remove | Install |
| --- | --- | --- |
| Debian / Ubuntu | `libwebkit2gtk-4.1-dev` | `libwebkitgtk-6.0-dev libgtk-4-dev` |
| Arch / Manjaro | `webkit2gtk-4.1` | `webkitgtk-6.0` |
| Fedora | `gtk3-devel webkit2gtk4.1-devel` | `gtk4-devel webkitgtk6.0-devel` |
| Nix / NixOS | `webkitgtk_4_1` | `webkitgtk_6_0` |

## 2. `Cargo.toml`

Replace GTK3 / WebKit2GTK dependencies if you import them directly:

```toml
# Before
webkit2gtk = { version = "2", features = ["v2_38"] }
gtk = "0.18"

# After
webkit6 = { version = "0.6", features = ["v2_42"] }
gtk4 = "0.11" # only if you import gtk4 types directly
```

`tao` has been removed from `wry`'s dev-dependencies and `x11` feature; examples and `bench/` now use `winit` / GTK4.

## 3. Init and Event Loop

```rust
// Before
gtk::init().unwrap();
while gtk::main_iteration_do(false) {}

// After
gtk4::init().unwrap();
wry::pump_platform_events(); // inside about_to_wait / idle callback (non-GTK host loops only)
```

## 4. `build_gtk` and `reparent`

- **`WebViewBuilderExtUnix::build_gtk`** keeps its name, but now accepts `impl webkit6::gtk::prelude::IsA<webkit6::gtk::Widget>` (GTK4 removed `Container`).
- Supported containers: `gtk4::Box` (`append`), `gtk4::Fixed` (`put` + `size_request`), and `gtk4::Window` (`set_child`). Any other widget leaves the webview unparented.
- **`WebViewExtUnix::reparent(&widget)`** keeps its existing name and signature (no `reparent_gtk` rename). Moving between `gtk4::Fixed` containers preserves position; moving out clears the size request.
- **`WebViewExtUnix::new_gtk(widget)`** is unchanged (`WebViewBuilder::new().build_gtk(widget)`).

## 5. `WebViewHandle` API

`NewWindowOpener.webview`, `NewWindowResponse::Create { webview }`, and `with_related_view` now use the opaque `WebViewHandle` wrapper instead of a raw `webkit2gtk::WebView`:

```rust
use wry::{WebViewHandle, WebViewHandleExtUnix};

let view_ref: &webkit6::WebView = opener.webview.as_webkit_webview();
let view: webkit6::WebView = opener.webview.into_webkit_webview();
let wrapped = WebViewHandle::from_webkit_webview(raw_webkit6_view);
builder.with_related_view(wrapped);
```

## 6. Common Import Changes

| Old | New |
| --- | --- |
| `webkit2gtk::WebView` | `webkit6::WebView` |
| `webkit2gtk::WebContext` | `webkit6::WebContext` |
| `webkit2gtk::UserContentManager` | `webkit6::UserContentManager` |
| `gtk::prelude::*` | `webkit6::prelude::*` |
| `gtk::glib::MainContext` | `webkit6::glib::MainContext` |
| `gtk::Box` / `gtk::Window` / `gtk::Orientation` | `gtk4::Box` / `gtk4::Window` / `gtk4::Orientation` |

Use `use webkit6::prelude::*;` as the single prelude to avoid `Cast` / `IsA` conflicts with `webkit6::glib`.

## 7. Embedding & New Linux APIs

- **`build_gtk(&widget)`**: Recommended on both X11 and Wayland; no feature flag required.
- **`x11` (default)**: Raw X11 handle embedding unchanged.
- **`wayland` (new feature)**: Raw `RawWindowHandle::Wayland` embedding into realized GTK4 windows only (foreign surfaces return `Error::WaylandWindowNotFound`).
- New errors: `Error::WaylandNotSupported`, `Error::WaylandWindowNotFound`.
- New helper: `wry::pump_platform_events()`.

## 8. Behavioral Changes & Known Issues

- **Permissions:** Preserves `DisplayCapture` (`!is_audio && !is_video` fallback on `webkit6 0.6`), and maps `ClipboardRead` and `MediaKeySystemAccess`. `PermissionResponse::Default` behaves as `Deny`.
- **IME / CJK:** Removed `set_enable_preedit(false)`; inline composition works on `webkitgtk-6.0 >= 2.44`. (Compile-time floor is 2.42.)
- **Known quirks:** See [`LINUX.md`](LINUX.md) for `GLIBC_PRIVATE` (Snap), `NeedDebuggerBreak` (debug builds), `WEBKIT_DISABLE_DMABUF_RENDERER=1`, and `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1` (CI only).
