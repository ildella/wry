# Migrating to gtk4/webkit6

Welcome to the migration guide for updating `wry` from `gtk`/`webkit2gtk` to
`gtk4`/`webkit6`. This guide walks you through everything you'll need to change.

The sections below cover everything you need to update, roughly in the order you'll
hit them — system packages first, then `Cargo.toml`, then the API changes.

---

## 1. System dependencies

Replace the old webkit2gtk development packages with their GTK 4 / WebKitGTK 6
equivalents before building.

| Distro | Remove | Install |
|---|---|---|
| Debian / Ubuntu | `libwebkit2gtk-4.1-dev` | `libwebkitgtk-6.0-dev libgtk-4-dev` |
| Arch / Manjaro | `webkit2gtk-4.1` | `webkitgtk-6.0` |
| Fedora | `gtk3-devel webkit2gtk4.1-devel` | `gtk4-devel webkitgtk6.0-devel` |
| Nix / NixOS | `webkitgtk_4_1` | `webkitgtk_6_0` |

---

## 2. `Cargo.toml` changes

### Replace webkit2gtk / gtk with webkit6 / gtk4

```toml
# Before
webkit2gtk = { version = "2", features = ["v2_38"] }
gtk = "0.18"

# After
webkit6 = "0.6"
gtk4 = "0.11"       # only if you import gtk types directly
```

If you depend on `webkit6` directly (not just through wry's re-export), match wry's
feature gate: `webkit6 = { version = "0.6", features = ["v2_42"] }`.

## 3. GTK initialisation and event loop

### Init call

```rust
// Before
gtk::init().unwrap();

// After
gtk4::init().unwrap();
```

### Draining the GLib event loop

When integrating wry with a non-GTK windowing library, GLib/GTK events must be drained
once per outer-loop iteration. Use the `wry::pump_platform_events()` helper instead of
the old manual pattern:

```rust
// Before
while gtk::main_iteration_do(false) {}

// After — inside your event loop's about_to_wait / idle callback
wry::pump_platform_events();
```

`wry::pump_platform_events()` is exported only on Linux/BSD so no `#[cfg]` guard is
needed when targeting only those platforms. You still need `#[cfg(target_os = "linux")]`
if your binary must also compile on Windows/macOS.

If your host loop is GTK-based (`gtk4::main()`, a `gtk4::Application`, or anything else
already running the default `GMainContext`), don't call `pump_platform_events()` — that
loop is already draining it, and pumping again is redundant.

---

## 4. Builder API: `build_gtk` now takes a `gtk4::Widget`

`WebViewBuilderExtUnix::build_gtk` is not a new method — it already existed on the
`dev` branch. What changed is the trait bound on its container argument, because
GTK4 removed `Container` as a base widget class:

```rust
// Before (dev, GTK3) — accepts a gtk::Container
let webview = WebViewBuilder::new()
    .with_url("https://example.com")
    .build_gtk(&vbox)?;   // vbox: impl gtk::prelude::IsA<gtk::Container>

// After (gtk4-webkit6) — same method, now accepts a gtk4::Widget
let webview = WebViewBuilder::new()
    .with_url("https://example.com")
    .build_gtk(&vbox)?;   // vbox: impl webkit6::gtk::prelude::IsA<webkit6::gtk::Widget>
```

### GTK4 concepts new to GTK3 users

GTK4 collapsed `Container`/`Bin`/`Widget` into a single `Widget` hierarchy with
different child-management APIs. If your application implements a custom GTK
container or calls `gtk::prelude::ContainerExt` methods (`add`, `remove`,
`child-type`, …) directly, you'll need to port those call sites to the GTK4
equivalents (`append`/`prepend` on `gtk4::Box`, `set_child` on single-child
widgets like `gtk4::Window` or `gtk4::ScrolledWindow`, etc.) as part of porting to
`gtk4-rs`. See the [upstream GTK4 migration guide](https://docs.gtk.org/gtk4/migrating-3to4.html)
if you maintain custom widgets.

There is also a separate, unrelated convenience method — `WebViewExtUnix::new_gtk(widget)`
— which constructs a `WebView` directly (`WebViewBuilder::new().build_gtk(widget)`
under the hood) without going through the builder. It is unchanged between `dev`
and this branch.

`build_gtk` dispatches on the concrete container type: a `gtk4::Box` (or subclass)
appends the webview, a `gtk4::Fixed` (or subclass) honors the builder's `with_bounds`
position and size, and a `gtk4::Window` receives the webview as its child. Any other
widget leaves the webview unparented — attach it yourself after building.

---

## 5. Reparenting: `WebViewExtUnix::reparent` is unchanged

`WebViewExtUnix::reparent(&gtk_widget)` keeps its name and signature. This branch does
not add the cross-platform `WebView::reparent(&impl HasWindowHandle)` method, so there
is no method collision and no rename:

```rust
use wry::WebViewExtUnix;
webview.reparent(&vbox2)?;
```

For raw-handle webviews created via `WebViewBuilder::build` on X11, app-level X11
reparenting still uses `XReparentWindow` on the embedded surface as before this
migration.

---

## 6. `WebViewHandle` API changes

### Opaque handle replaces raw platform type

On `dev`, `NewWindowOpener.webview` and `NewWindowResponse::Create { webview }` held
a raw `webkit2gtk::WebView` directly — no accessor was needed. This branch wraps the
platform webview in an opaque `WebViewHandle`, accessed via `WebViewHandleExtUnix`
(consistent with `as_core_webview2` on Windows and `as_wk_webview` on macOS):

```rust
// Before (dev) — raw field access
let view: webkit2gtk::WebView = opener.webview;

// After (gtk4-webkit6) — opaque handle, requires the extension trait
use wry::WebViewHandleExtUnix;
let view: &webkit6::WebView = opener.webview.as_webkit_webview();
let view: webkit6::WebView  = opener.webview.into_webkit_webview();
```

### New constructor: `WebViewHandle::from_webkit_webview`

If you construct a `webkit6::WebView` outside of `WebViewBuilder` and need to pass it
to `NewWindowResponse::Create` or `with_related_view`, wrap it with the new constructor:

```rust
use wry::{WebViewHandle, NewWindowResponse};

let raw: webkit6::WebView = /* externally constructed */;
NewWindowResponse::Create {
    webview: WebViewHandle::from_webkit_webview(raw),
}
```

### `NewWindowOpener` / `NewWindowResponse` now hold `WebViewHandle`

These fields previously held a raw platform type. They now hold the opaque
`WebViewHandle`. Access the underlying view through the extension trait:

```rust
use wry::WebViewHandleExtUnix;

let raw: &webkit6::WebView = opener.webview.as_webkit_webview();
```

### `with_related_view` now takes a `WebViewHandle`

`WebViewBuilderExtUnix::with_related_view` previously accepted a raw `webkit2gtk::WebView`.
It now accepts a `WebViewHandle`, for the same reason as above.

```rust
// Before
builder.with_related_view(raw_webkit2gtk_view)

// After
use wry::WebViewHandle;
builder.with_related_view(WebViewHandle::from_webkit_webview(raw_webkit6_view))
```

---

## 7. Type and import changes

The most common import paths to update:

| Old | New |
|---|---|
| `webkit2gtk::WebView` | `webkit6::WebView` |
| `webkit2gtk::WebContext` | `webkit6::WebContext` |
| `webkit2gtk::UserContentManager` | `webkit6::UserContentManager` |
| `gtk::prelude::*` | `webkit6::prelude::*` |
| `gtk::glib::MainContext` | `webkit6::glib::MainContext` |
| `gtk::Box` / `gtk::Window` | `gtk4::Box` / `gtk4::Window` |
| `gtk::Orientation` | `gtk4::Orientation` |

**Prelude:** `use webkit6::prelude::*` is the single import that re-exports
`gtk4::prelude::*`, `glib::prelude::*`, `Cast`, `IsA`, and all Ext traits. Do not
import `Cast`, `IsA`, or `PermissionRequestExt` by name from `webkit6::glib` — they
conflict with each other and with the gtk4 re-exports.

---

## 8. X11 and Wayland embedding

### `build_gtk` — recommended, works on both X11 and Wayland

```rust
let webview = WebViewBuilder::new()
    .with_url("https://example.com")
    .build_gtk(&vbox)?;     // vbox: gtk4::Box or any GTK widget
```

No feature flag required. Works on Wayland and X11.

### X11 raw-handle path — unchanged

The `x11` feature is enabled by default (as it was on `dev`) — no `Cargo.toml`
change is needed for this path.

```rust
let webview = WebViewBuilder::new()
    .with_url("https://example.com")
    .build(&window)?;   // window: impl HasWindowHandle (X11 handle)
```

Use `webview.reparent(&other_window)` to move it between X11 windows at runtime.

### Wayland native embedding — new in this branch

Enable with the `wayland` cargo feature. Accepts `RawWindowHandle::Wayland`, but the
parent window **must be a realized GTK4 window** — a foreign-toolkit `wl_surface` is
not found and returns `Error::WaylandWindowNotFound`.

```toml
wry = { version = "...", features = ["wayland"] }
```

```rust
let webview = WebViewBuilder::new()
    .with_bounds(wry::Rect {
        position: dpi::LogicalPosition::new(10, 10).into(),
        size:     dpi::LogicalSize::new(800, 600).into(),
    })
    .with_url("https://example.com")
    .build_as_child(&parent)?;
```

For Wayland apps that already own GTK4 windows, prefer `build_gtk` — it avoids the
surface-lookup overhead and works on X11 as well.

---

## 9. New Linux APIs in this branch

The migration adds only what the GTK4/WebKitGTK 6 backend needs:

- `wayland` Cargo feature for raw `WindowHandle::Wayland` embedding in GTK4-owned windows
- `wry::pump_platform_events()` helper to drive the GLib main context from a non-GTK event loop
- The opaque `WebViewHandle` type and its platform extension traits (section 6)
- `Error::WaylandNotSupported` and `Error::WaylandWindowNotFound` for the new embedding path

See [`LINUX.md`](LINUX.md) for details.

---

## 10. Behavioral differences

### IME / CJK input composition now works inline

On `dev`, a `set_enable_preedit(false)` workaround was needed to avoid a WebKitGTK
bug that anchored the Fcitx IME popup at (0,0) instead of the cursor position. That
bug was fixed upstream in WebKitGTK 2.44, so this branch removes the workaround.
Fcitx/Fcitx5 and IBus inline preedit composition now work correctly for CJK users.

**Runtime requirement:** wry's `webkit6` feature gate only requires WebKitGTK 2.42 at
compile time. On a runtime older than 2.44, the original popup-positioning bug is back
with no workaround left in the code — make sure your deployment target ships
webkitgtk-6.0 ≥ 2.44 if inline CJK composition matters to you.

**If your application added its own workaround** for broken preedit positioning or
dropped first characters during composition, you can likely remove it after
migrating — test CJK input to confirm.

---

## 11. Known issues

### GLIBC_PRIVATE symbol error

```
WebKitNetworkProcess: undefined symbol: __libc_pthread_init, version GLIBC_PRIVATE
```

Caused by Snap injecting `SNAP_LIBRARY_PATH`. The sandboxed `WebKitNetworkProcess`
inherits it and resolves `libpthread` from Snap's Ubuntu 20.04 base, which is
ABI-incompatible with the system glibc. Not a wry bug.

### `NeedDebuggerBreak` trap in stderr

```
VM 0x7f... on pid ... received NeedDebuggerBreak trap
```

JavaScriptCore prints this when the JS VM hits a debug-trap with no native debugger
attached. Not an error — the webview continues normally. Only appears in debug builds.

### WebKit's bwrap sandbox aborts in unprivileged containers

**Symptom:** No window ever appears; the `WebKitNetworkProcess` sandbox setup fails at
startup. Common in CI runners and other unprivileged containers, where the `bwrap`
sandbox WebKit uses to isolate its network/web processes can't be set up.

**Fix — environment variable:**
```bash
WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 cargo run --example gtk_simple
```

As the name warns, this disables a real security boundary — fine for a throwaway CI
container, not something to ship in a production build.

### DMA-BUF rendering issues

**Symptom:** Blank webview, GPU crash, or rendering corruption in Docker, CI runners,
or with certain Mesa/Wayland/EGL stacks.

**Fix — environment variable:**
```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 cargo run --example gtk_simple
```

