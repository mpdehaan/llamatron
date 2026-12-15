// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Says what an import made, and its warnings.

use llamatron_importers::import::ImportResult;
use llamatron_session::drawing::wrapped;
use llamatron_strings::text::importing;

use crate::keybindings::{ImportedDialog as DoneKeys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

pub(crate) struct ImportedDialog {
    messages: Vec<String>,
    warnings: Vec<String>,
}

impl ImportedDialog {
    pub(crate) fn new(imported: &ImportResult) -> ImportedDialog {
        let mut messages = vec![named(
            importing::MSG_IMPORTED_SONG,
            &[
                (fill::NAME, imported.song.name.as_str().into()),
                (fill::TRACKS, imported.tracks.into()),
                (fill::PATTERNS, imported.patterns.into()),
                (fill::SCENES, imported.scenes.into()),
            ],
        )];
        if !imported.warnings.is_empty() {
            messages.push(importing::MSG_IMPORTED_WARNINGS.to_string());
        }
        ImportedDialog { messages, warnings: imported.warnings.clone() }
    }
}

impl HasKeyClass for ImportedDialog {
    fn name(&self) -> &'static str {
        "ImportedDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &DoneKeys::CLASS
    }
}

impl Keyed for ImportedDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&DoneKeys::CLASS, &DoneKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&DoneKeys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for ImportedDialog {
    fn box_lines(&self, _app: &App, width: usize) -> Vec<Text> {
        let lines = |inner: usize| {
            let mut lines: Vec<Text> =
                self.messages.iter().flat_map(|message| wrapped(message, inner)).collect();
            for warning in &self.warnings {
                lines.push(Text::default());
                lines.extend(wrapped(warning, inner));
            }
            lines.push(Text::default());
            let button = ButtonRow::named(&[importing::MSG_IMPORTED_BUTTON], Some(0));
            lines.extend(button.boxed_lines());
            lines
        };
        DialogFrame::titled(importing::MSG_IMPORTED_TITLE, TitleKind::Confirm, &lines, &[])
            .drawn(width)
    }
}
