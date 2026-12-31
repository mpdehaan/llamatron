// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person hears of the pattern whose page is shown: the notes its Listen sends, and whether anything sounds.

use core::time::Duration;

use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_session::commands::host::CommandHost as _;
use llamatron_session::navigation::KeyRegion;

use super::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiUserInput};

/// The clock's steps while a pattern is heard, enough for its first bar, and how far apart they are.
const CLOCK_STEPS: usize = 30;
const CLOCK_STEP: Duration = Duration::from_millis(100);

/// A note sent: its MIDI note, and where it starts and ends in steps from the pattern's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UiSentNote {
    pub(crate) number: i64,
    pub(crate) start: f64,
    pub(crate) end: f64,
}

impl UiDescriptionReader {
    /// The notes of the pattern shown as its Listen sends them the first time through, on a clock moved on by hand, with
    /// nothing played before it, whose notes would be read as this Listen's.
    #[track_caller]
    pub(crate) fn listened_notes(&mut self) -> Vec<UiSentNote> {
        let clock = TestClock::default();
        let playback = &mut self.window.session().playback;
        *playback = Playback::default();
        playback.use_test_clock(&clock);
        self.click_button(KeyRegion::PageButtons, Command::Listen);
        for _ in 0..CLOCK_STEPS {
            clock.advance(CLOCK_STEP);
            self.tick();
        }
        let sent = self.previewed_events();
        self.click_button(KeyRegion::TopBar, Command::Stop);
        let name = self.window.page_address().pattern_name().expect("a pattern's page").to_string();
        let step_size = Roll::of(self.window.session().document.scope(), &name).context.step_size;
        let first = sent.first().expect("the pattern is heard").tag.clone();
        let is_kind = |kind: i64, wanted: u8| kind == i64::from(wanted);
        let starts = sent.iter().filter(|event| event.tag == first && is_kind(event.kind, NOTE_ON));
        let notes = starts.map(|start| {
            let end = sent.iter().find(|event| {
                is_kind(event.kind, NOTE_OFF)
                    && event.number == start.number
                    && event.whole > start.whole
            });
            let end = end.expect("the note ends").whole / step_size;
            let start_step = (start.whole / step_size).to_float();
            UiSentNote { number: start.number, start: start_step, end: end.to_float() }
        });
        notes.collect()
    }

    /// The velocity of the last note heard by itself, such as a kit's drum by H.
    #[track_caller]
    pub(crate) fn heard_velocity(&mut self) -> i64 {
        let sent = self.previewed_events();
        let last = sent.iter().rfind(|event| event.kind == i64::from(NOTE_ON));
        last.expect("a note is heard").value
    }

    fn previewed_events(&mut self) -> Vec<TimelineEvent> {
        self.window.session().playback.preview().sent_events().to_vec()
    }

    /// Whether what a person just did is heard. Stop then ends it, as an action, which leaves the cursor where it is.
    pub(crate) fn is_heard(&mut self) -> bool {
        let is_heard = self.window.is_playing();
        self.send(UiUserInput::Action(UiChosenAction { action: Command::Stop }));
        is_heard
    }
}
