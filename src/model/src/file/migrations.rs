// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The migrations: each moves a set file's data from the layout before one breaking change to the layout after it, run
//! in order for a file saved before each, so that the reader only ever sees the layout written now: Live's octave
//! numbers (before 1.0.30), a pattern's scale length, no longer a setting, and the lengths counted in bars, once written
//! in words or in whole notes (before 1.1.24), Speech and a pattern's Words, both removed, and the MIDI Input settings,
//! which the global settings now hold, and the Grains finer than any now offered (before 1.1.25).

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout as _;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::grain;

use crate::constants::characters;
use crate::file::constants::file_format::{
    ClipSlotWords, FileLayout, InstrumentWords, PatternRowWords, PatternWords, RetiredSpeechWords,
    SetSectionWords, SetlistWords, SongWords, TrackWords,
};
use crate::kinds::length::LengthKind;
use crate::objects::generators::{self, shapes};
use crate::objects::global::GlobalSettings;
use crate::objects::scene;
use crate::schema::validation::{bars_written, fraction_data, number};
use crate::values::time_signature::TimeSignature;

/// What reading a file moved: whether any migration changed its data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conversion {
    pub moved: bool,
}

/// A version's three numbers, or None for text that is not one.
pub(crate) fn version_numbers(text: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = text.split(characters::VERSION_SEPARATOR).collect();
    let [first, second, build] = parts.as_slice() else {
        return None;
    };
    if !parts
        .iter()
        .all(|part| !part.is_empty() && part.chars().all(|digit| digit.is_ascii_digit()))
    {
        return None;
    }
    Some((first.parse().ok()?, second.parse().ok()?, build.parse().ok()?))
}

/// The version a file was saved by, if it says.
fn saved_version(data: &Data) -> Option<(u64, u64, u64)> {
    data.get(SetlistWords::VERSION).and_then(Data::as_str).and_then(version_numbers)
}

/// One breaking change of the layout: the version that first wrote the new layout, and the change itself.
struct Migration {
    since: &'static str,
    change: fn(Data) -> Data,
}

/// Every migration, oldest first.
const MIGRATIONS: [Migration; 6] = [
    Migration { since: "1.0.30", change: live_octaves },
    Migration { since: "1.1.24", change: without_scale_lengths },
    Migration { since: "1.1.24", change: lengths_in_bars },
    Migration { since: "1.1.25", change: without_speech },
    Migration { since: "1.1.25", change: without_global_settings },
    Migration { since: "1.1.25", change: grains_at_finest },
];

/// The set without the MIDI Input settings it once held, which the global settings now hold in its place (3637 A).
fn without_global_settings(data: Data) -> Data {
    let mut moved = data;
    for name in GlobalSettings::names() {
        moved.remove(name);
    }
    moved
}

/// The file's data with a change made to each pattern of its list.
fn with_each_pattern(data: Data, change: impl Fn(&mut Data)) -> Data {
    with_each_item(data, SetSectionWords::PATTERNS, &change)
}

/// A map's data with a change made to each item of the list under a key.
fn with_each_item(data: Data, key: &str, change: &impl Fn(&mut Data)) -> Data {
    let mut moved = data;
    if let Some(Data::List(items)) = moved.get(key).cloned() {
        let changed = items.into_iter().map(|mut item| {
            change(&mut item);
            item
        });
        moved.set(key, Data::List(changed.collect()));
    }
    moved
}

/// Every length counted in bars, which files saved before 1.1.24 may write in words, such as "8 bars": a ramp's and a
/// fade's Over, a pattern's sharing the scene's keys, a shape's Over and a generator's Every.
static LENGTHS_IN_BARS: [&Setting<LengthKind>; 10] = [
    &scene::TEMPO_IN.over,
    &scene::TEMPO_OUT.over,
    &scene::VELOCITY_IN.over,
    &scene::VELOCITY_OUT.over,
    &scene::FADE_IN.over,
    &scene::FADE_OUT.over,
    &scene::DENSITY.over,
    &scene::ARTICULATE.over,
    &shapes::SWELL.over,
    &generators::EVERY,
];

/// The lengths counted in bars that files saved before 1.1.24 write in whole notes where they write a number: a shape's
/// Over and a generator's Every.
static LENGTHS_ONCE_IN_WHOLE_NOTES: [&Setting<LengthKind>; 4] =
    [&scene::DENSITY.over, &scene::ARTICULATE.over, &shapes::SWELL.over, &generators::EVERY];

/// Every length counted in bars written as a plain number of bars (3325 A, 3326): one in words, such as "8 bars", as its
/// number; a shape's Over or an Every in whole notes divided by the bar of the song it plays in, the set's first song's
/// for the set's generators (3326, the user).
fn lengths_in_bars(data: Data) -> Data {
    let first_bar = match data.get(SetSectionWords::SONGS) {
        Some(Data::List(songs)) => songs.first().map_or_else(default_bar, song_bar),
        _ => default_bar(),
    };
    let in_song = |song: &mut Data| {
        let bar = song_bar(song);
        let in_scene = |scene: &mut Data| in_bars(scene, bar);
        let in_track = |track: &mut Data| in_built_in(track, TrackWords::BUILT_IN, bar);
        let in_clip = |clip: &mut Data| {
            if let Data::List(parts) = clip {
                for part in parts.iter_mut() {
                    in_built_in(part, ClipSlotWords::BUILT_IN, bar);
                }
            }
        };
        let moved = with_each_item(song.clone(), SetSectionWords::SCENES, &in_scene);
        let moved = with_each_item(moved, SetSectionWords::TRACKS, &in_track);
        *song = with_each_item(moved, FileLayout::CLIPS, &in_clip);
    };
    let moved = with_each_item(data, SetSectionWords::SONGS, &in_song);
    let in_generator = |generator: &mut Data| in_bars(generator, first_bar);
    let moved = with_each_item(moved, FileLayout::GENERATORS, &in_generator);
    with_each_pattern(moved, |pattern| in_bars(pattern, first_bar))
}

/// A bar's length in whole notes in a song's data, at its time signature.
fn song_bar(song: &Data) -> Rational {
    let written = song.get(SongWords::TIME_SIGNATURE).map(Data::as_written);
    let signature = written.and_then(|text| TimeSignature::from_text(&text).ok());
    signature.unwrap_or_default().bar_length()
}

/// A bar's length in whole notes at the time signature a song plays where it gives none.
fn default_bar() -> Rational {
    TimeSignature::default().bar_length()
}

/// An object's lengths counted in bars, and the lengths of the generators built into it under a key, in bars.
fn in_built_in(item: &mut Data, key: &str, bar: Rational) {
    in_bars(item, bar);
    if let Some(Data::Map(mut built_in)) = item.get(key).cloned() {
        for (_, settings) in built_in.iter_mut() {
            in_bars(settings, bar);
        }
        item.set(key, Data::Map(built_in));
    }
}

/// An object's lengths counted in bars written in bars, a length once in whole notes at a bar's length.
fn in_bars(item: &mut Data, bar: Rational) {
    for over in LENGTHS_ONCE_IN_WHOLE_NOTES {
        let whole_notes = item.get(over.name()).and_then(|value| number(value).ok());
        if let Some(whole_notes) = whole_notes {
            item.set(over.name(), fraction_data(whole_notes / bar));
        }
    }
    for over in LENGTHS_IN_BARS {
        if let Some(count) = item.get(over.name()).and_then(bars_written) {
            item.set(over.name(), Data::Whole(count.into()));
        }
    }
}

/// Each pattern of the file's list without the scale length it was written for.
fn without_scale_lengths(data: Data) -> Data {
    with_each_pattern(data, |pattern| {
        pattern.remove(PatternWords::SCALE_LENGTH);
    })
}

/// The set with Speech and its Words taken out, which are no longer part of the program: each pattern's Words, an
/// instrument's preview pattern's among them, and each Speech instrument's oscillators, the instrument then playing its
/// sound's starting type, with the Mod Matrix routes that moved Speech's gauges.
fn without_speech(data: Data) -> Data {
    let moved = with_each_instrument(data, &without_speech_in);
    with_each_pattern(moved, |pattern| {
        pattern.remove(PatternWords::WORDS);
    })
}

/// The file's data with a change made to the instrument of each track of every song.
fn with_each_instrument(data: Data, change: &impl Fn(&mut Data)) -> Data {
    let in_track = |track: &mut Data| {
        if let Some(mut instrument) = track.get(TrackWords::INSTRUMENT).cloned() {
            change(&mut instrument);
            track.set(TrackWords::INSTRUMENT, instrument);
        }
    };
    let in_song =
        |song: &mut Data| *song = with_each_item(song.clone(), SetSectionWords::TRACKS, &in_track);
    with_each_item(data, SetSectionWords::SONGS, &in_song)
}

/// Every Grain finer than the finest now offered, which files saved before 1.1.25 may hold (256 to 16 steps a cycle),
/// at the finest, so that the setting stays on (7610 A).
fn grains_at_finest(data: Data) -> Data {
    with_each_instrument(data, &|instrument| {
        let Some(mut sound) = instrument.get(InstrumentWords::SOUND).cloned() else {
            return;
        };
        let Some(mut oscillators) = sound.get(spec::OSCILLATORS).cloned() else {
            return;
        };
        let finer = oscillators
            .get(spec::GRAIN)
            .and_then(Data::as_i64)
            .is_some_and(|steps| steps > grain::FINEST);
        if finer {
            oscillators.set(spec::GRAIN, Data::whole(grain::FINEST));
            sound.set(spec::OSCILLATORS, oscillators);
            instrument.set(InstrumentWords::SOUND, sound);
        }
    })
}

/// An instrument's data with its preview pattern's Words taken out, and, where its sound is Speech's, its oscillators
/// and the Mod Matrix routes that moved Speech's gauges.
fn without_speech_in(instrument: &mut Data) {
    if let Some(mut preview) = instrument.get(InstrumentWords::PREVIEW).cloned() {
        preview.remove(PatternWords::WORDS);
        instrument.set(InstrumentWords::PREVIEW, preview);
    }
    let Some(mut sound) = instrument.get(InstrumentWords::SOUND).cloned() else {
        return;
    };
    let oscillators = sound.get(spec::OSCILLATORS).and_then(|part| part.get(spec::TYPE));
    if oscillators.and_then(Data::as_str) != Some(RetiredSpeechWords::SPEECH) {
        return;
    }
    sound.remove(spec::OSCILLATORS);
    if let Some(Data::List(routes)) = sound.get(spec::MATRIX).cloned() {
        let moves_speech = |route: &Data| {
            let destination = route.get(spec::DESTINATION).and_then(Data::as_str);
            destination.is_some_and(|word| RetiredSpeechWords::MOVED.contains(&word))
        };
        let kept = routes.into_iter().filter(|route| !moves_speech(route)).collect();
        sound.set(spec::MATRIX, Data::List(kept));
    }
    instrument.set(InstrumentWords::SOUND, sound);
}

/// The data moved to the layout written now, with what moving it did.
pub fn migrated(data: Data) -> (Data, Conversion) {
    let mut conversion = Conversion::default();
    let mut data = data;
    for Migration { since, change } in MIGRATIONS {
        if !matches!(data, Data::Map(_)) {
            continue;
        }
        let due = saved_version(&data)
            .is_some_and(|saved| version_numbers(since).is_some_and(|since| saved < since));
        if due {
            let changed = change(data.clone());
            conversion.moved |= changed != data;
            data = changed;
        }
    }
    (data, conversion)
}

/// Octaves numbered as Live labels them, two lower than from C0, moved up.
fn live_octaves(data: Data) -> Data {
    const OFFSET: i128 = 2;
    let mut moved = data;
    for name in [SetlistWords::DEFAULT_OCTAVE, SetlistWords::DEFAULT_DRUM_OCTAVE] {
        if let Some(Data::Whole(octave)) = moved.get(name).cloned() {
            moved.set(name, Data::Whole(octave + OFFSET));
        }
    }
    with_each_pattern(moved, |pattern| {
        if let Some(Data::List(octaves)) = pattern.get(PatternRowWords::OCTAVE).cloned() {
            let raised = octaves.into_iter().map(|octave| match octave {
                Data::Whole(whole) => Data::Whole(whole + OFFSET),
                other => other,
            });
            pattern.set(PatternRowWords::OCTAVE, Data::List(raised.collect()));
        }
    })
}
