// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's and a pattern's fades as they sound: the WAV export's level measured along a fade in and a fade out, once
//! and each time, two fades multiplying, the fade's end without a click, a FluidSynth track's fade heard whole, a
//! drum's first hit at a fade from silence heard at the fade's level from its attack; an external MIDI track's events
//! and the MIDI export left as they were; and a clip played after one stopped mid-fade starting at full gain.

use llamatron_backend::constants::wire::{FADE_HUNDREDTHS, QUIETEST_FADE_DECIBELS, VALUE_PART};
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_exporters::midi::SongFileKind;
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_playback::realtime::player::{Player, Sender};
use llamatron_playback::realtime::score::PlayableSong;
use llamatron_playback::realtime::timeline::{
    song_timeline, ClipTag, TimelineEvent, TrackOutput, CONTROL_CHANGE, FADE_COARSE, FADE_FINE,
};
use llamatron_playback::realtime::transport::routes;
use llamatron_tests::scenarios::rendered;
use llamatron_tests::{exported_track_id, set_text, test_names, track_id};

use super::fluidsynth_wav::exported_set;
use super::midi_file;

/// The scenario's set, and the lines the tests write fades into: the first scene's, which holds the drone, the
/// drone's and the swell's.
const SCENARIO: &str = "playing/fades.yml";
const DRONE_SCENE: &str = "{ name: held,";
const DRONE: &str = "{ name: drone,";
const SWELL: &str = "{ name: swell,";
const LEAD: &str = test_names::LEAD;
/// The set of a drum voice track's beat, and its scene's line, which the test writes a fade into.
const DRUM_SCENARIO: &str = "playing/drum_fade.yml";
const DRUM_SCENE: &str = "{ name: beaten,";
/// The drum's built-in instrument as that set writes it, and a FluidSynth drum in its place.
const BUILT_IN_DRUM: &str =
    "instrument: { sound_engine: built_in, sound: { oscillators: { type: drum } } }";
const FLUIDSYNTH_DRUM: &str = "instrument: { sound_engine: fluidsynth }";
/// How long a stretch of sound a level is measured over, in seconds, and how far a measured level may stand from the
/// one the fade's curve gives, in decibels.
const WINDOW_SECONDS: f64 = 0.05;
const MOST_APART_DECIBELS: f64 = 1.5;
const STEREO: usize = 2;
/// Seconds a bar lasts at the scenario's tempo, and where the second scene starts.
const BAR_SECONDS: f64 = 2.0;
const SECOND_SCENE: f64 = 8.0;
/// The quarter notes a bar of the sets' 4/4 holds.
const BEATS_A_BAR: u8 = 4;
/// Decibels a factor of ten in amplitude makes.
const DECIBELS_A_DECADE: f64 = 20.0;

/// The lead's built-in instrument as the scenario writes it, and a FluidSynth organ in its place.
const BUILT_IN_LEAD: &str =
    "instrument: { sound_engine: built_in, sound: { oscillators: { type: basic } } }";
const FLUIDSYNTH_ORGAN: &str = "instrument: { sound_engine: fluidsynth, gm_sound: 19, mixer: 1 }";

/// A set's text with fades written into its lines: each pair a line's start and the settings added after it.
fn with_fades(mut text: String, fades: &[(&str, &str)]) -> Setlist {
    for (line, settings) in fades {
        text = text.replacen(line, &format!("{line} {settings}"), 1);
    }
    Setlist::read_text(&text).expect("the faded set reads")
}

/// The scenario with fades written into its lines.
fn faded(fades: &[(&str, &str)]) -> Setlist {
    with_fades(set_text(SCENARIO), fades)
}

/// The scenario as written, with no fades.
fn plain() -> Setlist {
    faded(&[])
}

/// A song's WAV export as its rate and its left side's samples.
fn exported_left(set: &Setlist) -> (f64, Vec<f64>) {
    let (rate, samples) = exported_set(set);
    (f64::from(rate), samples.iter().step_by(STEREO).copied().collect())
}

/// The root mean square level of a stretch of sound, some seconds long, centered on a moment.
fn level_at(rate: f64, samples: &[f64], seconds: f64, window: f64) -> f64 {
    let center = (seconds * rate) as usize;
    let half = (window * rate / 2.0) as usize;
    let stretch = &samples[center - half..center + half];
    (stretch.iter().map(|sample| sample * sample).sum::<f64>() / stretch.len() as f64).sqrt()
}

/// How many decibels the scenario's faded export stands from its plain one at each moment, measured over stretches
/// some seconds long.
fn decibels_from_plain(fades: &[(&str, &str)], moments: &[f64], window: f64) -> Vec<f64> {
    decibels_between(&plain(), &faded(fades), moments, window)
}

/// How many decibels a faded set's export stands from a plain set's at each moment, measured over stretches some
/// seconds long.
fn decibels_between(plain: &Setlist, faded: &Setlist, moments: &[f64], window: f64) -> Vec<f64> {
    let (rate, plain) = exported_left(plain);
    let (_, faded) = exported_left(faded);
    let level = |samples: &[f64], at: f64| level_at(rate, samples, at, window);
    moments
        .iter()
        .map(|at| DECIBELS_A_DECADE * (level(&faded, *at) / level(&plain, *at)).log10())
        .collect()
}

/// Each measured level stands within MOST_APART_DECIBELS of the level expected at its moment.
fn assert_levels(what: &str, moments: &[f64], measured: &[f64], expected: &[f64]) {
    eprintln!("{what}: at {moments:?} seconds, {measured:.2?} dB, expected {expected:?}");
    for ((at, heard), wanted) in moments.iter().zip(measured).zip(expected) {
        assert!(
            (heard - wanted).abs() < MOST_APART_DECIBELS,
            "{what} at {at} s: {heard:.2} dB, not {wanted}"
        );
    }
}

/// A scene's fade in from silence and fade out to silence, each over a bar, are even in decibels down to -60 dB: a
/// quarter, a half and three quarters of the way through, 45, 30 and 15 dB down, and full between them.
#[test]
fn a_scenes_fade_in_and_fade_out_are_heard_even_in_decibels() {
    let fades = "fade_in_start: 0, fade_in_end: 100, fade_in_over: 1, fade_out_start: 100, fade_out_end: 0, \
                 fade_out_over: 1,";
    let (quarter, half, three_quarters, middle) = (0.5, 1.0, 1.5, 4.0);
    let fade_out_starts = SECOND_SCENE - BAR_SECONDS;
    let moments = [
        quarter,
        half,
        three_quarters,
        middle,
        fade_out_starts + quarter,
        fade_out_starts + half,
        fade_out_starts + three_quarters,
    ];
    let expected = [-45.0, -30.0, -15.0, 0.0, -15.0, -30.0, -45.0];
    let measured = decibels_from_plain(&[(DRONE_SCENE, fades)], &moments, WINDOW_SECONDS);
    assert_levels("a scene's fades", &moments, &measured, &expected);
}

/// A FluidSynth track plays dry, with no reverb or chorus of FluidSynth's own, so that its fade is heard whole: half way
/// through a scene's fade in from silence over a bar, the organ is 30 dB down, as a built-in synth is.
#[test]
fn a_fluidsynth_tracks_fade_is_heard_whole() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    let fades = "fade_in_start: 0, fade_in_end: 100, fade_in_over: 1,";
    let organ = set_text(SCENARIO).replacen(BUILT_IN_LEAD, FLUIDSYNTH_ORGAN, 1);
    let plain = with_fades(organ.clone(), &[]);
    let faded = with_fades(organ, &[(DRONE_SCENE, fades)]);
    let half = 1.0;
    let moments = [half];
    let measured = decibels_between(&plain, &faded, &moments, WINDOW_SECONDS);
    let thirty_down = -30.0;
    assert_levels("a FluidSynth track's fade", &moments, &measured, &[thirty_down]);
}

/// The swell's fade in and fade out over a bar each, applied once, play over its first and last time in the clip;
/// applied each time, over both times, so that the middle of the clip is 30 dB down where once leaves it full.
#[test]
fn a_patterns_fades_are_heard_once_or_each_time_it_plays() {
    let fades = |apply: &str| {
        format!(
            "fade_in_start: 0, fade_in_end: 100, fade_in_over: 1, fade_in_apply: {apply}, fade_out_start: 100, \
             fade_out_end: 0, fade_out_over: 1, fade_out_apply: {apply},"
        )
    };
    let (middle_of_bar, bars) = (1.0, 4);
    let moments: Vec<f64> =
        (0..bars).map(|bar| SECOND_SCENE + f64::from(bar) * BAR_SECONDS + middle_of_bar).collect();
    let (once, each_time) = ("once", "each_time");
    let (thirty_down, full) = (-30.0, 0.0);
    let heard_once = decibels_from_plain(&[(SWELL, &fades(once))], &moments, WINDOW_SECONDS);
    let expected_once = [thirty_down, full, full, thirty_down];
    assert_levels("a pattern's fades once", &moments, &heard_once, &expected_once);
    let heard_each_time =
        decibels_from_plain(&[(SWELL, &fades(each_time))], &moments, WINDOW_SECONDS);
    let expected_each_time = [thirty_down, thirty_down, thirty_down, thirty_down];
    assert_levels("a pattern's fades each time", &moments, &heard_each_time, &expected_each_time);
}

/// A scene's fade held at 50% and the drone's held at 50% multiply: 25% of full gain, about 12 dB down.
#[test]
fn a_scenes_and_a_patterns_fades_multiply() {
    let half = "fade_in_start: 50, fade_in_end: 50, fade_in_over: 4,";
    let middle = 4.0;
    let moments = [middle];
    let both = decibels_from_plain(&[(DRONE_SCENE, half), (DRONE, half)], &moments, WINDOW_SECONDS);
    let quarter_gain: f64 = 0.25;
    let quarter = DECIBELS_A_DECADE * quarter_gain.log10();
    assert_levels("a scene's and a pattern's fades at 50%", &moments, &both, &[quarter]);
}

/// A fade in to 50% returns to full gain where it ends, a step of 6 dB that never clicks: read a millisecond at a time
/// against the plain export from just before the fade's end to just after, the level never moves by as much as a
/// decibel from one millisecond to the next, where a step taken at once would move all 6 dB in one.
#[test]
fn a_fades_end_never_clicks() {
    let fades = "fade_in_start: 50, fade_in_end: 50, fade_in_over: 1,";
    let (millisecond, milliseconds, before_the_end) = (0.001, 400, 0.1);
    let from = BAR_SECONDS - before_the_end;
    let moments: Vec<f64> =
        (0..milliseconds).map(|place| from + f64::from(place) * millisecond).collect();
    let levels = decibels_from_plain(&[(DRONE_SCENE, fades)], &moments, millisecond);
    let neighbors = 2;
    let largest_step =
        levels.windows(neighbors).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f64::max);
    let (before, after) = (levels[0], levels[levels.len() - 1]);
    eprintln!("a fade's end: {before:.2} dB to {after:.2} dB, largest step a millisecond {largest_step:.3} dB");
    let most_step = 1.0;
    assert!(largest_step < most_step, "a step of {largest_step} dB");
    let half: f64 = 0.5;
    let half_gain = DECIBELS_A_DECADE * half.log10();
    assert!((before - half_gain).abs() < MOST_APART_DECIBELS, "{before} dB before the end");
    assert!(after.abs() < MOST_APART_DECIBELS, "{after} dB after the end");
}

/// A drum voice track's scene fading in from silence over a bar, a hit on each quarter note, the drum's set text
/// given: the first hit's attack is silent, never heard at full gain before the fade turns it down, and the second, a
/// quarter of the way through, is 45 dB down, as the fade's curve gives; each hit measured over its first milliseconds
/// against the same hit with no fade.
fn assert_drum_hits_follow_a_fade_from_silence(what: &str, drums: String) {
    let fades = "fade_in_start: 0, fade_in_end: 100, fade_in_over: 1,";
    let plain = with_fades(drums.clone(), &[]);
    let faded = with_fades(drums, &[(DRUM_SCENE, fades)]);
    let (attack, middle) = (0.01, 0.005);
    let quarter_note = BAR_SECONDS / f64::from(BEATS_A_BAR);
    let (first_hit, second_hit) = (0.0, quarter_note);
    let moments = [first_hit + middle, second_hit + middle];
    let measured = decibels_between(&plain, &faded, &moments, attack);
    eprintln!("{what}'s hits at a fade's start: {measured:.2?} dB");
    let quietest = -55.0;
    assert!(measured[0] < quietest, "{what}'s first attack is {:.2} dB down", measured[0]);
    let forty_five_down = -45.0;
    assert_levels(what, &moments[1..], &measured[1..], &[forty_five_down]);
}

/// A built-in drum's first hit at a fade from silence is heard at the fade's level from its attack (the user: "parts
/// of samples should not be able to "cheat" by it like the start of that first drum attack").
#[test]
fn a_built_in_drum_hit_at_a_fades_start_is_heard_at_the_fades_level_from_its_attack() {
    assert_drum_hits_follow_a_fade_from_silence("a built-in drum", set_text(DRUM_SCENARIO));
}

/// A FluidSynth drum's first hit at a fade from silence is heard at the fade's level from its attack, as a built-in
/// drum's is.
#[test]
fn a_fluidsynth_drum_hit_at_a_fades_start_is_heard_at_the_fades_level_from_its_attack() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    let drums = set_text(DRUM_SCENARIO).replacen(BUILT_IN_DRUM, FLUIDSYNTH_DRUM, 1);
    assert_drum_hits_follow_a_fade_from_silence("a FluidSynth drum", drums);
}

/// A track playing a MIDI device is never sent a fade: its events and the MIDI export are as they were with no fades,
/// while a built-in track of the same song is sent the gain its fades set.
#[test]
fn an_external_midi_tracks_events_and_the_midi_export_are_unchanged_by_fades() {
    let fades = "fade_in_start: 0, fade_in_end: 100, fade_in_over: 1,";
    let set = faded(&[(DRONE_SCENE, fades), (SWELL, fades)]);
    let device = TrackOutput {
        port: "a device".to_string(),
        channel: 0,
        program: None,
        pan: None,
        keyswitches: true,
        sound: None,
        early: 0.0,
    };
    let built_in = TrackOutput { sound: Some(LEAD.to_string()), ..device.clone() };
    let timeline = |set: &Setlist, route: &TrackOutput| {
        let grid = rendered(set);
        let lead = exported_track_id(&grid, LEAD);
        song_timeline(&grid, &[(lead, route.clone())]).expect("the timeline")
    };
    assert_eq!(timeline(&set, &device), timeline(&plain(), &device), "the device's events");
    assert!(timeline(&set, &built_in).iter().any(is_fade), "the built-in track is sent its gain");
    for kind in [SongFileKind::Plain, SongFileKind::GeneralMidi] {
        assert_eq!(midi_file(&set, kind), midi_file(&plain(), kind), "the MIDI export");
    }
}

/// A scene fading in from silence sends a built-in track its silent gain before the first note at the scene's start,
/// so that the first hit is silent and not at full gain (the user: "the very first hit still occurs at full volume").
#[test]
fn a_fade_in_from_silence_sends_its_gain_before_the_first_note() {
    let fades = "fade_in_start: 0, fade_in_end: 100, fade_in_over: 4,";
    let set = faded(&[(DRONE_SCENE, fades)]);
    let grid = rendered(&set);
    let lead = exported_track_id(&grid, LEAD);
    let route = TrackOutput {
        port: "a built-in synth".to_string(),
        channel: 0,
        program: None,
        pan: None,
        keyswitches: false,
        sound: Some(LEAD.to_string()),
        early: 0.0,
    };
    let timeline = song_timeline(&grid, &[(lead, route)]).expect("the timeline");
    let note_on = i64::from(llamatron_midi::NOTE_ON);
    let first_note = timeline.iter().position(|event| event.kind == note_on).expect("a note");
    let first_fade = timeline.iter().position(is_fade).expect("the fade's gain");
    assert_eq!(timeline[first_fade].whole, timeline[first_note].whole, "both at the scene's start");
    assert!(first_fade < first_note, "the gain is sent before the note");
}

/// Whether an event carries a part of a fade's gain.
fn is_fade(event: &TimelineEvent) -> bool {
    event.kind == CONTROL_CHANGE && (event.number == FADE_COARSE || event.number == FADE_FINE)
}

/// A sender that keeps every event it is handed.
#[derive(Default)]
struct EventRecorder {
    events: Vec<TimelineEvent>,
}

impl Sender for EventRecorder {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        self.events.extend(events);
    }

    fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

    fn stop_tag(&mut self, _tag: &ClipTag) {}

    fn stop_all(&mut self) {}
}

/// The lead's clip in the first scene fades out over the whole scene; stopped half way, at 30 dB down, the clip the
/// second scene then plays starts by setting the lead's gain to full.
#[test]
fn a_clip_played_after_one_stopped_mid_fade_starts_at_full_gain() {
    let fades = "fade_out_start: 100, fade_out_end: 0, fade_out_over: 4,";
    let document = Document::new(faded(&[(DRONE_SCENE, fades)]), None);
    let score =
        PlayableSong::new(document.setlist(), document.song(), &routes(&document), Some(TEST_SEED));
    let no_lead = 0.0;
    let mut player = Player::new(score.expect("the song renders"), no_lead);
    let mut sender = EventRecorder::default();
    let (start, half_way, first_scene, second_scene) = (0.0, SECOND_SCENE / 2.0, 0, 1);
    player.play_scene(&mut sender, start, first_scene);
    player.tick(&mut sender, half_way);
    player.stop_clip(&mut sender, half_way, track_id(document.song(), LEAD));
    let played_at = player.play_scene(&mut sender, half_way, second_scene);
    player.tick(&mut sender, played_at);
    let gains_sent = |scene: usize, until: f64| -> Vec<i64> {
        let parts: Vec<i64> = sender
            .events
            .iter()
            .filter(|event| event.tag.scene == scene && is_fade(event) && event.seconds <= until)
            .map(|event| event.value)
            .collect();
        let coarse_and_fine = 2;
        parts.chunks(coarse_and_fine).map(|pair| pair[0] * VALUE_PART + pair[1]).collect()
    };
    let full = -QUIETEST_FADE_DECIBELS * FADE_HUNDREDTHS;
    let decibels_down = 30;
    let thirty_down = full - decibels_down * FADE_HUNDREDTHS;
    let stopped_at = gains_sent(first_scene, half_way);
    let last = stopped_at[stopped_at.len() - 1];
    assert!((last - thirty_down).abs() < FADE_HUNDREDTHS, "stopped half way, at {last}");
    assert_eq!(
        gains_sent(second_scene, played_at),
        [full],
        "the gain set at the next clip's start"
    );
}
