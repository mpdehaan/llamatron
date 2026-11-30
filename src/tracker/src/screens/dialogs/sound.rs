// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound picker: General MIDI sounds by group, each heard as it is chosen.

use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_names::fill;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{marks, named};

use super::{
    box_lines, completed_from, heading_lines, sized_contents, stacked, Answer, DIALOG_MARGIN,
    FLYOUT_SHIFT, HALVES,
};
use crate::app::App;
use crate::drawing::{cursor_mark, fit, legend, Style, SPACE};
use crate::keybindings::{KeyClass, SoundDialog as SoundKeys};
use crate::keys::KeyItem;
use crate::page::Page;
use crate::stepping::{arrow_direction, arrow_step, stepped_place, Direction};
use crate::text::Text;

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
            crate::realtime::preview::PatternPreview::sound_refusal(&app.document)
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

    /// The key that tries the sound under the cursor, where it is one to hear, or stops it while it plays.
    fn trial_keys(&self, app: &App) -> Vec<KeyItem> {
        let value = self.under_cursor();
        if !Self::can_try(value) {
            return Vec::new();
        }
        if value.is_some() && app.preview.playing_sound() == value {
            return vec![Self::bind(&SoundKeys::STOP_LISTENING)];
        }
        vec![Self::bind(&SoundKeys::LISTEN)]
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
        let start = (at as i64 - (shown / HALVES) as i64)
            .min(rows.len() as i64 - shown as i64)
            .max(0) as usize;
        rows.iter()
            .cloned()
            .enumerate()
            .skip(start)
            .take(shown)
            .collect()
    }

    /// A row as drawn: after the cursor's mark, cut to the width, the cursor's in bold.
    fn row_line(text: &str, selected: bool, width: usize) -> Text {
        let line = fit(&format!("{}{text}", cursor_mark(selected)), width);
        if selected {
            Text::styled(&line, Style::BOLD)
        } else {
            Text::plain(&line)
        }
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
        let keys = crate::keys::in_order(self.class(), self.keys(app));
        let shown_keys: Vec<KeyItem> = keys.into_iter().filter(|item| item.shown).collect();
        lines.extend(legend(&shown_keys, width));
        Some(lines)
    }

    fn bind(binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&SoundKeys::CLASS, binding)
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
            app.answer(Answer::Chosen(value));
        }
    }
}

impl Page for SoundDialog {
    fn name(&self) -> &'static str {
        "SoundDialog"
    }

    fn is_dialog(&self) -> bool {
        true
    }

    fn class(&self) -> &'static KeyClass {
        &SoundKeys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if let Some(typed) = &self.typed {
            let mut keys = vec![
                Self::bind(&SoundKeys::CLOSE),
                Self::bind(&SoundKeys::MOVE).wanting_key(),
                Self::bind(&SoundKeys::FIND),
                Self::bind(&SoundKeys::TYPE).wanting_key(),
            ];
            if !typed.is_empty() {
                keys.push(Self::bind(&SoundKeys::ERASE));
                keys.push(Self::bind(&SoundKeys::COMPLETE));
            }
            return keys;
        }
        if self.flyout.is_some() {
            let mut keys = vec![
                Self::bind(&SoundKeys::CLOSE),
                Self::bind(&SoundKeys::MOVE_IN_FLYOUT).wanting_key(),
                Self::bind(&SoundKeys::CHOOSE),
            ];
            keys.extend(self.trial_keys(app));
            return keys;
        }
        let on_group = self.cursor >= self.top.len();
        let mut keys = vec![
            Self::bind(&SoundKeys::CANCEL),
            Self::bind(&SoundKeys::MOVE).wanting_key(),
        ];
        keys.push(if on_group {
            Self::bind(&SoundKeys::OPEN)
        } else {
            Self::bind(&SoundKeys::CHOOSE)
        });
        keys.push(Self::bind(&SoundKeys::SEARCH));
        keys.extend(self.trial_keys(app));
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        self.said.clear();
        let before = self.under_cursor();
        if item.is(&SoundKeys::CANCEL) {
            app.go_back();
        } else if item.is(&SoundKeys::CLOSE) {
            self.close();
        } else if item.is(&SoundKeys::MOVE) && self.typed.is_some() {
            self.move_among_found(key);
        } else if item.is(&SoundKeys::MOVE) {
            let rows = self.top.len() + self.groups.len();
            self.cursor = stepped_place(self.cursor, rows, arrow_step(key));
        } else if item.is(&SoundKeys::MOVE_IN_FLYOUT) {
            self.move_in_flyout(key);
        } else if item.is(&SoundKeys::OPEN) {
            self.open_flyout();
        } else if item.is(&SoundKeys::CHOOSE) {
            self.choose(app);
        } else if item.is(&SoundKeys::SEARCH) {
            self.typed = Some(String::new());
            self.found_place = 0;
        } else if item.is(&SoundKeys::TYPE) {
            self.type_key(key);
        } else if item.is(&SoundKeys::ERASE) {
            self.erase();
        } else if item.is(&SoundKeys::COMPLETE) {
            self.complete();
        } else if item.is(&SoundKeys::FIND) {
            self.go_to_found();
        } else if item.is(&SoundKeys::LISTEN) {
            if let Some(value) = before {
                self.try_sound(app, value);
            }
        } else if item.is(&SoundKeys::STOP_LISTENING) {
            app.preview.stop();
        }
        // A sound being tried stops as the cursor leaves it, and as the dialog closes.
        let closing = item.is(&SoundKeys::CANCEL) || item.is(&SoundKeys::CHOOSE);
        if app.preview.playing_sound().is_some() && (closing || self.under_cursor() != before) {
            app.preview.stop();
        }
    }

    fn dialog_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = crate::keys::in_order(self.class(), self.keys(app));
        let shown: Vec<KeyItem> = if self.flyout.is_some() && self.typed.is_none() {
            // The flyout lists the keys; the dialog under it keeps the keys it had while closed.
            let mut closed = vec![Self::bind(&SoundKeys::CANCEL), Self::bind(&SoundKeys::MOVE)];
            closed.push(Self::bind(&SoundKeys::OPEN));
            closed.push(Self::bind(&SoundKeys::SEARCH));
            crate::keys::in_order(self.class(), closed)
        } else {
            keys
        };
        let (held, width_of_box) = sized_contents(
            &|inner| heading_lines(&self.title, false, inner),
            &|inner| self.lines(inner),
            &shown,
            width,
        );
        let boxed = box_lines(&held, width_of_box);
        let Some(mut over) = self.flyout_lines(app, width_of_box - DIALOG_MARGIN) else {
            return boxed;
        };
        // The flyout's box is as tall as the dialog's, whatever it holds.
        over.resize(held.len(), Text::default());
        stacked(&boxed, &box_lines(&over, width_of_box))
    }

    fn dialog_shift(&self) -> usize {
        if self.flyout.is_some() && self.typed.is_none() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }

    fn body(&self, _app: &App, _width: usize, _height: usize) -> Vec<Text> {
        Vec::new()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        Vec::new()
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
