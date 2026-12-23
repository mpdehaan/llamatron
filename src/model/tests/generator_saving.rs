// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings save only what differs from what the generator plays with nothing written: a setting at its
//! kind's default is left out, and a setting another kind shares by name keeps its own kind's meaning.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::AccompanimentWords;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::generators::arp::{self, ArpOrder};
use llamatron_model::objects::generators::constants::generators::{ARP, MUSICIAN, ORDER};
use llamatron_model::objects::generators::musician::{GIVES_WAY, NOTES};
use llamatron_model::objects::generators::GeneratorSettings;

/// Whether saved settings write a setting by its name in the file.
fn writes(settings: &GeneratorSettings, name: &str) -> bool {
    settings.to_data().get(name).is_some()
}

#[test]
fn an_arps_order_at_its_default_is_left_out_and_any_other_is_written() {
    let mut arp = GeneratorSettings::of_kind(ARP).expect("an Arp");
    arp.set(&arp::ORDER, Some(ArpOrder::Up)).expect("the order");
    assert!(!writes(&arp, ORDER));
    assert_eq!(arp.get(&arp::ORDER), ArpOrder::Up);
    arp.set(&arp::ORDER, Some(ArpOrder::Down)).expect("another order");
    assert!(writes(&arp, ORDER));
}

#[test]
fn a_musicians_notes_and_giving_way_at_their_defaults_are_left_out_and_any_other_is_written() {
    let mut musician = GeneratorSettings::of_kind(MUSICIAN).expect("a Musician");
    let untouched = musician.to_data();
    musician.set(&NOTES, Some(NoteLength::AsWritten)).expect("as written");
    musician.set(&GIVES_WAY, Some(GivingWay::None)).expect("no giving way");
    assert_eq!(musician.to_data(), untouched);
    musician.set(&NOTES, Some(NoteLength::Held)).expect("held notes");
    assert!(writes(&musician, AccompanimentWords::NOTES));
    musician.set(&NOTES, None).expect("as written again");
    musician.set(&GIVES_WAY, Some(GivingWay::Some)).expect("giving way some");
    assert_ne!(musician.to_data(), untouched);
}
