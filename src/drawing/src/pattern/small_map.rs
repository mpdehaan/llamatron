// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one look of the small maps beside a grid of notes: the whole darker than the glass, the part of it on screen
//! lighter and in a heavy box, with the lines and the notes on both.

use crate::drawn::{Dot, DotArea, Primitive, Role};

pub struct SmallMap {
    pub whole: DotArea,
    pub on_screen: DotArea,
    pub lines: Vec<(Dot, Dot)>,
    pub notes: Vec<Primitive>,
}

impl SmallMap {
    /// Its shapes, the lowest first.
    pub fn into_shapes(self) -> Vec<Primitive> {
        let on = |area, role| Primitive::Box { area, role };
        let line = |(from, to)| Primitive::Line { from, to, role: Role::MapLine };
        let grounds = [on(self.whole, Role::OffScreen), on(self.on_screen, Role::PartOnScreen)];
        let shapes = grounds.into_iter().chain(self.lines.into_iter().map(line)).chain(self.notes);
        shapes.chain([on(self.whole, Role::GridFrame)]).collect()
    }
}
