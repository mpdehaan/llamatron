// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one layer of code for one operating system (answer 972): the system's own About, which Tauri has no call for
//! but the menu item it builds, and, for the test door, a system's Edit item chosen. On macOS each is asked of the
//! application on the main thread; elsewhere there is none yet.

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

/// For the test door: a system's Edit item chosen, its action sent to the web view as the item sends it to the view
/// with the caret.
#[cfg(all(target_os = "macos", feature = "end-to-end"))]
#[expect(
    unsafe_code,
    reason = "the system's editing action is sent through its own call, the block saying why it is sound"
)]
pub(crate) fn choose_system_item<R: Runtime>(
    window: &tauri::WebviewWindow<R>,
    item: llamatron_ux::actions::menus::SystemItem,
) -> tauri::Result<()> {
    use llamatron_ux::actions::menus::SystemItem;
    use objc2::runtime::AnyObject;
    use objc2::{sel, MainThreadMarker};
    use objc2_app_kit::NSApplication;

    let action = match item {
        SystemItem::Cut => sel!(cut:),
        SystemItem::Copy => sel!(copy:),
        SystemItem::Paste => sel!(paste:),
        SystemItem::Delete => sel!(delete:),
    };
    window.with_webview(move |webview| {
        let view = webview.inner().cast::<AnyObject>();
        if let Some(main_thread) = MainThreadMarker::new() {
            // SAFETY: the action is one of the responder's editing actions, which take a sender, and the target is
            // the window's own web view, alive while this runs on the main thread.
            unsafe {
                NSApplication::sharedApplication(main_thread).sendAction_to_from(
                    action,
                    view.as_ref(),
                    None,
                );
            }
        }
    })
}

/// No system's Edit items outside macOS yet.
#[cfg(all(not(target_os = "macos"), feature = "end-to-end"))]
pub(crate) fn choose_system_item<R: Runtime>(
    _: &tauri::WebviewWindow<R>,
    _: llamatron_ux::actions::menus::SystemItem,
) -> tauri::Result<()> {
    Ok(())
}
