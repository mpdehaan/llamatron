// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a MIDI keyboard sounding an instrument from each key's press to its release, as hard as it was struck
//! (MIDI-1.10, 1.16), on a sender of their own beside the song's and the preview's, so that playing the keys never stops
//! or restarts what plays.

use llamatron_backend::constants::wire;
use llamatron_backend::protocol::live::OpenedPort;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_midi::PAN_CONTROL;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};

use crate::error::PlaybackError;
use crate::offline::fluidsynth_installed;
use crate::realtime::backend::BackendSender;
use crate::realtime::player::Sender as _;
use crate::realtime::preview::outside_route;
use crate::realtime::timeline::{
    ClipTag, TimelineEvent, TrackOutput, CONTROL_CHANGE, NOTE_OFF, NOTE_ON, PROGRAM_CHANGE,
};
use crate::realtime::transport::{built_in_route, fluid_channels, instrument, opened_port};
use crate::sound_spec::{mixers_spec, synth_spec, SetGiven};

/// The scene the keys' events are tagged with, which no clip's play has.
const KEYS_SCENE: usize = usize::MAX - 1;
/// The built-in synth the keys play, the first of their sender's one port.
const KEYS_SYNTH: usize = 0;
/// The velocity a key's end and a program change are sent with.
const NO_VELOCITY: i64 = wire::NO_VELOCITY as i64;

/// A key sounding: its note number and how hard it was struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundingKey {
    pub note: u8,
    pub velocity: u8,
}

/// A key held down: the key struck, and the note it sounds the instrument with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldKey {
    key: u8,
    sent: SoundingKey,
}

/// What a key is sounded through: the route, the track whose instrument it is where it has one, the built-in sound
/// the route's synth plays, none for an instrument outside llamatron, and the instrument with the kind of track it
/// plays on, which say the note each key plays on it.
struct KeyRoute {
    route: TrackOutput,
    track: Option<TrackId>,
    sound: Option<Data>,
    instrument: Instrument,
    kind: TrackType,
}

/// The keys sounding, the sender they sound on while it is open, the port it is open on, the route they last sounded
/// through, the instrument they last sounded, and the revision of the set whose sound it was last given.
#[derive(Default)]
pub struct HeldKeys {
    sender: Option<BackendSender>,
    port: Option<OpenedPort>,
    route: Option<TrackOutput>,
    sounding: Vec<HeldKey>,
    listened: Option<ListenInstrument>,
    heard: Option<u64>,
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
        self.open_on(&found.route)?;
        if self.route.as_ref() != Some(&found.route) {
            self.release_all();
            self.route = Some(found.route.clone());
            self.choose_program_and_pan(&found.route);
        }
        self.ready_sound(document, &found)?;
        self.listened = Some(listened.clone());
        self.heard = Some(document.revision());
        self.release(key.note);
        self.send(NOTE_ON, i64::from(note), i64::from(key.velocity));
        let sent = SoundingKey { note, velocity: key.velocity };
        self.sounding.push(HeldKey { key: key.note, sent });
        Ok(())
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
        if self.route.as_ref() == Some(&found.route) {
            // A sound that cannot be readied now plays on as it was, as a key that cannot sound says nothing.
            self.ready_sound(document, &found).ok();
        }
    }

    /// Let a key go, where it sounds, ending the note it sounds.
    pub fn release(&mut self, key: u8) {
        let Some(held) = self.held(key) else { return };
        self.sounding.retain(|each| each.key != key);
        self.send(NOTE_OFF, i64::from(held.sent.note), NO_VELOCITY);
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

    /// The built-in sound a key on an instrument sends, as the backend compiles it, for a test of how it sounds; none
    /// for an instrument outside llamatron or one that cannot sound.
    #[cfg(feature = "testing")]
    pub fn sound(document: &Document, listened: &ListenInstrument) -> Option<Data> {
        key_route(document, listened).ok()?.sound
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
            self.port = Some(port);
        }
        Ok(())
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
            self.send(PROGRAM_CHANGE, program, NO_VELOCITY);
        }
        if let Some(pan) = route.pan {
            self.send(CONTROL_CHANGE, i64::from(PAN_CONTROL), pan);
        }
    }

    /// The sender given the route's built-in sound and the song's mixers, each sent only where it changed.
    fn ready_sound(&mut self, document: &Document, found: &KeyRoute) -> Result<(), PlaybackError> {
        let song = document.song();
        let routes: Vec<(TrackId, TrackOutput)> =
            found.track.map(|track| (track, found.route.clone())).into_iter().collect();
        let mixers = mixers_spec(song, &fluid_channels(song, &routes));
        let mixers = mixers?;
        let sender =
            self.sender.as_mut().ok_or_else(|| PlaybackError::not_found(&found.route.port))?;
        if let Some(sound) = &found.sound {
            sender.set_sounds(&[((found.route.port.clone(), found.route.channel), sound.clone())]);
        }
        sender.set_mixers(&mixers);
        Ok(())
    }

    /// Send one event of the keys at once, on the route they sound through.
    fn send(&mut self, kind: i64, number: i64, value: i64) {
        let (Some(sender), Some(route)) = (self.sender.as_mut(), self.route.as_ref()) else {
            return;
        };
        let event = TimelineEvent {
            whole: Rational::ZERO,
            seconds: sender.now(),
            port: route.port.clone(),
            channel: route.channel,
            kind,
            number,
            value,
            tag: ClipTag { scene: KEYS_SCENE, track: keys_track(), play: 0 },
            switch: false,
            words_line: None,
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
/// Refused, by the instrument's key, where the set holds no such instrument, and where its sound cannot be compiled.
fn key_route(document: &Document, listened: &ListenInstrument) -> Result<KeyRoute, PlaybackError> {
    let (held, name, track, kind) = match listened {
        ListenInstrument::Held(key) => {
            let track = InstrumentOwner::of_key(key).map(|owner| owner.track);
            let song = document.song();
            let kind = track
                .and_then(|track| song.track(track))
                .map_or(TrackType::Normal, |held| held.get(&TRACK_TYPE));
            let held =
                instrument(document, key).cloned().ok_or_else(|| PlaybackError::not_found(key))?;
            (held, key.clone(), track, kind)
        }
        ListenInstrument::New(kind) => (Instrument::starting(*kind), String::new(), None, *kind),
        ListenInstrument::Trial => (trial_instrument(), String::new(), None, TrackType::Normal),
    };
    if !held.is_built_in() {
        let route = outside_route(Some(&held), kind.is_drum());
        return Ok(KeyRoute { route, track, sound: None, instrument: held, kind });
    }
    let sound = synth_spec(&held, SetGiven::of(document.setlist(), &held))?;
    let route = built_in_route(&name, KEYS_SYNTH);
    Ok(KeyRoute { route, track, sound: Some(sound), instrument: held, kind })
}
