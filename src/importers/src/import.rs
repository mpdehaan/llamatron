// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The MIDI import: a MIDI file made into a song for a set, with the import dialog's
//! choices left as they first stand, every note played by the song for as long as the file plays it.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_model::objects::setlist::{Setlist, SongFileError};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

pub use crate::constants::MIDI_EXTENSIONS;
use crate::cutting::{
    auto_step_sizes, bar_lines, bar_starts, finest_step_size, grid_for, last_note_end, snapped,
    step_size_for, CutSong, Cutter, PatternLengthLimit, UncutSong,
};
use crate::import_choices::{
    ImportChoices, CHORDS, CONTROLS, LONGEST_PATTERN, SONG_NAME, UNIQUE_NAMES,
};
use crate::keys::{key_of_notes, key_of_signature, MusicalKey};
use crate::reading::{read_midi, MidiContents, MidiPart, PartNote, TimedFileChange};
use crate::voices::{voices_of, ImportedLine};
use crate::writing::{ImportedSong, ImportedSongBuilder};

/// What is wrong with a MIDI file the import can't make a song of.
#[derive(Debug)]
pub struct ImportError(pub String);

impl From<SongFileError> for ImportError {
    /// The set's refusal of what the import made.
    fn from(problem: SongFileError) -> ImportError {
        ImportError(problem.message)
    }
}

/// Whether a file is a MIDI file by its name's extension, in capitals or not.
pub fn is_midi_file(path: &Path) -> bool {
    let extension = path.extension().map(|extension| extension.to_string_lossy());
    extension
        .is_some_and(|named| MIDI_EXTENSIONS.iter().any(|each| named.eq_ignore_ascii_case(each)))
}

impl From<ImportError> for Refused {
    /// What is wrong with the import, said in its line.
    fn from(problem: ImportError) -> Refused {
        Refused::said(problem.0)
    }
}

/// The song's keys in time order: the file's key signatures, or the key its notes are in where it has none from the start.
fn keys(contents: &MidiContents) -> Vec<TimedFileChange<MusicalKey>> {
    let mut keys: Vec<TimedFileChange<MusicalKey>> = Vec::new();
    for change in &contents.keys {
        let key = key_of_signature(&change.value);
        match keys.last_mut() {
            Some(last) if last.time == change.time => {
                *last = TimedFileChange { time: change.time, value: key }
            }
            Some(last) if last.value == key => {}
            _ => keys.push(TimedFileChange { time: change.time, value: key }),
        }
    }
    if keys.first().is_none_or(|first| first.time != Rational::ZERO) {
        let first = match keys.first() {
            Some(first) => first.value.clone(),
            None => {
                let notes: Vec<PartNote> =
                    contents.parts.iter().flat_map(|part| part.notes.iter().copied()).collect();
                key_of_notes(&notes)
            }
        };
        keys.insert(0, TimedFileChange { time: Rational::ZERO, value: first });
    }
    keys
}

/// How large a share of the notes moved to a step says they were swung.
const SWING_SHARE: f64 = 0.1;
/// The most bars an import takes, hours of music; a file that says it lasts longer is damaged.
const MOST_BARS: usize = 10_000;

/// Whether a file's notes or CC messages go on past the most bars an import takes.
fn has_too_many_bars(contents: &MidiContents) -> bool {
    let controls = contents.parts.iter().flat_map(|part| &part.controls);
    let last_control = controls.map(|control| control.time).max().unwrap_or(Rational::ZERO);
    let last = last_note_end(&contents.parts).max(last_control);
    bar_starts(&contents.time_signatures).nth(MOST_BARS).is_some_and(|start| start < last)
}

/// What a MIDI file holds, as the import dialog says it: its tracks that play notes, its bars, its first time signature and
/// tempo, and its keys in order.
pub struct MidiSummary {
    pub tracks: usize,
    pub bars: usize,
    pub time_signature: TimeSignature,
    pub tempo: Data,
    pub keys: Vec<MusicalKey>,
}

/// A song made from a MIDI file, ready to add to the set, and what it holds and what changed, for the dialog to say.
pub struct ImportResult {
    pub song: ImportedSong,
    pub step_size: Rational,
    pub tracks: usize,
    pub patterns: usize,
    pub scenes: usize,
    pub long_patterns: i64,
    pub warnings: Vec<String>,
}

/// One MIDI file read for importing.
pub struct MidiImport {
    contents: MidiContents,
}

impl MidiImport {
    /// A MIDI file's bytes read for importing, or why they cannot be.
    pub fn new(midi: &[u8]) -> Result<MidiImport, ImportError> {
        let contents = read_midi(midi).map_err(|problem| ImportError(problem.0))?;
        if contents.note_count() == 0 {
            return Err(ImportError(errors::ERR_MIDI_NO_NOTES.to_string()));
        }
        if has_too_many_bars(&contents) {
            let most = [(fill::MOST, MOST_BARS.into())];
            return Err(ImportError(named(errors::ERR_MIDI_TOO_MANY_BARS, &most)));
        }
        Ok(MidiImport { contents })
    }

    /// What the file holds: its MIDI tracks that play notes, its bars, its first time signature and tempo, and its keys.
    pub fn found(&self) -> MidiSummary {
        let contents = &self.contents;
        let bars = bar_lines(&contents.time_signatures, last_note_end(&contents.parts), None);
        let mut names: Vec<&str> = contents.parts.iter().map(|part| part.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        MidiSummary {
            tracks: names.len(),
            bars: bars.len().saturating_sub(1),
            time_signature: contents.time_signatures[0].value,
            tempo: crate::writing::tempo_of(contents.tempos[0].value),
            keys: keys(contents).into_iter().map(|change| change.value).collect(),
        }
    }

    /// The choices the import dialog starts on, for a song of a name.
    pub fn choices(&self, song_name: &str) -> ImportChoices {
        let (found_size, _) = step_size_for(&self.contents.parts, finest_step_size());
        ImportChoices::named(song_name, found_size)
    }

    /// The song this file makes for a set, with the choices given, leaving the set as it is.
    pub fn imported(&self, setlist: &Setlist, choices: &ImportChoices) -> ImportResult {
        let contents = &self.contents;
        let chosen_size = choices.own(&STEP_SIZE);
        let step_size = choices.step_size();
        let clip_step_sizes = match chosen_size {
            Some(size) => vec![size],
            None => auto_step_sizes(),
        };
        let (parts, moved) = snapped(&contents.parts, step_size);
        let keys = keys(contents);
        let in_key = keys[0].value.places();
        let mut voices = Vec::new();
        let mut firsts = Vec::new();
        for part in &parts {
            firsts.push(voices.len());
            let part_voices =
                voices_of(part, choices.get(&CHORDS), choices.get(&CONTROLS), Some(&in_key));
            voices.extend(part_voices);
        }
        let holding =
            voices.iter().flat_map(|voice| voice.controls.iter().map(|control| control.time)).max();
        let bars = bar_lines(&contents.time_signatures, last_note_end(&parts), holding);
        let grid = match chosen_size {
            Some(size) => size,
            None => grid_for(&voices, step_size),
        };
        let longest = PatternLengthLimit {
            steps: choices.get(&LONGEST_PATTERN),
            bars: None,
            bar: bars[1] - bars[0],
        };
        let cutter = Cutter::new(UncutSong {
            voices: &voices,
            step_size: grid,
            clip_step_sizes: &clip_step_sizes,
            bars: bars.clone(),
            keys,
            tempos: contents.tempos.clone(),
            longest,
        });
        let cut = cutter.best_cut();
        let writer = ImportedSongBuilder {
            setlist,
            voices: &voices,
            cut: &cut,
            bars: &bars,
            step_size: grid,
            share: !choices.get(&UNIQUE_NAMES),
        };
        let song = writer.written(&choices.get(&SONG_NAME), contents.time_signatures[0].value);
        let made = ImportMade {
            voices: &voices,
            parts: &parts,
            firsts: &firsts,
            cut: &cut,
            grid,
            moved,
            controls: choices.get(&CONTROLS),
        };
        let mut warnings = self.warnings(&made);
        warnings.extend(song.refused.iter().cloned());
        warnings.extend(song.silence_warning());
        ImportResult {
            patterns: song.patterns.len(),
            song,
            step_size,
            tracks: voices.len(),
            scenes: cut.scenes.len(),
            long_patterns: cut.long_patterns,
            warnings,
        }
    }

    /// What the import had to change, each a sentence with its count, in the order the dialog says them.
    fn warnings(&self, made: &ImportMade<'_>) -> Vec<String> {
        use llamatron_strings::text::{importing, messages};
        let ImportMade { voices, parts, firsts, cut, grid, moved, controls } = *made;
        let contents = &self.contents;
        let mut left_out = Vec::new();
        for (part, first) in parts.iter().zip(firsts) {
            let lanes: &[i64] = voices.get(*first).map_or(&[], |voice| voice.lanes.as_slice());
            left_out.extend(
                part.controls
                    .iter()
                    .filter(|control| !lanes.contains(&control.number))
                    .map(|control| control.number),
            );
        }
        let mut numbers = left_out.clone();
        numbers.sort_unstable();
        numbers.dedup();
        let numbers: Vec<String> = numbers.iter().map(i64::to_string).collect();
        let numbers = numbers.join(messages::MSG_LIST_JOIN);
        let tempos_moved = contents
            .tempos
            .iter()
            .filter(|change| scene_tempo_at(cut, change.time, grid) != change.value)
            .count() as i64;
        let glided = voices
            .iter()
            .flat_map(|voice| voice.played.iter())
            .filter(|played| played.glide)
            .count() as i64;
        let swung = moved as f64 >= SWING_SHARE * contents.note_count() as f64;
        let counted = [
            (moved, if swung { importing::MSG_WARN_SWUNG } else { importing::MSG_WARN_MOVED }),
            (cut.lengths_changed, importing::MSG_WARN_LENGTHS_CHANGED),
            (cut.too_low, importing::MSG_WARN_TOO_LOW),
            (glided, importing::MSG_WARN_GLIDED),
            (cut.controls_moved, importing::MSG_WARN_CONTROLS_MOVED),
            (tempos_moved, importing::MSG_WARN_TEMPOS_MOVED),
            (contents.unended, importing::MSG_WARN_UNENDED),
            (
                left_out.len() as i64,
                if controls {
                    importing::MSG_WARN_CONTROLS_LEFT_OUT
                } else {
                    importing::MSG_WARN_CONTROLS_OFF
                },
            ),
            (contents.controls_without_notes, importing::MSG_WARN_CONTROLS_NO_NOTES),
            (contents.left_out, importing::MSG_WARN_LEFT_OUT),
        ];
        counted
            .iter()
            .filter(|(count, _)| *count != 0)
            .map(|(count, message)| {
                named(
                    message,
                    &[(fill::COUNT, (*count).into()), (fill::NUMBERS, numbers.as_str().into())],
                )
            })
            .collect()
    }
}

/// What an import made of a file, which its warnings count: the voices, the parts they came from with each part's
/// first voice, the song cut into scenes, the grid its steps fall on, how many notes it moved onto the grid, and whether
/// it read controls.
#[derive(Clone, Copy)]
struct ImportMade<'a> {
    voices: &'a [ImportedLine],
    parts: &'a [MidiPart],
    firsts: &'a [usize],
    cut: &'a CutSong,
    grid: Rational,
    moved: i64,
    controls: bool,
}

/// The tempo of the scene that plays at a time, in microseconds a quarter note, which differs from a tempo change at that
/// time where the change could not start a scene.
fn scene_tempo_at(cut: &CutSong, time: Rational, step_size: Rational) -> i64 {
    let mut tempo = cut.scenes[0].tempo;
    for scene in &cut.scenes {
        if Rational::whole(scene.start as i128) * step_size > time {
            break;
        }
        tempo = scene.tempo;
    }
    tempo
}

/// The song a MIDI file's bytes make for a set, named song_name, with the import dialog's first choices, leaving the set
/// as it is.
pub fn imported(
    midi: &[u8],
    setlist: &Setlist,
    song_name: &str,
) -> Result<ImportedSong, ImportError> {
    let import = MidiImport::new(midi)?;
    Ok(import.imported(setlist, &import.choices(song_name)).song)
}
