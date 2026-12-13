// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a scale's page shows under its settings, as every front end draws it: its notes, what uses it, and its notes on
//! a keyboard.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::objects::setlist::uses::{
    clip_slots_naming, counted, join_in_sentence, scenes_naming, songs_naming,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::values::scale::{scale_notes, ScaleType};
use llamatron_strings::messages;

use crate::drawing::keyboard::{Keyboard, KeyboardView};
use crate::drawing::text::Text;
use crate::drawing::{Styles, INDENT};
use crate::prelude::*;

/// The lines under a scale's settings: its root, kind and notes, what uses it, a blank, and its keyboard.
pub fn scale_remarks(setlist: &Setlist, name: &str) -> Vec<Text> {
    let (root, kind) = match setlist.named_scale(name) {
        Some(found) => (found.get(&ROOT), found.get(&KIND)),
        None => (String::new(), String::new()),
    };
    let notes = named(
        messages::MSG_SCALE_NOTES_DETAIL,
        &[
            (fill::ROOT, root.as_str().into()),
            (fill::KIND, ScaleType::shown_name_of(&kind).as_str().into()),
            (fill::NOTES, scale_notes(&root, &kind).as_str().into()),
        ],
    );
    let half_steps = ScaleType::named(&kind).map_or(Vec::new(), |kind| kind.shape().to_vec());
    let mut lines = vec![
        Text::styled(&format!("{INDENT}{notes}"), Styles::DIM),
        Text::styled(&uses_line(setlist, name), Styles::DIM),
        Text::default(),
    ];
    let keyboard = Keyboard { root, half_steps, chord: Vec::new() };
    lines.extend(KeyboardView { rows: keyboard.plain_rows() }.lines());
    lines
}

/// What uses a scale, counted by songs, scenes and clips; a note that nothing does.
fn uses_line(setlist: &Setlist, name: &str) -> String {
    let section = SetSectionWords::SCALES;
    let counts = [
        (songs_naming(setlist, section, name).len(), messages::MSG_SONGS_COUNTED),
        (scenes_naming(setlist, section, name).len(), messages::MSG_SCENES_COUNTED),
        (clip_slots_naming(setlist, section, name).len(), messages::MSG_CLIPS_COUNTED),
    ];
    let parts: Vec<String> = counts
        .iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, words)| counted(*count, words))
        .collect();
    if parts.is_empty() {
        return messages::MSG_SCALE_UNUSED_NOTE.to_string();
    }
    named(messages::MSG_SCALE_USES_NOTE, &[(fill::USES, join_in_sentence(&parts).as_str().into())])
}
