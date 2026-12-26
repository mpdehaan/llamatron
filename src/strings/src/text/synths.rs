// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The labels and marks of the built-in synths' pages: the instrument editor's fields, gauges and units.

pub const MSG_DEVICE_LABEL: &str = "Device";
pub const MSG_CHANNEL_LABEL: &str = "Channel";
pub const MSG_GM_SOUND_LABEL: &str = "GM sound";
pub const MSG_KEYSWITCH_MAP_LABEL: &str = "Keyswitch Map";
pub const MSG_KEYSWITCH_LEAD_LABEL: &str = "Keyswitch lead";
pub const MSG_LATENCY_LABEL: &str = "Latency";
pub const MSG_OSCILLATORS_TAB: &str = "Oscillators";
pub const MSG_ENVELOPES_TAB: &str = "Envelopes";
pub const MSG_LFOS_TAB: &str = "Modulators";
pub const MSG_FILTER_TAB: &str = "Filter";
pub const MSG_AMP_TAB: &str = "Amp";
pub const MSG_FX_TAB: &str = "FX";
pub const MSG_VOICE_TAB: &str = "Voice";
pub const MSG_MATRIX_TAB: &str = "Mod Matrix";
pub const MSG_OUTPUT_TAB: &str = "Output";
pub const MSG_ENVELOPE_TAB: &str = "Env {number}";
pub const MSG_DRUM_TAB: &str = "Drum {number}";
/// How many of the Mod Matrix's routes move something, on its tile.
pub const MSG_ROUTES_USED: &str = "{count} of {total}";
/// How many of the modulators a route of the Mod Matrix reads, on their tile.
pub const MSG_MODULATORS_USED: &str = "{count} of {total} used";
pub const MSG_ENGINE_LABEL: &str = "Engine";
pub const MSG_FILTER_SHARING_LABEL: &str = "Filter";
pub const MSG_PART_SETTING_LABEL: &str = "{part} {setting}";
pub const MSG_PART_TYPE_LABEL: &str = "Type";
pub const MSG_PRESET_LABEL: &str = "Preset";
pub const MSG_PREVIEW_WORDS_LABEL: &str = "Preview words";
/// The line a new instrument's Preview words say.
pub const MSG_PREVIEW_WORDS: &str = "danger danger will robinson";
/// The Source picker's last entry, a MIDI CC, whose number stands on a row under its slot.
pub const MSG_MIDI_CC_CHOICE: &str = "MIDI CC";
/// The labels of the CC numbers of a slot's Source and Via, on the row under the slot.
pub const MSG_SLOT_SOURCE_CC_LABEL: &str = "Slot {number} source CC";
pub const MSG_SLOT_VIA_CC_LABEL: &str = "Slot {number} via CC";
pub const MSG_VOICES_LABEL: &str = "Voices";
pub const MSG_VOLUME_LABEL: &str = "Volume";
pub const MSG_ARPEGGIO_LABEL: &str = "Arpeggio";
pub const MSG_GLIDE_LABEL: &str = "Glide";
/// The switch at the foot of Env 2 that unhooks it from the filter, leaving it to the Mod Matrix.
pub const MSG_TO_AMP_LABEL: &str = "To Amp";
pub const MSG_TO_FILTER_LABEL: &str = "To Filter";
pub const MSG_PAN_LABEL: &str = "Pan";
/// The note a drum plays at its own pitch, which the set's drum octave gives.
pub const MSG_TUNED_FROM_LABEL: &str = "Drum tuning note";
/// The lines a speech synth's notes say, which the set's patterns give.
pub const MSG_SAID_LINES_LABEL: &str = "Words";
/// The instrument's submixer, shown by its number.
pub const MSG_MIXER_LABEL: &str = "Mixer No.";
/// The mixers page's tabs: a submixer by its number, and the master mixer.
pub const MSG_MIXER_TAB: &str = "Mixer {number}";
pub const MSG_MASTER_TAB: &str = "Master";
/// A mixer's Amp type, which colors everything that plays through it.
pub const MSG_CHARACTER_LABEL: &str = "Character";
/// The instruments a submixer plays, by their tracks' names, cut short with the count of the rest.
pub const MSG_PLAYS_LABEL: &str = "Plays";
pub const MSG_PLAYS_MORE: &str = "{names}, ... ({count} more)";
pub const MSG_PLAYS_SEPARATOR: &str = ", ";
/// An effect block's switch that lets its sound flow on untouched.
pub const MSG_BYPASS_LABEL: &str = "Bypass";
pub const MSG_GLIDE_TIME_LABEL: &str = "Glide time";
/// The glide time, as a type whose notes always slide its voice's pitch shows it.
pub const MSG_PITCH_GLIDE_LABEL: &str = "Pitch glide";
pub const MSG_GLIDE_SHAPE_LABEL: &str = "Glide shape";
pub const MSG_LFO_LABEL: &str = "Mod {number}";
/// A Modulators slot or an envelope as a Mod Matrix picker names it, with the type it holds: "Mod 1 (Snail)", before
/// the rest of the choice's name, " / Slow X".
pub const MSG_MATRIX_CHOICE_WITH_TYPE: &str = "{name} ({kind})";
pub const MSG_SLOT_HEADING: &str = "Slot {number}";
pub const MSG_OUTPUT_HEADING: &str = "Output";
pub const MSG_LFO_TYPE_LABEL: &str = "LFO {number} type";
pub const MSG_GM_SOUND_SHOWN: &str = "{number} {name}";
pub const MSG_AUTO_CHANNEL_SHOWN: &str = "(auto)";
/// A percussion FluidSynth instrument's channel, the drums'.
pub const MSG_DRUM_CHANNEL_SHOWN: &str = "10 (drums)";
pub const MSG_KEYSWITCH_LEAD_SHOWN: &str = "{milliseconds} ms";
/// A number of decibels, and to a tenth of one, a lift's sign shown by its format.
pub const MSG_DB_SHOWN: &str = "{number} dB";
pub const MSG_TENTHS_DB_SHOWN: &str = "{number:.1f} dB";
/// The equalizers' frequency steps, a cut that is off, and their slopes, as their pickers show them.
pub(crate) const MSG_STEP_OFF: &str = "Off";
pub const MSG_SIGNED_PERCENT_SHOWN: &str = "{percent:+}%";
/// A Mod Matrix amount as the range it moves its destination over, from what the source's lowest gives to its highest.
pub const MSG_PERCENT_RANGE_SHOWN: &str = "{low} to {high}";
pub const MSG_LFO_RATE_SHOWN: &str = "{percent}% ({hertz})";
/// An LFO+'s Fade in at 0, where its depth is there from the note's start.
pub const MSG_TENTHS_HERTZ_SHOWN: &str = "{number:.1f} Hz";
pub const MSG_KILOHERTZ_SHOWN: &str = "{number:.1f} kHz";
pub const MSG_TENTH_MILLISECONDS_SHOWN: &str = "{number:.1f} ms";
pub const MSG_TENTH_SECONDS_SHOWN: &str = "{number:.1f} s";
pub const MSG_NUMBER_SHOWN: &str = "{number}";
pub const MSG_MILLISECONDS_SHOWN: &str = "{number} ms";
pub const MSG_MILLIMETERS_SHOWN: &str = "{number} mm";
pub const MSG_CENTS_SHOWN: &str = "{number} ct";
pub const MSG_SECONDS_SHOWN: &str = "{number} s";
/// A mark along the foot of a picture over frequency at a kilohertz or more, in kilohertz: "10k".
pub(crate) const MSG_KILOHERTZ_MARK: &str = "{number}k";
/// The marks of the two speakers, at the ends of the line that shows where an instrument is between them.
pub const MSG_LEFT_SPEAKER_MARK: &str = "L";
pub const MSG_RIGHT_SPEAKER_MARK: &str = "R";
pub const MSG_TENTH_CENTS_SHOWN: &str = "{number:+.1f} c";
pub const MSG_SID_RATE_SHOWN: &str = "{number} ({milliseconds} ms)";
pub const MSG_HERTZ_SHOWN: &str = "{number} Hz";
pub(crate) const MSG_STEP_KILOHERTZ_SHOWN: &str = "{number} kHz";
pub(crate) const MSG_DECIBELS_SHOWN: &str = "{number} dB";
pub(crate) const MSG_FOOTAGE_SHOWN: &str = "{number}'";
pub(crate) const MSG_LOW_RANGE_SHOWN: &str = "LO";
/// A shift by whole octaves, its sign shown: "+1 oct", "-2 oct".
pub(crate) const MSG_OCTAVES_SHOWN: &str = "{number:+} oct";
pub(crate) const MSG_SUB_OCTAVE_SHOWN: &str = "-{number} octave";
pub(crate) const MSG_SUB_OCTAVES_SHOWN: &str = "-{number} octaves";
pub const MSG_RATE_OFF_SHOWN: &str = "off";
