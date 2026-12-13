// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a pattern, in its steps, its piano roll or a kit's grid; the session holds its view and draws
//! it, and this page takes its keys.

mod cursor;
mod key_table;
mod kit;
mod roll_edits;
mod row_edits;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::units::seconds_at;
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_model::objects::{instrument_previews, song};
use llamatron_session::document::history::Renames;
use llamatron_session::drawing::geometry::Size;
use llamatron_session::drawing::map::PageImage;
use llamatron_session::music::chord_text::ChordInWords;
use llamatron_session::music::patterns::{self, scale_half_steps, scales_of_pattern, value};
use llamatron_session::music::scene_notes::chord_scale;
use llamatron_session::pattern_page::{PatternPage, PatternShown, PatternView};
use llamatron_session::playback::clock::clock_from_rational;
use llamatron_session::playback::realtime::preview::PatternToHear;
use llamatron_strings::messages;

use crate::constants::pages;
use crate::keybindings::{KeyClass, PatternEditor as Keys};
use crate::keys::shown::KeyItem;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{
    body_room, header_lines, item_crumb, named_exists, HasKeyClass, Identity, Keyed, ListenOwner,
    Page, ReportedTime,
};
use crate::page_core::typed_digits::TypedDigits;
use crate::pages::listening::sounding_step;
use crate::prelude::*;
use crate::screen::themes::{self, Color};

const LEGEND_LINES: usize = 4;

pub(crate) struct PatternEditor {
    pub(crate) name: String,
    view: PatternView,
    typed: TypedDigits,
    opener_crumbs: Option<Vec<String>>,
    opened_track: Option<String>,
}

impl PatternEditor {
    /// A pattern's page as it opens, in the view and with the sections open that the last pattern's page had.
    pub(crate) fn new(app: &App, name: &str) -> PatternEditor {
        PatternEditor {
            name: name.to_string(),
            view: app.view.pattern.reopened(),
            typed: TypedDigits::default(),
            opener_crumbs: None,
            opened_track: None,
        }
    }

    pub(crate) fn opened_from(
        app: &App,
        name: &str,
        opener_crumbs: Vec<String>,
        track: &str,
    ) -> PatternEditor {
        PatternEditor {
            opener_crumbs: Some(opener_crumbs),
            opened_track: Some(track.to_string()),
            ..PatternEditor::new(app, name)
        }
    }

    fn listened(&self) -> PatternToHear {
        PatternToHear { pattern: self.name.clone(), opened_track: self.opened_track.clone() }
    }

    pub(crate) fn opened_for_preview(
        app: &App,
        key: &str,
        opener_crumbs: Vec<String>,
    ) -> PatternEditor {
        PatternEditor { opener_crumbs: Some(opener_crumbs), ..PatternEditor::new(app, key) }
    }

    /// The page as the session reads and draws it.
    fn page<'a>(&'a self, app: &'a App) -> PatternPage<'a> {
        PatternPage {
            document: &app.session.document,
            name: &self.name,
            opened_track: self.opened_track.as_deref(),
            view: &self.view,
        }
    }

    fn on_roll(&self, app: &App) -> bool {
        self.page(app).shown() == PatternShown::PianoRoll
    }

    /// What Tab does, which the next pattern's page opens with too.
    fn show_next_view(&mut self, app: &mut App) {
        self.view.show_next(&app.session.document, &self.name);
        app.view.pattern = self.view.clone();
    }

    fn change_pattern(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut Pattern) -> Result<(), String>,
    ) {
        let name = self.name.clone();
        let mut refusal = None;
        app.session.document.change_set(|setlist| {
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
        let page = self.page(app);
        let step = page.cursor_step();
        let setlist = app.session.document.setlist();
        let pattern = page.pattern();
        let kind = pattern.get(&TRACK_TYPE);
        let scale_size = (!kind.is_drum())
            .then(|| {
                scales_of_pattern(setlist, app.session.document.song(), &self.name).first().cloned()
            })
            .flatten()
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64);
        super::whole_pattern::PatternTarget {
            name: self.name.clone(),
            step,
            steps: pattern.step_count() as usize,
            kind,
            default_octave: setlist.pattern_default_octave(pattern),
            scale_size,
            step_size: setlist.pattern_step_size(pattern),
        }
    }
}

impl HasKeyClass for PatternEditor {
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
        let screen_height = app.screen.height;
        let gauge_room =
            screen_height.saturating_sub(header_lines(&*self, screen_height) + LEGEND_LINES);
        let body = Size { width: screen.width, height: room };
        self.view = self.page(app).laid_out(body, gauge_room);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let shown = self.page(app).shown();
        let mut keys = key_table::view_keys(shown).keys(self, app);
        if shown == PatternShown::Steps {
            keys.extend(self.cursor_row_keys(app));
        }
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let shown = self.page(app).shown();
        if let Some(act) = key_table::view_keys(shown).action_for(item) {
            act(self, app, &KeyPress { item, key });
        } else if shown == PatternShown::Steps {
            self.press_cursor_row(app, item, key);
        }
    }
}

impl Identity for PatternEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = SetSectionWords::PATTERNS;
        renames.follow(&mut self.name, section);
    }

    fn still_exists(&self, app: &App) -> bool {
        if instrument_previews::is_preview(&self.name) {
            return app.session.document.setlist().pattern(&self.name).is_some();
        }
        named_exists(app, SetSectionWords::PATTERNS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        let Some(opener) = &self.opener_crumbs else {
            return vec![labels::Crumb::PATTERNS.to_string(), item_crumb(self.name.as_str())];
        };
        let mut crumbs = opener.clone();
        if instrument_previews::is_preview(&self.name) {
            crumbs.push(labels::MSG_PREVIEW_PATTERN_CRUMB.to_string());
            return crumbs;
        }
        crumbs.push(named(labels::MSG_PATTERN_CRUMB, &[(fill::NAME, self.name.as_str().into())]));
        crumbs
    }

    fn caption(&self, app: &App) -> Option<String> {
        if self.page(app).shown() == PatternShown::KitGrid {
            let name = patterns::shown_pattern_name(&self.name);
            let count = self.page(app).voice_count();
            let words = [(fill::NAME, name.as_str().into()), (fill::COUNT, count.into())];
            return Some(named(labels::MSG_KIT_PATTERN_CAPTION, &words));
        }
        let what = SetSection::Patterns.shown_name().to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, patterns::shown_pattern_name(&self.name).as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::PATTERNS)
    }

    fn duration(&self, app: &App) -> ReportedTime {
        let setlist = app.session.document.setlist();
        let song = app.session.document.song();
        let Some(pattern) = setlist.pattern(&self.name) else {
            return ReportedTime::Nothing;
        };
        let tempo = song.get(&song::TEMPO);
        let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
        ReportedTime::Clock(clock_from_rational(seconds))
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
        if row == pages::TOP {
            self.view.rows.row = 0;
            self.view.rows.first_row = 0;
        } else if let Ok(step) = row.parse() {
            self.view.step = step;
        }
    }

    fn resting_status(&self, app: &App) -> String {
        match self.page(app).shown() {
            PatternShown::Steps | PatternShown::PianoRoll => self.chord_at_cursor(app),
            PatternShown::KitGrid => self.page(app).describe_hit(),
        }
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage {
        let sounding = sounding_step(app, &self.name);
        self.page(app).drawn(Size { width, height }, sounding)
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
        let step = self.page(app).cursor_step();
        let setlist = app.session.document.setlist();
        let Some(pattern) = setlist.pattern(&self.name) else {
            return String::new();
        };
        let Some(Data::Whole(degree)) = value(pattern, PatternRowWords::DEGREE, step) else {
            return String::new();
        };
        let text = |row: &str| match value(pattern, row, step) {
            Some(Data::Text(text)) => Some(text.clone()),
            Some(Data::Whole(whole)) => Some(whole.to_string()),
            _ => None,
        };
        let Some(symbol) = text(PatternRowWords::CHORD) else {
            return String::new();
        };
        if pattern.is_drum() {
            return String::new();
        }
        let song = app.session.document.song();
        let scale = scales_of_pattern(setlist, song, &self.name)
            .first()
            .and_then(|name| chord_scale(setlist, name));
        let tensions = value(pattern, PatternRowWords::TENSION, step)
            .and_then(Data::as_list)
            .map(|tensions| {
                tensions.iter().filter_map(|tension| tension.as_str().map(str::to_string)).collect()
            })
            .unwrap_or_default();
        let chord = ChordInWords {
            scale,
            degree: *degree as i64,
            accidental: text(PatternRowWords::ACCIDENTAL),
            kind: text(PatternRowWords::CHORD_SCALE),
            symbol: Some(symbol),
            tensions,
            own_degree: None,
            single_note: true,
            doubling: None,
        };
        chord.status_text(&named(messages::MSG_RESTING_STEP, &[(fill::STEP, (step + 1).into())]))
    }
}

#[cfg(test)]
mod tests;
