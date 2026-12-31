// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in sound built as data, never written as text, the rows a part's object shows, and the names a route of the
//! Mod Matrix goes by.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{ObjectRow, SavedObjectAccess};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::constants::part_values;
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::matrix::{Destination, Source};
use llamatron_synthesis::synth::oscillators::speech::SpokenLine;
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::constants::SAID_LINE;
use crate::played_instrument::PlayedInstrument;

/// What the backend compiles an instrument from, its notes saying the test's line of Words where a speech synth plays
/// them.
pub fn sent_spec(instrument: &PlayedInstrument) -> Data {
    instrument.spec(&[SAID_LINE])
}

/// The place of SAID_LINE, the first line of a sent spec, in a bar longer than any line a test says, so that it is said
/// at its own pace.
pub const SAID_LINE_PLACE: Option<SpokenLine> =
    Some(SpokenLine { line: 0, seconds: ROOMY_BAR_SECONDS });
/// A bar longer than any line the tests say, in seconds.
const ROOMY_BAR_SECONDS: f64 = 60.0;

/// A map of settings, built as data.
pub fn settings(pairs: &[(&str, Data)]) -> Data {
    Data::map_of(pairs.to_vec())
}

/// A list of settings maps, built as data.
pub fn list(items: Vec<Data>) -> Data {
    Data::List(items)
}

/// The rows an object's page shows for a part's data, as it stands, every column's one after another.
pub fn shown_rows(editor: &SavedObjectAccess, data: &Data) -> Vec<ObjectRow> {
    (editor.columns)(data, &Data::Null).into_iter().flat_map(|column| column.rows).collect()
}

/// The values a row is moved to: each of its choices, the ends of its range, or a switch each way.
pub fn moved(facts: &ResolvedRow) -> Vec<PlainValue> {
    if let Some(choices) = &facts.choices {
        return choices.iter().map(|choice| choice.value.clone()).collect();
    }
    if let Some((lowest, highest)) = facts.range {
        return vec![PlainValue::Whole(lowest), PlainValue::Whole(highest)];
    }
    match facts.effective {
        PlainValue::Flag(_) => vec![PlainValue::Flag(false), PlainValue::Flag(true)],
        _ => Vec::new(),
    }
}

/// Whether a setting of a type's object shows only with the part's Circuit set to Modded.
pub fn modded_only(editor: &SavedObjectAccess, kind: &str, name: &str) -> bool {
    let shows = |pairs: &[(&str, Data)]| {
        shown_rows(editor, &settings(pairs)).iter().any(|row| row.facts.setting == Some(name))
    };
    let typed = (spec::TYPE, Data::text(kind));
    let modded = (part_values::CIRCUIT, Data::text(part_values::MODDED));
    !shows(std::slice::from_ref(&typed)) && shows(&[typed, modded])
}

/// The word a route names a source by, as the parts offer it.
pub fn source_word(reads: Source) -> &'static str {
    let offer = offered().sources.iter().find(|offer| offer.what == reads);
    &offer.expect("a source the parts offer").word
}

/// The word a route names a destination by, as the parts offer it.
pub fn destination_word(moves: Destination) -> &'static str {
    let offer = offered().destinations.iter().find(|offer| offer.what == moves);
    &offer.expect("a destination the parts offer").word
}

/// The names a picker of a sound's route offers, the route as given.
pub fn picked(sound: &Data, route: &Data, end: SettingId) -> Vec<String> {
    let sound = SynthSound::from_data(sound);
    let row = MatrixRoute::row(end).expect("a route's Source, Via and Moves");
    let choices =
        row.allowed().choices(&MatrixRoute::of_item(route), &MatrixRoute::context(&sound));
    choices.into_iter().map(|choice| choice.label).collect()
}
