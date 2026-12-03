// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The widgets that pages and dialogs are built from.

pub mod boxes;
pub mod controls;
pub mod geometry;
pub mod grids;
pub mod map;
pub mod panels;
pub mod theme;
pub mod viewport;

use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PressOutcome {
    NotHandled,
    Changed,
    Chosen(usize),
    Finished,
}

pub trait Widget {
    fn measure(&self, width: usize) -> Size;

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text>;

    fn keys(&self) -> Vec<KeyItem> {
        Vec::new()
    }

    /// `key` is the key as typed, which says which arrow or character it was.
    fn press(&mut self, _item: &KeyItem, _key: &str) -> PressOutcome {
        PressOutcome::NotHandled
    }
}
