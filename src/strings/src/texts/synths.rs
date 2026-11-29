// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The labels and marks of the built-in synths' pages: the instrument editor's fields, gauges and units.

pub const MSG_DEVICE_LABEL: &str = "Device";
pub const MSG_CHANNEL_LABEL: &str = "Channel";
pub const MSG_GM_SOUND_LABEL: &str = "GM sound";
pub const MSG_KEYSWITCH_MAP_LABEL: &str = "Keyswitch Map";
pub const MSG_PREVIEW_PATTERN_LABEL: &str = "Preview pattern";
pub const MSG_KEYSWITCH_LEAD_LABEL: &str = "Keyswitch lead";
pub const MSG_LATENCY_LABEL: &str = "Latency";
pub const MSG_ENGINE_TAB: &str = "Engine";
pub const MSG_PERCUSSION_LABEL: &str = "Percussion";
pub const MSG_OSCILLATORS_TAB: &str = "Oscillators";
pub const MSG_ENVELOPES_TAB: &str = "Envelopes";
pub const MSG_LFOS_TAB: &str = "Modulators";
pub const MSG_FILTER_TAB: &str = "Filter";
pub const MSG_AMP_TAB: &str = "Amp";
pub const MSG_FX_TAB: &str = "FX";
pub const MSG_MATRIX_TAB: &str = "Mod Matrix";
pub const MSG_ENGINE_LABEL: &str = "Engine";
pub const MSG_FILTER_SHARING_LABEL: &str = "Filter";
pub const MSG_PART_SETTING_LABEL: &str = "{part} {setting}";
pub const MSG_PART_TYPE_LABEL: &str = "Type";
/// The Source picker's last entry, which asks for a MIDI CC's number, and a CC source as its field shows it.
pub const MSG_MIDI_CC_CHOICE: &str = "MIDI CC";
pub const MSG_SLOT_SOURCE_LABEL: &str = "Slot {number} source";
pub const MSG_SLOT_VIA_LABEL: &str = "Slot {number} via";
pub const MSG_SLOT_SOURCE_CC_LABEL: &str = "Slot {number} source CC";
pub const MSG_SLOT_VIA_CC_LABEL: &str = "Slot {number} via CC";
/// The label of the column of CC numbers beside a slot's Source and Via.
pub const MSG_SLOT_CC_SHOWN_LABEL: &str = "CC";
pub const MSG_SLOT_DESTINATION_LABEL: &str = "Slot {number} moves";
pub const MSG_SLOT_AMOUNT_LABEL: &str = "Slot {number} amount";
pub const MSG_SLOT_POLARITY_LABEL: &str = "Slot {number} polarity";
pub const MSG_VOICES_LABEL: &str = "Voices";
pub const MSG_VOLUME_LABEL: &str = "Volume";
pub const MSG_OSCILLATOR_LABEL: &str = "OSC {number}";
pub const MSG_OSCILLATOR_DETUNE_LABEL: &str = "OSC {number} detune";
pub const MSG_OSCILLATOR_FINE_LABEL: &str = "OSC {number} fine";
pub const MSG_FINE_LABEL: &str = "Fine";
pub const MSG_OSCILLATOR_LEVEL_LABEL: &str = "OSC {number} level";
pub const MSG_DETUNE_LABEL: &str = "Detune";
pub const MSG_LEVEL_LABEL: &str = "Level";
pub const MSG_WAVE_LABEL: &str = "Wave";
pub const MSG_ARPEGGIO_LABEL: &str = "Arpeggio";
pub const MSG_GLIDE_LABEL: &str = "Glide";
/// The switch at the foot of Env 2 that unhooks it from the filter, leaving it to the Mod Matrix.
pub const MSG_DISCONNECT_FILTER_LABEL: &str = "Disconnect filter";
pub const MSG_PAN_LABEL: &str = "Pan";
pub const MSG_GLIDE_TIME_LABEL: &str = "Glide time";
pub const MSG_EFFECT_BLOCK_LABEL: &str = "FX {number}";
pub const MSG_EFFECT_BITS_LABEL: &str = "FX {number} bits";
pub const MSG_EFFECT_DITHER_LABEL: &str = "FX {number} dither";
pub const MSG_EFFECT_RATE_LABEL: &str = "FX {number} rate";
pub const MSG_EFFECT_CURVE_LABEL: &str = "FX {number} curve";
pub const MSG_EFFECT_AMOUNT_LABEL: &str = "FX {number} amount";
pub const MSG_EFFECT_BASS_LABEL: &str = "FX {number} bass";
pub const MSG_EFFECT_TREBLE_LABEL: &str = "FX {number} treble";
pub const MSG_EFFECT_SYNC_LABEL: &str = "FX {number} sync";
pub const MSG_EFFECT_TAP_LABEL: &str = "FX {number} tap {tap}";
pub const MSG_EFFECT_TAP_TIME_LABEL: &str = "FX {number} tap {tap} time";
pub const MSG_EFFECT_TAP_LEVEL_LABEL: &str = "FX {number} tap {tap} level";
pub const MSG_EFFECT_FEEDBACK_LABEL: &str = "FX {number} feedback";
pub const MSG_EFFECT_TAP_ON_LABEL: &str = "FX {number} tap {tap} on";
pub const MSG_EFFECT_FEEDBACK_FROM_LABEL: &str = "FX {number} feedback from";
pub const MSG_EFFECT_LOW_CUT_LABEL: &str = "FX {number} low cut";
pub const MSG_EFFECT_TIME_CHANGE_LABEL: &str = "FX {number} time change";
pub const MSG_EFFECT_MODE_LABEL: &str = "FX {number} mode";
pub const MSG_EFFECT_DARKNESS_LABEL: &str = "FX {number} darkness";
pub const MSG_EFFECT_NOISE_LABEL: &str = "FX {number} noise";
pub const MSG_EFFECT_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_EFFECT_WOW_LABEL: &str = "FX {number} wow";
pub const MSG_EFFECT_FLUTTER_LABEL: &str = "FX {number} flutter";
pub const MSG_EFFECT_TONE_LABEL: &str = "FX {number} tone";
/// A MultiTap tap's row as the FX block shows it.
pub const MSG_TAP_SHOWN_LABEL: &str = "Tap {tap}";
pub const MSG_EFFECT_MIX_LABEL: &str = "FX {number} mix";
pub const MSG_LFO_LABEL: &str = "Mod {number}";
pub const MSG_SLOT_HEADING: &str = "Slot {number}";
pub const MSG_LFO_ON_LABEL: &str = "LFO {number} on";
pub const MSG_LFO_SYNC_LABEL: &str = "LFO {number} sync";
pub const MSG_LFO_SHAPE_LABEL: &str = "LFO {number} shape";
pub const MSG_LFO_TYPE_LABEL: &str = "LFO {number} type";
pub const MSG_SNAIL_SLOW_LABEL: &str = "LFO {number} slow";
pub const MSG_SNAIL_SLOWER_LABEL: &str = "LFO {number} slower";
pub const MSG_SNAIL_SLOW_SPEED_LABEL: &str = "LFO {number} slow speed";
pub const MSG_SNAIL_SLOWER_SPEED_LABEL: &str = "LFO {number} slower speed";
pub const MSG_SNAIL_SLOWEST_SPEED_LABEL: &str = "LFO {number} slowest speed";
pub const MSG_LFO_RATE_LABEL: &str = "LFO {number} rate";
pub const MSG_LFO_SPEED_LABEL: &str = "LFO {number} speed";
pub const MSG_LFO_KEY_LABEL: &str = "LFO {number} key";
pub const MSG_LFO_RATIO_LABEL: &str = "LFO {number} ratio";
pub const MSG_LFO_FADE_IN_LABEL: &str = "LFO {number} fade in";
pub const MSG_LFO_DIVISION_LABEL: &str = "LFO {number} division";
pub const MSG_LFO_RESTART_LABEL: &str = "LFO {number} restart";
pub const MSG_BUILT_IN_SHOWN: &str = "Synth: {engine}";
pub const MSG_GM_SOUND_SHOWN: &str = "{number} {name}";
pub const MSG_NO_DEVICE_SHOWN: &str = "(none)";
pub const MSG_AUTO_CHANNEL_SHOWN: &str = "(auto)";
/// A percussion FluidSynth instrument's channel, the drums'.
pub const MSG_DRUM_CHANNEL_SHOWN: &str = "10 (drums)";
pub const MSG_KEYSWITCH_LEAD_SHOWN: &str = "{milliseconds} ms";
pub const MSG_SOUND_GAUGE: &str = "▕{gauge}▏ {value:>7}";
pub const MSG_NARROW_GAUGE: &str = "▕{gauge}▏{value:>5}";
pub const MSG_SOUND_GAUGE_FULL: &str = "█";
pub const MSG_INSTRUMENT_OFF_SHOWN: &str = "(off)";
pub const MSG_NO_CHANNEL_SHOWN: &str = "";
pub const MSG_SOUND_GAUGE_EMPTY: &str = "░";
pub const MSG_SOUND_PERCENT_SHOWN: &str = "{number}%";
/// A Pan in the middle of the stereo field.
pub const MSG_PAN_CENTER_SHOWN: &str = "{number}% (center)";
/// A lift in decibels, and a cut or none.
pub const MSG_LIFT_DB_SHOWN: &str = "+{number} dB";
pub const MSG_DB_SHOWN: &str = "{number} dB";
pub const MSG_SIGNED_PERCENT_SHOWN: &str = "{number:+}%";
/// A Mod Matrix amount as the range it moves its destination over, from what the source's lowest gives to its highest.
pub const MSG_PERCENT_RANGE_SHOWN: &str = "{low:+}% to {high:+}%";
pub const MSG_LFO_RATE_SHOWN: &str = "{percent}% ({hertz})";
/// An LFO+'s Fade in at 0, where its depth is there from the note's start.
pub const MSG_FADE_IN_OFF: &str = "off";
pub const MSG_TENTHS_HERTZ_SHOWN: &str = "{number:.1f} Hz";
pub const MSG_KILOHERTZ_SHOWN: &str = "{number:.1f} kHz";
pub const MSG_TENTH_MILLISECONDS_SHOWN: &str = "{number:.1f} ms";
pub const MSG_NUMBER_SHOWN: &str = "{number}";
pub const MSG_MILLISECONDS_SHOWN: &str = "{number} ms";
pub const MSG_SECONDS_SHOWN: &str = "{number} s";
pub const MSG_MINUTES_SHOWN: &str = "{number} min";
pub const MSG_TENTH_MINUTES_SHOWN: &str = "{number:.1f} min";
pub const MSG_CENTS_SHOWN: &str = "{number:+d} c";
pub const MSG_TENTH_CENTS_SHOWN: &str = "{number:+.1f} c";
pub const MSG_SID_RATE_SHOWN: &str = "{number} ({milliseconds} ms)";
pub const MSG_HERTZ_SHOWN: &str = "{number} Hz";
pub const MSG_RATE_OFF_SHOWN: &str = "off";
pub const MSG_ARPEGGIO_NONE_SHOWN: &str = "(none)";
pub const MSG_ARPEGGIO_SEPARATOR: &str = " ";
