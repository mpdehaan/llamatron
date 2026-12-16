// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides the style for each kind of thing that widgets draw.

use crate::Styles;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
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
    ValueError,
    Cursor,
    ChordKey,
    ScaleKey,
    OutsideKey,
    Playing,
    Sounding,
    Stock,
    GridFrame,
    GridLine,
    /// A value shown where it comes from elsewhere, such as a step's velocity its track gives.
    Inherited,
}

pub fn style_of(role: TextRole) -> &'static str {
    match role {
        TextRole::Plain | TextRole::Label | TextRole::Value | TextRole::Edge => Styles::PLAIN,
        TextRole::Chosen | TextRole::Heading => Styles::BOLD,
        TextRole::Remark | TextRole::DimEdge | TextRole::OutsideKey => Styles::DIM,
        TextRole::ChordKey => Styles::CHORD_KEY,
        TextRole::Playing => Styles::PLAYING,
        TextRole::Sounding => Styles::SOUNDING,
        TextRole::Stock => Styles::DETAILS_STOCK,
        TextRole::GridFrame => Styles::GRID_FRAME,
        TextRole::GridLine => Styles::DETAILS_DIVIDER,
        TextRole::ScaleKey => Styles::SCALE_KEY,
        TextRole::Key => Styles::REVERSE,
        TextRole::ChosenEdge => Styles::SELECTED_EDGE,
        TextRole::ValueError => Styles::REFUSAL,
        TextRole::Cursor => Styles::CURSOR,
        TextRole::Inherited => Styles::INHERITED,
    }
}
