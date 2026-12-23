// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of a reverb's tail: when it begins after a sound, and when each frequency of it has fallen 60 dB.

use super::text;
use crate::pictures::text::MSG_TIME;
use crate::pictures::{
    AxisUnit, DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PointsSource, FREQUENCY, RESPONSE_POINTS,
};

/// The shortest time that a tail is drawn against, in seconds.
const LEAST_DRAWN_SECONDS: f64 = 0.5;

/// The entry of a reverb's tail.
pub(crate) const fn tail(
    moved_by: MovedBy,
    draw: fn(&PictureInputs<'_>) -> Picture,
) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_TAIL_PICTURE,
        source: PointsSource::Formula,
        moved_by,
        draw: DrawFunction::Curves(draw),
    }
}

/// When a tail begins, in seconds after its sound, and the highest frequency that the reverb passes, in hertz.
#[derive(Clone, Copy)]
pub(crate) struct TailBounds {
    pub(crate) begins: f64,
    pub(crate) top_hertz: f64,
}

/// The picture of a tail from how long each frequency takes to fall 60 dB, in seconds.
pub(crate) fn tail_picture(bounds: TailBounds, fall_seconds: impl Fn(f64) -> f64) -> Picture {
    let TailBounds { begins, top_hertz } = bounds;
    let passed = FREQUENCY.places(RESPONSE_POINTS).take_while(|hertz| *hertz <= top_hertz);
    let ends: Vec<(f64, f64)> = passed.map(|hertz| (hertz, begins + fall_seconds(hertz))).collect();
    let longest = ends.iter().map(|(_, end)| *end).fold(LEAST_DRAWN_SECONDS, f64::max);
    let starts = ends.iter().map(|(hertz, _)| (*hertz, begins)).collect();
    let up = PictureAxis::even(MSG_TIME, AxisUnit::Seconds, 0.0, longest);
    let curves = vec![
        PictureCurve::line(text::MSG_TAIL_BEGINS, starts),
        PictureCurve::line(text::MSG_TAIL_ENDS, ends),
    ];
    Picture::new(FREQUENCY, up, curves)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::response::decibels_of;
    use crate::dsp::testing::{band_levels, measured_decay, sine, RATE};
    use crate::dsp::{decibel_gain, Random};
    use crate::effects::{self, EffectEntry};
    use crate::pictures::measures::ClickResponse;
    use crate::pictures::text::MSG_RESPONSE;
    use crate::synth::sound::testing::TriedComponent;

    /// The frequencies that the tails are read at, low, middling and high.
    const TAIL_HERTZ: [f64; 3] = [250.0, 1_000.0, 4_000.0];

    /// An effect at some settings, with its picture there.
    struct DrawnEffect {
        entry: &'static EffectEntry,
        data: Data,
        picture: Picture,
    }

    impl DrawnEffect {
        /// Every effect that a formula draws under a heading, at its start and with each setting that moves the
        /// picture at each value that it is tried at.
        fn every(heading: &str) -> Vec<DrawnEffect> {
            let of_component = |component: TriedComponent| {
                let entry = effects::entry(component.name)?;
                let is_asked = |drawn: &&PictureEntry| {
                    drawn.heading == heading && drawn.source == PointsSource::Formula
                };
                let drawn = entry.pictures.entries().iter().find(is_asked)?;
                let start = component.starting();
                let settings = component.settings(start);
                let moving = settings.iter().filter(|tried| drawn.moved_by.includes(tried.setting));
                let moved = moving.flat_map(|tried| {
                    tried.values.iter().filter_map(|value| component.stored(start, tried, value))
                });
                let data: Vec<Data> = moved.chain([start.clone()]).collect();
                let picture =
                    |data: &Data| drawn.pictures(&PictureInputs::testing(data)).remove(0).picture;
                let with_picture =
                    |data: Data| DrawnEffect { entry, picture: picture(&data), data };
                Some(data.into_iter().map(with_picture).collect::<Vec<_>>())
            };
            let mut components = TriedComponent::every();
            components.retain(|component| component.slot == spec::EFFECTS);
            components.into_iter().filter_map(of_component).flatten().collect()
        }

        /// The effect itself, playing a sample at a time.
        fn playing(&self) -> impl FnMut(f64) -> f64 {
            let mut effect = effects::compiled(std::slice::from_ref(&self.data), RATE).remove(0);
            move |sample| {
                let mut played = [sample as f32];
                effect.apply(&mut played);
                f64::from(played[0])
            }
        }

        /// What a comparison's failure names it by.
        fn named(&self) -> String {
            format!("{} {:?}", self.entry.name, self.data)
        }
    }

    /// Every equalizer and filter that an effect is, heard whole, passes each frequency of a quiet click as its picture
    /// draws it, its make-up gain left out.
    #[test]
    fn every_drawn_response_is_what_the_effect_does_to_a_quiet_click() {
        let (heard, between, nearest, quietest) = (16_384, 8, 0.5, -40.0);
        let mut apart = Vec::new();
        for effect in DrawnEffect::every(MSG_RESPONSE) {
            if effect.entry.mix.is_some() {
                continue;
            }
            let gain = decibel_gain(effect.entry.gain_decibels);
            let mut playing = effect.playing();
            let click = ClickResponse::measured(heard, RATE, |sample| playing(sample) / gain);
            for (hertz, drawn) in effect.picture.curves[0].points.iter().step_by(between) {
                let level = decibels_of(click.at(*hertz));
                let played = level.clamp(effect.picture.up.low, effect.picture.up.high);
                if (drawn - played).abs() > nearest && level > quietest {
                    apart.push(format!(
                        "{}: {hertz:.0} Hz drawn {drawn:.2}, played {played:.2}",
                        effect.named()
                    ));
                }
            }
        }
        assert!(apart.is_empty(), "{apart:#?}");
    }

    /// Every reverb's tail falls at each frequency about as fast as its picture draws the frequencies within a third of
    /// an octave of it, read from a burst of noise through the effect itself, over the first half of its fall, where
    /// that is longer than a trip round the reverb's lines and short enough to read.
    #[test]
    fn every_drawn_tail_falls_as_the_effects_own_does() {
        let (burst_seconds, frame, shortest, longest) = (0.05, 1_024, 1.2, 4.0);
        let (from_share, to_share, nearest, noise_seed) = (0.1, 0.5, 0.25, 7);
        let (lower, higher) = (0.8, 1.25);
        let mut apart = Vec::new();
        for effect in DrawnEffect::every(text::MSG_TAIL_PICTURE) {
            let [begins, ends] = &effect.picture.curves[..] else { panic!("two curves") };
            let falls = |hertz: f64| {
                let place = ends.points.iter().position(|(at, _)| *at >= hertz)?;
                let begun = begins.points[place].1;
                let fall = ends.points[place].1 - begun;
                (shortest..longest).contains(&fall).then_some((ends.points[place].0, begun, fall))
            };
            let asked: Vec<(f64, f64, f64)> = TAIL_HERTZ.into_iter().filter_map(falls).collect();
            let until =
                |(_, begun, fall): &(f64, f64, f64)| begun + burst_seconds + fall * to_share;
            let seconds = asked.iter().map(until).fold(0.0, f64::max);
            let mut random = Random::new(noise_seed);
            let burst = (0..(seconds * RATE) as usize).map(|place| {
                let is_sounding = (place as f64) < burst_seconds * RATE;
                if is_sounding {
                    random.between(-1.0, 1.0) / 2.0
                } else {
                    0.0
                }
            });
            let played: Vec<f64> = burst.map(effect.playing()).collect();
            for (hertz, begun, fall) in asked {
                let levels = band_levels(&played, hertz, frame);
                let at =
                    |share: f64| ((begun + burst_seconds + fall * share) * RATE) as usize / frame;
                let heard = measured_decay(&levels[at(from_share)..at(to_share)], frame);
                let is_near = |(place, end): &(f64, f64)| {
                    (lower..higher).contains(&(place / hertz))
                        && (heard / (end - begun) - 1.0).abs() < nearest
                };
                if !ends.points.iter().any(is_near) {
                    apart.push(format!(
                        "{}: {hertz:.0} Hz drawn {fall:.2} s, played {heard:.2} s",
                        effect.named()
                    ));
                }
            }
        }
        assert!(apart.is_empty(), "{apart:#?}");
    }

    /// Every reverb's shortest tails, whose sound goes only a few times round its lines, are 60 dB under their loudest
    /// about when their picture ends them, read from a burst at the frequency through the effect itself.
    #[test]
    fn every_short_tail_ends_as_it_is_drawn() {
        // The band that a frequency is read in takes a dozen of its periods to fall 60 dB itself.
        let (longest, near_periods, near_share) = (1.2, 12.0, 0.25);
        let (burst, frame, fallen) = (1_024, 256, 60.0);
        let mut apart = Vec::new();
        for mut effect in DrawnEffect::every(text::MSG_TAIL_PICTURE) {
            effect.data.set(spec::MIX, Data::whole(crate::FULL_PERCENT));
            let [begins, ends] = &effect.picture.curves[..] else { panic!("two curves") };
            for asked in TAIL_HERTZ {
                let Some(place) = ends.points.iter().position(|(at, _)| *at >= asked) else {
                    continue;
                };
                let ((hertz, ended), (_, begun)) = (ends.points[place], begins.points[place]);
                if ended - begun >= longest {
                    continue;
                }
                let entering = (0..((2.0 * ended + 1.0) * RATE) as usize).map(|place| {
                    let swell = sine(RATE / (2 * burst) as f64, 1.0, place.min(burst));
                    sine(hertz, swell * swell / 2.0, place)
                });
                let played: Vec<f64> = entering.map(effect.playing()).collect();
                let levels = band_levels(&played, hertz, frame);
                let loudest = levels.iter().copied().fold(f64::MIN, f64::max);
                let last = levels.iter().rposition(|level| *level > loudest - fallen);
                let heard = (last.map_or(0, |last| last * frame) as f64 - burst as f64) / RATE;
                let near =
                    near_periods / hertz + near_share * (ended - begun) + burst as f64 / RATE;
                if (heard - ended).abs() > near {
                    apart.push(format!(
                        "{}: {hertz:.0} Hz drawn to {ended:.2} s, played to {heard:.2} s",
                        effect.named()
                    ));
                }
            }
        }
        assert!(apart.is_empty(), "{apart:#?}");
    }
}
