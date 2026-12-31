// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap's settings as an object: its Mode and Sync, how a changed time is reached, the tap it feeds back from and
//! how much, its Tone and Low cut, and its block's Mix; then a column for each of its four taps, and one for the analog
//! mode's darkness, noise, drive, wow and flutter.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::row::CellLine;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;

use super::{
    constants, text, ANALOG_DIVISIONS, ANALOG_FEEDBACK_FROM, ANALOG_FEEDBACK_PERCENT,
    ANALOG_LOW_CUT_HERTZ, ANALOG_TAP1_LEVEL, ANALOG_TAP3_LEVEL, ANALOG_TAP4_LEVEL,
    ANALOG_TONE_HERTZ, DARKNESS, DIVISION_WIDTH, DRIVE, FEEDBACK, FEEDBACK_FROM, FLUTTER, LOW_CUT,
    MIX, MODE, NOISE, SYNC, TAPS, TAP_MS_WIDTH, TIME_CHANGE, TONE, WOW,
};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;

/// How a tap reaches a changed time: fading from the old to the new, or gliding the head along the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimeChange {
    Fade,
    Glide,
}

impl ClosedSet for TimeChange {
    const ALL: &'static [TimeChange] = &[TimeChange::Fade, TimeChange::Glide];
    const WORDS: &'static [&'static str] = &[constants::FADE, spec::GLIDE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// A clean digital delay, or a bucket-brigade device's darker echoes on one clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DelayMode {
    Analog,
    Digital,
}

impl ClosedSet for DelayMode {
    const ALL: &'static [DelayMode] = &[DelayMode::Analog, DelayMode::Digital];
    const WORDS: &'static [&'static str] = &[spec::ANALOG, spec::DIGITAL];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// One tap's keys: its time as a division of the beat where it is synced and in milliseconds where not, its level,
/// and whether it is on.
pub(crate) struct TapSettings {
    pub(crate) division: Setting<ListedRationalKind>,
    pub(crate) ms: Setting<WholeKind>,
    pub(crate) level: Setting<WholeKind>,
    pub(crate) on: Setting<FlagKind>,
}

impl TapSettings {
    /// The tap's entries, drawn as one line of cells: its switch, its time as a division where synced and in
    /// milliseconds where not, and its level, each time taking its own width so that every tap's cells stand in line.
    fn entries(&'static self, place: usize) -> Vec<ObjectSetting<MultiTapEffect>> {
        let line = |width| CellLine {
            label: text::MSG_EFFECT_TAP_LABEL,
            short_label: text::MSG_TAP_SHOWN_LABEL,
            place: place + 1,
            width,
        };
        let unpadded = 0;
        vec![
            ObjectSetting::of(&self.on).in_line(line(unpadded)),
            ObjectSetting::of(&self.division)
                .when(MultiTapEffect::is_synced)
                .in_line(line(DIVISION_WIDTH)),
            ObjectSetting::of(&self.ms).when(MultiTapEffect::is_free).in_line(line(TAP_MS_WIDTH)),
            ObjectSetting::of(&self.level).in_line(line(unpadded)),
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MultiTapEffect {
    settings: Settings,
}

impl MultiTapEffect {
    fn is_synced(&self) -> bool {
        self.get(&SYNC)
    }

    fn is_free(&self) -> bool {
        !self.is_synced()
    }

    fn is_analog(&self) -> bool {
        self.get(&MODE) == DelayMode::Analog
    }

    fn is_digital(&self) -> bool {
        !self.is_analog()
    }

    /// Sets the Mode, and where it becomes Analog, where an analog delay starts: a warm dotted echo, the second tap
    /// off, fed back from the third, darker and thinner than the digital delay.
    fn set_mode(&mut self, mode: Option<DelayMode>) -> Result<(), ValueError> {
        self.set(&MODE, mode)?;
        if mode != Some(DelayMode::Analog) {
            return Ok(());
        }
        let [first, second, third, fourth] = &TAPS;
        for (tap, (numerator, denominator)) in TAPS.iter().zip(ANALOG_DIVISIONS) {
            self.set(&tap.division, Some(Rational::new(numerator, denominator)))?;
        }
        let levels = [
            (first, ANALOG_TAP1_LEVEL),
            (second, 0),
            (third, ANALOG_TAP3_LEVEL),
            (fourth, ANALOG_TAP4_LEVEL),
        ];
        for (tap, level) in levels {
            self.set(&tap.level, Some(level))?;
        }
        self.set(&second.on, Some(false))?;
        self.set(&FEEDBACK_FROM, Some(ANALOG_FEEDBACK_FROM))?;
        self.set(&FEEDBACK, Some(ANALOG_FEEDBACK_PERCENT))?;
        self.set(&TONE, Some(ANALOG_TONE_HERTZ))?;
        self.set(&LOW_CUT, Some(ANALOG_LOW_CUT_HERTZ))
    }
}

impl HasSettings for MultiTapEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for MultiTapEffect {
    fn of(settings: Settings) -> MultiTapEffect {
        MultiTapEffect { settings }
    }

    fn layout() -> ObjectLayout<MultiTapEffect> {
        let is_analog = MultiTapEffect::is_analog;
        let mut entries = vec![
            ObjectSetting::through(&MODE, MultiTapEffect::set_mode),
            ObjectSetting::of(&SYNC),
            // The analog device's one clock always glides, so it has no choice of how a time changes.
            ObjectSetting::of(&TIME_CHANGE).when(MultiTapEffect::is_digital),
            ObjectSetting::of(&FEEDBACK_FROM),
            ObjectSetting::of(&FEEDBACK),
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&LOW_CUT),
            ObjectSetting::of(&DARKNESS).when(is_analog),
            ObjectSetting::of(&NOISE).when(is_analog),
            ObjectSetting::of(&DRIVE).when(is_analog),
            ObjectSetting::of(&WOW).when(is_analog),
            ObjectSetting::of(&FLUTTER).when(is_analog),
            ObjectSetting::of(&MIX),
        ];
        let ids = |entries: &[ObjectSetting<MultiTapEffect>]| -> Vec<SettingId> {
            entries.iter().map(ObjectSetting::id).collect()
        };
        let analog = vec![DARKNESS.id(), NOISE.id(), DRIVE.id(), WOW.id(), FLUTTER.id()];
        let mut delay = ids(&entries);
        delay.retain(|id| !analog.contains(id));

        let mut columns = vec![(text::MSG_DELAY_HEADING, delay)];
        for (place, (tap, heading)) in TAPS.iter().zip(text::MSG_TAP_HEADINGS).enumerate() {
            let of_tap = tap.entries(place);
            columns.push((heading, ids(&of_tap)));
            entries.extend(of_tap);
        }
        columns.push((text::MSG_ANALOG_HEADING, analog));
        ObjectLayout::filed(entries).tab(tabs::FX, columns).with_last(&[SYNC.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::edited::SavedObject;

    use super::*;

    /// Choosing Analog moves a MultiTap to the analog delay's start, its second tap off and fed back from the third;
    /// choosing Digital again changes the Mode alone.
    #[test]
    fn choosing_analog_starts_the_analog_echo_and_digital_changes_the_mode_alone() {
        let mut delay = MultiTapEffect::from_data(&Data::map_of(Vec::new()));
        assert!(delay.set_mode(Some(DelayMode::Analog)).is_ok());
        let [first, second, ..] = &TAPS;
        assert_eq!(delay.get(&first.level), ANALOG_TAP1_LEVEL);
        assert!(!delay.get(&second.on));
        assert_eq!(delay.get(&FEEDBACK_FROM), ANALOG_FEEDBACK_FROM);
        assert_eq!(delay.get(&TONE), ANALOG_TONE_HERTZ);
        let analog = delay.clone();
        assert!(delay.set_mode(Some(DelayMode::Digital)).is_ok());
        assert_eq!(delay.get(&MODE), DelayMode::Digital);
        let mut back = delay.clone();
        assert!(back.set(&MODE, Some(DelayMode::Analog)).is_ok());
        assert_eq!(back.to_data(), analog.to_data(), "only the Mode moved");
    }
}
