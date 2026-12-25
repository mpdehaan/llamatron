// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A built-in sound and its instrument built as data, never written as text, and the rows a part's object shows.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObjectAccess, VisibleRow};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::sound_spec::{synth_spec, SetGiven};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::constants::part_values;
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::{Destination, Source};
use llamatron_synthesis::synth::oscillators::speech::{SpeechCue, SpokenLine};

use crate::test_names::SAID_LINE;

/// Where the drums sound from, which a spec needs and these tests do not.
pub const DRUMS_FROM: i64 = 36;

/// The spec playback sends the backend for a built-in instrument, its drums sounding from DRUMS_FROM, its notes
/// saying the test's line of Words where a speech synth plays them.
pub fn sent_spec(instrument: &Instrument) -> Data {
    said_spec(instrument, &[SAID_LINE])
}

/// The line of Words every test's voice says (`test_names::SAID_LINE`), the first a sent spec holds, in a bar longer
/// than any line a test says, so that it is said at its own pace.
pub const SAID_LINE_PLACE: Option<SpokenLine> =
    Some(SpokenLine { line: 0, seconds: ROOMY_BAR_SECONDS });
/// A bar longer than any line the tests say, in seconds.
const ROOMY_BAR_SECONDS: f64 = 60.0;

/// The spec playback sends the backend for a built-in instrument in a set whose lines are those given.
pub fn said_spec(instrument: &Instrument, lines: &[&str]) -> Data {
    let words = lines.iter().map(|line| line.to_string()).collect();
    synth_spec(instrument, SetGiven { drums_from: DRUMS_FROM, words, effect_blocks: None })
        .expect("a test's drums sound from a MIDI note")
}

/// A map of settings, built as data.
pub fn settings(pairs: &[(&str, Data)]) -> Data {
    Data::map_of(pairs.to_vec())
}

/// A list of settings maps, built as data.
pub fn list(items: Vec<Data>) -> Data {
    Data::List(items)
}

/// A built-in instrument, made up for a test, playing a sound.
pub fn built_in(sound: Data) -> Instrument {
    let instrument = settings(&[
        (FileLayout::NAME, Data::text(crate::test_names::TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::BUILT_IN)),
        (InstrumentWords::SOUND, sound),
    ]);
    Instrument::from_data(&instrument).expect("the scenario's instrument is valid")
}

/// A built-in instrument playing Speech, its Words cued by each pass, or by each note, which its Note trigger says.
pub fn speech(cue: SpeechCue) -> Instrument {
    let oscillators = settings(&[
        (spec::TYPE, Data::text(spec::SPEECH)),
        (spec::NOTE_TRIGGER, Data::Bool(cue == SpeechCue::EachNote)),
    ]);
    built_in(settings(&[(spec::OSCILLATORS, oscillators)]))
}

/// The rows an object's page shows for a part's data, as it stands, every column's one after another.
pub fn shown_rows(editor: &SavedObjectAccess, data: &Data) -> Vec<VisibleRow> {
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
