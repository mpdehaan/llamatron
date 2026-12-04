# Delay Lines

How digital delay effects work: the line and its reads, moving delay times, feedback structures, a comb used as a
filter, and the bucket-brigade device and its models. Research from published papers and open-source code only.

## The Line

A delay line is a circular buffer written once a sample and read at one or more places behind the write position.
Each read is a tap; a tap's distance behind the write head is its delay in samples.

- **Wrapping.** Reading `write - delay` must wrap at the buffer's end. A remainder (`%`) on an arbitrary length is an
  integer division per read, slow in a per-sample loop. Two common remedies: a power-of-two length with a bit mask, or
  writing every sample twice into a buffer of double length, so that a read of up to the line's length never wraps
  (Airwindows' PurestEcho, MIT, does the latter).
- **Memory.** A line long enough for its longest time is allocated before playback, never in the audio callback: at
  48 kHz, four seconds is 192,000 floats, about 750 kB per line.
- **Several taps.** Taps share one line, so a four-tap delay costs one write and four reads; summing the taps' outputs
  is the wet signal.

## Reading Between Samples

A delay time that is not a whole number of samples needs interpolation. Static times can read whole samples; any
moving time must not, or it steps by whole samples: zipper noise and grainy pitch.

| Method | Cost a read | Character |
| --- | --- | --- |
| None (whole samples) | 1 read | exact for static times; steps audibly when the time moves |
| Linear | 2 reads, 1 multiply-add | smooth, but its high-frequency loss varies with the fraction, so brightness flutters under modulation |
| 4-point Hermite or Lagrange 3rd order | 4 reads, ~12 to 15 flops | flat enough and stable under modulation: the usual choice |
| Thiran all-pass (1st order) | 1 read, recursive | flat magnitude, but clicks under fast change (documented in chowdsp_utils and Faust) |
| Windowed sinc (8 to 16 points) | 8 to 16 multiply-adds | nearly ideal; used by tables of precomputed kernels |

Open references: chowdsp_utils, `chowdsp_dsp_utils/Delay/chowdsp_DelayInterpolation.h` (GPLv3: None, Linear,
Lagrange 3rd and 5th, Thiran, Blackman-windowed sinc); Faust `delays.lib` (LGPL with an exception for compiled
programs: `fdelaylti` and `fdelayltv`, Lagrange of order N, the second robust when the time changes fast, and
`fdelay1a` to `fdelay4a`, Thiran all-passes). Theory: Laakso, Välimäki, Karjalainen and Laine, "Splitting the Unit
Delay", IEEE Signal Processing Magazine, 1996; J. O. Smith, *Physical Audio Signal Processing*.

## Changing a Delay Time

When a delay time changes, as when a tempo-synced tap follows a new tempo, an abrupt jump of the read position
clicks, and with feedback the click circulates. Two clean answers, both in open code:

- **Glide (tape style).** The read time slews to the new value, by a one-pole lag or a linear ramp of tens to hundreds
  of milliseconds. The read head moves through the stored sound faster or slower than real time, so the echoes bend in
  pitch while it moves: the swoop of tape echoes and bucket-brigade delays, musical when performed. Needs fractional
  reads.
- **Crossfade (clean).** A second read head starts at the new time and the two are crossfaded. The material is
  correlated, so the fade's gains are linear. No pitch change, no click. Surge's `sst-effects` (`Delay.h`, GPLv3) fades
  over half the delay time clamped to 10 to 500 ms, ignores a new change while a fade runs, and ignores changes of
  under half a sample. Faust's `sdelay` crossfades likewise.

Vital (`delay.cpp`, GPLv3) smooths its delay time exponentially and ramps its parameters linearly across each block.

Faust's `de.multiTapSincDelay` (delays.lib, LGPL; Carpentier, 2024) changes a delay time through `2K + 2`
sinc-weighted taps rather than two read heads, so the change colors the sound less with the comb that two correlated
heads make while they overlap. A candidate for MultiTap's crossfade to a new tempo, if that comb is ever heard.

## Feedback

Feeding a tap's output back into the line makes repeats, each quieter by the feedback gain.

- **Which tap feeds back** sets the period of the repeats. Feeding back from the longest tap repeats the whole figure
  of taps; from a shorter tap, the figure overlaps itself in a polyrhythm. Multi-head tape echoes let each head feed
  back by its own amount; the summed loop gain must then stay below one.
- **Loop filters.** A low pass in the loop darkens each repeat further than the last, as a tape or analog echo does;
  a high pass thins them, so low notes do not build a mud of echoes, and doubles as the DC blocker any nonlinearity in
  the loop needs. Surge uses a two-pole low pass and high pass at Q 0.707; Vital a band pass built from two one-poles.
- **Saturation in the loop.** A bounded curve (tanh, a soft clip) on the fed-back signal makes repeats warmer and
  grittier as they recirculate and lets feedback reach or pass unity without running away: the loop settles into a
  singing, self-sustaining tone. Asymmetric curves add DC, so a DC blocker follows them. Vital uses `hardTanh` in its
  loop; Surge offers soft, tanh and hard clipping, and inverted feedback.
- **Freeze.** With the input muted, feedback exactly one and the loop filters bypassed, the line repeats its contents
  unchanged, a small looper.
- **Diffusion.** Short Schroeder all-passes (3 to 20 ms, gain 0.5 to 0.7) in the loop smear each repeat a little more,
  so echoes melt into a reverb-like tail; high gains ring metallically.

## Around the Echoes

- **Mixing.** A delay's wet signal is usually added to an unchanged dry signal; a crossfade between dry and wet
  instead lowers the dry sound as the echoes rise, which suits insert effects that replace the sound more than echoes
  that add to it.
- **Ducking.** An envelope follower on the dry input (attack ~5 ms, release ~200 ms) lowers the wet signal while the
  dry plays, so long echoes fill the gaps without masking the line.
- **Modulation.** Slow drift (wow, 0.1 to 2 Hz, partly random) and a small fast wobble (flutter, ~5 to 12 Hz) on the
  read time, scaled as a fraction of each tap's time so that every tap bends by the same pitch ratio, as on tape.
  Small depths (0.1 to 0.3% of the time) blur repeats so they stop ringing as a comb filter; deep ones chorus.
- **Reverse.** Two read heads moving backwards through windows as long as the tap's time, crossfaded with triangular
  or Hann windows, give backwards swells; window edges are audible.
- **Rhythmic tap patterns.** Taps spaced evenly, dotted or in triplets follow the beat; geometric spacing accelerates or
  decelerates like a bouncing ball; gaps shrinking by the golden ratio (0.618) give an unrhythmic shimmer; Airwindows'
  PurestEcho places four taps at 1/4, 2/4, 3/4 and 1 of one time, its output trimmed by 1/(1 + sum of tap levels).

## A Comb as a Filter

A delay of one period of a note, fed back, is a filter with a peak at the
note and at every harmonic of it: a resonator that a voice's sound
passes through, placed where a low-pass would be. It is the plucked
string's loop (`SYNTHESIS_KINDS_RESEARCH.md`, section 1.3, which holds
the tuning of the loop's length and the loss filter) driven all the time
instead of once, and its use as a filter adds these points:

```
y[n] = x[n] + g F( y[n - D] ),      D = fs / f0, less the delays of F and of the read
```

- **Sign.** With `g` positive the peaks stand at `f0` and every multiple
  of it. With `g` negative they stand at the odd multiples of `f0 / 2`: an
  octave lower and hollow, a closed pipe's series. The two are different
  filters and both are wanted; the sign is a setting, not the bottom
  half of the resonance's range.
- **Resonance as a time, not a gain.** The loop's ring lasts `T60 = -3 /
  (f0 log10 g)`: at a gain of 0.9 that is 0.3 seconds at 220 Hz but 1.5
  seconds at 44 Hz, and the top tenth of a gain control is where
  everything happens. Resonance is better given as the ring's length,
  mapped exponentially from about 10 ms to 10 s, with `g = 10^(-3 / (f0
  T60))` worked out as the pitch moves. The filter then feels the same on
  every key, and since `T60` is finite `g` is under one by construction:
  the ring always dies (SY9).
- **Peaks are tall.** At a peak the gain is `1 / (1 - g)`, 20 dB at 0.9
  and 40 dB at 0.99, and a note tuned to the comb sits on every peak at
  once. The output is scaled by `1 - g`, or the input by its square root
  and the output likewise, so that Resonance changes the color and the
  ring without multiplying the level a hundredfold.
- **Damping.** `F` is the one-pole low-pass of the string's loop: each
  trip loses more of the top, so the upper peaks are lower and broader
  and die sooner. Fully open, a comb is metallic; damped, it is a
  string's body. A high-pass in `F` as well, at a fraction of `f0`, keeps
  the loop from holding DC and thins the lowest peak.
- **Saturation in the loop.** A soft, odd curve on the fed-back signal
  bounds the build-up, so that a loud input into a long ring flattens
  and brightens instead of growing: the driven comb's growl. An odd
  curve keeps the pitch where it is. It is a nonlinearity in a loop, so
  the loop runs at twice the rate when Drive is set
  (`QUALITY_RESEARCH.md`, section 4.1); the delay line itself is cheap at
  any rate.
- **Following the note, and offset from it.** Tuned to the note, the
  comb reinforces what is already there, a thickening. Tuned a fifth or
  an octave away, or to a fixed pitch, it rings at partials the note
  only sometimes has, and a sweep of its tuning walks a peak through the
  note's harmonics, which is the flanger's sound made by a filter. Its
  tuning is a pitch in semitones from the key and takes the same
  modulation a cutoff does.
- **Short delays.** At 4 kHz and 48 kHz the delay is 12 samples and at 8
  kHz six, which leaves a four-point interpolator little room and makes
  the loop filter's own delay a large share of the period. The line
  runs at twice the rate above about 2 kHz, or the comb's range ends
  there.
- **A moving length bends pitch**, as any moving read does ("Changing a
  Delay Time", above): a fast modulation of the comb's tuning is
  vibrato of everything ringing in it. The read is interpolated by the
  third-order Lagrange form, held between one and two samples so that
  its gain never exceeds one.

Cost: one write, one four-point read, a one-pole or two and a curve:
about 25 operations a sample for each voice, 60 at twice the rate with
its converters shared across the voices.

## The Bucket-Brigade Device

A bucket-brigade device (BBD) is an analog delay chip: a chain of N capacitor stages (commonly 512 to 4096) through
which a two-phase clock passes charge one stage each half cycle. Its delay is N / (2 f_clock): a 4096-stage chip
clocked at 10 kHz delays 205 ms.

- **Bandwidth follows the clock.** The signal is sampled at the clock rate, so its bandwidth is below f_clock / 2.
  Fixed anti-aliasing and reconstruction low passes around the chip are sized for the shortest delay; at long delays
  the clock falls toward them, so the treble falls, aliasing grit appears, and the clock leaks through as a whine:
  longer means darker and grainier.
- **Companding.** Hiss and charge loss are hidden by a 2:1 compander around the chip, compressing before and
  expanding after, so the remaining noise breathes with the signal and transients pump slightly.
- **Saturation.** The chip's limited charge range saturates softly and somewhat asymmetrically; in feedback this makes
  the warm, decaying self-oscillation of analog echoes.
- **Time changes bend pitch.** Changing the clock re-reads the stored samples at a new speed, so every repeat bends in
  pitch: inherent to the device.
- **Limited time.** Stage count and how low the clock can go before it sounds broken bound the delay, usually to a few
  hundred milliseconds; chained chips go longer at more noise.
- **Fixed taps.** Multi-tap chips bring out several stages of one line, so their taps share one clock: a clock change
  or wobble bends every tap together and keeps their rhythm, as the fixed heads of a multi-head tape echo share one
  tape speed. A digital model clocked for the longest tap places each other tap at bucket N · t_i / t_longest.

### Digital Models

- **Variable-rate line with combined filters.** Holters and Parker, "A Combined Model for a Bucket Brigade Device and
  its Input and Output Filters" (DAFx-18), fold the anti-aliasing and reconstruction filters into the rate conversion
  between the host's fixed rate and the chip's varying clock, removing a separate interpolation stage. chowdsp_utils
  implements it (`Delay/BBD/chowdsp_BBDDelayLine.h` and `chowdsp_BBDFilterBank.h`, GPLv3): a clock phase accumulator,
  even ticks writing a bucket through the input filter bank, odd ticks reading one into the output bank; each bank four
  complex one-pole sections (fourth order), coefficients evaluated at the exact tick times; no nonlinearity, noise or
  companding. Cost: both banks update every host sample (~16 real multiply-adds each) and each clock tick adds a
  complex rotation per section (~24 flops) and a bucket access, ticks per host sample being 2 f_clock / f_s: about
  60 to 100 flops a sample at echo times, 150 to 250 at the shortest delays. Because the output filter is linear and
  the taps share one clock, several taps' bucket values can be weighted and summed into one output bank, so a
  multi-tap model costs about one tap.
- **The complete circuit.** Raffel and Smith, "Practical Modeling of Bucket-Brigade Device Circuits" (DAFx-10), model
  a whole echo unit by analysis and measurement; J.-P. Cimalando's port of Raffel's echo code (MIT-style notice)
  shows the chain: a one-pole envelope follower dividing the input (compressor), a fifth-order Butterworth
  anti-aliasing filter, a bucket line advanced by a phase accumulator and read linearly at each tick, a cubic
  waveshaper and noise near -60 dB, third- and second-order reconstruction filters, an expander, and regeneration.
  About 60 to 80 flops a sample plus the ticks.
- **A fixed line with time-dependent filtering.** A cheaper approximation keeps an ordinary fractional delay line and
  lowers a loop and output low pass as the time grows (f_c ≈ k · N / (2 t)), adds noise scaled by time, saturation and
  a compander: about 30 to 40 flops, losing the true aliasing grit and exact bandwidth behavior.

### Short Delays: Many Ticks in a Sample

The variable-rate model works tick by tick, and the ticks in one host
sample are `2 f_clock / f_s`, which for a chain of N stages set to a
delay t is `N / (t f_s)`. A long echo is a tick every few samples; a
short delay is many ticks a sample, and a model that allows at most M of
them cannot go shorter than `t = N / (M f_s)`:

| Stages | Shortest delay at 2 ticks a sample | At 8 | At 16 |
| --- | --- | --- | --- |
| 4096 | 42.7 ms | 10.7 ms | 5.3 ms |
| 1024 | 10.7 ms | 2.7 ms | 1.3 ms |
| 512 | 5.3 ms | 1.3 ms | 0.67 ms |

(at 48 kHz.) The doubling echoes, the slap and the chorus and flanger
range of the devices this models all lie in the right-hand columns, so
the cap is a limit on what the effect can be, and each doubling of it
doubles only the worst case's cost: a tick is a complex rotation for
each filter section and a bucket, about 25 flops, so 16 ticks are about
400 flops a sample, reached only at the shortest times.

Above a certain clock the ticks stop mattering. When `f_clock` is at or
over the host's rate the chip samples faster than the host does: there
is nothing in the host's signal for it to alias, and its staircase's
images lie above the band. What is left of the device is linear and
fixed, its two filters, and the parts that never depended on the clock:
the companding, the saturation and the noise. So above that clock an
ordinary line with a four-point fractional read ("Reading Between
Samples"), between the same two filters realized as fixed sections at
the host's rate, gives the same sound for a few dozen flops, and the two
models are crossfaded over the octave of clock below it, where the tick model
is still within its cap. Whether "the same" holds is measured, not
assumed: both models are run on one input at a clock in the crossover,
and their difference is to lie under the device's own noise.

The wow and flutter of the clock carry over unchanged, as motion of the
read's time; the bucket count no longer appears, since at these clocks
it no longer colors anything.

## Open Implementations Read

| Project | License | What it shows |
| --- | --- | --- |
| chowdsp_utils (`chowdsp_dsp_utils`) | GPLv3 (core modules BSD) | interpolation choices; the BBD line and filter banks |
| Surge XT, sst-effects `Delay.h` | GPLv3 | sinc taps; glide or crossfade time changes; loop filters; clip modes; LFO depth in semitones |
| Vital `delay.cpp` | GPLv3 | smoothed time, block ramps, ping-pong modes, band-pass loop, hard tanh |
| Airwindows PurestEcho | MIT | four fixed-fraction taps, double-written buffer, linear reads |
| Faust `delays.lib` | LGPL with exception | Lagrange and Thiran fractional delays, crossfading delay, multi-tap sinc |
| Raffel's echo code (Cimalando's port) | MIT-style | the complete BBD echo circuit |
