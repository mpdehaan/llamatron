// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order of the choices in every list a page's fields open: those with an order of their own in it, from the least
//! to the most, the shortest to the longest or the lowest to the highest, and names by name.

use std::collections::BTreeSet;

use llamatron_document::testing::fixtures::{arena_rock, wizard_song};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_song_writing::choices::WizardChoices;

use super::part_types::visit_every_part;
use crate::testing::constants::WIZARD_SEED;
use crate::testing::live_pages::{live_addresses, open_page, with_every_generator};
use crate::testing::{choices_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::new_song_address;
use crate::window::UiWindow;

/// The choices of the lists that have an order of their own, each as a list that has them all shows them.
const NATURAL_ORDERS: &[&str] = &[
    "none, low, medium, high",
    "low, medium, high, audio",
    "low, medium, high, very high",
    "none, some, often, plays in the gaps",
    "sparse, light, as written, busy, very busy",
    "low, as written, high",
    "short, as written, held",
    "whole, softer, thinned, head only, muted, hits",
    "none, quick, deep",
    "none, a little, a lot",
    "choppy, as written, flowing",
    "off, light, deep",
    "mono, half, wide",
    "soft, warm, hard, fold, wrap",
    "-1 oct, +5th, +1 oct, +2 oct",
    "asap, next bar, clip restart",
];
/// Lists of names with no order of their own, by name after the one that turns the thing off, where they have one.
const NAME_ORDERS: &[&str] = &[
    "off, pulse, saw, sine, square, triangle",
    "none, backbeat, downbeat, offbeats",
    "leave, double stop, octave, power chord, scale chord, third above",
    "dadgad, drop c, drop c sharp, drop d, half step down, open d, open e, open g, standard, whole step down",
];
/// What is between two choices of an order.
const CHOICE_JOIN: &str = ", ";
/// What is between a choice's name and the name of the level its value comes from.
const SOURCE_OPENING: &str = " (from ";

/// What is found of the orders of the lists read.
#[derive(Default)]
struct UiListOrders {
    /// The orders a list has shown.
    met: BTreeSet<&'static str>,
    /// Each list that has every choice of an order and shows them in another, after where it was shown.
    wrong: BTreeSet<String>,
}

impl UiListOrders {
    /// Read the lists of the tab shown.
    fn read(&mut self, reader: &UiDescriptionReader, place: &str) {
        for field in reader.details().into_iter().flat_map(|page| page.fields()) {
            let names: Vec<String> = choices_of(field).iter().map(|name| name_of(name)).collect();
            let orders = NATURAL_ORDERS.iter().chain(NAME_ORDERS);
            let shown = orders.filter_map(|order| Some((*order, is_listed_in(order, &names)?)));
            let (in_order, out_of_order): (Vec<_>, Vec<_>) = shown.partition(|(_, is_in)| *is_in);
            let wrong = out_of_order.iter().map(|_| format!("{place}, {}: {names:?}", field.label));
            self.wrong.extend(wrong);
            self.met.extend(in_order.iter().chain(&out_of_order).map(|(order, _)| *order));
        }
    }

    /// Read the lists of each tab of the page shown, and of each item a tab lists.
    fn read_every_tab(&mut self, reader: &mut UiDescriptionReader, place: &str) {
        self.read(reader, place);
        for title in reader.tab_titles() {
            assert!(reader.click(&title, UiClickCount::Single), "{place} shows {title}");
            self.read(reader, &format!("{place} {title}"));
            for item in reader.tab_items() {
                assert!(reader.click_tab_item(&item), "{title} lists {item}");
                self.read(reader, &format!("{place} {title} {item}"));
            }
        }
    }
}

/// Whether a list shows the choices of an order in it; none where the list does not have them all.
fn is_listed_in(order: &str, names: &[String]) -> Option<bool> {
    let place_of = |word: &str| names.iter().position(|name| name == word);
    let places: Option<Vec<usize>> = order.split(CHOICE_JOIN).map(place_of).collect();
    Some(places?.is_sorted())
}

/// A choice's name in small letters, without the level its value comes from.
fn name_of(choice: &str) -> String {
    choice.split(SOURCE_OPENING).next().unwrap_or_default().to_lowercase()
}

#[test]
fn every_list_shows_its_choices_in_their_own_order_or_by_name() {
    let mut orders = UiListOrders::default();
    visit_every_part(&mut |reader, place| orders.read(reader, place));
    let song = with_every_generator(wizard_song(arena_rock(), WIZARD_SEED));
    let new_song = new_song_address(WizardChoices::new(arena_rock(), WIZARD_SEED));
    let addresses: Vec<PageAddress> = live_addresses(&song).into_iter().chain([new_song]).collect();
    let mut window = UiWindow::new(SetSession::new(song));
    for address in addresses {
        open_page(&mut window, &address);
        let mut reader = UiDescriptionReader::of(window);
        orders.read_every_tab(&mut reader, &format!("{address:?}"));
        window = reader.into_window();
    }
    assert!(orders.wrong.is_empty(), "{:#?}", orders.wrong);
    let every = NATURAL_ORDERS.iter().chain(NAME_ORDERS);
    let unmet: Vec<_> = every.filter(|order| !orders.met.contains(**order)).collect();
    assert!(unmet.is_empty(), "no list shows these: {unmet:?}");
}
