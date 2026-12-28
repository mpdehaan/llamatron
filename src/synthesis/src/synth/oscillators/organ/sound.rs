// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Organ: nine footages of each key read from one bank of 91 wheels, through the drawbars.
//!
//! A wheel's turn is a function of the motor's time alone, from where the instrument's seed set it as the song began,
//! so that every key reading a wheel reads the same wheel, as every key's contacts close on the
//! same busbar. Each key closes its nine contacts at moments a little apart, as Key Click spreads them, each contact
//! making and breaking a few times as it closes, switching its footage's wheel on wherever the wheel is in its turn, so
//! that the click is made of the key's own wheels; the bouncing contacts are after setBfree's key click
//! (`src/tonegen.c`, GPL-2.0-or-later). Over them sounds a short burst of the key's sixth harmonic, its 1⅓' wheel,
//! after the key click of Pekonen, Pihlajamäki and Välimäki's paper on tonewheel organ synthesis (DAFx-11). Each
//! drawbar steps through its nine stops about 3 dB apart, moved by the Mod Matrix and smoothed. Each footage also hears faintly (Leakage) the next wheel, which
//! its pickup hears, and the footages either side of it on the key's wiring. The percussion is a decaying copy of the key's
//! second or third harmonic, struck only when every other key was up. The vibrato scanner sweeps a short delay at
//! about 7 Hz, its sweep a function of the song's time, the instrument's one scanner, read exactly from the wheels;
//! its chorus settings mix the swept sound with the unmoved. The wheels are turned once a sample for the whole
//! instrument (`wheels.rs`), so that a key adds only its contacts.

use llamatron_core::editing::described::HasSettings;

use super::settings::{
    OrganOscillators, Percussion, PercussionDecay, PercussionHarmonic, PercussionVolume, Scanner,
};
use super::wheels::{ScannerSpan, WheelUse, Wheels, SILENT_WHEEL, WHEEL_COUNT};
use super::{
    DECAY, DRAWBARS, HARMONIC, KEY_CLICK, LEAKAGE, PERCUSSION, VIBRATO, VOLUME, WHEEL_AGE,
};
use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE, HALF};
use crate::synth::oscillators::source::SourceSpan;
use crate::synth::oscillators::{
    free_phase, type_move, OscillatorSample, OscillatorState, SampledNote,
};

/// How many drawbars the Organ has, and how many keys MIDI has, each with its footages' wheels.
pub(crate) const DRAWBAR_COUNT: usize = 9;
const KEY_COUNT: usize = 128;
/// A key's wheels: its footages', from 16' to 1', with the silent wheel at either end, so that each footage has a
/// neighbor on the wiring either side.
const ENDS: usize = 2;
const KEY_WHEELS: usize = DRAWBAR_COUNT + ENDS;
/// Each drawbar's footage, in semitones above the key: 16', 5⅓', 8', 4', 2⅔', 2', 1⅗', 1⅓' and 1'.
const FOOTAGE_SEMITONES: [i64; DRAWBAR_COUNT] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];
/// A drawbar's last stop, and the decibels between stops.
const LAST_STOP: f64 = 8.0;
const DECIBELS_A_STOP: f64 = 3.0;
/// How long a drawbar moved takes to settle, in seconds.
const DRAWBAR_GLIDE_SECONDS: f64 = 0.01;
/// How loud the drawbars sound together, against full scale.
const LEVEL: f64 = 0.18;
/// How loud each neighbor leaks into a footage at full Leakage, 30 dB under: the next wheel into its pickup, and the
/// footages either side of it on the key's wiring into its busbar.
const MOST_LEAKAGE: f64 = 0.03;
/// The longest a key's contacts take to close one after another at full Key Click, in seconds; the shortest and the
/// longest a contact bounces once it closes, Key Click setting how far it opens; how many times it breaks and makes
/// again meanwhile; and how long each make or break takes, a few samples' ramp rather than a jump, so that the switching
/// stays band-limited.
const MOST_CONTACT_SPREAD: f64 = 0.004;
const BOUNCE_SECONDS: (f64, f64) = (0.0004, 0.002);
const BOUNCES: f64 = 3.0;
const SWITCH_SECONDS: f64 = 0.00005;
/// The click's burst of the key's sixth harmonic: the footage it reads, the 1⅓', its level at full Key Click against a drawbar,
/// how fast it dies from its contact closing, in seconds, and how long it is heard.
const BURST_FOOTAGE: usize = 7;
const BURST_LEVEL: f64 = 0.4;
const BURST_SECONDS: f64 = 0.01;
const BURST_LENGTH_SECONDS: f64 = 0.07;
/// The percussion: its harmonics in semitones above the key, its times to fall 60 dB, and its levels, Normal and Soft.
const SECOND_HARMONIC: i64 = 12;
const THIRD_HARMONIC: i64 = 19;
const FAST_SECONDS: f64 = 0.4;
const SLOW_SECONDS: f64 = 1.5;
const NORMAL_LEVEL: f64 = 2.0;
const SOFT_LEVEL: f64 = 1.0;
const SIXTY_DECIBELS: f64 = 1e-3;
/// The scanner: its rate in hertz, the middle of its delay in seconds, and how far each vibrato depth sweeps it either
/// way.
const SCANNER_HERTZ: f64 = 6.9;
const SCANNER_MIDDLE_SECONDS: f64 = 0.0006;
const SCANNER_SWINGS: (f64, f64, f64) = (0.00018, 0.00033, 0.00055);
/// A triangle's slope and the quarter cycle that starts it at its middle.
const TRIANGLE_SLOPE: f64 = 4.0;
const QUARTER: f64 = 0.25;

/// How the percussion sounds, where it is on.
#[derive(Clone, Copy)]
struct PercussionVoicing {
    semitones: i64,
    keeps: f64,
    level: f64,
}

/// How the scanner sweeps, where it is on: how far, and whether the sound unmoved is mixed in.
#[derive(Clone, Copy)]
struct ScannerVoicing {
    swing_seconds: f64,
    mixes_unmoved: bool,
}

/// Whether the other keys were all up as a key went down, which strikes the percussion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeysDown {
    #[default]
    AllUp,
    OthersHeld,
}

/// What one key remembers: each drawbar's smoothed level; when each contact closes and stops bouncing; and its
/// percussion's level.
#[derive(Clone, Copy, Default)]
pub(crate) struct OrganState {
    drawbars: [f64; DRAWBAR_COUNT],
    contacts: [f64; DRAWBAR_COUNT],
    bounces: [f64; DRAWBAR_COUNT],
    percussion: f64,
}

pub struct Organ {
    wheels: Wheels,
    stops: [f64; DRAWBAR_COUNT],
    /// Each drawbar's level at its stop, worked out once, as nothing but the Mod Matrix moves it while a key sounds.
    levels: [f64; DRAWBAR_COUNT],
    /// The wheel each key's footages read, worked out once, the silent wheel either side.
    footages: [[usize; KEY_WHEELS]; KEY_COUNT],
    percussion: Option<PercussionVoicing>,
    key_click: f64,
    leakage: f64,
    wheel_age: f64,
    scanner: Option<ScannerVoicing>,
    drawbar_share: f64,
    rate: f64,
}

/// A drawbar's level at a stop, which may lie between stops where the Mod Matrix moves it: none all the way in, full all
/// the way out, 3 dB a stop between, fading to none under the first stop.
fn stop_level(stop: f64) -> f64 {
    let stop = stop.clamp(0.0, LAST_STOP);
    let first_stop_level =
        DECIBEL_BASE.powf((1.0 - LAST_STOP) * DECIBELS_A_STOP / DECIBELS_A_DECADE);
    if stop < 1.0 {
        return stop * first_stop_level;
    }
    DECIBEL_BASE.powf((stop - LAST_STOP) * DECIBELS_A_STOP / DECIBELS_A_DECADE)
}

/// How far a contact is closed at a time from the key going down, 0 to 1: open until it closes, then making and breaking
/// `BOUNCES` times until it settles, closed a larger share of each bounce as it settles, each make and break a ramp.
#[inline]
fn contact_closed(closes: f64, settles: f64, seconds: f64) -> f64 {
    if seconds >= settles {
        return 1.0;
    }
    if seconds < closes {
        return 0.0;
    }
    let settled = (seconds - closes) / (settles - closes);
    let bounce = settled * BOUNCES;
    let into = bounce.fract();
    let bounce_seconds = (settles - closes) / BOUNCES;
    let closed_share = HALF + HALF * settled;
    let making = into * bounce_seconds / SWITCH_SECONDS;
    let breaking = (closed_share - into) * bounce_seconds / SWITCH_SECONDS;
    making.min(breaking).clamp(0.0, 1.0)
}

/// A triangle from -1 to 1 at a place in its cycle, starting at its middle.
#[inline]
fn triangle(place: f64) -> f64 {
    1.0 - TRIANGLE_SLOPE * ((place + QUARTER).rem_euclid(1.0) - HALF).abs()
}

impl Organ {
    pub(crate) fn compiled(settings: &OrganOscillators, rate: f64) -> Organ {
        let percussion = (settings.get(&PERCUSSION) == Percussion::On).then(|| {
            let seconds = match settings.get(&DECAY) {
                PercussionDecay::Fast => FAST_SECONDS,
                PercussionDecay::Slow => SLOW_SECONDS,
            };
            PercussionVoicing {
                semitones: match settings.get(&HARMONIC) {
                    PercussionHarmonic::Second => SECOND_HARMONIC,
                    PercussionHarmonic::Third => THIRD_HARMONIC,
                },
                keeps: SIXTY_DECIBELS.powf(1.0 / (seconds * rate)),
                level: match settings.get(&VOLUME) {
                    PercussionVolume::Normal => NORMAL_LEVEL,
                    PercussionVolume::Soft => SOFT_LEVEL,
                },
            }
        });
        let scanner = match settings.get(&VIBRATO) {
            Scanner::Off => None,
            Scanner::V1 | Scanner::C1 => Some(SCANNER_SWINGS.0),
            Scanner::V2 | Scanner::C2 => Some(SCANNER_SWINGS.1),
            Scanner::V3 | Scanner::C3 => Some(SCANNER_SWINGS.2),
        }
        .map(|swing_seconds| ScannerVoicing {
            swing_seconds,
            mixes_unmoved: matches!(
                settings.get(&VIBRATO),
                Scanner::C1 | Scanner::C2 | Scanner::C3
            ),
        });
        let wheel_age = settings.share_of(&WHEEL_AGE);
        let stops = std::array::from_fn(|place| settings.get(&DRAWBARS[place]) as f64);
        Organ {
            wheels: Wheels::new(wheel_age, rate),
            stops,
            levels: stops.map(stop_level),
            footages: std::array::from_fn(|key| {
                std::array::from_fn(|place| match place.checked_sub(1) {
                    Some(footage) if footage < DRAWBAR_COUNT => {
                        Wheels::of(key as i64, FOOTAGE_SEMITONES[footage])
                    }
                    _ => SILENT_WHEEL,
                })
            }),
            percussion,
            key_click: settings.share_of(&KEY_CLICK),
            leakage: settings.share_of(&LEAKAGE) * MOST_LEAKAGE,
            wheel_age,
            scanner,
            drawbar_share: 1.0 - (-1.0 / (DRAWBAR_GLIDE_SECONDS * rate)).exp(),
            rate,
        }
    }

    /// Go on from the wheels of the Organ an edit replaces.
    pub(crate) fn carry_source(&mut self, from: &Organ) {
        self.wheels.carry(&from.wheels);
    }

    /// Where the instrument's wheels stood as the song began, and their spread by age, drawn from its number.
    pub(crate) fn seed(&mut self, seed: u64) {
        self.wheels.seed(seed, self.wheel_age);
    }

    /// Set a key going as its note begins: its drawbars where they stand, and the moments its contacts close and stop
    /// bouncing, drawn from the note's random number.
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        let key = &mut state.organ;
        key.drawbars = self.levels;
        key.contacts = std::array::from_fn(|place| {
            self.key_click * MOST_CONTACT_SPREAD * free_phase(random, place)
        });
        let (shortest, longest) = BOUNCE_SECONDS;
        key.bounces = std::array::from_fn(|place| {
            let bounce =
                shortest + (longest - shortest) * free_phase(random, DRAWBAR_COUNT + place);
            key.contacts[place] + bounce
        });
    }

    /// Strike the percussion where every other key was up as this one went down; else leave it silent.
    pub(crate) fn begin_among(&self, state: &mut OscillatorState, keys: KeysDown) {
        state.organ.percussion =
            if keys == KeysDown::AllUp && self.percussion.is_some() { 1.0 } else { 0.0 };
    }

    /// Turn the wheels through a span, each wheel a footage or the percussion of the keys of the pitches given reads,
    /// and the next above each footage's where it leaks, through the scanner where it is on.
    pub(crate) fn run_source(&mut self, span: SourceSpan, keys: impl Iterator<Item = f64>) {
        let mut uses = [WheelUse::Unused; WHEEL_COUNT];
        for key in keys.map(|pitch| pitch.round() as i64) {
            for semitones in FOOTAGE_SEMITONES {
                let wheel = Wheels::of(key, semitones);
                uses[wheel] = WheelUse::Read;
                if self.leakage > 0.0 {
                    let next = (wheel + 1).min(WHEEL_COUNT - 1);
                    uses[next] = uses[next].max(WheelUse::Leaking);
                }
            }
            if let Some(percussion) = self.percussion {
                uses[Wheels::of(key, percussion.semitones)] = WheelUse::Read;
            }
        }
        let scanner = self.scanner.map(|scanner| ScannerSpan {
            delays: std::array::from_fn(|place| {
                let song_time = (span.first + place as i64) as f64 / self.rate;
                let swept = SCANNER_MIDDLE_SECONDS
                    + scanner.swing_seconds * triangle(SCANNER_HERTZ * song_time);
                swept * self.rate
            }),
            mixes_unmoved: scanner.mixes_unmoved,
        });
        self.wheels.run(span, &uses, scanner.as_ref());
    }

    /// A footage's sound at a sample of the span, from the wheels of its key's footages with the silent wheel either
    /// side: its own wheel and, faintly where it leaks, the next wheel, which its pickup hears, and the footages either
    /// side of it on the key's wiring, which its busbar hears whether their drawbars are out or not.
    #[inline]
    fn footage(&self, wheels: &[usize; KEY_WHEELS], place: usize, at: usize) -> f64 {
        let wheel = wheels[place + 1];
        let own = self.wheels.at(wheel, at);
        if self.leakage == 0.0 {
            return own;
        }
        let pickup = self.wheels.at(wheel + 1, at);
        let wiring = self.wheels.at(wheels[place], at) + self.wheels.at(wheels[place + ENDS], at);
        own + self.leakage * (pickup + wiring)
    }

    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let key = note.pitch.round();
        let wheels = &self.footages[(key as usize).min(KEY_COUNT - 1)];
        let voice = &mut state.organ;
        let mut sum = 0.0;
        for place in 0..DRAWBAR_COUNT {
            let moved = note.moves.of_type[type_move::DRAWBARS[place]];
            let target = if moved == 0.0 {
                self.levels[place]
            } else {
                stop_level(self.stops[place] + moved * LAST_STOP)
            };
            let level = &mut voice.drawbars[place];
            *level += (target - *level) * self.drawbar_share;
            if *level == 0.0 || note.seconds < voice.contacts[place] {
                continue;
            }
            // A contact bouncing as it closes switches its footage's wheel on and off, the click's own sound, deeper
            // with Key Click. After setBfree's key click (src/tonegen.c), GPL-2.0-or-later.
            let open =
                1.0 - contact_closed(voice.contacts[place], voice.bounces[place], note.seconds);
            let closed = 1.0 - self.key_click * open;
            sum += *level * closed * self.footage(wheels, place, note.at);
        }
        // The click's burst of the key's sixth harmonic, through its contact. After the key click of Pekonen,
        // Pihlajamäki and Välimäki's paper on efficient tonewheel organ synthesis (DAFx-11, Paris, 2011).
        let burst_from = voice.contacts[BURST_FOOTAGE];
        if self.key_click > 0.0 && note.seconds >= burst_from && note.seconds < BURST_LENGTH_SECONDS
        {
            let closed = contact_closed(burst_from, voice.bounces[BURST_FOOTAGE], note.seconds);
            let dying = (-(note.seconds - burst_from) / BURST_SECONDS).exp();
            let wheel = self.wheels.at(wheels[BURST_FOOTAGE + 1], note.at);
            sum += self.key_click * BURST_LEVEL * closed * dying * wheel;
        }
        if let Some(percussion) = self.percussion.filter(|_| voice.percussion > 0.0) {
            let wheel = Wheels::of(key as i64, percussion.semitones);
            sum += voice.percussion * percussion.level * self.wheels.at(wheel, note.at);
            voice.percussion = crate::dsp::flushed(voice.percussion * percussion.keeps);
        }
        OscillatorSample::mono(sum * LEVEL)
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{RATE, SECOND, TENTH_SECOND};
    use crate::dsp::DECIBELS_A_POWER_DECADE;
    use crate::synth::oscillators::organ::{constants, STARTING_KEY_CLICK};
    use crate::synth::oscillators::source::SOURCE_SPAN;
    use crate::synth::oscillators::OscillatorModulation;
    use crate::FULL_PERCENT;

    /// A2, whose 16' is 55 Hz, and the harmonics of 55 Hz each drawbar sounds.
    const A2: f64 = 45.0;
    const SUB_HERTZ: usize = 55;
    const FOOTAGE_HARMONICS: [usize; DRAWBAR_COUNT] = [1, 3, 2, 4, 6, 8, 10, 12, 16];
    /// The 8' drawbar's place, and how many glide times a drawbar is given to settle.
    const EIGHT_FOOT: usize = 2;
    const SETTLING_GLIDES: usize = 10;

    /// The Organ with every drawbar in but those given, no click, leakage, age or vibrato, and the settings given.
    fn organ(pairs: &[(&str, Data)]) -> Organ {
        let mut spec: Vec<(Data, Data)> = constants::DRAWBARS
            .iter()
            .map(|drawbar| (Data::from(*drawbar), Data::whole(0)))
            .chain([
                (constants::KEY_CLICK.into(), Data::whole(0)),
                (constants::LEAKAGE.into(), Data::whole(0)),
                (constants::WHEEL_AGE.into(), Data::whole(0)),
                (constants::VIBRATO.into(), constants::OFF.into()),
            ])
            .collect();
        for (key, value) in pairs {
            spec.retain(|(held, _)| held.as_str() != Some(*key));
            spec.push(((*key).into(), value.clone()));
        }
        let mut built = Organ::compiled(&OrganOscillators::from_data(&Data::Map(spec)), RATE);
        let seed = 1;
        built.seed(seed);
        built
    }

    /// Keys held together from the song's start, struck with the other keys up or held, a number of samples of them.
    fn held(built: &mut Organ, pitches: &[f64], keys: KeysDown, samples: usize) -> Vec<f64> {
        let mut states: Vec<OscillatorState> = pitches
            .iter()
            .map(|_| {
                let mut state = OscillatorState::default();
                built.free_run(&mut state, 0.0);
                built.begin_among(&mut state, keys);
                state
            })
            .collect();
        (0..samples)
            .map(|place| {
                let at = place % SOURCE_SPAN;
                if at == 0 {
                    let span =
                        SourceSpan { at, first: place as i64, count: SOURCE_SPAN, bend: 0.0 };
                    built.run_source(span, pitches.iter().copied());
                }
                let mut sum = 0.0;
                for (state, pitch) in states.iter_mut().zip(pitches) {
                    let note = SampledNote {
                        pitch: *pitch,
                        seconds: place as f64 / RATE,
                        released: None,
                        ended: None,
                        rested: None,
                        moves: OscillatorModulation::default(),
                        rate: RATE,
                        at,
                        edit_left: crate::dsp::smoother::SETTLED,
                    };
                    sum += built.sample(state, note).left;
                }
                sum
            })
            .collect()
    }

    /// Every wheel is within a cent of equal temperament, by its gears, and not every one is exact.
    #[test]
    fn the_wheels_are_tuned_by_their_gears() {
        let wheels = Wheels::new(0.0, RATE);
        let offs: Vec<f64> = (0..WHEEL_COUNT).map(|wheel| wheels.cents_off(wheel)).collect();
        let most_cents = 1.0;
        assert!(offs.iter().all(|cents| cents.abs() < most_cents), "{offs:?}");
        assert!(offs.iter().any(|cents| *cents != 0.0));
    }

    /// Each drawbar alone sounds its footage: of the nine footages' harmonics of A2's 16', the loudest is its own.
    #[test]
    fn each_drawbar_sounds_its_footage() {
        for (place, own) in FOOTAGE_HARMONICS.iter().enumerate() {
            let mut built = organ(&[(constants::DRAWBARS[place], Data::whole(LAST_STOP as i64))]);
            let samples: Vec<f32> = held(&mut built, &[A2], KeysDown::OthersHeld, SECOND * 2)
                .iter()
                .map(|sample| *sample as f32)
                .collect();
            let level = |harmonic: usize| harmonic_decibels(&samples, SECOND, SUB_HERTZ, harmonic);
            let loudest = FOOTAGE_HARMONICS
                .iter()
                .copied()
                .max_by(|first, second| level(*first).total_cmp(&level(*second)));
            assert_eq!(loudest, Some(*own), "{}", constants::DRAWBARS[place]);
        }
    }

    /// The sum of the wheels the keys of the pitches given read, every drawbar out, as sines at the motor's time.
    fn sines(built: &Organ, pitches: &[f64], seconds: f64) -> f64 {
        let wheels = &built.wheels;
        let third = 3.0;
        let footages = pitches
            .iter()
            .flat_map(|key| FOOTAGE_SEMITONES.map(|semitones| Wheels::of(*key as i64, semitones)));
        let sum: f64 = footages
            .map(|wheel| {
                let angle = TAU * (wheels.hertz[wheel] * seconds + wheels.starts[wheel]);
                (angle.sin() + wheels.harmonics[wheel] * (third * angle).sin())
                    * wheels.levels[wheel]
            })
            .sum();
        sum * LEVEL
    }

    /// What the keys of the pitches given should sound at a sample: their sines, read through the scanner where it is
    /// on. The motor has turned a sample further than the sample's own time when the sample is read.
    fn expected(built: &Organ, pitches: &[f64], place: usize) -> f64 {
        let motor = (place + 1) as f64 / RATE;
        let Some(voicing) = built.scanner else {
            return sines(built, pitches, motor);
        };
        let song = place as f64 / RATE;
        let delay = SCANNER_MIDDLE_SECONDS + voicing.swing_seconds * triangle(SCANNER_HERTZ * song);
        let swept = sines(built, pitches, motor - delay);
        if voicing.mixes_unmoved {
            (sines(built, pitches, motor) + swept) * HALF
        } else {
            swept
        }
    }

    /// A held key is a clean sum of sines: with Key Click, Leakage and Wheel Age at none and every drawbar out, A5 alone
    /// and a C major chord sound the sum of their wheels exactly, with the scanner off, and with it at V3 and C3 the sum
    /// read at the motor's time less the scanner's delay, through span after span, any hiss under -100 dB of the sum.
    /// A delay line of each key's own, read between its samples, hissed at -34 dB on A5.
    #[test]
    fn a_held_key_is_a_clean_sum_of_its_wheels() {
        let (a5, chord) = (81.0, [60.0, 64.0, 67.0]);
        let most_stray_decibels = -100.0;
        let every_drawbar_out =
            constants::DRAWBARS.iter().map(|drawbar| (*drawbar, Data::whole(LAST_STOP as i64)));
        for scanner in [constants::OFF, constants::V3, constants::C3] {
            let pairs: Vec<(&str, Data)> =
                every_drawbar_out.clone().chain([(constants::VIBRATO, scanner.into())]).collect();
            for pitches in [&[a5][..], &chord] {
                let mut built = organ(&pairs);
                let heard = held(&mut built, pitches, KeysDown::OthersHeld, SECOND);
                let (stray, sum) = (TENTH_SECOND..SECOND)
                    .map(|place| (heard[place], expected(&built, pitches, place)))
                    .fold((0.0, 0.0), |(stray, sum), (heard, expected): (f64, f64)| {
                        let apart = heard - expected;
                        (stray + apart * apart, sum + expected * expected)
                    });
                let decibels = DECIBELS_A_POWER_DECADE * (stray / sum).log10();
                assert!(decibels < most_stray_decibels, "{scanner} {pitches:?}: {decibels}");
            }
        }
    }

    /// A drawbar's stops are about 3 dB apart, all the way in silent.
    #[test]
    fn a_drawbars_stops_are_3_db_apart() {
        let step =
            DECIBELS_A_DECADE * (stop_level(LAST_STOP) / stop_level(LAST_STOP - 1.0)).log10();
        let near = 1e-9;
        assert!((step - DECIBELS_A_STOP).abs() < near);
        assert_eq!(stop_level(0.0), 0.0);
    }

    /// The percussion strikes only when every other key was up: struck so, A2 sounds its third harmonic, E4, as well,
    /// dying away by the time a second has passed; struck with another key held, there is none.
    #[test]
    fn the_percussion_strikes_only_from_every_key_up() {
        // Each playing from an organ of its own, so that each starts from the song's start.
        let built = || {
            organ(&[
                (constants::DRAWBARS[EIGHT_FOOT], Data::whole(LAST_STOP as i64)),
                (constants::PERCUSSION, constants::ON.into()),
            ])
        };
        let struck = held(&mut built(), &[A2], KeysDown::AllUp, SECOND);
        let unstruck = held(&mut built(), &[A2], KeysDown::OthersHeld, SECOND);
        let percussion: Vec<f64> = struck.iter().zip(&unstruck).map(|(on, off)| on - off).collect();
        let energy = |samples: &[f64]| samples.iter().map(|sample| sample * sample).sum::<f64>();
        let (first, last) = (&percussion[..TENTH_SECOND], &percussion[SECOND - TENTH_SECOND..]);
        let died_away = 1e6;
        assert!(energy(first) > energy(last) * died_away);
        let pair = 2;
        let rises = first.windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count();
        let e4_in_a_tenth = 33;
        assert!(rises.abs_diff(e4_in_a_tenth) <= 1, "{rises}");
        let none = held(&mut built(), &[A2], KeysDown::OthersHeld, SECOND);
        assert_eq!(none, unstruck);
    }

    /// A drawbar the Mod Matrix pulls all the way out glides there over about its glide time, never in one jump.
    #[test]
    fn a_drawbar_moved_by_the_matrix_glides() {
        let built = organ(&[]);
        let mut state = OscillatorState::default();
        built.free_run(&mut state, 0.0);
        let four_foot = 3;
        let mut moves = OscillatorModulation::default();
        moves.of_type[type_move::DRAWBARS[four_foot]] = 1.0;
        let note = SampledNote { moves, ..SampledNote::unmoved(A2) };
        built.sample(&mut state, note);
        let after_one = state.organ.drawbars[four_foot];
        let most_in_a_sample = 0.01;
        assert!(after_one > 0.0 && after_one < most_in_a_sample, "{after_one}");
        let glide_samples = (DRAWBAR_GLIDE_SECONDS * RATE) as usize * SETTLING_GLIDES;
        for _ in 0..glide_samples {
            built.sample(&mut state, note);
        }
        let near = 1e-3;
        assert!((state.organ.drawbars[four_foot] - 1.0).abs() < near);
    }

    /// The scanner bends the pitch, more at each depth: a held A4's cycles stray furthest from 440 Hz at V3, less at V1,
    /// and not at all with the scanner off.
    #[test]
    fn the_scanner_bends_the_pitch_by_its_depth() {
        let a4 = 69.0;
        let peak_cents = |scanner: &str| {
            let mut built = organ(&[
                (constants::DRAWBARS[EIGHT_FOOT], Data::whole(LAST_STOP as i64)),
                (constants::VIBRATO, scanner.into()),
            ]);
            let samples = held(&mut built, &[a4], KeysDown::OthersHeld, SECOND);
            let mut times = Vec::new();
            for place in TENTH_SECOND..samples.len() - 1 {
                let (here, next) = (samples[place], samples[place + 1]);
                if here < 0.0 && next >= 0.0 {
                    times.push(place as f64 + here / (here - next));
                }
            }
            let pair = 2;
            let wheel = Wheels::new(0.0, RATE).hertz[Wheels::of(a4 as i64, 0)];
            let own = RATE / wheel;
            let cents_an_octave = 1200.0;
            times
                .windows(pair)
                .map(|pair| (cents_an_octave * (own / (pair[1] - pair[0])).log2()).abs())
                .fold(0.0, f64::max)
        };
        let (off, v1, v3) =
            (peak_cents(constants::OFF), peak_cents(constants::V1), peak_cents(constants::V3));
        let still = 0.5;
        assert!(off < still, "{off}");
        assert!(v1 > still && v3 > v1, "{v1} {v3}");
    }

    /// A held A3 with the starting drawbars out and the setting given, the other two of Key Click, Leakage and Wheel Age
    /// at none, a number of samples of it.
    fn a3_with(setting: &str, percent: i64, samples: usize) -> Vec<f64> {
        let a3 = 57.0;
        let mut pairs: Vec<(&str, Data)> = (0..EIGHT_FOOT + 1)
            .map(|place| (constants::DRAWBARS[place], Data::whole(LAST_STOP as i64)))
            .collect();
        pairs.push((setting, Data::whole(percent)));
        held(&mut organ(&pairs), &[a3], KeysDown::OthersHeld, samples)
    }

    /// The difference a setting makes to the held A3, against the setting at none.
    fn difference(setting: &str, percent: i64, samples: usize) -> Vec<f64> {
        let (moved, none) = (a3_with(setting, percent, samples), a3_with(setting, 0, samples));
        moved.iter().zip(&none).map(|(one, two)| one - two).collect()
    }

    fn energy(samples: &[f64]) -> f64 {
        samples.iter().map(|sample| sample * sample).sum()
    }

    /// The window the key click is measured over from the key going down, 50 ms; A3's 16', in hertz; and the samples
    /// of a millisecond.
    const CLICK_WINDOW: usize = SECOND / 20;
    const A3_SUB_HERTZ: usize = 110;
    const MILLISECOND: usize = SECOND / 1000;

    /// How a setting changes the held A3, as the energy of the difference against the sound at none: Key Click's over
    /// the first 50 ms from the key going down, the others' over a second.
    fn change_decibels(setting: &str, percent: i64) -> f64 {
        let samples = if setting == constants::KEY_CLICK { CLICK_WINDOW } else { SECOND };
        let apart = difference(setting, percent, samples);
        let none = a3_with(setting, 0, samples);
        DECIBELS_A_POWER_DECADE * (energy(&apart) / energy(&none)).log10()
    }

    /// Key Click, Leakage and Wheel Age each change the sound more at every step of their range, by a measured amount:
    /// at a quarter and at full, Key Click sounds a click 25.7 and 16.2 dB under the note's first 50 ms (25.4 at its
    /// start, 40%, where the click of bounces chopping each footage with noise, and a burst of noise, was 27.7 under),
    /// Leakage sounds a difference 37 and 25 dB under the note, and Wheel Age one 21 and 8 dB under.
    #[test]
    fn key_click_leakage_and_wheel_age_change_the_sound_across_their_range() {
        let steps = [25, 50, 75, 100];
        let least = [
            (constants::KEY_CLICK, -27.0, -17.0),
            (constants::LEAKAGE, -38.0, -26.0),
            (constants::WHEEL_AGE, -22.0, -9.5),
        ];
        for (setting, at_a_quarter, at_full) in least {
            let changes = steps.map(|percent| change_decibels(setting, percent));
            let pair = 2;
            assert!(changes.windows(pair).all(|pair| pair[1] > pair[0]), "{setting}: {changes:?}");
            assert!(
                changes[0] > at_a_quarter && changes[steps.len() - 1] > at_full,
                "{setting}: {changes:?}"
            );
        }
    }

    /// The key click rings at the note's own pitches: once A3's contacts have settled, 6 ms after the key goes down,
    /// 99% of the click's energy lies within 30 Hz of the harmonics of 110 Hz the nine footages sound, at the starting
    /// Key Click and at full, where the click of noise it replaced had died away by then.
    #[test]
    fn the_key_click_rings_at_the_notes_drawbar_harmonics() {
        let settled_milliseconds = 6;
        let settled = settled_milliseconds * MILLISECOND;
        let least_share = 0.9;
        for percent in [STARTING_KEY_CLICK, FULL_PERCENT] {
            let click = difference(constants::KEY_CLICK, percent, TENTH_SECOND);
            let share = crate::dsp::spectrum::harmonic_share(
                &click[settled..],
                SECOND,
                A3_SUB_HERTZ,
                &FOOTAGE_HARMONICS,
            );
            assert!(share > least_share, "{percent}%: {share}");
        }
    }

    /// The key click lasts about ten milliseconds: at the starting Key Click, the A3's click has 90% of its energy
    /// between 5 and 20 ms after the key goes down, where the click of noise it replaced had it by 1.3 ms, and none
    /// after its burst ends.
    #[test]
    fn the_key_click_lasts_about_ten_milliseconds() {
        let click = difference(constants::KEY_CLICK, STARTING_KEY_CLICK, TENTH_SECOND);
        let whole = energy(&click);
        let mut so_far = 0.0;
        let most = 0.9;
        let ninety = click.iter().position(|sample| {
            so_far += sample * sample;
            so_far > most * whole
        });
        let (earliest_milliseconds, latest_milliseconds) = (5, 20);
        let (earliest, latest) =
            (earliest_milliseconds * MILLISECOND, latest_milliseconds * MILLISECOND);
        assert!(ninety.is_some_and(|place| place > earliest && place < latest), "{ninety:?}");
        let burst_end = (BURST_LENGTH_SECONDS * RATE) as usize;
        assert_eq!(energy(&click[burst_end..]), 0.0);
    }
}
