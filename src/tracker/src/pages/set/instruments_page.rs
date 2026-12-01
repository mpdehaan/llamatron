// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Instruments page: each instrument, what it
//! plays through, its file_format::InstrumentKind::MIDI channel and how often the set uses it.

use llamatron_backend::parts::synth::oscillators;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::{Instrument, Item};
use llamatron_model::schema::tables::defaults::DEFAULT_CHANNEL;
use llamatron_model::schema::tables::file_format::{InstrumentSetting, Section, INSTRUMENT_ROLES};
use llamatron_names::{file_format, fill, spec};
use llamatron_strings::{labels, marks, named, synths};

use crate::dialogs::Answer;
use crate::dialogs::ChoiceDialog;
use crate::keybindings::{InstrumentsPage as Keys, KeyClass};
use crate::pages::field_page::FieldPage;
use crate::pages::list_page::{on_a_thing, Listing, NamedWords, Row, RowOffer};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::Identity;
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 4] = [
    TableColumn {
        heading: labels::Column::SELECT_INSTRUMENT,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::DEVICE,
        width: Some(36),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::CHANNEL,
        width: Some(3),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::USED,
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
];

/// What an instrument is: off, a file_format::InstrumentKind::MIDI device and channel, or a sound llamatron makes; a file that leaves it out means file_format::InstrumentKind::MIDI.
fn kind_of(instrument: &Instrument) -> &str {
    instrument
        .get_written(InstrumentSetting::KIND)
        .and_then(Data::as_str)
        .unwrap_or(file_format::InstrumentKind::MIDI)
}

/// What an instrument plays through: its synth, nothing, or its file_format::InstrumentKind::MIDI device.
pub fn plays_through(instrument: &Instrument) -> String {
    match kind_of(instrument) {
        file_format::TrackSetting::BUILT_IN => {
            // The synth as its oscillators are now, by their type's own name, not the ready-made sound it began as.
            let kind = Sound::of(instrument).part_type(spec::OSCILLATORS);
            let shown = oscillators::oscillator(&kind).map_or("", |part| part.shown_name);
            named(synths::MSG_BUILT_IN_SHOWN, &[(fill::ENGINE, shown.into())])
        }
        file_format::InstrumentKind::OFF => synths::MSG_INSTRUMENT_OFF_SHOWN.to_string(),
        _ => instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str)
            .unwrap_or(marks::MSG_NONE_SHOWN)
            .to_string(),
    }
}

fn channel_shown(instrument: &Instrument) -> String {
    if kind_of(instrument) != file_format::InstrumentKind::MIDI {
        return synths::MSG_NO_CHANNEL_SHOWN.to_string();
    }
    let channel = instrument
        .get_written(InstrumentSetting::CHANNEL)
        .and_then(Data::as_i64)
        .unwrap_or(DEFAULT_CHANNEL);
    channel.to_string()
}

pub struct InstrumentsPage;

impl Identity for InstrumentsPage {
    fn name(&self) -> &'static str {
        "InstrumentsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::INSTRUMENTS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }
}

impl Listing for InstrumentsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.get_setlist();
        let mut rows = Vec::new();
        for (name, item) in setlist.items(Section::INSTRUMENTS) {
            let Item::Instrument(instrument) = item else {
                continue;
            };
            let uses = uses_of(setlist, Section::INSTRUMENTS, name).len();
            rows.push((
                name.clone(),
                vec![
                    name.clone(),
                    plays_through(instrument),
                    channel_shown(instrument),
                    uses.to_string(),
                ],
            ));
        }
        rows
    }

    /// ENTER opens the instrument's page; adding asks its role, then makes it, off, and opens its page.
    fn named(&self) -> Option<NamedWords> {
        Some(NamedWords {
            section: Section::INSTRUMENTS,
            rename_prompt: llamatron_strings::messages::MSG_RENAME_INSTRUMENT_PROMPT,
            what: llamatron_strings::legends::MSG_INSTRUMENT_WHAT,
        })
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        ask_new_instrument(app);
        None
    }
}

/// Ask which role a new instrument plays, then make it and open it.
fn ask_new_instrument(app: &mut App) {
    let options = INSTRUMENT_ROLES
        .iter()
        .map(|role| named_in(labels::MSG_ROLE_NAMES, role))
        .collect();
    let then = Box::new(|app: &mut App, answer: &Answer| {
        if let Answer::Chosen(place) = answer {
            add_instrument(app, INSTRUMENT_ROLES[*place]);
        }
    });
    let mut dialog = ChoiceDialog::new(
        llamatron_strings::messages::MSG_NEW_INSTRUMENT_TITLE,
        options,
        0,
    );
    dialog.then = Some(then);
    app.show_dialog(Box::new(dialog));
}

/// Make an instrument of a role, switched off and named as new instruments are, and open it.
fn add_instrument(app: &mut App, role: &str) {
    let setlist = app.document.get_setlist();
    let taken: Vec<String> = setlist
        .items(Section::INSTRUMENTS)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    let word = llamatron_strings::names::MSG_NEW_INSTRUMENT_WORD;
    let name = llamatron_model::objects::naming::new_name(word, &taken);
    let data = Data::map_of(vec![
        (
            InstrumentSetting::KIND,
            Data::text(file_format::InstrumentKind::OFF),
        ),
        (InstrumentSetting::ROLE, Data::text(role)),
    ]);
    let Ok(instrument) = Instrument::from_data(&data) else {
        return;
    };
    app.document.change_set(|setlist| {
        setlist.add_item(Section::INSTRUMENTS, &name, Item::Instrument(instrument));
    });
    open_instrument(app, &name);
}

/// Open an instrument's page.
fn open_instrument(app: &mut App, name: &str) {
    let page = InstrumentEditor {
        name: name.to_string(),
    };
    app.show_page(Box::new(FieldPage::new(page)));
}

/// The Instruments page's own key: ENTER opens the instrument under the cursor.
static OFFERS: &[RowOffer<InstrumentsPage>] = &[RowOffer {
    binding: &Keys::EDIT,
    on: on_a_thing,
    act: InstrumentsPage::edit,
}];

impl InstrumentsPage {
    /// ENTER: the instrument under the cursor opened.
    fn edit(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_instrument(app, row?);
        None
    }
}
