// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices an object's rows offer, made from the file's words or from names the set holds, each choice shown by its
//! name.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::plain::AsPlain as _;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format::SetSectionWords;
use crate::objects::groove::choice::{groove_label, groove_place, GrooveChoice};
use crate::objects::naming::name_order;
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
/// Choices sorted by their names, as a picker lists them.
pub(crate) fn in_name_order(mut choices: Vec<LabeledChoice>) -> Vec<LabeledChoice> {
    choices.sort_by_key(|choice| name_order(&choice.label));
    choices
}

pub(crate) fn scale_choices(set: &Setlist) -> Vec<LabeledChoice> {
    let scales = set.items(SetSectionWords::SCALES);
    plain_choices(&scales.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>())
}

/// Every groove, the factory grooves' and the set's own, each by its label in its place among the grooves.
pub(crate) fn groove_choices(set: &Setlist) -> Vec<LabeledChoice> {
    let own = set.items(SetSectionWords::GROOVES).iter().map(|(name, _)| name.as_str());
    let mut names: Vec<&str> = FACTORY_GROOVE_NAMES.iter().copied().chain(own).collect();
    names.sort_by_key(|name| groove_place(name));
    names
        .into_iter()
        .map(|name| LabeledChoice::word(name, groove_label(name).to_string()))
        .collect()
}

/// The choices of a Groove that may be off: no groove here, whatever else chooses one, then every groove.
pub(crate) fn groove_or_off_choices(set: &Setlist) -> Vec<LabeledChoice> {
    let off = LabeledChoice::of(
        GrooveChoice::Without.to_plain(),
        labels::MSG_GROOVE_OFF_OPTION.to_string(),
    )
    .with_short(marks::MSG_GROOVE_OFF_SHOWN.to_string());
    std::iter::once(off).chain(groove_choices(set)).collect()
}
