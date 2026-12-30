// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines of the box of a section under the notes: a setting of the steps, with a value a step, or a setting of the
//! clip that the pattern's page was opened from, with one value.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;

use super::PatternRows;
use crate::addresses::addressed::SettingRows as _;
use crate::addresses::ClipRef;
use crate::fields::shown_rows::shown_row;
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::clip;
use crate::pages::row_sections::RowSection;

/// A setting of a clip of the current song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipSetting {
    pub clip: ClipRef,
    pub setting: SettingId,
}

/// A line of a box, a setting of the steps by its row's word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxLine {
    Steps(&'static str),
    Clip(ClipSetting),
}

/// The setting of the clip that a row of the steps uses.
fn setting_of_clip(row: &str) -> Option<SettingId> {
    (row == PatternRowWords::GRAB).then(|| clip::GRAB_TRACK.id())
}

impl PatternRows<'_> {
    /// Each row of a section, and after it the setting of the clip that it uses.
    pub fn box_lines(&self, section: RowSection) -> Vec<BoxLine> {
        let with_clip_setting = |row: &'static str| {
            let of_clip = setting_of_clip(row).and_then(|setting| self.clip_setting(setting));
            std::iter::once(BoxLine::Steps(row)).chain(of_clip.map(BoxLine::Clip))
        };
        self.section_rows(section).into_iter().flat_map(with_clip_setting).collect()
    }

    /// The line that the cursor is on in a section's box, by its place among the box's, limited to the last.
    pub fn box_line_at(&self, section: RowSection, place: usize) -> Option<BoxLine> {
        let lines = self.box_lines(section);
        lines.get(place.min(lines.len().checked_sub(1)?)).copied()
    }

    pub fn line_label(&self, line: BoxLine) -> String {
        match line {
            BoxLine::Steps(row) => self.label(row),
            BoxLine::Clip(of_clip) => self
                .clip_row(of_clip)
                .map_or_else(String::new, |row| of_clip.clip.labels(&row).shown),
        }
    }

    pub fn clip_value(&self, of_clip: ClipSetting) -> String {
        self.clip_row(of_clip).map_or_else(String::new, |row| shown_row(&row).text.whole())
    }

    fn clip_row(&self, of_clip: ClipSetting) -> Option<ResolvedRow> {
        of_clip.clip.row(self.scope, of_clip.setting)
    }

    /// None where the page was opened from no clip, or where its clip does not have the setting.
    fn clip_setting(&self, setting: SettingId) -> Option<ClipSetting> {
        let opened = self.opened_from.clip()?;
        let scene = self.scope.song().clip_scene(opened.scene, opened.track)?;
        let of_clip = ClipSetting { clip: ClipRef { scene, track: opened.track }, setting };
        self.clip_row(of_clip).filter(|row| row.is_visible).map(|_| of_clip)
    }
}
