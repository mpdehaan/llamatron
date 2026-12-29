// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The effects an instrument's blocks hold, each applied to the instrument's mix a sample at a time, keeping what it
//! needs from one chunk to the next, and blended into what came before it by its Mix.
//!
//! Each effect is a module of its own, such as Bitcrush (`bitcrush`), Drive (`drive`), the equalizers (`cut_filter`,
//! `program_eq`, `shelf_eq` and `tilt_eq`) and MultiTap (`multitap`).

pub(crate) mod amplifier;
pub(crate) mod bitcrush;
pub mod chain;
pub mod chorus;
pub(crate) mod cut_filter;
pub(crate) mod drive;
pub(crate) mod fade;
pub(crate) mod frequency_steps;
pub mod knobs;
pub mod multitap;
pub(crate) mod pictures;
pub mod plugin;
pub mod program_eq;
pub mod reverb1;
pub(crate) mod reverb2;
pub mod rotary;
pub(crate) mod shelf_eq;
pub(crate) mod sides;
pub(crate) mod tape;
pub mod text;
pub mod texture_space;
pub mod tilt_eq;
pub(crate) mod wow_flutter;
use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use self::amplifier::GuitarAmplifier;
use self::bitcrush::Bitcrush;
use self::chorus::Chorus;
use self::cut_filter::CutFilter;
use self::drive::Drive;
use self::fade::Hearing;
use self::knobs::{Knob, KnobModulation};
use self::multitap::MultiTap;
use self::plugin::PluginEffect;
use self::program_eq::ProgramEq;
use self::reverb1::Reverb1;
use self::reverb2::Reverb2;
use self::rotary::Rotary;
use self::shelf_eq::ShelfEq;
use self::sides::Side;
use self::tape::{Tape, TapeSample};
use self::texture_space::TextureSpace;
use self::tilt_eq::TiltEq;
use self::wow_flutter::WowFlutter;
use crate::constants::spec;
use crate::constants::systems::HOSTS_PLUGINS;
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::{TwoPoleSmoother, GLIDE_SECONDS};
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered};
use crate::synth::sound::block::{BYPASS, EFFECT};
use crate::{declared, MatrixOffers, Part, FULL_PERCENT};

/// What an effect is, as its entry builds it.
pub(crate) enum CompiledEffect {
    Amplifier(Box<GuitarAmplifier>),
    Bitcrush(Box<Bitcrush>),
    Chorus(Box<Chorus>),
    CutFilter(Box<CutFilter>),
    Drive(Box<Drive>),
    MultiTap(Box<MultiTap>),
    Plugin(Box<PluginEffect>),
    ProgramEq(Box<ProgramEq>),
    Reverb1(Box<Reverb1>),
    Reverb2(Box<Reverb2>),
    Rotary(Box<Rotary>),
    ShelfEq(Box<ShelfEq>),
    Tape(Box<Tape>),
    TextureSpace(Box<TextureSpace>),
    TiltEq(Box<TiltEq>),
    WowFlutter(Box<WowFlutter>),
}

pub(crate) struct Effect {
    kind: CompiledEffect,
    /// Its Mix, gliding to where an edit sets it with no corner, so that a Mix moved on a ringing tail, or between a
    /// dry sound and a wet one far behind it, never clicks.
    mix: TwoPoleSmoother,
    /// Its make-up gain, as an amplitude, on what it sends out.
    gain: f64,
    /// The place of its block among the instrument's blocks, which an empty one takes too.
    block: usize,
    /// Its block's data but its Bypass, by which an edit that leaves the effect as it was finds it again.
    settings: Data,
    hearing: Hearing,
}

/// An instrument's effects in order, from their first EFFECT_BLOCKS blocks, each block in its place, a bypassed one's
/// included, so that it can fade out and in.
pub(crate) fn compiled(blocks: &[Data], rate: f64) -> Vec<Effect> {
    let mut effects = Vec::new();
    for (block, spec) in blocks.iter().take(EFFECT_BLOCKS).enumerate() {
        // An empty block, or a name no registry holds, adds no effect.
        let Some(entry) = entry(&EFFECT.value_in(spec)) else {
            continue;
        };
        let mix = entry.mix.map_or(WHOLE, |mix| share_of(spec, mix));
        let mix = TwoPoleSmoother::at(mix, GLIDE_SECONDS, rate);
        let gain = crate::dsp::decibel_gain(entry.gain_decibels);
        let hearing = if BYPASS.value_in(spec) { Hearing::PassedBy } else { Hearing::Heard };
        let mut settings = spec.clone();
        settings.remove(spec::BYPASS);
        let kind = (entry.compiled)(spec, rate);
        effects.push(Effect { kind, mix, gain, block, settings, hearing });
    }
    effects
}

/// The blocks that play, each in its place: each that holds an effect, bypassed or not, as it holds it, and nothing in
/// the place of any other.
pub fn playing_blocks(blocks: &[Data]) -> Vec<Data> {
    let placed =
        |block: &Data| if EFFECT.value_in(block) == EMPTY { Data::Null } else { block.clone() };
    blocks.iter().take(EFFECT_BLOCKS).map(placed).collect()
}

/// An effect block's name when it holds none.
pub(crate) const EMPTY: &str = spec::NONE;

/// One effect as the program knows it, declared once in its own folder: its name, its name shown, what it offers the
/// Mod Matrix, its Mix where one blends it with the sound it takes (None for an effect always heard whole, as an
/// equalizer is, whose blend with the dry sound would only partly undo it), its object's editor, the effect a block's
/// data holds, as the block plays it at a sample rate, how it is drawn, and its make-up gain in decibels, which leaves
/// what comes in as loud when it goes out with the effect at its defaults (the user's level match, 1495 B).
pub struct EffectEntry {
    pub name: &'static str,
    pub(crate) shown_name: &'static str,
    pub(crate) offers: MatrixOffers,
    pub(crate) mix: Option<&'static Setting<WholeKind>>,
    pub(crate) editor: SavedObjectAccess,
    pub(crate) compiled: fn(&Data, f64) -> CompiledEffect,
    pub(crate) pictures: PicturePlan,
    pub(crate) gain_decibels: f64,
    /// What the effect is made for, whose loudness it leaves as it came in; None for a saw's chord, by which every effect
    /// for any sound is matched.
    pub made_for: Option<MadeFor>,
}

/// The sound that an effect is made for, where it is not any sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadeFor {
    GuitarChords,
}

impl Registered for EffectEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        None
    }

    fn shown_name(&self) -> &'static str {
        self.shown_name
    }

    fn picture_plan(&self) -> Option<PicturePlan> {
        Some(self.pictures)
    }

    fn offers(&self) -> Vec<MatrixOffers> {
        vec![self.offers]
    }

    fn editor(&self) -> Option<SavedObjectAccess> {
        Some(self.editor)
    }
}

/// Every effect, the one list of them.
pub static REGISTRY: &[EffectEntry] = &[
    amplifier::ENTRY,
    bitcrush::ENTRY,
    chorus::ENTRY,
    cut_filter::ENTRY,
    drive::ENTRY,
    multitap::ENTRY,
    plugin::ENTRY,
    program_eq::ENTRY,
    reverb1::ENTRY,
    reverb2::ENTRY,
    rotary::ENTRY,
    shelf_eq::ENTRY,
    tape::ENTRY,
    texture_space::ENTRY,
    tilt_eq::ENTRY,
    wow_flutter::ENTRY,
];

/// What an effect heard whole is mixed in at.
const WHOLE: f64 = 1.0;

/// An effect's Mix as a share of the whole, from its block's data.
fn share_of(spec: &Data, mix: &'static Setting<WholeKind>) -> f64 {
    mix.value_in(spec) as f64 / FULL_PERCENT as f64
}

/// An effect's Mix, starting where the effect starts it.
pub(crate) const fn mix(start: i64) -> Setting<WholeKind> {
    declared::percent(spec::MIX, text::MSG_EFFECT_MIX_LABEL, start)
        .short(text::MSG_EFFECT_MIX_SHOWN)
}

/// The effect a spec names, where one is registered.
pub fn entry(name: &str) -> Option<&'static EffectEntry> {
    registry::entry(REGISTRY, name)
}

/// The effects a block may have, as the effect picker offers them: by its name in the set file and its name shown, the
/// empty block first, then every registered effect by name, Plugin (VST3) only on a system that hosts plugins.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    let mut effects = registry::offered(REGISTRY);
    effects.retain(|(name, _)| HOSTS_PLUGINS || *name != spec::PLUGIN_EFFECT);
    effects.sort_unstable();
    let mut offered = vec![(EMPTY, text::MSG_NO_EFFECT_SHOWN)];
    offered.extend(effects);
    offered
}

/// How many effect blocks an instrument and a mixer each have.
pub const EFFECT_BLOCKS: usize = 4;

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
    pub(crate) fn tail_samples(&self) -> usize {
        match &self.kind {
            CompiledEffect::Amplifier(amplifier) => amplifier.tail_samples(),
            CompiledEffect::MultiTap(delay) => delay.tail_samples(),
            CompiledEffect::Reverb1(reverb) => reverb.tail_samples(),
            CompiledEffect::Reverb2(reverb) => reverb.tail_samples(),
            CompiledEffect::TextureSpace(space) => space.tail_samples(),
            CompiledEffect::Rotary(rotary) => rotary.tail_samples().max(SHORT_TAIL_SAMPLES),
            CompiledEffect::Chorus(chorus) => chorus.tail_samples().max(SHORT_TAIL_SAMPLES),
            CompiledEffect::Tape(tape) => tape.tail_samples().max(SHORT_TAIL_SAMPLES),
            _ => SHORT_TAIL_SAMPLES,
        }
    }

    /// Shape a chunk of the instrument's mix in place.
    pub(crate) fn apply(&mut self, buffer: &mut [f32]) {
        let mix = &mut self.mix;
        match &mut self.kind {
            CompiledEffect::Amplifier(amplifier) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = amplifier.process(dry);
                    *sample = (dry + (wet - dry) * mix.next_value()) as f32;
                }
            }
            CompiledEffect::Bitcrush(crusher) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = crusher.process(dry);
                    *sample = (dry + (wet - dry) * mix.next_value()) as f32;
                }
            }
            CompiledEffect::Drive(drive) => {
                for sample in buffer.iter_mut() {
                    *sample = drive.process(*sample as f64, mix.next_value()) as f32;
                }
            }
            CompiledEffect::MultiTap(delay) => {
                // Echoes add to the sound rather than replace it: the sound stays whole and Mix sets how loud they come in.
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = delay.process(dry);
                    *sample = (dry + wet * mix.next_value()) as f32;
                }
            }
            CompiledEffect::CutFilter(filter) => {
                heard_whole(buffer, |sample| filter.process(sample));
            }
            CompiledEffect::ShelfEq(eq) => heard_whole(buffer, |sample| eq.process(sample)),
            CompiledEffect::TiltEq(eq) => heard_whole(buffer, |sample| eq.process(sample)),
            CompiledEffect::ProgramEq(eq) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = eq.process(dry);
                    *sample = (dry + (wet - dry) * mix.next_value()) as f32;
                }
            }
            CompiledEffect::Tape(tape) => {
                for sample in buffer.iter_mut() {
                    let TapeSample { wet, dry } = tape.process(*sample as f64);
                    *sample = (dry + (wet - dry) * mix.next_value()) as f32;
                }
            }
            CompiledEffect::WowFlutter(tape) => {
                for sample in buffer.iter_mut() {
                    let dry = *sample as f64;
                    let wet = tape.process(dry);
                    *sample = (dry + (wet - dry) * mix.next_value()) as f32;
                }
            }
            CompiledEffect::Plugin(plugin) => return plugin.play_mono(buffer, mix),
            CompiledEffect::Reverb1(_)
            | CompiledEffect::Reverb2(_)
            | CompiledEffect::TextureSpace(_)
            | CompiledEffect::Rotary(_)
            | CompiledEffect::Chorus(_) => {
                let mut right = [0.0; MONO_PIECE];
                for piece in buffer.chunks_mut(MONO_PIECE) {
                    let other = &mut right[..piece.len()];
                    other.copy_from_slice(piece);
                    self.apply_stereo(piece, other);
                }
                return;
            }
        }
        let gain = self.gain as f32;
        for sample in buffer.iter_mut() {
            *sample *= gain;
        }
    }

    /// Whether its left and right differ.
    pub(crate) fn is_stereo(&self) -> bool {
        match &self.kind {
            CompiledEffect::Plugin(_)
            | CompiledEffect::Reverb1(_)
            | CompiledEffect::Reverb2(_)
            | CompiledEffect::TextureSpace(_)
            | CompiledEffect::Rotary(_)
            | CompiledEffect::Chorus(_) => true,
            CompiledEffect::WowFlutter(tape) => tape.is_stereo(),
            CompiledEffect::Tape(tape) => tape.is_stereo(),
            _ => false,
        }
    }

    /// Shape both sides in place, for an effect that is stereo.
    pub(crate) fn apply_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        if let CompiledEffect::Plugin(plugin) = &mut self.kind {
            return plugin.play(left, right, &mut self.mix);
        }
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let mix = self.mix.next_value();
            let mut dry = StereoPair { left: *left as f64, right: *right as f64 };
            let wet = match &mut self.kind {
                CompiledEffect::Reverb1(reverb) => reverb.process(dry),
                CompiledEffect::Reverb2(reverb) => reverb.process(dry),
                CompiledEffect::TextureSpace(space) => space.process(dry),
                CompiledEffect::Rotary(rotary) => rotary.process(dry),
                CompiledEffect::Chorus(chorus) => chorus.process(dry),
                CompiledEffect::WowFlutter(tape) => tape.process_sides(dry),
                CompiledEffect::Tape(tape) => {
                    let played = tape.process_sides(dry);
                    dry = played.dry;
                    played.wet
                }
                _ => dry,
            };
            *left = ((dry.left + (wet.left - dry.left) * mix) * self.gain) as f32;
            *right = ((dry.right + (wet.right - dry.right) * mix) * self.gain) as f32;
        }
    }

    /// Move the knobs it offers the Mod Matrix, by what its block's knobs are moved by.
    pub(crate) fn move_knobs(&mut self, moves: &KnobModulation) {
        let Some(moved) = moves.get(self.block) else {
            return;
        };
        match &mut self.kind {
            CompiledEffect::Rotary(rotary) => rotary.move_speed(moved[Knob::Speed.index()]),
            CompiledEffect::ProgramEq(eq) => eq.move_knobs(moved),
            CompiledEffect::ShelfEq(eq) => eq.move_knobs(moved),
            CompiledEffect::TiltEq(eq) => eq.move_knobs(moved),
            CompiledEffect::TextureSpace(space) => space.move_knobs(moved),
            _ => {}
        }
    }

    /// Whether it holds its sound for good, so that its instrument must go on running however long no note plays.
    pub(crate) fn is_holding(&self) -> bool {
        match &self.kind {
            CompiledEffect::TextureSpace(space) => space.is_holding(),
            // A plugin's tail is its own, which the host is not told; it plays on as long as its instrument does.
            CompiledEffect::Plugin(plugin) => plugin.has_outside_effect(),
            _ => false,
        }
    }

    /// Whether it is played outside llamatron, as a plugin that has loaded is.
    pub(crate) fn is_played_outside(&self) -> bool {
        matches!(&self.kind, CompiledEffect::Plugin(plugin) if plugin.has_outside_effect())
    }

    /// How many samples later than it is given a sound it is heard, whether it plays or is passed by.
    pub(crate) fn delay(&self) -> usize {
        match &self.kind {
            CompiledEffect::Plugin(plugin) => plugin.delay(),
            _ => 0,
        }
    }

    /// Whether what it was given since it was last passed by is not heard yet.
    pub(crate) fn is_catching_up(&self) -> bool {
        matches!(&self.kind, CompiledEffect::Plugin(plugin) if plugin.is_catching_up())
    }

    /// Pass a chunk of both sides by, as late as it would play it.
    pub(crate) fn pass_by(&mut self, left: &mut [f32], right: &mut [f32]) {
        if let CompiledEffect::Plugin(plugin) = &mut self.kind {
            plugin.pass_by(left, right);
        }
    }

    /// Pass a mono chunk by, as late as it would play it.
    pub(crate) fn pass_mono_by(&mut self, buffer: &mut [f32]) {
        if let CompiledEffect::Plugin(plugin) = &mut self.kind {
            plugin.pass_mono_by(buffer);
        }
    }

    /// Make both sides of what came in with the last chunk as late as what it made of them.
    pub(crate) fn delay_dry(&self, left: &mut [f32], right: &mut [f32]) {
        if let CompiledEffect::Plugin(plugin) = &self.kind {
            plugin.copy_dry(left, right);
        }
    }

    /// Go on from the sound of another effect of the same kind, an edit's new settings in place of its own: its Mix,
    /// gliding from where the other's stood to its own, its motion,
    /// its delay lines and tails and its filters' states, so that its echoes and tail ring on through the edit; the other
    /// is thrown away after, so a kind may take its sound over whole.
    pub(crate) fn carry(&mut self, from: &mut Effect) {
        self.mix.carry(&from.mix);
        match (&mut self.kind, &mut from.kind) {
            (CompiledEffect::Amplifier(amplifier), CompiledEffect::Amplifier(old)) => {
                amplifier.carry(old);
            }
            (CompiledEffect::Rotary(rotary), CompiledEffect::Rotary(old)) => rotary.carry(old),
            (CompiledEffect::Chorus(chorus), CompiledEffect::Chorus(old)) => chorus.carry(old),
            (CompiledEffect::TextureSpace(space), CompiledEffect::TextureSpace(old)) => {
                space.carry(old);
            }
            (CompiledEffect::ProgramEq(eq), CompiledEffect::ProgramEq(old)) => eq.carry(old),
            (CompiledEffect::ShelfEq(eq), CompiledEffect::ShelfEq(old)) => eq.carry(old),
            (CompiledEffect::TiltEq(eq), CompiledEffect::TiltEq(old)) => eq.carry(old),
            (CompiledEffect::CutFilter(filter), CompiledEffect::CutFilter(old)) => {
                filter.carry(old);
            }
            (CompiledEffect::MultiTap(delay), CompiledEffect::MultiTap(old)) => delay.carry(old),
            (CompiledEffect::Reverb1(reverb), CompiledEffect::Reverb1(old)) => reverb.carry(old),
            (CompiledEffect::Reverb2(reverb), CompiledEffect::Reverb2(old)) => reverb.carry(old),
            (CompiledEffect::Bitcrush(crusher), CompiledEffect::Bitcrush(old)) => {
                crusher.carry(old);
            }
            (CompiledEffect::Tape(tape), CompiledEffect::Tape(old)) => tape.carry(old),
            (CompiledEffect::WowFlutter(tape), CompiledEffect::WowFlutter(old)) => tape.carry(old),
            (CompiledEffect::Drive(drive), CompiledEffect::Drive(old)) => drive.carry(old),
            (CompiledEffect::Plugin(plugin), CompiledEffect::Plugin(old)) => plugin.carry(old),
            _ => {}
        }
    }

    /// Copy what the delay lines of the same effect on the other side hold, which that side took over whole from the
    /// one effect both go on from; every other state is each side's own copy already. It makes nothing new.
    pub(crate) fn copy_lines(&mut self, from: &Effect) {
        match (&mut self.kind, &from.kind) {
            (CompiledEffect::MultiTap(delay), CompiledEffect::MultiTap(other)) => {
                delay.copy_lines(other);
            }
            (CompiledEffect::Tape(tape), CompiledEffect::Tape(other)) => tape.copy_lines(other),
            (CompiledEffect::WowFlutter(tape), CompiledEffect::WowFlutter(other)) => {
                tape.copy_lines(other);
            }
            _ => {}
        }
    }

    /// Whether its block's Bypass has it heard or passed by.
    pub(crate) fn hearing(&self) -> Hearing {
        self.hearing
    }

    /// Whether it is another's effect with the same settings, bypassed or not, as an effect moved to another block is.
    pub(crate) fn is_same_effect(&self, other: &Effect) -> bool {
        self.settings == other.settings
    }

    /// Go on from another's sound whole, wherever it stood, its echoes and tails ringing on and its Mix still gliding,
    /// as the effect it stands for; the other takes this one's, to be thrown away.
    pub(crate) fn take_over(&mut self, from: &mut Effect) {
        self.mix.carry(&from.mix);
        std::mem::swap(&mut self.kind, &mut from.kind);
    }

    /// Play one side of a stereo sound, as an effect that is not stereo itself does once the sound has become stereo:
    /// an analog effect's parts and noises become that side's own.
    pub(crate) fn place_on(&mut self, side: Side) {
        match &mut self.kind {
            CompiledEffect::Bitcrush(crusher) => crusher.place_on(side),
            CompiledEffect::MultiTap(delay) => delay.place_on(side),
            CompiledEffect::ProgramEq(eq) => eq.place_on(side),
            CompiledEffect::ShelfEq(eq) => eq.place_on(side),
            CompiledEffect::Tape(tape) => tape.place_on(side),
            _ => {}
        }
    }

    /// Tells it the gain that its sound has after the effects, as an amplitude, where what it does follows how loud the
    /// sound is heard.
    pub(crate) fn set_gain_after(&mut self, gain: f64) {
        if let CompiledEffect::Amplifier(amplifier) = &mut self.kind {
            amplifier.set_gain_after(gain);
        }
    }

    /// Seed what wanders or hisses in it by its instrument's number.
    pub(crate) fn seed(&mut self, number: u64) {
        match &mut self.kind {
            CompiledEffect::Bitcrush(crusher) => crusher.seed(number),
            CompiledEffect::MultiTap(delay) => delay.seed(number),
            CompiledEffect::WowFlutter(tape) => tape.seed(number),
            CompiledEffect::Tape(tape) => tape.seed(number),
            CompiledEffect::Rotary(rotary) => rotary.seed(number),
            CompiledEffect::Chorus(chorus) => chorus.seed(number),
            CompiledEffect::TextureSpace(space) => space.seed(number),
            _ => {}
        }
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        match &mut self.kind {
            CompiledEffect::Amplifier(amplifier) => amplifier.reset(),
            CompiledEffect::Bitcrush(crusher) => crusher.reset(),
            CompiledEffect::Chorus(chorus) => chorus.reset(),
            CompiledEffect::CutFilter(filter) => filter.reset(),
            CompiledEffect::MultiTap(delay) => delay.reset(),
            CompiledEffect::ProgramEq(eq) => eq.reset(),
            CompiledEffect::ShelfEq(eq) => eq.reset(),
            CompiledEffect::TiltEq(eq) => eq.reset(),
            CompiledEffect::Drive(drive) => drive.reset(),
            CompiledEffect::Reverb1(reverb) => reverb.reset(),
            CompiledEffect::Reverb2(reverb) => reverb.reset(),
            CompiledEffect::Rotary(rotary) => rotary.reset(),
            CompiledEffect::Tape(tape) => tape.reset(),
            CompiledEffect::TextureSpace(space) => space.reset(),
            CompiledEffect::WowFlutter(tape) => tape.reset(),
            CompiledEffect::Plugin(plugin) => plugin.reset(),
        }
    }

    /// Hear a plugin effect so many spans later than it is given a sound, live, from now on.
    pub(crate) fn set_plugin_reserve(&mut self, spans: usize) {
        if let CompiledEffect::Plugin(plugin) = &mut self.kind {
            plugin.set_reserve(spans);
        }
    }

    /// The song's tempo now, in quarter notes a minute, which a synced delay's taps and a synced swell follow.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        match &mut self.kind {
            CompiledEffect::MultiTap(delay) => delay.set_tempo(tempo),
            CompiledEffect::TextureSpace(space) => space.set_tempo(tempo),
            CompiledEffect::Plugin(plugin) => plugin.set_tempo(tempo),
            _ => {}
        }
    }
}

/// The level every reverb program, as a new one stands, plays short plucked notes at, in decibels against the notes,
/// and how near it holds to it: 8 dB under, so that a Mix of about 40% gives an even, well-mixed tail.
#[cfg(test)]
#[cfg(test)]
pub(crate) const REVERB_NOTES_DECIBELS: f64 = -8.0;
#[cfg(test)]
#[cfg(test)]
pub(crate) const REVERB_NOTES_NEAR: f64 = 2.0;

/// One effect compiled from its settings, as the backend builds a block of the chain.
#[cfg(test)]
pub(crate) fn compiled_effect(pairs: &[(&str, Data)]) -> Effect {
    let spec = Data::map_of(pairs.to_vec());
    compiled(&[spec], crate::dsp::testing::RATE).remove(0)
}

/// An effect's data with the settings given, and each of the others named at zero, as a set holds an effect whose
/// other amounts are none.
#[cfg(test)]
pub(crate) fn settings_given_else_zero(others: &[&str], given: &[(&str, Data)]) -> Data {
    let mut spec: Vec<(Data, Data)> =
        others.iter().map(|key| (Data::from(*key), Data::whole(0))).collect();
    for (key, value) in given {
        spec.retain(|(held, _)| held.as_str() != Some(*key));
        spec.push(((*key).into(), value.clone()));
    }
    Data::Map(spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

    /// Every setting of every effect: a value it is nudged to through its row comes back from the effect's data, a value
    /// at its start is left out of the data, and a number past its limits is refused.
    #[test]
    fn every_effect_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
        for entry in REGISTRY {
            settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                entry.name,
                &entry.editor,
            );
        }
    }
}
