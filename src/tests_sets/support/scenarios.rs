// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scenario's pattern built step by step, the song that plays it, a generator of its clip, a groove the song
//! plays with, and that song as the tests hear it: played into clips with the tests' seed, the clip a track plays in
//! its first scene, the chords a clip sounds, a MIDI device it plays through, a player of the song, and the notes that
//! the player sends.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::add_device_of_port;
use llamatron_document::Document;
use llamatron_engine::clip::FinishedClip;
use llamatron_engine::generators::parts::parts_of;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::{SongRealizer, TEST_SEED};
use llamatron_math::Rational;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::{
    ChordQualityWords, PatternRowWords, SetSectionWords,
};
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::{GeneratorSettings, GeneratorSettingsContext};
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{Instrument, DEVICE};
use llamatron_model::objects::pattern::{Pattern, WORDS};
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::player::{Player, Sender};
use llamatron_playback::realtime::score::PlayableSong;
use llamatron_playback::realtime::timeline::{ClipTag, TimelineEvent, TrackOutput};
use llamatron_playback::realtime::transport::routes;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::{read_set, test_names, track_id};

/// What a clip sounds: each note or chord's start, and its MIDI numbers, lowest first.
pub type HeardChord = (Rational, Vec<i64>);

/// The length of each step of a scenario's pattern, a quarter note.
pub const STEP_SIZE: (i128, i128) = (1, 4);

/// A pattern whose steps each play their degree, or nothing, and which says some Words.
pub fn pattern_of(degrees: &[Option<i64>], words: &[&str]) -> Pattern {
    let step_size = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let mut pattern = Pattern::blank(degrees.len() as i64, None, TrackType::Normal, step_size)
        .expect("a pattern");
    for (step, degree) in degrees.iter().enumerate() {
        if let Some(degree) = degree {
            pattern
                .set_value(PatternRowWords::DEGREE, step, Some(Data::whole(*degree)))
                .expect("the degree");
        }
    }
    let lines: Vec<String> = words.iter().map(|line| line.to_string()).collect();
    pattern.set(&WORDS, Some(lines)).expect("the words");
    pattern
}

/// A song in C major whose one track, the lead, of a kind and on an instrument, plays a pattern once in its one scene.
pub fn song_of_pattern(pattern: Pattern, kind: TrackType, instrument: Instrument) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    set.add_item(SetSectionWords::PATTERNS, test_names::LEAD, Item::Pattern(pattern))
        .expect("the pattern");
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::SCALE, Some(test_names::C_MAJOR.to_string())).expect("the scale just added");
    song.add_track(&NewTrack { name: test_names::LEAD, place: None, kind }, instrument);
    let lead = track_id(song, test_names::LEAD);
    song.add_scene(0, test_names::ONE);
    song.replace_or_add_clip(0, lead, played_once(test_names::LEAD));
    set.check_references().expect("the song reads");
    set
}

/// A clip playing a pattern once.
pub fn played_once(pattern: &str) -> ClipSlot {
    let mut clip = ClipSlot::playing(pattern).expect("a clip plays a pattern");
    clip.set_repeat(Some(1)).expect("played once");
    clip
}

/// Add a normal track to the scenario's song that plays a pattern once in its first scene, and give its id.
pub fn add_playing_track(set: &mut Setlist, name: &'static str, pattern: Pattern) -> TrackId {
    set.add_item(SetSectionWords::PATTERNS, name, Item::Pattern(pattern)).expect("the pattern");
    let song = set.song_mut(spec::SONG).expect("the song");
    let instrument = Instrument::general_midi(None).expect("an instrument");
    song.add_track(&NewTrack { name, place: None, kind: TrackType::Normal }, instrument);
    let track = track_id(song, name);
    song.replace_or_add_clip(0, track, played_once(name));
    set.check_references().expect("the song reads");
    track
}

/// A generator's settings with each switch that its tab shows turned on.
pub fn switched_on(mut settings: GeneratorSettings) -> GeneratorSettings {
    let layout = settings.layout().expect("a kind of generator");
    let around = GeneratorSettingsContext::new(None);
    for tab in layout.tab_placements() {
        let in_headings = tab.columns().filter_map(|column| column.switch);
        for switch in tab.switch.into_iter().chain(in_headings) {
            let entry = layout.setting(switch.id());
            if entry.is_some_and(|entry| entry.is_visible(&settings, &around)) {
                settings.set(switch, Some(true)).expect("switched on");
            }
        }
    }
    settings
}

/// Puts a generator of a kind, switched on, in a track's clip in the first scene of the scenario's song, with its
/// settings.
pub fn add_generator_to_clip(
    set: &mut Setlist,
    track: &str,
    kind: &str,
    settings: GeneratorSettings,
) {
    let settings = switched_on(settings);
    let song = set.song_mut(spec::SONG).expect("the song");
    let track = track_id(song, track);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(track)).expect("the clip");
    clip.set_built_in(kind, Some(&settings)).expect("the generator");
    set.check_references().expect("the song reads");
}

/// A groove of quarter-note cells moving every second quarter later by half a quarter, and its name.
const SWING_CELLS: [i64; 2] = [0, 50];
pub const SWING: &str = "quarter swing";

/// The set with its song playing the swing groove.
pub fn swung(mut set: Setlist) -> Setlist {
    let quarter = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let groove = Groove::of_cells(&SWING_CELLS, quarter).expect("the groove");
    set.add_item(SetSectionWords::GROOVES, SWING, Item::Groove(groove)).expect("the groove");
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::GROOVE, Some(SWING.to_string())).expect("the groove just added");
    set
}

/// Where a track that plays a MIDI device sends its events.
pub fn midi_device() -> TrackOutput {
    TrackOutput::new("a device".to_string(), 0)
}

/// The scenario's song played into clips with the tests' seed.
pub fn rendered(set: &Setlist) -> ExportedSong {
    rendered_from(set, TEST_SEED)
}

/// The scenario's song played into clips with a seed.
pub fn rendered_from(set: &Setlist, seed: i64) -> ExportedSong {
    let song = set.song(spec::SONG).expect("the scenario's song");
    SongRealizer::new(set, song, Some(seed)).render().expect("the scenario renders")
}

/// The clip a track plays in the first scene of the scenario's song, played with the tests' seed.
pub fn first_clip(set: &Setlist, track: &str) -> FinishedClip {
    let song = set.song(spec::SONG).expect("the scenario's song");
    let grid = rendered(set);
    grid.rows[0].clip_of(track_id(song, track)).expect("the track's clip").clone()
}

/// The chords a clip sounds: each note part's start and its pitches, lowest first.
pub fn heard_chords(clip: &FinishedClip) -> Vec<HeardChord> {
    let sounds = clip.resolved_sounds().expect("the clip's sounds");
    let mut heard = Vec::new();
    for part in parts_of(&sounds).iter().filter(|part| part.is_note()) {
        let mut pitches: Vec<i64> = part.notes().iter().map(|note| note.midi).collect();
        pitches.sort();
        heard.push((part.start, pitches));
    }
    heard
}

/// A note as playback sends it: its pitch, its velocity and its marks.
pub type SentNote = (i64, i64, NoteMarks);

/// A sender that records the notes it is handed.
#[derive(Default)]
pub struct NoteRecorder {
    pub notes: Vec<SentNote>,
}

impl Sender for NoteRecorder {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        let struck =
            events.iter().filter(|event| event.kind == i64::from(NOTE_ON) && event.value > 0);
        self.notes.extend(struck.map(|event| (event.number, event.value, event.details.marks)));
    }

    fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

    fn stop_tag(&mut self, _tag: &ClipTag) {}

    fn stop_all(&mut self) {}
}

/// A player of a scenario's song, read from its file, sending straight away.
pub fn scenario_player(file: &str) -> Player {
    player_of(read_set(file))
}

/// A player of a set's song, sending straight away, each MIDI device its tracks play set up on the computer.
pub fn player_of(set: Setlist) -> Player {
    let mut document = Document::new(set, None);
    let tracks: Vec<TrackId> = document.song().tracks().iter().map(|track| track.id()).collect();
    let played = |track: &TrackId| document.song().track_instrument(*track)?.own(&DEVICE);
    let devices: BTreeSet<String> = tracks.iter().filter_map(played).collect();
    for device in devices {
        add_device_of_port(&mut document, &device);
    }
    let score =
        PlayableSong::new(document.setlist(), document.song(), &routes(&document), Some(TEST_SEED));
    let no_lead = 0.0;
    Player::new(score.expect("the song renders"), no_lead)
}
