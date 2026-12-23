// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a MIDI keyboard's keys do in the pattern editor while the global Recording is on: the keys played together
//! written where the cursor stands, in the rows view on the cursor's step, on the piano roll as a note of the Entry
//! size, as the model's operation, one step of the set's history; Step-Recording then moves the cursor past what was
//! written, continuous step recording growing the pattern to do so, and Cursor leaves it. On a kit pattern the keys
//! write nothing. Whatever Recording is, the piano roll scrolls until the row of a key played is on screen.

use std::sync::mpsc::Sender;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::operation::Target;
use llamatron_model::constants::tabs;
use llamatron_model::objects::global::midi_input::{MidiRecording, MIDI_RECORDING};
use llamatron_model::objects::pattern::notes::played_scale;
use llamatron_model::objects::pattern::played_keys::{PlayedKeys, PlayedSpan, WRITE_PLAYED_KEYS};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::is_pattern_drawing;
pub use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::keyboard::KeyMotion;
use llamatron_session::pattern_page::PatternShown;

use crate::looks::bespoke::pattern::drawing_room;
use crate::window::UiWindow;

impl UiWindow {
    /// Send the MIDI keyboard's keys to `keys` from now on, as the window program's start asks; each is then given
    /// back to `take_key`.
    pub fn send_keyboard_keys_to(&mut self, keys: Sender<KeyMessage>) {
        self.session.send_keyboard_keys_to(keys);
    }

    /// A key of the MIDI keyboard pressed or let go: its row shown on the piano roll as it is pressed; once the keys
    /// played together are let go, written where the pattern editor's cursor is, as the global Recording says, their
    /// rows still shown.
    pub fn take_key(&mut self, key: KeyMessage) {
        let is_heard = self.session.document.global().hears_midi_channel(key.channel);
        if is_heard && key.motion == KeyMotion::Pressed {
            self.show_played_key(i64::from(key.note));
        }
        let Some(played) = self.session.take_key(key) else { return };
        let recording = self.session.document.global().get(&MIDI_RECORDING);
        if recording != MidiRecording::Off {
            self.write_played_keys(&played, recording);
            played.iter().rev().for_each(|key| self.show_played_key(*key));
        }
    }

    /// The piano roll scrolled only as far as shows the row a key plays, the cursor staying; nothing on another drawing.
    fn show_played_key(&mut self, key: i64) {
        let Some(shown) = self.shown_pattern().filter(|shown| shown.tab == tabs::ROLL) else {
            return;
        };
        let document = &self.session.document;
        let Some(pitch) = Roll::of(document.scope(), &shown.name).key_pitch(key) else { return };
        let drawing = shown.drawing(document, self.pattern_scroll());
        let top = drawing.top_pitch_showing(pitch, drawing_room(self.room));
        self.session.navigation.trail_mut().top_mut().pattern.show_from_pitch(top);
    }

    /// Keys played together written where the pattern editor's cursor stands, the cursor then moved as a recording
    /// mode says; nothing on another page, on a tab of no drawing or on a kit pattern.
    fn write_played_keys(&mut self, played: &[i64], recording: MidiRecording) {
        let Some(shown) = self.shown_pattern().filter(|shown| is_pattern_drawing(shown.tab)) else {
            return;
        };
        let document = &self.session.document;
        let page = shown.page(document);
        let span = match page.shown() {
            PatternShown::Steps => PlayedSpan::Step,
            PatternShown::PianoRoll => PlayedSpan::Entry,
            PatternShown::KitGrid => return,
        };
        let step = page.cursor_step();
        let setlist = document.setlist();
        let played = PlayedKeys {
            name: shown.name.clone(),
            step,
            keys: document.global().written_keys(played),
            scale: played_scale(setlist, document.song(), &shown.name, shown.opened_clip),
            span,
            grows: recording == MidiRecording::ContinuousStepRecording,
        };
        let is_written = self.run_on_cell(&WRITE_PLAYED_KEYS, Target::Played(played));
        let moves = matches!(
            recording,
            MidiRecording::StepRecording | MidiRecording::ContinuousStepRecording
        );
        if is_written && moves {
            self.move_past_written(&shown.name, step, span);
        }
    }

    /// The cursor moved past a note just written on a step: one step in the rows view, past the note on the piano roll;
    /// held to the pattern's last step.
    fn move_past_written(&mut self, name: &str, step: usize, span: PlayedSpan) {
        let roll = Roll::of(self.session.document.scope(), name);
        let step_count = roll.pattern.step_count() as usize;
        let written = match span {
            PlayedSpan::Step => 1,
            PlayedSpan::Entry => {
                (step..step_count).take_while(|on| roll.covering.get(on) == Some(&step)).count()
            }
        };
        let next = (step + written.max(1)).min(step_count.saturating_sub(1));
        self.session.navigation.trail_mut().top_mut().pattern.go_to_step(next);
    }
}
