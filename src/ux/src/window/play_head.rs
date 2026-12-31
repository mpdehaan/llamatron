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
use llamatron_playback::OutputReading;
use llamatron_session::navigation::grid::GridMove;

use crate::description::page::UiPageDescription;
use crate::lights::{height_of, places_of, UiLightReport, UiOutputReading, UiSoundingParts};
use crate::looks::measures::GAUGE_SEGMENTS;
use crate::window::UiWindow;

/// The step the cursor goes to by Left once the Listen has stopped.
const FIRST_STEP: usize = 0;

/// The spectrum of an output as its drawing shows it.
fn shown_output(reading: &OutputReading) -> UiOutputReading {
    let spectrum = &reading.spectrum;
    UiOutputReading {
        levels: places_of(&spectrum.levels),
        peaks: places_of(&spectrum.peaks),
        is_sounding: spectrum.is_sounding,
    }
}

impl UiWindow {
    /// What moves at the screen's rate, once a frame, on the page on the glass: the drawing shown following the play
    /// head, then the lights, which say whether the drawing scrolled or a picture of the page's arrived, so that the
    /// page asks for its description again, and go on being asked for while a picture is still to arrive.
    pub fn frame(&mut self) -> UiLightReport {
        self.on_glass(UiWindow::move_page)
    }

    /// The drawing of the page shown follows the play head, and what then moves on the page.
    fn move_page(&mut self) -> UiLightReport {
        let is_scrolled = self.follow_play_head();
        let has_pictures = self.part_pictures.take_made();
        let reading = self.session.playback.output_reading();
        let output = reading.as_ref().map(shown_output);
        let input_levels = reading.as_ref().map(|reading| self.lit_input_levels(reading));
        let sounding = reading.as_ref().and_then(|reading| self.sounding_parts(reading));
        let lights = self.lights();
        let has_sound = reading.is_some_and(|reading| reading.is_sounding());
        let is_moving = lights.is_moving
            || self.is_waiting_for_pictures()
            || has_sound
            || self.session.playback.is_key_playing()
            || self.session.playback.is_following_inputs(&self.session.document)
            || self.session.playback.is_waiting_for_plugins(&self.session.document)
            || self.session.has_export();
        let is_page_changed = is_scrolled || has_pictures || self.is_changed_since_described();
        let input_levels = input_levels.unwrap_or_default();
        UiLightReport { is_page_changed, is_moving, output, input_levels, sounding, ..lights }
    }

    /// How many segments of the bar of each side of the audio input shown are lit, at the Gain of the instrument's
    /// device.
    fn lit_input_levels(&self, reading: &OutputReading) -> Vec<u32> {
        let shares = reading.input.shares(self.session.shown_input_gain() as f64);
        shares.map(|share| (share * f64::from(GAUGE_SEGMENTS)).round() as u32).to_vec()
    }

    /// Where the newest note of the output shown is on the pictures of its instrument's parts; none while no note
    /// sounds.
    fn sounding_parts(&self, reading: &OutputReading) -> Option<UiSoundingParts> {
        let note = reading.note?;
        Some(UiSoundingParts {
            parts: moments_by_part(self.part_pictures.shown_entries(), &note),
            routes: note.routes.iter().map(|share| height_of(*share)).collect(),
        })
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
        self.lay_out_drawing();
        self.steps_on_screen() != before
    }

    /// The step that Listen plays of the pattern whose notes are shown, in its own Listen or in its clip's.
    fn listened_step(&self) -> Option<usize> {
        let playback = &self.session.playback;
        let visit = self.session.navigation.trail().top();
        let name = visit.shown_pattern(self.session.document.scope())?;
        let place = playback.is_listening().then(|| playback.playing_place(&name)).flatten()?;
        Some(place.step)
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
