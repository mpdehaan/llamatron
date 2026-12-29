// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier's picture: how loud it passes each frequency from the network of the tone controls through the
//! microphone, measured from the effect itself with a click too quiet to bend it.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;

use super::settings::AmplifierEffect;
use super::sound::GuitarAmplifier;
use super::{text, BASS, BASS_DRIVE, CABINET, MIC_POSITION, MIDDLE, MODEL, PRESENCE, TREBLE};
use crate::dsp::volts::InputVolts;
use crate::pictures::measures::ClickResponse;
use crate::pictures::{responses, MovedBy, PictureEntry, PicturePlan, PointsSource};

/// How long the click is listened to, in samples: past the end of the ring of the cabinet's lowest section.
const HEARD: usize = 4_096;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_TONE_AND_SPEAKER,
    source: PointsSource::Measured,
    ..responses::entry(
        MovedBy::Only(
            const {
                &[
                    MODEL.id(),
                    BASS.id(),
                    MIDDLE.id(),
                    TREBLE.id(),
                    PRESENCE.id(),
                    CABINET.id(),
                    MIC_POSITION.id(),
                ]
            },
        ),
        |inputs| {
            let effect = AmplifierEffect::from_data(inputs.part);
            let heard = tone_and_speaker(effect, inputs.rate);
            responses::equalizer_picture(|hertz| heard.at(hertz))
        },
    )
}]);

/// What the effect makes of a click in the volts before its tone controls' network. Bass drive, which moves only a loud
/// sound, is at its start: elsewhere it would move the curve by its rounding.
fn tone_and_speaker(mut effect: AmplifierEffect, rate: f64) -> ClickResponse {
    effect.unset(&BASS_DRIVE);
    let mut amplifier = GuitarAmplifier::new(&effect, InputVolts::new(1.0), rate);
    ClickResponse::measured(HEARD, rate, |volts| amplifier.process_from_tone_network(volts))
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use llamatron_core::data::Data;

    use super::super::constants;
    use super::*;
    use crate::pictures::PictureInputs;

    /// Where the tone's controls start, and their end.
    const STARTING_PLACE: i64 = 50;
    const HIGHEST_PLACE: i64 = 100;
    /// Where in hertz each setting moves the curve the most, a control turned to its end and the cabinet off.
    const MOVED_REGIONS: [(&str, Range<f64>); 6] = [
        (constants::BASS, 20.0..200.0),
        (constants::MIDDLE, 400.0..900.0),
        (constants::TREBLE, 1_500.0..16_000.0),
        (constants::PRESENCE, 3_000.0..16_000.0),
        (constants::MIC_POSITION, 3_000.0..16_000.0),
        (constants::CABINET, 5_000.0..16_000.0),
    ];

    /// The levels of the picture of a block with one setting, with their hertz.
    fn drawn(key: &str, value: Data) -> Vec<(f64, f64)> {
        let data = Data::map_of(vec![(key, value)]);
        let mut pictures = PLAN.entries()[0].pictures(&PictureInputs::testing(&data));
        pictures.remove(0).picture.curves.remove(0).points
    }

    /// A person reads from the picture that the speaker passes little of the highest highs: at 10 kHz the curve is at
    /// least 8 dB under where it is at 1 kHz and 20 dB under the lows at 100 Hz, which are near the middle of the axis.
    #[test]
    fn it_shows_the_speakers_top_falling() {
        let points = drawn(constants::BASS, Data::whole(STARTING_PLACE));
        let read_at = [100.0_f64, 1_000.0, 10_000.0];
        let [low, middle, high] = read_at.map(|hertz| {
            let near = |point: &&(f64, f64)| point.0 >= hertz;
            points.iter().find(near).map(|point| point.1).expect("a point there")
        });
        let (from_middle, from_lows, off_center) = (8.0, 20.0, 6.0);
        assert!(middle - high >= from_middle, "{middle:.1} dB, then {high:.1}");
        assert!(low - high >= from_lows && low.abs() < off_center, "{low:.1} dB, {high:.1}");
    }

    /// Each control of the tone, the cabinet and the microphone's place moves the curve by at least 4 dB somewhere,
    /// which is seen, and where: the lows, the middle or the highs.
    #[test]
    fn every_control_that_it_shows_moves_the_curve_in_its_own_region() {
        let start = drawn(constants::BASS, Data::whole(STARTING_PLACE));
        let least = 4.0;
        for (key, region) in &MOVED_REGIONS {
            let is_cabinet = *key == constants::CABINET;
            let end = Data::whole(HIGHEST_PLACE);
            let moved = drawn(key, if is_cabinet { Data::text(constants::OFF) } else { end });
            let apart = start.iter().zip(&moved).map(|(from, to)| (from.0, (to.1 - from.1).abs()));
            let (hertz, most) =
                apart.max_by(|a, b| a.1.total_cmp(&b.1)).expect("the curve has points");
            assert!(most >= least && region.contains(&hertz), "{key}: {most:.1} dB at {hertz:.0}");
        }
    }
}
