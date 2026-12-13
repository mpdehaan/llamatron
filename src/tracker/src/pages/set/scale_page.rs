// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a scale, and shows its notes on a keyboard.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::values::scale::ScaleType;
use llamatron_session::document::addresses::ScaleRef;
use llamatron_session::document::history::Renames;
use llamatron_session::drawing::scale_keyboard::scale_remarks;
use llamatron_strings::messages;

use crate::fields::{layout, NameLayout, PageLayout, SettingsPage};
use crate::keybindings::{KeyClass, ScalePage as Keys};
use crate::page_core::page::{editing_caption, item_crumb, named_exists, HasKeyClass, Identity};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) fn scale_kind_name(kind: &str) -> Option<ScaleType> {
    ScaleType::named(kind)
}

pub(crate) struct ScalePage {
    pub(crate) name: String,
}

impl HasKeyClass for ScalePage {
    fn name(&self) -> &'static str {
        "ScalePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ScalePage {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = SetSectionWords::SCALES;
        renames.follow(&mut self.name, section);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, SetSectionWords::SCALES, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::SCALES.to_string(), item_crumb(self.name.as_str())]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = SetSection::Scales.shown_name().to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SCALES)
    }
}

impl SettingsPage for ScalePage {
    type Target = ScaleRef;

    fn target(&self) -> ScaleRef {
        ScaleRef { name: self.name.clone() }
    }

    fn layout(&self, _app: &App) -> PageLayout<ScaleRef> {
        let name = NameLayout::Listed {
            section: SetSectionWords::SCALES,
            name: self.name.clone(),
            prompt: messages::MSG_RENAME_SCALE_PROMPT,
        };
        PageLayout {
            name: Some(name),
            fields: vec![layout::FieldLayout::new(ROOT.id()), layout::FieldLayout::new(KIND.id())],
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, _width: usize) -> Vec<Text> {
        scale_remarks(app.session.document.setlist(), &self.name)
    }
}
