// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a mockup's picture is taken with: the window page's fonts, Playwright, and the page the mockup is put on.

/// The style sheet that declares the window page's fonts, and the folder of their files.
pub(crate) const STYLES: &str = "src/ux/tauri/web/styles/tokens.css";
pub(crate) const FONTS: &str = "src/ux/tauri/web/fonts";
/// How the style sheet starts and ends a font's declaration, and starts the path of its file.
pub(crate) const FONT_START: &str = "@font-face";
pub(crate) const FONT_END: char = '}';
pub(crate) const FONT_PATH: &str = "url('/";
/// Playwright, where its browsers are, and the variable that tells it so.
pub(crate) const PLAYWRIGHT: &str = "src/ux/tauri/web/node_modules/.bin/playwright";
pub(crate) const BROWSERS: &str = "scratch/playwright-browsers";
pub(crate) const BROWSERS_VARIABLE: &str = "PLAYWRIGHT_BROWSERS_PATH";
/// Playwright's command that takes a picture of a page in its WebKit, at the two pixels to a point that the device
/// named has; and its option for the page's size.
pub(crate) const TAKE_PICTURE: [&str; 5] = [
    "screenshot",
    "--browser",
    "webkit",
    "--device",
    "Desktop Safari",
];
pub(crate) const VIEWPORT: &str = "--viewport-size";
/// The page the mockup is put on, deleted once its picture is taken, and what the page says before its fonts and between
/// them and the mockup.
pub(crate) const PAGE: &str = "scratch/run/mockup_picture.html";
pub(crate) const PAGE_START: &str = "<!doctype html><meta charset=\"utf-8\"><style>";
pub(crate) const PAGE_RULES: &str = "body{margin:0}svg{display:block}text{white-space:pre}</style>";
/// The kind of file the picture is.
pub(crate) const PICTURE: &str = "png";
