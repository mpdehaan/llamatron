// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every one of the model's described objects keeps, walked over each object's every setting: a value stored
//! through its row comes back from its file, a setting at its start is left out unless it plays nothing of its own,
//! and a number past its limits is refused. Each object the model describes adds a walk of its own rows here.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::AllowedValues;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::row::SettingRow;

use crate::objects::scene::{Scene, SceneSurroundings};
use crate::objects::track_kind::TrackKind;
use crate::schema::validation::Context;

/// A made-up set that holds every name it is asked about.
struct EveryName;

impl Context for EveryName {
    fn has_scale(&self, _name: &str) -> bool {
        true
    }
    fn has_pattern(&self, _name: &str) -> bool {
        true
    }
    fn pattern_kind(&self, _name: &str) -> Option<TrackKind> {
        None
    }
    fn has_track(&self, _name: &str) -> bool {
        true
    }
    fn has_groove(&self, _name: &str) -> bool {
        true
    }
    fn has_generator_named(&self, _name: &str) -> bool {
        true
    }
}

/// A value a row takes other than the one a new object plays, as a front end stores it: a number's highest, the last
/// choice, or the other side of a switch; None for a setting of text.
fn other_value<O, C>(row: &SettingRow<O, C>, played: &PlainValue) -> Option<PlainValue> {
    match (&row.allowed, played) {
        (AllowedValues::Between(_, highest), _) => Some(PlainValue::Whole(*highest)),
        (AllowedValues::Listed(choices), _) => choices.last().map(|choice| choice.value.clone()),
        (AllowedValues::YesOrNo, PlainValue::Flag(on)) => Some(PlainValue::Flag(!on)),
        (AllowedValues::YesOrNo, _) => Some(PlainValue::Flag(true)),
        _ => None,
    }
}

#[test]
fn every_scene_setting_comes_back_from_its_file_leaves_its_start_out_and_refuses_past_its_limits() {
    let rows: Vec<SettingRow<Scene, SceneSurroundings<'_>>> = Scene::rows();
    let new =
        Scene::from_data(&Data::map_of(Vec::new()), &EveryName).expect("an empty scene reads");
    for row in &rows {
        let name = row.setting.unwrap_or_default();
        let played = row.value.played(&new);
        let Some(value) = other_value(row, &played) else { continue };
        let mut scene = new.clone();
        assert!(row.value.store(&mut scene, &value).is_ok(), "{name} takes {value:?}");
        let read = Scene::from_data(&scene.to_data(), &EveryName).expect("a scene it wrote reads");
        assert_eq!(row.value.own(&read), row.value.own(&scene), "{name} comes back from its file");
        if played != PlainValue::Nothing {
            let mut at_start = new.clone();
            assert!(row.value.store(&mut at_start, &played).is_ok(), "{name} takes its start");
            assert_eq!(at_start.to_data().get(name), None, "{name} at its start is left out");
        }
        if let AllowedValues::Between(_, highest) = row.allowed {
            let mut past = new.clone();
            assert!(
                row.value.store(&mut past, &PlainValue::Whole(highest + 1)).is_err(),
                "{name} past its limits"
            );
        }
    }
}
