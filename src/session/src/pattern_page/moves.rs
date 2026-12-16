// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's cursor moved in the view it shows, for every front end: the arrows along the steps and up and down
//! its rows, pitches or a kit's voices and lanes, to the first or last step, and to the steps' section before or after.

use llamatron_model::objects::pattern::kit_lanes::LANES;
use llamatron_model::objects::pattern::kit_rows::voice_line;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::pattern_rows::RowName;

use crate::pattern_page::kit::KitFocus;
use crate::pattern_page::{PatternPage, PatternShown, PatternView};

/// A move of a pattern page's cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternMove {
    Up,
    Down,
    Left,
    Right,
    FirstStep,
    LastStep,
    SectionBefore,
    SectionAfter,
}

impl PatternMove {
    /// How far the move goes along its line: back one, or on one.
    fn by(self) -> isize {
        match self {
            PatternMove::Up | PatternMove::Left | PatternMove::SectionBefore => -1,
            _ => 1,
        }
    }
}

/// A place a number of places on from another among a count, stopping at either end.
fn stepped(place: usize, count: usize, by: isize) -> usize {
    place.saturating_add_signed(by).min(count.saturating_sub(1))
}

impl PatternPage<'_> {
    /// The view with its cursor moved, as the page shows it; the same view where the cursor is at that end.
    pub fn moved(&self, way: PatternMove) -> PatternView {
        let mut view = self.view.clone();
        let last = self.step_count().saturating_sub(1);
        match way {
            PatternMove::Left | PatternMove::Right => {
                view.step = stepped(self.cursor_step(), self.step_count(), way.by());
            }
            PatternMove::FirstStep => view.step = 0,
            PatternMove::LastStep => view.step = last,
            PatternMove::Up | PatternMove::Down => self.move_up_or_down(&mut view, way.by()),
            PatternMove::SectionBefore | PatternMove::SectionAfter => {
                self.move_to_section(&mut view, way.by());
            }
        }
        view
    }

    fn move_up_or_down(&self, view: &mut PatternView, by: isize) {
        match self.shown() {
            PatternShown::Steps => {
                let count = self.rows().reachable_rows().len();
                view.row = stepped(self.view.row.min(count - 1), count, by);
            }
            PatternShown::PianoRoll => {
                let roll = Roll::of(self.document.scope(), self.name);
                let rows = roll.rows();
                let pitch = roll.cursor_pitch(self.view.pitch, &rows);
                let place = rows.iter().position(|row| *row == pitch).unwrap_or(0);
                view.pitch = rows.get(stepped(place, rows.len(), by)).copied();
            }
            PatternShown::KitGrid => self.move_in_kit(view, by),
        }
    }

    /// Up or Down a kit's grid, its voices and the lanes under them one column (1492 A): Down from the bottom voice goes
    /// on to the first lane, and Up from the first lane back to the bottom voice.
    fn move_in_kit(&self, view: &mut PatternView, by: isize) {
        let count = self.voice_count();
        match self.view.kit.part() {
            KitFocus::Voices => {
                let line = voice_line(self.view.kit.voice().min(count - 1), count);
                if by > 0 && line + 1 == count {
                    view.kit.switch_part();
                    view.kit.go_to_lane(LANES[0]);
                    return;
                }
                view.kit.go_to_voice(voice_line(stepped(line, count, by), count));
            }
            KitFocus::Lanes => {
                let lane = self.view.kit.lane().index();
                if by < 0 && lane == 0 {
                    view.kit.switch_part();
                    view.kit.go_to_voice(voice_line(count - 1, count));
                    return;
                }
                view.kit.go_to_lane(LANES[stepped(lane, LANES.len(), by)]);
            }
        }
    }

    /// The steps' cursor on the heading of the section before or after its row; nowhere else, and not past the first or
    /// last.
    fn move_to_section(&self, view: &mut PatternView, by: isize) {
        if self.shown() != PatternShown::Steps {
            return;
        }
        let row = self.view.row;
        let rows = self.rows().reachable_rows();
        let is_heading = |place: &usize| matches!(rows[*place], RowName::Section(_));
        let found = if by < 0 {
            (0..row.min(rows.len())).rev().find(is_heading)
        } else {
            (row + 1..rows.len()).find(is_heading)
        };
        if let Some(place) = found {
            view.row = place;
        }
    }
}
