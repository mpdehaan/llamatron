// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a line for each drum of each scene of a set's song: what plays, how hard and what sets that, and how far its
//! hits stand over the rest of the band. Tabs part the columns, so that a table or a sort can take them.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::clip::PATTERNS;
use llamatron_model::objects::pattern::kit_hits::HitVelocity;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track::{Track, DEFAULT_VELOCITY, VELOCITY};
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::drums::{drum_name, DrumHits};
use super::levels::{SongLevels, TrackLevels};
use super::text::{MSG_FROM_PATTERN, MSG_FROM_SONG, MSG_FROM_TRACK_DEFAULT, MSG_FROM_WITH_PERCENT};

/// A track's Velocity, in percent, that leaves what its patterns write as it is.
const AS_WRITTEN: i64 = 100;
pub(super) const BETWEEN_COLUMNS: &str = "\t";

/// The lines of a set's song.
pub(super) fn drum_rows(file: &str, document: &Document, levels: &SongLevels) -> Vec<String> {
    let mut rows = Vec::new();
    for track in &levels.tracks {
        for hits in &track.hits {
            let source = velocity_source(
                document,
                &track.name,
                &levels.scenes[hits.scene],
                &hits.drum,
            );
            let place = format!("{file}{BETWEEN_COLUMNS}{}", scene_name(levels, hits.scene));
            rows.push(row(&place, (track, &source), hits, levels));
        }
    }
    rows
}

/// A scene's number and its name.
fn scene_name(levels: &SongLevels, scene: usize) -> String {
    format!("{} {}", scene + 1, levels.scenes[scene])
        .trim()
        .to_string()
}

fn row(
    place: &str,
    (track, source): (&TrackLevels, &str),
    hits: &DrumHits,
    levels: &SongLevels,
) -> String {
    let over_the_scene = hits.level.whole - levels.band[hits.scene].unguarded.whole;
    let numbers = [
        over_the_scene,
        hits.over_the_rest.whole,
        hits.over_the_rest.presence,
        hits.level.whole,
        hits.level.presence,
    ];
    let columns = [
        place.to_string(),
        track.name.clone(),
        hits.drum.clone(),
        hits.count.to_string(),
        hits.velocity.to_string(),
        source.to_string(),
    ];
    let numbers = numbers.iter().map(|number| format!("{number:.1}"));
    columns
        .into_iter()
        .chain(numbers)
        .collect::<Vec<_>>()
        .join(BETWEEN_COLUMNS)
}

/// What sets how hard a track plays a drum in a scene: the pattern, the track or the song, with the track's Velocity
/// where it is not at 100 percent.
fn velocity_source(document: &Document, name: &str, scene: &str, drum: &str) -> String {
    let song = document.song();
    let is_named = |track: &&Track| song.track_name(track.id()) == name;
    let Some(track) = song.tracks().iter().find(is_named) else {
        return String::new();
    };
    let patterns = patterns_in(document, track, scene);
    let writes_velocity = |pattern: &&Pattern| writes_velocity_of(pattern, drum);
    let source = match track.own(&DEFAULT_VELOCITY) {
        _ if patterns.iter().any(writes_velocity) => MSG_FROM_PATTERN,
        Some(_) => MSG_FROM_TRACK_DEFAULT,
        None => MSG_FROM_SONG,
    };
    with_percent(source, track)
}

/// The patterns a track plays in the scenes shown by a name.
fn patterns_in<'d>(document: &'d Document, track: &Track, scene: &str) -> Vec<&'d Pattern> {
    let song = document.song();
    let mut names = Vec::new();
    for (index, played) in song.scenes().iter().enumerate() {
        if song.scene_name(index) == scene {
            let slot = played.clip_slot(track.id());
            names.extend(slot.into_iter().flat_map(|slot| slot.get(&PATTERNS)));
        }
    }
    let pattern = |name: &_| document.setlist().pattern(AsRef::as_ref(name));
    names.iter().filter_map(pattern).collect()
}

fn with_percent(source: &str, track: &Track) -> String {
    let percent = track.get(&VELOCITY);
    if percent == AS_WRITTEN {
        return source.to_string();
    }
    let track = [(fill::PERCENT, percent.into()), (fill::WHAT, source.into())];
    named(MSG_FROM_WITH_PERCENT, &track)
}

/// Whether a pattern writes the velocity of some hit of a drum: a kit's pattern by the drum, another's by its steps.
fn writes_velocity_of(pattern: &Pattern, drum: &str) -> bool {
    let velocities = pattern.row(PatternRowWords::VELOCITY);
    velocities.is_some_and(|steps| steps.iter().any(|step| !step.is_null()))
        || (0..pattern.step_count() as usize)
            .flat_map(|step| pattern.hits().on_step(step))
            .any(|(sound, hit)| {
                drum_name(sound) == drum && matches!(hit.velocity, HitVelocity::Own(_))
            })
}
