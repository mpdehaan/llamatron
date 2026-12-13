// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a scale, and shows its notes on a keyboard.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::objects::setlist::uses::{
    clip_slots_naming, counted, join_in_sentence, scenes_naming, songs_naming,
};
use llamatron_model::values::scale::{scale_notes, ScaleType};
use llamatron_session::document::addresses::ScaleRef;
use llamatron_session::document::history::Renames;
use llamatron_strings::messages;

use crate::fields::{layout, NameLayout, PageLayout, SettingsPage};
use crate::keybindings::{KeyClass, ScalePage as Keys};
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, HasKeyClass, Identity,
};
use crate::prelude::*;
use crate::screen::drawing::{Styles, INDENT};
use crate::screen::themes::{self, Color};
use crate::widgets::grids::keyboard::{Keyboard, KeyboardView};
use crate::widgets::map::Map;
use crate::widgets::Widget;

pub(crate) fn scale_kind_name(kind: &str) -> Option<ScaleType> {
    ScaleType::named(kind)
}

pub(crate) struct ScalePage {
    pub(crate) name: String,
}

impl ScalePage {
    fn root_and_kind(&self, app: &App) -> (String, String) {
        match app.session.document.setlist().named_scale(&self.name) {
            Some(found) => (found.get(&ROOT), found.get(&KIND)),
            None => (String::new(), String::new()),
        }
    }

    fn uses_line(&self, app: &App) -> String {
        let setlist = app.session.document.setlist();
        let counts = [
            (
                songs_naming(setlist, SetSectionWords::SCALES, &self.name).len(),
                messages::MSG_SONGS_COUNTED,
            ),
            (
                scenes_naming(setlist, SetSectionWords::SCALES, &self.name).len(),
                messages::MSG_SCENES_COUNTED,
            ),
            (
                clip_slots_naming(setlist, SetSectionWords::SCALES, &self.name).len(),
                messages::MSG_CLIPS_COUNTED,
            ),
        ];
        let parts: Vec<String> = counts
            .iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, words)| counted(*count, words))
            .collect();
        if parts.is_empty() {
            return messages::MSG_SCALE_UNUSED_NOTE.to_string();
        }
        named(
            messages::MSG_SCALE_USES_NOTE,
            &[(fill::USES, join_in_sentence(&parts).as_str().into())],
        )
    }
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
        follow_name(&mut self.name, section, renames);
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

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let (root, kind) = self.root_and_kind(app);
        let notes = named(
            messages::MSG_SCALE_NOTES_DETAIL,
            &[
                (fill::ROOT, root.as_str().into()),
                (fill::KIND, ScaleType::shown_name_of(&kind).as_str().into()),
                (fill::NOTES, scale_notes(&root, &kind).as_str().into()),
            ],
        );
        let half_steps = scale_kind_name(&kind).map_or(Vec::new(), |kind| kind.shape().to_vec());
        let mut lines = vec![
            Text::styled(&format!("{INDENT}{notes}"), Styles::DIM),
            Text::styled(&self.uses_line(app), Styles::DIM),
            Text::default(),
        ];
        let keyboard = Keyboard { root, half_steps, chord: Vec::new() };
        let view = KeyboardView { rows: keyboard.plain_rows() };
        lines.extend(view.draw(width, &mut Map::default()));
        lines
    }
}
