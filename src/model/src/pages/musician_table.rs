// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician's table of sections: a row for each kind of section the song's scenes are or the Musician names, in the
//! kinds' order, with whether it plays there and how.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::marks;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::musician_section::MusicianSectionRef;
use crate::addresses::scope::ReadScope;
use crate::objects::choices::musician::SectionForm;
use crate::objects::choices::scene_section::SceneSection;
use crate::objects::generators::musician::{self, PLAYED, PLAYS};
use crate::objects::scene;
use crate::pages::page_tab::{PageRow, PageTable, PageTableColumn, PageTableRow};

/// The Musician's sections as a table; None where the song's scenes are of no kind and the Musician names none.
pub fn musician_table(scope: ReadScope<'_>, address: &GeneratorAddress) -> Option<PageTable> {
    let settings = address.settings(scope)?;
    let named = musician::sections(&settings).items;
    let is_used = |kind: &SceneSection| {
        let is_named = named.iter().any(|item| item.name == kind.word());
        is_named
            || scope.song().scenes().iter().any(|each| each.own(&scene::SECTION) == Some(*kind))
    };
    let row = |kind: &SceneSection| {
        let section = MusicianSectionRef { musician: address.clone(), kind: *kind };
        let rows = section.shared();
        let cell = |setting| Some(PageRow::Setting { rows: rows.clone(), setting });
        PageTableRow {
            label: kind.word().to_string(),
            cells: vec![cell(PLAYS.id()), cell(PLAYED.id())],
            remark: None,
            is_idle: false,
        }
    };
    let rows: Vec<PageTableRow> =
        SceneSection::ALL.iter().filter(|kind| is_used(kind)).map(row).collect();
    (!rows.is_empty()).then(|| PageTable { columns: section_columns(), rows })
}

/// The table's columns: whether it plays, by its toggle's marks, and how, by its words and the mark of sitting out.
fn section_columns() -> Vec<PageTableColumn> {
    let toggles = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
    let forms = SectionForm::WORDS.iter().chain([&marks::MSG_SITS_OUT_SHOWN]);
    vec![
        PageTableColumn { heading: PLAYS.label(), values: toggles.map(str::to_string).to_vec() },
        PageTableColumn {
            heading: PLAYED.label(),
            values: forms.map(|form| form.to_string()).collect(),
        },
    ]
}
