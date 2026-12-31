// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The cut written as a song's data: the song named after the file, a track after each
//! voice, a pattern after the first track that plays it and numbered, a scale for each key named after its root and kind
//! unless the set has one so named, a scene after the bars it plays, and each track holding an instrument that plays its
//! General MIDI sound through FluidSynth, while FluidSynth has channels for it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_engine::timing::microseconds_a_quarter;
use llamatron_engine::units::PERCENT;
use llamatron_math::Rational;
use llamatron_midi::midi_file;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    FileLayout, PatternWords, SetSectionWords, TrackTypeWords,
};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip::clip_pattern::MAX_COUNT;
use llamatron_model::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_model::objects::naming::{new_name, unique_name};
use llamatron_model::objects::pattern::{DEFAULT_STEP_SIZE, GROUP};
use llamatron_model::objects::scale::{KIND, ROOT};
use llamatron_model::objects::scene::settings::{MAX_TEMPO_PERCENT, MIN_TEMPO_PERCENT};
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::{lookup, put, put_first};
use llamatron_strings::{importing, named};

use crate::cutting::{CutPattern, CutScene, CutSong, SceneClip};
use crate::import::ImportError;
use crate::keys::MusicalKey;
use crate::steps::{ControlSteps, ImportedSteps, NoteStep, Step, StepDegree};
use crate::voices::ImportedLine;

const NOTE_ROWS: [&str; 11] = [
    file_format::PatternRowWords::DEGREE,
    file_format::PatternRowWords::ACCIDENTAL,
    file_format::PatternRowWords::OCTAVE,
    file_format::PatternRowWords::CHORD,
    file_format::PatternRowWords::TENSION,
    file_format::PatternRowWords::INVERSION,
    file_format::PatternRowWords::DOUBLE,
    file_format::PatternRowWords::OMIT,
    file_format::PatternRowWords::BASS,
    file_format::PatternRowWords::GATE,
    file_format::PatternRowWords::VELOCITY,
];
const SWITCH_ROWS: [&str; 3] = [
    file_format::PatternRowWords::TIE,
    file_format::PatternRowWords::GLIDE,
    file_format::PatternRowWords::BASS_OCTAVE,
];
const CC_ROWS: [&str; 4] = [
    file_format::PatternRowWords::CC1,
    file_format::PatternRowWords::CC2,
    file_format::PatternRowWords::CC3,
    file_format::PatternRowWords::CC4,
];
const MICROSECONDS_PER_MINUTE: i128 = 60_000_000;

/// Things a song needs, each with its name.
type Named = Vec<(String, Data)>;

/// A song an import makes, ready to add to a set: its name, its data, and the patterns and scales it needs.
pub struct ImportedSong {
    pub name: String,
    pub song: Data,
    pub patterns: Vec<(String, Data)>,
    pub scales: Vec<(String, Data)>,
    /// How many of its melodic tracks are past those FluidSynth has channels for, whose instruments are off.
    pub silent: i64,
    /// How many of its patterns the set has already, which the song plays in place of new ones.
    pub shared: i64,
    /// The refusal of each track's sound its instrument refused, whose instrument is off.
    pub refused: Vec<String>,
}

impl ImportedSong {
    /// The warning that some of its tracks are silent, where some are.
    pub fn silence_warning(&self) -> Option<String> {
        let counts =
            [(fill::COUNT, self.silent.into()), (fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())];
        (self.silent > 0).then(|| named(importing::MSG_WARN_SILENT, &counts))
    }
}

fn text(value: &str) -> Data {
    Data::text(value)
}

fn optional(value: Option<&str>) -> Data {
    value.map(text).unwrap_or(Data::Null)
}

/// The values a note step writes in each row: its degree, accidental, octave, chord and its parts, gate, velocity, glide
/// and bass octave, the plain ones left blank.
fn note_values(step: &NoteStep) -> Vec<(&'static str, Data)> {
    let degree = match &step.degree {
        StepDegree::Number(number) => Data::whole(*number),
        StepDegree::Letter(letter) => text(letter),
    };
    vec![
        (file_format::PatternRowWords::DEGREE, degree),
        (file_format::PatternRowWords::ACCIDENTAL, optional(step.accidental)),
        (file_format::PatternRowWords::OCTAVE, Data::whole(step.octave)),
        (file_format::PatternRowWords::CHORD, optional(step.chord)),
        (
            file_format::PatternRowWords::TENSION,
            step.tension.map(|tension| Data::List(vec![text(tension)])).unwrap_or(Data::Null),
        ),
        (
            file_format::PatternRowWords::INVERSION,
            if step.inversion == 0 { Data::Null } else { Data::whole(step.inversion) },
        ),
        (file_format::PatternRowWords::DOUBLE, optional(step.doubling)),
        (file_format::PatternRowWords::OMIT, optional(step.omission)),
        (file_format::PatternRowWords::BASS, optional(step.bass)),
        (file_format::PatternRowWords::GATE, step.gate.map(Data::fraction).unwrap_or(Data::Null)),
        (file_format::TrackWords::VELOCITY, Data::whole(step.velocity)),
        (file_format::PatternRowWords::GLIDE, Data::Bool(step.glide)),
        (file_format::PatternRowWords::BASS_OCTAVE, Data::Bool(step.bass_octave)),
    ]
}

/// A pattern's data: its steps, its step size and the time signature of the imported song where they are not the usual
/// ones, whether it is a drum's, and each row that has a value.
fn pattern_data(pattern: &CutPattern, time_signature: TimeSignature) -> Data {
    let (drum, step_size, steps, controls) = pattern;
    let rows = step_rows(steps);
    let mut data = vec![(text(PatternWords::STEPS), Data::Whole(steps.len() as i128))];
    if *step_size != DEFAULT_STEP_SIZE {
        data.push((text(PatternWords::STEP_SIZE), Data::fraction(*step_size)));
    }
    if time_signature != TimeSignature::default() {
        data.push((text(PatternWords::TIME_SIGNATURE), text(&time_signature.to_text())));
    }
    if *drum {
        data.push((text(file_format::TrackWords::TRACK_TYPE), text(TrackTypeWords::DRUM)));
    }
    for (row, values) in rows {
        let holds = if SWITCH_ROWS.contains(&row) {
            values.contains(&Data::Bool(true))
        } else {
            values.iter().any(|value| !value.is_null())
        };
        if holds {
            data.push((text(row), Data::List(values)));
        }
    }
    data.extend(control_rows(controls));
    Data::Map(data)
}

/// Each note row's and switch row's values over a pattern's steps: a tie, and each note's values.
fn step_rows(steps: &ImportedSteps) -> Vec<(&'static str, Vec<Data>)> {
    let count = steps.len();
    let mut rows: Vec<(&str, Vec<Data>)> =
        NOTE_ROWS.iter().map(|row| (*row, vec![Data::Null; count])).collect();
    rows.extend(SWITCH_ROWS.iter().map(|row| (*row, vec![Data::Bool(false); count])));
    let mut put = |row: &str, place: usize, value: Data| {
        if let Some((_, values)) = rows.iter_mut().find(|(found, _)| *found == row) {
            values[place] = value;
        }
    };
    for (place, step) in steps.iter().enumerate() {
        match step {
            Some(Step::Tied) => put(file_format::PatternRowWords::TIE, place, Data::Bool(true)),
            Some(Step::Note(step)) => {
                for (row, value) in note_values(step) {
                    put(row, place, value);
                }
            }
            None => {}
        }
    }
    rows
}

fn control_rows(controls: &ControlSteps) -> Vec<(Data, Data)> {
    let mut rows = Vec::new();
    if controls.is_empty() {
        return rows;
    }
    for (lane, row) in CC_ROWS.iter().enumerate() {
        let values: Vec<Data> = controls
            .iter()
            .map(|step| {
                step.as_ref()
                    .and_then(|step| step.values.get(lane).copied().flatten())
                    .map(Data::whole)
                    .unwrap_or(Data::Null)
            })
            .collect();
        if values.iter().any(|value| !value.is_null()) {
            rows.push((text(row), Data::List(values)));
        }
    }
    let slides: Vec<Data> = controls
        .iter()
        .map(|step| Data::Bool(step.as_ref().is_some_and(|step| step.slide)))
        .collect();
    if slides.contains(&Data::Bool(true)) {
        rows.push((text(file_format::PatternRowWords::SLIDE), Data::List(slides)));
    }
    rows
}

fn tempo_percent_of(microseconds: i64, song_microseconds: i64) -> Data {
    let percent = Rational::new(song_microseconds as i128 * PERCENT, microseconds as i128);
    Data::fraction(
        percent
            .max(Rational::whole(i128::from(MIN_TEMPO_PERCENT)))
            .min(Rational::whole(i128::from(MAX_TEMPO_PERCENT))),
    )
}

/// A pattern's data without its group.
fn without_group(data: &Data) -> Data {
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| key.as_str() != Some(PatternWords::GROUP))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

/// A tempo in microseconds a quarter note as a song's tempo: a whole number of beats a minute where one gives the very same
/// microseconds, else exact.
pub(crate) fn tempo_of(microseconds: i64) -> Data {
    let exact = Rational::new(MICROSECONDS_PER_MINUTE, microseconds as i128);
    let whole = exact.round();
    if whole != 0 && microseconds_a_quarter(whole as f64) == microseconds {
        return Data::Whole(whole);
    }
    Data::fraction(exact)
}

/// A word a name is made from, as the program makes one: lowercase, underscores for spaces.
fn suggested_word(text: &str) -> String {
    text.trim().to_lowercase().replace(' ', "_")
}

/// The instrument a voice's track holds: its sound through FluidSynth.
fn fluidsynth_instrument(voice: &ImportedLine) -> Result<Instrument, ValueError> {
    Instrument::general_midi(voice.sound)
}

/// The instrument of a voice that FluidSynth has no channel for, which keeps its sound and plays nothing.
fn silent_instrument(voice: &ImportedLine) -> Result<Instrument, ValueError> {
    let mut instrument = Instrument::general_midi(voice.sound)?;
    instrument.put(&SOUND_ENGINE, Some(SoundEngine::Off));
    Ok(instrument)
}

/// The name a scale gets from a key, such as C_major: lowercase with underscores, the note's name keeping its capital.
pub fn default_scale_name(key: &MusicalKey) -> String {
    format!("{}_{}", key.root, suggested_word(&as_words(&key.kind)))
}

fn is_default_scale_name(name: &str, key: &MusicalKey) -> bool {
    let legacy = format!("{} {}", key.root, as_title(&as_words(&key.kind)));
    name.to_lowercase() == default_scale_name(key).to_lowercase()
        || name.to_lowercase() == legacy.to_lowercase()
}

pub(crate) struct ImportedSongBuilder<'w> {
    pub(crate) setlist: &'w Setlist,
    pub(crate) voices: &'w [ImportedLine],
    pub(crate) cut: &'w CutSong,
    pub(crate) bars: &'w [Rational],
    pub(crate) step_size: Rational,
    /// Whether a pattern the set has already, note for note, is played in place of a new one.
    pub(crate) share: bool,
}

/// The id the import gives the track or scene at a place, counted from zero: the place counted from one.
fn id_of(place: usize) -> Data {
    Data::whole(place as i64 + 1)
}

/// A scene's clips as the song lists them, each its scene's id, its track's id and its data, one a track, a voice's
/// later clip in the scene taking its earlier one's place.
fn clips_data(place: usize, scene: &CutScene, pattern_names: &[(CutPattern, String)]) -> Vec<Data> {
    let mut by_voice: Vec<(usize, Data)> = Vec::new();
    for clip in &scene.clips {
        put(&mut by_voice, clip.voice, clip_data(clip, pattern_names));
    }
    let entry = |(voice, clip): (usize, Data)| Data::List(vec![id_of(place), id_of(voice), clip]);
    by_voice.into_iter().map(entry).collect()
}

/// A track's data: its id, made from its place, its name, its instrument, its type and its CC lanes.
fn track_data(place: usize, name: &str, voice: &ImportedLine, instrument: Data) -> Data {
    let mut data = vec![
        (FileLayout::ID, id_of(place)),
        (FileLayout::NAME, text(name)),
        (file_format::TrackWords::INSTRUMENT, instrument),
    ];
    if voice.drum {
        data.push((file_format::TrackWords::TRACK_TYPE, text(TrackTypeWords::DRUM)));
    }
    if !voice.lanes.is_empty() {
        let mut lanes: Vec<Data> = voice.lanes.iter().map(|number| Data::whole(*number)).collect();
        lanes.resize(CC_ROWS.len(), Data::Null);
        data.push((file_format::TrackWords::CC, Data::List(lanes)));
    }
    Data::map_of(data)
}

/// A clip's list of patterns by the names the import gave them, a pattern played several times in a row as one entry
/// with its count.
fn clip_patterns_data(clip: &SceneClip, pattern_names: &[(CutPattern, String)]) -> Data {
    let runs = clip.patterns.chunk_by(|before, after| before == after);
    let entries = runs.flat_map(|run| run.chunks(MAX_COUNT as usize)).map(|played| {
        let name = lookup(pattern_names, &played[0]).cloned().unwrap_or_default();
        let mut entry = vec![(file_format::ClipPatternWords::PATTERN, text(&name))];
        if played.len() > 1 {
            entry.push((file_format::ClipPatternWords::COUNT, Data::whole(played.len() as i64)));
        }
        Data::map_of(entry)
    });
    Data::List(entries.collect())
}

fn clip_data(clip: &SceneClip, pattern_names: &[(CutPattern, String)]) -> Data {
    let patterns = clip_patterns_data(clip, pattern_names);
    let mut data = vec![(file_format::ClipSlotWords::PATTERNS, patterns)];
    if clip.repeats > 1 {
        data.push((file_format::SceneWords::REPEAT, Data::whole(clip.repeats)));
    }
    Data::map_of(data)
}

/// The names an import gives the parts of its song: each track's, each cut pattern's, and each scene's scale's, the
/// first scene's scale being the song's.
struct SongNames<'n> {
    patterns: &'n [(CutPattern, String)],
    scene_scales: &'n [String],
}

impl ImportedSongBuilder<'_> {
    pub(crate) fn track_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for voice in self.voices {
            names.push(unique_name(&voice.name, &names));
        }
        names
    }

    pub(crate) fn written(&self, name: &str, time_signature: TimeSignature) -> ImportedSong {
        let track_names = self.track_names();
        let (patterns, shared, pattern_names) = self.patterns(&track_names, time_signature);
        let (scales, scale_names) = self.scales();
        let mut song = vec![
            (file_format::SongWords::TEMPO, tempo_of(self.song_microseconds())),
            (file_format::SongWords::TIME_SIGNATURE, text(&time_signature.to_text())),
            (file_format::SongWords::SCALE, text(&scale_names[0])),
        ];
        let mut tracks = Vec::new();
        let mut refused = Vec::new();
        for (place, ((track, voice), instrument)) in
            track_names.iter().zip(self.voices).zip(self.instruments()).enumerate()
        {
            let instrument = instrument.unwrap_or_else(|refusal| {
                refused.push(refusal.into_message());
                Instrument::off()
            });
            tracks.push(track_data(place, track, voice, instrument.to_data()));
        }
        song.push((SetSectionWords::TRACKS, Data::List(tracks)));
        let names = SongNames { patterns: &pattern_names, scene_scales: &scale_names };

        let scenes = self
            .cut
            .scenes
            .iter()
            .enumerate()
            .map(|(place, scene)| self.scene_data(place, scene, &names))
            .collect();
        song.push((SetSectionWords::SCENES, Data::List(scenes)));
        let clips = self
            .cut
            .scenes
            .iter()
            .enumerate()
            .flat_map(|(place, scene)| clips_data(place, scene, names.patterns));
        song.push((FileLayout::CLIPS, Data::List(clips.collect())));
        let song_names: Vec<&str> = self.setlist.song_names();
        ImportedSong {
            name: unique_name(name, &song_names),
            song: Data::map_of(song),
            patterns,
            scales,
            silent: self.silent_count(),
            shared,
            refused,
        }
    }

    /// The instrument of each voice's track, in order; a sound the instrument refuses gives its refusal.
    fn instruments(&self) -> Vec<Result<Instrument, ValueError>> {
        let mut melodic = 0;
        let mut made = Vec::new();
        for voice in self.voices {
            if !voice.drum {
                melodic += 1;
            }
            made.push(if voice.drum || melodic <= MOST_FLUIDSYNTH_TRACKS {
                fluidsynth_instrument(voice)
            } else {
                silent_instrument(voice)
            });
        }
        made
    }

    fn silent_count(&self) -> i64 {
        let melodic = self.voices.iter().filter(|voice| !voice.drum).count();
        melodic.saturating_sub(MOST_FLUIDSYNTH_TRACKS) as i64
    }

    /// The set's patterns as it writes them, without their groups, which say only where the Patterns page lists them, by
    /// name, for a new pattern to be matched against where the import may share.
    fn existing_patterns(&self) -> Vec<(Data, String)> {
        let mut existing: Vec<(Data, String)> = Vec::new();
        if !self.share {
            return existing;
        }
        for (name, item) in self.setlist.items(SetSectionWords::PATTERNS) {
            if let Item::Pattern(pattern) = item {
                let data = without_group(&pattern.to_data());
                if !existing.iter().any(|(found, _)| *found == data) {
                    existing.push((data, name.clone()));
                }
            }
        }
        existing
    }

    /// The patterns the song adds by name, how many it shares with the set instead, and every pattern's name.
    fn patterns(
        &self,
        track_names: &[String],
        time_signature: TimeSignature,
    ) -> (Named, i64, Vec<(CutPattern, String)>) {
        let existing = self.existing_patterns();
        let mut shared = 0;
        let mut taken: Vec<String> = self
            .setlist
            .items(SetSectionWords::PATTERNS)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let mut first_track: Vec<(CutPattern, String)> = Vec::new();
        let clips = self.cut.scenes.iter().flat_map(|scene| &scene.clips);
        for clip in clips {
            for pattern in &clip.patterns {
                if !first_track.iter().any(|(found, _)| found == pattern) {
                    first_track.push((pattern.clone(), track_names[clip.voice].clone()));
                }
            }
        }
        let mut added = Vec::new();
        let mut names = Vec::new();
        for pattern in &self.cut.patterns {
            let data = pattern_data(pattern, time_signature);
            let written = llamatron_model::objects::pattern::Pattern::from_data(&data)
                .ok()
                .map(|read| read.to_data());
            if let Some((_, same)) =
                existing.iter().find(|(found, _)| Some(found) == written.as_ref())
            {
                names.push((pattern.clone(), same.clone()));
                shared += 1;
                continue;
            }
            let word = lookup(&first_track, pattern).cloned().unwrap_or_default();
            let name = new_name(&word, &taken);
            taken.push(name.clone());
            added.push((name.clone(), data));
            names.push((pattern.clone(), name));
        }
        (added, shared, names)
    }

    fn scales(&self) -> (Vec<(String, Data)>, Vec<String>) {
        let mut taken: Vec<String> = self
            .setlist
            .items(SetSectionWords::SCALES)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let mut added = Vec::new();
        let mut names: Vec<(MusicalKey, String)> = Vec::new();
        for scene in &self.cut.scenes {
            let key = &scene.key;
            if names.iter().any(|(found, _)| found == key) {
                continue;
            }
            let name = match self.scale_already_named(key) {
                Some(name) => name,
                None => {
                    let name = unique_name(&default_scale_name(key), &taken);
                    taken.push(name.clone());
                    added.push((
                        name.clone(),
                        Data::map_of(vec![
                            (file_format::ScaleWords::ROOT, text(&key.root)),
                            (file_format::ScaleWords::TYPE, text(&key.kind)),
                        ]),
                    ));
                    name
                }
            };
            names.push((key.clone(), name));
        }
        let per_scene = self
            .cut
            .scenes
            .iter()
            .map(|scene| lookup(&names, &scene.key).cloned().unwrap_or_default())
            .collect();
        (added, per_scene)
    }

    fn scale_already_named(&self, key: &MusicalKey) -> Option<String> {
        for (name, item) in self.setlist.items(SetSectionWords::SCALES) {
            let Item::Scale(scale) = item else { continue };
            if scale.get(&ROOT) == key.root
                && scale.get(&KIND) == key.kind
                && is_default_scale_name(name, key)
            {
                return Some(name.clone());
            }
        }
        None
    }

    fn song_microseconds(&self) -> i64 {
        let tempos: Vec<i64> = self.cut.scenes.iter().map(|scene| scene.tempo).collect();
        let lowest = *tempos.iter().min().unwrap_or(&midi_file::STARTING_TEMPO);
        tempos[0].min(lowest * i128::from(MAX_TEMPO_PERCENT) as i64 / PERCENT as i64)
    }

    /// A scene's data, the scene standing at a place among the song's: its name, its repeats, its scale and tempo
    /// where they differ from the song's, and its clips by track.
    fn scene_data(&self, place: usize, scene: &CutScene, names: &SongNames<'_>) -> Data {
        let (song_scale, scale_name) = (&names.scene_scales[0], &names.scene_scales[place]);
        let mut data =
            vec![(FileLayout::ID, id_of(place)), (fill::NAME, text(&self.bars_named(scene)))];
        if scene.repeat > 1 {
            data.push((file_format::SceneWords::REPEAT, Data::whole(scene.repeat)));
        }
        if scale_name != song_scale {
            data.push((file_format::SongWords::SCALE, text(scale_name)));
        }
        let percent = tempo_percent_of(scene.tempo, self.song_microseconds());
        if percent != Data::Whole(PERCENT) {
            data.push((file_format::SongWords::TEMPO, percent));
        }
        Data::map_of(data)
    }

    fn bars_named(&self, scene: &CutScene) -> String {
        let start = self.step_size * Rational::whole(scene.start as i128);
        let last = self.step_size
            * Rational::whole((scene.start + (scene.end - scene.start) * scene.repeat - 1) as i128);
        let (first_bar, last_bar) = (self.bar_number(start), self.bar_number(last));
        if first_bar == last_bar {
            named(
                importing::MSG_IMPORTED_SCENE_BAR,
                &[(fill::FIRST, (first_bar).to_string().into())],
            )
        } else {
            named(
                importing::MSG_IMPORTED_SCENE_BARS,
                &[
                    (fill::FIRST, (first_bar).to_string().into()),
                    (fill::LAST, (last_bar).to_string().into()),
                ],
            )
        }
    }

    fn bar_number(&self, time: Rational) -> usize {
        self.bars[..self.bars.len() - 1].iter().filter(|line| **line <= time).count()
    }
}

/// A set with an imported song added, its scales and patterns first, since the song names them, and every
/// pattern of no group that the song plays put in the group of the first track that plays it; or why the set refuses it.
pub fn add_imported(setlist: &Setlist, imported: &ImportedSong) -> Result<Setlist, ImportError> {
    let mut data = setlist.to_data();
    let added = [
        (SetSectionWords::SCALES, &imported.scales),
        (SetSectionWords::PATTERNS, &imported.patterns),
    ];
    for (section, items) in added {
        let mut held = match data.get(section) {
            Some(Data::Map(pairs)) => pairs.clone(),
            _ => Vec::new(),
        };
        held.extend(items.iter().map(|(name, item)| (text(name), item.clone())));
        data.set(section, Data::Map(held));
    }
    let mut songs = match data.get(SetSectionWords::SONGS) {
        Some(Data::Map(pairs)) => pairs.clone(),
        _ => Vec::new(),
    };
    songs.push((text(&imported.name), imported.song.clone()));
    data.set(SetSectionWords::SONGS, Data::Map(songs));
    let read = Setlist::from_data(&data)?;
    let groups = track_groups(&read, &imported.name);
    if groups.is_empty() {
        return Ok(read);
    }
    if let Some(Data::Map(patterns)) = data.get(SetSectionWords::PATTERNS).cloned() {
        let grouped = patterns
            .into_iter()
            .map(|(name, mut pattern)| {
                let group =
                    name.as_str().and_then(|name| groups.iter().find(|(found, _)| found == name));
                if let Some((_, track)) = group {
                    pattern.set(PatternWords::GROUP, text(track));
                }
                (name, pattern)
            })
            .collect();
        data.set(SetSectionWords::PATTERNS, Data::Map(grouped));
    }
    Ok(Setlist::from_data(&data)?)
}

/// Every pattern of no group a song plays, with the first track that plays it, scene by scene in the song's track order.
fn track_groups(setlist: &Setlist, song_name: &str) -> Vec<(String, String)> {
    let mut groups: Vec<(String, String)> = Vec::new();
    let Some(song) = setlist.song(song_name) else {
        return groups;
    };
    for scene in song.scenes() {
        for track in song.tracks() {
            let Some(clip) = scene.clip_slot(track.id()) else {
                continue;
            };
            let mut names = clip.pattern_names();
            names.retain(|name| is_ungrouped(setlist, name));
            for name in names {
                put_first(&mut groups, name, track.name());
            }
        }
    }
    groups
}

/// Whether a pattern of the set is in no group.
fn is_ungrouped(setlist: &Setlist, name: &str) -> bool {
    setlist.pattern(name).is_some_and(|pattern| pattern.own(&GROUP).is_none())
}
