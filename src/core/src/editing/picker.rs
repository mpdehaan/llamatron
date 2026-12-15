// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a setting's picker says beside its values, declared with the setting's place on its object so that every front
//! end says the same: the choice that gives the setting back to where it comes from, the text each choice is explained
//! by, the word for none, what is said where there is nothing to pick, whether stepping past the last value comes
//! round to the first, and the order its choices are listed in.

/// The first choice of a picker, which gives the setting back to where it comes from when left out, such as a clip's
/// Scale back to the scene's: its label, and what it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResetChoice {
    pub label: &'static str,
    pub description: &'static str,
}

impl ResetChoice {
    /// A reset choice by its label alone, with nothing said of what it does.
    pub const fn labeled(label: &'static str) -> ResetChoice {
        ResetChoice { label, description: "" }
    }
}

/// What a picker says where there is nothing to pick, such as a clip's Morph with no other pattern: a title and a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyPicker {
    pub title: &'static str,
    pub line: &'static str,
}

/// Whether stepping a value past either end stops there or comes round to the other end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EndBehavior {
    #[default]
    Stop,
    Wrap,
}

/// The order a picker lists its choices in: by name, as every picker of names does, or in the order offered, where the
/// things have an order of their own, as a song's tracks in Arrange's columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickerOrder {
    #[default]
    ByName,
    AsOffered,
}

/// A group of a picker's choices under a heading, by their keys, such as the scales of Asia; a group with no heading
/// stands without one, such as a column of the root's keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerGroup {
    pub heading: Option<&'static str>,
    pub keys: Vec<String>,
}

/// A page of a grouped picker: its name, None for a picker of one page, and its columns, each of groups top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerPage {
    pub label: Option<&'static str>,
    pub columns: Vec<Vec<PickerGroup>>,
}

/// What a setting's picker says beside its values; nothing of its own by default.
#[derive(Clone, Copy, Debug, Default)]
pub struct PickerText {
    pub reset: Option<ResetChoice>,
    /// The text each value is explained by, beside it in the picker.
    pub descriptions: Option<fn(&str) -> Option<&'static str>>,
    /// The word a choice of no value shows by, such as a shape's whole span.
    pub none_label: Option<&'static str>,
    pub empty: Option<EmptyPicker>,
    pub ends: EndBehavior,
    pub order: PickerOrder,
    /// The pages its choices are laid out on in groups; None for a plain list.
    pub pages: Option<fn() -> Vec<PickerPage>>,
}
