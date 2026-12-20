// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space measured alone: its level, its decays and swells, its hold and kill, its shimmer and its safety.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::word::ClosedSet;

use super::*;
use crate::dsp::resample::StereoPair;
use crate::dsp::spectrum::harmonic_share;
use crate::dsp::testing::{decibels, plucked_level, rms, sine, RATE, SECOND, TENTH_SECOND};
use crate::dsp::{Random, DECIBELS_A_POWER_DECADE, DECIBEL_BASE, HALF, PERCENT};
use crate::effects::knobs::{Knob, KNOB_COUNT};
use crate::effects::{reverb1, reverb2, REVERB_NOTES_DECIBELS, REVERB_NOTES_NEAR};

/// How many frames the level is read over a second, each 50 ms.
const FRAMES_A_SECOND: usize = 20;
const FRAME: usize = SECOND / FRAMES_A_SECOND;
const SEED: u64 = 7;
const OTHER_SEED: u64 = 8;
const BURST_HERTZ: f64 = 1_000.0;
/// The tones a test plays: the A under middle C's octave, and the A above it.
const LOW_TONE_HERTZ: f64 = 220.0;
const TONE_HERTZ: f64 = 440.0;
/// The decibels a decay is measured by, and the share of what is set a measure may stray by.
const DECAY_DECIBELS: f64 = 60.0;
const NEAR_SHARE: f64 = 0.1;
/// Below this a frame is silence, left out of a measure.
const SILENT_DECIBELS: f64 = -150.0;
/// A short Decay and the longest, in milliseconds; the least Size and full Shimmer, in percent.
const SHORT_DECAY: i64 = 3_000;
const LONGEST_DECAY: i64 = 120_000;
const LEAST_SIZE: i64 = 5;
const FULL: i64 = PERCENT as i64;

/// Texture Space with the settings given and every other at its default, seeded.
fn space(pairs: &[(&str, Data)]) -> TextureSpace {
    let data = Data::map_of(pairs.to_vec());
    let mut space = TextureSpace::compiled(&TextureSpaceEffect::from_data(&data), RATE);
    space.seed(SEED);
    space
}

/// A Decay's value, in milliseconds, below zero for a swell.
fn decay(milliseconds: i64) -> (&'static str, Data) {
    (constants::DECAY, Data::whole(milliseconds))
}

/// What it plays on each side for a sound fed into both sides, sample by sample.
fn played(
    space: &mut TextureSpace,
    samples: usize,
    mut sound: impl FnMut(usize) -> f64,
) -> Vec<StereoPair> {
    (0..samples)
        .map(|place| {
            let sample = sound(place);
            space.process(StereoPair { left: sample, right: sample })
        })
        .collect()
}

/// Silence, a sample at a time.
fn silence(_place: usize) -> f64 {
    0.0
}

/// A short burst of a tone, a frame long, then silence.
fn burst(place: usize) -> f64 {
    if place < FRAME {
        sine(BURST_HERTZ, 1.0, place)
    } else {
        0.0
    }
}

/// A tone at half scale for some samples, then silence.
fn tone_for(hertz: f64, samples: usize) -> impl Fn(usize) -> f64 {
    move |place| if place < samples { sine(hertz, HALF, place) } else { 0.0 }
}

/// Seeded noise at a level for a number of samples, then silence.
fn noise(samples: usize, level: f64) -> impl FnMut(usize) -> f64 {
    let mut random = Random::new(SEED);
    move |place| if place < samples { level * random.between(-1.0, 1.0) } else { 0.0 }
}

/// The left side of a playing.
fn left_of(playing: &[StereoPair]) -> Vec<f32> {
    playing.iter().map(|sides| sides.left as f32).collect()
}

/// Each frame's level on the left, in decibels.
fn frame_levels(playing: &[StereoPair]) -> Vec<f64> {
    playing.chunks(FRAME).map(|frame| decibels(rms(&left_of(frame)))).collect()
}

/// Each window's level over both sides, in decibels: the mean of their powers.
fn window_levels(playing: &[StereoPair], window: usize) -> Vec<f64> {
    let sides = 2;
    playing
        .chunks(window)
        .map(|frame| {
            let power: f64 =
                frame.iter().map(|pair| pair.left * pair.left + pair.right * pair.right).sum();
            DECIBELS_A_POWER_DECADE * (power / (sides * frame.len()) as f64).log10()
        })
        .collect()
}

/// The loudest of some levels.
fn loudest(levels: &[f64]) -> f64 {
    levels.iter().copied().fold(f64::MIN, f64::max)
}

/// The decay a stretch of frame levels falls at, in seconds to fall 60 dB, by the straight line through them, the
/// frames from the first of silence on left out.
fn measured_decay(levels: &[f64]) -> f64 {
    let levels: Vec<f64> =
        levels.iter().copied().take_while(|level| *level > SILENT_DECIBELS).collect();
    let count = levels.len() as f64;
    let times: Vec<f64> = (0..levels.len()).map(|frame| (frame * FRAME) as f64 / RATE).collect();
    let mean_time = times.iter().sum::<f64>() / count;
    let mean_level = levels.iter().sum::<f64>() / count;
    let rise: f64 = times
        .iter()
        .zip(&levels)
        .map(|(time, level)| (time - mean_time) * (level - mean_level))
        .sum();
    let run: f64 = times.iter().map(|time| (time - mean_time) * (time - mean_time)).sum();
    -DECAY_DECIBELS / (rise / run)
}

/// The time from the start to the middle of the loudest frame, in seconds.
fn peak_seconds(levels: &[f64]) -> f64 {
    let loudest = levels
        .iter()
        .enumerate()
        .max_by(|first, second| first.1.total_cmp(second.1))
        .map_or(0, |(frame, _)| frame);
    (loudest as f64 + HALF) * FRAME as f64 / RATE
}

/// The knobs moved, Hold or Kill switched on by the Mod Matrix, or none.
fn moved(knob: Option<Knob>) -> [f64; KNOB_COUNT] {
    let mut moves = [0.0; KNOB_COUNT];
    if let Some(knob) = knob {
        moves[knob.index()] = 1.0;
    }
    moves
}

/// At its defaults it plays short plucked notes at the reverbs' one level, so that a Mix means about as much reverb
/// as it does for the other reverbs.
#[test]
fn it_plays_plucked_notes_at_the_reverbs_one_level() {
    let mut space = space(&[]);
    let level = plucked_level(|sides| space.process(sides));
    assert!((level - REVERB_NOTES_DECIBELS).abs() < REVERB_NOTES_NEAR, "{level:.1} dB");
}

/// A Decay of 5 s and of 60 s, with no damping, measure within a tenth of what is set, read after their first second.
#[test]
fn a_decay_measures_as_set() {
    let (five_seconds, sixty_seconds) = (5_000, 60_000);
    let (shorter_run, longer_run) = (4, 30);
    for (milliseconds, seconds) in [(five_seconds, shorter_run), (sixty_seconds, longer_run)] {
        let mut space = space(&[decay(milliseconds), (constants::DAMPING, Data::whole(0))]);
        let playing = played(&mut space, seconds * SECOND, noise(FRAME, 1.0));
        let measured = measured_decay(&window_levels(&playing, FRAME)[FRAMES_A_SECOND..]);
        let set = milliseconds as f64 / MILLISECONDS_A_SECOND as f64;
        assert!((measured / set - 1.0).abs() < NEAR_SHARE, "{set} s set, {measured:.2} s measured");
    }
}

/// A short note at the defaults rings about 10 s and fades: under 30 dB down from its loudest 3 s after the note, and
/// over 30 dB down 7 s after it.
#[test]
fn a_short_note_at_the_defaults_rings_about_ten_seconds() {
    let mut space = space(&[]);
    let (run, still_heard, fading) = (8, 3, 7);
    let levels = frame_levels(&played(&mut space, run * SECOND, burst));
    let at = |second: usize| loudest(&levels) - levels[second * FRAMES_A_SECOND];
    let down = 30.0;
    assert!(at(still_heard) < down, "{:.1} dB down at {still_heard} s", at(still_heard));
    assert!(at(fading) > down, "{:.1} dB down at {fading} s", at(fading));
}

/// A swell of 2 s peaks about 2 s after the note, within a tenth, its energy more before its peak than after; with
/// Sync, a swell of a whole note at 120 beats a minute does the same, landing on the beat.
#[test]
fn a_swell_peaks_about_its_time_after_the_note() {
    let (two_seconds, swell_milliseconds, whole_note_sixteenths) = (2.0, -2_000, -16);
    let free = space(&[decay(swell_milliseconds)]);
    let mut synced = space(&[
        (constants::SYNC, Data::Bool(true)),
        (constants::SYNCED_DECAY, Data::whole(whole_note_sixteenths)),
    ]);
    let tempo = 120.0;
    synced.set_tempo(tempo);
    let run = 4;
    for mut swelling in [free, synced] {
        let levels = frame_levels(&played(&mut swelling, run * SECOND, burst));
        let peak = peak_seconds(&levels);
        assert!((peak / two_seconds - 1.0).abs() < NEAR_SHARE, "peaks at {peak:.2} s");
        let peak_frame = (peak * RATE) as usize / FRAME;
        let power = |levels: &[f64]| {
            levels
                .iter()
                .map(|level| DECIBEL_BASE.powf(level / DECIBELS_A_POWER_DECADE))
                .sum::<f64>()
        };
        assert!(power(&levels[..peak_frame]) > power(&levels[peak_frame..]));
    }
}

/// Hold keeps the tail's level for 30 s, within a decibel of where it stood a second after holding, while the sound
/// goes on moving; let go, it decays again.
#[test]
fn hold_keeps_the_tails_level_while_it_moves_and_off_it_decays() {
    let mut space = space(&[decay(SHORT_DECAY)]);
    played(&mut space, SECOND, noise(SECOND, HALF));
    space.move_knobs(&moved(Some(Knob::Hold)));
    let (held_seconds, later_second, let_go_seconds) = (30, 20, 4);
    let held = played(&mut space, held_seconds * SECOND, silence);
    let levels = window_levels(&held, SECOND);
    let start = levels[1];
    let near = 1.0;
    for (second, level) in levels.iter().enumerate().skip(1) {
        assert!((level - start).abs() < near, "{level:.2} dB at {second} s, {start:.2} at first");
    }
    let first = left_of(&held[SECOND..SECOND + TENTH_SECOND]);
    let later_start = later_second * SECOND;
    let later = left_of(&held[later_start..later_start + TENTH_SECOND]);
    let apart: Vec<f32> = first.iter().zip(&later).map(|(one, other)| one - other).collect();
    assert!(rms(&apart) > rms(&first) * HALF, "the held sound moves");
    space.move_knobs(&moved(None));
    let let_go = window_levels(&played(&mut space, let_go_seconds * SECOND, silence), SECOND);
    let most_fallen = 30.0;
    let fallen = start - let_go[let_go.len() - 1];
    assert!(fallen > most_fallen, "{fallen:.1} dB fallen");
}

/// While Kill is on no new note gets in, and the tail already there goes on dying away: killed, a note played into it
/// leaves what it plays the tail alone, within a twentieth of the note's own reverb.
#[test]
fn kill_lets_no_new_note_in_while_the_tail_goes_on() {
    let short = || space(&[decay(SHORT_DECAY)]);
    let (mut open, mut killed, mut alone) = (short(), short(), short());
    for space in [&mut open, &mut killed, &mut alone] {
        played(space, SECOND, burst);
    }
    killed.move_knobs(&moved(Some(Knob::Kill)));
    // The note starts a tenth of a second after Kill, once the feed has closed.
    let note = |place: usize| {
        if (TENTH_SECOND..SECOND).contains(&place) {
            sine(TONE_HERTZ, 1.0, place)
        } else {
            0.0
        }
    };
    let run = 2 * SECOND;
    let with_note = left_of(&played(&mut open, run, note));
    let without = left_of(&played(&mut killed, run, note));
    let only_tail = left_of(&played(&mut alone, run, silence));
    let apart: Vec<f32> = without.iter().zip(&only_tail).map(|(one, other)| one - other).collect();
    let share = 0.05;
    assert!(rms(&without) > 0.0, "the tail goes on");
    assert!(rms(&apart) < rms(&with_note) * share, "the note gets in: {}", rms(&apart));
}

/// Shimmer at full and an octave up raises an octave layer through the tail: of a 220 Hz tone's tail, five times as
/// much lies at its octaves as without shimmer.
#[test]
fn shimmer_raises_an_octave_layer_through_the_tail() {
    let (tone_seconds, tail_from, tail_to) = (2, 3, 5);
    let octaves = [2, 4];
    let ten_seconds = 10_000;
    let tail_of = |shimmer: i64| {
        let mut space = space(&[decay(ten_seconds), (constants::SHIMMER, Data::whole(shimmer))]);
        let playing =
            played(&mut space, tail_to * SECOND, tone_for(LOW_TONE_HERTZ, tone_seconds * SECOND));
        let left: Vec<f64> =
            playing[tail_from * SECOND..tail_to * SECOND].iter().map(|sides| sides.left).collect();
        harmonic_share(&left, SECOND, LOW_TONE_HERTZ as usize, &octaves)
    };
    let (plain, shimmering) = (tail_of(0), tail_of(FULL));
    let more = 5.0;
    assert!(shimmering > plain * more, "{shimmering:.3} against {plain:.3}");
}

/// At every interval and at full shimmer, at the least size and the longest decay, the level never climbs more than a
/// decibel above where it stood when the sound stopped, read a quarter second at a time; and with the hold switched on
/// and off every second under input at twice full scale, every sample stays finite and under 100.
#[test]
fn the_level_never_climbs_and_the_tail_stays_bounded() {
    let shimmering = |interval: &str| {
        space(&[
            decay(LONGEST_DECAY),
            (constants::SHIMMER, Data::whole(FULL)),
            (constants::INTERVAL, Data::from(interval)),
            (constants::SIZE, Data::whole(LEAST_SIZE)),
        ])
    };
    let (quarters, run, climb) = (4, 20, 1.0);
    let window = SECOND / quarters;
    for interval in ShimmerInterval::WORDS {
        let mut space = shimmering(interval);
        let levels = window_levels(&played(&mut space, run * SECOND, noise(SECOND, HALF)), window);
        let stopped = levels[SECOND / window];
        let highest = loudest(&levels[SECOND / window..]);
        assert!(highest < stopped + climb, "{interval}: {highest:.1} dB over {stopped:.1}");
    }
    let mut space = shimmering(constants::OCTAVE_UP);
    let (twice_full, low_hertz, bound) = (2.0, 97.0, 100.0);
    let loud =
        |place: usize| sine(BURST_HERTZ, twice_full, place) + sine(low_hertz, twice_full, place);
    for second in 0..run {
        let every_other = 2;
        let knob = second.is_multiple_of(every_other).then_some(Knob::Hold);
        space.move_knobs(&moved(knob));
        for sides in played(&mut space, SECOND, |place| loud(place + second * SECOND)) {
            assert!(sides.left.is_finite() && sides.left.abs() < bound, "{}", sides.left);
        }
    }
}

/// From rest, silence in gives exact silence out, at the defaults, held and at full shimmer; after a sound, the tail
/// falls under 120 dB down once it ends.
#[test]
fn silence_stays_silent_and_a_tail_ends() {
    for pairs in [
        vec![],
        vec![(constants::HOLD, Data::Bool(true))],
        vec![(constants::SHIMMER, Data::whole(FULL))],
    ] {
        let mut space = space(&pairs);
        let playing = played(&mut space, SECOND, silence);
        assert!(playing.iter().all(|sides| sides.left == 0.0 && sides.right == 0.0));
    }
    let (one_second, run, unheard) = (1_000, 4, -120.0);
    let mut space = space(&[decay(one_second)]);
    let levels = frame_levels(&played(&mut space, run * SECOND, burst));
    let last = levels[levels.len() - 1];
    assert!(last < unheard, "{last:.1} dB");
}

/// The same settings and seed play alike every time; another instrument's seed plays differently.
#[test]
fn it_repeats_exactly_and_two_instruments_move_differently() {
    let run = |seed: u64| {
        let mut space = space(&[]);
        space.seed(seed);
        played(&mut space, SECOND, burst).iter().map(|sides| sides.left).collect::<Vec<f64>>()
    };
    assert_eq!(run(SEED), run(SEED));
    assert_ne!(run(SEED), run(OTHER_SEED));
}

/// Its two sides summed, at the level that keeps the power of sides unlike each other, lose less than 3 dB against
/// either side alone: half its lines are heard alike on both sides.
#[test]
fn its_mono_sum_keeps_its_level() {
    let mut space = space(&[]);
    let run = 3;
    let playing = played(&mut space, run * SECOND, burst);
    let fold = std::f64::consts::FRAC_1_SQRT_2;
    let sum: Vec<f32> =
        playing.iter().map(|sides| ((sides.left + sides.right) * fold) as f32).collect();
    let most = 3.0;
    let lost = decibels(rms(&left_of(&playing))) - decibels(rms(&sum));
    assert!(lost < most, "{lost:.1} dB");
}

/// At its defaults it is unlike both other reverbs at theirs: its tail rings over twice as long.
#[test]
fn it_is_unlike_the_other_reverbs() {
    let seconds = 4;
    let run = seconds * SECOND;
    let mut space = space(&[]);
    let own = measured_decay(&frame_levels(&played(&mut space, run, burst))[FRAMES_A_SECOND..]);
    for name in [reverb1::constants::NAME, reverb2::constants::NAME] {
        let mut reverb =
            crate::effects::compiled_effect(&[(crate::constants::spec::EFFECT, Data::from(name))]);
        let mut left: Vec<f32> = (0..run).map(|place| burst(place) as f32).collect();
        let mut right = left.clone();
        reverb.apply_stereo(&mut left, &mut right);
        let playing: Vec<StereoPair> =
            left.iter().map(|sample| StereoPair { left: *sample as f64, right: 0.0 }).collect();
        let theirs = measured_decay(&frame_levels(&playing)[FRAMES_A_SECOND..]);
        let times = 2.0;
        assert!(own > theirs * times, "{name}: {own:.1} s against {theirs:.1} s");
    }
}
