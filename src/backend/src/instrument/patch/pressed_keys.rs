// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys an instrument holds down, in a list as long as it can ever need so that the audio thread never makes room,
//! and the span from a voice's key to the lowest and highest of them, which an oscillator type may play.

use llamatron_synthesis::synth::oscillators::PressedKeySpan;

/// The most keys an instrument counts as held at once; a key past them is left out of the span.
const MOST_KEYS: usize = 16;

/// The keys an instrument holds down, each a pitch, in the order they went down.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PressedKeys {
    keys: [f64; MOST_KEYS],
    count: usize,
}

impl PressedKeys {
    /// A key goes down; one already down, or one past the most, is not counted again.
    pub(crate) fn press(&mut self, pitch: f64) {
        if self.count < MOST_KEYS && !self.keys[..self.count].contains(&pitch) {
            self.keys[self.count] = pitch;
            self.count += 1;
        }
    }

    /// A key comes up.
    pub(crate) fn release(&mut self, pitch: f64) {
        if let Some(place) = self.keys[..self.count].iter().position(|key| *key == pitch) {
            self.keys.copy_within(place + 1..self.count, place);
            self.count -= 1;
        }
    }

    /// Every key comes up.
    pub(crate) fn clear(&mut self) {
        self.count = 0;
    }

    /// Whether any key is held down.
    pub(crate) fn has_any(&self) -> bool {
        self.count > 0
    }

    /// How far the lowest and the highest key held stand from a voice's key, in semitones: a voice whose own key has
    /// come up while another is held plays the keys still held; with none held, its own key.
    pub(crate) fn span_from(&self, pitch: f64) -> PressedKeySpan {
        let held = &self.keys[..self.count];
        let lowest = held.iter().copied().reduce(f64::min).unwrap_or(pitch);
        let highest = held.iter().copied().reduce(f64::max).unwrap_or(pitch);
        PressedKeySpan { lowest: lowest - pitch, highest: highest - pitch }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: f64 = 48.0;
    const G: f64 = 55.0;

    /// Two keys held span from the lower to the higher, from either's voice; one let go leaves the other alone.
    #[test]
    fn two_keys_held_span_from_the_lower_to_the_higher() {
        let mut keys = PressedKeys::default();
        keys.press(C);
        keys.press(G);
        let fifth = G - C;
        assert_eq!(keys.span_from(G), PressedKeySpan { lowest: -fifth, highest: 0.0 });
        assert_eq!(keys.span_from(C), PressedKeySpan { lowest: 0.0, highest: fifth });
        keys.release(G);
        assert_eq!(keys.span_from(C), PressedKeySpan::default());
        keys.clear();
        assert_eq!(keys.span_from(G), PressedKeySpan::default());
        assert!(!keys.has_any());
    }

    /// A voice whose own key has come up, another still held, spans to the key still held at both ends.
    #[test]
    fn a_voice_whose_key_came_up_spans_to_the_key_still_held() {
        let mut keys = PressedKeys::default();
        keys.press(C);
        keys.press(G);
        keys.release(G);
        let fifth = G - C;
        assert!(keys.has_any());
        assert_eq!(keys.span_from(G), PressedKeySpan { lowest: -fifth, highest: -fifth });
    }
}
