// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides the style for each kind of thing that widgets draw.

use crate::screen::drawing::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Label,
    Chosen,
    Value,
    Heading,
    Remark,
    Key,
    Edge,
    DimEdge,
    ChosenEdge,
    Refusal,
    Cursor,
    ChordKey,
    ScaleKey,
    OutsideKey,
    Playing,
    Sounding,
    Stock,
    GridFrame,
    GridLine,
}

pub fn style_of(role: Role) -> &'static str {
    match role {
        Role::Plain | Role::Label | Role::Value | Role::Edge => Style::PLAIN,
        Role::Chosen | Role::Heading => Style::BOLD,
        Role::Remark | Role::DimEdge | Role::OutsideKey => Style::DIM,
        Role::ChordKey => Style::CHORD_KEY,
        Role::Playing => Style::PLAYING,
        Role::Sounding => Style::SOUNDING,
        Role::Stock => Style::DETAILS_STOCK,
        Role::GridFrame => Style::GRID_FRAME,
        Role::GridLine => Style::DETAILS_DIVIDER,
        Role::ScaleKey => Style::SCALE_KEY,
        Role::Key => Style::REVERSE,
        Role::ChosenEdge => Style::SELECTED_EDGE,
        Role::Refusal => Style::REFUSAL,
        Role::Cursor => Style::CURSOR,
    }
}
