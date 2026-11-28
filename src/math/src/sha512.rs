// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SHA-512 (FIPS 180-4), which Python's random module runs a text seed through: written here, a page of arithmetic,
//! rather than taken as a crate, and held by the standard's own test vectors.

const ROUND_CONSTANTS: [u64; ROUNDS] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

const START: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

/// The standard's sizes: a digest of eight 64-bit words, 64 bytes; a block of 128 bytes, its message schedule's first
/// sixteen words taken from it and the rest of its eighty rounds' words worked out; and the padding, a one bit after the
/// message, then zeros to 112 bytes of a block, then the message's length in bits, sixteen bytes.
const WORDS: usize = 8;
const WORD_BYTES: usize = 8;
const DIGEST_BYTES: usize = WORDS * WORD_BYTES;
const BLOCK_BYTES: usize = 128;
const BLOCK_WORDS: usize = 16;
const ROUNDS: usize = 80;
const FIRST_PADDING: u8 = 0x80;
const LENGTH_AT: usize = 112;
const BITS_A_BYTE: u128 = 8;
/// How far back in the schedule each of a new word's parts stands.
const SCHEDULE_BACK: [usize; 4] = [16, 15, 7, 2];
/// The schedule's two small sigmas, each two rotations and a shift, and the rounds' two big sigmas, each three rotations.
const SMALL_SIGMA_0: (u32, u32, u32) = (1, 8, 7);
const SMALL_SIGMA_1: (u32, u32, u32) = (19, 61, 6);
const BIG_SIGMA_0: (u32, u32, u32) = (28, 34, 39);
const BIG_SIGMA_1: (u32, u32, u32) = (14, 18, 41);

/// A sigma of the schedule: two rotations of a word and a shift of it, joined.
fn small_sigma(word: u64, (first, second, shift): (u32, u32, u32)) -> u64 {
    word.rotate_right(first) ^ word.rotate_right(second) ^ (word >> shift)
}

/// A sigma of the rounds: three rotations of a word, joined.
fn big_sigma(word: u64, (first, second, third): (u32, u32, u32)) -> u64 {
    word.rotate_right(first) ^ word.rotate_right(second) ^ word.rotate_right(third)
}

/// The 64-byte digest of some bytes.
pub fn sha512(message: &[u8]) -> [u8; DIGEST_BYTES] {
    let mut padded = message.to_vec();
    padded.push(FIRST_PADDING);
    while padded.len() % BLOCK_BYTES != LENGTH_AT {
        padded.push(0);
    }
    padded.extend_from_slice(&((message.len() as u128) * BITS_A_BYTE).to_be_bytes());
    let mut state = START;
    for block in padded.chunks(BLOCK_BYTES) {
        compress(&mut state, block);
    }
    let mut digest = [0u8; DIGEST_BYTES];
    for (bytes, word) in digest.chunks_mut(WORD_BYTES).zip(state) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// One block's compression of the state, by the standard's eighty rounds.
fn compress(state: &mut [u64; WORDS], block: &[u8]) {
    let mut schedule = [0u64; ROUNDS];
    for (word, bytes) in schedule
        .iter_mut()
        .zip(block.chunks(WORD_BYTES))
        .take(BLOCK_WORDS)
    {
        let mut read = [0u8; WORD_BYTES];
        read.copy_from_slice(bytes);
        *word = u64::from_be_bytes(read);
    }
    let [sixteen_back, fifteen_back, seven_back, two_back] = SCHEDULE_BACK;
    for place in BLOCK_WORDS..ROUNDS {
        let low = small_sigma(schedule[place - fifteen_back], SMALL_SIGMA_0);
        let high = small_sigma(schedule[place - two_back], SMALL_SIGMA_1);
        schedule[place] = schedule[place - sixteen_back]
            .wrapping_add(low)
            .wrapping_add(schedule[place - seven_back])
            .wrapping_add(high);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for place in 0..ROUNDS {
        let big_e = big_sigma(e, BIG_SIGMA_1);
        let choice = (e & f) ^ (!e & g);
        let first = h
            .wrapping_add(big_e)
            .wrapping_add(choice)
            .wrapping_add(ROUND_CONSTANTS[place])
            .wrapping_add(schedule[place]);
        let big_a = big_sigma(a, BIG_SIGMA_0);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let second = big_a.wrapping_add(majority);
        (h, g, f, e, d, c, b, a) = (
            g,
            f,
            e,
            d.wrapping_add(first),
            c,
            b,
            a,
            first.wrapping_add(second),
        );
    }
    for (word, added) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *word = word.wrapping_add(added);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn the_standards_test_vectors() {
        let abc_digest = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";
        let empty_digest = "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e";
        let abc: &[u8] = b"abc";
        assert_eq!(hex(&sha512(abc)), abc_digest);
        assert_eq!(hex(&sha512(b"")), empty_digest);
    }
}
