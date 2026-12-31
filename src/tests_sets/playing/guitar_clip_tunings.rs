// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip on a Guitar track whose own Accompaniment names a tuning plays its chords and its tune on strings tuned to it,
//! each at the fret that sounds its pitch; the next clip plays on the Guitar's own tuning again.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::{accompaniment, GeneratorSettings, ENABLED};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::LanePlace;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests_sets::{exported_track_id, test_names, track_id};
use llamatron_tests_sound::sounds::settings;

/// The bar by scale degree in C major: a low E alone, then two triads of D minor, with the octave of each step.
const BAR: [(i64, i64); 3] = [(3, 3), (2, 4), (2, 4)];
const TRIAD: i64 = 3;
/// The low E's pitch, and a low D's, which only the string tuned down plays.
const LOW_E: i64 = 40;
const LOW_D: i64 = 38;
/// How far the lowest string is tuned down for drop D, in half steps.
const DROPPED: i64 = -2;
/// The scenes of the song, each playing the bar.
const SCENES: usize = 2;

/// The bar as a pattern.
fn bar() -> Pattern {
    let mut bar = pattern_of(&BAR.map(|(degree, _)| Some(degree)), &[]);
    for (step, (_, octave)) in BAR.iter().enumerate() {
        bar.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(*octave)))
            .expect("an octave");
        if step > 0 {
            bar.set_value(PatternRowWords::CHORD, step, Some(Data::whole(TRIAD))).expect("a triad");
        }
    }
    bar
}

/// A song whose one track, a Guitar, plays the bar in two scenes, the first through an Accompaniment of the clip's own.
fn song_of(of_clip: &GeneratorSettings) -> Setlist {
    let guitar = settings(&[(OSCILLATORS, settings(&[(TYPE, Data::text(NAME))]))]);
    let mut set = song_of_pattern(bar(), TrackType::Normal, built_in(guitar));
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let played = || {
        let mut clip = ClipSlot::playing(test_names::LEAD).expect("a clip plays a pattern");
        clip.set_repeat(Some(1)).expect("played once");
        clip
    };
    let mut own = played();
    own.set_built_in(ACCOMPANIMENT, Some(of_clip)).expect("the clip's own");
    song.replace_or_add_clip(0, lead, own);
    song.add_scene(1, test_names::AFTER);
    song.replace_or_add_clip(1, lead, played());
    set
}

/// The pitch and the place of each note that a song starts, by the scene that plays it.
fn played_in_scenes(set: &Setlist) -> [Vec<(i64, LanePlace)>; SCENES] {
    let grid = rendered(set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    let started = timeline.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    let placed = |event: &TimelineEvent| {
        (event.number, event.details.marks.style.place.expect("a string and a fret"))
    };
    let mut first: Vec<(i64, LanePlace)> = started.map(placed).collect();
    // The low E starts each scene.
    let next = first.iter().rposition(|(pitch, _)| *pitch == LOW_E).expect("the second scene");
    let second = first.split_off(next);
    [first, second]
}

/// Checks that each note sounds its pitch on its string in a tuning, the lowest string some half steps from its own.
fn check_tuned(played: &[(i64, LanePlace)], tuning: OpenTuning, lowest: i64) {
    assert!(!played.is_empty(), "the scene plays");
    let open = tuning.open_strings();
    for (pitch, place) in played {
        assert_eq!(*pitch, open[place.lane()] + place.position(), "{place:?}");
        let half_steps = if place.lane() == 0 { lowest } else { 0 };
        assert_eq!(place.retuned(), half_steps, "{place:?}");
    }
}

/// In drop D a clip's low E is played at the second fret and its strummed D minor rings the lowest string open; the next
/// clip, which plays what is written, has its low E on the open string.
#[test]
fn a_clips_tuning_tunes_the_strings_of_its_chords_and_its_tune_and_of_no_other_clip() {
    let mut in_drop_d = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    in_drop_d.set(&ENABLED, Some(true)).expect("switched on");
    in_drop_d.set(&accompaniment::TUNING, Some(OpenTuning::DropD)).expect("drop D");
    let [first, second] = played_in_scenes(&song_of(&in_drop_d));
    check_tuned(&first, OpenTuning::DropD, DROPPED);
    assert!(first.iter().any(|(pitch, _)| *pitch == LOW_D), "the open low D: {first:?}");
    assert!(first.iter().any(|(pitch, _)| *pitch == LOW_E), "the tune's low E: {first:?}");
    check_tuned(&second, OpenTuning::Standard, 0);
}
