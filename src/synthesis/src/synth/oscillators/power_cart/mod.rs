// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart: one voice of the 1983 home console's sound chip, its pulse, its triangle or its noise.

mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, shown, synths};

use self::settings::CartChannel;
pub(crate) use self::sound::*;
use super::chip::{SweepDirection, DUTY, NOISE};
use super::pictures::{sound_entry, sweep};
use super::{
    built, no_techniques, text as shared, tuned, Aliasing, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::sound::settings::MAX_VOICES;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part};

/// The sweep's slowest pace, at whose zero it holds the pitch; its largest step, and the step it starts on.
const SLOWEST_PACE: i64 = 8;
const LARGEST_STEP: i64 = 7;
const STARTING_STEP: i64 = 3;

pub(crate) static VOICE: Setting<ChoiceKind<CartChannel>> =
    Setting::new(spec::CHIP_VOICE, text::MSG_VOICE, ChoiceKind::named(text::MSG_VOICE_NAMES))
        .defaulting_to(CartChannel::Pulse);
pub(crate) static PACE: Setting<WholeKind> = declared::bounded(
    spec::SWEEP_PACE,
    synth_text::MSG_PACE,
    (0, SLOWEST_PACE),
    marks::MSG_PACE_SHOWN,
)
.formatted_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub(crate) static DIRECTION: Setting<ChoiceKind<SweepDirection>> = Setting::new(
    spec::SWEEP_DIRECTION,
    text::MSG_DIRECTION,
    ChoiceKind::named(shared::MSG_SWEEP_DIRECTION_NAMES),
)
.defaulting_to(SweepDirection::Down);
pub(crate) static STEP: Setting<WholeKind> = declared::bounded(
    spec::SWEEP_STEP,
    text::MSG_STEP,
    (1, LARGEST_STEP),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(STARTING_STEP);
/// Which of the chip's two pulse channels the sweep is, by its number: the first sweeps up a period further than the
/// second.
pub(crate) const FIRST_CHANNEL: i64 = 1;
const CHANNELS: [i64; 2] = [FIRST_CHANNEL, 2];
pub(crate) static CHANNEL: Setting<ListedNumberKind> =
    declared::steps(spec::CHANNEL, text::MSG_CHANNEL, &CHANNELS, shown::count)
        .defaulting_to(FIRST_CHANNEL);
pub(crate) static CHIP_TUNING: Setting<FlagKind> =
    Setting::new(spec::CHIP_TUNING, text::MSG_CHIP_TUNING, FlagKind).defaulting_to(true);
pub(crate) static CONSOLE_TONE: Setting<FlagKind> =
    Setting::new(spec::CONSOLE_TONE, text::MSG_CONSOLE_TONE, FlagKind).defaulting_to(true);

pub(crate) static POWER_CART: Part = Part {
    name: spec::POWER_CART,
    shown_name: text::MSG_POWER_CART_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: POWER_CART.name,
    part: &POWER_CART,
    build: built::<settings::PowerCartOscillators>,
    tuning: tuned::<settings::PowerCartOscillators>,
    editor: SavedObjectAccess::of::<settings::PowerCartOscillators>(),
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::One,
    range: Suitability::Any,
    suggested_range: |_| Some(0..=118),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[
        sound_entry(MovedBy::Every, wave_drawn),
        sweep(
            MovedBy::EveryBut(const { &[DUTY.id(), CONSOLE_TONE.id(), NOISE.id()] }),
            sweep_drawn,
        ),
    ]),
    gain_decibels: 0.3,
    techniques: no_techniques,
};

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::synth::sound::SynthSound;
    use crate::synth::testing::part_of;

    /// A triangle follows Env 1 as the pulse and the noise do: the sound plays with To Amp on.
    #[test]
    fn a_triangle_leaves_env_1_connected_to_the_amp() {
        let triangle = part_of(spec::POWER_CART, &[(spec::CHIP_VOICE, Data::text(spec::TRIANGLE))]);
        let sound = SynthSound::from_data(&Data::map_of(vec![(spec::OSCILLATORS, triangle)]));
        assert!(!sound.connection_off(&crate::synth::sound::settings::DISCONNECT_AMP));
        assert_eq!(sound.played().get(spec::DISCONNECT_AMP), Some(&Data::Bool(false)));
    }
}
