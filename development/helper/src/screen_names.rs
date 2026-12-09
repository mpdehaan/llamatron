// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the screens the screenshot tool takes, and of the sets and keys it takes them with; and the words the
//! headroom report is asked for its tables with.

/// The words that ask the headroom report for every effect's own cost, or every type of oscillators' cost.
pub(crate) const CLIMB: &str = "climb";
pub(crate) const EFFECTS_TABLE: &str = "effects";
pub(crate) const OSCILLATORS_TABLE: &str = "oscillators";

pub(crate) const ARP_EDITOR: &str = "arp_editor";
pub(crate) const ARRANGE: &str = "arrange";
pub(crate) const ARRANGE_DETAILS: &str = "arrange_details";
pub(crate) const ARRANGE_DETAILS_LOCKED: &str = "arrange_details_locked";
pub(crate) const CHAIN_EDITOR: &str = "chain_editor";
pub(crate) const CHAIN_LIST: &str = "chain_list";
pub(crate) const CHORDS_EDITOR: &str = "chords_editor";
pub(crate) const CHORDS_GENERATOR: &str = "chords_generator";
pub(crate) const CHORD_SELECTOR: &str = "chord_selector";
pub(crate) const DRIFT_EDITOR: &str = "drift_editor";
pub(crate) const F: &str = "f";
pub(crate) const FILE: &str = "file";
pub(crate) const G: &str = "g";
pub(crate) const GROOVE_EDITOR: &str = "groove_editor";
pub(crate) const HOCKET_EDITOR: &str = "hocket_editor";
pub(crate) const I: &str = "i";
pub(crate) const INSTRUMENT_EDITOR: &str = "instrument_editor";
pub(crate) const MAIN: &str = "main";
pub(crate) const OFFSETS_EDITOR: &str = "offsets_editor";
pub(crate) const P: &str = "p";
pub(crate) const PATTERN_EDITOR: &str = "pattern_editor";
pub(crate) const PATTERN_EDITOR_ADVANCED: &str = "pattern_editor_advanced";
pub(crate) const PATTERN_EDITOR_CC: &str = "pattern_editor_cc";
pub(crate) const PATTERN_EDITOR_ROWS: &str = "pattern_editor_rows";
pub(crate) const SCENE_DENSITY: &str = "scene_density";
pub(crate) const SCENE_SWELL: &str = "scene_swell";
pub(crate) const SCENE_VIEW_PLAYED: &str = "scene_view_played";
pub(crate) const SHAPES_EDITOR: &str = "shapes_editor";
pub(crate) const SHRED: &str = "shred";
pub(crate) const SYNTH_EFFECTS: &str = "synth_effects";
pub(crate) const SYNTH_ENGINE_FIELD: &str = "synth_engine_field";
pub(crate) const SYNTH_ENVELOPES: &str = "synth_envelopes";
pub(crate) const SYNTH_FILTER: &str = "synth_filter";
pub(crate) const SYNTH_LFOS: &str = "synth_lfos";
pub(crate) const SYNTH_MATRIX: &str = "synth_matrix";
pub(crate) const SYNTH_OSCILLATORS: &str = "synth_oscillators";
pub(crate) const TEXT: &str = "text";
pub(crate) const TIMING_EDITOR: &str = "timing_editor";
pub(crate) const TRACK_EDITOR: &str = "track_editor";
pub(crate) const TRADE: &str = "trade";
pub(crate) const TRIED: &str = "tried";
pub(crate) const TRILL_IN_THIRDS: &str = "trill_in_thirds";
pub(crate) const TUMBLE: &str = "tumble";
pub(crate) const V: &str = "v";
pub(crate) const Y: &str = "y";
pub(crate) const Z: &str = "z";

/// What the screenshot of each type of a synth part's kind is named by, before the type's name.
pub(crate) const OSCILLATORS_SHOT: &str = "oscillators";
pub(crate) const ENVELOPE_SHOT: &str = "envelope";
pub(crate) const MODULATOR_SHOT: &str = "modulator";
pub(crate) const FILTER_SHOT: &str = "filter";
pub(crate) const AMP_SHOT: &str = "amp";
pub(crate) const EFFECT_SHOT: &str = "effect";
/// The user guide's folder, its screenshots' folder inside it, and the suffix of its pages.
pub(crate) const DOCUMENTS_FOLDER: &str = "docs";
pub(crate) const SCREENSHOTS_FOLDER: &str = "screenshots";
#[cfg(test)]
pub(crate) const PAGE_SUFFIX: &str = "md";
/// The bass line the pattern editor's shots show, and the group of scales the Chord Selector's shot opens.
pub(crate) const BASS_LINE: &str = "b tumble";
pub(crate) const COMMON_SCALES: &str = "Common";
/// The tracks, scenes and groove the shots find by name.
pub(crate) const BASS_TRACK: &str = "bass";
pub(crate) const KICK_TRACK: &str = "kick";
pub(crate) const FLOOR_SCENE: &str = "floor";
pub(crate) const SWING_GROOVE: &str = "swing 58";
pub(crate) const RHYTHM_TRACK: &str = "rhythm";
pub(crate) const PICKING_SCENE: &str = "picking";
pub(crate) const ACID_TRACK: &str = "acid";
pub(crate) const FIVE_STEPS_SCENE: &str = "five steps";
pub(crate) const GIFTS_TRACK: &str = "gifts";
pub(crate) const OCTAVE_SPARKLE_SCENE: &str = "Tune: octave sparkle";
/// The synths' set's lead, which uses every part, for the shots of the Instrument page's tabs.
pub(crate) const LEAD: &str = "lead";
/// The synths' set's track on the Basic oscillators, where the Engine field's shot is taken and every part but the
/// oscillators is chosen for its shot.
pub(crate) const BASIC_TRACK: &str = "basic";
