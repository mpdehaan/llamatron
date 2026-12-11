// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one layer of code for one operating system (answer 972): the system's own About, which Tauri has no call for
//! but the menu item it builds. On macOS it is asked of the application on the main thread; elsewhere there is none
//! yet.

use tauri::{AppHandle, Runtime};

/// The system's own About panel, naming the program, its version and its icon.
#[cfg(target_os = "macos")]
pub(crate) fn show_about<R: Runtime>(app: &AppHandle<R>) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;

    let _ = app.run_on_main_thread(|| {
        if let Some(main_thread) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main_thread).orderFrontStandardAboutPanel(None);
        }
    });
}

/// No system's About outside macOS yet.
#[cfg(not(target_os = "macos"))]
pub(crate) fn show_about<R: Runtime>(_: &AppHandle<R>) {}
