// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's tests.

use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Wording;

use super::*;
use crate::constants::spec;
use crate::synth::oscillators;
use crate::synth::sound::list_item::SoundListItem;
use crate::synth::sound::{SynthSound, SynthSoundKind};
use crate::synth::testing::{destination_word, source_word};
use crate::FULL_PERCENT;

/// A Unipolar route moves its destination from 0 to the amount, a Bipolar one from minus it to plus it: an LFO at its
/// lowest moves a Unipolar route's pitch not at all.
#[test]
fn a_unipolar_route_moves_from_nothing_to_its_amount() {
    let half_amount = 50;
    let route = |polarity: &str| {
        let slot = Data::Map(vec![
            (spec::SOURCE.into(), source_word(Source::Lfo(0)).into()),
            (spec::DESTINATION.into(), spec::PITCH.into()),
            (spec::AMOUNT.into(), Data::whole(half_amount)),
            (spec::POLARITY.into(), polarity.into()),
        ]);
        ModMatrix::compiled(&[slot], offered::offered())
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

/// A setting's whole-number percentage moved by an LFO moves the value the sound uses smoothly between whole numbers,
/// never snapped to them: a route of a single percent from an LFO to the Resonance moves it a part of a percent at each
/// place of the LFO's swing between its ends, each place a little further than the one before.
#[test]
fn a_percentage_moved_by_an_lfo_moves_between_its_whole_numbers() {
    let (one_percent, places) = (1, 8);
    let slot = Data::Map(vec![
        (spec::SOURCE.into(), source_word(Source::Lfo(0)).into()),
        (spec::DESTINATION.into(), destination_word(Destination::Resonance).into()),
        (spec::AMOUNT.into(), Data::whole(one_percent)),
        (spec::POLARITY.into(), spec::UNIPOLAR.into()),
    ]);
    let route = ModMatrix::compiled(&[slot], offered::offered());
    let mut sources = SourceValues::default();
    let mut last_percent = 0.0;
    for place in 1..places {
        sources.lfos[0] = -1.0 + 2.0 * f64::from(place) / f64::from(places);
        let percent = route.moved(&sources).resonance * FULL_PERCENT as f64;
        assert!(percent > last_percent, "{percent}% after {last_percent}%");
        assert!(percent.fract() > 0.0 && percent < one_percent as f64, "{percent}%");
        last_percent = percent;
    }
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
        let offered = row.allowed().choices(&route, &around);
        let chosen = offered.get(1).expect("a choice past the first").value.clone();
        assert_eq!(row.value().store(&mut route, &chosen), Ok(()), "{}", setting.name());
        assert_eq!(route.item_data().get(setting.name()), chosen.clone().into_data().as_ref());
        assert_eq!(row.value().effective(&route), chosen, "{} comes back", setting.name());
        assert_eq!(row.value().store(&mut route, &PlainValue::Nothing), Ok(()));
        assert_eq!(route.item_data().get(setting.name()), None, "{} left out", setting.name());
    }
    let amount = MatrixRoute::row(AMOUNT.id()).expect("the Amount's row");
    assert!(amount.value().store(&mut route, &PlainValue::Whole(MOST_AMOUNT + 1)).is_err());
}

/// Two offers have one word where they have one name, and only there.
fn hold_one_word_a_name<What>(offers: &[offered::Offered<What>]) {
    for (place, offer) in offers.iter().enumerate() {
        for other in &offers[..place] {
            let (word, name) = (offer.word == other.word, offer.name == other.name);
            assert_eq!(
                word, name,
                "{} {} and {} {}",
                offer.word, offer.name, other.word, other.name
            );
        }
    }
}

/// Wherever parts offer the matrix something under one name, in every slot and block, they offer it by one word, and
/// under two names by two, so that a route goes on after a part's type is changed to another that shows what it names;
/// and no source shares a destination's word.
#[test]
fn every_offered_name_has_one_word_wherever_it_is_offered() {
    let mut sources: Vec<offered::Offered<Source>> = Vec::new();
    let mut destinations: Vec<offered::Offered<Destination>> = Vec::new();
    for (offers, at) in offered::offers_in_place() {
        let spelled = OfferTable::spelled(&offers, at);
        sources.extend(spelled.sources);
        destinations.extend(spelled.destinations);
    }
    hold_one_word_a_name(&sources);
    hold_one_word_a_name(&destinations);
    assert!(sources.iter().all(|source| destinations.iter().all(|each| each.word != source.word)));
}

/// No word of what a route moves holds a synth's name.
#[test]
fn no_destinations_word_holds_a_synths_name() {
    for offer in &offered::offered().destinations {
        for synth in oscillators::REGISTRY {
            assert!(!offer.word.contains(synth.name), "{} holds {}", offer.word, synth.name);
        }
    }
}

/// A route that names what it moves by a word that sets made before stored is read as one that names it by the word
/// stored now, with the rest of the route as it was; each such word still names something its synth offers.
#[test]
fn a_route_by_an_old_word_is_read_with_the_word_of_now() {
    for (old, now) in renamed::RENAMED {
        let synth = oscillators::REGISTRY.iter().find(|synth| old.starts_with(synth.name));
        let synth = synth.expect("the old word starts with its synth's name");
        let route = |word: &str| {
            Data::map_of(vec![
                (spec::SOURCE, Data::text(spec::VELOCITY)),
                (spec::DESTINATION, Data::text(word)),
                (spec::AMOUNT, Data::whole(MOST_AMOUNT)),
            ])
        };
        let of_synth = Data::map_of(vec![(spec::TYPE, Data::text(synth.name))]);
        let data = Data::map_of(vec![
            (spec::OSCILLATORS, of_synth),
            (spec::MATRIX, Data::List(vec![route(old)])),
        ]);
        let sound = SynthSound::from_data(&data);
        assert_eq!(sound.items(spec::MATRIX), [route(now)], "{old}");
        let wording = Wording { name: spec::MATRIX, text: None };
        let nearest = SynthSoundKind.taken(&wording, &data).err().and_then(|error| error.nearest);
        assert_eq!(nearest, Some(sound.to_data()), "{old} is stored by the word of now");
    }
}

/// A route naming any offered source reads what is offered, and one naming any offered destination moves it: through
/// a note, but an LFO's rate, which only the instrument's LFOs move.
#[test]
fn a_route_reads_and_moves_what_is_offered_under_each_word() {
    let compiled = |source: &str, destination: &str| {
        let slot = Data::Map(vec![
            (spec::SOURCE.into(), source.into()),
            (spec::DESTINATION.into(), destination.into()),
            (spec::AMOUNT.into(), Data::whole(MOST_AMOUNT)),
        ]);
        ModMatrix::compiled(&[slot], offered::offered())
    };
    let table = offered::offered();
    for offer in &table.sources {
        let read: Vec<Source> =
            compiled(&offer.word, spec::PITCH).routes.iter().map(|route| route.source).collect();
        assert!(read == [offer.what], "{}", offer.word);
    }
    for offer in &table.destinations {
        let moved: Vec<Destination> = compiled(spec::ENV1, &offer.word)
            .routes
            .iter()
            .map(|route| route.destination)
            .collect();
        let by_a_note =
            if matches!(offer.what, Destination::Rate(_)) { vec![] } else { vec![offer.what] };
        assert!(moved == by_a_note, "{}", offer.word);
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
    assert_eq!(number.value().effective(&route), PlainValue::Whole(first));
    assert_eq!(number.value().store(&mut route, &PlainValue::Whole(typed)), Ok(()));
    assert_eq!(route.get(&SOURCE), control_word(typed));
    assert_eq!(number.value().store(&mut route, &PlainValue::Nothing), Ok(()));
    assert_eq!(route.get(&SOURCE), control_word(DEFAULT_CONTROL));
}
