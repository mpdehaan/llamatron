// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every preset of every type of oscillators, walked from the registry: its name its type's own, every word of its
//! sound a setting at a value it takes, no Source and Destination in two routes, no envelope or modulator that nothing
//! uses; and, played as a set exports it, heard, under the output's ceiling, in tune where it has a pitch, and about as
//! loud as the first of its type.

use std::collections::BTreeSet;

use libtest_mimic::Trial;
use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings as _};
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, EFFECTS, KIT_VOICES, LFOS, MATRIX, OSCILLATORS};
use llamatron_synthesis::dsp::testing::decibels;
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::testing::speaker_limits::SpeakerLimit;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::matrix::{SOURCE, VIA};
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::oscillators::kit::KitVoiceSettings;
use llamatron_synthesis::synth::oscillators::{
    self, frequency_of, OscillatorEntry, Suitability, Tracking,
};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::block::EffectBlock;
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;
use llamatron_synthesis::synth::sound::modulator_slot::ModulatorSlot;
use llamatron_synthesis::synth::sound::{editor, SoundContext, SynthSound, VOICE_PARTS};
use llamatron_tests_sets::exported_sound::exported_preset;
use llamatron_tests_sound::item_test::test_of_each;
use llamatron_tests_sound::sounds::picked;
use llamatron_tests_sound::synth_playing::{held_for, instrument, RATE};

/// The most a preset's level may stand from the first's, in decibels: twice or half its amplitude.
const MOST_APART_DECIBELS: f64 = 6.0;
/// Quieter than this, in decibels of full scale, a preset is silent.
const SILENT_DECIBELS: f64 = -40.0;
/// The notes a preset's tuning is read from, C3 and C4, from a moment past its start, over a quarter of a second.
const TUNED_NOTES: [f64; 2] = [48.0, 60.0];
const HELD_SECONDS: f64 = 1.0;
const READ_FROM: usize = 2400;
const READ_SAMPLES: usize = 12000;
/// How far a preset may stand from its note, in cents: a fifth of a semitone, past what a detuned or a drifting preset
/// strays by.
const MOST_CENTS: f64 = 20.0;
/// A preset is read for a pitch by how alike its sound is from two and a half to six and a half of the note's cycles
/// later: in tune, it repeats after a whole number of them, an oscillator two octaves under the note after four.
const FEWEST_CYCLES: f64 = 2.5;
const MOST_CYCLES: f64 = 6.5;
const CENTS_AN_OCTAVE: f64 = 1200.0;
/// A sound this like itself a few cycles later has a pitch, 1 being the same again; and how much less like itself it
/// may be at its note than wherever it is most so.
const PITCHED: f64 = 0.8;
const LESS_ALIKE: f64 = 0.05;

/// The tests of this file, one for each type of oscillators.
pub(super) fn tests() -> Vec<Trial> {
    test_of_each(
        oscillators::REGISTRY.iter().collect(),
        |entry| entry.name.to_string(),
        every_preset_is_a_sound_of_its_type_in_tune_and_as_loud_as_its_first,
    )
}

/// A preset with the type it is of.
struct TypePreset {
    entry: &'static OscillatorEntry,
    preset: &'static SoundPreset,
}

/// How loud a preset plays the tests' tune and chord, or its groove, in LUFS, and its loudest sample, in decibels.
struct PresetLevel {
    loudness: f64,
    loudest: f64,
}

/// What a preset came to, played: its level, the notes it is not in tune at, and what else went wrong.
struct PlayedPreset {
    level: PresetLevel,
    out_of_tune: Vec<String>,
    failures: Vec<String>,
}

impl TypePreset {
    /// What of the preset's data is not a sound its type plays, and what its playing breaks.
    fn play(&self) -> PlayedPreset {
        let mut failures = self.stray_words();
        failures.extend(self.route_problems());
        failures.extend(self.unused_parts());
        failures.extend(self.missing_env_3());
        let (rate, samples) = self.exported();
        for side in 0..PAIR {
            let side: Vec<f32> =
                samples.iter().skip(side).step_by(PAIR).map(|sample| *sample as f32).collect();
            let breach = SpeakerLimit::TruePeak.breach(&side, rate);
            failures.extend(breach.map(|breach| format!("over the ceiling: {breach:?}")));
        }
        let loudest = samples.iter().fold(0.0_f64, |most, sample| most.max(sample.abs()));
        let loudest = decibels(loudest);
        if loudest < SILENT_DECIBELS {
            failures.push(format!("silent, its loudest sample at {loudest:.1} dB"));
        }
        let level = PresetLevel { loudness: integrated_loudness(&samples, rate), loudest };
        PlayedPreset { level, out_of_tune: self.tuning_problems(), failures }
    }

    /// The preset loaded on the synth's track of the loudness match, exported.
    fn exported(&self) -> (f64, Vec<f64>) {
        exported_preset(self.entry, self.preset)
    }

    /// Every word of the preset's data that is no setting, or whose setting does not take its value.
    fn stray_words(&self) -> Vec<String> {
        let (data, sound) = (self.preset.to_data(), self.preset.sound());
        let around = SoundContext { track_takes: Suitability::Any };
        let mut stray = strays(self.entry.name, &data, &listed_rows(&sound, &around));
        for part in VOICE_PARTS {
            let held = sound.part(part);
            stray.extend(strays(part, &held, &part_rows(part, &sound.part_type(part), &held)));
        }
        for (list, item, rows) in listed_items(&sound) {
            stray.extend(strays(list, &item, &rows));
        }
        stray
    }

    /// Two routes of one Source and Destination, and a route naming what the sound has not, which loading leaves out.
    fn route_problems(&self) -> Vec<String> {
        let data = self.preset.to_data();
        let routes = data.get(MATRIX).and_then(Data::as_list).unwrap_or_default();
        let word =
            |route: &Data, end: &str| route.get(end).and_then(Data::as_str).map(str::to_string);
        let mut ends = BTreeSet::new();
        let mut problems = Vec::new();
        for route in routes {
            let pair = (word(route, spec::SOURCE), word(route, spec::DESTINATION));
            if !ends.insert(pair.clone()) {
                problems.push(format!("{pair:?} stands in two routes"));
            }
        }
        if self.preset.sound().items(MATRIX).len() != routes.len() {
            problems.push("a route names what the sound has not".to_string());
        }
        problems
    }

    /// Each envelope and modulator that has a type though nothing uses it: Env 1 opens no Amp, Env 2 moves no filter, and
    /// no route reads it.
    fn unused_parts(&self) -> Vec<String> {
        let sound = self.preset.sound();
        let around = SoundContext { track_takes: Suitability::Any };
        let rows = listed_rows(&sound, &around);
        let is_connected = |to: &str| rows.iter().any(|row| row.setting == Some(to) && row.is_on());
        let has_filter = sound.part_type(SoundWords::FILTER) != spec::NONE;
        let routes: Vec<MatrixRoute> =
            sound.items(MATRIX).iter().map(MatrixRoute::of_item).collect();
        let is_read = |envelope: &str| {
            routes
                .iter()
                .any(|route| [route.get(&SOURCE), route.get(&VIA)].contains(&envelope.into()))
        };
        let envelopes = [
            (spec::ENV1, is_connected(spec::DISCONNECT_AMP)),
            (spec::ENV2, has_filter && is_connected(spec::DISCONNECT_FILTER)),
            (spec::ENV3, false),
        ];
        let envelopes = envelopes.into_iter().filter(|(envelope, is_connected)| {
            let is_none = sound.part_type(envelope) == spec::NONE;
            !is_none && !is_connected && !is_read(envelope)
        });
        let modulators = (1..=LFO_COUNT).filter(|number| {
            let is_none = sound.list_item::<ModulatorSlot>(*number).kind() == spec::NONE;
            !is_none && !routes.iter().any(|route| route.reads_modulator(*number))
        });
        let envelopes = envelopes.map(|(envelope, _)| format!("nothing uses {envelope}"));
        envelopes.chain(modulators.map(|number| format!("nothing uses Mod {number}"))).collect()
    }

    /// Env 3 not listed for a route of the Mod Matrix to read, on a type that starts it as an envelope: a drum shapes
    /// each hit itself, and starts with none.
    fn missing_env_3(&self) -> Option<String> {
        let unrouted = Data::map_of(Vec::new());
        let sources = picked(&self.preset.to_data(), &unrouted, SOURCE.id());
        let is_listed = sources.iter().any(|name| name.starts_with("Env 3"));
        (!self.entry.range.is_drum() && !is_listed).then(|| "Env 3 is not listed".to_string())
    }

    /// Whether the preset plays its notes' pitches: its type is tuned, and its oscillators play no noise.
    fn is_tuned(&self) -> bool {
        let oscillators = self.preset.sound().part(OSCILLATORS);
        let plays_noise =
            oscillators.pairs().iter().any(|(_, value)| value.as_str() == Some(spec::NOISE));
        let is_type_tuned = self.entry.tracking == Tracking::Exact
            && (self.entry.suggested_range)(&oscillators).is_some();
        is_type_tuned && !plays_noise
    }

    /// Each of the tuned notes at which the preset has a pitch and it is not the note's.
    fn tuning_problems(&self) -> Vec<String> {
        if !self.is_tuned() {
            return Vec::new();
        }
        let played = instrument(self.preset.to_data());
        let problem = |note: &f64| {
            let (left, _) = held_for(&played, *note, HELD_SECONDS);
            let likeness = Likeness::of(&left[READ_FROM..], frequency_of(*note));
            let off = likeness.anywhere - likeness.at_note;
            (likeness.anywhere > PITCHED && off > LESS_ALIKE).then(|| {
                format!(
                    "note {note}: {:.2} at it, {:.2} off it",
                    likeness.at_note, likeness.anywhere
                )
            })
        };
        TUNED_NOTES.iter().filter_map(problem).collect()
    }
}

/// How like itself a sound is a few cycles later: a whole number of its note's cycles, within a few cents; and whenever
/// it is most so.
struct Likeness {
    at_note: f64,
    anywhere: f64,
}

impl Likeness {
    fn of(samples: &[f32], hertz: f64) -> Likeness {
        let mut likeness = Likeness { at_note: f64::NEG_INFINITY, anywhere: f64::NEG_INFINITY };
        let cycle = RATE / hertz;
        for later in (FEWEST_CYCLES * cycle) as usize..(MOST_CYCLES * cycle) as usize {
            let cycles = later as f64 / cycle;
            let cents = CENTS_AN_OCTAVE * (cycles / cycles.round()).log2();
            let alike = alike_later(samples, later);
            likeness.anywhere = likeness.anywhere.max(alike);
            if cents.abs() <= MOST_CENTS {
                likeness.at_note = likeness.at_note.max(alike);
            }
        }
        likeness
    }
}

/// How like itself a sound is some samples later, from -1 to 1: 1 where it repeats, near 0 where the two have nothing in
/// common.
fn alike_later(samples: &[f32], later: usize) -> f64 {
    let (now, then) = (&samples[..READ_SAMPLES], &samples[later..later + READ_SAMPLES]);
    let product = |one: &[f32], other: &[f32]| -> f64 {
        one.iter().zip(other).map(|(one, other)| f64::from(*one) * f64::from(*other)).sum()
    };
    let energy = product(now, now) * product(then, then);
    if energy == 0.0 {
        return 0.0;
    }
    product(now, then) / energy.sqrt()
}

/// The rows of every setting an object lists, as it stands.
fn listed_rows<O: HasLayout<C>, C>(object: &O, around: &C) -> Vec<ResolvedRow> {
    let settings = O::layout().into_settings();
    settings.iter().map(|setting| ResolvedRow::of(setting, object, around, object)).collect()
}

/// The rows that the page has for a part or an item of a type, as its data is, those that it does not show among them.
fn part_rows(slot: &str, kind: &str, data: &Data) -> Vec<ResolvedRow> {
    let columns = editor(slot, kind).map(|editor| (editor.columns)(data, &Data::Null));
    let mut rows = Vec::new();
    for column in columns.unwrap_or_default() {
        rows.extend(column.rows.into_iter().map(|row| row.facts));
        rows.extend(column.hidden_rows.into_iter().map(|row| row.facts));
    }
    rows
}

/// Every item a sound lists, with the list it stands in and its rows: Basic's oscillators and a kit's voices, the
/// effects and the modulators.
fn listed_items(sound: &SynthSound) -> Vec<(&'static str, Data, Vec<ResolvedRow>)> {
    let oscillators = sound.part(OSCILLATORS);
    let listed = |list: &str| -> Vec<Data> {
        oscillators.get(list).and_then(Data::as_list).unwrap_or_default().to_vec()
    };
    let word = |item: &Data, setting: &str| {
        item.get(setting).and_then(Data::as_str).unwrap_or_default().to_string()
    };
    let mut items = Vec::new();
    for item in listed(OSCILLATORS) {
        let alone = Data::map_of(vec![(OSCILLATORS, Data::List(vec![item.clone()]))]);
        let rows = part_rows(OSCILLATORS, &sound.part_type(OSCILLATORS), &alone);
        items.push((OSCILLATORS, item, rows));
    }
    for item in listed(KIT_VOICES) {
        let rows = listed_rows(&KitVoiceSettings::from_data(&item), &());
        items.push((KIT_VOICES, item, rows));
    }
    for item in sound.items(EFFECTS) {
        let mut rows = listed_rows(&EffectBlock::from_data(&item), &());
        rows.extend(part_rows(EFFECTS, &word(&item, spec::EFFECT), &item));
        items.push((EFFECTS, item, rows));
    }
    for (place, item) in sound.items(LFOS).into_iter().enumerate() {
        let slot: ModulatorSlot = sound.list_item(place + 1);
        let mut rows = listed_rows(&slot, &());
        rows.extend(part_rows(LFOS, &word(&item, spec::TYPE), &item));
        rows.extend(part_rows(LFOS, spec::LFO, &item));
        items.push((LFOS, item, rows));
    }
    items
}

/// Every word of some data, but its type and the parts and lists it holds, that is none of the settings of its rows, or
/// stands at a value its setting does not take.
fn strays(place: &str, data: &Data, rows: &[ResolvedRow]) -> Vec<String> {
    let stray = |(key, value): &(Data, Data)| {
        let word = key.as_str().unwrap_or_default();
        let holds_others = matches!(value, Data::Map(_) | Data::List(_));
        if word == spec::TYPE || holds_others {
            return None;
        }
        let row = rows.iter().find(|row| row.setting == Some(word));
        let is_taken =
            row.is_some_and(|row| row.own == PlainValue::of(Some(value)) && takes_its_value(row));
        (!is_taken).then(|| format!("{place}: {word} at {value:?}"))
    };
    data.pairs().iter().filter_map(stray).collect()
}

/// Whether a row takes the value its object holds: one of its choices, or a number of its range; a setting the page does
/// not show has no choices or range where it stands.
fn takes_its_value(row: &ResolvedRow) -> bool {
    match (&row.choices, row.range, &row.own) {
        _ if !row.is_visible => true,
        (Some(choices), ..) => {
            choices.iter().any(|choice| choice.value.choice_key() == row.own.choice_key())
        }
        (None, Some((lowest, highest)), PlainValue::Whole(own)) => (lowest..=highest).contains(own),
        _ => true,
    }
}

/// The names of a type's presets that are given twice, and a type with no presets.
fn list_problems(entry: &OscillatorEntry) -> Vec<String> {
    let mut names = BTreeSet::new();
    let mut problems: Vec<String> = Vec::new();
    for preset in entry.presets {
        if !names.insert(preset.name()) {
            problems.push(format!("{}: two presets named {}", entry.name, preset.name()));
        }
    }
    if entry.presets.is_empty() {
        problems.push(format!("{}: {} presets", entry.name, entry.presets.len()));
    }
    problems
}

/// How far a preset's level stands from the first's: by its loudness or, as a sound that dies away before its notes end
/// is set by, by its loudest sample, whichever is nearer.
fn decibels_apart(level: &PresetLevel, first: &PresetLevel) -> f64 {
    let by_loudness = (level.loudness - first.loudness).abs();
    by_loudness.min((level.loudest - first.loudest).abs())
}

/// What is wrong with a preset as it is heard beside the first of its heading: what its playing broke, a note out of
/// tune where the first's are in tune, and a level far from the first's.
fn problems_beside(heard: &PlayedPreset, first: &PlayedPreset) -> Vec<String> {
    let mut problems = heard.failures.clone();
    if first.out_of_tune.is_empty() {
        problems.extend(heard.out_of_tune.iter().cloned());
    }
    let apart = decibels_apart(&heard.level, &first.level);
    if apart > MOST_APART_DECIBELS {
        problems.push(format!("{apart:.1} dB from the first"));
    }
    problems
}

/// Every preset of a type is named once in its type and is a sound its type plays, heard, under the ceiling, in tune
/// where its type's plain sound is, and about as loud as the first of its type, or of its heading where the type's
/// presets are under headings.
fn every_preset_is_a_sound_of_its_type_in_tune_and_as_loud_as_its_first(
    entry: &&'static OscillatorEntry,
) {
    let mut failures = list_problems(entry);
    let is_one_heading = |one: &SoundPreset, next: &SoundPreset| one.heading() == next.heading();
    for under_heading in entry.presets.chunk_by(is_one_heading) {
        let played: Vec<PlayedPreset> =
            under_heading.iter().map(|preset| TypePreset { entry, preset }.play()).collect();
        for (preset, heard) in under_heading.iter().zip(&played) {
            for problem in problems_beside(heard, &played[0]) {
                failures.push(format!("{}: {problem}", preset.name()));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
