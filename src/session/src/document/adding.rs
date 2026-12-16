// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds scales and grooves to the set.

use llamatron_core::editing::refused::Refused;
use llamatron_model::file::constants::file_format::{ChordQualityWords, SetSectionWords};
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::Item;

use crate::document::Document;

const NEW_SCALE_ROOT: &str = "C";
const NEW_GROOVE_CELL_COUNT: usize = 16;

impl Document {
    /// Adds an item to a section of the set, as one step of its history; refused where an item of the section has
    /// the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), Refused> {
        Ok(self.change_set_in(|scope| scope.setlist.add_item(section, name, item))?)
    }

    pub fn add_scale(&mut self, name: &str) -> Result<(), Refused> {
        let scale = NamedScale::of(NEW_SCALE_ROOT, ChordQualityWords::MAJOR)?;
        self.add_item(SetSectionWords::SCALES, name, Item::Scale(scale))
    }

    /// Adds a new groove of straight cells.
    pub fn add_groove(&mut self, name: &str) -> Result<(), Refused> {
        let groove = Groove::straight(NEW_GROOVE_CELL_COUNT)?;
        self.add_item(SetSectionWords::GROOVES, name, Item::Groove(groove))
    }
}
