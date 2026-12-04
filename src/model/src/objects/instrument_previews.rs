// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's preview pattern: a pattern of its own for designing
//! its sound before any music exists, which the Instrument page's Preview pattern button opens and Listen plays.
//!
//! Each instrument holds its own preview, written inside it under `preview`, so that it is renamed, copied and deleted with
//! the instrument, and it is never one of the set's patterns, so that no list of patterns, picker or chain shows one. The
//! pattern editor reaches one by a key made from the instrument's name, which only the set's pattern lookups resolve, so
//! that every edit, munge and undo works on it as on any pattern. A tonal instrument's preview plays under a hidden
//! chromatic scale on C, reached by a key of its own, so that any note can be written without choosing a key; a drum
//! instrument's under none.

use std::sync::OnceLock;

use llamatron_names::file_format;
use llamatron_names::file_format::{
    ChordSymbol, GmDrum, KitVoiceSetting, PatternSetting, Row, ScaleSetting,
};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::file::data::Data;
use crate::objects::named::NamedScale;

/// What a preview's key starts with: a character no name typed or read from a file holds, so that no pattern of the set
/// is ever taken for a preview.
const PREVIEW_MARK: char = '\u{1}';
/// What the key of an instrument's own preview scale starts with, which no name holds either.
const PREVIEW_SCALE_MARK: char = '\u{2}';
/// The key of the hidden chromatic scale on C a tonal preview plays under.
pub const PREVIEW_SCALE_KEY: &str = "\u{1}chromatic on C";
const PREVIEW_STEPS: usize = 16;
const PREVIEW_STEP_SIZE: &str = "1/16";
const PREVIEW_OCTAVE: i128 = 5;
/// A run up and down C major, as degrees of the chromatic scale counted from 1.
const MAJOR_STEPS: [i128; 16] = [1, 3, 5, 6, 8, 10, 12, 13, 13, 12, 10, 8, 6, 5, 3, 1];
const STEPS_IN_AN_OCTAVE: i128 = HALF_STEPS_PER_OCTAVE as i128;
const EIGHTH_STEPS: usize = 2;
const QUARTER_STEPS: usize = 4;
const HALF_STEPS: usize = 8;
const BEAT_VELOCITY: i128 = 100;
const PREVIEW_ROOT: &str = "C";
const CHORD_GATE: &str = "1/4";

/// A chord's root, as a degree of the chromatic scale counted from 1, and its symbol.
struct PreviewChord {
    degree: i128,
    octave: i128,
    symbol: &'static str,
}

/// I, IV, V and I of C major: C, F, G and C.
const PREVIEW_CHORDS: [PreviewChord; 4] = [
    PreviewChord {
        degree: 1,
        octave: PREVIEW_OCTAVE,
        symbol: ChordSymbol::MAJOR,
    },
    PreviewChord {
        degree: 6,
        octave: PREVIEW_OCTAVE - 1,
        symbol: ChordSymbol::MAJOR,
    },
    PreviewChord {
        degree: 8,
        octave: PREVIEW_OCTAVE - 1,
        symbol: ChordSymbol::MAJOR,
    },
    PreviewChord {
        degree: 1,
        octave: PREVIEW_OCTAVE,
        symbol: ChordSymbol::MAJOR,
    },
];

/// The key the pattern editor reaches an instrument's preview pattern by, in place of a pattern's name.
pub fn preview_key(instrument: &str) -> String {
    format!("{PREVIEW_MARK}{instrument}")
}

/// The instrument whose preview a key reaches, or None for a pattern's name.
pub fn preview_instrument(key: &str) -> Option<&str> {
    key.strip_prefix(PREVIEW_MARK)
        .filter(|_| key != PREVIEW_SCALE_KEY)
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
            (Data::text(ScaleSetting::ROOT), Data::text(PREVIEW_ROOT)),
            (
                Data::text(ScaleSetting::TYPE),
                Data::text(file_format::ScaleKind::CHROMATIC),
            ),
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
}

/// A new preview pattern's data: a drum's C on each quarter in the set's default drum octave, a beat of a kit's kick,
/// snare and closed hat, or a sixteenth-note run up
/// and down C major on the chromatic scale, an octave lower for a bass, or a quarter note of each chord.
pub fn starting_preview(kind: PreviewKind) -> Data {
    match kind {
        PreviewKind::Drum => drum_preview(),
        PreviewKind::Kit => kit_preview(),
        PreviewKind::Melody => run_preview(PREVIEW_OCTAVE),
        PreviewKind::Bass => run_preview(PREVIEW_OCTAVE - 1),
        PreviewKind::Chords => chords_preview(),
    }
}

fn sixteenths() -> Data {
    let mut data = Data::Map(Vec::new());
    data.set(PatternSetting::STEPS, Data::Whole(PREVIEW_STEPS as i128));
    data.set(PatternSetting::STEP_SIZE, Data::text(PREVIEW_STEP_SIZE));
    data
}

fn drum_preview() -> Data {
    let mut data = sixteenths();
    // No octave written, so each C plays in the set's default drum octave, the very C the built-in drums play at their
    // own pitch on.
    let degrees = (0..PREVIEW_STEPS)
        .map(|step| {
            if step % QUARTER_STEPS == 0 {
                Data::text(PREVIEW_ROOT)
            } else {
                Data::Null
            }
        })
        .collect();
    data.set(PatternSetting::DRUM, Data::Bool(true));
    data.set(Row::DEGREE, Data::List(degrees));
    data
}

/// A sound of the kit's beat, hit on every so many steps from its first.
struct BeatSound {
    sound: i64,
    first: usize,
    every: usize,
}

const BEAT: [BeatSound; 3] = [
    BeatSound {
        sound: GmDrum::KICK,
        first: 0,
        every: HALF_STEPS,
    },
    BeatSound {
        sound: GmDrum::SNARE,
        first: QUARTER_STEPS,
        every: HALF_STEPS,
    },
    BeatSound {
        sound: GmDrum::CLOSED_HAT,
        first: 0,
        every: EIGHTH_STEPS,
    },
];

impl BeatSound {
    fn to_data(&self) -> Data {
        let mut velocities = vec![Data::Null; PREVIEW_STEPS];
        for step in (self.first..PREVIEW_STEPS).step_by(self.every) {
            velocities[step] = Data::Whole(BEAT_VELOCITY);
        }
        Data::map_of(vec![
            (KitVoiceSetting::SOUND, Data::whole(self.sound)),
            (Row::VELOCITY, Data::List(velocities)),
        ])
    }
}

fn kit_preview() -> Data {
    let mut data = sixteenths();
    data.set(PatternSetting::KIT, Data::Bool(true));
    let voices = BEAT.iter().map(BeatSound::to_data).collect();
    data.set(PatternSetting::VOICES, Data::List(voices));
    data
}

fn chords_preview() -> Data {
    let mut data = sixteenths();
    data.set(
        PatternSetting::SCALE_LENGTH,
        Data::Whole(STEPS_IN_AN_OCTAVE),
    );
    data.set(Row::DEGREE, chord_row(|chord| Data::Whole(chord.degree)));
    data.set(Row::OCTAVE, chord_row(|chord| Data::Whole(chord.octave)));
    data.set(Row::CHORD, chord_row(|chord| Data::text(chord.symbol)));
    data.set(Row::GATE, chord_row(|_| Data::text(CHORD_GATE)));
    data
}

/// A row whose cells are filled on the first step of each chord, the steps between left empty.
fn chord_row(cell: fn(&PreviewChord) -> Data) -> Data {
    let mut cells = vec![Data::Null; PREVIEW_STEPS];
    let first_steps = cells.iter_mut().step_by(QUARTER_STEPS);
    for (first_step, chord) in first_steps.zip(&PREVIEW_CHORDS) {
        *first_step = cell(chord);
    }
    Data::List(cells)
}

fn run_preview(octave: i128) -> Data {
    let mut data = sixteenths();
    let degrees = MAJOR_STEPS
        .iter()
        .map(|step| Data::Whole((step - 1) % STEPS_IN_AN_OCTAVE + 1))
        .collect();
    let octaves = MAJOR_STEPS
        .iter()
        .map(|step| Data::Whole(octave + (step - 1) / STEPS_IN_AN_OCTAVE))
        .collect();
    data.set(
        PatternSetting::SCALE_LENGTH,
        Data::Whole(STEPS_IN_AN_OCTAVE),
    );
    data.set(Row::DEGREE, Data::List(degrees));
    data.set(Row::OCTAVE, Data::List(octaves));
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objects::pattern::Pattern;

    #[test]
    fn every_starting_preview_has_sixteen_steps() {
        for kind in [
            PreviewKind::Drum,
            PreviewKind::Kit,
            PreviewKind::Melody,
            PreviewKind::Bass,
            PreviewKind::Chords,
        ] {
            let preview = Pattern::from_data(&starting_preview(kind)).expect("it reads");
            assert_eq!(preview.step_count(), PREVIEW_STEPS as i128, "{kind:?}");
        }
        let chords = Pattern::from_data(&starting_preview(PreviewKind::Chords)).expect("it reads");
        let sounding: Vec<usize> = (0..PREVIEW_STEPS)
            .filter(|step| chords.has_sound(*step))
            .collect();
        let each_chord_starts_at = [0, 4, 8, 12];
        assert_eq!(sounding, each_chord_starts_at);
    }

    #[test]
    fn the_preview_scale_and_every_starting_preview_read() {
        assert!(preview_scale().is_some());
        for kind in [
            PreviewKind::Drum,
            PreviewKind::Melody,
            PreviewKind::Bass,
            PreviewKind::Chords,
        ] {
            assert!(Pattern::from_data(&starting_preview(kind)).is_ok());
        }
    }
}
