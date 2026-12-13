// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The About dialog: the program's version, where to read more of it, and its license.

use llamatron_session::version::{BUILD_DATE, BUILD_TIME, PROGRAM_VERSION};
use llamatron_strings::text::about;

use crate::constants::characters;
use crate::keybindings::{AboutDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

pub(crate) struct AboutDialog;

impl AboutDialog {
    /// The version and when it was built, the program's addresses on the web, and its license and copyright.
    fn lines() -> Vec<Text> {
        let version = named(
            about::MSG_ABOUT_VERSION,
            &[
                (fill::VERSION, PROGRAM_VERSION.into()),
                (fill::DATE, BUILD_DATE.into()),
                (fill::TIME, BUILD_TIME.into()),
            ],
        );
        let year = BUILD_DATE.split(characters::DATE_SEPARATOR).next().unwrap_or_default();
        let words = [
            version,
            about::MSG_ABOUT_WEB.to_string(),
            about::MSG_ABOUT_BLOG.to_string(),
            named(about::MSG_ABOUT_MORE, &[(fill::SITE, about::MSG_SITE.into())]),
            String::new(),
            about::MSG_ABOUT_LICENSE.to_string(),
            named(about::MSG_ABOUT_COPYRIGHT, &[(fill::YEAR, year.into())]),
        ];
        words.iter().map(|line| Text::plain(line)).collect()
    }
}

impl HasKeyClass for AboutDialog {
    fn name(&self) -> &'static str {
        "AboutDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for AboutDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&Keys::CLASS, &Keys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&Keys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for AboutDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = self.keys(app);
        DialogFrame::titled(
            about::MSG_ABOUT_TITLE,
            TitleKind::Confirm,
            &|_| AboutDialog::lines(),
            &keys,
        )
        .drawn(width)
    }
}
