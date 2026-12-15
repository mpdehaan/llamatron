// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Copies an item a list shows, through the model's one Copy, and says what a list offers to do to an item.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::setlist::Setlist;

use crate::document::Document;

impl Document {
    /// Copies an item of a section a list shows under a name made from its own; the copy's name.
    pub fn copy_named(&mut self, section: &str, name: &str) -> Result<String, String> {
        let mut copy = Ok(String::new());
        self.change_set_where(|setlist| {
            copy = setlist.copy_listed(section, name);
            copy.is_ok()
        });
        copy.map_err(ValueError::into_message)
    }

    /// What a list of a section offers to do to an item: a copy of anything the section shows, such as a factory
    /// groove, and the rest only to an item the set holds.
    pub fn actions_on(&self, section: &str, name: &str) -> Vec<ListActionKind> {
        let is_held = self.setlist().item(section, name).is_some();
        let is_shown = is_held || self.setlist().names_of(section).iter().any(|each| each == name);
        let offered = |kind: &ListActionKind| match kind {
            ListActionKind::Add => false,
            ListActionKind::Copy => is_shown,
            _ => is_held,
        };
        Setlist::actions(section).iter().map(|action| action.kind).filter(offered).collect()
    }
}
