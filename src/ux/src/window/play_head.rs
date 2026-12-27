// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's drawing following the play head while the pattern's Listen plays (3565 A): its steps on screen keep
//! the play head's step in sight as they keep the cursor's (7333), and where that leaves the cursor off screen, Left
//! puts the cursor on the play head's step, the first step once the Listen has stopped (3548 A), and Right brings the
//! view back to the cursor and does nothing more, the view following the play head again while the Listen plays
//! (3564, 7331 B).

use std::ops::Range;

use llamatron_drawing::part_picture_request::moments_by_part;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_session::navigation::grid::GridMove;

use crate::description::page::UiPageDescription;
use crate::lights::{height_of, places_of, UiLightReport, UiOutputReading, UiSoundingParts};
use crate::window::UiWindow;

/// The step the cursor goes to by Left once the Listen has stopped.
const FIRST_STEP: usize = 0;

impl UiWindow {
    /// What moves at the screen's rate, once a frame: the drawing shown following the play head, then the lights,
    /// which say whether the drawing scrolled or a picture of the page's arrived, so that the page asks for its
    /// description again, and go on being asked for while a picture is still to arrive.
    pub fn frame(&mut self) -> UiLightReport {
        let is_scrolled = self.follow_play_head();
        let has_pictures = self.part_pictures.take_made();
        let (output, sounding) = self.output_reading().unzip();
        let lights = self.lights();
        let has_sound = output.as_ref().is_some_and(|output| output.is_sounding);
        let is_moving = lights.is_moving
            || self.is_waiting_for_pictures()
            || has_sound
            || self.session.playback.is_key_playing()
            || self.session.playback.is_following_inputs(&self.session.document)
            || self.session.has_export();
        let is_page_changed = is_scrolled || has_pictures || self.is_changed_since_described();
        let sounding = sounding.flatten();
        UiLightReport { is_page_changed, is_moving, output, sounding, ..lights }
    }

    /// What the instrument whose output the page shows plays, or last played; none where it has played nothing or the
    /// page shows no output; with where its newest note is on the pictures of its parts, none while no note sounds.
    fn output_reading(&mut self) -> Option<(UiOutputReading, Option<UiSoundingParts>)> {
        let reading = self.session.playback.output_reading()?;
        let spectrum = reading.spectrum;
        let output = UiOutputReading {
            levels: places_of(&spectrum.levels),
            peaks: places_of(&spectrum.peaks),
            is_sounding: spectrum.is_sounding,
        };
        let sounding = reading.note.map(|note| UiSoundingParts {
            parts: moments_by_part(self.part_pictures.shown_entries(), &note),
            routes: note.routes.iter().map(|share| height_of(*share)).collect(),
        });
        Some((output, sounding))
    }

    /// The drawing's steps on screen follow the step the pattern's Listen plays; once it has stopped they follow it
    /// no further, the view staying where the play head left it while the cursor is off screen. Whether the steps on
    /// screen changed.
    fn follow_play_head(&mut self) -> bool {
        let scroll = self.pattern_scroll();
        let followed = match self.listened_step() {
            Some(step) => Some(step),
            None if self.is_cursor_off_screen() => scroll.play_head_step,
            None => None,
        };
        if followed == scroll.play_head_step {
            return false;
        }
        let before = self.steps_on_screen();
        self.store_pattern_scroll(PatternScroll { play_head_step: followed, ..scroll });
        self.lay_out_roll();
        self.steps_on_screen() != before
    }

    /// The step the pattern of the page shown plays in its Listen; none where its Listen does not play. Read from the
    /// page's address alone, once a frame, as the lights read it.
    fn listened_step(&self) -> Option<usize> {
        let name = self.page_address().pattern_name()?;
        Some(self.session.playback.preview().playing_place(name)?.step)
    }

    /// The steps the drawing shown has on screen, from the first to before the last; none on a page with no drawing of
    /// steps.
    fn steps_on_screen(&self) -> Option<Range<usize>> {
        let UiPageDescription::Details(details) = &*self.describe_page() else { return None };
        details.steps_on_screen()
    }

    /// Whether the drawing's following of the play head has left the cursor's step off screen; not where a person moved
    /// the steps on screen, which the next cursor key brings back.
    fn is_cursor_off_screen(&self) -> bool {
        let view = &self.session.navigation.trail().top().pattern;
        let is_moved = view.moved().first_step.is_some();
        if is_moved || self.pattern_scroll().play_head_step.is_none() {
            return false;
        }
        let step = view.cursor().step;
        self.steps_on_screen().is_some_and(|steps| !steps.contains(&step))
    }

    /// Left or Right on a drawing whose following of the play head has left the cursor off screen: Left puts the
    /// cursor on the play head's step, the first step once the Listen has stopped; Right brings the view to the cursor.
    /// False where the cursor is on screen, or for another move, which then moves the cursor as ever.
    pub(crate) fn press_off_screen(&mut self, way: GridMove) -> bool {
        if !self.is_cursor_off_screen() {
            return false;
        }
        match way {
            GridMove::Left => {
                let step = self.listened_step().unwrap_or(FIRST_STEP);
                self.session.navigation.trail_mut().top_mut().pattern.go_to_step(step);
            }
            GridMove::Right => {}
            _ => return false,
        }
        let scroll = self.pattern_scroll();
        self.store_pattern_scroll(PatternScroll { play_head_step: None, ..scroll });
        true
    }
}
