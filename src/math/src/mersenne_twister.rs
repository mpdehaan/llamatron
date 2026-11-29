// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! CPython's `random.Random`, number for number: the Mersenne Twister its C module keeps, its two ways of seeding (a whole
//! number's 32-bit words, or a text's bytes with their SHA-512 digest, read as one big whole number), and the exact
//! algorithm of each call llamatron's generators make (random, getrandbits, randrange, randint, choice, shuffle, uniform,
//! choices, sample, gauss), so that a seeded render here draws the very numbers the frozen answers were made with.

use std::f64::consts::PI;

use crate::number::floor_divided;
use crate::sha512::sha512;

const SIZE: usize = 624;
const SHIFT: usize = 397;
const MATRIX: u32 = 0x9908_b0df;
const UPPER: u32 = 0x8000_0000;
const LOWER: u32 = 0x7fff_ffff;
const SEED_START: u32 = 19_650_218;
/// The size of the set sample switches to past, as CPython's sample chooses between its two ways.
const SAMPLE_SET_SIZE: usize = 21;
/// MT19937's seeding: the multiplier of its whole-number seed and the shift it mixes each word by, and the multipliers by
/// which it folds in a key and then mixes the state.
const SEED_MULTIPLIER: u32 = 1_812_433_253;
const SEED_SHIFT: u32 = 30;
const KEY_MULTIPLIER: u32 = 1_664_525;
const MIX_MULTIPLIER: u32 = 1_566_083_941;
/// MT19937's tempering: its four shifts and the masks of its middle two.
const TEMPERING_SHIFTS: [u32; 4] = [11, 7, 15, 18];
const TEMPERING_MASKS: [u32; 2] = [0x9d2c_5680, 0xefc6_0000];
/// A word's bits and bytes; how a float of 53 bits is made from two words, 27 bits of one over 26 of the other; and how far
/// up the clock's seed takes the process's id.
const WORD_BITS: u32 = 32;
const WORD_BYTES: usize = 4;
const HIGH_SHIFT: u32 = 5;
const LOW_SHIFT: u32 = 6;
const LOW_SPAN: f64 = 67_108_864.0;
const FLOAT_SPAN: f64 = 9_007_199_254_740_992.0;
const PROCESS_ID_SHIFT: u32 = 64;
/// CPython's sample: up to five items it never grows its set's size, past them by a power of four of three times the
/// count.
const SMALL_SAMPLE: usize = 5;
const SAMPLE_GROWTH: f64 = 3.0;
const SAMPLE_BASE: usize = 4;
/// Twice, as the Box-Muller transform takes the angle's turn and the radius's logarithm.
const TWICE: f64 = 2.0;

/// A seed as Python takes one.
#[derive(Clone, Copy)]
pub enum Seed<'a> {
    /// A whole number, its words fed in from the lowest, its sign dropped.
    Whole(i128),
    /// A text, seeded by its bytes followed by their SHA-512 digest, as Python's version 2 seeding does.
    Text(&'a str),
}

/// The Mersenne Twister, MT19937, drawing the same numbers from a seed as Python's `random` module, so that every
/// render of a song draws as the retired program's did.
#[derive(Clone, Debug, PartialEq)]
pub struct MersenneTwister {
    state: [u32; SIZE],
    place: usize,
    gauss_next: Option<f64>,
}

impl MersenneTwister {
    /// A generator seeded as `random.Random(seed)` seeds one.
    pub fn new(seed: Seed<'_>) -> MersenneTwister {
        let key = match seed {
            Seed::Whole(value) => words_of_whole(value.unsigned_abs()),
            Seed::Text(text) => {
                let mut bytes = text.as_bytes().to_vec();
                bytes.extend_from_slice(&sha512(text.as_bytes()));
                words_of_big_endian(&bytes)
            }
        };
        let mut generator = MersenneTwister {
            state: [0; SIZE],
            place: SIZE,
            gauss_next: None,
        };
        generator.seed_by_array(&key);
        generator
    }

    /// A generator seeded from the clock, as Python's own module is when the program starts, for a render with no seed.
    pub fn unseeded() -> MersenneTwister {
        let nanoseconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.as_nanos())
            .unwrap_or(0);
        MersenneTwister::new(Seed::Whole(
            (nanoseconds ^ (std::process::id() as u128) << PROCESS_ID_SHIFT) as i128,
        ))
    }

    fn seed_whole(&mut self, value: u32) {
        self.state[0] = value;
        for place in 1..SIZE {
            let previous = self.state[place - 1];
            self.state[place] = SEED_MULTIPLIER
                .wrapping_mul(previous ^ (previous >> SEED_SHIFT))
                .wrapping_add(place as u32);
        }
        self.place = SIZE;
    }

    fn seed_by_array(&mut self, key: &[u32]) {
        self.seed_whole(SEED_START);
        let (mut i, mut j) = (1usize, 0usize);
        for _ in 0..SIZE.max(key.len()) {
            let previous = self.state[i - 1];
            self.state[i] = (self.state[i]
                ^ (previous ^ (previous >> SEED_SHIFT)).wrapping_mul(KEY_MULTIPLIER))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= SIZE {
                self.state[0] = self.state[SIZE - 1];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..SIZE - 1 {
            let previous = self.state[i - 1];
            self.state[i] = (self.state[i]
                ^ (previous ^ (previous >> SEED_SHIFT)).wrapping_mul(MIX_MULTIPLIER))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= SIZE {
                self.state[0] = self.state[SIZE - 1];
                i = 1;
            }
        }
        self.state[0] = UPPER;
    }

    fn twist(&mut self) {
        for place in 0..SIZE {
            let mixed = (self.state[place] & UPPER) | (self.state[(place + 1) % SIZE] & LOWER);
            let mut next = self.state[(place + SHIFT) % SIZE] ^ (mixed >> 1);
            if mixed & 1 == 1 {
                next ^= MATRIX;
            }
            self.state[place] = next;
        }
        self.place = 0;
    }

    /// The next 32 bits, tempered.
    fn next_word(&mut self) -> u32 {
        if self.place >= SIZE {
            self.twist();
        }
        let mut value = self.state[self.place];
        self.place += 1;
        let [first, second, third, last] = TEMPERING_SHIFTS;
        let [second_mask, third_mask] = TEMPERING_MASKS;
        value ^= value >> first;
        value ^= (value << second) & second_mask;
        value ^= (value << third) & third_mask;
        value ^ (value >> last)
    }

    /// A float from 0 up to 1, of 53 random bits.
    pub fn random(&mut self) -> f64 {
        let high = (self.next_word() >> HIGH_SHIFT) as f64;
        let low = (self.next_word() >> LOW_SHIFT) as f64;
        (high * LOW_SPAN + low) * (1.0 / FLOAT_SPAN)
    }

    /// A whole number of some random bits, at most 128.
    pub fn getrandbits(&mut self, bits: u32) -> u128 {
        if bits == 0 {
            return 0;
        }
        if bits <= WORD_BITS {
            return (self.next_word() >> (WORD_BITS - bits)) as u128;
        }
        let mut value = 0u128;
        let mut left = bits;
        let mut shift = 0;
        while left > 0 {
            let mut word = self.next_word();
            if left < WORD_BITS {
                word >>= WORD_BITS - left;
            }
            value |= (word as u128) << shift;
            shift += WORD_BITS;
            left = left.saturating_sub(WORD_BITS);
        }
        value
    }

    /// A whole number from 0 up to below a bound, by drawing just enough bits and drawing again past the bound.
    pub fn randbelow(&mut self, bound: u128) -> u128 {
        let bits = u128::BITS - bound.leading_zeros();
        let mut drawn = self.getrandbits(bits);
        while drawn >= bound {
            drawn = self.getrandbits(bits);
        }
        drawn
    }

    /// `randrange(start, stop, step)`, which must have something in its range.
    pub fn randrange(&mut self, start: i128, stop: i128, step: i128) -> i128 {
        assert!(step != 0, "randrange's step cannot be zero");
        let width = stop - start;
        if step == 1 {
            assert!(width > 0, "randrange's range is empty");
            return start + self.randbelow(width as u128) as i128;
        }
        let count = if step > 0 {
            floor_divided(width + step - 1, step)
        } else {
            floor_divided(width + step + 1, step)
        };
        assert!(count > 0, "randrange's range is empty");
        start + step * self.randbelow(count as u128) as i128
    }

    /// `randrange(stop)`.
    pub fn randrange_to(&mut self, stop: i128) -> i128 {
        assert!(stop > 0, "randrange's range is empty");
        self.randbelow(stop as u128) as i128
    }

    /// A whole number from low to high, both included.
    pub fn randint(&mut self, low: i128, high: i128) -> i128 {
        self.randrange(low, high + 1, 1)
    }

    /// The place of one item chosen from a sequence of a length, as `choice` picks it.
    pub fn choice_place(&mut self, length: usize) -> usize {
        assert!(length > 0, "cannot choose from an empty sequence");
        self.randbelow(length as u128) as usize
    }

    /// One item chosen from a slice.
    pub fn choice<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.choice_place(items.len())]
    }

    /// Shuffle a slice in place, from its end, as Python does.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for place in (1..items.len()).rev() {
            let other = self.randbelow(place as u128 + 1) as usize;
            items.swap(place, other);
        }
    }

    /// A float between two bounds.
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.random()
    }

    /// The places of k items chosen with replacement, by weight where weights are given, as `choices` picks them.
    pub fn choices_places(
        &mut self,
        length: usize,
        weights: Option<&[f64]>,
        k: usize,
    ) -> Vec<usize> {
        match weights {
            None => (0..k)
                .map(|_| (self.random() * length as f64).floor() as usize)
                .collect(),
            Some(weights) => {
                let mut cumulative = Vec::with_capacity(weights.len());
                let mut total = 0.0;
                for weight in weights {
                    total += weight;
                    cumulative.push(total);
                }
                let total = total + 0.0;
                assert!(total > 0.0, "the weights must add up to more than zero");
                let highest = length.saturating_sub(1);
                (0..k)
                    .map(|_| {
                        let drawn = self.random() * total;
                        // bisect_right over cumulative[..highest]
                        cumulative[..highest].partition_point(|sum| *sum <= drawn)
                    })
                    .collect()
            }
        }
    }

    /// The places of k items chosen without replacement from a population, as `sample` picks them.
    pub fn sample_places(&mut self, length: usize, k: usize) -> Vec<usize> {
        assert!(k <= length, "a sample cannot be larger than its population");
        let mut set_size = SAMPLE_SET_SIZE;
        if k > SMALL_SAMPLE {
            let exponent =
                ((SAMPLE_GROWTH * k as f64).ln() / (SAMPLE_BASE as f64).ln()).ceil() as u32;
            set_size += SAMPLE_BASE.pow(exponent);
        }
        let mut chosen = Vec::with_capacity(k);
        if length <= set_size {
            let mut pool: Vec<usize> = (0..length).collect();
            for place in 0..k {
                let picked = self.randbelow((length - place) as u128) as usize;
                chosen.push(pool[picked]);
                pool[picked] = pool[length - place - 1];
            }
        } else {
            let mut taken = std::collections::HashSet::new();
            for _ in 0..k {
                let mut picked = self.randbelow(length as u128) as usize;
                while taken.contains(&picked) {
                    picked = self.randbelow(length as u128) as usize;
                }
                taken.insert(picked);
                chosen.push(picked);
            }
        }
        chosen
    }

    /// A normal draw of a mean and spread, two at a time, as `gauss` makes them.
    pub fn gauss(&mut self, mean: f64, spread: f64) -> f64 {
        let drawn = match self.gauss_next.take() {
            Some(kept) => kept,
            None => {
                let angle = self.random() * TWICE * PI;
                let radius = (-TWICE * (1.0 - self.random()).ln()).sqrt();
                self.gauss_next = Some(angle.sin() * radius);
                angle.cos() * radius
            }
        };
        mean + drawn * spread
    }
}

/// A whole number's 32-bit words, least significant first, as CPython hands a seed to the twister; zero is one word.
fn words_of_whole(value: u128) -> Vec<u32> {
    let mut words = Vec::new();
    let mut left = value;
    while left > 0 {
        words.push(left as u32);
        left >>= WORD_BITS;
    }
    if words.is_empty() {
        words.push(0);
    }
    words
}

/// The 32-bit words, least significant first, of a whole number written as big-endian bytes, the top word dropped where it
/// is zero, as CPython reads an integer made from bytes.
fn words_of_big_endian(bytes: &[u8]) -> Vec<u32> {
    let mut words: Vec<u32> = bytes
        .rchunks(WORD_BYTES)
        .map(|chunk| {
            let mut word = [0u8; WORD_BYTES];
            word[WORD_BYTES - chunk.len()..].copy_from_slice(chunk);
            u32::from_be_bytes(word)
        })
        .collect();
    while words.len() > 1 && words.last() == Some(&0) {
        words.pop();
    }
    words
}
