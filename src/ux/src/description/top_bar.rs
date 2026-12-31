// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::glass_color::GlassColor;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;

/// Whether the box's look is switched off by its power key; and what is on the bar, from its left, those that play at
/// its right end. The keys' cursor is on the button of an action while the keys are on the bar. There are no program
/// buttons in a window too narrow for them.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarDescription {
    pub is_off: bool,
    pub set_buttons: Vec<UiBarButton>,
    pub set_name: String,
    pub save_button: Option<UiBarButton>,
    pub global_button: Option<UiBarButton>,
    pub file_buttons: Vec<UiBarButton>,
    pub song: UiCurrentSong,
    pub list_buttons: Vec<UiBarButton>,
    pub program_buttons: Vec<UiBarButton>,
    pub play_buttons: Vec<UiBarButton>,
    pub cursor: Option<Command>,
    pub glass_color: GlassColor,
    /// The size of the glass's type, as a percentage of the size its tokens declare.
    #[ts(type = "number")]
    pub type_size_percent: i64,
}

/// The current song's three buttons: the one that opens its page, the one with its name, which opens the window of the
/// set's songs, and the one with its tempo, such as "156 BPM", which asks for another.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiCurrentSong {
    pub page_button: Option<UiBarButton>,
    pub name: String,
    pub songs_button: Option<UiBarButton>,
    pub tempo_text: String,
    pub tempo_button: Option<UiBarButton>,
}

impl UiTopBarDescription {
    /// Every button of the bar, from its left.
    pub fn buttons(&self) -> impl Iterator<Item = &UiBarButton> {
        let song = &self.song;
        let after_name = self.save_button.iter().chain(&self.global_button);
        let of_song = song.page_button.iter().chain(&song.songs_button).chain(&song.tempo_button);
        let after_song = self.list_buttons.iter().chain(&self.program_buttons);
        self.set_buttons
            .iter()
            .chain(after_name)
            .chain(&self.file_buttons)
            .chain(of_song)
            .chain(after_song)
            .chain(&self.play_buttons)
    }
}
