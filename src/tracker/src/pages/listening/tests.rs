// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests which clips can be listened to.

use super::*;
use crate::document::Document;
use crate::testing::sets::read_set;
use crate::testing::test_names::LEAD;

#[test]
fn a_clip_whose_track_is_off_is_refused() {
    let document = Document::new(read_set("pages/listening.yml"), None);
    let app = App::new(document);
    let track_that_is_off = "bass track";
    assert!(clip_refusal(&app, track_that_is_off).is_some());
    assert!(clip_refusal(&app, LEAD).is_none());
}
