// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of the amplifier's models: each one's list of elements, its power stage, its supply and the make-up of
//! its loudness.
//!
//! The British model's values are the parts of the published circuit diagrams of a 100-watt amplifier with a master
//! volume (1981 and 1988), and the volts of its supplies are those that the diagram of 1981 gives.

use super::controls::Control;
use super::power_stage::PowerParts;
use super::supply::SupplyParts;
use super::tone_filters::{ToneFilterParts, ToneRegion, TONE_FILTERS};
use super::{constants, text};
use crate::dsp::bass_drive::LimitedGain;
use crate::dsp::circuit::{BypassedResistor, CircuitControl, CircuitElement, PotParts, SupplyNode};
use crate::dsp::tone_network::NetworkParts;
use crate::dsp::tube_stage::StageParts;

/// How many places of Gain and of Master, evenly from 0 to 100, the make-up is given at.
pub(crate) const MAKE_UP_POINTS: usize = 9;
/// The make-up in decibels at each place of Gain, and there at each of Master.
pub(crate) type MakeUpTable = [[f64; MAKE_UP_POINTS]; MAKE_UP_POINTS];

/// The models.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AmplifierModel {
    British,
}

/// Each model's word in the set file, and its name shown.
pub(crate) const MODEL_WORDS: &[&str] = &[constants::BRITISH];
pub(crate) static MODEL_NAMES: &[(&str, &str)] = &[(constants::BRITISH, text::MSG_BRITISH)];

impl AmplifierModel {
    pub(crate) fn parts(self) -> &'static ModelParts {
        match self {
            AmplifierModel::British => &BRITISH,
        }
    }
}

/// The values of a model.
pub(crate) struct ModelParts {
    /// The preamp, from the input to the power stage.
    pub(crate) elements: &'static [CircuitElement],
    pub(crate) power: PowerParts,
    pub(crate) supply: SupplyParts,
    /// What the tone controls add after the speaker to what their circuit does, so that each is plainly heard and moves
    /// the sound evenly: measured on an organ, a guitar's chords and a saw.
    pub(super) tone_filters: [ToneFilterParts; TONE_FILTERS],
    /// How many times the rate is doubled for everything from the input to the output transformer.
    pub(crate) doublings: usize,
    /// The make-up that leaves a guitar's hard chords as loud as they come in, measured with them through a cabinet,
    /// and how many decibels more it is with none.
    pub(crate) make_up: MakeUpTable,
    pub(crate) more_with_no_cabinet: f64,
}

pub(crate) const BRITISH_NETWORK: NetworkParts = NetworkParts {
    treble_ohms: 220_000.0,
    bass_ohms: 1_000_000.0,
    middle_ohms: 22_000.0,
    resistor_ohms: 33_000.0,
    treble_farads: 470e-12,
    bass_farads: 22e-9,
    middle_farads: 22e-9,
};

/// The two resistors of 470 kilohms with 470 picofarads across them, before Gain and before the third stage.
const BRITISH_HIGHS_PAST: BypassedResistor = BypassedResistor { ohms: 470_000.0, farads: 470e-12 };

static BRITISH_ELEMENTS: [CircuitElement; 15] = [
    CircuitElement::Divider {
        upper: BypassedResistor { ohms: 68_000.0, farads: 0.0 },
        lower_ohms: 1_000_000.0,
    },
    CircuitElement::Stage(
        StageParts {
            plate_ohms: 100_000.0,
            cathode_ohms: 2_700.0,
            cathode_farads: Some(0.68e-6),
            supply_volts: 280.0,
        },
        SupplyNode::Far,
    ),
    CircuitElement::LowCut { farads: 22e-9, ohms: 1_470_000.0 },
    CircuitElement::Pot(PotParts {
        control: CircuitControl::Gain,
        ohms: 1_000_000.0,
        open_at: 0.8,
        decades: 2.0,
        top_farads: 1e-9,
        before: BRITISH_HIGHS_PAST,
    }),
    CircuitElement::Boost { control: CircuitControl::Gain, from: 0.8, decibels: 10.0 },
    // The gain and the limit of the second and the third stage together, measured with a low tone.
    CircuitElement::TakeLows(LimitedGain { gain: 134.0, limited_at: 0.64 }),
    CircuitElement::Stage(
        StageParts {
            plate_ohms: 100_000.0,
            cathode_ohms: 10_000.0,
            cathode_farads: None,
            supply_volts: 280.0,
        },
        SupplyNode::Far,
    ),
    CircuitElement::LowCut { farads: 22e-9, ohms: 940_000.0 },
    CircuitElement::Divider { upper: BRITISH_HIGHS_PAST, lower_ohms: 470_000.0 },
    CircuitElement::Stage(
        StageParts {
            plate_ohms: 100_000.0,
            cathode_ohms: 820.0,
            cathode_farads: None,
            supply_volts: 290.0,
        },
        SupplyNode::Near,
    ),
    CircuitElement::Follower { conducts_over: 60.0, plate_ohms: 100_000.0 },
    CircuitElement::ReturnLows,
    CircuitElement::Network { parts: BRITISH_NETWORK, bass_exponent: 3.32 },
    CircuitElement::Level { control: CircuitControl::Master, decibels: [-40.0, -20.0, 0.0] },
    CircuitElement::LowCut { farads: 22e-9, ohms: 1_000_000.0 },
];

pub(crate) static BRITISH: ModelParts = ModelParts {
    elements: &BRITISH_ELEMENTS,
    power: PowerParts {
        splitter_volts: 330.0,
        splitter_plate_ohms: 91_000.0,
        splitter_cathode_ohms: 470.0,
        splitter_tail_ohms: 14_700.0,
        coupling_farads: 22e-9,
        leak_ohms: 220_000.0,
        grid_ohms: 5_600.0,
        bias_volts: 42.0,
        both_conduct: 0.5,
        own_ohms: 5.0,
        feedback_decibels: 6.0,
        presence_ohms: 4_700.0,
        presence_farads: 0.1e-6,
        lowest_hertz: 30.0,
        highest_hertz: 12_000.0,
        limited_at_volts: 2.1,
    },
    supply: SupplyParts { most_fall: 0.06, seconds: 0.004, filter_seconds: 0.5 },
    tone_filters: [
        ToneFilterParts {
            control: Control::Bass,
            region: ToneRegion::Under { hertz: 200.0 },
            decibels: [-7.0, -2.2, 0.0, 5.5, 10.5],
        },
        ToneFilterParts {
            control: Control::Middle,
            region: ToneRegion::Around { hertz: 600.0, quality: 0.9 },
            decibels: [-8.0, -4.2, 0.0, 4.4, 8.5],
        },
        ToneFilterParts {
            control: Control::Treble,
            region: ToneRegion::Over { hertz: 1_300.0 },
            decibels: [-5.0, -2.8, 0.0, 3.2, 6.5],
        },
        ToneFilterParts {
            control: Control::Presence,
            region: ToneRegion::Over { hertz: 3_000.0 },
            decibels: [-10.0, -5.0, 0.0, 5.0, 10.0],
        },
    ],
    doublings: 3,
    make_up: [
        [1.3, -3.7, -8.5, -13.3, -17.3, -20.1, -21.7, -22.7, -23.3],
        [-4.0, -8.9, -13.7, -18.0, -20.5, -22.0, -22.8, -23.4, -23.8],
        [-7.4, -12.3, -16.9, -20.7, -22.1, -22.9, -23.5, -23.9, -24.0],
        [-9.3, -14.2, -18.6, -21.8, -22.8, -23.4, -23.8, -24.0, -24.1],
        [-10.0, -14.8, -19.2, -21.9, -22.9, -23.4, -23.7, -23.8, -23.9],
        [-10.0, -14.9, -19.1, -21.6, -22.6, -23.1, -23.4, -23.5, -23.5],
        [-10.0, -14.8, -19.0, -21.3, -22.4, -23.0, -23.2, -23.3, -23.4],
        [-10.1, -14.9, -19.0, -21.2, -22.2, -22.8, -23.1, -23.1, -23.2],
        [-10.4, -15.1, -19.1, -21.3, -22.2, -22.8, -23.0, -23.1, -23.1],
    ],
    more_with_no_cabinet: 5.2,
};
