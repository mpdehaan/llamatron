// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound picker: General MIDI sounds by group, each heard as it is chosen.

use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_names::fill;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{marks, named};

use super::Answer;
use crate::keybindings::{Binding, KeyClass, SoundDialog as SoundKeys};
use crate::ui::app::App;
use crate::ui::drawing::{fit, marked_row, Style, SPACE};
use crate::ui::keys::KeyItem;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::page::{Dialog, Keyed};
use crate::ui::stepping::{arrow_direction, arrow_step, stepped_place, Direction};
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::DialogFrame;
use crate::widgets::panels::dialog::FLYOUT_SHIFT;
use crate::widgets::panels::legend::Legend;
use crate::widgets::panels::picker::completed_from;
use crate::widgets::viewport::Window;

/// How many rows the sound dialog shows at once, the list scrolling to keep the cursor's in view, so that the dialog fits an
/// 80 by 24 console.
const SHOWN_SOUNDS: usize = 12;

/// A sound and the value choosing it answers with.
pub type Sound = (String, usize);

/// A sound is tried with a run in eighth notes of the major scale from the C of the fourth octave, as half steps above C.
const RUN_STEP: &str = "1/8";
const USUAL_OCTAVE: i64 = 4;

/// A sound chosen from groups, each a row drawn as a button that opens a flyout of its sounds. Its
/// first rows are choices of their own, such as no sound. / searches every group's sounds at once, and L tries the sound
/// under the cursor. It answers with the value of the sound taken.
pub struct SoundDialog {
    title: String,
    top: Vec<Sound>,
    groups: Vec<(String, Vec<Sound>)>,
    /// The value the dialog opened on.
    current: usize,
    cursor: usize,
    /// The group whose flyout is open, and the cursor's place in it.
    flyout: Option<usize>,
    flyout_place: usize,
    /// What the search has typed, or None while nothing is searched for, and the cursor's place among what it found.
    typed: Option<String>,
    found_place: usize,
    /// Why the sound last tried did not play, shown until the next key.
    said: String,
}

impl SoundDialog {
    /// A sound dialog opened on the row that holds a value: its own row at the top, its group's, or the first.
    pub fn new(
        title: &str,
        top: Vec<Sound>,
        groups: Vec<(String, Vec<Sound>)>,
        current: usize,
    ) -> SoundDialog {
        let cursor = match top.iter().position(|(_, held)| *held == current) {
            Some(place) => place,
            None => groups
                .iter()
                .position(|(_, sounds)| sounds.iter().any(|(_, held)| *held == current))
                .map_or(0, |group| top.len() + group),
        };
        SoundDialog {
            title: title.to_string(),
            top,
            groups,
            current,
            cursor,
            flyout: None,
            flyout_place: 0,
            typed: None,
            found_place: 0,
            said: String::new(),
        }
    }

    /// Every group's sounds that hold what was typed, ignoring case, each as its group, its place there and its label.
    fn found(&self) -> Vec<(usize, usize, String)> {
        let wanted = self.typed.clone().unwrap_or_default().to_lowercase();
        let mut found = Vec::new();
        for (group, (_, sounds)) in self.groups.iter().enumerate() {
            for (place, (label, _)) in sounds.iter().enumerate() {
                if label.to_lowercase().contains(&wanted) {
                    found.push((group, place, label.clone()));
                }
            }
        }
        found
    }

    /// The value of the sound under the cursor, or None on a group's row and while searching.
    fn under_cursor(&self) -> Option<usize> {
        if self.typed.is_some() {
            return None;
        }
        if let Some(group) = self.flyout {
            return self.groups[group]
                .1
                .get(self.flyout_place)
                .map(|(_, value)| *value);
        }
        self.top.get(self.cursor).map(|(_, value)| *value)
    }

    /// Whether a value is a sound to hear: anything but no sound.
    fn can_try(value: Option<usize>) -> bool {
        value.is_some_and(|value| value != 0)
    }

    /// Try a sound: the usual run, the major scale from the C of the fourth octave played up an octave and back down in
    /// eighth notes, in a General MIDI sound; and keep why nothing plays where it cannot.
    fn try_sound(&mut self, app: &mut App, value: usize) {
        if let Some(refusal) =
            crate::playback::realtime::preview::PatternPreview::sound_refusal(&app.document)
        {
            self.said = refusal;
            return;
        }
        let low = USUAL_OCTAVE * HALF_STEPS_PER_OCTAVE;
        let mut run: Vec<i64> = MAJOR.iter().map(|step| low + step).collect();
        run.push(low + HALF_STEPS_PER_OCTAVE);
        let down: Vec<i64> = run[..run.len() - 1].iter().rev().copied().collect();
        run.extend(down);
        if let Err(problem) =
            app.preview
                .play_sound(&app.document, &run, RUN_STEP, Some(value as i64), value)
        {
            self.said = problem;
        }
    }

    /// A row's text: a top row's label, or a group drawn as a button, with the current sound after a mark where it holds it.
    fn row_text(&self, row: usize) -> String {
        if let Some((label, _)) = self.top.get(row) {
            return label.clone();
        }
        let (name, sounds) = &self.groups[row - self.top.len()];
        match sounds.iter().find(|(_, held)| *held == self.current) {
            Some((chosen, _)) => named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, name.as_str().into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            ),
            None => named(
                marks::MSG_FLYOUT_CLOSED,
                &[(fill::NAME, name.as_str().into())],
            ),
        }
    }

    /// The rows that show, as (place, row), so many of them, scrolled to keep the cursor's in view.
    fn windowed(rows: &[String], at: usize, shown: usize) -> Vec<(usize, String)> {
        let start = Window::centered_on(rows.len(), at, shown).start;
        rows.iter()
            .cloned()
            .enumerate()
            .skip(start)
            .take(shown)
            .collect()
    }

    /// A row as drawn: after the cursor's mark, cut to the width, the cursor's in bold.
    fn row_line(text: &str, selected: bool, width: usize) -> Text {
        let style = if selected { Style::BOLD } else { Style::PLAIN };
        marked_row(selected, text, width, style)
    }

    /// Lines made up to so many rows with blank ones, and under them the line that says why a sound did not play.
    fn padded(&self, mut lines: Vec<Text>, rows: usize) -> Vec<Text> {
        while lines.len() < rows {
            lines.push(Text::default());
        }
        lines.push(Text::styled(&self.said, Style::REFUSAL));
        lines
    }

    /// The dialog's own lines: what the search found, or the rows of the top choices and the groups.
    fn lines(&self, width: usize) -> Vec<Text> {
        if let Some(typed) = &self.typed {
            let found = self.found();
            let at = self.found_place.min(found.len().saturating_sub(1));
            let rows: Vec<String> = found
                .iter()
                .map(|(group, _, label)| {
                    named(
                        marks::MSG_SOUND_FOUND,
                        &[
                            (fill::SOUND, label.as_str().into()),
                            (fill::GROUP, self.groups[*group].0.as_str().into()),
                        ],
                    )
                })
                .collect();
            let mut lines = Vec::new();
            if !typed.is_empty() {
                let shown = named(
                    marks::MSG_SEARCH_SHOWN,
                    &[(fill::TEXT, typed.as_str().into())],
                );
                lines.push(Text::styled(
                    &fit(&format!("{SPACE}{shown}"), width),
                    Style::DIM,
                ));
            }
            let shown: Vec<Text> = Self::windowed(&rows, at, SHOWN_SOUNDS)
                .iter()
                .take(SHOWN_SOUNDS - 1)
                .map(|(place, row)| Self::row_line(row, *place == at, width))
                .collect();
            lines.extend(self.padded(shown, SHOWN_SOUNDS - 1));
            return lines;
        }
        let rows: Vec<String> = (0..self.top.len() + self.groups.len())
            .map(|row| self.row_text(row))
            .collect();
        let shown = Self::windowed(&rows, self.cursor, SHOWN_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.cursor, width))
            .collect();
        self.padded(shown, SHOWN_SOUNDS)
    }

    /// The open flyout's lines, or None: its group as the heading, a sound a row with the cursor's marked, and its keys.
    fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let group = self.flyout.filter(|_| self.typed.is_none())?;
        let (name, sounds) = &self.groups[group];
        let rows: Vec<String> = sounds.iter().map(|(label, _)| label.clone()).collect();
        let shown = Self::windowed(&rows, self.flyout_place, SHOWN_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.flyout_place, width))
            .collect();
        let mut lines = vec![Text::styled(name, Style::BOLD), Text::default()];
        lines.extend(self.padded(shown, SHOWN_SOUNDS));
        lines.push(Text::default());
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        let shown_keys: Vec<KeyItem> = keys.into_iter().filter(|item| item.shown).collect();
        lines.extend(Legend { keys: &shown_keys }.lines(width));
        Some(lines)
    }

    /// ESC or Left: a search put away first, then the flyout closed.
    fn close(&mut self) {
        if self.typed.is_some() {
            self.typed = None;
        } else {
            self.flyout = None;
        }
    }

    /// Up or Down among the sounds a search found.
    fn move_among_found(&mut self, key: &str) {
        let found = self.found().len();
        if found > 0 {
            self.found_place = stepped_place(self.found_place, found, arrow_step(key));
        }
    }

    /// An arrow in a group's flyout: Up and Down among its sounds, Left closing it.
    fn move_in_flyout(&mut self, key: &str) {
        let count = self.flyout.map_or(0, |group| self.groups[group].1.len());
        match arrow_direction(key) {
            Direction::Left => self.flyout = None,
            Direction::Up | Direction::Down => {
                self.flyout_place = stepped_place(self.flyout_place, count, arrow_step(key));
            }
            Direction::Right => {}
        }
    }

    /// ENTER on a group: its flyout opened on the sound chosen, where it holds it.
    fn open_flyout(&mut self) {
        let group = self.cursor - self.top.len();
        self.flyout_place = self.groups[group]
            .1
            .iter()
            .position(|(_, held)| *held == self.current)
            .unwrap_or(0);
        self.flyout = Some(group);
    }

    /// A character typed into the search, Space as a space.
    fn type_key(&mut self, key: &str) {
        let typed = self.typed.get_or_insert_with(String::new);
        let character = if key == llamatron_names::keys::SPACE {
            SPACE
        } else {
            key
        };
        typed.push_str(character);
        self.found_place = 0;
    }

    /// Bksp in the search: its last character erased.
    fn erase(&mut self) {
        if let Some(typed) = self.typed.as_mut() {
            typed.pop();
        }
        self.found_place = 0;
    }

    /// Tab in the search: what was typed completed as far as every sound found agrees.
    fn complete(&mut self) {
        let labels: Vec<String> = self
            .found()
            .into_iter()
            .map(|(_, _, label)| label)
            .collect();
        let typed = self.typed.clone().unwrap_or_default();
        self.typed = Some(completed_from(&labels, &typed));
        self.found_place = 0;
    }

    /// ENTER on a sound found: the search put away and the cursor on the sound, in its group's flyout.
    fn go_to_found(&mut self) {
        let found = self.found();
        let place = self.found_place.min(found.len().saturating_sub(1));
        let Some((group, place, _)) = found.get(place).cloned() else {
            return;
        };
        self.typed = None;
        self.cursor = self.top.len() + group;
        self.flyout = Some(group);
        self.flyout_place = place;
    }

    /// Choose the sound under the cursor, handing its value back to the page that opened the dialog.
    fn choose(&self, app: &mut App) {
        if let Some(value) = self.under_cursor() {
            app.go_back();
            app.answer(Answer::Chosen(value.to_string()));
        }
    }
}

impl Keyed for SoundDialog {
    fn name(&self) -> &'static str {
        "SoundDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &SoundKeys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.offers().keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        self.said.clear();
        let before = self.under_cursor();
        if let Some(act) = self.offers().act_of(item) {
            act(self, app, item, key);
        }
        // A sound being tried stops as the cursor leaves it, and as the dialog closes.
        let closing = item.is(&SoundKeys::CANCEL) || item.is(&SoundKeys::CHOOSE);
        if app.preview.playing_sound().is_some() && (closing || self.under_cursor() != before) {
            app.preview.stop();
        }
    }

    fn takes_text(&self) -> bool {
        self.typed.is_some()
    }

    fn type_text(&mut self, _app: &mut App, character: char) {
        if let Some(typed) = self.typed.as_mut() {
            typed.push(character);
            self.found_place = 0;
        }
    }
}

/// The keys the dialog under an open flyout keeps showing: those it offers on the group the flyout opened from.
const UNDER_FLYOUT: [&Binding; 4] = [
    &SoundKeys::CANCEL,
    &SoundKeys::MOVE,
    &SoundKeys::OPEN,
    &SoundKeys::SEARCH,
];

impl Dialog for SoundDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::ui::keys::in_order(self.class(), self.keys(app));
        let shown: Vec<KeyItem> = if self.flyout.is_some() && self.typed.is_none() {
            // The flyout lists the keys; the dialog under it keeps the keys it had while closed.
            let closed = UNDER_FLYOUT
                .iter()
                .map(|binding| KeyItem::of(&SoundKeys::CLASS, binding))
                .collect();
            crate::ui::keys::in_order(self.class(), closed)
        } else {
            keys
        };
        // The flyout's box is as tall as the dialog's, whatever it holds.
        let lines = |inner: usize| self.lines(inner);
        let dialog = DialogFrame::titled(&self.title, Asks::ToConfirm, &lines, &shown);
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.flyout.is_some() && self.typed.is_none() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}

/// The keys while browsing: ESC, Up and Down, ENTER to choose a sound or open a group, `/` to search, and the keys that
/// try the sound under the cursor.
static BROWSING: Offers<SoundDialog> = Offers {
    class: &SoundKeys::CLASS,
    table: &[
        Offer {
            binding: &SoundKeys::CANCEL,
            when: always,
            act: |_, app, _, _| app.go_back(),
        },
        Offer {
            binding: &SoundKeys::MOVE,
            when: always,
            act: |dialog, _, _, key| dialog.move_cursor(key),
        },
        Offer {
            binding: &SoundKeys::OPEN,
            when: |dialog, _| dialog.on_group(),
            act: |dialog, _, _, _| dialog.open_flyout(),
        },
        Offer {
            binding: &SoundKeys::CHOOSE,
            when: |dialog, _| !dialog.on_group(),
            act: |dialog, app, _, _| dialog.choose(app),
        },
        Offer {
            binding: &SoundKeys::SEARCH,
            when: always,
            act: |dialog, _, _, _| dialog.start_search(),
        },
        Offer {
            binding: &SoundKeys::LISTEN,
            when: SoundDialog::can_listen,
            act: |dialog, app, _, _| dialog.listen(app),
        },
        Offer {
            binding: &SoundKeys::STOP_LISTENING,
            when: SoundDialog::is_listening,
            act: |_, app, _, _| app.preview.stop(),
        },
    ],
};

/// The keys while a group's flyout is open: ESC to close it, Up and Down among its sounds, ENTER to choose one, and the
/// keys that try the sound under the cursor.
static FLYOUT: Offers<SoundDialog> = Offers {
    class: &SoundKeys::CLASS,
    table: &[
        Offer {
            binding: &SoundKeys::CLOSE,
            when: always,
            act: |dialog, _, _, _| dialog.close(),
        },
        Offer {
            binding: &SoundKeys::MOVE_IN_FLYOUT,
            when: always,
            act: |dialog, _, _, key| dialog.move_in_flyout(key),
        },
        Offer {
            binding: &SoundKeys::CHOOSE,
            when: always,
            act: |dialog, app, _, _| dialog.choose(app),
        },
        Offer {
            binding: &SoundKeys::LISTEN,
            when: SoundDialog::can_listen,
            act: |dialog, app, _, _| dialog.listen(app),
        },
        Offer {
            binding: &SoundKeys::STOP_LISTENING,
            when: SoundDialog::is_listening,
            act: |_, app, _, _| app.preview.stop(),
        },
    ],
};

/// The keys while searching: ESC to stop, Up and Down among the sounds found, ENTER to go to one, letters to type, and
/// Bksp and Tab once something is typed.
static SEARCHING: Offers<SoundDialog> = Offers {
    class: &SoundKeys::CLASS,
    table: &[
        Offer {
            binding: &SoundKeys::CLOSE,
            when: always,
            act: |dialog, _, _, _| dialog.close(),
        },
        Offer {
            binding: &SoundKeys::MOVE,
            when: always,
            act: |dialog, _, _, key| dialog.move_among_found(key),
        },
        Offer {
            binding: &SoundKeys::FIND,
            when: always,
            act: |dialog, _, _, _| dialog.go_to_found(),
        },
        Offer {
            binding: &SoundKeys::TYPE,
            when: always,
            act: |dialog, _, _, key| dialog.type_key(key),
        },
        Offer {
            binding: &SoundKeys::ERASE,
            when: SoundDialog::has_typed,
            act: |dialog, _, _, _| dialog.erase(),
        },
        Offer {
            binding: &SoundKeys::COMPLETE,
            when: SoundDialog::has_typed,
            act: |dialog, _, _, _| dialog.complete(),
        },
    ],
};

impl SoundDialog {
    /// The keys of what the dialog is doing: a search, an open flyout, or browsing.
    fn offers(&self) -> &'static Offers<SoundDialog> {
        if self.typed.is_some() {
            &SEARCHING
        } else if self.flyout.is_some() {
            &FLYOUT
        } else {
            &BROWSING
        }
    }

    /// Whether the cursor is on a group, under the top rows.
    fn on_group(&self) -> bool {
        self.cursor >= self.top.len()
    }

    /// Whether anything is typed in the search.
    fn has_typed(&self, _app: &App) -> bool {
        self.typed.as_ref().is_some_and(|typed| !typed.is_empty())
    }

    /// Whether the sound under the cursor is one to hear and is not playing.
    fn can_listen(&self, app: &App) -> bool {
        let value = self.under_cursor();
        Self::can_try(value) && !(value.is_some() && app.preview.playing_sound() == value)
    }

    /// Whether the sound under the cursor is one to hear and is playing.
    fn is_listening(&self, app: &App) -> bool {
        let value = self.under_cursor();
        Self::can_try(value) && value.is_some() && app.preview.playing_sound() == value
    }

    /// The row above or below: the top rows, then the groups.
    fn move_cursor(&mut self, key: &str) {
        let rows = self.top.len() + self.groups.len();
        self.cursor = stepped_place(self.cursor, rows, arrow_step(key));
    }

    /// `/`: a search begun, with nothing typed.
    fn start_search(&mut self) {
        self.typed = Some(String::new());
        self.found_place = 0;
    }

    /// The sound under the cursor played to try it.
    fn listen(&mut self, app: &mut App) {
        if let Some(value) = self.under_cursor() {
            self.try_sound(app, value);
        }
    }
}
