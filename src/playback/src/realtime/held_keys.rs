// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a MIDI keyboard sounding an instrument from each key's press to its release, as hard as it was struck
//! (MIDI-1.10, 1.16), on a sender of their own beside the song's and the preview's, so that playing the keys never stops
//! or restarts what plays.

use std::time::{Duration, Instant};

use llamatron_backend::constants::wire;
use llamatron_backend::engine::metering::OutputReading;
use llamatron_backend::protocol::live::OpenedPort;
#[cfg(feature = "testing")]
use llamatron_backend::protocol::offline::RenderRequest;
#[cfg(feature = "testing")]
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_midi::PAN_CONTROL;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_synthesis::dsp::FIRST_TEMPO;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine, SpeechCue};

use crate::engine_setup::{start_controls, EngineSetup, RoutedInstrument};
use crate::error::PlaybackError;
use crate::offline::fluidsynth_installed;
use crate::realtime::backend::BackendSender;
use crate::realtime::play_seeds::PlaySeeds;
use crate::realtime::player::Sender as _;
use crate::realtime::preview::outside_route;
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::{
    tempo_controls, ClipTag, ControlValue, TimelineEvent, TrackOutput, CONTROL_CHANGE, NOTE_OFF,
    NOTE_ON, PLAY_STOPPED, PROGRAM_CHANGE,
};
use crate::realtime::transport::{built_in_route, instrument, opened_port, PlaybackEnd};

/// The scene the keys' events are tagged with, which no clip's play has.
const KEYS_SCENE: usize = usize::MAX - 1;
/// The built-in synth the keys play, the first of their sender's one port.
const KEYS_SYNTH: usize = 0;
/// The velocity a key's end and a program change are sent with.
const NO_VELOCITY: i64 = wire::NO_VELOCITY as i64;

/// Longer than any key's sound takes to reach the output and be measured there.
const LONGEST_TO_SOUND: Duration = Duration::from_secs(1);

/// A key sounding: its note number and how hard it was struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundingKey {
    pub note: u8,
    pub velocity: u8,
}

/// A key held down: the key struck, the note it sounds the instrument with, and the piece of Words that note says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldKey {
    key: u8,
    sent: SoundingKey,
    words_line: Option<SaidLine>,
}

impl HeldKey {
    /// The start or the end of its note, at a velocity.
    fn note(self, kind: i64, velocity: i64) -> KeyEvent {
        KeyEvent {
            kind,
            number: i64::from(self.sent.note),
            value: velocity,
            words_line: self.words_line,
        }
    }
}

/// One event the keys send: its kind, its number and value, and the piece of Words a note says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KeyEvent {
    kind: i64,
    number: i64,
    value: i64,
    words_line: Option<SaidLine>,
}

impl KeyEvent {
    /// A controller sent its value.
    fn from_control(ControlValue { number, value }: ControlValue) -> KeyEvent {
        KeyEvent { kind: CONTROL_CHANGE, number, value, words_line: None }
    }
}

/// What a key is sounded through: the route, the instrument with the kind of track it plays on, which say the note each
/// key plays on it, and the Words the keys say, where it says any.
struct KeyRoute {
    route: TrackOutput,
    instrument: Instrument,
    kind: TrackType,
    words: Option<KeyWords>,
}

impl KeyRoute {
    /// What the sound engine is told before a key sounds, from a play's seed; refused where the instrument's sound cannot
    /// be compiled.
    fn engine_setup(&self, document: &Document, seed: i64) -> Result<EngineSetup, ValueError> {
        let routed = RoutedInstrument { route: self.route.clone(), instrument: &self.instrument };
        EngineSetup::new(document, &[routed], seed)
    }
}

/// The Words the keys on an instrument say: what cues their pieces, the pieces, and the place of the first among every
/// piece the instrument's sound holds.
#[derive(Clone, Debug, PartialEq)]
struct KeyWords {
    cue: SpeechCue,
    pieces: Vec<String>,
    first: usize,
}

impl KeyWords {
    /// The Words an instrument's preview pattern says; none where it holds none, or the instrument says none.
    fn of(setlist: &Setlist, instrument: &Instrument) -> Option<KeyWords> {
        let cue = Sound::of(instrument).speech_cue();
        let places = setlist.preview_words_lines(instrument);
        let lines = instrument.preview().map(|preview| preview.get(&WORDS)).unwrap_or_default();
        let pieces: Vec<String> = cue.pieces(&lines).into_iter().map(str::to_string).collect();
        (!places.is_empty()).then_some(KeyWords { cue, pieces, first: places.start })
    }

    /// The piece a key says, so many said before it, at its own speed however long the key is held: the next word,
    /// the first again after the last, where each note cues one; else always the first line.
    fn said(&self, before: usize) -> Option<SaidLine> {
        let place = match self.cue {
            SpeechCue::EachPass => 0,
            SpeechCue::EachNote => before % self.pieces.len(),
        };
        let line = u16::try_from(self.first + place).ok()?;
        Some(SaidLine { line, length: Rational::ZERO, fit: LineFit::Natural })
    }
}

/// The Words the keys last said: what they sounded, the Words, and how many pieces of them the keys have said.
struct SaidWords {
    listened: ListenInstrument,
    words: KeyWords,
    count: usize,
}

/// The keys sounding, the sender they sound on while it is open, the port it is open on, the route they last sounded
/// through, the instrument they last sounded, the Words they last said, and the revision of the set whose sound it was
/// last given; and the song's tempo, in quarter notes a minute, and the seed the instrument plays from, drawn afresh
/// each time the keys take one up.
#[derive(Default)]
pub struct HeldKeys {
    sender: Option<BackendSender>,
    port: Option<OpenedPort>,
    route: Option<TrackOutput>,
    sounding: Vec<HeldKey>,
    listened: Option<ListenInstrument>,
    said: Option<SaidWords>,
    heard: Option<u64>,
    tempo: Option<f64>,
    seed: i64,
    seeds: PlaySeeds,
    /// When a key was last pressed or let go.
    played_at: Option<Instant>,
    /// The clock a test runs every sender the keys start on, in place of the real one.
    #[cfg(feature = "testing")]
    test_clock: Option<TestClock>,
}

impl HeldKeys {
    /// Sound a key on an instrument until it is let go, with the note the key plays on it (`Instrument::key_note`), the
    /// instrument's sound as the set now holds it; a key that sounds already is struck again, and a key that plays no
    /// note on it sounds nothing. Every key sounding on another instrument is let go first, and a sender that has
    /// stopped is started again. Refused where the sender does not start or the instrument's sound cannot be compiled.
    pub fn press(
        &mut self,
        document: &Document,
        listened: &ListenInstrument,
        key: SoundingKey,
    ) -> Result<(), PlaybackError> {
        let found = key_route(document, listened)?;
        let note = found.instrument.key_note(i64::from(key.note), found.kind, document.setlist());
        let Some(note) = note.and_then(|note| u8::try_from(note).ok()) else { return Ok(()) };
        if self.is_open_through(&found.route) {
            self.set_up_sender(&found.engine_setup(document, self.seed)?);
        } else {
            self.take_up(document, &found)?;
        }
        self.listened = Some(listened.clone());
        self.heard = Some(document.revision());
        self.release(key.note);
        let sent = SoundingKey { note, velocity: key.velocity };
        let words_line = self.next_words_line(listened, found.words);
        let held = HeldKey { key: key.note, sent, words_line };
        self.send(held.note(NOTE_ON, i64::from(key.velocity)));
        self.sounding.push(held);
        self.played_at = Some(Instant::now());
        Ok(())
    }

    /// Whether a key is down, or was so lately that its sound may not have reached the output yet.
    pub(crate) fn is_playing(&self) -> bool {
        let is_late = |played: Instant| played.elapsed() < LONGEST_TO_SOUND;
        !self.sounding.is_empty() || self.played_at.is_some_and(is_late)
    }

    /// Whether the keys' sender runs and they last sounded through a route.
    fn is_open_through(&self, route: &TrackOutput) -> bool {
        let is_running = self.sender.as_ref().is_some_and(BackendSender::is_running);
        is_running && self.route.as_ref() == Some(route)
    }

    /// Take up an instrument the keys did not sound last: every key let go, the instrument before told that playing it
    /// stopped, and this one given all an engine is told before its first note, from a seed of its own.
    fn take_up(&mut self, document: &Document, found: &KeyRoute) -> Result<(), PlaybackError> {
        let seed = self.seeds.draw();
        let setup = found.engine_setup(document, seed)?;
        self.open_on(&found.route)?;
        self.release_all();
        self.tell_built_in(&[ControlValue::new(PLAY_STOPPED)]);
        self.seed = seed;
        self.set_up_sender(&setup);
        self.route = Some(found.route.clone());
        let tempo = self.tempo.unwrap_or(FIRST_TEMPO);
        self.tell_built_in(&start_controls(tempo));
        self.choose_program_and_pan(&found.route);
        Ok(())
    }

    /// Give the keys' sender what an engine is told before its first note, sending only what changed.
    fn set_up_sender(&mut self, setup: &EngineSetup) {
        if let Some(sender) = self.sender.as_mut() {
            sender.set_up(setup);
        }
    }

    /// Follow the song's tempo, in quarter notes a minute: the built-in instrument the keys sound is told it wherever it
    /// changed.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        if self.tempo.replace(tempo) != Some(tempo) {
            self.tell_built_in(&tempo_controls(tempo));
        }
    }

    /// Tell the built-in instrument the keys sound some controllers of the timeline's now; nothing where the keys sound
    /// none.
    fn tell_built_in(&mut self, controls: &[ControlValue]) {
        if self.route.as_ref().is_some_and(|route| route.sound.is_some()) {
            for control in controls {
                self.send(KeyEvent::from_control(*control));
            }
        }
    }

    /// The piece of an instrument's Words the next key says, counted as said; the first where the keys last said other
    /// Words or sounded another instrument. None where it has no Words.
    fn next_words_line(
        &mut self,
        listened: &ListenInstrument,
        words: Option<KeyWords>,
    ) -> Option<SaidLine> {
        let said_before = self.said.take();
        let words = words?;
        let goes_on = |said: &SaidWords| said.listened == *listened && said.words == words;
        let count = said_before.filter(goes_on).map_or(0, |said| said.count);
        let line = words.said(count);
        self.said = Some(SaidWords { listened: listened.clone(), words, count: count + 1 });
        line
    }

    /// Have the next key say the first of the instrument's Words.
    pub(crate) fn restart_words(&mut self) {
        self.said = None;
    }

    /// Give the keys' sender the sound of the instrument they last sounded as the set now holds it, once the set has
    /// changed, so that a key held, and the release of a key let go, hear an edit at once. Nothing while no sender
    /// runs, nor where the instrument now sounds through another route, which the next key takes.
    pub fn follow(&mut self, document: &Document) {
        let revision = document.revision();
        let is_running = self.sender.as_ref().is_some_and(BackendSender::is_running);
        if !is_running || self.heard == Some(revision) {
            return;
        }
        self.heard = Some(revision);
        let Some(found) = self.listened.as_ref().and_then(|held| key_route(document, held).ok())
        else {
            return;
        };
        if self.route.as_ref() != Some(&found.route) {
            return;
        }
        // A sound that cannot be compiled now plays on as it was, as a key that cannot sound says nothing.
        if let Ok(setup) = found.engine_setup(document, self.seed) {
            self.set_up_sender(&setup);
        }
    }

    /// Let go of a sender whose sound output has gone, so that the next key starts another; that it has, once, where a
    /// key sounded.
    pub(crate) fn take_ended(&mut self) -> Option<PlaybackEnd> {
        self.sender.take_if(|sender| sender.has_lost_output())?;
        let was_sounding = !self.sounding.is_empty();
        self.sounding.clear();
        was_sounding.then_some(PlaybackEnd::OutputLost)
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub(crate) fn lose_output(&self) {
        if let Some(sender) = &self.sender {
            sender.lose_output();
        }
    }

    /// Let every key sounding go and silence the keys' built-in sound; an output the safety guard has muted sounds again.
    pub(crate) fn silence(&mut self) {
        self.release_all();
        if let Some(sender) = self.sender.as_mut() {
            sender.silence(&[]);
        }
    }

    /// Whether the safety guard has muted the keys' output since last asked.
    pub(crate) fn take_newly_muted(&self) -> bool {
        self.sender.as_ref().is_some_and(BackendSender::take_newly_muted)
    }

    /// Meter an instrument, by its key, where the keys last sounded it; else nothing.
    pub(crate) fn meter(&mut self, instrument: Option<&str>) {
        let is_metered = |listened: &ListenInstrument| {
            instrument.is_some_and(|instrument| listened.key() == Some(instrument))
        };
        let route = self.route.as_ref().filter(|_| self.listened.as_ref().is_some_and(is_metered));
        let place = route.map(|route| (route.port.as_str(), route.channel));
        if let Some(sender) = self.sender.as_mut() {
            sender.meter(place);
        }
    }

    /// The spectrum and the newest note of the instrument metered; none where none is, or before the first is told.
    pub(crate) fn output(&self) -> Option<OutputReading> {
        self.sender.as_ref()?.output()
    }

    /// Let a key go, where it sounds, ending the note it sounds.
    pub fn release(&mut self, key: u8) {
        let Some(held) = self.held(key) else { return };
        self.sounding.retain(|each| each.key != key);
        self.played_at = Some(Instant::now());
        self.send(held.note(NOTE_OFF, NO_VELOCITY));
    }

    /// A key held down, where it sounds.
    fn held(&self, key: u8) -> Option<HeldKey> {
        self.sounding.iter().find(|held| held.key == key).copied()
    }

    /// Let every key sounding go.
    pub fn release_all(&mut self) {
        let keys: Vec<u8> = self.sounding.iter().map(|held| held.key).collect();
        for key in keys {
            self.release(key);
        }
    }

    /// The notes the keys sounding play, each as hard as its key was struck, in the order they were pressed, for a test
    /// of what they sound.
    #[cfg(feature = "testing")]
    pub fn sounding(&self) -> Vec<SoundingKey> {
        self.sounding.iter().map(|held| held.sent).collect()
    }

    /// The pieces of Words the keys sounding say, in the order they were pressed, for a test of what they say.
    #[cfg(feature = "testing")]
    pub fn said_lines(&self) -> Vec<SaidLine> {
        self.sounding.iter().filter_map(|held| held.words_line).collect()
    }

    /// The built-in sound a key on an instrument sends, as the backend compiles it, for a test of how it sounds; none
    /// for an instrument outside llamatron or one that cannot sound.
    #[cfg(feature = "testing")]
    pub fn sound(document: &Document, listened: &ListenInstrument) -> Option<Data> {
        let setup = key_route(document, listened).ok()?.engine_setup(document, 0).ok()?;
        setup.sounds.into_iter().next().map(|(_, sound)| sound)
    }

    /// Draw each new play's seed from one seeded from this, so that a test of a random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub(crate) fn seed_plays(&mut self, seed: i64) {
        self.seeds.draw_from(seed);
    }

    /// Run every sender the keys start from now on on a test's clock.
    #[cfg(feature = "testing")]
    pub(crate) fn use_test_clock(&mut self, clock: &TestClock) {
        self.test_clock = Some(clock.clone());
    }

    /// What the keys' sender was given, as the offline renderer plays it, for a test of what the keys sound: what the
    /// engine is told before the first key, and every event sent since.
    #[cfg(feature = "testing")]
    pub fn sent_requests(&self) -> Vec<RenderRequest> {
        self.sender.as_ref().map(BackendSender::sent_requests).unwrap_or_default()
    }

    /// Every event the keys' sender was given, for a test of what the keys send.
    #[cfg(feature = "testing")]
    pub fn sent_events(&self) -> &[TimelineEvent] {
        self.sender.as_ref().map_or(&[], BackendSender::sent_events)
    }

    /// The sender open on a route's port, started afresh where it is open on another or has stopped; a sender started
    /// afresh sounds no key and has been sent no route's program.
    fn open_on(&mut self, route: &TrackOutput) -> Result<(), PlaybackError> {
        let port = opened_port(&route.port);
        let is_open = self.sender.as_ref().is_some_and(BackendSender::is_running);
        if !is_open || self.port.as_ref() != Some(&port) {
            if let Some(mut sender) = self.sender.take() {
                sender.close();
            }
            self.sounding.clear();
            self.route = None;
            self.sender = Some(BackendSender::start(std::slice::from_ref(&port))?);
            #[cfg(feature = "testing")]
            self.give_sender_test_clock();
            self.port = Some(port);
        }
        Ok(())
    }

    /// The sender just started given the test's clock, where a test gave one.
    #[cfg(feature = "testing")]
    fn give_sender_test_clock(&mut self) {
        if let (Some(sender), Some(clock)) = (self.sender.as_mut(), &self.test_clock) {
            sender.use_test_clock(clock.clone());
        }
    }

    /// Stop the keys' sender as the backend's thread stops when it fails, for a test that the next key starts it again.
    #[cfg(feature = "testing")]
    pub fn stop_sender(&mut self) {
        if let Some(sender) = self.sender.as_mut() {
            sender.close();
        }
    }

    /// The built-in sound the keys' sender was last given for the route the keys sound through, for a test of what a
    /// key held hears; none before a key on a built-in instrument.
    #[cfg(feature = "testing")]
    pub fn sent_sound(&self) -> Option<&Data> {
        let route = self.route.as_ref()?;
        self.sender.as_ref()?.sent_sound(&route.port, route.channel)
    }

    /// Whether the keys' sender is open and running, for a test of what the keys sound through.
    #[cfg(feature = "testing")]
    pub fn is_sending(&self) -> bool {
        self.sender.as_ref().is_some_and(BackendSender::is_running)
    }

    /// The program and the pan a route chooses, sent before its first key.
    fn choose_program_and_pan(&mut self, route: &TrackOutput) {
        if let Some(program) = route.program {
            let (kind, value) = (PROGRAM_CHANGE, NO_VELOCITY);
            self.send(KeyEvent { kind, number: program, value, words_line: None });
        }
        if let Some(pan) = route.pan {
            let pan = ControlValue { number: i64::from(PAN_CONTROL), value: pan };
            self.send(KeyEvent::from_control(pan));
        }
    }

    /// Send one event of the keys at once, on the route they sound through.
    fn send(&mut self, event: KeyEvent) {
        let (Some(sender), Some(route)) = (self.sender.as_mut(), self.route.as_ref()) else {
            return;
        };
        let event = TimelineEvent {
            whole: Rational::ZERO,
            seconds: sender.now(),
            port: route.port.clone(),
            channel: route.channel,
            kind: event.kind,
            number: event.number,
            value: event.value,
            tag: ClipTag { scene: KEYS_SCENE, track: keys_track(), play: 0 },
            switch: false,
            details: NoteDetails { words_line: event.words_line, ..NoteDetails::default() },
        };
        sender.add(vec![event]);
    }
}

/// The instrument a MIDI input is tried on (3640 A): FluidSynth's piano where FluidSynth is installed, else a new
/// melodic track's, which starts on Basic.
pub(crate) fn trial_instrument() -> Instrument {
    match fluidsynth_installed() {
        true => Instrument::piano(),
        false => Instrument::starting(TrackType::Normal),
    }
}

/// The track the keys' events are tagged with.
fn keys_track() -> TrackId {
    TrackId::first_free(std::iter::empty())
}

/// What the keys sound an instrument through: a built-in synth of their own playing its sound, else the route Listen
/// takes outside llamatron; a new track's instrument, where the instrument is one, through its kind's starting sound;
/// the one a MIDI input is tried on through FluidSynth's piano where FluidSynth is installed, else Basic (3640 A).
/// What the keys sound is a copy of it, ready to be tried (`Instrument::prepare_to_try`). Refused, by the instrument's
/// key, where the set holds no such instrument.
fn key_route(document: &Document, listened: &ListenInstrument) -> Result<KeyRoute, PlaybackError> {
    let (mut held, name, kind) = match listened {
        ListenInstrument::Held(key) => {
            let track = InstrumentOwner::of_key(key).map(|owner| owner.track);
            let song = document.song();
            let kind = track
                .and_then(|track| song.track(track))
                .map_or(TrackType::Normal, |held| held.get(&TRACK_TYPE));
            let held =
                instrument(document, key).cloned().ok_or_else(|| PlaybackError::not_found(key))?;
            (held, key.clone(), kind)
        }
        ListenInstrument::New(kind) => (Instrument::starting(*kind), String::new(), *kind),
        ListenInstrument::Trial => (trial_instrument(), String::new(), TrackType::Normal),
    };
    held.prepare_to_try();
    if !held.is_built_in() {
        let route = outside_route(Some(&held), kind.is_drum());
        return Ok(KeyRoute { route, instrument: held, kind, words: None });
    }
    let route = built_in_route(&name, KEYS_SYNTH);
    let words = KeyWords::of(document.setlist(), &held);
    Ok(KeyRoute { route, instrument: held, kind, words })
}
