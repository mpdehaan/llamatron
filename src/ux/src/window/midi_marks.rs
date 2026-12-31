// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons of the global MIDI Input at the right of the tabs of a page that shows patterns' notes: which pages have
//! them, and the face each has while the global settings are as they are.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::midi_input::{MidiRecording, MIDI_RECORDING};
use llamatron_model::objects::global::midi_marks::PATTERN_MARKS;

use crate::description::button_bar::UiButtonFace;
use crate::looks::details::cells;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether a MIDI keyboard's keys write into the patterns of the page on the glass, as into no kit's.
    pub(crate) fn shows_note_patterns(&self) -> bool {
        let scope = self.session.document.scope();
        let object = self.session.navigation.trail().on_glass().address.page_object(scope);
        object.is_some_and(|object| object.shows_note_patterns(scope))
    }

    /// Whether the global Recording writes a MIDI keyboard's keys into the pattern editor.
    pub(crate) fn records_keys(&self) -> bool {
        self.session.document.global().get(&MIDI_RECORDING) != MidiRecording::Off
    }

    /// Each button's face, in the room of the widest text it can show, so that its width never changes.
    pub(crate) fn mark_faces(&self) -> Vec<(Command, UiButtonFace)> {
        let global = self.session.document.global();
        let faces = PATTERN_MARKS.iter().map(|mark| {
            let widest = (mark.texts)().into_iter().map(cells).max().unwrap_or_default();
            (mark.command, UiButtonFace::from_face((mark.face)(global), widest))
        });
        faces.collect()
    }
}
