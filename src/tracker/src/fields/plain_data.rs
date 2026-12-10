// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings library's controls hold a value as the set's data; a moved object gives and takes a plain value. These
//! turn one into the other, while the library's controls still hold data (OTH-109.18).

use llamatron_math::rational::Rational;
use llamatron_model::editing::plain::Plain;
use llamatron_model::file::data::Data;

/// A control's value as a plain value: nothing where the control holds none.
pub(crate) fn plain_of(value: Option<&Data>) -> Plain {
    match value {
        None | Some(Data::Null) => Plain::Nothing,
        Some(Data::Whole(whole)) => i64::try_from(*whole).map_or(Plain::Nothing, Plain::Whole),
        Some(Data::Float(float)) => Plain::Exact(Rational::from_float(*float)),
        Some(Data::Bool(flag)) => Plain::Flag(*flag),
        Some(Data::Text(text)) => Plain::Text(text.clone()),
        Some(Data::List(items)) => Plain::Names(items.iter().map(Data::as_written).collect()),
        Some(Data::Map(_)) => Plain::Nothing,
    }
}

/// A plain value as a control holds it; None where it is nothing.
pub(crate) fn data_of(plain: Plain) -> Option<Data> {
    match plain {
        Plain::Nothing => None,
        Plain::Whole(whole) => Some(Data::whole(whole)),
        Plain::Exact(exact) if exact.is_whole() => Some(Data::Whole(exact.numerator())),
        Plain::Exact(exact) => Some(Data::Float(exact.to_float())),
        Plain::Flag(flag) => Some(Data::Bool(flag)),
        Plain::Text(text) => Some(Data::text(&text)),
        Plain::Names(names) => {
            Some(Data::List(names.iter().map(|name| Data::text(name)).collect()))
        }
    }
}
