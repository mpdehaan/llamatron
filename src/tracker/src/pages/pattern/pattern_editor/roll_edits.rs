// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's edits: what a key does to the note at the cursor, and the pickers of a step's chord, keyswitches
//! and entry size.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::file_format::{PatternSetting, Row};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, marks, messages, named};

use super::roll::Roll;
use super::PatternEditor;
use crate::dialogs::chord::QUALITY_LIST;
use crate::dialogs::keyswitch::KeyswitchDialog;
use crate::dialogs::{ChoiceDialog, Pick};
use crate::music::patterns::{self, scale_half_steps, scale_root, scales_of_pattern, value};
use crate::pages::pattern::whole_pattern;
use crate::ui::app::App;
use crate::ui::text::Text;

/// Whether a step switches keys: it sounds, and its Keyswitch row holds a slot.
pub(super) fn switches_keys(roll: &Roll<'_>, step: usize) -> bool {
    let holds_slot = value(roll.pattern, Row::KEYSWITCH, step)
        .is_some_and(|slots| !matches!(slots, Data::List(items) if items.is_empty()));
    holds_slot && patterns::has_sound(roll.pattern, step)
}

/// What a key of the roll works on: the step, the note under the cursor at its pitch, the note covering the step at any
/// pitch, the note the cursor's row writes, the step's length and the length a drawn note lasts.
pub(super) struct RollPlace {
    step: usize,
    here: Option<usize>,
    covering: Option<usize>,
    note: (Data, i64, Option<&'static str>),
    step_size: Rational,
    entry_size: Rational,
    grabs: bool,
}

/// A step's chord in words with a choice in place of the step's own, in the scale the pattern is known to play under; a
/// step that grabs its note has no degree of its own, so its chord has no name.
fn chord_in_words(
    app: &App,
    name: &str,
    step: usize,
    choice: &crate::dialogs::chord::ChordChoice,
) -> crate::music::chord_text::ChordInWords {
    let setlist = app.document.get_setlist();
    let pattern = setlist.get_pattern(name);
    let degree = pattern
        .and_then(|pattern| value(pattern, Row::DEGREE, step))
        .and_then(Data::as_whole);
    let accidental = pattern
        .and_then(|pattern| value(pattern, Row::ACCIDENTAL, step))
        .and_then(Data::as_str)
        .map(str::to_string);
    let known = known_scale(app, name).filter(|_| degree.is_some());
    crate::music::chord_text::ChordInWords {
        scale: known,
        degree: degree.unwrap_or(1) as i64,
        accidental,
        kind: choice.kind.clone(),
        symbol: choice.quality.clone(),
        tensions: choice.tensions.clone().unwrap_or_default(),
        own_degree: None,
        single_note: true,
        doubling: choice.doubling.clone(),
    }
}

/// The scale the pattern is known to play under, the first of its uses' scales, or None for a drum pattern or none.
fn known_scale(app: &App, name: &str) -> Option<crate::music::chord_text::ChordScale> {
    let setlist = app.document.get_setlist();
    if setlist.get_pattern(name).is_none_or(Pattern::is_drum) {
        return None;
    }
    let scale = scales_of_pattern(setlist, app.document.song(), name)
        .first()
        .cloned()?;
    let held = setlist.get_named_scale(&scale)?;
    crate::music::chord_text::ChordScale::new(
        &scale_root(setlist, &scale),
        held.get_kind().as_str()?,
    )
}

/// The lines of a keyboard showing a step's chord in the pattern's scale, for the Chord dialog: the scale's keys in an
/// outline's color and the chord's filled; None where the scale isn't known for certain.
fn step_keyboard(
    app: &App,
    name: &str,
    words: &crate::music::chord_text::ChordInWords,
    choice: &crate::dialogs::chord::ChordChoice,
) -> Option<Vec<Text>> {
    use crate::widgets::grids::keyboard::{chord_keys, Keyboard, KeyboardView};
    use crate::widgets::map::Map;
    use crate::widgets::Widget;
    let setlist = app.document.get_setlist();
    if setlist.get_pattern(name).is_none_or(Pattern::is_drum)
        || scales_of_pattern(setlist, app.document.song(), name).len() != 1
    {
        return None;
    }
    let names = words.note_names();
    if names.is_empty() {
        return None;
    }
    let scale = scales_of_pattern(setlist, app.document.song(), name)[0].clone();
    let inversion = choice
        .quality
        .as_ref()
        .and(choice.inversion)
        .map(|inversion| inversion as usize);
    let keyboard = Keyboard {
        root: scale_root(setlist, &scale),
        half_steps: scale_half_steps(setlist, &scale),
        chord: chord_keys(&names, inversion, choice.doubling.as_deref()),
    };
    let view = KeyboardView {
        rows: keyboard.rows(),
    };
    let any_width = 0;
    Some(view.draw(any_width, &mut Map::default()))
}

/// Write a chord choice on a step's Chord, Tension, Inversion, Scale and Double rows; a single note takes no tensions and
/// no inversion.
fn write_chord(
    app: &mut App,
    name: &str,
    step: usize,
    choice: &crate::dialogs::chord::ChordChoice,
) {
    let symbol = choice.quality.as_ref().map(|symbol| {
        symbol
            .parse::<i128>()
            .map_or_else(|_| Data::text(symbol), Data::Whole)
    });
    let tensions = choice
        .quality
        .as_ref()
        .and(choice.tensions.as_ref())
        .map(|tensions| Data::List(tensions.iter().map(|tension| Data::text(tension)).collect()));
    let inversion = choice
        .quality
        .as_ref()
        .and(choice.inversion)
        .map(Data::whole);
    let kind = choice.kind.as_ref().map(|kind| Data::text(kind));
    let doubling = choice
        .doubling
        .as_ref()
        .map(|doubling| Data::text(doubling));
    whole_pattern::change_pattern(app, name, |pattern| {
        for (row, value) in [
            (Row::CHORD, symbol),
            (Row::TENSION, tensions),
            (Row::INVERSION, inversion),
            (Row::CHORD_SCALE, kind),
            (Row::DOUBLE, doubling),
        ] {
            pattern
                .set_value(row, step, value)
                .map_err(|problem| problem.message)?;
        }
        Ok(())
    });
}

impl PatternEditor {
    /// What a key of the roll works on, as the roll stands.
    pub(super) fn roll_place(&self, app: &App) -> RollPlace {
        let step = self.cursor_step(app);
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.cursor_pitch(&roll, &rows);
        let covering = roll.covering.get(&step).copied();
        let here = covering.filter(|start| roll.pitch_of(*start) == Some(pitch));
        let (degree, octave, accidental) = roll.note_at(pitch);
        let written = |data: Option<&Data>| {
            data.and_then(Data::as_str)
                .and_then(|text| Rational::parse(text).ok())
        };
        let entry_size = written(roll.pattern.get_written(PatternSetting::ENTRY_SIZE))
            .or_else(|| {
                written(
                    app.document
                        .song()
                        .get_written(file_format::SongSetting::ENTRY_SIZE),
                )
            })
            .unwrap_or(roll.step_size);
        let grabs = here.is_some_and(|start| {
            value(roll.pattern, Row::GRAB, start).is_some_and(|grab| grab.is_true())
        });
        RollPlace {
            step,
            here,
            covering,
            note: (Data::whole(degree), octave, accidental),
            step_size: roll.step_size,
            entry_size,
            grabs,
        }
    }

    /// The note the roll's cursor is on, or None with the status line saying there is none.
    fn note_here(app: &mut App, place: &RollPlace) -> Option<usize> {
        if place.here.is_none() {
            app.refuse(errors::ERR_NO_NOTE_HERE);
        }
        place.here
    }

    /// Place a note where the cursor is, or take out the note it is on.
    pub(super) fn place_or_take_out(&self, app: &mut App, place: &RollPlace) {
        match place.here {
            Some(start) => self.clear_note(app, start),
            None => self.draw_here(app, place),
        }
    }

    /// Take out the note the cursor is on.
    pub(super) fn take_out(&self, app: &mut App, place: &RollPlace) {
        if let Some(start) = Self::note_here(app, place) {
            self.clear_note(app, start);
        }
    }

    /// Clear the note starting on a step.
    fn clear_note(&self, app: &mut App, start: usize) {
        self.change_pattern(app, |pattern| {
            pattern
                .clear_sound(start)
                .map_err(|problem| problem.message)
        });
    }

    /// Make the note the cursor is on a step longer.
    pub(super) fn lengthen(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let step_size = place.step_size;
        self.reshape(app, errors::ERR_NO_ROOM_AFTER, |pattern| {
            patterns::lengthen_note(pattern, start, step_size)
        });
    }

    /// Make the note the cursor is on a step shorter.
    pub(super) fn shorten(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let step_size = place.step_size;
        self.reshape(app, errors::ERR_NOTE_IS_ONE_STEP, |pattern| {
            patterns::shorten_note(pattern, start, step_size)
        });
    }

    /// Split the note the cursor is inside at the cursor's step.
    pub(super) fn split(&self, app: &mut App, place: &RollPlace) {
        let inside = place.here.is_some_and(|start| start != place.step);
        if !inside {
            app.refuse(errors::ERR_NOTHING_TO_SPLIT);
            return;
        }
        let step = place.step;
        self.reshape(app, errors::ERR_NOTHING_TO_SPLIT, |pattern| {
            patterns::split_note(pattern, step)
        });
    }

    /// Cycle the accidental of the note the cursor is on, the cursor following the note to its new row, which may be a
    /// row of its own between two degrees.
    pub(super) fn cycle_accidental(&mut self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        self.change_pattern(app, |pattern| patterns::cycle_accidental(pattern, start));
        let roll = Roll::of(app, &self.name);
        if let Some(pitch) = roll.pitch_of(start) {
            self.roll.pitch = Some(pitch);
        }
    }

    /// Turn the grab of the note the cursor is on, on or off.
    pub(super) fn toggle_grab(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = Self::note_here(app, place) else {
            return;
        };
        let grabs = place.grabs;
        self.change_pattern(app, |pattern| {
            pattern
                .set_value(Row::GRAB, start, Some(Data::Bool(!grabs)))
                .map_err(|problem| problem.message)
        });
    }

    /// Pick a chord for the note covering the cursor's step, a note drawn there first where none covers it.
    pub(super) fn chord_here(&self, app: &mut App, place: &RollPlace) {
        if place.covering.is_none() {
            self.draw_here(app, place);
        }
        let roll = Roll::of(app, &self.name);
        if let Some(start) = roll.covering.get(&place.step).copied() {
            self.pick_chord(app, start, QUALITY_LIST);
        }
    }

    /// Pick the keyswitches of the note covering the cursor's step, refused where no note covers it.
    pub(super) fn keyswitches_here(&self, app: &mut App, place: &RollPlace) {
        let Some(start) = place.covering else {
            app.refuse(errors::ERR_NO_NOTE_ON_STEP);
            return;
        };
        self.pick_keyswitches(app, start);
    }

    /// Open the Chord dialog on a step, a single note among the qualities, and store what it answers on the step's Chord,
    /// Tension, Inversion, Scale and Double rows; the editor underneath shows the chord as the choice moves.
    pub(super) fn pick_chord(&self, app: &mut App, step: usize, opens_on: usize) {
        use llamatron_model::schema::tables::file_format::{CHORD_SYMBOLS, DOUBLINGS};
        use llamatron_model::schema::tables::limits::INVERSIONS;

        use crate::dialogs::chord::{ChordChoice, ChordDialog, ChordOffer};
        let Some(pattern) = app.document.get_setlist().get_pattern(&self.name) else {
            return;
        };
        let text_of = |row: &str| match value(pattern, row, step) {
            Some(Data::Text(text)) => Some(text.clone()),
            Some(Data::Whole(whole)) => Some(whole.to_string()),
            _ => None,
        };
        let current = ChordChoice {
            quality: text_of(Row::CHORD),
            inversion: value(pattern, Row::INVERSION, step).and_then(Data::as_i64),
            tensions: value(pattern, Row::TENSION, step)
                .and_then(Data::as_list)
                .map(|tensions| {
                    tensions
                        .iter()
                        .filter_map(|tension| tension.as_str().map(str::to_string))
                        .collect()
                }),
            kind: text_of(Row::CHORD_SCALE),
            doubling: text_of(Row::DOUBLE),
        };
        let mut qualities = vec![None];
        qualities.extend(CHORD_SYMBOLS.iter().map(|symbol| Some(symbol.to_string())));
        let mut quality_names = vec![messages::MSG_QUALITY_SINGLE_NOTE.to_string()];
        quality_names.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            let said = labels::MSG_CHORD_NAMES
                .iter()
                .find(|(each, _)| each == symbol)
                .map_or("", |(_, said)| *said);
            named(
                marks::MSG_CHORD_SYMBOL_NAMED,
                &[(fill::SYMBOL, (*symbol).into()), (fill::NAME, said.into())],
            )
        }));
        let mut inversions = vec![None];
        inversions.extend(INVERSIONS.iter().map(|inversion| Some(*inversion)));
        let mut doublings = vec![None];
        doublings.extend(DOUBLINGS.iter().map(|doubling| Some(doubling.to_string())));
        let where_ = named(
            messages::MSG_CHORD_OF_STEP,
            &[
                (fill::STEP, (step + 1).into()),
                (fill::PATTERN, self.name.as_str().into()),
            ],
        );
        let name = self.name.clone();
        let in_words =
            move |app: &App, choice: &ChordChoice| chord_in_words(app, &name, step, choice);
        let said_words = in_words.clone();
        let keyboard_words = in_words;
        let name = self.name.clone();
        let keyboard = move |app: &App, choice: &ChordChoice| {
            step_keyboard(app, &name, &keyboard_words(app, choice), choice)
        };
        let name = self.name.clone();
        let written =
            move |app: &mut App, choice: &ChordChoice| write_chord(app, &name, step, choice);
        let offer = ChordOffer {
            title: named(
                messages::MSG_CHORD_DIALOG_TITLE,
                &[(fill::WHERE, where_.as_str().into())],
            ),
            qualities,
            quality_names,
            inversions,
            doublings: Some(doublings),
            current,
            opens_on,
            said: Box::new(move |app: &App, choice: &ChordChoice| {
                said_words(app, choice).sentences()
            }),
            keyboard: Some(Box::new(keyboard)),
            moved: Some(Box::new(written.clone())),
            then: Box::new(written),
        };
        app.show_dialog(Box::new(ChordDialog::new(offer)));
    }

    /// Open the dialog that picks the keyswitches of the note starting on a step, and store what it answers on the step's
    /// Keyswitch row.
    fn pick_keyswitches(&self, app: &mut App, step: usize) {
        let (instrument, said) = crate::music::keyswitches::keyswitch_instrument(
            app,
            &self.name,
            self.opened_track.as_deref(),
        );
        let keyswitches = crate::music::keyswitches::keyswitches_of(app, instrument.as_deref());
        let names = keyswitches
            .iter()
            .map(|keyswitch| {
                keyswitch
                    .name
                    .clone()
                    .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string())
            })
            .collect();
        let notes = keyswitches
            .iter()
            .map(|keyswitch| {
                keyswitch.note.map_or(String::new(), |note| {
                    crate::music::keyswitches::note_text(app, note)
                })
            })
            .collect();
        let picked = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .and_then(|pattern| value(pattern, Row::KEYSWITCH, step))
            .and_then(Data::as_list)
            .map_or(Vec::new(), |slots| {
                slots
                    .iter()
                    .filter_map(|slot| slot.as_whole().map(|slot| slot as usize))
                    .collect()
            });
        let title = named(
            messages::MSG_KEYSWITCH_DIALOG_TITLE,
            &[(fill::STEP, (step + 1).into())],
        );
        let name = self.name.clone();
        let then = Box::new(move |app: &mut App, slots: Vec<usize>| {
            let written = (!slots.is_empty()).then(|| {
                Data::List(
                    slots
                        .into_iter()
                        .map(|slot| Data::Whole(slot as i128))
                        .collect(),
                )
            });
            whole_pattern::change_pattern(app, &name, |pattern| {
                pattern
                    .set_value(Row::KEYSWITCH, step, written)
                    .map_err(|problem| problem.message)
            });
        });
        app.show_dialog(Box::new(KeyswitchDialog::new(
            &title, &said, names, notes, picked, then,
        )));
    }

    /// Draw a note of the entry size at the cursor.
    fn draw_here(&self, app: &mut App, place: &RollPlace) {
        let (step, note, entry_size, step_size) = (
            place.step,
            place.note.clone(),
            place.entry_size,
            place.step_size,
        );
        self.change_pattern(app, |pattern| {
            patterns::draw_note(pattern, step, note, entry_size, step_size)
        });
    }

    /// Change a note through an edit that says whether it could, noting a change only where it did and saying why not
    /// otherwise.
    fn reshape(
        &self,
        app: &mut App,
        refusal: &str,
        change: impl FnOnce(&mut Pattern) -> Result<bool, String>,
    ) {
        let mut pattern = match app.document.get_setlist().get_pattern(&self.name) {
            Some(pattern) => pattern.clone(),
            None => return,
        };
        match change(&mut pattern) {
            Ok(true) => self.change_pattern(app, |held| {
                *held = pattern;
                Ok(())
            }),
            Ok(false) => app.refuse(refusal),
            Err(problem) => app.refuse(&problem),
        }
    }

    /// Ask for the pattern's entry size: the song's first, then the step sizes, opening on what the pattern has now.
    pub(super) fn pick_entry_size(&self, app: &mut App) {
        use llamatron_model::schema::tables::file_format::STEP_SIZE_CHOICES;
        let written = app
            .document
            .get_setlist()
            .get_pattern(&self.name)
            .and_then(|pattern| pattern.get_written(PatternSetting::ENTRY_SIZE))
            .and_then(Data::as_str)
            .map(str::to_string);
        let the_songs: Option<&'static str> = None;
        let mut picks = vec![Pick::of(labels::MSG_SONG_ENTRY_SIZE_CHOICE, the_songs)];
        for choice in STEP_SIZE_CHOICES {
            picks.push(Pick::of(choice, Some(*choice)));
        }
        let current = written
            .as_ref()
            .and_then(|written| {
                STEP_SIZE_CHOICES
                    .iter()
                    .position(|choice| choice == written)
            })
            .map_or(0, |place| place + 1);
        let name = self.name.clone();
        let dialog = ChoiceDialog::running(
            labels::MSG_ENTRY_SIZE_LABEL,
            picks,
            current,
            move |app: &mut App, size: &Option<&'static str>| {
                let chosen = size.map(Data::text);
                let name = name.clone();
                app.document.change_set(|setlist| {
                    if let Some(pattern) = setlist.get_pattern_mut(&name) {
                        pattern.set_written(PatternSetting::ENTRY_SIZE, chosen);
                    }
                });
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}
