// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's own behavior: the order its file writes, the names it is read against, renames and forgotten chains.

use super::*;
use crate::file::constants::file_format::SceneSetting;
use crate::objects::track_kind::TrackKind;

/// The made-up set's names.
mod test_names {
    pub(super) const MINOR: &str = "Minor";
    pub(super) const MISSING: &str = "Missing";
    pub(super) const RENAMED: &str = "Renamed";
    pub(super) const SWING: &str = "Swing";
    pub(super) const ARP: &str = "Arp";
    pub(super) const SCENE: &str = "Verse";
}

/// A scene played twice.
const TWICE: i64 = 2;
use test_names::{ARP, MINOR, MISSING, RENAMED, SCENE, SWING};

/// A made-up set holding one scale, one groove and one generator.
struct Names;

impl Context for Names {
    fn has_scale(&self, name: &str) -> bool {
        name == MINOR
    }
    fn has_pattern(&self, _name: &str) -> bool {
        false
    }
    fn pattern_kind(&self, _name: &str) -> Option<TrackKind> {
        None
    }
    fn has_track(&self, _name: &str) -> bool {
        false
    }
    fn has_groove(&self, name: &str) -> bool {
        name == SWING
    }
    fn has_generator_named(&self, name: &str) -> bool {
        name == ARP
    }
}

fn read(pairs: Vec<(&str, Data)>) -> Result<Scene, InvalidValue> {
    Scene::from_data(&Data::map_of(pairs), &Names)
}

#[test]
fn a_scenes_settings_are_written_in_the_files_order_whatever_order_they_were_set() {
    let mut scene = Scene::named(SCENE);
    assert!(scene.set(&LAUNCH_TOGETHER, Some(false)).is_ok());
    assert!(scene.set(&REPEAT, Some(TWICE)).is_ok());
    let written: Vec<String> =
        scene.to_data().as_map().unwrap_or(&[]).iter().map(|(name, _)| name.as_written()).collect();
    let in_order = [SceneSetting::NAME, SceneSetting::REPEAT, SceneSetting::LAUNCH_TOGETHER];
    assert_eq!(written, in_order);
}

#[test]
fn a_scale_groove_or_chain_the_set_lacks_is_left_out_and_one_it_has_kept() {
    let chains = Data::List(vec![Data::text(MISSING)]);
    let lacking = [
        (SceneSetting::SCALE, Data::text(MISSING)),
        (SceneSetting::GROOVE, Data::text(MISSING)),
        (SceneSetting::CHAINS, chains),
    ];
    for (name, value) in lacking {
        let scene = read(vec![(name, value)]).expect("the scene opens");
        assert_eq!(scene.to_data().get(name), None, "{name}");
    }
    let known =
        vec![(SceneSetting::SCALE, Data::text(MINOR)), (SceneSetting::GROOVE, Data::text(SWING))];
    let scene = read(known).expect("the scene opens");
    assert_eq!(scene.to_data().get(SceneSetting::SCALE), Some(&Data::text(MINOR)));
}

#[test]
fn a_rename_is_followed_through_the_scenes_scale_and_chains() {
    let chains = Data::List(vec![Data::text(ARP)]);
    let mut scene =
        read(vec![(SceneSetting::SCALE, Data::text(MINOR)), (SceneSetting::CHAINS, chains)])
            .expect("a scene of names the set holds");
    scene.follow_rename(&Rename { section: Section::SCALES, old: MINOR, new: RENAMED });
    assert_eq!(scene.own(&SCALE), Some(RENAMED.to_string()));
    scene.follow_rename(&Rename { section: Section::CHAINS, old: ARP, new: RENAMED });
    assert_eq!(scene.own(&CHAINS), Some(vec![RENAMED.to_string()]));
}

#[test]
fn forgetting_the_last_chain_leaves_the_chains_out() {
    let chains = Data::List(vec![Data::text(ARP)]);
    let mut scene =
        read(vec![(SceneSetting::CHAINS, chains)]).expect("a scene of a generator the set holds");
    scene.forget_generator(ARP);
    assert_eq!(scene.own(&CHAINS), None);
    assert_eq!(scene.to_data(), Data::map_of(Vec::new()));
}
