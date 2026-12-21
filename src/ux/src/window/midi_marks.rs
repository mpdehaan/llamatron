// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's marks of the global MIDI Input where the person is: whether the pattern shown takes a MIDI
//! keyboard's keys, which only a pattern that is not a kit's does, and the marks' buttons as the global settings stand.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::global::midi_input::{MidiRecording, MIDI_RECORDING};
use llamatron_model::objects::global::midi_marks::PATTERN_MARKS;
use llamatron_session::pattern_page::PatternShown;

use crate::description::button_bar::{action_button, UiBarButton, UiButtonFace};
use crate::looks::details::cells;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether the page shown is a pattern's whose pattern is not a kit's, where a MIDI keyboard's keys write and its
    /// marks show.
    pub(crate) fn is_on_note_pattern(&self) -> bool {
        let document = &self.session.document;
        let shown = self.shown_pattern();
        shown.is_some_and(|shown| shown.page(document).shown() != PatternShown::KitGrid)
    }

    /// Whether the global Recording writes a MIDI keyboard's keys into the pattern editor.
    pub(crate) fn records_keys(&self) -> bool {
        self.session.document.global().get(&MIDI_RECORDING) != MidiRecording::Off
    }

    /// The marks at the pattern editor's upper right, each showing its setting as the global settings stand in the room
    /// of the widest text it can show; none where they are hidden.
    pub(crate) fn mark_buttons(&self) -> Vec<UiBarButton> {
        let (dispatcher, global) = (self.dispatcher(), self.session.document.global());
        let marks = PATTERN_MARKS.iter().filter_map(|mark| {
            let button = action_button(&dispatcher, mark.command)?;
            let widest = (mark.texts)().into_iter().map(cells).max().unwrap_or_default();
            let face = UiButtonFace::from_face((mark.face)(global)).with_room_of(widest);
            Some(UiBarButton { face: Some(face), ..button })
        });
        marks.collect()
    }
}
