// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The edit walks: the edits the pages make to a set, its sections, scenes, songs and patterns, and their results.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::units::MAJOR_THIRD;
use llamatron_math::constants::units::HALVES;
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NOTE_ROWS, PITCH_ROWS};
use llamatron_model::file::data::json::json;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::pattern::{DIRECTION, GROUP};
use llamatron_model::schema::validation::InvalidValue;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_tracker::keys::constants::keys;
use llamatron_tracker::screen::constants::styles;

use super::{ADDED_STEPS, EDITED_DEGREE, EDITED_VELOCITY};
use crate::constants::{commands, edits};

/// What the note munges of the pattern_edits step are given, as the recorded answers hold them: the step length long notes
/// are divided by, how often a step is cleared, and the scale and default octave a melody is inverted in.
const DIVIDED_STEP_PARTS: i128 = 16;
const EVERY_OTHER: i64 = 2;
const INVERTED_SCALE: i64 = 7;
const INVERTED_OCTAVE: i64 = 3;
/// The octave a step's chord tones are worked out in, as a step with none takes the default.
const TONES_OCTAVE: i64 = 3;

/// The sections whose first item the edits step renames, copies, deletes, moves and sorts, and what a renamed item's name
/// adds.
const EDITED_SECTIONS: [&str; 14] = [
    file_format::SetSectionWords::SCALES,
    file_format::SetSectionWords::PATTERNS,
    file_format::SetSectionWords::GROOVES,
    file_format::SetSectionWords::CHAINS,
    generators::ARPS,
    generators::CHORDS,
    generators::DRIFTS,
    generators::ACCOMPANIMENTS,
    generators::HOCKETS,
    generators::MUSICIANS,
    generators::PHRASINGS,
    generators::SHAPES,
    generators::TIMINGS,
    file_format::SetSectionWords::SONGS,
];
const RENAMED: &str = "-renamed";

/// A set's data after each edit of the first item of each section and of each song's first track, as JSON: renamed, copied,
/// deleted, moved down one and sorted, each on a fresh copy of the set.
pub(super) fn edits_of(setlist: &llamatron_model::objects::setlist::Setlist) -> String {
    let data = setlist.to_data();
    let generator_sections: Vec<&str> =
        llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY
            .iter()
            .map(|entry| entry.section)
            .chain([file_format::SetSectionWords::CHAINS])
            .collect();
    let every_generator: Vec<String> = generator_sections
        .iter()
        .flat_map(|section| names_in(&data, section))
        .collect();
    let mut results: Vec<Data> = Vec::new();
    for section in EDITED_SECTIONS {
        let taken = if generator_sections.contains(&section) {
            every_generator.clone()
        } else {
            names_in(&data, section)
        };
        results.extend(section_edits(setlist, &data, section, &taken));
    }
    for song in setlist.song_names() {
        results.extend(song_edits(setlist, &data, song));
    }
    json(&Data::List(results))
}

/// The names of a section's items, in the file's order.
pub(super) fn names_in(data: &Data, section: &str) -> Vec<String> {
    data.get(section)
        .and_then(Data::as_map)
        .map_or(Vec::new(), |pairs| {
            pairs
                .iter()
                .filter_map(|(name, _)| name.as_str().map(str::to_string))
                .collect()
        })
}

/// An edit's result as the comparison records it: the edit, where, what it was made on, and the set after it.
/// The set's data after a change made to a copy of its objects.
fn changed_copy(
    setlist: &llamatron_model::objects::setlist::Setlist,
    change: impl FnOnce(&mut llamatron_model::objects::setlist::Setlist),
) -> Data {
    let mut copy = setlist.clone();
    change(&mut copy);
    copy.to_data()
}

/// A change made to a song of the set, where the set has it.
fn change_song(
    setlist: &mut llamatron_model::objects::setlist::Setlist,
    song: &str,
    change: impl FnOnce(&mut llamatron_model::objects::song::Song),
) {
    if let Some(held) = setlist.song_mut(song) {
        change(held);
    }
}

pub(super) fn edit_of(kind: &str, place: &str, name: &str, edited: Data) -> Data {
    Data::List(vec![
        Data::text(kind),
        Data::text(place),
        Data::text(name),
        edited,
    ])
}

/// The edits of a section's first item: renamed, copied with a name none of taken holds, deleted, moved where there
/// is another, and the section sorted.
pub(super) fn section_edits(
    setlist: &llamatron_model::objects::setlist::Setlist,
    data: &Data,
    section: &str,
    taken: &[String],
) -> Vec<Data> {
    use llamatron_model::objects::naming::copy_name;
    let mut results = Vec::new();
    let held = names_in(data, section);
    let Some(first) = held.first() else {
        return Vec::new();
    };
    let new = copy_name(first, taken);
    let renamed = format!("{first}{RENAMED}");
    let edited = changed_copy(setlist, |copy| copy.rename_item(section, first, &renamed));
    results.push(edit_of(edits::RENAME, section, first, edited));
    results.push(edit_of(
        fill::COPY,
        section,
        first,
        changed_copy(setlist, |copy| copy.copy_item(section, first, &new)),
    ));
    results.push(edit_of(
        keys::DELETE,
        section,
        first,
        changed_copy(setlist, |copy| copy.remove_item(section, first)),
    ));
    if held.len() > 1 {
        let moved = changed_copy(setlist, |copy| {
            copy.move_item(section, 0, 1);
        });
        results.push(edit_of(edits::MOVE, section, first, moved));
    }
    let sorted = changed_copy(setlist, |copy| copy.sort_section(section));
    results.push(edit_of(edits::SORT, section, first, sorted));
    results
}

/// The edits of a song's first scene: a scene added and copied after it, the scene removed, and its first clip removed.
pub(super) fn scene_edits(
    setlist: &llamatron_model::objects::setlist::Setlist,
    song: &str,
) -> Vec<Data> {
    let mut results = Vec::new();
    let scenes = setlist
        .song(song)
        .map_or(Vec::new(), |held| held.scenes().to_vec());
    let Some(scene) = scenes.first() else {
        return results;
    };
    results.push(edit_of(
        edits::ADD_SCENE,
        song,
        edits::ADDED,
        changed_copy(setlist, |copy| {
            change_song(copy, song, |held| held.add_scene(0, edits::ADDED));
        }),
    ));
    results.push(edit_of(
        edits::COPY_SCENE,
        song,
        edits::ADDED,
        changed_copy(setlist, |copy| {
            change_song(copy, song, |held| held.copy_scene(0, edits::ADDED));
        }),
    ));
    results.push(edit_of(
        edits::REMOVE_SCENE,
        song,
        "",
        changed_copy(setlist, |copy| {
            change_song(copy, song, |held| held.remove_scene(0));
        }),
    ));
    if let Some((track, _)) = scene.clip_slots().first() {
        results.push(edit_of(
            edits::REMOVE_CLIP,
            song,
            track,
            changed_copy(setlist, |copy| {
                change_song(copy, song, |held| {
                    held.take_clip(0, track);
                });
            }),
        ));
    }
    results
}

/// The edits of a song's first track and first scene: the track renamed, copied, deleted, moved and sorted, tracks
/// added, the song fractured, and the scene's own edits.
pub(super) fn song_edits(
    setlist: &llamatron_model::objects::setlist::Setlist,
    data: &Data,
    song: &str,
) -> Vec<Data> {
    use llamatron_model::objects::naming::copy_name;
    let mut results = Vec::new();
    let Some(tracks) = data
        .get(file_format::SetSectionWords::SONGS)
        .and_then(|songs| songs.get(song))
        .and_then(|held| held.get(file_format::SetSectionWords::TRACKS))
        .cloned()
    else {
        return results;
    };
    let names: Vec<String> = tracks.as_map().map_or(Vec::new(), |pairs| {
        pairs
            .iter()
            .filter_map(|(name, _)| name.as_str().map(str::to_string))
            .collect()
    });
    let Some(first) = names.first() else {
        return results;
    };
    let new = copy_name(first, &names);
    let renamed = format!("{first}{RENAMED}");
    let edited = changed_copy(setlist, |copy| copy.rename_track(song, first, &renamed));
    results.push(edit_of(edits::RENAME, song, first, edited));
    results.push(edit_of(
        fill::COPY,
        song,
        first,
        changed_copy(setlist, |copy| {
            change_song(copy, song, |held| held.copy_track(first, &new));
        }),
    ));
    results.push(edit_of(
        keys::DELETE,
        song,
        first,
        changed_copy(setlist, |copy| {
            change_song(copy, song, |held| held.remove_track(first));
        }),
    ));
    if names.len() > 1 {
        let moved = changed_copy(setlist, |copy| {
            change_song(copy, song, |held| {
                held.move_track(0, 1);
            });
        });
        results.push(edit_of(edits::MOVE, song, first, moved));
    }
    let sorted = changed_copy(setlist, |copy| {
        change_song(
            copy,
            song,
            llamatron_model::objects::song::Song::sort_tracks,
        );
    });
    results.push(edit_of(edits::SORT, song, first, sorted));
    results.extend(track_additions(setlist, song));
    results.push(edit_of(
        edits::FRACTURE,
        song,
        "",
        changed_copy(setlist, |copy| {
            copy.fracture(song);
        }),
    ));
    results.extend(scene_edits(setlist, song));
    results
}

/// A song's data with a track added at the end, and with one added first.
fn track_additions(setlist: &llamatron_model::objects::setlist::Setlist, song: &str) -> Vec<Data> {
    use llamatron_model::objects::instrument::Instrument;
    use llamatron_model::objects::song::NewTrack;
    use llamatron_model::objects::track_kind::TrackKind;
    let at_the_end = NewTrack {
        name: edits::ADDED,
        place: None,
        kind: TrackKind::Normal,
    };
    let at_the_start = NewTrack {
        place: Some(0),
        ..at_the_end
    };
    let added = |track: NewTrack<'_>| {
        edit_of(
            edits::ADD_TRACK,
            song,
            edits::ADDED,
            changed_copy(setlist, |copy| {
                change_song(copy, song, |held| held.add_track(&track, Instrument::off()));
            }),
        )
    };
    vec![added(at_the_end), added(at_the_start)]
}

/// How many of a set's patterns the pattern_edits step edits, and the direction and group it gives them.
pub(super) const EDITED_PATTERNS: usize = 3;
/// The direction the step gives each edited pattern.
pub(super) const EDITED_DIRECTION: StepDirection = StepDirection::Pendulum;
/// The group the step gives each edited pattern.
pub(super) const EDITED_GROUP: &str = edits::EDITED;
pub(super) const DRUM_DEGREE: &str = "C";

/// Each of a set's first patterns after each of the pattern_edits step's edits on a fresh copy, as JSON.
/// The seed every scene's written view is rendered from, so that both programs draw the same random parts.
pub(super) const SCENE_VIEW_SEED: i64 = 7;

/// Every scene of the first song as Scene View shows it written: its notes, its length, the chord on each beat and the
/// values it plays with.
pub(super) fn scene_views(setlist: &llamatron_model::objects::setlist::Setlist) -> Vec<Data> {
    use llamatron_tracker::music::scene_notes::{effective_values, scene_notes, SceneNotesRequest};
    let mut results = Vec::new();
    let Some((song_name, _)) = setlist
        .items(file_format::SetSectionWords::SONGS)
        .first()
        .cloned()
    else {
        return results;
    };
    let Some(song) = setlist.song(&song_name) else {
        return results;
    };
    for index in 0..song.scenes().len() {
        let Some(effective) = effective_values(song, index) else {
            continue;
        };
        let values = effective_data(&effective);
        let request = SceneNotesRequest {
            song_name: &song_name,
            index,
            written: true,
            seed: Some(SCENE_VIEW_SEED),
        };
        let shown = match scene_notes(setlist, request) {
            Err(_) => Data::List(vec![Data::text(problem_keys::REFUSED), values]),
            Ok(notes) => Data::List(vec![
                Data::List(note_rows_data(&notes)),
                Data::text(&rational_text(notes.length)),
                Data::List(heard_chords_data(setlist, &effective, &notes)),
                values,
            ]),
        };
        results.push(Data::List(vec![
            Data::text(commands::SCENE_VIEW),
            Data::text(&index.to_string()),
            shown,
        ]));
    }
    results
}

/// The settings in effect in a scene, with where each comes from, and its clips' own scales by track.
pub(super) fn effective_data(
    effective: &llamatron_tracker::music::scene_notes::SceneInEffect,
) -> Data {
    let mut clip_scales = effective.clip_scales.clone();
    clip_scales.sort();
    Data::List(vec![
        Data::text(&effective.tempo),
        Data::text(effective.tempo_source),
        Data::text(effective.scale.as_deref().unwrap_or("")),
        Data::text(effective.scale_source),
        Data::text(&effective.groove),
        Data::text(effective.groove_source),
        Data::List(
            clip_scales
                .iter()
                .map(|(track, scale)| Data::List(vec![Data::text(track), Data::text(scale)]))
                .collect(),
        ),
    ])
}

/// The chords a scene is heard as, beat by beat, each with its start, its name and its numeral in the scene's scale.
pub(super) fn heard_chords_data(
    setlist: &llamatron_model::objects::setlist::Setlist,
    effective: &llamatron_tracker::music::scene_notes::SceneInEffect,
    notes: &llamatron_tracker::music::scene_notes::SceneNotes,
) -> Vec<Data> {
    use llamatron_tracker::music::scene_notes::chord_scale;
    let scale = effective
        .scale
        .as_deref()
        .and_then(|name| chord_scale(setlist, name));
    let heard: Vec<llamatron_tracker::music::heard_chords::SoundingNote> = notes
        .notes
        .iter()
        .map(
            |note| llamatron_tracker::music::heard_chords::SoundingNote {
                start: note.start,
                end: note.end,
                pitch: note.pitch,
                drum: note.drum,
            },
        )
        .collect();
    llamatron_tracker::music::heard_chords::beat_chords(
        &heard,
        notes.length,
        notes.beat,
        scale.as_ref(),
    )
    .into_iter()
    .map(|chord| {
        Data::List(vec![
            Data::text(&rational_text(chord.start)),
            Data::text(&chord.name),
            Data::text(&chord.numeral),
        ])
    })
    .collect()
}

/// A scene's notes, each its track, start, end, pitch, whether a drum's and whether marked, in that order.
pub(super) fn note_rows_data(
    notes: &llamatron_tracker::music::scene_notes::SceneNotes,
) -> Vec<Data> {
    let mut rows: Vec<(
        usize,
        llamatron_math::Rational,
        llamatron_math::Rational,
        i64,
        bool,
        bool,
    )> = notes
        .notes
        .iter()
        .map(|note| {
            (
                note.track,
                note.start,
                note.end,
                note.pitch,
                note.drum,
                note.marked,
            )
        })
        .collect();
    rows.sort_by(|a, b| {
        (a.0, rational_text(a.1), rational_text(a.2), a.3, a.4, a.5).cmp(&(
            b.0,
            rational_text(b.1),
            rational_text(b.2),
            b.3,
            b.4,
            b.5,
        ))
    });
    rows.into_iter()
        .map(|(track, start, end, pitch, drum, marked)| {
            Data::List(vec![
                Data::Whole(track as i128),
                Data::text(&rational_text(start)),
                Data::text(&rational_text(end)),
                Data::whole(pitch),
                Data::Bool(drum),
                Data::Bool(marked),
            ])
        })
        .collect()
}

/// An exact number as Python's str of a Fraction writes it: a whole number, or a numerator over a denominator.
pub(super) fn rational_text(value: llamatron_math::Rational) -> String {
    if value.denominator() == 1 {
        value.numerator().to_string()
    } else {
        format!("{}/{}", value.numerator(), value.denominator())
    }
}

/// What every edit of a pattern works from: the pattern before any edit, its steps, and its middle step.
#[derive(Clone, Copy)]
pub(super) struct EditedFrom<'p> {
    original: &'p Pattern,
    steps: usize,
    middle: usize,
}

/// A pattern the comparison edits, and what an edit of it comes to: done, or why the pattern refused it.
type Pattern = llamatron_model::objects::pattern::Pattern;
type PatternEditResult = Result<(), InvalidValue>;

/// One of the pattern edits the comparison runs: a change to a copy of the pattern.
pub(super) type PatternEdit = fn(&mut Pattern, EditedFrom<'_>) -> PatternEditResult;

pub(super) fn pattern_edits_of(setlist: &llamatron_model::objects::setlist::Setlist) -> String {
    let mut results = Vec::new();
    results.extend(chord_text_results(setlist));
    results.extend(scene_views(setlist));
    for (name, item) in setlist
        .items(file_format::SetSectionWords::PATTERNS)
        .iter()
        .take(EDITED_PATTERNS)
    {
        let llamatron_model::objects::setlist::Item::Pattern(original) = item else {
            continue;
        };
        let steps = original.step_count() as usize;
        let from = EditedFrom {
            original,
            steps,
            middle: steps / HALVES,
        };
        for (edit, change) in edits_of_pattern(steps) {
            let mut pattern = original.clone();
            let outcome = match change(&mut pattern, from) {
                Ok(()) => pattern.to_data(),
                Err(problem) => Data::text(&format!("refused: {}", problem.message)),
            };
            results.push(Data::List(vec![
                Data::text(edit),
                Data::text(name),
                outcome,
            ]));
        }
        results.extend(chord_tone_results(setlist, name, original));
    }
    json(&Data::List(results))
}

/// The set's first scale as the chord texts read it, or None for a set with none.
pub(super) fn first_chord_scale(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> Option<llamatron_tracker::music::chord_text::ChordScale> {
    setlist
        .items(file_format::SetSectionWords::SCALES)
        .first()
        .and_then(|(scale, item)| match item {
            llamatron_model::objects::setlist::Item::Scale(_) => {
                llamatron_tracker::music::scene_notes::chord_scale(setlist, scale)
            }
            _ => None,
        })
}

/// Every root's name and numeral with each chord symbol, over its own root and over its major third, in a scale or none.
fn chord_texts_in(
    scale: Option<&llamatron_tracker::music::chord_text::ChordScale>,
    symbols: &[&str],
) -> Vec<Data> {
    let mut texts = Vec::new();
    for root in 0..HALF_STEPS_PER_OCTAVE {
        let over_third = (root + MAJOR_THIRD) % HALF_STEPS_PER_OCTAVE;
        for symbol in symbols {
            for bass in [None, Some(over_third)] {
                let (name, numeral) =
                    llamatron_tracker::music::heard_chords::chord_texts(root, symbol, scale, bass);
                texts.push(Data::List(vec![Data::text(&name), Data::text(&numeral)]));
            }
        }
    }
    texts
}

/// Every chord's name and numeral, each root with each chord a beat can be heard as, in the set's first scale and in
/// none.
pub(super) fn chord_text_results(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> Vec<Data> {
    let mut results = Vec::new();
    let first_scale = first_chord_scale(setlist);
    let symbols: Vec<&str> = llamatron_engine::tables::FIXED_CHORDS
        .iter()
        .map(|(symbol, _)| *symbol)
        .filter(|symbol| !file_format::INTERVAL_CHORDS.contains(symbol))
        .collect();
    for scale in first_scale.into_iter().map(Some).chain([None]) {
        results.push(Data::List(vec![
            Data::text(edits::CHORD_TEXTS),
            Data::text(""),
            Data::List(chord_texts_in(scale.as_ref(), &symbols)),
        ]));
    }
    results
}

/// The edits the comparison makes to every pattern, each named for the edit, a step and the middle of the pattern among
/// them.
const PATTERN_EDITS: &[(&str, PatternEdit)] = &[
    (edits::SET_VALUE, set_first_degree),
    (edits::SET_VALUE, set_last_velocity),
    (edits::CLEAR_SOUND, |pattern, _| pattern.clear_sound(0)),
    (edits::SET_STEPS, |pattern, from| {
        pattern.set_steps(from.steps as i128 + ADDED_STEPS)
    }),
    (edits::INSERT_STEP, |pattern, _| pattern.insert_step(0)),
    (edits::INSERT_STEP, |pattern, from| {
        pattern.insert_step(from.steps)
    }),
    (edits::SET_GROUP, set_edited_group),
    (edits::SET_DIRECTION, set_edited_direction),
    (styles::REVERSE, |pattern, _| pattern.reverse()),
    (edits::ROLL, |pattern, _| pattern.roll(1)),
    (edits::ROLL, |pattern, _| pattern.roll(-1)),
    (edits::ROLL_THROUGH, |pattern, from| {
        pattern.roll_through(from.middle)
    }),
    (edits::ROLL_FROM, |pattern, from| {
        pattern.roll_from(from.middle)
    }),
    (edits::REVERSE_AFTER, |pattern, _| pattern.reverse_after(0)),
    (edits::REVERSE_BEFORE, |pattern, from| {
        pattern.reverse_before(from.steps - 1)
    }),
    (edits::PIVOT_AROUND, |pattern, from| {
        pattern.pivot_around(from.middle).map(|_| ())
    }),
    (edits::REPEAT_AT_END, |pattern, from| {
        pattern.repeat_at_end(0, from.steps - 1)
    }),
    (edits::REPEAT_AT_START, |pattern, _| {
        pattern.repeat_at_start(0, 0)
    }),
    (edits::CLEAR_ALL_BUT_PITCH, unchecked_clear_all_but_pitch),
    (edits::CLEAR_CHORDS, unchecked_clear_chords),
    (edits::CLEAR_STATEMENTS, unchecked_clear_statements),
    (edits::SMOOTH_CCS, unchecked_smooth_ccs),
    (edits::SMOOTH_VELOCITY, unchecked_smooth_velocity),
    (edits::MIRROR, |pattern, _| pattern.mirror()),
    (edits::INTERLEAVE, |pattern, from| {
        pattern.interleave(from.original)
    }),
    (edits::SPLICE, |pattern, from| {
        pattern.splice(from.original, Some(0))
    }),
    (edits::SPLICE, |pattern, from| {
        pattern.splice(from.original, None)
    }),
    (edits::SET_DRUM, set_other_kind),
    (edits::JOIN_REPEATED_NOTES, unchecked_join_repeated_notes),
    (edits::DIVIDE_LONG_NOTES, divide_long_notes),
    (edits::REVERSE_PITCHES, unchecked_reverse_pitches),
    (edits::CLEAR_EVERY, |pattern, _| {
        pattern.clear_every(EVERY_OTHER)
    }),
    (edits::INVERT_MELODY, |pattern, _| {
        pattern.invert_melody(0, INVERTED_SCALE, INVERTED_OCTAVE)
    }),
];

/// The edits the comparison makes to a pattern of more than one step, which take one away.
const SHORTENING_EDITS: &[(&str, PatternEdit)] = &[
    (edits::SET_STEPS, |pattern, from| {
        pattern.set_steps(from.steps as i128 - 1)
    }),
    (edits::REMOVE_STEP, |pattern, _| pattern.remove_step(0)),
];

/// The edits the comparison makes to a pattern of a number of steps, in order: every pattern's, then, for a pattern of
/// more than one step, those that take one away.
pub(super) fn edits_of_pattern(steps: usize) -> Vec<(&'static str, PatternEdit)> {
    let mut edits = PATTERN_EDITS.to_vec();
    if steps > 1 {
        edits.extend_from_slice(SHORTENING_EDITS);
    }
    edits
}

/// The first step's degree changed: to a note letter in a drum pattern, whose degree is one, and a number otherwise.
fn set_first_degree(pattern: &mut Pattern, from: EditedFrom<'_>) -> PatternEditResult {
    let degree = if from.original.is_drum() {
        Data::text(DRUM_DEGREE)
    } else {
        Data::Whole(EDITED_DEGREE)
    };
    pattern.set_value(PatternRowWords::DEGREE, 0, Some(degree))
}

/// The last step's velocity changed.
fn set_last_velocity(pattern: &mut Pattern, from: EditedFrom<'_>) -> PatternEditResult {
    let velocity = Some(Data::Whole(EDITED_VELOCITY));
    pattern.set_value(file_format::TrackWords::VELOCITY, from.steps - 1, velocity)
}

/// The pattern's group changed.
fn set_edited_group(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    let group = Some(EDITED_GROUP.to_string());
    pattern
        .set(&GROUP, group)
        .map_err(|refusal| InvalidValue::new(refusal.into_message()))
}

/// The pattern's direction changed.
fn set_edited_direction(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    let direction = Some(EDITED_DIRECTION);
    pattern
        .set(&DIRECTION, direction)
        .map_err(|refusal| InvalidValue::new(refusal.into_message()))
}

/// The pattern made a drum pattern if it was a tuned one, and a tuned one if it was a drum pattern, without its notes.
fn set_other_kind(pattern: &mut Pattern, from: EditedFrom<'_>) -> PatternEditResult {
    let pitches = PITCH_ROWS
        .iter()
        .filter(|row| **row != PatternRowWords::OCTAVE);
    let mut rows: Vec<&str> = pitches.copied().collect();
    rows.extend(DRAW_NOTE_ROWS.iter().map(|(_, row)| *row));
    pattern.clear_rows(&rows);
    let becomes_drum = !from.original.is_drum();
    pattern
        .set_drum(Some(becomes_drum))
        .map_err(|refusal| InvalidValue::new(refusal.into_message()))
}

/// The long notes divided into notes a part of a step long.
fn divide_long_notes(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    let part = llamatron_math::Rational::new(1, DIVIDED_STEP_PARTS);
    let covering = llamatron_tracker::music::patterns::covering_notes(pattern, part);
    pattern.divide_long_notes(&covering);
    Ok(())
}

/// The pattern's clear all but pitch, an edit that cannot be refused.
fn unchecked_clear_all_but_pitch(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.clear_all_but_pitch();
    Ok(())
}

/// The pattern's clear chords, an edit that cannot be refused.
fn unchecked_clear_chords(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.clear_chords();
    Ok(())
}

/// The pattern's clear statements, an edit that cannot be refused.
fn unchecked_clear_statements(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.clear_statements();
    Ok(())
}

/// The pattern's smooth ccs, an edit that cannot be refused.
fn unchecked_smooth_ccs(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.smooth_ccs();
    Ok(())
}

/// The pattern's smooth velocity, an edit that cannot be refused.
fn unchecked_smooth_velocity(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.smooth_velocity();
    Ok(())
}

/// The pattern's join repeated notes, an edit that cannot be refused.
fn unchecked_join_repeated_notes(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.join_repeated_notes();
    Ok(())
}

/// The pattern's reverse pitches, an edit that cannot be refused.
fn unchecked_reverse_pitches(pattern: &mut Pattern, _: EditedFrom<'_>) -> PatternEditResult {
    pattern.reverse_pitches();
    Ok(())
}

/// Every step's chord tones, in the set's first scale and with no scale known, as the roll draws them, and the pattern
/// voice led in the scale, by notes and by octaves.
pub(super) fn chord_tone_results(
    setlist: &llamatron_model::objects::setlist::Setlist,
    name: &str,
    original: &llamatron_model::objects::pattern::Pattern,
) -> Vec<Data> {
    let steps = original.step_count() as usize;
    let mut results = Vec::new();
    let first_scale = first_chord_scale(setlist);
    let scales: Vec<Option<llamatron_tracker::music::chord_text::ChordScale>> =
        first_scale.into_iter().map(Some).chain([None]).collect();
    for scale in scales {
        let tones = (0..steps)
            .map(|step| step_tones(original, step, scale.as_ref()))
            .collect();
        results.push(Data::List(vec![
            Data::text(edits::CHORD_TONES),
            Data::text(name),
            Data::List(tones),
        ]));
        if let Some(scale) = &scale {
            results.extend(voice_led(original, name, scale));
        }
    }
    results
}

/// One step's chord tones as the roll draws them, each its degree, octave and accidental.
fn step_tones(
    pattern: &llamatron_model::objects::pattern::Pattern,
    step: usize,
    scale: Option<&llamatron_tracker::music::chord_text::ChordScale>,
) -> Data {
    let tones =
        llamatron_tracker::music::chord_tones::chord_tones(pattern, step, TONES_OCTAVE, scale);
    let mut drawn = Vec::new();
    for (degree, octave, accidental) in tones {
        let accidental = accidental.map_or(Data::Null, |accidental| Data::text(&accidental));
        drawn.push(Data::List(vec![
            Data::whole(degree),
            Data::whole(octave),
            accidental,
        ]));
    }
    Data::List(drawn)
}

/// The pattern voice led in a scale, by notes and then by octaves, or what refused each.
fn voice_led(
    original: &llamatron_model::objects::pattern::Pattern,
    name: &str,
    scale: &llamatron_tracker::music::chord_text::ChordScale,
) -> Vec<Data> {
    let mut results = Vec::new();
    for octaves in [false, true] {
        let mut pattern = original.clone();
        let outcome = match llamatron_tracker::music::voice_leading::apply_voice_leading(
            &mut pattern,
            scale,
            TONES_OCTAVE,
            octaves,
        ) {
            Ok(()) => pattern.to_data(),
            Err(problem) => Data::text(&format!("refused: {}", problem.message)),
        };
        results.push(Data::List(vec![
            Data::text(edits::APPLY_VOICE_LEADING),
            Data::text(name),
            outcome,
        ]));
    }
    results
}

/// The terminal the documents' screenshots show: wider than the 80 by 24 every page fits, so that Arrange shows more tracks
/// and a 16-step pattern fits in one block.
pub(super) const SHOT_COLUMNS: usize = 112;
pub(super) const SHOT_ROWS: usize = 32;
/// The name in the picture's title bar, and what the version is written as, so that a version bump alone changes no
/// screenshot.
pub(super) const VERSION_PLACEHOLDER: &str = "$VERSION";
/// The variable that holds the home folder, and what a shot shows in its place, so that no shot shows whose computer
/// it was taken on.
pub(super) const HOME_VARIABLE: &str = "HOME";
pub(super) const HOME_SHOWN: &str = "~";
