// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The effects an instrument's blocks hold, each applied to the instrument's mix a sample at a time, keeping what it
//! needs from one chunk to the next, and blended into what came before it by its Mix.
//!
//! Each effect is a module of its own, such as Bitcrush (`bitcrush`), Drive (`drive`), the equalizers (`cut_filter`,
//! `program_eq`, `shelf_eq` and `tilt_eq`) and MultiTap (`multitap`).

pub mod bitcrush;
pub mod chain;
pub mod cut_filter;
pub mod drive;
pub mod frequency_steps;
pub mod knobs;
pub mod multitap;
pub mod program_eq;
pub mod reverb1;
pub mod reverb2;
pub mod rotary;
pub mod shelf_eq;
pub mod sides;
pub mod tape;
pub mod text;
pub mod tilt_eq;
pub mod wow_flutter;
use llamatron_core::data::Data;
use llamatron_core::editing::band::Band;
use llamatron_core::editing::column::Column;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::row::Row;
use llamatron_core::editing::tab::Tab;
use llamatron_strings::synths;

use self::bitcrush::{Bitcrush, BitcrushEffect};
use self::cut_filter::{CutFilter, CutFilterEffect};
use self::drive::{Drive, DriveEffect};
use self::knobs::{Knob, KnobMoves};
use self::multitap::{MultiTap, MultiTapEffect};
use self::program_eq::{ProgramEq, ProgramEqEffect};
use self::reverb1::{Reverb1, Reverb1Effect};
use self::reverb2::{Reverb2, Reverb2Effect};
use self::rotary::{Rotary, RotaryEffect};
use self::shelf_eq::{ShelfEq, ShelfEqEffect};
use self::sides::Side;
use self::tape::{Tape, TapeEffect, TapeSample};
use self::tilt_eq::{TiltEq, TiltEqEffect};
use self::wow_flutter::{WowFlutter, WowFlutterEffect};
use crate::constants::spec;
use crate::dsp::resample::Sides;
use crate::registry::{self, Registered};
use crate::settings::Whole;
use crate::synth::one_column_tab;
use crate::values::{number, word};
use crate::{Control, Part, Preset, Setting};

/// What an effect is, as its entry builds it.
pub enum Kind {
    Bitcrush(Box<Bitcrush>),
    CutFilter(Box<CutFilter>),
    Drive(Box<Drive>),
    MultiTap(Box<MultiTap>),
    ProgramEq(Box<ProgramEq>),
    Reverb1(Box<Reverb1>),
    Reverb2(Box<Reverb2>),
    Rotary(Box<Rotary>),
    ShelfEq(Box<ShelfEq>),
    Tape(Box<Tape>),
    TiltEq(Box<TiltEq>),
    WowFlutter(Box<WowFlutter>),
}

pub struct Effect {
    kind: Kind,
    mix: f64,
    /// The place of its block among the instrument's blocks, which an empty one takes too.
    block: usize,
}

/// An instrument's effects in order, from their specs.
pub fn compiled(specs: &[Data], rate: f64) -> Vec<Effect> {
    let mut effects = Vec::new();
    for spec in specs {
        // An empty block, or a name no registry holds, adds no effect.
        let Some(entry) = entry(word(spec, spec::EFFECT, EMPTY)) else {
            continue;
        };
        let mix = match entry.mixed {
            Mixed::ByMix => Whole::read(&MIX, spec).as_read(),
            Mixed::Whole => 1.0,
        };
        effects.push(Effect {
            kind: entry.effect.compiled(spec, rate),
            mix,
            block: number(spec, spec::BLOCK, 0.0) as usize,
        });
    }
    effects
}

/// An effect block's name when it holds none.
pub const EMPTY: &str = spec::NONE;

/// One effect as the program knows it: its description, which names the folder of its own that holds it, which
/// effect it is, and whether a Mix blends it with the sound it takes.
pub struct Entry {
    pub part: &'static Part,
    pub effect: EffectType,
    pub mixed: Mixed,
}

/// Whether an effect is blended with the sound it takes by a Mix, or is always heard whole, as an equalizer is, whose
/// blend with the dry sound would only partly undo it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixed {
    ByMix,
    Whole,
}

/// Whether the effect of a name has a Mix: every registered effect but those always heard whole.
pub fn has_mix(name: &str) -> bool {
    entry(name).is_some_and(|entry| entry.mixed == Mixed::ByMix)
}

impl Registered for Entry {
    fn name(&self) -> &'static str {
        self.part.name
    }

    fn part(&self) -> Option<&'static Part> {
        Some(self.part)
    }

    fn shown_name(&self) -> &'static str {
        self.part.shown_name
    }
}

/// Every effect, the one list of them, in the order its settings stand in an effect's spec.
pub static REGISTRY: &[Entry] = &[
    Entry { part: &bitcrush::BITCRUSH, effect: EffectType::Bitcrush, mixed: Mixed::ByMix },
    Entry { part: &cut_filter::CUT_FILTER, effect: EffectType::CutFilter, mixed: Mixed::Whole },
    Entry { part: &drive::DRIVE, effect: EffectType::Drive, mixed: Mixed::ByMix },
    Entry { part: &multitap::MULTITAP, effect: EffectType::MultiTap, mixed: Mixed::ByMix },
    Entry { part: &program_eq::PROGRAM_EQ, effect: EffectType::ProgramEq, mixed: Mixed::ByMix },
    Entry { part: &reverb1::REVERB1, effect: EffectType::Reverb1, mixed: Mixed::ByMix },
    Entry { part: &reverb2::REVERB2, effect: EffectType::Reverb2, mixed: Mixed::ByMix },
    Entry { part: &rotary::ROTARY, effect: EffectType::Rotary, mixed: Mixed::ByMix },
    Entry { part: &shelf_eq::SHELF_EQ, effect: EffectType::ShelfEq, mixed: Mixed::Whole },
    Entry { part: &tape::TAPE, effect: EffectType::Tape, mixed: Mixed::ByMix },
    Entry { part: &tilt_eq::TILT_EQ, effect: EffectType::TiltEq, mixed: Mixed::Whole },
    Entry { part: &wow_flutter::WOW_FLUTTER, effect: EffectType::WowFlutter, mixed: Mixed::ByMix },
];

/// Which effect an entry is, each building its effect's object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectType {
    Bitcrush,
    CutFilter,
    Drive,
    MultiTap,
    ProgramEq,
    Reverb1,
    Reverb2,
    Rotary,
    ShelfEq,
    Tape,
    TiltEq,
    WowFlutter,
}

impl EffectType {
    /// The effect of this type that a block's data holds, as the block plays it, at a sample rate.
    fn compiled(self, data: &Data, rate: f64) -> Kind {
        match self {
            EffectType::Bitcrush => {
                Kind::Bitcrush(Box::new(Bitcrush::compiled(&BitcrushEffect::from_data(data), rate)))
            }
            EffectType::CutFilter => Kind::CutFilter(Box::new(CutFilter::compiled(
                &CutFilterEffect::from_data(data),
                rate,
            ))),
            EffectType::Drive => Kind::Drive(Box::new(DriveEffect::from_data(data).compiled())),
            EffectType::MultiTap => {
                Kind::MultiTap(Box::new(MultiTap::compiled(&MultiTapEffect::from_data(data), rate)))
            }
            EffectType::ProgramEq => Kind::ProgramEq(Box::new(ProgramEq::compiled(
                &ProgramEqEffect::from_data(data),
                rate,
            ))),
            EffectType::Reverb1 => {
                Kind::Reverb1(Box::new(Reverb1::compiled(&Reverb1Effect::from_data(data), rate)))
            }
            EffectType::Reverb2 => {
                Kind::Reverb2(Box::new(Reverb2::compiled(&Reverb2Effect::from_data(data), rate)))
            }
            EffectType::Rotary => {
                Kind::Rotary(Box::new(Rotary::compiled(&RotaryEffect::from_data(data), rate)))
            }
            EffectType::ShelfEq => {
                Kind::ShelfEq(Box::new(ShelfEq::compiled(&ShelfEqEffect::from_data(data), rate)))
            }
            EffectType::Tape => {
                Kind::Tape(Box::new(Tape::compiled(&TapeEffect::from_data(data), rate)))
            }
            EffectType::TiltEq => {
                Kind::TiltEq(Box::new(TiltEq::compiled(&TiltEqEffect::from_data(data), rate)))
            }
            EffectType::WowFlutter => Kind::WowFlutter(Box::new(WowFlutter::compiled(
                &WowFlutterEffect::from_data(data),
                rate,
            ))),
        }
    }

    /// The editor of this type's object, for its page.
    fn editor(self) -> Editor {
        match self {
            EffectType::Bitcrush => Editor::of::<BitcrushEffect>(),
            EffectType::CutFilter => Editor::of::<CutFilterEffect>(),
            EffectType::Drive => Editor::of::<DriveEffect>(),
            EffectType::MultiTap => Editor::of::<MultiTapEffect>(),
            EffectType::ProgramEq => Editor::of::<ProgramEqEffect>(),
            EffectType::Reverb1 => Editor::of::<Reverb1Effect>(),
            EffectType::Reverb2 => Editor::of::<Reverb2Effect>(),
            EffectType::Rotary => Editor::of::<RotaryEffect>(),
            EffectType::ShelfEq => Editor::of::<ShelfEqEffect>(),
            EffectType::Tape => Editor::of::<TapeEffect>(),
            EffectType::TiltEq => Editor::of::<TiltEqEffect>(),
            EffectType::WowFlutter => Editor::of::<WowFlutterEffect>(),
        }
    }
}

/// The editor of the effect of a name, for its page; None for the empty block or a name no registry holds.
pub fn editor(name: &str) -> Option<Editor> {
    Some(entry(name)?.effect.editor())
}

/// The effect a spec names, where one is registered.
pub fn entry(name: &str) -> Option<&'static Entry> {
    registry::entry(REGISTRY, name)
}

/// The effects a block may hold, as the effect picker offers them: by its name in the set file and its name shown, the
/// empty block first, then every registered effect by name.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    let mut effects = registry::offered(REGISTRY);
    effects.sort_unstable();
    let mut offered = vec![(EMPTY, text::MSG_NO_EFFECT_SHOWN)];
    offered.extend(effects);
    offered
}

/// The description of the effect of a name, where one is registered.
pub fn effect(name: &str) -> Option<&'static Part> {
    entry(name).map(|entry| entry.part)
}

/// How many effect blocks an instrument has, side by side on its Effects tab.
pub const EFFECT_BLOCKS: i64 = 2;

/// The Mod Matrix names that a block's effect gives, from their endings and the block's number.
pub fn in_block(endings: &[&str], number: usize) -> Vec<String> {
    endings.iter().map(|ending| format!("{}{number}{ending}", spec::FX)).collect()
}

/// The setting every block has first, its effect.
pub static EFFECT: Setting = Setting::new(
    spec::EFFECT,
    text::MSG_EFFECT_BLOCK_LABEL,
    Control::Part,
    Preset::Text(spec::NONE),
);

/// The setting every effect has last, how much of it is mixed in.
pub static MIX: Setting = Setting {
    shown: Some(text::MSG_EFFECT_MIX_SHOWN),
    ..Setting::percent(spec::MIX, text::MSG_EFFECT_MIX_LABEL, 100)
};

/// An effect's settings: one tab, its settings in one column, which the page shows under the effect in its block's
/// column.
pub(crate) fn effect_tab<O>(rows: Vec<Row<O, ()>>) -> Vec<Tab<O, ()>> {
    one_column_tab(synths::MSG_FX_TAB, rows)
}

/// One column of an effect's settings: its heading, if it has one, and its rows.
pub(crate) type EffectColumn<O> = (Option<&'static str>, Vec<Row<O, ()>>);

/// An effect's settings in columns side by side, each headed or not, as an equalizer's bands or a tape's sections
/// stand.
pub(crate) fn effect_columns_tab<O>(columns: Vec<EffectColumn<O>>) -> Vec<Tab<O, ()>> {
    let columns = columns
        .into_iter()
        .map(|(heading, rows)| Column { heading: heading.map(str::to_string), groups: vec![rows] })
        .collect();
    vec![Tab { label: synths::MSG_FX_TAB, bands: vec![Band { columns }] }]
}

/// Every setting an effect's block may hold, once each: its effect, every effect's own settings in their order, then
/// its mix.
pub fn every_setting() -> Vec<&'static Setting> {
    let mut every: Vec<&'static Setting> = vec![&EFFECT];
    for entry in REGISTRY {
        for setting in entry.part.settings {
            if every.iter().all(|kept| kept.key != setting.key) {
                every.push(setting);
            }
        }
    }
    every.push(&MIX);
    every
}

/// The default of one setting of a block holding an effect: what that effect starts on, else the setting's default
/// wherever an effect has it.
pub fn default_of(effect_name: &str, key: &str) -> Option<Preset> {
    let own =
        effect(effect_name).and_then(|part| part.starts_on.iter().find(|(name, _)| *name == key));
    if let Some((_, preset)) = own {
        return Some(*preset);
    }
    every_setting().into_iter().find(|setting| setting.key == key).map(|setting| setting.default)
}

/// A chunk through an effect heard whole, with no Mix.
#[inline]
fn heard_whole(buffer: &mut [f32], mut process: impl FnMut(f64) -> f64) {
    for sample in buffer.iter_mut() {
        *sample = process(*sample as f64) as f32;
    }
}

/// What an effect with no memory of its own keeps sounding after its input falls silent: its oversampler's and filters'
/// settling, in samples.
const SHORT_TAIL_SAMPLES: usize = 4096;
/// How much of a mono sound a stereo effect takes at a time.
const MONO_PIECE: usize = 64;

impl Effect {
    /// How many samples the effect keeps sounding after its input falls silent.
    pub fn tail_samples(&self) -> usize {
        match &self.kind {
            Kind::MultiTap(delay) => delay.tail_samples(),
            Kind::Reverb1(reverb) => reverb.tail_samples(),
            Kind::Reverb2(reverb) => reverb.tail_samples(),
            Kind::Rotary(rotary) => rotary.tail_samples().max(SHORT_TAIL_SAMPLES),
            Kind::Tape(tape) => tape.tail_samples().max(SHORT_TAIL_SAMPLES),
            _ => SHORT_TAIL_SAMPLES,
        }
    }

    /// Shape a chunk of the instrument's mix in place.
    pub fn apply(&mut self, buffer: &mut [f32]) {
        let mix = self.mix;
        match &mut self.kind {
            Kind::Bitcrush(crusher) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = crusher.process(dry);
                    *sample = (dry + (wet - dry) * mix) as f32;
                }
            }
            Kind::Drive(drive) => {
                for sample in buffer.iter_mut() {
                    *sample = drive.process(*sample as f64, mix) as f32;
                }
            }
            Kind::MultiTap(delay) => {
                // Echoes add to the sound rather than replace it: the sound stays whole and Mix sets how loud they come in.
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = delay.process(dry);
                    *sample = (dry + wet * mix) as f32;
                }
            }
            Kind::CutFilter(filter) => heard_whole(buffer, |sample| filter.process(sample)),
            Kind::ShelfEq(eq) => heard_whole(buffer, |sample| eq.process(sample)),
            Kind::TiltEq(eq) => heard_whole(buffer, |sample| eq.process(sample)),
            Kind::ProgramEq(eq) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = eq.process(dry);
                    *sample = (dry + (wet - dry) * mix) as f32;
                }
            }
            Kind::Tape(tape) => {
                for sample in buffer.iter_mut() {
                    let TapeSample { wet, dry } = tape.process(*sample as f64);
                    *sample = (dry + (wet - dry) * mix) as f32;
                }
            }
            Kind::WowFlutter(tape) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = tape.process(dry);
                    *sample = (dry + (wet - dry) * mix) as f32;
                }
            }
            Kind::Reverb1(_) | Kind::Reverb2(_) | Kind::Rotary(_) => {
                let mut right = [0.0; MONO_PIECE];
                for piece in buffer.chunks_mut(MONO_PIECE) {
                    let other = &mut right[..piece.len()];
                    other.copy_from_slice(piece);
                    self.apply_stereo(piece, other);
                }
            }
        }
    }

    /// Whether its left and right differ.
    pub fn is_stereo(&self) -> bool {
        match &self.kind {
            Kind::Reverb1(_) | Kind::Reverb2(_) | Kind::Rotary(_) => true,
            Kind::WowFlutter(tape) => tape.is_stereo(),
            Kind::Tape(tape) => tape.is_stereo(),
            _ => false,
        }
    }

    /// Shape both sides in place, for an effect that is stereo.
    pub fn apply_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let mix = self.mix;
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let mut dry = Sides { left: *left as f64, right: *right as f64 };
            let wet = match &mut self.kind {
                Kind::Reverb1(reverb) => reverb.process(dry),
                Kind::Reverb2(reverb) => reverb.process(dry),
                Kind::Rotary(rotary) => rotary.process(dry),
                Kind::WowFlutter(tape) => tape.process_sides(dry),
                Kind::Tape(tape) => {
                    let played = tape.process_sides(dry);
                    dry = played.dry;
                    played.wet
                }
                _ => dry,
            };
            *left = (dry.left + (wet.left - dry.left) * mix) as f32;
            *right = (dry.right + (wet.right - dry.right) * mix) as f32;
        }
    }

    /// Move the knobs it offers the Mod Matrix, by what its block's knobs are moved by.
    pub fn move_knobs(&mut self, moves: &KnobMoves) {
        let Some(moved) = moves.get(self.block) else {
            return;
        };
        match &mut self.kind {
            Kind::Rotary(rotary) => rotary.move_speed(moved[Knob::Speed.index()]),
            Kind::ProgramEq(eq) => eq.move_knobs(moved),
            Kind::ShelfEq(eq) => eq.move_knobs(moved),
            Kind::TiltEq(eq) => eq.move_knobs(moved),
            _ => {}
        }
    }

    /// Go on from another effect's motion and settings, if both are of a kind that glides from one to the next; the other
    /// is thrown away after, so a kind may take its sound over whole.
    pub fn carry(&mut self, from: &mut Effect) {
        match (&mut self.kind, &mut from.kind) {
            (Kind::Rotary(rotary), Kind::Rotary(old)) => rotary.carry(old),
            (Kind::ProgramEq(eq), Kind::ProgramEq(old)) => eq.carry(old),
            (Kind::ShelfEq(eq), Kind::ShelfEq(old)) => eq.carry(old),
            (Kind::TiltEq(eq), Kind::TiltEq(old)) => eq.carry(old),
            (Kind::CutFilter(filter), Kind::CutFilter(old)) => filter.carry(old),
            _ => {}
        }
    }

    /// Play one side of a stereo sound, as an effect that is not stereo itself does once the sound has become stereo:
    /// an analog effect's parts and noises become that side's own.
    pub fn place_on(&mut self, side: Side) {
        match &mut self.kind {
            Kind::Bitcrush(crusher) => crusher.place_on(side),
            Kind::MultiTap(delay) => delay.place_on(side),
            Kind::ProgramEq(eq) => eq.place_on(side),
            Kind::ShelfEq(eq) => eq.place_on(side),
            Kind::Tape(tape) => tape.place_on(side),
            _ => {}
        }
    }

    /// Seed what wanders in it by its instrument's number.
    pub fn seed(&mut self, number: u64) {
        match &mut self.kind {
            Kind::WowFlutter(tape) => tape.seed(number),
            Kind::Tape(tape) => tape.seed(number),
            Kind::Rotary(rotary) => rotary.seed(number),
            _ => {}
        }
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        match &mut self.kind {
            Kind::Bitcrush(crusher) => crusher.reset(),
            Kind::CutFilter(filter) => filter.reset(),
            Kind::MultiTap(delay) => delay.reset(),
            Kind::ProgramEq(eq) => eq.reset(),
            Kind::ShelfEq(eq) => eq.reset(),
            Kind::TiltEq(eq) => eq.reset(),
            Kind::Drive(drive) => drive.reset(),
            Kind::Reverb1(reverb) => reverb.reset(),
            Kind::Reverb2(reverb) => reverb.reset(),
            Kind::Rotary(rotary) => rotary.reset(),
            Kind::Tape(tape) => tape.reset(),
            Kind::WowFlutter(tape) => tape.reset(),
        }
    }

    /// The song's tempo now, in quarter notes a minute, which a synced delay's taps follow.
    pub fn set_tempo(&mut self, tempo: f64) {
        if let Kind::MultiTap(delay) = &mut self.kind {
            delay.set_tempo(tempo);
        }
    }
}

/// The level every reverb program, as a new one stands, plays short plucked notes at, in decibels against the notes,
/// and how near it holds to it: 8 dB under, so that a Mix of about 40% gives an even, well-mixed tail.
#[cfg(test)]
pub(crate) const REVERB_NOTES_DECIBELS: f64 = -8.0;
#[cfg(test)]
pub(crate) const REVERB_NOTES_NEAR: f64 = 2.0;

/// An effect's spec as a new one of it stands, each setting at its default as the backend reads it, with one setting
/// chosen, such as a reverb's program.
#[cfg(test)]
pub(crate) fn new_effect_spec(part: &Part, chosen_key: &str, chosen: &str) -> Data {
    let mut pairs = Vec::new();
    for setting in part.settings {
        let value = match setting.default {
            Preset::Text(_) if setting.key == chosen_key => Data::from(chosen),
            Preset::Text(text) => Data::from(text),
            Preset::Flag(on) => Data::from(on),
            Preset::Whole(whole) => Data::whole(whole),
            _ => continue,
        };
        pairs.push((Data::from(setting.key), value));
    }
    Data::Map(pairs)
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;

    use super::*;
    use crate::dsp::testing::{self, SECOND, TENTH_SECOND};
    use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE, FIRST_TEMPO, PERCENT, SECONDS_A_MINUTE};

    /// The tone the tests crush, in hertz; a click's echo's length in quarter notes; and how near a level counts as
    /// exact.
    const TONE_HERTZ: f64 = 220.0;
    const ECHO_QUARTERS: f64 = 0.5;
    const EXACT: f64 = 1e-6;

    fn effect(pairs: &[(&str, Data)]) -> Effect {
        let spec =
            Data::Map(pairs.iter().map(|(key, value)| (Data::from(*key), value.clone())).collect());
        compiled(&[spec], testing::RATE).remove(0)
    }

    /// A tenth of a second of the tests' tone at an amplitude.
    fn sine(amplitude: f64) -> Vec<f32> {
        (0..TENTH_SECOND).map(|place| testing::sine(TONE_HERTZ, amplitude, place) as f32).collect()
    }

    /// MultiTap keeps the sound whole and adds its echoes by Mix: a click comes through at full level, and its first echo
    /// at the tap's level times the Mix.
    #[test]
    fn multitap_adds_its_echoes_under_the_whole_sound() {
        let (mix_percent, level_percent) = (35, 70);
        let (mix, level) = (mix_percent as f64 / PERCENT, level_percent as f64 / PERCENT);
        let eighth = "1/8";
        let mut delay = effect(&[
            (spec::EFFECT, multitap::constants::NAME.into()),
            (multitap::constants::TAP1_DIVISION, eighth.into()),
            (multitap::constants::TAP1_LEVEL, Data::whole(level_percent)),
            (multitap::constants::TAP2_ON, false.into()),
            (multitap::constants::TAP3_ON, false.into()),
            (multitap::constants::TAP4_ON, false.into()),
            (spec::MIX, Data::whole(mix_percent)),
        ]);
        let mut buffer = vec![0.0f32; testing::RATE as usize];
        buffer[0] = 1.0;
        delay.apply(&mut buffer);
        let echo =
            (ECHO_QUARTERS * SECONDS_A_MINUTE / FIRST_TEMPO * testing::RATE).round() as usize;
        assert_eq!(buffer[0], 1.0);
        assert!((buffer[echo] as f64 - level * mix).abs() < EXACT, "{}", buffer[echo]);
    }

    /// Bitcrush's Bits gives a converter's codes, two to the bits: one bit gives two levels, three bits eight.
    #[test]
    fn bitcrush_bits_give_two_to_the_bits_levels() {
        let one_bit_and_three = [(1, 2), (3, 8)];
        for (bits, codes) in one_bit_and_three {
            let mut crush = effect(&[
                (spec::EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, Data::whole(bits)),
            ]);
            let mut buffer = sine(1.0);
            crush.apply(&mut buffer);
            let mut levels: Vec<i64> =
                buffer.iter().map(|sample| (*sample as f64 / EXACT).round() as i64).collect();
            levels.sort();
            levels.dedup();
            assert_eq!(levels.len(), codes, "{bits} bits");
        }
    }

    /// Dither keeps a quiet sound: at 8 bits a sine 56 dB down rounds to silence without it, and with it comes through
    /// under a hiss, its shape still there when the hiss is averaged away against the sine.
    #[test]
    fn bitcrush_dither_keeps_a_quiet_sound() {
        let (quiet_decibels, bits) = (-56.0, 8.0);
        let quiet = DECIBEL_BASE.powf(quiet_decibels / DECIBELS_A_DECADE);
        let heard = |dither: bool| {
            let mut crush = effect(&[
                (spec::EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, bits.into()),
                (bitcrush::constants::DITHER, dither.into()),
            ]);
            let mut buffer = sine(quiet);
            let original = buffer.clone();
            crush.apply(&mut buffer);
            let along: f64 =
                buffer.iter().zip(&original).map(|(out, sine)| *out as f64 * *sine as f64).sum();
            let energy: f64 = original.iter().map(|sine| *sine as f64 * *sine as f64).sum();
            along / energy
        };
        assert_eq!(heard(false), 0.0, "rounded to silence");
        let kept = heard(true);
        let near = 0.2;
        assert!((kept - 1.0).abs() < near, "the sine comes through: {kept}");
    }

    /// Bitcrush rounds at its clock's tick, before the hold's step is smoothed: at 4 bits with a Rate, the smoothed steps
    /// keep values between the codes, which a rounding after the hold would snap back onto them, bringing the aliasing
    /// back at low Bits.
    #[test]
    fn bitcrush_rounds_at_the_tick_and_keeps_its_smoothed_steps() {
        let (bits, hold_rate) = (4.0, 7_000.0);
        let codes_each_way = 8.0;
        let mut crush = effect(&[
            (spec::EFFECT, bitcrush::constants::NAME.into()),
            (bitcrush::constants::BITS, bits.into()),
            (spec::RATE, hold_rate.into()),
        ]);
        let mut buffer = sine(1.0);
        crush.apply(&mut buffer);
        let off_the_codes = buffer
            .iter()
            .filter(|sample| {
                let code = f64::from(**sample) * codes_each_way;
                (code - code.round()).abs() > EXACT
            })
            .count();
        assert!(off_the_codes > 0, "the smoothing is snapped back onto the codes");
    }

    /// Bitcrush's Rate holds at its own rate even where it does not divide the sample rate: a ramp held at 7000 Hz
    /// changes very nearly 7000 times a second, its holds evenly spread, not jumping between whole samples.
    #[test]
    fn bitcrush_rate_holds_at_its_own_rate() {
        let hold_rate = 7_000;
        let uncrushed_bits = 16;
        let mut crush = effect(&[
            (spec::EFFECT, bitcrush::constants::NAME.into()),
            (bitcrush::constants::BITS, Data::whole(uncrushed_bits)),
            (spec::RATE, Data::whole(hold_rate)),
        ]);
        let hold_rate = hold_rate as f64;
        let mut buffer: Vec<f32> = (0..SECOND).map(|place| place as f32 / SECOND as f32).collect();
        crush.apply(&mut buffer);
        // Each hold is a step up, smoothed over two samples: count each run of rising samples once.
        let flat = 1e-7;
        let rises: Vec<bool> =
            buffer.windows(PAIR).map(|pair| (pair[1] - pair[0]) as f64 > flat).collect();
        let steps = rises.windows(PAIR).filter(|pair| pair[1] && !pair[0]).count();
        let share_off = 0.02;
        assert!((steps as f64 - hold_rate).abs() < hold_rate * share_off, "{steps}");
        // And each step of the ramp is as high as the next, as a hold every 1/7000 s makes it; holds landing only on
        // whole samples, six or seven apart, would make steps a seventh apart.
        // A step is smoothed over two samples, one of which may be nearly flat, so rises fewer than two flat samples apart
        // are one step.
        let mut heights = Vec::new();
        let (mut height, mut flats) = (0.0, 0);
        let (settled, stretch) = (TENTH_SECOND, SECOND - TENTH_SECOND - TENTH_SECOND);
        for pair in buffer.windows(PAIR).skip(settled).take(stretch) {
            let rise = (pair[1] - pair[0]) as f64;
            if rise > flat {
                height += rise;
                flats = 0;
            } else {
                flats += 1;
                if flats >= PAIR && height > 0.0 {
                    heights.push(height);
                    height = 0.0;
                }
            }
        }
        // The first and last steps are cut by the stretch's ends.
        let whole = &heights[1..heights.len() - 1];
        let (lowest, highest) = whole
            .iter()
            .fold((f64::MAX, f64::MIN), |(low, high), each| (low.min(*each), high.max(*each)));
        let even = 1.05;
        assert!(highest / lowest < even, "{highest} against {lowest}");
    }
}
