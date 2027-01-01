// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A column of a page: what it is under, the switch in its heading, groups of settings, a gap between each group and the
//! next, and the graph beside them, its size the front end's.

use crate::editing::described::ObjectSetting;
use crate::editing::kinds::flag::FlagKind;
use crate::editing::ramp_graph::RampGraph;
use crate::editing::setting::{Setting, SettingId};

/// What a column is under: a heading of its own, or that of the place that shows its object, such as the FX slot an
/// effect is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnHeading {
    Own(String),
    OfPlace,
}

impl ColumnHeading {
    /// The text over the column in a place with a heading.
    pub fn text(&self, of_place: &str) -> String {
        match self {
            ColumnHeading::Own(text) => text.clone(),
            ColumnHeading::OfPlace => of_place.to_string(),
        }
    }
}

/// Some settings of a column that a tab places, under a heading inside the column where they have one.
#[derive(Clone, Debug)]
pub struct PlacedGroup {
    pub heading: Option<&'static str>,
    pub settings: Vec<SettingId>,
}

/// How much of the width of its tab a column takes: what its settings need, half of it, or all of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnShare {
    #[default]
    OfSettings,
    Half,
    Whole,
}

/// The switch is in the heading, and turns every setting of the groups off. `has_room_for_hidden` says that the column is
/// as large while some of its settings are hidden as when all of them show.
#[derive(Clone)]
pub struct PlacedColumn {
    pub heading: Option<ColumnHeading>,
    pub switch: Option<&'static Setting<FlagKind>>,
    pub groups: Vec<PlacedGroup>,
    pub graph: Option<RampGraph>,
    pub has_room_for_hidden: bool,
    pub share: ColumnShare,
}

impl PlacedColumn {
    /// A column of one group, with no heading inside it, no switch and no graph.
    pub fn new(heading: ColumnHeading, settings: Vec<SettingId>) -> PlacedColumn {
        PlacedColumn { heading: Some(heading), ..PlacedColumn::from_settings(settings) }
    }

    /// A column of one group under a heading of its own.
    pub fn from_heading(heading: &str, settings: Vec<SettingId>) -> PlacedColumn {
        PlacedColumn::new(ColumnHeading::Own(heading.to_string()), settings)
    }

    /// A column of one group with nothing over it.
    pub fn from_settings(settings: Vec<SettingId>) -> PlacedColumn {
        let groups = vec![PlacedGroup { heading: None, settings }];
        PlacedColumn {
            heading: None,
            switch: None,
            groups,
            graph: None,
            has_room_for_hidden: false,
            share: ColumnShare::OfSettings,
        }
    }

    pub fn with_share(self, share: ColumnShare) -> PlacedColumn {
        PlacedColumn { share, ..self }
    }

    pub fn with_room_for_hidden(self) -> PlacedColumn {
        PlacedColumn { has_room_for_hidden: true, ..self }
    }

    pub fn with_switch(self, switch: &'static Setting<FlagKind>) -> PlacedColumn {
        PlacedColumn { switch: Some(switch), ..self }
    }

    /// The settings of its groups, without its switch.
    pub fn settings(&self) -> impl Iterator<Item = &SettingId> {
        self.groups.iter().flat_map(|group| &group.settings)
    }

    /// The column with only the settings that a question is true of, and only the groups that have any left.
    pub fn retaining(mut self, is_wanted: impl Fn(&SettingId) -> bool) -> PlacedColumn {
        for group in &mut self.groups {
            group.settings.retain(&is_wanted);
        }
        self.groups.retain(|group| !group.settings.is_empty());
        self
    }
}

/// A column: its heading, none over the settings a tab shows above its columns, and its groups of settings, top to
/// bottom.
pub(crate) struct Column<O, C> {
    pub(crate) heading: Option<ColumnHeading>,
    pub(crate) groups: Vec<Vec<ObjectSetting<O, C>>>,
}

impl<O, C> Column<O, C> {
    /// Every setting of the column, its groups in order.
    pub(crate) fn settings(&self) -> impl Iterator<Item = &ObjectSetting<O, C>> {
        self.groups.iter().flatten()
    }
}
