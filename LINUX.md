# Linux Development Notes

## Examples

WRY has two families of examples on Linux:

| Family | Backend | X11 | Wayland |
| --- | --- | --- | --- |
| `gtk_*`, `reparent` | GTK4 / `webkit6` | Yes | Yes |
| All others (`simple`, `multiwebview`, `wgpu`, etc.) | `winit` + `--features x11` | Yes | No |
| Raw handle | `--features wayland` | No | Yes (GTK4 surface only) |

Run GTK4 examples directly on Wayland or X11:

```bash
cargo run --example gtk_simple
cargo run --example gtk_multiwebview
cargo run --example gtk_multiwindow
cargo run --example gtk_opengl
cargo run --example gtk_cookies
cargo run --example gtk_custom_protocol
cargo run --example gtk_async_custom_protocol
cargo run --example gtk_transparent
cargo run --example gtk_custom_titlebar
cargo run --example gtk_window_border
cargo run --example gtk_permission_handler
cargo run --example reparent
```

On a Wayland desktop, force the `winit` examples onto X11 (no prefix needed on a plain X11 session):

```bash
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 cargo run --example simple
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 cargo run --example reparent
```

## Event Loop (`pump_platform_events`)

When driving a non-GTK event loop (e.g. `winit`), drain GLib/GTK events each iteration:

```rust
fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
    wry::pump_platform_events();
}
```

Without this, network requests, rendering, IPC, and timers stall. It is exported only under `#[cfg(gtk)]` (Linux/BSD with `os-webview`). Do not call it when GTK already owns the main loop.

## Embedding Paths

- **`build_gtk(&widget)` (recommended):** Works on both X11 and Wayland without extra feature flags. Dispatches on `gtk4::Box` (`append`), `gtk4::Fixed` (`put` + `size_request`), and `gtk4::Window` (`set_child`).
- **X11 raw handle (`--features x11`, default):** Realizes and reparents the child window via `XReparentWindow`, disables frame sync (`_NET_WM_FRAME_DRAWN` never arrives for embedded windows), pins to `(0, 0)` after show, and traps `BadWindow`.
- **Wayland raw handle (`--features wayland`):** Matches `RawWindowHandle::Wayland` by scanning `gtk::Window::list_toplevels()` via `gdk_wayland_surface_get_wl_surface`. Foreign (non-GTK4) `wl_surface` handles return `Error::WaylandWindowNotFound`. Child mode embeds inside a `GtkFixed`; non-child replaces the root child with a `GtkBox`.
- **HiDPI / fractional scaling:** Uses `gdk4::SurfaceExt::scale()` (GDK 4.12+, always enabled via `gdk4/v4_12`).

## IME / CJK Input

The GTK3 `set_enable_preedit(false)` workaround (WebKit bug 218148) has been removed. Inline preedit composition for Fcitx5 and IBus works out of the box on `webkitgtk-6.0 >= 2.44`.

## Permissions & New Windows

- **`PermissionResponse::Default` behaves as `Deny`** on Linux (no native WebKit prompt).
- Mapped kinds: `Geolocation` (geoclue2), `DisplayCapture` (ScreenCast portal), `Camera`/`Microphone` (PipeWire; disabled by default unless `settings.set_enable_media_stream(true)`), `Notifications`, `ClipboardRead`, `PointerLock`, `MediaKeySystemAccess` (`set_enable_encrypted_media(true)` + Widevine).
- **New windows:** `NewWindowOpener::webview` is an opaque `WebViewHandle`. Pass it to `WebViewBuilderExtUnix::with_related_view(handle)` to share the opener's web process, or unwrap with `WebViewHandleExtUnix` (`as_webkit_webview` / `into_webkit_webview`). Wrap an externally built view with `WebViewHandle::from_webkit_webview`.

## Cookies

`cookies()`, `cookies_for_url()`, `set_cookie()`, and `delete_cookie()` block the calling thread using `glib::MainContext::block_on` (nested `GMainLoop`, safe inside GLib callbacks). They must be called on the UI/main thread; dispatch from background threads via `MainContext::default().spawn()`.

## Known Issues

- **`GLIBC_PRIVATE` symbol error (`__libc_pthread_init`):** Caused by Snap injecting `SNAP_LIBRARY_PATH` into `WebKitNetworkProcess`. Not a `wry` bug.
- **`NeedDebuggerBreak` trap in stderr:** Harmless JavaScriptCore debug-build message; absent in `--release`.
- **DMA-BUF rendering issues:** If a webview renders blank or crashes on headless/CI/certain EGL stacks, run with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.
- **bwrap sandbox in unprivileged containers:** In locked-down CI containers, `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1` works around sandbox init failures (CI only).
