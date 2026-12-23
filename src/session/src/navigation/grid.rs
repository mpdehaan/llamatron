// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The cursor moved over a grid of cells, the same for every grid: along its steps and up and down its lines, stopping
//! at every edge; what a grid's lines are, the sections it jumps between and what a key does on its cells are each
//! grid's own.

use crate::input::key::Key;

/// A move of the cursor over a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridMove {
    Up,
    Down,
    Left,
    Right,
    FirstStep,
    LastStep,
    SectionBefore,
    SectionAfter,
}

impl GridMove {
    /// How far the move goes along its line: back one, or on one.
    fn by(self) -> isize {
        match self {
            GridMove::Up | GridMove::Left | GridMove::SectionBefore => -1,
            _ => 1,
        }
    }
}

/// A place on a grid: its line from the top and its step from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridPlace {
    pub line: usize,
    pub step: usize,
}

/// A press of the pointer on a cell: a click of the main button, its second click in quick succession, or a click of
/// the secondary button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerPress {
    Click,
    DoubleClick,
    SecondaryClick,
}

/// A click of the main button on a cell of a grid: the first, or the second in quick succession. What it does never
/// hangs on where the cursor stood before it (3374 A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellClick {
    Single,
    Double,
}

/// A grid of cells the cursor stands on one of, steps across and lines down.
pub trait Grid {
    /// What the grid's cursor is.
    type Cursor;

    fn step_count(&self) -> usize;

    fn line_count(&self) -> usize;

    /// The cursor's place, held to the grid.
    fn place(&self) -> GridPlace;

    /// The cursor put on a place of the grid.
    fn cursor_at(&self, place: GridPlace) -> Self::Cursor;

    /// What a key does on the cell under the cursor, the one thing each grid declares of its cells.
    type Act;

    /// The line PgUp or PgDn goes to from the cursor's line, the section before or after it, or the grid's edge past its
    /// first or last; none on a grid without sections.
    fn section_line(&self, _by: isize) -> Option<usize> {
        None
    }

    /// What a key does on the cell under the cursor, with the digits typed on it so far; none for a key the cell takes
    /// nothing from.
    fn act(&self, _key: Key, _typed: &str) -> Option<Self::Act> {
        None
    }

    /// What a click of the main button does on the cell under the cursor, the click having put the cursor there,
    /// wherever it stood before; none where it only moves the cursor.
    fn click(&self, _click: CellClick) -> Option<Self::Act> {
        None
    }

    /// What a press of the main button does at a level of a gauge drawn on the cell under the cursor, or a drag along
    /// it stands at, the press having put the cursor there; none on a grid with no gauge, or a cell with none.
    fn level_act(&self, _level: i64) -> Option<Self::Act> {
        None
    }

    /// What a press of the pointer does on the cell under the cursor, the press having put the cursor there, with the
    /// level of the gauge it stands at where it stands on one: the secondary button does what `Bksp` does, on every
    /// grid (2550 B, 2552 B); the main button on a gauge sets the level there (2571 A, 2572 A); any other click is
    /// each grid's own.
    fn press(&self, press: PointerPress, level: Option<i64>) -> Option<Self::Act> {
        let click = match press {
            PointerPress::SecondaryClick => return self.act(Key::Backspace, ""),
            PointerPress::Click => CellClick::Single,
            PointerPress::DoubleClick => CellClick::Double,
        };
        match level {
            Some(level) => self.level_act(level),
            None => self.click(click),
        }
    }

    /// The cursor on each line of the grid, from the top, at the step it is on.
    fn on_each_line(&self) -> Vec<Self::Cursor> {
        let step = self.place().step;
        (0..self.line_count()).map(|line| self.cursor_at(GridPlace { line, step })).collect()
    }

    /// The cursor moved; none where it stands at the grid's edge that way.
    fn moved(&self, way: GridMove) -> Option<Self::Cursor> {
        let place = self.place();
        let line = match way {
            GridMove::Up | GridMove::Down => stepped(place.line, self.line_count(), way.by())?,
            GridMove::SectionBefore | GridMove::SectionAfter => self.section_line(way.by())?,
            _ => place.line,
        };
        let step = match way {
            GridMove::Left | GridMove::Right => stepped(place.step, self.step_count(), way.by())?,
            GridMove::FirstStep => 0,
            GridMove::LastStep => self.step_count().saturating_sub(1),
            _ => place.step,
        };
        let moved = GridPlace { line, step };
        (moved != place).then(|| self.cursor_at(moved))
    }
}

/// A place a number of places on from another among a count; none past either end.
fn stepped(place: usize, count: usize, by: isize) -> Option<usize> {
    place.checked_add_signed(by).filter(|moved| *moved < count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of a size with its cursor on a place, its cursor its place.
    struct Cells {
        lines: usize,
        steps: usize,
        at: GridPlace,
    }

    impl Grid for Cells {
        type Cursor = GridPlace;
        type Act = ();

        fn step_count(&self) -> usize {
            self.steps
        }

        fn line_count(&self) -> usize {
            self.lines
        }

        fn place(&self) -> GridPlace {
            self.at
        }

        fn cursor_at(&self, place: GridPlace) -> GridPlace {
            place
        }
    }

    #[test]
    fn the_cursor_stops_at_every_edge_and_moves_within() {
        let (lines, steps) = (3, 4);
        let corner = Cells { lines, steps, at: GridPlace { line: 0, step: 0 } };
        assert_eq!(corner.moved(GridMove::Up), None);
        assert_eq!(corner.moved(GridMove::Left), None);
        assert_eq!(corner.moved(GridMove::FirstStep), None);
        assert_eq!(corner.moved(GridMove::Down), Some(GridPlace { line: 1, step: 0 }));
        assert_eq!(corner.moved(GridMove::LastStep), Some(GridPlace { line: 0, step: steps - 1 }));
        let last = GridPlace { line: lines - 1, step: steps - 1 };
        let far = Cells { lines, steps, at: last };
        assert_eq!(far.moved(GridMove::Down), None);
        assert_eq!(far.moved(GridMove::Right), None);
        let one_back = GridPlace { step: last.step - 1, ..last };
        assert_eq!(far.moved(GridMove::Left), Some(one_back));
    }

    #[test]
    fn a_grid_without_sections_does_not_jump_between_them() {
        let (lines, steps) = (3, 4);
        let middle = GridPlace { line: 1, step: 1 };
        let grid = Cells { lines, steps, at: middle };
        assert_eq!(grid.moved(GridMove::SectionBefore), None);
        assert_eq!(grid.moved(GridMove::SectionAfter), None);
    }
}
