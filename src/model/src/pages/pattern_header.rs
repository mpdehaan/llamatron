// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of a pattern's settings as the header over its drawing shows them, a cell each.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, labels, marks, messages, named, names, shown};

use crate::addresses::scope::ReadScope;
use crate::objects::instrument::previews::preview_scale_instrument;
use crate::objects::naming::same_name;
use crate::objects::pattern::notes::{self, scale_half_steps, scale_root, scales_of_pattern};
use crate::objects::pattern::{
    Pattern, DIRECTION, ENTRY_SIZE, SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE,
};
use crate::objects::scale::KIND;

/// A pattern of the set, by name, read on a song, with the step size it plays at: what its header's cells say.
pub struct PatternHeaderCells<'a> {
    scope: ReadScope<'a>,
    name: &'a str,
    pattern: &'a Pattern,
    step_size: Rational,
}

/// What a header says after a setting, given the pattern's own value: nothing where the pattern has one.
fn whose<T>(own: Option<&T>) -> &'static str {
    match own {
        Some(_) => "",
        None => marks::MSG_FROM_SONG_SHOWN,
    }
}

impl<'a> PatternHeaderCells<'a> {
    /// The cells of a pattern of a name, read on the song of a scope.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    pub fn new(scope: ReadScope<'a>, name: &'a str) -> PatternHeaderCells<'a> {
        let pattern = scope.setlist().pattern(name).expect("the page's pattern is in the set");
        let step_size = scope.setlist().pattern_step_size(pattern);
        PatternHeaderCells { scope, name, pattern, step_size }
    }

    pub fn pattern(&self) -> &'a Pattern {
        self.pattern
    }

    pub fn steps_cell(&self) -> String {
        let steps = self.pattern.step_count().to_string();
        named(marks::MSG_STEPS_HEADER, &[(fill::STEPS, steps.as_str().into())])
    }

    pub fn step_size_cell(&self) -> String {
        let size = self.step_size.to_string();
        let words = [
            (fill::SIZE, size.as_str().into()),
            (fill::WHOSE, whose(self.pattern.own(&STEP_SIZE).as_ref()).into()),
        ];
        named(marks::MSG_STEP_SIZE_SHOWN, &words)
    }

    pub fn drum_cell(&self) -> String {
        let drum = if self.pattern.is_drum() { marks::MSG_DRUM_ON } else { marks::MSG_DRUM_OFF };
        named(marks::MSG_DRUM_HEADER, &[(fill::DRUM, drum.into())])
    }

    pub fn direction_cell(&self) -> String {
        let direction = as_words(self.pattern.get(&DIRECTION).word());
        named(marks::MSG_DIRECTION_HEADER, &[(fill::DIRECTION, direction.as_str().into())])
    }

    /// The time signature, the pattern's own, else the song's, marked as the song's.
    pub fn time_signature_cell(&self) -> String {
        let own = self.pattern.own(&TIME_SIGNATURE);
        let signature = own.unwrap_or_else(|| self.scope.song().get(&TIME_SIGNATURE)).to_text();
        let words = [
            (fill::SIGNATURE, signature.as_str().into()),
            (fill::WHOSE, whose(own.as_ref()).into()),
        ];
        named(marks::MSG_TIME_SIGNATURE_SHOWN, &words)
    }

    /// The entry size, the pattern's own, else the song's, else the step size, marked where it is not the pattern's.
    pub fn entry_size_cell(&self) -> String {
        let own = self.pattern.own(&ENTRY_SIZE);
        let entry_size =
            own.or_else(|| self.scope.song().own(&ENTRY_SIZE)).unwrap_or(self.step_size);
        named(
            marks::MSG_ENTRY_SIZE_SHOWN,
            &[
                (fill::SIZE, entry_size.to_string().as_str().into()),
                (fill::WHOSE, whose(own.as_ref()).into()),
            ],
        )
    }

    /// The scale the pattern plays in, said as written for a length where the pattern names a length no scale it
    /// plays in has.
    pub fn scale_text(&self) -> String {
        let scale_text = self.scale_named();
        let Some(length) = self.pattern.own(&SCALE_LENGTH) else {
            return scale_text;
        };
        let setlist = self.scope.setlist();
        let scales = scales_of_pattern(setlist, self.scope.song(), self.name);
        let unsuited =
            scales.iter().any(|scale| scale_half_steps(setlist, scale).len() as i64 != length);
        if !unsuited {
            return scale_text;
        }
        named(
            labels::MSG_WRITTEN_FOR,
            &[(fill::SCALE, scale_text.as_str().into()), (fill::LENGTH, length.into())],
        )
    }

    fn scale_named(&self) -> String {
        if self.pattern.is_drum() {
            return shown::scale_heading(labels::MSG_NO_SCALE_NEEDED);
        }
        let scales = scales_of_pattern(self.scope.setlist(), self.scope.song(), self.name);
        match scales.as_slice() {
            [] => shown::scale_heading(messages::MSG_NO_SCALE),
            [scale] => self.one_scale_heading(scale),
            _ => labels::MSG_SEVERAL_SCALES.to_string(),
        }
    }

    /// A scale's name, with its root and kind beside it where the name does not say them.
    fn one_scale_heading(&self, scale: &str) -> String {
        let setlist = self.scope.setlist();
        let root = scale_root(setlist, scale);
        let kind = setlist.named_scale(scale).map_or(String::new(), |found| found.get(&KIND));
        let default = named(
            names::MSG_DEFAULT_SCALE_NAME,
            &[(fill::ROOT, root.as_str().into()), (fill::KIND, kind.as_str().into())],
        );
        let legacy = named(
            names::MSG_LEGACY_SCALE_NAME,
            &[
                (fill::ROOT, root.as_str().into()),
                (fill::KIND, as_title(&as_words(&kind)).as_str().into()),
            ],
        );
        if same_name(scale, &default) || same_name(scale, &legacy) {
            return shown::scale_heading(scale);
        }
        let notes = shown::scale_root_and_kind(&root, &kind);
        if preview_scale_instrument(scale).is_some() {
            return shown::scale_heading(&notes);
        }
        let name = notes::shown_scale_name(scale);
        let with_notes = named(
            marks::MSG_SCALE_SHOWN,
            &[(fill::NAME, name.as_str().into()), (fill::NOTES, notes.as_str().into())],
        );
        shown::scale_heading(&with_notes)
    }
}
