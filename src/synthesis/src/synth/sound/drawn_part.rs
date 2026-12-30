// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part of a sound as it is drawn: how its component is drawn, with the data that it plays and what the rest of the
//! sound gives its pictures.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{ObjectRow, SavedObject as _, SavedObjectAccess};
use llamatron_core::editing::setting::SettingId;

use super::settings::{GLIDE, GLIDES, GLIDE_SHAPE};
use super::{component_in, glide, SynthSound, VOICE_PARTS};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::pictures::figure::{share_of_range, Figure};
use crate::pictures::{
    DrawnAt, EnvelopeReach, HeadedPicture, PictureEntry, PictureInputs, PicturePlan,
};
use crate::synth::envelopes;
use crate::synth::oscillators::kit::pictures::VOICE_PLAN;
use crate::synth::oscillators::kit::{Kit, KitVoiceSettings};

/// A part of a sound as it is drawn: how its component is drawn, the component's settings that its page shows, its
/// data, and what Env 2 gives the filter.
pub struct DrawnPart {
    component: &'static str,
    plan: PicturePlan,
    editor: Option<SavedObjectAccess>,
    settings: Vec<SettingId>,
    part: Data,
    reach: EnvelopeReach,
}

impl DrawnPart {
    /// The component in a slot by its part's data, a filter's as Env 2 sweeps it at its highest; none for a slot with
    /// no registered component.
    pub fn from_data(slot: &str, part: Data) -> Option<DrawnPart> {
        let component = component_in(slot, &part)?;
        let editor = component.editor();
        let settings = editor.map(|editor| shown_settings(editor, &part)).unwrap_or_default();
        let plan = component.picture_plan()?;
        let reach = EnvelopeReach::full(Data::Null);
        Some(DrawnPart { component: component.name(), plan, editor, settings, part, reach })
    }

    /// The glide of a sound by its settings, drawn beside the oscillators that slide.
    fn from_glide(part: Data) -> DrawnPart {
        DrawnPart {
            component: spec::GLIDE,
            plan: glide::PICTURES,
            editor: None,
            settings: vec![GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()],
            part,
            reach: EnvelopeReach::none(),
        }
    }

    /// A voice of a kit by its data, as its object saves it, so that a value written out and the same one left to its
    /// default are the same data.
    pub(super) fn from_kit_voice(part: &Data) -> DrawnPart {
        let part = KitVoiceSettings::from_data(part).to_data();
        let editor = SavedObjectAccess::of::<KitVoiceSettings>();
        DrawnPart {
            component: spec::KIT_VOICES,
            plan: VOICE_PLAN,
            editor: Some(editor),
            settings: shown_settings(editor, &part),
            part,
            reach: EnvelopeReach::none(),
        }
    }

    /// The name of its component in its registry.
    pub fn component(&self) -> &'static str {
        self.component
    }

    /// How it is drawn.
    pub fn plan(&self) -> PicturePlan {
        self.plan
    }

    /// The figure it is drawn by, made from the settings that its page shows; none for a part drawn otherwise.
    pub fn figure(&self) -> Option<Figure> {
        let PicturePlan::Figure(plan) = self.plan else { return None };
        let rows = self.editor.into_iter().flat_map(|editor| shown_rows(editor, &self.part));
        let shares: Vec<f64> = rows.map(|row| share_of_range(&row.facts)).collect();
        Some(Figure::new((plan.portrait)(&self.part), &shares))
    }

    /// What the envelope connected to it gives it.
    pub(super) fn reach(&self) -> &EnvelopeReach {
        &self.reach
    }

    /// Its data without the settings that do not move an entry of its pictures, of which the entry makes the same
    /// pictures as of the whole.
    pub(super) fn moving_data(&self, entry: &PictureEntry) -> Data {
        let mut data = self.part.clone();
        for setting in self.settings.iter().filter(|setting| !entry.moved_by.includes(**setting)) {
            data.remove(setting.name());
        }
        data
    }

    /// Whether a setting is one of the component's that moves any of its pictures.
    pub fn is_moved_by(&self, setting: SettingId) -> bool {
        let entries = self.plan.entries();
        self.settings.contains(&setting)
            && entries.iter().any(|entry| entry.moved_by.includes(setting))
    }

    /// What its pictures are worked out from.
    pub fn inputs(&self, at: DrawnAt) -> PictureInputs<'_> {
        PictureInputs::new(&self.part, at, &self.reach)
    }

    /// Its pictures; none for a part drawn otherwise or not at all.
    pub fn pictures(&self, at: DrawnAt) -> Vec<HeadedPicture> {
        let inputs = self.inputs(at);
        self.plan.entries().iter().flat_map(|entry| entry.pictures(&inputs)).collect()
    }
}

/// The settings of a component that its page shows for some data of its own.
fn shown_settings(editor: SavedObjectAccess, part: &Data) -> Vec<SettingId> {
    shown_rows(editor, part).map(|row| row.id).collect()
}

/// The rows of a component that its page shows for some data of its own.
fn shown_rows(editor: SavedObjectAccess, part: &Data) -> impl Iterator<Item = ObjectRow> {
    (editor.columns)(part, &Data::Null).into_iter().flat_map(|column| column.rows)
}

impl SynthSound {
    /// One of the parts of its voices as it is drawn, with what the envelope connected to it gives it; none for a word
    /// that names no part.
    pub fn drawn_part(&self, part: &str) -> Option<DrawnPart> {
        let named = VOICE_PARTS.contains(&part).then(|| self.played_part(part))?;
        let drawn = DrawnPart::from_data(part, named)?;
        let reach = match part {
            spec::AMP => self.amp_opening(),
            SoundWords::FILTER => self.filter_sweep(),
            _ => EnvelopeReach::none(),
        };
        Some(DrawnPart { reach, ..drawn })
    }

    /// Its glide as it is drawn; none for oscillators that never slide.
    pub fn drawn_glide(&self) -> Option<DrawnPart> {
        self.glide_data().map(DrawnPart::from_glide)
    }

    /// An item of one of its lists of effects and modulators as it is drawn, by its number from 1; none for an empty
    /// block.
    pub fn drawn_item(&self, list: &str, number: usize) -> Option<DrawnPart> {
        DrawnPart::from_data(list, self.item(list, number))
    }

    /// A voice of its kit as it is drawn, by its number from 1; none for a sound with no such voice.
    pub fn drawn_kit_voice(&self, number: usize) -> Option<DrawnPart> {
        let kit = self.part(spec::OSCILLATORS);
        if self.part_type(spec::OSCILLATORS) != spec::KIT {
            return None;
        }
        let voices = Kit::of(&kit).voices_data();
        Some(DrawnPart::from_kit_voice(voices.as_list()?.get(number.checked_sub(1)?)?))
    }

    /// Every part of it as it is drawn: its voices' parts, its glide, its kit's voices, its effects and its modulators.
    pub fn drawn_parts(&self) -> Vec<DrawnPart> {
        let voices = (1..).map_while(|number| self.drawn_kit_voice(number));
        let items = [spec::EFFECTS, spec::LFOS].into_iter().flat_map(|list| {
            (1..=self.items(list).len()).filter_map(move |number| self.drawn_item(list, number))
        });
        let parts = VOICE_PARTS.iter().filter_map(|part| self.drawn_part(part));
        parts.chain(self.drawn_glide()).chain(voices).chain(items).collect()
    }

    /// What Env 1 gives the Amp: nothing where it does not reach it. The Amp's picture is drawn against its level, so
    /// that it is the same whatever its data are.
    fn amp_opening(&self) -> EnvelopeReach {
        let has_env1 = self.has_envelopes() && self.part_type(spec::ENV1) != envelopes::OFF;
        match has_env1 && !self.is_disconnected(spec::ENV1) {
            true => EnvelopeReach::full(Data::Null),
            false => EnvelopeReach::none(),
        }
    }

    /// What Env 2 gives the filter: nothing where it does not reach it.
    fn filter_sweep(&self) -> EnvelopeReach {
        let reaches =
            self.has_envelopes() && self.reaches_filter() && !self.is_disconnected(spec::ENV2);
        if reaches {
            EnvelopeReach::full(self.played_part(spec::ENV2))
        } else {
            EnvelopeReach::none()
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::plain::PlainValue;

    use super::super::testing::{TriedComponent, TriedSetting};
    use super::*;
    use crate::dsp::testing::RATE;
    use crate::dsp::FIRST_TEMPO;
    use crate::pictures::{CurveMarks, PictureEntry};
    use crate::synth::oscillators;

    const AT: DrawnAt = DrawnAt { rate: RATE, tempo: FIRST_TEMPO };

    /// What is wrong with a part's pictures: one with no points, but for the bars of the frequencies in silence, or a
    /// point that is not on its axes.
    fn faults(name: &str, part: &DrawnPart) -> Vec<String> {
        let mut faults = Vec::new();
        for HeadedPicture { heading, picture, .. } in part.pictures(AT) {
            let points: Vec<_> = picture.curves.iter().flat_map(|curve| &curve.points).collect();
            let is_bars = picture.curves.iter().all(|curve| curve.marks == CurveMarks::Bars);
            if points.is_empty() && !is_bars {
                faults.push(format!("{name}, {heading}: no point"));
            }
            let is_off = |point: &&&(f64, f64)| {
                !picture.across.contains(point.0) || !picture.up.contains(point.1)
            };
            if let Some(point) = points.iter().find(is_off) {
                faults.push(format!("{name}, {heading}: {point:?} is off its axes"));
            }
        }
        faults
    }

    /// The faults of a component's pictures with each of its settings at each value it is tried at, a value that it
    /// refuses among them.
    fn moved_faults(component: &TriedComponent) -> Vec<String> {
        let starting = component.starting();
        let mut faults_found = Vec::new();
        for tried in component.settings(starting) {
            for value in &tried.values {
                let named =
                    format!("{} with {} at {value:?}", component.name, tried.setting.name());
                let Some(moved) = component.stored(starting, &tried, value) else {
                    faults_found.push(format!("{named} is refused"));
                    continue;
                };
                let drawn = component.drawn(moved).expect("a registered component");
                faults_found.extend(faults(&named, &drawn));
            }
        }
        faults_found
    }

    /// Every component drawn by pictures has one, each of them of finite points on its axes, at its starting settings
    /// and with each of its settings at each value it is tried at; and every other says why it has none.
    #[test]
    fn every_component_is_drawn_on_its_axes_or_says_why_it_is_not() {
        let mut wrong = Vec::new();
        for component in TriedComponent::every() {
            let name = component.name;
            let starting = component.starting().clone();
            let part = component.drawn(starting).expect("a registered component");
            match part.plan() {
                PicturePlan::Pictures(entries) => assert!(!entries.is_empty(), "{name}"),
                PicturePlan::Figure(_) | PicturePlan::Flows | PicturePlan::Spectrum => {}
                PicturePlan::Values(reason) | PicturePlan::Nothing(reason) => {
                    assert!(!reason.is_empty(), "{name}");
                }
            }
            wrong.extend(faults(name, &part));
            wrong.extend(moved_faults(&component));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Every part that every preset gives pictures has one of them on its tile, so that no tile is empty.
    #[test]
    fn every_part_with_pictures_has_one_on_its_tile() {
        let presets =
            oscillators::REGISTRY.iter().flat_map(|entry| oscillators::presets(entry.name));
        for preset in presets {
            for part in preset.sound().drawn_parts() {
                let pictures = part.pictures(AT);
                let is_on_tile = |picture: &HeadedPicture| !picture.is_in_panel;
                let has_one = pictures.is_empty() || pictures.iter().any(is_on_tile);
                assert!(has_one, "{}: {}", preset.name(), part.component());
            }
        }
    }

    /// Every component drawn by a figure has another one once any of its settings is moved.
    #[test]
    fn every_setting_of_a_component_drawn_by_a_figure_changes_the_figure() {
        let figure_of = |component: &TriedComponent, data: &Data| {
            component.drawn(data.clone()).and_then(|part| part.figure())
        };
        let mut unmoved = Vec::new();
        for component in TriedComponent::every() {
            let from = moved_from(&component);
            if figure_of(&component, component.starting()).is_none() {
                continue;
            }
            for tried in settings_of(&component, &from) {
                let changes = |data: &Data| {
                    let moved = tried
                        .values
                        .iter()
                        .filter_map(|value| component.stored(data, &tried, value));
                    let before = figure_of(&component, data);
                    moved.into_iter().any(|data| figure_of(&component, &data) != before)
                };
                if !from.iter().any(changes) {
                    unmoved.push(format!("{}: {}", component.name, tried.setting.name()));
                }
            }
        }
        assert!(unmoved.is_empty(), "{unmoved:#?}");
    }

    /// Every preset of every type gives each part of its sound its pictures, every point finite and on its axes.
    #[test]
    fn every_preset_gives_every_part_its_pictures() {
        let mut wrong = Vec::new();
        for entry in oscillators::REGISTRY {
            for preset in oscillators::presets(entry.name) {
                for part in preset.sound().drawn_parts() {
                    wrong.extend(faults(&format!("{} {}", entry.name, preset.name()), &part));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The data that a component's settings are moved from: its start; and every other setting, those that show only at
    /// another's value among them, at its highest with each choice and switch its last, and then with each its first.
    fn moved_from(component: &TriedComponent) -> Vec<Data> {
        let far = |picked: fn(&[PlainValue]) -> Option<&PlainValue>| {
            let passes = 2;
            let mut far = component.starting().clone();
            for _ in 0..passes {
                for tried in component.settings(&far) {
                    let value = match tried.values.as_slice() {
                        [_, high, PlainValue::Whole(_)] => Some(high),
                        values => picked(values),
                    };
                    let stored = value.and_then(|value| component.stored(&far, &tried, value));
                    far = stored.unwrap_or(far);
                }
            }
            far
        };
        vec![component.starting().clone(), far(<[PlainValue]>::last), far(<[PlainValue]>::first)]
    }

    /// Data with any one of its settings at each of its values.
    fn moved_once(component: &TriedComponent, from: &Data) -> Vec<Data> {
        let settings = component.settings(from);
        let moved = settings.iter().flat_map(|tried| {
            tried.values.iter().filter_map(|value| component.stored(from, tried, value))
        });
        moved.collect()
    }

    /// Whether a setting's values change what an entry draws of any of the data given.
    fn moves(
        component: &TriedComponent,
        entry: &PictureEntry,
        tried: &TriedSetting,
        from: &[Data],
    ) -> bool {
        let drawn = |data: &Data| {
            let part = component.drawn(data.clone()).expect("a registered component");
            entry.pictures(&part.inputs(AT)).into_iter().map(|one| one.picture).collect::<Vec<_>>()
        };
        from.iter().any(|data| {
            let before = drawn(data);
            let moved =
                tried.values.iter().filter_map(|value| component.stored(data, tried, value));
            moved.into_iter().any(|data| drawn(&data) != before)
        })
    }

    /// Each setting that a component shows with any of the data given, once.
    fn settings_of(component: &TriedComponent, from: &[Data]) -> Vec<TriedSetting> {
        let mut settings: Vec<TriedSetting> = Vec::new();
        for tried in from.iter().flat_map(|data| component.settings(data)) {
            if settings.iter().all(|known| known.setting != tried.setting) {
                settings.push(tried);
            }
        }
        settings
    }

    /// Each setting of a component that moves a picture it is not said to move, or does not move one it is said to.
    fn wrongly_said(component: &TriedComponent) -> Vec<String> {
        let from = moved_from(component);
        let part = component.drawn(from[0].clone()).expect("a registered component");
        let settings = settings_of(component, &from);
        let mut wrong = Vec::new();
        for entry in part.plan().entries() {
            for tried in &settings {
                let is_said = entry.moved_by.includes(tried.setting);
                let moves_beside =
                    |base: &Data| moves(component, entry, tried, &moved_once(component, base));
                let is_moved = moves(component, entry, tried, &from)
                    || is_said && from.iter().any(moves_beside);
                if is_said != is_moved {
                    let named =
                        format!("{}, {}: {}", component.name, entry.heading, tried.setting.name());
                    wrong.push(format!("{named} said {is_said}, found {is_moved}"));
                }
            }
        }
        wrong
    }

    /// Each setting that a component says moves one of its pictures moves it from its start, from its other settings at
    /// their far ends, or from one of these with one other setting moved; and each other leaves the picture exactly as
    /// it was from the start and the far ends.
    #[test]
    fn each_picture_is_moved_by_the_settings_its_component_says_and_by_no_other() {
        let wrong: Vec<String> = TriedComponent::every().iter().flat_map(wrongly_said).collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
