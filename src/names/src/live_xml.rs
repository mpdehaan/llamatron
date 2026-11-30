// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The elements of a Live set's XML that the Live exporter reads and writes: each element's name, and each path of names
//! from an element down to one inside it, as the set's format spells them.

pub const AUTOMATION: &str = "Automation";
pub const AUTOMATION_ENVELOPES_ENVELOPES: &str = "AutomationEnvelopes/Envelopes";
pub const AUTOMATION_EVENTS: &str = "Automation/Events";
pub const AUTOMATION_TARGET: &str = "AutomationTarget";
pub const AUTOMATION_TRANSFORM_VIEW_STATE: &str = "AutomationTransformViewState";
pub const CLIP_ENVELOPE: &str = "ClipEnvelope";
pub const CLIP_SLOT_VALUE: &str = "ClipSlot/Value";
pub const COLOR: &str = "Color";
pub const CURRENT_END: &str = "CurrentEnd";
pub const CURRENT_START: &str = "CurrentStart";
pub const DEVICE_CHAIN_FREEZE_SEQUENCER_CLIP_SLOT_LIST: &str =
    "DeviceChain/FreezeSequencer/ClipSlotList";
pub const DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_SLOT_LIST: &str =
    "DeviceChain/MainSequencer/ClipSlotList";
pub const DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_TIMEABLE_ARRANGER_AUTOMATION_EVENTS: &str =
    "DeviceChain/MainSequencer/ClipTimeable/ArrangerAutomation/Events";
pub const DEVICE_CHAIN_MAIN_SEQUENCER_MIDI_CONTROLLERS: &str =
    "DeviceChain/MainSequencer/MidiControllers";
pub const DEVICE_CHAIN_MIXER_SPEAKER_MANUAL: &str = "DeviceChain/Mixer/Speaker/Manual";
pub const DEVICE_CHAIN_MIXER_TEMPO: &str = "DeviceChain/Mixer/Tempo";
pub const DEVICE_CHAIN_MIXER_TEMPO_MANUAL: &str = "DeviceChain/Mixer/Tempo/Manual";
pub const DEVICE_CHAIN_MIXER_TIME_SIGNATURE: &str = "DeviceChain/Mixer/TimeSignature";
pub const DEVICE_CHAIN_MIXER_TIME_SIGNATURE_MANUAL: &str = "DeviceChain/Mixer/TimeSignature/Manual";
pub const DURATION: &str = "Duration";
pub const ENVELOPES_ENVELOPES: &str = "Envelopes/Envelopes";
pub const ENVELOPE_TARGET: &str = "EnvelopeTarget";
pub const ENVELOPE_TARGET_POINTEE_ID: &str = "EnvelopeTarget/PointeeId";
pub const EVENTS: &str = "Events";
pub const FLOAT_EVENT: &str = "FloatEvent";
pub const GROOVE_SETTINGS_GROOVE_ID: &str = "GrooveSettings/GrooveId";
pub const HIDDEN_LOOP_END: &str = "HiddenLoopEnd";
pub const HIDDEN_LOOP_START: &str = "HiddenLoopStart";
pub const ID: &str = "Id";
pub const IS_IN_KEY: &str = "IsInKey";
pub const IS_TEMPO_ENABLED: &str = "IsTempoEnabled";
pub const IS_TRANSFORM_PENDING: &str = "IsTransformPending";
pub const KEY_TRACK: &str = "KeyTrack";
pub const KEY_TRACKS: &str = "KeyTracks";
pub const LEFT_TIME: &str = "LeftTime";
pub const LIVE_SET: &str = "LiveSet";
pub const LOOP_END: &str = "LoopEnd";
pub const LOOP_ON: &str = "LoopOn";
pub const LOOP_SLOT: &str = "LoopSlot";
pub const LOOP_START: &str = "LoopStart";
pub const MAIN_TRACK: &str = "MainTrack";
pub const MAJOR_VERSION: &str = "MajorVersion";
pub const MIDI_CLIP: &str = "MidiClip";
pub const MIDI_KEY: &str = "MidiKey";
pub const MIDI_NOTE_EVENT: &str = "MidiNoteEvent";
pub const MIDI_TRACK: &str = "MidiTrack";
pub const MINOR_VERSION: &str = "MinorVersion";
pub const NAME: &str = "Name";
pub const NAME_EFFECTIVE_NAME: &str = "Name/EffectiveName";
pub const NAME_USER_NAME: &str = "Name/UserName";
pub const NEXT_POINTEE_ID: &str = "NextPointeeId";
pub const NOTES: &str = "Notes";
pub const NOTE_ID: &str = "NoteId";
pub const NOTE_ID_GENERATOR_NEXT_ID: &str = "NoteIdGenerator/NextId";
pub const OFF_VELOCITY: &str = "OffVelocity";
pub const OUT_MARKER: &str = "OutMarker";
pub const POINTEE: &str = "Pointee";
pub const POINTEE_ID: &str = "PointeeId";
pub const RETURN_TRACK: &str = "ReturnTrack";
pub const RIGHT_TIME: &str = "RightTime";
pub const SCENES: &str = "Scenes";
pub const SCROLLER_TIME_PRESERVER: &str = "ScrollerTimePreserver";
pub const START_RELATIVE: &str = "StartRelative";
pub const TAKE_ID: &str = "TakeId";
pub const TARGET: &str = "Target";
pub const TARGETS_PREFIX: &str = "Targets.";
pub const TEMPO: &str = "Tempo";
pub const TIME: &str = "Time";
pub const TIME_AND_VALUE_TRANSFORMS: &str = "TimeAndValueTransforms";
pub const TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_DENOMINATOR: &str =
    "TimeSignature/TimeSignatures/RemoteableTimeSignature/Denominator";
pub const TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_NUMERATOR: &str =
    "TimeSignature/TimeSignatures/RemoteableTimeSignature/Numerator";
pub const TRACKS: &str = "Tracks";
pub const VALUE: &str = "Value";
pub const VELOCITY: &str = "Velocity";

/// The versions a set saved by Live 12 names: its major version, and the start of its minor one.
pub const LIVE_12_MAJOR_VERSION: &str = "5";
pub const LIVE_12_MINOR_VERSION: &str = "12.";
/// A time or a value of nothing, a track's first color, and a clip's first take.
pub const ZERO: &str = "0";
pub const FIRST_COLOR: &str = "0";
pub const FIRST_TAKE: &str = "1";
