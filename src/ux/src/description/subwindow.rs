// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subwindow: a frame over the page, or a dropdown under the thing it opened from; one at a time.

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use serde::Serialize;
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::details::{UiTabLabel, UiTabRow};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::patterns::UiPatternsPart;
use crate::window::targets::UiTargetId;

/// Whether a subwindow is open: a dialog with its title, its style, whether it is alone on the window's glass, nothing
/// else drawn there, the action a click on the glass round it closes it by, the button in its upper right corner that
/// closes it where it has one, its tabs where it has them, what it contains, in one of the looks, the looks of its
/// other tabs, drawn unseen under it so that the dialog's size is that of its largest tab, a box to type into where it
/// asks for a text, such as a file's name, and the buttons under that, such as OK and Cancel, with the one the keys'
/// cursor is on where it has one; a picker's with the line its search is typed on, over its list; where one is open,
/// the dropdown of a field of the dialog, which alone takes the keys then; what a dialog about files shows besides, or
/// the window of the patterns; and the question asked over it, where one is, which alone takes the keys and the clicks
/// then; or a dropdown, a list touching the thing it opened from, just below it (or, with no room there, above it), the
/// page under it as it was, its title over its list and the text at its foot, where it has them.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "state")]
pub enum UiSubwindowDescription {
    Closed,
    Open {
        title: String,
        style: UiSubwindowStyle,
        is_alone: bool,
        close: Option<Command>,
        close_button: Option<UiBarButton>,
        tabs: UiTabRow,
        look: Box<UiPageDescription>,
        unseen_tabs: Vec<UiPageDescription>,
        text_box: Option<UiTextBox>,
        buttons: Vec<UiBarButton>,
        button_cursor: Option<Command>,
        search: Option<UiSearchLine>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        dropdown: Option<Box<UiSubwindowDescription>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        files: Option<Box<UiFilesPart>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        patterns: Option<Box<UiPatternsPart>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        question: Option<Box<UiSubwindowDescription>>,
    },
    Dropdown {
        anchor: UiDropdownAnchor,
        list: UiListDescription,
        search: Option<UiSearchLine>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        title: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        foot: Option<UiDropdownFoot>,
    },
}

/// What stands at the foot of a dropdown, under its list: the text of the choice the cursor is on, and the cells of the
/// widest of its choices' texts, so that the dropdown keeps its width as the cursor moves.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiDropdownFoot {
    pub text: String,
    pub widest_cells: u32,
}

impl UiSubwindowDescription {
    /// A window of settings, one style for them all: its name in its title bar with the X that closes it, over a look. No
    /// button of it applies or cancels, since each change in it applies at once; a click outside it closes it and does
    /// its own work.
    pub fn settings_window(name: &str, look: UiPageDescription) -> UiSubwindowDescription {
        UiSubwindowDescription::dialog(name, UiSubwindowStyle::Settings, look, Vec::new())
            .closed_by_buttons_alone()
            .with_close_button()
    }

    /// A dialog over the glass with its title and its style, containing a look, closed by Back (ESC) or a click on the
    /// glass round it, and buttons under the look.
    pub fn dialog(
        title: &str,
        style: UiSubwindowStyle,
        look: UiPageDescription,
        buttons: Vec<UiBarButton>,
    ) -> UiSubwindowDescription {
        UiSubwindowDescription::Open {
            title: title.to_string(),
            style,
            is_alone: false,
            close: Some(Command::Back),
            close_button: None,
            tabs: UiTabRow::new(Vec::new()),
            look: Box::new(look),
            unseen_tabs: Vec::new(),
            text_box: None,
            buttons,
            button_cursor: None,
            search: None,
            dropdown: None,
            files: None,
            patterns: None,
            question: None,
        }
    }

    /// The dialog with buttons of its own under its look.
    pub fn with_buttons(mut self, own: Vec<UiBarButton>) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { buttons, .. } = &mut self {
            *buttons = own;
        }
        self
    }

    /// The dialog on the window's glass with nothing else on it.
    pub fn alone_on_glass(mut self) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { is_alone, .. } = &mut self {
            *is_alone = true;
        }
        self
    }

    /// The dialog with what one about files shows besides.
    pub fn with_files(mut self, part: UiFilesPart) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { files, .. } = &mut self {
            *files = Some(Box::new(part));
        }
        self
    }

    /// The window of the patterns with what it shows besides its list.
    pub fn with_patterns(mut self, part: UiPatternsPart) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { patterns, .. } = &mut self {
            *patterns = Some(Box::new(part));
        }
        self
    }

    /// The dialog with a question asked over it, which alone takes the keys and the clicks.
    pub fn with_question(mut self, asked: UiSubwindowDescription) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { question, .. } = &mut self {
            *question = Some(Box::new(asked));
        }
        self
    }

    /// The dialog closed by its buttons and ESC alone, a click on the glass round it doing nothing.
    pub fn closed_by_buttons_alone(mut self) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { close, .. } = &mut self {
            *close = None;
        }
        self
    }

    /// The dialog with a dropdown open from one of its fields.
    pub fn with_dropdown(mut self, list: UiSubwindowDescription) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { dropdown, .. } = &mut self {
            *dropdown = Some(Box::new(list));
        }
        self
    }

    /// The dialog with an X in its upper right corner that closes it.
    pub fn with_close_button(mut self) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { close_button, .. } = &mut self {
            *close_button = Some(UiBarButton {
                icon: Some(Icon::Cross),
                ..UiBarButton::of(Command::Back, Availability::Enabled)
            });
        }
        self
    }

    /// The dialog with a box to type a text into, where there is one.
    pub fn with_text_box(mut self, typed_in: Option<UiTextBox>) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { text_box, .. } = &mut self {
            *text_box = typed_in;
        }
        self
    }

    /// The dialog with a row of tabs over its look, such as Help's, and the looks of the tabs not shown.
    pub fn with_tabs(
        mut self,
        tabs: Vec<UiTabLabel>,
        unseen_tabs: Vec<UiPageDescription>,
    ) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { tabs: shown, unseen_tabs: unseen, .. } = &mut self {
            *shown = UiTabRow::new(tabs);
            *unseen = unseen_tabs;
        }
        self
    }

    /// The dialog asking to confirm: the keys' cursor on one of its buttons, and a box to type into where it asks for
    /// a text.
    pub fn asking(
        mut self,
        cursor: Command,
        text_box: Option<UiTextBox>,
    ) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Open { button_cursor, .. } = &mut self {
            *button_cursor = Some(cursor);
        }
        self.with_text_box(text_box)
    }

    /// A dropdown under the thing it opened from.
    pub fn dropdown(anchor: UiDropdownAnchor, list: UiListDescription) -> UiSubwindowDescription {
        UiSubwindowDescription::Dropdown { anchor, list, search: None, title: None, foot: None }
    }

    /// The dropdown with a title over its list and a text at its foot, where its choices have them.
    pub fn with_words(
        mut self,
        words: Option<String>,
        under: Option<UiDropdownFoot>,
    ) -> UiSubwindowDescription {
        if let UiSubwindowDescription::Dropdown { title, foot, .. } = &mut self {
            (*title, *foot) = (words, under);
        }
        self
    }

    /// The picker's subwindow with the line its search is typed on, where typing searches it.
    pub fn with_search(mut self, line: Option<UiSearchLine>) -> UiSubwindowDescription {
        match &mut self {
            UiSubwindowDescription::Open { search, .. }
            | UiSubwindowDescription::Dropdown { search, .. } => *search = line,
            UiSubwindowDescription::Closed => {}
        }
        self
    }
}

/// The line over a picker's list its search is typed on: the text typed, what the line shows while none is, and how
/// many of the list's rows the text hides, whose room the list keeps, so that it never changes its height.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiSearchLine {
    pub text: String,
    pub placeholder: String,
    pub hidden_rows: u32,
}

/// How a dialog looks: with plain margins at its left and right, or with the wide ones that Help's two tabs are in
/// (3098); as a window of settings, its name centered in a dark title bar and a band of the glass's color around its
/// outline; or as a dialog about files, its icon and its title at the left of a dark title bar: the folder one, which
/// has one size whatever it lists, or the question one, as large as what it asks.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSubwindowStyle {
    Plain,
    Wide,
    Settings,
    Folder,
    Question,
}

/// What a dialog about files shows besides its title, its look, its box and its buttons: its icon, before its title;
/// the folder it shows, where it asks for a file; and the line it says, where it is a question.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiFilesPart {
    pub icon: Option<Icon>,
    pub folder: Option<UiShownFolder>,
    pub line: Option<UiFileLine>,
}

/// The folder a dialog shows: its whole path over its list; what its list says where it has no file; the line at the
/// foot of the list; the label of the box a name is typed in; and whether the keys are in that box, rather than on a
/// button.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiShownFolder {
    pub path: String,
    pub empty: Option<String>,
    pub foot: String,
    pub name_label: String,
    pub has_name_keys: bool,
}

/// A line that says a file's name, which is drawn underlined, with the text before it and after it.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiFileLine {
    pub before: String,
    pub name: String,
    pub after: String,
}

impl UiFileLine {
    /// A line with the first place it says a name set apart; the whole line, with no name, where it does not say it.
    pub fn new(line: &str, name: &str) -> UiFileLine {
        let (before, name, after) =
            line.split_once(name).map_or((line, "", ""), |(before, after)| (before, name, after));
        UiFileLine { before: before.to_string(), name: name.to_string(), after: after.to_string() }
    }
}

/// A box in a dialog to type a text into: its target, which the text typed names, its text now, its size where it is
/// an area of several lines rather than one line, the most characters it takes, and whether it is on the last line of
/// its dialog's drawing, which the drawing leaves blank for it, so that the size of the dialog does not change as the
/// box comes and goes, rather than under the drawing.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiTextBox {
    pub target: UiTargetId,
    pub text: String,
    pub area: Option<TextArea>,
    pub longest: u32,
    pub is_on_last_line: bool,
}

/// The thing a dropdown opened from and is placed under: one of the page's or the sidebar's, by its target; or the cell
/// a drawing's cursor outlines, by the drawing's target.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(tag = "kind")]
pub enum UiDropdownAnchor {
    Target { target: UiTargetId },
    DrawingCursor { target: UiTargetId },
}
