// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's captured pages, made from the tracker's own screens on duck_blur and written into a folder the window
//! reads them from (git leaves them out): every track's, scene's and clip's page Arrange opens, every page a row of the
//! sidebar opens, the sidebar's lists, and the tracker's splash for the window's boot. Made when the window is built and before its page's tests; this crate goes
//! in stage 1, when the window describes the model itself.

pub mod arrange_pages;
pub mod choices;
pub mod columns;
pub mod constants;
pub mod maker;
pub mod screen_pages;
pub mod screens;
pub mod sidebar_pages;
pub mod splash;
pub mod tab_ids;
pub mod targets;

use std::path::Path;

use llamatron_session::document::Document;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_ux::captured_pages::constants::{ABOUT, CAPTURE_SET, SPLASH};
use llamatron_ux::keys::constants::F3;
use llamatron_ux::looks::arrange::describe_arrange;

use crate::arrange_pages::write_arrange_pages;
use crate::constants::{COPY_FOLDER, PAGES, SIDEBAR};
use crate::maker::UiCaptureMaker;
use crate::screen_pages::dialog_lines;
use crate::screens::UiScreenReader;
use crate::sidebar_pages::sidebar_capture;
use crate::splash::splash_frames;

/// Write every capture into a folder, each file replacing its last whole, and then remove the pages written there
/// before that this run did not write; how many files were written. No page is ever missing while they are made, so
/// that a window or a test reading them meanwhile opens every page.
pub fn write_captures(folder: &Path) -> Result<usize, String> {
    let set = Path::new(CAPTURE_SET);
    let reader = UiScreenReader::of(set, &folder.join(COPY_FOLDER))?;
    let mut maker = UiCaptureMaker::of(reader, folder);
    let arrange = describe_arrange(&Document::open(set)?);
    write_arrange_pages(&mut maker, &arrange)?;
    let sidebar = sidebar_capture(&mut maker)?;
    let path = maker.folder().join(SIDEBAR);
    maker.write(&path, &sidebar)?;
    let about = dialog_lines(&maker.screen(&[F3]), MSG_ABOUT_TITLE);
    let path = maker.folder().join(ABOUT);
    maker.write(&path, &about)?;
    let path = maker.folder().join(SPLASH);
    maker.write(&path, &splash_frames())?;
    let entries = std::fs::read_dir(folder.join(PAGES)).map_err(|problem| problem.to_string())?;
    for entry in entries.flatten() {
        if !maker.written.contains(&entry.path()) {
            std::fs::remove_file(entry.path()).map_err(|problem| problem.to_string())?;
        }
    }
    Ok(maker.written.len())
}
