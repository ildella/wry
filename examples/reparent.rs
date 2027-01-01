// Copyright 2020-2023 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

fn main() -> wry::Result<()> {
  #[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
  ))]
  return linux_main();

  #[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
  )))]
  return non_linux_main();
}

/// Linux / BSD: GTK4 reparenting between two containers.
#[cfg(any(
  target_os = "linux",
  target_os = "dragonfly",
  target_os = "freebsd",
  target_os = "netbsd",
  target_os = "openbsd",
))]
fn linux_main() -> wry::Result<()> {
  use std::{cell::Cell, cell::RefCell, rc::Rc};

  use gtk4::prelude::*;
  use wry::{WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

  gtk4::init().unwrap();

  let app = gtk4::Application::new(None::<&str>, Default::default());
  app.connect_activate(|app| {
    let window = gtk4::ApplicationWindow::new(app);
    window.set_title(Some("Reparent Example"));
    window.set_default_size(600, 400);
    let first = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    window.set_child(Some(&first));
    window.present();

    let window2 = gtk4::ApplicationWindow::new(app);
    window2.set_title(Some("Reparent Example 2"));
    window2.set_default_size(600, 400);
    let second = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    window2.set_child(Some(&second));
    window2.present();

    let webview = RefCell::new(Some(
      WebViewBuilder::new()
        .with_url("https://tauri.app")
        .build_gtk(&first)
        .unwrap(),
    ));
    let in_first = Rc::new(Cell::new(true));

    let controller = gtk4::EventControllerKey::new();
    controller.connect_key_pressed(move |_, keyval, _, _| {
      if keyval == gtk4::gdk::Key::x {
        if let Some(webview) = webview.borrow().as_ref() {
          if in_first.get() {
            webview.reparent_gtk(&second).unwrap();
          } else {
            webview.reparent_gtk(&first).unwrap();
          }
          in_first.set(!in_first.get());
        }
        gtk4::glib::Propagation::Stop
      } else {
        gtk4::glib::Propagation::Proceed
      }
    });
    window.add_controller(controller);
  });

  app.run();
  Ok(())
}

#[cfg(not(any(
  target_os = "linux",
  target_os = "dragonfly",
  target_os = "freebsd",
  target_os = "netbsd",
  target_os = "openbsd",
)))]
fn non_linux_main() -> wry::Result<()> {
  use tao::{
    event::{ElementState, Event, KeyEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::Key,
    window::WindowBuilder,
  };
  use wry::WebViewBuilder;

  #[cfg(target_os = "macos")]
  use {objc2_app_kit::NSWindow, tao::platform::macos::WindowExtMacOS, wry::WebViewExtMacOS};
  #[cfg(target_os = "windows")]
  use {tao::platform::windows::WindowExtWindows, wry::WebViewExtWindows};

  let event_loop = EventLoop::new();
  let window = WindowBuilder::new().build(&event_loop).unwrap();
  let window2 = WindowBuilder::new().build(&event_loop).unwrap();

  let builder = WebViewBuilder::new().with_url("https://tauri.app");
  let webview = builder.build(&window)?;

  let mut webview_container = window.id();

  event_loop.run(move |event, _event_loop, control_flow| {
    *control_flow = ControlFlow::Wait;

    match event {
      Event::WindowEvent {
        event: WindowEvent::CloseRequested,
        ..
      } => *control_flow = ControlFlow::Exit,

      Event::WindowEvent {
        event:
          WindowEvent::KeyboardInput {
            event:
              KeyEvent {
                logical_key: Key::Character("x"),
                state: ElementState::Pressed,
                ..
              },
            ..
          },
        ..
      } => {
        let new_parent = if webview_container == window.id() {
          &window2
        } else {
          &window
        };
        webview_container = new_parent.id();

        #[cfg(target_os = "macos")]
        webview
          .reparent(new_parent.ns_window() as *mut NSWindow)
          .unwrap();
        #[cfg(target_os = "windows")]
        webview.reparent(new_parent.hwnd()).unwrap();
      }
      _ => {}
    }
  });
}
