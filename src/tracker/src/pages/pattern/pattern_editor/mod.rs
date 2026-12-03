// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a pattern, in a rows view or a piano roll.

mod cursor;
mod describing;
mod drawing;
mod header;
mod key_table;
mod kit;
mod roll;
mod roll_edits;
mod row_edits;

use llamatron_engine::units::{seconds_at, DEFAULT_TEMPO};
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_previews;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{Row, Section};
#[cfg(test)]
use llamatron_names::spec;
use llamatron_names::{fill, page_names};
use llamatron_strings::{labels, messages, named};

use self::cursor::{RollCursor, RowsCursor};
use self::kit::KitCursor;
use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::keybindings::{KeyClass, PatternEditor as Keys};
use crate::keys::shown::KeyItem;
use crate::music::chord_text::{ChordInWords, ChordScale};
use crate::music::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, slot_name, slot_rows,
};
use crate::music::patterns::{
    self, pattern_scale, scale_half_steps, scale_root, scales_of_pattern, value,
};
use crate::page_core::app::App;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{
    body_room, clock_from_rational, follow_name, item_crumb, named_exists, Drawn, Duration,
    Identity, Keyed, ListenOwner, Named, Page,
};
use crate::pages::pattern::rows_view::Rows;
use crate::playback::realtime::preview::ListenedPattern;
use crate::screen::themes::{self, Color};
use crate::widgets::geometry::Size;

const DIATONIC_NOTES: usize = 7;

const LINES_AROUND_ROWS: usize = 7;
const LINES_AFTER_GRID: usize = 2;
const LEGEND_LINES: usize = 4;
const REFERENCE_OCTAVE: i64 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Rows,
    Roll,
    Kit,
}

pub struct PatternEditor {
    pub name: String,
    step: usize,
    first_step: usize,
    rows: RowsCursor,
    roll: RollCursor,
    kit: KitCursor,
    opener_crumbs: Option<Vec<String>>,
    opened_track: Option<String>,
}

impl PatternEditor {
    pub fn new(name: &str) -> PatternEditor {
        PatternEditor {
            name: name.to_string(),
            step: 0,
            first_step: 0,
            rows: RowsCursor {
                gauge_rows: DIATONIC_NOTES,
                ..RowsCursor::default()
            },
            roll: RollCursor::default(),
            kit: KitCursor::default(),
            opener_crumbs: None,
            opened_track: None,
        }
    }

    pub fn opened_from(name: &str, opener_crumbs: Vec<String>, track: &str) -> PatternEditor {
        PatternEditor {
            opener_crumbs: Some(opener_crumbs),
            opened_track: Some(track.to_string()),
            ..PatternEditor::new(name)
        }
    }

    fn listened(&self) -> ListenedPattern {
        ListenedPattern {
            pattern: self.name.clone(),
            opened_track: self.opened_track.clone(),
        }
    }

    pub fn opened_for_preview(key: &str, opener_crumbs: Vec<String>) -> PatternEditor {
        PatternEditor {
            opener_crumbs: Some(opener_crumbs),
            ..PatternEditor::new(key)
        }
    }

    fn on_roll(&self, app: &App) -> bool {
        self.view(app) == View::Roll
    }

    fn view(&self, app: &App) -> View {
        let pattern = app.document.setlist().pattern(&self.name);
        match pattern.map(Pattern::kind) {
            Some(TrackKind::Kit) => View::Kit,
            Some(TrackKind::Normal) if app.session.on_roll => View::Roll,
            _ => View::Rows,
        }
    }

    fn step_count(&self, app: &App) -> usize {
        app.document
            .setlist()
            .pattern(&self.name)
            .map_or(1, |pattern| pattern.step_count() as usize)
    }

    pub(super) fn rows<'a>(&self, app: &'a App) -> Rows<'a> {
        let setlist = app.document.setlist();
        let song = app.document.song();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .pattern(&self.name)
            .expect("the editor's pattern is in the set");
        let default_octave = if pattern.is_drum() {
            setlist.default_drum_octave()
        } else {
            setlist.default_octave()
        };
        let (keyswitch_slots, keyswitch_hint) =
            slot_rows(app, &self.name, self.opened_track.as_deref());
        let (instrument, _) = keyswitch_instrument(app, &self.name, self.opened_track.as_deref());
        let keyswitches = instrument_keyswitches(app, instrument.as_deref());
        let slot_names = (0..keyswitches.len())
            .map(|slot| slot_name(&keyswitches, slot))
            .collect();
        Rows {
            setlist,
            song,
            pattern,
            name: self.name.clone(),
            scale: pattern_scale(setlist, song, &self.name),
            open: &app.session.open_sections,
            gauge_rows: self.rows.gauge_rows,
            default_octave,
            keyswitch_slots,
            slot_names,
            keyswitch_hint,
        }
    }

    fn change_pattern(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut Pattern) -> Result<(), String>,
    ) {
        let name = self.name.clone();
        let mut refusal = None;
        app.document.change_set(|setlist| {
            if let Some(pattern) = setlist.pattern_mut(&name) {
                if let Err(problem) = change(pattern) {
                    refusal = Some(problem);
                }
            }
        });
        if let Some(refusal) = refusal {
            app.refuse(&refusal);
        }
    }

    fn whole_pattern_target(&self, app: &App) -> super::whole_pattern::PatternTarget {
        let step = self.cursor_step(app);
        let setlist = app.document.setlist();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .pattern(&self.name)
            .expect("the editor's pattern is in the set");
        let kind = pattern.kind();
        let default_octave = if kind.is_drum() {
            setlist.default_drum_octave()
        } else {
            setlist.default_octave()
        };
        let scale_size = (!kind.is_drum())
            .then(|| {
                scales_of_pattern(setlist, app.document.song(), &self.name)
                    .first()
                    .cloned()
            })
            .flatten()
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64);
        super::whole_pattern::PatternTarget {
            name: self.name.clone(),
            step,
            steps: pattern.step_count() as usize,
            kind,
            default_octave,
            scale_size,
            step_size: setlist.pattern_step_size(pattern),
        }
    }
}

impl Named for PatternEditor {
    fn name(&self) -> &'static str {
        "PatternEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for PatternEditor {
    fn lay_out(&mut self, app: &App, screen: Size) {
        let room = body_room(&*self, app, screen.width, screen.height);
        self.clamp_cursor_and_scroll(app, screen.width, room);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let view = self.view(app);
        let mut keys = view.keys().keys(self, app);
        if view == View::Rows {
            keys.extend(self.cursor_row_keys(app));
        }
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let view = self.view(app);
        if let Some(act) = view.keys().action_for(item) {
            act(self, app, &KeyPress { item, key });
        } else if view == View::Rows {
            self.press_cursor_row(app, item, key);
        }
    }
}

impl Identity for PatternEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = Section::PATTERNS;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        if instrument_previews::is_preview(&self.name) {
            return app.document.setlist().pattern(&self.name).is_some();
        }
        named_exists(app, Section::PATTERNS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        let Some(opener) = &self.opener_crumbs else {
            return vec![
                labels::Crumb::PATTERNS.to_string(),
                item_crumb(self.name.as_str()),
            ];
        };
        let mut crumbs = opener.clone();
        if instrument_previews::is_preview(&self.name) {
            crumbs.push(labels::MSG_PREVIEW_PATTERN_CRUMB.to_string());
            return crumbs;
        }
        crumbs.push(named(
            labels::MSG_PATTERN_CRUMB,
            &[(fill::NAME, self.name.as_str().into())],
        ));
        crumbs
    }

    fn caption(&self, app: &App) -> Option<String> {
        if self.view(app) == View::Kit {
            let name = patterns::shown_pattern_name(&self.name);
            let words = [
                (fill::NAME, name.as_str().into()),
                (fill::COUNT, self.voice_count(app).into()),
            ];
            return Some(named(labels::MSG_KIT_PATTERN_CAPTION, &words));
        }
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::PATTERNS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (
                    fill::NAME,
                    patterns::shown_pattern_name(&self.name).as_str().into(),
                ),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::PATTERNS)
    }

    fn duration(&self, app: &App) -> Duration {
        let setlist = app.document.setlist();
        let song = app.document.song();
        let Some(pattern) = setlist.pattern(&self.name) else {
            return Duration::Nothing;
        };
        let tempo = llamatron_model::schema::validation::number(&song.tempo())
            .unwrap_or(Rational::whole(DEFAULT_TEMPO));
        let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
        Duration::Clock(clock_from_rational(seconds))
    }
}

impl Page for PatternEditor {
    /// A preview pattern is heard as part of its instrument's page, which opened this one.
    fn listen_owner(&self) -> ListenOwner {
        if instrument_previews::is_preview(&self.name) {
            ListenOwner::PageUnder
        } else {
            ListenOwner::ThisPage
        }
    }

    fn go_to_row(&mut self, _app: &App, row: &str) {
        if row == page_names::TOP {
            self.rows.row = 0;
            self.rows.first_row = 0;
        } else if let Ok(step) = row.parse() {
            self.step = step;
        }
    }

    fn resting_status(&self, app: &App) -> String {
        match self.view(app) {
            View::Rows | View::Roll => self.chord_at_cursor(app),
            View::Kit => self.describe_hit(app),
        }
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        match self.view(app) {
            View::Rows => self.rows_body(app, width, height),
            View::Roll => self.roll_body(app, width, height),
            View::Kit => {
                let size = Size { width, height };
                let pattern = app.document.setlist().pattern(&self.name);
                pattern.map_or(Drawn::unmapped(Vec::new()), |pattern| {
                    self.kit_body(app, pattern, size)
                })
            }
        }
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

impl PatternEditor {
    /// What the status line says of the chord under the cursor, or nothing.
    fn chord_at_cursor(&self, app: &App) -> String {
        let step = self.cursor_step(app);
        let setlist = app.document.setlist();
        let Some(pattern) = setlist.pattern(&self.name) else {
            return String::new();
        };
        let Some(Data::Whole(degree)) = value(pattern, Row::DEGREE, step) else {
            return String::new();
        };
        let text = |row: &str| match value(pattern, row, step) {
            Some(Data::Text(text)) => Some(text.clone()),
            Some(Data::Whole(whole)) => Some(whole.to_string()),
            _ => None,
        };
        let Some(symbol) = text(Row::CHORD) else {
            return String::new();
        };
        if pattern.is_drum() {
            return String::new();
        }
        let song = app.document.song();
        let scale = scales_of_pattern(setlist, song, &self.name)
            .first()
            .and_then(|name| {
                let held = setlist.named_scale(name)?;
                ChordScale::new(&scale_root(setlist, name), held.kind().as_str()?)
            });
        let tensions = value(pattern, Row::TENSION, step)
            .and_then(Data::as_list)
            .map(|tensions| {
                tensions
                    .iter()
                    .filter_map(|tension| tension.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let chord = ChordInWords {
            scale,
            degree: *degree as i64,
            accidental: text(Row::ACCIDENTAL),
            kind: text(Row::CHORD_SCALE),
            symbol: Some(symbol),
            tensions,
            own_degree: None,
            single_note: true,
            doubling: None,
        };
        chord.status_text(&named(
            messages::MSG_RESTING_STEP,
            &[(fill::STEP, (step + 1).into())],
        ))
    }
}

#[cfg(test)]
mod tests;
