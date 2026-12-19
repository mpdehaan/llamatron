// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's preview pattern: a pattern of its own for designing
//! its sound before any music exists, which the Instrument page's Preview pattern button opens and Listen plays.
//!
//! Each instrument holds its own preview, written inside it under `preview`, so that it is renamed, copied and deleted with
//! the instrument, and it is never one of the set's patterns, so that no list of patterns, or picker shows one. The
//! pattern editor reaches one by a key made from the instrument's name, which only the set's pattern lookups resolve, so
//! that every edit, munge and undo works on it as on any pattern. A tonal instrument's preview plays under a hidden
//! chromatic scale on C, reached by a key of its own, so that any note can be written without choosing a key; a drum
//! instrument's under none.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_midi::drums::GmDrum;
use llamatron_music_theory::constants::scales;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::names;
use llamatron_strings::text::window::ActionTitle;
use llamatron_synthesis::constants::file_format::KitVoiceWords;

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::file::constants::file_format::{
    ChordSymbol, PatternRowWords, PatternWords, ScaleWords, TrackTypeWords, TrackWords,
};
use crate::objects::instrument::sound::Sound;
use crate::objects::scale::NamedScale;
use crate::objects::setlist::Setlist;
use crate::objects::track_type::TrackType;

/// What a preview's key starts with: a character no name typed or read from a file holds, so that no pattern of the set
/// is ever taken for a preview.
const PREVIEW_MARK: char = '\u{1}';
/// What the key of an instrument's own preview scale starts with, which no name holds either.
const PREVIEW_SCALE_MARK: char = '\u{2}';
/// The key of the hidden chromatic scale on C a tonal preview plays under.
pub const PREVIEW_SCALE_KEY: &str = "\u{1}chromatic on C";
const PREVIEW_STEPS: usize = 16;
const PREVIEW_STEP_SIZE: &str = "1/16";
/// A speech synth's preview's steps, a quarter each, so that its sixteen steps are four bars, which its one line is
/// said over (SYN-37.16).
const SPEECH_STEP_SIZE: &str = "1/4";
const SPEECH_BARS: usize = 4;
/// The octave a melody's preview plays in, middle C's, which a scale listened to starts from too.
pub const PREVIEW_OCTAVE: i128 = 5;
/// A run up and down C major, as degrees of the chromatic scale counted from 1.
const MAJOR_STEPS: [i128; 16] = [1, 3, 5, 6, 8, 10, 12, 13, 13, 12, 10, 8, 6, 5, 3, 1];
const STEPS_IN_AN_OCTAVE: i128 = HALF_STEPS_PER_OCTAVE as i128;
const EIGHTH_STEPS: usize = 2;
const QUARTER_STEPS: usize = 4;
const HALF_STEPS: usize = 8;
const BEAT_VELOCITY: i128 = 100;
const PREVIEW_ROOT: &str = "C";
/// C as a degree of the chromatic scale counted from 1.
const PREVIEW_DEGREE: i128 = 1;
/// How long each chord's and each spoken line's note lasts: a quarter.
const QUARTER_GATE: &str = "1/4";

/// A chord's root, as a degree of the chromatic scale counted from 1, and its symbol.
struct PreviewChord {
    degree: i128,
    octave: i128,
    symbol: &'static str,
}

/// I, IV, V and I of C major: C, F, G and C.
const PREVIEW_CHORDS: [PreviewChord; 4] = [
    PreviewChord { degree: 1, octave: PREVIEW_OCTAVE, symbol: ChordSymbol::MAJOR },
    PreviewChord { degree: 6, octave: PREVIEW_OCTAVE - 1, symbol: ChordSymbol::MAJOR },
    PreviewChord { degree: 8, octave: PREVIEW_OCTAVE - 1, symbol: ChordSymbol::MAJOR },
    PreviewChord { degree: 1, octave: PREVIEW_OCTAVE, symbol: ChordSymbol::MAJOR },
];

/// The key the pattern editor reaches an instrument's preview pattern by, in place of a pattern's name.
pub fn preview_key(instrument: &str) -> String {
    format!("{PREVIEW_MARK}{instrument}")
}

/// The instrument whose preview a key reaches, or None for a pattern's name.
pub fn preview_instrument(key: &str) -> Option<&str> {
    key.strip_prefix(PREVIEW_MARK).filter(|_| key != PREVIEW_SCALE_KEY)
}

/// The key that an instrument's own preview scale is reached by, in place of a scale's name.
pub fn preview_scale_key(instrument: &str) -> String {
    format!("{PREVIEW_SCALE_MARK}{instrument}")
}

/// The instrument whose own preview scale a key reaches, or None for a scale's name.
pub fn preview_scale_instrument(key: &str) -> Option<&str> {
    key.strip_prefix(PREVIEW_SCALE_MARK)
}

/// Whether a pattern's name is a preview's key rather than a pattern of the set's.
pub fn is_preview(key: &str) -> bool {
    preview_instrument(key).is_some()
}

/// The hidden chromatic scale on C a tonal preview plays under, read once; a test holds that it reads.
pub fn preview_scale() -> Option<&'static NamedScale> {
    static SCALE: OnceLock<Option<NamedScale>> = OnceLock::new();
    let scale = SCALE.get_or_init(|| {
        let data = Data::Map(vec![
            (Data::text(ScaleWords::ROOT), Data::text(PREVIEW_ROOT)),
            (Data::text(ScaleWords::TYPE), Data::text(scales::ScaleTypeWords::CHROMATIC)),
        ]);
        NamedScale::from_data(&data).ok()
    });
    scale.as_ref()
}

/// What a new preview pattern is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Drum,
    Kit,
    Melody,
    Bass,
    Chords,
    Speech,
}

/// What an instrument's starting preview is for, by the instrument's key: a kit's beat on a kit track, a drum's on a
/// drum track, else what its sound plays; none where the set holds no such instrument.
pub fn preview_kind(setlist: &Setlist, key: &str) -> Option<PreviewKind> {
    let instrument = setlist.instrument(key)?;
    let context = setlist.instrument_context(key)?;
    Some(match context.song.track_type(context.track) {
        TrackType::Kit => PreviewKind::Kit,
        TrackType::Drum => PreviewKind::Drum,
        TrackType::Normal => Sound::of(instrument).preview_kind(instrument),
    })
}

/// The Instrument side's Preview pattern: the instrument's preview pattern opened in the pattern editor, given its
/// starting one first where it has none, which is one undo step.
pub static OPEN_PREVIEW: Operation =
    Operation::immediate(ActionTitle::PREVIEW_PATTERN, Change::Edit(open_preview));

/// The preview pattern of the instrument a request names, made where it has none, its page opened; nothing where the
/// set holds no such instrument.
fn open_preview(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Instrument(key) = &request.target else { return Ok(Outcome::default()) };
    let Some(kind) = preview_kind(scope.setlist, key) else { return Ok(Outcome::default()) };
    let made = scope.setlist.change_instrument(key, |instrument| {
        instrument.make_preview(kind);
        Ok(())
    });
    made.map_err(Refused::said)?;
    Ok(Outcome::at(FocusAfter::Pattern(preview_key(key))))
}

/// A new preview pattern's data: a drum's C on each quarter in the set's default drum octave, a beat of a kit's kick,
/// snare and closed hat, or a sixteenth-note run up
/// and down C major on the chromatic scale, an octave lower for a bass, a quarter note of each chord, or a quarter-note
/// C on each beat saying a line of a countdown.
pub fn starting_preview(kind: PreviewKind) -> Data {
    match kind {
        PreviewKind::Drum => drum_preview(),
        PreviewKind::Kit => kit_preview(),
        PreviewKind::Melody => run_preview(PREVIEW_OCTAVE),
        PreviewKind::Bass => run_preview(PREVIEW_OCTAVE - 1),
        PreviewKind::Chords => chords_preview(),
        PreviewKind::Speech => speech_preview(),
    }
}

fn sixteenths() -> Data {
    let mut data = Data::Map(Vec::new());
    data.set(PatternWords::STEPS, Data::Whole(PREVIEW_STEPS as i128));
    data.set(PatternWords::STEP_SIZE, Data::text(PREVIEW_STEP_SIZE));
    data
}

fn drum_preview() -> Data {
    let mut data = sixteenths();
    // No octave written, so each C plays in the set's default drum octave, the very C the built-in drums play at their
    // own pitch on.
    let degrees = (0..PREVIEW_STEPS)
        .map(|step| if step % QUARTER_STEPS == 0 { Data::text(PREVIEW_ROOT) } else { Data::Null })
        .collect();
    data.set(TrackWords::TRACK_TYPE, Data::text(TrackTypeWords::DRUM));
    data.set(PatternRowWords::DEGREE, Data::List(degrees));
    data
}

/// A sound of the kit's beat, hit on every so many steps from its first.
struct BeatSound {
    sound: i64,
    first: usize,
    every: usize,
}

const BEAT: [BeatSound; 3] = [
    BeatSound { sound: GmDrum::KICK, first: 0, every: HALF_STEPS },
    BeatSound { sound: GmDrum::SNARE, first: QUARTER_STEPS, every: HALF_STEPS },
    BeatSound { sound: GmDrum::CLOSED_HAT, first: 0, every: EIGHTH_STEPS },
];

impl BeatSound {
    fn to_data(&self) -> Data {
        let mut velocities = vec![Data::Null; PREVIEW_STEPS];
        for step in (self.first..PREVIEW_STEPS).step_by(self.every) {
            velocities[step] = Data::Whole(BEAT_VELOCITY);
        }
        Data::map_of(vec![
            (KitVoiceWords::SOUND, Data::whole(self.sound)),
            (PatternRowWords::VELOCITY, Data::List(velocities)),
        ])
    }
}

fn kit_preview() -> Data {
    let mut data = sixteenths();
    data.set(TrackWords::TRACK_TYPE, Data::text(TrackTypeWords::KIT));
    let voices = BEAT.iter().map(BeatSound::to_data).collect();
    data.set(PatternWords::VOICES, Data::List(voices));
    data
}

fn chords_preview() -> Data {
    let mut data = sixteenths();
    let chord_row = |cell: fn(&PreviewChord) -> Data| quarters_row(&PREVIEW_CHORDS, cell);
    data.set(PatternRowWords::DEGREE, chord_row(|chord| Data::Whole(chord.degree)));
    data.set(PatternRowWords::OCTAVE, chord_row(|chord| Data::Whole(chord.octave)));
    data.set(PatternRowWords::CHORD, chord_row(|chord| Data::text(chord.symbol)));
    data.set(PatternRowWords::GATE, chord_row(|_| Data::text(QUARTER_GATE)));
    data
}

/// A row whose cells are filled on the first step of each quarter, one for each item, the steps between left empty.
fn quarters_row<T>(items: &[T], cell: fn(&T) -> Data) -> Data {
    let mut cells = vec![Data::Null; PREVIEW_STEPS];
    let first_steps = cells.iter_mut().step_by(QUARTER_STEPS);
    for (first_step, item) in first_steps.zip(items) {
        *first_step = cell(item);
    }
    Data::List(cells)
}

/// A speech synth's preview: four bars saying one line over the whole pattern, a quarter-note C on each bar's first
/// beat.
fn speech_preview() -> Data {
    let mut data = sixteenths();
    data.set(PatternWords::STEP_SIZE, Data::text(SPEECH_STEP_SIZE));
    let bars = [(); SPEECH_BARS];
    data.set(PatternRowWords::DEGREE, quarters_row(&bars, |_| Data::Whole(PREVIEW_DEGREE)));
    data.set(PatternRowWords::OCTAVE, quarters_row(&bars, |_| Data::Whole(PREVIEW_OCTAVE)));
    data.set(PatternRowWords::GATE, quarters_row(&bars, |_| Data::text(QUARTER_GATE)));
    let words = names::MSG_PREVIEW_WORDS.iter().map(|line| Data::text(line)).collect();
    data.set(PatternWords::WORDS, Data::List(words));
    data
}

fn run_preview(octave: i128) -> Data {
    let mut data = sixteenths();
    let degrees =
        MAJOR_STEPS.iter().map(|step| Data::Whole((step - 1) % STEPS_IN_AN_OCTAVE + 1)).collect();
    let octaves = MAJOR_STEPS
        .iter()
        .map(|step| Data::Whole(octave + (step - 1) / STEPS_IN_AN_OCTAVE))
        .collect();
    data.set(PatternRowWords::DEGREE, Data::List(degrees));
    data.set(PatternRowWords::OCTAVE, Data::List(octaves));
    data
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::described::HasSettings;
    use llamatron_math::Rational;

    use super::*;
    use crate::objects::pattern::{notes, Pattern, WORDS};

    #[test]
    fn every_starting_preview_has_sixteen_steps() {
        for kind in [
            PreviewKind::Drum,
            PreviewKind::Kit,
            PreviewKind::Melody,
            PreviewKind::Bass,
            PreviewKind::Chords,
            PreviewKind::Speech,
        ] {
            let preview = Pattern::from_data(&starting_preview(kind)).expect("it reads");
            assert_eq!(preview.step_count(), PREVIEW_STEPS as i128, "{kind:?}");
        }
        let chords = Pattern::from_data(&starting_preview(PreviewKind::Chords)).expect("it reads");
        let sounding: Vec<usize> =
            (0..PREVIEW_STEPS).filter(|step| chords.has_sound(*step)).collect();
        let each_chord_starts_at = [0, 4, 8, 12];
        assert_eq!(sounding, each_chord_starts_at);
    }

    #[test]
    fn the_preview_scale_and_every_starting_preview_read() {
        assert!(preview_scale().is_some());
        for kind in [PreviewKind::Drum, PreviewKind::Melody, PreviewKind::Bass, PreviewKind::Chords]
        {
            assert!(Pattern::from_data(&starting_preview(kind)).is_ok());
        }
    }

    /// A speech synth's preview says one line over its four bars, a quarter-note C on each bar's first beat.
    #[test]
    fn a_speech_preview_says_one_line_over_four_bars_of_quarter_note_cs() {
        let preview = Pattern::from_data(&starting_preview(PreviewKind::Speech)).expect("it reads");
        assert_eq!(preview.step_count(), PREVIEW_STEPS as i128);
        let beats = [0, 4, 8, 12];
        let sounding: Vec<usize> =
            (0..PREVIEW_STEPS).filter(|step| preview.has_sound(*step)).collect();
        assert_eq!(sounding, beats);
        let (one, four) = (1, 4);
        let quarter = Rational::new(one, four);
        for beat in beats {
            assert_eq!(notes::gate_length(&preview, beat), Some(quarter), "step {beat}");
        }
        let line = ["danger danger will robinson"];
        assert_eq!(preview.get(&WORDS), line);
    }
}
