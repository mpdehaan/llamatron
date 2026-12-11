// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's own behavior beyond one setting: the visualizers it hides are kept in the visualizers' order, and its
//! Generators page's order keeps only the steps it can name; the last song is never deleted.

use super::*;
use crate::objects::generators::constants::generators;

/// The made-up set's generator, and a kind and a visualizer nothing has.
mod test_names {
    pub(super) const UP: &str = "up";
    pub(super) const UNKNOWN_KIND: &str = "nothing";
    pub(super) const UNKNOWN_VISUALIZER: &str = "bogus";
}
use test_names::{UNKNOWN_KIND, UNKNOWN_VISUALIZER, UP};

fn words(visualizers: &[Visualizer]) -> Vec<String> {
    visualizers.iter().map(|visualizer| visualizer.word().to_string()).collect()
}

#[test]
fn hidden_visualizers_keep_the_visualizers_order_and_leave_out_what_names_none() {
    let mut set = Setlist::empty().expect("an empty set");
    let mut named = words(&[Visualizer::Cycle, Visualizer::LavaLamp]);
    named.push(UNKNOWN_VISUALIZER.to_string());
    assert!(set.set_hidden_visualizers(Some(named)).is_ok());
    let kept = words(&[Visualizer::LavaLamp, Visualizer::Cycle]);
    assert_eq!(set.own(&HIDDEN_VISUALIZERS), Some(kept));
    assert!(set.set_hidden_visualizers(Some(vec![UNKNOWN_VISUALIZER.to_string()])).is_ok());
    assert_eq!(set.own(&HIDDEN_VISUALIZERS), None);
}

#[test]
fn the_last_song_is_never_deleted_and_any_other_is() {
    use llamatron_core::editing::listing::{ListActionKind, ListActionRequest};
    const TEMPO: i64 = 120;
    let (first, second) = ("first", "second");
    let mut set = Setlist::empty().expect("an empty set");
    assert!(set.add_song(first, TEMPO).is_ok());
    let delete = |name| ListActionRequest::Delete { name };
    let songs = SetSectionWords::SONGS;
    assert!(set.refusal(songs, ListActionKind::Delete, Some(first)).is_some());
    assert!(set.perform(songs, delete(first)).is_err(), "the last song is refused");
    assert_eq!(set.song_names(), [first]);
    assert!(set.add_song(second, TEMPO).is_ok());
    assert_eq!(set.perform(songs, delete(first)), Ok(true));
    assert_eq!(set.song_names(), [second]);
}

#[test]
fn a_files_generator_order_keeps_only_the_steps_of_generators_and_chains() {
    let step = |kind: &str| Data::Map(vec![(Data::text(kind), Data::text(UP))]);
    let order = Data::List(vec![step(UNKNOWN_KIND), Data::text(UP), step(generators::ARP)]);
    let data = Data::map_of(vec![(GENERATOR_ORDER.name(), order)]);
    let set = Setlist::from_data(&data).expect("a set of a generator order reads");
    assert_eq!(set.own(&GENERATOR_ORDER), Some(Data::List(vec![step(generators::ARP)])));
}
