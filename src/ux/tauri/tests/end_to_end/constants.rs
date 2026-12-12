// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the page's tests find what they run, each path from this crate's folder.

/// The program that runs the page headless, the runner it is started with, and the built page it loads.
pub(crate) const HEADLESS_PAGE: &str = "web/headless_page.mjs";
pub(crate) const NODE: &str = "node";
pub(crate) const BUILT_PAGE: &str = "web/dist";
/// Where Playwright keeps its browsers, fetched by `make -f Makefile.dev test-page` into the scratch folder, and the
/// variable that tells it so.
pub(crate) const BROWSERS: &str = "../../../scratch/playwright-browsers";
pub(crate) const BROWSERS_VARIABLE: &str = "PLAYWRIGHT_BROWSERS_PATH";
/// Where each page's picture is saved, in the scratch folder, never committed, and its kind of file.
pub(crate) const PICTURES: &str = "../../../scratch/pictures";
pub(crate) const PICTURE_EXTENSION: &str = "png";
/// The keys list's picture's name.
pub(crate) const KEYS_LIST_PICTURE: &str = "keys_list";
/// The picture's name of a choice field's dropdown open.
pub(crate) const DROPDOWN_PICTURE: &str = "dropdown";
/// The top bar's clock's name, as the door reports it, by its mark on the page
/// (`src/ux/tauri/web/src/shell/TopBar.tsx`).
pub(crate) const CLOCK: &str = "clock";
/// The top bar's program name, at its left; and the set's file name after it, which is cut at its right where the bar
/// is crowded.
pub(crate) const HOME: &str = "home";
pub(crate) const NAMES: &str = "set-name";
/// The mark of a button lit on the page (`src/ux/tauri/web/src/widgets/ButtonBar.tsx`).
pub(crate) const LIT: &str = "lit";
/// The mark of a button greyed on the page, its action not applying.
pub(crate) const GREYED: &str = "greyed";
/// The clipboard events the web engine raises for the system's Cut, Copy and Paste.
pub(crate) const SYSTEM_ITEM_EVENTS: [&str; 3] = ["cut", "copy", "paste"];
/// The tabs of a track's page: as many clicks of a chevron as reach the last.
pub(crate) const TRACK_TABS: u32 = 9;
