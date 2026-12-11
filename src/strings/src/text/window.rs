// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of llamatron's window. The sample pages' texts go with the samples when the window draws real pages.


pub const MSG_WINDOW_SAMPLE_LINE: &str = "{name}\t{text}";
pub const ERR_WINDOW_UNKNOWN_SAMPLE: &str = "unknown sample ({name}); the samples are:\n{names}";
pub const MSG_WINDOW_SAMPLE_TOP_BAR: &str = "Arrange under the top bar: the set's name over the song's, whether the set is saved, the clock";
pub const MSG_WINDOW_SAMPLE_REFUSAL: &str = "Arrange with a refusal lit in the info bar until the first key";
pub const MSG_WINDOW_SAMPLE_ARRANGE: &str = "Arrange: the grid of scenes and tracks, with the sidebar beside it";
pub const MSG_WINDOW_SAMPLE_TRACK_TAB: &str = "a track's page on its {tab} tab";
pub const MSG_WINDOW_SAMPLE_CLIP: &str = "a clip's page: its patterns in a box of four rows that scrolls, over its Settings tab";
pub const MSG_WINDOW_SAMPLE_SIDEBAR: &str = "Arrange with the keys in the sidebar's long list of patterns";
pub const MSG_WINDOW_SAMPLE_LIGHTS: &str = "Arrange with its lights in each of their six states";
pub const MSG_WINDOW_SAMPLE_LISTEN: &str = "Listen (L)";
pub const MSG_WINDOW_SAMPLE_STRESS_TABLE: &str = "the speed test's table of 1,300 cells, every one of which changes on any key";
