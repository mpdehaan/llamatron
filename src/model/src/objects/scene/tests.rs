// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's own behavior: the order its file writes, the names it is read against, renames and forgotten generators.

use llamatron_core::editing::described::HasSettings as _;

use super::*;
use crate::file::constants::file_format::{FileLayout, GrooveWords, SceneWords};
use crate::objects::generators::constants::generators;
use crate::objects::groove::choice::GrooveChoice;
use crate::objects::track_type::TrackType;

/// The made-up set's names.
mod test_names {
    pub(super) const MINOR: &str = "Minor";
    pub(super) const MISSING: &str = "Missing";
    pub(super) const RENAMED: &str = "Renamed";
    pub(super) const SWING: &str = "Swing";
    pub(super) const ARP: &str = "Arp";
    pub(super) const SCENE: &str = "Verse";
    pub(super) const SCENE_ID: super::SceneId = super::SceneId::new(1);
}

/// A scene played twice.
const TWICE: i64 = 2;
use test_names::{ARP, MINOR, MISSING, RENAMED, SCENE, SCENE_ID, SWING};

/// A made-up set holding one scale, one groove and one generator.
struct SampleKnownNames;

impl KnownNames for SampleKnownNames {
    fn has_scale(&self, name: &str) -> bool {
        name == MINOR
    }
    fn has_pattern(&self, _name: &str) -> bool {
        false
    }
    fn pattern_kind(&self, _name: &str) -> Option<TrackType> {
        None
    }
    fn has_track(&self, _id: TrackId) -> bool {
        false
    }
    fn has_groove(&self, name: &str) -> bool {
        name == SWING
    }
    fn has_generator_named(&self, name: &str) -> bool {
        name == ARP
    }
}

/// A scene of the settings given, under the scene's id, read as its file writes it.
fn read(pairs: Vec<(&str, Data)>) -> Result<Scene, NearestValueError> {
    let mut written = vec![(FileLayout::ID, SCENE_ID.to_data())];
    written.extend(pairs);
    Scene::from_data(&Data::map_of(written), &SampleKnownNames)
}

#[test]
fn a_scenes_settings_are_written_in_the_files_order_whatever_order_they_were_set() {
    let mut scene = Scene::new(SCENE_ID, SCENE);
    assert!(scene.set(&LAUNCH_TOGETHER, Some(false)).is_ok());
    assert!(scene.set(&REPEAT, Some(TWICE)).is_ok());
    let written: Vec<String> =
        scene.to_data().pairs().iter().map(|(name, _)| name.as_written()).collect();
    let in_order =
        [FileLayout::ID, SceneWords::NAME, SceneWords::REPEAT, SceneWords::LAUNCH_TOGETHER];
    assert_eq!(written, in_order);
}

#[test]
fn a_scale_groove_or_generator_the_set_lacks_is_left_out_and_one_it_has_kept() {
    let generators = Data::List(vec![Data::text(MISSING)]);
    let lacking = [
        (SceneWords::SCALE, Data::text(MISSING)),
        (SceneWords::GROOVE, Data::text(MISSING)),
        (SceneWords::CHAINS, generators),
    ];
    for (name, value) in lacking {
        let scene = read(vec![(name, value)]).expect("the scene opens");
        assert_eq!(scene.to_data().get(name), None, "{name}");
    }
    let known =
        vec![(SceneWords::SCALE, Data::text(MINOR)), (SceneWords::GROOVE, Data::text(SWING))];
    let scene = read(known).expect("the scene opens");
    assert_eq!(scene.to_data().get(SceneWords::SCALE), Some(&Data::text(MINOR)));
}

/// A scene's file says no groove as false or by the name of the factory groove that plays straight, and both open as one
/// choice.
#[test]
fn no_groove_is_one_choice_however_the_file_says_it() {
    for written in [Data::Bool(false), Data::text(GrooveWords::NO_GROOVE)] {
        let scene = read(vec![(SceneWords::GROOVE, written)]).expect("the scene opens");
        assert_eq!(scene.own(&GROOVE), Some(GrooveChoice::Without));
    }
}

#[test]
fn a_rename_is_followed_through_the_scenes_scale_and_generators() {
    let generators = Data::List(vec![Data::text(ARP)]);
    let mut scene =
        read(vec![(SceneWords::SCALE, Data::text(MINOR)), (SceneWords::CHAINS, generators)])
            .expect("a scene of names the set holds");
    let scales = Rename { section: SetSectionWords::SCALES, old: MINOR, new: RENAMED };
    assert!(scene.follow_rename(&scales).is_ok());
    assert_eq!(scene.own(&SCALE), Some(RENAMED.to_string()));
    let arps = Rename { section: generators::ARPS, old: ARP, new: RENAMED };
    assert!(scene.follow_rename(&arps).is_ok());
    assert_eq!(scene.own(&GENERATORS), Some(vec![RENAMED.to_string()]));
}

#[test]
fn forgetting_the_last_generator_leaves_the_generators_out() {
    let generators = Data::List(vec![Data::text(ARP)]);
    let mut scene =
        read(vec![(SceneWords::CHAINS, generators)]).expect("a scene of a generator the set holds");
    assert!(scene.forget(generators::ARPS, ARP).is_ok());
    assert_eq!(scene.own(&GENERATORS), None);
    assert_eq!(scene.to_data(), Data::map_of(vec![(FileLayout::ID, SCENE_ID.to_data())]));
}
