// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a set file refuses as it opens: each small set in `data/refused/` that is named here holds one thing the file
//! format does not allow, and opening it fails with the message saying what.

use llamatron_model::file::constants::file_format::TrackWords;
use llamatron_model::objects::generators::constants::generators::MUSICIAN;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_tests::set_text;

/// Each refused set, and the message its refusal holds.
fn refusals() -> Vec<(&'static str, String)> {
    let fills = [(fill::KIND, MUSICIAN.into()), (fill::NAME, TrackWords::INSTRUMENT.into())];
    let no_instrument = named(errors::ERR_GENERATOR_HAS_NO_SETTING, &fills);
    vec![
        ("groove_named_as_a_factory_groove.yml", "(swing 54)".to_string()),
        ("musician_with_an_instrument.yml", no_instrument.clone()),
        ("track_musician_with_an_instrument.yml", no_instrument),
    ]
}

/// The text of a refused set.
fn refused(file: &str) -> String {
    set_text(&format!("refused/{file}"))
}

/// Every refused set fails to open, saying why.
#[test]
fn each_refused_set_says_why_it_does_not_open() {
    let mut wrong = Vec::new();
    for (file, message) in refusals() {
        match Setlist::read_text(&refused(file)) {
            Ok(_) => wrong.push(format!("{file} opened")),
            Err(problem) if !problem.message.contains(&message) => {
                wrong.push(format!("{file}: {}", problem.message));
            }
            Err(_) => {}
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}
