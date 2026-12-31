// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set of a window read as the text of the file that Save would write.

use crate::testing::UiDescriptionReader;

impl UiDescriptionReader {
    /// The set as it would be saved, as the text of its file.
    pub(in crate::window) fn saved_set(&self) -> String {
        self.window().session.document.file_text()
    }

    pub(in crate::window) fn has_unsaved_changes(&self) -> bool {
        self.window().session.document.is_dirty()
    }
}
