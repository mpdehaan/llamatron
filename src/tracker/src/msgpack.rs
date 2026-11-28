// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The messages llamatron-backend speaks, MessagePack framed by their length: writing set data and bytes, reading the
//! word an answer starts with, as the WAV export and the real-time sender use them.

use llamatron_model::file::data::Data;
use std::io::{Read, Write};

/// MessagePack's markers, as its specification defines them: nil, false and true; a 64-bit whole number and float; a
/// 32-bit binary, string, array and map; and the short and 8- and 16-bit strings and the short and 16-bit arrays an
/// answer may start with, with their masks and the bytes their headers take.
const NIL: u8 = 0xc0;
const FALSE: u8 = 0xc2;
const TRUE: u8 = 0xc3;
const INT64: u8 = 0xd3;
const FLOAT64: u8 = 0xcb;
const BIN32: u8 = 0xc6;
const STR32: u8 = 0xdb;
const ARRAY32: u8 = 0xdd;
const MAP32: u8 = 0xdf;
const FIXARRAY: u8 = 0x90;
const FIXARRAY_MASK: u8 = 0xf0;
const ARRAY16: u8 = 0xdc;
const ARRAY16_HEADER: usize = 3;
const ARRAY32_HEADER: usize = 5;
const FIXSTR: u8 = 0xa0;
const FIXSTR_MASK: u8 = 0xe0;
const FIXSTR_LENGTH: u8 = 0x1f;
const STR8: u8 = 0xd9;
const STR16: u8 = 0xda;
const STR8_HEADER: usize = 2;
const STR16_HEADER: usize = 3;

/// Bytes as MessagePack's binary, which the real-time sender's records cross as.
pub fn packed_bytes(bytes: &[u8], out: &mut Vec<u8>) {
    out.push(BIN32);
    out.extend((bytes.len() as u32).to_be_bytes());
    out.extend(bytes);
}

/// Write one already packed message, framed by its length in four bytes, most significant first.
pub fn send_packed(input: &mut impl Write, body: &[u8]) -> std::io::Result<()> {
    input.write_all(&(body.len() as u32).to_be_bytes())?;
    input.write_all(body)?;
    input.flush()
}

/// Write one message to the backend, MessagePack framed by its length in four bytes, most significant first.
pub fn send(input: &mut impl Write, message: &Data) -> std::io::Result<()> {
    let mut body = Vec::new();
    packed(message, &mut body);
    input.write_all(&(body.len() as u32).to_be_bytes())?;
    input.write_all(&body)?;
    input.flush()
}

/// Read one framed message from the backend, as its bytes.
pub fn received(output: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut length = [0u8; 4];
    output.read_exact(&mut length)?;
    let mut body = vec![0u8; u32::from_be_bytes(length) as usize];
    output.read_exact(&mut body)?;
    Ok(body)
}

/// A message's first item where it is an array starting with a string, as every answer of the backend is.
pub fn first_word(message: &[u8]) -> Option<String> {
    let rest = match *message.first()? {
        byte if byte & FIXARRAY_MASK == FIXARRAY => &message[1..],
        ARRAY16 => message.get(ARRAY16_HEADER..)?,
        ARRAY32 => message.get(ARRAY32_HEADER..)?,
        _ => return None,
    };
    let (length, start) = match *rest.first()? {
        byte if byte & FIXSTR_MASK == FIXSTR => ((byte & FIXSTR_LENGTH) as usize, 1),
        STR8 => (*rest.get(1)? as usize, STR8_HEADER),
        STR16 => (
            u16::from_be_bytes([*rest.get(1)?, *rest.get(STR8_HEADER)?]) as usize,
            STR16_HEADER,
        ),
        _ => return None,
    };
    rest.get(start..start + length)
        .map(|text| String::from_utf8_lossy(text).to_string())
}

/// Data as MessagePack.
pub fn packed(data: &Data, out: &mut Vec<u8>) {
    match data {
        Data::Null => out.push(NIL),
        Data::Bool(value) => out.push(if *value { TRUE } else { FALSE }),
        Data::Whole(value) => {
            out.push(INT64);
            out.extend((*value as i64).to_be_bytes());
        }
        Data::Float(value) => {
            out.push(FLOAT64);
            out.extend(value.to_be_bytes());
        }
        Data::Text(text) => {
            out.push(STR32);
            out.extend((text.len() as u32).to_be_bytes());
            out.extend(text.as_bytes());
        }
        Data::List(items) => {
            out.push(ARRAY32);
            out.extend((items.len() as u32).to_be_bytes());
            for item in items {
                packed(item, out);
            }
        }
        Data::Map(pairs) => {
            out.push(MAP32);
            out.extend((pairs.len() as u32).to_be_bytes());
            for (key, value) in pairs {
                packed(key, out);
                packed(value, out);
            }
        }
    }
}

/// Set data as the backend's MessagePack values, for handing it messages within this process.
pub fn value_of(data: &Data) -> rmpv::Value {
    match data {
        Data::Null => rmpv::Value::Nil,
        Data::Bool(value) => rmpv::Value::Boolean(*value),
        Data::Whole(value) => rmpv::Value::from(*value as i64),
        Data::Float(value) => rmpv::Value::F64(*value),
        Data::Text(text) => rmpv::Value::from(text.as_str()),
        Data::List(items) => rmpv::Value::Array(items.iter().map(value_of).collect()),
        Data::Map(pairs) => rmpv::Value::Map(
            pairs
                .iter()
                .map(|(key, value)| (value_of(key), value_of(value)))
                .collect(),
        ),
    }
}
