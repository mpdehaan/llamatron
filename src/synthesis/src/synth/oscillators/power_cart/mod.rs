// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart: one voice of the 1983 home console's sound chip, its pulse, its triangle or its noise.

pub mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, synths};

use self::settings::{CartChannel, Channel, PowerCartOscillators};
pub use self::sound::*;
use super::chip::SweepDirection;
use super::text as shared;
use crate::constants::spec;
use crate::{declared, Disconnection, MatrixOffers, Part};

/// The sweep's slowest pace, at whose zero it holds the pitch; its largest step, and the step it starts on.
const SLOWEST_PACE: i64 = 8;
const LARGEST_STEP: i64 = 7;
const STARTING_STEP: i64 = 3;

pub static VOICE: SettingDeclaration<ChoiceKind<CartChannel>> = SettingDeclaration::new(
    spec::CHIP_VOICE,
    text::MSG_VOICE,
    ChoiceKind::named(text::MSG_VOICE_NAMES),
)
.defaulting_to(CartChannel::Pulse);
pub static PACE: SettingDeclaration<WholeKind> =
    declared::bounded(spec::SWEEP_PACE, text::MSG_PACE, (0, SLOWEST_PACE), marks::MSG_PACE_SHOWN)
        .shown_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub static DIRECTION: SettingDeclaration<ChoiceKind<SweepDirection>> = SettingDeclaration::new(
    spec::SWEEP_DIRECTION,
    text::MSG_DIRECTION,
    ChoiceKind::named(shared::MSG_SWEEP_DIRECTION_NAMES),
)
.defaulting_to(SweepDirection::Down);
pub static STEP: SettingDeclaration<WholeKind> = declared::bounded(
    spec::SWEEP_STEP,
    text::MSG_STEP,
    (1, LARGEST_STEP),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(STARTING_STEP);
pub static CHANNEL: SettingDeclaration<ChoiceKind<Channel>> = SettingDeclaration::new(
    spec::CHANNEL,
    text::MSG_CHANNEL,
    ChoiceKind::named(text::MSG_CHANNEL_NAMES),
)
.defaulting_to(Channel::First);
pub static CHIP_TUNING: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::CHIP_TUNING, text::MSG_CHIP_TUNING, FlagKind).defaulting_to(true);
pub static CONSOLE_TONE: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::CONSOLE_TONE, text::MSG_CONSOLE_TONE, FlagKind)
        .defaulting_to(true);

pub static POWER_CART: Part = Part {
    name: spec::POWER_CART,
    shown_name: text::MSG_POWER_CART_NAME,
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::DETUNE, spec::FINE],
    },
    unhooks: &[Disconnection::when(spec::DISCONNECT_AMP, PowerCartOscillators::plays_a_triangle)],
};

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::synth::testing::part_of;

    #[test]
    fn the_power_cart_disconnects_the_amp_on_a_triangle_and_on_no_other_voice() {
        let [disconnection] = POWER_CART.unhooks else { panic!("one disconnection") };
        assert_eq!(disconnection.connection, spec::DISCONNECT_AMP);
        for (voice, is_off) in [(spec::TRIANGLE, true), (spec::PULSE, false), (spec::NOISE, false)]
        {
            let part = part_of(spec::POWER_CART, &[(spec::CHIP_VOICE, Data::text(voice))]);
            assert_eq!(disconnection.is_off(&part), is_off, "{voice}");
        }
        assert!(!disconnection.is_off(&part_of(spec::POWER_CART, &[])), "the pulse it starts on");
    }
}
