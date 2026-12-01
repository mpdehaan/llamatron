// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One scale's page: its name, root and kind, and under them its
//! notes, what uses it, and a keyboard with the scale's keys filled and the root bracketed.

use llamatron_model::schema::tables::file_format::{ScaleSetting, Section};
use llamatron_model::values::scale::ScaleType;
use llamatron_names::fill;
use llamatron_strings::{labels, messages, named};

use crate::fields::owner::ScaleRef;
use crate::fields::presented::scale_pickers::root_and_kind;
use crate::fields::{layout, Layout, Name, SettingsPage};
use crate::keybindings::{KeyClass, ScalePage as Keys};
use crate::music::scales::{scale_label, scale_notes};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::{Style, INDENT};
use crate::ui::page::{Identity, Named};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::uses::{clip_slots_naming, counted, in_a_sentence, scenes_naming, songs_naming};
use crate::widgets::grids::keyboard::{Keyboard, KeyboardView};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// The kind of scale a file names.
pub fn scale_kind_name(kind: &str) -> Option<ScaleType> {
    ScaleType::named(kind)
}

pub struct ScalePage {
    pub name: String,
}

impl ScalePage {
    fn root_and_kind(&self, app: &App) -> (String, String) {
        root_and_kind(app, &self.name)
    }

    fn uses_line(&self, app: &App) -> String {
        let setlist = app.document.get_setlist();
        let counts = [
            (
                songs_naming(setlist, Section::SCALES, &self.name).len(),
                messages::MSG_SONGS_COUNTED,
            ),
            (
                scenes_naming(setlist, Section::SCALES, &self.name).len(),
                messages::MSG_SCENES_COUNTED,
            ),
            (
                clip_slots_naming(setlist, Section::SCALES, &self.name).len(),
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
            &[(fill::USES, in_a_sentence(&parts).as_str().into())],
        )
    }
}

impl Named for ScalePage {
    fn name(&self) -> &'static str {
        "ScalePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ScalePage {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::SCALES;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::SCALES, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::SCALES.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::SCALES).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SCALES)
    }
}

impl SettingsPage for ScalePage {
    type Owner = ScaleRef;

    fn owner(&self) -> ScaleRef {
        ScaleRef {
            name: self.name.clone(),
        }
    }

    fn layout(&self, _app: &App) -> Layout<ScaleRef> {
        let name = Name::Listed {
            section: Section::SCALES,
            name: self.name.clone(),
            prompt: messages::MSG_RENAME_SCALE_PROMPT,
        };
        Layout {
            name: Some(name),
            fields: vec![
                layout::Field::of(ScaleSetting::ROOT),
                layout::Field::of(ScaleSetting::TYPE),
            ],
            ..Layout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let (root, kind) = self.root_and_kind(app);
        let notes = named(
            messages::MSG_SCALE_NOTES_DETAIL,
            &[
                (fill::ROOT, root.as_str().into()),
                (fill::KIND, scale_label(&kind).as_str().into()),
                (fill::NOTES, scale_notes(&root, &kind).as_str().into()),
            ],
        );
        let half_steps =
            scale_kind_name(&kind).map_or(Vec::new(), |kind| kind.get_shape().to_vec());
        let mut lines = vec![
            Text::styled(&format!("{INDENT}{notes}"), Style::DIM),
            Text::styled(&self.uses_line(app), Style::DIM),
            Text::default(),
        ];
        let keyboard = Keyboard {
            root,
            half_steps,
            chord: Vec::new(),
        };
        let view = KeyboardView {
            rows: keyboard.plain_rows(),
        };
        lines.extend(view.draw(width, &mut Map::default()));
        lines
    }
}
