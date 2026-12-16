// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's operations asked and applied as a front end runs them: the prompt each asks of its target, the outcome
//! of its answer, and what each refuses.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, ProgramRequest};
use llamatron_model::commands::prompt::{Answer, Prompt};
use llamatron_model::file::exports::{ExportOffer, EXPORT};
use llamatron_model::objects::generators::arp::{self, ArpOrder};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::generators::registry::{kinds_by_label, GENERATOR_REGISTRY};
use llamatron_model::objects::setlist::{Item, Setlist};

const SONG: &str = "a song";
const TEMPO: i64 = 120;
const SEED: i128 = 7;
/// The names Add gives the first and second generators of the arpeggiator's kind, from its label.
const FIRST_ARP: &str = "arpeggiator-1";
const SECOND_ARP: &str = "arpeggiator-2";
/// Two kinds of export a program might offer, each key unlike its label.
const OFFERS: [ExportOffer; 2] = [
    ExportOffer { label: "First kind", key: "Key 1" },
    ExportOffer { label: "Second kind", key: "Key 2" },
];

/// A set of one song, as a person's first song stands.
fn one_song_set() -> Option<Setlist> {
    let mut set = Setlist::empty().ok()?;
    set.add_song(SONG, TEMPO).ok()?;
    Some(set)
}

/// The prompt an operation asks first of a target in a set, on its song; none where it asks nothing or the set has no
/// such song.
fn first_prompt(
    set: &Setlist,
    operation: &Operation,
    target: Target,
) -> Result<Option<Prompt>, Refused> {
    let Some(scope) = ReadScope::new(set, SONG) else { return Ok(None) };
    operation.prompt(scope, &Request::new(target))
}

/// An operation applied to a set with its answers, on its song.
fn apply(
    set: &mut Setlist,
    operation: &Operation,
    target: Target,
    answers: Vec<Answer>,
) -> Result<Outcome, Refused> {
    let mut scope = EditScope { setlist: set, song: SONG.to_string() };
    let mut random = MersenneTwister::new(Seed::Whole(SEED));
    let request = Request { target, answers };
    operation.apply(&mut scope, &request, &mut random)
}

#[test]
fn add_generator_offers_every_kind_by_its_label_in_the_order_of_the_alphabet() {
    let set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &ADD_GENERATOR, Target::Song).expect("not refused");
    let Some(Prompt::Choose(choice)) = asked else {
        panic!("Add generator asks for a kind");
    };
    let labels: Vec<String> = choice.rows.iter().map(|row| row.cells.concat()).collect();
    let expected: Vec<&str> = kinds_by_label().iter().map(|kind| kind.label).collect();
    assert_eq!(labels, expected);
    assert_eq!(choice.chosen, None, "no kind is marked chosen");
}

#[test]
fn add_generator_adds_one_of_the_kind_chosen_named_from_it_and_opens_its_row() {
    let mut set = one_song_set().expect("a set of one song");
    for kind in GENERATOR_REGISTRY {
        let answers = vec![Answer::Word(kind.name)];
        let outcome =
            apply(&mut set, &ADD_GENERATOR, Target::Song, answers).expect("a generator added");
        let Some(FocusAfter::NewRow(name)) = outcome.focus_after else {
            panic!("{} opens the new generator's row", kind.name);
        };
        assert!(set.item(kind.section, &name).is_some(), "{} is added as {name}", kind.name);
    }
}

#[test]
fn a_second_generator_of_a_kind_takes_the_next_free_name_and_a_new_arp_plays_up() {
    let mut set = one_song_set().expect("a set of one song");
    let answers = || vec![Answer::Word(generators::ARP)];
    apply(&mut set, &ADD_GENERATOR, Target::Song, answers()).expect("the first added");
    let outcome =
        apply(&mut set, &ADD_GENERATOR, Target::Song, answers()).expect("the second added");
    assert_eq!(outcome.focus_after, Some(FocusAfter::NewRow(SECOND_ARP.to_string())));
    let Some(Item::Generator(added)) = set.item(generators::ARPS, FIRST_ARP) else {
        panic!("the first arp is added");
    };
    assert_eq!(added.get(&arp::ORDER), ArpOrder::Up);
}

#[test]
fn a_generator_whose_name_its_kind_holds_is_refused() {
    let mut set = one_song_set().expect("a set of one song");
    let kind = GENERATOR_REGISTRY.iter().find(|kind| kind.section == generators::ARPS);
    let kind = kind.expect("the arp's kind");
    set.add_generator(kind, FIRST_ARP).expect("the first arp");
    assert!(set.add_generator(kind, FIRST_ARP).is_err());
    assert!(set.add_generator(kind, &FIRST_ARP.to_uppercase()).is_err());
}

#[test]
fn export_offers_each_kind_by_its_label_and_asks_the_program_for_the_one_chosen() {
    let mut set = one_song_set().expect("a set of one song");
    let asked = first_prompt(&set, &EXPORT, Target::Exports(OFFERS.to_vec())).expect("not refused");
    let Some(Prompt::Choose(choice)) = asked else {
        panic!("Export asks for a kind");
    };
    let labels: Vec<String> = choice.rows.iter().map(|row| row.cells.concat()).collect();
    assert_eq!(labels, OFFERS.map(|offer| offer.label));
    let chosen = vec![choice.rows[1].answer.clone()];
    let outcome =
        apply(&mut set, &EXPORT, Target::Exports(OFFERS.to_vec()), chosen).expect("a kind chosen");
    assert_eq!(outcome.request, Some(ProgramRequest::Export(OFFERS[1].key)));
}

#[test]
fn export_asks_nothing_of_a_target_that_is_not_the_kinds_offered() {
    let set = one_song_set().expect("a set of one song");
    assert_eq!(first_prompt(&set, &EXPORT, Target::Song), Ok(None));
}
