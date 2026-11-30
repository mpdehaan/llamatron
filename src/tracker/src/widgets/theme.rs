// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The theme table: what each piece a widget draws is, its role, and the one style each role is drawn in, so that a
//! look changes in one place for the whole program. The table gives today's looks.

use crate::drawing::Style;

/// What a piece a widget draws is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Text as it is, with no style of its own.
    Plain,
    /// A field's label where the cursor is not on it.
    Label,
    /// A field's label where the cursor is on it, and a chosen button's name.
    Chosen,
    /// A field's value.
    Value,
    /// A section's or a column's heading.
    Heading,
    /// A remark under a page's settings, a dim mark such as a picker's, and a hidden count in a box's edge.
    Remark,
    /// A key's name, drawn in reverse video as something that acts.
    Key,
    /// A box's edge or bar.
    Edge,
    /// A box's edge drawn dim, as a boxed column's is.
    DimEdge,
    /// A chosen thing's double edge.
    ChosenEdge,
    /// A refusal on the status line.
    Refusal,
    /// The cursor's mark, and a list's chosen value and its mark.
    Cursor,
    /// A keyboard's key of the chord drawn on it, a key of its scale, and a key outside the scale.
    ChordKey,
    ScaleKey,
    OutsideKey,
}

/// The style a role is drawn in.
pub fn style_of(role: Role) -> &'static str {
    match role {
        Role::Plain | Role::Label | Role::Value | Role::Edge => Style::PLAIN,
        Role::Chosen | Role::Heading => Style::BOLD,
        Role::Remark | Role::DimEdge | Role::OutsideKey => Style::DIM,
        Role::ChordKey => Style::CHORD_KEY,
        Role::ScaleKey => Style::SCALE_KEY,
        Role::Key => Style::REVERSE,
        Role::ChosenEdge => Style::SELECTED_EDGE,
        Role::Refusal => Style::REFUSAL,
        Role::Cursor => Style::CURSOR,
    }
}
