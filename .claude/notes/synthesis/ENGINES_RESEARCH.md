# Synthesis Engines: Algorithms and Open Implementations

A chapter on the sound-generating engines of a software instrument beyond the subtractive voice: frequency and phase
modulation, stacked unison and chord voices, wavetables, additive and West Coast oscillators, organs (tonewheel and
transistor combo), string machines and synth brass, formant choirs and linear-predictive speech, physical models
(plucked, struck, bowed and blown), the piano, chip voices, bytebeat, noise and glitch voices, analog and digital drum
machines (with drums by frequency modulation, from the plucked-string loop and the mesh, and from the physics of
membranes, bars, bowls, shakers and cymbals), drones and their coupled oscillators, divide-down polyphony, risers and
impacts, and speech and song from written words. Each section gives what a musician hears, the principle and algorithm, the open implementations
that realize it (with their licenses), the cost per voice per sample in a real-time callback, and its hazards. The
analog building blocks (oscillator anti-aliasing, filters, envelopes, the low-pass gate, the analog drum circuits) are
in `QUALITY_RESEARCH.md`; the effects in `EFFECTS_RESEARCH.md`.

## 1. Frequency and Phase Modulation

### 1.1 Principle

John Chowning, "The synthesis of complex audio spectra by means of frequency modulation" (JAES 1973). A carrier
sine's phase is modulated by another sine (the modulator): `y = sin(ωc t + I sin(ωm t))`. The spectrum has partials at
`ωc ± k ωm` with amplitudes given by Bessel functions `J_k(I)`; the modulation index I sets brightness, the
carrier-to-modulator ratio sets harmonicity (integer ratios harmonic, irrational ratios bell-like and metallic). An
envelope on I makes the brightness evolve as a struck or blown sound's does, which is the whole art of FM. In
practice instruments use **phase modulation** (adding the modulator to the carrier's phase rather than its
frequency), which is equivalent for sinusoids, keeps the carrier's pitch exact under DC in the modulator, and lets
operators be chained without drift.

### 1.2 Operators and algorithms

An operator is a sine oscillator with its own envelope and output level, a frequency ratio or fixed frequency, and
velocity and key scaling of its level. Four or six operators are wired by an **algorithm**: which modulate which, which
are carriers summed to the output, and which one feeds back into itself. The classic 1980s six-operator instruments
offered 32 algorithms; four-operator ones eight.

### 1.3 Feedback

An operator modulating its own phase with its previous output produces, as feedback rises, a saw-like then noisy
spectrum. A one-sample feedback loop oscillates at half the sample rate when strong; the open reconstruction of the
1980s six-operator instrument averages the last two outputs before feeding back, which places a zero at Nyquist and
tames it. In `asb2m10/dexed`, `source/msfa/fm_op_kernel.cc` (Apache-2.0, from the MSFA project,
read for this chapter): `scaled_fb = (y0 + y) >> (fb_shift + 1)`; `y0 = y`; `y = sin(phase + scaled_fb)`, with the
output scaled by a gain interpolated linearly across each block.

### 1.4 Fixed-point and log-domain detail

The same code keeps phase in 24-bit fixed point, reads a 1024-entry sine table storing value and delta pairs for
one-multiply interpolation, and works out each operator's gain from envelope and level in a logarithmic domain,
converted once a block by an exponential table, so that envelopes behave as the hardware's did (linear in decibels).
The original's envelopes have four rates and four levels per operator, their rates scaled by key. `pichenettes/
eurorack`, `plaits/dsp/fm/` (MIT) is a second, compact reading of the same six-operator voice with its algorithms,
envelopes and LFO, written for a small processor.

### 1.5 Aliasing

FM's bandwidth is about `2 (I fm + fm)` (Carson's rule). A high index on a high note puts energy above Nyquist and it
folds. Remedies: limit the index by key (scale index down above a pitch), run the operators at 2x for bright patches,
or accept it, since the original hardware aliased too and its character includes it.

### 1.6 Two- and four-operator FM and FM drums

- **Two-operator** voices (one modulator, one carrier, modulator feedback) already give electric pianos, basses and
  bells; the index from an envelope and velocity. `plaits/dsp/engine/fm_engine` (MIT) is a two-operator voice with
  feedback.
- **FM drums.** Kick: a sine with a fast exponential pitch drop and a short index burst for the click. Snare: a carrier
  near 180 to 250 Hz modulated at an inharmonic ratio with a fast-decaying index, plus noise. Hats and cymbals: high
  inharmonic ratios (such as 1:1.4 and 1:3.1) and high index, through a high-pass. Toms: like the kick with less drop.
  `pichenettes/eurorack`, `plaits/dsp/drums/synthetic_bass_drum.h` and `synthetic_snare_drum.h` (MIT) are compact
  digital drum voices of this kind.

### 1.7 Cost

A table-read operator with linear interpolation: about 6 operations; six operators and the algorithm's sums about 50 a
voice a sample, envelopes at block rate. Exponential gain conversion once a block.

### 1.8 Spending more on FM

Where the processor allows, three choices raise FM above the hardware it
descends from, each to be offered as the engine's quality and not hidden,
since the hardware's flaws are also its sound:

- **The sine itself.** A 1024-entry table read with linear interpolation
  has errors about 100 dB down, below anything else in the voice; a table
  read without interpolation, as the earliest chips did, is 50 to 60 dB
  down and audibly gritty on a pure low sine. A sine by polynomial (a
  fitted seventh-order odd polynomial on a quarter cycle is within about
  a millionth) costs about the same as the table and needs no memory.
  The grit, where it is wanted, is a deliberate truncation of the phase
  to 10 bits, a setting.
- **Running the operators faster.** Aliasing in FM is in the sidebands
  (1.5), and nothing corrects it but rate. At twice the rate, sidebands up
  to 48 kHz are represented and removed by the decimator instead of
  folding: a bright patch gains an octave and a half of clean playing
  range. The cost is exact: twice the operators, plus one decimator for
  the instrument (`QUALITY_RESEARCH.md`, section 4.3: the voices are
  summed at the high rate and brought down once). Six operators at twice
  the rate are about 100 operations a voice; at four times, 200, and the
  top octave of the keyboard is clean at any index a patch would use.
- **An index limited by the key.** With carrier `fc`, modulator `fm` and
  index `I`, the sidebands that matter end at `fc + (I + 1) fm`. Holding
  that under the running Nyquist by scaling `I` down on high notes costs
  one division a note and is inaudible until it acts; with the doubled
  rate it rarely acts at all.
- **Feedback solved, not delayed.** The feedback operator obeys `y =
  sin(p + b y)`. With one sample of delay and the two-sample mean (1.3)
  it is the hardware; the mean is a low-pass in the loop, which is why
  hardware feedback saws are dull at the top and why strong feedback
  turns to noise through a period-doubling instability of the delayed
  loop. Solved in the sample, by Newton's method from the last value,
  `y <- y - (y - sin(p + b y)) / (1 - b cos(p + b y))`, the wave for `b`
  under one is the exact one: a smooth skewed sine that approaches a saw
  as `b` nears one, bright to the top, and with no noise regime, since
  the equation has one solution. Past one it has several and jumps
  between them, which is a discontinuity that aliases. So: the solved
  form for clean saw-like timbres up to `b` of about 0.95, the delayed
  form for the classic rasp and noise; they are two different sounds, not
  a better and a worse.
- **Tables for feedback.** A feedback operator at a fixed `b` is a fixed
  single-cycle wave, so the solved wave may be tabulated for a few dozen
  values of `b` with band-limited levels, as any wavetable is
  (`WAVETABLES.md`), and read with a crossfade between neighbors as `b`
  moves: no loop at all, no aliasing, and the index movable every
  sample. This only serves an operator that is not itself modulated by
  another, since a table read at a modulated phase is ordinary phase
  modulation of a rich wave, with correspondingly wider sidebands.

## 2. Unison and Chord Voices

### 2.1 The stacked-saw lead

Many saws detuned around a note: the dance-music lead of the late 1990s and after. Adam Szabo's bachelor's thesis
(2010) measured the stacked-saw oscillator of a late-1990s virtual-analog synthesizer and published:

- seven saws, one at pitch and three pairs detuned symmetrically;
- a detune control mapped nonlinearly (an eleventh-order polynomial fit), slow at first and spreading fast near the
  top;
- a mix control setting the center saw's level as `-0.55366 x + 0.99785` and the side saws' as
  `-0.73764 x² + 1.2841 x + 0.044372`;
- a high-pass at the fundamental to remove the sub-fundamental mud of aliasing in the original;
- free-running random phases at each note, so that no two notes start alike.

### 2.2 Unison in general

N voices of any waveform, detuned over a spread (linearly in cents, or by a curve that keeps the inner voices close),
panned across the stereo field when stereo exists, each with its own drift. Level normalization of about `1/sqrt(N)`
keeps loudness even as N changes. Surge XT's oscillators (GPL-3.0-or-later) and Vital (GPL-3.0) both offer unison with
spread and stereo controls. Cost scales with N: seven polyBLEP saws are about 50 operations a voice.

### 2.3 Chord voices

One note plays a chord: a set of intervals above (and below) the played pitch, each a voice of the oscillator. Interval
sets: power chord (0, 7, 12), major (0, 4, 7), minor (0, 3, 7), sus2 and sus4, sevenths, sixths, ninths, stacked fourths
and fifths, octave stacks. Inversions and spread keep a chord from muddying in low registers (drop the third an octave
below a pitch, or open the voicing). `plaits/dsp/chords/chord_bank.cc` (MIT) holds a bank of chords with inversion
control and a voicing scheme that keeps voices within a span. Cost: the oscillator's cost times the chord's size.

## 3. Wavetable Synthesis

A wavetable is a sequence of single-cycle frames; a position control scans through them. Each frame needs mip levels
(`QUALITY_RESEARCH.md`, section 1.4); reading between frames interpolates linearly in the time domain (cheap; can
cancel partials whose phases differ between frames) or blends spectra (phase-aligned frames avoid the cancellation).
Vital (`mtytel/vital`, GPL-3.0) generates frames from wave, spectral and line sources and offers phase and spectral
"warps" (bending the phase read, shifting or stretching spectra) applied per sample or by table regeneration. Surge
XT's wavetable oscillator (GPL-3.0-or-later) uses band-limited tables per octave with interpolation between frames. Cost:
four table reads (two frames, two adjacent samples) and lerps, about 10 operations a voice; frame regeneration for
spectral warps is block-rate work.

## 4. Additive and West Coast Oscillators

### 4.1 Additive harmonic banks

A sum of sines at harmonics (or stretched partials), their levels from a few macro controls: a spectral centroid
(where the energy peaks), a width (how many partials around it), odd against even balance, and a tilt. Cheap sines come
from rotating phasors: each partial a complex number multiplied by its fixed rotation each sample (four multiplies and
two adds), renormalized occasionally, or from a Chebyshev recurrence `sin((n+1)x) = 2 cos x sin(nx) - sin((n-1)x)`,
which computes all harmonics of one fundamental with one multiply-add each. Partials above Nyquist are skipped.
`plaits/dsp/engine/additive_engine.h` (MIT) sums up to 24 or more harmonics with bump-shaped amplitude profiles.
Cost: 2 to 6 operations a partial; 32 partials about 100 a voice.

### 4.2 Complex oscillator, through-zero FM and wavefolding

The West Coast complex oscillator pairs a modulation oscillator and a principal one with linear FM, timbre by
wavefolding and a symmetry control. **Through-zero FM** lets the instantaneous frequency of the principal oscillator go
negative (the phase runs backward), so deep linear FM keeps its pitch center instead of going flat; in a phase
accumulator this only needs the increment to be allowed to be negative and the waveform read to handle backward
wraps (with BLEP corrections whose sign follows the direction). **Wavefolding** reflects a sine past thresholds
several times: the multi-stage folders of 1970s West Coast instruments; Esqueda, Pöntynen, Parker and Bilbao ("Virtual
analog models of two classic wavefolder circuits", Applied Sciences 2017) give circuit models and their ADAA forms.
`chowdsp_waveshapers` has a West Coast folder model (GPL-3.0). Cost: a sine, a folder with ADAA (about 15
operations), 2x oversampling for deep folds.

## 5. Organs

### 5.1 The tonewheel organ

A motor drives 91 toothed wheels past electromagnetic pickups, each producing a near-sine at a pitch set by its gear
ratio (approximations of equal temperament, so slightly off in a fixed, characteristic way). Each key closes nine
contacts on nine busbars, one per drawbar footage: 16', 5 1/3', 8', 4', 2 2/3', 2', 1 3/5', 1 1/3' and 1' (the
fundamental's sub-octave, fifth, unison, octave, twelfth, fifteenth, seventeenth, nineteenth and twenty-second).
Drawbars set each footage's level in nine steps of about 3 dB. Character:

- **Foldback.** The wheels run out at both ends: the highest footages of the top keys fold back an octave, and the
  lowest wheels of the 16' are reused, so the timbre changes slightly across the keyboard.
- **Leakage and crosstalk.** Neighboring wheels leak into each pickup at -40 to -60 dB, a faint halo of other pitches
  that is part of the sound.
- **Wheel waveform.** Not pure sines: the low wheels carry a little of their harmonics, the high wheels are nearly pure.
- **Key click.** The nine contacts close at slightly different moments and bounce, so each note starts with a short
  burst of broadband noise and switching transients; players value it, and a level control is usual.
- **Percussion.** A single-triggered (only when all keys were up) decaying copy of the second or third harmonic, fast
  (a few hundred milliseconds) or slow (about a second or more), normal or soft; enabling it steals the 1' drawbar on
  the original.
- **Vibrato and chorus scanner.** A mechanical scanner sweeps across taps of an LC delay line (about a millisecond in
  all) at about 7 Hz, three depths of vibrato, and chorus modes mixing the vibrato with the dry signal.
- **Preamp.** A tube preamplifier and the rotary speaker's amplifier, often driven (`EFFECTS_RESEARCH.md`, section 6).

`setBfree` (`pantherb/setBfree`, GPL-2.0-or-later) models all of this: a tone generator of the 91 wheels with their
gear ratios, crosstalk and per-wheel harmonics, nine busbars, key click, percussion, the scanner vibrato as an
interpolated delay, an overdrive, and the rotary speaker. Implementation note: run all 91 wheels (or the subset in use)
as one oscillator bank, each wheel once regardless of how many keys use it, then sum each key's nine contributions
through the drawbar gains into the busbars. Cost: about 91 table-read sines (about 300 operations) for the whole
instrument plus a few operations per sounding key-footage; full polyphony is nearly free beyond the bank.

### 5.2 The transistor combo organs

The 1960s combo organs are divide-down designs: twelve top-octave oscillators (one per pitch class), each divided by
flip-flops into the lower octaves, so every C on the keyboard is phase-locked to every other. The divided square waves
pass through RC filter networks ("tabs" or "stops": flute, reed, string, brass) that shape their spectra; keying is a
simple switch, with a little click. The British combo organ's reedy brightness and the Italian one's thinner, buzzier
voice come from their different filter networks and waveforms (the Italian design adds sharper pulse shapes). Vibrato
is a pitch LFO of about 5 to 7 Hz applied to the top oscillators, so it moves every note together. Implementation: twelve
band-limited oscillators (or one master and exact ratios), octave-divided waveforms generated by reading each at
power-of-two speeds from one phase (so phase lock is exact), per-tab fixed filters on the sum (one filter per tab
for the whole instrument, since keying is linear). Cost: tiny per note; the filters are per instrument.

## 6. String Machines and Synth Brass

### 6.1 String machine

The 1970s string ensembles: divide-down oscillators (as 5.2) giving phase-locked saw-like waves at 8' and 4', a gentle
attack and release envelope per key or for the whole keyboard (paraphonic), a fixed formant filter (a broad peak
around 1 to 2 kHz and a high cut), and the ensemble chorus (`EFFECTS_RESEARCH.md`, section 2.4), which is the sound.
The phase lock between octaves (every key's 4' locked to its 8') is what makes a played chord sound "organ-like"
before the ensemble thickens it.

### 6.2 Synth brass

The bright, stabbing brass of early-1980s keyboard anthems: two saws detuned a few cents, a low-pass filter whose
envelope has an attack slightly slower than the amplifier's (20 to 80 ms) and a strong amount, so each note "blooms"
open; little resonance; a pitch envelope starting 20 to 50 cents flat and rising over 30 to 80 ms (the lip settling);
slight vibrato after onset. A stab is the same with a short decay and no sustain. The vintage brass ensemble keyboards
add a divide-down source, a formant-style fixed filter and a "growl" (fast modulation at onset).

### 6.3 Physical brass

A lip-reed model: the lips as a mass-spring resonator driven by mouth pressure, the bore as a delay-line waveguide, the
bell as a high-pass reflection filter. Perry Cook's Synthesis ToolKit (`thestk/stk`, a permissive MIT-style license)
has `Brass` built this way; it is sensitive to its parameters and needs tuning per register.

### 6.4 Divide-down polyphony

The polyphonic ensembles of the 1970s reached full polyphony, every key at
once, without a voice for each key: one high-frequency master oscillator
is divided by twelve fixed whole numbers into the twelve notes of the top
octave, and each of those is halved again and again by flip-flops for the
octaves below. Every key has a tone waiting; a key only lets it through.

**The top octave.** The divisors of the usual top-octave divider are 239
for the highest C, then 253, 268, 284, 301, 319, 338, 358, 379, 402, 426
and 451 down to C sharp, and 478 for the C below. They are the nearest
whole numbers to equal temperament and miss it by a little: against the
lowest note, the eleven notes above it come out at +0.7, -0.6, -0.2,
+1.8, +0.5, 0.0, +0.2, +0.7, +1.3, +1.7 and +1.5 cents from equal
temperament, and the octave exact. The
errors are fixed, the same in every octave and on every unit, and are
part of why these instruments sound placid: every interval beats at its
own slow, unchanging rate.

**What follows from dividing.**

- **Octaves cannot beat.** Every C is the same wave counted down, locked
  in phase for ever. A chord of octaves is one periodic wave, hollow and
  organ-like; the thickening must come from elsewhere.
- **Two masters, a few cents apart.** With a second master oscillator and
  its own divider, every key has two tones detuned by the same ratio.
  Their beat rate is that ratio times the note's frequency, so it doubles
  with every octave: a low note swells slowly and a high one shimmers,
  across the whole keyboard at once and identically on every key, which
  no polyphonic instrument with a voice for each key does. A detune of 3
  cents beats at 0.45 Hz at middle C and 3.6 Hz three octaves up.
- **Vibrato and bend move everything.** They act on the masters, so every
  sounding note moves together and in exact proportion.
- **Squares, and saws from squares.** A flip-flop gives a square. A
  near-saw is built by adding a note's square to its upper octaves at
  halving levels, `sq(f) + sq(2f)/2 + sq(4f)/4 + sq(8f)/8`: a staircase
  of sixteen steps, a saw sampled sixteen times a cycle. Its low
  harmonics follow a saw's, drooping a little toward the eighth, and the
  steps add an edge around the fifteenth and seventeenth. The staircase,
  not a true saw, is the string sound's raw material.
- **Keying.** Each key gates its tone through its own simple contour and
  amplifier (and, in the richer instruments, its own simple filter),
  after which everything is summed into shared filters, the resonator
  bank (`EFFECTS_RESEARCH.md`, section 12.4) and the ensemble. Because
  the tone was already running, each note starts at whatever point of
  its cycle it is at: the attack differs every time, with a small click
  that the contour softens.

**As an algorithm.** One counter for each pitch class and master, 24 in
all, each counting the top octave's half-cycles; bit `k` of a counter is
the square `k` octaves down. The whole keyboard's tones are those 24
counters whatever the number of keys held, so polyphony costs only the
per-key gates. Band-limiting: every edge of every octave coincides with an
edge of its top-octave tone, so one event time serves all of a pitch
class's octaves, and the step residual (`QUALITY_RESEARCH.md`, section
1.6) is added to each octave's own signal only on the edges that octave
takes part in, the lower octaves on every second, fourth and eighth. The
total is under two corrections for each top-octave edge: at a top octave
of 4 to 8 kHz, about 24 times 12 kHz of events, six a sample at 48 kHz.
The top octave's squares have few harmonics under Nyquist, so its edges
want the better residuals of that section or the doubled rate.

The phase of a divided tone is a function of the master's phase alone, so
the instrument is the same in real time and in an export if the masters
start from the instrument's seed and count from the song's start.

Cost: 24 counters and their corrections, about 150 operations a sample
for the whole keyboard; a gate and contour for each held key, 5 to 10
each; a simple filter for each key where the instrument has one, 15 more.
Sixty keys held at once are under a thousand operations.

### 6.5 Paraphonic and polyphonic articulation

Between one voice and a voice for every key lie the shared-filter
instruments: several oscillators, each following its own key, through one
filter and one pair of contours.

- **What is shared decides the sound.** Notes through one nonlinear
  filter intermodulate: a chord into a driven ladder makes sum and
  difference tones and a single resonant peak that all the notes excite,
  thick and a little rough. The same chord through a filter for each
  note is clean and each note's resonance tracks its own pitch. Neither
  is an approximation of the other.
- **When the shared contours start.** Single trigger: they start only
  when a key goes down with none held, so a legato line swells once and
  later notes join an envelope already open. Multiple trigger: every new
  key restarts them (from where they are, never from zero), so every
  note has an attack but held notes are struck again with it. Both are
  wanted; it is a shown choice.
- **When they end.** The shared release begins when the last key is let
  go. A note released while others are held needs its own small gate
  before the filter, or it stops dead: a short per-key release (5 to 50
  ms) is the organ-like keying of 6.4 and is all a paraphonic instrument
  needs per key.
- **Key tracking of a shared filter** has no single key to follow: the
  lowest, the highest or the last key, a choice with a clear musical
  result (the lowest keeps the bass full; the highest keeps the top
  open).
- **Cost.** Paraphonic: the oscillators for each key and one filter. Per
  voice: everything for each key. With an oversampled Newton ladder
  (`LADDER.md`) the filter is nine tenths of a voice, so eight notes
  paraphonic cost about a fifth of eight notes polyphonic.

## 7. Choirs and Formant Voices

### 7.1 Formants

The vocal tract shapes a glottal source with resonances (formants). Peterson and Barney ("Control methods used in a
study of the vowels", JASA 1952) give average adult male formants, for example:

| Vowel | F1 | F2 | F3 |
| --- | --- | --- | --- |
| /i/ (beet) | 270 | 2290 | 3010 |
| /ɛ/ (bet) | 530 | 1840 | 2480 |
| /a/ (father) | 730 | 1090 | 2440 |
| /ɔ/ (bought) | 570 | 840 | 2410 |
| /u/ (boot) | 300 | 870 | 2240 |

Women's and children's formants are about 15 to 25 % higher. Bandwidths of about 60 to 120 Hz for F1 to F3. Sung vowels
shift toward an "ah" with a singer's formant (a cluster near 2.5 to 3 kHz) in trained voices.

### 7.2 Synthesis forms

- **Parallel band-pass bank**: the source through three to five band-passes at the formants, summed with their levels.
  Robust under modulation; each band an SVF (`QUALITY_RESEARCH.md`, 3.2).
- **Cascade**: formant resonators in series (Klatt, "Software for a cascade/parallel formant synthesizer", JASA 1980),
  which gives correct relative levels automatically for vowels.
- **FOF** (Rodet, the CHANT project, 1984): each glottal period triggers a grain per formant, a decaying sinusoid at the
  formant's frequency; elegant for singing, costlier with many grains.
- **Source.** A band-limited saw or pulse, or a glottal pulse model (Rosenberg's polynomial pulse, or the
  Liljencrants-Fant model) whose spectrum falls at about 12 dB an octave; a little aspiration noise; vibrato of 5 to 6
  Hz and a few tens of cents, with jitter.
- **Choir.** Several voices (4 to 8) each detuned a few cents with its own vibrato rate and phase and slight formant
  variation, through a chorus; or one voice through an ensemble effect.
- **Open:** Vital's formant filter (`mtytel/vital`, `src/synthesis/filters/formant_filter.cpp`, GPL-3.0) morphs
  between vowel sets; `plaits/dsp/speech/naive_speech_synth.h` (MIT) is a compact formant speech voice.

Cost: three to five SVFs and a source, 40 to 60 operations a voice.

### 7.3 From the Faust libraries: formants as filters, and the glottal pulse from one control

- **FOF as a filter** (Faust's `pm.fof` and `pm.fofCycle`, physmodels.lib, LGPL; after Olsen, SMC 2016). A formant's
  grain stream is made without grains: an impulse at each glottal period drives two real one-poles in cascade,
  `exp(-pi sw / fs)` for the rise (the skirt width) and `exp(-pi bw / fs)` for the decay (the bandwidth), which give
  the grain's envelope; it multiplies a sine at the formant's frequency, reset by each impulse. About 10 operations a
  formant, 50 a voice of five, against 200 to 250 for grains (`SYNTHESIS_KINDS_RESEARCH.md`, 3.3). Where grains
  overlap (a narrow formant under a high note), one sine reset by every impulse cuts the earlier grains' phase and
  buzzes; `fofCycle` keeps two or three filters in turn, each holding its own sine, which a voice needs.
- **The singing-voice rules** (physmodels.lib, the same license): F1 rises to the fundamental when the note is above
  it; for every voice but the countertenor, F2 over 1300 Hz falls by `(f0 - 200)(F2 - 1300) / 1050` once `f0` reaches
  200 Hz, never under `30 + 2 f0`; the upper formants' gains rise as the note falls, a man's by
  `3 + 1.1 (400 - f0) / 300`, a woman's by `0.8 + 1.05 (1000 - f0) / 1250`; and the skirt width is the bandwidth
  times a factor moving with pitch between a smallest and a largest for each vowel and voice. For SYN-36's Choir,
  whose Voice choice matches the tables' five voices, and SYN-113's vowels.
- **The LF glottal pulse from one control, Rd** (Faust's `pinktrombone.lib`, MIT). From Fant's single shape
  parameter Rd, 0.5 pressed to 2.7 breathy: `Ra = -0.01 + 0.048 Rd`, `Rk = 0.224 + 0.118 Rd`,
  `Rg = (Rk / 4)(0.5 + 1.2 Rk) / (0.11 Rd - Ra (0.5 + 1.2 Rk))`; then `Tp = 1 / (2 Rg)`, `Te = Tp (1 + Rk)`,
  `epsilon = 1 / Ra`, and `alpha` solved once a period so that the pulse sums to zero. The open phase is
  `E0 e^(alpha t) sin(pi t / Tp)`, the return phase an exponential from `Te`. 7.2 names the LF model without a
  parameterization; one gauge from breathy to pressed is a musical control a saw cannot give. The wave is continuous
  with slope corners at `Te` and at the period's start, so a polyBLAMP at each keeps SY2. About two exponentials and
  a sine a sample. For SYN-36's Source, SYN-37's Buzz and SYN-113's Breath.

## 8. Linear-Predictive Speech: the Talking-Toy Voice

### 8.1 Principle

The late-1970s talking toys used linear predictive coding: speech stored as frames of a tenth-order all-pole filter's
reflection coefficients, an energy and a pitch, played 40 frames a second (25 ms each) at an 8 kHz rate. A voiced frame
excites the filter with a periodic pulse at its pitch; an unvoiced frame (pitch zero) with noise. The coefficients are
quantized coarsely (energy about 4 bits, pitch about 6, the first two reflection coefficients 5 bits each, the next
five 4 bits and the last three 3 bits), which, with the 8 kHz rate and the lattice's fixed-point arithmetic, gives the
voice its buzzy, robotic character.

### 8.2 The lattice filter

A tenth-order all-pole lattice runs from the excitation `e10` down: `e_{i-1} = e_i - k_i s_{i-1}`, then the states
update upward `s_i = s_{i-1} + k_i e_{i-1}`, with `s_0 = e_0` the output. It is stable whenever every `|k_i| < 1`, so
interpolating reflection coefficients between frames is always safe, which is why the format used them.

### 8.3 The open implementations read for this chapter

`pichenettes/eurorack`, `plaits/dsp/speech/lpc_speech_synth.cc` (MIT): a ten-coefficient lattice at an internal 8 kHz;
the voiced excitation is a short tabulated pulse (signed 8-bit, read 32 entries a sample) restarted at each period with
a BLEP correction where the restart falls between samples; unvoiced noise is a random sign times the noise energy; the
excitation is scaled by 1.5 and the output clamped to ±2. Frames are blended linearly when interpolation is on, with
coefficients stored as integers and divided by their scales (32768 for k1 and k2, 128 for the rest). Pitch is
`(base + deviation * prosody) * shift`, clamped at the internal Nyquist. Talkie (`ArminJo/Talkie`, GPL-3.0) is a
library that plays the toy chips' original bitstreams with their coefficient tables.

### 8.4 Frames from formant targets

Frames need not come from recorded speech. From formant targets (frequencies F and bandwidths B for each of five
formants), each formant gives a pole pair at radius `r = exp(-π B / fs)` and angle `θ = 2π F / fs`; multiplying the
five second-order factors gives the tenth-order polynomial; the step-down (backward Levinson) recursion turns it into
reflection coefficients. Quantizing those to the toy's bit widths reproduces its character; consonants are short
unvoiced or mixed frames with high-frequency targets (an "s" is noise with energy above 4 kHz, which at 8 kHz must be
folded to the top of the band).

### 8.5 Cost

A ten-stage lattice at 8 kHz is about 20 operations a sample of the internal rate; resampling to the output rate
(a polyphase filter or simple linear interpolation for lo-fi) dominates. Under 20 operations a voice a sample in all.

## 9. Physical Models

### 9.1 Plucked strings: Karplus-Strong

Karplus and Strong ("Digital synthesis of plucked-string and drum timbres", CMJ 1983): a delay line of length N filled
with noise, its output averaged with the previous sample and fed back; the averaging low-pass makes high partials
decay first, as a string's do. Jaffe and Smith ("Extensions of the Karplus-Strong plucked-string algorithm", CMJ 1983)
add:

- **tuning** by a first-order all-pass for the fractional part of the delay;
- **decay stretching** for low notes (a weighted average with weight away from one half);
- **pick position** by a comb on the excitation (`1 - z^-βN`, β the relative pluck point);
- **dynamic level** by a low-pass on the excitation (soft plucks duller);
- **stiffness** by all-pass dispersion in the loop (the slightly stretched partials of steel strings and pianos).

Commuted synthesis (Smith, 1993; Karjalainen, Välimäki and Jánosy, 1993) folds the instrument body's impulse response
into the excitation, so a short recorded or synthesized body response replaces the noise burst. `plaits/dsp/
physical_modelling/string.h` (MIT) adds dispersion, a damping filter and an optional curved-bridge nonlinearity (the
sitar-like buzz) to the loop. Karplus and Strong's drum variant flips the sign of each recirculated sample at random
with probability one half: a noisy, pitched drum. Cost: under 10 operations a voice a sample.

### 9.2 Modal synthesis: struck bars, membranes, bells

A struck object rings at its modes, each a damped sinusoid; a bank of two-pole resonators (or SVF band-passes) at the
mode frequencies, excited by a short mallet pulse, reproduces it. Mode ratios:

| Object | Mode ratios to the fundamental |
| --- | --- |
| Free-free bar (glockenspiel) | 1, 2.756, 5.404, 8.933 |
| Tuned marimba bar | about 1, 4, 10 (undercut to tune the overtones) |
| Circular membrane | 1, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156 |
| Church bell (by name) | hum 0.5, prime 1, tierce 1.2, quint 1.5, nominal 2, then higher |

Higher modes decay faster. The strike position weights each mode by its shape at that point (a cosine for a string or
bar), and the mallet's hardness is the excitation's width: a raised-cosine pulse of 0.5 to 5 ms, narrower being
brighter. `pichenettes/eurorack`, `rings/dsp/resonator.cc` (MIT, read for this chapter): up to 64 SVF band-pass modes,
partial frequencies stretched by a "stiffness" increment that itself decays from mode to mode (so a negative
stiffness gives compressed, bell-like spacing and a positive one stretched, piano-like), a Q that falls mode by mode by
a loss factor set by brightness and structure, and a cosine amplitude per mode from the strike position. Cost: about 5
operations a mode; 32 modes about 160 a voice, or rendered once per hit for drums.

### 9.3 Bowed strings

A digital waveguide (two delay lines either side of the bow point, reflecting at the bridge and nut) with the bow as a
nonlinear friction junction: the string's velocity at the bow relative to the bow's velocity determines the friction
force through a hyperbolic or exponential curve, giving the stick-slip motion (Smith, "Physical Audio Signal
Processing", online book, CCRMA). Bow pressure and velocity set whether the note speaks, squeaks or crunches. STK's
`Bowed` (`thestk/stk`, MIT-style) and `elements/dsp/` of `pichenettes/eurorack` (MIT, its exciter's bow mode) realize it.
Cost: 20 to 40 operations a voice.

### 9.4 Blown pipes

A flute: a jet delay (the air jet crossing the embouchure), a cubic nonlinearity `x - x³` at the jet, a bore delay
line with a low-pass reflection, breath noise modulated by pressure; overblowing jumps registers. A clarinet: a reed
table (a clipped linear reflection coefficient against pressure difference) at the mouthpiece of a cylindrical bore,
giving odd harmonics. STK's `Flute` and `Clarinet` (MIT-style), and the blow mode of `pichenettes/eurorack`,
`elements/dsp/exciter.h` (MIT). Cost: 20 to 30 operations a voice.

### 9.5 The piano

The hardest common instrument. Its sound comes from: inharmonic partials `f_n = n f0 sqrt(1 + B n²)` with an
inharmonicity coefficient B of about 1e-4 in the mid range, larger in the bass and top; two or three strings per note
detuned by a cent or so, giving beating and a two-stage decay (prompt and aftersound) as the strings couple at the
bridge; a felt hammer whose contact time shortens and stiffness rises with velocity, so loud notes are brighter (a
nonlinear spring force `F = K x^p`, p about 2.5, after Stulov and others); the soundboard's response; sympathetic
resonance with the dampers up. Approaches: additive or modal banks per note with inharmonic partials and velocity-
dependent spectra (moderate cost, controllable); waveguides with dispersion all-passes and a commuted soundboard
(Bank, Välimäki and colleagues, 2000s, "Physics-based sound synthesis of the piano"); the Faust physical modeling
library includes a commuted piano model (license noted per function). Cost: 40 to 200 operations a voice.

### 9.6 From the Faust libraries: measured mode tables and a mallet that bounces

- **Mode tables of modeled bars and bells** (Faust's marimba bar and bell models, physmodels.lib, LGPL, made from 3D
  models by finite elements). Up to 50 modes each: their frequencies, their gains at five to seven strike places, and
  the near pairs of a real casting, such as 259.4 and 261.9 Hz, that make a bell beat. 9.2 has four ratios for a free
  bar and named bell partials; the tables add real gains by where the bar is struck and real splitting. Faust's own
  decay law, `t60 (1 - f / fmax * ratio)^slope`, gives the top mode no decay at all and, for a ratio over 1, a
  negative number to a fractional power, which is not a number; a decay law of llamatron's own replaces it. For
  SYN-62's marimba and bells, SYN-21's mallets, bars and bowls, and SYN-113's metal shapes.
- **A mallet as a mass on a stiff spring** (Faust's `fd.hammer`, fds.lib, LGPL; after Bilbao, *Numerical Sound
  Synthesis*). A damped mass presses on the resonator with a force `kH (compression)^alpha`, only while touching it:
  a harder strike compresses more and leaves sooner, so its contact is shorter and brighter, which gives every struck
  drum velocity-to-brightness from one law, where 9.2 shapes the mallet as a raised cosine of fixed width. Faust's
  form is explicit, with a sample's delay in the contact, and can run away for a stiff `kH`; Bilbao's
  energy-conserving scheme is the one to use. About 10 operations a sample during the few milliseconds of contact.
  For SYN-21's struck drums, SYN-117's resonator kick and SYN-62.

## 10. Chip Voices

### 10.1 The 1983 home console's audio

Two pulse channels (duty 12.5, 25, 50 or 75 %, from an 11-bit period timer and an 8-step sequencer), a triangle of 32
four-bit steps (a staircase, never quite a triangle, with its own aliasing and a gentle "buzz"), a noise channel from a
15-bit linear feedback shift register (feedback from bits 0 and 1 for long noise, bits 0 and 6 for the short, tonal
"metallic" loop), and a sample channel. Each channel's frequency is a timer of the CPU clock, so pitches are quantized
and notes slightly out of tune in a characteristic way. Shay Green's Blip_Buffer and Nes_Snd_Emu, in Game_Music_Emu
(LGPL-2.1-or-later), synthesize such channels by **band-limited step synthesis**: every change of the chip's output
level is added to the output buffer as a band-limited step from a table, so the square waves and staircases are free
of aliasing that the chip would not have made, at a cost per transition rather than per sample.

### 10.2 The 1982 home computer's sound chip

Three voices, each a 24-bit phase accumulator whose top bits make the saw directly and the triangle by folding, a pulse
by comparison with a 12-bit width, noise from a 23-bit shift register (feedback from bits 17 and 22) clocked by the
accumulator's bit 19; combined waveforms (two selected at once) come out as a bitwise AND with analog loading effects,
best reproduced from measured tables. Ring modulation replaces the triangle's fold bit with the other voice's top bit;
sync resets the accumulator. The ADSR uses a rate counter with a piecewise-exponential decay approximation and a
well-known delay bug when a rate changes. Its multimode 12 dB filter is analog and nonlinear, its cutoff curve and
distortion different between the chip's two main revisions. reSID and reSIDfp (GPL-2.0-or-later) are the reference
open emulations: exact waveform generation, measured combined-waveform tables, the ADSR's counters, and a nonlinear
model of each revision's filter.

### 10.3 The handheld console's audio

Two pulse channels (with a sweep on the first), a wave channel playing 32 four-bit samples from wave memory, and a noise
channel from a 15-bit or 7-bit shift register; volume envelopes of 16 steps. The open Game_Music_Emu (LGPL-2.1-or-
later) includes an emulation of this unit with the same band-limited step synthesis.

### 10.4 Cost

A chip voice is a counter or a phase and a table: a few operations, plus the band-limited step cost per transition
(about 16 to 32 adds), which grows with pitch. Chip "arpeggios" (cycling through chord notes at 50 or 60 Hz) are a frame
counter.

## 11. Bytebeat

A one-line integer formula of a counter `t` (incremented at 8 kHz, or at a rate scaled to give a pitch), its low 8 bits
the output: `t * ((t >> 12 | t >> 8) & 63 & t >> 4)` and the like. Bit operations, shifts and multiplications produce
rhythmic, self-similar, harsh music; no anti-aliasing is wanted. Implementation: an interpreter for a small expression
language compiled when the instrument is built (a stack machine or a tree of closures with no allocation when run),
evaluated once per internal sample, held or interpolated to the output rate. Cost: a few to tens of integer operations a
sample. Hazard: division and modulo by zero must be defined (as zero), and shifts must be masked to the integer width.

## 12. Noise and Glitch Voices

- **Telephone tones.** DTMF: each key two sines, a low group (697, 770, 852, 941 Hz) and a high group (1209, 1336,
  1477, 1633 Hz); dial tone 350 and 440 Hz; ring-back 440 and 480 Hz with a cadence; busy 480 and 620 Hz.
- **Modem handshake.** A sequence of answer tones (a 2100 Hz tone with phase reversals), frequency-shift keyed carriers
  (pairs such as 1070/1270 Hz and 2025/2225 Hz for the early low-speed standard), then bursts of noise-like
  wide-band phase-modulated training signals; synthesized as tones and filtered noise switched by a timeline.
- **Bit-crushed and shift-register noise.** Shift registers of various lengths and tap sets give noises from hiss to
  pitched buzz; clocking them at note pitch makes them tonal.
- **Spread oscillator banks.** Many oscillators whose frequencies spread from a detuned unison through harmonic ratios
  to inharmonic "metal" ratios by one control, a cheap way to move from thick to clangorous.

## 13. Drum Machines

The analog drum circuits are in `QUALITY_RESEARCH.md`, section 9. Engine-level points:

- **The 1980 analog machine.** Bridged-T bass drum with long decays, two-resonator snare with noise, six-square metal
  for hats and cymbal, cowbell of two squares, clap of retriggered noise, toms and congas as resonators, rim shot, claves
  and maracas (a very short high resonator, and gated high-passed noise). `pichenettes/eurorack`, `plaits/dsp/drums/`
  (MIT) realizes the bass drum, snare and hats.
- **The 1983 analog-and-sample machine.** A punchier bass drum (an oscillator with a fast pitch drop and a waveshaper
  rounding a triangle toward a sine, plus a click and noise), a noisier snare (two oscillators with pitch drop and more,
  longer noise with a "snappy" level), toms with noise; its hats and cymbals were 6-bit samples on the original, so a
  synthesized version uses the six-square metal with a brighter band-pass, or filtered noise with metallic resonances.
- **Accent.** Both machines have a global accent that raises level and brightness of accented steps; in a model,
  velocity or an accent flag scales excitation and opens the tone filters.
- **Rendering.** A hit can be synthesized in full when its note arrives, on another thread, and cached for replay; the
  callback then mixes stored samples. Seeding each hit's noise from its identity keeps renders bit-identical. A drum
  played as a live voice is in `QUALITY_RESEARCH.md`, section 9.9; the sections below assume it.

### 13.1 Drums by frequency modulation

An FM drum is two or three operators and three fast contours: of level,
of pitch and of index. What separates a good one from a bleep:

- **The pitch contour in closed form.** A drum's pitch falls from a start
  to a rest frequency exponentially: `f(t) = f1 + (f0 - f1) e^(-t/tp)`.
  Its phase is the integral, also in closed form,

  ```
  phase(t) = 2 pi ( f1 t + (f0 - f1) tp (1 - e^(-t/tp)) )
  ```

  so the oscillator can be evaluated from the time since the hit instead
  of accumulated: the same at every chunk size, and exact at the fastest
  sweeps, where an accumulator stepped at a control rate smears the
  first millisecond, which is the click. A bass drum's sweep of two to
  four octaves with `tp` of 5 to 30 ms is the range that matters.
- **The index contour is the stick.** A burst of index decaying in 2 to
  20 ms puts the energy of the first instant into sidebands and lets the
  tone settle to a sine: the contact. Its ratio decides the material:
  whole ratios (1:1, 1:2) sound like skin, ratios near 1.4, 2.3 and 3.5
  like wood and metal, a noise modulator like a brush.
- **Recipes.**

  | Drum | Carrier | Modulator ratio and index | Contours |
  | --- | --- | --- | --- |
  | Kick | 40 to 60 Hz at rest, from 3 to 4 times that | 1:1, index 2 falling in 10 ms | level 150 to 600 ms |
  | Snare | 170 to 220 Hz, a small fall | 1:1.48, index 3 falling in 30 ms, plus noise through a band-pass at 2 to 6 kHz | tone 100 ms, noise 150 to 250 ms |
  | Tom | 80 to 250 Hz, falling a fifth | 1:1, index 1.5 falling in 15 ms | level 200 to 500 ms |
  | Closed hat | 4 to 7 kHz | 1:1.4 and a second modulator at 1:3.1, index 4 to 8 | level 30 to 60 ms |
  | Cymbal | two carriers, 3 and 4.7 kHz | each modulated at 1:1.3 to 1:1.7, index 5 to 10, the indices falling slowly | level 1 to 3 s, the top fading first |
  | Clap | noise through a band-pass at 1 to 1.5 kHz, ring modulated by a 1 kHz carrier for body | none | three bursts 10 ms apart, then a 150 ms tail |
  | Cowbell | 540 and 800 Hz, squares or carriers with index 1.5 | each 1:1 | a 10 ms burst, then 100 to 300 ms |

- **High-index metal aliases.** A hat's carrier at 6 kHz with index 8 and
  a modulator at 8.4 kHz has sidebands to 80 kHz. Folded back they are
  noise-like, which is why cheap FM hats pass, but they move against the
  pitch when tuned and sound brittle. The metal voices run at four times
  the rate (section 1.8), which contains the sidebands to 96 kHz, and are
  decimated once for the instrument.
- **Level against pitch.** A sine at 45 Hz and one at 180 Hz at the same
  peak differ greatly in loudness; each drum is matched as
  `QUALITY_RESEARCH.md`, section 9.8, says, and the match holds across
  the drum's declared range by a short curve of gain against tuning.

### 13.2 Drums from the plucked-string loop

Karplus and Strong's drum is their string with one change: each
recirculated sample keeps its sign with a probability `b` and takes the
opposite sign otherwise:

```
y[n] = +(y[n-p] + y[n-p-1]) / 2     with probability b
     = -(y[n-p] + y[n-p-1]) / 2     otherwise
```

| b | Result |
| --- | --- |
| 1 | the plucked string, pitch `fs / (p + 1/2)` |
| 0.5 | a drum: no pitch at all, a noise burst whose length and color are set by `p` |
| 0 | a hollow, reedy pluck an octave lower with odd harmonics only (period `2p + 1`) |
| between | a string that decays into noise (near 1), or a drum with a ghost of pitch (near 0.5) |

- At `b` of one half the loop need not be filled with noise: a constant
  fill gives the same drum, since the random signs make the noise. So the
  fill is a tone control: a ramp, a pulse, a burst of the instrument's
  own oscillator.
- The decay follows from the averaging: harmonic `k` of a loop of length
  `p` falls with a time constant near `2 p^3 / (pi^2 k^2 fs)` seconds. It
  grows as the cube of the length, so a drum's `p` of 150 to 1000 samples
  spans a short snare to a long, boomy bass, and "decay stretch", copying
  a sample unaveraged with probability `1 - 1/S`, lengthens it `S`-fold.
- The random signs come from the voice's seeded generator, one draw a
  sample, so a hit repeats exactly in a render and differs from the next.
- **Tuning.** A loop of a whole number of samples plays only the
  pitches `fs / (p + 1/2)`. Rounding the wanted period to the nearest
  `p` is wrong by up to half a sample, `1200 log2(1 + 1 / (2 P))` cents
  for a period of `P` samples: 4.5 cents at 250 Hz, 18 at 1 kHz and 71
  at 4 kHz, at 48 kHz, and different for every note, so a tuned drum is
  out of tune with itself across the keyboard. The averager's own delay
  must be counted too: weighted `a` and `1 - a` in place of two halves,
  it delays low frequencies by `1 - a` of a sample, so a brighter
  setting is also a sharper one. The loop is made exact by a
  first-order all-pass for the fraction (`SYNTHESIS_KINDS_RESEARCH.md`,
  section 1.3), or by a four-point fractional read (`DELAYS.md`), set to
  the wanted period less the loop filter's delay.
- **A pitch that moves** while the loop sounds, a drop at the strike,
  is a read point that glides (`DELAYS.md`, "Changing a Delay Time"),
  never the loop's contents stretched to a new length: each stretch by
  straight lines is a low-pass, and a sweep made of many of them dulls
  the drum by an amount that depends on how often the length was
  changed.
- **The loop has a rate of its own.** Its loss is so much a pass and its
  signs one draw a sample, so the decay above goes as `p^3 / fs`: the
  same drum at 44.1 and at 48 kHz is two different drums, and run at a
  multiple of the rate, as other rendered hits are (`QUALITY_RESEARCH.md`,
  section 9.10), it would ring many times longer. The loop is run at one
  fixed rate whatever the output's, and its output resampled once.
- **Beyond the 1983 forms**, each a filter in the same loop: a second,
  shorter loop in series (two pitches, a body under a head); a band-pass
  in place of the averager (a pitched, metallic shell); a soft clip on
  the loop (a buzz that calms as the sound decays); an all-pass
  dispersion chain (the bent partials of a metal bar; section 1.3 of
  `SYNTHESIS_KINDS_RESEARCH.md`); and for bars and bowls proper, a banded
  waveguide (section 1.6 there), one short loop through a band-pass for
  each mode.

**The mesh.** A two-dimensional mesh of delay junctions is a membrane or
a plate computed directly: each junction's value is half the sum of the
four waves arriving, and each wave leaving is that value less the wave
that arrived from the same side (Van Duyne and Smith, 1993). Waves travel
at `1 / sqrt(2)` of a junction a sample, so a square of `L` junctions a
side, fixed at its edge, has its lowest mode at `fs / (2L)`: 1500 Hz for
16 by 16 at 48 kHz, 187 Hz for 128 by 128. Hence the mesh's real
difficulty is not cost but pitch: a low drum needs a large mesh. Three
ways out, in order of merit:

- **Run the mesh slowly.** A drum has little above a few kilohertz. A
  mesh of 24 by 24 run at an eighth of the rate has its lowest mode at
  125 Hz, costs 576 junctions an eighth as often, about 400 operations
  for each output sample, and is raised to the output rate by the
  interpolators of `QUALITY_RESEARCH.md`, section 4.2. The mesh's rate,
  not its size, is then the tuning, changed by a fractional resampler.
- **A triangular mesh**, six neighbors a junction, spreads waves nearly
  alike in every direction, where the square mesh's speed differs by
  direction above a quarter of its rate, which mistunes the upper modes
  (Fontana and Rocchesso, "Signal-theoretic characterization of waveguide
  mesh geometries for models of two-dimensional wave propagation in
  elastic media", IEEE TSAP 2001). Seven operations a junction against
  five.
- **Losses and strike.** A one-pole low-pass at each edge junction makes
  the high modes die first; the strike is a raised bump added over a few
  junctions at the strike point, wider for a soft mallet; the output is
  read at one or two junctions, off any line of symmetry. A nonlinear
  tension (13.3) is one multiplication on the whole mesh's gain.

What the mesh gives that a bank of modes does not: a strike point and a
pickup point that move continuously and correctly, any outline (a square,
a circle, a notched plate), and hundreds of modes at no extra cost. A bank
of 16 modes is the better tuned drum; a mesh the better gong.

### 13.3 Drums from the physics of the object

Section 9.2 gives the modal bank. These are the facts of each object that
a bank, or a mesh, is tuned to.

**Membranes.** An ideal circular membrane's modes, by the number of nodal
diameters and circles, from the zeros of the Bessel functions:

| Mode | (0,1) | (1,1) | (2,1) | (0,2) | (3,1) | (1,2) | (4,1) | (2,2) | (0,3) | (5,1) | (3,2) | (6,1) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ratio | 1 | 1.593 | 2.136 | 2.295 | 2.653 | 2.917 | 3.155 | 3.500 | 3.598 | 3.647 | 4.059 | 4.132 |

- **Where it is struck** sets which sound. Mode `(m, n)` is driven in
  proportion to its shape at the strike point, `J_m(z r / a)`: a strike
  at the center drives only the modes without nodal diameters, 1, 2.295
  and 3.598, a dull thud that dies fast, since those modes push air and
  radiate their energy away; a strike halfway to the edge drives the
  `(1,1)`, `(2,1)` and `(3,1)` family, which rings.
- **Air tunes a real drum.** The air a head moves loads its low modes and
  lowers them, the lowest most. On a kettledrum the ringing family comes
  out near 1 : 1.5 : 2 : 2.5, a missing fundamental's harmonics, which is
  why it has a clear pitch (Rossing, "The physics of kettledrums",
  Scientific American, 1982; Fletcher and Rossing, *The Physics of
  Musical Instruments*). A Hand Drum or a Struck Tom wants its bank
  between the ideal table and that: a setting from "ideal" to "tuned".
- **Two heads.** A tom's or a bass drum's heads couple through the air
  between them: each mode becomes a pair a few percent apart, beating,
  and the lower head's tuning against the upper sets whether the pitch
  holds, falls or growls. Two detuned banks, or each mode doubled.
- **Pitch falls after a hard strike.** A strike stretches the head, which
  raises its tension and so every mode, and the pitch falls back as the
  motion dies: `f(t) = f0 sqrt(1 + k E(t))`, with `E` the energy of the
  motion (the smoothed sum of squares of the resonators' states) and `k`
  set so that the hardest strike starts 1 to 3 semitones sharp. It is the
  same fall the analog bass drum makes with a transistor
  (`QUALITY_RESEARCH.md`, section 9.6), here from its cause: louder hits
  fall further, and a second hit on a ringing head starts higher
  (Avanzini and Marogna, "A modular physically based approach to the
  sound synthesis of membrane percussion instruments", IEEE TASLP 2010).
  With the rotation resonators of that section every mode's frequency
  may move each sample.
- **Snares.** Wires lying on the lower head are thrown off it and fall
  back, striking it at random: noise that exists only while the head
  moves, in proportion to its motion, and that chatters at the end of
  the decay. Noise multiplied by the rectified, smoothed head signal,
  through a band-pass of 2 to 8 kHz, with a threshold below which the
  wires lie still: the snare then answers every ghost note in proportion
  and stops when the head does, which an independent noise contour never
  does.

**Bars.** A uniform bar free at both ends has modes at 1, 2.757, 5.404,
8.933, 13.344 and 18.638 times its lowest; clamped at one end (a tine, a
tongue), 1, 6.267, 17.547 and 34.386. Makers cut the underside to tune
the second mode: to 4 times the first on the large wooden and the metal
keyboards (the third then near 10), to 3 times on the small wooden one,
which gives it its hollow fifth. Loss is by material, and is the timbre:
the decay rate of mode `n` is close to `s0 + s1 f_n^2` (Chaigne and
Doutaut, "Numerical simulations of xylophones", JASA 1997), with `s1`
large for wood, whose upper modes are gone in tens of milliseconds, and
small for metal, which rings for seconds. A tuned tube under the bar
adds a resonance at the fundamental that makes it louder and, by drawing
its energy off as sound, shorter. Mallet hardness is the strike pulse's
width, 0.3 ms for hard plastic to 5 ms for soft yarn.

**Bowls and bells.** A bowl's modes are bending waves round its rim, with
ratios near 1 : 2.7 : 5.1 : 8 for the first four (they vary with the
bowl's wall), and each is a pair: a perfectly round bowl has two
identical patterns turned by half a node's width, and any unevenness
splits them by 0.1 to 2%. Struck, both ring and beat slowly, the swell
that makes a bowl sound alive; the strike's place round the rim sets the
pair's balance (Inácio, Henrique and Antunes, "The dynamics of Tibetan
singing bowls", Acta Acustica united with Acustica, 2006). As a bank:
every mode is two resonators a fraction of a hertz to a few hertz apart,
with weights `cos` and `sin` of the mode number times the strike angle.
Rubbed, a bowl is the banded waveguide with a bow.

**Shakers.** Cook's particle model ("Physically informed sonic modeling
(PhISEM): synthesis of percussive sounds", Computer Music Journal, 1997)
replaces the beans with their statistics. Each sample:

```
energy = energy * system_decay                # the shake dying away
if random() < collision_chance: level = level + gain * energy
level  = level * sound_decay                  # each collision's click fading
out    = resonators( level * noise() )
```

For a maraca in the Synthesis ToolKit's `Shakers` (`thestk/stk`,
MIT-style): 25 beans, a system decay of 0.999 and a sound decay of 0.95 a
sample, which at the model's original rate of 22.05 kHz are time
constants of 45 ms and 0.9 ms, and one resonance at 3200 Hz with a pole
radius of 0.96. A model keeps the time constants, not the factors, so
that it sounds the same at any rate. More objects and several resonances make
sleigh bells and tambourines; a slow energy decay and few objects, coins
or a rainstick. The collisions are a seeded random stream, so a shake is
never twice the same within a pattern and always the same in a render.

**Cymbals and gongs.** A thin plate struck hard does not ring at fixed
modes: its bending stretches it, the modes exchange energy, and over the
first 50 to 300 ms energy climbs from the low modes the stick excited
into a dense wash of high ones, the bloom, before all of it decays
(Chaigne, Touzé and Thomas, "Nonlinear vibrations and chaos in gongs and
cymbals", Acoustical Science and Technology, 2005; Ducceschi and Touzé,
"Modal approach for nonlinear vibrations of damped impacted plates",
Journal of Sound and Vibration, 2015; Bilbao, *Numerical Sound
Synthesis*, 2009, for the plate equations and their stable schemes). The
full equations couple every mode to every other and are beyond a voice.
A reduced form that keeps the behavior treats the spectrum as bands, each
with an energy that leaks upward at a rate growing with its own level:

```
dE_b/dt = -E_b / T_b  +  c E_(b-1)^(3/2)  -  c E_b^(3/2)       b = 1 .. B, low to high
```

and plays each band as a dense set of modes, or as noise through a
band-pass, at amplitude `sqrt(E_b)`. A soft strike puts little energy in,
the transfer term is negligible and the plate rings at its low modes like
a bell; a hard strike blooms, sooner and brighter the harder it is. The
exponent is the cubic stiffness of a stretched plate; `c` and the band
decays `T_b` are set by ear. This reduction is this chapter's own, to be
judged by listening against recordings of the published models; six to
ten bands of 8 to 16 modes each cost 300 to 800 operations a sample.

### 13.4 The range each drum declares

A model is true over a range of tunings and wrong outside it, each for a
reason that can be stated, which is what a declared range should be:

| Kind | Lower bound, and why | Upper bound, and why |
| --- | --- | --- |
| Resonator drums (bass drum, toms, rim) | about 25 Hz: under it the ring is felt, not heard, and the output's high-pass removes it | where the trigger pulse is no longer short beside the period (`QUALITY_RESEARCH.md`, 9.6), 1 to 2 kHz |
| Six-square metal | where the squares' fundamentals enter the band-pass and it turns to a chord, an octave under nominal | where the highest square's third harmonic passes Nyquist at the running rate, an octave or so above |
| FM drums | as the resonator drums | where the sideband limit of 1.8 begins to act |
| Loop drums | the delay line's length; a loop of 4096 at 48 kHz is 12 Hz | a loop of 8 to 10 samples, where tuning steps are coarse without a fractional delay |
| Modal banks | the lowest mode at about 25 Hz | the mode count: modes above Nyquist are dropped, so a high tuning thins to a few partials; two octaves above nominal |
| Mesh | the mesh's size at its slowest rate | the mesh run at the full rate |

Within its range a drum tracks the key exactly; at the edge it holds the
edge's pitch, which is audible and honest, where transposing a model
past its range silently is neither.

### 13.5 From the Faust libraries: the bloom of cymbals and gongs from a passive nonlinear all-pass

Faust's `fi.apnl` (filters.lib, STK-4.3; after Pierce and Van Duyne, "A passive nonlinear digital filter design
which facilitates physics-based sound synthesis of highly nonlinear musical instruments", JASA 101(2), 1997) is a
first-order all-pass written as a rotation, `v = c x - s v'`, `y = s x + c v'`, whose coefficient switches between two
values with the sign of its state. Each half is lossless, so it can never add energy whatever it is fed; the switching
couples modes and moves energy from low frequencies to high. A few of them in a waveguide or a small delay network
make a hard hit spread upward over its first moments and a soft hit ring plainly: the bloom of a cymbal or a gong.
13.3 proposes a band-energy cascade of its own for this, 300 to 800 operations a sample; four to eight switching
all-passes cost under 50 beside the network, and meet SY5 by construction. The switching rectifies a little energy into
a constant offset, which must stay in the loop and be taken out at the outputs by a high-pass near 5 Hz; a high-pass
inside the loop would drain the ring at a rate set by the switching, not by the decay. Its amount can follow the
strike's velocity. For SYN-21's metal drums, SYN-102's crash and SYN-31's metal resonances.

## 14. Drones

Held tones that move slowly: several oscillators at just-intonation intervals (octaves, fifths, a natural seventh),
each with its own very slow drift and beating (detunes of 0.05 to 0.5 Hz, so beats arrive every few seconds); slowly
moving filters or comb resonators (a comb whose delay drifts sweeps a harmonic series through the drone); amplitude
"breathing" from very slow random LFOs; chaotic modulators (`MODULATORS_RESEARCH.md`) driving the slow parameters so
that the motion never repeats. Cost depends on the oscillator count; four to eight oscillators and two filters, about
50 to 100 operations.

### 14.1 Oscillators that pull on each other

What makes a hardware drone instrument more than a chord of detuned
oscillators is that its oscillators are not independent: they share a
supply, sit on one board, and are often wired to modulate each other. An
oscillator nudged by a signal near its own frequency is pulled toward
it. Adler's equation ("A study of locking phenomena in oscillators",
Proceedings of the IRE, 1946) gives the phase difference `psi` between an
oscillator and the signal pulling it, for a natural difference of
frequency `dw` and a coupling whose strength is the locking range `wL`:

```
d psi / dt = dw - wL sin(psi)
```

- **Inside the range**, `abs(dw) < wL`, the two lock: one pitch, a fixed
  phase offset `asin(dw / wL)`, and a timbre (the sum of the two waves at
  that offset) that changes as either is detuned, without any beating.
  Turning a tuning knob then sweeps the tone, not the pitch, until the
  lock breaks.
- **Outside it** they beat, but not evenly: the beat frequency is
  `sqrt(dw^2 - wL^2)`, slower than the plain difference, and within each
  beat the phase lingers near the locked position and then slips round
  quickly. The swell is long and the turn-over sudden: a slow breath
  with a catch in it, where two free oscillators give an even throb.
- **Near the edge** of the range, drift (`QUALITY_RESEARCH.md`, section
  2) carries the pair in and out of lock over minutes: the instrument
  changes state by itself, which is the liveliness players describe.

In a model the coupling is one line an oscillator: its phase increment
gains `k sin(2 pi (p_other - p_self))` for each neighbor, the Kuramoto
form of `MODULATORS_RESEARCH.md`, section 7, at audio rate; `k` is the
locking range in cycles a sample. With several oscillators the couplings
form a ring or a full mesh, and near-harmonic ratios lock too (an
oscillator near twice another's frequency locks to its second harmonic if
the pulling wave has one), so a cluster tuned by ear snaps into just
intervals and out again. Coupling through a shared supply is amplitude,
not phase: each oscillator's level and pitch sag by a fraction of the
summed output's envelope, a slow common breathing.

Slow modulators made the same way, each LFO's rate moved a little by its
neighbors' outputs, never settle into a repeating pattern and never run
away, since each stays an oscillator: cheaper and tamer than the chaotic
systems, and closer to how such instruments are built.

A hardware drone's oscillators never stop; a note, where there is one,
opens a window onto motion already under way. For a model that sounds
only through its Amp, that suggests oscillators and couplings whose
state is a function of the song's time, started from the seed at the
song's start as the slow circuits of the modulators chapter are, so that
real-time playing and an export agree. The alternative, every note
drawing fresh phases as other engines do (SY10), makes each note a new
drone that has to find its state again. Which of the two a drone engine
does is a decision for its design.

Cost: one sine a neighbor an oscillator a sample; six oscillators in a
ring, about 40 operations on top of the oscillators themselves.

## 15. Risers, Falls and Impacts

A transition sound is a gesture with a destination: it must arrive, at a
known moment, at its peak. The synthesis is simple; the craft is in the
curves and in landing them.

### 15.1 Curves that land

Every moving quantity is a function of the gesture's position `u` from 0
to 1, never of time directly:

```
linear:        c(u) = u
exponential:   c(u) = (e^(k u) - 1) / (e^k - 1)       k from -6 to 6; positive is late and steep
power:         c(u) = u^g                              g > 1 holds back, then rushes
S:             c(u) = u^2 (3 - 2u)                     eases out of rest and into the target
```

and `u` is the song's position, in beats, since the gesture began,
divided by its length in beats. Counted in beats, a riser of four bars
ends on the bar line whatever the tempo does on the way, including a
tempo ramp; counted in seconds it would not. A length given in seconds is
converted once, at the start, through the tempo map. The same holds for
every rate inside the gesture (a tremolo that speeds up, a roll): each is
a function of `u`.

A rise that waits for a release has no known end, so no curve can land.
It approaches without arriving, `c = 1 - e^(-t/tau)`, or climbs for ever
(15.3), and the release starts the impact from wherever it stands.

### 15.2 The materials

- **A swept tone.** For a frequency rising exponentially from `f0` to
  `f1` over `T` seconds, `f = f0 r^(t/T)` with `r = f1 / f0`, the phase
  is in closed form,

  ```
  phase(t) = 2 pi f0 T ( r^(t/T) - 1 ) / ln r
  ```

  so the tone is evaluated from the position and is the same at any
  chunk size. Under a changing tempo `T` is not constant and the phase is
  accumulated instead, from the curve's frequency each sample. Saws and
  pulses on the same sweep use the step residual with the increment of
  the moment.
- **Swept noise.** White noise through a state-variable filter whose
  cutoff follows the curve over five to eight octaves and whose
  resonance rises toward the end: low-pass opening for a swell, band-pass
  for a whistle, high-pass closing for a fall. A second filter an octave
  or a fifth above, moving with it, makes the hollow, vowel-like whoosh.
- **A comb in motion.** The same noise, or the whole mix, through a short
  delay with feedback whose time falls along the curve: a pitch that
  rises out of the noise as the comb's teeth climb, the jet.
- **Acceleration.** A gate or a retriggered burst whose rate doubles
  every bar or every beat: `rate(u) = r0 2^(n u)` for `n` doublings. The
  events fall where the integral of the rate crosses whole numbers, `N(u)
  = r0 L (2^(n u) - 1) / (n ln 2)` for a length `L`, solved for `u` at
  each whole `N`, so their times are exact and the last lands on the
  end.
- **Widening and clearing.** The side signal's gain (`EFFECTS_RESEARCH.md`,
  section 18) rising from mono to wide; a high-pass on the whole
  instrument climbing to 200 to 400 Hz in the last bar, which takes the
  bass away so that the downbeat's bass arrives as an event; a reverb
  send that rises, then is cut dead a sixteenth before the end. Silence
  just before the target is the strongest device of all and costs
  nothing.

### 15.3 A rise without end

Shepard's tones ("Circularity in judgments of relative pitch", JASA
1964), made to glide by Risset: a stack of partials an octave apart, all
rising together, each fading in at the bottom and out at the top under a
fixed bell-shaped curve over log frequency. With `N` partials spanning
`N` octaves from `fmin`, and a position `s` that advances by one for
every octave climbed:

```
x_k  = (k + s) mod N                    # where partial k stands, in octaves
f_k  = fmin 2^(x_k)
a_k  = ( 1 - cos(2 pi x_k / N) ) / 2    # silent at both ends, full in the middle
```

When a partial reaches the top it has faded to nothing and re-enters at
the bottom, also at nothing: the sound climbs for ever without getting
higher. Eight to ten partials from 20 Hz; a climb of an octave every two
to eight bars; the same with noise bands in place of sines for an
endless whoosh, or with the comb of 15.2 for an endless jet. For a rise
held until a release it is the honest answer: it never has to arrive.
Each partial's phase is accumulated; where it wraps from top to bottom
its amplitude is zero, so the jump in frequency is silent.

### 15.4 The arrival

- **The drop.** A sine falling exponentially from 100 to 150 Hz to 30 to
  45 Hz over 0.3 to 1.5 s (13.1's closed form), with a soft clip for
  harmonics that small speakers can show, starting exactly on the
  target.
- **The hit.** A noise burst through a low-pass that closes over 100 to
  400 ms, and a short click; layered with the drop.
- **The tail.** A long reverb (`EFFECTS_RESEARCH.md`, section 7.7) fed
  only by the hit, its pre-delay zero so that it starts with it.
- **A fall** is a rise's curves mirrored, starting on the downbeat: the
  filter closing, the pitch dropping, the width narrowing.

Everything here is seeded noise, closed-form curves and ordinary filters:
30 to 150 operations a sample for a layered riser, once, since a note
only starts it.

## 16. Speech and Song From Written Words

Section 8 makes a voice from frames, and `SYNTHESIS_KINDS_RESEARCH.md`,
section 3, from formants. This section is the path from written words to
those controls, the part that decides whether the words can be
understood.

### 16.1 From letters to sounds

Three stages, each with open work to build on:

- **Words to phonemes.** English spelling does not determine sound, so a
  system needs a dictionary, rules, or both. The CMU Pronouncing
  Dictionary (Carnegie Mellon University, a BSD-style license) gives
  134,000 words in 39 phonemes with stress marks. The Naval Research
  Laboratory's letter-to-sound rules (Elovitz, Johnson, McHugh and Shore,
  "Letter-to-sound rules for automatic translation of English text to
  phonetics", IEEE Transactions on Acoustics, Speech and Signal
  Processing, 1976) reach about 90% of words correct from some 330 rules
  of the form "these letters, between this and that, sound so", small
  enough to carry inside an instrument. eSpeak NG (GPL-3.0-or-later)
  holds rules and exception lists for over a hundred languages, and is
  the open project to learn the whole path from. A sung text is short
  and fixed, so a practical design is rules plus a small exception list,
  with a way for the writer to spell a sound directly where the rules
  miss.
- **Phonemes to targets.** Each phoneme is a row of targets: formant
  frequencies and bandwidths, the amount of voicing, of breath noise and
  of frication, and for the nasals a pole and a zero. Klatt's paper
  (section 7.2) tabulates them for English, and those tables are the
  common ancestor of every open formant synthesizer.
- **Targets to tracks.** The tract does not jump between targets. Each
  parameter moves toward its next target over 40 to 100 ms, vowels
  slowly and stops quickly, and where sounds are short it never arrives:
  coarticulation, which is what makes speech fluent and is done by
  interpolation alone. Consonants are heard mostly through the bending
  they give the vowels' formants beside them: the second formant heads
  for about 720 Hz beside a "b" or "p", 1800 Hz beside a "d" or "t", and
  3000 Hz beside a "g" or "k" before front vowels (Delattre, Liberman and
  Cooper, "Acoustic loci and transitional cues for consonants", JASA
  1955). A stop is a silence of 50 to 100 ms, a burst of noise of 5 to
  20 ms shaped by its place, and then those transitions; an "s" is noise
  above 4 kHz, a "sh" noise from 2 kHz.

### 16.2 The synthesizer the tracks drive

Klatt's cascade and parallel synthesizer, in the form its paper gives.
One resonator, for a formant at `F` hertz with bandwidth `B` and a sample
period `T`:

```
y[n] = A x[n] + Bc y[n-1] + C y[n-2]
C  = -e^(-2 pi B T)
Bc = 2 e^(-pi B T) cos(2 pi F T)
A  = 1 - Bc - C
```

(unit gain at DC, so that resonators in cascade give the vowel's formant
levels without being told them); an anti-resonator, for a nasal's zero,
is the same turned over: `y[n] = A' x[n] + B' x[n-1] + C' x[n-2]` with
`A' = 1/A`, `B' = -Bc/A`, `C' = -C/A`. Voiced sound passes five formants
in cascade with a nasal pole and zero; noise passes formants in parallel
with a level each, since a fricative's spectrum is not a vowel's. The
parameters are refreshed every 5 ms. These direct-form resonators are
safe at that rate and wrong for anything faster: a formant moved by a
modulator is the state-variable form of `QUALITY_RESEARCH.md`, section
3.2, with its gain set to match. The source is the glottal pulse of the
other chapter. An internal rate of 10 to 16 kHz holds everything speech
has except the top of an "s"; for singing, where the voice is a musical
instrument, the full rate is better.

### 16.3 Time, and words set to notes

Spoken, each phoneme has a natural length and a least length, and rules
stretch or squeeze it by its place: longer before a pause and under
stress, shorter in clusters and in long words (Klatt, "Synthesis by rule
of segmental durations in English sentences", in *Frontiers of Speech
Communication Research*, 1979: `length = least + (natural - least) x
share`).

Sung, the music sets the time, and the rules are different:

- **The vowel is the note.** A syllable's vowel begins on the note's
  start and lasts until the next syllable needs the time. Consonants
  keep close to their spoken lengths whatever the tempo.
- **Consonants before the beat.** The consonants that open a syllable
  are taken from the end of the note before, so that the vowel, where
  the pitch and loudness are, lands on the beat. A singer does this
  without thinking; a synthesizer that starts the consonant on the beat
  sounds late. It needs each note's start known ahead, which a tracker
  has.
- **Consonants that end a syllable** are placed at the end of its note,
  shortening the vowel, and run into the next syllable's opening.
- **One syllable on several notes** holds its vowel and moves only the
  pitch; several syllables on one note share it by their natural
  lengths.
- **Diphthongs** hold their first vowel for most of the note and glide
  late.
- **Pitch** is the note's, with the voice's own habits: a rise into the
  note from a semitone or less below over 50 to 100 ms, vibrato of 5 to
  6 Hz that begins a few hundred milliseconds into a held note, and a
  small fall at the phrase's end. Above about 500 Hz the first formant
  is raised to follow the pitch (section 3.2 of the other chapter), or
  the vowel disappears.
- **Unvoiced sounds have no pitch**, so a line of "s" and "t" has gaps
  in its melody; that is correct, and a sung line is written with it in
  mind.

Cost: the rules and the track-building run when the words or the notes
change, not in the callback; the synthesizer is five to eight
second-order sections and a source, 60 to 90 operations a sample.
