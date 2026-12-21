// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's oscillators, played as playback writes their sound (the Growl filter's tests are in `growl.rs`): two saws a
//! slow beat apart at the defaults, the five waves at their levels, the octaves, Detune, FM, the two levels driving the
//! filter, the mixer passing their starting levels and bending full ones unevenly, Noise, Uneven on the triangle
//! alone, the tracking, the triangle's edge up high, the Narrow pulse widening, Drift, its jitter and hum, Glide on
//! Osc 1 alone, Duo on the keys held, the two oscillators starting each note apart, a note starting with its couplings
//! settled, the waves slewing as the circuit's slow op-amps pass them, and each oscillator's own parts, drawn for each
//! instrument and play.

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, ENVELOPES, GLIDES, OSCILLATORS};
use llamatron_synthesis::dsp::{
    Biquad, PlaySeed, BUTTERWORTH_FOUR_Q, CENTS_A_SEMITONE, DECIBELS_A_DECADE, SEMITONES_AN_OCTAVE,
};
use llamatron_synthesis::synth::filters::growl::constants as growl_filter;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::testing::{
    differs, energy_of, energy_of_bin, engine_of, held_for, instrument, mono, played_notes,
    rendered, sound, squared, struck, text, typed, whole, PITCH, RATE,
};

/// How long the start of a held note is left out of a measure, while the couplings and the envelope settle, and how
/// long a note is held to be measured, in seconds.
const SETTLING_SECONDS: f64 = 0.5;
const MEASURED_SECONDS: f64 = 2.0;
/// How long the low pass a low note's pitch is read through rings in before its count, in seconds; and an octave's
/// ratio of frequencies, which sets its cutoff over the note's.
const LOW_PASS_SETTLING_SECONDS: f64 = 0.25;
const OCTAVE: f64 = 2.0;
/// The levels and the drift a test hears an oscillator alone at, in percent.
const FULL: i128 = 100;
const NONE: i128 = 0;
/// Env1 held at full while the key is: its attack, decay and release in milliseconds.
const QUICK_MS: i128 = 1;
const SHORT_RELEASE_MS: i128 = 50;
/// The cents in an octave.
const CENTS_AN_OCTAVE: f64 = CENTS_A_SEMITONE * SEMITONES_AN_OCTAVE;

/// A Growl instrument heard plainly, with no filter and Env1 held at full: its own settings as given, and where not
/// given, Osc 2 silent and Drift at none, so that Osc 1 is heard alone and still.
fn a_growl(own: &[(&str, Data)]) -> Instrument {
    a_growl_through(own, spec::NONE)
}

/// A Growl instrument as `a_growl` makes it, through a filter of a type at its defaults.
fn a_growl_through(own: &[(&str, Data)], filter: &str) -> Instrument {
    instrument(sound(&growl_sound(own, filter)))
}

/// The sound of a Growl instrument as `a_growl_through` makes it, each part a name and its data.
fn growl_sound(own: &[(&str, Data)], filter: &str) -> Vec<(&'static str, Data)> {
    let mut oscillators = vec![(spec::TYPE, text(growl::NAME))];
    oscillators.extend(own.iter().cloned());
    for (name, value) in [(growl::LEVEL2, NONE), (growl::DRIFT, NONE)] {
        if !own.iter().any(|(given, _)| *given == name) {
            oscillators.push((name, whole(value)));
        }
    }
    let held = sound(&[
        (spec::TYPE, text(spec::ADSR)),
        (spec::ATTACK, whole(QUICK_MS)),
        (spec::DECAY, whole(QUICK_MS)),
        (spec::SUSTAIN, whole(FULL)),
        (spec::RELEASE, whole(SHORT_RELEASE_MS)),
    ]);
    vec![
        (OSCILLATORS, sound(&oscillators)),
        (ENVELOPES, list(vec![held, typed(spec::NONE), typed(spec::NONE)])),
        (SoundWords::FILTER, typed(filter)),
    ]
}

/// What an instrument plays of a note held for some seconds past the settling, both sides summed.
fn heard_for(instrument: &Instrument, pitch: f64, seconds: f64) -> Vec<f64> {
    let (left, right) = held_for(instrument, pitch, SETTLING_SECONDS + seconds);
    mono(&left, &right).split_off((SETTLING_SECONDS * RATE) as usize)
}

/// What an instrument plays of a note held for the measured time past the settling.
fn heard(instrument: &Instrument, pitch: f64) -> Vec<f64> {
    heard_for(instrument, pitch, MEASURED_SECONDS)
}

/// The times, in samples, at which a sound rises through zero, each placed between its two samples.
fn rises(samples: &[f64]) -> Vec<f64> {
    let pair_length = 2;
    samples
        .windows(pair_length)
        .enumerate()
        .filter(|(_, pair)| pair[0] < 0.0 && pair[1] >= 0.0)
        .map(|(place, pair)| place as f64 + pair[0] / (pair[0] - pair[1]))
        .collect()
}

/// The frequency of a wave that rises through zero once a cycle, from its first and last rises, in hertz.
fn hertz_of(samples: &[f64]) -> f64 {
    let times = rises(samples);
    let (first, last) = (times[0], times[times.len() - 1]);
    (times.len() - 1) as f64 * RATE / (last - first)
}

/// A note's sound expected near a frequency with its harmonics taken down, for its rises to be read: through a low
/// pass an octave over the expected frequency, once the low pass has settled. The output's high pass at 20 Hz turns
/// the phase of a low fundamental against its harmonics, so that the wave itself can rise through zero more than once
/// a cycle (under 30 Hz), and its slope where it rises through zero bends, so that a rise placed between two samples
/// moves from cycle to cycle (at 110 Hz by 0.031 samples); the low pass leaves the fundamental nearly alone, and a
/// filter moves no steady wave's rises off its own frequency, so it cannot pull the reading.
fn near_its_fundamental(samples: &[f64], expected: f64) -> Vec<f64> {
    let cutoff = OCTAVE * expected;
    let mut sections = BUTTERWORTH_FOUR_Q.map(|quality| Biquad::low_pass(cutoff, quality, RATE));
    let mut smoothed: Vec<f64> = samples
        .iter()
        .map(|sample| sections.iter_mut().fold(*sample, |passed, section| section.process(passed)))
        .collect();
    smoothed.split_off((LOW_PASS_SETTLING_SECONDS * RATE) as usize)
}

/// The frequency of a note expected near a frequency, in hertz, from the rises of its sound near its fundamental.
fn hertz_near(samples: &[f64], expected: f64) -> f64 {
    hertz_of(&near_its_fundamental(samples, expected))
}

/// How far one frequency stands above another, in cents.
fn cents_between(higher: f64, lower: f64) -> f64 {
    CENTS_AN_OCTAVE * (higher / lower).log2()
}

/// The size of a sound's line at a frequency, read through a raised-cosine window so that a line beside it leaks in
/// little.
fn line_of(samples: &[f64], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let windowed: Vec<f64> = samples
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let turn = std::f64::consts::TAU * place as f64 / length;
            sample * (1.0 - turn.cos())
        })
        .collect();
    energy_of_bin(&windowed, hertz).sqrt()
}

/// How loud a sound's harmonic stands against its fundamental, in decibels, at the frequency it plays.
fn harmonic_decibels(samples: &[f64], harmonic: f64) -> f64 {
    let fundamental = hertz_of(samples);
    DECIBELS_A_DECADE
        * (line_of(samples, fundamental * harmonic) / line_of(samples, fundamental)).log10()
}

/// The level of a sound, the root of its mean square, in decibels against another's.
fn level_against(samples: &[f64], other: &[f64]) -> f64 {
    let mean_square =
        |samples: &[f64]| samples.iter().map(|s| squared(*s)).sum::<f64>() / samples.len() as f64;
    DECIBELS_A_DECADE * (mean_square(samples) / mean_square(other)).sqrt().log10()
}

/// The note the tests mostly play, A two octaves under A 440.
fn test_hertz() -> f64 {
    frequency_of(PITCH)
}

/// How often a level is read while a beat is heard, and how far its loudest reading must stand over its quietest.
const BEAT_WINDOWS_A_SECOND: f64 = 50.0;
const BEATING_SWING: f64 = 1.5;
const BEAT_SECONDS: f64 = 3.0;

/// At its defaults a held note sounds two saws a slow beat apart: its level, read each fiftieth of a second, swings as
/// the two drift through and out of step.
#[test]
fn at_its_defaults_growl_sounds_two_saws_a_slow_beat_apart() {
    let defaults =
        a_growl(&[(growl::LEVEL2, whole(STARTING_LEVEL)), (growl::DRIFT, whole(STARTING_DRIFT))]);
    let samples = heard_for(&defaults, PITCH, BEAT_SECONDS);
    let window = (RATE / BEAT_WINDOWS_A_SECOND) as usize;
    let levels: Vec<f64> = samples
        .chunks(window)
        .map(|chunk| chunk.iter().map(|s| squared(*s)).sum::<f64>())
        .collect();
    let (most, least) = levels
        .iter()
        .fold((f64::MIN, f64::MAX), |(most, least), level| (most.max(*level), least.min(*level)));
    assert!((most / least).sqrt() > BEATING_SWING, "{most} against {least}");
}

/// Where the levels and Drift start, in percent, as the tab shows them.
const STARTING_LEVEL: i128 = 70;
const STARTING_DRIFT: i128 = 15;

/// Each wave on Osc 1 at its level against the saw, in decibels, as its shape gives it at the saw's height, and how
/// near each must come.
const WAVE_LEVELS: [(&str, f64); 4] =
    [(growl::TRIANGLE, -1.0), (growl::SQUARE, 3.0), (growl::PULSE, 2.0), (growl::NARROW, -0.5)];
const LEVEL_WITHIN: f64 = 2.0;

/// Each of the five waves sounds its own shape, each at the level its shape gives at the saw's height, within 2 dB.
#[test]
fn each_wave_sounds_its_own_shape_at_its_level() {
    let wave = |name: &str| heard(&a_growl(&[(growl::OSC1_WAVE, text(name))]), PITCH);
    let saw = wave(growl::SAW);
    let mut shapes = vec![saw.clone()];
    for (name, expected) in WAVE_LEVELS {
        let samples = wave(name);
        let level = level_against(&samples, &saw);
        assert!((level - expected).abs() < LEVEL_WITHIN, "{name}: {level:.2} dB");
        shapes.push(samples);
    }
    let single = |samples: &[f64]| samples.iter().map(|s| *s as f32).collect::<Vec<f32>>();
    for (place, first) in shapes.iter().enumerate() {
        for second in &shapes[place + 1..] {
            assert!(differs(&single(first), &single(second)), "two waves sound alike");
        }
    }
}

/// The Square's second harmonic at the least and the most, in decibels: where the measured widths, 42.5% to 49.5%
/// (3728 A), put it, about 12.6 and 36 dB under its fundamental, with the buffer's climb widening it a little at the
/// note.
const SQUARE_SECOND: (f64, f64) = (-45.0, -11.0);
const SECOND: f64 = 2.0;

/// The Square is not a true square: its second harmonic stands between 11 and 45 dB under its fundamental, as its
/// unit's width puts it.
#[test]
fn the_square_is_not_a_true_square() {
    let square = heard(&a_growl(&[(growl::OSC1_WAVE, text(growl::SQUARE))]), PITCH);
    let found = harmonic_decibels(&square, SECOND);
    let (least, most) = SQUARE_SECOND;
    assert!((least..most).contains(&found), "{found:.1} dB");
}

/// How much of its energy a wave keeps in its fundamental: the thinner it sounds, the less.
fn fundamental_share(samples: &[f64]) -> f64 {
    let whole_line: f64 = samples.iter().map(|s| squared(*s)).sum::<f64>();
    squared(line_of(samples, hertz_of(samples))) / whole_line
}

/// The Pulse sounds thinner than the Square, and the Narrow pulse thinner still: less of each one's energy is in its
/// fundamental.
#[test]
fn the_pulse_and_the_narrow_pulse_sound_thinner() {
    let share =
        |name: &str| fundamental_share(&heard(&a_growl(&[(growl::OSC1_WAVE, text(name))]), PITCH));
    let (square, pulse, narrow) = (share(growl::SQUARE), share(growl::PULSE), share(growl::NARROW));
    assert!(square > pulse && pulse > narrow, "{square} {pulse} {narrow}");
}

/// The footages Octave offers, longest first, and how near an octave's measure must come, in cents.
const FOOTAGES: [i128; 5] = [32, 16, 8, 4, 2];
const NOTE_FOOTAGE: i128 = 8;
const LOWER_FOOTAGE: i128 = 16;
const OCTAVE_WITHIN_CENTS: f64 = 30.0;
const FOUR_OCTAVES: f64 = 4.0;

/// Octave 1 at 16' plays an octave under 8', and 32' to 2' span four octaves.
#[test]
fn octave_one_plays_its_footages_an_octave_apart() {
    let hertz = |feet: i128| {
        let expected = frequency_of(PITCH) * NOTE_FOOTAGE as f64 / feet as f64;
        hertz_near(&heard(&a_growl(&[(growl::OSC1_OCTAVE, whole(feet))]), PITCH), expected)
    };
    let under = cents_between(hertz(NOTE_FOOTAGE), hertz(LOWER_FOOTAGE));
    assert!((under - CENTS_AN_OCTAVE).abs() < OCTAVE_WITHIN_CENTS, "{under:.1} ct");
    let span = cents_between(hertz(FOOTAGES[FOOTAGES.len() - 1]), hertz(FOOTAGES[0]));
    assert!((span - FOUR_OCTAVES * CENTS_AN_OCTAVE).abs() < OCTAVE_WITHIN_CENTS, "{span:.1} ct");
}

/// Detune at its most, in hundredths of a half step, a major third; and how near a measured interval must come, in
/// cents.
const MOST_DETUNE: i128 = 400;
const INTERVAL_WITHIN_CENTS: f64 = 3.0;
const UNMOVED_WITHIN_CENTS: f64 = 0.5;

/// Detune at +4.00 st sounds Osc 2 a major third over Osc 1, while Osc 1 stays on the note: heard at A 440, where each
/// oscillator is tuned, so that their own scales, which part them a few cents further from it (3728 A), barely move
/// the third.
#[test]
fn detune_sounds_osc_two_a_major_third_over_osc_one() {
    let detuned = (growl::DETUNE, whole(MOST_DETUNE));
    let osc1 = hertz_of(&heard(&a_growl(&[]), A_440));
    let osc1_detuned = hertz_of(&heard(&a_growl(std::slice::from_ref(&detuned)), A_440));
    let osc2_alone =
        [detuned, (growl::LEVEL1, whole(NONE)), (growl::LEVEL2, whole(STARTING_LEVEL))];
    let osc2 = hertz_of(&heard(&a_growl(&osc2_alone), A_440));
    let third = cents_between(osc2, osc1);
    assert!((third - MOST_DETUNE as f64).abs() < INTERVAL_WITHIN_CENTS, "{third:.1} ct");
    assert!(cents_between(osc1_detuned, osc1).abs() < UNMOVED_WITHIN_CENTS, "Osc 1 moved");
}

/// FM turned half up, Osc 2 a square two octaves under Osc 1, and how many times stronger its sideband over the note
/// must be than without it; how far FM at full raises the average pitch, about 2.4 half steps, and how near it must
/// come, in cents.
const HALF_FM: i128 = 50;
const TWO_OCTAVES_UNDER: i128 = 32;
const SIDEBAND_STRONGER: f64 = 10.0;
const FULL_FM_RISE_CENTS: f64 = 240.0;
const RISE_WITHIN_CENTS: f64 = 40.0;

/// FM turned up gives Osc 1 sidebands from Osc 2 and raises its average pitch, with Level 2 at 0%: the line a quarter
/// of the note over it stands out, and at full, Osc 2 a square, Osc 1 runs about 2.4 half steps more cycles a second.
#[test]
fn fm_gives_osc_one_sidebands_and_raises_its_average_pitch() {
    let modulated = |fm: i128| {
        let own = [
            (growl::FM, whole(fm)),
            (growl::OSC2_OCTAVE, whole(TWO_OCTAVES_UNDER)),
            (growl::OSC2_WAVE, text(growl::SQUARE)),
        ];
        heard(&a_growl(&own), PITCH)
    };
    let (plain, half, full) = (modulated(NONE), modulated(HALF_FM), modulated(FULL));
    let sideband = test_hertz() * (1.0 + 1.0 / FOUR_OCTAVES);
    assert!(
        line_of(&half, sideband) > SIDEBAND_STRONGER * line_of(&plain, sideband),
        "no sideband"
    );
    let cycles = |samples: &[f64]| rises(samples).len() as f64;
    let rise = CENTS_AN_OCTAVE * (cycles(&full) / cycles(&plain)).log2();
    assert!((rise - FULL_FM_RISE_CENTS).abs() < RISE_WITHIN_CENTS, "{rise:.0} ct");
}

/// Osc 2 an octave over Osc 1, so that the two playing together sound lines apart from each other's.
const OCTAVE_OVER: i128 = 4;
const THIRD: f64 = 3.0;
/// How near the sum's energy comes to the two oscillators' apart, as a share, with no filter, at their starting
/// levels, inside the mixer's knees.
const UNLIMITED_WITHIN: f64 = 0.05;

/// Level 1 and Level 2 both at 100% into the Growl filter tear the sound harder than Level 1 alone, its third harmonic
/// louder against its note; and at their starting levels the mixer passes the two as they are: with no filter, their
/// sum carries both one's energy and the other's.
#[test]
fn both_levels_up_drive_the_growl_filter_harder() {
    let levels = |first: i128, second: i128| {
        [
            (growl::LEVEL1, whole(first)),
            (growl::OSC2_OCTAVE, whole(OCTAVE_OVER)),
            (growl::LEVEL2, whole(second)),
        ]
    };
    let torn = |own: &[(&str, Data)]| {
        let samples = heard(&a_growl_through(own, growl_filter::NAME), PITCH);
        line_of(&samples, test_hertz() * THIRD) / line_of(&samples, test_hertz())
    };
    let (alone, together) = (torn(&levels(FULL, NONE)), torn(&levels(FULL, FULL)));
    assert!(together > alone, "{together} against {alone}");
    let energy =
        |own: &[(&str, Data)]| heard(&a_growl(own), PITCH).iter().map(|s| squared(*s)).sum::<f64>();
    let (one, other, sum) = (
        energy(&levels(STARTING_LEVEL, NONE)),
        energy(&levels(NONE, STARTING_LEVEL)),
        energy(&levels(STARTING_LEVEL, STARTING_LEVEL)),
    );
    assert!(
        (sum / (one + other) - 1.0).abs() < UNLIMITED_WITHIN,
        "{sum} against {one} and {other}"
    );
}

/// Noise turned up adds hiss; at 0% there is none: with both levels at none the voice is silent but for it.
#[test]
fn noise_adds_hiss_and_none_adds_none() {
    let silent = [(growl::LEVEL1, whole(NONE))];
    let hissing = [silent[0].clone(), (growl::NOISE, whole(FULL))];
    let energy =
        |own: &[(&str, Data)]| heard(&a_growl(own), PITCH).iter().map(|s| squared(*s)).sum::<f64>();
    assert_eq!(energy(&silent), 0.0);
    assert!(energy(&hissing) > 0.0);
}

/// The triangle's second harmonic at Uneven 0%, under which it stays, and at 30%, about which it stands, in decibels,
/// within 4 dB and the 2 dB either way each oscillator's own rectifier moves it (3728 A); the note the triangle is
/// heard at, A 220.
const CLEAN_SECOND: f64 = -35.0;
const UNEVEN_SECOND: f64 = -20.0;
const UNEVEN_WITHIN: f64 = 6.0;
const STARTING_UNEVEN: i128 = 30;
const A_220: f64 = 57.0;

/// Uneven at 0% gives the triangle a second harmonic under -35 dB, and at 30% near -20 dB.
#[test]
fn uneven_gives_the_triangle_its_second_harmonic() {
    let second = |uneven: i128| {
        let own = [(growl::OSC1_WAVE, text(growl::TRIANGLE)), (growl::UNEVEN, whole(uneven))];
        harmonic_decibels(&heard(&a_growl(&own), A_220), SECOND)
    };
    let (clean, uneven) = (second(NONE), second(STARTING_UNEVEN));
    assert!(clean < CLEAN_SECOND, "at 0%: {clean:.1} dB");
    assert!((uneven - UNEVEN_SECOND).abs() < UNEVEN_WITHIN, "at 30%: {uneven:.1} dB");
}

/// Moving Uneven changes nothing on the Saw, Square, Pulse or Narrow, sample for sample.
#[test]
fn uneven_changes_nothing_but_the_triangle() {
    for wave in [growl::SAW, growl::SQUARE, growl::PULSE, growl::NARROW] {
        let at = |uneven: i128| {
            heard(
                &a_growl(&[(growl::OSC1_WAVE, text(wave)), (growl::UNEVEN, whole(uneven))]),
                PITCH,
            )
        };
        assert_eq!(at(NONE), at(FULL), "{wave}");
    }
}

/// The notes the tracking is heard at, F0 at 22 Hz, A 440 and E8 at 5.3 kHz; the cents each plays off its note at the
/// least and the most, as the published measurements' units, 7 to 39 cents sharp at the bottom, and as each
/// oscillator's own leak, reset and scale spread it (3728 A); and how near A 440 must come.
const LOWEST_NOTE: f64 = 17.0;
const TUNED_NOTE: f64 = 69.0;
const HIGHEST_NOTE: f64 = 112.0;
const LOWEST_SHARP: (f64, f64) = (7.0, 39.0);
const HIGHEST_FLAT: (f64, f64) = (-43.0, -13.0);
const TUNED_WITHIN: f64 = 0.5;

/// A note at 22 Hz plays 7 to 39 cents sharp, at 440 Hz in tune and at 5.3 kHz 13 to 43 cents flat, whatever Uneven.
#[test]
fn growl_tracks_sharp_at_the_bottom_and_flat_at_the_top() {
    let within = |cents: f64, (least, most): (f64, f64)| (least..most).contains(&cents);
    for uneven in [NONE, FULL] {
        let off = |note: f64| {
            let samples = heard(&a_growl(&[(growl::UNEVEN, whole(uneven))]), note);
            cents_between(hertz_near(&samples, frequency_of(note)), frequency_of(note))
        };
        let (lowest, tuned, highest) = (off(LOWEST_NOTE), off(TUNED_NOTE), off(HIGHEST_NOTE));
        assert!(within(lowest, LOWEST_SHARP), "{lowest:.1} ct");
        assert!(tuned.abs() < TUNED_WITHIN, "{tuned:.2} ct");
        assert!(within(highest, HIGHEST_FLAT), "{highest:.1} ct");
    }
}

/// The note a triangle's edge is heard at, A 3520; the band it is heard in, in hertz; and how many times more of its
/// energy than a clean triangle's stands there.
const A_3520: f64 = 105.0;
const EDGE_LOWEST: f64 = 5_000.0;
const EDGE_HIGHEST: f64 = 20_000.0;
const EDGE_STRONGER: f64 = 10.0;

/// The energy of a sound's even harmonics in the band of the triangle's edge, against its fundamental's: the lines
/// the spike sounds there, which a clean triangle, symmetric, has none of.
fn edge_share(samples: &[f64]) -> f64 {
    let fundamental = hertz_of(samples);
    let in_band = (1..)
        .map(|half| SECOND * half as f64 * fundamental)
        .skip_while(|hertz| *hertz < EDGE_LOWEST)
        .take_while(|hertz| *hertz < EDGE_HIGHEST);
    in_band.map(|hertz| squared(line_of(samples, hertz))).sum::<f64>()
        / squared(line_of(samples, fundamental))
}

/// A triangle at 3.5 kHz has its spike's edge: its band from 5 to 20 kHz sounds lines a clean triangle, Basic's, does
/// not, well over what that one sounds there.
#[test]
fn a_high_triangle_has_its_edge() {
    let triangle = [(growl::OSC1_WAVE, text(growl::TRIANGLE)), (growl::UNEVEN, whole(NONE))];
    let growl_edge = edge_share(&heard(&a_growl(&triangle), A_3520));
    let clean_edge = edge_share(&heard(&clean_triangle(), A_3520));
    assert!(growl_edge > EDGE_STRONGER * clean_edge, "{growl_edge} against {clean_edge}");
}

/// A clean triangle, Basic's, with no filter.
fn clean_triangle() -> Instrument {
    let basic_triangle = sound(&[(spec::WAVEFORM, text(spec::TRIANGLE))]);
    let basic =
        sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![basic_triangle]))]);
    instrument(sound(&[(OSCILLATORS, basic), (SoundWords::FILTER, typed(spec::NONE))]))
}

/// The note the Narrow pulse is heard widening at, C6 at 1 kHz, where its edges still reach full height; how much more
/// of the Square's fundamental it sounds there than at 220 Hz, at the least and at the most: as it widens from 9.2% to
/// about 10.5%, half the saw buffer's climb counted as high.
const C_1046: f64 = 84.0;
const LEAST_WIDENING: f64 = 1.10;
const MOST_WIDENING: f64 = 1.18;

/// The Narrow pulse is wider at 1 kHz than at 220 Hz: its fundamental, against the Square's at the same note, whose
/// width barely moves, grows as a pulse's does from about 9.2% to about 10.5% wide.
#[test]
fn the_narrow_pulse_widens_at_high_pitch() {
    let fundamental = |wave: &str, note: f64| {
        let samples = heard(&a_growl(&[(growl::OSC1_WAVE, text(wave))]), note);
        line_of(&samples, hertz_of(&samples))
    };
    let against_square =
        |note: f64| fundamental(growl::NARROW, note) / fundamental(growl::SQUARE, note);
    let widening = against_square(C_1046) / against_square(A_220);
    assert!((LEAST_WIDENING..MOST_WIDENING).contains(&widening), "{widening:.4}");
}

/// How long a drifting note is held, how long each stretch its pitch is read over lasts, in seconds; how far each
/// oscillator wanders at Drift's start, 15%, its spread at the least and the most and from its highest to its lowest, as the
/// published measurements over ten seconds, and at Drift 0%, at the most, in cents; and how alike the two oscillators' wanders
/// may be at the most.
const DRIFT_SECONDS: f64 = 10.0;
const DRIFT_STRETCH_SECONDS: f64 = 0.5;
const LEAST_DRIFT_CENTS: f64 = 0.6;
const MOST_DRIFT_CENTS: f64 = 1.6;
const LEAST_SWING_CENTS: f64 = 2.0;
const MOST_SWING_CENTS: f64 = 8.0;
const STILL_CENTS: f64 = 0.02;
const MOST_ALIKE: f64 = 0.9;

/// The pitch of a note in each stretch of its holding, in cents about its average.
fn wander(own: &[(&str, Data)]) -> Vec<f64> {
    let samples = heard_for(&a_growl(own), PITCH, DRIFT_SECONDS);
    let stretch = (DRIFT_STRETCH_SECONDS * RATE) as usize;
    let pitches: Vec<f64> = samples.chunks_exact(stretch).map(hertz_of).collect();
    let average = pitches.iter().sum::<f64>() / pitches.len() as f64;
    pitches.iter().map(|hertz| cents_between(*hertz, average)).collect()
}

/// The spread of values whose average is none: the root of their mean square.
fn deviation(values: &[f64]) -> f64 {
    (values.iter().map(|value| squared(*value)).sum::<f64>() / values.len() as f64).sqrt()
}

/// Drift at its start, 15%, moves each oscillator about 1 cent, from 2 to 8 cents from its highest to its lowest over ten seconds,
/// each on its own; at 0% neither moves.
#[test]
fn drift_moves_each_oscillator_on_its_own() {
    let osc1 = |drift: i128| wander(&[(growl::DRIFT, whole(drift))]);
    let osc2 = |drift: i128| {
        wander(&[
            (growl::DRIFT, whole(drift)),
            (growl::LEVEL1, whole(NONE)),
            (growl::LEVEL2, whole(STARTING_LEVEL)),
        ])
    };
    let (first, second) = (osc1(STARTING_DRIFT), osc2(STARTING_DRIFT));
    for wandered in [&first, &second] {
        let cents = deviation(wandered);
        assert!((LEAST_DRIFT_CENTS..MOST_DRIFT_CENTS).contains(&cents), "{cents:.2} ct");
        let (highest, lowest) =
            wandered.iter().fold((f64::MIN, f64::MAX), |(most, least), cents| {
                (most.max(*cents), least.min(*cents))
            });
        let swing = highest - lowest;
        assert!((LEAST_SWING_CENTS..MOST_SWING_CENTS).contains(&swing), "{swing:.2} ct");
    }
    let alike = first.iter().zip(&second).map(|(a, b)| a * b).sum::<f64>()
        / (deviation(&first) * deviation(&second) * first.len() as f64);
    assert!(alike < MOST_ALIKE, "the two wander alike: {alike:.2}");
    for still in [osc1(NONE), osc2(NONE)] {
        assert!(deviation(&still) < STILL_CENTS, "{:.3} ct", deviation(&still));
    }
}

/// Glide's time, in milliseconds; the notes slid between, C and the G over it; when the pitch is read after the G
/// starts and for how long, in seconds; how far under the G Osc 1 still is at the least, and how near the G Osc 2 is,
/// in cents.
const GLIDE_MS: i128 = 200;
const SLID_FROM: f64 = 48.0;
const SLID_TO: f64 = 55.0;
const READ_AFTER_SECONDS: f64 = 0.02;
const READ_FOR_SECONDS: f64 = 0.06;
const STILL_UNDER_CENTS: f64 = 100.0;
const JUMPED_WITHIN_CENTS: f64 = 15.0;

/// What an instrument gliding plays of C held, then G struck while C still sounds: the stretch read after G starts.
fn slid(own: &[(&str, Data)]) -> Vec<f64> {
    let mut gliding = growl_sound(own, spec::NONE);
    gliding.extend([(GLIDES, Data::Bool(true)), (spec::GLIDE, whole(GLIDE_MS))]);
    let mut engine = engine_of(&instrument(sound(&gliding)));
    let second = (SETTLING_SECONDS * RATE) as i64;
    engine.schedule(struck(SLID_FROM));
    engine.schedule(EngineEvent { sample: second, kind: NOTE_ON, ..struck(SLID_TO) });
    let read_from = second as usize + (READ_AFTER_SECONDS * RATE) as usize;
    let read_to = read_from + (READ_FOR_SECONDS * RATE) as usize;
    let (left, right) = rendered(&mut engine, read_to as i64);
    mono(&left, &right)[read_from..read_to].to_vec()
}

/// Glide on, Glide time 200 ms, C then G: Osc 1 slides to G while Osc 2 jumps to G at once.
#[test]
fn glide_slides_osc_one_while_osc_two_jumps() {
    let at_g = hertz_of(&heard(&a_growl(&[]), SLID_TO));
    let osc1 = hertz_of(&slid(&[]));
    let osc2_alone = [
        (growl::LEVEL1, whole(NONE)),
        (growl::LEVEL2, whole(STARTING_LEVEL)),
        (growl::DETUNE, whole(NONE)),
    ];
    let osc2 = hertz_of(&slid(&osc2_alone));
    assert!(
        cents_between(at_g, osc1) > STILL_UNDER_CENTS,
        "Osc 1 at {osc1:.1} Hz against {at_g:.1}"
    );
    assert!(
        cents_between(osc2, at_g).abs() < JUMPED_WITHIN_CENTS,
        "Osc 2 at {osc2:.1} Hz against {at_g:.1}"
    );
}

/// How long the second key is held before the pitches are read, in seconds, and how near a key's pitch each
/// oscillator must come, in cents.
const DUO_READ_SECONDS: f64 = 0.3;
const ON_ITS_KEY_CENTS: f64 = 15.0;

/// What an instrument plays of keys struck one after another, each held, then of keys let go one after another, each
/// a settling time after the last: the stretch read after the last, with Osc 1 alone or Osc 2 alone, in tune, as the
/// place asks.
fn keys_played(duo: Duo, alone: usize, keys: &[f64], let_go: &[f64]) -> Vec<f64> {
    let levels = [(STARTING_LEVEL, NONE), (NONE, STARTING_LEVEL)][alone];
    let own = [
        (growl::DUO, duo.to_data()),
        (growl::LEVEL1, whole(levels.0)),
        (growl::LEVEL2, whole(levels.1)),
        (growl::DETUNE, whole(NONE)),
    ];
    let mut engine = engine_of(&a_growl(&own));
    let apart = (SETTLING_SECONDS * RATE) as i64;
    let struck_keys = keys.iter().map(|key| (NOTE_ON, *key));
    let keys_up = let_go.iter().map(|key| (NOTE_OFF, *key));
    let events: Vec<(i64, f64)> = struck_keys.chain(keys_up).collect();
    for (place, (kind, key)) in events.iter().enumerate() {
        engine.schedule(EngineEvent { sample: place as i64 * apart, kind: *kind, ..struck(*key) });
    }
    let read_from = (events.len() as i64 * apart) as usize;
    let read_to = read_from + (DUO_READ_SECONDS * RATE) as usize;
    let (left, right) = rendered(&mut engine, read_to as i64);
    mono(&left, &right)[read_from..read_to].to_vec()
}

/// What an instrument plays of keys struck one after another and held, as `keys_played` hears them.
fn keys_held(duo: Duo, alone: usize, keys: &[f64]) -> Vec<f64> {
    keys_played(duo, alone, keys, &[])
}

/// Growl's Duo, off or on.
#[derive(Clone, Copy, PartialEq)]
enum Duo {
    Off,
    On,
}

impl Duo {
    /// The Duo setting's value as the sound's data holds it.
    fn to_data(self) -> Data {
        Data::Bool(self == Duo::On)
    }
}

/// The energy of a stretch of samples, each squared and summed.
fn energy_of_stretch(samples: &[f64]) -> f64 {
    samples.iter().copied().map(squared).sum()
}

/// Osc 1 alone and Osc 2 alone, as `keys_held` hears them; and the keys held, C and the G over it.
const OSC1: usize = 0;
const OSC2: usize = 1;
const C: f64 = SLID_FROM;
const G: f64 = SLID_TO;

/// Whether what an oscillator plays stands on a key: within ON_ITS_KEY_CENTS of Growl's Osc 1 alone on that key.
fn is_on_key(samples: &[f64], key: f64) -> bool {
    let alone = hertz_of(&heard(&a_growl(&[]), key));
    cents_between(hertz_of(samples), alone).abs() < ON_ITS_KEY_CENTS
}

/// Duo off, C and G held: one note sounds, both oscillators on the last key.
#[test]
fn with_duo_off_two_keys_held_sound_one_note() {
    assert!(is_on_key(&keys_held(Duo::Off, OSC1, &[C, G]), G), "Osc 1 on G");
    assert!(is_on_key(&keys_held(Duo::Off, OSC2, &[C, G]), G), "Osc 2 on G");
}

/// Duo on, C and G held in either order: Osc 1 plays G, the highest, and Osc 2 plays C, the lowest.
#[test]
fn with_duo_on_osc_one_plays_the_highest_key_and_osc_two_the_lowest() {
    for keys in [[C, G], [G, C]] {
        assert!(is_on_key(&keys_held(Duo::On, OSC1, &keys), G), "Osc 1 on G after {keys:?}");
        assert!(is_on_key(&keys_held(Duo::On, OSC2, &keys), C), "Osc 2 on C after {keys:?}");
    }
}

/// Duo on, one key held: both oscillators play it.
#[test]
fn with_duo_on_one_key_held_both_oscillators_play_it() {
    assert!(is_on_key(&keys_held(Duo::On, OSC1, &[C]), C), "Osc 1 on C");
    assert!(is_on_key(&keys_held(Duo::On, OSC2, &[C]), C), "Osc 2 on C");
}

/// Duo on, C and G held, either let go first, in either order struck: the one voice goes on, both oscillators on the
/// key still held.
#[test]
fn with_duo_on_letting_either_key_go_moves_both_oscillators_to_the_other() {
    for keys in [[C, G], [G, C]] {
        for (let_go, still_held) in [(G, C), (C, G)] {
            for alone in [OSC1, OSC2] {
                let samples = keys_played(Duo::On, alone, &keys, &[let_go]);
                assert!(
                    is_on_key(&samples, still_held),
                    "Osc {} on {still_held} after {keys:?}, {let_go} let go",
                    alone + 1
                );
            }
        }
    }
}

/// How much quieter than a held key the stretch after the last key is let go must be.
const LET_GO_QUIETER: f64 = 1e-6;

/// Duo on, C and G held: letting the last key go ends the voice, in either order.
#[test]
fn with_duo_on_letting_the_last_key_go_ends_the_voice() {
    let held = energy_of_stretch(&keys_held(Duo::On, OSC1, &[C, G]));
    for let_go in [[G, C], [C, G]] {
        let after = energy_of_stretch(&keys_played(Duo::On, OSC1, &[C, G], &let_go));
        assert!(after < held * LET_GO_QUIETER, "silent after {let_go:?} let go: {after} of {held}");
    }
}

/// How long after G starts C's end comes, in seconds: as live playback can land the end of a note a moment after the
/// start of the next written for one instant.
const END_LANDS_AFTER_SECONDS: f64 = 0.001;

/// Duo and Glide on, C then G played legato, C's end landing a moment after G's start, then G let go: the voice ends,
/// C's key having come up with its end.
#[test]
fn with_duo_and_glide_on_a_legato_key_let_go_comes_up() {
    let mut gliding = growl_sound(&[(growl::DUO, Duo::On.to_data())], spec::NONE);
    gliding.extend([(GLIDES, Data::Bool(true)), (spec::GLIDE, whole(GLIDE_MS))]);
    let mut engine = engine_of(&instrument(sound(&gliding)));
    let apart = (SETTLING_SECONDS * RATE) as i64;
    let g_struck = apart;
    let g_let_go = g_struck + apart;
    let read_from = g_let_go + apart;
    let read_to = read_from + (DUO_READ_SECONDS * RATE) as i64;
    let c_ends = g_struck + (END_LANDS_AFTER_SECONDS * RATE) as i64;
    engine.schedule(struck(C));
    engine.schedule(EngineEvent { sample: g_struck, ..struck(G) });
    engine.schedule(EngineEvent { sample: c_ends, kind: NOTE_OFF, ..struck(C) });
    engine.schedule(EngineEvent { sample: g_let_go, kind: NOTE_OFF, ..struck(G) });
    let (left, right) = rendered(&mut engine, read_to);
    let samples = mono(&left, &right);
    let held = energy_of_stretch(&samples[g_struck as usize..g_let_go as usize]);
    let after = energy_of_stretch(&samples[read_from as usize..read_to as usize]);
    assert!(after < held * LET_GO_QUIETER, "silent after G let go: {after} of {held}");
}

/// How many notes are struck, how much louder two saws in tune are on average than one, and how far apart the
/// loudest and quietest note's energy stands.
const NOTES_STRUCK: usize = 8;
const MIXED_LOUDER: f64 = 1.5;
const STARTS_APART: f64 = 1.5;

/// Each note starts the two oscillators at their own phases, seeded by the note, and two in tune mix with no lock: two
/// saws in tune are on average louder than one by as much as two unrelated waves, and each note sounds them at a
/// level of its own.
#[test]
fn each_note_starts_its_oscillators_apart_and_two_in_tune_mix() {
    let notes = [PITCH; NOTES_STRUCK];
    let energies = |own: &[(&str, Data)]| {
        let out = played_notes(&a_growl(own), &notes);
        let note = out.len() / notes.len();
        (0..notes.len()).map(|n| energy_of(&out[n * note..(n + 1) * note])).collect::<Vec<f64>>()
    };
    let in_tune = [(growl::DETUNE, whole(NONE)), (growl::LEVEL2, whole(STARTING_LEVEL))];
    let (one, two) = (energies(&[]), energies(&in_tune));
    let average = |energies: &[f64]| energies.iter().sum::<f64>() / energies.len() as f64;
    assert!(
        average(&two) > MIXED_LOUDER * average(&one),
        "{} against {}",
        average(&two),
        average(&one)
    );
    let spread =
        two.iter().copied().fold(f64::MIN, f64::max) / two.iter().copied().fold(f64::MAX, f64::min);
    assert!(spread > STARTS_APART, "each note starts the oscillators afresh: {spread}");
}

/// What an instrument plays of a note from its start, both sides summed, for some seconds.
fn from_start(instrument: &Instrument, pitch: f64, seconds: f64) -> Vec<f64> {
    let (left, right) = held_for(instrument, pitch, seconds);
    mono(&left, &right)
}

/// The stretch of a playing from one time to another, in seconds.
fn stretch(samples: &[f64], from: f64, to: f64) -> &[f64] {
    &samples[(from * RATE) as usize..(to * RATE) as usize]
}

/// How long a note's start is read, in seconds; how far from none a Narrow note's first 100 ms may average, as a share
/// of its loudest sample; the note FM is heard at, A 440, Osc 2 there too; how long each stretch its pitch is read over
/// lasts, the later starting 100 ms in, in seconds; and how near the two stretches' pitches must come, in cents.
const START_SECONDS: f64 = 0.1;
const MOST_THUMP: f64 = 0.02;
const A_440: f64 = 69.0;
const PITCH_STRETCH_SECONDS: f64 = 0.04;
const START_PITCH_WITHIN_CENTS: f64 = 50.0;

/// A Narrow-pulse note starts with no thump: its first 100 ms average none, as the circuit's couplings, always charged,
/// give (3724 A).
#[test]
fn a_narrow_note_starts_with_no_thump() {
    let narrow = a_growl(&[(growl::OSC1_WAVE, text(growl::NARROW))]);
    let start = from_start(&narrow, PITCH, START_SECONDS);
    let average = start.iter().sum::<f64>() / start.len() as f64;
    let loudest = start.iter().fold(0.0_f64, |most, sample| most.max(sample.abs()));
    assert!(average.abs() < MOST_THUMP * loudest, "{average:.4} against {loudest:.4}");
}

/// With FM at full and a Narrow Osc 2, Osc 1's pitch at the note's start is its pitch 100 ms later: no dip as the
/// couplings settle (3724 A).
#[test]
fn with_full_fm_and_a_narrow_osc_two_osc_one_starts_on_its_pitch() {
    let fm = a_growl(&[(growl::FM, whole(FULL)), (growl::OSC2_WAVE, text(growl::NARROW))]);
    let later_from = START_SECONDS;
    let samples = from_start(&fm, A_440, later_from + PITCH_STRETCH_SECONDS);
    let at_start = hertz_of(stretch(&samples, 0.0, PITCH_STRETCH_SECONDS));
    let later = hertz_of(stretch(&samples, later_from, later_from + PITCH_STRETCH_SECONDS));
    let apart = cents_between(at_start, later);
    assert!(apart.abs() < START_PITCH_WITHIN_CENTS, "{at_start:.1} Hz against {later:.1} Hz");
}

/// The notes the slewed waves are heard at, A 880 and C7 at 2 kHz; the saw's harmonic read at A 880, its 16th at 14
/// kHz, and how far at the least it stands under the 1/n of a jump, in decibels, as the published recordings soften
/// it; the band the pulses' edges are heard in, in hertz, and the share of the saw's energy there, against its
/// fundamental, that the Square's stands under; and the share of its swing at 220 Hz the Narrow pulse keeps at 2 kHz,
/// at the most.
const A_880: f64 = 81.0;
const C_2093: f64 = 96.0;
const SOFTENED_HARMONIC: f64 = 16.0;
const LEAST_SOFTENING_DB: f64 = 2.0;
const EDGE_BAND: (f64, f64) = (8_000.0, 20_000.0);
const EDGES_SOFTER: f64 = 0.25;
const NARROW_SWING_KEPT: f64 = 0.85;

/// The energy of a sound's harmonics in a band, against its fundamental's.
fn band_share(samples: &[f64], band: (f64, f64)) -> f64 {
    let fundamental = hertz_of(samples);
    let in_band = (1..)
        .map(|harmonic| harmonic as f64 * fundamental)
        .skip_while(|hertz| *hertz < band.0)
        .take_while(|hertz| *hertz < band.1);
    in_band.map(|hertz| squared(line_of(samples, hertz))).sum::<f64>()
        / squared(line_of(samples, fundamental))
}

/// A note of a wave on Osc 1 alone, held and heard.
fn wave_heard(wave: &str, note: f64) -> Vec<f64> {
    heard(&a_growl(&[(growl::OSC1_WAVE, text(wave))]), note)
}

/// A saw at 880 Hz has its top harmonics softened as the published recordings show, its buffer climbing back over
/// about 33 µs: its 16th harmonic stands more than 2 dB under a jump's 1/n (3725 A).
#[test]
fn a_high_saw_has_its_top_harmonics_softened() {
    let found = harmonic_decibels(&wave_heard(growl::SAW, A_880), SOFTENED_HARMONIC);
    let jump = -DECIBELS_A_DECADE * SOFTENED_HARMONIC.log10();
    assert!(found < jump - LEAST_SOFTENING_DB, "{found:.1} dB against {jump:.1} dB");
}

/// The pulses' edges, about 80 µs, are softened more than the saw's reset: at 880 Hz the Square's energy from 8 to 20
/// kHz, against its fundamental, stands under a quarter of the saw's (3725 A).
#[test]
fn the_pulse_edges_are_softened_more_than_the_saw() {
    let saw = band_share(&wave_heard(growl::SAW, A_880), EDGE_BAND);
    let square = band_share(&wave_heard(growl::SQUARE, A_880), EDGE_BAND);
    assert!(square < EDGES_SOFTER * saw, "{square:.5} against {saw:.5}");
}

/// How far a sound swings, from its highest sample to its lowest.
fn swing(samples: &[f64]) -> f64 {
    let (highest, lowest) = samples.iter().fold((f64::MIN, f64::MAX), |(most, least), sample| {
        (most.max(*sample), least.min(*sample))
    });
    highest - lowest
}

/// The Narrow pulse loses height above about 1.5 kHz, high for less time than an edge takes: at 2 kHz it swings under
/// 85% of its swing at 220 Hz (3725 A).
#[test]
fn the_narrow_pulse_loses_height_at_high_notes() {
    let low = swing(&wave_heard(growl::NARROW, A_220));
    let high = swing(&wave_heard(growl::NARROW, C_2093));
    assert!(high < NARROW_SWING_KEPT * low, "{high:.3} against {low:.3}");
}

/// The triangle's band from 5 to 20 kHz at 880 Hz, against a clean triangle's, at the least: its dip as wide as the
/// saw buffer's climb, where the latch's 3 µs gave 6.6 dB.
const EDGE_STRONGER_AT_880: f64 = 20.0;

/// The triangle dips through each climb of the saw's buffer, as wide as the saw's reset: at 880 Hz its band from 5 to
/// 20 kHz stands well over a clean triangle's, louder than the latch's own reset made it (3725 A).
#[test]
fn the_triangle_dips_as_wide_as_the_saws_reset() {
    let triangle = [(growl::OSC1_WAVE, text(growl::TRIANGLE)), (growl::UNEVEN, whole(NONE))];
    let growl_edge = edge_share(&heard(&a_growl(&triangle), A_880));
    let clean_edge = edge_share(&heard(&clean_triangle(), A_880));
    assert!(growl_edge > EDGE_STRONGER_AT_880 * clean_edge, "{growl_edge} against {clean_edge}");
}

/// Half the starting levels, as a percent; how far louder the starting levels must play than half of them, in
/// decibels, and how near: twice the level, as a sum the mixer passes as it is.
const HALF_LEVEL: i128 = 35;
const TWICE_DECIBELS: f64 = 6.0206;
const PASSED_WITHIN_DB: f64 = 0.1;

/// The level of a held note of two saws at both levels given, in decibels of its energy.
fn saws_decibels(level: i128) -> f64 {
    let own = [(growl::LEVEL1, whole(level)), (growl::LEVEL2, whole(level))];
    let energy: f64 = heard(&a_growl(&own), PITCH).iter().map(|s| squared(*s)).sum();
    DECIBELS_A_DECADE * energy.sqrt().log10()
}

/// At its starting levels the mixer passes the two saws as before, within 0.1 dB: they play twice as loud as at half
/// those levels (3726 A).
#[test]
fn the_mixer_passes_the_starting_levels_as_they_are() {
    let louder = saws_decibels(STARTING_LEVEL) - saws_decibels(HALF_LEVEL);
    assert!((louder - TWICE_DECIBELS).abs() < PASSED_WITHIN_DB, "{louder:.3} dB");
}

/// How many notes two triangles in tune are struck on, each at phases of its own; how far under its highest sample the
/// lowest may reach, at the most, at full levels on the note that swings most, as a share; and how near the two must
/// stand on that note at the starting levels.
const TRIANGLE_NOTES: usize = 16;
const UNEVEN_SIDES: f64 = 0.95;
const EVEN_SIDES_WITHIN: f64 = 0.03;

/// Each note's lowest sample against its highest, as a share, and its swing, of two triangles in tune at both levels
/// given.
fn triangles_sides(level: i128) -> Vec<(f64, f64)> {
    let own = [
        (growl::OSC1_WAVE, text(growl::TRIANGLE)),
        (growl::OSC2_WAVE, text(growl::TRIANGLE)),
        (growl::UNEVEN, whole(NONE)),
        (growl::DETUNE, whole(NONE)),
        (growl::LEVEL1, whole(level)),
        (growl::LEVEL2, whole(level)),
    ];
    let notes = [PITCH; TRIANGLE_NOTES];
    let out: Vec<f64> =
        played_notes(&a_growl(&own), &notes).iter().map(|s| f64::from(*s)).collect();
    let note = out.len() / notes.len();
    let sides = |played: &[f64]| {
        let (highest, lowest) = played
            .iter()
            .fold((f64::MIN, f64::MAX), |(most, least), s| (most.max(*s), least.min(*s)));
        (-lowest / highest, highest - lowest)
    };
    out.chunks_exact(note).map(sides).collect()
}

/// With both levels at 100% the mixer bends two triangles unevenly, its lower rail nearer: on the note where they swing
/// most, its lowest sample stands short of its highest, as a symmetric clip of two symmetric waves would never leave
/// it, where at the starting levels the two stand even (3726 A).
#[test]
fn the_mixer_bends_full_levels_unevenly() {
    let (starting, full) = (triangles_sides(STARTING_LEVEL), triangles_sides(FULL));
    let widest =
        (0..full.len()).max_by(|one, other| full[*one].1.total_cmp(&full[*other].1)).unwrap_or(0);
    let (bent, even) = (full[widest].0, starting[widest].0);
    assert!(bent < UNEVEN_SIDES, "at full: {bent:.3}");
    assert!((even - 1.0).abs() < EVEN_SIDES_WITHIN, "at the starting levels: {even:.3}");
}

/// How long a note's cycles are read, in seconds; Drift's middle, 50%; how much each cycle's length must change from
/// the last at Drift 50%, at the least, and at 0%, at the most, in samples; and how alike the two oscillators' changes
/// may be at the most.
const CYCLES_SECONDS: f64 = 1.0;
/// Two neighbors, the samples or cycles a change is read between.
const PAIR_LENGTH: usize = 2;
const MIDDLE_DRIFT: i128 = 50;
const LEAST_CYCLE_CHANGE: f64 = 0.08;
const STEADY_CYCLE_CHANGE: f64 = 0.03;
const MOST_ALIKE_CHANGES: f64 = 0.5;

/// How much each cycle's length, in samples, changes from the last's, of an oscillator alone at a Drift.
fn cycle_changes(drift: i128, alone: usize) -> Vec<f64> {
    let levels = [(STARTING_LEVEL, NONE), (NONE, STARTING_LEVEL)][alone];
    let own = [
        (growl::DRIFT, whole(drift)),
        (growl::DETUNE, whole(NONE)),
        (growl::LEVEL1, whole(levels.0)),
        (growl::LEVEL2, whole(levels.1)),
    ];
    let heard = heard_for(&a_growl(&own), PITCH, CYCLES_SECONDS + LOW_PASS_SETTLING_SECONDS);
    let times = rises(&near_its_fundamental(&heard, frequency_of(PITCH)));
    let lengths: Vec<f64> = times.windows(PAIR_LENGTH).map(|pair| pair[1] - pair[0]).collect();
    lengths.windows(PAIR_LENGTH).map(|pair| pair[1] - pair[0]).collect()
}

/// At Drift 0% each cycle is as long as the last; at 50% each cycle's length changes a little from the last, each
/// oscillator on its own (3727 A).
#[test]
fn drift_changes_each_cycles_length_on_each_oscillator_apart() {
    let steady = deviation(&cycle_changes(NONE, OSC1));
    assert!(steady < STEADY_CYCLE_CHANGE, "at 0%: {steady:.4} samples");
    let (first, second) = (cycle_changes(MIDDLE_DRIFT, OSC1), cycle_changes(MIDDLE_DRIFT, OSC2));
    for changes in [&first, &second] {
        let changed = deviation(changes);
        assert!(changed > LEAST_CYCLE_CHANGE, "at 50%: {changed:.4} samples");
    }
    let count = first.len().min(second.len());
    let alike = first[..count].iter().zip(&second[..count]).map(|(a, b)| a * b).sum::<f64>()
        / (deviation(&first[..count]) * deviation(&second[..count]) * count as f64);
    assert!(alike.abs() < MOST_ALIKE_CHANGES, "the two change alike: {alike:.2}");
}

/// The note the hum is read on, A6 at 1.76 kHz, whose cycles follow a 100 Hz movement closely; the hum's frequency
/// and one beside it where nothing moves the pitch, in hertz; and how many times the movement beside it the hum's must
/// stand at Drift 50%, at the least; and how many times the hum's movement at 0% the movement at 50% stands.
const A_1760: f64 = 93.0;
const HUM_HERTZ: f64 = 100.0;
const BESIDE_HUM_HERTZ: f64 = 130.0;
const HUM_HEARD: f64 = 5.0;
const NO_HUM_SHARE: f64 = 10.0;

/// How strongly a note's cycle lengths move at a frequency, from their cycles' times: the size of that frequency's
/// line in the lengths about their average.
fn cycles_line(times: &[f64], hertz: f64) -> f64 {
    let lengths: Vec<(f64, f64)> =
        times.windows(PAIR_LENGTH).map(|pair| (pair[0] / RATE, pair[1] - pair[0])).collect();
    let average = lengths.iter().map(|(_, length)| length).sum::<f64>() / lengths.len() as f64;
    let (real, imaginary) = lengths.iter().fold((0.0, 0.0), |(real, imaginary), (at, length)| {
        let turn = std::f64::consts::TAU * hertz * at;
        (real + (length - average) * turn.cos(), imaginary + (length - average) * turn.sin())
    });
    (squared(real) + squared(imaginary)).sqrt()
}

/// The hum's movement of a note of Osc 1 alone at a Drift, against the movement beside it.
fn hum_and_beside(drift: i128) -> (f64, f64) {
    let times = rises(&heard(&a_growl(&[(growl::DRIFT, whole(drift))]), A_1760));
    (cycles_line(&times, HUM_HERTZ), cycles_line(&times, BESIDE_HUM_HERTZ))
}

/// At Drift 50% a faint 100 Hz movement of the pitch is heard in each cycle's length, over the movement beside it; at
/// 0% there is none, a small share of it (3727 A).
#[test]
fn drift_hums_the_pitch_at_a_hundred_hertz() {
    let ((humming, beside), (still, _)) = (hum_and_beside(MIDDLE_DRIFT), hum_and_beside(NONE));
    assert!(humming > HUM_HEARD * beside, "at 50%: {humming:.3} against {beside:.3}");
    assert!(still * NO_HUM_SHARE < humming, "at 0%: {still:.3} against {humming:.3}");
}

/// The note a pulse's width is read at, A1 at 55 Hz, low enough that the buffer's climb widens it by under a tenth of
/// a percent; the play seed the tests of the units play by, and a second; the instrument slots a unit is heard in.
const A_55: f64 = 33.0;
const PLAY: u32 = 7;
const OTHER_PLAY: u32 = 8;
const FIRST_SLOT: usize = 0;
const SECOND_SLOT: usize = 1;
const SLOTS_READ: usize = 3;
/// The pulses and the widths the published measurements of three units give each, the narrowest and the widest; how
/// much wider the buffer's climb may make one at A1; and how far apart two units' widths must stand, at the least.
const PULSE_WIDTHS: [(&str, (f64, f64)); 3] =
    [(growl::SQUARE, (0.425, 0.495)), (growl::PULSE, (0.19, 0.21)), (growl::NARROW, (0.08, 0.09))];
const CLIMB_WIDENING: f64 = 0.001;
const WIDTHS_APART: f64 = 0.0005;
/// The harmonics a triangle's shape is read from, the second to the fifth; how far apart two oscillators' triangles
/// must stand at Uneven's start in the one that differs most, in decibels, and their lowest notes' tracking, in cents,
/// at the least.
const TRIANGLE_HARMONICS: [f64; 4] = [2.0, 3.0, 4.0, 5.0];
const TRIANGLES_APART_DB: f64 = 0.1;
const TRACKING_APART_CENTS: f64 = 0.5;

/// What the engine plays of a Growl in an instrument slot, in a play, as `a_growl` makes it: a note held for the
/// measured time past the settling, both sides summed.
fn heard_in(own: &[(&str, Data)], slot: usize, play: u32, pitch: f64) -> Vec<f64> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_play_seed(PlaySeed::new(play));
    engine.set_instrument(slot, Box::new(Patch::compiled(&sent_spec(&a_growl(own)), RATE)));
    engine.schedule(EngineEvent { instrument: slot, ..struck(pitch) });
    let end = ((SETTLING_SECONDS + MEASURED_SECONDS) * RATE) as i64;
    let (left, right) = rendered(&mut engine, end);
    mono(&left, &right).split_off((SETTLING_SECONDS * RATE) as usize)
}

/// One oscillator alone, Osc 1 or Osc 2, on a wave, in tune, still, at Uneven's start.
fn alone_on(wave: &str, alone: usize) -> Vec<(&'static str, Data)> {
    let levels = [(STARTING_LEVEL, NONE), (NONE, STARTING_LEVEL)][alone];
    let wave_setting = [growl::OSC1_WAVE, growl::OSC2_WAVE][alone];
    vec![
        (wave_setting, text(wave)),
        (growl::DETUNE, whole(NONE)),
        (growl::LEVEL1, whole(levels.0)),
        (growl::LEVEL2, whole(levels.1)),
        (growl::UNEVEN, whole(STARTING_UNEVEN)),
    ]
}

/// The harmonics a pulse's width is read from, the second and the fourth, which the coupling and the output's high pass
/// barely touch; and a quarter of a cycle, past which a pulse's fourth harmonic turns against its second.
const WIDTH_HARMONICS: (f64, f64) = (2.0, 4.0);
const QUARTER: f64 = 0.25;

/// The share of a cycle a pulse heard at a note is high, given the widths it may take, from its fourth harmonic against
/// its second, which for a pulse of width w stand as |cos(2 pi w)|, cos(2 pi w) itself under 0 for a pulse high more
/// than a quarter of the cycle: read from the lines, not the wave, which the output's high pass bends.
fn pulse_width(samples: &[f64], pitch: f64, widths: (f64, f64)) -> f64 {
    let fundamental = hertz_near(samples, frequency_of(pitch));
    let (lower, higher) = WIDTH_HARMONICS;
    let ratio = line_of(samples, higher * fundamental) / line_of(samples, lower * fundamental);
    let signed = if widths.0 > QUARTER { -ratio } else { ratio };
    signed.acos() / std::f64::consts::TAU
}

/// The widths a pulse wave may take, as the published measurements give them.
fn widths_of(wave: &str) -> (f64, f64) {
    PULSE_WIDTHS.iter().find(|(name, _)| *name == wave).expect("a pulse wave").1
}

/// A pulse wave's width as one oscillator of the Growl in a slot and a play plays it, at A1.
fn width_in(wave: &str, alone: usize, slot: usize, play: u32) -> f64 {
    pulse_width(&heard_in(&alone_on(wave, alone), slot, play, A_55), A_55, widths_of(wave))
}

/// The two oscillators of one Growl, on the same wave and note, differ slightly, as two circuits' do: their Square's
/// widths, their triangles' second harmonics and how sharp their lowest notes play (3728 A).
#[test]
fn growls_two_oscillators_differ_slightly_in_width_triangle_and_tracking() {
    let square_range = PULSE_WIDTHS[0].1;
    let widths = [OSC1, OSC2].map(|alone| width_in(growl::SQUARE, alone, FIRST_SLOT, PLAY));
    let apart = (widths[0] - widths[1]).abs();
    assert!(apart > WIDTHS_APART, "{widths:?}");
    assert!(apart < square_range.1 - square_range.0, "{widths:?}");
    let triangles = [OSC1, OSC2].map(|alone| {
        let samples = heard_in(&alone_on(growl::TRIANGLE, alone), FIRST_SLOT, PLAY, A_220);
        TRIANGLE_HARMONICS.map(|harmonic| harmonic_decibels(&samples, harmonic))
    });
    let triangles_apart = triangles[0]
        .iter()
        .zip(&triangles[1])
        .fold(0.0_f64, |most, (first, second)| most.max((first - second).abs()));
    assert!(triangles_apart > TRIANGLES_APART_DB, "{triangles:?} dB");
    assert!(triangles_apart < UNEVEN_WITHIN, "{triangles:?} dB");
    let lowest = [OSC1, OSC2].map(|alone| {
        let samples = heard_in(&alone_on(growl::SAW, alone), FIRST_SLOT, PLAY, LOWEST_NOTE);
        cents_between(hertz_near(&samples, frequency_of(LOWEST_NOTE)), frequency_of(LOWEST_NOTE))
    });
    assert!((lowest[0] - lowest[1]).abs() > TRACKING_APART_CENTS, "{lowest:?} ct");
}

/// Two Growl instruments in one play are two units: the same oscillator's Square is a different width in each.
#[test]
fn two_growl_instruments_are_two_units() {
    let [first, second] =
        [FIRST_SLOT, SECOND_SLOT].map(|slot| width_in(growl::SQUARE, OSC1, slot, PLAY));
    assert!((first - second).abs() > WIDTHS_APART, "{first} against {second}");
}

/// Every unit's pulses keep within the widths the published measurements give over three units: each pulse of each
/// oscillator, in each of three instruments.
#[test]
fn every_growl_units_pulses_keep_within_the_measured_widths() {
    for (wave, (least, most)) in PULSE_WIDTHS {
        for (slot, alone) in (0..SLOTS_READ).flat_map(|slot| [(slot, OSC1), (slot, OSC2)]) {
            let width = width_in(wave, alone, slot, PLAY);
            let is_within = (least..most + CLIMB_WIDENING).contains(&width);
            assert!(is_within, "{wave}, slot {slot}, oscillator {alone}: {width:.4}");
        }
    }
}

/// Each play draws its own units: one instrument in two plays sounds a different width.
#[test]
fn each_play_draws_its_own_growl_units() {
    let [first, second] =
        [PLAY, OTHER_PLAY].map(|play| width_in(growl::SQUARE, OSC1, FIRST_SLOT, play));
    assert!((first - second).abs() > WIDTHS_APART, "{first} against {second}");
}

/// A play's seed fixes its units: one instrument in one play sounds the same twice, sample for sample, as the tests
/// and the export comparisons need.
#[test]
fn one_play_seed_plays_the_same_growl_units_again() {
    let played = || heard_in(&alone_on(growl::SQUARE, OSC1), FIRST_SLOT, PLAY, A_55);
    assert_eq!(played(), played());
}
