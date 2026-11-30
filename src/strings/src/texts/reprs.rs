// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const REPR_TIME_SIGNATURE: &str = "TimeSignature(beats={beats!r}, unit={unit!r})";
pub const REPR_HELD: &str = "Held(sound={sound!r}, length={length!r})";
pub const REPR_CHORD: &str = "Chord(notes={notes!r})";
pub const REPR_SCALE: &str = "Scale(root={root!r}, typ={typ!r})";
pub const REPR_REST: &str = "Rest(length={length!r})";
pub const REPR_DEGREE: &str = "Degree(number={number!r}, length={length!r}, octave={octave!r}, scale_notes={scale_notes!r}, half_steps={half_steps!r})";
pub const REPR_NOTE: &str = "Note(name={name!r}, octave_number={octave_number!r}, length={length!r}, velocity={velocity!r}, glide={glide!r})";
pub const REPR_CONTROL: &str = "Control(time={time!r}, number={number!r}, value={value!r}, slide={slide!r})";
pub const REPR_CLIP_COLUMN: &str = "ClipColumn(name={name!r}, mute={mute!r}, drum={drum!r}, gm_sound={gm_sound!r}, id={id!r})";
pub const REPR_CLIP_ROW: &str = "ClipRow(name={name!r}, tempo={tempo!r}, scale={scale!r}, id={id!r})";
pub const REPR_CLIP: &str = "Clip(name={name!r}, notes={notes!r}, scale={scale!r}, length={length!r}, note_length={note_length!r}, id={id!r})";
pub const REPR_RATIONAL: &str = "Rational({numerator}, {denominator})";
pub const REPR_ITEMS_JOIN: &str = ", ";
