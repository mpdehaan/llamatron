# Character and Quality in Virtual-Analog Building Blocks

A chapter on what separates a convincing digital model of an analog voice from a merely correct one: aliasing in
oscillators and shapers, the drift and imperfection that make analog oscillators sound alive, zero-delay-feedback
filters and their nonlinearities (with Newton solves, wave digital filters, the diode ladder, the diode-bridge
two-pole, the overloading integrator, inverter filters and pole mixing), hard sync and linear FM, spread between
voices, oversampling and its half-band filters in numbers, antiderivative anti-aliasing, envelopes, glides and
natural contours, the low-pass gate and its vactrol, the analog drum circuits, loudness matching, low-frequency
oscillators and tone controls. Each section gives the principle, the
algorithm, the open implementations that realize it (with their licenses), and the cost and hazards in a real-time
audio callback that must not allocate or lock. Costs are counted per sample per voice at 44.1 or 48 kHz unless stated.

Sources are papers (cited by author, title or a plain description of it, and year) and open code under licenses
compatible with GPLv3. Where a paper's title names a commercial instrument, the title is paraphrased.

## 1. Aliasing in Oscillators

### 1.1 The problem

A sampled waveform holds only frequencies below half the sample rate. A naive sawtooth, computed as `2 * phase - 1`,
has harmonics falling as 1/n without end; every harmonic above Nyquist folds back to `fs - n f0`, `n f0 - fs` and so
on, landing at frequencies unrelated to the note. At 2 kHz fundamental and 48 kHz, the 13th harmonic (26 kHz) folds to
22 kHz and the 25th (50 kHz) to 2 kHz, at -28 dB; under vibrato the folded partials move in the opposite direction to
the pitch, the "inverse glide" that ears notice long before a spectrum shows it. A square has the same 1/n roll-off on
odd harmonics; a triangle's 1/n² roll-off makes its aliasing about 6 dB an octave smaller but still audible at high
notes; a sine has none.

### 1.2 Band-limited step correction (BLEP and its relatives)

The jump of a saw or square is the only part that holds energy far above Nyquist. Subtracting the difference between
a hard step and a band-limited step ("BLEP", Brandt, "Hard sync without aliasing", ICMC 2001) at each discontinuity
removes most aliasing. Three families:

- **PolyBLEP, two-point.** The residual is a piecewise second-order polynomial spanning one sample either side of the
  jump (Välimäki and Huovilainen, "Antialiasing oscillators in subtractive synthesis", IEEE Signal Processing Magazine
  2007). Very cheap: a compare, a few multiply-adds, only when the phase is within one increment of a jump. It
  suppresses aliasing by roughly 20 to 30 dB in the upper octaves, less near Nyquist; the residual's own spectrum also
  rolls off the top octave slightly. Open: `pichenettes/eurorack`, `stmlib/dsp/polyblep.h` (MIT), with the
  this-sample and next-sample split for jumps that fall between samples.
- **Higher-order polyBLEP and integrated polynomial interpolation.** Residuals of third or fourth order spanning two
  samples either side (Välimäki, Pekonen and Nam, "Perceptually informed synthesis of bandlimited classical waveforms
  using integrated polynomial interpolation", JASA 2012). About 10 to 15 dB better than two-point at the cost of a
  two-sample delay (the correction needs the next jump in advance) and roughly double the arithmetic near a jump.
- **MinBLEP and tabulated BLEPs.** A minimum-phase band-limited step tabulated at high oversampling (Brandt 2001),
  added into a short circular buffer at every jump. Suppression of 60 dB or more; cost is a table read and add of 16 to
  64 taps per jump (not per sample), so cost grows with pitch. Hard sync and arbitrary jump sizes are natural.
- **Elliptic BLEP.** A newer design (Geraint Luff, talk at an audio developers' conference, 2024; code
  `Signalsmith-Audio/elliptic-blep`, MIT) derives the step residual from an elliptic low-pass's impulse response, so
  the correction is a small bank of complex one-poles excited at each jump rather than a table: very high suppression
  at a fixed per-sample cost. Surge's `sst-basic-blocks` (`dsp/EllipticBlepOscillators.h`, GPL-3.0-or-later) carries a
  realization.

### 1.3 Integrated and differentiated waveforms

- **DPW, differentiated polynomial waveforms** (Välimäki, "Discrete-time synthesis of the sawtooth waveform with
  reduced aliasing", IEEE SPL 2005; Välimäki, Nam, Smith and Abel, "Alias-suppressed oscillators based on
  differentiated polynomial waveforms", IEEE TASLP 2010). Generate the saw's integral (a parabola, order 2) or a higher
  polynomial, then differentiate N-1 times with first differences and rescale by `fs / (4 f0)` for order 2. The
  integral has harmonics falling faster, so less folds; differentiation restores the shape. Order 2 matches two-point
  polyBLEP; order 3 or 4 beats it. Cost is constant per sample and branch-free, which suits SIMD, but the scale factor
  explodes at very low frequencies (precision loss in single precision below ~20 Hz) and fast pitch modulation needs
  care because the differentiator assumes a constant f0. Open: `sst-basic-blocks`, `dsp/DPWSawPulseOscillator.h`
  (GPL-3.0-or-later).
- **BLAMP for corners.** A triangle, a clipped wave or a hard-synced triangle has slope discontinuities. The
  band-limited ramp residual, the integral of the BLEP, corrects them the same way (Esqueda, Välimäki and Bilbao,
  "Rounding corners with BLAMP", DAFx 2016). The correction is scaled by the change of slope times the phase
  increment. Needed for synced triangles and for any wavefolder or clipper applied to an oscillator.

### 1.4 Wavetables and their mip levels

A table oscillator holds each waveform band-limited for a range of fundamentals. With one table an octave, a note at
the bottom of its octave lacks the top octave of harmonics it could have had (audibly duller), or the table is built
for the bottom and aliases at the top. Two remedies: tables a third or half an octave apart (memory grows 3 or 2 times,
still small for 2048-point tables), or crossfading between the two neighboring mip levels by position within the
octave (two reads a sample). Linear interpolation in a 2048-point table images at about -80 dB for typical content;
cubic Hermite costs four reads and moves images lower, which matters only for very low notes read from short tables.
Higher-order integrated wavetables (Franck and Välimäki, "Higher-order integrated wavetable and sampling synthesis",
JAES 2013) apply the DPW idea to arbitrary tables and allow one table for all pitches. Open: Surge's wavetable
oscillator and Vital's (`mtytel/vital`, GPL-3.0) build mip levels by FFT, zeroing bins above the level's limit.

### 1.5 Costs at a glance

| Method | Per sample, per oscillator | Suppression (upper octaves) | Latency |
| --- | --- | --- | --- |
| Naive | 1 to 2 operations | none | 0 |
| Two-point polyBLEP | ~6 operations, ~15 near a jump | 20 to 30 dB | 0 or 1 sample |
| Fourth-order polyBLEP | ~10, ~30 near a jump | 35 to 45 dB | 2 samples |
| DPW order 3 | ~12, branch-free | 35 to 40 dB | 1 to 2 samples |
| MinBLEP (32 taps) | ~3, plus 32 adds per jump | 60 dB+ | 0 (minimum phase) |
| Elliptic BLEP | ~20 fixed | 80 dB+ | small |
| Mip-mapped table | 2 to 4 reads | set by table design | 0 |

### 1.6 Hard sync, band-limited

In hard sync a master oscillator restarts a slave's cycle each time its own
begins. The slave's wave is cut wherever it happens to be and starts again
from its first value, so the output has a jump of a size that changes from
cycle to cycle: the tearing sound of a swept sync lead is that jump moving
through the slave's wave. The jump is as rich in high harmonics as a saw's,
and it falls between samples, so it needs the same correction as any other
step, at its exact time and with its own height.

The two-point residual, written so that it serves every event of this
chapter. Let `t` be the time since the event at the sample just computed, in
samples, `0 <= t < 1`, and `d` the jump, the value after less the value
before. The sample before the event and the sample after it are corrected by

```
before += d * t * t / 2
after  -= d * (1 - t) * (1 - t) / 2
```

and a change of slope `ds` (per sample), a corner, by the ramp residual, the
integral of the step's:

```
before += ds * t * t * t / 6
after  += ds * (1 - t) * (1 - t) * (1 - t) / 6
```

The oscillator therefore runs one sample late, holding `after` back until the
next sample has had its chance to add to it.

One sample of a synced pair, the master with phase `p1` and increment `i1`,
the slave with `p2` and `i2`, phases from 0 to 1:

```
p1 += i1
if p1 >= 1:                        # the master's cycle begins in this sample
    p1 -= 1
    t = p1 / i1                    # time since the reset, in samples
    p2_at_reset = p2 + i2 * (1 - t)
    if p2_at_reset >= 1:           # the slave wrapped first, by itself
        correct the slave's own jump at its own time, then p2_at_reset -= 1
    d = wave(0) - wave(p2_at_reset)
    correct a step of d at t
    if the wave's slope differs across the reset: correct a corner at t
    p2 = i2 * t                    # where the slave has got to since
else:
    p2 += i2, with its own wrap corrected as usual
```

Three points decide whether it sounds right:

- **Events in order of time.** At a high slave ratio the slave's own wrap
  and the master's reset can fall in one sample, and the reset can land a
  hair after a wrap; each is corrected at its own time, the earlier first.
  Getting the order wrong leaves a click that only shows at some ratios.
- **The corner.** A saw has the same slope on both sides of a reset, so the
  step is all there is. A triangle, a sine or any table read changes slope
  at the reset too, and needs the ramp residual with `ds` the slope after
  less the slope before, each times the slave's increment.
- **What is locked to the slave restarts with it.** A sub-oscillator divided
  down from the slave is the slave's own cycle counted, so it returns to the
  start of its count at the reset; where its value changes it is one more
  step at the same `t`. A pulse made from the slave's phase is compared
  after the reset and corrected likewise.

The two-point residual is the weak link in a swept sync: the jump recurs at
the master's rate, but its content is the slave's, and at a slave three
octaves above a high master the stray tones stand only 20 to 30 dB down. In
order of quality and cost: the four-point polynomial residual (two samples
of latency, 35 to 45 dB); a tabulated minimum-phase step of 32 to 64 taps
added at each event (60 dB and more, Brandt's own subject); the elliptic
step of section 1.2, whose cost per sample does not rise with the event
rate; and any of them run at twice the rate and decimated, which by
estimate adds about 12 dB to the two-point form and 20 dB or more to the
others, since the residual's own error falls with the square or more of
the distance to Nyquist; the figures of this paragraph are to be
measured on the built oscillator (SY6) before they are relied on. A synced pair with the tabulated step at twice the rate costs
about 30 operations a sample and 64 adds an event; at a master of 1 kHz that
is under 100 operations a sample at 48 kHz.

### 1.7 Linear frequency modulation of a corrected oscillator

One oscillator moving another's frequency at audio rate makes bells and
metallic basses. Two laws:

- **Exponential**, the modulator added to the pitch: equal swings up and
  down in octaves are unequal in hertz, so the mean frequency rises with the
  depth and the note goes sharp. Fine for vibrato, wrong for timbre.
- **Linear**, the modulator scaling the frequency: `f = f0 (1 + a m(t))`.
  The swing in hertz is the same both ways, so the mean frequency is `f0`
  exactly, provided `m` has no mean of its own. Scaling by `f0`, rather than
  adding hertz, keeps the modulation index the same on every key, so a
  timbre holds across the keyboard.

What a linear route needs to stay in tune and clean:

- **No DC in the modulator.** A pulse of width `w` has a mean of `2w - 1`,
  and an asymmetric wave or a drifting offset has one too; any mean detunes
  the carrier by `a` times it. The mean is subtracted where it is known in
  closed form and removed by a one-pole high-pass at 5 to 10 Hz otherwise.
  The high-pass must not sit in the path when the modulator runs as a slow
  LFO, or it removes the modulation itself.
- **Through zero.** Past `a = 1` the frequency goes negative on the
  modulator's troughs. An oscillator that clamps at zero goes sharp from
  there on; one whose phase runs backward keeps the mean. Running backward
  costs only a signed increment and a wrap at both ends, but each event
  changes sign with the direction: a saw's jump is `+2` going backward
  where it is `-2` going forward, and a pulse's edges swap.
- **The moment of reversal is a corner.** Where the increment changes sign
  inside a sample the wave turns round: its slope flips, and the ramp
  residual is applied at `t = i_now / (i_now - i_before)` with `ds` the
  change of slope. Without it a through-zero saw buzzes at the modulator's
  rate.
- **Event times under a moving increment.** `t = p / i` assumes the
  increment held still over the sample. Under deep modulation it did not;
  taking the increment as a straight line across the sample and solving the
  quadratic for the crossing puts the event within a few thousandths of a
  sample, against a few hundredths, and is worth its square root only for a
  tabulated or elliptic step, whose 60 dB a careless event time wastes.
- **The sidebands themselves alias**, and no step correction reaches them:
  Carson's rule puts the energy within `f0 + (a f0 / fm + 1) fm` of zero,
  which a bright patch on a high note carries past Nyquist. The modulated
  oscillator runs at two or four times the rate (section 4), or the depth
  is limited by pitch so that the rule's edge stays under the running
  Nyquist, or both: the limit is silent until the top two octaves.

Cost: the route itself is one multiply-add a sample; the direction logic a
few branches; the honest cost is the oversampling, twice or four times the
carrier's, about 30 to 60 operations a sample for one carrier.

## 2. Analog Drift and Imperfection

What makes several analog oscillators sound alive is not one wobble but several independent imperfections, each at
its own timescale:

1. **Static offset at power-up and per voice.** Each oscillator, and in a polyphonic instrument each voice card, sits a
   few cents from nominal. Drawn once per instrument (or once per voice allocation) from a normal distribution of
   standard deviation 1 to 5 cents.
2. **Thermal drift.** A slow random wander of a few cents over tens of seconds to minutes, larger after switch-on.
   Model: white noise through a one-pole low-pass of very low cutoff, rescaled by the inverse square root of the
   coefficient so that its variance is independent of the coefficient. `sst-basic-blocks`, `dsp/
   OscillatorDriftUnisonCharacter.h` (`DriftLFO`, GPL-3.0-or-later) does exactly this, coefficient 1e-5 a sample and
   scale `1/sqrt(1e-5)`, evaluated at block rate. Independent per oscillator; correlated slightly across oscillators of
   one instrument (a shared component of perhaps a third) since they share a power supply and case temperature.
3. **Cycle-to-cycle jitter.** The exponential converter and the comparator that resets the core add noise to each
   period: a white perturbation of the phase increment of 0.01 to 0.1 % per cycle, drawn at each wrap. Inaudible
   alone; it decorrelates two oscillators tuned in unison so that their beating is never perfectly periodic.
4. **High-note slip.** The exponential converter's bulk emitter resistance makes the top octaves go flat, by a few cents
   at 2 kHz and tens of cents at 8 kHz on a poorly trimmed circuit. Model: subtract `c * f^2` (in cents, f in kHz) or
   use a soft knee in the pitch-to-frequency map.
5. **Saw reset and curvature.** A real saw core discharges its capacitor in a fraction of a microsecond to a few
   microseconds, so the fall is a short ramp, not a jump; and the ramp itself bends slightly because the charging
   current source is imperfect. The finite reset softens the very top harmonics; the curvature adds a little even
   harmonic content. Both are cheap to imitate inside a BLEP oscillator: a reset of finite width is a BLAMP pair
   instead of a BLEP, and curvature is a gentle polynomial on the phase.
6. **Pulse width wander and DC.** Comparator thresholds drift, so a square is never exactly 50 %; output coupling
   capacitors make a one-pole high-pass of a few hertz, which tilts flat tops of low squares.
7. **Free-running phase.** Analog oscillators are never reset by a key; each note starts at whatever phase the
   oscillator is at, so the attack of each note differs. A digital oscillator that starts every note at phase zero
   sounds mechanically identical note to note; starting at a random or free-running phase is the cheap cure.

### 2.1 Spread between the voices of a polyphonic instrument

A polyphonic analog instrument is several copies of one voice circuit, each
built from parts that differ within their tolerance, and each trimmed by
hand only as far as its trimmers reach. A chord therefore plays through
voices that are a little unlike, and a line that cycles through the voices
changes color note by note: the liveliness that goes missing when every
digital voice is the same. The causes and their sizes follow; the
tolerances are those of the parts, and the "musical spread" beside each
is a starting point to be tuned by ear, not a measurement:

| Part | Tolerance of the part | What it moves in a voice | A musical spread |
| --- | --- | --- | --- |
| Timing capacitor of an oscillator | 1 to 5% | tuning, trimmed out; its scale across the range is not | 1 to 3 cents at pitch, 5 to 10 at the extremes |
| Filter capacitors and the converter's scale | 2 to 5%, and 1% a volt | cutoff, and how far it tracks the key | 1 to 3% of cutoff (15 to 50 cents) |
| Resonance feedback resistor | 1 to 5% | where a peak sits and how tall | 2 to 5% of the feedback |
| Envelope capacitor (often an electrolytic) | 10 to 20% | every time of one voice together | 5 to 10% of each time |
| Amplifier gain cell | 0.5 to 1 dB | level of the voice | 0.3 to 0.5 dB |
| Pulse comparator's threshold | a few millivolts | pulse width at rest | 1 to 2% of width |
| Glide capacitor | 10% | glide time | 5% |

Three rules make it sound built and not broken:

- **Drawn once, kept.** Each voice's offsets are drawn when the instrument
  is made, from the instrument's seed and the voice's number, and stay with
  that voice; they are a unit's build, where drift (above) is its weather.
- **Bounded.** A normal distribution cut off at twice its spread, so that no
  voice is the unlucky one that sounds wrong.
- **One amount.** A single setting scales every spread together from none
  (every voice alike) to the table's right column and a little past; the
  spreads keep their proportions, since a unit loose in one part is loose
  in all.

Which voice a note takes then matters: round-robin allocation walks a
repeated note through every voice, so it is heard most; reusing the same
voice for the same key hides it. Both are honest; the allocation is part of
the instrument's character and is worth a shown setting.

Cost: drift and jitter are control-rate or once-per-cycle operations; the per-sample cost is nil beyond the phase
increment. The hazard is seeding: for bit-identical offline renders, each random source needs a deterministic seed
derived from the instrument and note, never from a clock.

## 3. Zero-Delay-Feedback Filters

### 3.1 The topology-preserving transform

Vadim Zavalishin, "The Art of VA Filter Design" (revision 2.1.2, 2018), the standard text. An analog filter's block
diagram is kept, and each integrator is replaced by a trapezoidal (bilinear) integrator. The instantaneous loop this
creates is solved algebraically each sample rather than broken with a unit delay. The cutoff is prewarped with
`g = tan(pi fc / fs)`. The one-pole low-pass becomes:

```
v = (x - s) * g / (1 + g);   y = v + s;   s = y + v;
```

Benefits: exact analog magnitude at the cutoff, correct resonance at all cutoffs, and stability under fast modulation,
since the state is the integrator's own and has a physical meaning. The cost of a one-pole is three multiply-adds.

### 3.2 The linear state-variable filter

Andrew Simper's "Linear trapezoidal integrated state variable filter" (2013, freely published technical paper) gives
the most-used form: with `g = tan(pi fc/fs)`, `k = 1/Q`, `a1 = 1/(1 + g(g + k))`, `a2 = g a1`, `a3 = g a2`, each sample
computes `v3 = x - ic2`, `v1 = a1 ic1 + a2 v3`, `v2 = ic2 + a2 ic1 + a3 v3`, updates `ic1 = 2 v1 - ic1`,
`ic2 = 2 v2 - ic2`, and outputs low = v2, band = v1, high = x - k v1 - v2, notch = low + high, peak = low - high, and
the bell and shelf responses as mixes. About ten multiply-adds; the same coefficients serve every mode, so a morphing
multimode is a mix of three outputs. `sst-filters` (GPL-3.0-or-later) holds a realization and a cascade of them for
steeper slopes.

### 3.3 Solving the nonlinear loop

Real filters saturate: transistor pairs in a ladder, OTAs in a cascade, diodes, an op-amp's rails. Once a
nonlinearity sits inside the zero-delay loop, the loop equation has no closed-form solution. Three levels of rigour:

- **Linearisation at the previous output.** Replace each `tanh(u)` by `u * tanh(u_prev)/u_prev`, a gain worked out
  from the last sample; the loop is then linear and solved as in 3.1. Published by Teemu Voipio (2012) as a cheap
  nonlinear zero-delay method; Zavalishin's book treats the same idea. Cheap (one extra tanh or rational approximation
  per stage) and stable, but the saturation lags a sample, so at high cutoff and high drive the tone differs from the
  true solution and self-oscillation amplitude is slightly off. How far off is worth measuring before paying for
  more: in a four-pole zero-delay ladder with a rational soft limit at each stage, run at twice a 48 kHz rate, cutoff
  2 kHz, resonance 0.9 and an input pushed to twice full scale, the linearised pass lands within about 2e-5 of the
  converged solution (about 93 dB down), and a second pass taking the saturation from the first pass's outputs brings
  that to about 3e-8, at some 75% more cost a sample. The lag is inaudible at such rates; it grows with the cutoff's
  share of the rate and matters most for a filter run unoversampled near the top of the band.
- **Newton-Raphson.** Write the loop as `F(y) = 0` and iterate `y -= F(y)/F'(y)`, starting from the previous sample's
  solution. One or two iterations suffice at audio signals because the starting guess is close. Each iteration costs
  one evaluation of each nonlinearity and its derivative (for tanh, `1 - tanh²` is free once tanh is known). Zavalishin
  (chapter 6) derives the ladder and the SVF this way. Cost is two to three times the linearised form.
- **Explicit numerical integration with oversampling.** The ladder's differential equations integrated by fourth-order
  Runge-Kutta at a high internal rate (Stilson and Smith's analysis of the transistor ladder, ICMC 1996; the
  "RK simulation" in `sst-filters/VintageLadders.h`, GPL-3.0-or-later). Accurate, but needs 2 to 4 times
  oversampling and four derivative evaluations a step: the most expensive.

### 3.4 The transistor ladder

Four one-pole stages in series, the fourth stage's output fed back negatively with gain k (0 to 4, self-oscillation at
4 in the linear model). Character comes from:

- **Per-stage saturation.** Huovilainen ("Non-linear digital implementation of the classic transistor ladder filter",
  DAFx 2004) places a tanh at the input of each stage, `y_i += g (tanh(y_{i-1}) - tanh(y_i))`, with the feedback
  through a tanh as well, run at 2x with a half-sample delay compensation in the feedback. D'Angelo and Välimäki
  ("An improved virtual analog model of the classic ladder filter", ICASSP 2013, and "Generalized ladder filter",
  IEEE TASLP 2014) derive from the differential pair that each stage computes `tanh` of its input minus `tanh` of its
  output, scaled by the thermal voltage `2 Vt` (about 52 mV); solved implicitly this reproduces the measured change of
  cutoff with level, the soft compression of a loud input, and a self-oscillation that is a slightly squared sine.
- **Bass loss.** Resonance subtracts the low end because the feedback is in phase at DC: passband gain is `1/(1+k)`.
  Circuits partially compensate (some later designs add `k * x` back at the input); without any compensation, high
  resonance thins the sound by up to 14 dB at the top of the range.
- **Resonance tuning.** In the discrete model the resonant peak sits slightly below the cutoff at high cutoffs and its
  feedback threshold rises; Huovilainen and later models give polynomial corrections in `fc/fs` for both, so that the
  filter self-oscillates at the requested pitch and the resonance control feels the same across the range.
- **Noise floor.** A circuit at full resonance rings up from its own noise; a digital model at zero input stays silent
  unless a tiny noise (about -120 dB) is injected.

Cost, per sample: linearised, about 30 operations plus 5 rational tanh approximations; Newton with two iterations,
about 80; at 2x oversampling, double, plus the resampler.

### 3.5 The diode ladder

The 1980s acid bass machine and several 1970s synthesizers use diode pairs instead of transistor pairs, and their
stages are not buffered from each other: each capacitor's current depends on its neighbors, so the four poles
interact, the first stage typically with half the capacitance. The linear transfer function is not four identical
poles; the resonance is lower and broader and the filter stops short of strong self-oscillation; a high-pass in the
feedback loop (around 100 to 200 Hz) keeps the bass from booming. Sources: Zavalishin's chapter on the diode ladder;
Will Pirkle's application note on a virtual-analog diode ladder (2013); `sst-filters/DiodeLadder.h` (GPL-3.0-or-later);
Vital's `src/synthesis/filters/diode_filter.cpp` (GPL-3.0); Open303 by Robin Schmidt (MIT), which fits the acid
machine's measured response with tuned coefficients, a feedback high-pass and post-filter all-pass, high-pass and notch
for the circuit's coupling.

### 3.6 OTA cascades, Sallen-Key and state-variable characters

- **OTA cascade.** Four buffered OTA-C one-poles: like the transistor ladder, but each stage's saturation is at its
  input differential (tanh of input minus feedback), with a softer, rounder drive, and the cascade of the 1980s
  polysynth chips. Model as the ladder with saturation only at stage inputs and a different scaling.
- **Sallen-Key two-pole with a high-pass in the loop.** The screaming two-pole of 1970s semi-modular monosynths;
  `sst-filters`' Sallen-Key header (GPL-3.0-or-later, after Odin 2 by TheWaveWarden, GPL-3.0-or-later, after Will
  Pirkle's design) solves it in zero-delay form with a saturator on the loop.
- **Saturating SVF.** Clipping the band-pass integrator's state (`sst-filters/ResonanceWarp.h`, GPL-3.0-or-later)
  holds a loud resonant peak round. An alternative character, of the 1970s two-pole SVF polysynths, saturates the
  feedback path through a tanh so that resonance compresses with level.

### 3.7 Coefficient computation

`tan()` is the expensive part of a modulated filter. Options: recompute every 4 to 16 samples and linearly interpolate
`g` between (inaudible as steps at 48 kHz); a rational approximation of `tan(pi x)` accurate to 0.1 % up to 0.45 fs;
or tabulate `g` against pitch in cents (one read and lerp). The resonance threshold and loop gain normalization
`1/(1 + g(g+k))` should be computed together. Audio-rate filter FM needs per-sample coefficients, so a cheap `tan` is
then essential.

**The tangent by Lambert's continued fraction.** tan y = y / (1 − y² / (3 − y² / (5 − y² / (7 − …)))). Its [5/4]
convergent,

    tan y ≈ y (945 − 105 y² + y⁴) / (945 − 420 y² + 15 y⁴),

is within 1.3·10⁻⁸ of the tangent, relatively, for 0 ≤ y ≤ π/4; the [7/6] convergent, the same as the ladder's tanh
with its signs alternated, is within 2·10⁻¹³. Above a quarter turn the tangent is reflected, tan(π x) = 1 / tan(π(½ − x)),
and one over the rational is the rational turned over, so the reflection costs no second division: the whole range up
to 0.45 fs, where the tangent reaches 6.3, holds to the same 1.3·10⁻⁸, a cutoff off by under 2·10⁻⁵ of a cent. The two
sides meet at π/4 with a step of twice that error. In a dependent chain, as a modulated cutoff's coefficient is, the
[5/4] costs about 11 ns against about 15 ns for a library tangent on a recent laptop core, the [7/6] about 13 ns; at
throughput, 0.3 against 1.6 ns over a loop's cost.

**Octaves to a ratio.** A cutoff moved by octaves is multiplied by 2^octaves. A library's exp2 is exact to its last bit
and, on a recent laptop core, as quick as a polynomial: about 12 ns in a dependent chain, against 12 to 14 ns for a
degree-six polynomial in the octave's fraction on [−½, ½] scaled by the exponent's bits, whose error is 1.6·10⁻⁷. A
general power, `powf(2, x)`, matched exp2 there, but on systems whose library's power is general it is several times
slower, so exp2 is the one to call.

Measured through every built-in filter, a saw swept slowly by an octave and a half and at 220 Hz by 0.7 of an octave,
cutoffs from 80 Hz to 9 kHz, Resonance and Drive from none to full: the [5/4] tangent moves the sound at most 131 dB
under its level (the OTA at 9 kHz, full Resonance), typically far below 200 dB, and saves 3 to 14 ns a sample per voice
where the coefficients are worked out every sample.

### 3.8 Newton's method for any small filter

The ladder's closed-form Newton step is in `LADDER.md`. The same method
serves every filter below, and its general shape is worth writing once. A
filter of `n` trapezoidal integrators with nonlinear currents is, each
sample, the system

```
v = s + G f(v, x)          # n unknown voltages, n states, the input x
```

whose residual `R(v) = v - s - G f(v, x)` Newton's method drives to zero by
`v <- v - J^-1 R(v)`, `J = I - G df/dv`. What keeps it safe in a callback:

- **The Jacobian is small and structured.** A cascade's is bidiagonal with
  one corner, a diode ladder's tridiagonal with one corner, a two-pole's a
  full 2 by 2. Each is solved in closed form, in O(n) operations: Cramer's
  rule for 2 by 2 (one division), the forward sweep of `LADDER.md` for a
  cascade, and for a tridiagonal with a corner the Thomas algorithm twice
  and the Sherman-Morrison formula (about `8n` multiply-adds and `n + 1`
  divisions). No general matrix code is needed and none allocates.
- **The first guess.** The straight line through the last two solutions,
  `2 v[n-1] - v[n-2]`, as the ladder uses; one or two passes then meet.
- **Bounded steps.** Where a curve has a steep region and a flat one (a
  diode, a rail), a full Newton step from the flat side overshoots. Each
  unknown's step is limited to a few thermal voltages, or the step is
  halved until the residual's norm falls; either makes the method meet from
  anywhere at the cost of a pass or two in the rare bad sample.
- **A fixed budget and a fallback.** At most four passes; if the last still
  moves by more than the tolerance, the sample keeps the last iterate, which
  is always finite because every curve is bounded or monotonic, and the
  guard of section 12 catches anything else.
- **One unknown where possible.** A loop with a single nonlinearity reduces
  to one equation in one unknown, `u = a + b f(u)`, by solving the linear
  rest ahead of time. Where `f` is monotonic and bounded the root is unique
  and bracketed, and its solution can be tabulated against `a` for a fixed
  `b`, or against both in two dimensions: a read and a lerp in place of an
  iteration (the method of Yeh, Abel and Smith, "Automated physical
  modeling of nonlinear audio circuits for real-time audio effects", IEEE
  TASLP 2010, whose state-space "K-method" form tabulates the nonlinear
  solve for a whole circuit).

A pass costs the curves and their slopes once each (for a `tanh`, the slope
`1 - t^2` is free) and the structured solve: 20 to 40 operations for a
two-pole, 60 to 80 for four poles. Two passes at four times the rate, the
quality setting this chapter recommends for a driven filter, are 300 to 600
operations a sample for a voice, 0.2 to 0.5 microseconds on a recent laptop
core, which a hundred voices can afford.

### 3.9 Wave digital filters

A second way to turn a circuit into code, due to Fettweis ("Wave digital
filters: theory and practice", Proceedings of the IEEE, 1986). Each
component is described not by its voltage and current but by an incident
wave `a = v + R i` and a reflected wave `b = v - R i`, for a port
resistance `R` of the designer's choosing. Choosing `R` well makes each
component's reflection depend only on the past, never on the present
incident wave, so components connect without delay-free loops:

| Element | Port resistance | Reflected wave |
| --- | --- | --- |
| Resistor `R0` | `R0` | `b = 0` |
| Capacitor `C` (trapezoidal) | `T / (2C)` | `b[n] = a[n-1]` |
| Inductor `L` (trapezoidal) | `2L / T` | `b[n] = -a[n-1]` |
| Voltage source `E` with series resistance `R0` | `R0` | `b = E` |
| Ideal voltage source `E` (root only) | any | `b = 2E - a` |

with `T` the sample period. Components join in three-port adaptors. With
the third port made reflection-free, the port a subtree shows upward:

```
series,   R3 = R1 + R2:       b3 = -(a1 + a2)
                              b1 = a1 - (R1 / R3) (a1 + a2 + a3)
                              b2 = a2 - (R2 / R3) (a1 + a2 + a3)
parallel, G3 = G1 + G2:       b3 = (G1 a1 + G2 a2) / G3
                              b1 = b3 + a3 - a1
                              b2 = b3 + a3 - a2
```

(`G = 1/R`.) A circuit becomes a tree of adaptors with components at the
leaves. Each sample, waves travel up from the leaves to the root, the root
reflects, and waves travel down. The root is the one place that may respond
at once to its incident wave, so it holds the nonlinearity.

**A diode at the root, in closed form.** A diode `i = Is (e^(v/Vt) - 1)`
seen through a port of resistance `R` reflects

```
b = a + 2 R Is - 2 Vt w( ln(R Is / Vt) + (a + R Is) / Vt )
```

where `w(x)`, the Wright omega function, solves `w + ln w = x`. For two
diodes back to back, a clipper, the same expression is applied to `|a|` and
the result given the sign of `a`, which neglects only the reverse diode's
leakage (Werner, Nangia, Bernardini, Smith and Sarti, "An improved and
generalized diode clipper model for wave digital filters", AES Convention
139, 2015, give the exact form). `w` needs no library: from a first guess
of `x - ln x` for `x > 2`, `e^x` for `x < -2` and a short polynomial
between, one or two Newton steps `w <- w (1 + x - ln w) / (1 + w)` reach
single precision (D'Angelo, Gabrielli and Turchet, "Fast approximation of
the Lambert W function for virtual analog modelling", DAFx 2019, give
approximations without the logarithm).

**More than one nonlinearity, or a circuit that is not a tree.** Bridged
networks, feedback amplifiers and several diodes or transistors do not
decompose into series and parallel adaptors. The remedy is a multi-port
"R-type" adaptor at the root, its scattering matrix worked out from the
circuit's nodal equations, with the nonlinear ports solved together by
Newton's method or a table (Werner, Smith and Abel, "Wave digital filter
adaptors for arbitrary topologies and multiport linear elements", DAFx
2015; Werner, Nangia, Smith and Abel, "Resolving wave digital filters with
multiple/multiport nonlinearities", DAFx 2015). At that point the wave form
has no cost advantage over the nodal Newton solve of 3.8; its advantage is
that component values stay parameters, so tolerance (section 2.1), aging
and a moving pot are a change of one port resistance, propagated up the
tree.

Open code: `chowdsp_wdf` (Jatin Chowdhury, BSD-3-Clause) holds the
elements, adaptors, the diode and diode-pair roots by the Wright omega
function and R-type adaptors, with the tree fixed at compile time so that
nothing is allocated or dispatched while it runs. Cost: 3 to 6 operations
an adaptor a sample each way; a tone stack or a clipper of ten components
is 60 to 100 operations, plus the root.

**When to use which.** A filter that is a loop of integrators (a ladder, a
state-variable filter, a Sallen-Key) is clearest and cheapest as 3.8: its
states are the capacitors and its solve is structured. A passive network
around one nonlinear device (a clipper, a tone control, a transformer and
its load, a tube stage's coupling network) is clearest as a wave digital
tree. Both are trapezoidal, so both warp frequency alike and both gain the
same from oversampling.

### 3.10 The diode ladder in equations

Section 3.5 describes the diode ladder; these are its equations, derived
from the diode law. Between two rungs of the ladder the signal passes
through a pair of diodes carrying the bias current, and the current the
pair passes is the hyperbolic tangent of the difference between the two
rungs' voltages, where the transistor ladder's stage passes the difference
of two tangents. With voltages in units of twice the thermal voltage, `u =
x - k y4` the input pair's drive, and the first capacitor half the others:

```
dy1/dt = w   ( tanh(u)       - tanh(y1 - y2) )
dy2/dt = w/2 ( tanh(y1 - y2) - tanh(y2 - y3) )
dy3/dt = w/2 ( tanh(y2 - y3) - tanh(y3 - y4) )
dy4/dt = w/2 ( tanh(y3 - y4) - tanh(y4) )
```

In small signal this is Zavalishin's linear diode ladder, with the transfer
function

```
H(s) = 1 / (8 s^4 + 32 s^3 + 40 s^2 + 16 s + 1 + k),     s in units of w
```

from which everything that sets it apart from the transistor ladder
follows, each figure worked out from that polynomial:

- **Oscillation at k = 17**, at `w / sqrt(2)`: setting `s = j W` and both
  parts to zero gives `W^2 = 1/2` and `k = 17`. With four equal capacitors
  the polynomial is `s^4 + 7 s^3 + 15 s^2 + 10 s + 1 + k` and the threshold
  18.4.
- **The corner is far below `w`.** Without feedback the response is 3 dB
  down at `0.0745 w`: the four poles are spread over a decade, so the slope
  reaches 24 dB an octave only well above the corner, and a model's Cutoff
  is scaled by `1 / 0.0745` to mean what the knob says.
- **The peak moves with resonance**, where the transistor ladder's stays
  put: at `k` of 4, 8, 12 and 16 the peak stands 1.5, 7, 14 and 29.5 dB
  over the passband at 0.32, 0.51, 0.62 and 0.69 of `w`. A model that
  wants the peak at the knob's frequency scales `w` by resonance from this
  curve; the hardware does not, which is part of its sound, so the scaling
  is a choice to show (SY11).
- **Deeper bass loss.** The passband falls by `1 / (1 + k)`, 24.6 dB at
  `k = 16` against the transistor ladder's 13.8 dB at 3.9, which is why the
  circuits built on it put a high-pass in the feedback path: with the
  feedback rolled off below 100 to 200 Hz the bass stays while the peak
  rings.
- **A different drive.** Each tangent sees a difference of neighbors, so a
  loud low note, which moves all four rungs together, passes almost clean,
  while a signal near the cutoff, where neighbors differ most, saturates:
  the resonance distorts before the note does, the sizzle of the type.

The implicit trapezoidal system has a tridiagonal Jacobian with one corner
(the feedback); 3.8's solve applies. Five tangents a pass, in the rational
form of `LADDER.md`, and the tridiagonal solve: about 90 operations a pass,
near the transistor ladder's. A feedback ceiling of `k = 16` keeps the
ring finite at every cutoff (SY9), to be confirmed by the impulse test at
the running
rate, since the trapezoidal rule's warping moves the threshold slightly
near the top of the band. Other open derivations of a diode ladder's
nonlinear network: Fontana and Civolani's model of a three-pole diode
filter of a 1969 suitcase synthesizer (IEEE TASLP 2010), which is the same
structure with three rungs.

### 3.11 A diode-bridge two-pole with three inputs

A Sallen-Key two-pole whose two resistors are diode strings, each string's
resistance set by the control current through it, and whose three inputs
make three responses from one core. With equal elements, a feedback
amplifier of gain `K` and `D(s) = s^2 + (3 - K) s + 1`:

| Input enters | Response at the output |
| --- | --- |
| at the first resistor | low-pass, `K / D` |
| through the first capacitor | band-pass, `K s / D` |
| through the second capacitor's return | high-pass with band-pass, `K s (s + 2) / D` |

(derived by writing the two node equations with each input in turn; a pure
high-pass is the third less twice the second.) `Q = 1 / (3 - K)`, so the
resonance control is a gain from 1 toward 3, and all three responses share
one resonance and one drive.

Its character is in the diodes. A string biased by the control current
`Ic` passes a signal current

```
i(v) = Ic tanh( v / (2 n Vt) )
```

for `n` diodes in the string: a resistance of `2 n Vt / Ic` in small signal
that saturates at the control current itself. So the element cannot pass
more current than is tuning it. Three consequences, none of which a
state-variable filter with a `tanh` on its input reproduces:

- **The cutoff falls as the level rises**, because a saturating element
  charges its capacitor more slowly than its small-signal resistance says:
  loud notes are darker and their attack "opens" as they decay.
- **The knee is at a fixed voltage, whatever the cutoff**: `2 n Vt`, 100 to
  200 mV for two to four diodes, so the filter distorts the same way at
  every setting, and a hotter input is a different filter.
- **The feedback amplifier clips before the diodes do** at high resonance:
  an op-amp at its rails, asymmetric by a few percent, squares the
  resonant peak. Diode saturation softens and darkens; rail clipping bites.
  The balance of the two is the input level.

The model, voltages in units of `2 n Vt`, `w = Ic / (2 n Vt C)`, `va` the
node between the elements, `vb` the amplifier's input, `xl`, `xb` and `xh`
the three inputs and `A(v)` the amplifier's clipped gain:

```
C1's voltage:  d/dt (va - A(vb) - xb) = w ( tanh(xl - va) - tanh(va - vb) )
C2's voltage:  d/dt (vb - xh)         = w   tanh(va - vb)
out = A(vb),   A(v) = soft clip of K v at the rails
```

Two states, two unknowns, 3.8's 2 by 2 solve; the amplifier's clip sits
inside the loop and is solved with it. Run at four times the rate, eight
when driven. Cost: three tangents and a clip a pass, about 45 operations a
pass, 400 a sample at four times with two passes. A ceiling of `K = 2.9`
(a Q of 10) with the clip in place rings and dies at every cutoff.

### 3.12 An integrator that overloads

A state-variable filter can be built with no capacitors at all, from
operational amplifiers whose supply current is programmable: the
amplifier's own compensation capacitor is the integrator, and its
bandwidth, which is proportional to the programming current, is the
cutoff. Such an integrator has the standard two-stage amplifier's limit,
found in any analog design text (Gray, Hurst, Lewis and Meyer, *Analysis
and Design of Analog Integrated Circuits*): its input stage is a
differential pair that can deliver no more than its tail current into the
capacitor, so

```
dy/dt = w L tanh( u / L )
```

where `u` is the voltage across the inputs and `L` the level at which the
pair runs out, a few thermal voltages, 50 to 100 mV. Below `L` it
integrates; above, the output slews at a fixed rate `w L` however hard it
is pushed. Since the slew rate and the bandwidth come from the same
current, their ratio `L` is the same at every cutoff: the filter overloads
at one signal level whatever it is tuned to.

A state-variable loop of two such integrators, with damping `d = 1/Q`:

```
hp = x - d bp - lp
d bp/dt = w L tanh( hp / L )
d lp/dt = w L tanh( bp / L )
```

and its behavior, which is the character:

- At low level it is an ordinary two-pole, low-pass and band-pass outputs.
- As the band-pass grows past `L`, the second integrator slews: the
  resonant peak turns from a sine toward a triangle, its frequency falls
  (a slewing integrator takes longer to cross), and the peak stops growing.
  Resonance compresses itself and detunes downward with level.
- At high resonance and a hot input the first integrator slews as well and
  the loop no longer tracks its input: bursts of the resonant frequency
  break up and re-form with each cycle of the note, the shriek and crunch
  of the type. The break-up depends on phase, so it changes from note to
  note with free-running oscillators.
- The op-amp's output also clips at its rails, after the slew limit; in
  the model a soft clip on `bp` and `lp` at ten or more times `L`.

`L` against the input level is the one number that sets how broken it
sounds; it is the natural meaning of Drive on this filter. Two unknowns,
3.8's 2 by 2 solve, two tangents a pass, about 30 operations; at eight
times the rate with two passes, about 500 a sample. Slew distortion makes
harmonics that fall only as fast as a triangle's, so it needs the higher
rate more than a `tanh` ladder does. The ring from an impulse always dies
if `d` has a floor (0.05, a Q of 20), because slewing only removes energy.

### 3.13 Logic inverters as amplifiers

An unbuffered CMOS inverter, biased at the middle of its supply by a
feedback resistor, is a crude inverting amplifier: a gain of only 20 to 40
(26 to 32 dB) where an op-amp has 100,000, and a transfer curve that bends
gently all the way to the rails, never quite the same on the two sides
because its n-channel and p-channel transistors are not matched. A
state-variable filter made of three of them, two as integrators, has a
sound of its own from exactly those faults:

- **Low gain makes leaky integrators.** An integrator around a gain of `A`
  has its pole at `w / (1 + A)`, not at zero, and a summing node that moves
  by `1/A` of the output. The filter's `Q` is capped near `A / 2`, the
  resonance and cutoff controls interact, and the low-pass output leaks
  input.
- **The bend is everywhere.** There is no clean region followed by
  clipping: second and third harmonics rise smoothly from the quietest
  signal, the second strong because of the mismatch.
- **At the rail an integrator stops integrating.** When the inverter's
  output can go no further, its input node is no longer held, and the
  input signal passes straight through the capacitor to the next stage:
  the rasp at high resonance.

A model of one inverter is a static curve `out = -a(vn)` from its input
node's voltage `vn`, measured from the bias point:

```
a(v) = S ( tanh( g v / S + b ) - tanh(b) )
```

with `S` the swing to a rail, `g` the small-signal gain (20 to 40) and `b`
the asymmetry (0.05 to 0.2; zero gives a matched pair with odd harmonics
only). An integrator is that inverter with a capacitor from output to
input and a current `i` into the node. The capacitor's voltage is `q = vn
+ a(vn)`, a monotonic function of `vn`, so `vn = h(q)` with `h` its
inverse, tabulated once:

```
vn  = h(q)                 # the input node, from the capacitor's charge
out = vn - q
dq/dt = i / C,  i = (sum of the inputs - vn) / R
```

Small signals give `vn` close to zero and the textbook integrator; near a
rail `h` steepens, `vn` follows `q`, and the stage turns into a follower
through its capacitor. No curve is evaluated in the loop but the table, so
a pass is cheap; the state-variable loop is two such integrators and a
summing inverter (the same curve, memoryless), three unknowns reduced to
two by substitution. About 25 operations a pass. The curve is smooth, so
four times the rate is enough at any setting.

Spread (section 2.1) matters more here than in any other filter: `g` and
`b` differ by tens of percent between chips, and a unit's `b` is most of
its voice. Both are drawn per instrument.

### 3.14 Mixing the poles

A four-stage cascade holds more responses than its last output. Writing
`L = 1 / (1 + s)` for one stage, the stage outputs are `y1 = L y0` to `y4 =
L^4 y0`, where `y0` is the input after the feedback has been subtracted.
Since `1 - L = s / (1 + s)` is a one-pole high-pass, every product of low
and high-passes is a sum of the five signals with binomial weights:

| Response | y0 | y1 | y2 | y3 | y4 |
| --- | --- | --- | --- | --- | --- |
| Low-pass, 24 dB |  |  |  |  | 1 |
| Low-pass, 18 dB |  |  |  | 1 |  |
| Low-pass, 12 dB |  |  | 1 |  |  |
| Low-pass, 6 dB |  | 1 |  |  |  |
| High-pass, 6 dB | 1 | -1 |  |  |  |
| High-pass, 12 dB | 1 | -2 | 1 |  |  |
| High-pass, 18 dB | 1 | -3 | 3 | -1 |  |
| High-pass, 24 dB | 1 | -4 | 6 | -4 | 1 |
| Band-pass, 6 + 6 dB |  | 1 | -1 |  |  |
| Band-pass, 12 + 12 dB |  |  | 1 | -2 | 1 |
| High 6 dB then low 12 dB |  |  | 1 | -1 |  |
| High 12 dB then low 6 dB |  | 1 | -2 | 1 |  |
| Notch, 12 dB | 1 | -2 | 2 |  |  |
| Notch then low 12 dB |  |  | 1 | -2 | 2 |
| All-pass, one stage | -1 | 2 |  |  |  |
| All-pass, three stages | -1 | 6 | -12 | 8 |  |

(each row is the expansion of its product: the 12 dB high-pass is `(1 -
L)^2`, the notch `1 - 2 L (1 - L)`, the three-stage all-pass `(2L - 1)^3`,
and a row times `L^2` moves two columns right.) With feedback `k` from
`y4`, every response shares the one denominator `(1 + s)^4 + k`, so they
all resonate together, at the same frequency, with one control. Points for
a model:

- **`y0` is inside the loop.** It is `x - k y4` after the input pair's
  saturation, not the raw input, and in a zero-delay model it is known
  only after the sample is solved; the mix is formed from the solved
  voltages.
- **Level.** `y0` is `(1 + s)^4 / ((1 + s)^4 + k)` of the input: `1 / (1 +
  k)` at DC, as the low-pass's passband is, but one above the cutoff. The
  high-pass rows therefore lose nothing in their passband as resonance
  rises, the notch and all-pass rows lose it only below the cutoff, and
  switched in place of the low-pass they sound louder at high resonance.
  Each row wants its own make-up, measured, not one rule for all.
- **Cancellation is only as good as the matching.** The high-pass rows
  cancel the low end by subtraction. With stages whose capacitors differ
  (section 2.1, `LADDER.md`) and whose pairs saturate, the cancellation is
  imperfect: a 24 dB high-pass with 2% spread leaks bass at 6 dB an
  octave, about 40 dB down a decade under the cutoff (`LADDER.md` works
  it out), and under drive each stage's distortion appears unbalanced in
  the sum. That is how the hardware
  sounds; a model with matched linear taps is cleaner than any unit.
- **A phaser for free.** The all-pass rows with feedback make a two-notch
  phaser from the filter's own stages.

Cost: five multiply-adds a sample on top of the filter, the weights
interpolated when the choice moves so that changing response does not
click. It applies as it stands to the OTA cascade and the transistor
ladder; the diode ladder's rungs are not buffered, so its taps are not
powers of one stage and the table does not hold for it.

## 4. Oversampling

A nonlinearity inside a filter loop, or a driven shaper, generates harmonics above Nyquist. Oversampling runs the
nonlinear part at a multiple of the rate and filters before returning.

- **How much.** For tanh-type saturation in a filter, 2x removes most audible aliasing (tanh's harmonics fall fast);
  hard clipping and folding need 4x to 8x, or ADAA (section 5) combined with 2x.
- **Linear-phase FIR halfband.** Every other coefficient zero; a 2x stage costs about half the nonzero taps per output
  sample in each direction. 24 to 48 taps give 80 to 100 dB rejection with a transition from 0.4 to 0.6 of the base
  Nyquist. Latency of half the length, constant group delay: harmless outside a feedback loop.
- **Polyphase IIR halfband.** Two parallel chains of first-order all-passes in `z^-2`, one delayed a sample, averaged.
  Laurent de Soras's `hiir` library (WTFPL, compatible) designs coefficients for any rejection; 4 to 6 coefficients a
  chain give 70 to 100 dB at a transition of 0.04 to 0.1. Cost: roughly 8 to 12 multiply-adds per base-rate sample per
  direction, about a third of an equivalent FIR, and latency of about one to three samples, but the phase is not
  linear (inaudible for a filter's output). `sst-filters/HalfRateFilter.h` (GPL-3.0-or-later) is a SIMD realization in
  this family.
- **Where to oversample.** Only the nonlinear parts: in a ladder, the four stages and their loop; the oscillator can
  run at base rate with BLEP correction and be upsampled into the filter. Upsampling by zero-stuffing plus the halfband
  is enough.
- **Turning it off.** Oversampling can follow the drive and resonance settings: a clean, low-resonance filter gains
  nothing from it.

### 4.1 How much: predicting the stray tones

A curve driven by a tone at `f0` makes harmonics `n f0` at levels `h(n)`
that depend on the curve and the drive. Running at `M` times a rate `fs`
and filtering back, harmonic `n` returns as a stray tone only if it lies
within the audible band `B` of a multiple of `M fs`:

```
alias of harmonic n:   | n f0 - j M fs |  <  B     for some whole j >= 1
```

so the lowest harmonic that can come back is `n = (M fs - B) / f0`, and
the stray tones stand at `h` of that harmonic and above. How fast `h`
falls is the whole question:

| Curve, driven hard | Harmonics fall as | A 5 kHz tone, strays under -80 dB need |
| --- | --- | --- |
| `tanh` and other smooth saturators, mildly | faster than any power, until hard driven | 2x to 4x |
| The same at very high gain (a square) | `1/n` | 8x and a step correction, or 32x and more |
| Hard clip (a corner) | `1/n^2` | 8x to 16x, or first-order ADAA and 4x |
| Slew limit, triangle fold (corners) | `1/n^2` | the same |
| A quantizer or a fold of many turns (jumps) | `1/n`, from many edges | not by rate alone: ADAA or step correction first |

Each doubling of the rate buys one octave of the harmonics' fall: 6 dB
where they fall as `1/n`, 12 dB as `1/n^2`. First-order ADAA (section 5)
adds one power of `n` to the fall, second-order two. That is why the
economical recipe for a hard curve is ADAA and a modest rate together, and
why a smooth curve inside a filter loop, where ADAA does not fit (5.4),
needs only 2x to 4x until Drive squares it. `LADDER.md`'s table of measured
stray energy is this rule seen in practice.

Inside a filter the harmonics are also filtered: a low-pass after the
curve removes the highest before they return, a curve after the filter
(an output stage) does not. Loops whose curve sits before the poles are
the forgiving case.

### 4.2 Half-band filters in numbers

Both directions use a half-band low-pass at the doubled rate. Two designs,
each computed and measured for this chapter (transition widths are a share
of the doubled rate, centered on a quarter of it; "pass to" and "stop
from" are for a base rate of 48 kHz):

**Polyphase all-pass (recursive).** The filter is the mean of two chains
of all-pass sections in `z^-2`, the second chain delayed one sample:
`H(z) = (A0(z^2) + z^-1 A1(z^2)) / 2`, each section `(c + z^-2) / (1 + c
z^-2)`. The coefficients below, in order, alternate between the chains:
the first, third and fifth to `A0`, the others to `A1`. They are the
elliptic design of Valenzuela and Constantinides ("Digital signal
processing schemes for efficient interpolation and decimation", IEE
Proceedings G, 1983), computed by the closed-form method that Laurent de
Soras's `hiir` library (WTFPL) implements.

| Use | Pass to | Stop from | Rejection | Coefficients |
| --- | --- | --- | --- | --- |
| Light, inner stages | 14.4 kHz | 33.6 kHz | 77 dB | 0.081430023177, 0.315659840217, 0.709770800102 |
| Inner stages, clean | 14.4 kHz | 33.6 kHz | 100 dB | 0.049551035313, 0.193570326347, 0.426736688756, 0.767070072813 |
| Last stage, good | 19.2 kHz | 28.8 kHz | 70 dB | 0.079866426236, 0.283829344874, 0.545323651071, 0.834411891481 |
| Last stage, clean | 19.2 kHz | 28.8 kHz | 104 dB | 0.039151597734, 0.147377113601, 0.302646848328, 0.482468542770, 0.674615918547, 0.883005025769 |
| Last stage, steep | 21.6 kHz | 26.4 kHz | 107 dB | 0.035832788431, 0.134090141943, 0.272040143396, 0.424324871272, 0.572057197236, 0.706292142139, 0.827124761997, 0.941503094174 |
| Last stage, steep and clean | 21.6 kHz | 26.4 kHz | 133 dB | 0.023668314199, 0.090565559050, 0.189894762272, 0.307857572375, 0.431573180621, 0.551678240251, 0.663202022419, 0.765214686378, 0.860015542500, 0.952472837867 |

Passband ripple is under a millionth of a decibel in every row. Each
section is `y = c (x - y1) + x1` on every second sample, so a 2x stage
costs one multiplication and two additions a coefficient for each sample
of the lower rate, in each direction: the six-coefficient filter is 6
multiplications to halve the rate. Its delay is not constant: the
six-coefficient row delays low frequencies 3.3 samples of the doubled rate
and 20 kHz 9.2, a spread of 60 microseconds across the band, inaudible on
a filter's output but not to be mixed with an undelayed copy of the same
sound, where it would comb.

**Linear-phase FIR.** A windowed-sinc half-band (Kaiser window); every
second tap but the middle one is zero, and the taps are symmetric:

| Transition | Rejection | Taps | Nonzero | Multiplications for each low-rate sample | Delay, low-rate samples |
| --- | --- | --- | --- | --- | --- |
| 19.2 to 28.8 kHz | 79 dB | 55 | 29 | 14 | 13.5 |
| 19.2 to 28.8 kHz | 100 dB | 67 | 35 | 17 | 16.5 |
| 19.2 to 28.8 kHz | 139 dB | 95 | 49 | 24 | 23.5 |
| 21.6 to 26.4 kHz | 100 dB | 131 | 67 | 33 | 32.5 |
| 21.6 to 26.4 kHz | 120 dB | 159 | 81 | 40 | 39.5 |

An equiripple design (Parks-McClellan) reaches the same rejection with
about a tenth fewer taps. The FIR costs three to four times the recursive
filter and delays the sound by a third of a millisecond or more each way;
what it buys is a delay that is the same at every frequency, which matters
in exactly one place: where the oversampled path is mixed with a dry path
(a parallel Drive, a Mix control on a shaper, a Dry and Wet pair). There
the dry path is delayed by the same whole number of samples and the two
sum without combing. Everywhere else the recursive filter is the choice.

**What a half-band does not reject.** By construction its response is
half at a quarter of the doubled rate, and the band from the pass edge to
that point folds back onto the band just under it. With a pass edge at
19.2 kHz, content from 24 to 28.8 kHz returns between 19.2 and 24 kHz, at
full level: above hearing, harmless, and removed by the output's own
low-pass (SY14). A pass edge at 14.4 kHz is right only for the inner
stages of a cascade, where the sample rate is still high and the band in
question lies far above the sound.

### 4.3 Cascades, and where the filters go

Rates of four, eight and sixteen times are cascades of 2x stages, and
only the stage nearest the base rate needs a narrow transition: at 4x the
inner stage works at 192 kHz, where the sound ends at a tenth of the rate,
so the three- or four-coefficient rows of 4.2 serve. A clean 8x converter
is 6 + 4 + 4 coefficients one way; counted in multiplications for each
base-rate sample, 6 + 2·4 + 4·4 = 30 down and the same up, small beside
eight times a nonlinear filter.

Three placements save most of the cost:

- **Decimate once for many voices.** Decimation is linear, so the voices
  of an instrument may be summed at the high rate and brought down
  together by one filter. Sixteen voices at 4x then pay one decimator, not
  sixteen: each voice's own cost is its filter alone.
- **Do not interpolate what is already band-limited.** A step-corrected
  oscillator (section 1) can be generated directly at the high rate for
  the price of the phase arithmetic, or generated at the base rate and
  raised by the lightest row of 4.2; either way the upward filter can be
  far cheaper than the downward one, because images of a clean signal sit
  at known places and the nonlinear filter that follows is itself a
  low-pass.
- **Follow the need.** The rate follows Drive and Resonance, as the ladder
  does, but a rate that changes while a note sounds must not click: both
  rates run for a few milliseconds and are crossfaded, the filters'
  states primed, or the rate changes only between notes.

A decimator's states are a place where a transient at start-up rings;
they start at rest with the voice and are flushed with it.

### 4.4 What each step of quality costs

For one voice of a driven four-pole filter with Newton's method, one core
of a recent laptop at 48 kHz, taking `LADDER.md`'s measured 205 ns at 4x
and 450 ns at 8x as the scale:

| Setting | Stray tones, driven (order of size) | Share of a core, one voice | Voices in half a core |
| --- | --- | --- | --- |
| 1x, linearized loop | -20 to -30 dB | 0.2 to 0.5% | 100 to 250 |
| 2x, Newton | -40 dB | 0.5% | 100 |
| 4x, Newton | -50 to -60 dB | 1.0% | 50 |
| 8x, Newton | -60 to -65 dB at moderate Drive | 2.2% | 23 |
| 16x, Newton | 10 to 12 dB under 8x | 4.5% | 11 |

The last two columns are arithmetic (nanoseconds a sample times 48,000);
the first is the size the measurements in `LADDER.md` and the rule of 4.1
lead to expect, to be confirmed by the spectrum test for each filter
(SY6). With several cores and a budget of hundreds of tracks, 4x at rest
and 8x when driven is affordable for every filter; 16x is worth offering
for offline export, where time is free.

## 5. Antiderivative Anti-Aliasing (ADAA)

### 5.1 First order

For a memoryless shaper `y = f(x)`, the continuous-time output averaged over each sample period, assuming `x` moves
linearly between samples, is

```
y[n] = (F(x[n]) - F(x[n-1])) / (x[n] - x[n-1])
```

where `F` is the antiderivative of `f` (Parker, Zavalishin and Le Bivic, "Reducing the aliasing of nonlinear
waveshaping using continuous-time convolution", DAFx 2016; Bilbao, Esqueda, Parker and Välimäki, "Antiderivative
antialiasing for memoryless nonlinearities", IEEE SPL 2017). It is a rectangular low-pass on the continuous output:
about 6 dB an octave of extra roll-off on aliases, often worth 2x to 4x of oversampling. When `|x[n] - x[n-1]|` is
below about 1e-5 (single precision) or 1e-9 (double), the division is ill-conditioned; the fallback is
`f((x[n] + x[n-1]) / 2)`. It adds half a sample of delay and a gentle high-frequency droop (the sinc of the
rectangle), about -3.9 dB at Nyquist, which a matched pre-emphasis can offset.

### 5.2 Second order

The second antiderivative gives a triangular kernel, better suppression (12 dB an octave) at the cost of one sample
of delay and a more delicate fallback with two ill-conditioned cases.

### 5.3 Antiderivatives of common curves

| Curve | f(x) | F(x) |
| --- | --- | --- |
| Hard clip at ±1 | `clamp(x)` | `x²/2` inside, `|x| - 1/2` outside |
| tanh | `tanh x` | `ln cosh x`, evaluated as `|x| + ln(1 + e^{-2|x|}) - ln 2` to avoid overflow |
| Rational soft limit | `x(27 + x²)/(27 + 9x²)` | `x²/18 + (4/3) ln(x² + 3)`, from `f = x/9 + 24x/(9x² + 27)` |
| Sine fold | `sin(a x)` | `-cos(a x)/a` |
| Wrap to ±1 | sawtooth of x, period 2 | piecewise `(x - 2k)²/2` on each period, made continuous by adding `k` periods' worth (each period integrates to zero) |
| Quantizer (step size q) | `q round(x/q)` | piecewise linear: `q m x - q² m²/2 + const` on step m, continuous across steps |
| Half-wave rectifier | `max(x, 0)` | `max(x, 0)²/2` |

`chowdsp_utils` (`chowdsp_waveshapers`, GPL-3.0) realizes first- and second-order ADAA for tanh, hard clip, sine clip,
soft clip and a full-wave rectifier, with a tabulated option for any curve: `F` (and `F2`) are tabulated once over a
range and read with linear interpolation, which makes arbitrary user curves cheap.

### 5.4 ADAA in feedback and with memory

ADAA's half-sample delay inside a feedback loop detunes and can destabilize the loop. Holters ("Antiderivative
antialiasing for stateful systems", DAFx 2019) extends the idea to systems with state, but the resulting equations are
far more involved; in practice filter loops are oversampled and memoryless shapers outside loops use ADAA, optionally
together with 2x oversampling.

### 5.5 Cost

First-order ADAA costs one evaluation of `F` per sample (instead of `f`), a subtraction and a division (or a
reciprocal), and a branch for the fallback: about two to three times the bare shaper. With `ln cosh`, the `ln` and
`exp` dominate; a tabulated `F` brings it down to two reads and a lerp.

## 6. Distortion, Bitcrushing and Their Character

### 6.1 Drive

- **Symmetry and even harmonics.** A symmetric curve makes odd harmonics only; biasing the input (adding a constant
  before a symmetric curve) makes even harmonics as a single-ended tube or a transistor stage does. The bias produces DC
  that a high-pass (a one-pole DC blocker around 5 to 20 Hz) must remove after the curve, never before.
- **Emphasis.** Pedal and amplifier circuits filter before and after the clipping stage: a high-pass or mid-bump before
  (only the upper mids distort strongly, keeping the bass clean), a low-pass after (rounding fizz). A first-order tilt
  before and its inverse after is a cheap and very effective way to give a single curve a "pedal" voice.
- **Dynamic bias and sag.** In tube circuits the bias point shifts with signal level (grid conduction charges coupling
  capacitors), so loud passages become more asymmetric and slightly compressed, recovering over tens of milliseconds.
  Model: an envelope follower of the input level adding to the bias.
- **Open code.** Airwindows (`airwindows/airwindows`, MIT) holds dozens of small, readable saturation, console and
  tape-flavoured algorithms; `chowdsp_waveshapers` (GPL-3.0) the ADAA curves; `sst-effects` (GPL-3.0-or-later) Surge's
  distortion and waveshaper sets.

### 6.2 Bitcrushing

A bitcrusher combines two degradations:

- **Rate reduction.** A sample-and-hold at a lower rate. The intended sound is the aliasing of the low rate. But a hold
  that only changes on whole base-rate samples jitters when the low rate does not divide the base rate, and its steps
  alias a second time against the base rate. Placing each hold at its fractional time and smoothing the step with a
  BLEP removes both artefacts: `pichenettes/eurorack`, `plaits/dsp/fx/sample_rate_reducer.h` (MIT).
- **Quantization.** Rounding to fewer bits. At low signal levels, undithered quantization is not noise but
  distortion that follows the signal and gates to silence as the signal fades below one step. Adding triangular
  (TPDF) dither of one step before rounding turns it into steady hiss, the sound of a converter rather than of a broken
  one. The rounding steps are themselves discontinuities and alias; first-order ADAA of the staircase (section 5.3)
  tames that without changing the stepped character.
- **Converter color.** Early samplers had no anti-alias filter before their low-rate converters (more aliasing at the
  input), a zero-order hold at the output (a sinc droop, about -4 dB at the low rate's Nyquist) and an analog
  reconstruction low-pass that rounded the steps; 8-bit telephone-style companders (mu-law, A-law) made quantization
  noise follow the signal level. Each is a filter or a curve and cheap.

## 7. Envelopes

- **The analog contour.** An analog envelope charges a capacitor through a resistor toward a target: each segment is
  `level += (target - level) * coefficient`, an exponential approach. Attack typically aims past full scale (a target of
  1.2 to 1.5 times the peak) and switches to decay when it reaches the peak, giving the slightly convex, fast-finishing
  attack of the hardware; decay and release approach their targets asymptotically, so a "time" is defined to a
  fraction (to -60 dB, or to 1/e). The coefficient for a time T to reach a fraction r is `1 - r^(1/(T fs))`.
- **Retriggering.** An analog envelope restarts its attack from wherever it is, never from zero; a digital envelope
  that resets clicks. Legato modes skip the attack altogether.
- **Clicks.** An attack or release under about 1 ms on a low note produces a click; a minimum slew of 0.5 to 2 ms on the
  amplitude path, or a short raised-cosine fade at note end, avoids it without softening percussive attacks noticeably.
- **Curve controls.** Many instruments expose a curve between linear and exponential per segment; a closed-form curve
  `(exp(c t) - 1)/(exp(c) - 1)` over a normalized segment time is exact and cheap enough evaluated per sample.
- **Closed form versus recursion.** A recursive one-pole is cheapest (one multiply-add) but its result depends on where
  a chunk boundary falls only through rounding; a closed-form envelope (level as a function of time since note-on)
  is independent of chunking by construction and is the choice when offline exports and live playback must match
  exactly. `sst-basic-blocks/modulators/ADSREnvelope.h` (GPL-3.0-or-later) has both an analog (RC) mode and a digital
  mode with curve controls.

### 7.1 Glide shapes

Glide moves the pitch from the last note to the new one. Three laws, each
the behavior of a kind of circuit, and each in closed form so that a glide
does not depend on where a chunk ends. With `p0` the pitch at the start in
semitones, `p1` the target and `t` the time since the note began:

| Shape | Pitch at time t | Arrives | Sounds |
| --- | --- | --- | --- |
| Exponential (a capacitor charged through a resistor) | `p1 + (p0 - p1) e^(-t/tau)` | never exactly; within 1 cent of an octave's glide after `7.1 tau` | fast at first, settling; long intervals take barely longer than short |
| Constant time (a ramp scaled to the interval) | `p0 + (p1 - p0) t / T`, to `t = T` | at `T`, whatever the interval | every glide the same length; large leaps swoop fast |
| Constant rate (a slew limiter) | `p0 + sign(p1 - p0) r t`, until it reaches `p1` | after `abs(p1 - p0) / r` | a fixed number of semitones a second; a leap takes longer than a step |

- The exponential law's Time is best defined as the time to come within a
  stated distance, since `tau` itself means little to a player: to within
  5% of the interval is `3 tau`.
- A linear glide in pitch is an exponential one in frequency. The classic
  circuits slew the control voltage, which is pitch, so the table is in
  semitones; a glide linear in hertz sounds lopsided, fast at the low end.
- **Glissando** is any of the three with the output rounded to the nearest
  semitone, so that the pitch climbs in steps. Each step is a jump in
  frequency, which the oscillator's phase takes without a click because
  the phase itself is continuous; the steps land where the smooth curve
  crosses the half-semitone points, so their rhythm follows the shape.
- A new note during a glide starts from where the pitch is, never from the
  note that was being approached.
- Key priority (lowest, highest, last) decides which held key is the
  target when several are down, and so which note the pitch returns to
  when a key is let go; with glide on, the return glides too.

### 7.2 Envelopes that cycle and start one another

An envelope that starts again each time it ends is a slow oscillator whose
wave is the envelope's shape; one that starts when another reaches a
stage is a sequence of gestures. Both are the same machine: every envelope
publishes events (attack done, decay done, release done) and listens for
a start.

- **A cycling period is known in closed form** only when every stage ends
  at a threshold or a time that does not depend on the past. The attack
  already ends at a threshold. A decay that "ends" by approaching its
  target never does, so a cycling envelope needs a stated end: the stage
  is over when it is within a fraction (1/1000, 60 dB) of its target, or
  after its nominal time. With that the period is the sum of the stage
  times and the cycle is an LFO of rate `1 / (A + D + R)`.
- **Events fall between samples.** An envelope evaluated once a block finds
  out late that a stage ended; if the next envelope starts at the block's
  edge, a chain of four stages jitters by up to a block each and a cycling
  envelope's rate is quantized. The time of the crossing is solved inside
  the block (for an exponential segment, `t = -tau ln((target - level) /
  (target - start))`) and the started envelope begins at that time, with
  its level evaluated for the rest of the block.
- **Fast cycles are audio.** A cycle under about 20 ms is a pitched buzz
  whose corners alias; either the cycle time has a floor, or the envelope
  is treated as an oscillator and its corners are corrected (section 1.6's
  ramp residual), as the function generator of `MODULATORS_RESEARCH.md`,
  section 4, is.
- **A loop of triggers must end.** Envelope 1 starting 2 starting 1 is a
  legitimate oscillator of two segments, but a start that causes itself
  within one sample is not. Each envelope accepts one start a sample, and
  a start arriving in the sample that produced it waits for the next.
- **A start from an LFO's zero crossing** is the same event machinery with
  the LFO's phase crossing as the event; its time inside the block is the
  phase's fraction, as an oscillator's wrap is.
- **Release still means release.** A cycling envelope on the Amp must stop
  cycling when the key is let go and finish its release, or a note never
  ends (the voice is never freed). The rule, stated on the page, is that
  cycling runs while the key is held.

### 7.3 Natural contours from tables

A plucked string, a bowed swell, a breath and a struck bell each have a
loudness contour that no three-segment envelope makes: the parts that tell
the ear what it is are small and early. Stored as a table and stretched
over a time, such a contour makes a plain oscillator gesture like the
thing. What the contours are, from the acoustics literature:

- **Two-stage decay** of a struck or plucked string. Two or three strings
  of a course, or one string's two directions of motion, start in phase
  and lose energy fast through the bridge; as they drift apart the motion
  the bridge cannot absorb remains, and decays slowly (Weinreich, "Coupled
  piano strings", JASA 1977). The level in decibels is two straight lines:
  a prompt slope of 8 to 30 dB a second meeting an aftersound slope three
  to ten times shallower, 10 to 25 dB under the peak. As an envelope:
  `max(a1 e^(-t/t1), a2 e^(-t/t2))` smoothed at the knee, or the sum of the
  two exponentials. A slow beat on the aftersound (0.3 to 2 Hz, a few
  decibels) is the two strings' mistuning.
- **Pluck.** An instant rise; the first 5 to 20 ms decay several times
  faster than the rest, as the highest partials die: a third, short
  exponential on top of the pair above.
- **Bowed swell.** The string takes 30 to 150 ms to settle into regular
  motion (longer for low notes and light bows); the level rises as an S,
  overshoots a decibel or two and settles; while held it is never still: a
  slow wander of 0.5 to 1 dB and the bow changes, a dip of 3 to 6 dB for
  30 to 60 ms.
- **Breath.** A rise of 40 to 100 ms with a small burst at its start (the
  tongue's release), a sustain that sags slowly as the breath runs out,
  and a release of 80 to 200 ms. The sustain is a loop between two points
  of the table, crossed smoothly, held while the key is down.
- **Bell bloom.** The strike tone is instant; the low hum tone builds
  over 50 to 300 ms as energy moves into it, then everything decays for
  seconds: a fast peak, a shallow dip and a second, lower, later swell.
- **Bouncing.** Hits at the times `t0 (1 - e^k) / (1 - e)` with levels
  falling as `e^(2k)`, each a short decay (the closed form of
  `MODULATORS_RESEARCH.md`, section 6): a ball, a dropped stick, a ruff.
- **Shaker.** Not a decay but a burst: many grains colliding as the hand
  reverses, the count of collisions rising and falling over 30 to 80 ms
  (Cook's particle model, `ENGINES_RESEARCH.md`, section 13.3); as an
  envelope, a rounded pulse with a rough, random top.
- **Reverse swell.** An exponential rise `e^((t - T)/tau)` reaching its
  peak at a known time `T` and stopping dead: it needs the note's length
  in advance, which a tracker has.

How a table envelope is played:

- **One contour, many lengths.** Stretching the whole table makes a slow
  pluck sound like a fast one played back slowly. The table is cut at
  marked points into an onset, a body and an ending: the onset plays at
  its own speed whatever the length (stretched at most twofold), the body
  takes up the difference by stretching or by looping, and the ending
  starts when the key is let go, from the level then reached, scaled to
  it, so that a release never jumps.
- **Reading.** A table of 256 to 1024 points read with four-point Hermite
  interpolation in the level domain, or stored in decibels and converted,
  which keeps long decays smooth with fewer points. Evaluated at the
  control rate and interpolated to the sample, with a slew floor of about
  half a millisecond on the amplitude path so that an instant onset does
  not click on a low note (the list above, "Clicks").
- **Alive.** Each note draws, seeded by the note, small offsets within the
  family's natural range: the onset's length by 10 to 20%, the knee's
  depth by 1 to 2 dB, the sustain's wander with its own phase. Too little
  and repeated notes sound stamped; too much and the instrument sounds
  unsteady. The amount is one setting.
- **Choosing by length.** With the note's length known from the pattern
  before it sounds, a short note takes the family's short form (onset and
  ending only, the body skipped), a long one the swell into a held body,
  and a note that begins where the last ended, on a one-voice instrument,
  keeps the body going and skips the onset: a slur. The thresholds are in
  beats, not seconds, so that the choice follows the music's pace. This
  changes how a note sounds from what follows it, so by SY11 the choice
  is a shown setting with a fixed alternative.
- **On other destinations.** The same table on a filter gives the
  contour's brightness (a pluck that closes as it decays); on pitch, the
  small natural drops: a struck string is 5 to 20 cents sharp for its
  first 50 to 100 ms from the stretch of a hard strike, a blown note
  starts a few cents flat and scoops up.

Cost: a table read with Hermite interpolation at the control rate, under
one operation a sample; the tables, a few kilobytes a family, are built
when the instrument is made.

## 8. The Low-Pass Gate and the Vactrol

The West Coast low-pass gate is a resistive-opto-isolator circuit: a lamp or LED lights a cadmium-sulfide photocell
whose resistance sets both the gain and the cutoff of a passive or OTA-based two-pole low-pass. Its sound, the
"bongo" or "plonk", comes from the cell:

- **Asymmetric, history-dependent response.** The cell's resistance falls quickly when lit (a few milliseconds) and
  rises slowly when dark (tens to hundreds of milliseconds), and the recovery slows further the longer and brighter the
  cell was lit: a fast strike decays faster than a long-held note. Parker and D'Angelo ("A digital model of a West
  Coast low-pass gate", DAFx 2013) measure the cell and model it as a one-pole whose time constant depends on the
  current state and the direction of change, followed by a nonlinear map from cell state to resistance (roughly a power
  law), then derive the circuit's filter from its components with the resistance as a time-varying parameter.
- **Gain and cutoff together.** As the gate closes, the cutoff falls and the level falls with it, so the end of a note
  is darker as well as quieter, as a plucked or struck object's is. The circuit's own resonance is low; in "lowpass"
  mode a bridged resonance adds a small peak.
- **Implementation.** Per sample: the cell's state update (one-pole with two coefficients chosen by sign), the
  resistance map (a power or exponential, tabulable), the filter coefficient (from the resistance, through `tan` or a
  table) and a two-pole zero-delay low-pass. About 25 operations; with a table for the resistance-to-coefficient map,
  under 20. Open: `pichenettes/eurorack`, `streams/vactrol.cc` (MIT), a light-history model with separate rise and fall
  and a nonlinear decay; and `pichenettes/eurorack`, `plaits/dsp/fx/low_pass_gate.h` (MIT), a compact gate whose
  filter and VCA follow one control.
- **Ageing.** An older cell is slower and less consistent: longer fall, greater dependence on history, and a random
  variation of the light-to-resistance curve from strike to strike of a few percent.

### 8.1 The published model in numbers

Parker and D'Angelo's paper gives enough to build the gate from its parts.
The cell's resistance against the current through its lamp, fitted to the
part's data sheet:

```
Rf = A / If^1.4 + B,      A = 3.464 ohm A^1.4,   B = 1136.212 ohm
```

with the control circuit holding `If` between 10 microamperes and 40
milliamperes, so `Rf` runs from about 35 megohms, dark, to about 1.45
kilohms, fully lit: four and a half decades from a current of three and a
half. The cell's memory is a one-pole on the control whose time depends on
direction, about 12 ms rising and 250 ms falling from the data sheet, made
quicker when the cell's own value is high, so that a bright cell both
lights and recovers faster than a dim one.

The audio path is two cells of resistance `Rf` in series with a capacitor
`C2` to ground between them and `C1` to ground after, a resistor `Ra` to
ground at the output, and, in the mode with a resonance, a capacitor `C3`
feeding back from the output buffer through a gain `a`:

| Mode | C1 | C2 | C3 | Ra |
| --- | --- | --- | --- | --- |
| Both (gate and filter) | 1 nF | 220 pF | none | 5 megohms |
| Amplifier | 1 nF | 220 pF | none | 5 kilohms |
| Low-pass | 1 nF | 220 pF | 4.7 nF | 5 megohms |

```
H(s) = 1 / ( a1 + a2 s + a3 s^2 )
a1 = 1 + 2 Rf / Ra
a2 = Rf ( 2 C1 + C2 - C3 (a - 1) + (C2 + C3) Rf / Ra )
a3 = Rf^2 C1 (C2 + C3)
```

Three things follow, each worked out from these:

- **Level and cutoff move together because of one resistor.** The gain at
  DC is `Ra / (Ra + 2 Rf)`. In the combined mode, `Ra` of 5 megohms, the
  level starts to fall only once `Rf` passes a megohm, by which point the
  corner, `1 / (2 pi Rf sqrt(C1 C2))`, has come down to about 340 Hz: the
  sound darkens first and then fades, as a struck object does. In the
  amplifier mode `Ra` is a thousand times smaller, the level falls from
  the first, and the corner stays above the audible band until the sound
  is nearly gone.
- **The poles are not together**, so the slope is nearer 6 dB an octave
  than 12 for the first octaves above the corner: the gate is gentler
  than a two-pole filter, which is much of why it sounds natural.
- **The resonance's limit moves with the cell.** The feedback gain at
  which the low-pass mode oscillates is `a_max = (2 C1 Ra + (C2 + C3)(Ra +
  Rf)) / (C3 Ra)`, which rises as the cell darkens. A resonance set as a
  share of `a_max`, worked out each time the cell moves, stays even over
  the sweep and never oscillates (SY9); a fixed gain rings more as the
  gate opens.

The paper's discretization keeps the circuit's three capacitors as states
(two integrators and the differentiator that `C3` makes) and solves the
delay-free loops algebraically, which stays stable when `Rf` moves at any
speed; a direct-form filter from the transfer function above does not, and
its output grows under fast modulation. This is the same lesson as section
3.1 and the reason a gate, which is struck by its nature, must be built
from its states.

### 8.2 A cell of a given age

A new cell and an old one differ in ways that can be given ranges, all
within what one part number does over its life, so that Age is a setting
from new to worn and never a fault. The "new" column is the published
model's; the "worn" ranges are this chapter's proposal, from the
direction each property is known to move, to be set by ear:

| Property | New | Worn | In the model |
| --- | --- | --- | --- |
| Fall time, dark | 250 ms | 400 to 600 ms | the falling time constant, times 1 to 2.4 |
| Rise time | 12 ms | 15 to 25 ms | the rising time constant, times 1 to 2 |
| Memory of light | slight | strong | the fall slows by up to twofold after a long, bright hold; forgotten over 2 to 10 seconds |
| Dark resistance | tens of megohms | several megohms | `If`'s floor raised, so the gate never fully closes: a faint bleed, 50 to 60 dB down |
| Strike to strike | under 1% | 3 to 8% | the peak light of each strike scaled by a seeded random factor |
| Two cells of one gate | matched to 10% | 20 to 40% apart | the two `Rf` of the audio path scaled apart, which spreads the poles further |

- **The memory of light** is a second, slow state: a one-pole of several
  seconds following the cell's light, whose value stretches the falling
  time constant. A fast run of strikes then rings longer than a single
  strike after a rest, as players of old gates describe.
- **Strike-to-strike variation** is drawn from the note's seed (SY3), so a
  render repeats; it is applied to the control, before the cell, so that
  the cell's own curve turns it into a natural variation of both
  brightness and length, larger in effect for soft strikes than loud ones.
- **Unmatched cells** make each gate a unit of its own (section 2.1) and
  are drawn once per instrument, not per strike.

The whole of it is a second one-pole and a handful of multiplications at
the control rate: no cost that can be measured against the gate's filter.

## 9. The Analog Drum Circuits

### 9.1 The bridged-T bass drum

The 1980 analog drum machine's bass drum is a bridged-T network, an active resonator that rings when struck by a short
pulse, with a feedback path that sets decay and a slight upward pitch shift at the strike as the network's operating
point moves. Werner, Abel and Smith ("A physically-informed, circuit-bendable, digital model of a 1980 drum
machine's bass drum circuit", DAFx 2014) model it from the schematic. `pichenettes/eurorack`, `plaits/dsp/drums/
analog_bass_drum.h` (MIT) realizes a compact version, read for this chapter:

- a 1 ms excitation pulse of height `3 + 7 accent`, decaying with about a 0.2 ms time constant, high-passed and passed
  through a diode-like asymmetric clip (`0.7x/(1+|x|)` on negative values, doubled first);
- a 6 ms pulse, low-passed, that raises the resonator's frequency at the attack by up to 1.7 times the attack-FM amount
  (the pitch "thump");
- a self-FM path: the resonator's own low-pass output through the diode clip raises the frequency while the drum is
  loud, so the sweep follows the drum's motion rather than a fixed envelope;
- a state-variable band-pass resonator whose Q grows exponentially with decay (`1500 * 2^(80 decay / 12)` scaled), its
  input scaled by `1/f0` so that level stays even across tuning;
- a tone control mixing some of the raw pulse (the click) and a one-pole low-pass at a multiple of the fundamental.

Because the hit is a resonator rung by a pulse, two hits in quick succession interact naturally (the second adds to the
first's ringing), which a sample or a sine-with-envelope cannot do.

### 9.2 The snare

The same machine's snare is two bridged-T resonators (about 180 and 330 Hz on the original) plus high-passed noise
through a VCA ("snappy"). `plaits/dsp/drums/analog_snare_drum.h` (MIT) uses five resonant modes at ratios 1.00, 2.00,
3.18, 4.16 and 5.62 of the fundamental (only the first two below about two thirds of the tone control, the others
fading in above for a more acoustic shell), a 1 ms pulse excitation, half-wave rectified noise through a band-pass at
about 16 times the fundamental with its own decaying envelope, and a soft clip on the shell. The 1983 machine's snare
is brighter and noisier: a pair of triangle-ish oscillators with a pitch drop plus a stronger, longer noise.

### 9.3 Hats and cymbals: six squares

The 1980 machine makes its metal from six square-wave oscillators at inharmonic frequencies summed and band-passed,
then gated by a VCA. `plaits/dsp/drums/hi_hat.h` (MIT) gives the ratios 1.0, 1.304, 1.466, 1.787, 1.932 and 2.536 of a
nominal 414 Hz (run at twice f0), summed and scaled to ±1; a state-variable band-pass whose cutoff follows the tone
control (Q 1, or 3 to 6 when resonant); a two-stage exponential envelope that switches to a faster decay below half
level (the choked tail); an asymmetric VCA (positive half amplified four times, negative a tenth, soft clipped) that
imitates the original's transistor VCA; and a high-pass at the band-pass's cutoff. A cymbal uses the same six squares
through two band-pass paths with different decays (Werner, Abel and Smith's physically-informed cymbal model, ICMC
2014). Naive squares at these frequencies alias audibly only at high tuning; since a hit can be rendered once on
another thread and kept, a 4x render and decimation costs nothing in the callback.

### 9.4 Clap, cowbell, rim and toms

- **Clap.** Filtered noise (band-pass about 1 kHz, Q around 1 to 2) gated by a sawtooth envelope that retriggers three
  or four times about 8 to 12 ms apart, followed by a longer exponential tail of the same noise, the "reverb".
- **Cowbell.** Two square waves at about 540 and 800 Hz through a band-pass around 2.6 kHz, with a short attack burst
  and a two-stage decay.
- **Rim shot.** A very short, high-Q resonator around 1.7 kHz struck with a pulse, plus a touch of noise; a bridged-T
  with almost no decay.
- **Toms and congas.** Bridged-T resonators like the bass drum, at higher pitches, with a small pitch drop and some
  noise for the toms.
- **The synth tom.** The late-1970s drum synthesizers: a sine or triangle oscillator with a long exponential pitch
  sweep (down for the "pew", up rarely), noise mixed in through a filter, a sample-and-hold option that steps the pitch.

### 9.5 Cost

A resonator-based drum costs 10 to 30 operations a sample while it sounds; at a handful of simultaneous hits this is
negligible. Rendering each hit once on another thread and caching it removes even that from the callback, at the
price of losing the hit-to-hit interaction of a continuously running resonator.

### 9.6 The bridged-T resonator as mathematics

The bridged-T in an amplifier's feedback is the multiple-feedback
band-pass of filter texts. With an input resistance `Rp` (the resistors
from the network's middle to the trigger and to ground, in parallel), a
feedback resistor `Rf` and two capacitors `C1` and `C2`:

```
w0^2 = 1 / (Rp Rf C1 C2)
Q    = w0 Rf C1 C2 / (C1 + C2)        = (1/2) sqrt(Rf / Rp)  for equal capacitors
tau  = 2 Q / w0                       = Rf C                 for equal capacitors
```

where `tau` is the time for the ring to fall by `1/e` (60 dB takes `6.91
tau`). Read as a drum:

- **Decay is the feedback resistor alone.** `tau = Rf C` does not involve
  `Rp`, so a control that changes `Rp` tunes the drum and leaves its
  length untouched, and one that changes `Rf` (or feeds some output back
  to cancel the loss, as the long-decay bass drum does) changes length and
  moves pitch by the square root.
- **The pitch sweep is `Rp` moving.** A transistor across part of `Rp`,
  turned on by the trigger pulse and by the loud first cycles, lowers `Rp`
  and raises `w0` as `1 / sqrt(Rp)`; as it lets go the pitch falls to
  rest. Quartering `Rp` is an octave. Because the sweep comes from the
  drum's own amplitude, a harder hit sweeps further and for longer, and no
  two velocities are the same shape scaled.
- **The trigger is a pulse into a band-pass.** A pulse of width `T`
  excites a resonator of period `P` most when `T = P / 2` and not at all
  when `T = P`; the 1 ms pulse of section 9.1 is half a period at 500 Hz.
  It favors toms and snares and leaves a 50 Hz bass drum with a click and
  less body, which is why the bass drum's pulse is reshaped. The pulse's
  width is as much a tone control as any filter.

**A resonator that holds a long ring.** A bass drum ringing for seconds
has a Q in the hundreds. A state-variable filter in single precision at 50
Hz and that Q works with a `g` of 0.003 and a damping of 0.002, so each
update adds a term a thousandth the size of the state and rounding takes
a visible share of it: the decay comes out unsteady and depends on level.
Two forms that are exact:

```
damped rotation:   [ u ]    r [  c  s ] [ u ]   [ x ]
                   [ v ] <-   [ -s  c ] [ v ] + [ 0 ]      c = cos(w0 T), s = sin(w0 T)
                                                            r = e^(-T / tau)
```

The state is a point turning by the angle `w0 T` each sample and shrinking
by `r`. Its decay is exactly `tau` at any frequency, the frequency may
change every sample without changing the amplitude (a rotation keeps
length), and `u` and `v` are a quadrature pair, band-pass and low-pass
like. Under a sweep `c` and `s` are stepped by rotating them by the small
change of angle, or worked out each sample from a polynomial. Six
multiplications a sample. The alternative is the state-variable filter in
double precision, which is as steady and gives the familiar outputs. The
rotation is the better drum; the filter the better tom with a tone
control.

### 9.7 The six squares' frequencies

Werner, Abel and Smith's cymbal paper gives the 1980 machine's six
oscillators: four fixed at 205.3, 304.4, 369.6 and 522.7 Hz, and two with
trimmers, ranging over 254.3 to 627.2 Hz and 359.4 to 1149.9 Hz and set at
the factory to 540 and 800 Hz, the pair that also makes the cowbell (9.4).
Each is a relaxation oscillator around a logic inverter with hysteresis,
its duty cycle 47.98% from the inverter's thresholds, so each square
carries a little even harmonic. The sum passes two band-passes centered
near 3440 and 7100 Hz, which bring out the squares' upper harmonics and
drop their fundamentals. The ratios to the lowest are 1, 1.483, 1.800,
2.546, 2.630 and 3.897: no two in a simple ratio, the two in the middle 17
Hz apart and beating. Section 9.3's ratios are a different, later choice
of the same idea. What the ear takes as "metal" is the density of sum and
difference tones after the band-pass and the nonlinear amplifier, so the
set matters less than three properties: no small-integer ratios, at least
one close pair, and a span of about two octaves. Each oscillator's
frequency is set by a resistor and capacitor of 5 to 10% tolerance, so
every unit's metal differs; drawing each of the six within 2 to 3% per
instrument (section 2.1) gives a kit its own hats.

Six band-limited squares cost about 40 operations a sample with a
two-point correction. Their sum's highest strong partials are the squares'
own odd harmonics, falling as `1/n`, and the band-pass passes 3 to 10 kHz,
so the correction is not optional here: uncorrected, the fold-back lands
in exactly the band the filter passes.

### 9.8 Matching loudness between drums

A kit whose drums are each scaled to the same peak is not balanced: a
closed hat at full scale is far quieter to the ear than a bass drum at
full scale, and a long tom louder than a rim shot. The measure made for
this is the K-weighted level of ITU-R BS.1770, two filters and a mean
square:

```
stage 1, a high shelf (the head's effect):  f0 = 1681.974450955533 Hz,
         gain 3.999843853973347 dB,  Q = 0.7071752369554196
stage 2, a high-pass (low notes count less): f0 = 38.13547087602444 Hz,
         Q = 0.5003270373238773
loudness = -0.691 + 10 log10( mean of the squared, filtered signal )
```

At 48 kHz these are the recommendation's own coefficients:

| Stage | b0 | b1 | b2 | a1 | a2 |
| --- | --- | --- | --- | --- | --- |
| Shelf | 1.53512485958697 | -2.69169618940638 | 1.19839281085285 | -1.69065929318241 | 0.73248077421585 |
| High-pass | 1 | -2 | 1 | -1.99004745483398 | 0.99007225036621 |

and at 44.1 kHz, from the same analog prototype by the bilinear transform
with `K = tan(pi f0 / fs)`, `Vh = 10^(gain/20)`, `Vb = Vh^0.4996667741545416`:

| Stage | b0 | b1 | b2 | a1 | a2 |
| --- | --- | --- | --- | --- | --- |
| Shelf | 1.53084123005035 | -2.65097999515473 | 1.16907907992159 | -1.66365511325602 | 0.71259542807323 |
| High-pass | 1 | -2 | 1 | -1.98916967362980 | 0.98919903578704 |

(the prototype's figures are those published by De Man, "Evaluation of
implementations of the EBU R128 loudness measurement", AES Convention 145,
2018; worked through for this chapter, they return the 48 kHz table to the
last digit.) A drum is not a steady sound, so which mean is taken matters:

- **The loudest 400 ms.** The recommendation's "momentary" window. A hit
  shorter than the window is measured, in effect, by its total energy; a
  long one by its loudest stretch. This is the measure that agrees with
  how loud a single hit seems.
- **Not the gated program loudness**, which is made for whole mixes and
  drops quiet passages: on a lone hit followed by silence it measures
  almost nothing sensible.

How it is used so that nothing is hidden (SY11):

- **At design time, not while playing.** Each drum's output gain is a
  constant found by rendering the drum at its default settings and a
  reference velocity and matching its loudest 400 ms to one reference
  level. A gain worked out per hit would undo velocity, accent and every
  setting that is meant to make a drum louder.
- **Across the settings, a curve.** A decay turned up makes a hit louder
  by the measure (more energy in the window). Whether that should be
  heard is a choice: compensating fully makes Decay change length without
  loudness, which mixes well; not compensating is how the circuits
  behave. A compensation is a function of the setting, measured once and
  stored as a short table, and it is a shown setting if it is used.
- **Headroom.** Matched by ear, a bass drum peaks 6 to 10 dB above a hat.
  The reference level is set so that the loudest drum's peak, at full
  velocity and its loudest settings, leaves the kit's sum under the
  output's ceiling; the measure sets the balance, the peak the level.

### 9.9 A drum as a live voice

Sections 9.5 and the engine chapter describe rendering a hit once and
replaying it. A drum played as a live voice, sample by sample, with its
settings open to modulation while it rings, is the better instrument where
the processor allows, and it changes four things:

- **Hits interact.** A resonator that is still ringing when struck again
  adds the new pulse to its motion: in phase the hit is louder, out of
  phase softer and brighter, and a fast roll is never two identical hits.
  This is the sound of the circuit, and it is deterministic because the
  resonator's state is.
- **Settings move mid-hit.** A resonator's frequency or decay changed
  while it rings must not step: the rotation of 9.6 takes a new angle
  each sample without a click; a filter's coefficients are interpolated.
- **Noise is a stream.** Each drum's noise generator runs on, seeded by
  the instrument; a hit takes whatever comes next, so two hits differ as
  two real ones do, and a render repeats because the stream does.
- **Silence must be detected.** A voice that rings forever at -200 dB
  costs as much as one at full level. The voice ends when its envelope
  and its resonators' energy have stayed under a floor (about -100 dB)
  for a few milliseconds, and its states are zeroed so that the next hit
  starts from rest.

Cost: 30 to 150 operations a sample for each sounding drum, the hats and
cymbals the dearest (six corrected squares and two filter paths); a kit of
eight voices all ringing is about 600, a hundredth of a core.

## 10. Low-Frequency Oscillators

- **Discontinuous shapes.** A square or saw LFO jumping instantly clicks when it moves amplitude or a cutoff. A slew of
  1 to 5 ms (one-pole) on the LFO output, or a polyBLEP at audio-rate LFO speeds, removes the click while keeping the
  shape at musical rates.
- **Random shapes.** Sample-and-hold (steps), smoothed random (steps through a two-pole low-pass, or cosine
  interpolation between successive random targets, which keeps the target values reached), and random walk (bounded
  integrated noise). Each needs a seeded generator.
- **Per-voice phase and tempo.** Free-running, note-restarted and bar-locked phases; tempo sync derives the rate from
  the tempo and a division and should reset at a known musical point so that exports and live playback agree.
- **Control rate.** Evaluating LFOs once per block of 16 to 64 samples with linear interpolation is inaudible for
  rates under about 20 Hz and saves most of the cost; audio-rate modulation needs per-sample evaluation.
- **Quadrature outputs.** A sine and cosine pair (a rotating phasor `[c, s] = [c cos w - s sin w, s cos w + c sin w]`,
  renormalized occasionally) gives two outputs 90 degrees apart for stereo effects and for rotary or auto-pan motion at
  two multiplications a sample. `sst-basic-blocks/dsp/QuadratureOscillators.h` (GPL-3.0-or-later).

### 10.1 One oscillator from minutes to audio rate

An LFO whose rate runs from a cycle in many minutes up into the audio band
crosses three regimes, and what is right in one is wrong in another:

| Rate | Regime | What it needs |
| --- | --- | --- |
| Under 0.01 Hz | drift | a phase kept in double precision or as a count of samples; a rate change must not jump the phase |
| 0.01 to 20 Hz | modulation | evaluation at the control rate, interpolated; steps slewed |
| 20 Hz to 20 kHz | audio | evaluation every sample; steps and corners band-limited as an oscillator's (section 1) |

- **Precision at the slow end.** At 48 kHz a cycle of ten minutes has a
  phase increment of 3.5e-8 a sample. Single precision cannot add that to
  a phase near one, where its numbers stand 6e-8 apart: each addition
  rounds to nothing or to double, so the rate is wrong and can stall. The
  phase is kept in double precision (numbers 1e-16 apart), or worked out
  each block from a sample counter, `frac(count * rate / fs + offset)`,
  which also makes it independent of the chunk size.
- **A span chosen by a switch.** A rate knob that covers the whole range,
  ten decades in octaves, has no usable resolution. Four overlapping
  spans, each about three decades and exponential within, with a fine
  control of a few percent, keep one gauge step near a twelfth of an
  octave everywhere.
- **Lanes at whole ratios stay in step only if they share one phase.**
  Several outputs at 1/4, 1/2, 1, 2 and 4 times a rate, each with its own
  accumulator, drift apart by rounding and part for good at the first
  rate change. Derived from one master phase they cannot: a lane at `m`
  times is `frac(m * P + offset)`, where `P` is the master phase counted
  in whole cycles and fraction, so that lanes slower than the master (a
  quarter needs four master cycles for one of its own) read `P / 4`. `P`
  as a double holds whole cycles exactly for longer than any song.
- **Sine and cosine together, square and saw from the same phase.** One
  phase gives all four shapes of a lane; the sine and cosine come from
  one table read with a quarter-cycle offset or from the rotating pair
  above, the square and saw from the phase by comparison.
- **The jump across regimes.** Under 20 Hz a square's edge is slewed over
  a millisecond or two; above, that slew is a low-pass at a few hundred
  hertz and the wave is no longer a square. The two-point step residual
  (section 1.6) takes over as the rate rises, crossfaded with the slew
  over the octave around 20 to 40 Hz, so that no rate has a seam. The
  same holds for the saw's reset and, with the ramp residual, for a
  triangle's corners.
- **Restarting.** Restarted by a note, the phase starts from its stated
  start phase at the note's exact sample. Restarted by the song (at each
  scene), the phase is a function of the song's position alone, so that
  playing from the middle of a scene and exporting give the same wave.
- **As a source at audio rate** the LFO obeys the oscillator's protection
  (SY14): held between about 8 Hz and 20 kHz once it is used as audio,
  and under half the running rate whatever a route asks.

Cost: at control rate, nothing to speak of; at audio rate, 5 to 10
operations a lane a sample, 40 to 80 for eight lanes with four shapes
each if all are read, so only the shapes that a route reads are worked
out.

## 11. The Baxandall Tone Control

Peter Baxandall's 1952 circuit places bass and treble networks in the feedback of an inverting amplifier. Its response
is not two independent first-order shelves: the turnover frequencies move with the knob (more boost moves the shelf's
midpoint outward), and the two networks interact slightly in the mids. A faithful digital model derives the circuit's
transfer function by nodal analysis as a function of the two potentiometer positions (second or third order) and maps
it with the bilinear transform with prewarping at the turnover; or builds it as a wave digital filter (`chowdsp_wdf`,
by Jatin Chowdhury, BSD-3-Clause), which keeps the circuit's components as parameters. A cheaper and still natural
approximation uses first-order shelves whose turnover frequency is a function of gain, matching the measured curves at
a few points.

High shelves near Nyquist suffer the bilinear transform's cramping: the response is forced to its Nyquist value too
early. Martin Vicanek's matched designs ("Matched second order digital filters", 2016, with first-order companions in the
same series of notes) match the analog magnitude at Nyquist and keep a treble shelf at 10 kHz true at 48 kHz.

## 12. Numerical Hygiene in the Callback

- **Denormals.** Decaying states in feedback loops fall into subnormal numbers, which are slow on many processors.
  Flush-to-zero flags, or adding and subtracting a tiny constant, or zeroing states below 1e-20, avoid the slowdown.
- **Precision.** Single precision is enough for most audio paths; phases, very low cutoffs (where `g` is tiny and
  `1 - g` loses digits), long feedback delays and DPW scale factors benefit from double.
- **Parameter smoothing.** Every parameter a person moves while a sound plays (cutoff, level, mix, feedback) needs a
  smoother (a one-pole of 5 to 20 ms, or a linear ramp across the block) to avoid zipper noise.
- **Allocation.** Delay lines, tables and oversampling buffers are sized when an instrument is built; the callback
  only reads and writes them.
- **Seeds.** Every random source (noise, drift, jitter, random LFOs) is seeded deterministically from what it belongs
  to, so that a rendered file is bit-identical across runs.
