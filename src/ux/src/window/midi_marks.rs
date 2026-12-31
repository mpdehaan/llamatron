// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons of the global MIDI Input on the context bar, each with what it shows for the global settings.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::bars::MIDI_BUTTONS;
use llamatron_model::objects::global::midi_input::{MidiRecording, MIDI_RECORDING};
use llamatron_model::objects::global::midi_marks::{GlobalMark, MIDI_MARKS};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_session::commands::dispatcher::CommandDispatcher;

use crate::description::button_bar::{bar_buttons, UiBarButton, UiButtonFace};
use crate::looks::details::cells;
use crate::window::UiWindow;

impl UiWindow {
    /// Whether the global Recording writes a MIDI keyboard's keys into the pattern editor.
    pub(crate) fn records_keys(&self) -> bool {
        self.session.document.global().get(&MIDI_RECORDING) != MidiRecording::Off
    }

    pub(super) fn midi_buttons(&self, dispatcher: &CommandDispatcher) -> Vec<UiBarButton> {
        let global = self.session.document.global();
        let with_face = |button: UiBarButton| {
            let mark = MIDI_MARKS.iter().find(|mark| mark.command == button.action);
            UiBarButton { face: mark.map(|mark| Box::new(face_of(mark, global))), ..button }
        };
        bar_buttons(dispatcher, &[MIDI_BUTTONS]).into_iter().map(with_face).collect()
    }
}

fn face_of(mark: &GlobalMark, global: &GlobalSettings) -> UiButtonFace {
    let widest = (mark.texts)().into_iter().map(cells).max().unwrap_or_default();
    UiButtonFace::from_face((mark.face)(global), widest)
}
