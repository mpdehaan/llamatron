// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every name llamatron uses as a value, each defined once: the set file's keys and values (`file_format`). It uses
//! no other crate, so that every crate, the strings and the backend included, reads its names here, and a name typed
//! wrong is a name the compiler does not know. The tables of names are lists of pairs, and `pairs` holds what every
//! crate asks of such a table.

#[rustfmt::skip]
pub mod characters;
pub mod command_names;
pub mod edit_names;
pub mod environment;
pub mod export_kinds;
pub mod file_format;
pub mod fill;
pub mod fluid_calls;
pub mod frequency_words;
pub mod generator_names;
pub mod genre_names;
pub mod keys;
pub mod label_keys;
pub mod live_xml;
pub mod midi;
pub mod morph_styles;
pub mod name_templates;
pub mod page_names;
pub mod pairs;
pub mod part_values;
pub mod playback_names;
pub mod problem_keys;
pub mod scenario;
pub mod spec;
pub mod style_names;
pub mod svg;
pub mod test_names;
pub mod units;
pub mod visualizer_names;
pub mod wav;
pub mod wire;
pub mod wizard_names;
pub mod xml_entities;
pub mod yaml_words;
