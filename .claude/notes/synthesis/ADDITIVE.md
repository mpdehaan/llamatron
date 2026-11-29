# Additive Synthesis for Real-Time Voices

The research behind the Spectral engine, the harmonic oscillator of
`.claude/features/SYNTH_IDEAS.md`: how a voice is built as a sum of sine
partials, how a few controls shape a whole spectrum, the algorithms suited to
a per-voice callback and their costs, and the open implementations worth
reading. Costs are operations a sample a voice, adds and multiplies, a table
read counted as about four.

## 1. Principle

A sound is built as a sum of sinusoids, its partials:

```
y(t) = Σ_k A_k(t) · sin(φ_k(t)),    dφ_k/dt = 2π f_k(t)
```

Every other method reaches its spectrum indirectly, by filtering a rich wave,
by modulating one wave with another or by reading a stored cycle; additive
synthesis states it directly. Two things follow that no other method has:

- The spectrum is known exactly, so it is band-limited exactly: a partial at
  or over the band limit is simply not made.
- Every partial moves on its own, in level, frequency and noisiness.

Its classic weakness is control: sixty-four partials have 192 parameters. A
harmonic oscillator answers it with a recipe, a few controls that generate
every partial's level, such as a center that moves the loudest partial up and
down the row and a spread of how many around it sound. The design question
of the whole instrument is that recipe and its motion in time (sections 3 and
4).

## 2. Making the Partials

### 2.1 Phase Accumulators and a Sine Table

Each partial keeps a phase, adds its increment each sample and reads a sine
table: about 6 a partial, plus 2 for its level. It takes any frequency and
any modulation sample by sample. A 4,096-point table read with linear
interpolation leaves stray tones near -100 dB, which is enough.

### 2.2 Rotating Phasors

Each partial is a complex number multiplied each sample by its rotation
`e^{iω_k}`: four multiplies and two adds, about 8 a partial with its level,
and it vectorizes across partials, eight lanes at a time. A rotation is
worked out again only when the partial's frequency changes, once a control
block of 16 to 32 samples:

- For exact harmonics, rotation `n` is rotation 1 to the power `n`, one
  complex multiply a partial a block.
- For stretched partials each needs its own sine and cosine, about 40 a
  partial a block: about 80 a sample for 64 partials during a glide, nothing
  while the pitch holds.

The magnitude drifts in single precision and is held at one once a block by
one Newton step, `z ← z · (3 − |z|²)/2`.

### 2.3 The Chebyshev Recurrence

`sin((n+1)x) = 2cos(x)·sin(nx) − sin((n−1)x)` gives every harmonic from one
sine and cosine a sample, about 4 a harmonic, and takes vibrato and audio-rate
pitch modulation freely, since only one phase moves. It cannot make
inharmonic partials, it is serial across harmonics (vectorized only across
voices), and its error grows with order in single precision, so a long run is
reseeded with a direct sine every 16 to 24 harmonics. The eurorack repository
of Émilie Gillet (MIT), `plaits/dsp/oscillator/harmonic_oscillator.h`, does
exactly this, scales each harmonic by `1 − 2f` near the band limit, and
interpolates levels and frequency across the block against zipper noise.

### 2.4 Inverse-FFT Synthesis

Rodet and Depalle's method writes each partial into a spectrum as a small
kernel, the transform of the synthesis window, 7 to 9 bins wide for a
Blackman-Harris window, then makes each frame with one inverse real FFT and
overlap-adds the frames. At N = 512 and a hop of 128, the transform costs
about 80 a sample, the kernels about 0.3 a partial and the overlap-add 2:
about 110 a sample for 100 partials and 165 for 300, where a bank of
oscillators would spend 600 on 100. The two break even near 20 partials.

Frequency is constant within a frame, so a glide comes out in steps a hop
long, smoothed by the overlap, and partials closer than about two bins (170
Hz at 44.1 kHz with N = 512) are poorly resolved. The usual answer is a
hybrid: the lowest partials from oscillators, the rest from the transform.
Noise bands cost almost nothing here, as bins of random phase under a
spectral envelope.

### 2.5 Closed Forms: Discrete Summation Formulas

Moorer gave sums of many sinusoids in closed form:

```
Σ_{k=0}^{N−1} a^k sin(θ + kβ)
    = [sin θ − a sin(θ−β) − a^N (sin(θ+Nβ) − a sin(θ+(N−1)β))]
      / (1 + a² − 2a cos β)
```

N partials from `θ`, spaced by `β` at any ratio, harmonic or not, falling off
by `a`, for four sinusoids and a divide, about 30 a sample whatever N is. It
is band-limited exactly when N is worked out from the pitch. The denominator
nears zero as `a → 1` while `cos β → 1`, so `a` is held at 0.98 or under and
the division guarded; and N steps as the pitch moves, a click unless the top
partial fades, so N is made fractional, crossfading the `a^N` and `a^(N+1)`
terms.

## 3. Shaping the Spectrum

### 3.1 Recipes

A recipe works out every partial's level from two or three controls, once a
control block, its levels interpolated across the block. Those that suit a
harmonic oscillator, each about 10 to 40 a sample at block rate:

- **A peak of harmonics**: energy gathered around a center harmonic with a
  width, the harmonic oscillator's classic sound. Sweeping the center sounds
  like a resonant filter that never rings or runs away; a narrow width sings
  or whistles.
- **Odd against even**: from every harmonic (full, saw-like) through odd only
  (hollow, clarinet-like) to even leaning over the fundamental (an octave up,
  organ-like), with a tilt.
- **Moving notches**: levels `|cos(π k c)|^p`, a comb across the partials;
  moving `c` sweeps notches through the spectrum, an exact phaser that tracks
  the note and keeps its loudness.
- **An endless glide**: partials an octave apart under a fixed bell-shaped
  envelope, their positions moving on so that the sound seems to rise or fall
  forever (Shepard, Risset); the bell takes each partial to silence before it
  wraps round, so nothing clicks.
- **Number series**: only the partials whose numbers belong to a series,
  primes, squares, a Fibonacci run, every third: glassy, uneven timbres no
  filter makes; a change of series crossfades over one block.
- **The classic shapes as spectra**: sine, triangle, square, saw and a narrow
  pulse, morphed partial by partial, with no dip in loudness.

### 3.2 Spectral Envelopes

A spectral envelope `E(f)` sets each partial's level by its frequency rather
than its number, so that formants stay put while the pitch moves, the mark of
voices and instrument bodies. Cheapest first: a few peaks, each a center, a
width and a gain, summed or maxed; a breakpoint curve in log frequency; an
all-pole model sampled at each partial. Three to five raised-cosine peaks
over 64 partials cost about 20 to 40 a sample at blocks of 32. A table of
vowels' three formants gives a bass line that talks without a filter, a
single size control moving every formant together from small to large.

### 3.3 Each Partial's Envelope

Each partial having its own level, each may have its own envelope, generated
from two controls; this gives additive synthesis its most natural motion:

- **Decay tilt**: partial `k` decays in `T·k^(−d)`, so the high partials die
  first, the mark of plucked and struck sound.
- **Attack spread**: the partials enter one after another, a blooming,
  bowed onset.
- **Wandering**: each partial's level drifts on a slow random source of its
  own, seeded by the note, a glinting pad that never repeats and is the same
  in every render.

The envelopes run once a block, about 1 a partial a sample.

### 3.4 Inharmonicity and Spacing

- Stiff string: `f_k = k f0 √(1 + B k²)`, B about 1e-4 in the piano's middle.
- Power law: `f_k = f0 · k^s`, compressed below s = 1, stretched above.
- Frequency shift: `f_k = k f0 + Δ`, a constant offset in hertz, clangorous,
  like a ring modulator.
- Modal tables: an ideal free bar 1, 2.756, 5.404, 8.933, 13.34; a circular
  membrane, from the Bessel zeros, 1, 1.594, 2.136, 2.296, 2.653, 2.918; bell
  ratios. With a steep decay tilt and a strike position shaping the levels as
  `|sin(π k x)|`, these give tuned metal and wood without a waveguide.

One two-way gauge serves: harmonic in the middle, compressed and gong-like to
one side, stretched like a piano and then a bell to the other. Inharmonic
partials need the phasors (2.2) or the transform (2.4), never the recurrence
(2.3) or a single-cycle table. ZynAddSubFX (GPL-2.0-or-later) offers several
such laws as the harmonic positions of its PADsynth, in
`src/Params/PADnoteParameters.cpp`.

### 3.5 Partials Fitted to a Scale

Sethares showed that a timbre whose partials fall on the notes of a scale
sounds most consonant in that scale. Each partial pulled toward the nearest
note of the clip's scale, by an amount, makes chords unusually fused in their
own key: an idea only a tracker, which knows the scale, can offer. The scale
would reach the voice only through a setting shown on the page ("Nothing
hidden", `.claude/rules/UX.md`).

### 3.6 Morphing Two Spectra

Partial by partial, levels are interpolated as square roots and then squared,
which follows loudness evenly (`WAVETABLES.md` 3.2), and frequencies in log
frequency, so that a partial moving between two ratios glides musically.
Unlike a morph of two wavetables it never cancels, since each partial keeps
its own phase; a morph from a harmonic spectrum to a modal one has the
partials glide apart. A second recipe costs its own share plus about 2 a
partial.

### 3.7 Noise Bands: Bandwidth-Enhanced Partials

Fitz and Haken's bandwidth-enhanced partial, the model of the Loris library,
gives each partial a noisiness `κ`:

```
y_k = A_k · (√(1−κ_k) + √(2κ_k)·ζ_k(t)) · sin(φ_k)
```

with `ζ` low-passed noise. As κ rises a pure tone spreads into a narrow band:
breath, bow hiss, wind. One noise source, one-pole low-passed and shared by a
group of partials, costs about 3 a partial; four groups, each a cheap
shift-register noise seeded by the instrument and the note, keep the bands
independent. Weighting κ toward the high partials sounds most natural. For
wide noise the transform (2.4) is better.

## 4. Safety and Quality

### 4.1 Phases and Peak Level

Every set of phases gives the same steady timbre but not the same peak. All
harmonics in sine phase add to a tall spike, the worst crest factor, which
spends the limiter's headroom and hardens the attack; random phases lower it;
Schroeder's phases, `φ_k = π k²/N`, come close to the lowest and are
deterministic. Since a voice's oscillators start at a phase drawn on their own
(`.claude/rules/SYNTHS.md`), Schroeder's pattern is turned as a whole by a
seeded phase of the fundamental, partial `k` by `k·φ`, which keeps the wave's
shape and frees each note's start. A struck bar whose attack should click
keeps its phases aligned; the choice is each recipe's.

### 4.2 Band-Limiting Without Clicks

Dropping partials at the band limit is exact, but a partial dropped outright
clicks during a glide or vibrato. A gain tapering with frequency, a raised
cosine from 0.8 to 0.95 of the program's band limit (`MOST_STEP`, 0.45 of the
sample rate), is applied to every partial; the highest-pitch clamp
(`HIGHEST_PITCH`) still holds the fundamental. Levels change once a block and
are interpolated across it, so nothing zips, and envelopes restart from where
they are. Sixty-four partials reach only about 2 kHz at C1, a darker bass
that the transform's denser face can answer.

### 4.3 Costs of a Harmonic Oscillator

A bank of 64 phasors, vectorized eight wide, costs about 80 to 120 a voice,
520 scalar; a recipe adds about 30, the partials' envelopes about 64, breath
about 200 at four noise groups, a second recipe for a morph about 160. A
dense face of 200 to 400 partials by the transform costs about 110 to 165,
with its eight lowest partials from oscillators.

## 5. Kinds of Synthesis Not Yet Explored Much

Judged from what is built and researched:

- **Distortion synthesis in closed form**: summation formulas (2.5), modified
  FM, `cos ωc t · e^{k(cos ωm t − 1)}`, smoother than FM with sidebands that
  fall fast (Lazzarini and Timoney), and phaseshaping (Kleimola and
  colleagues): cheap, 20 to 40, and nearly band-limited.
- **Waveshaping with Chebyshev polynomials** (Le Brun): exact harmonic
  control from a sine, the highest order capped by the pitch so that it never
  aliases, about 2 an order.
- **Wave terrain synthesis** (Mitsuhashi): an orbit read across a surface of
  two variables, timbres drifting as the orbit moves, about 20.
- **Vector mixing**: four sources crossfaded by a position that modulators
  move.
- **Spectral modeling and resynthesis** (McAulay and Quatieri, Serra and
  Smith), which could analyze llamatron's own renders once, at build time.
- **Audio-rate coupled oscillators** and **frequency shifting** as a source
  of partials.

## 6. Open Projects

| Project | License | What to read |
| --- | --- | --- |
| The eurorack repository of Émilie Gillet (`pichenettes/eurorack`) | MIT | `plaits/dsp/oscillator/harmonic_oscillator.h`, the recurrence, the band-limit fade and the block interpolation; `plaits/dsp/engine/additive_engine.h`, bump-shaped levels from two controls |
| ZynAddSubFX | GPL-2.0-or-later | PADsynth's bandwidth tables and harmonic positions (`src/Params/PADnoteParameters.cpp`); ADsynth's harmonic filter |
| Loris (`tractal/loris`) | GPL-2.0-or-later | bandwidth-enhanced oscillators, partial morphing, analysis by reassignment |
| Vital (`mtytel/vital`) | GPL-3.0 | spectral warps and morphs, `src/synthesis/producers/spectral_morph.h` |
| Surge XT | GPL-3.0-or-later | band-limited wavetable building |
| Csound | LGPL-2.1 | `adsyn`, `tradsyn`, the `pvs` opcodes |
| SuperCollider | GPL-3.0 | `Klang`, `DynKlang`, `Blip` |
| Pure Data | BSD-3-Clause | Puckette's additive and phase-vocoder examples |

MTG's `sms-tools` is AGPL-3.0: read for ideas only, nothing copied.

## 7. References

- J. A. Moorer, "The Synthesis of Complex Audio Spectra by Means of Discrete
  Summation Formulas", JAES 24(9), 1976.
- R. McAulay and T. Quatieri, "Speech Analysis/Synthesis Based on a
  Sinusoidal Representation", IEEE TASSP 34(4), 1986.
- X. Serra and J. O. Smith, "Spectral Modeling Synthesis", CMJ 14(4), 1990.
- X. Rodet and P. Depalle, "Spectral Envelopes and Inverse FFT Synthesis",
  AES 93rd Convention, 1992.
- A. Freed, X. Rodet and P. Depalle, "Synthesis and Control of Hundreds of
  Sinusoidal Partials on a Desktop Computer without Custom Hardware",
  ICSPAT, 1993.
- K. Fitz and L. Haken, "On the Use of Time-Frequency Reassignment in
  Additive Sound Modeling", JAES 50(11), 2002.
- M. Schroeder, "Synthesis of Low-Peak-Factor Signals and Binary Sequences
  with Low Autocorrelation", IEEE Trans. Information Theory 16, 1970.
- W. Sethares, *Tuning, Timbre, Spectrum, Scale*, Springer, 2nd ed., 2005.
- R. Shepard, "Circularity in Judgments of Relative Pitch", JASA 36, 1964.
- J.-C. Risset, *An Introductory Catalogue of Computer Synthesized Sounds*,
  Bell Labs, 1969.
- M. Le Brun, "Digital Waveshaping Synthesis", JAES 27(4), 1979.
- V. Lazzarini and J. Timoney, "New Perspectives on Distortion Synthesis for
  Virtual Analog Oscillators", CMJ 34(1), 2010.
- J. Kleimola, V. Lazzarini, J. Timoney and V. Välimäki, "Phaseshaping
  Oscillator Algorithms for Musical Sound Synthesis", SMC 2010.
- Y. Mitsuhashi, "Audio Signal Synthesis by Functions of Two Variables",
  JAES 30(10), 1982.
