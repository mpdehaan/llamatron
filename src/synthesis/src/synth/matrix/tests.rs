// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's tests.

use llamatron_core::editing::plain::PlainValue;

use super::*;
use crate::constants::spec;
use crate::synth::sound::list_item::SoundListItem;
use crate::synth::sound::SynthSound;

/// A Unipolar route moves its destination from 0 to the amount, a Bipolar one from minus it to plus it: an LFO at its
/// lowest moves a Unipolar route's pitch not at all.
#[test]
fn a_unipolar_route_moves_from_nothing_to_its_amount() {
    let half_amount = 50;
    let route = |polarity: &str| {
        ModMatrix::compiled(&[Data::Map(vec![
            (spec::SOURCE.into(), spec::LFO1.into()),
            (spec::DESTINATION.into(), spec::PITCH.into()),
            (spec::AMOUNT.into(), Data::whole(half_amount)),
            (spec::POLARITY.into(), polarity.into()),
        ])])
    };
    let mut sources = SourceValues::default();
    sources.lfos[0] = -1.0;
    let tolerance = 1e-12;
    assert!(route(spec::UNIPOLAR).moved(&sources).pitch.abs() < tolerance);
    assert!(route(spec::BIPOLAR).moved(&sources).pitch < 0.0);
    sources.lfos[0] = 1.0;
    assert!(
        (route(spec::UNIPOLAR).moved(&sources).pitch - route(spec::BIPOLAR).moved(&sources).pitch)
            .abs()
            < tolerance
    );
}

/// Each of a route's settings, through its row in a sound: a value it offers is written under its word and comes back,
/// nothing leaves it out, and the Amount refuses a value past its reach.
#[test]
fn every_route_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
    let sound = SynthSound::from_data(&Data::map_of(Vec::new()));
    let around = MatrixRoute::context(&sound);
    let mut route = MatrixRoute::of_item(&Data::map_of(Vec::new()));
    for setting in [SOURCE.id(), VIA.id(), DESTINATION.id(), POLARITY.id()] {
        let row = MatrixRoute::row(setting).expect("the setting's row");
        let offered = row.allowed.choices(&route, &around);
        let chosen = offered.get(1).expect("a choice past the first").value.clone();
        assert_eq!(row.value.store(&mut route, &chosen), Ok(()), "{}", setting.name());
        assert_eq!(route.item_data().get(setting.name()), chosen.clone().into_data().as_ref());
        assert_eq!(row.value.played(&route), chosen, "{} comes back", setting.name());
        assert_eq!(row.value.store(&mut route, &PlainValue::Nothing), Ok(()));
        assert_eq!(route.item_data().get(setting.name()), None, "{} left out", setting.name());
    }
    let amount = MatrixRoute::row(AMOUNT.id()).expect("the Amount's row");
    assert!(amount.value.store(&mut route, &PlainValue::Whole(MOST_AMOUNT + 1)).is_err());
}

/// Every destination a part offers, in every block, has a word no other destination has, and a route naming it moves
/// what the part offers.
#[test]
fn every_offered_destination_has_its_own_word_and_moves_what_is_offered() {
    let whole_amount = 100;
    for offer in offered::offered() {
        let named_so = offered::destination_names().iter().filter(|(word, _)| *word == offer.word);
        assert_eq!(named_so.count(), 1, "{}", offer.word);
        let matrix = ModMatrix::compiled(&[Data::Map(vec![
            (spec::SOURCE.into(), spec::ENV1.into()),
            (spec::DESTINATION.into(), offer.word.as_str().into()),
            (spec::AMOUNT.into(), Data::whole(whole_amount)),
        ])]);
        let moved: Vec<Destination> = matrix.routes.iter().map(|route| route.destination).collect();
        assert!(moved == [offer.moves], "{}", offer.word);
    }
}

/// The number under a Source that reads a MIDI CC is the CC it reads, stored as the source that reads it; nothing
/// starts it on the CC a route first reads.
#[test]
fn a_sources_cc_number_is_stored_as_the_source_that_reads_it() {
    let (first, typed) = (20, 7);
    let mut route =
        MatrixRoute::of_item(&Data::map_of(vec![(spec::SOURCE, Data::text(&control_word(first)))]));
    let number = MatrixRoute::row(SOURCE.id().again()).expect("the CC number's row");
    assert_eq!(number.value.played(&route), PlainValue::Whole(first));
    assert_eq!(number.value.store(&mut route, &PlainValue::Whole(typed)), Ok(()));
    assert_eq!(route.get(&SOURCE), control_word(typed));
    assert_eq!(number.value.store(&mut route, &PlainValue::Nothing), Ok(()));
    assert_eq!(route.get(&SOURCE), control_word(DEFAULT_CONTROL));
}
