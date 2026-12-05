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
pub const MSG_SETTINGS_TAB: &str = "Settings";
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
/// The Source picker's last entry, a MIDI CC, whose number stands on a row under its slot.
pub const MSG_MIDI_CC_CHOICE: &str = "MIDI CC";
/// The labels of the CC numbers of a slot's Source and Via, on the row under the slot.
pub const MSG_SLOT_SOURCE_CC_LABEL: &str = "Slot {number} source CC";
pub const MSG_SLOT_VIA_CC_LABEL: &str = "Slot {number} via CC";
pub const MSG_VOICES_LABEL: &str = "Voices";
pub const MSG_VOLUME_LABEL: &str = "Volume";
pub const MSG_OSCILLATOR_LABEL: &str = "OSC {number}";
pub const MSG_ARPEGGIO_LABEL: &str = "Arpeggio";
pub const MSG_GLIDE_LABEL: &str = "Glide";
/// The switch at the foot of Env 2 that unhooks it from the filter, leaving it to the Mod Matrix.
pub const MSG_TO_AMP_LABEL: &str = "To Amp";
pub const MSG_TO_FILTER_LABEL: &str = "To Filter";
pub const MSG_PAN_LABEL: &str = "Pan";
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
pub const MSG_GLIDE_SHAPE_LABEL: &str = "Glide shape";
pub const MSG_LFO_LABEL: &str = "Mod {number}";
/// A Modulators slot or an envelope as a Mod Matrix picker names it, with the type it holds: "Mod 1 (Snail)", before
/// the rest of the choice's name, " / Slow X".
pub const MSG_MATRIX_CHOICE_WITH_TYPE: &str = "{name} ({kind})";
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
pub const MSG_GM_SOUND_SHOWN: &str = "{number} {name}";
pub const MSG_AUTO_CHANNEL_SHOWN: &str = "(auto)";
/// A percussion FluidSynth instrument's channel, the drums'.
pub const MSG_DRUM_CHANNEL_SHOWN: &str = "10 (drums)";
pub const MSG_KEYSWITCH_LEAD_SHOWN: &str = "{milliseconds} ms";
pub const MSG_SOUND_GAUGE: &str = "▕{gauge}▏ {value:>7}";
pub const MSG_NARROW_GAUGE: &str = "▕{gauge}▏{value:>5}";
pub const MSG_BARE_GAUGE: &str = "{gauge}  {value}";
pub const MSG_SOUND_GAUGE_FULL: &str = "█";
pub const MSG_SOUND_GAUGE_EMPTY: &str = "░";
pub const MSG_SOUND_PERCENT_SHOWN: &str = "{number}%";
/// A move along a scale: no move, the interval it makes in a scale of seven notes, by how many steps it is, up or
/// down, and a count of steps in any other scale.
pub const MSG_UNISON: &str = "unison";
pub const MSG_INTERVAL_NAMES: [&str; 15] = [
    MSG_UNISON,
    "2nd",
    "3rd",
    "4th",
    "5th",
    "6th",
    "7th",
    "octave",
    "9th",
    "10th",
    "11th",
    "12th",
    "13th",
    "14th",
    "2 octaves",
];
pub const MSG_INTERVAL_UP: &str = "{interval} up";
pub const MSG_INTERVAL_DOWN: &str = "{interval} down";
pub const MSG_STEPS_UP: &str = "{number} steps up";
pub const MSG_STEPS_DOWN: &str = "{number} steps down";
pub const MSG_STEP_UP: &str = "1 step up";
pub const MSG_STEP_DOWN: &str = "1 step down";
/// A lift in decibels, and a cut or none.
pub const MSG_LIFT_DB_SHOWN: &str = "+{number} dB";
pub const MSG_DB_SHOWN: &str = "{number} dB";
/// A lift in decibels, and a cut or none, to a tenth of one.
pub const MSG_LIFT_TENTHS_DB_SHOWN: &str = "+{number:.1f} dB";
pub const MSG_TENTHS_DB_SHOWN: &str = "{number:.1f} dB";
/// The equalizers' frequency steps, a cut that is off, and their slopes, as their pickers show them.
pub const MSG_STEP_OFF: &str = "Off";
pub const MSG_20_HZ: &str = "20 Hz";
pub const MSG_30_HZ: &str = "30 Hz";
pub const MSG_40_HZ: &str = "40 Hz";
pub const MSG_45_HZ: &str = "45 Hz";
pub const MSG_50_HZ: &str = "50 Hz";
pub const MSG_60_HZ: &str = "60 Hz";
pub const MSG_80_HZ: &str = "80 Hz";
pub const MSG_100_HZ: &str = "100 Hz";
pub const MSG_120_HZ: &str = "120 Hz";
pub const MSG_150_HZ: &str = "150 Hz";
pub const MSG_200_HZ: &str = "200 Hz";
pub const MSG_250_HZ: &str = "250 Hz";
pub const MSG_300_HZ: &str = "300 Hz";
pub const MSG_500_HZ: &str = "500 Hz";
pub const MSG_1_KHZ: &str = "1 kHz";
pub const MSG_2_KHZ: &str = "2 kHz";
pub const MSG_3_KHZ: &str = "3 kHz";
pub const MSG_4_KHZ: &str = "4 kHz";
pub const MSG_5_KHZ: &str = "5 kHz";
pub const MSG_6_5_KHZ: &str = "6.5 kHz";
pub const MSG_7_5_KHZ: &str = "7.5 kHz";
pub const MSG_8_KHZ: &str = "8 kHz";
pub const MSG_10_KHZ: &str = "10 kHz";
pub const MSG_12_KHZ: &str = "12 kHz";
pub const MSG_14_KHZ: &str = "14 kHz";
pub const MSG_15_KHZ: &str = "15 kHz";
pub const MSG_16_KHZ: &str = "16 kHz";
pub const MSG_18_KHZ: &str = "18 kHz";
pub const MSG_20_KHZ: &str = "20 kHz";
pub const MSG_6_DB: &str = "6 dB";
pub const MSG_12_DB: &str = "12 dB";
pub const MSG_24_DB: &str = "24 dB";
pub const MSG_SIGNED_PERCENT_SHOWN: &str = "{number:+}%";
/// A Mod Matrix amount as the range it moves its destination over, from what the source's lowest gives to its highest.
pub const MSG_PERCENT_RANGE_SHOWN: &str = "{low} to {high}";
pub const MSG_LFO_RATE_SHOWN: &str = "{percent}% ({hertz})";
/// An LFO+'s Fade in at 0, where its depth is there from the note's start.
pub const MSG_FADE_IN_OFF: &str = "off";
pub const MSG_TENTHS_HERTZ_SHOWN: &str = "{number:.1f} Hz";
pub const MSG_KILOHERTZ_SHOWN: &str = "{number:.1f} kHz";
pub const MSG_TENTH_MILLISECONDS_SHOWN: &str = "{number:.1f} ms";
pub const MSG_TENTH_SECONDS_SHOWN: &str = "{number:.1f} s";
pub const MSG_NUMBER_SHOWN: &str = "{number}";
pub const MSG_MILLISECONDS_SHOWN: &str = "{number} ms";
pub const MSG_SECONDS_SHOWN: &str = "{number} s";
pub const MSG_MINUTES_SHOWN: &str = "{number} min";
pub const MSG_TENTH_MINUTES_SHOWN: &str = "{number:.1f} min";
pub const MSG_TENTH_CENTS_SHOWN: &str = "{number:+.1f} c";
pub const MSG_SID_RATE_SHOWN: &str = "{number} ({milliseconds} ms)";
pub const MSG_HERTZ_SHOWN: &str = "{number} Hz";
pub const MSG_RATE_OFF_SHOWN: &str = "off";
pub const MSG_ARPEGGIO_SEPARATOR: &str = " ";
