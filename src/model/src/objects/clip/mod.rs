// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip as a set stores it: what a track plays in a scene, its settings each reached through its declaration
//! (`clip.get(&REPEAT)`, `clip.set(&LOOP, value)`), which checks a value and refuses a bad one with its text. Its
//! patterns, its repeats and its morph are stored through methods of their own, which keep them playable together.

pub mod constants;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

pub use self::settings::{
    ClipContext, ARTICULATE, BUILT_IN, CHAINS, DENSITY, DIRECTION, FOLLOW_ACTION, GRAB_TRACK, LOOP,
    MORPH_STYLE, MORPH_TO, NAME, PATTERNS, PATTERN_ORDER, REPEAT, RESET_DRAWS, SCALE, VELOCITY,
    VELOCITY_IN, VELOCITY_OUT,
};
use crate::file::constants::file_format::{ClipSlotWords, SetSectionWords};
use crate::kinds::checked::{leave_out_listed, leave_out_unnamed};
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::GeneratorSettings;
use crate::objects::rename::Rename;
use crate::objects::song::built_ins_passed_over;
use crate::objects::track::Track;
use crate::schema::tables::defaults::DEFAULT_MORPH_STYLE;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::validation::KnownNames;

/// The fewest repeats a morph needs: its first pass all the clip's own pattern and its last all the target.
pub const MIN_MORPH_REPEAT: i64 = 2;

/// What a track plays in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSlot {
    settings: Settings,
}

/// The clip's layout, wherever it stands: its settings in the file's order.
fn layout<'a>() -> ObjectLayout<ClipSlot, ClipContext<'a>> {
    <ClipSlot as HasLayout<ClipContext<'a>>>::layout()
}

/// A clip's data with one pattern, as a file may name it, read as a list of one; refused where it names both.
fn patterns_listed(data: &Data) -> Result<Data, RefusalWithNearest> {
    let Some(pattern) = data.get(ClipSlotWords::PATTERN) else {
        return Ok(data.clone());
    };
    if data.get(ClipSlotWords::PATTERNS).is_some() {
        return Err(RefusalWithNearest::new(errors::ERR_PATTERN_AND_PATTERNS.to_string()));
    }
    let listed = |(key, value): &(Data, Data)| match key.as_str() {
        Some(ClipSlotWords::PATTERN) => {
            (Data::text(ClipSlotWords::PATTERNS), Data::List(vec![pattern.clone()]))
        }
        _ => (key.clone(), value.clone()),
    };
    Ok(Data::Map(data.as_map().unwrap_or(&[]).iter().map(listed).collect()))
}

impl ClipSlot {
    /// A clip read from its data in the set its names are looked up in, on its track: every setting taken by its
    /// declaration, a name the set lacks left out, a grab of its own track left out, and a morph that cannot play left
    /// out; refused where it plays no pattern.
    pub fn from_data(
        data: &Data,
        names: &dyn KnownNames,
        track: &str,
    ) -> Result<ClipSlot, RefusalWithNearest> {
        if !matches!(data, Data::Map(_)) {
            return Err(RefusalWithNearest::new(named(
                errors::ERR_CLIP_SLOT_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let data = built_ins_passed_over(&patterns_listed(data)?, BUILT_IN.name());
        let mut settings = layout().settings_of(&data);
        leave_out_unnamed(&mut settings, &PATTERNS, names);
        leave_out_unnamed(&mut settings, &CHAINS, names);
        for named in [&MORPH_TO, &GRAB_TRACK, &SCALE] {
            leave_out_unnamed(&mut settings, named, names);
        }
        let mut clip = ClipSlot { settings };
        clip.forget_grab(track);
        if clip.own(&PATTERNS).is_none() {
            return Err(RefusalWithNearest::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        clip.leave_out_unplayable_morph();
        Ok(clip)
    }

    /// The clip as a file holds it: one pattern named as pattern, several listed as patterns.
    pub fn to_data(&self) -> Data {
        let pairs = layout()
            .written(&self.settings)
            .into_iter()
            .map(|(name, value)| match &value {
                Data::List(items) if name == PATTERNS.name() && items.len() == 1 => {
                    (ClipSlotWords::PATTERN, items[0].clone())
                }
                _ => (name, value),
            })
            .collect();
        Data::map_of(pairs)
    }

    /// The row of one of the clip's settings, as its page draws it.
    pub fn row<'a>(id: SettingId) -> Option<SettingRow<ClipSlot, ClipContext<'a>>> {
        layout().row(id)
    }

    /// Every one of the clip's rows, in the file's order.
    pub fn rows<'a>() -> Vec<SettingRow<ClipSlot, ClipContext<'a>>> {
        layout().rows()
    }

    /// A new clip playing one pattern once.
    pub fn playing(pattern: &str) -> ClipSlot {
        let mut clip = ClipSlot { settings: Settings::default() };
        // One name is a list of patterns a clip takes.
        let _ = clip.set_patterns(Some(vec![pattern.to_string()]));
        clip
    }

    /// Plays other patterns in place of its own, each its new name; the pattern it morphs into stays.
    pub fn play_renamed_patterns(&mut self, renamed: &dyn Fn(&str) -> String) {
        self.settings.change(&PATTERNS, |names| {
            let Data::List(names) = names else { return };
            for name in names.iter_mut() {
                if let Some(held) = name.as_str() {
                    *name = Data::text(&renamed(held));
                }
            }
        });
    }

    pub fn first_pattern_name(&self) -> String {
        self.get(&PATTERNS).into_iter().next().unwrap_or_default()
    }

    /// The built-in generators the clip plays through on its track, in the order their tabs run, each its kind and
    /// its settings: of each kind the clip's own where it is switched on, otherwise the track's where that is.
    pub fn built_ins_played(&self, track: &Track) -> Vec<(&'static str, GeneratorSettings)> {
        let mut kinds: Vec<_> =
            GENERATOR_REGISTRY.iter().filter(|entry| entry.built_in_place.is_some()).collect();
        kinds.sort_by_key(|entry| entry.built_in_place);
        kinds.into_iter().filter_map(|entry| self.built_in_played(track, entry.name)).collect()
    }

    /// The clip's own built-in generator of a kind where it is switched on, otherwise its track's where that is.
    fn built_in_played(
        &self,
        track: &Track,
        kind: &'static str,
    ) -> Option<(&'static str, GeneratorSettings)> {
        let own = self.built_in(kind).filter(GeneratorSettings::is_switched_on);
        let played =
            own.or_else(|| track.built_in(kind).filter(GeneratorSettings::is_switched_on))?;
        Some((kind, played))
    }

    /// The clip's own name, else its one pattern's, else its first pattern's with a count of the others.
    pub fn display_name(&self) -> String {
        if let Some(name) = self.own(&NAME).filter(|name| !name.is_empty()) {
            return name;
        }
        let names = self.get(&PATTERNS);
        if names.len() == 1 {
            return names[0].clone();
        }
        named(
            llamatron_strings::marks::MSG_CLIP_PATTERNS_COUNTED,
            &[
                (fill::NAME, self.first_pattern_name().as_str().into()),
                (fill::MORE, (names.len().saturating_sub(1) as i64).into()),
            ],
        )
    }

    /// Refuses to leave the clip with no pattern, as the file reader does.
    pub fn set_patterns(&mut self, patterns: Option<Vec<String>>) -> Result<(), Refusal> {
        if patterns.as_ref().is_none_or(Vec::is_empty) {
            return Err(Refusal::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        self.set(&PATTERNS, patterns)
    }

    /// A clip that no longer repeats cannot morph, so taking its repeat out takes its morph out too; refused where a
    /// morph would be left with too few repeats.
    pub fn set_repeat(&mut self, repeat: Option<i64>) -> Result<(), Refusal> {
        self.change_morph(|clip| {
            if repeat.is_none() {
                clip.set(&MORPH_TO, None)?;
                clip.set(&MORPH_STYLE, None)?;
            }
            clip.set(&REPEAT, repeat)
        })
    }

    /// The morph's target and style go together: setting a target keeps the clip's style, or takes the default, and
    /// taking it out takes the style out too; refused where the clip repeats too few times.
    pub fn set_morph_to(&mut self, pattern: Option<String>) -> Result<(), Refusal> {
        let style = pattern.as_ref().map(|_| self.own(&MORPH_STYLE).unwrap_or(DEFAULT_MORPH_STYLE));
        self.change_morph(|clip| {
            clip.set(&MORPH_TO, pattern)?;
            clip.set(&MORPH_STYLE, style)
        })
    }

    /// A morph's style taken out returns to the default, as a morph never plays without one; refused where it would
    /// leave a style without a target.
    pub fn set_morph_style(&mut self, style: Option<&'static str>) -> Result<(), Refusal> {
        let style = style.or_else(|| self.own(&MORPH_TO).map(|_| DEFAULT_MORPH_STYLE));
        self.change_morph(|clip| clip.set(&MORPH_STYLE, style))
    }

    /// A change to the clip's settings, given back where the clip's morph would no longer play.
    fn change_morph(
        &mut self,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let before = self.settings.clone();
        let changed = change(self).and_then(|()| self.checked_morph());
        if changed.is_err() {
            self.settings = before;
        }
        changed
    }

    /// Refuses a morph without both its settings, or without enough repeats to go from the pattern to its target.
    fn checked_morph(&self) -> Result<(), Refusal> {
        if self.has_half_a_morph() {
            return Err(Refusal::new(errors::ERR_MORPH_NEEDS_BOTH.to_string()));
        }
        if self.morphs_too_soon() {
            let lowest = [(fill::LOWEST, MIN_MORPH_REPEAT.into())];
            return Err(Refusal::new(named(errors::ERR_MORPH_TOO_FEW_REPEATS, &lowest)));
        }
        Ok(())
    }

    /// Whether the clip names a pattern to morph into without a style, or a style without the pattern.
    fn has_half_a_morph(&self) -> bool {
        self.own(&MORPH_TO).is_some() != self.own(&MORPH_STYLE).is_some()
    }

    /// Whether the clip morphs over fewer repeats than a morph needs.
    fn morphs_too_soon(&self) -> bool {
        self.own(&MORPH_TO).is_some() && self.get(&REPEAT) < MIN_MORPH_REPEAT
    }

    /// The clip read from a file, the settings of a morph that cannot play left out to play their defaults: half a
    /// morph's two, and a morph's with its Repeat where the repeats are too few.
    fn leave_out_unplayable_morph(&mut self) {
        let is_half = self.has_half_a_morph();
        let is_too_soon = !is_half && self.morphs_too_soon();
        // Taking a setting out is never refused.
        if is_half || is_too_soon {
            let _ = self.set(&MORPH_TO, None);
            let _ = self.set(&MORPH_STYLE, None);
        }
        if is_too_soon {
            let _ = self.set(&REPEAT, None);
        }
    }

    /// Takes a generator or a chain out of the clip's chains.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        leave_out_listed(&mut self.settings, &CHAINS, name);
    }

    /// Stops grabbing from a track that goes.
    pub(crate) fn forget_grab(&mut self, track: &str) {
        if self.own(&GRAB_TRACK).as_deref() == Some(track) {
            // Taking a setting out is never refused.
            let _ = self.set(&GRAB_TRACK, None);
        }
    }

    /// Follows a rename through the clip: its patterns and the one it morphs into, the track it grabs, its scale, its
    /// chains, and, for a track renamed, its built-in generators.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        let follow = |name: &mut Data| rename.follow_in(name);
        if rename.is_in(SetSectionWords::PATTERNS) {
            self.settings.change(&PATTERNS, follow);
            self.settings.change(&MORPH_TO, follow);
        }
        if rename.is_in(SetSectionWords::SCALES) {
            self.settings.change(&SCALE, follow);
        }
        if rename.is_of_generators() {
            self.settings.change(&CHAINS, follow);
        }
        if rename.is_in(SetSectionWords::TRACKS) {
            self.settings.change(&GRAB_TRACK, follow);
            self.settings.change(&BUILT_IN, |built_ins| rename.follow_in_built_ins(built_ins));
        }
    }

    /// Whether the clip plays a pattern, by its name: one of its own, or the one it morphs into.
    pub fn plays_pattern(&self, name: &str) -> bool {
        let own = self.get(&PATTERNS).iter().any(|pattern| pattern == name);
        own || self.own(&MORPH_TO).as_deref() == Some(name)
    }

    /// The settings of the generator of a kind built into the clip; None where the clip builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.settings.held(BUILT_IN.name()), kind)
    }

    /// Stores the settings of the generator of a kind built into the clip, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), Refusal> {
        let changed = with_built_in(self.settings.held(BUILT_IN.name()), kind, settings);
        self.set(&BUILT_IN, changed)
    }
}
