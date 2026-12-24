// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures a front end prints under the glass, each named by what it draws; which sidebar mode or page shows
//! which is declared with the mode or the page.

use std::borrow::Cow;

/// A picture printed under the glass, by what it draws: the sidebar modes' squares, then the pages' wider pictures, then
/// the robots that a part's tile shows on the glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum Artwork {
    SquareOfRectangles,
    Record,
    Cabinet,
    Spade,
    Sierpinski,
    Fishbowl,
    Chip,
    SlipperyRoad,
    Rectangles,
    Paperclip,
    SpeakerWaves,
    Mountains,
    Staff,
    School,
    RecordPlayer,
    Cards,
    Tree,
    TalkingComputer,
    RobotWithAntenna,
    WindUpRobot,
}

/// A page's picture, and the page's kind in words standing across its foot, as "Track".
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub struct PageArtwork {
    pub picture: Artwork,
    pub label: Cow<'static, str>,
}

impl PageArtwork {
    pub const fn new(picture: Artwork, label: &'static str) -> PageArtwork {
        PageArtwork { picture, label: Cow::Borrowed(label) }
    }
}
