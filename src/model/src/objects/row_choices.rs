// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices an object's rows offer, made from the file's words or from names the set holds, each choice shown by its
//! name.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::plain::AsPlain as _;
use llamatron_strings::spoken::as_words;

use crate::file::constants::file_format::SetSectionWords;
use crate::objects::groove::choice::{groove_label, groove_place, GrooveChoice};
use crate::objects::setlist::Setlist;
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// How a choice of the file's words shows on a page.
#[derive(Clone, Copy)]
pub(crate) enum ChoiceNaming {
    AsWritten,
    Words,
}

impl ChoiceNaming {
    fn shown(self, word: &str) -> String {
        match self {
            ChoiceNaming::AsWritten => word.to_string(),
            ChoiceNaming::Words => as_words(word),
        }
    }
}

/// One choice of a word, shown by its name.
pub(crate) fn choice_of(word: &str, names: ChoiceNaming) -> LabeledChoice {
    LabeledChoice::word(word, names.shown(word))
}

/// Choices of names shown as they are written.
pub(crate) fn plain_choices<N: AsRef<str>>(names: &[N]) -> Vec<LabeledChoice> {
    names.iter().map(|name| choice_of(name.as_ref(), ChoiceNaming::AsWritten)).collect()
}

/// The set's scales, by name, in the set's order.
pub(crate) fn scale_choices(set: &Setlist) -> Vec<LabeledChoice> {
    plain_choices(&set.names_in(SetSectionWords::SCALES))
}

/// The names of every groove, the factory grooves' and the set's own, each in its place among the grooves.
fn groove_names(set: &Setlist) -> Vec<&str> {
    let own = set.names_in(SetSectionWords::GROOVES);
    let mut names: Vec<&str> = FACTORY_GROOVE_NAMES.iter().copied().chain(own).collect();
    names.sort_by_key(|name| groove_place(name));
    names
}

/// Every groove a song may play, each by its label.
pub(crate) fn song_groove_choices(set: &Setlist) -> Vec<LabeledChoice> {
    let choice = |name| LabeledChoice::word(name, groove_label(name).to_string());
    groove_names(set).into_iter().map(choice).collect()
}

/// Every groove a scene or a track may choose, each by its label, the one that plays straight as no groove at all.
pub(crate) fn groove_choices(set: &Setlist) -> Vec<LabeledChoice> {
    let plain = |name| GrooveChoice::from_name(name).to_plain();
    let choice = |name| LabeledChoice::of(plain(name), groove_label(name).to_string());
    groove_names(set).into_iter().map(choice).collect()
}
