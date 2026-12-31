// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip as a set stores it: what a track plays in a scene, its settings each reached through its declaration
//! (`clip.get(&REPEAT)`, `clip.set(&LOOP, value)`), which checks a value and refuses a bad one with its text. Its
//! patterns, its repeats and its morph are stored through methods of their own, which keep them playable together.

pub mod clip_pattern;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, marks, named, shown};
use llamatron_synthesis::synth::oscillators::NotePlacer;

use self::clip_pattern::{ClipPattern, COUNT, PATTERN};
use self::settings::{check_patterns, entry_pattern_name, DEFAULT_REPEAT};
pub use self::settings::{
    ClipContext, BUILT_IN, FOLLOW_ACTION, GRAB_TRACK, LOOP, MORPH_STYLE, MORPH_TO, NAME, PATTERNS,
    REPEAT, SCALE, VELOCITY, VELOCITY_FADE, VOLUME_FADE,
};
use crate::file::constants::file_format::{ClipSlotWords, SetSectionWords};
use crate::kinds::checked::leave_out_unnamed;
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::choices::morph_style::MorphStyle;
use crate::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::generators::GeneratorSettings;
use crate::objects::ids::TrackId;
use crate::objects::rename::{NamesItems as _, Rename};
use crate::objects::song::built_ins_passed_over;
use crate::objects::track::Track;
use crate::schema::validation::{refused_unless, KnownNames};

/// The fewest repeats a morph needs: its first pass all the clip's own pattern and its last all the target.
pub const MIN_MORPH_REPEAT: i64 = 2;

/// What a track plays in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSlot {
    settings: Settings,
}

impl ClipSlot {
    /// A clip read from its data in the set its names are looked up in, on its track: every setting taken by its
    /// declaration, a name the set lacks left out, a grab of its own track left out, and a morph that cannot play left
    /// out; refused where its patterns are.
    pub(crate) fn from_data(
        data: &Data,
        names: &dyn KnownNames,
        track: TrackId,
    ) -> Result<ClipSlot, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_CLIP_SLOT_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let data = built_ins_passed_over(data, ClipSlotWords::BUILT_IN);
        let mut settings = ClipSlot::settings_layout().settings_of(&data);
        for named in [&MORPH_TO, &SCALE] {
            leave_out_unnamed(&mut settings, named, names);
        }
        leave_out_unnamed(&mut settings, &GRAB_TRACK, names);
        let mut clip = ClipSlot { settings };
        clip.check_patterns(names)?;
        clip.forget_grab(track);
        clip.leave_out_unplayable_morph();
        Ok(clip)
    }

    pub(crate) fn check_patterns(&self, names: &dyn KnownNames) -> Result<(), NearestValueError> {
        let entries = self.settings.written(&PATTERNS);
        let plays = entries.is_some_and(|entries| check_patterns(entries, Some(names)).is_ok());
        refused_unless(plays, errors::ERR_NEEDS_PATTERN, Vec::new)
    }

    /// The clip as a file holds it, its patterns always a list, of one or more.
    pub fn to_data(&self) -> Data {
        Data::Map(ClipSlot::settings_layout().written(&self.settings))
    }

    /// A new clip playing one pattern once.
    pub fn playing(pattern: &str) -> Result<ClipSlot, ValueError> {
        let mut clip = ClipSlot { settings: Settings::default() };
        clip.set_patterns(Some(vec![ClipPattern::new(pattern)?]))?;
        Ok(clip)
    }

    /// Plays other patterns in place of its own, each its new name; the pattern it morphs into stays.
    pub fn play_renamed_patterns(
        &mut self,
        renamed: &dyn Fn(&str) -> String,
    ) -> Result<(), ValueError> {
        let Some(mut entries) = self.own(&PATTERNS) else { return Ok(()) };
        for entry in &mut entries {
            entry.change(&PATTERN, |name| renamed(&name))?;
        }
        self.set(&PATTERNS, Some(entries))
    }

    /// The name of the pattern of each entry of its list, in order.
    pub fn pattern_names(&self) -> Vec<String> {
        self.get(&PATTERNS).iter().map(|entry| entry.get(&PATTERN)).collect()
    }

    /// The name of each pattern that one pass through its list plays, in order, an entry's as many times as its count.
    pub fn pass_pattern_names(&self) -> Vec<String> {
        let counted = |entry: &ClipPattern| {
            std::iter::repeat_n(entry.get(&PATTERN), entry.get(&COUNT) as usize)
        };
        self.get(&PATTERNS).iter().flat_map(counted).collect()
    }

    pub fn first_pattern_name(&self) -> String {
        self.pattern_names().into_iter().next().unwrap_or_default()
    }

    /// The built-in generators the clip plays through on its track, in the order they run, each its kind and
    /// its settings: of each kind the clip's own where it is switched on, otherwise the one the track plays through.
    pub fn built_ins_played(&self, track: &Track) -> Vec<(&'static str, GeneratorSettings)> {
        let mut kinds: Vec<_> = GENERATOR_REGISTRY.iter().collect();
        kinds.sort_by_key(|entry| entry.built_in_place);
        kinds.into_iter().filter_map(|entry| self.built_in_played(track, entry.name)).collect()
    }

    /// The clip's own built-in generator of a kind where it is switched on, otherwise the one its track plays through.
    fn built_in_played(
        &self,
        track: &Track,
        kind: &'static str,
    ) -> Option<(&'static str, GeneratorSettings)> {
        let own = self.built_in(kind).and_then(|settings| settings.played());
        let own = own.map(|settings| track.tuned_to_instrument(kind, settings));
        Some((kind, own.or_else(|| track.built_in_played(kind))?))
    }

    /// What gives the clip's notes their strings and frets on its track's own instrument, tuned as the clip is; None
    /// where no hand frets that instrument.
    pub fn note_placer(&self, track: &Track) -> Option<NotePlacer> {
        let tuned = |entry: &GeneratorEntry| {
            let (playing, placer) = track.hand_playing(entry.name)?;
            let (_, settings) = self.built_in_played(track, entry.name)?;
            Some(placer.with_tuning((playing.tuning_played)(&settings)?))
        };
        let own = track.own_instrument().note_placer()?;
        Some(GENERATOR_REGISTRY.iter().find_map(tuned).unwrap_or(own))
    }

    /// The clip's own name, where it has one.
    fn own_name(&self) -> Option<String> {
        self.own(&NAME).filter(|name| !name.is_empty())
    }

    /// The clip's own name, else its first pattern's.
    pub fn first_name(&self) -> String {
        self.own_name().unwrap_or_else(|| self.first_pattern_name())
    }

    /// The count of the patterns a clip with no name of its own plays after its first, such as "+2"; empty for a clip
    /// with a name or of one pattern.
    pub fn more_patterns_text(&self) -> String {
        let more = self.get(&PATTERNS).len().saturating_sub(1);
        if self.own_name().is_some() || more == 0 {
            return String::new();
        }
        named(marks::MSG_MORE_PATTERNS_SHOWN, &[(fill::MORE, (more as i64).into())])
    }

    /// The clip's own name, else its one pattern's, else its first pattern's with a count of the others.
    pub fn display_name(&self) -> String {
        let (name, more) = (self.first_name(), self.more_patterns_text());
        if more.is_empty() {
            return name;
        }
        let fields = [(fill::NAME, name.as_str().into()), (fill::MORE, more.as_str().into())];
        named(marks::MSG_CLIP_PATTERNS_COUNTED, &fields)
    }

    /// The clip's marks beside its name on Arrange, in order: it plays backward or otherwise, it takes another track's
    /// notes, it morphs, it loops, and its repeats (those left where it plays and counts down); empty for a clip that
    /// does none.
    pub fn marks(&self, repeats_left: Option<i64>) -> String {
        let mut text = String::new();
        if self.own(&GRAB_TRACK).is_some() {
            text.push_str(marks::MSG_GRAB_MARK);
        }
        if self.own(&MORPH_TO).is_some() {
            text.push_str(marks::MSG_MORPH_MARK);
        }
        if self.get(&LOOP) {
            text.push_str(marks::MSG_LOOP_MARK);
        }
        if self.get(&REPEAT) > DEFAULT_REPEAT {
            let repeat = repeats_left.unwrap_or_else(|| self.get(&REPEAT));
            text.push_str(&shown::repeat_mark(repeat));
        }
        text
    }

    /// Refuses to leave the clip with no pattern, as the file reader does.
    pub fn set_patterns(&mut self, patterns: Option<Vec<ClipPattern>>) -> Result<(), ValueError> {
        if patterns.as_ref().is_none_or(Vec::is_empty) {
            return Err(ValueError::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        self.set(&PATTERNS, patterns)
    }

    /// A clip that no longer repeats cannot morph, so taking its repeat out takes its morph out too; refused where a
    /// morph would be left with too few repeats.
    pub fn set_repeat(&mut self, repeat: Option<i64>) -> Result<(), ValueError> {
        self.change_morph(|clip| {
            if repeat.is_none() {
                clip.set(&MORPH_TO, None)?;
                clip.set(&MORPH_STYLE, None)?;
            }
            clip.set(&REPEAT, repeat)
        })
    }

    /// The morph's target, its style going with it: taking the target out takes the style out too; refused where the
    /// clip repeats too few times.
    pub fn set_morph_to(&mut self, pattern: Option<String>) -> Result<(), ValueError> {
        self.change_morph(|clip| {
            if pattern.is_none() {
                clip.set(&MORPH_STYLE, None)?;
            }
            clip.set(&MORPH_TO, pattern)
        })
    }

    /// A morph's style, its default left out; refused where it would leave a style without a target.
    pub(crate) fn set_morph_style(&mut self, style: Option<MorphStyle>) -> Result<(), ValueError> {
        self.change_morph(|clip| clip.set(&MORPH_STYLE, style))
    }

    /// A change to the clip's settings, given back where the clip's morph would no longer play.
    fn change_morph(
        &mut self,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let before = self.settings.clone();
        let changed = change(self).and_then(|()| self.checked_morph());
        if changed.is_err() {
            self.settings = before;
        }
        changed
    }

    /// Refuses a morph without both its settings, or without enough repeats to go from the pattern to its target.
    fn checked_morph(&self) -> Result<(), ValueError> {
        if self.has_half_a_morph() {
            return Err(ValueError::new(errors::ERR_MORPH_NEEDS_BOTH.to_string()));
        }
        if self.morphs_too_soon() {
            let lowest = [(fill::LOWEST, MIN_MORPH_REPEAT.into())];
            return Err(ValueError::new(named(errors::ERR_MORPH_TOO_FEW_REPEATS, &lowest)));
        }
        Ok(())
    }

    /// Whether the clip names a morph's style without a pattern to morph into.
    fn has_half_a_morph(&self) -> bool {
        self.own(&MORPH_STYLE).is_some() && self.own(&MORPH_TO).is_none()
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
        if is_half || is_too_soon {
            self.unset(&MORPH_TO);
            self.unset(&MORPH_STYLE);
        }
        if is_too_soon {
            self.unset(&REPEAT);
        }
    }

    /// Takes a pattern that goes out of the clip's patterns, with the morph into it.
    pub(crate) fn forget_pattern(&mut self, name: &str) -> Result<(), ValueError> {
        let mut entries = self.get(&PATTERNS);
        entries.retain(|entry| entry.get(&PATTERN) != name);
        self.set(&PATTERNS, Some(entries).filter(|entries| !entries.is_empty()))?;
        if self.own(&MORPH_TO).as_deref() == Some(name) {
            self.set_morph_to(None)?;
        }
        Ok(())
    }

    /// Whether the clip has a pattern of its own to play, without which it cannot stand.
    pub(crate) fn has_patterns(&self) -> bool {
        self.own(&PATTERNS).is_some()
    }

    /// Stops grabbing from a track that goes.
    pub(crate) fn forget_grab(&mut self, track: TrackId) {
        if self.own(&GRAB_TRACK) == Some(track) {
            self.unset(&GRAB_TRACK);
        }
    }

    /// Follows a rename through the clip: its patterns and the one it morphs into, and its scale.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) -> Result<(), ValueError> {
        if rename.is_in(SetSectionWords::PATTERNS) {
            self.play_renamed_patterns(&|name| name.to_string().renamed(rename))?;
            rename.follow_in(self, &MORPH_TO)?;
        }
        if rename.is_in(SetSectionWords::SCALES) {
            rename.follow_in(self, &SCALE)?;
        }
        Ok(())
    }

    /// Every pattern the clip plays, each once: its own, then the one it morphs into.
    pub fn played_patterns(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for name in self.pattern_names().into_iter().chain(self.own(&MORPH_TO)) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    /// Whether the clip plays a pattern, by its name: one of its own, or the one it morphs into.
    pub fn plays_pattern(&self, name: &str) -> bool {
        // Read without copying the names, as every clip is asked for each pattern shown.
        let entries = self.settings.written(&PATTERNS).map(Data::items).unwrap_or_default();
        entries.iter().any(|entry| entry_pattern_name(entry) == Some(name))
            || self.own(&MORPH_TO).as_deref() == Some(name)
    }

    /// The settings of the generator of a kind built into the clip; None where the clip builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.own(&BUILT_IN).as_ref(), kind)
    }

    /// Stores the settings of the generator of a kind built into the clip, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), ValueError> {
        let changed = with_built_in(self.own(&BUILT_IN).as_ref(), kind, settings);
        self.set(&BUILT_IN, changed)
    }
}
