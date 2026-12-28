// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap's picture: when each echo of a sound comes and how loud it is, from the taps' own times and levels and the
//! feedback, the echoes' tone left out.

use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::format::Format;

use super::settings::MultiTapEffect;
use super::sound::MultiTap;
use super::{text, DARKNESS, DRIVE, FLUTTER, LOW_CUT, MIX, NOISE, TIME_CHANGE, TONE, WOW};
use crate::pictures::text::MSG_ONLY_VALUE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PictureKind, PicturePlan, PicturePoint, PictureRoom, PictureText, PointsSource, TextValue,
};

/// How many times as long as the longest tap the echoes are drawn over.
const DRAWN_TRIPS: f64 = 4.0;

pub(super) const PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    heading: text::MSG_ECHOES_PICTURE,
    source: PointsSource::Formula,
    moved_by: MovedBy::EveryBut(&[
        TIME_CHANGE.id(),
        TONE.id(),
        LOW_CUT.id(),
        DARKNESS.id(),
        NOISE.id(),
        DRIVE.id(),
        WOW.id(),
        FLUTTER.id(),
        MIX.id(),
    ]),
    room: PictureRoom::Tile,
    draw: DrawFunction::Curves(echoes),
}]);

fn echoes(inputs: &PictureInputs<'_>) -> Picture {
    let delay = MultiTap::compiled(&MultiTapEffect::from_data(inputs.part), inputs.rate);
    let tempo = inputs.tempo();
    let seconds = DRAWN_TRIPS * delay.longest_tap_seconds(tempo);
    let sound = PictureCurve::bars(text::MSG_SOUND_ITSELF, vec![(0.0, 1.0)]);
    let echoes = PictureCurve::bars(text::MSG_ECHOES, delay.echoes(tempo, seconds));
    let first_of_taps = delay.first_echoes(tempo).into_iter().map(|(number, place)| {
        let value = TextValue::Setting(Format::plain(), number);
        PicturePoint { place, text: PictureText { text: MSG_ONLY_VALUE, value } }
    });
    let points = first_of_taps.collect();
    let (across, up) = (PictureAxis::time(seconds), PictureAxis::level(0.0, 1.0));
    let picture = Picture::new(across, up, vec![sound, echoes]).drawn_as(PictureKind::Echoes);
    Picture { points, ..picture }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::super::constants;
    use super::*;
    use crate::constants::spec;

    /// A click comes back at the times and as loud as the bars of its picture, each trip through the feedback too, with
    /// the tone open and nothing moving or driving the echoes.
    #[test]
    fn a_click_comes_back_where_its_echoes_are_drawn() {
        let (tone, low_cut, feedback, heard, nearest) = (18_000, 20, 60, 0.05, 0.03);
        let still =
            [constants::WOW, constants::FLUTTER, spec::NOISE, spec::DRIVE, constants::DARKNESS];
        let mut pairs: Vec<(&str, Data)> =
            still.into_iter().map(|key| (key, Data::whole(0))).collect();
        pairs.extend([
            (constants::TONE, Data::whole(tone)),
            (constants::LOW_CUT, Data::whole(low_cut)),
            (spec::FEEDBACK, Data::whole(feedback)),
        ]);
        let data = Data::map_of(pairs);
        let inputs = PictureInputs::testing(&data);
        let picture = PLAN.entries()[0].pictures(&inputs).remove(0).picture;
        let mut delay = MultiTap::compiled(&MultiTapEffect::from_data(&data), inputs.rate);
        delay.set_tempo(inputs.tempo());
        let (burst_seconds, edge_share) = (0.001, 4);
        let burst = (inputs.rate * burst_seconds) as usize;
        let edge = burst / edge_share;
        let samples = (picture.across.high * inputs.rate) as usize + burst;
        let played: Vec<f64> = (0..samples)
            .map(|place| delay.process(if place < burst { 1.0 } else { 0.0 }))
            .collect();
        let echoes: Vec<&(f64, f64)> =
            picture.curves[1].points.iter().filter(|(_, level)| *level > heard).collect();
        assert!(echoes.len() > 1, "{echoes:?}");
        for (seconds, _) in &echoes {
            let place = (seconds * inputs.rate).round() as usize;
            let same = echoes.iter().filter(|(time, _)| (time - seconds).abs() * inputs.rate < 1.0);
            let drawn: f64 = same.map(|(_, level)| level).sum();
            let middle = &played[place + edge..place + burst - edge];
            let heard = middle.iter().sum::<f64>() / middle.len() as f64;
            assert!((heard - drawn).abs() < nearest, "{seconds}: {drawn} drawn, {heard} played");
        }
        let past = |place: usize| {
            echoes.iter().all(|(time, _)| {
                let begins = (time * inputs.rate) as usize;
                !(begins.saturating_sub(1)..begins + 2 * burst).contains(&place)
            })
        };
        let stray = (0..samples).filter(|place| past(*place)).map(|place| played[place].abs());
        assert!(stray.fold(0.0, f64::max) < heard * 2.0);
    }
}
