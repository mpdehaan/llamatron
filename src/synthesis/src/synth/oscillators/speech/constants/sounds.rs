// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every speech sound's declaration, with the levels of its sources: its name, kind, formant targets, source and
//! lengths. The sources are named in `super::super::sounds`; the consonants' bends of the vowels beside them are
//! eSpeak NG's (`phsource/phonemes`, GPL-3.0-or-later); where the fricatives' hiss peaks is Jongman, Wayland and
//! Wong's measurement of English speakers (JASA 108(3), 2000).

use super::super::sounds::{
    FirstFormantMove, FormantTarget, FormantTargets, FormantsFrom, Nasal, NoiseShape, SoundKind,
    SoundLengths, SoundRow, SoundSource, VowelBend, VowelBends, BAND_COUNT, FORMANT_COUNT, OFF,
    PAUSE_NAME,
};

/// The speech sounds: 16 vowels, 4 sonorants, 3 nasals, 8 fricatives, 2 affricates, 6 plosives, 2 aspirates and the
/// pause.
const SOUND_COUNT: usize = 42;
/// Klatt's level of voicing in a vowel, in dB.
const VOICED: f32 = 60.0;
/// The voicing of the approximants w, y and r, in dB: Klatt's own, about 10 dB under a vowel's (his p. 987), since
/// Sacia and Beck, whose levels the other voiced sounds take, did not measure them. At a vowel's 60 dB each stood as
/// loud as the vowel beside it, and a note's harmonic on r's second formant, which its third stands close enough to
/// lift, rang as a tone of its own (SPEECH.md 3.6).
const APPROXIMANT_VOICING: f32 = 50.0;
/// Klatt's levels of a voiced fricative's frication and of the quasi-sinusoidal voicing under a closure; and the
/// voicing under a voiced fricative, 7 dB under Klatt's, so that v and dh, whose hiss is weak, stand under the vowel
/// as English speakers' do (Jongman, Wayland and Wong 2000, Table 3): at Klatt's 47 dB the voice alone stood v and dh
/// 12 and 13 dB under [ɑ], where speakers' stand 19 and 20.
const VOICED_FRICATION: f32 = 53.0;
pub(in super::super) const VOICE_BAR: f32 = 47.0;
const FRICATIVE_VOICING: f32 = 40.0;
/// Klatt's level of frication in a voiceless fricative and in a plosive's burst, in dB.
const FRICATION: f32 = 60.0;
/// The level of aspiration in h, WH and a voiceless plosive's release, in dB: Klatt gives no single value, so it is
/// 18 dB under a fricative's frication, so that the breath after p, t, k and h sits under the vowels: 6 to 10 dB under
/// [ɑ] as Toy says it, where 48 dB stood 2 to 6 dB under (3461 A, 3471 A).
const ASPIRATION: f32 = 42.0;
/// h's first bandwidth, widened from the next vowel's (Klatt 1980's text), in Hz.
const ASPIRATE_FIRST_BANDWIDTH: f32 = 300.0;
const fn formants(
    frequencies: [f32; FORMANT_COUNT],
    bandwidths: [f32; FORMANT_COUNT],
) -> FormantTargets {
    let mut formants = [FormantTarget { frequency: 0.0, bandwidth: 0.0 }; FORMANT_COUNT];
    let mut index = 0;
    while index < FORMANT_COUNT {
        formants[index] =
            FormantTarget { frequency: frequencies[index], bandwidth: bandwidths[index] };
        index += 1;
    }
    formants
}

const fn lengths(inherent: f32, minimum: f32) -> SoundLengths {
    SoundLengths { inherent, minimum }
}

const BUZZ: SoundSource = SoundSource { voicing: VOICED, frication: OFF, aspiration: OFF };
const HISS: SoundSource = SoundSource { voicing: OFF, frication: FRICATION, aspiration: OFF };
const BUZZ_AND_HISS: SoundSource =
    SoundSource { voicing: FRICATIVE_VOICING, frication: VOICED_FRICATION, aspiration: OFF };
pub(in super::super) const BREATH: SoundSource =
    SoundSource { voicing: OFF, frication: OFF, aspiration: ASPIRATION };
const SILENCE: SoundSource = SoundSource { voicing: OFF, frication: OFF, aspiration: OFF };
/// A voiced plosive's burst, with the voice bar under it.
const VOICED_BURST: SoundSource =
    SoundSource { voicing: VOICE_BAR, frication: FRICATION, aspiration: OFF };

/// A vowel gliding from one set of formants to another.
const fn vowel(
    name: &'static str,
    start: FormantTargets,
    end: FormantTargets,
    lengths: SoundLengths,
) -> SoundRow {
    SoundRow {
        name,
        kind: SoundKind::Vowel,
        start,
        end,
        formants_from: FormantsFrom::Own,
        nasal: None,
        noise: NO_NOISE,
        source: BUZZ,
        lengths,
        bends: NO_BENDS,
    }
}

/// A sound that holds one set of formants.
const fn steady(
    name: &'static str,
    kind: SoundKind,
    shape: FormantTargets,
    lengths: SoundLengths,
) -> SoundRow {
    SoundRow {
        name,
        kind,
        start: shape,
        end: shape,
        formants_from: FormantsFrom::Own,
        nasal: None,
        noise: NO_NOISE,
        source: BUZZ,
        lengths,
        bends: NO_BENDS,
    }
}

/// A fricative, an affricate or a plosive: noise through the parallel bands.
const fn noisy(row: SoundRow, noise: NoiseShape, source: SoundSource) -> SoundRow {
    SoundRow { noise, source, ..row }
}

/// A velar plosive, whose burst takes the next vowel's formants, as bent by the plosive, its first bandwidth its
/// own: the tongue meets the palate further forward before a front vowel, so the burst's peak follows the vowel
/// (SPEECH.md 3.3).
const fn velar(row: SoundRow) -> SoundRow {
    let first_bandwidth = row.start[0].bandwidth;
    SoundRow { formants_from: FormantsFrom::Following { first_bandwidth }, ..row }
}

/// A sound voiced at its own level, Klatt's AV, in dB, in place of Klatt's 60 for a vowel: each set so the sound
/// stands against [ɑ] as Sacia and Beck measured English speakers' sounds, or as Klatt gives it where they measured none
/// (SPEECH.md 3.6).
const fn voiced_at(row: SoundRow, voicing: f32) -> SoundRow {
    SoundRow { source: SoundSource { voicing, ..row.source }, ..row }
}

const fn nasal(row: SoundRow, pole: f32, zero: f32) -> SoundRow {
    SoundRow { nasal: Some(Nasal { pole, zero }), ..row }
}

const fn breathed(row: SoundRow, formants_from: FormantsFrom) -> SoundRow {
    SoundRow { source: BREATH, formants_from, ..row }
}

/// A consonant that bends the vowels beside it.
const fn bending(row: SoundRow, bends: VowelBends) -> SoundRow {
    SoundRow { bends, ..row }
}

const NO_BENDS: VowelBends = VowelBends { after: None, before: None };
/// How long a bend takes to fade into the vowel's own formants, in milliseconds: eSpeak NG's `VOWEL_FRONT_LENGTH`,
/// its length where a consonant names none.
const BEND_LENGTH: f32 = 50.0;
/// ng's bend of the vowel before it, which eSpeak NG gives its own length (`len=40`).
const NG_BEND_LENGTH: f32 = 40.0;

/// A bend over the usual length: F1's move, F2's target with the least and most it moves, and F3's shift, in Hz.
const fn bend(first: FirstFormantMove, second: (f32, f32, f32), third: f32) -> Option<VowelBend> {
    Some(VowelBend { first, second, third, length: BEND_LENGTH })
}

/// The vowel bends each consonant gives, as eSpeak NG's `phsource/phonemes` (GPL-3.0-or-later) declares them, where it
/// gives one for its Klatt renderer, that renderer's: `after` from its `Vowelin`, `before` from its `Vowelout`. Its
/// `rms`, `brk` and F3 amplitude are not taken here. The sonorants, h and WH give none.
const P_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1000.0, -50.0, -100.0), -200.0),
    before: bend(FirstFormantMove::Unmoved, (1000.0, -500.0, -350.0), -300.0),
};
const B_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Lowered, (1000.0, -500.0, -300.0), -300.0),
    before: bend(FirstFormantMove::Pulled, (1000.0, -500.0, -300.0), -300.0),
};
const T_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1700.0, -300.0, 300.0), -100.0),
    before: bend(FirstFormantMove::Unmoved, (1700.0, -300.0, 250.0), -100.0),
};
const D_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Lowered, (1700.0, -300.0, 300.0), -100.0),
    before: bend(FirstFormantMove::Pulled, (1700.0, -300.0, 300.0), -100.0),
};
const K_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (2300.0, 200.0, 300.0), -200.0),
    before: bend(FirstFormantMove::Unmoved, (2300.0, 200.0, 300.0), -200.0),
};
const G_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Pulled, (2300.0, 200.0, 300.0), -300.0),
    before: bend(FirstFormantMove::Pulled, (2300.0, 250.0, 300.0), -300.0),
};
const M_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1000.0, -50.0, -200.0), -200.0),
    before: bend(FirstFormantMove::Pulled, (1000.0, -500.0, -350.0), -200.0),
};
const N_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1500.0, -200.0, 200.0), 0.0),
    before: bend(FirstFormantMove::Pulled, (1500.0, -300.0, 250.0), -100.0),
};
const NG_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (2100.0, 50.0, 300.0), 0.0),
    before: Some(VowelBend {
        first: FirstFormantMove::Closed,
        second: (2300.0, 300.0, 400.0),
        third: -200.0,
        length: NG_BEND_LENGTH,
    }),
};
const F_BENDS: VowelBends = VowelBends {
    after: None,
    before: bend(FirstFormantMove::Unmoved, (1000.0, -500.0, -350.0), -200.0),
};
const V_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1000.0, -300.0, -200.0), -300.0),
    before: bend(FirstFormantMove::Lowered, (1000.0, -500.0, -300.0), -300.0),
};
/// TH, s: the same lines in eSpeak NG.
const ALVEOLAR_HISS_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1700.0, -300.0, 300.0), -100.0),
    before: bend(FirstFormantMove::Unmoved, (1700.0, -300.0, 250.0), -100.0),
};
const DH_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1290.0, -300.0, 300.0), 0.0),
    before: bend(FirstFormantMove::Unmoved, (1700.0, -300.0, 300.0), -100.0),
};
const Z_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (1390.0, -300.0, 300.0), 0.0),
    before: bend(FirstFormantMove::Lowered, (1390.0, -300.0, 300.0), -100.0),
};
const SH_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (2100.0, 100.0, 300.0), -100.0),
    before: bend(FirstFormantMove::Unmoved, (2100.0, 100.0, 300.0), -100.0),
};
const ZH_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (2000.0, 0.0, 300.0), -200.0),
    before: bend(FirstFormantMove::Pulled, (2000.0, 0.0, 300.0), -200.0),
};
const CH_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Unmoved, (2300.0, 200.0, 400.0), -100.0),
    before: None,
};
const J_BENDS: VowelBends = VowelBends {
    after: bend(FirstFormantMove::Pulled, (2300.0, 200.0, 400.0), 100.0),
    before: bend(FirstFormantMove::Pulled, (2300.0, 250.0, 300.0), 100.0),
};

const AX_SHAPE: FormantTargets = formants([500.0, 1500.0, 2500.0], [80.0, 90.0, 150.0]);
const W_SHAPE: FormantTargets = formants([290.0, 610.0, 2150.0], [50.0, 80.0, 60.0]);
const SH_SHAPE: FormantTargets = formants([300.0, 1840.0, 2750.0], [200.0, 100.0, 300.0]);
/// Klatt's F6 (Table I), where the hiss of a sound with no peak of its own measured stands, in Hz.
pub(in super::super) const KLATT_PEAK: FormantTarget =
    FormantTarget { frequency: 4900.0, bandwidth: 1000.0 };
/// Where English speakers' fricatives peak (Jongman, Wayland and Wong 2000, Table 1), in Hz, over voiced and voiceless
/// alike: s and z, sh and zh, f and v, th and dh.
const ALVEOLAR_PEAK: f32 = 6882.0;
const PALATAL_PEAK: f32 = 3712.0;
const LABIODENTAL_PEAK: f32 = 7678.0;
const DENTAL_PEAK: f32 = 7503.0;
/// A sibilant's peak is narrow and well defined; f's and th's spectra are "relatively flat ... with no clearly
/// dominating peak" (the paper's 1.1), so their peak is broad: bandwidths chosen to that, no paper giving them, in Hz.
const SIBILANT_WIDTH: f32 = 1000.0;
const FLAT_WIDTH: f32 = 4000.0;
const fn shaped(bands: [f32; BAND_COUNT], frequency: f32, bandwidth: f32) -> NoiseShape {
    NoiseShape { bands, peak: FormantTarget { frequency, bandwidth } }
}
const NO_NOISE: NoiseShape = NoiseShape { bands: [OFF; BAND_COUNT], peak: KLATT_PEAK };
const SH_NOISE: NoiseShape =
    shaped([OFF, 57.0, 52.0, 54.0, 56.0, OFF], PALATAL_PEAK, SIBILANT_WIDTH);
const CH_NOISE: NoiseShape =
    shaped([OFF, 44.0, 60.0, 53.0, 53.0, OFF], PALATAL_PEAK, SIBILANT_WIDTH);
const LABIAL_NOISE: NoiseShape = NoiseShape { bands: [OFF, OFF, OFF, OFF, OFF, 63.0], ..NO_NOISE };
/// A velar burst's noise is strongest at the next vowel's F2, so that its one compact peak follows the vowel: Klatt's
/// own (A3 53 dB, A4 to A6 43 to 45) hold only before a front vowel, and kept the burst's peak at 3.7 kHz before [i]
/// and [u] alike.
const VELAR_NOISE: NoiseShape =
    NoiseShape { bands: [53.0, 38.0, 30.0, 30.0, OFF, OFF], ..NO_NOISE };
const DENTAL_NOISE: NoiseShape = shaped([OFF, OFF, OFF, OFF, 21.0, 41.0], DENTAL_PEAK, FLAT_WIDTH);
const LABIODENTAL_NOISE: NoiseShape =
    shaped([OFF, OFF, OFF, OFF, OFF, 43.0], LABIODENTAL_PEAK, FLAT_WIDTH);
const ALVEOLAR_NOISE: NoiseShape =
    shaped([OFF, OFF, OFF, OFF, 50.5, OFF], ALVEOLAR_PEAK, SIBILANT_WIDTH);
const M_SHAPE: FormantTargets = formants([480.0, 1270.0, 2130.0], [40.0, 200.0, 200.0]);
const NASAL_POLE: f32 = 270.0;
const NASAL_ZERO: f32 = 450.0;

/// Every speech sound. NG is not in Klatt's tables: it takes m's nasal values with the velar locus (k's F2 and F3),
/// set by ear. ZH is not either: it is SH voiced, its F1 and bandwidths lowered as z's are from s's. WH is w breathed.
pub(in super::super) static SOUNDS: [SoundRow; SOUND_COUNT] = [
    voiced_at(
        vowel(
            "IY",
            formants([310.0, 2020.0, 2960.0], [45.0, 200.0, 400.0]),
            formants([290.0, 2070.0, 2960.0], [60.0, 200.0, 400.0]),
            lengths(155.0, 55.0),
        ),
        56.2,
    ),
    voiced_at(
        vowel(
            "IH",
            formants([400.0, 1800.0, 2570.0], [50.0, 100.0, 140.0]),
            formants([470.0, 1600.0, 2600.0], [50.0, 100.0, 140.0]),
            lengths(135.0, 40.0),
        ),
        56.4,
    ),
    voiced_at(
        vowel(
            "EY",
            formants([480.0, 1720.0, 2520.0], [70.0, 100.0, 200.0]),
            formants([330.0, 2020.0, 2600.0], [55.0, 100.0, 200.0]),
            lengths(180.0, 100.0),
        ),
        57.5,
    ),
    voiced_at(
        vowel(
            "EH",
            formants([530.0, 1680.0, 2500.0], [60.0, 90.0, 200.0]),
            formants([620.0, 1530.0, 2530.0], [60.0, 90.0, 200.0]),
            lengths(150.0, 70.0),
        ),
        57.8,
    ),
    voiced_at(
        vowel(
            "AE",
            formants([620.0, 1660.0, 2430.0], [70.0, 150.0, 320.0]),
            formants([650.0, 1490.0, 2470.0], [70.0, 100.0, 320.0]),
            lengths(230.0, 80.0),
        ),
        62.4,
    ),
    vowel(
        "AA",
        formants([700.0, 1220.0, 2600.0], [130.0, 70.0, 160.0]),
        formants([700.0, 1220.0, 2600.0], [130.0, 70.0, 160.0]),
        lengths(240.0, 100.0),
    ),
    voiced_at(
        vowel(
            "AO",
            formants([600.0, 990.0, 2570.0], [90.0, 100.0, 80.0]),
            formants([630.0, 1040.0, 2600.0], [90.0, 100.0, 80.0]),
            lengths(240.0, 130.0),
        ),
        56.4,
    ),
    voiced_at(
        vowel(
            "AH",
            formants([620.0, 1220.0, 2550.0], [80.0, 50.0, 140.0]),
            formants([620.0, 1220.0, 2550.0], [80.0, 50.0, 140.0]),
            lengths(160.0, 60.0),
        ),
        56.3,
    ),
    voiced_at(
        vowel(
            "OW",
            formants([540.0, 1100.0, 2300.0], [80.0, 70.0, 70.0]),
            formants([450.0, 900.0, 2300.0], [80.0, 70.0, 70.0]),
            lengths(220.0, 80.0),
        ),
        57.2,
    ),
    voiced_at(
        vowel(
            "UH",
            formants([450.0, 1100.0, 2350.0], [80.0, 100.0, 80.0]),
            formants([500.0, 1180.0, 2390.0], [80.0, 100.0, 80.0]),
            lengths(210.0, 70.0),
        ),
        57.9,
    ),
    voiced_at(
        vowel(
            "UW",
            formants([350.0, 1250.0, 2200.0], [65.0, 110.0, 140.0]),
            formants([320.0, 900.0, 2200.0], [65.0, 110.0, 140.0]),
            lengths(230.0, 150.0),
        ),
        54.3,
    ),
    voiced_at(
        vowel(
            "ER",
            formants([470.0, 1270.0, 1540.0], [100.0, 60.0, 110.0]),
            formants([420.0, 1310.0, 1540.0], [100.0, 60.0, 110.0]),
            lengths(180.0, 80.0),
        ),
        55.3,
    ),
    vowel(
        "AY",
        formants([660.0, 1200.0, 2550.0], [100.0, 70.0, 200.0]),
        formants([400.0, 1880.0, 2500.0], [70.0, 100.0, 200.0]),
        lengths(250.0, 150.0),
    ),
    vowel(
        "AW",
        formants([640.0, 1230.0, 2550.0], [80.0, 70.0, 140.0]),
        formants([420.0, 940.0, 2350.0], [80.0, 70.0, 80.0]),
        lengths(240.0, 100.0),
    ),
    voiced_at(
        vowel(
            "OY",
            formants([550.0, 960.0, 2400.0], [80.0, 50.0, 130.0]),
            formants([360.0, 1820.0, 2450.0], [60.0, 50.0, 160.0]),
            lengths(280.0, 150.0),
        ),
        56.4,
    ),
    voiced_at(vowel("AX", AX_SHAPE, AX_SHAPE, lengths(120.0, 60.0)), 56.3),
    voiced_at(steady("w", SoundKind::Sonorant, W_SHAPE, lengths(80.0, 60.0)), APPROXIMANT_VOICING),
    voiced_at(
        steady(
            "y",
            SoundKind::Sonorant,
            formants([260.0, 2070.0, 3020.0], [40.0, 250.0, 500.0]),
            lengths(80.0, 40.0),
        ),
        APPROXIMANT_VOICING,
    ),
    voiced_at(
        steady(
            "r",
            SoundKind::Sonorant,
            formants([310.0, 1060.0, 1380.0], [70.0, 100.0, 120.0]),
            lengths(80.0, 30.0),
        ),
        APPROXIMANT_VOICING,
    ),
    voiced_at(
        steady(
            "l",
            SoundKind::Sonorant,
            formants([310.0, 1050.0, 2880.0], [50.0, 100.0, 280.0]),
            lengths(80.0, 40.0),
        ),
        54.1,
    ),
    bending(
        nasal(
            voiced_at(steady("m", SoundKind::Nasal, M_SHAPE, lengths(70.0, 60.0)), 56.5),
            NASAL_POLE,
            NASAL_ZERO,
        ),
        M_BENDS,
    ),
    bending(
        nasal(
            voiced_at(
                steady(
                    "n",
                    SoundKind::Nasal,
                    formants([480.0, 1340.0, 2470.0], [40.0, 300.0, 300.0]),
                    lengths(60.0, 50.0),
                ),
                52.8,
            ),
            NASAL_POLE,
            NASAL_ZERO,
        ),
        N_BENDS,
    ),
    bending(
        nasal(
            voiced_at(
                steady(
                    "NG",
                    SoundKind::Nasal,
                    formants([480.0, 1990.0, 2850.0], [40.0, 200.0, 200.0]),
                    lengths(95.0, 60.0),
                ),
                56.0,
            ),
            NASAL_POLE,
            NASAL_ZERO,
        ),
        NG_BENDS,
    ),
    bending(
        noisy(
            steady(
                "f",
                SoundKind::Fricative,
                formants([340.0, 1100.0, 2080.0], [200.0, 120.0, 150.0]),
                lengths(100.0, 80.0),
            ),
            LABIODENTAL_NOISE,
            HISS,
        ),
        F_BENDS,
    ),
    bending(
        noisy(
            steady(
                "v",
                SoundKind::Fricative,
                formants([220.0, 1100.0, 2080.0], [60.0, 90.0, 120.0]),
                lengths(60.0, 40.0),
            ),
            LABIODENTAL_NOISE,
            BUZZ_AND_HISS,
        ),
        V_BENDS,
    ),
    bending(
        noisy(
            steady(
                "TH",
                SoundKind::Fricative,
                formants([320.0, 1290.0, 2540.0], [200.0, 90.0, 200.0]),
                lengths(90.0, 60.0),
            ),
            DENTAL_NOISE,
            HISS,
        ),
        ALVEOLAR_HISS_BENDS,
    ),
    bending(
        noisy(
            steady(
                "DH",
                SoundKind::Fricative,
                formants([270.0, 1290.0, 2540.0], [60.0, 80.0, 170.0]),
                lengths(50.0, 30.0),
            ),
            DENTAL_NOISE,
            BUZZ_AND_HISS,
        ),
        DH_BENDS,
    ),
    bending(
        noisy(
            steady(
                "s",
                SoundKind::Fricative,
                formants([320.0, 1390.0, 2530.0], [200.0, 80.0, 200.0]),
                lengths(105.0, 60.0),
            ),
            ALVEOLAR_NOISE,
            HISS,
        ),
        ALVEOLAR_HISS_BENDS,
    ),
    bending(
        noisy(
            steady(
                "z",
                SoundKind::Fricative,
                formants([240.0, 1390.0, 2530.0], [70.0, 60.0, 180.0]),
                lengths(75.0, 40.0),
            ),
            ALVEOLAR_NOISE,
            BUZZ_AND_HISS,
        ),
        Z_BENDS,
    ),
    bending(
        noisy(steady("SH", SoundKind::Fricative, SH_SHAPE, lengths(105.0, 80.0)), SH_NOISE, HISS),
        SH_BENDS,
    ),
    bending(
        noisy(
            steady(
                "ZH",
                SoundKind::Fricative,
                formants([240.0, 1840.0, 2750.0], [70.0, 80.0, 270.0]),
                lengths(70.0, 40.0),
            ),
            SH_NOISE,
            BUZZ_AND_HISS,
        ),
        ZH_BENDS,
    ),
    bending(
        noisy(
            steady(
                "CH",
                SoundKind::Affricate,
                formants([350.0, 1800.0, 2820.0], [200.0, 90.0, 300.0]),
                lengths(70.0, 50.0),
            ),
            CH_NOISE,
            HISS,
        ),
        CH_BENDS,
    ),
    bending(
        noisy(
            steady(
                "j",
                SoundKind::Affricate,
                formants([260.0, 1800.0, 2820.0], [60.0, 80.0, 270.0]),
                lengths(70.0, 50.0),
            ),
            CH_NOISE,
            BUZZ_AND_HISS,
        ),
        J_BENDS,
    ),
    bending(
        noisy(
            steady(
                "p",
                SoundKind::Plosive,
                formants([400.0, 1100.0, 2150.0], [300.0, 150.0, 220.0]),
                lengths(90.0, 50.0),
            ),
            LABIAL_NOISE,
            HISS,
        ),
        P_BENDS,
    ),
    bending(
        noisy(
            steady(
                "b",
                SoundKind::Plosive,
                formants([200.0, 1100.0, 2150.0], [60.0, 110.0, 130.0]),
                lengths(85.0, 60.0),
            ),
            LABIAL_NOISE,
            VOICED_BURST,
        ),
        B_BENDS,
    ),
    bending(
        noisy(
            steady(
                "t",
                SoundKind::Plosive,
                formants([400.0, 1600.0, 2600.0], [300.0, 120.0, 250.0]),
                lengths(75.0, 50.0),
            ),
            NoiseShape { bands: [OFF, 30.0, 45.0, 57.0, 63.0, OFF], ..NO_NOISE },
            HISS,
        ),
        T_BENDS,
    ),
    bending(
        noisy(
            steady(
                "d",
                SoundKind::Plosive,
                formants([200.0, 1600.0, 2600.0], [60.0, 100.0, 170.0]),
                lengths(75.0, 50.0),
            ),
            NoiseShape { bands: [OFF, 47.0, 60.0, 62.0, 60.0, OFF], ..NO_NOISE },
            VOICED_BURST,
        ),
        D_BENDS,
    ),
    bending(
        velar(noisy(
            steady(
                "k",
                SoundKind::Plosive,
                formants([300.0, 1990.0, 2850.0], [250.0, 160.0, 330.0]),
                lengths(80.0, 60.0),
            ),
            VELAR_NOISE,
            HISS,
        )),
        K_BENDS,
    ),
    bending(
        velar(noisy(
            steady(
                "g",
                SoundKind::Plosive,
                formants([200.0, 1990.0, 2850.0], [60.0, 150.0, 280.0]),
                lengths(80.0, 60.0),
            ),
            VELAR_NOISE,
            VOICED_BURST,
        )),
        G_BENDS,
    ),
    breathed(
        steady("h", SoundKind::Aspirate, AX_SHAPE, lengths(80.0, 20.0)),
        FormantsFrom::Following { first_bandwidth: ASPIRATE_FIRST_BANDWIDTH },
    ),
    breathed(steady("WH", SoundKind::Aspirate, W_SHAPE, lengths(80.0, 60.0)), FormantsFrom::Own),
    SoundRow {
        source: SILENCE,
        ..steady(PAUSE_NAME, SoundKind::Pause, AX_SHAPE, lengths(100.0, 100.0))
    },
];
