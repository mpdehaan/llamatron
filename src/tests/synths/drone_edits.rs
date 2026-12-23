// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's settings changed while its note sounds, as playback writes the sound and the engine takes each edit: no
//! setting, choice or count, the sub's octave among them, is heard as a step or takes the sound past its own level.

use llamatron_backend::engine::EngineEvent;
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::sent_spec;

use crate::synths::drone::a_drone;
use crate::synths::testing::{
    edit_turns, energy_of, engine_of, struck, text, whole, with_sound, EditPlayings, EditTurns,
    CHUNK, EDITED_AT, PITCH, RATE,
};
use crate::synths::tried::{every_tried_setting, TriedRow};

/// How long a note is held past an edit, in samples.
const HELD_PAST_EDIT: usize = 20 * CHUNK;
const FULL: i128 = 100;
const HALF: i128 = 50;

/// The left and the right.
pub(super) const SIDES: usize = 2;

/// The test note held up to a sample while one instrument plays, and each edit that makes it another taken by the
/// engine at its own sample, as playback sends them: its left and right.
pub(super) fn held_through_edits(
    first: &Instrument,
    edits: &[(usize, &Instrument)],
    end: usize,
) -> [Vec<f32>; SIDES] {
    played_through_edits(vec![struck(PITCH)], first, edits, end)
}

/// Some events played up to a sample as `held_through_edits` plays its note.
pub(super) fn played_through_edits(
    events: Vec<EngineEvent>,
    first: &Instrument,
    edits: &[(usize, &Instrument)],
    end: usize,
) -> [Vec<f32>; SIDES] {
    let mut engine = engine_of(first);
    for event in events {
        engine.schedule(event);
    }
    let (mut lefts, mut rights) = (Vec::new(), Vec::new());
    let stretches = edits.iter().map(|(sample, after)| (*sample, Some(*after)));
    for (stretch_end, after) in stretches.chain([(end, None)]) {
        while lefts.len() < stretch_end {
            let frames = CHUNK.min(stretch_end - lefts.len());
            let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
            engine.render(lefts.len() as i64, &mut left, &mut right);
            lefts.extend(left);
            rights.extend(right);
        }
        if let Some(after) = after {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
    }
    [lefts, rights]
}

/// The left and right of a note through an edit, and of the note as it plays without the edit and as the edit leaves it
/// from the start.
struct HeldEdit {
    edited: [Vec<f32>; SIDES],
    unedited: [Vec<f32>; SIDES],
    edited_alone: [Vec<f32>; SIDES],
    edit: usize,
}

impl HeldEdit {
    /// A note held while one instrument plays, the edit that makes it another taken at a sample.
    fn played(before: &Instrument, after: &Instrument, edit: usize) -> HeldEdit {
        let end = edit + HELD_PAST_EDIT;
        HeldEdit {
            edited: held_through_edits(before, &[(edit, after)], end),
            unedited: held_through_edits(before, &[], end),
            edited_alone: held_through_edits(after, &[], end),
            edit,
        }
    }

    /// How sharply each side turns about the edit.
    fn turns(&self) -> [EditTurns; SIDES] {
        std::array::from_fn(|side| {
            edit_turns(&EditPlayings {
                edited: &self.edited[side],
                unedited: &self.unedited[side],
                edited_alone: &self.edited_alone[side],
                edit: self.edit,
            })
        })
    }

    /// How high the sound reaches past the edit, as a share of how high either sound alone does over the whole note, and
    /// how much of the quieter sound's energy it has there.
    fn level(&self) -> (f64, f64) {
        let peak = |sides: &[Vec<f32>; SIDES], from: usize| {
            let samples = sides.iter().flat_map(|side| &side[from..]);
            f64::from(samples.fold(0.0_f32, |most, sample| most.max(sample.abs())))
        };
        let energy = |sides: &[Vec<f32>; SIDES]| -> f64 {
            sides.iter().map(|side| energy_of(&side[self.edit..])).sum()
        };
        let highest = peak(&self.unedited, 0).max(peak(&self.edited_alone, 0));
        let quieter = energy(&self.unedited).min(energy(&self.edited_alone));
        (peak(&self.edited, self.edit) / highest, energy(&self.edited) / quieter)
    }
}

/// How many half cycles of Osc 1 the sub's octave is changed at, one after another: as many as the lower sub's cycle has.
const HALF_CYCLES: usize = 8;
/// The most the sub turns or reaches past what it does alone, as a share of it, and the least of its energy it has.
const NO_MORE: f64 = 1.05;
const LEAST_ENERGY: f64 = 0.5;

/// The sub alone, the low-pass closed on the rest, an octave or two under Osc 1.
fn sub_alone(octave: &str) -> Instrument {
    let longest_tenths = 450;
    a_drone(&[
        (drone::SUB, whole(FULL)),
        (drone::SUB_OCTAVE, text(octave)),
        (drone::ENV_AMOUNT, whole(FULL)),
        (drone::ENV_TIME, whole(longest_tenths)),
        (drone::DRIFT, whole(0)),
        (drone::RASP, whole(0)),
    ])
}

/// The sub's octave changed either way while a note sounds, at every half cycle of Osc 1 the lower sub's cycle has: the
/// sub plays on, no louder than it plays alone and turning no sharper than its own edges.
#[test]
fn the_subs_octave_changed_under_a_held_note_makes_no_step_at_any_of_its_cycles() {
    let half_cycle = (RATE / frequency_of(PITCH) / 2.0) as usize;
    let (one, two) = (drone::OCTAVE_DOWN, drone::TWO_OCTAVES_DOWN);
    for (from, to) in [(two, one), (one, two)] {
        let (before, after) = (sub_alone(from), sub_alone(to));
        for place in 0..HALF_CYCLES {
            let held = HeldEdit::played(&before, &after, EDITED_AT + place * half_cycle);
            let (peak, energy) = held.level();
            assert!(peak < NO_MORE, "{to} at {place}: {peak} times its level");
            assert!(energy > LEAST_ENERGY, "{to} at {place}: {energy} of its energy");
            for turns in held.turns() {
                let (across, alone) = (turns.across, turns.alone);
                assert!(across < NO_MORE * alone, "{to} at {place}: {across} against {alone}");
            }
        }
    }
}

/// How often and how far apart, in samples, each setting is edited, about an eighth of a second apart, so that the edits
/// fall in and between the pulses of the sweep's two seconds.
const EDITS: usize = 8;
const EDITS_APART: usize = 6_001;
/// The highest an edited note reaches past either sound alone, as a share of it: a band that rings on from where it stood.
const HIGHEST: f64 = 2.0;

/// The settings that leave a Drone no sharp edge and no movement of its own, so that a step would be heard: triangles,
/// neither roughened nor driven, through a clean band ringing low, and still, but for the part a setting belongs to.
fn smooth_settings(setting: &str) -> Vec<(&'static str, Data)> {
    let (two_seconds_tenths, low_hertz) = (20, 60);
    let part_of = |settings: &[&str]| whole(if settings.contains(&setting) { FULL } else { 0 });
    let pulses = [drone::PULSES, drone::SWELL, drone::ACCENT, drone::SPEED];
    vec![
        (drone::SHAPE1, whole(0)),
        (drone::SHAPE2, whole(0)),
        (drone::RASP, whole(0)),
        (drone::DIRT, whole(0)),
        (drone::BAND, text(drone::CLEAN)),
        (drone::RESO, whole(FULL)),
        (drone::FREQ, whole(low_hertz)),
        (drone::HOWL, whole(0)),
        (drone::SUB, whole(0)),
        (drone::DRIFT, whole(0)),
        (drone::SPEED, whole(two_seconds_tenths)),
        (drone::SWELL, whole(HALF)),
        (drone::PULSE_AMOUNT, part_of(&pulses)),
        (drone::SPACING, part_of(&pulses)),
        (drone::TALK, part_of(&pulses)),
        (drone::ENV_AMOUNT, part_of(&[drone::ENV_LEAN, drone::ENV_TIME])),
        (drone::SWEEP, part_of(&[drone::SWEEP_SHAPE])),
    ]
}

/// A trial's instrument with every setting but its own set so that nothing hides a step.
fn smoothed(tried: &TriedRow, setting: &str, value: &PlainValue) -> Instrument {
    let own = tried.with_value(value).expect("a value the setting takes");
    let others = smooth_settings(setting).into_iter().filter(|(name, _)| *name != setting);
    others.fold(own, |instrument, (name, value)| {
        with_sound(&instrument, &Sound::of(&instrument).with_part_value(OSCILLATORS, name, value))
    })
}

/// What is wrong with an edit, named, at each place it is taken while a note sounds: a step on either side, or a sound
/// far past its own level.
fn steps_of(edit: &str, before: &Instrument, after: &Instrument) -> Vec<String> {
    let mut steps = Vec::new();
    for place in 0..EDITS {
        let held = HeldEdit::played(before, after, EDITED_AT + place * EDITS_APART);
        let (peak, _) = held.level();
        for turns in held.turns().iter().filter(|turns| turns.clicks() || peak > HIGHEST) {
            let EditTurns { across, alone, cut } = turns;
            steps.push(format!(
                "{edit} at {place}: {across:.1e} against {alone:.1e} alone and {cut:.1e} cut, {peak:.2} times its \
                 level"
            ));
        }
    }
    steps
}

/// What is wrong with a setting edited from each of its values to each other while a note sounds.
fn stepped_edits(setting: &'static str) -> Vec<String> {
    let tried = TriedRow::of(OSCILLATORS, drone::NAME, setting)
        .expect("Drone's object")
        .expect("a row the page shows");
    let values = tried.values();
    let pairs = values.iter().flat_map(|from| values.iter().map(move |to| (from, to)));
    let edits = pairs.filter(|(from, to)| from != to).flat_map(|(from, to)| {
        let edit = format!("{setting} {from:?} to {to:?}");
        steps_of(&edit, &smoothed(&tried, setting, from), &smoothed(&tried, setting, to))
    });
    edits.collect()
}

/// How long after one edit of Drone the next comes, in samples: 5, 10 and 16 ms, while the first one's fade still runs.
const SECOND_EDITS: [usize; 3] = [240, 480, 768];

/// Drone's Balance moved again before its first move has faded goes on from what is heard, with no step on either side:
/// two triangles, from the one alone to the other alone, and then most of the way there.
#[test]
fn drone_edited_again_while_its_first_edit_fades_makes_no_step() {
    let nearly_full = 90;
    let balanced = |percent: i128| {
        let mut settings = smooth_settings(drone::BALANCE);
        settings.push((drone::BALANCE, whole(percent)));
        a_drone(&settings)
    };
    let (first, second, third) = (balanced(0), balanced(FULL), balanced(nearly_full));
    for apart in SECOND_EDITS {
        let edits = [(EDITED_AT, &second), (EDITED_AT + apart, &third)];
        let end = EDITED_AT + HELD_PAST_EDIT;
        let held = HeldEdit {
            edited: held_through_edits(&first, &edits, end),
            unedited: held_through_edits(&first, &[], end),
            edited_alone: held_through_edits(&third, &[], end),
            edit: EDITED_AT,
        };
        for turns in held.turns() {
            let (across, alone) = (turns.across, turns.alone);
            assert!(turns.can_click(), "a cut {} against {alone}", turns.cut);
            assert!(!turns.is_unglided(), "{apart} samples apart: {across} against {alone} alone");
        }
    }
}

/// Every setting of Drone, walked from its object, the choices from each to each other and the numbers from either end
/// of their range to the other, edited while a note sounds makes no step on either side and leaves the sound at its own
/// level: Voices, Tuning, Interval, Pulses, Accent, Dirt type and Band among them.
#[test]
fn every_setting_of_drone_edited_under_a_held_note_makes_no_step() {
    let settings: Vec<&'static str> = every_tried_setting()
        .into_iter()
        .filter(|(part, part_type, _)| *part == OSCILLATORS && *part_type == drone::NAME)
        .map(|(_, _, setting)| setting)
        .collect();
    assert!(settings.contains(&drone::VOICES) && settings.contains(&drone::BAND));
    let failures: Vec<String> =
        map_on_threads(&settings, |setting| stepped_edits(setting)).into_iter().flatten().collect();
    assert!(failures.is_empty(), "{} edits: {failures:#?}", failures.len());
}

/// One pulse at full Swell running into the next through a band ringing low, Pulses changed by one either way and
/// Accent turned on and off while they sound: the band glides to where the new pulses set it, in no step.
#[test]
fn pulses_and_accent_changed_in_the_middle_of_a_pulse_move_the_band_in_no_step() {
    let second_tenths = 10;
    let pulsing = |pulses: i128, accent: &str| {
        let own = [
            (drone::PULSES, whole(pulses)),
            (drone::ACCENT, text(accent)),
            (drone::SWELL, whole(FULL)),
            (drone::SPEED, whole(second_tenths)),
        ];
        let mut settings = smooth_settings(drone::PULSES);
        settings.retain(|(word, _)| own.iter().all(|(own_word, _)| own_word != word));
        settings.extend(own);
        a_drone(&settings)
    };
    let (two, three) = (2, 3);
    let (none, second) = (drone::NO_ACCENT, drone::SECOND);
    let edits = [
        ("more pulses", (two, none), (three, none)),
        ("fewer pulses", (three, none), (two, none)),
        ("Accent on", (two, none), (two, second)),
        ("Accent off", (two, second), (two, none)),
    ];
    let steps = map_on_threads(&edits, |(edit, from, to)| {
        steps_of(edit, &pulsing(from.0, from.1), &pulsing(to.0, to.1))
    });
    let failures: Vec<String> = steps.into_iter().flatten().collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
