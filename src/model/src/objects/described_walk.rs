// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every one of the model's described objects keeps, walked over each object's every setting: a value stored
//! through its row comes back from its file, a setting at its start is left out unless it plays nothing of its own,
//! and a number past its limits is refused. Each object the model describes adds a test here that walks its rows.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{AllowedValues, LabeledChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;

use crate::file::constants::file_format::{ChordQualityWords, FileLayout};
use crate::objects::choices::morph_style::MorphStyle;
use crate::objects::clip::{ClipSlot, MIN_MORPH_REPEAT};
use crate::objects::generators::registry::GENERATOR_REGISTRY;
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext};
use crate::objects::groove::Groove;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::instrument::named_keyswitch::NamedKeyswitch;
use crate::objects::instrument::Instrument;
use crate::objects::pattern::Pattern;
use crate::objects::scale::NamedScale;
use crate::objects::scene::Scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::draw_settings::SLOTS;
use crate::objects::song::{Draw, Song};
use crate::objects::track::Track;
use crate::objects::track_type::TrackType;
use crate::schema::validation::KnownNames;
use crate::values::tables::note::NoteName;

/// The made-up clip's track, the scene walked, and the pattern the clip plays and morphs into.
mod test_names {
    pub(super) const WALKED_TRACK: super::TrackId = super::TrackId::new(1);
    pub(super) const WALKED_SCENE: super::SceneId = super::SceneId::new(1);
    pub(super) const WALKED_PATTERN: &str = "steps";
}
use test_names::{WALKED_PATTERN, WALKED_SCENE, WALKED_TRACK};

/// A made-up set that holds every name it is asked about.
struct EveryName;

impl KnownNames for EveryName {
    fn has_scale(&self, _name: &str) -> bool {
        true
    }
    fn has_pattern(&self, _name: &str) -> bool {
        true
    }
    fn pattern_kind(&self, _name: &str) -> Option<TrackType> {
        None
    }
    fn has_track(&self, _id: TrackId) -> bool {
        true
    }
    fn has_groove(&self, _name: &str) -> bool {
        true
    }
    fn has_generator_named(&self, _name: &str) -> bool {
        true
    }
}

/// A value a row takes other than the one a new object plays, as a front end stores it: a number's highest, or its
/// lowest where it plays its highest, a list of numbers left out one place long at its highest, the last choice other
/// than the one it plays, offered or worked out where the object stands, or the other side of a switch; None for a
/// setting of text or of a list set.
fn other_value<O: Clone + 'static, C>(
    row: &ObjectSetting<O, C>,
    object: &O,
    around: Option<&C>,
    played: &PlainValue,
) -> Option<PlainValue> {
    let last = |choices: &[LabeledChoice]| {
        let other = choices.iter().rev().find(|choice| choice.value != *played);
        other.map(|choice| choice.value.clone())
    };
    match (&row.allowed(), played) {
        (AllowedValues::Between(lowest, highest), PlainValue::Whole(_) | PlainValue::Nothing) => {
            let at_highest = *played == PlainValue::Whole(*highest);
            let number = PlainValue::Whole(if at_highest { *lowest } else { *highest });
            let takes_number = row.value().store(&mut object.clone(), &number).is_ok();
            let listed = PlainValue::Names(vec![highest.to_string()]);
            Some(if takes_number { number } else { listed })
        }
        (AllowedValues::Listed(choices), _) => last(choices),
        (AllowedValues::OneOf(offered), _) => last(&offered(object, around?)),
        (AllowedValues::YesOrNo, PlainValue::Flag(on)) => Some(PlainValue::Flag(!on)),
        (AllowedValues::YesOrNo, _) => Some(PlainValue::Flag(true)),
        _ => None,
    }
}

/// An object as its file gives it back, and its file.
struct Filing<'f, O> {
    read: &'f dyn Fn(&Data) -> O,
    written: &'f dyn Fn(&O) -> Data,
}

/// Text that names nothing, typed into a setting offered as any text.
const ANY_TEXT: &str = "walked text";

/// The settings an object's page places on its tabs.
fn placed_settings<O: HasSettings, C>(layout: &ObjectLayout<O, C>) -> Vec<SettingId> {
    let tabs = layout.tab_placements();
    let columns =
        tabs.iter().flat_map(|tab| tab.columns.iter().flat_map(|(_, ids)| ids).chain(&tab.top));
    columns.copied().collect()
}

/// Whether a setting typed as any text, on one line, in an area or in a box, refuses a text.
fn refuses_any_text<O: Clone + 'static, C>(row: &ObjectSetting<O, C>, new: &O) -> bool {
    let is_typed = row.control().is_typed() || row.control() == ControlKind::Prompted;
    let is_any_text = matches!(row.allowed(), AllowedValues::Text);
    let any_text = PlainValue::Text(ANY_TEXT.to_string());
    is_typed && is_any_text && row.value().store(&mut new.clone(), &any_text).is_err()
}

/// Walks a new object's every row, where it stands where one is given: a value stored through the row comes back from
/// its file, a setting the new object leaves out is left out at its start unless it plays nothing of its own, a
/// number past its limits is refused, and a setting typed as any text takes any text, so that one whose values are a
/// closed set, such as a step's length, offers them for a picker to list.
fn walk_every_setting<O: HasSettings + Clone + 'static, C>(
    new: &O,
    around: Option<&C>,
    layout: ObjectLayout<O, C>,
    filing: &Filing<'_, O>,
) {
    let placed = placed_settings(&layout);
    let rows = layout.into_settings();
    let refusing: Vec<&str> = rows
        .iter()
        .filter(|row| placed.contains(&row.id()) && refuses_any_text(row, new))
        .map(ObjectSetting::file_key)
        .collect();
    assert!(refusing.is_empty(), "offered as any text, these refuse a text: {refusing:?}");
    for row in &rows {
        let name = row.file_key();
        let played = row.value().effective(new);
        let Some(value) = other_value(row, new, around, &played) else { continue };
        let mut object = new.clone();
        assert!(row.value().store(&mut object, &value).is_ok(), "{name} takes {value:?}");
        let read = (filing.read)(&(filing.written)(&object));
        assert_eq!(
            row.value().own(&read),
            row.value().own(&object),
            "{name} comes back from its file"
        );
        if played != PlainValue::Nothing && row.value().own(new) == PlainValue::Nothing {
            let mut at_start = new.clone();
            assert!(row.value().store(&mut at_start, &played).is_ok(), "{name} takes its start");
            assert_eq!(
                (filing.written)(&at_start).get(name),
                None,
                "{name} at its start is left out"
            );
        }
        if let AllowedValues::Between(_, highest) = row.allowed() {
            let mut past = new.clone();
            assert!(
                row.value().store(&mut past, &PlainValue::Whole(highest + 1)).is_err(),
                "{name} past its limits"
            );
        }
    }
}

#[test]
fn every_scene_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let read = |data: &Data| Scene::from_data(data, &EveryName).expect("a scene it wrote reads");
    let new = read(&Data::map_of(vec![(FileLayout::ID, WALKED_SCENE.to_data())]));
    walk_every_setting(
        &new,
        None,
        Scene::layout(),
        &Filing { read: &read, written: &Scene::to_data },
    );
}

#[test]
fn every_scale_setting_comes_back_from_its_file() {
    let read = |data: &Data| NamedScale::from_data(data).expect("a scale it wrote reads");
    let new = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    let rows = NamedScale::layout();
    walk_every_setting(
        &new,
        Some(&()),
        rows,
        &Filing { read: &read, written: &NamedScale::to_data },
    );
}

#[test]
fn every_groove_setting_comes_back_from_its_file_and_leaves_its_start_out() {
    let read = |data: &Data| Groove::from_data(data).expect("a groove it wrote reads");
    let rows = Groove::layout();
    walk_every_setting(
        &Groove::straight(1).expect("one cell is a groove"),
        None,
        rows,
        &Filing { read: &read, written: &Groove::to_data },
    );
}

#[test]
fn every_draw_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let read = |data: &Data| Draw::from_data(data).expect("a draw it wrote reads");
    let new = read(&Data::map_of(vec![(SLOTS.name(), Data::List(vec![Data::whole(0)]))]));
    walk_every_setting(
        &new,
        None,
        Draw::layout(),
        &Filing { read: &read, written: &Draw::to_data },
    );
}

#[test]
fn every_pattern_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits()
{
    let read = |data: &Data| Pattern::from_data(data).expect("a pattern it wrote reads");
    let new = Pattern::blank_for_scale(1, None, TrackType::Normal, None).expect("one blank step");
    let rows = Pattern::layout();
    walk_every_setting(&new, None, rows, &Filing { read: &read, written: &Pattern::to_data });
}

#[test]
fn every_instrument_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits(
) {
    let read = |data: &Data| Instrument::from_data(data).expect("an instrument it wrote reads");
    let rows = Instrument::layout();
    walk_every_setting(
        &Instrument::off(),
        None,
        rows,
        &Filing { read: &read, written: &Instrument::to_data },
    );
}

#[test]
fn every_keyswitch_setting_comes_back_from_its_file_and_refuses_past_its_limits() {
    let rows = NamedKeyswitch::layout();
    let filing = Filing { read: &NamedKeyswitch::from_data, written: &NamedKeyswitch::to_data };
    walk_every_setting(&NamedKeyswitch::default(), None, rows, &filing);
}

#[test]
fn every_set_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let read = |data: &Data| Setlist::from_data(data).expect("a set it wrote reads");
    let new = Setlist::empty().expect("an empty set");
    let rows = Setlist::layout();
    walk_every_setting(&new, None, rows, &Filing { read: &read, written: &Setlist::to_data });
}

#[test]
fn every_song_setting_comes_back_from_its_file_and_leaves_its_start_out() {
    let read = |data: &Data| Song::from_data(data, &EveryName).expect("a song it wrote reads");
    let new = read(&Data::map_of(Vec::new()));
    walk_every_setting(
        &new,
        None,
        Song::layout(),
        &Filing { read: &read, written: &Song::to_data },
    );
}

#[test]
fn every_track_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let read = |data: &Data| Track::from_data(data, &EveryName).expect("a track it wrote reads");
    let new = read(&Data::map_of(vec![(FileLayout::ID, WALKED_TRACK.to_data())]));
    walk_every_setting(
        &new,
        None,
        Track::layout(),
        &Filing { read: &read, written: &Track::to_data },
    );
}

#[test]
fn every_clip_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let read = |data: &Data| {
        ClipSlot::from_data(data, &EveryName, WALKED_TRACK).expect("a clip it wrote reads")
    };
    let mut new = ClipSlot::playing(WALKED_PATTERN).expect("a clip plays a pattern");
    assert!(new.set_repeat(Some(MIN_MORPH_REPEAT)).is_ok());
    assert!(new.set_morph_to(Some(WALKED_PATTERN.to_string())).is_ok());
    assert!(new.set_morph_style(Some(MorphStyle::Middle)).is_ok());
    walk_every_setting(
        &new,
        None,
        ClipSlot::layout(),
        &Filing { read: &read, written: &ClipSlot::to_data },
    );
}

#[test]
fn every_declared_generators_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits(
) {
    for entry in GENERATOR_REGISTRY {
        let Some(new) = GeneratorSettings::of_kind(entry.name) else { continue };
        let Some(layout) = new.layout() else { continue };
        let read = |data: &Data| {
            GeneratorSettings::from_data(entry.name, data).expect("a generator it wrote reads")
        };
        let filing = Filing { read: &read, written: &GeneratorSettings::to_data };
        let set = Setlist::empty().expect("an empty set");
        let of_the_set = GeneratorSettingsContext::new(&set, None);
        walk_every_setting(&new, Some(&of_the_set), layout, &filing);
    }
}
