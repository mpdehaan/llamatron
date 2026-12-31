// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tracks whose Engine is Use from other track: they only send their notes to the other track's instrument, which plays
//! them as one track's, whatever it plays through, each plugin loaded once.

use std::time::{Duration, Instant};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track::{Track, MUTE, SOLO, VELOCITY};
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_playback::plugins::{find_plugins_in, PluginFollower};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::testing::loudest_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{add_playing_track, pattern_of, song_of_pattern};
use llamatron_tests_sets::{test_names, track_id};
use llamatron_tests_sound::sounds::settings;

use super::plugin_effects::{built_in_through, is_same_sound, test_effect};
use super::plugin_tracks::test_synth;

/// The delay that the test plugins report, in samples, the effect's level, and the submixer that the tests play into.
const DELAY: u32 = 512;
const LEVEL: f32 = 0.5;
const SUBMIXER: i64 = 1;
/// The steps of a bar, and the samples of a step of a stereo export at 120 quarter notes a minute.
const STEPS_A_BAR: usize = 4;
const SAMPLES_A_STEP: usize = 44_100;
/// A step's length and a whole tune's, in steps.
const SHORT: i64 = 1;
const LONG: i64 = 4;
/// The scale's degrees that the lead plays, those that the second track plays between them, and both tracks' as one track
/// plays them.
const LEADS_NOTES: [Option<i64>; STEPS_A_BAR] = [Some(1), None, Some(5), None];
const SECONDS_NOTES: [Option<i64>; STEPS_A_BAR] = [None, Some(3), None, Some(2)];
const BOTH_TRACKS_NOTES: [Option<i64>; STEPS_A_BAR] = [Some(1), Some(3), Some(5), Some(2)];
/// The velocity that every note is typed at, and a track's Velocity of half of it, in percent.
const PLAYED: i64 = 100;
const HALF: i64 = 50;
/// The level that a fade is from or to, in percent.
const SILENT: i64 = 0;
/// Louder than this, a sample is heard.
const HEARD: f64 = 1e-3;
/// The rate the plugins load at, in samples a second, how long they may take, and how often they are asked meanwhile.
const LOAD_RATE: f64 = 44_100.0;
const LOAD_DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);

/// An instrument of each kind that makes sound inside llamatron, by a name for it.
fn instruments() -> Vec<(&'static str, Instrument)> {
    let effect = || test_effect(DELAY, LEVEL, None);
    let one_voice = built_in(settings(&[(SoundWords::VOICES, Data::Whole(1))]));
    let mut instruments = vec![
        ("a built-in synth", built_in_through(vec![], SUBMIXER)),
        ("a built-in synth of one voice", one_voice),
        ("a built-in synth through a plugin effect", built_in_through(vec![effect()], SUBMIXER)),
        ("a plugin synth", test_synth(DELAY, None)),
        ("a plugin synth through a plugin effect", test_synth(DELAY, Some(vec![effect()]))),
    ];
    if fluidsynth_installed() {
        let sampled = Instrument::general_midi(None).expect("an instrument of FluidSynth's");
        instruments.push(("FluidSynth", sampled));
    }
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    instruments
}

/// A Guitar as it starts, whose pick lands on a string that sounds before it picks it again.
fn guitar() -> Instrument {
    built_in(settings(&[(spec::OSCILLATORS, settings(&[(spec::TYPE, Data::text(NAME))]))]))
}

/// Sets the velocity of a pattern's step.
fn set_velocity(pattern: &mut Pattern, step: usize, velocity: i64) {
    let velocity = Some(Data::whole(velocity));
    pattern.set_value(PatternRowWords::VELOCITY, step, velocity).expect("a velocity");
}

/// A pattern of these degrees, each note some steps long and played at one velocity.
fn notes(degrees: &[Option<i64>], steps: i64) -> Pattern {
    let mut pattern = pattern_of(degrees, &[]);
    for (step, _) in degrees.iter().enumerate().filter(|(_, degree)| degree.is_some()) {
        let gate = Some(Data::whole(steps));
        pattern.set_value(PatternRowWords::GATE, step, gate).expect("a length");
        set_velocity(&mut pattern, step, PLAYED);
    }
    pattern
}

/// A song in which the lead plays a pattern on an instrument.
fn alone(instrument: &Instrument, pattern: Pattern) -> Setlist {
    song_of_pattern(pattern, TrackType::Normal, instrument.clone())
}

/// A song in which the lead plays a pattern on an instrument, and a second track another pattern on the lead's.
fn together(instrument: &Instrument, lead: Pattern, second: Pattern) -> Setlist {
    let mut set = alone(instrument, lead);
    let user = add_playing_track(&mut set, test_names::TRIED, second);
    let key = InstrumentOwner { song: SONG, track: user }.key();
    let use_leads = |held: &mut Instrument| held.set(&SOUND_ENGINE, Some(SoundEngine::OtherTrack));
    set.change_instrument(&key, use_leads).expect("the track uses the lead's instrument");
    set
}

/// The song with one of its tracks changed, by its name.
fn with_track(mut set: Setlist, name: &str, change: impl FnOnce(&mut Track)) -> Setlist {
    let song = set.song_mut(SONG).expect("the song");
    let track: TrackId = track_id(song, name);
    change(song.track_mut(track).expect("the track"));
    set
}

/// The song with the clip of one of its tracks, by the track's name, fading in from silence and out to silence, each over
/// a bar.
fn with_faded_clip(mut set: Setlist, name: &str) -> Setlist {
    let song = set.song_mut(SONG).expect("the song");
    let track: TrackId = track_id(song, name);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(track)).expect("the clip");
    clip.set(&clip::VOLUME_FADE.switch, Some(true)).expect("the fade's switch");
    for fade in [&clip::VOLUME_FADE.ramp_in, &clip::VOLUME_FADE.ramp_out] {
        clip.set(&fade.level, Some(SILENT)).expect("the fade's level");
        clip.set(&fade.over, Some(Rational::whole(1))).expect("the fade's length");
    }
    set
}

/// A song's WAV export's samples.
fn exported(set: &Setlist) -> Vec<f64> {
    exported_set(set).1
}

/// The notes that two tracks share out between them sound as when one track plays them all, on every kind of
/// instrument: each plugin is given one sound, and on a synth of one voice a note of either track cuts off the other's.
#[test]
fn a_track_that_uses_another_tracks_instrument_plays_it_as_one_track_would() {
    let overlapping = 2;
    for (name, instrument) in instruments().into_iter().chain([("a Guitar", guitar())]) {
        let of = |degrees: &[Option<i64>]| notes(degrees, overlapping);
        let shared = exported(&together(&instrument, of(&LEADS_NOTES), of(&SECONDS_NOTES)));
        let one_track = exported(&alone(&instrument, of(&BOTH_TRACKS_NOTES)));
        assert!(loudest_of(&one_track) > HEARD, "{name} is heard");
        assert!(is_same_sound(&shared, &one_track), "{name}");
    }
}

/// Two tracks that pick one string of a Guitar in turn sound as one track that picks it each time: the pick lands on the
/// string before each note, whichever track's note sounds there, and each note ends on its time.
#[test]
fn two_tracks_that_pick_one_string_of_a_guitar_play_it_as_one_track_would() {
    let (on, off) = (Some(1), None);
    let picked = |degrees: [Option<i64>; STEPS_A_BAR]| notes(&degrees, SHORT);
    let shared = together(&guitar(), picked([on, off, on, off]), picked([off, on, off, off]));
    let shared = exported(&shared);
    let one_track = exported(&alone(&guitar(), picked([on, on, on, off])));
    assert!(loudest_of(&one_track) > HEARD, "the string is heard");
    assert!(is_same_sound(&shared, &one_track));
}

/// Where both tracks play the same note at once, it sounds until the longer one ends, whichever track plays that.
#[test]
fn a_note_that_both_tracks_play_ends_with_the_last_of_them() {
    let degrees = [Some(1), None, None, None];
    let lengths = [(SHORT, LONG), (LONG, SHORT)];
    for (name, instrument) in instruments().into_iter().chain([("a Guitar", guitar())]) {
        for (first, second) in lengths {
            let set = together(&instrument, notes(&degrees, first), notes(&degrees, second));
            let last_step = (LONG as usize - 1) * SAMPLES_A_STEP..LONG as usize * SAMPLES_A_STEP;
            let heard = loudest_of(&exported(&set)[last_step]);
            assert!(heard > HEARD, "{name}, {first} and {second} steps: {heard}");
        }
    }
}

/// A change of one of the two tracks, and the notes then heard, those of the second track at a velocity.
struct SharedTrackCase {
    track: &'static str,
    change: fn(&mut Track) -> Result<(), ValueError>,
    heard: [Option<i64>; STEPS_A_BAR],
    seconds_velocity: i64,
}

/// The changes of a track's own settings, each beside what is heard after it.
const TRACK_CHANGES: [SharedTrackCase; 4] = [
    SharedTrackCase {
        track: test_names::LEAD,
        change: |track| track.set(&MUTE, Some(true)),
        heard: SECONDS_NOTES,
        seconds_velocity: PLAYED,
    },
    SharedTrackCase {
        track: test_names::TRIED,
        change: |track| track.set(&MUTE, Some(true)),
        heard: LEADS_NOTES,
        seconds_velocity: PLAYED,
    },
    SharedTrackCase {
        track: test_names::TRIED,
        change: |track| track.set(&SOLO, Some(true)),
        heard: SECONDS_NOTES,
        seconds_velocity: PLAYED,
    },
    SharedTrackCase {
        track: test_names::TRIED,
        change: |track| track.set(&VELOCITY, Some(HALF)),
        heard: BOTH_TRACKS_NOTES,
        seconds_velocity: PLAYED / 2,
    },
];

/// Mute, Solo and Velocity are each track's own: a silenced track leaves the other's notes sounding, whichever track the
/// instrument belongs to, and a track played softer changes its own notes alone.
#[test]
fn mute_solo_and_velocity_work_for_each_track_of_one_instrument() {
    for (name, instrument) in instruments() {
        for SharedTrackCase { track, change, heard, seconds_velocity } in TRACK_CHANGES {
            let (lead, second) = (notes(&LEADS_NOTES, SHORT), notes(&SECONDS_NOTES, SHORT));
            let changed = |track: &mut Track| change(track).expect("the track takes the change");
            let set = with_track(together(&instrument, lead, second), track, changed);
            let mut expected = notes(&heard, SHORT);
            for (step, _) in SECONDS_NOTES.iter().enumerate().filter(|(_, note)| note.is_some()) {
                set_velocity(&mut expected, step, seconds_velocity);
            }
            let expected = exported(&alone(&instrument, expected));
            assert!(is_same_sound(&exported(&set), &expected), "{name}, {track}: {heard:?}");
        }
    }
}

/// A fade of one track's clip fades the whole instrument, the other track's notes included: in from silence over the
/// first bar, and out to silence over the last.
#[test]
fn a_fade_on_one_track_fades_the_other_tracks_notes_on_its_instrument() {
    let bars = 3;
    let steps = bars * STEPS_A_BAR;
    let rests = pattern_of(&vec![None; steps], &[]);
    let tune = || pattern_of(&vec![Some(1); steps], &[]);
    let (faded_to, unchanged) = (0.1, 0.99);
    for (name, instrument) in instruments() {
        let set = together(&instrument, tune(), rests.clone());
        let plain = exported(&set);
        let faded = exported(&with_faded_clip(set, test_names::TRIED));
        let share = |step: usize| {
            let span = step * SAMPLES_A_STEP..(step + 1) * SAMPLES_A_STEP;
            loudest_of(&faded[span.clone()]) / loudest_of(&plain[span])
        };
        let (first, middle, last) = (share(0), share(STEPS_A_BAR + 1), share(steps - 1));
        assert!(first < faded_to, "{name}: {first} of its level as it fades in");
        assert!(middle > unchanged, "{name}: {middle} of its level between the fades");
        assert!(last < faded_to, "{name}: {last} of its level as it fades out");
    }
}

/// Two tracks that play one plugin synth through one plugin effect run each of those plugins in one process.
#[test]
fn a_plugin_that_two_tracks_play_runs_once() {
    let tune = || pattern_of(&[Some(1)], &[]);
    let through = Some(vec![test_effect(DELAY, LEVEL, None)]);
    let instrument = test_synth(DELAY, through);
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    let document = Document::new(together(&instrument, tune(), tune()), None);
    let mut follower = PluginFollower::new(LOAD_RATE);
    let began = Instant::now();
    while began.elapsed() < LOAD_DEADLINE {
        follower.follow(&document);
        if !follower.playing().is_empty() && !follower.playing_effects().is_empty() {
            break;
        }
        std::thread::sleep(TICK);
    }
    assert!(follower.loading().is_empty(), "no other plugin is started");
    assert_eq!((follower.playing().len(), follower.playing_effects().len()), (1, 1));
}
