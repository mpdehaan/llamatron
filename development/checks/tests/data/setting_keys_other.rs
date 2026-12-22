// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Another file of the crate the declared settings check's sample is of: it declares and lists a Drive of its own, which
//! lists no other file's, and lists the Tone it imports from the sample.

use crate::setting_keys_sample::TONE;

pub static DRIVE: Setting<WholeKind> = Setting::new(DRIVE_WORD, DRIVE_LABEL, WholeKind::between(0, 10));

impl HasLayout for OtherPanel {
    fn layout() -> ObjectLayout<OtherPanel> {
        let entries = vec![ObjectSetting::of(&DRIVE), ObjectSetting::of(&TONE)];
        ObjectLayout::column(OTHER_PANEL_LABEL, entries)
    }
}
