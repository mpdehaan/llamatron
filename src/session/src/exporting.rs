// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Exporting the current song: Ctrl+X asks which kind, offered in the Export menu's order.

pub use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::file::exports::ExportOffer;

/// Every kind of export, as Export offers it, in the Export menu's order.
pub fn export_offers() -> Vec<ExportOffer> {
    let offers = ExportKind::ALL.map(|kind| ExportOffer { label: kind.label(), key: kind.key() });
    offers.to_vec()
}
