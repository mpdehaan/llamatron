// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Collects the notes, tempo, scale and groove that Scene View shows for a scene.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    FileLayout, SceneWords, SongWords, TrackWords, STATEMENT_OF_ROW,
};
use llamatron_model::objects::groove::choice::GrooveChoice;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::setlist::shown::exact_text;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::{clip, scene};
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named};

use crate::realizer::tempo::{ramps_tempo, tempo_in};
use crate::realizer::SongRealizer;
use crate::timing::timed_events;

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
    SceneWords::DENSITY_START,
    SceneWords::DENSITY_END,
    SceneWords::DENSITY_OVER,
    SceneWords::DENSITY_THEN,
    SceneWords::ARTICULATE_START,
    SceneWords::ARTICULATE_END,
    SceneWords::ARTICULATE_OVER,
    SceneWords::ARTICULATE_THEN,
];

fn remove_settings(item: &mut Data, names: &[&str]) {
    for name in names {
        item.remove(name);
    }
}

/// A song's clips without their generators and shapes, each entry its scene's id, its track's id, then the clip.
fn remove_from_clips(song: &mut Data) {
    let Some(Data::List(clips)) = song.get(FileLayout::CLIPS).cloned() else {
        return;
    };
    let clips = clips
        .into_iter()
        .map(|mut entry| {
            if let Data::List(parts) = &mut entry {
                if let Some(clip) = parts.last_mut() {
                    remove_settings(clip, &[SceneWords::CHAINS]);
                    remove_settings(clip, &SHAPES_SETTINGS);
                }
            }
            entry
        })
        .collect();
    song.set(FileLayout::CLIPS, Data::List(clips));
}

fn remove_processing(set: &Data) -> Data {
    let mut set = set.clone();
    if let Some(Data::Map(patterns)) = set.get(file_format::SetSectionWords::PATTERNS).cloned() {
        let mut changed = Vec::new();
        for (name, mut pattern) in patterns {
            remove_settings(&mut pattern, &[file_format::PatternRowWords::PROBABILITY]);
            let statements: Vec<&str> = STATEMENT_OF_ROW.iter().map(|(row, _)| *row).collect();
            remove_settings(&mut pattern, &statements);
            changed.push((name, pattern));
        }
        set.set(file_format::SetSectionWords::PATTERNS, Data::Map(changed));
    }
    if let Some(Data::Map(songs)) = set.get(file_format::SetSectionWords::SONGS).cloned() {
        let mut changed = Vec::new();
        for (name, mut song) in songs {
            remove_settings(&mut song, &[SongWords::GROOVE]);
            if let Some(Data::List(tracks)) =
                song.get(file_format::SetSectionWords::TRACKS).cloned()
            {
                let tracks = tracks
                    .into_iter()
                    .map(|mut track| {
                        remove_settings(&mut track, &[TrackWords::CHAINS, TrackWords::GROOVE]);
                        track
                    })
                    .collect();
                song.set(file_format::SetSectionWords::TRACKS, Data::List(tracks));
            }
            remove_from_clips(&mut song);
            if let Some(Data::List(scenes)) =
                song.get(file_format::SetSectionWords::SCENES).cloned()
            {
                let scenes = scenes
                    .into_iter()
                    .map(|mut scene| {
                        remove_settings(&mut scene, &[SceneWords::CHAINS, SceneWords::GROOVE]);
                        remove_settings(&mut scene, &SHAPES_SETTINGS);
                        scene
                    })
                    .collect();
                song.set(file_format::SetSectionWords::SCENES, Data::List(scenes));
            }
            changed.push((name, song));
        }
        set.set(file_format::SetSectionWords::SONGS, Data::Map(changed));
    }
    set
}

fn tracks_reading_draws(setlist: &Setlist, song: &Song, index: usize) -> Vec<TrackId> {
    let Some(scene) = song.scenes().get(index) else {
        return Vec::new();
    };
    song.track_ids()
        .into_iter()
        .filter(|track| {
            scene.clip_slot(*track).is_some_and(|clip| {
                setlist.pattern(&clip.first_pattern_name()).is_some_and(|pattern| {
                    STATEMENT_OF_ROW.iter().any(|(row, _)| {
                        pattern
                            .row(row)
                            .is_some_and(|steps| steps.iter().any(|step| !step.is_null()))
                    })
                })
            })
        })
        .collect()
}

/// Which scene's notes are asked for: the song, the scene's index, whether the notes come from the patterns alone or
/// are as played, and the seed of the random parts, which differ on each call without one.
#[derive(Clone, Copy)]
pub struct SceneNotesRequest<'a> {
    pub song_name: &'a str,
    pub index: usize,
    pub written: bool,
    pub seed: Option<i64>,
}

/// The notes of a scene of a set, as a request asks for them.
pub fn scene_notes(
    setlist: &Setlist,
    request: SceneNotesRequest<'_>,
) -> Result<SceneNotes, String> {
    let SceneNotesRequest { song_name, index, written, seed } = request;
    let unprocessed_set;
    let rendered_set = if written {
        unprocessed_set = Setlist::from_data(&remove_processing(&setlist.to_data()))
            .map_err(|problem| problem.message)?;
        &unprocessed_set
    } else {
        setlist
    };
    let song = rendered_set.song(song_name).ok_or_else(|| song_name.to_string())?;
    let realizer = SongRealizer::new(rendered_set, song, seed).looping_scenes_go_round();
    let grid = realizer.render().map_err(|problem| format!("{problem:?}"))?;
    let mut starts = Vec::new();
    let mut time = Rational::ZERO;
    for row in &grid.rows {
        starts.push(time);
        let mut longest = Rational::ZERO;
        for (_, clip) in &row.clips {
            longest = longest.max(clip.total_length().map_err(|problem| format!("{problem:?}"))?);
        }
        time = time + longest;
    }
    let row_indexes = realizer.rows_of_scene(index);
    let tracks = song.track_ids();
    let marked = tracks_reading_draws(setlist, song, index);
    let origin = row_indexes.first().map_or(Rational::ZERO, |row_index| starts[*row_index]);
    let mut notes = Vec::new();
    let mut end = origin;
    for row_index in &row_indexes {
        let row = &grid.rows[*row_index];
        let mut longest = Rational::ZERO;
        for (_, clip) in &row.clips {
            longest = longest.max(clip.total_length().map_err(|problem| format!("{problem:?}"))?);
        }
        for column in &grid.columns {
            let track = column.id;
            let Some((_, clip)) = row.clips.iter().find(|(each, _)| *each == track) else {
                continue;
            };
            let Some(track_index) = tracks.iter().position(|each| *each == track) else {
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
                    marked: marked.contains(&track),
                });
            }
        }
        end = end.max(starts[*row_index] + longest);
    }
    let signature = song.get(&song::TIME_SIGNATURE);
    Ok(SceneNotes {
        tracks_reading_draws: marked
            .iter()
            .filter_map(|track| tracks.iter().position(|each| each == track))
            .collect(),
        names: tracks.into_iter().map(|track| song.track_name(track)).collect(),
        notes,
        length: end - origin,
        beat: signature.beat_length(),
        bar: signature.bar_length(),
    })
}

pub struct SceneInEffect {
    pub tempo: String,
    pub tempo_source: &'static str,
    pub scale: Option<String>,
    pub scale_source: &'static str,
    pub groove: String,
    pub groove_source: &'static str,
    pub clip_scales: Vec<(String, String)>,
}

pub fn effective_values(song: &Song, index: usize) -> Option<SceneInEffect> {
    let scene = song.scenes().get(index)?;
    let mut tempo = exact_text(tempo_in(scene, song));
    let mut tempo_source = if scene.own(&scene::TEMPO).is_some() {
        marks::MSG_SCENE_VIEW_FROM_SCENE
    } else {
        marks::MSG_SCENE_VIEW_FROM_SONG
    };
    if ramps_tempo(scene, song) {
        tempo = named(marks::MSG_SCENE_VIEW_TEMPO_RAMPS, &[(fill::TEMPO, tempo.as_str().into())]);
        tempo_source = marks::MSG_SCENE_VIEW_FROM_SCENE;
    }
    let own_scale = scene.own(&scene::SCALE);
    let scale = own_scale.clone().or_else(|| song.own(&song::SCALE));
    let scale_source = if own_scale.is_some() {
        marks::MSG_SCENE_VIEW_FROM_SCENE
    } else {
        marks::MSG_SCENE_VIEW_FROM_SONG
    };
    let (groove, groove_source) = match scene.own(&scene::GROOVE) {
        None => (song.get(&song::GROOVE), marks::MSG_SCENE_VIEW_FROM_SONG),
        Some(GrooveChoice::Without) => {
            (marks::MSG_SCENE_VIEW_NO_GROOVE.to_string(), marks::MSG_SCENE_VIEW_FROM_SCENE)
        }
        Some(GrooveChoice::Named(name)) => (name, marks::MSG_SCENE_VIEW_FROM_SCENE),
    };
    let mut clip_scales = Vec::new();
    for track in song.track_ids() {
        if let Some(clip_scale) = scene.clip_slot(track).and_then(|clip| clip.own(&clip::SCALE)) {
            if scale.as_deref() != Some(clip_scale.as_str()) {
                clip_scales.push((song.track_name(track), clip_scale));
            }
        }
    }
    Some(SceneInEffect {
        tempo,
        tempo_source,
        scale,
        scale_source,
        groove,
        groove_source,
        clip_scales,
    })
}
