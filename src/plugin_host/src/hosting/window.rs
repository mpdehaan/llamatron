// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plugin's own window on macOS: a window of this process with the plugin's editor view in it, sized from the
//! editor and following its resizing, drawn entirely by the plugin, outside llamatron's window.
//!
//! The editor is attached to the window's content view as VST3's NSView platform type, sized by `getSize`, resized
//! through the host's plug frame (`resizeView`, then `onSize`), and removed before the window goes, as Ardour's
//! `gtk2_ardour/vst3_nsview_plugin_ui.mm` (GPL-2.0-or-later) does. The window is not released when closed, an idea
//! Ardour and rust-vst3-host (MIT, Helge Sverre) share.

#![expect(
    unsafe_code,
    reason = "the plugin's editor is called through VST3's C interfaces and the window made through AppKit, each block saying why it is sound"
)]

use std::ffi::c_void;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSEventMask, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};
use vst3::Steinberg::Vst::{IEditController, IEditControllerTrait, ViewType::kEditor};
use vst3::Steinberg::{
    kInvalidArgument, kPlatformTypeNSView, kResultOk, kResultTrue, tresult, IPlugFrame,
    IPlugFrameTrait, IPlugView, IPlugViewTrait, ViewRect,
};
use vst3::{Class, ComPtr, ComRef, ComWrapper};

use super::constants::{EVENT_WAIT_SECONDS, PUTS_OFF_DRAWING, RELEASED_WHEN_CLOSED, TAKES_EVENT};
use super::HostingError;

/// The plug frame the editor asks to be resized through: the window it is in.
struct PlugFrame {
    window: Retained<NSWindow>,
}

impl Class for PlugFrame {
    type Interfaces = (IPlugFrame,);
}

impl IPlugFrameTrait for PlugFrame {
    unsafe fn resizeView(&self, view: *mut IPlugView, size: *mut ViewRect) -> tresult {
        if view.is_null() || size.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the editor passes itself, live, and one whole rectangle; both checked not null.
        unsafe {
            self.window.setContentSize(size_of_rect(&*size));
            ComRef::from_raw(view).map_or(kInvalidArgument, |view| view.onSize(size))
        }
    }
}

/// Start this process as an AppKit application of the background: no icon in the Dock, but a window it opens can
/// take the keyboard.
pub(crate) fn start_application(main_thread: MainThreadMarker) -> Retained<NSApplication> {
    let application = NSApplication::sharedApplication(main_thread);
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    application.finishLaunching();
    application
}

/// Give AppKit the main thread for each event waiting, waiting a short while for one, so that the plugin's window
/// and the plugin's own timers run.
pub(crate) fn pump_events(application: &NSApplication) {
    let until = NSDate::dateWithTimeIntervalSinceNow(EVENT_WAIT_SECONDS);
    // SAFETY: AppKit's own run loop mode, a static it defines and never changes.
    let mode = unsafe { NSDefaultRunLoopMode };
    while let Some(event) = application.nextEventMatchingMask_untilDate_inMode_dequeue(
        NSEventMask::Any,
        Some(&until),
        mode,
        TAKES_EVENT,
    ) {
        application.sendEvent(&event);
    }
}

/// A rectangle's size in AppKit's points.
fn size_of_rect(rect: &ViewRect) -> NSSize {
    NSSize::new(f64::from(rect.right - rect.left), f64::from(rect.bottom - rect.top))
}

/// The plugin's editor in a window of its own.
pub(crate) struct PluginWindow {
    view: ComPtr<IPlugView>,
    frame: ComWrapper<PlugFrame>,
}

impl PluginWindow {
    /// Open the controller's editor in a new window with a title, in front of the others.
    pub(crate) fn open(
        controller: &ComPtr<IEditController>,
        title: &str,
        main_thread: MainThreadMarker,
    ) -> Result<PluginWindow, HostingError> {
        // SAFETY: the controller is live; the editor it makes, where it has one, is an owned reference.
        let view = unsafe { ComPtr::from_raw(controller.createView(kEditor)) }
            .ok_or(HostingError::NoWindow)?;
        // SAFETY: the view is live and is asked about a platform type by its C string.
        if unsafe { view.isPlatformTypeSupported(kPlatformTypeNSView) } != kResultTrue {
            return Err(HostingError::NoWindow);
        }
        let mut size = ViewRect { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: the view writes its size into the rectangle given.
        unsafe { view.getSize(&mut size) };
        // SAFETY: the view is live.
        let is_resizable = unsafe { view.canResize() } == kResultTrue;
        let window = make_window(main_thread, size_of_rect(&size), is_resizable);
        window.setTitle(&NSString::from_str(title));
        let frame = ComWrapper::new(PlugFrame { window: window.clone() });
        let content = window.contentView().ok_or(HostingError::NoWindow)?;
        // SAFETY: the frame lives as long as the window, which clears it in drop; the content view lives as long as
        // the window, and the editor is attached to it as the NSView its platform type names.
        unsafe {
            view.setFrame(
                frame
                    .as_com_ref::<IPlugFrame>()
                    .map_or(std::ptr::null_mut(), |frame| frame.as_ptr()),
            );
            if view.attached(
                Retained::as_ptr(&content).cast_mut().cast::<c_void>(),
                kPlatformTypeNSView,
            ) != kResultOk
            {
                return Err(HostingError::NoWindow);
            }
        }
        window.center();
        let opened = PluginWindow { view, frame };
        opened.bring_to_front(main_thread);
        Ok(opened)
    }

    /// Bring the window in front of every other, llamatron's own included, back from the Dock where it is minimized. The
    /// window is ordered in front whether or not macOS lets this process, which is not the one the person works in,
    /// become the active one.
    pub(crate) fn bring_to_front(&self, main_thread: MainThreadMarker) {
        let window = &self.frame.window;
        if window.isMiniaturized() {
            window.deminiaturize(None);
        }
        window.makeKeyAndOrderFront(None);
        window.orderFrontRegardless();
        NSApplication::sharedApplication(main_thread).activate();
    }

    /// Whether the person closed the window with its own close button; one minimized to the Dock is still open.
    pub(crate) fn is_closed(&self) -> bool {
        let window = &self.frame.window;
        !window.isVisible() && !window.isMiniaturized()
    }
}

/// A titled window that closes and minimizes, of a content size, released only by its owner.
fn make_window(
    main_thread: MainThreadMarker,
    size: NSSize,
    is_resizable: bool,
) -> Retained<NSWindow> {
    let mut style =
        NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
    if is_resizable {
        style |= NSWindowStyleMask::Resizable;
    }
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), size);
    // SAFETY: a new window made on the main thread, buffered as every AppKit window; it is not released when closed,
    // since its owner releases it.
    unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main_thread),
            rect,
            style,
            NSBackingStoreType::Buffered,
            PUTS_OFF_DRAWING,
        );
        window.setReleasedWhenClosed(RELEASED_WHEN_CLOSED);
        window
    }
}

impl Drop for PluginWindow {
    fn drop(&mut self) {
        // SAFETY: the editor is live and attached; it is removed and its frame cleared before the window closes.
        unsafe {
            self.view.removed();
            self.view.setFrame(std::ptr::null_mut());
        }
        self.frame.window.close();
    }
}
