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
use llamatron_core::editing::edited::Editor;
use llamatron_core::editing::key::Key;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::settings::Settings;

use self::bitcrush::Bitcrush;
use self::cut_filter::CutFilter;
use self::drive::Drive;
use self::knobs::{Knob, KnobMoves};
use self::multitap::MultiTap;
use self::program_eq::ProgramEq;
use self::reverb1::Reverb1;
use self::reverb2::Reverb2;
use self::rotary::Rotary;
use self::shelf_eq::ShelfEq;
use self::sides::Side;
use self::tape::{Tape, TapeSample};
use self::tilt_eq::TiltEq;
use self::wow_flutter::WowFlutter;
use crate::constants::spec;
use crate::dsp::resample::Sides;
use crate::registry::{self, Registered};
use crate::values::{number, word};
use crate::{keys, Offers, Part, FULL_PERCENT};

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
        let mix = entry.mix.map_or(WHOLE, |mix| share_of(spec, mix));
        effects.push(Effect {
            kind: (entry.compiled)(spec, rate),
            mix,
            block: number(spec, spec::BLOCK, 0.0) as usize,
        });
    }
    effects
}

/// An effect block's name when it holds none.
pub const EMPTY: &str = spec::NONE;

/// One effect as the program knows it, declared once in its own folder: its name, its name shown, what it offers the
/// Mod Matrix, its Mix where one blends it with the sound it takes (None for an effect always heard whole, as an
/// equalizer is, whose blend with the dry sound would only partly undo it), its object's editor, and the effect a
/// block's data holds, as the block plays it at a sample rate.
pub struct Entry {
    pub name: &'static str,
    pub shown_name: &'static str,
    pub offers: Offers,
    pub mix: Option<&'static Key<Whole>>,
    pub editor: Editor,
    pub compiled: fn(&Data, f64) -> Kind,
    /// Its settings' words in the file.
    pub names: fn() -> Vec<&'static str>,
}

impl Registered for Entry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        None
    }

    fn shown_name(&self) -> &'static str {
        self.shown_name
    }
}

/// Every effect, the one list of them.
pub static REGISTRY: &[Entry] = &[
    bitcrush::ENTRY,
    cut_filter::ENTRY,
    drive::ENTRY,
    multitap::ENTRY,
    program_eq::ENTRY,
    reverb1::ENTRY,
    reverb2::ENTRY,
    rotary::ENTRY,
    shelf_eq::ENTRY,
    tape::ENTRY,
    tilt_eq::ENTRY,
    wow_flutter::ENTRY,
];

/// What an effect heard whole is mixed in at.
const WHOLE: f64 = 1.0;

/// An effect's Mix as a share of the whole, from its block's data.
fn share_of(spec: &Data, mix: &'static Key<Whole>) -> f64 {
    let settings = Settings::read(spec, std::iter::once(mix.name()));
    settings.get(mix) as f64 / FULL_PERCENT as f64
}

/// An effect's Mix, starting where the effect starts it.
pub(crate) const fn mix(start: i64) -> Key<Whole> {
    keys::percent(spec::MIX, text::MSG_EFFECT_MIX_LABEL, start).short(text::MSG_EFFECT_MIX_SHOWN)
}

/// The editor of the effect of a name, for its page; None for the empty block or a name no registry holds.
pub fn editor(name: &str) -> Option<Editor> {
    Some(entry(name)?.editor)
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

/// How many effect blocks an instrument has, side by side on its Effects tab.
pub const EFFECT_BLOCKS: i64 = 2;

/// The Mod Matrix names that a block's effect gives, from their endings and the block's number.
pub fn in_block(endings: &[&str], number: usize) -> Vec<String> {
    endings.iter().map(|ending| format!("{}{number}{ending}", spec::FX)).collect()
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

/// One effect compiled from its settings, as the backend builds a block of the chain.
#[cfg(test)]
pub(crate) fn compiled_effect(pairs: &[(&str, Data)]) -> Effect {
    let spec =
        Data::Map(pairs.iter().map(|(key, value)| (Data::from(*key), value.clone())).collect());
    compiled(&[spec], crate::dsp::testing::RATE).remove(0)
}

/// How many moves a test's nudge takes to cross a setting's whole range.
#[cfg(test)]
const NUDGES_ACROSS: i64 = 20;

/// A setting of an effect, nudged as a test moves it: the row of its object that stores it, its word in the file, and
/// the value it is nudged to.
#[cfg(test)]
pub(crate) struct Nudged {
    pub key: llamatron_core::editing::edited::RowKey,
    pub name: &'static str,
    pub value: llamatron_core::editing::plain::Plain,
}

/// Each setting an effect's data shows, nudged from what it plays: the next choice, a twentieth of its range along
/// (back, where that passes its end), or the other side of a switch.
#[cfg(test)]
pub(crate) fn settings_nudged(editor: &Editor, data: &Data) -> Vec<Nudged> {
    use llamatron_core::editing::plain::Plain;
    let rows = (editor.columns)(data).into_iter().flat_map(|column| column.rows);
    let nudged = rows.filter_map(|row| {
        let facts = row.facts;
        let value = match (&facts.choices, facts.range, &facts.played) {
            (Some(choices), _, played) => {
                let place = choices.iter().position(|choice| choice.value == *played).unwrap_or(0);
                choices[(place + 1) % choices.len()].value.clone()
            }
            (None, Some((lowest, highest)), Plain::Whole(at)) => {
                let nudge = ((highest - lowest) / NUDGES_ACROSS).max(1);
                Plain::Whole(if at + nudge <= highest { at + nudge } else { at - nudge })
            }
            (None, None, Plain::Flag(on)) => Plain::Flag(!on),
            _ => return None,
        };
        Some(Nudged { key: row.key, name: facts.setting?, value })
    });
    nudged.collect()
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::plain::Plain;

    use super::*;

    /// Every setting of every effect: a value it is nudged to through its row comes back from the effect's data, a value
    /// at its start is left out of the data, and a number past its limits is refused.
    #[test]
    fn every_effect_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
        let new = Data::map_of(Vec::new());
        for entry in REGISTRY {
            let editor = entry.editor;
            let nudged = settings_nudged(&editor, &new);
            assert!(!nudged.is_empty(), "{} has settings", entry.name);
            for Nudged { key, name, value } in nudged {
                let stored = (editor.store)(&new, key, &value).expect("a nudged value is taken");
                assert_eq!(
                    stored.get(name),
                    value.clone().into_data().as_ref(),
                    "{} {name}",
                    entry.name
                );
                let rows = (editor.columns)(&stored).into_iter().flat_map(|column| column.rows);
                let read = rows.into_iter().find(|row| row.key == key).map(|row| row.facts.played);
                assert_eq!(read, Some(value), "{} {name} comes back", entry.name);
            }
            let rows = (editor.columns)(&new).into_iter().flat_map(|column| column.rows);
            for row in rows {
                let name = row.facts.setting.unwrap_or_default();
                let at_start =
                    (editor.store)(&new, row.key, &row.facts.played).expect("its start is taken");
                assert_eq!(
                    at_start.get(name),
                    None,
                    "{} {name} at its start is left out",
                    entry.name
                );
                if let Some((_, highest)) = row.facts.range {
                    let past = (editor.store)(&new, row.key, &Plain::Whole(highest + 1));
                    assert!(past.is_err(), "{} {name} past its limits", entry.name);
                }
            }
        }
    }
}
