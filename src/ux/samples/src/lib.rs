// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's sample pages, made from the tracker's own screens on duck_blur and written into a folder the window
//! reads them from (git leaves them out): every track's, scene's and clip's page Arrange opens, every page a row of the
//! sidebar opens, and the sidebar's lists. Made when the window is built and before its page's tests; this crate goes
//! in stage 1, when the window describes the model itself.

pub mod arrange_pages;
pub mod choices;
pub mod columns;
pub mod constants;
pub mod maker;
pub mod screen_pages;
pub mod screens;
pub mod sidebar_pages;
pub mod tab_ids;
pub mod targets;

use std::path::Path;

use llamatron_ux::description::arrange::ArrangeDescription;
use llamatron_ux::sample_pages::sample_file::SampleFile;

use crate::arrange_pages::write_arrange_pages;
use crate::constants::{COPY_FOLDER, PAGES, SET, SIDEBAR};
use crate::maker::SampleMaker;
use crate::screens::ScreenReader;
use crate::sidebar_pages::sidebar_sample;

/// Write every sample into a folder, the pages written there before gone first; how many files were written.
pub fn write_samples(folder: &Path) -> Result<usize, String> {
    let pages = folder.join(PAGES);
    if pages.exists() {
        std::fs::remove_dir_all(&pages).map_err(|problem| problem.to_string())?;
    }
    let reader = ScreenReader::of(Path::new(SET), &folder.join(COPY_FOLDER))?;
    let mut maker = SampleMaker::of(reader, folder);
    let arrange: ArrangeDescription = SampleFile::Arrange.read();
    write_arrange_pages(&mut maker, &arrange)?;
    let sidebar = sidebar_sample(&mut maker)?;
    let path = maker.folder().join(SIDEBAR);
    maker.write(&path, &sidebar)?;
    Ok(maker.written)
}
