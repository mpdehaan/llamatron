// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A reader of a code index in the SCIP format, as `rust-analyzer scip` writes it: protocol
//! buffers of the index's documents, each file's every occurrence of a symbol, with its line and whether it is the
//! symbol's definition, and the symbols that implement a trait's item. Only the fields the list of dead code reads are
//! read; the rest are passed over.

use std::collections::BTreeSet;

/// The fields read, by their numbers in SCIP's schema: an index's metadata and documents; the metadata's project root;
/// a document's path, occurrences and symbols; an occurrence's range, symbol and roles; a symbol's name and
/// relationships; and a relationship's mark that the symbol implements another.
const INDEX_METADATA: u64 = 1;
const INDEX_DOCUMENT: u64 = 2;
const METADATA_PROJECT_ROOT: u64 = 3;
const DOCUMENT_PATH: u64 = 1;
const DOCUMENT_OCCURRENCE: u64 = 2;
const DOCUMENT_SYMBOL: u64 = 3;
const OCCURRENCE_RANGE: u64 = 1;
const OCCURRENCE_SYMBOL: u64 = 2;
const OCCURRENCE_ROLES: u64 = 3;
const SYMBOL_NAME: u64 = 1;
const SYMBOL_RELATIONSHIP: u64 = 4;
const RELATIONSHIP_IMPLEMENTS: u64 = 3;
/// The role bit of an occurrence that defines its symbol.
const DEFINITION_ROLE: u64 = 1;
/// The prefix of a symbol local to one function, which nothing outside it can use.
const LOCAL_SYMBOL: &str = "local ";
/// The wire types of protocol buffers: a variable-length number, eight bytes, a length and its bytes, four bytes; how
/// a field's key holds its wire type; and the bits of each byte of a variable-length number.
const WIRE_NUMBER: u64 = 0;
const WIRE_EIGHT_BYTES: u64 = 1;
const WIRE_BYTES: u64 = 2;
const WIRE_FOUR_BYTES: u64 = 5;
const WIRE_TYPE_BITS: u32 = 3;
const WIRE_TYPE_MASK: u64 = 7;
const NUMBER_BITS: u8 = 0x7f;
const MORE_BYTES: u8 = 0x80;
const BITS_A_BYTE: u32 = 7;
const EIGHT_BYTES: usize = 8;
const FOUR_BYTES: usize = 4;

/// One occurrence of a symbol in a file: the line it stands on, counted from 1, and whether it defines the symbol.
pub(crate) struct Occurrence {
    pub(crate) symbol: String,
    pub(crate) line: usize,
    pub(crate) is_definition: bool,
}

/// One file of an index: its path from the index's project root, its occurrences, and the symbols it defines that
/// implement a trait's item.
pub(crate) struct IndexedFile {
    pub(crate) path: String,
    pub(crate) occurrences: Vec<Occurrence>,
    pub(crate) implementations: BTreeSet<String>,
}

/// An index: the folder it was made of, as a `file://` address, and its files.
pub(crate) struct Index {
    pub(crate) project_root: String,
    pub(crate) documents: Vec<IndexedFile>,
}

/// A field's value: a number, or bytes (a text, a message or packed numbers). Fixed-width numbers are read as bytes.
enum Value<'bytes> {
    Number(u64),
    Bytes(&'bytes [u8]),
}

/// The fields of a message's bytes, in order, ending at the first that cannot be read, which breaks the message.
struct Fields<'bytes> {
    bytes: &'bytes [u8],
    at: usize,
    is_broken: bool,
}

impl<'bytes> Fields<'bytes> {
    fn new(bytes: &'bytes [u8]) -> Fields<'bytes> {
        Fields {
            bytes,
            at: 0,
            is_broken: false,
        }
    }

    /// The variable-length number at the reading place, the place moved past it.
    fn number(&mut self) -> Option<u64> {
        let mut number = 0;
        let mut shift = 0;
        loop {
            let byte = *self.bytes.get(self.at)?;
            self.at += 1;
            number |= u64::from(byte & NUMBER_BITS).checked_shl(shift)?;
            if byte & MORE_BYTES == 0 {
                return Some(number);
            }
            shift += BITS_A_BYTE;
        }
    }

    /// The next bytes of a length, the place moved past them.
    fn take(&mut self, length: usize) -> Option<&'bytes [u8]> {
        let taken = self.bytes.get(self.at..self.at.checked_add(length)?)?;
        self.at += length;
        Some(taken)
    }

    /// The field at the reading place, the place moved past it.
    fn field(&mut self) -> Option<(u64, Value<'bytes>)> {
        let key = self.number()?;
        let value = match key & WIRE_TYPE_MASK {
            WIRE_NUMBER => Value::Number(self.number()?),
            WIRE_BYTES => {
                let length = usize::try_from(self.number()?).ok()?;
                Value::Bytes(self.take(length)?)
            }
            WIRE_EIGHT_BYTES => Value::Bytes(self.take(EIGHT_BYTES)?),
            WIRE_FOUR_BYTES => Value::Bytes(self.take(FOUR_BYTES)?),
            _ => return None,
        };
        Some((key >> WIRE_TYPE_BITS, value))
    }
}

impl<'bytes> Iterator for Fields<'bytes> {
    type Item = (u64, Value<'bytes>);

    fn next(&mut self) -> Option<(u64, Value<'bytes>)> {
        if self.at == self.bytes.len() {
            return None;
        }
        let field = self.field();
        self.is_broken = field.is_none();
        field
    }
}

/// A field's bytes as a text, empty where they are not one.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// An occurrence's first number, the line it starts on counted from 0, from its range packed or as single numbers.
fn first_number(value: &Value<'_>) -> Option<u64> {
    match value {
        Value::Number(number) => Some(*number),
        Value::Bytes(packed) => Fields::new(packed).number(),
    }
}

/// An occurrence, or none for a symbol local to a function.
fn read_occurrence(bytes: &[u8]) -> Option<Occurrence> {
    let mut occurrence = Occurrence {
        symbol: String::new(),
        line: 0,
        is_definition: false,
    };
    let mut has_line = false;
    for (number, value) in Fields::new(bytes) {
        match (number, value) {
            (OCCURRENCE_RANGE, value) if !has_line => {
                occurrence.line = usize::try_from(first_number(&value)?).ok()? + 1;
                has_line = true;
            }
            (OCCURRENCE_SYMBOL, Value::Bytes(symbol)) => occurrence.symbol = text(symbol),
            (OCCURRENCE_ROLES, Value::Number(roles)) => {
                occurrence.is_definition = roles & DEFINITION_ROLE != 0;
            }
            _ => {}
        }
    }
    let is_local = occurrence.symbol.is_empty() || occurrence.symbol.starts_with(LOCAL_SYMBOL);
    (!is_local).then_some(occurrence)
}

/// A symbol's name where it implements another, a trait's item.
fn implementing_symbol(bytes: &[u8]) -> Option<String> {
    let mut name = None;
    let mut implements = false;
    for (number, value) in Fields::new(bytes) {
        match (number, value) {
            (SYMBOL_NAME, Value::Bytes(symbol)) => name = Some(text(symbol)),
            (SYMBOL_RELATIONSHIP, Value::Bytes(relationship)) => {
                implements |= Fields::new(relationship).any(|field| {
                    matches!(field, (RELATIONSHIP_IMPLEMENTS, Value::Number(mark)) if mark != 0)
                });
            }
            _ => {}
        }
    }
    name.filter(|_| implements)
}

fn read_document(bytes: &[u8]) -> IndexedFile {
    let mut document = IndexedFile {
        path: String::new(),
        occurrences: Vec::new(),
        implementations: BTreeSet::new(),
    };
    for (number, value) in Fields::new(bytes) {
        let Value::Bytes(bytes) = value else {
            continue;
        };
        match number {
            DOCUMENT_PATH => document.path = text(bytes),
            DOCUMENT_OCCURRENCE => document.occurrences.extend(read_occurrence(bytes)),
            DOCUMENT_SYMBOL => document.implementations.extend(implementing_symbol(bytes)),
            _ => {}
        }
    }
    document
}

/// The index an index file's bytes hold, none where they end or break off before its last document does.
pub(crate) fn read_index(bytes: &[u8]) -> Option<Index> {
    let mut index = Index {
        project_root: String::new(),
        documents: Vec::new(),
    };
    let mut fields = Fields::new(bytes);
    for (number, value) in fields.by_ref() {
        let Value::Bytes(bytes) = value else {
            continue;
        };
        if number == INDEX_DOCUMENT {
            index.documents.push(read_document(bytes));
        } else if number == INDEX_METADATA {
            let root = Fields::new(bytes).find_map(|field| match field {
                (METADATA_PROJECT_ROOT, Value::Bytes(root)) => Some(text(root)),
                _ => None,
            });
            index.project_root = root.unwrap_or_default();
        }
    }
    (!fields.is_broken).then_some(index)
}
