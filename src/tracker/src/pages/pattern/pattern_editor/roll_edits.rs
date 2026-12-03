// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Edits the notes on the piano roll, and picks a step's chord, keyswitches and entry size.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_names::file_format::{PatternSetting, Row};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, marks, messages, named};

use super::roll::Roll;
use super::PatternEditor;
use crate::dialogs::chord::{ChordChoice, QUALITY_LIST};
use crate::dialogs::keyswitch::KeyswitchDialog;
use crate::dialogs::{ChoiceDialog, Pick};
use crate::music::chord_text::{ChordInWords, ChordScale};
use crate::music::keyswitches::{instrument_keyswitches, keyswitch_instrument, note_text};
use crate::music::patterns::{
    self, scale_half_steps, scale_root, scales_of_pattern, value, NoteSpan, StepNote,
};
use crate::page_core::app::App;
use crate::pages::pattern::whole_pattern;
use crate::screen::text::Text;

pub(super) fn switches_keys(roll: &Roll<'_>, step: usize) -> bool {
    let holds_slot = value(roll.pattern, Row::KEYSWITCH, step)
        .is_some_and(|slots| !matches!(slots, Data::List(items) if items.is_empty()));
    holds_slot && patterns::has_sound(roll.pattern, step)
}

pub(super) struct RollEditTarget {
    step: usize,
    note_under_cursor: Option<usize>,
    covering: Option<usize>,
    note: StepNote,
    step_size: Rational,
    entry_size: Rational,
    grabs: bool,
}

fn chord_in_words(app: &App, name: &str, step: usize, choice: &ChordChoice) -> ChordInWords {
    let setlist = app.document.setlist();
    let pattern = setlist.pattern(name);
    let degree = pattern
        .and_then(|pattern| value(pattern, Row::DEGREE, step))
        .and_then(Data::as_whole);
    let accidental = pattern
        .and_then(|pattern| value(pattern, Row::ACCIDENTAL, step))
        .and_then(Data::as_str)
        .map(str::to_string);
    let known = known_scale(app, name).filter(|_| degree.is_some());
    ChordInWords {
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

fn known_scale(app: &App, name: &str) -> Option<ChordScale> {
    let setlist = app.document.setlist();
    if setlist.pattern(name).is_none_or(Pattern::is_drum) {
        return None;
    }
    let scale = scales_of_pattern(setlist, app.document.song(), name)
        .first()
        .cloned()?;
    let held = setlist.named_scale(&scale)?;
    ChordScale::new(&scale_root(setlist, &scale), held.kind().as_str()?)
}

fn step_keyboard(
    app: &App,
    name: &str,
    words: &ChordInWords,
    choice: &ChordChoice,
) -> Option<Vec<Text>> {
    use crate::widgets::grids::keyboard::{chord_keys, Keyboard, KeyboardView};
    use crate::widgets::map::Map;
    use crate::widgets::Widget;
    let setlist = app.document.setlist();
    if setlist.pattern(name).is_none_or(Pattern::is_drum)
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

fn write_chord(app: &mut App, name: &str, step: usize, choice: &ChordChoice) {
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
    pub(super) fn roll_target(&self, app: &App) -> RollEditTarget {
        let step = self.cursor_step(app);
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.cursor_pitch(&roll, &rows);
        let covering = roll.covering.get(&step).copied();
        let note_under_cursor = covering.filter(|start| roll.pitch_of(*start) == Some(pitch));
        let (degree, octave, accidental) = roll.note_at(pitch);
        let written = |data: Option<&Data>| {
            data.and_then(Data::as_str)
                .and_then(|text| Rational::parse(text).ok())
        };
        let entry_size = written(roll.pattern.stored_value(PatternSetting::ENTRY_SIZE))
            .or_else(|| {
                written(
                    app.document
                        .song()
                        .stored_value(file_format::SongSetting::ENTRY_SIZE),
                )
            })
            .unwrap_or(roll.step_size);
        let grabs = note_under_cursor.is_some_and(|start| {
            value(roll.pattern, Row::GRAB, start).is_some_and(|grab| grab.is_true())
        });
        RollEditTarget {
            step,
            note_under_cursor,
            covering,
            note: StepNote {
                degree: Data::whole(degree),
                octave,
                accidental,
            },
            step_size: roll.step_size,
            entry_size,
            grabs,
        }
    }

    fn find_note_under_cursor(app: &mut App, target: &RollEditTarget) -> Option<usize> {
        if target.note_under_cursor.is_none() {
            app.refuse(errors::ERR_NO_NOTE_HERE);
        }
        target.note_under_cursor
    }

    pub(super) fn toggle_note_at_cursor(&self, app: &mut App, target: &RollEditTarget) {
        match target.note_under_cursor {
            Some(start) => self.clear_note(app, start),
            None => self.draw_note_at_cursor(app, target),
        }
    }

    pub(super) fn remove_note(&self, app: &mut App, target: &RollEditTarget) {
        if let Some(start) = Self::find_note_under_cursor(app, target) {
            self.clear_note(app, start);
        }
    }

    fn clear_note(&self, app: &mut App, start: usize) {
        self.change_pattern(app, |pattern| {
            pattern
                .clear_sound(start)
                .map_err(|problem| problem.message)
        });
    }

    pub(super) fn lengthen(&self, app: &mut App, target: &RollEditTarget) {
        let Some(start) = Self::find_note_under_cursor(app, target) else {
            return;
        };
        let step_size = target.step_size;
        self.reshape(app, errors::ERR_NO_ROOM_AFTER, |pattern| {
            patterns::lengthen_note(pattern, start, step_size)
        });
    }

    pub(super) fn shorten(&self, app: &mut App, target: &RollEditTarget) {
        let Some(start) = Self::find_note_under_cursor(app, target) else {
            return;
        };
        let step_size = target.step_size;
        self.reshape(app, errors::ERR_NOTE_IS_ONE_STEP, |pattern| {
            patterns::shorten_note(pattern, start, step_size)
        });
    }

    pub(super) fn split(&self, app: &mut App, target: &RollEditTarget) {
        let inside = target
            .note_under_cursor
            .is_some_and(|start| start != target.step);
        if !inside {
            app.refuse(errors::ERR_NOTHING_TO_SPLIT);
            return;
        }
        let step = target.step;
        self.reshape(app, errors::ERR_NOTHING_TO_SPLIT, |pattern| {
            patterns::split_note(pattern, step)
        });
    }

    pub(super) fn cycle_accidental(&mut self, app: &mut App, target: &RollEditTarget) {
        let Some(start) = Self::find_note_under_cursor(app, target) else {
            return;
        };
        self.change_pattern(app, |pattern| patterns::cycle_accidental(pattern, start));
        let roll = Roll::of(app, &self.name);
        if let Some(pitch) = roll.pitch_of(start) {
            self.roll.pitch = Some(pitch);
        }
    }

    pub(super) fn toggle_grab(&self, app: &mut App, target: &RollEditTarget) {
        let Some(start) = Self::find_note_under_cursor(app, target) else {
            return;
        };
        let grabs = target.grabs;
        self.change_pattern(app, |pattern| {
            pattern
                .set_value(Row::GRAB, start, Some(Data::Bool(!grabs)))
                .map_err(|problem| problem.message)
        });
    }

    pub(super) fn pick_chord_at_cursor(&self, app: &mut App, target: &RollEditTarget) {
        if target.covering.is_none() {
            self.draw_note_at_cursor(app, target);
        }
        let roll = Roll::of(app, &self.name);
        if let Some(start) = roll.covering.get(&target.step).copied() {
            self.pick_chord(app, start, QUALITY_LIST);
        }
    }

    pub(super) fn pick_keyswitches_at_cursor(&self, app: &mut App, target: &RollEditTarget) {
        let Some(start) = target.covering else {
            app.refuse(errors::ERR_NO_NOTE_ON_STEP);
            return;
        };
        self.pick_keyswitches(app, start);
    }

    pub(super) fn pick_chord(&self, app: &mut App, step: usize, opens_on: usize) {
        use llamatron_model::schema::tables::limits::INVERSIONS;
        use llamatron_names::file_format::{CHORD_SYMBOLS, DOUBLINGS};

        use crate::dialogs::chord::{ChordChoice, ChordDialog, ChordDialogOptions};
        let Some(pattern) = app.document.setlist().pattern(&self.name) else {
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
        let describe_words = in_words.clone();
        let keyboard_words = in_words;
        let name = self.name.clone();
        let keyboard = move |app: &App, choice: &ChordChoice| {
            step_keyboard(app, &name, &keyboard_words(app, choice), choice)
        };
        let name = self.name.clone();
        let written =
            move |app: &mut App, choice: &ChordChoice| write_chord(app, &name, step, choice);
        let options = ChordDialogOptions {
            title: named(
                messages::MSG_CHORD_DIALOG_TITLE,
                &[(fill::WHERE, where_.as_str().into())],
            ),
            qualities,
            quality_names,
            inversions,
            doublings: Some(doublings),
            current,
            initial_list: opens_on,
            describe: Box::new(move |app: &App, choice: &ChordChoice| {
                describe_words(app, choice).sentences()
            }),
            keyboard: Some(Box::new(keyboard)),
            on_change: Some(Box::new(written.clone())),
            on_choose: Box::new(written),
        };
        app.show_dialog(Box::new(ChordDialog::new(options)));
    }

    fn pick_keyswitches(&self, app: &mut App, step: usize) {
        let (instrument, said) =
            keyswitch_instrument(app, &self.name, self.opened_track.as_deref());
        let keyswitches = instrument_keyswitches(app, instrument.as_deref());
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
                keyswitch
                    .note
                    .map_or(String::new(), |note| note_text(app, note))
            })
            .collect();
        let picked = app
            .document
            .setlist()
            .pattern(&self.name)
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

    fn draw_note_at_cursor(&self, app: &mut App, target: &RollEditTarget) {
        let note = target.note.clone();
        let span = NoteSpan {
            step: target.step,
            length: target.entry_size,
            step_size: target.step_size,
        };
        self.change_pattern(app, |pattern| patterns::draw_note(pattern, note, &span));
    }

    /// `change` returns false if the note cannot change, and then `refusal` is shown.
    fn reshape(
        &self,
        app: &mut App,
        refusal: &str,
        change: impl FnOnce(&mut Pattern) -> Result<bool, String>,
    ) {
        let mut pattern = match app.document.setlist().pattern(&self.name) {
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

    pub(super) fn pick_entry_size(&self, app: &mut App) {
        use llamatron_names::file_format::STEP_SIZE_CHOICES;
        let written = app
            .document
            .setlist()
            .pattern(&self.name)
            .and_then(|pattern| pattern.stored_value(PatternSetting::ENTRY_SIZE))
            .and_then(Data::as_str)
            .map(str::to_string);
        let from_song: Option<&'static str> = None;
        let mut picks = vec![Pick::of(labels::MSG_SONG_ENTRY_SIZE_CHOICE, from_song)];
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
            .map_or(0, |index| index + 1);
        let name = self.name.clone();
        let dialog = ChoiceDialog::running(
            labels::MSG_ENTRY_SIZE_LABEL,
            picks,
            current,
            move |app: &mut App, size: &Option<&'static str>| {
                let chosen = size.map(Data::text);
                let name = name.clone();
                app.document.change_set(|setlist| {
                    if let Some(pattern) = setlist.pattern_mut(&name) {
                        pattern.set_written(PatternSetting::ENTRY_SIZE, chosen);
                    }
                });
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}
