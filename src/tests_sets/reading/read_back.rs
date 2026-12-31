// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person sets on the set's things is in the file Save writes: the set saved and opened again holds it whole.

use llamatron_core::data::Data;
use llamatron_document::testing::fixtures::empty_set;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::SetlistWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_tests_sets::small_set::{samples, set_with};

/// The set Save writes from a document, opened again.
fn saved_and_opened(document: &Document) -> Setlist {
    Setlist::read_text(&document.file_text()).expect("the saved set opens")
}

/// The new set's first pattern.
fn first_pattern(setlist: &Setlist) -> String {
    setlist.patterns_in(None).into_iter().next().expect("the new set has a pattern")
}

/// A set's data but the program version Save writes into it.
fn without_version(setlist: &Setlist) -> Data {
    let version = Data::text(SetlistWords::VERSION);
    let pairs = setlist.to_data().pairs().to_vec();
    Data::Map(pairs.into_iter().filter(|(key, _)| *key != version).collect())
}

/// Each setting of every object's table, written alone into the small set, is in the set saved and opened again: the
/// set opened holds what the set saved held. A setting the small set does not read is left to the test of playing
/// every setting, which names it.
#[test]
fn every_setting_is_whole_after_saving_and_opening_the_set() {
    let mut lost = Vec::new();
    for (place, name, value) in samples() {
        let Ok(setlist) = Setlist::read_data(set_with(place, name, &value)) else { continue };
        let opened = saved_and_opened(&Document::new(setlist.clone(), None));
        if without_version(&opened) != without_version(&setlist) {
            lost.push(format!("{place:?} {name}"));
        }
    }
    assert!(lost.is_empty(), "settings not whole after saving:\n{}", lost.join("\n"));
}

/// Whether the set's data lists its empty groups of patterns.
fn lists_empty_groups(setlist: &Setlist) -> bool {
    setlist.to_data().get(SetlistWords::EMPTY_PATTERN_GROUPS).is_some()
}

/// A group Add Group made, which no pattern stands in, is a group of the set saved and opened again, still empty.
#[test]
fn an_empty_group_of_patterns_is_whole_after_saving_and_opening_the_set() {
    let empty_group = "fills";
    let mut document = empty_set();
    document.change_set(|setlist| setlist.add_pattern_group(empty_group).expect("a new group"));
    let opened = saved_and_opened(&document);
    assert_eq!(opened.pattern_groups(), [empty_group]);
    assert!(opened.patterns_in(Some(empty_group)).is_empty(), "still empty");
}

/// The set's file lists its groups only while one has no pattern: once a pattern joins the empty group, its patterns
/// alone make it, and the set saved and opened again still has it, the pattern in it.
#[test]
fn a_set_lists_its_groups_only_while_one_has_no_pattern() {
    let empty_group = "fills";
    let mut document = empty_set();
    assert!(!lists_empty_groups(document.setlist()), "a new set has no group");
    document.change_set(|setlist| setlist.add_pattern_group(empty_group).expect("a new group"));
    assert!(lists_empty_groups(document.setlist()), "the empty group is listed");
    let pattern = first_pattern(document.setlist());
    document.change_set(|setlist| {
        setlist.put_in_group(std::slice::from_ref(&pattern), Some(empty_group));
    });
    assert!(!lists_empty_groups(document.setlist()), "its pattern makes it");
    let opened = saved_and_opened(&document);
    assert_eq!(opened.pattern_groups(), [empty_group]);
    assert_eq!(opened.patterns_in(Some(empty_group)), [pattern]);
}
