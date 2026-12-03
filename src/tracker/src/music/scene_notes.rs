// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Collects the notes, tempo, scale and groove that Scene View shows for a scene.

use llamatron_engine::realizer::tempo::{ramps_tempo, tempo_in};
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::defaults::DEFAULT_GROOVE;
use llamatron_names::file_format::{SceneSetting, SongSetting, TrackSetting, STATEMENT_OF_ROW};
use llamatron_names::{file_format, fill};
use llamatron_strings::fill::shortest_float;
use llamatron_strings::{marks, named};

use crate::music::chord_text::ChordScale;
use crate::music::patterns::scale_root;

/// Times are in whole notes from the scene's start. A note is marked if its clip reads the draws.
#[derive(Clone, Debug)]
pub struct SceneNote {
    pub track: usize,
    pub start: Rational,
    pub end: Rational,
    pub pitch: i64,
    pub drum: bool,
    pub marked: bool,
}

pub struct SceneNotes {
    pub names: Vec<String>,
    pub notes: Vec<SceneNote>,
    pub tracks_reading_draws: Vec<usize>,
    pub length: Rational,
    pub beat: Rational,
    pub bar: Rational,
}

const SHAPES_SETTINGS: [&str; 8] = [
    SceneSetting::DENSITY_START,
    SceneSetting::DENSITY_END,
    SceneSetting::DENSITY_OVER,
    SceneSetting::DENSITY_THEN,
    SceneSetting::ARTICULATE_START,
    SceneSetting::ARTICULATE_END,
    SceneSetting::ARTICULATE_OVER,
    SceneSetting::ARTICULATE_THEN,
];

fn remove_settings(item: &mut Data, names: &[&str]) {
    for name in names {
        item.remove(name);
    }
}

fn remove_from_clips(scene: &mut Data) {
    let Some(Data::Map(clips)) = scene.get(file_format::Section::TRACKS).cloned() else {
        return;
    };
    let clips = clips
        .into_iter()
        .map(|(track, mut clip)| {
            remove_settings(&mut clip, &[file_format::Section::CHAINS]);
            remove_settings(&mut clip, &SHAPES_SETTINGS);
            (track, clip)
        })
        .collect();
    scene.set(file_format::Section::TRACKS, Data::Map(clips));
}

fn remove_processing(set: &Data) -> Data {
    let mut set = set.clone();
    if let Some(Data::Map(patterns)) = set.get(file_format::Section::PATTERNS).cloned() {
        let mut changed = Vec::new();
        for (name, mut pattern) in patterns {
            remove_settings(&mut pattern, &[file_format::Row::PROBABILITY]);
            let statements: Vec<&str> = STATEMENT_OF_ROW.iter().map(|(row, _)| *row).collect();
            remove_settings(&mut pattern, &statements);
            changed.push((name, pattern));
        }
        set.set(file_format::Section::PATTERNS, Data::Map(changed));
    }
    if let Some(Data::Map(songs)) = set.get(file_format::Section::SONGS).cloned() {
        let mut changed = Vec::new();
        for (name, mut song) in songs {
            remove_settings(&mut song, &[SongSetting::GROOVE]);
            if let Some(Data::Map(tracks)) = song.get(file_format::Section::TRACKS).cloned() {
                let tracks = tracks
                    .into_iter()
                    .map(|(track_name, mut track)| {
                        remove_settings(&mut track, &[TrackSetting::CHAINS, TrackSetting::GROOVE]);
                        (track_name, track)
                    })
                    .collect();
                song.set(file_format::Section::TRACKS, Data::Map(tracks));
            }
            if let Some(Data::List(scenes)) = song.get(file_format::Section::SCENES).cloned() {
                let scenes = scenes
                    .into_iter()
                    .map(|mut scene| {
                        remove_settings(&mut scene, &[SceneSetting::CHAINS, SceneSetting::GROOVE]);
                        remove_settings(&mut scene, &SHAPES_SETTINGS);
                        remove_from_clips(&mut scene);
                        scene
                    })
                    .collect();
                song.set(file_format::Section::SCENES, Data::List(scenes));
            }
            changed.push((name, song));
        }
        set.set(file_format::Section::SONGS, Data::Map(changed));
    }
    set
}

fn tracks_reading_draws(setlist: &Setlist, song: &Song, index: usize) -> Vec<String> {
    let Some(scene) = song.scenes().get(index) else {
        return Vec::new();
    };
    song.track_names()
        .into_iter()
        .filter(|name| {
            scene.clip_slot(name).is_some_and(|clip| {
                setlist
                    .pattern(&clip.first_pattern_name())
                    .is_some_and(|pattern| {
                        STATEMENT_OF_ROW.iter().any(|(row, _)| {
                            pattern
                                .row(row)
                                .is_some_and(|steps| steps.iter().any(|step| !step.is_null()))
                        })
                    })
            })
        })
        .map(str::to_string)
        .collect()
}

/// With `written`, the notes come from the patterns alone. Otherwise they are as played. Random
/// parts differ on each call unless there is a seed.
pub fn scene_notes(
    setlist: &Setlist,
    song_name: &str,
    index: usize,
    written: bool,
    seed: Option<i64>,
) -> Result<SceneNotes, String> {
    let unprocessed_set;
    let rendered_set = if written {
        unprocessed_set = Setlist::from_data(&remove_processing(&setlist.to_data()))
            .map_err(|problem| problem.message)?;
        &unprocessed_set
    } else {
        setlist
    };
    let song = rendered_set
        .song(song_name)
        .ok_or_else(|| song_name.to_string())?;
    let realizer = SongRealizer::new(rendered_set, song, seed).looping_scenes_go_round();
    let grid = realizer
        .render()
        .map_err(|problem| format!("{problem:?}"))?;
    let mut starts = Vec::new();
    let mut time = Rational::ZERO;
    for row in &grid.rows {
        starts.push(time);
        let mut longest = Rational::ZERO;
        for (_, clip) in &row.clips {
            longest = longest.max(
                clip.total_length()
                    .map_err(|problem| format!("{problem:?}"))?,
            );
        }
        time = time + longest;
    }
    let row_indexes = realizer.rows_of_scene(index);
    let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
    let marked = tracks_reading_draws(setlist, song, index);
    let origin = row_indexes
        .first()
        .map_or(Rational::ZERO, |row_index| starts[*row_index]);
    let mut notes = Vec::new();
    let mut end = origin;
    for row_index in &row_indexes {
        let row = &grid.rows[*row_index];
        let mut longest = Rational::ZERO;
        for (_, clip) in &row.clips {
            longest = longest.max(
                clip.total_length()
                    .map_err(|problem| format!("{problem:?}"))?,
            );
        }
        for column in &grid.columns {
            let track = &column.name;
            let Some((_, clip)) = row.clips.iter().find(|(name, _)| name == track) else {
                continue;
            };
            let Some(track_index) = names.iter().position(|name| name == track) else {
                continue;
            };
            let drum = column.drum;
            let (events, _) = timed_events(clip, clip.scale.as_ref())
                .map_err(|problem| format!("{problem:?}"))?;
            for event in events {
                notes.push(SceneNote {
                    track: track_index,
                    start: starts[*row_index] - origin + event.start,
                    end: starts[*row_index] - origin + event.end,
                    pitch: event.midi_number,
                    drum,
                    marked: marked.contains(track),
                });
            }
        }
        end = end.max(starts[*row_index] + longest);
    }
    let signature = song.time_signature();
    Ok(SceneNotes {
        tracks_reading_draws: marked
            .iter()
            .filter_map(|name| names.iter().position(|each| each == name))
            .collect(),
        names,
        notes,
        length: end - origin,
        beat: signature.beat_length(),
        bar: signature.bar_length(),
    })
}

pub struct Effective {
    pub tempo: String,
    pub tempo_source: &'static str,
    pub scale: Option<String>,
    pub scale_source: &'static str,
    pub groove: String,
    pub groove_source: &'static str,
    pub clip_scales: Vec<(String, String)>,
}

fn tempo_text(tempo: Rational) -> String {
    if tempo.denominator() == 1 {
        tempo.numerator().to_string()
    } else {
        shortest_float(tempo.to_float())
    }
}

pub fn effective_values(song: &Song, index: usize) -> Option<Effective> {
    let scene = song.scenes().get(index)?;
    let written = |name: &str| scene.stored_value(name).filter(|value| !value.is_null());
    let mut tempo = tempo_text(tempo_in(scene, song));
    let mut tempo_source = if written(SceneSetting::TEMPO).is_some() {
        marks::MSG_SCENE_VIEW_FROM_SCENE
    } else {
        marks::MSG_SCENE_VIEW_FROM_SONG
    };
    if ramps_tempo(scene, song) {
        tempo = named(
            marks::MSG_SCENE_VIEW_TEMPO_RAMPS,
            &[(fill::TEMPO, tempo.as_str().into())],
        );
        tempo_source = marks::MSG_SCENE_VIEW_FROM_SCENE;
    }
    let own_scale = written(SceneSetting::SCALE)
        .and_then(Data::as_str)
        .map(str::to_string);
    let scale = own_scale.clone().or_else(|| song.scale_name());
    let scale_source = if own_scale.is_some() {
        marks::MSG_SCENE_VIEW_FROM_SCENE
    } else {
        marks::MSG_SCENE_VIEW_FROM_SONG
    };
    let (groove, groove_source) = match written(SceneSetting::GROOVE) {
        None => (
            song.stored_value(SongSetting::GROOVE)
                .and_then(Data::as_str)
                .unwrap_or(DEFAULT_GROOVE)
                .to_string(),
            marks::MSG_SCENE_VIEW_FROM_SONG,
        ),
        Some(Data::Bool(false)) => (
            marks::MSG_SCENE_VIEW_NO_GROOVE.to_string(),
            marks::MSG_SCENE_VIEW_FROM_SCENE,
        ),
        Some(choice) => (
            choice.as_str().unwrap_or_default().to_string(),
            marks::MSG_SCENE_VIEW_FROM_SCENE,
        ),
    };
    let mut clip_scales = Vec::new();
    for name in song.track_names() {
        if let Some(clip_scale) = scene
            .clip_slot(name)
            .and_then(|clip| clip.stored_value(SongSetting::SCALE))
            .and_then(Data::as_str)
        {
            if Some(clip_scale.to_string()) != scale {
                clip_scales.push((name.to_string(), clip_scale.to_string()));
            }
        }
    }
    Some(Effective {
        tempo,
        tempo_source,
        scale,
        scale_source,
        groove,
        groove_source,
        clip_scales,
    })
}

pub fn chord_scale(setlist: &Setlist, name: &str) -> Option<ChordScale> {
    match setlist.named_scale(name) {
        Some(scale) => ChordScale::new(&scale_root(setlist, name), scale.kind().as_str()?),
        _ => None,
    }
}
