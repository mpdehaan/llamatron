// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's settings as an object, and its modes: each mode one table of the settings it shows and reads, its
//! strings, pickups and circuit, so that the columns, the sound and the fretting hand follow the mode.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet;

use super::board::BoardFeel;
use super::electric::{PickupCircuit, PickupPlaces};
use super::fingering::{FrettingHand, OpenTuning};
use super::resting_hand::RingLaw;
use super::strings::StringPhysics;
use super::touches::{GuitarHands, GuitarTechnique, TechniqueSlots};
use super::{
    bass, constants as words, electric, text, ALWAYS_PALM_MUTE, BASS_PLAYED_WITH, BASS_RING_TIME,
    BASS_STRINGS, BASS_TUNING, BEND_AMOUNT, BEND_TIME, BODY, FRETLESS, HARDNESS, MODE, MWAH,
    PALM_MUTE_DEPTH, PICKUPS, PICKUP_TYPE, PICK_NOISE, PICK_POSITION, PLAYED_WITH, POSITION,
    RING_TIME, STRINGS, STRINGS_RING, STRUM_CHORDS, TONE, TUNING,
};
use crate::dsp::{decibel_gain, MILLISECONDS_A_SECOND};
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, LaneEnd, OscillatorSettings};
use crate::FULL_PERCENT;

/// The tab of what the instrument is made of.
const HARDWARE: TabName = TabName::new(words::HARDWARE_TAB, text::MSG_HARDWARE_TAB);
/// The tab of what the two hands do on it.
const STYLE: TabName = TabName::new(words::STYLE_TAB, text::MSG_STYLE_TAB);

/// Millimeters in a meter.
const MILLIMETERS: f64 = 1_000.0;

/// What the Guitar is: an electric guitar, or an electric bass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GuitarMode {
    Electric,
    Bass,
}

impl ClosedSet for GuitarMode {
    const ALL: &'static [GuitarMode] = &[GuitarMode::Bass, GuitarMode::Electric];
    const WORDS: &'static [&'static str] = &[words::BASS, words::ELECTRIC];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl GuitarMode {
    /// Its table.
    pub(crate) fn table(self) -> &'static ModeTable {
        match self {
            GuitarMode::Electric => &electric::ELECTRIC_GUITAR,
            GuitarMode::Bass => &bass::BASS,
        }
    }
}

/// One mode of the Guitar: its techniques in the order of the keyswitch slots that choose them; the settings that choose
/// how it is played, its Ring time and its tuning; how long its lowest string is heard under a hand that comes to rest
/// on it; how many octaves over the one from middle C a tune is played on it; how far its sound is turned, in decibels,
/// to play there as loud as the Electric mode in its own register; how much louder each string plays than its levels
/// alone make it, in decibels, the highest string first, a string under the last of them as that one; what it is played
/// with where its strings play without that; how far a pluck pulls its strings, as a multiple of a guitar's; whether
/// Fretless takes its frets away; its strings, each string's pickups and the pickups' circuit as its settings build
/// them; and the settings of its own, shown only in this mode.
pub(crate) struct ModeTable {
    pub(crate) techniques: &'static [GuitarTechnique],
    pub(crate) played_with: &'static Setting<ChoiceKind<PlayedWith, NamedWords>>,
    pub(crate) ring_time: &'static Setting<WholeKind>,
    pub(crate) ring_law: RingLaw,
    pub(crate) tuning: &'static Setting<ChoiceKind<OpenTuning, NamedWords>>,
    pub(crate) register_octaves: i64,
    pub(crate) gain_decibels: f64,
    pub(crate) string_decibels: &'static [f64],
    pub(crate) string_decibels_unused_with: &'static [PlayedWith],
    pub(crate) pull: f64,
    pub(crate) can_be_fretless: bool,
    pub(crate) strung: fn(&GuitarOscillators) -> Vec<StringPhysics>,
    pub(crate) pickups: fn(&GuitarOscillators, usize, usize) -> PickupPlaces,
    pub(crate) circuit: fn(&GuitarOscillators, f64) -> PickupCircuit,
    pub(crate) own: &'static [SettingId],
}

impl ModeTable {
    /// What the notes of each of a count of strings are multiplied by, the lowest string first, where the strings are
    /// played with something.
    pub(crate) fn string_shares(&self, played_with: PlayedWith, strings: usize) -> Vec<f64> {
        let decibels = |strings_over: usize| {
            let own = self.string_decibels.get(strings_over).or(self.string_decibels.last());
            own.copied().unwrap_or(0.0)
        };
        if self.string_decibels_unused_with.contains(&played_with) {
            vec![1.0; strings]
        } else {
            (0..strings).rev().map(decibels).map(decibel_gain).collect()
        }
    }
}

/// What sets the strings moving: a plectrum, fingers, a tapping finger, a slapping thumb and popping finger, or a
/// thumb with the palm resting on the strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlayedWith {
    Plectrum,
    Fingers,
    Tapping,
    Slap,
    MutedThumb,
}

impl ClosedSet for PlayedWith {
    const ALL: &'static [PlayedWith] = &[
        PlayedWith::Plectrum,
        PlayedWith::Fingers,
        PlayedWith::Tapping,
        PlayedWith::Slap,
        PlayedWith::MutedThumb,
    ];
    const WORDS: &'static [&'static str] =
        &[words::PLECTRUM, words::FINGERS, words::TAPPING, words::SLAP, words::MUTED_THUMB];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl PlayedWith {
    /// Whether it plays softer notes than a pick or a fingertip does.
    pub(crate) fn is_soft(self) -> bool {
        match self {
            PlayedWith::Plectrum | PlayedWith::Fingers => false,
            PlayedWith::Tapping | PlayedWith::Slap | PlayedWith::MutedThumb => true,
        }
    }
}

/// How long a string rings: until the next note, until it is played again, or for as long as its note is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RingLength {
    NextNote,
    PlayedAgain,
    Written,
}

impl ClosedSet for RingLength {
    const ALL: &'static [RingLength] =
        &[RingLength::NextNote, RingLength::PlayedAgain, RingLength::Written];
    const WORDS: &'static [&'static str] = &[words::NEXT_NOTE, words::PLAYED_AGAIN, words::WRITTEN];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl RingLength {
    /// What ends a note in its lane.
    pub(crate) fn lane_end(self) -> LaneEnd {
        match self {
            RingLength::NextNote => LaneEnd::AtNextNote,
            RingLength::PlayedAgain => LaneEnd::WhenPlayedAgain,
            RingLength::Written => LaneEnd::AtItsEnd,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GuitarOscillators {
    settings: Settings,
}

impl GuitarOscillators {
    /// A percent setting's value as a share from 0 to 1.
    pub(super) fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }

    /// The table of its mode.
    pub(crate) fn table(&self) -> &'static ModeTable {
        self.get(&MODE).table()
    }

    /// Whether its mode shows a setting: one every mode has, or one of the mode's own.
    fn shows(&self, setting: SettingId) -> bool {
        let is_own = |mode: &GuitarMode| mode.table().own.contains(&setting);
        !GuitarMode::ALL.iter().any(is_own) || self.table().own.contains(&setting)
    }

    /// Whether it shows Mwah: a fretless bass.
    fn shows_mwah(&self) -> bool {
        self.shows(MWAH.id()) && self.get(&FRETLESS)
    }

    /// Whether its strings ring until the next note, and so the hand comes to rest on them once no note is down.
    fn rings_to_next_note(&self) -> bool {
        self.get(&STRINGS_RING) == RingLength::NextNote
    }

    /// Whether it shows a mode's Ring time.
    fn shows_ring_time(&self, setting: SettingId) -> bool {
        self.shows(setting) && self.rings_to_next_note()
    }

    /// How long the hand takes to come to rest on its strings once no note is down, in seconds, for its lowest string to
    /// be heard for its mode's Ring time; none where they do not ring until the next note.
    pub(super) fn seconds_to_rest(&self) -> Option<f64> {
        let table = self.table();
        let heard = self.get(table.ring_time) as f64 / MILLISECONDS_A_SECOND;
        self.rings_to_next_note().then(|| table.ring_law.seconds_to_rest(heard))
    }

    /// The tuning its mode reads.
    pub(crate) fn tuning(&self) -> OpenTuning {
        self.get(self.table().tuning)
    }

    /// The fretting hand that its tuning, its Position and what plays its strings set, which places hand-written notes.
    pub(crate) fn fretting_hand(&self) -> FrettingHand {
        FrettingHand {
            tuning: self.tuning(),
            capo: 0,
            position: self.get(&POSITION),
            techniques: TechniqueSlots::new(self.table().techniques),
            taps_all: self.played_with() == PlayedWith::Tapping,
        }
    }

    /// What plays its strings, as its mode's setting says.
    fn played_with(&self) -> PlayedWith {
        self.get(self.table().played_with)
    }

    /// Whether the picking hand plays where Pick position says: a tapping and a slapping hand have a place of their own.
    fn has_pick_position(&self) -> bool {
        !matches!(self.played_with(), PlayedWith::Tapping | PlayedWith::Slap)
    }

    /// Whether a plectrum plays its strings.
    fn has_plectrum(&self) -> bool {
        self.played_with() == PlayedWith::Plectrum
    }

    /// How loud its pick's scrape is, as a share, off where no plectrum plays.
    fn pick_noise(&self) -> f64 {
        if self.has_plectrum() {
            self.share_of(&PICK_NOISE)
        } else {
            0.0
        }
    }

    /// The hands that play its strings, as its mode's settings set them.
    pub(crate) fn hands(&self) -> GuitarHands {
        let table = self.table();
        let is_fretless = table.can_be_fretless && self.get(&FRETLESS);
        let mwah = self.get(&MWAH) as f64 / FULL_PERCENT as f64;
        GuitarHands {
            played_with: self.played_with(),
            pick_position: self.get(&PICK_POSITION) as f64 / MILLIMETERS,
            hardness: self.share_of(&HARDNESS),
            strums_chords: self.get(&STRUM_CHORDS),
            pick_noise: self.pick_noise(),
            palm_mute_depth: self.share_of(&PALM_MUTE_DEPTH),
            pull: table.pull,
            strings: (table.strung)(self).len(),
            fretless: is_fretless.then(|| BoardFeel::from_mwah(mwah)),
            techniques: TechniqueSlots::new(table.techniques),
            always_palm_mute: self.get(&ALWAYS_PALM_MUTE),
        }
    }
}

impl HasSettings for GuitarOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GuitarOscillators {
    fn of(settings: Settings) -> GuitarOscillators {
        GuitarOscillators { settings }
    }

    /// Two tabs of three columns: what the instrument is made of, and what its two hands do; each setting a mode has of
    /// its own shown only in that mode.
    fn layout() -> ObjectLayout<GuitarOscillators> {
        let entries: Vec<ObjectSetting<GuitarOscillators>> = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&PLAYED_WITH).when(|guitar| guitar.shows(PLAYED_WITH.id())),
            ObjectSetting::of(&BASS_PLAYED_WITH).when(|bass| bass.shows(BASS_PLAYED_WITH.id())),
            ObjectSetting::of(&PICK_POSITION).when(GuitarOscillators::has_pick_position),
            ObjectSetting::of(&HARDNESS),
            ObjectSetting::of(&STRUM_CHORDS),
            ObjectSetting::of(&PICK_NOISE).when(GuitarOscillators::has_plectrum),
            ObjectSetting::of(&STRINGS).when(|guitar| guitar.shows(STRINGS.id())),
            ObjectSetting::of(&BASS_STRINGS).when(|bass| bass.shows(BASS_STRINGS.id())),
            ObjectSetting::of(&FRETLESS).when(|bass| bass.shows(FRETLESS.id())),
            ObjectSetting::of(&MWAH).when(GuitarOscillators::shows_mwah),
            ObjectSetting::of(&PALM_MUTE_DEPTH),
            ObjectSetting::of(&ALWAYS_PALM_MUTE),
            ObjectSetting::of(&STRINGS_RING),
            ObjectSetting::of(&RING_TIME).when(|guitar| guitar.shows_ring_time(RING_TIME.id())),
            ObjectSetting::of(&BASS_RING_TIME)
                .when(|bass| bass.shows_ring_time(BASS_RING_TIME.id())),
            ObjectSetting::of(&BEND_AMOUNT),
            ObjectSetting::of(&BEND_TIME),
            ObjectSetting::of(&PICKUPS).when(|guitar| guitar.shows(PICKUPS.id())),
            ObjectSetting::of(&PICKUP_TYPE).when(|guitar| guitar.shows(PICKUP_TYPE.id())),
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&BODY).when(|guitar| guitar.shows(BODY.id())),
            ObjectSetting::of(&TUNING).when(|guitar| guitar.shows(TUNING.id())),
            ObjectSetting::of(&BASS_TUNING).when(|bass| bass.shows(BASS_TUNING.id())),
            ObjectSetting::of(&POSITION),
        ];
        let pickups = vec![TONE.id(), PICKUPS.id(), PICKUP_TYPE.id()];
        let strings = vec![
            STRINGS.id(),
            BASS_STRINGS.id(),
            TUNING.id(),
            BASS_TUNING.id(),
            FRETLESS.id(),
            MWAH.id(),
        ];
        let picking = vec![
            PLAYED_WITH.id(),
            BASS_PLAYED_WITH.id(),
            HARDNESS.id(),
            PALM_MUTE_DEPTH.id(),
            ALWAYS_PALM_MUTE.id(),
            STRUM_CHORDS.id(),
            PICK_POSITION.id(),
        ];
        let fretting = vec![
            STRINGS_RING.id(),
            POSITION.id(),
            BEND_AMOUNT.id(),
            BEND_TIME.id(),
            RING_TIME.id(),
            BASS_RING_TIME.id(),
        ];
        ObjectLayout::filed(entries)
            .tab(
                HARDWARE,
                vec![
                    (text::MSG_BODY_HEADING, vec![MODE.id(), BODY.id()]),
                    (text::MSG_PICKUPS_HEADING, pickups),
                    (text::MSG_STRINGS_HEADING, strings),
                ],
            )
            .tab(
                STYLE,
                vec![
                    (text::MSG_PICKING_HEADING, picking),
                    (text::MSG_FRETTING_HEADING, fretting),
                    (text::MSG_NOISES_HEADING, vec![PICK_NOISE.id()]),
                ],
            )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(words::NAME)
    }
}

impl OscillatorSettings for GuitarOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Guitar(Box::new(super::GuitarSound::compiled(self, rate)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::decibels;

    /// How near a share is to its decibels.
    const ROUNDING: f64 = 1e-9;
    /// How much louder each string plays, in decibels, the lowest first: a guitar's, a bass's, and one with a low B.
    const GUITAR: &[f64] = &[-0.65, -0.75, -0.75, 1.25, 0.75, 0.15];
    const FOUR_STRING_BASS: &[f64] = &[1.5, 0.5, -0.5, -1.5];
    const FIVE_STRING_BASS: &[f64] = &[1.5, 1.5, 0.5, -0.5, -1.5];
    const EVEN: &[f64] = &[0.0; 6];

    #[test]
    fn the_strings_play_as_loud_as_was_chosen_with_every_hand_but_a_tapping_one_on_a_guitar() {
        use GuitarMode::{Bass, Electric};
        use PlayedWith::{Fingers, MutedThumb, Plectrum, Slap, Tapping};
        let cases = [
            (Electric, &[Plectrum, Fingers][..], GUITAR),
            (Electric, &[Tapping][..], EVEN),
            (Bass, &[Fingers, Plectrum, Slap, MutedThumb][..], FOUR_STRING_BASS),
            (Bass, &[Fingers, Plectrum, Slap, MutedThumb][..], FIVE_STRING_BASS),
        ];
        for (mode, hands, louder) in cases {
            for played_with in hands {
                let shares = mode.table().string_shares(*played_with, louder.len());
                let read: Vec<f64> = shares.into_iter().map(decibels).collect();
                let is_near = |(read, louder): (&f64, &f64)| (read - louder).abs() < ROUNDING;
                assert_eq!(read.len(), louder.len());
                let are_near = read.iter().zip(louder).all(is_near);
                assert!(are_near, "{mode:?}, {played_with:?}: {read:?} dB, not {louder:?}");
            }
        }
    }
}
