// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An XML tree and its writing: each element's attributes in their order, its text before its children, an element with no
//! text and no children closed as ` />`, and the characters escaped that XML gives a meaning.

use llamatron_strings::characters;
use llamatron_strings::utils::pairs::put;

/// The mark that opens an XML tag.
const TAG_OPENING: char = '<';
/// The mark that closes an XML tag.
const TAG_CLOSING: char = '>';
/// The mark that starts an XML entity, such as &amp;.
const ENTITY_START: char = '&';
/// The end of an element with nothing inside it, written after its attributes.
const EMPTY_TAG_END: &str = " />";

pub(crate) struct Element {
    tag: String,
    attributes: Vec<(String, String)>,
    pub(crate) text: Option<String>,
    pub(crate) children: Vec<Element>,
}

impl Element {
    pub(crate) fn new(tag: &str, attributes: &[(&str, &str)]) -> Element {
        Element {
            tag: tag.to_string(),
            attributes: attributes
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            text: None,
            children: Vec::new(),
        }
    }

    /// Set an attribute, in its place where the element has it, else after the others.
    pub(crate) fn set(&mut self, name: &str, value: &str) {
        put(&mut self.attributes, name.to_string(), value.to_string());
    }

    /// A new child at the end, with no text, which is returned.
    pub(crate) fn add(&mut self, tag: &str, attributes: &[(&str, &str)]) -> &mut Element {
        let place = self.children.len();
        self.children.push(Element::new(tag, attributes));
        &mut self.children[place]
    }

    /// The element written after what a text already contains.
    pub(crate) fn write(&self, out: &mut String) {
        out.push(TAG_OPENING);
        out.push_str(&self.tag);
        for (name, value) in &self.attributes {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            escaped_attribute(value, out);
            out.push('"');
        }
        let text = self.text.as_deref().filter(|text| !text.is_empty());
        if text.is_none() && self.children.is_empty() {
            out.push_str(EMPTY_TAG_END);
            return;
        }
        out.push(TAG_CLOSING);
        if let Some(text) = text {
            escaped_text(text, out);
        }
        for child in &self.children {
            child.write(out);
        }
        out.push_str("</");
        out.push_str(&self.tag);
        out.push(TAG_CLOSING);
    }
}

fn escaped_text(text: &str, out: &mut String) {
    for character in text.chars() {
        match character {
            ENTITY_START => out.push_str("&amp;"),
            TAG_OPENING => out.push_str("&lt;"),
            TAG_CLOSING => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
}

fn escaped_attribute(text: &str, out: &mut String) {
    for character in text.chars() {
        match character {
            ENTITY_START => out.push_str("&amp;"),
            TAG_OPENING => out.push_str("&lt;"),
            TAG_CLOSING => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            characters::CARRIAGE_RETURN => out.push_str("&#13;"),
            characters::NEWLINE => out.push_str("&#10;"),
            characters::TAB => out.push_str("&#09;"),
            other => out.push(other),
        }
    }
}
