# The Transistor Ladder

The four-pole transistor ladder low pass: its circuit, the equations a model solves, how they are solved in real time,
what makes one unit differ from another, the parts of a unit around its core, the other responses its stages give,
pairs of ladders, and what each choice costs. The general survey of zero-delay-feedback filters
is in `QUALITY_RESEARCH.md`; this chapter is the ladder's own.

## The Circuit

Four stages stand in a column, each a differential pair of transistors with a capacitor across its collectors. A pair
passes a current that is the hyperbolic tangent of the voltage across its bases, in units of twice the thermal voltage
V_t = kT/q (about 26 mV at room temperature), so that small signals pass linearly and large ones saturate smoothly. Each
stage's capacitor is charged by the difference between the current its pair drives and the current the stage above
draws back, which gives each stage the equation, with v_i its voltage in those units:

    dv_i/dt = ω_i (tanh(u_i) − tanh(v_i))

where u_0 = x − k·v_3 for the input pair, the input less the feedback from the last stage, and u_i = v_(i−1) for the
others. ω_i = 2π f_c / c_i, where c_i is the stage's capacitor as a share of its nominal value. The feedback gain k is
set by the Resonance pot, linearly; small-signal analysis of four equal poles gives oscillation at k = 4, where the
loop's phase reaches 180° at the cutoff and its gain one. Equations after Huovilainen's paper at DAFx 2004 and D'Angelo and
Välimäki's at ICASSP 2013.

The cutoff is set through an exponential converter: f_c ∝ exp(V_cv / V_t). Since V_t is proportional to temperature,
it drifts by about 1/300 per kelvin, 0.33%; the same drift moves the tanh's scale, so a warm unit is slightly brighter
and slightly cleaner together.

## Passband and Resonance

In the passband each stage passes its input whole, so the loop subtracts k of the output from the input: the passband
gain is 1/(1 + k), 13.4 dB down at k = 3.68. The original circuit makes none of it up, which is why a resonant ladder
sounds thin. Making it up at the output by (1 + c·k), c from 0 to 1, restores the passband exactly in small signal
without changing how hard the input pair is driven; adding c·k·x at the summing node instead, as some later ladders
do, does the same in small signal but pushes the input pair (1 + c·k) times harder, so that the saturation thickens as
Resonance rises, beyond what Drive alone asks for.

Driven hard, the real ladder loses its resonance: the saturating pairs lower the loop's effective gain. A model whose
stages saturate as the circuit's do reproduces this without any rule of its own.

## Discretisation

Each stage is integrated by the trapezoidal rule, prewarped so that the cutoff lands where it is set: with
g_i = tan(π f_c / f_s) / c_i at the running rate f_s, each stage keeps a state s_i, its voltage is

    v_i = s_i + g_i (tanh(u_i) − tanh(v_i))

and after the sample is solved the state moves on as s_i ← 2v_i − s_i. Because u_0 depends on v_3, the four equations
are implicit and coupled: they are solved together each sample.

## Newton's Method in Closed Form

The residual of stage i is G_i = v_i − s_i − g_i (tanh(u_i) − tanh(v_i)). Its Jacobian is cyclic bidiagonal: stage i
depends on itself and the stage before, and the first on the last. With sech²(x) = 1 − tanh²(x):

    a_i = 1 + g_i sech²(v_i)              the diagonal
    b_i = g_i sech²(u_i)                  the stage before entering stage i, for i = 1..3
    c   = g_0 k sech²(u_0)                the last stage entering the first

Writing r = −G, Newton's step Δ solves a_0 Δ_0 + c Δ_3 = r_0 and a_i Δ_i − b_i Δ_(i−1) = r_i. Express each Δ_i as
α_i + β_i Δ_0, with α_0 = 0 and β_0 = 1:

    α_i = (r_i + b_i α_(i−1)) / a_i
    β_i = b_i β_(i−1) / a_i
    Δ_0 = (r_0 − c α_3) / (a_0 + c β_3)
    Δ_i = α_i + β_i Δ_0

One pass costs eight tanh, four divisions and one more for Δ_0, with no matrix. Each a_i divides both α_i and β_i, so
it is turned over once, 1/a_i, and multiplied by; the four inversions are independent of one another and of the α's
chain, so a pipelined divider overlaps them, and the chain α_1 → α_2 → α_3 runs on multiplications alone, which saves
6 to 9% of a step against dividing inside the chain, the sound moving only in its last bits (260 dB under its level).
Batching the four inversions into one division (one over their product, multiplied by the other three) saves nothing
where the divider overlaps independent divisions, as on a recent laptop core: measured on the OTA's four stages, it was
a few percent slower. Started from the straight
line through the last two steps' voltages, 2v(n−1) − v(n−2), the method meets in one or two passes; four are the most
it is given, which bounds the worst case for real time.

### When to Stop

Newton's method meets quadratically: once close, each pass squares the error. A pass that moves no stage by more than
ε therefore leaves an error near ε², so the stopping test is far stricter than it looks. Stopping at ε = 10⁻⁴ of a unit
of 2V_t rather than 10⁻⁷ leaves the output, against a solution run to 10⁻¹³, at most 123 dB under its own RMS level,
and typically 150 to 165 dB under, measured over cutoffs from 80 Hz to 9 kHz, Resonance from none to full, Drive from
none to full, quiet and loud saws, the cutoff swept slowly and at audio rate. The worst case is full Resonance on a
quiet input, where the ringing peak carries the error longest. The looser test saves one pass on most steps: a step
costs about a third less, 340 to 225 ns a sample undriven and 705 to 500 ns driven, per voice at 48 kHz.

## Tanh in Rational Form

The model calls tanh dozens of times a sample. The continued fraction of tanh gives the rational

    tanh(x) ≈ x (135135 + 17325 x² + 378 x⁴ + x⁶) / (135135 + 62370 x² + 3150 x⁴ + 28 x⁶)

within a few millionths for |x| < 4.97, past which tanh is one to a sample's precision; it is several times cheaper
than a library tanh. Newton's method needs the derivative only roughly, so 1 − t² from the rational's t serves.

## A Unit of Its Own

No two ladders are matched. Two spreads matter to the sound:

- The capacitors' tolerance, commonly ±2 to 5%, spreads the four poles, softening the knee and moving the resonant
  peak. A spread of ±1.5% keeps the filter recognizably itself.
- Each pair's base-emitter mismatch of 1 to 3 mV is an offset o_i of 0.02 to 0.06 in units of 2V_t. An offset bends a
  pair's curve to one side, which adds even harmonics, the ones a perfectly matched model lacks. Written as
  tanh(u + o) − tanh(o), the curve still passes through zero at rest, so that silence stays silent; tanh(o) is worked
  out once per unit. Written as tanh(u + o) alone, the circuit settles at a standing voltage, which a coupling
  capacitor would remove only slowly and never exactly.

Both are seeded by the instrument, so that an instrument always sounds like the same unit and two instruments differ.

## Drift

V_t wanders with temperature. A seeded, low-passed white noise at about 0.05 Hz, scaled to stray about 0.1%, moves the
tanh's scale by (1 + d) and the cutoff, through the exponential converter, by d·log₂(f_c / f_center) octaves, so that
a cutoff far above the converter's center moves more. Low-passed white noise of spread σ through a one-pole of
coefficient p has spread σ·sqrt(p/2), from which the noise's scale is set. It is seeded by the note.

## Oversampling, Drive and Aliasing

The input pair, pushed by Drive, makes harmonics far above the note, and a saturated loop makes more. The stages run at
four times the rate through two halfbands, and at eight once Drive is set, since Drive is what reaches the highest
harmonics. Measured on a 5 kHz sine at 0.9 of full scale, Resonance 60%, cutoff 9 kHz, the stray energy between the
harmonics against the harmonics' own:

| Drive's top gain | Drive 25% | Drive 50% | Drive 100% |
| --- | --- | --- | --- |
| x16 | −61 dB | −45 dB | −35 dB |
| x10 | −63 dB | −54 dB | −40 dB |
| x6 | −63 dB | −63 dB | −49 dB |

(The gains are those of a linear knob from an input scale of 1.3; the top level of x10 there, 14.3 units, is the one
the exponential knob above reaches.)

At full Drive the input pair is a square wave; only a higher rate or a lower top gain cleans it further. A top gain
of ten keeps the familiar range of a driven filter.

What a higher rate would buy can be said before it is built. A square's
harmonics fall as 1/n, so by the rule of `QUALITY_RESEARCH.md`, section
4.1, each doubling of the rate lowers the stray energy by about 6 dB:
sixteen times the rate should bring the table's right column to about
−41, −46 and −55 dB, at twice the driven cost, about 900 ns a sample.
The left columns, where the pair is not yet square and its harmonics
fall faster, gain more from the same doubling. Two things follow. The
higher rate is worth its cost only past about half Drive, so the rate
may be chosen from the highest Drive the patch can reach (its setting
and every route to it), once, when the instrument is compiled. And for
an offline export, where time is free, thirty-two times is the same
code with one more pair of half-bands, about 12 dB under eight times at
full Drive. The measure is the one that made the table: a 5 kHz sine,
the energy between its harmonics against the harmonics' own.

No correction of the step-residual kind is available here, because the
square is formed inside the loop: its edges' times are known only once
the sample is solved, and a residual added to the loop's own signal a
sample late is a different filter.

The level after a driven filter is held by the square root of the input gain, as a player sets the level of a
driven filter, never by dividing inside the loop, which would change how the loop saturates. A coupling capacitor at
about 5 Hz follows the output, as the circuit's does.

## The Input's Scale and Drive's Knob

How hot the input pair is fed decides whether Resonance is heard. Fed 1.3 units of 2V_t at full scale, a saw at half of
full scale through full Resonance lifts the harmonic at the cutoff only 1.5 dB above the note, since the peak, ten
times the input, saturates the input pair and holds itself down: the resonance sounds like an equaliser's lift. Fed
0.35 units at full scale, the same saw's peak stands 10 dB over the note and a quiet one's 14.5 dB, the peak still
compressing as the sound grows loud, as a ladder fed from a mixer at an ordinary setting does.

Drive then raises the input towards the level where the pair is a square wave, here 14.3 units. Climbed linearly, a
knob gives almost all its change in its first quarter; climbed exponentially, gain = (top / scale)^drive, the third
harmonic of a sine at half of full scale rises evenly: about −66, −49, −31, −14 and −11 dB at 0, 25, 50, 75 and 100%.
Bending the knob's turn first, gain = (top / scale)^(drive^0.75), with the top raised a quarter to 17.9 units, brings
the grit on sooner, as players asked: about −66, −41, −18, −12 and −11 dB, a little past a plain ladder's reach.

## Self-Oscillation

The circuit oscillates past k = 4 into a slightly squared sine. A model may stop just short: at k = 3.9 an impulse's
ringing dies within two seconds at every cutoff, with full Drive, while the peak still rings strongly when the sound
excites it.

## Closer to the Circuit

The model above is the ladder's core. A unit has more around it, and each
part below is small, physical and audible in some corner of the range; a
ladder meant to be as near the circuit as can be built takes them all.

- **The transistors' finite gain.** Each pair passes upward only the
  share `beta / (beta + 1)` of its current, the rest leaving through the
  bases. With a current gain of 100 to 400 the four stages together pass
  0.96 to 0.99, so the loop's gain is that much under the nominal `k` and
  the passband that much lower. The effect on tone is slight; its use is
  as one more spread: a unit with low-gain transistors needs its
  Resonance a little higher to ring the same.
- **The feedback is coupled through a capacitor** in many ladders, a
  high-pass of 5 to 30 Hz in the loop. Far above it nothing changes. As
  the cutoff comes down toward it the loop loses gain and gains phase:
  the resonance weakens at very low cutoffs and its pitch pulls sharp.
  A bass instrument, whose cutoff lives between 30 and 300 Hz, plays in
  exactly that region. One more state in the loop, a one-pole high-pass
  on the fed-back voltage; the Jacobian gains nothing, since the
  high-pass is linear and folds into the feedback's coefficient.
- **The stage before the filter overloads first.** The oscillators reach
  the ladder through a mixer, and the mixer's amplifier clips, softly
  and a little unevenly, before the ladder's input pair is anywhere near
  square. Much of what players call a driven ladder is that stage: three
  oscillators at full level already round their sum, and feeding the
  instrument's output back into a spare mixer input, the old trick,
  drives it harder still. It is a memoryless curve ahead of the filter
  and takes antiderivative anti-aliasing (`QUALITY_RESEARCH.md`, section
  5); it belongs to the instrument's mixer, as a shown setting, since it
  is not the filter's. Section 2.3 of that chapter works out the rate
  the mixer needs and how the loop from the output must be closed.
- **The output is taken across the top stage** by a differential
  amplifier of its own, through a coupling capacitor: a gain, a slight
  curve at high level and the 5 Hz high-pass already in place.
- **Very low cutoffs at a high rate.** At 20 Hz and eight times 48 kHz,
  `g` is 1.6e-4, and each stage's update adds a term that small to its
  state. In single precision that term keeps only three or four of its
  seven digits, and the resonance's decay becomes uneven; the ladder's
  states and `g` are kept in double precision, which costs nothing
  measurable.

## Other Responses From the Same Stages

The four stage voltages and the input pair's drive, mixed with the
weights of `QUALITY_RESEARCH.md`, section 3.14, give high-pass,
band-pass, notch and all-pass responses that share this filter's
resonance and drive. Three things are particular to the ladder:

- The "input" of that table is the pair's drive `u_0 = x - k v_3`, read
  after the sample is solved. Its saturated form, `tanh(u_0)`, is the
  current that enters the first stage and is the truer term for the
  high-pass rows: with it the rows that should cancel at low
  frequencies cancel the saturated signal against the stages' voltages,
  which themselves are not saturated the same way, so a driven
  high-pass leaks a little of the note's fundamental. A unit does too.
- The capacitors' spread and the pairs' offsets (above) unbalance the
  sums. To first order in frequency the 24 dB high-pass row leaves `s
  (-t_1 + 3 t_2 - 3 t_3 + t_4)`, with `t_i` the stages' time constants:
  nothing when they are equal, and with the ±1.5% spread recommended
  here a leak that falls only 6 dB an octave, about 40 dB down a decade
  under the cutoff, where the ideal row is 80 dB down. The response is
  drawn on that understanding.
- Each response's level against Resonance differs (the low-pass loses
  its passband as `1 / (1 + k)`; the high-pass does not), so the make-up
  is worked out for each row.

## Two Filters

Two arrangements of a pair of filters, both found on later ladder
instruments:

- **High-pass, then low-pass, in series.** Two cores, the first read
  from a high-pass row, with the cutoffs a Spacing apart: `f_hp = f_c
  2^(-S/2)` and `f_lp = f_c 2^(S/2)` for a Spacing of `S` octaves, so that
  Cutoff moves the pair and Spacing opens the band between them. Each
  core resonates at its own corner: two peaks that move together, which
  the ear reads as a vowel; at a Spacing of zero they coincide and the
  band-pass is narrow and loud, and negative Spacing crosses them over,
  leaving only the overlap. The two are one loop each, solved one after
  the other, since nothing feeds back from the second to the first.
- **Two low-passes side by side**, one to each channel, their cutoffs
  `2^(±S/2)` about the center. In stereo the Spacing is heard as width,
  each ear's filter opening at a different moment of a sweep. Summed to
  mono, the pair is one low-pass whose slope has a shelf in it and whose
  two resonant peaks both show; little cancels, since between the two
  cutoffs the lower filter's output is already well down, so the mode is
  safe in mono, which is to be confirmed by measuring the sum at full
  Resonance, where the phases turn fastest. Giving each core its own
  seeded spread and drift (above) makes the two sides a little unlike
  even at a Spacing of zero, a width that costs nothing more.

Cost: each core is the whole filter again. The pair shares one raise to
the high rate; the series form comes down once, the side-by-side form
once for each channel. Against one ladder at four times the rate, the
pair is about 1.9 times, 390 ns a sample undriven, by the figures below.

## Cost

Per voice, per sample, at 48 kHz, on a recent laptop core: about 205 ns undriven at 4x and about 450 ns driven at
8x, Newton stopping at 10⁻⁴ and its diagonal turned over once, against about 100 ns for a linearised one-pass ladder; each step is the Newton passes,
the halfbands a small part.
