// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a MIDI keyboard that are down, each with the engine and the route its note was sent to, so that its
//! release ends that note there (3962 A); and the Words the keys say. The keys have no engine of their own: each note
//! goes into the engine that plays its instrument now.

use std::time::{Duration, Instant};

use llamatron_backend::constants::wire;
#[cfg(feature = "testing")]
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;
use llamatron_synthesis::synth::note_details::{
    LanePlace, NoteDetails, NoteMarks, NoteStyle, NoteToPlace,
};
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine, SpeechCue};

#[cfg(feature = "testing")]
use crate::engine_setup::{EngineSetup, RoutedInstrument};
use crate::error::PlaybackError;
use crate::realtime::key_moves::{moment_to_move, NoteTimes};
use crate::realtime::key_strokes::{KeyMoment, KeyStrokes, LaneKey, StrumOrder};
use crate::realtime::preview::trial_instrument;
use crate::realtime::timeline::{ClipTag, TimelineEvent, TrackOutput, NOTE_OFF, NOTE_ON};
#[cfg(feature = "testing")]
use crate::realtime::transport::built_in_route;
use crate::realtime::transport::instrument;

/// The velocity a key's end is sent with.
const NO_VELOCITY: i64 = wire::NO_VELOCITY as i64;

/// The unit that the time from one key to the next is counted in where a key's note is placed among theirs: so many
/// milliseconds a whole note that a fast line of keys is as fast as one of notes.
const MILLISECONDS_A_WHOLE_NOTE: i128 = 1_600;

/// Longer than any key's sound takes to reach the output and be measured there.
const LONGEST_TO_SOUND: Duration = Duration::from_secs(1);

/// A key sounding: its note number and how hard it was struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundingKey {
    pub note: u8,
    pub velocity: u8,
}

/// Which transport's engine a key's note went into: the song's or Listen's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEngine {
    Song,
    Listen,
}

/// A key that is down: the key struck, the note it sounds, the piece of Words that note says, its marks (its place, on
/// an instrument that plays in lanes), the seconds its note starts after the key and so ends after it, when and on which
/// engine's track it was pressed, where it is in its strum, when its note starts and is plucked, and the route the note
/// went to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeyDown {
    pub(crate) key: u8,
    pub(crate) sent: SoundingKey,
    pub(crate) words_line: Option<SaidLine>,
    pub(crate) marks: NoteMarks,
    pub(crate) waits: f64,
    pub(crate) moment: KeyMoment,
    pub(crate) strum: StrumOrder,
    pub(crate) times: NoteTimes,
    pub(crate) route: TrackOutput,
}

/// A key that is down whose note goes to another lane, as a chord is placed whole: the key, and its note's new marks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MovedKey {
    key: u8,
    marks: NoteMarks,
}

/// How a key's note is played beside the keys that are down: its marks, and the keys of its chord that move for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PlacedKey {
    pub(crate) marks: NoteMarks,
    pub(crate) moved: Vec<MovedKey>,
}

/// What moves sounding notes to other lanes: when, in the engine's seconds, and each one's end and start.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NoteMoves {
    pub(crate) moment: f64,
    pub(crate) events: Vec<TimelineEvent>,
}

impl KeyDown {
    /// Whether its note may still go to another lane for a key pressed at a moment with a place in a strum: the two are
    /// of one strum on one engine's track, and no slide has brought it to its string.
    fn can_move_for(&self, moment: &KeyMoment, strum: &StrumOrder) -> bool {
        let is_of_strum =
            self.moment.engine == moment.engine && self.strum.started == strum.started;
        let style = self.marks.style;
        is_of_strum && style.place.is_some() && !style.slid
    }

    /// Give its note new marks in another lane at a moment: the end of the note where it was, and its start where it is,
    /// as far into its sound as it is then, or, where it is still to be plucked, plucked when the strum reaches it.
    fn move_note(&mut self, marks: NoteMarks, moment: f64) -> [TimelineEvent; PAIR] {
        let end = self.moved_note((NOTE_OFF, NO_VELOCITY), None);
        let plucked = self.times.plucked_before(moment);
        self.marks = marks;
        if plucked.is_some() {
            self.times.starts = moment;
        } else {
            let strum = marks.style.strum.counted_from(moment - self.times.starts);
            self.marks.style.strum = strum;
            self.times = NoteTimes::new(moment, strum);
        }
        [end, self.moved_note((NOTE_ON, i64::from(self.sent.velocity)), plucked)]
    }

    /// The start or the end, with its velocity, by which its note moves, so many seconds after it was plucked.
    fn moved_note(&self, (kind, velocity): (i64, i64), plucked: Option<f64>) -> TimelineEvent {
        let mut event = self.note(kind, velocity);
        event.details.marks.style = event.details.marks.style.moved_after(plucked);
        event
    }

    /// The start or the end of its note, at a velocity, on its route.
    pub(crate) fn note(&self, kind: i64, velocity: i64) -> TimelineEvent {
        TimelineEvent {
            whole: Rational::ZERO,
            seconds: 0.0,
            port: self.route.port.clone(),
            channel: self.route.channel,
            kind,
            number: i64::from(self.sent.note),
            value: velocity,
            tag: ClipTag::from_keys(self.moment.track),
            switch: false,
            details: NoteDetails { words_line: self.words_line, marks: self.marks },
        }
    }

    /// The end of its note.
    pub(crate) fn note_off(&self) -> TimelineEvent {
        self.note(NOTE_OFF, NO_VELOCITY)
    }
}

/// How long a live note of some marks waits on an instrument, in seconds, so that the hand that plays it can land on its
/// string and rest there first: none on an instrument no hand plays, and for a note no hand rests before.
pub(crate) fn hand_wait(instrument: &Instrument, marks: &NoteMarks) -> f64 {
    instrument.note_placer().map_or(0.0, |placer| placer.lands_before(&marks.style))
}

/// The instrument a key plays, with the kind of track it plays on, which say the note each key plays on it.
pub(crate) struct KeyInstrument {
    pub(crate) instrument: Instrument,
    pub(crate) kind: TrackType,
}

impl KeyInstrument {
    /// The instrument a key on a listened instrument plays: a track's own, a new track's starting one, or the one a MIDI
    /// input is tried on (3640 A); refused, by the instrument's key, where the set has no such instrument.
    pub(crate) fn of(
        document: &Document,
        listened: &ListenInstrument,
    ) -> Result<KeyInstrument, PlaybackError> {
        let (instrument, kind) = match listened {
            ListenInstrument::Held(key) => {
                let track = InstrumentOwner::of_key(key).map(|owner| owner.track);
                let song = document.song();
                let kind = track
                    .and_then(|track| song.track(track))
                    .map_or(TrackType::Normal, |held| held.get(&TRACK_TYPE));
                let found = instrument(document, key).cloned();
                (found.ok_or_else(|| PlaybackError::not_found(key))?, kind)
            }
            ListenInstrument::New(kind) => (Instrument::starting(*kind), *kind),
            ListenInstrument::Trial => (trial_instrument(), TrackType::Normal),
        };
        Ok(KeyInstrument { instrument, kind })
    }

    /// Whether a key on a listened instrument is on a track of the current song that is heard as muted, its Mute on or
    /// another track soloed, where it makes no sound, whatever the track's engine (4057, 4063 A).
    pub(crate) fn is_muted(document: &Document, listened: &ListenInstrument) -> bool {
        let song = document.current_song_name();
        let owner =
            listened.key().and_then(InstrumentOwner::of_key).filter(|owner| owner.song == song);
        owner.is_some_and(|owner| document.song().is_heard_as_muted(owner.track))
    }

    /// The note a key plays on it, where it plays one.
    pub(crate) fn note(&self, document: &Document, key: u8) -> Option<u8> {
        let note = self.instrument.key_note(i64::from(key), self.kind, document.setlist())?;
        u8::try_from(note).ok()
    }
}

/// The Words the keys on an instrument say: what cues their pieces, the pieces, and the place of the first among every
/// piece the instrument's sound has.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeyWords {
    cue: SpeechCue,
    pieces: Vec<String>,
    first: usize,
}

impl KeyWords {
    /// The Words an instrument's preview pattern says, as it is tried; none where it has none, or the instrument says
    /// none.
    pub(crate) fn of(setlist: &Setlist, instrument: &Instrument) -> Option<KeyWords> {
        let cue = Sound::of(instrument).speech_cue();
        let places = setlist.preview_words_lines(instrument);
        let tried = instrument.tried_preview();
        let lines = tried.map(|preview| preview.get(&WORDS)).unwrap_or_default();
        let pieces: Vec<String> = cue.pieces(&lines).into_iter().map(str::to_string).collect();
        (!places.is_empty()).then_some(KeyWords { cue, pieces, first: places.start })
    }

    /// The piece a key says, so many said before it, at its own speed however long the key is down: the next word,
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

/// The Words the keys last said: the instrument they sounded, the Words, and how many pieces of them the keys have said.
struct SaidWords {
    listened: ListenInstrument,
    words: KeyWords,
    count: usize,
}

/// The keys that are down, how a hand strikes them, the Words they last said, the instrument they last sounded with the
/// revision of the set it was last made ready from, and when a key was last pressed or let go.
#[derive(Default)]
pub struct Keys {
    down: Vec<KeyDown>,
    strokes: KeyStrokes,
    said: Option<SaidWords>,
    listened: Option<ListenInstrument>,
    heard: Option<u64>,
    played_at: Option<Instant>,
}

impl Keys {
    /// Note a key as down, sounded from a revision of the set.
    pub(crate) fn press(&mut self, down: KeyDown, listened: &ListenInstrument, revision: u64) {
        if let Some(place) = down.marks.style.place {
            let (lane, note) = (place.lane(), down.sent.note);
            self.strokes.press(LaneKey {
                moment: down.moment,
                strum_started: down.strum.started,
                lane,
                note,
                marks: down.marks,
                released: None,
            });
        }
        self.listened = Some(listened.clone());
        self.heard = Some(revision);
        self.down.push(down);
        self.played_at = Some(Instant::now());
    }

    /// A key let go, where it is down.
    pub(crate) fn release(&mut self, key: u8) -> Option<KeyDown> {
        let place = self.down.iter().position(|down| down.key == key)?;
        self.played_at = Some(Instant::now());
        Some(self.down.remove(place))
    }

    /// Note when a key that was down was let go, in its engine's seconds, for the placing of the keys after it.
    pub(crate) fn note_release(&mut self, down: &KeyDown, seconds: f64) {
        self.strokes.release(&down.moment, down.sent.note, seconds);
    }

    /// Where a key pressed at a moment is in its strum.
    pub(crate) fn strum_order(&self, moment: &KeyMoment) -> StrumOrder {
        self.strokes.strum_order(moment)
    }

    /// Move the notes of keys that are down to the lanes of their new marks, from a time on; none where none moves.
    pub(crate) fn move_notes(&mut self, moved: &[MovedKey], now: f64) -> Option<NoteMoves> {
        let marks_of = |down: &KeyDown| {
            moved.iter().find(|moved| moved.key == down.key).map(|moved| moved.marks)
        };
        let moving = |down: &KeyDown| Some((down.moment, down.sent.note, marks_of(down)?));
        let keys: Vec<(KeyMoment, u8, NoteMarks)> = self.down.iter().filter_map(moving).collect();
        self.strokes.move_keys(&keys);
        let times: Vec<NoteTimes> = self
            .down
            .iter()
            .filter(|down| marks_of(down).is_some())
            .map(|down| down.times)
            .collect();
        let moment = moment_to_move(now, &times);
        let moves = self
            .down
            .iter_mut()
            .filter_map(|down| marks_of(down).map(|marks| down.move_note(marks, moment)));
        let events: Vec<TimelineEvent> = moves.flatten().collect();
        (!events.is_empty()).then_some(NoteMoves { moment, events })
    }

    /// Every key let go, as the emergency stop lets them go.
    pub(crate) fn release_all(&mut self) {
        self.down.clear();
    }

    /// Whether a key is down, or was so lately that its sound may not have reached the output yet.
    pub(crate) fn is_playing(&self) -> bool {
        let is_late = |played: Instant| played.elapsed() < LONGEST_TO_SOUND;
        !self.down.is_empty() || self.played_at.is_some_and(is_late)
    }

    /// Whether a key's note is in an engine.
    pub(crate) fn is_down_on(&self, engine: KeyEngine) -> bool {
        self.down.iter().any(|down| down.moment.engine == engine)
    }

    /// The instrument the keys last sounded, where the set has changed since it was last made ready, counted as made
    /// ready from this revision.
    pub(crate) fn take_edited(&mut self, revision: u64) -> Option<ListenInstrument> {
        if self.heard == Some(revision) {
            return None;
        }
        self.heard = Some(revision);
        self.listened.clone()
    }

    /// The piece of an instrument's Words the next key says, counted as said; the first where the keys last said other
    /// Words or sounded another instrument. None where it has no Words.
    pub(crate) fn next_words_line(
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

    /// The marks of a key's note on an instrument that plays in lanes: its place beside the keys down on its track, after
    /// the last keys of the other lanes, which have come up, by the instrument's own placing; the stroke that plucks it;
    /// and its place in the strum of the keys pressed with it, at the moment it is pressed. The keys of that strum that are
    /// down are placed with it as one chord, each staying where it is unless the chord needs it in another lane. No marks
    /// on any other instrument.
    pub(crate) fn place_key(
        &self,
        instrument: &Instrument,
        moment: &KeyMoment,
        note: u8,
    ) -> PlacedKey {
        let Some(placer) = instrument.note_placer() else {
            return PlacedKey::default();
        };
        let order = self.strum_order(moment);
        let stroke = self.strokes.stroke_at(moment);
        let struck =
            NoteMarks { style: NoteStyle { stroke, ..NoteStyle::NONE }, ..NoteMarks::default() };
        let (now, later) = (Rational::ZERO, Rational::whole(1));
        let counted = |seconds: f64| {
            let since = ((moment.seconds - seconds) * MILLISECONDS_A_SECOND).round();
            Rational::new(-(since as i128 + 1), MILLISECONDS_A_WHOLE_NOTE)
        };
        // The keys of one strum are written on one step, as a chord's notes are, wherever each of them starts.
        let lasting = |pitch: u8, (start, end), strum_started: f64, marks: NoteMarks| {
            let written = counted(strum_started);
            NoteToPlace { start, end, written, pitch: i64::from(pitch), marks, stays: None }
        };
        let down: Vec<&KeyDown> =
            self.down.iter().filter(|down| down.moment.track == moment.track).collect();
        let is_down_in = |lane: usize| {
            down.iter().any(|down| down.marks.style.place.is_some_and(|place| place.lane() == lane))
        };
        let ended = self.strokes.recent(moment).filter(|last| !is_down_in(last.lane));
        let ended = ended.map(|last| {
            let span = (counted(last.moment.seconds), last.released.map_or(now, counted));
            lasting(last.note, span, last.strum_started, last.marks)
        });
        let (strummed, others): (Vec<&KeyDown>, Vec<&KeyDown>) =
            down.iter().copied().partition(|key| key.can_move_for(moment, &order));
        let sounding = others.iter().map(|key| {
            let span = (counted(key.moment.seconds), later);
            lasting(key.sent.note, span, key.strum.started, key.marks)
        });
        let mut notes: Vec<NoteToPlace> = ended.chain(sounding).collect();
        let first_of_chord = notes.len();
        notes.extend(strummed.iter().map(|key| {
            let mut placed = lasting(key.sent.note, (now, later), order.started, key.marks);
            placed.stays = placed.marks.style.place.take();
            placed
        }));
        notes.push(lasting(note, (now, later), order.started, struck));
        placer.place(&mut notes);
        let chord = &notes[first_of_chord..];
        let strum = self.strokes.joined(moment).copied().map(|strum| {
            let first = strummed.iter().zip(chord).find(|(key, _)| key.strum.keys_before == 0);
            let first = first.and_then(|(_, placed)| placed.place());
            strum.with_first_lane(first.map_or(strum.first_lane(), LanePlace::lane))
        });
        let marks_of = |placed: &NoteToPlace, pressed: &KeyMoment, keys_before: usize| {
            let mut marks = placed.marks;
            // The finger has moved to a key's fret before the key is known, so no move of it is heard.
            marks.style.shift = 0;
            if let Some((strum, place)) = strum.zip(marks.style.place) {
                let key = strum.joining_key(pressed, keys_before, place.lane());
                marks.style.strum = placer.strum_key(key);
            }
            marks
        };
        let moved = strummed.iter().zip(chord).filter(|(_, placed)| placed.place() != placed.stays);
        let moved = moved.map(|(key, placed)| MovedKey {
            key: key.key,
            marks: marks_of(placed, &key.moment, key.strum.keys_before),
        });
        PlacedKey {
            marks: chord.last().map_or(struck, |new| marks_of(new, moment, order.keys_before)),
            moved: moved.collect(),
        }
    }

    /// Have the next key say the first of the instrument's Words.
    pub(crate) fn restart_words(&mut self) {
        self.said = None;
    }

    /// The notes the keys that are down play, each as hard as its key was struck, in the order they were pressed, for a
    /// test of what they sound.
    #[cfg(feature = "testing")]
    pub fn sounding(&self) -> Vec<SoundingKey> {
        self.down.iter().map(|down| down.sent).collect()
    }

    /// The built-in sound a key on an instrument sounds, as the backend compiles it, for a test of how it sounds; none
    /// for an instrument outside llamatron or one that cannot sound.
    #[cfg(feature = "testing")]
    pub fn sound(document: &Document, listened: &ListenInstrument) -> Option<Data> {
        let played = KeyInstrument::of(document, listened).ok()?;
        let route = built_in_route("", 0);
        let routed = RoutedInstrument { route, instrument: &played.instrument, key: None };
        let setup = EngineSetup::new(document, &[routed], 0, &[]).ok()?;
        setup.sounds.into_iter().next().map(|(_, sound)| sound)
    }

    /// The engines the keys that are down sound in, in the order they were pressed, for a test of where they sound.
    #[cfg(feature = "testing")]
    pub fn engines(&self) -> Vec<KeyEngine> {
        self.down.iter().map(|down| down.moment.engine).collect()
    }

    /// The pieces of Words the keys that are down say, in the order they were pressed, for a test of what they say.
    #[cfg(feature = "testing")]
    pub fn said_lines(&self) -> Vec<SaidLine> {
        self.down.iter().filter_map(|down| down.words_line).collect()
    }
}
