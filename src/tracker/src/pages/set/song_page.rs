// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Song page: the current song's settings, its name, tempo,
//! time signature, entry size, scale, groove, style, how soon an edit is heard, the instrument a pattern is heard through
//! and its visualizer, then the Export button.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::defaults;
use llamatron_model::schema::tables::file_format::{
    Section, SongSetting, LIVE_RESPONSIVENESSES, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES,
    VISUALIZER_NAMES,
};
use llamatron_model::schema::tables::genres::{GENRES, SUBGENRES, VARIANTS};
use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use llamatron_names::characters;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::forms::handlers::Change;
use crate::forms::nodes::{ChoiceField, Edit, Field, NumberField};
use crate::keybindings::{KeyClass, SongPage as Keys};
use crate::pages::field_page::{Form, Node};
use crate::pages::set::grooves_page::groove_names;
use crate::settings::{mode_name, named_in, number_text, song_text, sorted_names};
use crate::ui::app::App;
use crate::ui::page::{Duration, Identity};
use crate::ui::themes::{self, Color};

const NAME: usize = 0;
const TEMPO: usize = 1;
const TIME_SIGNATURE: usize = 2;
const ENTRY_SIZE: usize = 3;
const SCALE: usize = 4;
const GROOVE: usize = 5;
const GENRE: usize = 6;
const SUBGENRE: usize = 7;
const VARIANT: usize = 8;
const LIVE_RESPONSE: usize = 9;
const PREVIEW: usize = 10;
const VISUALIZER: usize = 11;
const EXPORT: usize = 12;

pub struct SongPage;

/// A field for the song's genre, subgenre or variant: one of the choices, or (none).
fn style_field(id: usize, label: &str, choices: &[&str], current: Option<String>) -> Field {
    let mut offered = vec![marks::MSG_NONE_SHOWN.to_string()];
    offered.extend(choices.iter().map(|choice| choice.to_string()));
    let current = current.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    Field::choice(ChoiceField {
        id,
        label,
        choices: offered,
        current: &current,
        ..ChoiceField::default()
    })
    .with_clear(marks::MSG_NONE_SHOWN)
    .on_change(move |app, change| change_style(app, id, change))
    .on_clear(move |app| write_style(app, id, None))
}

impl Identity for SongPage {
    fn name(&self) -> &'static str {
        "SongPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        vec![
            labels::Crumb::SONGS.to_string(),
            app.document.get_current_song_name().to_string(),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::SONGS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, app.document.get_current_song_name().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }

    fn duration(&self, app: &App) -> Duration {
        let document = &app.document;
        Duration::Seconds(
            crate::music::lengths::Lengths::of(document.get_setlist(), document.song())
                .song_seconds(),
        )
    }
}

impl Form for SongPage {
    /// ENTER on the Name field and F2 ask for a new name for the current song, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        let song = app.document.get_current_song_name().to_string();
        ask_rename(app, Section::SONGS, &song, messages::MSG_RENAME_SONG_PROMPT);
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let song = app.document.song();
        let entry_size = song_text(song, SongSetting::ENTRY_SIZE)
            .unwrap_or_else(|| marks::MSG_ONE_STEP_SHOWN.to_string());
        let scale = song
            .get_scale_name()
            .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
        let groove = song_text(song, SongSetting::GROOVE)
            .unwrap_or_else(|| defaults::DEFAULT_GROOVE.to_string());
        let genre = song_text(song, SongSetting::GENRE);
        let subgenre = song_text(song, SongSetting::SUBGENRE);
        let (subgenres, variants) = style_choices(genre.as_deref(), subgenre.as_deref());
        let preview = song_text(song, SongSetting::PREVIEW_INSTRUMENT)
            .unwrap_or_else(|| labels::MSG_PREVIEW_INSTRUMENT_UNSET.to_string());
        let fields = vec![
            Field::name(NAME, app.document.get_current_song_name()),
            tempo_field(song),
            Field::custom(
                TIME_SIGNATURE,
                labels::MSG_TIME_SIGNATURE_LABEL,
                &song.get_time_signature().to_text(),
            )
            .with_adjust()
            .with_enter(legends::What::EDIT)
            .on_change(change_time_signature)
            .on_open(ask_time_signature),
            Field::custom(ENTRY_SIZE, labels::MSG_ENTRY_SIZE_LABEL, &entry_size)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .with_clear(marks::MSG_ONE_STEP_SHOWN)
                .on_change(change_entry_size)
                .on_open(ask_entry_size)
                .on_clear(|app| write_song(app, SongSetting::ENTRY_SIZE, None)),
            Field::custom(SCALE, labels::MSG_SCALE_LABEL, &scale)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .with_clear(marks::MSG_NONE_SHOWN)
                .on_change(change_scale)
                .on_open(ask_scale)
                .on_clear(|app| write_song(app, SongSetting::SCALE, None)),
            Field::custom(GROOVE, labels::MSG_GROOVE_LABEL, &groove)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .on_change(change_groove)
                .on_open(ask_groove),
            style_field(GENRE, labels::MSG_GENRE_LABEL, GENRES, genre.clone()),
            style_field(
                SUBGENRE,
                labels::MSG_SUBGENRE_LABEL,
                subgenres,
                subgenre.clone(),
            ),
            style_field(
                VARIANT,
                labels::MSG_VARIANT_LABEL,
                variants,
                song_text(song, SongSetting::VARIANT),
            ),
            response_field(song),
            Field::custom(PREVIEW, labels::MSG_PREVIEW_INSTRUMENT_LABEL, &preview)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .with_clear(labels::MSG_PREVIEW_INSTRUMENT_UNSET)
                .on_change(change_preview)
                .on_open(ask_preview)
                .on_clear(|app| write_song(app, SongSetting::PREVIEW_INSTRUMENT, None)),
            visualizer_field(song),
            // The button does what its key, Ctrl+X, does everywhere: export the current song, the one the page edits.
            Field::button(
                EXPORT,
                labels::PageName::EXPORT,
                Keys::EXPORT.name,
                Keys::EXPORT.what,
            )
            .on_press(crate::playback::exporting::export),
        ];
        fields
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect()
    }
}

/// The song's Tempo, in beats a minute.
fn tempo_field(song: &Song) -> Field {
    let tempo = number_text(&song.get_tempo());
    let tempo_number = tempo
        .split(characters::DECIMAL_POINT)
        .next()
        .and_then(|whole| whole.parse().ok());
    Field::number(NumberField {
        id: TEMPO,
        label: labels::MSG_TEMPO_LABEL,
        number: tempo_number,
        lowest: Some(MIN_TEMPO),
        highest: Some(MAX_TEMPO),
        shown: Some(named(
            marks::MSG_TEMPO_SHOWN,
            &[(fill::TEMPO, tempo.as_str().into())],
        )),
        ..NumberField::default()
    })
    .on_change(change_tempo)
}

/// The subgenres a genre offers and the variants a subgenre offers, none for a style not chosen.
fn style_choices(
    genre: Option<&str>,
    subgenre: Option<&str>,
) -> (&'static [&'static str], &'static [&'static str]) {
    let subgenres: &[&str] = genre
        .and_then(|genre| SUBGENRES.iter().find(|(found, _)| *found == genre))
        .map_or(&[], |(_, found)| found);
    let variants: &[&str] = VARIANTS
        .iter()
        .find(|(found, _)| Some(*found) == genre)
        .and_then(|(_, by_subgenre)| {
            by_subgenre
                .iter()
                .find(|(found, _)| Some(*found) == subgenre)
        })
        .map_or(&[], |(_, found)| found);
    (subgenres, variants)
}

/// How soon an edit is heard while the song plays, each choice shown by its name.
fn response_field(song: &Song) -> Field {
    let response = song_text(song, SongSetting::LIVE_RESPONSIVENESS)
        .unwrap_or_else(|| defaults::DEFAULT_LIVE_RESPONSIVENESS.to_string());
    let response_names = LIVE_RESPONSIVENESSES
        .iter()
        .map(|choice| named_in(labels::MSG_LIVE_RESPONSIVENESS_NAMES, choice))
        .collect();
    Field::choice(ChoiceField {
        id: LIVE_RESPONSE,
        label: labels::MSG_LIVE_RESPONSIVENESS_LABEL,
        choices: LIVE_RESPONSIVENESSES
            .iter()
            .map(|each| each.to_string())
            .collect(),
        current: &response,
        shown: Some(named_in(labels::MSG_LIVE_RESPONSIVENESS_NAMES, &response)),
    })
    .with_names(response_names)
    .on_change(change_response)
}

/// The song's visualizer, the set's first, each mode shown by its name.
fn visualizer_field(song: &Song) -> Field {
    let visualizer = song_text(song, SongSetting::VISUALIZER);
    let first = labels::MSG_SETS_VISUALIZER_CHOICE;
    let mut choices = vec![first.to_string()];
    choices.extend(VISUALIZER_NAMES.iter().map(|name| name.to_string()));
    let mut names = vec![first.to_string()];
    names.extend(VISUALIZER_NAMES.iter().map(|name| mode_name(name)));
    let shown = visualizer.as_deref().map_or(first.to_string(), mode_name);
    Field::choice(ChoiceField {
        id: VISUALIZER,
        label: labels::MSG_VISUALIZER_LABEL,
        choices,
        current: visualizer.as_deref().unwrap_or(first),
        shown: Some(shown),
    })
    .with_names(names)
    .on_change(change_visualizer)
}

/// Write one setting of the current song, or take it out of the file with None.
fn write_song(app: &mut App, setting: &'static str, value: Option<Data>) {
    let name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&name) {
            song.set_written(setting, value);
        }
    });
}

/// The names of a section's items, sorted as a picker lists them.
fn item_names(app: &App, section: &str) -> Vec<String> {
    let names: Vec<String> = app
        .document
        .get_setlist()
        .items(section)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    sorted_names(&names)
}

/// A step along a list of choices from the current one, stopping at both ends.
fn along(values: &[Option<String>], current: &Option<String>, offset: i64) -> Option<String> {
    let place = values
        .iter()
        .position(|value| value == current)
        .unwrap_or(0) as i64;
    values[(place + offset).clamp(0, values.len() as i64 - 1) as usize].clone()
}

/// A list of choices with None first, for a setting that may be left out.
fn none_first(names: Vec<String>) -> Vec<Option<String>> {
    let mut values = vec![None];
    values.extend(names.into_iter().map(Some));
    values
}

/// Ask a choice: the options shown, the values they write, and the current value, which the picker opens on.
fn ask_choice(
    app: &mut App,
    title: &str,
    options: Vec<String>,
    choices: Vec<String>,
    current: &str,
) {
    let place = choices
        .iter()
        .position(|choice| choice == current)
        .unwrap_or(0);
    app.asking = Some(Edit::AskChoice {
        title: title.to_string(),
        options,
        current: place,
        choices,
    });
}

/// The time signatures `[` and `]` step through.
fn time_signature_choices() -> Vec<Option<String>> {
    TIME_SIGNATURE_CHOICES
        .iter()
        .map(|choice| Some(choice.to_string()))
        .collect()
}

/// The entry sizes a song may have, in the order its picker lists them.
fn entry_sizes() -> Vec<String> {
    STEP_SIZE_CHOICES
        .iter()
        .map(|choice| choice.to_string())
        .collect()
}

/// A choice that may be left out: the empty choice, which the picker shows by the field's word for nothing, leaves it
/// out.
fn unless_empty(chosen: String) -> Option<String> {
    (!chosen.is_empty()).then_some(chosen)
}

/// The Tempo typed or stepped.
fn change_tempo(app: &mut App, change: &Change) {
    if let Change::Number(tempo) = change {
        write_song(app, SongSetting::TEMPO, Some(Data::whole(*tempo)));
    }
}

/// The Time Signature stepped along the usual ones, from the default where the song's is none of them, or typed.
fn change_time_signature(app: &mut App, change: &Change) {
    match change {
        Change::Stepped(offset) => {
            let choices = time_signature_choices();
            let mut current = Some(app.document.song().get_time_signature().to_text());
            if !choices.contains(&current) {
                current = Some(defaults::DEFAULT_TIME_SIGNATURE.to_string());
            }
            let stepped = along(&choices, &current, *offset);
            write_song(app, SongSetting::TIME_SIGNATURE, stepped.map(Data::Text));
        }
        Change::Typed(text) => write_typed_time_signature(app, text),
        Change::Number(_) | Change::Chosen(_) => {}
    }
}

/// ENTER on the Time Signature: the song's typed anew.
fn ask_time_signature(app: &mut App) {
    let current = app.document.song().get_time_signature().to_text();
    app.asking = Some(Edit::AskText {
        title: messages::MSG_SONG_TIME_SIGNATURE_PROMPT.to_string(),
        value: current,
    });
}

/// A typed time signature written, or refused with what it must be where it is none.
fn write_typed_time_signature(app: &mut App, text: &str) {
    use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
    let text = text.trim().to_string();
    if llamatron_model::values::time_signature::TimeSignature::from_text(&text).is_ok() {
        write_song(app, SongSetting::TIME_SIGNATURE, Some(Data::Text(text)));
        return;
    }
    let words = [
        (fill::TEXT, text.as_str().into()),
        (fill::LOWEST, MIN_BEATS.into()),
        (fill::HIGHEST, MAX_BEATS.into()),
        (fill::UNITS, UNITS_LISTED.into()),
    ];
    app.refuse(&named(
        llamatron_strings::errors::ERR_TYPED_NOT_A_TIME_SIGNATURE,
        &words,
    ));
}

/// The Entry Size stepped along the sizes, one step first, or chosen.
fn change_entry_size(app: &mut App, change: &Change) {
    let size = match change {
        Change::Stepped(offset) => {
            let current = song_text(app.document.song(), SongSetting::ENTRY_SIZE);
            along(&none_first(entry_sizes()), &current, *offset)
        }
        Change::Chosen(chosen) => unless_empty(chosen.clone()),
        Change::Number(_) | Change::Typed(_) => return,
    };
    write_song(app, SongSetting::ENTRY_SIZE, size.map(Data::Text));
}

/// ENTER on the Entry Size: a picker of the sizes, one step first.
fn ask_entry_size(app: &mut App) {
    let sizes = entry_sizes();
    let mut options = vec![marks::MSG_ONE_STEP_SHOWN.to_string()];
    options.extend(sizes.iter().cloned());
    let mut choices = vec![String::new()];
    choices.extend(sizes);
    let current = song_text(app.document.song(), SongSetting::ENTRY_SIZE).unwrap_or_default();
    ask_choice(
        app,
        labels::MSG_ENTRY_SIZE_LABEL,
        options,
        choices,
        &current,
    );
}

/// The Scale stepped along the set's scales, none first, or chosen.
fn change_scale(app: &mut App, change: &Change) {
    let scale = match change {
        Change::Stepped(offset) => {
            let names = none_first(item_names(app, Section::SCALES));
            along(&names, &app.document.song().get_scale_name(), *offset)
        }
        Change::Chosen(chosen) => Some(chosen.clone()),
        Change::Number(_) | Change::Typed(_) => return,
    };
    write_song(app, SongSetting::SCALE, scale.map(Data::Text));
}

/// ENTER on the Scale: a picker of the set's scales, refused where the set has none.
fn ask_scale(app: &mut App) {
    let names = item_names(app, Section::SCALES);
    if names.is_empty() {
        app.refuse(llamatron_strings::errors::ERR_ADD_A_SCALE_FIRST);
        return;
    }
    let current = app.document.song().get_scale_name().unwrap_or_default();
    ask_choice(
        app,
        messages::MSG_SONG_SCALE_TITLE,
        names.clone(),
        names,
        &current,
    );
}

/// The song's groove, the default where it names none.
fn current_groove(app: &App) -> String {
    song_text(app.document.song(), SongSetting::GROOVE)
        .unwrap_or_else(|| defaults::DEFAULT_GROOVE.to_string())
}

/// The Groove stepped along the grooves, or chosen.
fn change_groove(app: &mut App, change: &Change) {
    let groove = match change {
        Change::Stepped(offset) => {
            let names = sorted_names(&groove_names(app));
            crate::forms::nodes::stepped(&names, &current_groove(app), *offset)
        }
        Change::Chosen(chosen) => chosen.clone(),
        Change::Number(_) | Change::Typed(_) => return,
    };
    write_song(app, SongSetting::GROOVE, Some(Data::Text(groove)));
}

/// ENTER on the Groove: a picker of the grooves.
fn ask_groove(app: &mut App) {
    let names = sorted_names(&groove_names(app));
    let current = current_groove(app);
    ask_choice(
        app,
        messages::MSG_SONG_GROOVE_TITLE,
        names.clone(),
        names,
        &current,
    );
}

/// The Preview Instrument stepped along the set's instruments, none first, or chosen.
fn change_preview(app: &mut App, change: &Change) {
    let instrument = match change {
        Change::Stepped(offset) => {
            let names = none_first(item_names(app, Section::INSTRUMENTS));
            let current = song_text(app.document.song(), SongSetting::PREVIEW_INSTRUMENT);
            along(&names, &current, *offset)
        }
        Change::Chosen(chosen) => unless_empty(chosen.clone()),
        Change::Number(_) | Change::Typed(_) => return,
    };
    write_song(
        app,
        SongSetting::PREVIEW_INSTRUMENT,
        instrument.map(Data::Text),
    );
}

/// ENTER on the Preview Instrument: a picker of the set's instruments, none first.
fn ask_preview(app: &mut App) {
    let names = item_names(app, Section::INSTRUMENTS);
    let mut options = vec![labels::MSG_PREVIEW_INSTRUMENT_UNSET.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![String::new()];
    choices.extend(names);
    let current =
        song_text(app.document.song(), SongSetting::PREVIEW_INSTRUMENT).unwrap_or_default();
    ask_choice(
        app,
        messages::MSG_PREVIEW_INSTRUMENT_TITLE,
        options,
        choices,
        &current,
    );
}

/// How soon an edit is heard, chosen.
fn change_response(app: &mut App, change: &Change) {
    if let Change::Chosen(chosen) = change {
        write_song(
            app,
            SongSetting::LIVE_RESPONSIVENESS,
            Some(Data::Text(chosen.clone())),
        );
    }
}

/// The Visualizer chosen, the set's choice leaving it out.
fn change_visualizer(app: &mut App, change: &Change) {
    let Change::Chosen(chosen) = change else {
        return;
    };
    let value =
        (chosen != labels::MSG_SETS_VISUALIZER_CHOICE).then_some(Data::Text(chosen.clone()));
    let visualizer = llamatron_model::objects::song::sensible_visualizer(value);
    write_song(app, SongSetting::VISUALIZER, visualizer);
}

/// The genre, subgenre or variant chosen, (none) leaving it out.
fn change_style(app: &mut App, id: usize, change: &Change) {
    if let Change::Chosen(chosen) = change {
        let chosen = (chosen != marks::MSG_NONE_SHOWN).then_some(Data::Text(chosen.clone()));
        write_style(app, id, chosen);
    }
}

/// Write the song's genre, subgenre or variant, the other two as they are, each kept only where it fits the ones
/// before it.
fn write_style(app: &mut App, id: usize, chosen: Option<Data>) {
    let song = app.document.song();
    let style = |name: &str| {
        song.get_written(name)
            .and_then(Data::as_str)
            .map(|text| Data::Text(text.to_string()))
    };
    let (mut genre, mut subgenre, mut variant) = (
        style(SongSetting::GENRE),
        style(SongSetting::SUBGENRE),
        style(SongSetting::VARIANT),
    );
    match id {
        GENRE => genre = chosen,
        SUBGENRE => subgenre = chosen,
        _ => variant = chosen,
    }
    let name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&name) {
            song.set_style(genre.as_ref(), subgenre.as_ref(), variant.as_ref());
        }
    });
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::FieldPage as FieldKeys;
    use crate::pages::field_page::FieldPage;
    use crate::testing::screen_reader::{move_cursor_to, Screen};
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// A song of two tracks, bass and lead, and one scene, never saved.
    const TWO_TRACK_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/two_track_set.yml");

    /// ENTER on the Song page's Export button starts the export as Ctrl+X does: a set never saved is asked to be saved
    /// first.
    #[test]
    fn enter_on_the_export_button_starts_the_export() {
        let setlist = Setlist::read_text(TWO_TRACK_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(FieldPage::new(SongPage)));
        tracker.settle();
        assert!(move_cursor_to(&mut tracker, &[labels::PageName::EXPORT]));
        tracker.press(first_key(&FieldKeys::ENTER));
        assert_eq!(
            Screen::of(&tracker).dialog_title().as_deref(),
            Some(messages::MSG_SAVE_BEFORE_EXPORT_TITLE)
        );
    }
}
