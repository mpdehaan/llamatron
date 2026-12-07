// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The corpus's collections that the motion is measured on, each with its composer and period. Collections not listed
//! here, such as the fugues, whose melody moves from voice to voice, are passed over.

use crate::names::{
    BEETHOVEN_QUARTETS_FOLDER, BEETHOVEN_SONATAS_FOLDER, CHOPIN_FOLDER, HAYDN_FOLDER,
    JOPLIN_FOLDER, MOZART_FOLDER, VIVALDI_FOLDER,
};
use crate::texts::{
    MSG_BAROQUE, MSG_BEETHOVEN_QUARTETS, MSG_BEETHOVEN_SONATAS, MSG_CHOPIN, MSG_CLASSICAL,
    MSG_CLASSICAL_TO_ROMANTIC, MSG_HAYDN, MSG_JOPLIN, MSG_MOZART, MSG_RAGTIME, MSG_ROMANTIC,
    MSG_VIVALDI,
};

/// A period of music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Period {
    Baroque,
    Classical,
    ClassicalToRomantic,
    Romantic,
    Ragtime,
}

pub(crate) const PERIODS: [Period; 5] = [
    Period::Baroque,
    Period::Classical,
    Period::ClassicalToRomantic,
    Period::Romantic,
    Period::Ragtime,
];

impl Period {
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Period::Baroque => MSG_BAROQUE,
            Period::Classical => MSG_CLASSICAL,
            Period::ClassicalToRomantic => MSG_CLASSICAL_TO_ROMANTIC,
            Period::Romantic => MSG_ROMANTIC,
            Period::Ragtime => MSG_RAGTIME,
        }
    }
}

/// A collection of the corpus: its folder, its composer as shown, and its period.
pub(crate) struct Collection {
    pub(crate) folder: &'static str,
    pub(crate) composer: &'static str,
    pub(crate) period: Period,
}

pub(crate) const COLLECTIONS: [Collection; 7] = [
    Collection {
        folder: VIVALDI_FOLDER,
        composer: MSG_VIVALDI,
        period: Period::Baroque,
    },
    Collection {
        folder: HAYDN_FOLDER,
        composer: MSG_HAYDN,
        period: Period::Classical,
    },
    Collection {
        folder: MOZART_FOLDER,
        composer: MSG_MOZART,
        period: Period::Classical,
    },
    Collection {
        folder: BEETHOVEN_SONATAS_FOLDER,
        composer: MSG_BEETHOVEN_SONATAS,
        period: Period::ClassicalToRomantic,
    },
    Collection {
        folder: BEETHOVEN_QUARTETS_FOLDER,
        composer: MSG_BEETHOVEN_QUARTETS,
        period: Period::ClassicalToRomantic,
    },
    Collection {
        folder: CHOPIN_FOLDER,
        composer: MSG_CHOPIN,
        period: Period::Romantic,
    },
    Collection {
        folder: JOPLIN_FOLDER,
        composer: MSG_JOPLIN,
        period: Period::Ragtime,
    },
];

/// The place in the list of the collection with a folder, if it is listed.
pub(crate) fn collection_place(folder: &str) -> Option<usize> {
    COLLECTIONS
        .iter()
        .position(|collection| collection.folder == folder)
}
