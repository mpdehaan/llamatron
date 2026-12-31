// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person hears of the pattern whose page is shown: the notes its Listen sends, and whether anything sounds.

use core::time::Duration;

use llamatron_core::data::Data;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_session::commands::host::CommandHost as _;
use llamatron_session::navigation::KeyRegion;

use super::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiUserInput};

/// The clock's steps while a pattern is heard, enough for its first bar, and how far apart they are.
const CLOCK_STEPS: usize = 30;
const CLOCK_STEP: Duration = Duration::from_millis(100);

/// A note sent: its MIDI note and its velocity, and where it starts and ends in steps from the pattern's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UiSentNote {
    pub(crate) number: i64,
    pub(crate) velocity: i64,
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
        let name = self.window.shown_pattern().expect("a page with a pattern").name;
        let step_size = Roll::of(self.window.session().document.scope(), &name).context.step_size;
        let is_kind = |kind: i64, wanted: u8| kind == i64::from(wanted);
        let first = sent.iter().find(|event| is_kind(event.kind, NOTE_ON));
        let first = first.expect("the pattern is heard").tag.clone();
        let starts = sent.iter().filter(|event| event.tag == first && is_kind(event.kind, NOTE_ON));
        let notes = starts.map(|start| {
            let end = sent.iter().find(|event| {
                is_kind(event.kind, NOTE_OFF)
                    && event.number == start.number
                    && event.whole > start.whole
            });
            let end = end.expect("the note ends").whole / step_size;
            UiSentNote {
                number: start.number,
                velocity: start.value,
                start: (start.whole / step_size).to_float(),
                end: end.to_float(),
            }
        });
        notes.collect()
    }

    /// The velocity of the last note heard by itself, such as a kit's drum by H.
    #[track_caller]
    pub(crate) fn heard_velocity(&mut self) -> i64 {
        self.last_heard().value
    }

    /// The MIDI note of the last note heard by itself, such as one made sharp.
    #[track_caller]
    pub(crate) fn heard_midi_note(&mut self) -> i64 {
        self.last_heard().number
    }

    #[track_caller]
    fn last_heard(&mut self) -> TimelineEvent {
        let sent = self.previewed_events();
        let last = sent.into_iter().rfind(|event| event.kind == i64::from(NOTE_ON));
        last.expect("a note is heard")
    }

    /// The step, counted from 1, of the pattern shown that a person hears now; none while it does not play.
    pub(crate) fn heard_step(&mut self) -> Option<usize> {
        let name = self.window.shown_pattern()?.name;
        let place = self.window.session().playback.playing_place(&name)?;
        Some(place.step + 1)
    }

    /// The keys of a MIDI keyboard that sound now, each by its note and how hard it sounds.
    pub(crate) fn sounding_keys(&mut self) -> Vec<SoundingKey> {
        self.window.session().playback.keys().sounding()
    }

    /// The instrument that a key of a MIDI keyboard sounds where the cursor is; none where a key sounds nothing.
    pub(crate) fn keys_instrument(&mut self) -> Option<ListenInstrument> {
        self.window.session().keys_instrument()
    }

    /// The engines that the keys sounding went into, all of them running.
    pub(crate) fn running_key_engines(&mut self) -> Vec<KeyEngine> {
        let playback = &self.window.session().playback;
        let mut engines = playback.keys().engines();
        engines.retain(|engine| playback.is_key_engine_running(*engine));
        engines
    }

    /// The song's engine stopped, as a failing backend stops it.
    pub(crate) fn stop_songs_engine(&mut self) {
        self.window.session().playback.stop_key_sender(KeyEngine::Song);
    }

    /// How many times the song's engine was sent the start of a note by a MIDI keyboard's key.
    pub(crate) fn keys_sent_to_song(&mut self, note: u8) -> usize {
        let engine = self.window.session().playback.key_transport(KeyEngine::Song);
        let is_keys_start = |event: &&TimelineEvent| {
            let is_start = event.kind == i64::from(NOTE_ON) && event.tag.is_keys();
            is_start && event.number == i64::from(note)
        };
        engine.sent_events().iter().filter(is_keys_start).count()
    }

    /// The sound of the keys' instrument as the song's engine was last sent it.
    pub(crate) fn sent_keys_sound(&mut self) -> Option<Data> {
        let instrument = self.keys_instrument()?;
        let track = InstrumentOwner::of_key(instrument.key()?)?.track;
        let engine = self.window.session().playback.key_transport(KeyEngine::Song);
        engine.sent_sound(track).cloned()
    }

    /// The pieces of Words that the keys sounding say, a line or a word each; none where their instrument says none.
    pub(crate) fn said_words(&mut self) -> Vec<String> {
        let Some(ListenInstrument::Held(key)) = self.keys_instrument() else {
            return Vec::new();
        };
        let session = self.window.session();
        let setlist = session.document.setlist();
        let Some(instrument) = setlist.instrument(&key) else {
            return Vec::new();
        };
        let lines = setlist.words_lines(instrument);
        let pieces = Sound::of(instrument).speech_cue().pieces(&lines);
        let said = session.playback.keys().said_lines();
        said.iter().map(|said| pieces[usize::from(said.line)].to_string()).collect()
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
